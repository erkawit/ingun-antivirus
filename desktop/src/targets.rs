//! Which files a scan looks at.

use crate::{files, platform, scan};
use std::path::{Path, PathBuf};

/// Everything below some folders that can do harm. Links are not followed, so it always ends.
pub struct Walk {
    folders: Vec<PathBuf>,
    files: Vec<PathBuf>,
    /// Every file, not only those with a risky name.
    all: bool,
}

impl Walk {
    pub fn new(roots: Vec<PathBuf>, all: bool) -> Self {
        let (folders, files) = roots.into_iter().partition(|p| p.is_dir());
        Self { folders, files, all }
    }
}

/// Folders that only the system can write to, or that are no real files.
fn is_passed_over(path: &Path) -> bool {
    path == files::home() || cfg!(unix) && ["/proc", "/sys", "/dev", "/System/Volumes", "/Volumes"].iter().any(|p| path == Path::new(p))
}

impl Iterator for Walk {
    type Item = PathBuf;

    fn next(&mut self) -> Option<PathBuf> {
        loop {
            if let Some(file) = self.files.pop() {
                return Some(file);
            }
            let folder = self.folders.pop()?;
            let Ok(entries) = std::fs::read_dir(folder) else { continue };
            for entry in entries.flatten() {
                let Ok(kind) = entry.file_type() else { continue };
                let path = entry.path();
                if kind.is_dir() && !is_passed_over(&path) {
                    self.folders.push(path);
                } else if kind.is_file() && (self.all || scan::is_risky(&path)) {
                    self.files.push(path);
                }
            }
        }
    }
}

/// Where new files arrive.
pub fn arrivals() -> Vec<PathBuf> {
    let user = files::user();
    let mut all = vec![user.join("Downloads"), user.join("Desktop")];
    if !cfg!(feature = "testing") {
        all.extend([dirs::download_dir(), dirs::desktop_dir()].into_iter().flatten());
    }
    all.extend(platform::startup_folders());
    all.sort();
    all.dedup();
    all.retain(|p| p.is_dir());
    all
}

/// The places that matter most: new files, what starts with the system and what runs now.
pub fn quick() -> Vec<PathBuf> {
    let mut all = arrivals();
    if !cfg!(feature = "testing") {
        all.push(std::env::temp_dir());
        all.extend(platform::startup_programs());
        all.extend(platform::running_programs());
    }
    all.sort();
    all.dedup();
    all
}

pub fn full() -> Vec<PathBuf> {
    if cfg!(feature = "testing") {
        return vec![files::user()];
    }
    platform::drives()
}
