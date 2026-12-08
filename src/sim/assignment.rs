//! Assignments (the 3D game's scenarios, same JSON): the handler sends you
//! down with a directive. Kinds: score (points per act against the clock),
//! quota (enough of the target acts), targets (the armed gang), specimen
//! (a marked one, taken alive by the beam), rival (put it down). Some fail
//! on too much of an act (`fail_on`). Ranks by score; souls for the work.

use serde_json::Value;
use std::collections::BTreeMap;

const FILES: [(&str, &str); 9] = [
    ("harvest", include_str!("../../data/scenarios/harvest.json")),
    ("rampage", include_str!("../../data/scenarios/rampage.json")),
    ("terror", include_str!("../../data/scenarios/terror.json")),
    ("enforcers", include_str!("../../data/scenarios/enforcers.json")),
    ("specimen", include_str!("../../data/scenarios/specimen.json")),
    ("panic", include_str!("../../data/scenarios/panic.json")),
    ("response", include_str!("../../data/scenarios/response.json")),
    ("rival", include_str!("../../data/scenarios/rival.json")),
    ("takedown", include_str!("../../data/scenarios/takedown.json")),
];

#[derive(Clone, Debug)]
pub struct Def {
    pub id: String,
    pub v: Value,
}

impl Def {
    pub fn title(&self) -> String {
        self.v["title"].as_str().unwrap_or(&self.id).to_string()
    }
    pub fn brief(&self) -> String {
        self.v["brief"].as_str().unwrap_or("").to_string()
    }
    pub fn kind(&self) -> &str {
        self.v["kind"].as_str().unwrap_or("score")
    }
    pub fn order(&self) -> i64 {
        self.v["order"].as_i64().unwrap_or(99)
    }
    pub fn lines(&self, key: &str) -> Vec<String> {
        self.v[key].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
    }
    pub fn debrief(&self, how: &str) -> Vec<String> {
        let d = &self.v["debrief"];
        let pick = if d[how].is_array() { &d[how] } else if how == "won" { &d["over"] } else { &d["failed"] };
        pick.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
    }
    pub fn locked_until(&self) -> Option<String> {
        self.v["locked_until"].as_str().map(String::from)
    }
    pub fn sanctioned(&self) -> bool {
        self.v["sanctioned"].as_bool().unwrap_or(true)
    }
    pub fn time_s(&self) -> f32 {
        self.v["time_s"].as_f64().unwrap_or(180.0) as f32
    }
    /// Souls for finishing it (the 3D essence, a tenth).
    pub fn souls(&self) -> u32 {
        (self.v["essence"].as_f64().unwrap_or(100.0) / 10.0).round() as u32
    }
    pub fn heat_start(&self) -> u32 {
        self.v["heat_start"].as_f64().unwrap_or(0.0).round() as u32
    }
    pub fn count_label(&self) -> String {
        self.v["count_label"].as_str().unwrap_or("Done").to_string()
    }
}

pub fn all() -> Vec<Def> {
    let mut v: Vec<Def> = FILES.iter().map(|(id, s)| Def { id: id.to_string(), v: serde_json::from_str(s).expect("scenario json") }).collect();
    v.sort_by_key(|d| d.order());
    v
}

pub fn get(id: &str) -> Option<Def> {
    all().into_iter().find(|d| d.id == id)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Won,
    Failed,
    /// Time ran out on a score run: it simply ends.
    Over,
}

pub struct Run {
    pub def: Def,
    pub time_left: f32,
    pub score: i64,
    pub counts: BTreeMap<String, u32>,
    /// What the quota counts toward, and how many it needs.
    pub target: u32,
    /// Marked people (targets, the specimen).
    pub marked: Vec<u32>,
    pub outcome: Option<Outcome>,
    pub why: String,
}

impl Run {
    pub fn new(def: Def, seed: u64) -> Run {
        let lo = def.v["targets_min"].as_u64().unwrap_or(1) as u32;
        let hi = def.v["targets_max"].as_u64().unwrap_or(lo as u64) as u32;
        let target = lo + (seed % (hi - lo + 1) as u64) as u32;
        Run { time_left: def.time_s(), def, score: 0, counts: BTreeMap::new(), target, marked: Vec::new(), outcome: None, why: String::new() }
    }

    fn points(&self, act: &str) -> i64 {
        self.def.v["points"][act].as_i64().unwrap_or(0)
    }

    /// How far along: (done, needed) for quota/targets/specimen/rival.
    pub fn progress(&self) -> Option<(u32, u32)> {
        match self.def.kind() {
            "quota" => {
                let acts = self.def.v["target_acts"].as_array().cloned().unwrap_or_default();
                let n = acts.iter().filter_map(|a| a.as_str()).map(|a| self.counts.get(a).copied().unwrap_or(0)).sum();
                Some((n, self.target))
            }
            "targets" => Some((self.counts.get("guilty_kill").copied().unwrap_or(0), self.target)),
            "specimen" => Some((self.counts.get("specimen").copied().unwrap_or(0), 1)),
            "rival" => Some((self.counts.get("rival_defeated").copied().unwrap_or(0), 1)),
            _ => None,
        }
    }

    /// Something happened that the directive may care about.
    pub fn act(&mut self, act: &str) {
        if self.outcome.is_some() {
            return;
        }
        *self.counts.entry(act.to_string()).or_insert(0) += 1;
        self.score += self.points(act);
        // Too much of what it forbids.
        if let Some(max) = self.def.v["fail_on"][act].as_u64() {
            if self.counts[act] as u64 >= max {
                self.finish(Outcome::Failed, format!("TOO MANY: {}", act.replace('_', " ").to_uppercase()));
                return;
            }
        }
        if let Some((n, need)) = self.progress() {
            if n >= need {
                self.finish(Outcome::Won, String::new());
            }
        }
    }

    pub fn step(&mut self, dt: f32) {
        if self.outcome.is_some() {
            return;
        }
        self.time_left -= dt;
        if self.time_left <= 0.0 {
            self.time_left = 0.0;
            if self.def.kind() == "score" {
                self.finish(Outcome::Over, String::new());
            } else {
                self.finish(Outcome::Failed, "OUT OF TIME".into());
            }
        }
    }

    pub fn finish(&mut self, o: Outcome, why: String) {
        if self.outcome.is_some() {
            return;
        }
        if o == Outcome::Won {
            self.score += self.points("time_left_s") * self.time_left as i64;
        }
        self.outcome = Some(o);
        self.why = why;
    }

    pub fn rank(&self) -> String {
        if self.outcome == Some(Outcome::Failed) {
            return "F".into();
        }
        let ranks = &self.def.v["ranks"];
        for r in ["S", "A", "B", "C", "D"] {
            if let Some(min) = ranks[r].as_i64() {
                if self.score >= min {
                    return r.into();
                }
            }
        }
        "D".into()
    }

    /// Souls earned: all for a win or a finished score run, a little for a failure.
    pub fn souls(&self) -> u32 {
        match self.outcome {
            Some(Outcome::Won) | Some(Outcome::Over) => {
                let k = match self.rank().as_str() {
                    "S" => 1.5,
                    "A" => 1.25,
                    "B" => 1.0,
                    "C" => 0.8,
                    _ => 0.6,
                };
                (self.def.souls() as f32 * k).round() as u32
            }
            _ => self.def.souls() / 5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_assignment_loads_in_order() {
        let a = all();
        assert_eq!(a.len(), 9);
        assert_eq!(a[0].id, "harvest");
        assert!(a.iter().all(|d| !d.title().is_empty() && d.time_s() > 0.0));
    }

    #[test]
    fn a_quota_wins_and_fail_on_fails() {
        let mut r = Run::new(get("panic").unwrap(), 0);
        let need = r.target;
        for _ in 0..need {
            r.act("terrify");
        }
        assert_eq!(r.outcome, Some(Outcome::Won));
        assert!(r.score > 0 && r.rank() != "F");
        let mut r = Run::new(get("panic").unwrap(), 0);
        for _ in 0..8 {
            r.act("innocent_kill");
        }
        assert_eq!(r.outcome, Some(Outcome::Failed));
        assert_eq!(r.rank(), "F");
    }

    fn street() -> super::super::game::Game {
        let mut g = super::super::game::Game::new(2, 2400, 800);
        g.vehicles.traffic = 0;
        g.vehicles.cars.clear();
        g
    }

    #[test]
    fn the_beam_takes_the_marked_specimen() {
        use super::super::player::{Input, Player};
        let mut g = street();
        g.start_assignment(get("specimen").unwrap());
        let id = g.assignment.as_ref().unwrap().marked[0];
        let p = g.people.list.iter_mut().find(|p| p.id == id).unwrap();
        p.walk_speed = 0.0;
        let (x, y) = (p.x, p.y);
        // Stand beside them out in the open (not in a building over a basement).
        let open = |px: f32| !g.street.buildings.iter().any(|b| px > b.x0 as f32 - 8.0 && px < b.x1 as f32 + 8.0);
        let px = if open(x - 60.0) { x - 60.0 } else { x + 60.0 };
        g.player = Player::new(px, y);
        g.step(&Input { power: 3, ..Default::default() });
        for _ in 0..600 {
            let (cx, cy) = g.player.chest();
            g.step(&Input { punch: true, aim: (x - cx, y - 20.0 - cy), ..Default::default() });
            if g.assignment.as_ref().unwrap().outcome.is_some() {
                break;
            }
        }
        let a = g.assignment.as_ref().unwrap();
        assert_eq!(a.outcome, Some(Outcome::Won), "taken: {:?}", a.counts);
        assert!(g.specimens >= 1);
    }

    #[test]
    fn the_gang_fights_and_killing_them_all_wins() {
        use super::super::player::Input;
        let mut g = street();
        g.start_assignment(get("takedown").unwrap());
        let marked = g.assignment.as_ref().unwrap().marked.clone();
        assert!(marked.len() >= 5);
        // Walk up: they wake.
        let x = g.people.get(marked[0]).unwrap().x;
        g.player.x = x - 200.0;
        for _ in 0..30 {
            g.step(&Input::default());
        }
        assert!(g.gang_hostile, "they've seen you");
        for id in &marked {
            let p = g.people.list.iter_mut().find(|p| p.id == *id).unwrap();
            p.blamed = true;
            p.kill();
        }
        for _ in 0..5 {
            g.step(&Input::default());
        }
        assert_eq!(g.assignment.as_ref().unwrap().outcome, Some(Outcome::Won));
    }

    #[test]
    fn a_score_run_ends_with_the_clock() {
        let mut r = Run::new(get("rampage").unwrap(), 0);
        for _ in 0..40 {
            r.act("innocent_kill");
        }
        r.step(999.0);
        assert_eq!(r.outcome, Some(Outcome::Over));
        assert_eq!(r.score, 4000);
        assert_eq!(r.rank(), "B");
        assert!(r.souls() >= 16);
    }
}
