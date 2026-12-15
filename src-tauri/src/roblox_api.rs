//! Roblox public API lookups: game metadata, player counts and thumbnail art.
//! Results are cached in memory and returned to the frontend as data: URLs so
//! they work under the app CSP (img-src allows data:, not remote https).

use std::collections::HashMap;
use std::io::Read;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

const UA: &str = "ObsiClient/0.11";
const STATS_TTL: Duration = Duration::from_secs(300);
const IMAGE_TTL: Duration = Duration::from_secs(86_400);
const MAX_IMAGE_BYTES: u64 = 5 * 1024 * 1024;
const MAX_CACHE_ENTRIES: usize = 12;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameInfo {
    pub place_id: String,
    pub universe_id: u64,
    pub name: Option<String>,
    pub playing: Option<u64>,
    pub visits: Option<u64>,
    pub icon_data_url: Option<String>,
    pub banner_data_url: Option<String>,
}

#[derive(Clone)]
struct Cached {
    info: GameInfo,
    stats_at: Option<Instant>,
    images_at: Option<Instant>,
}

fn cache() -> &'static Mutex<HashMap<String, Cached>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Cached>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(5))
            .timeout_read(Duration::from_secs(10))
            .user_agent(UA)
            .build()
    })
}

fn get_json<T: for<'de> Deserialize<'de>>(url: &str) -> Result<T, String> {
    let body = agent()
        .get(url)
        .call()
        .map_err(|e| format!("Gagal menghubungi Roblox: {e}"))?
        .into_string()
        .map_err(|e| format!("Gagal membaca respons Roblox: {e}"))?;
    serde_json::from_str(&body).map_err(|e| format!("Respons Roblox tidak valid: {e}"))
}

fn get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    agent()
        .get(url)
        .call()
        .map_err(|e| e.to_string())?
        .into_reader()
        .take(MAX_IMAGE_BYTES)
        .read_to_end(&mut out)
        .map_err(|e| e.to_string())?;
    // take() silently truncates oversized bodies; a truncated image
    // would pass the header sniff in image_data_url but decode broken.
    if out.len() as u64 >= MAX_IMAGE_BYTES {
        return Err("Respons gambar melebihi batas ukuran.".to_string());
    }
    Ok(out)
}

#[derive(Deserialize)]
struct UniverseResp {
    #[serde(rename = "universeId")]
    universe_id: u64,
}

#[derive(Deserialize)]
struct GamesResp {
    data: Vec<GameDetails>,
}

#[derive(Deserialize)]
struct GameDetails {
    name: String,
    playing: u64,
    visits: u64,
}

#[derive(Deserialize)]
struct Thumb {
    #[serde(rename = "imageUrl")]
    image_url: Option<String>,
    state: Option<String>,
}

#[derive(Deserialize)]
struct ThumbResp {
    data: Vec<Thumb>,
}

#[derive(Deserialize)]
struct MultiThumb {
    thumbnails: Vec<Thumb>,
}

#[derive(Deserialize)]
struct MultiThumbResp {
    data: Vec<MultiThumb>,
}

fn ready_thumb(t: Thumb) -> Option<String> {
    match t.state.as_deref() {
        Some("Completed") | None => t.image_url,
        _ => None,
    }
}

/// Only fetch thumbnails from Roblox-operated HTTPS hosts. The URL comes
/// from an API response body, so a compromised/mitm'd response (or a
/// redirect to one) must never turn the launcher into an SSRF client
/// against localhost/LAN addresses.
fn is_allowed_image_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let host = authority.split(':').next().unwrap_or("").to_ascii_lowercase();
    host == "rbxcdn.com"
        || host.ends_with(".rbxcdn.com")
        || host == "roblox.com"
        || host.ends_with(".roblox.com")
}

fn image_data_url(url: &str) -> Option<String> {
    if !is_allowed_image_url(url) {
        return None;
    }
    let bytes = get_bytes(url).ok()?;
    let mime = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        "image/jpeg"
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else {
        return None;
    };
    Some(format!(
        "data:{mime};base64,{}",
        crate::commands::b64_encode(&bytes)
    ))
}

pub fn fetch_game_info(place_id: &str) -> Result<GameInfo, String> {
    let place_id = crate::commands::validate_place_id(place_id)?;

    let prev = {
        let c = cache().lock().unwrap_or_else(|e| e.into_inner());
        c.get(&place_id).cloned()
    };
    if let Some(hit) = &prev {
        let stats_ok = hit.stats_at.map(|t| t.elapsed() < STATS_TTL).unwrap_or(false);
        let images_ok = hit.images_at.map(|t| t.elapsed() < IMAGE_TTL).unwrap_or(false);
        if stats_ok && images_ok {
            return Ok(hit.info.clone());
        }
    }

    let universe: UniverseResp = get_json(&format!(
        "https://apis.roblox.com/universes/v1/places/{place_id}/universe"
    ))
    .map_err(|_| "PlaceId tidak ditemukan.".to_string())?;
    let universe_id = universe.universe_id;
    if universe_id == 0 {
        return Err("PlaceId tidak memiliki universe.".to_string());
    }

    let mut info = prev
        .as_ref()
        .map(|c| c.info.clone())
        .unwrap_or_else(|| GameInfo {
            place_id: place_id.clone(),
            universe_id,
            name: None,
            playing: None,
            visits: None,
            icon_data_url: None,
            banner_data_url: None,
        });
    info.universe_id = universe_id;

    let mut stats_at = prev.as_ref().and_then(|c| c.stats_at);
    let mut images_at = prev.as_ref().and_then(|c| c.images_at);

    if stats_at.map(|t| t.elapsed() >= STATS_TTL).unwrap_or(true) {
        if let Ok(resp) = get_json::<GamesResp>(&format!(
            "https://games.roblox.com/v1/games?universeIds={universe_id}"
        )) {
            if let Some(d) = resp.data.into_iter().next() {
                info.name = Some(d.name);
                info.playing = Some(d.playing);
                info.visits = Some(d.visits);
                stats_at = Some(Instant::now());
            }
        }
    }

    if images_at.map(|t| t.elapsed() >= IMAGE_TTL).unwrap_or(true) {
        if let Ok(resp) = get_json::<ThumbResp>(&format!(
            "https://thumbnails.roblox.com/v1/games/icons?universeIds={universe_id}&size=150x150&format=Png&isCircular=false"
        )) {
            if let Some(t) = resp.data.into_iter().next() {
                if let Some(data) = ready_thumb(t).and_then(|u| image_data_url(&u)) {
                    info.icon_data_url = Some(data);
                }
            }
        }
        if let Ok(resp) = get_json::<MultiThumbResp>(&format!(
            "https://thumbnails.roblox.com/v1/games/multiget/thumbnails?universeIds={universe_id}&size=384x216&format=Png&countPerUniverse=1"
        )) {
            if let Some(thumb) = resp
                .data
                .into_iter()
                .next()
                .and_then(|d| d.thumbnails.into_iter().next())
            {
                if let Some(data) = ready_thumb(thumb).and_then(|u| image_data_url(&u)) {
                    info.banner_data_url = Some(data);
                }
            }
        }
        // Wide thumbnails can 404 even when the icon endpoint works;
        // fall back to the square icon so cards still show real game
        // artwork instead of a broken/empty banner.
        if info.banner_data_url.is_none() {
            info.banner_data_url = info.icon_data_url.clone();
        }
        // Only start the image TTL once BOTH images are present, so a
        // missing image is retried on the next fetch instead of being
        // frozen as absent for a full day.
        if info.icon_data_url.is_some() && info.banner_data_url.is_some() {
            images_at = Some(Instant::now());
        }
    }

    {
        let mut c = cache().lock().unwrap_or_else(|e| e.into_inner());
        if c.len() >= MAX_CACHE_ENTRIES {
            c.clear();
        }
        c.insert(
            place_id,
            Cached {
                info: info.clone(),
                stats_at,
                images_at,
            },
        );
    }
    Ok(info)
}

#[tauri::command]
pub async fn get_game_info(place_id: String) -> Result<GameInfo, String> {
    tauri::async_runtime::spawn_blocking(move || fetch_game_info(&place_id))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::is_allowed_image_url;

    #[test]
    fn allows_roblox_cdn_thumbnail_hosts() {
        assert!(is_allowed_image_url(
            "https://tr.rbxcdn.com/180DAY-abc/GameImage.png"
        ));
        assert!(is_allowed_image_url(
            "https://images.rbxcdn.com:443/icon.png?x=1"
        ));
        assert!(is_allowed_image_url("https://www.roblox.com/thumb.png"));
    }

    #[test]
    fn rejects_non_roblox_or_unsafe_image_urls() {
        assert!(!is_allowed_image_url("http://tr.rbxcdn.com/x.png"));
        assert!(!is_allowed_image_url("https://evil-rbxcdn.com/x.png"));
        assert!(!is_allowed_image_url("https://rbxcdn.com.evil.com/x.png"));
        assert!(!is_allowed_image_url("https://user@tr.rbxcdn.com/x.png"));
        assert!(!is_allowed_image_url("https://127.0.0.1/admin"));
        assert!(!is_allowed_image_url("https://192.168.1.1/x.png"));
    }
}
