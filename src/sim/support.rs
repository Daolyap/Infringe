//! What the ship will send you: hold the call key and enter the signal.

use super::game::Game;
use super::player::Input;

/// Something the ship can send. `GameCfg::support` lists what you brought (up to four).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Call {
    /// A burning beam walked along the street.
    Lash,
    /// A pod of meat, dropped hard on whoever's under it.
    Pod,
    /// Spores: everyone who breathes them turns on everyone else.
    Spores,
    /// A tendril from the sky takes what you point at.
    Tendril,
    /// A growth that lashes at anything near it.
    Polyp,
    /// The sky goes out for a while.
    Eclipse,
}

impl Call {
    pub const ALL: [Call; 6] = [Call::Lash, Call::Pod, Call::Spores, Call::Tendril, Call::Polyp, Call::Eclipse];

    pub fn id(self) -> &'static str {
        match self {
            Call::Lash => "lash",
            Call::Pod => "pod",
            Call::Spores => "spores",
            Call::Tendril => "tendril",
            Call::Polyp => "polyp",
            Call::Eclipse => "eclipse",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Call::Lash => "THE LASH",
            Call::Pod => "MEAT POD",
            Call::Spores => "SPORES",
            Call::Tendril => "TENDRIL",
            Call::Polyp => "POLYP",
            Call::Eclipse => "ECLIPSE",
        }
    }

    pub fn desc(self) -> &'static str {
        ""
    }
}

/// State for one descent (`Game::support`).
#[derive(Clone, Default)]
pub struct Support {}

impl Game {
    /// While the call key is held: the input you get instead (the move keys went into the signal).
    pub(crate) fn support_input(&mut self, _inp: &Input) -> Option<Input> {
        None
    }

    /// Once a tick, after the vehicles and before the world. `dt` is world time (slowed by QTEs).
    pub(crate) fn step_support(&mut self, _inp: &Input, _dt: f32) {}
}
