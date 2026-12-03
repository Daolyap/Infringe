//! Headless scenarios rendered straight to PNG (no window, no GPU): how the
//! game is checked by eye in the cloud. `infringe --shot <name> [--ticks N]
//! [--out file.png] [--scale k] [--seed s]`.

use crate::render::{draw_player, render, View};
use crate::sim::player::{Input, Player};
use crate::sim::worldgen::{street, Street};
use crate::sim::world::World;

pub const VIEW_W: usize = 640;
pub const VIEW_H: usize = 360;

pub struct Shot {
    pub world: World,
    pub street: Street,
    pub cam: (f32, f32),
    pub player: Option<Player>,
}

pub fn setup(name: &str, seed: u64) -> Shot {
    let (world, street) = street(seed, 2400, 800);
    let b = street.buildings.first().map(|b| (b.x0, b.top)).unwrap_or((0, 0));
    let cam = (b.0 as f32 - 60.0, street.ground as f32 - VIEW_H as f32 + 40.0);
    let mut s = Shot { world, street, cam, player: None };
    match name {
        "street" => {}
        "wide" => {}
        "blast" => {
            // A blow into the first building's side wall, then a few in.
            let b = s.street.buildings[0].clone();
            let y = s.street.ground as f32 - 40.0;
            s.world.damage(b.x0 as f32 + 4.0, y, 22.0, 600.0, (500.0, -150.0));
            s.world.damage(b.x0 as f32 + 60.0, y - 80.0, 18.0, 400.0, (300.0, -200.0));
            s.world.blood_spray(b.x0 as f32 + 40.0, y, 300.0, -200.0, 300, 80.0);
        }
        "punch" | "fly" | "slam" => {
            let b = s.street.buildings[0].clone();
            let mut p = Player::new(b.x0 as f32 - 40.0, s.street.ground as f32 - 1.0);
            if name == "slam" {
                p.x = b.x0 as f32 - 120.0;
            }
            s.player = Some(p);
        }
        "fire" => {
            let b = s.street.buildings[0].clone();
            s.world.ignite(b.x0 + 40, s.street.ground - 10, 6);
        }
        _ => panic!("unknown shot {name}"),
    }
    s
}

pub fn run(name: &str, ticks: u32, out: &str, scale: u32, seed: u64) {
    let mut s = setup(name, seed);
    let t0 = std::time::Instant::now();
    for k in 0..ticks {
        if let Some(p) = s.player.as_mut() {
            let inp = script(name, k as f32 / 60.0);
            p.step(&mut s.world, &inp);
            s.cam = (p.x - VIEW_W as f32 * 0.5, p.y - VIEW_H as f32 * 0.62);
        }
        s.world.step();
    }
    let dt = t0.elapsed().as_secs_f64() * 1000.0 / ticks.max(1) as f64;
    let (vw, vh) = if name == "wide" { (2400, 800) } else { (VIEW_W, VIEW_H) };
    let cam = if name == "wide" { (0.0, 0.0) } else { s.cam };
    let mut buf = vec![0u8; vw * vh * 4];
    let view = View { x: cam.0, y: cam.1, w: vw, h: vh };
    render(&s.world, &view, s.street.ground, &mut buf);
    if let Some(p) = &s.player {
        draw_player(p, &view, &mut buf, ticks as f32 / 60.0);
    }
    let img = image::RgbaImage::from_raw(vw as u32, vh as u32, buf).unwrap();
    let img = if scale > 1 {
        image::imageops::resize(&img, vw as u32 * scale, vh as u32 * scale, image::imageops::FilterType::Nearest)
    } else {
        img
    };
    img.save(out).unwrap();
    println!(
        "shot: {name} {ticks} ticks ({dt:.2} ms/tick, {} particles, {} active chunks) -> {out}",
        s.world.particles.len(),
        s.world.active_chunks()
    );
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
        s.player.as_mut().unwrap().step(&mut s.world, &inp);
        s.world.step();
    }
    let p = s.player.as_ref().unwrap();
    let mut seen = std::collections::BTreeMap::new();
    for y in (p.y as i32 - 47)..(p.y as i32 + 1) {
        for x in (p.x as i32 - 8)..(p.x as i32 + 10) {
            *seen.entry(format!("{:?}", s.world.get(x, y))).or_insert(0) += 1;
        }
    }
    assert!(p.x > 300.0, "through it (x {}, around: {:?})", p.x, seen);
}
