//! Dithr Native Core — headless Metal/WGSL crisp-pixel shader engine, 1000-palette OKLCH
//! catalog, real-time audio analysis, song-structure mapping, and offline video exporter.
//!
//! Intentionally decoupled from `winit`, `egui`, and macOS window chrome so the shader
//! engine can be embedded in other targets (screensavers, VJ outputs, plugins, or headless
//! render pipelines).

pub mod audio;
pub mod engine;
pub mod exporter;
pub mod live_audio;
pub mod lyrics;
pub mod palette;
pub mod recipe;
pub mod sampler;
pub mod signal_bus;
pub mod song_map;
pub mod studies;
