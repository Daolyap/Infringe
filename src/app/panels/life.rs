//! HUD for `sim/life.rs`: what strangers say, what E offers, the organs you're carrying, the
//! trophy you're wearing; and the trophies on the ship.

use crate::app::ui::*;
use crate::render::life::organ_px;
use crate::sim::game::Game;
use crate::sim::life::diet::Organ;
use crate::sim::life::trophy;
use crate::sim::profile::Profile;
use crate::sim::rival::RKind;
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static PICS: RefCell<HashMap<String, Texture2D>> = RefCell::new(HashMap::new());
}

/// A small picture, drawn once and kept.
fn pic(id: &str, make: impl Fn() -> (u16, Vec<u32>)) -> Texture2D {
    PICS.with(|p| {
        p.borrow_mut()
            .entry(id.into())
            .or_insert_with(|| {
                let (w, px) = make();
                let bytes: Vec<u8> = px.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8, (c >> 24) as u8]).collect();
                let t = Texture2D::from_rgba8(w, (px.len() / w as usize) as u16, &bytes);
                t.set_filter(FilterMode::Nearest);
                t
            })
            .clone()
    })
}

fn organ_pic(o: Organ) -> Texture2D {
    pic(o.id(), || (13, organ_px(o).iter().flatten().copied().collect()))
}

/// The trophy, on nothing.
fn trophy_pic(k: RKind) -> Texture2D {
    pic(&format!("t_{}", k.id()), || {
        use crate::render::draw::Canvas;
        const KEY: u32 = 0x010203;
        let mut c = Canvas::new(32, 32);
        c.px.iter_mut().for_each(|p| *p = KEY);
        crate::render::life::trophy(&mut c, vec2(16.0, 16.0), k, 11.0);
        (32, c.px.iter().map(|p| if *p & 0xffffff == KEY { 0 } else { 0xff00_0000 | *p }).collect())
    })
}

fn put(t: &Texture2D, x: f32, y: f32, w: f32, c: Color) {
    draw_texture_ex(t, x, y, c, DrawTextureParams { dest_size: Some(vec2(w, w)), ..Default::default() });
}

fn at_screen(g: &Game, a: Vec2) -> Vec2 {
    let (sw, sh) = (screen_width(), screen_height());
    let scale = (sw / crate::VIEW_W as f32).min(sh / crate::VIEW_H as f32);
    let (wx, wy) = crate::render::origin(g, Vec2::ZERO);
    vec2((sw - crate::VIEW_W as f32 * scale) * 0.5 + (a.x - wx as f32) * scale, (sh - crate::VIEW_H as f32 * scale) * 0.5 + (a.y - wy as f32) * scale)
}

const PAPER: Color = Color::new(0.95, 0.93, 0.86, 0.96);
const INK: Color = Color::new(0.09, 0.07, 0.08, 1.0);

/// What they're saying: print, like everything else the town says.
fn bubbles(ui: &Ui, g: &Game) {
    let Some(sc) = &g.life.scene else { return };
    let s = ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    for b in sc.bubbles.iter() {
        let head = match b.prop {
            Some(i) => g.life.props[i].at - vec2(0.0, 24.0),
            None => match g.people.list.iter().find(|p| p.id == b.who) {
                Some(p) => p.head() - vec2(0.0, 7.0),
                None => continue,
            },
        };
        let tip = at_screen(g, head);
        if tip.x < -60.0 * s || tip.x > sw + 60.0 * s {
            continue;
        }
        let grow = (b.t / 0.09).min(1.0);
        let a = ((b.dur - b.t) / 0.15).clamp(0.0, 1.0);
        let shown: String = b.text.chars().take((b.t * 55.0) as usize + 1).collect();
        let size = 19.0;
        let full = ui.wrap(&b.text, 250.0 * s, size, &ui.semi);
        let w = full.iter().map(|l| ui.measure(l, size, &ui.semi)).fold(0.0, f32::max) + 22.0 * s;
        let lh = 21.0 * s * ui.ts;
        let h = full.len() as f32 * lh + 12.0 * s;
        let x = (tip.x - w * 0.5).clamp(12.0 * s, sw - w - 12.0 * s);
        let y = (tip.y - h - 14.0 * s).clamp(150.0 * s, sh - 120.0 * s);
        let (w2, h2) = (w * grow, h * grow);
        let (x2, y2) = (x + (w - w2) * 0.5, y + h - h2);
        let ink = Color::new(INK.r, INK.g, INK.b, a);
        let paper = Color::new(PAPER.r, PAPER.g, PAPER.b, PAPER.a * a);
        let m = 2.0 * s;
        // Cut corners: a rectangle and two bars, outlined in ink, and a tail to the mouth.
        for (o, c) in [(m, ink), (0.0, paper)] {
            draw_rectangle(x2 - o, y2 + 4.0 * s - o, w2 + 2.0 * o, h2 - 8.0 * s + 2.0 * o, c);
            draw_rectangle(x2 + 4.0 * s - o, y2 - o, w2 - 8.0 * s + 2.0 * o, h2 + 2.0 * o, c);
        }
        if tip.y > y + h {
            let tx = tip.x.clamp(x + 16.0 * s, x + w - 16.0 * s);
            draw_triangle(vec2(tx - 9.0 * s, y + h - 1.0), vec2(tx + 9.0 * s, y + h - 1.0), vec2(tip.x, tip.y), ink);
            draw_triangle(vec2(tx - 6.0 * s, y + h - 2.0 * s), vec2(tx + 6.0 * s, y + h - 2.0 * s), vec2(tip.x, tip.y - 4.0 * s), paper);
        }
        if grow >= 1.0 {
            for (i, l) in ui.wrap(&shown, 250.0 * s, size, &ui.semi).iter().enumerate() {
                ui.text(l, x + 11.0 * s, y + 6.0 * s + lh * (i as f32 + 0.76), size, ink, &ui.semi);
            }
        }
    }
    // Voices, further along: which way.
    if !sc.met && sc.over.is_none() {
        let p = at_screen(g, sc.at - vec2(0.0, 40.0));
        let d = (g.player.chest() - sc.at).length();
        if (p.x < 0.0 || p.x > sw) && d < 760.0 {
            let right = p.x > sw;
            let bob = (ui.t * 3.0).sin() * 3.0 * s;
            let (w, h) = (46.0 * s, 30.0 * s);
            let x = if right { sw - w - 22.0 * s } else { 22.0 * s } + bob;
            let y = sh * 0.52;
            draw_rectangle(x - 2.0 * s, y - 2.0 * s, w + 4.0 * s, h + 4.0 * s, INK);
            draw_rectangle(x, y, w, h, PAPER);
            let e = if right { x + w } else { x };
            let k = if right { 1.0 } else { -1.0 };
            draw_triangle(vec2(e, y + 7.0 * s), vec2(e, y + h - 7.0 * s), vec2(e + k * 11.0 * s, y + h * 0.5), PAPER);
            for i in 0..3 {
                let up = ((ui.t * 5.0 - i as f32 * 0.8).sin()).max(0.0) * 3.0 * s;
                draw_circle(x + (13.0 + 10.0 * i as f32) * s, y + h * 0.5 - up, 3.0 * s, INK);
            }
        }
    }
}

/// The offer: over their head, with the key in a cap.
fn offer(ui: &Ui, g: &Game) {
    let Some(o) = &g.life.offer else { return };
    let s = ui.s;
    let at = at_screen(g, o.at + vec2(0.0, 26.0));
    let w = ui.measure(&o.text, 21.0, &ui.bold);
    let y = (at.y + 26.0 * s).min(screen_height() - 74.0 * s);
    let x = (at.x - (w + 38.0 * s) * 0.5).clamp(12.0 * s, screen_width() - w - 60.0 * s);
    draw_rectangle(x - 6.0 * s, y - 21.0 * s, w + 50.0 * s, 30.0 * s, Color::new(0.03, 0.01, 0.02, 0.72));
    let pulse = 0.8 + 0.2 * (ui.t * 5.0).sin();
    draw_rectangle(x, y - 17.0 * s, 24.0 * s, 22.0 * s, Color::new(TEAL.r, TEAL.g, TEAL.b, pulse));
    let k = if g.life.use_key.is_empty() { "E" } else { g.life.use_key };
    let kw = ui.measure(k, 18.0, &ui.bold);
    ui.text(k, x + 12.0 * s - kw * 0.5, y, 18.0, INK, &ui.bold);
    ui.shadow_text(&o.text, x + 34.0 * s, y, 21.0, BONE, &ui.bold);
}

/// The organs, beside the vitals: newest on the right, the next to go fading on the left.
fn organs(ui: &Ui, g: &Game) {
    let s = ui.s;
    let l = &g.life;
    let (x0, y0) = (356.0 * s, 16.0 * s);
    let sz = 26.0 * s;
    let mut x = x0;
    if !l.organs.is_empty() {
        for i in 0..crate::sim::life::diet::FULL {
            let c = vec2(x + sz * 0.5, y0 + sz * 0.5);
            draw_circle(c.x, c.y, sz * 0.66, Color::new(0.0, 0.0, 0.0, 0.6));
            draw_circle_lines(c.x, c.y, sz * 0.66, 1.5 * s, Color::new(0.75, 0.4, 0.4, 0.7));
            if let Some(o) = l.organs.get(i) {
                let newest = i + 1 == l.organs.len();
                let pop = if newest && l.organ_t > 4.2 { 1.0 + (l.organ_t - 4.2) * 2.0 } else { 1.0 + 0.04 * (ui.t * 3.0 + i as f32).sin() };
                let next = i == 0 && l.organs.len() == crate::sim::life::diet::FULL;
                let w = sz * pop;
                put(&organ_pic(*o), c.x - w * 0.5, c.y - w * 0.5, w, Color::new(1.0, 1.0, 1.0, if next { 0.55 } else { 1.0 }));
            }
            x += sz + 13.0 * s;
        }
        x += 6.0 * s;
    }
    // The trophy, filling back up.
    if let Some(k) = l.trophy.kind {
        let c = vec2(x + sz * 0.5, y0 + sz * 0.5);
        let ready = if l.trophy.full > 0.0 { 1.0 - l.trophy.cool / l.trophy.full } else { 1.0 };
        let (_, col, _) = k.colors();
        let col = Color::from_hex(col);
        let r = sz * 0.7;
        draw_rectangle(c.x - r, c.y - r, r * 2.0, r * 2.0, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_rectangle_lines(c.x - r, c.y - r, r * 2.0, r * 2.0, 2.0 * s, Color::new(col.r, col.g, col.b, if ready >= 1.0 { 0.9 } else { 0.35 }));
        let w = sz * 1.25 * (1.0 + l.trophy.fired * 0.5);
        put(&trophy_pic(k), c.x - w * 0.5, c.y - w * 0.5, w, Color::new(1.0, 1.0, 1.0, if ready >= 1.0 { 1.0 } else { 0.45 }));
        if ready < 1.0 {
            draw_rectangle(c.x - r, c.y + r + 3.0 * s, r * 2.0 * ready, 3.0 * s, col);
        }
    }
    // What the last one does, for a few seconds.
    if l.organ_t > 0.0 && g.banner.is_none() {
        if let Some(o) = l.organs.last() {
            let a = l.organ_t.min(1.0);
            ui.shadow_text(o.name(), x0, y0 + 50.0 * s, 17.0, Color::new(1.0, 0.7, 0.62, a), &ui.bold);
            let w = ui.measure(o.name(), 17.0, &ui.bold);
            ui.shadow_text(o.desc(), x0 + w + 10.0 * s, y0 + 50.0 * s, 16.0, Color::new(BONE.r, BONE.g, BONE.b, a), &ui.med);
        }
    }
    if l.cover > 0.0 {
        ui.shadow_text(&format!("NOBODY'S LOOKING  {:.0}", l.cover.ceil()), 24.0 * s, screen_height() - 134.0 * s, 17.0, TEAL, &ui.semi);
    }
    // The one in your hand: worth eating?
    if let Some(o) = g.in_hand() {
        let y = screen_height() - if g.player.gun.is_some() { 88.0 } else { 66.0 } * s;
        let x = 24.0 * s;
        let have = g.has_organ(o);
        put(&organ_pic(o), x, y - 17.0 * s, 24.0 * s, WHITE);
        let w = ui.shadow_text(o.name(), x + 32.0 * s, y, 18.0, Color::new(1.0, 0.7, 0.62, 1.0), &ui.bold);
        let more = if have { "You have this one. Eating it keeps it longest.".into() } else if l.organs.len() == crate::sim::life::diet::FULL { format!("{} Pushes out {}.", o.desc(), l.organs[0].name()) } else { o.desc().to_string() };
        ui.shadow_text(&more, x + 42.0 * s + w, y, 17.0, BONE, &ui.med);
    }
}

/// Over the game, in screen pixels (`ui.s` is the 720p scale).
pub fn draw(ui: &Ui, g: &Game, _t: f32) {
    bubbles(ui, g);
    offer(ui, g);
    organs(ui, g);
}

/// The trophy of the supe picked out on the POWERS screen: what it does, and whether you're
/// wearing it. T (or X on the pad), or a click on it, puts it on or takes it off. True if changed.
pub fn trophy_card(ui: &Ui, p: &mut Profile, k: RKind, x: f32, y: f32, w: f32) -> bool {
    let s = ui.s;
    let (name, does) = trophy::about(k);
    if name.is_empty() {
        return false;
    }
    let on = p.memory_trophy.as_deref() == Some(k.id());
    let (mx, my) = mouse_position();
    let h = 84.0 * s;
    let over = mx >= x && mx <= x + w && my >= y && my <= y + h;
    draw_rectangle(x, y, w, h, Color::new(0.03, 0.01, 0.03, if over { 0.85 } else { 0.62 }));
    draw_rectangle(x, y, 3.0 * s, h, if on { TEAL } else { Color::new(0.5, 0.3, 0.3, 1.0) });
    let sz = 64.0 * s;
    let bob = if on { (ui.t * 2.5).sin() * 2.0 * s } else { 0.0 };
    put(&trophy_pic(k), x + 12.0 * s, y + 10.0 * s + bob, sz, WHITE);
    let tx = x + sz + 24.0 * s;
    ui.shadow_text(name, tx, y + 24.0 * s, 20.0, BONE, &ui.bold);
    for (i, l) in ui.wrap(does, w - sz - 34.0 * s, 17.0, &ui.med).iter().take(2).enumerate() {
        ui.shadow_text(l, tx, y + 43.0 * s + i as f32 * 17.0 * s, 17.0, BONE, &ui.med);
    }
    let line = if on { "WORN. T TO TAKE IT OFF" } else { "T TO WEAR IT (one at a time)" };
    ui.shadow_text(line, tx, y + 77.0 * s, 15.0, if on { TEAL } else { Color::new(0.85, 0.65, 0.5, 1.0) }, &ui.semi);
    if is_key_pressed(KeyCode::T) || crate::app::pad::pressed(crate::app::pad::X) || over && is_mouse_button_pressed(MouseButton::Left) {
        p.memory_trophy = if on { None } else { Some(k.id().into()) };
        return true;
    }
    false
}

/// What a district thinks of you, on the free descent screen.
pub fn remembers(ui: &Ui, p: &Profile, d: crate::sim::gen::District, x: f32, y: f32) {
    let t = p.memory_town.get(d.id()).cloned().unwrap_or_default();
    let c = if t.weight >= 35.0 { Color::new(0.95, 0.55, 0.45, 1.0) } else { Color::new(0.78, 0.7, 0.66, 1.0) };
    ui.shadow_text(crate::sim::life::memory::feeling(&t), x, y, 16.0, c, &ui.med);
}
