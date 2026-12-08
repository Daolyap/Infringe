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

/// What the hour and the weather do to the picture.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub night: f32,
    pub dusk: f32,
    pub rain: f32,
    /// Seconds (rain and sirens move with it).
    pub t: f32,
    /// Hour of the night lights go out in some rooms (0..24).
    pub hour: f32,
    /// How dark night gets in the street (Settings, 0.3..1).
    pub dark: f32,
}

impl Look {
    pub fn of(sky: &crate::sim::sky::Sky, t: f32) -> Look {
        Look { night: sky.night(), dusk: sky.dusk(), rain: sky.rain, t, hour: sky.hour, dark: 0.75 }
    }
    pub fn day() -> Look {
        Look { night: 0.0, dusk: 0.0, rain: 0.0, t: 0.0, hour: 16.0, dark: 0.75 }
    }
}

/// Sky colour at screen row `y` of `h`: day, a sunset glow, night, overcast.
fn sky(y: usize, h: usize, look: &Look) -> [f32; 3] {
    let t = y as f32 / h as f32;
    let k = t.powf(1.4);
    let grad = |top: [f32; 3], low: [f32; 3]| [top[0] + (low[0] - top[0]) * k, top[1] + (low[1] - top[1]) * k, top[2] + (low[2] - top[2]) * k];
    let day = grad([58.0, 92.0, 150.0], [214.0, 176.0, 140.0]);
    let dusk = grad([52.0, 48.0, 104.0], [246.0, 128.0, 74.0]);
    let night = grad([6.0, 8.0, 22.0], [30.0, 34.0, 60.0]);
    let mut c = mix(day, dusk, look.dusk * 0.85);
    c = mix(c, night, look.night);
    // Overcast: a flat grey that darkens with the night.
    let grey = mix([124.0, 128.0, 136.0], [22.0, 24.0, 32.0], look.night);
    mix(c, grey, look.rain * 0.75)
}

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

/// Stars and the moon on a clear night (fixed to the screen: they're far).
fn stars(c: [f32; 3], sx: usize, sy: usize, view: &View, look: &Look) -> [f32; 3] {
    let k = (look.night - 0.3).max(0.0) / 0.7 * (1.0 - look.rain);
    if k <= 0.0 {
        return c;
    }
    let (mx, my) = (view.w as f32 * 0.8, view.h as f32 * 0.16);
    let d = ((sx as f32 - mx).powi(2) + (sy as f32 - my).powi(2)).sqrt();
    if d < 9.0 {
        // A gibbous moon: a darker bite on one side, a few maria.
        let bite = ((sx as f32 - mx - 5.0).powi(2) + (sy as f32 - my + 2.0).powi(2)).sqrt() < 7.0;
        let mare = hash2(sx as i32 / 3, sy as i32 / 3, 41) % 5 == 0;
        let m = if bite { [70.0, 74.0, 96.0] } else if mare { [186.0, 186.0, 172.0] } else { [232.0, 230.0, 212.0] };
        return mix(c, m, k);
    }
    if d < 22.0 {
        return mix(c, [120.0, 124.0, 150.0], k * (1.0 - d / 22.0) * 0.35);
    }
    let h = hash2(sx as i32, sy as i32, 77);
    if h % 700 == 0 && (sy as f32) < view.h as f32 * 0.7 {
        let tw = 0.6 + 0.4 * ((look.t * 3.0 + (h % 13) as f32).sin());
        return mix(c, [255.0, 250.0, 230.0], k * tw);
    }
    c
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
fn skyline(wx: f32, sy: usize, h: usize, ground_screen: f32, look: &Look) -> Option<[f32; 3]> {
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
            let every = if look.night > 0.5 { 5 } else { 7 };
            let win = lx % 8 > 4 && ly % 10 > 5 && hash2(px / 8, ly / 10, layer) % every == 0;
            // Far away: dim lights through haze, so the street in front reads first.
            let far = if layer == 0 { 0.55 } else { 0.72 };
            let lit = mix([200.0, 180.0, 120.0], [150.0 * far, 122.0 * far, 84.0 * far], look.night);
            let dark = mix(mix(col, [150.0, 112.0, 120.0], look.dusk * 0.3), [col[0] * 0.2, col[1] * 0.22, col[2] * 0.32], look.night);
            let dark = mix(dark, [dark[0] * 0.8 + 20.0, dark[1] * 0.8 + 22.0, dark[2] * 0.8 + 26.0], look.rain * 0.6);
            return Some(if win { lit } else { dark });
        }
        let _ = h;
    }
    None
}

pub fn render(world: &World, view: &View, ground: i32, look: &Look, out: &mut [u8]) {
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
        let skyc = sky(sy, view.h, look);
        let wy = oy + sy as i32;
        for sx in 0..view.w {
            let wx = ox + sx as i32;
            let o = (sy * view.w + sx) * 4;
            let mut c;
            if !world.inside(wx, wy) {
                c = if wy >= ground { [30.0, 26.0, 24.0] } else { stars(skyc, sx, sy, view, look) };
            } else {
                let i = world.idx(wx as usize, wy as usize);
                let m = world.mat[i] as usize;
                let mat = Mat::from_u8(m as u8);
                let kind = mat.kind();
                // What's behind.
                let back = {
                    let b = world.bg[i];
                    if b == bg::SKY || b == bg::WINDOW {
                        let s = skyline(wx as f32, sy, view.h, ground_screen, look).unwrap_or_else(|| stars(skyc, sx, sy, view, look));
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
                    // Lamps are off by day: frosted glass.
                    if mat == Mat::Lamp && look.night < 0.35 && look.rain < 0.6 {
                        c = [196.0, 192.0, 176.0];
                    }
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
            // Subtle emissive light bleed for glowing materials (Fire, Soul, Isotope).
            if world.inside(wx, wy) {
                let m = world.mat[world.idx(wx as usize, wy as usize)];
                if m != 0 && Mat::from_u8(m).props().glow && sx > 0 && sy > 0 {
                    let gc = Mat::from_u8(m).props().rgb;
                    for prev_o in [o - 4, o - view.w * 4] {
                        out[prev_o] = (out[prev_o] as u16 + gc[0] as u16 / 9).min(255) as u8;
                        out[prev_o + 1] = (out[prev_o + 1] as u16 + gc[1] as u16 / 9).min(255) as u8;
                        out[prev_o + 2] = (out[prev_o + 2] as u16 + gc[2] as u16 / 9).min(255) as u8;
                    }
                }
            }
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

fn rect(out: &mut [u8], view: &View, x0: i32, y0: i32, x1: i32, y1: i32, c: [u8; 3]) {
    let ox = view.x.floor() as i32;
    let oy = view.y.floor() as i32;
    for y in y0.max(oy)..y1.min(oy + view.h as i32) {
        for x in x0.max(ox)..x1.min(ox + view.w as i32) {
            let o = (((y - oy) as usize) * view.w + (x - ox) as usize) * 4;
            out[o] = c[0];
            out[o + 1] = c[1];
            out[o + 2] = c[2];
        }
    }
}

/// A figure's silhouette on screen (pixels a draw changed in a box), so a
/// dark outline and a pale rim can be laid round it after the lighting.
struct Sil {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    m: Vec<bool>,
    snap: Vec<u8>,
}

impl Sil {
    /// Remember the box (screen pixels round a world point) before drawing.
    fn before(out: &[u8], view: &View, cx: f32, cy: f32, rx: i32, ry: i32) -> Sil {
        let (ox, oy) = (view.x.floor() as i32, view.y.floor() as i32);
        let x0 = (cx as i32 - rx - ox).max(0);
        let y0 = (cy as i32 - ry - oy).max(0);
        let x1 = (cx as i32 + rx - ox).min(view.w as i32);
        let y1 = (cy as i32 + ry - oy).min(view.h as i32);
        let (w, h) = ((x1 - x0).max(0), (y1 - y0).max(0));
        let mut snap = Vec::with_capacity((w * h * 3) as usize);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let o = (y as usize * view.w + x as usize) * 4;
                snap.extend_from_slice(&out[o..o + 3]);
            }
        }
        Sil { x0, y0, w, h, m: Vec::new(), snap }
    }

    /// What the draw changed is the figure.
    fn after(&mut self, out: &[u8], view: &View) {
        self.m = vec![false; (self.w * self.h) as usize];
        for y in 0..self.h {
            for x in 0..self.w {
                let o = ((self.y0 + y) as usize * view.w + (self.x0 + x) as usize) * 4;
                let i = (y * self.w + x) as usize;
                self.m[i] = out[o..o + 3] != self.snap[i * 3..i * 3 + 3];
            }
        }
    }

    fn at(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h && self.m[(y * self.w + x) as usize]
    }

    /// A 1 px near-black outline outside, and a pale rim on the edge pixels
    /// that face up and back (`back` = -facing), so the figure reads on any
    /// wall, by day or night.
    fn edge(&self, out: &mut [u8], view: &View, back: i32, rim: [u8; 3], rim_a: f32) {
        if self.m.is_empty() {
            return;
        }
        for y in 0..self.h {
            for x in 0..self.w {
                let o = ((self.y0 + y) as usize * view.w + (self.x0 + x) as usize) * 4;
                if self.at(x, y) {
                    let lit = !self.at(x, y - 1) || !self.at(x + back, y);
                    if lit {
                        for c in 0..3 {
                            out[o + c] = (out[o + c] as f32 + (rim[c] as f32 - out[o + c] as f32) * rim_a) as u8;
                        }
                    }
                } else if self.at(x - 1, y) || self.at(x + 1, y) || self.at(x, y - 1) || self.at(x, y + 1) {
                    for c in 0..3 {
                        out[o + c] = (out[o + c] as f32 * 0.25 + 6.0) as u8;
                    }
                }
            }
        }
    }
}

/// A filled round blob (pixel centres within r of the point).
fn disc(out: &mut [u8], view: &View, cx: f32, cy: f32, r: f32, c: [u8; 3]) {
    for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
        for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            if dx * dx + dy * dy <= r * r {
                rect(out, view, x, y, x + 1, y + 1, c);
            }
        }
    }
}

/// A thick line of square dots from a to b.
fn limb(out: &mut [u8], view: &View, a: (f32, f32), b: (f32, f32), r: i32, c: [u8; 3]) {
    let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil() as i32).max(1);
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let x = (a.0 + (b.0 - a.0) * t) as i32;
        let y = (a.1 + (b.1 - a.1) * t) as i32;
        rect(out, view, x - r, y - r, x + r + 1, y + r + 1, c);
    }
}

/// A posed figure for the player and rivals (their bodies aren't verlet
/// people): joints placed by their own animation, drawn with `shape`.
struct Fig {
    pelvis: (f32, f32),
    chest: (f32, f32),
    neck: (f32, f32),
    head: (f32, f32),
    near_el: (f32, f32),
    near_hand: (f32, f32),
    far_el: (f32, f32),
    far_hand: (f32, f32),
    near_knee: (f32, f32),
    near_foot: (f32, f32),
    far_knee: (f32, f32),
    far_foot: (f32, f32),
}

/// Parts for a figure's painter.
#[derive(Clone, Copy, PartialEq)]
enum FPart {
    Chest,
    Torso,
    UpperArm,
    Forearm,
    Hand,
    Thigh,
    Shin,
    Foot,
}

/// An elbow or knee: the middle of the limb pushed out by `bend` on the
/// side `side` (a unit vector) so the limb keeps its length-ish look.
fn joint(a: (f32, f32), b: (f32, f32), side: (f32, f32), bend: f32) -> (f32, f32) {
    ((a.0 + b.0) * 0.5 + side.0 * bend, (a.1 + b.1) * 0.5 + side.1 * bend)
}

/// Draw a figure: far limbs, trunk, head (`head` paints head-local pixels:
/// (up, toward the face) in 46-cell person units, None = not part of it),
/// near leg, near arm. `g` scales girth, `k` scales size.
fn draw_fig(out: &mut [u8], view: &View, fg: &Fig, f: f32, k: f32, g: f32, paint: &dyn Fn(FPart, f32, bool) -> [u8; 3], head: &dyn Fn(f32, f32) -> Option<[u8; 3]>) {
    let front = (if f >= 0.0 { 1.0 } else { -1.0 }, 0.0);
    let kg = k * g;
    let sc = |p: &[(f32, f32, f32)], m: f32| -> Vec<(f32, f32, f32)> { p.iter().map(|&(t, a, b)| (t, a * m, b * m)).collect() };
    let arm = |out: &mut [u8], sh: (f32, f32), el: (f32, f32), hand: (f32, f32), far: bool| {
        shape(out, view, sh, el, front, &sc(&[(0.0, 2.1, 2.1), (0.2, 1.9, 1.9), (1.0, 1.3, 1.35)], kg), &|t| paint(FPart::UpperArm, t, far));
        shape(out, view, el, hand, front, &sc(&[(0.0, 1.35, 1.4), (0.35, 1.35, 1.3), (1.0, 0.95, 0.95)], kg), &|t| paint(FPart::Forearm, t, far));
        let (dx, dy) = (hand.0 - el.0, hand.1 - el.1);
        let l = (dx * dx + dy * dy).sqrt().max(0.01);
        let tip = (hand.0 + dx / l * 1.8 * k, hand.1 + dy / l * 1.8 * k);
        shape(out, view, hand, tip, front, &sc(&[(0.0, 1.15, 1.25), (1.0, 1.0, 0.8)], kg), &|t| paint(FPart::Hand, t, far));
    };
    let leg = |out: &mut [u8], knee: (f32, f32), foot: (f32, f32), far: bool| {
        shape(out, view, fg.pelvis, knee, front, &sc(&[(0.0, 2.8, 2.7), (0.3, 2.6, 2.3), (1.0, 1.6, 1.5)], kg), &|t| paint(FPart::Thigh, t, far));
        shape(out, view, knee, foot, front, &sc(&[(0.0, 1.5, 1.5), (0.3, 1.3, 2.0), (0.8, 1.05, 1.1), (1.0, 1.0, 1.0)], kg), &|t| paint(FPart::Shin, t, far));
        let (dx, dy) = (foot.0 - knee.0, foot.1 - knee.1);
        let l = (dx * dx + dy * dy).sqrt().max(0.01);
        let up = (-dx / l, -dy / l);
        let fw = if up.0 * front.1 - up.1 * front.0 >= 0.0 { (up.1, -up.0) } else { (-up.1, up.0) };
        let heel = (foot.0 - fw.0 * 1.2 * k - up.0 * 0.4, foot.1 - fw.1 * 1.2 * k - up.1 * 0.4);
        let toe = (foot.0 + fw.0 * 3.8 * k - up.0 * 0.4, foot.1 + fw.1 * 3.8 * k - up.1 * 0.4);
        shape(out, view, heel, toe, up, &sc(&[(0.0, 1.5, 0.7), (0.7, 1.3, 0.7), (1.0, 0.8, 0.5)], k), &|t| paint(FPart::Foot, t, far));
    };
    arm(out, fg.neck, fg.far_el, fg.far_hand, true);
    leg(out, fg.far_knee, fg.far_foot, true);
    shape(out, view, fg.neck, fg.chest, front, &sc(&[(0.0, 2.0, 2.6), (0.4, 3.5, 3.3), (1.0, 4.1, 3.2)], kg), &|t| paint(FPart::Chest, t, false));
    let (dx, dy) = (fg.pelvis.0 - fg.chest.0, fg.pelvis.1 - fg.chest.1);
    let seat = (fg.pelvis.0 + dx * 0.22, fg.pelvis.1 + dy * 0.22);
    shape(out, view, fg.chest, seat, front, &sc(&[(0.0, 4.1, 3.2), (0.45, 3.1, 2.8), (0.68, 3.0, 2.9), (0.82, 3.2, 3.6), (1.0, 2.7, 3.0)], kg), &|t| paint(FPart::Torso, t, false));
    // The head, turned with the neck.
    let (hd, nk) = (fg.head, fg.neck);
    let (dx, dy) = (hd.0 - nk.0, hd.1 - nk.1);
    let l = (dx * dx + dy * dy).sqrt().max(0.01);
    let up = (dx / l, dy / l);
    let fw = if up.0 * front.1 - up.1 * front.0 <= 0.0 { (-up.1, up.0) } else { (up.1, -up.0) };
    let reach = 8.0 * k;
    for y in (hd.1 - reach) as i32..=(hd.1 + reach) as i32 {
        for x in (hd.0 - reach) as i32..=(hd.0 + reach) as i32 {
            let (vx, vy) = (x as f32 + 0.5 - hd.0, y as f32 + 0.5 - hd.1);
            let hh = (vx * up.0 + vy * up.1) / k;
            let dd = (vx * fw.0 + vy * fw.1) / k;
            let neck = hh < -1.2 && hh > -l / k - 1.0 && dd > -1.9 * g && dd < 1.2 * g;
            if let Some(c) = head(hh, dd) {
                rect(out, view, x, y, x + 1, y + 1, c);
            } else if neck {
                rect(out, view, x, y, x + 1, y + 1, shade(paint(FPart::Chest, 0.0, false), 0.85));
            }
        }
    }
    leg(out, fg.near_knee, fg.near_foot, false);
    arm(out, fg.neck, fg.near_el, fg.near_hand, false);
}

/// The head of a person in 46-cell units: skull, face, nose (shared by the
/// rivals' human faces). Returns which region the pixel is in.
fn head_regions(hh: f32, dd: f32) -> (bool, bool, bool) {
    let skull = ((hh - 1.0) / 3.4).powi(2) + ((dd + 0.2) / 3.2).powi(2) <= 1.0;
    let face = hh > -2.9 && hh < 1.4 && dd > -0.5 && dd < 3.1 - (-hh - 1.0).max(0.0) * 0.9;
    let nose = hh > -0.6 && hh < 0.7 && dd >= 3.0 && dd < 3.0 + 0.9 - (hh + 0.6) * 0.5;
    (skull, face, nose)
}

/// You: a tall humanoid in living biomechanical armour, plates like woven
/// chitin, a faceless head with a teal slit where eyes would be.
/// Your height scale: down to 0.8 on a hard landing, up to 1.05 rising fast.
fn squash(p: &crate::sim::player::Player) -> f32 {
    let land = p.land_k * (p.land_k * 3.0).min(1.0);
    let rise = if p.on_ground || p.flying { 0.0 } else { (-p.vy / 700.0).clamp(0.0, 1.0) };
    1.0 - 0.2 * land + 0.05 * rise
}

/// The eye slit's glow, thrown a few pixels the way you aim (it reads at
/// night, after the lighting).
fn draw_visor(p: &crate::sim::player::Player, view: &View, out: &mut [u8], t: f32) {
    let f = if p.facing >= 0.0 { 1.0 } else { -1.0 };
    let k = 1.1;
    let walking = p.on_ground && p.vx.abs() > 20.0;
    let bob = if walking { -((t * 12.0).cos().abs()) * 1.2 } else { 0.0 };
    let lean = if p.flying { f * 4.0 } else if walking { f * (p.vx.abs() / 200.0).min(1.0) * 2.5 } else { 0.0 };
    let hx = p.x + lean * 1.1 + f * 0.3 + p.aim.0.abs() * f * 0.6;
    let hy = p.y - 43.5 * k * squash(p) + bob + p.aim.1 * 1.6;
    let eye = (hx + f * 2.2 * k, hy - 0.6 * k);
    // Aim on the facing side only (you turn to face behind you).
    let a = if p.aim.0 * f >= -0.2 { p.aim } else { (f, 0.0) };
    for i in 0..6 {
        let d = i as f32 * 1.3;
        let al = 0.85 * (1.0 - i as f32 / 6.0);
        blend(out, view, (eye.0 + a.0 * d) as i32, (eye.1 + a.1 * d) as i32, [120, 255, 230], al);
    }
}

/// You: the human form while disguised, yourself otherwise; a change
/// flickers between the two behind teal scan lines.
fn draw_you(g: &crate::sim::game::Game, view: &View, out: &mut [u8], t: f32) {
    let human = if g.shimmer_t > 0.0 { ((t * 24.0) as i32 % 2 == 0) == g.disguised } else { g.disguised };
    if human {
        draw_person(&g.mask, view, out);
        // Only you can tell: a teal eye (the mask's `thrall` mark) and a
        // small mark overhead.
        let h = g.mask.pts[crate::sim::people::HEAD];
        let (mx, my) = (h.x as i32, h.y as i32 - 9);
        for (dx, dy) in [(-2, 0), (-1, 1), (0, 2), (1, 1), (2, 0)] {
            blend(out, view, mx + dx, my + dy, [90, 255, 220], 0.75);
        }
    } else {
        draw_player(&g.player, view, out, t);
    }
    if g.shimmer_t > 0.0 {
        let (x, y) = (g.player.x as i32, g.player.y as i32);
        let k = g.shimmer_t / 0.5;
        let mut row = y - 50 + ((t * 90.0) as i32 % 4);
        while row < y + 1 {
            for cx in x - 9..=x + 9 {
                blend(out, view, cx, row, [90, 255, 220], 0.55 * k);
            }
            row += 4;
        }
    }
}

pub fn draw_player(p: &crate::sim::player::Player, view: &View, out: &mut [u8], t: f32) {
    let (x, y) = (p.x, p.y);
    let f = if p.facing >= 0.0 { 1.0 } else { -1.0 };
    // A touch bigger than anyone on the street.
    let k = 1.1;
    let walking = p.on_ground && p.vx.abs() > 20.0;
    let ph = t * 12.0;
    let stride = if walking { ph.sin() * 7.0 } else if p.flying { 0.0 } else { 2.0 };
    let lean = if p.flying { f * 4.0 } else if walking { f * (p.vx.abs() / 200.0).min(1.0) * 2.5 } else { 0.0 };
    let bob = if walking { -(ph.cos().abs()) * 1.2 } else { 0.0 };
    // Squash on a hard landing, a slight stretch rising fast (about the feet).
    let sq = squash(p);
    let pelvis = (x, y - 22.0 * k * sq + bob);
    let chest = (x + lean * 0.6, y - 33.5 * k * sq + bob);
    let neck = (x + lean, y - 39.5 * k * sq + bob);
    // The head turns to what you aim at (a nod up or down, a lean in).
    let head = (x + lean * 1.1 + f * 0.3 + p.aim.0.abs() * f * 0.6, y - 43.5 * k * sq + bob + p.aim.1 * 1.6);
    // Legs: a stride on the ground, trailing in flight.
    let (nf, ff) = if p.flying {
        ((x - f * 5.0, y - 3.0), (x - f * 8.0, y - 5.0))
    } else {
        ((x + f * stride, y - (ph.sin().max(0.0) * 3.0 * walking as i32 as f32)), (x - f * stride, y - ((-ph.sin()).max(0.0) * 3.0 * walking as i32 as f32)))
    };
    let knee = |foot: (f32, f32)| ((pelvis.0 + foot.0) * 0.5 + f * 2.6, (pelvis.1 + foot.1) * 0.5);
    // Arms: the punching one out along the aim, the other swinging.
    let out_k = if p.punch_t < 0.12 { 1.0 } else if p.charge > 0.05 { -0.4 } else { 0.0 };
    let reach = 15.0;
    let near_hand = if out_k != 0.0 {
        (neck.0 + p.aim.0 * reach * out_k, neck.1 + 1.0 + p.aim.1 * reach * out_k)
    } else {
        (neck.0 + f * (2.0 - stride * 0.5), neck.1 + 15.0)
    };
    let far_hand = (neck.0 + f * (1.0 + stride * 0.5), neck.1 + 15.0);
    let side = (-f * 0.6, 0.8);
    let bend_n = if out_k > 0.0 { 0.6 } else { 1.6 };
    let fg = Fig {
        pelvis,
        chest,
        neck,
        head,
        near_el: joint(neck, near_hand, side, bend_n),
        near_hand,
        far_el: joint(neck, far_hand, side, 1.6),
        far_hand,
        near_knee: knee(nf),
        near_foot: nf,
        far_knee: knee(ff),
        far_foot: ff,
    };
    let base = [54, 58, 76];
    let plate = [96, 102, 130];
    let seam = [18, 20, 26];
    let glow = [90, 255, 220];
    let pulse = 0.5 + 0.5 * (t * 2.4).sin();
    let paint = |part: FPart, tt: f32, far: bool| -> [u8; 3] {
        // Overlapping plates: a light leading edge, a dark seam behind it.
        let n = match part {
            FPart::Chest => 3.0,
            FPart::Torso => 5.0,
            FPart::UpperArm | FPart::Thigh => 3.0,
            FPart::Forearm | FPart::Shin => 4.0,
            _ => 1.0,
        };
        let band = (tt * n).fract();
        let mut c = if band < 0.14 {
            seam
        } else if band < 0.32 {
            plate
        } else {
            base
        };
        // A faint living glow in the joints' seams.
        if band < 0.14 && matches!(part, FPart::Torso) && (tt * n) as i32 % 2 == 1 {
            c = [(seam[0] as f32 + (glow[0] - seam[0]) as f32 * 0.25 * pulse) as u8, (seam[1] as f32 + (glow[1] as f32 - seam[1] as f32) * 0.25 * pulse) as u8, (seam[2] as f32 + (glow[2] as f32 - seam[2] as f32) * 0.25 * pulse) as u8];
        }
        if part == FPart::Hand {
            c = [30, 32, 40];
        }
        // Near limbs lighter than the trunk, far limbs well back: you can
        // tell which arm and leg is which.
        let limb = matches!(part, FPart::UpperArm | FPart::Forearm | FPart::Thigh | FPart::Shin | FPart::Foot | FPart::Hand);
        if far {
            shade(c, 0.5)
        } else if limb {
            shade(c, 1.3)
        } else {
            c
        }
    };
    let headp = |hh: f32, dd: f32| -> Option<[u8; 3]> {
        // A smooth elongated skull swept back into a crest; no face.
        let skull = ((hh - 0.8) / 3.9).powi(2) + ((dd + 0.4) / 3.1).powi(2) <= 1.0;
        let crest = hh > 0.5 && hh < 3.4 && dd < -1.5 && dd > -4.6 + (hh - 0.5) * 0.25;
        let jaw = hh > -2.8 && hh < 0.5 && dd > -1.0 && dd < 2.6 - (-hh - 0.8).max(0.0) * 0.8;
        if !(skull || crest || jaw) {
            return None;
        }
        let mut c = if crest && !skull { plate } else { base };
        if skull && hh > 3.2 {
            c = plate;
        }
        if (dd + 0.4 + hh * 0.3).abs() < 0.35 && hh > -2.0 {
            c = seam;
        }
        // The eye slit.
        if hh > 0.2 && hh < 1.1 && dd > 0.8 && dd < 3.0 {
            c = glow;
        }
        Some(c)
    };
    draw_fig(out, view, &fg, f, k, 1.2, &paint, &headp);
    // A charged haymaker glows.
    if p.charge >= p.t.haymaker_s {
        disc(out, view, near_hand.0, near_hand.1, 3.2, [120, 255, 230]);
    }
}

fn shade(c: [u8; 3], k: f32) -> [u8; 3] {
    [(c[0] as f32 * k).min(255.0) as u8, (c[1] as f32 * k).min(255.0) as u8, (c[2] as f32 * k).min(255.0) as u8]
}

fn bloody(c: [u8; 3], soak: f32) -> [u8; 3] {
    let b = [110.0, 10.0, 14.0];
    [
        (c[0] as f32 + (b[0] - c[0] as f32) * soak) as u8,
        (c[1] as f32 + (b[1] - c[1] as f32) * soak) as u8,
        (c[2] as f32 + (b[2] - c[2] as f32) * soak) as u8,
    ]
}

/// A shaped piece of a body along a bone from `a` to `b`: a capsule whose
/// half-thickness toward the front (`front`, a unit vector) and the back
/// follow `prof` (keys of (t, front, back) along the bone, t 0..1). The back
/// rim is shaded so the shape reads round. `fill` picks the colour by t.
fn shape(out: &mut [u8], view: &View, a: (f32, f32), b: (f32, f32), front: (f32, f32), prof: &[(f32, f32, f32)], fill: &dyn Fn(f32) -> [u8; 3]) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt().max(0.01);
    let u = (dx / len, dy / len);
    // Front is perpendicular to the bone on the body's front side.
    let side = u.0 * front.1 - u.1 * front.0;
    let n = if side >= 0.0 { (-u.1, u.0) } else { (u.1, -u.0) };
    let at = |t: f32| -> (f32, f32) {
        let t = t.clamp(0.0, 1.0);
        let mut k = 0;
        while k + 2 < prof.len() && prof[k + 1].0 < t {
            k += 1;
        }
        let (p0, p1) = (prof[k], prof[(k + 1).min(prof.len() - 1)]);
        let w = if p1.0 > p0.0 { ((t - p0.0) / (p1.0 - p0.0)).clamp(0.0, 1.0) } else { 0.0 };
        (p0.1 + (p1.1 - p0.1) * w, p0.2 + (p1.2 - p0.2) * w)
    };
    let pad = prof.iter().map(|p| p.1.max(p.2)).fold(0.0f32, f32::max) + 1.0;
    let (x0, x1) = ((a.0.min(b.0) - pad).floor() as i32, (a.0.max(b.0) + pad).ceil() as i32);
    let (y0, y1) = ((a.1.min(b.1) - pad).floor() as i32, (a.1.max(b.1) + pad).ceil() as i32);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (vx, vy) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
            let along = vx * u.0 + vy * u.1;
            let across = vx * n.0 + vy * n.1;
            let t = along / len;
            let (rf, rb) = at(t);
            let r = if across >= 0.0 { rf } else { rb };
            let over = if along < 0.0 { -along } else if along > len { along - len } else { 0.0 };
            let dist = (over * over + across * across).sqrt();
            if dist > r {
                continue;
            }
            let mut c = fill(t);
            if across < 0.0 && dist > r - 1.0 {
                c = shade(c, 0.78);
            } else if across > 0.0 && dist > r - 1.0 && over == 0.0 {
                c = shade(c, 1.08);
            }
            rect(out, view, x, y, x + 1, y + 1, c);
        }
    }
}

/// The body of a person, back to front: far limbs, trunk, head, near limbs.
fn draw_body(p: &crate::sim::people::Person, view: &View, out: &mut [u8], colour: &dyn Fn(crate::sim::people::Part) -> [u8; 3], far: &dyn Fn(usize) -> bool) {
    use crate::sim::people::*;
    let look = &p.look;
    let f = if p.facing >= 0.0 { 1.0 } else { -1.0 };
    let front = (f, 0.0);
    // Cosmetic variety from the id: hairstyle and sleeves.
    let h = (p.id.wrapping_mul(2654435761) >> 16) as u32;
    let hair_style = h % 4; // 0 short, 1 long, 2 cropped, 3 swept
    let uniform = matches!(p.role, Role::Police | Role::Swat | Role::Army);
    let long_sleeves = uniform || (h >> 3) % 3 == 0;
    let pt = |i: usize| (p.pts[i].x, p.pts[i].y);
    let col = |i: usize, c: [u8; 3]| -> [u8; 3] {
        let c = afflicted(c, p, i);
        if far(i) {
            shade(c, 0.72)
        } else {
            c
        }
    };
    let shirt = colour(Part::Torso);
    let trousers = colour(Part::Thigh);
    let skin = look.skin;
    let limb_at = |out: &mut [u8], i: usize| {
        if p.gone[i] {
            return;
        }
        let (a, b) = p.ends[i];
        let (pa, pb) = ((p.pts[a].x, p.pts[a].y), (p.pts[b].x, p.pts[b].y));
        match BONES[i].2 {
            Part::UpperArm => {
                let c = col(i, shirt);
                shape(out, view, pa, pb, front, &[(0.0, 1.9, 1.9), (0.2, 1.7, 1.7), (1.0, 1.15, 1.2)], &|_| c);
            }
            Part::Forearm => {
                let (sl, sk) = (col(i, shirt), col(i, skin));
                let cuff = if long_sleeves { 0.85 } else { -1.0 };
                shape(out, view, pa, pb, front, &[(0.0, 1.2, 1.25), (0.35, 1.2, 1.15), (1.0, 0.8, 0.8)], &|t| if t < cuff { sl } else { sk });
                // The hand, a little wider than the wrist, past it.
                let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
                let l = (dx * dx + dy * dy).sqrt().max(0.01);
                let tip = (pb.0 + dx / l * 1.6, pb.1 + dy / l * 1.6);
                shape(out, view, pb, tip, front, &[(0.0, 1.0, 1.1), (1.0, 0.9, 0.7)], &|_| sk);
            }
            Part::Thigh => {
                let c = col(i, trousers);
                shape(out, view, pa, pb, front, &[(0.0, 2.7, 2.6), (0.3, 2.5, 2.2), (1.0, 1.5, 1.45)], &|_| c);
            }
            Part::Shin => {
                let c = col(i, trousers);
                shape(out, view, pa, pb, front, &[(0.0, 1.35, 1.4), (0.3, 1.2, 1.9), (0.8, 0.95, 1.05), (1.0, 0.9, 0.9)], &|_| c);
                // The shoe: heel at the ankle, toe forward along the ground line.
                let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
                let l = (dx * dx + dy * dy).sqrt().max(0.01);
                let up = (-dx / l, -dy / l);
                let fw = if up.0 * front.1 - up.1 * front.0 >= 0.0 { (up.1, -up.0) } else { (-up.1, up.0) };
                let heel = (pb.0 - fw.0 * 1.0 - up.0 * 0.4, pb.1 - fw.1 * 1.0 - up.1 * 0.4);
                let toe = (pb.0 + fw.0 * 3.4 - up.0 * 0.4, pb.1 + fw.1 * 3.4 - up.1 * 0.4);
                let sc = col(i, look.shoes);
                shape(out, view, heel, toe, up, &[(0.0, 1.3, 0.6), (0.7, 1.1, 0.6), (1.0, 0.7, 0.5)], &|_| sc);
            }
            _ => {}
        }
    };
    // Far limbs first.
    for i in [3, 4, 5, 6, 7, 8, 9, 10] {
        if far(i) {
            limb_at(out, i);
        }
    }
    // The trunk: upper chest (the neck bone) and torso, shirt over trousers.
    if !p.gone[1] {
        let (a, b) = p.ends[1];
        let c = col(1, shirt);
        shape(out, view, pt(a), pt(b), front, &[(0.0, 1.8, 2.5), (0.4, 3.3, 3.1), (1.0, 3.9, 3.0)], &|_| c);
    }
    if !p.gone[2] {
        let (a, b) = p.ends[2];
        let (sc, tc, belt) = (col(2, shirt), col(2, trousers), col(2, shade(trousers, 0.55)));
        let (pa, pb) = (pt(a), pt(b));
        // Down past the hip joint to the seat.
        let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
        let ext = (pb.0 + dx * 0.22, pb.1 + dy * 0.22);
        shape(out, view, pa, ext, front, &[(0.0, 3.9, 3.0), (0.45, 3.0, 2.6), (0.68, 2.9, 2.7), (0.82, 3.1, 3.6), (1.0, 2.6, 3.0)], &|t| if t < 0.6 { sc } else if t < 0.65 { belt } else { tc });
    }
    // The head: skull, jaw, nose, ear, hair and an eye, turned with the neck.
    if !p.gone[0] {
        let (a, b) = p.ends[0];
        let (hd, nk) = (pt(a), pt(b));
        let (dx, dy) = (hd.0 - nk.0, hd.1 - nk.1);
        let l = (dx * dx + dy * dy).sqrt().max(0.01);
        let up = (dx / l, dy / l);
        let fw = if up.0 * front.1 - up.1 * front.0 <= 0.0 { (-up.1, up.0) } else { (up.1, -up.0) };
        let sk = col(0, skin);
        let hair = afflicted(look.hair, p, 0);
        let eye = if p.thrall > 0.0 { [90, 255, 220] } else if p.alive { [24, 20, 22] } else { [140, 120, 120] };
        let scream = !p.alive || p.fleeing > 0.0;
        for y in (hd.1 - 7.0) as i32..=(hd.1 + 7.0) as i32 {
            for x in (hd.0 - 7.0) as i32..=(hd.0 + 7.0) as i32 {
                let (vx, vy) = (x as f32 + 0.5 - hd.0, y as f32 + 0.5 - hd.1);
                let hh = vx * up.0 + vy * up.1; // up the head
                let dd = vx * fw.0 + vy * fw.1; // toward the face
                let skull = ((hh - 1.0) / 3.4).powi(2) + ((dd + 0.2) / 3.2).powi(2) <= 1.0;
                let face = hh > -2.9 && hh < 1.4 && dd > -0.5 && dd < 3.1 - (-hh - 1.0).max(0.0) * 0.9;
                let nose = hh > -0.6 && hh < 0.7 && dd >= 3.0 && dd < 3.0 + 0.9 - (hh + 0.6) * 0.5;
                let neck = hh < -1.2 && hh > -l - 1.0 && dd > -1.7 && dd < 1.0;
                let long_hair = !look.bald && hair_style == 1 && hh > -4.6 && hh < 1.5 && dd > -3.9 && dd < -0.6;
                if !(skull || face || nose || neck || long_hair) {
                    continue;
                }
                let mut c = sk;
                if neck && !skull && !face {
                    c = shade(sk, 0.85);
                }
                if !look.bald && (skull || long_hair) {
                    let top = match hair_style {
                        2 => hh > 2.9,
                        3 => hh > 2.0 - dd * 0.25 || (dd < -1.6 && hh > 0.2),
                        _ => hh > 2.1 || (dd < -1.4 && hh > -0.6),
                    };
                    if top || long_hair {
                        c = hair;
                    }
                }
                // The ear, behind the cheek.
                if (look.bald || hair_style == 2 || hair_style == 0) && hh > -0.9 && hh < 0.9 && dd > -0.9 && dd < 0.2 {
                    c = shade(sk, 0.82);
                }
                // Jaw shadow under the chin.
                if face && !skull && hh < -2.2 {
                    c = shade(c, 0.9);
                }
                if hh > 0.0 && hh < 1.0 && dd > 1.6 && dd < 2.6 {
                    c = eye;
                }
                if scream && hh > -2.2 && hh < -1.2 && dd > 1.8 && dd < 3.0 {
                    c = [70, 18, 22];
                }
                rect(out, view, x, y, x + 1, y + 1, c);
            }
        }
    }
    // Near limbs last: leg, then arm over it.
    for i in [7, 8, 9, 10, 3, 4, 5, 6] {
        if !far(i) {
            limb_at(out, i);
        }
    }
}

/// People: far limbs darker behind, torso, near limbs, head; torn ends red
/// with a bone stub; clothes darken with blood.
pub fn draw_people(people: &crate::sim::people::People, view: &View, out: &mut [u8]) {
    draw_people_where(people, view, out, &|_| true);
}

pub fn draw_people_where(people: &crate::sim::people::People, view: &View, out: &mut [u8], keep: &dyn Fn(&crate::sim::people::Person) -> bool) {
    for p in people.list.iter().filter(|p| keep(p)) {
        draw_person(p, view, out);
    }
}

/// How open a building's front wall is (0 shut .. 1 cut away): open for the
/// building you're in or beside, shut a few metres off.
pub fn facade_open(g: &crate::sim::game::Game, b: &crate::sim::worldgen::Building) -> f32 {
    let x = g.player.x;
    let d = if x < b.x0 as f32 { b.x0 as f32 - x } else if x > b.x1 as f32 { x - b.x1 as f32 } else { 0.0 };
    ((60.0 - d) / 28.0).clamp(0.0, 1.0)
}

/// Someone standing upstairs inside a building whose front is shut (they're
/// drawn before the front wall, so it hides them).
fn behind_facade(g: &crate::sim::game::Game, p: &crate::sim::people::Person) -> bool {
    use crate::sim::people::State;
    if p.state != State::Up {
        return false;
    }
    let (cx, cy) = p.centre();
    let ground = g.street.ground as f32;
    if cy > ground - crate::sim::worldgen::STOREY as f32 + 10.0 {
        return false;
    }
    g.street.buildings.iter().any(|b| cx >= b.x0 as f32 && cx < b.x1 as f32 && facade_open(g, b) < 0.5)
}

/// The street side of each building: wall, windows and a shopfront painted
/// over its rooms (never over its walls, slabs, fire or what glows), so the
/// town reads as façades along a road; the one you're at is cut away.
fn draw_facades(g: &crate::sim::game::Game, view: &View, out: &mut [u8], look: &Look) -> Vec<u8> {
    use crate::sim::worldgen::{bg, Style, STOREY};
    let mut cover = vec![0u8; view.w * view.h];
    let w = &g.world;
    let ground = g.street.ground;
    let (ox, oy) = (view.x.floor() as i32, view.y.floor() as i32);
    for (bi, b) in g.street.buildings.iter().enumerate() {
        if b.x1 < ox || b.x0 > ox + view.w as i32 || b.top > oy + view.h as i32 || ground < oy {
            continue;
        }
        let shut = 1.0 - facade_open(g, b);
        if shut <= 0.01 {
            continue;
        }
        let hb = crate::sim::rng::hash2(b.x0, b.top, 0xFACE);
        let wall: [f32; 3] = match b.style {
            Style::Terrace => [[142.0, 74.0, 58.0], [128.0, 84.0, 62.0], [156.0, 96.0, 70.0]][(hb % 3) as usize],
            Style::Tenement => [[118.0, 92.0, 74.0], [104.0, 78.0, 66.0]][(hb % 2) as usize],
            Style::Office => [150.0, 154.0, 162.0],
            Style::Warehouse => [[112.0, 128.0, 136.0], [150.0, 120.0, 96.0], [92.0, 110.0, 96.0]][(hb % 3) as usize],
            Style::Pub => [140.0, 70.0, 54.0],
            Style::Shop => [[206.0, 196.0, 176.0], [190.0, 182.0, 168.0], [150.0, 74.0, 60.0]][(hb % 3) as usize],
        };
        let brick = matches!(b.style, Style::Terrace | Style::Tenement | Style::Pub) || wall[0] - wall[2] > 50.0;
        let width = b.x1 - b.x0;
        let (pitch, win_w) = match b.style {
            Style::Office => (30, 22),
            Style::Warehouse => (90, 30),
            _ => (38, 16),
        };
        let shopfront = matches!(b.style, Style::Shop | Style::Pub);
        for wy in b.top.max(oy)..ground.min(oy + view.h as i32) {
            let sy = (wy - oy) as usize;
            let up = ground - 1 - wy;
            let storey = up / STOREY;
            let ly = up % STOREY;
            for wx in b.x0.max(ox)..b.x1.min(ox + view.w as i32) {
                if !w.inside(wx, wy) {
                    continue;
                }
                let i = w.idx(wx as usize, wy as usize);
                if w.bg[i] == bg::SKY {
                    continue;
                }
                let m = Mat::from_u8(w.mat[i]);
                let pr = m.props();
                let fl = w.flags[i];
                // The shop sign's board stays (furniture painted on the front).
                let board = matches!(m, Mat::PaintBlack | Mat::PaintBlue | Mat::PaintRed | Mat::PaintGreen) && storey == 0 && ly >= STOREY - 16;
                let structure = (pr.kind == Kind::Solid && fl & (crate::sim::world::F_PROP | crate::sim::world::F_INNER) == 0) || board;
                if structure || pr.glow || pr.kind == Kind::Gas || w.flags[i] & crate::sim::world::F_BURN != 0 {
                    continue;
                }
                let lx = wx - b.x0;
                // What's at this spot on the front: glass, a door or wall.
                let door = if shopfront { lx >= width - 30 && lx < width - 14 } else { lx >= 12 && lx < 26 };
                let mut glass = false;
                let mut frame = false;
                if storey == 0 {
                    if door && ly < 50 {
                        glass = ly > 26 && ly < 46 && lx % 16 > 3;
                        frame = !glass;
                    } else if shopfront && lx >= 8 && lx < width - 36 && ly >= 6 && ly < 52 {
                        glass = (lx - 8) % 40 != 0 && ly != 6;
                        frame = !glass;
                    }
                }
                if !glass && !frame && !(storey == 0 && shopfront) && ly >= 20 && ly < 54 {
                    let k = lx - 12;
                    if k >= 0 && lx < width - 12 && k % pitch < win_w && !(storey == 0 && door) {
                        let (kx, ky) = (k % pitch, ly - 20);
                        frame = kx == 0 || kx == win_w - 1 || ky == 0 || ky == 33 || (b.style != Style::Office && ky == 16);
                        glass = !frame;
                    }
                }
                let o = (sy * view.w + (wx - ox) as usize) * 4;
                let under = [out[o] as f32, out[o + 1] as f32, out[o + 2] as f32];
                let mut lit_here = false;
                let c: [f32; 3] = if glass {
                    // Glass: the room behind, dim and blue, a streak of sky;
                    // after dark some rooms are lit.
                    let win = crate::sim::rng::hash2(bi as i32 * 97 + (lx - 12) / pitch, storey, 0x9A55);
                    let lit = look.night > 0.4 && win % 3 != 0;
                    let streak = (lx + ly * 2 + (bi as i32) * 7) % 29 < 4;
                    lit_here = lit;
                    let tint = if lit { [255.0, 214.0, 150.0] } else { [70.0, 92.0, 116.0] };
                    let mut c = mix(under, tint, if lit { 0.7 } else { 0.62 });
                    if streak && !lit {
                        c = mix(c, [200.0, 220.0, 235.0], 0.35);
                    }
                    c
                } else if frame {
                    if b.style == Style::Office { [60.0, 64.0, 72.0] } else { [222.0, 218.0, 206.0] }
                } else {
                    let mut c = wall;
                    if brick {
                        let row = wy.rem_euclid(5);
                        let off = if (wy / 5) % 2 == 0 { 0 } else { 5 };
                        if row == 0 || (wx + off).rem_euclid(10) == 0 {
                            c = [c[0] * 0.78, c[1] * 0.78, c[2] * 0.8];
                        }
                    } else if b.style == Style::Warehouse {
                        // Corrugated sheet: ribs every 4 cells.
                        if (wx - b.x0).rem_euclid(4) == 0 {
                            c = [c[0] * 0.78, c[1] * 0.78, c[2] * 0.8];
                        } else if (wx - b.x0).rem_euclid(4) == 1 {
                            c = [c[0] * 1.08, c[1] * 1.08, c[2] * 1.08];
                        }
                    } else if (wx - b.x0).rem_euclid(24) == 0 || wy.rem_euclid(25) == 0 {
                        c = [c[0] * 0.85, c[1] * 0.85, c[2] * 0.87];
                    }
                    // A little grime toward the pavement.
                    let grime = if storey == 0 && ly < 8 { 0.86 } else { 1.0 };
                    let n = (crate::sim::rng::hash2(wx, wy, 7) % 9) as f32 - 4.0;
                    [c[0] * grime + n, c[1] * grime + n, c[2] * grime + n]
                };
                let k = shut;
                if k > 0.5 {
                    cover[sy * view.w + (wx - ox) as usize] = if glass && lit_here { 2 } else { 1 };
                }
                let r = mix(under, c, k);
                out[o] = r[0].clamp(0.0, 255.0) as u8;
                out[o + 1] = r[1].clamp(0.0, 255.0) as u8;
                out[o + 2] = r[2].clamp(0.0, 255.0) as u8;
            }
        }
    }
    cover
}

/// One person (also your human form).
pub fn draw_person(p: &crate::sim::people::Person, view: &View, out: &mut [u8]) {
    use crate::sim::people::*;
    let (cx, cy) = p.centre();
    if cx < view.x - 60.0 || cx > view.x + view.w as f32 + 60.0 || cy < view.y - 60.0 || cy > view.y + view.h as f32 + 60.0 {
        return;
    }
    let soak = p.soaked * 0.7;
    let look = &p.look;
    let colour = |part: Part| -> [u8; 3] {
        match part {
            Part::Head | Part::Neck | Part::Forearm => look.skin,
            Part::Torso | Part::Belly | Part::UpperArm => bloody(look.top, soak),
            Part::Thigh | Part::Shin => bloody(look.legs, soak * 0.6),
        }
    };
    // Which side is near: the one facing you (left limbs when facing right).
    let near_left = p.facing > 0.0;
    let far = |i: usize| -> bool {
        let left = matches!(i, 3 | 4 | 7 | 8);
        let right = matches!(i, 5 | 6 | 9 | 10);
        (left && !near_left) || (right && near_left)
    };
    draw_body(p, view, out, &colour, &far);
    // A gun in the hands of those who carry one; a phone at the ear of a caller.
    if p.alive && p.state == State::Up {
        if let (Some(g), Some((tx, ty))) = (&p.armed, p.aim_at) {
            let h = p.pts[L_HAND];
            let (dx, dy) = (tx - h.x, ty - h.y);
            let l = (dx * dx + dy * dy).sqrt().max(1.0);
            let len = if g.rifle { 11.0 } else { 5.0 };
            limb(out, view, (h.x, h.y), (h.x + dx / l * len, h.y + dy / l * len), 0, [22, 22, 24]);
            if g.rifle {
                limb(out, view, (h.x, h.y), (h.x + dx / l * len, h.y + dy / l * len + 1.0), 0, [30, 30, 32]);
            }
        }
        if p.act == crate::sim::people::Act::Film {
            // The phone held up, screen to them, a red light on the back.
            let h = p.pts[L_HAND];
            let x = h.x as i32;
            rect(out, view, x - 1, h.y as i32 - 3, x + 1, h.y as i32 + 1, [30, 30, 34]);
            let d = if p.look_x >= p.x { -1 } else { 1 };
            rect(out, view, x + d.min(0), h.y as i32 - 2, x + d.max(0), h.y as i32, [150, 210, 255]);
            if ((p.phase * 2.0) as i32) % 2 == 0 {
                rect(out, view, x - d, h.y as i32 - 3, x - d + 1, h.y as i32 - 2, [255, 40, 30]);
            }
        }
        if p.calling || p.act == crate::sim::people::Act::Phone {
            let hd = p.pts[HEAD];
            let x = hd.x as i32 + if p.facing > 0.0 { -1 } else { 1 };
            rect(out, view, x - 1, hd.y as i32 - 1, x + 1, hd.y as i32 + 3, [30, 30, 34]);
            rect(out, view, x - 1, hd.y as i32, x, hd.y as i32 + 2, [140, 200, 255]);
        }
    }
    // Torn ends: raw meat round a white bone (handles head/neck severs cleanly).
    for (i, cut) in p.cut.iter().enumerate() {
        if !*cut || p.gone[i] {
            continue;
        }
        let (a, b) = p.ends[i];
        let stumps = if i == 0 {
            [b, NECK]
        } else if i == 1 {
            [b, CHEST]
        } else {
            [a, BONES[i].0]
        };
        for pt in stumps {
            let q = p.pts[pt];
            disc(out, view, q.x, q.y, 2.3, [120, 16, 22]);
            disc(out, view, q.x, q.y, 1.6, [168, 34, 40]);
            disc(out, view, q.x, q.y, 0.75, [226, 214, 196]);
        }
    }
    for (i, g) in p.gone.iter().enumerate() {
        if !*g {
            continue;
        }
        let (a, b) = p.ends[i];
        for pt in [a, b] {
            let q = p.pts[pt];
            disc(out, view, q.x, q.y, 2.6, [110, 12, 18]);
            disc(out, view, q.x + 0.4, q.y - 0.3, 1.5, [150, 26, 32]);
            disc(out, view, q.x, q.y, 0.75, [220, 206, 186]);
        }
    }
}

/// A rival: taller in the shoulders, a suit (Paragon white and gold with a
/// cape, Carrion red-black and gaunt), a glow when it tells, a flicker when
/// open, on its knees when broken, upside down when held overhead.
pub fn draw_rival(g: &crate::sim::game::Game, view: &View, out: &mut [u8], t: f32) {
    for r in g.ally.iter().chain(g.rival.iter()) {
        draw_one_rival(g, r, view, out, t);
    }
}

fn draw_one_rival(g: &crate::sim::game::Game, r: &crate::sim::rival::Rival, view: &View, out: &mut [u8], t: f32) {
    use crate::sim::rival::{Mode, RKind};
    if r.mode == Mode::Dead {
        return;
    }
    let p = &r.body;
    let f = p.facing;
    let (suit, trim, skin, cape) = match r.kind {
        RKind::Paragon => ([224, 220, 208], [200, 164, 56], [220, 186, 160], Some([40, 60, 130])),
        RKind::Carrion => ([74, 18, 24], [26, 24, 28], [150, 140, 136], None),
        RKind::Bulwark => ([96, 92, 86], [70, 54, 38], [132, 126, 118], None),
        RKind::Blitz => ([236, 200, 40], [30, 52, 150], [214, 172, 140], None),
    };
    // Blitz at speed: a smear of yellow and blue behind him.
    if r.kind == RKind::Blitz && p.vx.abs() > 400.0 {
        let back = -p.vx.signum();
        for k in 2..70 {
            let x = p.x + back * k as f32;
            let a = 0.5 * (1.0 - k as f32 / 70.0);
            for dy in (-44..-1).step_by(2) {
                let c = if dy < -24 { [236, 200, 40] } else { [60, 110, 230] };
                // Ragged edges: some rows run longer than others.
                if (k as i32 + dy * 7) % 11 < 9 {
                    blend(out, view, x as i32, (p.y + dy as f32) as i32, c, a);
                }
            }
        }
    }
    let heavy = r.kind == RKind::Bulwark;
    // Upside down when held over someone's head in a takedown.
    let flip = r.mode == Mode::Held && g.clash.as_ref().map(|c| !matches!(c.phase, crate::sim::clash::Phase::Strike | crate::sim::clash::Phase::Lift | crate::sim::clash::Phase::Drive)).unwrap_or(false);
    let kneel = if r.mode == Mode::Broken { 12.0 } else { 0.0 };
    let (fx, fy) = (p.x, p.y);
    let at = |dx: f32, dy: f32| -> (f32, f32) {
        if flip {
            (fx + dx, fy - 48.0 - dy)
        } else {
            (fx + dx, fy + dy + if dy < -20.0 { kneel } else { kneel * 0.5 })
        }
    };
    let open_flash = r.is_open() && ((t * 14.0) as i32) % 2 == 0;
    let tell = r.tell();
    let mut suit_c = suit;
    if open_flash {
        suit_c = [255, 255, 255];
    }
    // Cape behind.
    if let Some(c) = cape {
        // From the shoulders, out behind him, flaring toward the hem.
        let sway = (t * 4.0).sin() * 2.0 - p.vx.signum() * 4.0 * (p.vx.abs() > 20.0) as i32 as f32;
        let top = at(-f * 3.5, -42.0);
        let hem = at(-f * 9.0 + sway, -9.0);
        shape(out, view, top, hem, (-f, 0.0), &[(0.0, 2.0, 2.0), (0.6, 3.6, 3.0), (1.0, 4.6, 3.6)], &|tt| if tt > 0.93 { shade(c, 0.7) } else { c });
    }
    // The body: joints placed through `at` (kneeling, held upside down).
    let walking = p.on_ground && p.vx.abs() > 20.0;
    let stride = if walking { (t * 11.0).sin() * 7.0 } else { 2.0 };
    let hand = match r.mode {
        Mode::Tell(crate::sim::rival::Attack::Throw) | Mode::Carry => at(f * 10.0, -58.0),
        Mode::Strike(_) => at(f * 18.0, -38.0),
        Mode::Tell(_) => at(-f * 8.0, -30.0),
        _ => at(f * (3.0 - stride * 0.4), -26.0),
    };
    let neck = at(0.0, -43.0);
    let far_hand = at(f * (1.0 + stride * 0.4), -26.0);
    let feet = (at(f * stride, -1.0), at(-f * stride, -1.0));
    let pelvis = at(0.0, -24.5);
    let knee = |foot: (f32, f32)| {
        let k = joint(pelvis, foot, (f, 0.0), 2.8);
        // Kneeling folds the knee down to the ground.
        if kneel > 0.0 { (k.0 + f * 3.0, foot.1 - 1.0) } else { k }
    };
    let side = if flip { (-f * 0.6, -0.8) } else { (-f * 0.6, 0.8) };
    let fg = Fig {
        pelvis,
        chest: at(0.0, -37.0),
        neck,
        head: at(f * 0.3, -48.0),
        near_el: joint(neck, hand, side, if matches!(r.mode, Mode::Strike(_)) { 0.6 } else { 2.0 }),
        near_hand: hand,
        far_el: joint(neck, far_hand, side, 2.0),
        far_hand,
        near_knee: knee(feet.0),
        near_foot: feet.0,
        far_knee: knee(feet.1),
        far_foot: feet.1,
    };
    let girth = match r.kind {
        RKind::Bulwark => 1.55,
        RKind::Paragon => 1.18,
        RKind::Carrion => 0.88,
        RKind::Blitz => 0.98,
    };
    let kind = r.kind;
    let paint = |part: FPart, tt: f32, far: bool| -> [u8; 3] {
        let c = match (kind, part) {
            // Belt and boots in the trim; gloves too.
            (_, FPart::Foot) | (_, FPart::Hand) => trim,
            (_, FPart::Torso) if tt > 0.58 && tt < 0.66 => trim,
            (RKind::Paragon, FPart::Chest) if tt > 0.45 && tt < 0.8 => trim,
            (RKind::Paragon, FPart::Shin) if tt > 0.55 => trim,
            (RKind::Blitz, FPart::Thigh | FPart::Shin) => [30, 52, 150],
            (RKind::Blitz, FPart::Chest) if tt > 0.5 && tt < 0.62 => [30, 52, 150],
            (RKind::Carrion, FPart::Forearm | FPart::Shin) => trim,
            (RKind::Carrion, FPart::Torso) if ((tt * 6.0) as i32) % 2 == 0 => shade(suit_c, 0.8),
            (RKind::Bulwark, _) if ((tt * 7.3 + part as i32 as f32 * 0.37).fract()) < 0.08 => shade(suit_c, 0.6),
            (RKind::Bulwark, FPart::Torso) if tt > 0.75 => trim,
            _ => suit_c,
        };
        if far {
            shade(c, 0.72)
        } else {
            c
        }
    };
    let eye = if tell > 0.0 { [255, (200.0 - tell * 150.0) as u8, 40] } else if r.kind == RKind::Carrion { [255, 60, 50] } else if heavy { [255, 190, 90] } else { [140, 200, 255] };
    let headp = |hh: f32, dd: f32| -> Option<[u8; 3]> {
        let (skull, face, nose) = head_regions(hh, dd);
        let brow = kind == RKind::Bulwark && hh > -0.2 && hh < 1.6 && dd > 2.0 && dd < 3.6;
        let hood = kind == RKind::Carrion && hh > -4.0 && hh < 4.8 && dd > -4.2 && dd < 1.0 - (hh - 2.0).max(0.0) * 0.6;
        let cowl = kind == RKind::Blitz && skull;
        if !(skull || face || nose || brow || hood) {
            return None;
        }
        let mut c = skin;
        match kind {
            RKind::Paragon => {
                if skull && (hh > 2.0 - dd * 0.25 || (dd < -1.6 && hh > 0.2)) {
                    c = [210, 180, 90];
                }
            }
            RKind::Carrion => {
                if hood && !(face && dd > 1.2) {
                    c = [40, 10, 12];
                }
                if face && hh < -0.8 && dd > 0.0 {
                    c = [26, 24, 28];
                }
            }
            RKind::Bulwark => {
                if brow || (face && hh < -2.0) {
                    c = shade(skin, 0.75);
                }
            }
            RKind::Blitz => {
                if cowl && !(face && hh < 0.2) {
                    c = [236, 200, 40];
                }
                // The visor across the eyes, a bolt on the brow.
                if hh > -0.2 && hh < 1.4 && dd > 0.4 && dd < 3.6 {
                    c = [60, 110, 230];
                }
                if hh > 2.2 && hh < 3.2 && dd > 0.0 && dd < 1.6 {
                    c = [30, 52, 150];
                }
            }
        }
        if hh > 0.0 && hh < 1.0 && dd > 1.6 && dd < 2.8 {
            c = eye;
        }
        Some(c)
    };
    draw_fig(out, view, &fg, f, 1.12, girth, &paint, &headp);
    // Paragon's emblem; Bulwark's cracks that never open.
    match r.kind {
        RKind::Paragon => disc(out, view, at(f * 2.4, -38.5).0, at(f * 2.4, -38.5).1, 1.4, trim),
        RKind::Bulwark => {
            for (a, b) in [((-3.0, -38.0), (0.0, -31.0)), ((3.0, -41.0), (5.0, -34.0)), ((-1.0, -28.0), (2.0, -24.0))] {
                limb(out, view, at(a.0 * f, a.1), at(b.0 * f, b.1), 0, shade(suit_c, 0.5));
            }
        }
        _ => {}
    }
    // The tell: an orange halo that tightens.
    if tell > 0.0 {
        let (cx, cy) = at(0.0, -28.0);
        let rad = 34.0 - tell * 14.0;
        for k in 0..64 {
            let a = k as f32 / 64.0 * 6.283 + t * 2.0;
            blend(out, view, (cx + a.cos() * rad) as i32, (cy + a.sin() * rad * 1.3) as i32, [255, 150, 40], 0.4 + tell * 0.5);
        }
    }
    // Where the leap comes down.
    if let (Some((x, y)), Mode::Tell(crate::sim::rival::Attack::Leap) | Mode::Strike(crate::sim::rival::Attack::Leap)) = (r.ring, r.mode) {
        let pulse = 0.5 + 0.5 * (t * 12.0).sin();
        for dx in -40..=40 {
            let edge = (dx as f32).abs() > 34.0;
            blend(out, view, x as i32 + dx, y as i32 - 1, [255, 40, 30], if edge { 0.8 } else { 0.15 + 0.2 * pulse });
        }
    }
}

/// Powers' marks on a body: frost, char, radiation sickness, poison, shock.
fn afflicted(c: [u8; 3], p: &crate::sim::people::Person, bone: usize) -> [u8; 3] {
    let mut f = [c[0] as f32, c[1] as f32, c[2] as f32];
    let lerp = |f: &mut [f32; 3], t: [f32; 3], k: f32| {
        for i in 0..3 {
            f[i] += (t[i] - f[i]) * k.clamp(0.0, 1.0);
        }
    };
    if p.pale > 0.05 {
        let luma = f[0] * 0.3 + f[1] * 0.59 + f[2] * 0.11;
        lerp(&mut f, [luma * 0.85 + 32.0, luma * 0.85 + 30.0, luma * 0.88 + 34.0], p.pale * 0.55);
    }
    if p.chill > 0.0 {
        lerp(&mut f, [190.0, 225.0, 245.0], p.chill * 0.8);
    }
    if p.rad > 0.3 {
        lerp(&mut f, [130.0, 190.0, 70.0], (p.rad - 0.3) * 0.35);
    }
    if p.poison > 0.3 {
        lerp(&mut f, [120.0, 130.0, 110.0], (p.poison - 0.3) * 0.4);
    }
    if p.char_ > 0.0 {
        // Charring in patches along the body.
        let k = p.char_ * if (bone * 7 + p.id as usize) % 3 == 0 { 1.0 } else { 0.75 };
        lerp(&mut f, [28.0, 22.0, 20.0], k);
    }
    if p.shock > 0.0 && (p.id as usize + bone) % 2 == 0 {
        lerp(&mut f, [230.0, 245.0, 255.0], 0.6);
    }
    [f[0] as u8, f[1] as u8, f[2] as u8]
}

/// The directive's marked people: a bobbing chevron over each living one,
/// and an arrow at the edge of the view when they're off it.
pub fn draw_marks(g: &crate::sim::game::Game, view: &View, out: &mut [u8], t: f32) {
    let Some(a) = &g.assignment else { return };
    if a.outcome.is_some() {
        return;
    }
    for id in &a.marked {
        let Some(p) = g.people.get(*id) else { continue };
        if !p.alive {
            continue;
        }
        let h = p.pts[crate::sim::people::HEAD];
        let bob = (t * 4.0).sin() * 2.0;
        let (x, y) = (h.x, h.y - 12.0 + bob);
        let col = if a.def.kind() == "specimen" { [120, 255, 210] } else { [255, 80, 60] };
        let inside = x > view.x + 6.0 && x < view.x + view.w as f32 - 6.0 && y > view.y + 6.0 && y < view.y + view.h as f32 - 6.0;
        let (x, y) = if inside { (x, y) } else { (x.clamp(view.x + 8.0, view.x + view.w as f32 - 8.0), y.clamp(view.y + 8.0, view.y + view.h as f32 - 8.0)) };
        for k in 0..5 {
            let w = 5 - k;
            rect(out, view, x as i32 - w, y as i32 + k - 4, x as i32 + w + 1, y as i32 + k - 3, col);
        }
    }
}

/// What the powers put on screen: heat vision's ray, lightning, the
/// ship's beam, telekinesis' grip, and a haze round the sprays.
pub fn draw_powers(g: &crate::sim::game::Game, view: &View, out: &mut [u8], t: f32) {
    use crate::sim::powers::Power;
    let pw = &g.powers;
    let ground = g.street.ground as f32;
    if let Some(bx) = pw.beam_x {
        // A column of green light from the sky.
        let top = view.y as i32;
        for y in top..ground as i32 + 2 {
            let k = 0.5 + 0.5 * ((y as f32 * 0.08 - t * 6.0).sin());
            for dx in -20..=20 {
                let edge = 1.0 - (dx as f32 / 21.0).abs();
                blend(out, view, bx as i32 + dx, y, [120, 255, 200], (0.08 + 0.1 * k) * edge + if dx.abs() == 20 { 0.35 } else { 0.0 });
            }
        }
        for dx in -24..=24 {
            blend(out, view, bx as i32 + dx, ground as i32 - 1, [170, 255, 220], 0.6);
        }
    }
    if let Some((a, b)) = pw.ray {
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) as i32).max(1);
        for k in 0..=n {
            let s = k as f32 / n as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
            let w = if s < 0.05 { 0 } else { 1 };
            for d in -w - 1..=w + 1 {
                blend(out, view, x as i32, y as i32 + d, [255, 60, 20], 0.35);
            }
            blend(out, view, x as i32, y as i32, [255, 240, 200], 0.95);
        }
        // Where it bites: a white-hot spot.
        rect(out, view, b.0 as i32 - 2, b.1 as i32 - 2, b.0 as i32 + 3, b.1 as i32 + 3, [255, 220, 160]);
    }
    for arc in &pw.arcs {
        for w in arc.windows(2) {
            let (a, b) = (w[0], w[1]);
            let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) as i32).max(1);
            for k in 0..=n {
                let s = k as f32 / n as f32;
                let (x, y) = ((a.0 + (b.0 - a.0) * s) as i32, (a.1 + (b.1 - a.1) * s) as i32);
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    blend(out, view, x + dx, y + dy, [120, 170, 255], 0.4);
                }
                blend(out, view, x, y, [240, 248, 255], 1.0);
            }
        }
    }
    if pw.current == Power::Telekinesis && !pw.tk.is_empty() {
        let (cx, cy) = pw.cursor;
        for k in 0..48 {
            let a = k as f32 / 48.0 * 6.283 + t * 3.0;
            let r = 30.0 + (t * 5.0 + k as f32).sin() * 3.0;
            blend(out, view, (cx + a.cos() * r) as i32, (cy + a.sin() * r) as i32, [200, 140, 255], 0.7);
        }
        for p in &g.people.list {
            if p.held {
                for q in p.pts.iter().take(12) {
                    blend(out, view, q.x as i32, q.y as i32 - 1, [200, 140, 255], 0.5);
                }
            }
        }
    }
    if let Some((a, b)) = pw.spray {
        let col = match pw.current {
            Power::Frost => [200, 235, 255],
            Power::Pyro => [255, 150, 50],
            Power::Radiation => [130, 255, 90],
            _ => [150, 200, 70],
        };
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) as i32).max(1);
        for k in 0..n {
            let s = k as f32 / n as f32;
            let w = (2.0 + s * n as f32 * 0.3) as i32;
            let (x, y) = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
            let (nx, ny) = (-(b.1 - a.1) / n as f32, (b.0 - a.0) / n as f32);
            for d in (-w..=w).step_by(2) {
                let j = ((k * 13 + d * 7) as f32 + t * 40.0).sin();
                if j > 0.4 {
                    blend(out, view, (x + nx * d as f32) as i32, (y + ny * d as f32) as i32, col, 0.12 * (1.0 - s));
                }
            }
        }
    }
}

fn blend(out: &mut [u8], view: &View, x: i32, y: i32, c: [u8; 3], a: f32) {
    let ox = view.x.floor() as i32;
    let oy = view.y.floor() as i32;
    let (sx, sy) = (x - ox, y - oy);
    if sx < 0 || sy < 0 || sx >= view.w as i32 || sy >= view.h as i32 {
        return;
    }
    let o = (sy as usize * view.w + sx as usize) * 4;
    for k in 0..3 {
        out[o + k] = (out[o + k] as f32 * (1.0 - a) + c[k] as f32 * a).min(255.0) as u8;
    }
}

fn mat_rgb(m: Mat, shade: u8) -> [u8; 3] {
    let p = m.props();
    let d = (shade as f32 - 128.0) * p.vary as f32 / 28.0;
    [(p.rgb[0] as f32 + d).clamp(0.0, 255.0) as u8, (p.rgb[1] as f32 + d).clamp(0.0, 255.0) as u8, (p.rgb[2] as f32 + d).clamp(0.0, 255.0) as u8]
}

fn draw_cells(out: &mut [u8], view: &View, cx: i32, cy: i32, cells: &[crate::sim::vehicles::VCell], t: f32, flash: bool) {
    for c in cells {
        let (x, y) = (cx + c.dx as i32, cy + c.dy as i32);
        let mut col = mat_rgb(c.mat, c.shade);
        if c.mat == Mat::Glass {
            // Light bar cells carry shade 60/61: blue and red, flashing.
            if flash && (c.shade == 60 || c.shade == 61) {
                let on = ((t * 6.0) as i32 + c.shade as i32) % 2 == 0;
                col = if c.shade == 60 { if on { [60, 120, 255] } else { [20, 30, 70] } } else if on { [255, 60, 60] } else { [70, 20, 20] };
            } else if c.shade == 200 {
                col = [255, 240, 190];
            } else {
                col = [90, 120, 140];
            }
        }
        rect(out, view, x, y, x + 1, y + 1, col);
    }
}

/// Cars, the response, wrecks are cells already; the helicopter with its light.
pub fn draw_vehicles(v: &crate::sim::vehicles::Vehicles, view: &View, out: &mut [u8], t: f32) {
    for c in &v.cars {
        if c.x + c.len < view.x - 20.0 || c.x - c.len > view.x + view.w as f32 + 20.0 {
            continue;
        }
        // Wheels turn: a dark spoke sweeps.
        draw_cells(out, view, c.x as i32, c.y as i32 - 1, &c.cells, t, c.siren);
        if c.siren {
            let on = (t * 6.0) as i32 % 2 == 0;
            let (lx, ly) = (c.x as i32, (c.y - c.height) as i32);
            for r in 1..10 {
                let a = 0.12 * (1.0 - r as f32 / 10.0);
                for dx in -r..=r {
                    blend(out, view, lx + dx * 2, ly - r / 2, if on { [80, 140, 255] } else { [255, 80, 80] }, a);
                }
            }
        }
    }
    if let Some(h) = &v.heli {
        // The searchlight: a soft cone down to where it looks.
        let (x0, y0) = (h.x, h.y + 10.0);
        let (x1, y1) = h.light;
        let n = ((y1 - y0).abs().max((x1 - x0).abs()) as i32).max(1);
        for k in 0..n {
            let t2 = k as f32 / n as f32;
            let (cx, cy) = (x0 + (x1 - x0) * t2, y0 + (y1 - y0) * t2);
            let w = 2.0 + 26.0 * t2;
            let mut dx = -w;
            while dx <= w {
                blend(out, view, (cx + dx) as i32, cy as i32, [255, 250, 220], 0.05);
                dx += 1.0;
            }
        }
        for r in 0..30 {
            for a in 0..24 {
                let ang = a as f32 / 24.0 * 6.283;
                blend(out, view, (x1 + ang.cos() * r as f32) as i32, (y1 + ang.sin() * r as f32 * 0.5) as i32, [255, 250, 220], 0.02);
            }
        }
        draw_cells(out, view, h.x as i32, h.y as i32, &h.cells, t, false);
        // Rotor: a blurred bar that shimmers.
        let span = 80.0 * (0.6 + 0.4 * (h.rotor).sin().abs());
        for dx in -(span as i32)..(span as i32) {
            blend(out, view, h.x as i32 + dx, h.y as i32 - 25, [40, 40, 46], 0.7);
        }
        // Tail rotor.
        let tr = 8.0 * (h.rotor * 1.7).sin();
        limb(out, view, (h.x - 75.0, h.y - 12.0 - tr), (h.x - 75.0, h.y - 12.0 + tr), 0, [40, 40, 46]);
    }
}

pub fn draw_tracers(ts: &[crate::sim::response::Tracer], view: &View, out: &mut [u8]) {
    for tr in ts {
        let n = ((tr.x1 - tr.x0).abs().max((tr.y1 - tr.y0).abs()) as i32).max(1);
        for k in 0..n {
            let t = k as f32 / n as f32;
            let a = 0.85 * (tr.t / 0.06) * (0.3 + 0.7 * t);
            blend(out, view, (tr.x0 + (tr.x1 - tr.x0) * t) as i32, (tr.y0 + (tr.y1 - tr.y0) * t) as i32, [255, 230, 150], a);
        }
        // Muzzle flash.
        if tr.t > 0.04 {
            rect(out, view, tr.x0 as i32 - 2, tr.y0 as i32 - 2, tr.x0 as i32 + 2, tr.y0 as i32 + 2, [255, 240, 180]);
        }
    }
}

/// One whole frame of the street: the world, everyone in it, the light of
/// the hour and the weather, then what glows (tracers, powers) and the marks.
pub fn frame(g: &crate::sim::game::Game, view: &View, t: f32, out: &mut [u8]) {
    frame_dark(g, view, t, 0.75, out);
}

/// `frame` with the player's night darkness setting.
pub fn frame_dark(g: &crate::sim::game::Game, view: &View, t: f32, dark: f32, out: &mut [u8]) {
    let mut look = Look::of(&g.sky, t);
    look.dark = dark.clamp(0.3, 1.0);
    render(&g.world, view, g.street.ground, &look, out);
    // Depth: whoever is upstairs behind a front wall, then the front walls
    // (open only near you), then the street in front of them.
    let behind = |p: &crate::sim::people::Person| behind_facade(g, p);
    draw_people_where(&g.people, view, out, &behind);
    let cover = draw_facades(g, view, out, &look);
    let base = out.to_vec();
    draw_people_where(&g.people, view, out, &|p| !behind(p));
    draw_vehicles(&g.vehicles, view, out, t);
    // The train, hidden inside the portals.
    if let (Some(tr), Some(l)) = (&g.train, g.street.line) {
        let (a, b) = (l.x0 + 60, l.x1 - 60);
        for i in 0..crate::sim::train::CARRIAGES {
            let cx = tr.car_x(i) as i32;
            let vis: Vec<crate::sim::vehicles::VCell> = tr.cells.iter().filter(|c| (a..b).contains(&(cx + c.dx as i32))).copied().collect();
            draw_cells(out, view, cx, l.rail_y - 1, &vis, t, false);
        }
    }
    // Cars in your hands or in the air.
    for c in g.carried_car.iter().chain(g.vehicles.flying.iter().map(|f| &f.car)) {
        draw_cells(out, view, c.x as i32, c.y as i32 - 1, &c.cells, t, false);
    }
    let mut sils: Vec<(Sil, i32, [u8; 3], f32)> = Vec::new();
    for r in g.ally.iter().chain(g.rival.iter()) {
        if r.mode == crate::sim::rival::Mode::Dead {
            continue;
        }
        let c = r.chest();
        let mut s = Sil::before(out, view, c.0, c.1, 34, 44);
        draw_one_rival(g, r, view, out, t);
        s.after(out, view);
        let back = if r.body.facing >= 0.0 { -1 } else { 1 };
        sils.push((s, back, [255, 220, 200], 0.35));
    }
    {
        let p = &g.player;
        let mut s = Sil::before(out, view, p.x, p.y - 26.0, 30, 42);
        draw_you(g, view, out, t);
        s.after(out, view);
        let back = if p.facing >= 0.0 { -1 } else { 1 };
        if !g.disguised {
            sils.push((s, back, [190, 255, 240], 0.5));
        }
    }
    let front: Vec<bool> = out.chunks(4).zip(base.chunks(4)).map(|(a, b)| a != b).collect();
    light(g, view, &look, &base, &cover, out);
    for (s, back, rim, a) in &sils {
        s.edge(out, view, *back, *rim, *a);
    }
    if !g.disguised {
        draw_visor(&g.player, view, out, t);
    }
    draw_tvs(g, view, out, t, &front);
    draw_relic(g, view, out, t);
    draw_tracers(&g.tracers, view, out);
    draw_powers(g, view, out, t);
    draw_marks(g, view, out, t);
}

/// Where the TVs hang: on the back wall of every pub (above the tables) and
/// shop (over the counter), ground floor, above head height.
pub fn tv_spots(street: &crate::sim::worldgen::Street) -> Vec<(i32, i32)> {
    use crate::sim::worldgen::Style;
    street
        .buildings
        .iter()
        .filter_map(|b| match b.style {
            Style::Pub => Some((b.x0 + 24, street.ground - 58)),
            Style::Shop => Some((b.x1 - 82, street.ground - 58)),
            _ => None,
        })
        .collect()
}

/// TVs: Peyleofshire Tonight on a loop, the latest headline crawling under a
/// red LIVE bar (the weather and the adverts when there's no news). A screen
/// shows only where its wall stands (rubble and holes cut it off).
fn draw_tvs(g: &crate::sim::game::Game, view: &View, out: &mut [u8], t: f32, front: &[bool]) {
    use crate::sim::worldgen::{bg, glyph};
    const W: i32 = 38;
    const H: i32 = 20;
    let story = g.news.latest().map(|s| s.headline.clone());
    let line = story.clone().unwrap_or_else(|| "PEYLEOFSHIRE TONIGHT: DRY, BRIGHT SPELLS, MILD".to_string());
    let (ox, oy) = (view.x.floor() as i32, view.y.floor() as i32);
    for (k, (x, y)) in tv_spots(&g.street).into_iter().enumerate() {
        if x + W < ox || x > ox + view.w as i32 || y + H < oy || y > oy + view.h as i32 {
            continue;
        }
        let wall = |cx: i32, cy: i32| {
            if cx < 0 || cy < 0 || cx >= g.world.w as i32 || cy >= g.world.h as i32 {
                return false;
            }
            let i = g.world.idx(cx as usize, cy as usize);
            g.world.get(cx, cy) == crate::sim::material::Mat::Air && g.world.bg[i] != bg::SKY
        };
        if !wall(x + W / 2, y + H / 2) {
            continue;
        }
        let put = |out: &mut [u8], px: i32, py: i32, c: [u8; 3]| {
            let (sx, sy) = (px - ox, py - oy);
            let behind = sx >= 0 && sy >= 0 && (sx as usize) < view.w && (sy as usize) < view.h && front[sy as usize * view.w + sx as usize];
            if wall(px, py) && !behind {
                blend(out, view, px, py, c, 1.0);
            }
        };
        // Frame and picture: a studio blue that flickers a little.
        let fl = 0.9 + 0.1 * ((t * 7.0 + k as f32 * 1.7).sin());
        for py in y..y + H {
            for px in x..x + W {
                let edge = px == x || px == x + W - 1 || py == y || py == y + H - 1;
                let c = if edge {
                    [18, 18, 22]
                } else if story.is_some() && py >= y + 2 && py < y + 7 {
                    [(190.0 * fl) as u8, 20, 20]
                } else if py >= y + H - 8 {
                    [230, 226, 214]
                } else {
                    let sh = ((px - x) as f32 / W as f32 * 30.0) as u8;
                    [(30.0 * fl) as u8 + sh / 2, (52.0 * fl) as u8 + sh, (110.0 * fl) as u8]
                };
                put(out, px, py, c);
            }
        }
        // The presenter's silhouette at the desk.
        for py in y + 8..y + H - 8 {
            for px in x + 6..x + 13 {
                let head = py < y + 11 && (px - (x + 9)).abs() <= 1;
                let body = py >= y + 11;
                if head || body {
                    put(out, px, py, [(70.0 * fl) as u8, (60.0 * fl) as u8, (66.0 * fl) as u8]);
                }
            }
        }
        // LIVE.
        if story.is_some() {
            let mut cx = x + 2;
            for c in "LIVE".chars() {
                for (row, bits) in glyph(c).iter().enumerate() {
                    for col in 0..3 {
                        if bits & (4 >> col) != 0 {
                            put(out, cx + col, y + 2 + row as i32, [255, 240, 230]);
                        }
                    }
                }
                cx += 4;
            }
        }
        // The crawl along the bottom strip.
        let n = line.chars().count() as i32;
        let len = n * 4 + W;
        let shift = ((t * 14.0) as i32 + k as i32 * 37) % len.max(1);
        for (j, c) in line.chars().enumerate() {
            let cx0 = x + W - 1 - shift + j as i32 * 4;
            if cx0 + 3 <= x + 1 || cx0 >= x + W - 1 {
                continue;
            }
            for (row, bits) in glyph(c).iter().enumerate() {
                for col in 0..3 {
                    let px = cx0 + col;
                    if bits & (4 >> col) != 0 && px > x && px < x + W - 1 {
                        put(out, px, y + H - 7 + row as i32, [24, 20, 28]);
                    }
                }
            }
        }
    }
}

/// A lost peer's remains: a curled shard of dark chitin with veins that
/// pulse teal, a faint halo and motes rising off it.
fn draw_relic(g: &crate::sim::game::Game, view: &View, out: &mut [u8], t: f32) {
    let Some(r) = &g.relic else { return };
    let (x, y) = (r.x as i32, r.y as i32);
    let pulse = 0.5 + 0.5 * (t * 2.2).sin();
    let hold = r.hold / crate::sim::relics::ABSORB_S;
    // Halo.
    let rad = 22.0 + 6.0 * pulse + hold * 14.0;
    for dy in -(rad as i32)..=(rad as i32) {
        for dx in -(rad as i32)..=(rad as i32) {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d < rad {
                let a = (1.0 - d / rad).powi(2) * (0.18 + 0.12 * pulse + hold * 0.4);
                blend(out, view, x + dx, y - 8 + dy, [110, 255, 225], a * 1.4);
            }
        }
    }
    // The shard: a hooked fragment of plate, darker at the edge.
    const SHAPE: [&str; 8] = [
        "..##..", ".####.", "##o###", "#o##o#", "##o##.", ".##o#.", ".###..", "..#...",
    ];
    for (row, line) in SHAPE.iter().enumerate() {
        for (col, c) in line.chars().enumerate() {
            let (px, py) = (x - 6 + col as i32 * 2, y - 16 + row as i32 * 2);
            let col = match c {
                '#' => [34, 26, 40],
                'o' => {
                    let k = 0.4 + 0.6 * pulse;
                    [(60.0 + 50.0 * k) as u8, (150.0 + 105.0 * k) as u8, (140.0 + 85.0 * k) as u8]
                }
                _ => continue,
            };
            for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                blend(out, view, px + ox, py + oy, col, 1.0);
            }
        }
    }
    // Motes.
    for k in 0..4 {
        let ph = (t * 0.6 + k as f32 * 0.25).fract();
        let mx = x as f32 + ((k as f32 * 2.3 + t * 1.1).sin()) * 4.0;
        let my = y as f32 - 12.0 - ph * 34.0;
        blend(out, view, mx as i32, my as i32, [140, 255, 230], 0.8 * (1.0 - ph));
    }
}

/// Tile size of the light map (cells).
const LT: usize = 8;

/// Light the frame: the open street takes the hour's ambient, rooms behind
/// the cutaway light up warm at night (not all of them), and fire, headlights,
/// sirens and the searchlight throw light around. Rain falls over the open.
/// `cover`: per pixel, 1 where a shut front wall is painted, 2 on a lit
/// window in it (it keeps its glow), 0 elsewhere.
pub fn light(g: &crate::sim::game::Game, view: &View, look: &Look, base: &[u8], cover: &[u8], out: &mut [u8]) {
    let world = &g.world;
    let ground = g.street.ground;
    if look.night < 0.005 && look.dusk < 0.005 && look.rain < 0.005 {
        return;
    }
    let ox = view.x.floor() as i32;
    let oy = view.y.floor() as i32;
    // Ambient in the open: a navy night, a warm dusk, a grey rain.
    let mut amb = mix([1.0, 1.0, 1.0], [0.2, 0.25, 0.44], look.night * look.dark);
    let dt = look.dusk * (1.0 - look.night * 0.7) * 0.7;
    amb = [amb[0] * (1.0 + 0.08 * dt), amb[1] * (1.0 - 0.12 * dt), amb[2] * (1.0 - 0.26 * dt)];
    let wet = 1.0 - 0.2 * look.rain;
    amb = [amb[0] * wet, amb[1] * wet, amb[2] * (1.0 - 0.12 * look.rain)];
    let room = mix(amb, [1.02, 0.88, 0.66], look.night);
    // A room's light: a whole storey of a building (or half of a wide one), lit or not.
    let room_k = |wx: i32, wy: i32| -> Option<[f32; 3]> {
        let i = g.street.buildings.iter().position(|b| wx >= b.x0 && wx < b.x1 && wy > b.top && wy < ground)?;
        let bb = &g.street.buildings[i];
        let rx = i as i32 * 4 + if bb.x1 - bb.x0 > 220 && wx > (bb.x0 + bb.x1) / 2 { 1 } else { 0 };
        let ry = (ground - wy).div_euclid(crate::sim::worldgen::STOREY);
        // Shops and pubs keep the ground floor lit, a little brighter.
        if ry == 0 && matches!(bb.style, crate::sim::worldgen::Style::Shop | crate::sim::worldgen::Style::Pub) {
            return Some(mix(amb, [1.12, 0.98, 0.78], look.night));
        }
        let on = (hash2(rx, ry, 313) % 100) as f32 / 100.0 < late_k(look.hour);
        Some(if on { room } else { [amb[0] * 0.7, amb[1] * 0.7, amb[2] * 0.75] })
    };

    // The light map: sources added per tile, then blurred.
    let (tw, th) = (view.w / LT + 3, view.h / LT + 3);
    let mut lm = vec![[0f32; 3]; tw * th];
    let strength = 0.25 + 0.75 * look.night.max(look.rain * 0.5);
    let mut add = |x: f32, y: f32, c: [f32; 3], k: f32| {
        let tx = ((x - ox as f32) / LT as f32 + 1.0).floor();
        let ty = ((y - oy as f32) / LT as f32 + 1.0).floor();
        if tx < 0.0 || ty < 0.0 || tx as usize >= tw || ty as usize >= th {
            return;
        }
        let l = &mut lm[ty as usize * tw + tx as usize];
        for i in 0..3 {
            l[i] += c[i] * k * strength;
        }
    };
    let mut lamps: Vec<(f32, f32)> = Vec::new();
    let lamp_on = look.night.max(look.rain * 0.4);
    // Glowing cells (fire, souls, isotope), sampled every other cell.
    for sy in (0..view.h).step_by(2) {
        for sx in (0..view.w).step_by(2) {
            let (wx, wy) = (ox + sx as i32, oy + sy as i32);
            if !world.inside(wx, wy) {
                continue;
            }
            let m = Mat::from_u8(world.mat[world.idx(wx as usize, wy as usize)]);
            if m == Mat::Lamp {
                // Lamp heads: gathered, lit below as cones (per pixel, later).
                if !lamps.iter().any(|&(lx, ly): &(f32, f32)| (lx - wx as f32).abs() < 14.0 && (ly - wy as f32).abs() < 8.0) {
                    lamps.push((wx as f32 + 4.0, wy as f32 + 2.0));
                }
                continue;
            }
            if m != Mat::Air && m.props().glow {
                let c = if m == Mat::Fire { [1.0, 0.55, 0.22] } else { let r = m.props().rgb; [r[0] as f32 / 255.0, r[1] as f32 / 255.0, r[2] as f32 / 255.0] };
                add(wx as f32, wy as f32, c, if m == Mat::Neon { 0.03 } else { 0.05 });
            }
        }
    }
    // People on fire.
    for p in &g.people.list {
        if p.burning > 0.0 {
            let (x, y) = p.centre();
            add(x, y, [1.0, 0.5, 0.2], 0.9);
        }
    }
    // Cars: headlights ahead after dark; police lights flash red and blue.
    for c in &g.vehicles.cars {
        if look.night > 0.2 {
            for k in 1..6 {
                add(c.x + c.dir * (c.len * 0.5 + k as f32 * 10.0), c.y - c.height * 0.3, [1.0, 0.95, 0.8], 0.5 * look.night / k as f32);
            }
        }
        if c.siren {
            let red = ((look.t * 6.0) as i32 + c.id as i32) % 2 == 0;
            add(c.x, c.y - c.height - 4.0, if red { [1.0, 0.1, 0.1] } else { [0.15, 0.3, 1.0] }, 1.6);
        }
    }
    if let Some(h) = g.vehicles.heli.as_ref() {
        let (x1, y1) = h.light;
        add(x1, y1 - 6.0, [0.95, 0.95, 1.0], 2.2);
        add(x1 - 12.0, y1 - 6.0, [0.95, 0.95, 1.0], 1.0);
        add(x1 + 12.0, y1 - 6.0, [0.95, 0.95, 1.0], 1.0);
    }
    // Blur: two box passes each way (radius 2 tiles, ~1.3 m of falloff).
    let mut tmp = lm.clone();
    for _ in 0..2 {
        for y in 0..th {
            for x in 0..tw {
                let mut s = [0f32; 3];
                for dx in -2i32..=2 {
                    let xx = (x as i32 + dx).clamp(0, tw as i32 - 1) as usize;
                    let v = lm[y * tw + xx];
                    s = [s[0] + v[0], s[1] + v[1], s[2] + v[2]];
                }
                tmp[y * tw + x] = [s[0] / 5.0, s[1] / 5.0, s[2] / 5.0];
            }
        }
        for y in 0..th {
            for x in 0..tw {
                let mut s = [0f32; 3];
                for dy in -2i32..=2 {
                    let yy = (y as i32 + dy).clamp(0, th as i32 - 1) as usize;
                    let v = tmp[yy * tw + x];
                    s = [s[0] + v[0], s[1] + v[1], s[2] + v[2]];
                }
                lm[y * tw + x] = [s[0] / 5.0 * 2.2, s[1] / 5.0 * 2.2, s[2] / 5.0 * 2.2];
            }
        }
    }
    let sample = |sx: usize, sy: usize| -> [f32; 3] {
        // Bilinear between tile centres.
        let fx = sx as f32 / LT as f32 + 0.5;
        let fy = sy as f32 / LT as f32 + 0.5;
        let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
        let (ax, ay) = (fx - x0 as f32, fy - y0 as f32);
        let at = |x: usize, y: usize| lm[y.min(th - 1) * tw + x.min(tw - 1)];
        let (a, b, c, d) = (at(x0, y0), at(x0 + 1, y0), at(x0, y0 + 1), at(x0 + 1, y0 + 1));
        let mut r = [0f32; 3];
        for i in 0..3 {
            r[i] = (a[i] * (1.0 - ax) + b[i] * ax) * (1.0 - ay) + (c[i] * (1.0 - ax) + d[i] * ax) * ay;
        }
        r
    };
    let streak_len = 3 + (look.rain * 4.0) as i32;
    let lamp_e = |wx: i32, wy: i32| -> f32 {
        if lamp_on <= 0.05 {
            return 0.0;
        }
        let mut e = 0.0;
        for &(lx, ly) in &lamps {
            let dx = (wx as f32 - lx).abs();
            let dy = wy as f32 - ly;
            if dy > 0.0 && dy < 125.0 {
                let half = 6.0 + dy * 0.6;
                if dx < half {
                    let a = 1.0 - dx / half;
                    e += a * a * (0.35 + 0.65 * (dy / 125.0)) * 0.75;
                }
            }
            let r = (dx * dx + dy * dy).sqrt();
            if r < 16.0 {
                e += (1.0 - r / 16.0) * 0.6;
            }
        }
        e * lamp_on
    };
    for sy in 0..view.h {
        let wy = oy + sy as i32;
        for sx in 0..view.w {
            let wx = ox + sx as i32;
            let o = (sy * view.w + sx) * 4;
            let inside = world.inside(wx, wy);
            let (cell, back) = if inside {
                let i = world.idx(wx as usize, wy as usize);
                (Mat::from_u8(world.mat[i]), world.bg[i])
            } else {
                (Mat::Air, if wy < ground { bg::SKY } else { bg::BRICK })
            };
            let open = back == bg::SKY || back == bg::WINDOW;
            let same = out[o] == base[o] && out[o + 1] == base[o + 1] && out[o + 2] == base[o + 2];
            let front = cover[sy * view.w + sx];
            // The sky itself is already painted for the hour.
            if cell == Mat::Air && open && same && front == 0 {
                // A lamp's light hangs in the air a little (more in rain).
                let e = lamp_e(wx, wy) * (0.3 + 0.3 * look.rain);
                if e > 0.0 {
                    for (i, t) in [255.0, 214.0, 150.0].iter().enumerate() {
                        out[o + i] = (out[o + i] as f32 + t * e).min(255.0) as u8;
                    }
                }
                if look.rain > 0.0 && back == bg::SKY {
                    rain_streak(out, o, sx, sy, look, streak_len);
                }
                continue;
            }
            // What glows keeps its own light (a lit window too).
            if same && ((cell != Mat::Air && cell.props().glow) || front == 2) {
                continue;
            }
            // People and things drawn over the world take the light of the room
            // they stand in, not of the window behind them.
            // A front wall (and whoever passes in front of it) is out in the street.
            let mut k = if front > 0 {
                amb
            } else if !same || (!open && wy < ground && inside) {
                room_k(wx, wy).unwrap_or(amb)
            } else {
                amb
            };
            // Whoever is drawn over the world stays readable at night.
            if !same {
                let floor = 0.55 + 0.2 * (1.0 - look.dark);
                k = [k[0].max(floor), k[1].max(floor * 0.97), k[2].max(floor * 0.95)];
            }
            let l = sample(sx, sy);
            k = [k[0] + l[0], k[1] + l[1], k[2] + l[2]];
            // Street lamps: a soft cone down to the pavement and a halo round the head.
            let e = lamp_e(wx, wy);
            if e > 0.0 {
                k = [k[0] + e, k[1] + e * 0.86, k[2] + e * 0.6];
            }
            let mut c = [out[o] as f32 * k[0], out[o + 1] as f32 * k[1], out[o + 2] as f32 * k[2]];
            // Wet tops in the open catch the sky.
            if look.rain > 0.0 && same && open && cell.kind() == crate::sim::material::Kind::Solid && inside && world.get(wx, wy - 1) == Mat::Air {
                let sh = 0.35 * look.rain;
                c = mix(c, [150.0 * amb[0] + 40.0, 160.0 * amb[1] + 40.0, 180.0 * amb[2] + 40.0], sh);
            }
            out[o] = c[0].clamp(0.0, 255.0) as u8;
            out[o + 1] = c[1].clamp(0.0, 255.0) as u8;
            out[o + 2] = c[2].clamp(0.0, 255.0) as u8;
            if look.rain > 0.0 && open && cell == Mat::Air {
                rain_streak(out, o, sx, sy, look, streak_len);
            }
        }
    }
}

/// The share of rooms with a light on: after one in the morning, fewer.
fn late_k(hour: f32) -> f32 {
    if hour > 1.0 && hour < 6.0 { 0.45 } else { 0.78 }
}

/// A slanting streak of rain through this pixel, if one passes.
fn rain_streak(out: &mut [u8], o: usize, sx: usize, sy: usize, look: &Look, len: i32) {
    let col = sx as i32 + sy as i32 / 4;
    let h = hash2(col, 0, 907);
    if (h % 1000) as f32 > look.rain * 420.0 {
        return;
    }
    let speed = 380.0 + (h % 90) as f32;
    let period = 46 + (h % 31) as i32;
    let v = (sy as i32 - (look.t * speed) as i32 + (h % 997) as i32).rem_euclid(period);
    if v < len {
        let a = 0.5 * (1.0 - v as f32 / len as f32);
        for i in 0..3 {
            let c = [168.0, 178.0, 196.0][i];
            out[o + i] = (out[o + i] as f32 * (1.0 - a) + c * a) as u8;
        }
    }
}
