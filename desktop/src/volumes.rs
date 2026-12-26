//! The drives of the computer: what is there, what it is called, and what was plugged in.

use crate::files;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Built in.
    Disk,
    /// Thumb drives, memory cards and disks on a cable.
    External,
    /// Discs, and images of discs that Windows opens as one.
    Disc,
    /// Disk images on macOS.
    Image,
    Network,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drive {
    /// Stays the same when the drive comes back at another place.
    pub id: String,
    pub path: PathBuf,
    pub name: String,
    pub kind: Kind,
    pub size: u64,
    pub free: u64,
}

impl Drive {
    /// Whether it can bring files from another computer.
    pub fn is_visitor(&self) -> bool {
        matches!(self.kind, Kind::External | Kind::Disc)
    }
}

/// Tests bring a folder whose subfolders stand for drives.
fn pretended() -> Option<Vec<PathBuf>> {
    let folder = cfg!(feature = "testing").then(|| std::env::var_os("INGUN_DRIVES")).flatten()?;
    let mut all: Vec<_> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).collect();
    all.sort();
    Some(all)
}

/// Where the drives are. Quick enough to be asked every few seconds, and it wakes no disk.
pub fn places() -> Vec<PathBuf> {
    pretended().unwrap_or_else(system::places)
}

pub fn about(place: &Path) -> Option<Drive> {
    if pretended().is_some() {
        let name = place.file_name()?.to_string_lossy().into_owned();
        return Some(Drive { id: name.clone(), path: place.into(), name, kind: Kind::External, size: 8 << 30, free: 3 << 30 });
    }
    system::about(place)
}

pub fn all() -> Vec<Drive> {
    places().iter().filter_map(|p| about(p)).collect()
}

/// What the last scan of a drive said.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Visit {
    pub time: u64,
    pub files: u64,
    pub found: u64,
}

const VISITS: &str = "drives.json";

pub fn visits() -> HashMap<String, Visit> {
    files::load(VISITS)
}

pub fn remember(drive: &Drive, visit: Visit) {
    let _turn = files::turn("drives");
    let mut all = visits();
    all.insert(drive.id.clone(), visit);
    // The oldest one makes room.
    while all.len() > 200 {
        let Some(oldest) = all.iter().min_by_key(|(_, v)| v.time).map(|(id, _)| id.clone()) else { break };
        all.remove(&oldest);
    }
    files::save(VISITS, &all);
}

#[cfg(windows)]
mod system {
    use super::*;
    use std::sync::Once;
    use windows::{
        Win32::{
            Foundation::CloseHandle,
            Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW, OPEN_EXISTING},
            System::{
                Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SetErrorMode},
                IO::DeviceIoControl,
                Ioctl::{IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_DEVICE_DESCRIPTOR, STORAGE_PROPERTY_QUERY, StorageDeviceProperty},
            },
        },
        core::HSTRING,
    };

    // The results of GetDriveTypeW.
    const REMOVABLE: u32 = 2;
    const FIXED: u32 = 3;
    const REMOTE: u32 = 4;
    const DISC: u32 = 5;

    fn kind(root: &HSTRING) -> u32 {
        unsafe { GetDriveTypeW(root) }
    }

    /// Name and number. Nothing when the drive is empty, such as a card reader without a card.
    fn label(root: &HSTRING) -> Option<(String, u32)> {
        static QUIET: Once = Once::new();
        // Otherwise Windows may ask the user to insert a disk.
        QUIET.call_once(|| {
            let _ = unsafe { SetErrorMode(SEM_FAILCRITICALERRORS) };
        });
        let (mut name, mut serial) = ([0_u16; 261], 0);
        unsafe { GetVolumeInformationW(root, Some(&mut name), Some(&mut serial), None, None, None) }.ok()?;
        let end = name.iter().position(|c| *c == 0).unwrap_or(0);
        Some((String::from_utf16_lossy(&name[..end]), serial))
    }

    pub fn places() -> Vec<PathBuf> {
        let mask = unsafe { GetLogicalDrives() };
        // A and B are floppy drives, which make a noise when they are asked.
        let roots = (2..26).filter(|n| mask >> n & 1 == 1).map(|n| format!("{}:\\", char::from(b'A' + n)));
        roots
            .filter(|root| {
                let root = HSTRING::from(root);
                match kind(&root) {
                    FIXED | REMOTE => true,
                    REMOVABLE | DISC => label(&root).is_some(),
                    _ => false,
                }
            })
            .map(PathBuf::from)
            .collect()
    }

    /// Whether a disk is on a cable. To Windows such a disk is as fixed as one inside.
    fn is_on_cable(root: &str) -> bool {
        // 1394, USB, SD and MMC of STORAGE_BUS_TYPE.
        const CABLES: [i32; 4] = [4, 7, 12, 13];
        let device = HSTRING::from(format!(r"\\.\{}", root.trim_end_matches('\\')));
        unsafe {
            // Without any rights, which is enough for the question and needs no administrator.
            let Ok(handle) = CreateFileW(&device, 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, Default::default(), None) else { return false };
            let query = STORAGE_PROPERTY_QUERY { PropertyId: StorageDeviceProperty, QueryType: PropertyStandardQuery, ..Default::default() };
            // As u64, so that the structure is where it has to be in memory.
            let mut answer = [0_u64; 128];
            let mut size = 0;
            let done = DeviceIoControl(
                handle,
                IOCTL_STORAGE_QUERY_PROPERTY,
                Some((&raw const query).cast()),
                size_of_val(&query) as u32,
                Some(answer.as_mut_ptr().cast()),
                size_of_val(&answer) as u32,
                Some(&mut size),
                None,
            );
            let _ = CloseHandle(handle);
            done.is_ok() && size as usize >= size_of::<STORAGE_DEVICE_DESCRIPTOR>() && CABLES.contains(&(*answer.as_ptr().cast::<STORAGE_DEVICE_DESCRIPTOR>()).BusType.0)
        }
    }

    pub fn about(place: &Path) -> Option<Drive> {
        let text = place.to_string_lossy();
        let root = HSTRING::from(&*text);
        let letter = text.trim_end_matches('\\').to_owned();
        let kind = match kind(&root) {
            // A network drive that is away can take a minute to say so. It is not asked.
            REMOTE => return Some(Drive { id: letter.clone(), path: place.into(), name: letter, kind: Kind::Network, size: 0, free: 0 }),
            REMOVABLE => Kind::External,
            DISC => Kind::Disc,
            _ if is_on_cable(&text) => Kind::External,
            _ => Kind::Disk,
        };
        let (name, serial) = label(&root)?;
        let (mut size, mut free) = (0, 0);
        let _ = unsafe { GetDiskFreeSpaceExW(&root, Some(&mut free), Some(&mut size), None) };
        Some(Drive { id: format!("{serial:08x}"), path: place.into(), name: if name.is_empty() { letter } else { format!("{name} ({letter})") }, kind, size, free })
    }
}

#[cfg(unix)]
fn space(place: &Path) -> (u64, u64) {
    use std::os::unix::ffi::OsStrExt;
    let Ok(path) = std::ffi::CString::new(place.as_os_str().as_bytes()) else { return (0, 0) };
    let mut about = std::mem::MaybeUninit::<libc::statvfs>::zeroed();
    // The fields have another width on each system.
    #[allow(clippy::unnecessary_cast)]
    unsafe {
        if libc::statvfs(path.as_ptr(), about.as_mut_ptr()) != 0 {
            return (0, 0);
        }
        let about = about.assume_init();
        let block = about.f_frsize as u64;
        (about.f_blocks as u64 * block, about.f_bavail as u64 * block)
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    pub fn places() -> Vec<PathBuf> {
        let folder = Path::new("/Volumes");
        let own = folder.metadata().map_or(0, |m| m.dev());
        // The system disk is a link there. A folder on the same disk is a leftover and no drive.
        let is_drive = |p: &PathBuf| p.symlink_metadata().is_ok_and(|m| m.is_dir() && m.dev() != own) && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'));
        let mut all: Vec<_> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).filter(is_drive).collect();
        all.sort();
        all.insert(0, "/".into());
        all
    }

    pub fn about(place: &Path) -> Option<Drive> {
        let text = place.to_string_lossy();
        let answer = plist::Value::from_reader_xml(crate::platform::output("/usr/sbin/diskutil", &["info", "-plist", &text]).as_bytes()).ok();
        let list = answer.as_ref().and_then(|a| a.as_dictionary());
        let words = |key: &str| list.and_then(|l| l.get(key)?.as_string()).unwrap_or_default().to_owned();
        let is = |key: &str| list.and_then(|l| l.get(key)?.as_boolean());
        let kind = if place == Path::new("/") {
            Kind::Disk
        } else if words("DeviceNode").is_empty() {
            // It knows no device behind it.
            Kind::Network
        } else if words("BusProtocol") == "Disk Image" {
            Kind::Image
        } else if !words("OpticalMediaType").is_empty() {
            Kind::Disc
        } else if is("RemovableMediaOrExternalDevice") == Some(true) || is("Internal") == Some(false) {
            Kind::External
        } else {
            Kind::Disk
        };
        let name = Some(words("VolumeName")).filter(|n| !n.is_empty()).or_else(|| Some(place.file_name()?.to_string_lossy().into_owned())).unwrap_or_else(|| "Mac".into());
        let id = Some(words("VolumeUUID")).filter(|i| !i.is_empty()).unwrap_or_else(|| text.into_owned());
        let (size, free) = space(place);
        Some(Drive { id, path: place.into(), name, kind, size, free })
    }
}

#[cfg(target_os = "linux")]
mod system {
    use super::*;

    const NETWORK: [&str; 6] = ["nfs", "nfs4", "cifs", "smb3", "fuse.sshfs", "fuse.rclone"];

    /// Where something is mounted, the device or address, and its file system.
    #[derive(Debug, PartialEq)]
    pub(super) struct Mount {
        pub place: PathBuf,
        pub source: String,
        pub system: String,
    }

    /// Spaces and a few other characters are written as `\040`.
    fn plain(text: &str) -> String {
        let (bytes, mut out, mut at) = (text.as_bytes(), Vec::new(), 0);
        while at < bytes.len() {
            let code = (bytes[at] == b'\\').then(|| u8::from_str_radix(text.get(at + 1..at + 4)?, 8).ok()).flatten();
            out.push(code.unwrap_or(bytes[at]));
            at += if code.is_some() { 4 } else { 1 };
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    /// Reads /proc/self/mountinfo. Every device counts once, although it may be mounted at several places.
    pub(super) fn mounts(list: &str) -> Vec<Mount> {
        let mut all: Vec<Mount> = Vec::new();
        for line in list.lines() {
            let Some((before, after)) = line.split_once(" - ") else { continue };
            let (Some(place), mut after) = (before.split(' ').nth(4), after.split(' ')) else { continue };
            let (Some(system), Some(source)) = (after.next(), after.next()) else { continue };
            let (place, source) = (plain(place), plain(source));
            let within = |folders: &[&str]| folders.iter().any(|f| Path::new(&place).starts_with(f));
            let device = source.starts_with("/dev/") && !source.starts_with("/dev/loop") && system != "squashfs" && !within(&["/boot", "/efi", "/etc", "/snap", "/var/snap", "/var/lib/docker", "/var/lib/containers"]);
            if place == "/" || (device || NETWORK.contains(&system)) && all.iter().all(|m| m.source != source) {
                all.push(Mount { place: place.into(), source, system: system.into() });
            }
        }
        all.sort_by(|a, b| a.place.cmp(&b.place));
        all.dedup_by(|a, b| a.place == b.place);
        all
    }

    fn now() -> Vec<Mount> {
        mounts(&std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default())
    }

    pub fn places() -> Vec<PathBuf> {
        now().into_iter().map(|m| m.place).collect()
    }

    /// Whether a device is on a cable or in a card slot.
    fn is_on_cable(source: &str) -> bool {
        let Some(name) = Path::new(source).canonicalize().ok().and_then(|p| Some(p.file_name()?.to_owned())) else { return false };
        let Ok(device) = Path::new("/sys/class/block").join(name).canonicalize() else { return false };
        let says = |folder: &Path, file: &str, word: &str| std::fs::read_to_string(folder.join(file)).is_ok_and(|t| t.trim() == word);
        // A partition is a folder in that of its disk.
        let disks = [Some(device.as_path()), device.parent()];
        device.to_string_lossy().contains("/usb") || disks.into_iter().flatten().any(|d| says(d, "removable", "1") || says(d, "device/type", "SD"))
    }

    pub fn about(place: &Path) -> Option<Drive> {
        let mount = now().into_iter().find(|m| m.place == place)?;
        let kind = if place == Path::new("/") {
            Kind::Disk
        } else if NETWORK.contains(&mount.system.as_str()) {
            Kind::Network
        } else if mount.source.starts_with("/dev/sr") {
            Kind::Disc
        } else if ["/media", "/run/media"].iter().any(|p| place.starts_with(p)) || is_on_cable(&mount.source) {
            // Desktops put what the user plugs in there.
            Kind::External
        } else {
            Kind::Disk
        };
        // A server that is away would keep us waiting.
        let (size, free) = if kind == Kind::Network { (0, 0) } else { space(place) };
        let name = place.file_name().map_or_else(|| "Linux".into(), |n| n.to_string_lossy().into_owned());
        Some(Drive { id: format!("{name} {size}"), path: place.into(), name, kind, size, free })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drives_of_this_computer_are_known() {
        let all = all();
        assert!(!all.is_empty() && all.iter().any(|d| d.kind == Kind::Disk), "{all:?}");
        assert!(all.iter().filter(|d| d.kind == Kind::Disk).all(|d| d.size > 0 && d.free <= d.size && !d.name.is_empty()), "{all:?}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn mounts_are_read() {
        let list = r"22 1 259:2 / / rw,relatime shared:1 - ext4 /dev/nvme0n1p2 rw
23 22 0:21 / /proc rw - proc proc rw
24 22 259:1 / /boot/efi rw - vfat /dev/nvme0n1p1 rw
25 22 7:1 / /snap/core/1 ro - squashfs /dev/loop1 ro
26 22 8:17 / /media/me/MY\040STICK rw - vfat /dev/sdb1 rw
27 22 8:17 / /mnt/again rw - vfat /dev/sdb1 rw
28 22 0:60 / /mnt/share rw - cifs //server/share rw";
        let found: Vec<_> = system::mounts(list).into_iter().map(|m| m.place.to_string_lossy().into_owned()).collect();
        assert_eq!(found, ["/", "/media/me/MY STICK", "/mnt/share"]);
    }
}
