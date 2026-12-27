//! The screens of the installer, which are the app's own and work like those of IngUn Explorer.
//!
//! On Windows the setup program unpacks the app, starts it with `--setup`, and is then called again without a
//! window to do the actual work (`package/windows.iss`). On macOS the app shows these screens when it is opened
//! from the disk image, and copies itself to Applications.

use crate::{
    helper,
    window::{HOME, page},
};
use serde_json::{Value, json};
use std::{io, path::PathBuf, time::Duration};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Icon, WindowBuilder},
};
use wry::{WebContext, WebViewBuilder};

enum Msg {
    Ui(String),
    Say(Value),
    Leave,
}

/// What the person chose, or what was there before.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    folder: PathBuf,
    /// A copy is there already.
    old: bool,
    everyone: bool,
    /// Whether a shortcut goes on the desktop. An update by the app itself leaves the desktop as it is.
    shortcut: Option<bool>,
    /// The setup program (Windows).
    program: PathBuf,
}

impl Plan {
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    fn from(arguments: &[String]) -> Self {
        let of = |name: &str| arguments.iter().find_map(|a| a.strip_prefix(name)).unwrap_or_default();
        Self { folder: of("--dir=").into(), old: of("--old=") == "1", everyone: of("--all=") == "1", shortcut: None, program: of("--exe=").into() }
    }
}

/// Shows the screens until the app is in place or the person closes them.
pub fn run(arguments: &[String]) {
    let mut plan = system::plan(arguments);
    // The app itself asked for this update, so no press is needed.
    let auto = plan.old && arguments.iter().any(|a| a == "--auto");
    #[allow(unused_mut)]
    let mut event_loop = EventLoopBuilder::<Msg>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let icon = Icon::from_rgba(include_bytes!(concat!(env!("OUT_DIR"), "/icon-64.rgba")).to_vec(), 64, 64).ok();
    let size = LogicalSize::new(920.0, 580.0);
    #[allow(unused_mut)]
    let mut window = WindowBuilder::new().with_title("IngUn Antivirus").with_inner_size(size).with_resizable(false).with_visible(false).with_window_icon(icon);
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS, WindowBuilderExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Regular);
        window = window.with_titlebar_transparent(true).with_fullsize_content_view(true).with_title_hidden(true);
    }
    #[cfg(not(target_os = "macos"))]
    {
        window = window.with_decorations(false);
    }
    #[cfg(windows)]
    {
        use tao::platform::windows::WindowBuilderExtWindows;
        window = window.with_undecorated_shadow(true);
    }
    if let Some(screen) = event_loop.primary_monitor() {
        let (own, all, at) = (size.to_physical::<i32>(screen.scale_factor()), screen.size(), screen.position());
        window = window.with_position(tao::dpi::PhysicalPosition::new(at.x + (all.width as i32 - own.width).max(0) / 2, at.y + (all.height as i32 - own.height).max(0) / 2));
    }
    let window = window.build(&event_loop).expect("a window");
    // Nothing of the installer belongs in the folder of the app.
    let mut context = WebContext::new(Some(std::env::temp_dir().join("IngUn Antivirus Setup")));
    let ipc = proxy.clone();
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("ingun".into(), |_, request| page(request.uri().path()))
        .with_url(format!("{HOME}setup.html"))
        .with_navigation_handler(|url| url.starts_with(HOME))
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_ipc_handler(move |request| drop(ipc.send_event(Msg::Ui(request.into_body()))))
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
        // The setup program then shows its own screens instead.
        eprintln!("the web engine does not start: {e}");
        std::process::exit(1);
    });
    let say = move |message: &Value| {
        if let Err(e) = view.evaluate_script(&format!("receive({message})")) {
            eprintln!("cannot reach the page: {e}");
        }
    };
    let mut program = PathBuf::new();
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } | Event::UserEvent(Msg::Leave) => *flow = ControlFlow::Exit,
            Event::UserEvent(Msg::Say(message)) => {
                if message["type"] == "done" {
                    program = message["program"].as_str().unwrap_or_default().into();
                }
                say(&message);
            }
            Event::UserEvent(Msg::Ui(text)) => {
                let command: Value = serde_json::from_str(&text).unwrap_or_default();
                match command["c"].as_str().unwrap_or_default() {
                    "ready" => {
                        say(&json!({
                            "type": "start", "version": env!("CARGO_PKG_VERSION"), "system": std::env::consts::OS, "updating": plan.old, "auto": auto, "rights": helper::is_ready(),
                            "options": !cfg!(target_os = "macos"), "folder": plan.folder, "everyone": plan.everyone,
                        }));
                        window.set_visible(true);
                        window.set_focus();
                    }
                    "drag" => drop(window.drag_window()),
                    "minimize" => window.set_minimized(true),
                    "close" => *flow = ControlFlow::Exit,
                    "pick" => {
                        if let Some(folder) = pick(&window) {
                            say(&json!({"type": "folder", "folder": folder.join("IngUn Antivirus")}));
                        }
                    }
                    "install" => {
                        if let Some(folder) = command["folder"].as_str().map(str::trim).filter(|f| !f.is_empty()) {
                            plan.folder = folder.into();
                        }
                        plan.everyone = command["everyone"].as_bool().unwrap_or(plan.everyone);
                        plan.shortcut = command["shortcut"].as_bool();
                        let (plan, proxy) = (plan.clone(), proxy.clone());
                        std::thread::spawn(move || {
                            if auto {
                                // The old copy is closing just now.
                                std::thread::sleep(Duration::from_millis(800));
                            }
                            let done = system::install(&plan, &|percent| drop(proxy.send_event(Msg::Say(json!({"type": "progress", "percent": percent})))));
                            if let Ok(program) = &done
                                && !cfg!(target_os = "linux")
                                && !helper::is_ready()
                            {
                                // Now, once, and not when the first threat is found. The app works without it too.
                                let _ = proxy.send_event(Msg::Say(json!({"type": "asking"})));
                                if let Err(e) = helper::ask(program) {
                                    eprintln!("no rights: {e}");
                                }
                            }
                            let _ = proxy.send_event(Msg::Say(match done {
                                Ok(program) => json!({"type": "done", "program": program}),
                                Err(e) => json!({"type": "failed", "why": e.to_string(), "blocked": e.kind() == io::ErrorKind::PermissionDenied}),
                            }));
                        });
                    }
                    "launch" => match system::launch(&program) {
                        Ok(()) => {
                            // Leaving at once would let some other window come to the front.
                            let proxy = proxy.clone();
                            std::thread::spawn(move || {
                                std::thread::sleep(Duration::from_millis(1200));
                                let _ = proxy.send_event(Msg::Leave);
                            });
                        }
                        Err(e) => say(&json!({"type": "failed", "why": e.to_string()})),
                    },
                    other => eprintln!("unknown command {other}"),
                }
            }
            _ => {}
        }
    });
}

#[cfg(not(target_os = "linux"))]
fn pick(window: &tao::window::Window) -> Option<PathBuf> {
    rfd::FileDialog::new().set_parent(window).pick_folder()
}

#[cfg(target_os = "linux")]
fn pick(_: &tao::window::Window) -> Option<PathBuf> {
    None
}

/// Whether the app was opened from its disk image. macOS runs a copy that it does not trust yet from a hidden
/// folder instead, which has nothing of the image in its name.
pub fn is_disk_image() -> bool {
    let own = std::env::current_exe().unwrap_or_default();
    let own = own.to_string_lossy();
    cfg!(target_os = "macos") && (own.starts_with("/Volumes/") || own.contains("/AppTranslocation/"))
}

#[cfg(windows)]
mod system {
    use super::*;
    use crate::platform::quietly;
    use std::{fs, os::windows::process::CommandExt, path::Path, process::Command};

    pub fn plan(arguments: &[String]) -> Plan {
        Plan::from(arguments)
    }

    /// The last line of the log that tells of an error, without its time.
    fn reason(log: &Path) -> Option<String> {
        let text = fs::read(log).ok()?;
        let text = String::from_utf8_lossy(&text);
        let line = text.lines().rev().find(|l| l.to_ascii_lowercase().contains("error"))?;
        Some(line.trim_start_matches(|c: char| c.is_ascii_digit() || "-:. \u{feff}".contains(c)).to_owned())
    }

    pub fn install(plan: &Plan, say: &dyn Fn(u64)) -> io::Result<PathBuf> {
        let work = std::env::temp_dir().join(format!("ingun-setup-{}", std::process::id()));
        fs::create_dir_all(&work)?;
        let (progress, log) = (work.join("progress"), work.join("log.txt"));
        let mut command = Command::new(&plan.program);
        command.args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]).arg(if plan.everyone { "/ALLUSERS" } else { "/CURRENTUSER" });
        // The setup program reads its command line in its own way, with the quotes after the name.
        for (name, path) in [("DIR", &plan.folder), ("PROGRESSFILE", &progress), ("LOG", &log)] {
            if !path.as_os_str().is_empty() {
                command.raw_arg(format!("/{name}=\"{}\"", path.display()));
            }
        }
        if let Some(on) = plan.shortcut {
            command.raw_arg(format!("/TASKS=\"{}\"", if on { "desktopicon" } else { "" }));
        }
        quietly(&mut command);
        let mut work_on = command.spawn()?;
        let ended = loop {
            if let Some(status) = work_on.try_wait()? {
                break status;
            }
            if let Some(percent) = fs::read_to_string(&progress).ok().and_then(|t| t.trim().parse().ok()) {
                say(percent);
            }
            std::thread::sleep(Duration::from_millis(80));
        };
        let place = fs::read_to_string(work.join("progress.dir")).map(|t| PathBuf::from(t.trim())).unwrap_or_else(|_| plan.folder.clone());
        let why = reason(&log);
        let _ = fs::remove_dir_all(&work);
        if !ended.success() {
            return Err(io::Error::other(why.unwrap_or_else(|| ended.to_string())));
        }
        say(100);
        Ok(place.join("IngUnAntivirus.exe"))
    }

    pub fn launch(program: &Path) -> io::Result<()> {
        Command::new(program).current_dir(program.parent().unwrap_or(program)).spawn().map(drop)
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::*;
    use crate::{platform, update};
    use std::{fs, path::Path, process::Command};

    const NAME: &str = "IngUn Antivirus.app";

    /// People without administrator rights get their own Applications folder.
    fn applications() -> PathBuf {
        let probe = Path::new("/Applications/.ingun-antivirus");
        if fs::create_dir(probe).and_then(|()| fs::remove_dir(probe)).is_ok() { "/Applications".into() } else { dirs::home_dir().unwrap_or_default().join("Applications") }
    }

    pub fn plan(_: &[String]) -> Plan {
        let folder = applications();
        Plan { old: folder.join(NAME).exists(), folder, ..Plan::default() }
    }

    fn size(folder: &Path) -> u64 {
        let all = fs::read_dir(folder).into_iter().flatten().flatten();
        all.map(|e| if e.file_type().is_ok_and(|t| t.is_dir()) { size(&e.path()) } else { e.metadata().map_or(0, |m| m.len()) }).sum()
    }

    pub fn install(plan: &Plan, say: &dyn Fn(u64)) -> io::Result<PathBuf> {
        let own = std::env::current_exe()?;
        let source = own.ancestors().nth(3).filter(|p| p.extension().is_some_and(|e| e == "app")).ok_or_else(|| io::Error::other("not in an app bundle"))?.to_owned();
        fs::create_dir_all(&plan.folder)?;
        let app = plan.folder.join(NAME);
        let program = app.join("Contents/MacOS/ingun-antivirus");
        if program.exists() {
            // The guard of the old version has no window that could be asked.
            let _ = Command::new(&program).arg("--quit").status();
            platform::end_programs(&program);
        }
        let all = size(&source).max(1);
        let (from, to) = (source, app.clone());
        let work = std::thread::spawn(move || update::place(&from, &to));
        while !work.is_finished() {
            say((size(&update::beside(&app)) * 100 / all).min(98));
            std::thread::sleep(Duration::from_millis(100));
        }
        work.join().unwrap_or_else(|_| Err(io::Error::other("the copy ended early")))?;
        say(100);
        Ok(program)
    }

    pub fn launch(program: &Path) -> io::Result<()> {
        // -n, because this installer is the same app and still open.
        let app = program.ancestors().nth(3).unwrap_or(program);
        Command::new("/usr/bin/open").arg("-n").arg(app).spawn().map(drop)
    }
}

/// Development only: shows the screens and pretends to work.
#[cfg(target_os = "linux")]
mod system {
    use super::*;
    use std::path::Path;

    pub fn plan(arguments: &[String]) -> Plan {
        Plan::from(arguments)
    }

    pub fn install(plan: &Plan, say: &dyn Fn(u64)) -> io::Result<PathBuf> {
        for percent in 0..=100 {
            say(percent);
            std::thread::sleep(Duration::from_millis(40));
        }
        if plan.folder.ends_with("full") { Err(io::Error::other("Disk full")) } else { Ok(plan.folder.join("IngUnAntivirus.exe")) }
    }

    pub fn launch(_: &Path) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setup_program_says_what_is_there() {
        let arguments = ["--setup", r"--exe=C:\a b\setup.exe", r"--dir=C:\x y\IngUn Antivirus", "--old=1", "--all=0", "--auto"].map(String::from);
        let plan = Plan::from(&arguments);
        assert_eq!(plan.program, PathBuf::from(r"C:\a b\setup.exe"));
        assert_eq!(plan.folder, PathBuf::from(r"C:\x y\IngUn Antivirus"));
        assert!(plan.old && !plan.everyone && plan.shortcut.is_none());
        assert_eq!(Plan::from(&[]), Plan::default());
    }
}
