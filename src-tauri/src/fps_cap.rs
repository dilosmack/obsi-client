use serde::Serialize;
use std::io::Write;
use std::path::{Path, PathBuf};

const SETTINGS_FILE: &str = "GlobalBasicSettings_13.xml";
const BACKUP_FILE: &str = "GlobalBasicSettings_13.xml.obsi-backup";
const TMP_FILE: &str = "GlobalBasicSettings_13.xml.obsi-tmp";
const BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];
const ALLOWED_CAPS: [u32; 4] = [60, 120, 144, 240];

/// Current state of Roblox's `FramerateCap` in GlobalBasicSettings_13.xml.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FpsCapStatus {
    pub fps: Option<u32>,
    pub exists: bool,
    pub backup_exists: bool,
}

fn settings_path() -> PathBuf {
    crate::paths::roblox_dir().join(SETTINGS_FILE)
}

fn backup_path() -> PathBuf {
    crate::paths::roblox_dir().join(BACKUP_FILE)
}

fn tmp_path() -> PathBuf {
    crate::paths::roblox_dir().join(TMP_FILE)
}

// ---------------------------------------------------------------------------
// Directed (non-reserializing) replacement on the XML text.
// Only the text between the opening tag's `>` and the `<` of `</int>` is
// touched; every other byte (CRLF, other attributes/nodes, their order)
// is preserved exactly.
// ---------------------------------------------------------------------------

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    if haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Byte range `(start, end)` of the FramerateCap value text: just after the
/// `>` closing the `<int ...>` opening tag, up to the `<` of `</int>`.
fn find_value_range(xml: &str) -> Option<(usize, usize)> {
    let bytes = xml.as_bytes();
    let mut search_from = 0usize;
    while search_from < bytes.len() {
        let Some(rel) = find_subslice(&bytes[search_from..], b"name") else {
            break;
        };
        let name_idx = search_from + rel;
        search_from = name_idx + 4;

        // Must be an attribute name, not e.g. the tail of `filename=`.
        if name_idx > 0 && !bytes[name_idx - 1].is_ascii_whitespace() {
            continue;
        }
        let mut i = name_idx + 4;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'"' {
            continue;
        }
        i += 1;
        if !bytes[i..].starts_with(b"FramerateCap\"") {
            continue;
        }

        // Walk back to the `<int` opening tag containing this attribute:
        // it must not have been closed (`>`) before `name`.
        let Some(open_start) = xml[..name_idx].rfind("<int") else {
            continue;
        };
        if xml[open_start..name_idx].contains('>') {
            continue;
        }
        let after_int = open_start + 4;
        if after_int >= bytes.len() {
            continue;
        }
        let next = bytes[after_int];
        if !next.is_ascii_whitespace() && next != b'>' {
            continue;
        }

        // Forward to the `>` closing the opening tag (quote-aware: a `>`
        // inside a quoted attribute value must not close the tag).
        let mut gt_idx: Option<usize> = None;
        let mut in_sq = false;
        let mut in_dq = false;
        for idx in name_idx..bytes.len() {
            match bytes[idx] {
                b'\'' if !in_dq => in_sq = !in_sq,
                b'"' if !in_sq => in_dq = !in_dq,
                b'>' if !in_sq && !in_dq => {
                    gt_idx = Some(idx);
                    break;
                }
                _ => {}
            }
        }
        let Some(gt_idx) = gt_idx else {
            continue;
        };
        if gt_idx > open_start && bytes[gt_idx - 1] == b'/' {
            // Self-closing `<int .../>` carries no value text to replace.
            continue;
        }
        let content_start = gt_idx + 1;
        let Some(close_rel) = xml[content_start..].find("</int>") else {
            continue;
        };
        return Some((content_start, content_start + close_rel));
    }
    None
}

fn extract_fps(xml: &str) -> Option<u32> {
    let (start, end) = find_value_range(xml)?;
    xml.get(start..end)?.trim().parse::<u32>().ok()
}

fn replace_fps(xml: &str, fps: u32) -> Result<String, String> {
    let (start, end) = find_value_range(xml).ok_or_else(|| {
        "Tag FramerateCap tidak ditemukan pada GlobalBasicSettings_13.xml; file tidak diubah."
            .to_string()
    })?;
    let mut out = String::with_capacity(xml.len() + 4);
    out.push_str(&xml[..start]);
    out.push_str(&fps.to_string());
    out.push_str(&xml[end..]);
    Ok(out)
}

// ---------------------------------------------------------------------------
// BOM handling: remember whether the file started with a UTF-8 BOM and
// write it back exactly as it was.
// ---------------------------------------------------------------------------

fn split_bom(bytes: &[u8]) -> (bool, &[u8]) {
    if bytes.starts_with(&BOM) {
        (true, &bytes[BOM.len()..])
    } else {
        (false, bytes)
    }
}

fn decode_xml(bytes: &[u8]) -> Result<(bool, String), String> {
    let (has_bom, body) = split_bom(bytes);
    let text = String::from_utf8(body.to_vec()).map_err(|e| {
        format!("File GlobalBasicSettings_13.xml tidak dapat dibaca sebagai teks UTF-8 yang valid: {e}")
    })?;
    Ok((has_bom, text))
}

fn encode_xml(has_bom: bool, text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() + if has_bom { BOM.len() } else { 0 });
    if has_bom {
        out.extend_from_slice(&BOM);
    }
    out.extend_from_slice(text.as_bytes());
    out
}

// ---------------------------------------------------------------------------
// Filesystem helpers
// ---------------------------------------------------------------------------

fn is_permission_or_lock_error(e: &std::io::Error) -> bool {
    // Windows: 5 = ERROR_ACCESS_DENIED, 32 = ERROR_SHARING_VIOLATION,
    // 33 = ERROR_LOCK_VIOLATION.
    matches!(e.kind(), std::io::ErrorKind::PermissionDenied)
        || matches!(e.raw_os_error(), Some(5 | 32 | 33))
}

fn map_io_error(context: &str, e: &std::io::Error) -> String {
    if is_permission_or_lock_error(e) {
        format!(
            "{context}: file mungkin dikunci Roblox atau izin ditolak — tutup Roblox terlebih dahulu, lalu coba lagi. ({e})"
        )
    } else {
        format!("{context}: {e}")
    }
}

fn read_settings_bytes() -> Result<Vec<u8>, String> {
    std::fs::read(settings_path()).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            format!(
                "File {SETTINGS_FILE} tidak ditemukan di folder Roblox — jalankan Roblox sekali agar file dibuat, lalu coba lagi."
            )
        } else {
            map_io_error(&format!("Gagal membaca {SETTINGS_FILE}"), &e)
        }
    })
}

/// Create the one permanent backup of the original file (exact bytes),
/// only if it does not exist yet. Never overwrites an existing backup.
fn ensure_backup(original: &[u8]) -> Result<(), String> {
    let backup = backup_path();
    if backup.exists() {
        return Ok(());
    }
    // Write to a temp sibling + fsync first, then rename into place, so
    // an interrupted backup can never leave a partial file behind that
    // would later be mistaken for the valid permanent backup.
    let tmp = crate::paths::roblox_dir().join("GlobalBasicSettings_13.xml.obsi-backup.tmp");
    let write_res: Result<(), std::io::Error> = (|| {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp)?;
        file.write_all(original)?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = std::fs::remove_file(&tmp);
        return Err(map_io_error(
            &format!("Gagal menulis backup {BACKUP_FILE}"),
            &e,
        ));
    }
    if backup.exists() {
        let _ = std::fs::remove_file(&tmp);
        return Ok(());
    }
    // On failure the tmp file is kept: it holds the only copy of the
    // original bytes and can be recovered manually.
    crate::commands::replace_file(&tmp, &backup).map_err(|e| {
        map_io_error(&format!("Gagal membuat backup {BACKUP_FILE}"), &e)
    })
}

/// Atomic replace: write `<file>.obsi-tmp` in the same folder, remove the
/// destination (Windows), then rename. The tmp file is always cleaned up
/// on error paths.
fn atomic_write(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = tmp_path();
    {
        let write_res: Result<(), std::io::Error> = (|| {
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&tmp)?;
            file.write_all(bytes)?;
            file.sync_all()?;
            Ok(())
        })();
        if let Err(e) = write_res {
            let msg = map_io_error(&format!("Gagal menulis file sementara {TMP_FILE}"), &e);
            let _ = std::fs::remove_file(&tmp);
            return Err(msg);
        }
    }
    // Replace without pre-deleting the destination; on failure the tmp
    // file is deliberately kept (it holds the only copy of the new data).
    crate::commands::replace_file(&tmp, target)
        .map_err(|e| map_io_error(&format!("Gagal menyimpan {SETTINGS_FILE}"), &e))
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Never errors and never panics: a missing file yields
/// `exists=false, fps=None`; unreadable XML yields `fps=None`.
pub fn status() -> FpsCapStatus {
    let target = settings_path();
    let exists = target.exists();
    let backup_exists = backup_path().exists();
    let fps = if exists {
        std::fs::read(&target)
            .ok()
            .and_then(|bytes| decode_xml(&bytes).ok())
            .and_then(|(_, text)| extract_fps(&text))
    } else {
        None
    };
    FpsCapStatus {
        fps,
        exists,
        backup_exists,
    }
}

fn ensure_not_running() -> Result<(), String> {
    if crate::session::roblox_running() {
        return Err(
            "Roblox sedang berjalan — tutup Roblox terlebih dahulu sebelum mengubah FramerateCap (perubahan saat berjalan akan ditimpa Roblox saat keluar)."
                .to_string(),
        );
    }
    Ok(())
}

pub fn set_cap(fps: u32) -> Result<FpsCapStatus, String> {
    set_cap_inner(fps, true)
}

fn set_cap_inner(fps: u32, create_backup: bool) -> Result<FpsCapStatus, String> {
    if !ALLOWED_CAPS.contains(&fps) {
        return Err(format!(
            "Nilai FramerateCap {fps} tidak didukung. Nilai yang diterima: 60, 120, 144, 240."
        ));
    }
    ensure_not_running()?;
    let original = read_settings_bytes()?;
    let (has_bom, text) = decode_xml(&original)?;
    // Validates the tag exists before anything is written (or backed up).
    let new_text = replace_fps(&text, fps)?;
    if create_backup {
        ensure_backup(&original)?;
    }
    atomic_write(&settings_path(), &encode_xml(has_bom, &new_text))?;
    Ok(status())
}

pub fn reset_cap() -> Result<FpsCapStatus, String> {
    ensure_not_running()?;
    let backup = backup_path();
    if backup.exists() {
        // Restore the permanent backup byte-for-byte, but only after
        // validating it is a non-empty, decodable settings file that
        // actually contains a FramerateCap value.
        let bytes = std::fs::read(&backup).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "File backup GlobalBasicSettings_13.xml.obsi-backup tidak ditemukan.".to_string()
            } else {
                map_io_error("Gagal membaca backup GlobalBasicSettings_13.xml.obsi-backup", &e)
            }
        })?;
        if bytes.is_empty() {
            return Err(
                "File backup Obsi Client kosong/rusak dan tidak dapat dipulihkan — hapus file .obsi-backup bila ingin membuat backup baru."
                    .to_string(),
            );
        }
        let (_has_bom, backup_text) = decode_xml(&bytes)?;
        if extract_fps(&backup_text).is_none() {
            return Err(
                "File backup Obsi Client tidak valid (tag FramerateCap tidak ditemukan) dan tidak akan dipulihkan — hapus file .obsi-backup bila ingin membuat backup baru."
                    .to_string(),
            );
        }
        atomic_write(&settings_path(), &bytes)?;
        return Ok(status());
    }
    // No backup to restore: fall back to the default cap WITHOUT taking
    // a backup of the current value (that would make a second Reset
    // silently undo this one).
    set_cap_inner(60, false)
}

// ---------------------------------------------------------------------------
// Tauri commands (registered by lib.rs's invoke handler)
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn get_fps_cap() -> FpsCapStatus {
    status()
}

#[tauri::command]
pub fn set_fps_cap(fps: u32) -> Result<FpsCapStatus, String> {
    set_cap(fps)
}

#[tauri::command]
pub fn reset_fps_cap() -> Result<FpsCapStatus, String> {
    reset_cap()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Several other nodes around FramerateCap, CRLF line endings included,
    // to prove nothing outside the value text is disturbed.
    const SAMPLE: &str = "<roblox xmlns:xmime=\"http://www.w3.org/2005/05/xmlmime\" version=\"4\">\r\n\
        \t<External>null</External>\r\n\
        \t<Item class=\"UserGameSettings\" referent=\"RBXC8DBFCF2A12A4FCD86C7596602A83331\">\r\n\
        \t\t<Properties>\r\n\
        \t\t\t<bool name=\"Fullscreen\">false</bool>\r\n\
        \t\t\t<int name=\"GraphicsQualityLevel\">60</int>\r\n\
        \t\t\t<int name=\"FramerateCap\">60</int>\r\n\
        \t\t\t<string name=\"ChatTranslationLocale\">en_us</string>\r\n\
        \t\t\t<float name=\"MasterVolume\">1</float>\r\n\
        \t\t</Properties>\r\n\
        \t</Item>\r\n\
        </roblox>\r\n";

    #[test]
    fn extract_reads_framerate_cap_value() {
        assert_eq!(extract_fps(SAMPLE), Some(60));
    }

    #[test]
    fn extract_trims_whitespace_around_value() {
        let xml = "<roblox><Properties><int name=\"FramerateCap\"> 120\r\n</int></Properties></roblox>";
        assert_eq!(extract_fps(xml), Some(120));
    }

    #[test]
    fn extract_returns_none_for_non_numeric_value() {
        let xml = "<roblox><Properties><int name=\"FramerateCap\">abc</int></Properties></roblox>";
        assert_eq!(extract_fps(xml), None);
    }

    #[test]
    fn replace_changes_only_the_framerate_cap_text() {
        let replaced = replace_fps(SAMPLE, 144).expect("tag ada");
        let expected = SAMPLE.replacen(
            "<int name=\"FramerateCap\">60</int>",
            "<int name=\"FramerateCap\">144</int>",
            1,
        );
        assert_eq!(replaced, expected);
        // The other int node also holding 60 must stay untouched.
        assert!(replaced.contains("<int name=\"GraphicsQualityLevel\">60</int>"));
        assert!(replaced.contains("<bool name=\"Fullscreen\">false</bool>"));
        assert!(replaced.contains("<string name=\"ChatTranslationLocale\">en_us</string>"));
        assert_eq!(replaced.matches("\r\n").count(), SAMPLE.matches("\r\n").count());
    }

    #[test]
    fn replace_tolerates_spaces_around_equals_and_extra_attributes() {
        let xml = "<roblox><Properties><int name\t = \t\"FramerateCap\" other=\"x\">60</int></Properties></roblox>";
        assert_eq!(extract_fps(xml), Some(60));
        let replaced = replace_fps(xml, 240).expect("tag ada");
        assert_eq!(
            replaced,
            "<roblox><Properties><int name\t = \t\"FramerateCap\" other=\"x\">240</int></Properties></roblox>"
        );
    }

    #[test]
    fn replace_preserves_leading_bom_character() {
        let xml = format!("\u{FEFF}{SAMPLE}");
        let replaced = replace_fps(&xml, 120).expect("tag ada");
        assert!(replaced.starts_with('\u{FEFF}'));
        assert_eq!(extract_fps(&replaced), Some(120));
        let expected = format!(
            "\u{FEFF}{}",
            SAMPLE.replacen("name=\"FramerateCap\">60<", "name=\"FramerateCap\">120<", 1)
        );
        assert_eq!(replaced, expected);
    }

    #[test]
    fn bom_bytes_roundtrip_through_decode_and_encode() {
        let mut with_bom = BOM.to_vec();
        with_bom.extend_from_slice(SAMPLE.as_bytes());
        let (has_bom, text) = decode_xml(&with_bom).expect("utf8 valid");
        assert!(has_bom);
        assert_eq!(text, SAMPLE);
        assert_eq!(encode_xml(has_bom, &text), with_bom);

        let (has_bom, text) = decode_xml(SAMPLE.as_bytes()).expect("utf8 valid");
        assert!(!has_bom);
        assert_eq!(encode_xml(has_bom, &text), SAMPLE.as_bytes());
    }

    #[test]
    fn missing_tag_extracts_none_and_replace_errors_without_touching_input() {
        let xml = "<roblox><Properties><int name=\"GraphicsQualityLevel\">5</int></Properties></roblox>";
        assert_eq!(extract_fps(xml), None);
        let err = replace_fps(xml, 120).expect_err("tag tidak ada harus Err");
        assert!(err.starts_with("Tag FramerateCap tidak ditemukan"), "err: {err}");
    }
}
