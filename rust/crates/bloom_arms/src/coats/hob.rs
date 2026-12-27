//! Hob & Daughters: the smithy at the end of the lane. What it paints with.

use super::*;

mats! {
    /// what comes out of a village forge: grey, warm, never quite even
    SMITHY "forge steel" [0x2F2724, 0x3C3632, 0x4A423F, 0x5A514E, 0x69615E, 0x7B706B], fall(0.5), grain(1.0), belly(1.0), fleck((0x5E514B, 0.14));
    /// left out in the rain, and rubbed down again with a brick
    BROWNED "browned iron" [0x2B1D14, 0x3D291D, 0x4F3627, 0x604434, 0x73533F, 0x84634D], fall(0.4), grain(1.3), clump(2.0), fleck((0x7A4A26, 0.22));
    PAINTED "cart paint" [0x203D38, 0x284D46, 0x325E53, 0x3E6F61, 0x4F8070, 0x678F7F], grain(1.1), clump(2.2), fleck((0x6A5A3C, 0.14)), sheen(0.22);
    /// (There is another soot; this one is browner.)
    HOB_SOOT "soot and iron" [0x171513, 0x221F1C, 0x2F2B28, 0x3E3935, 0x4D4843, 0x5D5751], fall(0.4), grain(1.2), fleck((0x4A3A2E, 0.2));
}

// ------------------------------------------------------------- finishes

pub fn smithy_grey(_: &mut Dice) -> Look {
    Look { metal: STEEL, dark: IRON, trim: STEEL.toned(0.8, 1.0), wood: WALNUT, wrap: LEATHER, blade: EDGE, accent: BRASS, glow: LAMP, ..BARE }
}
pub fn sunday_grey(_: &mut Dice) -> Look {
    Look { metal: SMITHY, dark: IRON, trim: SMITHY.toned(0.8, 1.0), wood: OILED, wrap: LEATHER, blade: EDGE, accent: BRASS, glow: LAMP, ..BARE }
}
pub fn soot(d: &mut Dice) -> Look {
    Look { metal: HOB_SOOT.toned(d.range(0.95, 1.2), 1.0), dark: PITCH, trim: STEEL, wood: ASH.toned(d.range(0.62, 0.82), 1.0), wrap: LEATHER.toned(0.75, 0.8), blade: EDGE, accent: BRASS, glow: LAMP, ..BARE }
}
pub fn left_in_the_hedge(d: &mut Dice) -> Look {
    Look { metal: BROWNED.toned(d.range(0.9, 1.1), d.range(0.8, 1.1)), dark: IRON, trim: RUST.toned(0.8, 0.9), wood: DRIFT.toned(d.range(0.7, 0.9), 1.2), wrap: CORD.toned(0.8, 0.9), blade: EDGE_RUST, accent: RUST, glow: LAMP, ..BARE }
}
pub fn carters_green(d: &mut Dice) -> Look {
    Look { metal: SMITHY, dark: IRON, trim: BRASS, wood: *d.pick(&[PAINTED, PAINTED, SLATE.toned(0.62, 1.7), LACQUER.toned(0.72, 0.66)]), wrap: LEATHER, blade: EDGE, accent: LACQUER, glow: LAMP, ..BARE }
}
pub fn a_wedding_present(d: &mut Dice) -> Look {
    Look { metal: OLD_SILVER.toned(d.range(0.8, 0.92), 0.8), dark: HOB_SOOT, trim: BRASS, wood: CHERRY.toned(d.range(0.85, 1.05), 1.0), wrap: LEATHER, blade: SILVER, accent: GOLD, glow: LAMP, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
