//! Infringe: a side-on pixel sandbox. You are the agent of J-RV7XBH, and Peyleofshire is soft.
//!
//! `sim` is everything that happens (headless, deterministic, tested).
//! `render` turns a `Game` into a 640x360 pixel buffer on the CPU (so shots need no GPU).
//! `app` is the window: scenes, HUD, sound, input.

pub mod rng;
pub mod sim;
pub mod render;
pub mod shots;
pub mod app;

/// Fixed simulation step.
pub const DT: f32 = 1.0 / 60.0;
/// The pixel buffer the world is drawn into, scaled up to the window.
pub const VIEW_W: i32 = 640;
pub const VIEW_H: i32 = 360;
