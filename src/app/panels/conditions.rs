//! HUD for `sim/conditions.rs`: what the night's like, in full when you land, then in the corner.

use crate::app::ui::*;
use crate::sim::conditions::Kind;
use crate::sim::game::Game;
use macroquad::prelude::*;

/// A condition's sign, 11 x 11.
fn glyph(k: Kind) -> [u16; 11] {
    match k {
        Kind::Snow => [0x020, 0x0A8, 0x272, 0x124, 0x0A8, 0x7FF, 0x0A8, 0x124, 0x272, 0x0A8, 0x020],
        Kind::Fog => [0x000, 0x1F0, 0x7FC, 0x000, 0x3FF, 0x000, 0x7FE, 0x000, 0x1FF, 0x000, 0x7F8],
        Kind::Storm => [0x0F0, 0x3FC, 0x7FE, 0x7FF, 0x3FE, 0x038, 0x070, 0x0FC, 0x018, 0x030, 0x020],
        Kind::Heatwave => [0x020, 0x222, 0x104, 0x070, 0x0F8, 0x6FB, 0x0F8, 0x070, 0x104, 0x222, 0x020],
        Kind::Blackout => [0x401, 0x272, 0x1FC, 0x18C, 0x1DC, 0x0F8, 0x0F8, 0x070, 0x1FC, 0x272, 0x421],
        Kind::Curfew => [0x070, 0x18C, 0x226, 0x222, 0x421, 0x439, 0x401, 0x202, 0x202, 0x18C, 0x070],
        Kind::Unrest => [0x000, 0x0D8, 0x1FC, 0x1FE, 0x1FE, 0x0FE, 0x0FC, 0x07C, 0x078, 0x0FC, 0x0FC],
        Kind::Hunted => [0x020, 0x0F8, 0x124, 0x222, 0x222, 0x7FF, 0x222, 0x222, 0x124, 0x0F8, 0x020],
        Kind::Jammed => [0x401, 0x2FA, 0x104, 0x28A, 0x470, 0x020, 0x070, 0x088, 0x124, 0x202, 0x401],
        Kind::Viral => [0x1FC, 0x104, 0x124, 0x134, 0x13C, 0x134, 0x124, 0x104, 0x1FC, 0x1DC, 0x1FC],
    }
}

/// A condition's colour.
pub fn hue(k: Kind) -> Color {
    Color::from_hex(match k {
        Kind::Snow => 0xe8f2ff,
        Kind::Fog => 0xb0bcc6,
        Kind::Storm => 0xa0c0ff,
        Kind::Heatwave => 0xffb050,
        Kind::Blackout => 0x8890b0,
        Kind::Curfew => 0x6090ff,
        Kind::Unrest => 0xff7050,
        Kind::Hunted => 0xff8a30,
        Kind::Jammed => 0xe04050,
        Kind::Viral => 0x80c0ff,
    })
}

/// The sign for a condition, `px` screen pixels across from its top-left corner.
pub fn icon(k: Kind, x: f32, y: f32, px: f32, col: Color) {
    super::support::bits(&glyph(k), 11, x, y, px, col);
}

/// How long the cards stay up after you land.
const SHOWN: f32 = 9.0;

/// Over the game, in screen pixels (`ui.s` is the 720p scale).
pub fn draw(ui: &Ui, g: &Game, t: f32) {
    let list = &g.conditions.list;
    if list.is_empty() {
        return;
    }
    let s = ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    // After any banner has had its say.
    let wait = if g.dir.is_some() { 4.6 } else { 0.3 };
    let age = g.stats.time - wait;
    if age > 0.0 && age < SHOWN && g.banner.is_none() && !g.support.open {
        let a = (age / 0.3).min(1.0) * ((SHOWN - age) / 0.7).min(1.0);
        let cw = 270.0 * s;
        let gap = 14.0 * s;
        let n = list.len() as f32;
        let x0 = sw * 0.5 - (cw * n + gap * (n - 1.0)) * 0.5;
        for (i, k) in list.iter().enumerate() {
            // One after another, dropping into place.
            let own = ((age - i as f32 * 0.14) / 0.25).clamp(0.0, 1.0);
            let (x, y) = (x0 + (cw + gap) * i as f32, sh * 0.325 - (1.0 - own) * (1.0 - own) * 24.0 * s);
            let a = a * own;
            let lines = ui.wrap(k.desc(), cw - 76.0 * s, 16.0, &ui.med);
            let h = (40.0 * s + lines.len() as f32 * 19.0 * s).max(62.0 * s);
            let c = hue(*k);
            draw_rectangle(x, y, cw, h, Color::new(0.02, 0.025, 0.03, 0.80 * a));
            draw_rectangle(x, y, cw, 3.0 * s, Color::new(c.r, c.g, c.b, a));
            icon(*k, x + 12.0 * s, y + 14.0 * s, 40.0 * s, Color::new(c.r, c.g, c.b, a));
            ui.shadow_text(k.name(), x + 64.0 * s, y + 25.0 * s, 20.0, Color::new(c.r, c.g, c.b, a), &ui.bold);
            for (j, l) in lines.iter().enumerate() {
                ui.shadow_text(l, x + 64.0 * s, y + 45.0 * s + j as f32 * 19.0 * s, 16.0, Color::new(BONE.r, BONE.g, BONE.b, a), &ui.med);
            }
        }
    }
    // Always: small, beside the eyes.
    let mut x = sw - 222.0 * s;
    for k in list.iter().rev() {
        let c = hue(*k);
        let done = *k == Kind::Jammed && !g.jammed();
        let pulse = if *k == Kind::Jammed && !done { 0.7 + 0.3 * (t * 6.0).sin() } else { 1.0 };
        draw_rectangle(x - 3.0 * s, 18.0 * s, 28.0 * s, 28.0 * s, Color::new(0.0, 0.0, 0.0, 0.45));
        icon(*k, x, 21.0 * s, 22.0 * s, if done { Color::new(0.35, 0.35, 0.38, 1.0) } else { Color::new(c.r * pulse, c.g * pulse, c.b * pulse, 1.0) });
        x -= 34.0 * s;
    }
    // Which way the jammer is.
    if let Some(at) = g.conditions.jammer {
        let d = at.x - g.player.m.pos.x;
        if d.abs() > 260.0 {
            let l = if d > 0.0 { format!("JAMMER {:.0} m >", d * 0.055) } else { format!("< JAMMER {:.0} m", -d * 0.055) };
            let w = ui.measure(&l, 15.0, &ui.semi);
            ui.shadow_text(&l, sw - 194.0 * s - w * 0.5 - 14.0 * s, 62.0 * s, 15.0, BLOOD, &ui.semi);
        }
    }
}
