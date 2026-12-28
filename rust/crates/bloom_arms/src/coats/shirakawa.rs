//! Shirakawa: folded, lacquered, and older than the shop. What it paints with.
//!
//! Every weapon is one colour and one other: a deep lacquer with a single glint on it, a cord that is not of that colour, and
//! a very little gold. The steel goes from slate to nearly white, with one wave along it; what sort of slate, and what the
//! white leans to, belongs to the finish as much as the lacquer does, for on a sword there is not much else to see.

use super::*;
use crate::paint::{blend, Facing};

mats! {
    /// black lacquer, thirty coats of it: what light there is runs along the edge
    URUSHI "black urushi" [0x151315, 0x201D1F, 0x2B272A, 0x363236, 0x423C42, 0x4F484E], fall(0.6), grain(0.4), edge(0.9), belly(1.2), weave(Weave::Glass), sheen(0.7);
    /// red lacquer the colour of the inside of a plum
    CINNABAR "cinnabar lacquer" [0x39080F, 0x540E14, 0x71131A, 0x892423, 0x9C3B32, 0xAE5241], fall(0.6), grain(0.4), edge(0.8), belly(1.2), weave(Weave::Glass), sheen(0.7);
    /// and the colour of a gate that one walks through to get to a shrine
    GATE_RED "gate red" [0x540A0F, 0x750D0E, 0x981009, 0xB42A16, 0xC74C2F, 0xDA6946], fall(0.55), grain(0.4), edge(0.7), belly(1.1), weave(Weave::Glass), sheen(0.7);
    /// gold dust shaken into wet lacquer, and polished down to
    PEARSKIN "gold in lacquer" [0x3A1E12, 0x522D16, 0x6C3F1A, 0x86541F, 0x9E6C2B, 0xB48743], fall(0.55), grain(0.8), clump(2.2), belly(1.2), edge(0.8), fleck((0xB07A2A, 0.22)), sheen(0.7);
    SNOW_LACQUER "white lacquer" [0x92877E, 0xA89E94, 0xBFB5A9, 0xD7CEC1, 0xEBE4D8, 0xFAF7EF], fall(0.5), grain(0.4), edge(0.7), weave(Weave::Glass), sheen(0.7);
    PINE_LACQUER "green lacquer" [0x052319, 0x0C3525, 0x134731, 0x245A3E, 0x3B6C4C, 0x517E5A], fall(0.6), grain(0.4), edge(0.8), belly(1.2), weave(Weave::Glass), sheen(0.7);
    /// the blue of deep water, forty dips of it
    INDIGO_LACQUER "indigo lacquer" [0x101A3B, 0x192A57, 0x223B75, 0x2F4E8D, 0x3F639E, 0x5179AF], fall(0.6), grain(0.4), edge(0.8), belly(1.2), weave(Weave::Glass), sheen(0.7);
    /// what flashes past over the river before one has seen what it was
    KINGFISHER "kingfisher lacquer" [0x052F35, 0x034449, 0x005A5F, 0x137072, 0x328683, 0x4B9C95], fall(0.6), grain(0.4), edge(0.8), belly(1.2), weave(Weave::Glass), sheen(0.7);
    WISTERIA "wisteria lacquer" [0x433263, 0x59427E, 0x70539A, 0x8767B0, 0x9D7FBF, 0xB396CE], fall(0.6), grain(0.4), edge(0.7), belly(1.1), weave(Weave::Glass), sheen(0.7);
    /// black, until it is held up to the light
    PLUM_BLACK "plum black" [0x201019, 0x301925, 0x402332, 0x502E3E, 0x5F3B49, 0x6F4855], fall(0.6), grain(0.4), edge(0.9), belly(1.2), weave(Weave::Glass), sheen(0.7);
    /// the brown of a pond in the tenth month
    LEAF_BROWN "leaf brown lacquer" [0x21110D, 0x301C15, 0x40281D, 0x503526, 0x5F4331, 0x6E513C], fall(0.6), grain(0.4), edge(0.9), belly(1.2), weave(Weave::Glass), sheen(0.7);
    /// the sky with snow in it
    SNOW_SKY "snow sky" [0x212938, 0x2C3749, 0x38475A, 0x46566A, 0x546679, 0x647788], fall(0.55), grain(0.4), edge(0.6), belly(1.2), sheen(0.45);
    PERSIMMON "persimmon lacquer" [0x8C3715, 0xA64713, 0xC0580E, 0xD46F23, 0xE18B44, 0xEDA661], fall(0.55), grain(0.4), edge(0.6), belly(1.1), weave(Weave::Glass), sheen(0.7);
    /// green persimmons, pounded, and left in a tub until nobody goes near it: it keeps out the rain
    STAIN "persimmon stain" [0x592811, 0x6D3616, 0x82441B, 0x945527, 0xA36938, 0xB17C48], fall(0.45), grain(0.8), belly(1.2), weave(Weave::Grain), sheen(0.15);
    /// tea, whipped
    TEA "tea green" [0x414D28, 0x525E30, 0x646F38, 0x778144, 0x8C9254, 0xA1A364], fall(0.45), grain(0.6), belly(1.2), edge(0.5), sheen(0.2);
    /// grey, with a skin like a stone that has been in the river since before there was a bridge
    RIVER_STONE "river stone" [0x484E54, 0x575D63, 0x676D73, 0x767E82, 0x868F92, 0x96A1A1], fall(0.5), grain(0.7), clump(2.4), belly(1.4), edge(0.6), sheen(0.2);
    /// paper, oiled, with a light behind it or without one
    PAPER "oiled paper" [0xAD9473, 0xBBA585, 0xCAB799, 0xD8C9AE, 0xE6DCC6, 0xF4EEDE], fall(0.45), grain(0.5), belly(1.2), sheen(0.15);
    /// what drums are hollowed out of
    DRUM_WOOD "drum wood" [0x673B1E, 0x7B4B24, 0x905B2A, 0xA36D36, 0xB38148, 0xC39559], fall(0.45), grain(0.8), belly(1.2), weave(Weave::Grain), sheen(0.3);
    /// split cane, wound tight
    CANE "cane" [0x765F3B, 0x897249, 0x9D8558, 0xAF996C, 0xC0AE84, 0xD1C49C], fall(0.5), grain(0.5), weave(Weave::Ribs), sheen(0.15);
    /// bamboo that has hung a hundred years over somebody's hearth
    SMOKED_CANE "smoked bamboo" [0x3B2214, 0x4B2E1C, 0x5D3C25, 0x6D4A2F, 0x7C5A3B, 0x8C6A48], fall(0.5), grain(0.8), belly(1.4), weave(Weave::Grain), sheen(0.15);
    DYED "indigo cloth" [0x12192F, 0x1B2644, 0x253459, 0x30436C, 0x3F537A, 0x4D6489], grain(0.8), fall(0.4), sheen(0.05);
    BLOSSOM "blossom silk" [0xAF516C, 0xC3667D, 0xD77A8E, 0xE793A1, 0xF1AEB7, 0xFAC9CC], fall(0.4), grain(0.5), sheen(0.25);
    /// gold, and yellow enough to be seen by one candle
    SHRINE_GOLD "shrine gold" [0x804813, 0x9B6010, 0xB77809, 0xCD9430, 0xDDB361, 0xECD28A], fall(0.7), grain(0.6), belly(1.0), edge(0.6), sheen(0.75);
    /// iron for guards and barrels, rubbed with tea so that it does not rust any further
    GUARD_IRON "guard iron" [0x28282D, 0x333539, 0x3F4147, 0x4C4E54, 0x585B61, 0x66696F], fall(0.5), grain(0.8), belly(1.2), edge(0.5), sheen(0.4);
    /// steel out of iron sand, slate at the back and nearly white at the edge
    SAND_STEEL "iron-sand steel" [0x3C434D, 0x565E68, 0x717A84, 0x8F97A0, 0xB0B6BB, 0xD1D5D8], fall(0.6), grain(0.6), belly(1.2), edge(0.6), sheen(0.95);
    /// blued over straw, and only the edge ground bright
    NIGHT_STEEL "night steel" [0x191C27, 0x2F3543, 0x464F60, 0x5F6B7C, 0x788998, 0x93A8B5], fall(0.6), grain(0.6), belly(1.2), edge(0.6), sheen(0.95);
    /// drawn from the fire a breath too late: it has kept some of the light
    DAWN_STEEL "dawn steel" [0x37394A, 0x545460, 0x747077, 0x978D89, 0xBEAA94, 0xE7C89F], fall(0.6), grain(0.6), belly(1.2), edge(0.6), sheen(0.95);
    PLUM_STEEL "plum steel" [0x3B2F48, 0x584961, 0x77647A, 0x988194, 0xBB9EAC, 0xDFBDC5], fall(0.6), grain(0.6), belly(1.2), edge(0.6), sheen(0.95);
    /// quenched in the river, which was green that day
    RIVER_STEEL "river steel" [0x22363E, 0x395156, 0x516E6F, 0x6D8B88, 0x8DA9A2, 0xADC8BB], fall(0.6), grain(0.6), belly(1.2), edge(0.6), sheen(0.95);
    /// somebody's grandfather's, and nobody has polished it since
    FARM_STEEL "farmhouse steel" [0x393432, 0x484340, 0x58534E, 0x69635C, 0x7A746B, 0x8B867A], fall(0.5), grain(0.8), belly(1.2), edge(0.5), sheen(0.4);
    /// the end of a slow match
    COAL "a match's coal" [0xB34632, 0xD54828, 0xEC591E, 0xF27B1E, 0xE7A242, 0xD7C381], fall(0.2), grain(0.8), glow(0.9);
}

/// A colour as cord takes it: no glint, and in slanting turns.
fn cord(m: Mat) -> Mat {
    // (drawn a little together: the turns are dark and light enough by themselves)
    let mid = blend(m.ramp[2], m.ramp[3], 0.5);
    let m = Mat { ramp: m.ramp.map(|c| blend(c, mid, 0.32)), ..m };
    Mat { sheen: 0.1, edge: 0.2, fall: 0.3, belly: 0.4, grain: 0.0, fleck: (0, 0.0), ..m }.weave(Weave::Wrap).toned(1.0, 1.0)
}
/// Black cord, that can still be told from a hole.
fn black_cord() -> Mat {
    cord(URUSHI.toned(1.25, 0.6))
}

// ------------------------------------------------------------- what is drawn on it

const WAVES: &[&str] = &[".111.", "1...1"];
const HEMP: &[&str] = &["1.1.1", ".111.", "11211", ".111.", "1.1.1"];
const FEATHERS: &[&str] = &["1.1..", ".1.1.", "1.1.."];
const TORTOISE: &[&str] = &[".111.", "1.2.1", ".111."];
const BARK: &[&str] = &["..1..", "11211", "..1.."];
const CLOUD: &[&str] = &["..3333....", "11111111..", "...1111111"];
const BLOSSOMS: &[&str] = &[".1.", "121", ".1."];
const MAPLE: &[&str] = &["1.1.1", ".111.", "..2..", "..2..", ".111.", "1.1.1"];
const IRIS: &[&str] = &["1.1.1", ".111.", "..1..", "..2..", ".22.."];
const SHELLS: &[&str] = &[".1.", "1.1", ".1."];
/// for whatever is too slender to be written on
const CROSSES: &[&str] = &["1.1", ".1.", "1.1"];

/// Fallen, blown, or drifting: one of the drawings in `rows`, each `size` rows high, wherever there is room for the whole of it. As
/// `skin::strewn`, but nothing is ever cut in two by the edge of a face. `gap` is how far apart they are at least, `at` how
/// many of the places are taken.
fn scattered(k: &Skin, q: &Spot) -> Ink {
    let (w, h) = (k.rows[0].len() as i32, k.size as i32);
    if matches!(q.way, Facing::End | Facing::Under) || q.h < h || q.w < w + 2 {
        return skin::LEAVE;
    }
    let step = w + k.gap as i32;
    let n = ((q.w - 2 + k.gap as i32) / step).max(1);
    let x = q.u - (q.w - (n * step - k.gap as i32)) / 2;
    let (i, face) = (x.div_euclid(step), (q.s - q.u) * 4 + q.side + q.way as i32 * 1000);
    if i < 0 || i >= n || q.luck(i, face) > k.at {
        return skin::LEAVE;
    }
    // (a little further on, if there is another one after it; and higher or lower, if there is room)
    let on = if i + 1 < n { (q.luck(i + 50, face) * k.gap) as i32 } else { 0 };
    let (x, y) = (x.rem_euclid(step) - on, q.v - (q.luck(i + 90, face) * (q.h - h + 1) as f32) as i32);
    if x < 0 || x >= w || y < 0 || y >= h {
        return skin::LEAVE;
    }
    let which = (q.luck(i + 130, face) * (k.rows.len() as i32 / h) as f32) as i32 * h;
    match k.rows[(which + y) as usize].as_bytes()[x as usize] { b'1' => skin::ONE, b'2' => skin::TWO, b'3' => Ink(1, 1), _ => skin::LEAVE }
}
/// One of the drawings above, again and again in as many rows as a face has room for, each row half a step on; always whole, and the
/// same distance from both ends. Something slender gets a row of small crosses, or if it is a mere stick, dots.
fn rows_of(k: &Skin, q: &Spot) -> Ink {
    // (a stock that is bent out of six short pieces is left as it is, or nobody would see how it is bent)
    if matches!(q.way, Facing::End | Facing::Under) || q.w < 8 {
        return skin::LEAVE;
    }
    let tall = |r: &[&str]| r.len() as i32;
    let rows = if q.h >= tall(k.rows) { k.rows } else if q.h >= 3 { CROSSES } else { &["1"] };
    let (w, h) = (rows[0].len() as i32, tall(rows));
    let step = w + if rows == k.rows { k.gap as i32 } else { 4 };
    let deep = q.h / h;
    let (y, row) = ((q.v - (q.h - deep * h) / 2).rem_euclid(h), (q.v - (q.h - deep * h) / 2).div_euclid(h));
    if row < 0 || row >= deep {
        return skin::LEAVE;
    }
    let n = (q.w + step - w) / step - (row & 1);
    let x = q.u - (q.w - (n * step - (step - w))) / 2;
    if n < 1 || x < 0 || x >= n * step || x % step >= w {
        return skin::LEAVE;
    }
    match rows[y as usize].as_bytes()[(x % step) as usize] { b'1' => skin::ONE, b'2' => skin::TWO, _ => skin::LEAVE }
}
/// Red over black, and the red worn through wherever hands have been: along every edge.
fn rubbed(_: &Skin, q: &Spot) -> Ink {
    let run = q.luck(q.s.div_euclid(5), q.v + 40 * q.t);
    let rim = q.v == 0 || q.v == q.h - 1 && q.h > 3;
    let end = (q.u == 0 || q.u == q.w - 1) && q.w > 5;
    skin::one(q.h > 1 && (rim && run < 0.34 || end && q.luck(q.u, q.v) < 0.5))
}
/// Both ends of the whole of it in another colour, `at` of its length each, with a ring where that begins.
fn tips(k: &Skin, q: &Spot) -> Ink {
    let x = q.along.min(1.0 - q.along);
    if x < k.at - 0.022 { skin::ONE } else if x < k.at { skin::TWO } else { skin::LEAVE }
}
/// White from `at` of the way on, and a little of it at the other end: what a fox is like, with a black hair between.
fn brush(k: &Skin, q: &Spot) -> Ink {
    let x = q.along + if q.t & 1 == 0 { 0.02 } else { 0.0 };
    if x > k.at || x < 0.17 { skin::ONE } else if x > k.at - 0.022 { skin::TWO } else { skin::LEAVE }
}
/// What has come down since one stood still: a finger deep on everything flat, and drifted a little over the edge here and there.
fn settled(_: &Skin, q: &Spot) -> Ink {
    let drift = q.luck(q.s.div_euclid(4), 23) < 0.4;
    match q.way {
        Facing::Top => skin::ONE,
        Facing::Side | Facing::Upper => skin::one(q.h > 2 && (q.v == 0 || q.v == 1 && drift && q.h > 3)),
        _ => skin::LEAVE,
    }
}
/// Hanging down from every upper edge in bunches, the longest in the middle and each lighter toward its tip.
fn hanging(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under | Facing::Lower | Facing::Top) {
        return skin::LEAVE;
    }
    let n = (k.gap as i32).max(4);
    let (bunch, x) = (q.s.div_euclid(n), q.s.rem_euclid(n));
    let long = [2, 4, 3, 1].get(x as usize).copied().unwrap_or(0) - (q.luck(bunch, 3) < 0.35) as i32;
    let long = long.min(q.h - 1);
    if q.v >= long || long < 1 { skin::LEAVE } else if q.v == long - 1 { Ink(1, 1) } else { skin::ONE }
}
/// Ribs all the way along, `gap` apart, on whatever is broad enough to have paper stretched over it. A stick has none.
fn ribs(k: &Skin, q: &Spot) -> Ink {
    if q.h < 3 && q.w > 8 || q.way == Facing::End { skin::LEAVE } else { skin::one(q.s.rem_euclid(k.gap as i32 + 1) == 0) }
}
/// Patches as large as a hand; and round something slender, rings, or it would be crumbs.
fn koi(k: &Skin, q: &Spot) -> Ink {
    if q.h > 2 {
        return skin::camo(k, q);
    }
    match q.luck(q.s.div_euclid(8), 77) { v if v < 0.45 => skin::LEAVE, v if v < 0.80 => skin::ONE, _ => skin::TWO }
}
/// Where it broke. What is too slender to have had a crack in it has been snapped, and has a ring there.
fn seams(k: &Skin, q: &Spot) -> Ink {
    if q.h > 2 {
        return skin::cracks(k, q);
    }
    skin::one(q.s.rem_euclid(11) == (q.luck(q.s.div_euclid(11), 5) * 8.0) as i32)
}
/// Hide drawn over both ends of every piece, and a row of nails that holds it.
fn drumheads(_: &Skin, q: &Spot) -> Ink {
    if q.w < 9 || q.h < 3 || q.way == Facing::End {
        return skin::LEAVE;
    }
    let x = q.u.min(q.w - 1 - q.u);
    if x == 1 && q.v & 1 == 1 { skin::TWO } else { skin::one(x < 2) }
}


const LEAVES: &[&str] = &[
    "...ee...",
    "..edde..",
    "..eded..",
    "...ee...",
    ".ee..ee.",
    "eded.ede",
    "eeed.eee",
    ".ee..ee.",
];
const WAVE: &[&str] = &[
    "...eee...",
    "..eedde..",
    ".ee...de.",
    ".ed..ee..",
    "eed......",
    "eedd....e",
    "eeeeeeeee",
    ".........",
    "dddd.dddd",
];
const HILL: &[&str] = &[
    "....f....",
    "...fff...",
    "..e.f.e..",
    ".ed...de.",
    "ed.....de",
    ".........",
    "eeeeeeeee",
];
const CRANE: &[&str] = &[
    "e.......e",
    "ee.....ee",
    ".eee.eee.",
    "..edede..",
    "...eee...",
    "....e....",
    "....x....",
];
const BUTTERFLY: &[&str] = &[
    "eee...eee",
    "edde.edde",
    "eeedxdeee",
    ".eeedeee.",
    "..eedee..",
    ".ede.ede.",
    ".ee...ee.",
];
const FAN: &[&str] = &[
    ".ee.ee.",
    "eeedeee",
    "eeedeee",
    "eeedeee",
    ".eedee.",
    "...d...",
    "...d...",
    "..xdx..",
];
/// red, with something in it that only the one who cut it can read
const SEAL: &[&str] = &[
    "uuuuuuu",
    "uSSSSSu",
    "uuuSuuu",
    "uSuSuSu",
    "uSuSuSu",
    "uSSSSSu",
    "uuuuuuu",
];
const MOON: &[&str] = &[
    "..ee...",
    ".ee....",
    "eee....",
    "eee....",
    "eeee..e",
    ".eeeee.",
    "..eee..",
];
const PINE: &[&str] = &[
    "...ee..",
    ".eeeed.",
    "...d...",
    "eee.eee",
    "eedddde",
    "...d...",
    "..dd...",
];

pub const COAT: Coat = Coat {
    book: &[
        // (what is drawn goes on the lacquer; iron is left alone, for there is a ring or a knuckle on most of it already)
        Page { name: "a row of waves", weight: 1.3, least: 1, skin: |l, _| Skin::new(rows_of, l.trim, l.trim).rows(WAVES).gap(0.0).over(WOOD) },
        Page { name: "hemp leaf", weight: 1.0, least: 1, skin: |l, _| Skin::new(rows_of, l.trim, l.accent).rows(HEMP).gap(1.0).over(WOOD) },
        Page { name: "arrow feathers", weight: 0.9, least: 1, skin: |l, _| Skin::new(rows_of, l.trim, l.trim).rows(FEATHERS).gap(1.0).over(WOOD) },
        Page { name: "tortoise", weight: 0.8, least: 2, skin: |l, _| Skin::new(rows_of, l.trim, l.accent).rows(TORTOISE).gap(0.0).over(WOOD) },
        Page { name: "pine bark", weight: 0.8, least: 1, skin: |l, _| Skin::new(rows_of, l.trim, l.accent).rows(BARK).gap(3.0).over(WOOD) },
        Page { name: "mist", weight: 1.4, least: 2, skin: |l, d| Skin::new(scattered, l.trim, l.trim).rows(CLOUD).size(3.0).gap(5.0).at(d.range(0.5, 0.8)).over(WOOD) },
        Page { name: "one gold line", weight: 1.3, least: 0, skin: |l, d| Skin::new(skin::line, l.trim, l.accent).size(1.0).gap(0.0).at(d.range(0.2, 0.7)).over(WOOD | DARK) },
        Page { name: "rings", weight: 1.2, least: 0, skin: |l, d| Skin::new(skin::stripes, l.trim, l.trim).size(1.0).gap(*d.pick(&[7.0, 9.0])).over(WOOD | METAL) },
        Page { name: "both ends dipped", weight: 1.0, least: 0, skin: |l, d| Skin::new(tips, l.dark, l.trim).at(d.range(0.10, 0.17)).over(WOOD | METAL) },
        Page { name: "corners", weight: 1.0, least: 1, skin: |l, _| Skin::new(skin::corners, l.trim, l.trim).size(3.0).over(METAL | WOOD) },
        Page { name: "fallen petals", weight: 0.9, least: 2, skin: |l, d| Skin::new(scattered, l.accent, l.trim).rows(BLOSSOMS).size(3.0).gap(4.0).at(d.range(0.45, 0.7)).over(WOOD) },
        Page { name: "mended", weight: 0.6, least: 3, skin: |l, d| Skin::new(seams, l.trim, l.trim).size(d.range(8.0, 11.0)).over(WOOD) },
    ],
    marks: &[
        Stamp::drawn(LEAVES), Stamp::drawn(WAVE), Stamp::drawn(HILL), Stamp::drawn(CRANE).least(1), Stamp::drawn(BUTTERFLY).least(1), Stamp::drawn(FAN),
        Stamp::drawn(SEAL).weight(2.0), Stamp::drawn(MOON), Stamp::drawn(PINE).weight(1.4), Stamp::number(1, 'e').weight(0.8), Stamp::words("IX", 'e').weight(0.6), Stamp::words("V", 'e').weight(0.6),
    ],
    laid: [8, 20, 45, 70, 90, 0],
    marked: [15, 40, 50, 60, 70, 0],
};

// ------------------------------------------------------------- finishes

/// Out of a farmhouse: red over black, and the black coming through where it has been carried.
pub fn rubbed_lacquer(d: &mut Dice) -> Look {
    let red = CINNABAR.stained(0x6A4030, d.range(0.10, 0.28)).weave(Weave::Plain).grain(0.8);
    let worn = Skin::new(rubbed, URUSHI.toned(0.7, 0.6), URUSHI).over(WOOD);
    Look { metal: GUARD_IRON.stained(0x5A4A3C, 0.35), dark: PITCH, trim: DESERT_BRONZE.toned(d.range(1.0, 1.12), 0.9), wood: Mat { sheen: 0.3, ..red }, wrap: CORD.toned(0.95, 0.8), blade: FARM_STEEL, accent: PAPER.toned(0.86, 0.9), glow: COAL, skin: [worn, Skin::none()], ..BARE }
}
/// Red, black and gold. It is what everybody thinks of.
pub fn red_lacquer(d: &mut Dice) -> Look {
    Look { metal: GUARD_IRON.toned(1.05, 0.6), dark: PITCH.toned(0.95, 0.6), trim: SHRINE_GOLD, wood: GATE_RED.turned(d.range(-6.0, 4.0)), wrap: cord(GATE_RED).toned(0.92, 1.0), blade: SAND_STEEL, accent: RAY, glow: COAL, ..BARE }
}
pub fn black_lacquer(d: &mut Dice) -> Look {
    let other = *d.pick(&[SNOW_LACQUER, GATE_RED]);
    Look { metal: RIVER_STONE.toned(0.92, 0.5).weave(Weave::Plain).sheen(0.4), dark: PITCH.toned(0.8, 0.5), trim: SHRINE_GOLD, wood: URUSHI, wrap: black_cord(), blade: SAND_STEEL, accent: other.weave(Weave::Plain), glow: COAL, ..BARE }
}
/// Bamboo brown, iron grey and one blue rag. The horn at the ends of it was the ox's.
pub fn hearth_smoke(d: &mut Dice) -> Look {
    Look { metal: RIVER_STONE.toned(0.78, 0.6), dark: PITCH.toned(0.75, 0.6), trim: CANE.weave(Weave::Plain).toned(0.88, 0.9), wood: SMOKED_CANE.toned(d.range(0.78, 0.92), 0.9), wrap: cord(DYED).toned(1.15, 1.1), blade: FARM_STEEL.stained(0x50606A, 0.35), accent: DYED.toned(1.5, 1.1), glow: COAL, ..BARE }
}
/// Navy, and moonlight on it.
pub fn indigo_and_silver(d: &mut Dice) -> Look {
    let navy = INDIGO_LACQUER.toned(d.range(0.72, 0.84), 0.9);
    Look { metal: GUARD_IRON.toned(1.25, 1.2), dark: PITCH.toned(0.8, 0.6), trim: SILVER, wood: navy, wrap: cord(navy).toned(1.1, 1.0), blade: SAND_STEEL.stained(0x8098C0, 0.18), accent: RAY, glow: COAL, ..BARE }
}
pub fn pine_and_gold(d: &mut Dice) -> Look {
    let green = PINE_LACQUER.turned(d.range(-10.0, 10.0)).toned(1.08, 1.05);
    Look { metal: GUARD_IRON.toned(1.45, 0.4), dark: PITCH.toned(0.68, 0.6), trim: SHRINE_GOLD, wood: green, wrap: cord(PINE_LACQUER).toned(1.1, 1.1), blade: RIVER_STEEL, accent: PAPER, glow: COAL, ..BARE }
}
/// A dark sky, and on everything that looks up the first of it.
pub fn first_snow(_: &mut Dice) -> Look {
    let snow = Skin::new(settled, SNOW_LACQUER.weave(Weave::Plain).toned(1.0, 0.4), WHITE).over(WOOD | METAL);
    Look { metal: GUARD_IRON.toned(0.9, 0.3), dark: PITCH.toned(0.62, 0.6), trim: SILVER, wood: SNOW_SKY.toned(1.12, 1.1), wrap: cord(SNOW_SKY).toned(1.1, 1.2), blade: SAND_STEEL.toned(1.08, 0.7), accent: GATE_RED.weave(Weave::Plain), glow: COAL, skin: [snow, Skin::none()], ..BARE }
}
/// Gold dust under thirty coats, and gold mist over it.
pub fn gold_in_lacquer(d: &mut Dice) -> Look {
    let mist = Skin::new(scattered, SHRINE_GOLD.toned(1.05, 1.0), SHRINE_GOLD).rows(CLOUD).size(3.0).gap(4.0).at(d.range(0.7, 0.9)).over(METAL | WOOD);
    Look { metal: URUSHI.weave(Weave::Plain).toned(0.92, 1.0), dark: GUARD_IRON.toned(1.25, 0.5), trim: SHRINE_GOLD.toned(1.05, 1.0), wood: PEARSKIN, wrap: *d.pick(&[cord(CINNABAR).toned(1.1, 1.1), cord(PLUM_BLACK).toned(1.2, 1.2)]), blade: DAWN_STEEL, accent: PEARL, glow: COAL, skin: [mist, Skin::none()], ..BARE }
}

/// One behind the other, all the way to the horizon.
pub fn indigo_waves(d: &mut Dice) -> Look {
    let blue = INDIGO_LACQUER.toned(d.range(1.1, 1.25), 1.05);
    let waves = Skin::new(rows_of, SNOW_LACQUER.toned(0.95, 0.5), blue).rows(WAVES).gap(0.0).over(WOOD);
    Look { metal: GUARD_IRON.toned(1.05, 1.2), dark: PITCH, trim: OLD_SILVER.toned(1.05, 0.7), wood: blue, wrap: cord(SNOW_LACQUER).toned(0.95, 0.6), blade: SAND_STEEL.stained(0x5080C8, 0.28), accent: blue.weave(Weave::Plain).toned(1.2, 1.1), glow: COAL, skin: [waves, Skin::none()], ..BARE }
}
/// Hemp grows straight, so the pattern is put on children's clothes; and on this.
pub fn hemp_leaf(d: &mut Dice) -> Look {
    let sky = KINGFISHER.turned(d.range(-8.0, 10.0)).toned(1.5, 0.8);
    let star = Skin::new(rows_of, SNOW_LACQUER.toned(1.0, 0.7), COPPER).rows(HEMP).gap(1.0).over(WOOD);
    Look { metal: GUARD_IRON.toned(0.9, 0.7), dark: PITCH.toned(0.72, 0.6), trim: COPPER.toned(0.95, 1.05), wood: sky, wrap: cord(KINGFISHER).toned(0.95, 1.0), blade: SAND_STEEL.stained(0x60A8A8, 0.2), accent: SNOW_LACQUER.weave(Weave::Plain), glow: COAL, skin: [star, Skin::none()], ..BARE }
}
/// It fell. What was broken was put together again with gold, and is worth more than what was not.
pub fn mended_with_gold(d: &mut Dice) -> Look {
    let seams = Skin::new(seams, SHRINE_GOLD.toned(1.05, 1.1), SHRINE_GOLD.toned(1.1, 1.0)).size(d.range(7.5, 10.0)).over(WOOD | BLADE);
    Look { metal: GUARD_IRON.toned(0.9, 0.5), dark: PITCH, trim: SHRINE_GOLD, wood: PORCELAIN.weave(Weave::Glass), wrap: black_cord(), blade: SAND_STEEL.toned(1.1, 0.4), accent: SNOW_LACQUER.weave(Weave::Plain), glow: COAL, skin: [seams, Skin::none()], ..BARE }
}
pub fn fallen_maples(d: &mut Dice) -> Look {
    let leaf = PERSIMMON.stained(0xC02A14, d.range(0.35, 0.6));
    let leaves = Skin::new(scattered, leaf, GATE_RED).rows(MAPLE).size(3.0).gap(3.0).at(d.range(0.65, 0.85)).over(WOOD);
    Look { metal: GUARD_IRON.stained(0x4A3424, 0.45).toned(1.15, 1.1), dark: PITCH.toned(0.75, 1.0), trim: SHRINE_GOLD.toned(0.84, 0.7), wood: LEAF_BROWN.toned(0.86, 1.0), wrap: cord(PERSIMMON).toned(0.88, 1.0), blade: DAWN_STEEL, accent: leaf.weave(Weave::Plain), glow: COAL, skin: [leaves, Skin::none()], ..BARE }
}
/// The tree by the well flowers before anybody has said that it may.
pub fn plum_by_night(d: &mut Dice) -> Look {
    let petals = Skin::new(scattered, BLOSSOM.toned(1.0, d.range(0.9, 1.1)), SHRINE_GOLD.toned(1.2, 1.0)).rows(BLOSSOMS).size(3.0).gap(3.0).at(0.7).over(WOOD);
    Look { metal: GUARD_IRON.toned(1.2, 0.8), dark: PITCH.toned(0.85, 1.0), trim: ROSE, wood: PLUM_BLACK, wrap: cord(BLOSSOM).toned(0.9, 0.95), blade: PLUM_STEEL, accent: BLOSSOM, glow: COAL, skin: [petals, Skin::none()], ..BARE }
}
/// White, black at the tips of it, and red in one place.
pub fn crane(d: &mut Dice) -> Look {
    let black = Skin::new(tips, URUSHI.weave(Weave::Plain), URUSHI).at(d.range(0.20, 0.27)).over(WOOD);
    Look { metal: GUARD_IRON.toned(0.92, 0.4), dark: PITCH.toned(0.72, 0.5), trim: SILVER.toned(0.95, 0.5), wood: SNOW_LACQUER.toned(1.0, 0.6), wrap: black_cord(), blade: SAND_STEEL.toned(1.08, 0.5), accent: GATE_RED.toned(1.1, 1.1).weave(Weave::Plain), glow: COAL, skin: [black, Skin::none()], ..BARE }
}
pub fn wisteria(d: &mut Dice) -> Look {
    let violet = WISTERIA.toned(d.range(0.80, 0.92), 1.0);
    let bloom = Skin::new(hanging, WISTERIA.stained(0xF2E6FA, 0.62).weave(Weave::Plain), WISTERIA).gap(6.0).over(WOOD);
    Look { metal: GUARD_IRON.toned(0.95, 1.2), dark: PITCH.toned(0.72, 0.8), trim: SILVER, wood: violet, wrap: cord(WISTERIA), blade: PLUM_STEEL.stained(0x9A94D0, 0.3), accent: WISTERIA.stained(0xF2E6FA, 0.65).weave(Weave::Plain), glow: COAL, skin: [bloom, Skin::none()], ..BARE }
}
/// The bowl has a chip in it. One turns the chip away from the guest.
pub fn tea_green(d: &mut Dice) -> Look {
    Look { metal: GUARD_IRON.toned(0.92, 0.6), dark: PITCH.toned(0.66, 0.9), trim: SMOKED_CANE.toned(1.12, 1.1).weave(Weave::Plain), wood: TEA.turned(d.range(-8.0, 10.0)).toned(1.04, 1.05), wrap: cord(TEA).toned(1.05, 1.0), blade: FARM_STEEL.stained(0x708070, 0.3), accent: PAPER, glow: COAL, ..BARE }
}
pub fn river_stone(d: &mut Dice) -> Look {
    Look { metal: GUARD_IRON.toned(0.88, 0.7), dark: PITCH.toned(0.68, 0.5), trim: TEA.turned(-16.0).toned(0.84, 1.15), wood: RIVER_STONE.toned(d.range(0.95, 1.12), 1.0), wrap: cord(RIVER_STONE).toned(1.05, 0.8), blade: FARM_STEEL.stained(0x7E8C96, 0.5).toned(1.15, 0.8), accent: RIVER_STONE.toned(1.35, 0.5).weave(Weave::Plain), glow: COAL, ..BARE }
}
/// It rains and the sun shines. Somewhere the foxes are getting married, and one had better not look.
pub fn the_foxs_wedding(d: &mut Dice) -> Look {
    let brush = Skin::new(brush, SNOW_LACQUER, URUSHI).at(d.range(0.56, 0.66)).over(WOOD | WRAP);
    Look { metal: GUARD_IRON.toned(0.85, 0.5), dark: PITCH.toned(0.68, 0.5), trim: SHRINE_GOLD.toned(1.08, 0.95), wood: PERSIMMON, wrap: cord(PERSIMMON), blade: DAWN_STEEL.toned(1.05, 0.8), accent: SNOW_LACQUER.weave(Weave::Plain), glow: COAL, skin: [brush, Skin::none()], ..BARE }
}
/// Black on black, and all the light there is is one small moon.
pub fn moonless(_: &mut Dice) -> Look {
    Look { metal: URUSHI.weave(Weave::Plain).toned(1.15, 0.7), dark: PITCH.toned(0.62, 0.3), trim: GUARD_IRON.toned(1.35, 0.5), wood: URUSHI.toned(0.85, 0.5), wrap: black_cord().toned(0.8, 1.0), blade: NIGHT_STEEL, accent: SILVER, glow: COAL, mark: Some(Stamp::drawn(&["..vv...", ".vv....", "vvv....", "vvv....", "vvvv..v", ".vvvvv.", "..vvv.."])), ..BARE }
}
/// One hears it three valleys off, and one's feet have gone before one knows it.
pub fn festival_drum(d: &mut Dice) -> Look {
    let heads = Skin::new(drumheads, PAPER, URUSHI).over(WOOD);
    Look { metal: RIVER_STONE.toned(1.05, 0.5), dark: PITCH.toned(0.62, 0.5), trim: GUARD_IRON.toned(0.88, 0.6), wood: DRUM_WOOD.toned(d.range(1.12, 1.25), 0.95), wrap: cord(GATE_RED), blade: SAND_STEEL.toned(0.95, 0.6), accent: PAPER, glow: COAL, skin: [heads, Skin::none()], ..BARE }
}
/// Ribs of split bamboo under oiled paper. It does not keep anything out.
pub fn paper_lantern(d: &mut Dice) -> Look {
    let ribs = Skin::new(ribs, SMOKED_CANE.weave(Weave::Plain).toned(1.35, 1.0), SMOKED_CANE).gap(*d.pick(&[4.0, 5.0])).over(WOOD);
    Look { metal: SMOKED_CANE.toned(1.12, 1.0).weave(Weave::Plain), dark: PITCH.toned(0.62, 0.8), trim: GUARD_IRON.toned(0.92, 0.6), wood: PAPER, wrap: cord(PAPER).toned(0.98, 1.0), blade: FARM_STEEL.toned(1.3, 0.6), accent: GATE_RED.weave(Weave::Plain), glow: COAL, skin: [ribs, Skin::none()], ..BARE }
}
/// Older than the abbot, and better fed.
pub fn the_temple_carp(d: &mut Dice) -> Look {
    let spots = Skin::new(koi, GATE_RED.toned(1.12, 1.1), URUSHI).size(d.range(7.0, 9.0)).gap(0.42).over(WOOD | WRAP);
    Look { metal: SNOW_SKY.toned(0.85, 1.0), dark: PITCH.toned(0.7, 0.6), trim: SHRINE_GOLD, wood: SNOW_LACQUER, wrap: cord(SNOW_LACQUER).toned(0.98, 0.7), blade: SAND_STEEL, accent: GATE_RED.toned(1.12, 1.1).weave(Weave::Plain), glow: COAL, skin: [spots, Skin::none()], ..BARE }
}
/// It smells, it is brown, and the rain runs off it.
pub fn persimmon_stain(d: &mut Dice) -> Look {
    Look { metal: GUARD_IRON.toned(0.85, 0.5), dark: PITCH.toned(0.65, 0.5), trim: GUARD_IRON.toned(1.5, 0.6), wood: STAIN.toned(d.range(0.86, 1.0), 1.1), wrap: cord(PAPER).toned(0.86, 1.1), blade: SAND_STEEL.sheen(0.4).toned(0.82, 0.4), accent: PAPER, glow: COAL, ..BARE }
}
/// Six leaves of gold and a bed of irises. Somebody was meant to sit in front of it.
pub fn the_gold_screen(d: &mut Dice) -> Look {
    let gold = SHRINE_GOLD.toned(d.range(1.0, 1.08), 0.95);
    let iris = Skin::new(skin::frieze, INDIGO_LACQUER.toned(1.05, 1.1), PINE_LACQUER.toned(1.1, 1.1)).rows(IRIS).gap(1.0).over(WOOD);
    Look { metal: INDIGO_LACQUER.toned(0.92, 1.0).weave(Weave::Plain), dark: PITCH.toned(0.7, 0.8), trim: gold.toned(1.08, 0.75), wood: gold.weave(Weave::Plate).grain(0.4), wrap: cord(SHRINE_GOLD), blade: DAWN_STEEL.toned(1.08, 1.1), accent: PINE_LACQUER.toned(1.25, 1.1).weave(Weave::Plain), glow: COAL, skin: [iris, Skin::none()], ..BARE }
}
/// Ground thin enough to read through, and let into the black one square at a time.
pub fn shell_in_black(d: &mut Dice) -> Look {
    let shell = PEARL.turned(d.range(-30.0, 30.0)).toned(1.0, 1.6);
    let net = Skin::new(rows_of, shell, shell).rows(SHELLS).gap(3.0).over(WOOD);
    Look { metal: SNOW_SKY.toned(1.0, 1.0), dark: PITCH.toned(0.62, 0.5), trim: shell.weave(Weave::Plain), wood: URUSHI, wrap: cord(SNOW_SKY).toned(0.8, 1.1), blade: SAND_STEEL.toned(1.1, 0.5), accent: KINGFISHER.toned(1.35, 1.1).weave(Weave::Plain), glow: COAL, skin: [net, Skin::none()], ..BARE }
}
