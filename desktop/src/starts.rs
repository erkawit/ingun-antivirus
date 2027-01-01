//! The places where each system keeps what starts by itself. Everything here only reads.

use std::path::{Path, PathBuf};

pub use system::{expand, find, is_brought};

/// Something that starts by itself.
#[derive(Clone, Debug, Default)]
pub struct Start {
    /// What starts it, such as "task" or "service". The window has a text for each.
    pub kind: &'static str,
    pub name: String,
    pub command: String,
    /// Where it is written down, so that somebody can look it up.
    pub place: String,
    /// The files, where the place names them and not a command.
    pub files: Vec<PathBuf>,
    /// The system does not show it to anybody who asks for a list.
    pub hidden: bool,
    /// It says that it comes from the maker of the system.
    pub imitates: bool,
    /// What the place itself shows as odd, for the window (deep.rs has the texts).
    pub odd: Option<&'static str>,
}

#[derive(Debug, Default)]
pub struct All {
    pub starts: Vec<Start>,
    /// Places that could not be read, mostly because only the administrator may.
    pub unread: Vec<&'static str>,
}

pub fn all() -> All {
    let mut all = All::default();
    system::collect(&mut all);
    crate::agents::collect(&mut all);
    all.unread.dedup();
    all
}

#[cfg(windows)]
mod system {
    use super::*;
    use windows::{
        Win32::{
            Storage::FileSystem::WIN32_FIND_DATAW,
            System::{
                Com::{
                    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoSetProxyBlanket, CoUninitialize, EOAC_NONE, IPersistFile, RPC_C_AUTHN_LEVEL_CALL,
                    RPC_C_IMP_LEVEL_IMPERSONATE, STGM_READ,
                },
                TaskScheduler::{ITaskFolder, ITaskService, TASK_ENUM_HIDDEN, TaskScheduler},
                Variant::VARIANT,
                Wmi::{IWbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY, WbemLocator},
            },
            UI::Shell::{IShellLinkW, ShellLink},
        },
        core::{BSTR, HSTRING, Interface, PCWSTR, Result, w},
    };
    use winreg::{
        HKEY, RegKey,
        enums::{HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY},
    };

    const CURRENT: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion";
    const NT: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    const CONTROL: &str = r"SYSTEM\CurrentControlSet\Control";

    fn windows() -> PathBuf {
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()))
    }

    /// Makes a path out of what the registry and tasks write.
    pub fn expand(text: &str) -> PathBuf {
        let mut parts = text.trim().trim_matches('"').split('%');
        let mut out = parts.next().unwrap_or_default().to_owned();
        while let Some(name) = parts.next() {
            match (std::env::var(name), parts.next()) {
                (Ok(value), rest) => out = out + &value + rest.unwrap_or_default(),
                (Err(_), Some(rest)) => out = format!("{out}%{name}%{rest}"),
                (Err(_), None) => out = format!("{out}%{name}"),
            }
        }
        let out = out.strip_prefix(r"\??\").unwrap_or(&out);
        // Cut at bytes that `get` checks, because a path can hold any letter.
        let after = |start: &str| out.get(..start.len()).filter(|s| s.eq_ignore_ascii_case(start)).and_then(|_| out.get(start.len()..));
        if let Some(rest) = after(r"\SystemRoot\") {
            return windows().join(rest);
        }
        if let Some(rest) = after(r"system32\") {
            return windows().join("System32").join(rest);
        }
        out.into()
    }

    /// The program of this name. Windows leaves out ".exe", and looks in its own folders.
    pub fn find(text: &str) -> Option<PathBuf> {
        let path = expand(text);
        let with = |p: PathBuf| {
            let mut longer = p.clone().into_os_string();
            longer.push(".exe");
            [p, longer.into()].into_iter().find(|p| p.is_file())
        };
        if path.is_absolute() {
            return with(path);
        }
        if path.components().count() != 1 || path.as_os_str().is_empty() {
            return None;
        }
        let root = windows();
        [root.join("System32"), root.clone(), root.join(r"System32\wbem"), root.join(r"System32\WindowsPowerShell\v1.0")].into_iter().find_map(|f| with(f.join(&path)))
    }

    /// Apps of the store have one signature for the whole package, in a folder that only the system can write to.
    pub fn is_brought(path: &Path) -> bool {
        let small = |p: &Path| p.to_string_lossy().trim_start_matches(r"\\?\").to_lowercase();
        std::env::var_os("ProgramFiles").is_some_and(|f| Path::new(&small(path)).starts_with(small(&Path::new(&f).join("WindowsApps"))))
    }

    fn open(root: HKEY, path: &str, view: u32) -> Option<RegKey> {
        RegKey::predef(root).open_subkey_with_flags(path, KEY_READ | view).ok()
    }

    fn root_name(root: HKEY) -> &'static str {
        if root == HKEY_CURRENT_USER { "HKCU" } else { "HKLM" }
    }

    fn text(key: &RegKey, name: &str) -> Option<String> {
        key.get_value::<String, _>(name).ok().map(|t| t.trim_end_matches('\0').trim().to_owned()).filter(|t| !t.is_empty())
    }

    pub fn collect(all: &mut All) {
        run_keys(all);
        logon(all);
        services(all);
        libraries(all);
        hijacks(all);
        // These need COM, and a thread of their own so that nothing else is touched.
        let more = std::thread::spawn(|| {
            let mut all = All::default();
            unsafe {
                let started = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                folders(&mut all);
                if let Err(e) = tasks(&mut all) {
                    eprintln!("cannot read the tasks: {e}");
                    all.unread.push("task");
                }
                if let Err(e) = wmi(&mut all) {
                    eprintln!("cannot read what WMI starts: {e}");
                    all.unread.push("wmi");
                }
                if started.is_ok() {
                    CoUninitialize();
                }
            }
            all
        });
        match more.join() {
            Ok(more) => {
                all.starts.extend(more.starts);
                all.unread.extend(more.unread);
            }
            Err(_) => all.unread.extend(["folder", "task", "wmi"]),
        }
        hidden_tasks(all);
    }

    fn run_keys(all: &mut All) {
        for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            for end in ["Run", "RunOnce", "RunOnceEx", r"Policies\Explorer\Run"] {
                for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
                    // The keys of the user are the same for both kinds of programs.
                    if root == HKEY_CURRENT_USER && view == KEY_WOW64_32KEY {
                        continue;
                    }
                    let path = format!(r"{CURRENT}\{end}");
                    let Some(key) = open(root, &path, view) else { continue };
                    for (name, _) in key.enum_values().flatten() {
                        if let Some(command) = text(&key, &name) {
                            let place = format!(r"{}\{path}{}", root_name(root), if view == KEY_WOW64_32KEY { " (32-bit)" } else { "" });
                            all.starts.push(Start { kind: "run", name, command, place, ..Start::default() });
                        }
                    }
                }
            }
            // Runs once for each user, when somebody signs in.
            if let Some(key) = open(root, r"SOFTWARE\Microsoft\Active Setup\Installed Components", KEY_WOW64_64KEY).filter(|_| root == HKEY_LOCAL_MACHINE) {
                for id in key.enum_keys().flatten() {
                    let Ok(part) = key.open_subkey_with_flags(&id, KEY_READ) else { continue };
                    if let Some(command) = text(&part, "StubPath") {
                        all.starts.push(Start { kind: "setup", name: text(&part, "").unwrap_or_else(|| id.clone()), command, place: format!(r"HKLM\SOFTWARE\Microsoft\Active Setup\Installed Components\{id}"), ..Start::default() });
                    }
                }
            }
        }
    }

    fn logon(all: &mut All) {
        for root in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
            let path = format!(r"{NT}\Winlogon");
            let Some(key) = open(root, &path, KEY_WOW64_64KEY) else { continue };
            for value in ["Shell", "Userinit", "Taskman", "VmApplet"] {
                // Several, divided by commas.
                for command in text(&key, value).unwrap_or_default().split(',').map(str::trim).filter(|c| !c.is_empty()) {
                    all.starts.push(Start { kind: "winlogon", name: value.into(), command: command.into(), place: format!(r"{}\{path}", root_name(root)), ..Start::default() });
                }
            }
        }
        if let Some(command) = open(HKEY_CURRENT_USER, "Environment", 0).and_then(|k| text(&k, "UserInitMprLogonScript")) {
            all.starts.push(Start { kind: "winlogon", name: "UserInitMprLogonScript".into(), command, place: r"HKCU\Environment".into(), ..Start::default() });
        }
        // Another program that starts in place of the one that was asked for.
        for (path, value) in [(format!(r"{NT}\Image File Execution Options"), "Debugger"), (format!(r"{NT}\SilentProcessExit"), "MonitorProcess")] {
            for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
                let Some(key) = open(HKEY_LOCAL_MACHINE, &path, view) else { continue };
                for name in key.enum_keys().flatten() {
                    let Some(command) = key.open_subkey_with_flags(&name, KEY_READ).ok().and_then(|k| text(&k, value)) else { continue };
                    let place = format!(r"HKLM\{path}\{name}");
                    // Most of this is one key that both views show.
                    if !all.starts.iter().any(|s| s.place == place && s.command == command) {
                        all.starts.push(Start { kind: "debugger", name, command, place, ..Start::default() });
                    }
                }
            }
        }
    }

    fn services(all: &mut All) {
        const PLACE: &str = r"SYSTEM\CurrentControlSet\Services";
        let Some(list) = open(HKEY_LOCAL_MACHINE, PLACE, 0) else { return all.unread.push("service") };
        for name in list.enum_keys().flatten() {
            let Ok(key) = list.open_subkey_with_flags(&name, KEY_READ) else { continue };
            let number = |value: &str| key.get_value::<u32, _>(value).ok();
            let (Some(kind), Some(start)) = (number("Type"), number("Start")) else { continue };
            // Those that are turned off, and the copies that each signed-in user gets.
            if start >= 4 || kind & 0x80 != 0 {
                continue;
            }
            let driver = kind & 0x0b != 0;
            let command = text(&key, "ImagePath").or_else(|| driver.then(|| format!(r"system32\drivers\{name}.sys")));
            let Some(command) = command else { continue };
            let mut files = Vec::new();
            if driver {
                files.push(expand(&command));
                files.retain(|f| f.is_file());
            }
            let place = format!(r"HKLM\{PLACE}\{name}");
            // Many services are a library that a program of Windows loads.
            let library = key.open_subkey_with_flags("Parameters", KEY_READ).ok().and_then(|p| text(&p, "ServiceDll")).or_else(|| text(&key, "ServiceDll"));
            if let Some(library) = library {
                let file = expand(&library);
                all.starts.push(Start { kind: "service", name: name.clone(), command: library, place: format!(r"{place}\Parameters"), files: Some(file).filter(|f| f.is_file()).into_iter().collect(), ..Start::default() });
            }
            all.starts.push(Start { kind: if driver { "driver" } else { "service" }, name, command, place, files, ..Start::default() });
        }
    }

    /// Libraries that Windows loads into its own programs.
    fn libraries(all: &mut All) {
        let library = |name: &str| {
            let path = expand(name);
            let path = if path.is_absolute() { path } else { windows().join("System32").join(path) };
            if path.extension().is_none() { path.with_extension("dll") } else { path }
        };
        let mut add = |kind, name: &str, value: &str, place: String| {
            let file = library(value);
            if file.is_file() {
                all.starts.push(Start { kind, name: name.into(), command: value.into(), place, files: vec![file], ..Start::default() });
            }
        };
        for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
            let path = format!(r"{NT}\Windows");
            let Some(key) = open(HKEY_LOCAL_MACHINE, &path, view) else { continue };
            for value in text(&key, "AppInit_DLLs").unwrap_or_default().split([',', ' ']).filter(|v| !v.is_empty()) {
                add("appinit", "AppInit_DLLs", value, format!(r"HKLM\{path}"));
            }
        }
        if let Some(key) = open(HKEY_LOCAL_MACHINE, &format!(r"{CONTROL}\Session Manager\AppCertDlls"), 0) {
            for (name, _) in key.enum_values().flatten() {
                add("appinit", &name, &text(&key, &name).unwrap_or_default(), format!(r"HKLM\{CONTROL}\Session Manager\AppCertDlls"));
            }
        }
        for path in [format!(r"{CONTROL}\Lsa"), format!(r"{CONTROL}\Lsa\OSConfig")] {
            let Some(key) = open(HKEY_LOCAL_MACHINE, &path, 0) else { continue };
            for name in ["Security Packages", "Authentication Packages", "Notification Packages"] {
                for value in key.get_value::<Vec<String>, _>(name).unwrap_or_default().iter().map(|v| v.trim_matches(['"', '\0', ' '])).filter(|v| !v.is_empty()) {
                    add("lsa", name, value, format!(r"HKLM\{path}"));
                }
            }
        }
        let path = format!(r"{CONTROL}\Print\Monitors");
        let Some(key) = open(HKEY_LOCAL_MACHINE, &path, 0) else { return };
        for name in key.enum_keys().flatten() {
            if let Some(value) = key.open_subkey_with_flags(&name, KEY_READ).ok().and_then(|k| text(&k, "Driver")) {
                add("monitor", &name, &value, format!(r"HKLM\{path}\{name}"));
            }
        }
    }

    /// Parts of Windows that this user loads from elsewhere. No rights are needed to change them.
    fn hijacks(all: &mut All) {
        const PLACE: &str = r"Software\Classes\CLSID";
        let Some(own) = open(HKEY_CURRENT_USER, PLACE, KEY_WOW64_64KEY) else { return };
        for id in own.enum_keys().flatten() {
            for end in ["InprocServer32", "LocalServer32"] {
                let part = format!(r"{id}\{end}");
                let Some(command) = own.open_subkey_with_flags(&part, KEY_READ).ok().and_then(|k| text(&k, "")) else { continue };
                // Programs also register parts of their own there. Only those of the system are taken over.
                if open(HKEY_LOCAL_MACHINE, &format!(r"SOFTWARE\Classes\CLSID\{part}"), KEY_WOW64_64KEY).is_some() {
                    let file = expand(&command);
                    all.starts.push(Start { kind: "hijack", name: id.clone(), command, place: format!(r"HKCU\{PLACE}\{part}"), files: Some(file).filter(|f| f.is_file()).into_iter().collect(), ..Start::default() });
                }
            }
        }
    }

    /// The folders of the start menu. Most of what is in them are links.
    unsafe fn folders(all: &mut All) {
        for entry in crate::platform::startup_folders().into_iter().filter_map(|f| std::fs::read_dir(f).ok()).flatten().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if !path.is_file() || name.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let link = name.to_lowercase().ends_with(".lnk").then(|| unsafe { target(&path) }.ok()).flatten();
            let (command, files) = link.map_or_else(|| (path.to_string_lossy().into_owned(), vec![path.clone()]), |command| (command, Vec::new()));
            all.starts.push(Start { kind: "folder", name, command, place: path.to_string_lossy().into_owned(), files, ..Start::default() });
        }
    }

    unsafe fn target(link: &Path) -> Result<String> {
        unsafe {
            let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            shell.cast::<IPersistFile>()?.Load(&HSTRING::from(link.as_os_str()), STGM_READ)?;
            let (mut path, mut arguments, mut about) = ([0_u16; 1024], [0_u16; 2048], WIN32_FIND_DATAW::default());
            shell.GetPath(&mut path, &mut about, 0)?;
            shell.GetArguments(&mut arguments)?;
            let text = |t: &[u16]| String::from_utf16_lossy(&t[..t.iter().position(|c| *c == 0).unwrap_or(t.len())]);
            if path[0] == 0 {
                return Err(windows::core::Error::empty());
            }
            Ok(format!("\"{}\" {}", text(&path), text(&arguments)).trim().to_owned())
        }
    }

    unsafe fn tasks(all: &mut All) -> Result<()> {
        unsafe {
            let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
            let none = VARIANT::default();
            service.Connect(&none, &none, &none, &none)?;
            let mut folders = vec![service.GetFolder(&BSTR::from("\\"))?];
            while let Some(folder) = folders.pop() {
                if let Ok(inner) = folder.GetFolders(0) {
                    folders.extend((1..=inner.Count().unwrap_or(0)).filter_map(|i| inner.get_Item(&VARIANT::from(i)).ok()));
                }
                if tasks_in(&folder, all).is_err() {
                    all.unread.push("task");
                }
            }
        }
        Ok(())
    }

    unsafe fn tasks_in(folder: &ITaskFolder, all: &mut All) -> Result<()> {
        unsafe {
            let list = folder.GetTasks(TASK_ENUM_HIDDEN.0)?;
            for i in 1..=list.Count()? {
                let Ok(task) = list.get_Item(&VARIANT::from(i)) else { continue };
                let (Ok(path), Ok(xml)) = (task.Path(), task.Xml()) else { continue };
                if task.Enabled().is_ok_and(|on| !on.as_bool()) {
                    continue;
                }
                let place = path.to_string();
                let name = place.rsplit('\\').next().unwrap_or_default().to_owned();
                for (command, files) in actions(&xml.to_string()) {
                    all.starts.push(Start { kind: "task", name: name.clone(), command, place: place.clone(), files, ..Start::default() });
                }
            }
        }
        Ok(())
    }

    /// What a task starts: programs, or parts of Windows by their number.
    pub(super) fn actions(xml: &str) -> Vec<(String, Vec<PathBuf>)> {
        let mut out = Vec::new();
        for part in super::between(xml, "Exec") {
            let one = |tag| super::between(part, tag).next().map(super::unescape).unwrap_or_default();
            let program = one("Command");
            let program = program.trim().trim_matches('"');
            if !program.is_empty() {
                out.push((format!("\"{program}\" {}", one("Arguments")).trim().to_owned(), Vec::new()));
            }
        }
        for part in super::between(xml, "ComHandler") {
            let Some(id) = super::between(part, "ClassId").next().map(str::trim) else { continue };
            let server = |end: &str| open(HKEY_CLASSES_ROOT, &format!(r"CLSID\{id}\{end}"), KEY_WOW64_64KEY).and_then(|k| text(&k, ""));
            if let Some(library) = server("InprocServer32") {
                let file = expand(&library);
                out.push((format!("{id} {library}"), Some(file).filter(|f| f.is_file()).into_iter().collect()));
            } else if let Some(command) = server("LocalServer32") {
                out.push((command, Vec::new()));
            }
        }
        out
    }

    /// Tasks without a word on who may see them do not show up in any list, but they run. Tarrask hid this way.
    fn hidden_tasks(all: &mut All) {
        let place = format!(r"{NT}\Schedule\TaskCache\Tree");
        let Some(tree) = open(HKEY_LOCAL_MACHINE, &place, KEY_WOW64_64KEY) else { return all.unread.push("task") };
        let mut left = vec![(String::new(), tree)];
        while let Some((path, key)) = left.pop() {
            let gone = key.get_raw_value("SD").is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
            if gone && text(&key, "Id").is_some() {
                let name = path.rsplit('\\').next().unwrap_or_default().to_owned();
                all.starts.push(Start { kind: "task", name, place: format!(r"HKLM\{place}{path}"), hidden: true, ..Start::default() });
            }
            for name in key.enum_keys().flatten() {
                if let Ok(inner) = key.open_subkey_with_flags(&name, KEY_READ) {
                    left.push((format!(r"{path}\{name}"), inner));
                }
            }
        }
    }

    /// Commands and scripts that WMI runs when something happens. Nothing of them is in a file of their own.
    unsafe fn wmi(all: &mut All) -> Result<()> {
        unsafe {
            let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
            let none = BSTR::new();
            let services = locator.ConnectServer(&BSTR::from(r"ROOT\subscription"), &none, &none, &none, 0, &none, None)?;
            const WINNT: u32 = 10;
            CoSetProxyBlanket(&services, WINNT, 0, PCWSTR::null(), RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE)?;
            for (class, values) in [("CommandLineEventConsumer", [w!("CommandLineTemplate"), w!("ExecutablePath")]), ("ActiveScriptEventConsumer", [w!("ScriptText"), w!("ScriptFileName")])] {
                let list = services.ExecQuery(&BSTR::from("WQL"), &BSTR::from(format!("SELECT * FROM {class}")), WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY, None)?;
                CoSetProxyBlanket(&list, WINNT, 0, PCWSTR::null(), RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE)?;
                loop {
                    let (mut found, mut count) = ([None], 0);
                    // Ten seconds for each, in case the service hangs.
                    list.Next(10_000, &mut found, &mut count).ok()?;
                    let Some(one) = found[0].take().filter(|_| count == 1) else { break };
                    let text = |name: PCWSTR| {
                        let mut value = VARIANT::default();
                        one.Get(name, 0, &mut value, None, None).ok()?;
                        BSTR::try_from(&value).ok().map(|t| t.to_string()).filter(|t| !t.is_empty())
                    };
                    let command = values.into_iter().find_map(text).unwrap_or_default();
                    all.starts.push(Start { kind: "wmi", name: text(w!("Name")).unwrap_or_default(), command, place: format!(r"ROOT\subscription:{class}"), ..Start::default() });
                }
            }
        }
        Ok(())
    }
}

#[cfg(unix)]
mod system {
    use super::*;
    use crate::files;

    pub fn expand(text: &str) -> PathBuf {
        let text = text.trim().trim_matches(['"', '\'']);
        let user = files::user();
        for start in ["~/", "$HOME/", "${HOME}/", "%h/"] {
            if let Some(rest) = text.strip_prefix(start) {
                return user.join(rest);
            }
        }
        text.into()
    }

    pub fn find(text: &str) -> Option<PathBuf> {
        let path = expand(text);
        if path.is_absolute() {
            return Some(path).filter(|p| p.is_file());
        }
        let bare = !text.is_empty() && !text.contains('/');
        ["/usr/local/sbin", "/usr/local/bin", "/usr/sbin", "/usr/bin", "/sbin", "/bin"].iter().filter(|_| bare).map(|f| Path::new(f).join(&path)).find(|p| p.is_file())
    }

    /// Snaps are images that nobody can write to.
    pub fn is_brought(path: &Path) -> bool {
        cfg!(target_os = "linux") && path.starts_with("/snap")
    }

    fn entries(folder: impl AsRef<Path>) -> Vec<PathBuf> {
        let mut all: Vec<_> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).collect();
        all.sort();
        all
    }

    /// Only files, because reading a pipe would wait forever. None of these is large.
    fn read(path: &Path) -> Option<String> {
        path.metadata().ok().filter(|m| m.is_file() && m.len() < 4 << 20)?;
        std::fs::read(path).ok().map(|t| String::from_utf8_lossy(&t).into_owned())
    }

    fn name(path: &Path) -> String {
        path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }

    /// Lines of cron: five times or one word such as @daily, and in the files of the system also who runs it.
    pub(super) fn cron_line(line: &str, of_system: bool) -> Option<&str> {
        let line = line.trim();
        let first = line.split_whitespace().next()?;
        if line.starts_with('#') || first.contains('=') || line.split_once('=').is_some_and(|(n, _)| !n.trim().contains(char::is_whitespace)) {
            return None;
        }
        let mut rest = line;
        for _ in 0..if first.starts_with('@') { 1 } else { 5 } + usize::from(of_system) {
            rest = rest.trim_start().split_once(char::is_whitespace)?.1;
        }
        Some(rest.trim()).filter(|r| !r.is_empty())
    }

    /// The shell runs these lines, so every program in them counts.
    fn shell(kind: &'static str, name: String, command: &str, place: String) -> Start {
        let mut files: Vec<PathBuf> = Vec::new();
        for word in command.split(|c: char| c.is_whitespace() || "();|&<>\"'`".contains(c)) {
            // A name alone only where it can be a program, and never "test" for the file "test".
            files.extend(find(word).filter(|p| word.contains('/') || files.is_empty() && p.is_absolute()));
        }
        files.dedup();
        Start { kind, name, command: command.into(), place, files, ..Start::default() }
    }

    fn cron(all: &mut All) {
        #[cfg(target_os = "linux")]
        {
            for path in [PathBuf::from("/etc/crontab")].into_iter().chain(entries("/etc/cron.d")) {
                for line in read(&path).unwrap_or_default().lines().filter_map(|l| cron_line(l, true)) {
                    all.starts.push(shell("cron", name(&path), line, path.to_string_lossy().into_owned()));
                }
            }
            for path in ["hourly", "daily", "weekly", "monthly"].iter().flat_map(|t| entries(format!("/etc/cron.{t}"))).filter(|p| p.is_file() && !name(p).starts_with('.')) {
                let place = path.to_string_lossy().into_owned();
                all.starts.push(Start { kind: "cron", name: name(&path), command: place.clone(), place, files: vec![path], ..Start::default() });
            }
        }
        for line in crate::platform::output("/usr/bin/crontab", &["-l"]).lines().filter_map(|l| cron_line(l, false)) {
            all.starts.push(shell("cron", "crontab".into(), line, "crontab -l".into()));
        }
    }

    /// Files that every shell reads. People write a lot in them, so only lines that are odd get told.
    fn profiles(all: &mut All) {
        let user = files::user();
        let own = [".profile", ".bash_profile", ".bash_login", ".bashrc", ".bash_logout", ".zshrc", ".zprofile", ".zshenv", ".zlogin", ".xprofile", ".xinitrc"].map(|f| user.join(f));
        let shared = ["/etc/profile", "/etc/bash.bashrc", "/etc/bashrc", "/etc/zshrc", "/etc/zshenv", "/etc/zprofile", "/etc/rc.local", "/etc/environment"].map(PathBuf::from);
        for path in own.into_iter().chain(shared).chain(entries("/etc/profile.d")) {
            let Some(text) = read(&path) else { continue };
            let place = path.to_string_lossy().into_owned();
            for line in text.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
                if let Some(library) = preloaded(line) {
                    all.starts.push(Start { kind: "preload", name: name(&path), command: line.into(), place: place.clone(), files: library, ..Start::default() });
                } else if crate::deep::odd(line).is_some() {
                    all.starts.push(Start { kind: "profile", name: name(&path), command: line.into(), place: place.clone(), ..Start::default() });
                }
            }
        }
    }

    /// The libraries that a line puts into every program, such as `export LD_PRELOAD=/a.so`.
    pub(super) fn preloaded(line: &str) -> Option<Vec<PathBuf>> {
        let at = ["LD_PRELOAD=", "DYLD_INSERT_LIBRARIES="].iter().find_map(|n| line.find(n).map(|at| at + n.len()))?;
        let rest = &line[at..];
        // Without quotes the value ends at the first space.
        let ends: &[char] = if rest.starts_with(['"', '\'']) { &['"', '\''] } else { &['"', '\'', ';', ' ', '\t'] };
        let value = rest.trim_start_matches(['"', '\'']).split(ends).next().unwrap_or_default();
        let all: Vec<PathBuf> = value.split([':', ' ']).filter(|v| !v.is_empty()).map(expand).filter(|p| p.is_file()).collect();
        (!value.trim().is_empty()).then_some(all)
    }

    #[cfg(target_os = "linux")]
    pub fn collect(all: &mut All) {
        let user = files::user();
        let folders = ["/etc/systemd/system", "/run/systemd/system", "/usr/local/lib/systemd/system", "/usr/lib/systemd/system", "/lib/systemd/system", "/etc/systemd/user", "/usr/lib/systemd/user"];
        let own = [".config/systemd/user", ".local/share/systemd/user"].map(|f| user.join(f));
        let mut seen = std::collections::HashSet::new();
        for path in own.into_iter().chain(folders.map(PathBuf::from)).flat_map(entries) {
            // Another name for the same one, or a folder with additions to one.
            let parts = if path.is_dir() { if name(&path).ends_with(".service.d") { entries(&path) } else { continue } } else { vec![path] };
            for path in parts {
                let Some(real) = path.canonicalize().ok().filter(|p| p.extension().is_some_and(|e| e == "service" || e == "conf")) else { continue };
                if !seen.insert(real.clone()) {
                    continue;
                }
                let Some(text) = read(&real) else {
                    all.unread.push("service");
                    continue;
                };
                let place = real.to_string_lossy().into_owned();
                for line in unit_lines(&text) {
                    if let Some(library) = line.strip_prefix("Environment=").and_then(preloaded) {
                        all.starts.push(Start { kind: "preload", name: name(&real), command: line, place: place.clone(), files: library, ..Start::default() });
                    } else if let Some((_, command)) = line.split_once('=').filter(|(key, _)| ["ExecStart", "ExecStartPre", "ExecStartPost", "ExecStop", "ExecStopPost", "ExecReload", "ExecCondition"].contains(key)) {
                        let command = command.trim_start_matches(['@', '-', ':', '+', '!', '|', ' ']);
                        if !command.is_empty() {
                            all.starts.push(Start { kind: "service", name: name(&real), command: command.into(), place: place.clone(), ..Start::default() });
                        }
                    }
                }
            }
        }
        for path in [user.join(".config/autostart"), "/etc/xdg/autostart".into()].iter().flat_map(entries).filter(|p| p.extension().is_some_and(|e| e == "desktop")) {
            let text = read(&path).unwrap_or_default();
            if let Some(command) = text.lines().find_map(|l| l.strip_prefix("Exec=")) {
                // A backslash for the file and one for the quotes stand before some letters.
                let command = command.replace("\\\\", "").replace("%%", "%");
                all.starts.push(Start { kind: "autostart", name: name(&path), command, place: path.to_string_lossy().into_owned(), ..Start::default() });
            }
        }
        for path in read(Path::new("/etc/ld.so.preload")).unwrap_or_default().split([' ', '\n', ':', '\t']).filter(|p| !p.is_empty() && !p.starts_with('#')) {
            all.starts.push(Start { kind: "preload", name: "ld.so.preload".into(), command: path.into(), place: "/etc/ld.so.preload".into(), files: Some(expand(path)).filter(|p| p.is_file()).into_iter().collect(), ..Start::default() });
        }
        for path in entries("/etc/udev/rules.d") {
            for line in read(&path).unwrap_or_default().lines().filter(|l| !l.trim_start().starts_with('#')) {
                for command in line.split("RUN").skip(1).filter_map(|r| r.split('"').nth(1)) {
                    all.starts.push(Start { kind: "udev", name: name(&path), command: command.into(), place: path.to_string_lossy().into_owned(), ..Start::default() });
                }
            }
        }
        cron(all);
        profiles(all);
    }

    /// The lines of a unit. One that ends with a backslash goes on in the next.
    #[cfg(target_os = "linux")]
    pub(super) fn unit_lines(text: &str) -> Vec<String> {
        let text = text.replace("\\\n", " ");
        text.lines().map(str::trim).filter(|l| !l.starts_with(['#', ';'])).map(|l| l.split_once('=').map_or_else(|| l.to_owned(), |(k, v)| format!("{}={}", k.trim(), v.trim()))).collect()
    }

    #[cfg(target_os = "macos")]
    pub fn collect(all: &mut All) {
        for folder in crate::platform::startup_folders() {
            for path in entries(folder).into_iter().filter(|p| p.extension().is_some_and(|e| e == "plist")) {
                let Ok(list) = plist::Value::from_file(&path) else {
                    all.unread.push("agent");
                    continue;
                };
                let Some(list) = list.as_dictionary() else { continue };
                if list.get("Disabled").and_then(plist::Value::as_boolean) == Some(true) {
                    continue;
                }
                let text = |key: &str| list.get(key).and_then(|v| v.as_string()).map(str::to_owned);
                let mut words: Vec<String> = list.get("ProgramArguments").and_then(|a| a.as_array()).into_iter().flatten().filter_map(|a| a.as_string().map(str::to_owned)).collect();
                if let Some(program) = text("Program") {
                    // The first argument is only the name that the program sees.
                    words.splice(..words.len().min(1), [program]);
                }
                let quote = |w: &String| if w.contains(char::is_whitespace) { format!("{q}{w}{q}", q = if w.contains('"') { '\'' } else { '"' }) } else { w.clone() };
                let command = words.iter().map(quote).collect::<Vec<_>>().join(" ");
                let (label, place) = (text("Label").unwrap_or_else(|| name(&path)), path.to_string_lossy().into_owned());
                // Those of Apple are in /System, where nobody can write.
                let imitates = label.starts_with("com.apple.");
                if let Some(library) = list.get("EnvironmentVariables").and_then(|e| e.as_dictionary()?.get("DYLD_INSERT_LIBRARIES")?.as_string()) {
                    all.starts.push(Start { kind: "preload", name: label.clone(), command: library.into(), place: place.clone(), files: library.split(':').map(PathBuf::from).filter(|p| p.is_file()).collect(), ..Start::default() });
                }
                all.starts.push(Start { kind: "agent", name: label, command, place, imitates, ..Start::default() });
            }
        }
        for (list, hook) in ["com.apple.loginwindow", "/Library/Preferences/com.apple.loginwindow"].iter().flat_map(|l| [(l, "LoginHook"), (l, "LogoutHook")]) {
            let command = crate::platform::output("/usr/bin/defaults", &["read", list, hook]).trim().to_owned();
            if !command.is_empty() {
                all.starts.push(Start { kind: "loginhook", name: hook.into(), command, place: (*list).into(), ..Start::default() });
            }
        }
        cron(all);
        profiles(all);
    }
}

/// What stands between the tags of a name. Enough for the tasks of Windows, which Windows itself writes.
#[cfg_attr(unix, allow(dead_code))]
fn between<'a>(xml: &'a str, tag: &str) -> impl Iterator<Item = &'a str> {
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let mut rest = xml;
    std::iter::from_fn(move || {
        loop {
            rest = &rest[rest.find(&open)? + open.len()..];
            // Not the beginning of a longer name.
            if rest.starts_with(['>', ' ', '\n', '\r', '\t']) {
                break;
            }
        }
        rest = &rest[rest.find('>')? + 1..];
        let inner = &rest[..rest.find(&close)?];
        rest = &rest[inner.len()..];
        Some(inner)
    })
}

#[cfg_attr(unix, allow(dead_code))]
fn unescape(text: &str) -> String {
    [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&apos;", "'"), ("&amp;", "&")].iter().fold(text.to_owned(), |t, (from, to)| t.replace(from, to))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_read() {
        let xml = "<Actions Context=\"A\"><Exec id=\"1\"><Command>a &amp; b</Command><Arguments>-x</Arguments></Exec>\n<Exec>\n<Command>c</Command></Exec><Execute>no</Execute></Actions>";
        let all: Vec<_> = between(xml, "Exec").collect();
        assert_eq!(all.len(), 2);
        assert_eq!(between(all[0], "Command").map(unescape).collect::<Vec<_>>(), ["a & b"]);
        assert_eq!(between(all[1], "Arguments").count(), 0);
        assert_eq!(between("<Exec><Command>", "Exec").count(), 0);
    }

    #[cfg(windows)]
    #[test]
    fn paths_of_windows() {
        let root = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
        for text in [r"%SystemRoot%\System32\cmd.exe", r"\SystemRoot\System32\cmd.exe", r"System32\cmd.exe"] {
            assert_eq!(expand(text).to_string_lossy().to_lowercase(), root.join(r"System32\cmd.exe").to_string_lossy().to_lowercase());
        }
        assert_eq!(expand(r"\??\C:\a.sys"), PathBuf::from(r"C:\a.sys"));
        assert_eq!(expand(r"C:\50%\%NOT_THERE_X%\a"), PathBuf::from(r"C:\50%\%NOT_THERE_X%\a"));
        assert!(find("cmd").is_some() && find("powershell.exe").is_some() && find("not-there-x").is_none());
        assert_eq!(system::actions("<Exec><Command>\"C:\\a b.exe\"</Command><Arguments>-x</Arguments></Exec>")[0].0, "\"C:\\a b.exe\" -x");
        let all = all();
        for kind in ["service", "driver", "task", "winlogon", "lsa"] {
            assert!(all.starts.iter().any(|s| s.kind == kind), "{kind} {:?}", all.unread);
        }
    }

    #[cfg(unix)]
    #[test]
    fn lines_of_cron() {
        assert_eq!(system::cron_line("*/5 * * * * /a/b -c", false), Some("/a/b -c"));
        assert_eq!(system::cron_line("17 *\t* * *  root\tcd / && x", true), Some("cd / && x"));
        assert_eq!(system::cron_line("@reboot  /a", false), Some("/a"));
        for line in ["# a", "", "PATH=/bin:/usr/bin", "MAILTO = \"a b\"", "* * *"] {
            assert_eq!(system::cron_line(line, false), None, "{line}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn libraries_in_every_program() {
        assert_eq!(system::preloaded("export LD_PRELOAD=\"/not/there.so\""), Some(vec![]));
        assert_eq!(system::preloaded("LD_PRELOAD= x"), None);
        assert_eq!(system::preloaded("export PATH=/bin"), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn lines_of_units() {
        assert_eq!(system::unit_lines("[Service]\n#x\nExecStart = /a \\\n  -b"), ["[Service]", "ExecStart=/a    -b"]);
    }
}
