//! Draws the world into an RGBA pixel buffer, one buffer pixel per cell:
//! the sky and a parallax skyline, the background layer (wallpaper,
//! windows), the cells with their shade, blood soaked in and a lit top edge,
//! then particles. The front-end scales the buffer up with nearest filtering.

use crate::sim::material::{Kind, Mat, COUNT};
use crate::sim::rng::hash2;
use crate::sim::world::{World, F_BURN};
use crate::sim::worldgen::bg;

pub struct View {
    pub x: f32,
    pub y: f32,
    pub w: usize,
    pub h: usize,
}

const BLOOD_DARK: [f32; 3] = [86.0, 4.0, 8.0];

/// Sky colour at screen row `y` of `h`: a warm late-afternoon gradient.
fn sky(y: usize, h: usize) -> [f32; 3] {
    let t = y as f32 / h as f32;
    let top = [58.0, 92.0, 150.0];
    let low = [214.0, 176.0, 140.0];
    let k = t.powf(1.4);
    [top[0] + (low[0] - top[0]) * k, top[1] + (low[1] - top[1]) * k, top[2] + (low[2] - top[2]) * k]
}

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

fn bg_colour(b: u8, x: i32, y: i32) -> [f32; 3] {
    match b {
        bg::PAPER_A => {
            // Vertical stripes.
            if (x / 6) % 2 == 0 { [118.0, 104.0, 84.0] } else { [104.0, 92.0, 76.0] }
        }
        bg::PAPER_B => {
            // Small diamonds.
            let d = ((x % 10) - 5).abs() + ((y % 10) - 5).abs();
            if d < 2 { [96.0, 70.0, 70.0] } else { [124.0, 92.0, 88.0] }
        }
        bg::PAPER_C => {
            // Pub: dark green below a dado rail, cream above (rail by row).
            let r = y.rem_euclid(crate::sim::worldgen::STOREY);
            if r > 46 { [42.0, 70.0, 52.0] } else if r > 43 { [90.0, 60.0, 34.0] } else { [150.0, 136.0, 100.0] }
        }
        bg::BRICK => {
            let off = if (y / 3) % 2 == 0 { 0 } else { 4 };
            if y % 3 == 0 || (x + off) % 8 == 0 {
                [70.0, 62.0, 58.0]
            } else {
                let s = (hash2((x + off) / 8, y / 3, 11) % 20) as f32;
                [100.0 + s, 52.0 + s * 0.4, 42.0]
            }
        }
        bg::WINDOW => [0.0, 0.0, 0.0], // replaced by sky in `render`
        bg::CONCRETE => {
            let s = (hash2(x, y, 5) % 8) as f32;
            [96.0 + s, 96.0 + s, 98.0 + s]
        }
        bg::TILE => {
            if x % 8 == 0 || y % 8 == 0 { [150.0, 150.0, 144.0] } else { [196.0, 196.0, 188.0] }
        }
        bg::PANEL => {
            if x % 40 == 0 { [80.0, 84.0, 92.0] } else { [118.0, 122.0, 128.0] }
        }
        bg::SHOP => [140.0, 128.0, 110.0],
        _ => [0.0, 0.0, 0.0],
    }
}

/// Distant rooftops behind everything, moving at a fraction of the camera.
fn skyline(wx: f32, sy: usize, h: usize, ground_screen: f32) -> Option<[f32; 3]> {
    for (layer, k, col) in [(0u32, 0.25f32, [120.0, 120.0, 140.0]), (1u32, 0.5f32, [92.0, 92.0, 112.0])] {
        let px = (wx * k) as i32;
        let w = 50 + (layer as i32) * 30;
        let cell = px.div_euclid(w);
        let hgt = 60 + (hash2(cell, layer as i32, 99) % 160) as i32 - layer as i32 * 30;
        let top = ground_screen - hgt as f32 - 60.0 * (1.0 - k);
        if (sy as f32) > top {
            // Lit windows here and there.
            let lx = px.rem_euclid(w);
            let ly = (sy as f32 - top) as i32;
            let win = lx % 8 > 4 && ly % 10 > 5 && hash2(px / 8, ly / 10, layer) % 7 == 0;
            return Some(if win { [200.0, 180.0, 120.0] } else { col });
        }
        let _ = h;
    }
    None
}

pub fn render(world: &World, view: &View, ground: i32, out: &mut [u8]) {
    let mut base = [[0f32; 3]; COUNT];
    let mut vary = [0f32; COUNT];
    for i in 0..COUNT {
        let p = Mat::from_u8(i as u8).props();
        base[i] = [p.rgb[0] as f32, p.rgb[1] as f32, p.rgb[2] as f32];
        vary[i] = p.vary as f32 / 28.0;
    }
    let ox = view.x.floor() as i32;
    let oy = view.y.floor() as i32;
    let ground_screen = (ground - oy) as f32;
    for sy in 0..view.h {
        let skyc = sky(sy, view.h);
        let wy = oy + sy as i32;
        for sx in 0..view.w {
            let wx = ox + sx as i32;
            let o = (sy * view.w + sx) * 4;
            let mut c;
            if !world.inside(wx, wy) {
                c = if wy >= ground { [30.0, 26.0, 24.0] } else { skyc };
            } else {
                let i = world.idx(wx as usize, wy as usize);
                let m = world.mat[i] as usize;
                let mat = Mat::from_u8(m as u8);
                let kind = mat.kind();
                // What's behind.
                let back = {
                    let b = world.bg[i];
                    if b == bg::SKY || b == bg::WINDOW {
                        let s = skyline(wx as f32, sy, view.h, ground_screen).unwrap_or(skyc);
                        if b == bg::WINDOW { mix(s, [40.0, 50.0, 70.0], 0.35) } else { s }
                    } else {
                        // Interiors in shade.
                        let c = bg_colour(b, wx, wy);
                        [c[0] * 0.62, c[1] * 0.62, c[2] * 0.66]
                    }
                };
                if m == 0 {
                    c = back;
                } else {
                    let d = (world.shade[i] as f32 - 128.0) * vary[m];
                    c = [base[m][0] + d, base[m][1] + d, base[m][2] + d];
                    if kind == Kind::Gas {
                        let a = if mat == Mat::Fire {
                            let l = world.life[i] as f32 / 60.0;
                            c = mix([255.0, 230.0, 120.0], [200.0, 60.0, 20.0], 1.0 - l.min(1.0));
                            0.9
                        } else {
                            (world.life[i] as f32 / 160.0).clamp(0.15, 0.7)
                        };
                        c = mix(back, c, a);
                    } else {
                        let st = world.stain[i];
                        if st > 0 {
                            c = mix(c, BLOOD_DARK, (st as f32 / 255.0) * 0.9 + 0.1);
                        }
                        if mat == Mat::Blood {
                            // Fresh blood shines on top.
                            let above = world.get(wx, wy - 1);
                            if above == Mat::Air {
                                c = [150.0, 18.0, 22.0];
                            }
                        }
                        if kind == Kind::Solid {
                            let above = world.get(wx, wy - 1);
                            let below = world.get(wx, wy + 1);
                            if above.kind() != Kind::Solid {
                                c = [c[0] * 1.18 + 6.0, c[1] * 1.18 + 6.0, c[2] * 1.18 + 6.0];
                            } else if below.kind() != Kind::Solid {
                                c = [c[0] * 0.78, c[1] * 0.78, c[2] * 0.78];
                            }
                            if mat == Mat::Glass {
                                c = mix(back, c, 0.55);
                            }
                        }
                        if world.flags[i] & F_BURN != 0 {
                            let f = (hash2(wx, wy, world.tick as u32 / 4) % 100) as f32 / 100.0;
                            c = mix(c, [255.0, 120.0, 30.0], 0.4 + 0.4 * f);
                        }
                    }
                }
            }
            out[o] = c[0].clamp(0.0, 255.0) as u8;
            out[o + 1] = c[1].clamp(0.0, 255.0) as u8;
            out[o + 2] = c[2].clamp(0.0, 255.0) as u8;
            out[o + 3] = 255;
        }
    }
    // Particles on top.
    for p in &world.particles {
        let sx = p.x.floor() as i32 - ox;
        let sy = p.y.floor() as i32 - oy;
        if sx < 0 || sy < 0 || sx >= view.w as i32 || sy >= view.h as i32 {
            continue;
        }
        let m = p.mat as usize;
        let d = (p.shade as f32 - 128.0) * vary[m];
        let mut c = [base[m][0] + d, base[m][1] + d, base[m][2] + d];
        if p.mat == Mat::Blood {
            c = [140.0 + d, 14.0, 18.0];
        }
        if p.stain > 0 {
            c = mix(c, BLOOD_DARK, p.stain as f32 / 255.0 * 0.9);
        }
        let o = (sy as usize * view.w + sx as usize) * 4;
        if p.mat == Mat::Dust {
            for k in 0..3 {
                out[o + k] = ((out[o + k] as f32) * 0.6 + c[k] * 0.4) as u8;
            }
            continue;
        }
        out[o] = c[0].clamp(0.0, 255.0) as u8;
        out[o + 1] = c[1].clamp(0.0, 255.0) as u8;
        out[o + 2] = c[2].clamp(0.0, 255.0) as u8;
    }
}
