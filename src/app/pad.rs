//! A game controller through XInput (Xbox-style pads, which is what most PC pads speak).
//! macroquad has no gamepad support; on Windows we read XInput directly through `winapi`,
//! elsewhere the pad simply never reports anything. Polled once a frame from the main loop.
//!
//! Layout: left stick / d-pad move, right stick aims, A jump, X punch (hold to smash),
//! B grab / throw, Y stomp / slam, RB dash / sprint, LB power (hold for the Lance), RT punch,
//! L3 held plus the d-pad signals the ship, LT eat / absorb / take, d-pad up disguise, d-pad down drop the gun, Back (hold) recall,
//! Start pause. Menus: d-pad or left stick, A chooses, B backs out.

#[cfg(windows)]
use macroquad::math::vec2;
use macroquad::math::Vec2;
use std::cell::RefCell;

pub const UP: u32 = 0x0001;
pub const DOWN: u32 = 0x0002;
pub const LEFT: u32 = 0x0004;
pub const RIGHT: u32 = 0x0008;
pub const START: u32 = 0x0010;
pub const BACK: u32 = 0x0020;
pub const L3: u32 = 0x0040;
pub const R3: u32 = 0x0080;
pub const LB: u32 = 0x0100;
pub const RB: u32 = 0x0200;
pub const A: u32 = 0x1000;
pub const B: u32 = 0x2000;
pub const X: u32 = 0x4000;
pub const Y: u32 = 0x8000;
/// Triggers past half-way, and the left stick pushed hard, as buttons.
pub const LT: u32 = 1 << 16;
pub const RT: u32 = 1 << 17;
pub const S_UP: u32 = 1 << 18;
pub const S_DOWN: u32 = 1 << 19;
pub const S_LEFT: u32 = 1 << 20;
pub const S_RIGHT: u32 = 1 << 21;

#[derive(Clone, Copy, Default, Debug)]
pub struct State {
    pub buttons: u32,
    /// Sticks, -1..1, y pointing down the screen.
    pub l: Vec2,
    pub r: Vec2,
}

#[derive(Default)]
struct Pad {
    now: State,
    prev: State,
    /// The pad was the last thing touched (not the mouse or keyboard).
    active: bool,
}

thread_local! {
    static PAD: RefCell<Pad> = RefCell::new(Pad::default());
}

fn dead(v: Vec2) -> Vec2 {
    let m = v.length();
    if m < 0.24 {
        Vec2::ZERO
    } else {
        v / m * ((m - 0.24) / 0.76).min(1.0)
    }
}

#[cfg(windows)]
fn read() -> Option<State> {
    use winapi::um::xinput::{XInputGetState, XINPUT_STATE};
    for i in 0..4 {
        let mut st: XINPUT_STATE = unsafe { std::mem::zeroed() };
        if unsafe { XInputGetState(i, &mut st) } == 0 {
            let g = st.Gamepad;
            let n = |v: i16| v as f32 / 32767.0;
            let mut s = State {
                buttons: g.wButtons as u32,
                l: dead(vec2(n(g.sThumbLX), -n(g.sThumbLY))),
                r: dead(vec2(n(g.sThumbRX), -n(g.sThumbRY))),
            };
            if g.bLeftTrigger > 128 {
                s.buttons |= LT;
            }
            if g.bRightTrigger > 128 {
                s.buttons |= RT;
            }
            return Some(s);
        }
    }
    None
}

#[cfg(not(windows))]
fn read() -> Option<State> {
    None
}

/// Read the pad. Call once a frame, before anything asks about it.
pub fn poll() {
    let st = read().unwrap_or_default();
    let mut st = st;
    if st.l.y < -0.6 {
        st.buttons |= S_UP;
    }
    if st.l.y > 0.6 {
        st.buttons |= S_DOWN;
    }
    if st.l.x < -0.6 {
        st.buttons |= S_LEFT;
    }
    if st.l.x > 0.6 {
        st.buttons |= S_RIGHT;
    }
    let touched_pad = st.buttons != 0 || st.r.length() > 0.0;
    let touched_kb = macroquad::input::mouse_delta_position().length() > 0.001 || macroquad::input::get_last_key_pressed().is_some();
    PAD.with(|p| {
        let mut p = p.borrow_mut();
        p.prev = p.now;
        p.now = st;
        if touched_pad {
            p.active = true;
        } else if touched_kb {
            p.active = false;
        }
    });
}

pub fn state() -> State {
    PAD.with(|p| p.borrow().now)
}

pub fn down(b: u32) -> bool {
    PAD.with(|p| p.borrow().now.buttons & b != 0)
}

pub fn pressed(b: u32) -> bool {
    PAD.with(|p| {
        let p = p.borrow();
        p.now.buttons & b != 0 && p.prev.buttons & b == 0
    })
}

/// The pad is in use (so aim with the right stick and hide the mouse reticle).
pub fn active() -> bool {
    PAD.with(|p| p.borrow().active)
}

/// Menu helpers.
pub fn menu_down() -> bool {
    pressed(DOWN) || pressed(S_DOWN)
}
pub fn menu_up() -> bool {
    pressed(UP) || pressed(S_UP)
}
pub fn menu_left() -> bool {
    pressed(LEFT) || pressed(S_LEFT)
}
pub fn menu_right() -> bool {
    pressed(RIGHT) || pressed(S_RIGHT)
}
pub fn menu_ok() -> bool {
    pressed(A)
}
pub fn menu_back() -> bool {
    pressed(B)
}
