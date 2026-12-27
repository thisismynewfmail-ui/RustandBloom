//! Raijin Heavy Electric: coils, prongs and warning labels. What it paints with.
//!
//! The first of these are off `concept_weapons_futuristic_00`: olive drab that goes from straw to mud on the way down a flank,
//! wound copper with the light on its shoulder and brick at its foot, the blue-grey of a switch cupboard, black prongs, and a
//! violet glass that has pink in it. The rest is what one sees from the tram: machines that sell things, signs that hum,
//! trains, fish ponds. However loud it gets, there is one loud thing to a weapon, and the coils can always be told from the
//! box they are wound round.

use super::*;
use crate::paint::Facing;

mats! {
    COIL "copper wire" [0x814A2E, 0x985B38, 0xAF6D42, 0xC5824E, 0xD79765, 0xE3B081], fall(0.6), weave(Weave::Ribs), sheen(0.6);
    /// wound copper: straw on the shoulder, brick at the foot
    WINDING "wound copper" [0x86462F, 0x9F5B3D, 0xB0714C, 0xC28857, 0xD1A367, 0xE2C084], fall(0.6), grain(0.6), clump(1.2), sheen(0.6);
    /// the paint of everything that stands at the back of a substation
    HOUSING_DRAB "housing drab" [0x5A4C36, 0x6C5F40, 0x7A6D49, 0x897D53, 0x9A8F61, 0xB0A575], fall(0.42), grain(0.8), belly(0.8), clump(1.4), sheen(0.22);
    /// and of its doors
    CUPBOARD "switch-cupboard grey" [0x56656F, 0x66757E, 0x758489, 0x8B9598, 0x9FA4A7, 0xB5BABB], fall(0.3), grain(0.8), clump(1.4), sheen(0.25);
    /// what prongs are made of, and magazines
    PRONG_BLACK "prong black" [0x272321, 0x2F2B29, 0x383431, 0x3F3B37, 0x4A4440, 0x57504B], fall(0.3), grain(0.7), clump(1.4), sheen(0.22);
    /// rubber, but one can still see which way it is up
    CABLE_BLACK "cable black" [0x191A1F, 0x24262D, 0x31343C, 0x3F434C, 0x4E535D, 0x5F656F], fall(0.4), grain(0.5), sheen(0.3);
    /// what one sees the charge through
    CHARGE "charged glass" [0x382859, 0x4E3573, 0x62498D, 0x7A60A4, 0xA58296, 0xAAA88E], grain(0.6), fall(0.6), clump(1.6), glow(0.30), sheen(0.7);
    /// the same, fresh
    CELL_VIOLET "violet cell glass" [0x3B2A66, 0x523B8A, 0x6B4FA8, 0x8A6BC0, 0xA98BCB, 0xCBB3D6], grain(0.4), fall(0.6), clump(1.6), glow(0.30), sheen(0.7);
    /// hammered enamel, as on lathes
    LATHE_GREY "lathe grey" [0x36454F, 0x43545F, 0x516470, 0x607582, 0x728794, 0x899CA7], fall(0.4), grain(0.6), belly(1.1), sheen(0.4);
    /// what is under every other paint
    CREAM_PRIMER "cream primer" [0x9B8F74, 0xAEA286, 0xC0B599, 0xD0C6AC, 0xDED6C0, 0xEBE5D3], fall(0.3), grain(0.5), sheen(0.2);
    SIGNAL "signal yellow" [0x92732E, 0xA8832C, 0xBC932B, 0xD0A52F, 0xDEB943, 0xE7CE77], grain(0.7), fall(0.3), sheen(0.22);
    /// yellow that has stood on a building site for three winters
    DIGGER_YELLOW "site yellow" [0x8C5F16, 0xA5721B, 0xBC8622, 0xD09B2D, 0xE0B044, 0xEBC566], fall(0.45), grain(0.8), fleck((0xB5702C, 0.12)), sheen(0.2);
    /// what machines that sell things are made of
    VENDING "vending white" [0x9DA6AC, 0xB1B9BE, 0xC4CBCE, 0xD6DBDC, 0xE6E9E8, 0xF4F5F2], fall(0.45), grain(0.4), edge(0.6), sheen(0.5);
    VENDING_RED "vending red" [0x6A1419, 0x861A1E, 0xA32324, 0xBD322D, 0xCF4A3E, 0xDE6B58], fall(0.5), grain(0.4), edge(0.5), sheen(0.45);
    VENDING_BLUE "vending blue" [0x12336E, 0x19438A, 0x2355A4, 0x336ABA, 0x4C82CB, 0x6896D4], fall(0.5), grain(0.4), edge(0.5), sheen(0.45);
    SIGN_CHROME "sign-maker's chrome" [0x474E5A, 0x626B78, 0x808A96, 0xA1AAB3, 0xC4CBD0, 0xE8ECED], fall(0.75), grain(0.4), belly(1.2), sheen(0.95);
    /// the board, and the tube on it
    AUBERGINE "aubergine" [0x2B1430, 0x391B3F, 0x48244F, 0x582F60, 0x6A3D72, 0x7E4F86], fall(0.5), grain(0.5), belly(1.2), sheen(0.45);
    SIGN_PINK "sign pink" [0x8E2A62, 0xA93676, 0xC24789, 0xD65F9C, 0xE37DB0, 0xEE9FC6], fall(0.45), grain(0.4), sheen(0.35);
    SIGN_GREEN "bottle green" [0x0C2C24, 0x123A2F, 0x194A3B, 0x235B49, 0x316E59, 0x46846D], fall(0.5), grain(0.4), belly(1.2), sheen(0.45);
    SIGN_MINT "mint green" [0x5E9C82, 0x72B095, 0x87C2A8, 0x9FD2BB, 0xB8E0CE, 0xD1ECDF], fall(0.4), grain(0.4), sheen(0.35);
    INDIGO "night blue" [0x171C46, 0x1F265A, 0x29336F, 0x364284, 0x475498, 0x5C6AAB], grain(0.5), fall(0.45), belly(1.2), sheen(0.4);
    TEAL "arcade teal" [0x0F5F66, 0x16767D, 0x208C92, 0x35A2A6, 0x55B8B8, 0x7DCDCA], grain(0.5), fall(0.45), sheen(0.35);
    /// the light goes round corners in it
    PIANO_BLACK "piano black" [0x121318, 0x1C1E25, 0x282B34, 0x363A45, 0x464B57, 0x5A5F6D], fall(0.7), grain(0.3), belly(1.6), edge(1.0), sheen(0.5);
    /// the gate at the end of the arcade, repainted every spring
    TOWER_RED "gate red" [0x6B1310, 0x871A13, 0xA42519, 0xBE3622, 0xD14F34, 0xDF6F4F], fall(0.5), grain(0.4), belly(1.1), edge(0.6), sheen(0.45);
    GATE_GOLD "gate gold" [0x7E4E18, 0x9E6820, 0xBC842C, 0xD6A243, 0xE8BF69, 0xF5DA99], fall(0.7), grain(0.5), sheen(0.75);
    THUNDER_WHITE "thunderhead white" [0xA5A9BF, 0xB9BCCE, 0xCCCEDB, 0xDDDEE6, 0xEBECF0, 0xF8F8F8], fall(0.5), grain(0.5), belly(1.2), sheen(0.5);
    /// what the thunder itself is said to sit on
    THUNDERCLOUD "thundercloud" [0x2A1852, 0x37236A, 0x463080, 0x574195, 0x6A54A7, 0x7F6AB7], fall(0.45), grain(0.4), belly(1.1), sheen(0.4);
    CABINET_GREY "lead grey" [0x4A5058, 0x596069, 0x69717A, 0x7A828B, 0x8D959D, 0xA2A9AF], fall(0.35), grain(0.5), sheen(0.3);
    /// the dullest paint in the world, by the tankerful
    TRANSFORMER "transformer green" [0x3F5248, 0x4D6156, 0x5C7166, 0x6C8276, 0x7F9488, 0x95A89C], fall(0.35), grain(0.6), sheen(0.2);
    EXPRESS_BLUE "express blue" [0x14306B, 0x1B4085, 0x25529F, 0x3566B5, 0x4C7DC7, 0x6493D2], fall(0.4), grain(0.3), sheen(0.45);
    KOI_ORANGE "koi orange" [0xA33A12, 0xBE4B16, 0xD55F1F, 0xE67831, 0xF0934E, 0xF7B078], fall(0.4), grain(0.4), sheen(0.45);
    /// beige that was chosen by a committee
    CAPSULE_BEIGE "capsule beige" [0x9A8468, 0xAD9779, 0xBEA98B, 0xCEBB9F, 0xDCCCB4, 0xE9DDCB], fall(0.35), grain(0.4), sheen(0.2);
    CAPSULE_BROWN "capsule brown" [0x3E261A, 0x4F3222, 0x613F2C, 0x745038, 0x886448, 0x9D7A5D], fall(0.4), grain(0.4), sheen(0.2);
    /// for walls up to the height of a shoulder
    MAINTENANCE "maintenance green" [0x4E7F5C, 0x5F926D, 0x72A47F, 0x87B593, 0x9EC5A8, 0xB7D5BE], fall(0.4), grain(0.5), sheen(0.3);
    BUBBLEGUM "bubblegum" [0xB05A84, 0xC66F98, 0xD886AB, 0xE69FBE, 0xF1B8D0, 0xF8D1E1], fall(0.4), grain(0.4), sheen(0.4);
    /// what the traces are etched on
    BOARD_GREEN "board green" [0x0B3A22, 0x104A2C, 0x175C38, 0x216E46, 0x308257, 0x46976C], fall(0.45), grain(0.3), belly(1.1), sheen(0.45);
    TIN_LEAD "solder" [0x6C7178, 0x82888E, 0x989EA3, 0xAFB4B8, 0xC6CACC, 0xDDE0E0], fall(0.5), grain(0.5), sheen(0.7);
    PARCEL_TAPE "parcel tape" [0x8A5F31, 0x9F7340, 0xB38751, 0xC59B65, 0xD5B07E, 0xE3C59A], fall(0.3), grain(0.3), sheen(0.35);
    EARTH_GREEN "earth-wire green" [0x1E6A30, 0x277F3B, 0x349447, 0x49A85A, 0x65BA73, 0x86CB92], fall(0.45), grain(0.3), sheen(0.35);
    BLACKOUT_BLACK "matt black" [0x1B1B1D, 0x252528, 0x303034, 0x3C3C41, 0x4A4A50, 0x5A5A61], fall(0.35), grain(0.4), sheen(0.1);
    TURNED_STEEL "gunmetal" [0x4B5159, 0x5E656E, 0x727A84, 0x88919A, 0xA1A9B1, 0xBDC3C9], fall(0.6), grain(0.4), sheen(0.7);
    WHITE_ARC "blue-white spark" [0x5592F5, 0x63A6FF, 0x7EBCFD, 0xA1CEF6, 0xC6DFF1, 0xE8EEF1], fall(0.3), grain(0.3), glow(0.9);
    NEON_PINK "pink tube" [0xAE3278, 0xCD308A, 0xE8359E, 0xF753B2, 0xF182C4, 0xE0ADCD], fall(0.2), grain(0.3), glow(0.95);
    NEON_GREEN "green tube" [0x41A958, 0x37C057, 0x31D55B, 0x55E775, 0x8EF2A1, 0xC8F2D0], fall(0.2), grain(0.3), glow(0.95);
    NEON_CYAN "cyan tube" [0x1597B4, 0x18B0CB, 0x24C8DE, 0x4DDCEB, 0x86EBF2, 0xC2F5F5], fall(0.2), grain(0.3), glow(0.95);
    /// a light that says it is on
    PILOT "pilot light" [0x3F7831, 0x428C31, 0x3DA220, 0x2EB34F, 0x51BE6C, 0x82C897], fall(0.2), grain(0.3), glow(0.95);
    STANDBY "standby light" [0xB0561C, 0xCB6A1B, 0xE2811F, 0xF29A35, 0xF8B763, 0xFAD6A0], fall(0.2), grain(0.3), glow(0.9);
}

// ------------------------------------------------------------- marks

const BOLT: &[&str] = &[
    "...EE",
    "..EE.",
    ".EEEE",
    "..EE.",
    ".EE..",
    ".D...",
];
/// what has bitten people since 1890
const DANGER: &[&str] = &[
    "...e...",
    "..e#e..",
    "..e#e..",
    ".ee#ee.",
    ".eeeee.",
    "eee#eee",
    "ddddddd",
];
/// any wall in the city: somebody saw a face in it, and they put it on everything
const SOCKET: &[&str] = &[
    "SWWWWWS",
    "WXXXXXW",
    "WX#X#XW",
    "WX#X#XW",
    "WXXXXXW",
    "WXX#XXW",
    "SVVVVVS",
];
const ARROW: &[&str] = &[
    "....e..",
    "eeeeee.",
    "eeeeeee",
    "dddddd.",
    "....d..",
];
/// on, and it stays on
const SWITCH: &[&str] = &[
    "WWWWW",
    "V###V",
    "V#E#V",
    "V#XXV",
    "V#XXV",
    "UUUUU",
];
/// strokes that look like writing, and are: the front half of the name. The other half was on the box
const NOTICE: &[&str] = &[
    "eeeee.....e",
    "........ee.",
    "eeeee.ee.e.",
    "....e....e.",
    "..ee.....e.",
];
const GUEST: &[&str] = &[
    "d.....d",
    ".eeeee.",
    "ee#e#ee",
    "eeeeeee",
    ".e...e.",
];
const BATTERY: &[&str] = &[
    ".WW.",
    "VWWV",
    "V##V",
    "VDDV",
    "VDDV",
    "UUUU",
];
/// for whatever is not to be switched on again
const CROSS: &[&str] = &[
    "w...w",
    "ww.ww",
    ".www.",
    "vv.vv",
    "v...v",
];

// ------------------------------------------------------------- patterns

// (most of these come in several sizes, one below the other with an empty row between them: `fitted` takes the largest that goes on)

/// what is on the screen in there, and what one gets for singing
const HEARTS: &[&str] = &[
    ".11.11.",
    ".11111.",
    "..111..",
    "...1...",
    "",
    "1.1.",
    "111.",
    ".1..",
];
/// the pattern on noodle bowls, and on drums that thunder is made with
const NOODLE: &[&str] = &[
    "11111.",
    "1...1.",
    "1.1.1.",
    "1.11.1",
    "1.....",
    "",
    "1111.",
    "1..1.",
    "1.11.",
];
const GUESTS: &[&str] = &[
    "1...1",
    ".111.",
    "1.1.1",
    "11111",
    ".1.1.",
    "",
    "111",
    "1.1",
    "1.1",
];

/// One row of a drawing along the middle of a face, as many as go on it whole, in the largest size there is room for.
/// `gap` is how many there may be at the most, if it is anything.
fn fitted(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under) || q.h < 4 {
        return skin::LEAVE;
    }
    let Some(rows) = k.rows.split(|r| r.is_empty()).find(|r| r.len() as i32 + (r.len() > 3) as i32 <= q.h) else { return skin::LEAVE };
    let (w, h) = (rows[0].len() as i32, rows.len() as i32);
    let n = (q.w / w).min(if k.gap >= 1.0 { k.gap as i32 } else { 99 });
    let (x, y) = (q.u - (q.w - n * w) / 2, q.v - (q.h - h) / 2);
    if n < 1 || x < 0 || x >= n * w || y < 0 || y >= h {
        return skin::LEAVE;
    }
    match rows[y as usize].as_bytes()[(x % w) as usize] { b'1' => skin::ONE, b'2' => skin::TWO, _ => skin::LEAVE }
}
/// What one sees on the screen of the thing one tests the others with: up, along, down, along.
fn square_wave(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under | Facing::Upper | Facing::Lower) || q.h < 4 || q.w < 6 {
        return skin::LEAVE;
    }
    let n = k.size as i32;
    let (high, from) = (q.h.min(4) - 1, (q.h - q.h.min(4)) / 2);
    let (x, v) = (q.s.rem_euclid(n * 2), q.v - from);
    skin::one((0..=high).contains(&v) && (x % n == 0 || v == if x < n { 0 } else { high }))
}
/// Traces on a board: dead straight, seven squares and one to spare, with a pad of the second colour at either end. One row of
/// them, or two where the face has room, and then the lower ones begin where the upper ones are half way.
fn traces(_: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under) || q.h < 3 || q.w < 5 {
        return skin::LEAVE;
    }
    let lane = |v: i32, late: i32| match (q.u + late).rem_euclid(8) { _ if q.v != v => skin::LEAVE, 7 => skin::LEAVE, 0 | 6 => skin::TWO, _ => skin::ONE };
    if q.h < 6 { lane(q.h / 2, 0) } else if q.v < q.h / 2 { lane(1, 0) } else { lane(q.h - 2, 4) }
}
/// A key pattern where a face has room for one, and where it has not, an edge of the same gold.
fn fretted(k: &Skin, q: &Spot) -> Ink {
    if q.h >= 4 { fitted(k, q) } else { skin::one(q.v == 0 && q.w > 5 && matches!(q.way, Facing::Side | Facing::Upper)) }
}
/// Barrier tape, red and white, once round the whole of it, `lean` of its length.
fn barrier(k: &Skin, q: &Spot) -> Ink {
    if (q.along - k.at).abs() > k.lean * 0.5 { skin::LEAVE } else { hands_off(&Skin { at: 0.0, ..*k }, q) }
}
fn all_of_it(_: &Skin, _: &Spot) -> Ink {
    skin::ONE
}
/// Lightning: it has to get from one end to the other, and does not go straight. Every `size` squares it thinks again.
fn lightning(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under) || q.h < 4 || q.w < 7 {
        return skin::LEAVE;
    }
    let n = k.size.max(2.0) as i32;
    let turn = |i: i32| { let r = q.luck(i, 71) * 0.4; (if i & 1 == 0 { r } else { 1.0 - r }) * (q.h - 1) as f32 };
    let at = |s: i32| { let (i, r) = (s.div_euclid(n), s.rem_euclid(n) as f32 / n as f32); (turn(i) + (turn(i + 1) - turn(i)) * r).round() as i32 };
    let (a, b) = (at(q.s), at(q.s + 1));
    // (from where it is to where it goes next, both ends of that, or it would only hang together by its corners)
    if (a.min(b)..=a.max(b)).contains(&q.v) { Ink(1, 1) } else { skin::LEAVE }
}
/// Tape, a turn of it here and a turn of it there.
fn taped(k: &Skin, q: &Spot) -> Ink {
    let n = (k.size + k.gap) as i32;
    skin::one((q.s + (k.at * 16.0) as i32).rem_euclid(n) < k.size as i32)
}
/// Stripes of both colours, but only from `at` of the way on: for the end that one had better not touch. At a slant where there
/// is room for a slant; on whatever is thin they are rings, or nobody could tell them from spots.
fn hands_off(k: &Skin, q: &Spot) -> Ink {
    let x = q.s + if q.h > 4 { q.t } else { 0 };
    if q.along < k.at { skin::LEAVE } else if x.rem_euclid((k.size + k.gap) as i32) < k.size as i32 { skin::ONE } else { skin::TWO }
}
/// Two tubes along the piece, one above the other; where there is only room for one, that.
fn tubing(_: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under | Facing::Lower) || q.h < 2 || q.w < 6 || q.u == 0 || q.u == q.w - 1 {
        return skin::LEAVE;
    }
    let top = if q.h > 4 { 1 } else { q.h / 2 };
    if q.v == top { skin::ONE } else if q.h > 4 && q.v == q.h - 2 { skin::TWO } else { skin::LEAVE }
}
/// Wide patches of one colour, and here and there a small one of the other on what is left.
fn pond(k: &Skin, q: &Spot) -> Ink {
    let big = skin::camo(k, q);
    if big != skin::LEAVE {
        return skin::ONE;
    }
    let (x, y) = (q.s + q.t.rem_euclid(2), q.t.div_euclid(2));
    if q.luck(x.div_euclid(3) + 500, y) < 0.10 { skin::TWO } else { skin::LEAVE }
}

/// One wide ring round the whole of it, `size` of its length, with a thin one of the second colour on either side.
fn banded(k: &Skin, q: &Spot) -> Ink {
    let x = (q.along - k.at).abs();
    if x < k.size * 0.5 { skin::ONE } else if x < k.size * 0.5 + 0.025 { skin::TWO } else { skin::LEAVE }
}
/// A thin line along everything that is long enough for one to be a line.
fn lined(_: &Skin, q: &Spot) -> Ink {
    skin::one(q.w > 6 && q.h > 1 && q.v == q.h / 2 && !matches!(q.way, Facing::End | Facing::Under))
}
/// A square of it round either end of every piece that is worth it.
fn bound(_: &Skin, q: &Spot) -> Ink {
    skin::one(q.w > 7 && q.h > 1 && (q.u == 0 || q.u == q.w - 1) && q.way != Facing::End)
}
/// What to draw in on this housing: its panels' paint, or the black, or white; never the copper, or one could not tell a line
/// from a coil.
fn second(l: &Look, d: &mut Dice) -> Mat {
    let far: Vec<Mat> = [l.wood, l.accent, l.dark, VENDING].into_iter().filter(|m| m.glow == 0.0 && l.metal.apart(m) > 0.15 && l.trim.apart(m) > 0.10).collect();
    if far.is_empty() { VENDING.toned(0.9, 1.0) } else { *d.pick(&far[..far.len().min(3)]) }
}

/// And for whatever may be seen from the other side of the street.
fn loud(l: &Look, d: &mut Dice) -> Mat {
    let far: Vec<Mat> = [VENDING_RED, VENDING, TEAL, SIGN_PINK, SIGNAL, EXPRESS_BLUE, SIGN_MINT, KOI_ORANGE].into_iter().filter(|m| [l.metal, l.wood, l.trim].iter().all(|o| o.apart(m) > 0.13)).collect();
    if far.is_empty() { VENDING_RED } else { *d.pick(&far) }
}

pub const COAT: Coat = Coat {
    book: &[
        Page { name: "keep back", weight: 1.4, least: 0, skin: |l, d| Skin::new(hands_off, l.dark, if l.metal.apart(&SIGNAL) < 0.14 { VENDING } else { SIGNAL }).size(2.0).gap(2.0).at(d.range(0.62, 0.76)).over(METAL | WOOD) },
        Page { name: "two colours", weight: 1.2, least: 0, skin: |l, d| { let m = second(l, d); Skin::new(skin::halves, m, m).lean(1.0).at(d.range(0.40, 0.60)).over(METAL) } },
        Page { name: "up to there", weight: 1.0, least: 0, skin: |l, d| { let m = second(l, d); Skin::new(skin::dip, m, l.dark).at(d.range(0.40, 0.55)).over(METAL) } },
        Page { name: "a band round it", weight: 1.0, least: 0, skin: |l, d| Skin::new(banded, second(l, d), l.dark).size(0.10).at(d.range(0.34, 0.66)).over(METAL | WOOD | DARK) },
        Page { name: "lined", weight: 1.1, least: 0, skin: |l, d| { let m = loud(l, d); Skin::new(lined, m, m).over(METAL | WOOD) } },
        Page { name: "bound at the ends", weight: 1.0, least: 1, skin: |l, d| { let m = loud(l, d); Skin::new(bound, m, m).over(METAL | WOOD) } },
        Page { name: "somebody else's magazine", weight: 1.2, least: 0, skin: |l, d| { let m = loud(l, d); Skin::new(all_of_it, m, m).over(METAL | DARK | WOOD).only(skin::slot(Slot::Mag) | skin::slot(Slot::Stock)) } },
        Page { name: "somebody else's barrel", weight: 0.9, least: 0, skin: |l, d| { let m = second(l, d); Skin::new(all_of_it, m, m).over(METAL).only(skin::slot(Slot::Barrel)) } },
        Page { name: "panels off the good one", weight: 1.0, least: 1, skin: |l, d| { let m = loud(l, d); Skin::new(all_of_it, m, m).over(WOOD) } },
        Page { name: "every other turn", weight: 1.0, least: 1, skin: |l, d| { let m = loud(l, d); Skin::new(skin::stripes, m, m).size(2.0).gap(2.0).over(TRIM) } },
        Page { name: "taped up", weight: 0.6, least: 0, skin: |l, d| Skin::new(taped, l.dark, l.dark).size(2.0).gap(d.range(8.0, 13.9).floor()).at(d.range(0.0, 1.0)).over(METAL | WOOD | TRIM) },
        Page { name: "square wave", weight: 0.6, least: 1, skin: |l, _| Skin::new(square_wave, l.glow, l.glow).size(4.0).over(METAL | WOOD) },
        Page { name: "guests from above", weight: 1.0, least: 2, skin: |l, _| Skin::new(fitted, l.glow, l.glow).rows(GUESTS).gap(1.0).over(METAL | DARK | WOOD).only(skin::slot(Slot::Frame) | skin::slot(Slot::Mag) | skin::slot(Slot::Stock)) },
        Page { name: "it is on", weight: 1.4, least: 2, skin: |l, _| Skin::new(tubing, l.glow, l.glow).over(METAL | WOOD) },
        Page { name: "struck", weight: 1.2, least: 3, skin: |l, d| Skin::new(lightning, l.glow, l.glow).size(d.range(3.0, 5.9)).over(METAL | WOOD) },
    ],
    marks: &[
        Stamp::drawn(BOLT).weight(1.4), Stamp::drawn(DANGER).weight(1.2), Stamp::drawn(SOCKET).weight(1.2), Stamp::drawn(ARROW), Stamp::drawn(SWITCH), Stamp::drawn(NOTICE).weight(1.2), Stamp::drawn(GUEST).least(1), Stamp::drawn(BATTERY),
        Stamp::words("100V", 'e').weight(0.9), Stamp::words("HV", 'e'), Stamp::words("ON", 'i').weight(0.8), Stamp::number(2, 'e').weight(1.2), Stamp::number(3, 'i').weight(0.9),
    ],
    laid: [8, 24, 46, 70, 88, 0],
    marked: [18, 42, 52, 60, 66, 0],
};

// ------------------------------------------------------------- finishes

/// Lathe grey and cream, and the best copper: how it stands in the works before anybody has asked for a colour.
pub fn coil_works(d: &mut Dice) -> Look {
    Look { metal: LATHE_GREY.toned(d.range(0.95, 1.08), 1.0), dark: CABLE_BLACK, trim: COPPER, wood: CREAM_PRIMER, wrap: CABLE_BLACK.toned(1.1, 1.0).weave(Weave::Check), blade: SILVER, accent: CELL_VIOLET, glow: WHITE_ARC, ..BARE }
}
/// The one everybody knows, and it is left as it is: nobody lays anything over it (a drawing of nothing), and there is no mark on it.
pub fn coil_and_drab(_: &mut Dice) -> Look {
    let plain = Skin::new(skin::nothing, HOUSING_DRAB, HOUSING_DRAB);
    Look { metal: HOUSING_DRAB, dark: PRONG_BLACK, trim: WINDING, wood: CUPBOARD, wrap: CUPBOARD.toned(1.05, 1.0), blade: SILVER, accent: CHARGE, glow: PILOT, skin: [plain, Skin::none()], mark: Some(Stamp::drawn(&[])), ..BARE }
}
/// The same housing off the second line, a little browner; its doors are off something else, and it did not come with them.
pub fn second_hand_drab(d: &mut Dice) -> Look {
    let m = HOUSING_DRAB.turned(d.range(-10.0, 12.0)).toned(d.range(0.88, 1.0), 1.05);
    let door = *d.pick(&[TOWER_RED.toned(0.86, 0.72), EXPRESS_BLUE.toned(0.9, 0.62), CREAM_PRIMER, TEAL.toned(0.85, 0.7)]);
    Look { metal: m, dark: PRONG_BLACK, trim: TURNED_STEEL, wood: door, wrap: PRONG_BLACK.weave(Weave::Check), blade: SILVER, accent: CELL_VIOLET, glow: *d.pick(&[PILOT, STANDBY, WHITE_ARC]), ..BARE }
}
pub fn site_yellow(d: &mut Dice) -> Look {
    Look { metal: DIGGER_YELLOW.toned(d.range(0.92, 1.05), 0.95), dark: PRONG_BLACK, trim: TURNED_STEEL, wood: CABINET_GREY.toned(0.72, 0.8), wrap: PRONG_BLACK.toned(1.1, 1.0).weave(Weave::Ribs), blade: STEEL, accent: KOI_ORANGE, glow: STANDBY, ..BARE }
}
/// White above, and the colour of whatever it sold below: something cold, or coffee, which comes out warm.
pub fn vending_machine_white(d: &mut Dice) -> Look {
    let (c, lit) = if d.chance(0.6) { (VENDING_RED, NEON_CYAN) } else { (CAPSULE_BROWN.toned(0.95, 1.15), STANDBY) };
    let foot = Skin::new(skin::dip, c, c).at(d.range(0.36, 0.48)).over(METAL);
    Look { metal: VENDING, dark: CABLE_BLACK, trim: SIGN_CHROME, wood: c, wrap: CABLE_BLACK, blade: SILVER, accent: c.toned(1.15, 1.1), glow: lit, skin: [foot, Skin::none()], ..BARE }
}
pub fn pink_sign(d: &mut Dice) -> Look {
    Look { metal: AUBERGINE.turned(d.range(-14.0, 10.0)), dark: CABLE_BLACK, trim: ROSE, wood: SIGN_PINK, wrap: CABLE_BLACK, blade: SILVER, accent: CELL_VIOLET.turned(24.0), glow: NEON_PINK, ..BARE }
}
pub fn green_sign(d: &mut Dice) -> Look {
    Look { metal: SIGN_GREEN.turned(d.range(-10.0, 14.0)).toned(1.05, 1.0), dark: CABLE_BLACK.toned(0.9, 1.0), trim: GATE_GOLD, wood: SIGN_MINT, wrap: CABLE_BLACK, blade: SILVER, accent: EARTH_GREEN, glow: NEON_GREEN, ..BARE }
}
/// Night blue, and round it the one stripe by which one finds the machine again in the dark.
pub fn night_arcade(d: &mut Dice) -> Look {
    let art = Skin::new(banded, SIGNAL, SIGN_PINK).size(d.range(0.05, 0.08)).at(d.range(0.30, 0.66)).over(METAL | WOOD);
    Look { metal: INDIGO.turned(d.range(-14.0, 14.0)), dark: CABLE_BLACK, trim: SIGN_PINK, wood: TEAL.turned(d.range(-10.0, 10.0)), wrap: INDIGO.toned(1.25, 0.9).weave(Weave::Check), blade: SIGN_CHROME, accent: SIGNAL, glow: if d.chance(0.6) { NEON_PINK } else { NEON_CYAN }, skin: [art, Skin::none()], ..BARE }
}
/// Red and gold, and on whatever is black the pattern of thunder. Somebody hangs a lantern in front.
pub fn thunder_gate(d: &mut Dice) -> Look {
    let fret = Skin::new(fretted, GATE_GOLD, GATE_GOLD).gap(0.0).rows(NOODLE).over(WOOD | DARK).only(skin::slot(Slot::Frame) | skin::slot(Slot::Mag) | skin::slot(Slot::Barrel));
    Look { metal: TOWER_RED.turned(d.range(-4.0, 6.0)), dark: PIANO_BLACK, trim: GATE_GOLD, wood: PIANO_BLACK.toned(1.1, 1.0), wrap: RAY, blade: SILVER, accent: CREAM_PRIMER.toned(1.08, 1.0), glow: STANDBY, skin: [fret, Skin::none()], ..BARE }
}
/// White, on a bank of violet cloud, and struck from one end to the other. In gold, of course.
pub fn white_thunder(d: &mut Dice) -> Look {
    let bank = Skin::new(skin::dip, THUNDERCLOUD, THUNDERCLOUD).at(d.range(0.26, 0.36)).over(METAL);
    let strike = Skin::new(lightning, GATE_GOLD, GATE_GOLD).size(d.range(3.0, 5.0)).over(METAL);
    Look { metal: THUNDER_WHITE, dark: THUNDERCLOUD.toned(0.72, 0.8), trim: GATE_GOLD, wood: THUNDERCLOUD, wrap: THUNDERCLOUD.toned(0.9, 0.9).weave(Weave::Check), blade: SILVER, accent: CELL_VIOLET, glow: WHITE_ARC, skin: [bank, strike], ..BARE }
}
/// Nearly black, and two tubes along it: one follows them home.
pub fn midnight_alley(d: &mut Dice) -> Look {
    let (a, b) = if d.chance(0.5) { (NEON_PINK, NEON_CYAN) } else { (NEON_CYAN, NEON_PINK) };
    Look { metal: PIANO_BLACK.toned(1.32, 1.4), dark: CABLE_BLACK.toned(0.6, 0.6), trim: TURNED_STEEL, wood: AUBERGINE.toned(1.35, 1.05), wrap: CABLE_BLACK, blade: SIGN_CHROME, accent: SIGN_PINK, glow: a, skin: [Skin::new(tubing, a, b).over(METAL), Skin::none()], ..BARE }
}
/// Open at four in the morning.
pub fn corner_shop(d: &mut Dice) -> Look {
    let (a, b) = *d.pick(&[(TEAL, VENDING_RED), (TEAL, KOI_ORANGE), (EARTH_GREEN, SIGN_PINK)]);
    let bands = Skin::new(skin::line, a, b).size(1.0).gap(1.0).at(0.34).over(METAL);
    Look { metal: VENDING.toned(0.98, 0.6), dark: CABLE_BLACK, trim: b, wood: a, wrap: CABLE_BLACK, blade: SILVER, accent: a, glow: WHITE_ARC, skin: [bands, Skin::none()], ..BARE }
}
/// The dullest green there is, and yellow and black where it stops being dull.
pub fn substation(d: &mut Dice) -> Look {
    let bars = Skin::new(hands_off, PRONG_BLACK, SIGNAL).size(2.0).gap(2.0).at(d.range(0.62, 0.72)).over(METAL | WOOD);
    Look { metal: TRANSFORMER.toned(d.range(0.92, 1.06), 1.0), dark: PRONG_BLACK, trim: TIN_LEAD.toned(0.92, 0.8), wood: CABINET_GREY.toned(1.45, 0.8), wrap: PRONG_BLACK, blade: STEEL, accent: SIGNAL, glow: WHITE_ARC, skin: [bars, Skin::none()], ..BARE }
}
/// White, and one line from end to end. It has not been late since 1964.
pub fn first_express(d: &mut Dice) -> Look {
    let c = EXPRESS_BLUE.turned(d.range(-14.0, 8.0));
    let one = Skin::new(skin::line, c, c).size(2.0).gap(0.0).at(0.5).over(METAL);
    Look { metal: VENDING.toned(1.03, 0.7), dark: CABINET_GREY.toned(0.62, 1.0), trim: SIGN_CHROME.toned(0.9, 1.0), wood: c, wrap: CABINET_GREY.toned(0.7, 1.0), blade: SILVER, accent: c, glow: WHITE_ARC, skin: [one, Skin::none()], ..BARE }
}
/// It has come up to be fed.
pub fn koi(d: &mut Dice) -> Look {
    let fish = Skin::new(pond, KOI_ORANGE.turned(d.range(-10.0, 6.0)), PIANO_BLACK).size(d.range(4.0, 6.9)).gap(d.range(0.52, 0.68)).over(METAL);
    Look { metal: VENDING.stained(0xFFF2DE, 0.35), dark: PIANO_BLACK, trim: GATE_GOLD, wood: KOI_ORANGE.toned(0.96, 1.0), wrap: PIANO_BLACK, blade: SILVER, accent: TOWER_RED, glow: STANDBY, skin: [fish, Skin::none()], ..BARE }
}
/// It comes in from the front, and one can smell it.
pub fn storm_front(d: &mut Dice) -> Look {
    let dark = INDIGO.toned(0.95, 0.7).turned(d.range(-8.0, 8.0));
    let cloud = Skin::new(skin::fade, dark, dark).size(6.0).at(d.range(0.44, 0.58)).over(METAL | WOOD);
    Look { metal: CABINET_GREY.toned(1.38, 1.0), dark: CABLE_BLACK, trim: SIGNAL, wood: CABINET_GREY.toned(0.85, 1.0), wrap: CABLE_BLACK, blade: SILVER, accent: CELL_VIOLET, glow: WHITE_ARC, skin: [cloud, Skin::none()], ..BARE }
}
/// Wipe-clean, sleeps one.
pub fn capsule_hotel(d: &mut Dice) -> Look {
    Look { metal: CAPSULE_BEIGE.turned(d.range(-6.0, 6.0)), dark: CAPSULE_BROWN.toned(0.72, 0.9), trim: KOI_ORANGE.toned(0.92, 0.85), wood: CAPSULE_BROWN.toned(1.1, 1.0), wrap: CAPSULE_BROWN, blade: SILVER, accent: BROWN_GLASS, glow: LAMP, ..BARE }
}
/// Up to the shoulder, and then the paint was finished.
pub fn maintenance_green(d: &mut Dice) -> Look {
    let wall = Skin::new(skin::dip, CREAM_PRIMER, MAINTENANCE.toned(0.6, 1.0)).lean(-1.0).at(d.range(0.30, 0.42)).over(METAL);
    Look { metal: MAINTENANCE.toned(d.range(0.92, 1.02), 1.0), dark: PRONG_BLACK, trim: CABINET_GREY.toned(0.8, 0.8), wood: CREAM_PRIMER, wrap: PRONG_BLACK, blade: STEEL, accent: VENDING_RED, glow: PILOT, skin: [wall, Skin::none()], ..BARE }
}
/// Everybody has to do one.
pub fn all_night_karaoke(d: &mut Dice) -> Look {
    let hearts = Skin::new(fitted, VENDING, VENDING).rows(HEARTS).gap(3.0).over(METAL);
    Look { metal: BUBBLEGUM.turned(d.range(-8.0, 10.0)), dark: AUBERGINE.toned(0.85, 0.9), trim: GATE_GOLD, wood: *d.pick(&[TEAL, AUBERGINE.toned(1.3, 1.1), SIGN_MINT]), wrap: AUBERGINE, blade: SIGN_CHROME, accent: TEAL, glow: NEON_CYAN, skin: [hearts, Skin::none()], ..BARE }
}
/// Everything that ought to be inside it, outside.
pub fn printed_circuit(d: &mut Dice) -> Look {
    let etched = Skin::new(traces, GATE_GOLD, TIN_LEAD).over(METAL);
    Look { metal: BOARD_GREEN.turned(d.range(-8.0, 8.0)), dark: CABLE_BLACK, trim: TIN_LEAD, wood: CABLE_BLACK.toned(1.25, 0.8), wrap: CABLE_BLACK, blade: SILVER, accent: GATE_GOLD, glow: RED_EYE, skin: [etched, Skin::none()], ..BARE }
}
/// A notice says that somebody has been told, and there is tape round it until he comes.
pub fn out_of_order(d: &mut Dice) -> Look {
    let tape = Skin::new(barrier, VENDING_RED, VENDING).size(2.0).gap(2.0).lean(0.15).at(d.range(0.42, 0.62)).over(METAL | WOOD);
    Look { metal: CABINET_GREY.toned(d.range(1.12, 1.26), 0.7), dark: PRONG_BLACK, trim: TIN_LEAD.toned(1.08, 0.7), wood: CABINET_GREY.toned(0.78, 0.6), wrap: PRONG_BLACK, blade: STEEL, accent: VENDING_RED, glow: STANDBY, skin: [tape, Skin::none()], mark: Some(Stamp::drawn(CROSS)), ..BARE }
}
/// Green and yellow: the one wire nobody is supposed to cut.
pub fn earth_wire(d: &mut Dice) -> Look {
    let wire = Skin::new(skin::stripes, EARTH_GREEN.toned(d.range(0.85, 1.0), 1.0), EARTH_GREEN).size(2.0).gap(2.0).at(d.range(0.0, 1.0)).over(TRIM);
    Look { metal: CABLE_BLACK.toned(1.35, 0.8), dark: CABLE_BLACK.toned(0.75, 0.8), trim: SIGNAL.toned(1.05, 1.1), wood: EARTH_GREEN.toned(0.84, 0.9), wrap: CABLE_BLACK, blade: SILVER, accent: EARTH_GREEN, glow: PILOT, skin: [wire, Skin::none()], ..BARE }
}
/// Every light in the ward went out, bar one, and what is wound round it is still hot. (Nothing is laid over this one either: a
/// blue stock would give it away.)
pub fn blackout(_: &mut Dice) -> Look {
    let plain = Skin::new(skin::nothing, BLACKOUT_BLACK, BLACKOUT_BLACK);
    Look { metal: BLACKOUT_BLACK.toned(1.15, 0.8), dark: BLACKOUT_BLACK.toned(0.72, 0.6), trim: VENDING_RED.toned(0.78, 0.95), wood: BLACKOUT_BLACK.toned(1.6, 0.8), wrap: BLACKOUT_BLACK.weave(Weave::Pebble), blade: TURNED_STEEL, accent: VENDING_RED, glow: RED_EYE, skin: [plain, Skin::none()], ..BARE }
}
/// For those who say that one can hear the difference.
pub fn gold_contacts(d: &mut Dice) -> Look {
    let fine = Skin::new(skin::corners, GATE_GOLD, GATE_GOLD).size(2.0).over(METAL | WOOD);
    Look { metal: PIANO_BLACK.turned(d.range(-20.0, 20.0)).toned(1.3, 1.1), dark: PIANO_BLACK.toned(0.75, 0.6), trim: GATE_GOLD.toned(1.04, 1.0), wood: *d.pick(&[THUNDER_WHITE, VENDING_RED.toned(0.8, 0.9), CHERRY]), wrap: PIANO_BLACK, blade: GATE_GOLD, accent: THUNDER_WHITE, glow: LAMP, skin: [fine, Skin::none()], ..BARE }
}
