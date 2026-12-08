//! Street life: what calm civilians do (phone calls, a word with a
//! neighbour, a queue outside a shop), and how they take you, by your
//! standing: they cheer a Saviour, film the Unaligned from a safe distance,
//! and run from a Destroyer on sight. Huddles: the cornered cower, and
//! others who are running join them.

use super::game::Game;
use super::handler;
use super::people::{Act, Role, State, FILM_SAFE_M};

/// Work runs every this many ticks (cheap, but there's no need for more).
pub const EVERY: u64 = 6;
/// A Destroyer is run from on sight within this (cells).
pub const DREAD_M: f32 = 240.0;
/// A Saviour is cheered within this.
pub const CHEER_M: f32 = 170.0;
/// Filmers bolt once you're this close.
pub const FILM_BOLT_M: f32 = 70.0;
/// The church: at most this many believers at once (Destroyer; half at Ruthless).
pub const BELIEVERS_MAX: usize = 6;
/// Chance per second that someone converts while there's room.
pub const CONVERT_PER_S: f32 = 0.12;
/// Converts come from at least this far off (they walk to you).
pub const CONVERT_FROM_M: f32 = 300.0;
/// Believers kneel this close.
pub const KNEEL_M: f32 = 70.0;
/// At most this many in one queue.
pub const QUEUE_MAX: usize = 4;

impl Game {
    pub(crate) fn life_step(&mut self) {
        let stage = handler::stage(self.wanted.corruption);
        self.people.film_k = match stage {
            "Destroyer" => 0.0,
            "Ruthless" => 0.15,
            "Unaligned" => 0.3,
            _ => 0.45,
        };
        if self.world.tick % EVERY != 0 {
            return;
        }
        let k = EVERY as f32 * super::world::DT;
        let (px, py) = (self.player.x, self.player.y);
        let mut rng = self.people.rng.clone();
        let shops: Vec<(f32, usize)> = self.street.buildings.iter().filter(|b| b.name.is_some()).map(|b| (b.x0 as f32, 0)).collect();
        let mut queues: Vec<(f32, usize)> = shops;
        let ground = self.street.ground as f32;
        // Count who's queuing where.
        for p in self.people.list.iter() {
            if p.act == Act::Queue {
                if let Some(q) = queues.iter_mut().find(|q| (q.0 - p.look_x).abs() < 1.0) {
                    q.1 += 1;
                }
            }
        }
        let huddles: Vec<f32> = self.people.list.iter().filter(|p| p.act == Act::Cower && p.alive).map(|p| p.x).collect();
        let walkers: Vec<(u32, f32, f32)> = self.people.list.iter().filter(|p| calm(p) && p.act == Act::Walk && p.walk_speed > 0.0).map(|p| (p.id, p.x, p.y)).collect();
        let mut chats: Vec<(u32, f32)> = Vec::new();
        let mut terrified = 0;
        // The Church of the Falling Light: at Ruthless and beyond, someone far
        // off now and then takes the white and comes to you.
        let flock = self.people.list.iter().filter(|p| p.believer && p.alive).count();
        let cap = match stage {
            "Destroyer" => BELIEVERS_MAX,
            "Ruthless" => BELIEVERS_MAX / 2,
            _ => 0,
        };
        let mut converted = 0;
        if flock < cap && rng.chance(CONVERT_PER_S * k) {
            if let Some(p) = self.people.list.iter_mut().find(|p| calm(p) && !p.believer && p.act == Act::Walk && p.thrall <= 0.0 && (p.x - px).abs() > CONVERT_FROM_M && (p.x - px).abs() < CONVERT_FROM_M * 3.0) {
                p.dress_believer();
                converted += 1;
            }
        }
        for p in self.people.list.iter_mut() {
            if !p.alive || p.state != State::Up || p.role != Role::Civilian || p.foe.is_some() || p.thrall > 0.0 || p.held {
                continue;
            }
            let dx = (p.x - px).abs();
            let near_you = dx < DREAD_M && (p.y - py).abs() < 160.0;
            // Running: join a huddle you pass.
            if p.fleeing > 0.0 {
                if huddles.iter().any(|h| (h - p.x).abs() < 26.0) && rng.chance(0.35 * k * 6.0) && (p.x - px).abs() > 50.0 {
                    p.fleeing = 0.0;
                    p.act = Act::Cower;
                    p.act_t = rng.range(4.0, 8.0);
                    p.look_x = px;
                }
                continue;
            }
            if p.believer {
                // To you, then down on their knees (some film it for the others).
                if dx < DREAD_M * 2.5 && (p.y - py).abs() < 160.0 {
                    p.fleeing = 0.0;
                    if matches!(p.act, Act::Kneel | Act::Film) {
                        p.look_x = px;
                        p.act_t = p.act_t.max(2.0);
                        if dx > KNEEL_M * 1.6 {
                            p.act = Act::Walk;
                            p.crouch = 0.0;
                        }
                    } else if dx > KNEEL_M {
                        p.act = Act::Walk;
                        p.facing = (px - p.x).signum();
                    } else {
                        p.act = if rng.chance(0.3) { Act::Film } else { Act::Kneel };
                        p.act_t = rng.range(6.0, 12.0);
                        p.look_x = px;
                    }
                }
                continue;
            }
            match p.act {
                Act::Film => {
                    // Keep you in frame; bolt when you come for them.
                    if dx < 400.0 && (p.y - py).abs() < 200.0 && (p.look_x - px).abs() < 300.0 {
                        p.look_x = px;
                    }
                    if dx < FILM_BOLT_M {
                        p.act = Act::Walk;
                        p.fleeing = 6.0;
                        p.flee_from = px;
                    }
                    continue;
                }
                Act::Cower => {
                    // You come right up to them: some break and run.
                    if dx < 40.0 && rng.chance(0.08) {
                        p.act = Act::Walk;
                        p.crouch = 0.0;
                        p.fleeing = 6.0;
                        p.flee_from = px;
                    }
                    continue;
                }
                _ => {}
            }
            // How they take you.
            if near_you {
                match stage {
                    "Destroyer" => {
                        p.act = Act::Walk;
                        p.fleeing = 7.0;
                        p.flee_from = px;
                        if !p.panicked {
                            p.panicked = true;
                            terrified += 1;
                        }
                        continue;
                    }
                    "Saviour" | "Guardian" if dx < CHEER_M && p.act != Act::Cheer => {
                        let chance = if stage == "Saviour" { 0.35 } else { 0.1 } * k;
                        if rng.chance(chance) {
                            p.act = Act::Cheer;
                            p.act_t = rng.range(1.8, 3.2);
                            p.look_x = px;
                            continue;
                        }
                    }
                    "Ruthless" if dx < 140.0 && p.act == Act::Walk && rng.chance(0.2 * k) => {
                        // A wary step back the other way.
                        p.facing = (p.x - px).signum();
                    }
                    "Unaligned" | "Ruthless" if dx < 200.0 && dx > FILM_SAFE_M * 0.6 && p.act == Act::Walk && rng.chance(0.04 * k) => {
                        // A super on the street: someone films it.
                        p.act = Act::Film;
                        p.act_t = rng.range(3.0, 6.0);
                        p.look_x = px;
                        continue;
                    }
                    _ => {}
                }
            }
            if p.act != Act::Walk || p.walk_speed <= 0.0 || (p.y - ground).abs() > 4.0 {
                continue;
            }
            // Everyday life, one thing at a time.
            if let Some(q) = queues.iter_mut().find(|q| q.1 < QUEUE_MAX && (p.x - (q.0 - 10.0 - 11.0 * q.1 as f32)).abs() < 6.0) {
                if rng.chance(0.25) {
                    let spot = q.0 - 10.0 - 11.0 * q.1 as f32;
                    p.x = spot;
                    p.act = Act::Queue;
                    p.act_t = rng.range(8.0, 18.0);
                    p.look_x = q.0 + 40.0;
                    q.1 += 1;
                    continue;
                }
            }
            if rng.chance(0.03 * k) {
                p.act = Act::Phone;
                p.act_t = rng.range(4.0, 10.0);
                continue;
            }
            if rng.chance(0.05 * k) {
                if let Some(&(oid, ox, _)) = walkers.iter().find(|w| w.0 != p.id && (w.1 - p.x).abs() > 8.0 && (w.1 - p.x).abs() < 22.0 && (w.2 - p.y).abs() < 3.0) {
                    if !chats.iter().any(|c| c.0 == oid || c.0 == p.id) {
                        p.act = Act::Chat;
                        p.act_t = rng.range(5.0, 11.0);
                        p.look_x = ox;
                        chats.push((oid, p.x));
                        chats.push((p.id, ox));
                    }
                }
            }
        }
        // The other half of each conversation.
        for (id, at) in chats {
            if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                if p.act == Act::Walk && p.fleeing <= 0.0 {
                    p.act = Act::Chat;
                    p.act_t = rng.range(5.0, 11.0);
                    p.look_x = at;
                }
            }
        }
        self.people.terrified += terrified;
        self.people.rng = rng;
        if converted > 0 {
            self.act("converted");
            if flock == 0 {
                let c = self.wanted.corruption;
                self.handler.react("believers", c, 60.0, 1.0);
            }
        }
    }
}

fn calm(p: &super::people::Person) -> bool {
    p.alive && p.state == State::Up && p.role == Role::Civilian && p.fleeing <= 0.0 && p.foe.is_none() && !p.held
}

#[cfg(test)]
mod tests {
    use super::super::game::Game;
    use super::super::people::Act;
    use super::super::player::{Input, Player};

    /// Open pavement, you at the start, one civilian strolling at `dx`.
    fn street(corruption: f32, dx: f32) -> (Game, u32) {
        let mut g = Game::new(5, 2400, 800);
        g.people.list.clear();
        g.vehicles.cars.clear();
        g.vehicles.traffic = 0;
        g.events.enabled = false;
        g.clear_lot(0, 700);
        let (x, y) = g.street.start;
        g.player = Player::new(x, y);
        g.wanted.corruption = corruption;
        let id = g.people.spawn(x + dx, y);
        (g, id)
    }

    fn run(g: &mut Game, n: usize) {
        for _ in 0..n {
            g.step(&Input::default());
        }
    }

    #[test]
    fn a_destroyer_is_run_from_on_sight() {
        let (mut g, id) = street(90.0, 150.0);
        run(&mut g, 20);
        assert!(g.people.get(id).unwrap().fleeing > 0.0, "they run");
        let (mut g, id) = street(0.0, 150.0);
        run(&mut g, 20);
        assert!(g.people.get(id).unwrap().fleeing <= 0.0, "the unaligned aren't run from");
    }

    #[test]
    fn a_saviour_gets_cheered() {
        let (mut g, id) = street(-90.0, 90.0);
        let mut cheered = false;
        for _ in 0..600 {
            g.step(&Input::default());
            cheered |= g.people.get(id).map(|p| p.act == Act::Cheer).unwrap_or(false);
            if let Some(p) = g.people.list.iter_mut().find(|p| p.id == id) {
                p.x = p.x.clamp(g.player.x + 40.0, g.player.x + 140.0);
            }
        }
        assert!(cheered, "arms up for you");
    }

    #[test]
    fn far_from_trouble_some_film_and_bolt_when_you_come() {
        let (mut g, _) = street(0.0, 2000.0);
        let (x, y) = g.street.start;
        g.people.list.clear();
        let ids: Vec<u32> = (0..20).map(|k| g.people.spawn(x + 300.0 + k as f32 * 6.0, y)).collect();
        g.people.film_k = 0.3;
        g.people.alarm(x, y, 500.0);
        let filming: Vec<u32> = ids.iter().copied().filter(|id| g.people.get(*id).map(|p| p.act == Act::Film).unwrap_or(false)).collect();
        assert!(!filming.is_empty() && filming.len() < ids.len(), "some film, most run ({}/{})", filming.len(), ids.len());
        // You walk up to one.
        let f = filming[0];
        let fx = g.people.get(f).unwrap().x;
        g.player = Player::new(fx - 40.0, y);
        run(&mut g, 12);
        assert!(g.people.get(f).unwrap().fleeing > 0.0, "and they bolt when you come");
    }

    #[test]
    fn people_queue_outside_shops_phone_and_chat() {
        let mut g = Game::new(5, 2400, 800);
        g.vehicles.cars.clear();
        g.vehicles.traffic = 0;
        g.events.enabled = false;
        let (x, y) = g.street.start;
        g.player = Player::new(x - 100.0, y);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..3600 {
            g.step(&Input::default());
            for p in &g.people.list {
                seen.insert(format!("{:?}", p.act));
            }
        }
        for a in ["Queue", "Phone", "Chat"] {
            assert!(seen.contains(a), "{a} happened ({seen:?})");
        }
    }

    #[test]
    fn the_cornered_cower_and_others_huddle_with_them() {
        let (mut g, id) = street(0.0, 300.0);
        let (x, y) = g.street.start;
        if let Some(p) = g.people.list.iter_mut().find(|p| p.id == id) {
            p.act = Act::Cower;
            p.act_t = 20.0;
            p.look_x = x;
        }
        let other = g.people.spawn(x + 330.0, y);
        if let Some(p) = g.people.list.iter_mut().find(|p| p.id == other) {
            p.fleeing = 8.0;
            p.flee_from = x + 600.0;
            p.facing = -1.0;
        }
        let mut huddled = false;
        for _ in 0..240 {
            g.step(&Input::default());
            huddled |= g.people.get(other).map(|p| p.act == Act::Cower).unwrap_or(false);
        }
        assert!(huddled, "joined the huddle");
        let p = g.people.get(id).unwrap();
        assert!(p.act == Act::Cower && p.crouch > 0.5, "still down");
        // An alarm far off doesn't move them.
        g.people.alarm(x + 650.0, y, 400.0);
        assert_eq!(g.people.get(id).unwrap().act, Act::Cower);
    }

    #[test]
    fn at_high_corruption_believers_come_kneel_and_stay() {
        let (mut g, _) = street(90.0, 2000.0);
        let (x, y) = g.street.start;
        g.people.list.clear();
        // The cleared lot's basement: pave it over.
        for yy in g.street.ground..g.street.ground + 90 {
            for xx in 0..700 {
                if g.world.get(xx, yy) == crate::sim::material::Mat::Air {
                    g.world.set(xx, yy, crate::sim::material::Mat::Concrete);
                }
            }
        }
        let ids: Vec<u32> = (0..12).map(|k| g.people.spawn(x + 420.0 + k as f32 * 14.0, y)).collect();
        let mut found = None;
        for _ in 0..1800 {
            g.step(&Input::default());
            if let Some(p) = g.people.list.iter().find(|p| p.believer && p.alive) {
                found = Some(p.id);
                break;
            }
            // Keep the others from running out of reach.
            for p in g.people.list.iter_mut() {
                p.x = p.x.clamp(x + 330.0, x + 700.0);
            }
        }
        let b = found.expect("someone converts");

        assert!(ids.contains(&b));
        let mut knelt = false;
        for _ in 0..1200 {
            g.step(&Input::default());
            let p = g.people.get(b).unwrap();
            knelt |= p.act == Act::Kneel || p.act == Act::Film;
            assert!(p.fleeing <= 0.0, "they don't run from you");
            if knelt {
                break;
            }
        }
        let p = g.people.get(b).unwrap();
        assert!(knelt, "kneel or film before you");
        assert!((p.x - g.player.x).abs() < 120.0, "close to you ({})", p.x - g.player.x);
        // A death nearby doesn't scatter them.
        g.people.alarm(p.x + 30.0, y, 500.0);
        assert!(g.people.get(b).unwrap().fleeing <= 0.0, "they stay");
        // Nobody converts when you're unaligned.
        let (mut g, _) = street(0.0, 2000.0);
        for _ in 0..1800 {
            g.step(&Input::default());
        }
        assert!(!g.people.list.iter().any(|p| p.believer), "no church for the unaligned");
    }
}
