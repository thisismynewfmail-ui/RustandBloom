//! Nobody in particular: whatever was lying about. What it paints with.
//!
//! One should see at once what it was: a pale off a white fence, a road cone, the tenth pin, a bit of the piano. So these are
//! the colours of real things that stood about in kitchens, sheds and side streets, one of them to a weapon, with one other
//! that goes with it, and a repair. Only `concept_spear_scrap_00` says anything about how such a thing is painted: flat, in few
//! colours, and dark red where a band sits.

use super::*;
use crate::paint::Facing;

mats! {
    /// the dark red that comes off old bands and bedsteads
    OXIDE "red lead" [0x2C1610, 0x3A1E16, 0x4A281D, 0x5B3224, 0x6E3E2D, 0x824C36], grain(0.5), sheen(0.22);
    /// what is stamped and hung in the ear of a cow
    TAG "yellow tag" [0x927837, 0xA78832, 0xBC9930, 0xCEAB36, 0xDCBF50, 0xE4D384], grain(0.5), fall(0.2), sheen(0.22);
    /// whitewash that has had enough: the wood looks through in whole patches
    FLAKING "flaking paint" [0x9E9484, 0xAFA695, 0xBEB8AB, 0xCFCABF, 0xE0DCD3, 0xEFEDE7], grain(0.7), clump(2.0), fall(0.35), fleck((0xB79E78, 0.18)), sheen(0.05);
    // ---- wood, by where it was
    /// pine off a pallet, planed by nobody
    ODD_PALLET "pallet pine" [0x93673E, 0xA07446, 0xAD824F, 0xB8925C, 0xC0A16E, 0xC9B181], weave(Weave::Grain), grain(0.7), sheen(0.15), fleck((0xC08648, 0.14));
    /// thirty winters in a fence
    ODD_WEATHERED "weathered board" [0x67605B, 0x736C66, 0x807970, 0x8C867C, 0x979387, 0xA3A094], weave(Weave::Grain), grain(0.7), sheen(0.15), fleck((0x7D8480, 0.16));
    /// what keeps posts from rotting, and hands from holding them
    ODD_CREOSOTE "creosoted post" [0x2D1912, 0x3A2218, 0x462B1D, 0x523523, 0x5D402A, 0x694C32], weave(Weave::Grain), grain(0.7), sheen(0.15), fleck((0x5A2A18, 0.18));
    /// fresh from under the knife
    ODD_PEELED "peeled wood" [0xBA9B79, 0xC2A885, 0xCBB592, 0xD3C1A0, 0xDBCEB1, 0xE3DBC1], weave(Weave::Grain), grain(0.7), sheen(0.15), fall(0.3);
    /// the sea has had it, and has given it back
    ODD_SEA_BLEACHED "sea-bleached wood" [0xA39B96, 0xAFA7A0, 0xBAB3AA, 0xC5C0B6, 0xD0CDC2, 0xDBD9CF], weave(Weave::Grain), grain(0.7), sheen(0.15), fall(0.3), fleck((0xB5C2BE, 0.14));
    /// chairs, and what is in a kitchen drawer
    ODD_BEECH "kitchen beech" [0x955735, 0xA36339, 0xB16F3C, 0xBD7E44, 0xC78D51, 0xD09C5F], weave(Weave::Grain), grain(0.7), sheen(0.15), fleck((0xBC6A3A, 0.14));
    /// a banister that four generations have gone down on
    ODD_HONEY "banister" [0x744129, 0x834C2B, 0x92582D, 0x9F6630, 0xAB7437, 0xB6833F], weave(Weave::Grain), grain(0.7), fall(0.55), fleck((0x8A4A28, 0.16)), sheen(0.3);
    CHARRED "charred wood" [0x0F0F13, 0x15191C, 0x1D2323, 0x282D29, 0x363630, 0x443F3B], weave(Weave::Grain), grain(0.7), sheen(0.15), fleck((0x1F2A33, 0.14));
    /// willow, oiled every spring
    ODD_WILLOW "willow" [0xB49268, 0xBC9E73, 0xC5AA7E, 0xCDB78C, 0xD4C49D, 0xDCD1AE], weave(Weave::Grain), grain(0.5), fall(0.35), sheen(0.2);
    // ---- paint out of tins that somebody had left over
    ODD_PICKET "picket white" [0xB7BCC5, 0xBEC7CC, 0xC8D2D2, 0xD4DBD7, 0xE1E4DE, 0xEEEDE7], grain(0.4), belly(1.1), edge(0.4), sheen(0.25), fall(0.32);
    ODD_BARN_RED "barn red" [0x5F1117, 0x701A1C, 0x822320, 0x923026, 0x9F3F2F, 0xAD4E38], grain(0.4), fall(0.42), belly(1.1), edge(0.4), sheen(0.25), fleck((0x8A3A1E, 0.10));
    ODD_GARDEN_GREEN "shed green" [0x0B4834, 0x19543A, 0x26603F, 0x366B45, 0x48764C, 0x598154], grain(0.4), fall(0.42), belly(1.1), edge(0.4), sheen(0.25);
    ODD_SEASIDE_BLUE "beach hut blue" [0x3A628B, 0x3F6F99, 0x447DA8, 0x4D8BB3, 0x5C98BB, 0x6CA6C4], grain(0.4), fall(0.42), belly(1.1), edge(0.4), sheen(0.25);
    ODD_BUS_YELLOW "school bus yellow" [0xCC8526, 0xD9921C, 0xE49F0B, 0xECAF19, 0xF1BF36, 0xF6CF4D], grain(0.4), belly(1.1), edge(0.4), sheen(0.25), fall(0.36);
    ODD_CONE_ORANGE "road cone" [0xC73F15, 0xD74D0D, 0xE65C00, 0xF16E0B, 0xF98229, 0xFF963F], grain(0.4), belly(1.1), edge(0.4), sheen(0.25), fall(0.36);
    ODD_FIRE_RED "fire bucket red" [0x850012, 0x980916, 0xAB191A, 0xBC2C23, 0xCA4130, 0xD7543D], grain(0.4), fall(0.42), belly(1.1), edge(0.4), sheen(0.45);
    ODD_ENAMEL_BLUE "enamel blue" [0x102B60, 0x143872, 0x174584, 0x1E5393, 0x29629E, 0x3571AA], grain(0.4), fall(0.42), belly(1.1), edge(0.4), sheen(0.45);
    ODD_TURQUOISE "swimming bath" [0x177A83, 0x1F888F, 0x27979A, 0x3AA5A5, 0x53B2AE, 0x69C0B8], grain(0.4), fall(0.42), belly(1.1), edge(0.4), sheen(0.25);
    ODD_ROSE_PINK "sugar pink" [0xA74D61, 0xB75A6A, 0xC86672, 0xD5757C, 0xE08688, 0xEA9794], grain(0.4), fall(0.42), belly(1.1), edge(0.4), sheen(0.25);
    ODD_LEAF "leaf green" [0x1E582F, 0x2E6434, 0x3E7139, 0x507D3F, 0x628949, 0x759553], grain(0.4), fall(0.42), belly(1.1), edge(0.4), sheen(0.25);
    /// the wallpaper in a room where nobody was let sit
    ODD_WALLPAPER_GREEN "front room wallpaper" [0x95AB9E, 0xA0B5A7, 0xAABFB1, 0xB5C9BA, 0xC1D2C5, 0xCDDCCF], grain(0.4), fall(0.25), sheen(0.1);
    /// twelve coats, and one more every winter
    ODD_ALLEY_WHITE "alley white" [0xBABBC4, 0xC1C8CE, 0xCBD4D6, 0xD7DFDD, 0xE5EAE5, 0xF3F4EF], grain(0.3), fall(0.42), edge(0.6), sheen(0.5);
    ODD_CAROUSEL_CREAM "fairground cream" [0xCDB38C, 0xD4BE98, 0xDCCAA5, 0xE3D5B2, 0xEBE0C1, 0xF2EBD1], grain(0.4), fall(0.42), belly(1.1), edge(0.4), sheen(0.45);
    ODD_FAIRGROUND_GOLD "fairground gold" [0x9B6335, 0xAF7437, 0xC38738, 0xD29D46, 0xDDB460, 0xE8CB7B], grain(0.6), fall(0.6), belly(1.1), sheen(0.75);
    ODD_PIANO_BLACK "piano black" [0x131315, 0x1D1C20, 0x27262B, 0x313036, 0x3B3B42, 0x45464D], grain(0.25), fall(0.6), belly(1.3), edge(0.9), sheen(0.55);
    ODD_IVORY "piano ivory" [0xC5B59B, 0xCDC0A7, 0xD6CBB2, 0xDED6BF, 0xE6E1CD, 0xEFECDB], grain(0.3), fall(0.3), sheen(0.4);
    /// paper, for whoever has crayons
    ODD_SCHOOL_PAPER "sugar paper" [0xC8BEAA, 0xD0C8B5, 0xD9D2C0, 0xE1DCCC, 0xEAE7D8, 0xF2F1E5], grain(0.3), fall(0.25), sheen(0.05);
    ODD_SLATE_BOARD "school slate" [0x141F24, 0x1C292E, 0x253338, 0x2E3D42, 0x38484C, 0x425356], grain(0.5), fall(0.4), fleck((0x3A4A3E, 0.12)), sheen(0.2);
    ODD_CUE_MAPLE "cue maple" [0xAE8051, 0xB98E5C, 0xC49D67, 0xCEAB76, 0xD6BB89, 0xDFCA9C], weave(Weave::Grain), grain(0.4), fall(0.5), edge(0.6), sheen(0.45);
    ODD_CUE_EBONY "cue ebony" [0x1A0E0C, 0x241815, 0x30221E, 0x3B2D28, 0x463932, 0x52443D], grain(0.4), fall(0.5), edge(0.7), sheen(0.45);
    // ---- cloth, string and tape
    /// a jersey with somebody still nearly in it
    ODD_WOOL_RED "jersey red" [0x6F0C1F, 0x801825, 0x91232B, 0xA13132, 0xAE413C, 0xBC5146], grain(0.3), fall(0.35), sheen(0.05);
    ODD_WOOL_GREEN "blanket green" [0x153A2B, 0x1F4533, 0x2B513B, 0x385D43, 0x46684C, 0x547455], grain(0.3), fall(0.35), sheen(0.05);
    ODD_OATMEAL "undyed wool" [0xB29E87, 0xBCAA93, 0xC5B69F, 0xCEC2AC, 0xD7CEBA, 0xE1DAC9], grain(0.3), fall(0.35), sheen(0.05);
    ODD_DENIM "old jeans" [0x233056, 0x2B3D65, 0x324974, 0x3B5680, 0x46648A, 0x537194], weave(Weave::Brush), grain(0.4), fall(0.35), sheen(0.05);
    ODD_ORANGE_THREAD "orange thread" [0xB45E27, 0xC26B26, 0xD07925, 0xDB892E, 0xE49A40, 0xECAA51], grain(0.3), fall(0.3), sheen(0.1);
    ODD_TWINE "parcel string" [0x88674A, 0x957350, 0xA17F57, 0xAC8C60, 0xB69A6C, 0xC0A878], weave(Weave::Ribs), grain(0.4), fall(0.4), sheen(0.05);
    ODD_GREEN_TWINE "garden twine" [0x2A583C, 0x376441, 0x456F46, 0x557A4C, 0x658554, 0x76905C], weave(Weave::Ribs), grain(0.4), fall(0.4), sheen(0.05);
    /// off a boat, or off a lorry
    ODD_BLUE_ROPE "blue rope" [0x286099, 0x286EA9, 0x277DB9, 0x2E8CC5, 0x409BCD, 0x51AAD4], weave(Weave::Ribs), grain(0.4), fall(0.4), sheen(0.05);
    ODD_DISHCLOTH "tea towel" [0x949BA1, 0x9DA8AB, 0xA7B5B3, 0xB6C0B9, 0xC8CBC1, 0xD9D6CC], grain(0.4), fall(0.35), sheen(0.05);
    ODD_OLD_RAG "old sheet" [0x95867A, 0xA09183, 0xAA9D8D, 0xB4A898, 0xBEB4A4, 0xC7C0B0], grain(0.4), fall(0.35), sheen(0.05);
    ODD_SACKING "sacking" [0x554438, 0x604F41, 0x6C5A49, 0x776652, 0x82725C, 0x8C7E67], grain(0.4), fall(0.35), sheen(0.05), weave(Weave::Pebble);
    /// what everything is mended with; it was meant for ducts
    DUCT_TAPE "silver tape" [0x7D8085, 0x878B90, 0x91979A, 0x9CA2A4, 0xA7ADAE, 0xB3B8B9], grain(0.3), fall(0.35), sheen(0.15);
    ODD_BLACK_TAPE "hockey tape" [0x151311, 0x1E1B19, 0x282522, 0x312E2C, 0x3B3836, 0x454240], grain(0.3), fall(0.35), sheen(0.15);
    ODD_RED_TAPE "red tape" [0x810817, 0x91181D, 0xA22424, 0xB0342D, 0xBC4539, 0xC85546], grain(0.3), fall(0.35), sheen(0.15);
    ODD_DRIED_BLOOD "what does not come out" [0x300007, 0x3F030B, 0x4F0910, 0x5E1316, 0x6D1F1C, 0x7B2A23], grain(0.6), fall(0.4), sheen(0.2);
    // ---- metal, by where it was
    ODD_YARD_RUST "yard rust" [0x572319, 0x682C1B, 0x78371B, 0x87431C, 0x945121, 0xA15F27], grain(0.9), fall(0.4), clump(2.0), fleck((0x96481A, 0.16)), sheen(0.05);
    ODD_POT_BLACK "pot black" [0x140F0E, 0x1D1816, 0x27221F, 0x312B28, 0x3B3631, 0x45403A], grain(0.7), fall(0.5), fleck((0x3A2C22, 0.12));
    ODD_DUSTBIN "dustbin zinc" [0x676D71, 0x737A7D, 0x7F878A, 0x8D9496, 0x9AA2A3, 0xA8AFB0], grain(0.8), fall(0.45), clump(2.2), fleck((0x7C8C94, 0.18)), sheen(0.5);
    ODD_CUTLERY "cutlery" [0x70757C, 0x80868B, 0x90979B, 0xA2A8AB, 0xB4BABB, 0xC6CCCC], grain(0.4), fall(0.6), belly(1.5), edge(0.6), sheen(0.75);
    /// steel that has been in a bonfire: straw, purple, blue
    ODD_BLUED_BY_FIRE "bonfire steel" [0x302445, 0x383353, 0x404362, 0x495370, 0x526380, 0x5B748E], grain(0.7), fall(0.6), clump(2.4), fleck((0x7A5236, 0.20)), sheen(0.5);
    // ---- and what is neither
    ODD_BRICK "half a brick" [0x6A372D, 0x794133, 0x874B38, 0x94563E, 0xA06347, 0xAC6F4F], grain(0.8), fall(0.35), fleck((0xA8694C, 0.16)), sheen(0.05);
    ODD_CONCRETE "concrete" [0x686A6E, 0x727678, 0x7C8281, 0x888D8A, 0x969893, 0xA5A39E], grain(0.8), fall(0.35), clump(2.0), sheen(0.05);
    ODD_FIELDSTONE "field stone" [0x3D4246, 0x464E50, 0x515A58, 0x5F6560, 0x6F7069, 0x807B74], grain(0.8), fall(0.5), weave(Weave::Stone), sheen(0.1);
    ODD_TENNIS "tennis ball" [0xAAA60B, 0xB3B314, 0xBDC11C, 0xC6CE36, 0xCEDB54, 0xD7E86C], grain(0.4), fall(0.4), sheen(0.05);
    ODD_BOTTLE_GREEN "bottle green" [0x003720, 0x034829, 0x115932, 0x276A3D, 0x3F7A4B, 0x558B59], grain(0.3), fall(0.5), belly(1.2), edge(0.6), sheen(0.75);
    ODD_BOTTLE_BROWN "beer brown" [0x4A1E07, 0x5D2C09, 0x713A09, 0x834B0E, 0x935D19, 0xA47024], grain(0.3), fall(0.5), belly(1.2), edge(0.6), sheen(0.75);
    ODD_BOTTLE_CLEAR "milk bottle" [0x738687, 0x839696, 0x93A7A6, 0xA5B8B6, 0xB8C9C6, 0xCBD9D6], grain(0.3), fall(0.5), belly(1.2), edge(0.6), sheen(0.75);
    /// it says on it not to be taken
    ODD_BOTTLE_BLUE "poison blue" [0x11205C, 0x153072, 0x174287, 0x1D5499, 0x2B67A6, 0x3B7AB3], grain(0.3), fall(0.5), belly(1.2), edge(0.6), sheen(0.75);
    /// what is still in it when the flames have gone
    ODD_EMBERS "embers" [0x8E2410, 0xB23A12, 0xD05518, 0xE87326, 0xF69440, 0xFFB968], fall(0.3), grain(0.7), glow(0.6);
    /// little bulbs on a green wire
    ODD_BULB_WARM "a warm bulb" [0xD08A2C, 0xE09C34, 0xEDB043, 0xF6C45C, 0xFBD67E, 0xFEE8A8], fall(0.2), grain(0.2), glow(0.8);
    ODD_BULB_RED "a red bulb" [0xA01E22, 0xB82A2C, 0xCE3A36, 0xE04E44, 0xEC665A, 0xF58274], fall(0.2), grain(0.2), glow(0.7);
}

// ------------------------------------------------------------- drawings of one's own

/// The flank of a thing as one sees it: a square bar on its corner has two faces to each side, and whatever is drawn on it
/// goes over the arris between them. Which row this is, and how many there are.
fn flank(q: &Spot) -> Option<(i32, i32)> {
    match q.way {
        Facing::Upper => Some((q.v, q.h * 2)),
        Facing::Lower => Some((q.v + q.h, q.h * 2)),
        Facing::Side => Some((q.v, q.h)),
        _ => None,
    }
}
/// A face that is much higher than it is long: the handle of a bow. What goes along everything else goes up and down there.
fn stands(q: &Spot) -> bool {
    q.h > 4 && q.h * 2 > q.w * 3
}
/// A limb of a bow. Nothing else is so far above the hand, or below it. It is painted along, from the hand to the tip.
fn limb(q: &Spot) -> bool {
    q.t.abs() > 7 && !stands(q)
}
/// Where on a flank, as one draws on it: how far along, and how long that is; how far across, and how high.
fn field(q: &Spot) -> Option<[i32; 4]> {
    if stands(q) { return Some([q.v, q.h, q.u, q.w]) }
    if limb(q) { return Some([q.u, q.w, q.v, q.h]) }
    flank(q).map(|(y, high)| [q.u, q.w, y, high])
}
/// Squares along the whole thing, whichever way it is long.
fn run(q: &Spot) -> i32 {
    if stands(q) { q.t } else { q.s }
}
/// The same, and turning as it goes. (On what is thin it goes straight round, or one would see splinters.)
fn turn(q: &Spot) -> i32 {
    if stands(q) || limb(q) { run(q) } else { q.s + round(q) }
}
/// Squares from the place that is `at` of the way on. On a bow that is a place on each limb, as far from the hand above as below.
fn from(q: &Spot, at: f32) -> i32 {
    if stands(q) || limb(q) { out(q) - 9 - (at * 12.0) as i32 } else { ((q.along - at) * q.s.max(1) as f32 / q.along.max(0.02)).floor() as i32 }
}
/// How far from the hand that is.
fn out(q: &Spot) -> i32 {
    if stands(q) { q.t.max(-1 - q.t) } else { q.t.abs() + q.v + q.u }
}
/// How far round it, so that what winds goes on winding: over the ridge of a bar, and down the other side.
fn round(q: &Spot) -> i32 {
    match (q.way, q.side < 0) {
        (Facing::Upper, false) => q.v,
        (Facing::Upper, true) => -1 - q.v,
        (Facing::Lower, false) => q.v + q.h,
        (Facing::Lower, true) => -1 - q.v - q.h,
        _ => -q.t,
    }
}
fn letter(rows: &[&str], x: i32, y: i32) -> Ink {
    match rows.get(y as usize).and_then(|r| r.as_bytes().get(x as usize)) {
        Some(b'1') => skin::ONE,
        Some(b'2') => skin::TWO,
        Some(b'3') => Ink(1, 1),
        Some(b'4') => Ink(2, 1),
        Some(b'5') => Ink(1, 3),
        Some(b'6') => Ink(1, -2),
        Some(b'+') => Ink(0, 2),
        Some(b'-') => Ink(0, -2),
        _ => skin::LEAVE,
    }
}
/// A row of one drawing along every flank, as many as go on it whole. Every drawing is in `rows` in several sizes, the highest
/// first and an empty row between them; what is put on is the highest there is room for.
fn row(k: &Skin, q: &Spot) -> Ink {
    let Some([u, long, y, high]) = field(q) else { return skin::LEAVE };
    let Some(rows) = k.rows.split(|r| r.is_empty()).find(|r| (r.len() as i32) < high) else { return skin::LEAVE };
    let (w, h) = (rows.iter().map(|r| r.len()).max().unwrap_or(1) as i32, rows.len() as i32);
    let step = w + k.gap as i32;
    let n = (long + k.gap as i32 - 1) / step.max(1);
    let x = u - (long - (n * step - k.gap as i32) + 1) / 2;
    let y = y - (high - h) / 2;
    if n < 1 || x < 0 || x >= n * step - k.gap as i32 || y < 0 || x % step >= w { skin::LEAVE } else { letter(rows, x % step, y) }
}
/// The same, but every drawing is another one, `size` rows high each. There are twice as many of them as there are colours in
/// one skin: `at` nought draws the even ones, 1 the odd ones, so that two of these together have four colours.
fn doodles(k: &Skin, q: &Spot) -> Ink {
    let Some([u, long, y, high]) = field(q) else { return skin::LEAVE };
    let (w, h) = (k.rows[0].len() as i32, k.size as i32);
    let step = w + 1;
    let n = long / step;
    let x = u - (long - n * step + 1) / 2;
    let y = y - (high - h) / 2;
    if n < 1 || x < 0 || x >= n * step || x % step >= w || high < h {
        return skin::LEAVE;
    }
    // (counted along the whole weapon, and by a number that both skins know)
    let at = (run(q) - x % step).div_euclid(step);
    if (at + k.lean as i32).rem_euclid(2) != k.at as i32 || y < 0 || y >= h {
        return skin::LEAVE;
    }
    let all = k.rows.len() as i32 / h;
    letter(&k.rows[((at / 2 + k.gap as i32).rem_euclid(all) * h) as usize..], x % step, y)
}
/// Rings of the first colour that begin at these shares of the way, each `size` squares wide; the second colour lines them.
fn rings(k: &Skin, q: &Spot) -> Ink {
    let two = k.gap;
    let n = from(q, k.at);
    let w = k.size as i32;
    let on = |n: i32| if (0..w).contains(&n) { skin::ONE } else if k.lean != 0.0 && (n == -1 || n == w) { skin::TWO } else { skin::LEAVE };
    if two > 0.0 && n >= w + two as i32 - 1 { on(n - w - two as i32) } else { on(n) }
}
/// A pole outside a barber's: red, nothing, blue, nothing, and round again.
fn pole(k: &Skin, q: &Spot) -> Ink {
    let (a, b) = (k.size as i32, k.gap as i32);
    let x = turn(q).rem_euclid((a + b) * 2);
    if x < a { skin::ONE } else if (a + b..a * 2 + b).contains(&x) { skin::TWO } else { skin::LEAVE }
}
/// Tape: every turn of it as slant as the last, and where one ends its edge is in shadow.
fn taped(k: &Skin, q: &Spot) -> Ink {
    let x = turn(q).rem_euclid((k.size + k.gap) as i32);
    if x >= k.size as i32 { skin::LEAVE } else { Ink(1, if x == 0 { -1 } else { 0 }) }
}
/// Canvas in stripes: a broad one, a gap, a narrow one, a gap.
fn canvas(k: &Skin, q: &Spot) -> Ink {
    let (a, b) = (k.size as i32, k.gap as i32);
    let x = (run(q) + (k.at * 16.0) as i32).rem_euclid(a + b * 2 + 1);
    if x < a { skin::ONE } else if x == a + b { skin::TWO } else { skin::LEAVE }
}
/// Lino, and a rug: as everybody lays them, but along the limbs of a bow as well as along a board.
fn lino(k: &Skin, q: &Spot) -> Ink {
    if stands(q) { skin::one((q.t.div_euclid(2) + q.u.div_euclid(2)) & 1 == 0) } else { skin::chequers(k, q) }
}
fn rug(k: &Skin, q: &Spot) -> Ink {
    if !stands(q) { return skin::tartan(k, q) }
    match q.t.rem_euclid(8) { 0..=2 => skin::ONE, 5 => skin::TWO, _ => skin::LEAVE }
}
/// What grandmothers do of an evening: a line, a row of crosses, a line, some of it plain, and so on until the sleeve is done.
fn jersey(_: &Skin, q: &Spot) -> Ink {
    let (odd, s) = (if stands(q) { q.u } else if limb(q) { q.v } else { round(q) } & 1, run(q));
    let (x, ink) = (s.rem_euclid(11), if s.div_euclid(11) & 1 == 0 { skin::ONE } else { skin::TWO });
    match x { 0 | 5 => skin::ONE, 2 | 3 if x & 1 == odd => ink, _ => skin::LEAVE }
}
/// A flex wound round it, and on it, every so often, a little bulb.
fn lights(k: &Skin, q: &Spot) -> Ink {
    let (y, x) = (if stands(q) { q.u } else if limb(q) { q.v } else { round(q) }, turn(q));
    let gap = k.size as i32;
    if x.rem_euclid(gap) != 0 {
        return skin::LEAVE;
    }
    match (y + x.div_euclid(gap)).rem_euclid(6) { 0 => skin::ONE, 3 => skin::TWO, _ => Ink(0, -2) }
}
/// Keys, from `at` of the way over `gap` of it: ivory two squares wide, a shadow between, and the black ones where they belong.
fn keys(k: &Skin, q: &Spot) -> Ink {
    if if stands(q) || limb(q) { !(8..29).contains(&out(q)) } else { !(k.at..k.at + k.gap).contains(&q.along) } {
        return skin::LEAVE;
    }
    let (y, high) = match (field(q), q.way) { (Some(f), _) => (f[2], f[3]), (None, Facing::Top) => (0, 4), _ => return skin::LEAVE };
    let (x, key) = (run(q).rem_euclid(3), run(q).div_euclid(3).rem_euclid(7));
    if x < 2 { skin::ONE } else if key != 2 && key != 6 && y * 5 < high * 3 { skin::LEAVE } else { Ink(1, -3) }
}
/// Whatever came free with something: badges in two colours of four, a row of them down each flank, stuck on over one another.
/// (`at` says which two; `gap` is a number that both skins know.)
fn stickers(k: &Skin, q: &Spot) -> Ink {
    let Some([_, _, y, high]) = field(q) else { return skin::LEAVE };
    let luck = |a: i32, b: i32| crate::dice::at(a, b, k.gap as u64 + 77);
    let n = (run(q) + q.side).div_euclid(5);
    let (x, tall) = ((run(q) + q.side).rem_euclid(5), if high > 5 { 4 } else { 3 });
    let y = y - ((high - tall) as f32 * luck(n, q.side + 5)).round() as i32;
    let hue = (luck(n, q.side) * 4.0) as i32;
    if hue / 2 != k.at as i32 || !(0..tall).contains(&y) || x > 3 || luck(n, q.side + 9) < 0.12 {
        return skin::LEAVE;
    }
    let (rim, kind) = ((x == 0 || x == 3) && (y == 0 || y == tall - 1), (luck(n, q.side + 3) * 3.0) as i32);
    let which = (hue % 2 + 1) as u8;
    match kind {
        // a round one, one with a stripe across it, one with a dark picture in the middle
        0 if rim => skin::LEAVE,
        1 if y == 1 => Ink(which, 2),
        2 if (x == 1 || x == 2) && y > 0 && y < tall - 1 => Ink(which, -3),
        _ => Ink(which, 0),
    }
}
/// Strokes in fives, the fifth across the other four. Somebody has been counting something.
fn tally(_: &Skin, q: &Spot) -> Ink {
    let Some([_, long, y, high]) = field(q) else { return skin::LEAVE };
    // (on something short one would not know that it was meant)
    if long < 9 {
        return skin::LEAVE;
    }
    let x = run(q).rem_euclid(11);
    let (from, to) = ((high - 4).max(0) / 2, high - (high - 4).max(0) / 2);
    if !(from..to).contains(&y) {
        return skin::LEAVE;
    }
    let down = y - from;
    if x < 8 && x % 2 == 0 || x == down * 2 + 1 && run(q).div_euclid(11) & 1 == 0 { skin::ONE } else { skin::LEAVE }
}
/// Cracks with something still alight in them, but only from `at` of the way on.
fn embers(k: &Skin, q: &Spot) -> Ink {
    if if stands(q) || limb(q) { from(q, k.at) < 0 } else { q.along < k.at } { skin::LEAVE } else { skin::cracks(k, q) }
}
/// A white board along the top of a door and one along its foot, where there is room for both.
fn door(_: &Skin, q: &Spot) -> Ink {
    if q.way == Facing::Side && q.h > 4 && q.w > 5 && (q.v == 0 || q.v == q.h - 1) { skin::ONE } else { skin::LEAVE }
}
/// Four points of dark wood let into pale: `size` squares long, and they begin at `at` of the way.
fn splices(k: &Skin, q: &Spot) -> Ink {
    let far = from(q, k.at);
    let Some([_, _, y, high]) = field(q) else { return if far < 0 { skin::ONE } else { skin::LEAVE } };
    // (how far from the middle of the flank, twice)
    let off = (y * 2 + 1 - high).abs();
    let tip = k.size as i32 - (off - 1) * k.size as i32 / high.max(1);
    if far < tip { skin::ONE } else if far < tip + 1 + k.gap as i32 { skin::TWO } else { skin::LEAVE }
}

// ---- what is drawn with them, each in as many sizes as there are hafts to put it on
const ZIGZAG: &[&str] = &["1...", ".1.1", "..1.", "", "1.", ".1"];
const FLOWERS: &[&str] = &[".1.1..", "11211.", ".111..", "..-.--", "..--..", "", ".1..", "121.", ".1.-", "", "12"];
const HEARTS: &[&str] = &["11.11", "13111", "11111", ".111.", "..1..", "", "1.1", "111", ".1.", "", "1"];
const STITCHES: &[&str] = &["11.", "...", "...", "11.", "", "11."];
const STARS: &[&str] = &["..1..", "11111", ".111.", ".1.1.", "", ".1.", "121", ".1.", "", "1"];
const FISHES: &[&str] = &["1..11.", ".11121", "1..11.", "", "11"];
const CHIPS: &[&str] = &["1..1", ".11.", "", "1.", ".1"];
const LOZENGES: &[&str] = &["..1..", ".1+1.", "1+++1", ".1+1.", "..1..", "", ".1.", "1+1", ".1.", "", "1"];
/// Roses, as they paint them on the boats: a pale middle, a leaf to either side.
const ROSES: &[&str] = &[".11..2", "1551.2", "1561.2", ".66.2.", "", ".11.", "1551", ".662", "", "15.2"];
const ROSEBUDS: &[&str] = &[".11..", "1551.", ".662.", "...2.", "", ".11.", "1551", ".662", "", "15.2"];
/// A sun, a house, somebody, a tree, a cat, and a flower.
const CRAYONS: &[&str] = &[
    "1.1.1", ".111.", "11111", ".111.", "..2..", ".222.", "11111", "1.1.1", ".11..", ".11..", "2222.", ".2.2.",
    ".222.", "22222", ".222.", "..1..", "1...1", "11111", "12121", "11111", "..1..", ".121.", "..1..", "..2..",
];
const SUMS: &[&str] = &[
    ".1.", "111", ".1.", "...", "111", "...", "1.1", ".1.", "1.1", ".1.", "1.1", ".1.", "...", "111", "...", "1..", ".1.", "1..", "1..", "111", "..1",
];

const SMILE: &[&str] = &["x#x#x", "xxxxx", "x###x"];
const GRIN: &[&str] = &["..xxxx..", ".xxxxxx.", "xx#xx#xx", "xxxxxxxx", "x#xxxx#x", ".x####x.", "..xxxx.."];
const HEART: &[&str] = &["w.w", "www", ".w."];
const HEART_AND_LETTER: &[&str] = &["ww...ww..", "wwww.www.", "wwfwwwfww", "wwwfwfwww", ".wwwfwww.", "..wwwww..", "...www...", "....w...."];
const PAW: &[&str] = &["g.g.g", ".....", ".ggg.", "ggggg"];
const SKULL: &[&str] = &[".fffff.", "fffffff", "f##f##f", "fff#fff", ".fffff.", ".f#f#f."];
const BONES: &[&str] = &["f...f", ".fff.", "f...f"];
const MINE: &[&str] = &["g...g.g.gg..ggg", "gg.gg.g.g.g.gg.", "g.g.g.g.g.g.ggg"];
const MINE_TOO: &[&str] = &["g...g.g.g..g.ggg", "gg.gg.g.gg.g.g..", "g.g.g.g.g.gg.gg.", "g...g.g.g..g.g..", "g...g.g.g..g.ggg"];
const NOUGHTS: &[&str] = &["g.g..w.", ".g..w.w", "g.g..w."];
const COUNT: &[&str] = &["g.g.g.g", "g.g.g.g", "g.g.g.g"];
const PRICE: &[&str] = &["xxxxxxx", "x#x#x#x", "xxxxxxx"];
const FISH: &[&str] = &["f..ff.", ".fff#f", "f..ff."];
const THIS_WAY: &[&str] = &["....ww.", "wwwwwww", "....ww."];
const CROWN: &[&str] = &["x.x.x", "xxxxx", "xwxwx"];

/// Half of everybody's is somebody's.
fn spare(d: &mut Dice) -> Mat {
    *d.pick(&[ODD_FIRE_RED, ODD_BUS_YELLOW, ODD_SEASIDE_BLUE, ODD_PICKET, ODD_LEAF])
}

pub const COAT: Coat = Coat {
    book: &[
        // the tin was not empty, and it seemed a pity
        Page { name: "dipped in the tin", weight: 1.3, least: 0, skin: |_, d| { let m = spare(d); Skin::new(skin::halves, m, m.toned(0.8, 1.0)).lean(0.0).at(d.range(0.62, 0.8)).over(WOOD | METAL) } },
        Page { name: "two rings", weight: 1.3, least: 0, skin: |_, d| { let m = spare(d); Skin::new(rings, m, m).size(2.0).gap(2.0).at(d.range(0.5, 0.66)).over(WOOD | METAL) } },
        Page { name: "somebody has been counting", weight: 1.0, least: 0, skin: |l, _| Skin::new(tally, if l.wood.light() > 0.55 { ODD_POT_BLACK } else { ODD_SCHOOL_PAPER }, ODD_POT_BLACK).over(WOOD | METAL) },
        Page { name: "stitches", weight: 1.0, least: 0, skin: |l, _| Skin::new(row, l.accent, l.trim).rows(STITCHES).gap(0.0).over(WOOD | METAL) },
        Page { name: "zigzag", weight: 1.2, least: 1, skin: |l, _| Skin::new(row, l.accent, l.trim).rows(ZIGZAG).gap(0.0).over(WOOD | METAL) },
        Page { name: "notched", weight: 1.0, least: 1, skin: |l, _| Skin::new(row, if l.wood.light() > 0.55 { ODD_CREOSOTE } else { ODD_PEELED }, l.trim).rows(LOZENGES).gap(1.0).over(WOOD) },
        Page { name: "keep off", weight: 0.9, least: 1, skin: |_, d| Skin::new(keep_off, ODD_BUS_YELLOW, ODD_POT_BLACK).at(d.range(0.6, 0.76)).over(WOOD | METAL) },
        Page { name: "flowers", weight: 1.0, least: 1, skin: |_, d| Skin::new(row, *d.pick(&[ODD_ROSE_PINK, ODD_PICKET, ODD_FIRE_RED, ODD_SEASIDE_BLUE]), ODD_BUS_YELLOW).rows(FLOWERS).gap(1.0).over(WOOD | METAL) },
        Page { name: "hearts", weight: 0.8, least: 1, skin: |_, d| Skin::new(row, *d.pick(&[ODD_FIRE_RED, ODD_ROSE_PINK]), ODD_PICKET).rows(HEARTS).gap(2.0).over(WOOD | METAL) },
        Page { name: "ribbon", weight: 1.0, least: 2, skin: |_, d| { let m = spare(d); Skin::new(pole, m, m).size(2.0).gap(5.0).over(WOOD | METAL) } },
        Page { name: "stars", weight: 0.9, least: 2, skin: |l, _| Skin::new(row, ODD_BUS_YELLOW, l.accent).rows(STARS).gap(2.0).over(WOOD | METAL) },
        Page { name: "fishes", weight: 0.7, least: 2, skin: |l, _| Skin::new(row, if l.wood.light() > 0.62 { ODD_ENAMEL_BLUE } else { ODD_PICKET }, ODD_POT_BLACK).rows(FISHES).gap(4.0).over(WOOD | METAL) },
        Page { name: "started, and left it", weight: 0.8, least: 2, skin: |_, d| Skin::new(skin::chequers, ODD_PICKET, *d.pick(&[ODD_FIRE_RED, ODD_POT_BLACK, ODD_ENAMEL_BLUE])).size(2.0).gap(0.16).at(d.range(0.5, 0.7)).over(WOOD | METAL) },
        Page { name: "a string of lights", weight: 0.6, least: 3, skin: |_, _| Skin::new(lights, ODD_BULB_WARM, ODD_BULB_RED).size(6.0).over(WOOD | METAL) },
    ],
    marks: &[
        Stamp::drawn(SMILE).weight(1.4), Stamp::drawn(GRIN), Stamp::drawn(HEART).weight(1.4), Stamp::drawn(HEART_AND_LETTER), Stamp::drawn(PAW), Stamp::drawn(SKULL).weight(1.2),
        Stamp::drawn(BONES), Stamp::drawn(MINE).weight(1.6), Stamp::drawn(NOUGHTS), Stamp::drawn(COUNT), Stamp::drawn(PRICE), Stamp::drawn(FISH).least(1), Stamp::drawn(THIS_WAY), Stamp::drawn(CROWN).least(3),
        Stamp::number(1, 'f').weight(0.8), Stamp::number(2, 'x').weight(0.8), Stamp::drawn(MINE_TOO).weight(0.8), Stamp::words("OI", 'w').weight(0.8), Stamp::words("ED", 'f').weight(0.6),
    ],
    laid: [10, 24, 46, 70, 90, 0],
    marked: [15, 40, 50, 60, 70, 0],
};
/// Stripes from `at` of the way on, for the end that is meant for other people.
fn keep_off(k: &Skin, q: &Spot) -> Ink {
    if if stands(q) || limb(q) { from(q, k.at) < 0 } else { q.along < k.at } { skin::LEAVE } else if turn(q).rem_euclid(6) < 3 { skin::ONE } else { skin::TWO }
}

// ------------------------------------------------------------- finishes

/// For whatever is covered in something already: nobody writes on a rug.
const ENOUGH: Option<Stamp> = Some(Stamp::drawn(&["."]));

/// Three things that were lying about: a board out of a fence, one off a pallet, and a post that somebody had creosoted.
pub fn as_found(d: &mut Dice) -> Look {
    let (wood, metal, trim, wrap, accent) = *d.pick(&[
        (ODD_WEATHERED, ODD_YARD_RUST, ODD_DUSTBIN.toned(0.8, 1.0), ODD_GREEN_TWINE, ODD_BUS_YELLOW),
        (ODD_PALLET, ODD_DUSTBIN.toned(0.78, 1.0), ODD_YARD_RUST, ODD_DENIM.toned(1.15, 0.8), ODD_LEAF),
        (ODD_CREOSOTE, ODD_YARD_RUST.toned(1.2, 1.0), ODD_DUSTBIN, ODD_TWINE, ODD_FIRE_RED),
    ]);
    Look { metal, dark: ODD_POT_BLACK, trim, wood: wood.toned(d.range(0.94, 1.06), 1.0), wrap, blade: EDGE, accent, glow: LAMP, ..BARE }
}
/// Paint, and at the end that has been used the board that is under it.
pub fn painted_fence(d: &mut Dice) -> Look {
    let (paint, accent) = *d.pick(&[(ODD_PICKET, ODD_LEAF), (ODD_LEAF.toned(0.96, 0.9), ODD_PICKET), (ODD_SEASIDE_BLUE, ODD_PICKET), (ODD_CAROUSEL_CREAM, ODD_ENAMEL_BLUE)]);
    let bare = Skin::new(skin::fade, ODD_WEATHERED, ODD_WEATHERED).size(4.0).at(d.range(0.86, 0.95)).over(WOOD);
    Look { metal: ODD_YARD_RUST, dark: ODD_POT_BLACK, trim: ODD_DUSTBIN.toned(0.8, 1.0), wood: paint, wrap: ODD_TWINE, blade: EDGE, accent, glow: LAMP, skin: [if d.chance(0.6) { bare } else { Skin::none() }, Skin::none()], ..BARE }
}
/// What the tide leaves: silver wood, green copper, the end of a blue rope, and part of a float.
pub fn driftwood(d: &mut Dice) -> Look {
    Look { metal: VERDIGRIS.toned(d.range(0.85, 1.0), 1.3), dark: ODD_SLATE_BOARD, trim: ODD_IVORY, wood: ODD_SEA_BLEACHED, wrap: ODD_BLUE_ROPE, blade: ODD_DUSTBIN, accent: ODD_CONE_ORANGE, glow: LAMP, ..BARE }
}
/// Round and round, and then once more.
pub fn wrapped_in_tape(d: &mut Dice) -> Look {
    let (wood, tape, wrap, accent) = *d.pick(&[
        (ODD_WILLOW, ODD_BLACK_TAPE, ODD_BLACK_TAPE, ODD_RED_TAPE), (ODD_CREOSOTE, DUCT_TAPE, DUCT_TAPE, ODD_BUS_YELLOW),
        (ODD_PALLET, ODD_ENAMEL_BLUE.sheen(0.15), ODD_BLACK_TAPE, ODD_BUS_YELLOW), (ODD_WEATHERED, ODD_RED_TAPE, ODD_RED_TAPE, ODD_PICKET),
    ]);
    let turns = Skin::new(taped, tape, tape).size(d.int(3, 4) as f32).gap(d.int(2, 4) as f32).over(WOOD | METAL);
    Look { metal: ODD_DUSTBIN.toned(0.74, 1.0), dark: ODD_POT_BLACK, trim: DUCT_TAPE, wood, wrap, blade: EDGE, accent, glow: LAMP, skin: [turns, Skin::none()], mark: ENOUGH, ..BARE }
}
/// It was pale, before.
pub fn bloodied(d: &mut Dice) -> Look {
    let red = Skin::new(skin::flames, ODD_DRIED_BLOOD, ODD_DRIED_BLOOD.toned(1.35, 1.1)).at(d.range(0.42, 0.66)).over(METAL | WOOD | TRIM | BLADE);
    Look { metal: ODD_DUSTBIN.toned(0.9, 0.8), dark: ODD_POT_BLACK, trim: ODD_CUTLERY.toned(1.05, 0.8), wood: ODD_WILLOW.toned(0.96, 0.8), wrap: ODD_OLD_RAG, blade: ODD_CUTLERY, accent: ODD_DRIED_BLOOD.toned(1.2, 1.0), glow: LAMP, skin: [red, Skin::none()], ..BARE }
}
/// Beech, steel, one colour of handle, and the tea towel.
pub fn kitchen_drawer(d: &mut Dice) -> Look {
    let hue = *d.pick(&[ODD_FIRE_RED, ODD_ENAMEL_BLUE, ODD_LEAF, ODD_TURQUOISE]);
    let towel = Skin::new(skin::stripes, hue, hue).size(1.0).gap(3.0).over(WRAP);
    Look { metal: ODD_CUTLERY.toned(0.94, 1.0), dark: ODD_POT_BLACK, trim: ODD_IVORY, wood: ODD_BEECH, wrap: ODD_DISHCLOTH, blade: ODD_CUTLERY.toned(1.06, 1.0), accent: hue, glow: LAMP, skin: [towel, Skin::none()], ..BARE }
}
/// Out of the bonfire. The far end has not quite gone out.
pub fn scorched(d: &mut Dice) -> Look {
    let alight = Skin::new(embers, ODD_EMBERS, ODD_EMBERS).size(d.range(4.0, 5.5)).at(d.range(0.56, 0.74)).over(WOOD | METAL);
    Look { metal: ODD_BLUED_BY_FIRE, dark: ODD_POT_BLACK.toned(0.86, 0.8), trim: ODD_CONCRETE.toned(1.06, 1.0), wood: CHARRED.toned(d.range(1.0, 1.15), 1.0), wrap: ODD_SACKING.toned(0.9, 0.9), blade: EDGE_DARK, accent: ODD_EMBERS, glow: LAVA, skin: [alight, Skin::none()], ..BARE }
}
/// Somebody had a knife and a long winter.
pub fn whittled(d: &mut Dice) -> Look {
    let (wood, other) = *d.pick(&[(ODD_HONEY, ODD_PEELED), (ODD_CREOSOTE.toned(1.12, 1.2), ODD_WILLOW), (ODD_WILLOW, ODD_CREOSOTE.toned(1.1, 1.0))]);
    let cut = Skin::new(row, other, other).rows(if d.chance(0.5) { LOZENGES } else { CHIPS }).gap(1.0).over(WOOD);
    Look { metal: ODD_CUTLERY.toned(0.84, 1.0), dark: ODD_POT_BLACK, trim: BRASS, wood, wrap: LEATHER, blade: ODD_CUTLERY, accent: other, glow: LAMP, skin: [cut, Skin::none()], mark: ENOUGH, ..BARE }
}
/// Roses, and a gold line round them, as on the boats.
pub fn painted_by_hand(d: &mut Dice) -> Look {
    let ground = *d.pick(&[ODD_GARDEN_GREEN.toned(0.8, 1.0), ODD_ENAMEL_BLUE.toned(0.9, 1.0), ODD_BARN_RED.toned(0.78, 1.0), ODD_PIANO_BLACK.sheen(0.3)]);
    let rose = *d.pick(&[ODD_ROSE_PINK, ODD_CAROUSEL_CREAM, ODD_FIRE_RED.toned(1.15, 1.0)]);
    let roses = Skin::new(row, rose, ODD_LEAF.toned(1.1, 1.0)).rows(ROSES).gap(2.0).over(WOOD | METAL);
    let edged = Skin::new(skin::corners, ODD_FAIRGROUND_GOLD, ODD_FAIRGROUND_GOLD).size(2.0).over(WOOD | METAL | DARK);
    Look { metal: ground.toned(1.7, 0.85), dark: ODD_POT_BLACK, trim: ODD_FAIRGROUND_GOLD, wood: ground, wrap: ODD_OATMEAL, blade: SILVER, accent: ODD_BUS_YELLOW, glow: LAMP, skin: [roses, edged], mark: ENOUGH, ..BARE }
}

// ---- and more

/// Traffic flows round it.
pub fn road_cone(d: &mut Dice) -> Look {
    let bands = Skin::new(rings, ODD_PICKET, ODD_PICKET).size(d.int(3, 4) as f32).gap(3.0).at(d.range(0.46, 0.6)).over(WOOD | METAL);
    Look { metal: ODD_CONE_ORANGE.toned(0.8, 1.0), dark: ODD_POT_BLACK, trim: ODD_DUSTBIN, wood: ODD_CONE_ORANGE, wrap: ODD_BLACK_TAPE, blade: EDGE, accent: ODD_PICKET, glow: LAMP, skin: [bands, Skin::none()], ..BARE }
}
/// Red, with the corners and the cross of a door in white.
pub fn barn_door(d: &mut Dice) -> Look {
    let white = Skin::new(door, ODD_PICKET, ODD_PICKET).over(WOOD);
    let ends = Skin::new(rings, ODD_PICKET, ODD_PICKET).size(1.0).gap(9.0).at(d.range(0.44, 0.5)).over(WOOD | METAL);
    Look { metal: ODD_POT_BLACK.toned(1.5, 1.0), dark: ODD_POT_BLACK, trim: ODD_DUSTBIN, wood: ODD_BARN_RED.turned(d.range(-4.0, 6.0)), wrap: ODD_SACKING.toned(1.15, 1.2), blade: EDGE, accent: ODD_PICKET, glow: LAMP, skin: [ends, white], ..BARE }
}
/// Green to the ends, a red line and a price: how they stand in a barrel outside the shop.
pub fn new_broom(d: &mut Dice) -> Look {
    let line = Skin::new(rings, ODD_FIRE_RED, ODD_BUS_YELLOW).size(2.0).gap(0.0).lean(1.0).at(d.range(0.52, 0.64)).over(WOOD | METAL);
    Look { metal: ODD_GARDEN_GREEN.toned(0.72, 1.0), dark: ODD_POT_BLACK, trim: ODD_CUTLERY.toned(1.05, 1.0), wood: ODD_GARDEN_GREEN.turned(d.range(-8.0, 8.0)), wrap: ODD_TWINE, blade: ODD_CUTLERY, accent: ODD_FIRE_RED, glow: LAMP, skin: [line, Skin::none()], ..BARE }
}
/// Nine others are still standing there.
pub fn tenth_pin(d: &mut Dice) -> Look {
    let neck = Skin::new(rings, ODD_FIRE_RED, ODD_FIRE_RED).size(d.int(1, 2) as f32).gap(2.0).at(d.range(0.44, 0.58));
    let pipe = Skin { mats: [ODD_ALLEY_WHITE; 2], ..neck }.over(METAL);
    Look { metal: ODD_BARN_RED.toned(0.9, 1.1), dark: ODD_POT_BLACK, trim: ODD_CUE_MAPLE, wood: ODD_ALLEY_WHITE, wrap: *d.pick(&[ODD_ALLEY_WHITE.toned(0.86, 1.0), ODD_CUE_MAPLE]), blade: ODD_CUTLERY, accent: ODD_FIRE_RED, glow: LAMP, skin: [neck.over(WOOD), pipe], ..BARE }
}
/// Yellow, a black line down it, and it stops for nobody any more.
pub fn school_bus(d: &mut Dice) -> Look {
    let line = Skin::new(row, ODD_POT_BLACK, ODD_POT_BLACK).rows(&["1", "."]).gap(0.0).over(WOOD | METAL);
    let end = Skin::new(skin::halves, ODD_POT_BLACK, ODD_FIRE_RED).lean(0.0).at(d.range(0.86, 0.92)).over(WOOD | METAL);
    Look { metal: ODD_BUS_YELLOW.toned(0.84, 1.0), dark: ODD_POT_BLACK, trim: ODD_CUTLERY.toned(0.8, 1.0), wood: ODD_BUS_YELLOW.turned(d.range(-4.0, 4.0)), wrap: ODD_BLACK_TAPE, blade: EDGE, accent: ODD_FIRE_RED, glow: LAMP, skin: [line, end], ..BARE }
}
/// It still folds up when one does not want it to.
pub fn deck_chair(d: &mut Dice) -> Look {
    let (ground, broad, thin) = *d.pick(&[(ODD_PICKET, ODD_SEASIDE_BLUE, ODD_FIRE_RED), (ODD_CAROUSEL_CREAM, ODD_FIRE_RED, ODD_LEAF), (ODD_CAROUSEL_CREAM, ODD_LEAF, ODD_CONE_ORANGE), (ODD_PICKET, ODD_ROSE_PINK, ODD_TURQUOISE)]);
    let stripes = Skin::new(canvas, broad, thin).size(3.0).gap(2.0).at(d.range(0.0, 0.9)).over(WOOD | METAL);
    Look { metal: ground.toned(0.84, 1.0), dark: ODD_POT_BLACK, trim: ODD_BEECH, wood: ground.sheen(0.05), wrap: ODD_TWINE, blade: EDGE, accent: broad, glow: LAMP, skin: [stripes, Skin::none()], mark: ENOUGH, ..BARE }
}
/// There was no lesson that day, but there were sums on it.
pub fn chalked_on(d: &mut Dice) -> Look {
    let chalk = if d.chance(0.5) { Skin::new(tally, ODD_SCHOOL_PAPER, ODD_SCHOOL_PAPER) } else { Skin::new(sums, ODD_SCHOOL_PAPER, ODD_ROSE_PINK).rows(SUMS).size(3.0).gap(1.0) };
    Look { metal: ODD_SLATE_BOARD.toned(1.75, 0.9), dark: ODD_POT_BLACK, trim: ODD_BEECH, wood: ODD_SLATE_BOARD.toned(d.range(1.0, 1.15), 1.0), wrap: ODD_BEECH.toned(0.8, 0.9), blade: ODD_CUTLERY, accent: ODD_SCHOOL_PAPER, glow: LAMP, skin: [chalk.over(WOOD | METAL), Skin::none()], mark: ENOUGH, ..BARE }
}
/// There were ants.
pub fn picnic_blanket(d: &mut Dice) -> Look {
    let (ground, band, line) = *d.pick(&[(ODD_WOOL_RED, ODD_WOOL_GREEN.toned(0.8, 1.0), ODD_BUS_YELLOW), (ODD_WOOL_GREEN, ODD_DENIM.toned(0.75, 1.0), ODD_OATMEAL), (ODD_DENIM.weave(Weave::Plain), ODD_WOOL_RED, ODD_OATMEAL)]);
    let check = Skin::new(rug, band, line.sheen(0.05)).size(3.0).gap(4.0).over(WOOD | METAL);
    Look { metal: ground.toned(0.72, 1.0), dark: ODD_POT_BLACK, trim: BRASS, wood: ground, wrap: LEATHER, blade: ODD_CUTLERY, accent: line, glow: LAMP, skin: [check, Skin::none()], mark: ENOUGH, ..BARE }
}
/// She had some wool left over, and it looked cold.
pub fn knitted_over(d: &mut Dice) -> Look {
    let (ground, one, two) = *d.pick(&[(ODD_WOOL_RED, ODD_OATMEAL, ODD_OATMEAL), (ODD_WOOL_GREEN, ODD_OATMEAL, ODD_WOOL_RED.toned(1.25, 1.0)), (ODD_OATMEAL, ODD_DENIM.weave(Weave::Plain), ODD_WOOL_RED), (ODD_DENIM.weave(Weave::Plain), ODD_OATMEAL, ODD_BUS_YELLOW.sheen(0.05))]);
    Look { metal: ground.toned(0.72, 1.0), dark: ODD_POT_BLACK, trim: ODD_BEECH, wood: ground, wrap: ground.toned(0.86, 1.0).weave(Weave::Ribs), blade: ODD_CUTLERY, accent: one, glow: LAMP, skin: [Skin::new(jersey, one, two).over(WOOD | METAL), Skin::none()], mark: ENOUGH, ..BARE }
}
/// A sun, a house, the cat. She was four.
pub fn drawn_on_by_a_child(d: &mut Dice) -> Look {
    let (n, side) = (d.int(0, 5) as f32, d.int(0, 1) as f32);
    let all = |a: Mat, b: Mat, at: f32| Skin::new(doodles, a.sheen(0.05), b.sheen(0.05)).rows(CRAYONS).size(4.0).gap(n + at).lean(side).at(at).over(WOOD | METAL);
    Look { metal: ODD_SCHOOL_PAPER.toned(0.84, 1.0), dark: ODD_POT_BLACK, trim: ODD_BEECH, wood: ODD_SCHOOL_PAPER, wrap: *d.pick(&[ODD_SEASIDE_BLUE, ODD_ROSE_PINK, ODD_BUS_YELLOW]), blade: ODD_CUTLERY, accent: ODD_FIRE_RED, glow: LAMP, skin: [all(ODD_FIRE_RED, ODD_LEAF, 0.0), all(ODD_ENAMEL_BLUE.toned(1.15, 1.0), ODD_CONE_ORANGE, 1.0)], mark: ENOUGH, ..BARE }
}
/// Double stitching, copper rivets, and the knee gone.
pub fn old_jeans(d: &mut Dice) -> Look {
    let seam = Skin::new(row, ODD_ORANGE_THREAD, ODD_ORANGE_THREAD).rows(&["11.", "...", "11.", "", "11."]).gap(0.0).over(WOOD | METAL);
    Look { metal: ODD_DENIM.toned(0.67, 1.1), dark: ODD_POT_BLACK, trim: COPPER, wood: ODD_DENIM.toned(d.range(0.92, 1.2), 1.0), wrap: LEATHER.toned(1.1, 1.0), blade: ODD_CUTLERY, accent: ODD_ORANGE_THREAD, glow: LAMP, skin: [seam, Skin::none()], mark: ENOUGH, ..BARE }
}
/// Short back and sides.
pub fn barbers_pole(d: &mut Dice) -> Look {
    let turns = Skin::new(pole, ODD_FIRE_RED, ODD_ENAMEL_BLUE.toned(1.1, 1.0)).size(d.int(2, 3) as f32).gap(2.0).over(WOOD | METAL);
    Look { metal: ODD_ALLEY_WHITE.toned(0.84, 1.0), dark: ODD_POT_BLACK, trim: BRASS, wood: ODD_ALLEY_WHITE, wrap: ODD_BLACK_TAPE, blade: SILVER, accent: ODD_FIRE_RED, glow: LAMP, skin: [turns, Skin::none()], mark: ENOUGH, ..BARE }
}
/// One came free with every packet, and they ate a good many packets.
pub fn covered_in_stickers(d: &mut Dice) -> Look {
    let n = d.int(0, 900) as f32;
    let some = |a: Mat, b: Mat, at: f32| Skin::new(stickers, a, b).at(at).gap(n).over(WOOD | METAL);
    Look { metal: ODD_POT_BLACK.toned(1.9, 0.9), dark: ODD_POT_BLACK, trim: ODD_PICKET, wood: ODD_BLACK_TAPE.toned(1.3, 1.0), wrap: ODD_BLACK_TAPE, blade: ODD_CUTLERY, accent: ODD_ROSE_PINK, glow: LAMP, skin: [some(ODD_BUS_YELLOW, ODD_TURQUOISE, 0.0), some(ODD_ROSE_PINK, ODD_PICKET, 1.0)], mark: ENOUGH, ..BARE }
}
/// From the room that was kept for the vicar.
pub fn front_room_paper(d: &mut Dice) -> Look {
    let ground = *d.pick(&[ODD_WALLPAPER_GREEN, ODD_CAROUSEL_CREAM.sheen(0.1), ODD_SEASIDE_BLUE.toned(1.22, 0.6).sheen(0.1)]);
    let buds = Skin::new(row, ODD_ROSE_PINK, ODD_LEAF).rows(ROSEBUDS).gap(1.0).over(WOOD | METAL);
    Look { metal: ground.toned(0.82, 1.0), dark: ODD_POT_BLACK, trim: BRASS, wood: ground, wrap: ODD_HONEY, blade: ODD_CUTLERY, accent: ODD_ROSE_PINK, glow: LAMP, skin: [buds, Skin::none()], mark: ENOUGH, ..BARE }
}
/// Red and cream, two squares to a square. One could eat off it, and they did.
pub fn kitchen_floor(d: &mut Dice) -> Look {
    let (a, b) = *d.pick(&[(ODD_CAROUSEL_CREAM, ODD_FIRE_RED), (ODD_PICKET, ODD_PIANO_BLACK), (ODD_CAROUSEL_CREAM, ODD_LEAF), (ODD_PICKET, ODD_ENAMEL_BLUE)]);
    Look { metal: a.toned(0.86, 1.0), dark: ODD_POT_BLACK, trim: ODD_CUTLERY, wood: a, wrap: b.toned(0.92, 1.0), blade: ODD_CUTLERY, accent: b, glow: LAMP, skin: [Skin::new(lino, b, b).size(2.0).gap(0.0).over(WOOD | METAL), Skin::none()], mark: ENOUGH, ..BARE }
}
/// The box said that if one goes out they all go out.
pub fn fairy_lights(d: &mut Dice) -> Look {
    let string = Skin::new(lights, ODD_BULB_WARM, ODD_BULB_RED).size(d.int(5, 6) as f32).over(WOOD | METAL);
    Look { metal: ODD_GARDEN_GREEN.toned(1.1, 1.0), dark: ODD_POT_BLACK, trim: ODD_FAIRGROUND_GOLD, wood: ODD_GARDEN_GREEN.toned(0.78, 1.0), wrap: ODD_FIRE_RED.sheen(0.05), blade: SILVER, accent: ODD_FIRE_RED, glow: ODD_BULB_WARM, skin: [string, Skin::none()], mark: ENOUGH, ..BARE }
}
/// Four points of ebony let into maple. It was not his to lend.
pub fn his_good_cue(d: &mut Dice) -> Look {
    let points = Skin::new(splices, ODD_CUE_EBONY, *d.pick(&[ODD_IVORY, ODD_FIRE_RED, ODD_TURQUOISE])).size(d.int(9, 13) as f32).at(d.range(0.3, 0.38)).over(WOOD | METAL);
    let chalk = Skin::new(skin::halves, ODD_SEASIDE_BLUE.sheen(0.05), ODD_IVORY).lean(0.0).at(0.95).over(WOOD | METAL);
    Look { metal: ODD_CUE_MAPLE.toned(0.82, 1.0), dark: ODD_CUE_EBONY, trim: ODD_IVORY, wood: ODD_CUE_MAPLE, wrap: ODD_WOOL_GREEN, blade: SILVER, accent: ODD_SEASIDE_BLUE, glow: LAMP, skin: [points, chalk], ..BARE }
}
/// The horse is still going round.
pub fn off_the_merry_go_round(d: &mut Dice) -> Look {
    let hue = *d.pick(&[ODD_TURQUOISE, ODD_FIRE_RED, ODD_ROSE_PINK]);
    Look { metal: ODD_FAIRGROUND_GOLD, dark: ODD_BARN_RED.toned(0.7, 1.0), trim: SILVER, wood: ODD_CAROUSEL_CREAM, wrap: hue.sheen(0.4), blade: SILVER, accent: hue, glow: ODD_BULB_WARM, skin: [Skin::new(pole, ODD_FAIRGROUND_GOLD, hue).size(2.0).gap(4.0).over(WOOD), Skin::none()], mark: ENOUGH, ..BARE }
}
/// Somewhere there is a tune with a hole in it.
pub fn a_bit_of_the_piano(d: &mut Dice) -> Look {
    let all = Skin::new(keys, ODD_IVORY, ODD_IVORY).at(d.range(0.32, 0.38)).gap(d.range(0.44, 0.52)).over(WOOD | METAL);
    Look { metal: ODD_FAIRGROUND_GOLD.toned(0.9, 1.0), dark: ODD_PIANO_BLACK.toned(0.86, 1.0), trim: ODD_IVORY, wood: ODD_PIANO_BLACK, wrap: ODD_BARN_RED.toned(0.8, 1.0).sheen(0.05), blade: SILVER, accent: ODD_BARN_RED, glow: LAMP, skin: [all, Skin::none()], mark: ENOUGH, ..BARE }
}
/// Every sign another one, over the arris of a bar as well as on a board.
fn sums(k: &Skin, q: &Spot) -> Ink {
    let Some([_, long, y, high]) = field(q) else { return skin::LEAVE };
    let (y, x) = (y - (high - 3) / 2, run(q).rem_euclid(5));
    if !(0..3).contains(&y) || x > 2 || high < 4 || long < 7 {
        return skin::LEAVE;
    }
    let sign = (q.luck(run(q).div_euclid(5), 3) * (k.rows.len() / 3) as f32) as usize;
    letter(&k.rows[sign * 3..], if q.side < 0 { 2 - x } else { x }, y)
}
