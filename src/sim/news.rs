//! Peyleofshire Tonight: the local news channel (STORY.md), and its tabloid
//! presenter Rolo Bancroft-Fry, reporting what you do a few seconds after
//! you do it. Every act passes through `Game::act`; the news counts them and
//! breaks a story when a count crosses a threshold. Stories show on the
//! visor's ticker, on the TVs in pubs and shops, and in the debrief.

use super::rng::Rng;

/// Seconds between the act and the report.
pub const DELAY_S: f32 = 7.0;
/// Seconds a breaking story stays on the ticker.
pub const SHOW_S: f32 = 11.0;

/// What crosses which count, and how it's reported ({n}: how many, {where}:
/// the district).
const DESKS: &[(&str, &[u32], &[&str])] = &[
    ("innocent_kill", &[1, 5, 15, 40, 100], &[
        "BODY FOUND ON {where}: POLICE APPEAL FOR WITNESSES",
        "{n} DEAD IN {where} HORROR",
        "TERROR IN {where}: {n} DEAD AND COUNTING",
        "BLOODBATH: {n} DEAD AS PEYLEOFSHIRE HIDES INDOORS",
        "{n} DEAD. ROLO ASKS: WHERE IS THE GOVERNMENT?",
    ]),
    ("police_kill", &[1, 5, 15], &[
        "OFFICER DOWN IN {where}",
        "{n} OFFICERS KILLED: FORCE 'STRETCHED TO BREAKING'",
        "POLICE LOSE {n}: ARMY ON STANDBY",
    ]),
    ("property", &[3, 12, 30], &[
        "MYSTERY DAMAGE TO {where} SHOPFRONTS",
        "{where} 'LOOKS LIKE A WAR ZONE', SAY TRADERS",
        "INSURERS WALK AWAY FROM PEYLEOFSHIRE",
    ]),
    ("collapse", &[1, 3], &[
        "BUILDING COLLAPSES ON {where}",
        "{n} BUILDINGS DOWN: COUNCIL CALLS EMERGENCY MEETING",
    ]),
    ("derail", &[1, 2, 4], &[
        "TRAIN DERAILS ABOVE {where}: CARRIAGES FALL TO THE STREET",
        "SECOND DERAILMENT: ALL LINES SUSPENDED",
        "{n} TRAINS DOWN. ROLO: 'STAY OFF THE RAILWAY'",
    ]),
    ("gas_main", &[1, 2], &[
        "GAS MAIN EXPLODES: FIREBALL RIPS DOWN {where}",
        "SECOND GAS BLAST: NATIONAL GRID 'CANNOT EXPLAIN IT'",
    ]),
    ("water_main", &[1], &[
        "BURST MAIN FLOODS {where}: CELLARS UNDER WATER",
    ]),
    ("vehicle_kill", &[1, 5], &[
        "CAR ERUPTS IN FLAMES ON {where}",
        "{n} POLICE VEHICLES DESTROYED: 'WE ARE OUTGUNNED'",
    ]),
    ("terrify", &[12, 40], &[
        "PANIC ON {where} AS CROWDS FLEE",
        "MASS PANIC: {n} REPORTED FLEEING THE TOWN CENTRE",
    ]),
    ("abduct", &[1, 5], &[
        "LIGHTS IN THE SKY: RESIDENT 'TAKEN', SAYS NEIGHBOUR",
        "{n} VANISH INTO LIGHT: ROLO SAYS IT'S NOT A HOAX",
    ]),
    ("mutilate", &[4], &[
        "'NOT HUMAN': SURGEON ON THE STATE OF THE BODIES",
    ]),
    ("converted", &[2, 8, 20], &[
        "'IT IS THE FALLING LIGHT': STRANGE NEW CHURCH ON {where}",
        "CHURCH OF THE FALLING LIGHT: {n} NOW KNEEL IN THE STREET",
        "{n} FOLLOWERS. ROLO: 'THEY WANT TO DIE FOR IT'",
    ]),
    ("saved", &[1, 3], &[
        "HERO FOIL MUGGING ON {where}?",
        "A GUARDIAN ANGEL? {n} RESCUED BY FIGURE IN BLACK",
    ]),
    ("rival_defeated", &[1, 2, 4], &[
        "OUR HERO FALLS: SUPE KILLED ON {where}",
        "SECOND SUPE DEAD: WHO WILL PROTECT US NOW?",
        "{n} SUPES DEAD. ROLO: 'WE ARE ON OUR OWN'",
    ]),
];

/// Rolo's word after a story, by your standing.
const ROLO: &[(&str, &[&str])] = &[
    ("Destroyer", &["ROLO: 'THIS THING HATES US'", "ROLO: 'LOCK YOUR DOORS. PRAY.'"]),
    ("Ruthless", &["ROLO: 'IT KILLS FOR FUN, MARK MY WORDS'", "ROLO: 'WHERE ARE THE SUPES?'"]),
    ("Unaligned", &["ROLO: 'WHAT DOES IT WANT?'", "ROLO: 'IS IT EVEN ONE OF US?'"]),
    ("Guardian", &["ROLO: 'A VIGILANTE? OR SOMETHING WORSE?'", "ROLO: 'DON'T BE FOOLED'"]),
    ("Saviour", &["ROLO: 'I WAS WRONG. I'LL SAY IT.'", "ROLO: 'PEYLEOFSHIRE HAS A PROTECTOR'"]),
];

#[derive(Clone, Debug)]
pub struct Story {
    pub headline: String,
    pub rolo: Option<String>,
    /// Seconds since it broke (it waits out DELAY_S first as a negative).
    pub age: f32,
}

pub struct News {
    counts: std::collections::BTreeMap<String, u32>,
    /// Everything broken this visit, oldest first.
    pub stories: Vec<Story>,
    rng: Rng,
}

impl News {
    pub fn new(seed: u64) -> News {
        News { counts: Default::default(), stories: Vec::new(), rng: Rng::new(seed ^ 0x2E75) }
    }

    /// An act happened (where: the district's name, stage: your standing).
    pub fn tally(&mut self, act: &str, place: &str, stage: &str) {
        let n = self.counts.entry(act.to_string()).or_insert(0);
        *n += 1;
        let n = *n;
        let Some((_, at, lines)) = DESKS.iter().find(|d| d.0 == act) else { return };
        let Some(k) = at.iter().position(|&t| t == n) else { return };
        let headline = lines[k.min(lines.len() - 1)].replace("{n}", &n.to_string()).replace("{where}", &place.to_uppercase());
        let rolo = ROLO.iter().find(|r| r.0 == stage).filter(|_| self.rng.chance(0.6)).map(|r| r.1[self.rng.below(r.1.len() as u32) as usize].to_string());
        self.stories.push(Story { headline, rolo, age: -DELAY_S });
    }

    pub fn step(&mut self, dt: f32) {
        for s in self.stories.iter_mut() {
            s.age += dt;
        }
    }

    /// The story on air now, if any (the latest that has broken).
    pub fn on_air(&self) -> Option<&Story> {
        self.stories.iter().rev().find(|s| s.age >= 0.0 && s.age < SHOW_S)
    }

    /// The latest story that has broken at all (TVs keep showing it).
    pub fn latest(&self) -> Option<&Story> {
        self.stories.iter().rev().find(|s| s.age >= 0.0)
    }

    pub fn broken(&self) -> impl Iterator<Item = &Story> {
        self.stories.iter().filter(|s| s.age >= 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stories_break_at_thresholds_after_a_delay() {
        let mut n = News::new(1);
        n.tally("innocent_kill", "High Street", "Ruthless");
        assert!(n.on_air().is_none(), "the news takes a moment");
        n.step(DELAY_S + 0.1);
        let s = n.on_air().expect("on air");
        assert!(s.headline.contains("HIGH STREET"), "{}", s.headline);
        for _ in 0..3 {
            n.tally("innocent_kill", "High Street", "Ruthless");
        }
        assert_eq!(n.stories.len(), 1, "no story between thresholds");
        n.tally("innocent_kill", "Seafront", "Ruthless");
        n.step(DELAY_S + 0.1);
        assert!(n.on_air().unwrap().headline.starts_with("5 DEAD IN SEAFRONT"), "{}", n.on_air().unwrap().headline);
        n.step(SHOW_S);
        assert!(n.on_air().is_none(), "off the ticker");
        assert!(n.latest().is_some(), "still on the TVs");
    }
}
