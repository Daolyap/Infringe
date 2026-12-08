//! Headless scenarios rendered straight to PNG (no window, no GPU): how the
//! game is checked by eye in the cloud. `infringe --shot <name> [--ticks N]
//! [--out file.png] [--scale k] [--seed s]`.

use crate::render::{frame, View};
use crate::sim::game::Game;
use crate::sim::player::{Input, Player};
#[allow(unused_imports)]
use crate::sim::people::State;

pub const VIEW_W: usize = 640;
pub const VIEW_H: usize = 360;

pub struct Shot {
    pub g: Game,
    pub cam: (f32, f32),
    /// Scripted shots drive the player; others leave it standing off-screen.
    pub scripted: bool,
}

pub fn setup(name: &str, seed: u64) -> Shot {
    // The railway shots need a street with the viaduct (the game's width).
    let g = if name == "town" {
        Game::new(seed, crate::sim::persist::TOWN_W, 900)
    } else if name.starts_with("train") {
        (seed..seed + 30).map(|k| Game::new(k, 3200, 900)).find(|g| g.street.line.is_some()).expect("a street with a railway")
    } else {
        Game::new(seed, 2400, 800)
    };
    let b = g.street.buildings.first().map(|b| (b.x0, b.top)).unwrap_or((0, 0));
    let cam = (b.0 as f32 - 60.0, g.street.ground as f32 - VIEW_H as f32 + 40.0);
    let mut s = Shot { g, cam, scripted: false };
    // Shots hold the clock: HOUR=23 RAIN=0.8 for night and weather; events off.
    s.g.sky.hold = true;
    s.g.events.enabled = false;
    if let Some(h) = std::env::var("HOUR").ok().and_then(|v| v.parse::<f32>().ok()) {
        s.g.set_hour(h);
    }
    if let Some(c) = std::env::var("CORRUPTION").ok().and_then(|v| v.parse::<f32>().ok()) {
        s.g.wanted.corruption = c;
    }
    if let Some(r) = std::env::var("RAIN").ok().and_then(|v| v.parse::<f32>().ok()) {
        s.g.sky.set_rain(r);
        s.g.world.rain = r;
    }
    // Shots show you as you are; DISGUISE=1 for your human form.
    s.g.disguised = std::env::var("DISGUISE").is_ok();
    match name {
        "street" => {}
        "town" => {
            // The full-length town; AT=<x cells> or MARK=<n> (a landmark) to look.
            let x = std::env::var("AT").ok().and_then(|v| v.parse::<f32>().ok()).or_else(|| {
                let n = std::env::var("MARK").ok().and_then(|v| v.parse::<usize>().ok())?;
                s.g.street.landmarks.get(n).map(|m| m.x as f32)
            }).unwrap_or(400.0);
            s.cam = (x - VIEW_W as f32 * 0.5, s.g.street.ground as f32 - VIEW_H as f32 + 40.0);
            let names: Vec<String> = s.g.street.landmarks.iter().map(|m| format!("{}@{}", m.name, m.x)).collect();
            let zones: Vec<String> = s.g.street.zones.iter().map(|z| format!("{}:{}-{}", z.kind.name(), z.x0, z.x1)).collect();
            eprintln!("zones {}\nlandmarks {}", zones.join(", "), names.join(", "));
        }
        "arrive" | "reveal" => {
            // Open pavement with people about; you among them disguised
            // ("arrive"), or dropping it a moment in ("reveal").
            let b = s.g.street.buildings[0].clone();
            let y = s.g.street.ground as f32 - 0.001;
            let x = b.x0 as f32 - 150.0;
            s.g.people.list.retain(|p| (p.x - x).abs() > 400.0);
            for (k, dx) in [-120.0f32, -70.0, 60.0, 95.0, 150.0, 210.0, 260.0].iter().enumerate() {
                let id = s.g.people.spawn(x + dx, y);
                if let Some(p) = s.g.people.list.iter_mut().find(|p| p.id == id) {
                    p.facing = if k % 2 == 0 { 1.0 } else { -1.0 };
                }
            }
            s.g.player = Player::new(x, y);
            s.g.disguised = true;
            s.scripted = true;
        }
        "return" => {
            // A street wrecked last visit, laid back down over a fresh copy.
            let seed = 2;
            let mut old = crate::sim::game::Game::new(seed, s.g.world.w, s.g.world.h);
            old.vehicles.traffic = 0;
            let (x, ground) = (old.player.x, old.street.ground as f32);
            for k in 0..6 {
                old.world.damage(x + 120.0 + k as f32 * 70.0, ground - 40.0 - (k % 3) as f32 * 50.0, 26.0, 9000.0, (0.0, -100.0));
            }
            old.people.blame = false;
            let ids: Vec<u32> = (0..5).map(|k| old.people.spawn(x + 60.0 + k as f32 * 45.0, ground - 1.0)).collect();
            for id in ids {
                if let Some(p) = old.people.list.iter_mut().find(|p| p.id == id) {
                    p.alive = false;
                    p.state = crate::sim::people::State::Limp;
                    p.blood = 0.5;
                }
            }
            for _ in 0..240 {
                old.step(&crate::sim::player::Input::default());
            }
            let bytes = old.snapshot(seed, 1);
            s.g = crate::sim::game::Game::new(seed, old.world.w, old.world.h);
            s.g.restore(&bytes);
            s.g.sky.hold = true;
            s.g.events.enabled = false;
        }
        "combo" => {
            // Mid-rampage: a chain of 17 and its pot (the meter is drawn by the HUD).
            for _ in 0..17 {
                s.g.combo.kill();
            }
            s.g.combo.since = 0.05;
        }
        "news" => {
            // A story has broken: the TVs in the first pub (or shop) carry it.
            s.g.news.tally("innocent_kill", "High Street", "Ruthless");
            s.g.news.step(crate::sim::news::DELAY_S + 1.0);
            use crate::sim::worldgen::Style;
            let b = s.g.street.buildings.iter().find(|b| b.style == Style::Pub).or_else(|| s.g.street.buildings.iter().find(|b| b.style == Style::Shop)).unwrap().clone();
            s.cam = (b.x0 as f32 - 60.0, s.g.street.ground as f32 - 260.0);
        }
        "glass" => {
            // A blow into a first-floor side window, from outside.
            let b = s.g.street.buildings[0].clone();
            let y = (s.g.street.ground - crate::sim::worldgen::STOREY - 36) as f32;
            s.g.world.damage(b.x0 as f32 + 2.0, y, 3.0, 60.0, (420.0, -60.0));
            s.cam = (b.x0 as f32 - 120.0, y - 180.0);
        }
        n if n.starts_with("event_") => {
            use crate::sim::events::Kind;
            let k = match &n[6..] { "mugging" => Kind::Mugging, "brawl" => Kind::Brawl, _ => Kind::Shootout };
            s.g.start_event(k);
            let x = s.g.events.current.as_ref().unwrap().x;
            s.cam.0 = x - 200.0;
        }
        "wide" => {}
        "blast" => {
            // A blow into the first building's side wall, then a few in.
            let b = s.g.street.buildings[0].clone();
            let y = s.g.street.ground as f32 - 40.0;
            s.g.world.damage(b.x0 as f32 + 4.0, y, 22.0, 600.0, (500.0, -150.0));
            s.g.world.damage(b.x0 as f32 + 60.0, y - 80.0, 18.0, 400.0, (300.0, -200.0));
            s.g.world.blood_spray(b.x0 as f32 + 40.0, y, 300.0, -200.0, 300, 80.0);
        }
        "punch" | "fly" | "slam" => {
            let b = s.g.street.buildings[0].clone();
            let mut p = Player::new(b.x0 as f32 - 40.0, s.g.street.ground as f32 - 1.0);
            if name == "slam" {
                p.x = b.x0 as f32 - 120.0;
            }
            s.g.player = p;
            s.scripted = true;
        }
        "gore" => {
            // A knot of people on the pavement: a haymaker into them.
            let y = s.g.street.ground as f32 - 0.001;
            let x0 = s.g.street.buildings[0].x0 as f32 - 120.0;
            for k in 0..5 {
                s.g.people.spawn(x0 + 12.0 * k as f32, y);
            }
            // They stand still talking (no walking for this shot).
            for p in s.g.people.list.iter_mut().rev().take(5) {
                p.walk_speed = 0.0;
                p.facing = -1.0;
            }
            s.g.player = Player::new(x0 - 20.0, y);
            s.scripted = true;
        }
        "life" => {
            // People round you on open pavement: a queue, a call, a chat;
            // with CORRUPTION=-90 they cheer, 90 they run, after F=1 a blow
            // far off, some film.
            let b = s.g.street.buildings[0].clone();
            let y = s.g.street.ground as f32 - 0.001;
            let x = b.x0 as f32 - 150.0;
            s.g.people.list.retain(|p| (p.x - x).abs() > 400.0);
            use crate::sim::people::Act;
            let acts = [(30.0, Act::Cheer), (52.0, Act::Cower), (62.0, Act::Cower), (88.0, Act::Chat), (100.0, Act::Chat), (128.0, Act::Queue), (139.0, Act::Queue), (190.0, Act::Phone), (240.0, Act::Film)];
            for (dx, a) in acts {
                let id = s.g.people.spawn(x + dx, y);
                if let Some(p) = s.g.people.list.iter_mut().find(|p| p.id == id) {
                    p.act = a;
                    p.act_t = 99.0;
                    p.look_x = match a {
                        Act::Chat => if dx < 95.0 { x + 100.0 } else { x + 88.0 },
                        Act::Queue => b.x0 as f32 + 40.0,
                        _ => x,
                    };
                }
            }
            s.g.player = Player::new(x, y);
            s.scripted = true;
        }
        "lineup" => {
            // People side by side for the anatomy: walking each way, running,
            // a call, filming, the dead, one missing a forearm.
            let y = s.g.street.ground as f32 - 0.001;
            let x = s.g.street.start.0 + 60.0;
            s.g.people.list.retain(|p| (p.x - x).abs() > 600.0);
            s.g.vehicles.traffic = 0;
            s.g.vehicles.cars.clear();
            use crate::sim::people::{Act, State};
            for k in 0..10 {
                let id = s.g.people.spawn(x + 20.0 + k as f32 * 22.0, y);
                let p = s.g.people.list.iter_mut().find(|p| p.id == id).unwrap();
                p.act_t = 99.0;
                p.look_x = p.x + 30.0;
                p.facing = if k % 2 == 0 { 1.0 } else { -1.0 };
                p.walk_speed = 0.0;
                match k {
                    2 => p.act = Act::Phone,
                    3 => p.act = Act::Film,
                    5 => p.fleeing = 99.0,
                    7 => {
                        p.alive = false;
                        p.state = State::Limp;
                    }
                    8 => {
                        p.cut[4] = true;
                    }
                    _ => p.act = Act::Queue,
                }
            }
            s.g.player = Player::new(x + 900.0, y);
            s.cam = (x - 40.0, y - 240.0);
            s.scripted = false;
        }
        "relic" => {
            // A lost peer's remains, you beside them; MEMORY=1: the memory plays.
            s.g.memories.clear();
            s.g.place_relic(1);
            if let Some(r) = s.g.relic.clone() {
                s.g.player = Player::new(r.x - 16.0, r.y);
                s.cam = (r.x - 320.0, r.y - 220.0);
                if std::env::var("MEMORY").is_ok() {
                    s.g.memory = crate::sim::relics::get(&r.id).map(|m| crate::sim::relics::Playing { memory: m, age: 9.0 });
                }
            }
            s.scripted = true;
        }
        "gas_main" | "water_main" => {
            // A main under the pavement breaks in front of you.
            use crate::sim::worldgen::Utility;
            let kind = if name == "gas_main" { Utility::Gas } else { Utility::Water };
            if let Some(m) = s.g.street.mains.iter().filter(|m| m.kind == kind).max_by_key(|m| m.x1 - m.x0).cloned() {
                let x = (m.x0 + 200).min((m.x0 + m.x1) / 2);
                let gy = s.g.street.ground;
                if kind == Utility::Gas {
                    s.g.world.damage(x as f32, gy as f32, 22.0, 9000.0, (0.0, -200.0));
                } else {
                    // A shaft down to the water main, missing the gas main beside it.
                    for y in gy - 2..m.y + 2 {
                        for dx in -3..=3 {
                            if !matches!(s.g.world.get(x + dx, y), crate::sim::material::Mat::PaintYellow) {
                                s.g.world.set(x + dx, y, crate::sim::material::Mat::Air);
                            }
                        }
                    }
                }
                s.g.world.damage(x as f32, (m.y + 1) as f32, 4.0, 9000.0, (0.0, -200.0));
                s.g.player = Player::new(x as f32 - 260.0, gy as f32 - 1.0);
                s.cam = (x as f32 - 320.0, gy as f32 - 260.0);
            }
            s.scripted = true;
        }
        "lift_bus" => {
            // A double-decker held overhead on open pavement; SWING=1 mid-swing.
            let gy = s.g.street.ground as f32;
            let x = s.g.street.start.0 + 200.0;
            s.g.vehicles.cars.clear();
            s.g.vehicles.traffic = 0;
            s.g.people.list.retain(|p| (p.x - x).abs() > 400.0);
            s.g.player = Player::new(x, gy - 1.0);
            s.g.vehicles.spawn(crate::sim::vehicles::VKind::Bus, x + 60.0, gy, -1.0);
            s.g.vehicles.cars[0].speed = 0.0;
            s.g.vehicles.cars[0].cruise = 0.0;
            s.g.lift_car(x + 60.0, gy - 30.0);
            for k in 0..4 {
                s.g.people.spawn(x + 120.0 + k as f32 * 12.0, gy - 1.0);
            }
            if std::env::var("SWING").is_ok() {
                s.g.swing_t = crate::sim::heavy::SWING_S * 0.5;
                s.g.swing_dir = 1.0;
            }
            if std::env::var("THROW").is_ok() {
                s.g.player.aim = (0.9, -0.45);
                s.g.throw();
            }
            s.cam = (x - 320.0, gy - 280.0);
            s.scripted = true;
        }
        "train" | "train_derail" => {
            // A train on the viaduct; train_derail: the rails cut ahead of it.
            let l = s.g.street.line.unwrap();
            let mid = (l.x0 + l.x1) / 2;
            s.g.vehicles.traffic = 0;
            s.g.vehicles.cars.clear();
            s.g.spawn_train(1.0);
            if let Some(t) = s.g.train.as_mut() {
                t.x = mid as f32 - 40.0;
            }
            if name == "train_derail" {
                s.g.world.damage((mid + 60) as f32, (l.rail_y + 2) as f32, 10.0, 9000.0, (0.0, -100.0));
            }
            let gy = s.g.street.ground as f32;
            s.g.player = Player::new(mid as f32 - 250.0, gy - 1.0);
            s.cam = (mid as f32 - 320.0, l.rail_y as f32 - 150.0);
            s.scripted = false;
        }
        "church" => {
            // The Church of the Falling Light at your feet: some kneel, one
            // films, two more in white on their way.
            let b = s.g.street.buildings[0].clone();
            let y = s.g.street.ground as f32 - 0.001;
            let x = b.x0 as f32 - 150.0;
            s.g.wanted.corruption = s.g.wanted.corruption.max(85.0);
            s.g.people.list.retain(|p| (p.x - x).abs() > 500.0);
            use crate::sim::people::Act;
            for (dx, a) in [(-60.0, Act::Kneel), (-44.0, Act::Kneel), (40.0, Act::Kneel), (58.0, Act::Kneel), (76.0, Act::Film), (200.0, Act::Walk), (260.0, Act::Walk)] {
                let id = s.g.people.spawn(x + dx, y);
                if let Some(p) = s.g.people.list.iter_mut().find(|p| p.id == id) {
                    p.dress_believer();
                    p.act = a;
                    p.act_t = 99.0;
                    p.look_x = x;
                    p.facing = if dx > 0.0 { -1.0 } else { 1.0 };
                    p.phase = dx;
                }
            }
            s.g.player = Player::new(x, y);
            s.scripted = true;
        }
        "wall_slam" => {
            // Someone thrown hard into the side of a building that holds.
            let b = s.g.street.buildings[0].clone();
            let y = s.g.street.ground as f32 - 1.0;
            s.g.people.list.retain(|p| (p.x - b.x0 as f32).abs() > 300.0);
            for (k, dy) in [(0, 30.0), (1, 70.0)] {
                let id = s.g.people.spawn(b.x0 as f32 - 80.0 - k as f32 * 30.0, y);
                if let Some(p) = s.g.people.list.iter_mut().find(|p| p.id == id) {
                    p.go_limp();
                    p.thrown_t = 1.5;
                    for q in p.pts.iter_mut() {
                        q.y -= dy;
                        q.px = q.x - 760.0 * crate::sim::world::DT;
                        q.py = q.y + 60.0 * crate::sim::world::DT;
                    }
                }
            }
            s.g.player = Player::new(b.x0 as f32 - 200.0, y);
            s.scripted = true;
        }
        "collapse" => {
            // Take out the ground floor across the whole building.
            let b = s.g.street.buildings[1].clone();
            let y = s.g.street.ground as f32 - 40.0;
            let mut x = b.x0 as f32 - 4.0;
            while x < b.x1 as f32 + 4.0 {
                s.g.world.damage(x, y, 16.0, 4000.0, (0.0, 0.0));
                x += 10.0;
            }
            s.g.bodies.check(b.x0 - 10, b.top - 100, b.x1 + 10, s.g.street.ground - 1);
            s.cam = ((b.x0 + b.x1) as f32 * 0.5 - VIEW_W as f32 * 0.5, s.g.street.ground as f32 - VIEW_H as f32 + 30.0);
        }
        "throw" => {
            // Grab someone on the pavement and hurl them through a terrace wall.
            let b = s.g.street.buildings.iter().find(|b| matches!(b.style, crate::sim::worldgen::Style::Terrace | crate::sim::worldgen::Style::Tenement)).unwrap().clone();
            let y = s.g.street.ground as f32 - 0.01;
            s.g.player = Player::new(b.x0 as f32 - 70.0, y);
            s.g.people.spawn(b.x0 as f32 - 84.0, y);
            let id = s.g.people.list.last().unwrap().id;
            s.g.people.list.last_mut().unwrap().walk_speed = 0.0;
            let _ = id;
            s.scripted = true;
        }
        n if n.starts_with("p_") => {
            // A power at work on a little crowd on open pavement.
            let (x, y) = s.g.street.start;
            s.g.player = Player::new(x, y);
            s.g.vehicles.cars.clear();
            s.g.people.list.retain(|p| (p.x - x).abs() > 500.0);
            for k in 0..5 {
                let id = s.g.people.spawn(x + 70.0 + k as f32 * 34.0, y);
                if let Some(p) = s.g.people.list.iter_mut().find(|p| p.id == id) {
                    p.walk_speed = 0.0;
                }
            }
            s.scripted = true;
        }
        n if n.starts_with("rival") || n.starts_with("clash") => {
            // A duel on open pavement by the first building.
            let (x, y) = s.g.street.start;
            let x = x + 60.0;
            s.g.player = Player::new(x, y);
            s.g.vehicles.cars.retain(|c| (c.x - x).abs() > 600.0 || n == "rival_throw");
            s.g.people.list.retain(|p| (p.x - x).abs() > 300.0);
            let kind = if n.contains("carrion") {
                crate::sim::rival::RKind::Carrion
            } else if n.contains("bulwark") {
                crate::sim::rival::RKind::Bulwark
            } else if n.contains("blitz") {
                crate::sim::rival::RKind::Blitz
            } else {
                crate::sim::rival::RKind::Paragon
            };
            s.g.spawn_rival(Some(kind));
            let r = s.g.rival.as_mut().unwrap();
            r.body = Player::new(x + 110.0, y);
            r.body.t = crate::sim::rival::Rival::new(kind, 0, 0.0, 0.0, 1).body.t;
            r.cd = 99.0;
            use crate::sim::rival::Attack;
            let a = if n.contains("grab") || n.contains("carry") { Some(Attack::Grab) } else if n.contains("leap") { Some(Attack::Leap) } else if n.contains("throw") { Some(Attack::Throw) } else if n.contains("haymaker") { Some(Attack::Haymaker) } else if n.contains("blur") { Some(Attack::Blur) } else { None };
            if let Some(a) = a {
                s.g.force_attack(a);
            }
            if n.contains("team") {
                // A second one on your other side.
                s.g.spawn_ally();
                if let Some(a) = s.g.ally.as_mut() {
                    let k = a.kind;
                    a.body = Player::new(x - 90.0, y);
                    a.body.t = crate::sim::rival::Rival::new(k, 0, 0.0, 0.0, 1).body.t;
                    a.cd = 99.0;
                }
            }
            if n == "rival_throw" {
                // A parked car to throw, between it and you.
                let id = s.g.vehicles.spawn(crate::sim::vehicles::VKind::Saloon, x + 200.0, y + 0.01, -1.0);
                if let Some(c) = s.g.vehicles.cars.iter_mut().find(|c| c.id == id) {
                    c.cruise = 0.0;
                    c.speed = 0.0;
                }
            }
            if n.starts_with("clash") {
                let r = s.g.rival.as_mut().unwrap();
                r.mode = crate::sim::rival::Mode::Open;
                r.body.x = x + 24.0;
            }
            if n.ends_with("officer") {
                s.g.rival = None;
                let id = s.g.people.spawn(x + 16.0, y);
                s.g.people.list.iter_mut().find(|p| p.id == id).unwrap().dress(crate::sim::people::Role::Police);
            }
            s.scripted = true;
        }
        n if n.starts_with("a_") => {
            // A directive under way.
            let mut d = crate::sim::assignment::get(&n[2..]).expect("directive");
            if n == "a_takedown" {
                d.v["time_s"] = serde_json::json!(180);
            }
            s.g.start_assignment(d);
        }
        "police" | "heli" | "army" => {
            // Wanted: they know where you are.
            let y = s.g.street.ground as f32 - 0.01;
            let x = s.g.street.buildings[1].x1 as f32 + 30.0;
            s.g.player = Player::new(x, y);
            s.g.wanted.stars = match name { "police" => 1, "heli" => 3, _ => 4 };
            s.g.wanted.last_known = Some((x, y));
            s.scripted = true;
        }
        "traffic" => {
            let y = s.g.street.ground as f32;
            let x = s.g.street.buildings[1].x1 as f32 + 30.0;
            s.g.player = Player::new(x, y - 0.01);
            s.g.vehicles.spawn(crate::sim::vehicles::VKind::Hatch, x - 200.0, y, 1.0);
            s.g.vehicles.spawn(crate::sim::vehicles::VKind::Van, x + 150.0, y, -1.0);
            s.g.vehicles.spawn(crate::sim::vehicles::VKind::Police, x + 300.0, y, -1.0);
            s.g.vehicles.spawn(crate::sim::vehicles::VKind::Truck, x - 380.0, y, 1.0);
            for c in s.g.vehicles.cars.iter_mut() {
                c.cruise = 0.0;
                c.speed = 0.0;
            }
            s.scripted = true;
        }
        "fire" => {
            // A building that burns (offices are concrete), lit low inside.
            use crate::sim::worldgen::Style;
            let b = s.g.street.buildings.iter().find(|b| b.style != Style::Office).unwrap_or(&s.g.street.buildings[0]).clone();
            for k in 0..4 {
                s.g.world.ignite(b.x0 + 30 + k * 30, s.g.street.ground - 8, 8);
            }
            s.cam.0 = b.x0 as f32 - 120.0;
        }
        _ => panic!("unknown shot {name}"),
    }
    s
}

pub fn run(name: &str, ticks: u32, out: &str, scale: u32, seed: u64) {
    let mut s = setup(name, seed);
    let t0 = std::time::Instant::now();
    for k in 0..ticks {
        let inp = if s.scripted { drive(name, k as f32 / 60.0, &s.g) } else { Input::default() };
        s.g.step(&inp);
        if s.scripted {
            let p = &s.g.player;
            s.cam = (p.x - VIEW_W as f32 * 0.5, p.y - VIEW_H as f32 * 0.62);
        }
    }
    let dt = t0.elapsed().as_secs_f64() * 1000.0 / ticks.max(1) as f64;
    let (vw, vh) = if name == "wide" { (2400, 800) } else { (VIEW_W, VIEW_H) };
    let cam = if name == "wide" { (0.0, 0.0) } else { s.cam };
    let cam = (cam.0.clamp(0.0, (s.g.world.w - vw) as f32), cam.1.clamp(0.0, (s.g.world.h - vh) as f32));
    let mut buf = vec![0u8; vw * vh * 4];
    let view = View { x: cam.0, y: cam.1, w: vw, h: vh };
    frame(&s.g, &view, ticks as f32 / 60.0, &mut buf);
    let img = image::RgbaImage::from_raw(vw as u32, vh as u32, buf).unwrap();
    let img = if scale > 1 {
        image::imageops::resize(&img, vw as u32 * scale, vh as u32 * scale, image::imageops::FilterType::Nearest)
    } else {
        img
    };
    img.save(out).unwrap();
    println!(
        "shot: {name} {ticks} ticks ({dt:.2} ms/tick, {} particles, {} active chunks) -> {out}",
        s.g.world.particles.len(),
        s.g.world.active_chunks()
    );
    println!("stars {} calls {} cars {} heli {} tracers {} health {:.0} notes {:?}", s.g.wanted.stars, s.g.wanted.calls.len(), s.g.vehicles.cars.len(), s.g.vehicles.heli.is_some(), s.g.tracers.len(), s.g.player.health, s.g.wanted.notes);
    if std::env::var("DBG").is_ok() {
        for p in s.g.people.list.iter().filter(|p| p.role.fights()) {
            let you = s.g.player.chest();
            let h = p.pts[0];
            println!("  {:?} x {:.0} y {:.0} goal {:?} aim {:?} state {:?} alive {} flee {:.1} morale {:.2} clear {} you {:?}", p.role, p.x, p.y, p.goal_x, p.aim_at, p.state, p.alive, p.fleeing, p.morale, crate::sim::response::line_clear(&s.g.world, (h.x, h.y), you), you);
        }
    }
    if std::env::var("PROBE").is_ok() {
        let w = &s.g.world;
        let g = s.g.street.ground as i32;
        let mut best = (0, 0);
        for x in 0..w.w as i32 {
            let h = (1..80).take_while(|k| w.get(x, g - k) == crate::sim::material::Mat::Blood).count();
            if h > best.1 { best = (x, h); }
        }
        let (x, _) = best;
        println!("probe col {x} blood {} total blood {} flesh {} bleeders {}", best.1, w.count(crate::sim::material::Mat::Blood), w.count(crate::sim::material::Mat::Flesh), s.g.people.list.iter().map(|p| p.bleeders.len()).sum::<usize>());
        for k in (0..40).rev() {
            let y = g - k;
            let i = w.idx(x as usize, y as usize);
            println!("  y-{k}: {:?} flags {:b} | left {:?} right {:?}", w.get(x, y), w.flags[i], w.get(x - 1, y), w.get(x + 1, y));
        }
    }
    println!("people {} alive {} kills {}, pieces {} ({} cells)", s.g.people.list.len(), s.g.people.alive_count(), s.g.kills, s.g.bodies.pieces.len(), s.g.bodies.cells_in_flight());
}

/// Scripted input for the player shots, by time in seconds.
/// The input for a scripted shot; takedown shots answer each prompt as it comes.
pub fn drive(name: &str, t: f32, g: &Game) -> Input {
    let mut i = script(name, t);
    if name.starts_with("clash") {
        let tick = (t * 60.0).round() as i32;
        i.use_ = tick == 6;
        if tick % 2 == 0 {
            match g.clash.as_ref().and_then(|c| c.prompt) {
                Some(crate::sim::clash::Key::Lmb) => i.punch = true,
                Some(crate::sim::clash::Key::Space) => i.jump = true,
                Some(crate::sim::clash::Key::Rmb) => i.grab = true,
                None => {}
            }
        }
    }
    i
}

pub fn script(name: &str, t: f32) -> Input {
    let mut i = Input { aim: (1.0, 0.0), ..Default::default() };
    match name {
        "reveal" => i.disguise = (t * 60.0).round() as i32 == 20,
        // Walk up to the wall, haymaker it, walk in, haymaker the next thing up.
        "punch" => {
            if t < 0.5 {
                i.move_x = 1.0;
            } else if t < 1.4 {
                i.punch = true;
            } else if t < 1.9 {
                i.move_x = 1.0;
            } else if t < 2.8 {
                i.punch = true;
                i.aim = (1.0, -0.6);
            }
        }
        // Wind up a haymaker and let it go into the crowd, then a slam.
        "gore" => {
            if t > 0.1 && t < 0.85 {
                i.punch = true;
            }
        }
        n if n.starts_with("p_") => {
            let key = match &n[2..] {
                "tk" => 2,
                "beam" => 3,
                "laser" => 4,
                "frost" => 5,
                "lightning" => 6,
                "pyre" => 7,
                "thrall" => 8,
                "rad" => 9,
                "poison" => 10,
                _ => 1,
            };
            if t < 0.02 {
                i.power = key;
            }
            i.aim = (120.0, 6.0);
            match key {
                // Lift the crowd, raise them, swing them into the street.
                2 => {
                    i.aim = (100.0, -10.0 - (t - 0.2).clamp(0.0, 1.0) * 120.0);
                    i.punch = t > 0.1;
                }
                3 => {
                    i.aim = (110.0 + t * 30.0, 0.0);
                    i.punch = t > 0.1;
                }
                // One press on the nearest.
                8 => {
                    i.aim = (70.0, 0.0);
                    i.punch = (0.1..0.12).contains(&t);
                }
                _ => i.punch = t > 0.1,
            }
        }
        "throw" => {
            i.aim = if t < 0.3 { (-1.0, 0.1) } else { (1.0, -0.05) };
            i.grab = (0.1..0.12).contains(&t);
            i.punch = (0.6..0.62).contains(&t);
        }
        // Stand still and take it (the police shots); in "army" fight back a little.
        "police" | "heli" | "army" | "traffic" => {}
        // Up, then boost sideways through the building's storeys.
        "fly" => {
            if (0.2..0.25).contains(&t) || (0.4..0.45).contains(&t) {
                i.jump = true;
            }
            if (0.45..0.62).contains(&t) {
                i.move_y = -1.0;
            }
            if t >= 1.0 {
                i.move_x = 1.0;
                i.boost = true;
            }
        }
        // Jump high, slam down onto the pavement.
        "slam" => {
            if (0.2..0.25).contains(&t) || (0.4..0.45).contains(&t) {
                i.jump = true;
            }
            if (0.45..1.4).contains(&t) {
                i.move_y = -1.0;
            }
            if (1.6..1.65).contains(&t) {
                i.down = true;
                i.boost = true;
            }
        }
        _ => {}
    }
    i
}
#[test]
fn boosting_flight_carves_through_the_first_building() {
    let mut s = setup("fly", 1);
    for k in 0..90 {
        let inp = script("fly", k as f32 / 60.0);
        s.g.step(&inp);
    }
    let p = &s.g.player;
    let mut seen = std::collections::BTreeMap::new();
    for y in (p.y as i32 - 47)..(p.y as i32 + 1) {
        for x in (p.x as i32 - 8)..(p.x as i32 + 10) {
            *seen.entry(format!("{:?}", s.g.world.get(x, y))).or_insert(0) += 1;
        }
    }
    assert!(p.x > 300.0, "through it (x {}, around: {:?})", p.x, seen);
}
