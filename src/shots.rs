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
        "dive" => {
            i.jump_p = tick == 2 || tick == 14;
            i.jump_h = tick < 50;
            i.up = (14..50).contains(&tick);
            i.slam_p = tick == 70;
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
