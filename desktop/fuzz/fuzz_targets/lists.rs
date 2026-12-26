//! What comes from the internet: signed lists, and the definitions if somebody ever had the key for them.
#![no_main]
#![allow(dead_code)]

include!("../app.rs");

use base64::{Engine, engine::general_purpose::STANDARD};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = signed::open(data, signed::By::Release);
    if let Some(known) = defs::Known::new(data.to_vec()) {
        for tag in [b"S256", b"SHA1", b"MD5 ", b"APKN"] {
            for mark in [[0; 8], [0x7f; 8], [0xff; 8]] {
                known.find(tag, &mark);
            }
        }
    }
    if let Some(rules) = rules::Rules::new(&STANDARD.encode(data)) {
        rules.find(rules::Kind::Script, data);
    }
});
