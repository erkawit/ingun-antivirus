//! Worms that travel on thumb drives. They hide what is on the drive and put something with the same name in its place,
//! mostly a shortcut that starts the worm and then opens the real folder. They are old, but still go around.
//!
//! No single file tells: the shortcut is new on each drive. What tells is how the top folder of the drive looks. So the
//! results are never certain, and nothing here is taken away without the user.

use crate::{
    defs::Level,
    files,
    rules::plain,
    scan::Finding,
    settings::Settings,
    trust::{self, Maker},
    volumes::{self, Drive, Kind},
};
use std::{
    io::{self, Read},
    path::{Path, PathBuf},
};

/// The names of all that is found here begin with it.
pub const NAME: &str = "Usb.";

/// What a drive has at its top.
struct Entry {
    path: PathBuf,
    /// In small letters, as the systems that these worms are made for compare names.
    name: String,
    folder: bool,
    /// The marks of the file system. Not every system can tell.
    hidden: bool,
    system: bool,
}

impl Entry {
    fn extension(&self) -> &str {
        self.name.rsplit_once('.').map_or("", |(_, e)| e)
    }

    fn stem(&self) -> &str {
        self.name.rsplit_once('.').map_or(&self.name, |(s, _)| s)
    }

    fn is_blank(&self) -> bool {
        self.folder && self.name.chars().all(|c| c.is_whitespace() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{3164}' | '\u{feff}'))
    }

    /// Systems hide these themselves.
    fn is_usual(&self) -> bool {
        const ALL: [&str; 19] = [
            "system volume information", "$recycle.bin", "recycler", "recycled", "desktop.ini", "thumbs.db", "autorun.inf", "wpsettings.dat", "indexervolumeguid", "bootmgr", "bootmgr.efi", "boot", "efi", "bootsect.bak", "recovery",
            "pagefile.sys", "swapfile.sys", "hiberfil.sys", "msocache",
        ];
        self.name.starts_with('.') || self.name.starts_with("found.0") || ALL.contains(&self.name.as_str())
    }
}

fn entries(root: &Path) -> Vec<Entry> {
    let entry = |e: std::fs::DirEntry| {
        let kind = e.file_type().ok().filter(|k| k.is_dir() || k.is_file())?;
        let (hidden, system) = system::marks(&e.path()).unwrap_or_default();
        Some(Entry { path: e.path(), name: e.file_name().to_string_lossy().to_lowercase(), folder: kind.is_dir(), hidden, system })
    };
    std::fs::read_dir(root).into_iter().flatten().flatten().filter_map(entry).collect()
}

const STARTS: [&str; 17] = ["exe", "scr", "pif", "com", "bat", "cmd", "vbs", "vbe", "js", "jse", "wsf", "wsh", "hta", "ps1", "dll", "cpl", "msi"];

/// A shortcut that starts a program of Windows that runs commands. One to a folder or a document has no need for it.
fn is_launcher(data: &[u8]) -> bool {
    const ALL: [&str; 11] = ["cmd.exe", "%comspec%", "wscript", "cscript", "powershell", "pwsh", "mshta", "rundll32", "regsvr32", "msiexec", "conhost"];
    // Names are in it in one or two bytes for each letter. Without the zeros both look the same.
    let text = plain(data);
    data.starts_with(&[0x4c, 0, 0, 0, 1, 0x14, 2, 0]) && ALL.iter().any(|w| text.windows(w.len()).any(|t| t == w.as_bytes()))
}

fn head(path: &Path) -> Vec<u8> {
    let mut data = Vec::new();
    if let Ok(file) = std::fs::File::open(path) {
        let _ = file.take(256 << 10).read_to_end(&mut data);
    }
    data
}

/// The programs that an autorun.inf starts. Many only give the drive a name or an icon.
fn autorun(text: &str) -> Vec<String> {
    let line = |line: &str| {
        let (key, value) = line.split_once('=')?;
        let key = key.trim().to_lowercase();
        let starts = key == "open" || key == "shellexecute" || key.starts_with("shell\\") && key.ends_with("command");
        let value = value.trim();
        let program = value.strip_prefix('"').map_or_else(|| value.split_whitespace().next(), |v| v.split('"').next())?;
        (starts && !program.is_empty()).then(|| program.trim_start_matches([',', '.', '\\', '/']).replace('\\', "/"))
    };
    text.lines().filter_map(line).collect()
}

fn judge(all: &[Entry]) -> Vec<(PathBuf, Level, &'static str)> {
    let mut out: Vec<(PathBuf, Level, &'static str)> = Vec::new();
    let signed = |path: &Path| trust::maker(path) != Maker::Nobody;
    for entry in all.iter().filter(|e| !e.folder) {
        let twin = |name: &str| all.iter().find(|o| o.path != entry.path && o.name == name && !o.is_usual());
        if entry.extension() == "lnk" {
            // "photos.lnk" for "photos", and "bill.pdf.lnk" for "bill.pdf".
            let in_place_of_hidden = twin(entry.stem()).is_some_and(|o| o.hidden);
            if in_place_of_hidden || is_launcher(&head(&entry.path)) {
                out.push((entry.path.clone(), if in_place_of_hidden { Level::Threat } else { Level::Suspicious }, "Usb.ShortcutWorm"));
            }
        } else if entry.name == "autorun.inf" {
            let text = String::from_utf8_lossy(&head(&entry.path)).replace('\0', "");
            let programs = autorun(&text);
            let root = entry.path.parent().unwrap_or(&entry.path);
            let there: Vec<PathBuf> = programs.iter().map(|p| root.join(p)).filter(|p| p.is_file()).collect();
            // Drives with a program of their maker start it this way too, but those are signed.
            if !programs.is_empty() && !(there.len() == programs.len() && there.iter().all(|p| signed(p))) {
                out.push((entry.path.clone(), Level::Suspicious, "Usb.Autorun"));
                out.extend(there.into_iter().filter(|p| !signed(p)).map(|p| (p, Level::Suspicious, "Usb.AutorunProgram")));
            }
        } else if STARTS.contains(&entry.extension()) {
            let in_place_of_hidden = twin(entry.stem()).is_some_and(|o| o.folder && o.hidden);
            if (in_place_of_hidden || entry.hidden && !entry.is_usual()) && !signed(&entry.path) {
                out.push((entry.path.clone(), if in_place_of_hidden { Level::Threat } else { Level::Suspicious }, if in_place_of_hidden { "Usb.FolderImpostor" } else { "Usb.HiddenProgram" }));
            }
        }
    }
    out.sort_by(|a, b| (&a.0, b.1).cmp(&(&b.0, a.1)));
    out.dedup_by(|a, b| a.0 == b.0);
    out
}

/// What looks like a worm at the top of a drive.
pub fn look(drive: &Drive) -> Vec<Finding> {
    if drive.kind != Kind::External {
        return Vec::new();
    }
    let settings = Settings::load();
    let finding = |(path, level, name): (PathBuf, Level, &str)| {
        let sha256 = files::sha256(&path).ok()?;
        (!settings.trusted.contains(&sha256) && !settings.is_excluded(&path)).then(|| Finding { path, level, name: name.into(), inside: String::new(), sha256, certain: false, kept: false })
    };
    judge(&entries(&drive.path)).into_iter().filter_map(finding).collect()
}

/// What of the user's was hidden: both marks at once, which nobody sets by hand, or something else has its name.
fn concealed(all: &[Entry]) -> Vec<&Entry> {
    let replaced = |e: &Entry| all.iter().any(|o| !o.folder && o.stem() == e.name && (o.extension() == "lnk" || STARTS.contains(&o.extension())));
    // A program that is hidden is more likely the worm.
    all.iter().filter(|e| e.hidden && !e.is_usual() && (e.folder || !STARTS.contains(&e.extension()) && e.extension() != "lnk") && (e.system || e.is_blank() || replaced(e))).collect()
}

/// The names of the files and folders that were hidden.
pub fn hidden(drive: &Drive) -> Vec<String> {
    if drive.kind != Kind::External {
        return Vec::new();
    }
    let mut names: Vec<_> = concealed(&entries(&drive.path)).iter().filter_map(|e| Some(e.path.file_name()?.to_string_lossy().into_owned())).collect();
    names.sort();
    names
}

/// Takes the marks away, so that the user sees the files again. Only when asked, only at the top of a drive that is
/// plugged in now, and nothing in a file changes. Returns how many are seen again.
pub fn show(place: &Path) -> io::Result<usize> {
    let drive = volumes::places().iter().any(|p| p == place).then(|| volumes::about(place)).flatten().filter(|d| d.kind == Kind::External).ok_or(io::ErrorKind::NotFound)?;
    let all = entries(&drive.path);
    let mut done = 0;
    for entry in concealed(&all) {
        system::show(&entry.path)?;
        done += 1;
    }
    Ok(done)
}

#[cfg(windows)]
mod system {
    use std::{io, os::windows::fs::MetadataExt, path::Path};
    use windows::{
        Win32::Storage::FileSystem::{FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_SYSTEM, FILE_FLAGS_AND_ATTRIBUTES, SetFileAttributesW},
        core::HSTRING,
    };

    pub fn marks(path: &Path) -> Option<(bool, bool)> {
        let marks = path.symlink_metadata().ok()?.file_attributes();
        Some((marks & FILE_ATTRIBUTE_HIDDEN.0 != 0, marks & FILE_ATTRIBUTE_SYSTEM.0 != 0))
    }

    pub fn show(path: &Path) -> io::Result<()> {
        // Only those that can be set. A folder brings others that Windows does not take back.
        const SETTABLE: u32 = 0x1 | 0x20 | 0x2000;
        let left = path.symlink_metadata()?.file_attributes() & SETTABLE;
        // Nothing at all has a mark of its own.
        let left = FILE_FLAGS_AND_ATTRIBUTES(if left == 0 { 0x80 } else { left });
        Ok(unsafe { SetFileAttributesW(&HSTRING::from(path.as_os_str()), left) }?)
    }
}

#[cfg(target_os = "macos")]
mod system {
    use std::{ffi::CString, io, os::macos::fs::MetadataExt, os::unix::ffi::OsStrExt, path::Path};

    /// macOS shows the mark for hidden, and says nothing of the one for the system.
    pub fn marks(path: &Path) -> Option<(bool, bool)> {
        let hidden = path.symlink_metadata().ok()?.st_flags() & libc::UF_HIDDEN != 0;
        Some((hidden, hidden))
    }

    pub fn show(path: &Path) -> io::Result<()> {
        let flags = path.symlink_metadata()?.st_flags() & !libc::UF_HIDDEN;
        let path = CString::new(path.as_os_str().as_bytes())?;
        if unsafe { libc::lchflags(path.as_ptr(), flags) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }
}

#[cfg(target_os = "linux")]
mod system {
    use std::{fs::File, io, os::fd::AsRawFd, path::Path};

    // From linux/msdos_fs.h. Drives with FAT answer, and with newer kernels those with exFAT.
    const GET: u32 = 0x8004_7210;
    const SET: u32 = 0x4004_7211;
    const HIDDEN: u32 = 2;
    const SYSTEM: u32 = 4;

    fn read(file: &File) -> io::Result<u32> {
        let mut marks = 0_u32;
        if unsafe { libc::ioctl(file.as_raw_fd(), GET as _, &raw mut marks) } == 0 { Ok(marks) } else { Err(io::Error::last_os_error()) }
    }

    pub fn marks(path: &Path) -> Option<(bool, bool)> {
        let marks = read(&File::open(path).ok()?).ok()?;
        Some((marks & HIDDEN != 0, marks & SYSTEM != 0))
    }

    pub fn show(path: &Path) -> io::Result<()> {
        let file = File::open(path)?;
        let marks = read(&file)? & !(HIDDEN | SYSTEM);
        if unsafe { libc::ioctl(file.as_raw_fd(), SET as _, &raw const marks) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(target: &str) -> Vec<u8> {
        let wide: Vec<u8> = target.encode_utf16().flat_map(u16::to_le_bytes).collect();
        [&[0x4c, 0, 0, 0, 1, 0x14, 2, 0][..], &[0; 68], &wide].concat()
    }

    struct Stick(PathBuf);

    impl Stick {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("ingun-usb-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&root).unwrap();
            Self(root)
        }

        fn put(&self, name: &str, data: impl AsRef<[u8]>) {
            std::fs::write(self.0.join(name), data).unwrap();
        }

        /// The marks are given, because not every file system of a test has them.
        fn found(&self, hidden: &[&str]) -> Vec<(String, Level, &'static str)> {
            judge(&self.entries(hidden)).into_iter().map(|(p, l, n)| (p.file_name().unwrap().to_string_lossy().into_owned(), l, n)).collect()
        }

        fn entries(&self, hidden: &[&str]) -> Vec<Entry> {
            let mut all = entries(&self.0);
            all.iter_mut().filter(|e| hidden.contains(&e.name.as_str())).for_each(|e| (e.hidden, e.system) = (true, true));
            all
        }
    }

    impl Drop for Stick {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn worms_are_seen() {
        let stick = Stick::new("worm");
        for folder in ["Photos", "\u{a0}", "Work", "System Volume Information"] {
            std::fs::create_dir(stick.0.join(folder)).unwrap();
        }
        stick.put("Photos.lnk", link("folder"));
        stick.put("STICK (8GB).lnk", link(r"C:\Windows\System32\CMD.exe /c start x.vbs"));
        stick.put("Work.exe", "MZ");
        stick.put("x.vbs", "x");
        stick.put("autorun.inf", "[autorun]\r\nopen=run\\me.exe /s\r\nicon=a.ico");
        let hidden = ["photos", "\u{a0}", "work", "x.vbs", "system volume information"];
        let found = stick.found(&hidden);
        let has = |name: &str, level, what| found.contains(&(name.to_owned(), level, what));
        assert!(has("Photos.lnk", Level::Threat, "Usb.ShortcutWorm"), "{found:?}");
        assert!(has("STICK (8GB).lnk", Level::Suspicious, "Usb.ShortcutWorm"));
        assert!(has("Work.exe", Level::Threat, "Usb.FolderImpostor"));
        assert!(has("x.vbs", Level::Suspicious, "Usb.HiddenProgram"));
        assert!(has("autorun.inf", Level::Suspicious, "Usb.Autorun"));
        assert_eq!(found.len(), 5);
        let all = stick.entries(&hidden);
        let mut names: Vec<_> = concealed(&all).iter().map(|e| e.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["photos", "work", "\u{a0}"]);
    }

    #[test]
    fn usual_drives_are_fine() {
        let stick = Stick::new("fine");
        for folder in ["setup", "Photos", "System Volume Information"] {
            std::fs::create_dir(stick.0.join(folder)).unwrap();
        }
        stick.put("setup.exe", "MZ");
        stick.put("Photos.lnk", link(r"D:\Photos"));
        stick.put("autorun.inf", "[autorun]\nlabel=Mine\nicon=a.ico");
        stick.put(".hidden", "x");
        assert_eq!(stick.found(&["system volume information"]), []);
        assert!(concealed(&stick.entries(&["system volume information", ".hidden"])).is_empty());
    }

    #[test]
    fn autorun_is_read() {
        assert_eq!(autorun("[AutoRun]\nOpen = \"a b.exe\" -x\nshell\\open\\Command=.\\c\\d.exe\nshell\\open=Open\nicon=x"), ["a b.exe", "c/d.exe"]);
    }

    #[test]
    fn only_drives_are_touched() {
        assert!(show(&std::env::temp_dir()).is_err());
    }
}
