//! Aboard the mothership (the 3D game's hub, as one living screen): a ribbed
//! dome, a window onto the planet, the Eye that watches you, specimen tanks
//! that fill as you take people, and the holo-terminal: DIRECTIVES (pick an
//! assignment or a free hunt, read the briefing, descend) and the SKILL
//! TREE (spend souls). The handler talks over it: a story beat when one is
//! due, else a line about coming aboard.

use super::organ::*;
use crate::sim::assignment::{self, Def};
use crate::sim::handler::{self, Handler};
use crate::sim::profile::Profile;
use crate::sim::skills;
use macroquad::prelude::*;

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Directives,
    Tree,
}

pub enum ShipAction {
    None,
    /// Down to the street: with a directive's id, or a free hunt.
    Descend(Option<String>),
}

pub struct Ship {
    tab: Tab,
    /// Selected row: 0 = free hunt, then the assignments in order.
    sel: usize,
    defs: Vec<Def>,
    pub handler: Handler,
    age: f32,
    hover_node: Option<&'static str>,
    toast: Option<(String, f32)>,
}

/// A rank from a best score against a directive's ranks.
pub fn rank_for(def: &Def, score: i64) -> String {
    for r in ["S", "A", "B", "C", "D"] {
        if let Some(min) = def.v["ranks"][r].as_i64() {
            if score >= min {
                return r.into();
            }
        }
    }
    "D".into()
}

impl Ship {
    pub fn new(seed: u64) -> Ship {
        Ship { tab: Tab::Directives, sel: 0, defs: assignment::all(), handler: Handler::new(seed), age: 0.0, hover_node: None, toast: None }
    }

    pub fn show_tree(&mut self) {
        self.tab = Tab::Tree;
    }

    /// Coming aboard: a story beat if one is due, else a greeting.
    pub fn board(&mut self, p: &mut Profile) {
        self.age = 0.0;
        self.handler.skip();
        self.handler.beats = p.beats.clone();
        let stage = handler::stage(p.corruption);
        let absorbed: Vec<&str> = p.rivals_beaten.iter().filter(|(_, n)| **n > 0).map(|(k, _)| k.as_str()).collect();
        if let Some((id, lines)) = self.handler.next_beat(p.harvested, p.spared, p.specimens, stage, &absorbed) {
            if let Some(u) = self.handler.unlock_of(&id) {
                let title = assignment::get(&u).map(|d| d.title()).unwrap_or(u);
                self.toast = Some((format!("NEW DIRECTIVE: {}", title.to_uppercase()), 0.0));
            }
            p.beats.push(id);
            self.handler.beats = p.beats.clone();
            self.handler.tell(lines);
        } else {
            self.handler.react("aboard", p.corruption, 0.0, 1.0);
        }
    }

    fn sealed(&self, d: &Def, p: &Profile) -> bool {
        d.locked_until().map(|b| !p.beats.contains(&b)).unwrap_or(false)
    }

    pub fn draw(&mut self, p: &mut Profile, f: &Fonts, t: f32, dt: f32) -> ShipAction {
        self.age += dt;
        self.handler.step(dt);
        let (sw, sh) = (screen_width(), screen_height());
        let k = (sh / 720.0).max(0.6);
        backdrop(sw, sh, k, t, p);
        // The terminal.
        let panel = Rect::new(sw * 0.36, sh * 0.1, sw * 0.6, sh * 0.72);
        membrane(panel, t, 3.3, FLESH, 0.93);
        let mut act = ShipAction::None;
        // Tabs.
        let (mx, my) = mouse_position();
        let click = is_mouse_button_pressed(MouseButton::Left);
        let mut tx = panel.x + 30.0 * k;
        for (tab, name) in [(Tab::Directives, "DIRECTIVES"), (Tab::Tree, "SKILL TREE")] {
            let w = width(&f.bold, name, 26.0 * k);
            let r = Rect::new(tx - 6.0, panel.y + 14.0 * k, w + 12.0, 34.0 * k);
            let on = self.tab == tab;
            if r.contains(vec2(mx, my)) && click {
                self.tab = tab;
                if tab == Tab::Tree {
                    self.handler.react("terminal", p.corruption, 20.0, 0.6);
                }
            }
            text(&f.bold, name, tx, panel.y + 40.0 * k, 26.0 * k, if on { BONE } else { with_a(BONE, 0.45) });
            if on {
                draw_line(tx, panel.y + 46.0 * k, tx + w, panel.y + 46.0 * k, 2.0, BILE);
            }
            tx += w + 40.0 * k;
        }
        let souls = format!("{} SOULS", p.souls_left());
        let w = width(&f.bold, &souls, 24.0 * k);
        rune(0x53, vec2(panel.x + panel.w - w - 64.0 * k, panel.y + 18.0 * k), 20.0 * k, BILE, t);
        text(&f.bold, &souls, panel.x + panel.w - w - 30.0 * k, panel.y + 40.0 * k, 24.0 * k, BONE);
        // Your lost peers recovered so far.
        let total = crate::sim::relics::all().len();
        let mem = format!("PEERS RECOVERED {}/{}", p.memories.len().min(total), total);
        let mw = width(&f.medium, &mem, 16.0 * k);
        text(&f.medium, &mem, panel.x + panel.w - w - mw - 100.0 * k, panel.y + 40.0 * k, 16.0 * k, with_a(BILE, 0.75));
        let body = Rect::new(panel.x + 30.0 * k, panel.y + 64.0 * k, panel.w - 60.0 * k, panel.h - 90.0 * k);
        match self.tab {
            Tab::Directives => {
                if let Some(a) = self.directives(p, f, t, body, k, mx, my, click) {
                    act = a;
                }
            }
            Tab::Tree => self.tree(p, f, t, body, k, mx, my, click),
        }
        // The handler's words, bottom left.
        if let Some((line, age)) = self.handler.line.clone() {
            let size = 22.0 * k;
            let shown: String = line.chars().take((age * 45.0) as usize).collect();
            let r = Rect::new(sw * 0.04, sh * 0.84, sw * 0.6, 64.0 * k);
            membrane(r, t, 8.1, FLESH, 0.9);
            text(&f.medium, "J-RV7XBH", r.x + 26.0 * k, r.y + 22.0 * k, 15.0 * k, with_a(BILE, 0.85));
            text(&f.semi, &shown, r.x + 26.0 * k, r.y + 48.0 * k, size, BONE);
            if is_mouse_button_pressed(MouseButton::Right) || is_key_pressed(KeyCode::Space) {
                self.handler.skip();
            }
        }
        if let Some((s, age)) = self.toast.as_mut() {
            *age += dt;
            let a = (1.0 - (*age - 4.0).max(0.0)).clamp(0.0, 1.0);
            let w = width(&f.bold, s, 26.0 * k);
            decode(&f.bold, s, sw * 0.5 - w * 0.5, sh * 0.07, 26.0 * k, with_a(BILE, a), *age);
            if *age > 5.0 {
                self.toast = None;
            }
        }
        act
    }

    #[allow(clippy::too_many_arguments)]
    fn directives(&mut self, p: &Profile, f: &Fonts, t: f32, body: Rect, k: f32, mx: f32, my: f32, click: bool) -> Option<ShipAction> {
        // The list, left.
        let lw = body.w * 0.44;
        let row_h = 40.0 * k;
        let n = self.defs.len() + 1;
        for i in 0..n {
            let y = body.y + i as f32 * row_h;
            let r = Rect::new(body.x, y, lw, row_h - 4.0);
            let hot = r.contains(vec2(mx, my));
            let (title, sealed, best) = if i == 0 {
                ("Free hunt".to_string(), false, None)
            } else {
                let d = &self.defs[i - 1];
                let best = p.best.get(&d.id).map(|s| rank_for(d, *s as i64));
                (d.title(), self.sealed(d, p), best)
            };
            if hot && click && !sealed {
                self.sel = i;
            }
            let on = self.sel == i;
            if on {
                draw_rectangle(r.x - 6.0, r.y, r.w, r.h, with_a(FLESH, 0.55));
                draw_rectangle(r.x - 6.0, r.y, 3.0, r.h, BILE);
            }
            let col = if sealed { with_a(BONE, 0.3) } else if on || hot { BONE } else { with_a(BONE, 0.75) };
            let label = if sealed { "[sealed]".to_string() } else { title };
            text(&f.semi, &label, r.x + 8.0 * k, r.y + 26.0 * k, 22.0 * k, col);
            if let Some(b) = best {
                let w = width(&f.bold, &b, 22.0 * k);
                text(&f.bold, &b, r.x + r.w - w - 14.0 * k, r.y + 26.0 * k, 22.0 * k, BILE);
            }
        }
        // The briefing, right.
        let bx = body.x + lw + 30.0 * k;
        let bw = body.w - lw - 30.0 * k;
        let mut y = body.y + 10.0 * k;
        let (title, lines, meta, id) = if self.sel == 0 {
            (
                "FREE HUNT".to_string(),
                vec!["No directive. The street is yours.".to_string(), "Harvest what you like. Come back when you like.".to_string()],
                "Esc > Recall to come back aboard".to_string(),
                None,
            )
        } else {
            let d = &self.defs[self.sel - 1];
            let mut meta = format!("{} min  ·  {} souls", (d.time_s() / 60.0).round(), d.souls());
            if !d.sanctioned() {
                meta.push_str("  ·  UNSANCTIONED");
            }
            (d.title().to_uppercase(), d.lines("briefing"), meta, Some(d.id.clone()))
        };
        glyphs(&title, vec2(bx, y), 12.0 * k, with_a(BILE, 0.7), t);
        y += 46.0 * k;
        text(&f.bold, &title, bx, y, 34.0 * k, BONE);
        y += 14.0 * k;
        if self.sel > 0 {
            let brief = self.defs[self.sel - 1].brief();
            y += 26.0 * k;
            wrap(&f.semi, &brief, bx, &mut y, bw, 21.0 * k, BILE);
        }
        y += 12.0 * k;
        for l in &lines {
            wrap(&f.medium, l, bx, &mut y, bw, 20.0 * k, with_a(BONE, 0.85));
            y += 6.0 * k;
        }
        text(&f.medium, &meta, bx, body.y + body.h - 70.0 * k, 18.0 * k, with_a(BONE, 0.6));
        // Descend.
        let br = Rect::new(bx, body.y + body.h - 54.0 * k, 220.0 * k, 46.0 * k);
        let hot = br.contains(vec2(mx, my));
        membrane(br, t, 5.5, if hot { BILE } else { FLESH }, 0.95);
        let s = "DESCEND";
        let w = width(&f.bold, s, 28.0 * k);
        text(&f.bold, s, br.x + br.w * 0.5 - w * 0.5, br.y + 32.0 * k, 28.0 * k, if hot { BILE } else { BONE });
        if (hot && click) || is_key_pressed(KeyCode::Enter) {
            return Some(ShipAction::Descend(id));
        }
        None
    }

    #[allow(clippy::too_many_arguments)]
    fn tree(&mut self, p: &mut Profile, f: &Fonts, t: f32, body: Rect, k: f32, mx: f32, my: f32, click: bool) {
        let cols = skills::BRANCHES.len() as f32;
        let cw = body.w / cols;
        self.hover_node = None;
        for (ci, branch) in skills::BRANCHES.iter().enumerate() {
            let x = body.x + ci as f32 * cw;
            text(&f.bold, branch, x + 4.0, body.y + 18.0 * k, 17.0 * k, with_a(BILE, 0.85));
            let mut y = body.y + 34.0 * k;
            for n in skills::NODES.iter().filter(|n| n.branch == *branch) {
                let lv = skills::level(&p.skills, n.id);
                let max = n.costs.len() as u32;
                let avail = skills::available(&p.skills, n.id);
                let cost = skills::next_cost(&p.skills, n.id);
                let r = Rect::new(x + 2.0, y, cw - 10.0, 62.0 * k);
                let hot = r.contains(vec2(mx, my));
                if hot {
                    self.hover_node = Some(n.id);
                }
                let afford = cost.map(|c| c <= p.souls_left()).unwrap_or(false);
                let tint = if lv > 0 { BILE } else if avail && afford { FLESH } else { mix(FLESH, DARK, 0.6) };
                draw_rectangle(r.x, r.y, r.w, r.h, with_a(DARK, 0.85));
                draw_rectangle_lines(r.x, r.y, r.w, r.h, if hot { 2.0 } else { 1.0 }, with_a(tint, if hot { 1.0 } else { 0.7 }));
                text(&f.semi, n.title, r.x + 6.0, r.y + 20.0 * k, 17.0 * k, if avail || lv > 0 { BONE } else { with_a(BONE, 0.4) });
                // Pips for levels.
                for i in 0..max {
                    let c = vec2(r.x + 10.0 + i as f32 * 14.0 * k, r.y + 34.0 * k);
                    if i < lv {
                        draw_circle(c.x, c.y, 4.0 * k, BILE);
                    } else {
                        draw_circle_lines(c.x, c.y, 4.0 * k, 1.0, with_a(BONE, 0.5));
                    }
                }
                let cs = match cost {
                    Some(c) => format!("{c} souls"),
                    None => "full".into(),
                };
                text(&f.medium, &cs, r.x + 6.0, r.y + 54.0 * k, 14.0 * k, if afford { BONE } else { with_a(BONE, 0.45) });
                if n.unlock.is_some() {
                    text(&f.bold, "POWER", r.x + r.w - 44.0 * k, r.y + 54.0 * k, 13.0 * k, with_a(BILE, 0.8));
                }
                if hot && click {
                    let left = p.souls_left();
                    match skills::buy(&mut p.skills, n.id, left) {
                        Some(c) => {
                            p.spent += c;
                            self.toast = Some((format!("{} {}", n.title.to_uppercase(), skills::level(&p.skills, n.id)), 0.0));
                        }
                        None => {
                            self.toast = Some((if !avail { "IT NEEDS WHAT COMES BEFORE IT".into() } else if cost.is_none() { "FULL".into() } else { "NOT ENOUGH SOULS".into() }, 0.0));
                        }
                    }
                }
                y += 70.0 * k;
            }
        }
        // What the hovered one does; Sandbox at the foot.
        if let Some(id) = self.hover_node {
            if let Some(n) = skills::node(id) {
                let mut y = body.y + body.h - 64.0 * k;
                wrap(&f.medium, n.text, body.x, &mut y, body.w * 0.7, 20.0 * k, BONE);
            }
        }
        let sb = p.settings.sandbox;
        let s = if sb { "SANDBOX: ON (every power open; the tree only upgrades)" } else { "SANDBOX: OFF (powers open through the tree)" };
        let w = width(&f.semi, s, 17.0 * k);
        let r = Rect::new(body.x + body.w - w - 10.0, body.y + body.h - 28.0 * k, w + 10.0, 26.0 * k);
        let hot = r.contains(vec2(mx, my));
        text(&f.semi, s, r.x + 5.0, r.y + 19.0 * k, 17.0 * k, if hot { BILE } else { with_a(BONE, 0.7) });
        if hot && click {
            p.settings.sandbox = !sb;
        }
        let _ = t;
    }
}

/// Words that wrap inside `w`, moving `y` down.
fn wrap(font: &Font, s: &str, x: f32, y: &mut f32, w: f32, size: f32, col: Color) {
    let mut line = String::new();
    for word in s.split_whitespace() {
        let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if width(font, &next, size) > w && !line.is_empty() {
            *y += size * 1.15;
            text(font, &line, x, *y, size, col);
            line = word.to_string();
        } else {
            line = next;
        }
    }
    if !line.is_empty() {
        *y += size * 1.15;
        text(font, &line, x, *y, size, col);
    }
}

/// The ship around the terminal.
fn backdrop(sw: f32, sh: f32, k: f32, t: f32, p: &Profile) {
    // Deep violet-black, darker at the foot.
    for i in 0..24 {
        let f = i as f32 / 24.0;
        let c = Color::new(0.06 - f * 0.04, 0.02, 0.07 - f * 0.04, 1.0);
        draw_rectangle(0.0, sh * f, sw, sh / 24.0 + 1.0, c);
    }
    // The window onto the planet, left.
    let wc = vec2(sw * 0.18, sh * 0.42);
    let wr = sh * 0.3;
    draw_circle(wc.x, wc.y, wr + 10.0 * k, Color::new(0.12, 0.05, 0.09, 1.0));
    draw_circle(wc.x, wc.y, wr, Color::new(0.01, 0.01, 0.03, 1.0));
    for s in 0..60 {
        let a = (s as f32 * 2.399).fract() * 6.283;
        let d = ((s as f32 * 0.618).fract()).sqrt() * wr * 0.95;
        let tw = 0.5 + 0.5 * (t * 2.0 + s as f32).sin();
        draw_circle(wc.x + a.cos() * d, wc.y + a.sin() * d, 1.0, Color::new(0.8, 0.85, 1.0, 0.3 + 0.5 * tw));
    }
    // The planet: a blue-green limb with drifting cloud bands.
    let pc = vec2(wc.x + wr * 0.25, wc.y + wr * 0.95);
    let pr = wr * 1.05;
    for i in 0..40 {
        let f = i as f32 / 40.0;
        let r = pr * (1.0 - f * 0.5);
        let c = Color::new(0.08 + 0.1 * f, 0.25 + 0.25 * f, 0.42 + 0.2 * f, 1.0);
        draw_circle(pc.x, pc.y, r, c);
    }
    for b in 0..6 {
        let y = pc.y - pr * (0.95 - b as f32 * 0.12);
        let off = (t * 0.02 * (b + 1) as f32 + b as f32).sin() * 40.0;
        draw_line(pc.x - pr * 0.8 + off, y, pc.x + pr * 0.6 + off, y + 6.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.18));
    }
    // Clip the planet to the window: paint the frame back over.
    for i in 0..48 {
        let a = i as f32 / 48.0 * 6.283;
        let a2 = (i + 1) as f32 / 48.0 * 6.283;
        let (o, o2) = (vec2(a.cos(), a.sin()), vec2(a2.cos(), a2.sin()));
        let inner = wc + o * wr;
        let inner2 = wc + o2 * wr;
        let outer = wc + o * wr * 2.2;
        let outer2 = wc + o2 * wr * 2.2;
        draw_triangle(inner, outer, outer2, Color::new(0.05, 0.02, 0.06, 1.0));
        draw_triangle(inner, outer2, inner2, Color::new(0.05, 0.02, 0.06, 1.0));
    }
    draw_circle_lines(wc.x, wc.y, wr + 4.0 * k, 6.0 * k, Color::new(0.3, 0.1, 0.14, 1.0));
    // Ribs of the dome.
    for i in 0..9 {
        let x = sw * (i as f32 + 0.5) / 9.0;
        let bow = (x - sw * 0.5) * 0.18;
        let pts: Vec<Vec2> = (0..=12).map(|j| {
            let f = j as f32 / 12.0;
            vec2(x + bow * (f * std::f32::consts::PI).sin(), sh * f)
        }).collect();
        for w in pts.windows(2) {
            draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 5.0 * k, Color::new(0.16, 0.07, 0.1, 0.7));
        }
    }
    // The Eye, above: it watches, and pulses with the handler's mood.
    let pulse = beat(t, 40.0);
    eye(vec2(sw * 0.18, sh * 0.08), 120.0 * k, 0.7 + 0.2 * pulse, BLOOD, t);
    // Specimen tanks along the foot: one body per specimen taken (up to five).
    let tanks = 5;
    let full = p.specimens.min(5);
    for i in 0..tanks {
        let x = sw * 0.04 + i as f32 * 48.0 * k;
        let y = sh * 0.58;
        let r = Rect::new(x, y + sh * 0.12, 36.0 * k, sh * 0.13);
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.1, 0.35, 0.3, 0.35));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(0.3, 0.6, 0.5, 0.6));
        if (i as u32) < full {
            let bob = (t * 0.8 + i as f32).sin() * 3.0;
            let cx = r.x + r.w * 0.5;
            let cy = r.y + r.h * 0.5 + bob;
            draw_circle(cx, cy - 22.0 * k, 5.0 * k, Color::new(0.1, 0.12, 0.12, 0.9));
            draw_rectangle(cx - 5.0 * k, cy - 16.0 * k, 10.0 * k, 22.0 * k, Color::new(0.1, 0.12, 0.12, 0.9));
            draw_line(cx - 3.0 * k, cy + 6.0 * k, cx - 5.0 * k, cy + 24.0 * k, 3.0 * k, Color::new(0.1, 0.12, 0.12, 0.9));
            draw_line(cx + 3.0 * k, cy + 6.0 * k, cx + 4.0 * k, cy + 24.0 * k, 3.0 * k, Color::new(0.1, 0.12, 0.12, 0.9));
        }
        for b in 0..3 {
            let by = r.y + r.h - ((t * 20.0 + b as f32 * 30.0 + i as f32 * 11.0) % r.h);
            draw_circle(r.x + r.w * (0.3 + 0.2 * b as f32), by, 1.5, Color::new(0.6, 1.0, 0.9, 0.5));
        }
    }
}
