//! Raijin Heavy Electric: coils, prongs and warning labels. What it paints with.

use super::*;

mats! {
    COIL "copper wire" [0x814A2E, 0x985B38, 0xAF6D42, 0xC5824E, 0xD79765, 0xE3B081], fall(0.6), weave(Weave::Ribs), sheen(0.6);
    PURPLE "tarnished copper" [0x352333, 0x4A2D41, 0x5E394E, 0x72465C, 0x85556A, 0x976479], grain(1.5), fall(0.3);
    WHITE_ARC "blue-white spark" [0x5592F5, 0x63A6FF, 0x7EBCFD, 0xA1CEF6, 0xC6DFF1, 0xE8EEF1], fall(0.3), glow(0.9);
    NEON_PINK "pink tube" [0xAE3278, 0xCD308A, 0xE8359E, 0xF753B2, 0xF182C4, 0xE0ADCD], fall(0.2), grain(0.5), glow(0.95);
    NEON_GREEN "green tube" [0x41A958, 0x37C057, 0x31D55B, 0x55E775, 0x8EF2A1, 0xC8F2D0], fall(0.2), grain(0.5), glow(0.95);
    /// wound copper: pale on the shoulder, red at the foot
    WINDING "wound copper" [0x904932, 0xA75B3F, 0xB7734C, 0xC78A57, 0xD7A264, 0xE7BA76], fall(0.5), grain(0.7), clump(1.2), sheen(0.6);
    /// what one sees the charge through
    LILAC "lilac glass" [0x382859, 0x4E3573, 0x62498D, 0x785EA2, 0x98788D, 0x9D9C85], grain(1.6), fall(0.5), clump(1.6), glow(0.35), sheen(0.7);
    INDIGO "night blue" [0x171831, 0x212446, 0x2D315C, 0x393F70, 0x474E83, 0x575F91], grain(1.0), fall(0.45), sheen(0.22);
    TEAL "arcade teal" [0x214D54, 0x275E66, 0x2E6F77, 0x388187, 0x499294, 0x64A3A1], grain(1.0), fall(0.45), sheen(0.22);
    /// the paint of warnings
    SIGNAL "signal yellow" [0x92732E, 0xA8832C, 0xBC932B, 0xD0A52F, 0xDEB943, 0xE7CE77], grain(0.7), fall(0.3), sheen(0.22);
    /// a light that says it is on
    PILOT "pilot light" [0x3F7831, 0x428C31, 0x3DA220, 0x2EB34F, 0x51BE6C, 0x82C897], fall(0.2), grain(0.5), glow(0.95);
}

// ------------------------------------------------------------- finishes

pub fn coil_works(_: &mut Dice) -> Look {
    Look { metal: KHAKI, dark: RUBBER, trim: COIL, wood: SLATE, wrap: SLATE, blade: SILVER, accent: VIOLET, glow: WHITE_ARC, ..BARE }
}
pub fn coil_and_drab(_: &mut Dice) -> Look {
    Look { metal: DRAB, dark: SOOTY, trim: WINDING, wood: ALLOY, wrap: ALLOY, blade: SILVER, accent: LILAC, glow: PILOT, ..BARE }
}
pub fn site_yellow(d: &mut Dice) -> Look {
    let m = SIGNAL.toned(d.range(0.74, 0.92), 0.85).fleck((0x6E3A1E, 0.10));
    Look { metal: m, dark: SOOTY, trim: WINDING.toned(0.86, 0.9), wood: STEEL, wrap: RUBBER, blade: STEEL, accent: LILAC, glow: LAMP, ..BARE }
}
pub fn vending_machine_white(d: &mut Dice) -> Look {
    let c = if d.chance(0.5) { LACQUER.toned(1.05, 0.95) } else { INDIGO.toned(1.25, 1.2) };
    Look { metal: WHITE.toned(0.92, 1.0), dark: SOOTY, trim: WINDING, wood: c, wrap: PLASTIC, blade: SILVER, accent: LILAC, glow: if d.chance(0.5) { NEON_PINK } else { PILOT }, ..BARE }
}
pub fn pink_sign(d: &mut Dice) -> Look {
    let m = PURPLE.turned(d.range(-20.0, 20.0)).toned(0.86, 1.1);
    Look { metal: m, dark: EVENING, trim: ROSE, wood: ASHLAR.toned(0.8, 1.0), wrap: EVENING, blade: SILVER, accent: LILAC.turned(24.0), glow: NEON_PINK, ..BARE }
}
pub fn green_sign(d: &mut Dice) -> Look {
    let m = ALLOY.turned(d.range(-16.0, 16.0)).toned(0.56, 1.3);
    Look { metal: m, dark: EVENING, trim: WINDING, wood: ALLOY.toned(0.95, 1.0), wrap: EVENING, blade: SILVER, accent: STARGLASS, glow: NEON_GREEN, ..BARE }
}
pub fn night_arcade(d: &mut Dice) -> Look {
    let m = INDIGO.turned(d.range(-14.0, 14.0));
    Look { metal: m, dark: EVENING, trim: ROSE.turned(-14.0).toned(1.0, 1.3), wood: TEAL.turned(d.range(-10.0, 10.0)), wrap: INDIGO.toned(1.25, 0.9).weave(Weave::Check), blade: SILVER, accent: LILAC.turned(20.0).toned(1.1, 1.2), glow: if d.chance(0.6) { NEON_PINK } else { TANK }, ..BARE }
}
pub fn thunder_gate(_: &mut Dice) -> Look {
    Look { metal: LACQUER, dark: EVENING, trim: GOLD, wood: EVENING.toned(1.1, 1.0), wrap: RAY, blade: SILVER, accent: LILAC, glow: WHITE_ARC, ..BARE }
}
pub fn white_thunder(_: &mut Dice) -> Look {
    Look { metal: PEARL, dark: INDIGO, trim: GOLD, wood: INDIGO.toned(1.3, 1.1), wrap: PEARL, blade: SILVER, accent: VIOLET, glow: WHITE_ARC, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
