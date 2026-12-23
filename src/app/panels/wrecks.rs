//! HUD for `sim/wrecks.rs`: the dashboard while you drive.

use crate::app::ui::{Ui, BONE, TEAL};
use crate::sim::game::Game;
use crate::sim::wrecks::{WHEEL_F, WHEEL_R};
use macroquad::prelude::*;

/// Over the game, in screen pixels (`ui.s` is the 720p scale).
pub fn draw(ui: &Ui, g: &Game, t: f32) {
    let Some(vi) = g.driving() else { return };
    if g.cut.is_some() || g.finisher.is_some() {
        return;
    }
    let v = &g.vehicles.list[vi];
    let s = ui.s;
    let (cx, cy) = (screen_width() - 206.0 * s, screen_height() - 84.0 * s);
    let r = 46.0 * s;
    let red = Color::new(0.95, 0.28, 0.18, 1.0);
    draw_circle(cx, cy, r + 5.0 * s, Color::new(0.03, 0.01, 0.02, 0.78));
    // A clock face: ticks, the red end, a needle that shakes with the engine.
    let mph = v.vel.length() * 0.123;
    let at = |k: f32| std::f32::consts::PI * (0.86 + 1.28 * k);
    for i in 0..=8 {
        let a = at(i as f32 / 8.0);
        let (c0, s0) = (a.cos(), a.sin());
        let l = if i % 2 == 0 { 9.0 } else { 5.0 };
        draw_line(cx + c0 * (r - l * s), cy + s0 * (r - l * s), cx + c0 * r, cy + s0 * r, 2.0 * s, if i >= 7 { red } else { BONE });
    }
    let shake = g.wrecks.load * (t * 60.0).sin() * 0.008;
    let a = at((mph / 80.0).min(1.04) + shake);
    draw_line(cx, cy, cx + a.cos() * (r - 8.0 * s), cy + a.sin() * (r - 8.0 * s), 3.0 * s, red);
    draw_circle(cx, cy, 5.0 * s, BONE);
    ui.center(&format!("{:.0}", mph), cx, cy + 27.0 * s, 24.0, BONE, &ui.bold);
    ui.center("MPH", cx, cy + 39.0 * s, 11.0, Color::new(0.7, 0.66, 0.62, 1.0), &ui.semi);
    // What's left of the car, and what it's telling you.
    let k = (v.hp / v.dmg.max_hp).clamp(0.0, 1.0);
    let (x, y, w) = (cx + r + 16.0 * s, cy + 8.0 * s, 118.0 * s);
    draw_rectangle(x - 4.0 * s, y - 21.0 * s, w + 8.0 * s, 33.0 * s, Color::new(0.03, 0.01, 0.02, 0.6));
    draw_rectangle(x, y, w, 7.0 * s, Color::new(0.16, 0.12, 0.12, 0.9));
    draw_rectangle(x, y, w * k, 7.0 * s, if k < 0.22 { red } else if k < 0.5 { Color::new(1.0, 0.65, 0.3, 1.0) } else { TEAL });
    let lost = v.dmg.off & (WHEEL_F | WHEEL_R) != 0;
    let word = if v.dmg.burning(v.hp) {
        "ON FIRE. GET OUT."
    } else if lost {
        "LOST A WHEEL"
    } else if k < 0.5 {
        "SMOKING"
    } else if k < 0.85 {
        "WOULD FAIL ITS MOT"
    } else {
        "ONE CAREFUL OWNER"
    };
    let blink = v.dmg.burning(v.hp) && (t * 6.0).sin() < -0.2;
    if !blink {
        ui.text(word, x, y - 6.0 * s, 13.0, if k < 0.22 || lost { red } else { BONE }, &ui.semi);
    }
}
