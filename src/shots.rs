//! Headless scenarios rendered straight to PNG (no window, no GPU): `infringe --shot <name>`.
//! Env: HOUR, SEED, DISTRICT (high, estate, docks, seafront, civic), AT (x to stand at), DISGUISE=1.

use crate::render::{ship, Frame};
use crate::sim::game::{Game, GameCfg};
use crate::sim::gen::{District, GROUND_Y};
use crate::sim::heat::STARS;
use crate::sim::people::Role;
use crate::sim::player::{Input, Mods};
use crate::sim::rival::RKind;
use crate::sim::vehicles::VKind;
use crate::{DT, VIEW_H, VIEW_W};
use macroquad::math::{vec2, Vec2};

fn env_f(k: &str, d: f32) -> f32 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

/// A comma-separated variable: `COND=snow,curfew`, `CALLS=lash,pod`.
fn list(k: &str) -> Vec<String> {
    std::env::var(k).map(|v| v.split(',').map(|s| s.trim().to_lowercase()).collect()).unwrap_or_default()
}

/// What the town remembers, for shots: WEIGHT=0-100, DEEDS=, TROPHY=<supe>.
fn life_cfg(name: &str) -> crate::sim::life::LifeCfg {
    let mut c = crate::sim::life::LifeCfg { trophy: std::env::var("TROPHY").ok().and_then(|k| RKind::from_str(&k)), ..Default::default() };
    let w = env_f("WEIGHT", if name == "remembered" { 80.0 } else { 0.0 });
    if w > 0.0 {
        let deeds = std::env::var("DEEDS").unwrap_or("cars,church,post,supe:blitz".into());
        c.town = crate::sim::life::memory::TownMemory { weight: w, dead: (w * 1.6) as u32, faith: w * 0.6, coat: 0x8a3a3a, deeds: deeds.split(',').map(String::from).collect() };
    }
    c
}

pub fn make(name: &str) -> Game {
    let district = std::env::var("DISTRICT").map(|s| District::from_str(&s)).unwrap_or(match name {
        "docks" => District::Docks,
        "estate" => District::Estate,
        "seafront" => District::Seafront,
        "civic" => District::Civic,
        "moon" => District::Moon,
        "orbit" | "breach" => District::Orbit,
        "works" => District::Works,
        "sprawl" => District::Sprawl,
        "metro" | "tube" | "cavein" | "escalator" => District::Metro,
        "prison" | "riot" => District::Prison,
        _ => District::High,
    });
    let hour = env_f("HOUR", if name == "night" { 23.0 } else if district.off_world() { 13.0 } else { 16.5 });
    let cfg = GameCfg {
        seed: env_f("SEED", 7.0) as u64,
        width: env_f("WIDTH", district.width() as f32) as i32,
        district,
        hour,
        directive: None,
        mods: Mods::default(),
        powers: vec![RKind::Paragon, RKind::Bulwark, RKind::Blitz, RKind::Lumen],
        disguised: std::env::var("DISGUISE").is_ok(),
        events: false,
        difficulty: 1,
        hunters: env_f("HUNTERS", 0.0) as u8,
        tips: !0,
        power_tiers: [0; 9],
        rules: Default::default(),
        sandbox: None,
        stage: 0,
        conditions: list("COND").iter().chain(name.strip_prefix("cond_").map(|s| s.to_string()).iter()).filter_map(|s| crate::sim::conditions::Kind::from_name(s)).collect(),
        support: list("CALLS").iter().chain(name.strip_prefix("call_").map(|s| s.to_string()).iter()).filter_map(|s| crate::sim::support::Call::from_id(s)).collect(),
        life: life_cfg(name),
    };
    let mut g = Game::new(cfg);
    if std::env::var("RAIN").is_ok() {
        g.rain = env_f("RAIN", 0.0);
    }
    if let Ok(at) = std::env::var("AT") {
        if let Ok(x) = at.parse::<f32>() {
            g.player.m.pos = vec2(x, g.world.land_at(x));
            g.update_camera(1.0);
        }
    }
    if std::env::var("DECK").is_ok() {
        // Up on the motorway (with AT).
        g.player.m.pos.y = g.world.road_at(g.player.m.pos.x);
        g.update_camera(1.0);
    }
    g
}

/// The first building whose left wall is right of x.
fn next_building(g: &Game, x: f32) -> usize {
    g.world.buildings.iter().enumerate().filter(|(_, b)| b.x0 as f32 > x && b.storeys >= 2).min_by_key(|(_, b)| b.x0).map(|(i, _)| i).unwrap_or(0)
}

/// Stand somewhere worth looking at.
fn land_scene(g: &mut Game, what: &str) {
    let mid = g.world.w as f32 * 0.5;
    let near = |xs: Vec<f32>| xs.into_iter().min_by(|a, b| (a - mid).abs().total_cmp(&(b - mid).abs())).unwrap_or(mid);
    let l = &g.land;
    let x = match what {
        "span" | "rope" | "traffic" => near(l.spans.iter().map(|s| s.pier as f32).collect()) - 110.0,
        "rotor" | "blade" => near(l.rotors.iter().map(|r| r.hub.x).collect()) - 80.0,
        "pylon" => near(l.pylons.iter().map(|p| p.top.x).collect()) - 60.0,
        "pumps" => near(l.pumps.iter().map(|p| p.at.x).collect()) - 70.0,
        "altar" => l.altar.map(|a| a.x - 70.0).unwrap_or(mid),
        "bog" => l.bogs.first().map(|b| (b.0 + b.1) * 0.5).unwrap_or(mid),
        "ramp" => l.ramp_end + l.ramp_dir * 120.0,
        mark => g.landmarks.iter().find(|m| !mark.is_empty() && m.1.starts_with(mark)).map(|m| m.0).unwrap_or(mid),
    };
    let mut y = g.world.land_at(x);
    if what == "rope" {
        y = g.world.road_at(x);
    }
    g.player.m.pos = vec2(x, y);
    g.update_camera(1.0);
    if what == "traffic" {
        // The road as it is with nobody watching: a wave of traffic, and the police if STARS says so.
        g.events = true;
        let stars = env_f("STARS", 0.0) as usize;
        g.player.disguised = stars == 0;
        if stars > 0 {
            let c = g.player.chest();
            g.heat.add(crate::sim::heat::STARS[stars.min(5) - 1] + 4.0, c);
            g.heat.seen(c);
        }
    }
    if what == "rope" {
        g.player.disguised = false;
        g.heat.last_known = Some(vec2(x, y));
        for k in 0..4 {
            let px = x + 40.0 + 22.0 * k as f32;
            let i = g.people.spawn(crate::sim::people::Role::Armed, px, g.world.land_at(px));
            g.people.list[i].act = crate::sim::people::Act::Pursue;
        }
    }
}

fn land_act(g: &mut Game, what: &str) {
    let x = g.player.m.pos.x;
    let v = |x: f32, y: f32| vec2(x, y);
    match what {
        "span" => {
            let s = g.land.spans.iter().find(|s| (s.pier as f32 - x - 110.0).abs() < 4.0).cloned();
            if let Some(s) = s {
                for y in [430.0, 410.0, 395.0] {
                    g.world.blast(s.pier as f32, y, 18.0, 700.0, v(200.0, 0.0));
                }
            }
        }
        "rotor" => {
            let Some(r) = g.land.rotors.iter().find(|r| (r.hub.x - x - 80.0).abs() < 4.0).cloned() else { return };
            for k in 0..3 {
                g.world.blast(r.hub.x, r.hub.y + 40.0 + k as f32 * 12.0, 10.0, 700.0, v(260.0, 0.0));
            }
        }
        "blade" => {
            let Some(r) = g.land.rotors.iter().find(|r| (r.hub.x - x - 80.0).abs() < 4.0).cloned() else { return };
            g.explode(r.tip(0) * 0.5 + r.hub * 0.5, 16.0, 500.0, true);
        }
        "pylon" => {
            let gy = g.world.land_at(x + 60.0);
            for k in 0..3 {
                g.world.blast(x + 60.0, gy - 60.0 + k as f32 * 10.0, 22.0, 900.0, v(300.0, 0.0));
            }
        }
        "pumps" => {
            g.world.blast(x + 70.0, g.world.land_at(x) - 12.0, 9.0, 400.0, v(0.0, 0.0));
        }
        "ramp" => {
            for k in 0..3 {
                let dir = if g.land.ramp_dir < 0.0 { -1.0 } else { 1.0 };
                let cx = x - dir * (270.0 + 90.0 * k as f32);
                let i = g.vehicles.spawn(VKind::Car, cx, g.world.road_at(cx), dir);
                g.vehicles.list[i].vel.x = dir * 340.0;
                g.vehicles.list[i].cruise = 340.0;
            }
            g.heat.stars = 1;
            g.violence_t = 9.0;
        }
        "altar" => {
            let Some(a) = g.land.altar else { return };
            let i = g.people.spawn(crate::sim::people::Role::Civ, a.x, a.y);
            g.people.list[i].hp = 0.0;
            g.people.list[i].alive = false;
            g.people.list[i].ragdoll = true;
        }
        "bog" => {
            for k in 0..4 {
                let px = x - 60.0 + 34.0 * k as f32;
                g.people.spawn(crate::sim::people::Role::Civ, px, g.world.land_at(px));
            }
        }
        _ => {}
    }
}

pub fn scripted(name: &str, g: &mut Game, tick: u32) -> Input {
    let mut i = Input { aim: g.player.chest() + vec2(80.0, 0.0), ..Default::default() };
    let p = g.player.m.pos;
    match name {
        // The Underground: a train coming in, the street coming down, the way up.
        "tube" => {
            if tick == 0 {
                g.events = true;
                g.metro.train_t = 0.01;
            }
        }
        "cavein" => {
            if tick == 20 {
                let x = env_f("DX", 90.0) + g.player.m.pos.x;
                g.cave_in(x);
            }
        }
        "escalator" => {
            // On at the bottom, up to the street.
            let s = g.world.stairs[0];
            if tick == 0 {
                g.player.m.pos = s.0 + vec2((s.1.x - s.0.x).signum() * -20.0, 0.0);
            }
            i.right = s.1.x > s.0.x && g.player.m.pos.x < s.1.x + 20.0;
            i.left = s.1.x < s.0.x && g.player.m.pos.x > s.1.x - 20.0;
            i.jump_p = tick == 6;
            i.jump_h = tick > 5 && tick < 16;
        }
        // Lock box broken on the first wing (or a street fight, anywhere else).
        "riot" => {
            if tick == 0 {
                if let Some(b) = g.world.plan.boxes.iter().find(|b| b.wing != 255).copied() {
                    let (x0, x1, _) = g.world.plan.wings[b.wing as usize].clone();
                    g.player.disguised = std::env::var("SHOW").is_err();
                    g.player.m.pos = vec2((x0 + x1) * 0.5, GROUND_Y as f32);
                    g.open_wing(b.wing);
                    g.banner = None;
                } else {
                    let at = g.player.m.pos + vec2(120.0, 0.0);
                    g.player.disguised = true;
                    g.start_riot(at, env_f("N", 24.0) as usize);
                }
            }
        }
        "walk" => {
            i.right = true;
        }
        // DECON's specimens (AT=<case>: 0 is A; ALARM=1 has the clock running; POST, HOUSE or
        // INFORMER beside you with FIND=<k>), or ground that's already ours.
        "heist" | "infested" => {
            if tick == 1 {
                g.player.max_hp = 9000.0;
                g.player.hp = 9000.0;
                if name == "infested" {
                    g.infest();
                } else if let Ok(k) = std::env::var("FIND") {
                    use crate::sim::heist::ExtraK;
                    let k = ExtraK::ALL[k.parse::<usize>().unwrap_or(0) % 4];
                    g.place_extra(k, p.x + 330.0);
                    let at = g.ops.extras[0].at;
                    g.player.m.pos = vec2(at.x - 70.0, if k == ExtraK::Stray { at.y } else { GROUND_Y as f32 });
                } else {
                    g.stage_action("heist:31");
                    let k = env_f("CASE", 0.0) as usize;
                    let h = g.ops.heist.as_mut().unwrap();
                    if std::env::var("ALARM").is_ok() {
                        h.left = Some(41.0);
                        h.got = h.need;
                        g.ops.cases[0].taken = true;
                    }
                    g.player.m.pos = if k > 8 { h.ship - vec2(60.0, 0.0) } else { g.ops.cases[k].pos - vec2(20.0, 0.0) };
                }
                g.update_camera(1.0);
            }
        }
        // Any set piece: SET is a stage action ("train:royal", "walker", "orbit"). RIVAL drops a
        // supe first, MASH=1 hammers, DARK=1 puts the lights out, LIVE=1 is on air.
        "set" => {
            if tick == 1 {
                g.player.max_hp = 9000.0;
                g.player.hp = 9000.0;
                g.player.disguised = false;
                if let Some(k) = std::env::var("RIVAL").ok().and_then(|k| RKind::from_str(&k)) {
                    g.spawn_rival_at(k, vec2(p.x + 60.0, p.y));
                    let r = g.rivals.last_mut().unwrap();
                    r.m.pos = vec2(p.x + 60.0, p.y);
                    r.state = crate::sim::rival::RState::Idle { t: 1.0 };
                }
                if std::env::var("DARK").is_ok() {
                    g.dark_to = 1.0;
                }
                for a in std::env::var("SET").unwrap_or("train".into()).split(',') {
                    g.stage_action(a);
                }
            }
            let every = env_f("MASH", 0.0) as u32;
            i.punch_p = every > 0 && tick > 30 && tick % (5 * every) == 0;
            i.right = std::env::var("RIGHT").is_ok();
            i.jump_h = std::env::var("JUMP").is_ok() && tick % 60 < 30;
            i.jump_p = std::env::var("JUMP").is_ok() && tick % 60 == 1;
        }
        "sprint" => {
            i.right = true;
            i.dash_h = tick > 20;
        }
        "punch" => {
            if tick == 1 {
                for k in 0..4 {
                    let idx = g.people.spawn(Role::Civ, p.x + 26.0 + k as f32 * 8.0, p.y);
                    g.people.list[idx].facing = -1.0;
                }
            }
            i.punch_p = tick % 9 == 2 && tick < 60;
        }
        "smash" => {
            if tick == 1 {
                let b = next_building(g, p.x);
                let bx = g.world.buildings[b].x0 as f32;
                g.player.m.pos.x = bx - 40.0;
                for k in 0..3 {
                    g.people.spawn(Role::Civ, bx - 20.0 + k as f32 * 6.0, p.y);
                }
            }
            i.aim = g.player.chest() + vec2(100.0, -6.0);
            i.punch_h = (2..60).contains(&tick);
            i.punch_p = tick == 2;
        }
        "collapse" => {
            if tick == 1 {
                let b = next_building(g, p.x);
                let (x0, x1, gy) = (g.world.buildings[b].x0, g.world.buildings[b].x1, g.world.buildings[b].ground);
                g.player.m.pos.x = x0 as f32 - 120.0;
                // Cut it off at the knees.
                for x in [x0 + 2, x1 - 2] {
                    for k in 0..6 {
                        g.world.blast(x as f32, (gy - 4 - k * 6) as f32, 10.0, 400.0, vec2(0.0, 0.0));
                    }
                }
                // Interior columns too.
                let mut x = x0;
                while x < x1 {
                    for y in (gy - 40)..gy {
                        let m = g.world.get(x, y);
                        if m == crate::sim::mat::DOOR || m == crate::sim::mat::CONCRETE || m == crate::sim::mat::STEEL {
                            g.world.set(x, y, crate::sim::mat::AIR);
                        }
                    }
                    x += 1;
                }
                g.world.blast(((x0 + x1) / 2) as f32, (gy - 20) as f32, 6.0, 400.0, vec2(0.0, 0.0));
            }
        }
        "gore" | "slam" => {
            if tick == 1 {
                let b = next_building(g, p.x);
                let bx = g.world.buildings[b].x0 as f32;
                g.player.m.pos.x = bx - 70.0;
                let k = g.people.spawn(Role::Civ, bx - 56.0, p.y);
                g.people.list[k].facing = -1.0;
            }
            if name == "gore" {
                i.grab_p = tick == 3;
                i.aim = g.player.chest() + vec2(100.0, -10.0);
                i.punch_p = tick == 20;
            } else {
                i.grab_p = tick == 3;
                i.slam_p = tick == 14;
            }
        }
        // Every weapon in turn, swung (or MODE=throw, slam) at a few people: `arm_axe`, `arm_saw`...
        _ if name.starts_with("arm_") => {
            use crate::sim::arsenal::ArmK;
            use crate::sim::player::Held;
            let k = [ArmK::Axe, ArmK::Sledge, ArmK::Sign, ArmK::Stool, ArmK::Stake, ArmK::Bottle, ArmK::Shard, ArmK::Chain, ArmK::Gas, ArmK::Saw]
                .into_iter()
                .find(|k| k.name().to_lowercase().replace(' ', "_").contains(&name[4..]))
                .unwrap_or(ArmK::Axe);
            let mode = std::env::var("MODE").unwrap_or_default();
            let far = mode == "throw" || k == ArmK::Chain;
            if tick == 0 {
                g.player.facing = 1.0;
                g.people.list.retain(|q| (q.x - p.x).abs() > 330.0);
                for n in 0..3 {
                    let role = [Role::Police, Role::Civ, Role::Soldier][n];
                    g.people.spawn(role, p.x + if far { 90.0 + 34.0 * n as f32 } else { 21.0 + 11.0 * n as f32 }, p.y);
                }
                g.player.held = Held::Arm { kind: k, hp: k.wear() };
                g.update_camera(1.0);
            }
            let who = g.people.list.iter().rev().take(3).last().map(|q| q.body.p[env_f("PT", 2.0) as usize]).unwrap_or(p);
            i.aim = if tick < 12 { who } else { vec2(p.x + 90.0, g.player.chest().y) };
            i.punch_p = tick == 8 && mode.is_empty();
            i.punch_h = k == ArmK::Saw && mode.is_empty() && tick >= 8;
            i.grab_p = tick == 8 && mode == "throw";
            i.slam_p = tick == 8 && mode == "slam";
        }
        // The sense: marks made by tick 40, let go at 60 (HOLD=1 keeps it held).
        "sense" => {
            if tick == 0 {
                sense_scene(g);
            }
            i = sense_hands(g, tick);
        }
        "serums" | "tied" | "current" => {
            use crate::sim::lab::Serum;
            use crate::sim::toys::Toy;
            if tick == 0 {
                g.people.list.retain(|q| (q.x - p.x).abs() > 330.0);
                g.vehicles.list.clear();
                g.sandbox = Some(vec![]);
                for n in 0..6 {
                    g.people.spawn([Role::Civ, Role::Civ, Role::Police][n % 3], p.x + 50.0 + 34.0 * n as f32, p.y);
                }
                if name == "tied" {
                    let v = g.vehicles.spawn(VKind::Van, p.x + 200.0, p.y, 1.0);
                    g.vehicles.list[v].vel = Vec2::ZERO;
                }
            }
            let at = |g: &Game, k: usize| g.people.list[g.people.list.len() - 6 + k].chest();
            if tick == 2 && name == "serums" {
                for (n, s) in Serum::ALL.into_iter().enumerate() {
                    let q = at(g, n);
                    g.toy(Toy::Serum(s), q, 0);
                }
            }
            if tick == 2 && name == "tied" {
                let (a, b, c) = (at(g, 0), at(g, 1), at(g, 2));
                let v = g.vehicles.list[0].center() - vec2(20.0, 0.0);
                for (t, q) in [(Toy::Rope, c), (Toy::Rope, v), (Toy::Weld, a), (Toy::Weld, b)] {
                    g.toy(t, q, 0);
                }
            }
            if tick == 2 && name == "current" {
                for x in p.x as i32 + 40..p.x as i32 + 250 {
                    for d in 0..3 {
                        g.world.set(x, p.y as i32 + d, crate::sim::mat::WATER);
                    }
                }
                g.toy(Toy::Current, p + vec2(60.0, 1.0), 0);
            }
        }
        "roadworks" => {
            if tick == 2 {
                if let Some(c) = g.arsenal.cones.iter().map(|c| c.pos).min_by(|a, b| (a.x - p.x).abs().total_cmp(&(b.x - p.x).abs())) {
                    g.player.m.pos.x = c.x - 6.0;
                    g.update_camera(1.0);
                }
            }
        }
        "rack" => {
            if tick == 1 {
                g.toy(crate::sim::toys::Toy::Rack, p + vec2(90.0, 0.0), 0);
            }
        }
        "impact" => {
            // A charged smash into three people: the impact frame.
            if tick == 1 {
                for k in 0..3 {
                    g.people.spawn(Role::Civ, p.x + g.player.facing * (12.0 + k as f32 * 6.0), p.y);
                }
            }
            i.punch_p = tick == 2;
            i.punch_h = (2..56).contains(&tick);
            i.aim = g.player.chest() + vec2(g.player.facing * 40.0, 0.0);
        }
        "harvest" => {
            if tick == 1 {
                let k = g.people.spawn(Role::Civ, p.x + 14.0, p.y);
                g.people.list[k].facing = -1.0;
            }
            i.grab_p = tick == 3;
            i.use_p = tick == 16;
        }
        "fly" => {
            if tick == 1 {
                let b = next_building(g, p.x);
                g.player.m.pos.x = g.world.buildings[b].x0 as f32 - 160.0;
            }
            i.jump_p = tick == 2 || tick == 12;
            i.jump_h = tick < 30;
            i.right = tick > 14;
            i.dash_h = tick > 24;
        }
        "boom" | "superpunch" | "superdive" => {
            // A long boost: the barrier breaks about a second in. The punch is thrown low down a
            // cleared street at a squad; the dive comes down on one.
            let gy = GROUND_Y;
            if tick == 1 {
                let x0 = g.player.m.pos.x as i32;
                if name == "boom" {
                    g.player.m.pos.y = 120.0;
                } else {
                    let (top, x1) = if name == "superpunch" { (gy - 140, x0 + 1300) } else { (gy - 300, x0 + 1300) };
                    for x in x0 - 40..x1 {
                        for y in top..gy {
                            g.world.set(x, y, crate::sim::mat::AIR);
                        }
                    }
                    g.people.list.retain(|p| (p.x as i32) < x0 - 80 || (p.x as i32) > x1 + 80);
                    g.vehicles.list.clear();
                    g.player.m.pos.y = if name == "superpunch" { gy as f32 - 8.0 } else { 120.0 };
                    let at = if name == "superpunch" { 900.0 } else { 820.0 };
                    for k in 0..6 {
                        let x = x0 as f32 + at + k as f32 * 12.0;
                        g.people.spawn(crate::sim::people::Role::Soldier, x, gy as f32);
                    }
                }
                g.player.flying = true;
            }
            g.player.energy = 100.0;
            i.right = true;
            i.dash_h = true;
            if name != "superpunch" && g.player.m.pos.y > 130.0 && tick < 70 {
                i.jump_h = true;
            }
            if name == "superpunch" {
                let c = g.player.chest();
                let near = g.people.list.iter().filter(|p| p.alive).map(|p| p.chest().x - c.x).filter(|d| *d > 0.0).fold(999.0f32, f32::min);
                i.punch_p = g.player.supersonic && near < 40.0;
                i.aim = c + vec2(80.0, 4.0);
            }
            if name == "superdive" {
                i.slam_p = tick == 72;
            }
        }
        "exfil_quiet" | "exfil_guns" | "exfil_bell" | "exfil_hot" => {
            // Call the ship with the street in the state each variant wants.
            if tick == 1 {
                let x = g.player.m.pos.x;
                let gy = GROUND_Y as f32;
                match name {
                    "exfil_guns" => {
                        g.heat.stars = 2;
                        for k in 0..4 {
                            g.people.spawn(crate::sim::people::Role::Police, x + 90.0 + k as f32 * 22.0, gy);
                        }
                    }
                    "exfil_hot" => {
                        g.heat.stars = 5;
                        for k in 0..4 {
                            g.people.spawn(crate::sim::people::Role::Soldier, x + 100.0 + k as f32 * 20.0, gy);
                        }
                        g.vehicles.spawn(crate::sim::vehicles::VKind::Heli, x + 260.0, gy - 230.0, -1.0);
                    }
                    "exfil_bell" => {
                        let at = vec2(x + 120.0, gy);
                        let r = g.spawn_rival_at(crate::sim::rival::RKind::Bulwark, at);
                        g.rivals[r].m.pos = at;
                    }
                    _ => {}
                }
            }
            if tick == 4 {
                g.call_ship();
            }
        }
        "encounter" => {
            // A stranger's scene, played: ENC=<id>. USE=n presses E at tick n, REVEAL=n drops the coat.
            if tick == 1 {
                let at = g.player.m.pos;
                g.people.list.retain(|p| (p.x - at.x).abs() > 260.0 || p.indoors);
                let id = std::env::var("ENC").unwrap_or("cash_machine".into());
                if !g.stage_scene(&id, at.x + env_f("GAP", 46.0), 1.0) {
                    eprintln!("no such encounter: {}", id);
                }
            }
            i.use_p = tick == env_f("USE", 0.0) as u32 && tick > 0;
            i.disguise_p = tick == env_f("REVEAL", 0.0) as u32 && tick > 0;
        }
        "diet" => {
            // Eating a soldier, an office worker and somebody from the pub.
            use crate::sim::life::Dress;
            if tick % 60 == 1 && tick < 180 {
                let k = tick as usize / 60;
                let i = g.people.spawn([Role::Soldier, Role::Civ, Role::Civ][k], p.x + 14.0, p.y);
                g.people.list[i].dress = [Dress::Plain, Dress::Lanyard, Dress::Pint][k];
            }
            i.grab_p = tick % 60 == 3 && tick < 180;
            i.use_p = tick % 60 == 16 && tick < 180;
        }
        "club" | "swing" => {
            // Rip out the nearest lamp post (or grab someone) and swing it into a squad.
            use crate::sim::people::Role;
            let gy = GROUND_Y as i32;
            if tick == 1 {
                if name == "club" {
                    let x0 = g.player.m.pos.x as i32;
                    if let Some(x) = (x0..x0 + 2000).find(|x| g.world.get(*x - 6, gy - 61) == crate::sim::mat::LAMP && g.world.get(*x, gy - 30) == crate::sim::mat::POST) {
                        g.player.m.pos.x = x as f32 - 10.0;
                        // Nobody in reach, or the grab takes them instead.
                        g.people.list.retain(|p| (p.x - x as f32).abs() > 60.0);
                    }
                } else {
                    let c = g.player.chest();
                    g.people.spawn(Role::Civ, c.x + 10.0, gy as f32);
                }
                g.player.disguised = false;
            }
            if tick == 12 {
                // Only once there's something in your hands, or the grab takes one of them.
                let x = g.player.m.pos.x;
                for k in 0..3 {
                    g.people.spawn(Role::Soldier, x + 34.0 + k as f32 * 9.0, gy as f32);
                }
            }
            i.aim = g.player.chest() + vec2(80.0, 0.0);
            i.grab_p = tick == 6;
            i.punch_p = tick == 20;
        }
        "spear" => {
            // A lamp post thrown through three soldiers and into the wall behind them.
            use crate::sim::people::Role;
            let gy = GROUND_Y as f32;
            let b = next_building(g, g.player.m.pos.x + 60.0);
            let wall = g.world.buildings[b].x0 as f32;
            if tick == 1 {
                g.people.list.retain(|p| (p.x - wall).abs() > 260.0);
                g.player.m.pos.x = wall - 170.0;
                g.player.held = crate::sim::player::Held::Club { hp: 7 };
                for k in 0..3 {
                    g.people.spawn(Role::Soldier, wall - 100.0 + k as f32 * 26.0, gy);
                }
            }
            i.aim = g.player.chest() + vec2(90.0, 0.0);
            i.grab_p = tick == 12;
        }
        "maimed" => {
            // One missing an arm, one going for a hidden gun behind your back, one really beaten.
            use crate::sim::people::{Act, Role};
            let x = g.player.m.pos.x;
            let gy = GROUND_Y as f32;
            if tick == 1 {
                g.player.disguised = false;
                let a = g.people.spawn(Role::Civ, x + 70.0, gy);
                g.people.list[a].ragdoll = true;
                g.people.list[a].body.sever(9);
                g.people.list[a].bleed = 6.0;
                for (k, fake) in [(0, true), (1, false)] {
                    let i = g.people.spawn(Role::Soldier, x - 60.0 - 26.0 * k as f32, gy);
                    let p = &mut g.people.list[i];
                    p.act = Act::Surrender;
                    p.facing = 1.0;
                    p.t = 30.0;
                    p.morale = 0.0;
                    p.disarmed = true;
                    p.faking = fake;
                }
            }
            if tick > 1 {
                let looking = if tick < 60 { -1.0 } else { 1.0 };
                g.player.facing = looking;
                i.aim = g.player.chest() + vec2(80.0 * looking, 0.0);
            }
        }
        "surrender" => {
            // A squad watches three of its own torn apart, and breaks.
            use crate::sim::people::{How, Role};
            let x = g.player.m.pos.x;
            let gy = GROUND_Y as f32;
            if tick == 1 {
                for k in 0..5 {
                    g.people.spawn(Role::Soldier, x + 110.0 + k as f32 * 16.0, gy);
                }
                for k in 0..3 {
                    g.people.spawn(Role::Soldier, x + 40.0 + k as f32 * 12.0, gy);
                }
            }
            if (8..11).contains(&tick) {
                let n = g.people.list.len();
                let i = n - 3 + (tick as usize - 8);
                let at = g.people.list[i].chest();
                let mut cues = Vec::new();
                g.people.method = How::Smash;
                g.people.hurt(i, at, vec2(500.0, -200.0), 260.0, &mut g.world, &mut cues, true);
            }
        }
        "wounded" => {
            // A line of the hurt: beaten, worse, pale from blood loss, charred, a broken leg, a
            // broken arm, and one with no legs crawling off.
            if tick == 1 {
                use crate::sim::people::Role;
                let x = g.player.m.pos.x + 40.0;
                let gy = GROUND_Y as f32;
                g.player.disguised = true;
                let mk = |g: &mut crate::sim::game::Game, k: usize, role: Role| {
                    let i = g.people.spawn(role, x + k as f32 * 24.0, gy);
                    g.people.list[i].xmin = x + k as f32 * 24.0 - 2.0;
                    g.people.list[i].xmax = x + k as f32 * 24.0 + 2.0;
                    i
                };
                let a = mk(g, 0, Role::Civ);
                g.people.list[a].hurt_k = 0.45;
                let b = mk(g, 1, Role::Civ);
                g.people.list[b].hurt_k = 0.95;
                let c = mk(g, 2, Role::Civ);
                g.people.list[c].blood = 26.0;
                let d = mk(g, 3, Role::Civ);
                g.people.list[d].char_k = 0.9;
                let e = mk(g, 4, Role::Police);
                g.people.list[e].broken = 2;
                let f = mk(g, 5, Role::Soldier);
                g.people.list[f].broken = 8;
                let h = mk(g, 6, Role::Civ);
                let p = &mut g.people.list[h];
                p.ragdoll = true;
                p.body.sever(3);
                p.body.sever(5);
                p.bleed = 3.0;
            }
        }
        "finisher" => {
            // A beaten supe on its knees at your feet; finish it.
            if tick == 1 {
                let k = std::env::var("RIVAL").ok().and_then(|s| crate::sim::rival::RKind::from_str(&s)).unwrap_or(crate::sim::rival::RKind::Paragon);
                let at = vec2(g.player.m.pos.x + 18.0, g.player.m.pos.y);
                let r = g.spawn_rival_at(k, at);
                g.rivals[r].m.pos = at;
                g.rivals[r].hp = 0.0;
                g.rivals[r].state = crate::sim::rival::RState::Broken;
                for k in 0..4 {
                    g.people.spawn(crate::sim::people::Role::Police, at.x + 60.0 + k as f32 * 16.0, GROUND_Y as f32);
                }
            }
            i.use_p = tick == 10;
        }
        "dive" => {
            i.jump_p = tick == 2 || tick == 14;
            i.jump_h = tick < 50;
            i.up = (14..50).contains(&tick);
            i.slam_p = tick == 70;
        }
        "breach" => {
            // Punch a hole in the Halo's ceiling over a crowd.
            if tick == 1 {
                // Into the open corridor between modules.
                let x = (g.player.m.pos.x as i32..g.player.m.pos.x as i32 + 600).find(|x| !g.world.buildings.iter().any(|b| b.x0 - 70 < *x && b.x1 + 70 > *x)).unwrap_or(400) as f32;
                g.player.m.pos.x = x - 120.0;
                for k in 0..8 {
                    let i = g.people.spawn(crate::sim::people::Role::Civ, x - 60.0 + k as f32 * 16.0, GROUND_Y as f32);
                    g.people.list[i].xmin = 0.0;
                    g.people.list[i].xmax = g.world.w as f32;
                }
            }
            if tick == 20 {
                let top = crate::sim::gen::HALO_CEIL as f32;
                g.world.blast(g.player.m.pos.x + 120.0, top + 3.0, 12.0, 600.0, vec2(0.0, -200.0));
            }
        }
        "inferno" => {
            // Every house in a screen and a half alight at once, and three brought down.
            let x = g.player.m.pos.x as i32;
            if tick == 1 {
                g.events = true;
                for yy in 0..GROUND_Y {
                    for xx in (x - 500).max(0)..(x + 500).min(g.world.w) {
                        let m = g.world.get(xx, yy);
                        if crate::sim::mat::mat(m).burn > 0 && (xx + yy) % 9 == 0 {
                            g.world.ignite(xx, yy, 1);
                        }
                    }
                }
                let bs: Vec<(i32, i32)> = g.world.buildings.iter().filter(|b| (b.x0 - x).abs() < 500).take(3).map(|b| (b.x0, b.x1)).collect();
                for (x0, x1) in bs {
                    for k in 0..((x1 - x0) / 10) {
                        g.world.blast((x0 + k * 10) as f32, GROUND_Y as f32 - 8.0, 9.0, 500.0, vec2(0.0, 0.0));
                    }
                }
            }
        }
        "stress" => {
            // Everything at once: gas chains both ways, fire in the houses, five stars, a crowd.
            use crate::sim::gen::GAS_DEPTH;
            let x = g.player.m.pos.x;
            if tick == 1 {
                g.events = true;
                g.heat.add(STARS[4] + 30.0, g.player.chest());
                for k in 0..6 {
                    g.world.blast(x - 600.0 + k as f32 * 240.0, (GROUND_Y + GAS_DEPTH) as f32, 6.0, 400.0, vec2(0.0, 0.0));
                }
                for k in 0..10 {
                    g.world.ignite((x - 400.0 + k as f32 * 90.0) as i32, GROUND_Y - 60, 8);
                }
            }
            if tick % 40 == 0 {
                i.slam_p = true;
            }
            i.right = (tick / 120) % 2 == 0;
            i.left = !i.right;
            i.dash_h = true;
        }
        "gas" => {
            if tick == 1 {
                use crate::sim::gen::{GAS_DEPTH, WATER_DEPTH};
                let x = g.player.m.pos.x;
                g.world.blast(x + 160.0, (GROUND_Y + GAS_DEPTH) as f32, 6.0, 400.0, vec2(0.0, 0.0));
                g.world.blast(x - 140.0, (GROUND_Y + WATER_DEPTH + 1) as f32, 5.0, 400.0, vec2(0.0, 0.0));
            }
        }
        "jets" => {
            if tick == 1 {
                g.events = true;
                g.heat.add(STARS[4] + 5.0, g.player.chest());
            }
            if tick == 2 {
                g.heat.jet_t = 0.0;
                let x = g.player.m.pos.x - 400.0;
                let k = g.vehicles.spawn(crate::sim::vehicles::VKind::Jet, x, 140.0, 1.0);
                g.vehicles.list[k].state = crate::sim::vehicles::VState::Drive;
            }
            i.aim = g.vehicles.list.iter().find(|v| v.kind == crate::sim::vehicles::VKind::Jet).map(|v| v.pos).unwrap_or(i.aim);
        }
        "police" | "army" => {
            if tick == 1 {
                g.events = true;
                let pts = if name == "army" { STARS[3] + 5.0 } else { STARS[1] + 5.0 };
                g.heat.add(pts, g.player.chest());
                g.heat.seen(g.player.chest());
                for k in 0..(if name == "army" { 5 } else { 3 }) {
                    let role = if name == "army" { Role::Soldier } else { Role::Police };
                    let idx = g.people.spawn(role, p.x + 140.0 + k as f32 * 18.0, p.y);
                    g.people.list[idx].act = crate::sim::people::Act::Pursue;
                }
                let v = g.vehicles.spawn(VKind::Police, p.x + 230.0, p.y, -1.0);
                g.vehicles.list[v].goal = p.x + 220.0;
                g.vehicles.list[v].unloaded = true;
                if name == "army" {
                    let h = g.vehicles.spawn(VKind::Heli, p.x + 100.0, 120.0, -1.0);
                    g.vehicles.list[h].state = crate::sim::vehicles::VState::Drive;
                }
            }
        }
        "car" => {
            if tick == 1 {
                let v = g.vehicles.spawn(VKind::Car, p.x + 20.0, p.y, 1.0);
                g.vehicles.list[v].state = crate::sim::vehicles::VState::Stop;
                g.vehicles.list[v].cruise = 0.0;
                g.vehicles.list[v].vel = vec2(0.0, 0.0);
            }
            i.aim = g.player.chest() + vec2(100.0, env_f("AIM", -20.0));
            i.grab_p = tick == 3;
            i.punch_p = tick == 30;
        }
        // One of everything, each hit differently: KIND=van and so on for one kind, HARD=speed.
        "wreck" => {
            if tick == 30 {
                g.vehicles.list.clear();
                g.people.list.clear();
                let hard = env_f("HARD", 420.0);
                for (k, (kind, how)) in [(VKind::Car, 0), (VKind::Car, 1), (VKind::Police, 2), (VKind::Van, 0), (VKind::Truck, 0), (VKind::Coach, 0)].iter().enumerate() {
                    let row = (k % 3) as f32;
                    let v = g.vehicles.spawn(*kind, p.x - 150.0 + row * 120.0 + if k > 2 { 20.0 } else { 0.0 }, if k > 2 { p.y } else { p.y - 90.0 }, 1.0);
                    let v = &mut g.vehicles.list[v];
                    v.park();
                    v.state = crate::sim::vehicles::VState::Driven;
                    let (x, y, w, h) = (v.pos.x, v.pos.y, v.w, v.h);
                    match how {
                        0 => v.wrap(x + w * 0.5, y - h, y, vec2(-1.0, 0.0), hard),
                        1 => v.flatten(x, (hard - 50.0) / 26.0),
                        _ => v.wrap(x - w * 0.5, y - h, y, vec2(1.0, 0.0), hard),
                    }
                }
            }
        }
        // One comes at you flat out and you don't move.
        "wrap" => {
            if tick == 30 {
                g.vehicles.list.clear();
                let v = g.vehicles.spawn(VKind::Car, p.x + 190.0, p.y, -1.0);
                g.vehicles.list[v].cruise = env_f("HARD", 290.0);
                g.vehicles.list[v].vel.x = -env_f("HARD", 290.0);
            }
        }
        // A dozen cars and somebody who doesn't stop (`--bench pileup`).
        "pileup" => {
            if tick == 0 {
                pile_up(g, p.x + 60.0, 12);
            }
        }
        // Take the parked car and put your foot down: RAM=1 goes through the buildings, OUT=tick
        // comes out through the roof.
        "drive" => {
            if tick == 1 {
                g.vehicles.list.clear();
                g.player.disguised = true;
                let v = g.vehicles.spawn(VKind::Car, p.x + 16.0, p.y, 1.0);
                g.vehicles.list[v].park();
                for k in 0..10 {
                    let i = g.people.spawn(Role::Civ, p.x + 330.0 + k as f32 * 16.0, p.y);
                    g.people.list[i].act = crate::sim::people::Act::Chat;
                }
            }
            i.use_p = tick == 5;
            i.right = tick > 12 && tick < env_f("BRAKE", 1e9) as u32;
            i.left = tick > env_f("BRAKE", 1e9) as u32 && std::env::var("TURN").is_ok();
            i.down = tick > env_f("BRAKE", 1e9) as u32 && !i.left;
            i.dash_h = std::env::var("RAM").is_ok() && tick > 30;
            i.disguise_p = tick == env_f("OUT", 1e9) as u32;
        }
        // The moor and the motorway: LAND=span, traffic, rotor, blade, pylon, pumps, ramp, rope, altar, bog.
        "land" => {
            let what = std::env::var("LAND").unwrap_or_default();
            if tick == 1 {
                land_scene(g, &what);
            } else if tick == 12 {
                land_act(g, &what);
            }
        }
        "tower" => {
            if tick == 1 {
                g.stage_tower(RKind::Hale);
                // Straight to the roof.
                let r = g.rivals.last().and_then(|r| r.dormant).unwrap_or(p);
                g.player.m.pos = vec2(r.x - 60.0, r.y - 2.0);
            }
        }
        "hunters" => {
            if tick == 1 {
                g.events = true;
                g.hunters = 3;
                g.heat.add(STARS[1] + 5.0, g.player.chest());
                g.heat.seen(g.player.chest());
                for (k, role) in [Role::Netter, Role::Sonic, Role::Netter, Role::Armed].iter().enumerate() {
                    let idx = g.people.spawn(*role, p.x + 120.0 + k as f32 * 22.0, p.y);
                    g.people.list[idx].act = crate::sim::people::Act::Pursue;
                    g.people.list[idx].ammo = 99;
                }
                g.spawn_rival(RKind::Warden);
            }
        }
        // A call, signalled for and thrown at a street with people in it: `call_lash`...
        _ if name.starts_with("call_") => {
            use crate::sim::support::{Call, Stroke};
            let c = Call::from_id(&name[5..]).unwrap_or(Call::Lash);
            if tick == 0 {
                g.vehicles.list.retain(|v| (v.pos.x - p.x).abs() > 700.0);
                for k in 0..9 {
                    let role = if k % 3 == 2 { Role::Police } else { Role::Civ };
                    let i = g.people.spawn(role, p.x + 130.0 + k as f32 * 17.0, p.y);
                    g.people.list[i].xmax = 9000.0;
                }
                if c == Call::Tendril && env_f("CAR", 0.0) > 0.0 {
                    g.people.list.retain(|q| (q.x - p.x).abs() > 260.0);
                    let v = g.vehicles.spawn(VKind::Police, p.x + 150.0, p.y, 1.0);
                    g.vehicles.list[v].siren = false;
                    g.vehicles.list[v].unloaded = true;
                    g.vehicles.list[v].state = crate::sim::vehicles::VState::Stop;
                    g.vehicles.list[v].cruise = 0.0;
                    g.vehicles.list[v].vel = Vec2::ZERO;
                }
            }
            i.call_h = (4..70).contains(&tick) && g.support.armed.is_none() && g.support.markers.is_empty();
            if i.call_h && tick % 5 < 3 {
                match c.signal().get((tick as usize - 4) / 5).copied() {
                    Some(Stroke::Up) => i.up = true,
                    Some(Stroke::Down) => i.down = true,
                    Some(Stroke::Left) => i.left = true,
                    Some(Stroke::Right) => i.right = true,
                    None => {}
                }
            }
            i.aim = vec2(p.x + env_f("DX", 150.0), p.y - env_f("DY", 6.0));
            i.punch_p = tick == 72;
        }
        _ if name.starts_with("cond_") => {
            // A look round: a walk, then a stand.
            i.right = tick < env_f("WALK", 40.0) as u32;
        }
        _ if name.starts_with("rival_") => {
            if tick == 1 {
                let k = RKind::from_str(&name[6..]).unwrap_or(RKind::Paragon);
                g.spawn_rival(k);
            }
            i.aim = g.rivals.first().map(|r| r.chest()).unwrap_or(i.aim);
        }
        _ => {}
    }
    i
}

/// Seven people for the hunting sense: police and civilians on the pavement, one of DECON's, and
/// somebody indoors.
pub fn sense_scene(g: &mut Game) {
    let p = g.player.m.pos;
    g.player.disguised = false;
    g.people.list.retain(|q| (q.x - p.x).abs() > 300.0 || q.indoors);
    for (k, (role, dx)) in [(Role::Police, 62.0), (Role::Civ, 105.0), (Role::Soldier, 150.0), (Role::Netter, -90.0), (Role::Civ, 196.0), (Role::Civ, -140.0)].into_iter().enumerate() {
        let i = g.people.spawn(role, p.x + dx, p.y);
        g.people.list[i].fear = k as f32 * 0.4;
    }
}

/// Hands for `sense_scene`: a mark every five ticks from the tenth, let go on the sixtieth.
fn sense_hands(g: &mut Game, tick: u32) -> Input {
    use crate::sim::body::*;
    let hold = std::env::var("HOLD").is_ok();
    let mut i = Input { sense_p: tick == 4, sense_h: tick >= 4 && (tick < 60 || hold), aim: g.player.chest() + vec2(20.0, -120.0), ..Default::default() };
    let n = g.people.list.len();
    let marks = [(0usize, HEAD, HEAD), (1, LELB, LHAND), (2, CHEST, PELVIS), (3, HEAD, HEAD), (4, LKNEE, LFOOT), (5, CHEST, PELVIS)];
    let k = (tick.max(10) - 10) / 6;
    if tick >= 10 && (k as usize) < marks.len() {
        let (who, a, b) = marks[k as usize];
        let q = &g.people.list[n - 6 + who].body;
        let at = (q.p[a] + q.p[b]) * 0.5;
        g.arsenal.sense.jump(at);
        i.aim = at;
    }
    if hold {
        g.arsenal.sense.meter = g.arsenal.sense.meter.max(0.4);
    }
    i
}

/// `n` cars nose to tail from `x` on, and a stopped one across the road in front of them.
pub fn pile_up(g: &mut Game, x: f32, n: usize) {
    use crate::sim::vehicles::VState;
    // On the level you're on: the street, or up on the deck.
    let on = g.player.m.pos.y;
    g.vehicles.list.clear();
    let b = g.vehicles.spawn(VKind::Van, x + 90.0, g.world.lane_at(x + 90.0, on), -1.0);
    let v = &mut g.vehicles.list[b];
    v.park();
    v.dmg.parked = false;
    v.dmg.crashed = true;
    v.by_player = true;
    for k in 0..n {
        let kind = if k % 5 == 3 { VKind::Van } else { VKind::Car };
        let at = x - 30.0 - 84.0 * k as f32;
        let i = g.vehicles.spawn(kind, at, g.world.lane_at(at, on), 1.0);
        let v = &mut g.vehicles.list[i];
        v.cruise = 300.0;
        v.vel.x = 300.0;
        v.state = VState::Drive;
    }
}

/// Time every tick of a scenario (sim step and render) and print the spread. For tuning:
/// `infringe --bench stress --ticks 900`.
pub fn bench(name: &str, ticks: u32) {
    if name == "menus" {
        // What the flesh behind the menus costs a frame.
        use crate::render::flesh;
        let mut f = Frame::new();
        let n = ticks.min(200);
        let mut time = |what: &str, g: &dyn Fn(&mut crate::render::draw::Canvas, f32)| {
            let t0 = std::time::Instant::now();
            for i in 0..n {
                g(&mut f.c, i as f32 / 60.0);
            }
            eprintln!("  {}: {:.2} ms", what, t0.elapsed().as_secs_f32() * 1000.0 / n as f32);
        };
        time("wall", &|c, t| flesh::wall(c, t, 0.6));
        time("eye", &|c, t| flesh::eye(c, vec2(462.0, 150.0), 92.0, vec2(100.0, 100.0), 0.1, 0.5, t));
        time("body", &|c, t| flesh::body(c, &[0.5; 13], &[true; 13], 2, t));
        time("jars", &|c, t| flesh::jars(c, &[true; 9], &[1; 9], 2, t));
        let t0 = std::time::Instant::now();
        flesh::membrane(420, 260, 5);
        eprintln!("  a big panel, once: {:.1} ms", t0.elapsed().as_secs_f32() * 1000.0);
        return;
    }
    let mut frame = Frame::new();
    let mut g = make(name);
    let mut step = Vec::with_capacity(ticks as usize);
    let mut draw = Vec::with_capacity(ticks as usize);
    let mut worst = (0.0f64, 0u32);
    let mut laps: Vec<(&'static str, f32)> = Vec::new();
    for t in 0..ticks {
        let inp = scripted(name, &mut g, t);
        let a = std::time::Instant::now();
        g.step(&inp);
        let b = std::time::Instant::now();
        frame.render(&g, vec2(0.0, 0.0), t as f32 * DT);
        let c = std::time::Instant::now();
        let s = (b - a).as_secs_f64() * 1000.0;
        step.push(s);
        draw.push((c - b).as_secs_f64() * 1000.0);
        for (name, ms) in frame.laps.iter() {
            match laps.iter_mut().find(|l| l.0 == *name) {
                Some(l) => l.1 += ms,
                None => laps.push((name, *ms)),
            }
        }
        if s > worst.0 {
            worst = (s, t);
        }
    }
    let stat = |v: &mut Vec<f64>| {
        let avg = v.iter().sum::<f64>() / v.len().max(1) as f64;
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let p99 = v[(v.len() * 99 / 100).min(v.len() - 1)];
        (avg, p99, *v.last().unwrap_or(&0.0))
    };
    let (sa, sp, sm) = stat(&mut step);
    let (da, dp, dm) = stat(&mut draw);
    eprintln!("bench {} ({} ticks): step avg {:.2} ms, p99 {:.2}, max {:.2} (tick {}) | render avg {:.2}, p99 {:.2}, max {:.2} | budget 16.7", name, ticks, sa, sp, sm, worst.1, da, dp, dm);
    eprintln!("  render: {}", laps.iter().map(|(n, ms)| format!("{} {:.2}", n, ms / ticks as f32)).collect::<Vec<_>>().join(" | "));
    eprintln!("  end: {} people, {} parts, {} pieces, {} awake chunks, {} fire cells", g.people.list.len(), g.world.parts.len(), g.world.pieces.len(), g.world.awake_chunks(), g.world.mat.iter().filter(|m| **m == crate::sim::mat::FIRE).count());
}

/// Render a scenario after `ticks` into a frame (env as for `--shot`; NOTEXT=1 drops the
/// floating texts, for store art).
pub fn frame_of(name: &str, ticks: u32) -> Frame {
    let mut frame = Frame::new();
    if name == "ship" {
        ship::ship(&mut frame.c, ticks as f32 * DT, 3, 0.0);
        return frame;
    }
    let mut g = make(name);
    for t in 0..ticks {
        let inp = scripted(name, &mut g, t);
        g.step(&inp);
    }
    if std::env::var("NOTEXT").is_ok() {
        g.fx.retain(|f| !matches!(f, crate::sim::game::Fx::Text { .. }));
    }
    frame.render(&g, vec2(0.0, 0.0), ticks as f32 * DT);
    frame
}

pub fn run(name: &str, ticks: u32, out: &str, scale: u32) {
    let mut frame = Frame::new();
    if name == "ship" {
        ship::ship(&mut frame.c, ticks as f32 * DT, 3, 0.0);
    } else {
        let mut g = make(name);
        for t in 0..ticks {
            let inp = scripted(name, &mut g, t);
            g.step(&inp);
        }
        if std::env::var("NOTEXT").is_ok() {
            g.fx.retain(|f| !matches!(f, crate::sim::game::Fx::Text { .. }));
        }
        frame.render(&g, vec2(0.0, 0.0), ticks as f32 * DT);
        eprintln!(
            "shot {}: {} ticks, {} people ({} dead), {} parts, {} pieces, {} awake chunks, stars {}",
            name,
            ticks,
            g.people.list.len(),
            g.people.list.iter().filter(|p| !p.alive).count(),
            g.world.parts.len(),
            g.world.pieces.len(),
            g.world.awake_chunks(),
            g.heat.stars
        );
    }
    let (w, h) = (VIEW_W as u32, VIEW_H as u32);
    let mut img = image::RgbImage::new(w * scale, h * scale);
    for y in 0..h * scale {
        for x in 0..w * scale {
            let p = frame.c.px[((y / scale) * w + x / scale) as usize];
            img.put_pixel(x, y, image::Rgb([(p >> 16) as u8, (p >> 8) as u8, p as u8]));
        }
    }
    if let Some(dir) = std::path::Path::new(out).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    img.save(out).expect("save png");
    eprintln!("wrote {}", out);
}

/// What one bot run came to.
#[derive(Default, Clone, Debug)]
struct Tally {
    secs: f32,
    met: u32,
    knelt: u32,
    fled: u32,
    fakes: u32,
    turned: u32,
    executed: u32,
    force_kills: u32,
    /// The lowest each one's nerve got, summed over the forces met.
    nerve: f32,
    kills: u32,
    flashes: u32,
    blind: f32,
    posts: u32,
    maimed: u32,
    /// Lived long enough after losing a limb to be seen crawling (2 s).
    lingered: u32,
    /// Seconds from losing a limb to dying of it.
    bled: Vec<f32>,
    /// When each star came (seconds).
    stars: [f32; 5],
    died: Option<f32>,
}

/// A brawler: runs at whoever's nearest, punches, grabs, swings, throws, and never hides.
fn brawl(seed: u64, ticks: u32) -> Tally {
    use crate::sim::people::Act;
    use crate::sim::player::Held;
    use std::collections::HashMap;
    let mut g = Game::new(GameCfg { seed, district: District::High, width: 7680, hour: 14.0, disguised: false, events: true, difficulty: 1, hunters: 2, tips: !0, powers: vec![RKind::Paragon], ..Default::default() });
    let mut rng = crate::rng::Rng::new(seed ^ 0xB07);
    let mut t = Tally { stars: [-1.0; 5], ..Default::default() };
    // Per person: (met, knelt, fled, fake, turned, executed, maimed at)
    let mut seen: HashMap<u32, ([bool; 6], Option<f32>)> = HashMap::new();
    let mut was_blind = 0.0;
    let mut low: HashMap<u32, f32> = HashMap::new();
    let mut wob = Vec2::ZERO;
    for tick in 0..ticks {
        let now = tick as f32 * DT;
        let c = g.player.chest();
        // Nobody aims at the exact middle of anyone.
        if tick % 15 == 0 {
            wob = vec2(rng.sym() * 7.0, rng.sym() * 14.0);
        }
        let near = g.people.list.iter().filter(|p| p.alive && !p.gone && !p.held && !p.indoors && !p.ragdoll && p.act != Act::Surrender).map(|p| p.body.center()).min_by(|a, b| (*a - c).length().total_cmp(&(*b - c).length()));
        let mut i = Input { aim: near.unwrap_or(c + vec2(60.0, 0.0)) + wob, ..Default::default() };
        let d = i.aim - c;
        let every = |n: u32| tick % n == 0;
        if g.player.held != Held::None {
            i.punch_p = every(24) && rng.chance(0.6);
            i.grab_p = every(24) && rng.chance(0.3);
            i.use_p = every(30) && g.player.biomass < 60.0;
        } else if d.length() < 34.0 {
            i.grab_p = every(20) && rng.chance(0.3);
            i.punch_p = every(11);
            i.slam_p = every(70) && rng.chance(0.4);
        } else {
            i.right = d.x > 0.0;
            i.left = d.x < 0.0;
            i.dash_h = d.x.abs() > 160.0;
            i.jump_p = every(50) && g.player.m.vel.x.abs() < 10.0;
        }
        i.power_p = every(400);
        g.step(&i);
        for p in g.people.list.iter() {
            let e = seen.entry(p.id).or_default();
            if e.1.is_none() && p.alive && p.body.cut[1..].iter().any(|c| *c) {
                e.1 = Some(now);
                t.maimed += 1;
            }
            if !p.alive {
                if e.1.map(|at| now - at > 2.0).unwrap_or(false) {
                    t.lingered += 1;
                }
                if let Some(at) = e.1.take().filter(|_| p.blood <= 0.0) {
                    t.bled.push(now - at);
                }
            }
            // DECON runs rather than kneels, by design: only the regular forces count.
            if !p.role.is_force() || p.role.is_hunter() {
                continue;
            }
            if p.alive && (p.chest() - c).length() < 380.0 {
                let l = low.entry(p.id).or_insert(9.0);
                *l = l.min(p.morale);
            }
            let flags = [(p.chest() - c).length() < 380.0, p.act == Act::Surrender, p.act == Act::Flee, p.act == Act::Surrender && p.faking, p.sidearm && e.0[3], !p.alive && p.how == crate::sim::people::How::Execution];
            for (k, f) in flags.iter().enumerate() {
                if *f && !e.0[k] {
                    e.0[k] = true;
                    *[&mut t.met, &mut t.knelt, &mut t.fled, &mut t.fakes, &mut t.turned, &mut t.executed][k] += 1;
                }
            }
        }
        if g.blind > was_blind {
            t.flashes += 1;
        }
        was_blind = g.blind;
        if g.blind > 0.7 {
            t.blind += DT;
        }
        for s in 0..g.heat.stars as usize {
            if t.stars[s] < 0.0 {
                t.stars[s] = now;
            }
        }
        t.secs = now;
        if !g.player.alive() {
            t.died = Some(now);
            break;
        }
    }
    t.kills = g.stats.civ_kills + g.stats.force_kills;
    t.posts = g.stats.posts;
    t.force_kills = g.stats.force_kills;
    t.nerve = low.values().sum();
    t
}

/// Brawls side by side, on four threads.
fn many(runs: u32, secs: u32) -> Vec<Tally> {
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..4u32).map(|w| s.spawn(move || (0..runs).filter(|k| k % 4 == w).map(|k| brawl(100 + k as u64, secs * 60)).collect::<Vec<_>>())).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

/// The few numbers a test holds.
#[derive(Debug)]
pub struct Brawls {
    pub maimed_per_min: f32,
    pub lingered_per_min: f32,
    /// Of the forces met.
    pub knelt: f32,
}

pub fn brawls(runs: u32, secs: u32) -> Brawls {
    let v = many(runs, secs);
    let sum = |f: &dyn Fn(&Tally) -> f32| v.iter().map(f).sum::<f32>();
    let mins = sum(&|r| r.secs) / 60.0;
    Brawls { maimed_per_min: sum(&|r| r.maimed as f32) / mins, lingered_per_min: sum(&|r| r.lingered as f32) / mins, knelt: sum(&|r| r.knelt as f32) / sum(&|r| r.met as f32).max(1.0) }
}

/// `infringe --balance`: a dozen brawls side by side, and what they came to.
pub fn balance(secs: u32) {
    let runs = many(env_f("RUNS", 12.0) as u32, secs);
    for (k, r) in runs.iter().enumerate() {
        println!("{:2}: {:5.0}s kills {:3} met {:3} knelt {:2} fled {:2} fakes {:2} turned {:2} executed {:2} flashes {:2} blind {:4.1}s clips {:2} stars at {:?}{}", k, r.secs, r.kills, r.met, r.knelt, r.fled, r.fakes, r.turned, r.executed, r.flashes, r.blind, r.posts, r.stars.map(|s| s.round() as i32), r.died.map(|d| format!(" died {:.0}s", d)).unwrap_or_default());
    }
    let sum = |f: &dyn Fn(&Tally) -> f32| runs.iter().map(f).sum::<f32>();
    let mins = sum(&|r| r.secs) / 60.0;
    let met = sum(&|r| r.met as f32).max(1.0);
    let mut bled: Vec<f32> = runs.iter().flat_map(|r| r.bled.clone()).collect();
    bled.sort_by(f32::total_cmp);
    println!("a minute: {:.0} kills, {:.1} flashes, {:.1}s blind, {:.1} clips", sum(&|r| r.kills as f32) / mins, sum(&|r| r.flashes as f32) / mins, sum(&|r| r.blind) / mins, sum(&|r| r.posts as f32) / mins);
    println!("of the forces met: {:.0}% knelt, {:.0}% fled; fakes {:.0}% of the kneeling, {:.0}% of those got to draw", 100.0 * sum(&|r| r.knelt as f32) / met, 100.0 * sum(&|r| r.fled as f32) / met, 100.0 * sum(&|r| r.fakes as f32) / sum(&|r| r.knelt as f32).max(1.0), 100.0 * sum(&|r| r.turned as f32) / sum(&|r| r.fakes as f32).max(1.0));
    println!("maimed alive: {}; lingered over 2s: {}; bled out: {}, median {:.1}s", sum(&|r| r.maimed as f32), sum(&|r| r.lingered as f32), bled.len(), bled.get(bled.len() / 2).copied().unwrap_or(0.0));
    println!("forces killed (DECON too): {}, regulars met: {}; the nerve of the rest got down to {:.2} on average", sum(&|r| r.force_kills as f32), met, sum(&|r| r.nerve) / met);
    println!("died: {} of {}", runs.iter().filter(|r| r.died.is_some()).count(), runs.len());
}

/// The front pages' photographs: every directive's biggest moment, printed in halftone to
/// `<dir>/<id>.png`, and the list the game embeds them from (`src/app/papers_list.rs`).
pub fn papers(dir: &str) {
    let dirs = crate::sim::directive::directives();
    std::fs::create_dir_all(dir).expect("papers dir");
    let only = std::env::var("ONLY").ok();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| loop {
                let Some(d) = dirs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) else { return };
                if only.as_ref().map(|o| !o.split(',').any(|i| i == d.id)).unwrap_or(false) {
                    continue;
                }
                // What to add where the job itself has nothing to photograph.
                let extra = match d.id.as_str() {
                    "cull" => Some("riot:12"),
                    "feeding" => Some("faithful:12"),
                    "demolition" => Some("doom:15"),
                    "practice" => Some("crowd:9"),
                    "cold_open" => Some("warden"),
                    _ => None,
                };
                let (stage, ticks) = d.photo.unwrap_or((d.stages.iter().rposition(|s| s.reveal.is_some()).unwrap_or(0), 100));
                let di = District::from_str(&d.district);
                let mut g = Game::new(GameCfg { seed: 7, width: di.width(), district: di, hour: d.hour, directive: Some(d.clone()), stage, disguised: false, tips: !0, ..Default::default() });
                let mut f = Frame::new();
                // The bigger maps: stand where there's something to see.
                let spot = match d.id.as_str() {
                    "right_to_roam" => g.landmarks.iter().find(|l| l.1 == "The Old Council").map(|l| l.0 - 40.0),
                    "contraflow" => g.land.spans.get(g.land.spans.len() / 2).map(|s| s.pier as f32 - 70.0),
                    "early_release" => g.world.plan.boxes.first().map(|b| b.at.x + 60.0),
                    _ => None,
                };
                if let Some(x) = spot {
                    g.player.m.pos = vec2(x, g.world.land_at(x));
                    g.update_camera(1.0);
                    if d.id == "early_release" {
                        g.start_riot(vec2(x, g.world.land_at(x)), 24);
                    }
                }
                if let Some(a) = extra {
                    g.stage_action(a);
                }
                for _ in 0..ticks {
                    g.player.hp = g.player.max_hp;
                    g.step(&Input { aim: g.player.chest() + vec2(60.0, 0.0), ..Default::default() });
                    g.cues.clear();
                }
                g.fx.retain(|x| !matches!(x, crate::sim::game::Fx::Text { .. }));
                f.render(&g, Vec2::ZERO, 2.0);
                // A little tighter than the screen, in the page's proportions. The dots go on in the
                // game (`Press::photo`): plain pixels pack ten times smaller.
                let (cw, ch) = crate::app::print::CROP;
                let (x0, y0) = ((VIEW_W - cw) / 2, (VIEW_H - ch) / 2 + 46);
                let mut rgb = Vec::with_capacity((cw * ch * 3) as usize);
                for y in 0..ch {
                    for x in 0..cw {
                        let c = f.c.px[((y0 + y) * VIEW_W + x0 + x) as usize];
                        // Four bits a channel is plenty for two inks.
                        rgb.extend([(c >> 16) as u8 & 0xf0, (c >> 8) as u8 & 0xf0, c as u8 & 0xf0]);
                    }
                }
                let file = std::io::BufWriter::new(std::fs::File::create(format!("{}/{}.png", dir, d.id)).expect("file"));
                use image::ImageEncoder;
                image::codecs::png::PngEncoder::new_with_quality(file, image::codecs::png::CompressionType::Best, image::codecs::png::FilterType::NoFilter)
                    .write_image(&rgb, cw as u32, ch as u32, image::ExtendedColorType::Rgb8)
                    .expect("png");
            });
        }
    });
    let mut s = String::from("//! Generated by `infringe --papers assets/papers`: one line per front page.\n\npub const PAPERS: &[(&str, &[u8])] = &[\n");
    for d in dirs.iter() {
        s += &format!("    (\"{}\", include_bytes!(\"../../assets/papers/{}.png\")),\n", d.id, d.id);
    }
    s += "];\n";
    std::fs::write("src/app/papers_list.rs", s).expect("list");
}
