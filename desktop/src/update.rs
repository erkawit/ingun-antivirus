//! New versions of the app: what the latest one is, fetching it, and putting it in place.
//!
//! The list of versions and the files come from the project's releases over HTTPS. The list only counts with the
//! signature of a key that is kept outside GitHub (`signed.rs`), and a file only runs when its size and SHA-256 are
//! those in the list.

use crate::{
    fetch::{self, curl},
    files,
    signed::{self, By},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
/// No update is larger than this, whatever the list says.
const LARGEST: u64 = 200 << 20;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub sha256: String,
}

/// The latest release, as `package/update.py` describes it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Release {
    pub version: String,
    /// The oldest version without a known security problem. Older ones have to update.
    pub safe: String,
    pub date: String,
    /// What changed, by language and part of the app.
    pub notes: Value,
    pub files: HashMap<String, Asset>,
}

fn number(version: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = version.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

fn older(a: &str, b: &str) -> bool {
    matches!((number(a), number(b)), (Some(a), Some(b)) if a < b)
}

impl Release {
    pub fn is_new(&self) -> bool {
        older(VERSION, &self.version)
    }

    /// This version has a security problem that the release fixes.
    pub fn is_urgent(&self) -> bool {
        self.is_new() && older(VERSION, &self.safe)
    }

    /// The file for this computer, if its description makes sense.
    pub fn asset(&self) -> Option<&Asset> {
        let plain = |n: &str| !n.is_empty() && !n.starts_with('.') && n.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
        self.files.get(system::kind()).filter(|a| plain(&a.name) && (1..=LARGEST).contains(&a.size) && a.sha256.len() == 64)
    }
}

/// Asks for the latest release. Blocks. Also gives the list as it came, with its signature.
pub fn check(folder: &Path) -> io::Result<(Release, Vec<u8>)> {
    let base = fetch::base("latest").ok_or_else(|| io::Error::other("no place to ask"))?;
    fs::create_dir_all(folder)?;
    let list = folder.join("latest");
    let text = fetch::small(&format!("{base}/update.signed"), &list, 1 << 20);
    let _ = fs::remove_file(&list);
    let text = text?;
    Ok((serde_json::from_slice(signed::open(&text, By::Release)?)?, text))
}

pub fn folder() -> PathBuf {
    files::home().join("update")
}

/// The latest release as it was known last.
pub const FILE: &str = "release.json";
/// The same with its signature. On Linux the administrator's part of an update checks it again.
const SIGNED: &str = "release.signed";

/// Asks for the latest release and remembers it. Blocks.
pub fn look() -> io::Result<Release> {
    let release = check(&files::home().join("update.check"));
    let _ = fs::remove_dir_all(files::home().join("update.check"));
    let (release, text) = release?;
    // An old list has a good signature too. Somebody could show it to hide that there is something newer.
    if older(&release.version, &files::load::<Release>(FILE).version) {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "this list is older than the one before"));
    }
    files::save(FILE, &release);
    if cfg!(target_os = "linux") {
        files::write(&files::home().join(SIGNED), &text)?;
    }
    Ok(release)
}

/// Fetches the file of a release and keeps it for later. Blocks, and says how many bytes there are.
/// It ends early when the answer is no.
pub fn load(folder: &Path, release: &Release, mut say: impl FnMut(u64) -> bool) -> io::Result<()> {
    // The version is in the address, so a release made meanwhile cannot be mixed up with this one.
    let base = fetch::base(&format!("v{}", release.version));
    let (Some(base), Some(asset)) = (base, release.asset()) else { return Err(io::Error::other("no file for this system")) };
    clear(folder);
    fs::create_dir_all(folder)?;
    let part = folder.join("part");
    let mut transfer = curl(&format!("{base}/{}", asset.name), &part, asset.size).spawn()?;
    let ended = loop {
        if let Some(status) = transfer.try_wait()? {
            break status;
        }
        if !say(part.metadata().map_or(0, |m| m.len())) {
            let _ = transfer.kill();
            let _ = transfer.wait();
            clear(folder);
            return Err(io::ErrorKind::Interrupted.into());
        }
        std::thread::sleep(Duration::from_millis(250));
    };
    if !ended.success() {
        return Err(io::Error::other(format!("curl ended with {ended}")));
    }
    verify(&mut File::open(&part)?, asset).inspect_err(|_| clear(folder))?;
    fs::rename(&part, folder.join(&asset.name))?;
    // Written last: the release counts as loaded once this is there.
    fs::write(folder.join("release.json"), serde_json::to_vec(release)?)
}

fn verify(file: &mut File, asset: &Asset) -> io::Result<()> {
    let mut hash = Sha256::new();
    let (mut size, mut block) = (0, vec![0; 64 * 1024]);
    while size <= asset.size {
        let read = file.read(&mut block)?;
        if read == 0 {
            break;
        }
        size += read as u64;
        hash.update(&block[..read]);
    }
    let hash: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if size == asset.size && hash.eq_ignore_ascii_case(&asset.sha256) { Ok(()) } else { Err(io::Error::new(io::ErrorKind::InvalidData, "the file is not the one in the list")) }
}

/// The release that was loaded before and still waits to be installed.
pub fn waiting(folder: &Path) -> Option<Release> {
    system::tidy();
    let release: Release = serde_json::from_slice(&fs::read(folder.join("release.json")).ok()?).ok()?;
    let there = release.is_new() && release.asset().is_some_and(|a| folder.join(&a.name).metadata().is_ok_and(|m| m.len() == a.size));
    if !there {
        clear(folder);
    }
    there.then_some(release)
}

/// The folder holds nothing but updates.
pub fn clear(folder: &Path) {
    let _ = fs::remove_dir_all(folder);
}

/// Which of the files of a release is for this copy of the app.
pub fn kind() -> &'static str {
    system::kind()
}

#[cfg(target_os = "macos")]
pub use system::{beside, place};
#[cfg(target_os = "linux")]
pub use system::install_package;

/// What to do once the app has ended.
pub type Next = Option<Command>;

/// Puts a loaded release in place, or gets everything ready for that. Blocks.
pub fn install(folder: &Path, release: &Release) -> io::Result<Next> {
    let asset = release.asset().ok_or_else(|| io::Error::other("no file for this system"))?;
    let path = folder.join(&asset.name);
    let mut held = system::hold(&path)?;
    if let Err(e) = verify(&mut held, asset) {
        // Windows deletes no file that is still open.
        drop(held);
        clear(folder);
        return Err(e);
    }
    system::install(&path, held)
}

/// A new version waits for the one that started it to end.
pub fn wait_for_old() {
    if let Some(id) = std::env::args().find_map(|a| a.strip_prefix("--after=")?.parse().ok()) {
        system::wait(id);
    }
}

#[cfg(windows)]
mod system {
    use super::*;
    use std::os::windows::{fs::OpenOptionsExt};
    use windows::{
        Win32::{
            Foundation::CloseHandle,
            System::{
                Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
                Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
            },
        },
        core::w,
    };

    /// The folder of an installation, as the installer noted it.
    fn installed(root: HKEY) -> Option<PathBuf> {
        let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\IngUn Antivirus_is1");
        let mut text = [0_u16; 1024];
        let mut size = size_of_val(&text) as u32;
        let read = unsafe { RegGetValueW(root, key, w!("InstallLocation"), RRF_RT_REG_SZ, None, Some(text.as_mut_ptr().cast()), Some(&mut size)) };
        let end = text.iter().position(|c| *c == 0)?;
        read.is_ok().then(|| PathBuf::from(String::from_utf16_lossy(&text[..end])))
    }

    /// Whether the running app is the one installed there.
    fn is_ours(root: HKEY) -> bool {
        let own = std::env::current_exe().ok().and_then(|p| p.parent()?.canonicalize().ok());
        own.is_some() && installed(root).and_then(|p| p.canonicalize().ok()) == own
    }

    pub fn kind() -> &'static str {
        if is_ours(HKEY_CURRENT_USER) || is_ours(HKEY_LOCAL_MACHINE) { "windows" } else { "windows-portable" }
    }

    /// Opens a file and keeps others from changing it.
    pub fn hold(path: &Path) -> io::Result<File> {
        const READ_ONLY_FOR_OTHERS: u32 = 1;
        File::options().read(true).share_mode(READ_ONLY_FOR_OTHERS).open(path)
    }

    pub fn install(path: &Path, held: File) -> io::Result<Next> {
        if kind() == "windows" {
            // It shows how far it is, puts the new version in place and opens it (setup.rs).
            Command::new(path).arg("/AUTO=1").spawn()?;
            return Ok(None);
        }
        // A running program cannot be written to, but it can be moved out of the way.
        let own = std::env::current_exe()?;
        let (new, old) = (own.with_extension("new"), own.with_extension("old"));
        fs::copy(path, &new)?;
        drop(held);
        let _ = fs::remove_file(&old);
        fs::rename(&own, &old)?;
        if let Err(e) = fs::rename(&new, &own) {
            let _ = fs::rename(&old, &own);
            return Err(e);
        }
        let mut next = Command::new(own);
        next.arg(format!("--after={}", std::process::id()));
        Ok(Some(next))
    }

    pub fn tidy() {
        if let Ok(own) = std::env::current_exe() {
            let _ = fs::remove_file(own.with_extension("old"));
        }
    }

    pub fn wait(id: u32) {
        unsafe {
            if let Ok(process) = OpenProcess(PROCESS_SYNCHRONIZE, false, id) {
                WaitForSingleObject(process, 15_000);
                let _ = CloseHandle(process);
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::*;

    pub fn kind() -> &'static str {
        "macos"
    }

    pub fn hold(path: &Path) -> io::Result<File> {
        File::open(path)
    }

    fn run(command: &mut Command) -> io::Result<()> {
        let status = command.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status()?;
        if status.success() { Ok(()) } else { Err(io::Error::other(format!("{command:?} ended with {status}"))) }
    }

    /// Lets go of the disk image however the work ends.
    struct Mounted(PathBuf);

    impl Drop for Mounted {
        fn drop(&mut self) {
            let _ = run(Command::new("/usr/bin/hdiutil").args(["detach", "-force"]).arg(&self.0));
        }
    }

    /// Where the new app is made complete before it takes the place of the old one.
    pub fn beside(app: &Path) -> PathBuf {
        app.with_file_name(".new IngUn Antivirus.app")
    }

    /// Copies an app bundle over another one, or to where none was.
    pub fn place(source: &Path, app: &Path) -> io::Result<()> {
        let (new, old) = (beside(app), app.with_file_name(".old IngUn Antivirus.app"));
        for left in [&new, &old] {
            if left.exists() {
                fs::remove_dir_all(left)?;
            }
        }
        // The user has already let macOS open this copy, so the installed one does not ask again.
        let copied = run(Command::new("/usr/bin/ditto").arg("--noqtn").arg(source).arg(&new)).and_then(|()| run(Command::new("/usr/bin/codesign").args(["--verify", "--strict"]).arg(&new)));
        if let Err(e) = copied {
            let _ = fs::remove_dir_all(&new);
            return Err(e);
        }
        if app.exists() {
            fs::rename(app, &old).inspect_err(|_| drop(fs::remove_dir_all(&new)))?;
        }
        if let Err(e) = fs::rename(&new, app) {
            let _ = fs::rename(&old, app);
            let _ = fs::remove_dir_all(&new);
            return Err(e);
        }
        let _ = fs::remove_dir_all(old);
        Ok(())
    }

    pub fn install(path: &Path, _held: File) -> io::Result<Next> {
        let own = std::env::current_exe()?;
        let app = own.ancestors().nth(3).filter(|p| p.extension().is_some_and(|e| e == "app")).ok_or_else(|| io::Error::other("not in an app bundle"))?;
        let mount = path.with_extension("mounted");
        fs::create_dir_all(&mount)?;
        run(Command::new("/usr/bin/hdiutil").args(["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint"]).arg(&mount).arg(path))?;
        let mounted = Mounted(mount);
        place(&mounted.0.join("IngUn Antivirus.app"), app)?;
        let mut next = Command::new("/bin/sh");
        next.args(["-c", "while kill -0 $0 2>/dev/null; do sleep 0.2; done; exec /usr/bin/open \"$1\""]).arg(std::process::id().to_string()).arg(app);
        Ok(Some(next))
    }

    pub fn tidy() {}

    pub fn wait(_: u32) {}
}

#[cfg(target_os = "linux")]
mod system {
    use super::*;
    use crate::platform;
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};

    /// How this copy came here. The packages leave a file with their kind next to the program.
    fn package() -> &'static str {
        let beside = platform::own().ok().and_then(|p| fs::read_to_string(p.with_file_name("package")).ok()).unwrap_or_default();
        match beside.trim() {
            "deb" => "deb",
            "rpm" => "rpm",
            _ => "tar",
        }
    }

    pub fn kind() -> &'static str {
        match (package(), cfg!(target_arch = "aarch64")) {
            ("deb", false) => "linux-deb-x64",
            ("deb", true) => "linux-deb-arm64",
            ("rpm", false) => "linux-rpm-x64",
            ("rpm", true) => "linux-rpm-arm64",
            (_, false) => "linux-tar-x64",
            (_, true) => "linux-tar-arm64",
        }
    }

    pub fn hold(path: &Path) -> io::Result<File> {
        File::open(path)
    }

    fn run(command: &mut Command) -> io::Result<()> {
        let status = command.status()?;
        if status.success() { Ok(()) } else { Err(io::Error::other(format!("{command:?} ended with {status}"))) }
    }

    pub fn install(path: &Path, held: File) -> io::Result<Next> {
        let own = platform::own()?;
        if package() == "tar" {
            unpack(path, held, &own)?;
        } else {
            // The system asks for the password of the administrator.
            run(Command::new("/usr/bin/pkexec").arg(&own).arg("--install-package").arg(path).arg(files::home().join(SIGNED)))?;
        }
        let mut next = Command::new(own);
        next.arg(format!("--after={}", std::process::id()));
        Ok(Some(next))
    }

    /// Replaces the program. The one that runs keeps its old file until it ends.
    fn unpack(path: &Path, held: File, own: &Path) -> io::Result<()> {
        let new = own.with_extension("new");
        let done = (|| {
            run(Command::new("tar").args(["-xzO", "ingun-antivirus/ingun-antivirus"]).stdin(held).stdout(File::create(&new)?))?;
            fs::set_permissions(&new, fs::Permissions::from_mode(0o755))?;
            fs::rename(&new, own)
        })();
        done.inspect_err(|e| {
            let _ = fs::remove_file(&new);
            eprintln!("could not unpack {}: {e}", path.display());
        })
    }

    /// The part of an update that runs as the administrator. It trusts nothing it is given: any program of the user
    /// could have changed the files since they were checked. So it copies the package to where only the administrator
    /// can write, and checks signature, version and contents again.
    pub fn install_package(package: &Path, list: &Path) -> io::Result<()> {
        let mut text = Vec::new();
        File::open(list)?.take(1 << 20).read_to_end(&mut text)?;
        let release: Release = serde_json::from_slice(signed::open(&text, By::Release)?)?;
        if !release.is_new() {
            return Err(io::Error::other("this version is not newer"));
        }
        let asset = release.asset().ok_or_else(|| io::Error::other("no file for this system"))?;
        let folder = PathBuf::from(format!("/var/tmp/ingun-antivirus-{}", std::process::id()));
        // Fails when it is there already, whoever made it.
        fs::DirBuilder::new().mode(0o700).create(&folder)?;
        let copy = folder.join(&asset.name);
        let done = (|| {
            io::copy(&mut File::open(package)?.take(asset.size + 1), &mut File::create(&copy)?)?;
            verify(&mut File::open(&copy)?, asset)?;
            match self::package() {
                "deb" => run(Command::new("/usr/bin/dpkg").env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin").arg("--install").arg(&copy)),
                "rpm" => run(Command::new("/usr/bin/rpm").env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin").arg("--upgrade").arg(&copy)),
                _ => Err(io::Error::other("this copy is not from a package")),
            }
        })();
        let _ = fs::remove_dir_all(&folder);
        done
    }

    pub fn tidy() {}

    pub fn wait(id: u32) {
        for _ in 0..150 {
            if !Path::new(&format!("/proc/{id}")).exists() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(version: &str, safe: &str) -> Release {
        Release { version: version.into(), safe: safe.into(), ..Release::default() }
    }

    #[test]
    fn versions_are_compared_by_number() {
        assert!(older("0.9.0", "0.10.0") && older("0.3.2", "1.0.0"));
        assert!(!older("1.0.0", "1.0.0") && !older("1.0.1", "1.0.0"));
        assert!(!older("0.3.2", "newest") && !older("0.3.2", "9.9") && !older("0.3.2", ""));
    }

    #[test]
    fn only_a_version_with_a_known_hole_must_update() {
        assert!(!release(VERSION, VERSION).is_new());
        assert!(release("99.0.0", VERSION).is_new() && !release("99.0.0", VERSION).is_urgent());
        assert!(release("99.0.1", "99.0.0").is_urgent());
        assert!(!release("0.0.1", "99.0.0").is_urgent(), "there must be something to update to");
    }

    #[test]
    fn a_file_name_cannot_leave_the_folder() {
        let with = |name: &str| {
            let asset = Asset { name: name.into(), size: 5, sha256: "0".repeat(64) };
            Release { files: [(system::kind().to_owned(), asset)].into(), ..Release::default() }.asset().is_some()
        };
        assert!(with("IngUn-Antivirus-Setup-x64.exe"));
        assert!(!with("../setup.exe") && !with(r"a\b.exe") && !with("") && !with("..") && !with("a b"));
    }

    #[test]
    fn a_changed_file_is_refused() {
        let path = std::env::temp_dir().join(format!("ingun-update-{}", std::process::id()));
        fs::write(&path, "hello").unwrap();
        let mut asset = Asset { name: "a".into(), size: 5, sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824".into() };
        assert!(verify(&mut File::open(&path).unwrap(), &asset).is_ok());
        fs::write(&path, "hellO").unwrap();
        assert!(verify(&mut File::open(&path).unwrap(), &asset).is_err());
        fs::write(&path, "hello!").unwrap();
        assert!(verify(&mut File::open(&path).unwrap(), &asset).is_err());
        asset.sha256.clear();
        assert!(verify(&mut File::open(&path).unwrap(), &asset).is_err());
        let _ = fs::remove_file(path);
    }

    /// Without this the app would take itself for the portable one and never run the setup program.
    #[test]
    fn the_setup_program_is_known_by_its_name() {
        let (script, own) = (include_str!("../package/windows.iss"), include_str!("update.rs"));
        let id = script.lines().find_map(|l| l.strip_prefix("AppId=")).unwrap();
        assert!(own.contains(&format!(r"CurrentVersion\Uninstall\{id}_is1")) && script.contains(&format!(r"CurrentVersion\Uninstall\{id}_is1")));
    }

    #[test]
    fn the_notes_belong_to_this_version() {
        let release: Release = serde_json::from_str(include_str!("../package/release.json")).unwrap();
        assert_eq!(release.version, VERSION);
        assert!(!older(&release.version, &release.safe));
        for lang in ["th", "en"] {
            assert!(release.notes[lang].as_array().is_some_and(|parts| !parts.is_empty()));
        }
    }
}
