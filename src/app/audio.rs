//! Sound: embedded CC0 samples by event, plus a few synthesised effects (laser, sonic boom, QTE
//! tones, the reveal, rain, the siren, nets, servos, style stings, the starving heartbeat). A
//! sample bank in `assets/sfx/<event>/` always wins over a synthesised effect of the same name.
//! Distance-scaled, with a minimum gap per event.
//!
//! Music is never synthesised: it's whatever OGG or WAV files sit in `assets/music/<layer>/`
//! (layers: ship, explore, chase, boss), streamed from disk by `music.rs`. Layers crossfade by
//! intensity, and a layer picks a new track each time it starts.

use super::sfx_list::SFX;
use crate::rng::Rng;
use crate::sim::Cue;
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};
use macroquad::math::Vec2;
use std::collections::HashMap;
use std::path::PathBuf;

pub struct Audio {
    banks: HashMap<&'static str, Vec<Sound>>,
    synth: HashMap<&'static str, Sound>,
    gaps: HashMap<&'static str, f64>,
    rng: Rng,
    pub volume: f32,
    rain: Option<Sound>,
    rain_on: bool,
    siren: Option<Sound>,
    siren_on: bool,
    traffic_on: bool,
    heart_on: bool,
    hum_on: bool,
    /// Which of the engine's loops are playing, and how loud.
    engine: [f32; 5],
    gale_on: bool,
    pub muted: bool,
    pub music_volume: f32,
    music: Vec<Layer>,
    /// The music output (None if there are no tracks or no audio device).
    out: Option<super::music::Out>,
}

/// A music layer: its track files, the track playing, the last pick, and its fade.
struct Layer {
    name: &'static str,
    paths: Vec<PathBuf>,
    cur: Option<super::music::Id>,
    last: Option<usize>,
    vol: f32,
}

pub const LAYERS: [&str; 4] = ["ship", "explore", "chase", "boss"];

/// Where music lives: next to the executable, or under the working folder.
fn music_dirs(layer: &str) -> Vec<std::path::PathBuf> {
    let mut v = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            v.push(d.join("assets").join("music").join(layer));
            v.push(d.join("..").join("..").join("assets").join("music").join(layer));
        }
    }
    v.push(std::path::PathBuf::from("assets").join("music").join(layer));
    v
}

fn wav(samples: &[f32]) -> Vec<u8> {
    let rate = 44100u32;
    let n = samples.len() as u32;
    let mut v = Vec::with_capacity(44 + n as usize * 2);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + n * 2).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&rate.to_le_bytes());
    v.extend_from_slice(&(rate * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&(n * 2).to_le_bytes());
    for s in samples {
        let i = (s.clamp(-1.0, 1.0) * 32000.0) as i16;
        v.extend_from_slice(&i.to_le_bytes());
    }
    v
}

/// Cutscene voices: a short blip per letter or two. m = the handler (clean, machine), h = Hale
/// and people (warm, mid), l = supes and the Prime (low, buzzing). Three pitches each.
pub const BLIPS: [&str; 9] = ["blip_m0", "blip_m1", "blip_m2", "blip_h0", "blip_h1", "blip_h2", "blip_l0", "blip_l1", "blip_l2"];

fn blip(kind: &str) -> Vec<f32> {
    let rate = 44100.0;
    let b = kind.as_bytes();
    let (voice, i) = (b[5], (b[6] - b'0') as f32);
    let (f0, dur) = match voice {
        b'm' => (760.0 + i * 90.0, 0.045),
        b'h' => (235.0 + i * 28.0, 0.055),
        _ => (120.0 + i * 16.0, 0.065),
    };
    let n = (dur * rate) as usize;
    let mut out = Vec::with_capacity(n);
    let mut ph = 0.0f32;
    for k in 0..n {
        let t = k as f32 / rate;
        let env = (t / 0.004).min(1.0) * (1.0 - t / dur).max(0.0).powf(1.6);
        let f = f0 * (1.0 + (t * 40.0).sin() * 0.02);
        ph += f / rate;
        let x = ph * std::f32::consts::TAU;
        let s = match voice {
            // A sine with a glassy overtone.
            b'm' => x.sin() * 0.7 + (x * 3.0).sin() * 0.15,
            // A soft vowel: a few harmonics.
            b'h' => x.sin() * 0.6 + (x * 2.0).sin() * 0.25 + (x * 3.0).sin() * 0.12,
            // A buzz.
            _ => (x.sin() * 3.0).tanh() * 0.5 + (x * 2.0).sin() * 0.2,
        };
        out.push(s * env * 0.5);
    }
    out
}

/// An engine held at five speeds, each a second that loops without a seam: a four-cylinder's
/// firing pulses, uneven from one cylinder to the next, over its exhaust and a rattle.
pub const ENGINE: [&str; 5] = ["engine0", "engine1", "engine2", "engine3", "engine4"];

fn engine(step: usize) -> Vec<f32> {
    let rate = 44100usize;
    // Whole firing cycles (four pulses each) in the second, so the ends meet.
    let cycles = [9.0f32, 14.0, 20.0, 27.0, 35.0][step];
    let mut rng = Rng::new(91 + step as u64);
    let noise: Vec<f32> = (0..rate).map(|_| rng.sym()).collect();
    let mut out = Vec::with_capacity(rate);
    let mut lp = 0.0f32;
    // Twice round: the second pass starts with the filter where the loop will leave it.
    for i in 0..rate * 2 {
        let t = (i % rate) as f32 / rate as f32;
        let ph = t * cycles;
        let cyl = (ph.fract() * 4.0) as usize;
        let k = (ph * 4.0).fract();
        let pulse = (-k * 5.0).exp() * [1.0, 0.86, 0.94, 0.8][cyl] - 0.2;
        let hum = (ph * std::f32::consts::TAU * 2.0).sin() * 0.45 + (ph * std::f32::consts::TAU * 4.0).sin() * 0.3;
        let x = pulse * 0.9 + hum + noise[i % rate] * 0.3 * (-k * 7.0).exp();
        lp += (x - lp) * (0.05 + 0.035 * step as f32);
        if i >= rate {
            out.push((lp * 2.4).tanh() * 0.7);
        }
    }
    out
}

fn synth(kind: &str) -> Vec<f32> {
    if kind.starts_with("blip_") {
        return blip(kind);
    }
    if let Some(i) = ENGINE.iter().position(|e| *e == kind) {
        return engine(i);
    }
    let rate = 44100.0;
    let mut rng = Rng::new(kind.len() as u64 * 977);
    let mut out = Vec::new();
    match kind {
        "laser" => {
            let n = (0.18 * rate) as usize;
            let mut ph = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                let f = 2400.0 - t * 9000.0;
                ph += f / rate;
                let env = (1.0 - t / 0.18).powf(1.5);
                out.push(((ph * 6.283).sin().signum() * 0.25 + (ph * 3.1).sin() * 0.2) * env * 0.6);
            }
        }
        "jet" => {
            // A low pass overhead: roaring noise swelling to a peak, the whine dropping through it.
            let len = 2.4;
            let n = (len * rate) as usize;
            let (mut lp, mut lp2) = (0.0f32, 0.0f32);
            let mut ph = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                let k = t / len;
                let env = (1.0 - ((k - 0.45) / 0.45).abs()).max(0.0).powf(1.6);
                let noise = rng.sym();
                lp += (noise - lp) * (0.05 + 0.25 * env);
                lp2 += (lp - lp2) * 0.3;
                let f = 900.0 - 500.0 * (1.0 / (1.0 + (-(k - 0.45) * 18.0).exp()));
                ph += f / rate;
                out.push((lp2 * 2.6 + (ph * 6.283).sin() * 0.12) * env * 0.8);
            }
        }
        "cannon" => {
            // Brrt: a fast run of cracks.
            let n = (0.32 * rate) as usize;
            let mut lp = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                let pulse = (t * 38.0).fract();
                let crack = (-pulse * 60.0).exp();
                lp += (rng.sym() - lp) * 0.5;
                out.push((lp * crack * 1.4 + (t * 90.0 * 6.283).sin() * crack * 0.4) * (1.0 - t / 0.32));
            }
        }
        "sonic" => {
            let n = (1.1 * rate) as usize;
            let mut lp = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                let noise = rng.sym();
                lp += (noise - lp) * (0.02 + 0.3 * (-t * 6.0).exp());
                let thump = (t * 60.0 * 6.283).sin() * (-t * 8.0).exp();
                out.push((lp * 2.2 + thump * 0.9) * (-t * 3.0).exp());
            }
        }
        "ring" => {
            // Tinnitus after a flashbang: a thin high tone, beating slightly, fading out.
            let n = (2.6 * rate) as usize;
            for i in 0..n {
                let t = i as f32 / rate;
                let env = (t / 0.05).min(1.0) * (1.0 - t / 2.6).powf(1.6);
                let tone = (t * 3720.0 * 6.283).sin() * 0.6 + (t * 3740.0 * 6.283).sin() * 0.4;
                out.push(tone * env * 0.22);
            }
        }
        "cock" => {
            // A pistol's slide: two dry clicks, back and home.
            let n = (0.22 * rate) as usize;
            let mut seed = 0x9E37u32;
            for i in 0..n {
                let t = i as f32 / rate;
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let noise = (seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
                let hit = |at: f32, f: f32| if t > at { let u = t - at; (noise * 0.6 + (u * f * 6.283).sin() * 0.5) * (-u * 130.0).exp() } else { 0.0 };
                out.push((hit(0.0, 2300.0) + hit(0.11, 1500.0) * 1.2) * 0.7);
            }
        }
        "boom" => {
            // A sonic boom: the N-wave's two sharp cracks a few hundredths apart, then the
            // rolling low tail of it coming off the buildings.
            let n = (1.6 * rate) as usize;
            let (mut lp, mut lp2) = (0.0f32, 0.0f32);
            for i in 0..n {
                let t = i as f32 / rate;
                let crack = (-(t * 140.0)).exp() + (-((t - 0.07).max(0.0) * 140.0)).exp() * if t >= 0.07 { 0.9 } else { 0.0 };
                let noise = rng.sym();
                lp += (noise - lp) * (0.04 + 0.6 * crack.min(1.0));
                lp2 += (lp - lp2) * 0.08;
                let thud = (t * 38.0 * 6.283).sin() * (-t * 5.0).exp();
                out.push((lp * crack * 2.4 + lp2 * 3.0 * (-t * 2.2).exp() + thud * 0.8).clamp(-1.0, 1.0));
            }
        }
        "skid" => {
            // Tyres: a dry, wavering squeal under a hiss.
            let n = (0.7 * rate) as usize;
            let (mut a, mut b, mut lp) = (0.0f32, 0.0f32, 0.0f32);
            for i in 0..n {
                let t = i as f32 / rate;
                let wob = (t * 23.0).sin() * 26.0 + (t * 61.0).sin() * 14.0;
                a += (880.0 - t * 190.0 + wob) / rate;
                b += (1130.0 - t * 230.0 + wob * 1.3) / rate;
                lp += (rng.sym() - lp) * 0.4;
                let env = (t / 0.03).min(1.0) * ((0.7 - t) / 0.35).clamp(0.0, 1.0);
                out.push((((a * 6.283).sin() * 1.6).tanh() * 0.3 + (b * 6.283).sin() * 0.16 + lp * 0.35) * env * 0.8);
            }
        }
        "carhorn" => {
            // A small car, two flat notes, cross about it.
            let n = (0.42 * rate) as usize;
            for i in 0..n {
                let t = i as f32 / rate;
                let env = (t / 0.012).min(1.0) * ((0.42 - t) / 0.05).clamp(0.0, 1.0);
                let a = ((t * 415.0 * 6.283).sin() * 2.2).tanh() + ((t * 494.0 * 6.283).sin() * 2.2).tanh() * 0.8;
                out.push(a * 0.3 * env);
            }
        }
        "horn" => {
            // Two reeds a minor third apart, driven hard.
            let n = (1.7 * rate) as usize;
            for i in 0..n {
                let t = i as f32 / rate;
                let env = (t / 0.06).min(1.0) * ((1.7 - t) / 0.35).clamp(0.0, 1.0);
                let a = (t * 233.0 * 6.283).sin() + (t * 277.0 * 6.283).sin() * 0.9 + (t * 116.5 * 6.283).sin() * 0.7;
                out.push(((a * 1.8).tanh() * 0.6 + rng.sym() * 0.05) * env * 0.8);
            }
        }
        "bell" => {
            // A cracked church bell: inharmonic partials, the low ones ringing longest.
            let n = (2.6 * rate) as usize;
            for i in 0..n {
                let t = i as f32 / rate;
                let mut s = 0.0;
                for (f, a, d) in [(98.0f32, 0.5f32, 0.9f32), (196.0, 0.8, 1.3), (235.0, 0.6, 1.8), (294.0, 0.4, 2.4), (392.0, 0.5, 3.0), (588.0, 0.25, 5.0), (823.0, 0.18, 8.0)] {
                    s += (t * f * 6.283).sin() * a * (-t * d).exp();
                }
                out.push((s * 0.4 + rng.sym() * 0.4 * (-t * 90.0).exp()).clamp(-1.0, 1.0));
            }
        }
        "creak" => {
            // Steel giving way: a slipping, stuttering groan.
            let n = (1.5 * rate) as usize;
            let (mut ph, mut lp) = (0.0f32, 0.0f32);
            for i in 0..n {
                let t = i as f32 / rate;
                let f = 74.0 + 30.0 * (t * 5.1).sin() + 46.0 * (t * 2.3).sin().max(0.0);
                ph += f / rate;
                let saw = ph.fract() * 2.0 - 1.0;
                lp += (saw * (0.6 + 0.4 * (t * 31.0).sin()) + rng.sym() * 0.25 - lp) * 0.16;
                out.push((lp * 1.8).tanh() * (t / 0.05).min(1.0) * ((1.5 - t) / 0.5).clamp(0.0, 1.0) * 0.8);
            }
        }
        "powerdown" => {
            let n = (1.1 * rate) as usize;
            let mut ph = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                ph += 420.0 * (-t * 3.2).exp() / rate + 28.0 / rate;
                let x = ph * 6.283;
                out.push(((x.sin() + (x * 2.0).sin() * 0.4) * 0.5 * (1.0 - t / 1.1) + rng.sym() * 0.7 * (-t * 60.0).exp()).clamp(-1.0, 1.0));
            }
        }
        "stroke0" | "stroke1" | "stroke2" | "stroke3" => {
            // A wet click with a note in it: each stroke of a signal a step higher.
            let base = [330.0, 392.0, 494.0, 587.0][(kind.as_bytes()[6] - b'0') as usize];
            let mut lp = 0.0f32;
            for i in 0..(0.16 * rate) as usize {
                let t = i as f32 / rate;
                lp += (rng.sym() - lp) * 0.3;
                let f = base * (1.0 + 0.5 * (-t * 60.0).exp());
                out.push(((t * f * 6.283).sin() * 0.4 + (t * f * 1.5 * 6.283).sin() * 0.12 + lp * 0.9 * (-t * 90.0).exp()) * (-t * 22.0).exp());
            }
        }
        "cough" => {
            // Two barks out of something with a lot of throat.
            let n = (0.5 * rate) as usize;
            let (mut lp, mut ph) = (0.0f32, 0.0f32);
            for i in 0..n {
                let t = i as f32 / rate;
                let hit = |at: f32| if t < at { 0.0 } else { ((t - at) / 0.012).min(1.0) * (-(t - at) * 15.0).exp() };
                let env = hit(0.0) + hit(0.2) * 0.8;
                lp += (rng.sym() - lp) * 0.22;
                ph += (105.0 - 60.0 * t) / rate;
                out.push((lp * 1.7 + (ph.fract() - 0.5) * 0.7) * env * 0.7);
            }
        }
        "groan" => {
            // The ship: very low, two throats a little apart, bubbling.
            let n = (2.2 * rate) as usize;
            let (mut a, mut b, mut lp) = (0.0f32, 0.0f32, 0.0f32);
            for i in 0..n {
                let t = i as f32 / rate;
                let k = t / 2.2;
                let f = 46.0 + 26.0 * (k * 3.1416).sin() + 3.0 * (t * 23.0).sin();
                a += f / rate;
                b += f * 1.51 / rate;
                let wet = 0.6 + 0.4 * (t * 37.0 + 3.0 * (t * 5.0).sin()).sin();
                let s = (a.fract() - 0.5) * 1.2 + (b.fract() - 0.5) * 0.7 + rng.sym() * 0.25;
                lp += (s - lp) * 0.07;
                out.push((lp * 2.6).tanh() * wet * (k * 3.1416).sin().max(0.0).powf(0.6) * 0.9);
            }
        }
        "hum" => {
            let n = (0.34 * rate) as usize;
            for i in 0..n {
                let t = i as f32 / rate;
                let env = (t / 0.03).min(1.0) * (1.0 - t / 0.34);
                out.push(((t * 176.0 * 6.283).sin() * 0.5 + (t * 181.0 * 6.283).sin() * 0.4 + (t * 528.0 * 6.283).sin() * 0.12) * env * 0.5);
            }
        }
        "gale" => {
            // Wind: noise through a throat that keeps changing shape. Loops.
            let n = (6.0 * rate) as usize;
            let (mut l1, mut l2) = (0.0f32, 0.0f32);
            for i in 0..n {
                let t = i as f32 / n as f32 * 6.283;
                let g = 0.55 + 0.3 * (t * 2.0).sin() + 0.15 * (t * 5.0 + 1.0).sin();
                let c = 0.03 + 0.07 * g;
                l1 += (rng.sym() - l1) * c;
                l2 += (l1 - l2) * c * 1.6;
                out.push(((l1 - l2) * 3.6 + l2 * 1.6) * g);
            }
        }
        "qte" => {
            for i in 0..(0.07 * rate) as usize {
                let t = i as f32 / rate;
                out.push((t * 1320.0 * 6.283).sin() * 0.35 * (1.0 - t / 0.07));
            }
        }
        "good" => {
            for i in 0..(0.35 * rate) as usize {
                let t = i as f32 / rate;
                let f = if t < 0.1 { 660.0 } else { 990.0 };
                out.push((t * f * 6.283).sin() * 0.3 * (1.0 - t / 0.35));
            }
        }
        "bad" => {
            for i in 0..(0.4 * rate) as usize {
                let t = i as f32 / rate;
                out.push(((t * 140.0 * 6.283).sin().signum()) * 0.2 * (1.0 - t / 0.4));
            }
        }
        "reveal" => {
            let n = (0.9 * rate) as usize;
            let mut ph = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                let f = 90.0 + t * 140.0;
                ph += f / rate;
                let s = (ph * 6.283).sin() + (ph * 2.01 * 6.283).sin() * 0.5 + rng.sym() * 0.15;
                out.push(s * 0.35 * (t / 0.1).min(1.0) * (1.0 - t / 0.9));
            }
        }
        "absorb" => {
            let n = (1.6 * rate) as usize;
            let mut ph = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                let f = 50.0 + t * t * 220.0;
                ph += f / rate;
                let s = (ph * 6.283).sin() * 0.6 + (ph * 3.0 * 6.283).sin() * 0.25 + rng.sym() * 0.1 * t;
                out.push(s * 0.5 * (t / 0.2).min(1.0) * (1.0 - t / 1.6).powf(0.5));
            }
        }
        "rain" => {
            let n = (4.0 * rate) as usize;
            let mut lp = 0.0f32;
            for i in 0..n {
                lp += (rng.sym() - lp) * 0.35;
                let drop = if rng.chance(0.0008) { rng.sym() * 0.6 } else { 0.0 };
                let edge = ((i as f32 / n as f32) * 3.1416).sin().powf(0.1);
                out.push((lp * 0.25 + drop) * edge);
            }
        }
        "siren" => {
            let n = (2.4 * rate) as usize;
            let mut ph = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                let f = if (t / 0.6) as i32 % 2 == 0 { 740.0 } else { 960.0 };
                ph += f / rate;
                out.push(((ph * 6.283).sin() * 0.7 + (ph * 2.0 * 6.283).sin() * 0.2) * 0.25);
            }
        }
        "net" => {
            // A weighted mesh unfurling: a short rush of air with a snap at the end.
            let n = (0.28 * rate) as usize;
            let mut lp = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                lp += (rng.sym() - lp) * (0.08 + 0.4 * t / 0.28);
                let snap = if t > 0.22 { rng.sym() * (1.0 - (t - 0.22) / 0.06) } else { 0.0 };
                out.push((lp * 0.9 * (t / 0.05).min(1.0) * (1.0 - t / 0.28) + snap * 0.5) * 0.7);
            }
        }
        "tear" => {
            // Fibres giving way: crackling bursts.
            let n = (0.35 * rate) as usize;
            for i in 0..n {
                let t = i as f32 / rate;
                let crack = if rng.chance(0.02) { rng.sym() } else { 0.0 };
                out.push((crack + rng.sym() * 0.15) * (1.0 - t / 0.35) * 0.8);
            }
        }
        "servo" => {
            // Power-armour joint: a whine rising, under a buzz.
            let n = (0.32 * rate) as usize;
            let mut ph = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                let f = 260.0 + t * 900.0;
                ph += f / rate;
                let s = (ph * 6.283).sin() * 0.4 + ((ph * 0.5).fract() - 0.5) * 0.3;
                out.push(s * 0.35 * (t / 0.03).min(1.0) * (1.0 - t / 0.32));
            }
        }
        "rank_lo" | "rank_mid" | "rank_hi" => {
            // A sting: two struck notes a fifth apart, higher for higher ranks.
            let base = match kind {
                "rank_lo" => 330.0,
                "rank_mid" => 440.0,
                _ => 587.0,
            };
            for i in 0..(0.45 * rate) as usize {
                let t = i as f32 / rate;
                let f = if t < 0.09 { base } else { base * 1.5 };
                let tt = if t < 0.09 { t } else { t - 0.09 };
                let s = (t * f * 6.283).sin() + (t * f * 2.0 * 6.283).sin() * 0.3;
                out.push(s * 0.28 * (-tt * 7.0).exp());
            }
        }
        "rank_down" => {
            let mut ph = 0.0f32;
            for i in 0..(0.4 * rate) as usize {
                let t = i as f32 / rate;
                ph += (300.0 - t * 400.0) / rate;
                out.push((ph * 6.283).sin() * 0.25 * (1.0 - t / 0.4));
            }
        }
        "saw" => {
            // A two-stroke with its teeth in something: a rough buzz, and grit over it.
            let n = (0.13 * rate) as usize;
            let (mut ph, mut lp) = (0.0f32, 0.0f32);
            for i in 0..n {
                let t = i as f32 / rate;
                ph += (118.0 + (t * 90.0).sin() * 9.0) / rate;
                let engine = ((ph.fract() - 0.5) * 2.0).powi(3) + ((ph * 7.03).fract() - 0.5) * 0.5;
                lp += (rng.sym() - lp) * 0.6;
                out.push((engine * 0.5 + lp * 0.45) * (t / 0.008).min(1.0) * ((0.13 - t) / 0.02).min(1.0) * 0.6);
            }
        }
        "sense" => {
            // Everything else going quiet: a breath in reverse, falling, and one heavy beat.
            let n = (0.9 * rate) as usize;
            let (mut ph, mut lp) = (0.0f32, 0.0f32);
            for i in 0..n {
                let t = i as f32 / rate;
                let u = t / 0.9;
                lp += (rng.sym() - lp) * (0.02 + 0.10 * (1.0 - u));
                ph += (150.0 - 105.0 * u) / rate;
                let beat = if t > 0.3 { ((t - 0.3) * 52.0 * 6.283).sin() * (-(t - 0.3) * 11.0).exp() } else { 0.0 };
                out.push(lp * 1.9 * (u * 6.0).min(1.0) * (1.0 - u) + (ph * 6.283).sin() * 0.28 * (1.0 - u) + beat * 0.8);
            }
        }
        "mark_a" | "mark_b" | "mark_c" => {
            // A claw on glass, a little higher each time.
            let base = match kind {
                "mark_a" => 190.0,
                "mark_b" => 230.0,
                _ => 285.0,
            };
            let n = (0.16 * rate) as usize;
            let mut ph = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                ph += base * (1.0 + 0.5 * (-t * 60.0).exp()) / rate;
                let click = rng.sym() * (-t * 220.0).exp() * 0.5;
                out.push(((ph * 6.283).sin() * 0.7 + (ph * 2.76 * 6.283).sin() * 0.25) * (-t * 26.0).exp() * 0.6 + click);
            }
        }
        "serum" => {
            // The needle, then the plunger.
            let n = (0.3 * rate) as usize;
            let mut lp = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                lp += (rng.sym() - lp) * 0.7;
                let prick = (-t * 160.0).exp();
                let hiss = if t > 0.05 { (1.0 - (t - 0.05) / 0.25) * ((t - 0.05) / 0.02).min(1.0) } else { 0.0 };
                out.push(lp * (prick * 0.7 + hiss * 0.22));
            }
        }
        "heart" => {
            // Lub-dub, once a second.
            let n = rate as usize;
            for i in 0..n {
                let t = i as f32 / rate;
                let beat = |t0: f32, k: f32| -> f32 {
                    let d = t - t0;
                    if d < 0.0 { 0.0 } else { (d * 55.0 * 6.283).sin() * (-d * 22.0).exp() * k }
                };
                out.push((beat(0.0, 1.0) + beat(0.2, 0.7)) * 0.8);
            }
        }
        "explosion" => {
            let n = (1.4 * rate) as usize;
            let mut lp = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                lp += (rng.sym() - lp) * (0.05 + 0.5 * (-t * 10.0).exp());
                let thump = (t * 45.0 * 6.283).sin() * (-t * 5.0).exp();
                out.push((lp * 2.5 + thump) * (-t * 2.2).exp() * 0.8);
            }
        }
        _ => {}
    }
    out
}

impl Audio {
    pub async fn load() -> Audio {
        let mut banks: HashMap<&'static str, Vec<Sound>> = HashMap::new();
        for (ev, bytes) in SFX.iter() {
            if let Ok(s) = load_sound_from_bytes(bytes).await {
                banks.entry(*ev).or_default().push(s);
            }
        }
        let mut synthd = HashMap::new();
        for k in ["skid", "carhorn", "engine0", "engine1", "engine2", "engine3", "engine4", "stroke0", "stroke1", "stroke2", "stroke3", "cough", "groan", "hum", "gale", "horn", "bell", "creak", "powerdown", "jet", "cannon", "laser", "sonic", "boom", "ring", "cock", "qte", "good", "bad", "reveal", "absorb", "rain", "siren", "explosion", "net", "tear", "servo", "rank_lo", "rank_mid", "rank_hi", "rank_down", "saw", "sense", "mark_a", "mark_b", "mark_c", "serum", "heart"] {
            if let Ok(s) = load_sound_from_bytes(&wav(&synth(k))).await {
                synthd.insert(k, s);
            }
        }
        for k in BLIPS {
            if let Ok(s) = load_sound_from_bytes(&wav(&synth(k))).await {
                synthd.insert(k, s);
            }
        }
        let rain = synthd.get("rain").cloned();
        let siren = synthd.get("siren").cloned();
        let mut music = Vec::new();
        for name in LAYERS {
            let mut paths = Vec::new();
            for dir in music_dirs(name) {
                let Ok(rd) = std::fs::read_dir(&dir) else { continue };
                paths = rd.flatten().map(|e| e.path()).filter(|p| p.extension().map(|x| x == "ogg" || x == "wav").unwrap_or(false)).collect();
                paths.sort();
                if !paths.is_empty() {
                    break;
                }
            }
            music.push(Layer { name, paths, cur: None, last: None, vol: 0.0 });
        }
        let out = if music.iter().any(|l| !l.paths.is_empty()) { super::music::Out::new() } else { None };
        // Seeded from the clock, so the first track differs from one run to the next.
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(42);
        Audio { banks, synth: synthd, gaps: HashMap::new(), rng: Rng::new(seed | 1), volume: 0.8, rain, rain_on: false, siren, siren_on: false, traffic_on: false, heart_on: false, hum_on: false, gale_on: false, engine: [0.0; 5], muted: false, music_volume: 0.6, music, out }
    }

    /// How many music tracks were found (for the settings screen).
    pub fn music_tracks(&self) -> usize {
        if self.out.is_none() {
            return 0;
        }
        self.music.iter().map(|l| l.paths.len()).sum()
    }

    /// Crossfade to the `want` layer (None for silence). Call every frame.
    pub fn music(&mut self, want: Option<&str>, dt: f32) {
        let master = if self.muted { 0.0 } else { self.music_volume * self.volume };
        let Some(out) = self.out.as_mut() else { return };
        for l in self.music.iter_mut() {
            if l.paths.is_empty() {
                continue;
            }
            let wanted = Some(l.name) == want;
            if wanted && l.cur.is_none() {
                // A new track each time the layer starts, not the one it played last.
                let n = l.paths.len();
                let mut i = self.rng.int(0, n as i32) as usize;
                if n > 1 && Some(i) == l.last {
                    i = (i + 1) % n;
                }
                l.last = Some(i);
                l.vol = 0.0;
                l.cur = out.play(&l.paths[i]);
            }
            let Some(id) = l.cur else { continue };
            let target = if wanted { 1.0 } else { 0.0 };
            // Fade in over 1.5 s, out over 2.5 s.
            let rate = if target > l.vol { dt / 1.5 } else { dt / 2.5 };
            l.vol = if target > l.vol { (l.vol + rate).min(target) } else { (l.vol - rate).max(target) };
            if l.vol <= 0.0 && !wanted {
                out.stop(id);
                l.cur = None;
            } else {
                // Squared, so the fade sounds even to the ear.
                out.set_volume(id, l.vol * l.vol * master);
            }
        }
    }

    fn play_bank(&mut self, ev: &'static str, vol: f32, gap: f64) {
        let now = macroquad::time::get_time();
        if let Some(t) = self.gaps.get(ev) {
            if now - t < gap {
                return;
            }
        }
        self.gaps.insert(ev, now);
        let v = (vol * self.volume).clamp(0.0, 1.0);
        if v < 0.02 || self.muted {
            return;
        }
        if let Some(b) = self.banks.get(ev) {
            if !b.is_empty() {
                let s = &b[self.rng.int(0, b.len() as i32) as usize];
                play_sound(s, PlaySoundParams { looped: false, volume: v });
            }
        } else if let Some(s) = self.synth.get(ev) {
            play_sound(s, PlaySoundParams { looped: false, volume: v });
        }
    }

    /// A cutscene voice blip: `voice` is m, h or l (see `BLIPS`), `n` picks the pitch.
    pub fn blip(&mut self, voice: char, n: usize) {
        if self.muted {
            return;
        }
        let base = match voice {
            'm' => 0,
            'h' => 3,
            _ => 6,
        };
        if let Some(s) = self.synth.get(BLIPS[base + n % 3]) {
            play_sound(s, PlaySoundParams { looped: false, volume: self.volume * 0.35 });
        }
    }

    pub fn cue(&mut self, c: Cue, listener: Vec2) {
        let at = |p: Vec2| -> f32 { (1.0 - (p - listener).length() / 900.0).clamp(0.0, 1.0).powf(1.4) };
        match c {
            Cue::Saw(p) => self.play_bank("saw", at(p) * 0.6, 0.07),
            Cue::Sense(_) => self.play_bank("sense", 0.8, 0.3),
            Cue::Mark(n) => self.play_bank(["mark_a", "mark_a", "mark_b", "mark_b", "mark_c", "mark_c"][(n.max(1) as usize - 1).min(5)], 0.7, 0.02),
            Cue::Serum(p) => self.play_bank("serum", at(p) * 0.8, 0.1),
            Cue::Punch(p) => self.play_bank("punch_hit", at(p) * 0.8, 0.03),
            Cue::PunchHeavy(p) => {
                self.play_bank("punch_hit", at(p), 0.03);
                self.play_bank("impact_heavy", at(p) * 0.7, 0.06);
            }
            Cue::Whoosh(p) => self.play_bank("swing", at(p) * 0.5, 0.05),
            Cue::Smash(p, k) => self.play_bank("impact_heavy", at(p) * (0.4 + k * 0.6), 0.07),
            Cue::Glass(p) => self.play_bank("glass", at(p) * 0.8, 0.08),
            Cue::Bone(p) => self.play_bank("bone_break", at(p), 0.06),
            Cue::Sever(p) => self.play_bank("sever", at(p), 0.06),
            Cue::Splat(p) => self.play_bank("burst", at(p), 0.06),
            Cue::Scream(p, _) => self.play_bank("scream_m", at(p) * 0.6, 0.35),
            Cue::Pain(p, f) => self.play_bank(if f { "pain_f" } else { "pain_m" }, at(p) * 0.6, 0.15),
            Cue::Death(p, f) => self.play_bank(if f { "death_f" } else { "death_m" }, at(p) * 0.7, 0.12),
            Cue::Pistol(p) => self.play_bank("police_shot", at(p) * 0.6, 0.05),
            Cue::Rifle(p) => self.play_bank("rifle_shot", at(p) * 0.55, 0.06),
            Cue::Explosion(p, k) => {
                self.play_bank("explosion", at(p) * (0.6 + k * 0.4), 0.1);
                self.play_bank("rumble", at(p) * 0.6, 0.4);
            }
            Cue::Rumble(p, k) => self.play_bank("rumble", at(p) * (0.4 + k * 0.6), 0.5),
            Cue::Slam(p) => {
                self.play_bank("impact_heavy", at(p), 0.05);
                self.play_bank("shatter", at(p) * 0.5, 0.1);
            }
            Cue::CarHit(p) => self.play_bank("car_hit", at(p), 0.08),
            Cue::Laser(p) => self.play_bank("laser", at(p) * 0.5, 0.08),
            Cue::Sonic(p) => self.play_bank("sonic", at(p), 0.3),
            Cue::Land(p, k) => self.play_bank("impact_heavy", at(p) * k * 0.6, 0.15),
            Cue::QteBeep => self.play_bank("qte", 0.6, 0.03),
            Cue::QteGood => self.play_bank("good", 0.7, 0.2),
            Cue::QteBad => self.play_bank("bad", 0.7, 0.2),
            Cue::Absorb(_) => self.play_bank("absorb", 1.0, 0.5),
            Cue::Reveal(_) => self.play_bank("reveal", 0.7, 0.4),
            Cue::Ui => self.play_bank("ui_click", 0.5, 0.04),
            Cue::Net(p) => {
                self.play_bank("net", at(p) * 0.8, 0.1);
            }
            Cue::NetTear(p) => {
                self.play_bank("tear", at(p), 0.2);
                self.play_bank("swing", at(p) * 0.6, 0.05);
            }
            Cue::Servo(p) => {
                self.play_bank("servo", at(p) * 0.5, 0.25);
                self.play_bank("impact_heavy", at(p) * 0.25, 0.2);
            }
            Cue::StyleUp(r) => self.play_bank(if r >= 5 { "rank_hi" } else if r >= 3 { "rank_mid" } else { "rank_lo" }, 0.55, 0.15),
            Cue::StyleDown => self.play_bank("rank_down", 0.45, 0.5),
            Cue::Lightning(p) => {
                self.play_bank("lightning", at(p), 0.12);
                self.play_bank("sonic", at(p) * 0.3, 0.3);
            }
            Cue::Water(p) => self.play_bank("water", at(p) * 0.8, 0.12),
            Cue::Fire(p) => self.play_bank("fire", at(p) * 0.7, 0.25),
            Cue::Grind(p) => self.play_bank("grind", at(p) * 0.8, 0.12),
            Cue::GasLeak(p) => self.play_bank("gas_leak", at(p) * 0.8, 1.0),
            Cue::Jet(p) => self.play_bank("jet", (at(p) * 1.4).min(1.0), 1.2),
            Cue::Cannon(p) => self.play_bank("cannon", at(p) * 0.8, 0.25),
            Cue::Kick(p) => {
                self.play_bank("impact_heavy", at(p) * 0.5, 0.1);
                self.play_bank("swing", at(p) * 0.5, 0.05);
            }
            Cue::Boom(p) => {
                self.play_bank("boom", (at(p) * 1.3).min(1.0), 0.5);
                self.play_bank("glass", at(p) * 0.5, 0.2);
            }
            Cue::Flashbang(p) => {
                self.play_bank("explosion", at(p) * 0.6, 0.2);
                self.play_bank("glass", at(p) * 0.4, 0.2);
                self.play_bank("ring", (at(p) * 1.4).min(1.0), 1.0);
            }
            Cue::Horn(p) => self.play_bank("horn", (at(p) * 1.4).min(1.0), 1.5),
            Cue::Bell(p) => self.play_bank("bell", at(p), 0.12),
            Cue::Creak(p) => self.play_bank("creak", at(p), 0.5),
            Cue::Crunch(p, k) => {
                self.play_bank("car_hit", at(p) * (0.5 + 0.5 * k), 0.05);
                self.play_bank("impact_heavy", at(p) * k, 0.06);
                self.play_bank("shatter", at(p) * k * 0.6, 0.1);
            }
            Cue::Clang(p, k) => self.play_bank("car_hit", at(p) * k * 0.45, 0.09),
            Cue::Skid(p) => self.play_bank("skid", at(p) * 0.45, 0.3),
            Cue::CarHorn(p) => self.play_bank("carhorn", at(p) * 0.6, 0.25),
            Cue::PowerDown(p) => self.play_bank("powerdown", (at(p) * 1.4).min(1.0), 0.5),
            Cue::Stroke(n) => self.play_bank(["stroke0", "stroke1", "stroke2", "stroke3"][(n as usize).saturating_sub(1).min(3)], 0.6, 0.02),
            Cue::Cough => self.play_bank("cough", 0.8, 0.15),
            Cue::Groan(p) => self.play_bank("groan", (at(p) * 1.5).min(1.0), 1.0),
            Cue::Hum(p) => self.play_bank("hum", at(p) * 0.6, 0.1),
            Cue::Reach(p) => self.play_bank("cock", (at(p) * 1.2).min(1.0), 0.1),
            Cue::SuperHit(p) => {
                self.play_bank("boom", at(p) * 0.8, 0.2);
                self.play_bank("impact_heavy", at(p), 0.05);
                self.play_bank("burst", at(p) * 0.8, 0.05);
            }
        }
    }

    /// The wind, as hard as it's blowing.
    pub fn gale(&mut self, k: f32) {
        let want = k > 0.05 && !self.muted;
        let Some(s) = self.synth.get("gale") else { return };
        if want != self.gale_on {
            if want {
                play_sound(s, PlaySoundParams { looped: true, volume: 0.0 });
            } else {
                stop_sound(s);
            }
            self.gale_on = want;
        }
        if want {
            set_sound_volume(s, (k * 0.55 * self.volume).min(1.0));
        }
    }

    /// The Halo's engines, always under everything up there.
    pub fn hum(&mut self, on: bool) {
        let want = on && !self.muted;
        if want != self.hum_on {
            if let Some(s) = self.banks.get("station_hum").and_then(|b| b.first()) {
                if want {
                    play_sound(s, PlaySoundParams { looped: true, volume: 0.5 * self.volume });
                } else {
                    stop_sound(s);
                }
            }
            self.hum_on = want;
        }
    }

    /// The car you're driving: `(revs, load)`, both 0-1, or None on foot. The loops either side of
    /// the revs are mixed.
    pub fn engine(&mut self, on: Option<(f32, f32)>) {
        for (i, name) in ENGINE.iter().enumerate() {
            let want = match on {
                Some((rev, load)) if !self.muted => (1.0 - (rev.clamp(0.0, 1.0) * 4.0 - i as f32).abs()).max(0.0).sqrt() * (0.22 + 0.2 * load) * self.volume,
                _ => 0.0,
            };
            let Some(s) = self.synth.get(name) else { continue };
            let was = self.engine[i];
            if want > 0.0 && was == 0.0 {
                play_sound(s, PlaySoundParams { looped: true, volume: want });
            } else if want == 0.0 && was > 0.0 {
                stop_sound(s);
            } else if want != was {
                set_sound_volume(s, want);
            }
            self.engine[i] = want;
        }
    }

    /// The heartbeat under everything while you starve.
    pub fn heart(&mut self, on: bool) {
        let want = on && !self.muted;
        if want != self.heart_on {
            if let Some(s) = self.synth.get("heart") {
                if want {
                    play_sound(s, PlaySoundParams { looped: true, volume: 0.5 * self.volume });
                } else {
                    stop_sound(s);
                }
            }
            self.heart_on = want;
        }
    }

    /// Beds: rain and the siren while units are on you.
    pub fn beds(&mut self, rain: f32, siren: bool, traffic: bool) {
        let want_rain = rain > 0.05 && !self.muted;
        if want_rain != self.rain_on {
            if let Some(s) = &self.rain {
                if want_rain {
                    play_sound(s, PlaySoundParams { looped: true, volume: rain * 0.5 * self.volume });
                } else {
                    stop_sound(s);
                }
            }
            self.rain_on = want_rain;
        }
        let want_siren = siren && !self.muted;
        if want_siren != self.siren_on {
            if let Some(s) = &self.siren {
                if want_siren {
                    play_sound(s, PlaySoundParams { looped: true, volume: 0.18 * self.volume });
                } else {
                    stop_sound(s);
                }
            }
            self.siren_on = want_siren;
        }
        let want_traffic = traffic && !self.muted;
        if want_traffic != self.traffic_on {
            if let Some(b) = self.banks.get("amb_traffic") {
                if let Some(s) = b.first() {
                    if want_traffic {
                        play_sound(s, PlaySoundParams { looped: true, volume: 0.25 * self.volume });
                    } else {
                        stop_sound(s);
                    }
                }
            }
            self.traffic_on = want_traffic;
        }
        if let Some(s) = &self.rain {
            if self.rain_on {
                set_sound_volume(s, rain * 0.5 * self.volume);
            }
        }
    }

    pub fn stop_beds(&mut self) {
        self.beds(0.0, false, false);
        self.engine(None);
        self.heart(false);
        self.gale(0.0);
    }
}
