//! Which files a scan looks at.

use crate::{
    files, platform, scan,
    settings::Settings,
    volumes::{self, Kind},
};
use std::path::{Path, PathBuf};

/// Everything below some folders that can do harm. Links are not followed, so it always ends.
pub struct Walk {
    folders: Vec<PathBuf>,
    files: Vec<PathBuf>,
    /// Every file, not only those with a risky name.
    all: bool,
    /// What the user wants to have left out.
    settings: Settings,
    /// The folder of the system, when only new files and running programs matter.
    left_out: Option<PathBuf>,
    /// Drives on other computers. Each computer looks at its own.
    away: Vec<PathBuf>,
}

impl Walk {
    pub fn new(roots: Vec<PathBuf>, all: bool) -> Self {
        // Somebody who asks for one file or folder wants to know about all of it.
        let settings = if all { Settings::default() } else { Settings::load() };
        let away = if all || !cfg!(target_os = "linux") { Vec::new() } else { volumes::all().into_iter().filter(|d| d.kind == Kind::Network).map(|d| d.path).collect() };
        let (folders, files) = roots.into_iter().partition(|p| p.is_dir());
        Self { folders, files, all, settings, left_out: None, away }
    }

    /// Without the folder of Windows. Somebody may watch a whole drive, but all of Windows is no quick scan.
    pub fn quick(mut self) -> Self {
        self.left_out = std::env::var_os("SystemRoot").filter(|_| cfg!(windows)).map(PathBuf::from);
        let left_out = &self.left_out;
        self.folders.retain(|f| left_out.as_ref() != Some(f));
        self
    }
}

/// Folders that only the system can write to, or that are no real files.
fn is_passed_over(path: &Path) -> bool {
    path == files::home() || cfg!(unix) && ["/proc", "/sys", "/dev", "/System/Volumes", "/Volumes", "/snap"].iter().any(|p| path == Path::new(p))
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
                if !self.all && self.settings.is_excluded(&path) {
                    continue;
                }
                if kind.is_dir() && !is_passed_over(&path) && !self.away.contains(&path) && self.left_out.as_ref() != Some(&path) {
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
    all.extend(Settings::load().watched);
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
    if cfg!(target_os = "linux") {
        // Everything is below it, the other drives too.
        return vec!["/".into()];
    }
    volumes::all().into_iter().filter(|d| matches!(d.kind, Kind::Disk | Kind::External | Kind::Disc)).map(|d| d.path).collect()
}
