//! The Peyle Orbital: a raised motorway over the town, and what happens to the traffic on it.

use crate::sim::gen::*;
use crate::sim::mat::*;
use crate::sim::world::World;
use macroquad::math::vec2;

pub fn build(mut world: World, seed: u64, width: i32, hour: f32) -> Town {
    let mut g = Gen::new(&mut world, seed, hour);
    g.ground(0, width, ASPHALT);
    let (spawns, lamps, landmarks) = g.finish();
    world.seal_buildings();
    Town { world, spawns, lamps, player_spawn: vec2(200.0, GROUND_Y as f32), district: District::Motorway, landmarks, road: (0.0, width as f32) }
}
