//! The House of Sethar: the sun, taken indoors. What it paints with.
//!
//! Gold that goes from pale to orange-brown, and never beside anything brown: beside blue glaze, dark blue stone, black
//! wood, white stone. Red is for one thing to a weapon. The cheap ones are clay, reed and whitewash, and the same hand
//! has painted them.

use super::*;
use crate::paint::Facing;
use crate::skin::{one, LEAVE, ONE, TWO};

mats! {
    GREEN_CANE "bamboo" [0x5B5632, 0x6C6638, 0x7D773E, 0x8F8749, 0xA0985B, 0xB0A975], fall(0.5), grain(0.9), belly(1.4), weave(Weave::Grain), sheen(0.15);
    OX_HORN "ox horn" [0x1E1916, 0x2E251F, 0x3F3228, 0x51402F, 0x624F36, 0x715F42], fall(0.6), grain(0.8), edge(0.8), weave(Weave::Grain), sheen(0.15);
    /// two sorts of iron hammered into one, and etched to show it
    WATERED "watered steel" [0x2A2E31, 0x3C4348, 0x4F595F, 0x646F75, 0x7C868B, 0x959EA0], fall(0.6), belly(1.2), grain(0.7), weave(Weave::Damask), sheen(0.75);
    /// noon, beaten thin: pale where it falls and orange-brown at the foot
    SUN_GOLD "sun gold" [0x90521F, 0xAD681F, 0xC78221, 0xDF9D2D, 0xEEBD4F, 0xF7DD8B], fall(0.8), grain(0.6), belly(1.0), edge(0.5), sheen(0.75);
    /// with a third of silver in it, for those who have enough of the other
    PALE_GOLD "pale gold" [0x947132, 0xAF893D, 0xC8A34C, 0xDFBE68, 0xEFD78C, 0xFAEDBB], fall(0.7), grain(0.6), edge(0.5), sheen(0.75);
    /// what the soldiers get: bronze, rubbed with sand
    SAND_BRONZE "sand-rubbed bronze" [0x6B381C, 0x83471F, 0x9A5926, 0xAD6D2F, 0xBD8440, 0xCB9B5B], fall(0.75), grain(0.8), belly(1.0), sheen(0.55);
    /// blue glaze, as on hippopotamuses
    FAIENCE "blue glaze" [0x175262, 0x196876, 0x1C7E8A, 0x28959B, 0x46ABA9, 0x78BEB3], fall(0.65), grain(0.5), clump(2.2), edge(0.6), sheen(0.7);
    /// the night sky, dug up
    NIGHT_STONE "blue stone" [0x121C4F, 0x182A6D, 0x20398A, 0x2B4BA1, 0x3E5FAF, 0x5874B2], fall(0.6), grain(0.6), clump(2.0), fleck((0x3444A8, 0.12)), sheen(0.45);
    ALABASTER "alabaster" [0xAF9F80, 0xC1B294, 0xD1C4A9, 0xE0D5BE, 0xEDE5D3, 0xF8F3E7], fall(0.45), grain(0.5), clump(2.4), fleck((0xDACBA6, 0.12)), sheen(0.35);
    CARNELIAN "red stone" [0x611C15, 0x7E2217, 0x9A2C19, 0xB33A1E, 0xC6532B, 0xCF7046], fall(0.6), grain(0.5), edge(0.6), sheen(0.6);
    /// black wood from up the river; it sinks
    KINGS_EBONY "king's ebony" [0x15131A, 0x1F1C25, 0x2A2731, 0x36323E, 0x44404C, 0x54505C], fall(0.5), belly(1.2), weave(Weave::Grain), sheen(0.35);
    /// the same, for whatever ought not to be looked at
    LAMP_SOOT "lamp soot" [0x161419, 0x1F1C22, 0x28242B, 0x322E36, 0x3D3941, 0x4A464E], fall(0.5), grain(0.6), sheen(0.2);
    FIRED_CLAY "fired clay" [0x6D2E1D, 0x863A25, 0x9E4A2F, 0xB25C3C, 0xC1734F, 0xCC8C66], fall(0.6), grain(0.8), clump(2.0), sheen(0.08);
    LIMEWASH "limewash" [0xA8A69E, 0xBAB8AF, 0xCAC8C0, 0xD9D8D0, 0xE7E6DF, 0xF4F3EE], fall(0.4), grain(0.7), clump(2.2), sheen(0.08);
    /// what is left over when the dyer has done with the cloth
    WASH_BLUE "washing blue" [0x2A4A78, 0x355A8B, 0x426B9D, 0x537DAD, 0x6890BB, 0x81A3C6], fall(0.45), grain(0.6), sheen(0.1);
    /// river reed, tied while it was green and forgotten in the sun
    RIVER_REED "river reed" [0x6E6E2F, 0x808037, 0x949342, 0xA8A652, 0xBAB768, 0xCBC785], fall(0.45), weave(Weave::Flute), belly(1.2), sheen(0.15);
    LINEN "linen" [0x9E957F, 0xB1A993, 0xC3BCA7, 0xD3CDBB, 0xE1DCCD, 0xEEEBE0], fall(0.4), weave(Weave::Wrap), sheen(0.05);
    PAPYRUS "papyrus" [0x9D7F46, 0xB09253, 0xC2A663, 0xD3BA79, 0xE1CC92, 0xEDDDAE], fall(0.35), weave(Weave::Brush), sheen(0.08);
    DESERT_SAND "sand" [0xA07B4C, 0xB58F5B, 0xC8A36D, 0xD8B682, 0xE5C99B, 0xF0DBB6], fall(0.35), grain(0.8), sheen(0.05);
    /// the wing-case of whoever rolls the sun along in the morning
    WING_CASE "beetle green" [0x124939, 0x145D44, 0x15734E, 0x1D8856, 0x3C9C5E, 0x71AC67], fall(0.8), belly(1.5), grain(0.5), clump(2.6), fleck((0x2A6CA0, 0.24)), sheen(0.95);
    CROCODILE "crocodile" [0x2D3C1C, 0x3B4E23, 0x4B602C, 0x5B7235, 0x6F8443, 0x849656], fall(0.45), belly(0.8), weave(Weave::Scale), sheen(0.2);
    /// what the river leaves on the fields, and on anybody who stands still
    RIVER_MUD "river mud" [0x2C2622, 0x3A322C, 0x494038, 0x594E45, 0x6A5E53, 0x7C7064], fall(0.4), grain(0.9), clump(2.2), sheen(0.05);
    /// the stone that obelisks are made of
    ROSE_GRANITE "rose granite" [0x734A46, 0x885A55, 0x9D6B65, 0xB17D76, 0xC1928A, 0xCFA89F], fall(0.4), belly(0.8), weave(Weave::Stone), fleck((0x8E8088, 0.16)), sheen(0.45);
    TOMB_STONE "tomb limestone" [0x81745E, 0x938670, 0xA69983, 0xB8AC96, 0xC9BEAA, 0xD9D0BF], fall(0.4), grain(0.6), weave(Weave::Plate), sheen(0.08);
    LOTUS_PINK "lotus pink" [0xA94E69, 0xBE607A, 0xD0758C, 0xDC8EA0, 0xE5A8B4, 0xEAC4CA], fall(0.4), grain(0.4), sheen(0.3);
    HENNA "henna" [0x4F2014, 0x672C19, 0x7E3A21, 0x94492C, 0xA75C39, 0xB7724B], fall(0.45), grain(0.6), sheen(0.12);
    /// the moon's, who gets little of it
    MOON_SILVER "moon silver" [0x5E6676, 0x798393, 0x96A0AF, 0xB3BCC8, 0xCFD6DE, 0xECF0F3], fall(0.7), grain(0.5), edge(0.5), sheen(0.95);
    /// noon, kept in a jar
    NOON "bottled noon" [0xE78335, 0xF39A2D, 0xFBB434, 0xFCD058, 0xFCE590, 0xFCF7DA], fall(0.3), grain(0.7), glow(0.95);
    /// noon, behind something
    CORONA "the rim of the sun" [0xB0300C, 0xD24A0E, 0xEC6A16, 0xF98F2C, 0xFFB552, 0xFFD98E], fall(0.3), grain(0.5), glow(0.5);
}

// ------------------------------------------------------------- drawings of the house's own

/// A row in the middle of a face, like `skin::frieze`, but there are two drawings in it, one above the other with an empty
/// line between them: the first for wherever there is room, the second for hafts and barrels.
fn row(k: &Skin, q: &Spot) -> Ink {
    let cut = k.rows.iter().position(|r| r.is_empty()).unwrap_or(k.rows.len());
    let (large, small) = (&k.rows[..cut], &k.rows[(cut + 1).min(k.rows.len())..]);
    skin::frieze(&Skin { rows: if small.is_empty() || q.h > large.len() as i32 { large } else { small }, ..*k }, q)
}
/// Letters as they stand on walls: every sign another one, four squares high, and ruled above and below where there is room.
/// There is no room for letters on hafts and barrels: there somebody has kept count, in threes. Nobody writes on top.
fn letters(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under | Facing::Top) || q.w < 9 {
        return LEAVE;
    }
    if q.h < 5 {
        let x = q.s.rem_euclid(10);
        return one(q.h > 1 && x < 5 && x & 1 == 0 && (0..2).contains(&(q.v - (q.h - 2) / 2)));
    }
    if q.h > 6 && (q.v == (q.h - 4) / 2 - 2 || q.v == (q.h - 4) / 2 + 5) {
        return one(q.w > 5);
    }
    skin::script(k, q)
}
/// Cracks that go across it on the slant, each a square wide and none of them straight.
fn fissures(k: &Skin, q: &Spot) -> Ink {
    // (on a ring or a knob a crack would only be a blot)
    if q.w < 7 || q.h < 3 { return LEAVE }
    let x = q.s + q.t + (q.luck(q.t.div_euclid(2), 5) * 3.0) as i32;
    let n = k.size as i32;
    let nth = x.div_euclid(n);
    if q.luck(nth, 9) < 0.2 { return LEAVE }
    if x.rem_euclid(n) == 0 { ONE } else if x.rem_euclid(n) == 1 && q.luck(q.t, nth) < 0.3 { TWO } else { LEAVE }
}
/// Feathers, laid like tiles along whatever is large enough: a light quill, a coloured tip.
fn feathers(_: &Skin, q: &Spot) -> Ink {
    if q.h < 5 || q.w < 6 || matches!(q.way, Facing::End | Facing::Under) {
        return LEAVE;
    }
    let row = q.v.div_euclid(3);
    match ((q.u + (row & 1) * 3).rem_euclid(6), q.v.rem_euclid(3)) { (4, 0 | 2) | (5, 1) => ONE, (0..=3, 1) => Ink(0, 1), (_, 2) => Ink(0, -1), _ => LEAVE }
}
/// Which of its other colours shows best on the wood.
fn on_wood(l: &Look) -> Mat {
    [l.metal, l.trim, l.accent].into_iter().max_by(|a, b| a.apart(&l.wood).total_cmp(&b.apart(&l.wood))).unwrap_or(l.trim)
}
/// Water, as it has always been written: up and down, up and down. (Two lines of it made a net, and there is no fish in it.)
fn water(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under) || q.h < 3 {
        return LEAVE;
    }
    // (round a haft it is only what a stone leaves behind that has been thrown in)
    if q.h < 5 {
        return one(q.w > 8 && matches!(q.s.rem_euclid(13), 0 | 2));
    }
    let y = [0, 1, 2, 1][q.s.rem_euclid(4) as usize];
    let from = ((q.h - 3) as f32 * k.at).round() as i32;
    one(q.v == from + y)
}
/// One line, on whatever is long enough for one. (On a ring or a knob it would only be a spot.)
fn seam(k: &Skin, q: &Spot) -> Ink {
    if q.w < 7 { LEAVE } else { skin::line(k, q) }
}
/// Stripes, but only over so much of the length, from `at` on.
fn banded(k: &Skin, q: &Spot) -> Ink {
    if q.along < k.at || q.along > k.at + 0.24 { LEAVE } else { skin::regimental(k, q) }
}
/// White, and black at both ends, as the bird is that stands in the ditch and thinks.
fn tipped(k: &Skin, q: &Spot) -> Ink {
    let x = q.along.min(1.0 - q.along) - if q.t.div_euclid(3) & 1 == 0 { 0.03 } else { 0.0 };
    if x < k.at { ONE } else { LEAVE }
}
/// Rows of colours on a chest: blocks of three with a dark line between them, and a plain border above and below.
fn coffer(_: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under) || q.h < 3 || q.w < 8 {
        return LEAVE;
    }
    let edge = q.h > 4 && (q.v == 0 || q.v == q.h - 1);
    if edge { return ONE }
    match q.s.rem_euclid(8) { 0 | 1 => ONE, 4 | 5 => TWO, _ => LEAVE }
}
/// The stripes of the headcloth, on what is long enough to hang down. Rings, knobs and rims stay as they are.
fn pleats(k: &Skin, q: &Spot) -> Ink {
    if q.w < 9 || q.h < 3 || matches!(q.way, Facing::End) { LEAVE } else { skin::stripes(k, q) }
}
/// Henna: a row of lozenges with a dot in each where there is room for them, and round the thin things a ring, a dot and a ring.
fn henna(k: &Skin, q: &Spot) -> Ink {
    if q.h >= 6 {
        return skin::frieze(k, q);
    }
    if q.w < 9 || q.h < 2 || matches!(q.way, Facing::End) {
        return LEAVE;
    }
    match q.s.rem_euclid(13) { 0 | 4 => ONE, 2 => one(q.v == q.h / 2), _ => LEAVE }
}
/// Stars in rows, a square to each, every other row between those of the last; on what is thin, one row.
fn stars(_: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End) || q.w < 5 {
        return LEAVE;
    }
    if q.h < 5 {
        return one(q.w > 9 && q.v == q.h / 2 && q.s.rem_euclid(6) == 0);
    }
    if q.v % 3 == 1 && (q.s + (q.v / 3 & 1) * 3).rem_euclid(6) == 0 { Ink(1, 1) } else { LEAVE }
}

const LOTUS: &[&str] = &[
    "1.1.1...2..",
    "11111..222.",
    ".111...222.",
    "..1.....1..",
    "",
    "1.1......",
    ".1.......",
];
const KEY: &[&str] = &[
    "1111..",
    "1..1..",
    "1.11..",
    "1...11",
    "",
    "11111...",
    "1...1...",
];
const EYES: &[&str] = &[
    ".1111..",
    "1.22.1.",
    ".1111..",
    ".1..1..",
    "",
    ".11.......",
    "1221......",
];
const BEADS: &[&str] = &["11.22."];
const SIGNS: &[&str] = &[
    // reeds
    "1.1.1", "1.1.1", "1.1.1", "1.1.1",
    // an eye
    ".111.", "1.1.1", ".111.", ".1...",
    // a hill
    "..1..", ".1.1.", "1...1", "11111",
    // a snake, sitting up
    ".11..", ".1...", ".1..1", ".1111",
    // a loaf over a basin
    ".111.", ".....", "1...1", "11111",
    // a pair of horns, with the sun in them
    "1.1.1", "1...1", ".111.", "..1..",
    // water
    ".....", ".1.1.", "1.1.1", ".....",
];
/// A blossom, wide open; and one on hafts, which is only the heart of it.
const POND: &[&str] = &[
    "1.1.1",
    "11211",
    ".121.",
    "",
    "1.1",
    ".2.",
];

const EYE: &[&str] = &[
    "..bbbbb..",
    ".b55##5b.",
    "b555##55b",
    ".b55##5b.",
    "..bbbbb..",
    "..b..b...",
    ".bb...bb.",
];
const SUN: &[&str] = &[
    "b..b..b",
    ".b...b.",
    "..www..",
    "b.wvw.b",
    "..www..",
    ".b...b.",
    "b..b..b",
];
const SMALL_SUN: &[&str] = &[
    "www",
    "wvw",
    "www",
];
const BEETLE: &[&str] = &[
    "..www..",
    "b.www.b",
    ".bbbbb.",
    "bbd#dbb",
    ".bd#db.",
    "b.d#d.b",
    "..b.b..",
];
const ASP: &[&str] = &[
    "......bb.",
    ".....bbwb",
    ".....bb..",
    ".bb...bb.",
    "b..b...b.",
    "....bbbb.",
];
const FEATHER: &[&str] = &[
    "...dd",
    "..ddb",
    ".ddbb",
    ".dbb.",
    ".b...",
    "b....",
];
const BOAT: &[&str] = &[
    "...ww....",
    "b..ww...b",
    "b.bbbb.b.",
    "bbbbbbbb.",
    ".bbbbbb..",
];
const GAZELLE: &[&str] = &[
    "......b.b",
    "......bb.",
    "......bbb",
    ".bbbbbb..",
    "bbbbbbb..",
    ".b.b.b...",
    ".b.b.b...",
];
const LILY: &[&str] = &[
    "w..b..w",
    ".wbbbw.",
    ".wbbbw.",
    "..bbb..",
    "...d...",
    "...d...",
];

pub const COAT: Coat = Coat {
    book: &[
        Page { name: "lotus and bud", weight: 1.3, least: 1, skin: |l, _| Skin::new(row, on_wood(l), l.accent).rows(LOTUS).gap(1.0).over(WOOD) },
        Page { name: "stepped key", weight: 1.2, least: 0, skin: |l, _| Skin::new(row, on_wood(l), l.trim).rows(KEY).over(WOOD) },
        Page { name: "eyes in a row", weight: 0.8, least: 2, skin: |l, _| Skin::new(row, on_wood(l), l.accent).rows(EYES).gap(1.0).over(WOOD) },
        Page { name: "a string of beads", weight: 1.2, least: 0, skin: |l, _| Skin::new(skin::frieze, on_wood(l), l.accent).rows(BEADS).over(WOOD) },
        Page { name: "water", weight: 1.1, least: 0, skin: |l, d| Skin::new(water, on_wood(l), l.trim).at(d.range(0.3, 0.7)).over(WOOD) },
        Page { name: "letters", weight: 1.0, least: 2, skin: |l, _| Skin::new(letters, on_wood(l), l.trim).rows(SIGNS).size(4.0).gap(1.0).over(WOOD) },
        Page { name: "the headcloth", weight: 0.9, least: 1, skin: |l, d| Skin::new(banded, on_wood(l), l.accent).size(4.0).gap(2.0).at(d.range(0.3, 0.6)).over(WOOD) },
        Page { name: "rings to the end", weight: 1.1, least: 0, skin: |l, d| Skin::new(skin::stripes, on_wood(l), l.trim).size(1.0).gap(*d.pick(&[4.0, 6.0])).over(WOOD) },
        Page { name: "one good line", weight: 1.2, least: 0, skin: |l, d| Skin::new(seam, l.trim, l.accent).size(1.0).gap(0.0).at(d.range(0.3, 0.7)).over(METAL | WOOD) },
        Page { name: "corners", weight: 1.0, least: 1, skin: |l, d| Skin::new(skin::corners, l.trim, l.trim).size(d.range(2.0, 4.0)).over(METAL) },
        Page { name: "feathers", weight: 0.9, least: 2, skin: |l, _| Skin::new(feathers, l.trim, l.accent).over(METAL) },
        Page { name: "dipped in it", weight: 0.8, least: 1, skin: |l, d| Skin::new(skin::halves, l.trim, l.accent).lean(d.range(-1.0, 1.0)).at(d.range(0.62, 0.78)).over(WOOD | METAL) },
        Page { name: "a bowl of stars", weight: 0.7, least: 3, skin: |l, _| Skin::new(stars, on_wood(l), on_wood(l)).over(WOOD) },
    ],
    marks: &[
        Stamp::drawn(EYE).weight(1.4), Stamp::drawn(SUN).weight(1.2), Stamp::drawn(SMALL_SUN).weight(1.4), Stamp::drawn(BEETLE).weight(1.2), Stamp::drawn(ASP), Stamp::drawn(FEATHER).weight(1.3),
        Stamp::drawn(BOAT), Stamp::drawn(GAZELLE), Stamp::drawn(LILY), Stamp::words("NOON", 'b').weight(0.7), Stamp::number(3, 'b').weight(0.8), Stamp::words("8", 'v').weight(0.5),
    ],
    laid: [8, 20, 45, 68, 88, 0],
    marked: [15, 40, 52, 62, 72, 0],
};

// ------------------------------------------------------------- finishes

/// What the soldiers get.
pub fn desert_bronze(d: &mut Dice) -> Look {
    Look { metal: SAND_BRONZE.toned(d.range(0.94, 1.08), 1.0), dark: LAMP_SOOT, trim: WASH_BLUE.toned(d.range(0.78, 0.9), 0.85), wood: LIMEWASH.stained(0xC8A878, d.range(0.4, 0.6)).weave(Weave::Grain), wrap: LAMP_SOOT.toned(1.2, 1.0).weave(Weave::Wrap), blade: SAND_BRONZE.toned(1.18, 1.0), accent: CARNELIAN, glow: NOON, bare: SAND_BRONZE, ..BARE }
}
/// Gold, on blue. The house's own, and everybody else's idea of it.
pub fn sun_gold(d: &mut Dice) -> Look {
    Look { metal: SUN_GOLD, dark: KINGS_EBONY.toned(0.9, 1.0), trim: FAIENCE.toned(1.08, 1.05), wood: NIGHT_STONE.turned(d.range(-6.0, 6.0)), wrap: KINGS_EBONY, blade: SUN_GOLD.toned(1.05, 0.95), accent: CARNELIAN.toned(1.1, 1.1), glow: NOON, bare: SAND_BRONZE, ..BARE }
}
pub fn reed_and_clay(d: &mut Dice) -> Look {
    Look { metal: FIRED_CLAY.turned(d.range(-4.0, 6.0)), dark: RIVER_MUD.toned(0.7, 0.8), trim: ALABASTER.toned(0.95, 1.1).sheen(0.1), wood: RIVER_REED.turned(d.range(-6.0, 10.0)), wrap: CORD, blade: SAND_BRONZE.toned(1.15, 0.9), accent: WASH_BLUE, glow: NOON, bare: ALABASTER, ..BARE }
}
/// Everything that can be glazed has been, and then the rims.
pub fn blue_glaze(d: &mut Dice) -> Look {
    let blue = FAIENCE.turned(d.range(-10.0, 12.0)).toned(1.06, 1.05).weave(Weave::Glass);
    Look { metal: blue, dark: KINGS_EBONY.toned(0.85, 1.0), trim: SUN_GOLD, wood: blue.toned(0.62, 1.1).weave(Weave::Plain), wrap: LINEN, blade: SUN_GOLD.toned(1.04, 1.0), accent: CARNELIAN.toned(1.1, 1.1), glow: NOON, bare: ALABASTER, ..BARE }
}
pub fn ebony_and_gold(d: &mut Dice) -> Look {
    let gem = *d.pick(&[FAIENCE.toned(1.15, 1.1), CARNELIAN.toned(1.15, 1.1), ALABASTER]);
    Look { metal: KINGS_EBONY.toned(1.35, 0.9), dark: LAMP_SOOT.toned(0.75, 0.8), trim: SUN_GOLD, wood: KINGS_EBONY.toned(0.85, 1.0), wrap: *d.pick(&[LINEN, CARNELIAN.weave(Weave::Wrap).sheen(0.1)]), blade: SUN_GOLD.toned(1.04, 1.0), accent: gem, glow: NOON, bare: SAND_BRONZE, ..BARE }
}
/// The sky at night, with gold for whoever is buried under it.
pub fn blue_stone(d: &mut Dice) -> Look {
    Look { metal: NIGHT_STONE.turned(d.range(-8.0, 6.0)), dark: LAMP_SOOT, trim: SUN_GOLD, wood: ALABASTER, wrap: NIGHT_STONE.toned(0.7, 0.9).weave(Weave::Wrap), blade: SUN_GOLD.toned(1.05, 1.0), accent: CARNELIAN.toned(1.1, 1.1), glow: NOON, bare: SAND_BRONZE, ..BARE }
}
/// White, and gold, and one blue. It is washed every morning.
pub fn temple_alabaster(d: &mut Dice) -> Look {
    Look { metal: ALABASTER.toned(1.02, 0.9), dark: NIGHT_STONE.toned(0.62, 0.8), trim: SUN_GOLD, wood: NIGHT_STONE.toned(d.range(0.92, 1.05), 1.0), wrap: LINEN.toned(0.94, 1.0), blade: PALE_GOLD, accent: NIGHT_STONE.toned(1.25, 1.1), glow: NOON, bare: ALABASTER, ..BARE }
}
/// Black, and the fire round the rim of it. One is not to look.
pub fn eclipse(d: &mut Dice) -> Look {
    let rim = Skin::new(skin::fade, CORONA, CORONA).size(3.0).at(d.range(0.86, 0.93)).over(METAL | WOOD | DARK);
    Look { metal: LAMP_SOOT.toned(1.55, 0.5).weave(Weave::Glass).sheen(0.7), dark: LAMP_SOOT.toned(0.75, 0.6), trim: CORONA, wood: LAMP_SOOT.toned(0.9, 0.5), wrap: LAMP_SOOT.toned(1.1, 0.5).weave(Weave::Wrap), blade: LAMP_SOOT.toned(2.1, 0.5).sheen(0.7), accent: CARNELIAN.toned(1.1, 1.2), glow: CORONA.glow(0.9), bare: COPPER, skin: [rim, Skin::none()], ..BARE }
}
/// Gold and blue by turns, as it hangs down behind the ears.
pub fn striped_headcloth(d: &mut Dice) -> Look {
    let n = *d.pick(&[3.0, 4.0]);
    let (gold, blue) = (SUN_GOLD, NIGHT_STONE.toned(0.95, 1.0));
    let cloth = Skin::new(pleats, blue, blue).size(n).gap(n).over(METAL);
    let below = Skin::new(pleats, gold, gold).size(n).gap(n).over(WOOD);
    Look { metal: gold, dark: LAMP_SOOT, trim: ALABASTER.toned(1.0, 0.8), wood: blue, wrap: blue.toned(0.85, 0.9).sheen(0.05).weave(Weave::Wrap), blade: PALE_GOLD, accent: CARNELIAN.toned(1.1, 1.1), glow: NOON, bare: SAND_BRONZE, skin: [cloth, below], ..BARE }
}
/// A box for somebody's sandals, painted so that he finds them again.
pub fn painted_coffer(d: &mut Dice) -> Look {
    let cream = ALABASTER.stained(0xE8C888, 0.4).sheen(0.2);
    let (red, blue) = (CARNELIAN.sheen(0.2), NIGHT_STONE.turned(d.range(-14.0, 6.0)).toned(1.1, 0.95).sheen(0.2));
    let rows = Skin::new(coffer, red, blue).over(METAL | WOOD);
    Look { metal: cream, dark: NIGHT_STONE.toned(0.7, 0.8), trim: WING_CASE.toned(1.0, 0.75).fleck((0, 0.0)).sheen(0.2), wood: cream.toned(0.82, 1.1), wrap: LEATHER.toned(0.8, 0.9), blade: SAND_BRONZE.toned(1.2, 1.0), accent: red, glow: NOON, bare: cream, skin: [rows, Skin::none()], ..BARE }
}
/// Still water, and what opens on it in the morning.
pub fn lotus_pool(d: &mut Dice) -> Look {
    let pool = FAIENCE.turned(d.range(-26.0, -14.0)).toned(0.98, 1.0);
    let leaf = WING_CASE.toned(0.78, 0.75).fleck((0, 0.0)).sheen(0.25);
    let white = ALABASTER.toned(1.04, 0.6);
    let open = Skin::new(row, white, LOTUS_PINK).rows(POND).gap(d.range(5.0, 8.0).floor()).over(METAL | WOOD);
    Look { metal: pool, dark: leaf.toned(0.6, 0.8), trim: LOTUS_PINK, wood: leaf, wrap: leaf.toned(0.85, 0.9).sheen(0.1).weave(Weave::Wrap), blade: ALABASTER, accent: white, glow: NOON, bare: ALABASTER, skin: [open, Skin::none()], ..BARE }
}
/// It was black when he went in. Three days, he says; the side that was turned to it says four.
pub fn sandstorm(d: &mut Dice) -> Look {
    let sand = DESERT_SAND.turned(d.range(-6.0, 6.0));
    // (the bands were bronze, and it went for the paint)
    let blown = Skin::new(skin::fade, sand, sand).size(4.0).at(d.range(0.42, 0.62)).over(METAL | WOOD);
    Look { metal: RIVER_MUD.toned(0.98, 0.7), dark: LAMP_SOOT.toned(0.75, 1.0), trim: SAND_BRONZE.toned(1.12, 1.0), wood: RIVER_MUD.toned(0.55, 0.8), wrap: CORD.toned(0.85, 0.8), blade: SAND_BRONZE.toned(1.1, 0.8), accent: FAIENCE.toned(1.05, 0.85), glow: NOON, bare: sand, skin: [blown, Skin::none()], ..BARE }
}
/// Green, unless one tilts it.
pub fn scarab(d: &mut Dice) -> Look {
    let case = WING_CASE.turned(d.range(-10.0, 24.0));
    let back = Skin::new(seam, SUN_GOLD, SUN_GOLD).size(1.0).gap(0.0).at(0.5).over(METAL);
    Look { metal: case, dark: LAMP_SOOT, trim: SUN_GOLD, wood: LAMP_SOOT.toned(1.1, 1.0), wrap: case.toned(0.75, 0.9).weave(Weave::Scale), blade: SUN_GOLD.toned(1.05, 1.0), accent: NIGHT_STONE.toned(1.3, 1.2), glow: NOON, bare: SAND_BRONZE, skin: [back, Skin::none()], ..BARE }
}
/// Nobody else may have it. There is a man who goes round and looks.
pub fn the_kings_red(d: &mut Dice) -> Look {
    let red = CARNELIAN.turned(d.range(-6.0, 4.0)).toned(1.05, 1.1).weave(Weave::Glass);
    Look { metal: red, dark: LAMP_SOOT, trim: SUN_GOLD, wood: KINGS_EBONY, wrap: LINEN, blade: SUN_GOLD.toned(1.05, 1.0), accent: ALABASTER, glow: NOON, bare: SAND_BRONZE, ..BARE }
}
/// Written on all over. It is a list of what is owed.
pub fn papyrus_and_ink(d: &mut Dice) -> Look {
    let page = PAPYRUS.turned(d.range(-6.0, 4.0));
    let hand = Skin::new(letters, LAMP_SOOT, LAMP_SOOT).rows(SIGNS).size(4.0).gap(1.0).over(METAL | WOOD);
    Look { metal: page, dark: LAMP_SOOT, trim: CARNELIAN.sheen(0.15), wood: page.toned(0.8, 1.15), wrap: LAMP_SOOT.toned(1.25, 0.8).weave(Weave::Wrap), blade: LAMP_SOOT.toned(1.5, 0.8).sheen(0.5), accent: LAMP_SOOT.toned(1.1, 1.0), glow: NOON, bare: page, skin: [hand, Skin::none()], ..BARE }
}
/// The boat goes under the earth for twelve hours, and this is what one sees from it.
pub fn night_boat(d: &mut Dice) -> Look {
    let night = NIGHT_STONE.toned(0.58, 0.9).turned(d.range(-8.0, 14.0)).fleck((0, 0.0));
    let sky = Skin::new(stars, PALE_GOLD, PALE_GOLD).over(METAL | WOOD);
    Look { metal: night, dark: LAMP_SOOT.toned(0.8, 0.8), trim: MOON_SILVER.toned(0.92, 0.9), wood: night.toned(0.85, 1.0), wrap: NIGHT_STONE.toned(0.95, 0.8).weave(Weave::Wrap), blade: MOON_SILVER, accent: PALE_GOLD, glow: NOON, bare: MOON_SILVER, skin: [sky, Skin::none()], ..BARE }
}
/// It has been fed.
pub fn crocodile(d: &mut Dice) -> Look {
    let hide = CROCODILE.turned(d.range(-10.0, 16.0));
    Look { metal: hide, dark: RIVER_MUD.toned(0.6, 0.8), trim: BONE.toned(1.06, 0.9), wood: hide.toned(0.72, 0.9).weave(Weave::Hide), wrap: hide.toned(0.8, 0.8).weave(Weave::Hide), blade: BONE.toned(1.08, 0.9), accent: SUN_GOLD.toned(1.0, 1.1), glow: NOON, bare: BONE, ..BARE }
}
/// White, with black tips.
pub fn ibis(d: &mut Dice) -> Look {
    let ink = Skin::new(tipped, LAMP_SOOT, LAMP_SOOT).at(d.range(0.14, 0.24)).over(METAL | WOOD);
    Look { metal: LIMEWASH.sheen(0.3), dark: WATERED.toned(0.85, 0.7).weave(Weave::Plain).sheen(0.4), trim: LAMP_SOOT, wood: LIMEWASH.toned(0.86, 1.0).weave(Weave::Grain), wrap: KINGS_EBONY.weave(Weave::Wrap), blade: WATERED.toned(0.8, 0.8), accent: LOTUS_PINK.toned(0.95, 1.2), glow: NOON, bare: LIMEWASH, skin: [ink, Skin::none()], ..BARE }
}
/// Somebody has been in there, and has left the light on.
pub fn broken_tomb(d: &mut Dice) -> Look {
    let light = Skin::new(fissures, NOON.glow(0.8), NOON.glow(0.8)).size(*d.pick(&[9.0, 11.0, 13.0])).over(METAL | WOOD);
    Look { metal: TOMB_STONE, dark: LAMP_SOOT, trim: NIGHT_STONE.toned(0.95, 0.8), wood: TOMB_STONE.toned(0.78, 1.0), wrap: LINEN.toned(0.85, 1.0), blade: SUN_GOLD, accent: SUN_GOLD, glow: NOON, bare: TOMB_STONE, skin: [light, Skin::none()], ..BARE }
}
/// Done with a pointed stick by an aunt, on the night before.
pub fn hennaed(d: &mut Dice) -> Look {
    let paste = HENNA.turned(d.range(-6.0, 6.0));
    let vine = Skin::new(henna, paste, paste).rows(&["..1..", ".1.1.", "1.1.1", ".1.1.", "..1.."]).gap(3.0).over(METAL | WOOD);
    Look { metal: BONE.toned(1.04, 0.8).fleck((0, 0.0)), dark: paste.toned(0.62, 0.8), trim: paste, wood: BONE.toned(0.84, 1.1), wrap: paste.toned(0.85, 0.9).weave(Weave::Wrap), blade: COPPER.toned(1.1, 1.0), accent: FAIENCE, glow: NOON, bare: BONE, skin: [vine, Skin::none()], ..BARE }
}
/// Cut out of the same quarry as the obelisk, on the same day, from what was left.
pub fn rose_granite(d: &mut Dice) -> Look {
    let stone = ROSE_GRANITE.turned(d.range(-10.0, 8.0));
    Look { metal: stone, dark: LAMP_SOOT, trim: SUN_GOLD, wood: KINGS_EBONY.toned(1.0, 0.6), wrap: *d.pick(&[KINGS_EBONY.weave(Weave::Wrap), LINEN]), blade: PALE_GOLD, accent: FAIENCE.toned(1.1, 1.0), glow: NOON, bare: stone, ..BARE }
}
/// White above, blue below, as every house in the village. It keeps off flies and tax collectors.
pub fn village_whitewash(d: &mut Dice) -> Look {
    let blue = WASH_BLUE.turned(d.range(-14.0, 10.0));
    let foot = Skin::new(skin::dip, blue, blue.toned(0.7, 1.0)).at(d.range(0.36, 0.52)).over(METAL | WOOD);
    Look { metal: LIMEWASH, dark: RIVER_MUD.toned(0.75, 0.8), trim: blue, wood: LIMEWASH.toned(0.86, 1.0), wrap: CORD, blade: SAND_BRONZE.toned(1.1, 0.9), accent: FIRED_CLAY.toned(1.1, 1.1), glow: NOON, bare: FIRED_CLAY, skin: [foot, Skin::none()], ..BARE }
}
/// The sun does not like it, and there was a good deal of talk.
pub fn silver_under_protest(d: &mut Dice) -> Look {
    Look { metal: MOON_SILVER.turned(d.range(-10.0, 6.0)), dark: LAMP_SOOT, trim: FAIENCE.toned(0.96, 1.05), wood: KINGS_EBONY.toned(1.0, 1.3), wrap: KINGS_EBONY.toned(0.9, 1.0).weave(Weave::Wrap), blade: MOON_SILVER.toned(1.05, 0.9), accent: CARNELIAN.toned(1.1, 1.1), glow: TANK, bare: MOON_SILVER, ..BARE }
}
/// Up to there the river came. It was a good year.
pub fn a_good_year(d: &mut Dice) -> Look {
    let mud = RIVER_MUD.toned(0.9, 0.9);
    let shore = Skin::new(skin::dip, mud, mud.toned(1.4, 1.1)).at(d.range(0.42, 0.56)).over(METAL);
    Look { metal: FIRED_CLAY.stained(0xE0B080, 0.45), dark: RIVER_MUD.toned(0.5, 0.8), trim: WING_CASE.toned(1.0, 0.75).fleck((0, 0.0)).sheen(0.1), wood: mud.weave(Weave::Grain), wrap: LINEN.toned(0.8, 1.1), blade: SAND_BRONZE.toned(1.15, 0.9), accent: PAPYRUS, glow: NOON, bare: FIRED_CLAY, skin: [shore, Skin::none()], ..BARE }
}
