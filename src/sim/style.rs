//! Style: kills are worth more when they're varied. Punching everyone to death the same way pays
//! little; slamming, throwing, splatting against walls, crushing under rubble and mixing powers
//! climbs the rank (D to SSS), and the rank multiplies the souls each kill is worth. Getting hit
//! knocks the meter down. (Devil May Cry and Ultrakill reward variety the same way.)

use super::people::How;

pub const RANKS: [(&str, f32); 7] = [("D", 0.0), ("C", 150.0), ("B", 350.0), ("A", 600.0), ("S", 900.0), ("SS", 1300.0), ("SSS", 1800.0)];
const CAP: f32 = 2300.0;
const MEMORY: usize = 6;

#[derive(Clone, Debug, Default)]
pub struct Style {
    pub meter: f32,
    pub recent: Vec<How>,
    /// The last kill: how, what it was worth (0..1 of full), time since.
    pub last: Option<(How, f32, f32)>,
    pub best: usize,
    pub total: f32,
}

impl How {
    pub fn label(self) -> &'static str {
        match self {
            How::Other => "KILL",
            How::Punch => "BEATDOWN",
            How::Smash => "SMASHED",
            How::Slam => "SLAMMED",
            How::Throw => "THROWN",
            How::Wall => "WALL SPLAT",
            How::Crush => "CRUSHED",
            How::Blast => "DETONATED",
            How::Power => "UNLEASHED",
            How::Harvest => "HARVESTED",
            How::Ram => "RUN DOWN",
            How::Fire => "BURNED",
            How::Gun => "GUNNED DOWN",
            How::Grind => "GROUND DOWN",
            How::WallRun => "WALL-RUN SLAM",
            How::Spaced => "SPACED",
            How::Execution => "EXECUTED",
            How::Club => "CLUBBED",
            How::Impaled => "IMPALED",
            How::Chop => "CHOPPED",
            How::Stab => "STUCK",
            How::Saw => "SAWN UP",
            How::Hook => "REELED IN",
            How::Hunt => "HUNTED",
            How::Seatbelt => "NO SEATBELT",
        }
    }
    fn worth(self) -> f32 {
        match self {
            How::Other => 0.8,
            How::Punch => 0.7,
            How::Smash => 1.0,
            How::Slam => 1.1,
            How::Throw => 1.2,
            How::Wall => 1.4,
            How::Crush => 1.5,
            How::Blast => 1.1,
            How::Power => 1.0,
            How::Harvest => 1.2,
            How::Ram => 0.9,
            How::Fire => 1.0,
            How::Gun => 0.9,
            How::Grind => 1.4,
            How::WallRun => 1.5,
            How::Spaced => 1.6,
            How::Execution => 1.3,
            How::Club => 1.4,
            How::Impaled => 1.7,
            How::Chop => 1.4,
            How::Stab => 1.4,
            How::Saw => 1.4,
            How::Hook => 1.5,
            How::Hunt => 0.9,
            How::Seatbelt => 1.6,
        }
    }
}

impl Style {
    pub fn rank(&self) -> usize {
        RANKS.iter().rposition(|(_, at)| self.meter >= *at).unwrap_or(0)
    }

    pub fn name(&self) -> &'static str {
        RANKS[self.rank()].0
    }

    /// Progress from this rank to the next (0..1).
    pub fn to_next(&self) -> f32 {
        let r = self.rank();
        if r + 1 >= RANKS.len() {
            return 1.0;
        }
        (self.meter - RANKS[r].1) / (RANKS[r + 1].1 - RANKS[r].1)
    }

    pub fn souls_mult(&self) -> u32 {
        [1, 1, 2, 2, 3, 4, 5][self.rank()]
    }

    /// A kill. Returns its freshness (1 new, falling as you repeat yourself).
    pub fn kill(&mut self, how: How, aerial: bool, armed: bool) -> f32 {
        let repeats = self.recent.iter().filter(|h| **h == how).count();
        let fresh = [1.0, 0.6, 0.35, 0.2, 0.12, 0.08, 0.05][repeats.min(6)];
        let mut v = 110.0 * how.worth() * fresh;
        if aerial {
            v *= 1.3;
        }
        if armed {
            v *= 1.3;
        }
        self.meter = (self.meter + v).min(CAP);
        self.total += v;
        self.recent.push(how);
        if self.recent.len() > MEMORY {
            self.recent.remove(0);
        }
        self.last = Some((how, fresh, 0.0));
        self.best = self.best.max(self.rank());
        fresh
    }

    /// A flourish that isn't a kill (a body through several walls).
    pub fn add_bonus(&mut self, v: f32) {
        self.meter = (self.meter + v).min(CAP);
        self.total += v;
        self.best = self.best.max(self.rank());
    }

    pub fn hit_taken(&mut self, dmg: f32) {
        self.meter = (self.meter - 120.0 - dmg * 4.0).max(0.0);
    }

    pub fn step(&mut self, dt: f32) {
        self.meter = (self.meter - dt * (25.0 + self.meter * 0.06)).max(0.0);
        if let Some(l) = &mut self.last {
            l.2 += dt;
        }
    }
}
