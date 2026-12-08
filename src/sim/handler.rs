//! J-RV7XBH, the handler: the harvesters' voice in your head. Lines come
//! from `data/handler.json` (the same lines as Project Infringe), picked by
//! trigger and by tone, which follows your corruption: corrupt (approving,
//! intimate), neutral, cold (you're straying), hostile (you defy them). It
//! never repeats one of its last dozen lines and each trigger has a cooldown.

use super::rng::Rng;
use serde_json::Value;

const LINES_JSON: &str = include_str!("../../data/handler.json");
const STORY_JSON: &str = include_str!("../../data/story.json");

pub struct Handler {
    data: Value,
    story: Value,
    recent: Vec<String>,
    cooldown: std::collections::HashMap<String, f32>,
    /// The line being said and how long it has been on.
    pub line: Option<(String, f32)>,
    queue: Vec<String>,
    pub said_first_kill: bool,
    rng: Rng,
    /// Story beats already told.
    pub beats: Vec<String>,
    pub mute: bool,
}

pub fn tone(corruption: f32) -> &'static str {
    if corruption > 35.0 {
        "corrupt"
    } else if corruption < -45.0 {
        "hostile"
    } else if corruption < -12.0 {
        "cold"
    } else {
        "neutral"
    }
}

/// How long a line stays up: by its length.
pub fn hold_s(line: &str) -> f32 {
    2.2 + line.len() as f32 * 0.055
}

impl Handler {
    pub fn new(seed: u64) -> Handler {
        Handler {
            data: serde_json::from_str(LINES_JSON).expect("handler.json"),
            story: serde_json::from_str(STORY_JSON).expect("story.json"),
            recent: Vec::new(),
            cooldown: Default::default(),
            line: None,
            queue: Vec::new(),
            said_first_kill: false,
            rng: Rng::new(seed ^ 0x4A2B),
            beats: Vec::new(),
            mute: false,
        }
    }

    pub fn intro(&self) -> Vec<String> {
        self.data["intro"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default()
    }

    /// Say lines in order (the intro, a story beat).
    pub fn tell(&mut self, lines: Vec<String>) {
        self.queue.extend(lines);
    }

    /// Something happened: maybe say something about it. `gap` is the
    /// trigger's cooldown in seconds, `chance` how often it bothers.
    pub fn react(&mut self, trigger: &str, corruption: f32, gap: f32, chance: f32) -> bool {
        if self.mute || self.cooldown.get(trigger).copied().unwrap_or(0.0) > 0.0 || !self.rng.chance(chance) {
            return false;
        }
        // Not over a line that's still being said.
        if self.line.as_ref().map(|(l, t)| *t < hold_s(l)).unwrap_or(false) || !self.queue.is_empty() {
            return false;
        }
        let t = tone(corruption);
        let lines = &self.data["lines"][trigger];
        let pool: Vec<&str> = lines[t]
            .as_array()
            .or_else(|| lines["neutral"].as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
            .unwrap_or_default();
        let fresh: Vec<&str> = pool.iter().copied().filter(|l| !self.recent.iter().any(|r| r == l)).collect();
        let pick = if fresh.is_empty() { pool.clone() } else { fresh };
        if pick.is_empty() {
            return false;
        }
        let l = pick[self.rng.below(pick.len() as u32) as usize].to_string();
        self.recent.push(l.clone());
        if self.recent.len() > 12 {
            self.recent.remove(0);
        }
        self.cooldown.insert(trigger.to_string(), gap);
        self.line = Some((l, 0.0));
        true
    }

    pub fn step(&mut self, dt: f32) {
        for v in self.cooldown.values_mut() {
            *v -= dt;
        }
        if let Some((l, t)) = self.line.as_mut() {
            *t += dt;
            if *t > hold_s(l) + 0.6 {
                self.line = None;
            }
        }
        if self.line.is_none() && !self.queue.is_empty() {
            let l = self.queue.remove(0);
            self.line = Some((l, 0.0));
        }
    }

    /// Skip what's being said (any key in the intro).
    pub fn skip(&mut self) {
        self.queue.clear();
        self.line = None;
    }

    pub fn busy(&self) -> bool {
        self.line.is_some() || !self.queue.is_empty()
    }

    /// The next untold story beat whose conditions hold, if any.
    pub fn next_beat(&self, harvested: u32, spared: u32, specimens: u32, stage: &str, absorbed: &[&str]) -> Option<(String, Vec<String>)> {
        for b in self.story["beats"].as_array()? {
            let id = b["id"].as_str()?.to_string();
            if self.beats.contains(&id) {
                continue;
            }
            let w = &b["when"];
            let ok = w["harvested"].as_u64().map(|n| harvested as u64 >= n).unwrap_or(true)
                && w["spared"].as_u64().map(|n| spared as u64 >= n).unwrap_or(true)
                && w["specimens"].as_u64().map(|n| specimens as u64 >= n).unwrap_or(true)
                && w["stage"].as_array().map(|a| a.iter().any(|s| s.as_str() == Some(stage))).unwrap_or(true)
                && w["absorbed"].as_array().map(|a| a.iter().all(|k| k.as_str().map(|k| absorbed.contains(&k)).unwrap_or(false))).unwrap_or(true);
            if ok {
                let lines = b["lines"].as_array()?.iter().filter_map(|v| v.as_str().map(String::from)).collect();
                return Some((id, lines));
            }
        }
        None
    }

    pub fn unlock_of(&self, beat: &str) -> Option<String> {
        self.story["beats"].as_array()?.iter().find(|b| b["id"].as_str() == Some(beat)).and_then(|b| b["unlock"].as_str().map(String::from))
    }
}

/// Corruption stage names (Project Infringe D18).
pub fn stage(corruption: f32) -> &'static str {
    match corruption {
        c if c >= 70.0 => "Destroyer",
        c if c >= 30.0 => "Ruthless",
        c if c > -30.0 => "Unaligned",
        c if c > -70.0 => "Guardian",
        _ => "Saviour",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_load_and_follow_tone_without_repeats() {
        let mut h = Handler::new(1);
        assert!(h.intro().len() >= 3);
        let mut said = Vec::new();
        for _ in 0..6 {
            h.line = None;
            h.cooldown.clear();
            assert!(h.react("innocent_kill", 80.0, 0.0, 1.0));
            said.push(h.line.clone().unwrap().0);
        }
        let uniq: std::collections::HashSet<_> = said.iter().collect();
        assert_eq!(uniq.len(), said.len(), "no repeats: {said:?}");
        // A cooldown holds the next.
        h.line = None;
        h.react("police_kill", 0.0, 10.0, 1.0);
        h.line = None;
        assert!(!h.react("police_kill", 0.0, 10.0, 1.0));
    }

    #[test]
    fn story_beats_come_in_order() {
        let h = Handler::new(1);
        assert!(h.next_beat(0, 0, 0, "Unaligned", &[]).is_none());
        let (id, lines) = h.next_beat(5, 0, 0, "Unaligned", &[]).unwrap();
        assert_eq!(id, "first_harvest");
        assert!(!lines.is_empty());
    }
}
