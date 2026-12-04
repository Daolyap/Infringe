//! The wanted system and your conscience (Project Infringe's heat and
//! morality). Police don't know what you did until someone tells them: a
//! witness who saw it phones it in (kill or knock out the caller and the call
//! is cut off), or an officer sees it and radios at once. Stars bring a
//! bigger response; out of sight for a while, they cool.
//!
//! Corruption runs -100 (saviour) .. +100 (destroyer): innocents killed push
//! it up, harvesting more so; saving people pulls it back.

#[derive(Clone, Debug)]
pub struct Call {
    pub caller: u32,
    pub x: f32,
    pub y: f32,
    pub t: f32,
}

pub const CALL_S: f32 = 6.0;
pub const COOL_S: f32 = 22.0;
pub const MAX_STARS: u32 = 5;

#[derive(Clone, Debug, Default)]
pub struct Wanted {
    pub stars: u32,
    pub corruption: f32,
    pub calls: Vec<Call>,
    /// Where they think you are.
    pub last_known: Option<(f32, f32)>,
    /// Seconds since a fighter last saw you.
    pub unseen_t: f32,
    /// Short lines for the HUD ("CALL CUT OFF").
    pub notes: Vec<String>,
    pub innocents: u32,
    pub officers: u32,
}

impl Wanted {
    /// A death you're blamed for. `innocent`: a civilian.
    pub fn killed(&mut self, innocent: bool) {
        if innocent {
            self.innocents += 1;
            // Each one weighs less as you get used to it.
            let k = 1.0 - (self.corruption.max(0.0) / 160.0);
            self.corruption = (self.corruption + 2.5 * k).min(100.0);
        } else {
            self.officers += 1;
            self.corruption = (self.corruption + 0.8).min(100.0);
        }
    }

    pub fn harvested(&mut self) {
        self.corruption = (self.corruption + 6.0).min(100.0);
    }

    pub fn saved(&mut self) {
        self.corruption = (self.corruption - 4.0).max(-100.0);
    }

    /// A witness starts a call (one at a time per caller; calls close
    /// together merge).
    pub fn witness(&mut self, caller: u32, x: f32, y: f32) {
        if self.calls.iter().any(|c| c.caller == caller || (c.x - x).abs() < 200.0) {
            return;
        }
        self.calls.push(Call { caller, x, y, t: 0.0 });
    }

    /// An officer saw it: up a star now.
    pub fn spotted(&mut self, at: (f32, f32)) {
        if self.stars < MAX_STARS {
            self.stars += 1;
            self.notes.push(format!("SPOTTED: {}", stars_word(self.stars)));
        }
        self.last_known = Some(at);
        self.unseen_t = 0.0;
    }

    /// Advance the calls; `alive(caller)` says whether the caller can still talk.
    pub fn step(&mut self, dt: f32, you: (f32, f32), seen: bool, alive: impl Fn(u32) -> bool) {
        let mut done = Vec::new();
        let mut cut = 0;
        self.calls.retain_mut(|c| {
            if !alive(c.caller) {
                cut += 1;
                return false;
            }
            c.t += dt;
            if c.t >= CALL_S {
                done.push((c.x, c.y));
                return false;
            }
            true
        });
        for _ in 0..cut {
            self.notes.push("CALL CUT OFF".into());
        }
        for (x, y) in done {
            if self.stars < MAX_STARS {
                self.stars += 1;
            }
            self.last_known = Some((x, y));
            self.unseen_t = 0.0;
            self.notes.push(format!("REPORTED: {}", stars_word(self.stars)));
        }
        if seen {
            self.unseen_t = 0.0;
            if self.stars > 0 {
                self.last_known = Some(you);
            }
        } else if self.stars > 0 {
            self.unseen_t += dt;
            if self.unseen_t > COOL_S {
                self.stars -= 1;
                self.unseen_t = 0.0;
                self.notes.push(if self.stars == 0 { "THEY LOST YOU".into() } else { format!("COOLING: {}", stars_word(self.stars)) });
                if self.stars == 0 {
                    self.last_known = None;
                }
            }
        }
    }

    /// How many fighters the response wants on the ground.
    pub fn officers_wanted(&self) -> usize {
        [0, 2, 4, 6, 8, 10][self.stars as usize]
    }
}

pub fn stars_word(n: u32) -> &'static str {
    ["DORMANT", "CONSTABULARY", "ARMED RESPONSE", "AIR SUPPORT", "THE ARMY", "DEP / DECON"][n.min(5) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_raises_the_alert_unless_its_cut_off() {
        let mut w = Wanted::default();
        w.witness(7, 100.0, 50.0);
        for _ in 0..(CALL_S * 60.0) as usize + 2 {
            w.step(1.0 / 60.0, (0.0, 0.0), false, |_| true);
        }
        assert_eq!(w.stars, 1);
        let mut w2 = Wanted::default();
        w2.witness(7, 100.0, 50.0);
        w2.step(1.0, (0.0, 0.0), false, |_| true);
        w2.step(1.0, (0.0, 0.0), false, |_| false);
        assert_eq!(w2.stars, 0);
        assert!(w2.notes.iter().any(|n| n == "CALL CUT OFF"));
    }

    #[test]
    fn out_of_sight_they_cool() {
        let mut w = Wanted::default();
        w.spotted((0.0, 0.0));
        w.spotted((0.0, 0.0));
        assert_eq!(w.stars, 2);
        for _ in 0..(COOL_S * 60.0 * 2.2) as usize {
            w.step(1.0 / 60.0, (0.0, 0.0), false, |_| true);
        }
        assert_eq!(w.stars, 0);
    }

    #[test]
    fn killing_innocents_corrupts_less_each_time() {
        let mut w = Wanted::default();
        w.killed(true);
        let first = w.corruption;
        for _ in 0..40 {
            w.killed(true);
        }
        let before = w.corruption;
        w.killed(true);
        assert!(w.corruption - before < first, "desensitised");
    }
}
