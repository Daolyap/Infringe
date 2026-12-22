//! HUD for `sim/heist.rs`: the job laid out along the bottom, the clock, and what you've found.

use crate::app::ui::*;
use crate::sim::game::Game;
use macroquad::prelude::*;

const GOLD: Color = Color::new(1.0, 0.8, 0.4, 0.95);

/// Over the game, in screen pixels (`ui.s` is the 720p scale).
pub fn draw(ui: &Ui, g: &Game, t: f32) {
    if g.ops.cases.is_empty() && g.ops.extras.is_empty() {
        return;
    }
    finds(ui, g);
    letters(ui, g, t);
    job(ui, g, t);
}

/// Under the objectives: opportunities, once you've seen them.
fn finds(ui: &Ui, g: &Game) {
    let s = ui.s;
    let rx = screen_width() - 24.0 * s;
    let Some(d) = &g.dir else { return };
    let mut y = (106.0 + if d.done { 0.0 } else { 20.0 } + 19.0 * d.def.goals.len() as f32) * s;
    for e in g.ops.extras.iter().filter(|e| e.found) {
        let (line, c) = if e.done {
            (format!("{}   done", e.k.ask()), TEAL)
        } else if e.lost {
            ("The informer got away".to_string(), Color::new(0.55, 0.5, 0.5, 1.0))
        } else {
            (format!("{}   +{}", e.k.ask(), e.k.souls()), GOLD)
        };
        let w = ui.measure(&line, 15.0, &ui.med);
        ui.shadow_text(&line, rx - w, y, 15.0, c, &ui.med);
        y += 18.0 * s;
    }
    let n = g.ops.hidden();
    if n > 0 {
        let line = if n == 1 { "Something else is here, if you look".to_string() } else { format!("{} other things are here, if you look", n) };
        let w = ui.measure(&line, 14.0, &ui.med);
        ui.shadow_text(&line, rx - w, y, 14.0, Color::new(0.62, 0.58, 0.5, 1.0), &ui.med);
    }
}

fn to_screen(g: &Game, at: Vec2) -> Vec2 {
    let (sw, sh) = (screen_width(), screen_height());
    let k = (sw / crate::VIEW_W as f32).min(sh / crate::VIEW_H as f32);
    let (wx, wy) = crate::render::origin(g, Vec2::ZERO);
    vec2((sw - crate::VIEW_W as f32 * k) * 0.5 + (at.x - wx as f32) * k, (sh - crate::VIEW_H as f32 * k) * 0.5 + (at.y - wy as f32) * k)
}

/// A letter over each case you know the room of.
fn letters(ui: &Ui, g: &Game, t: f32) {
    let s = ui.s;
    for k in g.ops.cases.iter().filter(|k| k.cased && !k.taken) {
        let p = to_screen(g, k.pos - vec2(0.0, 34.0)) + vec2(0.0, (t * 3.0 + k.pos.x).sin() * 2.0 * s);
        if p.x < 0.0 || p.x > screen_width() || p.y < 60.0 * s || p.y > screen_height() - 90.0 * s {
            continue;
        }
        let c = if k.job { TEAL } else { GOLD };
        draw_circle(p.x, p.y, 11.0 * s, Color::new(0.02, 0.05, 0.06, 0.85));
        draw_circle_lines(p.x, p.y, 11.0 * s, 2.0 * s, c);
        ui.center(&k.letter.to_string(), p.x, p.y + 6.0 * s, 17.0, c, &ui.bold);
    }
}

/// The street the job's on: its roofs, where the glass is, where the ship will be, and you.
fn job(ui: &Ui, g: &Game, t: f32) {
    let Some(h) = &g.ops.heist else { return };
    if h.away || h.lost || g.banner.is_some() && h.left.is_none() {
        return;
    }
    let s = ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    let w = 470.0 * s;
    let (x, y) = (sw * 0.52 - w * 0.5, sh - 40.0 * s);
    let (a, b) = h.span;
    let k = w / (b - a);
    let px = |wx: f32| x + (wx.clamp(a, b) - a) * k;
    let gy = g.ground();
    let up = |wy: f32| y - (gy - wy).clamp(-20.0, 420.0) * 0.105 * s;
    draw_rectangle(x - 14.0 * s, y - 52.0 * s, w + 28.0 * s, 62.0 * s, Color::new(0.03, 0.01, 0.02, 0.66));
    for b in g.world.buildings.iter().filter(|q| q.x1 as f32 > a && (q.x0 as f32) < b && !q.toppled) {
        let (l, r) = (px(b.x0 as f32), px(b.x1 as f32));
        let top = up((b.ground - b.storeys as i32 * b.storey_h) as f32);
        draw_rectangle(l, top, (r - l - 1.0 * s).max(1.0), y - top, Color::new(0.36, 0.24, 0.23, 0.9));
    }
    draw_rectangle(x, y, w, 2.0 * s, Color::new(0.7, 0.62, 0.55, 0.9));
    for c in g.ops.cases.iter().filter(|c| c.job) {
        let cx = px(c.pos.x);
        if c.taken {
            let cy = up(c.pos.y) - 5.0 * s;
            draw_line(cx - 4.0 * s, cy - 4.0 * s, cx + 4.0 * s, cy + 4.0 * s, 2.0 * s, Color::new(0.6, 0.5, 0.5, 0.9));
            draw_line(cx - 4.0 * s, cy + 4.0 * s, cx + 4.0 * s, cy - 4.0 * s, 2.0 * s, Color::new(0.6, 0.5, 0.5, 0.9));
        } else if c.cased {
            // You know the floor.
            let cy = up(c.pos.y) - 4.0 * s;
            draw_rectangle(cx - 3.0 * s, cy - 4.0 * s, 6.0 * s, 8.0 * s, TEAL);
            ui.center(&c.letter.to_string(), cx, y - 38.0 * s, 14.0, TEAL, &ui.bold);
        } else {
            let blink = 0.55 + 0.35 * (t * 3.0 + c.pos.x).sin();
            ui.center("?", cx, y - 4.0 * s, 20.0, Color::new(1.0, 0.8, 0.4, blink), &ui.bold);
            ui.center(&c.letter.to_string(), cx, y - 38.0 * s, 14.0, Color::new(0.75, 0.7, 0.66, 0.9), &ui.bold);
        }
    }
    // The ship's place.
    let sx = px(h.ship.x);
    let sy = y - 26.0 * s;
    draw_triangle(vec2(sx - 9.0 * s, sy), vec2(sx + 9.0 * s, sy), vec2(sx, sy + 5.0 * s), TEAL);
    draw_rectangle(sx - 0.75 * s, sy + 4.0 * s, 1.5 * s, y - sy - 4.0 * s, Color::new(TEAL.r, TEAL.g, TEAL.b, 0.35 + 0.25 * (t * 4.0).sin()));
    ui.center("SHIP", sx, y - 38.0 * s, 12.0, TEAL, &ui.semi);
    // You.
    let you = g.player.m.pos;
    let (ux, uy) = (px(you.x), up(you.y));
    draw_triangle(vec2(ux, uy - 1.0 * s), vec2(ux - 5.0 * s, uy - 11.0 * s), vec2(ux + 5.0 * s, uy - 11.0 * s), WHITE);
    // The clock, in its own box at the end: what it will be, then what it is.
    let bx = x + w + 22.0 * s;
    draw_rectangle(bx, y - 52.0 * s, 132.0 * s, 62.0 * s, Color::new(0.03, 0.01, 0.02, 0.72));
    let mid = bx + 66.0 * s;
    let clock = |v: f32| format!("{}:{:02}", v.max(0.0).ceil() as i32 / 60, v.max(0.0).ceil() as i32 % 60);
    let Some(left) = h.left else {
        ui.center(&format!("ANY {} OF {}", h.need, g.ops.cases.iter().filter(|c| c.job).count()), mid, y - 34.0 * s, 16.0, TEAL, &ui.semi);
        ui.center(&clock(h.total), mid, y + 1.0 * s, 32.0, Color::new(0.62, 0.58, 0.55, 1.0), &ui.bold);
        return;
    };
    let hot = left < 15.0;
    let beat = if hot { ((t * 7.0).sin() * 0.5 + 0.5) * 5.0 } else { 0.0 };
    let c = if left < 10.0 { Color::new(1.0, 0.25, 0.2, 1.0) } else if hot { Color::new(1.0, 0.6, 0.3, 1.0) } else { BONE };
    let on = h.got >= h.need;
    ui.center(&if on { "TO THE SHIP".to_string() } else { format!("{} OF {}", h.got, h.need) }, mid, y - 34.0 * s, 16.0, if on { TEAL } else { GOLD }, &ui.bold);
    ui.center(&clock(left), mid, y + 5.0 * s, 42.0 + beat, c, &ui.bold);
    let f = (left / h.total).clamp(0.0, 1.0);
    draw_rectangle(x - 14.0 * s, y - 55.0 * s, (w + 28.0 * s) * f, 3.0 * s, c);
}
