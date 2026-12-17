//! GitHub-release update check.
//!
//! ObsiLite ships as a portable exe downloaded from GitHub Releases, so
//! there is no installer/updater bundle to self-replace with. Instead
//! the app checks the public "latest release" once per launch (cached
//! in-memory for an hour) and, when a newer version exists, notifies
//! the user with a banner linking to the release download. Nothing is
//! downloaded or executed automatically.

use serde::{Deserialize, Serialize};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::commands::OkResult;
use crate::models::APP_VERSION;

const REPO: &str = "dilosmack/obsilite";
const LATEST_URL: &str = "https://api.github.com/repos/dilosmack/obsilite/releases/latest";
const RELEASES_PREFIX: &str = "https://github.com/dilosmack/obsilite/releases/";
const CACHE_TTL: Duration = Duration::from_secs(3600);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub update_available: bool,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub release_name: Option<String>,
    pub release_url: Option<String>,
    pub download_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    html_url: String,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

/// "v0.11.7" -> [0, 11, 7]; suffixes after the digits of a component
/// ("0.12.0-beta") are ignored, missing components count as 0.
fn parse_version(v: &str) -> Vec<u64> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    v.split('.')
        .map(|part| {
            let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
            digits.parse().unwrap_or(0)
        })
        .collect()
}

fn is_newer(latest: &str, current: &str) -> bool {
    let l = parse_version(latest);
    let c = parse_version(current);
    for i in 0..l.len().max(c.len()) {
        let lv = l.get(i).copied().unwrap_or(0);
        let cv = c.get(i).copied().unwrap_or(0);
        match lv.cmp(&cv) {
            std::cmp::Ordering::Greater => return true,
            std::cmp::Ordering::Less => return false,
            std::cmp::Ordering::Equal => {}
        }
    }
    false
}

fn clean_version(tag: &str) -> String {
    tag.trim().trim_start_matches(['v', 'V']).to_string()
}

fn fetch_latest() -> Result<UpdateInfo, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(10))
        .user_agent(&format!("ObsiLite/{APP_VERSION} (+https://github.com/{REPO})"))
        .build();
    let body = agent
        .get(LATEST_URL)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Gagal memeriksa update: {e}"))?
        .into_string()
        .map_err(|e| format!("Gagal membaca respons GitHub: {e}"))?;
    let rel: GhRelease =
        serde_json::from_str(&body).map_err(|e| format!("Respons GitHub tidak valid: {e}"))?;

    let latest = clean_version(&rel.tag_name);
    let expected_asset = format!("ObsiLite-v{latest}.exe");
    let download_url = rel
        .assets
        .iter()
        .find(|a| a.name == expected_asset)
        .or_else(|| rel.assets.iter().find(|a| a.name.ends_with(".exe")))
        .map(|a| a.browser_download_url.clone());

    Ok(UpdateInfo {
        update_available: is_newer(&latest, APP_VERSION),
        current_version: APP_VERSION.to_string(),
        latest_version: Some(latest),
        release_name: rel.name,
        release_url: Some(rel.html_url),
        download_url,
    })
}

fn cache() -> &'static Mutex<Option<(Instant, UpdateInfo)>> {
    static CACHE: OnceLock<Mutex<Option<(Instant, UpdateInfo)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

/// Check GitHub for a newer release. Results are cached in-memory for
/// an hour unless `force` is set (manual "Cek update" button).
#[tauri::command]
pub async fn check_update(force: Option<bool>) -> Result<UpdateInfo, String> {
    if !force.unwrap_or(false) {
        let hit = cache()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some((at, info)) = hit {
            if at.elapsed() < CACHE_TTL {
                return Ok(info);
            }
        }
    }
    let info = tauri::async_runtime::spawn_blocking(fetch_latest)
        .await
        .map_err(|e| e.to_string())??;
    *cache().lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), info.clone()));
    Ok(info)
}

/// Open the release download page/asset in the user's browser. Only
/// URLs under this repo's GitHub releases are accepted, so a stray
/// frontend value can never turn this into a general URL opener.
#[tauri::command]
pub fn open_update_download(url: String) -> Result<OkResult, String> {
    if !url.starts_with(RELEASES_PREFIX) {
        return Err("URL download tidak valid.".to_string());
    }
    crate::commands::open_url(&url)?;
    Ok(OkResult { ok: true })
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn newer_patch_release_is_detected() {
        assert!(is_newer("v0.11.7", "0.11.6"));
    }

    #[test]
    fn equal_version_is_not_newer() {
        assert!(!is_newer("v0.11.6", "0.11.6"));
        assert!(!is_newer("0.11.6", "v0.11.6"));
    }

    #[test]
    fn older_version_is_not_newer() {
        assert!(!is_newer("v0.11.5", "0.11.6"));
        assert!(!is_newer("v0.10.9", "0.11.0"));
    }

    #[test]
    fn missing_components_count_as_zero() {
        assert!(is_newer("v1.0", "0.11.6"));
        assert!(!is_newer("v0.11", "0.11.0"));
    }

    #[test]
    fn prerelease_suffix_digits_still_compare() {
        assert!(is_newer("v0.12.0-beta", "0.11.6"));
        assert!(!is_newer("v0.11.6-rc1", "0.11.6"));
    }
}
