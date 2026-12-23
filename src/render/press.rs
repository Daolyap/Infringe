//! The town's side of the interface is print: photographs become a two-ink halftone, black and a
//! spot red that only blood (and buses) gets.

use crate::rng::hash2;

pub const PAPER: u32 = 0xe9e1cc;
pub const INK: u32 = 0x1b1917;
pub const RED: u32 = 0xc01a1c;

/// Print part of a frame (`w` wide, the crop as x, y, w, h) at `ow` by `oh`: RGBA bytes.
pub fn halftone(px: &[u32], w: i32, crop: (i32, i32, i32, i32), ow: i32, oh: i32) -> Vec<u8> {
    let h = px.len() as i32 / w;
    let (cx, cy, cw, ch) = crop;
    let at = |fx: f32, fy: f32| -> (f32, f32, f32) {
        // A small box, so thin things don't drop out between the dots.
        let (mut r, mut g, mut b) = (0.0, 0.0, 0.0);
        for (dx, dy) in [(0.0f32, 0.0f32), (0.6, 0.0), (0.0, 0.6), (0.6, 0.6)] {
            let x = ((cx as f32 + fx * cw as f32 + dx) as i32).clamp(0, w - 1);
            let y = ((cy as f32 + fy * ch as f32 + dy) as i32).clamp(0, h - 1);
            let c = px[(y * w + x) as usize];
            r += ((c >> 16) & 255) as f32;
            g += ((c >> 8) & 255) as f32;
            b += (c & 255) as f32;
        }
        (r / 1020.0, g / 1020.0, b / 1020.0)
    };
    // Stretch the picture to the ink's range: night shots would print as a black slab.
    let mut hist = [0u32; 256];
    for y in 0..oh / 3 {
        for x in 0..ow / 3 {
            let (r, g, b) = at(x as f32 * 3.0 / ow as f32, y as f32 * 3.0 / oh as f32);
            hist[((r * 0.35 + g * 0.5 + b * 0.15) * 255.0) as usize & 255] += 1;
        }
    }
    let total: u32 = hist.iter().sum();
    let pct = |k: f32| {
        let mut n = 0;
        hist.iter().position(|c| {
            n += c;
            n as f32 >= total as f32 * k
        }).unwrap_or(255) as f32 / 255.0
    };
    let (lo, mid, hi) = (pct(0.03), pct(0.5), pct(0.985));
    let span = (hi - lo).max(0.08);
    // Gamma that puts the middle of the picture at a light grey.
    let gamma = (0.56f32.ln() / ((mid - lo) / span).clamp(0.05, 0.95).ln()).clamp(0.35, 1.6);
    let mut out = vec![255u8; (ow * oh * 4) as usize];
    let cell = 3.6;
    for y in 0..oh {
        for x in 0..ow {
            let (r, g, b) = at(x as f32 / ow as f32, y as f32 / oh as f32);
            let l = (((r * 0.35 + g * 0.5 + b * 0.15) - lo) / span).clamp(0.0, 1.0).powf(gamma);
            let (u, v) = ((x + y) as f32 * 0.7071 / cell, (x - y) as f32 * 0.7071 / cell);
            let dot = ((u * 6.283).cos() + (v * 6.283).cos()) * 0.25 + 0.5;
            let speck = (hash2(x, y, 3) % 100) as f32 / 100.0 * 0.08;
            let red = r > 0.24 && r > g * 2.7 && r > b * 2.2;
            let c = if red {
                if dot + speck > (r * 1.5 - 0.35).clamp(0.05, 0.9) { if l < 0.25 { 0x7a1214 } else { RED } } else { 0xd8645a }
            } else if dot * 0.92 + 0.04 + speck > l * 1.06 {
                INK
            } else {
                PAPER
            };
            let i = ((y * ow + x) * 4) as usize;
            out[i] = (c >> 16) as u8;
            out[i + 1] = (c >> 8) as u8;
            out[i + 2] = c as u8;
        }
    }
    out
}

/// A sheet of newsprint: grain, a fold across the middle, a tea ring, soft edges.
pub fn newsprint(w: i32, h: i32, seed: u32) -> Vec<u8> {
    let mut out = vec![255u8; (w * h * 4) as usize];
    let noise = crate::render::flesh::noise;
    let (tx, ty, tr) = (w as f32 * 0.82, h as f32 * 0.9, w as f32 * 0.09);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            let mut k = 0.965 + noise(fx * 0.02, fy * 0.02, seed) * 0.05 - (hash2(x, y, seed) % 100) as f32 / 100.0 * 0.035;
            // Fibres.
            if noise(fx * 0.5, fy * 0.06, seed + 4) > 0.86 {
                k -= 0.03;
            }
            let fold = (y - h / 2) as f32;
            k += if fold.abs() < 1.0 { -0.12 } else if fold > 0.0 && fold < 9.0 { -0.05 * (1.0 - fold / 9.0) } else if fold < 0.0 && fold > -6.0 { 0.02 } else { 0.0 };
            let ring = ((fx - tx).hypot(fy - ty) - tr).abs();
            let e = x.min(w - 1 - x).min(y).min(h - 1 - y);
            k -= (1.0 - e as f32 / 14.0).max(0.0) * 0.08;
            let mut c = [0xe9 as f32 * k, 0xe1 as f32 * k, 0xcc as f32 * k];
            if ring < 2.4 && noise(fx * 0.05, fy * 0.05, seed + 8) > 0.35 {
                c = [c[0] * 0.86, c[1] * 0.78, c[2] * 0.66];
            }
            let i = ((y * w + x) * 4) as usize;
            for j in 0..3 {
                out[i + j] = c[j].clamp(0.0, 255.0) as u8;
            }
            // A deckled edge.
            if e == 0 && hash2(x, y, seed + 1) % 3 == 0 {
                out[i + 3] = 0;
            }
        }
    }
    out
}
