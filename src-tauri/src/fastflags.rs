//! Allowlist validator for FastFlags written to ClientAppSettings.json.
//!
//! Strict rule: every flag written to disk must pass through
//! [`validate`]. Keys outside the allowlist, or values that do not match
//! their declared kind/range, are dropped automatically. Accepted values
//! are always stored as JSON strings ("True"/"False"/numbers as strings).
//! No DLL injection, memory patching, or exe modification is involved.

use crate::models::PerfProfile;
use serde_json::{Map, Value};

/// Every allowlisted FastFlag key (bool and int kinds combined).
pub const ALLOWLIST_KEYS: &[&str] = &[
    // Bool
    "FFlagDebugGraphicsPreferD3D11",
    "FFlagDebugGraphicsPreferVulkan",
    "FFlagDebugGraphicsPreferOpenGL",
    "DFFlagDebugPauseVoxelizer",
    "FFlagDebugSkyGray",
    "DFFlagTextureQualityOverrideEnabled",
    "DFFlagDisableDPIScale",
    "FFlagHandleAltEnterFullscreenManually",
    "FFlagDisablePostFx",
    "FFlagFastGPULightCulling3",
    "FFlagDebugForceFSMCPULightCulling",
    "FFlagNewLightAttenuation",
    "DFFlagDebugRenderForceTechnologyVoxel",
    "FFlagMovePrerender",
    "FFlagDebugCheckRenderThreading",
    "FFlagRenderDebugCheckThreading2",
    // Particle culling/budget (FRM): distance fade + count budgets +
    // non-visible emission cap. Verified in the current client
    // FVariables dump; see preset comments for per-tier values.
    "DFFlagFRMParticleDrawDistanceFade",
    "DFFlagFRMParticleScalabilityImprovements",
    "DFFlagFRMUseParticleCountBudget",
    "DFFlagFRMUseGlobalParticleCountBudget",
    "FFlagRenderParticlesCapNonVisibleEmission",
    // Animation LOD throttling (distant/off-screen avatars animate cheaper)
    "DFFlagDebugAnimationLodEvaluationAndUpdateThrottling",
    // Int
    "DFIntDebugFRMQualityLevelOverride",
    "DFIntTextureQualityOverride",
    "FIntDebugForceMSAASamples",
    "FIntFRMMinGrassDistance",
    "FIntFRMMaxGrassDistance",
    "DFIntCSGLevelOfDetailSwitchingDistance",
    "DFIntCSGLevelOfDetailSwitchingDistanceL12",
    "DFIntCSGLevelOfDetailSwitchingDistanceL23",
    "DFIntCSGLevelOfDetailSwitchingDistanceL34",
    "FIntRomarkStartWithGraphicQualityLevel",
    "DFIntDebugDynamicRenderKiloPixels",
    "FIntGrassMovementReducedMotionFactor",
    "FIntRenderGrassDetailStrands",
    "FIntRenderShadowIntensity",
    "FIntRenderLocalLightUpdatesMax",
    "FIntRenderLocalLightUpdatesMin",
    "FIntRenderLocalLightFadeInMs",
    "FIntTerrainArraySliceSize",
    "DFIntTextureCompositorActiveJobs",
    "DFIntPerformanceControlTextureQualityBestUtility",
    "FIntDebugTextureManagerSkipMips",
    "FIntRobloxGuiBlurIntensity",
    "DFIntMaxFrameBufferSize",
    "DFIntParticlesFramesBetweenNonVisibleUpdates",
    "DFIntParticleScalabilityDist1",
    "DFIntParticleScalabilityDist2",
    "DFIntParticleScalabilityMinMultNearHundredths",
    "DFIntParticleScalabilityMinMultMidHundredths",
    "DFIntParticleScalabilityMinMultFarHundredths",
    "DFIntFRMParticleBudgetMaxLerp",
    "DFIntFRMParticleBudgetMinLerp",
    "DFIntFRMGlobalParticleBudgetMaxLerp",
    "DFIntFRMGlobalParticleBudgetMinLerp",
    "DFIntAnimationLodDistanceMaxLod0",
    "DFIntAnimationLodDistanceMaxLod1",
    "DFIntAnimationLodOutsideFrustumDistanceMaxLod0",
    "DFIntAnimationLodThrottleMaxFramesToSkip",
    "DFIntBudgetForStreamingOctreeMaintenanceMicroSeconds",
    "DFIntDynamicTextureManagerPrepareBudgetMicroSeconds",
    "DFIntGCJobPartRemovalBudgetFramePercentHP",
    "DFIntGCJobPerformGCBudgetFramePercentHP",
    "DFIntVisibilityCheckRayCastLimitPerFrame",
];

const BOOL_KEYS: &[&str] = &[
    "FFlagDebugGraphicsPreferD3D11",
    "FFlagDebugGraphicsPreferVulkan",
    "FFlagDebugGraphicsPreferOpenGL",
    "DFFlagDebugPauseVoxelizer",
    "FFlagDebugSkyGray",
    "DFFlagTextureQualityOverrideEnabled",
    "DFFlagDisableDPIScale",
    "FFlagHandleAltEnterFullscreenManually",
    "FFlagDisablePostFx",
    "FFlagFastGPULightCulling3",
    "FFlagDebugForceFSMCPULightCulling",
    "FFlagNewLightAttenuation",
    "DFFlagDebugRenderForceTechnologyVoxel",
    "FFlagMovePrerender",
    "FFlagDebugCheckRenderThreading",
    "FFlagRenderDebugCheckThreading2",
    "DFFlagFRMParticleDrawDistanceFade",
    "DFFlagFRMParticleScalabilityImprovements",
    "DFFlagFRMUseParticleCountBudget",
    "DFFlagFRMUseGlobalParticleCountBudget",
    "FFlagRenderParticlesCapNonVisibleEmission",
    "DFFlagDebugAnimationLodEvaluationAndUpdateThrottling",
];

const INT_KEYS: &[&str] = &[
    "DFIntDebugFRMQualityLevelOverride",
    "DFIntTextureQualityOverride",
    "FIntDebugForceMSAASamples",
    "FIntFRMMinGrassDistance",
    "FIntFRMMaxGrassDistance",
    "DFIntCSGLevelOfDetailSwitchingDistance",
    "DFIntCSGLevelOfDetailSwitchingDistanceL12",
    "DFIntCSGLevelOfDetailSwitchingDistanceL23",
    "DFIntCSGLevelOfDetailSwitchingDistanceL34",
    "FIntRomarkStartWithGraphicQualityLevel",
    "DFIntDebugDynamicRenderKiloPixels",
    "FIntGrassMovementReducedMotionFactor",
    "FIntRenderGrassDetailStrands",
    "FIntRenderShadowIntensity",
    "FIntRenderLocalLightUpdatesMax",
    "FIntRenderLocalLightUpdatesMin",
    "FIntRenderLocalLightFadeInMs",
    "FIntTerrainArraySliceSize",
    "DFIntTextureCompositorActiveJobs",
    "DFIntPerformanceControlTextureQualityBestUtility",
    "FIntDebugTextureManagerSkipMips",
    "FIntRobloxGuiBlurIntensity",
    "DFIntMaxFrameBufferSize",
    "DFIntParticlesFramesBetweenNonVisibleUpdates",
    "DFIntParticleScalabilityDist1",
    "DFIntParticleScalabilityDist2",
    "DFIntParticleScalabilityMinMultNearHundredths",
    "DFIntParticleScalabilityMinMultMidHundredths",
    "DFIntParticleScalabilityMinMultFarHundredths",
    "DFIntFRMParticleBudgetMaxLerp",
    "DFIntFRMParticleBudgetMinLerp",
    "DFIntFRMGlobalParticleBudgetMaxLerp",
    "DFIntFRMGlobalParticleBudgetMinLerp",
    "DFIntAnimationLodDistanceMaxLod0",
    "DFIntAnimationLodDistanceMaxLod1",
    "DFIntAnimationLodOutsideFrustumDistanceMaxLod0",
    "DFIntAnimationLodThrottleMaxFramesToSkip",
    "DFIntBudgetForStreamingOctreeMaintenanceMicroSeconds",
    "DFIntDynamicTextureManagerPrepareBudgetMicroSeconds",
    "DFIntGCJobPartRemovalBudgetFramePercentHP",
    "DFIntGCJobPerformGCBudgetFramePercentHP",
    "DFIntVisibilityCheckRayCastLimitPerFrame",
];

/// Graphics API keys in priority order: D3D11 > Vulkan > OpenGL.
const GRAPHICS_API_PRIORITY: &[&str] = &[
    "FFlagDebugGraphicsPreferD3D11",
    "FFlagDebugGraphicsPreferVulkan",
    "FFlagDebugGraphicsPreferOpenGL",
];

/// Outcome of [`validate`]: the surviving flags plus every dropped key.
pub struct ValidationResult {
    pub flags: Map<String, Value>,
    pub dropped: Vec<String>,
}

fn parse_bool(value: &Value) -> Option<&'static str> {
    match value {
        Value::Bool(b) => Some(if *b { "True" } else { "False" }),
        Value::String(s) => {
            let t = s.trim();
            if t.eq_ignore_ascii_case("true") {
                Some("True")
            } else if t.eq_ignore_ascii_case("false") {
                Some("False")
            } else {
                None
            }
        }
        _ => None,
    }
}

fn parse_int(value: &Value) -> Option<i64> {
    match value {
        Value::String(s) => s.trim().parse::<i64>().ok(),
        Value::Number(n) => {
            // Only true JSON integers; floats (even 2.0) are rejected.
            if n.is_i64() || n.is_u64() {
                n.as_i64()
            } else {
                None
            }
        }
        _ => None,
    }
}

fn int_in_range(key: &str, v: i64) -> bool {
    match key {
        // FRM quality level scale is 1..=21 in current bootstrapper
        // enums (Froststrap/Voidstrap); 0 is not a valid level.
        "DFIntDebugFRMQualityLevelOverride" => (1..=21).contains(&v),
        "DFIntTextureQualityOverride" => (0..=3).contains(&v),
        "FIntRomarkStartWithGraphicQualityLevel" => (-1..=10).contains(&v),
        "DFIntDebugDynamicRenderKiloPixels" => (16..=8192).contains(&v),
        "DFIntPerformanceControlTextureQualityBestUtility" => (-10..=10).contains(&v),
        "FIntDebugTextureManagerSkipMips" => (-1..=16).contains(&v),
        "FIntDebugForceMSAASamples" => matches!(v, 1 | 2 | 4),
        // Particle budget lerps are percentages (0..=100). Scalability
        // multipliers are in hundredths (100 = 1.0x); allow headroom.
        "DFIntFRMParticleBudgetMaxLerp" | "DFIntFRMParticleBudgetMinLerp"
        | "DFIntFRMGlobalParticleBudgetMaxLerp"
        | "DFIntFRMGlobalParticleBudgetMinLerp" => (0..=100).contains(&v),
        "DFIntParticleScalabilityMinMultNearHundredths"
        | "DFIntParticleScalabilityMinMultMidHundredths"
        | "DFIntParticleScalabilityMinMultFarHundredths" => (0..=1000).contains(&v),
        "DFIntParticlesFramesBetweenNonVisibleUpdates" => (1..=120).contains(&v),
        "DFIntAnimationLodThrottleMaxFramesToSkip" => (0..=30).contains(&v),
        "DFIntGCJobPartRemovalBudgetFramePercentHP"
        | "DFIntGCJobPerformGCBudgetFramePercentHP" => (0..=100).contains(&v),
        "DFIntVisibilityCheckRayCastLimitPerFrame" => (1..=1000).contains(&v),
        "DFIntBudgetForStreamingOctreeMaintenanceMicroSeconds"
        | "DFIntDynamicTextureManagerPrepareBudgetMicroSeconds" => (0..=60_000).contains(&v),
        // FIntFRMMinGrassDistance, FIntFRMMaxGrassDistance and the four
        // DFIntCSGLevelOfDetailSwitchingDistance* keys: 0..=10000.
        _ => (0..=10_000).contains(&v),
    }
}

/// Validate `input` against the allowlist.
///
/// - Unknown keys are dropped.
/// - Bool keys accept "True"/"False" strings (trimmed, case-insensitive,
///   normalized to "True"/"False") and JSON booleans; anything else drops.
/// - Int keys accept numeric strings and JSON integer numbers within their
///   range/set, stored as strings; anything else drops.
/// - Graphics API mutual exclusion: if more than one of the three
///   Prefer* keys survives, only the first in priority order
///   (D3D11 > Vulkan > OpenGL) is kept, whatever its value; the rest drop.
pub fn validate(input: &Map<String, Value>) -> ValidationResult {
    let mut flags: Map<String, Value> = Map::new();
    let mut dropped: Vec<String> = Vec::new();

    for (key, value) in input {
        if BOOL_KEYS.contains(&key.as_str()) {
            match parse_bool(value) {
                Some(normalized) => {
                    flags.insert(key.clone(), Value::String(normalized.to_string()));
                }
                None => dropped.push(key.clone()),
            }
        } else if INT_KEYS.contains(&key.as_str()) {
            match parse_int(value).filter(|v| int_in_range(key, *v)) {
                Some(v) => {
                    flags.insert(key.clone(), Value::String(v.to_string()));
                }
                None => dropped.push(key.clone()),
            }
        } else {
            dropped.push(key.clone());
        }
    }

    // Mutual exclusion of the graphics API preference keys.
    let present: Vec<&str> = GRAPHICS_API_PRIORITY
        .iter()
        .copied()
        .filter(|k| flags.contains_key(*k))
        .collect();
    if present.len() > 1 {
        // Prefer a key that actually enables an API ("True"); only if
        // none of them is "True" fall back to plain priority order.
        let keep = present
            .iter()
            .copied()
            .find(|k| flags.get(*k) == Some(&Value::String("True".to_string())))
            .unwrap_or(present[0]);
        for other in GRAPHICS_API_PRIORITY.iter().copied() {
            if other != keep && flags.remove(other).is_some() {
                dropped.push(other.to_string());
            }
        }
    }

    ValidationResult { flags, dropped }
}

fn ins(map: &mut Map<String, Value>, key: &str, value: &str) {
    map.insert(key.to_string(), Value::String(value.to_string()));
}

/// Built-in preset flags for a profile.
///
/// Always returns `validate(raw).flags` — never a raw, unvalidated map.
pub fn preset_flags(p: PerfProfile) -> Map<String, Value> {
    let mut raw: Map<String, Value> = Map::new();

    // Common to every preset. (Graphics API is intentionally not forced
    // by any preset: the engine default applies unless the user picks
    // an override in Setting 4play / per-game settings.)
    ins(&mut raw, "DFFlagTextureQualityOverrideEnabled", "True");
    ins(&mut raw, "FFlagHandleAltEnterFullscreenManually", "False");

    match p {
        PerfProfile::LegacyIgpu => return crate::render_pipeline::legacy_igpu_flags(),
        PerfProfile::Balanced => {
            ins(&mut raw, "DFIntDebugFRMQualityLevelOverride", "6");
            ins(&mut raw, "FIntRomarkStartWithGraphicQualityLevel", "5");
            ins(&mut raw, "DFIntDebugDynamicRenderKiloPixels", "922");
            ins(&mut raw, "DFIntTextureQualityOverride", "2");
            ins(&mut raw, "FIntDebugForceMSAASamples", "2");
            ins(&mut raw, "DFIntCSGLevelOfDetailSwitchingDistance", "150");
            ins(&mut raw, "DFIntCSGLevelOfDetailSwitchingDistanceL12", "300");
            ins(&mut raw, "DFIntCSGLevelOfDetailSwitchingDistanceL23", "500");
            ins(&mut raw, "DFIntCSGLevelOfDetailSwitchingDistanceL34", "750");
            ins(&mut raw, "FIntFRMMinGrassDistance", "0");
            ins(&mut raw, "FIntFRMMaxGrassDistance", "50");
            ins(&mut raw, "FIntGrassMovementReducedMotionFactor", "0");
            ins(&mut raw, "FIntRenderGrassDetailStrands", "0");
            ins(&mut raw, "FFlagDebugSkyGray", "True");
            ins(&mut raw, "FIntRenderShadowIntensity", "30");
            ins(&mut raw, "FFlagFastGPULightCulling3", "True");
            ins(&mut raw, "FFlagDebugForceFSMCPULightCulling", "True");
            ins(&mut raw, "DFIntTextureCompositorActiveJobs", "0");
            ins(&mut raw, "FIntRenderLocalLightUpdatesMax", "6");
            ins(&mut raw, "FIntRenderLocalLightUpdatesMin", "2");
            ins(&mut raw, "FIntRenderLocalLightFadeInMs", "0");
            ins(&mut raw, "FIntTerrainArraySliceSize", "4");
            ins(&mut raw, "DFIntMaxFrameBufferSize", "4");
            ins(&mut raw, "FIntDebugTextureManagerSkipMips", "2");
            // Particle culling/budget: fade by distance, cap emitter
            // counts, throttle off-screen sim updates (CPU-bound towers).
            ins(&mut raw, "DFFlagFRMParticleDrawDistanceFade", "True");
            ins(&mut raw, "DFFlagFRMParticleScalabilityImprovements", "True");
            ins(&mut raw, "DFFlagFRMUseParticleCountBudget", "True");
            ins(&mut raw, "DFFlagFRMUseGlobalParticleCountBudget", "True");
            ins(&mut raw, "FFlagRenderParticlesCapNonVisibleEmission", "True");
            ins(&mut raw, "DFIntParticlesFramesBetweenNonVisibleUpdates", "2");
            ins(&mut raw, "DFIntParticleScalabilityDist1", "80");
            ins(&mut raw, "DFIntParticleScalabilityDist2", "200");
            ins(&mut raw, "DFIntParticleScalabilityMinMultNearHundredths", "100");
            ins(&mut raw, "DFIntParticleScalabilityMinMultMidHundredths", "70");
            ins(&mut raw, "DFIntParticleScalabilityMinMultFarHundredths", "40");
            ins(&mut raw, "DFIntFRMParticleBudgetMaxLerp", "75");
            ins(&mut raw, "DFIntFRMParticleBudgetMinLerp", "50");
            ins(&mut raw, "DFIntFRMGlobalParticleBudgetMaxLerp", "75");
            ins(&mut raw, "DFIntFRMGlobalParticleBudgetMinLerp", "50");
            // Animation LOD: defaults are effectively infinite distance
            // (2^31-1), so distant avatars animate at full rate; pull the
            // LOD0/LOD1 thresholds in for crowded scenes.
            ins(&mut raw, "DFFlagDebugAnimationLodEvaluationAndUpdateThrottling", "True");
            ins(&mut raw, "DFIntAnimationLodDistanceMaxLod0", "60");
            ins(&mut raw, "DFIntAnimationLodDistanceMaxLod1", "120");
            ins(&mut raw, "DFIntAnimationLodOutsideFrustumDistanceMaxLod0", "40");
            ins(&mut raw, "DFIntAnimationLodThrottleMaxFramesToSkip", "1");
            ins(&mut raw, "FIntRobloxGuiBlurIntensity", "0");
            ins(&mut raw, "DFFlagDisableDPIScale", "True");
        }
        PerfProfile::Competitive => {
            ins(&mut raw, "DFIntDebugFRMQualityLevelOverride", "3");
            ins(&mut raw, "FIntRomarkStartWithGraphicQualityLevel", "2");
            ins(&mut raw, "DFIntDebugDynamicRenderKiloPixels", "410");
            ins(&mut raw, "DFIntTextureQualityOverride", "1");
            ins(&mut raw, "FIntDebugForceMSAASamples", "1");
            ins(&mut raw, "DFIntCSGLevelOfDetailSwitchingDistance", "25");
            ins(&mut raw, "DFIntCSGLevelOfDetailSwitchingDistanceL12", "50");
            ins(&mut raw, "DFIntCSGLevelOfDetailSwitchingDistanceL23", "100");
            ins(&mut raw, "DFIntCSGLevelOfDetailSwitchingDistanceL34", "200");
            ins(&mut raw, "FIntFRMMinGrassDistance", "0");
            ins(&mut raw, "FIntFRMMaxGrassDistance", "0");
            ins(&mut raw, "FIntGrassMovementReducedMotionFactor", "0");
            ins(&mut raw, "FIntRenderGrassDetailStrands", "0");
            ins(&mut raw, "FFlagDebugSkyGray", "True");
            ins(&mut raw, "FIntRenderShadowIntensity", "30");
            ins(&mut raw, "FFlagFastGPULightCulling3", "True");
            ins(&mut raw, "FFlagDebugForceFSMCPULightCulling", "True");
            ins(&mut raw, "FIntRenderLocalLightUpdatesMax", "4");
            ins(&mut raw, "FIntRenderLocalLightUpdatesMin", "2");
            ins(&mut raw, "FIntRenderLocalLightFadeInMs", "0");
            ins(&mut raw, "FIntTerrainArraySliceSize", "4");
            ins(&mut raw, "DFIntTextureCompositorActiveJobs", "0");
            ins(&mut raw, "DFIntMaxFrameBufferSize", "4");
            ins(&mut raw, "FIntDebugTextureManagerSkipMips", "2");
            ins(&mut raw, "FFlagMovePrerender", "True");
            ins(&mut raw, "FFlagDebugCheckRenderThreading", "True");
            ins(&mut raw, "FFlagRenderDebugCheckThreading2", "True");
            // Particle culling/budget (tighter than Balanced).
            ins(&mut raw, "DFFlagFRMParticleDrawDistanceFade", "True");
            ins(&mut raw, "DFFlagFRMParticleScalabilityImprovements", "True");
            ins(&mut raw, "DFFlagFRMUseParticleCountBudget", "True");
            ins(&mut raw, "DFFlagFRMUseGlobalParticleCountBudget", "True");
            ins(&mut raw, "FFlagRenderParticlesCapNonVisibleEmission", "True");
            ins(&mut raw, "DFIntParticlesFramesBetweenNonVisibleUpdates", "4");
            ins(&mut raw, "DFIntParticleScalabilityDist1", "50");
            ins(&mut raw, "DFIntParticleScalabilityDist2", "140");
            ins(&mut raw, "DFIntParticleScalabilityMinMultNearHundredths", "90");
            ins(&mut raw, "DFIntParticleScalabilityMinMultMidHundredths", "50");
            ins(&mut raw, "DFIntParticleScalabilityMinMultFarHundredths", "25");
            ins(&mut raw, "DFIntFRMParticleBudgetMaxLerp", "50");
            ins(&mut raw, "DFIntFRMParticleBudgetMinLerp", "30");
            ins(&mut raw, "DFIntFRMGlobalParticleBudgetMaxLerp", "50");
            ins(&mut raw, "DFIntFRMGlobalParticleBudgetMinLerp", "30");
            // Animation LOD thresholds (tighter than Balanced).
            ins(&mut raw, "DFFlagDebugAnimationLodEvaluationAndUpdateThrottling", "True");
            ins(&mut raw, "DFIntAnimationLodDistanceMaxLod0", "40");
            ins(&mut raw, "DFIntAnimationLodDistanceMaxLod1", "80");
            ins(&mut raw, "DFIntAnimationLodOutsideFrustumDistanceMaxLod0", "25");
            ins(&mut raw, "DFIntAnimationLodThrottleMaxFramesToSkip", "2");
            ins(&mut raw, "FIntRobloxGuiBlurIntensity", "0");
            ins(&mut raw, "DFFlagDisableDPIScale", "True");
        }
        PerfProfile::UltraLowSpec => {
            // Renderer selection per OS: on Windows force D3D11 for a
            // consistent render path on legacy iGPUs; on Linux prefer
            // OpenGL. An explicit user override still wins via
            // apply_graphics_api.
            #[cfg(target_os = "linux")]
            ins(&mut raw, "FFlagDebugGraphicsPreferOpenGL", "True");
            #[cfg(not(target_os = "linux"))]
            ins(&mut raw, "FFlagDebugGraphicsPreferD3D11", "True");
            ins(&mut raw, "DFIntDebugFRMQualityLevelOverride", "1");
            ins(&mut raw, "FIntRomarkStartWithGraphicQualityLevel", "1");
            ins(&mut raw, "DFIntDebugDynamicRenderKiloPixels", "230");
            ins(&mut raw, "DFIntTextureQualityOverride", "0");
            ins(&mut raw, "FIntDebugForceMSAASamples", "1");
            ins(&mut raw, "DFIntCSGLevelOfDetailSwitchingDistance", "0");
            ins(&mut raw, "DFIntCSGLevelOfDetailSwitchingDistanceL12", "0");
            ins(&mut raw, "DFIntCSGLevelOfDetailSwitchingDistanceL23", "0");
            ins(&mut raw, "DFIntCSGLevelOfDetailSwitchingDistanceL34", "0");
            ins(&mut raw, "FIntFRMMinGrassDistance", "0");
            ins(&mut raw, "FIntFRMMaxGrassDistance", "0");
            ins(&mut raw, "FIntGrassMovementReducedMotionFactor", "0");
            ins(&mut raw, "FIntRenderGrassDetailStrands", "0");
            ins(&mut raw, "FFlagDebugSkyGray", "True");
            ins(&mut raw, "FFlagDisablePostFx", "True");
            ins(&mut raw, "FIntRenderShadowIntensity", "0");
            ins(&mut raw, "FFlagFastGPULightCulling3", "True");
            ins(&mut raw, "FFlagDebugForceFSMCPULightCulling", "True");
            ins(&mut raw, "FIntRenderLocalLightUpdatesMax", "1");
            ins(&mut raw, "FIntRenderLocalLightUpdatesMin", "0");
            ins(&mut raw, "FIntRenderLocalLightFadeInMs", "0");
            ins(&mut raw, "FIntTerrainArraySliceSize", "4");
            ins(&mut raw, "DFIntTextureCompositorActiveJobs", "0");
            ins(&mut raw, "DFIntPerformanceControlTextureQualityBestUtility", "-1");
            ins(&mut raw, "FIntDebugTextureManagerSkipMips", "8");
            // Particle culling/budget (aggressive tier).
            ins(&mut raw, "DFFlagFRMParticleDrawDistanceFade", "True");
            ins(&mut raw, "DFFlagFRMParticleScalabilityImprovements", "True");
            ins(&mut raw, "DFFlagFRMUseParticleCountBudget", "True");
            ins(&mut raw, "DFFlagFRMUseGlobalParticleCountBudget", "True");
            ins(&mut raw, "FFlagRenderParticlesCapNonVisibleEmission", "True");
            ins(&mut raw, "DFIntParticlesFramesBetweenNonVisibleUpdates", "8");
            ins(&mut raw, "DFIntParticleScalabilityDist1", "30");
            ins(&mut raw, "DFIntParticleScalabilityDist2", "90");
            ins(&mut raw, "DFIntParticleScalabilityMinMultNearHundredths", "70");
            ins(&mut raw, "DFIntParticleScalabilityMinMultMidHundredths", "30");
            ins(&mut raw, "DFIntParticleScalabilityMinMultFarHundredths", "10");
            ins(&mut raw, "DFIntFRMParticleBudgetMaxLerp", "25");
            ins(&mut raw, "DFIntFRMParticleBudgetMinLerp", "10");
            ins(&mut raw, "DFIntFRMGlobalParticleBudgetMaxLerp", "25");
            ins(&mut raw, "DFIntFRMGlobalParticleBudgetMinLerp", "10");
            // Animation LOD thresholds (aggressive tier).
            ins(&mut raw, "DFFlagDebugAnimationLodEvaluationAndUpdateThrottling", "True");
            ins(&mut raw, "DFIntAnimationLodDistanceMaxLod0", "25");
            ins(&mut raw, "DFIntAnimationLodDistanceMaxLod1", "50");
            ins(&mut raw, "DFIntAnimationLodOutsideFrustumDistanceMaxLod0", "15");
            ins(&mut raw, "DFIntAnimationLodThrottleMaxFramesToSkip", "4");
            ins(&mut raw, "DFIntMaxFrameBufferSize", "4");
            ins(&mut raw, "FFlagMovePrerender", "True");
            ins(&mut raw, "FFlagDebugCheckRenderThreading", "True");
            ins(&mut raw, "FFlagRenderDebugCheckThreading2", "True");
            ins(&mut raw, "FIntRobloxGuiBlurIntensity", "0");
            ins(&mut raw, "DFFlagDisableDPIScale", "True");
        }
    }

    validate(&raw).flags
}

/// Per-game graphics API override. Removes every graphics-API flag from
/// the preset map, inserts the forced choice ("d3d11" | "vulkan" |
/// "opengl"), then re-validates — "auto" (or anything unknown) keeps the
/// preset's own choice untouched.
pub fn apply_graphics_api(flags: Map<String, Value>, api: &str) -> Map<String, Value> {
    let key = match api.trim().to_lowercase().as_str() {
        "d3d11" => "FFlagDebugGraphicsPreferD3D11",
        "vulkan" => "FFlagDebugGraphicsPreferVulkan",
        "opengl" => "FFlagDebugGraphicsPreferOpenGL",
        // "auto" / unknown: keep the preset's own graphics API choice.
        _ => return validate(&flags).flags,
    };
    let mut m = flags;
    for k in GRAPHICS_API_PRIORITY {
        m.remove(*k);
    }
    m.insert(key.to_string(), Value::String("True".to_string()));
    validate(&m).flags
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> Value {
        Value::String(v.to_string())
    }

    #[test]
    fn graphics_api_override_replaces_preset_choice() {
        // Presets no longer force a graphics API (engine default applies);
        // an explicit override must add exactly the chosen API, and
        // "auto" must leave the preset map untouched.
        let balanced = preset_flags(PerfProfile::Balanced);
        assert!(!balanced.contains_key("FFlagDebugGraphicsPreferD3D11"));
        assert!(!balanced.contains_key("FFlagDebugGraphicsPreferVulkan"));
        assert!(!balanced.contains_key("FFlagDebugGraphicsPreferOpenGL"));
        let forced = apply_graphics_api(balanced, "vulkan");
        assert!(forced.contains_key("FFlagDebugGraphicsPreferVulkan"));
        assert!(!forced.contains_key("FFlagDebugGraphicsPreferD3D11"));
        let auto = apply_graphics_api(preset_flags(PerfProfile::Balanced), "auto");
        assert!(!auto.contains_key("FFlagDebugGraphicsPreferD3D11"));
        assert!(!auto.contains_key("FFlagDebugGraphicsPreferVulkan"));
        assert!(!auto.contains_key("FFlagDebugGraphicsPreferOpenGL"));
    }

    #[test]
    fn all_presets_keep_lighting_readable() {
        // Regression guard (user report, 2026-12-13): scenes rendered
        // nearly black under presets that forced Voxel technology or
        // paused the voxelizer. No preset may do either again.
        // Balanced/Competitive/Legacy also keep shadow intensity at a
        // readable 30 with post-FX enabled; UltraLowSpec is the single
        // deliberate exception (shadow pass + post-FX off for maximum
        // FPS on the weakest hardware, with the engine's default
        // lighting technology and voxelizer left running so scenes
        // stay readable).
        for p in [
            PerfProfile::Balanced,
            PerfProfile::Competitive,
            PerfProfile::LegacyIgpu,
        ] {
            let flags = preset_flags(p);
            assert!(
                !flags.contains_key("DFFlagDebugRenderForceTechnologyVoxel"),
                "{p:?} must not force Voxel lighting"
            );
            assert!(
                !flags.contains_key("DFFlagDebugPauseVoxelizer"),
                "{p:?} must not pause the voxelizer"
            );
            assert!(
                !flags.contains_key("FFlagDisablePostFx"),
                "{p:?} must not disable post-FX exposure"
            );
            assert_eq!(
                flags.get("FIntRenderShadowIntensity"),
                Some(&Value::String("30".to_string())),
                "{p:?} shadow intensity"
            );
        }
        let ultra = preset_flags(PerfProfile::UltraLowSpec);
        assert!(!ultra.contains_key("DFFlagDebugRenderForceTechnologyVoxel"));
        assert!(!ultra.contains_key("DFFlagDebugPauseVoxelizer"));
        assert_eq!(
            ultra.get("FIntRenderShadowIntensity"),
            Some(&Value::String("0".to_string()))
        );
        assert_eq!(
            ultra.get("FFlagDisablePostFx"),
            Some(&Value::String("True".to_string()))
        );
        // Windows rule (tests target Windows; the Linux cfg branch in
        // the UltraLowSpec preset forces PreferOpenGL instead):
        // UltraLow forces D3D11 and never Vulkan/OpenGL.
        assert_eq!(
            ultra.get("FFlagDebugGraphicsPreferD3D11"),
            Some(&Value::String("True".to_string()))
        );
        assert!(!ultra.contains_key("FFlagDebugGraphicsPreferVulkan"));
        assert!(!ultra.contains_key("FFlagDebugGraphicsPreferOpenGL"));
    }

    #[test]
    fn foreign_flag_is_dropped() {
        let mut input = Map::new();
        input.insert("DFIntTaskSchedulerTargetFps".to_string(), s("240"));
        input.insert("DFFlagDisableDPIScale".to_string(), s("True"));
        let result = validate(&input);
        assert!(!result.flags.contains_key("DFIntTaskSchedulerTargetFps"));
        assert!(result
            .dropped
            .iter()
            .any(|k| k == "DFIntTaskSchedulerTargetFps"));
        assert_eq!(
            result.flags.get("DFFlagDisableDPIScale"),
            Some(&s("True"))
        );
    }

    #[test]
    fn graphics_api_mutual_exclusion_keeps_priority() {
        let mut input = Map::new();
        input.insert("FFlagDebugGraphicsPreferOpenGL".to_string(), s("True"));
        input.insert("FFlagDebugGraphicsPreferVulkan".to_string(), s("True"));
        input.insert("FFlagDebugGraphicsPreferD3D11".to_string(), s("True"));
        let result = validate(&input);
        assert!(result.flags.contains_key("FFlagDebugGraphicsPreferD3D11"));
        assert!(!result.flags.contains_key("FFlagDebugGraphicsPreferVulkan"));
        assert!(!result.flags.contains_key("FFlagDebugGraphicsPreferOpenGL"));
        assert!(result
            .dropped
            .iter()
            .any(|k| k == "FFlagDebugGraphicsPreferVulkan"));
        assert!(result
            .dropped
            .iter()
            .any(|k| k == "FFlagDebugGraphicsPreferOpenGL"));
    }

    #[test]
    fn out_of_range_int_is_dropped() {
        let mut input = Map::new();
        input.insert("DFIntTextureQualityOverride".to_string(), s("99"));
        input.insert("FIntDebugForceMSAASamples".to_string(), s("3"));
        let result = validate(&input);
        assert!(result.flags.is_empty());
        assert!(result
            .dropped
            .iter()
            .any(|k| k == "DFIntTextureQualityOverride"));
        assert!(result
            .dropped
            .iter()
            .any(|k| k == "FIntDebugForceMSAASamples"));
        assert_eq!(result.dropped.len(), 2);
    }

    #[test]
    fn balanced_preset_has_no_dropped() {
        let preset = preset_flags(PerfProfile::Balanced);
        let result = validate(&preset);
        assert!(result.dropped.is_empty(), "dropped: {:?}", result.dropped);
        assert_eq!(result.flags.len(), preset.len());
    }

    #[test]
    fn competitive_preset_has_no_dropped() {
        let preset = preset_flags(PerfProfile::Competitive);
        let result = validate(&preset);
        assert!(result.dropped.is_empty(), "dropped: {:?}", result.dropped);
        assert_eq!(result.flags.len(), preset.len());
    }

    #[test]
    fn ultra_preset_has_no_dropped() {
        let preset = preset_flags(PerfProfile::UltraLowSpec);
        let result = validate(&preset);
        assert!(result.dropped.is_empty(), "dropped: {:?}", result.dropped);
        assert_eq!(result.flags.len(), preset.len());
    }

    fn flag_int(flags: &Map<String, Value>, key: &str) -> i64 {
        flags
            .get(key)
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or_else(|| panic!("{key} missing or not an int"))
    }

    #[test]
    fn all_presets_enable_particle_culling_budgets() {
        // CPU-bound scenes (towers/JJS: many players, moving parts and
        // emitters; MicroProfiler CPU 71ms vs GPU 10ms) need the FRM
        // particle budget + scalability + non-visible-update throttling
        // in EVERY preset, scaled by tier. Flag names verified against
        // the current client FVariables dump.
        const BOOLS: &[&str] = &[
            "DFFlagFRMParticleDrawDistanceFade",
            "DFFlagFRMParticleScalabilityImprovements",
            "DFFlagFRMUseParticleCountBudget",
            "DFFlagFRMUseGlobalParticleCountBudget",
            "FFlagRenderParticlesCapNonVisibleEmission",
        ];
        const INTS: &[&str] = &[
            "DFIntParticlesFramesBetweenNonVisibleUpdates",
            "DFIntParticleScalabilityDist1",
            "DFIntParticleScalabilityDist2",
            "DFIntParticleScalabilityMinMultNearHundredths",
            "DFIntParticleScalabilityMinMultMidHundredths",
            "DFIntParticleScalabilityMinMultFarHundredths",
            "DFIntFRMParticleBudgetMaxLerp",
            "DFIntFRMParticleBudgetMinLerp",
            "DFIntFRMGlobalParticleBudgetMaxLerp",
            "DFIntFRMGlobalParticleBudgetMinLerp",
        ];
        let tiers = [
            preset_flags(PerfProfile::Balanced),
            preset_flags(PerfProfile::Competitive),
            preset_flags(PerfProfile::UltraLowSpec),
            preset_flags(PerfProfile::LegacyIgpu),
        ];
        for (i, flags) in tiers.iter().enumerate() {
            for k in BOOLS {
                assert_eq!(flags.get(*k), Some(&s("True")), "tier {i} flag {k}");
            }
            for k in INTS {
                assert!(flags.contains_key(*k), "tier {i} missing int {k}");
            }
        }
        // Aggressiveness ordering: Balanced < Competitive < UltraLow/Legacy
        // for update throttling; budgets shrink in the same direction.
        let frames: Vec<i64> = tiers
            .iter()
            .map(|f| flag_int(f, "DFIntParticlesFramesBetweenNonVisibleUpdates"))
            .collect();
        assert!(frames[0] < frames[1] && frames[1] < frames[2], "{frames:?}");
        assert_eq!(frames[3], frames[2], "Legacy tracks UltraLow: {frames:?}");
        let budget: Vec<i64> = tiers
            .iter()
            .map(|f| flag_int(f, "DFIntFRMParticleBudgetMaxLerp"))
            .collect();
        assert!(
            budget[0] > budget[1] && budget[1] > budget[2],
            "{budget:?}"
        );
        assert_eq!(budget[3], budget[2], "Legacy tracks UltraLow: {budget:?}");
    }

    #[test]
    fn all_presets_throttle_animation_lod() {
        // Crowded scenes are animation-CPU-bound: stock LOD distances are
        // effectively infinite (2^31-1), so every avatar animates fully.
        // Every preset must pull the thresholds in, tightest on the
        // weakest tiers.
        let tiers = [
            preset_flags(PerfProfile::Balanced),
            preset_flags(PerfProfile::Competitive),
            preset_flags(PerfProfile::UltraLowSpec),
            preset_flags(PerfProfile::LegacyIgpu),
        ];
        for (i, flags) in tiers.iter().enumerate() {
            assert_eq!(
                flags.get("DFFlagDebugAnimationLodEvaluationAndUpdateThrottling"),
                Some(&s("True")),
                "tier {i} animation lod throttling"
            );
        }
        let lod0: Vec<i64> = tiers
            .iter()
            .map(|f| flag_int(f, "DFIntAnimationLodDistanceMaxLod0"))
            .collect();
        assert!(lod0[0] > lod0[1] && lod0[1] > lod0[2], "{lod0:?}");
        assert_eq!(lod0[3], lod0[2], "Legacy tracks UltraLow: {lod0:?}");
        let skip: Vec<i64> = tiers
            .iter()
            .map(|f| flag_int(f, "DFIntAnimationLodThrottleMaxFramesToSkip"))
            .collect();
        assert!(skip[0] < skip[1] && skip[1] < skip[2], "{skip:?}");
        assert_eq!(skip[3], skip[2], "Legacy tracks UltraLow: {skip:?}");
    }
}
