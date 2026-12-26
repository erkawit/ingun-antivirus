//! What the user chose, and what the app did.

use crate::files;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Watch for new files while the computer is on.
    pub guard: bool,
    /// Put threats in quarantine without asking.
    pub auto: bool,
    /// Let IngUn Browser ask this app.
    pub browser: bool,
    /// Look for new versions of the app.
    pub updates: bool,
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
        Self { guard: true, auto: true, browser: true, updates: true, lang: "th".into(), theme: "auto".into(), trusted: Vec::new(), welcomed: false }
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
}

/// One line of the history.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Event {
    pub time: u64,
    /// "scan", "found", "quarantined", "restored", "deleted", "definitions" or "app".
    pub what: String,
    pub text: String,
    pub path: String,
}

const HISTORY: &str = "history.json";

pub fn history() -> Vec<Event> {
    files::load(HISTORY)
}

pub fn note(what: &str, text: &str, path: &str) {
    let mut all = history();
    all.push(Event { time: files::now(), what: what.into(), text: text.into(), path: path.into() });
    let start = all.len().saturating_sub(200);
    files::save(HISTORY, &all.split_off(start));
}
