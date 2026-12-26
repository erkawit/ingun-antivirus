// The parts of the app that read what others wrote. The app is one program, so its files are used directly.
#[path = "../src/defs.rs"]
pub mod defs;
#[path = "../src/fetch.rs"]
pub mod fetch;
#[path = "../src/files.rs"]
pub mod files;
#[path = "../src/platform.rs"]
pub mod platform;
#[path = "../src/rules.rs"]
pub mod rules;
#[path = "../src/scan.rs"]
pub mod scan;
#[path = "../src/settings.rs"]
pub mod settings;
#[path = "../src/signed.rs"]
pub mod signed;
