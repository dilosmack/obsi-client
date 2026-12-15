//! Built-in Roblox player bootstrapper (no dependency on Corestrap/Bloxstrap).
//!
//! Ports the NexusStrap flow to Rust: ask the Roblox CDN for the latest
//! WindowsPlayer build, download its `rbxPkgManifest.txt` (v0), download every
//! `.zip` package (trying each setup host per package, verifying the MD5
//! against the manifest), extract the packages into ObsiLite's own
//! `Versions\<clientVersionUpload>` folder, write `AppSettings.xml` last as
//! the completion marker, and prune older Obsi versions.

use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::paths;

const CLIENTSETTINGS_HOSTS: &[&str] = &[
    "https://clientsettings.roblox.com",
    "https://clientsettingscdn.roblox.com",
];

const SETUP_HOSTS: &[&str] = &[
    "https://setup.rbxcdn.com",
    "https://setup-aws.rbxcdn.com",
    "https://setup-ak.rbxcdn.com",
];

/// Zip package name -> folder (relative to the version folder) to extract
/// into. Packages not listed extract to the version root. This mirrors
/// NexusStrap's EXTRACT_ROOTS_PLAYER exactly.
const EXTRACT_ROOTS_PLAYER: &[(&str, &str)] = &[
    ("RobloxApp.zip", ""),
    ("redist.zip", ""),
    ("shaders.zip", "shaders/"),
    ("ssl.zip", "ssl/"),
    ("WebView2.zip", ""),
    ("WebView2RuntimeInstaller.zip", "WebView2RuntimeInstaller/"),
    ("content-avatar.zip", "content/avatar/"),
    ("content-configs.zip", "content/configs/"),
    ("content-fonts.zip", "content/fonts/"),
    ("content-sky.zip", "content/sky/"),
    ("content-sounds.zip", "content/sounds/"),
    ("content-textures2.zip", "content/textures/"),
    ("content-models.zip", "content/models/"),
    ("content-platform-fonts.zip", "PlatformContent/pc/fonts/"),
    (
        "content-platform-dictionaries.zip",
        "PlatformContent/pc/shared_compression_dictionaries/",
    ),
    ("content-terrain.zip", "PlatformContent/pc/terrain/"),
    ("content-textures3.zip", "PlatformContent/pc/textures/"),
    ("extracontent-luapackages.zip", "ExtraContent/LuaPackages/"),
    ("extracontent-translations.zip", "ExtraContent/translations/"),
    ("extracontent-models.zip", "ExtraContent/models/"),
    ("extracontent-textures.zip", "ExtraContent/textures/"),
    ("extracontent-places.zip", "ExtraContent/places/"),
];

/// Written into the version root after every package extracted successfully.
/// Having this file (plus RobloxPlayerBeta.exe) marks the install complete,
/// so a half-downloaded version is never mistaken for a working one.
pub const APP_SETTINGS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<Settings>\r\n\t<ContentFolder>content</ContentFolder>\r\n\t<BaseUrl>http://www.roblox.com</BaseUrl>\r\n</Settings>\r\n";

#[derive(Debug, Clone)]
pub struct LatestVersion {
    pub version: String,
    pub upload: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchProgress {
    pub stage: &'static str,
    pub percent: Option<u32>,
    pub message: String,
}

impl LaunchProgress {
    fn new(stage: &'static str, percent: Option<u32>, message: impl Into<String>) -> Self {
        LaunchProgress {
            stage,
            percent,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ManifestPackage {
    pub name: String,
    pub md5: String,
    pub packed_size: u64,
    pub unpacked_size: u64,
}

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(120))
        .user_agent("ObsiClient/0.1 (built-in bootstrapper)")
        .build()
}

fn get_text(agent: &ureq::Agent, url: &str) -> Result<String, String> {
    let resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("GET {url} gagal: {e}"))?;
    resp.into_string()
        .map_err(|e| format!("Membaca isi {url} gagal: {e}"))
}

/// Latest WindowsPlayer build from the Roblox clientsettings service,
/// trying the fallback CDN host when the primary one is unreachable.
pub fn get_latest_version() -> Result<LatestVersion, String> {
    #[derive(Debug, Deserialize)]
    struct RawLatest {
        version: String,
        #[serde(rename = "clientVersionUpload")]
        upload: String,
    }

    let agent = http_agent();
    let mut last_err = String::new();
    for host in CLIENTSETTINGS_HOSTS {
        let url = format!("{host}/v2/client-version/WindowsPlayer/channel/LIVE");
        match get_text(&agent, &url) {
            Ok(text) => {
                // Parse failures are per-host errors: try the next host
                // before giving up entirely.
                match serde_json::from_str::<RawLatest>(&text) {
                    Ok(raw) => {
                        let version = raw.version.trim().to_string();
                        let upload = raw.upload.trim().to_string();
                        if version.is_empty() || upload.is_empty() {
                            last_err = "Respons versi Roblox kosong (version/clientVersionUpload).".to_string();
                            continue;
                        }
                        return Ok(LatestVersion { version, upload });
                    }
                    Err(e) => {
                        last_err = format!("Respons versi Roblox tidak valid: {e}");
                    }
                }
            }
            Err(e) => last_err = e,
        }
    }
    Err(format!("Tidak dapat memeriksa versi Roblox terbaru: {last_err}"))
}

/// Parse a v0 `rbxPkgManifest.txt`: first line is the `v0` header, then four
/// lines per package (name / md5 hex / packed size / unpacked size).
fn parse_manifest(text: &str) -> Result<Vec<ManifestPackage>, String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut lines = text.lines();
    let header = lines.next().unwrap_or("").trim();
    if header != "v0" {
        return Err(format!(
            "Format manifest tidak dikenal: header bukan v0 ({header:?})."
        ));
    }
    let rest: Vec<&str> = lines.map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    if rest.len() % 4 != 0 {
        return Err(format!(
            "Manifest v0 korup: sisa {} baris bukan kelipatan 4.",
            rest.len()
        ));
    }
    let mut packages = Vec::with_capacity(rest.len() / 4);
    for chunk in rest.chunks(4) {
        let name = chunk[0].to_string();
        // Package names become URL paths and temp file names: accept only
        // plain file names, never path separators or control characters.
        if name.is_empty()
            || name.contains(['/', '\\'])
            || name.chars().any(|c| c.is_control())
        {
            return Err(format!(
                "Manifest korup: nama paket tidak valid ({name:?})."
            ));
        }
        let md5_hex = chunk[1].to_lowercase();
        let parse_u64 = |s: &str, what: &str| -> Result<u64, String> {
            s.parse::<u64>()
                .map_err(|_| format!("Manifest korup: {what} untuk paket {name} bukan angka ({s:?})."))
        };
        let packed_size = parse_u64(chunk[2], "packedSize")?;
        let unpacked_size = parse_u64(chunk[3], "unpackedSize")?;
        packages.push(ManifestPackage {
            name,
            md5: md5_hex,
            packed_size,
            unpacked_size,
        });
    }
    Ok(packages)
}

fn fetch_manifest(agent: &ureq::Agent, upload: &str) -> Result<Vec<ManifestPackage>, String> {
    let mut last_err = String::new();
    for host in SETUP_HOSTS {
        let url = format!("{host}/{upload}-rbxPkgManifest.txt");
        match get_text(agent, &url) {
            Ok(text) => match parse_manifest(&text) {
                Ok(pkgs) => return Ok(pkgs),
                Err(e) => last_err = e,
            },
            Err(e) => last_err = e,
        }
    }
    Err(format!("Tidak dapat mengunduh manifest paket Roblox: {last_err}"))
}

fn extract_root_for(package_name: &str) -> &'static str {
    EXTRACT_ROOTS_PLAYER
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(package_name))
        .map(|(_, root)| *root)
        .unwrap_or("")
}

fn percent_of(done: u64, total: u64) -> Option<u32> {
    if total == 0 {
        None
    } else {
        Some(((done.saturating_mul(100)) / total).min(100) as u32)
    }
}

fn is_complete_version_dir(dir: &Path) -> bool {
    // Presence alone is not enough: a truncated/0-byte exe or an empty
    // marker (interrupted write) must not count as a complete install.
    let exe = dir.join("RobloxPlayerBeta.exe");
    let Ok(md) = std::fs::metadata(&exe) else {
        return false;
    };
    if !md.is_file() || md.len() < 10_000_000 {
        return false;
    }
    let Ok(xml) = std::fs::read_to_string(dir.join("AppSettings.xml")) else {
        return false;
    };
    xml.contains("<Settings>") && xml.contains("ContentFolder")
}

/// Newest complete Obsi-owned install (exe + AppSettings.xml), for offline
/// fallback. Incomplete half-downloaded folders are ignored.
fn newest_complete_own_player() -> Option<PathBuf> {
    if let Some(exe) = paths::own_player_exe() {
        if let Some(dir) = exe.parent() {
            if is_complete_version_dir(dir) {
                // own_player_exe is already the newest exe; if it is
                // complete we are done, otherwise scan for older complete ones.
                return Some(exe);
            }
        }
    }
    let versions = paths::own_versions_dir();
    let mut best: Option<(PathBuf, std::time::SystemTime)> = None;
    if let Ok(rd) = std::fs::read_dir(&versions) {
        for entry in rd.flatten() {
            let dir = entry.path();
            if !is_complete_version_dir(&dir) {
                continue;
            }
            let mt = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            if best.as_ref().map(|(_, bt)| *bt < mt).unwrap_or(true) {
                best = Some((dir.join("RobloxPlayerBeta.exe"), mt));
            }
        }
    }
    best.map(|(p, _)| p)
}

/// Remove leftover temp zips from a previous interrupted run.
fn clean_tmp_zips(tmp_dir: &Path) {
    if let Ok(rd) = std::fs::read_dir(tmp_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.extension()
                .map(|e| e.eq_ignore_ascii_case("zip"))
                .unwrap_or(false)
            {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
}

/// Full paths of currently running RobloxPlayerBeta.exe processes
/// (Windows only; empty on failure/other platforms).
fn running_player_exe_paths() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let out = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-Process RobloxPlayerBeta -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Path -ErrorAction SilentlyContinue)",
            ])
            .creation_flags(0x0800_0000)
            .output();
        match out {
            Ok(out) => String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(|l| l.trim())
                .filter(|l| !l.is_empty())
                .map(PathBuf::from)
                .collect(),
            Err(_) => Vec::new(),
        }
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// After a fully successful install, delete other `version-*` folders in
/// Obsi's own Versions dir. Failures are ignored: cleanup must never fail
/// a launch. Folders whose player is currently running are always kept.
fn cleanup_old_versions(keep_dir: &Path) {
    let versions = paths::own_versions_dir();
    let running = running_player_exe_paths();
    if let Ok(rd) = std::fs::read_dir(&versions) {
        for entry in rd.flatten() {
            let dir = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if dir.is_dir() && name.starts_with("version-") && dir != keep_dir {
                if running.iter().any(|p| p.starts_with(&dir)) {
                    continue;
                }
                let _ = std::fs::remove_dir_all(&dir);
            }
        }
    }
}

/// Zip-slip-safe relative path for an archive entry. Prefers the zip crate's
/// `enclosed_name()`; entries with a leading `/` (some Roblox packages use
/// those) fall back to a manually component-checked relative path.
fn safe_entry_path(entry_name: &str, enclosed: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(p) = enclosed {
        if !p.as_os_str().is_empty() {
            return Some(p);
        }
    }
    let cleaned = entry_name.replace('\\', "/");
    let trimmed = cleaned.trim_start_matches('/');
    if trimmed.is_empty() {
        return None;
    }
    let path = Path::new(trimmed);
    for comp in path.components() {
        match comp {
            std::path::Component::Normal(_) | std::path::Component::CurDir => {}
            _ => return None,
        }
    }
    Some(path.to_path_buf())
}

fn extract_package(
    zip_path: &Path,
    dest_dir: &Path,
    extract_root: &str,
    expected_unpacked: u64,
) -> Result<(), String> {
    let file = std::fs::File::open(zip_path)
        .map_err(|e| format!("Membuka paket {} gagal: {e}", zip_path.display()))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("Membaca arsip {} gagal: {e}", zip_path.display()))?;
    let root = dest_dir.join(extract_root);
    std::fs::create_dir_all(&root)
        .map_err(|e| format!("Membuat folder {} gagal: {e}", root.display()))?;
    let mut rejected_files: u64 = 0;
    // Zip-bomb guard: total extracted bytes must stay near the manifest's
    // unpackedSize (small slack for entry-count variance). A package whose
    // MD5 matched but which inflates far beyond the manifest is rejected.
    let extract_limit = expected_unpacked
        .saturating_add(1 << 20)
        .saturating_add(expected_unpacked / 10);
    let mut extracted_total: u64 = 0;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Membaca entri arsip ke-{i} gagal: {e}"))?;
        let is_dir = entry.is_dir();
        let rel = safe_entry_path(entry.name(), entry.enclosed_name());
        let Some(rel) = rel else {
            // Unsafe entry (zip-slip attempt or meaningless root entry):
            // skip the entry, but count rejected FILES so a package with
            // silently dropped payload is not marked a complete install.
            if !is_dir {
                rejected_files += 1;
            }
            continue;
        };
        let out_path = root.join(&rel);
        if is_dir {
            std::fs::create_dir_all(&out_path)
                .map_err(|e| format!("Membuat folder {} gagal: {e}", out_path.display()))?;
            continue;
        }
        // Never materialize symlink entries: Roblox packages contain only
        // regular files/directories, and a link entry could point later
        // writes outside the version folder.
        if entry.unix_mode().is_some_and(|m| m & 0o170000 == 0o120000) {
            rejected_files += 1;
            continue;
        }
        extracted_total = extracted_total.saturating_add(entry.size());
        if extracted_total > extract_limit {
            return Err(format!(
                "Ekstraksi {} melebihi unpackedSize manifest; instalasi dianggap gagal.",
                zip_path.display()
            ));
        }
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Membuat folder {} gagal: {e}", parent.display()))?;
        }
        let mut out = std::fs::File::create(&out_path)
            .map_err(|e| format!("Menulis {} gagal: {e}", out_path.display()))?;
        std::io::copy(&mut entry, &mut out)
            .map_err(|e| format!("Mengekstrak {} gagal: {e}", out_path.display()))?;
    }
    if rejected_files > 0 {
        return Err(format!(
            "Ekstraksi {} ditolak sebagian: {rejected_files} entri file tidak aman terlewati; instalasi dianggap gagal.",
            zip_path.display()
        ));
    }
    Ok(())
}

fn download_package<F: Fn(&LaunchProgress)>(
    agent: &ureq::Agent,
    upload: &str,
    pkg: &ManifestPackage,
    tmp_zip: &Path,
    base_packed: u64,
    total_packed: u64,
    progress: &F,
) -> Result<(), String> {
    let mut last_err = String::new();
    for host in SETUP_HOSTS {
        let url = format!("{host}/{upload}-{}", pkg.name);
        let resp = match agent.get(&url).call() {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("GET {url} gagal: {e}");
                continue;
            }
        };
        let mut reader = resp.into_reader();
        let mut out = match std::fs::File::create(tmp_zip) {
            Ok(f) => f,
            Err(e) => return Err(format!("Membuat file sementara {} gagal: {e}", tmp_zip.display())),
        };
        let mut ctx = md5::Context::new();
        let mut buf = [0u8; 64 * 1024];
        let mut received: u64 = 0;
        let mut last_pct: Option<u32> = None;
        let mut stream_err: Option<String> = None;
        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if let Err(e) = out.write_all(&buf[..n]) {
                        stream_err = Some(format!("Menulis paket {} gagal: {e}", pkg.name));
                        break;
                    }
                    ctx.consume(&buf[..n]);
                    received += n as u64;
                    if pkg.packed_size > 0 && received > pkg.packed_size {
                        stream_err = Some(format!(
                            "Unduhan {} melebihi packedSize manifest.",
                            pkg.name
                        ));
                        break;
                    }
                    let pct = percent_of(base_packed + received, total_packed);
                    if pct != last_pct {
                        last_pct = pct;
                        progress(&LaunchProgress::new(
                            "downloading",
                            pct,
                            format!("Mengunduh {}...", pkg.name),
                        ));
                    }
                }
                Err(e) => {
                    stream_err = Some(format!("Mengunduh {} gagal: {e}", pkg.name));
                    break;
                }
            }
        }
        drop(out);
        if let Some(e) = stream_err {
            last_err = e;
            let _ = std::fs::remove_file(tmp_zip);
            continue;
        }
        let digest = format!("{:x}", ctx.compute());
        if digest.eq_ignore_ascii_case(&pkg.md5) {
            return Ok(());
        }
        last_err = format!(
            "MD5 paket {} tidak cocok (diunduh {digest}, manifest {})",
            pkg.name, pkg.md5
        );
        let _ = std::fs::remove_file(tmp_zip);
    }
    Err(format!("Gagal mengunduh paket {}: {last_err}", pkg.name))
}

fn ensure_inner<F: Fn(&LaunchProgress)>(progress: &F) -> Result<PathBuf, String> {
    progress(&LaunchProgress::new(
        "checking",
        None,
        "Memeriksa versi Roblox terbaru...",
    ));
    let latest = get_latest_version()?;
    // The upload string comes from the network and becomes a folder
    // name: only accept the expected `version-<alphanumerics>` shape so
    // a hostile/corrupt response cannot traverse out of Versions.
    let upload_ok = latest
        .upload
        .strip_prefix("version-")
        .map(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_alphanumeric()))
        .unwrap_or(false);
    if !upload_ok {
        return Err(format!(
            "clientVersionUpload dari server tidak valid: {:?}",
            latest.upload
        ));
    }
    progress(&LaunchProgress::new(
        "checking",
        None,
        format!("Versi Roblox terbaru: {} ({})", latest.version, latest.upload),
    ));
    let versions_dir = paths::own_versions_dir();
    let dest_dir = versions_dir.join(&latest.upload);
    let exe = dest_dir.join("RobloxPlayerBeta.exe");

    if is_complete_version_dir(&dest_dir) {
        progress(&LaunchProgress::new(
            "launching",
            Some(100),
            format!("Roblox {} sudah terinstall di ObsiLite.", latest.upload),
        ));
        return Ok(exe);
    }

    let agent = http_agent();
    let manifest = fetch_manifest(&agent, &latest.upload)?;
    // Only .zip entries are downloaded/extracted (the last manifest entry,
    // RobloxPlayerInstaller.exe, is the standalone stub and is skipped).
    let packages: Vec<&ManifestPackage> = manifest
        .iter()
        .filter(|p| p.name.to_lowercase().ends_with(".zip"))
        .collect();
    if packages.is_empty() {
        return Err("Manifest Roblox tidak berisi paket .zip apa pun.".to_string());
    }
    let total_packed: u64 = packages.iter().map(|p| p.packed_size).sum();

    std::fs::create_dir_all(&dest_dir)
        .map_err(|e| format!("Membuat folder versi {} gagal: {e}", dest_dir.display()))?;
    let tmp_dir = paths::app_data_dir().join("tmp");
    std::fs::create_dir_all(&tmp_dir)
        .map_err(|e| format!("Membuat folder tmp {} gagal: {e}", tmp_dir.display()))?;
    clean_tmp_zips(&tmp_dir);

    let mut done_packed: u64 = 0;
    let total = packages.len();
    for (idx, pkg) in packages.iter().enumerate() {
        let file_name = Path::new(&pkg.name)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "package.zip".to_string());
        let tmp_zip = tmp_dir.join(&file_name);
        progress(&LaunchProgress::new(
            "downloading",
            percent_of(done_packed, total_packed),
            format!("Mengunduh {} ({}/{})...", pkg.name, idx + 1, total),
        ));
        download_package(
            &agent,
            &latest.upload,
            pkg,
            &tmp_zip,
            done_packed,
            total_packed,
            progress,
        )?;

        progress(&LaunchProgress::new(
            "extracting",
            percent_of(done_packed + pkg.packed_size, total_packed),
            format!("Mengekstrak {} ({}/{})...", pkg.name, idx + 1, total),
        ));
        let extract_root = extract_root_for(&pkg.name);
        extract_package(&tmp_zip, &dest_dir, extract_root, pkg.unpacked_size)?;
        // This package is fully installed; its temp zip is no longer needed.
        let _ = std::fs::remove_file(&tmp_zip);
        done_packed += pkg.packed_size;
    }

    if !exe.is_file() {
        return Err(format!(
            "Ekstraksi selesai tetapi RobloxPlayerBeta.exe tidak ditemukan di {}.",
            dest_dir.display()
        ));
    }
    // Completion marker goes last, after every package succeeded, and
    // is itself written atomically so an interrupted write can never
    // leave a partial marker that looks complete.
    {
        let tmp_marker = dest_dir.join("AppSettings.xml.obsi-tmp");
        std::fs::write(&tmp_marker, APP_SETTINGS_XML)
            .map_err(|e| format!("Menulis AppSettings.xml gagal: {e}"))?;
        crate::commands::replace_file(&tmp_marker, &dest_dir.join("AppSettings.xml"))
            .map_err(|e| format!("Menulis AppSettings.xml gagal: {e}"))?;
    }

    cleanup_old_versions(&dest_dir);

    progress(&LaunchProgress::new(
        "launching",
        Some(100),
        format!("Roblox {} siap diluncurkan.", latest.upload),
    ));
    Ok(exe)
}

/// Ensure ObsiLite's own copy of the latest (or, failing that, the newest
/// already-installed) Roblox player is present and return its exe path.
/// Progress is reported through `progress` as work proceeds.
pub fn ensure_player<F: Fn(&LaunchProgress)>(progress: F) -> Result<PathBuf, String> {
    match ensure_inner(&progress) {
        Ok(exe) => Ok(exe),
        Err(e) => {
            if let Some(exe) = newest_complete_own_player() {
                let folder = exe
                    .parent()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                progress(&LaunchProgress::new(
                    "checking",
                    None,
                    format!("Gagal menyiapkan versi terbaru ({e}). Memakai versi ObsiLite yang sudah ada: {folder}"),
                ));
                progress(&LaunchProgress::new(
                    "launching",
                    Some(100),
                    format!("Memakai RobloxPlayerBeta versi ObsiLite {folder}."),
                ));
                return Ok(exe);
            }
            progress(&LaunchProgress::new(
                "error",
                None,
                format!("Gagal menyiapkan Roblox: {e}"),
            ));
            Err(e)
        }
    }
}
