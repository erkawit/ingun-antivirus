//! The part that is always there: it looks at new files, gets news about threats, and shows a small icon.
//!
//! It has no window and no web engine, so it needs only a few megabytes. Files are looked at when they are
//! written, one after the other and with low priority. A drive is looked at when it is plugged in. The guard does not
//! stay on it afterwards, so that it can be taken out at any time.

use crate::{
    alerts, defs, files, health, platform,
    quarantine,
    scan::{self, Progress, Scanner},
    settings::{self, Settings},
    targets, update, usb,
    volumes::{self, Drive},
};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher, event::ModifyKind};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    time::{Duration, Instant},
};

pub const LOCK: &str = "guard.lock";
const STOP: &str = "guard.stop";
/// Ends the scan of a drive or a planned one, but not the guard.
pub const STOP_SCAN: &str = "scan.stop";
/// How often the list of drives is read. It is in memory, so this costs next to nothing.
const DRIVES: Duration = Duration::from_secs(2);
/// A file is looked at when nobody wrote to it for this long.
const QUIET: Duration = Duration::from_millis(700);
/// Files that came to a folder so shortly before it was watched are looked at too.
const RECENT: Duration = Duration::from_secs(60);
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
    /// The last scan by the plan, or when the plan was made.
    pub plan: u64,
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
fn look(scanner: &Scanner, path: &Path, settings: &Settings) {
    if settings.is_excluded(path) {
        return;
    }
    // The file may be gone or still in use, which is no reason to say anything.
    let Ok(Some(finding)) = scanner.file(path) else { return };
    let taken = settings.auto && finding.is_sure();
    let item = taken.then(|| quarantine::take(&finding));
    if !matches!(item, Some(Ok(_))) {
        settings::found(&finding);
    }
    let id = item.and_then(Result::ok).map(|i| i.id);
    alerts::add(json!({"what": "found", "finding": finding, "id": id, "time": files::now()}));
}

/// A scan in the background.
enum Job {
    Drive(Drive),
    /// "quick" or "full".
    Plan(String),
}

/// Does one scan after the other, and ends with the guard.
fn labour(jobs: &Receiver<Job>, current: &Mutex<Arc<Progress>>) {
    for job in jobs {
        let progress = Arc::new(Progress::default());
        if let Ok(mut current) = current.lock() {
            *current = progress.clone();
        }
        let settings = Settings::load();
        let (kind, place, roots) = match &job {
            Job::Drive(drive) => ("drive", drive.name.clone(), vec![drive.path.clone()]),
            Job::Plan(kind) if kind == "full" => ("full", String::new(), targets::full()),
            Job::Plan(_) => ("quick", String::new(), targets::quick()),
        };
        let alert = |state: &str, found: usize, taken: usize, hidden: usize| {
            let path = if let Job::Drive(d) = &job { d.path.clone() } else { PathBuf::new() };
            let files = progress.files.load(Ordering::Relaxed);
            alerts::add(json!({"what": "drive", "state": state, "kind": kind, "name": place, "path": path, "files": files, "found": found, "taken": taken, "hidden": hidden, "time": files::now()}));
        };
        if kind == "drive" && !settings.quiet {
            alert("start", 0, 0, 0);
        }
        let start = Instant::now();
        // A single thread, because nobody is waiting for it.
        let walk = targets::Walk::new(roots, false);
        scan::scan(&Scanner::new(), if kind == "quick" { walk.quick() } else { walk }, &progress, 1);
        let mut hidden = 0;
        if let Job::Drive(drive) = &job {
            scan::add(&progress, usb::look(drive));
            hidden = usb::hidden(drive).len();
        }
        if let Job::Drive(drive) = &job
            && !volumes::places().contains(&drive.path)
        {
            // It was taken out in the middle.
            progress.stop.store(true, Ordering::Relaxed);
        }
        let result = scan::describe(kind, &place, &progress, start.elapsed().as_secs(), true);
        scan::remember(&result, if let Job::Drive(d) = &job { Some(d) } else { None });
        let findings = progress.findings.lock().map(|f| f.clone()).unwrap_or_default();
        let mut taken = 0;
        for finding in &findings {
            if settings.auto && finding.is_sure() && quarantine::take(finding).is_ok() {
                taken += 1;
            } else {
                settings::found(finding);
            }
        }
        // One message for all of it. A drive can have hundreds of infected files.
        let ended = !progress.stop.load(Ordering::Relaxed);
        if !findings.is_empty() || hidden > 0 || ended && kind == "drive" && !settings.quiet {
            alert("done", findings.len(), taken, hidden);
        }
    }
}

/// Notices drives that are plugged in.
fn meet(jobs: &Sender<Job>, over: &AtomicBool) {
    // Those that are there already are no news.
    let mut before = volumes::places();
    while !over.load(Ordering::Relaxed) {
        std::thread::sleep(if cfg!(feature = "testing") { DRIVES / 4 } else { DRIVES });
        let now = volumes::places();
        for place in now.iter().filter(|p| !before.contains(p)) {
            let settings = Settings::load();
            let Some(drive) = volumes::about(place).filter(|d| d.is_visitor() && !settings.is_excluded(&d.path)) else { continue };
            match settings.drives.as_str() {
                "off" => {}
                "ask" => alerts::add(json!({"what": "drive", "state": "ask", "kind": "drive", "name": drive.name, "path": drive.path, "time": files::now()})),
                _ => drop(jobs.send(Job::Drive(drive))),
            }
        }
        before = now;
    }
}

/// Watches the folders that count now, and leaves those that no longer do. Returns those that are new.
fn follow(watcher: &mut RecommendedWatcher, followed: &mut Vec<PathBuf>) -> Vec<PathBuf> {
    let mut new = Vec::new();
    let wanted = targets::arrivals();
    followed.retain(|folder| wanted.contains(folder) || { let _ = watcher.unwatch(folder); false });
    for folder in wanted {
        if followed.contains(&folder) {
            continue;
        }
        match watcher.watch(&folder, RecursiveMode::Recursive) {
            Ok(()) => {
                new.push(folder.clone());
                followed.push(folder);
            }
            Err(e) => eprintln!("cannot watch {}: {e}", folder.display()),
        }
    }
    new
}

/// Whether a file came or changed a moment ago.
fn is_recent(path: &Path) -> bool {
    let Ok(data) = path.metadata() else { return false };
    [data.modified(), data.created()].into_iter().flatten().any(|at| at.elapsed().map_or(true, |age| age < RECENT))
}

/// Watches the folders where new files arrive until it is told to stop.
fn watch(stop: &dyn Fn() -> bool) {
    let (send, events) = mpsc::channel();
    let mut watcher = match notify::recommended_watcher(move |e| drop(send.send(e))) {
        Ok(watcher) => watcher,
        Err(e) => return eprintln!("cannot watch for new files: {e}"),
    };
    let _ = watcher.watch(&files::home(), RecursiveMode::NonRecursive);
    let mut followed = Vec::new();
    follow(&mut watcher, &mut followed);
    let (jobs, list) = mpsc::channel();
    let current: Arc<Mutex<Arc<Progress>>> = Arc::default();
    let over = Arc::new(AtomicBool::new(false));
    let shown = current.clone();
    std::thread::spawn(move || labour(&list, &shown));
    let (sender, ended) = (jobs.clone(), over.clone());
    std::thread::spawn(move || meet(&sender, &ended));
    println!("watching");
    work(&events, stop, &jobs, &current, &mut || follow(&mut watcher, &mut followed));
    over.store(true, Ordering::Relaxed);
    end_scan(&current);
}

fn end_scan(current: &Mutex<Arc<Progress>>) {
    if let Ok(current) = current.lock() {
        current.stop.store(true, Ordering::Relaxed);
    }
}

fn work(events: &Receiver<notify::Result<notify::Event>>, stop: &dyn Fn() -> bool, jobs: &Sender<Job>, current: &Mutex<Arc<Progress>>, follow: &mut dyn FnMut() -> Vec<PathBuf>) {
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
                        // Linux tells about reading too. To take that for a change would never end, because it is read again then.
                        reload |= content && path.file_name().is_some_and(|n| n == "settings.json");
                        if path.file_name().is_some_and(|n| n == STOP) && stop() {
                            return;
                        }
                        if path.file_name().is_some_and(|n| n == STOP_SCAN) && std::fs::remove_file(&path).is_ok() {
                            end_scan(current);
                        }
                    } else if content && scan::is_risky(&path) {
                        waiting.insert(path, Instant::now());
                    }
                }
                if reload {
                    settings = Settings::load();
                    // Nobody tells about a file that came between the wish of the user and the start of watching.
                    let new = follow();
                    if !new.is_empty() {
                        waiting.extend(targets::Walk::new(new, false).filter(|p| scan::is_risky(p) && is_recent(p)).map(|p| (p, Instant::now())));
                    }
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
                    targets::Walk::new(vec![path], false).for_each(|p| look(&scanner, &p, &settings));
                } else {
                    look(&scanner, &path, &settings);
                }
            }
        }
        if Instant::now() >= next_duty {
            next_duty = Instant::now() + Duration::from_secs(60);
            if stop() {
                return;
            }
            if duties(jobs) {
                scanner = Scanner::new();
                quarantine::review(&scanner);
            }
        }
    }
}

/// What has to be done every few hours. Says whether there are new definitions.
fn duties(jobs: &Sender<Job>) -> bool {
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
    let settings = Settings::load();
    let every = match settings.plan.as_str() {
        "day" => 24 * 60 * 60,
        "week" => 7 * 24 * 60 * 60,
        _ => 0,
    };
    if diary.plan == 0 || every > 0 && due(diary.plan, every) {
        // The first scan comes when its time has come, not right after the installation.
        if diary.plan > 0 {
            let _ = jobs.send(Job::Plan(settings.plan_kind));
        }
        diary.plan = now;
        changed = true;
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
    std::thread::spawn(|| quarantine::review(&Scanner::new()));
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
                    "drives" => platform::start(&["--page=scan"]),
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
            &item("drives", text("สแกนไดรฟ์", "Scan a drive")),
            &PredefinedMenuItem::separator(),
            &item("quit", text("หยุดป้องกันจนกว่าจะเปิดเครื่องใหม่", "Stop protecting until the next start")),
        ]);
        let icon = Icon::from_rgba(include_bytes!(concat!(env!("OUT_DIR"), "/icon-32.rgba")).to_vec(), 32, 32).ok()?;
        let tip = text("IngUn Antivirus กำลังป้องกัน", "IngUn Antivirus is protecting");
        made.ok()?;
        TrayIconBuilder::new().with_menu(Box::new(menu)).with_icon(icon).with_tooltip(tip).build().inspect_err(|e| eprintln!("no icon: {e}")).ok()
    }
}

/// Works without an icon, because not every desktop has a place for one.
#[cfg(target_os = "linux")]
mod tray {
    pub fn run() {
        super::watch(&super::is_over);
    }
}
