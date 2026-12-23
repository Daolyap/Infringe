//! Figures: people, you, the supes, and vehicles, drawn as shaded capsules and pixel shapes.

use super::draw::*;
use crate::sim::body::*;
use crate::sim::people::{Act, Person, Role};
use crate::sim::player::{Held, PState, Player, PH};
use crate::sim::rival::{Move, RKind, RState, Rival};
use crate::sim::vehicles::{VKind, VState, Vehicle};
use macroquad::math::{vec2, Vec2};

const SHOE: u32 = 0x18161a;

pub fn person(c: &mut Canvas, p: &Person, t: f32) {
    let b = &p.body;
    let s = b.scale;
    let (vest, helmet) = match p.role {
        Role::Police => (Some(0xc8e040), Some(0x14182a)),
        Role::Armed => (None, Some(0x101216)),
        Role::Soldier | Role::Rocket => (None, Some(0x3a4228)),
        Role::Netter | Role::Sonic => (Some(0xd06020), Some(0x18191c)),
        _ if p.kit == 2 => (None, Some(0x14182a)),
        _ => (None, None),
    };
    let sleeve_skin = p.hairstyle == 2 && p.role == Role::Civ && p.kit == 0;
    let dark = 0.72;
    // Blood loss drains the colour out of the skin; fire chars everything.
    let char_ = |c: u32| mix(c, 0x1c1612, p.char_k * 0.85);
    let pale = ((60.0 - p.blood) / 50.0).clamp(0.0, 1.0) * 0.6;
    let skin = char_(mix(p.skin, 0xc4cac6, pale));
    let col = |bone: usize| -> u32 {
        let base = match bone {
            3 | 4 | 5 | 6 => p.pants,
            1 | 2 => p.shirt,
            8 | 10 if sleeve_skin => skin,
            _ => p.shirt,
        };
        let base = char_(base);
        if matches!(bone, 3 | 4 | 7 | 8) {
            mul(base, dark)
        } else {
            base
        }
    };
    let order = [3usize, 4, 7, 8, 2, 1, 5, 6, 9, 10];
    for &bi in order.iter() {
        let (a, e) = b.ends[bi];
        let r = THICK[bi] * s;
        if b.lost[bi] {
            // Left behind: only the stump, where it tore.
            if b.cut[bi] {
                c.disc(b.p[BONES[bi].0], r * 1.05, 0x8a1018);
                c.disc(b.p[BONES[bi].0] + vec2(0.0, 0.8), 0.7, 0xe0d4c4);
            }
            continue;
        }
        let (ra, rb) = match bi {
            2 => (r * 1.05, r * 0.9),
            3 | 5 => (r, r * 0.8),
            4 | 6 => (r * 0.85, r * 0.65),
            7 | 9 => (r, r * 0.85),
            _ => (r, r * 0.8),
        };
        c.capsule(b.p[a], b.p[e], ra, rb, col(bi), Some(mul(col(bi), 1.35)));
        if bi == 2 {
            if let Some(v) = vest {
                // Hi-vis.
                let m = b.p[a] * 0.55 + b.p[e] * 0.45;
                c.capsule(b.p[a] + (b.p[e] - b.p[a]) * 0.1, m, r * 1.06, r * 1.0, v, None);
                c.capsule(m, m + (b.p[e] - b.p[a]) * 0.08, r * 1.06, r * 1.0, 0xd0d0d0, None);
            }
        }
        // Hands and feet.
        if matches!(bi, 8 | 10) {
            let hc = if bi == 8 { mul(skin, dark) } else { skin };
            c.disc(b.p[e], 1.3 * s, hc);
        }
        // A compound fracture: the bone through the skin, and the blood round it.
        if matches!(bi, 4 | 6 | 8 | 10) && p.broken & crate::sim::people::limb_bit(bi) != 0 && !b.cut[bi] {
            let m = (b.p[a] + b.p[e]) * 0.5;
            let along = (b.p[e] - b.p[a]).normalize_or(vec2(0.0, 1.0));
            let out = along.perp() * if bi % 2 == 0 { 1.0 } else { -1.0 };
            c.disc(m, r * 0.9, 0x8a1018);
            c.capsule(m, m + out * 3.0 * s + along * 0.8, 0.6, 0.5, 0xe8e0d0, None);
        }
        if matches!(bi, 4 | 6) {
            let f = p.facing;
            c.capsule(b.p[e] + vec2(-f * 0.5, -0.8), b.p[e] + vec2(f * 2.8 * s, -0.3), 1.2 * s, 1.0 * s, if bi == 4 { mul(SHOE, 0.8) } else { SHOE }, None);
        }
        if b.cut[bi] {
            // Wet ends.
            c.disc(b.p[a], r * 0.9, 0x8a1018);
            let (pa, _) = BONES[bi];
            c.disc(b.p[pa], r * 0.9, 0xa01420);
        }
    }
    super::deep::kit(c, p);
    // Weapon or phone in the near hand.
    if p.standing() {
        let hand = b.p[RHAND];
        let fore = (b.p[RHAND] - b.p[RELB]).normalize_or(vec2(p.facing, 0.0));
        let armed = p.act != Act::Surrender && p.weapon().is_some();
        match p.role {
            _ if !armed && p.role.is_force() => {}
            _ if p.sidearm || p.role == Role::Police => c.capsule(hand - fore * 1.0, hand + fore * 4.0, 0.9, 0.9, 0x18181c, None),
            Role::Armed | Role::Soldier => c.capsule(hand - fore * 5.0, hand + fore * 8.0, 1.1, 0.8, 0x141416, None),
            Role::Rocket => c.capsule(hand - fore * 8.0, hand + fore * 8.0, 2.0, 2.0, 0x4a5236, None),
            Role::Netter => {
                c.capsule(hand - fore * 4.0, hand + fore * 7.0, 1.6, 2.4, 0x3a3c40, None);
                c.disc(hand + fore * 7.5, 1.6, 0xd06020);
            }
            Role::Sonic => {
                c.capsule(hand - fore * 5.0, hand + fore * 6.0, 1.4, 1.4, 0x2a2c30, None);
                c.capsule(hand + fore * 5.0, hand + fore * 8.0, 2.6, 3.4, 0x4a4c52, None);
                let s = c.to_screen(hand + fore * 8.0);
                c.glow(s.x as i32, s.y as i32, 0xa0d0ff, 0.5 + 0.5 * (t * 6.0).sin().abs());
            }
            _ => {}
        }
        if matches!(p.act, Act::Film | Act::Call | Act::Phone) {
            let s = c.to_screen(hand);
            c.glow(s.x as i32, s.y as i32 - 1, 0x80c0ff, 0.9);
            c.glow(s.x as i32, s.y as i32 - 2, 0x80c0ff, 0.9);
        }
    }
    // Head.
    if !p.headless && !b.cut[0] || b.cut[0] {
        if p.headless {
            c.disc(b.p[NECK], 1.8 * s, 0x9a1018);
        } else {
            let h = b.p[HEAD];
            let f = p.facing;
            let hr = 3.3 * s;
            c.disc(h, hr, skin);
            // Beaten: a split lip and a bloody nose, then a swollen eye, then a face of blood.
            if p.hurt_k > 0.15 {
                c.disc(h + vec2(f * hr * 0.7, 1.3), 0.8 * s, 0x8a1018);
                let drip = c.to_screen(h + vec2(f * hr * 0.6, 2.4));
                c.put(drip.x as i32, drip.y as i32, 0x9a1420);
                c.put(drip.x as i32, drip.y as i32 + 1, 0x7a0c14);
            }
            if p.hurt_k > 0.4 {
                c.disc(h + vec2(f * 1.5 * s, -0.4), 1.1 * s, 0x5a2a4a);
                let ch = c.to_screen(b.p[CHEST] + vec2(f * 1.0, -1.0));
                for k in 0..3 {
                    c.put(ch.x as i32 + (k % 2), ch.y as i32 + k, 0x7a1018);
                }
            }
            if p.hurt_k > 0.75 {
                c.disc(h + vec2(f * 1.0, 0.5), hr * 0.75, 0x7a1018);
            }
            // Hair.
            let hair = if p.role == Role::Believer { 0xd0ccc0 } else { p.hair };
            match helmet {
                Some(hc) => {
                    c.capsule(h + vec2(-f * 1.0, -1.2 * s), h + vec2(f * 1.2, -1.6 * s), 3.0 * s, 2.6 * s, hc, Some(mul(hc, 1.6)));
                }
                None => match p.hairstyle {
                    0 => c.capsule(h + vec2(-f * 1.2, -1.2 * s), h + vec2(f * 1.0, -2.0 * s), 2.4 * s, 1.8 * s, hair, None),
                    1 => {
                        c.capsule(h + vec2(-f * 1.0, -1.5 * s), h + vec2(f * 1.2, -2.0 * s), 2.6 * s, 1.8 * s, hair, None);
                        c.capsule(h + vec2(-f * 2.0, -1.0), h + vec2(-f * 2.4, 4.0 * s), 1.6 * s, 1.2 * s, hair, None);
                    }
                    2 => c.capsule(h + vec2(-f * 2.0, -0.5 * s), h + vec2(-f * 1.2, -2.6 * s), 1.4 * s, 1.0 * s, hair, None),
                    _ => {
                        c.capsule(h + vec2(-f * 1.0, -1.5 * s), h + vec2(f * 1.0, -2.0 * s), 2.5 * s, 1.8 * s, hair, None);
                        c.disc(h + vec2(-f * 3.0, -2.4 * s), 1.6 * s, hair);
                    }
                },
            }
            if p.role == Role::Believer {
                c.capsule(h + vec2(-f * 2.0, -1.0), h + vec2(-f * 2.0, 4.0), 2.2 * s, 1.8 * s, 0xc8c4b8, None);
            }
            // Eye and nose.
            let eye = c.to_screen(h + vec2(f * 1.6 * s, -0.4));
            c.put(eye.x as i32, eye.y as i32, if p.alive { 0x141010 } else { 0x5a4040 });
            let nose = c.to_screen(h + vec2(f * (hr + 0.4), 0.4));
            c.put(nose.x as i32, nose.y as i32, mul(skin, 0.85));
            if p.burning > 0.0 {
                let s = c.to_screen(h);
                for k in 0..4 {
                    let fx = (t * 20.0 + k as f32 * 1.7).sin() * 2.0;
                    c.glow(s.x as i32 + fx as i32, s.y as i32 - 4 - k, 0xff8020, 0.8);
                }
            }
        }
    }
    super::life::costume(c, p, t);
}

/// An arm lying in the road.
pub fn limb(c: &mut Canvas, l: &crate::sim::people::Limb) {
    let r = 1.3 * l.scale;
    c.capsule(l.p[0], l.p[1], r, r * 0.85, l.sleeve, Some(mul(l.sleeve, 1.35)));
    c.capsule(l.p[1], l.p[2], r * 0.9, r * 0.7, l.sleeve, Some(mul(l.sleeve, 1.35)));
    c.disc(l.p[2], 1.3 * l.scale, l.skin);
    c.disc(l.p[0], r * 0.95, 0x8a1018);
    c.disc(l.p[0], 0.7, 0xe0d4c4);
}

/// Joints for a standing figure from the shared pose code, scaled up.
fn base_pose(at: Vec2, facing: f32, phase: f32, pose: Pose, aim: Vec2, scale: f32, breathe: f32) -> Vec<Vec2> {
    let mut b = Body::new(at, scale);
    b.pose(&PoseArgs { root: at, facing, phase, pose, aim, breathe }, Vec2::ZERO, true);
    b.p
}

fn rotate_about(ps: &mut [Vec2], c: Vec2, a: f32) {
    let r = Vec2::from_angle(a);
    for p in ps.iter_mut() {
        *p = c + (*p - c).rotate(r);
    }
}

/// Fight joints: fists up, near arm out on a punch.
pub fn fight_arms(j: &mut [Vec2], facing: f32, aim: Vec2, ext: f32, guard: bool, scale: f32) {
    let neck = j[NECK];
    let up = 0.16 * 32.0 * scale;
    let fore = 0.15 * 32.0 * scale;
    // Far arm: guard by the face.
    if guard {
        j[LELB] = neck + vec2(facing * up * 0.55, up * 0.7);
        j[LHAND] = neck + vec2(facing * up * 0.9, -1.0);
    }
    let d = aim.normalize_or(vec2(facing, 0.0));
    if ext > 0.0 {
        j[RELB] = neck + d * up * (0.5 + 0.5 * ext) + vec2(0.0, 1.0);
        j[RHAND] = j[RELB] + d * fore * (0.4 + 0.6 * ext);
    } else if guard {
        j[RELB] = neck + vec2(facing * up * 0.3, up * 0.8);
        j[RHAND] = neck + vec2(facing * up * 0.75, up * 0.2);
    }
}

pub struct FigStyle {
    pub limb: u32,
    pub far: u32,
    pub torso: u32,
    pub rim: u32,
    pub head: u32,
    pub thick: f32,
}

fn draw_fig(c: &mut Canvas, j: &[Vec2], st: &FigStyle, facing: f32, scale: f32) {
    let s = scale;
    let th = st.thick;
    // Far limbs.
    c.capsule(j[PELVIS], j[LKNEE], 2.6 * s * th, 2.1 * s * th, st.far, Some(mul(st.far, 1.4)));
    c.capsule(j[LKNEE], j[LFOOT], 2.0 * s * th, 1.5 * s * th, st.far, Some(mul(st.far, 1.4)));
    c.capsule(j[LFOOT], j[LFOOT] + vec2(facing * 3.2 * s, 0.0), 1.4 * s, 1.1 * s, mul(st.far, 0.8), None);
    c.capsule(j[NECK], j[LELB], 2.0 * s * th, 1.7 * s * th, st.far, Some(mul(st.far, 1.4)));
    c.capsule(j[LELB], j[LHAND], 1.7 * s * th, 1.5 * s * th, st.far, Some(mul(st.far, 1.4)));
    c.disc(j[LHAND], 1.9 * s * th, st.far);
    // Trunk.
    c.capsule(j[CHEST], j[PELVIS], 3.6 * s * th, 2.8 * s * th, st.torso, Some(st.rim));
    c.capsule(j[NECK], j[CHEST], 3.2 * s * th, 3.8 * s * th, st.torso, Some(st.rim));
    // Near limbs.
    c.capsule(j[PELVIS], j[RKNEE], 2.7 * s * th, 2.2 * s * th, st.limb, Some(st.rim));
    c.capsule(j[RKNEE], j[RFOOT], 2.1 * s * th, 1.6 * s * th, st.limb, Some(st.rim));
    c.capsule(j[RFOOT], j[RFOOT] + vec2(facing * 3.4 * s, 0.0), 1.5 * s, 1.2 * s, mul(st.limb, 0.85), None);
}

fn draw_near_arm(c: &mut Canvas, j: &[Vec2], st: &FigStyle, scale: f32) {
    let s = scale;
    let th = st.thick;
    c.capsule(j[NECK], j[RELB], 2.2 * s * th, 1.9 * s * th, st.limb, Some(st.rim));
    c.capsule(j[RELB], j[RHAND], 1.9 * s * th, 1.7 * s * th, st.limb, Some(st.rim));
    c.disc(j[RHAND], 2.1 * s * th, mul(st.limb, 1.1));
}

/// Blood on a figure: hands and forearms first, then the mouth and chest, then everywhere.
/// The pattern is fixed per spot on the body so it doesn't crawl as you move.
fn blood_on(c: &mut Canvas, j: &[Vec2], k: f32, f: f32, scale: f32) {
    if k <= 0.02 {
        return;
    }
    // (from, to, how soon it reddens): hands, forearms, mouth, chest, upper arms, legs.
    let parts: [(usize, usize, f32); 9] = [(RHAND, RELB, 0.0), (LHAND, LELB, 0.05), (HEAD, NECK, 0.15), (NECK, CHEST, 0.25), (RELB, NECK, 0.35), (LELB, NECK, 0.45), (CHEST, PELVIS, 0.55), (PELVIS, RKNEE, 0.7), (PELVIS, LKNEE, 0.8)];
    for (pi, (a, b, from)) in parts.iter().enumerate() {
        let amt = ((k - from) / 0.35).clamp(0.0, 1.0);
        if amt <= 0.0 {
            continue;
        }
        let (pa, pb) = (j[*a], j[*b]);
        let n = ((pb - pa).length() * 1.6 * scale) as i32 + 3;
        for i in 0..n {
            let h = crate::rng::hash2(pi as i32 * 31 + i, 7, 3);
            if (h % 100) as f32 >= amt * 85.0 {
                continue;
            }
            let u = i as f32 / n as f32;
            let side = ((h >> 8) % 5) as f32 - 2.0;
            let p = pa + (pb - pa) * u + vec2(side * 0.5 * scale * f, ((h >> 12) % 3) as f32 - 1.0);
            let col = if (h >> 4) % 3 == 0 { 0x5a0810 } else { 0x8a1018 };
            c.wblend(p.x, p.y, col, 0.75 + amt * 0.25);
        }
    }
    // A wet chin.
    if k > 0.2 {
        let m = j[HEAD] + vec2(f * 2.0, 1.6);
        c.wblend(m.x, m.y, 0x9a1018, 0.9);
        c.wblend(m.x, m.y + 1.0, 0x7a0c14, 0.8);
    }
}

pub fn player(c: &mut Canvas, pl: &Player, t: f32, held_car: bool) {
    let f = pl.facing;
    let at = pl.m.pos;
    let scale = PH as f32 / 32.0 * 1.04;
    let sp = pl.m.vel.x.abs();
    let ground = pl.m.on_ground;
    let pose = if !ground && !pl.flying {
        Pose::Run
    } else if sp > 160.0 {
        Pose::Run
    } else if sp > 10.0 {
        Pose::Walk
    } else {
        Pose::Stand
    };
    let phase = if !ground && !pl.flying { 0.9 } else { pl.phase };
    let breathe = (t * 2.2).sin();
    let mut j = base_pose(at, f, phase, pose, pl.aim, scale, breathe);
    // Arms by action.
    let mut ext = 0.0;
    let mut guard = false;
    match pl.state {
        PState::Punch { t: pt, kind, .. } => {
            let dur = if kind == 2 { 0.3 } else { 0.16 };
            let k = pt / dur;
            ext = if k < 0.35 { k / 0.35 } else { (1.0 - (k - 0.35) / 0.65).max(0.3) };
            guard = true;
        }
        PState::Charge { t: ct } => {
            let pull = (ct / 0.8).min(1.0);
            let d = pl.aim;
            j[RELB] = j[NECK] - d * (5.0 + 2.0 * pull) + vec2(0.0, 2.0);
            j[RHAND] = j[RELB] + vec2(0.0, -3.0) - d * 2.0;
            guard = true;
            fight_arms(&mut j, f, pl.aim, 0.0, true, scale);
            j[RELB] = j[NECK] - d * (5.0 + 2.0 * pull) + vec2(0.0, 2.0);
            j[RHAND] = j[RELB] + vec2(0.0, -3.0) - d * 2.0;
            // Lean back.
            rotate_about(&mut j, at, -f * 0.12 * pull);
        }
        PState::Smash { .. } => {
            ext = 1.0;
            guard = true;
            rotate_about(&mut j, at, f * 0.15);
        }
        _ => {
            if pl.held != Held::None {
                if held_car {
                    j[RELB] = j[NECK] + vec2(f * 2.0, -6.0);
                    j[RHAND] = j[NECK] + vec2(f * 1.0, -12.0);
                    j[LELB] = j[NECK] + vec2(-f * 3.0, -6.0);
                    j[LHAND] = j[NECK] + vec2(-f * 2.0, -12.0);
                } else {
                    ext = 0.85;
                }
            } else if !pl.disguised && (pl.since_hurt < 2.0 || pl.combo_t > -1.0) && ground && sp < 60.0 {
                guard = true;
            }
        }
    }
    if ext > 0.0 || guard {
        let aim = if pl.held != Held::None && !held_car { vec2(f, -0.2) } else { pl.aim };
        fight_arms(&mut j, f, aim, ext, guard, scale);
    }
    // Flight and tumbling rotate the whole body.
    let chest = (j[CHEST] + j[PELVIS]) * 0.5;
    if pl.flying && pl.m.vel.length() > 80.0 {
        let v = pl.m.vel;
        let a = v.x.atan2(-v.y) * 0.8;
        rotate_about(&mut j, chest, a);
        if pl.boosting {
            // Fist first.
            let d = v.normalize_or_zero();
            j[RELB] = j[NECK] + d * 5.0;
            j[RHAND] = j[NECK] + d * 10.0;
        }
    } else if pl.state == PState::Dive {
        rotate_about(&mut j, chest, f * 0.3);
        j[RELB] = j[NECK] + vec2(f * 2.0, 5.0);
        j[RHAND] = j[NECK] + vec2(f * 3.0, 11.0);
    } else if let PState::Knocked { t: kt } = pl.state {
        rotate_about(&mut j, chest, kt * 9.0 * -f);
    } else if let PState::Dead { .. } = pl.state {
        rotate_about(&mut j, at, -f * 1.45);
    }
    // Squash and stretch about the feet.
    let k = pl.land_k;
    if k.abs() > 0.02 {
        let sx = 1.0 + k * 0.22;
        let sy = 1.0 - k * 0.28;
        for p in j.iter_mut() {
            *p = vec2(at.x + (p.x - at.x) * sx, at.y + (p.y - at.y) * sy);
        }
    }
    // Afterimages.
    for (tp, life) in pl.trail.iter() {
        let off = *tp - at;
        let a = life / 0.18 * 0.35;
        for i in [CHEST, PELVIS, HEAD] {
            let p = j[i] + off;
            c.wblend(p.x, p.y, 0x40e0c8, a);
            c.wblend(p.x + 1.0, p.y, 0x40e0c8, a);
        }
    }
    let flash = pl.hit_flash > 0.0;
    if pl.disguised && pl.gun.is_some() && pl.alive() {
        // Arm out, gun on the aim.
        let d = pl.aim;
        j[RELB] = j[NECK] + d * 5.0 + vec2(0.0, 3.0);
        j[RHAND] = j[NECK] + d * 10.0 + vec2(0.0, 2.0);
    }
    if pl.disguised {
        // Their shape: a coat, a face. Only the eye gives it away.
        let st = FigStyle { limb: mul(pl.coat, 0.82), far: pl.pants, torso: pl.coat, rim: mul(pl.coat, 1.4), head: 0xd8b898, thick: 0.85 };
        draw_fig(c, &j, &st, f, scale * 0.92);
        draw_near_arm(c, &j, &st, scale * 0.92);
        let h = j[HEAD];
        c.disc(h, 3.4 * scale * 0.92, st.head);
        c.capsule(h + vec2(-f * 1.2, -1.4), h + vec2(f * 1.0, -2.4), 2.6, 2.0, pl.hair, None);
        let e = c.to_screen(h + vec2(f * 1.8, -0.4));
        c.glow(e.x as i32, e.y as i32, 0x40e0c8, 1.0);
        blood_on(c, &j, pl.bloody, f, scale * 0.92);
        if let Some((w, _)) = pl.gun {
            let hnd = j[RHAND];
            let len = if w == crate::sim::people::Weapon::Rifle { 9.0 } else { 4.5 };
            c.capsule(hnd - pl.aim * 1.0, hnd + pl.aim * len, 0.9, 0.8, 0x18181c, None);
        }
        return;
    }
    let chit = if flash { 0xffffff } else { 0x1c2028 };
    let far = if flash { 0xe0e0e0 } else { 0x101318 };
    let rim = if flash { 0xffffff } else { 0x6a8494 };
    let st = FigStyle { limb: chit, far, torso: mul(chit, 1.15), rim, head: chit, thick: 1.0 };
    c.sil_on = 1;
    draw_fig(c, &j, &st, f, scale);
    // Chest plate and shoulder.
    let cp = j[CHEST] * 0.6 + j[NECK] * 0.4;
    c.capsule(cp + vec2(-f * 1.0, -1.0), cp + vec2(f * 2.4, 1.6), 2.2 * scale, 1.6 * scale, if flash { 0xffffff } else { 0x2c3440 }, Some(rim));
    // Head: a long crested skull, no face.
    let h = j[HEAD];
    let nk = j[NECK];
    let up = (h - nk).normalize_or(vec2(0.0, -1.0));
    let back = vec2(-up.y, up.x) * -f;
    c.capsule(nk, h + up * 1.0, 2.2 * scale, 3.4 * scale, chit, Some(rim));
    c.capsule(h + up * 1.0, h + up * 3.0 + back * 5.0, 2.6 * scale, 1.0 * scale, chit, Some(rim));
    c.capsule(h + up * 2.0, h + up * 6.0 + back * 7.0, 1.2 * scale, 0.5, mul(chit, 1.2), Some(rim));
    draw_near_arm(c, &j, &st, scale);
    c.disc(j[RELB] * 0.3 + j[NECK] * 0.7 + vec2(0.0, 1.0), 2.6 * scale, if flash { 0xffffff } else { 0x2c3440 });
    c.sil_on = 0;
    blood_on(c, &j, pl.bloody, f, scale);
    // The eye slit glows teal along where you look.
    let fwd = vec2(-back.x, -back.y);
    let e0 = h + fwd * 2.2 - up * 0.2;
    let e1 = e0 + fwd * 2.4 + pl.aim * 0.8;
    c.glow_line(e0, e1, 0x40f0d8, 0.6);
    if let PState::Charge { t: ct } = pl.state {
        let k = (ct / 0.8).min(1.0);
        let hs = c.to_screen(j[RHAND]);
        for i in 0..(6.0 * k) as i32 + 2 {
            let a = t * 13.0 + i as f32 * 1.2;
            let r = 4.0 + 5.0 * (1.0 - k);
            c.glow((hs.x + a.cos() * r) as i32, (hs.y + a.sin() * r) as i32, if k >= 1.0 { 0xffffff } else { 0x40e0c8 }, 0.8);
        }
    }
}

pub fn rival(c: &mut Canvas, r: &Rival, t: f32) {
    let (suit, accent, skin) = r.kind.colors();
    let f = r.facing;
    let at = r.m.pos;
    let scale = r.m.h as f32 / 32.0;
    let flying = r.flying() && !r.m.on_ground;
    let sp = r.m.vel.x.abs();
    let pose = match r.state {
        RState::Broken => Pose::Kneel,
        _ if flying => Pose::Stand,
        _ if sp > 160.0 => Pose::Run,
        _ if sp > 10.0 => Pose::Walk,
        _ => Pose::Stand,
    };
    let aim = vec2(f, 0.0);
    let mut j = base_pose(at, f, r.phase * 9.0, pose, aim, scale, (t * 2.0).sin());
    let mut ext = 0.0;
    let mut guard = r.fighting();
    let mut tele = false;
    match r.state {
        RState::Windup { mv, .. } => {
            tele = true;
            if matches!(mv, Move::Combo | Move::Haymaker | Move::Charge) {
                j[RELB] = j[NECK] + vec2(-f * 5.0, 2.0);
                j[RHAND] = j[NECK] + vec2(-f * 6.0, -3.0);
                guard = false;
            }
        }
        RState::Act { mv, t: at2, .. } => match mv {
            Move::Combo | Move::Haymaker => ext = ((at2 * 8.0).sin().abs()).max(0.5),
            Move::Charge | Move::Grab => ext = 1.0,
            Move::Laser | Move::Bolt => ext = 0.8,
            _ => {}
        },
        RState::Knocked { t: kt } => {
            guard = false;
            let chest = (j[CHEST] + j[PELVIS]) * 0.5;
            rotate_about(&mut j, chest, kt * 8.0 * f);
        }
        RState::Broken => {
            guard = false;
            j[HEAD] += vec2(f * 2.0, 2.0);
        }
        _ => {}
    }
    if (ext > 0.0 || guard) && r.state != RState::Broken {
        fight_arms(&mut j, f, vec2(f, 0.0), ext, guard, scale);
    }
    if flying && r.m.vel.length() > 120.0 && !matches!(r.state, RState::Knocked { .. }) {
        let v = r.m.vel;
        let chest = (j[CHEST] + j[PELVIS]) * 0.5;
        rotate_about(&mut j, chest, v.x.atan2(-v.y) * 0.6);
    }
    let flash = r.hit_flash > 0.0;
    let th = match r.kind {
        RKind::Bulwark => 1.35,
        RKind::Regal => 1.2,
        _ => 1.0,
    };
    let st = FigStyle {
        limb: if flash { 0xffffff } else { suit },
        far: if flash { 0xe0e0e0 } else { mul(suit, 0.65) },
        torso: if flash { 0xffffff } else { mix(suit, accent, 0.15) },
        rim: if flash { 0xffffff } else { mul(accent, 1.2) },
        head: skin,
        thick: th,
    };
    // Cape behind.
    if matches!(r.kind, RKind::Paragon | RKind::Prime | RKind::Regal | RKind::Pontifex) {
        let cape = match r.kind {
            RKind::Paragon => 0xb02020,
            RKind::Regal => 0x8a1020,
            RKind::Pontifex => 0xd8c890,
            _ => 0x0c0c10,
        };
        let flow = vec2(-r.m.vel.x * 0.02 - f * 4.0, 12.0 + (t * 5.0).sin() * 2.0);
        c.capsule(j[NECK], j[NECK] + flow, 3.0 * scale, 4.5 * scale, cape, None);
        c.capsule(j[NECK] + flow * 0.5, j[NECK] + flow * 1.25 + vec2(-f * 3.0, 0.0), 4.0 * scale, 3.0 * scale, mul(cape, 0.8), None);
    }
    if r.kind == RKind::Lumen {
        let s = c.to_screen(j[CHEST]);
        for k in 0..14 {
            let a = k as f32 / 14.0 * 6.28 + t;
            let rr = 14.0 + (t * 3.0 + k as f32).sin() * 2.0;
            c.glow((s.x + a.cos() * rr) as i32, (s.y + a.sin() * rr) as i32, 0x60e8ff, 0.35);
        }
    }
    c.sil_on = 2;
    draw_fig(c, &j, &st, f, scale);
    // Emblem.
    let em = j[CHEST] * 0.55 + j[NECK] * 0.45;
    c.disc(em + vec2(f * 1.5, 0.0), 1.6 * scale, if flash { 0xffffff } else { accent });
    // Head.
    let h = j[HEAD];
    let hs = 3.4 * scale * if r.kind == RKind::Bulwark { 1.1 } else { 1.0 };
    c.disc(h, hs, if flash { 0xffffff } else { skin });
    match r.kind {
        RKind::Paragon => c.capsule(h + vec2(-f * 1.2, -1.6 * scale), h + vec2(f * 1.2, -2.4 * scale), 2.6 * scale, 1.6 * scale, 0x3a2410, None),
        RKind::Bulwark => c.capsule(h + vec2(-f * 0.5, -2.0), h + vec2(f * 1.5, -2.0), 1.4 * scale, 1.2 * scale, mul(skin, 0.8), None),
        RKind::Blitz => c.capsule(h + vec2(-f * 2.0, -1.4 * scale), h + vec2(f * 2.0, -1.0 * scale), 3.4 * scale, 1.2 * scale, accent, None),
        RKind::Lumen => c.capsule(h + vec2(-f * 2.0, -1.0 * scale), h + vec2(-f * 3.2, 4.0 * scale), 2.4 * scale, 1.6 * scale, 0xf0e8d0, None),
        RKind::Prime => c.capsule(h + vec2(-f * 1.0, -1.6 * scale), h + vec2(f * 1.2, -2.0 * scale), 2.8 * scale, 2.0 * scale, 0x101010, None),
        RKind::Gravitas => {
            // Slicked hair, a ring of dust orbiting.
            c.capsule(h + vec2(-f * 1.5, -1.6 * scale), h + vec2(f * 1.0, -2.2 * scale), 2.4 * scale, 1.2 * scale, 0x101018, None);
            let s0 = c.to_screen(j[CHEST]);
            for k in 0..8 {
                let a = k as f32 / 8.0 * 6.28 + t * 1.5;
                c.put((s0.x + a.cos() * 16.0) as i32, (s0.y + a.sin() * 6.0) as i32, 0xa070ff);
            }
        }
        RKind::Static => {
            // Big preacher's hair, crackling.
            c.capsule(h + vec2(-f * 1.8, -1.8 * scale), h + vec2(f * 1.5, -3.0 * scale), 3.2 * scale, 2.0 * scale, 0xe8e0c0, None);
            if (t * 9.0).sin() > 0.3 {
                let s0 = c.to_screen(h);
                c.glow(s0.x as i32 + 3, s0.y as i32 - 6, 0x80b0ff, 0.9);
                c.glow(s0.x as i32 - 4, s0.y as i32 - 4, 0x80b0ff, 0.7);
            }
        }
        RKind::Riptide => {
            // Wet sandy hair, a whistle.
            c.capsule(h + vec2(-f * 1.6, -1.6 * scale), h + vec2(f * 1.2, -2.0 * scale), 2.6 * scale, 1.4 * scale, 0xc8a860, None);
            c.disc(j[NECK] + vec2(f * 1.5, 2.0), 0.9, 0xf0f0f0);
        }
        RKind::Regal => {
            // A crown.
            c.capsule(h + vec2(-f * 2.0, -2.6 * scale), h + vec2(f * 2.0, -2.6 * scale), 1.2 * scale, 1.2 * scale, 0xe0c050, None);
            for k in [-1.6f32, 0.0, 1.6] {
                c.disc(h + vec2(k * scale, -4.2 * scale), 0.8 * scale, 0xf0d060);
            }
        }
        RKind::Pontifex => {
            // Mitre and halo.
            c.capsule(h + vec2(0.0, -1.0 * scale), h + vec2(0.0, -6.0 * scale), 2.2 * scale, 1.0 * scale, 0xf4f0e4, None);
            let s0 = c.to_screen(h - vec2(0.0, 9.0 * scale));
            for k in 0..16 {
                let a = k as f32 / 16.0 * 6.28;
                c.glow((s0.x + a.cos() * 6.0) as i32, (s0.y + a.sin() * 2.0) as i32, 0xffc040, 0.8);
            }
        }
        RKind::Hale => {
            // The prototype: a white helm, a black visor, no slit.
            c.disc(h, hs * 1.25, if flash { 0xffffff } else { 0xdcdce2 });
            c.capsule(h + vec2(f * 0.2, -0.6), h + vec2(f * 3.2, -0.2), 1.2, 1.0, 0x101418, None);
        }
        RKind::Handler => {
            // Your shape, grown bigger: a long chitin crest swept back, veins of the ship's teal.
            c.capsule(h + vec2(f * 0.5, -0.5 * scale), h + vec2(-f * 5.0, -3.4 * scale), 2.6 * scale, 1.0 * scale, if flash { 0xffffff } else { 0x1a2a28 }, None);
            let pulse = (t * 3.0).sin() * 0.5 + 0.5;
            for k in [j[CHEST], j[PELVIS], h] {
                let s0 = c.to_screen(k);
                c.glow(s0.x as i32, s0.y as i32, 0x40e0c8, 0.4 + 0.5 * pulse);
            }
        }
        RKind::Warden => {
            // A helmet over the whole head, a visor slit.
            c.disc(h, hs * 1.2, if flash { 0xffffff } else { 0x3a4048 });
            c.capsule(h + vec2(f * 0.5, -0.4), h + vec2(f * 3.0, -0.4), 0.7, 0.7, 0xff8030, None);
        }
    }
    draw_near_arm(c, &j, &st, scale);
    c.sil_on = 0;
    let e = c.to_screen(h + vec2(f * 1.8 * scale, -0.4));
    let eye = match r.kind {
        RKind::Lumen | RKind::Prime | RKind::Static => 0x80f0ff,
        RKind::Handler => 0x40e0c8,
        RKind::Gravitas => 0xc090ff,
        RKind::Pontifex => 0xffc040,
        RKind::Warden => 0xff8030,
        RKind::Hale => 0xff2030,
        _ => 0x101010,
    };
    if matches!(r.kind, RKind::Lumen | RKind::Prime | RKind::Warden | RKind::Hale | RKind::Static | RKind::Gravitas | RKind::Pontifex | RKind::Handler) {
        c.glow(e.x as i32, e.y as i32, eye, 1.0);
    } else {
        c.put(e.x as i32, e.y as i32, eye);
    }
    // Telegraph: the fist flares before it lands.
    if tele {
        let hs = c.to_screen(j[RHAND]);
        let k = ((t * 30.0).sin() * 0.5 + 0.5) * 0.9;
        for dx in -2..=2 {
            c.glow(hs.x as i32 + dx, hs.y as i32, 0xfff0d0, k);
            c.glow(hs.x as i32, hs.y as i32 + dx, 0xfff0d0, k);
        }
    }
    // A counter: a red "!" over the head and a ring. Dash now.
    if let RState::Windup { mv: Move::Counter, .. } = r.state {
        let s = c.to_screen(h - vec2(0.0, 14.0));
        c.text(s.x as i32 - 1, s.y as i32 - 4, "!", 0xff3030, 2, true);
        let cs = c.to_screen(j[CHEST]);
        for k in 0..40 {
            let a = k as f32 / 40.0 * 6.283;
            c.glow((cs.x + a.cos() * 22.0) as i32, (cs.y + a.sin() * 22.0) as i32, 0xff4040, 0.8);
        }
    }
    if r.state == RState::Broken && !r.quiet {
        let s = c.to_screen(h - vec2(0.0, 12.0));
        let k = (t * 5.0).sin() * 0.5 + 0.5;
        c.text(s.x as i32 - 1, s.y as i32 - 4, "E", mix(0x40e0c8, 0xffffff, k), 1, true);
    }
    if r.kind == RKind::Blitz && r.m.vel.length() > 300.0 {
        let s = c.to_screen(j[CHEST]);
        for k in 1..8 {
            c.blend(s.x as i32 - (r.m.vel.x.signum() * k as f32 * 3.0) as i32, s.y as i32 + (k % 3) - 1, accent, 0.5);
        }
    }
}

/// Vehicle colour at local (lx right, ly up from the bottom, both in cells), or None.
fn vehicle_px(v: &Vehicle, lx: f32, ly: f32, t: f32) -> Option<(u32, bool)> {
    let w = v.w;
    let h = v.h;
    let hw = w * 0.5;
    let f = v.facing;
    let fx = lx * f; // forward is +
    let burnt = v.exploded;
    let body = if burnt { mul(v.color, 0.8) } else { v.color };
    if v.kind == VKind::Tank {
        // Tracks, a low hull, a turret and a long gun.
        if ly < 0.0 {
            return None;
        }
        if ly < 11.0 {
            let half = hw - 2.0 - (5.5 - ly).abs() * 0.9;
            if lx.abs() > half {
                return None;
            }
            for k in 0..6 {
                let d = vec2(lx - (k as f32 - 2.5) * 12.5, ly - 5.0).length();
                if d < 4.4 {
                    return Some((if d < 1.4 { 0x8a8a80 } else { 0x3a3e30 }, false));
                }
            }
            return Some((if ((lx + v.pos.x) / 3.0).floor() as i32 & 1 == 0 { 0x24241f } else { 0x181814 }, false));
        }
        if ly < 18.0 && lx.abs() < hw - 3.0 - (ly - 11.0) * 0.6 {
            return Some((mul(body, if ly > 16.5 { 1.2 } else { 0.95 }), false));
        }
        if (18.0..29.0).contains(&ly) && fx > -22.0 + (ly - 18.0) * 0.5 && fx < 16.0 - (ly - 18.0) * 0.8 {
            return Some((mul(body, if ly > 27.5 { 1.25 } else { 1.05 }), false));
        }
        if (22.0..25.5).contains(&ly) && fx >= 8.0 && fx < 54.0 {
            return Some((if fx > 49.0 { 0x22241c } else { mul(body, 0.8) }, false));
        }
        return None;
    }
    if v.kind == VKind::Coach && !burnt && ly > 4.0 && ly < h && lx.abs() < hw - 1.0 {
        // Big windows with everyone looking out, a swoosh down the side.
        let slope = (ly - 12.0).max(0.0) * 0.12;
        if fx > hw - 1.0 - slope {
            return None;
        }
        if ly > 18.0 && ly < h - 5.0 {
            let cell = (fx + hw).rem_euclid(15.0);
            if fx > hw - 14.0 || cell > 1.5 {
                let id = ((fx + hw) / 15.0).floor() as i32;
                let head = vec2(cell - 8.0, ly - 23.0).length() < 2.8 && fx < hw - 14.0 && crate::rng::hash2(id, v.w as i32, 3) % 4 != 0;
                return Some((if head { 0x3a2c28 } else { 0xa8d0dc }, false));
            }
        }
        if ly > 9.0 && ly < 17.0 && (ly - 9.0 - (fx + hw) * 0.07).abs() < 1.6 {
            return Some((0xc83a4a, false));
        }
    }
    let wheel_r = if matches!(v.kind, VKind::Truck | VKind::Decon | VKind::Armed) { 5.0 } else { 4.2 };
    if v.kind == VKind::Jet {
        // Fuselage, nose cone, swept wing, tail fin.
        let cy = ly - h * 0.5;
        let nose = hw - 10.0;
        let half = if fx > nose { 3.0 * (1.0 - (fx - nose) / 10.0) } else { 3.2 };
        if fx > -hw && fx < hw && cy.abs() <= half {
            if fx > nose - 12.0 && fx < nose - 2.0 && cy > 0.5 {
                return Some((0x203040, false));
            }
            return Some((if cy < -1.5 { mul(body, 0.8) } else { body }, false));
        }
        // Wing (seen edge-on as a swept blade below the middle).
        let wx = fx + 6.0;
        if wx > -16.0 && wx < 6.0 && cy < -1.0 && cy > -2.6 + (wx + 16.0) * -0.04 {
            return Some((mul(body, 0.7), false));
        }
        // Fin.
        if fx < -hw + 12.0 && fx > -hw && cy > 0.0 && cy < 3.0 + (fx + hw) * 0.6 && cy < h * 0.5 {
            return Some((mul(body, 0.9), false));
        }
        // Exhaust.
        if fx <= -hw && fx > -hw - 4.0 && cy.abs() < 2.0 && !burnt {
            return Some((if (t * 30.0).sin() > 0.0 { 0xffb040 } else { 0xff6020 }, true));
        }
        return None;
    }
    if v.kind == VKind::Heli {
        // Pod, tail, skids.
        let cx = fx - 8.0;
        let cy = ly - h * 0.55;
        if (cx / 20.0).powi(2) + (cy / 8.0).powi(2) <= 1.0 {
            if cx > 4.0 && cy > -1.0 {
                return Some((0x7aa0c0, false));
            }
            return Some((body, false));
        }
        if fx < -20.0 && fx > -hw && (ly - h * 0.6).abs() < 2.0 - (fx + 20.0).abs() * 0.0 {
            return Some((body, false));
        }
        if fx < -hw + 4.0 && fx > -hw && ly > h * 0.6 && ly < h * 0.95 {
            return Some((body, false));
        }
        if ly >= 0.0 && ly < 1.5 && fx.abs() < 16.0 || (fx.abs() - 10.0).abs() < 1.0 && ly < 4.0 && ly > 0.0 {
            return Some((0x202020, false));
        }
        return None;
    }
    // Wheels.
    for wx in [-hw * 0.62, hw * 0.62] {
        let d = vec2(lx - wx, ly - wheel_r).length();
        if d <= wheel_r {
            return Some((if d < wheel_r * 0.45 { 0x6a6a70 } else { 0x141414 }, false));
        }
    }
    let low = ly >= wheel_r * 0.6;
    let cab_split = match v.kind {
        VKind::Car | VKind::Police => h * 0.55,
        _ => h * 0.4,
    };
    let in_body = low && ly < cab_split && lx.abs() < hw - (if ly > cab_split - 2.0 { 1.0 } else { 0.0 });
    let in_cab = match v.kind {
        VKind::Car | VKind::Police => {
            let slant = (ly - cab_split) * 0.9;
            ly >= cab_split && ly < h && fx > -hw * 0.62 + slant * 0.5 && fx < hw * 0.35 - slant
        }
        VKind::Truck => ly >= cab_split && ly < h && (fx > hw * 0.45 || fx < hw * 0.4),
        _ => ly >= cab_split && ly < h && lx.abs() < hw - 1.0 - if fx > hw - 8.0 { (ly - cab_split) * 0.6 } else { 0.0 },
    };
    if !(in_body || in_cab) {
        return None;
    }
    // Lights.
    if in_body && ly > cab_split - 5.0 && ly < cab_split - 2.0 && !burnt {
        if fx > hw - 2.5 {
            return Some((0xfff0b0, true));
        }
        if fx < -hw + 2.0 {
            return Some((0xe02020, true));
        }
    }
    // Windows.
    if in_cab && !burnt {
        let win = match v.kind {
            VKind::Car | VKind::Police => ly > cab_split + 1.5 && ly < h - 1.5,
            VKind::Truck => fx > hw * 0.55 && ly > cab_split + 3.0 && ly < h - 3.0 && fx < hw - 2.0,
            VKind::Decon | VKind::Armed => fx > hw - 12.0 && ly > cab_split + 3.0 && ly < h - 4.0,
            _ => fx > hw - 14.0 && ly > cab_split + 2.0 && ly < h - 3.0,
        };
        if win {
            return Some((0x5a7a94, false));
        }
    }
    if v.kind == VKind::Police && !burnt {
        // Battenberg band and the light bar.
        if in_body && ly > cab_split * 0.35 && ly < cab_split * 0.75 {
            let chk = ((lx / 4.0).floor() as i32 + (ly / 3.0).floor() as i32) & 1 == 0;
            return Some((if chk { 0x2050c0 } else { 0xd8e020 }, false));
        }
    }
    if v.kind == VKind::Decon && in_body && !burnt {
        // A white triangle.
        let cx = lx.abs();
        let cy = ly - cab_split * 0.5;
        if cy.abs() < 4.0 && cx < 4.0 - cy {
            return Some((0xe0e0e0, false));
        }
    }
    if v.kind == VKind::Armed && in_body && !burnt && (ly - cab_split * 0.5).abs() < 1.0 {
        return Some((0xc0c020, false));
    }
    let shade = if in_cab { 1.08 } else { 1.0 } * if ly < wheel_r * 1.4 { 0.75 } else { 1.0 };
    let _ = t;
    Some((mul(body, shade), false))
}

pub fn vehicle(c: &mut Canvas, v: &Vehicle, t: f32) {
    let ctr = v.pos;
    let r = (v.w * 0.5).hypot(v.h) + if v.kind == VKind::Tank { 14.0 } else { 2.0 };
    let s = c.to_screen(ctr);
    let (sn, cs) = (-v.ang).sin_cos();
    let x0 = (s.x - r) as i32;
    let x1 = (s.x + r) as i32;
    let y0 = (s.y - r) as i32;
    let y1 = (s.y + r) as i32;
    // Rotate about the body centre.
    let pivot = vec2(0.0, v.h * 0.5);
    for y in y0.max(0)..=y1.min(c.h - 1) {
        for x in x0.max(0)..=x1.min(c.w - 1) {
            let d = vec2(x as f32 + 0.5 - s.x, y as f32 + 0.5 - s.y);
            // to local: un-rotate about the pivot (centre)
            let dc = d + vec2(0.0, pivot.y);
            let lr = vec2(dc.x * cs - dc.y * sn, dc.x * sn + dc.y * cs) - vec2(0.0, pivot.y);
            let lx = lr.x;
            let ly = -lr.y;
            if let Some((col, glow)) = vehicle_px(v, lx, ly, t) {
                c.put(x, y, col);
                if glow {
                    c.mark_emit(x, y);
                }
            }
        }
    }
    // Siren lights.
    if v.siren && !v.exploded {
        let on = (t * 8.0) as i32 % 2 == 0;
        let top = ctr - vec2(0.0, v.h + 1.0);
        let st = c.to_screen(top);
        for dx in -4..=4 {
            let col = if (dx < 0) == on { 0x3060ff } else { 0xff2020 };
            c.glow(st.x as i32 + dx, st.y as i32, col, 1.0);
        }
    }
    if v.kind == VKind::Heli {
        // Rotor blur.
        let top = ctr - vec2(0.0, v.h + 2.0);
        let st = c.to_screen(top);
        let span = 34.0 + (t * 40.0).sin() * 4.0;
        for dx in -(span as i32)..=(span as i32) {
            c.blend(st.x as i32 + dx, st.y as i32, 0x202020, 0.55);
        }
        c.rect(st.x as i32 - 1, st.y as i32, 2, 4, 0x202020);
    }
    if v.fire > 0.0 {
        for k in 0..10 {
            let fx = ((t * 7.0 + k as f32 * 2.3).sin()) * v.w * 0.4;
            let fy = -v.h * 0.6 - ((t * 11.0 + k as f32).sin() * 0.5 + 0.5) * 10.0;
            let p = c.to_screen(ctr + vec2(fx, fy));
            c.glow(p.x as i32, p.y as i32, if k % 2 == 0 { 0xff8020 } else { 0xffd040 }, 0.8);
        }
    }
    let _ = VState::Drive;
}

/// The ship, seen from the street: a long dark blade of a hull with a ridge on its back, a pod
/// under it, swept fins, teal running lights and the engine burning at the back. `side` is the
/// way the nose points, `tilt` its pitch; `hit` flashes it, `burn` is the engine's length.
pub fn craft(c: &mut Canvas, at: Vec2, side: f32, tilt: f32, t: f32, hit: f32, burn: f32) {
    let o = c.to_screen(at);
    let (sn, cs) = tilt.sin_cos();
    let inside = |u: f32, v: f32| -> u8 {
        // 0 none, 1 hull, 2 ridge, 3 pod, 4 fin
        let half = if u >= 0.0 { 9.0 * (1.0 - (u / 54.0).powi(2)).max(0.0).powf(0.7) } else { 9.0 * (1.0 - (-u / 46.0).powf(1.7)).max(0.0).powf(0.5) };
        if u > -46.0 && u < 54.0 && v.abs() < half {
            return 1;
        }
        if ((u - 6.0) / 20.0).powi(2) + ((v + 7.0) / 6.0).powi(2) < 1.0 {
            return 2;
        }
        if ((u + 2.0) / 14.0).powi(2) + ((v - 8.0) / 6.5).powi(2) < 1.0 {
            return 3;
        }
        // Swept fins: a tall one up, a short one down.
        let fu = -u - 26.0;
        if fu > 0.0 && fu < 26.0 && v < -2.0 && v > -2.0 - fu * 0.62 && -v - 2.0 > (fu - 14.0) * 1.3 {
            return 4;
        }
        if fu > 0.0 && fu < 16.0 && v > 2.0 && v < 2.0 + fu * 0.4 && v - 2.0 > (fu - 9.0) * 1.2 {
            return 4;
        }
        0
    };
    for dy in -26..=26 {
        for dx in -62..=62 {
            let (x, y) = (dx as f32, dy as f32);
            // Into the ship's frame: undo the tilt, then face it.
            let u = (x * cs + y * sn) * side;
            let v = -x * sn + y * cs;
            let part = inside(u, v);
            if part == 0 {
                continue;
            }
            let mut col = match part {
                2 => if v < -10.5 { 0x5a6a74 } else { 0x2a3238 },
                3 => if v > 11.0 { 0x0a0c0e } else { 0x1a2024 },
                4 => if v < -8.0 { 0x3a464e } else { 0x161c20 },
                _ => {
                    if v < -5.0 {
                        0x46525a
                    } else if v < 0.0 {
                        0x262e34
                    } else if v < 5.0 {
                        0x1a2024
                    } else {
                        0x0e1214
                    }
                }
            };
            // Panel seams.
            if part == 1 && ((u + 60.0) % 11.0) < 0.9 && v.abs() < 6.0 {
                col = mix(col, 0x060809, 0.6);
            }
            if hit > 0.0 && (t * 30.0).sin() > -0.3 {
                col = mix(col, 0xffb070, (hit * 2.0).min(0.45));
            }
            c.put(o.x as i32 + dx, o.y as i32 + dy, col);
        }
    }
    let to = |u: f32, v: f32| -> (i32, i32) {
        let x = u * side;
        ((o.x + x * cs - v * sn) as i32, (o.y + x * sn + v * cs) as i32)
    };
    // The canopy slit, the running lights, the belly hatch.
    for k in 0..10 {
        let (x, y) = to(10.0 + k as f32, -9.0 - (k as f32 * 0.1));
        c.glow(x, y, 0x60e8ff, 0.8);
    }
    for (k, u) in [-32.0f32, -20.0, -8.0, 4.0, 16.0, 28.0].iter().enumerate() {
        let on = ((t * 3.0 + k as f32 * 0.35) % 1.0) < 0.6;
        let (x, y) = to(*u, 1.0);
        c.glow(x, y, 0x40e0c8, if on { 1.0 } else { 0.35 });
    }
    let (hx, hy) = to(-2.0, 13.5);
    for d in -4..=4 {
        c.glow(hx + d, hy, 0x40e0c8, 0.6);
    }
    // The engine: a hot core and a flickering tongue.
    let flick = 0.8 + 0.2 * (t * 47.0).sin();
    let len = (6.0 + 30.0 * burn) * flick;
    for k in 0..len as i32 {
        let f = k as f32 / len;
        for w in -2..=2 {
            let (x, y) = to(-46.0 - k as f32, w as f32 * (1.0 - f));
            c.glow(x, y, if f < 0.25 { 0xf0ffff } else { 0x40e0c8 }, (1.0 - f) * 0.9);
        }
    }
}

/// The tractor beam: a teal cone from the ship's belly to the ground, bands running up it.
pub fn beam(c: &mut Canvas, top: Vec2, bottom: Vec2, t: f32, k: f32) {
    let a = c.to_screen(top);
    let b = c.to_screen(bottom);
    let len = (b - a).length().max(1.0);
    let d = (b - a) / len;
    let n = d.perp();
    for s in 0..len as i32 {
        let f = s as f32 / len;
        let half = 5.0 + 15.0 * f;
        let band = ((f * 14.0 + t * 5.0) % 1.0) < 0.22;
        let mid = a + d * s as f32;
        for w in -(half as i32)..=(half as i32) {
            let e = (w as f32).abs() / half;
            let alpha = if e > 0.85 { 0.55 } else if band { 0.32 } else { 0.16 };
            let p = mid + n * w as f32;
            c.glow(p.x as i32, p.y as i32, 0x40e0c8, alpha * k);
        }
    }
}
