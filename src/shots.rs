//! Headless scenarios rendered straight to PNG (no window, no GPU): how the
//! game is checked by eye in the cloud. `infringe --shot <name> [--ticks N]
//! [--out file.png] [--scale k] [--seed s]`.

use crate::render::{render, View};
use crate::sim::worldgen::{street, Street};
use crate::sim::world::World;

pub const VIEW_W: usize = 640;
pub const VIEW_H: usize = 360;

pub struct Shot {
    pub world: World,
    pub street: Street,
    pub cam: (f32, f32),
}

pub fn setup(name: &str, seed: u64) -> Shot {
    let (world, street) = street(seed, 2400, 800);
    let b = street.buildings.first().map(|b| (b.x0, b.top)).unwrap_or((0, 0));
    let cam = (b.0 as f32 - 60.0, street.ground as f32 - VIEW_H as f32 + 40.0);
    let mut s = Shot { world, street, cam };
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
    for _ in 0..ticks {
        s.world.step();
    }
    let dt = t0.elapsed().as_secs_f64() * 1000.0 / ticks.max(1) as f64;
    let (vw, vh) = if name == "wide" { (2400, 800) } else { (VIEW_W, VIEW_H) };
    let cam = if name == "wide" { (0.0, 0.0) } else { s.cam };
    let mut buf = vec![0u8; vw * vh * 4];
    render(&s.world, &View { x: cam.0, y: cam.1, w: vw, h: vh }, s.street.ground, &mut buf);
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
