//! Cutscenes staged in the game's own pixels. Street, tower, Moon and church scenes are a live
//! world (people walk, rain falls, lamps flicker) with the cast standing in it; the Earth, the
//! DECON lab and the ship are painted straight into the 640x360 canvas. The window adds the
//! letterbox, the dialogue box and the voices (`app::cutscene`).

use super::draw::*;
use super::{figs, ship, Frame};
use crate::rng::hash2;
use crate::sim::game::{Game, GameCfg};
use crate::sim::gen::District;
use crate::sim::player::{Input, Player};
use crate::sim::people::Act;
use crate::sim::rival::{RKind, RState, Rival};
use crate::sim::vehicles::{VKind, VState};
use crate::{VIEW_H, VIEW_W};
use macroquad::math::{vec2, Vec2};

/// Who a speaker's name is, on stage.
pub fn actor_of(speaker: &str) -> Option<RKind> {
    match speaker {
        "HALE" => Some(RKind::Hale),
        "SAINT STATIC" => Some(RKind::Static),
        "RIPTIDE" => Some(RKind::Riptide),
        "PONTIFEX" => Some(RKind::Pontifex),
        "SIR REGAL" => Some(RKind::Regal),
        "THE PRIME" => Some(RKind::Prime),
        "PARAGON" => Some(RKind::Paragon),
        "BULWARK" => Some(RKind::Bulwark),
        "BLITZ" => Some(RKind::Blitz),
        "LUMEN" => Some(RKind::Lumen),
        "GRAVITAS" => Some(RKind::Gravitas),
        _ => None,
    }
}

enum Set {
    World(Box<Game>),
    Earth,
    Lab,
    Ship,
}

/// How one cutscene is staged.
struct Plan {
    set: &'static str,
    district: District,
    hour: f32,
    rain: f32,
    /// The landmark the camera finds (by name prefix), or "" for the player's spawn.
    mark: &'static str,
    /// Stand on the highest roof there (the DEP Tower).
    roof: bool,
    you: bool,
}

fn plan(id: &str, backdrop: &str) -> Plan {
    let p = |set, district, hour, rain, mark, roof, you| Plan { set, district, hour, rain, mark, roof, you };
    match id {
        "the_tower" | "hale_falls" => p("world", District::Civic, 23.0, 0.5, "The DEP Tower", true, true),
        "the_prime" => p("world", District::Civic, 4.5, 0.0, "The DEP Tower", true, true),
        "saint_static" => p("world", District::Works, 22.0, 0.6, "No. 2 Gasholder", false, true),
        "riptide" => p("world", District::Seafront, 19.0, 0.0, "The Pier Pavilion", false, true),
        "pontifex" => p("world", District::Estate, 20.5, 0.0, "St Ragnar's Church", false, true),
        "regal" => p("world", District::High, 15.5, 0.0, "", false, true),
        "on_air" => p("world", District::Seafront, 19.0, 0.0, "The Pier Pavilion", false, false),
        "the_pier" => p("world", District::Seafront, 20.5, 0.2, "The Pier Pavilion", false, false),
        "the_faithful" => p("world", District::Estate, 22.0, 0.0, "St Ragnar's Church", false, true),
        "off_air" => p("world", District::Seafront, 21.5, 0.0, "The Pier Pavilion", false, false),
        "the_shoot" => p("world", District::Seafront, 19.5, 0.0, "The Pier Pavilion", false, false),
        "the_house" => p("world", District::High, 23.0, 0.0, "", false, false),
        "the_army" => p("world", District::Civic, 13.0, 0.0, "", false, false),
        "goliath" => p("world", District::High, 0.5, 0.3, "", false, false),
        "gareth" => p("world", District::Docks, 20.0, 0.2, "", false, false),
        "the_gate" => p("world", District::Docks, 6.5, 0.0, "", false, false),
        "the_estate" => p("world", District::Estate, 21.0, 0.5, "", false, false),
        "the_estate_run" => p("world", District::Estate, 15.0, 0.0, "", false, true),
        "lights_out" => p("world", District::Estate, 22.5, 0.0, "", false, false),
        "the_plate" => p("world", District::Works, 23.0, 0.6, "No. 2 Gasholder", false, false),
        "agnes_last" => p("world", District::Civic, 19.0, 0.0, "", false, true),
        "the_constable" => p("world", District::High, 12.5, 0.0, "", false, false),
        "the_paragon" => p("world", District::High, 15.0, 0.0, "The Jubilee Clock", false, false),
        "to_the_moon" | "the_reply" => p("world", District::Moon, 13.0, 0.0, "Tranquillity Relay", false, true),
        _ => match backdrop {
            "earth" => p("earth", District::High, 0.0, 0.0, "", false, false),
            "lab" => p("lab", District::High, 0.0, 0.0, "", false, false),
            "ship" => p("ship", District::High, 0.0, 0.0, "", false, false),
            "moon" => p("world", District::Moon, 13.0, 0.0, "Tranquillity Relay", false, true),
            "tower" => p("world", District::Civic, 23.0, 0.3, "The DEP Tower", true, true),
            "church" => p("world", District::Estate, 20.5, 0.0, "St Ragnar's Church", false, true),
            _ => p("world", District::High, 19.5, 0.0, "", false, false),
        },
    }
}

pub struct Stage {
    pub id: String,
    set: Set,
    /// Camera: where it starts, where it drifts to (world cells for a live world).
    cam0: Vec2,
    cam1: Vec2,
    pub t: f32,
    /// Speaker name -> head position on the canvas, for the dialogue portrait.
    pub heads: Vec<(String, Vec2)>,
    /// Painted sets: the cast, drawn at fixed canvas positions.
    you: Option<Player>,
    cast: Vec<(String, Rival)>,
    /// How hard the speaker is talking (0-1), set each frame by the window.
    pub talk: f32,
    /// A live world with a cast: the camera cranes in close.
    close: bool,
    /// Who is speaking (the camera leans their way).
    pub speaker: String,
    /// People with lines (the presenter, the matriarch): name and index in the live world.
    humans: Vec<(String, usize)>,
}

/// Speakers who are people, not supes: how they look on a stage.
fn human_look(name: &str) -> Option<(crate::sim::people::Role, bool, u32, u32, u32, u32)> {
    use crate::sim::people::Role;
    // (role, female, skin, hair, shirt, pants)
    match name {
        "ROLO BANCROFT-FRY" => Some((Role::Civ, false, 0xf0b090, 0x5a3a22, 0x1c2440, 0x1c2440)),
        "MOTHER AGNES" => Some((Role::Believer, true, 0xe0b898, 0x9a9690, 0xe8e2d0, 0xe8e2d0)),
        "HALE" => Some((Role::Civ, true, 0xe8c4a8, 0xb8b4b0, 0x24262c, 0x1c1e24)),
        "GARETH" => Some((Role::Soldier, false, 0xe8b090, 0x3a2a1a, 0x4a4f58, 0x3a3f48)),
        _ => None,
    }
}

/// The big thing standing behind a scene, if it has one: a set-piece action and how far along.
fn prop_of(id: &str) -> Option<(&'static str, f32)> {
    match id {
        "goliath" => Some(("walker", 120.0)),
        "the_shoot" | "off_air" => Some(("wheel", 110.0)),
        "the_army" => Some(("tanks:2", 100.0)),
        "lights_out" => Some(("substations:1", 70.0)),
        "regal" => Some(("balloon", 90.0)),
        "the_house" | "the_paragon" => Some(("crowd:9", 60.0)),
        _ => None,
    }
}

impl Stage {
    pub fn new(id: &str, backdrop: &str, speakers: &[String], seed: u64) -> Stage {
        let pl = plan(id, backdrop);
        let mut st = Stage { id: id.to_string(), set: Set::Ship, cam0: Vec2::ZERO, cam1: Vec2::ZERO, t: 0.0, heads: Vec::new(), you: None, cast: Vec::new(), talk: 0.0, close: false, speaker: String::new(), humans: Vec::new() };
        match pl.set {
            "earth" => st.set = Set::Earth,
            "lab" => st.set = Set::Lab,
            "ship" => st.set = Set::Ship,
            _ => {
                let d = pl.district;
                let cfg = GameCfg { seed, width: d.width(), district: d, hour: pl.hour, directive: None, disguised: !pl.you, events: false, ..Default::default() };
                let mut g = Game::new(cfg);
                g.cinematic = true;
                g.rain = pl.rain;
                g.tips = !0;
                let x = if pl.mark.is_empty() { 900.0 } else { g.landmarks.iter().find(|(_, n)| n.starts_with(pl.mark)).map(|(x, _)| *x).unwrap_or(g.player.m.pos.x) };
                // Street scenes stand on the pavement beside the landmark, not on its roof: the
                // nearest stretch with open air up to head height and a little more.
                let x = if pl.roof {
                    x
                } else {
                    let gy = g.world.ground_y;
                    let open = |xx: i32, r: i32| xx > 320 && (-r..=r).step_by(6).all(|dx| (gy - 190..gy - 2).all(|y| !g.world.walk_blocked(xx + dx, y)));
                    [(48, 900), (36, 1300), (24, 2000), (36, 5000)].iter().find_map(|(r, far)| (0..*far).step_by(4).flat_map(|d| [x as i32 - d, x as i32 + d]).find(|xx| open(*xx, *r))).map(|xx| xx as f32).unwrap_or(x)
                };
                // The floor to stand on: the street, or the highest roof near the mark.
                let floor_at = |g: &Game, x: f32| -> f32 {
                    if pl.roof {
                        // The flat of the roof: the commonest top across the building, so a
                        // mast or a spire doesn't count.
                        let mut tops: Vec<i32> = Vec::new();
                        for dx in -50..=50 {
                            if let Some(y) = (0..g.world.ground_y).find(|&y| g.world.walk_blocked(x as i32 + dx, y)) {
                                tops.push(y);
                            }
                        }
                        tops.sort();
                        let mut best = (g.world.ground_y, 0);
                        let mut k = 0;
                        while k < tops.len() {
                            let n = tops[k..].iter().take_while(|&&y| y == tops[k]).count();
                            if n > best.1 && tops[k] < g.world.ground_y - 40 {
                                best = (tops[k], n);
                            }
                            k += n;
                        }
                        best.0 as f32
                    } else {
                        g.floor_below(vec2(x, g.world.ground_y as f32 - 200.0))
                    }
                };
                let fy = floor_at(&g, x);
                // Hale wears the suit only at the Tower.
                let plain = !matches!(id, "the_tower" | "hale_falls");
                let human_look = |n: &str| if n == "HALE" && !plain { None } else { human_look(n) };
                let rivals: Vec<RKind> = speakers.iter().filter(|s| !(plain && s.as_str() == "HALE")).filter_map(|s| actor_of(s)).collect();
                let people_too = speakers.iter().any(|s| human_look(s).is_some());
                let (you_x, them_x) = if rivals.is_empty() && !people_too { (x, x) } else { (x - 34.0, x + 34.0) };
                if pl.you {
                    g.player.m.pos = vec2(you_x, g.floor_below(vec2(you_x, fy - 24.0)));
                    g.player.facing = 1.0;
                    g.player.disguised = false;
                } else {
                    g.player.m.pos = vec2(x - 600.0, g.world.ground_y as f32);
                    g.player.disguised = true;
                }
                let mut seen = Vec::new();
                for k in rivals {
                    if seen.contains(&k) {
                        continue;
                    }
                    seen.push(k);
                    let rx = them_x + (seen.len() - 1) as f32 * 30.0;
                    let ry = g.floor_below(vec2(rx, fy - 24.0));
                    let i = g.spawn_rival_at(k, vec2(rx, ry));
                    let r = &mut g.rivals[i];
                    // Supes arrive dropping from the sky; here they're already standing.
                    r.m.pos = vec2(rx, ry);
                    r.m.vel = Vec2::ZERO;
                    r.quiet = true;
                    r.facing = -1.0;
                    r.state = if id == "hale_falls" { RState::Broken } else { RState::Idle { t: 0.0 } };

                }
                // Clear the bystanders out of the actors' way.
                for p in g.people.list.iter_mut() {
                    if (p.x - x).abs() < 70.0 && (p.y - fy).abs() < 40.0 {
                        p.gone = true;
                    }
                }
                // The people with lines, standing (or kneeling) by the mark.
                let mut named: Vec<&String> = Vec::new();
                for sp in speakers.iter() {
                    if human_look(sp).is_some() && !named.contains(&sp) {
                        named.push(sp);
                    }
                }
                for (k, name) in named.iter().enumerate() {
                    let (role, female, skin, hair, shirt, pants) = human_look(name).unwrap();
                    let hx = if pl.you { them_x - 10.0 + k as f32 * 24.0 } else { x + k as f32 * 24.0 };
                    let hy = g.floor_below(vec2(hx, fy - 24.0));
                    let i = g.people.spawn(role, hx, hy);
                    let p = &mut g.people.list[i];
                    p.female = female;
                    p.skin = skin;
                    p.hair = hair;
                    p.shirt = shirt;
                    p.pants = pants;
                    p.facing = -1.0;
                    p.xmin = hx - 1.0;
                    p.xmax = hx + 1.0;
                    p.vx = 0.0;
                    st.humans.push(((*name).clone(), i));
                }
                if let Some((act, off)) = prop_of(id) {
                    let keep = g.player.m.pos;
                    g.player.m.pos = vec2(x, fy);
                    g.stage_action(act);
                    g.player.m.pos = keep;
                    for b in g.bigs.iter_mut() {
                        let d = x + off - b.pos.x;
                        b.pos.x += d;
                        for f in b.feet.iter_mut() {
                            f.x += d;
                        }
                    }
                    for (k, v) in g.vehicles.list.iter_mut().filter(|v| v.kind == VKind::Tank).enumerate() {
                        v.pos.x = x + off + k as f32 * 100.0;
                        v.cruise = 0.0;
                        v.vel = Vec2::ZERO;
                        v.state = VState::Stop;
                    }
                    g.shake_off();
                }
                // Wide on the place first, then in close on whoever is there.
                st.cam0 = vec2(x - 40.0, fy - 10.0);
                // Close in, the pavement just above the dialogue bar.
                st.cam1 = vec2(x, fy - 20.0);
                st.close = pl.you || !st.humans.is_empty();
                if id == "goliath" || id == "the_shoot" {
                    // Room for what's behind them.
                    st.close = false;
                    st.cam0 = vec2(x + 40.0, fy - 70.0);
                    st.cam1 = vec2(x + 50.0, fy - 50.0);
                }
                g.cam = st.cam0;
                st.set = Set::World(Box::new(g));
            }
        }
        // Painted sets: the cast at canvas positions.
        if matches!(st.set, Set::Lab) && id == "the_cradle" {
            let mut r = Rival::new(RKind::Handler, vec2(452.0, 262.0), 0);
            r.m.pos = vec2(452.0, 292.0);
            r.state = RState::Idle { t: 0.0 };
            r.facing = -1.0;
            st.cast.push(("J-RV7XBH".into(), r));
        }
        st
    }

    /// How far the window should push in (added to 1 as a scale about the screen centre).
    pub fn zoom(&self) -> f32 {
        match self.set {
            Set::World(_) if self.close => 0.15 + 0.8 * smooth((self.t / 6.0).min(1.0)),
            Set::World(_) => 0.05 + 0.1 * smooth((self.t / 14.0).min(1.0)),
            _ => 0.02 + 0.05 * smooth((self.t / 14.0).min(1.0)),
        }
    }

    /// Advance the scene: the world lives on, the camera drifts.
    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        let k = smooth((self.t / if self.close { 6.0 } else { 14.0 }).min(1.0));
        let mut cam = self.cam0 + (self.cam1 - self.cam0) * k;
        // Lean toward whoever is talking.
        if let Some(h) = head_of(&self.heads, &self.speaker) {
            if let Set::World(g) = &self.set {
                let wx = h.x + g.cam.x - VIEW_W as f32 * 0.5;
                cam.x += ((wx - self.cam1.x) * 0.35).clamp(-14.0, 14.0) * k;
            }
        }
        if let Set::World(g) = &mut self.set {
            let aim = g.player.chest() + vec2(30.0, 0.0);
            // The people with lines stay where they were put, whatever goes on around them.
            for (_, i) in self.humans.iter() {
                if let Some(p) = g.people.list.get_mut(*i) {
                    if p.act != Act::Kneel {
                        p.act = Act::Idle;
                    }
                    p.t = 9.0;
                    p.vx = 0.0;
                    p.fear = 0.0;
                }
            }
            g.vehicles.list.retain(|v| v.kind == VKind::Tank);
            g.step(&Input { aim, ..Default::default() });
            g.cues.clear();
            g.banner = None;
            g.lines.clear();
            g.player.hp = g.player.max_hp;
            g.cam = cam;
        }
        for (_, r) in self.cast.iter_mut() {
            r.phase += dt * 2.0;
        }
    }

    /// Draw into the frame's canvas, and note where the speakers' heads are.
    pub fn draw(&mut self, f: &mut Frame) {
        self.heads.clear();
        let t = self.t;
        match &mut self.set {
            Set::World(g) => {
                f.render(g, Vec2::ZERO, t);
                let (ox, oy) = (f.c.ox as f32, f.c.oy as f32);
                if !g.player.disguised {
                    self.heads.push(("YOU".into(), g.player.head() - vec2(ox, oy)));
                }
                for r in g.rivals.iter() {
                    let name = speaker_name(r.kind);
                    self.heads.push((name.into(), r.head() - vec2(ox, oy)));
                }
                for (name, i) in self.humans.iter() {
                    if let Some(p) = g.people.list.get(*i) {
                        self.heads.push((name.clone(), p.head() - vec2(ox, oy)));
                    }
                }
            }
            Set::Ship => {
                ship::ship(&mut f.c, t, if self.id == "the_yield" || self.id == "mem_first" { 8 } else { 4 }, self.talk * 0.6);
                self.heads.push(("J-RV7XBH".into(), vec2(VIEW_W as f32 * 0.5, 150.0)));
            }
            Set::Earth => paint_earth(&mut f.c, t, &self.id),
            Set::Lab => {
                paint_lab(&mut f.c, t, &self.id);
                for (name, r) in self.cast.iter() {
                    figs::rival(&mut f.c, r, t);
                    self.heads.push((name.clone(), r.head()));
                }
                if self.id == "the_cradle" {
                    // The tank's glass and fluid over the body.
                    for y in 170..300 {
                        for x in 420..486 {
                            f.c.blend(x, y, 0x2a9a6a, 0.28);
                        }
                    }
                    for k in 0..14 {
                        let h = hash2(k, 4, 9);
                        let bx = 424 + (h % 58) as i32;
                        let by = 296 - (((t * 30.0 + (h % 200) as f32) as i32) % 124);
                        f.c.blend(bx, by, 0xc0ffe0, 0.6);
                    }
                    for y in 166..302 {
                        f.c.put(418, y, 0x8ab0a0);
                        f.c.put(487, y, 0x8ab0a0);
                    }
                }
            }
        }
        if let Some(p) = &self.you {
            figs::player(&mut f.c, p, t, false);
        }
    }
}

/// Where a memory is staged: (stage id, backdrop), as for a cutscene.
pub fn memory_stage(id: &str) -> (&'static str, &'static str) {
    match id {
        "first" => ("mem_first", "ship"),
        "the_hand" | "resin" | "regal" => ("the_hand", "lab"),
        "convoy" | "second_peer" | "hale" => ("mem_table", "lab"),
        "lumen" => ("mem_lumen", "city"),
        "worship" => ("mem_worship", "church"),
        "yield" => ("the_yield", "ship"),
        "static" => ("saint_static", "city"),
        "riptide" => ("riptide", "city"),
        "pontifex" => ("pontifex", "church"),
        "relay" => ("to_the_moon", "moon"),
        _ => ("mem_table", "lab"),
    }
}

/// A memory's look: someone else's recollection, recovered. Cold teal monochrome, grain, a dark
/// vignette, a tracking band rolling down it and the odd dip in the signal.
pub fn memory_look(c: &mut Canvas, t: f32) {
    let (w, h) = (c.w, c.h);
    let band = ((t * 0.35).fract() * (h as f32 + 60.0)) as i32 - 30;
    let dip = if (t * 0.43).fract() < 0.04 { 0.35 } else { 0.0 };
    let frame = (t * 24.0) as u32;
    let src = c.px.clone();
    for y in 0..h {
        let in_band = (y - band).abs() < 6;
        let shift = if in_band { 2 + ((y - band).abs() < 2) as i32 } else { 0 };
        for x in 0..w {
            let sx = (x - shift).clamp(0, w - 1);
            let p = src[(y * w + sx) as usize];
            let (r, g, b) = ((p >> 16) & 255, (p >> 8) & 255, p & 255);
            let lum = (r * 3 + g * 6 + b) as f32 / 2550.0;
            let mono = if lum < 0.4 { mix(0x020808, 0x245a56, lum / 0.4) } else { mix(0x245a56, 0xd8fff4, (lum - 0.4) / 0.6) };
            let mut q = mix(p, mono, 0.82);
            let (dx, dy) = (x as f32 / w as f32 - 0.5, y as f32 / h as f32 - 0.5);
            let v = (dx * dx * 1.6 + dy * dy * 2.4).sqrt();
            q = mix(q, 0x000202, ((v - 0.25) * 1.6).clamp(0.0, 0.85));
            let n = (hash2(x, y, frame) % 100) as f32 / 100.0;
            q = mix(q, if n > 0.5 { 0xffffff } else { 0x000000 }, (n - 0.5).abs() * 0.12);
            if in_band {
                q = mix(q, 0xc8fff0, 0.12);
            }
            if dip > 0.0 {
                q = mix(q, 0x000000, dip);
            }
            c.px[(y * w + x) as usize] = q;
        }
    }
}

fn speaker_name(k: RKind) -> &'static str {
    match k {
        RKind::Hale => "HALE",
        RKind::Static => "SAINT STATIC",
        RKind::Riptide => "RIPTIDE",
        RKind::Pontifex => "PONTIFEX",
        RKind::Regal => "SIR REGAL",
        RKind::Prime => "THE PRIME",
        RKind::Handler => "J-RV7XBH",
        k => k.name(),
    }
}

fn smooth(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}

/// The Earth from orbit: a lit disc with its night side, city lights, cloud bands and a glowing
/// rim; and what each scene shows against it.
fn paint_earth(c: &mut Canvas, t: f32, id: &str) {
    c.ox = 0;
    c.oy = 0;
    c.sil.iter_mut().for_each(|s| *s = 0);
    c.emit.iter_mut().for_each(|s| *s = 0);
    let (w, h) = (VIEW_W, VIEW_H);
    for i in 0..(w * h) as usize {
        c.px[i] = 0x020208;
    }
    for i in 0..340 {
        let hh = hash2(i, 21, 5);
        let x = (hh % w as u32) as i32;
        let y = ((hh / w as u32) % h as u32) as i32;
        let tw = 0.35 + ((t * 1.3 + i as f32).sin() * 0.5 + 0.5) * 0.3 + (hh % 7) as f32 * 0.05;
        c.blend(x, y, 0xffffff, tw.min(1.0));
    }
    // The Sun, low on the left.
    for dy in -30..=30i32 {
        for dx in -30..=30i32 {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d < 30.0 {
                c.blend(70 + dx, 60 + dy, 0xfff4dc, if d < 6.0 { 1.0 } else { (1.0 - d / 30.0).powf(2.2) * 0.7 });
            }
        }
    }
    // The planet, slowly turning, lit from the upper left: day, a soft terminator, night with
    // its cities.
    let (cx, cy, r) = (w as f32 * 0.56, h as f32 + 150.0, 330.0f32);
    let sun = macroquad::math::vec3(-0.75, -0.45, 0.5).normalize();
    let night_out = id == "yield_day" || id == "the_reckoning";
    let fbm = |u: f32, v: f32| -> f32 {
        (u * 3.1).sin() + (u * 7.3 + v * 2.1).sin() * 0.6 + (v * 5.0 - u * 1.7).sin() * 0.5 + (u * 17.0 + v * 11.0).sin() * 0.22 + (v * 23.0 - u * 13.0).sin() * 0.12
    };
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            let d = (dx * dx + dy * dy).sqrt();
            let i = (y * w + x) as usize;
            if d > r + 9.0 {
                continue;
            }
            if d > r {
                // The thin blue air at the rim, brightest on the sunward side.
                let side = ((-dx / d) * 0.6 + 0.5).clamp(0.15, 1.0);
                let a = (1.0 - (d - r) / 9.0).powf(1.6) * 0.8 * side;
                c.px[i] = mix(c.px[i], 0x7ab4ff, a);
                continue;
            }
            let nz = (1.0 - (d / r).powi(2)).max(0.0).sqrt();
            let n = macroquad::math::vec3(dx / r, dy / r, nz);
            let lit = n.dot(sun);
            let day_k = ((lit + 0.08) / 0.22).clamp(0.0, 1.0);
            // A turning sphere for the surface pattern.
            let u = (dx / (r * nz.max(0.2))) * 1.4 + t * 0.015;
            let v = dy / r * 3.0;
            let e = fbm(u, v);
            let land = e > 0.72;
            let lat = (dy / r).abs();
            let cl = ((u * 6.0 + t * 0.04 + (v * 4.0).sin() * 1.5).sin() * (v * 13.0 + u * 2.0).sin() + (u * 21.0 - v * 7.0).sin() * 0.3) - 0.62;
            let base = if land {
                if e > 1.35 { 0x8a7a54 } else if e > 1.05 { 0x4f7a3e } else { 0x3a6a36 }
            } else if e > 0.55 {
                0x2a64a8
            } else {
                0x163e7e
            };
            let mut day = base;
            if cl > 0.0 {
                day = mix(day, 0xeef2f6, (cl * 3.0).min(0.9));
            }
            let _ = lat;
            let shade = 0.55 + 0.45 * lit.max(0.0);
            let mut col = mix(0x01030a, mul(day, shade), day_k);
            if day_k < 0.6 && land && cl <= 0.05 {
                // City lights on the night side; on yield day they go out.
                let hh = hash2((u * 120.0) as i32, (v * 120.0) as i32, 3);
                if hh % 7 == 0 && !(night_out && (hh / 7) % 4 != 0) {
                    col = mix(col, 0xffc878, 0.85 * (1.0 - day_k / 0.6));
                }
            }
            col = mix(col, 0x4a80d8, (1.0 - nz).powf(3.0) * 0.5 * day_k);
            c.px[i] = col;
        }
    }
    match id {
        "first_drop" => {
            // The pod: a hot white point falling into the air, its trail burning behind it.
            let k = (t * 0.06).min(1.0);
            let p = vec2(470.0 - k * 60.0, 40.0 + k * 150.0);
            for s in 0..60 {
                let q = p - vec2(-1.0, 2.5).normalize() * s as f32 * 1.2;
                let a = (1.0 - s as f32 / 60.0) * 0.9;
                c.blend(q.x as i32, q.y as i32, if s < 8 { 0xffffff } else { 0xff9a40 }, a);
                c.blend(q.x as i32 + 1, q.y as i32, 0xff6020, a * 0.6);
            }
            c.glow(p.x as i32, p.y as i32, 0xffffff, 1.0);
        }
        "yield_day" => {
            // The ship's shadow over the dark country.
            for y in 0..h {
                for x in 0..w {
                    let (dx, dy) = ((x as f32 - 330.0) / 150.0, (y as f32 - 120.0) / 34.0);
                    if dx * dx + dy * dy < 1.0 {
                        let i = (y * w + x) as usize;
                        c.px[i] = mix(c.px[i], 0x0a0608, 0.85);
                    }
                }
            }
            for k in 0..9 {
                let x = 210 + k * 30;
                c.glow(x, 130 + ((k as f32 * 1.7 + t).sin() * 3.0) as i32, 0xff3030, 0.6);
            }
        }
        "the_halo" => {
            // The station: a long lit spine against the black.
            for x in 120..520 {
                let y = 92 + ((x - 320) as f32 * 0.04) as i32;
                c.put(x, y, 0x6a6e78);
                c.put(x, y + 1, 0x3a3e48);
                if x % 22 == 0 {
                    c.glow(x, y, 0xfff0c0, 0.7);
                }
            }
            for (x, w2) in [(220, 18), (320, 26), (420, 18)] {
                c.rect(x - w2 / 2, 86 + ((x - 320) as f32 * 0.04) as i32, w2, 10, 0x50545e);
            }
        }
        _ => {}
    }
}

/// DECON's laboratory: tiled walls, strip lights, steel tables, a resin block, a tank.
fn paint_lab(c: &mut Canvas, t: f32, id: &str) {
    c.ox = 0;
    c.oy = 0;
    c.sil.iter_mut().for_each(|s| *s = 0);
    c.emit.iter_mut().for_each(|s| *s = 0);
    let (w, h) = (VIEW_W, VIEW_H);
    let floor = 300;
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            c.px[i] = if y < floor {
                let grout = x % 12 == 0 || y % 12 == 0;
                let dirt = (hash2(x / 4, y / 4, 7) % 100) as f32 / 100.0 * 0.08;
                let base = mix(0x9aa8a0, 0x5a6660, y as f32 / floor as f32 * 0.6 + dirt);
                if grout {
                    mix(base, 0x3a443e, 0.5)
                } else {
                    base
                }
            } else {
                let k = (y - floor) as f32 / (h - floor) as f32;
                mix(0x50544e, 0x2a2c28, k)
            };
        }
    }
    // A long smear of old blood across the floor, and a drain.
    for x in 120..520 {
        let y = floor + 20 + ((x as f32 * 0.05).sin() * 4.0) as i32;
        let a = ((x as f32 * 0.13).sin() * 0.5 + 0.5) * 0.5;
        for dy in 0..3 {
            c.blend(x, y + dy, 0x4a0c10, a);
        }
    }
    c.rect(312, floor + 34, 16, 4, 0x1a1c1a);
    // Strip lights, one flickering.
    for k in 0..5 {
        let x = 40 + k * 130;
        let on = !(k == 3 && (hash2((t * 12.0) as i32, 3, 1) % 5 == 0));
        c.rect(x, 18, 70, 4, if on { 0xf4fff8 } else { 0x707870 });
        if on {
            for y in 22..floor {
                let spread = (y - 22) / 5;
                for xx in (x - spread)..(x + 70 + spread) {
                    c.blend(xx, y, 0xe8fff0, 0.035);
                }
            }
        }
    }
    // Monitors with a scrolling trace.
    for k in 0..2 {
        let (mx, my) = (40 + k * 520, 120);
        c.rect(mx, my, 60, 40, 0x10181a);
        for x in 0..56 {
            let y = 20.0 + ((x as f32 * 0.4 + t * 5.0 + k as f32).sin() * 8.0) * if (x + (t * 20.0) as i32) % 30 < 4 { 1.6 } else { 0.4 };
            c.put(mx + 2 + x, my + y as i32, 0x40e090);
        }
    }
    let table = |c: &mut Canvas, x: i32, sheet: bool| {
        c.rect(x, 250, 120, 6, 0xb0b8bc);
        c.rect(x, 256, 120, 2, 0x6a7276);
        c.rect(x + 8, 258, 4, floor - 258, 0x7a8286);
        c.rect(x + 108, 258, 4, floor - 258, 0x7a8286);
        if sheet {
            // A body under a sheet: the head, the chest, the feet, and where it soaked through.
            for xx in 0..104 {
                let bump = ((xx as f32 / 104.0 * 3.14).sin() * 5.0) as i32 + if xx < 18 { 4 } else { 0 } + if xx > 94 { 3 } else { 0 };
                for y in 0..(6 + bump) {
                    c.put(x + 8 + xx, 250 - y, mix(0xe6e8e2, 0xb8bab4, y as f32 / 12.0));
                }
            }
            for k in 0..30 {
                let hh = hash2(x + k, 2, 8);
                c.blend(x + 40 + (hh % 30) as i32, 244 + ((hh / 30) % 8) as i32, 0x8a1018, 0.7);
            }
        }
    };
    match id {
        "the_hand" => {
            table(c, 260, false);
            // The block of resin, and the hand in it.
            c.rect_a(298, 196, 44, 54, 0xd8e8c8, 0.35);
            for y in 196..250 {
                c.blend(298, y, 0xffffff, 0.6);
                c.blend(341, y, 0xffffff, 0.4);
            }
            let hc = 0x1a1e18;
            c.rect(312, 222, 16, 20, hc);
            for (k, fx) in [314, 318, 322, 326].iter().enumerate() {
                c.rect(*fx, 206 + (k as i32 % 2) * 3, 3, 17, hc);
            }
            c.rect(308, 226, 5, 10, hc);
            // A faint teal light where the eye would be in one of us.
            c.glow(320, 230, 0x40e0c8, 0.35 + (t * 2.0).sin().abs() * 0.3);
        }
        "the_cradle" => {
            table(c, 120, true);
            c.rect(414, 160, 78, 8, 0x5a6266);
            c.rect(414, 300, 78, 6, 0x5a6266);
            for k in 0..6 {
                c.rect(420 + k * 12, 150, 3, 10, 0x3a4044);
            }
        }
        _ => {
            table(c, 60, true);
            table(c, 260, true);
            table(c, 460, true);
        }
    }
}

/// Where to look for a speaker's portrait on the canvas: their head, or for the handler away
/// from the ship, nowhere (the window draws its sign instead).
pub fn head_of<'a>(heads: &'a [(String, Vec2)], speaker: &str) -> Option<&'a Vec2> {
    heads.iter().find(|(n, _)| n == speaker).map(|(_, p)| p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_set_builds_and_draws() {
        let mut f = Frame::new();
        for (id, bd) in [("first_drop", "earth"), ("the_hand", "lab"), ("the_cradle", "lab"), ("the_yield", "ship"), ("riptide", "city"), ("the_tower", "tower")] {
            let sp: Vec<String> = if id == "riptide" { vec!["RIPTIDE".into()] } else if id == "the_tower" { vec!["HALE".into()] } else { vec!["J-RV7XBH".into()] };
            let t0 = std::time::Instant::now();
            let mut s = Stage::new(id, bd, &sp, 3);
            eprintln!("stage {id}: built in {:.0} ms", t0.elapsed().as_secs_f32() * 1000.0);
            for _ in 0..30 {
                s.step(1.0 / 60.0);
            }
            s.draw(&mut f);
            if id == "riptide" || id == "the_tower" {
                let who = &sp[0];
                let h = head_of(&s.heads, who).copied().unwrap_or_else(|| panic!("{id}: no {who} on stage"));
                assert!(h.x > 0.0 && h.x < VIEW_W as f32 && h.y > 0.0 && h.y < VIEW_H as f32, "{id}: {who} is off screen at {h:?}");
                assert!(head_of(&s.heads, "YOU").is_some(), "{id}: you aren't on stage");
            }
        }
    }

    #[test]
    fn people_with_lines_stand_on_stage_in_view() {
        let mut f = Frame::new();
        for (id, bd, who) in [("on_air", "city", "ROLO BANCROFT-FRY"), ("the_faithful", "church", "MOTHER AGNES")] {
            let sp = vec![who.to_string(), "J-RV7XBH".to_string()];
            let mut s = Stage::new(id, bd, &sp, 3);
            for _ in 0..120 {
                s.step(1.0 / 60.0);
            }
            s.draw(&mut f);
            let h = head_of(&s.heads, who).copied().unwrap_or_else(|| panic!("{id}: no {who} on stage"));
            // In view, and inside the frame the cutscene's zoom keeps.
            let z = 1.0 + s.zoom();
            let (hw, hh) = (VIEW_W as f32 * 0.5 / z, VIEW_H as f32 * 0.5 / z);
            assert!((h.x - VIEW_W as f32 * 0.5).abs() < hw && (h.y - VIEW_H as f32 * 0.5).abs() < hh, "{id}: {who} is out of shot at {h:?}");
        }
    }

    #[test]
    fn every_memory_has_a_stage() {
        let mut f = Frame::new();
        for m in crate::sim::directive::story().memories.iter() {
            let (id, bd) = memory_stage(&m.id);
            let mut s = Stage::new(id, bd, &[], 3);
            s.step(1.0 / 60.0);
            s.draw(&mut f);
            memory_look(&mut f.c, 0.5);
        }
    }
}
