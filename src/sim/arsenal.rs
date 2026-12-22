//! Things to pick up and hit people with, and the hunting sense.

use super::game::Game;
use super::player::Input;

/// State for one descent (`Game::arsenal`).
#[derive(Clone, Default)]
pub struct Arsenal {}

impl Game {
    /// Once a tick, after the vehicles and before the world. `dt` is world time (slowed by QTEs).
    pub(crate) fn step_arsenal(&mut self, _inp: &Input, _dt: f32) {}
}
