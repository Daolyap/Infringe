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
    let before = solid_count(&g.world);
    let x0 = g.player.m.pos.x;
    let mut far = 0.0f32;
    for t in 0..600 {
        let inp = Input { right: t < 300, left: t >= 300, jump_p: t % 50 == 0, jump_h: t % 50 < 20, aim: g.player.chest(), ..Default::default() };
        g.step(&inp);
        far = far.max(g.player.m.pos.x - x0);
    }
    assert!(far > 300.0, "the player only got {} cells", far);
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
