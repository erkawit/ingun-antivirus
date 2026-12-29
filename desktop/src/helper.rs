//! Deletes threats where only the administrator may, without asking for the password each time.
//!
//! The user agrees once. A copy of this program then lies where only the administrator can write, and the system
//! starts it as the administrator for one file at a time. Nothing of it runs in between.
//!
//! Every program of the user can ask it too, so it trusts nothing it is told:
//!
//!   - It only deletes what its own scan calls a threat or suspicious, with definitions that carry the project's
//!     signature. What the user trusts or excludes plays no part.
//!   - It opens the file without following links, scans what it opened, and deletes just that. A link that is
//!     put in the way in between leads nowhere.
//!   - In the folders of the system it only deletes files whose hash is known, and never one that came with the
//!     system. Rules and lists can be mistaken.
//!   - It writes no file and tells no contents. The copy for the quarantine is made by the app, as the user.
//!
//! The copy stays when the app is updated. A new `VERSION` makes the app ask for a new one, which is needed when
//! something in this file, the scanner or the format of the definitions has to change there too.

use crate::{defs, platform, scan, trust};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

const VERSION: &str = "2";

fn refused(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, why)
}

fn mark() -> PathBuf {
    system::place().with_extension("version")
}

/// Whether a file lies where only the system and its administrator write.
pub fn is_of_system(path: &Path) -> bool {
    system::is_of_system(path)
}

/// Where the helper lies.
pub fn place() -> PathBuf {
    system::place()
}

/// Whether the user has agreed already.
pub fn is_ready() -> bool {
    system::is_packaged() || system::is_known() && fs::read_to_string(mark()).is_ok_and(|v| v.trim() == VERSION)
}

/// Whether the app put the helper there, so that it can take it away again.
pub fn is_ours() -> bool {
    !system::is_packaged() && system::place().exists()
}

/// Deletes a file with the helper. Blocks.
pub fn delete(path: &Path) -> io::Result<()> {
    if !is_ready() {
        return Err(refused("the administrator has not agreed yet"));
    }
    // The helper follows no links, so it gets the real place.
    let path = path.canonicalize()?;
    system::call(&path, &defs::folder())?;
    // The file itself tells whether it worked.
    if path.symlink_metadata().is_ok() { Err(refused("the helper left the file where it is")) } else { Ok(()) }
}

/// Lets the system ask the user for the rights, and lets a copy of the app put the helper in place with them. Blocks.
pub fn ask(program: &Path) -> io::Result<()> {
    system::elevate(program, "--install-helper")?;
    if is_ready() { Ok(()) } else { Err(io::Error::other("the helper is not there")) }
}

pub fn ask_to_remove() -> io::Result<()> {
    if is_ours() { system::elevate(&platform::own()?, "--remove-helper") } else { Ok(()) }
}

/// The parts that run as the administrator. Says whether the program was started for one of them.
pub fn main(arguments: &[String]) -> bool {
    let has = |name: &str| arguments.iter().any(|a| a == name);
    let done = if system::is_helper(arguments) {
        system::serve(arguments)
    } else if has("--install-helper") {
        install()
    } else if has("--remove-helper") {
        match remove() {
            // The uninstaller runs as the user.
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied && !has("--elevated") => ask_to_remove(),
            other => other,
        }
    } else {
        return false;
    };
    if let Err(e) = done {
        eprintln!("{e}");
        std::process::exit(1);
    }
    true
}

fn install() -> io::Result<()> {
    if system::is_packaged() {
        return Ok(());
    }
    let place = system::place();
    let folder = place.parent().ok_or(io::ErrorKind::NotFound)?;
    system::make_folder(folder)?;
    let _ = fs::remove_file(mark());
    // Read and written, not copied, so that no mark of where it came from goes along.
    let program = fs::read(platform::own()?)?;
    let new = place.with_extension("new");
    let _ = fs::remove_file(&new);
    fs::write(&new, program)?;
    system::for_all(&new, true)?;
    // The old one may still be at work.
    let mut moved = fs::rename(&new, &place);
    for _ in 0..20 {
        if moved.is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
        moved = fs::rename(&new, &place);
    }
    moved?;
    system::register(&place)?;
    fs::write(mark(), VERSION)?;
    system::for_all(&mark(), false)
}

fn remove() -> io::Result<()> {
    if !is_ours() {
        return Ok(());
    }
    system::forget()?;
    let _ = fs::remove_file(mark());
    fs::remove_file(system::place())?;
    system::tidy();
    Ok(())
}

/// Scans an open file and says whether it may be deleted.
fn judge(file: fs::File, path: &Path, definitions: &Path) -> io::Result<()> {
    let list = |name: &str, most: u64| system::read(&definitions.join(name), most).ok();
    let scanner = scan::Scanner::strict(defs::Knowledge::signed(&list));
    // Somebody may make a file to trip the scanner. That is no reason to delete it.
    let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scanner.read(file, path))).map_err(|_| io::Error::other("the scanner failed at this file"))??;
    match found {
        Some(finding) if !trust::is_kept(path, finding.certain) => Ok(()),
        Some(_) => Err(refused("a file of the system")),
        None => Err(refused("nothing is wrong with this file")),
    }
}

#[cfg(unix)]
mod system {
    use super::*;
    use std::{
        ffi::{CString, OsStr},
        io::Read,
        os::{
            fd::{AsRawFd, FromRawFd, OwnedFd},
            unix::{ffi::OsStrExt, fs::MetadataExt, fs::PermissionsExt},
        },
        path::Component,
        process::{Command, Stdio},
    };

    #[cfg(target_os = "macos")]
    const LABEL: &str = "com.ingun.antivirus.helper";
    #[cfg(target_os = "macos")]
    const LIST: &str = "/Library/LaunchDaemons/com.ingun.antivirus.helper.plist";
    #[cfg(target_os = "macos")]
    const SOCKET: &str = "/var/run/com.ingun.antivirus.helper.sock";
    #[cfg(target_os = "linux")]
    const POLICY: &str = "/usr/share/polkit-1/actions/com.ingun.antivirus.remover.policy";
    #[cfg(target_os = "linux")]
    const PACKAGED: &str = "/usr/lib/ingun-antivirus/remover";

    #[cfg(target_os = "macos")]
    pub fn place() -> PathBuf {
        "/Library/PrivilegedHelperTools/com.ingun.antivirus.helper".into()
    }

    #[cfg(target_os = "linux")]
    pub fn place() -> PathBuf {
        "/usr/local/lib/ingun-antivirus/remover".into()
    }

    /// The packages of Linux bring the helper, because the administrator installs them anyway.
    pub fn is_packaged() -> bool {
        #[cfg(target_os = "linux")]
        return is_of_root(Path::new(PACKAGED)) && platform::own().is_ok_and(|p| p.starts_with("/usr/lib/ingun-antivirus"));
        #[cfg(target_os = "macos")]
        false
    }

    fn is_of_root(path: &Path) -> bool {
        path.symlink_metadata().is_ok_and(|m| m.is_file() && m.uid() == 0 && m.mode() & 0o022 == 0)
    }

    pub fn is_known() -> bool {
        #[cfg(target_os = "macos")]
        return is_of_root(&place()) && Path::new(LIST).exists();
        #[cfg(target_os = "linux")]
        return is_of_root(&place()) && Path::new(POLICY).exists();
    }

    fn run(command: &mut Command) -> io::Result<()> {
        let status = command.stdin(Stdio::null()).stdout(Stdio::null()).status()?;
        if status.success() { Ok(()) } else { Err(io::Error::other(format!("{command:?} ended with {status}"))) }
    }

    // ---- The side of the user ----

    /// polkit lets the user who sits at the computer start the helper without a password.
    #[cfg(target_os = "linux")]
    pub fn call(path: &Path, definitions: &Path) -> io::Result<()> {
        let helper = if is_packaged() { PACKAGED.into() } else { place() };
        run(Command::new("/usr/bin/pkexec").arg("--disable-internal-agent").arg(helper).arg(path).arg(definitions))
    }

    #[cfg(target_os = "linux")]
    pub fn elevate(program: &Path, what: &str) -> io::Result<()> {
        run(Command::new("/usr/bin/pkexec").arg(program).arg(what).arg("--elevated"))
    }

    /// launchd starts the helper when somebody connects.
    #[cfg(target_os = "macos")]
    pub fn call(path: &Path, definitions: &Path) -> io::Result<()> {
        use std::{io::Write, net::Shutdown, os::unix::net::UnixStream};
        let mut to = UnixStream::connect(SOCKET)?;
        to.set_read_timeout(Some(Duration::from_secs(90)))?;
        to.write_all(&[path.as_os_str().as_bytes(), b"\0", definitions.as_os_str().as_bytes()].concat())?;
        to.shutdown(Shutdown::Write)?;
        let mut answer = String::new();
        to.read_to_string(&mut answer)?;
        if answer == "ok" { Ok(()) } else { Err(refused(&answer)) }
    }

    #[cfg(target_os = "macos")]
    pub fn elevate(program: &Path, what: &str) -> io::Result<()> {
        let thai = crate::settings::Settings::load().lang != "en";
        let why = if thai { "IngUn Antivirus ขอสิทธิ์ครั้งเดียว เพื่อกักกันและลบไฟล์อันตรายในโฟลเดอร์ที่ผู้ดูแลระบบเป็นเจ้าของ" } else { "IngUn Antivirus asks once, to quarantine and delete threats in folders of the administrator." };
        run(Command::new("/usr/bin/osascript")
            .args(["-e", "on run a", "-e", "do shell script quoted form of (item 1 of a) & \" \" & (item 2 of a) & \" --elevated\" with prompt (item 3 of a) with administrator privileges", "-e", "end run"])
            .arg(program)
            .arg(what)
            .arg(why))
    }

    // ---- The side of the administrator ----

    pub fn is_helper(arguments: &[String]) -> bool {
        if cfg!(target_os = "macos") {
            return arguments.first().is_some_and(|a| a == "--helper");
        }
        // polkit knows the helper by its path and allows any arguments, so under this name it does nothing else.
        platform::own().is_ok_and(|p| p.file_name().is_some_and(|n| n == "remover"))
    }

    #[cfg(target_os = "linux")]
    pub fn serve(_: &[String]) -> io::Result<()> {
        let all: Vec<_> = std::env::args_os().skip(1).collect();
        match &all[..] {
            [path, definitions] => work(Path::new(path), Path::new(definitions)),
            _ => Err(refused("a file and the folder of the definitions are needed")),
        }
    }

    #[cfg(target_os = "macos")]
    pub fn serve(_: &[String]) -> io::Result<()> {
        use std::{io::Write, os::unix::net::UnixStream};
        // The connection is the standard input.
        let mut from = UnixStream::from(unsafe { OwnedFd::from_raw_fd(libc::dup(0)) });
        from.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut asked = Vec::new();
        (&mut from).take(16 << 10).read_to_end(&mut asked)?;
        let path = |b: &[u8]| PathBuf::from(OsStr::from_bytes(b));
        let done = match &asked.split(|b| *b == 0).collect::<Vec<_>>()[..] {
            [file, definitions] => work(&path(file), &path(definitions)),
            _ => Err(refused("a file and the folder of the definitions are needed")),
        };
        from.write_all(done.map_or_else(|e| e.to_string(), |()| "ok".into()).as_bytes())
    }

    fn open_in(folder: &OwnedFd, name: &OsStr, flags: i32) -> io::Result<OwnedFd> {
        let name = CString::new(name.as_bytes())?;
        let file = unsafe { libc::openat(folder.as_raw_fd(), name.as_ptr(), flags | libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC) };
        if file < 0 { Err(io::Error::last_os_error()) } else { Ok(unsafe { OwnedFd::from_raw_fd(file) }) }
    }

    /// The folder of a file, reached step by step without a link.
    fn reach(path: &Path) -> io::Result<(OwnedFd, &OsStr)> {
        let mut steps = path.components();
        if steps.next() != Some(Component::RootDir) {
            return Err(refused("not a whole path"));
        }
        let mut folder = OwnedFd::from(fs::File::open("/")?);
        let mut steps = steps.peekable();
        while let Some(step) = steps.next() {
            let Component::Normal(name) = step else { return Err(refused("not a plain path")) };
            if steps.peek().is_none() {
                return Ok((folder, name));
            }
            folder = open_in(&folder, name, libc::O_DIRECTORY)?;
        }
        Err(refused("not a file"))
    }

    fn open(path: &Path) -> io::Result<(OwnedFd, &OsStr, fs::File)> {
        let (folder, name) = reach(path)?;
        // Not waiting, in case somebody put a pipe there.
        let file = fs::File::from(open_in(&folder, name, libc::O_NONBLOCK)?);
        if !file.metadata()?.is_file() {
            return Err(refused("not a file"));
        }
        Ok((folder, name, file))
    }

    pub fn read(path: &Path, most: u64) -> io::Result<Vec<u8>> {
        let mut data = Vec::new();
        open(path)?.2.take(most).read_to_end(&mut data)?;
        Ok(data)
    }

    pub(super) fn work(path: &Path, definitions: &Path) -> io::Result<()> {
        let (folder, name, file) = open(path)?;
        let about = file.metadata()?;
        judge(file, path, definitions)?;
        platform::end_programs(path);
        // Still the same one in that folder?
        let now = open_in(&folder, name, libc::O_NONBLOCK).map(fs::File::from)?.metadata()?;
        if (now.dev(), now.ino()) != (about.dev(), about.ino()) {
            return Err(refused("the file was exchanged"));
        }
        let name = CString::new(name.as_bytes())?;
        if unsafe { libc::unlinkat(folder.as_raw_fd(), name.as_ptr(), 0) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }

    pub fn is_of_system(path: &Path) -> bool {
        !path.starts_with("/usr/local") && ["/usr", "/bin", "/sbin", "/lib", "/lib64", "/etc", "/boot", "/System", "/private/etc"].iter().any(|f| path.starts_with(f))
    }

    /// Fails when the folder belongs to anybody else, who could exchange the helper there.
    pub fn make_folder(folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        for folder in folder.ancestors() {
            let about = folder.symlink_metadata()?;
            if about.uid() != 0 || !about.is_dir() || about.mode() & 0o002 != 0 {
                return Err(refused(&format!("{} is not only for the administrator", folder.display())));
            }
        }
        for_all(folder, true)
    }

    pub fn for_all(path: &Path, starts: bool) -> io::Result<()> {
        fs::set_permissions(path, fs::Permissions::from_mode(if starts { 0o755 } else { 0o644 }))
    }

    #[cfg(target_os = "linux")]
    pub fn register(_: &Path) -> io::Result<()> {
        fs::write(POLICY, include_str!("../package/linux/com.ingun.antivirus.remover.policy").replace(PACKAGED, &place().to_string_lossy()))?;
        for_all(Path::new(POLICY), false)
    }

    #[cfg(target_os = "linux")]
    pub fn forget() -> io::Result<()> {
        fs::remove_file(POLICY)
    }

    #[cfg(target_os = "macos")]
    fn stop() {
        let _ = Command::new("/bin/launchctl").args(["bootout", &format!("system/{LABEL}")]).stderr(Stdio::null()).status();
    }

    #[cfg(target_os = "macos")]
    pub fn register(place: &Path) -> io::Result<()> {
        stop();
        let text = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>{LABEL}</string>
<key>ProgramArguments</key><array><string>{}</string><string>--helper</string></array>
<key>Sockets</key><dict><key>Listener</key><dict><key>SockPathName</key><string>{SOCKET}</string><key>SockPathMode</key><integer>438</integer></dict></dict>
<key>inetdCompatibility</key><dict><key>Wait</key><false/></dict>
</dict></plist>
"#,
            place.display()
        );
        fs::write(LIST, text)?;
        for_all(Path::new(LIST), false)?;
        run(Command::new("/bin/launchctl").args(["bootstrap", "system", LIST]))
    }

    #[cfg(target_os = "macos")]
    pub fn forget() -> io::Result<()> {
        fs::remove_file(LIST)?;
        stop();
        Ok(())
    }

    pub fn tidy() {
        if cfg!(target_os = "linux") {
            let _ = fs::remove_dir(place().parent().unwrap_or(&place()));
        }
    }
}

#[cfg(windows)]
mod system {
    use super::*;
    use std::{
        ffi::c_void,
        io::Read,
        os::windows::{fs::OpenOptionsExt, io::AsRawHandle, process::CommandExt},
        process::Command,
    };
    use windows::{
        Win32::{
            Foundation::{CloseHandle, ERROR_SERVICE_ALREADY_RUNNING, GENERIC_READ, HANDLE},
            Storage::FileSystem::{
                DELETE, FILE_DISPOSITION_FLAG_DELETE, FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE, FILE_DISPOSITION_FLAG_POSIX_SEMANTICS, FILE_DISPOSITION_INFO, FILE_DISPOSITION_INFO_EX, FILE_DISPOSITION_INFO_EX_FLAGS,
                FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, FileDispositionInfo, FileDispositionInfoEx, GETFINALPATHNAMEBYHANDLE_FLAGS, GetFinalPathNameByHandleW, SetFileInformationByHandle,
            },
            System::{
                Services::*,
                SystemInformation::{GetSystemDirectoryW, GetSystemWindowsDirectoryW},
                Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
            },
            UI::{
                Shell::{CSIDL_PROGRAM_FILES, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, SHGetFolderPathW, ShellExecuteExW},
                WindowsAndMessaging::SW_HIDE,
            },
        },
        core::{HSTRING, PCWSTR, PWSTR, w},
    };

    const NAME: PCWSTR = w!("IngUnAntivirusHelper");

    fn text(buffer: &[u16]) -> PathBuf {
        PathBuf::from(String::from_utf16_lossy(&buffer[..buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len())]))
    }

    /// Asked of Windows itself. The environment belongs to the user, who must not choose where the helper lies.
    pub fn place() -> PathBuf {
        let mut buffer = [0; 260];
        let _ = unsafe { SHGetFolderPathW(None, CSIDL_PROGRAM_FILES as i32, None, 0, &mut buffer) };
        text(&buffer).join(r"IngUn Antivirus Helper\IngUnAntivirusHelper.exe")
    }

    pub fn is_packaged() -> bool {
        false
    }

    /// An open handle to a service or their manager.
    struct Service(SC_HANDLE);

    impl Drop for Service {
        fn drop(&mut self) {
            let _ = unsafe { CloseServiceHandle(self.0) };
        }
    }

    fn manager(rights: u32) -> io::Result<Service> {
        Ok(Service(unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), rights) }?))
    }

    fn service(rights: u32) -> io::Result<Service> {
        Ok(Service(unsafe { OpenServiceW(manager(SC_MANAGER_CONNECT)?.0, NAME, rights) }?))
    }

    pub fn is_known() -> bool {
        place().is_file() && service(SERVICE_START | SERVICE_QUERY_STATUS).is_ok()
    }

    // ---- The side of the user ----

    pub fn call(path: &Path, definitions: &Path) -> io::Result<()> {
        let service = service(SERVICE_START | SERVICE_QUERY_STATUS)?;
        let (path, definitions) = (HSTRING::from(path.as_os_str()), HSTRING::from(definitions.as_os_str()));
        let arguments = [PCWSTR(path.as_ptr()), PCWSTR(definitions.as_ptr())];
        let wait = |most: u32, over: &mut dyn FnMut() -> io::Result<bool>| {
            for _ in 0..most {
                if over()? {
                    return Ok(());
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(io::Error::new(io::ErrorKind::TimedOut, "the helper does not answer"))
        };
        // It takes one file at a time, and another part of the app may be faster.
        wait(1200, &mut || match unsafe { StartServiceW(service.0, Some(&arguments)) } {
            Ok(()) => Ok(true),
            Err(e) if e.code() == ERROR_SERVICE_ALREADY_RUNNING.to_hresult() => Ok(false),
            Err(e) => Err(e.into()),
        })?;
        wait(1200, &mut || {
            let mut status = SERVICE_STATUS::default();
            unsafe { QueryServiceStatus(service.0, &mut status) }?;
            Ok(status.dwCurrentState == SERVICE_STOPPED || path_is_gone(&path))
        })
    }

    fn path_is_gone(path: &HSTRING) -> bool {
        Path::new(&path.to_os_string()).symlink_metadata().is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
    }

    /// Starts a program as the administrator, for which Windows asks the user, and waits for its end.
    pub fn elevate(program: &Path, what: &str) -> io::Result<()> {
        let (program, arguments) = (HSTRING::from(program.as_os_str()), HSTRING::from(format!("{what} --elevated")));
        let mut about = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            lpVerb: w!("runas"),
            lpFile: PCWSTR(program.as_ptr()),
            lpParameters: PCWSTR(arguments.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        let mut code = 1;
        unsafe {
            ShellExecuteExW(&mut about)?;
            WaitForSingleObject(about.hProcess, INFINITE);
            let _ = GetExitCodeProcess(about.hProcess, &mut code);
            let _ = CloseHandle(about.hProcess);
        }
        if code == 0 { Ok(()) } else { Err(io::Error::other(format!("{what} ended with {code}"))) }
    }

    // ---- The side of the administrator ----

    pub fn is_helper(arguments: &[String]) -> bool {
        arguments.first().is_some_and(|a| a == "--helper")
    }

    pub fn serve(_: &[String]) -> io::Result<()> {
        let table = [SERVICE_TABLE_ENTRYW { lpServiceName: PWSTR(NAME.0.cast_mut()), lpServiceProc: Some(service_main) }, SERVICE_TABLE_ENTRYW::default()];
        Ok(unsafe { StartServiceCtrlDispatcherW(table.as_ptr()) }?)
    }

    /// It is over in a moment, so nothing can stop it.
    unsafe extern "system" fn control(_: u32) {}

    unsafe extern "system" fn service_main(count: u32, arguments: *mut PWSTR) {
        let Ok(handle) = (unsafe { RegisterServiceCtrlHandlerW(NAME, Some(control)) }) else { return };
        let say = |state, code| {
            let status = SERVICE_STATUS { dwServiceType: SERVICE_WIN32_OWN_PROCESS, dwCurrentState: state, dwWin32ExitCode: code, ..Default::default() };
            let _ = unsafe { SetServiceStatus(handle, &status) };
        };
        say(SERVICE_RUNNING, 0);
        // The first one is the name of the service.
        let all: Vec<PathBuf> = (1..count as usize).filter_map(|i| Some(unsafe { (*arguments.add(i)).to_string() }.ok()?.into())).collect();
        let done = std::panic::catch_unwind(|| match &all[..] {
            [path, definitions] => work(path, definitions),
            _ => Err(refused("a file and the folder of the definitions are needed")),
        });
        let code = match done {
            Ok(Ok(())) => 0,
            Ok(Err(e)) => e.raw_os_error().map_or(5, |c| c as u32),
            Err(_) => 1,
        };
        say(SERVICE_STOPPED, code);
    }

    /// Opens a file on a drive of this computer, if nothing on the way is a link.
    fn open(path: &Path, rights: u32) -> io::Result<fs::File> {
        let plain = path.to_str().map(|p| p.strip_prefix(r"\\?\").unwrap_or(p)).ok_or_else(|| refused("not a plain path"))?;
        let bytes = plain.as_bytes();
        // Never a computer in the network, to which Windows would introduce itself.
        if bytes.len() < 4 || !bytes[0].is_ascii_alphabetic() || &bytes[1..3] != br":\" {
            return Err(refused("not a drive of this computer"));
        }
        let whole = format!(r"\\?\{plain}");
        let file = fs::File::options().access_mode(GENERIC_READ.0 | rights).share_mode(FILE_SHARE_READ.0).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0).open(&whole)?;
        let mut buffer = vec![0; 32 << 10];
        let length = unsafe { GetFinalPathNameByHandleW(HANDLE(file.as_raw_handle()), &mut buffer, GETFINALPATHNAMEBYHANDLE_FLAGS(0)) } as usize;
        let real = String::from_utf16_lossy(buffer.get(..length).unwrap_or_default());
        if real.to_lowercase() != whole.to_lowercase() {
            return Err(refused("a link is on the way"));
        }
        if !file.metadata()?.is_file() {
            return Err(refused("not a file"));
        }
        Ok(file)
    }

    pub fn read(path: &Path, most: u64) -> io::Result<Vec<u8>> {
        let mut data = Vec::new();
        open(path, 0)?.take(most).read_to_end(&mut data)?;
        Ok(data)
    }

    fn work(path: &Path, definitions: &Path) -> io::Result<()> {
        // Nobody can write to it or exchange it while it is open like this.
        let file = open(path, DELETE.0)?;
        judge(file.try_clone()?, path, definitions)?;
        let mut done = delete_open(&file);
        for _ in 0..15 {
            if done.is_ok() {
                break;
            }
            // Windows does not delete a program that runs, and lets go of its file a moment after its end.
            platform::end_programs(path);
            std::thread::sleep(Duration::from_millis(200));
            done = delete_open(&file);
        }
        done
    }

    fn delete_open(file: &fs::File) -> io::Result<()> {
        let handle = HANDLE(file.as_raw_handle());
        let new = FILE_DISPOSITION_INFO_EX { Flags: FILE_DISPOSITION_INFO_EX_FLAGS(FILE_DISPOSITION_FLAG_DELETE.0 | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS.0 | FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE.0) };
        // For file systems that do not know the new way.
        let old = FILE_DISPOSITION_INFO { DeleteFile: true };
        unsafe {
            SetFileInformationByHandle(handle, FileDispositionInfoEx, (&raw const new).cast::<c_void>(), size_of_val(&new) as u32)
                .or_else(|_| SetFileInformationByHandle(handle, FileDispositionInfo, (&raw const old).cast::<c_void>(), size_of_val(&old) as u32))?;
        }
        Ok(())
    }

    pub fn is_of_system(path: &Path) -> bool {
        let mut buffer = [0; 260];
        unsafe { GetSystemWindowsDirectoryW(Some(&mut buffer)) };
        let small = |p: &Path| p.to_string_lossy().trim_start_matches(r"\\?\").to_lowercase();
        Path::new(&small(path)).starts_with(small(&text(&buffer)))
    }

    /// Folders in Program Files are for the administrator only, whoever asks.
    pub fn make_folder(folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)
    }

    pub fn for_all(_: &Path, _: bool) -> io::Result<()> {
        Ok(())
    }

    pub fn register(place: &Path) -> io::Result<()> {
        let line: Vec<u16> = format!("\"{}\" --helper", place.display()).encode_utf16().chain([0]).collect();
        let line = PCWSTR(line.as_ptr());
        let show = w!("IngUn Antivirus Helper");
        let (kind, start, none) = (SERVICE_WIN32_OWN_PROCESS, SERVICE_DEMAND_START, PCWSTR::null());
        match service(SERVICE_CHANGE_CONFIG) {
            Ok(old) => unsafe { ChangeServiceConfigW(old.0, kind, start, SERVICE_ERROR_NORMAL, line, none, None, none, none, none, show) }?,
            Err(_) => drop(Service(unsafe { CreateServiceW(manager(SC_MANAGER_CONNECT | SC_MANAGER_CREATE_SERVICE)?.0, NAME, show, SERVICE_ALL_ACCESS, kind, start, SERVICE_ERROR_NORMAL, line, none, None, none, none, none) }?)),
        }
        // As usual, and those who sit at the computer (IU) may start it (RP).
        let mut buffer = [0; 260];
        unsafe { GetSystemDirectoryW(Some(&mut buffer)) };
        let rights = "D:(A;;CCLCSWRPWPDTLOCRRC;;;SY)(A;;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;BA)(A;;CCLCSWRPLOCRRC;;;IU)";
        let mut command = Command::new(text(&buffer).join("sc.exe"));
        platform::quietly(command.args(["sdset", "IngUnAntivirusHelper"]).raw_arg(rights));
        let done = command.output()?;
        if done.status.success() { Ok(()) } else { Err(io::Error::other(String::from_utf8_lossy(&done.stdout).into_owned())) }
    }

    pub fn forget() -> io::Result<()> {
        Ok(unsafe { DeleteService(service(SERVICE_ALL_ACCESS)?.0) }?)
    }

    pub fn tidy() {
        let _ = fs::remove_dir(place().parent().unwrap_or(&place()));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn only_threats_are_deleted_and_no_link_is_followed() {
        let folder = std::env::temp_dir().canonicalize().unwrap().join(format!("ingun-helper-{}", std::process::id()));
        fs::create_dir_all(folder.join("real")).unwrap();
        let sample = [r"X5O!P%@AP[4\PZX54(P^)7CC)7}$EICAR", "-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*"].concat();
        let (bad, fine) = (folder.join("real/bad.com"), folder.join("real/fine.txt"));
        fs::write(&bad, sample).unwrap();
        fs::write(&fine, "hello").unwrap();
        std::os::unix::fs::symlink(folder.join("real"), folder.join("link")).unwrap();
        std::os::unix::fs::symlink(&bad, folder.join("link.com")).unwrap();
        let none = folder.join("no definitions");
        for path in [fine.clone(), folder.join("link/bad.com"), folder.join("link.com"), folder.join("real/../real/bad.com"), folder.join("real"), "real/bad.com".into()] {
            assert!(system::work(&path, &none).is_err(), "{}", path.display());
        }
        assert!(bad.exists() && fine.exists());
        system::work(&bad, &none).unwrap();
        assert!(!bad.exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn folders_of_the_system() {
        assert!(system::is_of_system(Path::new("/usr/bin/a")) && system::is_of_system(Path::new("/etc/a")));
        assert!(!system::is_of_system(Path::new("/usr/local/bin/a")) && !system::is_of_system(Path::new("/opt/a")) && !system::is_of_system(Path::new("/usrx/a")));
    }
}
