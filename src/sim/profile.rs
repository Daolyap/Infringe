//! What persists between descents: souls, the skill tree, absorbed powers, directives done,
//! story beats and memories seen, settings.

use super::player::Mods;
use super::rival::RKind;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub struct Skill {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub tiers: u8,
}

pub const SKILLS: &[Skill] = &[
    Skill { id: "chitin", name: "Chitin Weave", desc: "+25% health per tier.", tiers: 3 },
    Skill { id: "mass", name: "Dense Fibre", desc: "+18% power to every blow per tier.", tiers: 3 },
    Skill { id: "shell", name: "Carapace", desc: "Take 15% less damage per tier.", tiers: 3 },
    Skill { id: "mend", name: "Mending", desc: "Heal 50% faster out of combat per tier.", tiers: 2 },
    Skill { id: "stride", name: "Long Stride", desc: "Run, sprint and fly 10% faster per tier.", tiers: 2 },
    Skill { id: "coil", name: "Coiled", desc: "Wind up the smash 40% faster per tier.", tiers: 2 },
    Skill { id: "glut", name: "Glut", desc: "Harvesting heals 60% more per tier.", tiers: 2 },
    Skill { id: "resonance", name: "Resonance", desc: "Powers recharge 40% faster per tier.", tiers: 2 },
    Skill { id: "parasite", name: "Parasite", desc: "Once per descent, when you die, your mind jumps into the nearest human and the ship rebuilds you.", tiers: 1 },
];

pub fn skill_cost(tier: u8) -> u32 {
    match tier {
        0 => 25,
        1 => 60,
        _ => 120,
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub shake: f32,
    pub volume: f32,
    pub fullscreen: bool,
    /// 0 Easy, 1 Normal, 2 Hard, 3 Brutal.
    pub difficulty: u8,
    pub music: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { shake: 1.0, volume: 0.8, fullscreen: false, difficulty: 1, music: 0.6 }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Totals {
    pub kills: u64,
    pub harvested: u64,
    pub toppled: u64,
    pub deaths: u64,
    pub descents: u64,
    pub cells: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Profile {
    pub souls: u32,
    pub skills: BTreeMap<String, u8>,
    pub absorbed: Vec<RKind>,
    pub done: BTreeMap<String, String>,
    pub memories: Vec<String>,
    pub totals: Totals,
    pub settings: Settings,
    pub seen_intro: bool,
    pub ended: bool,
    /// The Deep: deepest floor reached, and runs made.
    pub best_depth: u32,
    pub deep_runs: u32,
    /// First-time tips already shown.
    pub tips: u32,
    /// Challenges met, per directive (bits).
    pub challenges: BTreeMap<String, u8>,
    pub greeted: u32,
}

impl Profile {
    pub fn tier(&self, id: &str) -> u8 {
        *self.skills.get(id).unwrap_or(&0)
    }

    pub fn mods(&self) -> Mods {
        let t = |id: &str| self.tier(id) as f32;
        Mods {
            hp: 1.0 + 0.25 * t("chitin"),
            power: 1.0 + 0.18 * t("mass"),
            speed: 1.0 + 0.10 * t("stride"),
            regen: 1.0 + 0.5 * t("mend"),
            charge: 1.0 + 0.4 * t("coil"),
            harvest: 1.0 + 0.6 * t("glut"),
            armour: 1.0 / (1.0 - 0.15 * t("shell")),
            energy_regen: 1.0 + 0.4 * t("resonance"),
            parasite: t("parasite") > 0.0,
        }
    }

    pub fn has(&self, k: RKind) -> bool {
        self.absorbed.contains(&k)
    }

    fn path() -> std::path::PathBuf {
        let base = std::env::var("APPDATA").or_else(|_| std::env::var("XDG_DATA_HOME")).or_else(|_| std::env::var("HOME").map(|h| format!("{}/.local/share", h))).unwrap_or_else(|_| ".".into());
        std::path::Path::new(&base).join("Infringe").join("profile.json")
    }

    pub fn load() -> Profile {
        let p = Self::path();
        std::fs::read_to_string(&p).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        let p = Self::path();
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let tmp = p.with_extension("tmp");
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(&tmp, &p);
            }
        }
    }
}
