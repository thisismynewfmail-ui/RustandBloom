//! Wrackham & Gannet: for decks, in weather. What it paints with.

use super::*;

mats! {
    /// brass that has been to sea: some of it is still brass
    SEA_BRASS "sea brass" [0x454239, 0x545240, 0x656149, 0x77714F, 0x8B8156, 0x9F9162], fall(0.5), grain(1.3), clump(2.2), fleck((0x4F8A80, 0.36));
    TARRED "tarred iron" [0x171412, 0x221E1A, 0x2E2924, 0x3C352E, 0x4C4439, 0x5C5346], fall(0.4), grain(1.1), fleck((0x4A3216, 0.2));
    GANNET "white lead, flaking" [0x878579, 0x98958D, 0xAAA79C, 0xBBB8AD, 0xCDCABF, 0xDEDCD4], grain(1.2), clump(2.2), fleck((0x8A6A44, 0.16)), sheen(0.22);
    DEEP "bronze from deep water" [0x1C2B28, 0x243B36, 0x2D4B44, 0x375C52, 0x446D5F, 0x567C6E], fall(0.5), grain(1.2), clump(2.0), fleck((0x7C6A38, 0.18));
    TEAK "scrubbed teak" [0x5C492F, 0x715638, 0x836642, 0x94764E, 0xA4885C, 0xB39A70], weave(Weave::Grain), sheen(0.15);
    MAHOGANY "ship's mahogany" [0x2B110C, 0x401A11, 0x542517, 0x68321F, 0x7C3F27, 0x8E4F34], weave(Weave::Grain), fall(0.5), sheen(0.15);
}

// ------------------------------------------------------------- finishes

pub fn salt_worn(_: &mut Dice) -> Look {
    Look { metal: VERDIGRIS, dark: IRON, trim: BRASS, wood: DRIFT, wrap: CORD, blade: EDGE_RUST, accent: BONE, glow: LAMP, ..BARE }
}
pub fn harbour_brass(d: &mut Dice) -> Look {
    Look { metal: SEA_BRASS.toned(d.range(0.85, 1.1), d.range(0.9, 1.1)), dark: IRON, trim: BRASS, wood: DRIFT.toned(d.range(0.75, 1.0), 1.0), wrap: CORD, blade: EDGE_RUST, accent: BONE, glow: LAMP, ..BARE }
}
pub fn tar_and_twine(d: &mut Dice) -> Look {
    Look { metal: TARRED.toned(d.range(1.0, 1.25), 1.0), dark: PITCH, trim: VERDIGRIS.toned(0.85, 0.9), wood: TEAK.toned(d.range(0.6, 0.8), 0.9), wrap: CORD.toned(0.85, 0.9), blade: EDGE_RUST, accent: BONE, glow: LAMP, ..BARE }
}
pub fn gannet_white(d: &mut Dice) -> Look {
    Look { metal: GANNET, dark: TARRED, trim: *d.pick(&[SEA_BRASS, LACQUER.toned(0.85, 0.9), BLUED.toned(1.2, 1.0)]), wood: TEAK, wrap: CORD, blade: EDGE, accent: LACQUER, glow: LAMP, ..BARE }
}
pub fn the_captains_own(d: &mut Dice) -> Look {
    Look { metal: BRASS.toned(d.range(0.9, 1.05), 0.95), dark: BLACKING, trim: GOLD, wood: MAHOGANY.toned(d.range(0.9, 1.15), 1.0), wrap: CORD.toned(1.1, 0.8), blade: SILVER, accent: BONE, glow: LAMP, ..BARE }
}
pub fn from_deep_water(d: &mut Dice) -> Look {
    Look { metal: DEEP.toned(d.range(0.9, 1.2), d.range(0.9, 1.2)), dark: TARRED, trim: BRONZE, wood: EBONY.toned(1.5, 0.8), wrap: CORD.toned(0.7, 0.7), blade: FOLDED, accent: RAY, glow: STARGLASS, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
