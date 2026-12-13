//! "Baked lighting" analogue for the `legacy_igpu` profile.
//!
//! A launcher cannot bake lightmaps into the client's assets, nor
//! should it try. The achievable equivalent inside the client's own
//! settings is to stop paying for runtime lighting work that the
//! baked/voxel data already provides:
//!
//! - The engine's lighting technology and voxelizer are left alone:
//!   forcing Voxel technology (`DFFlagDebugRenderForceTechnologyVoxel`)
//!   or pausing the voxelizer (`DFFlagDebugPauseVoxelizer`) made
//!   indoor scenes nearly black in user testing (2026-12-13), because
//!   the game was authored for the default technology's ambient.
//! - Shadow intensity lowered to 30 (not 0) with post-FX left enabled:
//!   a cheaper shadow pass without flattening the scene to black.
//!   (Only Ultra Low Spec disables post-FX and zeroes shadows.)
//! - Local light updates throttled moderately (4/2) with zero
//!   fade-in time: point lights re-evaluate far less often than
//!   stock, but still light the scene.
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
        ("FFlagDebugSkyGray", "True"),
        ("FIntRenderShadowIntensity", "30"),
        ("FIntRenderLocalLightUpdatesMax", "4"),
        ("FIntRenderLocalLightUpdatesMin", "2"),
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
