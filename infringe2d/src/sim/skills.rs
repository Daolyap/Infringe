//! The skill tree (the 3D game's augments, ported): souls buy levels in
//! six branches. Some nodes open a power; the rest scale numbers. With
//! Sandbox on (the default: the owner wanted freedom) every power is open
//! and the tree only upgrades. Costs are in souls (a harvest is one).

use std::collections::BTreeMap;

pub struct Node {
    pub id: &'static str,
    pub branch: &'static str,
    pub title: &'static str,
    pub text: &'static str,
    pub costs: &'static [u32],
    pub requires: &'static [&'static str],
    /// A power this opens (its number key), if any; 11 = time bend.
    pub unlock: Option<u8>,
}

pub const BRANCHES: [&str; 6] = ["BODY", "STRENGTH", "MIND", "ELEMENTS", "PLAGUE", "FLIGHT & TIME"];

pub const NODES: &[Node] = &[
    Node { id: "frame", branch: "BODY", title: "Dense Frame", text: "More vitae.", costs: &[15, 32, 60], requires: &[], unlock: None },
    Node { id: "hunger", branch: "BODY", title: "Hunger", text: "Heal faster, sooner.", costs: &[12, 26, 48], requires: &["frame"], unlock: None },
    Node { id: "reflex", branch: "BODY", title: "Reflex", text: "Longer dodges, sooner again.", costs: &[20, 42], requires: &["hunger"], unlock: None },
    Node { id: "hands", branch: "STRENGTH", title: "Heavier Hands", text: "Harder punches, harder throws.", costs: &[18, 38, 70], requires: &[], unlock: None },
    Node { id: "quake", branch: "STRENGTH", title: "Quake", text: "Wider slams; takedowns hit harder.", costs: &[26, 52], requires: &["hands"], unlock: None },
    Node { id: "harvester", branch: "STRENGTH", title: "Harvester", text: "An extra soul from every harvest.", costs: &[30, 60], requires: &["quake"], unlock: None },
    Node { id: "grasp", branch: "MIND", title: "Wider Grasp", text: "Telekinesis reaches further and flings harder.", costs: &[18, 38, 70], requires: &[], unlock: None },
    Node { id: "mind", branch: "MIND", title: "Dominion", text: "Unlock THRALL (8): turn one of them on their own.", costs: &[35], requires: &["grasp"], unlock: Some(8) },
    Node { id: "legion", branch: "MIND", title: "Legion", text: "Thralls stay yours longer.", costs: &[30, 60], requires: &["mind"], unlock: None },
    Node { id: "laser", branch: "ELEMENTS", title: "Heat Vision", text: "Unlock HEAT VISION (4).", costs: &[20], requires: &[], unlock: Some(4) },
    Node { id: "frost", branch: "ELEMENTS", title: "Frost", text: "Unlock FROST (5): freeze them solid, then shatter them.", costs: &[28], requires: &["laser"], unlock: Some(5) },
    Node { id: "lightning", branch: "ELEMENTS", title: "Chain Lightning", text: "Unlock LIGHTNING (6).", costs: &[32], requires: &["frost"], unlock: Some(6) },
    Node { id: "fire", branch: "ELEMENTS", title: "Pyre", text: "Unlock PYRE (7): set them running.", costs: &[36], requires: &["lightning"], unlock: Some(7) },
    Node { id: "focus", branch: "ELEMENTS", title: "Focus", text: "Every power spends its charge slower.", costs: &[26, 52, 90], requires: &["laser"], unlock: None },
    Node { id: "radiation", branch: "PLAGUE", title: "Fallout", text: "Unlock RADIANCE (9): a dose they don't walk off.", costs: &[30], requires: &[], unlock: Some(9) },
    Node { id: "poison", branch: "PLAGUE", title: "Miasma", text: "Unlock MIASMA (0): clouds that linger.", costs: &[30], requires: &["radiation"], unlock: Some(10) },
    Node { id: "virulence", branch: "PLAGUE", title: "Virulence", text: "Stronger doses.", costs: &[28, 56], requires: &["poison"], unlock: None },
    Node { id: "burn", branch: "FLIGHT & TIME", title: "Burn Rate", text: "Faster flight, harder rams.", costs: &[16, 34, 64], requires: &[], unlock: None },
    Node { id: "time", branch: "FLIGHT & TIME", title: "Stillness", text: "Unlock TIME BEND (T): the world slows, you don't.", costs: &[40], requires: &["burn"], unlock: Some(11) },
    Node { id: "eternity", branch: "FLIGHT & TIME", title: "Eternity", text: "Bend time longer.", costs: &[32, 64], requires: &["time"], unlock: None },
];

/// Strength, telekinesis and the beam come with you.
pub const INNATE: [u8; 3] = [1, 2, 3];

/// What the tree does to the numbers (1.0 = untouched).
#[derive(Clone, Debug)]
pub struct Mods {
    pub health: f32,
    pub regen: f32,
    pub dodge: f32,
    pub punch: f32,
    pub throw: f32,
    pub slam: f32,
    pub harvest_extra: u32,
    pub tk: f32,
    pub thrall: f32,
    /// Power charge spent per second (lower is better).
    pub drain: f32,
    pub dose: f32,
    pub fly: f32,
    pub bend: f32,
}

impl Default for Mods {
    fn default() -> Mods {
        Mods { health: 1.0, regen: 1.0, dodge: 1.0, punch: 1.0, throw: 1.0, slam: 1.0, harvest_extra: 0, tk: 1.0, thrall: 1.0, drain: 1.0, dose: 1.0, fly: 1.0, bend: 1.0 }
    }
}

pub fn node(id: &str) -> Option<&'static Node> {
    NODES.iter().find(|n| n.id == id)
}

pub fn level(levels: &BTreeMap<String, u32>, id: &str) -> u32 {
    levels.get(id).copied().unwrap_or(0)
}

/// The cost of the next level, or None at the top.
pub fn next_cost(levels: &BTreeMap<String, u32>, id: &str) -> Option<u32> {
    let n = node(id)?;
    n.costs.get(level(levels, id) as usize).copied()
}

pub fn available(levels: &BTreeMap<String, u32>, id: &str) -> bool {
    node(id).map(|n| n.requires.iter().all(|r| level(levels, r) > 0)).unwrap_or(false) && next_cost(levels, id).is_some()
}

/// Buy the next level if you can afford it; returns the souls spent.
pub fn buy(levels: &mut BTreeMap<String, u32>, id: &str, souls_left: u32) -> Option<u32> {
    let c = next_cost(levels, id)?;
    if !available(levels, id) || c > souls_left {
        return None;
    }
    *levels.entry(id.to_string()).or_insert(0) += 1;
    Some(c)
}

/// Which powers are open (index 0 = key 1 .. index 9 = key 0) and time bend.
pub fn open_powers(levels: &BTreeMap<String, u32>, sandbox: bool) -> ([bool; 10], bool) {
    if sandbox {
        return ([true; 10], true);
    }
    let mut open = [false; 10];
    for k in INNATE {
        open[k as usize - 1] = true;
    }
    let mut bend = false;
    for n in NODES {
        if let Some(u) = n.unlock {
            if level(levels, n.id) > 0 {
                if u == 11 {
                    bend = true;
                } else {
                    open[u as usize - 1] = true;
                }
            }
        }
    }
    (open, bend)
}

pub fn mods(levels: &BTreeMap<String, u32>) -> Mods {
    let l = |id: &str| level(levels, id) as f32;
    Mods {
        health: 1.0 + 0.25 * l("frame"),
        regen: 1.0 + 0.4 * l("hunger"),
        dodge: 1.0 + 0.3 * l("reflex"),
        punch: 1.0 + 0.22 * l("hands"),
        throw: 1.0 + 0.1 * l("hands"),
        slam: 1.0 + 0.3 * l("quake"),
        harvest_extra: level(levels, "harvester"),
        tk: 1.0 + 0.15 * l("grasp"),
        thrall: 1.0 + 0.3 * l("legion"),
        drain: 1.0 / (1.0 + 0.2 * l("focus")),
        dose: 1.0 + 0.3 * l("virulence"),
        fly: 1.0 + 0.1 * l("burn"),
        bend: 1.0 / (1.0 + 0.35 * l("eternity")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buying_follows_requirements_and_costs() {
        let mut lv = BTreeMap::new();
        assert!(buy(&mut lv, "hunger", 999).is_none(), "needs Dense Frame first");
        assert_eq!(buy(&mut lv, "frame", 999), Some(15));
        assert!(buy(&mut lv, "frame", 10).is_none(), "can't afford level 2");
        assert_eq!(buy(&mut lv, "hunger", 999), Some(12));
        let m = mods(&lv);
        assert!(m.health > 1.2 && m.regen > 1.3);
        let (open, bend) = open_powers(&lv, false);
        assert!(open[0] && open[1] && open[2] && !open[3] && !bend);
        buy(&mut lv, "laser", 999);
        assert!(open_powers(&lv, false).0[3], "heat vision open");
        assert!(open_powers(&BTreeMap::new(), true).0.iter().all(|o| *o), "sandbox opens all");
    }
}
