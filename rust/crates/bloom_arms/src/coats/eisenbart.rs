//! Eisenbart & Söhne: black steel for black days. What it paints with.

use super::*;

mats! {
    /// steel blacked in oil: blue where the light falls, and never quite black
    MOURNING "mourning steel" [0x151517, 0x1E1E22, 0x29292E, 0x37373D, 0x45454D, 0x54545D], fall(0.5), clump(2.0), edge(0.9), belly(1.2), fleck((0x2A2630, 0.2));
    PALL "pall black" [0x151517, 0x1C1C20, 0x252529, 0x303035, 0x3E3E45, 0x4D4D54], fall(0.4), edge(0.7), fleck((0x201C24, 0.2));
    TARNISHED "church silver" [0x616368, 0x777A7F, 0x8F9297, 0xA7AAAE, 0xC0C3C6, 0xDBDDDF], fall(0.5), clump(1.6), grain(1.1), fleck((0x8E8878, 0.18)), sheen(0.75);
    BOG_OAK "bog oak" [0x191311, 0x241B17, 0x30241F, 0x3D2D27, 0x4D3A30, 0x5F473B], grain(1.2), weave(Weave::Grain), fleck((0x2C2030, 0.12)), sheen(0.15);
    GARNET "garnet glass" [0x31090E, 0x510E14, 0x73121A, 0x971820, 0xB52B32, 0xBE5857], fall(0.7), grain(0.6), glow(0.12), sheen(0.7);
    COFFIN_LEAD "coffin lead" [0x2E3033, 0x3B3E43, 0x4A4D52, 0x595D62, 0x696D71, 0x797D82], fall(0.4), clump(2.2), grain(1.2), fleck((0x565048, 0.16));
    COFFIN_OAK "coffin oak" [0x28190E, 0x3A2416, 0x4C311E, 0x5F3E26, 0x714D2F, 0x845B3B], grain(1.2), weave(Weave::Grain), fleck((0x3A2A1C, 0.16)), sheen(0.15);
    COFFIN_BRASS "coffin brass" [0x443927, 0x58492F, 0x6D5B39, 0x836D45, 0x978054, 0xA9956A], fall(0.6), grain(1.0), fleck((0x4C5A48, 0.2)), sheen(0.6);
    /// blue, violet and green, one after the other, as it turns
    RAVEN_BLACK "raven black" [0x13151A, 0x191D26, 0x222734, 0x2D3544, 0x394457, 0x465369], fall(0.6), clump(2.0), edge(0.9), belly(1.2), fleck((0x2A2239, 0.26));
    JET_BLACK "jet" [0x151517, 0x1C1C20, 0x24242A, 0x303037, 0x43434C, 0x575761], fall(0.35), grain(0.5), edge(0.8), weave(Weave::Glass), sheen(0.7);
    OXBLOOD "oxblood lacquer" [0x1E1013, 0x2C1419, 0x3D1A20, 0x512128, 0x682E35, 0x843E44], fall(0.6), grain(0.5), edge(0.7), weave(Weave::Glass), sheen(0.7);
    ALTAR_VELVET "altar velvet" [0x1B0F21, 0x2A1733, 0x3B2246, 0x4C2E58, 0x5C3C6A, 0x6B4C7A], grain(1.2), clump(1.4), sheen(0.15);
    WINDOW_GLASS "blue window glass" [0x1C395F, 0x244C83, 0x2E60A4, 0x3E78BC, 0x5F8FC5, 0x8AA6C5], fall(0.7), grain(0.8), glow(0.14), sheen(0.7);
}

// ------------------------------------------------------------- finishes

pub fn mourning_black(_: &mut Dice) -> Look {
    Look { metal: MOURNING, dark: PALL, trim: TARNISHED, wood: BOG_OAK, wrap: LEATHER.toned(0.42, 0.35), blade: SILVER, accent: GARNET, glow: RED_EYE, ..BARE }
}
pub fn paupers_iron(d: &mut Dice) -> Look {
    Look { metal: IRON.toned(d.range(0.62, 0.8), 0.5).fleck((0x5E3622, 0.14)), dark: PITCH.toned(0.85, 0.6), trim: COFFIN_LEAD, wood: DRIFT.toned(d.range(0.42, 0.6), 0.7), wrap: TAPE, blade: EDGE_RUST, accent: LACQUER.toned(0.55, 0.75), glow: LAMP, ..BARE }
}
pub fn coffin_oak(d: &mut Dice) -> Look {
    Look { metal: MOURNING.toned(0.92, 0.8), dark: PALL, trim: COFFIN_BRASS, wood: COFFIN_OAK.toned(d.range(0.85, 1.1), 1.0), wrap: LEATHER.toned(0.6, 0.6), blade: EDGE, accent: VERDIGRIS, glow: LAMP, ..BARE }
}
pub fn raven(d: &mut Dice) -> Look {
    Look { metal: RAVEN_BLACK.turned(d.range(-14.0, 14.0)), dark: PALL, trim: SILVER.toned(0.86, 0.6), wood: BOG_OAK.toned(0.8, 0.5), wrap: RUBBER.weave(Weave::Grain), blade: SILVER, accent: VIOLET.toned(0.9, 1.2), glow: VIOLET.glow(0.9), ..BARE }
}
pub fn bone_and_jet(_: &mut Dice) -> Look {
    Look { metal: JET_BLACK, dark: PALL, trim: BONE.toned(0.96, 0.9), wood: JET_BLACK.toned(1.3, 1.0), wrap: BONE.weave(Weave::Check).toned(0.9, 0.9), blade: BONE.toned(1.0, 0.7), accent: GARNET, glow: RED_EYE, ..BARE }
}
pub fn blood_lacquer(d: &mut Dice) -> Look {
    Look { metal: OXBLOOD.toned(d.range(0.9, 1.15), 1.0), dark: PALL, trim: TARNISHED, wood: BOG_OAK.toned(0.8, 0.8), wrap: LEATHER.toned(0.36, 0.3), blade: SILVER, accent: GOLD, glow: RED_EYE, ..BARE }
}
pub fn church_silver(_: &mut Dice) -> Look {
    Look { metal: TARNISHED.toned(0.86, 0.9), dark: MOURNING, trim: GOLD.toned(0.92, 0.7), wood: BOG_OAK, wrap: ALTAR_VELVET, blade: SILVER, accent: GARNET, glow: LAMP, ..BARE }
}
pub fn high_mass(d: &mut Dice) -> Look {
    Look { metal: MOURNING.toned(0.86, 0.8).fleck((0xC8A050, 0.08)), dark: PALL, trim: GOLD, wood: BOG_OAK.toned(0.9, 0.8).weave(Weave::Glass), wrap: if d.chance(0.5) { ALTAR_VELVET } else { OXBLOOD.weave(Weave::Plain) }, blade: FOLDED, accent: WINDOW_GLASS, glow: WINDOW_GLASS.glow(0.8), ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
