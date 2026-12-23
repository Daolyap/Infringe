//! Vehicles: dents, parts, the people in them, pile-ups, and you at the wheel.

use infringe::sim::game::{Game, GameCfg};
use infringe::sim::gen::District;
use infringe::sim::mat::{AIR, STONE};
use infringe::sim::people::How;
use infringe::sim::player::{Held, Input};
use infringe::sim::vehicles::{VKind, VState, Vehicle};
use infringe::sim::wrecks::*;
use macroquad::math::{vec2, Vec2};

fn game(disguised: bool) -> Game {
    let mut g = Game::new(GameCfg { seed: 3, width: 7680, district: District::High, hour: 14.0, disguised, events: false, tips: !0, ..Default::default() });
    // An empty road: the buildings stay, their people and the parked cars go.
    g.vehicles.list.clear();
    g.people.list.clear();
    g.player.m.pos = vec2(1200.0, g.ground());
    for _ in 0..30 {
        g.step(&idle(&g));
    }
    g
}

fn idle(g: &Game) -> Input {
    Input { aim: g.player.chest() + vec2(50.0, 0.0), ..Default::default() }
}

fn parked(g: &mut Game, kind: VKind, x: f32) -> usize {
    let y = g.ground();
    let i = g.vehicles.spawn(kind, x, y, 1.0);
    g.vehicles.list[i].park();
    i
}

/// Clear a stretch of the town above the road.
fn open_air(g: &mut Game, x0: i32, x1: i32) {
    for x in x0..x1 {
        for y in 0..g.world.ground_y {
            g.world.set(x, y, AIR);
        }
    }
}

/// How far the metal has moved near one end of the body.
fn end_give(v: &Vehicle, side: f32) -> f32 {
    [0.2, 0.5, 0.8].iter().map(|y| v.give(vec2(side * v.w * 0.46, y * v.h)).length()).sum::<f32>() / 3.0
}

#[test]
fn a_hit_dents_where_it_lands_and_a_harder_one_dents_more() {
    let mut g = game(false);
    let worst = |g: &mut Game, kind: VKind, speed: f32, nose: bool| -> (f32, f32) {
        let i = parked(g, kind, 2000.0);
        let v = &mut g.vehicles.list[i];
        let side = if nose { 1.0 } else { -1.0 };
        let (x, y, h) = (v.pos.x + side * v.w * 0.5, v.pos.y, v.h);
        v.wrap(x, y - h, y, vec2(-side, 0.0), speed);
        (end_give(v, 1.0), end_give(v, -1.0))
    };
    let (nose, tail) = worst(&mut g, VKind::Car, 300.0, true);
    assert!(nose > 3.0 && nose > tail * 4.0, "hit on the nose: nose {} tail {}", nose, tail);
    let (nose, tail) = worst(&mut g, VKind::Car, 300.0, false);
    assert!(tail > 3.0 && tail > nose * 4.0, "hit on the tail: nose {} tail {}", nose, tail);
    let soft = worst(&mut g, VKind::Car, 180.0, true).0;
    let hard = worst(&mut g, VKind::Car, 500.0, true).0;
    assert!(hard > soft * 1.8, "180 bent it {}, 500 bent it {}", soft, hard);
    let truck = worst(&mut g, VKind::Truck, 500.0, true).0;
    assert!(truck < hard * 0.5, "a truck gave {} to a car's {}", truck, hard);
}

#[test]
fn a_punch_and_a_dive_leave_their_own_marks() {
    let mut g = game(false);
    let at = g.player.m.pos.x + 42.0;
    let i = parked(&mut g, VKind::Car, at);
    for t in 0..12 {
        let aim = g.vehicles.list[i].center();
        g.step(&Input { punch_p: t == 2, aim, ..Default::default() });
        // Before it goes anywhere and gets bent some more.
        if g.vehicles.list[i].dmg.shape.worst > 0.0 {
            break;
        }
    }
    let v = &g.vehicles.list[i];
    assert!(end_give(v, -1.0) > 0.8 && end_give(v, -1.0) > end_give(v, 1.0), "the punch: near end {} far end {}", end_give(v, -1.0), end_give(v, 1.0));
    let i = parked(&mut g, VKind::Car, 2400.0);
    let v = &mut g.vehicles.list[i];
    v.flatten(v.pos.x, 12.0);
    let roof = v.bent(vec2(0.0, v.h)).y;
    assert!(roof < v.h * 0.72, "the roof is still at {} of {}", roof, v.h);
}

/// The lattice never folds through itself, whatever it's put through.
#[test]
fn a_car_beaten_from_every_side_stays_in_one_piece() {
    let mut g = game(false);
    let i = parked(&mut g, VKind::Car, 2000.0);
    let v = &mut g.vehicles.list[i];
    let mut rng = infringe::rng::Rng::new(4);
    for _ in 0..200 {
        let a = Vec2::from_angle(rng.f() * 6.28);
        let at = v.center() + vec2(a.x * v.w * 0.5, a.y * v.h * 0.5);
        v.crumple(&[at], -a, rng.f() * 20.0);
        for j in 0..NY {
            for k in 1..NX {
                let x = |k: usize| k as f32 / (NX - 1) as f32 * v.w + v.dmg.shape.d[j * NX + k].x;
                assert!(x(k) > x(k - 1), "folded through itself");
            }
        }
        assert!(v.dmg.shape.d.iter().all(|d| d.is_finite()));
    }
}

#[test]
fn parts_come_off_and_come_to_rest() {
    let mut g = game(false);
    open_air(&mut g, 1700, 2600);
    let i = parked(&mut g, VKind::Car, 2000.0);
    let v = &mut g.vehicles.list[i];
    let (x, y, h) = (v.pos.x + v.w * 0.5, v.pos.y, v.h);
    v.wrap(x, y - h, y, vec2(-1.0, 0.0), 520.0);
    g.player.m.pos.x = 1900.0;
    g.step(&idle(&g));
    let off = g.vehicles.list[i].dmg.off;
    assert!(off & BONNET != 0 && off & BUMPER_F != 0 && off & WHEEL_F != 0 && off & SCREEN != 0, "only lost {:b}", off);
    assert_eq!(off & BUMPER_R, 0, "the back bumper came off a car hit on the nose");
    assert!(g.wrecks.parts.len() >= 3, "{} parts", g.wrecks.parts.len());
    let wheel = g.wrecks.parts.iter().position(|p| p.wheel()).unwrap();
    let x0 = g.wrecks.parts[wheel].pos.x;
    g.wrecks.parts[wheel].vel.x = 300.0;
    let mut far = 0.0f32;
    for _ in 0..900 {
        g.step(&idle(&g));
        far = far.max((g.wrecks.parts[wheel].pos.x - x0).abs());
    }
    assert!(far > 150.0, "the wheel only rolled {}", far);
    assert!(g.wrecks.parts.iter().all(|p| p.asleep()), "still moving after 15 s");
    // Whatever happens, there's a cap on them.
    for k in 0..30 {
        let i = parked(&mut g, VKind::Car, 1800.0 + k as f32 * 20.0);
        let v = &mut g.vehicles.list[i];
        for s in [-1.0, 1.0] {
            v.wrap(v.pos.x + s * v.w * 0.5, v.pos.y - v.h, v.pos.y, vec2(-s, 0.0), 700.0);
        }
    }
    g.step(&idle(&g));
    assert!(g.wrecks.parts.len() <= MAX_PARTS);
}

/// Two cars meet head on, each at `speed`; how many went through the glass.
fn thrown_at(speed: f32) -> usize {
    let mut g = game(false);
    open_air(&mut g, 1500, 2900);
    g.player.m.pos.x = 1700.0;
    for (x, f) in [(2000.0, 1.0), (2110.0, -1.0)] {
        let y = g.ground();
        let i = g.vehicles.spawn(VKind::Car, x, y, f);
        let v = &mut g.vehicles.list[i];
        v.vel.x = f * speed;
        v.cruise = speed;
        v.dmg.crashed = true;
        v.dmg.coast = true;
    }
    for _ in 0..40 {
        g.step(&idle(&g));
    }
    assert!(g.wrecks.crashes > 0, "they never met at {}", speed);
    g.people.list.iter().filter(|p| p.how == How::Seatbelt).count()
}

#[test]
fn the_driver_goes_through_the_glass_above_a_speed_and_not_below_it() {
    assert_eq!(thrown_at(EJECT_V * 0.7), 0, "thrown out by a bump");
    assert!(thrown_at(EJECT_V * 1.3) >= 2, "both drivers should be in the road");
}

#[test]
fn after_a_bump_they_climb_out() {
    let mut g = game(false);
    open_air(&mut g, 1500, 2900);
    g.player.m.pos.x = 1700.0;
    let y = g.ground();
    let i = g.vehicles.spawn(VKind::Car, 2000.0, y, 1.0);
    let b = parked(&mut g, VKind::Car, 2110.0);
    g.vehicles.list[b].dmg.parked = false;
    let v = &mut g.vehicles.list[i];
    v.vel.x = 170.0;
    v.dmg.crashed = true;
    v.dmg.coast = true;
    let crew = g.vehicles.list[i].dmg.crew as usize;
    for _ in 0..240 {
        g.step(&idle(&g));
    }
    assert_eq!(g.vehicles.list[i].dmg.crew, 0, "still sat in it");
    assert_eq!(g.people.list.iter().filter(|p| p.alive).count(), crew);
    assert!(g.people.list.iter().all(|p| p.x > 1900.0 && p.x < 2300.0));
}

#[test]
fn a_pile_up_chains() {
    let mut g = game(false);
    let y = g.ground();
    let b = parked(&mut g, VKind::Van, 3000.0);
    g.vehicles.list[b].dmg.parked = false;
    g.vehicles.list[b].dmg.crashed = true;
    g.player.m.pos.x = 2700.0;
    g.cam.x = 2700.0;
    for k in 0..10 {
        let i = g.vehicles.spawn(VKind::Car, 2880.0 - 80.0 * k as f32, y, 1.0);
        g.vehicles.list[i].vel.x = 280.0;
        g.vehicles.list[i].cruise = 280.0;
    }
    for _ in 0..240 {
        g.step(&idle(&g));
    }
    let hit = g.vehicles.list.iter().filter(|v| v.dmg.crashed && v.dmg.shape.worst > 0.5).count();
    assert!(hit >= 5, "only {} cars were in it", hit);
}

#[test]
fn ordinary_traffic_stops_for_a_wreck_more_often_than_not() {
    let mut stopped = 0;
    for k in 0..12 {
        let mut g = game(false);
        let y = g.ground();
        let b = parked(&mut g, VKind::Car, 3000.0);
        g.vehicles.list[b].dmg.parked = false;
        g.vehicles.list[b].dmg.crashed = true;
        g.player.m.pos.x = 3300.0;
        g.cam.x = 3000.0;
        for _ in 0..k {
            // A different driver each time.
            let i = g.vehicles.spawn(VKind::Car, 100.0, y, 1.0);
            g.vehicles.list[i].gone = true;
        }
        let i = g.vehicles.spawn(VKind::Car, 2500.0, y, 1.0);
        g.vehicles.list[i].vel.x = 180.0;
        g.vehicles.list[i].cruise = 180.0;
        for _ in 0..300 {
            g.step(&idle(&g));
        }
        stopped += (g.vehicles.list[i].dmg.shape.worst < 0.3) as u32;
    }
    assert!((6..12).contains(&stopped), "{} of 12 stopped in time", stopped);
}

#[test]
fn you_can_take_a_car_drive_it_and_get_out() {
    let mut g = game(true);
    let x0 = g.player.m.pos.x;
    let i = parked(&mut g, VKind::Car, x0 + 14.0);
    g.step(&Input { use_p: true, ..idle(&g) });
    assert_eq!(g.driving(), Some(i));
    assert_eq!(g.vehicles.list[i].state, VState::Driven);
    for _ in 0..180 {
        g.step(&Input { right: true, ..idle(&g) });
    }
    let v = &g.vehicles.list[i];
    assert!(v.pos.x > x0 + 700.0, "three seconds took it {}", v.pos.x - x0);
    assert!((g.player.m.pos.x - v.pos.x).abs() < 4.0, "you're not in it");
    assert!((v.pos.y - g.ground()).abs() < 2.0, "off the road at {}", v.pos.y);
    assert!(g.world.broken_total == 0, "driving down the street broke {} cells", g.world.broken_total);
    for _ in 0..60 {
        g.step(&Input { down: true, ..idle(&g) });
    }
    assert!(g.vehicles.list[i].vel.x.abs() < 5.0, "the brakes don't work");
    g.step(&Input { use_p: true, ..idle(&g) });
    assert_eq!(g.driving(), None);
    let x1 = g.player.m.pos.x;
    for _ in 0..60 {
        g.step(&Input { left: true, ..idle(&g) });
    }
    assert!(g.player.m.pos.x < x1 - 60.0, "stuck where you got out");
    assert!(g.player.disguised && g.player.held == Held::None);
}

#[test]
fn a_disguise_is_needed_and_the_driver_is_thrown_out() {
    let mut g = game(false);
    let at = g.player.m.pos.x + 14.0;
    parked(&mut g, VKind::Car, at);
    g.step(&Input { use_p: true, ..idle(&g) });
    assert_eq!(g.driving(), None, "the monster doesn't drive");
    let mut g = game(true);
    let y = g.ground();
    let i = g.vehicles.spawn(VKind::Van, g.player.m.pos.x + 14.0, y, 1.0);
    g.vehicles.list[i].vel.x = 0.0;
    g.step(&Input { use_p: true, ..idle(&g) });
    assert_eq!(g.driving(), Some(i));
    assert_eq!(g.people.list.len(), 1, "the driver's gone somewhere");
    assert!(g.people.list[0].alive && g.people.list[0].ragdoll);
}

#[test]
fn foot_down_goes_through_the_buildings_and_the_car_pays() {
    let mut g = game(true);
    let b = g.world.buildings.iter().filter(|b| b.x0 > 1500).min_by_key(|b| b.x0).unwrap();
    let x = b.x0 as f32 - 220.0;
    g.player.m.pos.x = x;
    let i = parked(&mut g, VKind::Car, x + 10.0);
    g.step(&Input { use_p: true, ..idle(&g) });
    let hp = g.vehicles.list[i].hp;
    for _ in 0..120 {
        g.step(&Input { right: true, dash_h: true, ..idle(&g) });
    }
    assert!(g.world.broken_total > 80, "broke {}", g.world.broken_total);
    let v = &g.vehicles.list[i];
    assert!(v.hp < hp - 8.0 && v.dmg.shape.worst > 1.0, "not a mark on it: hp {} dent {}", v.hp, v.dmg.shape.worst);
}

#[test]
fn running_someone_over_in_front_of_people_gets_you_described() {
    let mut g = game(true);
    let x = g.player.m.pos.x;
    parked(&mut g, VKind::Car, x + 10.0);
    g.step(&Input { use_p: true, ..idle(&g) });
    use infringe::sim::people::{Act, Role};
    let y = g.ground();
    let victim = g.people.spawn(Role::Civ, x + 260.0, y);
    for k in 0..4 {
        let w = g.people.spawn(Role::Civ, x + 340.0 + 14.0 * k as f32, y);
        g.people.list[w].act = Act::Film;
        g.people.list[w].t = 20.0;
    }
    for _ in 0..90 {
        g.step(&Input { right: true, ..idle(&g) });
    }
    let p = &g.people.list[victim];
    assert!(p.ragdoll || !p.alive, "drove straight through them");
    assert!(g.heat.wanted == Some(g.player.coat) && g.exposed_t > 0.0, "nobody noticed");
    assert!(g.player.disguised, "you still look like a person");
}

#[test]
fn dropping_the_disguise_takes_the_roof_off() {
    let mut g = game(true);
    let at = g.player.m.pos.x + 10.0;
    let i = parked(&mut g, VKind::Car, at);
    g.step(&Input { use_p: true, ..idle(&g) });
    for _ in 0..60 {
        g.step(&Input { right: true, ..idle(&g) });
    }
    g.step(&Input { disguise_p: true, ..idle(&g) });
    for _ in 0..4 {
        g.step(&idle(&g));
    }
    assert_eq!(g.driving(), None);
    assert!(!g.player.disguised && g.player.m.vel.y < 0.0);
    assert!(g.vehicles.list[i].dmg.off & GLASSES == GLASSES);
}

#[test]
fn a_shed_wheel_slows_it_and_both_stop_it() {
    let far = |off: u16| -> f32 {
        let mut g = game(true);
        let x = g.player.m.pos.x;
        let i = parked(&mut g, VKind::Car, x + 10.0);
        g.step(&Input { use_p: true, ..idle(&g) });
        g.vehicles.list[i].dmg.off |= off;
        for _ in 0..150 {
            g.step(&Input { right: true, ..idle(&g) });
        }
        g.vehicles.list[i].pos.x - x
    };
    let (whole, one, none) = (far(0), far(WHEEL_F), far(WHEEL_F | WHEEL_R));
    assert!(one < whole * 0.7 && one > 60.0, "whole {} one wheel off {}", whole, one);
    assert!(none < 60.0, "drove {} with no wheels", none);
}

#[test]
fn rubble_throws_a_car_into_the_air_and_it_lands() {
    let mut g = game(true);
    open_air(&mut g, 1100, 2700);
    let gy = g.world.ground_y;
    // A ramp of brick, thirty cells high.
    for x in 0..90 {
        for y in 0..x / 3 {
            g.world.set(1600 + x, gy - 1 - y, STONE);
        }
    }
    let at = g.player.m.pos.x + 10.0;
    let i = parked(&mut g, VKind::Car, at);
    g.step(&Input { use_p: true, ..idle(&g) });
    let mut top = 0.0f32;
    for _ in 0..200 {
        g.step(&Input { right: true, ..idle(&g) });
        let v = &g.vehicles.list[i];
        if v.pos.x > 1720.0 {
            top = top.max(g.ground() - v.pos.y);
        }
    }
    let v = &g.vehicles.list[i];
    assert!(top > 30.0, "never left the ground: {}", top);
    assert!(v.pos.x > 1900.0 && (v.pos.y - g.ground()).abs() < 3.0, "at {:?}", v.pos);
}

/// A dozen cars at once, stepped for five seconds: the whole step stays well inside a frame.
#[test]
fn a_dozen_cars_stay_in_budget() {
    let mut g = game(false);
    g.player.m.pos.x = 2600.0;
    infringe::shots::pile_up(&mut g, 2660.0, 12);
    let mut ms: Vec<f64> = Vec::new();
    for _ in 0..300 {
        let i = idle(&g);
        let t = std::time::Instant::now();
        g.step(&i);
        ms.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    ms.sort_by(f64::total_cmp);
    let avg = ms.iter().sum::<f64>() / ms.len() as f64;
    assert!(avg < 4.0, "average {:.2} ms, p99 {:.2}", avg, ms[296]);
}

/// A joyrider with no plan, wanted, in three towns: nothing panics, nobody ends up in two places,
/// and every number stays a number.
#[test]
fn a_joyrider_breaks_nothing_in_the_works() {
    let mut drove = 0;
    for (seed, d) in [(1, District::High), (2, District::Docks), (3, District::Seafront)] {
        let mut g = Game::new(GameCfg { seed, width: d.width(), district: d, hour: 14.0, disguised: true, events: true, tips: !0, ..Default::default() });
        let mut rng = infringe::rng::Rng::new(seed);
        let (mut way, mut ram, mut stop) = (true, false, false);
        let mut afoot = 0;
        for t in 0..2400 {
            if t % 90 == 0 {
                (way, ram, stop) = (rng.chance(0.7), rng.chance(0.5), rng.chance(0.15));
            }
            if t == 1500 {
                let c = g.player.chest();
                g.heat.add(200.0, c);
            }
            // On foot too long: somebody's left one beside you, so the driving gets its turn
            // whatever the traffic's doing.
            afoot = if g.driving().is_some() { 0 } else { afoot + 1 };
            if afoot >= 90 && g.player.m.on_ground && g.near_car().is_none() {
                let at = g.player.m.pos;
                let i = g.vehicles.spawn(VKind::Car, at.x + 12.0, at.y, 1.0);
                g.vehicles.list[i].park();
                afoot = 0;
            }
            let near = g.near_car().is_some();
            let out = g.driving().is_some() && rng.chance(0.004);
            let burst = rng.chance(0.001);
            let i = Input { right: way, left: !way, down: stop, dash_h: ram && g.driving().is_some(), use_p: near || out, disguise_p: burst || !g.player.disguised && t % 40 == 0, ..idle(&g) };
            g.player.hp = g.player.max_hp;
            g.step(&i);
            drove += g.driving().is_some() as u32;
            if let Some(v) = g.driving() {
                assert_eq!(g.vehicles.list[v].state, VState::Driven);
            } else {
                assert!(g.vehicles.list.iter().all(|v| v.state != VState::Driven), "a car's driving itself at {}", t);
            }
            assert!(g.vehicles.list.iter().all(|v| v.pos.is_finite() && v.vel.is_finite() && v.dmg.shape.worst.is_finite()));
            assert!(g.wrecks.parts.len() <= MAX_PARTS && g.wrecks.parts.iter().all(|p| p.pos.is_finite()));
        }
    }
    assert!(drove > 1200, "hardly drove: {} ticks", drove);
}

/// The motorway: the deck drives like a road, so does the street among its piers, and a pile-up
/// up there stays up there.
#[test]
fn the_deck_drives_like_a_road_and_so_does_the_street_under_it() {
    for deck in [true, false] {
        let mut g = Game::new(GameCfg { seed: 3, width: District::Motorway.width(), district: District::Motorway, hour: 14.0, disguised: true, events: false, tips: !0, ..Default::default() });
        g.vehicles.list.clear();
        g.people.list.clear();
        // A long stretch with a deck over it.
        let x = (1000..6000).step_by(50).map(|x| x as f32).find(|&x| (0..32).all(|k| g.world.land_at(x + 50.0 * k as f32) - g.world.road_at(x + 50.0 * k as f32) > 80.0)).expect("no deck");
        let y = |g: &Game, x: f32| if deck { g.world.road_at(x) } else { g.world.land_at(x) };
        g.player.m.pos = vec2(x, y(&g, x));
        g.step(&idle(&g));
        let i = g.vehicles.spawn(VKind::Car, x + 10.0, y(&g, x), 1.0);
        g.vehicles.list[i].park();
        g.step(&Input { use_p: true, ..idle(&g) });
        assert_eq!(g.driving(), Some(i), "deck {}", deck);
        let mut off = 0.0f32;
        for _ in 0..200 {
            g.step(&Input { right: true, ..idle(&g) });
            let v = &g.vehicles.list[i];
            off = off.max((v.pos.y - y(&g, v.pos.x)).abs());
        }
        let v = &g.vehicles.list[i];
        assert!(v.pos.x > x + 900.0, "deck {}: only got {}", deck, v.pos.x - x);
        assert!(off < 5.0, "deck {}: {} off the road", deck, off);
        assert!(v.hp > v.dmg.max_hp * 0.95, "deck {}: hit something", deck);
    }
    let mut g = Game::new(GameCfg { seed: 3, width: District::Motorway.width(), district: District::Motorway, hour: 14.0, disguised: false, events: false, tips: !0, ..Default::default() });
    let x = (2200..6000).step_by(50).map(|x| x as f32).find(|&x| (0..36).all(|k| g.world.land_at(x - 50.0 * k as f32) - g.world.road_at(x - 50.0 * k as f32) > 80.0)).expect("no deck");
    g.player.m.pos = vec2(x - 100.0, g.world.road_at(x - 100.0));
    g.cam = g.player.m.pos;
    infringe::shots::pile_up(&mut g, x - 300.0, 8);
    for _ in 0..90 {
        g.step(&idle(&g));
    }
    let up = g.vehicles.list.iter().filter(|v| v.dmg.crashed && v.pos.y < g.world.road_at(v.pos.x) + 12.0).count();
    assert!(g.wrecks.crashes >= 4 && up >= 4, "{} crashes, {} still up there", g.wrecks.crashes, up);
}
