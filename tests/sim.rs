//! Headless rules tests: `cargo test --release`.

use infringe::sim::body::{BONES, HEAD};
use infringe::sim::game::{Game, GameCfg};
use infringe::sim::gen::District;
use infringe::sim::mat::*;
use infringe::sim::people::Role;
use infringe::sim::player::Input;
use infringe::sim::world::World;
use macroquad::math::vec2;

fn game(w: i32) -> Game {
    Game::new(GameCfg { seed: 3, width: w, district: District::High, hour: 14.0, directive: None, disguised: false, events: false, ..Default::default() })
}

fn solid_count(w: &World) -> usize {
    w.mat.iter().filter(|m| kind(**m) == Kind::Solid).count()
}

#[test]
fn walking_and_jumping_break_nothing() {
    let mut g = game(3000);
    // Land first: a jump press in the air is a take-off into flight, which may smash windows.
    for _ in 0..60 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let before = solid_count(&g.world);
    let x0 = g.player.m.pos.x;
    let mut far = 0.0f32;
    for t in 0..600 {
        let inp = Input { right: t < 300, left: t >= 300, jump_p: t % 50 == 0, jump_h: t % 50 < 20, aim: g.player.chest(), ..Default::default() };
        g.step(&inp);
        far = far.max(g.player.m.pos.x - x0);
    }
    assert!(far > 150.0, "the player only got {} cells", far);
    assert_eq!(g.world.broken_total, 0, "walking broke cells");
    assert!(solid_count(&g.world) + 5 >= before);
}

#[test]
fn a_blast_breaks_cells_and_throws_debris() {
    let mut w = World::new(400, 300, 250, 1);
    for y in 150..250 {
        for x in 100..200 {
            w.set(x, y, BRICK);
        }
    }
    let n = w.blast(150.0, 200.0, 12.0, 300.0, vec2(1.0, 0.0));
    assert!(n > 100, "broke {}", n);
    assert_eq!(w.get(150, 200), AIR);
    assert!(!w.parts.is_empty());
}

#[test]
fn steel_outlasts_a_weak_blow() {
    let mut w = World::new(200, 200, 150, 1);
    for x in 80..120 {
        w.set(x, 100, STEEL);
    }
    w.blast(100.0, 100.0, 6.0, 50.0, vec2(0.0, 0.0));
    assert_eq!(w.get(100, 100), STEEL);
}

#[test]
fn a_cut_off_block_falls() {
    let mut w = World::new(400, 400, 350, 2);
    // A pillar holding a slab.
    for y in 200..350 {
        for x in 195..205 {
            w.set(x, y, CONCRETE);
        }
    }
    for x in 150..250 {
        for y in 190..200 {
            w.set(x, y, CONCRETE);
        }
    }
    // Cut the pillar.
    w.blast(200.0, 300.0, 10.0, 600.0, vec2(0.0, 0.0));
    for _ in 0..240 {
        w.step();
    }
    assert_ne!(w.get(150, 195), CONCRETE, "the slab should have come down");
}

#[test]
fn severing_a_limb_frees_it() {
    let mut g = game(2000);
    let i = g.people.spawn(Role::Civ, 600.0, g.world.ground_y as f32);
    let p = &mut g.people.list[i];
    p.body.sever(4);
    assert!(p.body.cut[4]);
    let (a, b) = BONES[4];
    let _ = (a, b, HEAD);
}

#[test]
fn a_hard_hit_kills_and_bleeds() {
    let mut g = game(2000);
    let gy = g.world.ground_y as f32;
    let i = g.people.spawn(Role::Civ, 600.0, gy);
    let at = g.people.list[i].body.center();
    let mut cues = Vec::new();
    let (killed, _) = g.people.hurt(i, at, vec2(600.0, -200.0), 500.0, &mut g.world, &mut cues, true);
    assert!(killed);
    assert!(g.world.parts.iter().any(|p| p.kind == infringe::sim::world::PK::Blood));
}

#[test]
fn walls_block_sight() {
    let mut w = World::new(300, 200, 150, 1);
    let a = vec2(50.0, 100.0);
    let b = vec2(250.0, 100.0);
    assert!(w.line_of_sight(a, b));
    for y in 50..150 {
        for x in 148..152 {
            w.set(x, y, BRICK);
        }
    }
    assert!(!w.line_of_sight(a, b));
}

#[test]
fn the_town_is_stable_when_left_alone() {
    let mut g = game(4000);
    let before = solid_count(&g.world);
    for _ in 0..300 {
        g.world.step();
    }
    let after = solid_count(&g.world);
    assert!(before.abs_diff(after) < 50, "town moved by itself: {} -> {}", before, after);
    assert!(g.world.pieces.is_empty(), "a standing building broke loose");
}

#[test]
fn directives_and_story_parse() {
    let d = infringe::sim::directive::directives();
    assert!(d.len() >= 8);
    let s = infringe::sim::directive::story();
    assert!(!s.intro.is_empty() && !s.ending.is_empty());
}

#[test]
fn a_sand_pile_never_traps_you() {
    let mut g = game(2000);
    let p = g.player.m.pos;
    // Bury you under 80 cells of sand, 120 wide.
    for y in (p.y as i32 - 80)..(p.y as i32) {
        for x in (p.x as i32 - 60)..(p.x as i32 + 60) {
            g.world.set(x, y, SAND);
        }
    }
    let x0 = g.player.m.pos.x;
    for _ in 0..240 {
        let inp = Input { right: true, aim: g.player.chest(), ..Default::default() };
        g.step(&inp);
    }
    assert!(g.player.m.pos.x - x0 > 80.0, "stuck in the sand: moved {}", g.player.m.pos.x - x0);
    assert_eq!(g.world.broken_total, 0, "wading broke something");
}

#[test]
fn jump_up_through_floors_and_drop_back() {
    let mut g = game(4000);
    let b = g.world.buildings.iter().find(|b| b.storeys >= 3 && b.x1 - b.x0 > 120).expect("a tall building").clone();
    let gy = b.ground as f32;
    // Stand inside, away from partitions' effect: they're doors on the walking level.
    g.player.m.pos = vec2((b.x0 + 30) as f32, gy);
    for _ in 0..10 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    for t in 0..90 {
        g.step(&Input { jump_p: t == 0, jump_h: t < 30, aim: g.player.chest(), ..Default::default() });
    }
    let up = gy - g.player.m.pos.y;
    assert!(up >= b.storey_h as f32 - 2.0, "only rose {} (storey {})", up, b.storey_h);
    assert!(g.player.m.on_ground, "should stand on a floor");
    assert_eq!(g.world.broken_total, 0, "jumping up broke the slab");
    for _ in 0..90 {
        g.step(&Input { down: true, aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.player.m.pos.y > gy - 3.0, "didn't drop back to the street floor: {}", g.player.m.pos.y);
}

#[test]
fn mashing_a_supe_gets_you_hurt() {
    use infringe::sim::rival::{RKind, RState};
    let mut g = game(2000);
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    g.spawn_rival(RKind::Paragon);
    let p = g.player.m.pos;
    let r = &mut g.rivals[0];
    r.m.pos = vec2(p.x + 24.0, p.y);
    r.state = RState::Idle { t: 0.3 };
    let hp0 = g.player.hp;
    let rhp0 = g.rivals[0].hp;
    for t in 0..480 {
        let aim = g.rivals[0].chest();
        // Keep in reach and mash.
        let right = g.rivals[0].m.pos.x > g.player.m.pos.x + 20.0;
        let left = g.rivals[0].m.pos.x < g.player.m.pos.x - 20.0;
        g.step(&Input { punch_p: t % 8 == 0, right, left, aim, ..Default::default() });
        if g.qte.is_some() {
            g.qte = None;
        }
        if std::env::var("TRACE").is_ok() && t % 10 == 0 {
            let r = &g.rivals[0];
            eprintln!("t {} {:?} poise {:.0} stag {:.2} pres {:.1} hp {:.0} you {:.0}", t, r.state, r.poise, r.stagger, r.pressure, r.hp, g.player.hp);
        }
    }
    assert!(g.rivals[0].hp < rhp0, "punches should still land");
    assert!(hp0 - g.player.hp > 40.0, "mashing went unpunished: lost {}", hp0 - g.player.hp);
}
