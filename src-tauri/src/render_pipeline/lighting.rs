//! "Baked lighting" analogue for the `legacy_igpu` profile.
//!
//! A launcher cannot bake lightmaps into the client's assets, nor
//! should it try. The achievable equivalent inside the client's own
//! settings is to stop paying for runtime lighting work that the
//! baked/voxel data already provides:
//!
//! - Pause the voxelizer (`DFFlagDebugPauseVoxelizer`): the expensive
//!   per-frame voxelisation pass that regenerates baked ambient data
//!   is skipped entirely.
//! - Force the cheapest lighting technology (`Voxel`, phase 1) via
//!   `DFFlagDebugRenderForceTechnologyVoxel`, avoiding Future/Unified
//!   lighting passes and their shadow maps.
//! - Shadow intensity 0 + post-FX disabled: no dynamic shadow-map
//!   pass, no bloom/colour-grading chain to evaluate per frame.
//! - Local light updates throttled to the minimum (1/1) with zero
//!   fade-in time: point lights stop re-evaluating every frame.
//! - Texture compositing jobs off (other players' avatar textures are
//!   not composited live), terrain slice size at the low end, and
//!   the texture-manager mips skipped aggressively (Ultra-Low tier
//!   visual cost, accepted for this profile).
//! - Framebuffer size capped at 4 and GUI blur intensity 0 keep the
//!   final composition pass cheap on shared-memory iGPUs.
//!
//! Note: `DFFlagDisableDPIScale` is deliberately NOT set here — on
//! this profile we want Windows display scaling to be allowed to
//! lower the effective resolution instead of forcing full-DPI pixels.

pub fn flags() -> Vec<(&'static str, &'static str)> {
    vec![
        ("DFFlagDebugPauseVoxelizer", "True"),
        ("FFlagDebugSkyGray", "True"),
        ("FFlagDisablePostFx", "True"),
        ("FIntRenderShadowIntensity", "0"),
        ("DFFlagDebugRenderForceTechnologyVoxel", "True"),
        ("FFlagNewLightAttenuation", "True"),
        ("FIntRenderLocalLightUpdatesMax", "1"),
        ("FIntRenderLocalLightUpdatesMin", "1"),
        ("FIntRenderLocalLightFadeInMs", "0"),
        ("FIntTerrainArraySliceSize", "4"),
        ("DFIntTextureCompositorActiveJobs", "0"),
        ("DFIntPerformanceControlTextureQualityBestUtility", "-1"),
        ("FIntDebugTextureManagerSkipMips", "8"),
        ("DFIntMaxFrameBufferSize", "4"),
        ("FFlagMovePrerender", "True"),
        ("FFlagDebugCheckRenderThreading", "True"),
        ("FFlagRenderDebugCheckThreading2", "True"),
        ("FIntRobloxGuiBlurIntensity", "0"),
    ]
}
