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
use macroquad::math::vec2;

fn env_f(k: &str, d: f32) -> f32 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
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
    };
    let mut g = Game::new(cfg);
    g.rain = env_f("RAIN", 0.0);
    if let Ok(at) = std::env::var("AT") {
        if let Ok(x) = at.parse::<f32>() {
            g.player.m.pos = vec2(x, GROUND_Y as f32);
        }
    }
    g
}

/// The first building whose left wall is right of x.
fn next_building(g: &Game, x: f32) -> usize {
    g.world.buildings.iter().enumerate().filter(|(_, b)| b.x0 as f32 > x && b.storeys >= 2).min_by_key(|(_, b)| b.x0).map(|(i, _)| i).unwrap_or(0)
}

pub fn scripted(name: &str, g: &mut Game, tick: u32) -> Input {
    let mut i = Input { aim: g.player.chest() + vec2(80.0, 0.0), ..Default::default() };
    let p = g.player.m.pos;
    match name {
        "walk" => {
            i.right = true;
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
            i.aim = g.player.chest() + vec2(100.0, -20.0);
            i.grab_p = tick == 3;
            i.punch_p = tick == 30;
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

/// Time every tick of a scenario (sim step and render) and print the spread. For tuning:
/// `infringe --bench stress --ticks 900`.
pub fn bench(name: &str, ticks: u32) {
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
