//! The great works. They have one way of finishing: black iron, steel pins, one thick leather, zinc rivets, and a brass collar where a limb ends. All the colours there are on it besides come from
//! whoever it was (`of.rs`), and where nobody knows who that was it is the bare iron.

use super::*;

mats! {
    /// as clean bone is that has never been in the ground
    VERTEBRA "vertebra" [0x8E8268, 0xA49879, 0xB9AE8E, 0xCBC2A4, 0xDAD3BA, 0xE8E3CF], grain(0.6), clump(1.6), fall(0.3), sheen(0.35);
}

pub const COAT: Coat = Coat { book: &[], marks: &[], laid: [0; 6], marked: [0; 6] };

pub fn their_own(_: &mut Dice) -> Look {
    Look { metal: IRON, dark: PITCH, trim: BRASS.belly(0.3).edge(0.4), wood: LEATHER.toned(0.74, 0.8), wrap: CORD, blade: STEEL, accent: VERTEBRA, glow: LAMP, bare: STEEL, ..BARE }
}
