//! Strangers, organs, trophies and the town's memory: `cargo test --release --test life`.

use infringe::sim::body::CHEST;
use infringe::sim::directive::directives;
use infringe::sim::game::{Game, GameCfg, Proj, ProjK};
use infringe::sim::gen::District;
use infringe::sim::life::diet::{Organ, FULL};
use infringe::sim::life::memory::{self, MarkK, TownMemory};
use infringe::sim::life::strangers::{pose_of, script, scripts, PropK, DOES, WHENS};
use infringe::sim::life::{settle, Dress, LifeCfg};
use infringe::sim::people::{Act, How, Role};
use infringe::sim::player::{Held, Input, PState};
use infringe::sim::profile::Profile;
use infringe::sim::rival::RKind;
use macroquad::math::vec2;

fn cfg(d: District) -> GameCfg {
    GameCfg { seed: 7, width: d.width(), district: d, hour: 14.0, disguised: true, events: false, tips: !0, ..Default::default() }
}

fn idle(g: &Game) -> Input {
    Input { aim: g.player.chest() + vec2(60.0 * g.player.facing, 0.0), ..Default::default() }
}

fn run(g: &mut Game, secs: f32) {
    for _ in 0..(secs * 60.0) as u32 {
        let i = idle(g);
        g.step(&i);
    }
}

#[test]
fn every_scene_is_spelled_right() {
    let ss = scripts();
    assert!(ss.iter().filter(|s| s.needs.is_none()).count() >= 14, "only {} to start with", ss.len());
    let flags: Vec<String> = ss.iter().flat_map(|s| s.beats.iter().flat_map(|b| b.offers.iter().chain(b.on.iter()).flatten()).chain(s.always.iter().flatten())).filter_map(|e| e.strip_prefix("flag:").map(String::from)).collect();
    for s in ss {
        assert!(["street", "town", "any"].contains(&s.place.as_str()), "{}", s.id);
        assert!(["", "night", "day", "wanted"].contains(&s.when.as_str()), "{}", s.id);
        if let Some(n) = &s.needs {
            assert!(flags.contains(n), "{}: nothing ever sets {}", s.id, n);
        }
        let who = |w: &str| s.cast.iter().any(|c| c.id == w);
        let prop = |w: &str| PropK::from_id(w).is_some() && s.props.iter().any(|p| p.0 == w);
        for c in s.cast.iter() {
            assert!(Dress::from_id(&c.dress).is_some(), "{}: dress {}", s.id, c.dress);
            assert!(pose_of(&c.pose).is_some(), "{}: pose {}", s.id, c.pose);
            assert!(c.coat.is_empty() || u32::from_str_radix(&c.coat, 16).is_ok());
            assert!(["", "police", "netter", "sonic", "believer"].contains(&c.role.as_str()));
        }
        for p in s.props.iter() {
            assert!(PropK::from_id(&p.0).is_some(), "{}: prop {}", s.id, p.0);
        }
        let does = |e: &str| {
            let mut it = e.splitn(3, ':');
            let (v, a, b) = (it.next().unwrap(), it.next().unwrap_or(""), it.next().unwrap_or(""));
            assert!(DOES.contains(&v), "{}: can't do {}", s.id, e);
            match v {
                "say" => assert!((who(a) || prop(a)) && !b.is_empty() && b.len() < 90, "{}: {}", s.id, e),
                "pose" | "face" | "walk" | "run" | "follow" | "convert" | "fall" | "enter" => {
                    assert!(who(a), "{}: {}", s.id, e);
                    assert!(v != "pose" || pose_of(b).is_some(), "{}: {}", s.id, e);
                }
                "free" => assert!(a == "all" || who(a), "{}: {}", s.id, e),
                "open" | "drive" => assert!(prop(a), "{}: {}", s.id, e),
                "organ" => assert!(Organ::from_id(a).is_some(), "{}: {}", s.id, e),
                "go" => assert!(s.beats.iter().any(|x| x.id == a), "{}: no beat {}", s.id, a),
                "coat" => assert!(u32::from_str_radix(a, 16).is_ok()),
                "souls" | "heat" | "hide" | "feed" | "heal" | "style" => assert!(a.parse::<f32>().is_ok(), "{}: {}", s.id, e),
                _ => {}
            }
        };
        assert!(s.beats.iter().flat_map(|b| b.offers.iter().chain(b.on.iter()).flatten()).any(|e| e.starts_with("end:")), "{} never ends", s.id);
        for b in s.beats.iter() {
            for (w, t) in b.say.iter() {
                assert!((who(w) || prop(w)) && t.len() < 90, "{}: {} says {}", s.id, w, t);
            }
            for o in b.offers.iter() {
                assert!(who(&o[0]) || prop(&o[0]), "{}: offer from {}", s.id, o[0]);
                assert!(["", "coat", "claws"].contains(&o[2].as_str()) && o.len() > 3 && o[1].len() < 30, "{}: {:?}", s.id, o);
                o[3..].iter().for_each(|e| does(e));
            }
            for on in b.on.iter().chain(s.always.iter()) {
                let (w, a) = on[0].split_once(':').unwrap_or((&on[0], ""));
                assert!(WHENS.contains(&w), "{}: when {}", s.id, on[0]);
                match w {
                    "hurt" | "kill" | "eat" | "gone" => assert!(a.is_empty() || who(a), "{}: {}", s.id, on[0]),
                    "wait" => assert!(a.parse::<f32>().is_ok()),
                    "broke" => assert!(prop(a)),
                    "near" => assert!(["", "coat", "claws"].contains(&a)),
                    _ => assert!(a.is_empty()),
                }
                on[1..].iter().for_each(|e| does(e));
            }
        }
    }
}

/// How somebody might go about it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hand {
    /// In your coat, saying yes to whatever's offered.
    Polite,
    /// The coat comes off, then yes.
    Claws,
    /// Fists, at whoever's nearest.
    Fists,
    /// Dinner.
    Hungry,
    /// Stand and watch.
    Watch,
    /// Listen, then go.
    Leave,
}

fn play(id: &str, hand: Hand, seed: u64) -> Game {
    let night = script(id).unwrap().when == "night";
    let mut g = Game::new(GameCfg { seed, hour: if night { 22.0 } else { 14.0 }, disguised: !matches!(hand, Hand::Fists | Hand::Hungry), ..cfg(District::High) });
    g.player.max_hp = 50_000.0;
    g.player.hp = 50_000.0;
    let x = g.player.m.pos.x + 150.0;
    assert!(g.stage_scene(id, x, 1.0), "{} wouldn't start", id);
    for t in 0..60 * 140u32 {
        let c = g.player.chest();
        let mut i = idle(&g);
        if let Some(sc) = &g.life.scene {
            let cast: Vec<_> = sc.ids.iter().filter_map(|id| g.people.list.iter().find(|p| p.id == *id)).filter(|p| p.alive).map(|p| p.body.p[CHEST]).collect();
            let near = cast.iter().copied().min_by(|a, b| (*a - c).length().total_cmp(&(*b - c).length()));
            let goal = match hand {
                Hand::Fists | Hand::Hungry => near.map(|n| n.x).unwrap_or(sc.at.x),
                Hand::Leave if t > 500 => c.x - 200.0,
                _ => {
                    // To whoever's offering, or into earshot.
                    let b = &sc.s.beats[sc.beat];
                    let k = b.offers.iter().find(|o| o[2] == "" || (o[2] == "coat") == g.player.disguised).and_then(|o| {
                        sc.s.cast.iter().position(|c| c.id == o[0]).and_then(|k| g.people.list.iter().find(|p| p.id == sc.ids[k] && p.alive)).map(|p| p.x).or_else(|| sc.props.iter().map(|i| &g.life.props[*i]).find(|p| Some(p.k) == PropK::from_id(&o[0])).map(|p| p.at.x))
                    });
                    if hand == Hand::Watch { sc.at.x - 60.0 } else { k.unwrap_or(sc.at.x - 30.0) }
                }
            };
            let d = goal - c.x;
            i.right = d > 6.0;
            i.left = d < -6.0;
            i.disguise_p = hand == Hand::Claws && t == 240;
            i.use_p = (hand == Hand::Polite || hand == Hand::Claws && t > 240) && g.life.offer.is_some() && t % 60 == 0;
            if let (Some(n), true) = (near, matches!(hand, Hand::Fists | Hand::Hungry)) {
                i.aim = n;
                if hand == Hand::Fists {
                    i.punch_p = (n - c).length() < 34.0 && t % 11 == 0;
                } else if g.player.held == Held::None {
                    i.grab_p = (n - c).length() < 26.0 && t % 20 == 0;
                } else {
                    i.use_p = t % 24 == 0;
                }
            }
        }
        g.step(&i);
        g.cues.clear();
        if g.life.scene.is_none() {
            return g;
        }
    }
    panic!("{} ({:?}, seed {}) never ended: stuck in '{}'", id, hand, seed, g.life.scene.as_ref().unwrap().beat_id());
}

#[test]
fn every_scene_starts_runs_and_ends_whatever_you_do() {
    use Hand::*;
    let outs = std::sync::Mutex::new(std::collections::BTreeMap::<String, Vec<String>>::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(sc) = scripts().get(k) else { return };
                for (n, hand) in [Polite, Claws, Fists, Hungry, Watch, Leave].into_iter().enumerate() {
                    for seed in [3 + n as u64, 40 + n as u64] {
                        let g = play(&sc.id, hand, seed);
                        let mine: Vec<_> = g.life.met.iter().filter(|m| m.0 == sc.id).collect();
                        assert_eq!(mine.len(), 1, "{} {:?}: {:?}", sc.id, hand, g.life.met);
                        outs.lock().unwrap().entry(sc.id.clone()).or_default().push(format!("{:?}: {}", hand, mine[0].1));
                    }
                }
            });
        }
    });
    for (id, v) in outs.into_inner().unwrap() {
        println!("{}: {}", id, v.join(" | "));
        let mut o: Vec<&str> = v.iter().map(|s| s.split_once(": ").unwrap().1).collect();
        o.sort();
        o.dedup();
        assert!(o.len() >= if id == "duel" { 2 } else { 3 }, "{}: it always comes out as {:?}", id, o);
    }
}

#[test]
fn a_walk_through_town_meets_people_never_twice_and_never_in_view() {
    let mut met = 0;
    for (seed, d) in [(1, District::High), (2, District::Estate), (3, District::Seafront), (4, District::Moor), (5, District::Civic)] {
        let mut g = Game::new(GameCfg { seed, hour: if seed % 2 == 0 { 22.0 } else { 14.0 }, events: true, ..cfg(d) });
        g.vehicles.list.clear();
        let mut had = false;
        let mut stuck = 0;
        for t in 0..60 * 330 {
            stuck = if g.player.m.vel.x.abs() < 5.0 { stuck + 1 } else { 0 };
            let jump = stuck > 60;
            if stuck > 80 {
                stuck = 0;
            }
            // To the end of the road, and back.
            let way = g.road.1.min(g.world.w as f32) - 500.0 > 72.0 * t as f32 / 60.0;
            let i = Input { right: way, left: !way, jump_p: jump && stuck == 61, jump_h: jump, ..idle(&g) };
            g.player.hp = g.player.max_hp;
            g.step(&i);
            g.cues.clear();
            if let Some(sc) = &g.life.scene {
                if !had {
                    assert!((sc.at.x - g.cam.x).abs() > 340.0, "{} started in front of you", sc.s.id);
                    assert!(g.heat.stars == 0 || sc.s.when == "wanted", "{} at {} stars", sc.s.id, g.heat.stars);
                }
                had = true;
            } else {
                had = false;
            }
        }
        let mut u = g.life.met.iter().map(|m| m.0.clone()).collect::<Vec<_>>();
        println!("{:?}: {:?}", d, g.life.met);
        let n = u.len();
        u.sort();
        u.dedup();
        assert_eq!(n, u.len(), "met somebody twice: {:?}", g.life.met);
        met += n;
    }
    assert!(met >= 10, "only {} scenes in five walks", met);
}

#[test]
fn scenes_keep_out_of_the_way_of_jobs_and_fights() {
    // A job in parts, and the first minute and a half of it: nobody.
    for id in ["landfall", "the_party"] {
        let d = directives().into_iter().find(|d| d.id == id && !d.stages.is_empty()).unwrap();
        let di = District::from_str(&d.district);
        let mut g = Game::new(GameCfg { hour: d.hour, directive: Some(d), events: true, ..cfg(di) });
        for _ in 0..60 * 90 {
            let i = Input { right: true, ..idle(&g) };
            g.player.hp = g.player.max_hp;
            g.step(&i);
            assert!(g.life.scene.is_none());
        }
    }
    // A fight going on: nobody. Then it's over, and somebody.
    let mut g = Game::new(GameCfg { events: true, ..cfg(District::High) });
    g.spawn_rival(RKind::Blitz);
    for _ in 0..60 * 60 {
        g.player.hp = g.player.max_hp;
        let i = idle(&g);
        g.step(&i);
        assert!(g.life.scene.is_none(), "a stranger wandered into a supe fight");
    }
    // One that starts when a scene's on ends the scene, and lets them go.
    let mut g = Game::new(cfg(District::High));
    let x = g.player.m.pos.x + 60.0;
    g.stage_scene("wedding", x, 1.0);
    run(&mut g, 2.0);
    assert!(g.life.scene.as_ref().unwrap().met);
    g.spawn_rival(RKind::Blitz);
    run(&mut g, 0.5);
    assert!(g.life.scene.is_none());
    assert!(g.people.list.iter().all(|p| p.part.is_none()));
    // A riot's the same.
    let mut g = Game::new(cfg(District::High));
    let at = g.player.m.pos;
    g.stage_scene("busker", at.x + 60.0, 1.0);
    g.start_riot(at + vec2(300.0, 0.0), 12);
    run(&mut g, 0.5);
    assert!(g.life.scene.is_none());
}

#[test]
fn e_belongs_to_whoever_is_offering() {
    // The constable would lose his gun to E: with a deal on the table, E takes the deal.
    let mut g = Game::new(GameCfg { hour: 22.0, ..cfg(District::High) });
    let x = g.player.m.pos.x + 20.0;
    g.stage_scene("officer", x, 1.0);
    for _ in 0..60 * 8 {
        let i = idle(&g);
        g.step(&i);
        if g.life.offer.is_some() {
            break;
        }
    }
    let i = Input { use_p: true, ..idle(&g) };
    g.step(&i);
    assert!(g.player.gun.is_none(), "snatched his gun instead");
    assert!(g.life.flags.contains(&("officer".into(), "dealt".into())));
    assert!(g.life.cover > 80.0);
    assert_eq!(g.player.coat, 0x3a5a8a);
}

#[test]
fn strangers_remember_how_you_left_it() {
    let g = play("robber", Hand::Polite, 5);
    let mut p = Profile::default();
    settle(&mut p, &g);
    assert_eq!(p.memory_people.get("robber").map(|s| s.as_str()), Some("spared"));
    let p: Profile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    // He turns up again within a few nights; the robbery doesn't.
    let mut back = false;
    for seed in 0..8 {
        let mut g = Game::new(GameCfg { seed, hour: 22.0, events: true, life: LifeCfg::from_profile(&p, District::High), ..cfg(District::High) });
        for _ in 0..60 * 26 {
            let i = Input { right: true, ..idle(&g) };
            g.step(&i);
            if let Some(s) = &g.life.scene {
                assert_ne!(s.s.id, "robber");
                back |= s.s.id == "robber_2";
                break;
            }
        }
    }
    assert!(back, "the robber never came back");
}

// ---------------------------------------------------------------- the diet

fn eat(g: &mut Game, role: Role, dress: Dress) {
    let at = g.player.m.pos;
    g.people.list.retain(|p| (p.x - at.x).abs() > 80.0);
    run(g, 0.8);
    let i = g.people.spawn(role, at.x + 12.0 * g.player.facing, at.y);
    g.people.list[i].dress = dress;
    for t in 0..70 {
        let inp = Input { grab_p: t == 2, use_p: t == 14, ..idle(g) };
        g.step(&inp);
    }
}

#[test]
fn three_organs_the_newest_pushes_out_the_oldest() {
    let mut g = Game::new(GameCfg { disguised: false, ..cfg(District::High) });
    eat(&mut g, Role::Soldier, Dress::Plain);
    assert_eq!(g.life.organs, vec![Organ::Soldier]);
    let base = Game::new(cfg(District::High)).player.mods.bullet;
    assert!(g.player.mods.bullet < base * 0.5);
    eat(&mut g, Role::Civ, Dress::Plain);
    assert_eq!(g.life.organs.len(), 1, "somebody ordinary is only food");
    eat(&mut g, Role::Civ, Dress::Lanyard);
    eat(&mut g, Role::Civ, Dress::Pint);
    assert_eq!(g.life.organs, vec![Organ::Soldier, Organ::Office, Organ::Drunk]);
    // Again keeps it longest.
    eat(&mut g, Role::Soldier, Dress::Plain);
    assert_eq!(g.life.organs, vec![Organ::Office, Organ::Drunk, Organ::Soldier]);
    eat(&mut g, Role::Police, Dress::Plain);
    assert_eq!(g.life.organs, vec![Organ::Drunk, Organ::Soldier, Organ::Police]);
    assert!((g.player.mods.energy_regen - 1.0).abs() < 0.001, "the overtime should have gone with it");
    let c = g.player.chest();
    for o in Organ::ALL {
        g.digest(o, c);
        assert!(g.life.organs.len() <= FULL);
    }
    assert!((g.player.mods.bullet - base).abs() < 0.001, "gone means gone");
}

/// The same thing done with and without an organ in you.
fn with(o: Option<Organ>, f: impl Fn(&mut Game) -> f32) -> f32 {
    let mut g = Game::new(GameCfg { disguised: false, powers: vec![RKind::Paragon], ..cfg(District::High) });
    g.people.list.retain(|p| p.indoors);
    run(&mut g, 0.3);
    let c = g.player.chest();
    if let Some(o) = o {
        g.digest(o, c);
    }
    f(&mut g)
}

fn at(g: &mut Game, role: Role, dx: f32) -> usize {
    let p = g.player.m.pos;
    g.people.spawn(role, p.x + dx, p.y)
}

#[test]
fn every_organ_does_something_you_can_measure() {
    let both = |o: Organ, f: &dyn Fn(&mut Game) -> f32| (with(None, f), with(Some(o), f));
    // A constable's feet: who goes over when you stamp.
    let (a, b) = both(Organ::Police, &|g| {
        let far = at(g, Role::Civ, 100.0);
        let i = Input { slam_p: true, ..idle(g) };
        g.step(&i);
        g.people.list[far].ragdoll as u32 as f32
    });
    assert!(a == 0.0 && b == 1.0, "stomp {} {}", a, b);
    // How long three punches take.
    let (a, b) = both(Organ::Armed, &|g| {
        let mut n = 0;
        while n < 200 {
            let i = Input { punch_p: n % 3 == 0, ..idle(g) };
            g.step(&i);
            n += 1;
            if matches!(g.player.state, PState::Punch { kind: 2, hit: true, .. }) {
                break;
            }
        }
        n as f32
    });
    assert!(b < a * 0.85, "punches {} {}", a, b);
    // A bullet.
    let shot = |g: &mut Game| {
        let (c, hp) = (g.player.chest(), g.player.hp);
        g.proj.push(Proj { pos: c - vec2(40.0, 0.0), vel: vec2(1500.0, 0.0), kind: ProjK::Bullet { dmg: 10.0 }, life: 1.0 });
        run(g, 0.1);
        hp - g.player.hp
    };
    let (a, b) = both(Organ::Soldier, &shot);
    assert!(b > 0.0 && b < a * 0.6, "bullets {} {}", a, b);
    // A net.
    let (a, b) = both(Organ::Netter, &|g| {
        let c = g.player.chest();
        g.proj.push(Proj { pos: c - vec2(40.0, 0.0), vel: vec2(520.0, 0.0), kind: ProjK::Net, life: 1.0 });
        run(g, 0.15);
        g.player.net
    });
    assert!(a > 0.5 && b <= 0.0, "nets {} {}", a, b);
    // The clap's reach.
    let (a, b) = both(Organ::Sonic, &|g| {
        let far = at(g, Role::Civ, 225.0);
        let i = Input { power_p: true, ..idle(g) };
        g.step(&i);
        g.people.list[far].ragdoll as u32 as f32
    });
    assert!(a == 0.0 && b == 1.0, "clap {} {}", a, b);
    // Mending under fire.
    let (a, b) = both(Organ::Believer, &|g| {
        g.player.hp = 100.0;
        for _ in 0..120 {
            g.player.since_hurt = 0.5;
            let i = idle(g);
            g.step(&i);
        }
        g.player.hp
    });
    assert!(a <= 100.0 && b > 108.0, "mending {} {}", a, b);
    // Force coming back.
    let (a, b) = both(Organ::Office, &|g| {
        g.player.energy = 10.0;
        g.power_cd[0] = 4.0;
        run(g, 2.0);
        g.player.energy - g.power_cd[0] * 4.0
    });
    assert!(b > a + 15.0, "force {} {}", a, b);
    // A punch with a few in you, and where you're aiming.
    let (a, b) = both(Organ::Drunk, &|g| {
        let i = at(g, Role::Soldier, 18.0);
        g.people.list[i].hp = 500.0;
        g.people.list[i].max_hp = 500.0;
        let c = g.people.list[i].chest();
        for t in 0..20 {
            let i = Input { punch_p: t == 1, aim: c, ..idle(g) };
            g.step(&i);
        }
        500.0 - g.people.list[i].hp
    });
    assert!(a > 0.0 && b > a * 1.3, "drunk {} {}", a, b);
    // Hunger.
    let (a, b) = both(Organ::Willing, &|g| {
        let was = g.player.biomass;
        run(g, 10.0);
        was - g.player.biomass
    });
    assert!(b < a * 0.3, "hunger {} {}", a, b);
    // Being filmed.
    let (a, b) = both(Organ::Fame, &|g| {
        g.stats.posts += 1;
        g.heat.points = 30.0;
        run(g, 0.1);
        g.stats.souls as f32 * 100.0 - g.heat.points
    });
    assert!(b > a + 200.0, "fame {} {}", a, b);
    let (a, b) = both(Organ::Supe, &|g| g.player.mods.power * g.player.mods.speed);
    assert!(b > a * 1.15, "supe {} {}", a, b);
    // Being thrown across the street.
    let (a, b) = both(Organ::Warden, &|g| {
        let x = g.player.m.pos.x;
        g.player.hurt(1.0, vec2(900.0, -200.0));
        run(g, 1.0);
        (g.player.m.pos.x - x).abs()
    });
    assert!(a > 100.0 && b < a * 0.5, "thrown {} {}", a, b);
}

// ---------------------------------------------------------------- trophies

fn wearing(k: Option<RKind>) -> Game {
    let mut g = Game::new(GameCfg { disguised: false, life: LifeCfg { trophy: k, ..Default::default() }, ..cfg(District::High) });
    g.people.list.retain(|p| p.indoors);
    run(&mut g, 0.3);
    g
}

#[test]
fn every_trophy_does_its_one_thing() {
    // Only one you've earned, and an old save has none.
    let mut p: Profile = serde_json::from_str("{\"souls\": 5}").unwrap();
    p.memory_trophy = Some("blitz".into());
    assert!(LifeCfg::from_profile(&p, District::High).trophy.is_none());
    p.absorbed.push(RKind::Blitz);
    assert_eq!(LifeCfg::from_profile(&p, District::High).trophy, Some(RKind::Blitz));
    let both = |k: RKind, f: &dyn Fn(&mut Game) -> f32| (f(&mut wearing(None)), f(&mut wearing(Some(k))));
    let (a, b) = both(RKind::Paragon, &|g| {
        g.player.m.pos.y = 90.0;
        g.player.flying = true;
        for _ in 0..90 {
            let i = Input { right: true, dash_h: true, ..idle(g) };
            g.step(&i);
        }
        100.0 - g.player.energy
    });
    assert!(a > 5.0 && b < a * 0.6, "boost {} {}", a, b);
    let (a, b) = both(RKind::Bulwark, &|g| {
        run(g, 0.2);
        let hp = g.player.hp;
        g.player.hurt(30.0, vec2(0.0, 0.0));
        g.player.iframes = 0.0;
        let first = hp - g.player.hp;
        g.player.hurt(30.0, vec2(0.0, 0.0));
        first * 100.0 + (hp - g.player.hp)
    });
    assert!(a > 3000.0 && b < 100.0 && b > 0.0, "the plate {} {}", a, b);
    let (a, b) = both(RKind::Blitz, &|g| {
        let c = g.player.chest();
        g.proj.push(Proj { pos: c + vec2(90.0, 0.0), vel: vec2(-200.0, 0.0), kind: ProjK::Bullet { dmg: 5.0 }, life: 1.0 });
        let i = Input { dash_p: true, left: true, ..idle(g) };
        g.step(&i);
        g.time_bend
    });
    assert!(a <= 0.0 && b > 0.4, "the shoe {} {}", a, b);
    let (a, b) = both(RKind::Lumen, &|g| {
        let i = at(g, Role::Soldier, 90.0);
        g.player.hp = 60.0;
        g.player.since_hurt = 0.1;
        let inp = idle(g);
        g.step(&inp);
        (g.people.list[i].act == Act::Reload) as u32 as f32
    });
    assert!(a == 0.0 && b == 1.0, "the light {} {}", a, b);
    let dive = |g: &mut Game| {
        g.player.m.pos.y -= 120.0;
        run(g, 0.05);
        let i = Input { slam_p: true, ..idle(g) };
        g.step(&i);
        let mut most = 0;
        for _ in 0..60 {
            let i = idle(g);
            g.step(&i);
            most = most.max(g.wells.len());
        }
        most as f32
    };
    let (a, b) = both(RKind::Gravitas, &dive);
    assert!(a == 0.0 && b == 1.0, "the weight {} {}", a, b);
    let (a, b) = both(RKind::Static, &|g| {
        run(g, 0.05);
        for k in 0..3 {
            let i = at(g, Role::Soldier, 50.0 + 20.0 * k as f32);
            g.people.list[i].disarmed = true;
        }
        let n = g.people.list.len();
        g.stats.force_kills += 5;
        run(g, 0.1);
        g.people.list[n - 3..].iter().filter(|p| p.hp < p.max_hp).count() as f32
    });
    assert!(a == 0.0 && b >= 1.0, "the plate {} {}", a, b);
    let (a, b) = both(RKind::Riptide, &|g| {
        g.player.bloody = 1.0;
        let i = at(g, Role::Civ, 60.0);
        let inp = Input { slam_p: true, ..idle(g) };
        g.step(&inp);
        run(g, 1.5);
        (g.people.list[i].wet > 0.0) as u32 as f32 + (1.0 - g.player.bloody)
    });
    assert!(a < 0.2 && b > 1.6, "the whistle {} {}", a, b);
    let (a, b) = both(RKind::Regal, &|g| {
        let i = at(g, Role::Armed, 120.0);
        g.people.list[i].ammo = 0;
        for _ in 0..60 * 6 {
            g.player.hp = g.player.max_hp;
            let inp = idle(g);
            g.step(&inp);
        }
        g.people.list[i].morale
    });
    assert!(b < a - 0.25, "the ring {} {}", a, b);
    let (a, b) = both(RKind::Pontifex, &|g| {
        let i = at(g, Role::Soldier, 34.0);
        g.people.list[i].hp = 900.0;
        g.people.list[i].disarmed = true;
        let mut lit = 0.0f32;
        for t in 0..45 {
            // The shortest of smashes: a long one finds the gas main.
            let inp = Input { punch_p: t == 1, punch_h: t < 18, aim: g.player.chest() + vec2(60.0, -8.0), ..idle(g) };
            g.step(&inp);
            lit = lit.max(g.people.list[i].burning);
        }
        lit
    });
    assert!(a <= 0.0 && b > 1.0, "the halo {} {}", a, b);
}

// ---------------------------------------------------------------- the town

#[test]
fn the_town_remembers_and_gets_over_it() {
    let mut p = Profile::default();
    let mut g = Game::new(GameCfg { disguised: false, ..cfg(District::High) });
    g.stats.civ_kills = 40;
    g.stats.toppled = 4;
    g.stats.absorbed.push(RKind::Blitz);
    g.heat.max_stars = 4;
    for _ in 0..3 {
        let i = g.people.spawn(Role::Civ, 900.0, 448.0);
        let q = &mut g.people.list[i];
        q.alive = false;
        q.by_player = true;
        q.how = How::Impaled;
    }
    settle(&mut p, &g);
    let t = p.memory_town["high"].clone();
    assert!(t.weight > 30.0 && t.dead == 40, "{:?}", t);
    assert!(t.deeds.contains(&"supe:blitz".to_string()) && t.deeds.contains(&"post".to_string()) && t.deeds.contains(&"houses".to_string()), "{:?}", t.deeds);
    // Saved and loaded, and there when you come back.
    let q: Profile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(q.memory_town, p.memory_town);
    let back = Game::new(GameCfg { events: true, life: LifeCfg::from_profile(&p, District::High), ..cfg(District::High) });
    let n = |f: &dyn Fn(&MarkK) -> bool| back.life.marks.iter().filter(|m| f(&m.k)).count();
    assert!(n(&|k| matches!(k, MarkK::Boards { .. })) >= 1);
    assert!(n(&|k| matches!(k, MarkK::Poster { .. })) >= 1);
    assert!(n(&|k| matches!(k, MarkK::Missing { .. })) >= 1);
    assert!(n(&|k| matches!(k, MarkK::Flowers { .. })) >= 1);
    assert!(n(&|k| matches!(k, MarkK::Paint { .. })) >= 1);
    let fresh = Game::new(GameCfg { events: true, ..cfg(District::High) });
    assert!(fresh.life.marks.is_empty());
    let out = |g: &Game| g.people.list.iter().filter(|p| !p.gone && !p.indoors && p.role == Role::Civ).count();
    let cops = |g: &Game| g.people.list.iter().filter(|p| p.beat.is_some()).count();
    assert!(out(&back) < out(&fresh), "{} people out, {} before", out(&back), out(&fresh));
    assert!(cops(&back) > cops(&fresh));
    // Quiet nights somewhere else.
    let quiet = Game::new(cfg(District::Docks));
    let mut last = t.weight;
    let mut nights = 0;
    while let Some(t) = p.memory_town.get("high") {
        assert!(t.weight <= last);
        last = t.weight;
        settle(&mut p, &quiet);
        nights += 1;
        assert!(nights < 30, "they never get over it: {:?}", p.memory_town["high"]);
    }
    assert!(nights >= 4, "forgotten in {} nights", nights);
    assert!(p.memory_town.is_empty(), "nothing happened at the docks");
}

#[test]
fn every_district_can_remember_and_stands_up() {
    for d in District::ALL {
        for w in [30.0, 100.0] {
            let town = TownMemory { weight: w, dead: 200, faith: 80.0, coat: 0x8a3a3a, deeds: ["cars", "church", "pub", "supe:regal"].map(String::from).to_vec() };
            let mut g = Game::new(GameCfg { events: true, life: LifeCfg { town, ..Default::default() }, ..cfg(d) });
            for m in g.life.marks.iter() {
                if matches!(m.k, MarkK::Flowers { .. } | MarkK::Shrine { .. }) {
                    assert!(g.world.walk_blocked(m.at.x as i32, m.at.y as i32 + 1) && !g.world.walk_blocked(m.at.x as i32, m.at.y as i32 - 4), "{:?}: {:?} isn't on the ground", d, m);
                }
            }
            assert!(!g.life.marks.is_empty(), "{:?} forgot", d);
            run(&mut g, 3.0);
            assert!(g.heat.stars == 0 || d.off_world() || d == District::Prison, "{:?}: wanted for standing there", d);
        }
    }
    for id in ["church", "pub", "houses", "train", "post", "army", "cars", "knelt", "eaten", "wedding", "adequate", "film", "faith", "supe:blitz"] {
        assert_ne!(memory::deed(id), memory::deed(""), "{} has no words", id);
    }
}

/// No two first-time tips share a slot: the second would never be seen.
#[test]
fn every_tip_has_a_slot_to_itself() {
    let mut seen: Vec<(u32, String)> = Vec::new();
    let mut dirs = vec![std::path::PathBuf::from("src/sim")];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            if e.path().is_dir() {
                dirs.push(e.path());
                continue;
            }
            let s = std::fs::read_to_string(e.path()).unwrap();
            let mut inside = false;
            for l in s.lines() {
                inside = inside && l != "}" || l.starts_with("pub mod tip");
                if let Some((name, n)) = l.trim().split_once(": u32 = ").filter(|(k, _)| k.contains("const TIP_") || inside && k.contains("const ")) {
                    let n: u32 = n.trim_end_matches(';').parse().unwrap();
                    assert!(n < 64, "{name}");
                    if let Some(o) = seen.iter().find(|o| o.0 == n) {
                        panic!("{} and {} both use {}", o.1, name, n);
                    }
                    seen.push((n, name.to_string()));
                }
            }
        }
    }
    assert!(seen.len() >= 25, "only found {}", seen.len());
}
