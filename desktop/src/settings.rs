//! What the user chose, and what the app did.

use crate::{files, scan::Finding};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Watch for new files while the computer is on.
    pub guard: bool,
    /// Put threats in quarantine without asking.
    pub auto: bool,
    /// Let IngUn Browser ask this app.
    pub browser: bool,
    /// Stop sites and downloads that are only doubtful too.
    pub strict: bool,
    /// Look for new versions of the app.
    pub updates: bool,
    /// What happens when a drive is plugged in: "scan", "ask" or "off".
    pub drives: String,
    /// How often the guard scans by itself: "off", "day" or "week".
    pub plan: String,
    /// What it scans then: "quick" or "full".
    pub plan_kind: String,
    /// Folders to watch besides those where new files usually arrive.
    pub watched: Vec<PathBuf>,
    /// Files and folders that the guard and scans pass over.
    pub excluded: Vec<PathBuf>,
    /// Only tell about what needs the user.
    pub quiet: bool,
    pub lang: String,
    /// "auto", "light" or "dark".
    pub theme: String,
    /// SHA-256 of files that the user said are fine.
    pub trusted: Vec<String>,
    /// The first start was explained.
    pub welcomed: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            guard: true,
            auto: true,
            browser: true,
            strict: false,
            updates: true,
            drives: "scan".into(),
            plan: "week".into(),
            plan_kind: "quick".into(),
            watched: Vec::new(),
            excluded: Vec::new(),
            quiet: false,
            lang: "th".into(),
            theme: "auto".into(),
            trusted: Vec::new(),
            welcomed: false,
        }
    }
}

const FILE: &str = "settings.json";

impl Settings {
    pub fn load() -> Self {
        files::load(FILE)
    }

    pub fn save(&self) {
        files::save(FILE, self);
    }

    pub fn is_excluded(&self, path: &Path) -> bool {
        self.excluded.iter().any(|e| is_within(path, e))
    }
}

fn is_within(path: &Path, folder: &Path) -> bool {
    if cfg!(windows) {
        // Windows does not tell large letters from small ones.
        let small = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
        return small(path).starts_with(small(folder));
    }
    path.starts_with(folder)
}

/// One line of the history.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Event {
    pub time: u64,
    /// "scan", "drive", "found", "quarantined", "restored", "deleted", "trusted", "gone", "cleared",
    /// "shown", "definitions" or "app".
    pub what: String,
    pub text: String,
    pub path: String,
    /// For a scan: what it looked at. For all that found something: what that was.
    #[serde(skip_serializing_if = "Value::is_null")]
    pub more: Value,
}

const HISTORY: &str = "history.json";

pub fn history() -> Vec<Event> {
    files::load(HISTORY)
}

pub fn note(what: &str, text: &str, path: &str) {
    record(what, text, path, Value::Null);
}

/// Something was found and stays where it is.
pub fn found(finding: &Finding) {
    record("found", &finding.name, &finding.path.to_string_lossy(), json!({"findings": [finding]}));
}

pub fn forget() {
    let _turn = files::turn("history");
    files::save(HISTORY, &Vec::<Event>::new());
}

pub fn record(what: &str, text: &str, path: &str, more: Value) {
    let _turn = files::turn("history");
    let mut all = history();
    all.push(Event { time: files::now(), what: what.into(), text: text.into(), path: path.into(), more });
    let start = all.len().saturating_sub(1000);
    files::save(HISTORY, &all.split_off(start));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excluded_folders() {
        let settings = Settings { excluded: vec!["/a/games".into()], ..Settings::default() };
        assert!(settings.is_excluded(Path::new("/a/games/x.exe")) && settings.is_excluded(Path::new("/a/games")));
        assert!(!settings.is_excluded(Path::new("/a/games2/x.exe")) && !settings.is_excluded(Path::new("/a")));
        assert_eq!(settings.is_excluded(Path::new("/A/Games/x.exe")), cfg!(windows));
    }

    #[test]
    fn settings_of_an_older_version_are_read() {
        let old: Settings = serde_json::from_str(r#"{"guard":false,"lang":"en"}"#).unwrap();
        assert!(!old.guard && old.auto && old.lang == "en" && old.drives == "scan" && old.plan == "week");
    }
}
