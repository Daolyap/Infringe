//! After a directive: what you did, the rank, the souls, and what the
//! handler makes of it (the 3D game's debrief, ported). A click or Enter
//! takes you back aboard.

use super::organ::*;
use crate::sim::assignment::{Outcome, Run};
use macroquad::prelude::*;

pub struct Debrief {
    pub title: String,
    pub outcome: Outcome,
    pub why: String,
    pub rank: String,
    pub score: i64,
    pub tally: Vec<(String, u32)>,
    pub souls: u32,
    pub lines: Vec<String>,
    pub best: bool,
    /// What Peyleofshire Tonight made of it (the last few stories).
    pub headlines: Vec<String>,
    age: f32,
}

impl Debrief {
    pub fn new(run: &Run, best: bool) -> Debrief {
        let outcome = run.outcome.unwrap_or(Outcome::Failed);
        let how = match outcome {
            Outcome::Won => "won",
            Outcome::Over => "over",
            Outcome::Failed => "failed",
        };
        let tally = run
            .counts
            .iter()
            .filter(|(_, n)| **n > 0)
            .map(|(k, n)| (k.replace('_', " ").to_uppercase(), *n))
            .collect();
        Debrief {
            title: run.def.title().to_uppercase(),
            outcome,
            why: run.why.clone(),
            rank: run.rank(),
            score: run.score,
            tally,
            souls: run.souls(),
            lines: run.def.debrief(how),
            best,
            headlines: Vec::new(),
            age: 0.0,
        }
    }

    /// Draw it; true once you're done with it.
    pub fn draw(&mut self, f: &Fonts, t: f32, dt: f32) -> bool {
        self.age += dt;
        let (sw, sh) = (screen_width(), screen_height());
        let k = (sh / 720.0).max(0.6);
        clear_background(Color::new(0.03, 0.01, 0.02, 1.0));
        let panel = Rect::new(sw * 0.5 - 420.0 * k, sh * 0.5 - 290.0 * k, 840.0 * k, 580.0 * k);
        membrane(panel, t, 6.6, FLESH, 0.95);
        let (x, mut y) = (panel.x + 50.0 * k, panel.y + 70.0 * k);
        glyphs(&self.title, vec2(x, panel.y + 26.0 * k), 12.0 * k, with_a(BILE, 0.7), t);
        text(&f.bold, &self.title, x, y, 40.0 * k, BONE);
        let verdict = match self.outcome {
            Outcome::Won => ("DONE", BILE),
            Outcome::Over => ("OVER", BONE),
            Outcome::Failed => ("FAILED", BLOOD),
        };
        y += 40.0 * k;
        decode(&f.bold, verdict.0, x, y, 30.0 * k, verdict.1, self.age);
        if !self.why.is_empty() {
            text(&f.semi, &self.why, x + 120.0 * k, y, 20.0 * k, with_a(BONE, 0.7));
        }
        // The rank: a big letter that settles in.
        let rs = 150.0 * k * (1.0 + (0.6 - self.age).max(0.0) * 1.5);
        let w = width(&f.bold, &self.rank, rs);
        let rc = if self.rank == "F" { BLOOD } else { BILE };
        text(&f.bold, &self.rank, panel.x + panel.w - w - 60.0 * k, panel.y + 190.0 * k, rs, with_a(rc, (self.age * 2.0).min(1.0)));
        if self.best {
            text(&f.semi, "NEW BEST", panel.x + panel.w - 170.0 * k, panel.y + 222.0 * k, 20.0 * k, BILE);
        }
        y += 50.0 * k;
        text(&f.semi, &format!("SCORE  {}", self.score), x, y, 26.0 * k, BONE);
        y += 34.0 * k;
        // The tally, counting up.
        let shown = (self.age * 6.0) as usize;
        for (i, (name, n)) in self.tally.iter().enumerate().take(shown.min(8)) {
            let col_x = x + (i % 2) as f32 * 230.0 * k;
            let row_y = y + (i / 2) as f32 * 26.0 * k;
            text(&f.medium, &format!("{name}  {n}"), col_x, row_y, 19.0 * k, with_a(BONE, 0.8));
        }
        y += 4.0 * 26.0 * k + 10.0 * k;
        rune(0x53, vec2(x, y - 16.0 * k), 20.0 * k, BILE, t);
        text(&f.bold, &format!("+{} SOULS", self.souls), x + 28.0 * k, y + 4.0 * k, 26.0 * k, BILE);
        y += 40.0 * k;
        // The handler's verdict, line by line.
        for (i, l) in self.lines.iter().enumerate() {
            let start = 1.0 + i as f32 * 2.2;
            if self.age > start {
                let chars: String = l.chars().take(((self.age - start) * 45.0) as usize).collect();
                text(&f.semi, &chars, x, y, 21.0 * k, BONE);
                y += 28.0 * k;
            }
        }
        // The news, down the right side under the rank.
        if !self.headlines.is_empty() && self.age > 1.5 {
            let hx = x;
            let mut hy = panel.y + panel.h - 150.0 * k;
            let tab = "PEYLEOFSHIRE TONIGHT";
            let tw = width(&f.bold, tab, 15.0 * k) + 14.0 * k;
            draw_rectangle(hx, hy - 17.0 * k, tw, 22.0 * k, BLOOD);
            text(&f.bold, tab, hx + 7.0 * k, hy, 15.0 * k, BONE);
            hy += 30.0 * k;
            let room = panel.x + panel.w - 40.0 * k - hx;
            for h in self.headlines.iter() {
                for l in wrap(f, h, 18.0 * k, room) {
                    text(&f.semi, &l, hx, hy, 18.0 * k, with_a(BONE, 0.85));
                    hy += 21.0 * k;
                }
                hy += 4.0 * k;
            }
        }
        if self.age > 1.0 {
            let s = "CLICK TO RETURN TO THE SHIP";
            let w = width(&f.medium, s, 17.0 * k);
            text(&f.medium, s, panel.x + panel.w * 0.5 - w * 0.5, panel.y + panel.h - 24.0 * k, 17.0 * k, with_a(BONE, 0.5 + 0.3 * (t * 3.0).sin()));
        }
        self.age > 1.0 && (is_mouse_button_pressed(MouseButton::Left) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))
    }
}

fn wrap(f: &Fonts, s: &str, size: f32, room: f32) -> Vec<String> {
    let mut out = vec![String::new()];
    for w in s.split(' ') {
        let cur = out.last().unwrap();
        let next = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
        if width(&f.semi, &next, size) > room && !cur.is_empty() {
            out.push(w.to_string());
        } else {
            *out.last_mut().unwrap() = next;
        }
    }
    out
}
