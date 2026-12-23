//! One descent: the street, you, its people, the response, the supes, and the feedback that makes
//! each blow land (hitstop, trauma, slow motion), all in one fixed step.

use super::body::*;
use super::directive::*;
use super::gen::{self, District, Town};
use super::heat::Heat;
use super::mat::*;
use super::people::*;
use super::player::*;
use super::rival::*;
use super::style::Style;
use super::vehicles::*;
use super::world::*;
use super::Cue;
use crate::rng::Rng;
use crate::DT;
use macroquad::math::{vec2, Vec2};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ProjK {
    Bullet { dmg: f32 },
    Rocket,
    Bolt,
    /// A hunter's net: pins you.
    Net,
    /// A sonic pulse: knocks you down out of the air, strips a disguise.
    Pulse,
    /// A jet's bomb: falls, then a big blast.
    Bomb,
    /// DECON's flashbang: arcs, bounces, and goes off on its fuse.
    Flash,
    /// A lamp post thrown like a spear: runs people through, carries them on, and sticks in a
    /// wall. `id` marks who's on it (`Person::skewer`).
    Pole { id: u32 },
    /// A round from your stolen gun.
    Shot { dmg: f32 },
}

/// A gun lying in the street.
#[derive(Clone, Copy, Debug)]
pub struct Pickup {
    pub pos: Vec2,
    pub vel: Vec2,
    pub weapon: Weapon,
    pub ammo: i32,
}

/// A clip of you, posted by someone in the street.
#[derive(Clone, Debug)]
pub struct Post {
    pub handle: String,
    pub caption: String,
    pub views: f32,
    /// Views a second now (it climbs, then fades).
    pub rate: f32,
    /// Seconds since it went up.
    pub t: f32,
}

const HANDLES: [&str; 12] = ["@dazza_77", "@peyle.mum", "@notting_hell_kev", "@gorsefield.lad", "@crunchy_seb", "@sk8r_tess", "@big_shaz", "@vape_god_peyle", "@dave.the.van", "@tilly_loves_ducks", "@realpeylegossip", "@nan_of_the_year"];
const CAPTIONS: [&str; 12] = [
    "this is NOT a costume",
    "is this real?? #Peyleofshire",
    "my road rn",
    "police doing NOTHING as usual",
    "it looked at me. it LOOKED at me",
    "DEP where are you",
    "not a gas leak then",
    "someone tell the council",
    "i'm shaking. full video",
    "nobody is going to believe me",
    "the church lot were right",
    "can't stop watching this",
];

/// How the ship comes for you when you recall.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Exfil {
    /// Nobody's looking: a fly-by, a grab, gone. People look up after it.
    Quiet,
    /// Some heat: the guns clear the street, then the grab.
    Guns,
    /// A supe on you: it goes for the last blow and the ship takes you out from under it.
    Bell,
    /// Everything's after you: it shoots the aircraft down, comes in hot and only just gets out.
    Hot,
}

impl Exfil {
    /// (arrived, grab, away, gone), in seconds of world time from the call.
    pub fn beats(self) -> (f32, f32, f32, f32) {
        match self {
            Exfil::Quiet => (1.4, 1.45, 1.8, 3.0),
            Exfil::Guns => (1.5, 2.7, 3.05, 4.3),
            Exfil::Bell => (1.0, 2.1, 2.3, 3.6),
            Exfil::Hot => (1.8, 3.1, 3.35, 4.8),
        }
    }
}

/// The ship, called down.
#[derive(Clone, Copy, Debug)]
pub struct Extract {
    pub kind: Exfil,
    pub t: f32,
    /// The ship's centre, and its velocity (for its tilt).
    pub pos: Vec2,
    pub vel: Vec2,
    /// The side it comes in from.
    pub side: f32,
    pub grabbed: bool,
    /// How far up the beam you are (0-1); at 1 you're aboard.
    pub lift: f32,
    /// Where you were taken from.
    pub at: Vec2,
    pub fire_t: f32,
    /// Taking fire: a flash on the hull; `smoke` once it's been hit hard.
    pub hit: f32,
    pub smoke: bool,
    pub rival: Option<usize>,
    /// Whether the onlookers have said anything yet.
    pub said: u8,
}

/// Finishing a broken supe: hold it, a flurry of blows, a close-up, the wind-up, the last blow.
#[derive(Clone, Copy, Debug)]
pub struct Finisher {
    pub ri: usize,
    pub t: f32,
    pub hits: u8,
    /// When the next blow of the flurry lands, and the gap after it (it shrinks).
    pub next: f32,
    pub gap: f32,
    /// Which side of you the supe is on.
    pub side: f32,
}

/// The finisher's beats (seconds from the grab).
pub const FIN_FLURRY: f32 = 0.35;
pub const FIN_CLOSE: f32 = 1.75;
pub const FIN_WIND: f32 = 2.35;
pub const FIN_BLOW: f32 = 2.8;

#[derive(Clone, Copy, Debug)]
pub struct Proj {
    pub pos: Vec2,
    pub vel: Vec2,
    pub kind: ProjK,
    pub life: f32,
}

#[derive(Clone, Debug)]
pub enum Fx {
    Ring { at: Vec2, r: f32, max: f32, t: f32, col: u32 },
    Text { at: Vec2, s: String, t: f32, col: u32 },
    Flash { at: Vec2, r: f32, t: f32 },
    Tracer { a: Vec2, b: Vec2, t: f32, col: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BeamOwner {
    Rival(usize),
    Player,
}

#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub from: Vec2,
    pub ang: f32,
    pub a1: f32,
    pub t: f32,
    pub dur: f32,
    pub owner: BeamOwner,
    pub dodged: bool,
    pub hit_player: bool,
    pub end: Vec2,
}

#[derive(Clone, Copy, Debug)]
pub struct Wave {
    pub x: f32,
    pub y: f32,
    pub dir: f32,
    pub t: f32,
    pub life: f32,
    /// 0 quake, 1 undertow.
    pub kind: u8,
}

/// A gravity well (Gravitas's power): lifts, then drops.
#[derive(Clone, Copy, Debug)]
pub struct Well {
    pub at: Vec2,
    pub t: f32,
    pub r: f32,
    pub k: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Recall,
    Death,
}

#[derive(Clone, Debug, Default)]
pub struct RunStats {
    pub civ_kills: u32,
    pub force_kills: u32,
    pub harvested: u32,
    pub toppled: u32,
    pub cars: u32,
    pub absorbed: Vec<RKind>,
    /// Bosses broken and gutted (Wardens are counted in `wardens`).
    pub defeated: Vec<RKind>,
    pub souls: u32,
    pub time: f32,
    pub best_combo: u32,
    pub best_style: usize,
    pub wardens: u32,
    pub hunters: u32,
    pub style_points: f32,
    pub convoy: u32,
    pub relic: bool,
    /// People you vented into space.
    pub spaced: u32,
    /// Views of the clips of you posted this descent.
    pub views: f32,
    pub posts: u32,
}

/// A hole through the Halo's hull, venting the deck. `out` points into space.
#[derive(Clone, Copy, Debug)]
pub struct Breach {
    pub at: Vec2,
    pub out: Vec2,
    pub t: f32,
}

impl Breach {
    /// How hard it pulls: full for five seconds, then the deck runs out of air.
    pub fn k(&self) -> f32 {
        if self.t < 5.0 {
            1.0
        } else {
            (1.0 - (self.t - 5.0) / 7.0).max(0.0)
        }
    }
}

impl RunStats {
    pub fn score(&self, cells: u64, max_stars: u8) -> u32 {
        self.civ_kills * 10 + self.force_kills * 30 + self.harvested * 40 + self.toppled * 500 + self.cars * 60 + (cells / 80) as u32 + self.absorbed.len() as u32 * 2500 + max_stars as u32 * 350 + self.best_combo * 40 + self.style_points as u32
    }
}

/// Souls for one kill, the `kills`-th of the descent, at style `rank` (0 D .. 6 SSS). People are
/// fed on, not counted: a civilian is worth nothing by itself, an armed one a little, style a
/// little more, and the more you've killed this descent the less each one pays.
pub fn kill_souls(kills: u32, rank: usize, armed: bool) -> f32 {
    let base = if armed { 0.5 } else { 0.0 } + [0.0, 0.0, 0.25, 0.4, 0.6, 0.8, 1.0][rank.min(6)];
    let k = if kills > 150 { 0.25 } else if kills > 60 { 0.5 } else { 1.0 };
    base * k
}

pub fn rank(score: u32) -> &'static str {
    match score {
        s if s >= 9000 => "S",
        s if s >= 5000 => "A",
        s if s >= 2500 => "B",
        s if s >= 1000 => "C",
        _ => "D",
    }
}

#[derive(Clone, Debug)]
pub struct Line {
    pub who: String,
    pub text: String,
    /// Seconds left on screen, and seconds it has been up (for the typing).
    pub t: f32,
    pub age: f32,
}

pub struct GameCfg {
    pub seed: u64,
    pub width: i32,
    pub district: District,
    pub hour: f32,
    pub directive: Option<Directive>,
    pub mods: Mods,
    pub powers: Vec<RKind>,
    pub disguised: bool,
    pub events: bool,
    /// 0 Easy, 1 Normal, 2 Hard, 3 Brutal.
    pub difficulty: u8,
    /// Which DECON hunters are in the field: 0 none, 1 netters, 2 + sonic troopers, 3 + Wardens.
    pub hunters: u8,
    /// First-time tips already shown (bits of `Tip`).
    pub tips: u64,
    /// Rule-changing mutations (the Deep).
    pub rules: Rules,
    /// Upgrade tier of each power (indexed by `RKind::slot`).
    pub power_tiers: [u8; 9],
    /// Sandbox: the toys are out, with these supes to drop.
    pub sandbox: Option<Vec<RKind>>,
    /// Start a staged directive at this stage (a checkpoint, after dying on it).
    pub stage: usize,
    /// What the night is like (`conditions.rs`).
    pub conditions: Vec<super::conditions::Kind>,
    /// What the ship will send if you signal for it (`support.rs`).
    pub support: Vec<super::support::Call>,
    /// The trophy you're wearing, and what the place and its people remember (`life.rs`).
    pub life: super::life::LifeCfg,
}

/// Mutations that change the rules rather than the numbers.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rules {
    /// Your kills burst.
    pub volatile: bool,
    /// Nets slide off you.
    pub slick: bool,
    /// Every kill feeds and heals you a little.
    pub leech: bool,
    /// Style falls half as fast, and hits don't knock it down.
    pub showman: bool,
    /// Powers cost vitae when force runs dry.
    pub blood_price: bool,
}

/// First-time tips (bit numbers).
pub mod tip {
    pub const STARVING: u32 = 0;
    pub const NETTED: u32 = 1;
    pub const PULSE: u32 = 2;
    pub const WARDEN: u32 = 3;
    pub const STYLE: u32 = 4;
    pub const STALE: u32 = 5;
    pub const COUNTER: u32 = 6;
    pub const HUNTERS: u32 = 7;
    pub const GORGED: u32 = 8;
    pub const CLOTHES: u32 = 9;
    pub const BOOM: u32 = 10;
    pub const SURRENDER: u32 = 11;
    pub const FLASH: u32 = 12;
    pub const FEED: u32 = 13;
    pub const DRIVE: u32 = 32;
    pub const TROPHY: u32 = 33;
    // 28 and 29: the Underground and the prison.
    pub const STAIRS: u32 = 18;
    pub const LOCKS: u32 = 19;
}

impl Default for GameCfg {
    fn default() -> Self {
        GameCfg { seed: 7, width: 7680, district: District::High, hour: 17.5, directive: None, mods: Mods::default(), powers: Vec::new(), disguised: true, events: true, difficulty: 1, hunters: 0, tips: 0, rules: Rules::default(), power_tiers: [0; 9], sandbox: None, stage: 0, conditions: Vec::new(), support: Vec::new(), life: Default::default() }
    }
}

/// (damage you take, hunger, unit numbers, supe strength) by difficulty.
pub fn difficulty_k(d: u8) -> (f32, f32, f32, f32) {
    match d {
        0 => (0.6, 0.6, 0.7, 0.75),
        1 => (1.0, 1.0, 1.0, 1.0),
        2 => (1.4, 1.25, 1.3, 1.25),
        _ => (1.85, 1.5, 1.6, 1.5),
    }
}

pub const DIFFICULTY: [&str; 4] = ["Easy", "Normal", "Hard", "Brutal"];

pub struct Game {
    pub world: World,
    pub people: People,
    pub player: Player,
    pub vehicles: Vehicles,
    pub rivals: Vec<Rival>,
    pub heat: Heat,
    pub proj: Vec<Proj>,
    pub fx: Vec<Fx>,
    pub beams: Vec<Beam>,
    pub waves: Vec<Wave>,
    pub cues: Vec<Cue>,
    pub rng: Rng,
    pub tick: u64,
    pub hour: f32,
    pub rain: f32,
    pub district: District,
    pub lamps: Vec<Vec2>,
    pub landmarks: Vec<(f32, String)>,
    pub road: (f32, f32),
    pub qte: Option<Qte>,
    pub slowmo: f32,
    pub slow_k: f32,
    pub hitstop: f32,
    /// Impact frame: seconds left, and where the blow landed.
    pub impact: f32,
    pub impact_at: Vec2,
    pub trauma: f32,
    pub flash: f32,
    pub zoom: f32,
    /// The camera thrown the way a blow went (pixels). Springs back in about a tenth of a second.
    pub kick: Vec2,
    pub stats: RunStats,
    pub dir: Option<DirState>,
    pub lines: Vec<Line>,
    pub banner: Option<(String, String, f32)>,
    pub news: Vec<String>,
    pub cam: Vec2,
    pub end: Option<End>,
    pub end_t: f32,
    pub powers: Vec<RKind>,
    pub power_sel: usize,
    pub time_bend: f32,
    pub lancing: bool,
    pub combo: u32,
    pub combo_t: f32,
    pub relic: Option<(Vec2, Vec2)>,
    pub at_mark: Option<(String, f32)>,
    pub events: bool,
    pub violence_t: f32,
    pub broken_recent: f32,
    pub new_absorbed: Vec<RKind>,
    pub parasite_t: f32,
    pub reveal_t: f32,
    pub difficulty: u8,
    pub hunters: u8,
    pub style: Style,
    /// The Deep: units and supes scale up with depth (1 elsewhere).
    pub escalate: f32,
    pub tips: u64,
    pub rules: Rules,
    pub power_tiers: [u8; 9],
    pub power_cd: [f32; 9],
    /// The Lance heats as it burns; at 1 it locks until it has cooled right down.
    pub lance_heat: f32,
    pub overheat: bool,
    /// Sandbox: the supes you can drop (None outside the sandbox), and god mode.
    pub sandbox: Option<Vec<RKind>>,
    pub god: bool,
    /// The practice descent's lessons.
    pub tutor: Option<super::tutor::Tutor>,
    /// Fractions of a soul from kills, banked until they make a whole one.
    pub soul_frac: f32,
    /// The card explaining the selected power: seconds left on screen.
    pub power_card: f32,
    /// The sound barrier just broke here: the screen's shock ring (seconds left).
    pub boom_fx: f32,
    pub boom_at: Vec2,
    /// Blood on the lens after a supersonic hit (seconds left) and the seed for its spatter.
    pub lens_blood: f32,
    pub lens_seed: u32,
    /// A finisher playing out on a broken supe.
    pub finisher: Option<Finisher>,
    /// The letterbox sliding away after a finisher (seconds left).
    pub fin_out: f32,
    /// The ship, on its way down for you.
    pub extract: Option<Extract>,
    /// Blinded by a flashbang (seconds left; the screen's whiteout).
    pub blind: f32,
    /// Clips of you online: the newest last.
    pub feed: Vec<Post>,
    /// Time since a kill earned the on-camera bonus (it pays once in a while, not per kill).
    pub cam_bonus_t: f32,
    /// Posts thrown so far (names the next one).
    pub pole_n: u32,
    /// Which of the directive's story beats have come over comms (bits), and which chatter.
    pub beats_fired: u64,
    pub chatter_fired: u32,
    /// A cutscene stage: the supes stand where they're put and do nothing.
    pub cinematic: bool,
    pub wells: Vec<Well>,
    /// Divine Right: untouchable.
    pub divine_t: f32,
    pub pickups: Vec<Pickup>,
    /// The forces know you for what you are (a gunman, or they saw you change) even disguised.
    pub exposed_t: f32,
    /// Gas blasts waiting to go off: (where, seconds left, the gasholder?).
    pub gas_q: Vec<(Vec2, f32, bool)>,
    /// Hull breaches venting (the Halo).
    pub breaches: Vec<Breach>,
    /// Disguised in a knot of people: nobody picks you out, the heat cools faster.
    pub in_crowd: bool,
    /// How close the forces watching are to placing you (seconds of looking).
    pub recog: f32,
    /// Accessibility: draw bright flashes (blasts) at full strength.
    pub flashes: bool,
    /// Recent gas blasts, so one break doesn't go off twice: (where, age).
    gas_done: Vec<(Vec2, f32)>,
    prev_hp: f32,
    prev_net: f32,
    prev_rank: usize,
    /// The lowest vitae you fell to, as a fraction (for the "never below half" challenge).
    pub low_hp: f32,
    news_done: Vec<&'static str>,
    pub(crate) strikes: Vec<Strike>,
    pev: Vec<PEvent>,
    vev: Vec<VEvent>,
    rout: Vec<ROut>,
    imps: Vec<Impact>,
    hold_x: f32,
    /// The set pieces (`setpiece.rs`): what's out there, and what's been done to it this stage.
    pub bigs: Vec<super::setpiece::Big>,
    /// The systems with their own modules.
    pub conditions: super::conditions::Conditions,
    pub support: super::support::Support,
    pub wrecks: super::wrecks::Wrecks,
    pub arsenal: super::arsenal::Arsenal,
    pub life: super::life::Life,
    /// What an operation put here: cases, marked people, opportunities (`heist.rs`).
    pub ops: super::heist::Ops,
    pub land: super::land::Land,
    pub riot: super::riot::Riot,
    pub metro: super::maps::metro::Metro,
    pub(crate) big_id: u32,
    pub tallies: std::collections::BTreeMap<&'static str, f32>,
    /// Blasts on a fuse: (where, radius, power, seconds left).
    pub(crate) booms: Vec<(Vec2, f32, f32, f32)>,
    /// The camera away looking at something arriving.
    pub cut: Option<super::setpiece::Cut>,
    /// The lights are out (0-1), and where that's heading.
    pub dark: f32,
    pub dark_to: f32,
    pub live: Option<super::setpiece::Live>,
    pub duel: Option<super::setpiece::Duel>,
    /// When your last few kills were (for "eight at once").
    pub(crate) kill_ts: Vec<f32>,
    /// What to do about the set piece in front of you, and how far along it is (under 0: no bar).
    pub prompt: Option<(String, f32)>,
    pub(crate) rule_fed: bool,
    pub(crate) rule_shrug: bool,
    pub(crate) shrug_off: bool,
    /// How bad the worst thing you've done so far was. The window photographs it when this rises,
    /// for tomorrow's front page.
    pub snap: Option<f32>,
    /// The stage this run started at (over 0 after dying on a staged directive: no challenges).
    pub from_stage: usize,
}

impl Game {
    pub fn new(cfg: GameCfg) -> Game {
        let Town { mut world, spawns, lamps, player_spawn, district, landmarks, road } = gen::town(cfg.seed, cfg.width, cfg.district, cfg.hour);
        world.grav_k = district.grav();
        let plan = world.land_plan.take().map(|p| *p).unwrap_or_default();
        let mut people = People::new(cfg.seed);
        let mut rng = Rng::new(cfg.seed ^ 0x6A3E);
        for s in spawns.iter() {
            // A quiet place to land.
            if !s.indoors && (s.x - player_spawn.x).abs() < 170.0 {
                continue;
            }
            let role = if s.believer { Role::Believer } else { Role::Civ };
            let i = people.spawn(role, s.x, s.y);
            let p = &mut people.list[i];
            p.indoors = s.indoors;
            if s.indoors {
                p.xmin = s.xmin;
                p.xmax = s.xmax;
            } else {
                p.xmin = 30.0;
                p.xmax = road.1 - 30.0;
            }
        }
        let rain = cfg.directive.as_ref().map(|d| d.rain).unwrap_or(0.0);
        let mut player = Player::new(player_spawn, cfg.mods);
        player.disguised = cfg.disguised;
        let (dmg_k, hunger_k, _, _) = difficulty_k(cfg.difficulty);
        player.dmg_taken = dmg_k;
        player.hunger_k = hunger_k;
        let escalate = cfg.directive.as_ref().and_then(|d| d.escalate).unwrap_or(1.0);
        let start_stage = cfg.stage;
        let tutor = cfg.directive.as_ref().filter(|d| d.tutorial).map(|_| super::tutor::Tutor::default());
        let mut g = Game {
            world,
            people,
            player,
            vehicles: Vehicles::new(cfg.seed),
            rivals: Vec::new(),
            heat: Heat::default(),
            proj: Vec::new(),
            fx: Vec::new(),
            beams: Vec::new(),
            waves: Vec::new(),
            cues: Vec::new(),
            rng: rng.fork(),
            tick: 0,
            hour: cfg.hour,
            rain: if district.off_world() { 0.0 } else { rain },
            district,
            lamps,
            landmarks,
            road,
            qte: None,
            slowmo: 0.0,
            slow_k: 1.0,
            hitstop: 0.0,
            impact: 0.0,
            impact_at: Vec2::ZERO,
            trauma: 0.0,
            flash: 0.0,
            zoom: 0.0,
            kick: Vec2::ZERO,
            stats: RunStats::default(),
            dir: cfg.directive.map(DirState::new),
            lines: Vec::new(),
            banner: None,
            news: Vec::new(),
            cam: player_spawn - vec2(0.0, 80.0),
            end: None,
            end_t: 0.0,
            powers: cfg.powers,
            power_sel: 0,
            time_bend: 0.0,
            lancing: false,
            combo: 0,
            combo_t: 0.0,
            relic: None,
            at_mark: None,
            events: cfg.events,
            violence_t: 0.0,
            broken_recent: 0.0,
            new_absorbed: Vec::new(),
            parasite_t: 0.0,
            reveal_t: 0.0,
            difficulty: cfg.difficulty,
            hunters: cfg.hunters,
            style: Style::default(),
            escalate,
            tips: cfg.tips,
            rules: cfg.rules,
            power_tiers: cfg.power_tiers,
            power_cd: [0.0; 9],
            lance_heat: 0.0,
            overheat: false,
            sandbox: cfg.sandbox,
            god: false,
            tutor,
            cinematic: false,
            soul_frac: 0.0,
            power_card: 0.0,
            boom_fx: 0.0,
            boom_at: Vec2::ZERO,
            lens_blood: 0.0,
            lens_seed: 0,
            finisher: None,
            fin_out: 0.0,
            extract: None,
            blind: 0.0,
            feed: Vec::new(),
            cam_bonus_t: 9.0,
            pole_n: 0,
            beats_fired: 0,
            chatter_fired: 0,
            wells: Vec::new(),
            divine_t: 0.0,
            pickups: Vec::new(),
            exposed_t: 0.0,
            gas_q: Vec::new(),
            breaches: Vec::new(),
            in_crowd: false,
            recog: 0.0,
            flashes: true,
            gas_done: Vec::new(),
            prev_hp: 0.0,
            prev_net: 0.0,
            prev_rank: 0,
            low_hp: 1.0,
            news_done: Vec::new(),
            strikes: Vec::new(),
            pev: Vec::new(),
            vev: Vec::new(),
            rout: Vec::new(),
            imps: Vec::new(),
            hold_x: 0.0,
            bigs: Vec::new(),
            conditions: Default::default(),
            support: Default::default(),
            wrecks: Default::default(),
            arsenal: Default::default(),
            life: Default::default(),
            ops: Default::default(),
            land: plan,
            riot: Default::default(),
            metro: Default::default(),
            big_id: 0,
            tallies: Default::default(),
            booms: Vec::new(),
            cut: None,
            dark: 0.0,
            dark_to: 0.0,
            live: None,
            duel: None,
            kill_ts: Vec::new(),
            prompt: None,
            rule_fed: false,
            rule_shrug: false,
            shrug_off: false,
            snap: None,
            from_stage: start_stage,
        };
        g.people_the_map();
        // Parked cars along the road.
        let mut x = 500.0;
        while x < g.road.1 - 200.0 && !g.district.off_world() {
            if rng.chance(0.35) && g.land.can_park(&g.world, x) {
                let i = g.vehicles.spawn(VKind::Car, x, g.world.street_at(x), if rng.chance(0.5) { 1.0 } else { -1.0 });
                g.vehicles.list[i].park();
            }
            x += rng.range(160.0, 420.0);
        }
        if let Some(boss) = g.dir.as_ref().filter(|d| d.def.tower).map(|d| d.def.rival.clone()) {
            let k = boss.as_deref().and_then(RKind::from_str).unwrap_or(RKind::Hale);
            g.stage_tower(k);
        }
        if let Some(n) = g.dir.as_ref().map(|d| d.def.start_stars).filter(|n| *n > 0) {
            let c = g.player.chest();
            g.heat.add(super::heat::STARS[(n as usize - 1).min(4)] + 2.0, c);
            g.heat.seen(c);
            g.player.disguised = false;
        }
        if let Some(d) = &g.dir {
            let d_stages = d.def.stages.len();
            let title = d.def.title.clone();
            let brief = d.def.brief.clone();
            g.banner = Some((title, brief, 4.5));
            for l in d.def.lines.clone() {
                g.say("J-RV7XBH", &l);
            }
            let n = d_stages;
            if n > 0 {
                if start_stage > 0 {
                    g.lines.clear();
                    g.banner = None;
                }
                g.update_camera(1.0);
                g.enter_stage(start_stage.min(n - 1));
            }
        }
        g.begin_conditions(cfg.conditions);
        g.begin_support(cfg.support);
        g.begin_life(cfg.life);
        g.update_camera(1.0);
        g
    }

    pub fn say(&mut self, who: &str, text: &str) {
        // Time to type it out (about 45 letters a second), then to read it.
        let t = 2.6 + text.len() as f32 * 0.06;
        // A backlog of chatter is worse than missing a line: keep the queue short.
        if self.lines.len() >= 5 {
            if let Some(i) = self.lines.iter().skip(1).position(|l| !l.who.starts_with("J-")) {
                self.lines.remove(i + 1);
            }
        }
        self.lines.push(Line { who: who.into(), text: text.into(), t, age: 0.0 });
    }

    /// Has a beat's condition been met yet?
    /// Stop the camera shaking and forget the noises (a scene being set up).
    pub fn shake_off(&mut self) {
        self.trauma = 0.0;
        self.flash = 0.0;
        self.cues.clear();
    }

    fn beat_ready(&self, when: &str) -> bool {
        let (k, n) = Beat::parse(when);
        let s = &self.stats;
        match k {
            "start" => true,
            "t" => s.time >= n,
            "reveal" => !self.player.disguised && s.time > 0.5,
            "kills" => (s.civ_kills + s.force_kills) as f32 >= n,
            "forces" => s.force_kills as f32 >= n,
            "harvest" => s.harvested as f32 >= n.max(1.0),
            "topple" => s.toppled as f32 >= n.max(1.0),
            "cars" => s.cars as f32 >= n.max(1.0),
            "stars" => self.heat.stars as f32 >= n,
            "hunters" => s.hunters as f32 >= n.max(1.0),
            "wardens" => s.wardens as f32 >= n.max(1.0),
            "rival" => self.rivals.iter().any(|r| r.fighting() && r.dormant.is_none() && !matches!(r.state, RState::Arrive { .. }) && r.kind != RKind::Warden),
            "broken" => self.rivals.iter().any(|r| r.state == RState::Broken),
            "absorb" => !s.absorbed.is_empty() || !s.defeated.is_empty(),
            "hurt" => self.player.hp < self.player.max_hp * 0.5,
            "done" => self.dir.as_ref().map(|d| d.done).unwrap_or(false),
            _ => false,
        }
    }

    /// Story beats and chatter: the cast reacting to what you do down there.
    fn step_beats(&mut self) {
        if self.cinematic || self.stats.time < 0.1 {
            return;
        }
        let beats = self.dir.as_ref().map(|d| d.def.beats.clone()).unwrap_or_default();
        if !beats.is_empty() {
            for (i, b) in beats.iter().enumerate().take(64) {
                if self.beats_fired & (1 << i) == 0 && self.beat_ready(&b.when) {
                    self.beats_fired |= 1 << i;
                    self.say(&b.who, &b.say);
                }
            }
            return;
        }
        // No beats of its own: a little chatter, one line per condition.
        if self.sandbox.is_some() || self.tutor.is_some() {
            return;
        }
        for (i, (when, lines)) in super::directive::chatter().iter().enumerate().take(32) {
            if self.chatter_fired & (1 << i) == 0 && !lines.is_empty() && self.beat_ready(when) {
                self.chatter_fired |= 1 << i;
                let (who, text) = &lines[self.rng.int(0, lines.len() as i32) as usize];
                let (who, text) = (who.clone(), text.clone());
                self.say(&who, &text);
            }
        }
    }

    /// Say a first-time tip once per profile.
    pub fn tip(&mut self, bit: u32, text: &str) {
        if self.tips & (1 << bit) != 0 {
            return;
        }
        self.tips |= 1 << bit;
        self.lines.insert(0, Line { who: "J-RV7XBH".into(), text: text.into(), t: 2.6 + text.len() as f32 * 0.05, age: 0.0 });
    }

    pub fn shake(&mut self, k: f32) {
        self.trauma = (self.trauma + k).min(1.0);
    }

    /// Throw the camera along a blow. The biggest one wins; they don't add up.
    pub fn kick(&mut self, dir: Vec2, px: f32) {
        let k = dir.normalize_or_zero() * px.min(16.0);
        if k.length() > self.kick.length() {
            self.kick = k;
        }
    }

    pub fn stop(&mut self, s: f32) {
        self.hitstop = self.hitstop.max(s);
    }

    /// An impact frame: the screen cut to two tones for a moment (skipped with flashes off).
    pub fn impact(&mut self, at: Vec2, s: f32) {
        self.impact = self.impact.max(s);
        self.impact_at = at;
        self.hitstop = self.hitstop.max(s);
        // One for the papers: the worse it is, the better the picture.
        let big = self.bigs.iter().any(|b| b.t < 1.0 && !b.alive() || b.phase == super::setpiece::BPhase::Brace) as u32 as f32;
        self.shot_worth(s * 100.0 + 4.0 * self.kill_ts.len() as f32 + 24.0 * big);
    }

    /// Something worth a photograph, `v` its worth. The window keeps the best (`snap`).
    pub fn shot_worth(&mut self, v: f32) {
        if self.snap.map(|s| v > s).unwrap_or(v > 5.0) {
            self.snap = Some(v);
        }
    }

    /// A floating text. The same text again nearby while the first still shows merges into a
    /// count ("THROUGH TWO WALLS x3") instead of stacking up.
    fn text(&mut self, at: Vec2, s: &str, col: u32) {
        for f in self.fx.iter_mut() {
            if let Fx::Text { at: a, s: fs, t, .. } = f {
                if *t < 0.25 || (*a - at).length() > 140.0 {
                    continue;
                }
                let n = if fs == s {
                    1
                } else if let Some(rest) = fs.strip_prefix(s).and_then(|r| r.strip_prefix(" x")) {
                    match rest.parse::<u32>() {
                        Ok(n) => n,
                        Err(_) => continue,
                    }
                } else {
                    continue;
                };
                *fs = format!("{} x{}", s, n + 1);
                *t = 1.2;
                *a = *a * 0.5 + at * 0.5;
                return;
            }
        }
        self.fx.push(Fx::Text { at, s: s.into(), t: 1.2, col });
    }

    /// `text`, for tests and tools.
    pub fn bonus_text(&mut self, at: Vec2, s: &str, col: u32) {
        self.text(at, s, col);
    }

    pub fn ground(&self) -> f32 {
        self.world.ground_y as f32
    }

    // ------------------------------------------------------------------ step

    pub fn step(&mut self, inp: &Input) {
        self.tick += 1;
        if self.god {
            self.player.hp = self.player.max_hp;
            self.player.biomass = self.player.biomass.max(60.0);
        }
        // Feedback decays in real time.
        self.trauma = (self.trauma - DT * 1.6).max(0.0);
        self.flash = (self.flash - DT * 4.0).max(0.0);
        self.zoom *= 1.0 - DT * 6.0;
        self.kick *= 1.0 - DT * 15.0;
        self.impact = (self.impact - DT).max(0.0);
        // The power card waits for any banner to clear, then has its turn.
        if self.banner.is_none() {
            self.power_card = (self.power_card - DT).max(0.0);
        }
        self.boom_fx = (self.boom_fx - DT).max(0.0);
        self.blind = (self.blind - DT).max(0.0);
        self.cam_bonus_t += DT;
        // The clips go round: views climb fast, then the rate falls away.
        let mut gained = 0.0;
        for p in self.feed.iter_mut() {
            p.t += DT;
            let v = p.rate * DT;
            p.views += v;
            gained += v;
            p.rate *= 1.0 - DT * 0.12;
        }
        self.stats.views += gained;
        self.lens_blood = (self.lens_blood - DT * 0.5).max(0.0);
        // Comms wait for a banner to clear, then speak.
        if self.banner.is_none() {
            for l in self.lines.iter_mut().take(1) {
                l.t -= DT;
                l.age += DT;
            }
        }
        self.lines.retain(|l| l.t > 0.0);
        if let Some(b) = &mut self.banner {
            b.2 -= DT;
            if b.2 <= 0.0 {
                self.banner = None;
            }
        }
        self.fin_out = (self.fin_out - DT).max(0.0);
        if self.hitstop > 0.0 {
            self.hitstop -= DT;
            return;
        }
        if self.finisher.is_some() {
            self.step_finisher();
            return;
        }
        if self.arsenal.lab.frozen && self.wrecks.drive.is_none() && self.qte.is_none() && self.extract.is_none() && self.player.alive() {
            self.step_frozen(inp);
            return;
        }
        // The camera's away: the world goes on, slower, and leaves you alone.
        let cut_inp;
        let inp = if let Some(c) = &self.cut {
            let rival = matches!(c.focus, super::setpiece::Focus::Rival(_));
            self.slowmo = self.slowmo.max(DT * 2.0);
            self.slow_k = if rival { 0.9 } else { 0.5 };
            self.step_cut(inp);
            cut_inp = Input { aim: inp.aim, ..Default::default() };
            &cut_inp
        } else {
            inp
        };
        // Time: QTEs and finishers slow the world; Time Bend slows it but not you.
        let mut world_k = 1.0;
        if self.slowmo > 0.0 {
            self.slowmo -= DT;
            world_k = self.slow_k;
        }
        if self.time_bend > 0.0 {
            self.time_bend -= DT;
            world_k = world_k.min(0.3);
        }
        world_k = world_k.min(self.arsenal.time_k());
        if let Some(_) = self.qte {
            world_k = 0.08;
            self.step_qte(inp);
        }
        let wdt = DT * world_k;
        let pdt = if self.time_bend > 0.0 && self.qte.is_none() { DT } else { wdt };
        self.stats.time += DT;

        // Ending.
        if !self.player.alive() {
            self.end_t += DT;
            if self.end_t > 0.4 && self.player.mods.parasite && !self.player.parasite_used {
                self.parasite();
            } else if self.end_t > 2.6 && self.end.is_none() {
                self.end = Some(End::Death);
            }
        }

        self.people.method = How::Other;
        self.style.step(DT);
        // Signalling the ship: the move keys spell it out, and you stand still.
        let call_inp;
        let inp = match self.support_input(inp) {
            Some(i) => {
                call_inp = i;
                &call_inp
            }
            None => inp,
        };
        // The hunting sense: your hands wait while you mark them.
        let sense_inp;
        let inp = match self.sense_input(inp) {
            Some(i) => {
                sense_inp = i;
                &sense_inp
            }
            None => inp,
        };
        // Somebody in the street with something to offer: E is theirs.
        let life_inp;
        let inp = match self.life_input(inp) {
            Some(i) => {
                life_inp = i;
                &life_inp
            }
            None => inp,
        };
        self.input_actions(inp);
        // A disguised gunman: the left button fires instead of punching.
        let gun_inp;
        let inp = if self.player.disguised && self.player.gun.is_some() && self.player.alive() {
            self.fire_gun(inp);
            gun_inp = Input { punch_p: false, punch_h: false, ..*inp };
            &gun_inp
        } else {
            inp
        };
        self.exposed_t = (self.exposed_t - DT).max(0.0);
        self.step_recognition(DT);
        self.step_blood(DT);
        self.step_pickups(wdt);
        // You.
        let mut cues = std::mem::take(&mut self.cues);
        let mut strikes = std::mem::take(&mut self.strikes);
        strikes.clear();
        let busy_qte = self.qte.is_some() && matches!(self.player.state, PState::Clash);
        let aboard = self.extract.map(|e| e.grabbed).unwrap_or(false) || self.wrecks.drive.is_some();
        if self.arsenal.sense.flurry.is_some() {
            self.step_flurry();
        } else if !busy_qte && !aboard {
            self.player.step(&mut self.world, inp, pdt, &mut strikes, &mut cues);
        }
        self.cues = cues;
        self.supersonic_events();
        // Anything superhuman gives you away.
        if self.player.disguised && (!strikes.is_empty() || self.player.flying || self.player.dash_t > 0.0 || self.player.grab_req || self.player.busy() && !matches!(self.player.state, PState::Stun { .. })) {
            self.reveal();
        }
        for s in strikes.iter() {
            self.resolve(*s);
        }
        self.strikes = strikes;
        self.held_requests();
        self.step_held(pdt);

        // The street.
        self.people.method = How::Other;
        let ctx = Ctx {
            player: self.player.chest(),
            player_vel: self.player.m.vel,
            monster: !self.player.disguised && self.player.alive(),
            hostile: (!self.player.disguised || self.exposed_t > 0.0) && self.player.alive(),
            target: self.heat.last_known,
            cam_x: self.cam.x,
            dt: wdt,
            hold_fire: self.qte.is_some(),
            road: self.road.1,
            player_facing: self.player.facing,
            dark: self.dark.max(self.haze()),
        };
        let mut pev = std::mem::take(&mut self.pev);
        pev.clear();
        let mut cues = std::mem::take(&mut self.cues);
        self.people.step(&mut self.world, &ctx, &mut cues, &mut pev);
        self.cues = cues;
        // Somebody screaming over what's left of an arm is worse for the nerve than a clean death.
        for (at, force) in std::mem::take(&mut self.people.maimed) {
            self.people.shake_morale(at, 340.0, if force { 0.3 } else { 0.1 }, &self.world);
        }
        for e in pev.iter() {
            self.on_people(*e);
        }
        self.pev = pev;

        let panic = self.heat.stars > 0 || self.violence_t > 0.0;
        if self.events && !self.district.off_world() && !self.land.own_traffic && self.district != District::Prison {
            self.vehicles.traffic(self.cam.x, self.road, self.world.road_y as f32, !panic, wdt);
        }
        let mut vev = std::mem::take(&mut self.vev);
        vev.clear();
        let gy = self.world.road_y as f32;
        let pc = self.player.chest();
        self.vehicles.step(&mut self.world, self.cam.x, gy, pc, panic, wdt, &mut vev);
        for e in vev.iter() {
            self.on_vehicle(*e);
        }
        self.vev = vev;
        self.car_hits(wdt);

        self.step_rivals(wdt);
        self.step_extract(wdt);
        self.step_sets(inp, wdt);
        self.step_proj(wdt);
        self.step_beams(wdt);
        self.step_waves(wdt);
        self.step_wells(wdt);
        self.step_gas(wdt);
        self.step_breaches(wdt);
        self.step_conditions(inp, wdt);
        self.step_support(inp, wdt);
        self.step_wrecks(inp, wdt);
        self.step_arsenal(inp, wdt);
        self.step_life(inp, wdt);
        self.step_ops(inp, wdt);
        self.step_land(inp, wdt);
        self.step_metro(inp, wdt);
        self.step_riot(wdt);

        // The world itself (cells move on the fixed step only when time runs).
        self.world.rain = self.rain;
        if world_k >= 0.99 || self.tick % ((1.0 / world_k).round().max(1.0) as u64) == 0 {
            self.world.step();
        } else {
            // Pieces and particles still drift in slow motion.
        }
        let evs = std::mem::take(&mut self.world.events);
        for e in evs {
            self.on_world(e);
        }

        if self.events {
            self.heat.step(wdt, self.player.disguised);
            self.dispatch(wdt);
        }
        self.violence_t = (self.violence_t - wdt).max(0.0);
        self.broken_recent = (self.broken_recent - wdt * 120.0).max(0.0);
        self.combo_t -= wdt;
        if self.combo_t <= 0.0 {
            self.combo = 0;
        }
        self.reveal_t = (self.reveal_t - DT).max(0.0);
        self.step_relic(wdt);
        self.step_directive(wdt);
        self.step_fx(DT);
        self.landmark_banner();
        self.step_beats();
        self.update_camera(DT);
        if self.player.hp < self.prev_hp - 2.0 && !self.player.starving() && !self.rules.showman {
            self.style.hit_taken(self.prev_hp - self.player.hp);
        }
        self.prev_hp = self.player.hp;
        if self.player.alive() {
            self.low_hp = self.low_hp.min(self.player.hp / self.player.max_hp);
        }
        if self.rules.showman {
            // Give back half the decay.
            self.style.meter += DT * (25.0 + self.style.meter * 0.06) * 0.5;
        }
        self.feedback();
        if self.tick % 600 == 0 && self.player.held == Held::None && self.arsenal.lab.links.is_empty() {
            self.vehicles.prune();
        }
    }

    pub(crate) fn input_actions(&mut self, inp: &Input) {
        if !self.player.alive() {
            return;
        }
        if inp.disguise_p {
            if self.player.disguised {
                self.reveal();
            } else if self.player.held == Held::None && !self.player.flying {
                // Your choice, always. But anyone watching knows which face is yours.
                self.player.disguised = true;
                let at = self.player.head() - vec2(0.0, 10.0);
                if self.watched() {
                    self.exposed_t = 10.0;
                    self.heat.seen(self.player.chest());
                    self.describe();
                    self.text(at, "SEEN CHANGING", 0xff5050);
                } else {
                    self.text(at, "DISGUISED", 0x60e0d0);
                }
                self.cues.push(Cue::Reveal(self.player.chest()));
            }
        }
        // A specimen in its glass comes before anything else E does.
        if inp.use_p && self.take_case() {
            return;
        }
        // At the wheel, E is the door.
        if self.wrecks.drive.is_some() {
            if inp.use_p {
                self.use_car();
            }
            return;
        }
        if inp.drop_p {
            if let Some((weapon, ammo)) = self.player.gun.take() {
                self.pickups.push(Pickup { pos: self.player.hand(), vel: vec2(self.player.facing * 60.0, -100.0), weapon, ammo });
            }
        }
        // Disguised: E takes a gun off the ground, or out of a cop's hands.
        if inp.use_p && self.player.disguised && self.player.held == Held::None {
            let c = self.player.chest();
            if let Some(i) = self.pickups.iter().position(|p| (p.pos - c).length() < 26.0) {
                let p = self.pickups.remove(i);
                if let Some((w, a)) = self.player.gun.take() {
                    self.pickups.push(Pickup { pos: self.player.hand(), vel: vec2(0.0, -80.0), weapon: w, ammo: a });
                }
                self.player.gun = Some((p.weapon, p.ammo));
                self.text(self.player.head() - vec2(0.0, 10.0), if p.weapon == Weapon::Rifle { "RIFLE" } else { "PISTOL" }, 0xd0d0c0);
                self.cues.push(Cue::Ui);
                return;
            }
            if self.player.gun.is_none() {
                if let Some(i) = self.people.list.iter().position(|p| p.standing() && matches!(p.role, Role::Police | Role::Armed | Role::Soldier) && !p.disarmed && (p.chest() - c).length() < 22.0) {
                    let w = self.people.list[i].weapon().unwrap_or(Weapon::Pistol);
                    let p = &mut self.people.list[i];
                    p.disarmed = true;
                    p.act = Act::Flee;
                    p.t = 6.0;
                    p.fear = 3.0;
                    self.player.gun = Some((w, if w == Weapon::Rifle { 30 } else { 12 }));
                    self.text(self.player.head() - vec2(0.0, 10.0), "SNATCHED", 0xd0d0c0);
                    self.cues.push(Cue::Punch(c));
                    self.exposed_t = 12.0;
                    self.heat.add(12.0, c);
                    self.heat.seen(c);
                    return;
                }
            }
            // A car beside you: in you get (`wrecks.rs`).
            if self.use_car() {
                return;
            }
            // A body at your feet: their clothes, and somebody else's description.
            let body = self.people.list.iter().position(|p| !p.gone && !p.held && (!p.alive || p.ragdoll) && p.role == Role::Civ && (p.body.p[CHEST] - c).length() < 28.0);
            if let Some(i) = body {
                let p = &mut self.people.list[i];
                self.player.coat = p.shirt;
                // Clean clothes: only your hands stay red.
                self.player.bloody *= 0.25;
                self.player.hair = p.hair;
                self.player.pants = p.pants;
                p.shirt = mul_rgb(p.skin, 0.95);
                self.cues.push(Cue::Whoosh(c));
                let at = self.player.head() - vec2(0.0, 10.0);
                if self.watched() {
                    self.describe();
                    self.text(at, "SEEN STRIPPING A BODY", 0xff5050);
                } else {
                    self.text(at, "NEW CLOTHES", 0x60e0d0);
                    if self.heat.wanted.is_some() {
                        self.tip(tip::CLOTHES, "They're looking for a different coat now.");
                    }
                }
                return;
            }
        }
        if let Some(s) = inp.select {
            if s < self.powers.len() {
                if s != self.power_sel {
                    self.power_card = 3.0;
                }
                self.power_sel = s;
            }
        }
        // Absorb a broken supe.
        if inp.use_p && matches!(self.player.held, Held::None | Held::Club { .. } | Held::Arm { .. }) && !self.player.busy() {
            let c = self.player.chest();
            if let Some(ri) = self.rivals.iter().position(|r| r.state == RState::Broken && (r.chest() - c).length() < 48.0) {
                self.player.held = Held::None;
                if self.rivals[ri].kind == RKind::Warden {
                    self.absorb(ri);
                } else {
                    self.start_finisher(ri);
                }
                return;
            }
        }
        // Powers.
        if !self.lancing {
            self.lance_heat = (self.lance_heat - DT * 0.42).max(0.0);
            if self.lance_heat <= 0.0 {
                self.overheat = false;
            }
        }
        for c in self.power_cd.iter_mut() {
            *c = (*c - DT).max(0.0);
        }
        self.divine_t = (self.divine_t - DT).max(0.0);
        self.lancing = false;
        if !self.powers.is_empty() && !self.player.disguised && self.qte.is_none() && !self.player.busy() {
            let k = self.powers[self.power_sel.min(self.powers.len() - 1)];
            match k {
                RKind::Lumen if inp.power_h && !self.overheat && self.player.energy > 2.0 => {
                    self.lancing = true;
                    self.player.energy -= DT * 30.0;
                    self.player.energy_delay = 1.2;
                    let tf = self.tier(RKind::Lumen) as f32;
                    self.lance_heat += DT / (2.0 * (1.0 + 0.3 * tf));
                    if self.lance_heat >= 1.0 {
                        self.lance_heat = 1.0;
                        self.overheat = true;
                        let at = self.player.head() - vec2(0.0, 10.0);
                        self.text(at, "OVERHEATED", 0xff6040);
                        self.cues.push(Cue::QteBad);
                    }
                    self.lance();
                }
                RKind::Lumen if inp.power_p && self.overheat => {
                    let at = self.player.head() - vec2(0.0, 10.0);
                    self.text(at, "OVERHEATED", 0xff6040);
                }
                _ if inp.power_p => self.use_power(k),
                _ => {}
            }
        }
        if self.lancing && self.player.disguised {
            self.reveal();
        }
    }

    pub fn watched(&self) -> bool {
        let c = self.player.chest();
        if self.rivals.iter().any(|r| r.fighting()) || self.vehicles.list.iter().any(|v| v.kind == VKind::Heli && !v.exploded) {
            return true;
        }
        self.people.list.iter().any(|p| {
            if !p.standing() {
                return false;
            }
            let d = (p.chest() - c).length();
            let r = if p.role.is_force() { 360.0 } else { 200.0 } * (1.0 - 0.6 * self.haze());
            d < r && (p.role.is_force() || matches!(p.act, Act::Stare | Act::Film | Act::Call) || d < 90.0) && self.world.line_of_sight(p.chest() - vec2(0.0, 8.0), c)
        })
    }

    pub fn reveal(&mut self) {
        if !self.player.disguised {
            return;
        }
        if self.watched() {
            self.describe();
        }
        self.player.disguised = false;
        self.reveal_t = 0.6;
        let c = self.player.chest();
        self.cues.push(Cue::Reveal(c));
        self.fx.push(Fx::Ring { at: c, r: 4.0, max: 50.0, t: 0.35, col: 0x40e0c8 });
        self.people.alarm(&self.world, c, 220.0, 0.9);
    }

    /// Witnesses saw you: the police now have your coat.
    pub(crate) fn describe(&mut self) {
        let coat = self.player.coat;
        if self.heat.wanted != Some(coat) {
            self.heat.wanted = Some(coat);
            let at = self.player.head() - vec2(0.0, 22.0);
            self.text(at, &format!("DESCRIBED: {} COAT", colour_name(coat)), 0xffa060);
            self.news.push(format!("POLICE SEEK SUSPECT IN A {} COAT", colour_name(coat)));
        }
    }

    /// Disguised, the forces who can see you may place you from the description; a crowd hides you.
    fn step_recognition(&mut self, dt: f32) {
        let c = self.player.chest();
        let civs = self.people.list.iter().filter(|p| p.standing() && !p.role.is_force() && (p.chest() - c).length() < 50.0).count();
        self.in_crowd = self.player.disguised && civs >= 3 && self.player.speed() < 150.0;
        // A matching coat, or blood all over you: either draws a long look.
        let matches = self.heat.wanted == Some(self.player.coat);
        let gory = self.player.bloody > 0.45;
        let odd = self.out_of_place();
        if !self.player.disguised || !(matches || gory || odd) || self.in_crowd || self.exposed_t > 0.0 {
            self.recog = (self.recog - dt).max(0.0);
            if self.in_crowd && self.heat.unseen > 4.0 {
                self.heat.points = (self.heat.points - dt * 6.0).max(0.0);
            }
            return;
        }
        let eyes = self
            .people
            .list
            .iter()
            .filter(|p| p.standing() && p.role.is_force() && !p.disarmed && (p.chest() - c).length() < 220.0 && self.world.line_of_sight(p.chest() - vec2(0.0, 8.0), c))
            .count();
        if eyes == 0 {
            self.recog = (self.recog - dt * 0.5).max(0.0);
            return;
        }
        self.recog += dt * (eyes as f32).min(2.0) * if matches { 1.0 } else { 0.6 };
        if self.recog > 1.5 {
            self.recog = 0.0;
            self.exposed_t = 12.0;
            self.heat.seen(c);
            self.text(self.player.head() - vec2(0.0, 10.0), "RECOGNISED", 0xff5050);
            self.cues.push(Cue::QteBad);
        }
    }

    /// Fire the stolen gun (disguised).
    fn fire_gun(&mut self, inp: &Input) {
        self.player.gun_cool = (self.player.gun_cool - DT).max(0.0);
        let Some((w, ammo)) = self.player.gun else { return };
        let auto = w == Weapon::Rifle;
        let want = if auto { inp.punch_h } else { inp.punch_p };
        if !want || self.player.gun_cool > 0.0 || self.player.busy() {
            return;
        }
        if ammo <= 0 {
            self.text(self.player.head() - vec2(0.0, 10.0), "EMPTY (G to drop)", 0x909090);
            self.player.gun_cool = 0.4;
            return;
        }
        let from = self.player.chest() + vec2(self.player.facing * 6.0, -3.0);
        let spread = if auto { 0.05 } else { 0.02 };
        let dir = (self.player.aim_pt - from).normalize_or(vec2(self.player.facing, 0.0)).rotate(Vec2::from_angle(self.rng.sym() * spread));
        self.player.facing = if dir.x.abs() > 0.05 { dir.x.signum() } else { self.player.facing };
        let dmg = if auto { 20.0 } else { 26.0 };
        self.proj.push(Proj { pos: from + dir * 6.0, vel: dir * 1700.0, kind: ProjK::Shot { dmg }, life: 1.0 });
        self.fx.push(Fx::Flash { at: from + dir * 8.0, r: 5.0, t: 0.05 });
        self.cues.push(if auto { Cue::Rifle(from) } else { Cue::Pistol(from) });
        self.player.gun = Some((w, ammo - 1));
        self.player.gun_cool = if auto { 0.1 } else { 0.22 };
        self.shake(0.04);
        self.violence_t = 3.0;
        // Gunfire: a human with a gun is still a gunman. Everyone near hears it.
        let c = self.player.chest();
        self.people.alarm(&self.world, c, 320.0, 1.4);
        let witnessed = self.people.list.iter().any(|p| p.standing() && (p.chest() - c).length() < 320.0 && self.world.line_of_sight(p.chest() - vec2(0.0, 8.0), c));
        if witnessed {
            self.describe();
            self.exposed_t = self.exposed_t.max(10.0);
            if self.heat.points < super::heat::STARS[2] {
                self.heat.add(2.0, c);
            }
            self.news_once("gunman", "GUNMAN ON THE LOOSE: POLICE 'LOOKING FOR A MAN IN A GREY COAT'");
        }
    }

    fn step_pickups(&mut self, dt: f32) {
        for p in self.pickups.iter_mut() {
            p.vel.y += 900.0 * self.world.grav_k * dt;
            let np = p.pos + p.vel * dt;
            if self.world.walk_blocked(np.x as i32, np.y as i32) {
                p.vel = Vec2::ZERO;
            } else {
                p.pos = np;
            }
        }
        if self.pickups.len() > 24 {
            self.pickups.remove(0);
        }
        // The disarmed (not the surrendered) look for one they can get back to.
        for p in self.people.list.iter_mut() {
            if !p.disarmed || !p.standing() || !p.role.is_force() || p.role.is_hunter() || p.broken & 12 != 0 || p.act == Act::Surrender {
                p.fetch = None;
                continue;
            }
            let at = vec2(p.x, p.y);
            let near = self.pickups.iter().enumerate().filter(|(_, k)| (k.pos.x - at.x).abs() < 170.0 && (k.pos.y - at.y).abs() < 20.0).min_by(|a, b| (a.1.pos.x - at.x).abs().total_cmp(&(b.1.pos.x - at.x).abs()));
            p.fetch = near.map(|(_, k)| k.pos);
            if let Some((i, k)) = near.filter(|(_, k)| (k.pos.x - at.x).abs() < 9.0) {
                p.disarmed = false;
                p.sidearm = k.weapon == Weapon::Pistol;
                p.ammo = k.ammo.max(4);
                p.morale = p.morale.max(0.3);
                p.cool = 0.5;
                p.fetch = None;
                self.cues.push(Cue::Reach(p.chest()));
                self.pickups.remove(i);
            }
        }
    }

    fn parasite(&mut self) {
        self.player.parasite_used = true;
        // The nearest human seizes; you stand back up out of them.
        let c = self.player.chest();
        if let Some((i, _)) = self.people.list.iter().enumerate().filter(|(_, p)| p.alive && !p.gone).map(|(i, p)| (i, (p.chest() - c).length())).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()) {
            let at = self.people.list[i].chest();
            let mut cues = std::mem::take(&mut self.cues);
            self.people.hurt(i, at, vec2(0.0, -400.0), 999.0, &mut self.world, &mut cues, true);
            self.cues = cues;
            self.player.m.pos = vec2(at.x, self.people.list[i].body.p[LFOOT].y.min(self.ground()));
        }
        self.player.hp = self.player.max_hp * 0.4;
        self.player.state = PState::Free;
        self.player.iframes = 2.0;
        self.end_t = 0.0;
        self.banner = Some(("PARASITE".into(), "The ship rebuilds you from what's left.".into(), 2.5));
        self.flash = 1.0;
    }

    // ------------------------------------------------------------- strikes

    /// Land a blow. True if it hit anyone or anything but the scenery.
    pub(crate) fn resolve(&mut self, s: Strike) -> bool {
        // Divine Right: your blows land as a god's.
        let s = if self.divine_t > 0.0 { Strike { dmg: s.dmg * 1.4, imp: s.imp * 1.2, ..s } } else { s };
        let s = self.life_strike(s);
        self.people.method = match s.kind {
            SK::Jab | SK::Cross | SK::Hay => How::Punch,
            SK::Smash => How::Smash,
            SK::Slam | SK::Stomp | SK::Land => How::Slam,
            SK::Ram => How::Ram,
            SK::WallRun => How::WallRun,
            SK::Club | SK::Arm => How::Club,
        };
        if s.kind == SK::WallRun {
            self.text(s.at - vec2(0.0, 30.0), "WALL-RUN SLAM", 0xffd060);
        }
        let mut hit_any = false;
        let mut broken = 0;
        if s.cell_r > 0.0 {
            broken = self.world.blast(s.at.x, s.at.y, s.cell_r, s.cell_p, s.dir * (s.cell_p * 0.9).min(500.0));
            if broken > 0 {
                self.broken_recent += broken as f32;
                self.cues.push(Cue::Smash(s.at, (broken as f32 / 120.0).min(1.0)));
            }
        }
        let mut cues = std::mem::take(&mut self.cues);
        let n = self.people.list.len();
        let mut killed = 0;
        for i in 0..n {
            let p = &self.people.list[i];
            if p.gone || p.held || s.kind == SK::Arm {
                continue;
            }
            let near = p.body.p[p.body.nearest(s.at)];
            let d = (near - s.at).length();
            if d > s.r {
                continue;
            }
            let fall = if s.radial { (1.0 - d / s.r).max(0.15) } else { 1.0 };
            let dir = if s.radial { (near - s.at).normalize_or(vec2(0.0, -1.0)) } else { s.dir };
            let imp = dir * s.imp * fall + vec2(0.0, -s.lift * fall);
            let dmg = s.dmg * fall;
            if dmg <= 0.0 && s.imp <= 0.0 {
                continue;
            }
            let (k, _) = self.people.hurt(i, near, imp, dmg, &mut self.world, &mut cues, true);
            if k {
                killed += 1;
            }
            // Up close, it gets on you.
            if dmg > 30.0 && (near - self.player.chest()).length() < 28.0 {
                self.player.bloody = (self.player.bloody + 0.05).min(1.0);
            }
            hit_any = true;
            // Single-target blows stop at the first body.
            if matches!(s.kind, SK::Jab | SK::Cross) {
                break;
            }
        }
        self.cues = cues;
        for v in self.vehicles.list.iter_mut() {
            if v.gone || v.state == VState::Held {
                continue;
            }
            let hit = if s.radial { (v.center() - s.at).length() < s.r * 0.8 } else { v.contains(s.at, s.r * 0.4) };
            if hit {
                let dir = if s.radial { (v.center() - s.at).normalize_or(vec2(0.0, -1.0)) } else { s.dir };
                v.dmg.hit_at = Some(s.at);
                if s.radial && (s.at.x - v.pos.x).abs() < v.w * 0.5 + 6.0 && matches!(s.kind, SK::Slam | SK::Land | SK::WallRun) {
                    // Came down on it.
                    v.flatten(s.at.x, s.dmg * 0.12 + s.imp / 90.0);
                }
                v.hurt(s.dmg * 1.6 + s.imp * 0.02, dir * s.imp * 0.9 + vec2(0.0, -s.lift), true);
                self.cues.push(Cue::CarHit(s.at));
                hit_any = true;
            }
        }
        self.support_struck(s.at, s.r, s.dmg);
        if self.strike_land(s.at, s.r, s.dmg, s.dir * s.imp) {
            hit_any = true;
        }
        if s.kind != SK::Ram && self.strike_bigs(s.at, s.r, s.dmg, s.dir, s.imp) {
            hit_any = true;
        }
        for r in self.rivals.iter_mut() {
            if r.gone || matches!(r.state, RState::Absorbed | RState::Dead) {
                continue;
            }
            let d = (r.chest() - s.at).length();
            if d < s.r + 10.0 {
                let fall = if s.radial { (1.0 - d / (s.r + 10.0)).max(0.2) } else { 1.0 };
                let dir = if s.radial { (r.chest() - s.at).normalize_or(vec2(0.0, -1.0)) } else { s.dir };
                let soaked = r.soak() < 0.5;
                let broke = r.hurt(s.dmg * fall, dir * s.imp * fall + vec2(0.0, -s.lift * fall));
                hit_any = true;
                if soaked {
                    self.fx.push(Fx::Text { at: r.head() - vec2(0.0, 8.0), s: "BLOCKED".into(), t: 0.6, col: 0xa0a0a8 });
                }
                if broke {
                    let at = r.chest();
                    self.slowmo = 0.9;
                    self.slow_k = 0.2;
                    self.impact_at = at;
                    self.impact = 0.08;
                    self.banner = Some((format!("{} IS BROKEN", r.kind.name()), "Get to them. Press E to absorb.".into(), 3.0));
                }
            }
        }
        if hit_any || broken > 30 {
            let (stop, tr) = match s.kind {
                SK::Jab => (0.03, 0.07),
                SK::Cross => (0.04, 0.1),
                SK::Hay => (0.075, 0.24),
                SK::Smash => (0.11, 0.5),
                SK::Slam => (0.09, 0.6),
                SK::Stomp => (0.04, 0.2),
                SK::Land => (0.05, 0.35),
                SK::Ram => (0.0, 0.08),
                SK::WallRun => (0.13, 0.8),
                SK::Club => (0.06, 0.3),
                SK::Arm => (0.04, 0.2),
            };
            if hit_any {
                self.stop(stop);
                self.cues.push(if matches!(s.kind, SK::Jab | SK::Cross) { Cue::Punch(s.at) } else { Cue::PunchHeavy(s.at) });
            }
            self.shake(tr * if hit_any { 1.0 } else { 0.5 });
            self.kick(s.dir, tr * if hit_any { 22.0 } else { 9.0 });
            if matches!(s.kind, SK::Smash | SK::Slam | SK::WallRun) {
                self.zoom = 0.06;
            }
        }
        if matches!(s.kind, SK::Slam | SK::Land | SK::Stomp | SK::WallRun) {
            self.fx.push(Fx::Ring { at: s.at, r: 6.0, max: s.r, t: 0.35, col: 0xd8d0c0 });
            self.cues.push(Cue::Slam(s.at));
            // Dust skirt.
            for _ in 0..(s.r / 3.0) as usize {
                let d = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                self.world.parts_push(Particle { x: s.at.x, y: s.at.y - 2.0, vx: d * self.rng.range(80.0, 400.0), vy: -self.rng.range(10.0, 90.0), col: 0x9a948a, kind: PK::Dust, mat: AIR, life: 0.8 + self.rng.f(), size: 2 });
            }
        }
        if killed > 0 || hit_any {
            self.violence_t = 3.0;
            if !self.player.disguised {
                self.incident(s.at, if killed > 0 { 1.6 } else { 0.9 });
            }
        }
        // The heaviest blows get an impact frame; four or more at once, a beat of slow motion.
        if killed > 0 && matches!(s.kind, SK::Smash | SK::Slam | SK::WallRun) {
            self.impact(s.at, 0.05);
        }
        if killed >= 4 {
            self.slowmo = self.slowmo.max(0.45);
            self.slow_k = self.slow_k.min(0.3);
            self.impact(s.at, 0.06);
        }
        if self.broken_recent > 220.0 {
            self.broken_recent = 0.0;
            self.incident(s.at, 0.8);
        }
        hit_any
    }

    /// Is what's just gone wrong likely to be your doing? (A riot can set off a gas main, or bring
    /// a house down, while you stand about in a coat.)
    fn yours(&self) -> bool {
        !self.player.disguised || self.violence_t > 0.0
    }

    /// Something violent happened at `at`: those who see it are frightened, and the forces that
    /// see it report it on the spot.
    pub(crate) fn incident(&mut self, at: Vec2, sev: f32) {
        self.people.alarm(&self.world, at, 200.0 + sev * 80.0, sev);
        if self.heat.unseen < 1.0 {
            self.heat.add(sev * 4.0, self.player.chest());
        }
    }

    // ------------------------------------------------------------- grabbing

    pub(crate) fn held_requests(&mut self) {
        // A weapon under the cursor or at your feet, if there's nobody you'd rather have.
        if self.player.grab_req && self.grab_arm() {
            self.player.grab_req = false;
        }
        if self.player.grab_req {
            self.player.grab_req = false;
            let hand = self.player.hand();
            let c = self.player.chest();
            // People first.
            let mut best: Option<(usize, f32)> = None;
            for (i, p) in self.people.list.iter().enumerate() {
                if p.gone || p.held {
                    continue;
                }
                let at = if p.ragdoll { p.body.p[CHEST] } else { p.chest() };
                let d = (at - hand).length().min((at - c).length() + 6.0);
                if d < 30.0 {
                    let score = d - if p.alive { 8.0 } else { 0.0 };
                    if best.map(|b| score < b.1).unwrap_or(true) {
                        best = Some((i, score));
                    }
                }
            }
            if let Some((i, _)) = best {
                let p = &mut self.people.list[i];
                p.held = true;
                p.ragdoll = true;
                p.body.asleep = false;
                p.by_player = true;
                self.player.held = Held::Person(i);
                self.player.wall_slams = 0;
                self.player.swings = 0;
                self.player.swing_t = 0.0;
                if p.alive {
                    self.cues.push(Cue::Scream(p.chest(), p.female));
                }
                self.incident(c, 1.0);
            } else if let Some(vi) = self.vehicles.list.iter().position(|v| !v.gone && v.kind != VKind::Heli && v.contains(hand, 10.0)) {
                let v = &mut self.vehicles.list[vi];
                v.state = VState::Held;
                v.vel = Vec2::ZERO;
                v.av = 0.0;
                v.ang = 0.0;
                v.by_player = true;
                v.siren = false;
                self.player.held = Held::Car(vi);
                self.cues.push(Cue::CarHit(hand));
                self.shake(0.15);
                self.incident(c, 1.0);
            } else if self.tear_post(hand) {
                self.player.held = Held::Club { hp: 7 };
                self.cues.push(Cue::Smash(hand, 0.6));
                self.text(hand - vec2(0.0, 20.0), "LAMP POST", 0xd0d0c0);
                self.shake(0.2);
            } else {
                self.cues.push(Cue::Whoosh(hand));
            }
        }
        if self.player.swing_req {
            self.player.swing_req = false;
            self.arm_swing();
            if self.player.swing_t <= 0.0 && matches!(self.player.held, Held::Person(_) | Held::Club { .. }) {
                self.player.swing_t = SWING_T;
                self.player.swing_hit = false;
                self.cues.push(Cue::Whoosh(self.player.chest()));
            }
        }
        if self.player.throw_req {
            self.player.throw_req = false;
            let aim = self.player.aim;
            let pv = self.player.m.vel;
            match self.player.held {
                Held::Arm { .. } => self.arm_throw(),
                Held::Club { .. } => {
                    // Like a spear.
                    let from = self.player.hand();
                    self.pole_n += 1;
                    let v = aim * 1050.0 * self.player.mods.throw + pv * 0.4;
                    self.proj.push(Proj { pos: from, vel: v, kind: ProjK::Pole { id: self.pole_n }, life: 1.6 });
                    self.cues.push(Cue::Whoosh(from));
                }
                Held::Person(i) => {
                    let p = &mut self.people.list[i];
                    p.held = false;
                    p.thrown = 1.4;
                    p.pierced = 0;
                    let v = aim * 1150.0 * self.player.mods.power.sqrt() * self.player.mods.throw + pv * 0.5 + vec2(0.0, -80.0);
                    for k in 0..p.body.p.len() {
                        p.body.o[k] = p.body.p[k] - v * DT;
                    }
                    p.down_t = 0.0;
                    self.cues.push(Cue::Whoosh(self.player.hand()));
                    if p.alive {
                        self.cues.push(Cue::Scream(p.chest(), p.female));
                    }
                }
                Held::Car(vi) => {
                    if let Some(v) = self.vehicles.list.get_mut(vi) {
                        v.state = VState::Loose;
                        v.vel = aim * 950.0 * self.player.mods.throw + pv * 0.4 + vec2(0.0, -60.0);
                        v.av = self.player.facing * 2.5;
                        v.by_player = true;
                    }
                    self.cues.push(Cue::Whoosh(self.player.hand()));
                    self.shake(0.12);
                }
                Held::None => {}
            }
            self.player.held = Held::None;
            self.player.punch_buf = 0.0;
        }
        if self.player.harvest_req {
            self.player.harvest_req = false;
            if let Held::Person(i) = self.player.held {
                self.harvest(i);
            }
        }
        if self.player.slam_held_req {
            self.player.slam_held_req = false;
            let f = self.player.facing;
            let c = self.player.chest();
            let wall = (6..26).map(|d| d as f32).find(|d| self.world.walk_blocked((c.x + f * d) as i32, c.y as i32));
            match self.player.held {
                Held::Person(i) if wall.is_some() => {
                    // Into the wall, and again, and again: you keep hold until the third.
                    let at = vec2(c.x + f * (wall.unwrap() - 2.0), c.y);
                    {
                        let p = &mut self.people.list[i];
                        for k in 0..p.body.p.len() {
                            p.body.p[k] = at + (p.body.p[k] - p.body.p[CHEST]) * 0.7;
                            p.body.o[k] = p.body.p[k] - vec2(f * 700.0, 0.0) * DT;
                        }
                    }
                    let pw = self.player.mods.power;
                    let mut cues = std::mem::take(&mut self.cues);
                    self.people.method = How::Wall;
                    self.people.hurt(i, at, vec2(f * 900.0, -100.0), 110.0 * pw, &mut self.world, &mut cues, true);
                    self.cues = cues;
                    self.world.blast(at.x + f * 4.0, at.y, 7.0, 130.0 * pw, vec2(f * 300.0, 0.0));
                    self.world.crack(at + vec2(f * 6.0, 0.0), vec2(-f, 0.0), 300.0);
                    self.world.splat(at + vec2(f * 4.0, 0.0), 10.0, 220);
                    self.cues.push(Cue::Slam(at));
                    self.stop(0.1);
                    self.shake(0.5);
                    self.zoom = 0.05;
                    self.fx.push(Fx::Ring { at, r: 4.0, max: 50.0, t: 0.25, col: 0xb02020 });
                    self.incident(at, 2.0);
                    self.player.wall_slams += 1;
                    if self.player.wall_slams >= 3 || self.people.list[i].gone {
                        self.people.list[i].held = false;
                        self.player.held = Held::None;
                        self.player.wall_slams = 0;
                    }
                }
                Held::Person(i) => {
                    // Overhead and down into the ground.
                    let at = self.player.m.pos + vec2(f * 14.0, -2.0);
                    {
                        let p = &mut self.people.list[i];
                        p.held = false;
                        for k in 0..p.body.p.len() {
                            p.body.p[k] = at + (p.body.p[k] - p.body.p[CHEST]) * 0.6;
                            p.body.o[k] = p.body.p[k] - vec2(0.0, 900.0) * DT;
                        }
                    }
                    let mut cues = std::mem::take(&mut self.cues);
                    self.people.method = How::Slam;
                    self.people.hurt(i, at, vec2(f * 200.0, 1400.0), 400.0 * self.player.mods.power, &mut self.world, &mut cues, true);
                    self.cues = cues;
                    self.world.blast(at.x, at.y + 2.0, 9.0, 170.0 * self.player.mods.power, vec2(0.0, 300.0));
                    self.world.splat(at, 14.0, 200);
                    self.cues.push(Cue::Slam(at));
                    self.stop(0.12);
                    self.shake(0.6);
                    self.zoom = 0.05;
                    self.player.land_k = 0.8;
                    self.fx.push(Fx::Ring { at, r: 4.0, max: 70.0, t: 0.3, col: 0xb02020 });
                    self.player.held = Held::None;
                    self.incident(at, 2.0);
                }
                Held::Arm { .. } => self.arm_slam(),
                Held::Club { hp } => {
                    // Overhead, down into whatever's in front of you: it costs the post two hits.
                    let at = self.player.m.pos + vec2(f * 22.0, -6.0);
                    let pw = self.player.mods.power;
                    self.resolve(Strike { at, dir: vec2(0.0, 1.0), r: 30.0, cell_r: 9.0, cell_p: 240.0 * pw, dmg: 60.0 * pw, imp: 1000.0, lift: 300.0, kind: SK::Club, radial: true });
                    self.cues.push(Cue::Slam(at));
                    self.shake(0.4);
                    self.player.held = if hp > 2 { Held::Club { hp: hp - 2 } } else { Held::None };
                }
                Held::Car(vi) => {
                    let f = self.player.facing;
                    let at = self.player.m.pos + vec2(f * 36.0, 0.0);
                    if let Some(v) = self.vehicles.list.get_mut(vi) {
                        v.pos = at;
                        v.state = VState::Loose;
                        v.vel = vec2(0.0, 600.0);
                        v.hurt(200.0, vec2(0.0, 0.0), true);
                    }
                    self.player.held = Held::None;
                    let s = Strike { at, dir: vec2(0.0, 1.0), r: 90.0, cell_r: 16.0, cell_p: 240.0, dmg: 60.0, imp: 900.0, lift: 500.0, kind: SK::Slam, radial: true };
                    self.resolve(s);
                }
                Held::None => {}
            }
        }
    }

    fn harvest(&mut self, i: usize) {
        self.digest_person(i);
        self.people.method = How::Harvest;
        self.player.state = PState::Harvest { t: 0.45 };
        let p = &mut self.people.list[i];
        p.held = false;
        let was_alive = p.alive;
        let c = p.body.p[CHEST];
        let f = self.player.facing;
        let mut cues = std::mem::take(&mut self.cues);
        // The killing bite, at the chest: no big shove, so what's left drops where you stand.
        self.people.hurt(i, c, vec2(f * 60.0, 40.0), 70.0, &mut self.world, &mut cues, true);
        // Then tear it apart: arms, legs, head. The limbs go a short way; the trunk stays.
        for b in [7usize, 9, 3, 5, 0] {
            if self.rng.chance(0.85) {
                let p = &mut self.people.list[i];
                if p.body.sever(b) {
                    let (k, ch) = p.body.ends[b];
                    let v = vec2(f * (60.0 + self.rng.f() * 160.0) + self.rng.sym() * 120.0, -160.0 - self.rng.f() * 220.0);
                    p.body.o[ch] = p.body.p[ch] - v * DT;
                    p.body.o[k] = p.body.p[k] - v * 0.8 * DT;
                    let at = p.body.p[k];
                    self.world.spray_blood(at, v.normalize_or(vec2(0.0, -1.0)), 14, 200.0);
                    cues.push(Cue::Sever(at));
                }
            }
        }
        self.cues = cues;
        let p = &mut self.people.list[i];
        p.alive = false;
        p.hp = -1.0;
        p.bleed = 10.0;
        // The trunk slumps at your feet.
        for k in 0..p.body.p.len() {
            if p.body.p[k].distance(c) < 14.0 {
                let q = p.body.p[k];
                p.body.o[k] = q - vec2(f * 20.0, 30.0) * DT;
            }
        }
        // Opened: a pool and what was inside, on the ground where it happened.
        let gx = (c.x + f * 4.0) as i32;
        let gy = self.player.m.pos.y as i32 - 1;
        for k in 0..36 {
            let dx = self.rng.int(-10, 11);
            let m = if k % 3 == 0 { GORE } else { BLOOD };
            self.world.settle_cell(gx + dx, gy, m, 6);
        }
        self.world.gibs(c, vec2(f * 80.0, -120.0), 10, 0x8a1a22);
        self.world.spray_blood(c, vec2(0.0, -1.0), 70, 320.0);
        self.world.spray_blood(c, vec2(-f, -0.3), 30, 260.0);
        self.world.splat(c, 14.0, 200);
        self.world.splat(vec2(c.x, gy as f32), 18.0, 160);
        self.player.bloody = (self.player.bloody + 0.4).min(1.0);
        self.player.hp = (self.player.hp + 26.0 * self.player.mods.harvest).min(self.player.max_hp);
        self.player.feed(if was_alive { 32.0 } else { 16.0 } * self.player.mods.harvest.sqrt());
        self.player.energy = (self.player.energy + 15.0).min(100.0);
        self.player.held = Held::None;
        if was_alive {
            self.stats.harvested += 1;
            self.stats.souls += 4;
            self.text(c - vec2(0.0, 16.0), "+4 SOULS", 0x60e0d0);
        }
        self.cues.push(Cue::Splat(c));
        self.stop(0.1);
        self.shake(0.35);
        self.incident(c, 2.0);
    }

    /// Blood on you fades slowly, and washes off in rain or standing water.
    fn step_blood(&mut self, dt: f32) {
        let pl = &mut self.player;
        if pl.bloody <= 0.0 {
            return;
        }
        let c = pl.chest();
        let wet = self.world.get(c.x as i32, c.y as i32 + 6) == WATER || self.world.get(pl.m.pos.x as i32, pl.m.pos.y as i32 - 3) == WATER;
        let open_sky = self.rain > 0.05 && !self.world.indoors_at(c.x as i32, c.y as i32);
        let k = 0.004 + if open_sky { self.rain * 0.12 } else { 0.0 } + if wet { 0.6 } else { 0.0 };
        pl.bloody = (pl.bloody - k * dt).max(0.0);
    }

    /// Where a swing has got to: the angle from straight up (0) round through in front (pi/2),
    /// eased; None when not swinging.
    pub fn swing_angle(&self) -> Option<f32> {
        if self.player.swing_t <= 0.0 {
            return None;
        }
        let k = 1.0 - self.player.swing_t / super::arsenal::swing_dur(self.player.held);
        let e = 1.0 - (1.0 - k) * (1.0 - k);
        Some(-0.7 + 3.0 * e)
    }

    /// The swing connects: everyone in the arc in front of you.
    fn swing_strike(&mut self) {
        if let Held::Arm { .. } = self.player.held {
            self.arm_strike();
            return;
        }
        let club = matches!(self.player.held, Held::Club { .. });
        let f = self.player.facing;
        let c = self.player.chest();
        let fwd = vec2(f, 0.15).normalize();
        let (reach, r) = if club { (32.0, 34.0) } else { (26.0, 28.0) };
        let at = c + fwd * reach;
        let pw = self.player.mods.power;
        let s = if club {
            Strike { at, dir: fwd, r, cell_r: 8.0, cell_p: 220.0 * pw, dmg: 40.0 * pw, imp: 1050.0, lift: 260.0, kind: SK::Club, radial: false }
        } else {
            Strike { at, dir: fwd, r, cell_r: 6.0, cell_p: 160.0 * pw, dmg: 28.0 * pw, imp: 850.0, lift: 260.0, kind: SK::Club, radial: false }
        };
        // Whoever it catches goes the way it's swung, not out from the middle of it.
        let hit = self.resolve(s);
        match self.player.held {
            Held::Person(i) => {
                // The body in your hand takes it too, and on the fourth swing it comes apart.
                self.player.swings += 1;
                let bc = self.people.list[i].body.p[CHEST];
                let mut cues = std::mem::take(&mut self.cues);
                self.people.method = How::Club;
                let last = self.player.swings >= 4;
                let dmg = if last { 320.0 } else if hit { 30.0 } else { 12.0 };
                self.people.hurt(i, bc, fwd * 400.0, dmg, &mut self.world, &mut cues, true);
                self.cues = cues;
                self.world.spray_blood(bc, fwd, 18, 260.0);
                if last || self.people.list[i].gone {
                    self.people.list[i].held = false;
                    self.player.held = Held::None;
                    self.player.swings = 0;
                    self.text(bc - vec2(0.0, 16.0), "WORN OUT", 0xe06040);
                }
            }
            Held::Club { hp } => {
                if hit {
                    if hp <= 1 {
                        self.player.held = Held::None;
                        let tip = self.player.chest() + fwd * 30.0;
                        for k in 0..14 {
                            let v = vec2(self.rng.sym() * 220.0, -self.rng.f() * 260.0);
                            self.world.parts_push(Particle { x: tip.x, y: tip.y, vx: v.x, vy: v.y, col: if k % 3 == 0 { 0xffe8a0 } else { 0x6a7078 }, kind: PK::Spark, mat: AIR, life: 0.5, size: 1 });
                        }
                        self.cues.push(Cue::Smash(tip, 0.5));
                        self.text(tip - vec2(0.0, 14.0), "SNAPPED", 0xd0d0c0);
                    } else {
                        self.player.held = Held::Club { hp: hp - 1 };
                    }
                }
            }
            _ => {}
        }
    }

    /// Is there still a lamp at `lp` to shine?
    pub fn lamp_lit(&self, lp: Vec2) -> bool {
        let (x, y) = (lp.x as i32, lp.y as i32);
        (-6..=6).any(|dy| (-4..=4).any(|dx| self.world.get(x + dx, y + dy) == LAMP))
    }

    /// Rip a lamp post out of the pavement near `hand`: the pole and its head come away whole.
    fn tear_post(&mut self, hand: Vec2) -> bool {
        let (hx, hy) = (hand.x as i32, hand.y as i32);
        let mut seed = None;
        'find: for dy in -40..=40 {
            for dx in -14..=14 {
                if self.world.get(hx + dx, hy + dy) == POST {
                    seed = Some((hx + dx, hy + dy));
                    break 'find;
                }
            }
        }
        let Some(seed) = seed else { return false };
        // See how much there is before touching it: a bench leg is not a club.
        let mut stack = vec![seed];
        let mut cells: Vec<(i32, i32)> = Vec::new();
        while let Some((x, y)) = stack.pop() {
            let m = self.world.get(x, y);
            if (m != POST && m != LAMP) || cells.len() > 260 || cells.contains(&(x, y)) {
                continue;
            }
            cells.push((x, y));
            for ax in -1..=1 {
                for ay in -1..=1 {
                    stack.push((x + ax, y + ay));
                }
            }
        }
        if cells.len() <= 20 {
            return false;
        }
        for (x, y) in cells {
            self.world.set(x, y, AIR);
        }
        true
    }

    pub(crate) fn step_held(&mut self, dt: f32) {
        // A swing lands about a third of the way round.
        if let Some(a) = self.swing_angle() {
            if !self.player.swing_hit && a > if let Held::Arm { .. } = self.player.held { 1.35 } else { 0.9 } {
                self.player.swing_hit = true;
                self.swing_strike();
            }
        }
        match self.player.held {
            Held::Person(i) => {
                let f = self.player.facing;
                let hand = match self.swing_angle() {
                    // Round in an arc over your shoulder and down in front.
                    Some(a) => self.player.chest() + vec2(a.sin() * f, -a.cos()) * 18.0,
                    None => self.player.chest() + vec2(f * 11.0, -4.0) + self.player.aim * 4.0,
                };
                let mut imps = std::mem::take(&mut self.imps);
                imps.clear();
                let p = &mut self.people.list[i];
                if p.gone {
                    self.player.held = Held::None;
                } else {
                    p.body.step(&self.world, G_BODY * self.world.grav_k, dt, Some((NECK, hand)), &mut imps);
                }
                // Dragged along a wall or the road at speed: ground down.
                let sp = self.player.speed();
                let scrape = imps.iter().copied().max_by(|a, b| a.speed.partial_cmp(&b.speed).unwrap());
                // Walls and ceilings grind; the floor under your feet only does in the air (so you
                // can still sprint with someone in your hand).
                let scrape = scrape.filter(|im| im.at.y < self.player.m.pos.y - 6.0 || !self.player.m.on_ground);
                if let (Some(im), true) = (scrape, sp > RUN * 1.2 && !self.people.list[i].gone) {
                    let at = im.at;
                    let mut cues = std::mem::take(&mut self.cues);
                    self.people.method = How::Grind;
                    let dmg = sp * 0.55 * dt * self.player.mods.power;
                    self.people.hurt(i, at, self.player.m.vel * 0.05, dmg, &mut self.world, &mut cues, true);
                    self.cues = cues;
                    self.world.splat(at, 2.5, 90);
                    self.world.blast(at.x - im.dir.x * 2.0, at.y - im.dir.y * 2.0, 2.5, 95.0, Vec2::ZERO);
                    self.world.spray_blood(at, -self.player.m.vel.normalize_or_zero(), 2, 120.0);
                    if self.tick % 6 == 0 {
                        self.cues.push(Cue::Grind(at));
                        self.shake(0.05);
                    }
                    if self.tick % 30 == 0 {
                        self.text(at - vec2(0.0, 12.0), "GRIND", 0xe06040);
                    }
                }
                let p = &mut self.people.list[i];
                if !p.gone {
                    // Struggle.
                    if p.alive && self.rng.chance(0.1) {
                        let k = self.rng.int(LKNEE as i32, NP as i32) as usize;
                        let v = vec2(self.rng.sym() * 200.0, self.rng.sym() * 200.0);
                        p.body.o[k] = p.body.p[k] - v * DT;
                    }
                }
                self.imps = imps;
            }
            Held::Car(vi) => {
                let top = self.player.m.pos - vec2(0.0, PH as f32 + 2.0);
                if let Some(v) = self.vehicles.list.get_mut(vi) {
                    if v.gone {
                        self.player.held = Held::None;
                    } else {
                        v.pos = top;
                        v.ang = self.player.m.vel.x * -0.0004;
                    }
                }
                self.hold_x = top.x;
            }
            Held::None | Held::Club { .. } | Held::Arm { .. } => {}
        }
    }

    // --------------------------------------------------------------- powers

    /// Energy cost, cooldown (s) for a power at upgrade tier `t`.
    pub fn power_cost(k: RKind, t: u8) -> (f32, f32) {
        let t = t as f32;
        match k {
            RKind::Paragon => (32.0, 6.5 - t),
            RKind::Bulwark => (45.0, 8.0 - t),
            RKind::Blitz => (50.0, 16.0 - 2.0 * t),
            RKind::Lumen => (0.0, 0.0),
            RKind::Gravitas => (50.0, 10.0 - t),
            RKind::Static => (30.0, 4.5 - 0.5 * t),
            RKind::Riptide => (45.0, 9.0 - t),
            RKind::Regal => (60.0, 22.0 - 3.0 * t),
            RKind::Pontifex => (40.0, 8.0 - t),
            RKind::Prime | RKind::Warden | RKind::Hale | RKind::Handler => (60.0, 10.0),
        }
    }

    pub fn tier(&self, k: RKind) -> u8 {
        k.slot().map(|s| self.power_tiers[s]).unwrap_or(0)
    }

    /// Seconds left before power `k` can be used again.
    pub fn cooldown(&self, k: RKind) -> f32 {
        k.slot().map(|s| self.power_cd[s]).unwrap_or(0.0)
    }

    fn use_power(&mut self, k: RKind) {
        self.people.method = How::Power;
        if matches!(k, RKind::Warden | RKind::Hale | RKind::Prime | RKind::Lumen | RKind::Handler) {
            return;
        }
        let tier = self.tier(k);
        let tf = tier as f32;
        let (cost, cd) = Self::power_cost(k, tier);
        if self.cooldown(k) > 0.0 {
            let at = self.player.head() - vec2(0.0, 10.0);
            self.text(at, "RECHARGING", 0x808080);
            return;
        }
        if self.player.energy < cost && self.rules.blood_price && self.player.hp > cost * 0.6 + 10.0 {
            self.player.hp -= cost * 0.6;
            self.player.energy += cost;
            let at = self.player.head() - vec2(0.0, 10.0);
            self.text(at, "BLOOD PRICE", 0xc02020);
        }
        if self.player.energy < cost {
            let at = self.player.head() - vec2(0.0, 10.0);
            self.text(at, "SPENT", 0x808080);
            return;
        }
        self.player.energy -= cost;
        self.player.energy_delay = 1.6;
        if let Some(s) = k.slot() {
            self.power_cd[s] = cd.max(1.0);
        }
        self.reveal();
        let c = self.player.chest();
        let pw = self.player.mods.power;
        match k {
            RKind::Paragon => {
                // Sonic clap: a sphere of sound, through walls and in the air. Stomp is a shove at
                // your feet; this is crowd control at range. Everyone in reach goes down and drops
                // their gun, heads go up close, glass goes, cars and aircraft are knocked about, and
                // a supe winding up is broken out of it.
                let r = (190.0 + 30.0 * tf) * self.loud();
                let close = 42.0 + 6.0 * tf;
                self.cues.push(Cue::Sonic(c));
                self.fx.push(Fx::Ring { at: c, r: 6.0, max: r, t: 0.32, col: 0xf4f8ff });
                self.fx.push(Fx::Ring { at: c, r: 4.0, max: r * 0.6, t: 0.5, col: 0x8090b0 });
                self.fx.push(Fx::Flash { at: c, r: 34.0, t: 0.12 });
                self.flash = 0.3;
                self.impact(c, 0.05);
                self.shatter_glass(c, r * 0.85);
                // A little cell damage right around you, no more: it's sound, not a bomb.
                let broken = self.world.blast(c.x, c.y, 9.0 + 2.0 * tf, 120.0 * pw, Vec2::ZERO);
                self.broken_recent += broken as f32;
                let mut cues = std::mem::take(&mut self.cues);
                let mut dropped = Vec::new();
                for i in 0..self.people.list.len() {
                    let p = &self.people.list[i];
                    if p.gone || p.held {
                        continue;
                    }
                    let d = (p.chest() - c).length();
                    if d > r {
                        continue;
                    }
                    let f = 1.0 - d / r;
                    let dir = (p.chest() - c).normalize_or(vec2(0.0, -1.0));
                    let imp = dir * (520.0 + 900.0 * f) + vec2(0.0, -260.0 - 200.0 * f);
                    let (at, dmg) = if d < close { (p.head(), 90.0 * pw) } else { (p.chest(), (12.0 + 34.0 * f) * pw * (1.0 + 0.2 * tf)) };
                    if let Some(w) = p.weapon() {
                        if matches!(w, Weapon::Pistol | Weapon::Rifle) {
                            dropped.push(Pickup { pos: p.chest(), vel: dir * 220.0 + vec2(0.0, -180.0), weapon: w, ammo: if w == Weapon::Rifle { 30 } else { 12 } });
                        }
                    }
                    self.people.hurt(i, at, imp, dmg, &mut self.world, &mut cues, true);
                    let p = &mut self.people.list[i];
                    p.disarmed |= p.role.is_force() && p.role != Role::Sonic;
                    p.fear = 3.0;
                    p.down_t = 0.0;
                }
                self.cues = cues;
                self.pickups.extend(dropped);
                self.people.shake_morale(c, r, 0.4, &self.world);
                for v in self.vehicles.list.iter_mut() {
                    if v.gone || v.state == VState::Held {
                        continue;
                    }
                    let d = (v.center() - c).length();
                    if d < r {
                        let f = 1.0 - d / r;
                        let dir = (v.center() - c).normalize_or(vec2(0.0, -1.0));
                        v.hurt((20.0 + 40.0 * f) * pw, dir * (300.0 + 500.0 * f) + vec2(0.0, -200.0 * f), true);
                        if matches!(v.kind, VKind::Heli | VKind::Jet) {
                            // The rotor or the engine chokes: it spins.
                            v.av += dir.x.signum() * (2.5 + 2.0 * f);
                            v.state = VState::Loose;
                        }
                    }
                }
                for rv in self.rivals.iter_mut() {
                    if !rv.fighting() || rv.dormant.is_some() {
                        continue;
                    }
                    let d = (rv.chest() - c).length();
                    if d < r {
                        let dir = (rv.chest() - c).normalize_or(vec2(0.0, -1.0));
                        let winding = matches!(rv.state, RState::Windup { .. });
                        rv.hurt(28.0 * pw * (1.0 + 0.2 * tf), dir * 500.0);
                        if winding || tier >= 2 {
                            // Caught mid-breath: the move is gone and the guard with it.
                            rv.state = RState::Knocked { t: 0.5 };
                            rv.stagger = rv.stagger.max(1.0 + 0.2 * tf);
                            rv.guard_t = 0.0;
                            rv.m.vel = dir * 380.0 + vec2(0.0, -160.0);
                        }
                    }
                }
                self.shake(0.55);
            }
            RKind::Bulwark => {
                // Quake: two fault lines run out along the ground.
                let y = self.player.m.pos.y;
                for d in [-1.0, 1.0] {
                    self.waves.push(Wave { x: self.player.m.pos.x, y, dir: d, t: 0.0, life: 0.34 + 0.06 * tf, kind: 0 });
                }
                self.cues.push(Cue::Rumble(c, 0.8));
                self.shake(0.4);
                self.resolve(Strike { at: self.player.m.pos, dir: vec2(0.0, 1.0), r: 50.0, cell_r: 10.0, cell_p: 150.0 * pw, dmg: 20.0, imp: 700.0, lift: 550.0, kind: SK::Slam, radial: true });
            }
            RKind::Blitz => {
                self.time_bend = 3.0 + tf;
                self.cues.push(Cue::Sonic(c));
                self.fx.push(Fx::Ring { at: c, r: 300.0, max: 4.0, t: 0.4, col: 0xf0e040 });
            }
            RKind::Gravitas => {
                // A well at the aim point: everything loose rises, then comes down hard.
                let to = self.player.aim_pt - c;
                let at = c + to.normalize_or(vec2(self.player.facing, 0.0)) * to.length().min(180.0 + 30.0 * tf);
                self.wells.push(Well { at, t: 0.0, r: 90.0 + 15.0 * tf, k: pw * (1.0 + 0.25 * tf) });
                self.cues.push(Cue::Rumble(at, 0.6));
                self.fx.push(Fx::Ring { at, r: 100.0, max: 6.0, t: 0.6, col: 0xa070ff });
            }
            RKind::Static => {
                self.chain_lightning(c, 4 + tier as usize, (40.0 + 8.0 * tf) * pw);
            }
            RKind::Riptide => {
                let f = self.player.facing;
                self.waves.push(Wave { x: self.player.m.pos.x + f * 10.0, y: self.player.m.pos.y, dir: f, t: 0.0, life: 0.35 + 0.07 * tf, kind: 1 });
                self.flood(self.player.m.pos + vec2(f * 16.0, -3.0), f, 160 + 40 * tier as usize);
                self.cues.push(Cue::Water(c));
            }
            RKind::Regal => {
                self.divine_t = 3.0 + tf;
                self.player.iframes = self.player.iframes.max(self.divine_t);
                self.fx.push(Fx::Ring { at: c, r: 4.0, max: 60.0, t: 0.5, col: 0xe0c050 });
                self.cues.push(Cue::Absorb(c));
                let at = self.player.head() - vec2(0.0, 14.0);
                self.text(at, "DIVINE RIGHT", 0xe0c050);
            }
            RKind::Pontifex => {
                // A cone of fire where you aim.
                let dir = (self.player.aim_pt - c).normalize_or(vec2(self.player.facing, 0.0));
                let len = 150.0 + 25.0 * tf;
                for k in 0..9 {
                    let a = (k as f32 - 4.0) * 0.07;
                    let d = dir.rotate(Vec2::from_angle(a));
                    let (end, _) = self.cut_ray(c, d, len, 1.5, 40.0, true, 0.0);
                    let mut q = c;
                    while (q - c).length() < (end - c).length() {
                        q += d * 6.0;
                        if self.rng.chance(0.35) {
                            self.world.ignite(q.x as i32, q.y as i32, 1);
                        }
                    }
                }
                for p in self.people.list.iter_mut().filter(|p| !p.gone && !p.held) {
                    let v = p.chest() - c;
                    if v.length() < len && v.normalize_or_zero().dot(dir) > 0.93 {
                        p.burning = 4.0;
                        p.by_player = true;
                        p.how = How::Fire;
                    }
                }
                for r in self.rivals.iter_mut().filter(|r| r.fighting()) {
                    let v = r.chest() - c;
                    if v.length() < len && v.normalize_or_zero().dot(dir) > 0.9 {
                        r.hurt(50.0 * pw, dir * 300.0);
                    }
                }
                self.fx.push(Fx::Flash { at: c + dir * 30.0, r: 30.0, t: 0.15 });
                self.cues.push(Cue::Fire(c + dir * 40.0));
            }
            RKind::Lumen | RKind::Prime | RKind::Warden | RKind::Hale | RKind::Handler => {}
        }
    }

    /// Every pane of glass within `r` of `c` bursts outward.
    fn shatter_glass(&mut self, c: Vec2, r: f32) {
        let gr = r as i32;
        let (cx, cy) = (c.x as i32, c.y as i32);
        let mut any = false;
        for y in (cy - gr).max(0)..(cy + gr).min(self.world.h) {
            for x in (cx - gr).max(0)..(cx + gr).min(self.world.w) {
                if self.world.mat[self.world.idx(x, y)] == GLASS && ((x - cx) * (x - cx) + (y - cy) * (y - cy)) < gr * gr {
                    self.world.blast(x as f32, y as f32, 1.0, 50.0, (vec2(x as f32, y as f32) - c).normalize_or_zero() * 400.0);
                    any = true;
                }
            }
        }
        if any {
            self.cues.push(Cue::Glass(c));
        }
    }

    /// The sound barrier breaking, and blows landed from past it.
    fn supersonic_events(&mut self) {
        if self.player.boomed {
            let c = self.player.chest();
            self.cues.push(Cue::Boom(c));
            self.fx.push(Fx::Ring { at: c, r: 6.0, max: 170.0, t: 0.45, col: 0xf0f4ff });
            self.fx.push(Fx::Ring { at: c, r: 4.0, max: 90.0, t: 0.28, col: 0xffffff });
            self.boom_fx = 0.5;
            self.boom_at = c;
            self.shake(0.5);
            self.flash = self.flash.max(0.18);
            self.hitstop = self.hitstop.max(0.05);
            self.shatter_glass(c, 130.0);
            // Those underneath are thrown flat by it.
            self.people.method = How::Power;
            let mut cues = std::mem::take(&mut self.cues);
            for i in 0..self.people.list.len() {
                let p = &self.people.list[i];
                if p.gone || p.held || !p.alive {
                    continue;
                }
                let d = (p.chest() - c).length();
                if d < 140.0 {
                    let dir = (p.chest() - c).normalize_or(vec2(0.0, 1.0));
                    self.people.hurt(i, p.chest(), dir * 420.0 + vec2(0.0, -180.0), 4.0, &mut self.world, &mut cues, true);
                }
            }
            self.cues = cues;
            self.people.shake_morale(c, 260.0, 0.3, &self.world);
            self.text(c - vec2(0.0, 26.0), "SONIC BOOM", 0xf0f4ff);
            self.tip(tip::BOOM, "Past the sound barrier: punch or dive now and it all goes into the blow.");
        }
        if let Some((at, k)) = self.player.super_hit {
            self.cues.push(Cue::SuperHit(at));
            self.impact(at, 0.09 + 0.05 * k);
            self.shake(0.75 * k.min(1.3));
            let along = at - self.player.chest();
            self.kick(along, 14.0 * k.min(1.1));
            self.slowmo = self.slowmo.max(0.35);
            self.fx.push(Fx::Ring { at, r: 4.0, max: 110.0 * k, t: 0.35, col: 0xffe8d8 });
            self.fx.push(Fx::Ring { at, r: 2.0, max: 60.0 * k, t: 0.22, col: 0xc01424 });
            self.fx.push(Fx::Flash { at, r: 40.0 * k, t: 0.12 });
            self.shatter_glass(at, 70.0 * k);
            // Anyone in the blow's path gets it on the lens.
            if self.people.list.iter().any(|p| !p.gone && (p.chest() - at).length() < 46.0 * k) {
                self.lens_blood = 1.0;
                self.lens_seed = self.lens_seed.wrapping_add(7919);
                self.player.bloody = (self.player.bloody + 0.3).min(1.0);
            }
            self.text(at - vec2(0.0, 30.0), "SUPERSONIC", 0xffd060);
        }
    }

    /// Lightning from you to the nearest target, then on to the next nearest.
    pub(crate) fn chain_lightning(&mut self, from: Vec2, hops: usize, dmg: f32) {
        self.people.method = How::Power;
        let mut at = from;
        let mut hit_people: Vec<usize> = Vec::new();
        let mut hit_rivals: Vec<usize> = Vec::new();
        let mut hit_vehicles: Vec<usize> = Vec::new();
        let mut cues = std::mem::take(&mut self.cues);
        // A wet target carries the bolt further.
        let mut wet_from = false;
        for hop in 0..hops {
            let reach = if hop == 0 { 200.0 } else if wet_from { 170.0 } else { 100.0 };
            let mut best: Option<(u8, usize, Vec2, f32)> = None;
            for (i, p) in self.people.list.iter().enumerate() {
                if !p.alive || p.gone || p.held || hit_people.contains(&i) {
                    continue;
                }
                let d = (p.chest() - at).length();
                if d < reach && best.map(|b| d < b.3).unwrap_or(true) && self.world.line_of_sight(at, p.chest()) {
                    best = Some((0, i, p.chest(), d));
                }
            }
            for (i, r) in self.rivals.iter().enumerate() {
                if !r.fighting() || r.dormant.is_some() || hit_rivals.contains(&i) {
                    continue;
                }
                let d = (r.chest() - at).length();
                if d < reach && best.map(|b| d < b.3).unwrap_or(true) {
                    best = Some((1, i, r.chest(), d));
                }
            }
            for (i, v) in self.vehicles.list.iter().enumerate() {
                if v.gone || v.exploded || v.state == VState::Held || hit_vehicles.contains(&i) {
                    continue;
                }
                let d = (v.center() - at).length();
                if d < reach && best.map(|b| d < b.3).unwrap_or(true) {
                    best = Some((2, i, v.center(), d));
                }
            }
            let Some((kind, i, to, _)) = best else { break };
            // A jagged bolt.
            let mut a = at;
            for s in 1..=6 {
                let f = s as f32 / 6.0;
                let b = at + (to - at) * f + if s < 6 { vec2(self.rng.sym() * 6.0, self.rng.sym() * 6.0) } else { Vec2::ZERO };
                self.fx.push(Fx::Tracer { a, b, t: 0.18, col: 0xa0c8ff });
                a = b;
            }
            match kind {
                0 => {
                    hit_people.push(i);
                    let wet = self.people.list[i].wet > 0.0;
                    wet_from = wet;
                    let d = if wet { dmg * 2.0 } else { dmg };
                    self.people.hurt(i, to, (to - at).normalize_or_zero() * 300.0 + vec2(0.0, -150.0), d, &mut self.world, &mut cues, true);
                    if wet {
                        self.fx.push(Fx::Flash { at: to, r: 16.0, t: 0.1 });
                    }
                }
                1 => {
                    wet_from = false;
                    hit_rivals.push(i);
                    self.rivals[i].hurt(dmg * 1.4, (to - at).normalize_or_zero() * 300.0);
                }
                _ => {
                    wet_from = false;
                    hit_vehicles.push(i);
                    self.vehicles.list[i].hurt(dmg * 1.5, vec2(0.0, -80.0), true);
                }
            }
            cues.push(Cue::Lightning(to));
            at = to;
        }
        self.cues = cues;
        self.flash = self.flash.max(0.2);
    }

    /// Pour water out at `at`, flowing toward `dir`.
    pub fn flood(&mut self, at: Vec2, dir: f32, n: usize) {
        for k in 0..n {
            let x = at.x as i32 + (dir * (k % 40) as f32) as i32;
            let y = at.y as i32 - (k / 40) as i32;
            if self.world.inb(x, y) && self.world.get(x, y) == AIR {
                self.world.set(x, y, WATER);
            }
        }
    }

    fn lance(&mut self) {
        self.people.method = How::Power;
        let tf = self.tier(RKind::Lumen) as f32;
        let from = self.player.head() + vec2(self.player.facing * 3.0, 0.0);
        let dir = (self.player.aim_pt - from).normalize_or(vec2(self.player.facing, 0.0));
        self.reveal();
        let len = 280.0 + 40.0 * tf;
        let (end, _) = self.cut_ray(from, dir, len, 2.5, (135.0 + 25.0 * tf) * self.player.mods.power, true, 20.0 + 5.0 * tf);
        self.beams.retain(|b| b.owner != BeamOwner::Player);
        self.beams.push(Beam { from, ang: dir.y.atan2(dir.x), a1: 0.0, t: 0.0, dur: DT * 2.0, owner: BeamOwner::Player, dodged: true, hit_player: true, end });
        if self.tick % 6 == 0 {
            self.cues.push(Cue::Laser(from));
        }
        self.shake(0.03);
        self.violence_t = 3.0;
    }

    /// Burn along a ray: cuts cells, sets fire, cuts people, and hits anything in the air.
    /// `pdmg` is the damage to a person per touch (0: just set them alight). Returns where it stopped.
    fn cut_ray(&mut self, from: Vec2, dir: Vec2, len: f32, r: f32, power: f32, by_player: bool, pdmg: f32) -> (Vec2, bool) {
        let mut p = from;
        let mut cues = std::mem::take(&mut self.cues);
        let mut steps = 0;
        let mut end = from + dir * len;
        let mut stopped = false;
        while (p - from).length() < len {
            p += dir * 3.0;
            steps += 1;
            let m = self.world.get(p.x as i32, p.y as i32);
            if kind(m) == Kind::Solid || kind(m) == Kind::Prop || kind(m) == Kind::Powder {
                self.world.blast(p.x, p.y, r, power, dir * 100.0);
                if self.rng.chance(0.12) {
                    self.world.ignite(p.x as i32, p.y as i32, 2);
                }
                if mat(m).tough > power {
                    end = p;
                    stopped = true;
                    break;
                }
            }
            if steps % 2 == 0 {
                for i in 0..self.people.list.len() {
                    let q = &self.people.list[i];
                    if q.gone || q.held {
                        continue;
                    }
                    let near = q.body.p[q.body.nearest(p)];
                    if (near - p).length() < 5.0 {
                        if pdmg > 0.0 {
                            self.people.hurt(i, near, dir * 200.0, pdmg, &mut self.world, &mut cues, by_player);
                        }
                        self.people.list[i].burning = 2.0;
                    }
                }
            }
            // Helicopters, jets, anything with a hull.
            if steps % 3 == 0 && by_player {
                let mut hit = false;
                for v in self.vehicles.list.iter_mut() {
                    if v.gone || v.state == VState::Held || v.exploded && !v.kind.flies() {
                        continue;
                    }
                    if v.contains(p, 1.0) {
                        v.hurt(DT * 160.0 * self.player.mods.power, dir * 20.0, true);
                        if v.kind.flies() && self.rng.chance(0.3) {
                            self.world.parts_push(Particle { x: p.x, y: p.y, vx: self.rng.sym() * 120.0, vy: -self.rng.f() * 120.0, col: 0xffe8a0, kind: PK::Spark, mat: AIR, life: 0.25, size: 1 });
                        }
                        hit = true;
                    }
                }
                if hit && pdmg > 0.0 {
                    end = p;
                    stopped = true;
                    break;
                }
            }
        }
        self.cues = cues;
        if by_player {
            for r in self.rivals.iter_mut() {
                if r.fighting() && super::body::seg_dist(r.chest(), from, end) < 10.0 {
                    r.hurt(DT * 110.0 * self.player.mods.power, dir * 40.0);
                }
            }
        }
        (end, stopped)
    }

    fn step_waves(&mut self, dt: f32) {
        self.people.method = How::Power;
        let mut ws = std::mem::take(&mut self.waves);
        for w in ws.iter_mut() {
            let before = w.x;
            w.t += dt;
            w.x += w.dir * if w.kind == 1 { 420.0 } else { 600.0 } * dt;
            // Find the surface under the front.
            let mut y = w.y as i32 - 30;
            while y < self.world.h - 4 && !self.world.walk_blocked(w.x as i32, y) {
                y += 1;
            }
            w.y = y as f32;
            if (w.x / 12.0) as i32 != (before / 12.0) as i32 {
                let tf = self.tier(if w.kind == 1 { RKind::Riptide } else { RKind::Bulwark }) as f32;
                let s = if w.kind == 1 {
                    // Undertow: a sideways surge that sweeps people off their feet, no cell damage.
                    Strike { at: vec2(w.x, w.y - 10.0), dir: vec2(w.dir, -0.2).normalize(), r: 34.0, cell_r: 0.0, cell_p: 0.0, dmg: 14.0 + 5.0 * tf, imp: 1100.0, lift: 240.0, kind: SK::Stomp, radial: false }
                } else {
                    Strike { at: vec2(w.x, w.y), dir: vec2(w.dir, -1.0).normalize(), r: 30.0, cell_r: 8.0, cell_p: (130.0 + 25.0 * tf) * self.player.mods.power, dmg: 20.0 * (1.0 + 0.25 * tf), imp: 700.0, lift: 720.0, kind: SK::Stomp, radial: true }
                };
                if w.kind == 1 {
                    for p in self.people.list.iter_mut().filter(|p| (p.x - w.x).abs() < 40.0 && (p.y - w.y).abs() < 50.0) {
                        p.wet = p.wet.max(8.0);
                        p.burning = 0.0;
                    }
                }
                self.resolve(s);
            }
        }
        ws.retain(|w| w.t < w.life);
        self.waves = ws;
    }

    /// Gravity wells: lift, hold, then drop.
    /// Gas mains go off in a chain: each blast breaks the pipe further along, which queues the
    /// next. Valves (gaps in the main) stop it. The gasholder goes up all at once.
    fn step_gas(&mut self, dt: f32) {
        for d in self.gas_done.iter_mut() {
            d.1 += dt;
        }
        self.gas_done.retain(|d| d.1 < 4.0);
        let mut due = Vec::new();
        self.gas_q.retain_mut(|q| {
            q.1 -= dt;
            if q.1 <= 0.0 {
                due.push((q.0, q.2));
                false
            } else {
                true
            }
        });
        let yours = self.yours();
        for (at, big) in due {
            if big {
                // Burn away the whole tank so it only goes once, then the fireball.
                let (ax, ay) = (at.x as i32, at.y as i32);
                let mut sum = Vec2::ZERO;
                let mut n = 0.0;
                for y in (ay - 260).max(0)..(ay + 260).min(self.world.h) {
                    for x in (ax - 200).max(0)..(ax + 200).min(self.world.w) {
                        if self.world.get(x, y) == GASTANK {
                            sum += vec2(x as f32, y as f32);
                            n += 1.0;
                            let i = self.world.idx(x, y);
                            self.world.mat[i] = if self.rng.chance(0.3) { FIRE } else { AIR };
                            self.world.shade[i] = 200;
                            self.world.wake(x, y);
                        }
                    }
                }
                let c = if n > 0.0 { sum / n } else { at };
                self.explode(c, 80.0, 700.0, yours);
                for k in 0..6 {
                    let off = vec2(self.rng.sym() * 70.0, self.rng.sym() * 90.0);
                    self.gas_q.push((c + off, 0.25 + k as f32 * 0.18, false));
                }
                self.gas_done.push((c, 0.0));
                self.slowmo = self.slowmo.max(0.8);
                self.banner = Some(("THE GASHOLDER GOES UP".into(), "Somebody will call this a leak.".into(), 3.0));
                self.news_once("gasholder", "GASWORKS FIREBALL SEEN FROM SPACE: 'ROUTINE', SAYS COUNCIL");
                self.heat.add(60.0, c);
            } else {
                self.explode(at, 13.0, 220.0, yours);
                self.world.ignite(at.x as i32, at.y as i32 - 10, 3);
                self.news_once("gas", "STREET EXPLODES: 'DEFINITELY A GAS LEAK', SAY ENGINEERS");
            }
        }
    }

    /// After cells break near the Halo's skin: is there now a hole right through it?
    fn check_breach(&mut self, at: Vec2) {
        let Some((top, bottom)) = self.world.space else { return };
        let gy = self.world.ground_y;
        let skins = [(top, top + gen::HALO_SKIN, vec2(0.0, -1.0)), (gy, bottom, vec2(0.0, 1.0))];
        for (y0, y1, out) in skins {
            if (at.y - (y0 + y1) as f32 * 0.5).abs() > 40.0 {
                continue;
            }
            let hole = (-30..=30).map(|dx| at.x as i32 + dx).find(|x| (y0..y1).all(|y| !self.world.body_blocked(*x, y)));
            if let Some(x) = hole {
                let p = vec2(x as f32, (y0 + y1) as f32 * 0.5);
                if self.breaches.iter().any(|b| (b.at - p).length() < 80.0) {
                    continue;
                }
                self.breaches.push(Breach { at: p, out, t: 0.0 });
                self.cues.push(Cue::GasLeak(p));
                self.cues.push(Cue::Explosion(p, 0.4));
                self.fx.push(Fx::Ring { at: p, r: 120.0, max: 4.0, t: 0.5, col: 0xc0d8ff });
                self.banner = Some(("HULL BREACH".into(), "Everything goes out the hole.".into(), 2.5));
                self.shake(0.5);
                self.news_once("breach", "DECON PLATFORM 'EXPERIENCING TECHNICAL DIFFICULTIES'");
                self.heat.add(25.0, p);
            }
        }
    }

    /// Breaches drag everything loose toward them and out; anyone past the hull is spaced.
    fn step_breaches(&mut self, dt: f32) {
        let Some((top, bottom)) = self.world.space else { return };
        for b in self.breaches.iter_mut() {
            b.t += dt;
        }
        self.breaches.retain(|b| b.k() > 0.0);
        let bs = self.breaches.clone();
        for b in bs.iter() {
            let k = b.k();
            // People: off their feet, then down the pipe.
            for p in self.people.list.iter_mut().filter(|p| !p.gone && !p.held) {
                let c = p.chest();
                let d = b.at - c;
                let len = d.length();
                if len > 320.0 {
                    continue;
                }
                if !p.ragdoll {
                    if len < 220.0 * k {
                        p.ragdoll = true;
                        p.down_t = 0.0;
                        p.by_player = true;
                    } else {
                        continue;
                    }
                }
                // Close to the hole the rush squeezes them through it, even pinned to the hull beside it.
                let squeeze = if len < 60.0 { b.out * 3600.0 * k * (1.0 - len / 60.0).max(0.3) } else { Vec2::ZERO };
                let pull = d.normalize_or_zero() * k * 5200.0 / (1.0 + len / 90.0) + squeeze;
                for i in 0..p.body.p.len() {
                    p.body.o[i] -= pull * dt * DT;
                }
            }
            // Debris and spray.
            for q in self.world.parts.iter_mut() {
                let d = b.at - vec2(q.x, q.y);
                let len = d.length();
                if len < 260.0 {
                    let v = d.normalize_or_zero() * k * 1800.0 / (1.0 + len / 50.0) * dt;
                    q.vx += v.x;
                    q.vy += v.y;
                }
            }
            // You (you're strong, but not that strong) and the supes.
            let d = b.at - self.player.chest();
            if d.length() < 260.0 && self.player.alive() {
                self.player.m.vel += d.normalize_or_zero() * k * 2200.0 / (1.0 + d.length() / 70.0) * dt;
            }
            for r in self.rivals.iter_mut().filter(|r| r.fighting()) {
                let d = b.at - r.chest();
                if d.length() < 260.0 {
                    r.m.vel += d.normalize_or_zero() * k * 800.0 / (1.0 + d.length() / 60.0) * dt;
                }
            }
            // Loose rubble near the hole goes too.
            if self.rng.chance(0.5 * k) {
                let x = b.at.x as i32 + self.rng.int(-20, 21);
                for y in (b.at.y as i32 - 30)..(b.at.y as i32 + 30) {
                    let m = self.world.get(x, y);
                    if kind(m) == Kind::Powder || kind(m) == Kind::Liquid {
                        self.world.set(x, y, AIR);
                        self.world.parts_push(Particle { x: x as f32, y: y as f32, vx: self.rng.sym() * 40.0, vy: 0.0, col: rgb(mat(m).color), kind: PK::Debris, mat: AIR, life: 3.0, size: 1 });
                        break;
                    }
                }
            }
        }
        // Past the hull: no air, no way back.
        let mut cues = std::mem::take(&mut self.cues);
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            if p.gone || !p.alive {
                continue;
            }
            let c = if p.ragdoll { p.body.p[CHEST] } else { p.chest() };
            if c.y < top as f32 - 4.0 || c.y > bottom as f32 + 4.0 {
                let by = p.by_player;
                self.people.method = How::Spaced;
                self.people.hurt(i, c, Vec2::ZERO, 9999.0, &mut self.world, &mut cues, by);
                if by {
                    self.stats.spaced += 1;
                    self.text(c, "SPACED", 0xc0d8ff);
                }
            }
        }
        self.cues = cues;
    }

    fn step_wells(&mut self, dt: f32) {
        if self.wells.is_empty() {
            return;
        }
        self.people.method = How::Power;
        let mut ws = std::mem::take(&mut self.wells);
        let mut cues = std::mem::take(&mut self.cues);
        for w in ws.iter_mut() {
            w.t += dt;
            let lifting = w.t < 1.1;
            for i in 0..self.people.list.len() {
                let p = &mut self.people.list[i];
                if p.gone || p.held {
                    continue;
                }
                let d = p.chest() - w.at;
                if d.length() > w.r {
                    continue;
                }
                if !p.ragdoll {
                    p.ragdoll = true;
                    p.down_t = 0.0;
                    p.by_player = true;
                    p.how = How::Power;
                }
                for k in 0..p.body.p.len() {
                    let v = if lifting { (w.at - vec2(0.0, 30.0) - p.body.p[k]) * 2.5 } else { vec2(0.0, 1500.0 * w.k) };
                    p.body.o[k] = p.body.p[k] - v * DT;
                }
                if !lifting && w.t - dt < 1.1 {
                    p.thrown = 1.0;
                }
            }
            for v in self.vehicles.list.iter_mut() {
                if v.gone || v.state == VState::Held {
                    continue;
                }
                if (v.center() - w.at).length() < w.r {
                    v.state = VState::Loose;
                    v.by_player = true;
                    v.vel = if lifting { (w.at - vec2(0.0, 20.0) - v.center()) * 2.0 } else { vec2(0.0, 1200.0) };
                    v.av = 1.5;
                }
            }
            if !lifting && w.t - dt < 1.1 {
                cues.push(Cue::Slam(w.at));
            }
        }
        ws.retain(|w| w.t < 1.4);
        self.wells = ws;
        self.cues = cues;
    }

    // ------------------------------------------------------------- absorb

    /// Recall: the ship comes down for you. How depends on who's watching.
    pub fn call_ship(&mut self) {
        if self.extract.is_some() || self.end.is_some() || !self.player.alive() || self.ship_is_waiting() {
            return;
        }
        let c = self.player.chest();
        let rival = self.rivals.iter().position(|r| r.fighting() && r.dormant.is_none() && (r.chest() - c).length() < 700.0);
        let air = self.vehicles.list.iter().any(|v| !v.gone && !v.exploded && matches!(v.kind, VKind::Heli | VKind::Jet) && (v.center() - c).length() < 1200.0);
        let kind = if rival.is_some() {
            Exfil::Bell
        } else if self.heat.stars >= 4 || (air && self.heat.stars >= 1) {
            Exfil::Hot
        } else if self.heat.stars >= 1 {
            Exfil::Guns
        } else {
            Exfil::Quiet
        };
        // From whichever side has more sky.
        let side = if c.x > self.world.w as f32 * 0.5 { 1.0 } else { -1.0 };
        let pos = c + vec2(-side * 720.0, if self.district == District::Orbit { -100.0 } else { -320.0 });
        self.extract = Some(Extract { kind, t: 0.0, pos, vel: Vec2::ZERO, side, grabbed: false, lift: 0.0, at: self.player.m.pos, fire_t: 0.0, hit: 0.0, smoke: false, rival, said: 0 });
        self.player.iframes = self.player.iframes.max(kind.beats().3 + 1.0);
        self.cues.push(if kind == Exfil::Quiet { Cue::Sonic(pos) } else { Cue::Jet(c) });
        let (head, line) = match kind {
            Exfil::Quiet => ("SHIP INBOUND", 0x40e0c8),
            Exfil::Guns => ("SHIP INBOUND: GUNS HOT", 0x40e0c8),
            Exfil::Bell => ("SHIP INBOUND: HOLD ON", 0xffd060),
            Exfil::Hot => ("HOT EXTRACTION", 0xff5040),
        };
        self.text(c - vec2(0.0, 36.0), head, line);
    }

    /// The ship's run: in, its business (guns, a snatch), the grab, and away.
    fn step_extract(&mut self, dt: f32) {
        let Some(mut e) = self.extract else { return };
        e.t += dt;
        let (arrive, grab, leave, end) = e.kind.beats();
        let c = self.player.chest();
        let orbit = self.district == District::Orbit;
        let under = self.underground();
        let hover = match e.kind {
            Exfil::Quiet => 62.0,
            Exfil::Guns => 96.0,
            Exfil::Bell => 118.0,
            Exfil::Hot => 104.0,
        };
        let anchor = if e.grabbed { e.at - vec2(0.0, 19.0) } else { c };
        let mut over = anchor - vec2(0.0, hover);
        if orbit {
            over.y = over.y.max(gen::HALO_CEIL as f32 + 24.0);
        } else if under {
            // Down as far as the street, and a shaft cut the rest of the way.
            over.y = over.y.min(self.world.road_y as f32 - 66.0);
        }
        let prev = e.pos;
        if e.t < arrive {
            // In on a long swoop, slowing as it arrives.
            let k = e.t / arrive;
            let k = 1.0 - (1.0 - k) * (1.0 - k);
            let start = anchor + vec2(-e.side * 720.0, if orbit { -hover } else { -320.0 });
            e.pos = start.lerp(over, k);
        } else if e.t < leave {
            let tgt = over + vec2(0.0, (e.t * 3.0).sin() * 3.0);
            e.pos += (tgt - e.pos) * (dt * 6.0).min(1.0);
        } else {
            // Away, harder every moment.
            let k = ((e.t - leave) / (end - leave)).min(1.0);
            let dir = if orbit { vec2(e.side, -0.05) } else if e.kind == Exfil::Quiet { vec2(e.side, -0.45) } else { vec2(e.side * 0.6, -1.0) }.normalize();
            e.pos += dir * (180.0 + 1500.0 * k * k) * dt;
        }
        e.vel = if dt > 0.0 { (e.pos - prev) / dt } else { e.vel };
        let gun = e.pos + vec2(e.side * 30.0, 9.0);
        // The grab.
        if !e.grabbed && e.t >= grab {
            e.grabbed = true;
            e.at = self.player.m.pos;
            self.player.drop_held();
            self.player.flying = false;
            self.player.state = PState::Clash;
            self.cues.push(Cue::Absorb(c));
            // A roof in the way comes off.
            let belly = e.pos + vec2(0.0, 12.0);
            if !self.world.line_of_sight(c - vec2(0.0, 22.0), belly) {
                let mut y = c.y - 22.0;
                while y > belly.y {
                    let n = self.world.blast(c.x, y, if under { 15.0 } else { 9.0 }, 500.0, vec2(0.0, -300.0));
                    self.broken_recent += n as f32;
                    y -= 8.0;
                }
                self.cues.push(Cue::Smash(c, 1.0));
            }
            if e.kind == Exfil::Bell {
                // The last blow lands where you were.
                if let Some(ri) = e.rival.filter(|ri| *ri < self.rivals.len()) {
                    let r = &mut self.rivals[ri];
                    r.state = RState::Recover { t: 1.4 };
                    let at = e.at;
                    let n = self.world.blast(at.x, at.y, 22.0, 520.0, vec2(0.0, 200.0));
                    self.broken_recent += n as f32;
                    self.fx.push(Fx::Ring { at, r: 6.0, max: 150.0, t: 0.45, col: 0xffe0c0 });
                    self.cues.push(Cue::Slam(at));
                    self.shake(0.9);
                    let rh = self.rivals[ri].chest() - vec2(0.0, 30.0);
                    self.text(rh, "MISSED", 0xffd060);
                }
            }
        }
        if e.grabbed {
            let lift_time = if e.kind == Exfil::Bell { 0.14 } else { (leave - grab).max(0.1) };
            e.lift = ((e.t - grab) / lift_time).min(1.0);
            let k = e.lift * e.lift * (3.0 - 2.0 * e.lift);
            let aboard = e.pos + vec2(0.0, 30.0);
            self.player.m.pos = e.at.lerp(aboard, k);
            self.player.m.vel = Vec2::ZERO;
            self.player.iframes = self.player.iframes.max(1.0);
        }
        e.fire_t -= dt;
        e.hit = (e.hit - dt).max(0.0);
        match e.kind {
            Exfil::Quiet => {
                // Heads turn up after it.
                if e.t > arrive - 0.4 {
                    let sp = e.pos;
                    let mut lookers: Vec<usize> = Vec::new();
                    for (i, p) in self.people.list.iter_mut().enumerate() {
                        if p.standing() && !p.role.is_force() && (p.x - sp.x).abs() < 520.0 {
                            p.act = Act::Stare;
                            p.t = 3.0;
                            p.vx = 0.0;
                            p.facing = (sp.x - p.x).signum();
                            lookers.push(i);
                        }
                    }
                    // The nearest say something.
                    let at = e.at;
                    lookers.sort_by(|a, b| (self.people.list[*a].x - at.x).abs().total_cmp(&(self.people.list[*b].x - at.x).abs()));
                    if (e.said == 0 && e.t > grab + 0.25) || (e.said == 1 && e.t > grab + 0.9) {
                        let n = if e.said == 0 { 3 } else { 1 };
                        for (k, i) in lookers.iter().take(n).enumerate() {
                            let h = self.people.list[*i].head() - vec2(0.0, 12.0);
                            let line = if e.said == 0 { ["?", "??", "?!"][k] } else { "WHAT WAS THAT?" };
                            self.text(h, line, 0xe8e4d8);
                        }
                        e.said += 1;
                    }
                }
            }
            Exfil::Guns => {
                if e.t > arrive - 0.5 && e.t < grab && e.fire_t <= 0.0 {
                    e.fire_t = 0.12;
                    self.ship_shoot(gun, c, 380.0, false);
                }
            }
            Exfil::Hot => {
                if e.t > 0.4 && e.t < grab + 0.3 && e.fire_t <= 0.0 {
                    e.fire_t = 0.09;
                    self.ship_shoot(gun, c, 420.0, true);
                }
                // Everything shoots back.
                if e.t > 0.6 && e.t < end && self.tick % 8 == 0 {
                    let from = self.people.list.iter().filter(|p| p.standing() && p.role.is_force() && (p.chest() - e.pos).length() < 600.0).map(|p| p.chest()).nth((self.tick / 8) as usize % 4).unwrap_or(e.pos + vec2(self.rng.sym() * 300.0, 260.0));
                    let miss = vec2(self.rng.sym() * 40.0, self.rng.sym() * 24.0);
                    self.fx.push(Fx::Tracer { a: from, b: e.pos + miss, t: 0.08, col: 0xffd080 });
                    self.fx.push(Fx::Flash { at: e.pos + miss * 1.2, r: 7.0, t: 0.08 });
                    e.hit = 0.06;
                }
                if !e.smoke && e.t > leave + 0.3 {
                    // Hit on the way out: it only just makes it.
                    e.smoke = true;
                    e.hit = 0.5;
                    let at = e.pos + vec2(-e.side * 20.0, 4.0);
                    self.fx.push(Fx::Flash { at, r: 30.0, t: 0.2 });
                    self.fx.push(Fx::Ring { at, r: 4.0, max: 70.0, t: 0.35, col: 0xffa040 });
                    self.cues.push(Cue::Explosion(at, 0.7));
                    self.shake(0.8);
                    self.text(at - vec2(0.0, 20.0), "HULL BREACHED", 0xff5040);
                }
                if e.smoke && self.tick % 2 == 0 {
                    let at = e.pos + vec2(-e.side * 22.0, 2.0);
                    let v = -e.vel * 0.1;
                    let col = if self.rng.chance(0.3) { 0xff9030 } else { 0x302c2c };
                    self.world.parts_push(Particle { x: at.x, y: at.y, vx: v.x + self.rng.sym() * 20.0, vy: v.y - 20.0, col, kind: PK::Smoke, mat: AIR, life: 1.0 + self.rng.f(), size: 3 });
                }
            }
            Exfil::Bell => {
                if let Some(ri) = e.rival.filter(|ri| *ri < self.rivals.len()) {
                    if !e.grabbed && e.t > 0.55 && self.rivals[ri].fighting() {
                        // It goes for the kill: a huge, slow wind-up, coming on.
                        let r = &mut self.rivals[ri];
                        let d = c.x - r.m.pos.x;
                        r.facing = d.signum();
                        r.state = RState::Windup { t: 4.0, mv: Move::Charge };
                        r.m.vel.x = if d.abs() > 26.0 { d.signum() * 120.0 } else { 0.0 };
                        // Power gathering into it: rings closing in, the ground shaking.
                        if self.tick % 7 == 0 {
                            let rc = self.rivals[ri].chest();
                            self.fx.push(Fx::Ring { at: rc, r: 46.0, max: 4.0, t: 0.3, col: 0xff7040 });
                            self.shake(0.12);
                        }
                    }
                    if e.t > grab - 0.3 && e.t < grab + 0.2 {
                        self.slowmo = self.slowmo.max(0.05);
                        self.slow_k = 0.35;
                    }
                }
            }
        }
        if e.t >= end {
            self.end = Some(End::Recall);
        }
        self.extract = Some(e);
    }

    /// The ship's gun: aircraft first if `air`, then the forces nearest you.
    fn ship_shoot(&mut self, from: Vec2, near: Vec2, reach: f32, air: bool) {
        if air {
            if let Some(i) = self.vehicles.list.iter().position(|v| !v.gone && !v.exploded && matches!(v.kind, VKind::Heli | VKind::Jet) && (v.center() - near).length() < 1100.0) {
                let to = self.vehicles.list[i].center();
                self.fx.push(Fx::Tracer { a: from, b: to, t: 0.1, col: 0x60f0d8 });
                self.vehicles.list[i].hurt(90.0, (to - from).normalize_or_zero() * 120.0, false);
                self.fx.push(Fx::Flash { at: to, r: 10.0, t: 0.08 });
                self.cues.push(Cue::Cannon(from));
                return;
            }
        }
        let targets: Vec<usize> = self.people.list.iter().enumerate().filter(|(_, p)| p.alive && !p.gone && !p.held && p.role.is_force() && (p.chest() - near).length() < reach).map(|(i, _)| i).collect();
        if targets.is_empty() {
            return;
        }
        let i = targets[(self.tick as usize / 3) % targets.len()];
        let to = self.people.list[i].chest() + vec2(self.rng.sym() * 3.0, self.rng.sym() * 4.0);
        self.fx.push(Fx::Tracer { a: from, b: to, t: 0.1, col: 0x60f0d8 });
        self.people.method = How::Other;
        let mut cues = std::mem::take(&mut self.cues);
        self.people.hurt(i, to, (to - from).normalize_or_zero() * 520.0, 70.0, &mut self.world, &mut cues, false);
        self.cues = cues;
        self.cues.push(Cue::Cannon(from));
    }

    /// Take hold of a broken supe and finish it by hand.
    fn start_finisher(&mut self, ri: usize) {
        let rc = self.rivals[ri].m.pos;
        let side = if (rc.x - self.player.m.pos.x).abs() < 1.0 { self.player.facing } else { (rc.x - self.player.m.pos.x).signum() };
        // Square up at arm's length, if there's room.
        let x = rc.x - side * 15.0;
        if !self.world.walk_blocked(x as i32, self.player.m.pos.y as i32 - 12) {
            self.player.m.pos.x = x;
        }
        self.player.facing = side;
        self.player.m.vel = Vec2::ZERO;
        self.player.flying = false;
        self.player.iframes = self.player.iframes.max(FIN_BLOW + 1.5);
        self.player.state = PState::Clash;
        self.rivals[ri].quiet = true;
        self.rivals[ri].m.vel = Vec2::ZERO;
        self.finisher = Some(Finisher { ri, t: 0.0, hits: 0, next: FIN_FLURRY, gap: 0.2, side });
        self.cues.push(Cue::Whoosh(self.player.chest()));
        self.cues.push(Cue::Rumble(self.player.chest(), 0.5));
    }

    /// The finisher, beat by beat. The world holds still around it; blood and dust drift.
    fn step_finisher(&mut self) {
        let Some(mut f) = self.finisher else { return };
        let ri = f.ri;
        if ri >= self.rivals.len() || self.rivals[ri].gone {
            self.finisher = None;
            self.player.state = PState::Free;
            return;
        }
        f.t += DT;
        let c = self.player.chest();
        let head = self.rivals[ri].m.pos - vec2(0.0, self.rivals[ri].m.h as f32 * 0.55);
        // Frame the two of them, close.
        let mid = (c + head) * 0.5;
        let (vw, vh) = (crate::VIEW_W as f32, crate::VIEW_H as f32);
        self.cam.x += (mid.x - self.cam.x) * 0.15;
        self.cam.y += (mid.y - 10.0 - self.cam.y) * 0.15;
        // Zoomed in, less of the frame shows: the camera may sit nearer the edges.
        let zk = 1.0 + self.zoom.max(0.0);
        self.cam.x = self.cam.x.clamp(vw * 0.5 / zk + 2.0, self.world.w as f32 - vw * 0.5 / zk - 2.0);
        self.cam.y = self.cam.y.clamp(vh * 0.5 - 40.0, self.world.h as f32 - vh * 0.5 / (1.0 + self.zoom.max(0.0)) - 2.0);
        self.rivals[ri].hit_flash = (self.rivals[ri].hit_flash - DT).max(0.0);
        let want = if f.t < FIN_CLOSE { 0.25 + 0.15 * (f.t / FIN_CLOSE) } else if f.t < FIN_WIND { 0.0 } else { 0.45 };
        self.zoom += (want - self.zoom) * 0.25;
        // Dust and blood drift in slow motion.
        if self.tick % 3 == 0 {
            self.world.step();
        }
        self.step_fx(DT);
        let dir = vec2(f.side, 0.0);
        if f.t >= f.next && f.t < FIN_CLOSE {
            // A blow of the flurry: the head snaps back, blood, the ground cracks under them.
            let heavy = f.hits % 4 == 3;
            f.hits += 1;
            f.next += f.gap;
            f.gap = (f.gap * 0.84).max(0.055);
            let up = if f.hits % 2 == 0 { -0.15 } else { 0.1 };
            self.player.state = PState::Punch { t: 0.07, kind: if heavy { 2 } else { f.hits % 2 }, hit: true, dir: vec2(f.side, up).normalize() };
            let (_, _, skin) = self.rivals[ri].kind.colors();
            let r = &mut self.rivals[ri];
            r.hit_flash = 0.08;
            r.m.vel = Vec2::ZERO;
            self.world.spray_blood(head, dir + vec2(0.0, -0.3), if heavy { 30 } else { 12 }, if heavy { 340.0 } else { 220.0 });
            if heavy {
                self.world.gibs(head, dir * 160.0, 3, skin);
                self.world.crack(self.player.m.pos + vec2(f.side * 8.0, 1.0), vec2(f.side, 1.0).normalize(), 90.0);
                self.cues.push(Cue::PunchHeavy(head));
                self.cues.push(Cue::Bone(head));
                self.shake(0.45);
                self.hitstop = 0.05;
            } else {
                self.cues.push(Cue::Punch(head));
                self.shake(0.22);
            }
            self.fx.push(Fx::Flash { at: head, r: if heavy { 14.0 } else { 8.0 }, t: 0.05 });
            self.player.bloody = (self.player.bloody + 0.05).min(1.0);
            self.style.add_bonus(15.0);
        } else if f.t < FIN_CLOSE {
            // Between blows the fist comes back.
            if let PState::Punch { t, kind, hit, dir } = self.player.state {
                self.player.state = PState::Punch { t: (t + DT).min(0.14), kind, hit, dir };
            }
        }
        if f.t >= FIN_CLOSE && f.t - DT < FIN_CLOSE {
            // The cut to the close-up: a held breath.
            self.cues.push(Cue::Rumble(c, 1.0));
            self.player.state = PState::Clash;
        }
        if f.t >= FIN_WIND && f.t < FIN_BLOW {
            // Drawn all the way back.
            self.player.state = PState::Charge { t: (f.t - FIN_WIND) * 3.0 };
            self.player.facing = f.side;
            if f.t - DT < FIN_WIND {
                self.cues.push(Cue::Whoosh(c));
            }
        }
        if f.t >= FIN_BLOW {
            self.finisher = None;
            self.final_blow(ri, f.side);
            return;
        }
        self.finisher = Some(f);
    }

    /// The last blow: it goes through the supe and out the other side.
    fn final_blow(&mut self, ri: usize, side: f32) {
        let r = &self.rivals[ri];
        let at = r.chest();
        let (_, _, skin) = r.kind.colors();
        let dir = vec2(side, -0.15).normalize();
        self.player.state = PState::Smash { t: 0.1, k: 1.0, dir, hit: true };
        self.impact(at, 0.22);
        self.hitstop = self.hitstop.max(0.08);
        self.shake(1.0);
        self.flash = self.flash.max(0.5);
        self.fin_out = 0.6;
        self.cues.push(Cue::SuperHit(at));
        self.cues.push(Cue::Splat(at));
        self.fx.push(Fx::Ring { at, r: 6.0, max: 220.0, t: 0.5, col: 0xffe8d8 });
        self.fx.push(Fx::Ring { at, r: 4.0, max: 120.0, t: 0.35, col: 0xc01424 });
        self.fx.push(Fx::Flash { at, r: 60.0, t: 0.15 });
        // Out the other side: a cone of the supe, and of whatever stood behind it.
        self.world.gibs(at, dir * 700.0, 60, skin);
        self.world.spray_blood(at, dir, 220, 620.0);
        self.world.spray_blood(at, -dir, 40, 200.0);
        self.world.splat(at, 20.0, 240);
        let broken = self.world.blast(at.x + side * 30.0, at.y, 16.0, 420.0, dir * 500.0);
        self.broken_recent += broken as f32;
        self.shatter_glass(at, 180.0);
        self.lens_blood = 1.0;
        self.lens_seed = self.lens_seed.wrapping_add(104729);
        self.player.bloody = 1.0;
        // The shock throws the street flat.
        self.people.method = How::Power;
        let mut cues = std::mem::take(&mut self.cues);
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            if p.gone || p.held {
                continue;
            }
            let d = (p.chest() - at).length();
            if d < 160.0 {
                let dd = (p.chest() - at).normalize_or(vec2(side, -0.3));
                let behind = dd.dot(dir) > 0.7 && d < 120.0;
                self.people.hurt(i, p.chest(), dd * (500.0 + if behind { 900.0 } else { 0.0 }) + vec2(0.0, -220.0), if behind { 200.0 } else { 6.0 }, &mut self.world, &mut cues, true);
            }
        }
        self.cues = cues;
        self.people.shake_morale(at, 420.0, 0.9, &self.world);
        self.absorb(ri);
    }

    fn absorb(&mut self, ri: usize) {
        let k = self.rivals[ri].kind;
        if matches!(k, RKind::Hale | RKind::Handler) {
            let at = self.rivals[ri].chest();
            self.rivals[ri].state = RState::Dead;
            self.rivals[ri].gone = true;
            self.player.state = PState::Harvest { t: 0.9 };
            self.player.feed(80.0);
            self.player.hp = self.player.max_hp;
            self.world.gibs(at, vec2(0.0, -300.0), 50, 0xd8c0b0);
            self.world.spray_blood(at, vec2(0.0, -1.0), 140, 400.0);
            self.world.splat(at, 18.0, 230);
            self.cues.push(Cue::Absorb(at));
            self.stats.souls += 80;
            self.stats.defeated.push(k);
            self.slowmo = 1.5;
            self.slow_k = 0.25;
            self.zoom = 0.12;
            self.flash = 0.6;
            self.shake(0.8);
            self.banner = Some(("DIRECTOR HALE".into(), "+80 souls".into(), 3.5));
            self.news_once("hale", "DECON DIRECTOR KILLED: DEP TOWER 'LOST'");
            return;
        }
        if k == RKind::Warden {
            // No power in a machine: tear the pilot out and eat.
            let at = self.rivals[ri].chest();
            self.rivals[ri].state = RState::Dead;
            self.rivals[ri].gone = true;
            self.player.state = PState::Harvest { t: 0.6 };
            self.player.feed(50.0);
            self.player.hp = (self.player.hp + self.player.max_hp * 0.35).min(self.player.max_hp);
            self.world.gibs(at, vec2(0.0, -260.0), 30, 0xc89878);
            self.world.spray_blood(at, vec2(0.0, -1.0), 80, 340.0);
            self.world.splat(at, 12.0, 200);
            self.cues.push(Cue::Splat(at));
            self.stats.souls += 15;
            self.stats.wardens += 1;
            self.digest(super::life::diet::Organ::Warden, at);
            self.player.bloody = (self.player.bloody + 0.5).min(1.0);
            self.text(at - vec2(0.0, 20.0), "+15 SOULS", 0x60e0d0);
            self.stop(0.1);
            self.shake(0.5);
            self.news_once("warden", "DECON WARDEN PROGRAMME 'UNDER REVIEW'");
            return;
        }
        self.rivals[ri].state = RState::Absorbed;
        self.player.feed(60.0);
        self.player.state = PState::Absorb { t: 1.5 };
        self.player.iframes = 2.0;
        self.slowmo = 1.5;
        self.slow_k = 0.25;
        self.zoom = 0.12;
        self.cues.push(Cue::Absorb(self.rivals[ri].chest()));
        let at = self.rivals[ri].chest();
        let (_, _, skin) = k.colors();
        self.world.gibs(at, vec2(0.0, -200.0), 40, skin);
        self.world.spray_blood(at, vec2(0.0, -1.0), 120, 380.0);
        self.world.splat(at, 16.0, 220);
        self.rivals[ri].gone = true;
        self.fx.push(Fx::Ring { at, r: 4.0, max: 120.0, t: 0.8, col: 0x40e0c8 });
        self.flash = 0.8;
        self.shake(0.8);
        self.player.hp = self.player.max_hp;
        self.player.energy = 100.0;
        self.stats.absorbed.push(k);
        self.digest(super::life::diet::Organ::Supe, at);
        self.player.bloody = 1.0;
        self.stats.souls += 50;
        self.tip(tip::TROPHY, "I've kept a piece of them for you to wear. It's up here, with the jars.");
        if !self.powers.contains(&k) && k != RKind::Prime {
            self.powers.push(k);
            self.power_sel = self.powers.len() - 1;
            self.new_absorbed.push(k);
            self.banner = Some((format!("ABSORBED: {}", k.name()), format!("New power: {}", k.power()), 4.0));
            self.power_card = 8.0;
        } else {
            self.banner = Some((format!("ABSORBED: {}", k.name()), "+50 souls".into(), 3.0));
        }
        self.news_once("absorb", "SUPE FEARED DEAD: DEP 'NOT CONFIRMING' GRUESOME FOOTAGE");
        self.heat.points *= 0.6;
    }

    // ----------------------------------------------------------- the street

    /// What they write under the clip: what's in it, if anything stands out, or else the usual.
    pub fn caption(&self, k: usize) -> &'static str {
        let s = &self.stats;
        let c = self.player.chest();
        let kneeling = self.people.list.iter().filter(|p| p.alive && p.act == Act::Surrender && (p.chest() - c).length() < 400.0).count();
        let mut seen: Vec<&'static str> = Vec::new();
        if self.rivals.iter().any(|r| !r.gone && r.dormant.is_none() && (r.m.pos - c).length() < 500.0) {
            seen.extend(["TWO of them. there's TWO", "the supe is LOSING"]);
        }
        if matches!(self.player.held, crate::sim::player::Held::Club { .. }) {
            seen.push("it's got a LAMP POST");
        }
        if kneeling >= 2 {
            seen.extend(["the police are KNEELING", "they've given up. they've actually given up"]);
        }
        if !self.player.m.on_ground && self.world.surface_below(c.x as i32, c.y as i32, 120).is_none() {
            seen.push("it can FLY??");
        }
        if s.toppled > 0 {
            seen.push("that building was there this morning");
        }
        if s.harvested > 0 {
            seen.push("it just ATE him");
        }
        if self.heat.stars >= 4 {
            seen.push("they sent the ARMY. it's not helping");
        }
        if s.cars > 2 {
            seen.push("that was my CAR");
        }
        if seen.is_empty() || k % 4 == 0 { CAPTIONS[k % CAPTIONS.len()] } else { seen[(k / 4) % seen.len()] }
    }

    fn on_people(&mut self, e: PEvent) {
        match e {
            PEvent::Surrendered { at } => {
                let k = (self.tick as usize + at.x as usize) % BEGGING.len();
                // Staggered, so a squad breaking at once doesn't print over itself.
                let lift = 22.0 + (at.x as i32 / 8 % 3) as f32 * 9.0;
                self.text(at - vec2(0.0, lift), BEGGING[k], 0xe8e4d8);
                self.tip(tip::SURRENDER, "Their nerve broke. Some surrenders are real. Some are waiting for your back.");
            }
            PEvent::Posted { at, id } => {
                // Up online. Now everyone knows where you are, and what you look like.
                let k = (id as usize).wrapping_mul(2654435761) >> 7;
                let caption = self.caption(k);
                let reach = self.clip_reach() * (400.0 + 300.0 * self.heat.stars as f32 + 40.0 * (self.stats.civ_kills + self.stats.force_kills).min(50) as f32);
                self.feed.push(Post { handle: HANDLES[(k / 7) % HANDLES.len()].into(), caption: caption.into(), views: 0.0, rate: reach, t: 0.0 });
                if self.feed.len() > 8 {
                    self.feed.remove(0);
                }
                self.heat.add(16.0, self.player.chest());
                self.stats.posts += 1;
                self.text(at - vec2(0.0, 20.0), "POSTED", 0x80c0ff);
                self.tip(tip::FEED, "Someone filmed you and posted it. Get to the ones holding phones up first.");
            }
            PEvent::Blow { at, dir, dmg } => {
                if self.player.hurt(dmg, vec2(dir * 40.0, 0.0)) {
                    self.cues.push(Cue::Punch(at));
                    self.shake(0.08);
                }
            }
            PEvent::Deleted { at } => {
                self.text(at - vec2(0.0, 20.0), "DELETED", 0x80c0ff);
                self.style.add_bonus(30.0);
            }
            PEvent::Reaching { at } => {
                self.text(at - vec2(0.0, 22.0), "...", 0xffb040);
                self.cues.push(Cue::Reach(at));
            }
            PEvent::Caught { at } => {
                let s = ["NOTHING! IT'S NOTHING!", "JUST- SCRATCHING-", "NO NO NO NO"][(self.tick % 3) as usize];
                self.text(at - vec2(0.0, 22.0), s, 0xe8e4d8);
            }
            PEvent::Betrayed { at } => {
                self.text(at - vec2(0.0, 22.0), "NOW!", 0xff6040);
            }
            PEvent::Dropped { at, weapon } => {
                self.pickups.push(Pickup { pos: at, vel: vec2(self.rng.sym() * 60.0, -90.0), weapon, ammo: if weapon == Weapon::Rifle { 30 } else { 12 } });
            }
            PEvent::Through { at, n } => {
                self.shake(0.15 + 0.05 * n as f32);
                self.stop(0.03);
                if n >= 2 {
                    let s = if n >= 3 { "THROUGH THREE WALLS" } else { "THROUGH TWO WALLS" };
                    self.text(at - vec2(0.0, 18.0), s, 0xffd060);
                    self.style.add_bonus(60.0 * n as f32);
                }
            }
            PEvent::Shot { from, dir, weapon } if weapon == Weapon::Net && self.heat.stars >= 3 && self.rng.chance(0.3) => {
                // A flashbang instead of the net, lobbed.
                let v = vec2(dir.x * 300.0, -220.0 + dir.y * 120.0);
                self.proj.push(Proj { pos: from, vel: v, kind: ProjK::Flash, life: 1.1 });
                self.cues.push(Cue::Whoosh(from));
                self.text(from - vec2(0.0, 20.0), "FLASH OUT!", 0xd06020);
            }
            PEvent::Shot { from, dir, weapon } => {
                let (vel, kind, cue) = match weapon {
                    Weapon::Pistol => (1500.0, ProjK::Bullet { dmg: 3.0 }, Cue::Pistol(from)),
                    Weapon::Rifle => (1800.0, ProjK::Bullet { dmg: 3.5 }, Cue::Rifle(from)),
                    Weapon::Rocket => (420.0, ProjK::Rocket, Cue::Explosion(from, 0.2)),
                    Weapon::Net => (520.0, ProjK::Net, Cue::Net(from)),
                    Weapon::Sonic => (560.0, ProjK::Pulse, Cue::Sonic(from)),
                };
                let life = if kind == ProjK::Pulse { 0.38 } else { 2.5 };
                self.proj.push(Proj { pos: from, vel: dir * vel, kind, life });
                self.fx.push(Fx::Flash { at: from, r: 6.0, t: 0.05 });
                self.cues.push(cue);
            }
            PEvent::Called { at, sev } => {
                self.heat.add(10.0 + sev * 14.0, if self.player.disguised { at } else { self.player.chest() });
                self.news_once("call", "RESIDENTS REPORT 'SOMETHING' IN THE STREET");
            }
            PEvent::Killed { role, by_player, at, how } => {
                // The ones who saw it lose their nerve, more so when it's one of their own and
                // more so again when it's ugly.
                let ugly = matches!(how, How::Smash | How::Wall | How::Crush | How::Grind | How::Harvest | How::Execution | How::Slam | How::WallRun);
                let shock = match (role.is_force(), ugly) {
                    (true, true) => 0.6,
                    (true, false) => 0.4,
                    (false, true) => 0.12,
                    (false, false) => 0.05,
                };
                self.people.shake_morale(at, 340.0, shock, &self.world);
                // Somebody's phone caught it.
                if by_player && self.cam_bonus_t > 3.0 && self.people.list.iter().any(|p| p.alive && p.act == Act::Film && (p.chest() - at).length() < 380.0) {
                    self.cam_bonus_t = 0.0;
                    self.style.add_bonus(40.0);
                    self.text(at - vec2(0.0, 30.0), "ON CAMERA", 0x80c0ff);
                }
                if by_player && self.rules.volatile && how != How::Blast {
                    self.explode(at, 12.0, 150.0, true);
                }
                if by_player && self.rules.leech {
                    self.player.feed(4.0);
                    self.player.hp = (self.player.hp + 3.0).min(self.player.max_hp);
                }
                if matches!(role, Role::Police | Role::Armed | Role::Soldier) && self.pickups.len() < 24 && self.rng.chance(0.6) {
                    let weapon = if role == Role::Police { Weapon::Pistol } else { Weapon::Rifle };
                    self.pickups.push(Pickup { pos: at, vel: vec2(self.rng.sym() * 80.0, -150.0), weapon, ammo: if weapon == Weapon::Rifle { 30 } else { 12 } });
                }
                if by_player {
                    self.arsenal.sense.feed(how, role.is_force());
                    self.kill_ts.push(self.stats.time);
                    if self.dark.max(self.haze()) > 0.5 && !self.people.list.iter().any(|p| p.standing() && p.role.is_force() && p.act != Act::Surrender && (p.chest() - at).length() < 150.0 && self.world.line_of_sight(p.head(), at - vec2(0.0, 8.0))) {
                        self.count("unseen", 1.0);
                        self.text(at - vec2(0.0, 26.0), "NOBODY SAW", 0x8090a8);
                    }
                    let fresh = self.style.kill(how, !self.player.m.on_ground, role.is_force());
                    self.stats.best_style = self.stats.best_style.max(self.style.rank());
                    self.stats.style_points = self.style.total;
                    let _ = fresh;
                    let k = self.stats.civ_kills + self.stats.force_kills;
                    self.soul_frac += kill_souls(k, self.style.rank(), role.is_force());
                    if self.soul_frac >= 1.0 {
                        self.stats.souls += self.soul_frac as u32;
                        self.soul_frac = self.soul_frac.fract();
                    }
                    if role.is_hunter() {
                        self.stats.hunters += 1;
                    }
                    if role.is_force() {
                        self.stats.force_kills += 1;
                        if self.heat.unseen < 2.0 {
                            // Through his own windscreen, it's half a traffic accident.
                            self.heat.add(if how == How::Seatbelt { 4.0 } else { 14.0 }, self.player.chest());
                        }
                        self.news_once("force", "OFFICER DOWN: CONSTABULARY 'OUTMATCHED'");
                    } else {
                        self.stats.civ_kills += 1;
                        self.news_once("civ", "PEYLEOFSHIRE IN SHOCK AFTER HIGH STREET HORROR");
                    }
                    self.combo += 1;
                    self.combo_t = 2.5;
                    self.stats.best_combo = self.stats.best_combo.max(self.combo);
                    if self.combo >= 3 {
                        let s = format!("x{}", self.combo);
                        self.text(at - vec2(0.0, 18.0), &s, 0xff4040);
                    }
                    self.incident(at, if how == How::Seatbelt { 0.5 } else { 1.5 });
                    // The last one near you slows the world for a breath.
                    let c = self.player.chest();
                    let left = self.people.list.iter().filter(|p| p.standing() && p.role.is_force() && (p.chest() - c).length() < 300.0).count();
                    if role.is_force() && left == 0 && self.heat.stars >= 2 {
                        self.slowmo = 0.7;
                        self.slow_k = 0.3;
                    }
                }
            }
            PEvent::Spotted { at } => {
                self.heat.seen(at);
                if self.violence_t > 0.0 {
                    self.heat.add(6.0 * DT * 60.0 / 60.0, at);
                }
            }
        }
    }

    fn on_vehicle(&mut self, e: VEvent) {
        match e {
            VEvent::Explode { at, by_player, kind, relic } => {
                self.explode(at, 28.0, 240.0, by_player);
                self.world.ignite(at.x as i32, at.y as i32, 6);
                let aboard = self.crew_burnt(at, kind == VKind::Coach);
                if by_player {
                    self.stats.cars += 1;
                    self.stats.souls += 1;
                }
                if kind == VKind::Decon {
                    self.count("vans", 1.0);
                    self.stats.convoy += 1;
                }
                match kind {
                    VKind::Tank => self.count("tanks", 1.0),
                    VKind::Heli | VKind::Jet => self.count("aircraft", 1.0),
                    VKind::Coach => {
                        self.count("coaches", 1.0);
                        self.coach_burst(at, aboard);
                    }
                    _ => {}
                }
                if relic {
                    self.relic = Some((at, vec2(0.0, -300.0)));
                    self.banner = Some(("THE RELIC".into(), "Your peer's remains. Take them.".into(), 3.0));
                }
                if kind == VKind::Heli {
                    self.news_once("heli", "POLICE HELICOPTER DOWN OVER PEYLEOFSHIRE");
                }
                if kind == VKind::Jet {
                    self.stats.souls += 10;
                    self.text(at - vec2(0.0, 20.0), "+10 SOULS", 0x60e0d0);
                    self.news_once("jet", "RAF JET LOST OVER TOWN: MOD 'REVIEWING ROE'");
                }
            }
            VEvent::Crash { at, speed, by_player } => {
                let s = Strike { at, dir: vec2(0.0, 1.0), r: 34.0, cell_r: 0.0, cell_p: 0.0, dmg: speed * 0.12, imp: speed * 0.8, lift: 200.0, kind: SK::Ram, radial: true };
                let mut cues = std::mem::take(&mut self.cues);
                for i in 0..self.people.list.len() {
                    let p = &self.people.list[i];
                    if p.gone || p.held {
                        continue;
                    }
                    let d = (p.chest() - at).length();
                    if d < s.r {
                        let dir = (p.chest() - at).normalize_or(vec2(0.0, -1.0));
                        self.people.hurt(i, p.chest(), dir * s.imp, s.dmg, &mut self.world, &mut cues, by_player);
                    }
                }
                cues.push(Cue::CarHit(at));
                self.cues = cues;
                self.shake(0.25);
            }
            VEvent::Unload { at, kind } => {
                let (n, roles): (usize, &[Role]) = match kind {
                    VKind::Police => (2, &[Role::Police]),
                    VKind::Armed => (4, &[Role::Armed]),
                    _ => (6, &[Role::Soldier, Role::Soldier, Role::Rocket]),
                };
                // DECON hunters ride along once they're in the field.
                let h = self.hunters;
                for k in 0..n {
                    let mut role = roles[k % roles.len()];
                    if h >= 1 && k == 0 && (kind != VKind::Police || self.heat.stars >= 2) {
                        role = Role::Netter;
                    }
                    if h >= 2 && k == 1 && kind != VKind::Police {
                        role = Role::Sonic;
                    }
                    let i = self.people.spawn(role, at.x + (k as f32 - n as f32 * 0.5) * 10.0, at.y);
                    let p = &mut self.people.list[i];
                    p.act = Act::Pursue;
                    p.xmin = 0.0;
                    p.xmax = self.world.w as f32;
                    p.ammo = if role == Role::Police { 8 } else if role == Role::Rocket { 1 } else if role.is_hunter() { 99 } else { 24 };
                }
            }
            VEvent::Cannon { from, dir } => {
                self.proj.push(Proj { pos: from, vel: dir * 2200.0, kind: ProjK::Bullet { dmg: 6.0 }, life: 1.2 });
                self.cues.push(Cue::Cannon(from));
                self.fx.push(Fx::Tracer { a: from, b: from + dir * 60.0, t: 0.05, col: 0xffe080 });
            }
            VEvent::Shell { from, dir } => {
                self.proj.push(Proj { pos: from, vel: dir * 680.0, kind: ProjK::Rocket, life: 2.0 });
                self.fx.push(Fx::Flash { at: from, r: 16.0, t: 0.08 });
                self.cues.push(Cue::Explosion(from, 0.5));
                let d = (self.cam - from).length();
                self.shake((0.3 - d / 2000.0).max(0.0));
            }
            VEvent::Bomb { from, vel } => {
                self.proj.push(Proj { pos: from, vel, kind: ProjK::Bomb, life: 4.0 });
                self.cues.push(Cue::Jet(from));
            }
            VEvent::HeliShot { from, dir } => {
                self.proj.push(Proj { pos: from, vel: dir * 1800.0, kind: ProjK::Bullet { dmg: 4.0 }, life: 1.5 });
                self.cues.push(Cue::Rifle(from));
                self.fx.push(Fx::Flash { at: from, r: 5.0, t: 0.04 });
            }
        }
    }

    /// A coach goes up with everyone in it.
    fn coach_burst(&mut self, at: Vec2, aboard: usize) {
        let mut cues = std::mem::take(&mut self.cues);
        self.people.method = How::Blast;
        for k in 0..aboard.min(9) {
            let i = self.people.spawn(Role::Civ, at.x + (k as f32 - 4.0) * 9.0, at.y + 8.0);
            let v = vec2((k as f32 - 4.0) * 90.0 + self.rng.sym() * 60.0, -260.0 - 220.0 * self.rng.f());
            self.people.hurt(i, at + vec2((k as f32 - 4.0) * 8.0, -10.0), v, 180.0, &mut self.world, &mut cues, true);
            self.people.list[i].burning = 3.0;
        }
        self.cues = cues;
    }

    /// Loose vehicles hit people and you.
    fn car_hits(&mut self, _dt: f32) {
        self.people.method = How::Crush;
        let mut cues = std::mem::take(&mut self.cues);
        for vi in 0..self.vehicles.list.len() {
            let v = &self.vehicles.list[vi];
            if v.state != VState::Loose || v.vel.length() < 250.0 {
                continue;
            }
            let (c, vel, by) = (v.center(), v.vel, v.by_player);
            let pad = 4.0;
            for i in 0..self.people.list.len() {
                let p = &self.people.list[i];
                if p.gone || p.held {
                    continue;
                }
                if self.vehicles.list[vi].contains(p.chest(), pad) {
                    self.people.hurt(i, p.chest(), vel * 0.9, vel.length() * 0.12, &mut self.world, &mut cues, by);
                    cues.push(Cue::CarHit(c));
                }
            }
            if !by && self.vehicles.list[vi].contains(self.player.chest(), pad) {
                self.player.hurt(vel.length() * 0.03, vel * 0.7);
            }
            for r in self.rivals.iter_mut() {
                if r.fighting() && self.vehicles.list[vi].contains(r.chest(), pad + 4.0) {
                    r.hurt(vel.length() * 0.15, vel * 1.2);
                    let v = &mut self.vehicles.list[vi];
                    v.vel *= 0.3;
                    v.hp -= 80.0;
                    cues.push(Cue::CarHit(c));
                }
            }
        }
        // Traffic runs people down (and stops for you only if you're disguised).
        for vi in 0..self.vehicles.list.len() {
            let v = &self.vehicles.list[vi];
            if v.state != VState::Drive || v.vel.x.abs() < 120.0 {
                continue;
            }
            let front = v.pos + vec2(v.facing * v.w * 0.5, -6.0);
            let pc = self.player.m.pos - vec2(0.0, 6.0);
            if (front - pc).length() < 10.0 && !self.player.disguised && self.player.alive() {
                // You stop the car dead.
                let sp = v.vel.x;
                let v = &mut self.vehicles.list[vi];
                v.wrap(pc.x, pc.y - 26.0, pc.y + 6.0, vec2(-sp.signum(), 0.0), sp.abs() * 1.5);
                v.dmg.hit_at = Some(front);
                v.dmg.jolt.x -= sp;
                v.dmg.crashed = true;
                v.hurt(sp.abs() * 0.24, vec2(-sp * 0.75, -190.0), true);
                cues.push(Cue::CarHit(front));
                self.trauma = (self.trauma + 0.3).min(1.0);
            }
        }
        self.cues = cues;
    }

    pub fn explode(&mut self, at: Vec2, r: f32, power: f32, by_player: bool) {
        self.support_struck(at, r, power * 0.4);
        self.people.method = How::Blast;
        self.world.blast(at.x, at.y, r, power, Vec2::ZERO);
        self.riot.blasts.push((at, r * 1.5, power * 0.3));
        self.world.scorch(at, r + 8.0);
        self.arsenal.blasts.push((at, r * 2.2));
        self.world.ignite(at.x as i32, at.y as i32, (r * 0.3) as i32);
        for _ in 0..30 {
            let a = Vec2::from_angle(self.rng.f() * 6.28);
            self.world.parts_push(Particle { x: at.x, y: at.y, vx: a.x * self.rng.range(40.0, 200.0), vy: a.y * self.rng.range(40.0, 200.0) - 60.0, col: if self.rng.chance(0.4) { 0xffa030 } else { 0x2c2828 }, kind: PK::Smoke, mat: AIR, life: 0.6 + self.rng.f() * 1.6, size: 3 });
        }
        let mut cues = std::mem::take(&mut self.cues);
        let rr = r * 3.0;
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            if p.gone || p.held {
                continue;
            }
            let c = p.body.center();
            let d = (c - at).length();
            if d < rr {
                let k = 1.0 - d / rr;
                let dir = (c - at).normalize_or(vec2(0.0, -1.0));
                self.people.hurt(i, c, dir * 1400.0 * k + vec2(0.0, -400.0 * k), 160.0 * k, &mut self.world, &mut cues, by_player);
                self.people.list[i].burning = if k > 0.5 { 3.0 } else { 0.0 };
            }
        }
        cues.push(Cue::Explosion(at, r / 30.0));
        self.cues = cues;
        self.strike_land(at, r * 1.6, power * 0.3, Vec2::ZERO);
        if by_player {
            self.strike_big(at, r * 1.4, power * 0.3, vec2(0.0, 0.0), 0.0, true);
        }
        let d = (self.player.chest() - at).length();
        if d < rr && !by_player {
            let k = 1.0 - d / rr;
            let dir = (self.player.chest() - at).normalize_or(vec2(0.0, -1.0));
            self.player.hurt(30.0 * k, dir * 1000.0 * k + vec2(0.0, -300.0 * k));
        }
        for r in self.rivals.iter_mut() {
            let d = (r.chest() - at).length();
            if d < rr && r.fighting() {
                let k = 1.0 - d / rr;
                r.hurt(60.0 * k, (r.chest() - at).normalize_or_zero() * 900.0 * k);
            }
        }
        for v in self.vehicles.list.iter_mut() {
            let d = (v.center() - at).length();
            if d < rr && d > 2.0 && v.state != VState::Held {
                let k = 1.0 - d / rr;
                v.hurt(120.0 * k, (v.center() - at).normalize_or_zero() * 700.0 * k + vec2(0.0, -300.0 * k), by_player);
                v.cook(0.15 + self.rng.f() * 0.75);
            }
        }
        self.fx.push(Fx::Flash { at, r: r * 2.0, t: 0.15 });
        self.fx.push(Fx::Ring { at, r: 4.0, max: rr, t: 0.3, col: 0xffc060 });
        let dp = (self.cam - at).length();
        self.shake((0.7 - dp / 900.0).max(0.1));
    }

    fn on_world(&mut self, e: WEvent) {
        match e {
            WEvent::Gas { x, y, big } => {
                let at = vec2(x, y);
                let near = |p: &Vec2| (*p - at).length() < if big { 300.0 } else { 10.0 };
                // A fuse that crawls along the main, and gives out: after a dozen bursts in a few
                // seconds the pressure has dropped and the rest of the run just leaks.
                let recent = self.gas_done.iter().filter(|d| d.1 < 4.0).count();
                if self.gas_done.iter().any(|d| near(&d.0)) || self.gas_q.iter().any(|q| near(&q.0)) || self.gas_q.len() > 24 || (!big && recent >= 12) {
                    return;
                }
                self.gas_done.push((at, 0.0));
                self.cues.push(Cue::GasLeak(at));
                let delay = if big { 0.5 } else { 0.2 + self.rng.f() * 0.15 };
                self.gas_q.push((at, delay, big));
            }
            WEvent::Burst { x, y } => {
                self.cues.push(Cue::Water(vec2(x, y)));
                self.news_once("water", "WATER MAIN BURSTS, FLOODING CELLARS ON HIGH STREET");
            }
            WEvent::Crash { x, y, speed, mass } => {
                let at = vec2(x, y);
                let r = (mass.sqrt() * 0.8).clamp(12.0, 90.0);
                let dmg = (speed * mass.sqrt() * 0.01).min(300.0);
                if speed > 140.0 {
                    self.people.method = How::Crush;
                    let mut cues = std::mem::take(&mut self.cues);
                    for i in 0..self.people.list.len() {
                        let p = &self.people.list[i];
                        if p.gone || p.held {
                            continue;
                        }
                        let c = p.body.center();
                        if (c - at).length() < r {
                            self.people.hurt(i, c, vec2(0.0, speed * 0.8), dmg, &mut self.world, &mut cues, true);
                        }
                    }
                    self.cues = cues;
                    if (self.player.chest() - at).length() < r * 0.7 {
                        self.player.hurt(dmg * 0.1, vec2(0.0, 300.0));
                    }
                    let k = (mass / 3000.0).min(1.0);
                    self.cues.push(Cue::Rumble(at, k));
                    let dp = (self.cam - at).length();
                    self.shake((k * 0.7 - dp / 1500.0).max(0.05));
                    self.people.alarm(&self.world, at, 400.0, 1.5);
                }
            }
            WEvent::Glass { x, y } => {
                self.cues.push(Cue::Glass(vec2(x, y)));
                self.check_breach(vec2(x, y));
            }
            WEvent::Broke { x, y, .. } => {
                self.check_breach(vec2(x, y));
                self.roof_broke(x, y);
            }
            WEvent::Toppled { b } => {
                let bd = &self.world.buildings[b];
                let at = vec2((bd.x0 + bd.x1) as f32 * 0.5, bd.ground as f32 - 60.0);
                self.stats.toppled += 1;
                if self.yours() {
                    self.stats.souls += 5;
                }
                let name = if bd.name.is_empty() { "A HOME".to_string() } else { bd.name.clone() };
                self.text(at - vec2(0.0, 40.0), &format!("{} TOPPLED", name), 0xffc060);
                if self.yours() {
                    self.incident(at, 2.5);
                } else {
                    self.people.alarm(&self.world, at, 400.0, 2.5);
                }
                if !self.player.disguised {
                    self.heat.add(20.0, self.player.chest());
                }
                self.news_once("topple", "BUILDING COLLAPSE: 'NO GAS LEAK', SAY ENGINEERS");
            }
        }
    }

    // ------------------------------------------------------------- response

    fn dispatch(&mut self, dt: f32) {
        self.heat.dispatch_t -= dt;
        self.heat.rival_t -= dt;
        let lk = match self.heat.last_known {
            Some(l) => l,
            None => return,
        };
        let (wp, wa, ws, wr) = self.heat.wanted_units();
        let want = ((wp + wa + ws + wr) as f32 * difficulty_k(self.difficulty).2 * self.escalate).round() as usize;
        if want == 0 {
            return;
        }
        let near = |p: &Person| p.standing() && p.role.is_force() && (p.x - lk.x).abs() < 1400.0;
        // Only those still in it count: a squad on its knees doesn't hold off the next one. (The
        // rest still cap the crowd, so the kneeling can't pile up without end.)
        let have = self.people.list.iter().filter(|p| near(p) && p.act != Act::Surrender && !p.disarmed).count();
        let all = self.people.list.iter().filter(|p| near(p)).count();
        if all > want * 2 + 8 {
            return;
        }
        let enroute = self.vehicles.list.iter().filter(|v| matches!(v.kind, VKind::Police | VKind::Armed | VKind::Truck) && !v.unloaded && !v.exploded).count();
        // On foot where there's no road to come down: most of the time under the street, and
        // anywhere inside the prison walls.
        let afoot = match self.district {
            District::Metro => self.underground() && (self.tick / 240) % 5 != 0,
            District::Prison => self.player.m.pos.x > self.road.1 + 260.0,
            _ => false,
        };
        if afoot {
            if self.heat.dispatch_t <= 0.0 && have < want {
                self.heat.dispatch_t = 2.6;
                let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                if let Some(at) = self.foot_entry(side) {
                    for k in 0..3 {
                        let role = match self.heat.stars {
                            0..=2 => Role::Police,
                            3 => if k == 0 { Role::Police } else { Role::Armed },
                            s => if s >= 5 && k == 0 && self.rng.chance(0.4) { Role::Rocket } else if k == 2 { Role::Armed } else { Role::Soldier },
                        };
                        let i = self.people.spawn(role, at.x + k as f32 * 3.0, at.y);
                        let p = &mut self.people.list[i];
                        p.xmin = 30.0;
                        p.xmax = self.world.w as f32 - 30.0;
                        p.act = Act::Pursue;
                    }
                    self.news_once("foot", if self.district == District::Metro { "TRANSPORT POLICE ASK PASSENGERS TO 'MOVE ALONG THE CARRIAGE, QUICKLY'" } else { "DREADNOUGHT: 'NOBODY HAS ESCAPED. SOMETHING HAS GOT IN'" });
                }
            }
        } else if self.district.off_world() {
            // No roads on the Moon: relay security cycles out of the airlocks on foot.
            if self.heat.dispatch_t <= 0.0 && have < want {
                self.heat.dispatch_t = 3.0;
                let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                let x = (self.player.m.pos.x + side * 360.0).clamp(40.0, self.world.w as f32 - 40.0);
                for k in 0..2 {
                    let role = if self.heat.stars >= 4 && k == 0 { Role::Soldier } else { Role::Armed };
                    let i = self.people.spawn(role, x + k as f32 * 12.0 * side, self.ground());
                    let p = &mut self.people.list[i];
                    p.xmin = 30.0;
                    p.xmax = self.world.w as f32 - 30.0;
                }
                self.news_once("relay_sec", "RELAY SECURITY: 'CONTAINMENT BREACH, ALL HANDS'");
            }
        } else if self.heat.dispatch_t <= 0.0 && have + enroute * 3 < want {
            self.heat.dispatch_t = 4.5;
            let kind = if self.heat.stars >= 4 && ws > 0 && self.rng.chance(0.6) {
                VKind::Truck
            } else if self.heat.stars >= 3 && wa > 0 && self.rng.chance(0.7) {
                VKind::Armed
            } else {
                VKind::Police
            };
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let x = (self.cam.x + side * 620.0).clamp(self.road.0 + 30.0, self.road.1 - 30.0);
            let facing = (lk.x - x).signum();
            let i = self.vehicles.spawn(kind, x, self.level_at(x), facing);
            self.vehicles.list[i].goal = lk.x - facing * 150.0;
            if self.district == District::Prison {
                // As far as the gate.
                self.vehicles.list[i].goal = self.vehicles.list[i].goal.min(self.road.1 - 60.0);
            }
            if !self.news_done.contains(&"police") {
                self.news_once("police", "POLICE CORDON IN TOWN CENTRE");
            }
        }
        if self.heat.stars >= 3 && !self.district.off_world() && !self.vehicles.list.iter().any(|v| v.kind == VKind::Heli && !v.exploded) && self.heat.heli_t <= 0.0 {
            let i = self.vehicles.spawn(VKind::Heli, self.cam.x - 600.0, 60.0, 1.0);
            self.vehicles.list[i].state = VState::Drive;
            self.heat.heli_t = 30.0;
        }
        self.heat.heli_t -= dt;
        // Five stars: the RAF.
        self.heat.jet_t -= dt;
        if self.heat.stars >= 5 && self.heat.jet_t <= 0.0 && self.world.grav_k > 0.9 {
            let up = self.vehicles.list.iter().filter(|v| v.kind == VKind::Jet && !v.exploded && !v.gone).count();
            if up < if self.difficulty >= 2 { 2 } else { 1 } {
                let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                let i = self.vehicles.spawn(VKind::Jet, self.player.m.pos.x - side * 1100.0, 80.0, side);
                self.vehicles.list[i].state = VState::Drive;
                self.heat.jet_t = 40.0;
                self.banner = Some(("FAST AIR".into(), "Jets. Burn them out of the sky.".into(), 2.5));
                self.cues.push(Cue::Rumble(self.player.chest(), 0.6));
            }
        }
        // Wardens: power armour drops in at four stars once the DEP fields them.
        self.heat.warden_t -= dt;
        if self.hunters >= 3 && self.heat.stars >= 4 && self.heat.warden_t <= 0.0 {
            let up = self.rivals.iter().filter(|r| r.kind == RKind::Warden && r.fighting()).count();
            let cap = if self.difficulty >= 3 { 2 } else { 1 };
            if up < cap {
                self.heat.warden_t = 45.0;
                self.spawn_rival(RKind::Warden);
            }
        }
        // Five stars and nobody's sent a supe yet: the DEP does.
        let free_roam = self.dir.as_ref().map(|d| d.def.rival.is_none() && !d.def.tower).unwrap_or(true) && !self.rivals.iter().any(|r| r.kind != RKind::Warden && r.fighting());
        if self.heat.stars >= 5 && free_roam && self.heat.rival_t <= 0.0 {
            self.heat.rival_t = 120.0;
            let pool = [RKind::Paragon, RKind::Bulwark, RKind::Blitz, RKind::Lumen, RKind::Gravitas, RKind::Static, RKind::Riptide, RKind::Regal, RKind::Pontifex];
            let k = *self.rng.pick(&pool);
            self.spawn_rival(k);
        }
    }

    pub fn spawn_rival(&mut self, k: RKind) {
        let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        let at = vec2((self.player.m.pos.x + side * 220.0).clamp(60.0, self.world.w as f32 - 60.0), 0.0);
        let at = vec2(at.x, if self.world.land_h.is_empty() { self.level_y() } else { self.level_at(at.x) });
        self.spawn_rival_at(k, at);
        self.banner = Some((k.name().into(), k.tagline().into(), 3.5));
        self.news_once("supe", "DEP DEPLOYS EXCEPTIONAL PERSON: 'SITUATION CONTAINED'");
    }

    /// A supe dropping onto `at` (feet). Returns its index.
    pub fn spawn_rival_at(&mut self, k: RKind, at: Vec2) -> usize {
        let idx = self.rivals.len();
        let at = vec2(at.x, at.y.min(self.world.land_at(at.x)));
        let mut r = Rival::new(k, at, idx);
        r.scale(self.powers.len());
        let dk = difficulty_k(self.difficulty).3 * self.escalate;
        r.pow *= dk;
        r.max_hp *= dk.sqrt();
        r.hp = r.max_hp;
        self.rivals.push(r);
        idx
    }

    /// The DEP Tower: guards on every floor, the boss waiting on the roof.
    pub fn stage_tower(&mut self, boss: RKind) {
        let Some(b) = self.world.buildings.iter().filter(|b| b.name.starts_with("DEPT")).max_by_key(|b| b.storeys as i32 * 1000 + (b.x1 - b.x0)).cloned() else { return };
        let (x0, x1) = (b.x0 as f32 + 10.0, b.x1 as f32 - 10.0);
        for s in 0..b.storeys as i32 {
            let probe = b.ground - (s + 1) * b.storey_h + 6;
            let mut floor = None;
            for k in 0..6 {
                let x = x0 + (x1 - x0) * (0.2 + k as f32 * 0.12);
                if let Some(y) = self.world.surface_below(x as i32, probe, b.storey_h + 4) {
                    floor = Some(y);
                    break;
                }
            }
            let Some(fy) = floor else { continue };
            let roles: &[Role] = match s {
                0 => &[Role::Armed, Role::Armed],
                1 | 2 => &[Role::Soldier, Role::Netter, Role::Soldier],
                3 | 4 => &[Role::Soldier, Role::Sonic, Role::Netter],
                _ => &[Role::Soldier, Role::Rocket, Role::Sonic, Role::Netter],
            };
            for (k, role) in roles.iter().enumerate() {
                let x = x0 + (x1 - x0) * ((k as f32 + 0.5) / roles.len() as f32);
                let i = self.people.spawn(*role, x, fy as f32 - 1.0);
                let p = &mut self.people.list[i];
                p.indoors = true;
                p.xmin = x0;
                p.xmax = x1;
                p.ammo = if role.is_hunter() { 99 } else { 30 };
            }
        }
        let roof = vec2((b.x0 + b.x1) as f32 * 0.5, b.top as f32);
        let i = self.spawn_rival_at(boss, roof);
        self.rivals[i].dormant = Some(roof);
    }

    fn step_rivals(&mut self, dt: f32) {
        if self.cinematic {
            for r in self.rivals.iter_mut() {
                r.phase += dt;
            }
            return;
        }
        let target = self.player.chest();
        let tv = self.player.m.vel;
        let down = !self.player.alive() || matches!(self.player.state, PState::Knocked { .. } | PState::Absorb { .. });
        let mut rout = std::mem::take(&mut self.rout);
        let mut cues = std::mem::take(&mut self.cues);
        for ri in 0..self.rivals.len() {
            if self.rivals[ri].gone {
                continue;
            }
            rout.clear();
            let r = &mut self.rivals[ri];
            if let Some(spot) = r.dormant {
                let near = (target - spot).length() < 170.0 || (target.y < spot.y + 30.0 && (target.x - spot.x).abs() < 220.0);
                if near || r.hp < r.max_hp {
                    r.dormant = None;
                    let k = r.kind;
                    self.banner = Some((k.name().into(), k.tagline().into(), 3.5));
                } else {
                    continue;
                }
            }
            let r = &mut self.rivals[ri];
            let busy = self.qte.map(|q| q.rival == ri).unwrap_or(false);
            if self.duel.map(|d| d.ri == ri).unwrap_or(false) || self.cut.is_some() && !matches!(r.state, RState::Arrive { .. } | RState::Dead) {
                continue;
            }
            if busy && !matches!(self.qte.map(|q| q.what), Some(QteWhat::Rush) | Some(QteWhat::Laser)) {
                continue;
            }
            r.step(&mut self.world, target, tv, down, dt, &mut self.rng, &mut rout, &mut cues);
            if r.state == RState::Dead && !r.gone {
                r.gone = true;
                let at = r.chest();
                let (_, _, skin) = r.kind.colors();
                self.world.gibs(at, vec2(0.0, -300.0), 40, skin);
                self.world.spray_blood(at, vec2(0.0, -1.0), 100, 380.0);
                self.stats.souls += 20;
                cues.push(Cue::Splat(at));
            }
            for o in rout.iter() {
                match *o {
                    ROut::Hit { dmg, knock, at } => {
                        if self.player.hurt(dmg, knock) {
                            cues.push(Cue::PunchHeavy(at));
                            self.trauma = (self.trauma + 0.25 + knock.length() / 4000.0).min(1.0);
                            self.hitstop = self.hitstop.max(0.05);
                            self.world.spray_blood(at, knock.normalize_or_zero(), 6, 150.0);
                        }
                    }
                    ROut::Qte(q) => {
                        if self.qte.is_none() && self.player.alive() {
                            self.qte = Some(q);
                            cues.push(Cue::QteBeep);
                            if matches!(q.what, QteWhat::Grapple | QteWhat::Hug) {
                                self.player.state = PState::Clash;
                                self.player.drop_held();
                            }
                        }
                    }
                    ROut::Bolt { from, dir } => {
                        self.proj.push(Proj { pos: from, vel: dir * 620.0, kind: ProjK::Bolt, life: 2.0 });
                        cues.push(Cue::Laser(from));
                    }
                    ROut::Laser { from, a0, a1, dur } => {
                        self.beams.push(Beam { from, ang: a0, a1, t: 0.0, dur, owner: BeamOwner::Rival(ri), dodged: false, hit_player: false, end: from });
                        cues.push(Cue::Laser(from));
                    }
                    ROut::Shock { at, r } => {
                        self.fx.push(Fx::Ring { at, r: 4.0, max: r, t: 0.35, col: 0xd8d0c0 });
                        cues.push(Cue::Slam(at));
                        self.world.blast(at.x, at.y + 2.0, 12.0, 170.0, vec2(0.0, 200.0));
                        let pd = (self.player.m.pos - at).length();
                        if pd < r && self.player.m.on_ground {
                            let k = 1.0 - pd / r;
                            let dir = (self.player.chest() - at).normalize_or(vec2(0.0, -1.0));
                            self.player.hurt(20.0 * k, vec2(dir.x * 500.0, -520.0) * k.max(0.5));
                        }
                        self.trauma = (self.trauma + 0.4).min(1.0);
                    }
                    ROut::Summon { at, n } => {
                        for k in 0..n {
                            let x = at.x + (k as f32 - n as f32 * 0.5 + 0.5) * 20.0;
                            let i = self.people.spawn(Role::Armed, x, at.y);
                            let p = &mut self.people.list[i];
                            p.act = Act::Pursue;
                            p.xmin = 0.0;
                            p.xmax = self.world.w as f32;
                            p.ammo = 24;
                            p.shirt = 0xa01818;
                        }
                        self.fx.push(Fx::Ring { at, r: 4.0, max: 70.0, t: 0.4, col: 0xe0c050 });
                        let name = self.rivals[ri].kind.name().to_string();
                        self.lines.insert(0, Line { who: name, text: "\"Guards! GUARDS!\"".into(), t: 2.0, age: 0.0 });
                    }
                    ROut::Flood { at, dir } => {
                        self.flood(at, dir, 420);
                        cues.push(Cue::Water(at));
                    }
                    ROut::Fire { at } => {
                        let gy = self.world.surface_below(at.x as i32, at.y as i32 - 40, 120).unwrap_or(at.y as i32);
                        let p = vec2(at.x, gy as f32);
                        self.fx.push(Fx::Tracer { a: p - vec2(0.0, 300.0), b: p, t: 0.5, col: 0xffb030 });
                        self.fx.push(Fx::Flash { at: p, r: 14.0, t: 0.3 });
                        self.world.ignite(p.x as i32, gy - 1, 2);
                        cues.push(Cue::Fire(p));
                    }
                    ROut::Say(s) => {
                        let name = self.rivals[ri].kind.name().to_string();
                        self.lines.insert(0, Line { who: name, text: s.into(), t: 3.0, age: 0.0 });
                    }
                }
            }
        }
        self.cues = cues;
        self.rout = rout;
    }

    fn step_qte(&mut self, inp: &Input) {
        let Some(mut q) = self.qte else { return };
        // Its supe is gone (absorbed, finished, taken away): the struggle is over.
        if self.rivals.get(q.rival).map(|r| r.gone || !r.fighting()).unwrap_or(true) {
            self.qte = None;
            if matches!(self.player.state, PState::Clash) {
                self.player.state = PState::Free;
            }
            return;
        }
        q.t -= DT;
        q.shown += DT;
        let mut result = None;
        match &mut q.kind {
            rival::QteKind::Mash { need, got } => {
                let held = self.player.qte_hold && (inp.punch_h || inp.jump_h) && self.tick % 7 == 0;
                if inp.punch_p || inp.jump_p || inp.use_p || held {
                    *got += 1;
                    self.cues.push(Cue::QteBeep);
                    self.trauma = (self.trauma + 0.06).min(1.0);
                    if *got >= *need {
                        result = Some(true);
                    }
                }
            }
            rival::QteKind::Press { key } => {
                let pressed = |k: QKey| match k {
                    QKey::Punch => inp.punch_p,
                    QKey::Jump => inp.jump_p,
                    QKey::Dash => inp.dash_p,
                    QKey::Left => inp.left && (inp.dash_p || inp.punch_p || true),
                    QKey::Right => inp.right && (inp.dash_p || inp.punch_p || true),
                };
                if q.shown > 0.08 {
                    if pressed(*key) {
                        result = Some(true);
                    } else {
                        let wrong = [QKey::Punch, QKey::Jump, QKey::Dash, QKey::Left, QKey::Right].iter().any(|k| *k != *key && match k {
                            QKey::Left | QKey::Right => false,
                            _ => pressed(*k),
                        });
                        let wrong_dir = matches!(key, QKey::Left | QKey::Right) && ((*key == QKey::Left && inp.right) || (*key == QKey::Right && inp.left));
                        if wrong || wrong_dir {
                            result = Some(false);
                        }
                    }
                }
            }
        }
        if result.is_none() && q.t <= 0.0 {
            result = Some(false);
        }
        match result {
            Some(ok) => {
                self.qte = None;
                self.apply_qte(q, ok);
            }
            None => self.qte = Some(q),
        }
    }

    fn apply_qte(&mut self, q: Qte, ok: bool) {
        let ri = q.rival;
        if ri >= self.rivals.len() {
            return;
        }
        self.cues.push(if ok { Cue::QteGood } else { Cue::QteBad });
        let f = self.player.facing;
        let pw = self.player.mods.power;
        if matches!(self.player.state, PState::Clash) {
            self.player.state = PState::Free;
        }
        let rc = self.rivals[ri].chest();
        match (q.what, ok) {
            (QteWhat::Grapple, true) => {
                // Headbutt, then drive them into the ground.
                let r = &mut self.rivals[ri];
                r.hurt(140.0 * pw, vec2(f * 300.0, 1400.0));
                r.state = RState::Knocked { t: 1.2 };
                r.m.vel = vec2(f * 200.0, 1300.0);
                self.world.spray_blood(rc, vec2(0.0, -1.0), 20, 200.0);
                self.banner = Some(("COUNTERED".into(), String::new(), 0.8));
                self.stop(0.14);
                self.shake(0.7);
                self.zoom = 0.1;
                self.cues.push(Cue::PunchHeavy(rc));
            }
            (QteWhat::Grapple, false) => {
                self.player.hurt(30.0, vec2(-f * 1100.0, -500.0));
                self.stop(0.08);
                self.shake(0.6);
            }
            (QteWhat::Hug, true) => {
                let r = &mut self.rivals[ri];
                r.stagger = 3.5;
                r.hurt(170.0 * pw, vec2(f * 1200.0, -300.0));
                self.world.spray_blood(rc, vec2(f, -0.5), 40, 260.0);
                self.banner = Some(("TORN FREE".into(), "He's open: hit him now.".into(), 1.2));
                self.stop(0.12);
                self.shake(0.6);
                self.cues.push(Cue::Bone(rc));
            }
            (QteWhat::Hug, false) => {
                self.player.hurt(45.0, vec2(-f * 900.0, -400.0));
                self.cues.push(Cue::Bone(self.player.chest()));
                self.stop(0.1);
                self.shake(0.7);
            }
            (QteWhat::Rush, true) => {
                let dir = (rc - self.player.chest()).normalize_or(vec2(f, 0.0));
                let r = &mut self.rivals[ri];
                r.hurt(95.0 * pw, dir * 1500.0 + vec2(0.0, -200.0));
                r.state = RState::Knocked { t: 0.8 };
                self.stop(0.1);
                self.shake(0.5);
                self.cues.push(Cue::PunchHeavy(rc));
                self.text(rc - vec2(0.0, 20.0), "READ IT", 0xf0e040);
            }
            (QteWhat::Rush, false) => {
                let dir = (self.player.chest() - rc).normalize_or(vec2(-f, 0.0));
                self.player.hurt(14.0, dir * 520.0);
                self.cues.push(Cue::PunchHeavy(self.player.chest()));
            }
            (QteWhat::Laser, true) => {
                // Through the beam and into her face.
                for b in self.beams.iter_mut() {
                    if b.owner == BeamOwner::Rival(ri) {
                        b.dodged = true;
                    }
                }
                let side = (self.player.m.pos.x - self.rivals[ri].m.pos.x).signum();
                self.player.m.pos = self.rivals[ri].m.pos + vec2(side * 18.0, 0.0);
                if let Some(p) = self.player.m.free_spot(&self.world) {
                    self.player.m.pos = p;
                }
                self.player.iframes = 0.6;
                let r = &mut self.rivals[ri];
                r.hurt(90.0 * pw, vec2(-side * 800.0, -300.0));
                r.state = RState::Recover { t: 1.6 };
                self.stop(0.1);
                self.shake(0.5);
                self.text(rc - vec2(0.0, 20.0), "THROUGH", 0x40d8f0);
            }
            (QteWhat::Laser, false) => {}
            (QteWhat::Pin, true) => {
                // Up through the weight, and into him.
                let r = &mut self.rivals[ri];
                r.hurt(80.0 * pw, vec2(f * 900.0, -500.0));
                r.stagger = 1.5;
                r.state = RState::Knocked { t: 0.6 };
                self.player.m.vel.y = -500.0;
                self.stop(0.1);
                self.shake(0.5);
                self.text(rc - vec2(0.0, 20.0), "STOOD UP", 0xa070ff);
            }
            (QteWhat::Pin, false) => {
                self.player.hurt(34.0, vec2(0.0, 600.0));
                let at = self.player.m.pos;
                self.world.blast(at.x, at.y + 2.0, 12.0, 160.0, vec2(0.0, 300.0));
                self.cues.push(Cue::Slam(at));
                self.stop(0.1);
                self.shake(0.7);
            }
            (QteWhat::Smite, true) => {
                self.player.m.vel.y = -560.0;
                self.player.m.on_ground = false;
                let r = &mut self.rivals[ri];
                r.hurt(40.0 * pw, Vec2::ZERO);
                r.stagger = 1.2;
                self.text(rc - vec2(0.0, 20.0), "GROUNDED HIM", 0x60a0ff);
                self.smite_fx(self.player.m.pos + vec2(0.0, 2.0));
            }
            (QteWhat::Smite, false) => {
                let at = self.player.chest();
                self.smite_fx(self.player.m.pos);
                self.player.hurt(40.0, vec2(-f * 300.0, -700.0));
                self.world.ignite(at.x as i32, self.player.m.pos.y as i32, 2);
                self.flash = 0.6;
                self.shake(0.6);
            }
            (QteWhat::Surge, true) => {
                self.player.m.vel.y = -650.0;
                self.player.m.on_ground = false;
                let r = &mut self.rivals[ri];
                r.state = RState::Recover { t: 1.2 };
                self.text(rc - vec2(0.0, 20.0), "OVER IT", 0xf0f0f0);
            }
            (QteWhat::Surge, false) => {
                // Swept down the street and into whatever's there.
                let dir = (self.player.m.pos.x - self.rivals[ri].m.pos.x).signum();
                self.player.hurt(24.0, vec2(dir * 1150.0, -260.0));
                self.shake(0.5);
            }
            (QteWhat::Rain, true) => {
                let side = if self.player.m.vel.x.abs() > 10.0 { self.player.m.vel.x.signum() } else { f };
                self.player.dash_dir = vec2(side, 0.0);
                self.player.dash_t = crate::sim::player::DASH_T * 1.6;
                self.player.iframes = 0.4;
                self.text(self.player.head() - vec2(0.0, 12.0), "CLEAR", 0xffb030);
            }
            (QteWhat::Rain, false) => {
                self.player.hurt(36.0, vec2(0.0, -300.0));
                self.flash = 0.5;
                self.shake(0.5);
            }
            (QteWhat::Absorb, _) => {}
        }
    }

    fn smite_fx(&mut self, at: Vec2) {
        let mut a = at - vec2(self.rng.sym() * 20.0, 320.0);
        for k in 1..=10 {
            let b = at - vec2(0.0, 320.0) + vec2(0.0, 32.0 * k as f32) + if k < 10 { vec2(self.rng.sym() * 12.0, 0.0) } else { Vec2::ZERO };
            self.fx.push(Fx::Tracer { a, b, t: 0.25, col: 0xc0d8ff });
            a = b;
        }
        self.cues.push(Cue::Lightning(at));
        self.world.blast(at.x, at.y + 1.0, 6.0, 120.0, vec2(0.0, 100.0));
    }

    fn step_beams(&mut self, dt: f32) {
        let mut bs = std::mem::take(&mut self.beams);
        for b in bs.iter_mut() {
            b.t += dt;
            if let BeamOwner::Rival(ri) = b.owner {
                if let Some(r) = self.rivals.get(ri) {
                    if !r.fighting() {
                        b.t = b.dur;
                        continue;
                    }
                    b.from = r.head();
                }
                let k = (b.t / b.dur).min(1.0);
                let a0 = b.ang;
                let ang = a0 + (b.a1 - a0) * k;
                let dir = Vec2::from_angle(ang);
                let (end, _) = self.cut_ray(b.from, dir, 600.0, 3.0, 260.0, false, 50.0);
                b.end = end;
                // The player, unless dodged.
                if !b.dodged && !b.hit_player && self.qte.map(|q| q.what != QteWhat::Laser).unwrap_or(true) {
                    let pc = self.player.chest();
                    if super::body::seg_dist(pc, b.from, end) < 9.0 {
                        b.hit_player = true;
                        if self.player.hurt(38.0, dir * 700.0) {
                            self.world.spray_blood(pc, dir, 12, 200.0);
                            self.shake(0.5);
                        }
                    }
                }
                if self.tick % 5 == 0 {
                    self.cues.push(Cue::Laser(b.from));
                }
            }
        }
        bs.retain(|b| b.t < b.dur);
        self.beams = bs;
    }

    fn step_proj(&mut self, dt: f32) {
        let mut ps = std::mem::take(&mut self.proj);
        let mut cues = std::mem::take(&mut self.cues);
        let mut booms: Vec<(Vec2, f32, f32)> = Vec::new();
        let mut texts: Vec<(Vec2, &str, u32)> = Vec::new();
        for p in ps.iter_mut() {
            p.life -= dt;
            if p.kind == ProjK::Net {
                p.vel.y += 120.0 * dt;
            }
            if p.kind == ProjK::Pulse {
                let pc = self.player.chest();
                if self.player.alive() && (pc - p.pos).length() < 20.0 {
                    let dir = p.vel.normalize_or_zero();
                    if self.player.hurt(6.0, dir * 650.0 + vec2(0.0, -200.0)) {
                        self.player.flying = false;
                        self.text(pc - vec2(0.0, 22.0), "GROUNDED", 0xa0d0ff);
                        cues.push(Cue::Sonic(pc));
                        self.tip(tip::PULSE, "Sonic trooper. It knocks you out of the sky and strips your disguise. Close in fast.");
                    }
                    if self.player.disguised {
                        self.reveal();
                        self.text(pc - vec2(0.0, 30.0), "UNMASKED", 0xff6060);
                    }
                    p.life = -1.0;
                    continue;
                }
            }
            if p.kind == ProjK::Bomb {
                p.vel.y += 900.0 * dt;
                p.vel.x *= 1.0 - dt * 0.3;
            }
            if p.kind == ProjK::Flash {
                // Arcs and bounces; goes off when the fuse runs out.
                p.vel.y += 700.0 * dt;
                let next = p.pos + p.vel * dt;
                if kind(self.world.get(next.x as i32, next.y as i32)) == Kind::Solid {
                    p.vel = vec2(p.vel.x * 0.35, -p.vel.y.abs() * 0.3);
                } else {
                    p.pos = next;
                }
                if p.life <= 0.0 {
                    booms.push((p.pos, -1.0, 0.0));
                }
                continue;
            }
            if matches!(p.kind, ProjK::Pole { .. }) {
                p.vel.y += 250.0 * dt;
            }
            if matches!(p.kind, ProjK::Rocket) {
                p.vel.y += 60.0 * dt;
                self.world.parts_push(Particle { x: p.pos.x, y: p.pos.y, vx: -p.vel.x * 0.1, vy: -p.vel.y * 0.1, col: 0x8a8480, kind: PK::Smoke, mat: AIR, life: 0.6, size: 2 });
            }
            let a = p.pos;
            let b = p.pos + p.vel * dt;
            let n = ((b - a).length() / 2.0).ceil().max(1.0) as i32;
            let st = (b - a) / n as f32;
            let mut q = a;
            let mut done = false;
            for _ in 0..n {
                q += st;
                // You.
                let pm = self.player.m.pos;
                if self.player.alive() && !matches!(p.kind, ProjK::Shot { .. } | ProjK::Pole { .. }) && (q.x - pm.x).abs() < HW as f32 + 1.0 && q.y < pm.y && q.y > pm.y - PH as f32 {
                    match p.kind {
                        ProjK::Bullet { dmg } => {
                            if self.player.hurt(dmg * self.player.mods.bullet, p.vel.normalize_or_zero() * 40.0) {
                                self.world.parts_push(Particle { x: q.x, y: q.y, vx: -p.vel.x * 0.05, vy: -80.0, col: 0xffe080, kind: PK::Spark, mat: AIR, life: 0.2, size: 1 });
                            }
                        }
                        ProjK::Rocket => booms.push((q, 24.0, 260.0)),
                        ProjK::Bomb => booms.push((q, 40.0, 300.0)),
                        ProjK::Bolt => {
                            if self.player.hurt(10.0, p.vel.normalize_or_zero() * 300.0) {
                                booms.push((q, 8.0, 120.0));
                            }
                        }
                        ProjK::Net => {
                            if self.rules.slick {
                                cues.push(Cue::Whoosh(q));
                            } else if self.player.iframes <= 0.0 && !matches!(self.player.state, PState::Absorb { .. }) {
                                self.player.net = 1.0;
                                self.player.drop_held();
                                cues.push(Cue::Net(q));
                            }
                        }
                        ProjK::Pulse | ProjK::Shot { .. } | ProjK::Flash | ProjK::Pole { .. } => {}
                    }
                    done = true;
                    break;
                }
                if matches!(p.kind, ProjK::Net | ProjK::Pulse) {
                    // Through people; stopped by walls.
                    if kind(self.world.get(q.x as i32, q.y as i32)) == Kind::Solid {
                        done = true;
                        break;
                    }
                    continue;
                }
                // Yours find supes and vehicles too.
                if matches!(p.kind, ProjK::Shot { .. } | ProjK::Pole { .. }) {
                    let dir = p.vel.normalize_or_zero();
                    let post = matches!(p.kind, ProjK::Pole { .. });
                    let pw = self.player.mods.power;
                    let dmg = if let ProjK::Shot { dmg } = p.kind { dmg } else { 70.0 * pw };
                    let mut struck = false;
                    if let Some(r) = self.rivals.iter_mut().find(|r| r.fighting() && (r.chest() - q).length() < 13.0) {
                        let broke = r.hurt(dmg, dir * if post { 1300.0 } else { 40.0 });
                        let (at, name) = (r.chest(), r.kind.name());
                        struck = true;
                        if post {
                            texts.push((r.head() - vec2(0.0, 12.0), "SPEARED", 0xe06040));
                        }
                        if broke {
                            self.slowmo = 0.9;
                            self.slow_k = 0.2;
                            self.impact_at = at;
                            self.impact = 0.08;
                            self.banner = Some((format!("{} IS BROKEN", name), "Get to them. Press E to absorb.".into(), 3.0));
                        }
                        self.world.spray_blood(at, dir, if post { 30 } else { 4 }, 260.0);
                    } else if let Some(v) = self.vehicles.list.iter_mut().find(|v| !v.gone && !v.exploded && !matches!(v.state, VState::Held | VState::Driven) && v.contains(q, 1.0)) {
                        v.dmg.hit_at = Some(q);
                        v.hurt(if post { 160.0 * pw } else { dmg * 0.5 }, dir * if post { 700.0 } else { 0.0 }, true);
                        cues.push(Cue::CarHit(q));
                        struck = true;
                        for _ in 0..if post { 14 } else { 3 } {
                            let v = vec2(self.rng.sym() * 200.0, -self.rng.f() * 220.0) - dir * 80.0;
                            self.world.parts_push(Particle { x: q.x, y: q.y, vx: v.x, vy: v.y, col: 0xffd890, kind: PK::Spark, mat: AIR, life: 0.3, size: 1 });
                        }
                    }
                    if struck {
                        if post {
                            cues.push(Cue::Smash(q, 0.7));
                            self.shake(0.5);
                            self.stop(0.08);
                            self.violence_t = 3.0;
                        }
                        done = true;
                        break;
                    }
                }
                // People.
                let mut hit_person = false;
                for i in 0..self.people.list.len() {
                    let pe = &self.people.list[i];
                    if pe.gone || pe.held || (pe.role.is_force() && matches!(p.kind, ProjK::Bullet { .. }) && p.life > 2.3) {
                        continue;
                    }
                    if (pe.chest().x - q.x).abs() > 6.0 && !pe.ragdoll {
                        continue;
                    }
                    if let ProjK::Pole { id } = p.kind {
                        if pe.skewer == id {
                            continue;
                        }
                    }
                    let near = pe.body.p[pe.body.nearest(q)];
                    if (near - q).length() < 3.5 {
                        match p.kind {
                            ProjK::Bullet { .. } => {
                                self.people.hurt(i, near, p.vel.normalize_or_zero() * 120.0, 18.0, &mut self.world, &mut cues, false);
                            }
                            ProjK::Pole { id } => {
                                // Run through, and carried on with it.
                                let n = self.people.list.iter().filter(|o| o.skewer == id).count();
                                if n >= 3 {
                                    continue;
                                }
                                self.people.impale(i, near, p.vel.normalize_or_zero(), id, &mut self.world, &mut cues);
                                p.vel *= 0.9;
                                self.shake(0.4);
                                self.stop(0.05);
                                self.violence_t = 3.0;
                                if n >= 1 {
                                    texts.push((near - vec2(0.0, 16.0 + 12.0 * n as f32), ["KEBAB", "FULL KEBAB"][(n - 1).min(1)], 0xffc060));
                                    self.style.add_bonus(80.0 * n as f32);
                                }
                                continue;
                            }
                            ProjK::Shot { dmg } => {
                                self.people.method = How::Gun;
                                self.people.hurt(i, near, p.vel.normalize_or_zero() * 160.0, dmg, &mut self.world, &mut cues, true);
                                self.people.method = How::Other;
                            }
                            _ => booms.push((q, 20.0, 220.0)),
                        }
                        hit_person = true;
                        break;
                    }
                }
                if hit_person {
                    done = true;
                    break;
                }
                let m = self.world.get(q.x as i32, q.y as i32);
                if kind(m) == Kind::Solid || kind(m) == Kind::Prop {
                    match p.kind {
                        ProjK::Bullet { .. } | ProjK::Shot { .. } => {
                            self.world.blast(q.x, q.y, 1.5, 30.0, p.vel * 0.1);
                            self.world.parts_push(Particle { x: q.x, y: q.y, vx: -p.vel.x * 0.05 + self.rng.sym() * 60.0, vy: -self.rng.f() * 120.0, col: 0xffe8a0, kind: PK::Spark, mat: AIR, life: 0.15, size: 1 });
                        }
                        ProjK::Rocket => booms.push((q, 24.0, 260.0)),
                        ProjK::Bomb => booms.push((q, 40.0, 300.0)),
                        ProjK::Bolt => booms.push((q, 9.0, 150.0)),
                        ProjK::Net | ProjK::Pulse | ProjK::Flash => {}
                        ProjK::Pole { id } => {
                            // Sticks in the wall, quivering, with whoever's on it hung there.
                            let d = p.vel.normalize_or(vec2(1.0, 0.0));
                            let n = self.world.blast(q.x, q.y, 3.0, 160.0, d * 100.0);
                            self.broken_recent += n as f32;
                            let mut hung = 0;
                            for pe in self.people.list.iter_mut().filter(|pe| pe.skewer == id && !pe.gone) {
                                pe.pin = Some(q - d * (9.0 + 7.0 * hung as f32));
                                pe.skewer = 0;
                                hung += 1;
                            }
                            // It goes in to a third of its length: enough shows to pull back out.
                            for k in 0..64 {
                                let c = q - d * (k as f32 * 0.5 - 3.0);
                                if matches!(self.world.get(c.x as i32, c.y as i32), AIR | SMOKE | BLOOD) {
                                    self.world.set(c.x as i32, c.y as i32, POST);
                                }
                            }
                            if hung > 0 {
                                self.world.splat(q, 14.0, 220);
                                self.world.spray_blood(q, -d, 30, 260.0);
                                self.shake(0.5);
                                self.stop(0.09);
                                texts.push((q - vec2(0.0, 26.0), "PINNED", 0xff6040));
                                self.style.add_bonus(60.0);
                            }
                            cues.push(Cue::Smash(q, 0.5));
                        }
                    }
                    done = true;
                    break;
                }
            }
            p.pos = q;
            if !done {
                p.pos = b;
            }
            if done || p.life <= 0.0 {
                p.life = -1.0;
            }
            if let ProjK::Pole { id } = p.kind {
                // Whoever's on it goes where it goes; if it stops in mid-air, they come off.
                let d = p.vel.normalize_or(vec2(1.0, 0.0));
                let mut n = 0;
                for pe in self.people.list.iter_mut().filter(|pe| pe.skewer == id) {
                    if p.life > 0.0 {
                        pe.pin = Some(p.pos - d * (9.0 + 7.0 * n as f32));
                        n += 1;
                    } else {
                        pe.pin = None;
                        pe.skewer = 0;
                    }
                }
            }
        }
        ps.retain(|p| p.life > 0.0);
        self.proj = ps;
        self.cues = cues;
        for (at, s, col) in texts {
            self.text(at, s, col);
        }
        for (at, r, pw) in booms {
            if r < 0.0 {
                self.flash_pop(at);
            } else {
                self.explode(at, r, pw, false);
            }
        }
    }

    /// A flashbang dropped at `at`, going off a moment later.
    pub fn flashbang(&mut self, at: Vec2) {
        self.proj.push(Proj { pos: at, vel: Vec2::ZERO, kind: ProjK::Flash, life: 0.35 });
    }

    /// A flashbang going off: a white slap of light and noise. In sight of it, you're blind for
    /// a couple of seconds and your ears ring; anyone close by cowers.
    fn flash_pop(&mut self, at: Vec2) {
        self.fx.push(Fx::Flash { at, r: 60.0, t: 0.2 });
        self.fx.push(Fx::Ring { at, r: 4.0, max: 90.0, t: 0.25, col: 0xffffff });
        self.cues.push(Cue::Flashbang(at));
        self.shake(0.3);
        let eye = self.player.head();
        let d = (eye - at).length();
        if d < 180.0 && self.world.line_of_sight(at, eye) && self.player.alive() {
            self.blind = self.blind.max(2.6 * (1.0 - d / 220.0));
            self.tip(tip::FLASH, "Flashbang. You'll see again in a moment; they'll be shooting until you do.");
        }
        for p in self.people.list.iter_mut().filter(|p| p.standing() && !p.role.is_force() && (p.chest() - at).length() < 120.0) {
            p.act = Act::Cower;
            p.t = 3.0;
            p.fear = 3.0;
        }
    }

    fn step_relic(&mut self, dt: f32) {
        if let Some((mut p, mut v)) = self.relic {
            v.y += 900.0 * dt;
            let np = p + v * dt;
            if self.world.walk_blocked(np.x as i32, np.y as i32) {
                v = Vec2::ZERO;
            } else {
                p = np;
            }
            if (self.player.chest() - p).length() < 24.0 {
                self.relic = None;
                self.stats.relic = true;
                self.count("relic", 1.0);
                self.banner = Some(("RECOVERED".into(), "A peer's remains. Their memory is yours now.".into(), 3.5));
                self.cues.push(Cue::Absorb(p));
                self.flash = 0.5;
                return;
            }
            self.relic = Some((p, v));
        }
    }

    // ------------------------------------------------------------ directive

    fn step_directive(&mut self, dt: f32) {
        self.step_tutor(dt);
        let Some(mut d) = self.dir.take() else { return };
        // Rival on cue.
        if let Some(k) = d.def.rival.as_deref().and_then(RKind::from_str) {
            if !d.rival_spawned && !d.def.tower && d.def.stages.is_empty() && self.stats.time > d.def.rival_at {
                d.rival_spawned = true;
                self.spawn_rival(k);
            }
        }
        // A rush: the next supe drops in once the last is beaten.
        if !d.def.rush.is_empty() && self.stats.time > d.def.rival_at {
            let busy = self.rivals.iter().any(|r| r.kind != RKind::Warden && (r.fighting() || r.state == RState::Broken));
            if !busy && d.rush_i < d.def.rush.len() {
                d.rush_wait -= dt;
                if d.rush_wait <= 0.0 {
                    if let Some(k) = RKind::from_str(&d.def.rush[d.rush_i]) {
                        self.spawn_rival(k);
                        let (n, total) = (d.rush_i + 1, d.def.rush.len());
                        self.banner = Some((format!("ROUND {} OF {}", n, total), k.name().into(), 2.5));
                    }
                    d.rush_i += 1;
                    d.rush_wait = 3.0;
                }
            }
        }
        // The convoy.
        for g in d.def.goals.clone().iter() {
            if let Goal::Convoy { n } = g {
                if !d.convoy_spawned && self.stats.time > 4.0 {
                    d.convoy_spawned = true;
                    let start = (self.player.m.pos.x - 700.0).max(40.0);
                    for k in 0..*n {
                        let i = self.vehicles.spawn(VKind::Decon, start - k as f32 * 110.0, self.world.road_at(start - k as f32 * 110.0), 1.0);
                        let v = &mut self.vehicles.list[i];
                        v.cruise = 110.0;
                        v.siren = false;
                        if k == n - 1 {
                            v.relic = true;
                        }
                    }
                    self.say("J-RV7XBH", "There. The black vans. They carry what they took from us.");
                }
            }
        }
        let staged = !d.def.stages.is_empty();
        for (gi, g) in d.def.goals.iter().enumerate() {
            let v = match g {
                Goal::Do { .. } => self.goal_count(g).max(d.progress[gi]),
                Goal::Reach { to, .. } => {
                    let at = self.place(to);
                    let you = self.player.m.pos;
                    let up = to != "roof" || you.y < at.y + 60.0;
                    if d.progress[gi] > 0.0 || self.cut.is_none() && (you.x - at.x).abs() < if to == "roof" { 90.0 } else { 46.0 } && up { 1.0 } else { 0.0 }
                }
                Goal::Stars { .. } if staged => d.progress[gi].max(self.heat.stars as f32),
                Goal::Style { .. } if staged => d.progress[gi].max(self.style.rank() as f32),
                g if staged && !matches!(g, Goal::Survive { .. } | Goal::Absorb { .. } | Goal::Defeat { .. } | Goal::Convoy { .. } | Goal::Style { .. } | Goal::Stars { .. } | Goal::Rush { .. } | Goal::Learn { .. }) => self.goal_count(g) - d.base.get(gi).copied().unwrap_or(0.0),
                Goal::Harvest { .. } => self.stats.harvested as f32,
                Goal::Kill { .. } => (self.stats.civ_kills + self.stats.force_kills) as f32,
                Goal::KillForces { .. } => self.stats.force_kills as f32,
                Goal::Topple { .. } => self.stats.toppled as f32,
                Goal::Stars { .. } => self.heat.max_stars as f32,
                Goal::Survive { stars, .. } => {
                    if self.heat.stars >= *stars {
                        d.progress[gi] + dt
                    } else {
                        d.progress[gi]
                    }
                }
                Goal::Absorb { kind } => {
                    let k = RKind::from_str(kind);
                    if k.map(|k| self.stats.absorbed.contains(&k)).unwrap_or(false) {
                        1.0
                    } else {
                        0.0
                    }
                }
                Goal::Convoy { .. } => self.stats.convoy as f32 + if self.stats.relic { 0.0 } else { -0.001 },
                Goal::Cars { .. } => self.stats.cars as f32,
                Goal::Hunters { .. } => self.stats.hunters as f32,
                Goal::Wardens { .. } => self.stats.wardens as f32,
                Goal::Style { .. } => self.stats.best_style as f32,
                Goal::Spaced { .. } => self.stats.spaced as f32,
                Goal::Rush { .. } => (self.stats.absorbed.len() + self.stats.defeated.len()) as f32,
                Goal::Learn { .. } => self.tutor.as_ref().map(|t| t.step as f32).unwrap_or(0.0),
                Goal::Defeat { kind } => {
                    if RKind::from_str(kind).map(|k| self.stats.defeated.contains(&k)).unwrap_or(false) {
                        1.0
                    } else {
                        0.0
                    }
                }
            };
            d.progress[gi] = v.min(g.target());
        }
        let all = d.def.goals.iter().enumerate().all(|(i, g)| d.progress[i] >= g.target() - 0.0001 && (!matches!(g, Goal::Convoy { .. }) || self.stats.relic));
        let last = d.def.stages.is_empty() || d.stage + 1 >= d.def.stages.len();
        if let Some(n) = self.step_stage(&mut d, all, dt) {
            self.dir = Some(d);
            self.enter_stage(n);
            return;
        }
        if all && last && !d.done {
            d.done = true;
            self.banner = Some(("DIRECTIVE COMPLETE".into(), "Hold R to recall, or stay and play.".into(), 5.0));
            for l in d.def.done_lines.clone() {
                self.say("J-RV7XBH", &l);
            }
            self.cues.push(Cue::QteGood);
        }
        self.dir = Some(d);
    }

    /// Tips the first time each system shows up, and the sounds that go with them.
    fn feedback(&mut self) {
        let p = self.player.chest();
        // Nets.
        if self.player.net > 0.0 && self.prev_net <= 0.0 {
            self.tip(tip::NETTED, "A net. Mash punch, jump or dash to tear out of it before the rifles find you.");
        }
        if self.prev_net > 0.0 && self.player.net <= 0.0 && self.player.alive() {
            self.cues.push(Cue::NetTear(p));
            self.text(p - vec2(0.0, 24.0), "TORN FREE", 0xd0c8b0);
            self.shake(0.15);
        }
        self.prev_net = self.player.net;
        // Hunger.
        if self.player.starving() && self.player.alive() {
            self.tip(tip::STARVING, "You're starving. Grab someone with the right button and press E to eat. You won't heal until you do.");
        } else if self.player.biomass > 75.0 {
            self.tip(tip::GORGED, "Gorged. You heal faster and hit harder while you're full.");
        }
        // Style.
        let rk = self.style.rank();
        if rk > self.prev_rank && rk >= 2 {
            self.cues.push(Cue::StyleUp(rk as u8));
            self.tip(tip::STYLE, "They're watching. Vary how you kill: throw, slam, use the walls. The rank multiplies your souls.");
        } else if rk < self.prev_rank && self.prev_rank >= 2 {
            self.cues.push(Cue::StyleDown);
        }
        self.prev_rank = rk;
        if let Some((_, fresh, lt)) = self.style.last {
            if fresh < 0.4 && lt < DT * 1.5 {
                self.tip(tip::STALE, "Again? Each repeat is worth less. Kill them some other way.");
            }
        }
        // Supes and armour.
        let mut counter = false;
        let mut warden = false;
        let mut servo = None;
        for r in self.rivals.iter().filter(|r| r.fighting()) {
            if let RState::Windup { mv: Move::Counter, .. } = r.state {
                counter = true;
            }
            if matches!(r.kind, RKind::Warden | RKind::Hale) {
                warden = true;
                if r.m.vel.x.abs() > 30.0 && self.tick % 22 == r.idx as u64 % 22 {
                    servo = Some(r.chest());
                }
            }
        }
        if counter {
            self.tip(tip::COUNTER, "The red mark means it's had enough of you. Dash out of the way, now.");
        }
        if warden {
            self.tip(tip::WARDEN, "Power armour. Don't trade punches with it: throw cars at it, slam it, and when it breaks, press E.");
        }
        if let Some(at) = servo {
            self.cues.push(Cue::Servo(at));
        }
        if self.tick % 30 == 0 && self.tips & (1 << tip::HUNTERS) == 0 {
            let seen = self.people.list.iter().any(|q| q.alive && q.role.is_hunter() && (q.chest() - p).length() < 360.0);
            if seen {
                self.tip(tip::HUNTERS, "Orange vests: DECON hunters. Nets and sonic guns, built for us. Kill them first.");
            }
        }
    }

    pub(crate) fn news_once(&mut self, key: &'static str, s: &str) {
        if self.news_done.contains(&key) {
            return;
        }
        self.news_done.push(key);
        self.news.push(s.to_string());
    }

    fn landmark_banner(&mut self) {
        let x = self.player.m.pos.x;
        if let Some((lx, name)) = self.landmarks.iter().find(|(lx, _)| (lx - x).abs() < 90.0) {
            if self.at_mark.as_ref().map(|m| m.0 != *name).unwrap_or(true) {
                self.at_mark = Some((name.clone(), 3.0));
                let _ = lx;
            }
        }
        if let Some(m) = &mut self.at_mark {
            m.1 -= DT;
            if m.1 < -20.0 {
                self.at_mark = None;
            }
        }
    }

    pub(crate) fn step_fx(&mut self, dt: f32) {
        for f in self.fx.iter_mut() {
            match f {
                Fx::Ring { t, r, max, .. } => {
                    *r += (*max - *r) * (dt * 9.0).min(1.0);
                    *t -= dt;
                }
                Fx::Text { t, at, .. } => {
                    *t -= dt;
                    at.y -= dt * 18.0;
                }
                Fx::Flash { t, .. } | Fx::Tracer { t, .. } => *t -= dt,
            }
        }
        self.fx.retain(|f| match f {
            Fx::Ring { t, .. } | Fx::Text { t, .. } | Fx::Flash { t, .. } | Fx::Tracer { t, .. } => *t > 0.0,
        });
    }

    pub fn update_camera(&mut self, dt: f32) {
        // Taken up by the ship: the camera stays on the street to watch it go (a hot extraction
        // rises partway with it).
        let p = match self.extract {
            Some(e) if e.grabbed => {
                if e.kind == Exfil::Hot {
                    e.at.lerp(e.pos + vec2(0.0, 70.0), 0.5)
                } else {
                    e.at
                }
            }
            _ => self.player.m.pos,
        };
        let vw = crate::VIEW_W as f32;
        let vh = crate::VIEW_H as f32;
        let lead = vec2(self.player.m.vel.x * 0.22 + self.player.aim.x * 30.0, self.player.m.vel.y * 0.08);
        let mut tgt = vec2(p.x, p.y - 70.0) + lead;
        // On the street, keep the ground low in frame.
        let g = self.ground();
        tgt.y = tgt.y.min(g + 40.0 - vh * 0.5);
        // A set piece worth seeing whole: pull back towards it.
        if let Some(b) = self.bigs.iter().find(|b| matches!(b.phase, super::setpiece::BPhase::Brace) && matches!(b.kind, super::setpiece::BigK::Plane | super::setpiece::BigK::Wheel | super::setpiece::BigK::Ship | super::setpiece::BigK::Train)) {
            tgt.x = tgt.x * 0.55 + b.focus().x * 0.45;
        }
        // The flurry: all of them in frame, and hold still.
        if let Some(f) = &self.arsenal.sense.flurry {
            tgt = tgt.lerp(vec2(f.mid.x, f.mid.y.min(g + 40.0 - vh * 0.5)), 0.72);
        }
        if let Some(d) = &self.duel {
            tgt.x = p.x + d.dir * 60.0;
        }
        let k = if dt >= 1.0 { 1.0 } else { (dt * 7.0).min(1.0) };
        let ky = if dt >= 1.0 { 1.0 } else { (dt * 4.5).min(1.0) };
        let (mut k, mut ky) = (k, ky);
        if let Some((at, c)) = self.cut_view() {
            tgt = tgt.lerp(vec2(at.x, (at.y - 10.0).min(g + 40.0 - vh * 0.5)), c);
            k = k.max((dt * 14.0).min(1.0));
            ky = k;
        }
        if self.duel.is_some() {
            k = k.max((dt * 16.0).min(1.0));
        }
        self.cam.x += (tgt.x - self.cam.x) * k;
        self.cam.y += (tgt.y - self.cam.y) * ky;
        self.cam.x = self.cam.x.clamp(vw * 0.5, self.world.w as f32 - vw * 0.5);
        self.cam.y = self.cam.y.clamp(vh * 0.5 - 40.0, self.world.h as f32 - vh * 0.5);
    }

    pub fn current_power(&self) -> Option<RKind> {
        self.powers.get(self.power_sel).copied()
    }
}

use super::rival;

/// A colour as a witness would say it.
pub fn colour_name(c: u32) -> &'static str {
    let (r, g, b) = (((c >> 16) & 255) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32);
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    if mx < 60.0 {
        return "BLACK";
    }
    if mx - mn < 24.0 {
        return if mx > 190.0 { "WHITE" } else { "GREY" };
    }
    if r >= g && r >= b {
        if g > b * 1.3 && g > r * 0.55 { if g > r * 0.8 { "YELLOW" } else { "ORANGE" } } else if b > g * 1.2 { "PURPLE" } else if mx < 140.0 && g > b { "BROWN" } else { "RED" }
    } else if g >= r && g >= b {
        "GREEN"
    } else {
        "BLUE"
    }
}

fn mul_rgb(c: u32, k: f32) -> u32 {
    let f = |s: u32| ((((c >> s) & 255) as f32 * k).min(255.0) as u32) << s;
    f(16) | f(8) | f(0)
}
