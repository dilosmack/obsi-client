use crate::models::{
    profile_flags, region_exists, regions, Config, Game, PerfProfile, Settings, RegionInfo,
    CUSTOM_FONT_FAMILY, MAX_CUSTOM_FONT_BYTES, APP_NAME, APP_VERSION,
};
use crate::bootstrapper::{self, LaunchProgress};
use crate::paths;
use serde::Serialize;
use tauri::Emitter;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------------------
// Config persistence: %LOCALAPPDATA%\ObsiClient\config.json (atomic write,
// corrupt file backed up instead of silently overwritten).
// ---------------------------------------------------------------------------

/// Replace `dest` with the already-written `tmp` file WITHOUT deleting
/// the destination first, so a crash cannot lose both copies. Uses the
/// Win32 `MoveFileExW` API directly (same-volume tmp/dest pairs) instead
/// of shelling out to `cmd /C move`, so paths containing shell
/// metacharacters (`&`, `|`, ...) can never be reinterpreted by a shell.
/// On failure the tmp file is left in place for recovery.
pub(crate) fn replace_file(tmp: &Path, dest: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING};

        fn wide(p: &Path) -> Vec<u16> {
            p.as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect()
        }
        let tmp_w = wide(tmp);
        let dest_w = wide(dest);
        let ok = unsafe { MoveFileExW(tmp_w.as_ptr(), dest_w.as_ptr(), MOVEFILE_REPLACE_EXISTING) };
        if ok == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        std::fs::rename(tmp, dest)
    }
}

fn load_config() -> Config {
    let path = paths::config_path();
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Config::default();
    };
    // Tolerate a UTF-8 BOM (e.g. config edited by hand / some editors):
    // serde_json rejects it, which would silently reset all settings.
    let text = text.trim_start_matches('\u{feff}');
    match serde_json::from_str::<Config>(&text) {
        Ok(mut cfg) => {
            // Migrate stale preset PlaceIds verified against the live
            // Roblox API (2026-12-13): the old Grow a Garden / Adopt
            // Me! entries no longer resolve to those universes.
            for g in &mut cfg.games {
                match g.place_id.as_str() {
                    "1268847993" => g.place_id = "126884695634066".to_string(),
                    "92196373" => g.place_id = "920587237".to_string(),
                    _ => {}
                }
            }
            // Remove the permanently dropped preset from saved configs:
            // by id, or by PlaceId on preset entries only, so a custom
            // game reusing that PlaceId is kept.
            cfg.games.retain(|g| {
                g.id != "preset-bloxburg"
                    && !(g.is_preset && g.place_id == "1856551497")
            });
            let selected_missing = cfg
                .selected_game_id
                .as_deref()
                .map_or(false, |sel| !cfg.games.iter().any(|g| g.id == sel));
            if selected_missing {
                cfg.selected_game_id = cfg
                    .games
                    .iter()
                    .find(|g| g.id == "preset-blox-fruits")
                    .or_else(|| cfg.games.first())
                    .map(|g| g.id.clone());
            }
            // Add the Jujutsu Shenanigans preset to saved configs that
            // predate it (PlaceId 9391468976 -> universe 3508322461,
            // verified live 2026-12-13). A custom entry already using
            // that PlaceId wins and is left untouched.
            let has_jjs = cfg.games.iter().any(|g| {
                g.id == "preset-jujutsu-shenanigans" || g.place_id == "9391468976"
            });
            if !has_jjs {
                cfg.games.push(crate::models::Game {
                    id: "preset-jujutsu-shenanigans".to_string(),
                    name: "Jujutsu Shenanigans".to_string(),
                    place_id: "9391468976".to_string(),
                    profile: crate::models::PerfProfile::Competitive,
                    region_id: "sg".to_string(),
                    graphics_api: "auto".to_string(),
                    is_preset: true,
                });
            }
            cfg
        }
        Err(_) => {
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let backup = paths::app_data_dir().join(format!("config.json.corrupt-{ts}"));
            let _ = std::fs::copy(&path, backup);
            Config::default()
        }
    }
}

/// Strict load used before saving: refuse to overwrite an existing
/// config file that does not parse (it was already backed up to a
/// .corrupt-* file by load_config), instead of silently wiping it.
fn load_config_strict() -> Result<Config, String> {
    let path = paths::config_path();
    if !path.exists() {
        return Ok(Config::default());
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("Gagal membaca config yang ada: {e}"))?;
    let text = text.trim_start_matches('\u{feff}');
    serde_json::from_str::<Config>(&text).map_err(|e| {
        format!("Config yang ada tidak valid dan tidak akan ditimpa (salinan .corrupt-* sudah dibuat): {e}")
    })
}

fn save_config(cfg: &Config) -> Result<(), String> {
    save_config_inner(cfg, false)
}

fn save_config_force(cfg: &Config) -> Result<(), String> {
    save_config_inner(cfg, true)
}

fn save_config_inner(cfg: &Config, force: bool) -> Result<(), String> {
    if !force {
        let _ = load_config_strict()?;
    }
    let dir = paths::app_data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Gagal membuat folder data ObsiLite: {e}"))?;
    let text = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Gagal menulis config: {e}"))?;
    let tmp = dir.join("config.json.tmp");
    let dest = paths::config_path();
    {
        use std::io::Write as _;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp)
            .map_err(|e| format!("Gagal menulis config sementara: {e}"))?;
        f.write_all(text.as_bytes())
            .map_err(|e| format!("Gagal menulis config sementara: {e}"))?;
        f.sync_all()
            .map_err(|e| format!("Gagal menyinkronkan config sementara: {e}"))?;
    }
    replace_file(&tmp, &dest).map_err(|e| format!("Gagal menyimpan config: {e}"))?;
    Ok(())
}

pub(crate) fn validate_place_id(raw: &str) -> Result<String, String> {
    let s = raw.trim();
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
        return Err("PlaceId harus berupa angka saja.".to_string());
    }
    let v: u64 = s.parse().map_err(|_| "PlaceId tidak valid.".to_string())?;
    if v == 0 || v > 999_999_999_999_999_999 {
        return Err("PlaceId di luar rentang yang valid.".to_string());
    }
    Ok(s.to_string())
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Status / detection
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RobloxStatus {
    pub installed: bool,
    pub version: String,
    pub path: String,
    pub player_exe: String,
    /// ObsiLite's own built-in install (bootstrapper-managed).
    pub own_installed: bool,
    pub own_version: String,
    pub own_path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StrapStatus {
    pub detected: bool,
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub roblox: RobloxStatus,
    pub strap: StrapStatus,
    pub running_players: u32,
    pub platform: String,
}

fn running_player_count() -> u32 {
    #[cfg(windows)]
    {
        use std::process::Command;
        use std::os::windows::process::CommandExt;
        let out = Command::new("tasklist")
            .args(["/FI", "IMAGENAME eq RobloxPlayerBeta.exe", "/NH"])
            .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
            .output();
        if let Ok(out) = out {
            let text = String::from_utf8_lossy(&out.stdout);
            return text
                .lines()
                .filter(|l| l.contains("RobloxPlayerBeta.exe"))
                .count() as u32;
        }
        0
    }
    #[cfg(not(windows))]
    {
        0
    }
}

#[tauri::command]
pub fn get_status() -> Status {
    let player = paths::find_player_exe();
    let studio = paths::find_studio_exe();
    let folder = player
        .as_ref()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .or_else(|| studio.and_then(|p| p.parent().map(|p| p.to_path_buf())));
    let own_exe = paths::own_player_exe();
    let roblox = RobloxStatus {
        installed: player.is_some(),
        version: folder
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        path: paths::roblox_versions_dir().to_string_lossy().to_string(),
        player_exe: player
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default(),
        own_installed: own_exe.is_some(),
        own_version: own_exe
            .as_ref()
            .and_then(|p| p.parent())
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        own_path: paths::own_versions_dir().to_string_lossy().to_string(),
    };
    let strap = match paths::find_strap() {
        Some((name, exe)) => StrapStatus {
            detected: true,
            name: name.to_string(),
            path: exe.to_string_lossy().to_string(),
        },
        None => StrapStatus {
            detected: false,
            name: String::new(),
            path: String::new(),
        },
    };
    Status {
        roblox,
        strap,
        running_players: running_player_count(),
        platform: std::env::consts::OS.to_string(),
    }
}

// ---------------------------------------------------------------------------
// Launch
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchResult {
    pub ok: bool,
    pub method: String,
    pub message: String,
    pub pid: Option<u32>,
}

const OWNED_FLAG_KEYS: &[&str] = &[
    "DFIntTaskSchedulerTargetFps",
    "DFIntTextureQualityOverride",
    "DFFlagTextureQualityOverrideEnabled",
    "FIntDebugForceMSAASamples",
    "DFFlagDisableDPIScale",
    "FFlagHandleAltEnterFullscreenManually",
    // Legacy keys from older launchers: removed so stale values cannot stick.
    "FIntRenderTextureSizeScale",
    "DFIntGraphicsQualityOverride",
    "FFlagDebugGraphicsPreferVulkan",
];

fn apply_fastflags_to(base_dir: &Path, flags: &serde_json::Map<String, serde_json::Value>) -> bool {
    // Allowlist gate: everything ObsiLite writes to
    // ClientAppSettings.json passes the local validator first. Keys
    // outside the allowlist (or with invalid values) are dropped
    // automatically and never reach disk.
    let validated = crate::fastflags::validate(flags);
    let flags = &validated.flags;
    let _dropped_count = validated.dropped.len();
    let settings_dir = base_dir.join("ClientSettings");
    let target = settings_dir.join("ClientAppSettings.json");
    let mut current: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    if target.is_file() {
        // Corrupt existing file: abort instead of silently wiping every
        // foreign key by treating it as empty.
        let Ok(text) = std::fs::read_to_string(&target) else {
            return false;
        };
        let Ok(v) =
            serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}'))
        else {
            return false;
        };
        let serde_json::Value::Object(map) = v else {
            return false;
        };
        current = map;
        // One-time backup of the pre-ObsiLite file (via tmp+replace so
        // an interrupted copy can never leave a partial backup behind).
        let backup = settings_dir.join("ClientAppSettings.json.obsi-backup");
        if !backup.exists() {
            let tmp_backup = settings_dir.join("ClientAppSettings.json.obsi-backup.tmp");
            if std::fs::copy(&target, &tmp_backup).is_ok() {
                let _ = replace_file(&tmp_backup, &backup);
            }
        }
    } else if flags.is_empty() {
        // Nothing validated to write and nothing to clean up: do not
        // create an empty ClientAppSettings.json.
        return false;
    }
    for k in OWNED_FLAG_KEYS {
        current.remove(*k);
    }
    // Every allowlisted key is owned by ObsiLite: clear them all first
    // so switching presets never leaves stale values behind.
    for k in crate::fastflags::ALLOWLIST_KEYS {
        current.remove(*k);
    }
    for (k, v) in flags {
        current.insert(k.clone(), v.clone());
    }
    if std::fs::create_dir_all(&settings_dir).is_err() {
        return false;
    }
    let sorted: BTreeMap<String, serde_json::Value> = current.into_iter().collect();
    let Ok(text) = serde_json::to_string_pretty(&sorted) else {
        return false;
    };
    // Atomic write via tmp + replace (never truncate the live file).
    let tmp = settings_dir.join("ClientAppSettings.json.obsi-tmp");
    {
        use std::io::Write as _;
        let Ok(mut f) = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp)
        else {
            return false;
        };
        if f.write_all(text.as_bytes()).is_err() || f.sync_all().is_err() {
            let _ = std::fs::remove_file(&tmp);
            return false;
        }
    }
    replace_file(&tmp, &target).is_ok()
}

fn spawn_detached(exe: &Path, args: &[String]) -> Result<u32, String> {
    let mut cmd = std::process::Command::new(exe);
    cmd.args(args);
    if let Some(parent) = exe.parent() {
        cmd.current_dir(parent);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP so the game survives
        // after the launcher window closes.
        cmd.creation_flags(0x0000_0008 | 0x0000_0200);
    }
    let child = cmd
        .spawn()
        .map_err(|e| format!("Gagal menjalankan {}: {e}", exe.display()))?;
    Ok(child.id())
}

pub(crate) fn open_url(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(url)
            .spawn()
            .map_err(|e| format!("Gagal membuka {url}: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = url;
        Err("Buka URL tidak didukung di platform ini.".to_string())
    }
}

fn spawn_many(exe: &Path, args: &[String], count: u32, method_label: &str) -> Result<LaunchResult, String> {
    let mut first_pid: Option<u32> = None;
    let mut launched: u32 = 0;
    let mut last_err = String::new();
    for i in 0..count {
        if i > 0 {
            // Small gap between instances so they do not collide on
            // single-instance mechanisms / temp-file setup.
            std::thread::sleep(std::time::Duration::from_millis(750));
        }
        match spawn_detached(exe, args) {
            Ok(pid) => {
                if first_pid.is_none() {
                    first_pid = Some(pid);
                }
                launched += 1;
            }
            Err(e) => last_err = e,
        }
    }
    if launched > 0 {
        let mut msg = if launched > 1 {
            format!("Roblox diluncurkan via {method_label} ({launched} instance). Catatan: Roblox/Corestrap saat ini dapat membatasi multi-instance.")
        } else {
            format!("Roblox diluncurkan via {method_label}.")
        };
        if launched < count && !last_err.is_empty() {
            msg.push_str(&format!(" ({launched}/{count} instance berhasil; error terakhir: {last_err})"));
        }
        Ok(LaunchResult {
            ok: true,
            method: method_label.to_string(),
            message: msg,
            pid: first_pid,
        })
    } else if last_err.is_empty() {
        Err("Gagal menjalankan Roblox.".to_string())
    } else {
        Err(last_err)
    }
}

fn emit_launch_done(app: &tauri::AppHandle, message: &str) {
    let _ = app.emit(
        "launch-progress",
        LaunchProgress {
            stage: "done",
            percent: Some(100),
            message: message.to_string(),
        },
    );
}

#[tauri::command]
pub fn launch_game(
    app: tauri::AppHandle,
    place_id: Option<String>,
    profile: Option<String>,
    graphics_api: Option<String>,
    region_id: Option<String>,
    multi_instance: Option<bool>,
    instance_count: Option<u32>,
) -> Result<LaunchResult, String> {
    let _ = region_id; // region choice is stored per-game; Roblox has no region API.
    // Only one launch at a time: a concurrent second launch would race
    // the bootstrapper download/extract and the power-session handling.
    static LAUNCH_LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    let _launch_guard = LAUNCH_LOCK
        .get_or_init(|| std::sync::Mutex::new(()))
        .try_lock()
        .map_err(|_| "Launch lain sedang berjalan — tunggu sampai selesai.".to_string())?;
    let cfg = load_config();
    let place = match &place_id {
        Some(p) if !p.trim().is_empty() => Some(validate_place_id(p)?),
        _ => None,
    };

    // Resolve performance profile: explicit arg -> game's profile -> default.
    let resolved = profile
        .as_deref()
        .and_then(PerfProfile::parse)
        .or_else(|| {
            place.as_ref().and_then(|pid| {
                cfg.games
                    .iter()
                    .find(|g| &g.place_id == pid)
                    .map(|g| g.profile)
            })
        })
        .unwrap_or(cfg.settings.default_profile);
    let flags = profile_flags(resolved);
    // Per-game render API override: explicit launch arg wins, then the
    // value stored on the game; "auto" keeps the preset's own API choice.
    let graphics_choice = graphics_api
        .as_deref()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| matches!(s.as_str(), "d3d11" | "vulkan" | "opengl"))
        .or_else(|| {
            place
                .as_ref()
                .and_then(|pid| cfg.games.iter().find(|g| &g.place_id == pid))
                .map(|g| g.graphics_api.trim().to_lowercase())
                .filter(|s| matches!(s.as_str(), "d3d11" | "vulkan" | "opengl"))
        })
        .or_else(|| {
            // Global default from Setting 4play (Preferensi Launcher).
            let v = cfg.settings.graphics_api_default.trim().to_lowercase();
            matches!(v.as_str(), "d3d11" | "vulkan" | "opengl").then_some(v)
        });
    let flags = match &graphics_choice {
        Some(api) => crate::fastflags::apply_graphics_api(flags, api),
        None => flags,
    };

    let deep_link = match &place {
        Some(pid) => format!("roblox-player://places/{pid}"),
        None => "roblox-player://".to_string(),
    };

    let want_multi = multi_instance.unwrap_or(cfg.settings.multi_instance_default);
    let count = if want_multi {
        instance_count
            .unwrap_or(cfg.settings.instance_count)
            .clamp(1, 8)
    } else {
        1
    };

    // Safe pre-launch cleanup: only Roblox log/temp files, never
    // binaries, and skipped entirely while a Roblox instance is already
    // running (its open logs must not be disturbed).
    if let Ok(pre) = crate::session::clean_prelaunch_inner() {
        if pre.files_deleted > 0 || pre.failed > 0 {
            let _ = app.emit(
                "launch-progress",
                serde_json::json!({
                    "stage": "checking",
                    "percent": null,
                    "message": format!(
                        "Pembersihan pra-launch: {} berkas dibersihkan, {} gagal.",
                        pre.files_deleted, pre.failed
                    ),
                }),
            );
        }
    }

    // OS power optimisation starts only once a spawn is actually about
    // to happen (see begin_power calls below), so a failed download
    // cannot leak the performance plan. Restored by the session
    // monitor when Roblox exits, by the launcher-close handler, or
    // explicitly on the error returns at the bottom of this function.
    let begin_power = |cfg: &Config| {
        if cfg.settings.auto_power_plan {
            let _ = crate::power::begin_session();
        }
    };

    // Primary path: ObsiLite's built-in bootstrapper makes sure its own
    // copy of the player exists (downloading it on first run / new version),
    // then we spawn that exe directly with the bare deep-link URI as its
    // single argument (the same way Corestrap spawns RobloxPlayerBeta.exe).
    let ensure_result = bootstrapper::ensure_player(|progress| {
        let _ = app.emit("launch-progress", progress.clone());
    });

    let mut primary_err: Option<String>;
    let mut builtin_exe: Option<PathBuf> = None;
    match ensure_result {
        Ok(exe) => {
            builtin_exe = Some(exe.clone());
            if !flags.is_empty() {
                if let Some(dir) = exe.parent() {
                    apply_fastflags_to(dir, &flags);
                }
            }
            let args: Vec<String> = vec![deep_link.clone()];
            begin_power(&cfg);
            match spawn_many(&exe, &args, count, "ObsiLite (built-in)") {
                Ok(result) => {
                    emit_launch_done(&app, &result.message);
                    return Ok(result);
                }
                Err(e) => primary_err = Some(e),
            }
        }
        Err(e) => primary_err = Some(e),
    }

    // Fallback 1: other installed player exes, tried one by one in
    // priority order (Obsi's own Versions first, then the other roots,
    // newest first within each). Each candidate must carry the
    // AppSettings.xml completion marker, and the exe that just failed
    // on the primary path is skipped.
    for exe in paths::player_candidates() {
        if builtin_exe.as_deref() == Some(exe.as_path()) {
            continue;
        }
        if !flags.is_empty() {
            if let Some(dir) = exe.parent() {
                apply_fastflags_to(dir, &flags);
            }
        }
        let args: Vec<String> = vec![deep_link.clone()];
        begin_power(&cfg);
        match spawn_many(&exe, &args, count, "RobloxPlayer langsung") {
            Ok(result) => {
                emit_launch_done(&app, &result.message);
                return Ok(result);
            }
            Err(e) => primary_err = Some(format!("{}; player lain juga gagal: {e}", primary_err.unwrap_or_default())),
        }
    }

    // Fallback 2: Corestrap/Bloxstrap if present. Strap CLI (verified in
    // Corestrap LaunchHandler): -player <uri> joins the game; no args would
    // only open the strap menu. -quiet as a separate arg suppresses the
    // bootstrapper dialog. FastFlags go to <Base>\Modifications\ClientSettings,
    // which the strap copies into the version folder at launch time.
    if let Some((name, exe)) = paths::find_strap() {
        if !flags.is_empty() {
            if let Some(dir) = exe.parent() {
                apply_fastflags_to(&dir.join("Modifications"), &flags);
            }
        }
        let args: Vec<String> = vec!["-player".to_string(), deep_link.clone(), "-quiet".to_string()];
        begin_power(&cfg);
        match spawn_many(&exe, &args, count, name) {
            Ok(result) => {
                emit_launch_done(&app, &result.message);
                return Ok(result);
            }
            Err(e) => primary_err = Some(format!("{}; strap juga gagal: {e}", primary_err.unwrap_or_default())),
        }
    }

    // Fallback 3: protocol handler, or the official download page. Only if
    // this also fails does the bootstrapper error reach the user.
    if place.is_some() {
        begin_power(&cfg);
        match open_url(&deep_link) {
            Ok(()) => {
                let result = LaunchResult {
                    ok: true,
                    method: "protocol".to_string(),
                    message: "Roblox dibuka lewat protokol roblox-player://.".to_string(),
                    pid: None,
                };
                emit_launch_done(&app, &result.message);
                Ok(result)
            }
            Err(e) => {
                crate::power::end_session();
                Err(match primary_err {
                    Some(primary) if !primary.is_empty() => format!("{primary}; protokol juga gagal: {e}"),
                    _ => e,
                })
            }
        }
    } else {
        begin_power(&cfg);
        match open_url("https://www.roblox.com/download") {
            Ok(()) => {
                let result = LaunchResult {
                    ok: true,
                    method: "download".to_string(),
                    message: "Roblox belum terinstall - halaman download resmi dibuka.".to_string(),
                    pid: None,
                };
                emit_launch_done(&app, &result.message);
                Ok(result)
            }
            Err(e) => {
                crate::power::end_session();
                Err(match primary_err {
                    Some(primary) if !primary.is_empty() => format!("{primary}; membuka halaman download juga gagal: {e}"),
                    _ => e,
                })
            }
        }
    }
}

#[tauri::command]
pub fn get_profile_flags(profile: String) -> serde_json::Value {
    match PerfProfile::parse(&profile) {
        Some(p) => serde_json::Value::Object(profile_flags(p)),
        None => serde_json::json!({}),
    }
}

// ---------------------------------------------------------------------------
// Games & settings
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn list_games() -> Vec<Game> {
    load_config().games
}

fn slugify_game_name(name: &str) -> String {
    let mapped: String = name
        .chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .take(30)
        .collect();
    let slug = mapped.trim_matches('-').to_string();
    if slug.is_empty() {
        "game".to_string()
    } else {
        slug
    }
}

#[tauri::command]
pub fn upsert_game(game: Game) -> Result<Game, String> {
    let name = game.name.trim().to_string();
    if name.is_empty() || name.chars().count() > 60 || name.chars().any(|c| c.is_control()) {
        return Err("Nama game harus 1-60 karakter dan tidak mengandung karakter kontrol.".to_string());
    }
    let place_id = if game.place_id.trim().is_empty() {
        String::new()
    } else {
        validate_place_id(&game.place_id)?
    };
    let region_id = if region_exists(&game.region_id) {
        game.region_id.clone()
    } else {
        "sg".to_string()
    };
    let graphics_api = match game.graphics_api.trim().to_lowercase().as_str() {
        "d3d11" | "vulkan" | "opengl" => game.graphics_api.trim().to_lowercase(),
        _ => "auto".to_string(),
    };

    let mut cfg = load_config();
    let by_id = cfg.games.iter().position(|g| g.id == game.id && !game.id.is_empty());
    let by_place = if place_id.is_empty() {
        None
    } else {
        cfg.games.iter().position(|g| g.place_id == place_id)
    };
    let saved = if let Some(idx) = by_id.or(by_place) {
        let existing_id = cfg.games[idx].id.clone();
        let is_preset = cfg.games[idx].is_preset && game.is_preset;
        cfg.games[idx] = Game {
            id: existing_id.clone(),
            name: name.clone(),
            place_id: place_id.clone(),
            profile: game.profile,
            region_id: region_id.clone(),
            is_preset,
            graphics_api: graphics_api.clone(),
        };
        cfg.games[idx].clone()
    } else {
        let g = Game {
            id: if game.id.trim().is_empty() {
                if place_id.is_empty() {
                    let nanos = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_nanos() % 1_000_000_000)
                        .unwrap_or(0);
                    format!("{}-{nanos}", slugify_game_name(&name))
                } else {
                    format!("game-{place_id}")
                }
            } else {
                game.id.clone()
            },
            name: name.clone(),
            place_id: place_id.clone(),
            profile: game.profile,
            region_id: region_id.clone(),
            is_preset: game.is_preset,
            graphics_api: graphics_api.clone(),
        };
        cfg.games.push(g.clone());
        g
    };
    save_config(&cfg)?;
    Ok(saved)
}

#[derive(Debug, Clone, Serialize)]
pub struct OkResult {
    pub ok: bool,
}

#[tauri::command]
pub fn delete_game(id: String) -> Result<OkResult, String> {
    let mut cfg = load_config();
    let before = cfg.games.len();
    cfg.games.retain(|g| g.id != id);
    let removed = cfg.games.len() != before;
    if cfg.selected_game_id.as_deref() == Some(id.as_str()) {
        cfg.selected_game_id = cfg.games.first().map(|g| g.id.clone());
    }
    if removed {
        save_config(&cfg)?;
    }
    Ok(OkResult { ok: removed })
}

#[tauri::command]
pub fn get_settings() -> Settings {
    load_config().settings
}

#[tauri::command]
pub fn save_settings(settings: Settings) -> Result<Settings, String> {
    let mut cfg = load_config();
    let mut s = settings;
    if !region_exists(&s.default_region_id) {
        s.default_region_id = "sg".to_string();
    }
    if s.font_mode != "custom" {
        s.font_mode = "builtin".to_string();
    }
    s.instance_count = s.instance_count.clamp(1, 8);
    s.graphics_api_default = crate::models::normalize_graphics_api(&s.graphics_api_default);
    // Never clear a stored custom font just because a partial save arrived
    // without it while custom mode is active.
    if s.font_mode == "custom" && s.custom_font_file.is_none() {
        s.custom_font_file = cfg.settings.custom_font_file.clone();
        s.custom_font_family = cfg.settings.custom_font_family.clone();
    }
    cfg.settings = s;
    save_config(&cfg)?;
    Ok(cfg.settings.clone())
}

#[tauri::command]
pub fn select_game(id: String) -> Result<OkResult, String> {
    let mut cfg = load_config();
    if cfg.games.iter().any(|g| g.id == id) {
        cfg.selected_game_id = Some(id);
        save_config(&cfg)?;
        Ok(OkResult { ok: true })
    } else {
        Ok(OkResult { ok: false })
    }
}

#[tauri::command]
pub fn get_selected_game_id() -> Option<String> {
    load_config().selected_game_id
}

#[tauri::command]
pub fn reset_all() -> Result<Config, String> {
    let cfg = Config::default();
    save_config_force(&cfg)?;
    Ok(cfg)
}

// ---------------------------------------------------------------------------
// Regions (manual selection + static estimates; Roblox has no region API)
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn list_regions() -> Vec<RegionInfo> {
    let cfg = load_config();
    apply_region_overrides(regions(), &cfg)
}

fn apply_region_overrides(mut list: Vec<RegionInfo>, cfg: &Config) -> Vec<RegionInfo> {
    for r in &mut list {
        if let Some(ms) = cfg.region_ping_ms.get(&r.id) {
            r.ping_ms = *ms;
        }
        if let Some(ts) = cfg.region_updated_at.get(&r.id) {
            r.updated_at = Some(*ts);
        }
    }
    list
}

#[tauri::command]
pub fn ping_regions(ids: Option<Vec<String>>) -> Result<Vec<RegionInfo>, String> {
    // No real ICMP/http probing: Roblox game servers cannot be regionally
    // selected by the client. Estimates get a small jitter and a timestamp
    // so the UI honestly shows "estimasi, terakhir dicek ...".
    let mut cfg = load_config();
    let base = regions();
    let now = now_secs();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as i64)
        .unwrap_or(0);
    let wanted: Vec<String> = ids.unwrap_or_default();
    for (i, r) in base.iter().enumerate() {
        if wanted.is_empty() || wanted.iter().any(|w| w == &r.id) {
            let jitter = ((nanos / 1_000_000 + (i as i64) * 37) % 11) - 5;
            let ms = (r.ping_ms as i64 + jitter).max(5) as u32;
            cfg.region_ping_ms.insert(r.id.clone(), ms);
            cfg.region_updated_at.insert(r.id.clone(), now);
        }
    }
    save_config(&cfg)?;
    Ok(apply_region_overrides(regions(), &cfg))
}

// ---------------------------------------------------------------------------
// Cache cleaner (allowlist only; contents deleted, folder kept)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct CacheTargetDef {
    id: &'static str,
    label: &'static str,
    category: &'static str,
    path: PathBuf,
    safe: bool,
}

fn cache_targets() -> Vec<CacheTargetDef> {
    let local = paths::local_app_data();
    // Allowlist verified against a real Corestrap install. "safe" items are
    // pre-checked in the UI; package-download caches are NOT safe-default
    // because deleting them forces a multi-GB re-download on next launch.
    vec![
        CacheTargetDef {
            id: "roblox-logs",
            label: "Log Roblox",
            category: "Log",
            path: local.join("Roblox").join("logs"),
            safe: true,
        },
        CacheTargetDef {
            id: "bloxstrap-logs",
            label: "Log Corestrap/Bloxstrap",
            category: "Log",
            path: local.join("Bloxstrap").join("Logs"),
            safe: true,
        },
        CacheTargetDef {
            id: "corestrap-logs",
            label: "Log Corestrap",
            category: "Log",
            path: local.join("Corestrap").join("Logs"),
            safe: true,
        },
        CacheTargetDef {
            id: "roblox-temp",
            label: "Temp Roblox",
            category: "Temp",
            path: paths::temp_dir().join("Roblox"),
            safe: true,
        },
        CacheTargetDef {
            id: "corestrap-temp",
            label: "Temp Corestrap",
            category: "Temp",
            path: paths::temp_dir().join("Corestrap"),
            safe: true,
        },
        CacheTargetDef {
            id: "bloxstrap-cache",
            label: "Cache Bloxstrap",
            category: "Strap",
            path: local.join("Bloxstrap").join("Cache"),
            safe: true,
        },
        CacheTargetDef {
            id: "corestrap-cache",
            label: "Cache Corestrap",
            category: "Strap",
            path: local.join("Corestrap").join("Cache"),
            safe: true,
        },
        CacheTargetDef {
            id: "webview2-cache",
            label: "Cache WebView2 Roblox",
            category: "WebView",
            path: local
                .join("Roblox")
                .join("UniversalApp")
                .join("WebView2")
                .join("EBWebView")
                .join("Default")
                .join("Cache"),
            safe: false,
        },
        CacheTargetDef {
            id: "roblox-downloads",
            label: "Paket Download Roblox (unduh ulang bila dibersihkan)",
            category: "Cache",
            path: local.join("Roblox").join("Downloads"),
            safe: false,
        },
        CacheTargetDef {
            id: "bloxstrap-downloads",
            label: "Paket Download Corestrap (unduh ulang bila dibersihkan)",
            category: "Cache",
            path: local.join("Bloxstrap").join("Downloads"),
            safe: false,
        },
        CacheTargetDef {
            id: "corestrap-downloads",
            label: "Paket Download Corestrap (unduh ulang bila dibersihkan)",
            category: "Cache",
            path: local.join("Corestrap").join("Downloads"),
            safe: false,
        },
    ]
}

fn dir_size(root: &Path) -> (u64, u64) {
    let mut bytes: u64 = 0;
    let mut files: u64 = 0;
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(p) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&p) else { continue };
        for entry in rd.flatten() {
            let path = entry.path();
            let Ok(md) = entry.metadata() else { continue };
            if md.file_type().is_symlink() {
                continue;
            }
            if md.is_dir() {
                stack.push(path);
            } else {
                bytes += md.len();
                files += 1;
            }
        }
    }
    (bytes, files)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheItem {
    pub id: String,
    pub name: String,
    pub category: String,
    pub path: String,
    pub size_bytes: u64,
    pub file_count: u64,
    pub exists: bool,
    pub safe: bool,
}

#[tauri::command]
pub fn scan_cache() -> Vec<CacheItem> {
    cache_targets()
        .into_iter()
        .map(|t| {
            let exists = t.path.is_dir();
            let (size_bytes, file_count) = if exists {
                dir_size(&t.path)
            } else {
                (0, 0)
            };
            CacheItem {
                id: t.id.to_string(),
                name: t.label.to_string(),
                category: t.category.to_string(),
                path: t.path.to_string_lossy().to_string(),
                size_bytes,
                file_count,
                exists,
                safe: t.safe,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanResult {
    pub freed_bytes: u64,
    pub files_deleted: u64,
    pub failed: u64,
    pub errors: Vec<String>,
}

fn delete_contents(root: &Path, errors: &mut Vec<String>) -> (u64, u64) {
    let mut deleted_files: u64 = 0;
    let mut failed: u64 = 0;
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        dirs.push(dir.clone());
        let Ok(rd) = std::fs::read_dir(&dir) else {
            if errors.len() < 50 {
                errors.push(format!("Tidak bisa membaca {}", dir.display()));
            }
            failed += 1;
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            let Ok(md) = entry.metadata() else { continue };
            if md.file_type().is_symlink() {
                continue; // never follow symlinks/reparse points
            }
            if md.is_dir() {
                stack.push(path);
            } else {
                match std::fs::remove_file(&path) {
                    Ok(()) => deleted_files += 1,
                    Err(e) => {
                        failed += 1;
                        if errors.len() < 50 {
                            errors.push(format!("{}: {e}", path.display()));
                        }
                    }
                }
            }
        }
    }
    // Remove now-empty subdirectories, deepest first (root itself is kept).
    dirs.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for d in dirs {
        if d != root {
            let _ = std::fs::remove_dir(&d);
        }
    }
    (deleted_files, failed)
}

#[tauri::command]
pub fn clean_cache(ids: Vec<String>) -> Result<CleanResult, String> {
    let targets = cache_targets();
    let allowed_root = std::fs::canonicalize(paths::local_app_data())
        .unwrap_or_else(|_| paths::local_app_data());
    let protected: Vec<PathBuf> = vec![
        paths::roblox_versions_dir(),
        paths::app_data_dir(),
    ]
    .into_iter()
    .filter_map(|p| std::fs::canonicalize(&p).ok())
    .collect();

    let mut result = CleanResult {
        freed_bytes: 0,
        files_deleted: 0,
        failed: 0,
        errors: Vec::new(),
    };

    for id in &ids {
        let Some(def) = targets.iter().find(|t| &t.id == id) else {
            result.failed += 1;
            if result.errors.len() < 50 {
                result.errors.push(format!("Target tidak dikenal: {id}"));
            }
            continue;
        };
        if !def.path.is_dir() {
            continue;
        }
        let canon = std::fs::canonicalize(&def.path).unwrap_or_else(|_| def.path.clone());
        if !canon.starts_with(&allowed_root)
            || protected.iter().any(|p| canon == *p)
            || canon
                .components()
                .any(|c| c.as_os_str().to_string_lossy() == "ClientSettings")
        {
            result.failed += 1;
            if result.errors.len() < 50 {
                result.errors.push(format!("Path diblokir demi keamanan: {}", canon.display()));
            }
            continue;
        }
        let (before, _) = dir_size(&def.path);
        let (deleted, failed) = delete_contents(&def.path, &mut result.errors);
        let (after, _) = dir_size(&def.path);
        result.freed_bytes += before.saturating_sub(after);
        result.files_deleted += deleted;
        result.failed += failed;
    }
    Ok(result)
}

// ---------------------------------------------------------------------------
// Custom font (frontend reads the file, backend validates + stores it)
// ---------------------------------------------------------------------------

const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub(crate) fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    out
}

fn b64_decode(s: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut rev = [255u8; 256];
    for (i, c) in B64.iter().enumerate() {
        rev[*c as usize] = i as u8;
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for chunk in clean.chunks(4) {
        if chunk.len() < 4 {
            return Err("Data base64 font tidak lengkap.".to_string());
        }
        let mut vals = [0u32; 4];
        let mut pad = 0;
        for (i, &c) in chunk.iter().enumerate() {
            if c == b'=' {
                pad += 1;
                vals[i] = 0;
            } else {
                let v = rev[c as usize];
                if v == 255 {
                    return Err("Data base64 font rusak.".to_string());
                }
                vals[i] = v as u32;
            }
        }
        let n = (vals[0] << 18) | (vals[1] << 12) | (vals[2] << 6) | vals[3];
        out.push((n >> 16) as u8);
        if pad < 2 {
            out.push((n >> 8) as u8);
        }
        if pad < 1 {
            out.push(n as u8);
        }
    }
    Ok(out)
}

fn font_magic_ok(data: &[u8]) -> Option<&'static str> {
    if data.len() < 4 {
        return None;
    }
    let m = &data[0..4];
    if m == [0x00, 0x01, 0x00, 0x00] || m == b"true" || m == b"ttcf" {
        Some("ttf")
    } else if m == b"OTTO" {
        Some("otf")
    } else {
        None
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FontSaved {
    pub font_family: String,
    pub file_name: String,
    pub ext: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FontData {
    pub font_family: String,
    pub file_name: String,
    pub ext: String,
    pub mime: String,
    pub data_base64: String,
}

fn sanitize_font_name(raw: &str) -> String {
    let stem = Path::new(raw)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "font".to_string());
    let mut out: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(40)
        .collect();
    if out.is_empty() {
        out = "font".to_string();
    }
    out
}

#[tauri::command]
pub fn save_custom_font(
    file_name: String,
    ext: String,
    data_base64: String,
) -> Result<FontSaved, String> {
    let ext_l = ext.trim().to_lowercase();
    if ext_l != "ttf" && ext_l != "otf" {
        return Err("Hanya file .ttf atau .otf yang didukung.".to_string());
    }
    // Reject oversized payloads BEFORE decoding: base64 expands ~4/3x, so
    // anything meaningfully larger than the encoded form of the byte cap
    // cannot be a legitimate font and must not allocate first.
    let max_b64_chars = MAX_CUSTOM_FONT_BYTES.div_ceil(3) * 4;
    if data_base64.len() > max_b64_chars + 1024 {
        return Err("Ukuran font melebihi batas 10 MB.".to_string());
    }
    let data = b64_decode(&data_base64)?;
    if data.is_empty() {
        return Err("File font kosong.".to_string());
    }
    if data.len() > MAX_CUSTOM_FONT_BYTES {
        return Err("Ukuran font melebihi batas 10 MB.".to_string());
    }
    let real_ext = font_magic_ok(&data)
        .ok_or_else(|| "File bukan font TTF/OTF yang valid (magic byte tidak cocok).".to_string())?;
    if real_ext != ext_l {
        return Err(format!(
            "Ekstensi .{ext_l} tidak cocok dengan isi file (font .{real_ext})."
        ));
    }
    let dir = paths::fonts_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Gagal membuat folder font: {e}"))?;
    let stem = sanitize_font_name(&file_name);
    let stored = format!("{stem}.{real_ext}");
    // Remove stale sibling with the other extension.
    let other = format!("{stem}.{}", if real_ext == "ttf" { "otf" } else { "ttf" });
    let _ = std::fs::remove_file(dir.join(&other));
    std::fs::write(dir.join(&stored), &data)
        .map_err(|e| format!("Gagal menyimpan font: {e}"))?;
    Ok(FontSaved {
        font_family: CUSTOM_FONT_FAMILY.to_string(),
        file_name: stored,
        ext: real_ext.to_string(),
    })
}

#[tauri::command]
pub fn get_custom_font() -> Option<FontData> {
    let dir = paths::fonts_dir();
    let read_font = |p: &Path| -> Option<FontData> {
        let ext = p.extension()?.to_string_lossy().to_lowercase();
        if ext != "ttf" && ext != "otf" {
            return None;
        }
        let data = std::fs::read(p).ok()?;
        if data.is_empty() || data.len() > MAX_CUSTOM_FONT_BYTES {
            return None;
        }
        Some(FontData {
            font_family: CUSTOM_FONT_FAMILY.to_string(),
            file_name: p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            ext: ext.clone(),
            mime: if ext == "otf" {
                "font/otf".to_string()
            } else {
                "font/ttf".to_string()
            },
            data_base64: b64_encode(&data),
        })
    };
    // Prefer exactly the file recorded in settings (a same-extension
    // leftover from an earlier import must never shadow it).
    let cfg = load_config();
    if let Some(name) = cfg.settings.custom_font_file.as_deref() {
        if let Some(base) = Path::new(name).file_name() {
            let p = dir.join(base);
            if let Some(fd) = read_font(&p) {
                return Some(fd);
            }
        }
    }
    // Fallback: scan the fonts dir (ttf first, then otf).
    for ext in ["ttf", "otf"] {
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                let is_ext = p
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase() == ext)
                    .unwrap_or(false);
                if is_ext {
                    if let Some(fd) = read_font(&p) {
                        return Some(fd);
                    }
                }
            }
        }
    }
    None
}

#[tauri::command]
pub fn delete_custom_font() -> Result<OkResult, String> {
    let mut cfg = load_config();
    let dir = paths::fonts_dir();
    let mut removed = false;
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            let is_font = p
                .extension()
                .map(|e| {
                    let l = e.to_string_lossy().to_lowercase();
                    l == "ttf" || l == "otf"
                })
                .unwrap_or(false);
            if is_font && std::fs::remove_file(&p).is_ok() {
                removed = true;
            }
        }
    }
    cfg.settings.font_mode = "builtin".to_string();
    cfg.settings.custom_font_family = None;
    cfg.settings.custom_font_file = None;
    save_config(&cfg)?;
    Ok(OkResult { ok: removed })
}

// ---------------------------------------------------------------------------
// Misc
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn open_path(kind: String) -> Result<OkResult, String> {
    let path: PathBuf = match kind.as_str() {
        "strap" => paths::find_strap()
            .and_then(|(_, exe)| exe.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(paths::local_app_data),
        "cache" => paths::roblox_dir(),
        "fonts" => paths::fonts_dir(),
        "obsi" | "obsiclient" | "obsi-client" => paths::own_versions_dir(),
        "app" => paths::app_data_dir(),
        _ => paths::roblox_versions_dir(),
    };
    let _ = std::fs::create_dir_all(&path);
    open_url(&path.to_string_lossy())?;
    Ok(OkResult { ok: true })
}

#[derive(Debug, Clone, Serialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
}

#[tauri::command]
pub fn get_app_info() -> AppInfo {
    AppInfo {
        name: APP_NAME.to_string(),
        version: APP_VERSION.to_string(),
    }
}
