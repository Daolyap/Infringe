//! What the night is like: weather, and orders that change the rules. Picked per descent.

use super::game::Game;
use super::player::Input;

/// State for one descent (`Game::conditions`).
#[derive(Clone, Default)]
pub struct Conditions {}

impl Game {
    /// Once a tick, after the vehicles and before the world. `dt` is world time (slowed by QTEs).
    pub(crate) fn step_conditions(&mut self, _inp: &Input, _dt: f32) {}
}
