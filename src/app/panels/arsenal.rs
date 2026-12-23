//! HUD for `sim/arsenal.rs`, `sim/hunt.rs` and `sim/lab.rs`: the sense's meter and marks, what's
//! in your hand and how much of it is left, and the sandbox's shelves.

use crate::app::ui::{Ui, BLOOD, BONE, TEAL};
use crate::sim::arsenal::ArmK;
use crate::sim::game::Game;
use crate::sim::hunt::{Part, LEAST, MARKS};
use crate::sim::player::Held;
use crate::sim::rival::RKind;
use crate::sim::toys::{Toy, SHELVES};
use macroquad::prelude::*;

/// Over the game, in screen pixels (`ui.s` is the 720p scale).
pub fn draw(ui: &Ui, g: &Game, t: f32) {
    let s = ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    if !g.player.alive() {
        return;
    }
    let se = &g.arsenal.sense;
    // The meter, on the end of the force bar.
    let (x, y) = (24.0 * s + 264.0 * s, 22.0 * s + 21.0 * s);
    let ready = se.meter >= LEAST;
    let red = Color::new(0.93, 0.2, 0.24, 1.0);
    let dim = Color::new(0.45, 0.3, 0.32, 1.0);
    let w = ui.shadow_text("SENSE", x, y + 9.0 * s, 16.0, if ready { red } else { dim }, &ui.semi) + 8.0 * s;
    let bw = 92.0 * s;
    draw_rectangle(x + w - 1.0 * s, y - 1.0 * s, bw + 2.0 * s, 10.0 * s, Color::new(0.05, 0.02, 0.03, 0.85));
    let beat = if se.fed_t < 0.35 { 1.0 - se.fed_t / 0.35 } else { 0.0 };
    let c = if ready { red } else { dim };
    draw_rectangle(x + w, y, bw * se.meter, 8.0 * s, Color::new((c.r + beat * 0.3).min(1.0), c.g + beat * 0.5, c.b + beat * 0.5, 1.0));
    draw_line(x + w + bw * LEAST, y - 1.0 * s, x + w + bw * LEAST, y + 9.0 * s, 1.0 * s, Color::new(0.0, 0.0, 0.0, 0.7));
    ui.shadow_text(se.key, x + w + bw + 8.0 * s, y + 9.0 * s, 14.0, Color::new(0.6, 0.6, 0.62, 1.0), &ui.med);

    if se.on {
        let k = se.k;
        let cy = sh * 0.155;
        // A tooth for each mark, the ones made bloody and named.
        let gap = 62.0 * s;
        let x0 = sw * 0.5 - gap * (MARKS as f32 - 1.0) * 0.5;
        for i in 0..MARKS {
            let cx = x0 + gap * i as f32;
            let m = se.marks.get(i);
            let col = match m {
                Some(m) if m.ok => Color::new(red.r, red.g, red.b, k),
                Some(_) => Color::new(0.5, 0.5, 0.52, k),
                None => Color::new(0.75, 0.78, 0.78, 0.35 * k),
            };
            let r = if m.is_some() { 10.0 } else { 7.0 } * s;
            draw_triangle(vec2(cx - r, cy - r), vec2(cx + r, cy - r), vec2(cx, cy + r * 1.3), col);
            if let Some(m) = m {
                ui.center(m.part.name(), cx, cy + 30.0 * s, 16.0, Color::new(1.0, 0.9, 0.86, k), &ui.semi);
            }
        }
        let bw = gap * MARKS as f32;
        draw_rectangle(sw * 0.5 - bw * 0.5, cy - 24.0 * s, bw, 4.0 * s, Color::new(0.1, 0.05, 0.05, 0.8 * k));
        draw_rectangle(sw * 0.5 - bw * 0.5 * se.meter, cy - 24.0 * s, bw * se.meter, 4.0 * s, Color::new(red.r, red.g, red.b, k));
        let parts = se.marks.iter().fold(0u8, |a, m| a | 1 << m.part as u8).count_ones();
        let line = if se.marks.is_empty() {
            "Draw the cursor over a head, an arm, a leg, a belly.".to_string()
        } else if se.marks.len() >= 2 && parts == 1 {
            let n = match se.marks[0].part {
                Part::Head => "heads",
                Part::Arm => "arms",
                Part::Leg => "legs",
                Part::Gut => "bellies",
            };
            format!("Let go of {} to take them.   All {}: a mixture's worth more.", se.key, n)
        } else {
            format!("Let go of {} to take them.   RMB: not that one.", se.key)
        };
        ui.center(&line, sw * 0.5, cy + 56.0 * s, 18.0, Color::new(BONE.r, BONE.g, BONE.b, 0.95 * k), &ui.med);
    }

    // What's in your hand: how much of it is left (what it does is in the hint underneath).
    if let Held::Arm { kind, hp } = g.player.held {
        let (x, y) = (24.0 * s, sh - 64.0 * s - if g.player.gun.is_some() { 22.0 * s } else { 0.0 });
        let w = ui.shadow_text(kind.name(), x, y, 20.0, BONE, &ui.bold) + 12.0 * s;
        let n = kind.wear();
        if kind == ArmK::Saw {
            draw_rectangle(x + w, y - 10.0 * s, 110.0 * s, 7.0 * s, Color::new(0.1, 0.08, 0.06, 0.85));
            draw_rectangle(x + w, y - 10.0 * s, 110.0 * s * hp as f32 / n as f32, 7.0 * s, Color::new(0.9, 0.5, 0.15, 1.0));
        } else {
            for i in 0..n {
                let c = if i >= hp { Color::new(0.25, 0.25, 0.27, 0.8) } else if hp <= 1 && (t * 6.0).sin() > 0.0 { BLOOD } else { BONE };
                draw_rectangle(x + w + i as f32 * 9.0 * s, y - 12.0 * s, 6.0 * s, 11.0 * s, c);
            }
        }
    }

    if g.arsenal.lab.frozen {
        ui.center("TIME STOPPED", sw * 0.5, 70.0 * s, 22.0, Color::new(0.7, 0.85, 1.0, 0.7 + 0.3 * (t * 2.0).sin()), &ui.bold);
    }
}

/// The hint line while you're holding a found weapon.
pub fn hint(kind: ArmK, slam: &str, drop: &str) -> String {
    let (l, r, q) = kind.uses();
    format!("LMB {}   RMB {}   {} {}   {} put it down", l, r, slam, q, drop)
}

/// The sandbox's shelves: everything at once, and what the cursor's on explained. Returns the toy
/// under the cursor.
pub fn shelves(ui: &Ui, g: &Game, sel: usize, list: &[RKind], pick: usize, mouse: Vec2) -> Option<usize> {
    let s = ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    let (cw, rh) = (190.0 * s, 31.0 * s);
    let rows = SHELVES.iter().map(|x| x.1.len()).max().unwrap_or(0) as f32;
    let (w, h) = (cw * SHELVES.len() as f32 + 32.0 * s, rh * rows + 104.0 * s);
    let (x0, y0) = (sw * 0.5 - w * 0.5, sh * 0.5 - h * 0.5);
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.35));
    ui.panel(x0, y0, w, h);
    let mut hover = None;
    let mut n = 0;
    for (c, (head, toys)) in SHELVES.iter().enumerate() {
        let x = x0 + 18.0 * s + c as f32 * cw;
        ui.shadow_text(head, x, y0 + 32.0 * s, 17.0, TEAL, &ui.bold);
        for (r, t) in toys.iter().enumerate() {
            let y = y0 + 44.0 * s + r as f32 * rh;
            let over = mouse.x >= x - 6.0 * s && mouse.x < x + cw - 12.0 * s && mouse.y >= y && mouse.y < y + rh;
            if over {
                hover = Some(n);
            }
            if over || n == sel {
                draw_rectangle(x - 6.0 * s, y + 2.0 * s, cw - 12.0 * s, rh - 4.0 * s, if over { Color::new(0.45, 0.06, 0.1, 0.85) } else { Color::new(0.1, 0.3, 0.28, 0.6) });
            }
            let mut tx = x;
            if let Toy::Serum(k) = t {
                let c = k.color();
                draw_circle(x + 5.0 * s, y + rh * 0.5, 4.5 * s, Color::from_rgba((c >> 16) as u8, (c >> 8) as u8, c as u8, 255));
                tx += 16.0 * s;
            }
            let on = *t == Toy::God && g.god || *t == Toy::Freeze && g.arsenal.lab.frozen;
            let name = match t {
                Toy::Supe => list.get(pick % list.len().max(1)).map(|k| format!("SUPE: {}", k.name())).unwrap_or("DROP A SUPE".into()),
                Toy::Gas => "THE GAS MAIN".into(),
                t => format!("{}{}", t.name(), if on { " (ON)" } else { "" }),
            };
            ui.shadow_text(&name, tx, y + 21.0 * s, 17.0, if over || n == sel { WHITE } else { BONE }, &ui.semi);
            n += 1;
        }
    }
    let t = Toy::ALL[hover.unwrap_or(sel)];
    ui.shadow_text(t.hint(), x0 + 18.0 * s, y0 + h - 34.0 * s, 18.0, BONE, &ui.med);
    ui.shadow_text("Click to take it in hand. T or the middle button uses it at the cursor. TAB shuts this.", x0 + 18.0 * s, y0 + h - 13.0 * s, 14.0, Color::new(0.62, 0.62, 0.62, 1.0), &ui.med);
    hover
}
