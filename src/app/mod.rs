//! The window: title, the ship (directives, the skill tree, the archive, settings), the descent,
//! the debrief and the ending. The sim runs at a fixed 60 Hz under whatever the display does.

pub mod audio;
mod music;
pub mod hud;
pub mod keys;
pub mod pad;
pub mod ui;
pub mod sfx_list;
pub mod print;
pub mod panels;
pub mod warmap;
pub mod papers_list;
mod record;
mod credits;
mod store;

use crate::render::{flesh, ship, Frame};
use crate::sim::directive::{self, Directive, Story};
use crate::sim::game::{rank, End, Game, GameCfg};
use crate::sim::gen::District;
use crate::sim::player::Input;
use crate::sim::profile::{skill_cost, Profile, SKILLS};
use crate::sim::rival::RKind;
use crate::{DT, VIEW_H, VIEW_W};
use audio::Audio;
use hud::HudState;
use macroquad::prelude::*;
use ui::*;

pub fn conf() -> Conf {
    // Open at the saved size, and fullscreen from the start if that was the setting.
    let st = if std::env::args().any(|a| a == "--capture") { Default::default() } else { Profile::load().settings };
    let (w, h) = crate::sim::profile::WINDOW_SIZES[st.window as usize % crate::sim::profile::WINDOW_SIZES.len()];
    let icon = |n: u32| crate::render::icon::rgba(n);
    let icon = macroquad::miniquad::conf::Icon { small: icon(16).try_into().unwrap(), medium: icon(32).try_into().unwrap(), big: icon(64).try_into().unwrap() };
    Conf { window_title: "Infringe".into(), window_width: w, window_height: h, fullscreen: st.fullscreen, window_resizable: true, high_dpi: false, sample_count: 1, icon: Some(icon), ..Default::default() }
}

/// Space, Enter, a click or the pad's A: go on.
fn go() -> bool {
    is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) || is_mouse_button_pressed(MouseButton::Left) || pad::menu_ok()
}

/// Escape or the pad's B: back out or skip.
fn esc() -> bool {
    is_key_pressed(KeyCode::Escape) || pad::menu_back()
}

#[derive(Default, Clone, Copy)]
struct Latch {
    jump: bool,
    dash: bool,
    punch: bool,
    grab: bool,
    slam: bool,
    power: bool,
    use_: bool,
    disguise: bool,
    drop: bool,
    sense: bool,
    select: Option<usize>,
}

struct Play {
    g: Game,
    acc: f32,
    latch: Latch,
    paused: bool,
    pause_menu: Menu,
    settings: bool,
    hud: HudState,
    recall: f32,
    #[allow(dead_code)]
    dir_id: Option<String>,
    t: f32,
    leaving: f32,
    /// The controls card (F1), shown by itself on the first descent.
    controls: bool,
    /// Sandbox: the toy in hand, which supe it drops, and the last thing it did.
    toy: usize,
    pick: usize,
    toy_msg: (String, f32),
    /// Every toy at once (TAB).
    shelves: bool,
    /// Comms voices: how much of the current line had typed out last frame.
    voiced: (f32, usize),
    /// Tomorrow's photograph: the frame, how bad it was, and seconds until the shutter goes.
    photo: Option<Vec<u32>>,
    snapped: f32,
    shutter: f32,
    /// Captures only: the call key's held.
    held_call: bool,
}

struct Debrief {
    lines: Vec<(String, String)>,
    rank: String,
    souls: u32,
    headline: String,
    handler: String,
    t: f32,
    ending: bool,
    memory: Option<String>,
    cut: Option<String>,
    /// The chosen path's ending to play.
    epilogue: Option<String>,
    /// Died on a directive: R tries it again.
    retry: Option<Directive>,
    /// The page: the picture that ran, its caption, and what it's the edition for.
    photo: Option<Texture2D>,
    caption: String,
    id: String,
    /// P saved the page: the file, and how long to say so.
    saved: Option<(String, f32)>,
}

/// A run into the Deep.
struct Run {
    depth: u32,
    seed: u64,
    /// The daily descent's date: the same floors and towns for everyone that day.
    daily: Option<String>,
    taken: Vec<crate::sim::deep::Mutation>,
    biomass: f32,
    hp: f32,
    souls: u32,
}

#[derive(PartialEq, Clone, Copy)]
enum ShipView {
    Main,
    Directives,
    Free,
    Evolve,
    Archive,
    Settings,
    Powers,
    Controls,
    Arena,
    /// The war map (`warmap.rs`).
    War,
}

/// Every control, grouped, for the controls screen and the in-game card (F1).
pub const CONTROLS: &[(&str, &[(&str, &str)])] = &[
    ("MOVE", &[("{left} / {right}", "walk (hold {dash} to sprint and smash through)"), ("{jump}", "jump; again in the air to fly"), ("{jump} by a wall", "kick off it; hold {jump} into it to run up"), ("{jump} held / {up}", "climb while flying"), ("{down}", "drop through a floor; land while flying"), ("{dash} tap", "dash (untouchable for a moment)"), ("{dash} held", "sprint on the ground, boost in the air")]),
    ("FIGHT", &[("LMB", "punch (tap again to chain three)"), ("LMB held", "wind up a smash; aim with the mouse"), ("{slam}", "stomp; in the air, dive and slam (off a wall: harder)"), ("RMB", "grab a person, a weapon, a car or a lamp post"), ("{sense} held", "hunt: draw the cursor over the parts you want, let go")]),
    ("HOLDING", &[("RMB", "throw where you aim (hard enough: through walls)"), ("LMB", "swing them (four and they're done), or use the weapon"), ("{use}", "eat them (harvest: heals, feeds)"), ("{slam}", "slam them down; facing a wall, into it (x3)"), ("sprint / fly", "drag them along a wall to grind them")]),
    ("POWERS", &[("1-9", "choose an absorbed power"), ("{power}", "use it (hold {power} for the Lance)"), ("{use}", "absorb a broken supe")]),
    ("DISGUISE", &[("{disguise}", "put on or drop the human shape"), ("{use}", "take a gun from a body, or snatch one from a cop's hands"), ("LMB", "fire the gun (disguised only)"), ("{drop}", "drop the gun")]),
    ("THE STREET", &[("hold {recall}", "call the ship down for you"), ("hold {call}", "signal the ship: spell a call with the move keys, LMB throws the marker"), ("ESC", "pause (rebind keys in Settings)"), ("{controls}", "this card")]),
    ("CONTROLLER", &[("sticks", "move / aim"), ("A  X  B  Y", "jump, punch (hold: smash), grab / throw, slam"), ("RB  LB  R3", "dash / sprint, power (hold for the Lance), hunt (held)"), ("LT  RT", "eat / absorb / take, punch"), ("d-pad", "up disguise, down drop gun, left / right power"), ("Back held  Start", "recall, pause")]),
];

enum Scene {
    Title,
    Ship,
    Play(Box<Play>),
    Debrief(Debrief),
    Ending { i: usize, t: f32 },
    Memory { id: String, i: usize, t: f32 },
    /// A story cutscene, then whatever comes next.
    Cutscene { id: String, i: usize, t: f32, then: Box<Then> },
    /// After the ending: the handler's offer, and your choice.
    Offer { i: usize, t: f32 },
    /// The ending of the path you chose.
    Epilogue { key: String, i: usize, t: f32 },
    /// Between floors of the Deep: pick one of three.
    Mutate { picks: [crate::sim::deep::Mutation; 3], menu: Menu, t: f32 },
    /// The credits roll; `title` says whether it goes back to the title or to the ship.
    Credits { t: f32, title: bool },
    /// The content warning, once, on the first launch.
    Warning { t: f32 },
    /// An act's title card (1-3, 4 the epilogue), then whatever comes next.
    Act { n: usize, t: f32, then: Box<Then> },
}

/// Where a cutscene leads.
enum Then {
    Descend(Directive),
    /// A cutscene, then the rest.
    Cut(String, Box<Then>),
    Memory(String),
    Ending,
    Epilogue(String),
    Ship,
}

struct App {
    profile: Profile,
    story: Story,
    dirs: Vec<Directive>,
    ui: Ui,
    audio: Option<Audio>,
    frame: Frame,
    img: Image,
    tex: Texture2D,
    t: f32,
    scene: Scene,
    view: ShipView,
    menu: Menu,
    sub: Menu,
    ship_line: Option<(String, f32)>,
    free_district: usize,
    free_hour: usize,
    seed: u64,
    /// The war map, and the operation you're on (or were last on).
    war: warmap::WarUi,
    op: Option<crate::sim::operations::Operation>,
    run: Option<Run>,
    /// Settings: reset progress needs a second click.
    reset_arm: bool,
    /// The archive lists scenes instead of memories.
    archive_scenes: bool,
    /// The archive shows achievements.
    archive_ach: bool,
    binds: keys::Binds,
    /// The key-binding list is open; waiting for a key for this action.
    keys_open: bool,
    keys_wait: Option<usize>,
    keys_menu: Menu,
    /// The title screen: its menu, and the save-slot list.
    title_menu: Menu,
    slots_open: bool,
    slot_peek: Vec<Option<Profile>>,
    /// "Not yet" to the handler's offer, this session.
    offer_later: bool,
    /// Died on a staged directive: (its id, the stage to try again from).
    checkpoint: Option<(String, usize)>,
    /// The Peyle Post, set and ready.
    press: print::Press,
    /// How wide the title's pupil is.
    eye_wide: f32,
    /// F3: frame timings over the game.
    perf: bool,
    perf_ms: [f32; 3],
    /// Free descent with the toys out (sandbox).
    toys: bool,
    /// Trailer tools: F2 hides the HUD, F6 records frames.
    clean: bool,
    /// This frame's time step (fixed in captures).
    dt: f32,
    /// The cutscene being played, its portrait image, and how long skip has been held.
    stage: Option<crate::render::cine::Stage>,
    portrait: Image,
    portrait_tex: Texture2D,
    skip_hold: f32,
    /// How far the credits have rolled.
    credits_y: f32,
    rec: record::Recorder,
    /// Captures only: a cursor that stays put (screen fractions).
    fake_mouse: Option<Vec2>,
}

fn typed(s: &str, t: f32) -> String {
    let n = (t * 45.0) as usize;
    s.chars().take(n).collect()
}

impl App {
    fn available(&self, d: &Directive) -> bool {
        if let Some(e) = &d.epilogue {
            return self.profile.ended && self.profile.choice.as_deref() == Some(e.as_str());
        }
        let after_ok = d.after.as_ref().map(|a| self.profile.done.contains_key(a)).unwrap_or(true);
        let req_ok = d.requires_absorbed.iter().all(|k| RKind::from_str(k).map(|k| self.profile.has(k)).unwrap_or(true));
        after_ok && req_ok
    }

    /// Supes the sandbox can drop: the ones you have taken, Wardens, and after the ending Hale and the Prime.
    fn sandbox_supes(&self) -> Vec<RKind> {
        let mut v = self.powers();
        v.push(RKind::Warden);
        if self.profile.ended {
            v.push(RKind::Hale);
            v.push(RKind::Prime);
        }
        v
    }

    fn powers(&self) -> Vec<RKind> {
        RKind::POWERS.into_iter().filter(|k| self.profile.has(*k)).collect()
    }

    fn descend(&mut self, dir: Option<Directive>, district: District, hour: f32) {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407 ^ (get_time() * 1000.0) as u64);
        // The daily descent: the same town on each floor for everyone.
        if let Some(run) = self.run.as_ref().filter(|r| r.daily.is_some()) {
            self.seed = run.seed ^ (run.depth as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
        let hour = if district.off_world() { 13.0 } else { hour };
        // An operation is always the same town, so what you learned on a bad night still holds.
        let op = self.op.clone().filter(|o| dir.as_ref().map(|d| d.id == o.dir.id).unwrap_or(false));
        if let Some(o) = &op {
            self.seed = o.seed;
        }
        let cfg = GameCfg {
            seed: self.seed,
            width: district.width(),
            district,
            hour,
            directive: dir.clone(),
            mods: self.profile.mods(),
            powers: self.powers(),
            disguised: true,
            events: true,
            difficulty: self.profile.settings.difficulty,
            hunters: dir.as_ref().map(|d| d.hunter_level()).unwrap_or((self.profile.absorbed.len() as u8).min(3)),
            tips: self.profile.tips,
            power_tiers: self.profile.power_tiers(),
            rules: self.run.as_ref().map(|r| crate::sim::deep::run_mods(Default::default(), &r.taken).rules).unwrap_or_default(),
            sandbox: if self.toys && dir.is_none() { Some(self.sandbox_supes()) } else { None },
            stage: dir.as_ref().and_then(|d| self.checkpoint.as_ref().filter(|(id, _)| *id == d.id).map(|c| c.1)).unwrap_or(0),
            // An operation brings its own night; a free descent takes what comes.
            conditions: match &op {
                Some(o) => o.conditions.clone(),
                None if dir.is_none() && !self.toys => crate::sim::conditions::roll(self.seed, district),
                None => Vec::new(),
            },
            // The first few missions are for your own hands.
            support: if dir.as_ref().map(|d| d.tutorial || op.is_none() && self.profile.done.len() < 3).unwrap_or(false) { Vec::new() } else { crate::sim::support::loadout(&self.profile) },
            life: crate::sim::life::LifeCfg::from_profile(&self.profile, district),
        };
        self.checkpoint = None;
        let deep = self.run.as_ref().map(|r| (crate::sim::deep::run_mods(cfg.mods, &r.taken), crate::sim::deep::escalation(r.depth), r.biomass, r.hp));
        let mut cfg = cfg;
        if let Some((rm, _, _, _)) = &deep {
            cfg.mods = rm.mods;
        }
        let mut g = Game::new(cfg);
        if let Some(o) = &op {
            g.begin_op(o);
        } else if dir.is_none() && self.profile.war.holds(district) {
            g.infest();
        }
        if let Some((rm, esc, bio, hp)) = deep {
            g.escalate = esc;
            g.player.dmg_taken *= rm.taken * esc.sqrt();
            g.player.hunger_k *= rm.hunger;
            g.player.biomass = bio;
            g.player.hp = g.player.max_hp * hp;
        }
        self.profile.totals.descents += 1;
        self.scene = Scene::Play(Box::new(Play {
            g,
            acc: 0.0,
            latch: Latch::default(),
            paused: false,
            pause_menu: Menu::new(),
            settings: false,
            hud: HudState { recall: 0.0, news_x: screen_width(), keys: [""; 15], face: None, inspect: None },
            recall: 0.0,
            dir_id: dir.map(|d| d.id),
            t: 0.0,
            leaving: 0.0,
            controls: !self.profile.controls_seen,
            toy: 0,
            pick: 0,
            toy_msg: (String::new(), 0.0),
            shelves: false,
            voiced: (0.0, 0),
            photo: None,
            snapped: 0.0,
            shutter: 0.0,
            held_call: false,
        }));
        self.profile.controls_seen = true;
        show_mouse(false);
    }

    fn finish(&mut self, play: &Play) {
        let g = &play.g;
        let died = g.end == Some(End::Death);
        let st = &g.stats;
        let score = st.score(g.world.broken_total, g.heat.max_stars);
        let rk = rank(score).to_string();
        self.profile.tips |= g.tips;
        let mut souls = st.souls;
        let mut done = false;
        let mut memory = None;
        let mut cut = None;
        let mut epilogue = None;
        let mut ending = false;
        let in_run = self.run.is_some();
        let arena = g.dir.as_ref().map(|d| d.def.id.starts_with("arena_")).unwrap_or(false);
        let mut arena_lines: Vec<(String, String)> = Vec::new();
        let op = self.op.clone().filter(|o| g.dir.as_ref().map(|d| d.def.id == o.dir.id).unwrap_or(false));
        if let Some(d) = &g.dir {
            if let Some(o) = &op {
                let f = g.op_facts();
                done = f.won;
                let r = crate::sim::operations::settle(&mut self.profile, o, f);
                souls += r.souls;
                arena_lines = r.lines;
            } else if d.done && in_run {
                done = true;
                souls += d.def.souls;
            } else if d.done && arena {
                done = true;
                // A win pays in full the first time at that tier (or the first rush), a third after.
                let first = if d.def.id == "arena_rush" {
                    self.profile.rush_board.is_empty()
                } else {
                    let tier = d.def.id.rsplit('_').next().and_then(|t| t.parse::<u8>().ok()).unwrap_or(0);
                    d.def.rush.first().map(|k| self.profile.arena.get(k).copied().unwrap_or(0) <= tier).unwrap_or(true)
                };
                souls += if first { d.def.souls } else { d.def.souls / 3 };
                if d.def.id == "arena_rush" {
                    let t = crate::sim::profile::RushTime { supes: d.def.rush.len() as u32, secs: st.time, descent: self.profile.totals.descents };
                    let place = self.profile.post_rush(t);
                    arena_lines.push(("Rush time".into(), format!("{}:{:04.1}", st.time as i32 / 60, st.time % 60.0)));
                    arena_lines.push(("Leaderboard".into(), place.map(|p| format!("#{}", p + 1)).unwrap_or_else(|| "off the board".into())));
                } else if let (Some(k), Some(tier)) = (d.def.rush.first(), d.def.id.rsplit('_').next().and_then(|t| t.parse::<u8>().ok())) {
                    let best = self.profile.arena.entry(k.clone()).or_insert(0);
                    if tier + 1 > *best {
                        *best = tier + 1;
                        arena_lines.push(("New best tier".into(), crate::sim::directive::ARENA_TIERS[tier as usize].0.into()));
                    }
                }
            } else if d.done {
                done = true;
                let replay = self.profile.done.contains_key(&d.def.id);
                souls += if replay && d.def.tutorial { 0 } else if replay && !d.def.side { d.def.souls / 3 } else if replay { d.def.souls / 2 } else { d.def.souls };
                let order = |r: &str| "SABCDE".find(r).unwrap_or(9);
                let best = self.profile.done.get(&d.def.id).cloned().unwrap_or_else(|| "E".into());
                if order(&rk) < order(&best) || !replay {
                    self.profile.done.insert(d.def.id.clone(), rk.clone());
                }
                let met = if g.from_stage > 0 { 0 } else { d.def.challenges_met(st.time, st.best_style, g.low_hp) };
                let had = self.profile.challenges.get(&d.def.id).copied().unwrap_or(0);
                let new = met & !had;
                souls += (d.def.souls as f32 * 0.2 * new.count_ones() as f32) as u32;
                self.profile.challenges.insert(d.def.id.clone(), had | met);
                if let Some(m) = &d.def.memory {
                    if !self.profile.memories.contains(m) {
                        self.profile.memories.push(m.clone());
                        memory = Some(m.clone());
                    }
                }
                if let Some(c) = &d.def.cut_out {
                    if !self.profile.seen.contains(c) {
                        self.profile.seen.push(c.clone());
                        cut = Some(c.clone());
                    }
                }
                if d.def.finale && !self.profile.ended {
                    self.profile.ended = true;
                    ending = true;
                }
                if let Some(e) = &d.def.epilogue {
                    if !self.profile.epilogue_done {
                        self.profile.epilogue_done = true;
                        epilogue = Some(e.clone());
                    }
                }
            }
        }
        if died {
            if !in_run {
                souls /= 2;
            }
            self.profile.totals.deaths += 1;
        }
        // Going viral pays a little: a soul for every 100,000 views, up to 20.
        souls += ((st.views / 100_000.0) as u32).min(20);
        // The sandbox is for play: nothing in it is kept.
        let sandbox = g.sandbox.is_some();
        if sandbox {
            souls = 0;
        }
        for k in st.absorbed.iter().filter(|_| !sandbox) {
            if !self.profile.absorbed.contains(k) && *k != RKind::Prime {
                self.profile.absorbed.push(*k);
            }
        }
        self.profile.souls += souls;
        self.profile.earned += souls as u64;
        self.profile.totals.kills += (st.civ_kills + st.force_kills) as u64;
        self.profile.totals.harvested += st.harvested as u64;
        self.profile.totals.toppled += st.toppled as u64;
        self.profile.totals.cells += g.world.broken_total;
        self.profile.save();
        let mut lines = vec![
            ("Lives ended".to_string(), format!("{}", st.civ_kills + st.force_kills)),
            ("  of them armed".to_string(), format!("{}", st.force_kills)),
            ("Harvested".to_string(), format!("{}", st.harvested)),
            ("Buildings brought down".to_string(), format!("{}", st.toppled)),
            ("Vehicles wrecked".to_string(), format!("{}", st.cars)),
            ("Highest wanted".to_string(), format!("{} / 5", g.heat.max_stars)),
            ("Longest streak".to_string(), format!("{}", st.best_combo)),
            ("Best style".to_string(), crate::sim::style::RANKS[st.best_style.min(6)].0.to_string()),
            ("Time down there".to_string(), format!("{}:{:02}", st.time as i32 / 60, st.time as i32 % 60)),
        ];
        if st.posts > 0 {
            lines.push(("Clips of you online".to_string(), format!("{}  ({} views)", st.posts, crate::app::hud::views(st.views))));
        }
        // Who you met, and what the place will remember.
        if !sandbox {
            lines.extend(crate::sim::life::settle(&mut self.profile, g));
        }
        for k in st.absorbed.iter() {
            lines.push((format!("Absorbed {}", k.name()), "+".into()));
        }
        let mut retry = None;
        if let Some(d) = &g.dir {
            lines.insert(0, (d.def.title.clone(), if done { "COMPLETE".into() } else { "UNFINISHED".into() }));
            for (i, l) in arena_lines.drain(..).enumerate() {
                lines.insert(1 + i, l);
            }
            if arena {
                if died {
                    retry = Some(d.def.clone());
                }
            } else if !in_run {
                if done {
                    let met = if g.from_stage > 0 { 0 } else { d.def.challenges_met(st.time, st.best_style, g.low_hp) };
                    for (i, l) in d.def.challenge_labels().iter().enumerate() {
                        lines.push((l.clone(), if met & (1 << i) != 0 { "MET".into() } else { "missed".into() }));
                    }
                }
                if died || op.is_some() && !done {
                    retry = Some(d.def.clone());
                    if died && d.stage > 0 {
                        self.checkpoint = Some((d.def.id.clone(), d.stage));
                    }
                }
            }
        }
        let mut r = crate::rng::Rng::new(self.seed ^ 7);
        let handler = if died {
            r.pick(&self.story.death).clone()
        } else if done {
            g.dir.as_ref().and_then(|d| d.def.done_lines.first().cloned()).unwrap_or_else(|| r.pick(&self.story.recall).clone())
        } else {
            r.pick(&self.story.recall).clone()
        };
        // Tomorrow's headline: the story's own if you finished it, or whatever the ticker last said.
        let own = if done { g.dir.as_ref().and_then(|d| d.def.paper.get(1).cloned()) } else { None };
        let headline = own.or_else(|| g.news.last().cloned()).unwrap_or_else(|| r.pick(&self.story.news).1.clone());
        // The Deep: a cleared floor goes on to the next; anything else ends the run.
        if let Some(run) = &mut self.run {
            run.souls += souls;
            if done && !died {
                run.biomass = g.player.biomass.max(25.0);
                run.hp = (g.player.hp / g.player.max_hp + 0.35).min(1.0);
                let picks = crate::sim::deep::offer(run.seed, run.depth, self.profile.mods(), &run.taken);
                run.depth += 1;
                self.profile.best_depth = self.profile.best_depth.max(run.depth - 1);
                self.profile.save();
                self.scene = Scene::Mutate { picks, menu: Menu::new(), t: 0.0 };
                show_mouse(true);
                if let Some(a) = &mut self.audio {
                    a.stop_beds();
                }
                return;
            }
            let reached = run.depth - 1;
            let total = run.souls;
            self.profile.best_depth = self.profile.best_depth.max(reached);
            if let Some(date) = &run.daily {
                let best = self.profile.daily.entry(date.clone()).or_insert(0);
                *best = (*best).max(reached);
                let b = *best;
                lines.insert(0, ("DAILY DESCENT".into(), format!("{}  best {}", date, b)));
            }
            self.profile.save();
            lines.insert(0, ("THE DEEP".into(), format!("depth {} reached", reached)));
            lines.insert(1, ("Deepest ever".into(), format!("{}", self.profile.best_depth)));
            lines.insert(2, ("Souls this run".into(), format!("{}", total)));
            self.run = None;
        }
        let facts = (!sandbox).then(|| crate::sim::achieve::RunFacts { best_style: st.best_style, max_stars: g.heat.max_stars, spaced: st.spaced, kills: st.civ_kills + st.force_kills });
        for a in crate::sim::achieve::unlock(&mut self.profile, &self.dirs, facts) {
            lines.insert(1, ("ACHIEVEMENT".into(), a.name.into()));
        }
        self.profile.save();
        let id = g.dir.as_ref().map(|d| d.def.id.clone()).unwrap_or_else(|| "free".into());
        let photo = play.photo.as_ref().map(|px| {
            let (cw, ch) = (480, 480 * print::PHOTO.1 / print::PHOTO.0);
            let crop = ((VIEW_W - cw) / 2, (VIEW_H - ch) / 2 + 14, cw, ch);
            print::texture(print::PHOTO.0, print::PHOTO.1, &crate::render::press::halftone(px, VIEW_W, crop, print::PHOTO.0, print::PHOTO.1))
        });
        let caption = r.pick(&CAPTIONS.map(String::from).to_vec()).clone();
        self.scene = Scene::Debrief(Debrief { lines, rank: rk, souls, headline, handler, t: 0.0, ending, memory, cut, epilogue, retry, photo, caption, id, saved: None });
        show_mouse(true);
        if let Some(a) = &mut self.audio {
            a.stop_beds();
        }
    }

    fn present(&mut self, zoom: f32, shake_px: Vec2) {
        self.frame.rgba(self.img.bytes.as_mut_slice());
        self.tex.update(&self.img);
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / VIEW_W as f32).min(sh / VIEW_H as f32) * (1.0 + zoom);
        let w = VIEW_W as f32 * scale;
        let h = VIEW_H as f32 * scale;
        let _ = shake_px;
        draw_texture_ex(&self.tex, (sw - w) * 0.5, (sh - h) * 0.5, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    }

    /// The cursor on the 640x360 canvas.
    fn cursor_canvas(&self) -> Vec2 {
        let m = self.fake_mouse.map(|f| vec2(f.x * screen_width(), f.y * screen_height())).unwrap_or_else(|| mouse_position().into());
        let (sw, sh) = (screen_width(), screen_height());
        let scale = (sw / VIEW_W as f32).min(sh / VIEW_H as f32);
        vec2((m.x - (sw - VIEW_W as f32 * scale) * 0.5) / scale, (m.y - (sh - VIEW_H as f32 * scale) * 0.5) / scale)
    }

    /// Move a selection among things laid out in space: arrows (or the pad) go to the nearest one
    /// that way, the cursor to whatever it's over. True when it's chosen.
    fn pick_spatial(&mut self, at: &[Vec2], r: f32) -> bool {
        let n = at.len();
        if n == 0 {
            return false;
        }
        self.sub.sel = self.sub.sel.min(n - 1);
        let from = at[self.sub.sel];
        let dir = if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) || pad::menu_right() {
            vec2(1.0, 0.0)
        } else if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) || pad::menu_left() {
            vec2(-1.0, 0.0)
        } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) || pad::menu_down() {
            vec2(0.0, 1.0)
        } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) || pad::menu_up() {
            vec2(0.0, -1.0)
        } else {
            Vec2::ZERO
        };
        if dir != Vec2::ZERO {
            let score = |p: Vec2| {
                let d = p - from;
                let a = d.dot(dir);
                if a < 3.0 { f32::MAX } else { a + (d - dir * a).length() * 1.9 }
            };
            if let Some((i, v)) = at.iter().map(|p| score(*p)).enumerate().min_by(|a, b| a.1.total_cmp(&b.1)) {
                if v < f32::MAX {
                    self.sub.sel = i;
                }
            }
        }
        let c = self.cursor_canvas();
        let over = at.iter().enumerate().map(|(i, p)| (i, (*p - c).length())).filter(|(_, d)| *d < r).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
        if let Some(i) = over {
            if mouse_delta_position().length() > 0.0 {
                self.sub.sel = i;
            }
        }
        is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || pad::menu_ok() || over == Some(self.sub.sel) && is_mouse_button_pressed(MouseButton::Left)
    }

    fn world_to_screen(&self, g: &Game, a: Vec2, zoom: f32) -> Vec2 {
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / VIEW_W as f32).min(sh / VIEW_H as f32) * (1.0 + zoom);
        let ox = (sw - VIEW_W as f32 * scale) * 0.5;
        let oy = (sh - VIEW_H as f32 * scale) * 0.5;
        let (wx, wy) = crate::render::origin(g, Vec2::ZERO);
        vec2(ox + (a.x - wx as f32) * scale, oy + (a.y - wy as f32) * scale)
    }

    fn screen_to_world(&self, g: &Game, m: Vec2, zoom: f32) -> Vec2 {
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / VIEW_W as f32).min(sh / VIEW_H as f32) * (1.0 + zoom);
        let ox = (sw - VIEW_W as f32 * scale) * 0.5;
        let oy = (sh - VIEW_H as f32 * scale) * 0.5;
        let (wx, wy) = crate::render::origin(g, Vec2::ZERO);
        vec2(wx as f32 + (m.x - ox) / scale, wy as f32 + (m.y - oy) / scale)
    }

    fn settings_items(&self, ship: bool) -> Vec<(String, bool)> {
        let mut v = vec![
            (format!("Screen shake: {:.0}%", self.profile.settings.shake * 100.0), true),
            (format!("Volume: {:.0}%", self.profile.settings.volume * 100.0), true),
            (format!("Fullscreen: {}", if self.profile.settings.fullscreen { "on" } else { "off" }), true),
            (format!("Difficulty: {}", crate::sim::game::DIFFICULTY[self.profile.settings.difficulty.min(3) as usize]), true),
            (
                match self.audio.as_ref().map(|a| a.music_tracks()).unwrap_or(0) {
                    0 => "Music: no tracks in assets/music".to_string(),
                    _ => format!("Music: {:.0}%", self.profile.settings.music * 100.0),
                },
                true,
            ),
            (format!("Text size: {:.0}%", self.profile.settings.text * 100.0), true),
            (format!("Screen flashes: {}", if self.profile.settings.flashes { "on" } else { "off" }), true),
            (format!("QTEs: {}", if self.profile.settings.qte_hold { "hold the button" } else { "mash the button" }), true),
            ("Keys: rebind...".to_string(), true),
            ({
                let (w, h) = crate::sim::profile::WINDOW_SIZES[self.profile.settings.window as usize % crate::sim::profile::WINDOW_SIZES.len()];
                format!("Window: {} x {}{}", w, h, if self.profile.settings.fullscreen { " (when not fullscreen)" } else { "" })
            }, true),
        ];
        if ship {
            v.push((if self.reset_arm { "RESET PROGRESS: click again to wipe it all".to_string() } else { "Reset progress".to_string() }, true));
        }
        v.push(("Back".into(), true));
        v
    }

    /// Returns true when Back is chosen.
    fn settings_choose(&mut self, i: usize, ship: bool) -> bool {
        if i != 10 || !ship {
            self.reset_arm = false;
        }
        match i {
            5 => {
                let t = self.profile.settings.text;
                self.profile.settings.text = if t < 1.1 { 1.15 } else if t < 1.25 { 1.3 } else { 1.0 };
            }
            6 => self.profile.settings.flashes = !self.profile.settings.flashes,
            7 => self.profile.settings.qte_hold = !self.profile.settings.qte_hold,
            8 => {
                self.keys_open = true;
                self.keys_wait = None;
                self.keys_menu = Menu::new();
                return false;
            }
            9 => {
                let n = crate::sim::profile::WINDOW_SIZES.len();
                self.profile.settings.window = ((self.profile.settings.window as usize + 1) % n) as u8;
                if !self.profile.settings.fullscreen {
                    let (w, h) = crate::sim::profile::WINDOW_SIZES[self.profile.settings.window as usize];
                    request_new_screen_size(w as f32, h as f32);
                }
            }
            10 if ship => {
                if self.reset_arm {
                    self.reset_arm = false;
                    self.profile.reset();
                    self.profile.seen_intro = true;
                    self.profile.save();
                    self.ship_line = Some(("Everything you were is gone. Begin again.".into(), 0.0));
                } else {
                    self.reset_arm = true;
                }
                return false;
            }
            0 => {
                self.profile.settings.shake = ((self.profile.settings.shake * 4.0).round() as i32 + 1).rem_euclid(5) as f32 / 4.0;
            }
            1 => {
                self.profile.settings.volume = ((self.profile.settings.volume * 10.0).round() as i32 + 1).rem_euclid(11) as f32 / 10.0;
                if let Some(a) = &mut self.audio {
                    a.volume = self.profile.settings.volume;
                }
            }
            2 => {
                self.profile.settings.fullscreen = !self.profile.settings.fullscreen;
                set_fullscreen(self.profile.settings.fullscreen);
            }
            3 => {
                self.profile.settings.difficulty = (self.profile.settings.difficulty + 1) % 4;
            }
            4 => {
                self.profile.settings.music = ((self.profile.settings.music * 10.0).round() as i32 + 1).rem_euclid(11) as f32 / 10.0;
                if let Some(a) = &mut self.audio {
                    a.music_volume = self.profile.settings.music;
                }
            }
            _ => {
                self.profile.save();
                return true;
            }
        }
        self.profile.save();
        false
    }
}

/// The key-binding list. Returns true when it's closed.
fn keys_screen(app: &mut App, x: f32, y: f32) -> bool {
    let s = app.ui.s;
    if let Some(i) = app.keys_wait {
        app.ui.shadow_text(&format!("Press a key for: {}   (Esc or B cancels)", keys::ACTIONS[i].label), x, y - 30.0 * s, 20.0, TEAL, &app.ui.semi);
        if is_key_pressed(KeyCode::Escape) || pad::menu_back() {
            app.keys_wait = None;
        } else if let Some(k) = get_last_key_pressed() {
            if keys::bindable(k) {
                // A key does one thing: whatever had it gets this action's old key.
                let old = app.binds.0[i];
                for j in 0..app.binds.0.len() {
                    if app.binds.0[j] == k {
                        app.binds.0[j] = old;
                    }
                }
                app.binds.0[i] = k;
                app.profile.settings.keys = app.binds.save();
                app.profile.save();
                app.keys_wait = None;
            }
        }
        return false;
    }
    let mut items: Vec<(String, bool)> = keys::ACTIONS.iter().map(|a| (a.label.to_string(), true)).collect();
    items.push(("Reset to defaults".into(), true));
    items.push(("Back".into(), true));
    app.keys_menu.nav(items.len());
    let rows = 11;
    let chosen = app.keys_menu.draw_rows(&app.ui, &items, x, y, 20.0, 26.0, rows);
    // The keys, in their own column.
    for r in 0..rows {
        let i = app.keys_menu.top + r;
        if i < keys::ACTIONS.len() {
            let on = app.keys_menu.sel == i;
            app.ui.shadow_text(app.binds.label(i), x + 240.0 * s, y + r as f32 * 26.0 * s, 20.0, if on { TEAL } else { Color::new(0.75, 0.75, 0.75, 1.0) }, &app.ui.bold);
        }
    }
    if let Some(i) = chosen {
        if i < keys::ACTIONS.len() {
            app.keys_wait = Some(i);
        } else if i == keys::ACTIONS.len() {
            app.binds = keys::Binds::from_settings(&Default::default());
            app.profile.settings.keys.clear();
            app.profile.save();
        } else {
            app.keys_open = false;
            return true;
        }
    }
    if esc() {
        app.keys_open = false;
        return true;
    }
    false
}

/// The practice descent's lesson card, upper middle.
fn lesson_card(ui: &Ui, tu: &crate::sim::tutor::Tutor, b: &keys::Binds) {
    use crate::sim::tutor::LESSONS;
    let Some((title, text)) = LESSONS.get(tu.step) else { return };
    let s = ui.s;
    let sw = screen_width();
    let a = (tu.t * 3.0).min(1.0);
    let w = 600.0 * s;
    let (x, y) = (sw * 0.5 - w * 0.5, 210.0 * s);
    let lines = ui.wrap(&bound(text, b), w - 40.0 * s, 20.0, &ui.med);
    let h = 52.0 * s + lines.len() as f32 * 24.0 * s;
    ui.panel(x, y, w, h);
    ui.shadow_text(&format!("LESSON {} OF {}   {}", tu.step + 1, LESSONS.len(), title), x + 20.0 * s, y + 30.0 * s, 20.0, Color::new(TEAL.r, TEAL.g, TEAL.b, a), &ui.semi);
    for (i, l) in lines.iter().enumerate() {
        ui.shadow_text(l, x + 20.0 * s, y + 58.0 * s + i as f32 * 24.0 * s, 20.0, Color::new(BONE.r, BONE.g, BONE.b, a), &ui.med);
    }
}

/// The sandbox's toy strip, bottom right.
fn toy_bar(ui: &Ui, p: &Play, list: &[RKind]) {
    use crate::sim::toys::Toy;
    let s = ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    let t = Toy::ALL[p.toy];
    let mut name = t.name().to_string();
    if t == Toy::Supe {
        name = format!("{}: {}", name, list.get(p.pick % list.len().max(1)).map(|k| k.name()).unwrap_or("none"));
    }
    if t == Toy::God && p.g.god || t == Toy::Freeze && p.g.arsenal.lab.frozen {
        name.push_str(" (on)");
    }
    let w = 400.0 * s;
    let (x, y) = (sw - w - 16.0 * s, sh - 58.0 * s);
    ui.panel(x, y, w, 48.0 * s);
    ui.shadow_text(&format!("TOY {}/{}  {}", p.toy + 1, Toy::ALL.len(), name), x + 12.0 * s, y + 20.0 * s, 17.0, TEAL, &ui.semi);
    let hint = if t == Toy::Supe { "TAB: all of them   wheel: next   C: which supe   T/middle: use" } else { "TAB: all of them   wheel: next   T/middle click: use at the cursor" };
    ui.shadow_text(hint, x + 12.0 * s, y + 40.0 * s, 14.0, Color::new(0.7, 0.7, 0.7, 1.0), &ui.med);
    if p.toy_msg.1 > 0.0 {
        let a = p.toy_msg.1.min(1.0);
        ui.shadow_text(&p.toy_msg.0, x + 12.0 * s, y - 10.0 * s, 18.0, Color::new(0.9, 0.87, 0.8, a), &ui.semi);
    }
}

fn gather(latch: &mut Latch, b: &keys::Binds) {
    use keys as k;
    latch.jump |= is_key_pressed(b.key(k::JUMP)) || pad::pressed(pad::A);
    latch.dash |= is_key_pressed(b.key(k::DASH)) || is_key_pressed(KeyCode::RightShift) && b.key(k::DASH) == KeyCode::LeftShift || pad::pressed(pad::RB);
    latch.punch |= is_mouse_button_pressed(MouseButton::Left) || pad::pressed(pad::X) || pad::pressed(pad::RT);
    latch.grab |= is_mouse_button_pressed(MouseButton::Right) || pad::pressed(pad::B);
    latch.slam |= is_key_pressed(b.key(k::SLAM)) || pad::pressed(pad::Y);
    latch.power |= is_key_pressed(b.key(k::POWER)) || pad::pressed(pad::LB);
    latch.use_ |= is_key_pressed(b.key(k::USE)) || pad::pressed(pad::LT);
    latch.disguise |= is_key_pressed(b.key(k::DISGUISE)) || pad::pressed(pad::UP) && !pad::down(pad::L3);
    latch.drop |= is_key_pressed(b.key(k::DROP)) || pad::pressed(pad::DOWN) && !pad::down(pad::L3);
    latch.sense |= is_key_pressed(b.key(k::SENSE)) || pad::pressed(pad::R3);
    for (key, i) in [(KeyCode::Key1, 0), (KeyCode::Key2, 1), (KeyCode::Key3, 2), (KeyCode::Key4, 3), (KeyCode::Key5, 4), (KeyCode::Key6, 5), (KeyCode::Key7, 6), (KeyCode::Key8, 7), (KeyCode::Key9, 8)] {
        if is_key_pressed(key) && !b.0.contains(&key) {
            latch.select = Some(i);
        }
    }
}

fn input_now(latch: &Latch, aim: Vec2, b: &keys::Binds) -> Input {
    use keys as k;
    // Signalling (L3 held) reads the d-pad alone: the stick wanders under your thumb.
    let sig = pad::down(pad::L3);
    let ps = if sig { pad::State::default() } else { pad::state() };
    Input {
        left: is_key_down(b.key(k::LEFT)) || is_key_down(KeyCode::Left) || ps.l.x < -0.3 || pad::down(pad::LEFT),
        right: is_key_down(b.key(k::RIGHT)) || is_key_down(KeyCode::Right) || ps.l.x > 0.3 || pad::down(pad::RIGHT),
        up: is_key_down(b.key(k::UP)) || is_key_down(KeyCode::Up) || ps.l.y < -0.5 || sig && pad::down(pad::UP),
        down: is_key_down(b.key(k::DOWN)) || is_key_down(KeyCode::Down) || ps.l.y > 0.5 || sig && pad::down(pad::DOWN),
        jump_p: latch.jump,
        jump_h: is_key_down(b.key(k::JUMP)) || pad::down(pad::A),
        dash_p: latch.dash,
        dash_h: is_key_down(b.key(k::DASH)) || is_key_down(KeyCode::RightShift) && b.key(k::DASH) == KeyCode::LeftShift || pad::down(pad::RB),
        punch_p: latch.punch,
        punch_h: is_mouse_button_down(MouseButton::Left) || pad::down(pad::X) || pad::down(pad::RT),
        grab_p: latch.grab,
        slam_p: latch.slam,
        power_p: latch.power,
        power_h: is_key_down(b.key(k::POWER)) || pad::down(pad::LB),
        use_p: latch.use_,
        disguise_p: latch.disguise,
        drop_p: latch.drop,
        sense_p: latch.sense,
        sense_h: is_key_down(b.key(k::SENSE)) || pad::down(pad::R3),
        call_h: is_key_down(b.key(k::CALL)) || pad::down(pad::L3),
        select: latch.select,
        aim,
    }
}

pub async fn main() {
    let profile = Profile::load();
    let mut app = App {
        story: {
            let mut st = directive::story();
            let lines = st.intro.iter().map(|l| ("J-RV7XBH".to_string(), l.clone())).collect();
            st.cutscenes.push(directive::Cutscene { id: "intro".into(), backdrop: "ship".into(), lines });
            st
        },
        dirs: directive::directives(),
        ui: Ui::new(),
        audio: None,
        frame: Frame::new(),
        img: Image::gen_image_color(VIEW_W as u16, VIEW_H as u16, BLACK),
        tex: Texture2D::from_rgba8(VIEW_W as u16, VIEW_H as u16, &vec![0u8; (VIEW_W * VIEW_H * 4) as usize]),
        t: 0.0,
        scene: Scene::Title,
        view: ShipView::Main,
        menu: Menu::new(),
        sub: Menu::new(),
        ship_line: None,
        free_district: 0,
        free_hour: 1,
        war: Default::default(),
        op: None,
        run: None,
        reset_arm: false,
        archive_scenes: false,
        archive_ach: false,
        binds: keys::Binds::from_settings(&profile.settings.keys),
        keys_open: false,
        keys_wait: None,
        keys_menu: Menu::new(),
        title_menu: Menu::new(),
        slots_open: false,
        slot_peek: Vec::new(),
        offer_later: false,
        checkpoint: None,
        press: print::Press::new(),
        eye_wide: 0.0,
        perf: false,
        perf_ms: [0.0; 3],
        toys: false,
        clean: false,
        dt: DT,
        stage: None,
        portrait: Image::gen_image_color(40, 40, BLACK),
        portrait_tex: Texture2D::from_rgba8(40, 40, &vec![0u8; 40 * 40 * 4]),
        skip_hold: 0.0,
        credits_y: 0.0,
        rec: record::Recorder::new(),
        fake_mouse: None,
        seed: (get_time() * 1e6) as u64 ^ 0x1F2E,
        profile,
    };
    app.tex.set_filter(FilterMode::Nearest);
    if app.profile.settings.fullscreen {
        set_fullscreen(true);
    }
    if !app.profile.settings.warned {
        app.scene = Scene::Warning { t: 0.0 };
    }
    // Sound loads behind the title.
    if std::env::var("INFRINGE_MUTE").is_err() {
        let mut a = Audio::load().await;
        a.volume = app.profile.settings.volume;
        a.music_volume = app.profile.settings.music;
        app.audio = Some(a);
    }
    // --capture <ship|play|rival|debrief|title> <frames> <out.png>: draw a scene and save the screen.
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--store") {
        let dir = args.get(i + 1).cloned().unwrap_or_else(|| "build/store".into());
        store::run(&app.ui, &dir).await;
        return;
    }
    let cap = args.iter().position(|a| a == "--capture").map(|i| {
        (args.get(i + 1).cloned().unwrap_or_default(), args.get(i + 2).and_then(|s| s.parse::<u32>().ok()).unwrap_or(60), args.get(i + 3).cloned().unwrap_or_else(|| "build/capture.png".into()))
    });
    let mut frames = 0u32;
    if let Some((name, _, _)) = &cap {
        app.profile = Profile { souls: 140, ..Default::default() };
        app.profile.seen_intro = true;
        app.profile.controls_seen = name != "controls";
        if let Some(a) = &mut app.audio {
            a.muted = true;
        }
        match name.as_str() {
            "ship" => app.scene = Scene::Ship,
            "war" | "war_won" | "loadout" => {
                app.scene = Scene::Ship;
                warmap::stage(&mut app, &name);
            }
            // An operation in the real window: KIND, DISTRICT, GRADE; FOUND=1 shows you round first,
            // ALARM=1 takes one as well, DONE=1 is the morning after.
            "operation" => {
                app.profile.war.begin(11);
                use crate::sim::operations as ops;
                let env = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.into());
                let k = ops::Kind::ALL.into_iter().find(|k| k.id() == env("KIND", "heist")).unwrap_or(ops::Kind::Heist);
                let d = District::from_str(&env("DISTRICT", "high"));
                let o = ops::make(k, d, env("GRADE", "2").parse().unwrap_or(2), 3, ops::Know::ALL, ops::warden_of(d));
                let (dir, hour) = (o.dir.clone(), o.dir.hour);
                app.op = Some(o);
                app.descend(Some(dir), d, hour);
                if let Scene::Play(p) = &mut app.scene {
                    p.g.banner = None;
                    // DONE=1 finishes it, for the page the morning after.
                    if let (Ok(_), Some(d)) = (std::env::var("DONE"), &mut p.g.dir) {
                        d.done = true;
                        p.g.end = Some(End::Recall);
                    }
                    if std::env::var("FOUND").is_ok() && !p.g.ops.cases.is_empty() {
                        p.g.player.m.pos = p.g.ops.cases[1].pos - vec2(8.0, 0.0);
                        p.g.ops.cases[0].cased = true;
                        for e in p.g.ops.extras.iter_mut().take(1) {
                            e.found = true;
                        }
                        p.latch.use_ = std::env::var("ALARM").is_ok();
                        p.g.lines.clear();
                    }
                }
            }
            "title" => app.scene = Scene::Title,
            "warning" => app.scene = Scene::Warning { t: 1.0 },
            "credits" => {
                app.scene = Scene::Credits { t: 0.0, title: true };
                app.credits_y = 900.0;
            }
            "offer" => {
                app.profile.ended = true;
                app.scene = Scene::Offer { i: app.story.offer.len() - 1, t: 100.0 };
            }
            "epilogue" => app.scene = Scene::Epilogue { key: std::env::var("CUT").unwrap_or_else(|_| "turn".into()), i: 1, t: 100.0 },
            "settings" => {
                app.scene = Scene::Title;
                app.view = ShipView::Settings;
            }
            "keys" => {
                app.scene = Scene::Title;
                app.view = ShipView::Settings;
                app.keys_open = true;
            }
            "controls" => {
                let d = app.dirs.iter().find(|d| d.id == "landfall").cloned();
                app.descend(d, District::High, 17.5);
            }
            "evolve" => {
                app.scene = Scene::Ship;
                app.view = ShipView::Evolve;
            }
            "achievements" => {
                app.scene = Scene::Ship;
                app.view = ShipView::Archive;
                app.archive_ach = true;
                for id in ["practice", "landfall", "first_power", "planned", "most_wanted", "deep_5"] {
                    app.profile.achievements.push(id.into());
                }
            }
            "arena" => {
                app.scene = Scene::Ship;
                app.view = ShipView::Arena;
                app.profile.absorbed = vec![RKind::Paragon, RKind::Bulwark, RKind::Blitz, RKind::Lumen, RKind::Riptide];
                app.profile.arena.insert("paragon".into(), 3);
                app.profile.arena.insert("blitz".into(), 1);
                for (n, t) in [(5, 402.5), (5, 431.0), (4, 300.2), (3, 288.9)] {
                    app.profile.post_rush(crate::sim::profile::RushTime { supes: n, secs: t, descent: 1 });
                }
            }
            "directives" => {
                app.scene = Scene::Ship;
                app.view = ShipView::Directives;
                // Most of the way through, so the list scrolls.
                for d in app.dirs.iter().take(18) {
                    app.profile.done.insert(d.id.clone(), "B".into());
                }
                app.profile.absorbed = vec![RKind::Paragon, RKind::Bulwark, RKind::Blitz, RKind::Lumen];
                if let Ok(id) = std::env::var("DIR") {
                    app.sub.sel = app.dirs.iter().filter(|d| app.available(d)).position(|d| d.id == id).unwrap_or(0);
                }
            }
            // Every toy at once; the hunting sense with marks made; a weapon in the hand (ARM=n).
            "shelves" | "sense" | "weapon" => {
                app.toys = name == "shelves";
                app.profile.absorbed = vec![RKind::Paragon];
                app.descend(None, District::High, if name == "sense" { 19.5 } else { 14.0 });
                if let Scene::Play(p) = &mut app.scene {
                    p.shelves = name == "shelves";
                    p.toy = 7;
                    p.g.banner = None;
                    if name == "sense" {
                        for k in 0..46 {
                            let i = crate::shots::scripted("sense", &mut p.g, k);
                            p.g.step(&i);
                        }
                        p.g.arsenal.sense.held = true;
                        p.g.arsenal.sense.meter = 0.62;
                        p.g.lines.clear();
                    }
                    if name == "weapon" {
                        let n = std::env::var("ARM").ok().and_then(|n| n.parse().ok()).unwrap_or(0usize);
                        let kind = crate::sim::arsenal::ArmK::RACK[n % 8];
                        p.g.player.disguised = false;
                        p.g.player.held = crate::sim::player::Held::Arm { kind, hp: kind.wear() * 2 / 3 };
                    }
                }
                app.fake_mouse = Some(if name == "shelves" { vec2(0.36, 0.52) } else { vec2(0.6, 0.75) });
            }
            "inspect" => {
                app.toys = true;
                app.profile.absorbed = vec![RKind::Paragon];
                app.descend(None, District::High, 14.0);
                if let Scene::Play(p) = &mut app.scene {
                    let at = p.g.player.chest() + vec2(70.0, -20.0);
                    p.g.toy(crate::sim::toys::Toy::Wounded, at, 0);
                    p.g.banner = None;
                }
                app.fake_mouse = Some(vec2(0.395, 0.835));
            }
            "feed" => {
                let d = app.dirs.iter().find(|d| d.id == "the_party").cloned();
                app.descend(d, District::High, 17.5);
                if let Scene::Play(p) = &mut app.scene {
                    use crate::sim::game::Post;
                    p.g.banner = None;
                    p.g.feed.push(Post { handle: "@peyle.mum".into(), caption: "it looked at me. it LOOKED at me".into(), views: 1_240_000.0, rate: 4000.0, t: 3.0 });
                    p.g.feed.push(Post { handle: "@dazza_77".into(), caption: "this is NOT a costume".into(), views: 12_400.0, rate: 900.0, t: 1.0 });
                }
            }
            // At the wheel: the dashboard (CAR=near stands beside one instead).
            "drive" => {
                app.descend(None, District::High, 17.5);
                if let Scene::Play(p) = &mut app.scene {
                    p.g.banner = None;
                    p.g.lines.clear();
                    let (at, y) = (p.g.player.m.pos.x + 16.0, p.g.ground());
                    p.g.player.m.pos.y = y;
                    p.g.player.disguised = true;
                    let v = p.g.vehicles.spawn(crate::sim::vehicles::VKind::Car, at, y, 1.0);
                    if std::env::var("CAR").is_err() {
                        p.g.vehicles.list[v].park();
                        p.g.use_car();
                        p.g.vehicles.list[v].vel.x = 420.0;
                        p.g.vehicles.list[v].hp *= 0.4;
                    } else {
                        p.g.vehicles.list[v].cruise = 0.0;
                        p.g.vehicles.list[v].vel.x = 0.0;
                    }
                }
            }
            "act" => {
                let n = std::env::var("ACT").ok().and_then(|s| s.parse().ok()).unwrap_or(2);
                app.scene = Scene::Act { n, t: 2.4, then: Box::new(Then::Ship) };
            }
            "memory" => {
                let id = std::env::var("MEM").unwrap_or_else(|_| "first".into());
                app.scene = Scene::Memory { id, i: 1, t: 100.0 };
            }
            "cutscene" => {
                let id = std::env::var("CUT").unwrap_or_else(|_| "the_tower".into());
                app.scene = Scene::Cutscene { id, i: 1, t: 100.0, then: Box::new(Then::Ship) };
            }
            "mutate" => {
                app.run = Some(Run { depth: 3, seed: 5, daily: None, taken: vec![crate::sim::deep::Mutation::Hypertrophy, crate::sim::deep::Mutation::SlowBurn], biomass: 60.0, hp: 1.0, souls: 210 });
                app.scene = Scene::Mutate { picks: crate::sim::deep::offer(5, 2, Default::default(), &[]), menu: Menu::new(), t: 0.0 };
            }
            "style" => {
                let d = app.dirs.iter().find(|d| d.id == "the_party").cloned();
                app.descend(d, District::High, 17.5);
                if let Scene::Play(p) = &mut app.scene {
                    use crate::sim::people::How;
                    for h in [How::Punch, How::Throw, How::Wall, How::Slam, How::Crush, How::Wall] {
                        p.g.style.kill(h, false, true);
                    }
                    p.g.player.biomass = 14.0;
                }
            }
            "sandbox" => {
                app.toys = true;
                app.profile.absorbed = vec![RKind::Paragon, RKind::Blitz];
                app.descend(None, District::High, 17.5);
                if let Scene::Play(p) = &mut app.scene {
                    let at = p.g.player.chest() + vec2(120.0, -60.0);
                    p.g.toy(crate::sim::toys::Toy::Crowd, at, 0);
                    p.g.toy(crate::sim::toys::Toy::Supe, at + vec2(80.0, 0.0), 1);
                    p.toy_msg = ("Blitz dropped".into(), 2.0);
                }
            }
            // A stage of a story directive in the real window: DIR=<id>, STAGE=<n>.
            "stage" => {
                let id = std::env::var("DIR").unwrap_or_else(|_| "landfall".into());
                let d = app.dirs.iter().find(|d| d.id == id).cloned().expect("no such directive");
                let n = std::env::var("STAGE").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
                app.checkpoint = Some((id, n));
                let (district, hour) = (District::from_str(&d.district), d.hour);
                app.descend(Some(d), district, hour);
            }
            "finisher" => {
                let d = app.dirs.iter().find(|d| d.id == "the_party").cloned();
                app.descend(d, District::High, 17.5);
                if let Scene::Play(p) = &mut app.scene {
                    let k = std::env::var("RIVAL").ok().and_then(|s| RKind::from_str(&s)).unwrap_or(RKind::Paragon);
                    let at = p.g.player.m.pos + vec2(18.0, 0.0);
                    let r = p.g.spawn_rival_at(k, at);
                    p.g.rivals[r].m.pos = at;
                    p.g.rivals[r].hp = 0.0;
                    p.g.rivals[r].state = crate::sim::rival::RState::Broken;
                    p.g.banner = None;
                    p.latch.use_ = true;
                }
            }
            // A stranger's scene in the real window (ENC=<id>, CLAWS=1 without the coat, ORGANS=a,b,c,
            // TROPHY=<supe>), or a district that remembers you (WEIGHT=).
            "encounter" | "remembered" | "diet" => {
                let env = |k: &str| std::env::var(k).unwrap_or_default();
                app.profile.absorbed = vec![RKind::Paragon, RKind::Bulwark];
                app.profile.memory_trophy = Some(env("TROPHY")).filter(|t| !t.is_empty());
                if let Some(k) = app.profile.memory_trophy.as_deref().and_then(RKind::from_str) {
                    app.profile.absorbed.push(k);
                }
                let w = env("WEIGHT").parse().unwrap_or(if name == "remembered" { 80.0 } else { 0.0 });
                let d = District::from_str(&env("DISTRICT"));
                app.profile.memory_town.insert(d.id().into(), crate::sim::life::memory::TownMemory { weight: w, dead: w as u32 * 2, faith: w * 0.6, coat: 0x8a3a3a, deeds: vec!["cars".into(), "church".into(), "post".into()] });
                app.profile.tips = !0;
                app.descend(None, d, env("HOUR").parse().unwrap_or(16.5));
                if let Scene::Play(p) = &mut app.scene {
                    if name == "encounter" {
                        let x = p.g.player.m.pos.x;
                        p.g.player.disguised = env("CLAWS").is_empty();
                        p.g.stage_scene(&env("ENC"), x + 46.0, 1.0);
                    }
                    let c = p.g.player.chest();
                    for o in env("ORGANS").split(',').filter_map(crate::sim::life::diet::Organ::from_id) {
                        p.g.digest(o, c);
                    }
                    if name == "diet" {
                        let i = p.g.people.spawn(crate::sim::people::Role::Soldier, c.x + 12.0, p.g.player.m.pos.y);
                        p.g.player.disguised = false;
                        p.g.people.list[i].held = true;
                        p.g.people.list[i].ragdoll = true;
                        p.g.player.held = crate::sim::player::Held::Person(i);
                    }
                }
            }
            "power_card" => {
                app.profile.absorbed = vec![RKind::Paragon, RKind::Static];
                let d = app.dirs.iter().find(|d| d.id == "the_party").cloned();
                app.descend(d, District::High, 17.5);
                if let Scene::Play(p) = &mut app.scene {
                    p.g.power_card = 5.0;
                    p.g.banner = None;
                }
            }
            "powers" => {
                app.scene = Scene::Ship;
                app.view = ShipView::Powers;
                app.profile.absorbed = vec![RKind::Paragon, RKind::Bulwark, RKind::Static];
            }
            "tutorial" => {
                let d = app.dirs.iter().find(|d| d.tutorial).cloned();
                app.descend(d, District::High, 14.0);
            }
            "debrief_full" => {
                // The worst case: a directive done with everything, achievements and all.
                let mut lines: Vec<(String, String)> = vec![("CONGREGATION".into(), "COMPLETE".into())];
                for a in ["Most Wanted", "It Was Planned", "Skyline", "Inheritance", "Showstopper"] {
                    lines.push(("ACHIEVEMENT".into(), a.into()));
                }
                for (k, v) in [("Lives ended", "404"), ("  of them armed", "164"), ("Harvested", "14"), ("Buildings brought down", "41"), ("Vehicles wrecked", "66"), ("Highest wanted", "5 / 5"), ("Longest streak", "121"), ("Best style", "SSS"), ("Time down there", "4:04"), ("Absorbed SIR REGAL", "+"), ("Absorbed PONTIFEX", "+")] {
                    lines.push((k.into(), v.into()));
                }
                for (k, v) in [("Finish under 5:30", "MET"), ("Reach S style", "MET"), ("Never fall below half vitae", "missed")] {
                    lines.push((k.into(), v.into()));
                }
                app.scene = Scene::Debrief(Debrief { lines, rank: "S".into(), souls: 862, headline: "SUPE FEARED DEAD: DEP 'NOT CONFIRMING' GRUESOME FOOTAGE OF THE FIGHT ON HIGH STREET LAST NIGHT".into(), handler: "You would kill yourself if you did it like that. Again, and this time with some thought.".into(), t: 5.0, ending: false, memory: None, cut: None, epilogue: None, retry: Some(app.dirs[1].clone()), photo: None, caption: "The scene last night. The Post's photographer is missed by all who knew him.".into(), id: "procession".into(), saved: None });
            }
            // The night's conditions, and the call panel: COND=, CALLS=, TYPED=<strokes so far>.
            "conditions" | "signal" => {
                app.profile.loadout = std::env::var("CALLS").unwrap_or("lash,pod,tendril,eclipse".into()).split(',').map(String::from).collect();
                app.toys = true;
                app.descend(None, District::High, 16.5);
                app.toys = false;
                if let Scene::Play(p) = &mut app.scene {
                    p.g.sandbox = None;
                    let kinds: Vec<_> = std::env::var("COND").unwrap_or_default().split(',').filter_map(crate::sim::conditions::Kind::from_name).collect();
                    p.g.begin_conditions(kinds);
                    p.held_call = name == "signal";
                    if name == "signal" {
                        if let Some(c) = p.g.support.slots.get(1) {
                            let n = std::env::var("TYPED").ok().and_then(|n| n.parse().ok()).unwrap_or(2);
                            p.g.support.typed = c.call.signal().iter().take(n).copied().collect();
                        }
                        p.g.support.slots[0].cool = 21.0;
                    }
                }
            }
            "play" | "rival" | "debrief" => {
                let d = app.dirs.iter().find(|d| d.id == "landfall").cloned();
                app.descend(d, District::High, 17.5);
                if let Scene::Play(p) = &mut app.scene {
                    if name == "rival" {
                        p.g.spawn_rival(RKind::Paragon);
                    }
                    if name == "debrief" {
                        // Something for the photographer, so the page runs a live picture.
                        p.g.stage_action("crowd:12");
                        p.g.shot_worth(50.0);
                        p.g.end = Some(End::Recall);
                    }
                }
            }
            _ => {}
        }
        // TRAILER=1: record the capture's frames and hide the HUD (checks the trailer tools).
        if std::env::var("TRAILER").is_ok() {
            app.clean = true;
            app.rec.start(VIEW_W as u32, VIEW_H as u32);
        }
    }
    loop {
        let dt = if cap.is_some() { DT } else { get_frame_time().min(0.1) };
        app.dt = dt;
        app.t += dt;
        pad::poll();
        app.ui.begin(app.t);
        app.ui.ts = app.profile.settings.text;
        clear_background(BLACK);
        if !matches!(app.scene, Scene::Play(_)) {
            let quiet = matches!(app.scene, Scene::Ending { .. } | Scene::Memory { .. } | Scene::Cutscene { .. } | Scene::Offer { .. } | Scene::Epilogue { .. } | Scene::Credits { .. } | Scene::Warning { .. } | Scene::Act { .. });
            if let Some(a) = &mut app.audio {
                a.hum(false);
                a.music(if quiet { None } else { Some("ship") }, dt);
            }
        }
        let scene = std::mem::replace(&mut app.scene, Scene::Title);
        app.scene = match scene {
            Scene::Title => title(&mut app),
            Scene::Ship => ship_scene(&mut app, dt),
            Scene::Play(p) => play(&mut app, p, dt),
            Scene::Debrief(d) => debrief(&mut app, d, dt),
            Scene::Ending { i, t } => ending(&mut app, i, t + dt),
            Scene::Memory { id, i, t } => memory(&mut app, id, i, t + dt),
            Scene::Cutscene { id, i, t, then } => cutscene(&mut app, id, i, t + dt, then),
            Scene::Credits { t, title } => credits_roll(&mut app, t + dt, title),
            Scene::Warning { t } => warning(&mut app, t + dt),
            Scene::Offer { i, t } => offer(&mut app, i, t + dt),
            Scene::Epilogue { key, i, t } => epilogue(&mut app, key, i, t + dt),
            Scene::Mutate { picks, menu, t } => mutate(&mut app, picks, menu, t + dt),
            Scene::Act { n, t, then } => act_card(&mut app, n, t + dt, then),
        };
        if let Some((_, n, out)) = &cap {
            frames += 1;
            if frames >= *n {
                let img = get_screen_data();
                let (w, h) = (img.width as u32, img.height as u32);
                let mut png = image::RgbaImage::new(w, h);
                for y in 0..h {
                    for x in 0..w {
                        let i = (((h - 1 - y) * w + x) * 4) as usize;
                        png.put_pixel(x, y, image::Rgba([img.bytes[i], img.bytes[i + 1], img.bytes[i + 2], 255]));
                    }
                }
                let _ = png.save(out);
                break;
            }
        }
        next_frame().await;
    }
}

/// The controls, in two columns of groups.
/// Put the player's keys into a controls line ("{jump}" becomes "SPACE").
fn bound(text: &str, b: &keys::Binds) -> String {
    let mut out = text.to_string();
    for (i, a) in keys::ACTIONS.iter().enumerate() {
        out = out.replace(&format!("{{{}}}", a.id), b.label(i));
    }
    out
}

pub fn draw_controls(ui: &Ui, x: f32, y: f32, w: f32, b: &keys::Binds) {
    let s = ui.s;
    let col_w = w * 0.5;
    let mut cy = [y, y];
    for (gi, (head, rows)) in CONTROLS.iter().enumerate() {
        let c = if gi < 3 { 0 } else { 1 };
        let cx = x + col_w * c as f32;
        ui.shadow_text(head, cx, cy[c], 18.0, TEAL, &ui.bold);
        cy[c] += 24.0 * s;
        for (k, v) in rows.iter() {
            ui.shadow_text(&bound(k, b), cx, cy[c], 16.0, BONE, &ui.bold);
            ui.shadow_text(&bound(v, b), cx + 120.0 * s, cy[c], 16.0, Color::new(0.8, 0.8, 0.8, 1.0), &ui.med);
            cy[c] += 19.0 * s;
        }
        cy[c] += 10.0 * s;
    }
}

fn slot_line(p: &Option<Profile>, slot: u8) -> String {
    match p {
        None => format!("SLOT {}   empty", slot + 1),
        Some(p) => {
            let story = p.done.keys().filter(|k| !k.starts_with("deep_")).count();
            let (lv, _) = p.infamy();
            format!("SLOT {}   {} souls   {} directives   {}{}", slot + 1, p.souls, story, crate::sim::profile::INFAMY[lv].0, if p.ended { "   (ended)" } else { "" })
        }
    }
}

/// First launch: what's in the game, and the two settings that matter most for it, before the
/// title.
fn warning(app: &mut App, t: f32) -> Scene {
    let sw = screen_width();
    let sh = screen_height();
    let s = app.ui.s;
    clear_background(Color::new(0.03, 0.02, 0.02, 1.0));
    let a = (t / 0.6).min(1.0);
    let x = sw * 0.5 - 300.0 * s;
    app.ui.shadow_text("CONTENT WARNING", x, sh * 0.2, 30.0, Color::new(0.95, 0.35, 0.3, a), &app.ui.bold);
    let text = [
        "Infringe is a game about overwhelming power used on ordinary people.",
        "It has frequent, graphic violence against civilians: blood, dismemberment and gore.",
        "It also has screen flashes, impact frames and screen shake. You can turn them down now, or",
        "at any time in Settings.",
    ];
    for (k, l) in text.iter().enumerate() {
        app.ui.shadow_text(l, x, sh * 0.2 + (48.0 + k as f32 * 28.0) * s, 20.0, Color::new(BONE.r, BONE.g, BONE.b, a), &app.ui.med);
    }
    let st = &app.profile.settings;
    let items = vec![
        (format!("Screen flashes and impact frames: {}", if st.flashes { "on" } else { "off" }), true),
        (format!("Screen shake: {:.0}%", st.shake * 100.0), true),
        ("CONTINUE".to_string(), true),
    ];
    app.sub.nav(items.len());
    if let Some(i) = app.sub.draw(&app.ui, &items, x, sh * 0.2 + 190.0 * s, 24.0, 38.0) {
        match i {
            0 => app.profile.settings.flashes = !app.profile.settings.flashes,
            1 => app.profile.settings.shake = ((app.profile.settings.shake * 4.0).round() as i32 + 1).rem_euclid(5) as f32 / 4.0,
            _ => {
                app.profile.settings.warned = true;
                app.profile.save();
                app.sub = Menu::new();
                return Scene::Title;
            }
        }
    }
    Scene::Warning { t }
}

fn title(app: &mut App) -> Scene {
    let sw = screen_width();
    let sh = screen_height();
    let s = app.ui.s;
    // Something in the wall is watching the cursor. It blinks; it likes NEW GAME best.
    let cur = app.cursor_canvas();
    let sub = app.slots_open || app.view == ShipView::Settings;
    let keen = if !sub && app.title_menu.sel == 0 { 1.0 } else { 0.25 };
    app.eye_wide += (keen - app.eye_wide) * (app.dt * 5.0).min(1.0);
    let blink = (app.t % 5.3) - 5.0;
    let lid = if blink > 0.0 { 1.0 - (blink / 0.15 - 1.0).abs() } else { 0.04 + 0.05 * (app.t * 0.9).sin().abs() };
    let open = (app.t / 1.6).min(1.0);
    flesh::wall(&mut app.frame.c, app.t, if sub { 0.55 } else { 0.95 });
    flesh::eye(&mut app.frame.c, vec2(462.0, 150.0), 92.0, cur, (lid + (1.0 - open)).min(1.0), app.eye_wide, app.t);
    app.present(0.0, Vec2::ZERO);
    let k = (app.t * 1.3).sin() * 0.5 + 0.5;
    let lx = sw * 0.5 - 570.0 * s;
    if !sub {
        // The name, bleeding.
        let w = app.ui.measure("INFRINGE", 132.0, &app.ui.head);
        for (i, (dx, len)) in [(0.045, 46.0f32), (0.19, 22.0), (0.33, 74.0), (0.52, 30.0), (0.61, 58.0), (0.80, 18.0), (0.93, 40.0)].iter().enumerate() {
            let l = len * s * (app.t * 0.25 - i as f32 * 0.06).clamp(0.0, 1.0);
            let x = lx + w * dx;
            draw_rectangle(x, 190.0 * s, 4.0 * s, l, BLOOD);
            draw_circle(x + 2.0 * s, 190.0 * s + l, 3.6 * s, BLOOD);
        }
        app.ui.text("INFRINGE", lx + 5.0 * s, 197.0 * s, 132.0, Color::new(0.0, 0.0, 0.0, 0.6), &app.ui.head);
        app.ui.text("INFRINGE", lx, 192.0 * s, 132.0, Color::new(0.93, 0.90, 0.84, 1.0), &app.ui.head);
        app.ui.shadow_text("PEYLEOFSHIRE IS SOFT", lx + 4.0 * s, 284.0 * s, 24.0, Color::new(TEAL.r, TEAL.g, TEAL.b, 0.7 + 0.3 * k), &app.ui.semi);
    } else {
        app.ui.shadow_text("INFRINGE", lx, 92.0 * s, 64.0, Color::new(0.93, 0.90, 0.84, 1.0), &app.ui.head);
    }
    app.ui.text("A game about overwhelming power. Contains graphic violence and gore.", 20.0 * s, sh - 20.0 * s, 15.0, Color::new(0.6, 0.6, 0.6, 1.0), &app.ui.med);
    let ver = format!("v{}", env!("CARGO_PKG_VERSION"));
    app.ui.text(&ver, sw - 70.0 * s, sh - 20.0 * s, 15.0, Color::new(0.5, 0.5, 0.5, 1.0), &app.ui.med);
    let x = lx + 30.0 * s;
    let y = if sub { 190.0 * s } else { 340.0 * s };
    if app.slots_open {
        if app.slot_peek.len() != crate::sim::profile::SLOTS as usize {
            app.slot_peek = (0..crate::sim::profile::SLOTS).map(Profile::peek).collect();
        }
        app.ui.panel(x - 30.0 * s, y - 50.0 * s, 560.0 * s, 230.0 * s);
        app.ui.shadow_text("SAVE SLOTS", x, y - 18.0 * s, 18.0, TEAL, &app.ui.semi);
        let mut items: Vec<(String, bool)> = (0..crate::sim::profile::SLOTS).map(|i| (format!("{}{}", slot_line(&app.slot_peek[i as usize], i), if i == app.profile.slot { "   <" } else { "" }), true)).collect();
        items.push(("BACK".into(), true));
        app.title_menu.nav(items.len());
        if let Some(i) = app.title_menu.draw(&app.ui, &items, x, y + 20.0 * s, 22.0, 34.0) {
            if i < crate::sim::profile::SLOTS as usize {
                // Change slot; your settings come with you.
                app.profile.save();
                let settings = app.profile.settings.clone();
                app.profile = Profile::load_slot(i as u8);
                app.profile.settings = settings;
                app.profile.save();
                app.run = None;
                app.slot_peek.clear();
            }
            app.slots_open = false;
            app.title_menu = Menu::new();
        }
        if esc() {
            app.slots_open = false;
            app.title_menu = Menu::new();
        }
        return Scene::Title;
    }
    if app.view == ShipView::Settings {
        app.ui.panel(x - 30.0 * s, y - 50.0 * s, 600.0 * s, 470.0 * s);
        if app.keys_open {
            keys_screen(app, x, y + 10.0 * s);
        } else {
            let items = app.settings_items(false);
            app.sub.nav(items.len());
            if let Some(i) = app.sub.draw(&app.ui, &items, x, y, 22.0, 30.0) {
                if app.settings_choose(i, false) {
                    app.view = ShipView::Main;
                }
            }
            if esc() {
                app.view = ShipView::Main;
            }
        }
        return Scene::Title;
    }
    let fresh = !app.profile.seen_intro && app.profile.totals.descents == 0;
    let items = vec![
        (if fresh { "NEW GAME".to_string() } else { "CONTINUE".to_string() }, true),
        ("SAVE SLOTS".to_string(), true),
        ("SETTINGS".to_string(), true),
        ("CREDITS".to_string(), true),
        ("QUIT".to_string(), true),
    ];
    app.ui.shadow_text(&slot_line(&if fresh { None } else { Some(app.profile.clone()) }, app.profile.slot), lx + 4.0 * s, y - 24.0 * s, 17.0, Color::new(0.75, 0.7, 0.68, 1.0), &app.ui.med);
    app.title_menu.nav(items.len());
    if let Some(i) = app.title_menu.draw(&app.ui, &items, x, y + 24.0 * s, 34.0, 48.0) {
        if let Some(a) = &mut app.audio {
            a.cue(crate::sim::Cue::Ui, Vec2::ZERO);
        }
        match i {
            0 => {
                app.title_menu = Menu::new();
                if !app.profile.seen_intro {
                    // The handler wakes you: the intro, staged on the ship like any other scene.
                    app.profile.seen_intro = true;
                    app.profile.save();
                    return Scene::Cutscene { id: "intro".into(), i: 0, t: 0.0, then: Box::new(Then::Ship) };
                }
                greet(app);
                return Scene::Ship;
            }
            1 => {
                app.slots_open = true;
                app.slot_peek.clear();
                app.title_menu = Menu::new();
                app.title_menu.sel = app.profile.slot as usize;
            }
            2 => {
                app.view = ShipView::Settings;
                app.sub = Menu::new();
            }
            3 => {
                app.title_menu = Menu::new();
                return Scene::Credits { t: 0.0, title: true };
            }
            _ => {
                app.profile.save();
                std::process::exit(0);
            }
        }
    }
    Scene::Title
}

fn greet(app: &mut App) {
    let i = app.profile.greeted as usize % app.story.greetings.len();
    app.profile.greeted += 1;
    app.ship_line = Some((app.story.greetings[i].clone(), 0.0));
}

fn ship_scene(app: &mut App, dt: f32) -> Scene {
    if app.profile.ended && app.profile.choice.is_none() && !app.offer_later && !app.story.offer.is_empty() {
        return Scene::Offer { i: 0, t: 0.0 };
    }
    let beat = app.ship_line.as_ref().map(|(_, t)| if *t < 3.0 { (t * 9.0).sin().abs() * 0.5 } else { 0.0 }).unwrap_or(0.0);
    let specimens = (app.profile.totals.harvested as usize / 3).min(6);
    match app.view {
        ShipView::Evolve => {
            flesh::wall(&mut app.frame.c, app.t, 0.6);
            let tiers: Vec<f32> = SKILLS.iter().map(|k| app.profile.tier(k.id) as f32 / k.tiers as f32).collect();
            let can: Vec<bool> = SKILLS.iter().map(|k| app.profile.tier(k.id) < k.tiers && app.profile.souls >= skill_cost(app.profile.tier(k.id))).collect();
            flesh::body(&mut app.frame.c, &tiers, &can, app.sub.sel, app.t);
        }
        ShipView::Powers => {
            flesh::wall(&mut app.frame.c, app.t, 0.6);
            let ps = app.powers();
            let have: Vec<bool> = RKind::POWERS.iter().map(|k| ps.contains(k)).collect();
            let tiers: Vec<u8> = RKind::POWERS.iter().map(|k| app.profile.power_tier(*k)).collect();
            let sel = ps.get(app.sub.sel).and_then(|k| k.slot()).unwrap_or(99);
            flesh::jars(&mut app.frame.c, &have, &tiers, sel, app.t);
        }
        ShipView::War => warmap::paint(app),
        ShipView::Main => ship::ship(&mut app.frame.c, app.t, specimens, beat),
        _ => flesh::wall(&mut app.frame.c, app.t, 0.62),
    }
    app.present(0.0, Vec2::ZERO);
    show_mouse(true);
    let sw = screen_width();
    let sh = screen_height();
    let s = app.ui.s;
    let x = 50.0 * s;
    // Souls.
    let souls = format!("{} SOULS", app.profile.souls);
    let w = app.ui.measure(&souls, 26.0, &app.ui.bold);
    app.ui.shadow_text(&souls, sw - w - 30.0 * s, 44.0 * s, 26.0, TEAL, &app.ui.bold);
    let (lv, k) = app.profile.infamy();
    let inf = format!("INFAMY {}: {}", lv + 1, crate::sim::profile::INFAMY[lv].0);
    let w = app.ui.measure(&inf, 17.0, &app.ui.semi);
    app.ui.shadow_text(&inf, sw - w - 30.0 * s, 68.0 * s, 17.0, BONE, &app.ui.semi);
    let bw = 180.0 * s;
    draw_rectangle(sw - bw - 30.0 * s, 76.0 * s, bw, 5.0 * s, Color::new(0.1, 0.1, 0.1, 0.8));
    draw_rectangle(sw - bw - 30.0 * s, 76.0 * s, bw * k, 5.0 * s, BLOOD);
    // The handler's line.
    let speaks = matches!(app.view, ShipView::Main | ShipView::Free);
    if let Some((line, t)) = app.ship_line.as_mut().filter(|_| speaks) {
        *t += dt;
        let shown = typed(line, *t);
        app.ui.center("J-RV7XBH", sw * 0.5, sh - 92.0 * s, 16.0, TEAL, &app.ui.semi);
        for (k, l) in app.ui.wrap(&shown, sw * 0.6, 22.0, &app.ui.med).iter().enumerate() {
            app.ui.center(l, sw * 0.5, sh - 64.0 * s + k as f32 * 24.0 * s, 22.0, BONE, &app.ui.med);
        }
    }
    let back = esc() || is_mouse_button_pressed(MouseButton::Right);
    match app.view {
        ShipView::Main => {
            app.ui.panel(x - 24.0 * s, 70.0 * s, 400.0 * s, 500.0 * s);
            app.ui.shadow_text("THE TABLE", x, 104.0 * s, 20.0, TEAL, &app.ui.semi);
            let self_deep_open = app.profile.ended || app.profile.done.contains_key("the_party");
            let items: Vec<(String, bool)> = vec![
                ("DIRECTIVES".into(), true),
                ("FREE DESCENT".into(), true),
                (if self_deep_open { format!("THE DEEP  (best {})", app.profile.best_depth) } else { "THE DEEP  (after Act I)".into() }, self_deep_open),
                (if self_deep_open { format!("DAILY DESCENT  (today {})", app.profile.daily.get(&crate::sim::deep::today()).map(|d| format!("depth {}", d)).unwrap_or_else(|| "not yet".into())) } else { "DAILY DESCENT  (after Act I)".into() }, self_deep_open),
                (if app.powers().is_empty() { "ARENA  (take a supe first)".into() } else { "ARENA".into() }, !app.powers().is_empty()),
                ("EVOLVE".into(), true),
                (format!("POWERS  ({})", app.powers().len()), !app.powers().is_empty()),
                ("ARCHIVE".into(), true),
                ("CONTROLS".into(), true),
                ("SETTINGS".into(), true),
                ("LEAVE".into(), true),
            ];
            // The war sits next to the free descents.
            let mut items = items;
            let war_open = crate::sim::operations::open(&app.profile);
            let w = &app.profile.war;
            items.insert(1, (if !war_open { "THE COUNTY  (after Act I)".into() } else if w.raid.is_some() { format!("THE COUNTY  ({} of 11, RAID)", w.held()) } else { format!("THE COUNTY  ({} of 11)", w.held()) }, war_open));
            app.menu.nav(items.len());
            if let Some(i) = app.menu.draw(&app.ui, &items, x, 142.0 * s, 30.0, 34.5) {
                if i == 1 {
                    warmap::enter(app);
                    return Scene::Ship;
                }
                let i = if i > 1 { i - 1 } else { i };
                if let Some(a) = &mut app.audio {
                    a.cue(crate::sim::Cue::Ui, Vec2::ZERO);
                }
                app.sub = Menu::new();
                match i {
                    0 => app.view = ShipView::Directives,
                    1 => app.view = ShipView::Free,
                    2 => {
                        app.seed ^= (get_time() * 1e6) as u64;
                        app.run = Some(Run { depth: 1, seed: app.seed, daily: None, taken: Vec::new(), biomass: 70.0, hp: 1.0, souls: 0 });
                        app.profile.deep_runs += 1;
                        let d = crate::sim::deep::floor(1, app.seed);
                        let district = District::from_str(&d.district);
                        let hour = d.hour;
                        app.descend(Some(d), district, hour);
                        return std::mem::replace(&mut app.scene, Scene::Ship);
                    }
                    3 => {
                        let date = crate::sim::deep::today();
                        let seed = crate::sim::deep::daily_seed(&date);
                        app.run = Some(Run { depth: 1, seed, daily: Some(date), taken: Vec::new(), biomass: 70.0, hp: 1.0, souls: 0 });
                        app.profile.deep_runs += 1;
                        let d = crate::sim::deep::floor(1, seed);
                        let district = District::from_str(&d.district);
                        let hour = d.hour;
                        app.descend(Some(d), district, hour);
                        return std::mem::replace(&mut app.scene, Scene::Ship);
                    }
                    4 => app.view = ShipView::Arena,
                    5 => app.view = ShipView::Evolve,
                    6 => app.view = ShipView::Powers,
                    7 => app.view = ShipView::Archive,
                    8 => app.view = ShipView::Controls,
                    9 => {
                        app.reset_arm = false;
                        app.view = ShipView::Settings;
                    }
                    _ => {
                        app.profile.save();
                        std::process::exit(0);
                    }
                }
            }
        }
        ShipView::Directives => {
            let list: Vec<Directive> = app.dirs.iter().filter(|d| app.available(d)).cloned().collect();
            app.ui.panel(x - 24.0 * s, 40.0 * s, 500.0 * s, sh - 80.0 * s);
            app.ui.shadow_text("TONIGHT'S STORIES", x, 78.0 * s, 26.0, BONE, &app.ui.head);
            app.ui.shadow_text(&format!("{} SOULS", app.profile.souls), x + 330.0 * s, 76.0 * s, 20.0, TEAL, &app.ui.bold);
            let items: Vec<(String, bool)> = list
                .iter()
                .map(|d| {
                    let ch = app.profile.challenges.get(&d.id).copied().unwrap_or(0).count_ones();
                    let rk = app.profile.done.get(&d.id).map(|r| format!("  [{}] {}/3", r, ch)).unwrap_or_default();
                    let act = if d.side { "SIDE" } else { ["I", "II", "III"][(d.act as usize).saturating_sub(1).min(2)] };
                    let fresh = if app.profile.done.contains_key(&d.id) { "" } else { "  NEW" };
                    (format!("{}  {}{}{}", act, d.title, rk, fresh), true)
                })
                .chain(std::iter::once(("BACK".into(), true)))
                .collect();
            app.sub.nav(items.len());
            let rows = (((sh - 180.0 * s) / (30.0 * s)) as usize).max(4);
            let chosen = app.sub.draw_rows(&app.ui, &items, x, 124.0 * s, 22.0, 30.0, rows);
            if let Some(d) = list.get(app.sub.sel) {
                front_page(app, d, x + 510.0 * s, 26.0 * s, sw - x - 536.0 * s, sh - 60.0 * s);
            }
            if let Some(i) = chosen {
                if i < list.len() {
                    let d = list[i].clone();
                    // The act's title card the first time into it, then the cutscene, then down.
                    let act = if d.epilogue.is_some() { 4 } else if !d.side && d.act >= 1 { d.act as usize } else { 0 };
                    let card = format!("act_{}", act);
                    let mut next = Then::Descend(d.clone());
                    if let Some(c) = d.cut_in.clone().filter(|c| !app.profile.seen.contains(c)) {
                        app.profile.seen.push(c.clone());
                        next = Then::Cut(c, Box::new(next));
                    }
                    if act > 0 && !app.profile.seen.contains(&card) {
                        app.profile.seen.push(card);
                        return Scene::Act { n: act, t: 0.0, then: Box::new(next) };
                    }
                    return finish_cut(app, next);
                }
                app.view = ShipView::Main;
            }
            if back {
                app.view = ShipView::Main;
            }
        }
        ShipView::Arena => {
            use crate::sim::directive::{boss_rush, rematch, ARENA_TIERS};
            app.ui.panel(x - 24.0 * s, 70.0 * s, sw - 2.0 * x + 24.0 * s, sh - 200.0 * s);
            app.ui.shadow_text("ARENA — DECON grows them back", x, 104.0 * s, 20.0, TEAL, &app.ui.semi);
            let ks = app.powers();
            let mut items: Vec<(String, bool)> = ks
                .iter()
                .map(|k| {
                    let best = app.profile.arena.get(k.id()).copied().unwrap_or(0) as usize;
                    let pips: String = (0..3).map(|i| if i < best { '#' } else { '-' }).collect();
                    let next = ARENA_TIERS[best.min(2)];
                    (format!("{}  [{}]  next: {}  +{}", k.name(), pips, next.0, next.2), true)
                })
                .collect();
            items.push((if ks.len() >= 2 { format!("BOSS RUSH  ({} supes)", ks.len()) } else { "BOSS RUSH  (take two supes)".into() }, ks.len() >= 2));
            items.push(("BACK".into(), true));
            app.sub.nav(items.len());
            let chosen = app.sub.draw(&app.ui, &items, x, 150.0 * s, 22.0, 30.0);
            let bx = sw * 0.58;
            app.ui.shadow_text("BOSS RUSH BOARD", bx, 160.0 * s, 20.0, TEAL, &app.ui.semi);
            if app.profile.rush_board.is_empty() {
                app.ui.shadow_text("No times yet.", bx, 192.0 * s, 18.0, Color::new(0.6, 0.6, 0.6, 1.0), &app.ui.med);
            }
            for (i, r) in app.profile.rush_board.iter().enumerate() {
                let line = format!("{:>2}.  {} supes   {}:{:04.1}", i + 1, r.supes, r.secs as i32 / 60, r.secs % 60.0);
                app.ui.shadow_text(&line, bx, 192.0 * s + i as f32 * 24.0 * s, 18.0, if i == 0 { GOLD } else { BONE }, &app.ui.med);
            }
            app.ui.shadow_text("Every win pays souls. Beat a tier to open the next.", x, sh - 150.0 * s, 16.0, Color::new(0.7, 0.7, 0.7, 1.0), &app.ui.med);
            if let Some(i) = chosen {
                let dir = if i < ks.len() {
                    let best = app.profile.arena.get(ks[i].id()).copied().unwrap_or(0) as usize;
                    Some(rematch(ks[i], best.min(2)))
                } else if i == ks.len() {
                    Some(boss_rush(&ks))
                } else {
                    app.view = ShipView::Main;
                    None
                };
                if let Some(d) = dir {
                    let district = District::from_str(&d.district);
                    let hour = d.hour;
                    app.descend(Some(d), district, hour);
                    return std::mem::replace(&mut app.scene, Scene::Ship);
                }
            }
            if back {
                app.view = ShipView::Main;
            }
        }
        ShipView::War => {
            if let Some(next) = warmap::screen(app, back) {
                return next;
            }
        }
        ShipView::Free => {
            app.ui.panel(x - 24.0 * s, 70.0 * s, 460.0 * s, 340.0 * s);
            app.ui.shadow_text("FREE DESCENT", x, 104.0 * s, 20.0, TEAL, &app.ui.semi);
            let moon_open = app.profile.done.contains_key("dark_side") || app.profile.ended;
            let orbit_open = app.profile.done.contains_key("cold_open") || app.profile.ended;
            let districts: Vec<District> = District::ALL.into_iter().filter(|d| match d {
                District::Moon => moon_open,
                District::Orbit => orbit_open,
                _ => true,
            }).collect();
            app.free_district %= districts.len();
            let hours = [("Morning", 9.0), ("Dusk", 18.5), ("Night", 23.0)];
            let items = vec![
                (format!("Where: {}", districts[app.free_district].name()), true),
                (format!("When: {}", hours[app.free_hour].0), true),
                (format!("Toys: {}", if app.toys { "OUT (sandbox, nothing kept)" } else { "away" }), true),
                ("DESCEND".into(), true),
                ("BACK".into(), true),
            ];
            app.sub.nav(items.len());
            if let Some(i) = app.sub.draw(&app.ui, &items, x, 150.0 * s, 26.0, 36.0) {
                match i {
                    0 => app.free_district = (app.free_district + 1) % districts.len(),
                    1 => app.free_hour = (app.free_hour + 1) % hours.len(),
                    2 => app.toys = !app.toys,
                    3 => {
                        app.descend(None, districts[app.free_district], hours[app.free_hour].1);
                        return std::mem::replace(&mut app.scene, Scene::Ship);
                    }
                    _ => app.view = ShipView::Main,
                }
            }
            app.ui.shadow_text(if app.toys { "Toys out: drop supes, crowds, gas, weather. Nothing is kept." } else { "No directive. At five stars the DEP sends a supe." }, x, 360.0 * s, 16.0, Color::new(0.7, 0.7, 0.7, 1.0), &app.ui.med);
            panels::life::remembers(&app.ui, &app.profile, districts[app.free_district], x, 338.0 * s);
            if !orbit_open {
                app.ui.shadow_text(if moon_open { "The Halo opens after COLD OPEN." } else { "The Moon opens after DARK SIDE." }, x, 382.0 * s, 16.0, Color::new(0.6, 0.6, 0.7, 1.0), &app.ui.med);
            }
            if back {
                app.view = ShipView::Main;
            }
        }
        ShipView::Evolve => {
            let at: Vec<Vec2> = flesh::ORGANS.iter().map(|o| vec2(o.0, o.1)).collect();
            let chosen = if app.pick_spatial(&at, 17.0) { Some(app.sub.sel) } else { None };
            let px = sw * 0.5 + 20.0 * s;
            let pw = sw - px - 50.0 * s;
            app.ui.panel(px, 150.0 * s, pw, 300.0 * s);
            app.ui.shadow_text("EVOLVE", px + 4.0 * s, 124.0 * s, 44.0, BONE, &app.ui.head);
            if let Some(sk) = SKILLS.get(app.sub.sel) {
                let tier = app.profile.tier(sk.id);
                let ix = px + 34.0 * s;
                app.ui.shadow_text(sk.name, ix, 208.0 * s, 38.0, BONE, &app.ui.bold);
                // A bead for each tier.
                for i in 0..sk.tiers {
                    let c = vec2(ix + (11.0 + 30.0 * i as f32) * s, 236.0 * s);
                    let lit = i < tier;
                    draw_circle(c.x, c.y, 10.0 * s, Color::new(0.35, 0.10, 0.13, 1.0));
                    draw_circle(c.x, c.y, 7.0 * s, if lit { TEAL } else { Color::new(0.07, 0.02, 0.04, 1.0) });
                    if lit {
                        draw_circle(c.x - 2.0 * s, c.y - 2.5 * s, 2.0 * s, WHITE);
                    }
                }
                let mut y = 284.0 * s;
                for l in app.ui.wrap(sk.desc, pw - 68.0 * s, 22.0, &app.ui.med) {
                    app.ui.shadow_text(&l, ix, y, 22.0, BONE, &app.ui.med);
                    y += 28.0 * s;
                }
                y += 14.0 * s;
                let cost = skill_cost(tier);
                if tier >= sk.tiers {
                    app.ui.shadow_text("FULLY GROWN", ix, y, 26.0, TEAL, &app.ui.bold);
                } else {
                    let ok = app.profile.souls >= cost;
                    app.ui.shadow_text(&format!("FEED IT {} SOULS", cost), ix, y, 28.0, if ok { TEAL } else { Color::new(0.62, 0.42, 0.42, 1.0) }, &app.ui.bold);
                    y += 26.0 * s;
                    app.ui.shadow_text(if ok { "Click it, or ENTER" } else { "Not enough yet. Go and get some." }, ix, y, 17.0, Color::new(0.75, 0.7, 0.7, 1.0), &app.ui.med);
                }
            }
            app.ui.shadow_text("ESC or right click: back", px + 34.0 * s, 430.0 * s, 16.0, Color::new(0.65, 0.58, 0.58, 1.0), &app.ui.med);
            if let Some(i) = chosen {
                if i < SKILLS.len() {
                    let sk = &SKILLS[i];
                    let tier = app.profile.tier(sk.id);
                    let cost = skill_cost(tier);
                    if app.profile.souls >= cost && tier < sk.tiers {
                        app.profile.souls -= cost;
                        app.profile.skills.insert(sk.id.to_string(), tier + 1);
                        app.profile.save();
                        if let Some(a) = &mut app.audio {
                            a.cue(crate::sim::Cue::Absorb(Vec2::ZERO), Vec2::ZERO);
                        }
                    }
                } else {
                    app.view = ShipView::Main;
                }
            }
            if back {
                app.view = ShipView::Main;
            }
        }
        ShipView::Powers => {
            let ps = app.powers();
            let at: Vec<Vec2> = ps.iter().map(|k| flesh::jar_at(k.slot().unwrap_or(0)) - vec2(0.0, 40.0)).collect();
            let chosen = if app.pick_spatial(&at, 34.0) { Some(app.sub.sel) } else { None };
            let px = sw * 0.5 + 60.0 * s;
            app.ui.shadow_text("POWERS", px + 4.0 * s, 124.0 * s, 44.0, BONE, &app.ui.head);
            app.ui.panel(px, 146.0 * s, sw - px - 50.0 * s, 450.0 * s);
            if let Some(k) = ps.get(app.sub.sel) {
                let dx = px + 32.0 * s;
                let mut y = 196.0 * s;
                app.ui.shadow_text(k.power(), dx, y, 34.0, BONE, &app.ui.bold);
                y += 24.0 * s;
                app.ui.shadow_text(&format!("Taken from {}", k.name()), dx, y, 17.0, Color::new(0.8, 0.6, 0.58, 1.0), &app.ui.semi);
                y += 32.0 * s;
                let tier = app.profile.power_tier(*k);
                let (cost, cd) = Game::power_cost(*k, tier);
                for l in app.ui.wrap(k.power_desc(), sw - px - 114.0 * s, 18.0, &app.ui.med).iter() {
                    app.ui.shadow_text(l, dx, y, 18.0, BONE, &app.ui.med);
                    y += 22.0 * s;
                }
                y += 8.0 * s;
                let base = if *k == RKind::Lumen { "Hold F. Overheats; let it cool.".to_string() } else { format!("{:.0} force, {:.0}s to recharge", cost, cd.max(1.0)) };
                app.ui.shadow_text(&base, dx, y, 17.0, TEAL, &app.ui.med);
                y += 30.0 * s;
                for (i, d) in crate::sim::profile::POWER_UPS[k.slot().unwrap_or(0)].iter().enumerate() {
                    let have = (i as u8) < tier;
                    let c = if have { TEAL } else { Color::new(0.6, 0.6, 0.62, 1.0) };
                    for (n, l) in app.ui.wrap(&format!("{} {}", if have { "[x]" } else { "[ ]" }, d), sw - px - 114.0 * s, 18.0, &app.ui.med).iter().enumerate() {
                        app.ui.shadow_text(l, dx + if n > 0 { 26.0 * s } else { 0.0 }, y, 18.0, c, &app.ui.med);
                        y += 22.0 * s;
                    }
                    y += 6.0 * s;
                }
                y += 14.0 * s;
                let cost = crate::sim::profile::power_cost(tier);
                let ok = app.profile.souls >= cost;
                let line = if tier >= 3 { "FULLY GROWN".to_string() } else { format!("FEED IT {} SOULS", cost) };
                app.ui.shadow_text(&line, dx, y, 26.0, if tier >= 3 || ok { TEAL } else { Color::new(0.62, 0.42, 0.42, 1.0) }, &app.ui.bold);
            }
            if let Some(k) = ps.get(app.sub.sel).copied() {
                if panels::life::trophy_card(&app.ui, &mut app.profile, k, px, 612.0 * s, sw - px - 50.0 * s) {
                    app.profile.save();
                    if let Some(a) = &mut app.audio {
                        a.cue(crate::sim::Cue::Reach(Vec2::ZERO), Vec2::ZERO);
                    }
                }
            }
            app.ui.shadow_text("ESC or right click: back", px + 32.0 * s, 574.0 * s, 16.0, Color::new(0.65, 0.58, 0.58, 1.0), &app.ui.med);
            if let Some(i) = chosen {
                if i < ps.len() {
                    let k = ps[i];
                    let tier = app.profile.power_tier(k);
                    let cost = crate::sim::profile::power_cost(tier);
                    if tier < 3 && app.profile.souls >= cost {
                        app.profile.souls -= cost;
                        app.profile.power_tiers.insert(k.id().to_string(), tier + 1);
                        app.profile.save();
                        if let Some(a) = &mut app.audio {
                            a.cue(crate::sim::Cue::Absorb(Vec2::ZERO), Vec2::ZERO);
                        }
                    }
                } else {
                    app.view = ShipView::Main;
                }
            }
            if back {
                app.view = ShipView::Main;
            }
        }
        ShipView::Controls => {
            app.ui.panel(x - 24.0 * s, 70.0 * s, sw - 2.0 * x + 24.0 * s, sh - 170.0 * s);
            app.ui.shadow_text("CONTROLS", x, 104.0 * s, 20.0, TEAL, &app.ui.semi);
            draw_controls(&app.ui, x, 140.0 * s, sw - 2.0 * x, &app.binds);
            app.ui.shadow_text("ESC / RMB back.  F1 shows this card in the street.", x, sh - 110.0 * s, 16.0, Color::new(0.6, 0.6, 0.6, 1.0), &app.ui.med);
            if back || is_key_pressed(KeyCode::Enter) || is_mouse_button_pressed(MouseButton::Left) {
                app.view = ShipView::Main;
            }
        }
        ShipView::Archive => {
            app.ui.panel(x - 24.0 * s, 70.0 * s, sw - 2.0 * x + 24.0 * s, sh - 200.0 * s);
            app.ui.shadow_text("ARCHIVE", x, 104.0 * s, 20.0, TEAL, &app.ui.semi);
            // Memories, or the scenes you've seen; the first item flips between them.
            if app.archive_ach {
                use crate::sim::achieve::ALL;
                let have = |id: &str| app.profile.achievements.iter().any(|a| a == id);
                let n = ALL.iter().filter(|a| have(a.id)).count();
                app.ui.shadow_text(&format!("ACHIEVEMENTS  {} / {}", n, ALL.len()), x + 140.0 * s, 104.0 * s, 20.0, BONE, &app.ui.semi);
                let items: Vec<(String, bool)> = std::iter::once(("< MEMORIES".to_string(), true)).chain(std::iter::once(("BACK".to_string(), true))).collect();
                app.sub.nav(items.len());
                let chosen = app.sub.draw(&app.ui, &items, x, 150.0 * s, 20.0, 26.0);
                let rows = (ALL.len() + 1) / 2;
                for (i, a) in ALL.iter().enumerate() {
                    let (cx, cy) = (x + if i < rows { 0.0 } else { (sw - 2.0 * x) * 0.5 }, 206.0 * s + (i % rows) as f32 * 30.0 * s);
                    let got = have(a.id);
                    let c = if got { GOLD } else { Color::new(0.45, 0.45, 0.45, 1.0) };
                    let (name, desc) = if a.secret && !got { ("???", "A story achievement.") } else { (a.name, a.desc) };
                    app.ui.shadow_text(name, cx, cy, 17.0, c, &app.ui.semi);
                    app.ui.shadow_text(desc, cx, cy + 14.0 * s, 14.0, if got { BONE } else { Color::new(0.4, 0.4, 0.4, 1.0) }, &app.ui.med);
                }
                if let Some(i) = chosen {
                    if i == 0 {
                        app.archive_ach = false;
                        app.archive_scenes = false;
                    } else {
                        app.view = ShipView::Main;
                    }
                }
                if back {
                    app.view = ShipView::Main;
                }
                return Scene::Ship;
            }
            let mems: Vec<(String, String)> = if app.archive_scenes {
                app.story.cutscenes.iter().filter(|c| app.profile.seen.contains(&c.id)).map(|c| (c.id.clone(), c.id.replace('_', " ").to_uppercase())).collect()
            } else {
                app.story.memories.iter().filter(|m| app.profile.memories.contains(&m.id)).map(|m| (m.id.clone(), m.title.clone())).collect()
            };
            let flip = if app.archive_scenes { format!("ACHIEVEMENTS ({}) >", app.profile.achievements.len()) } else { format!("SCENES ({}) >", app.profile.seen.len()) };
            let items: Vec<(String, bool)> = std::iter::once((flip, true)).chain(mems.iter().map(|m| (m.1.clone(), true))).chain(std::iter::once(("BACK".into(), true))).collect();
            app.sub.nav(items.len());
            let chosen = app.sub.draw(&app.ui, &items, x, 150.0 * s, 20.0, 26.0);
            let mut y = 150.0 * s;
            let dx = sw * 0.5;
            let tot = &app.profile.totals;
            for (k, v) in [
                ("Descents", tot.descents.to_string()),
                ("Lives ended", tot.kills.to_string()),
                ("Harvested", tot.harvested.to_string()),
                ("Buildings brought down", tot.toppled.to_string()),
                ("Deaths (planned)", tot.deaths.to_string()),
            ] {
                app.ui.shadow_text(k, dx, y, 20.0, Color::new(0.75, 0.75, 0.75, 1.0), &app.ui.med);
                app.ui.shadow_text(&v, dx + 260.0 * s, y, 20.0, BONE, &app.ui.bold);
                y += 26.0 * s;
            }
            y += 14.0 * s;
            app.ui.shadow_text("Absorbed", dx, y, 20.0, TEAL, &app.ui.semi);
            y += 26.0 * s;
            for k in RKind::ALL.iter() {
                let has = app.profile.has(*k) || (*k == RKind::Prime && app.profile.ended);
                let label = if has { format!("{} — {}", k.name(), k.power()) } else { "???".into() };
                app.ui.shadow_text(&label, dx, y, 18.0, if has { BONE } else { Color::new(0.4, 0.4, 0.4, 1.0) }, &app.ui.med);
                y += 22.0 * s;
            }
            if let Some(i) = chosen {
                if i == 0 {
                    if app.archive_scenes {
                        app.archive_ach = true;
                    }
                    app.archive_scenes = !app.archive_scenes;
                } else if i <= mems.len() {
                    let id = mems[i - 1].0.clone();
                    if app.archive_scenes {
                        return Scene::Cutscene { id, i: 0, t: 0.0, then: Box::new(Then::Ship) };
                    }
                    return Scene::Memory { id, i: 0, t: 0.0 };
                } else {
                    app.view = ShipView::Main;
                }
            }
            if back {
                app.view = ShipView::Main;
            }
        }
        ShipView::Settings => {
            app.ui.panel(x - 24.0 * s, 70.0 * s, 560.0 * s, 480.0 * s);
            app.ui.shadow_text(if app.keys_open { "KEYS" } else { "SETTINGS" }, x, 104.0 * s, 20.0, TEAL, &app.ui.semi);
            if app.keys_open {
                keys_screen(app, x, 160.0 * s);
            } else {
                let items = app.settings_items(true);
                app.sub.nav(items.len());
                if let Some(i) = app.sub.draw(&app.ui, &items, x, 150.0 * s, 24.0, 32.0) {
                    if app.settings_choose(i, true) {
                        app.view = ShipView::Main;
                    }
                }
                if back {
                    app.view = ShipView::Main;
                }
            }
        }
    }
    if app.view == ShipView::Main {
        let b = &app.binds;
        let line = format!(
            "{}{}{}{} move · {} jump (again in the air to fly) · {} dash/sprint · LMB punch (hold: smash) · RMB grab · {} slam · {} power · {} disguise · {} all controls",
            b.label(keys::UP), b.label(keys::LEFT), b.label(keys::DOWN), b.label(keys::RIGHT), b.label(keys::JUMP), b.label(keys::DASH), b.label(keys::SLAM), b.label(keys::POWER), b.label(keys::DISGUISE), b.label(keys::CONTROLS)
        );
        app.ui.text(&line, 20.0 * s, sh - 16.0 * s, 14.0, Color::new(0.55, 0.55, 0.55, 1.0), &app.ui.med);
    }
    Scene::Ship
}

fn play(app: &mut App, mut p: Box<Play>, dt: f32) -> Scene {
    let mut mouse = vec2(mouse_position().0, mouse_position().1);
    if let Some(m) = app.fake_mouse {
        mouse = vec2(m.x * screen_width(), m.y * screen_height());
    }
    p.t += dt;
    p.g.player.qte_hold = app.profile.settings.qte_hold;
    p.g.flashes = app.profile.settings.flashes;
    if is_key_pressed(app.binds.key(keys::CONTROLS)) {
        p.controls = !p.controls;
    } else if p.controls && (esc() || go()) {
        p.controls = false;
        p.latch = Latch::default();
    } else if (is_key_pressed(KeyCode::Escape) || pad::pressed(pad::START) || p.paused && pad::menu_back() && !p.settings) && !app.keys_open {
        p.paused = !p.paused;
        if let Some(a) = &mut app.audio {
            a.engine(None);
        }
        p.settings = false;
        p.pause_menu = Menu::new();
        show_mouse(p.paused);
    }
    let zoom = p.g.zoom;
    if !p.paused && !p.controls {
        gather(&mut p.latch, &app.binds);
        // The d-pad's left and right cycle your powers.
        let n = p.g.powers.len();
        if n > 0 && (pad::pressed(pad::LEFT) || pad::pressed(pad::RIGHT)) {
            let d = if pad::pressed(pad::RIGHT) { 1 } else { n - 1 };
            p.latch.select = Some((p.g.power_sel + d) % n);
        }
        let aim = if pad::active() {
            // Right stick aims; with it at rest, aim where you're moving or facing.
            let ps = pad::state();
            let c = p.g.player.chest();
            let dir = if ps.r.length() > 0.2 { ps.r.normalize() } else if ps.l.length() > 0.4 { ps.l.normalize() } else { vec2(p.g.player.facing, 0.0) };
            // Hunting, the stick sweeps the whole reach of the sense.
            let a = c + dir * if p.g.arsenal.sense.on { 40.0 + 230.0 * ps.r.length().min(1.0) } else { 140.0 };
            mouse = app.world_to_screen(&p.g, a, zoom);
            a
        } else {
            app.screen_to_world(&p.g, mouse, zoom)
        };
        // Sandbox: Tab or the wheel picks a toy, C picks the supe, T or the middle button uses it.
        // The cursor inspects whoever it's over.
        p.hud.inspect = if p.g.sandbox.is_some() { Some(aim) } else { None };
        if let Some(list) = p.g.sandbox.clone() {
            use crate::sim::toys::{next_pick, Toy};
            let n = Toy::ALL.len();
            let wheel = mouse_wheel().1;
            if is_key_pressed(KeyCode::Tab) {
                p.shelves = !p.shelves;
            }
            if wheel < 0.0 {
                p.toy = (p.toy + 1) % n;
            } else if wheel > 0.0 {
                p.toy = (p.toy + n - 1) % n;
            }
            if is_key_pressed(KeyCode::C) && !app.binds.0.contains(&KeyCode::C) {
                p.pick = next_pick(p.pick, &list);
            }
            if (is_key_pressed(KeyCode::T) && !app.binds.0.contains(&KeyCode::T)) || is_mouse_button_pressed(MouseButton::Middle) {
                let msg = p.g.toy(Toy::ALL[p.toy], aim, p.pick);
                p.toy_msg = (msg, 2.0);
            }
            p.toy_msg.1 -= dt;
            if p.shelves {
                p.latch.punch = false;
                p.latch.grab = false;
            }
        }
        p.acc += dt;
        let t_sim = get_time();
        let mut steps = 0;
        while p.acc >= DT && steps < 5 {
            let mut inp = input_now(&p.latch, aim, &app.binds);
            inp.call_h |= p.held_call;
            inp.punch_h &= !p.shelves;
            p.latch = Latch::default();
            p.g.step(&inp);
            p.acc -= DT;
            steps += 1;
        }
        if steps == 5 {
            p.acc = 0.0;
        }
        let sim_ms = ((get_time() - t_sim) * 1000.0) as f32;
        app.perf_ms[1] += (sim_ms - app.perf_ms[1]) * 0.1;
        // Recall.
        if (is_key_down(app.binds.key(keys::RECALL)) || pad::down(pad::BACK)) && p.g.player.alive() {
            p.recall += dt;
            if p.recall >= 1.0 && p.g.end.is_none() && p.g.extract.is_none() {
                p.g.call_ship();
            }
        } else {
            p.recall = 0.0;
        }
        p.hud.recall = p.recall;
        // Sound.
        if let Some(a) = &mut app.audio {
            let listener = p.g.cam;
            for c in p.g.cues.drain(..) {
                a.cue(c, listener);
            }
            let siren = p.g.vehicles.list.iter().any(|v| v.siren && (v.pos.x - listener.x).abs() < 900.0);
            a.beds(p.g.rain, siren, p.g.heat.stars == 0);
            a.heart((p.g.player.starving() || p.g.arsenal.sense.on) && p.g.player.alive());
            a.engine(p.g.engine());
            // Comms: a blip every other letter as the line types out.
            if let Some(l) = p.g.lines.first() {
                let n = ((l.age * 45.0) as usize).min(l.text.chars().count());
                if l.age < p.voiced.0 {
                    p.voiced.1 = 0;
                }
                if n / 2 > p.voiced.1 / 2 && p.g.finisher.is_none() && p.g.banner.is_none() {
                    a.blip(crate::render::portrait::voice(&l.who), n / 2);
                }
                p.voiced = (l.age, n);
            }
            a.hum(p.g.district == District::Orbit || p.g.underground());
            a.gale(p.g.wind().abs());
            let boss = p.g.rivals.iter().any(|r| r.fighting() && r.dormant.is_none());
            let layer = if boss {
                "boss"
            } else if p.g.heat.stars >= 2 || p.g.style.rank() >= 3 {
                "chase"
            } else {
                "explore"
            };
            a.music(Some(layer), dt);
        } else {
            p.g.cues.clear();
        }
    }
    // Draw.
    let tr = p.g.trauma * p.g.trauma * app.profile.settings.shake;
    let tt = p.t;
    let shake = vec2(((tt * 61.0).sin() + (tt * 37.0).sin() * 0.6) * tr * 9.0, ((tt * 53.0).cos() + (tt * 29.0).sin() * 0.5) * tr * 7.0) + p.g.kick * app.profile.settings.shake;
    let t_draw = get_time();
    app.frame.render(&p.g, shake, p.t);
    let draw_ms = ((get_time() - t_draw) * 1000.0) as f32;
    // The worst of it goes on the front page: a moment after the blow, once the frame's clear.
    if let Some(v) = p.g.snap.filter(|v| *v > p.snapped) {
        p.snapped = v;
        p.shutter = 0.22;
    }
    if p.shutter > 0.0 && !p.paused {
        p.shutter -= dt;
        if p.shutter <= 0.0 {
            if p.g.impact > 0.0 || p.g.flash > 0.35 || p.g.blind > 0.1 {
                p.shutter = 0.03;
            } else {
                p.photo = Some(app.frame.c.px.clone());
            }
        }
    }
    app.perf_ms[2] += (draw_ms - app.perf_ms[2]) * 0.1;
    app.perf_ms[0] += (dt * 1000.0 - app.perf_ms[0]) * 0.1;
    if is_key_pressed(KeyCode::F3) {
        app.perf = !app.perf;
    }
    app.present(p.g.zoom, shake);
    // Trailer tools: F2 clean screen, F6 record the game's own frames.
    if is_key_pressed(KeyCode::F2) {
        app.clean = !app.clean;
    }
    if is_key_pressed(KeyCode::F6) {
        if app.rec.on() {
            app.rec.stop();
        } else {
            app.rec.start(VIEW_W as u32, VIEW_H as u32);
        }
    }
    if app.rec.on() && !p.paused {
        app.rec.push(&app.img.bytes);
        let s = app.ui.s;
        draw_circle(screen_width() - 18.0 * s, 18.0 * s, 6.0 * s, Color::new(0.9, 0.1, 0.1, if (p.t * 2.0).fract() < 0.5 { 1.0 } else { 0.4 }));
    }
    p.hud.keys = std::array::from_fn(|i| app.binds.label(i));
    p.g.support.key = p.hud.keys[keys::CALL];
    p.g.arsenal.sense.key = p.hud.keys[keys::SENSE];
    p.g.life.use_key = p.hud.keys[keys::USE];
    // A finisher is a cutscene of its own: bars in, the HUD away.
    let fin = if let Some(f) = p.g.finisher { (f.t / 0.25).min(1.0) } else { (p.g.fin_out / 0.6).min(1.0) };
    let cut = p.g.cut.as_ref().map(|c| ((c.t / 0.3).min(1.0) * ((c.dur - c.t) / 0.3).clamp(0.0, 1.0), c.title.clone(), c.sub.clone(), c.t));
    let fin = fin.max(cut.as_ref().map(|c| c.0).unwrap_or(0.0));
    if fin > 0.0 {
        let bar = screen_height() * 0.11 * fin;
        draw_rectangle(0.0, 0.0, screen_width(), bar, BLACK);
        draw_rectangle(0.0, screen_height() - bar, screen_width(), bar, BLACK);
    }
    if let Some((k, a, b, age)) = &cut {
        hud::cut_title(&app.ui, a, b, *k, *age);
    }
    let orbit = p.g.duel.map(|d| d.kind == crate::sim::setpiece::DuelK::Orbit).unwrap_or(false);
    if orbit && !app.clean {
        hud::prompt(&app.ui, &p.g, &p.hud, p.t);
    }
    if (!app.clean || p.paused) && p.g.finisher.is_none() && cut.is_none() && !orbit {
        if let Some(at) = p.g.marker() {
            let q = app.world_to_screen(&p.g, at, zoom);
            hud::marker(&app.ui, q, (at - p.g.player.m.pos).length(), p.t);
        }
        hud::draw(&app.ui, &p.g, &mut p.hud, mouse, p.t, dt);
        panels::draw(&app.ui, &p.g, p.t);
        if let Some(list) = &p.g.sandbox {
            toy_bar(&app.ui, &p, list);
            if p.shelves {
                if let Some(k) = panels::arsenal::shelves(&app.ui, &p.g, p.toy, list, p.pick, mouse) {
                    if is_mouse_button_pressed(MouseButton::Left) {
                        p.toy = k;
                        p.shelves = false;
                        p.latch = Latch::default();
                    }
                }
            }
        }
        if let Some(tu) = &p.g.tutor {
            lesson_card(&app.ui, tu, &app.binds);
        }
    }
    if app.perf {
        let g = &p.g;
        let lines = [
            format!("{:.0} fps   frame {:.1} ms   sim {:.1} ms   draw {:.1} ms", 1000.0 / app.perf_ms[0].max(0.1), app.perf_ms[0], app.perf_ms[1], app.perf_ms[2]),
            format!("people {}   parts {}   pieces {}   awake chunks {}   vehicles {}", g.people.list.len(), g.world.parts.len(), g.world.pieces.len(), g.world.awake_chunks(), g.vehicles.list.len()),
        ];
        let s = app.ui.s;
        for (k, l) in lines.iter().enumerate() {
            app.ui.shadow_text(l, screen_width() - 520.0 * s, 120.0 * s + k as f32 * 18.0 * s, 15.0, Color::new(0.9, 0.9, 0.5, 1.0), &app.ui.med);
        }
    }
    if p.controls {
        let sw = screen_width();
        let sh = screen_height();
        let s = app.ui.s;
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.6));
        let x = sw * 0.1;
        app.ui.panel(x - 24.0 * s, 60.0 * s, sw * 0.8 + 48.0 * s, sh - 120.0 * s);
        app.ui.shadow_text("CONTROLS", x, 96.0 * s, 22.0, TEAL, &app.ui.bold);
        draw_controls(&app.ui, x, 132.0 * s, sw * 0.8, &app.binds);
        app.ui.center(&format!("{} any time to see this again.   Click, SPACE or A to go on.", app.binds.label(keys::CONTROLS)), sw * 0.5, sh - 80.0 * s, 17.0, BONE, &app.ui.semi);
    }
    if p.paused {
        let sw = screen_width();
        let sh = screen_height();
        let s = app.ui.s;
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.05, 0.0, 0.01, 0.72));
        let x = sw * 0.5 - 150.0 * s;
        if p.settings {
            app.ui.panel(x - 30.0 * s, sh * 0.22 - 50.0 * s, 480.0 * s, 430.0 * s);
        } else {
            app.ui.panel(x - 30.0 * s, sh * 0.3 - 50.0 * s, 360.0 * s, 280.0 * s);
        }
        if p.settings && app.keys_open {
            keys_screen(app, x, sh * 0.22);
        } else if p.settings {
            let items = app.settings_items(false);
            p.pause_menu.nav(items.len());
            if let Some(i) = p.pause_menu.draw(&app.ui, &items, x, sh * 0.22, 22.0, 30.0) {
                if app.settings_choose(i, false) {
                    p.settings = false;
                    p.pause_menu = Menu::new();
                }
            }
            if pad::menu_back() {
                p.settings = false;
                p.pause_menu = Menu::new();
            }
        } else {
            let items: Vec<(String, bool)> = vec![("RESUME".into(), true), ("SETTINGS".into(), true), ("CONTROLS".into(), true), ("RECALL TO THE SHIP".into(), true), ("QUIT GAME".into(), true)];
            p.pause_menu.nav(items.len());
            if let Some(i) = p.pause_menu.draw(&app.ui, &items, x, sh * 0.3, 30.0, 44.0) {
                match i {
                    0 => {
                        p.paused = false;
                        show_mouse(false);
                    }
                    1 => {
                        p.settings = true;
                        p.pause_menu = Menu::new();
                    }
                    2 => {
                        p.paused = false;
                        p.controls = true;
                        show_mouse(false);
                    }
                    3 => {
                        p.paused = false;
                        show_mouse(false);
                        p.g.call_ship();
                    }
                    _ => {
                        app.profile.save();
                        std::process::exit(0);
                    }
                }
            }
        }
    }
    if p.g.end.is_some() {
        p.leaving += dt;
        let sw = screen_width();
        let sh = screen_height();
        // The beam takes you (or, after the ship's run, a cut to black).
        let k = (p.leaving / 0.6).min(1.0);
        let col = if p.g.extract.is_some() { Color::new(0.0, 0.0, 0.0, k) } else { Color::new(0.6, 1.0, 0.95, k * 0.9) };
        draw_rectangle(0.0, 0.0, sw, sh, col);
        if p.leaving > 0.6 {
            app.finish(&p);
            return std::mem::replace(&mut app.scene, Scene::Ship);
        }
    }
    Scene::Play(p)
}

/// What the Post writes under a picture of you.
const CAPTIONS: [&str; 8] = [
    "The scene last night. The Post's photographer is missed by all who knew him.",
    "Fog, seen here holding a constable.",
    "Our reader's picture. He'd like it back, and his hands.",
    "Residents enjoy the evening. (File picture.)",
    "An artist's impression. The artist's impression was that they should run.",
    "Police say this is not what it looks like. They declined to say what it looks like.",
    "Do you know this man? Please don't.",
    "The council has asked us to point out that the paving was already cracked.",
];

/// A mission as the front page the town reads the morning it happens, with the ship's own notes.
fn front_page(app: &mut App, d: &Directive, x: f32, y: f32, w: f32, h: f32) {
    let s = app.ui.s;
    app.press.photo(&d.id);
    app.press.sheet(x, y, w, h, s);
    let ui = &app.ui;
    let (ix, iw) = (x + 22.0 * s, w - 44.0 * s);
    let mut yy = print::masthead(ui, ix, y + 18.0 * s, iw, &print::dateline(&d.id, false), "45p");
    let head = d.paper.first().cloned().unwrap_or_else(|| d.title.clone());
    yy = print::headline(ui, &head, ix, yy, iw, 60.0, 2, print::INK) + 2.0 * s;
    // The picture, and a column beside it.
    // It gives way to the words when they need the room.
    let brief = ui.wrap(&d.brief, iw, 21.0, &ui.serif).len() as f32 * 21.0 * 1.18 * s * ui.ts;
    let room = y + h - yy - brief - 154.0 * s;
    let shape = print::PHOTO.0 as f32 / print::PHOTO.1 as f32;
    let pw = (iw * 0.60).min(room.max(90.0 * s) * shape);
    let ph = pw / shape;
    let t = app.press.photo(&d.id).cloned();
    print::photo(ui, t.as_ref(), ix, yy, pw, ph, District::from_str(&d.district).name());
    let cx = ix + pw + 14.0 * s;
    let cw = iw - pw - 14.0 * s;
    let mut cy = print::boxed(ui, "WHAT TO DO", cx, yy, cw, print::RED) + 26.0 * s;
    let stages: Vec<String> = if d.stages.is_empty() {
        d.goals.iter().map(|g| g.label()).collect()
    } else {
        // What comes after the first is a surprise until you've done it once.
        let done = app.profile.done.contains_key(&d.id) || crate::sim::operations::is_op(&d.id);
        d.stages.iter().enumerate().map(|(i, st)| if i == 0 || done { st.title.clone() } else { "?".repeat(st.title.len().clamp(4, 9)) }).collect()
    };
    for (i, l) in stages.iter().enumerate() {
        ui.text(&format!("{}", i + 1), cx, cy + 4.0 * s, 26.0, print::RED, &ui.head);
        cy = print::column(ui, l, cx + 20.0 * s, cy, cw - 20.0 * s, 17.0, print::INK, &ui.serif_b) + 10.0 * s;
    }
    let mut by = yy + ph + 38.0 * s;
    draw_rectangle(ix, by - 14.0 * s, iw, 1.0 * s, print::INK);
    by = print::column(ui, &d.brief, ix, by + 6.0 * s, iw, 21.0, print::INK, &ui.serif) + 8.0 * s;
    // The small ads: the challenges.
    let have = app.profile.challenges.get(&d.id).copied().unwrap_or(0);
    let third = iw / 3.0;
    for (i, l) in d.challenge_labels().iter().enumerate() {
        let bx = ix + third * i as f32;
        let met = have & (1 << i) != 0;
        draw_rectangle_lines(bx + 2.0 * s, by, third - 4.0 * s, 44.0 * s, 3.0 * s, print::INK);
        print::column(ui, l, bx + 9.0 * s, by + 18.0 * s, third - 16.0 * s, 15.0, if met { print::FADED } else { print::INK }, &ui.serif_i);
        if met {
            print::stamp(ui, "DONE", bx + third * 0.5, by + 22.0 * s, 24.0, -0.12, Color::new(print::RED.r, print::RED.g, print::RED.b, 0.8));
        }
    }
    by += 64.0 * s;
    ui.text(&format!("REWARD: {} SOULS", d.souls), ix, by + 6.0 * s, 24.0, print::INK, &ui.head);
    let more = format!("and {} for each small ad answered", d.souls / 5);
    ui.text(&more, ix + ui.measure(&format!("REWARD: {} SOULS", d.souls), 24.0, &ui.head) + 12.0 * s, by + 5.0 * s, 16.0, print::FADED, &ui.serif_i);
    if let Some(r) = app.profile.done.get(&d.id) {
        print::stamp(ui, &format!("DONE: {}", r), ix + pw * 0.72, yy + ph * 0.2, 44.0, 0.16, Color::new(print::RED.r, print::RED.g, print::RED.b, 0.9));
    }
}

/// Tomorrow's front page, about you.
fn debrief(app: &mut App, mut d: Debrief, dt: f32) -> Scene {
    d.t += dt;
    flesh::wall(&mut app.frame.c, app.t, 0.5);
    app.present(0.0, Vec2::ZERO);
    let sw = screen_width();
    let sh = screen_height();
    let s = app.ui.s;
    // It's thrown down on the table.
    let land = ((d.t - 0.1) / 0.28).clamp(0.0, 1.0);
    let drop = (1.0 - land) * (1.0 - land);
    let (w, h) = (930.0 * s, 612.0 * s);
    let (x, y) = (sw * 0.5 - w * 0.5, 18.0 * s - drop * 760.0 * s);
    app.press.photo(&d.id);
    app.press.sheet(x, y, w, h, s);
    let ui = &app.ui;
    let (ix, iw) = (x + 26.0 * s, w - 52.0 * s);
    let mut yy = print::masthead(ui, ix, y + 18.0 * s, iw, &print::dateline(&d.headline, true), "60p (was 45p)");
    yy = print::headline(ui, &d.headline, ix, yy, iw, 72.0, 2, print::INK) + 2.0 * s;
    let is_challenge = |v: &str| v == "MET" || v == "missed";
    let left: Vec<&(String, String)> = d.lines.iter().filter(|(k, v)| k != "ACHIEVEMENT" && !is_challenge(v)).collect();
    let challenges: Vec<&(String, String)> = d.lines.iter().filter(|(_, v)| is_challenge(v)).collect();
    let achievements: Vec<&(String, String)> = d.lines.iter().filter(|(k, _)| k == "ACHIEVEMENT").collect();
    // Your worst moment.
    let bottom = y + h - 24.0 * s;
    let strip = if challenges.is_empty() && achievements.is_empty() { 0.0 } else { 74.0 * s };
    let ph = (bottom - strip - yy - 26.0 * s).max(120.0 * s);
    let pw = (ph * print::PHOTO.0 as f32 / print::PHOTO.1 as f32).min(iw * 0.58);
    let ph = pw * print::PHOTO.1 as f32 / print::PHOTO.0 as f32;
    let t = d.photo.clone().or_else(|| app.press.photo(&d.id).cloned());
    let ui = &app.ui;
    print::photo(ui, t.as_ref(), ix, yy, pw, ph, &d.caption);
    // The night in numbers.
    let cx = ix + pw + 18.0 * s;
    let cw = iw - pw - 18.0 * s;
    let cy = print::boxed(ui, "LAST NIGHT IN NUMBERS", cx, yy, cw, print::INK) + 6.0 * s;
    let room = (yy + ph + 16.0 * s - cy).max(80.0 * s);
    let lh = (room / left.len().max(1) as f32).min(27.0 * s);
    let fs = (lh / s * 0.74 / if lh / s < 24.0 { ui.ts } else { 1.0 }).clamp(9.0, 19.0);
    for (i, (k, v)) in left.iter().enumerate() {
        if d.t < 0.5 + i as f32 * 0.07 {
            break;
        }
        let ly = cy + (i as f32 + 0.76) * lh;
        ui.text(k, cx, ly, fs, print::INK, &ui.serif);
        let vw = ui.measure(v, fs, &ui.bold);
        ui.text(v, cx + cw - vw, ly, fs, if v == "COMPLETE" { print::RED } else { print::INK }, &ui.bold);
        draw_rectangle(cx, ly + lh * 0.2, cw, 1.0, Color::new(0.1, 0.1, 0.1, 0.18));
    }
    // Along the bottom: the challenges as small ads, the achievements as an honours list.
    if strip > 0.0 {
        let by = bottom - strip + 26.0 * s;
        let hw = if achievements.is_empty() { iw } else if challenges.is_empty() { 0.0 } else { iw * 0.58 };
        let third = hw / challenges.len().max(1) as f32;
        for (i, (k, v)) in challenges.iter().enumerate() {
            let bx = ix + third * i as f32;
            draw_rectangle_lines(bx + 1.0 * s, by, third - 6.0 * s, 48.0 * s, 3.0 * s, print::INK);
            print::column(ui, k, bx + 8.0 * s, by + 18.0 * s, third - 18.0 * s, 15.0, print::INK, &ui.serif_i);
            if d.t > 1.5 + 0.2 * i as f32 && v == "MET" {
                print::stamp(ui, "DONE", bx + third * 0.5, by + 24.0 * s, 26.0, -0.12, Color::new(print::RED.r, print::RED.g, print::RED.b, 0.85));
            }
        }
        if !achievements.is_empty() {
            let bx = ix + hw + if hw > 0.0 { 8.0 * s } else { 0.0 };
            let aw = iw - (bx - ix);
            print::boxed(ui, "HONOURS LIST", bx, by, aw, print::RED);
            let names: Vec<&str> = achievements.iter().map(|a| a.1.as_str()).collect();
            let text = names.join(" · ");
            let mut z = 16.0;
            while z > 10.0 && ui.wrap(&text, aw, z, &ui.serif_b).len() > 2 {
                z -= 1.0;
            }
            print::column(ui, &text, bx, by + 36.0 * s, aw, z, print::INK, &ui.serif_b);
        }
    }
    // The verdict, stamped.
    if d.t > 1.2 {
        let grow = ((d.t - 1.2) / 0.14).min(1.0);
        let size = 120.0 * (2.2 - 1.2 * grow);
        print::stamp(ui, &d.rank, ix + pw - 74.0 * s, yy + ph - 84.0 * s, size, -0.14, Color::new(print::RED.r, print::RED.g, print::RED.b, grow));
    }
    if d.t > 1.3 {
        let l = format!("+{} SOULS", d.souls);
        let lw = ui.measure(&l, 30.0, &ui.bold);
        ui.shadow_text(&l, sw - lw - 26.0 * s, sh - 26.0 * s, 30.0, TEAL, &ui.bold);
    }
    // The ship reads it over your shoulder.
    let shown = typed(&d.handler, (d.t - 1.0).max(0.0));
    for (k, l) in ui.wrap(&shown, sw * 0.62, 21.0, &ui.med).iter().take(2).enumerate() {
        ui.center(l, sw * 0.5, sh - 58.0 * s + k as f32 * 25.0 * s, 21.0, BONE, &ui.med);
    }
    let hint = if d.retry.is_some() { "R  try again\nSPACE  the ship\nP  keep the page" } else { "SPACE  go on\nP  keep the page" };
    for (k, l) in hint.lines().enumerate() {
        ui.shadow_text(l, 22.0 * s, sh - (62.0 - 20.0 * k as f32) * s, 15.0, Color::new(0.75, 0.68, 0.66, 1.0), &ui.med);
    }
    if let Some((msg, t)) = &mut d.saved {
        *t -= dt;
        if *t > 0.0 {
            app.ui.shadow_text(msg, 22.0 * s, 26.0 * s, 15.0, TEAL, &app.ui.med);
        } else {
            d.saved = None;
        }
    }
    if d.t > 1.6 && is_key_pressed(KeyCode::P) && d.saved.is_none() {
        d.saved = Some((keep_page(x, y, w, h), 5.0));
    }
    if d.t > 1.0 && is_key_pressed(KeyCode::R) {
        if let Some(dir) = d.retry.take() {
            let district = District::from_str(&dir.district);
            let hour = dir.hour;
            app.descend(Some(dir), district, hour);
            return std::mem::replace(&mut app.scene, Scene::Ship);
        }
    }
    if d.t > 1.0 && (go() || esc()) {
        if let Some(c) = d.cut.take() {
            let then = if d.ending { Then::Ending } else if let Some(e) = d.epilogue.take() { Then::Epilogue(e) } else if let Some(m) = d.memory.take() { Then::Memory(m) } else { Then::Ship };
            return Scene::Cutscene { id: c, i: 0, t: 0.0, then: Box::new(then) };
        }
        if let Some(e) = d.epilogue.take() {
            return Scene::Epilogue { key: e, i: 0, t: 0.0 };
        }
        if d.ending {
            return Scene::Ending { i: 0, t: 0.0 };
        }
        if let Some(m) = d.memory.take() {
            return Scene::Memory { id: m, i: 0, t: 0.0 };
        }
        greet(app);
        app.view = ShipView::Main;
        if crate::sim::operations::is_op(&d.id) {
            warmap::enter(app);
        }
        return Scene::Ship;
    }
    Scene::Debrief(d)
}

fn mutate(app: &mut App, picks: [crate::sim::deep::Mutation; 3], mut menu: Menu, t: f32) -> Scene {
    ship::ship(&mut app.frame.c, app.t, 3, 0.0);
    app.present(0.0, Vec2::ZERO);
    let sw = screen_width();
    let sh = screen_height();
    let s = app.ui.s;
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.65));
    let Some(run) = &app.run else { return Scene::Ship };
    let depth = run.depth;
    app.ui.center(&format!("DEPTH {} CLEARED", depth - 1), sw * 0.5, sh * 0.16, 40.0, TEAL, &app.ui.bold);
    app.ui.center(&format!("{} souls banked this run. Take one. Go deeper.", run.souls), sw * 0.5, sh * 0.16 + 36.0 * s, 20.0, BONE, &app.ui.med);
    if !run.taken.is_empty() {
        let names: Vec<&str> = run.taken.iter().map(|m| m.name()).collect();
        app.ui.center(&names.join("  ·  "), sw * 0.5, sh * 0.92, 15.0, TEAL_DIM, &app.ui.semi);
    }
    // Three cards.
    let cw = 260.0 * s;
    let ch = 200.0 * s;
    let gap = 30.0 * s;
    let x0 = sw * 0.5 - (cw * 3.0 + gap * 2.0) * 0.5;
    let y0 = sh * 0.34;
    let (mx, my) = mouse_position();
    if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
        menu.sel = (menu.sel + 1) % 3;
    }
    if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
        menu.sel = (menu.sel + 2) % 3;
    }
    let mut chosen = None;
    for (i, m) in picks.iter().enumerate() {
        let x = x0 + i as f32 * (cw + gap);
        let hover = mx >= x && mx <= x + cw && my >= y0 && my <= y0 + ch;
        if hover && mouse_delta_position().length() > 0.0 {
            menu.sel = i;
        }
        let on = menu.sel == i;
        let lift = if on { 8.0 * s } else { 0.0 };
        app.ui.panel(x, y0 - lift, cw, ch);
        if on {
            draw_rectangle_lines(x, y0 - lift, cw, ch, 3.0 * s, TEAL);
        }
        app.ui.shadow_text(&format!("{}", i + 1), x + 16.0 * s, y0 - lift + 34.0 * s, 22.0, TEAL_DIM, &app.ui.bold);
        app.ui.shadow_text(m.name(), x + 16.0 * s, y0 - lift + 70.0 * s, 24.0, if on { TEAL } else { BONE }, &app.ui.bold);
        let mut y = y0 - lift + 104.0 * s;
        for l in app.ui.wrap(m.desc(), cw - 32.0 * s, 18.0, &app.ui.med) {
            app.ui.shadow_text(&l, x + 16.0 * s, y, 18.0, BONE, &app.ui.med);
            y += 22.0 * s;
        }
        if t > 0.4 && ((hover && is_mouse_button_pressed(MouseButton::Left)) || (on && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)))) {
            chosen = Some(i);
        }
    }
    for (k, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3].iter().enumerate() {
        if t > 0.4 && is_key_pressed(*key) {
            chosen = Some(k);
        }
    }
    app.ui.center(&format!("Next: DEPTH {}{}", depth, if depth % 3 == 0 { "  (a supe is waiting)" } else { "" }), sw * 0.5, y0 + ch + 60.0 * s, 20.0, BONE, &app.ui.semi);
    if let Some(i) = chosen {
        let seed = {
            let run = app.run.as_mut().unwrap();
            run.taken.push(picks[i]);
            run.seed
        };
        let d = crate::sim::deep::floor(depth, seed);
        let district = District::from_str(&d.district);
        let hour = d.hour;
        app.descend(Some(d), district, hour);
        return std::mem::replace(&mut app.scene, Scene::Ship);
    }
    Scene::Mutate { picks, menu, t }
}

fn memory(app: &mut App, id: String, i: usize, t: f32) -> Scene {
    let sw = screen_width();
    let sh = screen_height();
    let s = app.ui.s;
    let dt = app.dt;
    let Some(m) = app.story.memories.iter().find(|m| m.id == id).cloned() else { return Scene::Ship };
    // Staged like a cutscene, then graded as somebody else's recollection.
    let (stage_id, backdrop) = crate::render::cine::memory_stage(&id);
    let fresh = i == 0 && t <= dt * 1.5;
    if fresh || app.stage.as_ref().map(|st| st.id != stage_id).unwrap_or(true) {
        app.stage = Some(crate::render::cine::Stage::new(stage_id, backdrop, &[], app.seed ^ 0x3e30));
        app.skip_hold = 0.0;
    }
    let stage = app.stage.as_mut().unwrap();
    stage.talk = 0.1;
    stage.step(dt);
    stage.draw(&mut app.frame);
    let st_t = stage.t;
    let zoom = stage.zoom();
    crate::render::cine::memory_look(&mut app.frame.c, st_t);
    app.present(zoom, Vec2::ZERO);
    let ease = (st_t / 0.8).min(1.0);
    let top = sh * 0.12 * ease;
    let bot = sh * 0.24 * ease;
    draw_rectangle(0.0, 0.0, sw, top, BLACK);
    draw_rectangle(0.0, sh - bot, sw, bot, BLACK);
    let fade = (1.0 - st_t / 1.2).max(0.0);
    if fade > 0.0 {
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, fade));
    }
    app.ui.center("A MEMORY", sw * 0.5, top * 0.45 + 6.0 * s, 14.0, Color::new(TEAL.r, TEAL.g, TEAL.b, 0.6 * ease), &app.ui.semi);
    app.ui.center(&m.title, sw * 0.5, top * 0.45 + 32.0 * s, 28.0, Color::new(TEAL.r, TEAL.g, TEAL.b, ease), &app.ui.bold);
    let line = &m.text[i.min(m.text.len() - 1)];
    let shown = typed(line, t);
    let box_y = sh - bot + 26.0 * s;
    for (k, l) in app.ui.wrap(&shown, sw * 0.7, 24.0, &app.ui.med).iter().enumerate() {
        app.ui.center(l, sw * 0.5, box_y + k as f32 * 30.0 * s, 24.0, BONE, &app.ui.med);
    }
    app.ui.center(&format!("{} / {}", i + 1, m.text.len()), sw * 0.5, sh - 18.0 * s, 14.0, Color::new(0.5, 0.55, 0.55, 1.0), &app.ui.med);
    if go() {
        if shown.len() < line.len() {
            return Scene::Memory { id, i, t: 100.0 };
        }
        if i + 1 < m.text.len() {
            return Scene::Memory { id, i: i + 1, t: 0.0 };
        }
        app.stage = None;
        greet(app);
        return Scene::Ship;
    }
    // Hold to skip, as in a cutscene.
    let holding = is_key_down(KeyCode::Escape) || pad::down(pad::BACK) || pad::down(pad::B);
    app.skip_hold = if holding { app.skip_hold + dt } else { 0.0 };
    if app.skip_hold > 0.8 {
        app.stage = None;
        return Scene::Ship;
    }
    Scene::Memory { id, i, t }
}

fn cutscene(app: &mut App, id: String, i: usize, t: f32, then: Box<Then>) -> Scene {
    let Some(c) = app.story.cutscenes.iter().find(|c| c.id == id).cloned() else { return finish_cut(app, *then) };
    let sw = screen_width();
    let sh = screen_height();
    let s = app.ui.s;
    let dt = app.dt;
    // The stage: built once per cutscene, then lived in.
    if app.stage.as_ref().map(|st| st.id != id).unwrap_or(true) {
        let speakers: Vec<String> = c.lines.iter().map(|l| l.0.clone()).collect();
        app.stage = Some(crate::render::cine::Stage::new(&id, &c.backdrop, &speakers, app.seed ^ 0x5eed));
        app.skip_hold = 0.0;
    }
    let (who, line) = c.lines[i.min(c.lines.len() - 1)].clone();
    let shown = typed(&line, t);
    let typing = shown.len() < line.len();
    // Voices: a blip every other letter as the line types out.
    let prev = typed(&line, (t - dt).max(0.0)).chars().count();
    let now = shown.chars().count();
    if now > prev && !who.is_empty() {
        let letters = shown.chars().skip(prev).filter(|ch| ch.is_alphanumeric()).count();
        if letters > 0 && (now / 2 != prev / 2) {
            let voice = crate::render::portrait::voice(&who);
            if let Some(a) = &mut app.audio {
                a.blip(voice, now / 2);
            }
        }
    }
    let stage = app.stage.as_mut().unwrap();
    stage.talk = if typing { 0.6 + (t * 18.0).sin().abs() * 0.4 } else { 0.15 };
    stage.speaker = who.clone();
    stage.step(dt);
    stage.draw(&mut app.frame);
    let st_t = stage.t;
    let head = crate::render::cine::head_of(&stage.heads, &who).copied();
    let zoom = stage.zoom();
    app.present(zoom, Vec2::ZERO);
    // Letterbox bars slide in; the scene fades up from black.
    let ease = (st_t / 0.6).min(1.0);
    let top = sh * 0.09 * ease;
    let bot = sh * 0.25 * ease;
    draw_rectangle(0.0, 0.0, sw, top, BLACK);
    draw_rectangle(0.0, sh - bot, sw, bot, BLACK);
    let fade = (1.0 - st_t / 0.8).max(0.0);
    if fade > 0.0 {
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, fade));
    }
    // The portrait: the speaker's face, lifted from the frame; the handler away from the ship
    // is a voice, drawn as one.
    let col = match who.as_str() {
        "J-RV7XBH" => TEAL,
        "HALE" => Color::new(0.95, 0.55, 0.35, 1.0),
        "THE PRIME" => Color::new(0.85, 0.8, 1.0, 1.0),
        "ROLO BANCROFT-FRY" | "MOTHER AGNES" => Color::from_hex(crate::render::portrait::channel(&who).1),
        "" => Color::new(0.75, 0.75, 0.72, 1.0),
        _ => Color::new(0.98, 0.82, 0.35, 1.0),
    };
    let box_y = sh - bot + 18.0 * s;
    let ps = 104.0 * s;
    let px0 = sw * 0.12;
    let text_x = if who.is_empty() { sw * 0.5 } else { px0 + ps + 26.0 * s };
    if !who.is_empty() && ease >= 1.0 {
        draw_rectangle(px0 - 3.0, box_y - 3.0, ps + 6.0, ps + 6.0, col);
        draw_rectangle(px0, box_y, ps, ps, Color::new(0.02, 0.02, 0.03, 1.0));
        if let Some(h) = head {
            // Head and shoulders: 24 canvas pixels, scaled up.
            let n = 24i32;
            let (cx, cy) = (h.x as i32 - n / 2, h.y as i32 - n / 2 + 5);
            let c = &app.frame.c;
            for y in 0..n {
                for x in 0..n {
                    let (sx, sy) = (cx + x, cy + y);
                    let v = if sx >= 0 && sy >= 0 && sx < c.w && sy < c.h { c.px[(sy * c.w + sx) as usize] } else { 0 };
                    let k = ((y * 40 + x) * 4) as usize;
                    app.portrait.bytes[k] = (v >> 16) as u8;
                    app.portrait.bytes[k + 1] = (v >> 8) as u8;
                    app.portrait.bytes[k + 2] = v as u8;
                    app.portrait.bytes[k + 3] = 255;
                }
            }
            app.portrait_tex.update(&app.portrait);
            app.portrait_tex.set_filter(FilterMode::Nearest);
            let bob = if typing { (t * 14.0).sin() * 2.0 * s } else { 0.0 };
            draw_texture_ex(&app.portrait_tex, px0, box_y + bob, WHITE, DrawTextureParams { dest_size: Some(vec2(ps, ps)), source: Some(Rect::new(0.0, 0.0, n as f32, n as f32)), ..Default::default() });
        } else if crate::sim::directive::SPEAKERS.contains(&who.as_str()) && who != "J-RV7XBH" {
            // Not on this stage: their face as it comes over the channel.
            use crate::render::portrait::{portrait, PN};
            let talk = if typing { (t * 16.0).sin().abs() } else { 0.0 };
            let px = portrait(&who, st_t, talk);
            for y in 0..PN {
                for x in 0..PN {
                    let v = px[y * PN + x];
                    let k = (y * 40 + x) * 4;
                    app.portrait.bytes[k] = (v >> 16) as u8;
                    app.portrait.bytes[k + 1] = (v >> 8) as u8;
                    app.portrait.bytes[k + 2] = v as u8;
                    app.portrait.bytes[k + 3] = 255;
                }
            }
            app.portrait_tex.update(&app.portrait);
            app.portrait_tex.set_filter(FilterMode::Nearest);
            draw_texture_ex(&app.portrait_tex, px0, box_y, WHITE, DrawTextureParams { dest_size: Some(vec2(ps, ps)), source: Some(Rect::new(0.0, 0.0, PN as f32, PN as f32)), ..Default::default() });
        } else {
            // A voice: bars that move with the words.
            for k in 0..9 {
                let amp = if typing { (t * 11.0 + k as f32 * 1.3).sin().abs() * 0.8 + 0.2 } else { 0.12 };
                let hgt = ps * 0.7 * amp;
                draw_rectangle(px0 + 10.0 * s + k as f32 * ps * 0.095, box_y + ps * 0.5 - hgt * 0.5, ps * 0.06, hgt, col);
            }
        }
    }
    if ease >= 1.0 {
        if !who.is_empty() {
            app.ui.shadow_text(&who, text_x, box_y + 18.0 * s, 20.0, col, &app.ui.semi);
        }
        let wrap_w = if who.is_empty() { sw * 0.7 } else { sw * 0.88 - text_x };
        for (k, l) in app.ui.wrap(&shown, wrap_w, 24.0, &app.ui.med).iter().enumerate() {
            let y = box_y + (if who.is_empty() { 30.0 } else { 50.0 } + k as f32 * 28.0) * s;
            if who.is_empty() {
                app.ui.center(l, text_x, y, 24.0, Color::new(0.8, 0.8, 0.78, 1.0), &app.ui.med);
            } else {
                app.ui.shadow_text(l, text_x, y, 24.0, BONE, &app.ui.med);
            }
        }
        if !typing {
            let blink = if (t * 2.0).fract() < 0.6 { 1.0 } else { 0.2 };
            draw_triangle(vec2(sw * 0.9, sh - 26.0 * s), vec2(sw * 0.9 + 12.0 * s, sh - 26.0 * s), vec2(sw * 0.9 + 6.0 * s, sh - 18.0 * s), Color::new(BONE.r, BONE.g, BONE.b, blink));
        }
    }
    // Hold to skip (a tap won't throw the scene away).
    let holding = is_key_down(KeyCode::Escape) || pad::down(pad::BACK) || pad::down(pad::B);
    app.skip_hold = if holding { app.skip_hold + dt } else { 0.0 };
    let hint = if app.skip_hold > 0.0 { "keep holding to skip" } else { "click / space    hold esc to skip" };
    app.ui.text(hint, sw - 260.0 * s, top.max(20.0 * s) - 6.0 * s + 2.0, 15.0, Color::new(0.55, 0.55, 0.55, 1.0), &app.ui.med);
    if app.skip_hold > 0.0 {
        draw_rectangle(sw - 260.0 * s, top.max(20.0 * s), 220.0 * s * (app.skip_hold / 0.8).min(1.0), 3.0 * s, BONE);
    }
    if app.skip_hold >= 0.8 {
        app.skip_hold = 0.0;
        return finish_cut(app, *then);
    }
    if go() && st_t > 0.4 {
        if typing {
            return Scene::Cutscene { id, i, t: 100.0, then };
        }
        if i + 1 < c.lines.len() {
            return Scene::Cutscene { id, i: i + 1, t: 0.0, then };
        }
        return finish_cut(app, *then);
    }
    Scene::Cutscene { id, i, t, then }
}

/// An act's title card: the Earth turning in the dark, the act's name, a line under it.
fn act_card(app: &mut App, n: usize, t: f32, then: Box<Then>) -> Scene {
    let sw = screen_width();
    let sh = screen_height();
    let s = app.ui.s;
    if app.stage.as_ref().map(|st| st.id != "act").unwrap_or(true) {
        app.stage = Some(crate::render::cine::Stage::new("act", "earth", &[], app.seed));
    }
    let stage = app.stage.as_mut().unwrap();
    stage.step(app.dt);
    stage.draw(&mut app.frame);
    for p in app.frame.c.px.iter_mut() {
        *p = crate::render::draw::mix(*p, 0x000000, 0.68);
    }
    app.present(0.04 + t * 0.01, Vec2::ZERO);
    let (title, line) = app.story.acts.get(n - 1).cloned().unwrap_or_default();
    let a = (t / 0.8).min(1.0) * (1.0 - ((t - 4.6) / 0.6).clamp(0.0, 1.0));
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 1.0 - a.max(0.25)));
    let k = (t / 1.2).min(1.0);
    let lw = sw * 0.4 * (1.0 - (1.0 - k).powi(3));
    draw_rectangle(sw * 0.5 - lw * 0.5, sh * 0.5 - 2.0 * s, lw, 2.0 * s, Color::new(TEAL.r, TEAL.g, TEAL.b, a));
    app.ui.center(&title, sw * 0.5, sh * 0.5 - 22.0 * s, 46.0, Color::new(BONE.r, BONE.g, BONE.b, a), &app.ui.bold);
    let shown = typed(&line, (t - 1.0).max(0.0));
    app.ui.center(&shown, sw * 0.5, sh * 0.5 + 40.0 * s, 22.0, Color::new(TEAL.r, TEAL.g, TEAL.b, a), &app.ui.med);
    if t > 5.2 || (t > 0.8 && go()) {
        app.stage = None;
        return finish_cut(app, *then);
    }
    Scene::Act { n, t, then }
}

fn finish_cut(app: &mut App, then: Then) -> Scene {
    app.stage = None;
    app.profile.save();
    match then {
        Then::Cut(id, then) => Scene::Cutscene { id, i: 0, t: 0.0, then },
        Then::Descend(d) => {
            let district = District::from_str(&d.district);
            let hour = d.hour;
            app.descend(Some(d), district, hour);
            std::mem::replace(&mut app.scene, Scene::Ship)
        }
        Then::Memory(m) => Scene::Memory { id: m, i: 0, t: 0.0 },
        Then::Ending => Scene::Ending { i: 0, t: 0.0 },
        Then::Epilogue(key) => Scene::Epilogue { key, i: 0, t: 0.0 },
        Then::Ship => {
            greet(app);
            app.view = ShipView::Main;
            Scene::Ship
        }
    }
}

/// The credits, rolling up over the Earth. Hold a button to speed them up; Esc leaves.
fn credits_roll(app: &mut App, t: f32, title: bool) -> Scene {
    let sw = screen_width();
    let sh = screen_height();
    let s = app.ui.s;
    stage_backdrop(app, "credits", "earth");
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.55));
    let fast = is_key_down(KeyCode::Space) || is_mouse_button_down(MouseButton::Left) || pad::down(pad::A);
    app.credits_y += app.dt * 46.0 * s * if fast { 5.0 } else { 1.0 };
    let lines = credits::lines();
    let mut y = sh + 40.0 * s - app.credits_y;
    for l in lines.iter() {
        match l {
            credits::Line::Head(h) if h == "INFRINGE" => {
                y += 30.0 * s;
                app.ui.center(h, sw * 0.5, y, 64.0, BONE, &app.ui.bold);
                y += 40.0 * s;
            }
            credits::Line::Head(h) => {
                app.ui.center(h, sw * 0.5, y, 18.0, TEAL, &app.ui.semi);
                y += 28.0 * s;
            }
            credits::Line::Name(n) if n == "INFRINGE" => {
                y += 40.0 * s;
                app.ui.center(n, sw * 0.5, y, 72.0, BONE, &app.ui.bold);
                y += 50.0 * s;
            }
            credits::Line::Name(n) => {
                app.ui.center(n, sw * 0.5, y, 22.0, Color::new(0.88, 0.86, 0.8, 1.0), &app.ui.med);
                y += 28.0 * s;
            }
            credits::Line::Gap => y += 26.0 * s,
        }
    }
    let done = y < -20.0 * s;
    if esc() || done || (t > 1.0 && pad::menu_back()) {
        app.credits_y = 0.0;
        app.stage = None;
        if title {
            return Scene::Title;
        }
        greet(app);
        return Scene::Ship;
    }
    app.ui.text("hold space to speed up    esc leaves", sw - 300.0 * s, sh - 16.0 * s, 15.0, Color::new(0.55, 0.55, 0.55, 1.0), &app.ui.med);
    Scene::Credits { t, title }
}

/// A staged scene with no dialogue behind the ending screens.
fn stage_backdrop(app: &mut App, id: &str, backdrop: &str) {
    if app.stage.as_ref().map(|st| st.id != id).unwrap_or(true) {
        app.stage = Some(crate::render::cine::Stage::new(id, backdrop, &[], app.seed ^ 0x5eed));
    }
    let dt = app.dt;
    let st = app.stage.as_mut().unwrap();
    st.step(dt);
    st.draw(&mut app.frame);
    let z = st.zoom();
    app.present(z, Vec2::ZERO);
}

fn offer(app: &mut App, i: usize, t: f32) -> Scene {
    ship::ship(&mut app.frame.c, app.t, 6, (t * 2.0).sin().abs() * 0.3);
    app.present(0.0, Vec2::ZERO);
    show_mouse(true);
    let sw = screen_width();
    let sh = screen_height();
    let s = app.ui.s;
    draw_rectangle(0.0, sh * 0.6, sw, sh * 0.4, Color::new(0.0, 0.0, 0.0, 0.75));
    let lines = app.story.offer.clone();
    let line = &lines[i.min(lines.len() - 1)];
    let shown = typed(line, t);
    app.ui.center("J-RV7XBH", sw * 0.5, sh * 0.65, 18.0, TEAL, &app.ui.semi);
    for (k, l) in app.ui.wrap(&shown, sw * 0.7, 24.0, &app.ui.med).iter().enumerate() {
        app.ui.center(l, sw * 0.5, sh * 0.65 + (30.0 + k as f32 * 28.0) * s, 24.0, BONE, &app.ui.med);
    }
    let last = i + 1 >= lines.len();
    if !last || shown.len() < line.len() {
        if go() {
            return if shown.len() < line.len() { Scene::Offer { i, t: 100.0 } } else { Scene::Offer { i: i + 1, t: 0.0 } };
        }
        return Scene::Offer { i, t };
    }
    // The choice.
    let items = vec![
        ("OBEY   the Yield Day: hold the town while the ship drinks".to_string(), true),
        ("TURN   the Cradle: go to where it was made, and open it up".to_string(), true),
        ("NOT YET".to_string(), true),
    ];
    app.sub.nav(items.len());
    if let Some(k) = app.sub.draw(&app.ui, &items, sw * 0.5 - 300.0 * s, sh * 0.82, 22.0, 30.0) {
        app.sub = Menu::new();
        match k {
            0 | 1 => {
                app.profile.choice = Some(if k == 0 { "obey" } else { "turn" }.to_string());
                app.profile.save();
                app.ship_line = Some((if k == 0 { "Good. The table has your last directive." } else { "So be it. The table has your last directive. I won't hide it." }.into(), 0.0));
                app.view = ShipView::Main;
                return Scene::Ship;
            }
            _ => {
                app.offer_later = true;
                greet(app);
                return Scene::Ship;
            }
        }
    }
    Scene::Offer { i, t }
}

fn epilogue(app: &mut App, key: String, i: usize, t: f32) -> Scene {
    let sw = screen_width();
    let sh = screen_height();
    let s = app.ui.s;
    let lines = app.story.endings.get(&key).cloned().unwrap_or_default();
    if key == "obey" {
        stage_backdrop(app, "yield_day", "earth");
    } else {
        stage_backdrop(app, "last_light", "city");
    }
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.5));
    if i < lines.len() {
        let line = &lines[i];
        let shown = typed(line, t);
        for (k, l) in app.ui.wrap(&shown, sw * 0.6, 26.0, &app.ui.med).iter().enumerate() {
            app.ui.center(l, sw * 0.5, sh * 0.42 + k as f32 * 32.0 * s, 26.0, BONE, &app.ui.med);
        }
        if go() {
            if shown.len() < line.len() {
                return Scene::Epilogue { key, i, t: 100.0 };
            }
            return Scene::Epilogue { key, i: i + 1, t: 0.0 };
        }
    } else {
        app.ui.center("INFRINGE", sw * 0.5, sh * 0.4, 80.0, BONE, &app.ui.bold);
        let sub = if key == "obey" { "THE YIELD. Thank you for playing." } else { "THE LAST LIGHT. Thank you for playing." };
        app.ui.center(sub, sw * 0.5, sh * 0.4 + 40.0 * s, 22.0, TEAL, &app.ui.med);
        app.ui.center("The town is still yours, for as long as you want it.", sw * 0.5, sh * 0.4 + 70.0 * s, 18.0, Color::new(0.7, 0.7, 0.7, 1.0), &app.ui.med);
        if t > 1.5 && (get_last_key_pressed().is_some() || is_mouse_button_pressed(MouseButton::Left) || pad::menu_ok()) {
            app.stage = None;
            return Scene::Credits { t: 0.0, title: false };
        }
    }
    Scene::Epilogue { key, i, t }
}

fn ending(app: &mut App, i: usize, t: f32) -> Scene {
    let sw = screen_width();
    let sh = screen_height();
    let s = app.ui.s;
    // Earth, far off.
    stage_backdrop(app, "the_reckoning", "earth");
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.45));
    if i < app.story.ending.len() {
        let line = &app.story.ending[i];
        let shown = typed(line, t);
        app.ui.center("J-RV7XBH", sw * 0.5, sh * 0.34, 18.0, TEAL, &app.ui.semi);
        for (k, l) in app.ui.wrap(&shown, sw * 0.6, 26.0, &app.ui.med).iter().enumerate() {
            app.ui.center(l, sw * 0.5, sh * 0.4 + k as f32 * 32.0 * s, 26.0, BONE, &app.ui.med);
        }
        if go() {
            if shown.len() < line.len() {
                return Scene::Ending { i, t: 100.0 };
            }
            return Scene::Ending { i: i + 1, t: 0.0 };
        }
    } else {
        app.ui.center("INFRINGE", sw * 0.5, sh * 0.4, 80.0, BONE, &app.ui.bold);
        app.ui.center("Thank you for playing. The town is still yours.", sw * 0.5, sh * 0.4 + 40.0 * s, 22.0, TEAL, &app.ui.med);
        if t > 1.5 && (get_last_key_pressed().is_some() || is_mouse_button_pressed(MouseButton::Left) || pad::menu_ok()) {
            app.stage = None;
            return Scene::Credits { t: 0.0, title: false };
        }
    }
    Scene::Ending { i, t }
}

/// Cut the front page out of the screen and keep it: a PNG beside the saves. Returns what to say.
fn keep_page(x: f32, y: f32, w: f32, h: f32) -> String {
    let img = get_screen_data();
    let k = img.width as f32 / screen_width();
    let (iw, ih) = (img.width as i32, img.height as i32);
    let (x0, y0) = ((x * k) as i32, (y * k) as i32);
    let (cw, ch) = (((w * k) as i32).min(iw - x0), ((h * k) as i32).min(ih - y0));
    if x0 < 0 || y0 < 0 || cw <= 0 || ch <= 0 {
        return "The page wouldn't come off the press.".into();
    }
    let mut out = image::RgbaImage::new(cw as u32, ch as u32);
    for yy in 0..ch {
        for xx in 0..cw {
            let i = (((ih - 1 - (y0 + yy)) * iw + x0 + xx) * 4) as usize;
            out.put_pixel(xx as u32, yy as u32, image::Rgba([img.bytes[i], img.bytes[i + 1], img.bytes[i + 2], 255]));
        }
    }
    let dir = Profile::data_dir().join("front_pages");
    let _ = std::fs::create_dir_all(&dir);
    let n = std::fs::read_dir(&dir).map(|d| d.count()).unwrap_or(0) + 1;
    let path = dir.join(format!("peyle_post_{:03}.png", n));
    match out.save(&path) {
        Ok(_) => format!("Kept: {}", path.display()),
        Err(_) => "The page wouldn't come off the press.".into(),
    }
}
