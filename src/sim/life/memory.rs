//! What each district remembers: how much you've done there and what it was, shown in boards,
//! posters, flowers, candles, paint and rifles. It eases off while you're busy elsewhere.

use super::Dress;
use crate::rng::{hash2, Rng};
use crate::sim::game::Game;
use crate::sim::gen::Style;
use crate::sim::people::{Act, How, Role};
use crate::sim::profile::Profile;
use crate::sim::rival::RKind;
use macroquad::math::{vec2, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct TownMemory {
    /// How much is on their minds (0-100).
    pub weight: f32,
    /// How many of them you've killed that they still talk about.
    pub dead: u32,
    /// How many of them light candles (0-100).
    pub faith: f32,
    /// The coat on the posters (0: nobody saw).
    pub coat: u32,
    /// The things you did, the newest last (`deed`).
    pub deeds: Vec<String>,
}

/// How a deed is painted on a wall, and how it's sung about.
pub fn deed(id: &str) -> (&'static str, &'static str) {
    if let Some(k) = id.strip_prefix("supe:") {
        return match RKind::from_str(k) {
            Some(RKind::Paragon) => ("WHO ATE THE PARAGON", "and it swallowed our golden boy whole"),
            Some(RKind::Bulwark) => ("NOTHING BREAKS HIM. LOL", "and it opened poor Bulwark like a tin"),
            Some(RKind::Blitz) => ("TOO SLOW, BLITZ", "and it ate up our speedster for lunch"),
            Some(RKind::Lumen) => ("LUMEN UNFOLLOWED", "and it put Lumen's ring light out"),
            Some(RKind::Static) => ("STATIC OFF AIR", "and the preacher went right off the air"),
            Some(RKind::Riptide) => ("NO LIFEGUARD ON DUTY", "and it ate the lifeguard on the sand"),
            Some(RKind::Regal) => ("SIR REGAL: SERVED", "and it dined on a knight of the realm"),
            Some(RKind::Gravitas) => ("WHAT GOES UP", "and it brought old Gravitas down"),
            Some(RKind::Pontifex) => ("NOT SO HOLY NOW", "and it sat and it ate up the saint"),
            _ => ("NO MORE HEROES", "and it's eaten what heroes we had"),
        };
    }
    match id {
        "church" => ("IT SAT ON THE CHURCH", "and it sat itself down on the church"),
        "pub" => ("GIVE US OUR PUB BACK", "and it called last orders on the pub"),
        "houses" => ("NICE VIEW NOW", "and it's done wonders for the view"),
        "train" => ("MIND THE TRAIN", "and it stopped the ten-fifteen by hand"),
        "post" => ("THREE ON ONE POST", "and it hung them all up on a post"),
        "army" => ("ARMY 0", "and the army went home in a bag"),
        "cars" => ("WHERE IS MY CAR", "and I still can't find where it threw my car"),
        "knelt" => ("THEY PUT THEIR HANDS UP", "and they put up their hands and it took them"),
        "eaten" => ("IT ATE DAVE", "and it ate up my neighbour called Dave"),
        "wedding" => ("TILL DEATH THEN", "and it came to a wedding round here"),
        "adequate" => ("R.I.P. ADEQUATE", "and it retired the Captain for good"),
        "film" => ("I WAS AN EXTRA", "and it wasn't that bad in the film"),
        "faith" => ("IT HEARS YOU", "and there's some light a candle for it"),
        _ => ("IT'S NOT FOG", "and it walked down the road in a coat"),
    }
}

/// The line the busker's got about you.
pub fn song(t: &TownMemory) -> &'static str {
    deed(t.deeds.last().map(|s| s.as_str()).unwrap_or("")).1
}

/// Something on a wall or the pavement that wasn't there before you.
#[derive(Clone, Debug, PartialEq)]
pub enum MarkK {
    /// Boards over a shop's window, `w` wide and `h` high from `at` (its top left).
    Boards { w: i32, h: i32 },
    /// WANTED, with your coat.
    Poster { coat: u32 },
    /// A missing person, `n` for which.
    Missing { n: u32 },
    /// Flowers against a wall or a post.
    Flowers { n: u32 },
    /// Candles, and a little you.
    Shrine { n: u32 },
    Paint { text: String, col: u32 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub k: MarkK,
    pub at: Vec2,
}

impl Game {
    /// Dress the town for what it remembers, and change who's about. Once, after it's built.
    pub(super) fn dress_town(&mut self) {
        let t = self.life.cfg.town.clone();
        if t.weight < 4.0 && t.faith < 4.0 || self.cinematic {
            return;
        }
        let w = (t.weight / 100.0).clamp(0.0, 1.0);
        let mut rng = Rng::new(self.world.w as u64 ^ (self.world.buildings.len() as u64) << 20 ^ 0x3E3);
        let mut marks: Vec<Mark> = Vec::new();
        let mut paint: Vec<&str> = t.deeds.iter().rev().map(|d| deed(d).0).collect();
        paint.push(deed("").0);
        let mut next_paint = 0;
        let off = self.district.off_world();
        for (bi, b) in self.world.buildings.iter().enumerate() {
            let st = Style::from_u8(b.style);
            let roll = hash2(bi as i32, b.seed as i32, 91) % 100;
            let bw = b.x1 - b.x0 + 1;
            let mut boarded = false;
            if matches!(st, Style::Shop | Style::Pub) && (roll as f32) < w * 78.0 {
                // The window's boarded: the same opening the front draws.
                let (x, y) = (b.x0 + 8, b.ground - (b.storey_h - 12));
                marks.push(Mark { k: MarkK::Boards { w: bw - 38, h: b.storey_h - 17 }, at: vec2(x as f32, y as f32) });
                boarded = true;
            }
            // Somebody's had a tin of paint: on boards if there are any, on brick if not.
            let r2 = hash2(bi as i32, b.seed as i32, 17) % 100;
            let mut painted = false;
            let odds = if boarded { 45.0 } else { 26.0 };
            if (r2 as f32) < w * odds + if t.deeds.is_empty() { 0.0 } else { 6.0 } {
                let text = paint[next_paint % paint.len()];
                let tw = text.len() as i32 * 8;
                if tw < bw - if boarded { 44 } else { 12 } {
                    next_paint += 1;
                    painted = true;
                    let x = if boarded { b.x0 + 10 + (bw - 42 - tw) / 2 } else { b.x0 + 6 + rng.int(0, (bw - 12 - tw).max(1)) };
                    let y = b.ground - if boarded { 24 } else { 21 };
                    marks.push(Mark { k: MarkK::Paint { text: text.into(), col: *rng.pick(&[0xd8d4c8, 0xb02028, 0x40b0a0, 0xd8b030]) }, at: vec2(x as f32, y as f32) });
                }
            }
            if !painted && !matches!(st, Style::Module) {
                // Paper: you, and the ones they can't find.
                let mut x = b.x0 + if matches!(st, Style::Shop | Style::Pub) { bw - 9 } else { 6 };
                if t.coat != 0 && !matches!(st, Style::Shop | Style::Pub) && (roll as f32) < 12.0 + w * 60.0 {
                    marks.push(Mark { k: MarkK::Poster { coat: t.coat }, at: vec2(x as f32, (b.ground - 38) as f32) });
                    x += 30;
                }
                let n = ((t.dead as f32 / 12.0).min(4.0) * (0.4 + w)) as i32;
                for k in 0..n {
                    if x + 9 < b.x1 - 2 && hash2(bi as i32, k, 5) % 3 != 0 {
                        marks.push(Mark { k: MarkK::Missing { n: hash2(bi as i32, k, 77) }, at: vec2(x as f32, (b.ground - 34 + (k % 2) * 3) as f32) });
                    }
                    x += 11;
                }
            }
        }
        // On the ground: flowers for them, candles for you.
        let flowers = if t.dead > 0 { 1 + (w * 10.0) as i32 } else { 0 };
        let shrines = if t.faith >= 8.0 { 1 + (t.faith / 26.0) as i32 } else { 0 };
        let (r0, r1) = (self.road.0.max(0.0) + 320.0, self.road.1.min(self.world.w as f32) - 120.0);
        let mut near = 0;
        for k in 0..(flowers + shrines) * 5 {
            let i = k / 5;
            if marks.iter().filter(|m| matches!(m.k, MarkK::Flowers { .. } | MarkK::Shrine { .. })).count() as i32 > i {
                continue;
            }
            // The first where you'll see it.
            let x = if near < 2 { r0 + 60.0 + 260.0 * near as f32 + rng.f() * 160.0 } else { rng.range(r0, r1.max(r0 + 1.0)) };
            let y0 = self.world.street_at(x) as i32;
            let level = |dx: i32| self.world.surface_below(x as i32 + dx, y0 - 5, 10);
            let Some(y) = level(0) else { continue };
            if !(-9..=9).step_by(3).all(|dx| level(dx).map(|v| (v - y).abs() <= 1).unwrap_or(false)) || self.world.walk_blocked(x as i32, y - 8) {
                continue;
            }
            near += 1;
            let kind = if i < shrines { MarkK::Shrine { n: hash2(i, 3, 9) } } else { MarkK::Flowers { n: hash2(i, 4, 9) } };
            marks.push(Mark { k: kind, at: vec2(x, y as f32) });
        }
        self.life.marks = marks;

        // Who's about. A job brings its own people.
        if self.dir.is_some() {
            return;
        }
        // Fewer of them, some on their knees; and patrols.
        let thin = (w * 0.38 * 100.0) as u32;
        let zeal = (t.faith * 0.16) as u32;
        for p in self.people.list.iter_mut().filter(|p| !p.indoors && p.role == Role::Civ && p.kit == 0 && p.side == 0 && p.fight.is_none() && p.beat.is_none()) {
            if hash2(p.shirt as i32, p.id as i32, 23) % 100 < thin {
                // Stayed in. (Left in the list: others may be counting on their places in it.)
                p.gone = true;
                p.counted = true;
                p.alive = false;
            } else if hash2(p.id as i32, 7, 29) % 100 < zeal {
                p.role = Role::Believer;
                p.shirt = 0xd8d4c8;
                p.pants = 0xc8c4b8;
                p.dress = Dress::Plain;
            }
        }
        if off || !self.events {
            return;
        }
        let pairs = if t.weight >= 85.0 { 4 } else if t.weight >= 60.0 { 3 } else if t.weight >= 35.0 { 2 } else { 0 };
        for i in 0..pairs {
            let x = r0 + 500.0 + (r1 - r0 - 700.0).max(0.0) * (i as f32 + rng.f() * 0.6) / pairs as f32;
            for j in 0..2 {
                let role = if t.weight >= 60.0 { Role::Armed } else { Role::Police };
                let x = x + 15.0 * j as f32;
                let q = self.people.spawn(role, x, self.world.land_at(x));
                let p = &mut self.people.list[q];
                p.xmin = 30.0;
                p.xmax = r1;
                p.act = Act::Pursue;
                p.facing = 1.0;
                p.beat = Some(((x - 150.0).max(40.0), x + 150.0));
            }
        }
    }
}

/// What you did down there that anyone would paint on a wall, the least of it first.
fn deeds(g: &Game) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let st = &g.stats;
    let mut add = |c: bool, s: &str| {
        if c {
            v.push(s.into());
        }
    };
    let how = |h: How| g.people.list.iter().filter(|p| !p.alive && p.by_player && p.how == h).count();
    let fell = |s: Style| g.world.buildings.iter().any(|b| b.toppled && Style::from_u8(b.style) == s);
    add(st.harvested >= 5, "eaten");
    add(st.cars >= 8, "cars");
    add(st.toppled >= 3, "houses");
    add(how(How::Execution) >= 2, "knelt");
    add(how(How::Impaled) >= 2, "post");
    add(g.heat.max_stars >= 5 && st.force_kills >= 15, "army");
    add(g.tallies.get("train").copied().unwrap_or(0.0) > 0.0, "train");
    add(fell(Style::Pub), "pub");
    add(fell(Style::Church), "church");
    for d in g.life.deeds.iter() {
        add(true, d);
    }
    for k in st.absorbed.iter() {
        add(true, &format!("supe:{}", k.id()));
    }
    v
}

/// How much a descent weighs on the people who live there.
pub fn weight_of(g: &Game) -> f32 {
    let st = &g.stats;
    ((st.civ_kills as f32 * 0.5 + st.force_kills as f32 * 0.3 + st.toppled as f32 * 3.5 + st.absorbed.len() as f32 * 9.0) + if g.heat.max_stars >= 3 { g.heat.max_stars as f32 * 2.0 } else { 0.0 }).min(48.0)
}

/// Put it in the profile, and let everywhere else get over it a little.
pub fn settle(p: &mut Profile, g: &Game) {
    let here = g.district.id();
    for (id, t) in p.memory_town.iter_mut() {
        if id != here {
            t.weight = (t.weight * 0.84 - 3.0).max(0.0);
            t.faith = (t.faith * 0.92 - 1.0).max(0.0);
            t.dead = (t.dead as f32 * 0.8) as u32;
            if t.weight < 25.0 {
                // Somebody's painted over the oldest of it.
                if !t.deeds.is_empty() {
                    t.deeds.remove(0);
                }
            }
        }
    }
    p.memory_town.retain(|_, t| t.weight > 1.0 || t.faith > 3.0);
    let w = weight_of(g);
    let found = deeds(g);
    let faith = g.life.deeds.iter().filter(|d| *d == "faith").count() as f32 * 16.0 + if w > 8.0 { 3.0 } else { 0.0 };
    if w < 2.0 && found.is_empty() && faith == 0.0 {
        return;
    }
    let t = p.memory_town.entry(here.into()).or_default();
    t.weight = (t.weight + w).min(100.0);
    t.dead = (t.dead + g.stats.civ_kills).min(400);
    t.faith = (t.faith + faith).min(100.0);
    if g.heat.max_stars > 0 || !g.player.disguised {
        t.coat = g.heat.wanted.unwrap_or(g.player.coat);
    }
    for d in found {
        t.deeds.retain(|x| *x != d);
        t.deeds.push(d);
    }
    let n = t.deeds.len();
    if n > 5 {
        t.deeds.drain(..n - 5);
    }
}

/// How a district feels about you, for the ship.
pub fn feeling(t: &TownMemory) -> &'static str {
    match t.weight {
        w if w >= 85.0 => "They've stopped burying them one at a time. Expect rifles.",
        w if w >= 60.0 => "Half of it's boarded up. Armed patrols, day and night.",
        w if w >= 35.0 => "They know your coat. There are constables on foot.",
        w if w >= 15.0 => "There are flowers out, and posters.",
        w if w >= 4.0 => "They've started putting up notices.",
        _ if t.faith >= 8.0 => "It's quiet. Somebody's lit a candle.",
        _ => "They don't know you here. Yet.",
    }
}
