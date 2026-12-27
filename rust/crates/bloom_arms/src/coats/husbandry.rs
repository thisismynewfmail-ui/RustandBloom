//! The Husbandry: for handling stock. What it paints with.
//!
//! Off `concept_experiment_00`: green-grey bronze in clean patches with a dark foot, old red leather with a small buckle, black
//! screens, and something red that sees. The rest of it is what one finds on a farm that is kept very well indeed: enamel,
//! stainless steel, hide, bone, glazed tile. Nothing on any of it is bloody. It has all been wiped.

use super::*;

mats! {
    /// what is inside of some of them, and has not stopped
    FLESH "living flesh" [0x6C222D, 0x7F2D35, 0x93393D, 0xA34948, 0xAF5B55, 0xBB6E64], fall(0.6), grain(0.5), clump(2.4), belly(1.2), glow(0.06), sheen(0.3);
    /// what runs through it
    FAT "white of it" [0xB48E81, 0xC09D8D, 0xCBAD9A, 0xD6BCA7, 0xE1CCB6, 0xECDBC5], grain(0.5), sheen(0.15);
    MARROW "marrow light" [0x842927, 0xA42728, 0xC2292C, 0xD83B34, 0xE15D4B, 0xD58772], glow(0.7), grain(0.8);
    HEAD_GREEN "farm bronze" [0x2F3535, 0x384545, 0x455555, 0x506565, 0x5B7777, 0x668989], fall(0.85), grain(1.0), clump(1.8), belly(1.1), fleck((0x646464, 0.05));
    HEAD_BLACK "farm black" [0x141514, 0x1C1E1E, 0x282828, 0x343434, 0x414141, 0x505050], fall(0.5), grain(0.8);
    HEAD_GREY "farm grey" [0x2F2F2F, 0x3D3D3D, 0x4C4C4C, 0x5C5C5C, 0x6B6B6B, 0x7B7B7B], fall(0.5), grain(0.9), fleck((0x5D4F46, 0.12));
    HEAD_LEATHER "old red leather" [0x26100A, 0x33180F, 0x402016, 0x4E281B, 0x5E3021, 0x703E2C], fall(0.7), clump(2.0), grain(1.0), sheen(0.15);
    HEAD_BRASS "farm brass" [0x5B391B, 0x704925, 0x895522, 0x9A6A26, 0xA4743D, 0xB7894C], grain(1.0), sheen(0.6);
    HEAD_EDGE "washed steel" [0x484A4A, 0x585D5D, 0x69706F, 0x7C8381, 0x909793, 0xA5ABA6], fall(0.6), clump(2.2), belly(1.4), sheen(0.6);
    HEAD_STUD "a stud that sees" [0x2A0707, 0x3B0A0A, 0x4B0B0B, 0x5C1515, 0x6E1A1A, 0x842621], glow(0.7);
    HEAD_HIDE "tanned hide" [0x56473E, 0x67554B, 0x796457, 0x8C7465, 0x9E8474, 0xAD9684], grain(1.2), clump(2.0), sheen(0.15);
    /// the outside of a cow, once
    RAW_HIDE "raw hide" [0x8D6856, 0x997662, 0xA5856E, 0xB1937C, 0xBDA289, 0xCAB198], fall(0.4), grain(0.8), clump(2.4), sheen(0.15);
    /// the pails, and whatever else has to look clean
    DAIRY_WHITE "dairy white" [0xA7ADB4, 0xB4BCBF, 0xC2CACA, 0xD2D8D6, 0xE2E6E3, 0xF3F4F1], fall(0.55), grain(0.35), belly(1.2), sheen(0.45);
    /// what the rim of a pail is painted with
    DAIRY_BLUE "rim blue" [0x111D4D, 0x152A63, 0x17377A, 0x1B458D, 0x25559A, 0x3065A7], fall(0.5), grain(0.35), sheen(0.45);
    /// enamel from the days when it was cream
    OLD_ENAMEL "old enamel" [0xA78D76, 0xB29C84, 0xBEAB92, 0xC9BAA0, 0xD4CAB0, 0xE0D9C0], fall(0.5), grain(0.5), clump(2.0), sheen(0.4);
    /// and what is under it, which one sees at the corners
    CHIP "chipped" [0x391E17, 0x46281F, 0x523226, 0x5F3D2E, 0x6C4836, 0x79543F], grain(0.5), sheen(0.1);
    /// rust as it is when somebody has gone over it with a brush first
    YARD_RUST "brushed rust" [0x642D1C, 0x78381D, 0x8B441C, 0x9B531F, 0xA96429, 0xB77534], fall(0.6), grain(0.9), clump(1.8), sheen(0.1);
    /// gates, pails and hurdles
    GALVANISED "galvanised" [0x5C656A, 0x6A7377, 0x788184, 0x878F91, 0x969E9F, 0xA5ACAD], fall(0.4), grain(0.8), clump(2.6), sheen(0.45);
    YARD_MUD "yard mud" [0x332214, 0x3F2D1C, 0x4A3724, 0x56422C, 0x624E35, 0x6E5A3D], grain(0.8), sheen(0.05);
    YARD_YELLOW "yard yellow" [0x986310, 0xAC7406, 0xC08604, 0xCF9716, 0xDBA934, 0xE6BB4E], fall(0.6), grain(0.6), clump(2.0), sheen(0.22);
    /// the colour one can see across a field, which is what it is for
    TAG_YELLOW "tag yellow" [0xB37F00, 0xC28F00, 0xD0A100, 0xDCB300, 0xE6C62F, 0xF0D94F], fall(0.4), grain(0.4), sheen(0.2);
    TAG_ORANGE "tag orange" [0xAC430E, 0xBF5202, 0xD16200, 0xDF7501, 0xE88B2D, 0xF1A048], fall(0.4), grain(0.4), sheen(0.2);
    /// pig, scrubbed
    YARD_SKIN "scrubbed skin" [0xB6737B, 0xC88084, 0xD98D8C, 0xE69C97, 0xEFAEA5, 0xF7C0B5], fall(0.5), grain(0.6), clump(2.4), sheen(0.15);
    /// the ink that everybody has agreed is safe
    INSPECTORS "inspector's ink" [0x451B69, 0x53287C, 0x613590, 0x6E45A0, 0x7957AB, 0x8668B6], fall(0.4), grain(0.4), sheen(0.2);
    STAINLESS "stainless" [0x6C7378, 0x82898D, 0x99A0A2, 0xB1B7B9, 0xCACFD0, 0xE3E7E7], fall(0.7), belly(1.1), weave(Weave::Brush), sheen(0.95);
    SURGERY_GREEN "surgery green" [0x659180, 0x72A08C, 0x80AE99, 0x90BCA6, 0xA3CAB5, 0xB5D7C4], fall(0.5), grain(0.4), sheen(0.4);
    DRAPE "drape blue" [0x054A5E, 0x09596D, 0x0E697C, 0x1E7889, 0x338894, 0x4697A0], fall(0.5), grain(0.6), clump(2.6), sheen(0.05);
    AWNING_RED "awning red" [0x760714, 0x8A161B, 0x9E2222, 0xB0332C, 0xC0463A, 0xD05848], fall(0.5), grain(0.5), sheen(0.22);
    /// it gets on everything
    IODINE "iodine" [0x60270E, 0x743309, 0x873F00, 0x984F00, 0xA66108, 0xB4731B], fall(0.6), grain(0.8), clump(2.4), sheen(0.3);
    PARCHMENT "parchment" [0xAF977A, 0xBDA685, 0xCAB591, 0xD7C4A1, 0xE2D4B4, 0xEEE4C7], fall(0.4), grain(0.6), clump(2.4), sheen(0.05);
    CHART_INK "chart ink" [0x451E1A, 0x522822, 0x603229, 0x6E3D31, 0x7C4739, 0x8A5241], grain(0.4), sheen(0.05);
    SACKING "sacking" [0x866848, 0x937652, 0xA0845D, 0xAC926B, 0xB7A17B, 0xC3B18B], fall(0.4), grain(0.7), clump(2.0), sheen(0.05);
    SACK_BLUE "mill blue" [0x18365B, 0x21436A, 0x2A5179, 0x335F89, 0x3D6E99, 0x467DA9], fall(0.4), grain(0.5), sheen(0.05);
    /// combed, oiled, and led round twice
    CHESTNUT "show coat" [0x40190F, 0x542212, 0x682D14, 0x7A3A19, 0x894A25, 0x995A31], fall(0.6), grain(0.7), clump(2.6), belly(1.4), sheen(0.5);
    RIBBON "ribbon blue" [0x234993, 0x2759A5, 0x2A6AB7, 0x337CC6, 0x418DD2, 0x519FDD], fall(0.5), grain(0.4), sheen(0.45);
    YARD_BLUE "show blue" [0x111845, 0x17235B, 0x1C3072, 0x223E85, 0x2A4E93, 0x345DA2], fall(0.6), grain(0.5), belly(1.3), sheen(0.45);
    MILKSHED "dairy slate" [0x303541, 0x3A424E, 0x454E5C, 0x515B69, 0x5C6978, 0x687686], fall(0.5), grain(0.7), clump(3.0), sheen(0.2);
    COW_BLACK "cow black" [0x1A1614, 0x24201C, 0x2E2925, 0x38332F, 0x433D39, 0x4E4843], fall(0.5), grain(0.7), clump(2.4), sheen(0.2);
    GLAZED_GREEN "glazed green" [0x0B3627, 0x124531, 0x1A553B, 0x2A6447, 0x3F7254, 0x528162], fall(0.5), grain(0.35), sheen(0.5);
    CHINA "good china" [0xC0B6A8, 0xCBC3B6, 0xD7D0C3, 0xE3DED1, 0xEFEBE0, 0xFBF9EE], fall(0.5), grain(0.35), belly(1.0), sheen(0.5);
    CHINA_RED "transfer red" [0x721026, 0x88192E, 0x9E2336, 0xB03642, 0xBD4D51, 0xC86362], fall(0.5), grain(0.4), sheen(0.4);
    BRINDLE "brindle" [0x7F4726, 0x925528, 0xA4622A, 0xB37234, 0xBE8446, 0xCA9659], fall(0.5), grain(0.8), clump(2.4), sheen(0.2);
    /// a hide that has never been seen by day
    NIGHT_HIDE "night hide" [0x1E1213, 0x281A1A, 0x332222, 0x3D2A29, 0x483331, 0x543B39], fall(0.5), grain(0.7), clump(2.2), sheen(0.2);
    /// the colour one goes when nobody has turned one over
    HEART_LIVID "livid skin" [0x5E4D66, 0x6E5B76, 0x7E6A85, 0x8F7A94, 0x9F8BA2, 0xB09CB0], fall(0.5), grain(0.6), clump(2.6), belly(1.3), sheen(0.2);
    HEART_PLUM "plum" [0x24131F, 0x301A2A, 0x3D2236, 0x4A2B42, 0x58354F, 0x66405C], fall(0.5), grain(0.7), clump(2.2), sheen(0.2);
    PULSE "pulse" [0x94001D, 0xAC161B, 0xC52914, 0xD84417, 0xE5612D, 0xF17C43], grain(0.5), glow(0.6);
    WASHED "washed iron" [0x4D5454, 0x5C6462, 0x6D7371, 0x7E8381, 0x8F9390, 0xA0A4A1], fall(0.5), grain(0.8), clump(2.2), sheen(0.5);
    CALF_GOLD "calf gold" [0x905B29, 0xA46D2B, 0xB9812D, 0xC8973E, 0xD4AE5C, 0xE0C579], fall(0.7), grain(0.7), belly(1.0), edge(0.5), sheen(0.75);
    /// what one wears for it
    APRON "rubber apron" [0x202F3F, 0x293B4C, 0x33475A, 0x3D5368, 0x465F76, 0x516C84], fall(0.5), grain(0.5), sheen(0.3);
    WARD_LINEN "linen" [0xAAA497, 0xB7B2A5, 0xC5C0B4, 0xD2CEC3, 0xE0DDD2, 0xEEEBE1], fall(0.4), grain(0.5), sheen(0.05);
    HORN "black horn" [0x211C17, 0x2C2720, 0x38322A, 0x443D35, 0x514940, 0x5D554B], fall(0.5), grain(0.8), clump(3.0), belly(1.3), sheen(0.5);
}

// ------------------------------------------------------------- drawings of their own

/// Black and white, in patches as large as a hand (`size`), with a round to them.
fn patches(k: &Skin, q: &Spot) -> Ink {
    let (x, y) = (q.s as f32 / k.size, q.t as f32 / (k.size * 0.72));
    let (a, b, u, v) = (x.floor() as i32, y.floor() as i32, x - x.floor(), y - y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(u), ease(v));
    let row = |j: i32| q.luck(a, j) * (1.0 - u) + q.luck(a + 1, j) * u;
    skin::one(row(b) * (1.0 - v) + row(b + 1) * v > k.at)
}
/// Where to cut: broken lines across, `gap` apart, and one along the middle.
fn cuts(k: &Skin, q: &Spot) -> Ink {
    if q.w < 4 || q.h < 3 {
        return skin::LEAVE;
    }
    let across = q.s.rem_euclid(k.gap.max(4.0) as i32) == 0;
    let along = q.v == q.h / 2 && !matches!(q.way, crate::paint::Facing::End);
    skin::one(across && q.t.rem_euclid(3) != 0 || !across && along && q.s.rem_euclid(3) != 0)
}
/// Sewn: a row of stitches under the upper edge, and one above the lower if there is room for two (`gap` 1).
fn sewn(k: &Skin, q: &Spot) -> Ink {
    if q.w < 6 || q.h < 4 || matches!(q.way, crate::paint::Facing::Under) {
        return skin::LEAVE;
    }
    let row = q.v == 1 || k.gap >= 1.0 && q.h > 6 && q.v == q.h - 2;
    skin::one(row && q.u > 0 && q.u < q.w - 1 && q.u % 3 != 0)
}
/// Tiles, `size` squares long and two high, and the dark between them. Every so many rows one of the other colour.
fn tiled(k: &Skin, q: &Spot) -> Ink {
    let long = k.size as i32 + 1;
    let row = q.t.div_euclid(3);
    let joint = q.t.rem_euclid(3) == 0 || (q.s + (row & 1) * (long / 2)).rem_euclid(long) == 0;
    if joint { Ink(0, -2) } else if k.gap > 0.0 && row.rem_euclid(k.gap as i32) == 1 { skin::ONE } else { skin::LEAVE }
}
/// Knocked off at the corners, and here and there along the rim, where it has been put down on stone.
fn chipped(k: &Skin, q: &Spot) -> Ink {
    if q.w < 4 || q.h < 3 {
        return skin::LEAVE;
    }
    let (x, y) = (q.u.min(q.w - 1 - q.u), q.v.min(q.h - 1 - q.v));
    let which = (q.u > q.w / 2) as i32 + 2 * (q.v > q.h / 2) as i32 + q.w * 5 + q.h * 11;
    let corner = x + y < (q.luck(which, 3) * k.size) as i32;
    let rim = y == 0 && q.w > 8 && q.luck(q.u.div_euclid(3), which % 2 + q.h * 7) < k.at;
    if corner && x + y == 0 { skin::TWO } else { skin::one(corner || rim) }
}
/// What it has been standing in, and how high that came: higher here, lower there.
fn stood_in(k: &Skin, q: &Spot) -> Ink {
    let x = q.up - (q.luck(q.s.div_euclid(3), 7) - 0.5) * k.size;
    if x < k.at { skin::ONE } else { skin::LEAVE }
}
/// A heart, as it is drawn by a machine that listens to one: nothing, nothing, up, down, and nothing. On a tall box it runs
/// below the windows.
fn beating(k: &Skin, q: &Spot) -> Ink {
    use crate::paint::Facing;
    let x = q.s.rem_euclid(k.gap.max(10.0) as i32);
    // (on a pole there is room for the beat and nothing else)
    if q.h < 4 {
        return skin::one(q.w > 8 && x == 2);
    }
    if q.w < 6 || matches!(q.way, Facing::End | Facing::Under | Facing::Top) {
        return skin::LEAVE;
    }
    let high = if q.h < 6 { 1 } else { 2 };
    let y = if q.h > 9 { q.h - 2 - high } else { q.h / 2 } - q.v;
    skin::one(match x { 2 => (1..=high).contains(&y), 3 => (-high..=0).contains(&y), 4 => y == -1, _ => y == 0 })
}
/// A row of drawings, like `skin::frieze`, but on a large box it goes along the foot, out of the way of slots and windows;
/// and never on top of one, where nobody would know which way up it is.
fn row(k: &Skin, q: &Spot) -> Ink {
    if q.way == crate::paint::Facing::Top {
        return skin::LEAVE;
    }
    let high = k.rows.len() as i32;
    // (a square of its own between it and a window, if there is one to be had)
    let foot = if q.h < 7 + high { 0 } else { 1 };
    let low = if q.h > 9 { q.h - foot - high - (q.h - high) / 2 } else { 0 };
    skin::frieze(k, &Spot { v: q.v - low, ..*q })
}
/// Stripes of a sack: two narrow ones on either side of a broad one, once.
fn milled(k: &Skin, q: &Spot) -> Ink {
    let x = q.s.rem_euclid(k.gap.max(8.0) as i32);
    skin::one(matches!(x, 0 | 2 | 3 | 4 | 6))
}

const TAGS: &[&str] = &[".1.", "111", "1-1", "111"];
const HOOVES: &[&str] = &["1.1", "1.1", "+.+"];
const HERD: &[&str] = &["......1.1", "111111111", "1111111..", "1111111..", "11.2.11.."];
/// What goes round the foot of a cup.
const TRANSFER: &[&str] = &[".1...", "121.1", ".1..."];
const TALLY: &[&str] = &["1.1.122", "1.122.1", "122.1.1", "2.1.1.1"];
const BARS: &[&str] = &["1", "1", "1"];
const HORNS: &[&str] = &["1.....1", ".11111.", ".1.1.1.", "..111..", "..111.."];

const TAG_AND_NUMBER: &[&str] = &[
    "..wxw..",
    ".wx#xw.",
    "wxxxxxw",
    "w#x###w",
    "w#x#x#w",
    "w#x###w",
    "vwwwwwv",
];
const COW: &[&str] = &[
    "x.......x",
    "xx.....xx",
    ".xwwwwwx.",
    "vvwwwwwvv",
    ".vw#w#wv.",
    "..wwwww..",
    "..vuuuv..",
    "..v#u#v..",
    "...uuu...",
];
const RING: &[&str] = &[
    "..www..",
    ".w...w.",
    "w.xxx.w",
    "w..x..w",
    "w..x..w",
    ".v...v.",
    "..vvv..",
];
const HOOF: &[&str] = &[
    "..w.w..",
    ".ww.ww.",
    "wxw.wxw",
    "wxw.wxw",
    "www.www",
    "vvv.vvv",
    ".......",
    "vv...vv",
];
const SYRINGE: &[&str] = &[
    "w..xxxxx...",
    "wwwxDDDxwww",
    "w..xxxxx...",
];
const DROP: &[&str] = &[
    "...w...",
    "..www..",
    "..www..",
    ".wwwww.",
    "wxwwwww",
    "wxwwwwv",
    "wwwwwvv",
    ".vvvvv.",
];
const SCALE: &[&str] = &[
    "....w....",
    ".wwwwwww.",
    ".w..w..w.",
    "www.w.www",
    ".v..w..v.",
    "...vvv...",
];
const OVAL: &[&str] = &[
    "..wwwwwww..",
    ".w.......w.",
    "w.www.w.w.w",
    "w.w.w.ww..w",
    "w.www.w.w.w",
    ".w.......w.",
    "..wwwwwww..",
];
/// Numbers that bring a plate along, for whatever is too busy to be written on.
const PLATE_17: &[&str] = &["vwwwwwwwv", "ww#ww###w", "w##www#ww", "ww#ww#www", "ww#ww#www", "w###w#www", "uvvvvvvvu"];
const PLATE_23: &[&str] = &["vwwwwwwwv", "w###w###w", "www#www#w", "w###ww##w", "w#wwwww#w", "w###w###w", "uvvvvvvvu"];
const PLATE_64: &[&str] = &["vwwwwwwwv", "w###w#w#w", "w#www#w#w", "w###w###w", "w#w#www#w", "w###www#w", "uvvvvvvvu"];
/// A slate, and on it in chalk what it costs.
const PRICED: &[&str] = &["ggggggggggggg", "gLLLgggLgLLLg", "gggLgggLgLggg", "gLLLggLggLLLg", "gLggggLggLgLg", "gLLLgLgggLLLg", "ggggggggggggg"];
/// Which cut that is. No line of the chart runs through it.
const CUT_4: &[&str] = &["33s3s33", "33s3s33", "33sss33", "3333s33", "3333s33"];
const CUT_7: &[&str] = &["33sss33", "3333s33", "333s333", "333s333", "333s333"];
const CUT_2: &[&str] = &["33sss33", "3333s33", "33sss33", "33s3333", "33sss33"];
/// First. It has a 1 on it, for those who cannot tell.
const ROSETTE: &[&str] = &[
    "..w.w.w..",
    ".wxxxxxw.",
    "..xe#ex..",
    ".wxe#exw.",
    "..xe#ex..",
    ".wxxxxxw.",
    "..w.w.w..",
    "..vv.vv..",
    "..v...v..",
];

/// For a finish that has enough on it.
const UNMARKED: Option<Stamp> = Some(Stamp::drawn(DROP).on(0));

pub const COAT: Coat = Coat {
    book: &[
        Page { name: "cut here", weight: 1.3, least: 0, skin: |l, d| Skin::new(cuts, l.accent, l.accent).gap(d.range(7.0, 10.0)).over(METAL) },
        Page { name: "sewn", weight: 1.3, least: 0, skin: |l, d| Skin::new(sewn, l.accent, l.accent).gap(d.int(0, 1) as f32).over(METAL) },
        Page { name: "in fives", weight: 1.2, least: 1, skin: |l, _| Skin::new(row, l.accent, l.trim).rows(TALLY).gap(2.0).over(METAL) },
        Page { name: "somebody has walked over it", weight: 0.9, least: 1, skin: |l, _| Skin::new(row, l.accent, l.accent).rows(HOOVES).gap(2.0).over(METAL) },
        Page { name: "the herd", weight: 0.9, least: 2, skin: |l, _| Skin::new(row, l.accent, l.trim).rows(HERD).gap(2.0).over(METAL) },
        Page { name: "ear tags", weight: 0.8, least: 1, skin: |l, _| Skin::new(row, l.trim, l.trim).rows(TAGS).gap(1.0).over(METAL | DARK) },
        Page { name: "behind bars", weight: 0.9, least: 0, skin: |l, _| Skin::new(row, l.trim, l.trim).rows(BARS).gap(1.0).over(METAL).only(skin::slot(Slot::Barrel) | skin::slot(Slot::Mag)) },
        Page { name: "corners", weight: 1.2, least: 1, skin: |l, d| Skin::new(skin::corners, l.trim, l.trim).size(d.range(2.0, 4.0)).over(METAL | WOOD) },
        Page { name: "lined", weight: 1.0, least: 1, skin: |l, d| Skin::new(skin::line, l.accent, l.trim).size(1.0).gap(*d.pick(&[0.0, 2.0])).at(0.25).over(METAL) },
        Page { name: "collared", weight: 1.0, least: 0, skin: |l, d| Skin::new(skin::regimental, l.accent, l.trim).size(4.0).gap(d.range(16.0, 24.0)).at(d.f()).over(METAL | DARK) },
        Page { name: "heads", weight: 0.6, least: 3, skin: |l, _| Skin::new(row, l.trim, l.trim).rows(HORNS).gap(2.0).over(METAL | DARK) },
    ],
    marks: &[
        Stamp::drawn(TAG_AND_NUMBER).weight(1.4), Stamp::drawn(COW).least(1).weight(1.2), Stamp::drawn(RING).weight(1.2), Stamp::drawn(HOOF), Stamp::drawn(SYRINGE).least(1), Stamp::drawn(DROP), Stamp::drawn(SCALE).least(2), Stamp::drawn(OVAL).weight(0.8),
        Stamp::drawn(ROSETTE).least(3), Stamp::number(4, 'w'), Stamp::number(2, 'w'), Stamp::drawn(PLATE_17), Stamp::drawn(PLATE_23), Stamp::drawn(PLATE_64), Stamp::words("HEAD 1", 'w'), Stamp::words("HOLD", 'w').weight(0.8), Stamp::words("OK", 'w').weight(1.2),
    ],
    laid: [10, 22, 46, 70, 90, 0],
    marked: [18, 42, 52, 62, 72, 0],
};

// ------------------------------------------------------------- finishes

pub fn green_bronze(d: &mut Dice) -> Look {
    Look { metal: HEAD_GREEN, dark: HEAD_BLACK, trim: *d.pick(&[WASHED, WASHED, HEAD_BRASS]), wood: HEAD_LEATHER, wrap: HEAD_LEATHER, blade: HEAD_EDGE, accent: BONE, glow: MARROW, ..BARE }
}
/// Left out, but brushed down first.
pub fn rusted_yard(d: &mut Dice) -> Look {
    Look { metal: YARD_RUST.turned(d.range(-6.0, 6.0)), dark: IRON.toned(0.8, 0.8), trim: GALVANISED.toned(d.range(0.92, 1.05), 1.0), wood: HEAD_LEATHER.toned(1.0, 0.6), wrap: TAPE, blade: EDGE_RUST, accent: BONE.toned(0.96, 0.8), glow: MARROW, ..BARE }
}
/// Cream and green, as in a kitchen that nobody has cooked in for some time.
pub fn chipped_enamel(d: &mut Dice) -> Look {
    let off = Skin::new(chipped, CHIP, HEAD_BLACK).size(d.range(2.2, 3.6)).at(d.range(0.10, 0.24)).over(METAL | ACCENT);
    Look { metal: OLD_ENAMEL.toned(d.range(0.95, 1.04), 1.0), dark: HEAD_BLACK, trim: GALVANISED, wood: HEAD_LEATHER.toned(1.15, 1.1), wrap: CORD.toned(0.85, 0.9), blade: HEAD_EDGE, accent: GLAZED_GREEN.turned(d.range(-14.0, 10.0)), glow: MARROW, bare: CHIP, skin: [off, Skin::none()], ..BARE }
}
pub fn yard_yellow(d: &mut Dice) -> Look {
    Look { metal: YARD_YELLOW.turned(d.range(-6.0, 4.0)), dark: HEAD_BLACK, trim: HEAD_GREY.toned(0.95, 0.6), wood: APRON.toned(0.9, 0.7), wrap: RUBBER, blade: HEAD_GREY.toned(1.15, 0.4).sheen(0.5), accent: WARD_LINEN, glow: MARROW, ..BARE }
}
/// Sewn on wet. The stitches are waxed.
pub fn raw_hide(d: &mut Dice) -> Look {
    let thread = Skin::new(sewn, HEAD_LEATHER, HEAD_LEATHER).gap(1.0).over(METAL);
    Look { metal: RAW_HIDE.turned(d.range(-6.0, 6.0)).toned(d.range(1.0, 1.10), 1.0), dark: COW_BLACK.toned(0.8, 1.0), trim: HORN.toned(1.35, 1.1), wood: HEAD_LEATHER, wrap: HEAD_LEATHER, blade: HEAD_EDGE, accent: BONE.toned(1.05, 0.8), glow: MARROW, skin: [thread, Skin::none()], ..BARE }
}
/// Warm, if one puts a hand on it.
pub fn living(d: &mut Dice) -> Look {
    let a = d.range(-6.0, 8.0);
    let through = Skin::new(skin::serpent, FAT, FAT).size(2.0).gap(d.range(9.0, 13.0)).over(METAL);
    let meat = FLESH.glow(0.0).turned(a);
    Look { metal: meat, dark: meat.toned(0.42, 0.8), trim: YARD_SKIN.turned(a), wood: meat.toned(0.70, 1.0), wrap: YARD_SKIN.turned(a).toned(0.80, 1.1), blade: BONE.toned(1.02, 0.8), accent: BONE.toned(1.04, 0.9), glow: MARROW, skin: [through, Skin::none()], mark: UNMARKED, ..BARE }
}
pub fn dairy_copper(d: &mut Dice) -> Look {
    Look { metal: COPPER.turned(d.range(-5.0, 5.0)), dark: HEAD_BLACK, trim: STAINLESS.weave(Weave::Plain).toned(0.94, 1.0), wood: DAIRY_WHITE, wrap: HEAD_LEATHER, blade: STAINLESS.weave(Weave::Plain), accent: DAIRY_BLUE.toned(1.15, 0.9), glow: MARROW, ..BARE }
}
/// It has won, and it is going to be told so.
pub fn best_in_show(d: &mut Dice) -> Look {
    let gilt = Skin::new(skin::corners, CALF_GOLD, CALF_GOLD).size(d.range(3.0, 5.0)).over(METAL | WOOD);
    Look { metal: YARD_BLUE, dark: HEAD_BLACK, trim: CALF_GOLD, wood: AWNING_RED.toned(0.9, 1.0), wrap: AWNING_RED.toned(0.7, 1.0), blade: SILVER, accent: DAIRY_WHITE, glow: MARROW, skin: [gilt, Skin::none()], mark: Some(Stamp::drawn(ROSETTE)), ..BARE }
}
/// Pails.
pub fn dairy_white(d: &mut Dice) -> Look {
    let blue = DAIRY_BLUE.turned(d.range(-8.0, 8.0));
    Look { metal: DAIRY_WHITE, dark: HEAD_BLACK, trim: GALVANISED, wood: blue, wrap: blue.toned(0.7, 0.8).weave(Weave::Wrap), blade: blue.toned(1.15, 0.8), accent: ASH, glow: MARROW, skin: [Skin::new(skin::piping, blue, blue).over(METAL), Skin::none()], ..BARE }
}
/// No two are marked alike. That is how one tells them apart.
pub fn show_cow(d: &mut Dice) -> Look {
    let coat = Skin::new(patches, if d.chance(0.75) { COW_BLACK } else { CHESTNUT }, COW_BLACK).size(d.range(5.5, 8.0)).at(d.range(0.46, 0.54)).over(METAL);
    Look { metal: CHINA.sheen(0.2), dark: HEAD_BLACK, trim: HEAD_BRASS, wood: YARD_SKIN.toned(0.97, 0.9), wrap: HEAD_LEATHER, blade: HEAD_EDGE, accent: HORN.toned(1.1, 1.0), glow: MARROW, skin: [coat, Skin::none()], mark: Some(Stamp::number(3, 'd')), ..BARE }
}
/// Somebody has looked at it, and it may go through.
pub fn inspected_pink(d: &mut Dice) -> Look {
    Look { metal: YARD_SKIN.turned(d.range(-8.0, 6.0)), dark: NIGHT_HIDE, trim: STAINLESS.weave(Weave::Plain).toned(0.8, 1.0), wood: WARD_LINEN, wrap: INSPECTORS.toned(0.8, 0.8).weave(Weave::Wrap), blade: STAINLESS.weave(Weave::Plain), accent: INSPECTORS, glow: MARROW, mark: Some(Stamp::drawn(OVAL)), ..BARE }
}
pub fn stainless(d: &mut Dice) -> Look {
    Look { metal: STAINLESS.toned(d.range(0.96, 1.04), 1.0), dark: HEAD_BLACK, trim: HEAD_GREY, wood: PLASTIC.toned(1.1, 1.0), wrap: AWNING_RED.toned(0.85, 0.95).weave(Weave::Ribs), blade: STAINLESS, accent: AWNING_RED, glow: MARROW, ..BARE }
}
pub fn butchers_awning(d: &mut Dice) -> Look {
    let red = AWNING_RED.turned(d.range(-4.0, 6.0));
    let wide = d.int(2, 3) as f32;
    Look { metal: CHINA, dark: HEAD_BLACK, trim: STAINLESS.weave(Weave::Plain).toned(0.88, 1.0), wood: ASH, wrap: RUBBER, blade: SILVER, accent: red, glow: MARROW, skin: [Skin::new(skin::stripes, red, red).size(wide).gap(wide).over(METAL), Skin::none()], mark: Some(Stamp::drawn(PRICED)), ..BARE }
}
pub fn surgery_green(d: &mut Dice) -> Look {
    Look { metal: SURGERY_GREEN.turned(d.range(-10.0, 10.0)), dark: HEAD_BLACK, trim: DAIRY_WHITE, wood: APRON, wrap: SURGERY_GREEN.toned(0.62, 1.1).weave(Weave::Ribs), blade: SILVER, accent: GLAZED_GREEN, glow: MARROW, ..BARE }
}
/// Black, so that one can read the number.
pub fn tagged(d: &mut Dice) -> Look {
    let tag = if d.chance(0.7) { TAG_YELLOW } else { TAG_ORANGE };
    Look { metal: COW_BLACK.toned(1.35, 1.0), dark: COW_BLACK.toned(0.8, 1.0), trim: GALVANISED, wood: tag, wrap: RUBBER, blade: tag.toned(0.95, 0.95).sheen(0.4), accent: BONE, glow: MARROW, mark: Some(Stamp::number(3, 'q')), ..BARE }
}
/// Up to there it has been made safe.
pub fn iodine(d: &mut Dice) -> Look {
    let wet = Skin::new(skin::fade, IODINE, IODINE).size(5.0).at(d.range(0.44, 0.62)).over(METAL | TRIM);
    Look { metal: DAIRY_WHITE.toned(0.98, 0.6), dark: HEAD_BLACK, trim: GALVANISED, wood: WARD_LINEN.toned(0.86, 1.0), wrap: WARD_LINEN.weave(Weave::Wrap), blade: SILVER, accent: IODINE, glow: MARROW, skin: [wet, Skin::none()], mark: Some(Stamp::number(2, 'h')), ..BARE }
}
/// Every part of it has a number, and a price.
pub fn cutting_chart(d: &mut Dice) -> Look {
    let ink = *d.pick(&[CHART_INK, CHART_INK, AWNING_RED.toned(0.9, 0.9)]);
    Look { metal: PARCHMENT.toned(d.range(0.95, 1.03), 1.0), dark: HEAD_LEATHER.toned(0.85, 0.8), trim: HEAD_BRASS, wood: HEAD_LEATHER, wrap: HEAD_LEATHER, blade: SILVER, accent: ink, glow: MARROW, skin: [Skin::new(cuts, ink, ink).gap(d.range(6.0, 9.0)).over(METAL), Skin::none()], mark: Some(Stamp::drawn(*d.pick(&[CUT_2, CUT_4, CUT_7]))), ..BARE }
}
/// Twenty-five kilos, net.
pub fn feed_sack(d: &mut Dice) -> Look {
    let mill = *d.pick(&[SACK_BLUE, SACK_BLUE, GLAZED_GREEN]);
    Look { metal: SACKING, dark: IRON, trim: HEAD_GREY, wood: mill, wrap: CORD.toned(0.85, 1.0), blade: GALVANISED, accent: WARD_LINEN, glow: MARROW, skin: [Skin::new(milled, mill, mill).gap(d.range(17.0, 23.0)).over(METAL), Skin::none()], mark: Some(Stamp::words("NET", 'x')), ..BARE }
}
/// Second, then. There was a word with the judge.
pub fn blue_ribbon(d: &mut Dice) -> Look {
    let sash = Skin::new(skin::regimental, RIBBON, DAIRY_WHITE).size(5.0).gap(d.range(13.0, 19.0)).lean(1.0).at(d.f()).over(METAL);
    Look { metal: CHESTNUT, dark: COW_BLACK, trim: CALF_GOLD, wood: RIBBON, wrap: RIBBON.toned(0.7, 0.9).weave(Weave::Wrap), blade: SILVER, accent: DAIRY_WHITE, glow: MARROW, skin: [sash, Skin::none()], mark: UNMARKED, ..BARE }
}
pub fn milk_and_slate(d: &mut Dice) -> Look {
    let milk = Skin::new(skin::halves, CHINA, HEAD_BLACK).at(d.range(0.40, 0.60)).lean(if d.chance(0.5) { 1.0 } else { -1.0 }).over(METAL);
    Look { metal: MILKSHED, dark: HEAD_BLACK, trim: STAINLESS.weave(Weave::Plain).toned(0.92, 1.0), wood: MILKSHED.toned(1.5, 1.0), wrap: RUBBER, blade: MILKSHED.toned(1.25, 1.2).clump(2.4), accent: CHINA, glow: MARROW, skin: [milk, Skin::none()], mark: Some(Stamp::drawn(*d.pick(&[PLATE_17, PLATE_23, PLATE_64]))), ..BARE }
}
/// Nothing inside the blue is to be touched.
pub fn sterile_field(d: &mut Dice) -> Look {
    let blue = DRAPE.turned(d.range(-10.0, 14.0));
    Look { metal: blue, dark: HEAD_BLACK, trim: STAINLESS.weave(Weave::Plain), wood: SURGERY_GREEN, wrap: blue.toned(0.62, 0.9).weave(Weave::Wrap), blade: SILVER, accent: DAIRY_WHITE, glow: MARROW, ..BARE }
}
/// For visitors.
pub fn the_good_china(d: &mut Dice) -> Look {
    let print = Skin::new(row, CHINA_RED, CALF_GOLD).rows(TRANSFER).gap(1.0).over(METAL);
    let gilt = if d.chance(0.5) { Skin::new(skin::corners, CALF_GOLD, CALF_GOLD).size(2.0) } else { Skin::new(skin::piping, CALF_GOLD, CALF_GOLD) };
    Look { metal: CHINA, dark: CHINA_RED.toned(0.42, 0.8), trim: CALF_GOLD, wood: CHINA_RED.toned(0.62, 1.0), wrap: CHINA_RED.toned(0.5, 1.0), blade: CHINA.sheen(0.6), accent: CHINA_RED, glow: MARROW, skin: [print, gilt.over(METAL)], mark: UNMARKED, ..BARE }
}
/// They had been told not to.
pub fn golden_calf(d: &mut Dice) -> Look {
    Look { metal: CALF_GOLD.turned(d.range(-5.0, 5.0)), dark: COW_BLACK, trim: AWNING_RED.toned(0.9, 1.0), wood: COW_BLACK.toned(1.2, 1.0).sheen(0.5), wrap: AWNING_RED.toned(0.65, 1.0), blade: CALF_GOLD, accent: CHINA, glow: MARROW, ..BARE }
}
pub fn brindle(d: &mut Dice) -> Look {
    let coat = Skin::new(skin::tiger, NIGHT_HIDE, NIGHT_HIDE).size(d.range(1.6, 2.4)).gap(d.range(1.6, 2.6)).over(METAL);
    Look { metal: BRINDLE.turned(d.range(-8.0, 8.0)), dark: HEAD_BLACK, trim: HEAD_GREY.toned(1.0, 0.4), wood: HEAD_LEATHER, wrap: HEAD_LEATHER, blade: BONE.toned(1.02, 0.9), accent: BONE, glow: MARROW, skin: [coat, Skin::none()], mark: UNMARKED, ..BARE }
}
/// It has been in there since Tuesday.
pub fn not_yet_hosed(d: &mut Dice) -> Look {
    let muck = Skin::new(stood_in, YARD_MUD, YARD_MUD).size(0.14).at(d.range(0.24, 0.36)).over(METAL | DARK | TRIM);
    Look { metal: GALVANISED.toned(d.range(0.92, 1.02), 1.0), dark: IRON.toned(0.85, 0.8), trim: HEAD_GREY.toned(0.92, 0.6), wood: GLAZED_GREEN.toned(0.95, 0.65).sheen(0.25), wrap: RUBBER, blade: HEAD_EDGE, accent: BONE.toned(1.05, 1.2), glow: MARROW, skin: [muck, Skin::none()], ..BARE }
}
/// Put an ear to it.
pub fn it_has_a_pulse(d: &mut Dice) -> Look {
    let beat = Skin::new(beating, PULSE, PULSE).gap(d.range(11.0, 15.0)).over(METAL);
    Look { metal: HEART_LIVID.turned(d.range(-10.0, 14.0)), dark: HEART_PLUM.toned(0.6, 0.8), trim: WASHED.toned(0.72, 0.6), wood: HEART_PLUM.toned(1.1, 1.1), wrap: HEART_PLUM.weave(Weave::Wrap), blade: EDGE_DARK, accent: BONE, glow: MARROW, skin: [beat, Skin::none()], mark: UNMARKED, ..BARE }
}
/// There is a drain in the middle.
pub fn wipes_clean(d: &mut Dice) -> Look {
    let wall = Skin::new(tiled, CHINA, CHINA).size(4.0).gap(4.0).over(METAL);
    Look { metal: GLAZED_GREEN.turned(d.range(-16.0, 24.0)).toned(1.06, 1.0), dark: HEAD_BLACK, trim: CHINA, wood: COW_BLACK.toned(1.2, 1.0), wrap: COW_BLACK.weave(Weave::Check), blade: SILVER, accent: HEAD_BRASS, glow: MARROW, skin: [wall, Skin::none()], ..BARE }
}
/// Black horn, rubbed with a thumb for a winter, and bone let into it.
pub fn thumbed_horn(d: &mut Dice) -> Look {
    let let_in = Skin::new(row, BONE, BONE).rows(*d.pick(&[HOOVES, HORNS])).gap(2.0).over(METAL);
    Look { metal: HORN.toned(1.15, 1.2), dark: COW_BLACK.toned(0.75, 1.0), trim: BONE, wood: CHESTNUT.toned(1.25, 1.1), wrap: HEAD_LEATHER, blade: OLD_SILVER, accent: CALF_GOLD, glow: MARROW, skin: [let_in, Skin::none()], mark: UNMARKED, ..BARE }
}
