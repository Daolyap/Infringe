//! The visor: a living HUD. Health is an organ that pulses faster as it empties; wanted stars
//! are eyes that open; prompts are glyphs that grow in.

use super::keys;
use super::ui::*;
use crate::sim::game::Game;
use crate::sim::player::{Held, PState};
use crate::sim::rival::{QteKind, QteWhat, RState};
use macroquad::prelude::*;

fn organ_bar(ui: &Ui, x: f32, y: f32, w: f32, h: f32, k: f32, col: Color, t: f32, beat: f32) {
    let s = ui.s;
    draw_rectangle(x - 2.0 * s, y - 2.0 * s, w + 4.0 * s, h + 4.0 * s, Color::new(0.0, 0.0, 0.0, 0.6));
    draw_rectangle(x, y, w, h, Color::new(col.r * 0.2, col.g * 0.2, col.b * 0.2, 0.9));
    // Fill made of cells that swell with the pulse.
    let n = 28;
    let cw = w / n as f32;
    for i in 0..n {
        let f = (i as f32 + 0.5) / n as f32;
        if f > k {
            break;
        }
        let swell = ((t * beat * 6.0 - i as f32 * 0.35).sin() * 0.5 + 0.5) * 0.25;
        let hh = h * (0.75 + swell);
        draw_rectangle(x + i as f32 * cw + 0.5 * s, y + (h - hh) * 0.5, cw - 1.0 * s, hh, col);
    }
    draw_rectangle_lines(x, y, w, h, 1.5 * s, Color::new(col.r, col.g, col.b, 0.6));
}

fn eye(ui: &Ui, cx: f32, cy: f32, r: f32, open: f32, col: Color) {
    let s = ui.s;
    let h = r * 0.55 * open.max(0.08);
    // Almond.
    let steps = 16;
    for i in 0..steps {
        let a0 = i as f32 / steps as f32 * std::f32::consts::PI;
        let a1 = (i + 1) as f32 / steps as f32 * std::f32::consts::PI;
        let (x0, x1) = (cx - a0.cos() * r, cx - a1.cos() * r);
        draw_line(x0, cy - a0.sin() * h, x1, cy - a1.sin() * h, 2.0 * s, col);
        draw_line(x0, cy + a0.sin() * h, x1, cy + a1.sin() * h, 2.0 * s, col);
    }
    if open > 0.2 {
        draw_circle(cx, cy, h * 0.7, col);
        draw_circle(cx, cy, h * 0.3, BLACK);
    }
}

pub struct HudState {
    pub recall: f32,
    pub news_x: f32,
    /// The player's keys, by `keys::ACTIONS` index, for the hints.
    pub keys: [&'static str; 15],
    /// The comms portrait's texture (made on first use).
    pub face: Option<(Image, Texture2D)>,
    /// Sandbox: the cursor in the world, for the inspector.
    pub inspect: Option<Vec2>,
}

/// Sandbox inspector, after People Playground: what state the person under the cursor is in.
fn inspector(ui: &Ui, g: &Game, at: Vec2, mouse: Vec2) {
    use crate::sim::people::{Act, Role};
    let Some(p) = g.people.list.iter().filter(|p| !p.gone && !p.held).min_by(|a, b| (a.body.p[crate::sim::body::CHEST] - at).length().total_cmp(&(b.body.p[crate::sim::body::CHEST] - at).length())) else { return };
    if (p.body.p[crate::sim::body::CHEST] - at).length() > 22.0 {
        return;
    }
    let s = ui.s;
    let role = match p.role {
        Role::Civ => "CIVILIAN",
        Role::Believer => "BELIEVER",
        Role::Police => "CONSTABLE",
        Role::Armed => "ARMED OFFICER",
        Role::Soldier => "SOLDIER",
        Role::Rocket => "ROCKET TROOPER",
        Role::Netter => "DECON NETTER",
        Role::Sonic => "DECON SONIC",
    };
    let mut lines: Vec<(String, Color)> = vec![(role.into(), TEAL)];
    let state = if !p.alive {
        "DEAD"
    } else if p.blood < 22.0 {
        "OUT COLD"
    } else if p.ragdoll && (p.body.cut.iter().skip(1).any(|c| *c) || p.broken & 3 == 3) {
        "CRAWLING"
    } else if p.ragdoll {
        "DOWN"
    } else if p.act == Act::Surrender {
        if p.faking { "SURRENDERED (FAKING)" } else { "SURRENDERED" }
    } else if p.act == Act::Flee {
        "RUNNING"
    } else {
        "ON THEIR FEET"
    };
    lines.push((state.into(), BONE));
    let blood_col = if p.blood < 40.0 { BLOOD } else { BONE };
    lines.push((format!("BLOOD {:.0}%{}", p.blood.max(0.0), if p.bleed > 0.0 && p.alive { "  (bleeding)" } else { "" }), blood_col));
    let limbs = [(1u8, "far leg"), (2, "near leg"), (4, "far arm"), (8, "near arm")];
    let broken: Vec<&str> = limbs.iter().filter(|(b, _)| p.broken & b != 0).map(|(_, n)| *n).collect();
    if !broken.is_empty() {
        lines.push((format!("BROKEN: {}", broken.join(", ")), BLOOD));
    }
    let lost = p.body.cut.iter().enumerate().filter(|(i, c)| **c && *i > 0).count();
    if lost > 0 {
        lines.push((format!("{} LIMB{} LOST", lost, if lost == 1 { "" } else { "S" }), BLOOD));
    }
    if p.role.is_force() && p.alive {
        lines.push((format!("NERVE {:.0}%", (p.morale.max(0.0) * 100.0).min(150.0)), BONE));
    }
    if p.footage > 0.0 {
        lines.push((if p.posted { "POSTED A CLIP".into() } else { format!("FILMING {:.1}s", p.footage) }, Color::new(0.5, 0.75, 1.0, 1.0)));
    }
    if p.char_k > 0.2 {
        lines.push(("BURNED".into(), BONE));
    }
    let w = 220.0 * s;
    let h = 12.0 * s + lines.len() as f32 * 18.0 * s;
    let (x, y) = (mouse.x + 18.0 * s, mouse.y + 10.0 * s);
    draw_rectangle(x, y, w, h, Color::new(0.02, 0.03, 0.04, 0.88));
    draw_rectangle(x, y, 2.0 * s, h, TEAL);
    for (i, (l, c)) in lines.iter().enumerate() {
        ui.text(l, x + 10.0 * s, y + 18.0 * s + i as f32 * 18.0 * s, 14.0, *c, &ui.semi);
    }
}

/// A view count as a feed shows it: 312, 12.4K, 1.2M.
pub fn views(v: f32) -> String {
    if v < 1000.0 {
        format!("{}", v as u32)
    } else if v < 1_000_000.0 {
        format!("{:.1}K", v / 1000.0)
    } else {
        format!("{:.1}M", v / 1_000_000.0)
    }
}

/// The Feed: the newest clips of you, their views climbing, down the right-hand side.
fn feed(ui: &Ui, g: &Game) {
    let s = ui.s;
    let sw = screen_width();
    let w = 300.0 * s;
    let x = sw - w - 16.0 * s;
    let mut y = 190.0 * s;
    for p in g.feed.iter().rev().filter(|p| p.t < 9.0).take(2) {
        let a = (p.t / 0.25).min(1.0) * ((9.0 - p.t) / 0.6).min(1.0);
        let h = 62.0 * s;
        draw_rectangle(x, y, w, h, Color::new(0.05, 0.06, 0.09, 0.85 * a));
        draw_rectangle(x, y, 3.0 * s, h, Color::new(0.5, 0.75, 1.0, a));
        // A thumbnail: a dark frame with a play mark.
        let (tx, ty, ts) = (x + 10.0 * s, y + 9.0 * s, 44.0 * s);
        draw_rectangle(tx, ty, ts, ts, Color::new(0.12, 0.02, 0.03, a));
        draw_triangle(vec2(tx + ts * 0.38, ty + ts * 0.3), vec2(tx + ts * 0.38, ty + ts * 0.7), vec2(tx + ts * 0.7, ty + ts * 0.5), Color::new(1.0, 1.0, 1.0, 0.85 * a));
        let lx = tx + ts + 10.0 * s;
        ui.text(&p.handle, lx, y + 20.0 * s, 14.0, Color::new(0.5, 0.75, 1.0, a), &ui.semi);
        let cap = ui.wrap(&p.caption, w - (lx - x) - 8.0 * s, 15.0, &ui.med);
        if let Some(c) = cap.first() {
            ui.text(c, lx, y + 38.0 * s, 15.0, Color::new(BONE.r, BONE.g, BONE.b, a), &ui.med);
        }
        ui.text(&format!("{} views", views(p.views)), lx, y + 55.0 * s, 13.0, Color::new(0.7, 0.7, 0.72, a), &ui.semi);
        y += h + 8.0 * s;
    }
}

/// The comms panel: who's talking, on what channel, their face, the line typing out.
/// What to do about the thing in front of you. In a brace it's a meter: hammer to fill it.
pub fn prompt(ui: &Ui, g: &Game, hs: &HudState, t: f32) {
    let Some((text, k)) = &g.prompt else { return };
    if g.cut.is_some() || g.banner.is_some() && *k < 0.0 {
        return;
    }
    let s = ui.s;
    let (cx, y) = (screen_width() * 0.5, screen_height() * 0.76);
    let braced = g.player.state == crate::sim::player::PState::Clash && *k >= 0.0;
    if !braced {
        let w = ui.measure(text, 22.0, &ui.bold);
        draw_rectangle(cx - w * 0.5 - 16.0 * s, y - 22.0 * s, w + 32.0 * s, 32.0 * s, Color::new(0.03, 0.01, 0.02, 0.62));
        ui.center(text, cx, y, 22.0, BONE, &ui.bold);
        if *k >= 0.0 {
            draw_rectangle(cx - 90.0 * s, y + 14.0 * s, 180.0 * s, 5.0 * s, Color::new(0.1, 0.1, 0.1, 0.8));
            draw_rectangle(cx - 90.0 * s, y + 14.0 * s, 180.0 * s * k.min(1.0), 5.0 * s, BLOOD);
        }
        return;
    }
    // The strain of it: the words shake, the bar's a muscle pulling tight.
    let j = vec2((t * 71.0).sin(), (t * 57.0).cos()) * 2.5 * s * (0.4 + k);
    ui.center(text, cx + j.x, y - 16.0 * s + j.y, 40.0, BONE, &ui.bold);
    let w = 420.0 * s;
    organ_bar(ui, cx - w * 0.5, y, w, 18.0 * s, k.clamp(0.0, 1.0), if *k > 0.75 { TEAL } else { BLOOD }, t, 3.0);
    let beat = 0.5 + 0.5 * (t * 26.0).sin();
    let label = if g.player.qte_hold { format!("HOLD {}", hs.keys[4]) } else { "HAMMER LEFT CLICK".to_string() };
    ui.center(&label, cx, y + 42.0 * s, 20.0 + 3.0 * beat, Color::new(1.0, 0.85, 0.4, 0.6 + 0.4 * beat), &ui.semi);
}

/// On air: the programme's furniture over the game, and how many are watching you.
fn live(ui: &Ui, g: &Game, t: f32) {
    let Some(l) = g.live else { return };
    let s = ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    let red = Color::new(0.78, 0.05, 0.08, 1.0);
    let y = sh - 86.0 * s;
    let x = 24.0 * s;
    draw_rectangle(x, y, 84.0 * s, 34.0 * s, red);
    if l.lost > 0.0 || (t * 2.0).fract() < 0.6 {
        draw_circle(x + 16.0 * s, y + 17.0 * s, 6.0 * s, WHITE);
    }
    ui.text("LIVE", x + 28.0 * s, y + 25.0 * s, 24.0, WHITE, &ui.bold);
    draw_rectangle(x + 84.0 * s, y, 330.0 * s, 34.0 * s, Color::new(0.96, 0.96, 0.94, 0.95));
    let line = if l.lost > 0.0 { "PICTURE LOST: STAND BY".to_string() } else { format!("{:.2} MILLION WATCHING", l.viewers) };
    ui.text(&line, x + 96.0 * s, y + 25.0 * s, 22.0, Color::new(0.08, 0.06, 0.1, 1.0), &ui.bold);
    let sub = if l.lost > 0.0 { "The camera's gone. They'll send another." } else if l.dull > 3.0 { "They're turning over. Do something." } else if l.dull < 1.0 { "They can't look away." } else { "Peyleofshire Tonight, with Rolo Bancroft-Fry" };
    draw_rectangle(x + 84.0 * s, y + 34.0 * s, 330.0 * s, 21.0 * s, Color::new(0.1, 0.05, 0.16, 0.92));
    ui.text(sub, x + 96.0 * s, y + 50.0 * s, 15.0, if l.dull > 3.0 { Color::new(1.0, 0.5, 0.45, 1.0) } else { BONE }, &ui.med);
    // The viewfinder's corners.
    if l.lost <= 0.0 {
        let (m, len, c) = (14.0 * s, 34.0 * s, Color::new(1.0, 1.0, 1.0, 0.35));
        for (cx, cy, dx, dy) in [(m, m, 1.0, 1.0), (sw - m, m, -1.0, 1.0), (sw - m, sh - 40.0 * s, -1.0, -1.0)] {
            draw_line(cx, cy, cx + dx * len, cy, 2.0 * s, c);
            draw_line(cx, cy, cx, cy + dy * len, 2.0 * s, c);
        }
    }
}

/// The way to the goal: a hook over it when it's on the screen, an arrow at the edge when not.
pub fn marker(ui: &Ui, at: Vec2, dist: f32, t: f32) {
    let s = ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    let gold = Color::new(1.0, 0.8, 0.4, 0.95);
    let m = 46.0 * s;
    let bob = (t * 4.0).sin() * 3.0 * s;
    if at.x > m && at.x < sw - m && at.y > m && at.y < sh - m {
        let y = (at.y - 58.0 * s + bob).max(130.0 * s);
        draw_triangle(vec2(at.x - 8.0 * s, y - 12.0 * s), vec2(at.x + 8.0 * s, y - 12.0 * s), vec2(at.x, y), gold);
        return;
    }
    let p = vec2(at.x.clamp(m, sw - m), at.y.clamp(sh * 0.3, sh * 0.62));
    let d = (at - p).normalize_or(vec2(1.0, 0.0));
    let tip = p + d * (18.0 * s + bob);
    draw_triangle(tip, tip - d * 18.0 * s + d.perp() * 11.0 * s, tip - d * 18.0 * s - d.perp() * 11.0 * s, gold);
    ui.center(&format!("{:.0} m", dist * 0.055), p.x - d.x * 14.0 * s, p.y + 30.0 * s, 16.0, gold, &ui.semi);
}

/// Something's arriving: its name, across the frame.
pub fn cut_title(ui: &Ui, title: &str, sub: &str, k: f32, age: f32) {
    let s = ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    let slide = (1.0 - (1.0 - (age / 0.5).min(1.0)).powi(3)) * k;
    let x = 60.0 * s - (1.0 - slide) * 500.0 * s;
    let y = sh * 0.74;
    let size = 78.0;
    let w = ui.measure(title, size, &ui.bold);
    // A slash of blood behind it.
    let c = Color::new(0.62, 0.02, 0.06, 0.92 * k);
    draw_triangle(vec2(x - 80.0 * s, y - 60.0 * s), vec2(x + w + 70.0 * s, y - 54.0 * s), vec2(x - 80.0 * s, y + 16.0 * s), c);
    draw_triangle(vec2(x + w + 70.0 * s, y - 54.0 * s), vec2(x + w + 26.0 * s, y + 10.0 * s), vec2(x - 80.0 * s, y + 16.0 * s), c);
    ui.shadow_text(title, x, y, size, Color::new(BONE.r, BONE.g, BONE.b, k), &ui.bold);
    if age > 0.35 {
        ui.shadow_text(sub, x + 4.0 * s, y + 42.0 * s, 24.0, Color::new(1.0, 0.86, 0.6, k * ((age - 0.35) / 0.3).min(1.0)), &ui.semi);
    }
    let _ = sw;
}

fn comms(ui: &Ui, g: &Game, hs: &mut HudState, t: f32, top: f32) {
    use crate::render::portrait::{channel, portrait, PN};
    let Some(l) = g.lines.first() else { return };
    if g.banner.is_some() {
        return;
    }
    let s = ui.s;
    let sw = screen_width();
    let sh = screen_height();
    let (chan, cc) = channel(&l.who);
    let col = Color::from_hex(cc);
    let _ = sh;
    // Up on the left under your vitals, clear of the street.
    let w = (520.0 * s).min(sw * 0.44);
    let ps = 64.0 * s;
    let text_w = w - ps - 30.0 * s;
    let shown: String = l.text.chars().take((l.age * 45.0) as usize).collect();
    let typing = shown.chars().count() < l.text.chars().count();
    let lines = ui.wrap(&l.text, text_w, 17.0, &ui.med);
    let h = (ps + 14.0 * s).max(50.0 * s + lines.len() as f32 * 20.0 * s);
    // Slides in from the left as it arrives, fades as it goes.
    let a = (l.age / 0.15).min(1.0) * (l.t / 0.3).min(1.0);
    let x = 16.0 * s - (1.0 - (l.age / 0.15).min(1.0)) * 30.0 * s;
    let y = top;
    draw_rectangle(x, y, w, h, Color::new(0.02, 0.025, 0.03, 0.86 * a));
    draw_rectangle(x, y, w, 2.0 * s, Color::new(col.r, col.g, col.b, a));
    // The face.
    let talk = if typing { (t * 16.0).sin().abs() } else { 0.0 };
    let px = portrait(&l.who, t, talk);
    let (img, tex) = hs.face.get_or_insert_with(|| {
        let img = Image::gen_image_color(PN as u16, PN as u16, BLACK);
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        (img, tex)
    });
    for (i, c) in px.iter().enumerate() {
        img.bytes[i * 4] = (c >> 16) as u8;
        img.bytes[i * 4 + 1] = (c >> 8) as u8;
        img.bytes[i * 4 + 2] = *c as u8;
        img.bytes[i * 4 + 3] = 255;
    }
    tex.update(img);
    let (fx, fy) = (x + 8.0 * s, y + 8.0 * s);
    draw_rectangle(fx - 2.0 * s, fy - 2.0 * s, ps + 4.0 * s, ps + 4.0 * s, Color::new(col.r, col.g, col.b, a));
    draw_texture_ex(tex, fx, fy, Color::new(1.0, 1.0, 1.0, a), DrawTextureParams { dest_size: Some(vec2(ps, ps)), ..Default::default() });
    // Who, on what, and what they're saying.
    let tx = fx + ps + 14.0 * s;
    ui.text(chan, tx, y + 18.0 * s, 12.0, Color::new(col.r, col.g, col.b, 0.8 * a), &ui.semi);
    ui.shadow_text(&l.who, tx, y + 37.0 * s, 17.0, Color::new(col.r, col.g, col.b, a), &ui.semi);
    for (i, line) in ui.wrap(&shown, text_w, 17.0, &ui.med).iter().enumerate() {
        ui.shadow_text(line, tx, y + 58.0 * s + i as f32 * 20.0 * s, 17.0, Color::new(BONE.r, BONE.g, BONE.b, a), &ui.med);
    }
}

pub fn draw(ui: &Ui, g: &Game, hs: &mut HudState, mouse: Vec2, t: f32, dt: f32) {
    let s = ui.s;
    let sw = screen_width();
    let sh = screen_height();
    let p = &g.player;
    // Low health vignette.
    let hk = (p.hp / p.max_hp).clamp(0.0, 1.0);
    if hk < 0.35 && p.alive() && g.flashes {
        let a = (0.35 - hk) / 0.35 * (0.4 + 0.2 * (t * 6.0).sin());
        for i in 0..12 {
            let f = i as f32 / 12.0;
            let th = 40.0 * s * (1.0 - f);
            let c = Color::new(0.5, 0.0, 0.02, a * (1.0 - f) * 0.5);
            draw_rectangle(0.0, 0.0, sw, th, c);
            draw_rectangle(0.0, sh - th, sw, th, c);
            draw_rectangle(0.0, 0.0, th, sh, c);
            draw_rectangle(sw - th, 0.0, th, sh, c);
        }
    }
    if p.hit_flash > 0.0 && g.flashes {
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.6, 0.0, 0.0, p.hit_flash * 1.2));
    }
    // Health and energy.
    let x = 24.0 * s;
    let y = 22.0 * s;
    let beat = 1.0 + (1.0 - hk) * 2.0;
    ui.shadow_text("VITAE", x, y + 10.0 * s, 16.0, Color::new(0.85, 0.3, 0.3, 1.0), &ui.semi);
    organ_bar(ui, x + 52.0 * s, y, 260.0 * s, 14.0 * s, hk, Color::new(0.78, 0.12, 0.16, 1.0), t, beat);
    ui.shadow_text("FORCE", x, y + 30.0 * s, 16.0, TEAL, &ui.semi);
    organ_bar(ui, x + 52.0 * s, y + 21.0 * s, 200.0 * s, 9.0 * s, p.energy / 100.0, TEAL, t, 0.6);
    // Hunger.
    let flesh = Color::new(0.85, 0.55, 0.3, 1.0);
    let starving = p.starving();
    let blink = starving && (t * 4.0).sin() > 0.0;
    ui.shadow_text("BIOMASS", x - 8.0 * s, y + 46.0 * s, 16.0, if blink { BLOOD } else { flesh }, &ui.semi);
    organ_bar(ui, x + 52.0 * s, y + 37.0 * s, 200.0 * s, 9.0 * s, p.biomass / 100.0, flesh, t, 0.4);
    if starving {
        ui.shadow_text("STARVING — harvest (grab, E)", x + 262.0 * s, y + 46.0 * s, 15.0, BLOOD, &ui.semi);
    } else if p.biomass > 75.0 {
        ui.shadow_text("GORGED", x + 262.0 * s, y + 46.0 * s, 15.0, flesh, &ui.semi);
    }
    if p.net > 0.0 {
        ui.center("NETTED — MASH TO TEAR FREE", screen_width() * 0.5, screen_height() * 0.36, 26.0, BLOOD, &ui.bold);
    }
    // Powers: each with its recharge underneath (the Lance shows its heat).
    let mut px = x + 52.0 * s;
    for (i, k) in g.powers.iter().enumerate() {
        let on = i == g.power_sel;
        let label = format!("{} {}", i + 1, k.power());
        let cd = g.cooldown(*k);
        let ready = cd <= 0.0 && !(*k == crate::sim::rival::RKind::Lumen && g.overheat);
        let col = if !ready { Color::new(0.4, 0.4, 0.42, 1.0) } else if on { TEAL } else { Color::new(0.6, 0.6, 0.62, 1.0) };
        let w = ui.shadow_text(&label, px, y + 70.0 * s, if on { 18.0 } else { 15.0 }, col, &ui.semi);
        if on {
            draw_line(px, y + 74.0 * s, px + w, y + 74.0 * s, 2.0 * s, TEAL);
        }
        let (k_bar, bar_col) = if *k == crate::sim::rival::RKind::Lumen {
            (g.lance_heat, if g.overheat { BLOOD } else { Color::new(1.0, 0.6, 0.2, 1.0) })
        } else {
            let (_, full) = Game::power_cost(*k, g.tier(*k));
            ((cd / full.max(1.0)).min(1.0), Color::new(0.5, 0.5, 0.55, 1.0))
        };
        if k_bar > 0.0 {
            draw_rectangle(px, y + 77.0 * s, w * k_bar, 3.0 * s, bar_col);
        }
        px += w + 16.0 * s;
    }
    if g.overheat {
        ui.shadow_text("LANCE OVERHEATED", x + 52.0 * s, y + 96.0 * s, 15.0, BLOOD, &ui.semi);
    }
    // Comms go under the vitals and powers (and under the power card while it shows).
    let mut comms_top = y + if g.powers.is_empty() { 64.0 } else { 104.0 } * s;
    // The selected power, explained, for a few seconds after you switch to it or take it.
    if g.power_card > 0.0 && g.banner.is_none() {
        if let Some(k) = g.powers.get(g.power_sel) {
            let a = g.power_card.min(1.0);
            let (cx, cy, cw) = (x + 52.0 * s, y + 104.0 * s, 430.0 * s);
            let lines = ui.wrap(k.power_desc(), cw - 20.0 * s, 15.0, &ui.med);
            let ch = 40.0 * s + lines.len() as f32 * 18.0 * s;
            comms_top = cy + ch + 10.0 * s;
            draw_rectangle(cx, cy, cw, ch, Color::new(0.02, 0.03, 0.04, 0.82 * a));
            draw_rectangle(cx, cy, 3.0 * s, ch, Color::new(TEAL.r, TEAL.g, TEAL.b, a));
            let (cost, cd) = Game::power_cost(*k, g.tier(*k));
            let head = if *k == crate::sim::rival::RKind::Lumen { format!("{}   hold {}", k.power(), hs.keys[keys::POWER]) } else { format!("{}   {} to use   {:.0} force, {:.0}s", k.power(), hs.keys[keys::POWER], cost, cd.max(1.0)) };
            ui.shadow_text(&head, cx + 12.0 * s, cy + 20.0 * s, 16.0, Color::new(TEAL.r, TEAL.g, TEAL.b, a), &ui.semi);
            for (i, l) in lines.iter().enumerate() {
                ui.shadow_text(l, cx + 12.0 * s, cy + 40.0 * s + i as f32 * 18.0 * s, 15.0, Color::new(BONE.r, BONE.g, BONE.b, a), &ui.med);
            }
        }
    }
    if g.divine_t > 0.0 {
        draw_rectangle_lines(4.0, 4.0, sw - 8.0, sh - 8.0, 3.0 * s, Color::new(0.9, 0.75, 0.3, 0.45));
    }
    // A stolen gun.
    if let Some((w, ammo)) = p.gun {
        let name = if w == crate::sim::people::Weapon::Rifle { "RIFLE" } else { "PISTOL" };
        let line = if p.disguised { format!("{}  {}", name, ammo) } else { format!("{}  {} (holstered: {} to fire as a human)", name, ammo, hs.keys[keys::DISGUISE]) };
        ui.shadow_text(&line, 24.0 * s, sh - 64.0 * s, 18.0, if ammo > 0 { BONE } else { BLOOD }, &ui.semi);
    }
    if !g.powers.is_empty() {
        ui.shadow_text(hs.keys[keys::POWER], px, y + 70.0 * s, 15.0, Color::new(0.6, 0.6, 0.62, 1.0), &ui.med);
    }
    if g.time_bend > 0.0 {
        draw_rectangle_lines(4.0, 4.0, sw - 8.0, sh - 8.0, 3.0 * s, Color::new(0.95, 0.9, 0.3, 0.35));
    }
    // Wanted: five eyes.
    let ex = sw - 34.0 * s;
    for i in 0..5 {
        let lit = (i as u8) < g.heat.stars;
        let blink = g.heat.searching && lit && ((t * 3.0) as i32 % 2 == 0);
        let col = if lit {
            if blink { Color::new(0.6, 0.2, 0.2, 1.0) } else { Color::new(0.95, 0.25, 0.2, 1.0) }
        } else {
            Color::new(0.35, 0.35, 0.38, 0.7)
        };
        eye(ui, ex - i as f32 * 34.0 * s, 32.0 * s, 13.0 * s, if lit { 1.0 } else { 0.1 }, col);
    }
    // Directive.
    let mut dy = 64.0 * s;
    if let Some(d) = &g.dir {
        let rx = sw - 24.0 * s;
        let title = &d.def.title;
        let w = ui.measure(title, 20.0, &ui.bold);
        ui.shadow_text(title, rx - w, dy, 20.0, if d.done { TEAL } else { BONE }, &ui.bold);
        // Which act of it you're in: a tooth for each stage, the done ones bloody.
        let n = d.def.stages.len();
        for k in 0..n {
            let cx = rx - w - 16.0 * s - (n - 1 - k) as f32 * 13.0 * s;
            let c = if k < d.stage || d.done { BLOOD } else if k == d.stage { BONE } else { Color::new(0.35, 0.35, 0.38, 0.8) };
            let big = if k == d.stage && !d.done { 1.2 } else { 1.0 };
            draw_triangle(vec2(cx - 4.5 * s * big, dy - 12.0 * s), vec2(cx + 4.5 * s * big, dy - 12.0 * s), vec2(cx, dy - 1.0 * s), c);
        }
        dy += 22.0 * s;
        if let Some(st) = d.def.stages.get(d.stage).filter(|_| !d.done) {
            let mut line = st.title.clone();
            if let Some(l) = st.limit {
                line = format!("{}   {:.0}", line, (l - d.stage_t).max(0.0).ceil());
            }
            let hot = st.limit.map(|l| l - d.stage_t < 10.0).unwrap_or(false);
            let w = ui.measure(&line, 17.0, &ui.semi);
            ui.shadow_text(&line, rx - w, dy, 17.0, if hot && (t * 6.0).sin() > 0.0 { BLOOD } else { Color::new(1.0, 0.8, 0.45, 1.0) }, &ui.semi);
            dy += 20.0 * s;
        }
        for (gi, goal) in d.def.goals.iter().enumerate() {
            let prog = d.progress[gi];
            let tgt = goal.target();
            let done = prog >= tgt - 0.0001;
            let line = if let crate::sim::directive::Goal::Style { .. } = goal {
                let rk = crate::sim::style::RANKS;
                format!("{}  best {}", goal.label(), rk[(prog as usize).min(6)].0)
            } else if matches!(goal, crate::sim::directive::Goal::Do { what, .. } if what == "viewers") {
                format!("{}  {:.1}M/{:.1}M", goal.label(), prog.min(tgt), tgt)
            } else if tgt <= 1.0 && !d.def.stages.is_empty() {
                goal.label()
            } else {
                format!("{}  {:.0}/{:.0}", goal.label(), prog.floor().min(tgt), tgt)
            };
            let w = ui.measure(&line, 16.0, &ui.med);
            ui.shadow_text(&line, rx - w, dy, 16.0, if done { TEAL } else { Color::new(0.8, 0.8, 0.8, 1.0) }, &ui.med);
            dy += 19.0 * s;
        }
        // Par time (not in the Deep).
        if !d.done && !d.def.id.starts_with("deep_") {
            let left = d.def.par() - g.stats.time;
            let line = if left > 0.0 { format!("par {}:{:02}", left as i32 / 60, left as i32 % 60) } else { "par missed".to_string() };
            let w = ui.measure(&line, 14.0, &ui.med);
            ui.shadow_text(&line, rx - w, dy, 14.0, Color::new(0.55, 0.6, 0.6, 1.0), &ui.med);
        }
    }
    // Rival health.
    for r in g.rivals.iter().filter(|r| !r.gone && r.dormant.is_none() && !matches!(r.state, RState::Absorbed | RState::Dead)) {
        let w = 420.0 * s;
        let bx = sw * 0.5 - w * 0.5;
        let by = 92.0 * s;
        let name = r.kind.name();
        ui.center(name, sw * 0.5, by - 8.0 * s, 22.0, Color::new(1.0, 0.85, 0.5, 1.0), &ui.bold);
        draw_rectangle(bx, by, w, 8.0 * s, Color::new(0.1, 0.1, 0.1, 0.8));
        draw_rectangle(bx, by, w * (r.hp / r.max_hp).max(0.0), 8.0 * s, Color::new(0.95, 0.75, 0.3, 1.0));
        // Poise: break it to stagger them.
        draw_rectangle(bx, by + 10.0 * s, w, 3.0 * s, Color::new(0.1, 0.1, 0.1, 0.8));
        draw_rectangle(bx, by + 10.0 * s, w * (r.poise / r.max_poise).clamp(0.0, 1.0), 3.0 * s, Color::new(0.85, 0.85, 0.9, 0.9));
        if r.stagger > 0.0 {
            ui.center("STAGGERED", sw * 0.5, by + 26.0 * s, 16.0, TEAL, &ui.semi);
        }
        if r.state == RState::Broken {
            ui.center("BROKEN — get close and press E to ABSORB", sw * 0.5, by + 26.0 * s, 18.0, TEAL, &ui.bold);
        }
        break;
    }
    // Banner.
    if let Some((a, b, bt)) = &g.banner {
        let alpha = (bt / 0.4).min(1.0);
        let grow = 1.0 + (1.0 - ((3.0 - bt).min(0.25) / 0.25)).max(0.0) * 0.15;
        ui.center(a, sw * 0.5, sh * 0.22, 46.0 * grow, Color::new(BONE.r, BONE.g, BONE.b, alpha), &ui.bold);
        if !b.is_empty() {
            ui.center(b, sw * 0.5, sh * 0.22 + 32.0 * s, 20.0, Color::new(TEAL.r, TEAL.g, TEAL.b, alpha), &ui.semi);
        }
    }
    prompt(ui, g, hs, t);
    live(ui, g, t);
    // Landmark.
    if let Some((name, lt)) = &g.at_mark {
        if *lt > 0.0 {
            let a = (lt / 0.5).min(1.0);
            ui.center(name, sw * 0.5, 40.0 * s, 22.0, Color::new(0.9, 0.85, 0.7, a), &ui.semi);
        }
    }
    // Comms, and the clips of you going round.
    comms(ui, g, hs, t, comms_top);
    feed(ui, g);
    if let Some(at) = hs.inspect {
        inspector(ui, g, at, mouse);
    }
    // News ticker.
    if !g.news.is_empty() {
        let by = sh - 26.0 * s;
        draw_rectangle(0.0, by, sw, 26.0 * s, Color::new(0.08, 0.0, 0.0, 0.85));
        draw_rectangle(0.0, by, 210.0 * s, 26.0 * s, Color::new(0.75, 0.05, 0.08, 1.0));
        let text = g.news.iter().rev().cloned().collect::<Vec<_>>().join("   ///   ");
        let w = ui.measure(&text, 17.0, &ui.semi);
        hs.news_x -= dt * 70.0 * s;
        if hs.news_x < -w {
            hs.news_x = sw;
        }
        ui.text(&text, 220.0 * s + hs.news_x.max(-w), by + 19.0 * s, 17.0, WHITE, &ui.semi);
        draw_rectangle(0.0, by, 210.0 * s, 26.0 * s, Color::new(0.75, 0.05, 0.08, 1.0));
        ui.text("PEYLEOFSHIRE TONIGHT", 10.0 * s, by + 19.0 * s, 17.0, WHITE, &ui.bold);
    }
    // Context hints.
    let c = p.chest();
    let near_gun = p.disguised && g.pickups.iter().any(|k| (k.pos - c).length() < 26.0);
    let near_cop = p.disguised && p.gun.is_none() && g.people.list.iter().any(|q| q.standing() && !q.disarmed && matches!(q.role, crate::sim::people::Role::Police | crate::sim::people::Role::Armed | crate::sim::people::Role::Soldier) && (q.chest() - c).length() < 22.0);
    let broken = g.rivals.iter().any(|r| r.state == RState::Broken && (r.chest() - c).length() < 48.0);
    let near_body = p.disguised && g.people.list.iter().any(|q| !q.gone && !q.held && (!q.alive || q.ragdoll) && q.role == crate::sim::people::Role::Civ && (q.body.p[crate::sim::body::CHEST] - c).length() < 28.0);
    // What they're looking for, and whether they've seen through you.
    if p.disguised {
        let mut y = sh - 92.0 * s;
        if let Some(coat) = g.heat.wanted {
            let hot = coat == p.coat;
            let line = format!("WANTED: {} COAT{}", crate::sim::game::colour_name(coat), if hot { "  (that's you)" } else { "  (not you any more)" });
            ui.shadow_text(&line, 24.0 * s, y, 16.0, if hot { Color::new(1.0, 0.55, 0.35, 1.0) } else { Color::new(0.6, 0.8, 0.7, 1.0) }, &ui.semi);
            y -= 20.0 * s;
        }
        if p.bloody > 0.45 {
            ui.shadow_text("BLOOD ON YOU: rain, water or new clothes", 24.0 * s, y, 16.0, Color::new(0.95, 0.3, 0.3, 1.0), &ui.semi);
            y -= 20.0 * s;
        }
        if g.in_crowd {
            ui.shadow_text("IN THE CROWD", 24.0 * s, y, 16.0, TEAL, &ui.semi);
        }
        if g.recog > 0.05 {
            let w = 120.0 * s * (g.recog / 1.5).min(1.0);
            draw_rectangle(sw * 0.5 - 60.0 * s, sh * 0.3, 120.0 * s, 6.0 * s, Color::new(0.2, 0.1, 0.1, 0.7));
            draw_rectangle(sw * 0.5 - 60.0 * s, sh * 0.3, w, 6.0 * s, Color::new(1.0, 0.4, 0.3, 0.9));
            ui.center("THEY'RE LOOKING AT YOU", sw * 0.5, sh * 0.3 - 6.0 * s, 15.0, Color::new(1.0, 0.5, 0.4, 1.0), &ui.semi);
        }
    }
    let k = |i: usize| hs.keys[i];
    let hint = if g.life.offer.is_some() {
        String::new()
    } else if g.driving().is_some() {
        format!("{} {} drive   {} brake   {} through the buildings   {} get out   {} the roof", k(keys::LEFT), k(keys::RIGHT), k(keys::DOWN), k(keys::DASH), k(keys::USE), k(keys::DISGUISE))
    } else if broken {
        format!("{}  ABSORB", k(keys::USE))
    } else if near_gun {
        format!("{}  take the gun", k(keys::USE))
    } else if near_cop {
        format!("{}  snatch their gun", k(keys::USE))
    } else if let Some(i) = g.near_car() {
        format!("{}  {}", k(keys::USE), if g.vehicles.list[i].dmg.crew > 0 { "take their car" } else { "get in" })
    } else if near_body {
        format!("{}  take their clothes", k(keys::USE))
    } else if p.disguised && p.gun.is_some() {
        format!("DISGUISED — LMB fire   {} drop the gun   {} drop the disguise", k(keys::DROP), k(keys::DISGUISE))
    } else if p.disguised {
        format!("DISGUISED — {} to drop it   {} controls", k(keys::DISGUISE), k(keys::CONTROLS))
    } else if matches!(p.held, Held::Person(_)) {
        format!("LMB swing   RMB throw   {} harvest   {} slam", k(keys::USE), k(keys::SLAM))
    } else if let Held::Club { hp } = p.held {
        format!("LAMP POST ({} hits left)   LMB swing   RMB throw it   {} smash down", hp, k(keys::SLAM))
    } else if let Held::Arm { kind, .. } = p.held {
        super::panels::arsenal::hint(kind, k(keys::SLAM), k(keys::DROP))
    } else if matches!(p.held, Held::Car(_)) {
        format!("LMB / RMB throw   {} smash down", k(keys::SLAM))
    } else if g.dir.as_ref().map(|d| d.done).unwrap_or(false) && g.extract.is_none() {
        format!("Hold {} to call the ship", k(keys::RECALL))
    } else {
        String::new()
    };
    if !hint.is_empty() {
        ui.shadow_text(&hint, 24.0 * s, sh - 40.0 * s, 17.0, Color::new(0.75, 0.9, 0.88, 0.9), &ui.semi);
    }
    // Style: the rank, the bar to the next, and how the last kill read.
    if g.style.meter > 1.0 {
        let st = &g.style;
        let rk = st.rank();
        let cols = [
            Color::new(0.6, 0.6, 0.62, 1.0),
            Color::new(0.55, 0.75, 0.9, 1.0),
            Color::new(0.45, 0.85, 0.6, 1.0),
            Color::new(0.95, 0.85, 0.35, 1.0),
            Color::new(1.0, 0.55, 0.2, 1.0),
            Color::new(1.0, 0.3, 0.25, 1.0),
            Color::new(1.0, 0.15, 0.5, 1.0),
        ];
        let col = cols[rk];
        let rx = sw - 40.0 * s;
        let ry = sh * 0.38;
        let pulse = 1.0 + ((t * 8.0).sin() * 0.04) * rk as f32 / 6.0;
        let name = st.name();
        let w = ui.measure(name, 54.0 * pulse, &ui.bold);
        ui.shadow_text(name, rx - w, ry, 54.0 * pulse, col, &ui.bold);
        let bw = 110.0 * s;
        draw_rectangle(rx - bw, ry + 8.0 * s, bw, 4.0 * s, Color::new(0.1, 0.1, 0.1, 0.8));
        draw_rectangle(rx - bw, ry + 8.0 * s, bw * st.to_next(), 4.0 * s, col);
        let mult = st.souls_mult();
        if mult > 1 {
            let m = format!("SOULS x{}", mult);
            let w = ui.measure(&m, 14.0, &ui.semi);
            ui.shadow_text(&m, rx - w, ry + 28.0 * s, 14.0, col, &ui.semi);
        }
        if let Some((how, fresh, lt)) = st.last {
            if lt < 2.0 {
                let a = (1.0 - lt / 2.0).min(1.0);
                let label = if fresh < 0.4 { format!("{} (STALE)", how.label()) } else { how.label().to_string() };
                let c = if fresh < 0.4 { Color::new(0.55, 0.55, 0.55, a) } else { Color::new(1.0, 0.95, 0.85, a) };
                let w = ui.measure(&label, 17.0, &ui.semi);
                ui.shadow_text(&label, rx - w, ry + 46.0 * s, 17.0, c, &ui.semi);
            }
        }
    }
    // Kill streak.
    if g.combo >= 2 {
        let k = (g.combo_t / 2.5).clamp(0.0, 1.0);
        let label = format!("{}", g.combo);
        let sz = 40.0 + (g.combo as f32).min(20.0) * 1.5;
        let w = ui.measure(&label, sz, &ui.bold);
        ui.shadow_text(&label, sw - 40.0 * s - w, sh * 0.56, sz, Color::new(1.0, 0.25, 0.2, k), &ui.bold);
        let word = match g.combo {
            2..=3 => "CARNAGE",
            4..=6 => "MASSACRE",
            7..=11 => "ATROCITY",
            _ => "EXTINCTION",
        };
        let w2 = ui.measure(word, 16.0, &ui.semi);
        ui.shadow_text(word, sw - 40.0 * s - w2, sh * 0.56 + 18.0 * s, 16.0, Color::new(1.0, 0.6, 0.5, k), &ui.semi);
    }
    // QTE.
    if let Some(q) = &g.qte {
        let cx = sw * 0.5;
        let cy = sh * 0.5 - 40.0 * s;
        let grow = (q.shown / 0.12).min(1.0);
        let r = 46.0 * s * (0.6 + 0.4 * grow);
        let k = (q.t / q.total).clamp(0.0, 1.0);
        draw_circle(cx, cy, r + 6.0 * s, Color::new(0.0, 0.0, 0.0, 0.6));
        // Timer ring.
        let segs = 48;
        for i in 0..((segs as f32 * k) as i32) {
            let a0 = -std::f32::consts::FRAC_PI_2 + i as f32 / segs as f32 * std::f32::consts::TAU;
            let a1 = a0 + std::f32::consts::TAU / segs as f32;
            draw_line(cx + a0.cos() * r, cy + a0.sin() * r, cx + a1.cos() * r, cy + a1.sin() * r, 5.0 * s, if k < 0.3 { BLOOD } else { TEAL });
        }
        let (label, sub) = match q.kind {
            QteKind::Mash { need, got } => {
                let bar_w = 220.0 * s;
                draw_rectangle(cx - bar_w * 0.5, cy + r + 18.0 * s, bar_w, 10.0 * s, Color::new(0.1, 0.1, 0.1, 0.8));
                draw_rectangle(cx - bar_w * 0.5, cy + r + 18.0 * s, bar_w * got as f32 / need as f32, 10.0 * s, TEAL);
                ("LMB".to_string(), "MASH")
            }
            QteKind::Press { key } => (key.label().to_string(), "NOW"),
        };
        let shake = if matches!(q.kind, QteKind::Mash { .. }) { ((t * 50.0).sin() * 2.0 * s, (t * 43.0).cos() * 2.0 * s) } else { (0.0, 0.0) };
        ui.center(&label, cx + shake.0, cy + 12.0 * s + shake.1, 40.0, WHITE, &ui.bold);
        let what = match q.what {
            QteWhat::Grapple => "BREAK THE GRAPPLE",
            QteWhat::Hug => "TEAR FREE",
            QteWhat::Rush => "READ THE RUSH",
            QteWhat::Laser => "THROUGH THE LIGHT",
            QteWhat::Absorb => "",
            QteWhat::Pin => "STAND UP",
            QteWhat::Smite => "JUMP CLEAR",
            QteWhat::Surge => "JUMP THE WAVE",
            QteWhat::Rain => "DASH OUT",
        };
        ui.center(what, cx, cy - r - 14.0 * s, 22.0, BONE, &ui.bold);
        ui.center(sub, cx, cy + r + 50.0 * s, 16.0, TEAL, &ui.semi);
    }
    // Off-screen threats: a marker on the screen edge for each supe and jet out of view.
    {
        let scale = (sw / crate::VIEW_W as f32).min(sh / crate::VIEW_H as f32);
        let (ox, oy) = ((sw - crate::VIEW_W as f32 * scale) * 0.5, (sh - crate::VIEW_H as f32 * scale) * 0.5);
        let (wx, wy) = crate::render::origin(g, Vec2::ZERO);
        let mut marks: Vec<(Vec2, String, Color)> = Vec::new();
        for r in g.rivals.iter().filter(|r| r.fighting()) {
            marks.push((r.chest(), r.kind.name().to_string(), Color::new(0.95, 0.4, 0.3, 1.0)));
        }
        for v in g.vehicles.list.iter().filter(|v| v.kind == crate::sim::vehicles::VKind::Jet && !v.exploded && !v.gone) {
            marks.push((v.pos, "JET".into(), Color::new(0.95, 0.75, 0.3, 1.0)));
        }
        for (at, label, col) in marks {
            let px = ox + (at.x - wx as f32) * scale;
            let py = oy + (at.y - wy as f32) * scale;
            let m = 28.0 * s;
            if px > m && px < sw - m && py > m && py < sh - m {
                continue;
            }
            let ex = px.clamp(m, sw - m);
            let ey = py.clamp(m + 60.0 * s, sh - m - 40.0 * s);
            let dir = (vec2(px, py) - vec2(ex, ey)).normalize_or_zero();
            let dir = if dir == Vec2::ZERO { vec2(px - sw * 0.5, py - sh * 0.5).normalize_or_zero() } else { dir };
            let side = vec2(-dir.y, dir.x);
            let tip = vec2(ex, ey) + dir * 10.0 * s;
            let pulse = 0.7 + 0.3 * (t * 6.0).sin();
            let c = Color::new(col.r, col.g, col.b, pulse);
            draw_triangle(tip, vec2(ex, ey) - dir * 6.0 * s + side * 8.0 * s, vec2(ex, ey) - dir * 6.0 * s - side * 8.0 * s, c);
            let metres = (at - g.player.chest()).length() * 0.056;
            let tx = (ex - dir.x * 40.0 * s).clamp(50.0 * s, sw - 50.0 * s);
            let ty = ey - dir.y * 24.0 * s;
            ui.center(&format!("{} {:.0}m", label, metres), tx, ty, 14.0, c, &ui.semi);
        }
    }
    // Recall ring.
    if hs.recall > 0.0 && g.extract.is_none() {
        let k = (hs.recall / 1.0).min(1.0);
        let (cx, cy) = (sw * 0.5, sh * 0.62);
        for i in 0..((40.0 * k) as i32) {
            let a0 = -std::f32::consts::FRAC_PI_2 + i as f32 / 40.0 * std::f32::consts::TAU;
            let a1 = a0 + std::f32::consts::TAU / 40.0;
            draw_line(cx + a0.cos() * 30.0 * s, cy + a0.sin() * 30.0 * s, cx + a1.cos() * 30.0 * s, cy + a1.sin() * 30.0 * s, 4.0 * s, TEAL);
        }
        ui.center("RECALL", cx, cy + 6.0 * s, 16.0, TEAL, &ui.semi);
    }
    // Death.
    if let PState::Dead { t: dt2 } = p.state {
        let a = (dt2 / 1.2).min(0.85);
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.1, 0.0, 0.0, a * 0.6));
        ui.center("THE SHIP PULLS YOU BACK", sw * 0.5, sh * 0.45, 38.0, Color::new(0.9, 0.2, 0.2, a), &ui.bold);
    }
    // Reticle.
    if p.alive() {
        let r = 7.0 * s;
        let c = Color::new(TEAL.r, TEAL.g, TEAL.b, 0.9);
        let charge = if let PState::Charge { t } = p.state { (t / 0.8).min(1.0) } else { 0.0 };
        draw_circle_lines(mouse.x, mouse.y, r + charge * 8.0 * s, 1.5 * s, c);
        draw_line(mouse.x - r - 5.0 * s, mouse.y, mouse.x - r + 1.0 * s, mouse.y, 1.5 * s, c);
        draw_line(mouse.x + r - 1.0 * s, mouse.y, mouse.x + r + 5.0 * s, mouse.y, 1.5 * s, c);
        draw_circle(mouse.x, mouse.y, 1.5 * s, c);
    }
}
