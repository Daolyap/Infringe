//! The game's icon, drawn in code: your crested head in profile, the teal eye slit, a drip of
//! blood, on a dark red tile. Used for the window icon at run time, and written to
//! `assets/icon/` (PNGs and the Windows `.ico`) by `infringe --icon <dir>`.

use macroquad::math::{vec2, Vec2};

/// Distance from `p` to a capsule from `a` (radius `ra`) to `b` (radius `rb`).
fn capsule(p: Vec2, a: Vec2, b: Vec2, ra: f32, rb: f32) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    (p - (a + ab * t)).length() - (ra + (rb - ra) * t)
}

/// The head, as a signed distance (negative inside), in unit coordinates.
fn head(p: Vec2) -> f32 {
    let neck = capsule(p, vec2(0.40, 1.05), vec2(0.49, 0.64), 0.13, 0.11);
    let skull = capsule(p, vec2(0.47, 0.63), vec2(0.64, 0.45), 0.15, 0.13);
    let jaw = capsule(p, vec2(0.55, 0.62), vec2(0.70, 0.55), 0.07, 0.05);
    let crest = capsule(p, vec2(0.46, 0.44), vec2(0.14, 0.20), 0.09, 0.018);
    let spike = capsule(p, vec2(0.52, 0.38), vec2(0.33, 0.07), 0.05, 0.01);
    neck.min(skull).min(jaw).min(crest).min(spike)
}

fn tile(p: Vec2) -> f32 {
    // A rounded square.
    let q = (p - vec2(0.5, 0.5)).abs() - vec2(0.5 - 0.16, 0.5 - 0.16);
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - 0.16 + 0.005
}

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

fn hex(c: u32) -> [f32; 3] {
    [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

/// The colour and coverage at a point.
fn shade(p: Vec2) -> ([f32; 3], f32) {
    if tile(p) > 0.0 {
        return ([0.0; 3], 0.0);
    }
    // The tile: deep red to near black, a glow behind the head.
    let mut c = mix(hex(0x4a0c14), hex(0x0a0507), p.y);
    let glow = (1.0 - (p - vec2(0.55, 0.45)).length() / 0.55).max(0.0);
    c = mix(c, hex(0x8a1a24), glow * glow * 0.5);
    let d = head(p);
    if d < 0.0 {
        c = hex(0x1c2028);
        // Rim light where the edge faces up and to the right.
        let lit = head(p + vec2(0.016, -0.014)) > 0.0;
        if lit {
            c = hex(0x5ad8c8);
        } else if d > -0.012 {
            c = hex(0x0a0c10);
        }
        // The eye slit.
        if capsule(p, vec2(0.60, 0.485), vec2(0.73, 0.465), 0.022, 0.016) < 0.0 {
            c = hex(0xb0fff0);
        }
    } else {
        // The eye's glow spills out a little.
        let e = capsule(p, vec2(0.60, 0.485), vec2(0.73, 0.465), 0.02, 0.016);
        if e < 0.07 {
            c = mix(c, hex(0x40f0d8), (1.0 - e / 0.07).powi(2) * 0.5);
        }
    }
    // A drip of blood from the jaw.
    // Thick where it leaves the jaw, thinning to a hanging drop.
    let drip = capsule(p, vec2(0.665, 0.585), vec2(0.672, 0.68), 0.02, 0.007).min((p - vec2(0.673, 0.695)).length() - 0.017);
    if drip < 0.0 {
        c = hex(0xc01424);
    }
    (c, 1.0)
}

/// The icon at `n` x `n`, as RGBA bytes (4x4 supersampled).
pub fn rgba(n: u32) -> Vec<u8> {
    let mut out = vec![0u8; (n * n * 4) as usize];
    let ss = 4;
    for y in 0..n {
        for x in 0..n {
            let mut acc = [0.0f32; 3];
            let mut cov = 0.0;
            for sy in 0..ss {
                for sx in 0..ss {
                    let p = vec2((x as f32 + (sx as f32 + 0.5) / ss as f32) / n as f32, (y as f32 + (sy as f32 + 0.5) / ss as f32) / n as f32);
                    let (c, a) = shade(p);
                    for k in 0..3 {
                        acc[k] += c[k] * a;
                    }
                    cov += a;
                }
            }
            let i = ((y * n + x) * 4) as usize;
            let m = (ss * ss) as f32;
            for k in 0..3 {
                out[i + k] = if cov > 0.0 { (acc[k] / cov * 255.0).round() as u8 } else { 0 };
            }
            out[i + 3] = (cov / m * 255.0).round() as u8;
        }
    }
    out
}

/// A Windows `.ico` holding PNGs at each of `sizes`.
pub fn ico(sizes: &[u32]) -> Vec<u8> {
    let pngs: Vec<Vec<u8>> = sizes
        .iter()
        .map(|&n| {
            let mut buf = Vec::new();
            let enc = image::codecs::png::PngEncoder::new(&mut buf);
            image::ImageEncoder::write_image(enc, &rgba(n), n, n, image::ExtendedColorType::Rgba8).expect("png");
            buf
        })
        .collect();
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (k, &n) in sizes.iter().enumerate() {
        let b = if n >= 256 { 0 } else { n as u8 };
        out.extend_from_slice(&[b, b, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(pngs[k].len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += pngs[k].len() as u32;
    }
    for p in pngs {
        out.extend_from_slice(&p);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_has_a_head_an_eye_and_clear_corners() {
        let n = 64;
        let px = rgba(n);
        let at = |x: u32, y: u32| {
            let i = ((y * n + x) * 4) as usize;
            [px[i], px[i + 1], px[i + 2], px[i + 3]]
        };
        assert_eq!(at(0, 0)[3], 0, "the corner should be transparent");
        assert!(px.chunks(4).any(|c| c[1] > 200 && c[2] > 180 && c[0] < 200), "no teal eye");
        let ico = ico(&[16, 32, 256]);
        assert_eq!(&ico[..4], &[0, 0, 1, 0]);
        assert_eq!(u16::from_le_bytes([ico[4], ico[5]]), 3);
    }
}
