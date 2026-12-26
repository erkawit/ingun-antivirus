//! Lists that only count with the project's signature: the one of the latest release and the one of the definitions.
//!
//! Such a list is a text whose last line is `signature: ` and an ECDSA P-256 signature of all the bytes before that
//! line, in Base64. Text and signature are one file, so they cannot be out of step with each other. The lists
//! contain the SHA-256 of all other files. So somebody who takes over the place of the downloads, but does not have
//! the private keys, can keep updates away and can change nothing. `tools/sign.html` and `intel/sign.py` sign.

use base64::{Engine, engine::general_purpose::STANDARD};
use p256::ecdsa::{Signature, VerifyingKey, signature::Verifier};
use std::io;

const MARK: &[u8] = b"\nsignature: ";
/// How a P-256 public key begins in SubjectPublicKeyInfo. The point follows.
const SPKI: [u8; 26] = [
    0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00,
];

/// Whose signature it has to be.
#[derive(Clone, Copy)]
pub enum By {
    /// The key for new versions, which is kept outside GitHub.
    Release,
    /// The key for definitions, which GitHub Actions uses every few hours.
    Definitions,
}

fn keys(by: By) -> String {
    // Tests sign with a key of their own.
    if cfg!(feature = "testing") {
        return std::env::var("INGUN_KEY").unwrap_or_default();
    }
    match by {
        By::Release => include_str!("../../keys/release.txt"),
        By::Definitions => include_str!("../../keys/definitions.txt"),
    }
    .into()
}

fn key(line: &str) -> Option<VerifyingKey> {
    let data = STANDARD.decode(line.split('#').next()?.trim()).ok()?;
    VerifyingKey::from_sec1_bytes(data.strip_prefix(&SPKI)?).ok()
}

/// The text without its signature, if that is right.
pub fn open(data: &[u8], by: By) -> io::Result<&[u8]> {
    open_with(data, &keys(by)).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "the signature is not the project's"))
}

fn open_with<'a>(data: &'a [u8], keys: &str) -> Option<&'a [u8]> {
    let at = data.windows(MARK.len()).rposition(|w| w == MARK)?;
    let signature = STANDARD.decode(data[at + MARK.len()..].trim_ascii()).ok()?;
    let signature = Signature::from_der(&signature).ok()?;
    let text = &data[..at];
    keys.lines().filter_map(key).any(|k| k.verify(text, &signature).is_ok()).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Made with openssl. The Android app has the same test.
    const KEY: &str = "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE+Ruzsc0ZocUigS1EdMtFDkRX4w8xIRl7cEiBHrUtFcBd7CoDX2I4Fpr+MTJ3IjLifjSlEKj759h4SltVn7Hluw==";
    const OTHER: &str = "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEvFZUx1nab+kAipJaOIgxSt/Cc/uCou1+d/a9vv6xGWkMEBF/fRWCBildU3vRf6j9LlQ7WS7q5vEVftB13QU9SQ==";
    const SIGNED: &str = "{\"version\": \"1.2.3\"}\nsignature: MEUCIQDk9BPc87Yc4LFwJMTx+5MmF4GJTVTeFuEt1AJDVZFkywIgf8BQSr2xhNJ+zyoQnPh7ahFT97dLDrdS50JlGrFjlBI=\n";

    #[test]
    fn only_the_right_key_opens_a_list() {
        assert_eq!(open_with(SIGNED.as_bytes(), KEY), Some(&b"{\"version\": \"1.2.3\"}"[..]));
        assert!(open_with(SIGNED.as_bytes(), &format!("# old and new\n{OTHER} # old\n{KEY} # new\n")).is_some());
        for keys in ["", "# none yet", OTHER, "AAAA", &KEY[..40]] {
            assert!(open_with(SIGNED.as_bytes(), keys).is_none(), "{keys}");
        }
    }

    #[test]
    fn a_changed_list_stays_closed() {
        // Every bit counts, in the text and in the signature.
        for at in 0..SIGNED.trim_end().len() {
            for bit in 0..8 {
                let mut wrong = SIGNED.as_bytes().to_vec();
                wrong[at] ^= 1 << bit;
                assert!(open_with(&wrong, KEY).is_none(), "byte {at} bit {bit}");
            }
        }
        for wrong in ["", "signature: ", "\nsignature: ", "{\"version\": \"1.2.3\"}", &SIGNED[..SIGNED.len() - 20], &format!("{{}}{SIGNED}"), &format!("{SIGNED}{{}}")] {
            assert!(open_with(wrong.as_bytes(), KEY).is_none(), "{wrong}");
        }
    }

    #[test]
    fn the_keys_of_the_project_can_be_read() {
        for list in [include_str!("../../keys/release.txt"), include_str!("../../keys/definitions.txt")] {
            for line in list.lines().filter(|l| !l.split('#').next().unwrap_or_default().trim().is_empty()) {
                assert!(key(line).is_some(), "{line}");
            }
        }
    }
}
