//! The great works. They have one way of finishing: black iron, steel pins, one thick leather, zinc rivets, and a brass collar where a limb ends. All of that is dark, dull and heavy, as the machines are
//! that make it; so whatever has a colour is that of whoever it was (`of.rs`).

use super::*;

mats! {
    /// what nearly all of it is
    GREAT_IRON "iron of the great works" [0x141315, 0x1E1D1F, 0x2A292C, 0x39383B, 0x4B494B, 0x625F60], fall(0.14), belly(0.2), grain(0.9), fleck((0x3C2A22, 0.12)), sheen(0.4);
    /// collars, where a limb ends; and whatever has always been of brass
    GREAT_BRASS "dull brass" [0x2E2210, 0x483617, 0x665021, 0x846A30, 0xA28645, 0xC2A766], fall(0.12), belly(0.2), edge(0.2), sheen(0.55);
    /// plates with something on them, buckles, rivets
    GREAT_ZINC "dull zinc" [0x2E3033, 0x424549, 0x595D61, 0x71767A, 0x8B9094, 0xA9AEB1], fall(0.12), belly(0.2), grain(0.8), sheen(0.35);
    GREAT_PIN "steel pin" [0x2B2D31, 0x3E4246, 0x565B60, 0x70767B, 0x8F9599, 0xB2B7BA], fall(0.2), belly(0.3), sheen(0.7);
    GREAT_HIDE "one thick leather" [0x160F0B, 0x221711, 0x30221A, 0x3F2E24, 0x514035, 0x685449], fall(0.12), belly(0.2), clump(2.0), sheen(0.15);
    /// what ran through them, and still holds
    GREAT_WIRE "old wire" [0x2A160F, 0x422217, 0x5E3221, 0x7A442D, 0x985A3D, 0xB87854], fall(0.1), belly(0.2), sheen(0.5);
    /// as clean bone is that has never been in the ground
    VERTEBRA "vertebra" [0x8E8268, 0xA49879, 0xB9AE8E, 0xCBC2A4, 0xDAD3BA, 0xE8E3CF], grain(0.6), clump(1.6), fall(0.3), sheen(0.35);
}

pub const COAT: Coat = Coat { book: &[], marks: &[], laid: [0; 6], marked: [0; 6] };

pub fn their_own(_: &mut Dice) -> Look {
    Look { metal: GREAT_IRON, dark: PITCH, trim: GREAT_BRASS, wood: GREAT_HIDE, wrap: CORD, blade: GREAT_PIN, accent: VERTEBRA, glow: LAMP, bare: GREAT_ZINC, ..BARE }
}
