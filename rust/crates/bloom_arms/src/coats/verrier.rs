//! Maison Verrier: gilt, walnut, and a case lined with velvet. What it paints with.
//!
//! Off `concept_special_shotgun_00`: steel that is black with one long soft light on it, gold in small places and nowhere else,
//! and walnut the colour of strong tea. That one is court black. Whatever else a customer may ask for, it is kept to the same
//! rule: one large quiet thing, one dark one beside it, gold or silver where they meet, and a single colour out of the case.

use super::*;
use crate::paint::Facing;

// (`MV_`, as on the lid of the case: what is only this house's, and not to be taken for another maker's of the same name)
mats! {
    /// gold as it is on the plates of the picture: ochre, and pink where it turns to the light
    MV_GILDING "court gilding" [0x62431E, 0x795426, 0x92662D, 0xB37932, 0xCD9059, 0xCBB372], fall(0.8), grain(0.4), sheen(0.75);
    /// leaf, laid yesterday: brown in the corners and lemon on the edge
    MV_GOLD_LEAF "gold leaf" [0x703F19, 0x91591D, 0xB1761F, 0xCA973B, 0xDDBB68, 0xF2DE95], fall(0.7), grain(0.6), belly(1.1), edge(0.6), sheen(0.75);
    /// the same after forty seasons of gloves
    MV_HANDLED_GILT "gilt that has been handled" [0x553820, 0x694926, 0x7D5C2B, 0x8E7039, 0x9C8551, 0xAB9A69], fall(0.6), grain(0.8), sheen(0.55);
    MV_SILVER_LEAF "silver leaf" [0x585760, 0x727279, 0x8D8E94, 0xADAAAF, 0xCEC8C7, 0xE9E8E3], fall(0.65), grain(0.6), belly(1.1), edge(0.6), sheen(0.8);
    /// grey steel out of the hardening pit: blue, and violet where the bone charcoal has lain against it
    MV_CASE_COLOUR "case colours" [0x2D3444, 0x3A4656, 0x47576B, 0x55697D, 0x657C8F, 0x768FA1], fall(0.5), grain(0.9), clump(2.4), belly(1.2), fleck((0x6E5A7C, 0.20)), sheen(0.5);
    MV_PLUM "plum brown" [0x2C1121, 0x3D1C2E, 0x50273B, 0x623447, 0x754252, 0x87515D], fall(0.5), grain(0.6), belly(1.4), sheen(0.45);
    MV_SLEEVE "sleeve iron" [0x2C2522, 0x342E2B, 0x3E3834, 0x4A423F, 0x564E4B, 0x665D5A], fall(0.5), belly(0.4);
    /// polished until it has gone black by itself
    MV_JET "jet" [0x141518, 0x1D1E22, 0x26282E, 0x2F323A, 0x393D47, 0x424854], fall(0.55), grain(0.4), belly(1.6), edge(0.7), sheen(0.55);
    /// steel for going out in the rain with
    MV_MOORLAND "moorland steel" [0x162214, 0x233020, 0x323F2C, 0x414E39, 0x515E47, 0x626E55], fall(0.5), grain(0.45), belly(1.3), edge(0.5), sheen(0.35);
    /// the sky, when the lamps have been lit
    MV_DUSK "dusk blue" [0x1B2140, 0x24335A, 0x2E4673, 0x3B5B89, 0x4E719C, 0x6789AC], fall(0.65), grain(0.4), belly(1.5), edge(0.5), sheen(0.55);
    MV_MIDNIGHT "midnight" [0x16172E, 0x202343, 0x29315A, 0x344070, 0x3F5183, 0x4A6297], fall(0.5), grain(0.35), belly(1.4), edge(0.5), sheen(0.45);
    /// walnut out of the south, waxed: red-brown, and one can see it is wood
    MV_CABINET "cabinet walnut" [0x36180F, 0x492517, 0x5E321F, 0x724229, 0x845336, 0x966543], fall(0.35), belly(1.2), weave(Weave::Grain), fleck((0x7A4A22, 0.14)), sheen(0.2);
    MV_CABINET_CUT "cabinet walnut, chequered" [0x2C130C, 0x3E1E13, 0x512A1A, 0x643823, 0x76482E, 0x88593A], fall(0.3), grain(0.6), weave(Weave::Check), sheen(0.15);
    MV_ROSEWOOD "rosewood" [0x2D1516, 0x3F1F1F, 0x522A28, 0x653631, 0x78443B, 0x8B5243], fall(0.35), weave(Weave::Grain), fleck((0x3E2A2C, 0.12)), sheen(0.2);
    MV_SATINWOOD "satinwood" [0x7A502E, 0x8F6337, 0xA47641, 0xB68C50, 0xC7A366, 0xD7BA7D], fall(0.35), weave(Weave::Grain), sheen(0.2);
    MV_PEAR "stained pear" [0x5E402F, 0x715039, 0x846044, 0x967251, 0xA68561, 0xB79971], fall(0.35), weave(Weave::Grain), sheen(0.1);
    MV_IVORY "ivory" [0xA89579, 0xB7A78B, 0xC7BA9E, 0xD7CCB3, 0xE7DFCA, 0xF7F2E2], fall(0.5), grain(0.5), belly(0.9), edge(0.5), sheen(0.45);
    /// what the case is lined with. It has kept the shape of the thing
    MV_VELVET "case velvet" [0x470617, 0x5D0D21, 0x73152A, 0x892133, 0x9D303D, 0xB23E46], fall(0.35), grain(0.5), sheen(0.05);
    MV_CLARET "claret" [0x3E0617, 0x530D21, 0x6A1629, 0x802332, 0x94333B, 0xA94344], fall(0.55), grain(0.35), belly(1.4), edge(0.7), sheen(0.45);
    MV_PEACOCK "peacock" [0x00272F, 0x003941, 0x004D53, 0x006163, 0x1B7672, 0x318B81], fall(0.6), grain(0.35), belly(1.4), edge(0.6), sheen(0.5);
    /// green stone in bands, sawn thin
    MV_MALACHITE "malachite" [0x003F2F, 0x03543F, 0x126B4F, 0x2A8261, 0x459874, 0x5EAE89], fall(0.3), grain(0.3), belly(0.6), weave(Weave::Damask), sheen(0.5);
    MV_TORTOISE "tortoiseshell" [0x65280D, 0x7D3814, 0x964919, 0xAD5D24, 0xC27434, 0xD58B44], fall(0.5), grain(0.5), belly(1.0), edge(0.4), sheen(0.6);
    MV_SHELL_BROWN "shell brown" [0x27140D, 0x351D14, 0x43271B, 0x513122, 0x603C2A, 0x6F4831], fall(0.5), grain(0.5), belly(1.0), sheen(0.5);
    MV_POWDER "powder pink" [0xA56F78, 0xB8838A, 0xCB989C, 0xDCAEAF, 0xEAC6C3, 0xF8DED9], fall(0.45), grain(0.4), belly(1.0), edge(0.5), sheen(0.4);
    MV_DOVE "dove grey" [0x56545B, 0x68656C, 0x7A777E, 0x90888D, 0xA49C9A, 0xB4B1AB], fall(0.45), grain(0.5), belly(1.1), edge(0.4), sheen(0.4);
    MV_SUGAR_VIOLET "sugared violet" [0x3F2D5B, 0x553F74, 0x6C528E, 0x8468A4, 0x9D7FB6, 0xB696C9], fall(0.5), grain(0.4), belly(1.1), edge(0.5), sheen(0.4);
    MV_CHAMPAGNE "champagne" [0x896F55, 0x9F8666, 0xB49D78, 0xC8B68E, 0xDDCFA8, 0xF2E8C3], fall(0.55), grain(0.5), belly(1.2), edge(0.6), sheen(0.7);
    /// and what it came in
    MV_BOTTLE "bottle green" [0x0F2418, 0x173423, 0x20452F, 0x2B573B, 0x3A6A4A, 0x4E7F5C], fall(0.55), grain(0.4), belly(1.3), edge(0.7), sheen(0.6);
    MV_SEVRES "porcelain blue" [0x0C2352, 0x13356A, 0x1A4784, 0x245B9C, 0x336FB0, 0x4284C5], fall(0.5), grain(0.35), belly(1.2), edge(0.6), sheen(0.55);
    MV_CHINA "porcelain white" [0xA3A6AC, 0xB5B8BB, 0xC7C9C9, 0xD8D9D6, 0xE7E7E1, 0xF6F5EF], fall(0.5), grain(0.4), belly(0.9), edge(0.6), sheen(0.55);
    MV_ABSINTHE "absinthe" [0x426648, 0x577D52, 0x709359, 0x8BA865, 0xA7BE78, 0xC3D48D], fall(0.6), grain(0.4), belly(1.2), edge(0.5), sheen(0.55);
    MV_DUCK_EGG "duck-egg" [0x5A787B, 0x6C8C8E, 0x7EA0A1, 0x94B5B3, 0xADC9C5, 0xC7DDD8], fall(0.45), grain(0.4), belly(1.0), edge(0.4), sheen(0.35);
    MV_STRAW "straw" [0x83592E, 0x996D34, 0xAE823A, 0xC1994A, 0xD1B163, 0xE2C97D], fall(0.6), grain(0.6), belly(1.0), edge(0.4), sheen(0.6);
    MV_NACRE "nacre" [0x9092A1, 0xA9ABB6, 0xC4C1C9, 0xD8D2D2, 0xE8E2DB, 0xF7F3ED], fall(0.35), grain(0.8), clump(2.4), fleck((0xA8C8D0, 0.16)), sheen(0.75);
    /// it was somebody's winter coat, and he is still looking for it
    MV_ERMINE "ermine" [0xA7A096, 0xB7B0A5, 0xC8C1B6, 0xD8D2C7, 0xE7E2D8, 0xF6F3EB], fall(0.55), grain(0.9), clump(1.0), sheen(0.05);
    /// what gentlemen wear to be rude to pheasants
    MV_TWEED "tweed" [0x3A3420, 0x4B442B, 0x5C5537, 0x6E6644, 0x807752, 0x938961], fall(0.25), grain(0.3), weave(Weave::Twill), sheen(0.05);
}

/// Silk, enamel and cut stones are all of one colour with this house: whatever the case is lined with. Where that is too like the
/// steel it lies on, they are gold.
pub fn silk(l: &Look) -> Mat {
    if l.accent.apart(&l.metal) > 0.09 { l.accent.weave(Weave::Plain) } else { l.trim.weave(Weave::Plain) }
}
/// Mother-of-pearl, with a breath of the same colour in it.
pub fn nacre(l: &Look) -> Mat {
    MV_NACRE.stained(l.accent.ramp[4], 0.12)
}

// ------------------------------------------------------------- drawings of the house

/// Lozenges, point to point, as on Harlequin. `size` is how long their sides are.
fn lozenges(k: &Skin, q: &Spot) -> Ink {
    let n = k.size.max(2.0) as i32;
    if q.h < 4 && !matches!(q.way, Facing::End) {
        // (there is no room for a point on a barrel: patches then, and each beside one of the other kind)
        let round = matches!(q.way, Facing::Lower | Facing::Under) as i32 + (q.side < 0) as i32;
        return skin::one((q.s.div_euclid(n - 1) + round) & 1 == 0);
    }
    skin::one(((q.s + q.t).div_euclid(n) + (q.s - q.t).div_euclid(n)) & 1 == 0)
}
/// The broad flank of a stock: whatever is let into the middle of it wants that place to itself.
fn broad(q: &Spot) -> bool {
    q.slot == Slot::Stock && q.h >= 5 && q.w >= 8 && q.way == Facing::Side
}
/// Stringing: a line along the rim, as on the lid of a good box. (Behind there is a butt plate already.)
fn stringing(q: &Spot) -> Ink {
    skin::one(q.u > 0 && (q.v == 0 || q.v == q.h - 1 || q.u == q.w - 1))
}
/// A line from one end to the other, on whatever is long enough for one to follow it with the eye; a short face is let alone,
/// and a stock has it round the rim.
fn drawn_out(k: &Skin, q: &Spot) -> Ink {
    if broad(q) { return stringing(q); }
    if q.w < 8 || matches!(q.way, Facing::Top | Facing::Under) { skin::LEAVE } else if q.h < 3 { skin::one(q.way == Facing::Upper && q.v == q.h - 1) } else { skin::line(k, q) }
}
/// A row of something along the middle of every face, whole and as many as go on it. A drawing may come in several sizes, the
/// largest first and an empty row between one and the next: each face gets the largest that it has room for.
fn border(k: &Skin, q: &Spot) -> Ink {
    // (one of them by itself on a short face is not a row, it is a stain; and half of one that looks out from behind a stock's
    // gold diamond is another)
    // (and one row to a barrel: along the middle of it, and not another on every slant)
    if q.w < 9 || q.slot == Slot::Stock || q.way == Facing::Lower || q.way == Facing::Upper && q.h < 4 {
        return skin::LEAVE;
    }
    match k.rows.split(|r| r.is_empty()).find(|r| (r.len() as i32) < q.h) {
        Some(r) => skin::frieze(&Skin { rows: r, ..*k }, q),
        None => skin::LEAVE,
    }
}
/// One broad ribbon over the whole of it, from `at` of the way on, `size` squares wide, with an edge of the second colour.
fn sash(k: &Skin, q: &Spot) -> Ink {
    // (counted in whole squares from where it begins, or its edge would be there on one part and not on the next)
    let from = (k.at * q.s as f32 / q.along.max(0.02)).round() as i32;
    let x = q.s + (q.t as f32 * k.lean).round() as i32 - from;
    if x < 0 || x >= k.size as i32 { skin::LEAVE } else if x == 0 || x == k.size as i32 - 1 { skin::TWO } else { skin::ONE }
}

/// Wallpaper, but nothing in it is ever cut in two: on a face with room for no more than one row there is one, in the largest
/// size that goes on it (`rows` as for a [`border`]); every other face begins half a drawing further on.
fn paper(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End) || q.w < 5 {
        return skin::LEAVE;
    }
    let Some(r) = k.rows.split(|r| r.is_empty()).find(|r| r.len() as i32 <= q.h) else { return skin::LEAVE };
    let (w, h, gap) = (r.iter().map(|r| r.len()).max().unwrap_or(1) as i32, r.len() as i32, k.gap as i32);
    // (what is only one square high is far from the next one, and alone on its face)
    if h == 1 && matches!(q.way, Facing::Lower | Facing::Under) {
        return skin::LEAVE;
    }
    let (gap, n) = if h == 1 { (gap * 2, 1) } else { (gap, ((q.h + gap) / (h + gap)).max(1)) };
    let y = q.v - (q.h - n * (h + gap) + gap) / 2;
    if y < 0 || y >= n * (h + gap) || y % (h + gap) >= h {
        return skin::LEAVE;
    }
    let row = y / (h + gap) + matches!(q.way, Facing::Upper | Facing::Under) as i32;
    let x = (q.s + (row & 1) * (w + gap) / 2).rem_euclid(w + gap);
    match r[(y % (h + gap)) as usize].as_bytes().get(x as usize) {
        Some(b'1') => skin::ONE,
        Some(b'2') => skin::TWO,
        _ => skin::LEAVE,
    }
}
/// A row of small scenes, no two the same; and round a stock a line, as round a plate. (There is a gold diamond where the sheep
/// ought to be.)
fn scenery(k: &Skin, q: &Spot) -> Ink {
    if q.slot != Slot::Stock { skin::script(k, q) } else if broad(q) { stringing(q) } else { skin::LEAVE }
}
/// Rings within rings, as the stone has them when it is sawn across: the first colour, what is there, the second, and over again.
fn sawn(k: &Skin, q: &Spot) -> Ink {
    let (a, b) = (k.size.max(4.0), k.gap.max(3.0));
    let (cx, cy) = ((q.s as f32 / a).floor() as i32, (q.t as f32 / b).floor() as i32);
    let mut near = f32::MAX;
    for i in cx - 1..=cx + 1 {
        for j in cy - 1..=cy + 1 {
            let (x, y) = ((i as f32 + 0.2 + 0.6 * q.luck(i, j)) * a, (j as f32 + 0.2 + 0.6 * q.luck(i + 31, j)) * b);
            near = near.min(((x - q.s as f32).powi(2) * 0.45 + (y - q.t as f32).powi(2)).sqrt());
        }
    }
    match near.round() as i32 % 4 { 0 => skin::ONE, 2 => skin::TWO, _ => skin::LEAVE }
}

const LILIES: &[&str] = &["..1..", "1.1.1", "11111", "..2..", ".111.", "", "1.1", "111", ".2.", "", ".1."];
const KEYS: &[&str] = &["111.", "1.1.", "1.11", "", "11.."];
/// (The stalk goes all the way, and the leaves stand on it, one above and one below.)
const LAUREL: &[&str] = &[".1..", "1111", "...1"];
const TENDRIL: &[&str] = &[".111....", "11.11..1", "....1111"];
const DIAMONDS: &[&str] = &[".1.", "121", ".1.", "", ".2."];
const BEES: &[&str] = &["11.11", ".121.", "..2..", "..1..", "", "1.1", "121"];
const SWAGS: &[&str] = &["2....", "11..1", ".111.", "", "2....", ".111."];
const ROSES: &[&str] = &[".11.", "1221", "1221", ".11.", "", ".1.", "121", ".1."];
const STARS: &[&str] = &[".1......", "121....2", ".1......", "", "1....2.."];
const EYES: &[&str] = &[".11.", "1221", "1221", ".11.", "", ".1.", "121", ".1.", "", "121"];
const BRIARS: &[&str] = &[".11..", "1..1.", "1.111", ".11.1", "..11.", "", ".11.", "1.11", ".11."];
/// A tree, a sheep, somebody's folly, a swallow, a boat.
const TOILE: &[&str] = &[
    ".111.", "11111", "..2..", ".222.", //
    "111..", "11111", ".111.", ".2.2.", //
    "..1..", ".111.", ".1.1.", "11111", //
    "1...1", ".1.1.", "..1..", ".....", //
    "..11.", "..111", "22222", ".222.", //
];
const SPRIGS: &[&str] = &["1..1..", ".11.2.", "1..1.."];

pub const COAT: Coat = Coat {
    book: &[
        Page { name: "a gold line", weight: 1.5, least: 1, skin: |l, d| Skin::new(drawn_out, l.trim, l.trim).size(1.0).gap(0.0).at(d.range(0.2, 0.5)).over(METAL | WOOD) },
        Page { name: "corners", weight: 1.4, least: 1, skin: |l, d| Skin::new(skin::corners, l.trim, l.trim).size(d.range(2.0, 4.0)).over(METAL | DARK | WOOD) },
        Page { name: "key pattern", weight: 1.2, least: 2, skin: |l, _| Skin::new(border, l.trim, l.trim).rows(KEYS).gap(0.0).over(METAL | WOOD) },
        Page { name: "laurel", weight: 1.1, least: 1, skin: |l, _| Skin::new(border, l.trim, l.trim).rows(LAUREL).gap(0.0).over(METAL | WOOD) },
        Page { name: "lilies", weight: 1.0, least: 3, skin: |l, _| Skin::new(border, l.trim, l.trim.toned(0.8, 1.0)).rows(LILIES).gap(3.0).over(METAL | WOOD) },
        Page { name: "diamonds", weight: 1.1, least: 2, skin: |l, d| Skin::new(border, l.trim, l.accent).rows(DIAMONDS).gap(*d.pick(&[3.0, 4.0])).over(METAL | WOOD) },
        Page { name: "a tendril", weight: 1.2, least: 2, skin: |l, _| Skin::new(border, l.trim, l.trim).rows(TENDRIL).gap(0.0).over(METAL | WOOD) },
        Page { name: "bees", weight: 0.7, least: 3, skin: |l, _| Skin::new(border, l.trim, l.dark).rows(BEES).gap(4.0).over(METAL | WOOD) },
        Page { name: "dipped in gold", weight: 0.9, least: 2, skin: |l, d| Skin::new(skin::fade, l.trim, l.trim).size(3.0).at(d.range(0.76, 0.88)).over(METAL | DARK) },
        Page { name: "the order of something", weight: 0.8, least: 3, skin: |l, d| Skin::new(sash, l.accent, l.trim).size(5.0).lean(1.0).at(d.range(0.52, 0.72)).over(METAL | WOOD) },
        Page { name: "swags", weight: 0.8, least: 2, skin: |l, _| Skin::new(border, l.trim, l.accent).rows(SWAGS).over(METAL | WOOD) },
        Page { name: "roses", weight: 0.7, least: 3, skin: |l, _| Skin::new(border, l.accent, l.trim).rows(ROSES).gap(3.0).over(METAL | WOOD) },
        Page { name: "rings", weight: 1.0, least: 0, skin: |l, d| Skin::new(skin::stripes, l.trim, l.trim).size(1.0).gap(*d.pick(&[5.0, 7.0])).over(METAL).only(skin::slot(Slot::Barrel) | skin::slot(Slot::Muzzle)) },
        Page { name: "parquet", weight: 0.7, least: 2, skin: |l, _| { let m = l.wood.toned(if l.wood.light() > 0.36 { 0.74 } else { 1.4 }, 1.0); Skin::new(lozenges, m, m).size(4.0).over(WOOD) } },
    ],
    marks: &[
        Stamp::drawn(LILY).weight(1.4), Stamp::drawn(CROWN).least(2), Stamp::drawn(MONOGRAM).weight(1.4), Stamp::drawn(SWAN).least(1), Stamp::drawn(MASK).least(2), Stamp::drawn(GLOVE), Stamp::drawn(ARMS).least(3), Stamp::drawn(BLOOM).weight(0.8),
        Stamp::number(1, 'e').weight(0.6), Stamp::number(2, 'e'), Stamp::number(3, 'd').weight(0.8), Stamp::drawn(INITIALS).weight(1.2), Stamp::words("NO.2", 'd').weight(0.5), Stamp::drawn(BEE).weight(0.7), Stamp::words("TOI", 'e').weight(0.4),
    ],
    laid: [8, 22, 44, 68, 88, 0],
    marked: [14, 38, 50, 60, 70, 0],
};

const LILY: &[&str] = &[
    "...f...",
    "...e...",
    ".e.e.e.",
    "ee.e.ee",
    "e.eee.e",
    ".ddddd.",
    "...d...",
    "..d.d..",
];
const CROWN: &[&str] = &[
    "f..f..f",
    "e.eee.e",
    "eeeeeee",
    "dwdwdwd",
    "ddddddd",
];
/// The two letters in a ring, as on the lid of the case.
const MONOGRAM: &[&str] = &[
    "..eeeeeee..",
    ".e.......e.",
    "e.f...f.f.e",
    "e.ff.ff.f.e",
    "e.f.f.ffd.d",
    "d.d...d...d",
    ".d.......d.",
    "..ddddddd..",
];
const SWAN: &[&str] = &[
    ".ff......",
    "wf.......",
    ".f..fff..",
    ".fffffff.",
    "..ddddd..",
];
const MASK: &[&str] = &[
    "ee...ee",
    "eeeeeee",
    "e##e##e",
    "ddddddd",
    ".dd.dd.",
];
const GLOVE: &[&str] = &[
    "W.W.W..",
    "W.W.W.W",
    "WWWWW.W",
    "VWWWWWW",
    ".VVVVV.",
    ".eeeee.",
];
const ARMS: &[&str] = &[
    "eeeeeee",
    "ewwwXXe",
    "ewwwXXe",
    "eXXXwwd",
    "dXXXwwd",
    ".dXwwd.",
    "..ddd..",
];
/// A rose, somewhat open, and a leaf on either side of the stalk.
const BLOOM: &[&str] = &[
    ".wwww.",
    "wuuwvw",
    "wvwuuw",
    "wuwwvw",
    ".vuuv.",
    "dd.d..",
    ".ddddd",
    "...d..",
];
/// (Written out by hand: an M wants five squares, and with three it is taken for something else.)
const INITIALS: &[&str] = &[
    "f...f.f.f",
    "ff.ff.e.e",
    "e.e.e.e.e",
    "e...e.e.e",
    "d...d..d.",
];
const BEE: &[&str] = &[
    "XX...XX",
    "WXX.XXW",
    ".WXeXW.",
    "..###..",
    "..eee..",
    "..###..",
    "...d...",
];

// ------------------------------------------------------------- finishes

/// How everybody imagines it: hardened steel, a little gold, walnut, and whatever the case was lined with that year.
pub fn case_and_gilt(d: &mut Dice) -> Look {
    let lining = *d.pick(&[MV_VELVET, MV_VELVET, MV_BOTTLE.sheen(0.05), MV_IVORY]);
    Look { metal: MV_CASE_COLOUR.toned(d.range(0.94, 1.06), 1.0), dark: MV_JET, trim: MV_GOLD_LEAF, wood: MV_CABINET, wrap: MV_CABINET_CUT, blade: MV_SILVER_LEAF, accent: lining, glow: LAMP, ..BARE }
}
pub fn court_black(_: &mut Dice) -> Look {
    Look { metal: BLACKING, dark: BLACKING.toned(1.34, 1.1), trim: MV_GILDING, wood: OILED, wrap: CHEQUER, blade: SILVER, accent: MV_SLEEVE, glow: LAMP, ..BARE }
}
/// No gold on it at all. He has asked for that.
pub fn for_the_gamekeeper(d: &mut Dice) -> Look {
    Look { metal: MV_MOORLAND.toned(d.range(0.95, 1.1), 1.0), dark: MV_JET.toned(0.9, 0.5), trim: MV_SILVER_LEAF.toned(d.range(0.82, 0.9), 0.6), wood: MV_PEAR.toned(d.range(0.86, 1.0), 0.95), wrap: LEATHER, blade: EDGE, accent: MV_TWEED, glow: LAMP, ..BARE }
}
pub fn plum_and_straw(d: &mut Dice) -> Look {
    Look { metal: MV_PLUM.turned(d.range(-8.0, 8.0)), dark: MV_JET, trim: MV_SILVER_LEAF, wood: MV_STRAW.toned(d.range(0.94, 1.04), 1.0).weave(Weave::Grain).belly(0.7).sheen(0.2), wrap: MV_PLUM.toned(0.85, 0.9).weave(Weave::Check).sheen(0.05), blade: MV_SILVER_LEAF, accent: MV_IVORY, glow: LAMP, ..BARE }
}
/// Blue, going to violet at the foot, and the last of the light on the edges of it.
pub fn an_hour_after_sunset(d: &mut Dice) -> Look {
    Look { metal: MV_DUSK.turned(d.range(-8.0, 6.0)).toned(d.range(0.95, 1.1), 1.0), dark: MV_JET, trim: ROSE, wood: MV_ROSEWOOD.toned(d.range(0.85, 0.95), 1.0), wrap: MV_ROSEWOOD.toned(0.75, 1.0).weave(Weave::Check), blade: MV_SILVER_LEAF, accent: MV_IVORY, glow: LAMP, ..BARE }
}
pub fn old_silver(d: &mut Dice) -> Look {
    Look { metal: OLD_SILVER.toned(d.range(0.92, 1.04), 1.0), dark: MV_JET, trim: MV_HANDLED_GILT.toned(1.05, 1.15), wood: EBONY, wrap: EBONY.weave(Weave::Check), blade: FOLDED, accent: MV_VELVET, glow: LAMP, ..BARE }
}
/// And the wood is white. It stood in a room with forty mirrors.
pub fn gilt_all_over(d: &mut Dice) -> Look {
    let seat = *d.pick(&[MV_SEVRES, MV_VELVET, MV_MALACHITE.weave(Weave::Plain)]);
    Look { metal: MV_GOLD_LEAF.toned(d.range(0.95, 1.02), 1.0), dark: MV_SHELL_BROWN, trim: MV_SILVER_LEAF, wood: MV_CHINA, wrap: seat.sheen(0.05), blade: FOLDED, accent: seat, glow: LAMP, ..BARE }
}
/// By the day, with a deposit. The gilt has gone where other people's hands were.
pub fn hired_for_the_evening(d: &mut Dice) -> Look {
    Look { metal: MV_HANDLED_GILT.toned(d.range(1.04, 1.14), 1.12), dark: MV_JET.toned(0.95, 0.5), trim: MV_SILVER_LEAF.toned(d.range(0.88, 0.94), 0.3), wood: MV_JET.toned(1.05, 0.4).sheen(0.2), wrap: TAPE, blade: EDGE, accent: MV_VELVET.toned(0.85, 0.7), glow: LAMP, mark: d.chance(0.5).then_some(Stamp::number(2, 'j')), ..BARE }
}
/// Made for the stage, and not to be looked at from nearer than the third row. It fires all the same.
pub fn the_understudy(d: &mut Dice) -> Look {
    Look { metal: MV_DOVE.toned(d.range(0.94, 1.02), 0.8).sheen(0.2), dark: MV_SHELL_BROWN, trim: MV_HANDLED_GILT.toned(1.1, 1.2).sheen(0.3), wood: MV_CLARET.toned(d.range(0.92, 1.05), 0.85).sheen(0.15).grain(0.9), wrap: LEATHER, blade: MV_SILVER_LEAF, accent: MV_DUSK.toned(d.range(0.95, 1.1), 0.9), glow: LAMP, ..BARE }
}
/// All black, and one white line. It is thought to suit her.
pub fn the_widows_second_best(d: &mut Dice) -> Look {
    let line = Skin::new(drawn_out, MV_CHINA, MV_CHINA).size(1.0).gap(0.0).at(d.range(0.2, 0.4)).over(METAL | WOOD);
    Look { metal: MV_JET.toned(1.3, 0.6), dark: MV_JET.toned(0.75, 0.4), trim: MV_CHINA, wood: MV_JET.toned(1.05, 0.3).sheen(0.2), wrap: TAPE, blade: MV_SILVER_LEAF, accent: MV_SUGAR_VIOLET, glow: LAMP, skin: [line, Skin::none()], ..BARE }
}
pub fn powder_and_dove(d: &mut Dice) -> Look {
    Look { metal: MV_POWDER.turned(d.range(-10.0, 8.0)).toned(1.0, 1.25), dark: MV_DOVE.toned(0.56, 1.0), trim: MV_SILVER_LEAF.toned(0.93, 0.9), wood: MV_DOVE.toned(d.range(0.8, 0.88), 1.0), wrap: MV_DOVE.toned(0.62, 1.0).weave(Weave::Check).sheen(0.05), blade: MV_SILVER_LEAF, accent: MV_CLARET, glow: LAMP, ..BARE }
}
/// Blue-green, with the freckles left on.
pub fn duck_egg(d: &mut Dice) -> Look {
    let freckles = Skin::new(skin::strewn, MV_DUCK_EGG.stained(0x5A3A26, 0.55), MV_SHELL_BROWN).rows(&["1"]).size(1.0).gap(2.0).at(0.55).over(METAL);
    Look { metal: MV_DUCK_EGG.turned(d.range(-10.0, 10.0)), dark: MV_SHELL_BROWN, trim: MV_HANDLED_GILT.toned(1.1, 1.1), wood: MV_CABINET, wrap: MV_CABINET_CUT, blade: MV_SILVER_LEAF, accent: MV_IVORY, glow: LAMP, skin: [freckles, Skin::none()], ..BARE }
}
/// Amber and brown in patches, under gold corners.
pub fn tortoiseshell(d: &mut Dice) -> Look {
    let shell = Skin::new(skin::camo, MV_SHELL_BROWN, MV_SHELL_BROWN).size(d.range(4.0, 6.0)).gap(0.62).over(METAL);
    let edged = Skin::new(skin::corners, MV_GOLD_LEAF, MV_GOLD_LEAF).size(3.0).over(METAL);
    Look { metal: MV_TORTOISE.turned(d.range(-6.0, 6.0)), dark: MV_SHELL_BROWN.toned(0.8, 0.8), trim: MV_GOLD_LEAF, wood: EBONY, wrap: EBONY.weave(Weave::Check), blade: MV_SILVER_LEAF, accent: MV_IVORY, glow: LAMP, skin: [shell, edged], ..BARE }
}
/// The country, drawn in blue on white by somebody who had never been there, and the sky all in one piece in front of it.
pub fn a_scene_in_blue(d: &mut Dice) -> Look {
    let blue = MV_SEVRES.turned(d.range(-10.0, 6.0));
    let scene = Skin::new(scenery, blue, blue.toned(1.4, 0.75)).rows(TOILE).size(4.0).gap(1.0).over(WOOD);
    let sprigs = Skin::new(border, MV_CHINA, MV_CHINA).rows(SPRIGS).gap(1.0).over(METAL);
    Look { metal: blue, dark: MV_MIDNIGHT.toned(0.85, 0.9), trim: MV_GOLD_LEAF, wood: MV_CHINA, wrap: blue.toned(0.9, 0.9).weave(Weave::Check), blade: MV_SILVER_LEAF, accent: blue.stained(0xDCEBF4, 0.5), glow: LAMP, skin: [scene, sprigs], ..BARE }
}
/// A bottle, and what was in it.
pub fn the_last_of_the_champagne(d: &mut Dice) -> Look {
    Look { metal: MV_CHAMPAGNE.turned(d.range(-6.0, 4.0)), dark: MV_BOTTLE.toned(0.7, 0.7), trim: MV_GOLD_LEAF.toned(0.94, 1.05), wood: MV_BOTTLE, wrap: MV_BOTTLE.toned(0.85, 0.9).weave(Weave::Check), blade: MV_SILVER_LEAF, accent: MV_CLARET, glow: LAMP, ..BARE }
}
/// Roses in black silk on black silk. One sees them when it is turned to the light, and hardly anybody has been given the time.
pub fn black_on_black(d: &mut Dice) -> Look {
    let silk = MV_JET.toned(1.8, 0.9);
    let roses = Skin::new(paper, silk, silk).rows(BRIARS).gap(4.0).over(METAL | WOOD);
    Look { metal: MV_JET.toned(1.24, 0.9), dark: MV_JET.toned(0.7, 0.4), trim: ROSE.toned(d.range(0.92, 1.04), 1.0), wood: MV_JET.toned(0.95, 0.4), wrap: TAPE, blade: MV_SILVER_LEAF, accent: MV_VELVET, glow: LAMP, skin: [roses, Skin::none()], ..BARE }
}
/// Pale green, and cloudy where the water has gone in.
pub fn the_green_hour(d: &mut Dice) -> Look {
    let cloud = MV_ABSINTHE.stained(0xF2F6DC, 0.62).toned(1.05, 0.9);
    let water = Skin::new(skin::fade, cloud, cloud).size(5.0).at(d.range(0.62, 0.78)).over(METAL);
    Look { metal: MV_ABSINTHE.turned(d.range(-6.0, 8.0)).toned(0.94, 1.1), dark: MV_BOTTLE.toned(0.75, 0.8), trim: MV_SILVER_LEAF, wood: EBONY, wrap: MV_BOTTLE.weave(Weave::Check), blade: MV_SILVER_LEAF, accent: MV_CHINA, glow: TANK, skin: [water, Skin::none()], ..BARE }
}
/// Sugar on the top of it, and leaves cut out of something green.
pub fn sugared_violets(d: &mut Dice) -> Look {
    let sugar = Skin::new(skin::frost, MV_SUGAR_VIOLET.stained(0xF6EEFA, 0.66), MV_CHINA).size(d.range(1.4, 2.2)).over(METAL);
    Look { metal: MV_SUGAR_VIOLET.turned(d.range(-8.0, 12.0)), dark: MV_PLUM.toned(0.85, 0.8), trim: MV_SILVER_LEAF, wood: MV_CHINA, wrap: MV_ABSINTHE.toned(0.72, 1.1).weave(Weave::Check).sheen(0.05), blade: MV_SILVER_LEAF, accent: MV_ABSINTHE, glow: LAMP, skin: [sugar, Skin::none()], ..BARE }
}
/// Red and gold, and the curtain is a little late.
pub fn first_night(d: &mut Dice) -> Look {
    let swags = Skin::new(border, MV_GOLD_LEAF, MV_GOLD_LEAF).rows(SWAGS).over(METAL);
    Look { metal: MV_CLARET.turned(d.range(-6.0, 8.0)).toned(d.range(1.0, 1.12), 1.05), dark: MV_JET, trim: MV_GOLD_LEAF, wood: MV_CABINET.toned(0.82, 0.9), wrap: MV_VELVET.toned(0.8, 1.0).weave(Weave::Hide), blade: MV_SILVER_LEAF, accent: MV_IVORY, glow: LAMP, skin: [swags, Skin::none()], ..BARE }
}
pub fn midnight_with_stars(d: &mut Dice) -> Look {
    let stars = Skin::new(paper, MV_GOLD_LEAF, MV_CHINA).rows(STARS).gap(2.0).over(METAL);
    Look { metal: MV_MIDNIGHT.turned(d.range(-8.0, 8.0)), dark: MV_JET.toned(0.9, 0.8), trim: MV_GOLD_LEAF, wood: EBONY, wrap: MV_MIDNIGHT.toned(0.8, 0.9).weave(Weave::Check).sheen(0.05), blade: MV_SILVER_LEAF, accent: MV_SILVER_LEAF, glow: LAMP, skin: [stars, Skin::none()], ..BARE }
}
pub fn ivory_and_rose(d: &mut Dice) -> Look {
    Look { metal: MV_IVORY, dark: MV_ROSEWOOD.toned(0.7, 0.8).weave(Weave::Plain), trim: ROSE.toned(d.range(0.88, 0.98), 1.15), wood: MV_ROSEWOOD, wrap: MV_ROSEWOOD.toned(0.8, 1.0).weave(Weave::Check), blade: MV_SILVER_LEAF, accent: d.pick(&[MV_CLARET, MV_PEACOCK, MV_SEVRES]).toned(1.1, 1.0), glow: LAMP, ..BARE }
}
/// Lozenges from one end to the other, and he is behind the curtain with it.
pub fn harlequin(d: &mut Dice) -> Look {
    let coat = *d.pick(&[MV_CLARET.toned(1.1, 1.05), MV_SEVRES, MV_MALACHITE.weave(Weave::Plain), MV_PLUM.toned(1.1, 1.4)]);
    let patches = Skin::new(lozenges, coat, coat).size(*d.pick(&[4.0, 5.0])).over(METAL);
    Look { metal: MV_IVORY, dark: MV_JET, trim: MV_GOLD_LEAF.toned(0.92, 1.05), wood: MV_JET.toned(1.1, 0.4), wrap: coat.toned(0.8, 0.9).weave(Weave::Check).sheen(0.05), blade: MV_SILVER_LEAF, accent: coat, glow: LAMP, skin: [patches, Skin::none()], ..BARE }
}
/// It has eyes. They are gold, and all of them are on somebody else.
pub fn all_eyes(d: &mut Dice) -> Look {
    let eyes = Skin::new(paper, MV_GOLD_LEAF, MV_SEVRES).rows(EYES).gap(4.0).over(METAL);
    Look { metal: MV_PEACOCK.turned(d.range(-16.0, -4.0)), dark: MV_JET, trim: MV_GOLD_LEAF, wood: MV_ROSEWOOD.toned(0.8, 0.8), wrap: MV_PEACOCK.toned(0.8, 0.9).weave(Weave::Scale), blade: MV_SILVER_LEAF, accent: MV_SEVRES.toned(1.15, 1.0), glow: LAMP, skin: [eyes, Skin::none()], ..BARE }
}
/// Out of a room in a palace. The room is still there, and has a gap in it.
pub fn malachite(d: &mut Dice) -> Look {
    let stone = MV_MALACHITE.weave(Weave::Plain).turned(d.range(-6.0, 6.0));
    let rings = Skin::new(sawn, stone.toned(1.3, 0.85), stone.toned(0.62, 1.0)).size(12.0).gap(9.0).over(METAL);
    Look { metal: stone, dark: MV_JET, trim: MV_GOLD_LEAF, wood: MV_JET.toned(1.05, 0.5), wrap: MV_BOTTLE.weave(Weave::Check), blade: FOLDED, accent: MV_IVORY, glow: LAMP, skin: [rings, Skin::none()], ..BARE }
}
