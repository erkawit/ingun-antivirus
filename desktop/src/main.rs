//! IngUn Antivirus for Windows, macOS and Linux.
//!
//! One program with several parts. Each runs as a process of its own and only while it is needed:
//!
//!     ingun-antivirus                    the window
//!     ingun-antivirus --guard            watches for new files, all the time and without a window
//!     ingun-antivirus --alert            the small window that tells about something new
//!     ingun-antivirus --check FILE...    looks at files and prints the result, for IngUn Browser and scripts
//!     ingun-antivirus --deep             looks at what starts by itself and prints the result, changes nothing
//!     ingun-antivirus --check-command TEXT  whether a command is one that malware uses, before an AI agent runs it
//!     ingun-antivirus --check-site URL   whether a site is on the list of dangerous or fake ones
//!     ingun-antivirus --agent-hook       the same for the step that an AI agent is about to take (agent.rs)
//!     ingun-antivirus --show-hidden DRIVE  shows the files again that a worm hid on a thumb drive
//!     ingun-antivirus --helper           deletes one threat as the administrator (helper.rs)
//!     ingun-antivirus --setup            the screens of the installer
//!     ingun-antivirus FILE...            opens the window and scans these

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod agent;
mod agents;
mod alerts;
mod deep;
mod defs;
mod fetch;
mod files;
mod guard;
mod health;
mod helper;
// The browser looks at pages with it. This app only looks at names.
#[allow(dead_code)]
mod lookalike;
mod phones;
mod platform;
mod quarantine;
mod rules;
mod scan;
mod settings;
mod setup;
mod signed;
mod starts;
mod targets;
mod trust;
mod update;
mod usb;
mod volumes;
mod window;

use serde_json::json;
use std::path::{Path, PathBuf};

fn taken(finding: &scan::Finding) -> serde_json::Value {
    json!({"path": finding.path, "result": finding.level, "name": finding.name, "inside": finding.inside, "sha256": finding.sha256, "taken": true})
}

/// Prints one line of JSON for each file. With `--take`, confirmed malware goes to quarantine if the user chose
/// that, and anything else that was found too when protection is strict. Otherwise the user is asked.
/// The result is 1 when something was found.
fn check(paths: &[PathBuf], take: bool) -> i32 {
    let scanner = scan::Scanner::new();
    let settings = settings::Settings::load();
    let mut found = 0;
    // The guard may have been faster with a file that has just arrived.
    let before = |path: &Path| quarantine::list().into_iter().rev().find(|i| take && !path.exists() && i.finding.path == path && i.time + 3600 > files::now());
    for path in targets::Walk::new(paths.to_vec(), true) {
        let line = match scanner.file(&path) {
            Ok(None) => json!({"path": path, "result": "clean"}),
            Ok(Some(finding)) => {
                found = 1;
                let taken = take && settings.auto && (finding.is_sure() || settings.strict && !finding.kept) && quarantine::take(&finding).is_ok();
                if taken || before(&path).is_some() {
                    println!("{}", self::taken(&finding));
                    continue;
                }
                if take {
                    settings::found(&finding);
                }
                json!({"path": path, "result": finding.level, "name": finding.name, "inside": finding.inside, "sha256": finding.sha256, "taken": false})
            }
            Err(e) => match before(&path) {
                Some(item) => {
                    found = 1;
                    taken(&item.finding)
                }
                None => json!({"path": path, "result": "error", "error": e.to_string()}),
            },
        };
        println!("{line}");
    }
    found
}

/// Tells IngUn Browser where this program is.
fn leave_address() {
    let own = platform::own().unwrap_or_default();
    let settings = settings::Settings::load();
    let new = json!({"path": own, "version": env!("CARGO_PKG_VERSION"), "browser": settings.browser, "kind": update::kind()});
    if files::load::<serde_json::Value>("app.json") != new {
        files::save("app.json", &new);
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| arguments.iter().any(|a| a == name);
    if helper::main(&arguments) {
        return;
    }
    let paths: Vec<PathBuf> = arguments.iter().filter(|a| !a.starts_with("--")).map(|a| std::path::absolute(a).unwrap_or_else(|_| Path::new(a).into())).collect();
    if has("--check") {
        std::process::exit(check(&paths, has("--take")));
    }
    if let Some(code) = agent::main(&arguments) {
        std::process::exit(code);
    }
    if has("--update-definitions") {
        let done = defs::unpack().and_then(|()| defs::update());
        println!("{}", json!({"new": done.as_ref().ok(), "version": defs::about().version, "error": done.as_ref().err().map(ToString::to_string)}));
        std::process::exit(i32::from(done.is_err()));
    }
    if has("--look-for-update") {
        let found = update::look();
        println!("{}", json!({"version": found.as_ref().ok().map(|r| &r.version), "error": found.as_ref().err().map(ToString::to_string)}));
        std::process::exit(i32::from(found.is_err()));
    }
    if has("--health") {
        return println!("{}", health::look());
    }
    if has("--deep") {
        return println!("{}", deep::look());
    }
    if has("--show-hidden") {
        let done = paths.first().ok_or(std::io::ErrorKind::NotFound.into()).and_then(|p| usb::show(p));
        println!("{}", json!({"shown": done.as_ref().ok(), "error": done.as_ref().err().map(ToString::to_string)}));
        std::process::exit(i32::from(done.is_err()));
    }
    #[cfg(target_os = "linux")]
    if has("--install-package") {
        let done = match &paths[..] {
            [package, list] => update::install_package(package, list),
            _ => Err(std::io::Error::other("two files are needed")),
        };
        if let Err(e) = done {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    if has("--quit") {
        // The setup program asks for this before it replaces or removes the app.
        let _ = platform::starts_with_system(false);
        return guard::stop();
    }
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        // With some graphics drivers the window would stay empty. Nothing here needs that way of drawing.
        // SAFETY: no other thread runs yet.
        unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
    }
    if has("--setup") || (arguments.is_empty() && setup::is_disk_image()) {
        return setup::run(&arguments);
    }
    if has("--alert") {
        return window::alert();
    }
    leave_address();
    if has("--guard") {
        return guard::run();
    }
    update::wait_for_old();
    let page = arguments.iter().find_map(|a| a.strip_prefix("--page=")).unwrap_or_default();
    window::run(window::Wish { page: page.into(), quick: has("--quick"), paths });
}
