//! Comms portraits: the cast's faces, 32x32, drawn in code. `talk` (0-1) opens the mouth (or
//! dilates the handler's eye); `t` animates the backgrounds. Used by the comms panel in the HUD
//! and by cutscenes when a speaker isn't on the stage.

use super::draw::mix;
use crate::rng::hash2;
use crate::sim::rival::RKind;

pub const PN: usize = 32;

struct P {
    px: Vec<u32>,
}

impl P {
    fn put(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && (x as usize) < PN && (y as usize) < PN {
            self.px[y as usize * PN + x as usize] = c;
        }
    }
    fn blend(&mut self, x: i32, y: i32, c: u32, a: f32) {
        if x >= 0 && y >= 0 && (x as usize) < PN && (y as usize) < PN {
            let i = y as usize * PN + x as usize;
            self.px[i] = mix(self.px[i], c, a.clamp(0.0, 1.0));
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.put(xx, yy, c);
            }
        }
    }
    /// A filled ellipse centred at (cx, cy) with radii (rx, ry), shaded from `lit` (upper left)
    /// to `dark` (lower right).
    fn blob(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, lit: u32, dark: u32) {
        for y in 0..PN as i32 {
            for x in 0..PN as i32 {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                let d = dx * dx + dy * dy;
                if d < 1.0 {
                    let k = ((dx + dy) * 0.5 + 0.5).clamp(0.0, 1.0);
                    self.put(x, y, mix(lit, dark, k * 0.8));
                }
            }
        }
    }
    /// A background: a vertical gradient with a little noise.
    fn bg(&mut self, top: u32, low: u32, seed: u32) {
        for y in 0..PN as i32 {
            for x in 0..PN as i32 {
                let n = (hash2(x, y, seed) % 100) as f32 / 100.0 * 0.06;
                self.put(x, y, mix(top, low, y as f32 / PN as f32 + n));
            }
        }
    }
    /// Shoulders: a rounded block across the bottom.
    fn shoulders(&mut self, c: u32, y0: i32) {
        for y in y0..PN as i32 {
            let w = 10 + (y - y0) * 2;
            for x in 16 - w..16 + w {
                self.put(x, y, if x < 16 - w + 2 { mix(c, 0x000000, 0.3) } else { c });
            }
        }
    }
    /// A mouth at (cx, y), `w` wide, opening with `talk`.
    fn mouth(&mut self, cx: i32, y: i32, w: i32, talk: f32, lip: u32) {
        let open = (talk * 2.5) as i32;
        for x in cx - w / 2..cx - w / 2 + w {
            self.put(x, y, lip);
            for k in 1..=open {
                self.put(x, y + k, if k == 1 && open > 1 && (x - cx).abs() < w / 2 - 1 { 0xe8e0d8 } else { 0x2a0a0a });
            }
        }
    }
}

/// The voice the comms panel and cutscenes use for a speaker: 'm' the ship's mind, 'h' a
/// woman, 'l' a man.
pub fn voice(who: &str) -> char {
    match who {
        "J-RV7XBH" => 'm',
        "HALE" | "MOTHER AGNES" | "LUMEN" | "RIPTIDE" => 'h',
        _ => 'l',
    }
}

/// The channel a speaker comes over on, and its colour.
pub fn channel(who: &str) -> (&'static str, u32) {
    match who {
        "J-RV7XBH" => ("THE SHIP", 0x40e0c8),
        "ROLO BANCROFT-FRY" => ("PEYLEOFSHIRE TONIGHT  -  LIVE", 0xe03a3a),
        "HALE" | "GARETH" => ("DECON  -  ON YOUR CHANNEL", 0xf08a50),
        "MOTHER AGNES" => ("THE FALLING LIGHT  -  PIRATE BROADCAST", 0xe8c060),
        _ => ("OPEN CHANNEL", 0xf0d060),
    }
}

fn supe(who: &str) -> Option<RKind> {
    Some(match who {
        "PARAGON" => RKind::Paragon,
        "BULWARK" => RKind::Bulwark,
        "BLITZ" => RKind::Blitz,
        "LUMEN" => RKind::Lumen,
        "SAINT STATIC" => RKind::Static,
        "RIPTIDE" => RKind::Riptide,
        "PONTIFEX" => RKind::Pontifex,
        "GRAVITAS" => RKind::Gravitas,
        "SIR REGAL" => RKind::Regal,
        "THE PRIME" => RKind::Prime,
        _ => return None,
    })
}

/// Draw `who`'s portrait. Unknown speakers get static.
pub fn portrait(who: &str, t: f32, talk: f32) -> Vec<u32> {
    let mut p = P { px: vec![0; PN * PN] };
    let tick = (t * 12.0) as u32;
    match who {
        "J-RV7XBH" => {
            // Not a face: rings of light round a slit that widens as it speaks.
            p.bg(0x041012, 0x020608, 3);
            for y in 0..PN as i32 {
                for x in 0..PN as i32 {
                    let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
                    let r = (dx * dx + dy * dy).sqrt();
                    let ring = ((r - t * 6.0).rem_euclid(5.0) < 1.0) as i32 as f32;
                    if r < 15.0 {
                        p.blend(x, y, 0x40e0c8, ring * 0.35 * (1.0 - r / 15.0) + 0.04);
                    }
                    let w = 1.2 + talk * 3.0;
                    if (dx / w).powi(2) + (dy / 9.0).powi(2) < 1.0 {
                        p.put(x, y, if dx.abs() < w * 0.4 { 0xe8fffa } else { 0x40e0c8 });
                    }
                }
            }
        }
        "ROLO BANCROFT-FRY" => {
            // A studio: the presenter, the grin, the red tie, the LIVE bug.
            p.bg(0x1a2a5a, 0x0a1430, 11);
            for k in 0..5 {
                let x = (hash2(k, 1, 4) % 30) as i32;
                p.blend(x, 3 + k * 2, 0x80a0ff, 0.25);
            }
            p.shoulders(0x1c2440, 24);
            p.rect(13, 24, 6, 8, 0xe8e8ec);
            p.rect(15, 25, 2, 7, 0xc02020);
            p.rect(14, 20, 4, 5, 0xd09070);
            p.blob(16.0, 14.0, 7.0, 8.5, 0xf0b090, 0xb06a50);
            // Slicked hair with a side parting, a touch of grey at the temples.
            for x in 9..24 {
                let top = 5 + ((x - 15) as f32 * 0.15).abs() as i32;
                for y in top..9 + (x < 12) as i32 * 2 {
                    p.put(x, y, if x == 12 { 0x3a2416 } else if x < 11 { 0x8a7a6a } else { 0x5a3a22 });
                }
            }
            p.rect(12, 12, 3, 1, 0x3a2416);
            p.rect(18, 12, 3, 1, 0x3a2416);
            p.put(13, 14, 0x1a1a24);
            p.put(19, 14, 0x1a1a24);
            p.put(16, 16, 0xb06a50);
            p.mouth(16, 19, 6, talk.max(0.35), 0xa04a40);
            p.rect(1, 1, 7, 4, 0xd02020);
            p.rect(2, 2, 1, 2, 0xffffff);
            p.rect(4, 2, 3, 2, 0xffffff);
            if tick % 12 < 6 {
                p.put(9, 2, 0xff4040);
            }
        }
        "HALE" | "GARETH" => {
            let gareth = who == "GARETH";
            p.bg(if gareth { 0x3a2010 } else { 0x1a2228 }, 0x080a0c, 7);
            if gareth {
                // Inside the Warden: a frightened face behind a scratched visor.
                p.shoulders(0x3a4048, 23);
                p.blob(16.0, 14.0, 9.0, 10.0, 0x50585e, 0x22262a);
                p.blob(16.0, 15.0, 6.0, 7.0, 0xe0b090, 0x9a6a50);
                p.rect(12, 13, 2, 2, 0xffffff);
                p.rect(18, 13, 2, 2, 0xffffff);
                p.put(13, 14, 0x101010);
                p.put(18, 14, 0x101010);
                p.mouth(16, 19, 4, talk.max(0.5), 0x8a4a40);
                for x in 8..24 {
                    p.blend(x, 9 + (x - 8) / 4, 0xd06020, 0.5);
                }
                for k in 0..20 {
                    let h = hash2(k, 7, 9);
                    p.blend((h % 32) as i32, ((h / 32) % 32) as i32, 0xffd0a0, 0.3);
                }
            } else {
                // The Director: a pale silver bob, a high black collar, DECON orange.
                p.shoulders(0x101418, 23);
                p.rect(9, 23, 3, 2, 0xd06020);
                p.rect(14, 19, 4, 5, 0xd8c0b0);
                p.blob(16.0, 13.5, 6.5, 8.0, 0xf0dccc, 0xb09a8a);
                for y in 4..20 {
                    for x in 8..25 {
                        let inside_face = ((x as f32 - 16.0) / 5.8).powi(2) + ((y as f32 - 14.5) / 7.0).powi(2) < 1.0 && y > 8;
                        let in_hair = ((x as f32 - 16.0) / 8.0).powi(2) + ((y as f32 - 11.0) / 8.5).powi(2) < 1.0;
                        if in_hair && !inside_face {
                            p.put(x, y, if x < 13 { 0xe8e0cc } else { 0xc0b8a0 });
                        }
                    }
                }
                p.rect(12, 12, 3, 1, 0x8a8070);
                p.rect(18, 12, 3, 1, 0x8a8070);
                p.put(13, 13, 0x6090b0);
                p.put(19, 13, 0x6090b0);
                p.mouth(16, 18, 4, talk * 0.6, 0x9a6a6a);
            }
            // The hijacked channel: scanlines and a tear that rolls.
            let roll = (t * 9.0) as i32 % PN as i32;
            for y in 0..PN as i32 {
                for x in 0..PN as i32 {
                    if y % 2 == 0 {
                        p.blend(x, y, 0x000000, 0.18);
                    }
                    if y == roll {
                        p.blend(x, y, 0xffffff, 0.2);
                    }
                }
            }
        }
        "MOTHER AGNES" => {
            // Candlelight, a white hood, eyes closed, the falling light sewn above her brow.
            p.bg(0x3a1e0a, 0x120804, 5);
            for k in 0..3 {
                let x = 4 + k * 12;
                let f = ((t * 7.0 + k as f32).sin() * 0.5 + 0.5) * 0.3;
                for y in 0..PN as i32 {
                    for xx in 0..PN as i32 {
                        let d = (((xx - x) * (xx - x) + (y - 28) * (y - 28)) as f32).sqrt();
                        if d < 10.0 {
                            p.blend(xx, y, 0xffa040, (1.0 - d / 10.0) * (0.2 + f));
                        }
                    }
                }
            }
            p.shoulders(0xe8e2d0, 23);
            p.blob(16.0, 14.0, 10.0, 12.0, 0xf4f0e4, 0xb8b0a0);
            p.blob(16.0, 15.5, 6.0, 7.5, 0xe0b898, 0xa07a60);
            p.rect(11, 9, 10, 2, 0x9a9690);
            p.rect(12, 14, 3, 1, 0x5a3a2a);
            p.rect(18, 14, 3, 1, 0x5a3a2a);
            p.put(12, 17, 0xb08a70);
            p.put(20, 17, 0xb08a70);
            p.mouth(16, 20, 4, talk * 0.7, 0x9a5a50);
            p.rect(16, 3, 1, 4, 0xe8c060);
            p.put(16, 8, 0xffe8a0);
        }
        _ => {
            if let Some(k) = supe(who) {
                let (suit, accent, skin) = k.colors();
                p.bg(mix(suit, 0x000000, 0.6), mix(suit, 0x000000, 0.9), 9);
                p.shoulders(suit, 23);
                p.rect(14, 19, 4, 5, skin);
                p.blob(16.0, 14.0, 6.8, 8.2, skin, mix(skin, 0x000000, 0.45));
                let hair = match k {
                    RKind::Paragon => 0xe8c860,
                    RKind::Lumen => 0xf8f0d8,
                    RKind::Riptide => 0xc89040,
                    RKind::Regal => 0x6a4a2a,
                    RKind::Static => 0xd8d8d8,
                    RKind::Prime => 0x101010,
                    _ => 0x2a2018,
                };
                for x in 9..24 {
                    for y in 5..9 {
                        p.put(x, y, hair);
                    }
                }
                p.put(13, 14, 0x101418);
                p.put(19, 14, 0x101418);
                match k {
                    RKind::Paragon | RKind::Blitz | RKind::Gravitas => {
                        // A domino mask.
                        p.rect(10, 13, 12, 3, accent);
                        p.put(13, 14, 0xffffff);
                        p.put(19, 14, 0xffffff);
                    }
                    RKind::Lumen => p.rect(10, 13, 12, 2, accent),
                    RKind::Bulwark => {
                        for y in 6..22 {
                            for x in 9..24 {
                                if (x + y) % 5 == 0 {
                                    p.blend(x, y, 0x30343a, 0.5);
                                }
                            }
                        }
                    }
                    RKind::Regal => {
                        for x in 10..23 {
                            p.put(x, 4, accent);
                            if x % 3 == 0 {
                                p.put(x, 3, accent);
                                p.put(x, 2, accent);
                            }
                        }
                    }
                    RKind::Pontifex => {
                        for a in 0..40 {
                            let ang = a as f32 / 40.0 * std::f32::consts::TAU;
                            p.blend((16.0 + ang.cos() * 11.0) as i32, (8.0 + ang.sin() * 3.0) as i32, accent, 0.9);
                        }
                    }
                    RKind::Static => {
                        if tick % 6 < 2 {
                            for k in 0..8 {
                                p.put(4 + (k % 2), 4 + k * 3, accent);
                                p.put(27 - (k % 2), 6 + k * 3, accent);
                            }
                        }
                    }
                    RKind::Prime => {
                        p.put(13, 14, 0xe0e0e8);
                        p.put(19, 14, 0xe0e0e8);
                    }
                    _ => {}
                }
                p.mouth(16, 19, 5, talk, mix(skin, 0x6a2020, 0.5));
            } else {
                for y in 0..PN as i32 {
                    for x in 0..PN as i32 {
                        let n = (hash2(x, y, tick) % 255) as u32;
                        p.put(x, y, n << 16 | n << 8 | n);
                    }
                }
            }
        }
    }
    p.px
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_speaker_has_a_face() {
        for who in crate::sim::directive::SPEAKERS {
            let px = super::portrait(who, 1.0, 0.5);
            assert_eq!(px.len(), super::PN * super::PN);
            let distinct = px.iter().collect::<std::collections::HashSet<_>>().len();
            assert!(distinct > 8, "{} is blank", who);
        }
    }
}
