//! `uncanny-eye-core` — pure Rust procedural ocular simulation & rendering engine.

pub mod anatomy;
pub mod animation;
pub mod behavior;
pub mod config;
pub mod emotions;
pub mod engine;
pub mod glyphs;
pub mod math;
pub mod motion;
pub mod palettes;
pub mod presets;
pub mod renderer;
pub mod types;

pub use config::{AnatomyParams, EyeConfig, HeartPupilConfig, SkinAdjust};
pub use engine::{CommandResult, EyeEngine};
pub use types::{
    AnatomyId, BehaviorModeId, CellFillMode, CellRegion, ColorModeId, EmotionId, EyePose,
    PixelSubMode, PupilShapeMode, RenderModeId, RenderView, Rgb, TearDrop,
};

pub const ENGINE_VERSION: &str = "4.3.0-ultimate";
