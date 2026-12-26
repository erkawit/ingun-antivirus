//! Holes in the system and its programs that attackers are known to use, and protection that is turned off.

use crate::{defs, files, platform::{self, Program}};
use regex_lite::RegexBuilder;
use serde_json::{Value, json};

pub const FILE: &str = "health.json";

fn numbers(version: &str) -> Vec<u64> {
    version.split(|c: char| !c.is_ascii_digit() && c != '.').find(|p| !p.is_empty()).unwrap_or_default().split('.').filter_map(|p| p.parse().ok()).collect()
}

/// Compares versions of different lengths: 7.1 is 7.1.0.
fn compare(a: &[u64], b: &[u64]) -> std::cmp::Ordering {
    let at = |v: &[u64], i: usize| v.get(i).copied().unwrap_or(0);
    (0..a.len().max(b.len())).map(|i| at(a, i).cmp(&at(b, i))).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
}

fn matches(pattern: &Value, text: &str) -> bool {
    pattern.as_str().and_then(|p| RegexBuilder::new(p).case_insensitive(true).build().ok()).is_some_and(|r| r.is_match(text))
}

/// The holes of the catalog that a version has, newest first, and the first version without them.
fn holes_in<'a>(holes: &'a Value, version: &[u64]) -> (Vec<&'a str>, String) {
    let mut found = Vec::new();
    let mut fixed = String::new();
    for hole in holes.as_array().into_iter().flatten() {
        let (Some(cve), Some(start), Some(end)) = (hole[0].as_str(), hole[1].as_str(), hole[2].as_str()) else { continue };
        let order = compare(version, &numbers(end));
        if compare(version, &numbers(start)).is_ge() && (order.is_lt() || order.is_eq() && hole[3] == json!(1)) {
            found.push(cve);
            if fixed.is_empty() {
                fixed = end.into();
            }
        }
    }
    (found, fixed)
}

fn describe(cves: &[&str], titles: &Value) -> Value {
    cves.iter().map(|c| json!({"cve": c, "title": titles[*c]})).collect()
}

fn programs(catalog: &Value, installed: &[Program]) -> Vec<Value> {
    let key = if cfg!(target_os = "macos") { "macos" } else { "windows" };
    let mut out = Vec::new();
    for known in catalog["programs"].as_array().into_iter().flatten() {
        let is_it = |p: &&Program| if key == "macos" { known[key].as_str() == Some(&p.id) } else { matches(&known[key], &p.id) && !matches(&known["without"], &p.id) };
        for program in installed.iter().filter(is_it) {
            let version = numbers(&program.version);
            if version.is_empty() {
                continue;
            }
            let (holes, fixed) = holes_in(&known["holes"], &version);
            out.push(json!({"id": known["id"], "name": known["name"], "version": program.version, "fixed": fixed, "holes": describe(&holes, &catalog["titles"]), "url": known["url"]}));
        }
    }
    out.sort_by_key(|p| (p["holes"].as_array().is_none_or(Vec::is_empty), p["name"].to_string()));
    out.dedup();
    out
}

fn check(id: &str, good: Option<bool>, bad: &str, fix: &str) -> Value {
    json!({"id": id, "state": match good { Some(true) => "ok", Some(false) => bad, None => "unknown" }, "fix": fix})
}

/// Looks at everything and keeps the result for the window. Blocks for a moment.
pub fn look() -> Value {
    let catalog: Value = serde_json::from_slice(&defs::read("catalog.json")).unwrap_or_default();
    let (name, version, holes, supported) = system::about(&catalog);
    let holes: Vec<&str> = holes.iter().map(String::as_str).collect();
    // For Linux there is no list of what each distribution has closed.
    let patched = (!cfg!(target_os = "linux")).then_some(holes.is_empty());
    let mut checks = vec![check("system", patched, "bad", system::UPDATES), check("support", supported, "bad", system::UPDATES)];
    checks.extend(system::checks());
    let report = json!({
        "time": files::now(),
        "system": {"name": name, "version": version, "holes": describe(&holes, &catalog["titles"])},
        "checks": checks,
        "programs": programs(&catalog, &platform::programs()),
    });
    files::save(FILE, &report);
    report
}

/// Holes that can be closed now, to tell the user about once.
pub fn urgent(report: &Value) -> Vec<String> {
    let bad = |p: &&Value| p["holes"].as_array().is_some_and(|h| !h.is_empty());
    report["programs"].as_array().into_iter().flatten().filter(bad).filter_map(|p| Some(format!("{} {}", p["name"].as_str()?, p["fixed"].as_str()?))).collect()
}

/// The entries `[cve, version]` whose version is newer than the one here.
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn newer(list: &Value, here: &[u64]) -> Vec<String> {
    let text = |v: &Value| v.as_u64().map_or_else(|| v.as_str().unwrap_or_default().to_owned(), |n| n.to_string());
    list.as_array().into_iter().flatten().filter(|h| compare(here, &numbers(&text(&h[1]))).is_lt()).filter_map(|h| h[0].as_str().map(str::to_owned)).collect()
}

/// Days since 1970 as a date, after Howard Hinnant's `civil_from_days`.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn date(seconds: u64) -> String {
    let z = seconds / 86400 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{month:02}-{:02}", yoe + era * 400 + u64::from(month <= 2), doy - (153 * mp + 2) / 5 + 1)
}

#[cfg(windows)]
mod system {
    use super::*;
    use winreg::{RegKey, enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY}};

    pub const UPDATES: &str = "ms-settings:windowsupdate";

    fn key(path: &str) -> Option<RegKey> {
        RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(path, KEY_READ | KEY_WOW64_64KEY).ok()
    }

    fn number(path: &str, name: &str) -> Option<u32> {
        key(path)?.get_value(name).ok()
    }

    pub fn about(catalog: &Value) -> (String, String, Vec<String>, Option<bool>) {
        let Some(key) = key(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion") else { return ("Windows".into(), String::new(), Vec::new(), None) };
        let text = |name: &str| key.get_value::<String, _>(name).unwrap_or_default();
        let (build, revision) = (text("CurrentBuild"), key.get_value::<u32, _>("UBR").unwrap_or(0));
        let is_server = text("InstallationType").starts_with("Server");
        let (edition, number) = (text("EditionID"), build.parse::<u32>().unwrap_or(0));
        // Windows 11 still calls itself 10 there.
        let name = if number >= 22000 && !is_server { text("ProductName").replace("Windows 10", "Windows 11") } else { text("ProductName") };
        let holes = newer(&catalog[if is_server { "server" } else { "windows" }][&build], &[u64::from(revision)]);
        let long = edition.contains("Enterprise") || edition.contains("Education");
        // Long-term versions have dates of their own that are not in the list.
        let known = !is_server && !edition.ends_with('S') && !edition.contains("IoT");
        let end = catalog["ends"][&build][usize::from(long)].as_str().map(|end| date(files::now()).as_str() <= end);
        (name, format!("{} ({build}.{revision})", text("DisplayVersion")), holes, if known { end.or_else(|| (number > 0 && number < 19045).then_some(false)) } else { None })
    }

    pub fn checks() -> Vec<Value> {
        let firewall = r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy";
        let on = ["StandardProfile", "PublicProfile"].iter().map(|p| number(&format!(r"{firewall}\{p}"), "EnableFirewall"));
        let on: Option<Vec<u32>> = on.collect();
        let screen = key(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer").map(|k| k.get_value::<String, _>("SmartScreenEnabled").map_or(true, |v| v != "Off"));
        let smb = number(r"SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters", "SMB1") == Some(1) || number(r"SYSTEM\CurrentControlSet\Services\mrxsmb10", "Start").is_some_and(|s| s != 4);
        vec![
            check("firewall", on.map(|all| all.iter().all(|v| *v == 1)), "bad", "windowsdefender://network"),
            check("defender", Some(number(r"SOFTWARE\Microsoft\Windows Defender\Real-Time Protection", "DisableRealtimeMonitoring") != Some(1)), "warn", "windowsdefender://threatsettings"),
            check("smartscreen", screen, "bad", "windowsdefender://appbrowser"),
            check("uac", number(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System", "EnableLUA").map(|v| v == 1), "bad", ""),
            check("smb1", Some(!smb), "bad", ""),
            check("remote", number(r"SYSTEM\CurrentControlSet\Control\Terminal Server", "fDenyTSConnections").map(|v| v == 1), "warn", "ms-settings:remotedesktop"),
            check("drivers", Some(number(r"SYSTEM\CurrentControlSet\Control\CI\Config", "VulnerableDriverBlocklistEnable") != Some(0)), "warn", "windowsdefender://coreisolation"),
        ]
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::*;
    use platform::output;

    pub const UPDATES: &str = "x-apple.systempreferences:com.apple.Software-Update-Settings.extension";
    const PRIVACY: &str = "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension";

    pub fn about(catalog: &Value) -> (String, String, Vec<String>, Option<bool>) {
        let version = output("/usr/bin/sw_vers", &["-productVersion"]).trim().to_owned();
        let here = numbers(&version);
        let major = here.first().copied().unwrap_or(0);
        let holes = newer(&catalog["macos"][major.to_string()], &here);
        // Apple says no dates, but it keeps closing holes in three major versions. 26 came after 15.
        let count = |v: u64| if v >= 26 { v - 10 } else { v };
        let latest = catalog["macos"].as_object().and_then(|m| m.keys().filter_map(|k| k.parse::<u64>().ok()).max());
        ("macOS".into(), version, holes, latest.filter(|_| major > 0).map(|l| count(major) + 3 > count(l)))
    }

    pub fn checks() -> Vec<Value> {
        let says = |text: String, good: &str| (!text.trim().is_empty()).then(|| text.to_lowercase().contains(good));
        vec![
            check("firewall", says(output("/usr/libexec/ApplicationFirewall/socketfilterfw", &["--getglobalstate"]), "enabled"), "warn", "x-apple.systempreferences:com.apple.Network-Settings.extension?Firewall"),
            check("gatekeeper", says(output("/usr/sbin/spctl", &["--status"]), "assessments enabled"), "bad", PRIVACY),
            check("sip", says(output("/usr/bin/csrutil", &["status"]), "enabled"), "bad", ""),
            check("disk", says(output("/usr/bin/fdesetup", &["status"]), "filevault is on"), "warn", PRIVACY),
        ]
    }
}

#[cfg(target_os = "linux")]
mod system {
    use super::*;

    use platform::output;

    pub const UPDATES: &str = "";

    fn read(path: &str) -> String {
        std::fs::read_to_string(path).unwrap_or_default().trim().to_owned()
    }

    /// The value of a line such as `NAME="Ubuntu"`.
    fn value(list: &str, key: &str) -> Option<String> {
        list.lines().find_map(|l| Some(l.trim().strip_prefix(key)?.strip_prefix('=')?.trim_matches('"').to_owned())).filter(|v| !v.is_empty())
    }

    pub fn about(_: &Value) -> (String, String, Vec<String>, Option<bool>) {
        let list = read("/etc/os-release");
        let kernel = output("/usr/bin/uname", &["-r"]);
        let version = [value(&list, "VERSION_ID"), Some(format!("(Linux {})", kernel.trim()))].into_iter().flatten().collect::<Vec<_>>().join(" ");
        // Distributions that say how long they send patches write the last day here.
        let supported = value(&list, "SUPPORT_END").map(|end| date(files::now()) <= end);
        (value(&list, "NAME").unwrap_or_else(|| "Linux".into()), version, Vec::new(), supported)
    }

    fn is_active(service: &str) -> bool {
        output("/usr/bin/systemctl", &["is-active", service]).trim() == "active"
    }

    pub fn checks() -> Vec<Value> {
        let ufw = read("/etc/ufw/ufw.conf");
        // Rules of its own can only be seen by the administrator, so without these two nothing is known.
        let firewall = if is_active("firewalld") || is_active("nftables") {
            Some(true)
        } else {
            value(&ufw, "ENABLED").map(|v| v == "yes")
        };
        let confined = read("/sys/module/apparmor/parameters/enabled") == "Y" || read("/sys/fs/selinux/enforce") == "1";
        let disks = output("/usr/bin/lsblk", &["-n", "-o", "TYPE"]);
        let remote = is_active("ssh") || is_active("sshd");
        vec![
            check("firewall", firewall, "warn", ""),
            check("confined", Some(confined), "warn", ""),
            check("ssh", Some(!remote), "warn", ""),
            check("disk", (!disks.trim().is_empty()).then(|| disks.lines().any(|l| l.trim() == "crypt")), "warn", ""),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(1_798_243_200), "2026-12-26");
        assert_eq!(date(1_709_164_800), "2024-02-29");
    }

    #[test]
    fn versions() {
        assert!(compare(&numbers("7.1"), &numbers("7.1.0")).is_eq());
        assert!(compare(&numbers("7.13.0"), &numbers("7.12")).is_gt());
        assert!(compare(&numbers("v120.0.6099.109"), &numbers("120.0.6099.110")).is_lt());
        assert_eq!(numbers("24.09 (x64)"), [24, 9]);
        assert!(numbers("beta").is_empty());
    }

    #[test]
    fn programs_with_holes() {
        let catalog = json!({
            "titles": {"CVE-1": "One", "CVE-2": "Two"},
            "programs": [
                {"id": "a", "name": "A", "windows": "^a tool", "macos": "org.a", "without": " esr", "url": "https://a.example/", "holes": [["CVE-2", "5", "6.2", 0], ["CVE-1", "0", "5.1", 1]]},
            ],
        });
        let of = |version: &str| {
            let id = if cfg!(target_os = "macos") { "org.a" } else { "A Tool 5" };
            let found = programs(&catalog, &[Program { id: id.into(), version: version.into() }]);
            (found[0]["fixed"].as_str().unwrap().to_owned(), found[0]["holes"].as_array().unwrap().len())
        };
        assert_eq!(of("4.9"), ("5.1".into(), 1));
        assert_eq!(of("5.1"), ("6.2".into(), 2), "the last version with the hole");
        assert_eq!(of("6.1.9"), ("6.2".into(), 1));
        assert_eq!(of("6.2"), (String::new(), 0));
        let other = if cfg!(target_os = "macos") { "org.b" } else { "A Tool ESR" };
        assert!(programs(&catalog, &[Program { id: other.into(), version: "1".into() }]).is_empty());
    }

    #[test]
    fn this_computer_can_be_looked_at() {
        let catalog: Value = serde_json::from_slice(&defs::read("catalog.json")).unwrap();
        let (name, version, ..) = system::about(&catalog);
        assert!(!name.is_empty() && !version.is_empty(), "{name} {version}");
        assert!(system::checks().iter().all(|c| c["id"].is_string()));
        platform::programs();
        assert!(!platform::running_programs().is_empty());
        for known in catalog["programs"].as_array().unwrap() {
            for key in ["windows", "without"] {
                assert!(known[key].is_null() || RegexBuilder::new(known[key].as_str().unwrap()).build().is_ok());
            }
        }
    }
}
