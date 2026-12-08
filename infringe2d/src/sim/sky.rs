//! The hour and the weather (the 3D game's Daylight and Weather, ported).
//! The clock runs at `HOURS_PER_MIN`; night falls from 18:30 to 21:00 and
//! lifts from 05:00 to 07:30. Rain comes in spells: it puts out fires in the
//! open, thins the street and shortens what witnesses can see.

use super::rng::Rng;

pub const HOURS_PER_MIN: f32 = 2.0;

pub struct Sky {
    pub hour: f32,
    /// Rain now (0..1) and where it's heading.
    pub rain: f32,
    pub target: f32,
    /// Seconds left of this spell (wet or dry).
    spell: f32,
    /// Freeze the clock and the weather (shots, tests).
    pub hold: bool,
    rng: Rng,
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Sky {
    pub fn new(seed: u64, hour: f32) -> Sky {
        let mut rng = Rng::new(seed ^ 0x5C1E);
        let spell = rng.range(60.0, 150.0);
        Sky { hour: hour.rem_euclid(24.0), rain: 0.0, target: 0.0, spell, hold: false, rng }
    }

    pub fn step(&mut self, dt: f32) {
        if self.hold {
            return;
        }
        self.hour = (self.hour + dt * HOURS_PER_MIN / 60.0).rem_euclid(24.0);
        self.spell -= dt;
        if self.spell <= 0.0 {
            // A third of spells are wet.
            let wet = self.target == 0.0 && self.rng.chance(0.35);
            self.target = if wet { self.rng.range(0.4, 1.0) } else { 0.0 };
            self.spell = if wet { self.rng.range(60.0, 150.0) } else { self.rng.range(90.0, 240.0) };
        }
        // Rain sets in and clears over ~15 s.
        let d = self.target - self.rain;
        self.rain += d.signum() * d.abs().min(dt / 15.0);
    }

    /// Start or stop rain now (the debug key, shots).
    pub fn set_rain(&mut self, r: f32) {
        self.rain = r;
        self.target = r;
        self.spell = 120.0;
    }

    /// 0 in daylight, 1 in the dead of night.
    pub fn night(&self) -> f32 {
        let h = self.hour;
        if h < 12.0 {
            1.0 - smooth(5.0, 7.5, h)
        } else {
            smooth(18.5, 21.0, h)
        }
    }

    /// How much of a sunset or sunrise glow there is (0..1).
    pub fn dusk(&self) -> f32 {
        let h = self.hour;
        let d = (h - 19.5).abs().min((h - 6.0).abs());
        (1.0 - d / 1.8).clamp(0.0, 1.0)
    }

    /// How busy the street is: fewer at night and in the rain.
    pub fn people_k(&self) -> f32 {
        (1.0 - self.night() * 0.55) * (1.0 - self.rain * 0.4)
    }

    /// How far a witness can make out what you did (fraction of daylight).
    pub fn sight_k(&self) -> f32 {
        (1.0 - self.night() * 0.45) * (1.0 - self.rain * 0.25)
    }

    pub fn clock(&self) -> String {
        let h = self.hour.floor() as u32;
        let m = ((self.hour - h as f32) * 60.0) as u32;
        format!("{h:02}:{m:02}")
    }
}

impl super::game::Game {
    /// Set the hour (a descent picks up the ship's clock): a night street is
    /// thinner on the pavement.
    pub fn set_hour(&mut self, hour: f32) {
        self.sky.hour = hour.rem_euclid(24.0);
        let keep = self.sky.people_k();
        let ground = self.street.ground as f32;
        let mut rng = super::rng::Rng::new(self.world.tick ^ 0x7417);
        self.people.list.retain(|p| p.role.fights() || (p.y - ground).abs() > 4.0 || rng.chance(keep));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_falls_in_the_evening_and_lifts_in_the_morning() {
        assert_eq!(Sky::new(1, 13.0).night(), 0.0);
        assert_eq!(Sky::new(1, 23.5).night(), 1.0);
        assert_eq!(Sky::new(1, 3.0).night(), 1.0);
        let dusk = Sky::new(1, 19.7).night();
        assert!(dusk > 0.2 && dusk < 0.8, "half-dark at dusk: {dusk}");
        assert!(Sky::new(1, 19.5).dusk() > 0.9);
        assert!(Sky::new(1, 6.0).dusk() > 0.9);
        assert_eq!(Sky::new(1, 13.0).dusk(), 0.0);
    }

    #[test]
    fn a_night_street_is_quieter() {
        let mut day = super::super::game::Game::new(3, 2400, 800);
        let mut night = super::super::game::Game::new(3, 2400, 800);
        day.set_hour(13.0);
        night.set_hour(1.0);
        let g = day.street.ground as f32;
        let out = |gm: &super::super::game::Game| gm.people.list.iter().filter(|p| (p.y - g).abs() < 4.0).count();
        assert!(out(&night) * 10 < out(&day) * 7, "fewer out at night: {} vs {}", out(&night), out(&day));
    }

    #[test]
    fn the_clock_runs_and_wraps() {
        let mut s = Sky::new(1, 23.9);
        for _ in 0..60 * 30 {
            s.step(1.0 / 60.0);
        }
        // Half a minute at 2 h/min is an hour.
        assert!((s.hour - 0.9).abs() < 0.02, "{}", s.hour);
        assert!(s.clock().starts_with("00:5"), "{}", s.clock());
    }

    #[test]
    fn rain_comes_in_spells_and_eases_in() {
        let mut s = Sky::new(7, 12.0);
        let mut wet = 0;
        let mut max_jump: f32 = 0.0;
        for _ in 0..60 * 60 * 20 {
            let before = s.rain;
            s.step(1.0 / 60.0);
            max_jump = max_jump.max((s.rain - before).abs());
            if s.rain > 0.3 {
                wet += 1;
            }
        }
        assert!(wet > 60 * 60, "it rained for over a minute in twenty: {wet}");
        assert!(wet < 60 * 60 * 15, "but not all the time");
        assert!(max_jump < 0.002, "no sudden downpours");
    }
}
