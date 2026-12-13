use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const USER_AGENT: &str = "ObsiClient/0.11.2 (+https://github.com/dil-ux/obsi-client)";
const CACHE_TTL_SECS: u64 = 3600;
const REQUEST_TIMEOUT_SECS: u64 = 8;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameMedia {
    pub place_id: String,
    pub universe_id: Option<String>,
    pub playing: Option<u64>,
    pub banner_url: Option<String>,
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CacheEntry {
    #[serde(default)]
    universe_id: Option<String>,
    #[serde(default)]
    playing: Option<u64>,
    #[serde(default)]
    banner_url: Option<String>,
    #[serde(default)]
    icon_url: Option<String>,
    #[serde(default)]
    fetched_at: u64,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn cache_path() -> PathBuf {
    crate::paths::app_data_dir().join("media-cache.json")
}

fn load_cache(path: &Path) -> BTreeMap<String, CacheEntry> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return BTreeMap::new();
    };
    let text = text.trim_start_matches('\u{feff}');
    serde_json::from_str::<BTreeMap<String, CacheEntry>>(text).unwrap_or_default()
}

fn save_cache(path: &Path, cache: &BTreeMap<String, CacheEntry>) {
    if let Some(dir) = path.parent() {
        if std::fs::create_dir_all(dir).is_err() {
            return;
        }
    }
    let Ok(text) = serde_json::to_string_pretty(cache) else {
        return;
    };
    let tmp = path.with_extension("json.tmp");
    {
        use std::io::Write as _;
        let Ok(mut f) = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp)
        else {
            return;
        };
        if f.write_all(text.as_bytes()).is_err() || f.sync_all().is_err() {
            let _ = std::fs::remove_file(&tmp);
            return;
        }
    }
    let _ = crate::commands::replace_file(&tmp, path);
}

fn cache_is_usable(entry: &CacheEntry, now: u64) -> bool {
    now.saturating_sub(entry.fetched_at) < CACHE_TTL_SECS
        && entry.universe_id.as_deref().is_some_and(|s| !s.is_empty())
        && entry.playing.is_some()
        && entry.banner_url.as_deref().is_some_and(|s| !s.is_empty())
        && entry.icon_url.as_deref().is_some_and(|s| !s.is_empty())
}

fn is_place_key(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

fn http_agent() -> ureq::Agent {
    let timeout = Duration::from_secs(REQUEST_TIMEOUT_SECS);
    ureq::AgentBuilder::new()
        .timeout(timeout)
        .timeout_connect(timeout)
        .timeout_read(timeout)
        .timeout_write(timeout)
        .user_agent(USER_AGENT)
        .build()
}

fn http_get(agent: &ureq::Agent, url: &str) -> Option<String> {
    let resp = agent
        .get(url)
        .set("Accept", "application/json")
        .set("User-Agent", USER_AGENT)
        .call()
        .ok()?;
    resp.into_string().ok()
}

fn fetch_universe_id(agent: &ureq::Agent, place_id: &str) -> Option<String> {
    if !is_place_key(place_id) {
        return None;
    }
    let url = format!("https://apis.roblox.com/universes/v1/places/{place_id}/universe");
    let body = http_get(agent, &url)?;
    parse_universe_id(&body)
}

fn value_to_id(v: &serde_json::Value) -> Option<String> {
    match v {
        serde_json::Value::Number(n) => n
            .as_u64()
            .map(|u| u.to_string())
            .or_else(|| n.as_i64().filter(|i| *i >= 0).map(|i| i.to_string())),
        serde_json::Value::String(s) => {
            let t = s.trim();
            is_place_key(t).then(|| t.to_string())
        }
        _ => None,
    }
}

fn parse_universe_id(body: &str) -> Option<String> {
    let v: serde_json::Value =
        serde_json::from_str(body.trim_start_matches('\u{feff}')).ok()?;
    let id = value_to_id(v.get("universeId")?)?;
    (id != "0").then_some(id)
}

fn parse_playing_map(body: &str) -> HashMap<String, u64> {
    let mut out = HashMap::new();
    let Ok(v) = serde_json::from_str::<serde_json::Value>(body.trim_start_matches('\u{feff}'))
    else {
        return out;
    };
    let Some(data) = v.get("data").and_then(|d| d.as_array()) else {
        return out;
    };
    for entry in data {
        // Placeholder entries carry id 0 and must never be mapped to a game.
        let Some(id) = entry.get("id").and_then(value_to_id) else {
            continue;
        };
        if id == "0" {
            continue;
        }
        if let Some(playing) = entry.get("playing").and_then(|p| p.as_u64()) {
            out.insert(id, playing);
        }
    }
    out
}

fn parse_banner_map(body: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Ok(v) = serde_json::from_str::<serde_json::Value>(body.trim_start_matches('\u{feff}'))
    else {
        return out;
    };
    let Some(data) = v.get("data").and_then(|d| d.as_array()) else {
        return out;
    };
    for entry in data {
        let Some(id) = entry.get("targetId").and_then(value_to_id) else {
            continue;
        };
        let Some(url) = entry
            .get("thumbnails")
            .and_then(|t| t.as_array())
            .and_then(|a| a.first())
            .and_then(|t| t.get("imageUrl"))
            .and_then(|u| u.as_str())
            .filter(|u| !u.trim().is_empty())
        else {
            continue;
        };
        out.insert(id, url.to_string());
    }
    out
}

fn parse_icon_map(body: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Ok(v) = serde_json::from_str::<serde_json::Value>(body.trim_start_matches('\u{feff}'))
    else {
        return out;
    };
    let Some(data) = v.get("data").and_then(|d| d.as_array()) else {
        return out;
    };
    for entry in data {
        let Some(id) = entry.get("targetId").and_then(value_to_id) else {
            continue;
        };
        let Some(url) = entry
            .get("imageUrl")
            .and_then(|u| u.as_str())
            .filter(|u| !u.trim().is_empty())
        else {
            continue;
        };
        out.insert(id, url.to_string());
    }
    out
}

fn build_output(
    place_ids: &[String],
    resolved: &HashMap<String, GameMedia>,
) -> Vec<GameMedia> {
    place_ids
        .iter()
        .map(|raw| {
            let key = raw.trim();
            resolved.get(key).map_or_else(
                || GameMedia {
                    place_id: raw.clone(),
                    universe_id: None,
                    playing: None,
                    banner_url: None,
                    icon_url: None,
                },
                |m| {
                    let mut m = m.clone();
                    m.place_id = raw.clone();
                    m
                },
            )
        })
        .collect()
}

#[tauri::command]
pub fn get_game_media(place_ids: Vec<String>) -> Vec<GameMedia> {
    if place_ids.is_empty() {
        return Vec::new();
    }

    let now = now_secs();
    let path = cache_path();
    let mut cache = load_cache(&path);

    // Deduplicate lookups while preserving first-seen order.
    let mut unique: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for raw in &place_ids {
        let key = raw.trim().to_string();
        if seen.insert(key.clone()) {
            unique.push(key);
        }
    }

    let mut resolved: HashMap<String, GameMedia> = HashMap::new();
    let mut to_fetch: Vec<String> = Vec::new();
    for key in &unique {
        if let Some(entry) = cache.get(key) {
            if cache_is_usable(entry, now) {
                resolved.insert(
                    key.clone(),
                    GameMedia {
                        place_id: key.clone(),
                        universe_id: entry.universe_id.clone(),
                        playing: entry.playing,
                        banner_url: entry.banner_url.clone(),
                        icon_url: entry.icon_url.clone(),
                    },
                );
                continue;
            }
        }
        to_fetch.push(key.clone());
    }

    if !to_fetch.is_empty() {
        let agent = http_agent();

        // Stage 1 (per unique place): resolve universeId. A cached
        // universeId is permanent per PlaceId and reused without expiry.
        let mut universes: HashMap<String, String> = HashMap::new();
        for key in &to_fetch {
            let uid = cache
                .get(key)
                .and_then(|e| e.universe_id.clone())
                .filter(|s| !s.is_empty())
                .or_else(|| fetch_universe_id(&agent, key));
            if let Some(uid) = uid {
                universes.insert(key.clone(), uid);
            }
        }

        // Stages 2-4 are single batch requests over all unique universeIds.
        let mut universe_csv_ids: Vec<String> = Vec::new();
        let mut seen_universes: HashSet<String> = HashSet::new();
        for key in &to_fetch {
            if let Some(uid) = universes.get(key) {
                if seen_universes.insert(uid.clone()) {
                    universe_csv_ids.push(uid.clone());
                }
            }
        }
        let csv = universe_csv_ids.join(",");

        let playing_map = if csv.is_empty() {
            HashMap::new()
        } else {
            let url = format!("https://games.roblox.com/v1/games?universeIds={csv}");
            http_get(&agent, &url)
                .map(|b| parse_playing_map(&b))
                .unwrap_or_default()
        };
        let banner_map = if csv.is_empty() {
            HashMap::new()
        } else {
            let url = format!(
                "https://thumbnails.roblox.com/v1/games/thumbnails?universeIds={csv}&count=1&returnPolicy=PlaceHolder&size=768x432&format=Png"
            );
            http_get(&agent, &url)
                .map(|b| parse_banner_map(&b))
                .unwrap_or_default()
        };
        let icon_map = if csv.is_empty() {
            HashMap::new()
        } else {
            let url = format!(
                "https://thumbnails.roblox.com/v1/games/icons?universeIds={csv}&returnPolicy=PlaceHolder&size=512x512&format=Png&isCircular=false"
            );
            http_get(&agent, &url)
                .map(|b| parse_icon_map(&b))
                .unwrap_or_default()
        };

        for key in &to_fetch {
            let universe_id = universes.get(key).cloned();
            let playing = universe_id
                .as_ref()
                .and_then(|u| playing_map.get(u).copied());
            let icon_url = universe_id
                .as_ref()
                .and_then(|u| icon_map.get(u).cloned());
            // The wide-thumbnails endpoint currently 404s for every
            // universe; fall back to the square icon so cards still
            // show real game artwork instead of a letter tile.
            let banner_url = universe_id
                .as_ref()
                .and_then(|u| banner_map.get(u).cloned())
                .or_else(|| icon_url.clone());

            resolved.insert(
                key.clone(),
                GameMedia {
                    place_id: key.clone(),
                    universe_id: universe_id.clone(),
                    playing,
                    banner_url: banner_url.clone(),
                    icon_url: icon_url.clone(),
                },
            );

            if is_place_key(key) {
                cache.insert(
                    key.clone(),
                    CacheEntry {
                        universe_id,
                        playing,
                        banner_url,
                        icon_url,
                        fetched_at: now,
                    },
                );
            }
        }
        save_cache(&path, &cache);
    }

    build_output(&place_ids, &resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn universe_id_number_parsed_and_null_rejected() {
        assert_eq!(
            parse_universe_id(r#"{"universeId":7436755782}"#),
            Some("7436755782".to_string())
        );
        assert_eq!(parse_universe_id(r#"{"universeId":null}"#), None);
        assert_eq!(parse_universe_id(r#"{}"#), None);
        assert_eq!(parse_universe_id("bukan json"), None);
    }

    #[test]
    fn playing_map_maps_by_universe_id_and_ignores_placeholder() {
        let body = r#"{"data":[
            {"id":7436755782,"playing":30643,"rootPlaceId":126884695634066},
            {"id":383310974,"playing":570750,"rootPlaceId":920587237},
            {"id":0,"playing":0,"rootPlaceId":0},
            {"id":12345}
        ]}"#;
        let map = parse_playing_map(body);
        assert_eq!(map.get("7436755782"), Some(&30643));
        assert_eq!(map.get("383310974"), Some(&570750));
        assert!(!map.contains_key("0"));
        assert!(!map.contains_key("12345"));
        assert!(parse_playing_map("{}").is_empty());
        assert!(parse_playing_map("bukan json").is_empty());
    }

    #[test]
    fn banner_map_takes_first_thumbnail_only() {
        let body = r#"{"data":[
            {"targetId":7436755782,"thumbnails":[{"imageUrl":"https://example.com/banner.png"},{"imageUrl":"https://example.com/second.png"}]},
            {"targetId":383310974,"thumbnails":[]},
            {"targetId":111,"thumbnails":[{"imageUrl":""}]},
            {"targetId":222}
        ]}"#;
        let map = parse_banner_map(body);
        assert_eq!(
            map.get("7436755782"),
            Some(&"https://example.com/banner.png".to_string())
        );
        assert!(!map.contains_key("383310974"));
        assert!(!map.contains_key("111"));
        assert!(!map.contains_key("222"));
    }

    #[test]
    fn icon_map_maps_target_id_to_image_url() {
        let body = r#"{"data":[
            {"targetId":383310974,"imageUrl":"https://example.com/icon.png"},
            {"targetId":999,"imageUrl":""}
        ]}"#;
        let map = parse_icon_map(body);
        assert_eq!(
            map.get("383310974"),
            Some(&"https://example.com/icon.png".to_string())
        );
        assert!(!map.contains_key("999"));
        assert!(parse_icon_map(r#"{"data":[]}"#).is_empty());
    }

    #[test]
    fn cache_usable_requires_fresh_and_complete() {
        let now = 10_000;
        let complete = CacheEntry {
            universe_id: Some("7436755782".to_string()),
            playing: Some(30643),
            banner_url: Some("https://example.com/banner.png".to_string()),
            icon_url: Some("https://example.com/icon.png".to_string()),
            fetched_at: now - 3599,
        };
        assert!(cache_is_usable(&complete, now));

        let mut expired = complete.clone();
        expired.fetched_at = now - 3600;
        assert!(!cache_is_usable(&expired, now));

        let mut missing_banner = complete.clone();
        missing_banner.banner_url = None;
        assert!(!cache_is_usable(&missing_banner, now));

        let mut missing_playing = complete;
        missing_playing.playing = None;
        assert!(!cache_is_usable(&missing_playing, now));
    }

    #[test]
    fn output_preserves_input_order_and_duplicates() {
        let mut resolved: HashMap<String, GameMedia> = HashMap::new();
        resolved.insert(
            "111".to_string(),
            GameMedia {
                place_id: "111".to_string(),
                universe_id: Some("1001".to_string()),
                playing: Some(7),
                banner_url: None,
                icon_url: Some("https://example.com/icon.png".to_string()),
            },
        );
        let input: Vec<String> = ["222", "111", "111", "999"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let out = build_output(&input, &resolved);
        assert_eq!(out.len(), 4);
        assert_eq!(out[0].place_id, "222");
        assert_eq!(out[0].playing, None);
        assert_eq!(out[1].place_id, "111");
        assert_eq!(out[1].playing, Some(7));
        assert_eq!(out[2].place_id, "111");
        assert_eq!(out[2].playing, Some(7));
        assert_eq!(out[3].place_id, "999");
        assert_eq!(out[3].universe_id, None);
    }

    #[test]
    fn place_key_validation() {
        assert!(is_place_key("1268847993"));
        assert!(is_place_key("126884695634066"));
        assert!(!is_place_key(""));
        assert!(!is_place_key("12a3"));
        assert!(!is_place_key("../123"));
    }
}
