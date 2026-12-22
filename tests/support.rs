//! What the ship sends (`sim/support.rs`) and what the night is like (`sim/conditions.rs`).

use infringe::sim::conditions::{legal, roll, Kind};
use infringe::sim::game::{Game, GameCfg};
use infringe::sim::gen::{District, GROUND_Y};
use infringe::sim::heat::STARS;
use infringe::sim::mat;
use infringe::sim::people::{Act, Role};
use infringe::sim::player::Input;
use infringe::sim::profile::Profile;
use infringe::sim::support::{loadout, Call, Stroke, POLYP_HP};
use infringe::sim::vehicles::{VKind, VState};
use macroquad::math::{vec2, Vec2};

fn cfg(d: District, c: &[Kind], s: &[Call]) -> GameCfg {
    GameCfg { seed: 7, width: d.width(), district: d, hour: 13.0, disguised: false, events: false, tips: !0, conditions: c.to_vec(), support: s.to_vec(), ..Default::default() }
}

/// The high street with nobody and nothing on it.
fn bare(s: &[Call]) -> Game {
    let mut g = Game::new(cfg(District::High, &[], s));
    g.people.list.clear();
    g.vehicles.list.clear();
    g
}

fn aim(g: &Game) -> Input {
    Input { aim: g.player.chest() + vec2(90.0, 14.0), ..Default::default() }
}

fn run(g: &mut Game, secs: f32) {
    for _ in 0..(secs * 60.0) as u32 {
        let i = aim(g);
        g.step(&i);
        g.cues.clear();
    }
}

fn key(i: &mut Input, s: Stroke) {
    match s {
        Stroke::Up => i.up = true,
        Stroke::Down => i.down = true,
        Stroke::Left => i.left = true,
        Stroke::Right => i.right = true,
    }
}

/// Type strokes as fingers do: a key down for a few ticks, then up.
fn spell(g: &mut Game, strokes: &[Stroke]) {
    for s in strokes {
        for k in 0..5 {
            let mut i = Input { call_h: true, ..aim(g) };
            if k < 3 {
                key(&mut i, *s);
            }
            g.step(&i);
        }
    }
}

/// Signal for it, throw the marker at `at`, and let go of everything.
fn call_at(g: &mut Game, c: Call, at: Vec2) {
    spell(g, c.signal());
    assert_eq!(g.support.armed, Some(c), "{:?} should be in hand", c);
    g.step(&Input { aim: at, punch_p: true, punch_h: true, ..Default::default() });
    assert_eq!(g.support.markers.len(), 1);
}

fn stand(g: &mut Game, role: Role, dx: f32) -> u32 {
    let x = g.player.m.pos.x + dx;
    let i = g.people.spawn(role, x, GROUND_Y as f32);
    let p = &mut g.people.list[i];
    p.act = Act::Idle;
    p.t = 99.0;
    p.xmax = 9000.0;
    p.id
}

fn alive(g: &Game, id: u32) -> bool {
    g.people.list.iter().any(|p| p.id == id && p.alive && !p.gone)
}

#[test]
fn signals_are_clear_of_each_other_and_longer_for_more() {
    for a in Call::ALL {
        assert!(!a.desc().is_empty() && a.signal().len() >= 4);
        assert_eq!(Call::from_id(a.id()), Some(a));
        for b in Call::ALL {
            assert!(a == b || !b.signal().starts_with(a.signal()), "{:?} is the start of {:?}", a, b);
        }
    }
    assert!(Call::Eclipse.signal().len() > Call::Lash.signal().len() && Call::Lash.signal().len() > Call::Pod.signal().len());
}

#[test]
fn a_signal_is_typed_with_the_move_keys_while_you_stand_still() {
    for c in [Call::Lash, Call::Pod, Call::Spores, Call::Tendril, Call::Polyp] {
        let mut g = bare(&[c]);
        run(&mut g, 0.3);
        let x = g.player.m.pos.x;
        spell(&mut g, c.signal());
        assert_eq!(g.support.armed, Some(c));
        assert!((g.player.m.pos.x - x).abs() < 2.0, "you stood still for {:?}", c);
    }
    // And without the key the same keys walk.
    let mut g = bare(&[Call::Pod]);
    let x = g.player.m.pos.x;
    for _ in 0..30 {
        let i = Input { right: true, ..aim(&g) };
        g.step(&i);
    }
    assert!(g.player.m.pos.x > x + 40.0 && g.support.typed.is_empty());
}

#[test]
fn a_wrong_stroke_starts_it_again() {
    let mut g = bare(&[Call::Pod, Call::Lash]);
    spell(&mut g, &[Stroke::Down, Stroke::Down]);
    assert_eq!(g.support.typed.len(), 2);
    spell(&mut g, &[Stroke::Left]);
    assert!(g.support.typed.is_empty() && g.support.cough > 0.0 && g.support.armed.is_none());
    spell(&mut g, Call::Pod.signal());
    assert_eq!(g.support.armed, Some(Call::Pod));
    // Letting go forgets what you'd typed.
    let mut g = bare(&[Call::Pod]);
    spell(&mut g, &[Stroke::Down]);
    run(&mut g, 0.1);
    assert!(g.support.typed.is_empty());
}

#[test]
fn a_call_is_spent_and_cools_down() {
    let mut g = bare(&[Call::Pod]);
    let at = g.player.chest() + vec2(200.0, 20.0);
    call_at(&mut g, Call::Pod, at);
    let left = g.support.slots[0].uses;
    assert_eq!(left, Call::Pod.uses() - 1);
    spell(&mut g, Call::Pod.signal());
    assert!(g.support.armed.is_none(), "not twice in a row");
    // Putting the marker away costs nothing.
    let mut g = bare(&[Call::Pod]);
    spell(&mut g, Call::Pod.signal());
    let i = Input { grab_p: true, ..aim(&g) };
    g.step(&i);
    assert!(g.support.armed.is_none() && g.support.slots[0].uses == Call::Pod.uses());
}

#[test]
fn throwing_a_marker_is_not_a_punch() {
    let mut g = bare(&[Call::Pod]);
    let id = stand(&mut g, Role::Civ, 16.0);
    spell(&mut g, Call::Pod.signal());
    for k in 0..20 {
        let c = g.player.chest();
        g.step(&Input { aim: c + vec2(200.0, 10.0), punch_p: k == 0, punch_h: true, ..Default::default() });
    }
    assert!(g.people.list.iter().any(|p| p.id == id && p.hp >= p.max_hp), "nobody got hit");
}

#[test]
fn jammed_refuses_until_the_van_is_a_wreck() {
    let mut g = Game::new(cfg(District::High, &[Kind::Jammed], &[Call::Pod]));
    assert!(g.jammed());
    spell(&mut g, &Call::Pod.signal()[..1]);
    assert!(g.support.typed.is_empty() && g.support.why == "JAMMED");
    let at = g.conditions.jammer.unwrap();
    g.player.m.pos.x = at.x - 160.0;
    let van = g.vehicles.list.iter().position(|v| v.kind == VKind::Decon).unwrap();
    g.vehicles.list[van].hurt(900.0, Vec2::ZERO, true);
    run(&mut g, 0.2);
    assert!(!g.jammed());
    spell(&mut g, Call::Pod.signal());
    assert_eq!(g.support.armed, Some(Call::Pod));
}

#[test]
fn the_lash_walks_the_street() {
    let mut g = bare(&[Call::Lash]);
    let ids: Vec<u32> = (0..4).map(|k| stand(&mut g, Role::Soldier, 190.0 + 70.0 * k as f32)).collect();
    let behind = stand(&mut g, Role::Civ, -160.0);
    let at = g.player.chest() + vec2(130.0, 20.0);
    call_at(&mut g, Call::Lash, at);
    run(&mut g, 5.0);
    let dead = ids.iter().filter(|i| !alive(&g, **i)).count();
    assert!(dead >= 3, "{} of 4 in its way died", dead);
    assert!(alive(&g, behind), "it went the way it was thrown");
    // And you, if you stand in it.
    let mut g = bare(&[]);
    let (at, hp) = (g.player.m.pos, g.player.hp);
    g.arrive(Call::Lash, at + vec2(-40.0, 0.0), 1.0);
    run(&mut g, 2.6);
    assert!(g.player.hp < hp - 20.0);
}

#[test]
fn a_pod_kills_under_it_then_feeds_you() {
    let mut g = bare(&[Call::Pod]);
    g.player.hp = 60.0;
    g.player.biomass = 25.0;
    let x = g.player.m.pos.x + 90.0;
    g.arrive(Call::Pod, vec2(x, GROUND_Y as f32), 1.0);
    let under = stand(&mut g, Role::Civ, 90.0);
    for _ in 0..40 {
        g.step(&Input { aim: vec2(x, 400.0), ..Default::default() });
    }
    assert!(!alive(&g, under), "it lands on them");
    for _ in 0..260 {
        let right = g.player.m.pos.x < x - 24.0;
        g.step(&Input { aim: vec2(x, 400.0), right, ..Default::default() });
    }
    assert!(g.player.hp > 110.0, "healed to {}", g.player.hp);
    assert!(g.player.biomass > 60.0, "fed to {}", g.player.biomass);
    // Under it yourself.
    let mut g = bare(&[]);
    let (at, hp) = (g.player.m.pos, g.player.hp);
    g.arrive(Call::Pod, at, 1.0);
    run(&mut g, 0.7);
    assert!(g.player.hp < hp - 20.0);
}

#[test]
fn spores_turn_them_on_each_other() {
    let mut g = bare(&[]);
    for k in 0..10 {
        stand(&mut g, if k % 3 == 0 { Role::Police } else { Role::Civ }, 300.0 + 11.0 * k as f32);
    }
    let x = g.player.m.pos.x + 350.0;
    g.arrive(Call::Spores, vec2(x, GROUND_Y as f32), 1.0);
    let mut turned = 0;
    for _ in 0..600 {
        let i = aim(&g);
        g.step(&i);
        turned = turned.max(g.support.rabid.len());
    }
    assert!(turned >= 5, "{} turned", turned);
    let down = g.people.list.iter().filter(|p| !p.alive || p.hp < p.max_hp).count();
    assert!(down >= 4, "{} of 10 hurt by the rest", down);
    // Bad for you too.
    let mut g = bare(&[]);
    let (at, hp) = (g.player.m.pos, g.player.hp);
    g.arrive(Call::Spores, at, 1.0);
    run(&mut g, 3.0);
    assert!(g.player.hp < hp - 8.0);
}

#[test]
fn a_tendril_takes_what_you_marked() {
    // A person: slammed, then kept.
    let mut g = bare(&[Call::Tendril]);
    let id = stand(&mut g, Role::Soldier, 150.0);
    let at = g.people.list[0].chest();
    call_at(&mut g, Call::Tendril, at);
    run(&mut g, 4.0);
    assert!(g.people.list.iter().any(|p| p.id == id && !p.alive && p.gone), "taken");
    // A car: wrecked.
    let mut g = bare(&[]);
    let x = g.player.m.pos.x + 160.0;
    let v = g.vehicles.spawn(VKind::Car, x, GROUND_Y as f32, 1.0);
    g.vehicles.list[v].cruise = 0.0;
    g.vehicles.list[v].state = VState::Stop;
    g.vehicles.list[v].vel = Vec2::ZERO;
    g.arrive(Call::Tendril, vec2(x, GROUND_Y as f32 - 6.0), 1.0);
    run(&mut g, 0.95);
    assert!(g.vehicles.list[v].pos.y < GROUND_Y as f32 - 40.0, "up it goes");
    run(&mut g, 1.6);
    assert!(g.vehicles.list[v].exploded);
    // A roof: a lump of it comes down.
    let mut g = bare(&[]);
    let (x, top) = {
        let b = g.world.buildings.iter().find(|b| b.storeys >= 2).unwrap();
        ((b.x0 + b.x1) as f32 * 0.5, b.ground)
    };
    let y = (0..top).find(|y| g.world.walk_blocked(x as i32, *y)).unwrap();
    g.player.m.pos.x = x - 200.0;
    let before = g.world.broken_total;
    g.arrive(Call::Tendril, vec2(x, y as f32 - 1.0), 1.0);
    run(&mut g, 1.0);
    assert!(!g.support.tendrils[0].chunk.is_empty(), "it has a piece of it");
    run(&mut g, 3.0);
    assert!(g.world.broken_total > before + 60);
    // You, if you're what's there.
    let mut g = bare(&[]);
    let (at, hp) = (g.player.chest(), g.player.hp);
    g.arrive(Call::Tendril, at, 1.0);
    run(&mut g, 2.5);
    assert!(g.player.hp < hp - 20.0 && g.player.alive());
}

#[test]
fn a_tendril_takes_a_supe_too() {
    use infringe::sim::rival::{RKind, RState};
    let mut g = bare(&[]);
    let at = g.player.m.pos + vec2(180.0, 0.0);
    let r = g.spawn_rival_at(RKind::Bulwark, at);
    g.rivals[r].m.pos = at;
    g.rivals[r].state = RState::Idle { t: 1.0 };
    let hp = g.rivals[r].hp;
    let c = g.rivals[r].chest();
    g.arrive(Call::Tendril, c, 1.0);
    run(&mut g, 2.6);
    assert!(g.rivals[r].hp < hp - 40.0, "{} of {}", g.rivals[r].hp, hp);
}

#[test]
fn a_polyp_lashes_what_comes_near_and_can_be_killed() {
    let mut g = bare(&[]);
    let near = stand(&mut g, Role::Soldier, 330.0);
    let far = stand(&mut g, Role::Civ, 560.0);
    let x = g.player.m.pos.x + 300.0;
    g.arrive(Call::Polyp, vec2(x, GROUND_Y as f32), 1.0);
    run(&mut g, 5.0);
    let hurt = |g: &Game, id: u32| g.people.list.iter().find(|p| p.id == id).map(|p| !p.alive || p.hp < p.max_hp).unwrap();
    assert!(hurt(&g, near) && !hurt(&g, far));
    // It hits you, and you can hit it.
    g.player.m.pos.x = x - 26.0;
    let hp = g.player.hp;
    let mut n = 0;
    while !g.support.polyps.is_empty() && n < 900 {
        n += 1;
        g.player.m.pos.x = x - 20.0;
        let c = g.player.chest();
        g.player.hp = g.player.hp.max(100.0);
        g.step(&Input { aim: c + vec2(40.0, 4.0), punch_p: n % 10 == 0, ..Default::default() });
    }
    assert!(g.player.hp < hp, "it's never met you");
    assert!(n < 900 && POLYP_HP > 100.0, "punched to death in {} ticks", n);
}

#[test]
fn an_eclipse_hides_you() {
    let mut g = bare(&[Call::Eclipse]);
    g.events = true;
    let c = g.player.chest();
    let cop = stand(&mut g, Role::Police, 700.0);
    g.heat.add(STARS[2], c);
    g.heat.seen(c);
    spell(&mut g, Call::Eclipse.signal());
    assert!(g.support.eclipse > 19.0 && g.heat.last_known.is_none());
    run(&mut g, 3.0);
    assert!(g.dark > 0.9);
    assert!(g.people.list.iter().find(|p| p.id == cop).map(|p| p.morale < 0.6 || !p.alive).unwrap());
    g.people.list.clear();
    run(&mut g, 20.5);
    assert!(g.dark < 0.2, "and the light comes back ({})", g.dark);
}

#[test]
fn calls_work_everywhere() {
    for d in District::ALL {
        let mut g = Game::new(cfg(d, &[], &[]));
        let x = g.player.m.pos.x + 200.0;
        let y = g.player.m.pos.y;
        for (k, c) in Call::ALL.into_iter().enumerate() {
            g.arrive(c, vec2(x + 90.0 * k as f32, y), if k % 2 == 0 { 1.0 } else { -1.0 });
            run(&mut g, 1.2);
        }
        g.player.hp = g.player.max_hp;
        run(&mut g, 3.0);
    }
}

#[test]
fn a_loadout_is_four_at_most() {
    let mut p = Profile::default();
    assert_eq!(loadout(&p), vec![Call::Lash, Call::Pod]);
    p.calls = ["polyp", "lash", "nonsense", "spores", "eclipse"].map(String::from).to_vec();
    assert_eq!(loadout(&p), vec![Call::Lash, Call::Pod, Call::Polyp, Call::Spores]);
    p.loadout = vec!["eclipse".into()];
    assert_eq!(loadout(&p), vec![Call::Eclipse]);
    // Old saves still load.
    let old: Profile = serde_json::from_str("{\"souls\": 5}").unwrap();
    assert!(old.calls.is_empty() && old.souls == 5);
}

// ----------------------------------------------------------------- conditions

#[test]
fn one_weather_at_a_time_and_none_in_space() {
    let all = Kind::ALL;
    assert_eq!(legal(&all, District::High).iter().filter(|k| k.weather()).count(), 1);
    assert_eq!(legal(&all, District::Moon).iter().filter(|k| k.weather()).count(), 0);
    for s in 0..300 {
        for d in [District::High, District::Orbit] {
            let v = roll(s, d);
            assert!(v.len() <= 2 && legal(&v, d) == v);
        }
    }
    for k in all {
        assert!(!k.desc().is_empty() && !k.line().is_empty() && k.bonus() > 0.0);
    }
}

#[test]
fn every_condition_runs_in_every_district() {
    std::thread::scope(|s| {
        for half in 0..2 {
            s.spawn(move || {
                for (i, d) in District::ALL.into_iter().enumerate().filter(|(i, _)| i % 2 == half) {
                    for k in Kind::ALL {
                        let mut g = Game::new(GameCfg { events: true, disguised: i % 3 == 0, hour: 22.0, ..cfg(d, &[k], &[Call::Pod]) });
                        for t in 0..150 {
                            let c = g.player.chest();
                            g.step(&Input { aim: c + vec2(60.0, 0.0), right: t < 90, jump_p: t == 30 || t == 45, jump_h: t > 30, dash_h: t > 60, ..Default::default() });
                            g.cues.clear();
                        }
                    }
                }
            });
        }
    });
}

#[test]
fn snow_lies_and_takes_footprints() {
    let mut g = Game::new(cfg(District::High, &[Kind::Snow], &[]));
    let x0 = g.player.m.pos.x as i32;
    let lying = |g: &Game| (x0 + 10..x0 + 130).map(|x| g.conditions.snow[x as usize].d as u32).sum::<u32>();
    let before = lying(&g);
    assert!(before > 120 * 60, "it's lying");
    for _ in 0..60 {
        let i = Input { right: true, ..aim(&g) };
        g.step(&i);
    }
    assert!(lying(&g) < before * 9 / 10, "you leave tracks");
}

#[test]
fn cars_slide_in_snow() {
    let stop = |k: &[Kind]| {
        let mut g = Game::new(cfg(District::High, k, &[]));
        g.people.list.clear();
        g.vehicles.list.clear();
        let x = g.player.m.pos.x + 200.0;
        let i = g.vehicles.spawn(VKind::Car, x, GROUND_Y as f32, 1.0);
        g.vehicles.list[i].vel.x = 170.0;
        g.vehicles.list[i].goal = x + 60.0;
        run(&mut g, 4.0);
        g.vehicles.list[i].pos.x - x
    };
    let (dry, snow) = (stop(&[]), stop(&[Kind::Snow]));
    assert!(snow > dry + 60.0, "stopped in {} dry, {} on snow", dry, snow);
}

#[test]
fn blood_on_snow_gives_you_away() {
    let mut g = Game::new(cfg(District::High, &[Kind::Snow], &[]));
    g.people.list.clear();
    g.player.disguised = true;
    g.player.bloody = 0.9;
    let start = g.player.m.pos.x;
    for _ in 0..150 {
        let i = Input { right: true, ..aim(&g) };
        g.step(&i);
    }
    assert!(g.conditions.trail.len() > 7, "{} drops in {} cells, bloody {}", g.conditions.trail.len(), g.player.m.pos.x - start, g.player.bloody);
    let c = vec2(start, 440.0);
    g.heat.add(STARS[1], c);
    g.heat.unseen = 5.0;
    g.player.m.pos.x += 420.0;
    let i = g.people.spawn(Role::Police, start + 60.0, GROUND_Y as f32);
    g.people.list[i].act = Act::Pursue;
    run(&mut g, 1.0);
    let lk = g.heat.last_known.unwrap();
    assert!(lk.x > start + 200.0, "they've gone to the end of the trail, not where you were");
}

#[test]
fn fog_is_short_sight() {
    let seen = |k: &[Kind]| {
        let mut g = Game::new(cfg(District::High, k, &[]));
        g.people.list.clear();
        g.vehicles.list.clear();
        g.player.m.pos.x = 200.0;
        let i = g.people.spawn(Role::Police, 30.0, GROUND_Y as f32);
        g.people.list[i].act = Act::Pursue;
        g.people.list[i].x = 200.0 - 165.0 - 25.0;
        run(&mut g, 0.5);
        g.people.list[i].act == Act::Shoot
    };
    assert!(seen(&[]) && !seen(&[Kind::Fog]));
}

#[test]
fn a_storm_blows_you_about_and_strikes_whats_highest() {
    let drift = |k: &[Kind]| {
        let mut g = Game::new(cfg(District::High, k, &[]));
        g.people.list.clear();
        g.player.m.pos.y = 180.0;
        g.player.flying = true;
        let x = g.player.m.pos.x;
        for _ in 0..90 {
            g.player.flying = true;
            g.conditions.gather = None;
            let i = aim(&g);
            g.step(&i);
        }
        (g.player.m.pos.x - x).abs()
    };
    let (calm, blown) = (drift(&[]), drift(&[Kind::Storm]));
    assert!(calm < 5.0 && blown > 30.0, "{} calm, {} blown", calm, blown);
    // Highest thing about: you, up there. Down on the street next to a building, not you.
    let mut g = Game::new(cfg(District::High, &[Kind::Storm], &[]));
    let b = g.world.buildings.iter().find(|b| b.storeys >= 2).unwrap().clone();
    let mid = (b.x0 + b.x1) as f32 * 0.5;
    g.vehicles.list.clear();
    g.player.m.pos = vec2(mid, 90.0);
    g.player.flying = true;
    let hp = g.player.hp;
    g.lightning(mid);
    assert!(g.player.hp < hp - 20.0);
    g.player.m.pos = vec2(b.x0 as f32 - 20.0, GROUND_Y as f32);
    let hp = g.player.hp;
    let broken = g.world.broken_total;
    g.lightning(mid);
    assert_eq!(g.player.hp, hp);
    assert!(g.world.broken_total > broken, "the roof took it");
    // The street's wet: a bolt conducts further through it.
    run(&mut g, 0.5);
    assert!(g.people.list.iter().filter(|p| p.wet > 0.0).count() > 0);
}

#[test]
fn heat_dries_everything_out_and_brings_them_outside() {
    let burnt = |k: &[Kind]| {
        let mut g = Game::new(cfg(District::High, k, &[]));
        let b = g.world.buildings.iter().find(|b| b.storeys >= 2).unwrap().clone();
        for x in (b.x0..b.x1).step_by(12) {
            g.world.ignite(x, b.ground - 30, 3);
        }
        g.player.m.pos.x = b.x0 as f32 - 60.0;
        run(&mut g, 7.0);
        (b.x0..b.x1).flat_map(|x| (b.top..b.ground).map(move |y| (x, y))).filter(|(x, y)| matches!(g.world.get(*x, *y), mat::FIRE | mat::ASH)).count()
    };
    let (mild, hot) = (burnt(&[]), burnt(&[Kind::Heatwave]));
    assert!(hot as f32 > mild as f32 * 1.3, "{} burning, {} in the heat", mild, hot);
    let out = |k: &[Kind]| Game::new(cfg(District::High, k, &[])).people.list.iter().filter(|p| p.role == Role::Civ && !p.indoors).count();
    assert!(out(&[Kind::Heatwave]) >= out(&[]) + 25);
    assert!(out(&[Kind::Curfew]) * 3 < out(&[]), "and a curfew takes them in");
}

#[test]
fn a_blackout_is_dark() {
    let mut g = Game::new(cfg(District::High, &[Kind::Blackout], &[]));
    run(&mut g, 1.0);
    assert!(g.dark > 0.85);
}

#[test]
fn out_during_a_curfew_is_suspicious() {
    let known = |k: &[Kind], inside: bool| {
        let mut g = Game::new(GameCfg { disguised: true, hour: 22.0, ..cfg(District::High, k, &[]) });
        assert!(k.is_empty() || g.people.list.iter().filter(|p| p.role == Role::Police && p.beat.is_some()).count() >= 6, "patrols");
        g.people.list.clear();
        if inside {
            let b = g.world.buildings.iter().find(|b| b.storeys >= 2).unwrap().clone();
            g.player.m.pos.x = (b.x0 + b.x1) as f32 * 0.5;
        }
        stand(&mut g, Role::Police, 90.0);
        run(&mut g, 4.0);
        g.exposed_t > 0.0
    };
    assert!(known(&[Kind::Curfew], false));
    assert!(!known(&[], false), "any other night you're just a man");
    assert!(!known(&[Kind::Curfew], true), "and indoors you're a resident");
}

#[test]
fn unrest_starts_without_you() {
    let (mut line, mut mob) = (0, 0);
    for seed in 0..5 {
        let mut g = Game::new(GameCfg { disguised: true, seed, ..cfg(District::High, &[Kind::Unrest], &[]) });
        let r = g.conditions.riot.clone().unwrap();
        g.player.m.pos.x = r.x - 420.0;
        g.update_camera(1.0);
        for _ in 0..840 {
            let i = aim(&g);
            g.step(&i);
        }
        let hurt = |ids: &[u32]| g.people.list.iter().filter(|p| ids.contains(&p.id) && (p.hp < p.max_hp || !p.alive)).count();
        line += hurt(&r.line);
        mob += hurt(&r.mob);
        assert!(g.stats.souls == 0 && g.heat.stars == 0, "seed {seed}: none of it's yours: {} souls, {} heat", g.stats.souls, g.heat.points);
    }
    assert!(line >= 10 && mob >= 10, "{line} police and {mob} of the crowd hurt in five");
}

#[test]
fn hunters_are_there_first_and_see_through_you() {
    let mut g = Game::new(GameCfg { disguised: true, ..cfg(District::High, &[Kind::Hunted], &[]) });
    assert!(g.people.list.iter().filter(|p| p.role.is_hunter()).count() >= 8 && g.hunters >= 2);
    g.people.list.clear();
    stand(&mut g, Role::Netter, 60.0);
    run(&mut g, 4.0);
    assert!(g.exposed_t > 0.0 || !g.player.disguised);
}

#[test]
fn viral_pays() {
    let filmers = |k: &[Kind]| Game::new(cfg(District::High, k, &[])).people.list.iter().filter(|p| !p.indoors && p.film_k < 0.18).count();
    assert!(filmers(&[Kind::Viral]) > filmers(&[]) * 2);
    let post = |k: &[Kind]| {
        let mut g = Game::new(cfg(District::High, k, &[]));
        g.people.list.clear();
        let id = stand(&mut g, Role::Civ, 130.0);
        let p = g.people.list.iter_mut().find(|p| p.id == id).unwrap();
        p.act = Act::Film;
        p.t = 20.0;
        p.film_k = 0.1;
        run(&mut g, 4.0);
        (g.stats.souls, g.feed.first().map(|p| p.rate).unwrap_or(0.0))
    };
    let (a, b) = (post(&[]), post(&[Kind::Viral]));
    assert!(a.1 > 0.0 && b.1 > a.1 * 2.0 && b.0 > a.0, "{:?} {:?}", a, b);
}
