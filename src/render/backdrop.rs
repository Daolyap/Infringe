//! What's behind the street: a dithered sky with the sun, moon and clouds, the moors, two depths
//! of town, haze between them, and the smoke you've put up over it all.

use super::draw::*;
use super::Look;
use crate::rng::hash2;
use crate::sim::game::Game;
use crate::sim::gen::District;
use macroquad::math::{vec2, Vec2};

/// The cloud tile: wide, so it doesn't visibly repeat, and seamless both ways.
const TW: i32 = 1024;
const TH: i32 = 128;

const BAYER: [f32; 16] = [0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0];

pub struct Backdrop {
    cloud: Vec<u8>,
    /// The two decks, each texel packed as density, density above, density below: what a pixel
    /// needs to know to shade itself, in one read.
    decks: [Vec<u32>; 2],
    /// The two depths of town, baked for a district: a class (and shade) for every pixel.
    towns: Option<(District, [Town; 2])>,
    skyline: Vec<i32>,
}

/// Plots before the far town repeats: at its slow parallax you'd never walk far enough to see it.
const PLOTS: i32 = 48;
const SHADES: usize = 4;
const CLASSES: usize = 6;

struct Town {
    w: i32,
    h: i32,
    /// 0 is sky; otherwise 1 + class + CLASSES * shade.
    px: Vec<u8>,
}

/// Bayer at a pixel, 0..1.
#[inline]
fn dith(x: i32, y: i32) -> f32 {
    BAYER[((y & 3) * 4 + (x & 3)) as usize] / 16.0
}

/// Mix in whole numbers: `a` is 0..=256.
#[inline]
fn mixi(p: u32, q: u32, a: u32) -> u32 {
    let rb = ((p & 0xff00ff) * (256 - a) + (q & 0xff00ff) * a) >> 8 & 0xff00ff;
    let g = ((p & 0x00ff00) * (256 - a) + (q & 0x00ff00) * a) >> 8 & 0x00ff00;
    rb | g
}

/// Seamless value noise: `p` lattice cells across, `q` down.
fn noise(x: f32, y: f32, p: i32, q: i32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - xi as f32, y - yi as f32);
    let s = |a: f32| a * a * (3.0 - 2.0 * a);
    let v = |i: i32, j: i32| (hash2(i.rem_euclid(p), j.rem_euclid(q), seed) % 1024) as f32 / 1023.0;
    let a = v(xi, yi) + (v(xi + 1, yi) - v(xi, yi)) * s(fx);
    let b = v(xi, yi + 1) + (v(xi + 1, yi + 1) - v(xi, yi + 1)) * s(fx);
    a + (b - a) * s(fy)
}

/// Day, dusk and night versions of a colour, by the hour.
fn by_hour(l: &Look, day: u32, dusk: u32, night: u32) -> u32 {
    mix(mix(day, dusk, l.dusk), night, l.night)
}

/// What stands on a plot of the far town.
#[derive(Clone, Copy, PartialEq)]
enum Lot {
    Terrace,
    Block,
    Spire,
    Holder,
    Stack,
    Crane,
    Trees,
}

fn lot(d: District, h: u32) -> Lot {
    let k = h % 16;
    match d {
        District::Docks => match k {
            0..=3 => Lot::Crane,
            4..=5 => Lot::Stack,
            6..=9 => Lot::Block,
            _ => Lot::Terrace,
        },
        District::Works => match k {
            0..=2 => Lot::Holder,
            3..=6 => Lot::Stack,
            _ => Lot::Terrace,
        },
        District::Motorway => match k {
            0..=4 => Lot::Block,
            5..=7 => Lot::Stack,
            8 => Lot::Holder,
            9..=10 => Lot::Crane,
            _ => Lot::Terrace,
        },
        District::Civic => match k {
            0 => Lot::Spire,
            1..=9 => Lot::Block,
            _ => Lot::Terrace,
        },
        // Out on the moor, where nobody can hear the tannoy.
        District::Prison => match k {
            0 => Lot::Spire,
            1..=2 => Lot::Terrace,
            _ => Lot::Trees,
        },
        District::Estate => match k {
            0..=6 => Lot::Block,
            7..=9 => Lot::Trees,
            10 => Lot::Spire,
            _ => Lot::Terrace,
        },
        District::Seafront => match k {
            0 => Lot::Spire,
            1..=2 => Lot::Block,
            3..=5 => Lot::Trees,
            _ => Lot::Terrace,
        },
        _ => match k {
            0 => Lot::Spire,
            1 => Lot::Holder,
            2 => Lot::Stack,
            3..=6 => Lot::Block,
            7..=8 => Lot::Trees,
            _ => Lot::Terrace,
        },
    }
}

/// How high the plot's outline is at `u` (0..w) and whether the pixel `up` above its foot is
/// solid. Returns None for sky.
fn lot_px(kind: Lot, u: i32, w: i32, up: i32, h: u32, scale: f32) -> Option<Px> {
    let s = |v: f32| (v * scale) as i32;
    let mid = w / 2;
    match kind {
        Lot::Terrace => {
            // A row of houses: pitched roofs, a chimney stack on each party wall.
            let pw = s(22.0).max(8);
            let lu = u % pw;
            let n = u / pw;
            let eave = s(26.0) + (h >> 5) as i32 % s(12.0).max(1);
            let ridge = eave + s(9.0) - ((lu - pw / 2).abs() * s(9.0) / (pw / 2).max(1));
            let pots = eave + s(15.0) + (hash2(n, h as i32, 3) % 3) as i32;
            if up < eave {
                let win = lu > 2 && lu < pw - 2 && lu % 6 < 3 && up % 11 > 4 && up % 11 < 9;
                Some(if win { Px::Window(hash2(n * 7 + lu / 6, up / 11, h)) } else { Px::Wall })
            } else if up < ridge {
                Some(Px::Roof)
            } else if lu < s(3.0).max(2) && up < pots {
                Some(Px::Wall)
            } else {
                None
            }
        }
        Lot::Block => {
            let bw = (w * 5 / 8).max(10);
            let bh = s(62.0) + (h >> 4) as i32 % s(52.0).max(1);
            let lu = u - (w - bw) / 2;
            if lu >= 0 && lu < bw && up < bh {
                let win = lu % 5 > 1 && lu < bw - 2 && up % 7 > 2 && up % 7 < 6;
                return Some(if win { Px::Window(hash2(lu / 5, up / 7, h)) } else if up > bh - 3 { Px::Roof } else { Px::Wall });
            }
            // The lift housing and an aerial.
            if (lu - bw / 2).abs() < bw / 6 && up < bh + s(6.0) || lu == bw / 3 && up < bh + s(16.0) {
                return Some(Px::Wall);
            }
            None
        }
        Lot::Spire => {
            let nave = s(26.0);
            let tower = s(48.0);
            let tip = s(104.0) + (h >> 6) as i32 % s(16.0).max(1);
            let hw = s(7.0).max(3);
            let d = (u - mid).abs();
            if up < nave && (u - mid) > -hw && u - mid < s(30.0) && up < nave - (u - mid - s(12.0)).abs() / 3 + 4 {
                Some(if up > nave - s(8.0) { Px::Roof } else { Px::Wall })
            } else if d <= hw && up < tower {
                Some(Px::Wall)
            } else if up >= tower && up < tip && d * (tip - tower) <= hw * (tip - up) {
                Some(Px::Roof)
            } else {
                None
            }
        }
        Lot::Holder => {
            // A gasholder: the drum, and the guide frame standing up round it.
            let r = (w / 2 - 2).min(s(26.0));
            let d = (u - mid).abs();
            let full = s(20.0) + (h >> 7) as i32 % s(26.0).max(1);
            let top = s(58.0);
            if d > r || up > top {
                return None;
            }
            let dome = full + (r * r - d * d).max(0) / (r * 5).max(1);
            if up < dome {
                return Some(if up > full { Px::Roof } else { Px::Wall });
            }
            // Columns closer together toward the edges, ringed twice.
            let a = (d as f32 / r as f32).asin() * 5.0;
            let col = (a - a.round()).abs() < 0.12;
            if col || up == top || up == (top + full) / 2 {
                Some(Px::Wall)
            } else {
                None
            }
        }
        Lot::Stack => {
            let shed = s(24.0) + if (u / s(12.0).max(4)) % 2 == 0 { (u % s(12.0).max(4)) / 2 } else { 0 };
            let top = s(96.0) + (h >> 5) as i32 % s(30.0).max(1);
            let half = s(3.0).max(1) + (top - up).max(0) * s(3.0).max(1) / top.max(1);
            if (u - w / 3).abs() <= half && up < top {
                Some(if up > top - s(5.0) { Px::Roof } else { Px::Wall })
            } else if up < shed {
                Some(Px::Wall)
            } else {
                None
            }
        }
        Lot::Crane => {
            let top = s(82.0);
            let leg = (u - w / 3).abs();
            if up < top && (leg == s(5.0) || leg < s(5.0) && (up + u) % 9 == 0) {
                Some(Px::Wall)
            } else if up >= top && up < top + 3 && u > w / 6 {
                Some(Px::Wall)
            } else if up >= top + 3 && up < top + s(14.0) && (u - w / 3).abs() * 3 < (top + s(14.0) - up) {
                Some(Px::Wall)
            } else if u == w - 4 && up < top && up > top - s(26.0) {
                Some(Px::Wall)
            } else if up < s(16.0) {
                Some(Px::Wall)
            } else {
                None
            }
        }
        Lot::Trees => {
            let hgt = s(24.0) as f32 + ((u as f32 * 0.23 + h as f32).sin() * 0.6 + (u as f32 * 0.61 + (h % 91) as f32).sin() * 0.4) * s(7.0) as f32;
            if (up as f32) < hgt {
                Some(Px::Leaf)
            } else {
                None
            }
        }
    }
}

enum Px {
    Wall,
    Roof,
    Window(u32),
    Leaf,
}

impl Backdrop {
    pub fn new() -> Backdrop {
        let mut cloud = vec![0u8; (TW * TH) as usize];
        for y in 0..TH {
            for x in 0..TW {
                let (fx, fy) = (x as f32, y as f32);
                // Wider than they're tall, with small lumps on big ones.
                let n = noise(fx / 128.0, fy / 32.0, 8, 4, 41) * 0.5 + noise(fx / 42.666, fy / 16.0, 24, 8, 42) * 0.28 + noise(fx / 16.0, fy / 8.0, 64, 16, 43) * 0.15 + noise(fx / 8.0, fy / 4.0, 128, 32, 44) * 0.07;
                cloud[(y * TW + x) as usize] = (n * 255.0) as u8;
            }
        }
        let at = |x: i32, y: i32| cloud[(y.rem_euclid(TH) * TW + x.rem_euclid(TW)) as usize] as u32;
        let deck = |scale: i32| {
            let mut v = vec![0u32; (TW * TH) as usize];
            for y in 0..TH {
                for x in 0..TW {
                    v[(y * TW + x) as usize] = at(x, y) | at(x, y - 5 * scale) << 8 | at(x, y + 7 * scale) << 16;
                }
            }
            v
        };
        let decks = [deck(2), deck(1)];
        Backdrop { cloud, decks, towns: None, skyline: Vec::new() }
    }

    /// Open country: folds of moor with fields walled off up their sides, copses, a farm's light.
    fn bake_moor(scale: f32, seed: u32) -> Town {
        let (w, h) = ((64.0 * scale) as i32 * PLOTS, (120.0 * scale) as i32);
        let mut px = vec![0u8; (w * h) as usize];
        let turn = std::f32::consts::TAU / w as f32;
        let ph = (seed % 7) as f32;
        for x in 0..w {
            let a = x as f32 * turn;
            // Whole numbers of waves, so the tile meets itself.
            let ridge = |a: f32| 52.0 + (a * 5.0 + ph).sin() * 20.0 + (a * 11.0 + ph * 2.0).sin() * 11.0 + (a * 29.0).sin() * 3.5;
            let top = ridge(a) * scale;
            let copse = (a * 7.0 + ph * 3.0).sin() * (a * 23.0).sin() > 0.52;
            let trees = if copse { 3.0 + (hash2(x / 3, 4, seed) % 5) as f32 * scale } else { 0.0 };
            let farm = hash2(x / 90, 8, seed) % 5 == 0 && (x % 90) < (13.0 * scale) as i32;
            for up in 0..h {
                let d = top - up as f32;
                // A field's edge: along the slope, and up it.
                let row = (d / (9.0 * scale) + (a * 17.0).sin() * 0.7).floor() as i32;
                let along = (x as f32 / (34.0 * scale) + row as f32 * 0.37 + d * 0.02).floor() as i32;
                let edge = (d / (9.0 * scale) + (a * 17.0).sin() * 0.7).fract() < 0.13 || (x as f32 / (34.0 * scale) + row as f32 * 0.37 + d * 0.02).fract() < 0.035;
                let field = hash2(along, row, seed);
                let high = d < 15.0 * scale;
                let (class, shade) = if d < 0.0 {
                    if (up as f32) < top + trees { (2, 1) } else { continue }
                } else if farm && d < 7.0 * scale && d > 1.0 {
                    if d > 5.0 && x % 90 == 3 { (4, 0) } else { (1, 0) }
                } else if copse && d < 3.0 {
                    (2, 1)
                } else if high {
                    (1, 1 + field as usize % 2)
                } else if edge {
                    (2, 0)
                } else {
                    (0, field as usize % SHADES)
                };
                px[(up * w + x) as usize] = (1 + class + CLASSES * shade) as u8;
            }
        }
        Town { w, h, px }
    }

    fn bake(d: District, scale: f32, seed: u32) -> Town {
        if d == District::Moor {
            return Self::bake_moor(scale, seed);
        }
        let plot = (64.0 * scale) as i32;
        let most = (140.0 * scale) as i32;
        let low = (16.0 * scale) as i32;
        let (w, h) = (plot * PLOTS, most + 4);
        let mut px = vec![0u8; (w * h) as usize];
        for x in 0..w {
            let (n, u) = (x / plot, x % plot);
            let hs = hash2(n, 3, seed);
            let kind = lot(d, hs);
            // Plots stand on slightly different ground.
            let dip = (hash2(n, 9, seed) % 6) as i32 - 3;
            let shade = (hs >> 9) as usize % SHADES;
            for up in 0..h {
                let v = up - dip;
                let px_ = if v < 0 { Some(Px::Wall) } else if v >= most { None } else { lot_px(kind, u, plot, v, hs, scale) };
                // Hedge along the bottom, so there are never gaps between plots.
                let class = match px_ {
                    Some(Px::Wall) => 0,
                    Some(Px::Roof) => 1,
                    Some(Px::Leaf) => 2,
                    Some(Px::Window(k)) if k % 7 < 2 => 4 + (k % 3 == 0) as usize,
                    Some(Px::Window(_)) => 3,
                    None if up < low => 2,
                    None => continue,
                };
                px[(up * w + x) as usize] = (1 + class + CLASSES * shade) as u8;
            }
        }
        Town { w, h, px }
    }

    #[inline]
    fn cloud_at(&self, x: i32, y: i32) -> i32 {
        self.cloud[(y.rem_euclid(TH) * TW + x.rem_euclid(TW)) as usize] as i32
    }

    pub fn draw(&mut self, c: &mut Canvas, g: &Game, l: &Look, t: f32, ground: i32) {
        let cam = g.cam.x;
        let wet = g.rain.clamp(0.0, 1.0).max(super::conditions::gloom(g));
        let heat = g.condition(crate::sim::conditions::Kind::Heatwave) as i32 as f32;
        // How much of the town is burning, by the worst it's got today.
        let ruin = (g.heat.max_stars as f32 - 1.0).max(0.0) / 4.0;
        let grey = |c: u32| mix(c, by_hour(l, 0x76828e, 0x5c5560, 0x0c0e16), wet * 0.7);
        let top = grey(by_hour(l, 0x2f6fb8, 0x2c2a5c, 0x04050d));
        let mid = grey(by_hour(l, 0x6ba6dc, 0x9a5470, 0x0b1022));
        let (top, mid) = (mix(top, by_hour(l, 0x7fa0b4, 0x5a3050, 0x0a0810), heat * 0.6), mix(mid, by_hour(l, 0xe0d4a8, 0xd86a50, 0x1a1218), heat * 0.6));
        let mut low = grey(by_hour(l, 0xc2dcec, 0xf0a060, 0x1c2440));
        low = mix(low, by_hour(l, 0xf6e6b0, 0xff9048, 0x3a2418), heat * 0.7);
        low = mix(low, by_hour(l, 0xc8a890, 0xe07848, 0x5a2a1c), ruin * 0.55);
        // The gradient, in dithered steps so it reads as pixels, not as a smear.
        let hor = (ground - 40).max(60) as f32;
        for y in 0..c.h {
            let k = (y as f32 / hor).clamp(0.0, 1.0);
            let four: [u32; 4] = std::array::from_fn(|x| {
                let q = ((k + (dith(x as i32, y) - 0.5) / 26.0) * 26.0).round() / 26.0;
                if q < 0.6 { mix(top, mid, (q / 0.6).max(0.0)) } else { mix(mid, low, ((q - 0.6) / 0.4).min(1.0)) }
            });
            let row = (y * c.w) as usize;
            for (x, p) in c.px[row..row + c.w as usize].iter_mut().enumerate() {
                *p = four[x & 3];
            }
        }
        self.lights_in_the_sky(c, g, l, t, hor, wet);
        self.clouds(c, l, t, cam, wet, hor);
        // The moors, and past the harbour, the sea.
        let far = mix(by_hour(l, 0x8fb0c8, 0xa8687a, 0x101628), low, 0.35);
        let far = if l.snow { mix(far, by_hour(l, 0xf0f5fa, 0xd8b8b8, 0x2a3450), 0.7) } else { far };
        let sea = matches!(g.district, District::Docks | District::Seafront);
        let sky: Vec<i32> = {
            let mut v = std::mem::take(&mut self.skyline);
            v.clear();
            v.extend((0..c.w).map(|x| {
                let wx = x as f32 + cam * 0.05;
                let hgt = if sea { 26.0 } else { 46.0 + (wx * 0.006).sin() * 22.0 + (wx * 0.017 + 1.0).sin() * 9.0 + (wx * 0.05).sin() * 2.0 };
                ground - 30 - hgt as i32
            }));
            v
        };
        let slope: [u32; 72] = std::array::from_fn(|k| mix(far, low, (k as f32 / 70.0).min(0.7)));
        for y in (ground - 112).max(0)..ground.min(c.h) {
            for x in 0..c.w {
                let d = y - sky[x as usize];
                if d < 0 {
                    continue;
                }
                let mut col = slope[d.min(71) as usize];
                if sea {
                    // Glitter, thickest under the sun.
                    let sp = hash2(x / 3 + (t * 2.0) as i32 * ((y & 1) * 2 - 1), y, 9) % 23 == 0;
                    col = if sp { mix(col, low, 0.8) } else { mul(col, 0.93) };
                }
                c.px[(y * c.w + x) as usize] = col;
            }
        }
        self.skyline = sky;
        self.smoke(c, g, l, t, cam, ground, ruin);
        // Two depths of town, with haze lying between them.
        if self.towns.as_ref().map(|t| t.0 != g.district).unwrap_or(true) {
            self.towns = Some((g.district, [Self::bake(g.district, 0.72, 11), Self::bake(g.district, 1.05, 23)]));
        }
        let (far, near) = if g.district == District::Moor { ((0x86a090, 0x7c5460, 0x0c1420), (0x64805e, 0x5a4048, 0x0a1016)) } else { ((0x7c97b0, 0x7c4c66, 0x0c1122), (0x5b7188, 0x523a56, 0x0a0d18)) };
        self.town(c, g, l, 0, 0.14, 0.72, mix(by_hour(l, far.0, far.1, far.2), low, 0.22), low, ground - 26, 0.45);
        self.beams(c, g, l, t, cam, ground);
        self.town(c, g, l, 1, 0.32, 1.05, by_hour(l, near.0, near.1, near.2), low, ground - 4, 0.34);
    }

    fn lights_in_the_sky(&self, c: &mut Canvas, g: &Game, l: &Look, t: f32, hor: f32, wet: f32) {
        if l.night > 0.3 {
            for i in 0..190 {
                let h = hash2(i, 7, 99);
                let x = ((h % 2000) as f32 - g.cam.x * 0.01).rem_euclid(c.w as f32) as i32;
                let y = ((h / 2000) % (hor as u32 * 3 / 4).max(1)) as i32;
                let tw = ((t * 2.0 + i as f32).sin() * 0.3 + 0.7) * l.night * (1.0 - wet * 0.9);
                c.blend(x, y, if h % 5 == 0 { 0xffe4c0 } else { 0xdfe8ff }, tw * (0.35 + (h % 7) as f32 * 0.09));
            }
        }
        // The sun, along its arc; huge and low at dusk.
        let day = (g.hour - 5.5) / 14.0;
        if (0.0..1.0).contains(&day) && l.night < 1.0 {
            let sx = c.w as f32 * (0.06 + 0.88 * day);
            let sy = hor - (day * std::f32::consts::PI).sin() * (hor - 34.0) - 4.0;
            let r = 9.0 + 9.0 * l.dusk;
            let a = (1.0 - l.night) * (1.0 - wet * 0.85);
            self.orb(c, vec2(sx, sy), r, by_hour(l, 0xfffbe8, 0xffd890, 0xffd890), by_hour(l, 0xfff0c0, 0xff8a48, 0xff8a48), 60.0 + 70.0 * l.dusk, a);
        }
        if l.night > 0.05 {
            let m = vec2(c.w as f32 - 120.0 - g.cam.x * 0.004 % 60.0, 56.0);
            let a = l.night * (1.0 - wet * 0.8);
            self.orb(c, m, 11.0, 0xe9e8da, 0x8fa4d8, 46.0, a);
            // Seas on it.
            for (dx, dy, r) in [(-3.0, -2.0, 3.2), (3.5, 2.5, 2.4), (1.0, -5.5, 1.6), (-4.5, 4.0, 1.7)] {
                c_disc(c, m + vec2(dx, dy), r, 0xbdbcb4, a * 0.7);
            }
        }
    }

    fn orb(&self, c: &mut Canvas, at: Vec2, r: f32, core: u32, halo: u32, reach: f32, a: f32) {
        let ri = reach as i32;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d >= reach {
                    continue;
                }
                let (x, y) = (at.x as i32 + dx, at.y as i32 + dy);
                if d <= r {
                    c.blend(x, y, core, a);
                } else {
                    let k = 1.0 - (d - r) / (reach - r);
                    // Stepped, like the sky.
                    let k = (k * k * 7.0 + BAYER[((y & 3) * 4 + (x & 3)) as usize] / 16.0).floor() / 7.0;
                    c.blend(x, y, halo, a * k * 0.55);
                }
            }
        }
    }

    /// Two decks of cloud: lit on top, shaded beneath, thicker in the rain.
    fn clouds(&self, c: &mut Canvas, l: &Look, t: f32, cam: f32, wet: f32, hor: f32) {
        let hi = mix(by_hour(l, 0xffffff, 0xffd0a0, 0x2a3350), by_hour(l, 0xb4bcc6, 0x8a7078, 0x1a1e2c), wet);
        let body = mix(by_hour(l, 0xdde8f2, 0xdc8a78, 0x1a2138), by_hour(l, 0x8b95a1, 0x5e5060, 0x10131e), wet);
        let lo = mix(by_hour(l, 0xa9c0d6, 0x7c4e70, 0x10162a), by_hour(l, 0x66717e, 0x40384a, 0x0a0c14), wet);
        for (di, (par, wind, cut, scale, alpha, oy)) in [(0.02, 1.6, 150, 2, 0.55, 17), (0.05, 3.4, 146, 1, 0.92, 60)].into_iter().enumerate() {
            let cut = cut - (wet * 34.0) as i32;
            let off = (cam * par + t * wind) as i32;
            let a = (alpha * 256.0f32) as u32;
            let deck = &self.decks[di];
            for y in 0..(hor as i32).min(c.h) {
                // They thin out toward the horizon and right overhead.
                let v = y as f32 / hor;
                let fade = ((1.0 - v) * 2.6).min(1.0) * (0.55 + v).min(1.0);
                let cut = cut + ((1.0 - fade) * 60.0) as i32;
                let ty = ((y * scale + oy) & (TH - 1)) * TW;
                let row = (y * c.w) as usize;
                for (x, p) in c.px[row..row + c.w as usize].iter_mut().enumerate() {
                    let k = deck[(ty + ((x as i32 * scale + off) & (TW - 1))) as usize];
                    let n = (k & 255) as i32;
                    // The edge breaks up into pixels rather than fading.
                    if (n - cut) * 16 <= BAYER[((y & 3) * 4 + (x as i32 & 3)) as usize] as i32 * 9 || n <= cut {
                        continue;
                    }
                    // Lit where there's less of it above.
                    let (above, below) = ((k >> 8 & 255) as i32, (k >> 16 & 255) as i32);
                    let col = if above < cut { hi } else if below < cut + 4 || above > n + 16 { lo } else { body };
                    *p = mixi(*p, col, a);
                }
            }
        }
    }

    /// Smoke standing over the town: a column for every star it's got to, bent by the wind.
    fn smoke(&self, c: &mut Canvas, g: &Game, l: &Look, t: f32, cam: f32, ground: i32, ruin: f32) {
        let n = (ruin * 4.0).round() as i32;
        let col = by_hour(l, 0x4a4a50, 0x3a2c3a, 0x14141c);
        for k in 0..n {
            let h = hash2(k, 5, 61);
            let bx = ((h % 900) as f32 - cam * 0.09).rem_euclid(c.w as f32 + 240.0) - 120.0;
            let tall = 150 + (h >> 8) as i32 % 110;
            let base = ground - 44;
            for up in 0..tall {
                let y = base - up;
                if y < 0 || y >= c.h {
                    continue;
                }
                let f = up as f32 / tall as f32;
                let half = 5.0 + 26.0 * f;
                let mx = bx + f * f * 70.0 + (up as f32 * 0.07 - t * 0.5 + k as f32).sin() * 3.0 * f;
                for x in (mx - half) as i32..=(mx + half) as i32 {
                    let e = 1.0 - ((x as f32 - mx) / half).abs();
                    let n = self.cloud_at((x as f32 - mx) as i32 * 3 + k * 211, up * 2 - (t * 22.0) as i32) as f32 / 255.0;
                    let a = (e * 1.6 * (1.0 - f) + n * 0.9 - 0.62).clamp(0.0, 0.8);
                    if a > 0.02 {
                        c.blend(x, y, col, a);
                    }
                }
                // The fire under it.
                if up < 14 {
                    let a = (1.0 - up as f32 / 14.0) * (0.4 + 0.2 * (t * 9.0 + k as f32 * 2.0).sin()) * (0.35 + 0.65 * l.night.max(l.dusk));
                    for x in (bx - 12.0) as i32..(bx + 12.0) as i32 {
                        let e = 1.0 - ((x as f32 - bx) / 12.0).abs();
                        c.blend(x, y, 0xff7a30, a * e);
                    }
                }
            }
        }
        let _ = g;
    }

    /// Searchlights over the town once the army's out, at night.
    fn beams(&self, c: &mut Canvas, g: &Game, l: &Look, t: f32, cam: f32, ground: i32) {
        if g.heat.stars < 3 || l.night < 0.4 || !g.flashes {
            return;
        }
        for k in 0..(g.heat.stars as i32 - 1) {
            let bx = ((k * 233 + 70) as f32 - cam * 0.2).rem_euclid(c.w as f32 + 80.0) - 40.0;
            let a = -std::f32::consts::FRAC_PI_2 + (t * (0.25 + k as f32 * 0.06) + k as f32 * 1.7).sin() * 0.55;
            let d = Vec2::from_angle(a);
            for s in 0..230 {
                let half = 1.5 + s as f32 * 0.055;
                let m = vec2(bx, ground as f32 - 60.0) + d * s as f32;
                let fade = (1.0 - s as f32 / 230.0) * 0.16 * l.night;
                for w in -(half as i32)..=half as i32 {
                    c.blend(m.x as i32 + w, m.y as i32, 0xc8d8ff, fade);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn town(&self, c: &mut Canvas, g: &Game, l: &Look, which: usize, par: f32, scale: f32, col: u32, haze: u32, foot: i32, fog: f32) {
        let Some((_, towns)) = &self.towns else { return };
        let tw = &towns[which];
        let off = ((g.cam.x * par) as i32).rem_euclid(tw.w);
        let bright = (0.62 - 0.22 * par) * l.night;
        let glass = mix(col, haze, 0.28);
        let leaf = mix(mul(col, 0.9), by_hour(l, 0x4a6a58, 0x3a3040, 0x080c12), 0.35);
        let lit = l.night > 0.15;
        let (leaf, roof) = if g.district == District::Moor { (mul(col, 0.8), mix(col, by_hour(l, 0x806a88, 0x5c3850, 0x0e0c18), 0.5)) } else { (leaf, mul(col, 0.86)) };
        let white = by_hour(l, 0xf4f8fc, 0xe0c0bc, 0x38435e);
        let (roof, leaf) = if l.snow { (mix(roof, white, 0.8), mix(leaf, white, 0.6)) } else { (roof, leaf) };
        let base = [col, roof, leaf, glass, if lit { mix(col, 0xc89850, bright) } else { glass }, if lit { mix(col, 0xd8c090, bright) } else { glass }];
        // The street covers whatever's below it (but not when you're up in the air over the sea).
        for y in (foot - tw.h + 1).max(0)..c.h.min(foot + 30) {
            let up = (foot - y).max(0);
            // Haze rises off the ground: one palette a row.
            let f = fog * (1.0 - (foot - y) as f32 / (90.0 * scale)).clamp(0.0, 1.0);
            let pal: [u32; CLASSES * SHADES + 1] = std::array::from_fn(|i| {
                let i = i.saturating_sub(1);
                let (k, sh) = (i % CLASSES, i / CLASSES);
                if lit && k >= 4 { base[k] } else { mix(mul(base[k], if g.district == District::Moor { 0.88 + sh as f32 * 0.07 } else { 0.94 + sh as f32 * 0.035 }), haze, f) }
            });
            let src = (up * tw.w) as usize;
            let row = (y * c.w) as usize;
            let mut u = off as usize;
            for p in c.px[row..row + c.w as usize].iter_mut() {
                let k = tw.px[src + u];
                if k != 0 {
                    *p = pal[k as usize];
                }
                u += 1;
                if u == tw.w as usize {
                    u = 0;
                }
            }
        }
    }
}

fn c_disc(c: &mut Canvas, at: Vec2, r: f32, col: u32, a: f32) {
    let ri = r.ceil() as i32;
    for dy in -ri..=ri {
        for dx in -ri..=ri {
            if (dx * dx + dy * dy) as f32 <= r * r {
                c.blend(at.x as i32 + dx, at.y as i32 + dy, col, a);
            }
        }
    }
}
