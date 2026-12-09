//! Sound: embedded CC0 samples by event, plus a few synthesised (laser, sonic boom, QTE tones,
//! the reveal, rain, the siren). Distance-scaled, with a minimum gap per event.

use super::sfx_list::SFX;
use crate::rng::Rng;
use crate::sim::Cue;
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};
use macroquad::math::Vec2;
use std::collections::HashMap;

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
    pub muted: bool,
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

fn synth(kind: &str) -> Vec<f32> {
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
        for k in ["laser", "sonic", "qte", "good", "bad", "reveal", "absorb", "rain", "siren", "explosion"] {
            if let Ok(s) = load_sound_from_bytes(&wav(&synth(k))).await {
                synthd.insert(k, s);
            }
        }
        let rain = synthd.get("rain").cloned();
        let siren = synthd.get("siren").cloned();
        Audio { banks, synth: synthd, gaps: HashMap::new(), rng: Rng::new(42), volume: 0.8, rain, rain_on: false, siren, siren_on: false, traffic_on: false, muted: false }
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

    pub fn cue(&mut self, c: Cue, listener: Vec2) {
        let at = |p: Vec2| -> f32 { (1.0 - (p - listener).length() / 900.0).clamp(0.0, 1.0).powf(1.4) };
        match c {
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
    }
}
