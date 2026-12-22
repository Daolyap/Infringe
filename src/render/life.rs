//! Drawing for `sim/life.rs`.

use super::Frame;
use crate::sim::game::Game;

impl Frame {
    /// `front`: false before the people and vehicles, true after them.
    pub(super) fn draw_life(&mut self, _g: &Game, _t: f32, _front: bool) {}
}
