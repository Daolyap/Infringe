//! The Peyle Underground, HMP Dreadnought, and people with sides (`sim/riot.rs`).

use infringe::sim::game::{Game, GameCfg};
use infringe::sim::gen::{District, GROUND_Y};
use infringe::sim::heat::STARS;
use infringe::sim::maps::metro::{BORE, STREET, VAULT};
use infringe::sim::maps::plan::{Job, ZoneK};
use infringe::sim::people::{Act, Role};
use infringe::sim::player::{Held, Input};
use infringe::sim::riot::{OFFICERS, RIOTERS};
use infringe::sim::setpiece::{BPhase, BigK};
use infringe::sim::world::F_TREAD;
use macroquad::math::{vec2, Vec2};

fn game(district: District, seed: u64) -> Game {
    Game::new(GameCfg { seed, district, width: district.width(), hour: 14.0, disguised: false, events: false, tips: !0, ..Default::default() })
}

fn idle(g: &Game) -> Input {
    Input { aim: g.player.chest() + vec2(60.0, 0.0), ..Default::default() }
}

/// Bare streets: nobody in the way of a test about walls.
fn alone(g: &mut Game) {
    g.people.list.clear();
}

#[test]
fn both_maps_lay_out_for_any_seed() {
    for seed in 0..12 {
        let g = game(District::Metro, seed);
        let zones = &g.world.plan.zones;
        assert_eq!(zones[0].x0, 0);
        assert_eq!(zones.last().unwrap().x1, g.world.w, "seed {seed}");
        assert!(zones.windows(2).all(|z| z[0].x1 == z[1].x0), "gaps in the line, seed {seed}");
        assert!(zones.iter().filter(|z| z.kind == ZoneK::Station).count() >= 3, "seed {seed}");
        for (i, _) in g.world.stairs.iter().enumerate() {
            assert!(g.world.stair_ok(i), "stair {i} missing, seed {seed}");
        }
        assert!(g.landmarks.len() >= 4 && g.world.buildings.len() > 15);
        assert!(!g.player.m.overlaps(&g.world, g.player.m.pos), "seed {seed} starts you in a wall");
        let g = game(District::Prison, seed);
        assert!(g.world.plan.wings.len() >= 2 && g.world.plan.cells.len() > 40, "seed {seed}");
        assert!(g.world.plan.boxes.iter().any(|b| b.wing == 255), "no governor's button, seed {seed}");
        let side = |s: u8| g.people.list.iter().filter(|p| p.side == s).count();
        assert!(side(RIOTERS) > 15 && side(OFFICERS) > 10, "seed {seed}: {} {}", side(RIOTERS), side(OFFICERS));
        assert!(g.people.list.iter().any(|p| p.role == Role::Armed), "nobody in the towers");
    }
}

#[test]
fn two_seeds_are_two_places() {
    let (a, b) = (game(District::Metro, 1), game(District::Metro, 2));
    assert_ne!(a.world.plan.zones.iter().map(|z| (z.x0, z.name.clone())).collect::<Vec<_>>(), b.world.plan.zones.iter().map(|z| (z.x0, z.name.clone())).collect::<Vec<_>>());
    let order = |g: &Game| {
        let mut l: Vec<_> = g.landmarks.clone();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        l.into_iter().map(|l| l.1).collect::<Vec<_>>()
    };
    let all: std::collections::HashSet<Vec<String>> = (0..6).map(|s| order(&game(District::Prison, s))).collect();
    assert!(all.len() >= 5, "six prisons came out as {}", all.len());
    // The same seed is the same place.
    let (a, b) = (game(District::Prison, 4), game(District::Prison, 4));
    assert_eq!(a.world.mat, b.world.mat);
}

/// Walk the way a player would: right, with a hop when something stops you. Returns how far.
fn walk(g: &mut Game, secs: u32) -> f32 {
    let from = g.player.m.pos.x;
    let mut stuck = 0;
    for _ in 0..secs * 60 {
        let x = g.player.m.pos.x;
        let mut i = Input { right: true, ..idle(g) };
        if stuck > 8 {
            i.jump_p = stuck % 40 == 9;
            i.jump_h = true;
        }
        g.step(&i);
        stuck = if (g.player.m.pos.x - x).abs() < 0.5 { stuck + 1 } else { 0 };
    }
    g.player.m.pos.x - from
}

#[test]
fn you_can_walk_the_line_and_the_prison() {
    let mut g = game(District::Metro, 3);
    alone(&mut g);
    let d = walk(&mut g, 14);
    assert!(d > 2600.0, "got {d} along the line");
    assert!(g.player.m.pos.y > BORE as f32, "ended up at {}", g.player.m.pos.y);
    let mut g = game(District::Prison, 3);
    alone(&mut g);
    let d = walk(&mut g, 16);
    assert!(d > 3000.0, "got {d} through the prison");
}

#[test]
fn the_escalator_takes_a_hop_and_carries_you_to_the_street() {
    let mut g = game(District::Metro, 3);
    alone(&mut g);
    for s in 0..g.world.stairs.len() {
        let (lo, hi) = g.world.stairs[s];
        let dir = (hi.x - lo.x).signum();
        // Running past the foot of it leaves you on the platform.
        g.player.m.pos = lo - vec2(dir * 40.0, 0.0);
        g.player.m.vel = Vec2::ZERO;
        for _ in 0..50 {
            g.step(&Input { right: dir > 0.0, left: dir < 0.0, ..idle(&g) });
        }
        assert!((g.player.m.pos.y - lo.y).abs() < 6.0, "swept up it: {}", g.player.m.pos.y);
        // A hop, and it's a way up: early, late, or most of the way under it.
        for off in [24.0, 60.0, -30.0] {
        g.player.m.pos = lo - vec2(dir * off, 0.0);
        g.player.m.vel = Vec2::ZERO;
        g.player.flying = false;
        for t in 0..260 {
            g.step(&Input { right: dir > 0.0, left: dir < 0.0, jump_p: t == 4, jump_h: t >= 4 && t < 60, ..idle(&g) });
            if (g.player.m.pos.x - hi.x) * dir > 10.0 {
                break;
            }
        }
        assert!((g.player.m.pos.y - STREET as f32).abs() < 3.0, "stair {s} from {off}: ended at {:?}, {lo} to {hi}", g.player.m.pos);
        }
        // And down is a matter of holding down on the grating.
        g.player.m.pos = vec2(hi.x - dir * 26.0, STREET as f32);
        g.player.m.vel = Vec2::ZERO;
        for t in 0..170 {
            g.step(&Input { down: t < 20, right: t > 30 && dir < 0.0, left: t > 30 && dir > 0.0, ..idle(&g) });
        }
        assert!(g.player.m.pos.y > STREET as f32 + 120.0, "still up at {}", g.player.m.pos.y);
    }
}

#[test]
fn you_climb_a_wing_by_its_stairs() {
    let mut g = game(District::Prison, 3);
    alone(&mut g);
    let (x0, x1, _) = g.world.plan.wings[0].clone();
    let flights: Vec<(Vec2, Vec2)> = g.world.stairs.iter().filter(|s| s.0.x > x0 && s.0.x < x1).copied().collect();
    assert!(flights.len() >= 2);
    for (lo, hi) in flights {
        let dir = (hi.x - lo.x).signum();
        g.player.m.pos = lo - vec2(dir * 2.0, 1.0);
        g.player.m.vel = Vec2::ZERO;
        for t in 0..80 {
            g.step(&Input { right: dir > 0.0, left: dir < 0.0, jump_p: t == 6, jump_h: t >= 6 && t < 10, ..idle(&g) });
            if (g.player.m.pos.x - hi.x) * dir > 8.0 && g.player.m.on_ground {
                break;
            }
        }
        assert!((g.player.m.pos.y - hi.y).abs() < 3.0, "at {} for a floor at {}", g.player.m.pos.y, hi.y);
    }
}

#[test]
fn breaking_the_roof_brings_the_street_down() {
    let mut g = game(District::Metro, 5);
    // Under a house, away from the escalators.
    let b = g.world.buildings.iter().find(|b| b.style != 9 && !b.name.contains("STATION") && !g.world.plan.shafts.iter().any(|s| b.x1 + 40 > s.0 && b.x0 - 40 < s.1) && b.x0 > 900).cloned().expect("a house on the roof");
    let mid = (b.x0 + b.x1) as f32 * 0.5;
    let ceil = g.world.plan.zone_at(mid).unwrap().ceil;
    g.people.list.clear();
    g.player.m.pos = vec2(mid - 260.0, GROUND_Y as f32);
    g.update_camera(1.0);
    let up = g.people.spawn(Role::Civ, b.x0 as f32 - 2.0, STREET as f32);
    g.people.list[up].xmax = g.world.w as f32;
    // A small hole is only a hole.
    g.world.blast(mid, ceil as f32 - 4.0, 8.0, 400.0, vec2(0.0, 0.0));
    for _ in 0..30 {
        g.step(&idle(&g));
    }
    assert_eq!(g.metro.falls, 0, "one knock and it all came down");
    // Enough of it isn't.
    for k in 0..12 {
        g.world.blast(mid - 24.0 + (k % 4) as f32 * 16.0, ceil as f32 - 6.0 - (k / 4) as f32 * 14.0, 17.0, 500.0, vec2(0.0, 0.0));
    }
    for _ in 0..240 {
        g.step(&idle(&g));
    }
    assert!(g.metro.falls >= 1, "the roof held");
    let hole = (STREET..STREET + 40).filter(|y| !g.world.walk_blocked(mid as i32 - 30, *y)).count();
    assert!(hole > 30, "the street's still up there: {hole} open of 40");
    assert!(g.world.buildings.iter().any(|q| q.x0 == b.x0 && q.toppled), "the house stayed up without a street");
    let p = &g.people.list[up];
    assert!(p.body.center().y > STREET as f32 + 60.0, "they're still on the pavement at {}", p.body.center().y);
}

#[test]
fn the_roof_is_held_up_when_left_alone() {
    for seed in 0..4 {
        let mut g = game(District::Metro, seed);
        let n = g.world.mat.iter().filter(|m| infringe::sim::mat::structural(**m)).count();
        for _ in 0..240 {
            g.step(&idle(&g));
        }
        let m = g.world.mat.iter().filter(|m| infringe::sim::mat::structural(**m)).count();
        assert!(n - m < 60, "seed {seed} lost {} cells standing still", n - m);
        assert!(g.world.pieces.is_empty());
    }
}

#[test]
fn trains_run_stop_and_leave_the_platform_unharmed() {
    let mut g = game(District::Metro, 3);
    g.events = true;
    g.player.disguised = true;
    g.metro.train_t = 0.01;
    let alive = g.people.list.iter().filter(|p| p.alive && p.y > BORE as f32).count();
    let mut stopped = false;
    let mut seen = false;
    for _ in 0..60 * 26 {
        g.step(&idle(&g));
        if let Some(b) = g.bigs.iter().find(|b| b.kind == BigK::Train && b.tube) {
            seen = true;
            stopped |= b.vel.x.abs() < 1.0;
        }
    }
    assert!(seen && stopped, "seen {seen}, stopped {stopped}");
    let dead = g.people.list.iter().filter(|p| !p.alive && !p.gone).count();
    assert!(dead <= alive / 4, "{dead} of {alive} commuters dead of commuting");
    assert_eq!(g.tally("train"), 0.0);
}

#[test]
fn a_train_in_the_tunnel_can_be_braced() {
    let mut g = game(District::Metro, 3);
    alone(&mut g);
    g.events = true;
    // Well inside a tunnel, with the train already coming.
    let z = g.world.plan.zones.iter().filter(|z| z.kind == ZoneK::Tunnel && z.x1 - z.x0 > 200).nth(1).unwrap().clone();
    g.player.m.pos = vec2((z.x0 + z.x1) as f32 * 0.5, GROUND_Y as f32);
    g.player.max_hp = 1e6;
    g.player.hp = 1e6;
    g.send_train();
    let mut braced = false;
    for t in 0..60 * 25 {
        let mut i = idle(&g);
        i.punch_p = braced && t % 4 == 0;
        g.step(&i);
        braced |= g.bigs.iter().any(|b| b.tube && b.phase == BPhase::Brace);
        if g.bigs.iter().any(|b| b.tube && b.phase == BPhase::Wreck) {
            break;
        }
    }
    assert!(braced, "it never met you");
    assert!(g.bigs.iter().any(|b| b.tube && b.phase == BPhase::Wreck), "held, and nothing came of it");
    assert_eq!(g.tally("train"), 0.0, "no stage asked for one");
}

#[test]
fn police_follow_you_up_and_down() {
    let mut g = game(District::Metro, 3);
    alone(&mut g);
    let (lo, hi) = g.world.stairs[0];
    // You're on the street; he's on the platform.
    let far = if hi.x > lo.x { 220.0 } else { -220.0 };
    g.player.m.pos = vec2(hi.x + far, STREET as f32);
    let i = g.people.spawn(Role::Police, lo.x - far * 0.6, GROUND_Y as f32);
    g.people.list[i].xmax = g.world.w as f32;
    for _ in 0..60 * 16 {
        g.player.hp = g.player.max_hp;
        let at = g.player.chest();
        g.heat.last_known = Some(at);
        g.step(&idle(&g));
        if g.people.list[0].y < STREET as f32 + 10.0 {
            break;
        }
    }
    assert!((g.people.list[0].y - STREET as f32).abs() < 10.0, "he's at {:?}", (g.people.list[0].x, g.people.list[0].y));
}

#[test]
fn wanted_brings_forces_to_either_level_and_into_the_wings() {
    for (d, seed) in [(District::Metro, 3), (District::Metro, 8), (District::Prison, 3), (District::Prison, 8)] {
        let mut g = game(d, seed);
        g.events = true;
        alone(&mut g);
        if d == District::Prison {
            let w = g.world.plan.wings[0].clone();
            g.player.m.pos = vec2((w.0 + w.1) * 0.5, GROUND_Y as f32);
        }
        g.god = true;
        let at = g.player.chest();
        g.heat.add(STARS[3] + 5.0, at);
        let mut close = false;
        for _ in 0..60 * 20 {
            let at = g.player.chest();
            g.heat.seen(at);
            g.step(&idle(&g));
            close |= g.people.list.iter().any(|p| p.standing() && p.role.is_force() && (p.chest() - at).length() < 330.0);
        }
        assert!(close, "{:?} seed {seed}: nobody got to you", d);
    }
}

#[test]
fn the_ship_can_get_to_you_under_the_street() {
    for (d, seed) in [(District::Metro, 3), (District::Metro, 6), (District::Prison, 3)] {
        let mut g = game(d, seed);
        g.call_ship();
        for _ in 0..60 * 14 {
            g.step(&idle(&g));
            if g.end.is_some() {
                break;
            }
        }
        assert!(g.end.is_some(), "{d:?}: still waiting");
        if d == District::Metro {
            let e = g.extract.unwrap();
            assert!(e.pos.y < STREET as f32, "it left through the tunnel: {}", e.pos.y);
            assert_eq!(g.metro.falls, 0);
        }
    }
}

/// A prison wing, its lock box broken, and you nowhere near it.
fn riot(seed: u64) -> Game {
    let mut g = game(District::Prison, seed);
    let (x0, x1, _) = g.world.plan.wings[0].clone();
    g.player.disguised = true;
    // In the wing but out of it: on the roof.
    let top = g.world.buildings.iter().find(|b| b.x0 as f32 == x0).unwrap().top as f32;
    g.player.m.pos = vec2((x0 + x1) * 0.5, top - 2.0);
    g.update_camera(1.0);
    g.open_wing(0);
    g
}

#[test]
fn a_riot_hurts_both_sides_without_you_and_settles() {
    let (mut inmates, mut officers) = (0, 0);
    for seed in [3, 5, 11] {
        let mut g = riot(seed);
        let mut most = 0;
        let mut t = 0;
        while t < 60 * 110 && (t < 600 || g.riot.on) {
            g.step(&idle(&g));
            most = most.max(g.people.list.iter().filter(|p| p.standing() && p.fight.is_some()).count());
            t += 1;
        }
        assert!(most >= 14, "seed {seed}: only {most} in it");
        assert!(!g.riot.on, "seed {seed}: still going after {} s", t / 60);
        // Down, dead or done with it: hurt, on either side.
        let hurt = |s: u8| g.people.list.iter().filter(|p| p.side == s && (!p.alive || p.hp < p.max_hp * 0.6)).count();
        assert!(hurt(RIOTERS) >= 3 && hurt(OFFICERS) >= 3, "seed {seed}: {} and {} hurt", hurt(RIOTERS), hurt(OFFICERS));
        inmates += g.riot.dead.0;
        officers += g.riot.dead.1;
        assert_eq!(g.stats.civ_kills + g.stats.force_kills, 0, "none of that was you");
    }
    assert!(inmates > 0 && officers > 0, "{inmates} inmates and {officers} officers dead across three riots");
}

#[test]
fn a_riot_can_start_in_the_street() {
    let mut g = game(District::High, 7);
    g.player.disguised = true;
    let n = g.start_riot(vec2(500.0, GROUND_Y as f32), 20);
    assert!((14..=24).contains(&n), "{n} in it");
    let side = |g: &Game, s: u8| g.people.list.iter().filter(|p| p.fight.is_some() && p.side == s).count();
    assert!(side(&g, RIOTERS) >= 6 && side(&g, OFFICERS) >= 6);
    for _ in 0..60 * 20 {
        g.step(&idle(&g));
    }
    assert!(g.people.list.iter().filter(|p| p.side != 0 && p.hp < p.max_hp).count() >= 8);
}

#[test]
fn showing_yourself_turns_some_on_you_and_sends_some_running() {
    let mut g = riot(3);
    for _ in 0..200 {
        g.step(&idle(&g));
    }
    let (x0, x1, _) = g.world.plan.wings[0].clone();
    g.player.m.pos = vec2((x0 + x1) * 0.5, GROUND_Y as f32);
    g.player.disguised = false;
    let hp = g.player.hp;
    let (mut on_you, mut ran) = (0, 0);
    for _ in 0..240 {
        g.step(&idle(&g));
        on_you = on_you.max(g.people.list.iter().filter(|p| p.fight.map(|f| f.foe == infringe::sim::riot::YOU).unwrap_or(false)).count());
        ran = ran.max(g.people.list.iter().filter(|p| p.side != 0 && matches!(p.act, Act::Flee | Act::Cower) && p.fight.is_none()).count());
    }
    assert!(on_you >= 2 && ran >= 2, "{on_you} came for you, {ran} ran");
    assert!(g.player.hp < hp, "nobody landed one");
}

#[test]
fn a_cell_door_gives_to_a_fist_and_the_box_to_one() {
    let mut g = game(District::Prison, 3);
    alone(&mut g);
    let c = *g.world.plan.cells.iter().find(|c| c.occupied && c.at.y == GROUND_Y as f32).unwrap();
    g.player.m.pos = c.at - vec2(14.0, 0.0);
    for t in 0..150 {
        let mut i = Input { aim: c.at + vec2(8.0, -16.0), ..Default::default() };
        i.punch_p = t % 14 == 0;
        g.step(&i);
    }
    assert!(g.world.plan.cells.iter().any(|q| q.at == c.at && q.open > 0.5), "the door held");
    assert!(g.people.list.iter().any(|p| p.side == RIOTERS), "nobody came out");
    let mut g = game(District::Prison, 3);
    let b = g.world.plan.boxes.iter().find(|b| b.wing == 0).copied().unwrap();
    g.player.m.pos = vec2(b.at.x - 16.0, GROUND_Y as f32);
    for t in 0..40 {
        let mut i = Input { aim: b.at, ..Default::default() };
        i.punch_p = t % 14 == 0;
        g.step(&i);
    }
    assert!(g.world.plan.boxes.iter().any(|q| q.at == b.at && q.broken));
    for _ in 0..240 {
        g.step(&idle(&g));
    }
    assert!(g.world.plan.cells.iter().filter(|c| c.wing == 0).all(|c| c.open > 0.0), "some of the wing's still shut");
}

#[test]
fn hired_hands_look_the_part() {
    let mut g = game(District::Prison, 1);
    let i = g.hire(Job::Officer, vec2(300.0, GROUND_Y as f32));
    assert_eq!((g.people.list[i].side, g.people.list[i].kit), (OFFICERS, 2));
    let i = g.hire(Job::Inmate, vec2(300.0, GROUND_Y as f32));
    assert_eq!((g.people.list[i].side, g.people.list[i].kit), (RIOTERS, 1));
    let (lo, _) = g.world.stairs[0];
    let k = g.world.idx(lo.x as i32 + 14, lo.y as i32 - 12);
    assert!(g.world.flags[k] & F_TREAD != 0 || g.world.flags[k - 28] & F_TREAD != 0);
    assert!(VAULT < BORE);
}

/// A brawler loose on each for a minute, breaking, throwing, flying and calling down the army.
#[test]
fn a_brawler_gets_through_a_minute_of_each() {
    for (d, seed) in [(District::Metro, 21), (District::Metro, 22), (District::Prison, 21), (District::Prison, 22)] {
        let mut g = game(d, seed);
        g.events = true;
        g.god = true;
        let mut rng = infringe::rng::Rng::new(seed);
        if d == District::Prison {
            g.player.m.pos.x = g.world.plan.wings[0].0 + 80.0;
        }
        for tick in 0..60 * 60u32 {
            let c = g.player.chest();
            let near = g.people.list.iter().filter(|p| p.alive && !p.gone && !p.held).map(|p| p.body.center()).min_by(|a, b| (*a - c).length().total_cmp(&(*b - c).length()));
            let mut i = Input { aim: near.unwrap_or(c + vec2(60.0, 0.0)), ..Default::default() };
            let t = i.aim - c;
            i.right = t.x > 14.0;
            i.left = t.x < -14.0;
            i.punch_p = tick % 11 == 0;
            i.punch_h = (tick / 90) % 5 == 0;
            i.grab_p = tick % 37 == 0;
            i.slam_p = tick % 140 == 0 && rng.chance(0.6);
            i.dash_h = (tick / 200) % 3 == 0;
            i.jump_p = tick % 80 == 0 || (tick / 400) % 2 == 1 && tick % 33 == 0;
            i.jump_h = (tick / 400) % 2 == 1;
            i.down = g.player.held == Held::None && (tick / 300) % 7 == 0;
            if g.world.w as f32 - c.x < 200.0 {
                i.right = false;
                i.left = true;
            }
            g.step(&i);
            g.cues.clear();
            assert!(g.player.m.pos.x.is_finite() && g.player.m.pos.y < g.world.h as f32 + 60.0, "{d:?} {seed} tick {tick}: you're at {:?}", g.player.m.pos);
        }
        assert!(g.stats.civ_kills + g.stats.force_kills > 5, "{d:?} {seed}: a quiet minute");
    }
}
