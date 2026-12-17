//! Render-optimisation policy for launching Roblox on low-end GPUs.
//!
//! ObsiLite is a launcher: it owns no OpenGL scene, VAO/VBO, or
//! shader pipeline of its own — the 3D renderer lives inside
//! RobloxPlayerBeta.exe, which we never patch or modify. What the
//! launcher CAN control is the set of client settings (FastFlags)
//! written before spawn, organised here by technique:
//!
//! - [`culling`]  — light-culling toggles plus the forced graphics API
//!   for the legacy profile. (Frustum culling itself is engine-internal
//!   and always on; no user-settable PVS/occlusion FastFlag exists in
//!   the 2026 client — see the module docs.)
//! - [`lod`]      — adaptive detail: quality level, dynamic render
//!   resolution cap, CSG/grass LOD distances, texture/MSAA minimums.
//! - [`lighting`] — the "baked lighting" analogue available to a
//!   launcher: lowered shadow intensity (30, readable) and throttled
//!   local-light updates, while leaving the engine's lighting
//!   technology, voxelizer and post-FX untouched (pausing/crushing
//!   those made scenes nearly black in user testing).
//! - [`particles`] — FRM particle budget/scalability caps and
//!   throttled non-visible emitter updates for CPU-bound scenes
//!   with many emitters/players.
//! - [`lifecycle`] — launcher-side GPU release: while a game session
//!   runs, the frontend is told to drop its own GPU-heavy effects
//!   (backdrop blur, animations) so the iGPU belongs to Roblox.
//!
//! Every flag produced here still passes through
//! `crate::fastflags::validate` before anything reaches disk.

pub mod culling;
pub mod lifecycle;
pub mod lighting;
pub mod lod;
pub mod particles;

use serde_json::{Map, Value};

fn to_map(pairs: &[(&'static str, &'static str)]) -> Map<String, Value> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), Value::String(v.to_string())))
        .collect()
}

/// Full validated flag set for the `legacy_igpu` profile
/// (Intel HD Graphics 4000 / other pre-2014 iGPUs).
pub fn legacy_igpu_flags() -> Map<String, Value> {
    let mut cmd = Vec::new();
    cmd.extend(culling::flags());
    cmd.extend(lod::flags());
    cmd.extend(lighting::flags());
    cmd.extend(particles::flags());
    // Shared by every preset.
    cmd.push(("FFlagHandleAltEnterFullscreenManually", "False"));
    crate::fastflags::validate(&to_map(&cmd)).flags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_igpu_preset_is_fully_validated() {
        let flags = legacy_igpu_flags();
        // Everything the modules ask for must survive validation.
        let mut cmd = Vec::new();
        cmd.extend(culling::flags());
        cmd.extend(lod::flags());
        cmd.extend(lighting::flags());
        cmd.extend(particles::flags());
        cmd.push(("FFlagHandleAltEnterFullscreenManually", "False"));
        let result = crate::fastflags::validate(&to_map(&cmd));
        assert!(
            result.dropped.is_empty(),
            "legacy_igpu flags dropped by validator: {:?}",
            result.dropped
        );
        assert_eq!(result.flags, flags);
    }

    #[test]
    fn legacy_igpu_forces_d3d11_only() {
        let flags = legacy_igpu_flags();
        assert_eq!(
            flags.get("FFlagDebugGraphicsPreferD3D11"),
            Some(&Value::String("True".to_string()))
        );
        assert!(!flags.contains_key("FFlagDebugGraphicsPreferVulkan"));
        assert!(!flags.contains_key("FFlagDebugGraphicsPreferOpenGL"));
    }

    #[test]
    fn legacy_igpu_lighting_is_not_crushed() {
        // Regression guard (user POV screenshot, 2026-12-13): the old
        // Legacy setup forced Voxel lighting and paused the voxelizer,
        // which made indoor scenes nearly black compared to stock.
        let flags = legacy_igpu_flags();
        assert!(!flags.contains_key("DFFlagDebugRenderForceTechnologyVoxel"));
        assert!(!flags.contains_key("DFFlagDebugPauseVoxelizer"));
        assert!(!flags.contains_key("FFlagNewLightAttenuation"));
        assert_eq!(
            flags.get("FIntRenderShadowIntensity"),
            Some(&Value::String("30".to_string()))
        );
        assert_eq!(
            flags.get("FIntRenderLocalLightUpdatesMax"),
            Some(&Value::String("4".to_string()))
        );
        assert_eq!(
            flags.get("FIntRenderLocalLightUpdatesMin"),
            Some(&Value::String("2".to_string()))
        );
    }

    #[test]
    fn legacy_igpu_uses_lowest_lod_and_render_scale() {
        let flags = legacy_igpu_flags();
        assert_eq!(
            flags.get("DFIntDebugDynamicRenderKiloPixels"),
            Some(&Value::String("102".to_string()))
        );
        assert_eq!(
            flags.get("DFIntDebugFRMQualityLevelOverride"),
            Some(&Value::String("1".to_string()))
        );
        assert_eq!(
            flags.get("DFIntCSGLevelOfDetailSwitchingDistanceL34"),
            Some(&Value::String("0".to_string()))
        );
        assert!(
            !flags.contains_key("FFlagDisablePostFx"),
            "post-FX stay enabled so exposure/tonemapping is not crushed"
        );
    }
}
