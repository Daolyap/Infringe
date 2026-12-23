//! HUD parts for the systems that have their own.

pub mod arsenal;
pub mod conditions;
pub mod life;
pub mod ops;
pub mod support;
pub mod wrecks;

use super::ui::Ui;
use crate::sim::game::Game;

pub fn draw(ui: &Ui, g: &Game, t: f32) {
    conditions::draw(ui, g, t);
    support::draw(ui, g, t);
    wrecks::draw(ui, g, t);
    arsenal::draw(ui, g, t);
    life::draw(ui, g, t);
    ops::draw(ui, g, t);
}
