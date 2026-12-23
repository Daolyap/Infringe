//! The Deep: the endless descent. Each depth is a floor made from the depth number and a seed:
//! two goals that scale up, hunters and starting heat that climb, and a supe every third floor.
//! Between floors you take one of three mutations; they stack for the run. Souls bank as you go,
//! and the run ends when you die or rise without clearing the floor.

use super::directive::{Directive, Goal};
use super::game::Rules;
use super::player::Mods;
use crate::rng::Rng;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mutation {
    Hypertrophy,
    DenseHide,
    SecondHeart,
    GutSac,
    SlowBurn,
    LiveWire,
    KnittingFlesh,
    LongLegs,
    GlassFury,
    Ravenous,
    ChargedMarrow,
    Parasite,
    Volatile,
    SlickHide,
    Leech,
    Showman,
    BloodPrice,
}

/// Mutations that change how you play rather than how strong you are.
pub const RULES: [Mutation; 5] = [Mutation::Volatile, Mutation::SlickHide, Mutation::Leech, Mutation::Showman, Mutation::BloodPrice];

pub const MUTATIONS: [Mutation; 17] = [
    Mutation::Hypertrophy,
    Mutation::DenseHide,
    Mutation::SecondHeart,
    Mutation::GutSac,
    Mutation::SlowBurn,
    Mutation::LiveWire,
    Mutation::KnittingFlesh,
    Mutation::LongLegs,
    Mutation::GlassFury,
    Mutation::Ravenous,
    Mutation::ChargedMarrow,
    Mutation::Parasite,
    Mutation::Volatile,
    Mutation::SlickHide,
    Mutation::Leech,
    Mutation::Showman,
    Mutation::BloodPrice,
];

/// What mutations change: the usual mods, plus hunger and damage taken.
#[derive(Clone, Copy, Debug)]
pub struct RunMods {
    pub mods: Mods,
    pub hunger: f32,
    pub taken: f32,
    pub rules: Rules,
}

impl Mutation {
    pub fn name(self) -> &'static str {
        match self {
            Mutation::Hypertrophy => "HYPERTROPHY",
            Mutation::DenseHide => "DENSE HIDE",
            Mutation::SecondHeart => "SECOND HEART",
            Mutation::GutSac => "GUT SAC",
            Mutation::SlowBurn => "SLOW BURN",
            Mutation::LiveWire => "LIVE WIRE",
            Mutation::KnittingFlesh => "KNITTING FLESH",
            Mutation::LongLegs => "LONG LEGS",
            Mutation::GlassFury => "GLASS FURY",
            Mutation::Ravenous => "RAVENOUS",
            Mutation::ChargedMarrow => "CHARGED MARROW",
            Mutation::Parasite => "PARASITE",
            Mutation::Volatile => "VOLATILE",
            Mutation::SlickHide => "SLICK HIDE",
            Mutation::Leech => "LEECH",
            Mutation::Showman => "SHOWMAN",
            Mutation::BloodPrice => "BLOOD PRICE",
        }
    }
    pub fn desc(self) -> &'static str {
        match self {
            Mutation::Hypertrophy => "Blows land 15% harder.",
            Mutation::DenseHide => "Take 17% less damage.",
            Mutation::SecondHeart => "20% more vitae.",
            Mutation::GutSac => "Harvesting feeds and heals 30% more.",
            Mutation::SlowBurn => "Biomass burns 25% slower.",
            Mutation::LiveWire => "Force returns 35% faster.",
            Mutation::KnittingFlesh => "Wounds close 50% faster.",
            Mutation::LongLegs => "Move 10% faster.",
            Mutation::GlassFury => "Blows land 35% harder. Take 20% more damage.",
            Mutation::Ravenous => "Harvest 60% better. Burn biomass 30% faster.",
            Mutation::ChargedMarrow => "Charged blows wind up 30% faster.",
            Mutation::Parasite => "Ride bodies: grab and hold E to wear one.",
            Mutation::Volatile => "Everyone you kill bursts, hurting everyone near them.",
            Mutation::SlickHide => "Nets slide off you.",
            Mutation::Leech => "Every kill feeds you and closes your wounds a little.",
            Mutation::Showman => "Style falls half as fast, and getting hit doesn't cost rank.",
            Mutation::BloodPrice => "Out of force? Powers spend vitae instead.",
        }
    }
    pub fn apply(self, r: &mut RunMods) {
        let m = &mut r.mods;
        match self {
            Mutation::Hypertrophy => m.power *= 1.15,
            Mutation::DenseHide => m.armour *= 1.2,
            Mutation::SecondHeart => m.hp *= 1.2,
            Mutation::GutSac => m.harvest *= 1.3,
            Mutation::SlowBurn => r.hunger *= 0.75,
            Mutation::LiveWire => m.energy_regen *= 1.35,
            Mutation::KnittingFlesh => m.regen *= 1.5,
            Mutation::LongLegs => m.speed *= 1.1,
            Mutation::GlassFury => {
                m.power *= 1.35;
                r.taken *= 1.2;
            }
            Mutation::Ravenous => {
                m.harvest *= 1.6;
                r.hunger *= 1.3;
            }
            Mutation::ChargedMarrow => m.charge *= 1.3,
            Mutation::Parasite => m.parasite = true,
            Mutation::Volatile => r.rules.volatile = true,
            Mutation::SlickHide => r.rules.slick = true,
            Mutation::Leech => r.rules.leech = true,
            Mutation::Showman => r.rules.showman = true,
            Mutation::BloodPrice => r.rules.blood_price = true,
        }
    }
}

/// The run's mods, from the profile's and every mutation taken.
pub fn run_mods(base: Mods, taken: &[Mutation]) -> RunMods {
    let mut r = RunMods { mods: base, hunger: 1.0, taken: 1.0, rules: Rules::default() };
    for m in taken {
        m.apply(&mut r);
    }
    r
}

/// Three different mutations to choose from, one of them always a rule-changer you don't have yet
/// (while any are left). Parasite only if you don't have it.
pub fn offer(seed: u64, depth: u32, base: Mods, taken: &[Mutation]) -> [Mutation; 3] {
    let mut rng = Rng::new(seed ^ (depth as u64).wrapping_mul(0x9E37_79B9));
    let fresh = |m: &Mutation| !(RULES.contains(m) && taken.contains(m)) && (*m != Mutation::Parasite || !base.parasite);
    let mut pool: Vec<Mutation> = MUTATIONS.iter().copied().filter(fresh).collect();
    let mut out = [Mutation::Hypertrophy; 3];
    let rules: Vec<Mutation> = pool.iter().copied().filter(|m| RULES.contains(m)).collect();
    let mut start = 0;
    if !rules.is_empty() {
        let r = rules[rng.int(0, rules.len() as i32) as usize];
        out[0] = r;
        pool.retain(|m| *m != r);
        start = 1;
    }
    for o in out.iter_mut().skip(start) {
        let i = rng.int(0, pool.len() as i32) as usize;
        *o = pool.remove(i);
    }
    out
}

/// How much harder the street gets with depth (unit numbers, supe strength, damage taken).
pub fn escalation(depth: u32) -> f32 {
    1.0 + depth.saturating_sub(1) as f32 * 0.08
}

/// Floor `depth` (1-based).
pub fn floor(depth: u32, seed: u64) -> Directive {
    let mut rng = Rng::new(seed ^ (depth as u64).wrapping_mul(0xD1B5_4A32_D192_ED03));
    let d = depth;
    // Deeper floors reach the gasworks, then the Moon.
    const WHERE: [(&str, u32); 12] = [("high", 1), ("estate", 1), ("docks", 1), ("seafront", 1), ("civic", 1), ("moor", 2), ("motorway", 2), ("works", 4), ("metro", 4), ("prison", 5), ("moon", 10), ("orbit", 13)];
    let districts: Vec<&str> = WHERE.iter().filter(|w| d >= w.1).map(|w| w.0).collect();
    let district = districts[rng.int(0, districts.len() as i32) as usize].to_string();
    let hour = *rng.pick(&[9.0, 13.0, 18.5, 21.0, 23.5, 2.0]);
    let boss = d % 3 == 0;
    let mut goals = Vec::new();
    let mut rival = None;
    if boss {
        let kind = if d % 9 == 0 { "prime" } else { *rng.pick(&["paragon", "bulwark", "blitz", "lumen", "gravitas", "static", "riptide", "regal", "pontifex"]) };
        rival = Some(kind.to_string());
        goals.push(Goal::Absorb { kind: kind.into() });
    } else {
        let mut pool: Vec<Goal> = vec![
            Goal::Harvest { n: 4 + 2 * d },
            Goal::Kill { n: 12 + 6 * d },
            Goal::KillForces { n: 5 + 3 * d },
            Goal::Topple { n: 1 + d / 3 },
            Goal::Cars { n: 4 + 2 * d },
            Goal::Survive { stars: (2 + d / 2).min(5) as u8, secs: 30.0 + 5.0 * d as f32 },
            Goal::Style { rank: (2 + d / 2).min(6) as u8 },
        ];
        if d >= 2 {
            pool.push(Goal::Hunters { n: 3 + d });
        }
        if district == "moon" || district == "orbit" {
            pool.retain(|g| !matches!(g, Goal::Cars { .. }));
        }
        // No road in the prison; nothing in the tunnels to topple but the roof; the moor's too
        // empty for a massacre.
        match district.as_str() {
            "prison" => pool.retain(|g| !matches!(g, Goal::Cars { .. })),
            "metro" => pool.retain(|g| !matches!(g, Goal::Cars { .. } | Goal::Topple { .. })),
            "moor" => pool.retain(|g| !matches!(g, Goal::Cars { .. } | Goal::Kill { .. } | Goal::Topple { .. })),
            _ => {}
        }
        if d >= 4 {
            pool.push(Goal::Wardens { n: 1 + d / 6 });
        }
        for _ in 0..2 {
            let i = rng.int(0, pool.len() as i32) as usize;
            goals.push(pool.remove(i));
        }
    }
    let hunters = match d {
        1 => 0,
        2 | 3 => 1,
        4 | 5 => 2,
        _ => 3,
    };
    Directive {
        id: format!("deep_{}", d),
        act: 0,
        title: format!("DEPTH {}", d),
        district,
        hour,
        brief: if boss { "Something with a name is waiting.".into() } else { "Clear the floor, then rise and go deeper.".into() },
        lines: vec![if boss { "A supe. Take it into you.".into() } else { "Clear it. Hold R to rise and go deeper.".into() }],
        goals,
        stages: Vec::new(),
        rival,
        rival_at: 8.0,
        after: None,
        requires_absorbed: Vec::new(),
        souls: 30 + 15 * d,
        done_lines: vec!["Floor cleared. Hold R to rise. Deeper is waiting.".into()],
        memory: None,
        finale: false,
        rain: if rng.chance(0.25) { 0.7 } else { 0.0 },
        hunters: Some(hunters),
        side: false,
        start_stars: ((d.saturating_sub(1)) / 2).min(4) as u8,
        tower: false,
        par: None,
        cut_in: None,
        cut_out: None,
        epilogue: None,
        rush: Vec::new(),
        escalate: None,
        tutorial: false,
        paper: Vec::new(),
        photo: None,
        beats: Vec::new(),
    }
}

/// The calendar date `days` after 1970-01-01, as "YYYY-MM-DD" (Howard Hinnant's civil_from_days).
pub fn date_of(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", if m <= 2 { y + 1 } else { y }, m, d)
}

/// Today's date (UTC), for the daily descent.
pub fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    date_of((secs / 86_400) as i64)
}

/// The daily descent's seed: the same run for everyone on the same date.
pub fn daily_seed(date: &str) -> u64 {
    date.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

#[cfg(test)]
mod daily_tests {
    use super::*;

    #[test]
    fn dates_and_daily_seeds() {
        assert_eq!(date_of(0), "1970-01-01");
        assert_eq!(date_of(11_016), "2000-02-29");
        assert_eq!(date_of(20_805), "2026-12-18");
        assert_eq!(daily_seed("2026-12-18"), daily_seed("2026-12-18"));
        assert_ne!(daily_seed("2026-12-18"), daily_seed("2026-12-19"));
    }
}
