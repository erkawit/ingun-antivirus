//! What each system does in its own way.

use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub use system::*;

/// What a program printed, or nothing when it could not run.
#[cfg_attr(windows, allow(dead_code))]
pub fn output(program: &str, arguments: &[&str]) -> String {
    let done = Command::new(program).args(arguments).stdin(Stdio::null()).stderr(Stdio::null()).output();
    done.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

/// A program that is installed.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    /// The name on Windows, the bundle identifier on macOS.
    pub id: String,
    pub version: String,
}

/// The program itself. Linux adds a remark to its path once an update has replaced the file.
pub fn own() -> std::io::Result<PathBuf> {
    let own = std::env::current_exe()?;
    Ok(match own.to_str().and_then(|p| p.strip_suffix(" (deleted)")) {
        Some(path) if cfg!(target_os = "linux") => path.into(),
        _ => own,
    })
}

/// Starts another part of this app.
pub fn start(arguments: &[&str]) {
    if let Ok(own) = own() {
        let mut command = Command::new(own);
        command.args(arguments).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        if let Err(e) = command.spawn() {
            eprintln!("could not start {arguments:?}: {e}");
        }
    }
}

/// Opens the window with files that the system gave to a running part of the app (macOS).
pub fn start_with(urls: &[url::Url]) {
    let paths: Vec<_> = urls.iter().filter_map(|u| Some(u.to_file_path().ok()?.to_string_lossy().into_owned())).collect();
    start(&paths.iter().map(String::as_str).collect::<Vec<_>>());
}

/// Ends the programs that run from a file. Says how many there were.
pub fn end_programs(path: &Path) -> usize {
    let own = std::process::id();
    let same = |p: &Path| p == path || p.canonicalize().ok().zip(path.canonicalize().ok()).is_some_and(|(a, b)| a == b);
    processes().into_iter().filter(|(id, program)| *id != own && same(program) && end(*id)).count()
}

pub fn running_programs() -> Vec<PathBuf> {
    processes().into_iter().map(|(_, path)| path).collect()
}

#[cfg(windows)]
mod system {
    use super::*;
    use std::os::windows::process::CommandExt;
    use windows::{
        Win32::{
            Foundation::CloseHandle,
            System::{
                ProcessStatus::EnumProcesses,
                Threading::{
                    CREATE_NO_WINDOW, GetCurrentProcess, OpenProcess, PROCESS_MODE_BACKGROUND_BEGIN, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW,
                    SetPriorityClass, TerminateProcess,
                },
            },
            UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
        },
        core::{HSTRING, PCWSTR, PWSTR, w},
    };
    use winreg::{
        RegKey,
        enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY},
    };

    fn windows() -> PathBuf {
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()))
    }

    pub fn curl() -> PathBuf {
        // Never the folder of the app or PATH, where another program could wait under this name.
        windows().join(r"System32\curl.exe")
    }

    pub fn quietly(command: &mut Command) {
        command.creation_flags(CREATE_NO_WINDOW.0);
    }

    /// Lets everything else go first, on the processor and on the disk.
    pub fn be_gentle() {
        unsafe {
            let _ = SetPriorityClass(GetCurrentProcess(), PROCESS_MODE_BACKGROUND_BEGIN);
        }
    }

    pub fn processes() -> Vec<(u32, PathBuf)> {
        let mut ids = vec![0_u32; 4096];
        let mut size = 0;
        if unsafe { EnumProcesses(ids.as_mut_ptr(), size_of_val(&ids[..]) as u32, &mut size) }.is_err() {
            return Vec::new();
        }
        ids.truncate(size as usize / size_of::<u32>());
        let path = |id: u32| unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
            let mut text = [0_u16; 1024];
            let mut length = text.len() as u32;
            let read = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(text.as_mut_ptr()), &mut length);
            let _ = CloseHandle(process);
            read.ok().map(|()| PathBuf::from(String::from_utf16_lossy(&text[..length as usize])))
        };
        ids.into_iter().filter(|id| *id != 0).filter_map(|id| Some((id, path(id)?))).collect()
    }

    pub fn end(id: u32) -> bool {
        unsafe {
            let Ok(process) = OpenProcess(PROCESS_TERMINATE, false, id) else { return false };
            let done = TerminateProcess(process, 1).is_ok();
            let _ = CloseHandle(process);
            done
        }
    }

    pub fn startup_folders() -> Vec<PathBuf> {
        let end = r"Microsoft\Windows\Start Menu\Programs\Startup";
        ["APPDATA", "ProgramData"].iter().filter_map(std::env::var_os).map(|p| PathBuf::from(p).join(end)).collect()
    }

    /// The program in a command line such as `"C:\a b\c.exe" -x`.
    fn program(line: &str) -> Option<PathBuf> {
        let line = line.trim();
        let path = match line.strip_prefix('"') {
            Some(rest) => rest.split('"').next()?.to_owned(),
            None => match line.to_ascii_lowercase().find(".exe") {
                Some(at) => line.get(..at + 4)?.to_owned(),
                None => line.split(' ').next()?.to_owned(),
            },
        };
        // Such as %AppData%.
        let mut parts = path.split('%');
        let mut out = parts.next()?.to_owned();
        while let (Some(name), rest) = (parts.next(), parts.next().unwrap_or_default()) {
            out += &std::env::var(name).unwrap_or_default();
            out += rest;
        }
        Some(PathBuf::from(out)).filter(|p| p.is_file())
    }

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    pub fn startup_programs() -> Vec<PathBuf> {
        let mut all = Vec::new();
        for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            for (key, view) in [(RUN, KEY_WOW64_64KEY), (RUN, KEY_WOW64_32KEY), (&format!("{RUN}Once"), KEY_WOW64_64KEY)] {
                let Ok(key) = RegKey::predef(root).open_subkey_with_flags(key, KEY_READ | view) else { continue };
                all.extend(key.enum_values().flatten().filter_map(|(name, _)| program(&key.get_value::<String, _>(name).ok()?)));
            }
        }
        all
    }

    fn shell(file: &HSTRING, arguments: PCWSTR) {
        unsafe { ShellExecuteW(None, w!("open"), file, arguments, PCWSTR::null(), SW_SHOWNORMAL) };
    }

    pub fn open(target: &str) {
        shell(&HSTRING::from(target), PCWSTR::null());
    }

    pub fn reveal(path: &Path) {
        let argument = HSTRING::from(format!("/select,\"{}\"", path.display()));
        shell(&HSTRING::from(windows().join("explorer.exe").as_os_str()), PCWSTR(argument.as_ptr()));
    }

    pub fn starts_with_system(on: bool) -> std::io::Result<()> {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN)?;
        if on {
            key.set_value("IngUn Antivirus", &format!("\"{}\" --guard", std::env::current_exe()?.display()))
        } else {
            key.delete_value("IngUn Antivirus")
        }
    }

    pub fn programs() -> Vec<Program> {
        let mut all = Vec::new();
        for (root, view) in [(HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY), (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY), (HKEY_CURRENT_USER, KEY_WOW64_64KEY)] {
            let Ok(list) = RegKey::predef(root).open_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Uninstall", KEY_READ | view) else { continue };
            for key in list.enum_keys().flatten().filter_map(|name| list.open_subkey_with_flags(name, KEY_READ | view).ok()) {
                if let (Ok(id), Ok(version)) = (key.get_value("DisplayName"), key.get_value("DisplayVersion")) {
                    all.push(Program { id, version });
                }
            }
        }
        all
    }
}

#[cfg(unix)]
mod system {
    use super::*;
    use crate::files;

    pub fn curl() -> PathBuf {
        "/usr/bin/curl".into()
    }

    pub fn quietly(_: &mut Command) {}

    /// Lets everything else go first.
    pub fn be_gentle() {
        unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 15) };
    }

    pub fn end(id: u32) -> bool {
        libc::pid_t::try_from(id).is_ok_and(|id| id > 1 && unsafe { libc::kill(id, libc::SIGKILL) } == 0)
    }

    #[cfg(target_os = "linux")]
    pub fn processes() -> Vec<(u32, PathBuf)> {
        let all = std::fs::read_dir("/proc").into_iter().flatten().flatten();
        all.filter_map(|e| Some((e.file_name().to_str()?.parse().ok()?, std::fs::read_link(e.path().join("exe")).ok()?))).collect()
    }

    #[cfg(target_os = "macos")]
    pub fn processes() -> Vec<(u32, PathBuf)> {
        const ALL: u32 = 1;
        let mut ids = vec![0_i32; 8192];
        let size = unsafe { libc::proc_listpids(ALL, 0, ids.as_mut_ptr().cast(), size_of_val(&ids[..]) as i32) };
        ids.truncate(usize::try_from(size).unwrap_or(0) / size_of::<i32>());
        let path = |id: i32| {
            let mut text = vec![0_u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
            let length = unsafe { libc::proc_pidpath(id, text.as_mut_ptr().cast(), text.len() as u32) };
            let text = text.get(..usize::try_from(length).ok().filter(|l| *l > 0)?)?;
            Some(PathBuf::from(String::from_utf8_lossy(text).into_owned()))
        };
        ids.into_iter().filter(|id| *id > 0).filter_map(|id| Some((id as u32, path(id)?))).collect()
    }

    #[cfg(target_os = "macos")]
    pub fn startup_folders() -> Vec<PathBuf> {
        vec![files::user().join("Library/LaunchAgents"), "/Library/LaunchAgents".into(), "/Library/LaunchDaemons".into()]
    }

    #[cfg(target_os = "linux")]
    pub fn startup_folders() -> Vec<PathBuf> {
        vec![files::user().join(".config/autostart"), files::user().join(".config/systemd/user")]
    }

    #[cfg(target_os = "macos")]
    pub fn startup_programs() -> Vec<PathBuf> {
        let lists = startup_folders().into_iter().filter_map(|f| std::fs::read_dir(f).ok()).flatten().flatten();
        let program = |path: PathBuf| {
            let list = plist::Value::from_file(path).ok()?;
            let list = list.as_dictionary()?;
            // A shell or an interpreter starts the script that is named after it, so all arguments count.
            let arguments = list.get("ProgramArguments").and_then(|a| a.as_array()).into_iter().flatten();
            Some(list.get("Program").into_iter().chain(arguments).filter_map(|a| a.as_string().map(PathBuf::from)).filter(|p| p.is_absolute() && p.is_file()).collect::<Vec<_>>())
        };
        lists.filter_map(|e| program(e.path())).flatten().collect()
    }

    /// The programs that the files in the startup folders name.
    #[cfg(target_os = "linux")]
    pub fn startup_programs() -> Vec<PathBuf> {
        let lists = startup_folders().into_iter().chain(["/etc/xdg/autostart".into()]).filter_map(|f| std::fs::read_dir(f).ok()).flatten().flatten();
        let mut all = Vec::new();
        for text in lists.filter_map(|e| std::fs::read_to_string(e.path()).ok()) {
            let lines = text.lines().filter_map(|l| l.strip_prefix("Exec=").or_else(|| l.strip_prefix("ExecStart=")));
            // An interpreter starts the script that is named after it, so all words count.
            let words = lines.flat_map(|l| l.split_whitespace()).map(|w| PathBuf::from(w.trim_matches('"')));
            all.extend(words.filter(|p| p.is_absolute() && p.is_file()));
        }
        all
    }

    #[cfg(target_os = "macos")]
    pub fn open(target: &str) {
        let _ = Command::new("/usr/bin/open").arg(target).spawn();
    }

    #[cfg(target_os = "macos")]
    pub fn reveal(path: &Path) {
        let _ = Command::new("/usr/bin/open").arg("-R").arg(path).spawn();
    }

    #[cfg(target_os = "linux")]
    pub fn open(target: &str) {
        let _ = Command::new("xdg-open").arg(target).spawn();
    }

    #[cfg(target_os = "linux")]
    pub fn reveal(path: &Path) {
        open(&path.parent().unwrap_or(path).to_string_lossy());
    }

    #[cfg(target_os = "macos")]
    pub fn starts_with_system(on: bool) -> std::io::Result<()> {
        let folder = files::user().join("Library/LaunchAgents");
        let file = folder.join("com.ingun.antivirus.guard.plist");
        if !on {
            return std::fs::remove_file(file);
        }
        std::fs::create_dir_all(folder)?;
        let mut list = plist::Dictionary::new();
        let program = std::env::current_exe()?.to_string_lossy().into_owned();
        list.insert("Label".into(), "com.ingun.antivirus.guard".into());
        list.insert("ProgramArguments".into(), plist::Value::Array(vec![program.into(), "--guard".into()]));
        list.insert("RunAtLoad".into(), true.into());
        list.insert("ProcessType".into(), "Background".into());
        list.insert("LimitLoadToSessionType".into(), "Aqua".into());
        plist::Value::Dictionary(list).to_file_xml(file).map_err(std::io::Error::other)
    }

    #[cfg(target_os = "linux")]
    pub fn starts_with_system(on: bool) -> std::io::Result<()> {
        let folder = files::user().join(".config/autostart");
        let file = folder.join("com.ingun.antivirus.guard.desktop");
        if !on {
            return std::fs::remove_file(file);
        }
        std::fs::create_dir_all(folder)?;
        // Inside quotes these characters need a backslash, and the file needs one more for each.
        let program = own()?.to_string_lossy().chars().fold(String::new(), |mut out, c| {
            if "\"`$\\".contains(c) {
                out.push_str("\\\\");
            }
            out.push(c);
            out
        });
        // Without the program, such as after its package was removed, nothing starts.
        let there = own()?;
        let text = format!("[Desktop Entry]\nType=Application\nName=IngUn Antivirus\nTryExec={}\nExec=\"{}\" --guard\nIcon=com.ingun.antivirus\nNoDisplay=true\nX-GNOME-Autostart-enabled=true\n", there.display(), program.replace('%', "%%"));
        files::write(&file, text.as_bytes())
    }

    #[cfg(target_os = "macos")]
    pub fn programs() -> Vec<Program> {
        let folders = [PathBuf::from("/Applications"), files::user().join("Applications")];
        let apps = folders.iter().filter_map(|f| std::fs::read_dir(f).ok()).flatten().flatten();
        let program = |path: PathBuf| {
            let list = plist::Value::from_file(path.join("Contents/Info.plist")).ok()?;
            let text = |key: &str| Some(list.as_dictionary()?.get(key)?.as_string()?.to_owned());
            Some(Program { id: text("CFBundleIdentifier")?, version: text("CFBundleShortVersionString")? })
        };
        apps.filter_map(|e| program(e.path())).collect()
    }

    /// Only programs that come from their makers. Distributions close holes without changing the version, so the
    /// version of their own packages says nothing about holes.
    #[cfg(target_os = "linux")]
    pub fn programs() -> Vec<Program> {
        const KNOWN: [(&str, &str); 2] = [("google-chrome-stable", "Google Chrome"), ("microsoft-edge-stable", "Microsoft Edge")];
        let mut lines = output("/usr/bin/dpkg-query", &["-W", "-f=${db:Status-Status} ${Package} ${Version}\n"]);
        lines += &output("/usr/bin/rpm", &["-qa", "--qf", "installed %{NAME} %{VERSION}\n"]);
        let program = |line: &str| {
            let mut words = line.strip_prefix("installed ")?.split(' ');
            let (package, version) = (words.next()?, words.next()?);
            let (_, id) = KNOWN.iter().find(|(name, _)| *name == package)?;
            // Without the epoch of Debian and what the packager added.
            let version = version.split_once(':').map_or(version, |(_, v)| v).split('-').next()?;
            Some(Program { id: (*id).into(), version: version.into() })
        };
        lines.lines().filter_map(program).collect()
    }
}
