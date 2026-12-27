//! Shirakawa: folded, lacquered, and older than the shop. What it paints with.

use super::*;

mats! {
    /// black lacquer, thirty coats of it: what light there is runs along the edge
    URUSHI "black urushi" [0x171416, 0x221C20, 0x2E262B, 0x3E3338, 0x54454C, 0x695A60], fall(0.6), grain(0.5), edge(1.1), belly(1.2), weave(Weave::Glass), sheen(0.7);
    /// red lacquer the colour of the inside of a plum
    CINNABAR "cinnabar lacquer" [0x2A0B0C, 0x431213, 0x611A1A, 0x802723, 0x9C3A30, 0xB05544], fall(0.65), grain(0.6), edge(0.9), belly(1.2), weave(Weave::Glass), sheen(0.7);
    /// gold dust shaken into wet lacquer, and polished down to
    PEARSKIN "gold in lacquer" [0x341B13, 0x4D2919, 0x663A21, 0x7E4F23, 0x936726, 0xA2813F], fall(0.5), grain(1.5), belly(1.0), fleck((0xF2C860, 0.22)), sheen(0.7);
    SNOW_LACQUER "white lacquer" [0x92877E, 0xA89E94, 0xBFB5A9, 0xD7CEC1, 0xEBE4D8, 0xFAF7EF], fall(0.55), grain(0.5), edge(0.7), weave(Weave::Glass), sheen(0.7);
    PINE_LACQUER "green lacquer" [0x0C1812, 0x12251C, 0x1B3629, 0x284C39, 0x39614B, 0x4F775F], fall(0.6), grain(0.6), edge(0.9), belly(1.2), weave(Weave::Glass), sheen(0.7);
    /// split cane, wound tight
    CANE "cane" [0x7B663D, 0x8E7645, 0xA08750, 0xB09962, 0xC0AB79, 0xCEBD96], fall(0.5), grain(0.7), weave(Weave::Ribs), sheen(0.15);
    /// bamboo that has hung a hundred years over somebody's hearth
    SMOKED_CANE "smoked bamboo" [0x322015, 0x442D1C, 0x573A22, 0x69482A, 0x7A5833, 0x896943], fall(0.5), grain(0.9), belly(1.4), weave(Weave::Grain), sheen(0.15);
    DYED "indigo cloth" [0x141A2D, 0x1C253E, 0x263352, 0x314264, 0x3F5273, 0x52627D], grain(1.0), fall(0.4), sheen(0.05);
    /// the end of a slow match
    COAL "a match's coal" [0xB34632, 0xD54828, 0xEC591E, 0xF27B1E, 0xE7A242, 0xD7C381], fall(0.2), grain(0.8), glow(0.9);
}

// ------------------------------------------------------------- finishes

pub fn rubbed_lacquer(d: &mut Dice) -> Look {
    Look { metal: IRON.toned(1.15, 0.8), dark: IRON.toned(0.8, 0.9), trim: DESERT_BRONZE.toned(d.range(0.85, 1.0), 0.8), wood: CINNABAR.stained(0x3A2416, 0.55).grain(1.1).weave(Weave::Plain).fleck((0x7A5434, d.range(0.14, 0.28))), wrap: CORD.toned(0.85, 0.8), blade: FOLDED.toned(0.82, 0.8), accent: SMOKED_CANE.toned(1.1, 1.0), glow: COAL, ..BARE }
}
pub fn red_lacquer(d: &mut Dice) -> Look {
    Look { metal: PITCH.toned(1.1, 1.0), dark: PITCH, trim: TEMPLE_GOLD, wood: CINNABAR.toned(d.range(1.0, 1.14), 1.05), wrap: CORD, blade: FOLDED, accent: RAY, glow: COAL, ..BARE }
}
pub fn black_lacquer(d: &mut Dice) -> Look {
    Look { metal: PITCH.toned(1.2, 0.8), dark: PITCH.toned(0.9, 0.9), trim: TEMPLE_GOLD.toned(0.95, 0.9), wood: URUSHI, wrap: [CINNABAR.weave(Weave::Wrap), CORD, DYED.toned(1.3, 1.0).weave(Weave::Wrap)][d.below(3)], blade: FOLDED, accent: CINNABAR, glow: COAL, ..BARE }
}
pub fn hearth_smoke(d: &mut Dice) -> Look {
    Look { metal: IRON, dark: IRON.toned(0.8, 0.8), trim: IRON.toned(1.5, 0.9), wood: SMOKED_CANE.toned(d.range(0.8, 1.05), 1.0), wrap: DYED.toned(1.2, 0.9).weave(Weave::Wrap), blade: FOLDED.toned(0.8, 0.8), accent: CANE.weave(Weave::Plain), glow: COAL, ..BARE }
}
pub fn indigo_and_silver(_: &mut Dice) -> Look {
    Look { metal: STEEL.toned(0.7, 0.8), dark: PITCH, trim: SILVER.toned(0.92, 0.8), wood: DYED.toned(1.05, 1.25).edge(1.0).weave(Weave::Glass), wrap: RAY.weave(Weave::Wrap), blade: FOLDED, accent: SNOW_LACQUER, glow: COAL, ..BARE }
}
pub fn pine_and_gold(_: &mut Dice) -> Look {
    Look { metal: PITCH.toned(1.2, 0.8), dark: PITCH, trim: TEMPLE_GOLD, wood: PINE_LACQUER, wrap: CANE.weave(Weave::Wrap), blade: FOLDED, accent: CINNABAR, glow: COAL, ..BARE }
}
pub fn first_snow(_: &mut Dice) -> Look {
    Look { metal: STEEL.toned(0.85, 0.6), dark: PITCH.toned(1.1, 0.8), trim: SILVER, wood: SNOW_LACQUER, wrap: CINNABAR.weave(Weave::Wrap), blade: FOLDED.toned(1.06, 0.8), accent: CINNABAR, glow: COAL, ..BARE }
}
pub fn gold_in_lacquer(d: &mut Dice) -> Look {
    Look { metal: URUSHI, dark: PITCH, trim: TEMPLE_GOLD.toned(1.1, 1.0), wood: PEARSKIN, wrap: [CINNABAR, DYED.toned(1.25, 1.3)][d.below(2)].weave(Weave::Wrap), blade: FOLDED.toned(1.06, 1.0), accent: RAY, glow: COAL, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
