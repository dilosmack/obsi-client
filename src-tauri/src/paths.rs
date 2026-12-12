use std::path::PathBuf;
use std::time::SystemTime;

/// %LOCALAPPDATA% (falls back to ~/AppData/Local, then temp dir).
pub fn local_app_data() -> PathBuf {
    if let Ok(v) = std::env::var("LOCALAPPDATA") {
        if !v.trim().is_empty() {
            return PathBuf::from(v);
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        return PathBuf::from(home).join("AppData").join("Local");
    }
    std::env::temp_dir()
}

pub fn temp_dir() -> PathBuf {
    std::env::var("TEMP")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
}

/// %LOCALAPPDATA%\ObsiClient - config, custom fonts.
pub fn app_data_dir() -> PathBuf {
    local_app_data().join("ObsiClient")
}

pub fn config_path() -> PathBuf {
    app_data_dir().join("config.json")
}

pub fn fonts_dir() -> PathBuf {
    app_data_dir().join("fonts")
}

/// %LOCALAPPDATA%\Roblox\Versions
pub fn roblox_versions_dir() -> PathBuf {
    local_app_data().join("Roblox").join("Versions")
}

/// %LOCALAPPDATA%\ObsiClient\Versions - Obsi Client's own built-in player
/// installs (one `version-*` subfolder per Roblox client version, managed
/// by the bootstrapper).
pub fn own_versions_dir() -> PathBuf {
    app_data_dir().join("Versions")
}

/// Newest `RobloxPlayerBeta.exe` inside Obsi Client's own Versions folder.
pub fn own_player_exe() -> Option<PathBuf> {
    let versions = own_versions_dir();
    if !versions.is_dir() {
        return None;
    }
    let mut cands = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&versions) {
        for entry in rd.flatten() {
            let p = entry.path().join("RobloxPlayerBeta.exe");
            // Only complete installs count (exe + completion marker), so
            // a half-downloaded folder is never reported as installed.
            if p.is_file() && entry.path().join("AppSettings.xml").is_file() {
                cands.push(p);
            }
        }
    }
    newest_file(cands)
}

pub fn roblox_dir() -> PathBuf {
    local_app_data().join("Roblox")
}

fn newest_file(candidates: Vec<PathBuf>) -> Option<PathBuf> {
    let mut best: Option<(PathBuf, SystemTime)> = None;
    for p in candidates {
        if let Ok(md) = std::fs::metadata(&p) {
            if md.is_file() {
                let mt = md.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                match &best {
                    Some((_, bt)) if *bt >= mt => {}
                    _ => best = Some((p, mt)),
                }
            }
        }
    }
    best.map(|(p, _)| p)
}

/// Newest `<Versions>\version-*\RobloxPlayerBeta.exe` (same strategy as
/// NexusStrap/Bloxstrap: glob version-* then newest mtime).
pub fn find_player_exe() -> Option<PathBuf> {
    find_newest_in_versions("RobloxPlayerBeta.exe")
}

pub fn find_studio_exe() -> Option<PathBuf> {
    find_newest_in_versions("RobloxStudioBeta.exe")
}

/// All known Versions roots: stock Roblox plus strap bases. Corestrap keeps
/// the migrated Bloxstrap folder, so `Bloxstrap\Versions` matters most on
/// machines that already run a strap.
pub fn versions_dirs() -> Vec<PathBuf> {
    let local = local_app_data();
    vec![
        // Obsi Client's own built-in installs come first.
        own_versions_dir(),
        roblox_versions_dir(),
        local.join("Bloxstrap").join("Versions"),
        local.join("Corestrap").join("Versions"),
    ]
}

/// Every installed RobloxPlayerBeta.exe with the completion marker, in
/// priority order: Obsi's own Versions first, then the other roots, each
/// newest-first. Used to try fallback candidates one by one.
pub fn player_candidates() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for versions in versions_dirs() {
        if !versions.is_dir() {
            continue;
        }
        let mut cands: Vec<PathBuf> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&versions) {
            for entry in rd.flatten() {
                let p = entry.path().join("RobloxPlayerBeta.exe");
                if p.is_file() && entry.path().join("AppSettings.xml").is_file() {
                    cands.push(p);
                }
            }
        }
        let mtime = |p: &PathBuf| {
            std::fs::metadata(p)
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH)
        };
        cands.sort_by(|a, b| mtime(b).cmp(&mtime(a)));
        for c in cands {
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }
    out
}

fn find_newest_in_versions(exe_name: &str) -> Option<PathBuf> {
    let mut cands = Vec::new();
    for versions in versions_dirs() {
        if !versions.is_dir() {
            continue;
        }
        if let Ok(rd) = std::fs::read_dir(&versions) {
            for entry in rd.flatten() {
                let p = entry.path().join(exe_name);
                if p.is_file() {
                    cands.push(p);
                }
            }
        }
    }
    if cands.is_empty() {
        // Fallback: search one level deeper (any subdir layout).
        for versions in versions_dirs() {
            if let Ok(rd) = std::fs::read_dir(&versions) {
                for entry in rd.flatten() {
                    if let Ok(rd2) = std::fs::read_dir(entry.path()) {
                        for e2 in rd2.flatten() {
                            let p = e2.path();
                            if p.file_name().map(|n| n == exe_name).unwrap_or(false) && p.is_file() {
                                cands.push(p);
                            }
                        }
                    }
                }
            }
        }
    }
    newest_file(cands)
}

/// Known strap install locations: (display name, exe path candidates).
pub fn strap_candidates() -> Vec<(&'static str, PathBuf)> {
    let local = local_app_data();
    vec![
        // Corestrap v2.12 renamed Bloxstrap -> Corestrap but migrated installs
        // keep the %LOCALAPPDATA%\Bloxstrap folder with Corestrap.exe inside.
        ("Corestrap", local.join("Bloxstrap").join("Corestrap.exe")),
        ("Corestrap", local.join("Corestrap").join("Corestrap.exe")),
        ("Bloxstrap", local.join("Bloxstrap").join("Bloxstrap.exe")),
        ("Corestrap", local.join("Corestrap").join("Bloxstrap.exe")),
        ("Fishstrap", local.join("Fishstrap").join("Fishstrap.exe")),
    ]
}

/// HKCU uninstall `InstallLocation` for Bloxstrap/Corestrap - the most
/// reliable detection source (users can move the install folder manually).
fn strap_from_registry() -> Option<(&'static str, PathBuf)> {
    #[cfg(windows)]
    {
        use std::process::Command;
        use std::os::windows::process::CommandExt;
        let out = Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Bloxstrap",
                "/v",
                "InstallLocation",
            ])
            .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if line.contains("InstallLocation") {
                if let Some((_, rest)) = line.split_once("REG_SZ") {
                    let dir = PathBuf::from(rest.trim());
                    for (name, exe) in [
                        ("Corestrap", "Corestrap.exe"),
                        ("Bloxstrap", "Bloxstrap.exe"),
                    ] {
                        let p = dir.join(exe);
                        if p.is_file() {
                            return Some((name, p));
                        }
                    }
                }
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        None
    }
}

pub fn find_strap() -> Option<(&'static str, PathBuf)> {
    strap_from_registry()
        .or_else(|| strap_candidates().into_iter().find(|(_, p)| p.is_file()))
}
