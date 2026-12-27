//! The ones before: black stone, from before anybody. What it paints with.

use super::*;

mats! {
    ELDER_STONE "black stone" [0x141418, 0x1D1D21, 0x25252B, 0x313138, 0x3F3F4B, 0x4D4D5B], fall(0.35), grain(0.55), clump(3.2), edge(1.3), belly(0.7), fleck((0x2A2438, 0.10)), sheen(0.2);
    ELDER_GOLD "thin gold" [0x7B5A2B, 0x986F2B, 0xB38730, 0xCDA044, 0xE0BC62, 0xF1D892], fall(0.4), grain(0.6), sheen(0.75);
    ELDER_CHIP "where the stone was struck" [0x25252B, 0x32323C, 0x40404D, 0x50505A, 0x5F5F69, 0x6F6F79], fall(0.5), clump(1.6), grain(1.0), sheen(0.2);
    ELDER_BONE "bone gone brown" [0x514232, 0x63513B, 0x756045, 0x867052, 0x978161, 0xA69273], grain(1.0), clump(2.0), sheen(0.2);
    ELDER_BASALT "basalt" [0x1F1F21, 0x2D2D2F, 0x3B3B3E, 0x49494D, 0x59595D, 0x68686C], fall(0.4), grain(1.3), clump(1.4), sheen(0.2);
    ELDER_DULL "where the gold was" [0x261E16, 0x362B1E, 0x473927, 0x594731, 0x6A563D, 0x7A6648], fall(0.4), grain(1.1);
    ELDER_SERPENT "serpentine" [0x101F18, 0x182D22, 0x203D2E, 0x2A4D3A, 0x355D49, 0x466D57], fall(0.4), grain(1.2), clump(2.6), fleck((0x88904A, 0.18)), sheen(0.2);
    ELDER_ALABASTER "alabaster" [0xA79371, 0xB8A583, 0xC7B79B, 0xD7C9AF, 0xE6DCC6, 0xF4EFE0], fall(0.35), grain(0.7), clump(3.4), fleck((0xD0A070, 0.14)), sheen(0.2);
    ELDER_VEINED "veined obsidian" [0x16131D, 0x1E1A28, 0x262134, 0x342A51, 0x413079, 0x533B92], fall(0.2), weave(Weave::Vein), glow(0.12), sheen(0.2);
    ELDER_GRANITE "red granite" [0x452926, 0x5C332F, 0x704038, 0x824F46, 0x916156, 0x9C7468], fall(0.3), grain(1.7), clump(1.0), fleck((0x46464C, 0.24)), sheen(0.2);
    ELDER_IRON "star iron" [0x3A3E44, 0x484D56, 0x565C65, 0x666C75, 0x767D84, 0x878E93], fall(0.5), grain(1.0), weave(Weave::Grain);
    ELDER_LAPIS "lapis" [0x0C132C, 0x121D44, 0x1A2860, 0x23357B, 0x314689, 0x725600], fall(0.3), grain(1.3), clump(1.2), edge(0.2), belly(0.5), sheen(0.2);
}

// ------------------------------------------------------------- finishes

pub fn black_stone(d: &mut Dice) -> Look {
    let a = d.range(0.9, 1.2);
    Look { metal: ELDER_STONE.toned(a, 1.0), dark: ELDER_STONE.toned(0.7, 1.0), trim: ELDER_GOLD, wood: ELDER_STONE.toned(1.25 * a, 0.8), wrap: ELDER_BONE, blade: ELDER_CHIP, accent: ELDER_GOLD.toned(0.8, 0.9), glow: VIOLET, ..BARE }
}
pub fn basalt(d: &mut Dice) -> Look {
    let a = d.range(0.85, 1.12);
    Look { metal: ELDER_BASALT.toned(a, 1.0), dark: ELDER_BASALT.toned(0.6, 1.0), trim: ELDER_DULL, wood: ELDER_BASALT.toned(a * 0.82, 1.0), wrap: ELDER_BONE.toned(0.8, 0.8), blade: ELDER_BASALT.toned(1.3, 0.8), accent: ELDER_DULL, glow: VIOLET, ..BARE }
}
pub fn red_granite(d: &mut Dice) -> Look {
    let a = d.range(-8.0, 8.0);
    Look { metal: ELDER_GRANITE.turned(a), dark: ELDER_BASALT.toned(0.55, 1.0), trim: ELDER_GOLD, wood: ELDER_BASALT.toned(0.8, 1.0), wrap: ELDER_BONE, blade: ELDER_GRANITE.turned(a).toned(1.25, 0.7), accent: ELDER_GOLD, glow: VIOLET, ..BARE }
}
pub fn serpentine(d: &mut Dice) -> Look {
    let a = d.range(-14.0, 14.0);
    Look { metal: ELDER_SERPENT.turned(a), dark: ELDER_SERPENT.turned(a).toned(0.6, 0.9), trim: ELDER_GOLD, wood: ELDER_SERPENT.turned(a).toned(1.25, 0.9), wrap: ELDER_BONE, blade: ELDER_SERPENT.turned(a).toned(1.6, 0.6), accent: ELDER_GOLD, glow: VIOLET, ..BARE }
}
pub fn alabaster(d: &mut Dice) -> Look {
    let a = d.range(-8.0, 8.0);
    Look { metal: ELDER_ALABASTER.turned(a), dark: ELDER_STONE, trim: ELDER_GOLD.toned(0.9, 1.1), wood: ELDER_ALABASTER.turned(a).toned(0.84, 1.15), wrap: ELDER_STONE.toned(1.3, 1.0), blade: ELDER_ALABASTER.toned(1.04, 0.6), accent: ELDER_GOLD, glow: VIOLET, ..BARE }
}
pub fn veined(d: &mut Dice) -> Look {
    let a = d.range(-16.0, 20.0);
    Look { metal: ELDER_VEINED.turned(a), dark: ELDER_STONE.toned(0.8, 1.0), trim: ELDER_GOLD, wood: ELDER_STONE.toned(1.2, 1.2), wrap: ELDER_STONE.toned(1.5, 1.0), blade: ELDER_CHIP.stained(0x4A3A78, 0.3), accent: ELDER_GOLD, glow: VIOLET, ..BARE }
}
pub fn star_iron(d: &mut Dice) -> Look {
    let a = d.range(0.86, 1.06);
    Look { metal: ELDER_IRON.toned(a, 1.1), dark: ELDER_STONE, trim: ELDER_GOLD.toned(1.02, 0.7), wood: ELDER_IRON.toned(a * 0.66, 1.2), wrap: ELDER_BONE.toned(0.7, 0.6), blade: SILVER, accent: ELDER_GOLD, glow: VIOLET, ..BARE }
}
pub fn lapis_and_gold(d: &mut Dice) -> Look {
    let a = d.range(-8.0, 10.0);
    Look { metal: ELDER_LAPIS.turned(a), dark: ELDER_STONE, trim: ELDER_GOLD, wood: ELDER_LAPIS.turned(a).toned(0.7, 1.0), wrap: ELDER_ALABASTER.toned(0.8, 0.9), blade: ELDER_GOLD.toned(0.95, 0.9), accent: ELDER_ALABASTER, glow: VIOLET, ..BARE }
}
pub fn all_of_gold(d: &mut Dice) -> Look {
    let a = d.range(-4.0, 4.0);
    Look { metal: ELDER_GOLD.turned(a).grain(1.0), dark: ELDER_STONE, trim: ELDER_STONE.toned(1.1, 1.0), wood: ELDER_GOLD.turned(a).toned(0.66, 1.05), wrap: ELDER_STONE.toned(1.3, 1.0), blade: ELDER_GOLD.toned(1.05, 0.7), accent: ELDER_LAPIS, glow: VIOLET, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
