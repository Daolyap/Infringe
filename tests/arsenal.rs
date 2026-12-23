//! Found weapons (`arsenal.rs`), the hunting sense (`hunt.rs`) and the sandbox's instruments
//! (`lab.rs`), headless.

use infringe::sim::arsenal::*;
use infringe::sim::body::*;
use infringe::sim::game::{Game, GameCfg, ProjK};
use infringe::sim::gen::District;
use infringe::sim::hunt::*;
use infringe::sim::lab::*;
use infringe::sim::mat::*;
use infringe::sim::people::{How, Role};
use infringe::sim::player::{Held, Input};
use infringe::sim::toys::Toy;
use infringe::sim::vehicles::{VKind, VState};
use macroquad::math::{vec2, Vec2};

/// You on an empty road, nobody and nothing about.
fn game() -> Game {
    let mut g = Game::new(GameCfg { seed: 5, width: 3000, district: District::High, hour: 14.0, disguised: false, events: false, tips: !0, ..Default::default() });
    let gy = g.world.ground_y;
    let b0 = 1500;
    for x in b0 - 420..b0 + 420 {
        for y in 0..gy {
            g.world.set(x, y, AIR);
            let i = g.world.idx(x, y);
            g.world.bg[i] = 0;
        }
    }
    g.world.buildings.retain(|b| b.x1 < b0 - 420 || b.x0 > b0 + 420);
    g.world.pieces.clear();
    g.people.list.clear();
    g.vehicles.list.clear();
    g.player.m.pos = vec2(b0 as f32, gy as f32);
    g.player.facing = 1.0;
    g.update_camera(1.0);
    g.step(&Input { aim: g.player.chest() + vec2(80.0, 0.0), ..Default::default() });
    g.arsenal.loose.clear();
    g.arsenal.cones.clear();
    g.arsenal.carry.clear();
    g
}

fn idle(g: &mut Game, n: usize, aim: Vec2) {
    for _ in 0..n {
        g.step(&Input { aim: g.player.chest() + aim, ..Default::default() });
    }
}

fn spawn(g: &mut Game, role: Role, dx: f32) -> usize {
    let gy = g.world.ground_y as f32;
    let i = g.people.spawn(role, g.player.m.pos.x + dx, gy);
    g.people.list[i].facing = -1.0;
    // Stood there, for as long as it takes.
    g.people.list[i].xmin = -1e9;
    i
}

fn arm(g: &mut Game, k: ArmK) {
    g.player.held = Held::Arm { kind: k, hp: k.wear() };
    let a = g.player.chest() + vec2(80.0, 0.0);
    g.step(&Input { aim: a, ..Default::default() });
}

fn swing(g: &mut Game, at: Vec2) {
    // (A kill can slow the world for a moment.)
    while g.slowmo > 0.0 || g.player.swing_t > 0.0 {
        g.step(&Input { aim: at, ..Default::default() });
    }
    g.step(&Input { punch_p: true, aim: at, ..Default::default() });
    for _ in 0..40 {
        g.step(&Input { aim: at, ..Default::default() });
    }
}

fn throw(g: &mut Game, at: Vec2, n: usize) {
    g.step(&Input { grab_p: true, aim: at, ..Default::default() });
    for _ in 0..n {
        g.step(&Input { aim: at, ..Default::default() });
    }
}

fn wall(g: &mut Game, dx: i32, w: i32, h: i32, m: u8) -> i32 {
    let (x, gy) = (g.player.m.pos.x as i32 + dx, g.world.ground_y);
    for xx in x..x + w {
        for y in gy - h..gy {
            g.world.set(xx, y, m);
        }
    }
    x
}

// ------------------------------------------------------------- weapons

#[test]
fn an_axe_takes_off_the_limb_you_aim_at() {
    let (mut arms, mut legs) = (0, 0);
    for k in 0..6 {
        let mut g = game();
        arm(&mut g, ArmK::Axe);
        let i = spawn(&mut g, Role::Soldier, 22.0);
        idle(&mut g, 1, vec2(80.0, 0.0));
        let p = &g.people.list[i];
        let at = if k % 2 == 0 { (p.body.p[LHAND] + p.body.p[LELB]) * 0.5 } else { (p.body.p[LKNEE] + p.body.p[LFOOT]) * 0.5 };
        swing(&mut g, at);
        let p = &g.people.list[i];
        assert!(!p.headless, "the head went");
        if k % 2 == 0 { arms += p.body.cut[7..].iter().any(|c| *c) as i32 } else { legs += p.body.cut[3..7].iter().any(|c| *c) as i32 }
    }
    assert!(arms == 3 && legs == 3, "arms {} legs {}", arms, legs);
}

#[test]
fn a_thrown_axe_stays_in_them_and_comes_back_out() {
    let mut g = game();
    arm(&mut g, ArmK::Axe);
    let i = spawn(&mut g, Role::Civ, 110.0);
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.people.list[i].chest();
    throw(&mut g, at, 90);
    assert_eq!(g.player.held, Held::None);
    assert!(!g.people.list[i].alive);
    assert_eq!(g.people.list[i].how, How::Chop);
    let id = g.people.list[i].id;
    let l = g.arsenal.loose.iter().find(|l| l.kind == ArmK::Axe).expect("the axe is gone");
    assert!(matches!(l.lodged, Lodged::Body { id: q, .. } if q == id), "{:?}", l.lodged);
    // Over to the body, and pull it out of them.
    let at = l.pos;
    g.player.m.pos.x = at.x - 12.0;
    g.step(&Input { grab_p: true, aim: at, ..Default::default() });
    g.step(&Input { aim: at, ..Default::default() });
    assert!(matches!(g.player.held, Held::Arm { kind: ArmK::Axe, .. }), "{:?}", g.player.held);
}

#[test]
fn a_stool_breaks_into_a_stake_after_two_hits_and_the_stake_stays_in_somebody() {
    let mut g = game();
    arm(&mut g, ArmK::Stool);
    for _ in 0..2 {
        assert!(matches!(g.player.held, Held::Arm { kind: ArmK::Stool, .. }));
        g.people.list.clear();
        let i = spawn(&mut g, Role::Soldier, 22.0);
        idle(&mut g, 1, vec2(80.0, 0.0));
        let at = g.people.list[i].chest();
        swing(&mut g, at);
        assert!(g.people.list[i].broken != 0, "nothing broke");
    }
    assert!(matches!(g.player.held, Held::Arm { kind: ArmK::Stake, .. }), "{:?}", g.player.held);
    for _ in 0..ArmK::Stake.wear() {
        g.people.list.clear();
        let i = spawn(&mut g, Role::Civ, 20.0);
        idle(&mut g, 1, vec2(80.0, 0.0));
        let at = g.people.list[i].chest();
        swing(&mut g, at);
        let p = &g.people.list[i];
        assert!(!p.alive && p.how == How::Stab, "alive {} hp {} how {:?} held {:?}", p.alive, p.hp, p.how, g.player.held);
    }
    assert_eq!(g.player.held, Held::None);
    assert!(g.arsenal.loose.iter().any(|l| l.kind == ArmK::Stake && matches!(l.lodged, Lodged::Body { .. })));
}

#[test]
fn a_thrown_stake_pins_them_to_the_wall() {
    let mut g = game();
    wall(&mut g, 150, 14, 90, BRICK);
    arm(&mut g, ArmK::Stake);
    let i = spawn(&mut g, Role::Civ, 100.0);
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.people.list[i].chest();
    throw(&mut g, at, 180);
    let p = &g.people.list[i];
    assert_eq!(p.how, How::Impaled);
    assert!(p.pin.is_some(), "slid off");
    assert!(p.body.p[CHEST].y < g.world.ground_y as f32 - 12.0, "on the floor at {}", p.body.p[CHEST].y);
}

#[test]
fn a_broken_bottle_leaves_them_standing_and_bleeding_out() {
    let mut g = game();
    arm(&mut g, ArmK::Bottle);
    let i = spawn(&mut g, Role::Soldier, 18.0);
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.people.list[i].head();
    swing(&mut g, at);
    assert!(matches!(g.player.held, Held::Arm { kind: ArmK::Shard, .. }), "{:?}", g.player.held);
    g.people.list.clear();
    let i = spawn(&mut g, Role::Soldier, 20.0);
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.people.list[i].chest();
    swing(&mut g, at);
    let p = &g.people.list[i];
    assert!(p.alive && !p.ragdoll, "knocked down by a stab");
    assert!(p.bleed > 15.0 && p.blood < 80.0, "bleed {} blood {}", p.bleed, p.blood);
    assert!(p.hp > 75.0);
    g.player.m.pos.x -= 200.0;
    for _ in 0..60 * 24 {
        idle(&mut g, 1, vec2(-80.0, 0.0));
    }
    assert!(!g.people.list[i].alive, "blood {}", g.people.list[i].blood);
    assert_eq!(g.people.list[i].how, How::Stab);
}

#[test]
fn a_sign_clears_a_row_and_thrown_goes_through_one() {
    let mut g = game();
    arm(&mut g, ArmK::Sign);
    let row: Vec<usize> = (0..4).map(|k| spawn(&mut g, Role::Soldier, 18.0 + 11.0 * k as f32)).collect();
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.player.chest() + vec2(60.0, 0.0);
    swing(&mut g, at);
    let down = row.iter().filter(|i| g.people.list[**i].ragdoll).count();
    assert_eq!(down, 4, "only {} went down", down);
    g.people.list.clear();
    let row: Vec<usize> = (0..3).map(|k| spawn(&mut g, Role::Civ, 90.0 + 34.0 * k as f32)).collect();
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.people.list[row[0]].body.p[HEAD] + vec2(0.0, 3.0);
    let at = g.player.chest() + (at - g.player.chest()) * 1.0;
    throw(&mut g, at, 40);
    let cut = row.iter().filter(|i| g.people.list[**i].body.cut.iter().any(|c| *c)).count();
    assert!(cut >= 2, "it went through {}", cut);
}

#[test]
fn a_sledgehammer_takes_kneecaps_and_walls() {
    let mut g = game();
    arm(&mut g, ArmK::Sledge);
    let i = spawn(&mut g, Role::Soldier, 24.0);
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.people.list[i].chest();
    swing(&mut g, at);
    let p = &g.people.list[i];
    assert_eq!(p.broken & 3, 3);
    assert!(p.alive, "kneecaps don't kill");
    // The wall: a lot more of it than a post takes.
    let broke = |k: Held| {
        let mut g = game();
        wall(&mut g, 24, 20, 90, BRICK);
        g.player.held = k;
        idle(&mut g, 2, vec2(80.0, 0.0));
        let n = g.world.broken_total;
        let at = g.player.chest() + vec2(80.0, 0.0);
        swing(&mut g, at);
        g.world.broken_total - n
    };
    let (sledge, post) = (broke(Held::Arm { kind: ArmK::Sledge, hp: 9 }), broke(Held::Club { hp: 7 }));
    assert!(sledge > post * 2 && sledge > 200, "sledge {} post {}", sledge, post);
}

#[test]
fn a_hook_brings_them_to_you_without_the_gun() {
    let mut g = game();
    arm(&mut g, ArmK::Chain);
    let i = spawn(&mut g, Role::Police, 130.0);
    idle(&mut g, 1, vec2(80.0, 0.0));
    let x0 = g.people.list[i].x;
    let at = g.people.list[i].chest();
    swing(&mut g, at);
    idle(&mut g, 20, vec2(80.0, 0.0));
    let p = &g.people.list[i];
    let d = (p.body.p[CHEST].x - g.player.m.pos.x).abs();
    assert!(d < 45.0, "they're {} away (from {})", d, x0 - g.player.m.pos.x);
    assert!(p.alive && p.disarmed);
    assert!(matches!(g.player.held, Held::Arm { kind: ArmK::Chain, .. }), "the chain didn't come back");
    // At a wall it just comes back.
    assert!(g.arsenal.hook.is_none());
}

#[test]
fn a_thrown_chain_ties_them_to_the_car_and_the_car_drives_off() {
    let mut g = game();
    arm(&mut g, ArmK::Chain);
    let i = spawn(&mut g, Role::Civ, 90.0);
    let gy = g.world.ground_y as f32;
    let v = g.vehicles.spawn(VKind::Van, 1500.0 + 175.0, gy, 1.0);
    g.vehicles.list[v].vel = Vec2::ZERO;
    g.vehicles.list[v].goal = 1675.0;
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.people.list[i].chest();
    throw(&mut g, at, 20);
    assert_eq!(g.arsenal.lab.links.len(), 1, "nothing tied");
    let x0 = g.people.list[i].body.p[CHEST].x;
    g.vehicles.list[v].goal = f32::NAN;
    g.vehicles.list[v].cruise = 200.0;
    idle(&mut g, 150, vec2(80.0, 0.0));
    let x1 = g.people.list[i].body.p[CHEST].x;
    assert!(x1 > x0 + 100.0, "they were dragged {}", x1 - x0);
}

#[test]
fn a_gas_bottle_rockets_and_bursts_and_so_does_one_that_is_shot() {
    let mut g = game();
    wall(&mut g, 200, 14, 120, BRICK);
    arm(&mut g, ArmK::Gas);
    let i = spawn(&mut g, Role::Civ, 180.0);
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.player.chest() + vec2(100.0, 0.0);
    let n = g.world.broken_total;
    throw(&mut g, at, 130);
    assert!(g.world.broken_total > n + 100, "broke {}", g.world.broken_total - n);
    assert!(!g.arsenal.loose.iter().any(|l| l.kind == ArmK::Gas));
    assert!(!g.people.list[i].alive);
    // Lying about, with a round through it.
    let mut g = game();
    let at = g.player.chest() + vec2(150.0, 4.0);
    let mut l = Loose::lying(ArmK::Gas, 3, at);
    l.stand();
    g.arsenal.loose.push(l);
    g.proj.push(infringe::sim::game::Proj { pos: at - vec2(60.0, 0.0), vel: vec2(1500.0, 0.0), kind: ProjK::Shot { dmg: 20.0 }, life: 1.0 });
    idle(&mut g, 6, vec2(80.0, 0.0));
    assert!(g.arsenal.loose.is_empty(), "it didn't go");
}

#[test]
fn a_disc_cutter_goes_through_them_and_through_posts_until_it_is_dry() {
    let mut g = game();
    arm(&mut g, ArmK::Saw);
    let i = spawn(&mut g, Role::Soldier, 24.0);
    let mut t = 0;
    while !g.people.list[i].body.cut.iter().any(|c| *c) && t < 240 {
        let at = g.people.list[i].body.p[LELB];
        g.step(&Input { punch_h: true, punch_p: t == 0, aim: at, ..Default::default() });
        t += 1;
    }
    assert!(t < 240, "nothing came off in four seconds");
    assert_eq!(g.people.list[i].how, How::Saw);
    g.people.list.clear();
    for y in g.world.ground_y - 45..g.world.ground_y {
        for d in 24..26 {
            let x = g.player.m.pos.x as i32 + d;
            g.world.set(x, y, POST);
        }
    }
    for _ in 0..60 {
        let at = g.player.chest() + vec2(40.0, 0.0);
        g.step(&Input { punch_h: true, aim: at, ..Default::default() });
    }
    let y = g.player.chest().y as i32;
    assert!((-3..3).all(|d| g.world.get(g.player.m.pos.x as i32 + 24, y + d) != POST), "the post's still whole");
    for _ in 0..700 {
        let at = g.player.chest() + vec2(40.0, 0.0);
        g.step(&Input { punch_h: true, aim: at, ..Default::default() });
    }
    assert_eq!(g.player.held, Held::None, "it never ran out");
}

#[test]
fn a_thrown_cutter_runs_along_the_road_taking_legs() {
    let mut g = game();
    arm(&mut g, ArmK::Saw);
    let row: Vec<usize> = (0..3).map(|k| spawn(&mut g, Role::Civ, 90.0 + 60.0 * k as f32)).collect();
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.player.chest() + vec2(60.0, 10.0);
    throw(&mut g, at, 200);
    let n = row.iter().filter(|i| g.people.list[**i].body.cut[3..7].iter().any(|c| *c)).count();
    assert!(n >= 2, "it took {} legs", n);
}

#[test]
fn a_weapon_wears_out_in_the_hits_it_says() {
    for (k, n) in [(ArmK::Axe, ArmK::Axe.wear()), (ArmK::Sledge, ArmK::Sledge.wear()), (ArmK::Sign, ArmK::Sign.wear())] {
        let mut g = game();
        arm(&mut g, k);
        // Swinging at nothing costs nothing.
        let at = g.player.chest() + vec2(80.0, -30.0);
        swing(&mut g, at);
        assert_eq!(g.player.held, Held::Arm { kind: k, hp: n });
        for h in 0..n {
            assert!(matches!(g.player.held, Held::Arm { .. }), "{:?} gone after {}", k, h);
            g.people.list.clear();
            let i = spawn(&mut g, Role::Soldier, 24.0);
            idle(&mut g, 1, vec2(80.0, 0.0));
            let at = g.people.list[i].chest();
            swing(&mut g, at);
        }
        assert_eq!(g.player.held, Held::None, "{:?} outlasted {}", k, n);
    }
}

#[test]
fn a_person_you_aim_at_beats_the_weapon_at_your_feet() {
    let put = |g: &mut Game, dx: f32| {
        let mut l = Loose::lying(ArmK::Sledge, 9, g.player.m.pos + vec2(dx, -2.0));
        l.stand();
        g.arsenal.loose.push(l);
    };
    let grab = |g: &mut Game, at: Vec2| {
        g.step(&Input { grab_p: true, aim: at, ..Default::default() });
        g.step(&Input { aim: at, ..Default::default() });
        g.player.held
    };
    // Aimed at them.
    let mut g = game();
    put(&mut g, 8.0);
    let i = spawn(&mut g, Role::Civ, 16.0);
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.people.list[i].chest();
    assert_eq!(grab(&mut g, at), Held::Person(i));
    // Aimed at nothing much, but they're there.
    let mut g = game();
    put(&mut g, 8.0);
    let i = spawn(&mut g, Role::Civ, 16.0);
    let at = g.player.chest() + vec2(80.0, 0.0);
    assert_eq!(grab(&mut g, at), Held::Person(i));
    // Aimed at the hammer.
    let mut g = game();
    put(&mut g, 20.0);
    spawn(&mut g, Role::Civ, -14.0);
    let at = g.player.m.pos + vec2(20.0, -2.0);
    assert!(matches!(grab(&mut g, at), Held::Arm { kind: ArmK::Sledge, .. }));
    // Nobody there: whatever's at your feet.
    let mut g = game();
    put(&mut g, 8.0);
    let at = g.player.chest() + vec2(80.0, 0.0);
    assert!(matches!(grab(&mut g, at), Held::Arm { kind: ArmK::Sledge, .. }));
    // And a hard knock leaves it on the floor, not nowhere.
    g.player.iframes = 0.0;
    g.player.hurt(5.0, vec2(-600.0, -200.0));
    idle(&mut g, 3, vec2(80.0, 0.0));
    assert_eq!(g.player.held, Held::None);
    assert_eq!(g.arsenal.loose.len(), 1);
}

#[test]
fn every_town_has_weapons_in_it_where_they_would_be() {
    for d in [District::High, District::Docks, District::Civic, District::Works, District::Estate, District::Seafront, District::Moon, District::Moor, District::Motorway, District::Metro, District::Prison] {
        let mut g = Game::new(GameCfg { seed: 11, width: d.width(), district: d, hour: 14.0, disguised: true, events: false, ..Default::default() });
        g.step(&Input::default());
        let n = g.arsenal.loose.len();
        assert!((6..90).contains(&n), "{:?}: {}", d, n);
        let kinds = ArmK::RACK.iter().filter(|k| g.arsenal.loose.iter().any(|l| l.kind == **k)).count();
        assert!(kinds >= if d == District::Moon { 2 } else { 4 }, "{:?}: {} kinds", d, kinds);
        for l in g.arsenal.loose.iter() {
            assert!(!g.world.walk_blocked(l.pos.x as i32, l.pos.y as i32), "{:?} {:?} in a wall", d, l.kind);
        }
    }
}

// ------------------------------------------------------------- the sense

fn point(g: &Game, i: usize, part: Part) -> Vec2 {
    let b = &g.people.list[i].body;
    match part {
        Part::Head => b.p[HEAD],
        Part::Arm => (b.p[LHAND] + b.p[LELB]) * 0.5,
        Part::Leg => (b.p[LKNEE] + b.p[LFOOT]) * 0.5,
        Part::Gut => (b.p[CHEST] + b.p[PELVIS]) * 0.5,
    }
}

/// Hold it and draw the cursor over each of these, then let go. Returns the ticks the flurry took.
fn hunt(g: &mut Game, marks: &[(usize, Part)]) -> usize {
    let away = g.player.chest() + vec2(0.0, -160.0);
    g.step(&Input { sense_p: true, sense_h: true, aim: away, ..Default::default() });
    for (i, p) in marks {
        // Straight on to it: only what's under the cursor counts.
        let at = point(g, *i, *p);
        g.arsenal.sense.meter = 1.0;
        g.arsenal.sense.jump(at);
        g.step(&Input { sense_h: true, aim: at, ..Default::default() });
    }
    g.step(&Input { aim: away, ..Default::default() });
    let mut n = 0;
    while g.arsenal.sense.flurry.is_some() && n < 600 {
        g.step(&Input { aim: away, ..Default::default() });
        n += 1;
    }
    n
}

#[test]
fn the_sense_slows_the_world_and_runs_out_and_killing_fills_it() {
    let mut g = game();
    let i = spawn(&mut g, Role::Civ, 100.0);
    g.people.list[i].act = infringe::sim::people::Act::Flee;
    g.people.list[i].t = 30.0;
    g.people.list[i].danger = g.player.chest();
    let run = |g: &mut Game, on: bool| {
        let x = g.people.list[i].x;
        for k in 0..60 {
            g.step(&Input { sense_p: on && k == 0, sense_h: on, aim: vec2(0.0, 0.0), ..Default::default() });
        }
        (g.people.list[i].x - x).abs()
    };
    let _ = run(&mut g, false);
    let fast = run(&mut g, false);
    let slow = run(&mut g, true);
    assert!(slow < fast * 0.4, "{} against {}", slow, fast);
    let mut n = 0;
    while g.arsenal.sense.on && n < 1000 {
        g.step(&Input { sense_h: true, aim: vec2(0.0, 0.0), ..Default::default() });
        n += 1;
    }
    let secs = (n + 60) as f32 / 60.0;
    assert!((2.5..4.5).contains(&secs), "it lasted {} s", secs);
    assert!(g.arsenal.sense.meter < 0.05);
    // Dry, it won't open.
    idle(&mut g, 40, vec2(0.0, -80.0));
    g.step(&Input { sense_p: true, sense_h: true, aim: vec2(0.0, 0.0), ..Default::default() });
    assert!(!g.arsenal.sense.on);
    // A few kills and it will.
    for _ in 0..6 {
        let k = spawn(&mut g, Role::Civ, 60.0);
        let at = g.people.list[k].chest();
        g.people.hurt(k, at, vec2(300.0, 0.0), 120.0, &mut g.world, &mut Vec::new(), true);
        idle(&mut g, 30, vec2(0.0, -80.0));
    }
    assert!(g.arsenal.sense.meter > LEAST, "{}", g.arsenal.sense.meter);
    g.step(&Input { sense_p: true, sense_h: true, aim: vec2(0.0, 0.0), ..Default::default() });
    assert!(g.arsenal.sense.on);
}

#[test]
fn every_mark_is_hit_on_the_part_it_was_made_on() {
    let mut g = game();
    let v: Vec<usize> = (0..4).map(|k| spawn(&mut g, Role::Soldier, [60.0, 120.0, -80.0, 180.0][k])).collect();
    idle(&mut g, 2, vec2(80.0, 0.0));
    let parts = [Part::Head, Part::Arm, Part::Leg, Part::Gut];
    let away = g.player.chest() + vec2(0.0, -160.0);
    g.step(&Input { sense_p: true, sense_h: true, aim: away, ..Default::default() });
    for (k, i) in v.iter().enumerate() {
        // Straight on to it: only what's under the cursor counts.
        let at = point(&g, *i, parts[k]);
        g.arsenal.sense.meter = 1.0;
        g.arsenal.sense.jump(at);
        g.step(&Input { sense_h: true, aim: at, ..Default::default() });
    }
    assert_eq!(g.arsenal.sense.marks.len(), 4, "{:?}", g.arsenal.sense.marks);
    for (m, p) in g.arsenal.sense.marks.iter().zip(parts) {
        assert_eq!(m.part, p);
    }
    let mut n = 0;
    g.step(&Input { aim: away, ..Default::default() });
    while g.arsenal.sense.flurry.is_some() {
        g.step(&Input { aim: away, ..Default::default() });
        n += 1;
        assert!(n < 120, "over two seconds");
    }
    let p = |k: usize| &g.people.list[v[k]];
    assert!(p(0).headless && !p(0).alive, "the head");
    assert!(p(1).body.cut[7..].iter().any(|c| *c) && !p(1).headless, "the arm");
    assert!(p(2).body.cut[3..7].iter().any(|c| *c) && !p(2).headless, "the leg");
    assert!(p(3).hp < 20.0 && !p(3).headless, "the gut: {} hp", p(3).hp);
    assert!(p(1).how == How::Hunt);
}

#[test]
fn six_marks_take_under_two_seconds_and_there_is_no_seventh() {
    let mut g = game();
    let v: Vec<usize> = (0..8).map(|k| spawn(&mut g, Role::Civ, -160.0 + 45.0 * k as f32 + if k > 3 { 20.0 } else { 0.0 })).collect();
    idle(&mut g, 2, vec2(80.0, 0.0));
    let m: Vec<(usize, Part)> = v.iter().map(|i| (*i, Part::Head)).collect();
    let n = hunt(&mut g, &m);
    assert!(n > 40 && n < 120, "{} ticks", n);
    let heads = v.iter().filter(|i| g.people.list[**i].headless).count();
    assert_eq!(heads, MARKS);
}

#[test]
fn a_mark_behind_a_wall_is_left_and_one_behind_a_window_is_not() {
    for (m, reached) in [(BRICK, false), (GLASS, true)] {
        let mut g = game();
        // A sealed box round them.
        let gy = g.world.ground_y;
        let x = wall(&mut g, 80, 4, 110, m);
        for xx in x..x + 90 {
            for y in gy - 114..gy - 110 {
                g.world.set(xx, y, BRICK);
            }
        }
        for y in gy - 114..gy {
            for d in 0..4 {
                g.world.set(x + 90 + d, y, BRICK);
            }
        }
        let i = spawn(&mut g, Role::Civ, 130.0);
        idle(&mut g, 2, vec2(80.0, 0.0));
        let x0 = g.player.m.pos.x;
        hunt(&mut g, &[(i, Part::Head)]);
        assert_eq!(g.people.list[i].headless, reached, "through {}", if reached { "glass" } else { "brick" });
        if !reached {
            assert!((g.player.m.pos.x - x0).abs() < 4.0, "went somewhere anyway");
        } else {
            let left = (gy - 60..gy - 2).filter(|y| g.world.get(x + 1, *y) == GLASS).count();
            assert!(left < 40, "the window's still in: {}", left);
        }
    }
}

#[test]
fn mixed_marks_are_worth_more_style_than_heads() {
    let run = |parts: [Part; 4]| {
        let mut g = game();
        let v: Vec<usize> = (0..4).map(|k| spawn(&mut g, Role::Civ, 60.0 + 45.0 * k as f32)).collect();
        idle(&mut g, 2, vec2(80.0, 0.0));
        let away = g.player.chest() + vec2(0.0, -160.0);
        g.step(&Input { sense_p: true, sense_h: true, aim: away, ..Default::default() });
        for k in 0..4 {
            let at = point(&g, v[k], parts[k]);
            g.arsenal.sense.meter = 1.0;
            g.arsenal.sense.jump(at);
            g.step(&Input { sense_h: true, aim: at, ..Default::default() });
        }
        assert_eq!(g.arsenal.sense.marks.len(), 4);
        g.step(&Input { aim: away, ..Default::default() });
        while g.arsenal.sense.flurry.is_some() {
            g.step(&Input { aim: away, ..Default::default() });
        }
        g.style.total
    };
    // Heads kill four outright; the mixture kills fewer on the spot and still comes out ahead of
    // the same number of repeats.
    let (mixed, heads) = (run([Part::Head, Part::Arm, Part::Leg, Part::Gut]), run([Part::Head; 4]));
    assert!(mixed > heads, "mixed {} heads {}", mixed, heads);
}

#[test]
fn a_body_in_flight_slows_with_the_world() {
    let travel = |k: f32| {
        let mut g = game();
        let i = spawn(&mut g, Role::Civ, 60.0);
        let at = g.people.list[i].chest();
        g.people.hurt(i, at, vec2(300.0, -300.0), 10.0, &mut g.world, &mut Vec::new(), true);
        g.step(&Input::default());
        let x = g.people.list[i].body.center().x;
        g.slowmo = if k < 1.0 { 9.0 } else { 0.0 };
        g.slow_k = k;
        idle(&mut g, (12.0 / k) as usize, vec2(0.0, -80.0));
        g.people.list[i].body.center().x - x
    };
    let (full, slow) = (travel(1.0), travel(0.25));
    assert!(full > 20.0 && (slow / full - 1.0).abs() < 0.3, "same time on the clock, {} against {}", slow, full);
}

// ------------------------------------------------------------- serums and instruments

fn dosed(role: Role, s: Serum) -> (Game, usize) {
    let mut g = game();
    let i = spawn(&mut g, role, 80.0);
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.people.list[i].chest();
    g.toy(Toy::Serum(s), at, 0);
    assert_eq!(g.arsenal.lab.doses.len(), 1, "missed the vein");
    (g, i)
}

fn strike(g: &mut Game, i: usize, dmg: f32) {
    let at = g.people.list[i].chest();
    g.people.hurt(i, at, vec2(220.0, -60.0), dmg, &mut g.world, &mut Vec::new(), true);
}

#[test]
fn adrenaline_gets_up_again_until_the_head_comes_off() {
    let (mut g, i) = dosed(Role::Civ, Serum::Adrenaline);
    for _ in 0..3 {
        strike(&mut g, i, 31.0);
        strike(&mut g, i, 31.0);
        idle(&mut g, 150, vec2(0.0, -80.0));
        let p = &g.people.list[i];
        assert!(p.standing(), "stayed down: alive {} t {} v {} broken {} cut {:?} blood {} hp {}", p.alive, p.down_t, p.body.speed(), p.broken, p.body.cut, p.blood, p.hp);
    }
    let at = g.people.list[i].head();
    g.people.hurt(i, at, vec2(200.0, 0.0), 80.0, &mut g.world, &mut Vec::new(), true);
    idle(&mut g, 120, vec2(0.0, -80.0));
    assert!(!g.people.list[i].alive);
}

#[test]
fn rage_goes_for_the_nearest() {
    let (mut g, i) = dosed(Role::Civ, Serum::Rage);
    g.player.m.pos.x -= 380.0;
    let j = spawn(&mut g, Role::Civ, 380.0 + 130.0);
    idle(&mut g, 420, vec2(0.0, -80.0));
    let q = &g.people.list[j];
    assert!(q.hp < q.max_hp || !q.alive, "nobody was hurt");
    let _ = i;
}

#[test]
fn brittle_snaps_at_a_touch() {
    let (mut g, i) = dosed(Role::Soldier, Serum::Brittle);
    idle(&mut g, 60, vec2(0.0, -80.0));
    assert_eq!(g.people.list[i].broken, 0);
    g.player.m.pos.x = g.people.list[i].x - 10.0;
    idle(&mut g, 3, vec2(0.0, -80.0));
    assert_eq!(g.people.list[i].broken, 15);
}

#[test]
fn no_weight_floats_away() {
    let (mut g, i) = dosed(Role::Civ, Serum::Helium);
    let y = g.people.list[i].chest().y;
    idle(&mut g, 120, vec2(0.0, -80.0));
    assert!(g.people.list[i].body.p[CHEST].y < y - 40.0, "rose {}", y - g.people.list[i].body.p[CHEST].y);
    idle(&mut g, 900, vec2(0.0, -80.0));
    assert!(!g.people.list[i].alive, "still up there");
}

#[test]
fn volatile_bursts_when_hurt() {
    let (mut g, i) = dosed(Role::Soldier, Serum::Volatile);
    let j = spawn(&mut g, Role::Civ, 96.0);
    idle(&mut g, 30, vec2(0.0, -80.0));
    assert!(g.people.list[i].alive);
    strike(&mut g, i, 5.0);
    idle(&mut g, 5, vec2(0.0, -80.0));
    assert!(!g.people.list[i].alive && !g.people.list[j].alive);
}

#[test]
fn numb_walks_on_without_a_head_an_arm_and_a_leg() {
    let (mut g, i) = dosed(Role::Civ, Serum::Numb);
    for b in [9usize, 5, 0] {
        g.people.list[i].body.sever(b);
    }
    g.people.list[i].headless = true;
    strike(&mut g, i, 60.0);
    idle(&mut g, 260, vec2(0.0, -80.0));
    let p = &g.people.list[i];
    assert!(p.alive && p.standing(), "alive {} down {}", p.alive, p.ragdoll);
}

#[test]
fn a_rope_from_a_person_to_a_car_drags_them_and_a_weld_holds_two_people_together() {
    let mut g = game();
    let i = spawn(&mut g, Role::Civ, 60.0);
    let gy = g.world.ground_y as f32;
    let v = g.vehicles.spawn(VKind::Car, 1640.0, gy, 1.0);
    g.vehicles.list[v].vel = Vec2::ZERO;
    g.vehicles.list[v].goal = 1640.0;
    idle(&mut g, 1, vec2(80.0, 0.0));
    let (a, b) = (g.people.list[i].chest(), g.vehicles.list[v].center());
    g.toy(Toy::Rope, a, 0);
    assert_eq!(g.toy(Toy::Rope, b, 0), "tied");
    g.vehicles.list[v].goal = f32::NAN;
    g.vehicles.list[v].cruise = 220.0;
    let x = g.people.list[i].x;
    idle(&mut g, 140, vec2(0.0, -80.0));
    assert!(g.people.list[i].body.p[CHEST].x > x + 90.0);

    let mut g = game();
    let (i, j) = (spawn(&mut g, Role::Civ, 60.0), spawn(&mut g, Role::Civ, 110.0));
    idle(&mut g, 1, vec2(80.0, 0.0));
    let (a, b) = (g.people.list[i].chest(), g.people.list[j].chest());
    g.toy(Toy::Weld, a, 0);
    g.toy(Toy::Weld, b, 0);
    idle(&mut g, 90, vec2(0.0, -80.0));
    let l = g.arsenal.lab.links[0];
    let d = (g.end_pos(l.a).unwrap() - g.end_pos(l.b).unwrap()).length();
    assert!(d < 9.0, "{} apart", d);
}

#[test]
fn a_car_tied_to_a_post_stops_short() {
    let mut g = game();
    let gy = g.world.ground_y;
    for y in gy - 40..gy {
        g.world.set(1560, y, POST);
        g.world.set(1561, y, POST);
    }
    let v = g.vehicles.spawn(VKind::Car, 1620.0, gy as f32, 1.0);
    g.vehicles.list[v].vel = Vec2::ZERO;
    g.vehicles.list[v].goal = 1620.0;
    idle(&mut g, 1, vec2(80.0, 0.0));
    let at = g.vehicles.list[v].center();
    g.toy(Toy::Rope, at, 0);
    g.toy(Toy::Rope, vec2(1560.0, gy as f32 - 20.0), 0);
    g.vehicles.list[v].goal = f32::NAN;
    g.vehicles.list[v].cruise = 240.0;
    let mut stopped = false;
    for _ in 0..200 {
        idle(&mut g, 1, vec2(0.0, -80.0));
        stopped |= matches!(g.vehicles.list[v].state, VState::Loose | VState::Wreck);
    }
    assert!(stopped, "it drove off with the rope");
}

#[test]
fn a_current_runs_through_water_to_whoever_stands_in_it() {
    let mut g = game();
    let gy = g.world.ground_y;
    // A trough.
    for x in 1560..1660 {
        for y in gy..gy + 3 {
            g.world.set(x, y, WATER);
        }
        g.world.set(x, gy + 3, STEEL);
    }
    let i = spawn(&mut g, Role::Civ, 130.0);
    let j = spawn(&mut g, Role::Civ, 260.0);
    idle(&mut g, 20, vec2(0.0, -80.0));
    assert_eq!(g.toy(Toy::Current, vec2(1570.0, gy as f32 + 1.0), 0), "live");
    idle(&mut g, 200, vec2(0.0, -80.0));
    assert!(!g.people.list[i].alive, "hp {}", g.people.list[i].hp);
    assert!(g.people.list[j].alive && !g.people.list[j].ragdoll);
    assert_eq!(g.toy(Toy::Current, vec2(1500.0, gy as f32 - 200.0), 0), "needs metal, or something wet");
}

#[test]
fn stopped_time_holds_everyone_but_you_and_lets_the_blow_land_after() {
    let mut g = game();
    let i = spawn(&mut g, Role::Civ, 22.0);
    g.people.list[i].act = infringe::sim::people::Act::Flee;
    g.people.list[i].t = 9.0;
    g.toy(Toy::Freeze, Vec2::ZERO, 0);
    let x = g.people.list[i].x;
    let at = g.people.list[i].chest();
    for k in 0..60 {
        g.step(&Input { punch_p: k == 5 || k == 14 || k == 24, aim: at, ..Default::default() });
    }
    assert_eq!(g.people.list[i].x, x);
    let c = g.people.list[i].body.center();
    assert!(g.people.list[i].ragdoll, "the punch did nothing");
    // You can still put things down.
    let n = g.people.list.len();
    g.toy(Toy::Crowd, at + vec2(200.0, 0.0), 0);
    assert_eq!(g.people.list.len(), n + 10);
    g.toy(Toy::Freeze, Vec2::ZERO, 0);
    idle(&mut g, 30, vec2(80.0, 0.0));
    assert!((g.people.list[i].body.center() - c).length() > 15.0, "and it never landed");
}

#[test]
fn the_rack_has_one_of_each_and_the_mop_leaves_no_blood() {
    let mut g = game();
    let at = g.player.chest() + vec2(90.0, 0.0);
    g.toy(Toy::Rack, at, 0);
    for k in ArmK::RACK {
        assert_eq!(g.arsenal.loose.iter().filter(|l| l.kind == k).count(), 1);
    }
    for k in 0..5 {
        let i = spawn(&mut g, Role::Civ, 60.0 + 14.0 * k as f32);
        strike(&mut g, i, 300.0);
    }
    idle(&mut g, 90, vec2(80.0, 0.0));
    assert!(g.world.stain.iter().any(|s| *s > 0));
    g.toy(Toy::Clean, at, 0);
    assert!(g.world.stain.iter().all(|s| *s == 0) && g.world.mat.iter().all(|m| *m != BLOOD && *m != GORE));
    assert!(g.people.list.iter().all(|p| p.gone || p.alive));
    let kills = g.stats.civ_kills;
    idle(&mut g, 5, vec2(80.0, 0.0));
    assert_eq!(g.stats.civ_kills, kills, "the mop counted them twice");
}

#[test]
fn every_toy_is_on_exactly_one_shelf_and_does_something() {
    let mut seen = Vec::new();
    for t in Toy::ALL {
        assert!(!seen.contains(&t), "{:?} twice", t);
        seen.push(t);
        assert!(!t.name().is_empty() && !t.hint().is_empty());
        let mut g = game();
        g.sandbox = Some(vec![]);
        let at = g.player.chest() + vec2(60.0, 0.0);
        assert!(!g.toy(t, at, 0).is_empty());
        idle(&mut g, 20, vec2(80.0, 0.0));
    }
}
