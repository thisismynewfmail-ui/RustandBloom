//! Union Arms: what the police have, and what the war left over. What it paints with.

use super::*;

mats! {
    GUNMETAL "gunmetal" [0x1E1B19, 0x2C2825, 0x3A332F, 0x4B423C, 0x5C5048, 0x6C6056], fall(0.5), belly(1.3), fleck((0x3C3A36, 0.18));
    GAS_FLAME "blue flame" [0x415BB3, 0x4169DA, 0x457CEE, 0x5A93EE, 0x80A8DA, 0xA8B9C6], glow(0.9);
    /// six greys and browns off the two pictures of police guns
    SERVICE_IRON "service iron" [0x211D1C, 0x2E2925, 0x3B312C, 0x413C39, 0x544A44, 0x655950], fall(0.4), clump(1.8), belly(1.0), fleck((0x3C3A38, 0.2));
    SERVICE_PALE "worn bright" [0x302B26, 0x3D332D, 0x493C33, 0x554B45, 0x665A52, 0x776A60], fall(0.5), clump(2.0), belly(1.4), fleck((0x4A4846, 0.2));
    SERVICE_BLACK "stove black" [0x151513, 0x1F1C1C, 0x272423, 0x332E2D, 0x3E3936, 0x4E4744], fall(0.45), clump(1.8), fleck((0x232326, 0.2));
    SERVICE_WOOD "service walnut" [0x1E120D, 0x2D1512, 0x351E16, 0x3F261B, 0x4A2D24, 0x533728], fall(0.45), grain(1.5), clump(1.8), belly(1.2), sheen(0.15);
    SERVICE_EDGE "bayonet steel" [0x383431, 0x4B4540, 0x595553, 0x6C6765, 0x767371, 0x898684], fall(0.6), clump(2.6), belly(1.6), fleck((0x4A3F3A, 0.12)), sheen(0.6);
    SERVICE_BRASS "cartridge brass" [0x624D33, 0x785E3A, 0x8F7042, 0xA5834C, 0xB89860, 0xC6AE7F], fall(0.7), grain(0.8), sheen(0.6);
    /// zinc phosphate: grey with a breath of green in it, and as dull as Tuesday
    SERVICE_GREY "grey phosphate" [0x1D1F1C, 0x2A2C28, 0x383B36, 0x464A44, 0x555953, 0x656962], fall(0.45), clump(2.0), belly(0.9), fleck((0x3E3A34, 0.16)), sheen(0.22);
    SERVICE_OLIVE "olive paint" [0x22241B, 0x2E3225, 0x3C4130, 0x4A503B, 0x596047, 0x6A7056], fall(0.45), clump(2.0), grain(1.1), fleck((0x453E34, 0.12)), sheen(0.22);
    SERVICE_BLUE "riot blue" [0x13181F, 0x1C242D, 0x28323E, 0x34404F, 0x415060, 0x4E6070], fall(0.55), clump(2.0), grain(0.9), fleck((0x3C4044, 0.12)), sheen(0.22);
    SERVICE_WHITE "chipped whitewash" [0x797570, 0x888680, 0x999791, 0xAAA8A2, 0xBBBAB4, 0xCDCCC7], fall(0.5), clump(1.6), grain(1.2), fleck((0x4A423C, 0.17)), sheen(0.22);
    SERVICE_SAND "sand paint" [0x544839, 0x665743, 0x78664E, 0x89765B, 0x9A8869, 0xAA997B], fall(0.45), clump(2.0), grain(1.1), fleck((0x5A4C40, 0.12)), sheen(0.22);
    LOCKER_RUST "rust from a locker" [0x1E1713, 0x2C211B, 0x3C2D25, 0x4D3B30, 0x5E493C, 0x6F584A], grain(1.4), weave(Weave::Rot), fleck((0x613826, 0.2)), sheen(0.05);
    PARADE_NICKEL "parade nickel" [0x4E4E57, 0x696A71, 0x84878E, 0xA2A4AA, 0xC1C3C7, 0xE2E3E4], fall(0.8), grain(0.8), clump(2.6), belly(1.4), sheen(0.95);
}

// ------------------------------------------------------------- finishes

pub fn service_walnut(_: &mut Dice) -> Look {
    Look { metal: SERVICE_IRON, dark: SERVICE_BLACK, trim: SERVICE_PALE, wood: SERVICE_WOOD, wrap: SERVICE_WOOD.weave(Weave::Check).grain(0.8), blade: SERVICE_EDGE, accent: SERVICE_BRASS, glow: LAMP, ..BARE }
}
pub fn parkerised(d: &mut Dice) -> Look {
    Look { metal: SERVICE_GREY.toned(d.range(0.92, 1.1), 1.0), dark: PLASTIC, trim: SERVICE_PALE, wood: if d.chance(0.5) { PLASTIC.grain(0.7) } else { WALNUT.toned(0.85, 0.9) }, wrap: PLASTIC.weave(Weave::Check), blade: EDGE, accent: SERVICE_BRASS, glow: LAMP, ..BARE }
}
pub fn impounded(d: &mut Dice) -> Look {
    Look { metal: LOCKER_RUST.toned(d.range(0.85, 1.1), 1.0), dark: IRON.toned(0.8, 0.8), trim: SERVICE_PALE.stained(0x6A4028, 0.3), wood: DRIFT.toned(d.range(0.55, 0.75), 1.1), wrap: TAPE, blade: EDGE_RUST, accent: BRONZE.toned(0.8, 0.9), glow: LAMP, ..BARE }
}
pub fn black_polymer(d: &mut Dice) -> Look {
    Look { metal: GUNMETAL.toned(d.range(0.66, 0.8), 0.45), dark: PLASTIC, trim: STEEL.toned(0.75, 0.7), wood: PLASTIC.grain(0.6), wrap: RUBBER.weave(Weave::Check), blade: EDGE.toned(0.8, 0.7), accent: SERVICE_BRASS, glow: LAMP, ..BARE }
}
pub fn olive_drab(d: &mut Dice) -> Look {
    Look { metal: SERVICE_OLIVE.toned(d.range(0.9, 1.1), 1.0), dark: SERVICE_BLACK, trim: GUNMETAL, wood: WALNUT.toned(0.8, 1.0), wrap: CORD.toned(0.5, 0.8), blade: EDGE, accent: SERVICE_BRASS, glow: LAMP, ..BARE }
}
pub fn desert_issue(d: &mut Dice) -> Look {
    Look { metal: SERVICE_SAND.toned(d.range(0.92, 1.06), 1.0), dark: RUBBER.weave(Weave::Plain), trim: SERVICE_IRON, wood: SERVICE_SAND.toned(0.72, 1.0), wrap: RUBBER, blade: EDGE, accent: SERVICE_BRASS, glow: LAMP, ..BARE }
}
pub fn riot_blue(d: &mut Dice) -> Look {
    Look { metal: SERVICE_BLUE.toned(d.range(0.9, 1.1), 1.0), dark: PITCH, trim: WHITE.toned(0.82, 0.8), wood: PLASTIC, wrap: RUBBER.weave(Weave::Check), blade: STEEL, accent: GOLD.toned(1.0, 1.15), glow: GAS_FLAME, ..BARE }
}
pub fn winter_issue(d: &mut Dice) -> Look {
    Look { metal: SERVICE_WHITE.toned(d.range(0.92, 1.04), 0.9), dark: SERVICE_IRON.toned(0.8, 0.8), trim: STEEL, wood: SERVICE_WHITE.toned(0.74, 1.0), wrap: TAPE, blade: SILVER.toned(0.85, 0.8), accent: SERVICE_BRASS, glow: LAMP, ..BARE }
}
pub fn parade_nickel(_: &mut Dice) -> Look {
    Look { metal: PARADE_NICKEL, dark: PITCH, trim: GOLD.toned(0.9, 0.9), wood: REDWOOD.toned(1.15, 1.1), wrap: BONE, blade: SILVER, accent: GOLD, glow: LAMP, ..BARE }
}
pub fn presentation(d: &mut Dice) -> Look {
    Look { metal: SERVICE_BLUE.toned(0.72, 0.9).fleck((0xC89A48, 0.09)), dark: PITCH.toned(0.9, 0.6), trim: GOLD, wood: if d.chance(0.5) { REDWOOD.toned(1.3, 1.2).weave(Weave::Glass) } else { WALNUT.toned(1.25, 1.15).weave(Weave::Glass) }, wrap: RAY, blade: FOLDED, accent: GOLD, glow: LAMP, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
