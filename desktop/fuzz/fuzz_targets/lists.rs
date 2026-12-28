//! What comes from the internet: signed lists, and the definitions if somebody ever had the key for them.
#![no_main]
#![allow(dead_code)]

include!("../app.rs");

use base64::{Engine, engine::general_purpose::STANDARD};
use libfuzzer_sys::fuzz_target;

static RULES: std::sync::LazyLock<[lookalike::Rules; 2]> = std::sync::LazyLock::new(|| {
    let rules: lookalike::Rules = serde_json::from_str(include_str!("../../../intel/web.json")).unwrap();
    [lookalike::Rules { strict: true, ..rules.clone() }, rules]
});

fuzz_target!(|data: &[u8]| {
    let _ = signed::open(data, signed::By::Release);
    if let Some(known) = defs::Known::new(data.to_vec()) {
        for tag in [b"S256", b"SHA1", b"MD5 ", b"U256", b"APKN"] {
            for mark in [[0; 8], [0x7f; 8], [0xff; 8]] {
                known.find(tag, &mark);
            }
        }
    }
    if let Some(rules) = rules::Rules::new(&STANDARD.encode(data)) {
        rules.find(rules::Kind::Script, data);
    }
    // Names of sites and titles of pages, as they come from the web.
    let text = String::from_utf8_lossy(data);
    let (host, title) = text.split_once('\n').unwrap_or((&text, ""));
    for rules in RULES.iter() {
        rules.name(host);
        rules.page(host, true, &lookalike::Page { title: title.into(), password: true, ..Default::default() });
    }
});
