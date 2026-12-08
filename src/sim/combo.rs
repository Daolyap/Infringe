//! The rampage meter: kills in quick succession chain into a combo. Each kill
//! refreshes a short window (it tightens as the chain grows); the multiplier
//! climbs every few kills, and every kill at a multiplier above one puts
//! souls in the pot, paid out when the chain breaks. The handler notices the
//! big ones.

use super::game::Game;
use super::world::DT;

/// Seconds a chain waits for the next kill, at first and at its tightest.
pub const WINDOW_S: f32 = 4.0;
pub const WINDOW_MIN_S: f32 = 2.2;
/// Kills per step of the multiplier, each step worth this much, and the cap.
pub const STEP_KILLS: u32 = 5;
pub const STEP_K: f32 = 0.5;
pub const MAX_K: f32 = 4.0;
/// Souls into the pot per kill for each whole point of multiplier above one.
pub const POT_PER_K: f32 = 0.4;
/// Chains the handler remarks on.
pub const MILESTONES: [u32; 4] = [10, 25, 50, 100];

#[derive(Clone, Default, Debug)]
pub struct Combo {
    /// Kills in the chain.
    pub n: u32,
    /// Seconds left before it breaks.
    pub t: f32,
    /// Souls owed (whole ones paid when it breaks).
    pub pot: f32,
    /// The longest chain this street.
    pub best: u32,
    /// Seconds since the last kill joined (the HUD pulses on it).
    pub since: f32,
    /// Last chain's payout (n, souls) and its age, for the HUD.
    pub last: Option<(u32, u32, f32)>,
    seen_kills: u32,
}

impl Combo {
    pub fn mult(&self) -> f32 {
        (1.0 + (self.n / STEP_KILLS) as f32 * STEP_K).min(MAX_K)
    }

    pub fn window(&self) -> f32 {
        (WINDOW_S - self.n as f32 * 0.04).max(WINDOW_MIN_S)
    }

    /// One kill joins the chain; returns the milestone it reached, if any.
    pub fn kill(&mut self) -> Option<u32> {
        self.n += 1;
        self.t = self.window();
        self.since = 0.0;
        self.pot += (self.mult() - 1.0) * POT_PER_K;
        self.best = self.best.max(self.n);
        MILESTONES.contains(&self.n).then_some(self.n)
    }

    /// Time passes; returns (chain length, souls) when the chain breaks.
    pub fn tick(&mut self, dt: f32) -> Option<(u32, u32)> {
        self.since += dt;
        if let Some(l) = self.last.as_mut() {
            l.2 += dt;
            if l.2 > 3.5 {
                self.last = None;
            }
        }
        if self.n == 0 {
            return None;
        }
        self.t -= dt;
        if self.t > 0.0 {
            return None;
        }
        let out = (self.n, self.pot.floor() as u32);
        self.n = 0;
        self.pot = 0.0;
        self.t = 0.0;
        if out.0 >= STEP_KILLS {
            self.last = Some((out.0, out.1, 0.0));
        }
        Some(out)
    }
}

impl Game {
    pub(crate) fn combo_step(&mut self) {
        let new = self.kills.saturating_sub(self.combo.seen_kills);
        self.combo.seen_kills = self.kills;
        let c = self.wanted.corruption;
        for _ in 0..new {
            if let Some(m) = self.combo.kill() {
                self.wanted.notes.push(format!("RAMPAGE {m}"));
                self.handler.react(if m >= 50 { "combo_big" } else { "combo" }, c, 0.0, 1.0);
            }
        }
        if let Some((n, souls)) = self.combo.tick(DT) {
            if souls > 0 {
                self.souls += souls;
                self.wanted.notes.push(format!("CHAIN OF {n}  +{souls} SOULS"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quick_chain_builds_and_pays_when_it_breaks() {
        let mut c = Combo::default();
        for _ in 0..12 {
            c.kill();
            assert!(c.tick(0.5).is_none(), "still going");
        }
        assert_eq!(c.n, 12);
        assert!((c.mult() - 2.0).abs() < 1e-4, "x{}", c.mult());
        let mut out = None;
        for _ in 0..600 {
            if let Some(o) = c.tick(DT) {
                out = Some(o);
                break;
            }
        }
        let (n, souls) = out.expect("it breaks");
        assert_eq!(n, 12);
        // Kills 5-9 at x1.5 (0.2 each) and 10-12 at x2 (0.4 each): 2.2.
        assert_eq!(souls, 2);
        assert_eq!(c.n, 0);
        assert_eq!(c.best, 12);
    }

    #[test]
    fn slow_kills_never_chain() {
        let mut c = Combo::default();
        let mut paid = 0;
        for _ in 0..20 {
            c.kill();
            for _ in 0..(WINDOW_S / DT) as usize + 2 {
                if let Some((_, s)) = c.tick(DT) {
                    paid += s;
                }
            }
        }
        assert_eq!(c.best, 1);
        assert_eq!(paid, 0);
    }

    #[test]
    fn the_multiplier_caps_and_the_window_tightens() {
        let mut c = Combo::default();
        for _ in 0..200 {
            c.kill();
        }
        assert_eq!(c.mult(), MAX_K);
        assert_eq!(c.window(), WINDOW_MIN_S);
    }

    #[test]
    fn kills_in_the_game_feed_the_meter() {
        let mut g = Game::new(3, 2400, 900);
        let s0 = g.souls;
        for _ in 0..30 {
            g.kills += 1;
            g.combo_step();
        }
        assert_eq!(g.combo.n, 30);
        assert!(g.wanted.notes.iter().any(|n| n.contains("RAMPAGE 10")));
        for _ in 0..400 {
            g.combo_step();
        }
        assert_eq!(g.combo.n, 0);
        assert!(g.souls > s0, "the pot paid out");
    }
}
