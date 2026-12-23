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
    Skill { id: "chitin", name: "Chitin Weave", desc: "+15% health per tier.", tiers: 5 },
    Skill { id: "mass", name: "Dense Fibre", desc: "+11% power to every blow per tier.", tiers: 5 },
    Skill { id: "shell", name: "Carapace", desc: "Take 9% less damage per tier.", tiers: 5 },
    Skill { id: "mend", name: "Mending", desc: "Heal 35% faster out of combat per tier.", tiers: 3 },
    Skill { id: "stride", name: "Long Stride", desc: "Run, sprint and fly 7% faster per tier.", tiers: 3 },
    Skill { id: "coil", name: "Coiled", desc: "Wind up the smash 27% faster per tier.", tiers: 3 },
    Skill { id: "glut", name: "Glut", desc: "Harvesting heals 40% more per tier.", tiers: 3 },
    Skill { id: "resonance", name: "Resonance", desc: "Powers recharge 27% faster per tier.", tiers: 3 },
    Skill { id: "predator", name: "Predator", desc: "Biomass burns 13% slower per tier.", tiers: 3 },
    Skill { id: "grip", name: "Iron Grip", desc: "Throw people and cars 20% harder per tier.", tiers: 3 },
    Skill { id: "hide", name: "Bullet Hide", desc: "Bullets do 17% less to you per tier.", tiers: 3 },
    Skill { id: "reflex", name: "Reflex", desc: "Dash recharges 20% faster per tier.", tiers: 3 },
    Skill { id: "parasite", name: "Parasite", desc: "Once per descent, when you die, your mind jumps into the nearest human and the ship rebuilds you.", tiers: 1 },
];

/// What each tier of each power's upgrade adds (indexed like `RKind::POWERS`).
pub const POWER_UPS: [[&str; 3]; 9] = [
    ["Wider: the clap reaches 30 further, recharges 1s sooner.", "Concussion: every supe in reach is staggered, winding up or not.", "Thunder: 30 more reach, harder hits, heads burst further out."],
    ["Aftershock: the fault lines run further, hit harder.", "Fault: 25% more damage, recharges sooner.", "Epicentre: the longest, deepest lines."],
    ["Linger: Time Bend lasts a second longer.", "Second Hand: another second, recharges 2s sooner.", "Stopped Clock: six seconds of it."],
    ["Heat Sink: the Lance runs 30% longer before it overheats.", "Focus: reaches further, cuts tougher walls, burns hotter.", "White Light: cuts steel."],
    ["Mass: the well reaches wider and drops harder.", "Pull: wider again, recharges sooner.", "Collapse: the heaviest drop."],
    ["Conductor: one more jump per bolt.", "Live Wire: another jump, more damage.", "Sermon: a seventh jump, recharges in about 3s."],
    ["Swell: a longer, wider surge.", "Rip: more water, harder push.", "Tsunami: the street floods."],
    ["Lineage: a second longer untouchable.", "Succession: another second, recharges sooner.", "Absolute: six seconds."],
    ["Kindling: a longer cone.", "Censer: longer, recharges sooner.", "Auto-da-fé: the longest cone."],
];

pub fn power_cost(tier: u8) -> u32 {
    [120, 280, 520].get(tier as usize).copied().unwrap_or(520)
}

/// Infamy: what the world calls you, from all the souls you've ever earned.
pub const INFAMY: [(&str, u64); 10] = [
    ("VISITOR", 0),
    ("RUMOUR", 400),
    ("SIGHTING", 1000),
    ("INCIDENT", 2000),
    ("MENACE", 3600),
    ("ATROCITY", 6000),
    ("CATASTROPHE", 9600),
    ("APOCALYPSE", 14400),
    ("EXTINCTION EVENT", 20800),
    ("JUDGEMENT", 30000),
];

pub fn skill_cost(tier: u8) -> u32 {
    // Each tier costs more than the last: the first few are cheap, the top ones are a campaign.
    [60, 140, 260, 420, 650].get(tier as usize).copied().unwrap_or(650)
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
    /// Rebound keys, by action id (only those changed from the default).
    pub keys: BTreeMap<String, String>,
    /// Text size for menus, captions and the HUD (1.0, 1.15, 1.3).
    pub text: f32,
    /// Screen flashes (hits, blasts, low-vitae pulse).
    pub flashes: bool,
    /// Hold the button instead of mashing it in QTEs.
    pub qte_hold: bool,
    /// Windowed size, as an index into `WINDOW_SIZES`.
    pub window: u8,
    /// The content warning has been shown on this install.
    pub warned: bool,
}

/// Window sizes offered in Settings (the game itself always draws 640x360 and scales up).
pub const WINDOW_SIZES: [(i32, i32); 6] = [(1280, 720), (1600, 900), (1920, 1080), (2560, 1440), (1280, 800), (960, 540)];

impl Default for Settings {
    fn default() -> Self {
        Settings { shake: 1.0, volume: 0.8, fullscreen: false, difficulty: 1, music: 0.6, keys: BTreeMap::new(), text: 1.0, flashes: true, qte_hold: false, window: 0, warned: false }
    }
}

/// Number of save slots.
pub const SLOTS: u8 = 3;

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
    pub tips: u64,
    /// Challenges met, per directive (bits).
    pub challenges: BTreeMap<String, u8>,
    pub greeted: u32,
    /// Upgrade tier per power (by `RKind::id`).
    pub power_tiers: BTreeMap<String, u8>,
    /// Every soul ever earned (infamy).
    pub earned: u64,
    /// Cutscenes already played.
    pub seen: Vec<String>,
    /// Controls card shown on the first descent.
    pub controls_seen: bool,
    /// After the ending: "obey" or "turn".
    pub choice: Option<String>,
    /// The chosen path's last directive is done.
    pub epilogue_done: bool,
    /// Arena: the highest rematch tier beaten per supe (1-3), and the boss-rush board.
    pub arena: BTreeMap<String, u8>,
    pub rush_board: Vec<RushTime>,
    /// Achievements earned, by `achieve::ALL` id.
    pub achievements: Vec<String>,
    /// The daily descent: deepest floor reached on each date ("YYYY-MM-DD").
    pub daily: BTreeMap<String, u32>,
    /// The war for the county (`operations.rs`).
    pub war: super::operations::War,
    /// Calls the ship has taught you, and the (up to four) you take down: `support::Call` ids.
    pub calls: Vec<String>,
    pub loadout: Vec<String>,
    /// What each district remembers of you, by id; the strangers you've met and how you left it;
    /// who you met last; and the supe whose trophy you wear (`life.rs`).
    pub memory_town: BTreeMap<String, super::life::memory::TownMemory>,
    pub memory_people: BTreeMap<String, String>,
    pub memory_met: Vec<String>,
    pub memory_trophy: Option<String>,
    /// Which save slot this is (not saved in the file itself).
    #[serde(skip)]
    pub slot: u8,
}

/// One boss-rush finish: how many supes, how long, and when (descent number).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct RushTime {
    pub supes: u32,
    pub secs: f32,
    pub descent: u64,
}

impl Profile {
    /// Put a finished boss rush on the board (more supes first, then the faster time; ten kept).
    /// Returns its place (0 = best) if it made the board.
    pub fn post_rush(&mut self, t: RushTime) -> Option<usize> {
        self.rush_board.push(t.clone());
        self.rush_board.sort_by(|a, b| b.supes.cmp(&a.supes).then(a.secs.total_cmp(&b.secs)));
        self.rush_board.truncate(10);
        self.rush_board.iter().position(|x| *x == t)
    }

    pub fn tier(&self, id: &str) -> u8 {
        *self.skills.get(id).unwrap_or(&0)
    }

    /// Infamy level (0-9) and progress to the next (0-1).
    pub fn infamy(&self) -> (usize, f32) {
        let mut lv = 0;
        for (i, (_, n)) in INFAMY.iter().enumerate() {
            if self.earned >= *n {
                lv = i;
            }
        }
        let k = if lv + 1 < INFAMY.len() {
            let (a, b) = (INFAMY[lv].1, INFAMY[lv + 1].1);
            (self.earned - a) as f32 / (b - a) as f32
        } else {
            1.0
        };
        (lv, k)
    }

    pub fn power_tier(&self, k: RKind) -> u8 {
        *self.power_tiers.get(k.id()).unwrap_or(&0)
    }

    pub fn power_tiers(&self) -> [u8; 9] {
        let mut out = [0; 9];
        for (i, k) in RKind::POWERS.iter().enumerate() {
            out[i] = self.power_tier(*k);
        }
        out
    }

    /// Wipe all progress, keeping the settings.
    pub fn reset(&mut self) {
        let settings = self.settings.clone();
        *self = Profile { settings, slot: self.slot, ..Default::default() };
    }

    pub fn mods(&self) -> Mods {
        let t = |id: &str| self.tier(id) as f32;
        let inf = 1.0 + 0.03 * self.infamy().0 as f32;
        Mods {
            hp: (1.0 + 0.15 * t("chitin")) * inf,
            power: (1.0 + 0.11 * t("mass")) * inf,
            hunger: 1.0 - 0.13 * t("predator"),
            throw: 1.0 + 0.2 * t("grip"),
            bullet: 1.0 - 0.17 * t("hide"),
            reflex: 1.0 + 0.2 * t("reflex"),
            speed: 1.0 + 0.07 * t("stride"),
            regen: 1.0 + 0.35 * t("mend"),
            charge: 1.0 + 0.27 * t("coil"),
            harvest: 1.0 + 0.4 * t("glut"),
            armour: 1.0 / (1.0 - 0.09 * t("shell")),
            energy_regen: 1.0 + 0.27 * t("resonance"),
            parasite: t("parasite") > 0.0,
        }
    }

    pub fn has(&self, k: RKind) -> bool {
        self.absorbed.contains(&k)
    }

    /// Where saves, settings and crash reports live.
    pub fn data_dir() -> std::path::PathBuf {
        Self::dir()
    }

    fn dir() -> std::path::PathBuf {
        // An empty variable counts as unset, or saves would land wherever the game was started.
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
        let base = var("APPDATA").or_else(|| var("XDG_DATA_HOME")).or_else(|| var("HOME").map(|h| format!("{}/.local/share", h))).unwrap_or_else(|| ".".into());
        std::path::Path::new(&base).join("Infringe")
    }

    /// Slot 0 is the original `profile.json`, so older saves land in it.
    fn path_of(slot: u8) -> std::path::PathBuf {
        Self::dir().join(if slot == 0 { "profile.json".to_string() } else { format!("profile_{}.json", slot + 1) })
    }

    fn path(&self) -> std::path::PathBuf {
        Self::path_of(self.slot)
    }

    /// The slot last played.
    pub fn last_slot() -> u8 {
        std::fs::read_to_string(Self::dir().join("slot.txt")).ok().and_then(|s| s.trim().parse().ok()).filter(|s| *s < SLOTS).unwrap_or(0)
    }

    /// What's in a slot, if anything.
    pub fn peek(slot: u8) -> Option<Profile> {
        std::fs::read_to_string(Self::path_of(slot)).ok().and_then(|s| serde_json::from_str::<Profile>(&s).ok()).map(|mut p| {
            p.slot = slot;
            p
        })
    }

    pub fn load() -> Profile {
        Self::load_slot(Self::last_slot())
    }

    /// Load a slot (a fresh profile if it's empty) and remember it as the one in use.
    pub fn load_slot(slot: u8) -> Profile {
        let mut p = Self::peek(slot).unwrap_or_default();
        p.slot = slot;
        let _ = std::fs::create_dir_all(Self::dir());
        let _ = std::fs::write(Self::dir().join("slot.txt"), slot.to_string());
        p
    }

    pub fn save(&self) {
        let p = self.path();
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
