//! The window: fixed 60 Hz simulation, the pixel buffer scaled up nearest,
//! mouse aim, a following camera with shake, the living HUD on top, the
//! pause menu, the handler's intro on first launch, the profile.
//!
//! `--capture <scenario> <ticks> <out.png>` runs a shot scenario in the real
//! window (HUD and all) and saves the screen (for checks under xvfb).

use crate::render::{self, View};
use crate::sim::game::Game;
use crate::sim::player::{Event, Input};
use crate::sim::profile::Profile;
use crate::sim::world::DT;
use crate::ui::hud::Hud;
use crate::ui::debrief::Debrief;
use crate::ui::organ::{self, Fonts, BONE, FLESH};
use crate::ui::ship::{Ship, ShipAction};
use macroquad::prelude::*;

pub const VW: usize = 640;
pub const VH: usize = 360;

pub fn conf() -> Conf {
    Conf {
        window_title: "Infringe".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: false,
        ..Default::default()
    }
}

pub struct Play {
    pub g: Game,
    pub cam: (f32, f32),
    pub shake: f32,
    pub seed: u64,
    /// Read and write the street's file (persist.rs); off under the tools.
    persist: bool,
    /// Visits to this street so far (this one included) and how it was left.
    visits: u32,
    back: Option<crate::sim::persist::Return>,
    /// Camera lead (cells ahead) and the height it holds.
    lead: f32,
    ground_y: f32,
}

impl Play {
    /// The street a session's descent lands on, as it was left.
    pub fn new(session: u64, persist: bool) -> Play {
        let seed = crate::sim::persist::street_seed(session);
        let mut g = Game::new(seed, crate::sim::persist::TOWN_W, 900);
        let back = if persist { crate::sim::persist::load(seed).and_then(|b| g.restore(&b)) } else { None };
        let visits = back.map(|r| r.visits + 1).unwrap_or(1);
        let cam = (g.player.x - VW as f32 / 2.0, g.player.y - VH as f32 * 0.6);
        let ground_y = g.player.y;
        Play { g, cam, shake: 0.0, seed, persist, visits, back, lead: 0.0, ground_y }
    }

    fn from_profile(&mut self, p: &Profile) {
        self.g.souls = p.souls;
        self.g.rivals_beaten = p.rivals_beaten.iter().flat_map(|(k, n)| std::iter::repeat(k.clone()).take(*n as usize)).collect();
        self.g.apply_skills(&p.skills, p.settings.sandbox);
        self.g.player.health = self.g.player.max_health;
        self.g.wanted.corruption = p.corruption;
        self.g.set_hour(p.hour.unwrap_or(16.0));
        self.g.handler.beats = p.beats.clone();
        self.g.handler.said_first_kill = p.innocents > 0;
        self.g.memories = p.memories.clone();
        self.g.place_relic(self.seed);
        if let Some(r) = self.back.take() {
            self.g.welcome_back(r);
        }
    }

    fn to_profile(&self, p: &mut Profile) {
        p.souls = self.g.souls;
        p.memories = self.g.memories.clone();
        p.corruption = self.g.wanted.corruption;
        p.kills = p.kills.max(self.g.kills);
        p.innocents = p.innocents.max(self.g.wanted.innocents);
        p.rivals_beaten.clear();
        for k in &self.g.rivals_beaten {
            *p.rivals_beaten.entry(k.clone()).or_insert(0) += 1;
        }
    }

    /// Leaving the street: the tallies go into the profile once.
    /// Walking away from the street: it keeps what you did (once).
    fn leave(&mut self) {
        if self.persist {
            crate::sim::persist::save(self.seed, &self.g.snapshot(self.seed, self.visits));
            self.persist = false;
        }
    }

    fn bank(&mut self, p: &mut Profile) {
        p.hour = Some(self.g.sky.hour);
        p.harvested += self.g.harvested;
        p.specimens += self.g.specimens;
        p.subjects.append(&mut self.g.subjects);
        self.g.harvested = 0;
        self.g.specimens = 0;
        self.to_profile(p);
    }
}

enum Scene {
    Ship,
    Street,
    Debrief(Debrief),
}

#[derive(PartialEq)]
enum Menu {
    None,
    Main,
    Controls,
    Settings,
}

const CONTROLS: &[(&str, &str)] = &[
    ("H", "your human form on / off (on only where nobody is watching)"),
    ("A / D", "walk"),
    ("SPACE / W", "jump (on press)  ·  double-tap in the air: fly"),
    ("SHIFT", "sprint: charge through walls and people  ·  in flight: boost"),
    ("S / CTRL", "slam from the air  ·  hold on the ground, then jump: leap"),
    ("LMB", "punch  ·  hold for a haymaker"),
    ("RMB", "grab someone, lift a car or bus, tear a chunk out of a wall  ·  RMB throws, LMB swings it"),
    ("E (hold)", "harvest the one you hold"),
    ("V / ALT", "dodge"),
    ("1 - 0", "powers: strength, telekinesis, the beam, heat vision, frost, lightning, pyre, thrall, radiance, miasma"),
    ("RMB", "telekinesis: squeeze what you hold"),
    ("T", "time bend: the world crawls, you don't"),
    ("E", "on an OPEN rival: takedown  ·  on an officer: finish  ·  carried: mash"),
    ("Z", "slow motion"),
    ("ESC", "this menu"),
    ("F3", "numbers"),
    ("F / G / B", "dev: fire, blast, blood at the cursor  ·  R: a new street"),
    ("N / M", "dev: send a rival  ·  make it throw its next attack"),
];

pub async fn run() {
    let args: Vec<String> = std::env::args().collect();
    let capture = args.iter().position(|a| a == "--capture").map(|i| (args[i + 1].clone(), args[i + 2].parse::<u32>().unwrap_or(60), args[i + 3].clone()));
    let fonts = Fonts::load();
    let mut profile = if capture.is_some() { Profile::default() } else { Profile::load() };
    // No sound under the capture tool (no device there) or with INFRINGE_MUTE.
    let mut sfx = if capture.is_none() && std::env::var("INFRINGE_MUTE").is_err() { crate::sfx::Sfx::load(profile.settings.volume).await } else { None };
    if profile.settings.fullscreen && capture.is_none() {
        set_fullscreen(true);
    }
    profile.sessions += 1;
    let mut g = Play::new(profile.sessions as u64, capture.is_none());
    g.from_profile(&profile);
    // The game starts aboard; the first time, the handler wakes you.
    let mut ship = Ship::new(profile.sessions as u64);
    let mut scene = Scene::Ship;
    if !profile.intro_seen && capture.is_none() {
        let intro = ship.handler.intro();
        ship.handler.tell(intro);
        profile.intro_seen = true;
    } else {
        ship.board(&mut profile);
    }
    // How long a finished directive has been over (the debrief waits a moment), and the beam down.
    let mut over_t = 0.0f32;
    let mut beam_t = 0.0f32;
    let mut scripted: Option<(String, u32)> = None;
    if let Some((name, ticks, _)) = &capture {
        scripted = Some((name.clone(), *ticks));
        scene = match name.as_str() {
            "ship" => Scene::Ship,
            "ship_tree" => {
                ship.show_tree();
                Scene::Ship
            }
            n if n.starts_with("ship_lab") => {
                // The lab with three subjects; ship_lab_extract / ship_lab_map: one under way.
                for (skin, top, legs) in [([200, 150, 120], [180, 40, 50], [40, 50, 80]), ([120, 80, 60], [60, 120, 90], [30, 30, 34]), ([230, 190, 160], [220, 200, 80], [70, 60, 50])] {
                    profile.subjects.push(crate::sim::profile::Subject { skin, hair: [50, 34, 24], top, legs, bald: false });
                }
                ship.show_lab(match n {
                    "ship_lab_extract" => Some(crate::sim::experiment::Kind::Extract),
                    "ship_lab_map" => Some(crate::sim::experiment::Kind::Map),
                    _ => None,
                }, &profile);
                Scene::Ship
            }
            "debrief" => {
                let mut run = crate::sim::assignment::Run::new(crate::sim::assignment::get("harvest").unwrap(), 0);
                for _ in 0..14 {
                    run.act("innocent_kill");
                }
                run.act("collapse");
                run.time_left = 40.0;
                run.finish(crate::sim::assignment::Outcome::Over, String::new());
                let mut d = Debrief::new(&run, true);
                d.headlines = vec!["14 DEAD IN HIGH STREET HORROR".into(), "BUILDING COLLAPSES ON HIGH STREET".into(), "BODY FOUND ON HIGH STREET: POLICE APPEAL FOR WITNESSES".into()];
                Scene::Debrief(d)
            }
            _ => {
                let s = crate::shots::setup(name, 1);
                g.g = s.g;
                if s.scripted {
                    g.cam = s.cam;
                }
                Scene::Street
            }
        };
    }
    let mut hud = Hud::new();
    let mut buf = vec![0u8; VW * VH * 4];
    let tex = Texture2D::from_rgba8(VW as u16, VH as u16, &buf);
    tex.set_filter(FilterMode::Nearest);
    let mut acc = 0.0f32;
    let mut slow = false;
    let mut time = 0.0f32;
    let mut sim_ms = 0.0f32;
    let mut menu = if capture.is_some() && std::env::var("MENU").is_ok() { Menu::Main } else { Menu::None };
    if capture.is_some() && std::env::var("INTRO").is_ok() {
        let intro = g.g.handler.intro();
        g.g.handler.tell(intro);
    }
    let mut save_t = 0.0f32;
    let mut tick = 0u32;
    let mut frames = 0u32;
    let mut dev_attack = 0usize;
    loop {
        let frame = if scripted.is_some() { DT } else { get_frame_time().min(0.1) };
        time += frame;
        // Aboard, or reading a debrief: no street this frame.
        let mut next: Option<Scene> = None;
        if let Some(s) = sfx.as_mut() {
            s.master = profile.settings.volume;
            if !matches!(scene, Scene::Street) {
                s.ambience(None, frame);
            }
        }
        match &mut scene {
            Scene::Ship => {
                clear_background(BLACK);
                if let ShipAction::Descend(id) = ship.draw(&mut profile, &fonts, time, frame) {
                    profile.sessions += 1;
                    profile.save();
                    g = Play::new(profile.sessions as u64, capture.is_none());
                    g.from_profile(&profile);
                    if let Some(d) = id.and_then(|id| crate::sim::assignment::get(&id)) {
                        g.g.start_assignment(d);
                    }
                    over_t = 0.0;
                    beam_t = 1.4;
                    acc = 0.0;
                    next = Some(Scene::Street);
                }
            }
            Scene::Debrief(d) => {
                if d.draw(&fonts, time, frame) {
                    ship.board(&mut profile);
                    profile.save();
                    next = Some(Scene::Ship);
                }
            }
            Scene::Street => {}
        }
        let just_landed = matches!(next, Some(Scene::Street));
        if let Some(n) = next {
            scene = n;
        }
        if !matches!(scene, Scene::Street) || just_landed {
            if let (Some((_, ticks)), Some((_, _, out))) = (&scripted, &capture) {
                frames += 1;
                if frames >= *ticks {
                    get_screen_data().export_png(out);
                    println!("capture: {out}");
                    std::process::exit(0);
                }
            }
            next_frame().await;
            continue;
        }
        let scale = (screen_width() / VW as f32).min(screen_height() / VH as f32);
        let (offx, offy) = ((screen_width() - VW as f32 * scale) * 0.5, (screen_height() - VH as f32 * scale) * 0.5);
        let (mx, my) = mouse_position();
        let mwx = g.cam.0 + (mx - offx) / scale;
        let mwy = g.cam.1 + (my - offy) / scale;
        let (cx, cy) = g.g.player.chest();
        let key = |k: &[KeyCode]| k.iter().any(|c| is_key_down(*c));
        if is_key_pressed(KeyCode::Escape) {
            menu = if menu == Menu::None { Menu::Main } else { Menu::None };
        }
        if is_key_pressed(KeyCode::F3) {
            hud.show_debug = !hud.show_debug;
        }
        // Any key skips the handler while it talks over a quiet start.
        if get_last_key_pressed().is_some() && g.g.handler.busy() && g.g.kills == 0 && time > 0.5 && !profile.intro_seen {
            g.g.handler.skip();
        }
        let paused = menu != Menu::None;
        let mut inp = Input {
            move_x: (key(&[KeyCode::D, KeyCode::Right]) as i32 - key(&[KeyCode::A, KeyCode::Left]) as i32) as f32,
            move_y: (key(&[KeyCode::S, KeyCode::Down]) as i32 - key(&[KeyCode::W, KeyCode::Up]) as i32) as f32,
            jump: key(&[KeyCode::Space, KeyCode::W]),
            down: key(&[KeyCode::S, KeyCode::LeftControl]),
            punch: is_mouse_button_down(MouseButton::Left),
            boost: key(&[KeyCode::LeftShift]),
            aim: (mwx - cx, mwy - cy),
            grab: is_mouse_button_down(MouseButton::Right),
            use_: key(&[KeyCode::E]),
            dodge: key(&[KeyCode::V, KeyCode::LeftAlt]),
            power: if paused { 0 } else { number_key() },
            bend: !paused && is_key_pressed(KeyCode::T),
            disguise: !paused && is_key_pressed(KeyCode::H),
        };
        if let Some((name, _)) = &scripted {
            inp = crate::shots::drive(name, tick as f32 / 60.0, &g.g);
        }
        if !paused {
            if is_key_pressed(KeyCode::Z) {
                slow = !slow;
            }
            if is_key_pressed(KeyCode::R) {
                g.leave();
                g.bank(&mut profile);
                profile.sessions += 1;
                g = Play::new(profile.sessions as u64, capture.is_none());
                g.from_profile(&profile);
            }
            if is_key_pressed(KeyCode::F) {
                g.g.world.ignite(mwx as i32, mwy as i32, 5);
            }
            if is_key_pressed(KeyCode::G) {
                g.g.world.damage(mwx, mwy, 40.0, 900.0, (0.0, -200.0));
                g.g.bodies.check(mwx as i32 - 60, mwy as i32 - 60, mwx as i32 + 60, mwy as i32 + 60);
                g.shake = 6.0;
            }
            // Dev: N sends a rival, M makes it throw its next attack.
            if is_key_pressed(KeyCode::N) {
                g.g.spawn_rival(None);
            }
            if is_key_pressed(KeyCode::M) {
                use crate::sim::rival::Attack::*;
                let all = [Combo, Haymaker, Dash, Leap, Throw, Grab, Blur];
                dev_attack = (dev_attack + 1) % all.len();
                g.g.force_attack(all[dev_attack]);
                g.g.wanted.notes.push(format!("{:?}", all[dev_attack]).to_uppercase());
            }
            // Dev: F6 rain on/off, F7 three hours on, F8 a street event now.
            if is_key_pressed(KeyCode::F6) {
                let r = if g.g.sky.rain > 0.2 { 0.0 } else { 0.9 };
                g.g.sky.set_rain(r);
            }
            if is_key_pressed(KeyCode::F7) {
                g.g.sky.hour = (g.g.sky.hour + 3.0) % 24.0;
                g.g.wanted.notes.push(g.g.sky.clock());
            }
            if is_key_pressed(KeyCode::F8) {
                use crate::sim::events::Kind;
                let k = [Kind::Mugging, Kind::Brawl, Kind::Shootout][(time * 7.0) as usize % 3];
                g.g.start_event(k);
                g.g.wanted.notes.push(k.name().to_uppercase());
            }
            if is_key_pressed(KeyCode::B) {
                g.g.world.blood_spray(mwx, mwy, 0.0, -120.0, 200, 160.0);
            }
            // Hitstop freezes the world for a few frames; Z is slow motion.
            if g.g.hitstop > 0.0 && scripted.is_none() {
                g.g.hitstop -= frame;
            } else {
                // Time bend: the world crawls while you keep your speed
                // (the game gives you extra turns per world tick).
                let bend = if g.g.powers.bend { 1.0 / crate::sim::powers::BEND_K as f32 } else { 1.0 };
                acc += frame * if slow { 0.3 } else { 1.0 } * bend * g.g.slow_k();
            }
        }
        let t0 = std::time::Instant::now();
        let mut n = 0;
        while acc >= DT && n < 4 {
            g.g.step(&inp);
            // Presses count once, however many ticks this frame runs.
            inp.disguise = false;
            inp.bend = false;
            inp.power = 0;
            tick += 1;
            if let Some(s) = sfx.as_mut() {
                s.cues(&g.g, (g.cam.0 + VW as f32 * 0.5, g.cam.1 + VH as f32 * 0.5));
            }
            for e in &g.g.player.events {
                g.shake = g.shake.max(match e {
                    Event::Punch { energy, broke, .. } => if *broke > 0 { (energy / 400.0).min(5.0) } else { 0.0 },
                    Event::Ram { broke, .. } => (*broke as f32 / 60.0).min(4.0),
                    Event::Slam { speed, .. } => (speed / 150.0).min(9.0),
                    Event::SonicBoom { .. } => 6.5,
                    Event::Hurt(a) => (a / 6.0).min(4.0),
                    Event::Leap(k) => 1.0 + k,
                    _ => 0.0,
                });
            }
            for c in &g.g.cues {
                match c {
                    crate::sim::game::Cue::Explosion { .. } => g.shake = g.shake.max(8.0),
                    crate::sim::game::Cue::Slam { speed, .. } => g.shake = g.shake.max((speed / 260.0).min(5.5)),
                    _ => {}
                }
            }
            acc -= DT;
            n += 1;
        }
        if n == 4 {
            acc = 0.0;
        }
        if let Some(s) = sfx.as_mut() {
            s.ambience(Some(&g.g), frame);
        }
        sim_ms = sim_ms * 0.9 + t0.elapsed().as_secs_f32() * 1000.0 / n.max(1) as f32 * 0.1;
        // A directive ends: going down fails it; done or failed, the debrief follows.
        if let Some(a) = g.g.assignment.as_mut() {
            if g.g.player.down && a.outcome.is_none() {
                a.finish(crate::sim::assignment::Outcome::Failed, "YOU WENT DOWN".into());
            }
            if a.outcome.is_some() {
                over_t += frame;
                if over_t > 2.5 {
                    scene = Scene::Debrief(end_run(&mut g, &mut profile));
                }
            }
        }
        // Camera: leads where you're facing and moving (more room to see
        // what you run into), nudged toward your aim; it holds its height
        // through ordinary hops and only follows big climbs and falls.
        let p = &g.g.player;
        let want_lead = p.facing * VW as f32 * 0.14 + p.vx * 0.12 + p.aim.0 * 24.0;
        g.lead += (want_lead - g.lead) * (1.0 - (-frame * 2.5).exp());
        if p.on_ground || p.flying || (p.y - g.ground_y).abs() > 70.0 {
            g.ground_y += (p.y - g.ground_y) * (1.0 - (-frame * if p.flying { 8.0 } else { 4.0 }).exp());
        }
        let tx = p.x - VW as f32 * 0.5 + g.lead;
        let ty = g.ground_y - VH as f32 * 0.72 + p.vy.max(0.0) * 0.06;
        if scripted.is_none() || tick > 1 {
            g.cam.0 += (tx - g.cam.0) * (1.0 - (-frame * 6.0).exp());
            g.cam.1 += (ty - g.cam.1) * (1.0 - (-frame * 6.0).exp());
        }
        g.cam.0 = g.cam.0.clamp(0.0, (g.g.world.w - VW) as f32);
        g.cam.1 = g.cam.1.clamp(0.0, (g.g.world.h - VH) as f32);
        g.shake *= (-frame * 8.0).exp();
        let k = profile.settings.shake;
        // Quadratic trauma curve: light jabs stay crisp while slams and blasts rattle hard.
        let mag = (g.shake * g.shake * 0.16).min(11.0) * k;
        // Smooth shake (summed sines at ~20-30 Hz) rather than white noise:
        // it reads as the world rattling, not the picture glitching.
        let n = |a: f32, b: f32, c: f32| (time * a).sin() * 0.5 + (time * b + 1.7).sin() * 0.3 + (time * c + 4.1).sin() * 0.2;
        let sh = (n(131.0, 173.0, 211.0) * mag, n(149.0, 191.0, 227.0) * mag);
        let view = View { x: g.cam.0 + sh.0, y: g.cam.1 + sh.1, w: VW, h: VH };
        render::frame_dark(&g.g, &view, time, profile.settings.night, &mut buf);
        tex.update_from_bytes(VW as u32, VH as u32, &buf);
        clear_background(BLACK);
        // A huge hit: punch in toward you for a moment, and a white flash.
        let zk = g.g.zoom * g.g.zoom * 0.09 * profile.settings.shake.max(0.3);
        let src = if zk > 0.002 {
            let (sw, shh) = (VW as f32 * (1.0 - zk), VH as f32 * (1.0 - zk));
            let fx = ((g.g.player.x - view.x) / VW as f32).clamp(0.2, 0.8);
            let fy = ((g.g.player.y - 30.0 - view.y) / VH as f32).clamp(0.2, 0.8);
            Some(Rect::new((VW as f32 - sw) * fx, (VH as f32 - shh) * fy, sw, shh))
        } else {
            None
        };
        draw_texture_ex(&tex, offx, offy, WHITE, DrawTextureParams { dest_size: Some(vec2(VW as f32 * scale, VH as f32 * scale)), source: src, ..Default::default() });
        if g.g.flash > 0.01 {
            draw_rectangle(offx, offy, VW as f32 * scale, VH as f32 * scale, Color::new(1.0, 0.97, 0.9, g.g.flash * g.g.flash * 0.45));
        }
        g.g.flash *= (-frame * 14.0).exp();
        g.g.zoom *= (-frame * 7.0).exp();
        let debug = format!(
            "{:.0} fps  sim {:.2} ms  particles {}  pieces {}  people {}  dead {}  {} rain {:.1}",
            get_fps(),
            sim_ms,
            g.g.world.particles.len(),
            g.g.bodies.pieces.len(),
            g.g.people.list.len(),
            g.g.kills,
            g.g.sky.clock(),
            g.g.sky.rain
        );
        hud.draw(&mut g.g, &fonts, time, frame, vec2(mx, my), &debug);
        // Beamed down: a column of the ship's light fading off you.
        if beam_t > 0.0 {
            beam_t -= frame;
            let a = (beam_t / 1.4).clamp(0.0, 1.0);
            let px = offx + (g.g.player.x - g.cam.0) * scale;
            let bw = 34.0 * scale;
            draw_rectangle(px - bw * 0.5, 0.0, bw, offy + (g.g.player.y - g.cam.1) * scale, Color::new(0.45, 1.0, 0.85, 0.35 * a));
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.6, 1.0, 0.9, 0.5 * a * a));
        }
        if paused {
            if let Some(a) = pause_menu(&fonts, &mut menu, &mut profile, time) {
                match a {
                    MenuAction::Quit => {
                        g.leave();
                        g.bank(&mut profile);
                        profile.save();
                        std::process::exit(0);
                    }
                    MenuAction::Recall => {
                        menu = Menu::None;
                        if let Some(a) = g.g.assignment.as_mut() {
                            if a.outcome.is_none() {
                                a.finish(crate::sim::assignment::Outcome::Failed, "RECALLED".into());
                            }
                            scene = Scene::Debrief(end_run(&mut g, &mut profile));
                        } else {
                            g.leave();
                            g.bank(&mut profile);
                            ship.board(&mut profile);
                            profile.save();
                            scene = Scene::Ship;
                        }
                    }
                }
            }
        }
        // Keep the profile safe now and then.
        save_t += frame;
        if save_t > 20.0 && scripted.is_none() {
            save_t = 0.0;
            g.bank(&mut profile);
            profile.save();
        }
        if let (Some((_, ticks)), Some((_, _, out))) = (&scripted, &capture) {
            frames += 1;
            if tick >= *ticks || frames >= *ticks + 30 {
                get_screen_data().export_png(out);
                println!("capture: {out}");
                std::process::exit(0);
            }
        }
        next_frame().await
    }
}

/// A number key pressed this frame: 1..9, 10 for 0.
fn number_key() -> u8 {
    const KEYS: [KeyCode; 10] = [
        KeyCode::Key1,
        KeyCode::Key2,
        KeyCode::Key3,
        KeyCode::Key4,
        KeyCode::Key5,
        KeyCode::Key6,
        KeyCode::Key7,
        KeyCode::Key8,
        KeyCode::Key9,
        KeyCode::Key0,
    ];
    KEYS.iter().position(|k| is_key_pressed(*k)).map(|i| i as u8 + 1).unwrap_or(0)
}

enum MenuAction {
    Quit,
    Recall,
}

/// A directive is over: pay out, remember the best, and build the debrief.
fn end_run(g: &mut Play, profile: &mut Profile) -> Debrief {
    let Some(run) = g.g.assignment.take() else {
        unreachable!("end_run without a directive")
    };
    g.g.souls += run.souls();
    let id = run.def.id.clone();
    let score = run.score.max(0) as u32;
    let won = run.outcome != Some(crate::sim::assignment::Outcome::Failed);
    let best = won && profile.best.get(&id).map(|b| score > *b).unwrap_or(true);
    if best {
        profile.best.insert(id, score);
    }
    if won {
        g.g.handler.react("scenario_win", g.g.wanted.corruption, 0.0, 1.0);
    }
    g.leave();
    g.bank(profile);
    profile.save();
    let mut d = Debrief::new(&run, best);
    let n = g.g.news.stories.len();
    d.headlines = g.g.news.stories[n.saturating_sub(3)..].iter().rev().map(|s| s.headline.clone()).collect();
    d
}

/// A row of the menu: a membrane button. Returns true when clicked.
fn button(f: &Fonts, label: &str, x: f32, y: f32, w: f32, k: f32, t: f32) -> bool {
    let r = Rect::new(x, y, w, 40.0 * k);
    let (mx, my) = mouse_position();
    let hot = r.contains(vec2(mx, my));
    if hot {
        organ::membrane(r, t, label.len() as f32, FLESH, 0.7);
    }
    organ::rune(label.chars().next().unwrap_or('x') as u32, vec2(x + 10.0 * k, y + 12.0 * k), 16.0 * k, organ::with_a(organ::BILE, if hot { 1.0 } else { 0.5 }), t);
    organ::text(&f.semi, label, x + 36.0 * k, y + 28.0 * k, 26.0 * k, organ::with_a(BONE, if hot { 1.0 } else { 0.75 }));
    hot && is_mouse_button_pressed(MouseButton::Left)
}

fn pause_menu(f: &Fonts, menu: &mut Menu, profile: &mut Profile, t: f32) -> Option<MenuAction> {
    let (sw, sh) = (screen_width(), screen_height());
    let k = (sh / 720.0).max(0.6);
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.0, 0.01, 0.55));
    let panel = Rect::new(sw * 0.5 - 330.0 * k, sh * 0.5 - 250.0 * k, 660.0 * k, 500.0 * k);
    organ::membrane(panel, t, 1.1, FLESH, 0.94);
    organ::glyphs("INFRINGE", vec2(panel.x + 40.0 * k, panel.y + 28.0 * k), 14.0 * k, organ::BILE, t);
    organ::text(&f.bold, "INFRINGE", panel.x + 40.0 * k, panel.y + 86.0 * k, 46.0 * k, BONE);
    let (x, mut y, w) = (panel.x + 40.0 * k, panel.y + 110.0 * k, panel.w - 80.0 * k);
    match menu {
        Menu::Main => {
            if button(f, "Resume", x, y, w, k, t) {
                *menu = Menu::None;
            }
            y += 48.0 * k;
            if button(f, "Controls", x, y, w, k, t) {
                *menu = Menu::Controls;
            }
            y += 48.0 * k;
            if button(f, "Settings", x, y, w, k, t) {
                *menu = Menu::Settings;
            }
            y += 48.0 * k;
            if button(f, "Recall to the ship", x, y, w, k, t) {
                return Some(MenuAction::Recall);
            }
            y += 48.0 * k;
            if button(f, "Save and quit", x, y, w, k, t) {
                return Some(MenuAction::Quit);
            }
            y += 70.0 * k;
            organ::text(&f.medium, &format!("Souls {}   ·   {}   ·   Session {}", profile.souls, crate::sim::handler::stage(profile.corruption), profile.sessions), x, y, 20.0 * k, organ::with_a(BONE, 0.6));
        }
        Menu::Controls => {
            for (kname, what) in CONTROLS {
                organ::text(&f.bold, kname, x, y + 20.0 * k, 20.0 * k, organ::BILE);
                organ::text(&f.medium, what, x + 140.0 * k, y + 20.0 * k, 20.0 * k, organ::with_a(BONE, 0.85));
                y += 26.0 * k;
            }
            if button(f, "Back", x, panel.y + panel.h - 60.0 * k, w, k, t) {
                *menu = Menu::Main;
            }
        }
        Menu::Settings => {
            let rows: [(&str, f32); 3] = [("Volume", profile.settings.volume), ("Screen shake", profile.settings.shake), ("Night darkness", (profile.settings.night - 0.3) / 0.7)];
            for (i, (name, v)) in rows.iter().enumerate() {
                organ::text(&f.semi, name, x, y + 26.0 * k, 24.0 * k, BONE);
                let r = Rect::new(x + 200.0 * k, y + 14.0 * k, 300.0 * k, 12.0 * k);
                organ::sinew(r, *v, organ::BILE, t, i as f32, 4);
                let (mx, my) = mouse_position();
                if is_mouse_button_down(MouseButton::Left) && Rect::new(r.x - 10.0, r.y - 14.0, r.w + 20.0, r.h + 28.0).contains(vec2(mx, my)) {
                    let nv = ((mx - r.x) / r.w).clamp(0.0, 1.0);
                    match i {
                        0 => profile.settings.volume = nv,
                        1 => profile.settings.shake = nv,
                        _ => profile.settings.night = 0.3 + nv * 0.7,
                    }
                }
                y += 50.0 * k;
            }
            let fs = if profile.settings.fullscreen { "Fullscreen: on" } else { "Fullscreen: off" };
            if button(f, fs, x, y, w, k, t) {
                profile.settings.fullscreen = !profile.settings.fullscreen;
                set_fullscreen(profile.settings.fullscreen);
            }
            if button(f, "Back", x, panel.y + panel.h - 60.0 * k, w, k, t) {
                *menu = Menu::Main;
            }
        }
        Menu::None => {}
    }
    None
}
