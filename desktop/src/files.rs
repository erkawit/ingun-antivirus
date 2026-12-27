//! Where the app keeps its things, and safe ways to write them.

use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};

/// The folder of the app. IngUn Browser looks for it under the same name.
pub fn home() -> PathBuf {
    static HOME: OnceLock<PathBuf> = OnceLock::new();
    HOME.get_or_init(|| {
        let own = cfg!(feature = "testing").then(|| std::env::var_os("INGUN_HOME")).flatten();
        own.map_or_else(|| dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("IngUn Antivirus"), PathBuf::from)
    })
    .clone()
}

/// The folders of the user. Tests bring their own.
pub fn user() -> PathBuf {
    let own = cfg!(feature = "testing").then(|| std::env::var_os("INGUN_USER")).flatten();
    own.map(PathBuf::from).or_else(dirs::home_dir).unwrap_or_default()
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn sha256(path: &Path) -> io::Result<String> {
    let (mut hash, mut file, mut block) = (Sha256::new(), fs::File::open(path)?, vec![0; 128 << 10]);
    loop {
        match file.read(&mut block)? {
            0 => break,
            read => hash.update(&block[..read]),
        }
    }
    Ok(hex(&hash.finalize()))
}

/// Replaces a file in one step, so that others never see half of it.
pub fn write(path: &Path, data: &[u8]) -> io::Result<()> {
    let part = path.with_extension(format!("{}.part", std::process::id()));
    fs::write(&part, data)?;
    fs::rename(&part, path).inspect_err(|_| drop(fs::remove_file(&part)))
}

pub fn load<T: DeserializeOwned + Default>(name: &str) -> T {
    fs::read(home().join(name)).ok().and_then(|text| serde_json::from_slice(&text).ok()).unwrap_or_default()
}

pub fn save<T: Serialize>(name: &str, value: &T) {
    let done = fs::create_dir_all(home()).and_then(|()| write(&home().join(name), &serde_json::to_vec(value)?));
    if let Err(e) = done {
        eprintln!("could not save {name}: {e}");
    }
}

/// Holds a lock for as long as the process runs. Nothing when another process has it.
pub fn lock(name: &str) -> Option<fs::File> {
    fs::create_dir_all(home()).ok()?;
    // Windows does not lock a file that is open for appending only.
    let file = fs::File::options().read(true).write(true).create(true).truncate(false).open(home().join(name)).ok()?;
    file.try_lock().ok().map(|()| file)
}

/// Waits until nobody else changes a list, and keeps others waiting. The guard and the window share these files.
/// Never two of the same name in one thread.
pub fn turn(name: &str) -> Option<fs::File> {
    fs::create_dir_all(home()).ok()?;
    let file = fs::File::options().read(true).write(true).create(true).truncate(false).open(home().join(format!("{name}.lock"))).ok()?;
    file.lock().ok().map(|()| file)
}

pub fn is_locked(name: &str) -> bool {
    lock(name).is_none()
}
