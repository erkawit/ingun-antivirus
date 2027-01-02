// The parts of the app that read what others wrote. The app is one program, so its files are used directly.
#[path = "../src/defs.rs"]
pub mod defs;
#[path = "../src/fetch.rs"]
pub mod fetch;
#[path = "../src/files.rs"]
pub mod files;
#[path = "../src/lookalike.rs"]
pub mod lookalike;
#[path = "../src/phones.rs"]
pub mod phones;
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
#[path = "../src/volumes.rs"]
pub mod volumes;

/// Asks other programs and not the contents, so the attack goes on without it.
pub mod trust {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Maker {
        System,
        Other,
        Nobody,
    }

    pub fn maker(_: &std::path::Path) -> Maker {
        Maker::Nobody
    }

    pub fn is_kept(_: &std::path::Path, _: bool) -> bool {
        false
    }
}
