//! Knows the files that belong to the system, so that a mistake in the definitions cannot take them away.
//!
//! Lists of malicious files hold mistakes. So the app asks the system about each file that it is about to report:
//! Windows and macOS sign their files, and the packages of Linux say what is in them. This is only done for the few
//! files that were found, so it costs a scan nothing.

use crate::helper;
use std::path::Path;

/// Who vouches for the contents of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Maker {
    /// The maker of the system, for exactly these contents.
    System,
    /// Somebody else whose signature the system accepts.
    Other,
    Nobody,
}

/// Whether the app must leave a file alone. `certain` says that its hash is known as malicious.
pub fn is_kept(path: &Path, certain: bool) -> bool {
    // The helper needs the real place, and a link into the system is no way around this.
    let real = path.canonicalize();
    let path = real.as_deref().unwrap_or(path);
    helper::is_of_system(path) && (!certain || system::is_guarded(path)) || system::maker(path) == Maker::System
}

pub fn maker(path: &Path) -> Maker {
    system::maker(path)
}

/// Whether the installer of the system or a package brought it, whatever is in it now.
pub fn is_guarded(path: &Path) -> bool {
    system::is_guarded(path)
}

#[cfg(windows)]
mod system {
    use super::Maker;
    use std::{fs::File, os::windows::io::AsRawHandle, path::Path};
    use windows::{
        Win32::{
            Foundation::{ERROR_SUCCESS, HANDLE, HLOCAL, HWND, LocalFree},
            Security::{
                Authorization::{ConvertSidToStringSidW, GetNamedSecurityInfoW, SE_FILE_OBJECT},
                Cryptography::{
                    CERT_CHAIN_POLICY_MICROSOFT_ROOT, CERT_CHAIN_POLICY_PARA, CERT_CHAIN_POLICY_STATUS, CERT_NAME_SIMPLE_DISPLAY_TYPE,
                    Catalog::{
                        CATALOG_INFO, CryptCATAdminAcquireContext2, CryptCATAdminCalcHashFromFileHandle2, CryptCATAdminEnumCatalogFromHash, CryptCATAdminReleaseCatalogContext,
                        CryptCATAdminReleaseContext, CryptCATCatalogInfoFromContext,
                    },
                    CertGetNameStringW, CertVerifyCertificateChainPolicy,
                },
                OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
                WinTrust::{
                    WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_CATALOG_INFO, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_DATA_UNION_CHOICE, WINTRUST_FILE_INFO, WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_CATALOG,
                    WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE, WTHelperGetProvCertFromChain, WTHelperGetProvSignerFromChain, WTHelperProvDataFromStateData,
                    WinVerifyTrust,
                },
            },
        },
        core::{HSTRING, PCWSTR, PWSTR, w},
    };

    /// Microsoft signs drivers of others too, under another name. Those are not files of the system.
    const NAMES: [&str; 4] = ["Microsoft Windows", "Microsoft Corporation", "Microsoft Windows Publisher", ".NET"];

    pub fn maker(path: &Path) -> Maker {
        let Ok(file) = File::open(path) else { return Maker::Nobody };
        let (handle, name) = (HANDLE(file.as_raw_handle()), HSTRING::from(path.as_os_str()));
        let mut subject = WINTRUST_FILE_INFO { cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32, pcwszFilePath: PCWSTR(name.as_ptr()), hFile: handle, ..Default::default() };
        match verify(WTD_CHOICE_FILE, WINTRUST_DATA_0 { pFile: &mut subject }) {
            // Most files of Windows have no signature inside. It is in a catalog.
            Maker::Nobody => by_catalog(handle, &name),
            maker => maker,
        }
    }

    fn by_catalog(file: HANDLE, name: &HSTRING) -> Maker {
        let mut best = Maker::Nobody;
        // Older catalogs only have SHA-1.
        for algorithm in [w!("SHA256"), w!("SHA1")] {
            let mut admin = 0;
            if unsafe { CryptCATAdminAcquireContext2(&mut admin, None, algorithm, None, None) }.is_err() {
                continue;
            }
            let mut hash = [0_u8; 64];
            let mut size = hash.len() as u32;
            if unsafe { CryptCATAdminCalcHashFromFileHandle2(admin, file, &mut size, Some(hash.as_mut_ptr()), None) }.is_ok() {
                let hash = &mut hash[..size as usize];
                let tag = HSTRING::from(hash.iter().map(|b| format!("{b:02X}")).collect::<String>());
                let mut catalog = 0;
                loop {
                    let mut before = catalog;
                    // This also lets go of the one before.
                    catalog = unsafe { CryptCATAdminEnumCatalogFromHash(admin, hash, None, Some(&mut before)) };
                    if catalog == 0 {
                        break;
                    }
                    let mut about = CATALOG_INFO { cbStruct: size_of::<CATALOG_INFO>() as u32, ..Default::default() };
                    if unsafe { CryptCATCatalogInfoFromContext(catalog, &mut about, 0) }.is_ok() {
                        let mut subject = WINTRUST_CATALOG_INFO {
                            cbStruct: size_of::<WINTRUST_CATALOG_INFO>() as u32,
                            pcwszCatalogFilePath: PCWSTR(about.wszCatalogFile.as_ptr()),
                            pcwszMemberTag: PCWSTR(tag.as_ptr()),
                            pcwszMemberFilePath: PCWSTR(name.as_ptr()),
                            hMemberFile: file,
                            pbCalculatedFileHash: hash.as_mut_ptr(),
                            cbCalculatedFileHash: hash.len() as u32,
                            hCatAdmin: admin,
                            ..Default::default()
                        };
                        let maker = verify(WTD_CHOICE_CATALOG, WINTRUST_DATA_0 { pCatalog: &mut subject });
                        if maker != Maker::Nobody {
                            best = maker;
                        }
                    }
                    if best == Maker::System {
                        let _ = unsafe { CryptCATAdminReleaseCatalogContext(admin, catalog, 0) };
                        break;
                    }
                }
            }
            let _ = unsafe { CryptCATAdminReleaseContext(admin, 0) };
            if best == Maker::System {
                break;
            }
        }
        best
    }

    /// Lets Windows check the signature, without a window and without the internet.
    fn verify(choice: WINTRUST_DATA_UNION_CHOICE, subject: WINTRUST_DATA_0) -> Maker {
        let mut data = WINTRUST_DATA {
            cbStruct: size_of::<WINTRUST_DATA>() as u32,
            dwUIChoice: WTD_UI_NONE,
            fdwRevocationChecks: WTD_REVOKE_NONE,
            dwUnionChoice: choice,
            Anonymous: subject,
            dwStateAction: WTD_STATEACTION_VERIFY,
            dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
            ..Default::default()
        };
        let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        let none = HWND(-1_isize as *mut _);
        let fine = unsafe { WinVerifyTrust(none, &mut action, (&raw mut data).cast()) } == 0;
        let maker = match fine {
            true if is_microsoft(data.hWVTStateData) => Maker::System,
            true => Maker::Other,
            false => Maker::Nobody,
        };
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        unsafe { WinVerifyTrust(none, &mut action, (&raw mut data).cast()) };
        maker
    }

    /// The name alone is not enough: the chain has to end at the root of Microsoft.
    fn is_microsoft(state: HANDLE) -> bool {
        unsafe {
            let provider = WTHelperProvDataFromStateData(state);
            if provider.is_null() {
                return false;
            }
            let signer = WTHelperGetProvSignerFromChain(provider, 0, false, 0);
            if signer.is_null() || (*signer).pChainContext.is_null() {
                return false;
            }
            let certificate = WTHelperGetProvCertFromChain(signer, 0);
            if certificate.is_null() || (*certificate).pCert.is_null() {
                return false;
            }
            let mut name = [0_u16; 256];
            let length = CertGetNameStringW((*certificate).pCert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, None, Some(&mut name)) as usize;
            let name = String::from_utf16_lossy(&name[..length.saturating_sub(1)]);
            let policy = CERT_CHAIN_POLICY_PARA { cbSize: size_of::<CERT_CHAIN_POLICY_PARA>() as u32, ..Default::default() };
            let mut status = CERT_CHAIN_POLICY_STATUS { cbSize: size_of::<CERT_CHAIN_POLICY_STATUS>() as u32, ..Default::default() };
            let checked = CertVerifyCertificateChainPolicy(CERT_CHAIN_POLICY_MICROSOFT_ROOT, (*signer).pChainContext, &policy, &mut status).as_bool();
            NAMES.contains(&name.as_str()) && checked && status.dwError == 0
        }
    }

    /// Files that Windows put there belong to the account of its installer. Not even an administrator may change them.
    pub fn is_guarded(path: &Path) -> bool {
        const INSTALLER: &str = "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464";
        let name = HSTRING::from(path.as_os_str());
        let (mut owner, mut about) = (PSID::default(), PSECURITY_DESCRIPTOR::default());
        unsafe {
            if GetNamedSecurityInfoW(&name, SE_FILE_OBJECT, OWNER_SECURITY_INFORMATION, Some(&mut owner), None, None, None, &mut about) != ERROR_SUCCESS {
                // Nobody knows, so it stays.
                return true;
            }
            let mut text = PWSTR::null();
            let is_installer = ConvertSidToStringSidW(owner, &mut text).is_ok() && text.to_string().is_ok_and(|t| t == INSTALLER);
            if !text.is_null() {
                LocalFree(Some(HLOCAL(text.as_ptr().cast())));
            }
            LocalFree(Some(HLOCAL(about.0)));
            is_installer
        }
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::Maker;
    use std::{
        path::Path,
        process::{Command, Stdio},
    };

    pub fn maker(path: &Path) -> Maker {
        let fits = |rule: &str| {
            let mut check = Command::new("/usr/bin/codesign");
            check.args(["--verify", "--strict", &format!("-R={rule}")]).arg(path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            check.status().is_ok_and(|s| s.success())
        };
        match () {
            () if fits("anchor apple") => Maker::System,
            () if fits("anchor apple generic") => Maker::Other,
            () => Maker::Nobody,
        }
    }

    /// The system itself lies on a part of the disk that nobody can write to.
    pub fn is_guarded(path: &Path) -> bool {
        ["/System", "/usr", "/bin", "/sbin"].iter().any(|f| path.starts_with(f))
    }
}

#[cfg(target_os = "linux")]
mod system {
    use super::Maker;
    use crate::{files, helper};
    use md5::Digest;
    use std::{path::Path, process::Command};

    /// Asks a program of the system. Its place is fixed, because the helper runs as the administrator.
    fn ask(program: &str, arguments: &[&str]) -> Option<String> {
        let out = Command::new(program).args(arguments).env("LC_ALL", "C").output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// Compares a file with what its package says about it.
    pub fn maker(path: &Path) -> Maker {
        let Some(name) = path.to_str().filter(|_| helper::is_of_system(path)) else { return Maker::Nobody };
        if by_dpkg(path, name) || by_rpm(path, name) { Maker::System } else { Maker::Nobody }
    }

    fn by_dpkg(path: &Path, name: &str) -> bool {
        // Packages may still name /bin, which is a link to /usr/bin now.
        let names = [name, name.strip_prefix("/usr").unwrap_or(name)];
        names.iter().any(|name| {
            // Such as "libc6:amd64: /usr/lib/x86_64-linux-gnu/libc.so.6".
            let Some(answer) = ask("/usr/bin/dpkg-query", &["--search", "--", name]) else { return false };
            let line = answer.lines().find_map(|l| l.strip_suffix(name)?.strip_suffix(": "));
            let Some(sums) = line.and_then(|package| ask("/usr/bin/dpkg-query", &["--control-show", package, "md5sums"])) else { return false };
            let Ok(data) = std::fs::read(path) else { return false };
            let line = format!("{}  {}", files::hex(&md5::Md5::digest(data)), name.trim_start_matches('/'));
            sums.lines().any(|l| l == line)
        })
    }

    fn by_rpm(path: &Path, name: &str) -> bool {
        let Some(answer) = ask("/usr/bin/rpm", &["--query", "--queryformat", "[%{FILEDIGESTS} %{FILENAMES}\n]", "--file", name]) else { return false };
        let Ok(sum) = files::sha256(path) else { return false };
        answer.lines().any(|l| l == format!("{sum} {name}"))
    }

    /// Only the administrator writes there, and removing the package is the way to be rid of it.
    pub fn is_guarded(path: &Path) -> bool {
        path.to_str().is_some_and(|name| ask("/usr/bin/dpkg-query", &["--search", "--", name]).is_some() || ask("/usr/bin/rpm", &["--query", "--file", name]).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Files that every computer of the kind has.
    fn of_the_system() -> Vec<PathBuf> {
        if cfg!(windows) {
            // The first has its signature in a catalog, the second has it inside.
            return [r"C:\Windows\System32\version.dll", r"C:\Windows\explorer.exe", r"C:\Windows\System32\mstsc.exe", r"C:\Windows\System32\rundll32.exe"].iter().map(PathBuf::from).filter(|p| p.exists()).collect();
        }
        if cfg!(target_os = "macos") { vec!["/bin/ls".into(), "/usr/bin/curl".into()] } else { vec!["/usr/bin/env".into(), "/bin/cat".into()] }
    }

    #[test]
    fn files_of_the_system_are_known_and_kept() {
        let files = of_the_system();
        assert!(files.len() > 1);
        for path in files {
            assert_eq!(maker(&path.canonicalize().unwrap()), Maker::System, "{}", path.display());
            assert!(is_kept(&path, true) && is_kept(&path, false), "{}", path.display());
        }
    }

    #[test]
    fn a_changed_copy_is_nobodys() {
        let path = std::env::temp_dir().join(format!("ingun-trust-{}.exe", std::process::id()));
        let mut data = std::fs::read(&of_the_system()[0]).unwrap();
        let middle = data.len() / 2;
        data[middle] ^= 0xff;
        std::fs::write(&path, data).unwrap();
        let (maker, kept) = (maker(&path), is_kept(&path, false));
        std::fs::remove_file(&path).unwrap();
        assert_eq!((maker, kept), (Maker::Nobody, false));
    }

    #[test]
    fn this_program_is_nobodys() {
        let own = std::env::current_exe().unwrap();
        assert!(maker(&own) != Maker::System && !is_kept(&own, false));
    }
}
