//! Those who fight back: police, armed response, soldiers, gangs. They're
//! `Person`s with a role and a gun; this module is their weapon and, later,
//! their AI.

#[derive(Clone, Debug)]
pub struct Gun {
    /// Rounds per magazine and left in it.
    pub clip: u32,
    pub ammo: u32,
    /// Seconds between shots, a burst's length, the reload.
    pub rate: f32,
    pub burst: u32,
    pub reload_s: f32,
    /// Spread in radians and damage per hit (your health is 100).
    pub spread: f32,
    pub damage: f32,
    /// Countdowns.
    pub cool: f32,
    pub in_burst: u32,
    pub reloading: f32,
    pub rifle: bool,
}

impl Gun {
    pub fn pistol() -> Gun {
        Gun { clip: 12, ammo: 12, rate: 0.28, burst: 3, reload_s: 1.6, spread: 0.06, damage: 2.0, cool: 1.0, in_burst: 0, reloading: 0.0, rifle: false }
    }
    pub fn rifle() -> Gun {
        Gun { clip: 30, ammo: 30, rate: 0.1, burst: 5, reload_s: 2.2, spread: 0.045, damage: 2.6, cool: 1.0, in_burst: 0, reloading: 0.0, rifle: true }
    }
}
