//! Sound (the 3D game's Sfx, ported with the owner's picks). The sim says
//! what happened (`Game::cues`); this plays it, quieter the further it is
//! from the middle of the view, with a minimum gap per event so a burst of
//! hits doesn't stack. Ambience: traffic by day, wind (more at night), rain
//! (a noise loop made here), the siren while you're wanted. macroquad mixes
//! volume only (no pan, no pitch), so variety comes from the pools.

use crate::sim::game::{Cue, Game};
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};
use macroquad::rand;
use std::collections::HashMap;

#[path = "sfx_files.rs"]
mod files;

pub struct Sfx {
    bank: HashMap<&'static str, Vec<Sound>>,
    last: HashMap<&'static str, f64>,
    loops: Vec<(Sound, f32)>,
    looping: bool,
    /// Master volume (Settings > volume).
    pub master: f32,
    terrified: u32,
    stars: u32,
}

const TRAFFIC: usize = 0;
const WIND: usize = 1;
const RAIN: usize = 2;
const SIREN: usize = 3;

/// Base volume per event (from the 3D game's dB, with headroom for the mix).
fn base(ev: &str) -> f32 {
    let db: f32 = match ev {
        "punch_hit" => 2.0,
        "bone_break" => -2.0,
        "burst" => 3.0,
        "police_shot" => 0.0,
        "rifle_shot" => 1.0,
        "swing" => -5.0,
        "impact_heavy" => 4.0,
        "shatter" => -2.0,
        "stinger_corrupt" => -1.0,
        "scream_m" => -2.0,
        "pain_m" | "pain_f" => -3.0,
        "death_m" | "death_f" => -1.0,
        "glass" => -4.0,
        "car_hit" => 0.0,
        "rumble" => 4.0,
        "ui_click" => -8.0,
        _ => 0.0,
    };
    10f32.powf(db / 20.0) * 0.45
}

/// A seamless loop of rain: filtered noise, 3 s, 16-bit mono WAV.
fn rain_wav() -> Vec<u8> {
    let rate = 22050u32;
    let n = rate as usize * 3;
    let mut s = vec![0f32; n];
    let mut seed = 0x1234_5678u32;
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    // Run twice round so the filter state at the seam matches.
    for pass in 0..2 {
        for i in 0..n {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let w = (seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
            lp += (w - lp) * 0.35;
            lp2 += (lp - lp2) * 0.08;
            // Hiss plus a softer body, and now and then a heavier drop.
            let drop = if seed % 2900 == 0 { 0.6 } else { 0.0 };
            if pass == 1 {
                s[i] = lp * 0.55 + lp2 * 0.9 + drop * w;
            }
        }
    }
    wav(&s, rate)
}

/// A car horn made in code: two detuned reedy tones, a quick swell and fall.
fn horn_wav() -> Vec<u8> {
    let rate = 22050u32;
    let n = (rate as f32 * 0.42) as usize;
    let s: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / rate as f32;
            let env = (t / 0.02).min(1.0) * ((0.42 - t) / 0.08).clamp(0.0, 1.0);
            let tone = |f: f32| ((t * f * std::f32::consts::TAU).sin() * 3.0).tanh();
            (tone(415.0) + tone(523.0) * 0.8) * 0.33 * env
        })
        .collect();
    wav(&s, rate)
}

/// A British two-tone ("nee-naw") siren loop, synthesised: a reedy horn
/// tone (odd harmonics, soft-clipped) gliding between two notes, through a
/// little speaker-cone low-pass. Whole cycles, so it loops without a click.
fn siren_wav() -> Vec<u8> {
    let rate = 22050u32;
    let (hi, lo, half) = (590.0f32, 440.0f32, 0.55f32);
    let len = half * 2.0 * 4.0;
    let n = (rate as f32 * len) as usize;
    let mut phase = 0.0f32;
    let mut lp = 0.0f32;
    let s: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / rate as f32;
            let k = (t % (half * 2.0)) / half;
            // A short glide at each change of note.
            let g = |x: f32| (x / 0.05).clamp(0.0, 1.0);
            let f = if k < 1.0 { lo + (hi - lo) * g(k * half) } else { hi + (lo - hi) * g((k - 1.0) * half) };
            phase = (phase + f / rate as f32).fract();
            let a = phase * std::f32::consts::TAU;
            let raw = a.sin() + (3.0 * a).sin() / 3.0 + (5.0 * a).sin() / 5.0 + (7.0 * a).sin() / 9.0;
            let y = (raw * 1.6).tanh();
            lp += (y - lp) * 0.35;
            lp * 0.4
        })
        .collect();
    wav(&s, rate)
}

/// 16-bit mono WAV bytes.
fn wav(s: &[f32], rate: u32) -> Vec<u8> {
    let n = s.len();
    let mut out = Vec::with_capacity(44 + n * 2);
    let data = (n * 2) as u32;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for &v in s {
        out.extend_from_slice(&((v.clamp(-1.0, 1.0) * 20000.0) as i16).to_le_bytes());
    }
    out
}

impl Sfx {
    /// Load every sound. None if the audio backend can't decode them.
    pub async fn load(master: f32) -> Option<Sfx> {
        let mut bank = HashMap::new();
        for (ev, list) in files::FILES {
            let mut v = Vec::new();
            for bytes in list.iter() {
                if let Ok(s) = load_sound_from_bytes(bytes).await {
                    v.push(s);
                }
            }
            bank.insert(*ev, v);
        }
        let one = |bank: &HashMap<&str, Vec<Sound>>, ev: &str| bank.get(ev).and_then(|v| v.first().cloned());
        let traffic = one(&bank, "amb_traffic")?;
        let wind = one(&bank, "amb_wind")?;
        let siren = load_sound_from_bytes(&siren_wav()).await.ok()?;
        let rain = load_sound_from_bytes(&rain_wav()).await.ok()?;
        if let Ok(h) = load_sound_from_bytes(&horn_wav()).await {
            bank.insert("horn", vec![h]);
        }
        Some(Sfx {
            bank,
            last: HashMap::new(),
            loops: vec![(traffic, 0.0), (wind, 0.0), (rain, 0.0), (siren, 0.0)],
            looping: false,
            master,
            terrified: 0,
            stars: 0,
        })
    }

    /// One sound from `ev`'s pool at `vol` (0..1), unless one played within `gap_ms`.
    pub fn play(&mut self, ev: &'static str, vol: f32, gap_ms: f64) {
        let now = macroquad::time::get_time() * 1000.0;
        if let Some(t) = self.last.get(ev) {
            if now - t < gap_ms {
                return;
            }
        }
        let Some(pool) = self.bank.get(ev) else { return };
        if pool.is_empty() || vol <= 0.01 {
            return;
        }
        let s = &pool[rand::gen_range(0, pool.len())];
        let v = (vol * base(ev) * self.master).min(1.0);
        play_sound(s, PlaySoundParams { looped: false, volume: v });
        self.last.insert(ev, now);
    }

    /// The street's cues this frame, heard from `ear` (the middle of the view).
    pub fn cues(&mut self, g: &Game, ear: (f32, f32)) {
        let at = |x: f32, y: f32| {
            let d = ((x - ear.0).powi(2) + (y - ear.1).powi(2)).sqrt();
            (1.0 - d / 900.0).clamp(0.06, 1.0)
        };
        let voice = |p: f32| if rand::gen_range(0.0, 1.0) < p { "pain_f" } else { "pain_m" };
        for c in g.cues.clone() {
            match c {
                Cue::Hit { x, y, heavy } => {
                    let k = at(x, y);
                    self.play("punch_hit", k, 25.0);
                    if heavy {
                        self.play("impact_heavy", k * 0.8, 90.0);
                        self.play("bone_break", k, 60.0);
                    }
                    if rand::gen_range(0.0, 1.0) < 0.35 {
                        self.play(voice(0.35), k, 120.0);
                    }
                }
                Cue::Burst { x, y } => self.play("burst", at(x, y), 40.0),
                Cue::Sever { x, y } => self.play("sever", at(x, y), 50.0),
                Cue::Death { x, y } => {
                    let ev = if rand::gen_range(0.0, 1.0) < 0.35 { "death_f" } else { "death_m" };
                    self.play(ev, at(x, y), 110.0);
                }
                Cue::Throw => self.play("swing", 0.9, 60.0),
                Cue::Evade => self.play("swing", 0.7, 60.0),
                Cue::Tell { x, y } => self.play("swing", at(x, y) * 0.8, 200.0),
                Cue::Grab | Cue::Grabbed => {}
                Cue::Rip { x, y } => self.play("shatter", at(x, y), 70.0),
                Cue::Smash { x, y } => {
                    self.play("impact_heavy", at(x, y), 90.0);
                    self.play("glass", at(x, y) * 0.6, 150.0);
                }
                Cue::Harvest { .. } | Cue::Absorb { .. } => self.play("stinger_corrupt", 1.0, 400.0),
                Cue::Hurt => self.play("punch_hit", 0.5, 70.0),
                Cue::Crash { x, y, big } => {
                    self.play("impact_heavy", at(x, y), 100.0);
                    if big {
                        self.play("rumble", at(x, y), 600.0);
                    }
                }
                Cue::Slam { x, y, speed } => {
                    let k = at(x, y) * (0.5 + (speed / 1400.0).min(0.5));
                    self.play("impact_heavy", k, 70.0);
                    self.play("bone_break", k * 0.8, 90.0);
                }
                Cue::Finisher => self.play("rumble", 0.7, 1500.0),
                Cue::News => self.play("ui_click", 0.8, 300.0),
                Cue::Horn { x, y } => self.play("horn", at(x, y) * 0.6, 400.0),
                Cue::Shot { x, y, rifle } => self.play(if rifle { "rifle_shot" } else { "police_shot" }, at(x, y), 20.0),
                Cue::CarHit { x, y } => self.play("car_hit", at(x, y), 80.0),
                Cue::Explosion { x, y } => {
                    self.play("rumble", at(x, y).max(0.4), 300.0);
                    self.play("impact_heavy", at(x, y), 0.0);
                    self.play("glass", at(x, y), 0.0);
                }
                Cue::Glass { x, y, n } => self.play("glass", at(x, y) * (0.35 + (n as f32 / 80.0).min(0.65)), 45.0),
                Cue::Freeze { x, y } => self.play("glass", at(x, y) * 0.7, 150.0),
                Cue::RivalArrives | Cue::Roar { .. } => self.play("rumble", 0.8, 800.0),
                Cue::Open { x, y } => self.play("impact_heavy", at(x, y) * 0.6, 200.0),
                Cue::Prompt | Cue::Recalled | Cue::Saved { .. } => self.play("ui_click", 1.0, 120.0),
                Cue::QteOk => self.play("impact_heavy", 1.0, 0.0),
                Cue::QteFail => self.play("punch_hit", 1.0, 0.0),
                Cue::Thrall { x, y } => self.play("stinger_corrupt", at(x, y) * 0.5, 300.0),
                Cue::Bend | Cue::Zap => {}
            }
        }
        // Someone breaks and runs: a scream.
        let t = g.people.terrified;
        if t > self.terrified {
            self.play("scream_m", 0.6, 260.0);
        }
        self.terrified = t;
        // The alert going up: a low sting.
        if g.wanted.stars > self.stars {
            self.play("stinger_corrupt", 0.6, 500.0);
        }
        self.stars = g.wanted.stars;
    }

    /// The beds under it all; `street` false (aboard, a debrief) fades them out.
    pub fn ambience(&mut self, g: Option<&Game>, dt: f32) {
        let want = match g {
            Some(g) => {
                let night = g.sky.night();
                let busy = g.sky.people_k();
                [
                    0.30 * (1.0 - night * 0.7) * busy,
                    0.12 + 0.14 * night,
                    0.55 * g.sky.rain,
                    if g.wanted.stars > 0 { 0.16 + 0.05 * g.wanted.stars as f32 } else { 0.0 },
                ]
            }
            None => [0.0; 4],
        };
        if !self.looping {
            if want.iter().all(|w| *w <= 0.0) {
                return;
            }
            for (s, v) in &mut self.loops {
                *v = 0.0;
                play_sound(s, PlaySoundParams { looped: true, volume: 0.0 });
            }
            self.looping = true;
        }
        for (i, (s, v)) in self.loops.iter_mut().enumerate() {
            let rate = if i == SIREN { 0.8 } else { 0.4 };
            let d = want[i] - *v;
            *v += d.signum() * d.abs().min(dt * rate);
            set_sound_volume(s, (*v * self.master).max(0.0));
        }
        let _ = (TRAFFIC, WIND, RAIN);
    }

    pub fn stop(&mut self) {
        for (s, v) in &mut self.loops {
            stop_sound(s);
            *v = 0.0;
        }
        self.looping = false;
    }
}
