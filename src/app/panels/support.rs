//! HUD for `sim/support.rs`: the calls you brought. Held open, each with its signal filling in as
//! you type it; shut, a row of teeth by the news.

use crate::app::ui::*;
use crate::render::support::hue;
use crate::sim::game::Game;
use crate::sim::support::{Call, Stroke};
use macroquad::prelude::*;

/// A call's sign, 9 x 9.
fn glyph(c: Call) -> [u16; 9] {
    match c {
        Call::Lash => [0x100, 0x080, 0x0C0, 0x060, 0x020, 0x030, 0x010, 0x07C, 0x1FF],
        Call::Pod => [0x010, 0x038, 0x06C, 0x0D6, 0x0D6, 0x0D6, 0x0FE, 0x07C, 0x038],
        Call::Spores => [0x044, 0x000, 0x111, 0x038, 0x07C, 0x038, 0x111, 0x000, 0x044],
        Call::Tendril => [0x018, 0x030, 0x030, 0x018, 0x00C, 0x006, 0x0C6, 0x0CC, 0x078],
        Call::Polyp => [0x101, 0x082, 0x092, 0x07C, 0x0D6, 0x07C, 0x010, 0x038, 0x0FE],
        Call::Eclipse => [0x038, 0x0FE, 0x0FE, 0x1FF, 0x1FF, 0x000, 0x092, 0x054, 0x010],
    }
}

pub(super) fn bits(rows: &[u16], w: i32, x: f32, y: f32, px: f32, col: Color) {
    let p = px / w as f32;
    for (j, r) in rows.iter().enumerate() {
        for i in 0..w {
            if r & (1 << (w - 1 - i)) != 0 {
                draw_rectangle(x + i as f32 * p, y + j as f32 * p, p + 0.4, p + 0.4, col);
            }
        }
    }
}

/// The sign for a call, `px` screen pixels across from its top-left corner.
pub fn icon(c: Call, x: f32, y: f32, px: f32, col: Color) {
    bits(&glyph(c), 9, x, y, px, col);
}

/// A signal in claws: the first `done` of them filled. Returns how wide it came out.
pub fn signal(ui: &Ui, c: Call, x: f32, y: f32, size: f32, done: usize, on: Color, off: Color) -> f32 {
    let r = size * ui.s * 0.5;
    let step = size * ui.s * 1.16;
    for (k, s) in c.signal().iter().enumerate() {
        let d = match s {
            Stroke::Up => vec2(0.0, -1.0),
            Stroke::Down => vec2(0.0, 1.0),
            Stroke::Left => vec2(-1.0, 0.0),
            Stroke::Right => vec2(1.0, 0.0),
        };
        let m = vec2(x + r + step * k as f32, y);
        let col = if k < done { on } else { off };
        // A claw: broad at the root, a notch bitten out behind.
        let (tip, a, b) = (m + d * r, m - d * r * 0.75 + d.perp() * r * 0.85, m - d * r * 0.75 - d.perp() * r * 0.85);
        let notch = m - d * r * 0.3;
        draw_triangle(tip, a, notch, col);
        draw_triangle(tip, b, notch, col);
    }
    step * c.signal().len() as f32
}

/// Over the game, in screen pixels (`ui.s` is the 720p scale).
pub fn draw(ui: &Ui, g: &Game, t: f32) {
    let sup = &g.support;
    if sup.slots.is_empty() {
        return;
    }
    let s = ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    let jam = g.jammed();
    let dim = Color::new(0.42, 0.42, 0.45, 1.0);
    if sup.open {
        let rh = 56.0 * s;
        let (w, h) = (430.0 * s, 52.0 * s + rh * sup.slots.len() as f32);
        // On the side you're not looking.
        let left = g.player.aim_pt.x > g.player.m.pos.x;
        let x = if left { sw * 0.5 - w - 60.0 * s } else { sw * 0.5 + 60.0 * s };
        let y = sh * 0.45 - h * 0.5;
        ui.panel(x, y, w, h);
        let shake = if sup.cough > 0.0 { (t * 70.0).sin() * 5.0 * s * sup.cough } else { 0.0 };
        let head = if sup.cough > 0.0 { sup.why } else if jam { "NOTHING BUT NOISE" } else { "SPEAK" };
        ui.shadow_text(head, x + 18.0 * s + shake, y + 33.0 * s, 20.0, if sup.cough > 0.0 || jam { BLOOD } else { TEAL }, &ui.bold);
        for (k, sl) in sup.slots.iter().enumerate() {
            let ry = y + 44.0 * s + rh * k as f32;
            let ready = sl.uses > 0 && sl.cool <= 0.0 && !jam;
            let n = if sl.call.signal().starts_with(&sup.typed) { sup.typed.len() } else { 0 };
            let live = ready && (n > 0 || sup.typed.is_empty());
            let col = if live { Color::from_hex(hue(sl.call)) } else { dim };
            icon(sl.call, x + 18.0 * s, ry + 8.0 * s, 32.0 * s, col);
            ui.shadow_text(sl.call.name(), x + 62.0 * s, ry + 20.0 * s, 18.0, if live { BONE } else { dim }, &ui.bold);
            let lit = if ready { Color::from_hex(hue(sl.call)) } else { dim };
            if jam {
                // Static where the signal should be.
                for i in 0..26 {
                    let h = crate::rng::hash2(i, k as i32, (t * 20.0) as u32) % 14;
                    draw_rectangle(x + (62.0 + i as f32 * 5.0) * s, ry + (44.0 - h as f32) * s, 3.0 * s, h as f32 * s, Color::new(0.6, 0.2, 0.2, 0.8));
                }
            } else {
                signal(ui, sl.call, x + 62.0 * s, ry + 36.0 * s, 17.0, n, lit, if live { Color::new(0.36, 0.33, 0.33, 1.0) } else { Color::new(0.24, 0.23, 0.24, 1.0) });
            }
            // What's left, and how long until the next.
            let rx = x + w - 20.0 * s;
            if sl.uses == 0 {
                let l = "NONE LEFT";
                ui.shadow_text(l, rx - ui.measure(l, 15.0, &ui.semi), ry + 28.0 * s, 15.0, dim, &ui.semi);
            } else if sl.cool > 0.0 {
                let l = format!("{:.0}s", sl.cool.ceil());
                ui.shadow_text(&l, rx - ui.measure(&l, 18.0, &ui.semi), ry + 22.0 * s, 18.0, dim, &ui.semi);
                let f = 1.0 - sl.cool / sl.call.cooldown();
                draw_rectangle(rx - 90.0 * s, ry + 32.0 * s, 90.0 * s, 4.0 * s, Color::new(0.15, 0.13, 0.14, 1.0));
                draw_rectangle(rx - 90.0 * s, ry + 32.0 * s, 90.0 * s * f, 4.0 * s, TEAL_DIM);
            } else {
                for u in 0..sl.uses {
                    let ux = rx - 5.0 * s - 13.0 * s * u as f32;
                    draw_triangle(vec2(ux - 5.0 * s, ry + 14.0 * s), vec2(ux + 5.0 * s, ry + 14.0 * s), vec2(ux, ry + 28.0 * s), lit);
                }
            }
        }
        return;
    }
    if let Some(c) = sup.armed {
        let l = format!("{}   LMB throws it, RMB puts it away", c.name());
        let w = ui.measure(&l, 20.0, &ui.bold);
        let (x, y) = (sw * 0.5 - w * 0.5, sh * 0.70);
        draw_rectangle(x - 46.0 * s, y - 23.0 * s, w + 62.0 * s, 32.0 * s, Color::new(0.03, 0.01, 0.02, 0.62));
        let k = 0.7 + 0.3 * (t * 9.0).sin();
        let h = Color::from_hex(hue(c));
        icon(c, x - 36.0 * s, y - 19.0 * s, 24.0 * s, Color::new(h.r * k, h.g * k, h.b * k, 1.0));
        ui.shadow_text(&l, x, y, 20.0, BONE, &ui.bold);
    }
    // Shut: what's ready, small, over the news.
    let n = sup.slots.len() as f32;
    let y = sh - 58.0 * s;
    let x0 = sw - 24.0 * s - n * 32.0 * s;
    let key = if jam { "JAMMED" } else if sup.key.is_empty() { "X" } else { sup.key };
    let kw = ui.measure(key, 15.0, &ui.semi);
    ui.shadow_text(key, x0 - kw - 10.0 * s, y + 17.0 * s, 15.0, if jam { BLOOD } else { Color::new(0.6, 0.6, 0.62, 1.0) }, &ui.semi);
    for (k, sl) in sup.slots.iter().enumerate() {
        let x = x0 + k as f32 * 32.0 * s;
        let ready = sl.uses > 0 && sl.cool <= 0.0 && !jam;
        draw_rectangle(x - 3.0 * s, y - 3.0 * s, 28.0 * s, 28.0 * s, Color::new(0.0, 0.0, 0.0, 0.45));
        icon(sl.call, x, y, 22.0 * s, if ready { Color::from_hex(hue(sl.call)) } else { Color::new(0.33, 0.33, 0.36, 1.0) });
        if sl.uses > 0 && sl.cool > 0.0 {
            let f = 1.0 - sl.cool / sl.call.cooldown();
            draw_rectangle(x - 3.0 * s, y + 23.0 * s, 28.0 * s * f, 2.0 * s, TEAL);
        }
    }
}
