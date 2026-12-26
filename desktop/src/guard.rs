//! The part that is always there: it looks at new files, gets news about threats, and shows a small icon.
//!
//! It has no window and no web engine, so it needs only a few megabytes. Files are looked at when they are
//! written, one after the other and with low priority.

use crate::{
    alerts, defs, files, health, platform,
    quarantine,
    scan::{self, Scanner},
    settings::{self, Settings},
    targets, update,
};
use notify::{EventKind, RecursiveMode, Watcher, event::ModifyKind};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};

pub const LOCK: &str = "guard.lock";
const STOP: &str = "guard.stop";
/// A file is looked at when nobody wrote to it for this long.
const QUIET: Duration = Duration::from_millis(700);
const DEFINITIONS: u64 = 6 * 60 * 60;
const VERSIONS: u64 = 6 * 60 * 60;
const HEALTH: u64 = 24 * 60 * 60;
/// Computers are often not online yet when they start.
const RETRY: u64 = 20 * 60;

/// When things were done last, and what was said already.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Diary {
    pub definitions: u64,
    pub versions: u64,
    pub health: u64,
    pub told: Vec<String>,
}

pub const DIARY: &str = "diary.json";

pub fn is_running() -> bool {
    files::is_locked(LOCK)
}

/// Asks the guard to end, and waits for it.
pub fn stop() {
    if is_running() {
        let _ = std::fs::write(files::home().join(STOP), "");
        let start = Instant::now();
        while is_running() && start.elapsed() < Duration::from_secs(8) {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

pub fn start() {
    let _ = std::fs::remove_file(files::home().join(STOP));
    if !is_running() {
        platform::start(&["--guard"]);
    }
}

/// Takes care of one new file.
fn look(scanner: &Scanner, path: &Path, auto: bool) {
    // The file may be gone or still in use, which is no reason to say anything.
    let Ok(Some(finding)) = scanner.file(path) else { return };
    let taken = auto && finding.level == defs::Level::Threat;
    let item = taken.then(|| quarantine::take(&finding));
    if !matches!(item, Some(Ok(_))) {
        settings::note("found", &finding.name, &finding.path.to_string_lossy());
    }
    let id = item.and_then(Result::ok).map(|i| i.id);
    alerts::add(json!({"what": "found", "finding": finding, "id": id, "time": files::now()}));
}

/// Watches the folders where new files arrive until it is told to stop.
fn watch(stop: &dyn Fn() -> bool) {
    let (send, events) = mpsc::channel();
    let mut watcher = match notify::recommended_watcher(move |e| drop(send.send(e))) {
        Ok(watcher) => watcher,
        Err(e) => return eprintln!("cannot watch for new files: {e}"),
    };
    let _ = watcher.watch(&files::home(), RecursiveMode::NonRecursive);
    for folder in targets::arrivals() {
        if let Err(e) = watcher.watch(&folder, RecursiveMode::Recursive) {
            eprintln!("cannot watch {}: {e}", folder.display());
        }
    }
    println!("watching");
    work(&events, stop);
}

fn work(events: &Receiver<notify::Result<notify::Event>>, stop: &dyn Fn() -> bool) {
    let mut scanner = Scanner::new();
    let mut settings = Settings::load();
    let mut waiting: HashMap<PathBuf, Instant> = HashMap::new();
    let mut next_duty = Instant::now() + Duration::from_secs(if cfg!(feature = "testing") { 1 } else { 15 });
    loop {
        // Sleeps until something happens. The only regular work comes once in a minute.
        let step = if waiting.is_empty() { next_duty.saturating_duration_since(Instant::now()).max(Duration::from_millis(50)) } else { QUIET / 2 };
        match events.recv_timeout(step) {
            Ok(Ok(event)) => {
                let content = matches!(event.kind, EventKind::Create(_) | EventKind::Modify(ModifyKind::Any | ModifyKind::Data(_) | ModifyKind::Name(_) | ModifyKind::Other) | EventKind::Any);
                let mut reload = false;
                for path in event.paths {
                    if path.starts_with(files::home()) {
                        reload |= path.file_name().is_some_and(|n| n == "settings.json");
                        if path.file_name().is_some_and(|n| n == STOP) && stop() {
                            return;
                        }
                    } else if content && scan::is_risky(&path) {
                        waiting.insert(path, Instant::now());
                    }
                }
                if reload {
                    settings = Settings::load();
                    scanner = Scanner::new();
                }
            }
            Ok(Err(e)) => eprintln!("watching: {e}"),
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        if !waiting.is_empty() {
            let ready: Vec<_> = waiting.iter().filter(|(_, at)| at.elapsed() >= QUIET).map(|(p, _)| p.clone()).collect();
            for path in ready {
                waiting.remove(&path);
                if path.is_dir() {
                    // A folder that was moved here or unpacked brings files without telling about each.
                    targets::Walk::new(vec![path], false).for_each(|p| look(&scanner, &p, settings.auto));
                } else {
                    look(&scanner, &path, settings.auto);
                }
            }
        }
        if Instant::now() >= next_duty {
            next_duty = Instant::now() + Duration::from_secs(60);
            if stop() {
                return;
            }
            if duties() {
                scanner = Scanner::new();
            }
        }
    }
}

/// What has to be done every few hours. Says whether there are new definitions.
fn duties() -> bool {
    let mut diary: Diary = files::load(DIARY);
    let now = files::now();
    let due = |last: u64, every: u64| now >= last.saturating_add(every) || last > now + every;
    let mut fresh = false;
    let mut changed = false;
    if due(diary.definitions, DEFINITIONS) {
        changed = true;
        match defs::update() {
            Ok(new) => {
                fresh = new;
                diary.definitions = now;
                if new {
                    settings::note("definitions", &defs::about().version, "");
                }
            }
            Err(e) => {
                eprintln!("could not update the definitions: {e}");
                diary.definitions = (now + RETRY).saturating_sub(DEFINITIONS);
            }
        }
    }
    if Settings::load().updates && due(diary.versions, VERSIONS) {
        changed = true;
        match update::look() {
            Ok(release) => {
                diary.versions = now;
                let key = format!("app {}", release.version);
                if release.is_new() && release.asset().is_some() && !diary.told.contains(&key) {
                    alerts::add(json!({"what": "update", "version": release.version, "urgent": release.is_urgent(), "notes": release.notes, "time": now}));
                    diary.told.push(key);
                }
            }
            Err(e) => {
                eprintln!("could not look for a new version: {e}");
                diary.versions = (now + RETRY).saturating_sub(VERSIONS);
            }
        }
    }
    if fresh || due(diary.health, HEALTH) {
        changed = true;
        diary.health = now;
        let new: Vec<String> = health::urgent(&health::look()).into_iter().filter(|h| !diary.told.contains(&format!("hole {h}"))).collect();
        if !new.is_empty() {
            alerts::add(json!({"what": "holes", "programs": new, "time": now}));
            diary.told.extend(new.iter().map(|h| format!("hole {h}")));
        }
    }
    if changed {
        let start = diary.told.len().saturating_sub(100);
        diary.told.drain(..start);
        files::save(DIARY, &diary);
    }
    fresh
}

/// Runs until the user stops it. Only one runs at a time.
pub fn run() {
    let _ = std::fs::remove_file(files::home().join(STOP));
    let Some(_lock) = files::lock(LOCK) else { return };
    platform::be_gentle();
    if let Err(e) = defs::unpack() {
        eprintln!("could not write the definitions: {e}");
    }
    tray::run();
}

/// Whether somebody asked it to end.
fn is_over() -> bool {
    std::fs::remove_file(files::home().join(STOP)).is_ok()
}

#[cfg(not(target_os = "linux"))]
mod tray {
    use super::*;
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tray_icon::{
        Icon, MouseButton, TrayIconBuilder, TrayIconEvent,
        menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    };

    enum Msg {
        Menu(String),
        Open,
        Over,
    }

    pub fn run() {
        #[allow(unused_mut)]
        let mut event_loop = EventLoopBuilder::<Msg>::with_user_event().build();
        #[cfg(target_os = "macos")]
        {
            use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
            event_loop.set_activation_policy(ActivationPolicy::Accessory);
        }
        let proxy = event_loop.create_proxy();
        std::thread::spawn(move || {
            watch(&is_over);
            let _ = proxy.send_event(Msg::Over);
        });
        let proxy = event_loop.create_proxy();
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| drop(proxy.send_event(Msg::Menu(e.id.0))))));
        let proxy = event_loop.create_proxy();
        TrayIconEvent::set_event_handler(Some(move |e| {
            if matches!(e, TrayIconEvent::DoubleClick { button: MouseButton::Left, .. }) {
                let _ = proxy.send_event(Msg::Open);
            }
        }));
        let mut icon = None;
        event_loop.run(move |event, _, flow| {
            *flow = ControlFlow::Wait;
            match event {
                // macOS wants the icon made after the start.
                tao::event::Event::NewEvents(tao::event::StartCause::Init) => icon = make(),
                tao::event::Event::UserEvent(Msg::Open) => platform::start(&[]),
                // To macOS this process is the app, so it is asked when the user opens the app or gives it a file.
                tao::event::Event::Reopen { .. } => platform::start(&[]),
                tao::event::Event::Opened { urls } => platform::start_with(&urls),
                tao::event::Event::UserEvent(Msg::Menu(id)) => match id.as_str() {
                    "open" => platform::start(&[]),
                    "quick" => platform::start(&["--page=scan", "--quick"]),
                    "quit" => {
                        icon.take();
                        *flow = ControlFlow::Exit;
                    }
                    _ => {}
                },
                tao::event::Event::UserEvent(Msg::Over) => {
                    icon.take();
                    *flow = ControlFlow::Exit;
                }
                _ => {}
            }
        });
    }

    fn make() -> Option<tray_icon::TrayIcon> {
        let thai = Settings::load().lang != "en";
        let text = |th: &str, en: &str| if thai { th.to_owned() } else { en.to_owned() };
        let menu = Menu::new();
        let item = |id: &str, name: String| MenuItem::with_id(id, name, true, None);
        let made = menu.append_items(&[
            &item("open", text("เปิด IngUn Antivirus", "Open IngUn Antivirus")),
            &item("quick", text("สแกนด่วน", "Quick scan")),
            &PredefinedMenuItem::separator(),
            &item("quit", text("หยุดป้องกันจนกว่าจะเปิดเครื่องใหม่", "Stop protecting until the next start")),
        ]);
        let icon = Icon::from_rgba(include_bytes!(concat!(env!("OUT_DIR"), "/icon-32.rgba")).to_vec(), 32, 32).ok()?;
        let tip = text("IngUn Antivirus กำลังป้องกัน", "IngUn Antivirus is protecting");
        made.ok()?;
        TrayIconBuilder::new().with_menu(Box::new(menu)).with_icon(icon).with_tooltip(tip).build().inspect_err(|e| eprintln!("no icon: {e}")).ok()
    }
}

/// Development only: works without an icon.
#[cfg(target_os = "linux")]
mod tray {
    pub fn run() {
        super::watch(&super::is_over);
    }
}
