//! The HUD as a biological visor (Project Infringe's look): a membrane rim
//! round the screen whose veins pulse with your heartbeat (faster when hurt,
//! red when hit), a sinew bar for your health, the alert as eyes that open,
//! souls in runes, the handler's words typed on a membrane, prompts as pods.

use super::organ::*;
use crate::sim::game::{Game, Held, HARVEST_S};
use crate::sim::wanted::{stars_word, CALL_S};
use macroquad::prelude::*;

pub struct Hud {
    pub toasts: Vec<(String, f32)>,
    flash: f32,
    last_health: f32,
    last_innocents: u32,
    desens_cue: f32,
    pub show_debug: bool,
}

impl Hud {
    pub fn new() -> Hud {
        Hud { toasts: Vec::new(), flash: 0.0, last_health: 100.0, last_innocents: 0, desens_cue: 0.0, show_debug: false }
    }

    pub fn draw(&mut self, g: &mut Game, f: &Fonts, t: f32, dt: f32, mouse: Vec2, debug: &str) {
        let (sw, sh) = (screen_width(), screen_height());
        let k = (sh / 720.0).max(0.6);
        let p = &g.player;
        let hp = (p.health / p.max_health).clamp(0.0, 1.0);
        if p.health < self.last_health - 0.5 {
            self.flash = 1.0;
        }
        self.last_health = p.health;
        self.flash = (self.flash - dt * 2.5).max(0.0);
        // Desensitisation (GAME_BRIEF 7.3): killing innocents recoils cold when uncorrupted, and pulses warm crimson when corrupt.
        if g.wanted.innocents > self.last_innocents {
            self.last_innocents = g.wanted.innocents;
            self.desens_cue = 1.0;
            if g.wanted.corruption >= 35.0 {
                g.hitstop = g.hitstop.max(0.085);
            }
        }
        self.desens_cue = (self.desens_cue - dt * 0.85).max(0.0);
        if self.desens_cue > 0.01 {
            let corr = g.wanted.corruption;
            let col = if corr >= 35.0 {
                Color::new(0.65, 0.08, 0.05, 0.16 * self.desens_cue)
            } else if corr < 12.0 {
                Color::new(0.08, 0.11, 0.14, 0.24 * self.desens_cue)
            } else {
                Color::new(0.25, 0.08, 0.09, 0.12 * self.desens_cue)
            };
            draw_rectangle(0.0, 0.0, sw, sh, col);
        }
        for n in g.wanted.notes.drain(..) {
            self.toasts.push((n, 0.0));
        }
        for tt in self.toasts.iter_mut() {
            tt.1 += dt;
        }
        self.toasts.retain(|x| x.1 < 3.5);

        self.rim(sw, sh, k, t, hp);

        // Health: a sinew bar, bottom left.
        let r = Rect::new(40.0 * k, sh - 70.0 * k, 300.0 * k, 16.0 * k);
        let col = mix(BLOOD, lighten(FLESH, 0.4), 0.3);
        sinew(r, hp, col, t, 0.3, 5);
        glyphs("VITAE", vec2(r.x, r.y - 26.0 * k), 12.0 * k, with_a(BILE, 0.8), t);
        text(&f.semi, "VITAE", r.x + 58.0 * k, r.y - 14.0 * k, 18.0 * k, with_a(BONE, 0.8));
        // Souls.
        let sx = r.x + r.w + 34.0 * k;
        rune(0x53, vec2(sx, r.y - 12.0 * k), 22.0 * k, BILE, t);
        text(&f.bold, &format!("{}", g.souls), sx + 22.0 * k, r.y + 10.0 * k, 34.0 * k, BONE);
        text(&f.medium, "SOULS", sx + 22.0 * k, r.y + 26.0 * k, 15.0 * k, with_a(BONE, 0.6));

        // Powers: a row of pods along the bottom, the one in hand swollen
        // and named; time bend's charge above them.
        {
            use crate::sim::powers::Power;
            let pw = &g.powers;
            let n = Power::ALL.len() as f32;
            let gap = 40.0 * k;
            let x0 = sw * 0.5 - gap * (n - 1.0) * 0.5;
            let y = sh - 46.0 * k;
            for (i, pwr) in Power::ALL.iter().enumerate() {
                let on = *pwr == pw.current;
                let open = pw.open[i];
                let c = vec2(x0 + gap * i as f32, y - if on { 6.0 * k } else { 0.0 });
                let col = if !open { with_a(FLESH, 0.4) } else if on { if pw.locked { BLOOD } else { BILE } } else { with_a(BONE, 0.6) };
                let left = if on && pwr.key() != 1 { 1.0 - pw.heat } else { 0.0 };
                pod(&f.bold, c, if on { 17.0 * k } else { 13.0 * k }, &format!("{}", pwr.key()), col, t, left, if on { 1.0 } else { 0.0 });
            }
            let name = pw.current.name();
            let fs = 20.0 * k;
            let w = width(&f.bold, name, fs);
            text(&f.bold, name, sw * 0.5 - w * 0.5, y - 30.0 * k, fs, with_a(if pw.locked { BLOOD } else { BONE }, 0.9));
            if pw.bend || pw.bend_charge < 1.0 {
                let r = Rect::new(sw * 0.5 - 90.0 * k, y - 64.0 * k, 180.0 * k, 8.0 * k);
                sinew(r, pw.bend_charge, if pw.bend { BILE } else { with_a(BONE, 0.5) }, t, 2.0, 3);
                let s = if pw.bend { "TIME BENT" } else { "TIME" };
                let w = width(&f.medium, s, 14.0 * k);
                text(&f.medium, s, sw * 0.5 - w * 0.5, r.y - 6.0 * k, 14.0 * k, with_a(BILE, 0.8));
            }
            if pw.bend {
                // The world drained and slowed: a cold wash over everything.
                draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.1, 0.35, 0.4, 0.12));
            }
        }

        // The alert: five eyes, top right.
        let stars = g.wanted.stars;
        let ex0 = sw - 40.0 * k - 5.0 * 46.0 * k;
        for i in 0..5 {
            let open = if (i as u32) < stars { 1.0 } else { 0.0 };
            let col = if (i as u32) < stars { BLOOD } else { with_a(FLESH, 0.6) };
            eye(vec2(ex0 + i as f32 * 46.0 * k + 20.0 * k, 46.0 * k), 36.0 * k, open, col, t + i as f32);
        }
        let word = stars_word(stars);
        let ww = width(&f.semi, word, 20.0 * k);
        text(&f.semi, word, sw - 40.0 * k - ww, 84.0 * k, 20.0 * k, if stars > 0 { lighten(BLOOD, 0.3) } else { with_a(BONE, 0.45) });
        // The street's hour (and rain), left of the alert word.
        let clock = format!("{}{}", g.sky.clock(), if g.sky.rain > 0.25 { "  RAIN" } else { "" });
        let cw = width(&f.medium, &clock, 16.0 * k);
        text(&f.medium, &clock, sw - 40.0 * k - ww - 24.0 * k - cw, 84.0 * k, 16.0 * k, with_a(BONE, 0.35));
        let mut ty = 112.0 * k;
        // Your form: human (nobody knows) or yourself (they see what you are).
        {
            let (s, c) = if g.disguised {
                ("HUMAN FORM  ·  H", with_a(BONE, 0.5))
            } else if g.watched() {
                ("SEEN AS YOU ARE", with_a(lighten(BLOOD, 0.3), 0.85))
            } else {
                ("UNWATCHED  ·  H: HUMAN FORM", with_a(BILE, 0.75))
            };
            let w = width(&f.medium, s, 16.0 * k);
            text(&f.medium, s, sw - 40.0 * k - w, ty, 16.0 * k, c);
            ty += 26.0 * k;
        }
        // Calls in progress.
        for c in &g.wanted.calls {
            let frac = c.t / CALL_S;
            let cx = sw - 52.0 * k;
            thorn_ring(vec2(cx, ty), 10.0 * k, frac, BLOOD, t);
            let s = "A WITNESS IS CALLING";
            let w = width(&f.semi, s, 18.0 * k);
            text(&f.semi, s, cx - 26.0 * k - w, ty + 6.0 * k, 18.0 * k, with_a(lighten(BLOOD, 0.4), 0.6 + 0.4 * (t * 6.0).sin().abs()));
            ty += 30.0 * k;
        }
        // Cooling: how long they've not seen you.
        if stars > 0 && g.wanted.unseen_t > 1.0 {
            let frac = g.wanted.unseen_t / crate::sim::wanted::COOL_S;
            let r2 = Rect::new(sw - 40.0 * k - 160.0 * k, ty - 4.0 * k, 160.0 * k, 6.0 * k);
            sinew(r2, 1.0 - frac, with_a(BILE, 0.8), t, 1.7, 3);
            text(&f.medium, "UNSEEN", r2.x - 58.0 * k, ty + 4.0 * k, 16.0 * k, with_a(BILE, 0.8));
            ty += 28.0 * k;
        }
        // Toasts under the alert.
        for (s, age) in &self.toasts {
            let a = (1.0 - (age - 2.6).max(0.0) / 0.9).clamp(0.0, 1.0);
            let w = width(&f.bold, s, 22.0 * k);
            decode(&f.bold, s, sw - 40.0 * k - w, ty + 10.0 * k, 22.0 * k, with_a(BONE, a), *age);
            ty += 30.0 * k;
        }

        // Corruption: top left, a mark on a sinew from saviour to destroyer.
        let c = g.wanted.corruption;
        let stage = crate::sim::handler::stage(c);
        let r3 = Rect::new(40.0 * k, 40.0 * k, 200.0 * k, 6.0 * k);
        let mx = r3.x + r3.w * (c + 100.0) / 200.0;
        draw_line(r3.x, r3.y, r3.x + r3.w, r3.y, 2.0 * k, with_a(FLESH, 0.7));
        draw_circle(mx, r3.y, (4.0 + 2.0 * beat(t, 50.0)) * k, if c > 0.0 { mix(BONE, BLOOD, c / 100.0) } else { mix(BONE, BILE, -c / 100.0) });
        text(&f.semi, &stage.to_uppercase(), r3.x, r3.y + 26.0 * k, 18.0 * k, with_a(BONE, 0.75));
        // The directive: what it wants, how far along, the clock.
        if let Some(a) = &g.assignment {
            let y = r3.y + 62.0 * k;
            let secs = a.time_left.max(0.0) as u32;
            let clock = format!("{}:{:02}", secs / 60, secs % 60);
            let title = a.def.title().to_uppercase();
            glyphs(&title, vec2(r3.x, y - 30.0 * k), 10.0 * k, with_a(BILE, 0.6), t);
            text(&f.bold, &title, r3.x, y, 24.0 * k, BONE);
            let tw = width(&f.bold, &title, 24.0 * k);
            let low = secs < 20 && a.outcome.is_none();
            text(&f.bold, &clock, r3.x + tw + 16.0 * k, y, 24.0 * k, if low && ((t * 4.0) as i32) % 2 == 0 { BLOOD } else { BILE });
            let line = match a.progress() {
                Some((n, need)) => format!("{}  {} / {}   ·   {}", a.def.count_label().to_uppercase(), n.min(need), need, a.score),
                None => format!("SCORE  {}", a.score),
            };
            text(&f.semi, &line, r3.x, y + 24.0 * k, 18.0 * k, with_a(BONE, 0.8));
            if let Some((n, need)) = a.progress() {
                sinew(Rect::new(r3.x, y + 34.0 * k, 220.0 * k, 6.0 * k), n as f32 / need.max(1) as f32, BILE, t, 7.0, 3);
            }
        }
        if self.show_debug {
            text(&f.medium, debug, r3.x, r3.y + 140.0 * k, 16.0 * k, with_a(BILE, 0.8));
        }

        // The rampage: the chain, its multiplier, the window draining.
        let cb = &g.combo;
        if cb.n >= 2 {
            let pulse = 1.0 + 0.35 * (1.0 - cb.since / 0.25).clamp(0.0, 1.0);
            let hot = ((cb.mult() - 1.0) / (crate::sim::combo::MAX_K - 1.0)).clamp(0.0, 1.0);
            let col = mix(BONE, BLOOD, 0.3 + 0.7 * hot);
            let right = sw - 40.0 * k;
            let y = sh * 0.36;
            // A dark lobe behind it so it reads over a lit street.
            membrane(Rect::new(right - 200.0 * k, y - 62.0 * k, 214.0 * k, 140.0 * k), t, 3.3, BLOOD, 0.7);
            let num = format!("{}", cb.n);
            let size = 64.0 * k * pulse;
            let nw = width(&f.bold, &num, size);
            text(&f.bold, &num, right - nw, y, size, col);
            let lab = format!("RAMPAGE  x{:.1}", cb.mult());
            let lw = width(&f.semi, &lab, 20.0 * k);
            text(&f.semi, &lab, right - lw, y + 28.0 * k, 20.0 * k, with_a(col, 0.85));
            let r = Rect::new(right - 180.0 * k, y + 40.0 * k, 180.0 * k, 6.0 * k);
            sinew(r, cb.t / cb.window(), col, t, 4.0, 3);
            if cb.pot >= 1.0 {
                let ps = format!("+{} SOULS", cb.pot.floor() as u32);
                let pw2 = width(&f.medium, &ps, 16.0 * k);
                text(&f.medium, &ps, right - pw2, y + 66.0 * k, 16.0 * k, with_a(BILE, 0.8));
            }
        } else if let Some((n, souls, age)) = cb.last {
            let a = (1.0 - (age - 2.5).max(0.0)).clamp(0.0, 1.0);
            let s = format!("CHAIN OF {n}");
            let right = sw - 40.0 * k;
            let w = width(&f.bold, &s, 30.0 * k);
            decode(&f.bold, &s, right - w, sh * 0.36, 30.0 * k, with_a(BONE, a), age);
            if souls > 0 {
                let s2 = format!("+{souls} SOULS");
                let w2 = width(&f.semi, &s2, 20.0 * k);
                text(&f.semi, &s2, right - w2, sh * 0.36 + 28.0 * k, 20.0 * k, with_a(BILE, a));
            }
        }

        // Prompts: what's in your grip.
        let base = vec2(sw * 0.5, sh - 150.0 * k);
        match g.held {
            Held::Person(id) => {
                let alive = g.people.get(id).map(|p| p.alive).unwrap_or(false);
                let mut x = base.x - 150.0 * k;
                if alive {
                    let frac = g.harvest_t / HARVEST_S;
                    pod(&f.bold, vec2(x, base.y), 18.0 * k, "E", BILE, t, 1.0, frac);
                    if frac > 0.0 {
                        thorn_ring(vec2(x, base.y), 28.0 * k, frac, BILE, t);
                    }
                    text(&f.semi, "HOLD: HARVEST", x + 28.0 * k, base.y + 7.0 * k, 20.0 * k, with_a(BONE, 0.85));
                    x += 190.0 * k;
                }
                pod(&f.bold, vec2(x, base.y), 18.0 * k, "LMB", BONE, t, 1.0, 0.0);
                text(&f.semi, "THROW", x + 28.0 * k, base.y + 7.0 * k, 20.0 * k, with_a(BONE, 0.85));
            }
            Held::Piece(_) | Held::Car => {
                pod(&f.bold, vec2(base.x - 110.0 * k, base.y), 18.0 * k, "LMB", BONE, t, 1.0, 0.0);
                text(&f.semi, "SWING", base.x - 82.0 * k, base.y + 7.0 * k, 20.0 * k, with_a(BONE, 0.85));
                pod(&f.bold, vec2(base.x + 20.0 * k, base.y), 18.0 * k, "RMB", BONE, t, 1.0, 0.0);
                text(&f.semi, "THROW", base.x + 48.0 * k, base.y + 7.0 * k, 20.0 * k, with_a(BONE, 0.85));
            }
            Held::None => {}
        }

        // The handler speaks.
        if let Some((line, age)) = &g.handler.line {
            let size = 26.0 * k;
            let shown: String = line.chars().take((age * 45.0) as usize).collect();
            let w = width(&f.semi, line, size).min(sw * 0.7);
            let fade = (1.0 - (age - crate::sim::handler::hold_s(line)).max(0.0) / 0.6).clamp(0.0, 1.0);
            let r4 = Rect::new(sw * 0.5 - w * 0.5 - 30.0 * k, sh - 118.0 * k, w + 60.0 * k, 64.0 * k);
            membrane(r4, t, 2.3, FLESH, 0.85 * fade);
            glyphs("JRVXBH", vec2(r4.x + 22.0 * k, r4.y + 10.0 * k), 10.0 * k, with_a(BILE, 0.8 * fade), t);
            text(&f.medium, "J-RV7XBH", r4.x + 96.0 * k, r4.y + 20.0 * k, 15.0 * k, with_a(BILE, 0.8 * fade));
            text(&f.semi, &shown, r4.x + 30.0 * k, r4.y + 48.0 * k, size, with_a(BONE, fade));
        }

        // Crosshair: a small ring of thorns; the haymaker and leap charge grow it.
        let charge = (p.charge / p.t.haymaker_s).min(1.0);
        thorn_ring(mouse, 7.0 * k, 1.0, with_a(BONE, 0.55), t);
        if charge > 0.05 {
            thorn_ring(mouse, 13.0 * k, charge, if charge >= 1.0 { BILE } else { BONE }, t);
        }
        if p.leap > 0.05 {
            thorn_ring(mouse, 19.0 * k, p.leap, BLOOD, t);
        }
        // A power's charge: a ring that empties as you use it.
        if g.powers.heat > 0.01 {
            let pw = &g.powers;
            thorn_ring(mouse, 25.0 * k, 1.0 - pw.heat, if pw.locked { BLOOD } else { BILE }, t);
        }

        self.rival_parts(g, f, t, sw, sh, k);
        news_ticker(g, f, t, sw, sh, k);
        relic_parts(g, f, t, sw, sh, k);

        // Down.
        if p.down {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.1, 0.0, 0.0, 0.45));
            let s = "SIGNAL LOST";
            let w = width(&f.bold, s, 64.0 * k);
            decode(&f.bold, s, sw * 0.5 - w * 0.5, sh * 0.5, 64.0 * k, BONE, g.down_age());
        }
    }

    /// The rival's bar, the takedown prompts, the mash bar, absorbing.
    fn rival_parts(&mut self, g: &Game, f: &Fonts, t: f32, sw: f32, sh: f32, k: f32) {
        use crate::sim::rival::{Mode, RKind, ABSORB_S};
        let kind_col = |k: RKind| match k {
            RKind::Paragon => mix(BONE, BILE, 0.2),
            RKind::Carrion => BLOOD,
            RKind::Bulwark => mix(BONE, Color::new(0.45, 0.42, 0.38, 1.0), 0.6),
            RKind::Blitz => Color::new(0.93, 0.8, 0.2, 1.0),
        };
        if let Some(a) = g.ally.as_ref().filter(|a| a.mode != Mode::Dead) {
            // The second one: a thinner bar under the first.
            let bw = 300.0 * k;
            let rect = Rect::new(sw * 0.5 - bw * 0.5, 150.0 * k, bw, 8.0 * k);
            sinew(rect, a.pool / a.max_pool, kind_col(a.kind), t, 3.0, 4);
            let title = a.title();
            let fs = 16.0 * k;
            let w = width(&f.semi, &title, fs);
            text(&f.semi, &title, sw * 0.5 - w * 0.5, rect.y - 5.0 * k, fs, BONE);
        }
        if let Some(r) = &g.rival {
            if r.mode != Mode::Dead {
                // A bar of sinew across the top, its name, and what it's doing.
                let bw = 520.0 * k;
                let rect = Rect::new(sw * 0.5 - bw * 0.5, 74.0 * k, bw, 14.0 * k);
                let col = kind_col(r.kind);
                sinew(rect, r.pool / r.max_pool, col, t, 4.0, 6);
                let title = r.title();
                let fs = 24.0 * k;
                let w = width(&f.bold, &title, fs);
                text(&f.bold, &title, sw * 0.5 - w * 0.5, rect.y - 8.0 * k, fs, BONE);
                let state = match r.mode {
                    Mode::Open | Mode::Stagger => Some(("OPEN", BILE)),
                    Mode::Broken => Some(("BROKEN", BLOOD)),
                    Mode::Tell(_) => Some(("!", Color::new(1.0, 0.6, 0.15, 1.0))),
                    _ => None,
                };
                if let Some((s, c)) = state {
                    if s != "OPEN" || ((t * 10.0) as i32) % 2 == 0 {
                        let w = width(&f.bold, s, 22.0 * k);
                        text(&f.bold, s, sw * 0.5 - w * 0.5, rect.y + 40.0 * k, 22.0 * k, c);
                    }
                }
                if r.mode == Mode::Carry {
                    // Mash E.
                    let c = vec2(sw * 0.5, sh * 0.62);
                    let left = r.mash as f32 / r.mash_needed() as f32;
                    pod(&f.bold, c, 34.0 * k + (t * 30.0).sin().abs() * 4.0 * k, "E", BILE, t, left, 1.0);
                    let s = "BREAK FREE";
                    let w = width(&f.bold, s, 22.0 * k);
                    text(&f.bold, s, c.x - w * 0.5, c.y + 64.0 * k, 22.0 * k, BONE);
                }
            }
            if r.corpse.is_some() {
                let c = vec2(sw * 0.5, sh * 0.7);
                pod(&f.bold, c, 26.0 * k, "E", BILE, t, r.absorb_t / ABSORB_S, if r.absorb_t > 0.0 { 1.0 } else { 0.0 });
                let s = "HOLD: ABSORB";
                let w = width(&f.semi, s, 20.0 * k);
                text(&f.semi, s, c.x - w * 0.5, c.y + 52.0 * k, 20.0 * k, BONE);
            }
        }
        // A takedown prompt: a big key, a ring closing on it.
        if let Some(c) = &g.clash {
            if let Some(key) = c.prompt {
                let left = 1.0 - (c.t / crate::sim::clash::WINDOW).min(1.0);
                let at = vec2(sw * 0.5, sh * 0.38);
                draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.05, 0.0, 0.02, 0.25));
                pod(&f.bold, at, 46.0 * k, key.label(), BILE, t, left, 1.0);
                let w = width(&f.bold, c.label, 30.0 * k);
                text(&f.bold, c.label, at.x - w * 0.5, at.y + 86.0 * k, 30.0 * k, BONE);
            }
        } else if let Some(h) = g.takedown_hint() {
            let at = vec2(sw * 0.5 + 120.0 * k, sh * 0.55);
            pod(&f.bold, at, 18.0 * k, "E", BILE, t, 0.0, 0.5);
            text(&f.semi, h, at.x + 28.0 * k, at.y + 8.0 * k, 22.0 * k, BONE);
        }
    }

    /// The visor's rim: dark flesh round the edges, thick in the corners,
    /// veins that pulse with the heart; thicker and redder when hurt.
    fn rim(&self, sw: f32, sh: f32, k: f32, t: f32, hp: f32) {
        let low = (1.0 - hp / 0.6).clamp(0.0, 1.0);
        let bpm = 58.0 + (1.0 - hp) * 80.0;
        let pulse = beat(t, bpm);
        let th = (14.0 + 26.0 * low + 6.0 * pulse * low) * k;
        let red = (self.flash * 0.8 + low * 0.5).min(1.0);
        let col = mix(DARK, darken(BLOOD, 0.4), red);
        let n = 64;
        // Edges as strips whose inner edge wobbles; corners grow.
        let edge = |u: f32, side: usize| -> (Vec2, Vec2) {
            let corner = (1.0 - ((u - 0.5).abs() * 2.0)).powi(6);
            let wob = (u * 23.0 + side as f32 * 5.0 + t * 0.8).sin() * 3.0 * k;
            let d = th * (1.0 + 2.4 * (1.0 - corner)) * 0.6 + wob;
            match side {
                0 => (vec2(u * sw, 0.0), vec2(u * sw, d)),
                1 => (vec2(sw, u * sh), vec2(sw - d, u * sh)),
                2 => (vec2(u * sw, sh), vec2(u * sw, sh - d)),
                _ => (vec2(0.0, u * sh), vec2(d, u * sh)),
            }
        };
        for side in 0..4 {
            for i in 0..n {
                let (a0, a1) = edge(i as f32 / n as f32, side);
                let (b0, b1) = edge((i + 1) as f32 / n as f32, side);
                draw_triangle(a0, b0, b1, with_a(col, 0.92));
                draw_triangle(a0, b1, a1, with_a(col, 0.92));
                // The wet rim line.
                draw_line(a1.x, a1.y, b1.x, b1.y, 1.6 * k, with_a(lighten(mix(FLESH, BLOOD, red), 0.2 + 0.3 * pulse), 0.8));
            }
        }
        // Veins from the corners inward.
        let vc = with_a(lighten(mix(FLESH, BLOOD, red), 0.3), 0.25 + 0.35 * pulse + 0.3 * red);
        for (ci, (cx, cy)) in [(0.0, 0.0), (sw, 0.0), (sw, sh), (0.0, sh)].iter().enumerate() {
            let dir = vec2(sw * 0.5 - cx, sh * 0.5 - cy).normalize();
            let side = vec2(-dir.y, dir.x);
            for v in 0..4 {
                let len = (60.0 + 40.0 * v as f32 + 80.0 * low) * k;
                let spread = (v as f32 - 1.5) * 0.35;
                let d = (dir + side * spread).normalize();
                let mut prev = vec2(*cx, *cy);
                for s in 1..10 {
                    let f = s as f32 / 9.0;
                    let p = vec2(*cx, *cy) + d * len * f + side * ((f * 6.0 + v as f32 + ci as f32 + t * 0.7).sin() * 6.0 * k * f);
                    draw_line(prev.x, prev.y, p.x, p.y, (2.2 - f * 1.4) * k, vc);
                    prev = p;
                }
            }
        }
    }
}

/// Peyleofshire Tonight breaking in: a red tab and the headline crawling
/// across a strip near the top of the visor.
fn news_ticker(g: &Game, f: &Fonts, t: f32, sw: f32, _sh: f32, k: f32) {
    let Some(s) = g.news.on_air() else { return };
    let fade = (s.age / 0.4).min(1.0) * ((crate::sim::news::SHOW_S - s.age) / 0.6).clamp(0.0, 1.0);
    let (y, h, x0, w) = (112.0 * k, 30.0 * k, sw * 0.18, sw * 0.64);
    draw_rectangle(x0, y, w, h, Color::new(0.04, 0.04, 0.06, 0.82 * fade));
    let tab = "PEYLEOFSHIRE TONIGHT";
    let tw = width(&f.bold, tab, 15.0 * k) + 18.0 * k;
    draw_rectangle(x0, y, tw, h, Color::new(0.78, 0.07, 0.07, fade));
    text(&f.bold, tab, x0 + 9.0 * k, y + h * 0.68, 15.0 * k, Color::new(1.0, 0.95, 0.9, fade));
    let line = match &s.rolo {
        Some(r) => format!("{}    \u{2022}    {}", s.headline, r),
        None => s.headline.clone(),
    };
    let size = 17.0 * k;
    let left = x0 + tw + 10.0 * k;
    let room = x0 + w - 22.0 * k - left;
    let lw = width(&f.semi, &line, size);
    let off = if lw <= room { 0.0 } else { ((s.age - 1.2).max(0.0) * 70.0 * k).min(lw - room) };
    // Only the characters inside the strip.
    let chars: Vec<char> = line.chars().collect();
    let mut start = 0;
    while start < chars.len() && width(&f.semi, &chars[..=start].iter().collect::<String>(), size) <= off {
        start += 1;
    }
    let skipped = width(&f.semi, &chars[..start].iter().collect::<String>(), size);
    let mut end = start;
    while end < chars.len() && width(&f.semi, &chars[start..=end].iter().collect::<String>(), size) <= room {
        end += 1;
    }
    let shown: String = chars[start..end].iter().collect();
    text(&f.semi, &shown, left + skipped - off, y + h * 0.7, size, Color::new(0.97, 0.93, 0.86, fade));
    let blink = if ((t * 3.0) as i32) % 2 == 0 { 1.0 } else { 0.35 };
    draw_circle(x0 + w - 10.0 * k, y + h * 0.5, 4.0 * k, Color::new(1.0, 0.2, 0.15, fade * blink));
}

/// A lost peer: the visor feels the remains (a pulse at the edge on their
/// side, stronger as you near), the hold-E prompt at arm's reach, and the
/// memory itself, line by line, once you've taken them in.
fn relic_parts(g: &Game, f: &Fonts, t: f32, sw: f32, sh: f32, k: f32) {
    use crate::sim::relics::{ABSORB_S, LINE_S, REACH};
    if let (Some(r), Some((near, side))) = (&g.relic, g.relic_sense()) {
        let (px, py) = g.player.chest();
        let reach = (r.x - px).abs() < REACH && (r.y - py).abs() < REACH + 10.0;
        if reach {
            let c = vec2(sw * 0.5, sh * 0.7);
            pod(&f.bold, c, 26.0 * k, "E", BILE, t, r.hold / ABSORB_S, if r.hold > 0.0 { 1.0 } else { 0.0 });
            let s = "HOLD: TAKE THEM IN";
            let w = width(&f.semi, s, 20.0 * k);
            text(&f.semi, s, c.x - w * 0.5, c.y + 52.0 * k, 20.0 * k, BONE);
        }
        let near = if reach || near > 0.97 { 0.0 } else { near };
        let beat = 0.5 + 0.5 * (t * (2.0 + near * 4.0)).sin();
        let a = near * (0.25 + 0.35 * beat);
        let x = if side > 0.0 { sw - 26.0 * k } else { 26.0 * k };
        for i in 0..10 {
            let y = sh * 0.3 + i as f32 * sh * 0.04;
            draw_circle(x, y, (6.0 + near * 8.0) * k, with_a(BILE, a * (1.0 - (i as f32 - 4.5).abs() / 5.0)));
        }
        if near > 0.15 {
            let s = "SOMETHING OF YOUR KIND";
            let w = width(&f.semi, s, 18.0 * k);
            let tx = if side > 0.0 { sw - w - 48.0 * k } else { 48.0 * k };
            text(&f.semi, s, tx, sh * 0.5, 18.0 * k, with_a(BILE, a + 0.15));
        }
    }
    let Some(p) = &g.memory else { return };
    let m = &p.memory;
    let end = 1.5 + m.lines.len() as f32 * LINE_S + 1.0;
    let fade = (p.age / 0.8).min(1.0) * ((end - p.age) / 1.0).clamp(0.0, 1.0);
    // The world dims and tints while it plays.
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.06, 0.07, 0.45 * fade));
    let cx = sw * 0.5;
    let y0 = sh * 0.26;
    let head = format!("MEMORY OF {}", m.peer);
    let hw = width(&f.medium, &head, 17.0 * k);
    text(&f.medium, &head, cx - hw * 0.5, y0, 17.0 * k, with_a(BILE, 0.85 * fade));
    glyphs(&m.peer, vec2(cx - 40.0 * k, y0 + 10.0 * k), 12.0 * k, with_a(BILE, 0.6 * fade), t);
    let tw = width(&f.bold, &m.title, 40.0 * k);
    decode(&f.bold, &m.title, cx - tw * 0.5, y0 + 64.0 * k, 40.0 * k, with_a(BONE, fade), p.age);
    let mut y = y0 + 120.0 * k;
    for (i, l) in m.lines.iter().enumerate() {
        let start = 1.5 + i as f32 * LINE_S;
        if p.age < start {
            break;
        }
        let shown: String = l.chars().take(((p.age - start) * 40.0) as usize).collect();
        let lw = width(&f.semi, l, 24.0 * k);
        let la = if i + 1 == m.lines.len() || p.age < start + LINE_S { 1.0 } else { 0.55 };
        text(&f.semi, &shown, cx - lw * 0.5, y, 24.0 * k, with_a(BONE, la * fade));
        y += 36.0 * k;
    }
}
