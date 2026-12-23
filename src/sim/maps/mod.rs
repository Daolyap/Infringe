//! Maps that aren't a street of buildings. Each lays itself out from a seed.

pub mod metro;
pub mod moor;
pub mod motorway;
pub mod plan;
pub mod prison;

use super::gen::{District, Town};
use super::world::World;

pub type Builder = fn(World, u64, i32, f32) -> Town;

pub fn builder(d: District) -> Option<Builder> {
    match d {
        District::Moor => Some(moor::build),
        District::Motorway => Some(motorway::build),
        District::Metro => Some(metro::build),
        District::Prison => Some(prison::build),
        _ => None,
    }
}
