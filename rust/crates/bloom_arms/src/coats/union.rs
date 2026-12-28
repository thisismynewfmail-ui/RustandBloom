//! Union Arms: what the police have, and what the war left over. What it paints with.
//!
//! Off `concept_rifle_00` and `concept_tomygun_00`: a quilt of grey iron and brown iron, a barrel that hands have rubbed pale, walnut that
//! is red where the light is and black where it is not. The rest is what a ministry can think of: everything it owns is painted,
//! numbered, repainted, and stencilled in a third colour that can be read across a yard. That third colour is the accent, always.

use super::*;
use crate::paint::Facing;

mats! {
    /// six greys and browns off the two pictures of police guns
    SERVICE_IRON "service iron" [0x221E1C, 0x2F2A27, 0x3D3632, 0x4C433D, 0x5B514A, 0x6B6058], fall(0.4), grain(0.95), clump(1.6), belly(1.0), fleck((0x474747, 0.26));
    /// the same where sleeves and holsters have been at it
    SERVICE_PALE "worn bright" [0x453B34, 0x574C43, 0x6A5D54, 0x7E6F64, 0x928175, 0xA69487], fall(0.5), clump(2.0), belly(1.4), fleck((0x7A7570, 0.18)), sheen(0.5);
    SERVICE_BLACK "stove black" [0x141211, 0x1C1A19, 0x252322, 0x2E2C2A, 0x383533, 0x433F3D], fall(0.45), clump(1.8), fleck((0x26282C, 0.18));
    SERVICE_WOOD "service walnut" [0x21130D, 0x301A12, 0x3D2418, 0x4B2F1F, 0x5A3B27, 0x6B4831], fall(0.45), grain(1.0), clump(1.8), belly(1.2), fleck((0x4A2118, 0.34)), sheen(0.15);
    /// the redder end of the same plank, cut in squares for the hand
    SERVICE_CHEQUER "service walnut, cut" [0x220F0E, 0x2F1614, 0x3C1E1A, 0x4A2820, 0x593228, 0x6A3F31], fall(0.35), grain(0.6), weave(Weave::Check), fleck((0x492B1E, 0.3)), sheen(0.15);
    SERVICE_EDGE "bayonet steel" [0x383431, 0x4B4540, 0x5D5753, 0x706A66, 0x83807C, 0x989590], fall(0.6), clump(2.6), belly(1.6), sheen(0.6);
    SERVICE_BRASS "cartridge brass" [0x5C3D23, 0x74522A, 0x8D6731, 0xA57E3D, 0xBC9650, 0xD3AF63], fall(0.75), grain(0.95), belly(0.9), sheen(0.65);
    /// zinc phosphate: grey with a breath of green in it, and as dull as Tuesday
    SERVICE_GREY "grey phosphate" [0x3C4139, 0x4B5147, 0x5B6156, 0x6B7265, 0x7C8375, 0x8E9586], fall(0.4), grain(0.95), clump(2.0), belly(0.9), fleck((0x6E6A5C, 0.12)), sheen(0.22);
    /// what comes out of a mould, and goes back into it when it is broken
    POLYMER "issue polymer" [0x131418, 0x1B1D22, 0x24262C, 0x2D3037, 0x373B42, 0x41454E], fall(0.4), grain(0.8), belly(1.2), edge(0.6), sheen(0.22);
    GRAPHITE "graphite polymer" [0x2B2E33, 0x383B41, 0x454950, 0x53575F, 0x61666E, 0x6F757E], fall(0.4), grain(0.8), belly(1.2), edge(0.5), sheen(0.22);
    SERVICE_OLIVE "olive paint" [0x232A14, 0x303A1B, 0x3E4B22, 0x4E5C2B, 0x606D37, 0x727E43], fall(0.45), clump(2.0), grain(0.95), fleck((0x5F5A2E, 0.12)), sheen(0.2);
    WEBBING "webbing" [0x423E26, 0x544F2F, 0x686139, 0x7B7347, 0x8F865B, 0xA3996E], fall(0.3), grain(0.4), weave(Weave::Pebble), sheen(0.05);
    LEAF_GREEN "leaf green" [0x213418, 0x2E451E, 0x3B5624, 0x4B682E, 0x5D793B, 0x708B48], fall(0.4), grain(0.8), sheen(0.2);
    FIELD_BROWN "field brown" [0x342215, 0x452D1C, 0x573922, 0x67472A, 0x775534, 0x87643E], fall(0.4), grain(0.8), sheen(0.2);
    SERVICE_SAND "sand paint" [0x82623E, 0x947449, 0xA68656, 0xB89966, 0xC8AD7C, 0xD9C191], fall(0.4), clump(2.0), grain(0.95), sheen(0.2);
    SAND_BROWN "tan paint" [0x4E3824, 0x5E452C, 0x6F5335, 0x7F6140, 0x8F714B, 0x9E8157], fall(0.4), clump(2.0), grain(0.95), sheen(0.2);
    /// the floor of a lake that was there before the war
    SALT_PAN "salt pan" [0x9C907E, 0xAEA18E, 0xBFB29F, 0xCFC3B0, 0xDED3C2, 0xECE3D4], fall(0.4), grain(0.8), sheen(0.2);
    RED_DUST "red dust" [0x7A4630, 0x8D553B, 0x9F6448, 0xB07457, 0xC08668, 0xCE987B], fall(0.4), grain(0.8), sheen(0.2);
    SERVICE_BLUE "riot blue" [0x111D3C, 0x182C54, 0x203B6E, 0x2A4C84, 0x395E95, 0x4870A7], fall(0.55), clump(2.0), grain(0.8), belly(1.3), edge(0.6), sheen(0.45);
    MIDNIGHT "midnight blue" [0x0F1632, 0x182248, 0x212F5F, 0x2C3E74, 0x394D87, 0x465D9B], fall(0.6), grain(0.8), belly(1.5), edge(0.7), sheen(0.6);
    SERVICE_WHITE "whitewash" [0x91959D, 0xA3A7AC, 0xB6B8BA, 0xC9CAC9, 0xDCDCD8, 0xF0EFE8], fall(0.45), clump(1.8), grain(0.95), edge(0.4), sheen(0.22);
    /// the grey of a building that has a queue in it
    CITY_GREY "city grey" [0x5A5E64, 0x6B6F75, 0x7C8187, 0x8E9398, 0xA1A5AA, 0xB4B8BC], fall(0.4), grain(0.8), sheen(0.22);
    HAZE_GREY "haze grey" [0x3A4A54, 0x4A5D69, 0x5A717F, 0x6C8693, 0x829AA6, 0x97AFB9], fall(0.45), grain(0.8), belly(1.2), sheen(0.3);
    LOCKER_RUST "rust from a locker" [0x4A2012, 0x5E2B17, 0x73381D, 0x874625, 0x975730, 0xA9693B], fall(0.4), grain(0.8), weave(Weave::Rot), sheen(0.05);
    /// the coat that goes on under the coat
    RED_OXIDE "red oxide" [0x55251C, 0x6B3024, 0x813B2C, 0x954938, 0xA65B47, 0xB76D56], fall(0.35), grain(0.8), belly(0.9), sheen(0.05);
    PARADE_NICKEL "parade nickel" [0x393D47, 0x575B65, 0x767C85, 0x989EA5, 0xBCC1C6, 0xE2E5E8], fall(0.8), grain(0.8), clump(2.6), belly(1.4), sheen(0.95);
    MESS_SILVER "mess silver" [0x575245, 0x726C5C, 0x8E8775, 0xAAA38F, 0xC7C0AC, 0xE4DECA], fall(0.7), grain(0.8), clump(2.4), belly(1.3), sheen(0.85);
    PARADE_RED "parade red" [0x4A0C10, 0x640D12, 0x7F0C12, 0x971918, 0xAB2D23, 0xC03F2E], fall(0.55), grain(0.8), belly(1.3), edge(0.7), sheen(0.45);
    ENGINE_RED "fire engine red" [0x601011, 0x7C1313, 0x9A1513, 0xB3241B, 0xC83C2A, 0xDC5239], fall(0.5), grain(0.8), belly(1.3), edge(0.7), sheen(0.45);
    CAB_YELLOW "cab yellow" [0x965D1F, 0xA9711A, 0xBD860F, 0xCF9C1A, 0xDFB334, 0xEFCB4A], fall(0.45), grain(0.8), belly(1.1), sheen(0.4);
    CONE_ORANGE "cone orange" [0x903210, 0xA9410D, 0xC35008, 0xD86516, 0xE67F2E, 0xF49842], fall(0.45), grain(0.8), belly(1.1), sheen(0.3);
    /// for people who stand in the road
    VEST_YELLOW "vest yellow" [0x859300, 0x97A700, 0xAABC00, 0xBFCF2F, 0xD6E262, 0xEEF48A], fall(0.28), grain(0.8), sheen(0.2);
    /// so that nobody mistakes it for one that works
    DRILL_BLUE "drill blue" [0x154070, 0x1B558C, 0x216BA9, 0x3681BF, 0x5598CF, 0x73AFDE], fall(0.45), grain(0.8), belly(1.2), edge(0.5), sheen(0.3);
    CANTEEN_CREAM "canteen enamel" [0xA1916C, 0xB2A37F, 0xC3B591, 0xD5C8A7, 0xE5DBBF, 0xF6EED8], fall(0.5), grain(0.8), edge(0.5), sheen(0.45);
    BAIZE "green baize" [0x0C2E20, 0x123F2B, 0x185138, 0x256345, 0x367554, 0x478763], fall(0.3), grain(0.8), sheen(0.05);
    HIGH_POLISH "polished walnut" [0x3B190C, 0x552512, 0x703118, 0x8A4121, 0xA1552D, 0xB8683A], fall(0.5), belly(1.4), weave(Weave::Grain), sheen(0.55);
    /// brown card, brown paper, brown string
    BUFF_CARD "buff card" [0x7E6844, 0x92794F, 0xA68B5A, 0xB89E6B, 0xC9B180, 0xD9C696], fall(0.25), grain(0.8), sheen(0.05);
    GAS_FLAME "blue flame" [0x415BB3, 0x4169DA, 0x457CEE, 0x5A93EE, 0x80A8DA, 0xA8B9C6], glow(0.9);
}

// ------------------------------------------------------------- patterns

/// What a pattern of ours may go over: whatever is long. A band that runs on across a magazine, a grip and a pair of sights is not
/// a band any more, it is a mess.
const LONG: u16 = skin::slot(Slot::Frame) | skin::slot(Slot::Barrel) | skin::slot(Slot::Muzzle) | skin::slot(Slot::Stock) | skin::slot(Slot::Under);
/// Receiver, barrel and stock.
const BODY: u16 = skin::slot(Slot::Frame) | skin::slot(Slot::Barrel) | skin::slot(Slot::Stock);

/// How many whole squares past `at` of the way on it is: the same count on every face, so that a ring is a ring all the way round.
fn past(q: &Spot, at: f32) -> i32 {
    ((q.along - at) * (q.s as f32 + 0.5) / q.along.max(0.001)).floor() as i32
}
fn drawn(c: Option<&u8>) -> Ink {
    match c { Some(b'1') => skin::ONE, Some(b'2') => skin::TWO, _ => skin::LEAVE }
}
/// Rings, spelt out in one row of letters that begins `at` of the way on.
fn ringed(k: &Skin, q: &Spot) -> Ink {
    let x = past(q, k.at);
    // (what only hangs there goes without)
    if x < 0 || q.slot == Slot::Under && q.up < 0.5 { skin::LEAVE } else { drawn(k.rows[0].as_bytes().get(x as usize)) }
}
/// The same row over and over, from `at` of the way to the end.
fn ringed_on(k: &Skin, q: &Spot) -> Ink {
    let (x, row) = (past(q, k.at), k.rows[0].as_bytes());
    if x < 0 { skin::LEAVE } else { drawn(row.get(x as usize % row.len())) }
}
/// Rows of squares along the middle of everything that has a flank: whoever sees it knows who is coming.
fn beat(k: &Skin, q: &Spot) -> Ink {
    if q.side == 0 || q.w < 6 || q.h < 4 {
        return skin::LEAVE;
    }
    let rows = if q.h < 6 { 2 } else { 3 };
    let v = q.v - ((q.h - rows) as f32 * k.at).round() as i32;
    if !(0..rows).contains(&v) { skin::LEAVE } else if (q.s.div_euclid(k.size as i32) + v) & 1 == 0 { skin::ONE } else { skin::TWO }
}
/// Two rows of large squares, one above the other, wherever one looks: the upper row on whatever faces up, the lower on whatever faces down.
fn cake(k: &Skin, q: &Spot) -> Ink {
    use Facing::*;
    if q.slot == Slot::Sight {
        return skin::LEAVE;
    }
    let row = match q.way { Top | Upper => 0, Lower | Under => 1, _ => (q.v * 2 >= q.h) as i32 };
    skin::one((q.s.div_euclid(k.size as i32) + row) & 1 == 0)
}
/// A chequered band right round it, `size` squares long, of squares two to a side.
fn chequered_band(k: &Skin, q: &Spot) -> Ink {
    let x = past(q, k.at);
    let row = match q.way { Facing::Top | Facing::Upper => 0, Facing::Lower | Facing::Under => 1, _ if q.h > 5 => q.v / 2, _ => (q.v * 2 >= q.h) as i32 };
    if !(0..k.size as i32).contains(&x) { skin::LEAVE } else if (x / 2 + row) & 1 == 0 { skin::ONE } else { skin::TWO }
}
/// A sash: one stripe, `size` squares broad, that goes over the middle on the slant, a square along for every square up.
fn sash(k: &Skin, q: &Spot) -> Ink {
    skin::one((0..k.size as i32).contains(&(past(q, k.at) + k.lean as i32 * q.t)))
}
/// In front of `at` it is the first colour, and where that begins there is a ring of the second.
fn front_half(k: &Skin, q: &Spot) -> Ink {
    let x = past(q, k.at);
    if x > 0 { skin::ONE } else if x == 0 { skin::TWO } else { skin::LEAVE }
}
/// Both ends of it, `size` squares in from the back and as many as `gap` from the front.
fn both_ends(k: &Skin, q: &Spot) -> Ink {
    skin::one(q.s < k.size as i32 || past(q, 1.0) >= -(k.gap as i32))
}
/// A line along every long flank, `at` of the way down it, and along the shoulder of whatever is round.
fn along_the_flank(k: &Skin, q: &Spot) -> Ink {
    skin::one(q.w > 6 && match q.way { Facing::Side => q.h > 2 && q.v == ((q.h - 1) as f32 * k.at).round() as i32, Facing::Upper => q.v == q.h - 1, _ => false })
}
/// Notches in a row under the upper edge, in fives, from the back on.
fn notches(_: &Skin, q: &Spot) -> Ink {
    skin::one(q.side != 0 && q.way == Facing::Side && q.w > 7 && q.h > 4 && (1..3).contains(&q.v) && (1..q.w - 1).contains(&q.u) && q.u & 1 == 1 && q.u % 12 < 10)
}
/// A frieze, but only where there is room for two of it, or it is no pattern but a stain; the rest gets ferrules.
fn chased(k: &Skin, q: &Spot) -> Ink {
    let one = k.rows[0].len() as i32 + k.gap as i32;
    if q.side == 0 || q.w < one * 2 + 1 || q.h < 4 { ferrules(k, q) } else { skin::frieze(k, q) }
}
/// A ring of the first colour round both ends of every length of metal.
fn ferrules(_: &Skin, q: &Spot) -> Ink {
    skin::one(q.w > 5 && q.way != Facing::End && (q.u == 0 || q.u == q.w - 1))
}
/// Piping, on faces that are large enough to have a middle as well, and ferrules on the others.
fn piped(k: &Skin, q: &Spot) -> Ink {
    if q.w < 8 || q.h < 5 { ferrules(k, q) } else { skin::piping(k, q) }
}

const KEY: &[&str] = &["111.", "1.1.", "1.11"];
const PORTCULLIS: &[&str] = &["1.1.", "1111", "1.1."];

// ------------------------------------------------------------- marks

const STAR: &[&str] = &[
    "...w...",
    "...w...",
    "wwwwwww",
    ".wwwww.",
    "..www..",
    ".ww.ww.",
    ".w...w.",
];
const BADGE: &[&str] = &[
    "w..w..w",
    "wwwwwww",
    "wu...uw",
    "wu.w.uw",
    "wu...uw",
    ".wu.uw.",
    "..www..",
];
const STRIPES: &[&str] = &[
    "...w...",
    "..www..",
    ".ww.ww.",
    "ww.w.ww",
    "..www..",
    ".ww.ww.",
    "ww...ww",
];
const EYE_OF: &[&str] = &[
    "..wwwww..",
    ".w..#..w.",
    "w..###..w",
    ".w..#..w.",
    "..wwwww..",
];
const THIS_WAY: &[&str] = &[
    "....w..",
    "....ww.",
    "wwwwwww",
    "....ww.",
    "....w..",
];
const BARCODE: &[&str] = &[
    "w.ww.w.w.ww",
    "w.ww.w.w.ww",
    "w.ww.w.w.ww",
    "w.ww.w.w.ww",
];
const PASSED: &[&str] = &[
    "......w",
    ".....ww",
    "w...ww.",
    "ww.ww..",
    ".www...",
    "..w....",
];
const CUFFS: &[&str] = &[
    ".ww...ww.",
    "w..w.w..w",
    "w..www..w",
    "w..w.w..w",
    ".ww...ww.",
];
const PADLOCK: &[&str] = &[
    ".www.",
    ".w.w.",
    "wwwww",
    "ww#ww",
    "ww#ww",
    "vvvvv",
];

pub const COAT: Coat = Coat {
    book: &[
        Page { name: "three rings", weight: 1.2, least: 0, skin: |l, d| Skin::new(ringed, l.accent, l.accent).rows(&["1.1.1"]).at(*d.pick(&[0.14, 0.60, 0.74])).over(METAL | DARK | TRIM | WOOD).only(LONG) },
        Page { name: "the squares", weight: 1.4, least: 1, skin: |l, d| Skin::new(beat, SERVICE_WHITE, *d.pick(&[l.dark, SERVICE_BLUE, SERVICE_BLACK])).size(2.0).at(0.4).over(METAL | WOOD).only(BODY) },
        Page { name: "a white band", weight: 1.2, least: 0, skin: |_, d| Skin::new(ringed, SERVICE_WHITE, SERVICE_BLACK).rows(&["21112"]).at(*d.pick(&[0.16, 0.60, 0.72])).over(METAL | DARK | TRIM | WOOD).only(LONG) },
        Page { name: "in their colour", weight: 1.2, least: 0, skin: |l, d| Skin::new(ringed, l.accent, l.accent).rows(*d.pick(&[&["111"], &["1111"]])).at(*d.pick(&[0.10, 0.64, 0.78])).over(METAL | DARK | TRIM | WOOD).only(LONG) },
        Page { name: "keep clear", weight: 1.0, least: 0, skin: |l, _| Skin::new(ringed_on, l.accent, SERVICE_BLACK).rows(&["1122"]).at(0.78).over(METAL | DARK | TRIM).only(LONG) },
        Page { name: "rings, one for each", weight: 0.9, least: 1, skin: |l, d| Skin::new(ringed_on, l.accent, l.accent).rows(*d.pick(&[&["1..."], &["1...."]])).at(0.5).over(METAL | TRIM).only(skin::slot(Slot::Barrel)) },
        Page { name: "a line along it", weight: 1.1, least: 1, skin: |l, d| Skin::new(along_the_flank, l.accent, l.accent).at(d.range(0.4, 0.8)).over(METAL | DARK | WOOD).only(BODY) },
        Page { name: "both ends", weight: 1.0, least: 1, skin: |l, _| Skin::new(both_ends, l.accent, l.accent).size(3.0).gap(3.0).over(METAL | DARK | TRIM | WOOD).only(LONG) },
        Page { name: "this end", weight: 0.9, least: 1, skin: |l, _| Skin::new(ringed, l.accent, l.accent).rows(&["1.....1....1...1..1.1.1"]).at(0.46).over(METAL | TRIM).only(skin::slot(Slot::Barrel)) },
        Page { name: "a sash", weight: 0.9, least: 1, skin: |l, d| Skin::new(sash, l.accent, l.accent).size(4.0).lean(if d.chance(0.5) { 1.0 } else { -1.0 }).at(d.range(0.34, 0.6)).over(METAL | WOOD | DARK).only(BODY) },
        Page { name: "two halves", weight: 0.7, least: 1, skin: |l, d| Skin::new(front_half, l.dark, l.accent).at(d.range(0.50, 0.64)).over(METAL | WOOD).only(LONG) },
        Page { name: "a chequered band", weight: 0.9, least: 2, skin: |l, d| Skin::new(chequered_band, SERVICE_WHITE, *d.pick(&[SERVICE_BLACK, l.accent])).size(6.0).at(d.range(0.58, 0.72)).over(METAL | WOOD | TRIM).only(LONG) },
        Page { name: "the count", weight: 0.6, least: 2, skin: |l, _| Skin::new(notches, l.accent, l.accent).over(METAL | WOOD).only(BODY) },
        Page { name: "ferrules", weight: 0.7, least: 3, skin: |l, _| Skin::new(ferrules, l.trim, l.trim).over(METAL | WOOD).only(BODY) },
        Page { name: "a key pattern", weight: 0.9, least: 3, skin: |l, _| Skin::new(chased, l.accent, l.accent).rows(KEY).over(METAL | WOOD).only(BODY) },
        Page { name: "piped", weight: 0.8, least: 3, skin: |l, _| Skin::new(piped, l.trim, l.accent).over(METAL | WOOD).only(BODY) },
    ],
    marks: &[
        Stamp::number(2, 'w').weight(1.8), Stamp::number(3, 'w').weight(1.4), Stamp::number(4, 'w').weight(0.8), Stamp::words("UA", 'w').weight(1.4), Stamp::drawn(STAR).weight(1.3),
        Stamp::drawn(BADGE).least(1), Stamp::drawn(STRIPES).least(1).weight(0.8), Stamp::drawn(EYE_OF).weight(0.8), Stamp::drawn(THIS_WAY).weight(0.9), Stamp::drawn(BARCODE).weight(0.9), Stamp::drawn(PASSED).weight(0.8),
        Stamp::drawn(CUFFS).weight(0.7), Stamp::drawn(PADLOCK).weight(0.6), Stamp::words("SAFE", 'w').weight(0.6), Stamp::words("FIRE", 'w').weight(0.5), Stamp::words("PD 9", 'w').weight(0.6), Stamp::words("COPY", 'w').weight(0.4),
    ],
    laid: [8, 20, 42, 66, 88, 0],
    marked: [30, 45, 50, 60, 70, 0],
};

// ------------------------------------------------------------- finishes

/// As it left the works, and as nobody has since found a reason to change it.
pub fn service_walnut(_: &mut Dice) -> Look {
    Look { metal: SERVICE_IRON, dark: SERVICE_BLACK, trim: SERVICE_PALE, wood: SERVICE_WOOD, wrap: SERVICE_CHEQUER, blade: SERVICE_EDGE, accent: SERVICE_BRASS, glow: LAMP, ..BARE }
}
/// Dull green-grey, brown barrel, and what the hands touch is black.
pub fn parkerised(d: &mut Dice) -> Look {
    Look { metal: SERVICE_GREY.toned(d.range(0.94, 1.06), 1.0), dark: POLYMER, trim: SERVICE_IRON, wood: if d.chance(0.5) { POLYMER.toned(1.2, 1.0) } else { SERVICE_WOOD.toned(1.15, 1.1) }, wrap: POLYMER.weave(Weave::Check).grain(0.3), blade: SERVICE_EDGE, accent: CAB_YELLOW.toned(0.95, 0.9), glow: LAMP, ..BARE }
}
/// Eleven years in a locker, waiting for a form.
pub fn impounded(d: &mut Dice) -> Look {
    Look { metal: LOCKER_RUST.toned(d.range(0.92, 1.06), 1.0), dark: SERVICE_BLACK, trim: EDGE_RUST, wood: DRIFT.toned(d.range(0.85, 1.0), 1.0), wrap: TAPE, blade: EDGE_RUST, accent: BUFF_CARD, glow: LAMP, ..BARE }
}
/// Black on black, and between the blacks a grey, so that one can find the magazine.
pub fn black_polymer(d: &mut Dice) -> Look {
    let grey = GRAPHITE.toned(d.range(0.92, 1.0), 1.0);
    Look { metal: POLYMER, dark: grey, trim: STEEL.toned(1.45, 0.4), wood: GRAPHITE.toned(d.range(1.20, 1.32), 0.8), wrap: RUBBER.weave(Weave::Check), blade: EDGE.toned(0.9, 0.6), accent: *d.pick(&[ENGINE_RED, SERVICE_WHITE, CONE_ORANGE]), glow: LAMP, ..BARE }
}
pub fn olive_drab(d: &mut Dice) -> Look {
    Look { metal: SERVICE_OLIVE.turned(d.range(-6.0, 6.0)).toned(d.range(0.96, 1.08), 1.0), dark: SERVICE_BLACK, trim: SERVICE_PALE.toned(0.96, 0.7), wood: SERVICE_WOOD.toned(1.2, 1.1), wrap: WEBBING, blade: SERVICE_EDGE, accent: CAB_YELLOW, glow: LAMP, ..BARE }
}
pub fn desert_issue(d: &mut Dice) -> Look {
    Look { metal: SERVICE_SAND.toned(d.range(0.95, 1.04), 1.0), dark: SERVICE_BLACK, trim: SERVICE_IRON.toned(1.05, 1.2), wood: SAND_BROWN, wrap: LEATHER.toned(0.8, 0.8), blade: EDGE, accent: PARADE_RED.toned(1.1, 1.0), glow: LAMP, ..BARE }
}
/// The blue of a van with a grille over the windows.
pub fn riot_blue(d: &mut Dice) -> Look {
    Look { metal: SERVICE_BLUE.toned(d.range(0.95, 1.1), 1.0), dark: POLYMER, trim: SERVICE_WHITE, wood: POLYMER.toned(1.15, 1.0), wrap: RUBBER.weave(Weave::Check), blade: STEEL, accent: CAB_YELLOW, glow: GAS_FLAME, ..BARE }
}
/// Whitewash over whatever it was, put on with a broom.
pub fn winter_issue(d: &mut Dice) -> Look {
    let thaw = Skin::new(skin::camo, SERVICE_WHITE.toned(0.78, 1.2), SERVICE_IRON.toned(1.15, 1.0)).size(4.0).gap(d.range(0.70, 0.82)).over(METAL | WOOD);
    Look { metal: SERVICE_WHITE, dark: SERVICE_IRON, trim: GRAPHITE.toned(1.3, 1.0), wood: SERVICE_WHITE.toned(0.88, 1.6), wrap: SERVICE_WOOD.toned(1.1, 1.0).weave(Weave::Wrap), blade: EDGE, accent: SERVICE_BLUE.toned(1.1, 1.0), glow: LAMP, skin: [thaw, Skin::none()], ..BARE }
}
/// It has been past a great many ministers and has never been loaded.
pub fn parade_nickel(d: &mut Dice) -> Look {
    let sash = *d.pick(&[PARADE_RED, SERVICE_BLUE, BAIZE]);
    Look { metal: PARADE_NICKEL, dark: MIDNIGHT.toned(0.7, 0.6), trim: GOLD, wood: HIGH_POLISH, wrap: SERVICE_WHITE, blade: SILVER, accent: sash.toned(1.1, 1.05), glow: LAMP, ..BARE }
}
/// For thirty years of something, and signed for.
pub fn presentation(d: &mut Dice) -> Look {
    let gold = GOLD.toned(d.range(0.96, 1.06), 1.0);
    let wreath = Skin::new(chased, gold, gold).rows(*d.pick(&[KEY, PORTCULLIS])).over(METAL).only(BODY);
    Look { metal: MIDNIGHT, dark: SERVICE_BLACK, trim: gold, wood: HIGH_POLISH, wrap: RAY, blade: FOLDED, accent: ENGINE_RED, glow: LAMP, skin: [wreath, Skin::none()], ..BARE }
}

// and what has been thought of since

/// Trees.
pub fn woodland_issue(d: &mut Dice) -> Look {
    let trees = Skin::new(skin::camo, FIELD_BROWN, SERVICE_BLACK).size(d.range(4.0, 5.9).floor()).gap(d.range(0.36, 0.5)).over(METAL | WOOD);
    Look { metal: LEAF_GREEN.turned(d.range(-10.0, 6.0)), dark: SERVICE_BLACK, trim: SERVICE_IRON.toned(1.14, 0.9), wood: LEAF_GREEN.toned(1.0, 0.9), wrap: WEBBING, blade: SERVICE_EDGE, accent: SERVICE_SAND, glow: LAMP, skin: [trees, Skin::none()], ..BARE }
}
/// Pavement.
pub fn city_issue(d: &mut Dice) -> Look {
    let blocks = Skin::new(skin::camo, GRAPHITE, SERVICE_WHITE).size(3.0).gap(d.range(0.42, 0.55)).over(METAL | WOOD);
    Look { metal: CITY_GREY, dark: POLYMER, trim: GRAPHITE.toned(0.85, 0.8), wood: CITY_GREY.toned(0.92, 1.0), wrap: RUBBER, blade: EDGE.toned(1.0, 0.4), accent: *d.pick(&[CONE_ORANGE, DRILL_BLUE]), glow: LAMP, skin: [blocks, Skin::none()], ..BARE }
}
/// The one with the squares. It is a different desert, and a different contractor.
pub fn the_other_desert(d: &mut Dice) -> Look {
    let dust = Skin::new(skin::digital, RED_DUST, FIELD_BROWN).size(5.0).gap(d.range(0.42, 0.56)).over(METAL | WOOD);
    Look { metal: SALT_PAN, dark: FIELD_BROWN.toned(0.72, 0.8), trim: GRAPHITE.toned(1.05, 0.6), wood: SALT_PAN.toned(0.95, 1.1), wrap: LEATHER.toned(1.05, 0.9).weave(Weave::Check), blade: EDGE, accent: SERVICE_OLIVE, glow: LAMP, skin: [dust, Skin::none()], ..BARE }
}
/// Orange, with a white sleeve: it stood in the road for eight months.
pub fn traffic_cone(d: &mut Dice) -> Look {
    let sleeve = Skin::new(ringed, SERVICE_WHITE, SERVICE_WHITE).rows(*d.pick(&[&["11111"], &["111111"]])).at(d.range(0.42, 0.56)).over(METAL | WOOD | TRIM).only(LONG);
    Look { metal: CONE_ORANGE, dark: POLYMER, trim: SERVICE_WHITE, wood: CONE_ORANGE.toned(0.92, 1.0), wrap: RUBBER, blade: STEEL, accent: SERVICE_BLACK, glow: LAMP, skin: [sleeve, Skin::none()], ..BARE }
}
/// Red, brass, a white band, and somebody who polishes all three.
pub fn fire_brigade(d: &mut Dice) -> Look {
    let band = Skin::new(ringed, SERVICE_WHITE, SERVICE_BRASS).rows(&["21112"]).at(d.range(0.50, 0.62)).over(METAL | WOOD | TRIM).only(LONG);
    Look { metal: ENGINE_RED, dark: SERVICE_BLACK, trim: SERVICE_BRASS.toned(1.06, 1.05), wood: ASH.toned(0.92, 1.1), wrap: LEATHER.toned(0.7, 0.8), blade: SILVER, accent: SERVICE_WHITE, glow: LAMP, skin: [band, Skin::none()], ..BARE }
}
/// Black in front and white behind, and it is always in the mirror.
pub fn motorway(d: &mut Dice) -> Look {
    let bonnet = Skin::new(front_half, POLYMER.toned(1.05, 0.6), SERVICE_BLUE.toned(1.35, 1.1)).at(d.range(0.44, 0.56)).over(METAL | WOOD | TRIM).only(LONG);
    Look { metal: SERVICE_WHITE, dark: POLYMER, trim: PARADE_NICKEL.toned(0.8, 0.9), wood: SERVICE_WHITE.toned(0.94, 1.0), wrap: RUBBER.weave(Weave::Check), blade: SILVER, accent: SERVICE_BLUE.toned(1.35, 1.1), glow: GAS_FLAME, skin: [bonnet, Skin::none()], ..BARE }
}
/// Yellow, a line of squares, and the meter is running.
pub fn for_hire(d: &mut Dice) -> Look {
    let line = Skin::new(beat, SERVICE_BLACK, SERVICE_WHITE).size(1.0).at(d.range(0.3, 0.5)).over(METAL).only(BODY);
    Look { metal: CAB_YELLOW.turned(d.range(-5.0, 5.0)), dark: SERVICE_BLACK, trim: PARADE_NICKEL, wood: SERVICE_BLACK.toned(1.25, 1.0), wrap: LEATHER.toned(0.75, 0.9), blade: SILVER, accent: SERVICE_BLACK.toned(0.9, 1.0), glow: LAMP, skin: [line, Skin::none()], ..BARE }
}
/// Whoever polices the police.
pub fn provost(d: &mut Dice) -> Look {
    let arm = Skin::new(ringed, SERVICE_WHITE, PARADE_RED).rows(&["211112"]).at(d.range(0.14, 0.20)).over(METAL | WOOD | DARK).only(LONG);
    Look { metal: SERVICE_OLIVE.toned(0.86, 0.8), dark: SERVICE_BLACK, trim: SERVICE_BRASS, wood: SERVICE_OLIVE.toned(0.72, 0.7), wrap: SERVICE_WHITE.toned(0.96, 1.0).weave(Weave::Wrap), blade: SILVER, accent: SERVICE_WHITE, glow: LAMP, skin: [arm, Skin::none()], mark: Some(Stamp::words("MP", 'w')), ..BARE }
}
/// Haze grey above, red below, and a white line where the water comes to.
pub fn harbour_watch(d: &mut Dice) -> Look {
    let hull = Skin::new(skin::dip, PARADE_RED.toned(1.02, 0.85), SERVICE_WHITE).at(d.range(0.62, 0.70)).over(METAL | WOOD | DARK);
    Look { metal: HAZE_GREY, dark: SERVICE_BLUE.toned(0.7, 0.6), trim: SERVICE_BRASS, wood: HAZE_GREY.toned(0.82, 1.0), wrap: CORD, blade: STEEL, accent: SERVICE_WHITE, glow: LAMP, skin: [hull, Skin::none()], ..BARE }
}
/// Sold as seen: chalk, string, and no questions about the previous owner.
pub fn auction_lot(d: &mut Dice) -> Look {
    let lot = *d.pick(&["LOT 7", "LOT 9", "LOT 41", "LOT 3"]);
    let tape = Skin::new(ringed, BUFF_CARD, BUFF_CARD).rows(&["111"]).at(d.range(0.55, 0.70)).over(METAL | WOOD | TRIM | DARK).only(LONG);
    Look { metal: BLUED.toned(1.05, 0.7).fleck((0x4A3A32, 0.24)), dark: SERVICE_BLACK, trim: EDGE_RUST, wood: SERVICE_WOOD.toned(1.4, 1.1).weave(Weave::Grain), wrap: CORD, blade: EDGE_RUST, accent: SERVICE_WHITE, glow: LAMP, skin: [tape, Skin::none()], mark: Some(Stamp::words(lot, 'w')), ..BARE }
}
/// Out of the prison workshop, in the workshop's own colours.
pub fn hard_labour(d: &mut Dice) -> Look {
    let bars = Skin::new(skin::stripes, SERVICE_BLACK.toned(1.2, 0.7), SERVICE_BLACK).size(2.0).gap(3.0).at(d.f()).over(METAL | WOOD);
    Look { metal: CANTEEN_CREAM.toned(0.92, 0.75), dark: SERVICE_BLACK, trim: SERVICE_IRON.toned(1.1, 0.8), wood: CANTEEN_CREAM.toned(0.86, 0.8), wrap: CORD.toned(0.9, 0.8), blade: EDGE_RUST, accent: PARADE_RED, glow: LAMP, skin: [bars, Skin::none()], ..BARE }
}
/// The barrel painted shut and a certificate to say so. It fires, of course.
pub fn decommissioned(d: &mut Dice) -> Look {
    let red = ENGINE_RED.turned(d.range(-4.0, 6.0));
    let end = Skin::new(skin::fade, red, red).size(0.0).at(d.range(0.70, 0.80)).over(METAL | DARK);
    Look { metal: SERVICE_IRON.toned(1.02, 0.35), dark: POLYMER, trim: red, wood: SERVICE_WOOD.toned(1.55, 1.05), wrap: POLYMER.toned(1.2, 0.5).weave(Weave::Check), blade: EDGE, accent: SERVICE_WHITE, glow: LAMP, skin: [end, Skin::none()], ..BARE }
}
/// Blue all over, for teaching people which end is which.
pub fn drill_purpose(d: &mut Dice) -> Look {
    let blue = DRILL_BLUE.turned(d.range(-6.0, 8.0));
    Look { metal: blue, dark: SERVICE_BLUE.toned(0.8, 0.8), trim: CONE_ORANGE, wood: blue.toned(0.78, 0.95), wrap: POLYMER.weave(Weave::Check), blade: CONE_ORANGE.toned(1.04, 0.9), accent: SERVICE_WHITE, glow: LAMP, ..BARE }
}
/// White, with a red stripe along the middle and a blue line under it. They have never known that it is called that.
pub fn jam_sandwich(d: &mut Dice) -> Look {
    let jam = Skin::new(skin::line, ENGINE_RED, SERVICE_BLUE.toned(1.2, 1.1)).size(1.0).gap(2.0).at(d.range(0.3, 0.5)).over(METAL | WOOD).only(LONG);
    Look { metal: SERVICE_WHITE, dark: SERVICE_BLUE.toned(0.72, 0.7), trim: PARADE_NICKEL.toned(0.8, 0.8), wood: SERVICE_WHITE.toned(0.92, 0.8), wrap: POLYMER.weave(Weave::Check), blade: SILVER, accent: ENGINE_RED, glow: GAS_FLAME, skin: [jam, Skin::none()], ..BARE }
}
/// Squares of yellow and blue as large as a hand, on the principle that it is better to be seen.
pub fn battenburg(d: &mut Dice) -> Look {
    let cake = Skin::new(cake, SERVICE_BLUE.toned(1.1, 1.1), SERVICE_BLUE).size(*d.pick(&[4.0, 5.0])).over(METAL);
    Look { metal: VEST_YELLOW, dark: POLYMER, trim: CITY_GREY.toned(1.1, 0.6), wood: SERVICE_BLUE.toned(1.0, 1.0), wrap: RUBBER, blade: STEEL, accent: SERVICE_BLACK, glow: GAS_FLAME, skin: [cake, Skin::none()], ..BARE }
}
/// Primer. The money for the second coat went to a conference about paint.
pub fn first_coat(d: &mut Dice) -> Look {
    let filler = Skin::new(skin::camo, CITY_GREY.toned(0.9, 0.7), CITY_GREY.toned(0.9, 0.7)).size(5.0).gap(d.range(0.72, 0.86)).over(METAL);
    Look { metal: RED_OXIDE, dark: SERVICE_BLACK, trim: CITY_GREY, wood: ASH.toned(0.86, 0.9), wrap: TAPE, blade: EDGE, accent: SERVICE_WHITE, glow: LAMP, skin: [filler, Skin::none()], ..BARE }
}
/// Enamel, with a blue rim, like the mugs. One can wash it.
pub fn canteen_enamel(d: &mut Dice) -> Look {
    let (rim, other) = *d.pick(&[(SERVICE_BLUE, ENGINE_RED), (SERVICE_BLUE, ENGINE_RED), (PARADE_RED, SERVICE_BLUE.toned(1.2, 1.1))]);
    let edge = Skin::new(piped, rim, rim).over(METAL | WOOD).only(BODY);
    Look { metal: CANTEEN_CREAM, dark: rim.toned(0.86, 0.9), trim: STEEL, wood: CANTEEN_CREAM.toned(0.95, 0.9), wrap: LEATHER, blade: SILVER, accent: other, glow: LAMP, skin: [edge, Skin::none()], ..BARE }
}
/// Silver, green baize, crimson: it lies between the port and the grapes.
pub fn mess_silver(d: &mut Dice) -> Look {
    let chased = Skin::new(chased, MESS_SILVER.toned(0.62, 1.1), MESS_SILVER).rows(KEY).over(METAL).only(BODY);
    Look { metal: MESS_SILVER, dark: BAIZE.toned(0.82, 0.8), trim: SCOURED_BRASS, wood: EBONY.toned(1.15, 1.2), wrap: BAIZE, blade: SILVER, accent: PARADE_RED.toned(d.range(1.1, 1.25), 1.1), glow: LAMP, skin: [chased, Skin::none()], ..BARE }
}
/// Bearskin, tunic, belt and buttons.
pub fn guard_of_honour(d: &mut Dice) -> Look {
    let belted = Skin::new(ringed, SERVICE_WHITE, GOLD).rows(&["21112"]).at(d.range(0.42, 0.56)).over(METAL | WOOD | DARK).only(LONG);
    Look { metal: SERVICE_BLACK.toned(1.05, 0.6), dark: MIDNIGHT, trim: GOLD, wood: ENGINE_RED, wrap: SERVICE_WHITE, blade: SILVER, accent: ENGINE_RED.toned(1.08, 1.05), glow: LAMP, skin: [belted, Skin::none()], ..BARE }
}
