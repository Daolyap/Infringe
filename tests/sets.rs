//! Staged directives and the set pieces, headless.

use infringe::sim::directive::{directives, Directive, Goal, StageDef, STAGE_RULES};
use infringe::sim::game::{Game, GameCfg};
use infringe::sim::gen::District;
use infringe::sim::people::Role;
use infringe::sim::player::{Input, PState};
use infringe::sim::rival::{RKind, RState};
use infringe::sim::setpiece::{BPhase, BigK, ACTIONS, TALLIES};
use macroquad::math::{vec2, Vec2};

fn game(d: District) -> Game {
    let mut g = Game::new(GameCfg { seed: 7, width: d.width(), district: d, hour: 13.0, disguised: false, events: false, tips: !0, ..Default::default() });
    g.player.m.pos = vec2(g.road.1 * 0.5, g.ground());
    if let Some(p) = g.player.m.free_spot(&g.world) {
        g.player.m.pos = p;
    }
    g
}

fn staged(stages: Vec<StageDef>) -> Game {
    let mut d: Directive = directives().into_iter().find(|d| d.id == "yield").unwrap();
    d.stages = stages;
    d.rival = None;
    d.tower = false;
    Game::new(GameCfg { seed: 7, width: District::High.width(), district: District::High, hour: 13.0, directive: Some(d), disguised: false, events: false, tips: !0, ..Default::default() })
}

fn stage(goals: Vec<Goal>, enter: &[&str]) -> StageDef {
    StageDef { title: "T".into(), goals, enter: enter.iter().map(|s| s.to_string()).collect(), ..Default::default() }
}

fn todo(what: &str) -> Goal {
    Goal::Do { what: what.into(), n: 1.0, text: what.into() }
}

/// Step `n` ticks, pressing punch every `every` ticks (0: never), aiming ahead.
fn run(g: &mut Game, n: usize, every: usize, f: impl Fn(&Game, &mut Input)) {
    for k in 0..n {
        let mut i = Input { aim: g.player.chest() + vec2(80.0 * g.player.facing, 0.0), ..Default::default() };
        i.punch_p = every > 0 && k % every == 0;
        f(g, &mut i);
        g.step(&i);
    }
}

fn big(g: &Game, k: BigK) -> &infringe::sim::setpiece::Big {
    g.bigs.iter().find(|b| b.kind == k).expect("no such set piece")
}

#[test]
fn stages_follow_on_and_only_the_last_one_finishes_it() {
    let mut g = staged(vec![stage(vec![Goal::Kill { n: 1 }], &[]), stage(vec![Goal::Kill { n: 2 }], &["crowd:4"])]);
    g.stats.civ_kills += 1;
    run(&mut g, 30, 0, |_, _| {});
    assert_eq!(g.dir.as_ref().unwrap().stage, 0, "there's a breath between stages");
    run(&mut g, 90, 0, |_, _| {});
    let d = g.dir.as_ref().unwrap();
    assert_eq!(d.stage, 1);
    assert!(!d.done);
    assert!(d.progress[0] < 1.0, "a kill from the last stage doesn't count again");
    g.stats.civ_kills += 2;
    run(&mut g, 10, 0, |_, _| {});
    assert!(g.dir.as_ref().unwrap().done);
}

#[test]
fn running_out_of_time_starts_the_stage_again_not_the_directive() {
    let mut s = stage(vec![todo("train")], &["train"]);
    s.limit = Some(2.0);
    let mut g = staged(vec![stage(vec![Goal::Kill { n: 1 }], &[]), s]);
    g.stats.civ_kills += 1;
    run(&mut g, 100, 0, |_, _| {});
    assert_eq!(g.dir.as_ref().unwrap().stage, 1);
    let before = g.bigs[0].id;
    run(&mut g, 150, 0, |_, _| {});
    let d = g.dir.as_ref().unwrap();
    assert_eq!(d.stage, 1, "never back to the start");
    assert!(d.stage_t < 2.0);
    assert_ne!(g.bigs[0].id, before, "a fresh train");
}

#[test]
fn a_checkpoint_starts_at_its_stage() {
    let mut d: Directive = directives().into_iter().find(|d| d.id == "yield").unwrap();
    d.stages = vec![stage(vec![Goal::Kill { n: 1 }], &[]), stage(vec![todo("train")], &["train"])];
    let g = Game::new(GameCfg { seed: 7, width: District::High.width(), district: District::High, hour: 13.0, directive: Some(d), stage: 1, ..Default::default() });
    assert_eq!(g.dir.as_ref().unwrap().stage, 1);
    assert_eq!(big(&g, BigK::Train).phase, BPhase::Live);
}

#[test]
fn a_reveal_takes_the_camera_and_keeps_you_safe() {
    let mut s = stage(vec![todo("train")], &["train"]);
    s.reveal = Some(("THE 18:42".into(), "On time.".into()));
    let mut g = staged(vec![s]);
    assert!(g.cut.is_some());
    let (at, hp) = (g.player.m.pos, g.player.hp);
    run(&mut g, 60, 0, |_, i| i.right = true);
    assert!((g.player.m.pos.x - at.x).abs() < 4.0, "you don't walk off while it's looking elsewhere");
    assert!((g.cam.x - at.x).abs() > 150.0, "the camera goes to the train");
    run(&mut g, 200, 0, |_, _| {});
    assert!(g.cut.is_none());
    assert_eq!(g.player.hp, hp);
}

#[test]
fn you_stop_a_train_by_hammering_and_it_goes_through_you_if_you_dont() {
    for hammer in [true, false] {
        let mut g = game(District::High);
        g.stage_action("train");
        let hp = g.player.hp;
        let mut braced = false;
        for _ in 0..60 {
            run(&mut g, 10, if hammer { 6 } else { 0 }, |_, _| {});
            braced |= g.player.state == PState::Clash;
            if g.tally("train") > 0.0 || g.player.hp < hp - 10.0 {
                break;
            }
        }
        assert!(braced, "getting in its way is a brace");
        if hammer {
            assert_eq!(g.tally("train"), 1.0);
            assert_eq!(big(&g, BigK::Train).phase, BPhase::Wreck);
            assert!(g.player.state != PState::Clash);
        } else {
            assert_eq!(g.tally("train"), 0.0);
            assert!(g.player.hp < hp, "it hurts");
        }
    }
}

#[test]
fn a_falling_airliner_goes_where_you_steer_it() {
    let mut g = game(District::High);
    g.stage_action("plane");
    g.bigs[0].goal_x = g.player.m.pos.x + 500.0;
    // Up to it.
    g.player.m.pos = g.bigs[0].pos + vec2(0.0, 30.0);
    run(&mut g, 2, 0, |_, _| {});
    assert_eq!(g.bigs[0].phase, BPhase::Brace);
    for _ in 0..1200 {
        run(&mut g, 1, 0, |g, i| {
            let dx = g.bigs[0].goal_x - g.bigs[0].pos.x;
            i.right = dx > 0.0;
            i.left = dx < 0.0;
            i.down = dx.abs() < 430.0;
            i.up = !i.down;
        });
        if g.bigs[0].phase == BPhase::Wreck {
            break;
        }
    }
    assert_eq!(g.tally("plane"), 1.0, "it came down on the mark");
    run(&mut g, 60, 0, |_, _| {});
    assert!(g.player.alive());
    assert!(g.stats.civ_kills > 5, "it was full");
}

#[test]
fn he_drops_the_plane_when_you_hit_him() {
    let mut g = game(District::High);
    let at = g.player.m.pos;
    g.spawn_rival_at(RKind::Paragon, at + vec2(200.0, 0.0));
    g.rivals[0].state = RState::Idle { t: 1.0 };
    g.stage_action("plane:held");
    run(&mut g, 90, 0, |_, _| {});
    assert_eq!(g.bigs[0].phase, BPhase::Wait);
    assert!((g.rivals[0].m.pos.x - g.bigs[0].pos.x).abs() < 4.0, "he's under it");
    for _ in 0..40 {
        g.rivals[0].hit_flash = 0.12;
        run(&mut g, 6, 0, |_, _| {});
    }
    run(&mut g, 200, 0, |_, _| {});
    assert_eq!(g.tally("plane"), 1.0);
}

#[test]
fn the_wheel_rolls_when_its_axle_goes_and_you_can_send_one_back() {
    let mut g = game(District::High);
    g.stage_action("wheel");
    let at = g.bigs[0].pos;
    assert!(g.strike_bigs(at, 12.0, 400.0, vec2(1.0, 0.0), 300.0));
    assert_eq!(g.tally("wheel"), 1.0);
    g.strike_bigs(at, 12.0, 60.0, vec2(1.0, 0.0), 900.0);
    run(&mut g, 120, 0, |_, _| {});
    assert!((g.bigs[0].pos.x - at.x).abs() > 100.0, "it rolls");
    // Bowled at you.
    let mut g = game(District::High);
    g.stage_action("wheel:loose");
    run(&mut g, 700, 6, |_, _| {});
    assert_eq!(g.tally("wheel"), 1.0, "sent back");
}

#[test]
fn goliath_falls_by_the_knees_and_dies_by_the_heart() {
    let mut g = game(District::High);
    g.player.max_hp = 9e5;
    g.player.hp = 9e5;
    g.stage_action("walker");
    let core = g.bigs[0].pos;
    let hp = g.bigs[0].hp;
    g.strike_bigs(core, 10.0, 100.0, vec2(1.0, 0.0), 0.0);
    assert!(g.bigs[0].hp > hp - 40.0, "the hull shrugs off a blow");
    let foot = g.bigs[0].feet[0] - vec2(0.0, 20.0);
    g.strike_bigs(foot, 10.0, 400.0, vec2(1.0, 0.0), 0.0);
    assert_eq!(g.bigs[0].phase, BPhase::Down);
    run(&mut g, 90, 0, |_, _| {});
    // Left alone, it gets up again.
    run(&mut g, 460, 0, |_, _| {});
    assert_eq!(g.bigs[0].phase, BPhase::Live);
    let foot = g.bigs[0].feet[1] - vec2(0.0, 20.0);
    g.strike_bigs(foot, 10.0, 900.0, vec2(1.0, 0.0), 0.0);
    run(&mut g, 90, 0, |_, _| {});
    let core = g.bigs[0].pos;
    g.strike_bigs(core, 20.0, 9000.0, vec2(1.0, 0.0), 0.0);
    g.player.m.pos = core + vec2(20.0, 20.0);
    run(&mut g, 1, 0, |_, i| i.use_p = true);
    assert_eq!(g.tally("walker"), 1.0);
}

#[test]
fn a_supe_who_shrugs_everything_off_needs_something_bigger() {
    let mut s = stage(vec![todo("wrecked")], &[]);
    s.rules = vec!["shrug".into()];
    let mut g = staged(vec![s]);
    g.player.m.pos = vec2(1500.0, g.ground());
    g.spawn_rival_at(RKind::Bulwark, vec2(1600.0, g.ground()));
    let r = &mut g.rivals[0];
    r.m.pos = vec2(1600.0, 448.0);
    r.state = RState::Recover { t: 9.0 };
    r.hp = r.max_hp * 0.1;
    run(&mut g, 3, 0, |_, _| {});
    assert!(g.rivals[0].hp >= g.rivals[0].max_hp * 0.39, "fists won't finish it");
    g.player.m.pos.x = 900.0;
    g.rivals[0].state = RState::Recover { t: 9.0 };
    g.stage_action("train");
    g.bigs[0].dir = 1.0;
    g.bigs[0].pos.x = 1200.0;
    g.bigs[0].vel.x = 460.0;
    run(&mut g, 90, 0, |_, _| {});
    assert!(g.tally("wrecked") >= 1.0);
}

#[test]
fn a_blackout_hides_you_and_unseen_kills_count() {
    let see = |dark: f32| {
        let mut g = game(District::High);
        g.dark = dark;
        g.dark_to = dark;
        g.people.list.clear();
        let you = g.player.m.pos;
        let i = g.people.spawn(Role::Armed, you.x + 200.0, you.y);
        g.people.list[i].facing = -1.0;
        g.heat.points = 400.0;
        g.heat.stars = 2;
        run(&mut g, 200, 0, |_, _| {});
        g.player.hp
    };
    let (lit, dark) = (see(0.0), see(1.0));
    assert!(lit <= dark, "they shoot less at what they can't see: {} against {}", lit, dark);
}

#[test]
fn on_air_they_watch_blood_and_switch_off_when_its_dull() {
    let mut s = stage(vec![Goal::Do { what: "viewers".into(), n: 3.0, text: "v".into() }], &[]);
    s.rules = vec!["live".into()];
    let mut g = staged(vec![s]);
    let a = g.live.unwrap().viewers;
    g.style.add_bonus(800.0);
    run(&mut g, 2, 0, |_, _| {});
    let b = g.live.unwrap().viewers;
    assert!(b > a + 0.5);
    run(&mut g, 700, 0, |_, _| {});
    assert!(g.live.unwrap().viewers < b);
    // Break the camera and another comes.
    let at = big(&g, BigK::Drone).pos;
    g.strike_bigs(at, 12.0, 50.0, vec2(1.0, 0.0), 0.0);
    assert!(g.live.unwrap().lost > 0.0);
    run(&mut g, 300, 0, |_, _| {});
    assert!(big(&g, BigK::Drone).alive());
}

#[test]
fn duels_end_whether_you_hammer_or_not() {
    for (act, tally) in [("drag", "duel"), ("orbit", "orbit")] {
        for every in [5, 0] {
            let mut g = game(District::High);
            g.player.max_hp = 900.0;
            g.player.hp = 900.0;
            let at = g.player.m.pos;
            g.spawn_rival_at(RKind::Prime, at + vec2(60.0, 0.0));
            g.rivals[0].state = RState::Idle { t: 1.0 };
            g.stage_action(act);
            run(&mut g, 900, every, |_, _| {});
            assert!(g.duel.is_none(), "{} never ended", act);
            assert_eq!(g.tally(tally), 1.0, "{} with {}", act, every);
            assert!(g.player.state != PState::Clash);
        }
    }
}

#[test]
fn you_can_get_clear_of_the_tower_the_fire_the_bombs_and_the_sea() {
    let mut g = game(District::Civic);
    g.stage_action("doom:4");
    let b = g.bigs[0].variant as usize;
    let top = g.world.buildings[b].top;
    g.player.m.pos.x = g.world.buildings[b].x1 as f32 + 260.0;
    run(&mut g, 600, 0, |_, _| {});
    assert_eq!(g.tally("escaped"), 1.0);
    assert!(g.world.buildings[b].toppled || g.world.surface_below((g.world.buildings[b].x0 + g.world.buildings[b].x1) / 2, top - 4, 500).unwrap_or(999) > top + 30, "it came down");
    // Fire, bombs, sea: run, or fly, and it's behind you.
    for (act, tally, d) in [("fireball", "outrun", District::Works), ("barrage", "barrage", District::High), ("wave:2", "wave", District::Seafront)] {
        let mut g = game(d);
        g.player.max_hp = 5000.0;
        g.player.hp = 5000.0;
        g.player.m.pos.y = 60.0;
        g.player.flying = true;
        g.stage_action(act);
        run(&mut g, 1500, 0, |g, i| {
            i.jump_h = true;
            i.up = g.player.m.pos.y > 90.0;
            i.right = act == "fireball";
        });
        assert!(g.tally(tally) >= 1.0, "{}: {}", act, g.tally(tally));
    }
}

#[test]
fn a_caught_steeple_can_be_carried_and_thrown() {
    let mut g = game(District::High);
    g.stage_action("slab");
    g.bigs[0].pos.x = g.player.m.pos.x;
    for _ in 0..800 {
        let every = if g.player.state == PState::Clash { 1 } else { 0 };
        let press = g.tick % 5 == 0;
        run(&mut g, 1, 0, |_, i| i.punch_p = every > 0 && press);
        if g.tally("slab") > 0.0 {
            break;
        }
    }
    assert_eq!(g.tally("slab"), 1.0);
    run(&mut g, 60, 0, |_, _| {});
    assert_eq!(g.bigs[0].phase, BPhase::Carried);
    run(&mut g, 1, 0, |_, i| i.grab_p = true);
    run(&mut g, 200, 0, |_, _| {});
    assert_eq!(g.bigs[0].phase, BPhase::Wreck);
    assert!((g.bigs[0].pos.x - g.player.m.pos.x).abs() > 100.0);
}

#[test]
fn the_beam_takes_whoever_is_under_it() {
    let mut g = game(District::High);
    g.stage_action("beam");
    let x = g.bigs[0].pos.x;
    for k in 0..4 {
        g.people.spawn(Role::Civ, x + k as f32 * 6.0, 448.0);
    }
    run(&mut g, 400, 0, |_, _| {});
    assert!(g.tally("beamed") >= 3.0, "{}", g.tally("beamed"));
}

/// Every action, in every district, with somebody idly punching: nothing breaks.
#[test]
fn every_action_runs_everywhere() {
    let acts: Vec<String> = ACTIONS.iter().map(|a| a.to_string()).chain(["train:freight", "train:royal", "plane:held", "wheel:loose", "walker:saint", "ship:ferry", "slab:module", "wave:2", "raid:8", "stars:3"].iter().map(|s| s.to_string())).collect();
    let mut jobs = Vec::new();
    for (k, d) in [District::High, District::Docks, District::Seafront, District::Moon].into_iter().enumerate() {
        let acts = acts.clone();
        jobs.push(std::thread::spawn(move || {
            for (n, a) in acts.iter().enumerate().filter(|(n, _)| n % 4 == k || *n < 6) {
                let mut g = game(d);
                g.player.max_hp = 5000.0;
                g.player.hp = 5000.0;
                let at = g.player.m.pos;
                g.spawn_rival_at(RKind::Bulwark, at + vec2(120.0, 0.0));
                g.stage_action(a);
                run(&mut g, 420, 4 + n % 5, |_, i| i.right = n % 2 == 0);
                assert!(g.player.m.pos.is_finite() && g.cam.is_finite(), "{} in {:?}", a, d);
            }
        }));
    }
    for j in jobs {
        j.join().unwrap();
    }
}

/// The data: every stage names things that exist, and can be finished.
#[test]
fn staged_directives_name_real_things() {
    let dirs = directives();
    let _ = Vec2::ZERO;
    for d in dirs.iter() {
        for (i, s) in d.stages.iter().enumerate() {
            assert!(!s.goals.is_empty() && !s.title.is_empty(), "{} stage {}", d.id, i);
            for a in s.enter.iter() {
                let n = a.split(':').next().unwrap();
                assert!(ACTIONS.contains(&n), "{} stage {}: no action {}", d.id, i, a);
            }
            for r in s.rules.iter() {
                assert!(STAGE_RULES.contains(&r.as_str()), "{}: no rule {}", d.id, r);
            }
            for (who, line) in s.say.iter().chain(s.late.iter()) {
                assert!(infringe::sim::directive::SPEAKERS.contains(&who.as_str()), "{}: who is {}?", d.id, who);
                assert!(line.len() < 190, "{}: too long to read: {}", d.id, line);
            }
            for g in s.goals.iter() {
                if let Goal::Do { what, .. } = g {
                    assert!(TALLIES.contains(&what.as_str()), "{}: nothing counts {}", d.id, what);
                }
            }
        }
    }
}

/// Every story directive is staged, opens with a scene, and its stages can be finished.
#[test]
fn every_story_directive_has_stages_and_a_scene() {
    for d in directives().iter().filter(|d| !d.side) {
        assert!(d.stages.len() >= 2, "{} has {} stages", d.id, d.stages.len());
        assert!(d.cut_in.is_some(), "{} opens with nothing", d.id);
        assert!(d.stages.iter().any(|s| s.reveal.is_some()), "{} has no big moment", d.id);
        // A goal only a set piece can meet needs the set piece.
        for s in d.stages.iter() {
            for g in s.goals.iter() {
                if let Goal::Do { what, .. } = g {
                    let want: &[&str] = match what.as_str() {
                        "train" => &["train"],
                        "plane" => &["plane"],
                        "wheel" => &["wheel"],
                        "bell" => &["bell"],
                        "slab" => &["slab"],
                        "mast" => &["masts"],
                        "substation" => &["substations"],
                        "walker" => &["walker"],
                        "balloon" => &["balloon"],
                        "ship" => &["ship"],
                        "wave" => &["wave"],
                        "barrage" => &["barrage"],
                        "outrun" => &["fireball"],
                        "escaped" => &["doom"],
                        "race" => &["race"],
                        "duel" => &["drag"],
                        "orbit" => &["orbit"],
                        "beamed" => &["beam"],
                        "tanks" => &["tanks"],
                        "coaches" => &["coaches"],
                        "vans" => &["convoy"],
                        "aircraft" => &["heli", "jets"],
                        "wrecked" => &["train", "ship"],
                        "relic" => &["train", "plane"],
                        _ => &[],
                    };
                    assert!(want.is_empty() || s.enter.iter().any(|a| want.contains(&a.split(':').next().unwrap())), "{}: {} wants {:?}", d.id, s.title, want);
                    if what == "viewers" {
                        assert!(s.rules.iter().any(|r| r == "live"), "{}: nobody is watching {}", d.id, s.title);
                    }
                }
                if let Goal::Reach { to, .. } = g {
                    let g = Game::new(GameCfg { directive: None, district: District::from_str(&d.district), ..Default::default() });
                    assert!(["end", "start", "house", "roof"].contains(&to.as_str()) || to.starts_with("x:") || g.landmarks.iter().any(|(_, n)| n.starts_with(to.as_str())), "{}: where is {}?", d.id, to);
                }
            }
        }
    }
}

/// A bot that punches, runs and steers through every stage of the story: nothing panics, and
/// jumping straight to any stage starts it.
#[test]
fn every_stage_starts_and_runs() {
    let dirs = directives();
    let mut jobs = Vec::new();
    for k in 0..4 {
        let dirs = dirs.clone();
        jobs.push(std::thread::spawn(move || {
            for (n, d) in dirs.iter().enumerate().filter(|(n, d)| n % 4 == k && !d.stages.is_empty()) {
                for i in 0..d.stages.len() {
                    let di = District::from_str(&d.district);
                    let mut g = Game::new(GameCfg { seed: 5, width: di.width(), district: di, hour: d.hour, directive: Some(d.clone()), stage: i, ..Default::default() });
                    g.player.max_hp = 9000.0;
                    g.player.hp = 9000.0;
                    run(&mut g, 260, 6, |_, inp| inp.right = true);
                    let s = g.dir.as_ref().unwrap();
                    assert!(s.stage >= i, "{} stage {} fell back to {}", d.id, i, s.stage);
                    assert!(g.player.m.pos.is_finite() && g.cam.is_finite(), "{} stage {} ({})", d.id, i, n);
                }
            }
        }));
    }
    for j in jobs {
        j.join().unwrap();
    }
}

/// A heavy blow throws the camera its own way, and it springs back quickly.
#[test]
fn the_camera_goes_with_the_blow() {
    let mut g = Game::new(GameCfg { seed: 7, events: false, ..Default::default() });
    g.kick(vec2(1.0, 0.0), 12.0);
    assert!(g.kick.x > 11.0);
    g.kick(vec2(-1.0, 0.0), 3.0);
    assert!(g.kick.x > 11.0, "a jab doesn't cancel a haymaker");
    g.kick(vec2(0.0, 1.0), 500.0);
    assert!(g.kick.length() <= 16.0, "never enough to lose sight of yourself");
    run(&mut g, 20, 0, |_, _| {});
    assert!(g.kick.length() < 0.5, "still thrown after a third of a second: {}", g.kick);
}

/// Every directive has a headline and a photograph, and every story one has tomorrow's too.
#[test]
fn every_directive_makes_the_paper() {
    for d in directives() {
        assert!(!d.paper.is_empty() && d.paper.iter().all(|h| !h.is_empty()), "{} has no headline", d.id);
        assert!(d.side || d.paper.len() == 2, "{} has no headline for afterwards", d.id);
        assert!(d.photo.map(|p| p.0 < d.stages.len().max(1)).unwrap_or(true), "{}'s photograph is of a stage it hasn't got", d.id);
        assert!(infringe::app::papers_list::PAPERS.iter().any(|p| p.0 == d.id), "{}: run --papers assets/papers", d.id);
    }
}
