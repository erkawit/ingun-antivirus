//! Keeps threats where they can do no harm, until the user deletes them or takes them back.

use crate::{files, platform, scan::Finding, settings};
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

/// Moves a file into quarantine. A program that runs from it is ended first.
pub fn take(finding: &Finding) -> io::Result<Item> {
    let _turn = files::turn("quarantine");
    fs::create_dir_all(files::home().join("quarantine"))?;
    let mut items = list();
    let id = (0..).map(|n| format!("{:x}-{n}", files::now())).find(|id| !place(id).exists()).unwrap_or_default();
    let kept = place(&id);
    let size = copy(&finding.path, &kept).inspect_err(|_| drop(fs::remove_file(&kept)))?;
    let ended = platform::end_programs(&finding.path);
    let mut removed = remove(&finding.path);
    // Windows lets go of the file of an ended program after a moment.
    for _ in 0..if ended > 0 { 10 } else { 3 } {
        if removed.is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
        removed = remove(&finding.path);
    }
    if let Err(e) = removed {
        let _ = fs::remove_file(kept);
        return Err(e);
    }
    let item = Item { id, time: files::now(), size, finding: finding.clone() };
    items.push(item.clone());
    files::save(LIST, &items);
    settings::note("quarantined", &finding.name, &finding.path.to_string_lossy());
    Ok(item)
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            // Files that are marked as read-only cannot be deleted on Windows.
            let mut rights = path.metadata()?.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            rights.set_readonly(false);
            fs::set_permissions(path, rights)?;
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
    let folder = wanted.parent().filter(|p| p.is_dir()).map_or_else(files::user, Path::to_path_buf);
    let name = wanted.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let target = (0..).map(|n| folder.join(if n == 0 { name.clone() } else { format!("{n}-{name}") })).find(|p| !p.exists()).unwrap_or_default();
    // Before the file is there, so that the guard does not take it again.
    let mut settings = settings::Settings::load();
    if !settings.trusted.contains(&item.finding.sha256) {
        settings.trusted.push(item.finding.sha256.clone());
        settings.save();
    }
    copy(&place(id), &target)?;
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
