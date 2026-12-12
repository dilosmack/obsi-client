use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Apakah RobloxPlayerBeta.exe sedang berjalan?
pub fn roblox_running() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        let out = Command::new("tasklist")
            .args(["/FI", "IMAGENAME eq RobloxPlayerBeta.exe", "/NH"])
            .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
            .output();
        match out {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout);
                text.lines().any(|l| l.contains("RobloxPlayerBeta.exe"))
            }
            Err(_) => false,
        }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Pantau proses Roblox di thread terpisah: setiap 2 detik periksa status,
/// dan bila status berubah dari berjalan menjadi berhenti, akhiri sesi
/// daya (`power::end_session`) untuk mengembalikan skema daya asli.
/// Hanya boleh dipanggil sekali. Thread tidak pernah panic.
pub fn spawn_monitor(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        // Start from the real current state so a Roblox process that was
        // already running when the launcher opened is tracked correctly.
        // Require two consecutive "not running" polls (~4s) before ending
        // the session, so a single failed tasklist poll or a very short
        // lived process does not end/restore prematurely.
        let mut was_running = roblox_running();
        if was_running {
            crate::render_pipeline::lifecycle::on_game_started(&app);
        }
        let mut miss_count: u32 = 0;
        loop {
            std::thread::sleep(Duration::from_secs(2));
            let now_running = roblox_running();
            if was_running && !now_running {
                miss_count += 1;
                if miss_count >= 2 {
                    crate::render_pipeline::lifecycle::on_game_ended(&app);
                    crate::power::end_session();
                    was_running = false;
                    miss_count = 0;
                }
            } else {
                if !was_running && now_running {
                    crate::render_pipeline::lifecycle::on_game_started(&app);
                }
                miss_count = 0;
                was_running = now_running;
            }
        }
    });
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrelaunchResult {
    pub freed_bytes: u64,
    pub files_deleted: u64,
    pub failed: u64,
    pub errors: Vec<String>,
}

/// Folder yang boleh dibersihkan sebelum peluncuran — HANYA folder log/temp
/// ini. TIDAK PERNAH Versions/Downloads/ClientSettings/config/binari.
fn prelaunch_targets() -> Vec<PathBuf> {
    let local = crate::paths::local_app_data();
    let temp = crate::paths::temp_dir();
    vec![
        local.join("Roblox").join("logs"),
        local.join("Bloxstrap").join("Logs"),
        local.join("Corestrap").join("Logs"),
        temp.join("Roblox"),
        temp.join("Corestrap"),
    ]
}

fn push_error(errors: &mut Vec<String>, msg: String) {
    if errors.len() < 50 {
        errors.push(msg);
    }
}

/// Total ukuran file di bawah `root` (walk sederhana, symlink dilewati).
fn dir_size_simple(root: &Path) -> u64 {
    let mut total: u64 = 0;
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let Ok(md) = entry.metadata() else {
                continue;
            };
            if md.file_type().is_symlink() {
                continue; // never follow symlinks/reparse points
            }
            if md.is_dir() {
                stack.push(entry.path());
            } else {
                total = total.saturating_add(md.len());
            }
        }
    }
    total
}

/// Hapus file per file secara rekursif di dalam `root` (folder root
/// dipertahankan; subfolder kosong ikut dibersihkan). Mengembalikan
/// (file terhapus, gagal). Error per file dikumpulkan (maks 50),
/// tidak abort total.
fn delete_contents_prelaunch(root: &Path, errors: &mut Vec<String>) -> (u64, u64) {
    let mut deleted_files: u64 = 0;
    let mut failed: u64 = 0;
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        dirs.push(dir.clone());
        let rd = match std::fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(e) => {
                failed += 1;
                push_error(errors, format!("Tidak bisa membaca {}: {e}", dir.display()));
                continue;
            }
        };
        for entry in rd.flatten() {
            let path = entry.path();
            let Ok(md) = entry.metadata() else {
                continue;
            };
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
                        push_error(errors, format!("{}: {e}", path.display()));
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

/// Implementasi pembersihan prelaunch. Setiap target divalidasi:
/// di-canonicalize dan wajib berada di dalam %LOCALAPPDATA% kanonik;
/// target yang tidak lolos validasi dilewati dan dicatat sebagai error.
pub fn clean_prelaunch_inner() -> Result<PrelaunchResult, String> {
    // Never wipe logs/temp of a Roblox instance that is already running:
    // its open log files and watcher would be disturbed for no benefit.
    if roblox_running() {
        return Ok(PrelaunchResult {
            freed_bytes: 0,
            files_deleted: 0,
            failed: 0,
            errors: Vec::new(),
        });
    }
    let mut result = PrelaunchResult {
        freed_bytes: 0,
        files_deleted: 0,
        failed: 0,
        errors: Vec::new(),
    };

    let local = crate::paths::local_app_data();
    let allowed_root =
        std::fs::canonicalize(&local).unwrap_or_else(|_| crate::paths::local_app_data());
    // %TEMP% can legally live outside %LOCALAPPDATA%; allow it as a
    // second root so the temp targets are not always blocked there.
    let allowed_temp =
        std::fs::canonicalize(crate::paths::temp_dir()).unwrap_or_else(|_| crate::paths::temp_dir());

    for target in prelaunch_targets() {
        if !target.is_dir() {
            continue;
        }
        // Jangan ikuti symlink/reparse pada folder root target itu sendiri.
        match std::fs::symlink_metadata(&target) {
            Ok(md) if md.file_type().is_symlink() => {
                result.failed += 1;
                push_error(
                    &mut result.errors,
                    format!("Target symlink dilewati: {}", target.display()),
                );
                continue;
            }
            Ok(_) => {}
            Err(e) => {
                result.failed += 1;
                push_error(&mut result.errors, format!("{}: {e}", target.display()));
                continue;
            }
        }
        let canon = match std::fs::canonicalize(&target) {
            Ok(c) => c,
            Err(e) => {
                result.failed += 1;
                push_error(&mut result.errors, format!("{}: {e}", target.display()));
                continue;
            }
        };
        if canon == allowed_root
            || (!canon.starts_with(&allowed_root) && !canon.starts_with(&allowed_temp))
        {
            result.failed += 1;
            push_error(
                &mut result.errors,
                format!("Path diblokir demi keamanan: {}", canon.display()),
            );
            continue;
        }
        let before = dir_size_simple(&target);
        let (deleted, failed) = delete_contents_prelaunch(&target, &mut result.errors);
        let after = dir_size_simple(&target);
        result.freed_bytes = result
            .freed_bytes
            .saturating_add(before.saturating_sub(after));
        result.files_deleted = result.files_deleted.saturating_add(deleted);
        result.failed = result.failed.saturating_add(failed);
    }
    Ok(result)
}

#[tauri::command]
pub fn clean_prelaunch() -> Result<PrelaunchResult, String> {
    clean_prelaunch_inner()
}
