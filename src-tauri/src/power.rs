use serde::Serialize;
use std::sync::{Mutex, OnceLock};

/// GUID skema daya "High Performance" standar bawaan Windows.
///
/// Dipakai hanya sebagai fallback prioritas terakhir (lihat
/// `resolve_target_guid`): mesin OEM/tweak tidak selalu memiliki skema
/// standar ini di `powercfg /list` — terbukti di mesin target, GUID
/// standar 8c5e7fda-... dan GUID Ultimate standar e9a42b02-... sama-sama
/// tidak ada di daftar, yang ada hanya GUID Ultimate nonstandar
/// (867b..b51d..d0b7...) — sehingga GUID target sesi harus dicari secara
/// dinamis berdasarkan nama skema terlebih dahulu.
pub const HIGH_PERFORMANCE_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
/// GUID standar "Ultimate Performance" (juga selalu kelas performa).
pub const STANDARD_ULTIMATE_GUID: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerStatus {
    pub current_guid: String,
    pub current_name: String,
    pub saved_original_guid: Option<String>,
    pub is_high_performance: bool,
}

/// GUID skema asli pengguna, disimpan saat sesi dimulai agar bisa
/// dipulihkan saat sesi berakhir.
static SAVED: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn saved_slot() -> &'static Mutex<Option<String>> {
    SAVED.get_or_init(|| Mutex::new(None))
}

fn saved_clone() -> Option<String> {
    match saved_slot().lock() {
        Ok(g) => g.clone(),
        Err(p) => p.into_inner().clone(),
    }
}

fn saved_take() -> Option<String> {
    match saved_slot().lock() {
        Ok(mut g) => g.take(),
        Err(p) => p.into_inner().take(),
    }
}

fn saved_set(guid: &str) {
    match saved_slot().lock() {
        Ok(mut g) => *g = Some(guid.to_string()),
        Err(p) => *p.into_inner() = Some(guid.to_string()),
    }
}

/// Persisted copy of the original GUID so a crashed/killed launcher does
/// not poison the next session into treating our own switched plan as
/// the user's original plan.
fn persisted_path() -> std::path::PathBuf {
    crate::paths::app_data_dir().join("power-session.json")
}

fn persist_saved(guid: &str) {
    let path = persisted_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(
        &path,
        format!("{{\"originalGuid\":\"{guid}\"}}\n"),
    );
}

fn clear_persisted() {
    let _ = std::fs::remove_file(persisted_path());
}

fn load_persisted() -> Option<String> {
    let text = std::fs::read_to_string(persisted_path()).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let raw = v.get("originalGuid")?.as_str()?;
    let (_s, _e, guid) = find_guid(raw)?;
    Some(guid)
}

/// Startup recovery: if a previous launcher process died while a
/// performance plan was active, restore the original plan now and drop
/// the persisted marker. Best effort, never panics.
pub fn recover_on_startup() {
    let Some(original) = load_persisted() else {
        return;
    };
    match active_scheme() {
        Ok((current, name)) => {
            if current.eq_ignore_ascii_case(&original) {
                saved_set(&original);
                clear_persisted();
            } else if is_performance_name(&name) {
                if set_scheme(&original).is_ok() {
                    saved_set(&original);
                    clear_persisted();
                }
            }
            // Manual change by the user since: leave it (and the marker
            // cleanup happens on the next end_session/begin_session).
        }
        Err(_) => {}
    }
}

/// Menjalankan `powercfg` tanpa membuka jendela konsol (Windows saja).
fn run_powercfg(args: &[&str]) -> Result<std::process::Output, String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("powercfg")
            .args(args)
            .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
            .output()
            .map_err(|e| format!("Gagal menjalankan powercfg: {e}"))
    }
    #[cfg(not(windows))]
    {
        let _ = args;
        Err("Manajemen skema daya hanya Windows.".to_string())
    }
}

fn output_text(out: &std::process::Output) -> String {
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    let err_text = String::from_utf8_lossy(&out.stderr);
    if !err_text.trim().is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&err_text);
    }
    text.trim().to_string()
}

/// Cek apakah `start` memulai pola GUID 8-4-4-4-12 hex; bila cocok,
/// kembalikan indeks akhir (eksklusif) GUID.
fn guid_end_at(bytes: &[u8], start: usize) -> Option<usize> {
    const SEGMENTS: [usize; 5] = [8, 4, 4, 4, 12];
    let mut pos = start;
    for (i, seg) in SEGMENTS.iter().enumerate() {
        if pos + seg > bytes.len() {
            return None;
        }
        if !bytes[pos..pos + seg].iter().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        pos += seg;
        if i + 1 < SEGMENTS.len() {
            if pos >= bytes.len() || bytes[pos] != b'-' {
                return None;
            }
            pos += 1;
        }
    }
    // Jangan cocokkan potongan dari token hex yang lebih panjang.
    if start > 0 {
        let prev = bytes[start - 1];
        if prev.is_ascii_hexdigit() || prev == b'-' {
            return None;
        }
    }
    if pos < bytes.len() {
        let next = bytes[pos];
        if next.is_ascii_hexdigit() || next == b'-' {
            return None;
        }
    }
    Some(pos)
}

/// Cari GUID pertama pada `text`; kembalikan (awal, akhir, GUID huruf kecil).
fn find_guid(text: &str) -> Option<(usize, usize, String)> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if let Some(end) = guid_end_at(bytes, i) {
            return Some((i, end, text[i..end].to_ascii_lowercase()));
        }
        i += 1;
    }
    None
}

/// Ekstrak nama skema di dalam tanda kurung setelah GUID pada
/// `text[guid_end..]` (nama boleh berisi spasi).
fn scheme_name_after(text: &str, guid_end: usize) -> Option<String> {
    let rest = text.get(guid_end..)?;
    let open = rest.find('(')?;
    let after_open = &rest[open + 1..];
    let close = after_open.find(')')?;
    Some(after_open[..close].trim().to_string())
}

/// True bila nama skema aktif menunjukkan kelas performa tinggi, yaitu
/// mengandung "high performance" atau "ultimate" (case-insensitive).
/// Sengaja berbasis nama, bukan GUID konstanta: mesin OEM/tweak memakai
/// GUID nonstandar untuk skema semacam itu.
fn is_performance_name(name: &str) -> bool {
    let n = name.to_lowercase();
    n.contains("high performance") || n.contains("ultimate")
}

/// Skema daya aktif saat ini: ("guid", "nama skema").
pub fn active_scheme() -> Result<(String, String), String> {
    let out = run_powercfg(&["/getactivescheme"])?;
    let text = output_text(&out);
    if !out.status.success() {
        let code = out
            .status
            .code()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "?".to_string());
        return Err(if text.is_empty() {
            format!("powercfg /getactivescheme gagal (exit {code}).")
        } else {
            format!("powercfg /getactivescheme gagal (exit {code}): {text}")
        });
    }
    let (_start, end, guid) = find_guid(&text).ok_or_else(|| {
        format!("Output powercfg tidak dikenal (GUID tidak ditemukan): {text}")
    })?;
    let name = scheme_name_after(&text, end)
        .filter(|n| !n.is_empty())
        .ok_or_else(|| {
            format!(
                "Nama skema daya tidak ditemukan pada output powercfg untuk GUID {guid}: {text}"
            )
        })?;
    Ok((guid, name))
}

/// Aktifkan skema daya berdasarkan GUID.
pub fn set_scheme(guid: &str) -> Result<(), String> {
    let out = run_powercfg(&["/setactive", guid])?;
    if out.status.success() {
        return Ok(());
    }
    let text = output_text(&out);
    let code = out
        .status
        .code()
        .map(|c| c.to_string())
        .unwrap_or_else(|| "?".to_string());
    Err(if text.is_empty() {
        format!("powercfg /setactive {guid} gagal (exit {code}).")
    } else {
        format!("powercfg /setactive {guid} gagal (exit {code}): {text}")
    })
}

/// Tentukan GUID target sesi dari output `powercfg /list`.
///
/// Resolusi dinamis diperlukan karena GUID standar tidak selalu ada di
/// mesin OEM/tweak. Prioritas:
/// 1. Skema bernama persis "High Performance" (GUID apa pun dari daftar).
/// 2. Skema bernama "Ultimate Performance" — utamakan GUID yang BUKAN
///    GUID aktif saat ini bila ada pilihan lain; bila hanya ada satu
///    (yang aktif itu), pakai itu.
/// 3. GUID standar `HIGH_PERFORMANCE_GUID` (tetap dicoba sebagai
///    fallback terakhir).
pub fn resolve_target_guid() -> Option<String> {
    let active_guid = active_scheme().map(|(g, _)| g).unwrap_or_default();
    let entries: Vec<(String, String)> = match run_powercfg(&["/list"]) {
        Ok(out) if out.status.success() => output_text(&out)
            .lines()
            .filter_map(|line| {
                let (_start, end, guid) = find_guid(line)?;
                let name = scheme_name_after(line, end)?;
                Some((guid, name))
            })
            .collect(),
        _ => Vec::new(),
    };

    // Prioritas 1: nama persis "High Performance".
    if let Some((guid, _)) = entries
        .iter()
        .find(|(_, n)| n.trim().eq_ignore_ascii_case("High Performance"))
    {
        return Some(guid.clone());
    }

    // Prioritas 1b: GUID standar dikenal selalu kelas performa,
    // walau nama skemanya terlokalisasi ke bahasa lain.
    if let Some((guid, _)) = entries.iter().find(|(g, _)| {
        g.eq_ignore_ascii_case(HIGH_PERFORMANCE_GUID)
            || g.eq_ignore_ascii_case(STANDARD_ULTIMATE_GUID)
    }) {
        return Some(guid.clone());
    }

    // Prioritas 2: nama persis "Ultimate Performance".
    let ultimates: Vec<&(String, String)> = entries
        .iter()
        .filter(|(_, n)| n.trim().eq_ignore_ascii_case("Ultimate Performance"))
        .collect();
    if let Some((guid, _)) = ultimates
        .iter()
        .find(|(g, _)| !g.eq_ignore_ascii_case(&active_guid))
    {
        return Some(guid.clone());
    }
    if let Some((guid, _)) = ultimates.first() {
        return Some(guid.clone());
    }

    // Prioritas 3: GUID standar.
    Some(HIGH_PERFORMANCE_GUID.to_string())
}

/// Mulai sesi: tentukan target via `resolve_target_guid`, simpan skema
/// asli pengguna (bila belum tersimpan), lalu aktifkan target bila belum
/// aktif. Bila `setactive` gagal, GUID asli tetap tersimpan dan Err
/// berisi pesan powercfg dikembalikan.
pub fn begin_session() -> Result<PowerStatus, String> {
    let (guid, _name) = active_scheme()?;
    let target = resolve_target_guid().ok_or_else(|| {
        "Tidak ada skema daya High Performance atau Ultimate Performance yang tersedia di sistem."
            .to_string()
    })?;
    {
        let mut slot = match saved_slot().lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if slot.is_none() {
            *slot = Some(guid.clone());
            persist_saved(&guid);
        }
    }
    if !target.eq_ignore_ascii_case(&guid) {
        set_scheme(&target)?;
    }
    Ok(status())
}

/// Akhiri sesi: kembalikan skema daya ke GUID asli pengguna.
/// Best effort — semua error diabaikan, tidak pernah panic.
/// Saved state (memory + disk) is only cleared after a successful
/// restore; if the user manually changed the plan mid-session, that
/// choice is respected instead of being overwritten.
pub fn end_session() {
    let Some(original) = saved_clone() else {
        return;
    };
    match active_scheme() {
        Ok((current, _)) if current.eq_ignore_ascii_case(&original) => {
            saved_take();
            clear_persisted();
        }
        Ok((_current, name)) => {
            // If the active plan is still a performance-class plan, it
            // is almost certainly the one begin_session switched to:
            // restore the original. (Re-resolving the target here would
            // exclude the currently active GUID by construction and
            // misclassify our own switch as a manual change.)
            // A non-performance active plan means the user changed it
            // manually mid-session: respect that choice.
            if is_performance_name(&name) {
                if set_scheme(&original).is_ok() {
                    saved_take();
                    clear_persisted();
                }
                // Restore failed: keep saved state for retry/startup.
            } else {
                saved_take();
                clear_persisted();
            }
        }
        Err(_) => {
            if set_scheme(&original).is_ok() {
                saved_take();
                clear_persisted();
            }
        }
    }
}

/// Status skema daya saat ini. `is_high_performance` true bila nama
/// skema aktif mengandung "high performance" atau "ultimate"
/// (case-insensitive). Tidak pernah panic; bila query gagal, GUID dan
/// nama dikembalikan kosong.
pub fn status() -> PowerStatus {
    let saved = saved_clone();
    match active_scheme() {
        Ok((guid, name)) => {
            let is_high_performance = is_performance_name(&name);
            PowerStatus {
                current_guid: guid,
                current_name: name,
                saved_original_guid: saved,
                is_high_performance,
            }
        }
        Err(_) => PowerStatus {
            current_guid: String::new(),
            current_name: String::new(),
            saved_original_guid: saved,
            is_high_performance: false,
        },
    }
}

#[tauri::command]
pub fn get_power_status() -> PowerStatus {
    status()
}
