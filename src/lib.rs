//! # ternary-noise
//!
//! Study the effect of noise on ternary agent systems — how much noise can
//! they tolerate before conservation laws break?

mod conservation;
mod denoise;
mod noise_model;
mod noisy_env;
mod snr;
mod ternary;
mod tolerance;

pub use conservation::ConservationBreakpoint;
pub use denoise::DenoisingStrategy;
pub use noise_model::{NoiseModel, NoiseModelType};
pub use noisy_env::NoisyEnvironment;
pub use snr::SignalToNoise;
pub use ternary::Ternary;
pub use tolerance::NoiseToleranceTest;
