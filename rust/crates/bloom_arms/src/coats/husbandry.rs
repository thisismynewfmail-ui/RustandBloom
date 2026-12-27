//! The Husbandry: for handling stock. What it paints with.

use super::*;

mats! {
    FLESH "living flesh" [0x68272A, 0x822E32, 0x9A383C, 0xAE4848, 0xBB5E59, 0xC3776D], weave(Weave::Vein), glow(0.06), sheen(0.05);
    MARROW "marrow light" [0x842927, 0xA42728, 0xC2292C, 0xD83B34, 0xE15D4B, 0xD58772], glow(0.7), grain(0.8);
    HEAD_GREEN "farm bronze" [0x2F3535, 0x384545, 0x455555, 0x506565, 0x5B7777, 0x668989], fall(0.85), grain(1.0), clump(1.8), belly(1.1), fleck((0x646464, 0.05));
    HEAD_BLACK "farm black" [0x141514, 0x1C1E1E, 0x282828, 0x343434, 0x414141, 0x505050], fall(0.5), grain(0.8);
    HEAD_GREY "farm grey" [0x2F2F2F, 0x3D3D3D, 0x4C4C4C, 0x5C5C5C, 0x6B6B6B, 0x7B7B7B], fall(0.5), grain(0.9), fleck((0x5D4F46, 0.12));
    HEAD_LEATHER "old red leather" [0x26100A, 0x33180F, 0x402016, 0x4E281B, 0x5E3021, 0x703E2C], fall(0.7), clump(2.0), grain(1.0), sheen(0.15);
    HEAD_BRASS "farm brass" [0x5B391B, 0x704925, 0x895522, 0x9A6A26, 0xA4743D, 0xB7894C], grain(1.0), sheen(0.6);
    HEAD_EDGE "washed steel" [0x484A4A, 0x585D5D, 0x69706F, 0x7C8381, 0x909793, 0xA5ABA6], fall(0.6), clump(2.2), belly(1.4), fleck((0x7A4A40, 0.05)), sheen(0.6);
    HEAD_HIDE "tanned hide" [0x56473E, 0x67554B, 0x796457, 0x8C7465, 0x9E8474, 0xAD9684], grain(1.2), clump(2.0), sheen(0.15);
    HEAD_STUD "a stud that sees" [0x2A0707, 0x3B0A0A, 0x4B0B0B, 0x5C1515, 0x6E1A1A, 0x842621], glow(0.7);
    YARD_ENAMEL "chipped enamel" [0x958075, 0x9A958F, 0xA9A79F, 0xBBB9B1, 0xCDCBC3, 0xDFDDD7], fall(0.45), clump(2.2), fleck((0x8E4A26, 0.09)), sheen(0.22);
    YARD_YELLOW "yard yellow" [0x6C5127, 0x805F24, 0x927023, 0xA58025, 0xB69233, 0xC3A554], fall(0.6), clump(2.0), fleck((0x5A5048, 0.12)), sheen(0.22);
    YARD_SKIN "skin" [0x7E4C42, 0x935A4D, 0xA46B5A, 0xB27D6C, 0xBF9180, 0xC9A695], fall(0.6), grain(0.8), clump(2.4), fleck((0xB05048, 0.16)), sheen(0.05);
    YARD_BLUE "show blue" [0x101D39, 0x192A4E, 0x213865, 0x29467D, 0x37568E, 0x4D6795], fall(0.6), grain(0.6), sheen(0.22);
}

// ------------------------------------------------------------- finishes

pub fn green_bronze(_: &mut Dice) -> Look {
    Look { metal: HEAD_GREEN, dark: HEAD_BLACK, trim: HEAD_GREY, wood: HEAD_LEATHER, wrap: HEAD_LEATHER, blade: HEAD_EDGE, accent: BONE, glow: MARROW, ..BARE }
}
pub fn rusted_yard(d: &mut Dice) -> Look {
    let a = d.range(-6.0, 6.0);
    Look { metal: RUST.turned(a).toned(0.8, 0.8), dark: IRON, trim: IRON.toned(1.35, 1.0), wood: LEATHER.toned(0.72, 0.8), wrap: LEATHER.toned(0.6, 0.7), blade: EDGE_RUST, accent: BONE.toned(0.8, 0.8), glow: MARROW, ..BARE }
}
pub fn chipped_enamel(d: &mut Dice) -> Look {
    let a = d.range(0.86, 1.02);
    Look { metal: YARD_ENAMEL.toned(a, 1.0), dark: HEAD_BLACK, trim: STEEL, wood: HEAD_LEATHER.turned(-8.0).toned(1.15, 1.25), wrap: RUBBER, blade: HEAD_EDGE, accent: BONE, glow: MARROW, ..BARE }
}
pub fn yard_yellow(d: &mut Dice) -> Look {
    let a = d.range(-7.0, 5.0);
    Look { metal: YARD_YELLOW.turned(a), dark: HEAD_BLACK, trim: HEAD_GREY, wood: RUBBER.toned(1.1, 1.0), wrap: RUBBER, blade: HEAD_EDGE, accent: BONE, glow: MARROW, ..BARE }
}
pub fn raw_hide(d: &mut Dice) -> Look {
    let a = d.range(0.85, 1.1);
    Look { metal: HEAD_HIDE.toned(a, 1.1), dark: HEAD_LEATHER.toned(0.7, 1.0), trim: HEAD_BRASS, wood: LEATHER, wrap: HEAD_LEATHER, blade: HEAD_EDGE, accent: BONE, glow: MARROW, ..BARE }
}
pub fn living(d: &mut Dice) -> Look {
    let a = d.range(-6.0, 6.0);
    Look { metal: YARD_SKIN.turned(a), dark: FLESH.toned(0.5, 0.8).glow(0.0), trim: BONE.toned(0.85, 0.9), wood: FLESH, wrap: YARD_SKIN.turned(a).toned(0.8, 1.1), blade: BONE.toned(1.02, 0.8), accent: BONE, glow: MARROW, ..BARE }
}
pub fn dairy_copper(d: &mut Dice) -> Look {
    let a = d.range(-5.0, 5.0);
    Look { metal: COPPER.turned(a).toned(0.86, 0.9), dark: HEAD_BLACK, trim: SILVER.toned(0.72, 1.0), wood: YARD_ENAMEL, wrap: HEAD_LEATHER, blade: HEAD_EDGE, accent: YARD_ENAMEL, glow: MARROW, ..BARE }
}
pub fn best_in_show(_: &mut Dice) -> Look {
    Look { metal: YARD_BLUE, dark: HEAD_BLACK, trim: GOLD, wood: LACQUER.toned(0.8, 1.0), wrap: LACQUER.toned(0.6, 1.0), blade: SILVER, accent: GOLD, glow: MARROW, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
