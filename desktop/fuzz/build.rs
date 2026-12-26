use std::{env, fs, path::Path};

/// The definitions that the app carries, as in `../build.rs`.
fn main() {
    println!("cargo:rerun-if-changed=../../defs");
    let out = env::var("OUT_DIR").unwrap();
    for name in ["malware.bin", "sites.bin", "catalog.json", "holes.json", "news.json", "definitions.json"] {
        fs::copy(Path::new("../../defs").join(name), Path::new(&out).join(name)).unwrap_or_else(|e| panic!("run python3 intel/build.py defs first: {name}: {e}"));
    }
}
