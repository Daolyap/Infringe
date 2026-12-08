//! Abduction experiments (STORY.md mission types: "the victim ends up aboard
//! the ship and you run experiments on them as minigames"). Everyone the
//! beam takes alive waits in the lab as a subject. Each experiment is short
//! and pays souls by how well it went:
//! - Extraction: hold to draw the soul out; keep the needle inside the
//!   drifting band. Inside, the draw fills; outside, the subject strains, and
//!   at full strain they die on the slab (a soul, no more).
//! - Mapping: the nerves light up in order; touch them back in that order.

use super::rng::Rng;

/// Seconds an extraction may take before the subject gives out.
pub const EXTRACT_S: f32 = 12.0;
/// How wide the band is (0..1 of the gauge).
pub const BAND: f32 = 0.2;
/// Nerve points on the body (the lab draws them at fixed spots).
pub const NODES: usize = 7;
/// How many to remember.
pub const SEQ: usize = 5;
/// Each lights for this long while shown.
pub const SHOW_S: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Extract,
    Map,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub souls: u32,
    /// Died on the slab.
    pub died: bool,
    /// 0..1, how well.
    pub quality: f32,
}

#[derive(Clone)]
pub struct Experiment {
    pub kind: Kind,
    pub t: f32,
    rng: Rng,
    // Extraction.
    pub needle: f32,
    pub needle_v: f32,
    pub band: f32,
    band_v: f32,
    pub drawn: f32,
    pub strain: f32,
    // Mapping.
    pub seq: Vec<usize>,
    /// How many touched right so far; `None` once wrong.
    pub got: Option<usize>,
    pub outcome: Option<Outcome>,
}

impl Experiment {
    pub fn new(kind: Kind, seed: u64) -> Experiment {
        let mut rng = Rng::new(seed ^ 0x1AB);
        let mut seq = Vec::new();
        while seq.len() < SEQ {
            let n = rng.below(NODES as u32) as usize;
            if seq.last() != Some(&n) {
                seq.push(n);
            }
        }
        Experiment { kind, t: 0.0, rng, needle: 0.0, needle_v: 0.0, band: 0.5, band_v: 0.0, drawn: 0.0, strain: 0.0, seq, got: Some(0), outcome: None }
    }

    /// Mapping: the node lit now while the sequence is being shown.
    pub fn lit(&self) -> Option<usize> {
        if self.kind != Kind::Map {
            return None;
        }
        let i = ((self.t - 0.8) / SHOW_S).floor();
        (i >= 0.0 && (i as usize) < SEQ && (self.t - 0.8) % SHOW_S < SHOW_S * 0.8).then(|| self.seq[i as usize])
    }

    /// Mapping: the sequence has been shown; your turn.
    pub fn your_turn(&self) -> bool {
        self.kind == Kind::Map && self.t > 0.8 + SHOW_S * SEQ as f32
    }

    /// A tick: `hold` is the button held (extraction).
    pub fn step(&mut self, dt: f32, hold: bool) {
        if self.outcome.is_some() {
            return;
        }
        self.t += dt;
        if self.kind != Kind::Extract {
            return;
        }
        // The needle rises while you hold and sinks when you let go.
        self.needle_v += if hold { 2.6 } else { -2.2 } * dt;
        self.needle_v *= 1.0 - 2.5 * dt;
        self.needle = (self.needle + self.needle_v * dt).clamp(0.0, 1.0);
        if self.needle <= 0.0 || self.needle >= 1.0 {
            self.needle_v = 0.0;
        }
        // The band wanders, faster as the draw goes on.
        if self.rng.chance(dt * 1.5) {
            self.band_v = self.rng.range(-0.35, 0.35) * (1.0 + self.drawn);
        }
        self.band = (self.band + self.band_v * dt).clamp(BAND * 0.5, 1.0 - BAND * 0.5);
        if self.band <= BAND * 0.5 || self.band >= 1.0 - BAND * 0.5 {
            self.band_v = -self.band_v;
        }
        if self.inside() {
            self.drawn = (self.drawn + dt / 6.0).min(1.0);
        } else if self.t > 1.0 {
            self.strain = (self.strain + dt / 3.5).min(1.0);
        }
        if self.drawn >= 1.0 {
            let q = 1.0 - self.strain;
            self.outcome = Some(Outcome { souls: 3 + (q * 4.0).round() as u32, died: false, quality: q });
        } else if self.strain >= 1.0 || self.t > EXTRACT_S {
            self.outcome = Some(Outcome { souls: 1, died: true, quality: self.drawn * 0.5 });
        }
    }

    pub fn inside(&self) -> bool {
        (self.needle - self.band).abs() < BAND * 0.5
    }

    /// Mapping: you touched node `n`.
    pub fn touch(&mut self, n: usize) {
        if self.kind != Kind::Map || !self.your_turn() || self.outcome.is_some() {
            return;
        }
        let Some(k) = self.got else { return };
        if self.seq[k] == n {
            self.got = Some(k + 1);
            if k + 1 == SEQ {
                self.outcome = Some(Outcome { souls: SEQ as u32 + 2, died: false, quality: 1.0 });
            }
        } else {
            self.got = None;
            // A wrong nerve: the subject seizes and dies.
            self.outcome = Some(Outcome { souls: 1 + k as u32, died: true, quality: k as f32 / SEQ as f32 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn a_steady_hand_draws_the_soul_and_a_careless_one_kills() {
        // Following the band: hold when below it, let go above.
        let mut e = Experiment::new(Kind::Extract, 3);
        for _ in 0..(EXTRACT_S / DT) as usize {
            let hold = e.needle < e.band - 0.02 || (e.needle < e.band + 0.02 && e.needle_v < 0.0);
            e.step(DT, hold);
        }
        let o = e.outcome.clone().expect("done in time");
        assert!(!o.died && o.souls >= 5, "{o:?}");
        // Never holding: the needle lies at the bottom, the band wanders off, they die.
        let mut e = Experiment::new(Kind::Extract, 3);
        for _ in 0..(EXTRACT_S / DT) as usize + 2 {
            e.step(DT, false);
        }
        let o = e.outcome.expect("over");
        assert!(o.died && o.souls == 1, "{o:?}");
    }

    #[test]
    fn mapping_the_nerves_in_order() {
        let mut e = Experiment::new(Kind::Map, 9);
        assert_eq!(e.seq.len(), SEQ);
        assert!(e.seq.windows(2).all(|w| w[0] != w[1]), "no repeats in a row");
        // Touching before it's shown does nothing.
        e.touch(e.seq[0]);
        assert_eq!(e.got, Some(0));
        let mut shown = Vec::new();
        while !e.your_turn() {
            e.step(DT, false);
            if let Some(n) = e.lit() {
                if shown.last() != Some(&n) {
                    shown.push(n);
                }
            }
        }
        assert_eq!(shown, e.seq, "the sequence is shown in order");
        for n in e.seq.clone() {
            e.touch(n);
        }
        let o = e.outcome.clone().unwrap();
        assert!(!o.died && o.souls == SEQ as u32 + 2);
        // A wrong touch ends it.
        let mut e = Experiment::new(Kind::Map, 9);
        while !e.your_turn() {
            e.step(DT, false);
        }
        let first = e.seq[0];
        e.touch(first);
        e.touch((e.seq[1] + 1) % NODES);
        let o = e.outcome.unwrap();
        assert!(o.died && o.souls == 2, "{o:?}");
    }
}
