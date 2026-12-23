//! The war for the county: generated operations, resistance, the heist, the loadout. Headless.

use infringe::sim::conditions::Kind as Cond;
use infringe::sim::directive::{Goal, SPEAKERS, STAGE_RULES};
use infringe::sim::game::{Game, GameCfg};
use infringe::sim::gen::District;
use infringe::sim::heist::ExtraK;
use infringe::sim::operations::*;
use infringe::sim::player::Input;
use infringe::sim::profile::Profile;
use infringe::sim::rival::RKind;
use infringe::sim::setpiece::{ACTIONS, TALLIES};
use infringe::sim::support::Call;
use macroquad::math::vec2;

fn drop_in(op: &Operation) -> Game {
    let d = op.district;
    let mut g = Game::new(GameCfg {
        seed: op.seed,
        width: d.width(),
        district: d,
        hour: op.dir.hour,
        directive: Some(op.dir.clone()),
        hunters: op.dir.hunter_level(),
        conditions: op.conditions.clone(),
        tips: !0,
        ..Default::default()
    });
    g.begin_op(op);
    g
}

fn run(g: &mut Game, n: usize, f: impl Fn(&Game, &mut Input)) {
    for _ in 0..n {
        let mut i = Input { aim: g.player.chest() + vec2(80.0 * g.player.facing, 0.0), ..Default::default() };
        f(g, &mut i);
        g.step(&i);
    }
}

fn war(seed: u64) -> War {
    let mut w = War::default();
    w.begin(seed);
    w
}

/// Every goal has something to meet it, in a place that can hold it.
fn valid(op: &Operation) {
    let d = &op.dir;
    let id = format!("{} ({:?} in {:?}, grade {})", d.id, op.kind, op.district, op.grade);
    assert!(op.kind.fits(op.district), "{}", id);
    assert!((1..=8).contains(&op.grade) && d.souls > 0, "{}", id);
    assert!((1..=4).contains(&d.stages.len()), "{}", id);
    assert_eq!(d.goals, d.stages[0].goals, "{}", id);
    assert!(d.brief.len() < 230 && !d.brief.contains("{}"), "{}: {}", id, d.brief);
    for st in &d.stages {
        assert!(!st.title.is_empty() && !st.goals.is_empty() && st.goals.len() <= 2, "{}", id);
        let acts: Vec<&str> = st.enter.iter().map(|a| a.split(':').next().unwrap()).collect();
        let has = |a: &str| acts.contains(&a);
        for a in &acts {
            assert!(ACTIONS.contains(a), "{}: no action {}", id, a);
            let flat = ["train", "plane", "wheel", "bell", "slab", "masts", "substations", "walker", "balloon", "ship", "wave", "barrage", "fireball", "doom", "race", "beam"];
            assert!(!flat.contains(a) || street(op.district) || *a == "plane" && op.district == District::Moon, "{}: {} there?", id, a);
            assert!(!matches!(*a, "convoy" | "coaches" | "tanks" | "heli" | "jets") || !op.district.off_world() && !matches!(op.district, District::Metro | District::Prison), "{}: {} there?", id, a);
        }
        for r in &st.rules {
            assert!(STAGE_RULES.contains(&r.as_str()), "{}", id);
        }
        if let Some((who, _)) = &st.late {
            assert!(SPEAKERS.contains(&who.as_str()));
        }
        for g in &st.goals {
            assert!(g.target() > 0.0, "{}", id);
            match g {
                Goal::Do { what, n, .. } => {
                    assert!(TALLIES.contains(&what.as_str()), "{}: {}", id, what);
                    let ok = match what.as_str() {
                        "case" | "away" => has("heist"),
                        "marked" => has("marked"),
                        "escaped" => has("doom"),
                        "beamed" => has("beam") && has("crowd"),
                        "half" => has("rival") && d.rival.is_some(),
                        "wrecked" => has("rival") && (has("train") || has("ship")) && st.rules.contains(&"shrug".to_string()),
                        "barrage" => has("barrage"),
                        "tanks" => has("tanks") && st.enter.contains(&format!("tanks:{}", *n as u32)),
                        "vans" => st.enter.contains(&format!("convoy:{}", *n as u32)),
                        "relic" => has("train"),
                        "aircraft" => has("heli"),
                        "substation" => has("substations"),
                        "unseen" => has("raid") && st.rules.contains(&"dark".to_string()),
                        "viewers" => st.rules.contains(&"live".to_string()),
                        "balloon" | "wheel" | "walker" | "plane" => has(what),
                        _ => false,
                    };
                    assert!(ok, "{}: nothing meets {} in {:?}", id, what, st.enter);
                }
                Goal::Absorb { kind } => assert!(has("rival") && d.rival.as_ref() == Some(kind) && RKind::from_str(kind).is_some(), "{}", id),
                Goal::Hunters { n } => assert!(st.enter.iter().any(|a| a.strip_prefix("hunters:").and_then(|x| x.parse::<u32>().ok()).map(|x| x >= *n).unwrap_or(false)), "{}", id),
                Goal::Wardens { n } => assert!(st.enter.contains(&format!("warden:{}", n)), "{}", id),
                Goal::KillForces { .. } => assert!(has("raid"), "{}: nobody to kill", id),
                Goal::Spaced { .. } => assert_eq!(op.district, District::Orbit),
                Goal::Topple { n } => assert!(*n <= if street(op.district) { 6 } else { 3 }, "{}", id),
                Goal::Cars { .. } => assert!(street(op.district) || op.district == District::Motorway, "{}", id),
                Goal::Survive { stars, .. } => assert!((1..=5).contains(stars) && has("stars"), "{}", id),
                Goal::Harvest { .. } => assert!(has("crowd"), "{}", id),
                Goal::Kill { .. } | Goal::Style { .. } => {}
                _ => panic!("{}: what is {:?}?", id, g),
            }
        }
    }
    // Conditions.
    assert!((1..=3).contains(&op.conditions.len()), "{}: {:?}", id, op.conditions);
    for (i, a) in op.conditions.iter().enumerate() {
        assert!(allowed(*a, op.kind, op.district), "{}: {:?}", id, a);
        assert!(op.conditions[..i].iter().all(|b| together(*a, *b)), "{}: {:?}", id, op.conditions);
    }
    assert!(op.conditions.iter().filter(|c| c.weather()).count() <= 1);
    // The front page.
    assert_eq!(d.paper.len(), 2, "{}", id);
    for h in &d.paper {
        assert!(!h.is_empty() && h.chars().count() <= HEAD_MAX && !h.contains("{}"), "{}: {}", id, h);
    }
    let photo = photo_of(&d.id);
    assert!(infringe::app::papers_list::PAPERS.iter().any(|p| p.0 == photo), "{}: no photograph {}", id, photo);
    assert!((1..=2).contains(&op.extras.len()) && op.extras.iter().all(|e| e.fits(op.district)), "{}", id);
}

#[test]
fn generated_operations_can_all_be_done_and_the_three_on_offer_differ() {
    let (mut n, mut kinds, mut heads, mut conds) = (0, std::collections::BTreeSet::new(), std::collections::BTreeSet::new(), 0);
    for seed in 0..6u64 {
        let mut w = war(seed * 77 + 3);
        w.n = seed as u32 % 3;
        for d in EARTH.into_iter().chain(SKY) {
            // The sky opens when enough is held.
            for e in EARTH.iter().take(if d.off_world() { 6 } else { 0 }) {
                w.front_mut(*e).infested = true;
            }
            for round in 0..5 {
                let f = w.front_mut(d);
                f.infested = false;
                f.resist = 40.0;
                f.round = round;
                f.dug = round == 3;
                f.supe = if round == 2 { "regal".into() } else { String::new() };
                let ops = w.offers(d, Know::ALL);
                assert_eq!(ops.len(), 3, "{:?}", d);
                for (i, o) in ops.iter().enumerate() {
                    valid(o);
                    assert!(ops[..i].iter().all(|p| p.kind != o.kind), "two the same in {:?}", d);
                    kinds.insert(o.kind);
                    heads.insert(o.dir.paper[0].clone());
                    conds += o.conditions.len();
                    n += 1;
                }
                if round == 2 {
                    assert!(ops.iter().any(|o| o.dir.rival.as_deref() == Some("regal")), "whoever's in charge can be got at");
                }
                // The same offers every time you look.
                let again = w.offers(d, Know::ALL);
                assert!(ops.iter().zip(&again).all(|(a, b)| a.dir.id == b.dir.id && a.dir.paper == b.dir.paper && a.conditions == b.conditions));
                w.front_mut(d).last = ops[0].kind.id().into();
                w.front_mut(d).round += 1;
                assert!(w.offers(d, Know::ALL).iter().all(|o| o.kind != ops[0].kind), "not the same again straight away");
            }
            // The last one, and holding on to it.
            let f = w.front_mut(d);
            f.resist = 0.0;
            f.supe.clear();
            let last = w.offers(d, Know::ALL);
            assert!(last.len() == 1 && last[0].last);
            valid(&last[0]);
            w.front_mut(d).infested = true;
            assert!(w.offers(d, Know::ALL).is_empty(), "nothing to do in what's yours");
            w.raid = Some((d.id().into(), 2));
            let hold = w.offers(d, Know::ALL);
            assert!(hold.len() == 1 && hold[0].defend);
            valid(&hold[0]);
            w.raid = None;
            w.front_mut(d).infested = false;
        }
    }
    println!("{} operations, {} kinds, {} headlines, {:.2} conditions each", n, kinds.len(), heads.len(), conds as f32 / n as f32);
    assert!(n >= 300);
    assert_eq!(kinds.len(), Kind::ALL.len(), "every kind turns up");
    assert!(heads.len() > n / 4, "{} headlines in {}", heads.len(), n);
}

#[test]
fn early_on_nothing_is_spoiled() {
    let know = Know::of(&Profile::default());
    assert!(!know.goliath && !know.wardens);
    let mut w = war(5);
    for d in EARTH {
        for r in 0..12 {
            w.front_mut(d).round = r;
            for o in w.offers(d, know) {
                assert!(o.kind != Kind::Goliath && o.dir.hunter_level() < 3);
                assert!(!o.dir.all_goals().iter().any(|g| matches!(g, Goal::Wardens { .. })));
            }
        }
        assert!(neighbours(d).iter().all(|n| neighbours(*n).contains(&d)), "borders go both ways");
    }
}

#[test]
fn resistance_falls_creeps_back_and_is_saved() {
    let mut p = Profile::default();
    p.war.begin(9);
    let d = District::Docks;
    let op = p.war.offers(d, Know::ALL).remove(0);
    let (a, other) = (p.war.front(d).resist, p.war.front(District::Prison).resist);
    p.war.front_mut(District::Prison).resist -= 30.0;
    let out = settle(&mut p, &op, Facts { won: true, finds: 1, find_souls: 20, ..Default::default() });
    let b = p.war.front(d).resist;
    assert!(b < a - 20.0, "{} to {}", a, b);
    assert!(out.souls >= op.dir.souls + 20);
    assert_ne!(p.war.offers(d, Know::ALL)[0].dir.id, op.dir.id, "a new set of offers");
    for _ in 0..6 {
        p.war.enemy_turn(District::High);
    }
    assert!(p.war.front(d).resist > b, "it creeps back");
    assert!(p.war.front(District::Prison).resist > other - 30.0 && p.war.front(District::Prison).resist <= other);
    // Losing costs a little, and the same job is still there.
    let op = p.war.offers(d, Know::ALL).remove(1);
    let was = p.war.front(d).resist;
    settle(&mut p, &op, Facts::default());
    assert!(p.war.front(d).resist >= was);
    assert_eq!(p.war.offers(d, Know::ALL)[1].dir.id, op.dir.id);
    // Saved whole, and an old save has none.
    let s = serde_json::to_string(&p).unwrap();
    let q: Profile = serde_json::from_str(&s).unwrap();
    assert_eq!(q.war, p.war);
    let old: Profile = serde_json::from_str("{\"souls\": 5}").unwrap();
    assert!(old.war.fronts.is_empty() && old.loadout.is_empty());
}

#[test]
fn a_raid_you_ignore_takes_the_ground_back() {
    let mut p = Profile::default();
    p.war.begin(4);
    for d in [District::High, District::Civic] {
        p.war.front_mut(d).infested = true;
        p.war.front_mut(d).resist = 0.0;
    }
    p.war.raid = Some(("high".into(), 2));
    let op = p.war.offers(District::High, Know::ALL).remove(0);
    let mut q = p.clone();
    settle(&mut q, &op, Facts { won: true, ..Default::default() });
    assert!(q.war.raid.is_none() || q.war.raid != p.war.raid);
    assert!(q.war.front(District::High).infested, "held");
    p.war.enemy_turn(District::Moor);
    p.war.enemy_turn(District::Moor);
    assert!(!p.war.front(District::High).infested && p.war.front(District::High).resist > 0.0);
    assert_eq!(p.war.tally.lost, 1);
}

/// Win `odds` in 100 of them, always going for the weakest: the war ends, and another starts.
#[test]
fn a_war_can_be_won_and_the_next_is_harder() {
    for (seed, odds) in [(1u64, 100u64), (2, 85), (3, 70), (4, 85), (5, 70)] {
        let mut p = Profile::default();
        p.war.begin(seed);
        let mut turns = 0;
        while !p.war.won {
            turns += 1;
            assert!(turns < 120, "seed {}: still {} of 11 after {}", seed, p.war.held(), turns);
            let d = match &p.war.raid {
                Some((d, 1)) => District::from_str(d),
                _ => EARTH.into_iter().filter(|d| !p.war.front(*d).infested).min_by(|a, b| p.war.front(*a).resist.total_cmp(&p.war.front(*b).resist)).unwrap(),
            };
            let ops = p.war.offers(d, Know::ALL);
            let op = &ops[turns % ops.len()];
            let won = (turns as u64 * 37 + seed * 11) % 100 < odds;
            settle(&mut p, op, Facts { won, kills: 30, ..Default::default() });
        }
        println!("seed {} at {}%: {} descents, {} lost", seed, odds, turns, p.war.tally.lost);
        assert!(turns <= 70 && turns >= 18, "over too soon: {}", turns);
        assert!(p.war.offers(District::Prison, Know::ALL).is_empty(), "it's over");
        let kept = p.war.taken_last.clone();
        p.war.again(seed + 50);
        assert_eq!((p.war.n, p.war.held(), p.war.won), (1, 1, false));
        assert!(p.war.front(District::from_str(&kept)).infested, "you keep the last one");
        assert!(p.war.front(District::Civic).resist > 100.0 || kept == "civic");
        assert!(p.war.offers(District::Docks, Know::ALL).iter().all(|o| o.grade >= 2) || kept == "docks");
    }
}

/// Every kind, everywhere it can be: a bot flails through it and nothing breaks.
#[test]
fn a_bot_can_start_every_kind_of_operation() {
    let mut jobs: Vec<(Kind, District)> = Vec::new();
    for (i, k) in Kind::ALL.into_iter().enumerate() {
        let ds: Vec<District> = District::ALL.into_iter().filter(|d| k.fits(*d)).collect();
        // Two streets each, and everywhere that isn't one.
        let (a, b): (Vec<District>, Vec<District>) = ds.into_iter().partition(|d| street(*d));
        jobs.extend(a.iter().cycle().skip(i).take(2.min(a.len())).chain(b.iter()).map(|d| (k, *d)));
    }
    let jobs = std::sync::Arc::new(jobs);
    let hs: Vec<_> = (0..2)
        .map(|w| {
            let jobs = jobs.clone();
            std::thread::spawn(move || {
                for (n, (k, d)) in jobs.iter().enumerate().filter(|(n, _)| n % 2 == w) {
                    let op = make(*k, *d, 1 + (n % 6) as u8, 91 + n as u64, Know::ALL, RKind::POWERS[n % 9]);
                    for st in 0..op.dir.stages.len() {
                        let mut g = Game::new(GameCfg { seed: op.seed, width: d.width(), district: *d, hour: op.dir.hour, directive: Some(op.dir.clone()), hunters: 3, stage: st, tips: !0, ..Default::default() });
                        g.begin_op(&op);
                        g.player.max_hp = 9000.0;
                        g.player.hp = 9000.0;
                        run(&mut g, 400, |g, i| {
                            i.right = g.tick / 120 % 3 != 2;
                            i.left = !i.right;
                            i.punch_p = g.tick % 6 == 0;
                            i.use_p = g.tick % 11 == 0;
                            i.jump_p = g.tick % 90 == 0;
                        });
                        let s = g.dir.as_ref().unwrap();
                        assert!(s.stage >= st && g.player.m.pos.is_finite() && g.cam.is_finite(), "{} stage {}", op.dir.id, st);
                    }
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
}

fn heist(d: District, seed: u64) -> (Operation, Game) {
    let op = make(Kind::Heist, d, 1, seed, Know::ALL, RKind::Paragon);
    let mut g = drop_in(&op);
    g.player.max_hp = 5000.0;
    g.player.hp = 5000.0;
    (op, g)
}

/// Stand at a case and reach in.
fn take(g: &mut Game, i: usize) {
    g.player.m.pos = g.ops.cases[i].pos;
    g.player.m.vel = vec2(0.0, 0.0);
    run(g, 2, |_, _| {});
    run(g, 1, |_, i| i.use_p = true);
    run(g, 2, |_, _| {});
}

#[test]
fn cases_stand_in_different_rooms_in_every_district() {
    for d in District::ALL {
        for seed in 0..4 {
            let (op, g) = heist(d, seed * 31 + 7);
            let cs: Vec<_> = g.ops.cases.iter().filter(|c| c.job).collect();
            let need = g.ops.heist.as_ref().unwrap().need as usize;
            assert!(cs.len() > need && (3..=5).contains(&cs.len()), "{:?}", d);
            let mut inside = 0;
            for (i, c) in cs.iter().enumerate() {
                assert!(cs[..i].iter().all(|b| (b.pos.x - c.pos.x).abs() > 40.0), "{:?}: on top of each other", d);
                assert!(!g.world.walk_blocked(c.pos.x as i32, c.pos.y as i32 - 10), "{:?}: in a wall", d);
                inside += g.world.buildings.iter().any(|b| c.pos.x > b.x0 as f32 && c.pos.x < b.x1 as f32) as usize;
            }
            if street(d) {
                assert_eq!(inside, cs.len(), "{:?}: out in the rain", d);
            }
            let h = g.ops.heist.as_ref().unwrap();
            assert!((60.0..=90.0).contains(&h.total) && h.ship.x < g.road.1);
            assert!(g.stats.time < 1.0 && h.left.is_none() && op.dir.stages.len() == 1);
        }
    }
}

#[test]
fn looking_round_starts_nothing_and_demolition_draws_police_but_not_the_clock() {
    let (_, mut g) = heist(District::High, 3);
    let c = g.ops.cases[0].pos;
    g.player.m.pos = vec2(c.x, g.ground());
    run(&mut g, 200, |_, _| {});
    assert!(g.player.disguised && g.ops.heist.as_ref().unwrap().left.is_none());
    assert_eq!(g.heat.stars, 0, "nobody minds a visitor");
    g.player.m.pos = c - vec2(40.0, 0.0);
    run(&mut g, 4, |_, _| {});
    assert!(g.ops.cases[0].cased, "now you know which room");
    // Loudly, then.
    g.player.disguised = false;
    let at = g.player.chest();
    g.explode(at + vec2(30.0, 0.0), 30.0, 400.0, true);
    g.heat.add(60.0, at);
    run(&mut g, 60, |_, _| {});
    assert!(g.heat.stars >= 1);
    assert!(g.ops.heist.as_ref().unwrap().left.is_none(), "the clock is wired to the glass, not the walls");
    assert!(g.ops.cases.iter().all(|c| !c.taken));
}

#[test]
fn a_heist_is_won_at_the_ship_with_enough_of_them() {
    let (op, mut g) = heist(District::High, 3);
    run(&mut g, 5, |_, _| {});
    let need = g.ops.heist.as_ref().unwrap().need as usize;
    take(&mut g, 0);
    let t = g.ops.heist.as_ref().unwrap().left.expect("the clock's running");
    assert!(t > 58.0 && g.heat.stars >= 3);
    // The ship won't come to you, and it won't take you with too few.
    g.call_ship();
    assert!(g.extract.is_none());
    g.player.m.pos = g.ops.heist.as_ref().unwrap().ship;
    run(&mut g, 5, |_, i| i.use_p = true);
    assert!(!g.ops.heist.as_ref().unwrap().away);
    for i in 1..need {
        take(&mut g, i);
    }
    assert_eq!(g.ops.heist.as_ref().unwrap().got as usize, need);
    // There's one more out there: it asks before it goes.
    g.player.m.pos = g.ops.heist.as_ref().unwrap().ship;
    g.player.state = infringe::sim::player::PState::Free;
    run(&mut g, 5, |_, _| {});
    assert!(!g.ops.heist.as_ref().unwrap().away && g.prompt.is_some());
    run(&mut g, 3, |_, i| i.use_p = true);
    assert!(g.ops.heist.as_ref().unwrap().away && g.extract.is_some());
    assert!(g.dir.as_ref().unwrap().done);
    let f = g.op_facts();
    assert!(f.won && f.specimens as usize == need && f.spare.unwrap() > 30.0);
    let mut p = Profile::default();
    p.war.begin(1);
    let out = settle(&mut p, &op, f);
    assert!(out.souls >= op.dir.souls && out.lines.iter().any(|l| l.0.contains("clock")));
    run(&mut g, 600, |_, _| {});
    assert!(g.end.is_some(), "it takes you away");
}

#[test]
fn too_slow_and_the_ship_goes_without_you() {
    let (op, mut g) = heist(District::High, 3);
    take(&mut g, 0);
    let total = g.ops.heist.as_ref().unwrap().total;
    run(&mut g, (total * 60.0) as usize + 400, |g, i| i.jump_h = g.tick % 9 < 4);
    let h = g.ops.heist.as_ref().unwrap();
    assert!(h.lost && !h.away, "{:?}", h);
    assert!(!g.dir.as_ref().unwrap().done);
    let f = g.op_facts();
    assert!(!f.won && f.specimens == 1);
    let mut p = Profile::default();
    p.war.begin(1);
    let out = settle(&mut p, &op, f);
    assert!(out.souls > 0 && out.souls < op.dir.souls / 2, "what you carried still counts");
    assert_eq!(p.war.tally.failed, 1);
    g.player.hp = g.player.max_hp;
    g.call_ship();
    assert!(g.extract.is_some(), "and now it will come for you");
}

#[test]
fn a_case_survives_its_house() {
    let (_, mut g) = heist(District::High, 3);
    let i = g.ops.cases.iter().position(|c| c.pos.y < g.ground() - 20.0).expect("one upstairs");
    let at = g.ops.cases[i].pos;
    for dx in -4..=4 {
        g.world.blast(at.x + dx as f32 * 8.0, at.y + 2.0, 12.0, 900.0, vec2(0.0, 0.0));
    }
    run(&mut g, 200, |_, _| {});
    let now = g.ops.cases[i].pos;
    assert!(now.y > at.y + 20.0 && now.y <= g.ground() + 60.0, "{:?} to {:?}", at, now);
    take(&mut g, i);
    assert!(g.ops.cases[i].taken);
}

#[test]
fn named_people_run_from_you_and_someone_always_takes_their_place() {
    let op = make(Kind::List, District::High, 1, 6, Know::ALL, RKind::Paragon);
    let mut g = drop_in(&op);
    let m = g.ops.marks.iter().find(|m| m.listed).unwrap().i;
    let you = vec2(g.people.list[m].x - 120.0, g.ground());
    g.player.m.pos = you;
    run(&mut g, 60, |_, _| {});
    assert_eq!(g.ops.marks.iter().find(|x| x.i == m).unwrap().running, 0.0, "in disguise you're nobody");
    g.player.disguised = false;
    g.player.m.pos = vec2(g.people.list[m].x - 60.0, g.ground());
    let x0 = g.people.list[m].x;
    run(&mut g, 120, |_, _| {});
    assert!((g.people.list[m].x - x0).abs() > 40.0, "off they go");
    // Out of reach: a deputy steps up, and the goal can still be met.
    g.player.m.pos.x = 200.0;
    g.people.list[m].x = 4000.0;
    run(&mut g, 5, |_, _| {});
    let want = op.dir.goals[0].target();
    let left = |g: &Game| g.ops.marks.iter().filter(|m| m.listed && !m.done).count();
    assert_eq!(left(&g), want as usize);
    for _ in 0..want as usize {
        let i = g.ops.marks.iter().find(|m| m.listed && !m.done).unwrap().i;
        g.people.list[i].alive = false;
        run(&mut g, 3, |_, _| {});
    }
    assert_eq!(g.tally("marked"), want);
}

#[test]
fn opportunities_are_found_by_looking_and_pay() {
    let mut g = Game::new(GameCfg { seed: 7, disguised: false, events: false, tips: !0, ..Default::default() });
    for (k, x) in [(ExtraK::Post, 1200.0), (ExtraK::House, 2200.0), (ExtraK::Stray, 3300.0), (ExtraK::Informer, 4300.0)] {
        g.place_extra(k, x);
    }
    run(&mut g, 400, |_, _| {});
    assert_eq!(g.ops.hidden(), 4, "you have to go and look");
    for i in 0..4 {
        let at = g.ops.extras[i].at;
        g.player.m.pos = vec2(at.x - 30.0, at.y.min(g.ground()));
        run(&mut g, 3, |_, _| {});
        assert!(g.ops.extras[i].found, "{:?}", g.ops.extras[i].k);
    }
    let m = g.ops.marks[g.ops.extras[3].i].i;
    g.people.list[m].alive = false;
    run(&mut g, 2, |_, _| {});
    g.heat.add(100.0, vec2(1200.0, 440.0));
    let p = g.ops.extras[0].at;
    g.explode(p - vec2(0.0, 20.0), 30.0, 500.0, true);
    let peak = g.heat.points;
    run(&mut g, 50, |_, _| {});
    assert!(g.ops.extras[0].done);
    assert!(g.heat.points < peak * 0.6, "they've lost you: {} from {}", g.heat.points, peak);
    let b = g.ops.extras[1].i;
    g.world.buildings[b].toppled = true;
    let c = g.ops.extras[2].i;
    take(&mut g, c);
    run(&mut g, 3, |_, _| {});
    let f = g.op_facts();
    assert_eq!(f.finds, 4, "{:?}", g.ops.extras);
    assert_eq!(f.find_souls, ExtraK::ALL.iter().map(|k| k.souls()).sum::<u32>());
}

#[test]
fn calls_are_bought_once_and_four_go_down_with_you() {
    let mut p = Profile { souls: 1000, ..Default::default() };
    assert!(!loadout(&p).is_empty(), "never empty-handed");
    for c in Call::ALL {
        if !owns(&p, c) {
            assert_eq!(pick_call(&mut p, c), Picked::Bought);
        }
    }
    let spent = Call::ALL.iter().map(|c| call_cost(*c)).sum::<u32>();
    assert_eq!(p.souls, 1000 - spent);
    assert_eq!(loadout(&p).len(), SLOTS);
    let out = loadout(&p)[0];
    let other = Call::ALL.into_iter().find(|c| !loadout(&p).contains(c)).unwrap();
    assert_eq!(pick_call(&mut p, other), Picked::Full);
    assert_eq!(pick_call(&mut p, out), Picked::Out);
    assert_eq!(pick_call(&mut p, other), Picked::In);
    assert!(loadout(&p).contains(&other) && p.souls == 1000 - spent);
    let mut poor = Profile::default();
    assert_eq!(pick_call(&mut poor, Call::Eclipse), Picked::Poor);
    let _ = Cond::ALL;
}
