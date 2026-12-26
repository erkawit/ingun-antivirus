//! Things the user should know now. The guard writes them down, and a small window shows them.

use crate::{files, platform};
use serde_json::Value;

const FILE: &str = "alerts.json";
pub const LOCK: &str = "alert.lock";

pub fn add(alert: Value) {
    let turn = files::turn("alerts");
    let mut all: Vec<Value> = files::load(FILE);
    all.push(alert);
    let start = all.len().saturating_sub(20);
    files::save(FILE, &all.split_off(start));
    drop(turn);
    // A window that is open already sees the new ones by itself.
    if !cfg!(feature = "testing") && !files::is_locked(LOCK) {
        platform::start(&["--alert"]);
    }
}

/// Gives the waiting ones away.
pub fn take() -> Vec<Value> {
    if !files::home().join(FILE).exists() {
        return Vec::new();
    }
    let _turn = files::turn("alerts");
    let all: Vec<Value> = files::load(FILE);
    if !all.is_empty() {
        files::save(FILE, &Vec::<Value>::new());
    }
    all
}
