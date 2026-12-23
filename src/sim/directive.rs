//! Directives: what the handler sends you down for. Defined in `data/directives.json`.

use super::rival::RKind;
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Goal {
    Harvest { n: u32 },
    Kill { n: u32 },
    KillForces { n: u32 },
    Topple { n: u32 },
    Stars { n: u8 },
    Survive { stars: u8, secs: f32 },
    Absorb { kind: String },
    Convoy { n: u32 },
    Cars { n: u32 },
    /// Kill DECON hunters (netters, sonic troopers).
    Hunters { n: u32 },
    /// Break and gut Wardens.
    Wardens { n: u32 },
    /// Reach a style rank (0 D .. 6 SSS).
    Style { rank: u8 },
    /// Break and gut a named boss (Hale).
    Defeat { kind: String },
    /// Vent people into space (the Halo).
    Spaced { n: u32 },
    /// Beat every supe in the rush, one after another.
    Rush { n: u32 },
    /// The practice descent: finish its lessons.
    Learn { n: u32 },
    /// Anything a set piece counts: `what` is one of `setpiece::TALLIES`, counted from the start
    /// of the stage. `text` is what the HUD says.
    Do { what: String, n: f32, text: String },
    /// Get somewhere: a landmark by the start of its name, "end", "start", "roof" (the tallest
    /// roof), or "x:0.5" (that far along the road).
    Reach { to: String, text: String },
}

impl Goal {
    pub fn label(&self) -> String {
        match self {
            Goal::Harvest { n } => format!("Harvest {} (grab, E)", n),
            Goal::Kill { n } => format!("End {} lives", n),
            Goal::KillForces { n } => format!("Kill {} officers or soldiers", n),
            Goal::Topple { n } => format!("Bring down {} building{}", n, if *n == 1 { "" } else { "s" }),
            Goal::Stars { n } => format!("Reach {} stars", n),
            Goal::Survive { stars, secs } => format!("Hold {} stars for {:.0}s", stars, secs),
            Goal::Absorb { kind } => format!("Absorb {}", RKind::from_str(kind).map(|k| k.name()).unwrap_or("?")),
            Goal::Convoy { n } => format!("Destroy the DECON convoy ({})", n),
            Goal::Cars { n } => format!("Wreck {} vehicles", n),
            Goal::Hunters { n } => format!("Kill {} DECON hunters", n),
            Goal::Wardens { n } => format!("Gut {} Warden{}", n, if *n == 1 { "" } else { "s" }),
            Goal::Style { rank } => format!("Reach {} style", super::style::RANKS[(*rank as usize).min(6)].0),
            Goal::Defeat { kind } => format!("Gut {}", RKind::from_str(kind).map(|k| k.name()).unwrap_or("?")),
            Goal::Spaced { n } => format!("Vent {} into space", n),
            Goal::Rush { n } => format!("Beat all {} supes in a row", n),
            Goal::Learn { n } => format!("Finish the {} lessons", n),
            Goal::Do { text, .. } | Goal::Reach { text, .. } => text.clone(),
        }
    }
    pub fn target(&self) -> f32 {
        match self {
            Goal::Harvest { n } | Goal::Kill { n } | Goal::KillForces { n } | Goal::Topple { n } | Goal::Convoy { n } | Goal::Cars { n } | Goal::Hunters { n } | Goal::Wardens { n } | Goal::Spaced { n } | Goal::Rush { n } | Goal::Learn { n } => *n as f32,
            Goal::Style { rank } => *rank as f32,
            Goal::Stars { n } => *n as f32,
            Goal::Survive { secs, .. } => *secs,
            Goal::Absorb { .. } | Goal::Defeat { .. } | Goal::Reach { .. } => 1.0,
            Goal::Do { n, .. } => *n,
        }
    }
}

/// One part of a directive: what starts, what you're told, what you have to do before the next.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct StageDef {
    /// Shown as the objective, and as a banner when the stage starts.
    pub title: String,
    pub goals: Vec<Goal>,
    /// What happens as it starts: `name` or `name:arg`, one of `setpiece::ACTIONS`.
    #[serde(default)]
    pub enter: Vec<String>,
    /// Lines over comms as it starts: [speaker, text].
    #[serde(default)]
    pub say: Vec<(String, String)>,
    /// A cut to the set piece as it arrives, with its name card: [title, line].
    #[serde(default)]
    pub reveal: Option<(String, String)>,
    /// What's different while it lasts: "dark", "live", "fed" (the supe heals while masts
    /// stand), "shrug" (the supe can't be beaten below a third until something big hits him).
    #[serde(default)]
    pub rules: Vec<String>,
    /// Seconds to do it in; when they run out the stage starts again (`late` is said).
    #[serde(default)]
    pub limit: Option<f32>,
    #[serde(default)]
    pub late: Option<(String, String)>,
}

/// Rules a stage can set.
pub const STAGE_RULES: [&str; 4] = ["dark", "live", "fed", "shrug"];

#[derive(Deserialize, Clone, Debug)]
pub struct Directive {
    pub id: String,
    pub act: u8,
    pub title: String,
    pub district: String,
    pub hour: f32,
    pub brief: String,
    #[serde(default)]
    pub lines: Vec<String>,
    /// What has to be done, all at once. With `stages`, the current stage's goals.
    #[serde(default)]
    pub goals: Vec<Goal>,
    /// The parts, in order (empty for a flat directive).
    #[serde(default)]
    pub stages: Vec<StageDef>,
    #[serde(default)]
    pub rival: Option<String>,
    #[serde(default = "default_rival_at")]
    pub rival_at: f32,
    #[serde(default)]
    pub after: Option<String>,
    #[serde(default)]
    pub requires_absorbed: Vec<String>,
    pub souls: u32,
    #[serde(default)]
    pub done_lines: Vec<String>,
    #[serde(default)]
    pub memory: Option<String>,
    #[serde(default)]
    pub finale: bool,
    #[serde(default)]
    pub rain: f32,
    /// Which DECON hunters are out (0-3). Defaults by act.
    #[serde(default)]
    pub hunters: Option<u8>,
    /// A side job: optional, repeatable, for souls.
    #[serde(default)]
    pub side: bool,
    /// Start with this many stars already on you.
    #[serde(default)]
    pub start_stars: u8,
    /// A fight up the DEP Tower: guards on every floor, the boss (`rival`) waiting on the roof.
    #[serde(default)]
    pub tower: bool,
    /// Par time in seconds for the speed challenge (default from the goals).
    #[serde(default)]
    pub par: Option<f32>,
    /// Cutscene (by id, in `story.json`) played before the first descent.
    #[serde(default)]
    pub cut_in: Option<String>,
    /// Cutscene played after the first success.
    #[serde(default)]
    pub cut_out: Option<String>,
    /// An epilogue directive, open only after the ending to those who chose this path
    /// ("obey" or "turn"). Finishing it plays that path's ending.
    #[serde(default)]
    pub epilogue: Option<String>,
    /// A boss rush: these supes, one after another (the first comes at `rival_at`).
    #[serde(default)]
    pub rush: Vec<String>,
    /// Rival strength for rematches and rushes (1.0 = as in the story).
    #[serde(default)]
    pub escalate: Option<f32>,
    /// The practice descent: lessons on screen (`tutor::LESSONS`).
    #[serde(default)]
    pub tutorial: bool,
    /// The Peyle Post: its headline before, and after (what the debrief prints).
    #[serde(default)]
    pub paper: Vec<String>,
    /// The front page's photograph: which stage, and how many ticks in.
    #[serde(default)]
    pub photo: Option<(usize, u32)>,
    /// Story beats: lines that come over comms when something happens down there.
    #[serde(default)]
    pub beats: Vec<Beat>,
}

/// A line that comes over comms once, when its condition is first met during a directive.
/// `when` is one of: start, t:SECS, reveal, kills:N, forces:N, harvest:N, topple:N, cars:N,
/// stars:N, hunters:N, wardens:N, rival, broken, absorb, hurt, done.
#[derive(Deserialize, Clone, Debug)]
pub struct Beat {
    pub when: String,
    pub who: String,
    pub say: String,
}

/// Every condition a beat (or a chatter line) can wait on.
pub const BEAT_WHENS: [&str; 16] = ["start", "t", "reveal", "kills", "forces", "harvest", "topple", "cars", "stars", "hunters", "wardens", "rival", "broken", "absorb", "hurt", "done"];

/// Who can speak over comms (and so has a portrait).
pub const SPEAKERS: [&str; 15] = ["J-RV7XBH", "ROLO BANCROFT-FRY", "HALE", "MOTHER AGNES", "PARAGON", "BULWARK", "BLITZ", "LUMEN", "SAINT STATIC", "RIPTIDE", "PONTIFEX", "GRAVITAS", "SIR REGAL", "THE PRIME", "GARETH"];

impl Beat {
    /// The condition's name and its number (0 if it has none).
    pub fn parse(when: &str) -> (&str, f32) {
        match when.split_once(':') {
            Some((k, n)) => (k, n.trim().parse().unwrap_or(0.0)),
            None => (when, 0.0),
        }
    }
}

/// Optional challenges every directive carries: a par time, S style, and never below half vitae.
pub const CHALLENGES: usize = 3;

impl Directive {
    /// Par time in seconds.
    pub fn par(&self) -> f32 {
        self.par.unwrap_or(150.0 + 90.0 * self.stages.iter().map(|s| s.goals.len()).sum::<usize>().max(self.goals.len()) as f32 + if self.rival.is_some() { 120.0 } else { 0.0 } + if self.tower { 180.0 } else { 0.0 })
    }

    /// Every goal in every stage.
    pub fn all_goals(&self) -> Vec<&Goal> {
        if self.stages.is_empty() { self.goals.iter().collect() } else { self.stages.iter().flat_map(|s| s.goals.iter()).collect() }
    }

    pub fn challenge_labels(&self) -> [String; CHALLENGES] {
        let p = self.par() as i32;
        [format!("Finish under {}:{:02}", p / 60, p % 60), "Reach S style".into(), "Never fall below half vitae".into()]
    }

    /// Which challenges a finished run met (bits), from its time, best style rank and lowest vitae.
    pub fn challenges_met(&self, time: f32, best_style: usize, low_hp: f32) -> u8 {
        let mut b = 0;
        if time <= self.par() {
            b |= 1;
        }
        if best_style >= 4 {
            b |= 2;
        }
        if low_hp >= 0.5 {
            b |= 4;
        }
        b
    }

    pub fn hunter_level(&self) -> u8 {
        self.hunters.unwrap_or(match self.act {
            1 => 0,
            2 => 2,
            _ => 3,
        })
    }
}

fn default_rival_at() -> f32 {
    20.0
}

#[derive(Deserialize, Clone, Debug)]
pub struct Memory {
    pub id: String,
    pub title: String,
    pub text: Vec<String>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Story {
    pub intro: Vec<String>,
    pub greetings: Vec<String>,
    pub death: Vec<String>,
    pub recall: Vec<String>,
    pub memories: Vec<Memory>,
    pub ending: Vec<String>,
    pub news: Vec<(String, String)>,
    #[serde(default)]
    pub cutscenes: Vec<Cutscene>,
    /// The handler's offer after the ending.
    #[serde(default)]
    pub offer: Vec<String>,
    /// The two last endings, by path.
    #[serde(default)]
    pub endings: std::collections::BTreeMap<String, Vec<String>>,
    /// Comms chatter for descents without their own beats (side jobs, free roam, the Deep):
    /// by condition (as in `Beat::when`), lines as [speaker, text]. One per condition a descent.
    #[serde(default)]
    pub chatter: std::collections::BTreeMap<String, Vec<(String, String)>>,
    /// Act title cards: [title, line] for acts 1-3, then the epilogue.
    #[serde(default)]
    pub acts: Vec<(String, String)>,
}

/// A short scene between directives: a backdrop and lines, each with a speaker ("" narrates).
#[derive(Deserialize, Clone, Debug)]
pub struct Cutscene {
    pub id: String,
    pub backdrop: String,
    pub lines: Vec<(String, String)>,
}

pub fn directives() -> Vec<Directive> {
    serde_json::from_str(include_str!("../../data/directives.json")).expect("data/directives.json")
}

pub fn story() -> Story {
    serde_json::from_str(include_str!("../../data/story.json")).expect("data/story.json")
}

/// The chatter pool, parsed once.
pub fn chatter() -> &'static std::collections::BTreeMap<String, Vec<(String, String)>> {
    static C: std::sync::OnceLock<std::collections::BTreeMap<String, Vec<(String, String)>>> = std::sync::OnceLock::new();
    C.get_or_init(|| story().chatter)
}

/// Live progress on a directive.
#[derive(Clone, Debug)]
pub struct DirState {
    pub def: Directive,
    pub progress: Vec<f32>,
    pub done: bool,
    pub announced: bool,
    pub rival_spawned: bool,
    /// The next supe in a rush, and the pause before it drops.
    pub rush_i: usize,
    pub rush_wait: f32,
    pub convoy_spawned: bool,
    /// The stage you're on, how long it's lasted, and the counters' readings when it started.
    pub stage: usize,
    pub stage_t: f32,
    pub base: Vec<f32>,
    /// The pause before the next stage starts (seconds left), once this one is done.
    pub next: Option<f32>,
    /// Seconds with nothing left in the world that could finish the stage (it starts again).
    pub idle_t: f32,
}

impl DirState {
    pub fn new(def: Directive) -> DirState {
        let mut def = def;
        if let Some(s) = def.stages.first() {
            def.goals = s.goals.clone();
        }
        let n = def.goals.len();
        DirState { stage: 0, stage_t: 0.0, base: vec![0.0; n], next: None, idle_t: 0.0, def, progress: vec![0.0; n], done: false, announced: false, rival_spawned: false, convoy_spawned: false, rush_i: 0, rush_wait: 0.0 }
    }
}

/// Rematch tiers: name, rival strength, souls.
pub const ARENA_TIERS: [(&str, f32, u32); 3] = [("RETURN", 1.3, 60), ("HUNGRY", 1.7, 100), ("MERCILESS", 2.2, 160)];

/// Where each supe is fought again.
fn home(k: RKind) -> &'static str {
    match k {
        RKind::Paragon | RKind::Regal => "high",
        RKind::Bulwark => "docks",
        RKind::Blitz => "estate",
        RKind::Gravitas => "works",
        RKind::Riptide => "seafront",
        _ => "civic",
    }
}

fn arena(id: String, title: String, district: &str, brief: String, rush: Vec<RKind>, esc: f32, souls: u32) -> Directive {
    let n = rush.len() as u32;
    Directive {
        id,
        act: 0,
        title,
        district: district.into(),
        hour: 21.0,
        brief,
        lines: vec!["They grew it back. Take it again.".into()],
        goals: vec![Goal::Rush { n }],
        stages: Vec::new(),
        rival: None,
        rival_at: 3.0,
        after: None,
        requires_absorbed: Vec::new(),
        souls,
        done_lines: vec!["Done. Hold R to rise.".into()],
        memory: None,
        finale: false,
        rain: 0.0,
        hunters: Some(0),
        side: true,
        start_stars: 0,
        tower: false,
        par: None,
        cut_in: None,
        cut_out: None,
        epilogue: None,
        rush: rush.iter().map(|k| k.id().to_string()).collect(),
        escalate: Some(esc),
        tutorial: false,
        paper: Vec::new(),
        photo: None,
        beats: Vec::new(),
    }
}

/// A rematch with one supe you have already taken, at tier 0-2.
pub fn rematch(k: RKind, tier: usize) -> Directive {
    let (name, esc, souls) = ARENA_TIERS[tier.min(2)];
    arena(
        format!("arena_{}_{}", k.id(), tier.min(2)),
        format!("REMATCH: {} ({})", k.name(), name),
        home(k),
        format!("DECON cloned {} from what you left. Stronger this time.", k.name()),
        vec![k],
        esc,
        souls,
    )
}

/// Every supe you have taken, back to back, all at rematch strength. Timed for the leaderboard.
pub fn boss_rush(ks: &[RKind]) -> Directive {
    arena("arena_rush".into(), "BOSS RUSH".into(), "civic", format!("{} supes, one after another. The clock is running.", ks.len()), ks.to_vec(), 1.3, 40 * ks.len() as u32)
}
