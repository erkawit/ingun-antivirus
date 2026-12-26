use std::{env, fs, path::Path};

const FILES: [&str; 6] = ["malware.bin", "sites.bin", "catalog.json", "holes.json", "news.json", "definitions.json"];

fn main() {
    println!("cargo:rerun-if-changed=../assets\ncargo:rerun-if-changed=../defs");
    let out = env::var("OUT_DIR").unwrap();
    let out = Path::new(&out);
    // The icons are stored raw so that the app needs no image decoder.
    let icon = image::open("../assets/icon-256.png").expect("icon");
    for size in [32, 64] {
        let small = icon.resize_exact(size, size, image::imageops::FilterType::Lanczos3);
        fs::write(out.join(format!("icon-{size}.rgba")), small.to_rgba8().as_raw()).expect("writing the icon");
    }
    // What the app knows before it was ever online.
    for name in FILES {
        fs::copy(Path::new("../defs").join(name), out.join(name)).unwrap_or_else(|e| panic!("run python3 intel/build.py defs first: {name}: {e}"));
    }
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && cfg!(windows) {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/icon.ico");
        res.set("ProductName", "IngUn Antivirus");
        res.set("FileDescription", "IngUn Antivirus");
        res.set_manifest_file("app.manifest");
        res.compile().expect("embedding Windows resources");
    }
}
