//! Vehicles that crumple, shed parts and throw their occupants out, and driving them.

use super::game::Game;
use super::player::Input;

/// State for one descent (`Game::wrecks`).
#[derive(Clone, Default)]
pub struct Wrecks {}

impl Game {
    /// Once a tick, after the vehicles and before the world. `dt` is world time (slowed by QTEs).
    pub(crate) fn step_wrecks(&mut self, _inp: &Input, _dt: f32) {}
}
