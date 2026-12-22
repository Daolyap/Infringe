//! Materials. One byte per cell names one of these.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Empty,
    /// Holds its place; can be broken; carries load.
    Solid,
    /// Falls and piles.
    Powder,
    Liquid,
    Gas,
    Fire,
    /// Furniture: solid to debris and ragdolls, but walkers pass in front of it.
    Prop,
}

pub struct Mat {
    pub name: &'static str,
    pub kind: Kind,
    /// Blast power needed to break a cell.
    pub tough: f32,
    pub color: [u8; 3],
    /// How far the shade swings the colour.
    pub vary: u8,
    /// Chance per tick a burning neighbour lights it (0..255).
    pub burn: u8,
    /// What it turns into when it piles up as rubble.
    pub rubble: u8,
    /// Gives off light of its own colour.
    pub glow: bool,
}

pub const AIR: u8 = 0;
pub const BEDROCK: u8 = 1;
pub const DIRT: u8 = 2;
pub const ASPHALT: u8 = 3;
pub const CONCRETE: u8 = 4;
pub const BRICK: u8 = 5;
pub const GLASS: u8 = 6;
pub const STEEL: u8 = 7;
pub const WOOD: u8 = 8;
pub const PLASTER: u8 = 9;
pub const SLATE: u8 = 10;
pub const RUBBLE: u8 = 11;
pub const BRICK_RUBBLE: u8 = 12;
pub const SPLINTERS: u8 = 13;
pub const BLOOD: u8 = 14;
pub const WATER: u8 = 15;
pub const FIRE: u8 = 16;
pub const SMOKE: u8 = 17;
pub const PROP: u8 = 18;
pub const GORE: u8 = 19;
pub const SHEET: u8 = 20;
pub const FOLIAGE: u8 = 21;
pub const LAMP: u8 = 22;
pub const PAVING: u8 = 23;
pub const SAND: u8 = 24;
pub const STONE: u8 = 25;
pub const FABRIC: u8 = 26;
pub const SCREEN: u8 = 27;
pub const SIGN: u8 = 28;
pub const GRASS: u8 = 29;
pub const ASH: u8 = 30;
pub const DOOR: u8 = 31;
/// A temporary steel road plate the police lay over craters.
pub const PLATE: u8 = 32;
/// Moon dust.
pub const REGOLITH: u8 = 33;
/// Station hull panels.
pub const HULL: u8 = 34;
/// A gas main or riser: breaking it, or fire reaching it, sets it off.
pub const GASPIPE: u8 = 35;
/// The gasholder's skin: break it and the whole tank goes up.
pub const GASTANK: u8 = 36;
/// A water main: breaking it opens a spring that floods the street.
pub const WATERPIPE: u8 = 37;
/// Pint glasses and bottles: furniture, so walkers pass in front.
pub const PINT: u8 = 38;
/// Street furniture metal (lamp posts, bus stop and bench legs, sign poles): walkers pass in
/// front of it, bodies and debris still hit it.
pub const POST: u8 = 39;
/// A phone box's red frame and street signs, the same way.
pub const BOOTH: u8 = 40;
/// A street tree's trunk, the same way.
pub const TRUNK: u8 = 41;
/// Heather and bracken: walkers wade through, fire runs through it.
pub const HEATHER: u8 = 42;
pub const BRACKEN: u8 = 43;
/// Stone you walk in front of: field walls, ruins, standing stones, the feet of motorway piers.
pub const DRYSTONE: u8 = 44;
pub const HAY: u8 = 45;
/// Loose earth, down from a tunnel's roof.
pub const SPOIL: u8 = 46;

const fn m(name: &'static str, kind: Kind, tough: f32, color: [u8; 3], vary: u8, burn: u8, rubble: u8, glow: bool) -> Mat {
    Mat { name, kind, tough, color, vary, burn, rubble, glow }
}

pub static MATS: [Mat; 47] = [
    m("air", Kind::Empty, 0.0, [0, 0, 0], 0, 0, AIR, false),
    m("bedrock", Kind::Solid, f32::INFINITY, [28, 24, 26], 6, 0, AIR, false),
    m("dirt", Kind::Solid, 55.0, [74, 54, 40], 14, 0, DIRT, false),
    m("asphalt", Kind::Solid, 105.0, [46, 46, 52], 8, 0, RUBBLE, false),
    m("concrete", Kind::Solid, 120.0, [128, 126, 120], 10, 0, RUBBLE, false),
    m("brick", Kind::Solid, 85.0, [138, 62, 46], 16, 0, BRICK_RUBBLE, false),
    m("glass", Kind::Solid, 6.0, [150, 200, 220], 8, 0, AIR, false),
    m("steel", Kind::Solid, 190.0, [92, 98, 108], 8, 0, AIR, false),
    m("wood", Kind::Solid, 40.0, [120, 82, 50], 14, 16, SPLINTERS, false),
    m("plaster", Kind::Solid, 24.0, [196, 188, 172], 6, 0, RUBBLE, false),
    m("slate", Kind::Solid, 48.0, [58, 62, 74], 8, 0, RUBBLE, false),
    m("rubble", Kind::Powder, 14.0, [112, 108, 102], 18, 0, RUBBLE, false),
    m("brick rubble", Kind::Powder, 14.0, [124, 66, 50], 18, 0, BRICK_RUBBLE, false),
    m("splinters", Kind::Powder, 10.0, [112, 80, 52], 16, 24, SPLINTERS, false),
    m("blood", Kind::Liquid, 0.0, [118, 8, 12], 10, 0, AIR, false),
    m("water", Kind::Liquid, 0.0, [40, 90, 130], 6, 0, AIR, false),
    m("fire", Kind::Fire, 0.0, [255, 140, 40], 30, 0, AIR, true),
    m("smoke", Kind::Gas, 0.0, [60, 58, 60], 10, 0, AIR, false),
    m("furniture", Kind::Prop, 16.0, [104, 78, 64], 22, 18, SPLINTERS, false),
    m("gore", Kind::Powder, 8.0, [130, 24, 30], 20, 0, GORE, false),
    m("sheet steel", Kind::Solid, 70.0, [84, 104, 110], 10, 0, AIR, false),
    m("foliage", Kind::Solid, 6.0, [44, 84, 46], 20, 8, AIR, false),
    m("lamp", Kind::Solid, 30.0, [255, 226, 160], 4, 0, AIR, true),
    m("paving", Kind::Solid, 95.0, [104, 102, 100], 10, 0, RUBBLE, false),
    m("sand", Kind::Powder, 12.0, [196, 176, 128], 12, 0, SAND, false),
    m("stone", Kind::Solid, 140.0, [150, 142, 128], 12, 0, RUBBLE, false),
    m("fabric", Kind::Prop, 8.0, [120, 52, 60], 18, 40, SPLINTERS, false),
    m("screen", Kind::Prop, 10.0, [40, 70, 90], 6, 0, AIR, true),
    m("sign", Kind::Solid, 20.0, [200, 60, 60], 10, 0, AIR, true),
    m("grass", Kind::Solid, 50.0, [58, 92, 44], 14, 2, DIRT, false),
    m("ash", Kind::Powder, 4.0, [50, 48, 48], 12, 0, ASH, false),
    m("door", Kind::Prop, 30.0, [92, 60, 40], 10, 16, SPLINTERS, false),
    m("road plate", Kind::Solid, 150.0, [170, 150, 60], 10, 0, AIR, false),
    m("regolith", Kind::Solid, 50.0, [120, 118, 114], 16, 0, SAND, false),
    m("hull", Kind::Solid, 130.0, [176, 180, 186], 6, 0, AIR, false),
    m("gas main", Kind::Prop, 60.0, [196, 164, 40], 8, 0, AIR, false),
    m("gas tank", Kind::Solid, 70.0, [86, 108, 98], 10, 0, AIR, false),
    m("water main", Kind::Solid, 60.0, [70, 86, 110], 8, 0, AIR, false),
    m("pint", Kind::Prop, 4.0, [196, 150, 64], 10, 0, AIR, false),
    m("post", Kind::Prop, 120.0, [92, 98, 108], 8, 0, AIR, false),
    m("booth", Kind::Prop, 20.0, [200, 60, 60], 10, 0, AIR, true),
    m("trunk", Kind::Prop, 40.0, [96, 66, 42], 14, 16, SPLINTERS, false),
    m("heather", Kind::Prop, 6.0, [112, 78, 106], 20, 26, AIR, false),
    m("bracken", Kind::Prop, 6.0, [104, 98, 46], 26, 30, AIR, false),
    m("dry stone", Kind::Prop, 90.0, [126, 122, 112], 22, 0, RUBBLE, false),
    m("hay", Kind::Prop, 8.0, [186, 152, 78], 22, 50, AIR, false),
    m("spoil", Kind::Powder, 14.0, [80, 60, 46], 18, 0, SPOIL, false),
];

#[inline]
pub fn mat(id: u8) -> &'static Mat {
    &MATS[id as usize]
}

#[inline]
pub fn kind(id: u8) -> Kind {
    MATS[id as usize].kind
}

/// Blocks walkers (player, people, rivals).
#[inline]
pub fn blocks_walk(id: u8) -> bool {
    matches!(kind(id), Kind::Solid | Kind::Powder)
}

/// Blocks ragdolls, debris and falling pieces.
#[inline]
pub fn blocks_body(id: u8) -> bool {
    matches!(kind(id), Kind::Solid | Kind::Powder | Kind::Prop)
}

/// Is part of a structure that can be cut loose.
#[inline]
pub fn structural(id: u8) -> bool {
    matches!(kind(id), Kind::Solid | Kind::Prop) && id != BEDROCK
}

pub fn rgb(c: [u8; 3]) -> u32 {
    ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32
}

/// The colour of a cell with a given shade (128 is the base colour).
#[inline]
pub fn shade_color(id: u8, shade: u8) -> [u8; 3] {
    let mt = mat(id);
    let d = (shade as i32 - 128) * mt.vary as i32 / 28;
    [
        (mt.color[0] as i32 + d).clamp(0, 255) as u8,
        (mt.color[1] as i32 + d).clamp(0, 255) as u8,
        (mt.color[2] as i32 + d).clamp(0, 255) as u8,
    ]
}
