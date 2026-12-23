//! Rebindable keys. Each action has a default; the player's choices are saved by name in
//! `Settings::keys`. The mouse buttons (punch, grab, aim) stay on the mouse.

use macroquad::input::KeyCode;
use std::collections::BTreeMap;

pub struct Action {
    pub id: &'static str,
    pub label: &'static str,
    pub default: KeyCode,
}

pub const ACTIONS: [Action; 15] = [
    Action { id: "left", label: "Move left", default: KeyCode::A },
    Action { id: "right", label: "Move right", default: KeyCode::D },
    Action { id: "up", label: "Up / climb", default: KeyCode::W },
    Action { id: "down", label: "Down / drop through", default: KeyCode::S },
    Action { id: "jump", label: "Jump / fly", default: KeyCode::Space },
    Action { id: "dash", label: "Dash / sprint", default: KeyCode::LeftShift },
    Action { id: "slam", label: "Stomp / slam", default: KeyCode::Q },
    Action { id: "power", label: "Use power", default: KeyCode::F },
    Action { id: "use", label: "Eat / absorb / take", default: KeyCode::E },
    Action { id: "disguise", label: "Disguise on / off", default: KeyCode::H },
    Action { id: "drop", label: "Drop the gun", default: KeyCode::G },
    Action { id: "recall", label: "Recall (hold)", default: KeyCode::R },
    Action { id: "controls", label: "Controls card", default: KeyCode::F1 },
    Action { id: "sense", label: "Hunting sense", default: KeyCode::V },
    Action { id: "call", label: "Call the ship (hold)", default: KeyCode::X },
];

pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;
pub const UP: usize = 2;
pub const DOWN: usize = 3;
pub const JUMP: usize = 4;
pub const DASH: usize = 5;
pub const SLAM: usize = 6;
pub const POWER: usize = 7;
pub const USE: usize = 8;
pub const DISGUISE: usize = 9;
pub const DROP: usize = 10;
pub const RECALL: usize = 11;
pub const CONTROLS: usize = 12;
pub const SENSE: usize = 13;
pub const CALL: usize = 14;

/// Keys a player may bind, with the names saved and shown.
const NAMES: &[(KeyCode, &str)] = &[
    (KeyCode::A, "A"), (KeyCode::B, "B"), (KeyCode::C, "C"), (KeyCode::D, "D"), (KeyCode::E, "E"), (KeyCode::F, "F"), (KeyCode::G, "G"),
    (KeyCode::H, "H"), (KeyCode::I, "I"), (KeyCode::J, "J"), (KeyCode::K, "K"), (KeyCode::L, "L"), (KeyCode::M, "M"), (KeyCode::N, "N"),
    (KeyCode::O, "O"), (KeyCode::P, "P"), (KeyCode::Q, "Q"), (KeyCode::R, "R"), (KeyCode::S, "S"), (KeyCode::T, "T"), (KeyCode::U, "U"),
    (KeyCode::V, "V"), (KeyCode::W, "W"), (KeyCode::X, "X"), (KeyCode::Y, "Y"), (KeyCode::Z, "Z"),
    (KeyCode::Key0, "0"), (KeyCode::Key1, "1"), (KeyCode::Key2, "2"), (KeyCode::Key3, "3"), (KeyCode::Key4, "4"),
    (KeyCode::Key5, "5"), (KeyCode::Key6, "6"), (KeyCode::Key7, "7"), (KeyCode::Key8, "8"), (KeyCode::Key9, "9"),
    (KeyCode::Space, "SPACE"), (KeyCode::LeftShift, "L-SHIFT"), (KeyCode::RightShift, "R-SHIFT"), (KeyCode::LeftControl, "L-CTRL"),
    (KeyCode::RightControl, "R-CTRL"), (KeyCode::LeftAlt, "L-ALT"), (KeyCode::RightAlt, "R-ALT"), (KeyCode::Tab, "TAB"), (KeyCode::CapsLock, "CAPS"),
    (KeyCode::Up, "UP"), (KeyCode::Down, "DOWN"), (KeyCode::Left, "LEFT"), (KeyCode::Right, "RIGHT"),
    (KeyCode::Comma, ","), (KeyCode::Period, "."), (KeyCode::Slash, "/"), (KeyCode::Semicolon, ";"),
    (KeyCode::Apostrophe, "'"), (KeyCode::LeftBracket, "["), (KeyCode::RightBracket, "]"), (KeyCode::Backslash, "\\"),
    (KeyCode::Minus, "-"), (KeyCode::Equal, "="), (KeyCode::GraveAccent, "`"),
    (KeyCode::F1, "F1"), (KeyCode::F2, "F2"), (KeyCode::F3, "F3"), (KeyCode::F4, "F4"), (KeyCode::F5, "F5"), (KeyCode::F6, "F6"),
    (KeyCode::F7, "F7"), (KeyCode::F8, "F8"), (KeyCode::F9, "F9"), (KeyCode::F10, "F10"),
    (KeyCode::Kp0, "NUM 0"), (KeyCode::Kp1, "NUM 1"), (KeyCode::Kp2, "NUM 2"), (KeyCode::Kp3, "NUM 3"), (KeyCode::Kp4, "NUM 4"),
    (KeyCode::Kp5, "NUM 5"), (KeyCode::Kp6, "NUM 6"), (KeyCode::Kp7, "NUM 7"), (KeyCode::Kp8, "NUM 8"), (KeyCode::Kp9, "NUM 9"),
];

pub fn name(k: KeyCode) -> &'static str {
    NAMES.iter().find(|(c, _)| *c == k).map(|(_, n)| *n).unwrap_or("?")
}

pub fn from_name(s: &str) -> Option<KeyCode> {
    NAMES.iter().find(|(_, n)| *n == s).map(|(c, _)| *c)
}

/// Can this key be bound? (Escape and Enter stay for menus.)
pub fn bindable(k: KeyCode) -> bool {
    NAMES.iter().any(|(c, _)| *c == k)
}

/// The live bindings.
#[derive(Clone)]
pub struct Binds(pub [KeyCode; 15]);

impl Binds {
    pub fn from_settings(saved: &BTreeMap<String, String>) -> Binds {
        let mut b = [KeyCode::Space; 15];
        for (i, a) in ACTIONS.iter().enumerate() {
            b[i] = saved.get(a.id).and_then(|n| from_name(n)).unwrap_or(a.default);
        }
        Binds(b)
    }

    pub fn save(&self) -> BTreeMap<String, String> {
        ACTIONS
            .iter()
            .enumerate()
            .filter(|(i, a)| self.0[*i] != a.default)
            .map(|(i, a)| (a.id.to_string(), name(self.0[i]).to_string()))
            .collect()
    }

    pub fn key(&self, i: usize) -> KeyCode {
        self.0[i]
    }

    pub fn label(&self, i: usize) -> &'static str {
        name(self.0[i])
    }
}
