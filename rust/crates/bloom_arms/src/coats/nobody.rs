//! Nobody in particular: whatever was lying about. What it paints with.

use super::*;

mats! {
    /// the dark red of the bands on `concept_spear_scrap_00`
    OXIDE "red lead" [0x2C1610, 0x3A1E16, 0x4A281D, 0x5B3224, 0x6E3E2D, 0x824C36], grain(0.6), sheen(0.22);
    /// what is stamped and hung in the ear of a cow
    TAG "yellow tag" [0x927837, 0xA78832, 0xBC9930, 0xCEAB36, 0xDCBF50, 0xE4D384], grain(0.5), fall(0.2), sheen(0.22);
    /// whitewash that has had enough
    FLAKING "flaking paint" [0x9E9484, 0xAFA695, 0xBEB8AB, 0xCFCABF, 0xE0DCD3, 0xEFEDE7], grain(1.1), clump(2.0), fall(0.35), fleck((0x7C6A50, 0.24)), sheen(0.05);
    DUCT_TAPE "silver tape" [0x656A6F, 0x757A80, 0x858B90, 0x969CA1, 0xA8ADB1, 0xBCBEC0], grain(0.6), weave(Weave::Wrap), sheen(0.05);
    CHARRED "charred wood" [0x171413, 0x221F1D, 0x302A28, 0x403833, 0x4F4641, 0x5F564E], weave(Weave::Grain), fleck((0x5A2A18, 0.12)), sheen(0.05);
    /// what does not come out in cold water: the two darkest steps are not the wood's own
    BLOODY_WOOD "bloodied wood" [0x693230, 0x8A342E, 0x6C6255, 0x7C7262, 0x8C8373, 0x9C9486], fall(0.5), grain(1.0), weave(Weave::Camo), sheen(0.05);
    BLOODY_RAG "bloodied rag" [0xA25D56, 0xCA5D52, 0x9F9380, 0xAFA492, 0xBFB6A6, 0xCFC8BB], fall(0.5), grain(1.0), weave(Weave::Camo), sheen(0.05);
    BLOODY_EDGE "bloodied edge" [0x4E1E1C, 0x6D1E1A, 0x62443E, 0x645A54, 0x736A64, 0x827B75], fall(0.3);
}

// ------------------------------------------------------------- finishes

pub fn as_found(d: &mut Dice) -> Look {
    Look { metal: RUST.toned(d.range(0.85, 1.1), 1.0), dark: IRON, trim: RUST.toned(0.8, 0.8), wood: DRIFT.toned(d.range(0.85, 1.05), d.range(0.8, 1.6)), wrap: CORD.toned(0.9, 0.8), blade: EDGE_RUST, accent: TAPE, glow: LAMP, ..BARE }
}
pub fn painted_fence(d: &mut Dice) -> Look {
    Look { metal: RUST, dark: IRON, trim: STEEL.toned(0.8, 1.0), wood: [FLAKING, FLAKING.stained(0x3E6B4A, 0.62), FLAKING.stained(0x7E2A22, 0.70), FLAKING.stained(0x3F6480, 0.60)][d.below(4)], wrap: CORD, blade: EDGE_RUST, accent: FLAKING, glow: LAMP, ..BARE }
}
pub fn driftwood(d: &mut Dice) -> Look {
    Look { metal: VERDIGRIS.toned(0.8, d.range(0.5, 1.0)), dark: IRON, trim: BONE.toned(0.85, 0.8), wood: DRIFT.toned(d.range(1.15, 1.3), 0.5), wrap: CORD.toned(0.75, 0.7), blade: EDGE_RUST.toned(0.95, 0.7), accent: BONE, glow: LAMP, ..BARE }
}
pub fn wrapped_in_tape(d: &mut Dice) -> Look {
    Look { metal: STEEL, dark: IRON, trim: TAPE, wood: if d.chance(0.5) { ASH.toned(0.78, 0.8) } else { TAPE }, wrap: DUCT_TAPE, blade: EDGE, accent: [TAPE, LACQUER.toned(0.8, 0.9), TAG][d.below(3)].weave(Weave::Wrap), glow: LAMP, ..BARE }
}
pub fn bloodied(d: &mut Dice) -> Look {
    Look { metal: RUST.toned(d.range(0.6, 0.8), 1.0), dark: IRON, trim: STEEL.toned(0.7, 1.0), wood: BLOODY_WOOD.toned(d.range(0.85, 1.1), 1.0), wrap: BLOODY_RAG, blade: BLOODY_EDGE, accent: BLOODY_RAG.toned(0.8, 1.0), glow: LAMP, ..BARE }
}
pub fn kitchen_drawer(d: &mut Dice) -> Look {
    Look { metal: STEEL, dark: PLASTIC, trim: STEEL.toned(1.15, 0.8), wood: ASH.toned(d.range(0.8, 1.0), 1.0), wrap: [PLASTIC, LACQUER.toned(0.8, 0.8).weave(Weave::Plain), ASH.toned(0.7, 1.1)][d.below(3)], blade: EDGE, accent: LACQUER, glow: LAMP, ..BARE }
}
pub fn scorched(d: &mut Dice) -> Look {
    Look { metal: STEEL.toned(0.62, 1.4), dark: PITCH, trim: STEEL.toned(0.7, 1.2), wood: CHARRED.toned(d.range(0.9, 1.15), 1.0), wrap: LEATHER.toned(0.5, 0.7), blade: EDGE_DARK, accent: OXIDE, glow: LAVA, ..BARE }
}
pub fn whittled(d: &mut Dice) -> Look {
    Look { metal: STEEL.toned(1.05, 1.0), dark: IRON, trim: BRASS, wood: WALNUT.toned(d.range(1.0, 1.3), 1.1).edge(1.2), wrap: LEATHER.toned(0.85, 0.9), blade: EDGE, accent: BONE, glow: LAMP, ..BARE }
}
pub fn painted_by_hand(d: &mut Dice) -> Look {
    let sky = SLATE.stained([0x1E4E8C, 0x1F6A54, 0x7A2E5A][d.below(3)], 0.72).grain(0.6);
    Look { metal: SILVER.toned(0.85, 1.0), dark: PITCH, trim: GOLD, wood: sky, wrap: LACQUER.toned(0.9, 0.9).weave(Weave::Wrap), blade: SILVER, accent: TAG, glow: LAMP, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
