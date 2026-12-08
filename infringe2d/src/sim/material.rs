//! Materials: every cell of the world is one of these. A cell's colour
//! comes from its material's palette plus a per-cell shade (set when the
//! cell is made) and how much blood has soaked into it.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Empty,
    /// Doesn't move by itself; broken out by damage, falls as a body when
    /// cut off (structure).
    Solid,
    /// Falls and piles (rubble, sand, gore).
    Powder,
    /// Falls and spreads sideways (blood, water).
    Liquid,
    /// Rises and drifts, fades (smoke, fire).
    Gas,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mat {
    Air = 0,
    Bedrock,
    Dirt,
    Asphalt,
    Paving,
    Concrete,
    Brick,
    Steel,
    Glass,
    Wood,
    Plaster,
    RoofTile,
    BrickRubble,
    ConcreteRubble,
    WoodChips,
    Shards,
    Sand,
    Dust,
    Blood,
    Water,
    Flesh,
    Bone,
    Fire,
    Smoke,
    Ash,
    Metal,
    Rubber,
    Cloth,
    /// A harvested soul: a teal wisp that drifts and fades.
    Soul,
    PaintRed,
    PaintBlue,
    PaintWhite,
    PaintBlack,
    PaintYellow,
    PaintGreen,
    PaintSilver,
    /// Frozen people and what's left of them.
    Ice,
    IceShards,
    /// Poison: a heavy green gas that lingers and drifts low.
    Toxin,
    /// Radioactive dust: glows and keeps dosing whoever stands in it.
    Isotope,
    /// What the sick bring up.
    Bile,
    /// A street lamp's head: lit at night, breaks to shards.
    Lamp,
    /// Neon letters on a shop's sign.
    Neon,
    /// Turf in the park.
    Grass,
    /// A tree's canopy: light, burns well.
    Leaves,
    Count,
}

pub const COUNT: usize = Mat::Count as usize;

pub struct Props {
    pub name: &'static str,
    pub kind: Kind,
    /// Relative weight: heavier sinks through lighter liquids/powders.
    pub density: u8,
    /// Base colour (sRGB) and how much each cell varies.
    pub rgb: [u8; 3],
    pub vary: u8,
    /// Energy (arbitrary units, see `damage`) to knock one cell loose.
    pub toughness: f32,
    /// What it becomes when knocked loose (a powder), or itself.
    pub debris: Mat,
    /// Chance per tick per burning neighbour to catch.
    pub flammable: f32,
    /// Blood soaks in and shows.
    pub absorbs: bool,
    /// Emits light at night / in shadow (fire).
    pub glow: bool,
}

const fn p(
    name: &'static str,
    kind: Kind,
    density: u8,
    rgb: [u8; 3],
    vary: u8,
    toughness: f32,
    debris: Mat,
    flammable: f32,
    absorbs: bool,
) -> Props {
    Props { name, kind, density, rgb, vary, toughness, debris, flammable, absorbs, glow: false }
}

const fn pg(
    name: &'static str,
    kind: Kind,
    density: u8,
    rgb: [u8; 3],
    vary: u8,
    toughness: f32,
    debris: Mat,
    flammable: f32,
    absorbs: bool,
) -> Props {
    Props { name, kind, density, rgb, vary, toughness, debris, flammable, absorbs, glow: true }
}

pub static PROPS: [Props; COUNT] = [
    p("air", Kind::Empty, 0, [0, 0, 0], 0, 0.0, Mat::Air, 0.0, false),
    p("bedrock", Kind::Solid, 255, [46, 40, 38], 10, 1.0e9, Mat::Bedrock, 0.0, false),
    p("dirt", Kind::Solid, 200, [92, 66, 46], 14, 40.0, Mat::Sand, 0.0, true),
    p("asphalt", Kind::Solid, 200, [44, 44, 50], 8, 60.0, Mat::ConcreteRubble, 0.0, true),
    p("paving", Kind::Solid, 200, [150, 146, 138], 12, 55.0, Mat::ConcreteRubble, 0.0, true),
    p("concrete", Kind::Solid, 200, [138, 134, 128], 10, 80.0, Mat::ConcreteRubble, 0.0, true),
    p("brick", Kind::Solid, 200, [150, 70, 52], 18, 55.0, Mat::BrickRubble, 0.0, true),
    p("steel", Kind::Solid, 230, [86, 92, 104], 8, 170.0, Mat::Metal, 0.0, false),
    p("glass", Kind::Solid, 150, [150, 196, 214], 10, 6.0, Mat::Shards, 0.0, false),
    p("wood", Kind::Solid, 120, [120, 82, 50], 14, 25.0, Mat::WoodChips, 0.02, true),
    p("plaster", Kind::Solid, 150, [206, 196, 176], 8, 18.0, Mat::Dust, 0.0, true),
    p("roof tile", Kind::Solid, 180, [74, 70, 78], 10, 30.0, Mat::ConcreteRubble, 0.0, true),
    p("brick rubble", Kind::Powder, 180, [132, 64, 48], 24, 0.0, Mat::BrickRubble, 0.0, true),
    p("concrete rubble", Kind::Powder, 180, [128, 124, 118], 20, 0.0, Mat::ConcreteRubble, 0.0, true),
    p("wood chips", Kind::Powder, 100, [128, 90, 56], 20, 0.0, Mat::WoodChips, 0.04, true),
    p("glass shards", Kind::Powder, 140, [170, 214, 228], 30, 0.0, Mat::Shards, 0.0, false),
    p("sand", Kind::Powder, 160, [176, 150, 104], 16, 0.0, Mat::Sand, 0.0, true),
    p("dust", Kind::Powder, 90, [180, 172, 156], 16, 0.0, Mat::Dust, 0.0, true),
    p("blood", Kind::Liquid, 110, [120, 8, 12], 14, 0.0, Mat::Blood, 0.0, false),
    p("water", Kind::Liquid, 100, [52, 96, 150], 8, 0.0, Mat::Water, 0.0, false),
    p("flesh", Kind::Powder, 115, [168, 52, 56], 30, 0.0, Mat::Flesh, 0.0, true),
    p("bone", Kind::Powder, 150, [222, 210, 186], 16, 0.0, Mat::Bone, 0.0, true),
    pg("fire", Kind::Gas, 1, [255, 150, 40], 60, 0.0, Mat::Fire, 0.0, false),
    p("smoke", Kind::Gas, 2, [70, 68, 70], 14, 0.0, Mat::Smoke, 0.0, false),
    p("ash", Kind::Powder, 60, [60, 58, 56], 10, 0.0, Mat::Ash, 0.0, false),
    p("metal scrap", Kind::Powder, 220, [96, 100, 110], 16, 0.0, Mat::Metal, 0.0, false),
    p("rubber", Kind::Solid, 140, [26, 26, 28], 6, 30.0, Mat::Ash, 0.01, false),
    p("cloth", Kind::Solid, 80, [80, 90, 120], 20, 10.0, Mat::Dust, 0.05, true),
    pg("soul", Kind::Gas, 1, [110, 255, 225], 30, 0.0, Mat::Soul, 0.0, false),
    p("red paint", Kind::Solid, 220, [168, 30, 34], 10, 110.0, Mat::Metal, 0.0, false),
    p("blue paint", Kind::Solid, 220, [34, 62, 150], 10, 110.0, Mat::Metal, 0.0, false),
    p("white paint", Kind::Solid, 220, [214, 214, 210], 8, 110.0, Mat::Metal, 0.0, false),
    p("black paint", Kind::Solid, 220, [30, 30, 34], 6, 110.0, Mat::Metal, 0.0, false),
    p("yellow paint", Kind::Solid, 220, [226, 196, 30], 10, 110.0, Mat::Metal, 0.0, false),
    p("green paint", Kind::Solid, 220, [70, 84, 50], 10, 110.0, Mat::Metal, 0.0, false),
    p("silver paint", Kind::Solid, 220, [150, 156, 164], 10, 110.0, Mat::Metal, 0.0, false),
    p("ice", Kind::Solid, 120, [176, 222, 240], 14, 14.0, Mat::IceShards, 0.0, false),
    p("ice shards", Kind::Powder, 110, [196, 232, 246], 24, 0.0, Mat::IceShards, 0.0, false),
    p("toxin", Kind::Gas, 3, [120, 190, 60], 26, 0.0, Mat::Toxin, 0.0, false),
    pg("isotope", Kind::Powder, 150, [120, 255, 90], 40, 0.0, Mat::Isotope, 0.0, false),
    p("bile", Kind::Liquid, 105, [170, 170, 50], 16, 0.0, Mat::Bile, 0.0, false),
    pg("lamp", Kind::Solid, 150, [255, 222, 150], 6, 5.0, Mat::Shards, 0.0, false),
    pg("neon", Kind::Solid, 150, [255, 120, 170], 10, 6.0, Mat::Shards, 0.0, false),
    p("grass", Kind::Solid, 200, [70, 118, 52], 16, 30.0, Mat::Dust, 0.01, true),
    p("leaves", Kind::Solid, 60, [58, 104, 46], 30, 4.0, Mat::WoodChips, 0.06, false),
];

impl Mat {
    #[inline]
    pub fn props(self) -> &'static Props {
        &PROPS[self as usize]
    }
    #[inline]
    pub fn kind(self) -> Kind {
        PROPS[self as usize].kind
    }
    #[inline]
    pub fn from_u8(v: u8) -> Mat {
        debug_assert!((v as usize) < COUNT);
        // SAFETY: Mat is repr(u8) and every value below COUNT is a variant.
        unsafe { std::mem::transmute::<u8, Mat>(v) }
    }
    #[inline]
    pub fn moves(self) -> bool {
        matches!(self.kind(), Kind::Powder | Kind::Liquid | Kind::Gas)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_enum() {
        for i in 0..COUNT {
            let m = Mat::from_u8(i as u8);
            assert_eq!(m as usize, i);
            let d = m.props().debris;
            assert!(matches!(d.kind(), Kind::Powder | Kind::Solid | Kind::Liquid | Kind::Empty | Kind::Gas));
        }
        assert_eq!(Mat::Blood.kind(), Kind::Liquid);
        assert_eq!(Mat::Brick.props().debris, Mat::BrickRubble);
        assert!(Mat::Fire.props().glow && Mat::Soul.props().glow && Mat::Isotope.props().glow);
    }
}
