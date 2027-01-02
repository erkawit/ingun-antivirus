//! What the app knows about threats: the files that `intel/build.py` makes, and getting newer ones.
//!
//! A first set is part of the program, so it protects before it was ever online. Newer sets go to the
//! folder `defs`, where IngUn Browser reads the list of dangerous sites too. They only count with the project's
//! signature (`signed.rs`), and never go back to older ones.

use crate::{
    fetch, files, lookalike,
    phones::Phones,
    rules::Rules,
    settings::Settings,
    signed::{self, By},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
};

macro_rules! packed {
    ($($name:literal),*) => { &[$(($name, include_bytes!(concat!(env!("OUT_DIR"), "/", $name)))),*] };
}
const PACKED: &[(&str, &[u8])] = packed!["malware.bin", "sites.bin", "catalog.json", "holes.json", "news.json", "definitions.json"];
const LIST: &str = "definitions.json";
const SIGNED: &str = "definitions.signed";
const WEB: &str = "web.json";
/// Definitions from later than this are a mistake or a trick: nothing could ever replace them.
const AHEAD: u64 = 2 * 24 * 3600;
/// The layout of the files that this program can read.
const FORMAT: u32 = 1;
const LARGEST: u64 = 64 << 20;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    pub name: String,
    pub size: u64,
    pub sha256: String,
}

/// The list of the files that belong together.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct About {
    pub format: u32,
    pub time: u64,
    pub version: String,
    pub counts: HashMap<String, u64>,
    pub files: Vec<Entry>,
}

pub fn folder() -> PathBuf {
    files::home().join("defs")
}

fn packed(name: &str) -> &'static [u8] {
    PACKED.iter().find(|(n, _)| *n == name).map_or(&[], |(_, data)| data)
}

pub fn about() -> About {
    fs::read(folder().join(LIST)).ok().and_then(|text| serde_json::from_slice(&text).ok()).unwrap_or_default()
}

/// One of the files, from the folder or else from the program.
pub fn read(name: &str) -> Vec<u8> {
    fs::read(folder().join(name)).unwrap_or_else(|_| packed(name).to_vec())
}

/// The rules for sites that pretend to be others, with how strict the user wants them.
fn web() -> Value {
    let part = |catalog: &[u8]| serde_json::from_slice::<Value>(catalog).ok().map(|mut c| c["web"].take()).filter(Value::is_object);
    // Definitions from before there were such rules have none.
    let mut rules = part(&read("catalog.json")).or_else(|| part(packed("catalog.json"))).unwrap_or_else(|| json!({}));
    rules["strict"] = Settings::load().strict.into();
    rules
}

/// Whether a site pretends to be another: whose name it uses, and the real address.
pub fn imitates(host: &str) -> Option<(String, String)> {
    let rules: lookalike::Rules = serde_json::from_value(web()).ok()?;
    match rules.name(host)? {
        lookalike::Reason::Fake(name, real) => Some((name, real)),
        _ => None,
    }
}

/// Leaves the rules where IngUn Browser reads them.
pub fn share() {
    let rules = web();
    if files::load::<Value>(WEB) != rules {
        files::save(WEB, &rules);
    }
}

/// Puts the files of the program in the folder, unless newer ones are there already.
pub fn unpack() -> io::Result<()> {
    let done = unpack_files();
    share();
    done
}

fn unpack_files() -> io::Result<()> {
    let mine: About = serde_json::from_slice(packed(LIST)).unwrap_or_default();
    let there = about();
    let whole = there.format == FORMAT && there.files.iter().all(|f| folder().join(&f.name).metadata().is_ok_and(|m| m.len() == f.size));
    if whole && there.time >= mine.time {
        return Ok(());
    }
    fs::create_dir_all(folder())?;
    // The list is the last one, so it never speaks of files that are not there yet.
    for (name, data) in PACKED {
        files::write(&folder().join(name), data)?;
    }
    Ok(())
}

fn hash(data: &[u8]) -> String {
    files::hex(&Sha256::digest(data))
}

/// Fetches what changed since the last time. Blocks. Says whether anything was new.
pub fn update() -> io::Result<bool> {
    let Some(base) = fetch::base("definitions") else { return Err(io::Error::other("no place to ask")) };
    let work = files::home().join("defs.new");
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work)?;
    let done = update_from(&base, &work);
    let _ = fs::remove_dir_all(&work);
    done
}

fn update_from(base: &str, work: &Path) -> io::Result<bool> {
    let whole = fetch::small(&format!("{base}/{SIGNED}"), &work.join(SIGNED), 1 << 20)?;
    let text = signed::open(&whole, By::Definitions)?;
    let new: About = serde_json::from_slice(text)?;
    let old = about();
    if new.format != FORMAT {
        return Err(io::Error::other("made for another version of the app"));
    }
    if new.time <= old.time {
        return Ok(false);
    }
    if new.time > files::now() + AHEAD {
        return Err(io::Error::other("the definitions are from the future"));
    }
    let mut changed = Vec::new();
    for file in &new.files {
        if !PACKED.iter().any(|(name, _)| *name == file.name && *name != LIST) || file.size > LARGEST {
            return Err(io::Error::other("the list names a file that is not known"));
        }
        if old.files.iter().any(|f| f.sha256 == file.sha256 && f.name == file.name) && folder().join(&file.name).is_file() {
            continue;
        }
        let data = fetch::small(&format!("{base}/{}", file.name), &work.join(&file.name), file.size)?;
        if data.len() as u64 != file.size || hash(&data) != file.sha256 {
            return Err(io::Error::other(format!("{} is not the one in the list", file.name)));
        }
        if file.name == "malware.bin" && Known::new(data).is_none() {
            return Err(io::Error::other("malware.bin cannot be read"));
        }
        changed.push(&file.name);
    }
    fs::create_dir_all(folder())?;
    for name in changed {
        fs::rename(work.join(name), folder().join(name))?;
    }
    // With its signature too, for the helper, which trusts no file of the user.
    files::write(&folder().join(SIGNED), &whole)?;
    files::write(&folder().join(LIST), text)?;
    share();
    Ok(true)
}

/// How bad a file is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Not certain. The user decides.
    Suspicious,
    Threat,
}

struct Table {
    start: usize,
    count: usize,
    width: usize,
}

/// The hashes of malicious files. Sorted, so a search looks at about 18 of them.
pub struct Known {
    data: Vec<u8>,
    tables: Vec<([u8; 4], Table)>,
    names: Vec<(Level, String)>,
}

impl Known {
    pub fn new(data: Vec<u8>) -> Option<Self> {
        let number = |at: usize, size: usize| data.get(at..at + size).map(|b| b.iter().fold(0_usize, |n, b| n << 8 | usize::from(*b)));
        if data.get(..4)? != b"IGAV" || number(4, 2)? != FORMAT as usize {
            return None;
        }
        let mut tables = Vec::new();
        for i in 0..number(6, 2)? {
            let at = 8 + i * 16;
            let tag: [u8; 4] = data.get(at..at + 4)?.try_into().ok()?;
            let table = Table { start: number(at + 4, 4)?, count: number(at + 8, 4)?, width: number(at + 12, 4)? };
            // A mark of 8 bytes and the number of the name. Names are plain text.
            if if &tag == b"NAME" { table.width != 1 } else { table.width < 10 } {
                return None;
            }
            data.get(table.start..table.start.checked_add(table.count.checked_mul(table.width)?)?)?;
            tables.push((tag, table));
        }
        let (_, list) = tables.iter().find(|(tag, _)| tag == b"NAME")?;
        let names = std::str::from_utf8(&data[list.start..list.start + list.count]).ok()?;
        let names = names
            .lines()
            .map(|line| {
                let (level, name) = line.split_once('/').unwrap_or(("malware", line));
                match level {
                    // Only one source names it, and that has been wrong before.
                    "unsure" => (Level::Suspicious, format!("Unconfirmed.{name}")),
                    "driver" => (Level::Suspicious, format!("Driver.{name}")),
                    "spyware" => (Level::Threat, format!("Spyware.{name}")),
                    "test" => (Level::Threat, name.to_owned()),
                    _ => (Level::Threat, format!("Malware.{name}")),
                }
            })
            .collect();
        Some(Self { data, tables, names })
    }

    pub fn find(&self, tag: &[u8; 4], hash: &[u8]) -> Option<&(Level, String)> {
        let (_, table) = self.tables.iter().find(|(t, _)| t == tag)?;
        let mark = hash.get(..8)?;
        let row = |i: usize| &self.data[table.start + i * table.width..][..table.width];
        let (mut low, mut high) = (0, table.count);
        while low < high {
            let middle = (low + high) / 2;
            match row(middle)[..8].cmp(mark) {
                std::cmp::Ordering::Less => low = middle + 1,
                std::cmp::Ordering::Greater => high = middle,
                std::cmp::Ordering::Equal => return self.names.get(usize::from(u16::from_be_bytes([row(middle)[8], row(middle)[9]]))),
            }
        }
        None
    }
}

/// Hashes and rules together: all that a scan needs.
pub struct Knowledge {
    pub known: Known,
    pub rules: Rules,
    /// Phone numbers of scam gangs, shared with IngUn Call.
    pub phones: Phones,
}

impl Knowledge {
    pub fn load() -> Self {
        Self::from(read("malware.bin"), &read("catalog.json"))
    }

    /// Only with files that have the project's signature, or else those of the program. `read` gives a file and at most
    /// so many bytes of it.
    pub fn signed(read: &dyn Fn(&str, u64) -> Option<Vec<u8>>) -> Self {
        let files = || {
            let text = read(SIGNED, 1 << 20)?;
            let list: About = serde_json::from_slice(signed::open(&text, By::Definitions).ok()?).ok()?;
            let mine: About = serde_json::from_slice(packed(LIST)).unwrap_or_default();
            if list.format != FORMAT || list.time < mine.time {
                return None;
            }
            let file = |name: &str| {
                let entry = list.files.iter().find(|f| f.name == name && f.size <= LARGEST)?;
                read(name, entry.size).filter(|data| hash(data) == entry.sha256)
            };
            Some((file("malware.bin")?, file("catalog.json")?))
        };
        let (known, catalog) = files().unwrap_or_default();
        Self::from(known, &catalog)
    }

    fn from(known: Vec<u8>, catalog: &[u8]) -> Self {
        let known = Known::new(known).or_else(|| Known::new(packed("malware.bin").to_vec()));
        let given = serde_json::from_slice::<Value>(catalog).unwrap_or_default();
        let mut rules = given["rules"].as_str().and_then(Rules::new);
        let mut phones = given["phones"].is_object().then(|| Phones::new(&given["phones"]));
        // Definitions that cannot be read, or from before there were phone rules, leave it to those of the program.
        if rules.is_none() || phones.is_none() {
            let mine = serde_json::from_slice::<Value>(packed("catalog.json")).unwrap_or_default();
            rules = rules.or_else(|| mine["rules"].as_str().and_then(Rules::new));
            phones = phones.or_else(|| Some(Phones::new(&mine["phones"])));
        }
        Self { known: known.expect("the program carries a list"), rules: rules.expect("the program carries rules"), phones: phones.unwrap_or_default() }
    }
}

/// Whether a site is on the list of dangerous ones, or belongs to one that is.
pub fn is_bad_site(host: &str) -> bool {
    let list = read("sites.bin");
    let (marks, _) = list.as_chunks::<5>();
    let mut rest = host.trim_end_matches('.').to_ascii_lowercase();
    while let Some((_, parent)) = rest.split_once('.') {
        let hash = rest.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
        if marks.binary_search_by(|m| m[..].cmp(&hash.to_be_bytes()[..5])).is_ok() {
            return true;
        }
        rest = parent.to_owned();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_carries_working_definitions() {
        let known = Known::new(packed("malware.bin").to_vec()).unwrap();
        let eicar = "275a021bbfb6489e54d471899f7db9d1663fc695ec2fe2a2c4538aabf651fd0f";
        let bytes: Vec<u8> = (0..8).map(|i| u8::from_str_radix(&eicar[i * 2..i * 2 + 2], 16).unwrap()).collect();
        assert_eq!(known.find(b"S256", &bytes), Some(&(Level::Threat, "EICAR-Test-File".into())));
        assert_eq!(known.find(b"S256", &Sha256::digest(b"harmless")), None);
        for (tag, table) in known.tables.iter().filter(|(t, _)| t != b"NAME") {
            let rows: Vec<_> = known.data[table.start..table.start + table.count * table.width].chunks(table.width).map(|r| &r[..8]).collect();
            assert!(rows.is_sorted_by(|a, b| a < b), "{tag:?}");
        }
        // What only one source names is apart, and never counts as certain.
        assert!(known.tables.iter().any(|(tag, table)| tag == b"U256" && table.count > 10_000));
        assert!(known.names.iter().any(|(level, name)| *level == Level::Suspicious && name == "Unconfirmed.Known"));
        assert!(known.names.iter().all(|(level, name)| *level == Level::Suspicious || !name.starts_with("Unconfirmed.")));
        let elevate = [0x9b, 0x1f, 0xbf, 0x0c, 0x11, 0xc5, 0x20, 0xae];
        assert!(known.find(b"S256", &elevate).is_none() && known.find(b"U256", &elevate).is_none(), "a part of every app made with electron-builder");
    }

    #[test]
    fn broken_files_are_refused() {
        let good = packed("malware.bin");
        assert!(Known::new(Vec::new()).is_none() && Known::new(good[..20].to_vec()).is_none() && Known::new(good[..good.len() - 1].to_vec()).is_none());
        let mut other = good.to_vec();
        other[5] = 9;
        assert!(Known::new(other).is_none());
        // Rows that are too short to hold a mark.
        for width in [0, 1, 9] {
            let mut other = good.to_vec();
            other[20..24].copy_from_slice(&u32::to_be_bytes(width));
            assert!(Known::new(other).is_none(), "{width}");
        }
    }

    #[test]
    fn sites() {
        assert!(is_bad_site("threat.ingun.example") && is_bad_site("www.Threat.ingun.example."));
        assert_eq!(imitates("kasikornbank-login.com").unwrap().1, "kasikornbank.com");
        for fine in ["ingun.example", "notthreat.ingun.example", "www.google.com", "github.com", "www.kasikornbank.com", "localhost"] {
            assert!(!is_bad_site(fine), "{fine}");
            assert_eq!(imitates(fine), None);
        }
    }
}
