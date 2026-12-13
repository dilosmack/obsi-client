use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const APP_NAME: &str = "Obsi Client";
pub const APP_VERSION: &str = "0.11.5";
pub const CUSTOM_FONT_FAMILY: &str = "ObsiClientFont";
pub const MAX_CUSTOM_FONT_BYTES: usize = 10 * 1024 * 1024;

/// Performance profile ids shared with the frontend.
///
/// Serde aliases keep pre-migration config values readable:
/// "medium"/"high" -> Balanced, "ultra"/"fps-boost" -> Competitive,
/// "low"/"potato" -> UltraLowSpec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PerfProfile {
    #[serde(alias = "medium", alias = "high")]
    Balanced,
    #[serde(alias = "ultra", alias = "fps-boost")]
    Competitive,
    #[serde(rename = "ultra-low", alias = "low", alias = "potato")]
    UltraLowSpec,
    #[serde(
        rename = "legacy-igpu",
        alias = "legacy_igpu",
        alias = "hd4000",
        alias = "igpu"
    )]
    LegacyIgpu,
}

impl Default for PerfProfile {
    fn default() -> Self {
        PerfProfile::Balanced
    }
}

impl PerfProfile {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "balanced" | "medium" | "high" | "default" => Some(PerfProfile::Balanced),
            "competitive" | "ultra" | "fps-boost" | "fpsboost" | "fps_boost" => {
                Some(PerfProfile::Competitive)
            }
            "ultra-low" | "ultralow" | "low" | "potato" | "ringan" => {
                Some(PerfProfile::UltraLowSpec)
            }
            "legacy-igpu" | "legacy_igpu" | "hd4000" | "igpu" | "legacy" => {
                Some(PerfProfile::LegacyIgpu)
            }
            _ => None,
        }
    }
}

/// FastFlags written to ClientSettings/ClientAppSettings.json for a profile.
///
/// Delegates to the allowlist-validated presets in `crate::fastflags`;
/// values are STRINGS and every key must pass `AllowlistValidator`.
pub fn profile_flags(profile: PerfProfile) -> serde_json::Map<String, serde_json::Value> {
    crate::fastflags::preset_flags(profile)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub name: String,
    pub place_id: String,
    #[serde(default)]
    pub profile: PerfProfile,
    #[serde(default = "default_region")]
    pub region_id: String,
    /// "" / "auto" = follow preset; "d3d11" | "vulkan" | "opengl" = forced.
    #[serde(default)]
    pub graphics_api: String,
    #[serde(default)]
    pub is_preset: bool,
}

fn default_region() -> String {
    "sg".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// "builtin" | "custom"
    #[serde(default = "default_font_mode")]
    pub font_mode: String,
    /// builtin font key: segoe | inter | poppins | orbitron | tahoma | consolas
    #[serde(default = "default_builtin_font")]
    pub builtin_font: String,
    #[serde(default)]
    pub custom_font_family: Option<String>,
    #[serde(default)]
    pub custom_font_file: Option<String>,
    #[serde(default)]
    pub default_profile: PerfProfile,
    #[serde(default = "default_region")]
    pub default_region_id: String,
    #[serde(default)]
    pub multi_instance_default: bool,
    #[serde(default = "default_instance_count")]
    pub instance_count: u32,
    /// Auto-switch to the performance power plan while Roblox runs
    /// (restored afterwards). Defaults to true for older configs.
    #[serde(default = "default_true")]
    pub auto_power_plan: bool,
    /// Global default render API override: "auto" follows each game's
    /// preset; "d3d11" | "vulkan" | "opengl" force that API unless a
    /// per-game override is stored on the game itself.
    #[serde(default = "default_graphics_api")]
    pub graphics_api_default: String,
}

fn default_font_mode() -> String {
    "builtin".to_string()
}
fn default_builtin_font() -> String {
    "inter".to_string()
}
fn default_instance_count() -> u32 {
    1
}
fn default_true() -> bool {
    true
}
fn default_graphics_api() -> String {
    "auto".to_string()
}

/// Normalize a render API choice to "auto" | "d3d11" | "vulkan" | "opengl".
pub fn normalize_graphics_api(s: &str) -> String {
    match s.trim().to_lowercase().as_str() {
        "d3d11" | "vulkan" | "opengl" => s.trim().to_lowercase(),
        _ => "auto".to_string(),
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            font_mode: default_font_mode(),
            builtin_font: default_builtin_font(),
            custom_font_family: None,
            custom_font_file: None,
            default_profile: PerfProfile::default(),
            default_region_id: default_region(),
            multi_instance_default: false,
            instance_count: 1,
            auto_power_plan: true,
            graphics_api_default: "auto".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegionInfo {
    pub id: String,
    pub code: String,
    pub name: String,
    #[serde(rename = "pingMs")]
    pub ping_ms: u32,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<i64>,
}

/// Static region estimates (ms from Indonesia). Roblox exposes no official
/// region API, so these are labelled estimates in the UI.
pub fn regions() -> Vec<RegionInfo> {
    let raw: &[(&str, &str, &str, u32)] = &[
        ("sg", "SG", "Singapore", 35),
        ("jp", "JP", "Jepang - Tokyo", 65),
        ("kr", "KR", "Korea - Seoul", 80),
        ("au", "AU", "Australia - Sydney", 95),
        ("in", "IN", "India - Mumbai", 120),
        ("usw", "USW", "US West - Oregon", 170),
        ("use", "USE", "US East - Virginia", 210),
        ("euw", "EUW", "EU West - Frankfurt", 230),
        ("br", "BR", "Brazil - Sao Paulo", 285),
    ];
    raw.iter()
        .map(|(id, code, name, ms)| RegionInfo {
            id: id.to_string(),
            code: code.to_string(),
            name: name.to_string(),
            ping_ms: *ms,
            updated_at: None,
        })
        .collect()
}

pub fn region_exists(id: &str) -> bool {
    regions().iter().any(|r| r.id == id)
}

pub fn default_games() -> Vec<Game> {
    let mk = |id: &str, name: &str, place: &str, prof: PerfProfile, region: &str| Game {
        id: id.to_string(),
        name: name.to_string(),
        place_id: place.to_string(),
        profile: prof,
        region_id: region.to_string(),
        graphics_api: "auto".to_string(),
        is_preset: true,
    };
    use PerfProfile::*;
    vec![
        mk("preset-blox-fruits", "Blox Fruits", "2753915549", Competitive, "sg"),
        mk("preset-grow-a-garden", "Grow a Garden", "126884695634066", Competitive, "sg"),
        mk("preset-brookhaven", "Brookhaven RP", "4924922222", Balanced, "sg"),
        mk("preset-adopt-me", "Adopt Me!", "920587237", Balanced, "sg"),
        mk("preset-tower-of-hell", "Tower of Hell", "1962086868", Balanced, "sg"),
        mk("preset-doors", "DOORS", "6516141723", Balanced, "sg"),
        mk("preset-pet-sim-99", "Pet Simulator 99", "8737899170", UltraLowSpec, "sg"),
        mk("preset-blade-ball", "Blade Ball", "13772394625", Competitive, "jp"),
        mk("preset-murder-mystery-2", "Murder Mystery 2", "142823291", Balanced, "sg"),
        mk("preset-jujutsu-shenanigans", "Jujutsu Shenanigans", "9391468976", Competitive, "sg"),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    #[serde(default)]
    pub games: Vec<Game>,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub selected_game_id: Option<String>,
    #[serde(default)]
    pub region_ping_ms: BTreeMap<String, u32>,
    #[serde(default)]
    pub region_updated_at: BTreeMap<String, i64>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            games: default_games(),
            settings: Settings::default(),
            selected_game_id: Some("preset-blox-fruits".to_string()),
            region_ping_ms: BTreeMap::new(),
            region_updated_at: BTreeMap::new(),
        }
    }
}
