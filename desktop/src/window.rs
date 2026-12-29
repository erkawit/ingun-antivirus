//! The window people see, and the small one that tells about news. Both are one light page in the web engine
//! of the system. They are processes of their own, so nothing of them stays in memory once they are closed.

use crate::{
    alerts, deep, defs, files, guard, health, helper, platform, quarantine,
    scan::{self, Finding, Progress, Scanner},
    settings::{self, Settings},
    targets,
    update::{self, Next, Release},
    usb,
    volumes::{self, Drive},
};
use serde_json::{Value, json};
use std::{
    borrow::Cow,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy},
    window::{Icon, Window, WindowBuilder},
};
use wry::{DragDropEvent, WebContext, WebView, WebViewBuilder, http::Response};

pub const LOCK: &str = "window.lock";
/// The version that was open last.
const LAST_VERSION: &str = "version.json";
/// The new version that the window has told about.
const SEEN: &str = "seen.json";
/// What a second start asks the window that is there already to do.
const ASK: &str = "ask.json";

pub enum Msg {
    Ui(String),
    /// Something for the page.
    Say(Value),
    ScanEnded,
    Installed(Result<Next, String>),
    Dropped(Vec<PathBuf>),
    Dragging(bool),
    /// Nothing but a reason to look at the time.
    #[cfg(target_os = "linux")]
    Tick,
    Close,
}

/// Where the pages of the app are, for its own web engine only.
pub const HOME: &str = if cfg!(windows) { "http://ingun.app/" } else { "ingun://app/" };

pub fn page(path: &str) -> Response<Cow<'static, [u8]>> {
    let (kind, body): (_, &[u8]) = match path.trim_start_matches('/') {
        "" | "index.html" => ("text/html", include_bytes!("../ui/index.html")),
        "ui.css" => ("text/css", include_bytes!("../ui/ui.css")),
        "ui.js" => ("text/javascript", include_bytes!("../ui/ui.js")),
        "text.js" => ("text/javascript", include_bytes!("../ui/text.js")),
        "setup.html" => ("text/html", include_bytes!("../ui/setup.html")),
        "setup.css" => ("text/css", include_bytes!("../ui/setup.css")),
        "setup.js" => ("text/javascript", include_bytes!("../ui/setup.js")),
        "logo.png" => ("image/png", include_bytes!("../ui/logo.png")),
        _ => return Response::builder().status(404).body(Cow::default()).unwrap_or_default(),
    };
    Response::builder()
        .header("Content-Type", format!("{kind}; charset=utf-8"))
        .header("Content-Security-Policy", "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self'")
        .body(body.into())
        .unwrap_or_default()
}

/// A scan that this window runs.
struct Work {
    progress: Arc<Progress>,
    start: Instant,
    kind: &'static str,
    drive: Option<Drive>,
}

struct App {
    window: Window,
    view: WebView,
    proxy: EventLoopProxy<Msg>,
    scan: Option<Work>,
    updating: bool,
    /// Ends a download that is no longer wanted.
    cancel: Arc<AtomicBool>,
    next: Next,
    small: bool,
    /// The drives that the page knows.
    places: Vec<PathBuf>,
    /// The page is there and listens.
    ready: bool,
}

/// Where the user wants to go first.
#[derive(Default)]
pub struct Wish {
    pub page: String,
    pub quick: bool,
    pub paths: Vec<PathBuf>,
}

impl Wish {
    fn to_json(&self) -> Value {
        json!({"page": self.page, "quick": self.quick, "paths": self.paths})
    }

    fn from_json(value: &Value) -> Self {
        let paths = value["paths"].as_array().into_iter().flatten().filter_map(|p| p.as_str().map(PathBuf::from)).collect();
        Self { page: value["page"].as_str().unwrap_or_default().into(), quick: value["quick"] == json!(true), paths }
    }
}

fn event_loop() -> EventLoop<Msg> {
    EventLoopBuilder::<Msg>::with_user_event().build()
}

/// Opens the main window, or brings the one that is open to the front.
pub fn run(wish: Wish) {
    let Some(lock) = files::lock(LOCK) else {
        files::save(ASK, &wish.to_json());
        return;
    };
    let _ = std::fs::remove_file(files::home().join(ASK));
    if let Err(e) = defs::unpack() {
        eprintln!("could not write the definitions: {e}");
    }
    let settings = Settings::load();
    if settings.guard && !cfg!(feature = "testing") {
        if let Err(e) = platform::starts_with_system(true) {
            eprintln!("cannot start with the system: {e}");
        }
        guard::start();
    }
    #[allow(unused_mut)]
    let mut event_loop = event_loop();
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Regular);
    }
    let window = WindowBuilder::new().with_title("IngUn Antivirus").with_inner_size(LogicalSize::new(1040.0, 700.0)).with_min_inner_size(LogicalSize::new(720.0, 520.0));
    let app = App::new(&event_loop, window, false);
    app.run(event_loop, wish, lock);
}

/// Shows what the guard wrote down, at the corner of the screen.
pub fn alert() {
    let Some(lock) = files::lock(alerts::LOCK) else { return };
    #[allow(unused_mut)]
    let mut event_loop = event_loop();
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }
    let size = LogicalSize::new(400.0, 230.0);
    #[allow(unused_mut)]
    let mut window = WindowBuilder::new().with_title("IngUn Antivirus").with_inner_size(size).with_resizable(false).with_decorations(false).with_always_on_top(true).with_focused(false);
    #[cfg(windows)]
    {
        use tao::platform::windows::WindowBuilderExtWindows;
        window = window.with_skip_taskbar(true).with_undecorated_shadow(true);
    }
    if let Some(screen) = event_loop.primary_monitor() {
        let scale = screen.scale_factor();
        let (own, all, at) = (size.to_physical::<f64>(scale), screen.size(), screen.position());
        // Above the taskbar on Windows, below the menu bar on macOS.
        let x = f64::from(at.x) + f64::from(all.width) - own.width - 16.0 * scale;
        let y = f64::from(at.y) + if cfg!(target_os = "macos") { 40.0 * scale } else { f64::from(all.height) - own.height - 64.0 * scale };
        window = window.with_position(PhysicalPosition::new(x, y));
    }
    App::new(&event_loop, window, true).run(event_loop, Wish::default(), lock);
}

impl App {
    fn new(event_loop: &EventLoop<Msg>, window: WindowBuilder, small: bool) -> Self {
        let icon = Icon::from_rgba(include_bytes!(concat!(env!("OUT_DIR"), "/icon-64.rgba")).to_vec(), 64, 64).ok();
        let window = window.with_window_icon(icon).with_visible(false).build(event_loop).expect("a window");
        let proxy = event_loop.create_proxy();
        let (ipc, drop) = (proxy.clone(), proxy.clone());
        let mut context = WebContext::new(Some(files::home().join("web")));
        let builder = WebViewBuilder::new_with_web_context(&mut context)
            .with_custom_protocol("ingun".into(), |_, request| page(request.uri().path()))
            .with_url(format!("{HOME}{}", if small { "#alert" } else { "" }))
            // Nothing from elsewhere is ever shown here. Links open in the browser.
            .with_navigation_handler(|url| url.starts_with(HOME))
            .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
            .with_ipc_handler(move |request| std::mem::drop(ipc.send_event(Msg::Ui(request.into_body()))))
            .with_drag_drop_handler(move |event| {
                let message = match event {
                    DragDropEvent::Enter { .. } => Msg::Dragging(true),
                    DragDropEvent::Drop { paths, .. } => Msg::Dropped(paths),
                    DragDropEvent::Leave => Msg::Dragging(false),
                    _ => return true,
                };
                std::mem::drop(drop.send_event(message));
                true
            })
            .with_devtools(cfg!(debug_assertions));
        #[cfg(not(target_os = "linux"))]
        let view = builder.build(&window);
        #[cfg(target_os = "linux")]
        let view = {
            use tao::platform::unix::WindowExtUnix;
            use wry::WebViewBuilderExtUnix;
            builder.build_gtk(window.default_vbox().expect("a box"))
        };
        let view = view.unwrap_or_else(|e| {
            eprintln!("the web engine does not start: {e}");
            if cfg!(windows) {
                platform::open("https://developer.microsoft.com/microsoft-edge/webview2/");
            }
            std::process::exit(1);
        });
        Self { window, view, proxy, scan: None, updating: false, cancel: Arc::default(), next: None, small, places: Vec::new(), ready: false }
    }

    fn say(&self, message: &Value) {
        if let Err(e) = self.view.evaluate_script(&format!("try {{ receive({message}) }} catch (e) {{ post('error', {{ text: `${{e}} ${{e.stack}}` }}) }}")) {
            eprintln!("cannot reach the page: {e}");
        }
    }

    /// Runs something slow and tells the page about it.
    fn away(&self, work: impl FnOnce() -> Value + Send + 'static) {
        let proxy = self.proxy.clone();
        std::thread::spawn(move || drop(proxy.send_event(Msg::Say(work()))));
    }

    fn run(mut self, event_loop: EventLoop<Msg>, wish: Wish, lock: std::fs::File) {
        let mut wish = Some(wish);
        let mut seen = Value::Null;
        let mut due = Instant::now();
        // On Linux the event loop does not always wake up at the time it was given.
        #[cfg(target_os = "linux")]
        {
            let proxy = self.proxy.clone();
            std::thread::spawn(move || {
                while proxy.send_event(Msg::Tick).is_ok() {
                    std::thread::sleep(Duration::from_millis(250));
                }
            });
        }
        // The lock is given back before the next version starts.
        let mut lock = Some(lock);
        event_loop.run(move |event, _, flow| {
            // Any event can be the first one after the time has come.
            if Instant::now() >= due {
                due = Instant::now() + Duration::from_millis(if self.scan.is_some() { 250 } else { 1000 });
                self.tick(&mut seen);
            }
            *flow = ControlFlow::WaitUntil(due);
            match event {
                Event::WindowEvent { event: WindowEvent::CloseRequested, .. } | Event::UserEvent(Msg::Close) => {
                    if let Some(work) = &self.scan {
                        work.progress.stop.store(true, Ordering::Relaxed);
                    }
                    self.window.set_visible(false);
                    lock.take();
                    if let Some(Err(e)) = self.next.take().map(|mut n| n.spawn()) {
                        eprintln!("could not start the new version: {e}");
                    }
                    *flow = ControlFlow::Exit;
                }
                Event::UserEvent(Msg::Ui(text)) => {
                    let command: Value = serde_json::from_str(&text).unwrap_or_default();
                    if command["c"] == "ready" {
                        self.ready = true;
                        due = Instant::now();
                        self.window.set_visible(true);
                        self.say(&json!({"type": "state", "state": state(), "small": self.small}));
                        if let Some(wish) = wish.take() {
                            // Whoever came for something else is not asked about a new version.
                            let quiet = !wish.page.is_empty() || wish.quick || !wish.paths.is_empty();
                            self.grant(wish);
                            if !self.small {
                                self.greet(quiet);
                            }
                        }
                    } else {
                        self.command(&command);
                    }
                }
                Event::UserEvent(Msg::Say(message)) => {
                    if message["type"] == "updateLoaded" {
                        self.updating = false;
                    }
                    self.say(&message);
                }
                Event::UserEvent(Msg::Dragging(on)) => self.say(&json!({"type": "drag", "on": on})),
                Event::UserEvent(Msg::Dropped(paths)) if !self.small => {
                    self.say(&json!({"type": "drag", "on": false}));
                    self.scan("custom", paths);
                }
                // From macOS. The new process hands the files over once this window can take them.
                Event::Opened { urls } => platform::start_with(&urls),
                Event::UserEvent(Msg::ScanEnded) => {
                    self.report(true);
                    self.scan = None;
                    self.away(|| json!({"type": "drives", "drives": drives()}));
                }
                Event::UserEvent(Msg::Installed(done)) => match done {
                    Ok(next) => {
                        self.next = next;
                        let _ = self.proxy.send_event(Msg::Close);
                    }
                    Err(e) => {
                        eprintln!("could not update: {e}");
                        self.updating = false;
                        self.say(&json!({"type": "updateLoaded", "ok": false, "why": "start"}));
                    }
                },
                _ => {}
            }
        });
    }

    fn grant(&mut self, wish: Wish) {
        if !wish.page.is_empty() {
            self.say(&json!({"type": "page", "page": wish.page}));
        }
        if !wish.paths.is_empty() {
            self.scan("custom", wish.paths);
        } else if wish.quick {
            self.scan("quick", Vec::new());
        }
    }

    /// Says that the app was updated, and looks for something even newer.
    fn greet(&self, quiet: bool) {
        let before: String = files::load(LAST_VERSION);
        if before != env!("CARGO_PKG_VERSION") {
            files::save(LAST_VERSION, &env!("CARGO_PKG_VERSION"));
            if !before.is_empty() {
                self.say(&json!({"type": "arrived", "version": env!("CARGO_PKG_VERSION")}));
            }
        }
        self.away(move || {
            let known = files::home().join(update::FILE).metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
            if Settings::load().updates
                && known.is_none_or(|age| age > Duration::from_secs(3600))
                && let Err(e) = update::look()
            {
                eprintln!("could not look for a new version: {e}");
            }
            json!({"type": "offer", "quiet": quiet, "state": state()})
        });
    }

    /// Notices what the guard or a second start changed.
    fn tick(&mut self, seen: &mut Value) {
        if !self.ready {
            return;
        }
        if self.small {
            let new = alerts::take();
            if !new.is_empty() {
                self.say(&json!({"type": "alerts", "alerts": new}));
            }
            return;
        }
        let ask = files::home().join(ASK);
        if ask.exists() {
            let wish: Value = files::load(ASK);
            let _ = std::fs::remove_file(ask);
            self.window.set_minimized(false);
            self.window.set_focus();
            self.grant(Wish::from_json(&wish));
        }
        self.report(false);
        let times: Vec<_> = ["settings.json", "quarantine.json", "history.json", "release.json", "health.json", "last.json", "drives.json", "defs/definitions.json"]
            .iter()
            .map(|f| files::home().join(f).metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(0, |e| files::now().saturating_sub(e.as_secs())))
            .collect();
        let places = volumes::places();
        if self.places != places {
            self.places = places;
            self.away(|| json!({"type": "drives", "drives": drives()}));
        }
        let now = json!([times, guard::is_running()]);
        if *seen != now {
            if !seen.is_null() {
                self.say(&json!({"type": "state", "state": state()}));
            }
            *seen = now;
        }
    }

    fn scan(&mut self, kind: &'static str, paths: Vec<PathBuf>) {
        if self.scan.is_some() {
            return;
        }
        // A whole drive, such as one that was chosen in the menu of the file manager.
        let drive = if let [one] = &paths[..] { volumes::places().contains(one).then(|| volumes::about(one)).flatten() } else { None };
        let kind = if drive.is_some() { "drive" } else { kind };
        let progress = Arc::new(Progress::default());
        self.scan = Some(Work { progress: progress.clone(), start: Instant::now(), kind, drive });
        self.say(&json!({"type": "page", "page": "scan"}));
        self.report(false);
        let proxy = self.proxy.clone();
        let whole = self.scan.as_ref().and_then(|w| w.drive.clone());
        std::thread::spawn(move || {
            let roots = match kind {
                "quick" => targets::quick(),
                "full" => targets::full(),
                _ => paths,
            };
            // Half of the processor stays free for the user, or more.
            let threads = std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, 4));
            let scanner = Scanner::new();
            let walk = targets::Walk::new(roots, kind == "custom");
            scan::scan(&scanner, if kind == "quick" { walk.quick() } else { walk }, &progress, threads);
            if let Some(drive) = &whole {
                scan::add(&progress, usb::look(drive));
            }
            quarantine::review(&scanner);
            let _ = proxy.send_event(Msg::ScanEnded);
        });
    }

    fn report(&self, ended: bool) {
        let Some(work) = &self.scan else { return };
        let place = work.drive.as_ref().map(|d| d.name.clone()).unwrap_or_default();
        let result = scan::describe(work.kind, &place, &work.progress, work.start.elapsed().as_secs(), ended);
        if ended {
            scan::remember(&result, work.drive.as_ref());
        }
        self.say(&result);
    }

    fn command(&mut self, command: &Value) {
        let text = |key: &str| command[key].as_str().unwrap_or_default().to_owned();
        match command["c"].as_str().unwrap_or_default() {
            "scan" => match text("kind").as_str() {
                "quick" => self.scan("quick", Vec::new()),
                "full" => self.scan("full", Vec::new()),
                what => {
                    if let Some(path) = pick(&self.window, what == "folder") {
                        self.scan("custom", vec![path]);
                    }
                }
            },
            "stop" => {
                if let Some(work) = &self.scan {
                    work.progress.stop.store(true, Ordering::Relaxed);
                }
            }
            "drives" => self.away(|| json!({"type": "drives", "drives": drives()})),
            // Lets the user see again what a worm hid. Nothing is deleted or moved.
            "showHidden" => {
                let path = PathBuf::from(text("path"));
                self.away(move || {
                    let done = usb::show(&path);
                    if let Ok(count) = &done {
                        settings::note("shown", &count.to_string(), &path.to_string_lossy());
                    }
                    json!({"type": "shown", "ok": done.is_ok(), "drives": drives(), "state": state()})
                });
            }
            "scanDrive" => self.scan("custom", vec![text("path").into()]),
            "stopDrive" => drop(std::fs::write(files::home().join(guard::STOP_SCAN), "")),
            "add" => {
                let key = text("key");
                if let ("watched" | "excluded", Some(path)) = (key.as_str(), pick(&self.window, true)) {
                    let mut all = serde_json::to_value(Settings::load()).unwrap_or_default()[&key].as_array().cloned().unwrap_or_default();
                    if !all.contains(&json!(path)) {
                        all.push(json!(path));
                    }
                    self.set(&key, &json!(all));
                }
            }
            "forget" => {
                settings::forget();
                self.say(&json!({"type": "state", "state": state()}));
            }
            what @ ("take" | "delete") => {
                let Ok(finding) = serde_json::from_value::<Finding>(command["finding"].clone()) else { return };
                let delete = what == "delete";
                self.away(move || {
                    let done = if delete { quarantine::delete(&finding) } else { quarantine::take(&finding).map(drop) };
                    if let Err(e) = &done {
                        eprintln!("could not {} {}: {e}", if delete { "delete" } else { "move" }, finding.path.display());
                    }
                    if done.as_ref().is_err_and(|e| matches!(quarantine::reason(e), "gone" | "changed")) {
                        settings::note("gone", &finding.name, &finding.path.to_string_lossy());
                    }
                    json!({"type": "handled", "path": finding.path, "delete": delete, "why": done.err().map(|e| quarantine::reason(&e))})
                });
            }
            // The system asks for the password in a window of its own.
            "allow" => self.away(|| {
                let done = platform::own().and_then(|own| helper::ask(&own));
                if let Err(e) = &done {
                    eprintln!("no rights: {e}");
                }
                json!({"type": "allowed", "ok": done.is_ok(), "state": state()})
            }),
            "disallow" => self.away(|| {
                let done = helper::ask_to_remove();
                json!({"type": "allowed", "ok": done.is_ok(), "state": state()})
            }),
            "trust" => {
                let mut settings = Settings::load();
                let hash = text("sha256");
                if hash.len() == 64 && !settings.trusted.contains(&hash) {
                    settings.trusted.push(hash);
                    settings.save();
                    settings::note("trusted", &text("name"), &text("path"));
                }
            }
            "restore" | "erase" => {
                let (id, back) = (text("id"), command["c"] == "restore");
                let done = if back { quarantine::restore(&id) } else { quarantine::erase(&id).map(|()| PathBuf::new()) };
                self.say(&json!({"type": "done", "what": command["c"], "ok": done.is_ok(), "path": done.unwrap_or_default()}));
                self.say(&json!({"type": "state", "state": state()}));
            }
            "set" => self.set(&text("key"), &command["value"]),
            "definitions" => self.away(|| {
                let done = defs::update();
                if let Err(e) = &done {
                    eprintln!("could not update the definitions: {e}");
                }
                if done.as_ref().is_ok_and(|new| *new) {
                    quarantine::review(&Scanner::new());
                }
                json!({"type": "definitions", "result": match done { Ok(true) => "new", Ok(false) => "same", Err(_) => "failed" }})
            }),
            "health" => self.away(|| json!({"type": "health", "health": health::look()})),
            // Reads and tells, and changes nothing.
            "deep" => self.away(|| json!({"type": "deep", "deep": deep::look()})),
            "data" => {
                let name = match text("name").as_str() {
                    "news" => "news.json",
                    "holes" => "holes.json",
                    _ => return,
                };
                let data: Value = serde_json::from_slice(&defs::read(name)).unwrap_or_default();
                self.say(&json!({"type": "data", "name": command["name"], "data": data}));
            }
            "site" => {
                let host = text("host");
                self.say(&json!({"type": "site", "host": host, "bad": defs::is_bad_site(&host), "like": defs::imitates(&host)}));
            }
            "open" => {
                let url = text("url");
                // What the page can ask for is limited, whatever it was given to show.
                if ["https://", "ms-settings:", "windowsdefender:", "x-apple.systempreferences:"].iter().any(|s| url.starts_with(s)) && !url.contains(['"', ' ', '\n']) {
                    platform::open(&url);
                }
            }
            "reveal" => platform::reveal(&PathBuf::from(text("path"))),
            "main" => {
                // A drive to scan, or a page to show.
                match text("path") {
                    path if path.is_empty() => platform::start(&[&format!("--page={}", text("page"))]),
                    path => platform::start(&[&path]),
                }
                let _ = self.proxy.send_event(Msg::Close);
            }
            "close" => drop(self.proxy.send_event(Msg::Close)),
            "checkUpdate" => self.away(|| {
                let found = update::look();
                let result = match &found {
                    Ok(r) if r.is_new() && r.asset().is_some() => "new",
                    Ok(_) => "same",
                    Err(_) => "failed",
                };
                json!({"type": "updateChecked", "result": result, "state": state()})
            }),
            "loadUpdate" if !self.updating => {
                self.updating = true;
                self.cancel = Arc::default();
                let (proxy, cancel) = (self.proxy.clone(), self.cancel.clone());
                self.away(move || {
                    let release: Release = files::load(update::FILE);
                    let all = release.asset().map_or(1, |a| a.size.max(1));
                    let done = update::load(&update::folder(), &release, |bytes| {
                        let _ = proxy.send_event(Msg::Say(json!({"type": "updateProgress", "percent": (bytes * 100 / all).min(99), "bytes": bytes})));
                        !cancel.load(Ordering::Relaxed)
                    });
                    if let Err(e) = &done {
                        eprintln!("could not load the update: {e}");
                    }
                    let why = done.err().map(|e| match e.kind() {
                        std::io::ErrorKind::InvalidData => "damaged",
                        std::io::ErrorKind::Interrupted => "cancelled",
                        _ => "failed",
                    });
                    json!({"type": "updateLoaded", "ok": why.is_none(), "why": why})
                });
            }
            "cancelUpdate" => self.cancel.store(true, Ordering::Relaxed),
            // The window about this version was seen, so it does not open by itself again.
            "seenUpdate" => files::save(SEEN, &text("version")),
            "installUpdate" if !self.updating => {
                self.updating = true;
                let proxy = self.proxy.clone();
                std::thread::spawn(move || {
                    let release: Release = files::load(update::FILE);
                    // The old guard would keep running from a file that is replaced.
                    guard::stop();
                    let done = update::install(&update::folder(), &release).map_err(|e| e.to_string());
                    if done.is_ok() {
                        settings::note("app", &release.version, "");
                    } else if Settings::load().guard {
                        guard::start();
                    }
                    let _ = proxy.send_event(Msg::Installed(done));
                });
            }
            "page" => platform::open(&format!("{}/latest", crate::fetch::PAGE)),
            "error" => eprintln!("the page: {}", text("text")),
            other => eprintln!("unknown command {other}"),
        }
    }

    fn set(&self, key: &str, value: &Value) {
        let mut settings = Settings::load();
        let mut all = serde_json::to_value(&settings).unwrap_or_default();
        if all.get(key).is_none() {
            return;
        }
        all[key] = value.clone();
        // A value of the wrong kind changes nothing.
        let Ok(new) = serde_json::from_value(all) else { return };
        let before = std::mem::replace(&mut settings, new);
        settings.save();
        if before.strict != settings.strict {
            defs::share();
        }
        if before.guard != settings.guard {
            let on = settings.guard;
            if let Err(e) = platform::starts_with_system(on) {
                eprintln!("cannot change the start with the system: {e}");
            }
            self.away(move || {
                if on {
                    guard::start();
                    // It says that it is there a moment later.
                    (0..30).take_while(|_| !guard::is_running()).for_each(|_| std::thread::sleep(Duration::from_millis(100)));
                } else {
                    guard::stop();
                }
                json!({"type": "state", "state": state()})
            });
        }
        self.say(&json!({"type": "state", "state": state()}));
    }
}

/// The drives, with what the last scan of each said.
fn drives() -> Value {
    let visits = volumes::visits();
    volumes::all().iter().map(|d| json!({"drive": d, "visit": visits.get(&d.id), "hidden": usb::hidden(d)})).collect()
}

fn pick(window: &Window, folder: bool) -> Option<PathBuf> {
    let dialog = rfd::FileDialog::new().set_parent(window);
    if folder { dialog.pick_folder() } else { dialog.pick_file() }
}

/// Findings that nobody has dealt with, if their files are still there.
pub fn waiting() -> Vec<Finding> {
    let mut all: Vec<Finding> = Vec::new();
    for event in settings::history() {
        match event.what.as_str() {
            "scan" | "found" => {
                let new: Vec<Finding> = event.more["findings"].as_array().into_iter().flatten().filter_map(|f| serde_json::from_value(f.clone()).ok()).collect();
                all.retain(|f| new.iter().all(|n| n.path != f.path));
                // Without the hash nobody knows whether it is still the same file.
                all.extend(new.into_iter().filter(|f| !f.sha256.is_empty()));
            }
            "quarantined" | "deleted" | "restored" | "trusted" | "gone" | "cleared" => all.retain(|f| f.path != std::path::Path::new(&event.path)),
            _ => {}
        }
    }
    let settings = Settings::load();
    all.retain(|f| !settings.trusted.contains(&f.sha256) && !settings.is_excluded(&f.path) && f.path.is_file());
    all
}

/// All that the page shows.
fn state() -> Value {
    let release: Release = files::load(update::FILE);
    let ready = update::waiting(&update::folder()).is_some_and(|r| r.version == release.version);
    let about = defs::about();
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "system": std::env::consts::OS,
        "settings": Settings::load(),
        "guard": guard::is_running(),
        "rights": {"ready": helper::is_ready(), "ours": helper::is_ours()},
        "definitions": {"version": about.version, "time": about.time, "counts": about.counts},
        "checked": files::load::<guard::Diary>(guard::DIARY).definitions,
        "last": files::load::<Value>("last.json"),
        "health": files::load::<Value>(health::FILE),
        "deep": files::load::<Value>(deep::FILE),
        "quarantine": quarantine::list(),
        "history": settings::history(),
        "waiting": waiting(),
        "release": if release.is_new() && release.asset().is_some() {
            json!({"version": release.version, "date": release.date, "notes": release.notes, "urgent": release.is_urgent(), "size": release.asset().map_or(0, |a| a.size), "ready": ready, "seen": files::load::<String>(SEEN) == release.version})
        } else {
            Value::Null
        },
    })
}
