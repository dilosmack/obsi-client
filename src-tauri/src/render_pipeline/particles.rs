//! Particle culling/budget policy for the `legacy_igpu` profile.
//!
//! Scenes with many emitters/players are CPU-bound on particle
//! simulation and emission, even when the iGPU can keep up. This
//! module caps that cost using the client FRM particle budget and
//! scalability system (flag names verified against the current
//! client FVariables dump), at Ultra-Low tier values:
//!
//! - FRM particle budget (per-emitter and global): lerp bounds
//!   10–25, so total/nearby particles are strongly trimmed under
//!   load rather than spiking frame time.
//! - Particle scalability: distance fade on, scalability
//!   improvements on, with distance tiers at 30/90 studs and
//!   minimum multipliers of 70%/30%/10% (near/mid/far, in
//!   hundredths) so distant effects are reduced early.
//! - Non-visible emitters: emission capped and updates throttled
//!   to every 8 frames, since off-screen particles need no
//!   per-frame simulation.

pub fn flags() -> Vec<(&'static str, &'static str)> {
    vec![
        ("DFFlagFRMParticleDrawDistanceFade", "True"),
        ("DFFlagFRMParticleScalabilityImprovements", "True"),
        ("DFFlagFRMUseParticleCountBudget", "True"),
        ("DFFlagFRMUseGlobalParticleCountBudget", "True"),
        ("FFlagRenderParticlesCapNonVisibleEmission", "True"),
        ("DFIntParticlesFramesBetweenNonVisibleUpdates", "8"),
        ("DFIntParticleScalabilityDist1", "30"),
        ("DFIntParticleScalabilityDist2", "90"),
        ("DFIntParticleScalabilityMinMultNearHundredths", "70"),
        ("DFIntParticleScalabilityMinMultMidHundredths", "30"),
        ("DFIntParticleScalabilityMinMultFarHundredths", "10"),
        ("DFIntFRMParticleBudgetMaxLerp", "25"),
        ("DFIntFRMParticleBudgetMinLerp", "10"),
        ("DFIntFRMGlobalParticleBudgetMaxLerp", "25"),
        ("DFIntFRMGlobalParticleBudgetMinLerp", "10"),
    ]
}
