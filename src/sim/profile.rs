//! What carries between sessions: souls, corruption, the story so far,
//! skills, settings. A JSON file next to the game (`infringe_profile.json`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub volume: f32,
    pub shake: f32,
    pub fullscreen: bool,
    /// Every power open; the skill tree only upgrades (the owner's freedom).
    pub sandbox: bool,
    /// How dark night gets in the street (0.3..1).
    pub night: f32,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { volume: 0.8, shake: 1.0, fullscreen: false, sandbox: true, night: 0.75 }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Profile {
    pub version: u32,
    pub souls: u32,
    /// Souls spent on the skill tree.
    pub spent: u32,
    pub corruption: f32,
    pub kills: u32,
    pub innocents: u32,
    pub harvested: u32,
    pub spared: u32,
    pub specimens: u32,
    pub beats: Vec<String>,
    pub intro_seen: bool,
    pub skills: BTreeMap<String, u32>,
    /// Rival kinds absorbed and how many times beaten (tiers).
    pub absorbed: Vec<String>,
    pub rivals_beaten: BTreeMap<String, u32>,
    pub best: BTreeMap<String, u32>,
    pub settings: Settings,
    /// Days played (a new street each day).
    pub sessions: u32,
    /// The street's clock when you last left it (it runs on between visits).
    pub hour: Option<f32>,
    /// Lost peers' memories recovered (data/memories.json ids).
    pub memories: Vec<String>,
    /// The living the beam took, waiting in the lab.
    pub subjects: Vec<Subject>,
}

/// Someone in the lab: how they looked (the lab draws them on the slab).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Subject {
    pub skin: [u8; 3],
    pub hair: [u8; 3],
    pub top: [u8; 3],
    pub legs: [u8; 3],
    pub bald: bool,
}

pub fn path() -> std::path::PathBuf {
    let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| ".".into());
    dir.join("infringe_profile.json")
}

impl Profile {
    pub fn load() -> Profile {
        std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_else(|| Profile { version: 1, ..Default::default() })
    }

    pub fn save(&self) {
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path(), s);
        }
    }

    pub fn souls_left(&self) -> u32 {
        self.souls.saturating_sub(self.spent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_tolerates_missing_fields() {
        let mut p = Profile::default();
        p.souls = 7;
        p.beats.push("first_harvest".into());
        let s = serde_json::to_string(&p).unwrap();
        let q: Profile = serde_json::from_str(&s).unwrap();
        assert_eq!(q.souls, 7);
        let old: Profile = serde_json::from_str("{\"souls\": 3}").unwrap();
        assert_eq!(old.souls, 3);
        assert_eq!(old.settings.volume, 0.8);
    }
}
