//! Keeps threats where they can do no harm, until the user deletes them or takes them back.

use crate::{
    files, helper, platform,
    scan::{Finding, Scanner},
    settings, trust, usb, window,
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

const LIST: &str = "quarantine.json";
/// Turns the contents into something that no system starts and no other scanner reports.
const MASK: u8 = 0xa5;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub time: u64,
    pub size: u64,
    #[serde(flatten)]
    pub finding: Finding,
    /// Newer definitions say that it is harmless.
    #[serde(default)]
    pub cleared: bool,
}

pub fn list() -> Vec<Item> {
    files::load(LIST)
}

fn place(id: &str) -> PathBuf {
    files::home().join("quarantine").join(id)
}

fn copy(from: &Path, to: &Path) -> io::Result<u64> {
    let (mut from, mut to) = (File::open(from)?, File::options().write(true).create_new(true).open(to)?);
    let mut block = vec![0; 128 << 10];
    let mut size = 0;
    loop {
        let read = from.read(&mut block)?;
        if read == 0 {
            break;
        }
        block[..read].iter_mut().for_each(|b| *b ^= MASK);
        to.write_all(&block[..read])?;
        size += read as u64;
    }
    to.sync_all()?;
    Ok(size)
}

/// Without files of the system the computer may not start again. So this asks anew, whatever the scan said.
fn refuse_system(finding: &Finding) -> io::Result<()> {
    if trust::is_kept(&finding.path, finding.certain) { Err(io::Error::new(io::ErrorKind::Unsupported, "a file of the system")) } else { Ok(()) }
}

/// Reads what is in quarantine as it was.
struct Unmasked(File);

impl Read for Unmasked {
    fn read(&mut self, block: &mut [u8]) -> io::Result<usize> {
        let read = self.0.read(block)?;
        block[..read].iter_mut().for_each(|b| *b ^= MASK);
        Ok(read)
    }
}

/// Looks again at all that was found, because newer definitions correct mistakes of older ones.
pub fn review(scanner: &Scanner) {
    // Worms on drives were not found by their contents, so looking at those again says nothing.
    for finding in window::waiting().into_iter().filter(|f| !f.name.starts_with(usb::NAME)) {
        if let Ok(None) = scanner.file(&finding.path) {
            settings::note("cleared", &finding.name, &finding.path.to_string_lossy());
        }
    }
    let judge = |item: &Item| {
        // What was in an archive was not judged by the archive's own hash alone.
        if !item.finding.inside.is_empty() || item.finding.name.starts_with(usb::NAME) {
            return None;
        }
        let name = item.finding.path.file_name()?.to_string_lossy().into_owned();
        scanner.contents(&name, Unmasked(File::open(place(&item.id)).ok()?)).ok()
    };
    // Reading them can take a while, so nobody has to wait for it.
    let new: Vec<_> = list().iter().filter_map(|i| Some((i.id.clone(), judge(i)?))).collect();
    let _turn = files::turn("quarantine");
    let mut items = list();
    let mut changed = false;
    for (id, hit) in new {
        let Some(item) = items.iter_mut().find(|i| i.id == id) else { continue };
        changed |= item.cleared != hit.is_none();
        item.cleared = hit.is_none();
        if let Some((level, name, certain)) = hit.filter(|(_, name, _)| *name != item.finding.name) {
            (item.finding.level, item.finding.name, item.finding.certain) = (level, name, certain);
            changed = true;
        }
    }
    if changed {
        files::save(LIST, &items);
    }
}

/// Moves a file into quarantine. A program that runs from it is ended first.
pub fn take(finding: &Finding) -> io::Result<Item> {
    refuse_system(finding)?;
    let _turn = files::turn("quarantine");
    fs::create_dir_all(files::home().join("quarantine"))?;
    let mut items = list();
    let id = (0..).map(|n| format!("{:x}-{n}", files::now())).find(|id| !place(id).exists()).unwrap_or_default();
    let kept = place(&id);
    let size = copy(&finding.path, &kept).inspect_err(|_| drop(fs::remove_file(&kept)))?;
    if let Err(e) = remove(&finding.path) {
        let _ = fs::remove_file(kept);
        return Err(e);
    }
    let item = Item { id, time: files::now(), size, finding: finding.clone(), cleared: false };
    items.push(item.clone());
    files::save(LIST, &items);
    settings::note("quarantined", &finding.name, &finding.path.to_string_lossy());
    Ok(item)
}

/// Deletes a file that was found, without keeping a copy. A program that runs from it is ended first.
pub fn delete(finding: &Finding) -> io::Result<()> {
    // Another file may have taken its place since the scan.
    if !finding.sha256.is_empty() && files::sha256(&finding.path)? != finding.sha256 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "this is no longer the file that was found"));
    }
    refuse_system(finding)?;
    remove(&finding.path)?;
    settings::note("deleted", &finding.name, &finding.path.to_string_lossy());
    Ok(())
}

/// Why something did not work, in a word that the window has a text for.
pub fn reason(e: &io::Error) -> &'static str {
    match e.kind() {
        io::ErrorKind::PermissionDenied if !helper::is_ready() => "rights",
        io::ErrorKind::NotFound => "gone",
        io::ErrorKind::InvalidData => "changed",
        io::ErrorKind::ReadOnlyFilesystem => "readonly",
        io::ErrorKind::Unsupported => "system",
        _ => "failed",
    }
}

/// Ends the programs that run from a file and deletes it, with the rights of the administrator if it needs them.
fn remove(path: &Path) -> io::Result<()> {
    let ended = platform::end_programs(path);
    let mut removed = unlink(path);
    // Windows lets go of the file of an ended program after a moment.
    for _ in 0..if ended > 0 { 10 } else { 3 } {
        match &removed {
            Err(e) if ended > 0 || e.kind() != io::ErrorKind::PermissionDenied => {}
            _ => break,
        }
        std::thread::sleep(Duration::from_millis(200));
        removed = unlink(path);
    }
    match removed {
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied && helper::is_ready() => helper::delete(path).inspect_err(|e| eprintln!("the helper could not delete {}: {e}", path.display())),
        other => other,
    }
}

fn unlink(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if cfg!(windows) && e.kind() == io::ErrorKind::PermissionDenied => {
            // Files that are marked as read-only cannot be deleted on Windows.
            let mut rights = path.metadata()?.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            rights.set_readonly(false);
            fs::set_permissions(path, rights).map_err(|_| e)?;
            fs::remove_file(path)
        }
        other => other,
    }
}

/// Puts a file back where it was and trusts it from now on.
pub fn restore(id: &str) -> io::Result<PathBuf> {
    let _turn = files::turn("quarantine");
    let mut items = list();
    let at = items.iter().position(|i| i.id == id).ok_or(io::ErrorKind::NotFound)?;
    let item = &items[at];
    let wanted = &item.finding.path;
    let name = wanted.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let free = |folder: &Path| (0..).map(|n| folder.join(if n == 0 { name.clone() } else { format!("{n}-{name}") })).find(|p| !p.exists()).unwrap_or_default();
    let mut target = free(wanted.parent().filter(|p| p.is_dir()).unwrap_or(&files::user()));
    // Before the file is there, so that the guard does not take it again.
    let mut settings = settings::Settings::load();
    if !settings.trusted.contains(&item.finding.sha256) {
        settings.trusted.push(item.finding.sha256.clone());
        settings.save();
    }
    if let Err(e) = copy(&place(id), &target) {
        let _ = fs::remove_file(&target);
        // The helper only deletes. What came from a folder of the administrator goes to the folder of the user.
        if e.kind() != io::ErrorKind::PermissionDenied {
            return Err(e);
        }
        target = free(&files::user());
        copy(&place(id), &target).inspect_err(|_| drop(fs::remove_file(&target)))?;
    }
    settings::note("restored", &item.finding.name, &target.to_string_lossy());
    let _ = fs::remove_file(place(id));
    items.remove(at);
    files::save(LIST, &items);
    Ok(target)
}

/// Deletes a file for good.
pub fn erase(id: &str) -> io::Result<()> {
    let _turn = files::turn("quarantine");
    let mut items = list();
    let at = items.iter().position(|i| i.id == id).ok_or(io::ErrorKind::NotFound)?;
    if place(id).exists() {
        fs::remove_file(place(id))?;
    }
    let item = items.remove(at);
    files::save(LIST, &items);
    settings::note("deleted", &item.finding.name, &item.finding.path.to_string_lossy());
    Ok(())
}
