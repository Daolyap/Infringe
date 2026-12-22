//! What the night is like: weather, and orders that change the rules. Picked per descent.

use super::game::Game;
use super::player::Input;

/// A condition of the descent. `GameCfg::conditions` lists the ones in force.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Snow,
    Fog,
    Storm,
    Heatwave,
    /// Mains off, streets dark.
    Blackout,
    /// Everyone's told to stay in: armed patrols, few civilians.
    Curfew,
    /// A crowd that's already fighting the police.
    Unrest,
    /// DECON are on the ground before you are.
    Hunted,
    /// The ship can't hear you: no calls.
    Jammed,
    /// Everyone's filming.
    Viral,
}

impl Kind {
    pub const ALL: [Kind; 10] = [Kind::Snow, Kind::Fog, Kind::Storm, Kind::Heatwave, Kind::Blackout, Kind::Curfew, Kind::Unrest, Kind::Hunted, Kind::Jammed, Kind::Viral];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Snow => "SNOW",
            Kind::Fog => "FOG",
            Kind::Storm => "STORM",
            Kind::Heatwave => "HEATWAVE",
            Kind::Blackout => "BLACKOUT",
            Kind::Curfew => "CURFEW",
            Kind::Unrest => "UNREST",
            Kind::Hunted => "HUNTED",
            Kind::Jammed => "JAMMED",
            Kind::Viral => "VIRAL",
        }
    }

    /// One line: what it does to the night.
    pub fn desc(self) -> &'static str {
        ""
    }

    /// Weather: at most one at a time, and none off world.
    pub fn weather(self) -> bool {
        matches!(self, Kind::Snow | Kind::Fog | Kind::Storm | Kind::Heatwave)
    }

    /// How much harder it makes things: added to the souls paid (0.1 is 10%).
    pub fn bonus(self) -> f32 {
        0.1
    }
}

/// State for one descent (`Game::conditions`).
#[derive(Clone, Default)]
pub struct Conditions {}

impl Game {
    /// Once a tick, after the vehicles and before the world. `dt` is world time (slowed by QTEs).
    pub(crate) fn step_conditions(&mut self, _inp: &Input, _dt: f32) {}
}
