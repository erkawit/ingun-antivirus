//! Phone numbers in pages and notes that scam gangs use. `intel/phones.json` holds the rules, the same file as in IngUn
//! Call, which judges the numbers that ring the phone. Here only numbers written with their country code count, since
//! a number without one belongs to wherever the reader is.

use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default)]
struct File {
    thai_markers: Vec<Marker>,
    risky_regions: Vec<Region>,
    risky_codes: Vec<Code>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Marker {
    prefix: String,
    level: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Region {
    code: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Code {
    code: String,
    kind: String,
}

/// The beginnings of numbers to warn about, each with its name in the app.
#[derive(Default)]
pub struct Phones {
    starts: Vec<(String, &'static str)>,
}

/// Fewer digits than this after the + are no phone number; more than this are not either.
const SHORTEST: usize = 8;
const LONGEST: usize = 15;

impl Phones {
    pub fn new(rules: &serde_json::Value) -> Self {
        let Ok(file) = File::deserialize(rules) else { return Self::default() };
        let mut starts = Vec::new();
        // A Thai number that roams abroad is no sign of anything in a file.
        for m in file.thai_markers.iter().filter(|m| m.level == "danger") {
            starts.push((m.prefix.clone(), "Phone.InternetCallAbroad"));
        }
        for r in &file.risky_regions {
            starts.push((r.code.clone(), "Phone.ScamCentres"));
        }
        for c in &file.risky_codes {
            starts.push((c.code.clone(), if c.kind == "premium_rate" { "Phone.PremiumRate" } else { "Phone.Satellite" }));
        }
        starts.retain(|(s, _)| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
        // The longest beginning first, in case one is a part of another.
        starts.sort_by_key(|(s, _)| std::cmp::Reverse(s.len()));
        Self { starts }
    }

    /// The name of the first number in the text that the rules warn about.
    pub fn find(&self, text: &[u8]) -> Option<String> {
        if self.starts.is_empty() {
            return None;
        }
        let mut at = 0;
        while let Some(plus) = text[at..].iter().position(|&b| b == b'+').map(|p| p + at) {
            at = plus + 1;
            // Base64 and other codes have a + inside words; a phone number stands apart.
            if plus > 0 && (text[plus - 1].is_ascii_alphanumeric() || matches!(text[plus - 1], b'/' | b'=' | b'+' | b'%')) {
                continue;
            }
            let Some(digits) = number(&text[plus + 1..]) else { continue };
            if let Some((_, name)) = self.starts.iter().find(|(s, _)| digits.starts_with(s.as_str())) {
                return Some((*name).to_owned());
            }
        }
        None
    }
}

/// The digits of a number written after a +, with the spaces, dashes, dots and brackets people put in.
fn number(text: &[u8]) -> Option<String> {
    let mut digits = String::new();
    let mut end = 0;
    for (i, &b) in text.iter().enumerate().take(LONGEST * 2 + 4) {
        if b.is_ascii_digit() {
            digits.push(b as char);
            end = i + 1;
        } else if digits.is_empty() || !matches!(b, b' ' | b'-' | b'.' | b'(' | b')') {
            break;
        }
    }
    // What follows the number must not go on as a word or a code.
    let next = text.get(end).copied().unwrap_or(b' ');
    let apart = !(next.is_ascii_alphanumeric() || matches!(next, b'/' | b'=' | b'+' | b'_'));
    (apart && (SHORTEST..=LONGEST).contains(&digits.len())).then_some(digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phones() -> Phones {
        Phones::new(&serde_json::from_str(include_str!("../../intel/phones.json")).unwrap())
    }

    #[test]
    fn numbers_from_where_scams_come_are_found() {
        let p = phones();
        for (text, name) in [
            ("<a href=\"tel:+85512345678\">โทรเลย</a>", "Phone.ScamCentres"),
            ("ติดต่อเจ้าหน้าที่ +855 12 345 678 ด่วน", "Phone.ScamCentres"),
            ("Call +95 9 123 456 789 now", "Phone.ScamCentres"),
            ("LINE/WhatsApp: +856-20-5555-1234", "Phone.ScamCentres"),
            ("โทร +697 81 234 5678 เพื่อยืนยันบัญชี", "Phone.InternetCallAbroad"),
            ("Support (+881) 6 1234 5678", "Phone.Satellite"),
            ("+979 1234 5678", "Phone.PremiumRate"),
        ] {
            assert_eq!(p.find(text.as_bytes()).as_deref(), Some(name), "{text}");
        }
    }

    #[test]
    fn other_numbers_and_codes_are_left_alone() {
        let p = phones();
        for text in [
            "โทร 02 123 4567 หรือ +66 81 234 5678",
            "Tokyo office: +81 3 1234 5678",
            "roaming: +698 81 234 5678",
            "data:image/png;base64,iVBORw0KGgo+85512345678AAA",
            "x=a+85512345678",
            "+855 12",
            "+85512345678901234567",
            "version +855.12.345.678abc",
            "",
        ] {
            assert_eq!(p.find(text.as_bytes()), None, "{text}");
        }
        assert_eq!(Phones::new(&serde_json::Value::Null).find(b"+85512345678"), None);
    }
}
