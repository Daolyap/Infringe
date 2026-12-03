//! Headless scenarios rendered straight to PNG (no window, no GPU): how the
//! game is checked by eye in the cloud. `infringe --shot <name> [--ticks N]
//! [--out file.png] [--scale k] [--seed s]`.

use crate::render::{draw_people, draw_player, render, View};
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
    let g = Game::new(seed, 2400, 800);
    let b = g.street.buildings.first().map(|b| (b.x0, b.top)).unwrap_or((0, 0));
    let cam = (b.0 as f32 - 60.0, g.street.ground as f32 - VIEW_H as f32 + 40.0);
    let mut s = Shot { g, cam, scripted: false };
    match name {
        "street" => {}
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
        "fire" => {
            let b = s.g.street.buildings[0].clone();
            s.g.world.ignite(b.x0 + 40, s.g.street.ground - 10, 6);
        }
        _ => panic!("unknown shot {name}"),
    }
    s
}

pub fn run(name: &str, ticks: u32, out: &str, scale: u32, seed: u64) {
    let mut s = setup(name, seed);
    let t0 = std::time::Instant::now();
    for k in 0..ticks {
        let inp = if s.scripted { script(name, k as f32 / 60.0) } else { Input::default() };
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
    render(&s.g.world, &view, s.g.street.ground, &mut buf);
    draw_people(&s.g.people, &view, &mut buf);
    draw_player(&s.g.player, &view, &mut buf, ticks as f32 / 60.0);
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
    println!("people {} alive {} kills {}, pieces {} ({} cells)", s.g.people.list.len(), s.g.people.alive_count(), s.g.kills, s.g.bodies.pieces.len(), s.g.bodies.cells_in_flight());
}

/// Scripted input for the player shots, by time in seconds.
fn script(name: &str, t: f32) -> Input {
    let mut i = Input { aim: (1.0, 0.0), ..Default::default() };
    match name {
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
        "throw" => {
            i.aim = if t < 0.3 { (-1.0, 0.1) } else { (1.0, -0.05) };
            i.grab = (0.1..0.12).contains(&t);
            i.punch = (0.6..0.62).contains(&t);
        }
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
