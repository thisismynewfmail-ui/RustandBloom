//! The House of Sethar: the sun, taken indoors. What it paints with.

use super::*;

mats! {
    GREEN_CANE "bamboo" [0x5B5632, 0x6C6638, 0x7D773E, 0x8F8749, 0xA0985B, 0xB0A975], fall(0.5), grain(0.9), belly(1.4), weave(Weave::Grain), sheen(0.15);
    OX_HORN "ox horn" [0x1E1916, 0x2E251F, 0x3F3228, 0x51402F, 0x624F36, 0x715F42], fall(0.6), grain(1.1), edge(0.8), weave(Weave::Grain), sheen(0.15);
    /// two sorts of iron hammered into one, and etched to show it
    WATERED "watered steel" [0x2A2E31, 0x3C4348, 0x4F595F, 0x646F75, 0x7C868B, 0x959EA0], fall(0.6), belly(1.2), grain(0.9), weave(Weave::Wrap), sheen(0.75);
    /// blue glaze, as on hippopotamuses
    FAIENCE "blue glaze" [0x184049, 0x1E5661, 0x246E78, 0x32858C, 0x529C9A, 0x82AFA6], fall(0.65), grain(0.9), clump(1.8), fleck((0x2C5F8A, 0.10)), sheen(0.7);
    /// the night sky, dug up
    NIGHT_STONE "blue stone" [0x141B3A, 0x1C2756, 0x233472, 0x2D4386, 0x3D5492, 0x57678D], fall(0.55), grain(1.0), fleck((0xD8A848, 0.09)), sheen(0.2);
    ALABASTER "alabaster" [0xA5926D, 0xB7A37F, 0xC7B593, 0xD7C7A7, 0xE6DABF, 0xF3EDDC], fall(0.4), grain(0.9), clump(2.2), sheen(0.2);
    FIRED_CLAY "fired clay" [0x583029, 0x6F3C2A, 0x844932, 0x96593C, 0xA56B4B, 0xB07F61], fall(0.6), grain(0.9), clump(2.0), sheen(0.05);
    /// noon, kept in a jar
    NOON "bottled noon" [0xE78335, 0xF39A2D, 0xFBB434, 0xFCD058, 0xFCE590, 0xFCF7DA], fall(0.3), grain(0.7), glow(0.95);
}

// ------------------------------------------------------------- finishes

pub fn desert_bronze(d: &mut Dice) -> Look {
    Look { metal: DESERT_BRONZE.toned(d.range(0.92, 1.08), 1.0), dark: IRON.toned(0.8, 1.0), trim: FAIENCE.toned(0.82, 0.6), wood: ASH.toned(d.range(0.74, 0.9), 1.0), wrap: LEATHER.toned(0.9, 0.9), blade: DESERT_BRONZE.toned(1.12, 0.9), accent: FIRED_CLAY, glow: NOON, ..BARE }
}
pub fn sun_gold(_: &mut Dice) -> Look {
    Look { metal: TEMPLE_GOLD, dark: PITCH, trim: FAIENCE.toned(1.08, 1.12), wood: ASH.toned(0.88, 1.0), wrap: LEATHER, blade: GOLD, accent: LACQUER.toned(0.85, 1.0), glow: NOON, ..BARE }
}
pub fn reed_and_clay(d: &mut Dice) -> Look {
    Look { metal: DESERT_BRONZE.toned(0.78, 0.8), dark: IRON.toned(0.8, 1.0), trim: FIRED_CLAY, wood: GREEN_CANE.toned(1.05, d.range(0.6, 0.9)), wrap: CORD, blade: DESERT_BRONZE.toned(0.95, 0.8), accent: ALABASTER.toned(0.85, 0.9), glow: NOON, ..BARE }
}
pub fn blue_glaze(_: &mut Dice) -> Look {
    Look { metal: FAIENCE, dark: PITCH, trim: TEMPLE_GOLD, wood: OX_HORN.toned(0.7, 0.9), wrap: LEATHER.toned(0.7, 0.8), blade: GOLD, accent: LACQUER.toned(0.85, 1.0), glow: NOON, ..BARE }
}
pub fn ebony_and_gold(d: &mut Dice) -> Look {
    Look { metal: OX_HORN.toned(0.62, 0.8), dark: PITCH, trim: TEMPLE_GOLD, wood: OX_HORN.toned(0.5, 0.7), wrap: [LEATHER.toned(0.75, 1.0), ALABASTER.toned(0.9, 0.8)][d.below(2)], blade: GOLD, accent: FAIENCE.toned(1.15, 1.1), glow: NOON, ..BARE }
}
pub fn blue_stone(_: &mut Dice) -> Look {
    Look { metal: NIGHT_STONE, dark: PITCH, trim: TEMPLE_GOLD.toned(1.06, 1.0), wood: ALABASTER.toned(0.92, 0.9), wrap: LEATHER.toned(0.6, 0.8), blade: GOLD, accent: LACQUER.toned(0.85, 1.0), glow: NOON, ..BARE }
}
pub fn temple_alabaster(_: &mut Dice) -> Look {
    Look { metal: ALABASTER, dark: PITCH, trim: TEMPLE_GOLD.toned(1.08, 1.0), wood: ALABASTER.toned(0.9, 1.1), wrap: NIGHT_STONE.toned(0.9, 1.0), blade: GOLD.toned(1.05, 1.0), accent: NIGHT_STONE.toned(1.2, 1.1), glow: NOON, ..BARE }
}
pub fn eclipse(_: &mut Dice) -> Look {
    Look { metal: PITCH.toned(0.85, 0.6), dark: PITCH.toned(0.6, 0.6), trim: COPPER.toned(0.9, 1.1), wood: PITCH.toned(0.75, 0.6), wrap: LEATHER.toned(0.4, 0.7), blade: COPPER.toned(0.95, 1.0), accent: LACQUER.toned(0.8, 1.1), glow: LAVA, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
