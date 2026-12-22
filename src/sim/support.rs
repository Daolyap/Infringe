//! What the ship will send you: hold the call key and enter the signal.

use super::game::Game;
use super::player::Input;

/// State for one descent (`Game::support`).
#[derive(Clone, Default)]
pub struct Support {}

impl Game {
    /// While the call key is held: the input you get instead (the move keys went into the signal).
    pub(crate) fn support_input(&mut self, _inp: &Input) -> Option<Input> {
        None
    }

    /// Once a tick, after the vehicles and before the world. `dt` is world time (slowed by QTEs).
    pub(crate) fn step_support(&mut self, _inp: &Input, _dt: f32) {}
}
