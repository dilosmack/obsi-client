//! Culling policy for the `legacy_igpu` profile.
//!
//! Honest scope: frustum culling (AABB/bounding-sphere tests) and
//! geometry occlusion culling are performed inside the Roblox engine
//! itself and are always active — there is no user-settable FastFlag
//! for them in the 2026 client (researched: no `*PVS*` flag exists in
//! any of the Corestrap/Bloxstrap sources, the DevForum allowlist
//! thread, or community flag lists). The OpenGL hardware occlusion
//! queries (`GL_SAMPLES_PASSED` / `GL_ANY_SAMPLES_PASSED`) the user
//! asked to disable likewise belong to the client's renderer, which
//! we never patch.
//!
//! What a launcher CAN switch is the client's *light* culling path
//! (per-object light cost is a major CPU/GPU load on iGPUs) plus the
//! graphics-API selection. For Intel HD 4000-class hardware we force
//! D3D11: Vulkan on drivers of that era is crash-prone, and forcing
//! exactly one API also avoids dual-path driver overhead.

/// Graphics API preference for legacy iGPUs (one key, set to "True").
pub fn graphics_api_flag() -> (&'static str, &'static str) {
    ("FFlagDebugGraphicsPreferD3D11", "True")
}

/// Culling-related flags for the legacy profile.
pub fn flags() -> Vec<(&'static str, &'static str)> {
    vec![
        graphics_api_flag(),
        // GPU light culling (legacy community flag, intent: let the
        // GPU cull lights per object instead of CPU-side per-light
        // work every frame).
        ("FFlagFastGPULightCulling3", "True"),
        // Force the FSM CPU light-culling path as the fallback when
        // GPU culling is unavailable on the driver.
        ("FFlagDebugForceFSMCPULightCulling", "True"),
    ]
}
