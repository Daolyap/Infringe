//! Drawing for `sim/conditions.rs`.

use super::Frame;
use crate::sim::game::Game;

impl Frame {
    /// `front`: false before the people and vehicles, true after them.
    pub(super) fn draw_conditions(&mut self, _g: &Game, _t: f32, _front: bool) {}
}
