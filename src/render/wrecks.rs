//! Drawing for `sim/wrecks.rs`: road vehicles and what comes off them.
//!
//! Each vehicle's side is painted once into a flat sheet (at twice the size, kept until something
//! about it changes), then the sheet is drawn through its lattice of dents, so a bent car is the
//! same car, bent. Wheels, flames and lights go on top.

use super::draw::{mix, mul, Canvas};
use super::Frame;
use crate::rng::hash2;
use crate::sim::game::Game;
use crate::sim::vehicles::{VKind, VState, Vehicle};
use crate::sim::wrecks::*;
use macroquad::math::{vec2, Vec2};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Sheet pixels per cell.
const SS: f32 = 2.0;
const GLOW: u32 = 0x0200_0000;
const SOLID: u32 = 0x0100_0000;

/// A painted side: 0 is nothing, else SOLID or GLOW and a colour.
struct Sheet {
    w: i32,
    h: i32,
    /// Local coordinates of its bottom left corner.
    x0: f32,
    y0: f32,
    px: Vec<u32>,
}

impl Sheet {
    #[inline]
    fn at(&self, x: f32, y: f32) -> u32 {
        let (u, v) = (((x - self.x0) * SS) as i32, ((y - self.y0) * SS) as i32);
        if u < 0 || v < 0 || u >= self.w || v >= self.h {
            0
        } else {
            self.px[(v * self.w + u) as usize]
        }
    }
}

thread_local! {
    static SHEETS: RefCell<HashMap<u64, Rc<Sheet>>> = RefCell::new(HashMap::new());
}

/// How far a sheet reaches past the body: along it, and up.
fn margins(k: VKind) -> (f32, f32) {
    if k == VKind::Tank { (15.0, 2.0) } else { (3.0, 3.0) }
}

fn sheet(v: &Vehicle, you: u32) -> Rc<Sheet> {
    let blood = (v.dmg.blood * 4.0).ceil() as u64;
    let crew = if v.exploded { 0 } else { v.dmg.crew.min(15) as u64 };
    // The paint, the parts, the people: anything the picture depends on.
    let mut key = v.kind as u64 | (v.dmg.off as u64) << 4 | (v.exploded as u64) << 14 | crew << 15 | blood << 19;
    key = key.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ v.color as u64 ^ (you as u64) << 26;
    if v.exploded || crew > 0 || blood > 0 {
        key ^= (v.dmg.id as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    }
    if v.kind == VKind::Tank {
        // Its tracks turn.
        key ^= ((v.pos.x / 3.0) as i64 as u64 & 1) << 60;
    }
    SHEETS.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(s) = m.get(&key) {
            return s.clone();
        }
        if m.len() > 160 {
            m.clear();
        }
        let (mx, my) = margins(v.kind);
        let (w, h) = (((v.w + mx * 2.0) * SS) as i32, ((v.h + my + 1.0) * SS) as i32);
        let (x0, y0) = (-v.w * 0.5 - mx, -1.0);
        let mut px = vec![0u32; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                let (fx, up) = (x0 + (x as f32 + 0.5) / SS, y0 + (y as f32 + 0.5) / SS);
                let c = if v.kind == VKind::Tank { super::figs::vehicle_px(v, fx * v.facing, up, 0.0) } else { paint(v, fx, up, you) };
                if let Some((c, glow)) = c {
                    px[(y * w + x) as usize] = (c & 0xff_ffff) | if glow { GLOW } else { SOLID };
                }
            }
        }
        let s = Rc::new(Sheet { w, h, x0, y0, px });
        m.insert(key, s.clone());
        s
    })
}

/// How a cab sits on a body: the shoulder, the roof, and the four corners of the glasshouse.
struct Lines {
    sill: f32,
    shoulder: f32,
    /// The bonnet's back edge and the boot's front.
    front: f32,
    back: f32,
    /// The roof's front and back corners.
    roof_f: f32,
    roof_b: f32,
    /// Bottom of the side glass, and the pillars' positions.
    glass: f32,
}

fn lines(v: &Vehicle) -> Lines {
    let (hw, h) = (v.w * 0.5, v.h);
    match v.kind {
        VKind::Car | VKind::Police => Lines { sill: 3.2, shoulder: h * 0.57, front: hw * 0.47, back: -hw * 0.72, roof_f: hw * 0.16, roof_b: -hw * 0.46, glass: h * 0.6 },
        VKind::Coach => Lines { sill: 4.0, shoulder: h, front: hw - 1.0, back: -hw, roof_f: hw - 5.0, roof_b: -hw + 1.0, glass: h * 0.5 },
        VKind::Truck => Lines { sill: 5.0, shoulder: h * 0.42, front: hw - 1.5, back: -hw, roof_f: hw - 5.0, roof_b: hw * 0.5, glass: h * 0.62 },
        VKind::Van => Lines { sill: 3.6, shoulder: h * 0.5, front: hw * 0.72, back: -hw, roof_f: hw * 0.4, roof_b: -hw + 1.0, glass: h * 0.58 },
        _ => Lines { sill: 4.2, shoulder: h * 0.5, front: hw * 0.8, back: -hw, roof_f: hw * 0.55, roof_b: -hw + 1.0, glass: h * 0.58 },
    }
}

/// The side of a road vehicle at (forward, up), or nothing. `you`: your coat, if you're driving.
fn paint(v: &Vehicle, x: f32, y: f32, you: u32) -> Option<(u32, bool)> {
    let l = lines(v);
    let (hw, h) = (v.w * 0.5, v.h);
    let k = v.kind;
    let small = matches!(k, VKind::Car | VKind::Police);
    let off = v.dmg.off;
    let gone = |p: u16| off & p != 0;
    let burnt = v.exploded;
    let id = v.dmg.id as i32;
    let grain = (hash2((x * 2.0) as i32 + 500, (y * 2.0) as i32, 11 + if burnt { id as u32 } else { 0 }) % 100) as f32 * 0.01;
    let coat = if burnt { mix(0x1e1a18, if grain > 0.55 { 0x4e2c1a } else { 0x2c2826 }, grain) } else { v.color };
    let wr = k.wheel_r();
    // Wheel arches.
    let hub = hw * HUB;
    let da = vec2(x.abs() - hub, y - wr).length();
    if da < wr + 1.4 {
        return if y > wr * 0.9 || da < wr { Some((0x0b0b0d, false)) } else { None };
    }
    // The outline: the lower body, then what stands on it.
    let cab_f = |y: f32| l.front + (l.roof_f - l.front) * ((y - l.shoulder) / (h - l.shoulder)).clamp(0.0, 1.0);
    let cab_b = |y: f32| l.back + (l.roof_b - l.back) * ((y - l.shoulder) / (h - l.shoulder)).clamp(0.0, 1.0);
    let ends = hw - if y > l.shoulder - 2.0 || y < l.sill + 1.0 { 0.9 } else { 0.0 };
    // Bonnets and boots fall away a little to the ends.
    let deck = l.shoulder - if x > l.front { (x - l.front) * if small { 0.12 } else { 0.35 } } else if small && x < l.back { (l.back - x) * 0.1 } else { 0.0 };
    let lower = y >= l.sill && y < deck && x.abs() < ends;
    let upper = y >= l.shoulder.min(deck) && y < h && x < cab_f(y) && x > cab_b(y);
    let bed = k == VKind::Truck && y >= l.shoulder && y < h && x > -hw && x < hw * 0.42;
    if !(lower || upper || bed) {
        // Bumpers stand proud; a mirror; the light bar.
        if !gone(BUMPER_F) && x > hw - 1.5 && x < hw + 1.2 && y > l.sill && y < l.sill + 3.2 || !gone(BUMPER_R) && x < -hw + 1.5 && x > -hw - 1.2 && y > l.sill && y < l.sill + 3.2 {
            return Some((if burnt { 0x201c1a } else if y > l.sill + 2.2 { 0x60646a } else { 0x34363a }, false));
        }
        if small && !gone(DOOR) && (x - l.front + 1.5).abs() < 1.2 && y > l.glass && y < l.glass + 2.2 {
            return Some((mul(coat, 0.7), false));
        }
        if k == VKind::Police && !burnt && y >= h && y < h + 2.0 && (x + hw * 0.15).abs() < 6.0 {
            return Some((if x < -hw * 0.15 { 0x2850c8 } else { 0x8a2030 }, false));
        }
        return None;
    }
    // Blood up the front and over the bonnet.
    let wet = v.dmg.blood > 0.0 && {
        let near = ((x - hw * 0.1) / (hw * 0.9)).clamp(0.0, 1.0);
        let blot = (hash2((x * 0.5) as i32 + 40, (y * 0.6) as i32, id as u32) % 100) as f32 * 0.01;
        blot * 0.75 + grain * 0.25 < v.dmg.blood * near * 0.95
    };
    let blood = if grain > 0.5 { 0x7a0c14 } else { 0x9a1420 };
    // Lights.
    let lamp = y > deck - 4.6 && y < deck - 1.6;
    if lower && lamp && !burnt {
        if x > hw - 3.2 {
            return Some(if gone(BUMPER_F) { (0x17181c, false) } else { (0xfff2c0, true) });
        }
        if x < -hw + 2.2 {
            return Some(if gone(BUMPER_R) { (0x17181c, false) } else { (0xe02424, true) });
        }
    }
    // Where a panel's missing, what was behind it.
    let guts = |deep: u32| -> Option<(u32, bool)> { Some((if burnt { 0x141110 } else { deep }, false)) };
    if lower && small && gone(BONNET) && x > l.front + 0.5 && x < hw - 3.0 && y > l.sill + 3.0 {
        // The engine: a block, a battery, a pipe.
        let c = if (x - l.front - 6.0).abs() < 3.6 && y < deck - 1.5 { if y > deck - 3.0 { 0x9aa0a4 } else { 0x585e64 } } else if (x - l.front - 11.5).abs() < 1.4 && y < deck - 2.0 { 0x9a3a2a } else if (y - l.sill - 5.0).abs() < 0.5 { 0x7a5a34 } else { 0x1a1b1e };
        return if y > deck - 1.0 { None } else { guts(c) };
    }
    if lower && small && gone(BOOT) && x < l.back - 0.5 && y > l.sill + 3.6 {
        return if y > deck - 2.0 { None } else { guts(if y < l.sill + 5.0 { 0x3a342e } else { 0x17161a }) };
    }
    let (door_a, door_b) = if small { (-hw * 0.16, hw * 0.4) } else { (l.roof_f - hw * 0.34, (l.roof_f + hw * 0.06).min(l.front - 2.0)) };
    if lower && gone(DOOR) && x > door_a && x < door_b && y > l.sill + 1.6 {
        // Inside: a seat, the wheel.
        let seat = x < door_a + 4.0 && x > door_a + 1.0 || y < l.sill + 4.4 && x < door_b - 4.0 && x > door_a + 1.0;
        return guts(if seat { 0x4a4038 } else if (x - door_b + 2.6).abs() < 0.6 && y > l.sill + 5.0 { 0x3a3a40 } else { 0x131316 });
    }
    // The glasshouse.
    let pane = {
        let inset = y > l.glass && y < h - 1.6;
        let fwd = cab_f(y) - x;
        let aft = x - cab_b(y);
        if small {
            let mid = -hw * 0.14;
            if !inset || !upper || fwd < 0.0 {
                None
            } else if fwd < 2.4 {
                Some(SCREEN)
            } else if aft < 2.4 {
                Some(REAR)
            } else if fwd < 3.8 || aft < 3.8 || (x - mid).abs() < 0.9 {
                None
            } else {
                Some(SIDES)
            }
        } else if k == VKind::Coach {
            let cell = (x + hw).rem_euclid(14.0);
            if !(y > l.glass && y < h - 4.0) {
                None
            } else if fwd < 6.0 {
                Some(SCREEN)
            } else if cell > 1.6 && aft > 2.0 {
                Some(SIDES)
            } else {
                None
            }
        } else {
            let back = door_a + 1.0;
            if !inset || !upper || x < back {
                None
            } else if fwd < 2.4 {
                Some(SCREEN)
            } else if fwd > 3.8 && x < door_b + 2.0 {
                Some(SIDES)
            } else {
                None
            }
        }
    };
    if let Some(p) = pane {
        // Who's in there: head and shoulders.
        let seat = |n: u8| -> Vec2 {
            if small {
                vec2(hw * 0.1 - n as f32 * 11.0, l.glass + 2.6)
            } else if k == VKind::Coach {
                vec2(hw - 9.0 - n as f32 * 14.0 / 1.4, l.glass + 4.0)
            } else {
                vec2(door_b - 5.0 - n as f32 * 7.0, l.glass + 3.2)
            }
        };
        let r = if small { 2.7 } else { 3.0 };
        let n = if you != 0 { 1 } else { v.dmg.crew.min(12) };
        for s in 0..n {
            let q = vec2(x, y) - seat(s);
            let (hair, skin, shirt) = if you != 0 { (0x201a18, 0xd8b898, you) } else { looks(v.dmg.id, s) };
            if q.length() < r {
                let c = if q.y > 0.9 || q.x < -1.4 { hair } else if (q.x - 1.3).abs() < 0.5 && q.y.abs() < 0.5 { 0x141014 } else { skin };
                return Some((if gone(p) { c } else { mix(c, 0x7aa0b4, 0.28) }, false));
            }
            if q.y < -1.6 && q.x.abs() < 3.6 {
                return Some((if gone(p) { shirt } else { mix(shirt, 0x7aa0b4, 0.3) }, false));
            }
        }
        if burnt {
            return if k == VKind::Coach && grain > 0.9 || y < l.glass + 1.0 { Some((0x100e0d, false)) } else { None };
        }
        if gone(p) {
            // Teeth of glass round the frame, and straight through.
            return if y < l.glass + 1.0 && grain > 0.45 { Some((0xb8d4dc, false)) } else { None };
        }
        if wet && p == SCREEN {
            return Some((blood, false));
        }
        let shine = ((x + y * 1.1).rem_euclid(11.0)) < 2.4;
        return Some((if shine { 0x9cc0d0 } else { mix(0x3c5a6e, 0x6e98ae, ((y - l.glass) / (h - l.glass)).clamp(0.0, 1.0)) }, false));
    }
    if burnt {
        return Some((mul(coat, if y > h - 1.2 { 1.3 } else { 1.0 }), false));
    }
    if wet {
        return Some((blood, false));
    }
    // Liveries.
    if lower {
        let mid = (l.sill + l.shoulder) * 0.5;
        match k {
            VKind::Police if y > l.sill + 1.6 && y < deck - 1.6 => {
                let chk = ((x / 5.0).floor() as i32 + (y > mid) as i32) & 1 == 0;
                return Some((if chk { 0x2454c4 } else { 0xd8e024 }, false));
            }
            VKind::Armed if (y - mid).abs() < 1.0 => return Some((0xd0c428, false)),
            VKind::Van if (y - mid - 1.0).abs() < 1.2 && x < hw * 0.3 => return Some((0x3a6ab0, false)),
            _ => {}
        }
    }
    if k == VKind::Decon {
        let (cx, cy) = ((x + hw * 0.3).abs(), y - h * 0.56);
        if cy > -4.5 && cy < 4.5 && cx < (4.5 - cy) * 0.6 {
            return Some((if cy > -3.2 && cx < (4.5 - cy) * 0.6 - 1.3 { mul(coat, 1.0) } else { 0xe4e4e4 }, false));
        }
        if (y - l.shoulder).abs() < 0.8 {
            return Some((0xc87a28, false));
        }
    }
    if k == VKind::Coach && y > l.sill + 2.0 && y < l.glass - 1.0 {
        let sw = y - l.sill - 3.0 - (x + hw) * 0.09;
        if sw.abs() < 1.7 {
            return Some((0xc83a4a, false));
        }
        if (sw - 3.0).abs() < 0.8 {
            return Some((0x2c4a8a, false));
        }
    }
    if bed && !upper {
        // Canvas over hoops.
        let hoop = (x + hw).rem_euclid(11.0);
        let c = if hoop < 1.0 { mul(coat, 0.72) } else { mul(coat, 1.05 - 0.12 * ((hoop - 6.0) / 5.0).powi(2)) };
        return Some((if y > h - 1.5 { mul(c, 1.2) } else { c }, false));
    }
    // Paint: lit along the top, a crease along the side, dirt at the sill, shut lines.
    let top = if upper { h - y } else { deck - y };
    let mut m = 1.0;
    if top < 1.1 {
        m = 1.28;
    } else if lower && (y - (l.sill + l.shoulder) * 0.52).abs() < 0.55 {
        m = 1.12;
    } else if y < l.sill + 2.0 {
        m = 0.66;
    } else if lower && y < (l.sill + l.shoulder) * 0.52 {
        m = 0.86;
    }
    if y > l.sill + 1.2 && (y < l.shoulder || !small) && !matches!(k, VKind::Coach) {
        let shut = (x - door_a).abs().min((x - door_b).abs());
        if shut < 0.45 {
            m *= 0.6;
        }
    }
    if small && lower && (x - l.front).abs() < 0.45 && y > l.shoulder - 3.0 {
        m *= 0.7;
    }
    if lower && !matches!(k, VKind::Coach | VKind::Truck) && (y - l.shoulder + 2.4).abs() < 0.5 && (x - door_a - 2.4).abs() < 1.3 {
        return Some((mix(coat, 0xe0e0e0, 0.55), false));
    }
    if matches!(k, VKind::Armed | VKind::Decon | VKind::Van) && x < door_a && (x + hw).rem_euclid(19.0) < 0.6 && y > l.shoulder {
        m *= 0.82;
    }
    Some((mul(coat, m * (0.97 + 0.05 * grain)), false))
}

/// One triangle of the bent sheet.
fn tri(c: &mut Canvas, s: &Sheet, p: [Vec2; 3], q: [Vec2; 3], shade: f32) {
    let area = (p[1] - p[0]).perp_dot(p[2] - p[0]);
    if area.abs() < 0.05 {
        return;
    }
    let lo = p[0].min(p[1]).min(p[2]);
    let hi = p[0].max(p[1]).max(p[2]);
    let (x0, x1) = ((lo.x.floor() as i32).max(0), (hi.x.ceil() as i32).min(c.w - 1));
    let (y0, y1) = ((lo.y.floor() as i32).max(0), (hi.y.ceil() as i32).min(c.h - 1));
    let inv = 1.0 / area;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let r = vec2(x as f32 + 0.5, y as f32 + 0.5);
            let b1 = (r - p[0]).perp_dot(p[2] - p[0]) * inv;
            let b2 = (p[1] - p[0]).perp_dot(r - p[0]) * inv;
            let b0 = 1.0 - b1 - b2;
            if b0 < -0.001 || b1 < -0.001 || b2 < -0.001 {
                continue;
            }
            let l = q[0] * b0 + q[1] * b1 + q[2] * b2;
            let t = s.at(l.x, l.y);
            if t != 0 {
                let col = t & 0xff_ffff;
                c.put(x, y, if shade != 1.0 && t & GLOW == 0 { mul(col, shade) } else { col });
                if t & GLOW != 0 {
                    c.mark_emit(x, y);
                }
            }
        }
    }
}

/// A road vehicle or a tank, as bent as it is. `you`: your coat's colour when it's you driving.
pub fn vehicle(c: &mut Canvas, v: &Vehicle, t: f32) {
    draw_vehicle(c, v, t, 0)
}

fn draw_vehicle(c: &mut Canvas, v: &Vehicle, t: f32, you: u32) {
    let s = sheet(v, you);
    let (mx, my) = margins(v.kind);
    // Turning round: seen narrow for a moment.
    let turn = 1.0 - 2.0 * v.dmg.turn;
    let wide = if v.dmg.turn > 0.0 { if turn.abs() < 0.3 { 0.3 * if turn < 0.0 { -1.0 } else { 1.0 } } else { turn } } else { 1.0 };
    let (sn, cs) = (v.ang + v.dmg.pitch).sin_cos();
    let ctr = c.to_screen(v.center());
    // An engine ticking over.
    let idle = if v.dmg.crew > 0 && v.state == VState::Stop && !v.exploded { (t * 34.0 + v.dmg.id as f32).sin() * 0.25 } else { 0.0 };
    let to = |l: Vec2| -> Vec2 {
        let (x, y) = (l.x * v.facing * wide, v.h * 0.5 - l.y + idle);
        ctr + vec2(x * cs - y * sn, x * sn + y * cs)
    };
    let bent = v.dmg.shape.worst > 0.3;
    if !bent && wide == 1.0 && sn.abs() < 0.004 && cs > 0.0 {
        // Whole and level: straight across.
        let (w, h) = ((v.w + mx * 2.0) as i32, (v.h + my + 1.0) as i32);
        let (bx, by) = ((ctr.x - v.w * 0.5 - mx).round() as i32, (ctr.y - v.h * 0.5 - my + idle).round() as i32);
        for y in 0..h {
            for x in 0..w {
                let fx = (x as f32 + 0.5 - v.w * 0.5 - mx) * v.facing;
                let p = s.at(fx, v.h + my - y as f32 - 0.5);
                if p != 0 {
                    c.put(bx + x, by + y, p & 0xff_ffff);
                    if p & GLOW != 0 {
                        c.mark_emit(bx + x, by + y);
                    }
                }
            }
        }
    } else {
        // Every lattice cell as two triangles; folded metal catches the light unevenly.
        let node = |i: usize, j: usize| -> (Vec2, Vec2, Vec2) {
            let x = v.w * (i as f32 / (NX - 1) as f32 - 0.5) + if i == 0 { -mx } else if i == NX - 1 { mx } else { 0.0 };
            let y = v.h * j as f32 / (NY - 1) as f32 + if j == 0 { -1.0 } else if j == NY - 1 { my } else { 0.0 };
            let d = v.dmg.shape.d[j * NX + i];
            (to(vec2(x, y) + d), vec2(x, y), d)
        };
        for j in 0..NY - 1 {
            for i in 0..NX - 1 {
                let (a, b, e, f) = (node(i, j), node(i + 1, j), node(i, j + 1), node(i + 1, j + 1));
                let fold = |p: Vec2, q: Vec2, r: Vec2| {
                    let k = ((p - q).length() + (q - r).length()).min(10.0) * 0.045;
                    if k < 0.02 { 1.0 } else { 1.0 - k * if (i + j) % 2 == 0 { 1.0 } else { -0.45 } }
                };
                tri(c, &s, [a.0, b.0, f.0], [a.1, b.1, f.1], fold(a.2, b.2, f.2));
                tri(c, &s, [a.0, f.0, e.0], [a.1, f.1, e.1], fold(e.2, f.2, a.2) * if bent { 0.96 } else { 1.0 });
            }
        }
    }
    if v.kind != VKind::Tank {
        let r = v.kind.wheel_r();
        for (part, side) in [(WHEEL_R, -1.0), (WHEEL_F, 1.0)] {
            let hub = to(v.bent(vec2(side * v.w * 0.5 * HUB, r)));
            if v.dmg.off & part != 0 {
                // The bare hub.
                wheel(c, hub, r * 0.4, 0.0, 0x4a4a4e, 0x2a2a2c);
            } else if v.exploded {
                wheel(c, hub, r * 0.8, v.dmg.spin, 0x3a2a22, 0x120f0e);
            } else {
                let squash = 1.0 - (v.dmg.shape.worst * 0.01).min(0.12);
                wheel(c, hub, r * squash, v.dmg.spin * v.facing, 0x8c9096, 0x131316);
            }
        }
    }
    if v.siren && !v.exploded {
        let on = (t * 8.0) as i32 % 2 == 0;
        for dx in -4..=4 {
            let p = to(v.bent(vec2(dx as f32 - v.w * 0.07, v.h + 1.0)));
            c.glow(p.x as i32, p.y as i32, if (dx < 0) == on { 0x3060ff } else { 0xff2020 }, 1.0);
        }
    }
    // Fire: under the bonnet first, all over it afterwards.
    let burning = v.kind.road() && !v.exploded && v.dmg.burning(v.hp);
    if v.fire > 0.0 || burning {
        let (n, mid, wid, tall) = if burning && v.fire <= 0.0 { (9, v.w * 0.32, 8.0, 10.0) } else { (22, 0.0, v.w * 0.42, 13.0 * (v.fire / 4.0).min(1.0)) };
        for k in 0..n {
            let q = k as f32;
            let x = mid + ((q * 2.399).sin()) * wid;
            let life = (t * (1.6 + (q * 0.71).fract()) + q * 0.37).fract();
            let base = to(v.bent(vec2(x, v.h * if burning { 0.55 } else { 0.7 })));
            let p = base + vec2((t * 9.0 + q * 1.7).sin() * 1.6, -life * tall);
            let a = 1.0 - life;
            let col = if life < 0.35 { 0xffd860 } else if life < 0.7 { 0xff8a24 } else { 0xb03a10 };
            for (ox, oy) in [(0, 0), (1, 0), (0, -1), (1, -1), (0, 1)] {
                c.glow(p.x as i32 + ox, p.y as i32 + oy, col, a * 0.85);
            }
        }
    }
}

/// A wheel at a point on the screen: tyre, rim, spokes that turn.
fn wheel(c: &mut Canvas, at: Vec2, r: f32, spin: f32, rim: u32, tyre: u32) {
    let n = r.ceil() as i32 + 1;
    let (cx, cy) = (at.x.floor(), at.y.floor());
    for dy in -n..=n {
        for dx in -n..=n {
            let q = vec2(dx as f32, dy as f32) + vec2(cx - at.x + 0.5, cy - at.y + 0.5);
            let d = q.length();
            if d > r {
                continue;
            }
            let col = if d > r * 0.62 {
                if q.y < -r * 0.7 { mul(tyre, 1.8) } else { tyre }
            } else if d < r * 0.18 {
                mul(rim, 0.55)
            } else {
                let a = (q.y.atan2(q.x) - spin).rem_euclid(std::f32::consts::TAU / 5.0);
                if a < 0.62 { rim } else { mul(rim, 0.42) }
            };
            c.put(cx as i32 + dx, cy as i32 + dy, col);
        }
    }
}

/// Something that came off: a panel on its edge, a door, a wheel.
fn part(c: &mut Canvas, p: &Part, t: f32) {
    let d = Vec2::from_angle(p.ang);
    if p.wheel() {
        let at = c.to_screen(p.pos);
        let burnt = p.col == 0x2a2624;
        if p.asleep() || p.still > 0.4 {
            // Down on its side.
            let b = p.pos + vec2(0.0, p.r - 1.6);
            c.capsule(b - vec2(p.r - 1.0, 0.0), b + vec2(p.r - 1.0, 0.0), 1.6, 1.6, 0x131316, Some(0x3a3a40));
            c.wrect(b.x - 2.0, b.y - 2.0, 4.0, 1.0, 0x8c9096);
        } else {
            wheel(c, at, p.r, p.ang, if burnt { 0x3a2a22 } else { 0x8c9096 }, 0x131316);
        }
    } else if p.kind == DOOR {
        // Panel below, frame above.
        let n = d.perp();
        for k in 0..=12 {
            let f = p.pos + d * (k as f32 - 6.0);
            c.line(f - n * 0.5, f + n * 4.0, mul(p.col, if k % 12 == 0 { 0.7 } else { 1.0 }), 1.0);
        }
        c.line(p.pos - d * 6.0 - n * 0.5, p.pos + d * 6.0 - n * 0.5, mul(p.col, 1.3), 1.0);
        c.line(p.pos - d * 6.0 - n, p.pos - d * 5.0 - n * 5.0, mul(p.col, 0.8), 1.0);
        c.line(p.pos - d * 5.0 - n * 5.0, p.pos + d * 1.0 - n * 5.0, mul(p.col, 0.9), 1.0);
        c.line(p.pos + d * 1.0 - n * 5.0, p.pos + d * 6.0 - n, mul(p.col, 0.8), 1.0);
    } else {
        let (a, b) = (p.pos - d * p.r, p.pos + d * p.r);
        if matches!(p.kind, BUMPER_F | BUMPER_R) {
            c.capsule(a, b, 1.3, 1.3, 0x3a3c42, Some(0x7a7e86));
        } else {
            // Creased down the middle.
            let m = p.pos - d.perp() * 1.8;
            c.capsule(a, m, 1.1, 1.3, p.col, Some(mul(p.col, 1.4)));
            c.capsule(m, b, 1.3, 1.1, mul(p.col, 0.86), Some(mul(p.col, 1.2)));
        }
    }
    if p.hot > 0.0 {
        let s = c.to_screen(p.pos);
        for k in 0..4 {
            let f = (t * 2.0 + k as f32 * 0.25).fract();
            c.glow(s.x as i32 + ((t * 14.0 + k as f32 * 2.0).sin() * 2.0) as i32, s.y as i32 - (f * 7.0) as i32, if f < 0.4 { 0xffc040 } else { 0xff6a1c }, (1.0 - f) * p.hot.min(1.0));
        }
    }
}

impl Frame {
    /// `front`: false before the people and vehicles, true after them.
    pub(super) fn draw_wrecks(&mut self, g: &Game, t: f32, front: bool) {
        if !front {
            return;
        }
        if let Some(vi) = g.driving() {
            // Drawn again over the people it's among, with you in the seat.
            draw_vehicle(&mut self.c, &g.vehicles.list[vi], t, g.player.coat | 1);
        }
        let (ox, vw) = (self.c.ox as f32, self.c.w as f32);
        for p in g.wrecks.parts.iter().filter(|p| p.pos.x > ox - 20.0 && p.pos.x < ox + vw + 20.0) {
            part(&mut self.c, p, t);
            if p.hot > 0.3 {
                let s = self.c.to_screen(p.pos);
                self.add_light(s.x, s.y, 0xff8030, 60.0 * p.hot.min(1.0), 12.0);
            }
        }
    }
}
