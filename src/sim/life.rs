//! The town going about its business: encounters, what you have eaten, what remembers you.

use super::game::Game;
use super::player::Input;

/// State for one descent (`Game::life`).
#[derive(Clone, Default)]
pub struct Life {}

impl Game {
    /// Once a tick, after the vehicles and before the world. `dt` is world time (slowed by QTEs).
    pub(crate) fn step_life(&mut self, _inp: &Input, _dt: f32) {}
}
