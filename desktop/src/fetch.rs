//! Transfers with the curl of the system, so that they cost no memory while none is under way.

use crate::platform;
use std::{
    fs, io,
    path::Path,
    process::{Command, Stdio},
};

pub const PAGE: &str = "https://github.com/erkawit/ingun-antivirus/releases";

/// Where the files of a release are. Tests bring their own place.
pub fn base(tag: &str) -> Option<String> {
    let place = if cfg!(feature = "testing") { std::env::var("INGUN_UPDATES").ok()? } else { PAGE.into() };
    Some(if tag == "latest" { format!("{place}/latest/download") } else { format!("{place}/download/{tag}") })
}

pub fn curl(url: &str, to: &Path, most: u64) -> Command {
    let mut command = Command::new(platform::curl());
    // -q comes first and keeps a configuration file of the user out of this.
    command.args(["-q", "--fail", "--silent", "--location", "--max-redirs", "5", "--connect-timeout", "20", "--speed-limit", "500", "--speed-time", "60"]);
    if !cfg!(feature = "testing") {
        command.args(["--proto", "=https", "--proto-redir", "=https", "--tlsv1.2"]);
    }
    command.args(["--user-agent", "IngUn-Antivirus", "--max-filesize", &most.to_string(), "--output"]).arg(to).arg(url);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    platform::quietly(&mut command);
    command
}

/// Fetches a file that fits in memory. Blocks.
pub fn small(url: &str, to: &Path, most: u64) -> io::Result<Vec<u8>> {
    let ended = curl(url, to, most).status()?;
    if !ended.success() {
        return Err(io::Error::other(format!("curl ended with {ended} for {url}")));
    }
    if to.metadata()?.len() > most {
        return Err(io::Error::other(format!("{url} is too large")));
    }
    fs::read(to)
}
