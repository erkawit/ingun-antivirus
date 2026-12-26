//! Any file at all may arrive in the downloads. None of them may trip the scanner.
#![no_main]
#![allow(dead_code)]

include!("../app.rs");

use libfuzzer_sys::fuzz_target;
use std::{fs, path::PathBuf, sync::LazyLock};

static SCANNER: LazyLock<scan::Scanner> = LazyLock::new(scan::Scanner::new);
static FOLDER: LazyLock<PathBuf> = LazyLock::new(|| {
    let folder = std::env::temp_dir().join(format!("ingun-fuzz-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    folder
});
const NAMES: [&str; 8] = ["a.zip", "a.docm", "a.doc", "a.pdf", "a.ps1", "a.lnk", "a.php", "a"];

fuzz_target!(|data: &[u8]| {
    let Some((first, rest)) = data.split_first() else { return };
    let path = FOLDER.join(NAMES[usize::from(*first) % NAMES.len()]);
    fs::write(&path, rest).unwrap();
    let _ = SCANNER.file(&path);
});
