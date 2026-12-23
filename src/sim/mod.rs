pub mod mat;
pub mod world;
pub mod gen;
pub mod body;
pub mod people;
pub mod mover;
pub mod player;
pub mod vehicles;
pub mod heat;
pub mod rival;
pub mod game;
pub mod setpiece;
pub mod maps;
pub mod operations;
pub mod heist;
pub mod conditions;
pub mod support;
pub mod wrecks;
pub mod arsenal;
pub mod hunt;
pub mod lab;
pub mod life;
pub mod land;
pub mod riot;
pub mod style;
pub mod deep;
pub mod directive;
pub mod profile;
pub mod toys;
pub mod tutor;
pub mod achieve;

use macroquad::math::Vec2;

/// Something the window should hear (or show). Positions are world cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Punch(Vec2),
    PunchHeavy(Vec2),
    Whoosh(Vec2),
    Smash(Vec2, f32),
    Glass(Vec2),
    Bone(Vec2),
    Sever(Vec2),
    Splat(Vec2),
    Scream(Vec2, bool),
    Pain(Vec2, bool),
    Death(Vec2, bool),
    Pistol(Vec2),
    Rifle(Vec2),
    Explosion(Vec2, f32),
    Rumble(Vec2, f32),
    Slam(Vec2),
    CarHit(Vec2),
    Laser(Vec2),
    Sonic(Vec2),
    Land(Vec2, f32),
    QteBeep,
    QteGood,
    QteBad,
    Absorb(Vec2),
    Reveal(Vec2),
    Ui,
    /// A net fired or landing on you.
    Net(Vec2),
    /// Tearing out of a net.
    NetTear(Vec2),
    /// Power-armour servos and footfalls.
    Servo(Vec2),
    /// The style rank went up (to the given rank).
    StyleUp(u8),
    /// The style rank fell.
    StyleDown,
    /// A bolt from the sky, or chain lightning.
    Lightning(Vec2),
    /// A wave, a flood, a burst main.
    Water(Vec2),
    /// Something catching fire.
    Fire(Vec2),
    /// A body dragged along a wall.
    Grind(Vec2),
    /// Gas escaping just before it goes.
    GasLeak(Vec2),
    /// A jet passing low.
    Jet(Vec2),
    /// A jet's cannon.
    Cannon(Vec2),
    /// Kicking off a wall.
    Kick(Vec2),
    /// The sound barrier breaking.
    Boom(Vec2),
    /// A supersonic punch or dive landing.
    SuperHit(Vec2),
    /// A flashbang going off (and the ringing after).
    Flashbang(Vec2),
    /// Metal against leather: someone's gone for a gun.
    Reach(Vec2),
    /// A train's horn, or a ship's.
    Horn(Vec2),
    /// A church bell, struck.
    Bell(Vec2),
    /// Something enormous giving way.
    Creak(Vec2),
    /// The lights going out.
    PowerDown(Vec2),
    /// The disc cutter, biting.
    Saw(Vec2),
    /// The hunting sense opening.
    Sense(Vec2),
    /// Someone marked with it (which mark).
    Mark(u8),
    /// A needle going in.
    Serum(Vec2),
    /// Two vehicles meeting, or one and a wall (0-1).
    Crunch(Vec2, f32),
    /// A loose part, or a bullet, on metal.
    Clang(Vec2, f32),
    /// Tyres.
    Skid(Vec2),
    CarHorn(Vec2),
    /// A stroke of a signal, by how many so far (it climbs).
    Stroke(u8),
    /// The ship didn't catch that.
    Cough,
    /// The ship answering: very large, and wet.
    Groan(Vec2),
    /// A marker (or the air before lightning) humming.
    Hum(Vec2),
}
