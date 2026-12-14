//! Achievements. Each `id` is stable: it is the API name to give the same achievement in
//! Steamworks (see docs/STEAM.md), so never rename one once shipped.

use super::directive::Directive;
use super::profile::{Profile, INFAMY};
use super::rival::RKind;

pub struct Ach {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    /// Story spoilers: name and text stay hidden until earned.
    pub secret: bool,
}

const fn a(id: &'static str, name: &'static str, desc: &'static str) -> Ach {
    Ach { id, name, desc, secret: false }
}

const fn hidden(id: &'static str, name: &'static str, desc: &'static str) -> Ach {
    Ach { id, name, desc, secret: true }
}

pub const ALL: [Ach; 24] = [
    a("practice", "Know the Body", "Finish the practice descent."),
    a("landfall", "Landfall", "Finish your first directive."),
    a("first_power", "Inheritance", "Absorb a supe."),
    a("all_powers", "Full Spectrum", "Absorb all nine powers."),
    hidden("hale", "Director's Cut", "Gut Director Hale on the roof of the DEP Tower."),
    hidden("moon", "Dark Side", "Take the relay on the Moon."),
    hidden("halo", "Cold Open", "Vent the Halo."),
    hidden("ending", "The Yield", "See the end of the story."),
    hidden("obey", "Good Servant", "Finish the path of obedience."),
    hidden("turn", "Bite the Hand", "Finish the path that turns on your handler."),
    a("perfect", "Perfectionist", "Meet all three challenges on every story directive."),
    a("deep_5", "Going Down", "Reach depth 5 of the Deep."),
    a("deep_15", "Abyssal", "Reach depth 15 of the Deep."),
    a("merciless", "Merciless", "Beat a supe at MERCILESS in the arena."),
    a("rush", "Back to Back", "Finish a boss rush."),
    a("infamy", "Household Name", "Reach the highest infamy."),
    a("cull", "Cull", "End a thousand lives."),
    a("appetite", "Appetite", "Harvest a hundred people."),
    a("skyline", "Skyline", "Bring down fifty buildings."),
    a("planned", "It Was Planned", "Die."),
    a("sss", "Showstopper", "Reach SSS style."),
    a("most_wanted", "Most Wanted", "Reach five stars."),
    a("airlock", "Airlock", "Vent ten people into space in one descent."),
    a("massacre", "Massacre", "End a hundred lives in one descent."),
];

/// What one descent did, for the achievements that need a single run.
#[derive(Clone, Copy, Debug, Default)]
pub struct RunFacts {
    pub best_style: usize,
    pub max_stars: u8,
    pub spaced: u32,
    pub kills: u32,
}

pub fn find(id: &str) -> Option<&'static Ach> {
    ALL.iter().find(|a| a.id == id)
}

/// Every achievement the profile (and this run, if any) has earned, earned before or not.
pub fn earned(p: &Profile, dirs: &[Directive], run: Option<RunFacts>) -> Vec<&'static str> {
    let done = |id: &str| p.done.contains_key(id);
    let story: Vec<&Directive> = dirs.iter().filter(|d| !d.side && d.epilogue.is_none()).collect();
    let r = run.unwrap_or_default();
    let checks: [(&str, bool); 24] = [
        ("practice", done("practice")),
        ("landfall", done("landfall")),
        ("first_power", !p.absorbed.is_empty()),
        ("all_powers", RKind::POWERS.iter().all(|k| p.has(*k))),
        ("hale", done("hale")),
        ("moon", done("dark_side")),
        ("halo", done("cold_open")),
        ("ending", p.ended),
        ("obey", p.epilogue_done && p.choice.as_deref() == Some("obey")),
        ("turn", p.epilogue_done && p.choice.as_deref() == Some("turn")),
        ("perfect", !story.is_empty() && story.iter().all(|d| p.challenges.get(&d.id).copied().unwrap_or(0) & 7 == 7)),
        ("deep_5", p.best_depth >= 5),
        ("deep_15", p.best_depth >= 15),
        ("merciless", p.arena.values().any(|t| *t >= 3)),
        ("rush", !p.rush_board.is_empty()),
        ("infamy", p.infamy().0 + 1 >= INFAMY.len()),
        ("cull", p.totals.kills >= 1000),
        ("appetite", p.totals.harvested >= 100),
        ("skyline", p.totals.toppled >= 50),
        ("planned", p.totals.deaths >= 1),
        ("sss", r.best_style >= 6),
        ("most_wanted", r.max_stars >= 5),
        ("airlock", r.spaced >= 10),
        ("massacre", r.kills >= 100),
    ];
    checks.iter().filter(|c| c.1).map(|c| c.0).collect()
}

/// Record what is newly earned; returns those, in list order.
pub fn unlock(p: &mut Profile, dirs: &[Directive], run: Option<RunFacts>) -> Vec<&'static Ach> {
    let mut new = Vec::new();
    for id in earned(p, dirs, run) {
        if !p.achievements.iter().any(|a| a == id) {
            p.achievements.push(id.to_string());
            if let Some(a) = find(id) {
                new.push(a);
            }
        }
    }
    new
}
