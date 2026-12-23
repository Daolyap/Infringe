//! Peyle Moor and the Peyle Orbital, headless.

use infringe::sim::game::{End, Game, GameCfg};
use infringe::sim::gen::District;
use infringe::sim::mat::*;
use infringe::sim::people::{Act, Role};
use infringe::sim::player::Input;
use infringe::sim::vehicles::{VKind, VState};
use macroquad::math::{vec2, Vec2};

const BOTH: [District; 2] = [District::Moor, District::Motorway];

fn game(d: District, seed: u64, events: bool) -> Game {
    Game::new(GameCfg { seed, width: d.width(), district: d, hour: 14.0, disguised: false, events, tips: !0, ..Default::default() })
}

fn idle(g: &Game) -> Input {
    Input { aim: g.player.chest() + vec2(60.0, 0.0), ..Default::default() }
}

/// Nobody but you.
fn empty(d: District, seed: u64) -> Game {
    let mut g = game(d, seed, false);
    g.people.list.clear();
    g.vehicles.list.clear();
    g
}

#[test]
fn both_maps_build_for_many_seeds_and_stand_on_their_own_ground() {
    for d in BOTH {
        for seed in 1..14 {
            let mut g = game(d, seed, false);
            assert!(g.landmarks.len() >= 4, "{:?} {}: only {} landmarks", d, seed, g.landmarks.len());
            assert!(g.world.buildings.len() >= 5, "{:?} {}: {} buildings", d, seed, g.world.buildings.len());
            assert!(g.people.list.len() >= 20 && g.people.list.len() < 160, "{:?} {}: {} people", d, seed, g.people.list.len());
            // Nothing's born falling, buried or in mid-air.
            for _ in 0..90 {
                let i = idle(&g);
                g.step(&i);
            }
            assert!(g.world.pieces.is_empty(), "{:?} {}: something fell down by itself", d, seed);
            let down: Vec<(f32, f32)> = g.people.list.iter().filter(|p| p.ragdoll && (p.x - g.cam.x).abs() < 900.0).map(|p| (p.x, p.y)).collect();
            assert!(down.is_empty(), "{:?} {}: people fell over on the spot at {:?}", d, seed, down);
            assert!((g.player.m.pos.y - g.world.land_at(g.player.m.pos.x)).abs() < 4.0, "{:?} {}: you're not on the ground", d, seed);
            // Every road cell is there to drive on.
            for x in (40..g.world.w - 40).step_by(9) {
                let y = g.world.road_at(x as f32) as i32;
                assert!((0..3).any(|k| g.world.walk_blocked(x, y + k)), "{:?} {}: no road at {}", d, seed, x);
            }
        }
        // Even on a short map.
        let g = Game::new(GameCfg { seed: 4, width: 3000, district: d, ..Default::default() });
        assert!(!g.landmarks.is_empty());
    }
}

#[test]
fn two_visits_differ() {
    for d in BOTH {
        let marks = |seed| {
            let g = game(d, seed, false);
            let mut m = g.landmarks.clone();
            m.sort_by(|a, b| a.0.total_cmp(&b.0));
            m.into_iter().map(|m| m.1).collect::<Vec<_>>()
        };
        let all: std::collections::HashSet<Vec<String>> = (1..9).map(marks).collect();
        assert!(all.len() >= 3, "{:?}: only {} layouts in 8 seeds", d, all.len());
    }
}

#[test]
fn you_can_walk_from_end_to_end() {
    for d in BOTH {
        for seed in [3, 8, 15] {
            let mut g = empty(d, seed);
            let goal = g.world.w as f32 - 120.0;
            let (mut best, mut stuck) = (g.player.m.pos.x, 0);
            let mut air = 0;
            let mut road_x = Vec2::ZERO;
            for t in 0..60 * 150 {
                let mut i = idle(&g);
                i.right = true;
                g.player.hp = g.player.max_hp;
                g.player.biomass = 90.0;
                g.step(&i);
                let p = g.player.m.pos;
                if (p.y - g.world.road_at(p.x)).abs() < 3.0 { road_x = p; }
                if !g.player.m.on_ground {
                    air += 1;
                }
                if p.x > best + 2.0 {
                    best = p.x;
                    stuck = 0;
                } else {
                    stuck += 1;
                }
                assert!(stuck < 120, "{:?} {}: stuck at {:?} (tick {}, last on the road at {:?}), ahead {:?}", d, seed, p, t, road_x, (p.y as i32 - 60..p.y as i32 + 1).step_by(4).map(|y| (0..14).step_by(4).map(|x| g.world.get(p.x as i32 + x, y)).collect::<Vec<_>>()).collect::<Vec<_>>());
                // (Off the end of the ramp is another matter: that's a long way down.)
                if d == District::Moor || g.land.ramp_dir < 0.0 || p.x < g.land.ramp_end {
                    assert_eq!(g.world.broken_total, 0, "{:?} {}: walking broke something at {:?}", d, seed, p);
                }
                if p.x > goal {
                    break;
                }
            }
            assert!(best > goal, "{:?} {}: only got to {}", d, seed, best);
            assert!(air < 240, "{:?} {}: skipped along for {} ticks", d, seed, air);
        }
    }
}

#[test]
fn police_cross_the_moor_on_foot() {
    let mut g = empty(District::Moor, 5);
    g.player.disguised = true;
    let mut x = 700.0;
    while x < 6400.0 {
        g.people.list.clear();
        let y = g.world.land_at(x);
        let i = g.people.spawn(Role::Police, x, y);
        for _ in 0..60 * 14 {
            // You're somewhere off to the east; the camera's with them.
            g.player.m.pos = vec2(x, 20.0);
            g.player.m.vel = Vec2::ZERO;
            g.cam = vec2(g.people.list[i].x, 300.0);
            g.heat.last_known = Some(vec2(7600.0, 300.0));
            let inp = idle(&g);
            g.step(&inp);
        }
        let p = &g.people.list[i];
        let far = if g.land.bogs.iter().any(|b| p.x > b.0 - 40.0 && x < b.1) { 250.0 } else { 600.0 };
        assert!(!p.ragdoll && p.x > x + far, "one from {} is at {} (down {}, {:?})", x, p.x, p.ragdoll, p.act);
        assert!((p.y - g.world.land_at(p.x)).abs() < 8.0, "off the ground at {}", p.x);
        x += 640.0;
    }
}

#[test]
fn a_hillside_holds_when_you_dig_into_it() {
    let mut g = empty(District::Moor, 6);
    // The highest open ground there is.
    let x = (400..g.world.w - 400).step_by(10).filter(|x| !g.world.buildings.iter().any(|b| (b.x0 - 60..b.x1 + 60).contains(x))).min_by_key(|x| g.world.land_at(*x as f32) as i32).unwrap();
    let y = g.world.land_at(x as f32) as i32;
    assert!(y < g.world.ground_y - 40, "no hill");
    g.world.blast(x as f32, y as f32 + 2.0, 22.0, 400.0, Vec2::ZERO);
    for _ in 0..60 {
        let i = idle(&g);
        g.step(&i);
    }
    assert!(!g.world.walk_blocked(x, y + 8), "no crater");
    assert!(g.world.walk_blocked(x, y + 40), "it went right through");
    // A tunnel through the bottom leaves the hill standing on either side of it.
    for k in 0..8 {
        g.world.blast(x as f32 - 60.0 + k as f32 * 16.0, y as f32 + 60.0, 12.0, 400.0, Vec2::ZERO);
    }
    for _ in 0..60 {
        let i = idle(&g);
        g.step(&i);
    }
    let lost: f32 = g.world.pieces.iter().map(|p| p.mass).sum();
    assert!(lost < 4000.0, "the hill came down ({} cells)", lost);
    assert!(g.world.walk_blocked(x + 120, g.world.land_at(x as f32 + 120.0) as i32 + 2));
}

#[test]
fn a_pier_drops_its_span_and_the_cars_on_it() {
    let mut fell_whole = 0;
    for seed in [2, 7, 9] {
        let mut g = empty(District::Motorway, seed);
        let mid = g.world.w / 2;
        let k = (1..g.land.spans.len() - 1).filter(|k| g.world.road_at(g.land.spans[*k].pier as f32) as i32 == infringe::sim::maps::motorway::DECK).min_by_key(|k| (g.land.spans[*k].pier - mid).abs()).unwrap();
        let s = g.land.spans[k].clone();
        g.player.m.pos = vec2(s.pier as f32 - 260.0, g.world.land_at(s.pier as f32 - 260.0));
        g.update_camera(1.0);
        let deck = g.world.road_at(s.pier as f32);
        let mut cars = Vec::new();
        for dx in [-90.0, 30.0, 80.0] {
            let i = g.vehicles.spawn(VKind::Car, s.pier as f32 + dx, deck, 1.0);
            g.vehicles.list[i].cruise = 0.0;
            g.vehicles.list[i].vel = Vec2::ZERO;
            cars.push(i);
        }
        let under = g.people.spawn(Role::Civ, s.pier as f32 + 60.0, g.world.land_at(s.pier as f32));
        g.people.list[under].act = Act::Cower;
        g.people.list[under].t = 60.0;
        for _ in 0..30 {
            let i = idle(&g);
            g.step(&i);
        }
        assert!(cars.iter().all(|c| (g.vehicles.list[*c].pos.y - deck).abs() < 3.0), "the cars aren't on the deck");
        for y in [432.0, 412.0, 396.0] {
            g.world.blast(s.pier as f32, y, 18.0, 700.0, vec2(300.0, 0.0));
        }
        for _ in 0..150 {
            let i = idle(&g);
            g.step(&i);
        }
        assert!(g.land.spans[k].fell, "seed {}: the span's still up", seed);
        assert!(g.land.spans.iter().filter(|s| s.fell).count() <= 2, "seed {}: it took the whole road", seed);
        // One may be thrown on to the next span; none is still parked in mid-air.
        assert!(cars.iter().all(|c| matches!(g.vehicles.list[*c].state, VState::Loose | VState::Wreck)), "seed {}: a car's still parked", seed);
        let down = cars.iter().filter(|c| g.vehicles.list[**c].pos.y > deck + 60.0).count();
        assert!(down >= 2, "seed {}: only {} cars came down", seed, down);
        assert!(!g.people.list[under].alive, "seed {}: whoever was under it walked away", seed);
        let x = (s.x0 + s.x1) / 2;
        let left: Vec<(i32, &str)> = (s.x0 + 30..s.x1 - 30).step_by(12).map(|x| (x, mat(g.world.get(x, deck as i32 + 6)).name)).filter(|(_, m)| !matches!(*m, "air" | "smoke" | "fire")).collect();
        assert!(left.is_empty(), "seed {}: deck left hanging at {}: {:?}", seed, x, left);
        fell_whole += 1;
    }
    assert_eq!(fell_whole, 3);
}

#[test]
fn traffic_uses_the_deck_and_the_unfinished_ramp_ends_badly() {
    let mut g = game(District::Motorway, 7, true);
    g.player.disguised = true;
    let s = g.land.spans[g.land.spans.len() / 2].clone();
    g.player.m.pos = vec2(s.pier as f32 - 60.0, g.world.land_at(s.pier as f32));
    let mut most = 0;
    for _ in 0..900 {
        let i = idle(&g);
        g.step(&i);
        let up = g.vehicles.list.iter().filter(|v| v.state == VState::Drive && v.pos.y < g.world.land_at(v.pos.x) - 60.0).count();
        most = most.max(up);
        for v in g.vehicles.list.iter().filter(|v| matches!(v.state, VState::Drive | VState::Stop) && !v.kind.flies()) {
            let (r, l) = (g.world.road_at(v.pos.x), g.world.land_at(v.pos.x));
            assert!((v.pos.y - r).abs() < 14.0 || (v.pos.y - l).abs() < 14.0, "driving on nothing at {:?}", v.pos);
        }
    }
    assert!(most >= 4, "a quiet motorway: {} cars", most);
    // The ramp: someone running from you doesn't stop for the sign.
    let mut g = empty(District::Motorway, 7);
    let (end, dir) = (g.land.ramp_end, g.land.ramp_dir);
    let x = end - dir * 300.0;
    g.player.m.pos = vec2(end + dir * 160.0, g.world.land_at(end + dir * 160.0));
    let i = g.vehicles.spawn(VKind::Car, x, g.world.road_at(x), dir);
    g.vehicles.list[i].vel.x = dir * 260.0;
    for _ in 0..240 {
        g.violence_t = 5.0;
        let i = idle(&g);
        g.step(&i);
    }
    let v = &g.vehicles.list[i];
    assert!((v.pos.x - end) * dir > 20.0 && v.pos.y > g.world.road_at(end - dir * 4.0) + 100.0, "it's at {:?}, the ramp ends at {}", v.pos, end);
}

#[test]
fn forces_change_level_to_get_at_you() {
    let mut g = empty(District::Motorway, 7);
    let s = g.land.spans[g.land.spans.len() / 2].clone();
    let x = s.pier as f32 + 50.0;
    let (deck, land) = (g.world.road_at(x), g.world.land_at(x));
    for up in [true, false] {
        g.people.list.clear();
        g.player.m.pos = vec2(x, if up { deck } else { land });
        let i = g.people.spawn(Role::Armed, x + 90.0, if up { land } else { deck });
        let mut there = false;
        for _ in 0..600 {
            g.heat.last_known = Some(g.player.m.pos);
            g.people.list[i].act = Act::Pursue;
            g.player.hp = g.player.max_hp;
            let inp = idle(&g);
            g.step(&inp);
            let y = if up { deck } else { land };
            there |= (g.people.list[i].y - y).abs() < 6.0;
        }
        assert!(there, "never got {}: at {} of deck {} land {}", if up { "up" } else { "down" }, g.people.list[i].y, deck, land);
    }
}

#[test]
fn a_felled_turbine_rolls_and_a_felled_pylon_cuts_the_power() {
    let mut g = empty(District::Moor, 3);
    let hub = g.land.rotors[0].hub;
    g.player.m.pos = vec2(hub.x - 240.0, g.world.land_at(hub.x - 240.0));
    for _ in 0..5 {
        let i = idle(&g);
        g.step(&i);
    }
    let a0 = g.land.rotors[0].ang;
    for _ in 0..30 {
        let i = idle(&g);
        g.step(&i);
    }
    assert!(g.land.rotors[0].ang > a0 + 0.3, "it isn't turning");
    for k in 0..3 {
        g.world.blast(hub.x, hub.y + 40.0 + k as f32 * 12.0, 10.0, 700.0, vec2(260.0, 0.0));
    }
    for _ in 0..200 {
        let i = idle(&g);
        g.step(&i);
    }
    let r = g.land.rotors[0].clone();
    assert!(!r.up && r.hub.y > hub.y + 60.0, "the rotor's still at {:?}", r.hub);
    assert!(r.hub.y < g.world.land_at(r.hub.x) + 2.0, "it went into the ground");
    assert!(!g.lamps.is_empty(), "no lamps to put out");
    let top = g.land.pylons[1].top;
    g.player.m.pos = vec2(top.x - 200.0, g.world.land_at(top.x - 200.0));
    for k in 0..6 {
        g.world.blast(top.x, top.y + 40.0 + k as f32 * 10.0, 24.0, 900.0, vec2(200.0, 0.0));
    }
    for _ in 0..240 {
        let i = idle(&g);
        g.step(&i);
    }
    assert!(!g.land.pylons[1].up && g.land.power_cut, "the pylon's up");
    assert!(g.lamps.is_empty(), "the lights stayed on");
}

#[test]
fn petrol_pumps_go_up_one_after_another() {
    let mut g = empty(District::Motorway, 7);
    let p = g.land.pumps[0].at;
    g.player.m.pos = vec2(p.x - 200.0, p.y);
    g.world.blast(p.x, p.y - 12.0, 8.0, 400.0, Vec2::ZERO);
    for _ in 0..240 {
        let i = idle(&g);
        g.step(&i);
    }
    assert!(g.land.pumps.iter().all(|p| !p.live), "{:?}", g.land.pumps);
    assert!(g.world.broken_total > 1500, "only {} cells", g.world.broken_total);
}

#[test]
fn the_bog_holds_you_back() {
    let mut g = empty(District::Moor, 7);
    let (a, _, _) = g.land.bogs[0];
    let go = |g: &mut Game, x: f32| {
        g.player.m.pos = vec2(x, g.world.land_at(x));
        g.player.m.vel = Vec2::ZERO;
        for _ in 0..90 {
            let mut i = idle(g);
            i.right = true;
            g.step(&i);
        }
        g.player.m.pos.x - x
    };
    let dry = go(&mut g, 60.0);
    let wet = go(&mut g, a + 40.0);
    assert!(wet > 20.0 && wet < dry * 0.75, "dry {} wet {}", dry, wet);
}

/// Walks at whoever's nearest and hits them, both levels, a minute on each map.
#[test]
fn a_brawl_runs_for_a_minute_on_each() {
    for d in BOTH {
        for seed in [4, 12] {
            let mut g = game(d, seed, true);
            if d == District::Motorway {
                // Down where the people are.
                let s = g.land.spans[g.land.spans.len() / 2].pier as f32 + 60.0;
                g.player.m.pos = vec2(s, g.world.land_at(s));
                g.update_camera(1.0);
            }
            let mut slow = Vec::new();
            let mut stuck = (0u32, 0.0f32);
            for t in 0..3600u32 {
                let pc = g.player.chest();
                let near = g.people.list.iter().filter(|p| p.standing() && !p.indoors && (p.y - g.player.m.pos.y).abs() < 60.0).map(|p| p.chest()).min_by(|a, b| (*a - pc).length().total_cmp(&(*b - pc).length())).unwrap_or(pc + vec2(200.0, 0.0));
                let to = near - pc;
                // It digs itself holes, and has the sense to jump out of them.
                stuck = if (g.player.m.pos.x - stuck.1).abs() > 3.0 { (0, g.player.m.pos.x) } else { (stuck.0 + 1, stuck.1) };
                let hop = stuck.0 % 60 > 25;
                let i = Input { jump_p: stuck.0 % 60 == 26, jump_h: hop, right: to.x > 14.0, left: to.x < -14.0, dash_h: to.x.abs() > 160.0, punch_p: t % 14 == 0, aim: near, ..Default::default() };
                g.player.hp = g.player.max_hp;
                g.player.biomass = g.player.biomass.max(60.0);
                if t == 600 {
                    g.heat.add(80.0, pc);
                    g.heat.seen(pc);
                }
                let at = std::time::Instant::now();
                g.step(&i);
                slow.push(at.elapsed().as_secs_f32() * 1000.0);
                assert!(g.player.m.pos.is_finite() && g.player.m.pos.y < g.world.h as f32, "{:?} {}: lost you at {:?}", d, seed, g.player.m.pos);
            }
            let avg = slow.iter().sum::<f32>() / slow.len() as f32;
            slow.sort_by(|a, b| a.total_cmp(b));
            let p99 = slow[slow.len() * 99 / 100];
            let s = &g.stats;
            println!("{:?} {}: kills {}+{}, stars {}, step {:.2} ms, p99 {:.2}, at {:?}", d, seed, s.civ_kills, s.force_kills, g.heat.max_stars, avg, p99, g.player.m.pos);
            assert!(s.civ_kills + s.force_kills >= 5, "{:?} {}: only {} kills", d, seed, s.civ_kills + s.force_kills);
            assert!(g.heat.max_stars >= 1);
            assert!(avg < 12.0, "{:?} {}: {} ms a step", d, seed, avg);
        }
    }
}

#[test]
fn the_ship_comes_for_you_anywhere() {
    for d in BOTH {
        for deck in [false, true] {
            let mut g = game(d, 7, true);
            let x = g.world.w as f32 * 0.5 + 40.0;
            g.player.m.pos = vec2(x, if deck { g.world.road_at(x) } else { g.world.land_at(x) });
            for _ in 0..20 {
                let i = idle(&g);
                g.step(&i);
            }
            g.call_ship();
            for _ in 0..900 {
                let i = idle(&g);
                g.step(&i);
                if g.end.is_some() {
                    break;
                }
            }
            assert!(matches!(g.end, Some(End::Recall)), "{:?} deck {}: left behind", d, deck);
        }
    }
}

/// The side jobs built round a map's own trick can be done by doing the trick.
#[test]
fn the_maps_own_jobs_can_be_finished() {
    use infringe::sim::directive::directives;
    let start = |id: &str, stage: usize| {
        let d = directives().into_iter().find(|d| d.id == id).unwrap();
        let di = District::from_str(&d.district);
        let mut g = Game::new(GameCfg { seed: 7, width: di.width(), district: di, hour: d.hour, directive: Some(d), stage, tips: !0, ..Default::default() });
        g.player.max_hp = 1e6;
        g.player.hp = 1e6;
        for _ in 0..30 {
            let i = idle(&g);
            g.step(&i);
        }
        g
    };
    let settle = |g: &mut Game, n: u32| {
        for _ in 0..n {
            let i = idle(g);
            g.step(&i);
        }
    };
    let met = |g: &Game| g.dir.as_ref().unwrap().progress[0] >= g.dir.as_ref().unwrap().def.goals[0].target() - 0.001 || g.dir.as_ref().unwrap().done;

    // Two piers, a bit apart.
    let mut g = start("contraflow", 1);
    assert!(g.marker().is_some(), "no arrow to a pier");
    let piers: Vec<i32> = g.land.spans.iter().map(|s| s.pier).collect();
    for k in [piers.len() / 2, piers.len() / 2 + 2] {
        for y in [432.0, 412.0, 396.0] {
            g.world.blast(piers[k] as f32, y, 18.0, 700.0, vec2(300.0, 0.0));
        }
        settle(&mut g, 200);
    }
    assert!(met(&g), "contraflow: {:?}", g.dir.as_ref().unwrap().progress);

    let mut g = start("right_to_roam", 1);
    let hub = g.marker().expect("no arrow to a turbine");
    g.player.m.pos.x = hub.x - 200.0;
    settle(&mut g, 5);
    let foot = g.world.land_at(hub.x);
    for k in 0..4 {
        g.world.blast(hub.x, foot - 10.0 - 12.0 * k as f32, 16.0, 900.0, vec2(300.0, 0.0));
    }
    settle(&mut g, 400);
    assert!(met(&g), "right to roam: {:?}", g.dir.as_ref().unwrap().progress);

    let mut g = start("mind_the_gap", 1);
    let x = g.player.m.pos.x;
    g.cave_in(x + 500.0);
    settle(&mut g, 120);
    g.cave_in(x + 900.0);
    settle(&mut g, 60);
    assert!(met(&g), "mind the gap: {:?}", g.dir.as_ref().unwrap().progress);

    let mut g = start("early_release", 0);
    let at = g.marker().expect("no arrow to a lock box");
    g.start_riot(at, 24);
    settle(&mut g, 5);
    assert!(met(&g) || g.dir.as_ref().unwrap().stage == 1, "early release");
}
