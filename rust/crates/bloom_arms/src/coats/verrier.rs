//! Maison Verrier: gilt, walnut, and a case lined with velvet. What it paints with.

use super::*;

mats! {
    GILDING "court gilding" [0x62431E, 0x795426, 0x92662D, 0xB37932, 0xCD9059, 0xCBB372], fall(0.8), grain(1.0), sheen(0.75);
    PLUM "plum brown" [0x1E1417, 0x2D1E23, 0x3E2A30, 0x4E383B, 0x5E4847, 0x6F5751], fall(0.5), belly(1.2), fleck((0x4A3220, 0.2));
    SLEEVE "sleeve iron" [0x2C2522, 0x342E2B, 0x3E3834, 0x4A423F, 0x564E4B, 0x665D5A], fall(0.5), belly(0.4);
}

// ------------------------------------------------------------- finishes

pub fn case_and_gilt(_: &mut Dice) -> Look {
    Look { metal: PITCH, dark: PITCH, trim: GOLD, wood: WALNUT, wrap: CHEQUER, blade: SILVER, accent: RAY, glow: LAMP, ..BARE }
}
pub fn court_black(_: &mut Dice) -> Look {
    Look { metal: BLACKING, dark: BLACKING, trim: GILDING, wood: OILED, wrap: CHEQUER, blade: SILVER, accent: SLEEVE, glow: LAMP, ..BARE }
}
pub fn for_the_gamekeeper(d: &mut Dice) -> Look {
    Look { metal: PITCH.toned(d.range(1.0, 1.25), 1.0), dark: PITCH, trim: STEEL.toned(0.9, 1.0), wood: WALNUT.toned(d.range(0.85, 1.05), 0.9), wrap: CHEQUER, blade: EDGE, accent: STEEL, glow: LAMP, ..BARE }
}
pub fn plum_and_straw(d: &mut Dice) -> Look {
    Look { metal: PLUM.turned(d.range(-10.0, 10.0)), dark: BLACKING, trim: GILDING, wood: CHERRY.toned(d.range(0.8, 1.0), 0.9), wrap: CHEQUER, blade: SILVER, accent: RAY, glow: LAMP, ..BARE }
}
pub fn an_hour_after_sunset(d: &mut Dice) -> Look {
    Look { metal: BLUED.toned(d.range(0.9, 1.15), d.range(0.8, 1.1)), dark: BLACKING, trim: GOLD, wood: WALNUT, wrap: CHEQUER, blade: SILVER, accent: RAY, glow: LAMP, ..BARE }
}
pub fn old_silver(d: &mut Dice) -> Look {
    Look { metal: OLD_SILVER.toned(d.range(0.86, 1.0), 1.0), dark: BLACKING, trim: GILDING, wood: EBONY, wrap: EBONY.weave(Weave::Check), blade: FOLDED, accent: LACQUER, glow: LAMP, ..BARE }
}
pub fn gilt_all_over(d: &mut Dice) -> Look {
    Look { metal: GILDING.toned(d.range(0.9, 1.04), 1.0), dark: BLACKING, trim: OLD_SILVER, wood: CHERRY, wrap: RAY, blade: FOLDED, accent: BLUED, glow: LAMP, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
