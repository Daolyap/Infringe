//! Headless rules tests: `cargo test --release`.

use infringe::sim::body::{BONES, HEAD};
use infringe::sim::game::{Game, GameCfg};
use infringe::sim::gen::District;
use infringe::sim::mat::*;
use infringe::sim::people::Role;
use infringe::sim::player::Input;
use infringe::sim::world::World;
use macroquad::math::{vec2, Vec2};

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
    // A campaign of about thirty, every link and memory resolving, one finale.
    assert!(d.len() >= 28, "only {} directives", d.len());
    assert!(d.iter().filter(|x| !x.side).count() >= 20);
    assert_eq!(d.iter().filter(|x| x.finale).count(), 1);
    for x in d.iter() {
        if let Some(a) = &x.after {
            assert!(d.iter().any(|y| &y.id == a), "{} comes after missing {}", x.id, a);
        }
        if let Some(m) = &x.memory {
            assert!(s.memories.iter().any(|y| &y.id == m), "{} unlocks missing memory {}", x.id, m);
        }
        if let Some(r) = &x.rival {
            assert!(infringe::sim::rival::RKind::from_str(r).is_some(), "{}: unknown rival {}", x.id, r);
        }
        assert!(!x.all_goals().is_empty(), "{} has no goals", x.id);
    }
}

#[test]
fn starving_hurts_and_feeding_helps() {
    let mut g = game(2000);
    g.player.biomass = 0.0;
    let hp0 = g.player.hp;
    for _ in 0..180 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.player.hp < hp0 - 5.0, "starving didn't hurt: {} -> {}", hp0, g.player.hp);
    assert!(g.player.starving());
    g.player.feed(50.0);
    assert!(!g.player.starving());
}

#[test]
fn harder_difficulty_hits_harder() {
    let mut easy = Game::new(GameCfg { seed: 3, width: 2000, district: District::High, hour: 14.0, events: false, difficulty: 0, ..Default::default() });
    let mut brutal = Game::new(GameCfg { seed: 3, width: 2000, district: District::High, hour: 14.0, events: false, difficulty: 3, ..Default::default() });
    let (a, b) = (easy.player.hp, brutal.player.hp);
    easy.player.hurt(20.0, vec2(0.0, 0.0));
    brutal.player.hurt(20.0, vec2(0.0, 0.0));
    assert!(a - easy.player.hp < 15.0 && b - brutal.player.hp > 30.0, "easy took {}, brutal {}", a - easy.player.hp, b - brutal.player.hp);
}

#[test]
fn the_deep_escalates() {
    use infringe::sim::deep::*;
    use infringe::sim::directive::Goal;
    for d in 1..=12 {
        let f = floor(d, 99);
        assert_eq!(f.rival.is_some(), d % 3 == 0, "depth {}", d);
        assert!(!f.goals.is_empty());
    }
    assert_eq!(floor(9, 99).rival.as_deref(), Some("prime"));
    // The numbers climb.
    let n = |f: &infringe::sim::directive::Directive| f.goals.iter().map(|g| g.target()).sum::<f32>();
    let low: f32 = (0..20).map(|s| n(&floor(1, s))).sum();
    let high: f32 = (0..20).map(|s| n(&floor(7, s))).sum();
    assert!(high > low * 1.8, "depth 7 goals {} vs depth 1 {}", high, low);
    assert!(floor(8, 1).start_stars > floor(1, 1).start_stars);
    assert!(!matches!(floor(1, 5).goals[0], Goal::Absorb { .. }));
    // Three different mutations, and they stack.
    for s in 0..50 {
        let o = offer(s, 2, Default::default(), &[]);
        assert!(o[0] != o[1] && o[1] != o[2] && o[0] != o[2]);
    }
    let r = run_mods(Default::default(), &[Mutation::Hypertrophy, Mutation::Hypertrophy, Mutation::GlassFury]);
    assert!(r.mods.power > 1.7 && r.taken > 1.1);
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
    // An open arena, so the town's layout doesn't decide the fight.
    open_air(&mut g, 100, 1800);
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

#[test]
fn variety_beats_repetition() {
    use infringe::sim::people::How;
    use infringe::sim::style::Style;
    let mut same = Style::default();
    for _ in 0..8 {
        same.kill(How::Punch, false, false);
    }
    let mut mixed = Style::default();
    for h in [How::Punch, How::Throw, How::Wall, How::Slam, How::Crush, How::Smash, How::Blast, How::Power] {
        mixed.kill(h, false, false);
    }
    assert!(mixed.meter > same.meter * 2.5, "mixed {} vs same {}", mixed.meter, same.meter);
    assert!(mixed.rank() >= 4, "eight varied kills should reach S, got {}", mixed.name());
    assert!(same.rank() <= 2, "eight punches shouldn't pass B, got {}", same.name());
    let before = mixed.meter;
    mixed.hit_taken(20.0);
    assert!(mixed.meter < before - 150.0);
}

#[test]
fn tips_are_said_once() {
    let mut g = game(2000);
    let n = g.lines.len();
    g.tip(3, "first");
    g.tip(3, "again");
    assert_eq!(g.lines.len(), n + 1);
    let mut seen = Game::new(GameCfg { seed: 3, width: 2000, district: District::High, hour: 14.0, events: false, tips: 1 << 3, ..Default::default() });
    let n = seen.lines.len();
    seen.tip(3, "already seen on this profile");
    assert_eq!(seen.lines.len(), n);
}

#[test]
fn the_dep_tower_is_held_and_hale_waits_on_the_roof() {
    use infringe::sim::rival::RKind;
    let mut g = Game::new(GameCfg { seed: 3, district: District::Civic, hour: 14.0, events: false, ..Default::default() });
    let before = g.people.alive_count(|p| p.role.is_force());
    g.stage_tower(RKind::Hale);
    let guards = g.people.alive_count(|p| p.role.is_force()) - before;
    assert!(guards >= 16, "only {} guards in the tower", guards);
    let hale = g.rivals.iter().position(|r| r.kind == RKind::Hale).expect("Hale");
    let roof = g.rivals[hale].dormant.expect("Hale waits");
    // She keeps waiting while you're far below...
    g.player.m.pos.x = roof.x - 900.0;
    for _ in 0..120 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.rivals[hale].dormant.is_some());
    // ...and comes for you when you reach the roof.
    g.player.m.pos = vec2(roof.x - 60.0, roof.y - 2.0);
    for _ in 0..10 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.rivals[hale].dormant.is_none());
}

#[test]
fn challenges_are_judged() {
    let d = infringe::sim::directive::directives().into_iter().find(|d| d.id == "landfall").unwrap();
    let par = d.par();
    assert_eq!(d.challenges_met(par - 1.0, 4, 0.6), 0b111);
    assert_eq!(d.challenges_met(par + 1.0, 3, 0.4), 0);
    assert_eq!(d.challenges_met(par + 1.0, 5, 0.4), 0b010);
}

#[test]
fn the_deep_offers_a_new_rule_each_floor() {
    use infringe::sim::deep::*;
    let mut taken = Vec::new();
    for depth in 1..=5 {
        let o = offer(11, depth, Default::default(), &taken);
        assert!(RULES.contains(&o[0]), "depth {} offered no rule-changer: {:?}", depth, o);
        assert!(!taken.contains(&o[0]));
        taken.push(o[0]);
    }
    // All five taken: none offered again.
    let o = offer(11, 6, Default::default(), &taken);
    assert!(o.iter().all(|m| !taken.contains(m)));
    assert!(run_mods(Default::default(), &taken).rules.volatile);
}

#[test]
fn volatile_kills_burst() {
    // (Also checks that a body bursting apart still counts as a kill.)
    let mut g = game(2000);
    g.rules.volatile = true;
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let x = g.player.m.pos.x + 300.0;
    let gy = g.world.surface_below(x as i32, 100, 400).unwrap() as f32;
    let a = g.people.spawn(Role::Civ, x, gy - 1.0);
    let b = g.people.spawn(Role::Civ, x + 5.0, gy - 1.0);
    let mut cues = Vec::new();
    let at = g.people.list[a].chest();
    g.people.hurt(a, at, vec2(0.0, -10.0), 999.0, &mut g.world, &mut cues, true);
    let hp0 = g.people.list[b].hp;
    for _ in 0..5 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.people.list[b].hp < hp0 - 10.0 || !g.people.list[b].alive, "the bystander was untouched: {} -> {}", hp0, g.people.list[b].hp);
}

#[test]
fn the_lance_overheats_and_powers_recharge() {
    use infringe::sim::rival::RKind;
    let mut g = Game::new(GameCfg { seed: 3, width: 3000, district: District::High, hour: 14.0, disguised: false, events: false, powers: vec![RKind::Lumen, RKind::Paragon], ..Default::default() });
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    // Hold the Lance for ten seconds: it must lock out, and spend less than half the time burning.
    let mut burning = 0;
    let mut locked = false;
    for _ in 0..600 {
        let aim = g.player.chest() + vec2(200.0, 0.0);
        g.step(&Input { power_h: true, aim, ..Default::default() });
        if g.lancing {
            burning += 1;
        }
        locked |= g.overheat;
    }
    assert!(locked, "the lance never overheated");
    assert!(burning < 330, "the lance burned for {} of 600 ticks", burning);
    // The clap can't be spammed.
    g.player.energy = 100.0;
    g.step(&Input { select: Some(1), aim: g.player.chest(), ..Default::default() });
    g.step(&Input { power_p: true, aim: g.player.chest(), ..Default::default() });
    let after_one = g.player.energy;
    g.player.energy = 100.0;
    g.step(&Input { power_p: true, aim: g.player.chest(), ..Default::default() });
    assert!(after_one < 100.0, "the clap cost nothing");
    assert_eq!(g.player.energy, 100.0, "the clap fired again while recharging");
    assert!(g.cooldown(RKind::Paragon) > 4.0);
}

#[test]
fn power_upgrades_and_infamy() {
    use infringe::sim::profile::Profile;
    use infringe::sim::rival::RKind;
    let mut p = Profile::default();
    assert_eq!(p.infamy().0, 0);
    p.earned = 3600;
    assert_eq!(p.infamy().0, 4);
    assert!(p.mods().hp > 1.0);
    p.power_tiers.insert("lumen".into(), 2);
    assert_eq!(p.power_tiers()[RKind::Lumen.slot().unwrap()], 2);
    p.souls = 50;
    p.reset();
    assert_eq!(p.souls, 0);
    assert_eq!(p.earned, 0);
    assert!(p.power_tiers.is_empty());
}

#[test]
fn a_disguised_gunman_shoots_like_a_human() {
    use infringe::sim::people::Weapon;
    let mut g = Game::new(GameCfg { seed: 3, width: 3000, district: District::High, hour: 14.0, disguised: true, events: false, ..Default::default() });
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    // A civilian beside you.
    let at = g.player.m.pos + vec2(60.0, 0.0);
    let i = g.people.spawn(Role::Civ, at.x, at.y);
    g.player.gun = Some((Weapon::Pistol, 12));
    for t in 0..120 {
        let aim = g.people.list[i].chest();
        g.step(&Input { punch_p: t % 15 == 0, punch_h: true, aim, ..Default::default() });
    }
    assert!(g.player.disguised, "firing a gun dropped the disguise");
    assert!(!g.people.list[i].alive, "the shots didn't kill");
    assert!(g.player.gun.unwrap().1 < 12, "no rounds were spent");
    assert!(g.exposed_t > 0.0, "nobody knew there was a gunman");
    // H always works: off, then on again.
    g.step(&Input { disguise_p: true, aim: g.player.chest(), ..Default::default() });
    assert!(!g.player.disguised);
    g.step(&Input { disguise_p: true, aim: g.player.chest(), ..Default::default() });
    assert!(g.player.disguised);
}

#[test]
fn police_plate_a_crater_in_the_road() {
    let mut g = game(3000);
    let gy = g.world.ground_y;
    let x = 1500.0;
    // Nobody hostile in sight: they mend roads when they're not chasing you.
    g.player.disguised = true;
    // Shallow enough to miss the gas main.
    g.world.blast(x, gy as f32, 10.0, 400.0, vec2(0.0, 0.0));
    assert!(!g.world.walk_blocked(x as i32, gy), "no crater");
    let i = g.people.spawn(Role::Police, x - 120.0, gy as f32);
    g.people.list[i].act = infringe::sim::people::Act::Pursue;
    g.player.m.pos.x = 900.0;
    for _ in 0..600 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.world.walk_blocked(x as i32, gy), "the crater was never plated");
    assert_eq!(g.world.get(x as i32, gy), PLATE);
}

#[test]
fn soldiers_climb_a_wall_of_rubble() {
    let mut g = game(3000);
    let gy = g.world.ground_y;
    // Somewhere open to the sky.
    let x0 = (200..2600).find(|x| (*x..x + 140).all(|xx| (gy - 120..gy).all(|y| g.world.get(xx, y) == AIR))).expect("an open stretch") + 60;
    for x in x0..x0 + 20 {
        for y in gy - 30..gy {
            g.world.set(x, y, STONE);
        }
    }
    let i = g.people.spawn(Role::Soldier, x0 as f32 - 50.0, gy as f32);
    g.people.list[i].act = infringe::sim::people::Act::Pursue;
    g.people.list[i].xmax = 3000.0;
    g.heat.last_known = Some(vec2(x0 as f32 + 300.0, gy as f32));
    g.heat.points = 50.0;
    g.player.m.pos.x = x0 as f32 + 500.0;
    for _ in 0..600 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.people.list[i].x > x0 as f32 + 20.0, "stuck at {} (wall at {})", g.people.list[i].x, x0);
}

#[test]
fn every_map_builds_and_the_moon_is_light() {
    for d in District::ALL {
        let g = Game::new(GameCfg { seed: 5, width: d.width(), district: d, hour: 13.0, directive: None, disguised: false, events: false, ..Default::default() });
        assert_eq!(g.world.w, d.width());
        assert!(!g.world.buildings.is_empty(), "{:?} has no buildings", d);
        assert!(g.people.list.len() > 5, "{:?} is empty", d);
    }
    assert!(District::Sprawl.width() > District::High.width());
    // A jump on the Moon goes far higher than on Earth.
    let peak = |d: District| {
        let mut g = Game::new(GameCfg { seed: 5, width: d.width(), district: d, hour: 13.0, directive: None, disguised: false, events: true, ..Default::default() });
        for _ in 0..60 {
            g.step(&Input { aim: g.player.chest(), ..Default::default() });
        }
        let y0 = g.player.m.pos.y;
        let mut top = y0;
        for t in 0..240 {
            g.step(&Input { jump_p: t == 0, jump_h: t < 20, aim: g.player.chest(), ..Default::default() });
            top = top.min(g.player.m.pos.y);
        }
        (y0 - top, g.vehicles.list.len())
    };
    let (earth, _) = peak(District::High);
    let (moon, cars) = peak(District::Moon);
    assert!(moon > earth * 2.0, "moon jump {} vs earth {}", moon, earth);
    assert_eq!(cars, 0, "traffic on the Moon");
}

#[test]
fn every_cutscene_and_memory_named_by_a_directive_exists() {
    let story = infringe::sim::directive::story();
    let dirs = infringe::sim::directive::directives();
    let ids: Vec<&str> = dirs.iter().map(|d| d.id.as_str()).collect();
    for d in dirs.iter() {
        for c in [&d.cut_in, &d.cut_out].into_iter().flatten() {
            assert!(story.cutscenes.iter().any(|s| &s.id == c), "{} names missing cutscene {}", d.id, c);
        }
        if let Some(m) = &d.memory {
            assert!(story.memories.iter().any(|s| &s.id == m), "{} names missing memory {}", d.id, m);
        }
        if let Some(a) = &d.after {
            assert!(ids.contains(&a.as_str()), "{} comes after missing {}", d.id, a);
        }
        if let Some(r) = &d.rival {
            assert!(infringe::sim::rival::RKind::from_str(r).is_some(), "{} has unknown rival {}", d.id, r);
        }
    }
    // Every supe whose power you can take has a story directive to take it.
    for k in infringe::sim::rival::RKind::POWERS {
        assert!(dirs.iter().any(|d| !d.side && d.all_goals().iter().any(|g| matches!(g, infringe::sim::directive::Goal::Absorb { kind } if infringe::sim::rival::RKind::from_str(kind) == Some(k)))), "no directive absorbs {:?}", k);
    }
}

#[test]
fn jets_come_at_five_stars_and_the_lance_brings_aircraft_down() {
    use infringe::sim::heat::STARS;
    use infringe::sim::rival::RKind;
    use infringe::sim::vehicles::VKind;
    let mut g = Game::new(GameCfg { seed: 3, width: 7680, district: District::High, hour: 14.0, disguised: false, events: true, powers: vec![RKind::Lumen], ..Default::default() });
    g.player.m.pos.x = 3800.0;
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    g.heat.add(STARS[4] + 50.0, g.player.chest());
    g.heat.jet_t = 0.0;
    g.heat.rival_t = 999.0;
    let mut seen = false;
    for _ in 0..120 {
        g.heat.add(5.0, g.player.chest());
        g.player.hp = g.player.max_hp;
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
        seen |= g.vehicles.list.iter().any(|v| v.kind == VKind::Jet);
    }
    assert!(seen, "no jet at five stars");
    // A helicopter hanging overhead: hold the Lance on it.
    let i = g.vehicles.spawn(VKind::Heli, g.player.m.pos.x + 120.0, g.player.m.pos.y - 160.0, 1.0);
    let hp0 = g.vehicles.list[i].hp;
    for _ in 0..90 {
        g.player.hp = g.player.max_hp;
        g.player.energy = 100.0;
        g.lance_heat = 0.0;
        g.vehicles.list[i].pos = vec2(g.player.m.pos.x + 120.0, g.player.m.pos.y - 160.0);
        g.vehicles.list[i].vel = vec2(0.0, 0.0);
        let aim = g.vehicles.list[i].pos;
        g.step(&Input { power_h: true, aim, ..Default::default() });
    }
    assert!(g.vehicles.list[i].hp < hp0 * 0.5 || g.vehicles.list[i].exploded, "the lance barely touched the helicopter: {} of {}", g.vehicles.list[i].hp, hp0);
}

fn count(w: &World, m: u8, x0: i32, x1: i32) -> usize {
    (x0..x1).map(|x| (0..w.h).filter(|y| w.get(x, *y) == m).count()).sum()
}

#[test]
fn a_broken_gas_main_goes_off_in_a_chain_and_stops_at_a_valve() {
    use infringe::sim::gen::{GAS_DEPTH, GROUND_Y};
    let mut g = game(3000);
    let y = GROUND_Y + GAS_DEPTH;
    // Find a whole run of main (at least 150 long) and the valve that ends it.
    let mut x = 300;
    let mut end;
    loop {
        while g.world.get(x, y) != GASPIPE {
            x += 1;
        }
        end = x;
        while g.world.get(end, y) == GASPIPE {
            end += 1;
        }
        if end - x >= 150 {
            break;
        }
        x = end;
    }
    assert!(end - x < 320, "gas runs should be short now: {}", end - x);
    let beyond = count(&g.world, GASPIPE, end + 30, end + 80);
    assert!(beyond > 0, "no next run after the valve");
    // Just the main: risers carry the blast up into houses, and a house coming down can
    // break the next run, which is a different story.
    for xx in x - 40..end + 120 {
        for yy in 0..y {
            if g.world.get(xx, yy) == GASPIPE {
                g.world.set(xx, yy, AIR);
            }
        }
    }
    let beyond = count(&g.world, GASPIPE, end + 30, end + 80);
    let before = count(&g.world, GASPIPE, x, end);
    g.world.blast((x + 20) as f32, y as f32, 6.0, 400.0, vec2(0.0, 0.0));
    for _ in 0..60 * 8 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let left = count(&g.world, GASPIPE, x, end);
    // It runs a good way along the main (the pressure gives out before the very end of a long run).
    assert!(left * 10 < before * 6, "the chain didn't run: {} of {} left", left, before);
    assert_eq!(count(&g.world, GASPIPE, end + 30, end + 80), beyond, "the chain jumped the valve");
}

#[test]
fn a_burst_water_main_floods() {
    use infringe::sim::gen::{GROUND_Y, WATER_DEPTH};
    let mut g = game(3000);
    let y = GROUND_Y + WATER_DEPTH + 1;
    let x = (600..2400).find(|x| g.world.get(*x, y) == WATERPIPE && g.world.get(*x, GROUND_Y + infringe::sim::gen::GAS_DEPTH) != GASPIPE).unwrap_or(1000);
    g.world.blast(x as f32, y as f32, 5.0, 400.0, vec2(0.0, 0.0));
    assert!(!g.world.springs.is_empty(), "no spring");
    let w0 = count(&g.world, WATER, 0, 3000);
    for _ in 0..60 * 4 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let w1 = count(&g.world, WATER, 0, 3000);
    assert!(w1 > w0 + 300, "only {} water cells", w1 - w0);
}

#[test]
fn fire_spreads_through_wood_and_rain_puts_it_out() {
    let burn = |rain: f32| {
        let mut w = World::new(300, 200, 180, 1);
        for y in 100..180 {
            for x in 100..200 {
                w.set(x, y, WOOD);
            }
        }
        w.rain = rain;
        w.ignite(100, 140, 3);
        let before = count(&w, WOOD, 0, 300);
        for _ in 0..60 * 12 {
            w.step();
        }
        before - count(&w, WOOD, 0, 300)
    };
    let dry = burn(0.0);
    assert!(dry > 1500, "fire only took {} cells of wood", dry);
    let wet = burn(1.0);
    assert!(wet * 2 < dry, "rain didn't help: {} wet vs {} dry", wet, dry);
}

#[test]
fn the_gasholder_goes_up_all_at_once() {
    let mut g = Game::new(GameCfg { seed: 5, width: 7680, district: District::Works, hour: 13.0, directive: None, disguised: false, events: false, ..Default::default() });
    let w = &g.world;
    let mut at = None;
    'f: for x in 0..w.w {
        for y in 200..infringe::sim::gen::GROUND_Y {
            if w.get(x, y) == GASTANK {
                at = Some((x, y));
                break 'f;
            }
        }
    }
    let (x, y) = at.expect("no gasholder");
    g.player.m.pos.x = x as f32 - 300.0;
    let before = count(&g.world, GASTANK, x - 10, x + 200);
    assert!(before > 1000);
    g.world.blast(x as f32, y as f32 + 20.0, 4.0, 400.0, vec2(0.0, 0.0));
    for _ in 0..90 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert_eq!(count(&g.world, GASTANK, x - 10, x + 200), 0, "the tank survived");
}

/// Clear a block of air in front of the player and stand walls in it; returns the player x.
fn open_air(g: &mut Game, x0: i32, len: i32) {
    let gy = g.world.ground_y;
    for x in x0..x0 + len {
        for y in gy - 300..gy {
            g.world.set(x, y, AIR);
        }
    }
    g.people.list.retain(|p| (p.x as i32) < x0 - 40 || (p.x as i32) > x0 + len + 40);
}

fn grab_someone(g: &mut Game) -> usize {
    let c = g.player.chest();
    let i = g.people.spawn(Role::Civ, c.x + 10.0, g.player.m.pos.y);
    g.step(&Input { aim: g.player.chest() + vec2(40.0, 0.0), ..Default::default() });
    g.step(&Input { grab_p: true, aim: g.player.chest() + vec2(40.0, 0.0), ..Default::default() });
    for _ in 0..5 {
        g.step(&Input { aim: g.player.chest() + vec2(40.0, 0.0), ..Default::default() });
    }
    assert!(matches!(g.player.held, infringe::sim::player::Held::Person(_)), "didn't grab");
    i
}

#[test]
fn a_thrown_body_goes_through_several_walls() {
    let mut g = game(3000);
    open_air(&mut g, 1000, 500);
    g.player.m.pos = vec2(1050.0, g.world.ground_y as f32);
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let gy = g.world.ground_y;
    for wx in [1130, 1180, 1230] {
        for x in wx..wx + 6 {
            for y in gy - 70..gy {
                g.world.set(x, y, BRICK);
            }
        }
    }
    let i = grab_someone(&mut g);
    let aim = g.player.chest() + vec2(200.0, -6.0);
    // RMB throws (LMB swings them).
    g.step(&Input { grab_p: true, aim, ..Default::default() });
    for _ in 0..120 {
        g.step(&Input { aim, ..Default::default() });
    }
    let p = &g.people.list[i];
    assert!(p.pierced >= 2, "went through {} walls (x {})", p.pierced, p.body.p[infringe::sim::body::CHEST].x);
}

#[test]
fn a_wall_slam_keeps_hold_and_a_wall_kick_springs_off() {
    let mut g = game(3000);
    open_air(&mut g, 1000, 500);
    g.player.m.pos = vec2(1100.0, g.world.ground_y as f32);
    let gy = g.world.ground_y;
    for x in 1120..1140 {
        for y in gy - 120..gy {
            g.world.set(x, y, BRICK);
        }
    }
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let i = grab_someone(&mut g);
    let hp0 = g.people.list[i].hp;
    g.step(&Input { slam_p: true, aim: g.player.chest() + vec2(40.0, 0.0), ..Default::default() });
    for _ in 0..10 {
        g.step(&Input { aim: g.player.chest() + vec2(40.0, 0.0), ..Default::default() });
    }
    assert!(g.people.list[i].hp < hp0, "the wall slam did nothing");
    assert!(matches!(g.player.held, infringe::sim::player::Held::Person(_)) || g.people.list[i].gone, "let go after one wall slam");
    assert_eq!(g.player.wall_slams, 1);
    // Drop them; jump at the wall and kick off it.
    g.player.held = infringe::sim::player::Held::None;
    g.people.list[i].held = false;
    for t in 0..12 {
        g.step(&Input { right: true, jump_p: t == 0, jump_h: true, aim: g.player.chest(), ..Default::default() });
    }
    assert_ne!(g.player.wall_side(&g.world), 0, "not against the wall");
    g.step(&Input { jump_p: true, jump_h: true, aim: g.player.chest(), ..Default::default() });
    assert!(g.player.m.vel.x < -200.0, "no kick off the wall: vx {}", g.player.m.vel.x);
}

#[test]
fn you_can_run_up_a_wall() {
    let mut g = game(3000);
    open_air(&mut g, 1000, 500);
    g.player.m.pos = vec2(1100.0, g.world.ground_y as f32);
    let gy = g.world.ground_y;
    for x in 1120..1140 {
        for y in gy - 160..gy {
            g.world.set(x, y, BRICK);
        }
    }
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let mut top = g.player.m.pos.y;
    for t in 0..60 {
        g.step(&Input { right: true, jump_p: t == 0, jump_h: true, aim: g.player.chest(), ..Default::default() });
        top = top.min(g.player.m.pos.y);
    }
    // A plain jump peaks well under 100 cells; the run carries you higher.
    assert!(gy as f32 - top > 110.0, "only rose {}", gy as f32 - top);
}

#[test]
fn save_slots_keep_apart_and_reset_keeps_the_slot() {
    use infringe::sim::profile::Profile;
    let dir = std::env::temp_dir().join(format!("infringe_slots_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::env::set_var("APPDATA", &dir);
    let mut p = Profile::load_slot(1);
    assert_eq!(p.slot, 1);
    assert!(Profile::peek(1).is_none());
    p.souls = 321;
    p.save();
    assert_eq!(Profile::peek(1).map(|p| p.souls), Some(321));
    assert!(Profile::peek(0).is_none() && Profile::peek(2).is_none());
    assert_eq!(Profile::last_slot(), 1);
    assert_eq!(Profile::load().souls, 321);
    p.reset();
    assert_eq!(p.slot, 1, "reset moved the slot");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rebound_keys_round_trip() {
    use infringe::app::keys::{Binds, JUMP, SLAM};
    use macroquad::input::KeyCode;
    let mut saved = std::collections::BTreeMap::new();
    saved.insert("jump".to_string(), "J".to_string());
    let b = Binds::from_settings(&saved);
    assert_eq!(b.key(JUMP), KeyCode::J);
    assert_eq!(b.key(SLAM), KeyCode::Q);
    let again = Binds::from_settings(&b.save());
    assert_eq!(again.key(JUMP), KeyCode::J);
    assert_eq!(b.save().len(), 1, "only changes are saved");
}

#[test]
fn holding_tears_out_of_a_net_when_qtes_are_set_to_hold() {
    let escape = |hold: bool| {
        let mut g = game(2000);
        for _ in 0..30 {
            g.step(&Input { aim: g.player.chest(), ..Default::default() });
        }
        g.player.qte_hold = hold;
        g.player.net = 1.0;
        let mut t = 0;
        while g.player.net > 0.0 && t < 600 {
            g.step(&Input { punch_h: true, aim: g.player.chest(), ..Default::default() });
            t += 1;
        }
        t
    };
    let held = escape(true);
    let plain = escape(false);
    assert!(held < plain / 2, "holding took {} ticks vs {} without", held, plain);
}

#[test]
fn both_epilogue_paths_have_a_directive_and_an_ending() {
    let story = infringe::sim::directive::story();
    let dirs = infringe::sim::directive::directives();
    assert!(!story.offer.is_empty());
    for path in ["obey", "turn"] {
        assert!(dirs.iter().any(|d| d.epilogue.as_deref() == Some(path)), "no directive for {}", path);
        assert!(story.endings.get(path).map(|e| !e.is_empty()).unwrap_or(false), "no ending for {}", path);
    }
    assert!(infringe::sim::rival::RKind::from_str("handler").is_some());
}

#[test]
fn gas_risers_leave_the_street_surface_whole() {
    let g = game(7680);
    let gy = g.world.ground_y;
    for b in g.world.buildings.iter().filter(|b| b.ground == gy) {
        for x in b.x0..=b.x1 {
            assert!(g.world.walk_blocked(x, gy), "a hole in the street at x {} under {}", x, b.name);
        }
    }
}

#[test]
fn a_late_dive_is_not_a_wall_run_slam() {
    let mut g = game(3000);
    open_air(&mut g, 1000, 500);
    g.player.m.pos = vec2(1100.0, g.world.ground_y as f32);
    let gy = g.world.ground_y;
    for x in 1120..1140 {
        for y in gy - 160..gy {
            g.world.set(x, y, BRICK);
        }
    }
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    for t in 0..12 {
        g.step(&Input { right: true, jump_p: t == 0, jump_h: true, aim: g.player.chest(), ..Default::default() });
    }
    // Kick off, take off, then hang about in the air for two seconds before diving.
    g.step(&Input { jump_p: true, jump_h: true, aim: g.player.chest(), ..Default::default() });
    g.step(&Input { aim: g.player.chest(), ..Default::default() });
    g.step(&Input { jump_p: true, aim: g.player.chest(), ..Default::default() });
    for _ in 0..120 {
        g.step(&Input { jump_h: true, left: true, aim: g.player.chest(), ..Default::default() });
    }
    assert!(!g.player.m.on_ground, "landed before the dive");
    g.step(&Input { slam_p: true, aim: g.player.chest(), ..Default::default() });
    assert!(!g.player.wall_dive, "a dive two seconds after the kick counted as off the wall");
}

#[test]
fn chain_lightning_does_not_hit_one_car_twice() {
    use infringe::sim::rival::RKind;
    use infringe::sim::vehicles::VKind;
    let mut g = Game::new(GameCfg { seed: 3, width: 3000, district: District::High, hour: 14.0, disguised: false, events: false, powers: vec![RKind::Static], power_tiers: [0, 0, 0, 0, 0, 3, 0, 0, 0], ..Default::default() });
    open_air(&mut g, 1000, 600);
    g.vehicles.list.clear();
    g.player.m.pos = vec2(1100.0, g.world.ground_y as f32);
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let v = g.vehicles.spawn(VKind::Car, 1180.0, g.world.ground_y as f32, 1.0);
    g.vehicles.list[v].state = infringe::sim::vehicles::VState::Stop;
    let hp0 = g.vehicles.list[v].hp;
    g.player.energy = 100.0;
    g.step(&Input { power_p: true, aim: g.player.chest(), ..Default::default() });
    let lost = hp0 - g.vehicles.list[v].hp;
    assert!(lost > 0.0, "the bolt missed the car");
    assert!(lost < 34.0 * 1.5 * 2.0 * 1.5, "the car was hit by every hop: lost {}", lost);
}

#[test]
fn sprinting_with_someone_in_hand_does_not_grind_them_on_the_floor() {
    let mut g = game(3000);
    open_air(&mut g, 1000, 900);
    g.player.m.pos = vec2(1050.0, g.world.ground_y as f32);
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let i = grab_someone(&mut g);
    for _ in 0..60 {
        g.step(&Input { right: true, dash_h: true, aim: g.player.chest() + vec2(40.0, 0.0), ..Default::default() });
    }
    assert!(g.player.speed() > 300.0 || g.player.m.pos.x > 1300.0, "never sprinted");
    assert!(g.people.list[i].alive, "the person you were carrying was ground to death on the floor");
}

#[test]
fn a_body_thrown_at_the_ground_stops_there() {
    let mut g = game(3000);
    open_air(&mut g, 1000, 500);
    // Solid road under the throw (no cellar left behind by clearing a house).
    let gy = g.world.ground_y;
    for x in 1000..1500 {
        for y in gy..gy + 30 {
            g.world.set(x, y, ASPHALT);
        }
    }
    g.player.m.pos = vec2(1100.0, g.world.ground_y as f32 - 120.0);
    g.player.flying = true;
    for _ in 0..5 {
        g.step(&Input { jump_h: true, aim: g.player.chest(), ..Default::default() });
    }
    let i = grab_someone(&mut g);
    let aim = g.player.chest() + vec2(10.0, 200.0);
    g.step(&Input { grab_p: true, jump_h: true, aim, ..Default::default() });
    for _ in 0..90 {
        g.step(&Input { jump_h: true, aim, ..Default::default() });
    }
    let p = &g.people.list[i];
    assert_eq!(p.pierced, 0, "the body tunnelled into the road");
    // It may fall into the crater it cut in the road, but no deeper.
    assert!(p.body.p[infringe::sim::body::CHEST].y < (g.world.ground_y + 30) as f32, "the body tunnelled down to {}", p.body.p[infringe::sim::body::CHEST].y);
}

#[test]
fn every_embedded_sound_decodes() {
    for (ev, bytes) in infringe::app::sfx_list::SFX {
        let mut r = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(*bytes)).unwrap_or_else(|e| panic!("{}: {:?}", ev, e));
        let mut n = 0;
        while let Some(p) = r.read_dec_packet_itl().unwrap_or_else(|e| panic!("{}: {:?}", ev, e)) {
            n += p.len();
        }
        assert!(n > 1000, "{} is nearly empty", ev);
    }
}

#[test]
fn a_hull_breach_vents_people_into_space() {
    use infringe::sim::gen::{GROUND_Y, HALO_CEIL};
    let mut g = Game::new(GameCfg { seed: 4, width: 5120, district: District::Orbit, hour: 13.0, directive: None, disguised: false, events: false, ..Default::default() });
    // A clear stretch of deck.
    let x0 = 1400;
    for x in x0..x0 + 500 {
        for y in HALO_CEIL + 6..GROUND_Y {
            g.world.set(x, y, AIR);
        }
    }
    g.people.list.retain(|p| (p.x as i32) < x0 - 60 || (p.x as i32) > x0 + 560);
    g.world.buildings.retain(|b| b.x1 < x0 || b.x0 > x0 + 500);
    g.player.m.pos = vec2(x0 as f32 + 40.0, GROUND_Y as f32);
    let mut ids = Vec::new();
    for k in 0..6 {
        ids.push(g.people.spawn(Role::Civ, x0 as f32 + 200.0 + k as f32 * 14.0, GROUND_Y as f32));
    }
    for _ in 0..20 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.breaches.is_empty());
    g.world.blast(x0 as f32 + 240.0, HALO_CEIL as f32 + 3.0, 12.0, 600.0, vec2(0.0, -200.0));
    for _ in 0..240 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.stats.spaced >= 3, "only {} spaced", g.stats.spaced);
    // Out there, nothing falls.
    assert_eq!(g.world.grav_at(HALO_CEIL as f32 - 50.0), 0.0);
}

/// A disguised player, watched by a police officer, in an empty street.
fn disguised_with_a_cop() -> (Game, usize) {
    let mut g = game(3000);
    open_air(&mut g, 900, 800);
    g.people.list.retain(|p| (p.x as i32) < 860 || (p.x as i32) > 1740);
    g.player.m.pos = vec2(1100.0, g.world.ground_y as f32);
    g.player.disguised = true;
    for _ in 0..20 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let cop = g.people.spawn(Role::Police, 1220.0, g.world.ground_y as f32);
    (g, cop)
}

#[test]
fn witnesses_describe_you_and_the_police_recognise_the_description() {
    let (mut g, _cop) = disguised_with_a_cop();
    // Seen changing: they now know the coat.
    g.step(&Input { disguise_p: true, aim: g.player.chest(), ..Default::default() });
    g.step(&Input { disguise_p: true, aim: g.player.chest(), ..Default::default() });
    assert!(g.player.disguised);
    assert_eq!(g.heat.wanted, Some(g.player.coat), "nobody wrote down the coat");
    // Let the exposure wear off; the officer still looking will place you.
    g.exposed_t = 0.0;
    let mut recognised = false;
    for _ in 0..240 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
        recognised |= g.exposed_t > 0.0;
    }
    assert!(recognised, "the officer never recognised the described coat");
}

#[test]
fn new_clothes_lose_the_description_and_a_crowd_hides_you() {
    let (mut g, cop) = disguised_with_a_cop();
    // Nobody watching while you change.
    g.people.list[cop].gone = true;
    g.heat.add(80.0, g.player.chest());
    g.heat.wanted = Some(g.player.coat);
    // A body at your feet: take its clothes.
    let i = g.people.spawn(Role::Civ, g.player.m.pos.x + 6.0, g.world.ground_y as f32);
    g.people.list[i].shirt = 0xa02020;
    g.people.list[i].alive = false;
    g.people.list[i].ragdoll = true;
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let old = g.player.coat;
    g.step(&Input { use_p: true, aim: g.player.chest(), ..Default::default() });
    for _ in 0..60 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.player.disguised, "taking clothes gave you away");
    assert_ne!(g.player.coat, old, "the clothes didn't change");
    assert_eq!(g.player.coat, 0xa02020);
    assert_ne!(g.heat.wanted, Some(g.player.coat));
    // Back in the described coat, but in a crowd: nobody can pick you out.
    g.people.spawn(Role::Police, g.player.m.pos.x + 120.0, g.world.ground_y as f32);
    g.heat.wanted = Some(g.player.coat);
    g.exposed_t = 0.0;
    for k in 0..4 {
        let x = g.player.m.pos.x - 20.0 + k as f32 * 12.0;
        let j = g.people.spawn(Role::Civ, x, g.world.ground_y as f32);
        // Bystanders who stay put (a queue at a bus stop).
        g.people.list[j].indoors = true;
        g.people.list[j].xmin = x - 1.0;
        g.people.list[j].xmax = x + 1.0;
    }
    let mut recognised = false;
    for _ in 0..240 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
        recognised |= g.exposed_t > 0.0;
    }
    assert!(g.in_crowd, "four people round you isn't a crowd");
    assert!(!recognised, "recognised in a crowd");
}

#[test]
fn a_boss_rush_sends_each_supe_after_the_last_and_rematches_are_stronger() {
    use infringe::sim::directive::{boss_rush, rematch};
    use infringe::sim::rival::{RKind, RState};
    let d = boss_rush(&[RKind::Paragon, RKind::Blitz]);
    let mut g = Game::new(GameCfg { seed: 5, width: 3000, district: District::Civic, hour: 21.0, directive: Some(d), disguised: true, events: false, ..Default::default() });
    let idle = |g: &mut Game, secs: f32| {
        for _ in 0..(secs * 60.0) as i32 {
            let aim = g.player.chest();
            g.step(&Input { aim, ..Default::default() });
            g.player.hp = g.player.max_hp;
        }
    };
    idle(&mut g, 2.0);
    assert!(g.rivals.iter().all(|r| r.kind == RKind::Warden), "nobody comes before rival_at");
    idle(&mut g, 5.0);
    let live: Vec<RKind> = g.rivals.iter().filter(|r| !r.gone).map(|r| r.kind).collect();
    assert_eq!(live, vec![RKind::Paragon], "round one is Paragon alone");
    // Paragon stays up: Blitz waits.
    idle(&mut g, 5.0);
    assert!(!g.rivals.iter().any(|r| r.kind == RKind::Blitz), "round two came before round one ended");
    let beat = |g: &mut Game, k: RKind| {
        for r in g.rivals.iter_mut().filter(|r| r.kind == k) {
            r.state = RState::Absorbed;
            r.gone = true;
        }
        g.stats.absorbed.push(k);
    };
    beat(&mut g, RKind::Paragon);
    idle(&mut g, 4.0);
    assert!(g.rivals.iter().any(|r| r.kind == RKind::Blitz && !r.gone), "round two never came");
    assert!(!g.dir.as_ref().unwrap().done);
    beat(&mut g, RKind::Blitz);
    idle(&mut g, 0.5);
    assert!(g.dir.as_ref().unwrap().done, "beating both should finish the rush");

    // A rematch at the top tier hits harder than the story fight.
    let story = {
        let mut g = Game::new(GameCfg { seed: 5, width: 3000, district: District::Civic, hour: 21.0, events: false, ..Default::default() });
        let i = g.spawn_rival_at(RKind::Bulwark, vec2(400.0, 440.0));
        (g.rivals[i].pow, g.rivals[i].max_hp)
    };
    let mut g = Game::new(GameCfg { seed: 5, width: 3000, district: District::Civic, hour: 21.0, directive: Some(rematch(RKind::Bulwark, 2)), events: false, ..Default::default() });
    let i = g.spawn_rival_at(RKind::Bulwark, vec2(400.0, 440.0));
    assert!(g.rivals[i].pow > story.0 * 2.0 && g.rivals[i].max_hp > story.1 * 1.4, "merciless is not much stronger");
}

#[test]
fn sandbox_toys_spawn_what_they_say() {
    use infringe::sim::rival::RKind;
    use infringe::sim::toys::Toy;
    let mut g = Game::new(GameCfg { seed: 4, width: 3000, district: District::High, hour: 14.0, events: false, sandbox: Some(vec![RKind::Blitz, RKind::Warden]), ..Default::default() });
    let step = |g: &mut Game, n: i32| {
        for _ in 0..n {
            let aim = g.player.chest();
            g.step(&Input { aim, ..Default::default() });
        }
    };
    step(&mut g, 30);
    let at = vec2(g.player.m.pos.x + 200.0, 300.0);
    let n0 = g.people.list.len();
    g.toy(Toy::Crowd, at, 0);
    assert_eq!(g.people.list.len(), n0 + 10);
    // They land on a floor, not in the air or in the ground.
    step(&mut g, 60);
    let standing = g.people.list[n0..].iter().filter(|p| p.standing()).count();
    assert!(standing >= 8, "only {} of the crowd are on their feet", standing);
    g.toy(Toy::Supe, at, 1);
    assert_eq!(g.rivals.last().map(|r| r.kind), Some(RKind::Warden));
    g.toy(Toy::Heat, at, 0);
    g.toy(Toy::Heat, at, 0);
    assert_eq!(g.heat.stars, 2);
    g.toy(Toy::Calm, at, 0);
    assert_eq!(g.heat.stars, 0);
    // The gas main goes off in a chain along the street.
    let before = g.world.broken_total;
    g.toy(Toy::Gas, vec2(g.player.m.pos.x - 400.0, 0.0), 0);
    step(&mut g, 120);
    assert!(g.world.broken_total > before + 400, "the gas toy broke only {} cells", g.world.broken_total - before);
    // The wounded: already hurt, every one of them.
    let n1 = g.people.list.len();
    g.toy(Toy::Wounded, at, 0);
    assert_eq!(g.people.list.len(), n1 + 6);
    assert!(g.people.list[n1..].iter().all(|p| p.broken != 0 || p.bleed > 0.0 || p.blood < 100.0), "someone in the wounded isn't");
    // A flashbang where you point.
    g.toy(Toy::Flash, g.player.chest() + vec2(60.0, -10.0), 0);
    step(&mut g, 40);
    assert!(g.blind > 0.0, "the flashbang toy didn't go off");
    // God mode: nothing kills you.
    g.toy(Toy::God, at, 0);
    g.player.hp = 1.0;
    step(&mut g, 2);
    assert_eq!(g.player.hp, g.player.max_hp);
}

#[test]
fn the_practice_descent_teaches_every_lesson_in_order() {
    use infringe::sim::people::Role;
    use infringe::sim::tutor::LESSONS;
    let dirs = infringe::sim::directive::directives();
    let d = dirs.iter().find(|d| d.tutorial).cloned().expect("no practice directive");
    assert!(d.goals.iter().any(|g| matches!(g, infringe::sim::directive::Goal::Learn { n } if n.clone() as usize == LESSONS.len())), "the goal must count every lesson");
    let mut g = Game::new(GameCfg { seed: 9, width: 3000, district: District::High, hour: 14.0, directive: Some(d), disguised: true, events: false, ..Default::default() });
    // Open sky over a stretch of street, so the layout can't put a roof over a lesson.
    open_air(&mut g, 900, 900);
    g.player.m.pos = vec2(1100.0, g.world.ground_y as f32);
    // Clear the street so only the people we place are there.
    for p in g.people.list.iter_mut() {
        p.gone = true;
    }
    let run = |g: &mut Game, n: i32, f: &dyn Fn(i32, &Game) -> Input| {
        for t in 0..n {
            let inp = f(t, g);
            g.step(&inp);
            g.player.hp = g.player.max_hp;
        }
    };
    let step = |g: &Game| g.tutor.as_ref().unwrap().step;
    let aim_at = |g: &Game, dx: f32| g.player.chest() + vec2(dx, 0.0);
    run(&mut g, 60, &|_, g| Input { aim: g.player.chest(), ..Default::default() });
    // 1 walk.
    let x0 = g.player.m.pos.x;
    run(&mut g, 240, &|_, g| Input { right: true, aim: aim_at(g, 50.0), ..Default::default() });
    assert_eq!(step(&g), 1, "walking");
    // 2 the skin.
    run(&mut g, 90, &|t, g| Input { disguise_p: t == 10, aim: g.player.chest(), ..Default::default() });
    assert_eq!(step(&g), 2, "disguise off");
    // 3 fly.
    run(&mut g, 150, &|t, g| Input { jump_p: t == 1 || t == 12, jump_h: (1..120).contains(&t), aim: g.player.chest(), ..Default::default() });
    assert_eq!(step(&g), 3, "flying");
    run(&mut g, 200, &|_, g| Input { down: true, aim: g.player.chest(), ..Default::default() });
    // 4 punch: someone right in front.
    let put = |g: &mut Game| {
        let x = g.player.m.pos.x + 14.0 * g.player.facing;
        let y = g.player.m.pos.y;
        let i = g.people.spawn(Role::Civ, x, y);
        g.people.list[i].xmin = x - 1.0;
        g.people.list[i].xmax = x + 1.0;
    };
    put(&mut g);
    run(&mut g, 60, &|t, g| Input { punch_p: t == 5, aim: aim_at(g, 30.0 * g.player.facing), ..Default::default() });
    assert_eq!(step(&g), 4, "punching someone");
    // 5 grab, 6 throw.
    put(&mut g);
    run(&mut g, 60, &|t, g| Input { grab_p: t == 5, aim: aim_at(g, 30.0 * g.player.facing), ..Default::default() });
    assert_eq!(step(&g), 5, "grabbing");
    run(&mut g, 60, &|t, g| Input { grab_p: t == 5, aim: aim_at(g, 80.0 * g.player.facing), ..Default::default() });
    assert_eq!(step(&g), 6, "throwing");
    // 7 feed.
    put(&mut g);
    run(&mut g, 150, &|t, g| Input { grab_p: t == 5, use_p: t == 30, aim: aim_at(g, 30.0 * g.player.facing), ..Default::default() });
    assert_eq!(step(&g), 7, "eating");
    // 8 smash: hold, then let go.
    run(&mut g, 90, &|t, g| Input { punch_p: t == 1, punch_h: t < 50, aim: aim_at(g, 60.0 * g.player.facing), ..Default::default() });
    assert_eq!(step(&g), 8, "smashing");
    // 9 slam.
    run(&mut g, 90, &|t, g| Input { slam_p: t == 30, aim: g.player.chest(), ..Default::default() });
    assert_eq!(step(&g), 9, "stomping");
    // 10 dress, nobody watching.
    for p in g.people.list.iter_mut() {
        p.gone = true;
    }
    run(&mut g, 90, &|t, g| Input { disguise_p: t == 10, aim: g.player.chest(), ..Default::default() });
    assert_eq!(step(&g), 10, "disguise back on");
    run(&mut g, 5, &|_, g| Input { aim: g.player.chest(), ..Default::default() });
    assert!(g.dir.as_ref().unwrap().done, "every lesson done should finish the directive");
}

#[test]
fn achievements_have_unique_ids_and_unlock_once() {
    use infringe::sim::achieve::{earned, unlock, RunFacts, ALL};
    use infringe::sim::profile::Profile;
    use infringe::sim::rival::RKind;
    let dirs = infringe::sim::directive::directives();
    let mut ids: Vec<&str> = ALL.iter().map(|a| a.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), ALL.len(), "duplicate achievement id");
    // A profile that has done everything earns every one of them.
    let mut p = Profile::default();
    for d in dirs.iter() {
        p.done.insert(d.id.clone(), "S".into());
        p.challenges.insert(d.id.clone(), 7);
    }
    p.done.insert("cold_open".into(), "S".into());
    p.absorbed = RKind::POWERS.to_vec();
    p.ended = true;
    p.epilogue_done = true;
    p.choice = Some("turn".into());
    p.best_depth = 20;
    p.arena.insert("paragon".into(), 3);
    p.rush_board.push(Default::default());
    p.earned = u64::MAX / 2;
    p.totals.kills = 5000;
    p.totals.harvested = 500;
    p.totals.toppled = 80;
    p.totals.deaths = 3;
    let run = RunFacts { best_style: 6, max_stars: 5, spaced: 12, kills: 150 };
    let got = earned(&p, &dirs, Some(run));
    for a in ALL.iter() {
        if a.id != "obey" {
            assert!(got.contains(&a.id), "{} not earned by a complete profile", a.id);
        }
    }
    let first = unlock(&mut p, &dirs, Some(run));
    assert_eq!(first.len(), ALL.len() - 1);
    assert!(unlock(&mut p, &dirs, Some(run)).is_empty(), "achievements unlocked twice");
    // A new profile has none.
    assert!(earned(&Profile::default(), &dirs, None).is_empty());
}

#[test]
fn harvest_leaves_a_carcass_and_a_pool_at_your_feet_and_blood_on_you() {
    let mut g = game(3000);
    for p in g.people.list.iter_mut() {
        p.gone = true;
    }
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let p = g.player.m.pos;
    let i = g.people.spawn(Role::Civ, p.x + 14.0 * g.player.facing, p.y);
    let blood0 = count(&g.world, BLOOD, p.x as i32 - 60, p.x as i32 + 60) + count(&g.world, GORE, p.x as i32 - 60, p.x as i32 + 60);
    for t in 0..240 {
        let aim = g.player.chest() + vec2(30.0 * g.player.facing, 0.0);
        g.step(&Input { grab_p: t == 3, use_p: t == 20, aim, ..Default::default() });
    }
    assert_eq!(g.stats.harvested, 1, "the harvest didn't happen");
    let q = &g.people.list[i];
    assert!(!q.gone, "a harvested body should leave remains");
    let torso = q.body.p[infringe::sim::body::CHEST];
    assert!((torso.x - g.player.m.pos.x).abs() < 50.0, "the carcass flew {} cells away", (torso.x - g.player.m.pos.x).abs());
    assert!((torso.y - g.player.m.pos.y).abs() < 20.0, "the carcass isn't on the ground");
    let blood1 = count(&g.world, BLOOD, p.x as i32 - 60, p.x as i32 + 60) + count(&g.world, GORE, p.x as i32 - 60, p.x as i32 + 60);
    assert!(blood1 >= blood0 + 15, "only {} cells of blood and gore at your feet", blood1 - blood0);
    assert!(g.player.bloody > 0.3, "eating someone should leave you bloody ({})", g.player.bloody);
}

#[test]
fn a_burst_leaves_pieces_not_nothing() {
    let mut g = game(3000);
    let p = g.player.m.pos;
    let i = g.people.spawn(Role::Civ, p.x + 60.0, p.y);
    let at = g.people.list[i].chest();
    let mut cues = Vec::new();
    let (killed, burst) = g.people.hurt(i, at, vec2(2000.0, -400.0), 200.0, &mut g.world, &mut cues, true);
    assert!(killed && burst);
    let q = &g.people.list[i];
    assert!(!q.gone, "a burst body should leave pieces");
    assert!(q.body.cut.iter().filter(|c| **c).count() >= 4, "a burst should tear off most limbs");
}

#[test]
fn blood_on_you_washes_off_in_the_rain_and_new_clothes_hide_it() {
    let mut g = game(3000);
    g.player.bloody = 1.0;
    for _ in 0..120 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let dry = g.player.bloody;
    assert!(dry > 0.8, "blood shouldn't fade in two dry seconds ({})", dry);
    g.rain = 0.8;
    for _ in 0..600 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.player.bloody < dry - 0.4, "ten seconds of rain should wash most of it off ({})", g.player.bloody);
}

#[test]
fn identical_bonus_texts_merge_into_a_count() {
    let mut g = game(3000);
    let at = g.player.chest();
    for _ in 0..4 {
        g.bonus_text(at, "THROUGH TWO WALLS", 0xffd040);
    }
    let texts: Vec<String> = g.fx.iter().filter_map(|f| if let infringe::sim::game::Fx::Text { s, .. } = f { Some(s.clone()) } else { None }).collect();
    assert_eq!(texts, vec!["THROUGH TWO WALLS x4".to_string()]);
}

#[test]
fn a_cop_sees_through_a_bloody_disguise_but_not_a_clean_one() {
    let run = |bloody: f32| {
        let (mut g, _cop) = disguised_with_a_cop();
        assert_eq!(g.heat.wanted, None);
        g.player.bloody = bloody;
        let mut recognised = false;
        for _ in 0..300 {
            g.step(&Input { aim: g.player.chest(), ..Default::default() });
            g.player.bloody = bloody;
            recognised |= g.exposed_t > 0.0;
        }
        recognised
    };
    assert!(!run(0.0), "a clean stranger was recognised");
    assert!(run(0.9), "a blood-soaked stranger walked past a cop");
}

#[test]
fn bodies_pile_on_each_other() {
    let mut g = game(3000);
    for p in g.people.list.iter_mut() {
        p.gone = true;
    }
    open_air(&mut g, 900, 800);
    let x = 1200.0;
    let gy = g.world.ground_y as f32;
    // One body lying on the road, then another dropped on top of it.
    let a = g.people.spawn(Role::Civ, x, gy);
    let limp = |g: &mut Game, i: usize| {
        let p = &mut g.people.list[i];
        p.alive = false;
        p.hp = -1.0;
        p.ragdoll = true;
        p.body.asleep = false;
        p.body.still_t = 0.0;
        // Tip it over sideways.
        let c = p.body.p[infringe::sim::body::CHEST];
        for q in 0..p.body.p.len() {
            let d = p.body.p[q] - c;
            p.body.p[q] = c + vec2(-d.y, d.x * 0.2);
            p.body.o[q] = p.body.p[q];
        }
    };
    limp(&mut g, a);
    for _ in 0..120 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let b = g.people.spawn(Role::Civ, x, gy - 30.0);
    limp(&mut g, b);
    for _ in 0..180 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    // Where the bodies overlap side to side, the second lies on top of the first, not in it.
    let (pa, pb) = (g.people.list[a].body.p.clone(), g.people.list[b].body.p.clone());
    let mut over = 0;
    let mut sunk = 0;
    for q in pb.iter() {
        if let Some(r) = pa.iter().filter(|r| (r.x - q.x).abs() < 2.0).min_by(|u, v| u.y.partial_cmp(&v.y).unwrap()) {
            over += 1;
            if q.y > r.y - 1.0 {
                sunk += 1;
            }
        }
    }
    eprintln!("a {:?}\nb {:?}", pa.iter().map(|q| (q.x as i32, q.y as i32)).collect::<Vec<_>>(), pb.iter().map(|q| (q.x as i32, q.y as i32)).collect::<Vec<_>>());
    assert!(over >= 4, "the bodies didn't land across each other ({} overlapping points)", over);
    assert!(sunk * 3 <= over, "{} of {} points of the top body sank into the one below", sunk, over);
}

#[test]
fn fire_at_the_top_edge_of_the_world_does_not_crash() {
    let mut g = game(3000);
    for x in 100..140 {
        g.world.set(x, 0, WOOD);
        g.world.set(x, 1, WOOD);
    }
    g.world.ignite(120, 0, 6);
    for _ in 0..600 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
}

#[test]
fn a_killing_smash_gets_an_impact_frame() {
    let mut g = game(3000);
    open_air(&mut g, 900, 800);
    g.player.m.pos = vec2(1100.0, g.world.ground_y as f32);
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let f = g.player.facing;
    for k in 0..3 {
        let p = g.player.m.pos;
        g.people.spawn(Role::Civ, p.x + f * (12.0 + k as f32 * 6.0), p.y);
    }
    let mut seen = false;
    for t in 0..120 {
        let aim = g.player.chest() + vec2(f * 40.0, 0.0);
        g.step(&Input { punch_p: t == 1, punch_h: (1..55).contains(&t), aim, ..Default::default() });
        seen |= g.impact > 0.0;
    }
    assert!(g.stats.civ_kills > 0, "the smash killed nobody");
    assert!(seen, "no impact frame on a killing smash");
}

/// x of the first lamp post at least `from` along the street.
fn lamp_post(g: &Game, from: f32) -> i32 {
    let gy = g.world.ground_y;
    let mut x = from as i32;
    loop {
        // A pole: a narrow column standing from the pavement, with a lit head near the top.
        if (gy - 64..gy - 58).any(|y| g.world.get(x - 6, y) == LAMP || g.world.get(x - 5, y) == LAMP) && g.world.get(x, gy - 30) != AIR {
            return x;
        }
        x += 1;
        assert!(x < g.world.w - 10, "no lamp post found");
    }
}

#[test]
fn you_and_the_police_walk_past_lamp_posts() {
    let mut g = game(3000);
    let lx = lamp_post(&g, 400.0);
    for p in g.people.list.iter_mut() {
        p.gone = true;
    }
    let gy = g.world.ground_y as f32;
    // Disguised (a person's pace), walking right into the pole.
    g.player.disguised = true;
    g.player.m.pos = vec2(lx as f32 - 40.0, gy);
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    for _ in 0..240 {
        g.step(&Input { right: true, aim: g.player.chest() + vec2(30.0, 0.0), ..Default::default() });
    }
    assert!(g.player.m.pos.x > lx as f32 + 20.0, "stuck at the lamp post at {} (you're at {})", lx, g.player.m.pos.x);
    // A civilian walking the same way gets past too.
    let i = g.people.spawn(Role::Civ, lx as f32 - 30.0, gy);
    g.people.list[i].xmin = lx as f32 - 40.0;
    g.people.list[i].xmax = lx as f32 + 200.0;
    let mut past = false;
    for _ in 0..900 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
        past |= g.people.list[i].x > lx as f32 + 10.0;
    }
    assert!(past, "a civilian never got past the lamp post at {}", lx);
}

#[test]
fn a_gas_chain_is_a_slow_fuse_not_the_end_of_the_street() {
    use infringe::sim::gen::{GAS_DEPTH, GROUND_Y};
    let mut g = game(3000);
    let y = GROUND_Y + GAS_DEPTH;
    let x = (600..2400).find(|x| g.world.get(*x, y) == GASPIPE).unwrap();
    let standing0 = g.world.buildings.iter().filter(|b| !b.toppled).count();
    let broken0 = g.world.broken_total;
    g.world.blast(x as f32 + 10.0, y as f32, 6.0, 400.0, vec2(0.0, 0.0));
    let mut after_one = 0;
    for t in 0..60 * 8 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
        if t == 60 {
            after_one = g.world.broken_total - broken0;
        }
    }
    let total = g.world.broken_total - broken0;
    let toppled = standing0 - g.world.buildings.iter().filter(|b| !b.toppled).count();
    eprintln!("gas chain: {} cells in the first second, {} in eight, {} buildings down", after_one, total, toppled);
    assert!(after_one < 2500, "the chain tore through {} cells in its first second", after_one);
    assert!(total < 9000, "one broken main destroyed {} cells", total);
    assert!(toppled <= 2, "one broken main brought down {} buildings", toppled);
}

#[test]
fn souls_come_slowly_enough_that_maxing_out_takes_the_campaign() {
    use infringe::sim::game::kill_souls;
    use infringe::sim::profile::{power_cost, skill_cost, SKILLS};
    // A massacre at the top style rank: 400 kills, a third of them armed.
    let mut total = 0.0;
    for k in 0..400u32 {
        total += kill_souls(k, 6, k % 3 == 0);
    }
    assert!(total < 260.0, "400 SSS kills paid {} souls", total);
    // Civilians at a low rank pay nothing; harvesting is how you feed.
    assert_eq!(kill_souls(0, 0, false), 0.0);
    // Everything maxed costs far more than a few directives pay (they pay a few hundred each).
    let skills: u32 = SKILLS.iter().map(|s| (0..s.tiers).map(skill_cost).sum::<u32>()).sum();
    let powers: u32 = 9 * (0..3).map(power_cost).sum::<u32>();
    assert!(skills + powers > 15_000, "maxing out costs only {}", skills + powers);
}

#[test]
fn ramming_costs_momentum_and_force_so_a_sprint_stops_in_a_few_walls() {
    let mut g = game(3000);
    open_air(&mut g, 600, 1800);
    let gy = g.world.ground_y;
    // Ten brick walls like a house's, 4 thick, 60 apart.
    let walls: Vec<i32> = (0..10).map(|k| 900 + k * 64).collect();
    for &wx in walls.iter() {
        for x in wx..wx + 4 {
            for y in gy - 60..gy {
                g.world.set(x, y, BRICK);
            }
        }
    }
    g.player.m.pos = vec2(700.0, gy as f32);
    for _ in 0..20 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let e0 = g.player.energy;
    for _ in 0..60 * 6 {
        g.step(&Input { right: true, dash_h: true, aim: g.player.chest() + vec2(40.0, 0.0), ..Default::default() });
        g.player.hp = g.player.max_hp;
    }
    let breached = walls.iter().filter(|&&wx| g.player.m.pos.x > (wx + 4) as f32).count();
    eprintln!("ram: breached {} walls, force {} -> {}, at {:?} vel {:?} broken {}", breached, e0, g.player.energy, g.player.m.pos, g.player.m.vel, g.world.broken_total);
    assert!(breached <= 4, "a sprint ploughed through {} walls without slowing", breached);
    if breached > 0 {
        assert!(g.player.energy < e0 - 3.0, "ramming cost no force ({} -> {})", e0, g.player.energy);
    }
}

#[test]
fn boosting_through_the_town_runs_out_of_force_and_momentum() {
    let mut g = game(3000);
    open_air(&mut g, 600, 2000);
    let gy = g.world.ground_y;
    let walls: Vec<i32> = (0..14).map(|k| 900 + k * 64).collect();
    for &wx in walls.iter() {
        for x in wx..wx + 4 {
            for y in 0..gy {
                g.world.set(x, y, BRICK);
            }
        }
    }
    g.player.m.pos = vec2(700.0, gy as f32 - 40.0);
    g.player.flying = true;
    let e0 = g.player.energy;
    let mut after_two = 0;
    let mut ran_dry = false;
    for t in 0..60 * 8 {
        g.step(&Input { right: true, dash_h: true, aim: g.player.chest() + vec2(40.0, 0.0), ..Default::default() });
        g.player.hp = g.player.max_hp;
        g.player.flying = true;
        if t == 120 {
            after_two = walls.iter().filter(|&&wx| g.player.m.pos.x > (wx + 4) as f32).count();
        }
        ran_dry |= !g.player.boosting && g.player.energy < 2.0;
    }
    eprintln!("boost: {} walls in two seconds, force {} -> {}", after_two, e0, g.player.energy);
    // Each wall stops you and you have to build speed again: a grind, not a glide.
    assert!(after_two >= 1, "boosting should still smash through walls");
    assert!(after_two <= 5, "boosting ploughed through {} walls in two seconds", after_two);
    assert!(ran_dry, "eight seconds of boosting through brick never ran out of force");
}

/// A game with powers, standing on open ground at x 1500.
fn power_game(powers: Vec<infringe::sim::rival::RKind>) -> Game {
    let mut g = Game::new(GameCfg { seed: 3, width: 3000, district: District::High, hour: 14.0, disguised: false, events: false, powers, ..Default::default() });
    open_air(&mut g, 1100, 800);
    let gy = g.world.ground_y;
    for x in 1100..1900 {
        for y in gy..gy + 30 {
            g.world.set(x, y, ASPHALT);
        }
    }
    g.player.m.pos = vec2(1500.0, gy as f32);
    g.player.m.vel = vec2(0.0, 0.0);
    g.vehicles.list.clear();
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    g
}

#[test]
fn the_clap_reaches_through_walls_disarms_and_floors_what_a_stomp_cannot() {
    use infringe::sim::rival::RKind;
    let mut g = power_game(vec![RKind::Paragon]);
    let gy = g.world.ground_y;
    // A brick wall between you and the gunmen.
    for x in 1580..1590 {
        for y in gy - 70..gy {
            g.world.set(x, y, BRICK);
        }
    }
    let a = g.people.spawn(Role::Armed, 1680.0, gy as f32);
    let b = g.people.spawn(Role::Armed, 1320.0, gy as f32);
    g.player.energy = 100.0;
    g.step(&Input { power_p: true, aim: g.player.chest(), ..Default::default() });
    let mut floored = [false, false];
    for _ in 0..20 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
        for (k, i) in [a, b].iter().enumerate() {
            floored[k] |= !g.people.list[*i].standing();
        }
    }
    for (k, i) in [a, b].iter().enumerate() {
        let p = &g.people.list[*i];
        assert!(p.disarmed || !p.alive, "gunman {} kept their gun", k);
        assert!(floored[k], "gunman {} stayed on their feet", k);
    }
    assert!(g.player.energy < 100.0);
}

#[test]
fn the_clap_breaks_a_supes_wind_up() {
    use infringe::sim::rival::{Move, RKind, RState};
    let mut g = power_game(vec![RKind::Paragon]);
    let i = g.spawn_rival_at(RKind::Bulwark, vec2(1580.0, g.world.ground_y as f32));
    g.rivals[i].m.pos = vec2(1580.0, g.world.ground_y as f32);
    g.rivals[i].state = RState::Windup { t: 0.8, mv: Move::Charge };
    g.player.energy = 100.0;
    g.step(&Input { power_p: true, aim: g.player.chest(), ..Default::default() });
    let r = &g.rivals[i];
    assert!(!matches!(r.state, RState::Windup { .. } | RState::Act { .. }), "the wind-up went on: {:?}", r.state);
    assert!(r.stagger > 0.0, "the supe wasn't staggered");
}

#[test]
fn lightning_hits_the_wet_harder_and_jumps_further() {
    use infringe::sim::rival::RKind;
    let mut dmg = [0.0f32; 2];
    let mut hit_far = [false; 2];
    for wet in [false, true] {
        let mut g = power_game(vec![RKind::Static]);
        let gy = g.world.ground_y as f32;
        let near = g.people.spawn(Role::Soldier, 1620.0, gy);
        // Too far for a dry jump from the first target (100), close enough for a wet one.
        let far = g.people.spawn(Role::Soldier, 1760.0, gy);
        for _ in 0..2 {
            g.step(&Input { aim: g.player.chest(), ..Default::default() });
        }
        if wet {
            g.people.list[near].wet = 6.0;
            g.people.list[far].wet = 6.0;
        }
        let hp0 = g.people.list[near].hp;
        let far0 = g.people.list[far].hp;
        g.player.energy = 100.0;
        g.step(&Input { power_p: true, aim: g.player.chest(), ..Default::default() });
        dmg[wet as usize] = hp0 - g.people.list[near].hp;
        hit_far[wet as usize] = g.people.list[far].hp < far0;
    }
    assert!(dmg[1] > dmg[0] * 1.7, "wet {} vs dry {}", dmg[1], dmg[0]);
    assert!(!hit_far[0] && hit_far[1], "the jump to the far one: dry {} wet {}", hit_far[0], hit_far[1]);
}

#[test]
fn a_long_fast_flight_breaks_the_sound_barrier() {
    let mut g = game(3000);
    open_air(&mut g, 200, 2700);
    g.vehicles.list.clear();
    let gy = g.world.ground_y as f32;
    g.player.m.pos = vec2(300.0, gy - 200.0);
    g.player.flying = true;
    let mut boom_at = None;
    for t in 0..150 {
        g.player.energy = 100.0;
        g.step(&Input { right: true, dash_h: true, aim: g.player.chest() + vec2(100.0, 0.0), ..Default::default() });
        if g.player.supersonic && boom_at.is_none() {
            boom_at = Some(t);
        }
    }
    let t = boom_at.expect("never went supersonic");
    assert!(t > 30, "the boom came too soon: tick {}", t);
    assert!(t < 110, "the boom came too late: tick {}", t);
    // Coast: it fades once you slow.
    for _ in 0..90 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(!g.player.supersonic, "still supersonic hovering");
}

#[test]
fn a_supersonic_punch_lands_far_harder_than_a_plain_one() {
    let mut dmg = [0.0f32; 2];
    for sup in [false, true] {
        let mut g = power_game(vec![]);
        let gy = g.world.ground_y as f32;
        let i = g.people.spawn(Role::Soldier, 1516.0, gy);
        for _ in 0..2 {
            g.step(&Input { aim: g.player.chest() + vec2(100.0, 0.0), ..Default::default() });
        }
        g.people.list[i].hp = 1000.0;
        g.player.supersonic = sup;
        g.step(&Input { punch_p: true, aim: g.player.chest() + vec2(100.0, 0.0), ..Default::default() });
        let mut hit = false;
        for _ in 0..12 {
            g.step(&Input { aim: g.player.chest() + vec2(100.0, 0.0), ..Default::default() });
            hit |= g.impact > 0.0;
        }
        dmg[sup as usize] = 1000.0 - g.people.list[i].hp;
        if sup {
            assert!(hit, "no impact frame on a supersonic punch");
        }
    }
    assert!(dmg[1] > dmg[0] * 2.5, "supersonic {} vs plain {}", dmg[1], dmg[0]);
}

#[test]
fn finishing_a_broken_supe_plays_out_then_absorbs_it() {
    use infringe::sim::rival::{RKind, RState};
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    let i = g.spawn_rival_at(RKind::Paragon, vec2(1520.0, gy));
    g.rivals[i].m.pos = vec2(1520.0, gy);
    g.rivals[i].hp = 0.0;
    g.rivals[i].state = RState::Broken;
    let soldier = g.people.spawn(Role::Soldier, 1700.0, gy);
    for _ in 0..3 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    g.step(&Input { use_p: true, aim: g.player.chest(), ..Default::default() });
    assert!(g.finisher.is_some(), "no finisher");
    let x0 = g.people.list[soldier].x;
    let hp0 = g.player.hp;
    // The flurry: the supe is still there, the world holds its breath, nobody hurts you.
    let mut hits = 0;
    for _ in 0..90 {
        let before = g.finisher.map(|f| f.hits).unwrap_or(0);
        g.step(&Input { punch_p: true, aim: g.player.chest(), ..Default::default() });
        hits += g.finisher.map(|f| f.hits).unwrap_or(0).saturating_sub(before) as u32;
    }
    assert!(g.finisher.is_some(), "the finisher ended too soon");
    assert!(!g.stats.absorbed.contains(&RKind::Paragon), "absorbed before the last blow");
    assert!(hits >= 8, "only {} blows in the flurry", hits);
    assert!((g.people.list[soldier].x - x0).abs() < 3.0, "the world kept moving");
    assert!(g.player.hp >= hp0);
    for _ in 0..240 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.finisher.is_none(), "the finisher never ended");
    assert!(g.stats.absorbed.contains(&RKind::Paragon), "not absorbed after the finisher");
    assert!(g.powers.contains(&RKind::Paragon));
    assert!(g.rivals[i].gone);
}

/// Run until the mission ends (or `n` ticks), calling `each` every tick.
fn until_gone(g: &mut Game, n: usize, each: &mut dyn FnMut(&Game)) -> bool {
    for _ in 0..n {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
        each(g);
        if g.end.is_some() {
            return true;
        }
    }
    false
}

#[test]
fn unseen_the_ship_flies_by_grabs_you_and_is_gone() {
    use infringe::sim::game::{End, Exfil};
    use infringe::sim::people::Act;
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    let civ = g.people.spawn(Role::Civ, 1580.0, gy);
    g.call_ship();
    assert_eq!(g.extract.map(|e| e.kind), Some(Exfil::Quiet));
    assert!(g.end.is_none(), "recall ended the mission at once");
    let mut stared = false;
    let mut grabbed = false;
    let gone = until_gone(&mut g, 600, &mut |g| {
        stared |= g.people.list[civ].act == Act::Stare;
        grabbed |= g.extract.map(|e| e.grabbed).unwrap_or(false);
    });
    assert!(gone && g.end == Some(End::Recall), "the ship never left");
    assert!(grabbed, "never grabbed");
    assert!(stared, "nobody looked up");
    assert!(g.people.list[civ].alive);
    assert_eq!(g.heat.stars, 0);
}

#[test]
fn with_some_heat_the_ship_fires_on_the_police_first() {
    use infringe::sim::game::Exfil;
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    g.heat.stars = 2;
    let cops: Vec<usize> = (0..3).map(|k| g.people.spawn(Role::Police, 1620.0 + k as f32 * 20.0, gy)).collect();
    g.call_ship();
    assert_eq!(g.extract.map(|e| e.kind), Some(Exfil::Guns));
    let hp = g.player.hp;
    assert!(until_gone(&mut g, 600, &mut |_| {}));
    let hurt = cops.iter().filter(|i| !g.people.list[**i].alive || g.people.list[**i].hp < 50.0).count();
    assert!(hurt >= 2, "the ship only got {} of 3 officers", hurt);
    assert!(g.player.hp >= hp, "you were hurt waiting for the ship");
}

#[test]
fn at_high_heat_the_ship_shoots_down_the_aircraft() {
    use infringe::sim::game::Exfil;
    use infringe::sim::vehicles::VKind;
    let mut g = power_game(vec![]);
    g.heat.stars = 5;
    let heli = g.vehicles.spawn(VKind::Heli, 1700.0, 220.0, -1.0);
    g.call_ship();
    assert_eq!(g.extract.map(|e| e.kind), Some(Exfil::Hot));
    assert!(until_gone(&mut g, 900, &mut |_| {}));
    let v = &g.vehicles.list[heli];
    assert!(v.exploded || v.gone || v.hp <= 0.0, "the helicopter is still flying: hp {}", v.hp);
}

#[test]
fn with_a_supe_on_you_the_ship_snatches_you_from_its_last_blow() {
    use infringe::sim::game::Exfil;
    use infringe::sim::rival::{RKind, RState};
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    let r = g.spawn_rival_at(RKind::Bulwark, vec2(1650.0, gy));
    g.rivals[r].m.pos = vec2(1650.0, gy);
    g.rivals[r].state = RState::Idle { t: 0.5 };
    g.call_ship();
    assert_eq!(g.extract.map(|e| e.kind), Some(Exfil::Bell));
    let hp = g.player.hp;
    let mut wound_up = false;
    assert!(until_gone(&mut g, 900, &mut |g| {
        wound_up |= matches!(g.rivals[r].state, RState::Windup { .. });
    }));
    assert!(wound_up, "the supe never went for the last blow");
    assert!(g.player.hp >= hp, "the blow landed: {} -> {}", hp, g.player.hp);
}

#[test]
fn every_beat_and_chatter_line_waits_on_a_real_condition_and_has_a_speaker() {
    use infringe::sim::directive::{chatter, directives, story, Beat, BEAT_WHENS, SPEAKERS};
    let ok = |when: &str, who: &str, ctx: &str| {
        let (k, _) = Beat::parse(when);
        assert!(BEAT_WHENS.contains(&k), "{}: unknown condition '{}'", ctx, when);
        assert!(SPEAKERS.contains(&who), "{}: '{}' has no portrait", ctx, who);
    };
    let ds = directives();
    for d in ds.iter() {
        assert!(d.beats.len() <= 64, "{} has too many beats", d.id);
        for b in d.beats.iter() {
            ok(&b.when, &b.who, &d.id);
            assert!(!b.say.is_empty());
        }
        if !d.side && d.act > 0 {
            // Lines said as a stage starts count: they're reactions too.
            let n = d.beats.len() + d.stages.iter().map(|s| s.say.len()).sum::<usize>();
            assert!(n >= 3, "story directive {} has only {} beats", d.id, n);
        }
    }
    for (when, lines) in chatter().iter() {
        for (who, _) in lines {
            ok(when, who, "chatter");
        }
    }
    // Everyone who speaks in a cutscene is on stage or has a portrait.
    for c in story().cutscenes.iter() {
        for (who, _) in c.lines.iter() {
            assert!(who.is_empty() || who == "YOU" || SPEAKERS.contains(&who.as_str()), "cutscene {}: '{}' has no portrait", c.id, who);
        }
    }
    assert_eq!(story().acts.len(), 4, "act cards for three acts and the epilogue");
}

#[test]
fn story_beats_come_over_comms_when_their_moment_comes() {
    use infringe::sim::directive::directives;
    let d = directives().into_iter().find(|d| d.id == "landfall").unwrap();
    let mut g = Game::new(GameCfg { seed: 3, width: 3000, district: District::High, hour: 18.5, directive: Some(d), disguised: true, events: false, ..Default::default() });
    let said = |g: &Game, who: &str| g.lines.iter().any(|l| l.who == who);
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(!said(&g, "ROLO BANCROFT-FRY"), "the news reacted before anything happened");
    // Drop the disguise: the news notices.
    g.step(&Input { disguise_p: true, aim: g.player.chest(), ..Default::default() });
    for _ in 0..5 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(said(&g, "ROLO BANCROFT-FRY"), "no reaction to the reveal: {:?}", g.lines.iter().map(|l| &l.who).collect::<Vec<_>>());
    // And only once.
    let n = g.lines.iter().filter(|l| l.who == "ROLO BANCROFT-FRY").count();
    for _ in 0..30 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.lines.iter().filter(|l| l.who == "ROLO BANCROFT-FRY").count() <= n);
}

/// Someone already down on the ground at `x`.
fn downed(g: &mut Game, x: f32) -> usize {
    let gy = g.world.ground_y as f32;
    let i = g.people.spawn(Role::Civ, x, gy);
    let p = &mut g.people.list[i];
    p.ragdoll = true;
    p.down_t = 0.0;
    i
}

#[test]
fn a_maimed_survivor_bleeds_out_over_seconds_not_at_once() {
    let mut g = power_game(vec![]);
    let i = downed(&mut g, 1620.0);
    {
        let p = &mut g.people.list[i];
        p.body.sever(4);
        p.body.sever(6);
        p.bleed = 12.0;
        p.by_player = true;
    }
    let kills0 = g.stats.civ_kills;
    for _ in 0..180 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let p = &g.people.list[i];
    assert!(p.alive, "dead within three seconds of losing their legs");
    assert!(p.blood < 100.0, "no blood lost: {}", p.blood);
    let mut t = 0;
    while g.people.list[i].alive && t < 60 * 60 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
        t += 1;
    }
    assert!(!g.people.list[i].alive, "still alive after a minute without legs");
    assert!(g.stats.civ_kills > kills0, "bleeding out didn't count as your kill");
}

#[test]
fn the_legless_crawl_away_from_you() {
    let mut g = power_game(vec![]);
    let i = downed(&mut g, 1560.0);
    {
        let p = &mut g.people.list[i];
        p.body.sever(3);
        p.body.sever(5);
        p.bleed = 2.0;
    }
    for _ in 0..90 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let x0 = g.people.list[i].body.p[HEAD].x;
    for _ in 0..360 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let p = &g.people.list[i];
    assert!(p.alive, "died before crawling anywhere");
    assert!(p.body.p[HEAD].x > x0 + 12.0, "didn't crawl away: {} -> {}", x0, p.body.p[HEAD].x);
}

#[test]
fn hard_landings_break_legs_and_a_broken_leg_limps() {
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    let mut fell = Vec::new();
    for k in 0..16 {
        let i = g.people.spawn(Role::Civ, 1220.0 + k as f32 * 22.0, gy - 60.0);
        let p = &mut g.people.list[i];
        p.ragdoll = true;
        for n in 0..p.body.p.len() {
            p.body.o[n] = p.body.p[n] - vec2(0.0, 720.0) * (1.0 / 60.0);
        }
        fell.push(i);
    }
    for _ in 0..60 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let broken = fell.iter().filter(|i| g.people.list[**i].broken & 3 != 0).count();
    assert!(broken >= 3, "only {} of 16 broke a leg falling", broken);

    // Two people running from you, one with a broken leg.
    let mut g = power_game(vec![]);
    let a = g.people.spawn(Role::Civ, 1560.0, gy);
    let b = g.people.spawn(Role::Civ, 1560.0, gy);
    g.people.list[b].broken = 1;
    for i in [a, b] {
        g.people.list[i].fear = 3.0;
        g.people.list[i].act = infringe::sim::people::Act::Flee;
        g.people.list[i].t = 9.0;
        g.people.list[i].facing = 1.0;
    }
    for _ in 0..120 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let (da, db) = (g.people.list[a].x - 1560.0, g.people.list[b].x - 1560.0);
    assert!(db < da * 0.7, "the broken leg didn't slow them: {} vs {}", db, da);
}

#[test]
fn a_broken_arm_drops_the_gun() {
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    let i = g.people.spawn(Role::Police, 1640.0, gy);
    g.people.list[i].broken = 8;
    g.step(&Input { aim: g.player.chest(), ..Default::default() });
    assert!(g.people.list[i].weapon().is_none(), "shooting with a broken arm");
}

#[test]
fn a_squad_that_watches_its_own_torn_apart_breaks() {
    use infringe::sim::people::{Act, How};
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    let watchers: Vec<usize> = (0..5).map(|k| g.people.spawn(Role::Soldier, 1650.0 + k as f32 * 14.0, gy)).collect();
    let victims: Vec<usize> = (0..3).map(|k| g.people.spawn(Role::Soldier, 1570.0 + k as f32 * 12.0, gy)).collect();
    for _ in 0..10 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let guns0 = g.pickups.len();
    for v in victims {
        let at = g.people.list[v].chest();
        let mut cues = Vec::new();
        g.people.method = How::Smash;
        g.people.hurt(v, at, vec2(600.0, -200.0), 260.0, &mut g.world, &mut cues, true);
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let mut broke = [false; 5];
    for _ in 0..120 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
        for (k, i) in watchers.iter().enumerate() {
            broke[k] |= matches!(g.people.list[*i].act, Act::Surrender | Act::Flee);
        }
    }
    let n = broke.iter().filter(|b| **b).count();
    assert!(n >= 3, "only {} of 5 broke after watching three torn apart", n);
    let surrendered = watchers.iter().filter(|i| g.people.list[**i].act == Act::Surrender).count();
    if surrendered > 0 {
        assert!(g.pickups.len() > guns0, "they surrendered without dropping their guns");
    }
}

#[test]
fn a_fake_surrender_turns_on_you_when_your_back_is_turned() {
    use infringe::sim::people::Act;
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    let i = g.people.spawn(Role::Soldier, 1590.0, gy);
    {
        let p = &mut g.people.list[i];
        p.act = Act::Surrender;
        p.t = 20.0;
        p.morale = 0.0;
        p.faking = true;
    }
    // Face it: it stays down.
    for _ in 0..90 {
        g.step(&Input { right: false, aim: g.player.chest() + vec2(100.0, 0.0), ..Default::default() });
        g.player.facing = 1.0;
    }
    assert_eq!(g.people.list[i].act, Act::Surrender, "it got up while you watched");
    // Turn away.
    let mut turned = false;
    for _ in 0..180 {
        g.player.facing = -1.0;
        g.step(&Input { aim: g.player.chest() - vec2(100.0, 0.0), ..Default::default() });
        g.player.facing = -1.0;
        turned |= g.people.list[i].act != Act::Surrender;
    }
    assert!(turned, "the fake never turned on you");
    assert!(g.people.list[i].weapon().is_some(), "it turned without a gun");
}

#[test]
fn killing_someone_who_surrendered_is_an_execution() {
    use infringe::sim::people::{Act, How};
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    let i = g.people.spawn(Role::Police, 1560.0, gy);
    g.people.list[i].act = Act::Surrender;
    let at = g.people.list[i].chest();
    let mut cues = Vec::new();
    g.people.method = How::Punch;
    g.people.hurt(i, at, vec2(100.0, 0.0), 200.0, &mut g.world, &mut cues, true);
    assert_eq!(g.people.list[i].how, How::Execution);
}

#[test]
fn a_flashbang_blinds_you_if_you_can_see_it_and_not_through_a_wall() {
    let mut g = power_game(vec![]);
    let at = g.player.chest() + vec2(70.0, -10.0);
    g.flashbang(at);
    for _ in 0..90 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
        if g.blind > 0.0 {
            break;
        }
    }
    assert!(g.blind > 0.5, "not blinded by a flashbang in the open: {}", g.blind);
    for _ in 0..400 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.blind <= 0.0, "still blind after seven seconds");

    let mut g = power_game(vec![]);
    let gy = g.world.ground_y;
    for x in 1530..1540 {
        for y in gy - 120..gy {
            g.world.set(x, y, BRICK);
        }
    }
    let at = g.player.chest() + vec2(80.0, 0.0);
    g.flashbang(at);
    for _ in 0..120 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.blind <= 0.0, "blinded through a brick wall");
}

#[test]
fn swinging_a_body_clubs_everyone_in_the_arc_and_wears_the_body_out() {
    use infringe::sim::player::Held;
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    let held = grab_someone(&mut g);
    let victims: Vec<usize> = (0..2).map(|k| g.people.spawn(Role::Soldier, g.player.chest().x + 24.0 + k as f32 * 8.0, gy)).collect();
    let aim = g.player.chest() + vec2(80.0, 0.0);
    for _ in 0..3 {
        g.step(&Input { aim, ..Default::default() });
    }
    g.step(&Input { punch_p: true, aim, ..Default::default() });
    for _ in 0..30 {
        g.step(&Input { aim, ..Default::default() });
    }
    assert!(matches!(g.player.held, Held::Person(_)), "the swing let go of them");
    let hit = victims.iter().filter(|i| !g.people.list[**i].standing() || g.people.list[**i].hp < 100.0).count();
    assert!(hit >= 1, "the swing hit nobody");
    // Keep swinging: the body comes apart in your hands.
    for _ in 0..6 {
        g.step(&Input { punch_p: true, aim, ..Default::default() });
        for _ in 0..30 {
            g.step(&Input { aim, ..Default::default() });
        }
    }
    assert!(!g.people.list[held].alive, "still alive after six swings");
    assert!(matches!(g.player.held, Held::None), "still holding what's left");
}

#[test]
fn a_lamp_post_comes_up_as_a_club_and_goes_out_as_a_spear() {
    use infringe::sim::player::Held;
    let mut g = game(3000);
    let x = lamp_post(&g, 900.0);
    let gy = g.world.ground_y;
    // Clear round it, and stand beside it.
    for xx in x - 200..x + 300 {
        if (xx - x).abs() > 8 {
            for y in gy - 120..gy {
                g.world.set(xx, y, AIR);
            }
        }
    }
    g.people.list.retain(|p| (p.x as i32 - x).abs() > 320);
    g.vehicles.list.clear();
    g.player.m.pos = vec2(x as f32 - 10.0, gy as f32);
    g.player.disguised = false;
    for _ in 0..20 {
        g.step(&Input { aim: g.player.chest() + vec2(40.0, 0.0), ..Default::default() });
    }
    g.step(&Input { grab_p: true, aim: g.player.chest() + vec2(40.0, 0.0), ..Default::default() });
    for _ in 0..3 {
        g.step(&Input { aim: g.player.chest() + vec2(40.0, 0.0), ..Default::default() });
    }
    assert!(matches!(g.player.held, Held::Club { .. }), "didn't take the post: {:?}", g.player.held);
    assert!((gy - 50..gy - 10).all(|y| g.world.get(x, y) != POST), "the post is still standing");
    // Swing it into a soldier.
    let s = g.people.spawn(Role::Soldier, g.player.chest().x + 30.0, gy as f32);
    let aim = g.player.chest() + vec2(80.0, 0.0);
    g.step(&Input { punch_p: true, aim, ..Default::default() });
    for _ in 0..30 {
        g.step(&Input { aim, ..Default::default() });
    }
    let p = &g.people.list[s];
    assert!(!p.standing() || p.hp < 100.0, "the post didn't connect");
    // Throw it: someone further off is run through.
    let t = g.people.spawn(Role::Soldier, g.player.chest().x + 160.0, gy as f32);
    for _ in 0..30 {
        g.step(&Input { aim, ..Default::default() });
    }
    let aim = g.people.list[t].chest();
    g.step(&Input { grab_p: true, aim, ..Default::default() });
    for _ in 0..60 {
        g.step(&Input { aim, ..Default::default() });
    }
    assert!(matches!(g.player.held, Held::None));
    assert!(!g.people.list[t].alive, "the thrown post missed or didn't kill");
}

#[test]
fn a_filmer_posts_the_clip_unless_you_get_to_them_first() {
    use infringe::sim::people::Act;
    let film = |g: &mut Game| {
        let gy = g.world.ground_y as f32;
        let i = g.people.spawn(Role::Civ, 1680.0, gy);
        let p = &mut g.people.list[i];
        p.act = Act::Film;
        p.t = 20.0;
        p.film_k = 0.0;
        p.fear = 1.0;
        i
    };
    let mut g = power_game(vec![]);
    let i = film(&mut g);
    let heat0 = g.heat.points;
    for _ in 0..360 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.people.list[i].alive);
    assert!(!g.feed.is_empty(), "six seconds of footage and nothing posted");
    assert!(g.heat.points > heat0, "a posted clip didn't raise the heat");
    for _ in 0..120 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.stats.views > 0.0, "nobody watched it");

    // Get to them first: nothing goes up.
    let mut g = power_game(vec![]);
    let i = film(&mut g);
    for _ in 0..60 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    let at = g.people.list[i].chest();
    let mut cues = Vec::new();
    g.people.hurt(i, at, vec2(300.0, 0.0), 200.0, &mut g.world, &mut cues, true);
    for _ in 0..360 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert!(g.feed.is_empty(), "a dead filmer posted");
}

// ---- round seven: the second look

/// Step with nothing pressed, aiming at `aim` from the chest.
fn idle(g: &mut Game, n: usize, aim: Vec2) {
    for _ in 0..n {
        g.step(&Input { aim: g.player.chest() + aim, ..Default::default() });
    }
}

#[test]
fn grabbing_at_a_bench_leaves_the_bench_alone() {
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y;
    for x in 1510..1512 {
        for y in gy - 5..gy {
            g.world.set(x, y, POST);
        }
    }
    g.people.list.clear();
    g.step(&Input { grab_p: true, aim: g.player.chest() + vec2(40.0, 0.0), ..Default::default() });
    idle(&mut g, 2, vec2(40.0, 0.0));
    assert_eq!(count(&g.world, POST, 1505, 1520), 10, "a failed grab tore the bench up");
    assert_eq!(g.player.held, infringe::sim::player::Held::None);
}

#[test]
fn a_lamp_goes_dark_when_its_head_is_gone() {
    let mut g = game(3000);
    let x = lamp_post(&g, 900.0);
    let lp = *g.lamps.iter().min_by(|a, b| (a.x - x as f32).abs().total_cmp(&(b.x - x as f32).abs())).unwrap();
    assert!(g.lamp_lit(lp), "a whole lamp isn't lit");
    for xx in x - 14..x + 14 {
        for y in lp.y as i32 - 10..lp.y as i32 + 10 {
            g.world.set(xx, y, AIR);
        }
    }
    assert!(!g.lamp_lit(lp), "a lamp with no head still shines");
}

#[test]
fn a_squad_on_its_knees_does_not_hold_off_reinforcements() {
    use infringe::sim::people::Act;
    let run = |kneel: bool| {
        let mut g = power_game(vec![]);
        let gy = g.world.ground_y as f32;
        g.people.list.retain(|p| p.role == Role::Civ);
        for k in 0..14 {
            let i = g.people.spawn(Role::Police, 1560.0 + k as f32 * 9.0, gy);
            if kneel {
                let p = &mut g.people.list[i];
                p.act = Act::Surrender;
                p.t = 60.0;
                p.disarmed = true;
            }
        }
        g.difficulty = 1;
        g.events = true;
        for _ in 0..400 {
            g.player.hp = g.player.max_hp;
            g.heat.points = 60.0;
            let at = g.player.chest();
            g.heat.seen(at);
            g.step(&Input { aim: at, ..Default::default() });
        }
        g.vehicles.list.iter().filter(|v| v.kind == infringe::sim::vehicles::VKind::Police).count()
    };
    assert_eq!(run(false), 0, "more were sent while a full squad was on you");
    assert!(run(true) > 0, "nobody came because the kneeling were counted");
}

#[test]
fn a_swing_sends_them_away_from_you_even_up_close() {
    use infringe::sim::player::Held;
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    g.people.list.clear();
    g.player.held = Held::Club { hp: 7 };
    // One nearer you than the middle of the swing, one beyond it.
    let near = g.people.spawn(Role::Soldier, 1516.0, gy);
    let far = g.people.spawn(Role::Soldier, 1552.0, gy);
    let aim = vec2(80.0, 0.0);
    g.player.facing = 1.0;
    g.step(&Input { punch_p: true, aim: g.player.chest() + aim, ..Default::default() });
    idle(&mut g, 40, aim);
    let x = |g: &Game, i: usize| g.people.list[i].body.center().x;
    assert!(x(&g, near) > 1535.0, "the near one wasn't batted away: {}", x(&g, near));
    assert!(x(&g, far) > 1575.0, "the far one wasn't batted away: {}", x(&g, far));
}

#[test]
fn a_fresh_body_has_all_its_swings() {
    use infringe::sim::player::Held;
    let mut g = power_game(vec![]);
    grab_someone(&mut g);
    let aim = vec2(80.0, 0.0);
    for _ in 0..3 {
        g.step(&Input { punch_p: true, aim: g.player.chest() + aim, ..Default::default() });
        idle(&mut g, 30, aim);
    }
    // Throw it, and take another.
    g.step(&Input { grab_p: true, aim: g.player.chest() + aim, ..Default::default() });
    idle(&mut g, 40, aim);
    g.people.list.clear();
    grab_someone(&mut g);
    g.step(&Input { punch_p: true, aim: g.player.chest() + aim, ..Default::default() });
    idle(&mut g, 30, aim);
    assert!(matches!(g.player.held, Held::Person(_)), "the second body wore out on the first one's swings");
}

/// Put a post in hand and throw it flat to the right.
fn throw_post(g: &mut Game) {
    g.player.held = infringe::sim::player::Held::Club { hp: 7 };
    g.player.facing = 1.0;
    let aim = vec2(100.0, 0.0);
    idle(g, 2, aim);
    g.step(&Input { grab_p: true, aim: g.player.chest() + aim, ..Default::default() });
}

#[test]
fn a_thrown_post_carries_people_into_the_wall_and_pins_them_there() {
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y;
    g.people.list.clear();
    for x in 1720..1732 {
        for y in gy - 90..gy {
            g.world.set(x, y, CONCRETE);
        }
    }
    let a = g.people.spawn(Role::Soldier, 1580.0, gy as f32);
    let b = g.people.spawn(Role::Soldier, 1620.0, gy as f32);
    throw_post(&mut g);
    idle(&mut g, 90, vec2(100.0, 0.0));
    for i in [a, b] {
        let p = &g.people.list[i];
        assert!(p.pin.is_some(), "not on the post: x {}", p.body.center().x);
        let c = p.body.p[infringe::sim::body::CHEST];
        assert!(c.x > 1685.0, "not carried to the wall: {}", c.x);
        assert!(c.y < gy as f32 - 12.0, "slid to the floor: {}", c.y);
        assert!(!p.body.cut.iter().any(|c| *c), "burst instead of run through");
    }
    // Take the post away and they drop.
    for x in 1660..1720 {
        for y in gy - 90..gy {
            if g.world.get(x, y) == POST {
                g.world.set(x, y, AIR);
            }
        }
    }
    idle(&mut g, 90, vec2(100.0, 0.0));
    assert!(g.people.list[a].pin.is_none());
    assert!(g.people.list[a].body.center().y > gy as f32 - 14.0, "still hanging in the air");
}

#[test]
fn a_thrown_post_hits_supes_and_aircraft() {
    use infringe::sim::rival::RKind;
    use infringe::sim::vehicles::{VKind, VState};
    let mut g = power_game(vec![]);
    g.people.list.clear();
    let gy = g.world.ground_y as f32;
    let r = g.spawn_rival_at(RKind::Bulwark, vec2(1600.0, gy));
    g.rivals[r].m.pos = vec2(1600.0, gy);
    idle(&mut g, 1, vec2(100.0, 0.0));
    let hp = g.rivals[r].hp;
    throw_post(&mut g);
    idle(&mut g, 12, vec2(100.0, 0.0));
    assert!(g.rivals[r].hp < hp - 5.0, "went straight through a supe: {} of {}", g.rivals[r].hp, hp);
    g.rivals.clear();
    let c = g.player.chest();
    let v = g.vehicles.spawn(VKind::Heli, c.x + 120.0, c.y, 1.0);
    g.vehicles.list[v].state = VState::Drive;
    g.vehicles.list[v].pos.y = c.y + 6.0;
    let hp = g.vehicles.list[v].hp;
    throw_post(&mut g);
    idle(&mut g, 12, vec2(100.0, 0.0));
    assert!(g.vehicles.list[v].hp < hp, "went straight through a helicopter");
}

#[test]
fn a_fake_reaches_first_and_thinks_better_of_it_if_you_turn_round() {
    use infringe::sim::people::{Act, Weapon};
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    g.people.list.clear();
    let i = g.people.spawn(Role::Soldier, 1590.0, gy);
    {
        let p = &mut g.people.list[i];
        p.act = Act::Surrender;
        p.t = 20.0;
        p.morale = 0.0;
        p.faking = true;
        p.disarmed = true;
    }
    let look = |g: &mut Game, f: f32| {
        g.player.facing = f;
        g.step(&Input { aim: g.player.chest() + vec2(f * 100.0, 0.0), ..Default::default() });
        g.player.facing = f;
    };
    let mut n = 0;
    while !g.people.list[i].reaching && n < 120 {
        look(&mut g, -1.0);
        n += 1;
    }
    assert!(g.people.list[i].reaching, "never reached for it");
    assert_eq!(g.people.list[i].act, Act::Surrender, "no warning before it turned");
    // Look back at it: hands up again.
    for _ in 0..6 {
        look(&mut g, 1.0);
    }
    assert!(!g.people.list[i].reaching, "carried on reaching while you watched");
    for _ in 0..90 {
        look(&mut g, 1.0);
    }
    assert_eq!(g.people.list[i].act, Act::Surrender);
    // Turn away for good: it draws a pistol, not the rifle it dropped.
    for _ in 0..90 {
        look(&mut g, -1.0);
    }
    assert_eq!(g.people.list[i].weapon(), Some(Weapon::Pistol));
}

#[test]
fn you_can_absorb_a_supe_with_a_post_in_your_hand() {
    use infringe::sim::player::Held;
    use infringe::sim::rival::{RKind, RState};
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    let r = g.spawn_rival_at(RKind::Bulwark, vec2(1520.0, gy));
    g.rivals[r].m.pos = vec2(1520.0, gy);
    g.rivals[r].state = RState::Broken;
    g.player.held = Held::Club { hp: 5 };
    g.step(&Input { use_p: true, aim: g.player.chest(), ..Default::default() });
    assert!(g.finisher.is_some(), "E did nothing with a post in hand");
    assert_eq!(g.player.held, Held::None);
}

#[test]
fn someone_who_lost_an_arm_gets_up_and_the_arm_stays_where_it_fell() {
    let mut g = power_game(vec![]);
    g.people.list.clear();
    let i = downed(&mut g, 1640.0);
    g.people.list[i].body.sever(9);
    g.people.list[i].bleed = 5.0;
    let mut up = false;
    for _ in 0..300 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
        up |= g.people.list[i].standing();
    }
    assert!(up, "an arm short, and still on the floor");
    assert!(g.people.list[i].body.lost[9] && g.people.list[i].body.lost[10], "the arm came back up with them");
    assert_eq!(g.people.limbs.len(), 1, "no arm left on the road");
    // A lost leg still keeps you down.
    let j = downed(&mut g, 1700.0);
    g.people.list[j].body.sever(5);
    for _ in 0..240 {
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
        assert!(!g.people.list[j].standing(), "stood up on one leg");
    }
}

#[test]
fn the_disarmed_go_back_for_a_gun() {
    use infringe::sim::game::Pickup;
    use infringe::sim::people::Weapon;
    let mut g = power_game(vec![]);
    let gy = g.world.ground_y as f32;
    g.people.list.clear();
    let i = g.people.spawn(Role::Armed, 1760.0, gy);
    g.people.list[i].disarmed = true;
    g.pickups.push(Pickup { pos: vec2(1810.0, gy - 4.0), vel: Vec2::ZERO, weapon: Weapon::Pistol, ammo: 12 });
    for _ in 0..300 {
        g.player.hp = g.player.max_hp;
        g.step(&Input { aim: g.player.chest(), ..Default::default() });
    }
    assert_eq!(g.people.list[i].weapon(), Some(Weapon::Pistol), "left it lying there");
    assert!(g.pickups.is_empty());
}

/// A blow to a limb wrecks the limb, not the life: most people it takes an arm or a leg from are
/// still there afterwards, bleeding.
#[test]
fn a_limb_blow_takes_the_limb_not_the_life() {
    let mut g = power_game(vec![]);
    let (mut lost, mut lived) = (0, 0);
    let x0 = g.player.m.pos.x + 200.0;
    for k in 0..60 {
        g.people.spawn(Role::Civ, x0 + k as f32 * 12.0, g.world.ground_y as f32);
        let i = g.people.list.len() - 1;
        let hand = g.people.list[i].body.p[g.people.list[i].body.ends[10].1];
        g.people.hurt(i, hand, vec2(500.0, -90.0), 60.0, &mut g.world, &mut Vec::new(), true);
        let p = &g.people.list[i];
        if p.body.cut[7..].iter().any(|c| *c) || p.broken & 12 != 0 {
            lost += 1;
            lived += p.alive as u32;
        }
    }
    assert!(lost > 15, "limbs do go: {lost}");
    assert!(lived * 10 >= lost * 9, "and their owners live to see it: {lived} of {lost}");
}

/// Seeing one of their own torn up costs a squad its nerve even when nobody has died.
#[test]
fn watching_a_maiming_shakes_the_squad() {
    let mut g = power_game(vec![]);
    let x = g.player.m.pos.x + 120.0;
    let gy = g.world.ground_y as f32;
    g.people.list.clear();
    g.people.spawn(Role::Soldier, x, gy);
    g.people.spawn(Role::Soldier, x + 60.0, gy);
    let before = g.people.list[1].morale;
    g.people.list[0].hp = 1000.0;
    for _ in 0..20 {
        let hand = g.people.list[0].body.p[g.people.list[0].body.ends[10].1];
        g.people.hurt(0, hand, vec2(300.0, 0.0), 80.0, &mut g.world, &mut Vec::new(), true);
        if g.people.list[0].body.cut[7..].iter().any(|c| *c) {
            break;
        }
    }
    assert!(g.people.list[0].alive);
    idle(&mut g, 2, vec2(60.0, 0.0));
    assert!(g.people.list[1].morale < before - 0.1, "{} from {}", g.people.list[1].morale, before);
}

/// The numbers from `--balance`, held loosely: a plain brawl shows the injuries and the surrenders
/// without either taking over.
#[test]
fn a_brawl_shows_every_system() {
    // Enough of them that a handful of events can't decide it.
    let b = infringe::shots::brawls(12, 90);
    assert!(b.maimed_per_min > 1.0, "{b:?}");
    assert!(b.lingered_per_min > 0.5, "{b:?}");
    assert!((0.05..0.45).contains(&b.knelt), "{b:?}");
}

/// Once an arm's off, what happens to it is no concern of its owner's.
#[test]
fn a_severed_arm_cannot_hurt_its_owner() {
    let mut g = power_game(vec![]);
    let (x, gy) = (g.player.m.pos.x + 300.0, g.world.ground_y as f32);
    g.people.list.clear();
    g.people.spawn(Role::Civ, x, gy);
    let p = &mut g.people.list[0];
    assert!(p.body.sever(9));
    p.ragdoll = true;
    let hand = p.body.ends[10].1;
    assert!(!p.body.attached(hand) && p.body.attached(0) && p.body.attached(p.body.ends[7].1));
    for k in [p.body.ends[9].0, p.body.ends[9].1, hand] {
        p.body.p[k] += vec2(30.0, -10.0);
        p.body.o[k] = p.body.p[k] - vec2(0.0, 1400.0) * infringe::DT;
    }
    let (hp, at) = (p.hp, p.body.p[hand]);
    // Hit it where it is, and let it hit the road.
    g.people.hurt(0, at, vec2(400.0, 0.0), 60.0, &mut g.world, &mut Vec::new(), true);
    idle(&mut g, 20, vec2(60.0, 0.0));
    let p = &g.people.list[0];
    assert!(p.alive && p.hp > hp - 10.0, "hp {} from {hp}", p.hp);
}

/// The clip says what was in it.
#[test]
fn the_feed_captions_what_it_saw() {
    let mut g = power_game(vec![]);
    let plain: Vec<&str> = (0..40).map(|k| g.caption(k)).collect();
    assert!(!plain.iter().any(|c| c.contains("LAMP POST") || c.contains("FLY") || c.contains("ATE")), "nothing it didn't see: {plain:?}");
    g.player.held = infringe::sim::player::Held::Club { hp: 5 };
    assert!((0..40).any(|k| g.caption(k).contains("LAMP POST")));
}
