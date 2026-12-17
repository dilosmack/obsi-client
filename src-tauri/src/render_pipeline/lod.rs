//! Adaptive LOD policy for the `legacy_igpu` profile.
//!
//! Goal (GTA-V-style LOD, translated to the levers a launcher owns):
//! distant objects must drop to their cheapest representation as early
//! as possible, with no alpha/morph cross-fades between LOD levels
//! (those transitions cost extra draws/blends on weak GPUs).
//!
//! The client has no user-facing hysteresis setting, so "no flicker"
//! is achieved structurally: with every CSG switching distance at 0
//! and grass at 0, objects below the lowest detail threshold simply
//! never switch back up, eliminating boundary oscillation.
//!
//! - Dynamic resolution cap: 102 kilopixels ≈ 426×240 render target,
//!   upscaled by the client — by far the strongest FPS lever on an
//!   iGPU-bound machine.
//! - FRM quality override 1 (lowest of the 1–21 scale) plus the
//!   Romark start level 1 (manual lowest slider) so the engine does
//!   not climb back up its automatic quality ladder.
//! - CSG LOD switching distances all 0 (verified lowest setting in
//!   Froststrap/Voidstrap low presets): CSG geometry stays at its
//!   lowest LOD everywhere.
//! - Grass entirely off (min/max distance 0, no detail strands, no
//!   movement animation).
//! - Texture quality lowest + MSAA off (1 sample).

pub fn flags() -> Vec<(&'static str, &'static str)> {
    vec![
        ("DFIntDebugFRMQualityLevelOverride", "1"),
        ("FIntRomarkStartWithGraphicQualityLevel", "1"),
        ("DFIntDebugDynamicRenderKiloPixels", "102"),
        ("DFFlagTextureQualityOverrideEnabled", "True"),
        ("DFIntTextureQualityOverride", "0"),
        ("FIntDebugForceMSAASamples", "1"),
        ("DFIntCSGLevelOfDetailSwitchingDistance", "0"),
        ("DFIntCSGLevelOfDetailSwitchingDistanceL12", "0"),
        ("DFIntCSGLevelOfDetailSwitchingDistanceL23", "0"),
        ("DFIntCSGLevelOfDetailSwitchingDistanceL34", "0"),
        ("FIntFRMMinGrassDistance", "0"),
        ("FIntFRMMaxGrassDistance", "0"),
        ("FIntGrassMovementReducedMotionFactor", "0"),
        ("FIntRenderGrassDetailStrands", "0"),
        // Animation LOD (Ultra-Low tier): stock distances are effectively
        // infinite (2^31-1), so every visible avatar animates at full
        // rate. Pull LOD0/LOD1 in so crowds cost less main-thread time.
        ("DFFlagDebugAnimationLodEvaluationAndUpdateThrottling", "True"),
        ("DFIntAnimationLodDistanceMaxLod0", "25"),
        ("DFIntAnimationLodDistanceMaxLod1", "50"),
        ("DFIntAnimationLodOutsideFrustumDistanceMaxLod0", "15"),
        ("DFIntAnimationLodThrottleMaxFramesToSkip", "4"),
    ]
}
