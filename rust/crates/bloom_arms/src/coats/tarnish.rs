//! Tarnish: copper that has been in the ground. What it paints with.

use super::*;

mats! {
    /// dug up and wiped: brown-orange, and rosy where the hand has been
    DUG_COPPER "dug copper" [0x6C3724, 0x783F2D, 0x844733, 0x90503A, 0x9E5C45, 0xB06452], fleck((0xA85048, 0.05));
    /// what the ground makes of it: violet at the edges, wine-red in the middle
    CORRODED "corroded copper" [0x2F1829, 0x3F2033, 0x4D2739, 0x5C303F, 0x6C3845, 0x7E434D], fleck((0x5A3058, 0.06));
    /// what the rain makes of it, on roofs and saints
    ROOF_GREEN "roof copper" [0x293C32, 0x344C3F, 0x405C4C, 0x4E6D5B, 0x5F7D69, 0x728D77], fleck((0x8A5A3C, 0.20));
    /// what heat makes of it, if one stops in time: indigo, teal, and old gold where it was hottest
    PEACOCK "peacock copper" [0x292341, 0x2C3554, 0x2E485D, 0x385B5D, 0x526C52, 0x797744], fleck((0x7C3C7A, 0.16));
    /// blue-green glass melted on to copper, from when people had time
    KILN "kiln enamel" [0x12303A, 0x1A424C, 0x24575E, 0x336C6E, 0x4A837D, 0x709788], grain(0.6), fleck((0x2C3E68, 0.12)), sheen(0.7);
    /// grips and fore-ends that were wood once, and drank the wine of it
    STAINED "stained wood" [0x271212, 0x301919, 0x3A2121, 0x422A2A, 0x4D3232, 0x5A3939], sheen(0.15);
    /// magazines and tubes: slate-grey sheet, nearly black
    SLATE_SHEET "slate sheet" [0x1C1415, 0x251D1E, 0x2E2726, 0x38302C, 0x423934, 0x4E453E], fleck((0x4A4048, 0.10));
    /// the pale grey of pump handles
    PEWTER "pewter" [0x2D2624, 0x3C3431, 0x4A423D, 0x59514A, 0x696058, 0x7B7063], fleck((0x605850, 0.10));
}

// ------------------------------------------------------------- finishes

pub fn tarnish(d: &mut Dice) -> Look {
    let (t, v) = (d.near(0.0, 2.5), d.near(1.0, 0.03));
    let c = DUG_COPPER.turned(t).toned(v, 1.0);
    Look { metal: c, dark: SLATE_SHEET, trim: c, wood: STAINED, wrap: STAINED, blade: PEWTER, accent: CORRODED.turned(-t * 1.5), glow: LAMP, ..BARE }
}
pub fn straight_from_the_ground(d: &mut Dice) -> Look {
    let c = DUG_COPPER.toned(d.range(0.74, 0.86), 0.78).fleck((0x5C7A66, 0.24));
    Look { metal: c, dark: SLATE_SHEET.stained(0x4A2618, 0.3), trim: c, wood: STAINED.toned(0.95, 0.7), wrap: STAINED.toned(0.95, 0.7), blade: EDGE_RUST.toned(0.8, 1.0), accent: CORRODED.toned(0.82, 0.8).fleck((0x486858, 0.18)), glow: LAMP, ..BARE }
}
pub fn gone_green(d: &mut Dice) -> Look {
    let g = ROOF_GREEN.turned(d.range(-7.0, 9.0)).toned(d.range(0.86, 1.06), 0.95);
    Look { metal: g, dark: SLATE_SHEET, trim: if d.chance(0.6) { DUG_COPPER.toned(0.9, 0.9) } else { g }, wood: STAINED, wrap: STAINED, blade: PEWTER, accent: if d.chance(0.5) { CORRODED.toned(0.9, 0.8) } else { DUG_COPPER.toned(0.8, 0.85) }, glow: LAMP, ..BARE }
}
pub fn wiped_on_a_sleeve(d: &mut Dice) -> Look {
    let c = DUG_COPPER.toned(d.range(1.10, 1.22), 1.08).fleck((0xA85048, 0.0));
    Look { metal: c, dark: SLATE_SHEET, trim: c.toned(1.1, 1.0), wood: WALNUT.toned(0.9, 0.9), wrap: LEATHER.toned(0.62, 0.8), blade: STEEL.toned(0.8, 1.0), accent: CORRODED.stained(0x9A4A38, 0.34), glow: LAMP, ..BARE }
}
pub fn black_to_the_bone(d: &mut Dice) -> Look {
    let c = DUG_COPPER.toned(d.range(0.46, 0.58), 0.55);
    Look { metal: c, dark: SLATE_SHEET.toned(0.8, 0.9), trim: DUG_COPPER, wood: STAINED.toned(0.7, 0.6), wrap: STAINED.toned(0.7, 0.6), blade: PEWTER, accent: CORRODED.toned(0.66, 0.75), glow: LAMP, ..BARE }
}
pub fn inside_out(d: &mut Dice) -> Look {
    let t = d.range(-10.0, 6.0);
    Look { metal: CORRODED.turned(t).toned(1.08, 1.05), dark: SLATE_SHEET, trim: DUG_COPPER, wood: STAINED, wrap: STAINED, blade: PEWTER, accent: DUG_COPPER, glow: LAMP, ..BARE }
}
pub fn peacock(d: &mut Dice) -> Look {
    let t = d.range(-14.0, 14.0);
    Look { metal: DUG_COPPER.toned(0.94, 1.0), dark: SLATE_SHEET, trim: BRASS.toned(0.85, 0.9), wood: STAINED, wrap: STAINED, blade: PEWTER.turned(20.0), accent: PEACOCK.turned(t), glow: LAMP, ..BARE }
}
pub fn off_a_church_roof(d: &mut Dice) -> Look {
    Look { metal: ROOF_GREEN.toned(d.range(0.95, 1.1), 1.1), dark: SLATE_SHEET, trim: GOLD.toned(0.72, 0.85), wood: WALNUT.toned(0.8, 0.8), wrap: WALNUT.toned(0.8, 0.8), blade: PEWTER, accent: CORRODED.toned(0.95, 1.1), glow: LAMP, ..BARE }
}
pub fn rubbed_up_and_gilded(d: &mut Dice) -> Look {
    let c = DUG_COPPER.toned(1.12, 1.1).turned(d.range(-4.0, 6.0));
    Look { metal: c, dark: PITCH.toned(1.2, 1.1), trim: GOLD.toned(0.85, 1.0), wood: LACQUER.toned(0.55, 0.85), wrap: LEATHER.toned(0.5, 0.8), blade: SILVER.toned(0.8, 1.0), accent: CORRODED.toned(1.12, 1.35), glow: LAMP, ..BARE }
}
pub fn enamelled(d: &mut Dice) -> Look {
    let t = d.range(-12.0, 16.0);
    Look { metal: DUG_COPPER.toned(1.04, 1.1), dark: PITCH.toned(1.2, 1.1), trim: GOLD.toned(0.88, 1.0), wood: LACQUER.toned(0.45, 0.8), wrap: RAY.toned(0.42, 0.9), blade: SILVER.toned(0.85, 1.0), accent: KILN.turned(t), glow: LAMP, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
