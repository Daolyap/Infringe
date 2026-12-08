//! People: 12-point stick skeletons drawn as limbs of flesh and cloth.
//! While healthy they're posed procedurally (walk, run, flee) on the ground
//! they stand on; hit hard they go limp and become verlet ragdolls that
//! collide with the grid. A big enough blow severs the limb it lands on
//! (both ends bleed) or bursts it into flesh, bone and blood.

use super::material::{Kind, Mat};
use super::rng::Rng;
use super::world::{World, DT, F_PROP, GRAVITY};

pub const HEAD: usize = 0;
pub const NECK: usize = 1;
pub const CHEST: usize = 2;
pub const PELVIS: usize = 3;
pub const L_ELBOW: usize = 4;
pub const L_HAND: usize = 5;
pub const R_ELBOW: usize = 6;
pub const R_HAND: usize = 7;
pub const L_KNEE: usize = 8;
pub const L_FOOT: usize = 9;
pub const R_KNEE: usize = 10;
pub const R_FOOT: usize = 11;
pub const NPTS: usize = 12;

/// Bones: (a, b, part). The part says how it's drawn and how tough it is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Head,
    Neck,
    Torso,
    Belly,
    UpperArm,
    Forearm,
    Thigh,
    Shin,
}

pub const BONES: [(usize, usize, Part); 11] = [
    (HEAD, NECK, Part::Head),
    (NECK, CHEST, Part::Neck),
    (CHEST, PELVIS, Part::Torso),
    (NECK, L_ELBOW, Part::UpperArm),
    (L_ELBOW, L_HAND, Part::Forearm),
    (NECK, R_ELBOW, Part::UpperArm),
    (R_ELBOW, R_HAND, Part::Forearm),
    (PELVIS, L_KNEE, Part::Thigh),
    (L_KNEE, L_FOOT, Part::Shin),
    (PELVIS, R_KNEE, Part::Thigh),
    (R_KNEE, R_FOOT, Part::Shin),
];
// Index of the belly bone is the torso; Part::Belly is reserved for later.

impl Part {
    /// Energy that tears it off at the joint.
    pub fn sever_e(self) -> f32 {
        match self {
            Part::Head => 520.0,
            Part::Neck => 700.0,
            Part::Torso | Part::Belly => 1400.0,
            Part::UpperArm | Part::Thigh => 480.0,
            Part::Forearm | Part::Shin => 360.0,
        }
    }
    /// Energy that bursts it.
    pub fn burst_e(self) -> f32 {
        match self {
            Part::Head => 700.0,
            Part::Neck => 900.0,
            Part::Torso | Part::Belly => 1300.0,
            _ => 900.0,
        }
    }
    pub fn radius(self) -> i32 {
        match self {
            Part::Head => 4,
            Part::Neck => 2,
            Part::Torso | Part::Belly => 4,
            Part::UpperArm | Part::Thigh => 2,
            Part::Forearm | Part::Shin => 2,
        }
    }
    pub fn vital(self) -> bool {
        matches!(self, Part::Head | Part::Neck | Part::Torso)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
    pub px: f32,
    pub py: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// Posed on their feet.
    Up,
    /// Limp (knocked down or dead); `t` counts the time down.
    Limp,
}

/// What a calm civilian is doing (life.rs hands these out).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Walk,
    /// On the phone, strolling.
    Phone,
    /// Stopped to talk (to whoever `look_x` points at).
    Chat,
    /// In line outside a shop.
    Queue,
    /// Phone held up at whatever's happening.
    Film,
    /// Arms up for you (Saviour).
    Cheer,
    /// Down, hands over the head, in a huddle.
    Cower,
    /// On their knees before you, arms raised (the Church of the Falling Light).
    Kneel,
    /// Stopped dead, staring at something they can't place (you, undisguised).
    Stare,
}

#[derive(Clone, Debug)]
pub struct Look {
    pub skin: [u8; 3],
    pub hair: [u8; 3],
    pub top: [u8; 3],
    pub legs: [u8; 3],
    pub shoes: [u8; 3],
    pub bald: bool,
}

#[derive(Clone, Debug)]
pub struct Bleeder {
    pub pt: usize,
    /// Drops per second, falling off.
    pub rate: f32,
    /// Spurts along this direction (the stump's way out).
    pub dir: (f32, f32),
}

pub struct Person {
    /// The 12 joints, then a copy of a joint for each severed piece.
    pub pts: Vec<Pt>,
    /// Each bone's two points (a severed bone's `a` is its piece's own copy).
    pub ends: [(usize, usize); 11],
    /// Bone rest lengths; `cut[i]` once severed (the bone's b end is free).
    pub len: [f32; 11],
    pub cut: [bool; 11],
    /// Fractured bones (crippled without severing: causes limping or crawling).
    pub crippled: [bool; 11],
    /// Burst bones are gone entirely.
    pub gone: [bool; 11],
    /// Blood-loss and post-mortem pallor (0..1).
    pub pale: f32,
    pub state: State,
    pub alive: bool,
    /// Blood left (litres ~ 5).
    pub blood: f32,
    pub look: Look,
    pub facing: f32,
    /// Feet anchor while Up.
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub walk_speed: f32,
    pub phase: f32,
    pub fleeing: f32,
    pub flee_from: f32,
    pub down_t: f32,
    pub still_t: f32,
    pub asleep: bool,
    pub bleeders: Vec<Bleeder>,
    /// Blood on their clothes (0..1), from their own wounds and others'.
    pub soaked: f32,
    pub id: u32,
    pub role: Role,
    /// Seconds left in which hitting something counts the whole body's
    /// speed (thrown by you: walls break, bodies burst).
    pub thrown_t: f32,
    /// In your grip (pinned to your hand by `Game`).
    pub held: bool,
    /// Thrown impacts so far (tests, sound).
    pub impacts: u32,
    /// Fighters: where to stand (set by the game each tick) and what to aim at.
    pub goal_x: Option<f32>,
    pub aim_at: Option<(f32, f32)>,
    /// Crouched in cover (0..1) and a shot's kick on the arms.
    pub crouch: f32,
    pub recoil: f32,
    /// Fighters' nerve: they break and run under it.
    pub morale: f32,
    /// You did this to them (deaths you're blamed for).
    pub blamed: bool,
    dead_logged: bool,
    /// On the phone to the police (a witness).
    pub calling: bool,
    /// Health for those who fight back (police, soldiers); civilians die by wounds.
    pub armed: Option<super::police::Gun>,
    /// Powers' marks: cold (frozen solid at 1), seconds left on fire, how
    /// charred (0..1), radiation and poison doses, seconds as a thrall,
    /// and how electrified (drawn as a flicker).
    pub chill: f32,
    pub burning: f32,
    pub char_: f32,
    pub rad: f32,
    pub poison: f32,
    pub thrall: f32,
    pub shock: f32,
    /// Has broken and run at least once.
    pub panicked: bool,
    /// Someone they're fighting in a street event (not you).
    pub foe: Option<u32>,
    /// Cuts from glass they went through.
    pub cuts: u32,
    pub act: Act,
    /// Seconds left of `act`.
    pub act_t: f32,
    /// Where they're looking while they do it.
    pub look_x: f32,
    /// Of the Church of the Falling Light: they come to you, kneel, film,
    /// never run and never call it in.
    pub believer: bool,
    /// Seconds they've had a good look at you undisguised (the reaction
    /// ladder: stare, film or back off, flee), and seconds left backing away.
    pub noticed: f32,
    pub wary: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Civilian,
    Police,
    Swat,
    Army,
    Gang,
}

impl Role {
    pub fn innocent(self) -> bool {
        self == Role::Civilian
    }
    pub fn fights(self) -> bool {
        !matches!(self, Role::Civilian)
    }
}

const SKINS: [[u8; 3]; 6] = [[236, 196, 168], [214, 168, 132], [176, 124, 92], [132, 88, 60], [94, 62, 44], [226, 184, 150]];
const HAIRS: [[u8; 3]; 6] = [[40, 30, 24], [90, 60, 36], [20, 18, 18], [170, 130, 80], [120, 120, 118], [130, 50, 30]];
const TOPS: [[u8; 3]; 10] = [
    [200, 60, 50],
    [60, 90, 150],
    [230, 220, 200],
    [60, 120, 80],
    [40, 40, 46],
    [210, 170, 60],
    [130, 70, 140],
    [90, 140, 170],
    [180, 110, 80],
    [220, 140, 160],
];
const LEGS: [[u8; 3]; 6] = [[50, 60, 90], [40, 40, 44], [110, 96, 70], [70, 80, 100], [90, 60, 50], [150, 140, 120]];

impl Person {
    pub fn new(x: f32, y: f32, rng: &mut Rng, id: u32) -> Person {
        let look = Look {
            skin: SKINS[rng.below(SKINS.len() as u32) as usize],
            hair: HAIRS[rng.below(HAIRS.len() as u32) as usize],
            top: TOPS[rng.below(TOPS.len() as u32) as usize],
            legs: LEGS[rng.below(LEGS.len() as u32) as usize],
            shoes: if rng.coin() { [30, 28, 28] } else { [200, 200, 196] },
            bald: rng.chance(0.15),
        };
        let mut p = Person {
            pts: vec![Pt { x, y, px: x, py: y }; NPTS],
            ends: BONES.map(|(a, b, _)| (a, b)),
            len: [0.0; 11],
            cut: [false; 11],
            crippled: [false; 11],
            gone: [false; 11],
            pale: 0.0,
            state: State::Up,
            alive: true,
            blood: 5.0,
            look,
            facing: if rng.coin() { 1.0 } else { -1.0 },
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            walk_speed: rng.range(28.0, 42.0),
            phase: rng.range(0.0, 6.28),
            fleeing: 0.0,
            flee_from: 0.0,
            down_t: 0.0,
            still_t: 0.0,
            asleep: false,
            bleeders: Vec::new(),
            soaked: 0.0,
            id,
            role: Role::Civilian,
            thrown_t: 0.0,
            held: false,
            impacts: 0,
            armed: None,
            goal_x: None,
            aim_at: None,
            crouch: 0.0,
            recoil: 0.0,
            morale: 1.0,
            blamed: false,
            dead_logged: false,
            calling: false,
            chill: 0.0,
            burning: 0.0,
            char_: 0.0,
            rad: 0.0,
            poison: 0.0,
            thrall: 0.0,
            shock: 0.0,
            panicked: false,
            foe: None,
            cuts: 0,
            act: Act::Walk,
            act_t: 0.0,
            look_x: x,
            believer: false,
            noticed: 0.0,
            wary: 0.0,
        };
        p.pose(0.0);
        for (i, (a, b, _)) in BONES.iter().enumerate() {
            let (pa, pb) = (p.pts[*a], p.pts[*b]);
            p.len[i] = ((pa.x - pb.x).powi(2) + (pa.y - pb.y).powi(2)).sqrt();
        }
        for q in p.pts.iter_mut() {
            q.px = q.x;
            q.py = q.y;
        }
        p
    }

    /// Standing/walking pose around the feet anchor; `speed` sets the stride.
    fn pose(&mut self, speed: f32) {
        let f = self.facing;
        let (x, y) = (self.x, self.y);
        let limping = self.has_limp();
        let run = (speed / 120.0).clamp(0.0, 1.0);
        let walk = (speed / 30.0).clamp(0.0, 1.0);
        let s = self.phase.sin();
        let c = self.phase.cos();
        let stride = (7.0 * walk + 5.0 * run) * if limping { 0.65 } else { 1.0 };
        // Upright at rest (the head over the shoulders); leaning into a run or a limp.
        let lean = f * (0.2 + 4.0 * run + if limping { 3.5 } else { 0.0 });
        let bob = -(c.abs()) * 1.5 * walk + if limping && s > 0.0 { 2.8 * s } else { 0.0 };
        let set = |p: &mut Pt, nx: f32, ny: f32| {
            // Keep the old position as "previous" so velocity carries into a ragdoll.
            p.px = p.x;
            p.py = p.y;
            p.x = nx;
            p.y = ny;
        };
        let pel = (x, y - 22.0 + bob);
        let chest = (x + lean * 0.6, y - 33.0 + bob);
        let neck = (x + lean, y - 39.0 + bob);
        let head = (x + lean * 1.1 + f * 0.3, y - 44.0 + bob);
        set(&mut self.pts[PELVIS], pel.0, pel.1);
        set(&mut self.pts[CHEST], chest.0, chest.1);
        set(&mut self.pts[NECK], neck.0, neck.1);
        set(&mut self.pts[HEAD], head.0, head.1);
        // Legs: feet swing opposite, knees forward.
        let lf = (x + f * s * stride, y - (s.max(0.0) * 3.0 * walk));
        let rf = (x - f * s * stride, y - ((-s).max(0.0) * 3.0 * walk));
        set(&mut self.pts[L_FOOT], lf.0, lf.1);
        set(&mut self.pts[R_FOOT], rf.0, rf.1);
        set(&mut self.pts[L_KNEE], (pel.0 + lf.0) * 0.5 + f * 2.5, y - 11.0 + bob * 0.5);
        set(&mut self.pts[R_KNEE], (pel.0 + rf.0) * 0.5 + f * 2.5, y - 11.0 + bob * 0.5);
        // Arms swing against the legs; up and flailing when fleeing.
        let panic = (self.fleeing > 0.0) as i32 as f32;
        let la = -s * (4.0 + 6.0 * run);
        let le = (neck.0 + f * la * 0.5, neck.1 + 8.0 - panic * 10.0);
        let lh = (neck.0 + f * la, neck.1 + 15.0 - panic * (18.0 + c * 4.0));
        let re = (neck.0 - f * la * 0.5, neck.1 + 8.0 - panic * 9.0);
        let rh = (neck.0 - f * la, neck.1 + 15.0 - panic * (17.0 - c * 4.0));
        set(&mut self.pts[L_ELBOW], le.0, le.1);
        set(&mut self.pts[L_HAND], lh.0, lh.1);
        set(&mut self.pts[R_ELBOW], re.0, re.1);
        set(&mut self.pts[R_HAND], rh.0, rh.1);
        // What they're doing with their hands.
        let tt = self.phase;
        match self.act {
            Act::Phone => {
                set(&mut self.pts[R_ELBOW], neck.0 - f * 1.0, neck.1 + 7.0);
                set(&mut self.pts[R_HAND], head.0 - f * 0.5, head.1 + 2.0);
            }
            Act::Film => {
                // Both hands up, phone out at arm's length.
                let d = if self.look_x >= x { 1.0 } else { -1.0 };
                set(&mut self.pts[L_ELBOW], neck.0 + d * 5.0, neck.1 + 5.0);
                set(&mut self.pts[L_HAND], neck.0 + d * 10.0, neck.1 + 1.0);
                set(&mut self.pts[R_ELBOW], neck.0 + d * 4.0, neck.1 + 6.0);
                set(&mut self.pts[R_HAND], neck.0 + d * 9.0, neck.1 + 2.0);
            }
            Act::Cheer => {
                let hop = (tt * 2.2).sin().abs() * 3.0;
                set(&mut self.pts[L_ELBOW], neck.0 + 5.0, neck.1 - 3.0 - hop);
                set(&mut self.pts[L_HAND], neck.0 + 5.0 + (tt * 3.0).sin() * 2.0, neck.1 - 12.0 - hop);
                set(&mut self.pts[R_ELBOW], neck.0 - 5.0, neck.1 - 3.0 - hop);
                set(&mut self.pts[R_HAND], neck.0 - 5.0 - (tt * 3.0).sin() * 2.0, neck.1 - 12.0 - hop);
            }
            Act::Cower => {
                set(&mut self.pts[L_ELBOW], head.0 + 5.0, head.1 + 5.0);
                set(&mut self.pts[L_HAND], head.0 + 2.0, head.1 - 1.0);
                set(&mut self.pts[R_ELBOW], head.0 - 5.0, head.1 + 5.0);
                set(&mut self.pts[R_HAND], head.0 - 2.0, head.1 - 1.0);
            }
            Act::Chat => {
                // Talking with one hand.
                let g = (tt * 1.3).sin();
                set(&mut self.pts[L_ELBOW], neck.0 + f * 3.0, neck.1 + 8.0);
                set(&mut self.pts[L_HAND], neck.0 + f * (7.0 + g * 2.0), neck.1 + 6.0 - g.max(0.0) * 4.0);
            }
            Act::Queue => {
                set(&mut self.pts[L_HAND], neck.0 + f * 2.0, neck.1 + 14.0);
                set(&mut self.pts[R_HAND], neck.0 + f * 3.0, neck.1 + 14.0);
            }
            Act::Kneel => {
                // Arms raised to you, bowing and rising.
                let d = if self.look_x >= x { 1.0 } else { -1.0 };
                let bow = ((tt * 0.9).sin() * 0.5 + 0.5) * 4.0;
                set(&mut self.pts[HEAD], head.0 + d * bow * 0.6, head.1 + bow);
                set(&mut self.pts[L_ELBOW], neck.0 + d * 6.0, neck.1 - 2.0 + bow);
                set(&mut self.pts[L_HAND], neck.0 + d * 11.0, neck.1 - 10.0 + bow);
                set(&mut self.pts[R_ELBOW], neck.0 + d * 5.0, neck.1 - 1.0 + bow);
                set(&mut self.pts[R_HAND], neck.0 + d * 9.0, neck.1 - 11.0 + bow);
            }
            Act::Stare => {
                // Arms still at the sides, the head pushed a little forward.
                let d = if self.look_x >= x { 1.0 } else { -1.0 };
                set(&mut self.pts[HEAD], head.0 + d * 0.8, head.1 + 0.4);
                set(&mut self.pts[L_HAND], neck.0 + d * 1.0, neck.1 + 15.0);
                set(&mut self.pts[R_HAND], neck.0 - d * 0.5, neck.1 + 15.0);
            }
            Act::Walk => {}
        }
        // Aiming: both arms out along the line to the target.
        if let Some((tx, ty)) = self.aim_at {
            let sh = (neck.0, neck.1 + 3.0);
            let (dx, dy) = (tx - sh.0, ty - sh.1);
            let l = (dx * dx + dy * dy).sqrt().max(1.0);
            let (ux, uy) = (dx / l, dy / l);
            let kick = self.recoil * 3.0;
            let hand = (sh.0 + ux * (15.0 - kick), sh.1 + uy * (15.0 - kick) - kick * 0.5);
            let elbow = (sh.0 + ux * 7.0, sh.1 + uy * 7.0 + 2.0);
            set(&mut self.pts[L_ELBOW], elbow.0, elbow.1);
            set(&mut self.pts[L_HAND], hand.0, hand.1);
            set(&mut self.pts[R_ELBOW], elbow.0 - ux * 1.0, elbow.1 + 1.0);
            set(&mut self.pts[R_HAND], hand.0 - ux * 2.0, hand.1 + 1.0);
        }
        // Crouching behind cover: everything above the knees comes down.
        if self.crouch > 0.01 {
            let d = self.crouch * 12.0;
            for i in [HEAD, NECK, CHEST, PELVIS, L_ELBOW, L_HAND, R_ELBOW, R_HAND] {
                self.pts[i].y += d;
            }
            for i in [L_KNEE, R_KNEE] {
                self.pts[i].x += self.facing * d * 0.6;
                self.pts[i].y += d * 0.5;
            }
        }
    }

    /// Walk in place as a puppet (your disguise): put the feet at (x, y)
    /// and stride at `speed`.
    pub fn mime(&mut self, x: f32, y: f32, facing: f32, speed: f32) {
        self.x = x;
        self.y = y;
        self.facing = facing;
        self.phase += speed * DT * 0.16;
        self.pose(speed);
    }

    /// The Church of the Falling Light's white, with a gold cord.
    pub fn dress_believer(&mut self) {
        self.believer = true;
        self.look.top = [232, 228, 216];
        self.look.legs = [222, 218, 206];
        self.look.shoes = [196, 160, 64];
    }

    /// A dead rival's body in its suit.
    pub fn dress_rival(&mut self, kind: super::rival::RKind) {
        match kind {
            super::rival::RKind::Paragon => {
                self.look.top = [226, 222, 210];
                self.look.legs = [40, 58, 120];
                self.look.shoes = [200, 166, 60];
                self.look.hair = [210, 180, 90];
            }
            super::rival::RKind::Carrion => {
                self.look.top = [70, 16, 22];
                self.look.legs = [28, 26, 30];
                self.look.shoes = [20, 20, 22];
                self.look.bald = true;
            }
            super::rival::RKind::Blitz => {
                self.look.top = [236, 200, 40];
                self.look.legs = [30, 52, 150];
                self.look.shoes = [236, 200, 40];
                self.look.hair = [60, 110, 230];
            }
            super::rival::RKind::Bulwark => {
                self.look.top = [92, 88, 82];
                self.look.legs = [58, 46, 34];
                self.look.shoes = [40, 34, 28];
                self.look.skin = [128, 122, 116];
                self.look.bald = true;
            }
        }
    }

    pub fn dress(&mut self, role: Role) {
        self.role = role;
        match role {
            Role::Police => {
                self.look.top = [24, 30, 52];
                self.look.legs = [20, 22, 30];
                self.look.shoes = [14, 14, 16];
                self.look.hair = [16, 18, 28]; // the cap
                self.look.bald = false;
                self.armed = Some(super::police::Gun::pistol());
            }
            Role::Swat => {
                self.look.top = [34, 36, 40];
                self.look.legs = [30, 32, 36];
                self.look.shoes = [14, 14, 16];
                self.look.hair = [22, 24, 28];
                self.armed = Some(super::police::Gun::rifle());
            }
            Role::Army => {
                self.look.top = [74, 82, 52];
                self.look.legs = [66, 72, 46];
                self.look.shoes = [30, 26, 20];
                self.look.hair = [70, 78, 50];
                self.armed = Some(super::police::Gun::rifle());
            }
            Role::Gang => {
                self.look.top = [30, 30, 30];
                self.armed = Some(super::police::Gun::pistol());
            }
            Role::Civilian => self.armed = None,
        }
        if role.fights() {
            self.walk_speed = 40.0;
        }
    }

    pub fn centre(&self) -> (f32, f32) {
        (self.pts[CHEST].x, self.pts[CHEST].y)
    }

    pub fn legs_ok(&self) -> bool {
        (7..11).all(|i| !self.cut[i] && !self.gone[i]) && !self.both_legs_crippled()
    }

    pub fn both_legs_crippled(&self) -> bool {
        let l_bad = self.cut[7] || self.gone[7] || self.crippled[7] || self.cut[8] || self.gone[8] || self.crippled[8];
        let r_bad = self.cut[9] || self.gone[9] || self.crippled[9] || self.cut[10] || self.gone[10] || self.crippled[10];
        l_bad && r_bad
    }

    pub fn has_limp(&self) -> bool {
        (7..11).any(|i| self.crippled[i]) && !self.both_legs_crippled()
    }

    /// Fall limp (keeps current velocity).
    pub fn go_limp(&mut self) {
        if self.state == State::Up {
            self.state = State::Limp;
            self.down_t = 0.0;
        }
        self.asleep = false;
        self.still_t = 0.0;
    }

    pub(crate) fn kill(&mut self) {
        self.alive = false;
        self.go_limp();
    }
}

fn blocks(m: Mat) -> bool {
    matches!(m.kind(), Kind::Solid | Kind::Powder)
}

/// Blocks someone walking: furniture stands behind them in the cutaway, so
/// they pass in front of it.
fn blocks_walk(w: &World, x: i32, y: i32) -> bool {
    if !w.inside(x, y) {
        return true;
    }
    let i = w.idx(x as usize, y as usize);
    blocks(Mat::from_u8(w.mat[i])) && w.flags[i] & F_PROP == 0
}

#[derive(Clone, Debug, PartialEq)]
pub enum Happened {
    Died { id: u32, x: f32, y: f32, role: Role, blamed: bool },
    Severed { id: u32, part: Part },
    Burst { id: u32, part: Part },
    Knocked { id: u32 },
}

/// Litres per cell of blood: a body (5 L) holds 500 cells' worth.
pub const DROP_L: f32 = 0.02;

pub struct People {
    pub list: Vec<Person>,
    pub rng: Rng,
    pub next_id: u32,
    pub log: Vec<Happened>,
    /// Hard cap on simulating limp bodies; the oldest still ones sleep first.
    pub max_awake: usize,
    /// Hits made while this is set are yours (the game sets it round your blows).
    pub blame: bool,
    /// When set, `hit` lands only on this person (a fist meant for one).
    pub only: Option<u32>,
    /// Civilians who have broken and run (each counts once).
    pub terrified: u32,
    /// Share of alarmed civilians at a safe distance who film instead of
    /// running (life.rs sets it from your standing).
    pub film_k: f32,
}

/// Filming only happens this far (cells) from the trouble.
pub const FILM_SAFE_M: f32 = 120.0;

impl People {
    pub fn new(seed: u64) -> People {
        People { list: Vec::new(), rng: Rng::new(seed ^ 0xB0D1E5), next_id: 1, log: Vec::new(), max_awake: 120, blame: true, terrified: 0, only: None, film_k: 0.0 }
    }

    pub fn spawn(&mut self, x: f32, y: f32) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let p = Person::new(x, y, &mut self.rng, id);
        self.list.push(p);
        id
    }

    pub fn get(&self, id: u32) -> Option<&Person> {
        self.list.iter().find(|p| p.id == id)
    }

    pub fn alive_count(&self) -> usize {
        self.list.iter().filter(|p| p.alive).count()
    }

    pub fn step(&mut self, w: &mut World, threat: (f32, f32)) {
        let mut rng = self.rng.clone();
        for p in self.list.iter_mut() {
            if p.state == State::Up {
                Self::step_up(p, w, threat, &mut rng);
            } else if !p.asleep {
                Self::step_limp(p, w, &mut rng);
            } else if w.tick % 15 == (p.id as u64 % 15) {
                // A sleeping body wakes if what's under it went.
                let any_free = [PELVIS, CHEST].iter().all(|&i| { let q = p.pts[i]; (1..4).all(|d| !blocks(w.get(q.x as i32, q.y as i32 + d))) });
                if any_free {
                    p.asleep = false;
                    p.still_t = 0.0;
                }
            }
            // Exsanguination and post-mortem pallor.
            let blood_pallor = ((4.2 - p.blood) / 3.0).clamp(0.0, 0.85);
            p.pale = p.pale.max(blood_pallor);
            if !p.alive {
                p.pale = (p.pale + DT / 22.0).min(1.0);
            }
            Self::bleed(p, w, &mut rng);
        }
        self.rng = rng;
        self.log_deaths();
        // Long-dead bodies that left nothing standing: drop ones fully burst.
        self.list.retain(|p| !(p.gone[0] && p.gone[2]));
    }

    fn step_up(p: &mut Person, w: &mut World, threat: (f32, f32), rng: &mut Rng) {
        p.recoil = (p.recoil - DT * 6.0).max(0.0);
        if let Some(gx) = p.goal_x {
            // A fighter moving to a spot (run when far).
            if p.fleeing <= 0.0 {
                let d = gx - p.x;
                let face = p.aim_at.map(|(ax, _)| (ax - p.x).signum()).unwrap_or(d.signum());
                if d.abs() > 6.0 {
                    p.facing = d.signum();
                    p.crouch = (p.crouch - DT * 4.0).max(0.0);
                    let limp_k = if p.has_limp() { 0.45 } else { 1.0 };
                    let speed = if p.thrall > 0.0 {
                        p.walk_speed * 3.4
                    } else if d.abs() > 120.0 {
                        p.walk_speed * 3.0
                    } else {
                        p.walk_speed * 1.6
                    } * (1.0 - p.chill * 0.8) * limp_k;
                    let nx = p.x + p.facing * speed * DT;
                    if !Self::body_hits(w, nx, p.y) {
                        p.x = nx;
                    } else if !Self::body_hits(w, nx, p.y - 5.0) {
                        p.x = nx;
                        p.y -= 5.0;
                    }
                    p.phase += speed * DT * 0.16;
                    Self::fall(p, w);
                    p.pose(speed);
                    return;
                }
                p.facing = if face == 0.0 { p.facing } else { face };
                Self::fall(p, w);
                p.pose(0.0);
                return;
            }
        }
        if p.fleeing > 0.0 {
            p.act = Act::Walk;
        } else if p.act != Act::Walk {
            p.act_t -= DT;
            if p.act_t <= 0.0 {
                p.act = Act::Walk;
                p.crouch = 0.0;
            } else if p.act != Act::Phone {
                // Standing still, turned to what they're doing.
                if (p.look_x - p.x).abs() > 1.0 {
                    p.facing = (p.look_x - p.x).signum();
                }
                p.crouch = if matches!(p.act, Act::Cower | Act::Kneel) { (p.crouch + DT * 6.0).min(1.0) } else { 0.0 };
                p.phase += DT * 3.0;
                Self::fall(p, w);
                p.pose(0.0);
                p.vx = 0.0;
                return;
            }
        }
        let wary_k = if p.wary > 0.0 && p.fleeing <= 0.0 {
            // Backing off: away from you at a brisk walk, glancing back.
            p.wary -= DT;
            p.facing = if p.x > p.flee_from { 1.0 } else { -1.0 };
            1.8
        } else {
            1.0
        };
        if p.fleeing > 0.0 {
            p.fleeing -= DT;
            p.facing = if p.x > p.flee_from { 1.0 } else { -1.0 };
        } else if p.wary > 0.0 {
        } else if p.walk_speed > 0.0 && rng.chance(0.003) {
            p.facing = -p.facing;
        }
        // Cold or a fractured leg slows them down.
        let limp_k = if p.has_limp() { 0.45 } else { 1.0 };
        let talk_k = if p.act == Act::Phone { 0.55 } else { 1.0 };
        let speed = if p.fleeing > 0.0 { p.walk_speed.max(30.0) * 3.6 } else { p.walk_speed * talk_k * wary_k } * (1.0 - p.chill * 0.8) * limp_k;
        let _ = threat;
        // Walk: blocked by walls (turn round), step up small ledges.
        let nx = p.x + p.facing * speed * DT;
        let mut moved = false;
        for up in 0..6 {
            let ny = p.y - up as f32;
            if !Self::body_hits(w, nx, ny) {
                p.x = nx;
                p.y = ny;
                moved = true;
                break;
            }
        }
        if !moved {
            if p.fleeing > 0.0 && p.role == Role::Civilian && rng.chance(0.08) {
                // Cornered: down on the ground, hands over the head.
                p.fleeing = 0.0;
                p.act = Act::Cower;
                p.act_t = rng.range(4.0, 7.0);
                p.look_x = p.flee_from;
            }
            p.facing = -p.facing;
        }
        // Gravity on the anchor.
        p.vy += GRAVITY * DT;
        let ny = p.y + p.vy * DT;
        let below = |y: f32| (-2..=2).any(|dx| blocks_walk(w, p.x as i32 + dx, y as i32));
        if below(ny) {
            // Land: a long drop knocks them down.
            if p.vy > 260.0 {
                p.vy = 0.0;
                p.pose(0.0);
                p.go_limp();
                return;
            }
            p.vy = 0.0;
            // Settle on top of the ground.
            let mut y = ny.floor();
            while below(y) && y > ny - 8.0 {
                y -= 1.0;
            }
            p.y = y + 0.999;
        } else {
            p.y = ny;
        }
        p.phase += speed * DT * 0.16;
        p.pose(if moved { speed } else { 0.0 });
        p.vx = p.facing * speed;
        if p.vy > 260.0 {
            p.go_limp();
        }
    }

    /// Gravity on a standing anchor (fighters' short version).
    fn fall(p: &mut Person, w: &World) {
        p.vy += GRAVITY * DT;
        let ny = p.y + p.vy * DT;
        let below = |y: f32| (-2..=2).any(|dx| blocks_walk(w, p.x as i32 + dx, y as i32));
        if below(ny) {
            p.vy = 0.0;
            let mut y = ny.floor();
            while below(y) && y > ny - 8.0 {
                y -= 1.0;
            }
            p.y = y + 0.999;
        } else {
            p.y = ny;
            if p.vy > 260.0 {
                p.go_limp();
            }
        }
    }

    fn body_hits(w: &World, x: f32, y: f32) -> bool {
        for yy in [y - 40.0, y - 26.0, y - 12.0, y - 4.0] {
            if blocks_walk(w, x as i32, yy as i32) || blocks_walk(w, x as i32 + 2, yy as i32) || blocks_walk(w, x as i32 - 2, yy as i32) {
                return true;
            }
        }
        false
    }

    fn step_limp(p: &mut Person, w: &mut World, rng: &mut Rng) {
        p.down_t += DT;
        p.thrown_t = (p.thrown_t - DT).max(0.0);
        // Verlet.
        let g = GRAVITY * DT * DT;
        let mut moving = 0.0f32;
        // Through glass: a body moving fast breaks the pane it meets and is cut by it.
        if !p.held {
            for (pi, q) in p.pts.iter().enumerate().take(12) {
                let (vx, vy) = ((q.x - q.px) / DT, (q.y - q.py) / DT);
                let sp = (vx * vx + vy * vy).sqrt();
                if sp < 150.0 {
                    continue;
                }
                let (nx, ny) = (q.x + vx * DT * 1.5, q.y + vy * DT * 1.5);
                if w.get(nx as i32, ny as i32) == Mat::Glass {
                    w.damage(nx, ny, 3.0, 40.0, (vx * 0.6, vy * 0.6));
                    if p.bleeders.len() < 14 {
                        p.bleeders.push(Bleeder { pt: pi, rate: rng.range(4.0, 12.0), dir: (vx / sp, vy / sp) });
                    }
                    p.soaked = (p.soaked + 0.08).min(1.0);
                    p.cuts += 1;
                }
            }
        }
        // Thrown: the first point to hit something hard takes the whole body.
        if p.thrown_t > 0.0 && !p.held {
            Self::thrown_impact(p, w, rng);
        }
        // Record core velocities before collision so high falls and drops crush on landing.
        let pre_v: [(usize, f32, f32); 3] = [HEAD, CHEST, PELVIS].map(|idx| {
            let q = p.pts[idx];
            (idx, (q.x - q.px) / DT, (q.y - q.py) / DT)
        });
        for q in p.pts.iter_mut() {
            let vx = (q.x - q.px) * 0.995;
            let vy = (q.y - q.py) * 0.995;
            q.px = q.x;
            q.py = q.y;
            q.x += vx;
            q.y += vy + g;
            moving = moving.max(vx.abs()).max(vy.abs());
        }
        for _ in 0..5 {
            for i in 0..BONES.len() {
                if p.gone[i] {
                    continue;
                }
                let (a, b) = p.ends[i];
                let (a, b) = (&a, &b);
                let (pa, pb) = (p.pts[*a], p.pts[*b]);
                let dx = pb.x - pa.x;
                let dy = pb.y - pa.y;
                let d = (dx * dx + dy * dy).sqrt().max(0.001);
                let k = (d - p.len[i]) / d * 0.5;
                p.pts[*a].x += dx * k;
                p.pts[*a].y += dy * k;
                p.pts[*b].x -= dx * k;
                p.pts[*b].y -= dy * k;
            }
            // Soft stiffness so a body doesn't fold through itself: keep the
            // head a little away from the pelvis.
            if !p.cut[1] && !p.cut[2] && !p.gone[1] && !p.gone[2] {
                let (a, b) = (p.pts[HEAD], p.pts[PELVIS]);
                let dx = b.x - a.x;
                let dy = b.y - a.y;
                let d = (dx * dx + dy * dy).sqrt().max(0.001);
                if d < 16.0 {
                    let k = (d - 16.0) / d * 0.25;
                    p.pts[HEAD].x += dx * k;
                    p.pts[HEAD].y += dy * k;
                    p.pts[PELVIS].x -= dx * k;
                    p.pts[PELVIS].y -= dy * k;
                }
            }
            // In a power's grip (beam, telekinesis) they pass street dressing.
            let ghost = p.held;
            for q in p.pts.iter_mut() {
                if ghost && w.is_prop(q.x as i32, q.y as i32) {
                    continue;
                }
                Self::collide(q, w);
            }
        }
        // A hard landing hurts (terminal falls from roofs, telekinesis or beam drops).
        if p.thrown_t <= 0.0 && !p.held {
            for (pt_i, vx, vy) in pre_v {
                let sp = (vx * vx + vy * vy).sqrt();
                if sp < 400.0 {
                    continue;
                }
                let q = p.pts[pt_i];
                // Collision snaps a point back to where it was last tick, up to
                // a tick's travel short of what it hit: look along the path.
                let reach = (sp * DT + 3.0) as i32;
                let (ux, uy) = (vx / sp, vy / sp);
                let hit_ground = (1..=reach).any(|d| blocks(w.get((q.x + ux * d as f32).floor() as i32, (q.y + uy * d as f32).floor() as i32)));
                let now_vy = (q.y - q.py) / DT;
                if hit_ground && (vy - now_vy).abs() > 260.0 {
                    let fall_e = (sp - 350.0) * (sp - 350.0) * 0.009;
                    let bi = match pt_i {
                        HEAD => 0,
                        CHEST => 2,
                        _ => 7,
                    };
                    if !p.gone[bi] {
                        if fall_e >= BONES[bi].2.burst_e() {
                            Self::burst(p, w, bi, (vx * 0.25, -vy.abs() * 0.2), rng);
                        } else if fall_e > 220.0 {
                            p.crippled[bi] = true;
                            p.bleeders.push(Bleeder { pt: pt_i, rate: (fall_e / 12.0).min(38.0), dir: (0.0, -1.0) });
                            w.blood_spray(q.x, q.y, vx * 0.15, -80.0, 45, 70.0);
                            p.soaked = (p.soaked + 0.25).min(1.0);
                        }
                    }
                    if fall_e > 420.0 && p.alive {
                        p.kill();
                    }
                    p.impacts += 1;
                    break;
                }
            }
        }
        if moving < 0.08 {
            p.still_t += DT;
        } else {
            p.still_t = 0.0;
        }
        // Get back up when knocked down and at least one leg can still bear weight.
        if p.alive && p.legs_ok() && p.down_t > 2.5 && p.still_t > 0.4 && p.blood > 2.5 {
            p.state = State::Up;
            p.x = p.pts[PELVIS].x;
            p.y = p.pts[L_FOOT].y.max(p.pts[R_FOOT].y);
            p.vy = 0.0;
            p.fleeing = 6.0;
            return;
        }
        // Crippled / legless survivors drag themselves along the ground with intact arms.
        let can_crawl = (!p.cut[3] && !p.gone[3]) || (!p.cut[5] && !p.gone[5]);
        if p.alive && !p.legs_ok() && can_crawl && !p.held && p.down_t > 1.8 && w.tick % 16 == (p.id as u64 % 16) {
            let dir = if (p.pts[PELVIS].x - p.flee_from).abs() > 1.0 { (p.pts[PELVIS].x - p.flee_from).signum() } else { p.facing };
            let on_floor = blocks(w.get(p.pts[PELVIS].x as i32, p.pts[PELVIS].y as i32 + 2))
                || blocks(w.get(p.pts[CHEST].x as i32, p.pts[CHEST].y as i32 + 2));
            if on_floor && !blocks(w.get((p.pts[CHEST].x + dir * 5.0) as i32, p.pts[CHEST].y as i32 - 2)) {
                p.facing = dir;
                for &k in &[CHEST, NECK, HEAD, PELVIS] {
                    p.pts[k].px = p.pts[k].x - dir * 0.75;
                }
                p.still_t = 0.0;
            }
        }
        // Writhing: the living twitch now and then.
        if p.alive && rng.chance(0.05) {
            let i = [L_HAND, R_HAND, L_FOOT, R_FOOT, HEAD][rng.below(5) as usize];
            p.pts[i].px -= rng.range(-0.6, 0.6);
            p.pts[i].py -= rng.range(0.0, 0.5);
            p.still_t = 0.0;
        }
        if p.still_t > 1.5 && !p.alive {
            p.asleep = true;
        }
    }

    /// A body flying fast (thrown) that is about to hit the grid: the wall
    /// breaks where it hits and the body breaks too, by the speed.
    fn thrown_impact(p: &mut Person, w: &mut World, rng: &mut Rng) {
        let mut best: Option<(usize, f32, f32, f32)> = None;
        for (i, q) in p.pts.iter().enumerate() {
            let (vx, vy) = ((q.x - q.px) / DT, (q.y - q.py) / DT);
            let sp = (vx * vx + vy * vy).sqrt();
            if sp < 300.0 {
                continue;
            }
            // Anything solid along the way it goes this tick (and a bit)?
            let n = (sp * DT * 1.5).ceil() as i32;
            let hit = (1..=n).any(|k| {
                let t = k as f32 / n as f32 * 1.5 * DT;
                blocks(w.get((q.x + vx * t) as i32, (q.y + vy * t) as i32))
            });
            // Resting on the ground isn't an impact (a dragging foot).
            let resting = blocks(w.get(q.x as i32, q.y as i32 + 1)) && vy.abs() < sp * 0.3;
            if hit && !resting && best.map(|b| sp > b.1).unwrap_or(true) {
                best = Some((i, sp, vx, vy));
            }
        }
        let Some((i, sp, vx, vy)) = best else { return };
        let q = p.pts[i];
        let e = sp * sp * 0.006;
        let r = (6.0 + sp / 90.0).min(16.0);
        let (ux, uy) = (vx / sp, vy / sp);
        let broke = w.damage(q.x + ux * 4.0, q.y + uy * 4.0, r, e, (vx * 0.5, vy * 0.5));
        if broke <= 30 {
            // The wall held: it dents and cracks, and keeps some of the body.
            w.crack(q.x, q.y, (ux, uy), (sp - 300.0) / 900.0);
            w.blood_spray(q.x, q.y, -vx * 0.08, -vy * 0.08, (8.0 + sp / 40.0) as usize, 25.0);
            w.slams.push((q.x, q.y, sp));
        }
        // Lose speed for what it smashed (more if nothing gave).
        let keep = if broke > 30 { 0.7 } else { 0.25 };
        for pt in p.pts.iter_mut() {
            pt.px = pt.x - (pt.x - pt.px) * keep;
            pt.py = pt.y - (pt.y - pt.py) * keep;
        }
        // The body: the bone that hit takes it.
        let bone = (0..BONES.len()).filter(|&b| !p.gone[b] && (p.ends[b].0 == i || p.ends[b].1 == i)).max_by_key(|&b| (BONES[b].2.vital() as i32, b));
        if let Some(b) = bone {
            let part = BONES[b].2;
            let hit = e * 0.6;
            if hit >= part.burst_e() {
                Self::burst(p, w, b, (vx * 0.4, vy * 0.4), rng);
            } else if hit >= part.sever_e() && b != 2 {
                Self::sever(p, w, b, (vx * 0.4, vy * 0.4), rng);
            } else if hit > 150.0 {
                p.bleeders.push(Bleeder { pt: i, rate: (hit / 10.0).min(40.0), dir: (-ux, -uy) });
                w.blood_spray(q.x, q.y, -vx * 0.2, -vy * 0.2 - 40.0, 40, 60.0);
            }
            if hit > 700.0 && p.alive {
                p.alive = false;
            }
        }
        p.impacts += 1;
        p.thrown_t = if broke > 30 { p.thrown_t } else { 0.0 };
    }

    fn collide(q: &mut Pt, w: &World) {
        let (cx, cy) = (q.x.floor() as i32, q.y.floor() as i32);
        if !blocks(w.get(cx, cy)) {
            return;
        }
        // Back out along whichever axis is free, with friction.
        let free_y = !blocks(w.get(cx, q.py.floor() as i32));
        let free_x = !blocks(w.get(q.px.floor() as i32, cy));
        if free_y {
            q.y = q.py;
            // Friction along the floor.
            q.px = q.x - (q.x - q.px) * 0.5;
        } else if free_x {
            q.x = q.px;
            q.py = q.y - (q.y - q.py) * 0.5;
        } else {
            q.x = q.px;
            q.y = q.py;
        }
        // Still stuck (inside rubble that fell on it, or driven into a
        // wall): step to the nearest free cell.
        if blocks(w.get(q.x.floor() as i32, q.y.floor() as i32)) {
            'find: for r in 1..5 {
                for (dx, dy) in [(0, -r), (-r, 0), (r, 0), (0, r), (-r, -r), (r, -r), (-r, r), (r, r)] {
                    let (nx, ny) = (q.x.floor() as i32 + dx, q.y.floor() as i32 + dy);
                    if !blocks(w.get(nx, ny)) {
                        q.x = nx as f32 + 0.5;
                        q.y = ny as f32 + 0.5;
                        q.px = q.x;
                        q.py = q.y;
                        break 'find;
                    }
                }
            }
        }
    }

    fn bleed(p: &mut Person, w: &mut World, rng: &mut Rng) {
        if p.bleeders.is_empty() {
            return;
        }
        if p.blood <= 0.0 {
            // Empty: nothing left to lose.
            p.bleeders.clear();
            return;
        }
        let mut lost = 0.0;
        for b in p.bleeders.iter_mut() {
            let drops = b.rate * DT;
            let mut n = drops.floor() as i32;
            if rng.chance(drops.fract()) {
                n += 1;
            }
            let q = p.pts[b.pt];
            // Arterial pressure drops as blood volume empties.
            let pressure = (p.blood / 5.0).clamp(0.22, 1.0);
            let pulse = if p.alive { (0.85 + 0.95 * ((w.tick as f32) * 0.25).sin().max(0.0)) * pressure } else { 0.3 * pressure };
            for _ in 0..n {
                let sp = rng.range(20.0, 86.0) * pulse;
                let s = w.rand_shade();
                w.spawn(q.x, q.y, b.dir.0 * sp + rng.range(-15.0, 15.0), b.dir.1 * sp + rng.range(-15.0, 10.0), Mat::Blood, s);
            }
            lost += n as f32;
            b.rate *= if p.alive { 0.995 } else { 0.985 };
        }
        p.bleeders.retain(|b| b.rate > 1.0);
        p.blood -= lost * DROP_L;
        if p.alive && p.blood < 2.0 {
            p.kill();
        }
    }

    /// A blow at (cx, cy) with `radius` and `energy` (the same units as
    /// `World::damage`), pushing along `push` (cells/s). Returns how many
    /// people it touched.
    pub fn hit(&mut self, w: &mut World, cx: f32, cy: f32, radius: f32, energy: f32, push: (f32, f32)) -> usize {
        let mut touched = 0;
        let mut rng = self.rng.clone();
        let mut log = Vec::new();
        let only = self.only;
        for p in self.list.iter_mut() {
            if only.is_some_and(|o| o != p.id) {
                continue;
            }
            let (mx, my) = p.centre();
            if (mx - cx).abs() > radius + 30.0 || (my - cy).abs() > radius + 30.0 {
                continue;
            }
            // Energy per bone by its distance to the blow.
            let mut any = false;
            let mut best: Option<(usize, f32)> = None;
            let mut each: Vec<(usize, f32)> = Vec::new();
            for i in 0..BONES.len() {
                if p.gone[i] {
                    continue;
                }
                let (a, b) = p.ends[i];
                let (pa, pb) = (p.pts[a], p.pts[b]);
                let d = seg_dist(cx, cy, pa.x, pa.y, pb.x, pb.y);
                if d > radius {
                    continue;
                }
                let e = energy * (1.0 - d / radius).max(0.15);
                any = true;
                each.push((i, e));
                if best.map(|(_, be)| e > be).unwrap_or(true) {
                    best = Some((i, e));
                }
            }
            if !any {
                continue;
            }
            touched += 1;
            p.go_limp();
            // Throw: every point gets the push, closer points more.
            for q in p.pts.iter_mut() {
                let d = ((q.x - cx).powi(2) + (q.y - cy).powi(2)).sqrt();
                let f = (1.0 - d / (radius * 2.5)).clamp(0.2, 1.0);
                let k = (energy / 600.0).sqrt().min(2.0);
                let (vx, vy) = (push.0 * f * k, push.1 * f * k - 40.0 * f * k);
                q.px = q.x - (vx + rng.range(-10.0, 10.0)) * DT;
                q.py = q.y - (vy + rng.range(-10.0, 10.0)) * DT;
            }
            let (bi, e) = best.unwrap();
            let part = BONES[bi].2;
            // A heavy blow doesn't stop at the arm in the way: every other
            // part it reaches that's past its limit goes too (most first, a few).
            each.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            for &(oi, oe) in each.iter().skip(1).take(3) {
                if p.gone[oi] {
                    continue;
                }
                let op = BONES[oi].2;
                if oe >= op.burst_e() && (op.vital() || oe > op.burst_e() * 1.3) {
                    Self::burst(p, w, oi, push, &mut rng);
                    log.push(Happened::Burst { id: p.id, part: op });
                } else if oe >= op.sever_e() * 1.2 && oi != 2 && !p.cut[oi] {
                    Self::sever(p, w, oi, push, &mut rng);
                    log.push(Happened::Severed { id: p.id, part: op });
                }
                if oe > 900.0 && op.vital() {
                    p.alive = false;
                }
            }
            if e >= part.burst_e() {
                Self::burst(p, w, bi, push, &mut rng);
                log.push(Happened::Burst { id: p.id, part });
                // A big enough blow takes the next one too.
                if e > part.burst_e() * 2.2 {
                    let other = if bi == 2 { 0 } else { 2 };
                    if !p.gone[other] {
                        Self::burst(p, w, other, push, &mut rng);
                    }
                }
            } else if e >= part.sever_e() && bi != 2 {
                Self::sever(p, w, bi, push, &mut rng);
                log.push(Happened::Severed { id: p.id, part });
            } else if e > 120.0 {
                // A fracture snaps the limb without tearing it free.
                if e >= part.sever_e() * 0.55 {
                    p.crippled[bi] = true;
                }
                // A wound: it bleeds where it landed.
                let pt = p.ends[bi].1;
                p.bleeders.push(Bleeder { pt, rate: (e / 8.0).min(40.0), dir: norm(push) });
                p.soaked = (p.soaked + 0.15).min(1.0);
                // Spray out the far side, along the blow: a cone, fast and fine.
                let (ux, uy) = norm(push);
                let q = p.pts[pt];
                let sp = 140.0 + (e / 4.0).min(380.0);
                w.blood_spray(q.x + ux * 2.0, q.y + uy * 2.0, ux * sp, uy * sp - 30.0, (10.0 + e / 25.0).min(70.0) as usize, 30.0 + e / 30.0);
            }
            // Internal damage: a heavy blow to the body kills on its own.
            if p.alive && (e > 900.0 && part.vital() || p.gone[0] || p.cut[0] || p.cut[1] || p.gone[2]) {
                p.kill();
            }
            if self.blame {
                p.blamed = true;
            }
            if p.alive {
                log.push(Happened::Knocked { id: p.id });
            }
        }
        self.rng = rng;
        self.log.extend(log);
        touched
    }

    pub(crate) fn sever(p: &mut Person, w: &mut World, bi: usize, push: (f32, f32), rng: &mut Rng) {
        if p.cut[bi] {
            return;
        }
        p.cut[bi] = true;
        let (a, b) = p.ends[bi];
        let piece = p.pts.len();
        // BONES[0] is (HEAD, NECK) and BONES[1] is (NECK, CHEST), where `a` is the
        // upper/distal end and `b` is the parent side; limb bones have `a` as parent.
        let (body_stump, idx) = if bi == 0 {
            p.pts.push(p.pts[b]);
            p.ends[0].1 = piece;
            p.kill();
            (b, vec![HEAD, piece])
        } else if bi == 1 {
            p.pts.push(p.pts[b]);
            p.ends[1].1 = piece;
            if !p.cut[3] {
                p.ends[3].0 = CHEST;
            }
            if !p.cut[5] {
                p.ends[5].0 = CHEST;
            }
            p.kill();
            (b, vec![HEAD, NECK, piece])
        } else {
            p.pts.push(p.pts[a]);
            p.ends[bi].0 = piece;
            let mut v = descendants(b);
            v.push(piece);
            (a, v)
        };
        let d = norm((p.pts[b].x - p.pts[a].x, p.pts[b].y - p.pts[a].y));
        let out_dir = if bi <= 1 { (-d.0, -d.1) } else { (d.0, d.1) };
        p.bleeders.push(Bleeder { pt: body_stump, rate: 95.0, dir: out_dir });
        p.bleeders.push(Bleeder { pt: piece, rate: 45.0, dir: (-out_dir.0, -out_dir.1) });
        let k = 1.45;
        for &i in idx.iter() {
            let q = &mut p.pts[i];
            q.px -= push.0 * DT * (k - 1.0) * 0.45;
            q.py -= push.1 * DT * (k - 1.0) * 0.45;
        }
        let q = p.pts[body_stump];
        w.blood_spray(q.x, q.y, push.0 * 0.3, push.1 * 0.3 - 60.0, 120, 90.0);
        p.soaked = (p.soaked + 0.35).min(1.0);
        let _ = rng;
    }

    pub(crate) fn burst(p: &mut Person, w: &mut World, bi: usize, push: (f32, f32), rng: &mut Rng) {
        if p.gone[bi] {
            return;
        }
        let part = BONES[bi].2;
        let (a, b) = p.ends[bi];
        p.gone[bi] = true;
        let (pa, pb) = (p.pts[a], p.pts[b]);
        // The bone's flesh becomes particles along it: flesh, bone, blood,
        // the clothes' fibres.
        let len = p.len[bi].max(2.0);
        let r = part.radius() as f32 + 1.0;
        let n = (len * r * 3.0) as usize + 40;
        for k in 0..n {
            let t = rng.f32();
            let x = pa.x + (pb.x - pa.x) * t + rng.range(-r, r);
            let y = pa.y + (pb.y - pa.y) * t + rng.range(-r, r);
            let sp = rng.range(60.0, 420.0);
            let ang = rng.range(0.0, 6.283);
            let vx = push.0 * rng.range(0.3, 1.1) + ang.cos() * sp;
            let vy = push.1 * rng.range(0.3, 1.1) + ang.sin() * sp - 80.0;
            let m = match k % 10 {
                0 => Mat::Bone,
                1..=5 => Mat::Blood,
                _ => Mat::Flesh,
            };
            let s = w.rand_shade();
            w.spawn_stained(x, y, vx, vy, m, s, if m == Mat::Flesh { rng.below(120) as u8 } else { 0 });
        }
        // Distinct organ clusters (brain halves & skull on head burst; heart, lungs, ribs & bile on torso burst).
        let (mx, my) = ((pa.x + pb.x) * 0.5, (pa.y + pb.y) * 0.5);
        match part {
            Part::Head => {
                for lobe in [-1.0f32, 1.0] {
                    let bx = push.0 * 0.45 + lobe * rng.range(70.0, 160.0);
                    let by = push.1 * 0.35 - rng.range(90.0, 210.0);
                    for _ in 0..10 {
                        w.spawn_stained(mx + rng.range(-1.5, 1.5), my + rng.range(-1.5, 1.5), bx + rng.range(-18.0, 18.0), by + rng.range(-18.0, 18.0), Mat::Flesh, 214, 20);
                    }
                }
                for _ in 0..14 {
                    w.spawn(mx, my, push.0 * 0.5 + rng.range(-180.0, 180.0), -rng.range(80.0, 240.0), Mat::Bone, 150);
                }
            }
            Part::Torso | Part::Belly => {
                // Heart & lungs (dense crimson/pink clusters) + rib cage arcs + stomach bile.
                for &(ox, shade, st) in &[(-45.0f32, 72u8, 180u8), (45.0, 185, 60), (0.0, 90, 140)] {
                    let vx = push.0 * 0.4 + ox + rng.range(-40.0, 40.0);
                    let vy = push.1 * 0.3 - rng.range(80.0, 190.0);
                    for _ in 0..9 {
                        w.spawn_stained(mx + rng.range(-2.0, 2.0), my + rng.range(-2.0, 2.0), vx + rng.range(-15.0, 15.0), vy + rng.range(-15.0, 15.0), Mat::Flesh, shade, st);
                    }
                }
                for _ in 0..16 {
                    w.spawn(mx, my, push.0 * 0.35 + rng.range(-160.0, 160.0), -rng.range(50.0, 190.0), Mat::Bone, 145);
                }
                for _ in 0..14 {
                    let s = w.rand_shade();
                    w.spawn(mx, my + 2.0, push.0 * 0.25 + rng.range(-70.0, 70.0), -rng.range(20.0, 100.0), Mat::Bile, s);
                }
            }
            _ => {}
        }
        // A mist hangs (what a burst throws comes out of the body's own supply).
        let mist = ((p.blood / DROP_L) as usize).min(110);
        w.blood_spray(mx, my, push.0 * 0.5, push.1 * 0.5 - 50.0, mist, 260.0);
        p.blood -= (mist + n * 6 / 10) as f32 * DROP_L;
        // Torn ends bleed.
        for end in [a, b] {
            p.bleeders.push(Bleeder { pt: end, rate: 70.0, dir: (rng.range(-0.5, 0.5), -1.0) });
        }
        p.soaked = 1.0;
        if part.vital() {
            p.alive = false;
        }
    }

    /// Every death once, however it came (a blow, bleeding out, a fall).
    pub fn log_deaths(&mut self) {
        for p in self.list.iter_mut() {
            if !p.alive && !p.dead_logged {
                p.dead_logged = true;
                let (x, y) = p.centre();
                self.log.push(Happened::Died { id: p.id, x, y, role: p.role, blamed: p.blamed });
            }
        }
    }

    /// Living people within `r` of (x, y) panic and run from it.
    pub fn alarm(&mut self, x: f32, y: f32, r: f32) {
        self.alarm_some(x, y, r, &|_| true);
    }

    /// An alarm only those who `aware` says saw or heard it react to.
    pub fn alarm_some(&mut self, x: f32, y: f32, r: f32, aware: &dyn Fn(&Person) -> bool) {
        let film_k = self.film_k;
        for p in self.list.iter_mut() {
            if p.alive && aware(p) && !p.role.fights() && p.thrall <= 0.0 && !p.believer && (p.x - x).abs() < r && (p.y - y).abs() < r * 0.6 {
                // Some at a safe distance get their phones out instead.
                let far = (p.x - x).abs() > (r * 0.45).max(FILM_SAFE_M);
                if far && p.fleeing <= 0.0 && p.state == State::Up && p.foe.is_none() && matches!(p.act, Act::Walk | Act::Phone | Act::Chat | Act::Queue | Act::Film) && self.rng.chance(film_k) {
                    p.act = Act::Film;
                    p.act_t = self.rng.range(4.0, 9.0);
                    p.look_x = x;
                    continue;
                }
                if p.act == Act::Cower && (p.x - x).abs() > 60.0 {
                    // Huddled: they stay down unless it's on top of them.
                    continue;
                }
                p.act = Act::Walk;
                if !p.panicked {
                    p.panicked = true;
                    self.terrified += 1;
                }
                p.fleeing = p.fleeing.max(8.0);
                p.flee_from = x;
            }
        }
    }
}

/// Points hanging off `b` in the tree rooted at the chest.
fn descendants(b: usize) -> Vec<usize> {
    match b {
        HEAD => vec![HEAD],
        L_ELBOW => vec![L_ELBOW, L_HAND],
        R_ELBOW => vec![R_ELBOW, R_HAND],
        L_KNEE => vec![L_KNEE, L_FOOT],
        R_KNEE => vec![R_KNEE, R_FOOT],
        L_HAND => vec![L_HAND],
        R_HAND => vec![R_HAND],
        L_FOOT => vec![L_FOOT],
        R_FOOT => vec![R_FOOT],
        CHEST => vec![CHEST, PELVIS, L_KNEE, L_FOOT, R_KNEE, R_FOOT],
        PELVIS => vec![PELVIS, L_KNEE, L_FOOT, R_KNEE, R_FOOT],
        _ => vec![b],
    }
}

fn norm(v: (f32, f32)) -> (f32, f32) {
    let l = (v.0 * v.0 + v.1 * v.1).sqrt();
    if l < 0.001 {
        (0.0, -1.0)
    } else {
        (v.0 / l, v.1 / l)
    }
}

pub fn seg_dist(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let l2 = dx * dx + dy * dy;
    let t = if l2 < 0.0001 { 0.0 } else { (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0) };
    let (cx, cy) = (ax + dx * t, ay + dy * t);
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floor() -> World {
        let mut w = World::new(600, 200, 3);
        for x in 0..600 {
            for y in 180..200 {
                w.set(x, y, Mat::Concrete);
            }
        }
        // Walls at both ends.
        for x in 0..6 {
            for y in 0..180 {
                w.set(x, y, Mat::Concrete);
                w.set(599 - x, y, Mat::Concrete);
            }
        }
        w
    }

    fn steps(ps: &mut People, w: &mut World, n: usize) {
        for _ in 0..n {
            ps.step(w, (0.0, 0.0));
            w.step();
        }
    }

    #[test]
    fn a_body_slammed_into_a_wall_that_holds_dents_and_cracks_it() {
        let mut w = World::new(300, 200, 2);
        for x in 0..300 {
            w.set(x, 150, Mat::Concrete);
        }
        for y in 60..150 {
            for x in 200..230 {
                w.set_shade(x, y, Mat::Concrete, 128);
            }
        }
        let cells = w.count(Mat::Concrete);
        let mut ppl = People::new(3);
        let id = ppl.spawn(170.0, 149.0);
        let p = ppl.list.iter_mut().find(|p| p.id == id).unwrap();
        p.go_limp();
        p.thrown_t = 1.0;
        for q in p.pts.iter_mut() {
            q.y -= 15.0;
            q.px = q.x - 700.0 * DT;
            q.py = q.y;
        }
        for _ in 0..20 {
            ppl.step(&mut w, (0.0, 0.0));
        }
        let dark = (60..150).flat_map(|y| (200..230).map(move |x| (x, y))).filter(|&(x, y)| w.shade[w.idx(x, y)] < 60).count();
        assert!(dark >= 8, "cracks ran through it ({dark} cells)");
        assert!(w.count(Mat::Concrete) < cells, "a dent");
        assert!(!w.slams.is_empty(), "reported for sound and shake");
    }

    #[test]
    fn a_wound_sprays_out_along_the_blow() {
        let mut w = World::new(300, 200, 2);
        for x in 0..300 {
            w.set(x, 150, Mat::Concrete);
        }
        let mut ppl = People::new(3);
        let id = ppl.spawn(150.0, 149.0);
        let c = ppl.get(id).unwrap().pts[CHEST];
        let (cx, cy) = (c.x, c.y);
        w.particles.clear();
        ppl.hit(&mut w, cx, cy, 6.0, 300.0, (600.0, 0.0));
        let blood: Vec<_> = w.particles.iter().filter(|q| q.mat == Mat::Blood).collect();
        assert!(blood.len() >= 10, "a spray ({})", blood.len());
        let ahead = blood.iter().filter(|q| q.vx > 0.0).count();
        assert!(ahead * 10 >= blood.len() * 8, "mostly along the blow ({ahead}/{})", blood.len());
    }

    #[test]
    fn a_body_thrown_through_a_window_breaks_it_and_is_cut() {
        let mut w = World::new(300, 200, 2);
        for x in 0..300 {
            w.set(x, 150, Mat::Concrete);
        }
        // A window: glass 3 wide from 100 to 140.
        for y in 100..140 {
            for x in 200..203 {
                w.set(x, y, Mat::Glass);
            }
        }
        let mut ppl = People::new(3);
        let id = ppl.spawn(150.0, 149.0);
        let p = ppl.list.iter_mut().find(|p| p.id == id).unwrap();
        p.go_limp();
        // Flying sideways at the window, chest high.
        for q in p.pts.iter_mut() {
            q.y -= 15.0;
            q.px = q.x - 600.0 * DT;
            q.py = q.y;
        }
        for _ in 0..30 {
            ppl.step(&mut w, (0.0, 0.0));
        }
        let p = ppl.get(id).unwrap();
        assert!(w.count(Mat::Glass) < 120 - 20, "the window broke: {} left", w.count(Mat::Glass));
        assert!(p.cuts > 0, "and cut them");
        assert!(!w.glass.is_empty(), "the breakage is reported (for sound)");
    }

    #[test]
    fn people_walk_on_the_ground_and_turn_at_walls() {
        let mut w = floor();
        let mut ps = People::new(1);
        ps.spawn(300.0, 179.0);
        steps(&mut ps, &mut w, 60 * 30);
        let p = &ps.list[0];
        assert_eq!(p.state, State::Up);
        assert!((p.y - 179.9).abs() < 1.5, "on the floor (y {})", p.y);
        assert!(p.x > 10.0 && p.x < 590.0, "still inside the walls (x {})", p.x);
    }

    #[test]
    fn a_light_blow_knocks_down_and_they_get_up() {
        let mut w = floor();
        let mut ps = People::new(2);
        let id = ps.spawn(300.0, 179.0);
        steps(&mut ps, &mut w, 10);
        let (cx, cy) = ps.list[0].centre();
        ps.hit(&mut w, cx - 4.0, cy, 8.0, 100.0, (200.0, -80.0));
        assert_eq!(ps.get(id).unwrap().state, State::Limp);
        steps(&mut ps, &mut w, 60 * 6);
        let p = ps.get(id).unwrap();
        assert!(p.alive);
        assert_eq!(p.state, State::Up, "back on their feet");
        assert!(p.fleeing > 0.0 || p.act == Act::Cower, "and running (or cornered, cowering)");
    }

    #[test]
    fn a_haymaker_to_the_head_bursts_it_and_kills() {
        let mut w = floor();
        let mut ps = People::new(3);
        let id = ps.spawn(300.0, 179.0);
        steps(&mut ps, &mut w, 10);
        let h = ps.list[0].pts[HEAD];
        let before = w.particles.len();
        ps.hit(&mut w, h.x - 3.0, h.y, 16.0, 1600.0, (700.0, -40.0));
        let p = ps.get(id).unwrap();
        assert!(p.gone[0], "the head is gone");
        assert!(!p.alive);
        assert!(w.particles.len() > before + 200, "gore flies ({})", w.particles.len() - before);
        steps(&mut ps, &mut w, 60 * 5);
        let blood = w.count(Mat::Blood) + (0..w.w * w.h).filter(|i| w.stain[*i] > 0).count();
        let flesh = w.count(Mat::Flesh);
        assert!(blood > 100 && flesh > 20, "blood {blood} and flesh {flesh} on the floor");
        let body = ps.get(id).unwrap();
        assert!(body.pts.iter().all(|q| q.y < 181.0 && q.y > 140.0), "the body lies on the floor");
    }

    #[test]
    fn a_hit_to_a_limb_severs_it_and_both_ends_bleed() {
        let mut w = floor();
        let mut ps = People::new(4);
        let id = ps.spawn(300.0, 179.0);
        steps(&mut ps, &mut w, 10);
        let p = &ps.list[0];
        let (a, b) = (p.pts[PELVIS], p.pts[L_KNEE]);
        let (mx, my) = ((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
        ps.hit(&mut w, mx, my, 5.0, 600.0, (300.0, -100.0));
        let p = ps.get(id).unwrap();
        assert!(p.cut[7] || p.cut[9], "a thigh came off");
        assert!(p.bleeders.len() >= 2);
        assert!(!p.legs_ok());
        steps(&mut ps, &mut w, 60 * 8);
        let p = ps.get(id).unwrap();
        assert_eq!(p.state, State::Limp, "doesn't get up without a leg");
    }

    #[test]
    fn alarmed_people_run_away() {
        let mut w = floor();
        let mut ps = People::new(5);
        ps.spawn(300.0, 179.0);
        steps(&mut ps, &mut w, 5);
        ps.alarm(250.0, 170.0, 200.0);
        steps(&mut ps, &mut w, 60);
        assert!(ps.list[0].x > 330.0, "ran away from it (x {})", ps.list[0].x);
    }

    #[test]
    fn decapitation_detaches_head_from_neck() {
        let mut w = floor();
        let mut ps = People::new(6);
        let id = ps.spawn(300.0, 179.0);
        steps(&mut ps, &mut w, 5);
        let h = ps.list[0].pts[HEAD];
        ps.hit(&mut w, h.x, h.y, 4.0, 600.0, (450.0, -180.0));
        let p = ps.get(id).unwrap();
        assert!(p.cut[0], "head severed");
        assert!(!p.alive, "decapitation kills");
        assert_ne!(p.ends[0].1, NECK, "head bone is no longer tethered to NECK");
        steps(&mut ps, &mut w, 30);
        let p = ps.get(id).unwrap();
        let gap = ((p.pts[HEAD].x - p.pts[NECK].x).powi(2) + (p.pts[HEAD].y - p.pts[NECK].y).powi(2)).sqrt();
        assert!(gap > 14.0, "the severed head flew clear of the neck (gap {gap})");
    }

    #[test]
    fn a_terminal_fall_kills_a_limp_person_and_a_short_one_does_not() {
        let drop = |speed: f32, seed: u64| {
            let mut w = floor();
            let mut ps = People::new(seed);
            let id = ps.spawn(300.0, 110.0);
            ps.list[0].go_limp();
            for q in ps.list[0].pts.iter_mut() {
                q.py = q.y - speed * DT;
            }
            steps(&mut ps, &mut w, 90);
            ps.get(id).map(|p| (p.alive, p.impacts)).unwrap_or((false, 1))
        };
        let (alive, impacts) = drop(720.0, 7);
        assert!(!alive && impacts > 0, "a 29 m/s landing kills");
        let (alive, _) = drop(200.0, 8);
        assert!(alive, "a short fall doesn't");
    }
}

/// A body kept between visits (persist.rs): its pose, what's missing, its look.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Corpse {
    pub pts: Vec<(f32, f32)>,
    pub ends: [(usize, usize); 11],
    pub len: [f32; 11],
    pub cut: [bool; 11],
    pub crippled: [bool; 11],
    pub gone: [bool; 11],
    pub look: [[u8; 3]; 5],
    pub bald: bool,
    pub soaked: f32,
    pub char_: f32,
    pub role: u8,
    pub facing: f32,
}

impl Person {
    pub fn corpse(&self) -> Corpse {
        let l = &self.look;
        Corpse {
            pts: self.pts.iter().map(|p| (p.x, p.y)).collect(),
            ends: self.ends,
            len: self.len,
            cut: self.cut,
            crippled: self.crippled,
            gone: self.gone,
            look: [l.skin, l.hair, l.top, l.legs, l.shoes],
            bald: l.bald,
            soaked: self.soaked,
            char_: self.char_,
            role: self.role as u8,
            facing: self.facing,
        }
    }
}

impl People {
    /// A body from an earlier visit, lying where it was left (long dead).
    pub fn lay(&mut self, c: &Corpse) -> u32 {
        let (x, y) = c.pts.get(PELVIS).copied().unwrap_or((0.0, 0.0));
        let id = self.spawn(x, y);
        let p = self.list.last_mut().unwrap();
        p.pts = c.pts.iter().map(|&(x, y)| Pt { x, y, px: x, py: y }).collect();
        p.ends = c.ends;
        p.len = c.len;
        p.cut = c.cut;
        p.crippled = c.crippled;
        p.gone = c.gone;
        let [skin, hair, top, legs, shoes] = c.look;
        p.look = Look { skin, hair, top, legs, shoes, bald: c.bald };
        p.soaked = c.soaked;
        p.char_ = c.char_;
        p.role = match c.role {
            1 => Role::Police,
            2 => Role::Swat,
            3 => Role::Army,
            4 => Role::Gang,
            _ => Role::Civilian,
        };
        p.armed = None;
        p.facing = c.facing;
        p.state = State::Limp;
        p.alive = false;
        p.dead_logged = true;
        p.blood = 0.0;
        p.pale = 1.0;
        p.bleeders.clear();
        p.asleep = true;
        p.blamed = false;
        id
    }
}
