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
    SUN_GOLD "sun gold" [0x7C4312, 0xA05E16, 0xC47F1E, 0xE2A02F, 0xF3C253, 0xFCE28F], fall(0.8), grain(0.6), belly(1.0), edge(0.5), sheen(0.75);
    /// with a third of silver in it, for those who have enough of the other
    PALE_GOLD "pale gold" [0x8C6A2C, 0xAB863A, 0xC8A34C, 0xDFBE68, 0xEFD78C, 0xFAEDBB], fall(0.7), grain(0.6), edge(0.5), sheen(0.75);
    /// what the soldiers get: bronze, rubbed with sand
    SAND_BRONZE "sand-rubbed bronze" [0x5E2F14, 0x7A411A, 0x975724, 0xB06F31, 0xC58A45, 0xD6A563], fall(0.75), grain(0.8), belly(1.0), sheen(0.55);
    /// blue glaze, as on hippopotamuses
    FAIENCE "blue glaze" [0x0C4654, 0x12606E, 0x1A7C87, 0x2A989E, 0x4DB4B2, 0x86CFC3], fall(0.65), grain(0.5), clump(2.2), edge(0.6), sheen(0.7);
    /// the night sky, dug up
    NIGHT_STONE "blue stone" [0x101A4C, 0x17286A, 0x1F3888, 0x2C4CA3, 0x4365B7, 0x6785C8], fall(0.6), grain(0.6), clump(2.0), fleck((0x4A3C9A, 0.12)), sheen(0.45);
    ALABASTER "alabaster" [0xAF9F80, 0xC1B294, 0xD1C4A9, 0xE0D5BE, 0xEDE5D3, 0xF8F3E7], fall(0.45), grain(0.5), clump(2.4), fleck((0xDCBE92, 0.12)), sheen(0.35);
    CARNELIAN "red stone" [0x54140E, 0x751D12, 0x972A18, 0xB63C20, 0xCE5830, 0xDF7C50], fall(0.6), grain(0.5), edge(0.6), sheen(0.6);
    /// black wood from up the river; it sinks
    KINGS_EBONY "king's ebony" [0x15131A, 0x1F1C25, 0x2A2731, 0x36323E, 0x44404C, 0x54505C], fall(0.5), belly(1.2), weave(Weave::Grain), sheen(0.35);
    /// the same, for whatever ought not to be looked at
    LAMP_SOOT "lamp soot" [0x131116, 0x1B181E, 0x242027, 0x2E2A32, 0x39353D, 0x46424A], fall(0.5), grain(0.6), sheen(0.2);
    FIRED_CLAY "fired clay" [0x6B2C1C, 0x843924, 0x9D492F, 0xB35D3D, 0xC57651, 0xD5936C], fall(0.6), grain(0.8), clump(2.0), sheen(0.08);
    LIMEWASH "limewash" [0xA8A69E, 0xBAB8AF, 0xCAC8C0, 0xD9D8D0, 0xE7E6DF, 0xF4F3EE], fall(0.4), grain(0.7), clump(2.2), sheen(0.08);
    /// what is left over when the dyer has done with the cloth
    WASH_BLUE "washing blue" [0x2A4A78, 0x355A8B, 0x426B9D, 0x537DAD, 0x6A92BD, 0x86A9CD], fall(0.45), grain(0.6), sheen(0.1);
    /// river reed, tied while it was green and forgotten in the sun
    RIVER_REED "river reed" [0x6A6A2C, 0x7F7F36, 0x949342, 0xA8A652, 0xBAB768, 0xCBC785], fall(0.45), weave(Weave::Flute), belly(1.2), sheen(0.15);
    LINEN "linen" [0x9E957F, 0xB1A993, 0xC3BCA7, 0xD3CDBB, 0xE1DCCD, 0xEEEBE0], fall(0.4), weave(Weave::Wrap), sheen(0.05);
    PAPYRUS "papyrus" [0x9A7C44, 0xAF9152, 0xC2A663, 0xD3BA79, 0xE1CC92, 0xEDDDAE], fall(0.35), weave(Weave::Brush), sheen(0.08);
    DESERT_SAND "sand" [0xA07B4C, 0xB58F5B, 0xC8A36D, 0xD8B682, 0xE5C99B, 0xF0DBB6], fall(0.35), grain(0.8), sheen(0.05);
    /// the wing-case of whoever rolls the sun along in the morning
    WING_CASE "beetle green" [0x063A2C, 0x0B543C, 0x126F4B, 0x208C59, 0x46A968, 0x86C67C], fall(0.8), belly(1.5), grain(0.5), clump(2.6), fleck((0x2A6CA0, 0.24)), sheen(0.95);
    CROCODILE "crocodile" [0x2B3A1A, 0x3A4C22, 0x4A5F2B, 0x5C7336, 0x718745, 0x8A9C5B], fall(0.45), belly(0.8), weave(Weave::Scale), sheen(0.2);
    /// what the river leaves on the fields, and on anybody who stands still
    RIVER_MUD "river mud" [0x2C2622, 0x3A322C, 0x494038, 0x594E45, 0x6A5E53, 0x7C7064], fall(0.4), grain(0.9), clump(2.2), sheen(0.05);
    /// the stone that obelisks are made of
    ROSE_GRANITE "rose granite" [0x6E4642, 0x855752, 0x9C6A64, 0xB27E77, 0xC5958D, 0xD6AEA5], fall(0.4), belly(0.8), weave(Weave::Stone), fleck((0x8E8088, 0.16)), sheen(0.45);
    TOMB_STONE "tomb limestone" [0x7E715C, 0x92856F, 0xA69983, 0xB8AC96, 0xC9BEAA, 0xD9D0BF], fall(0.4), grain(0.6), weave(Weave::Plate), sheen(0.08);
    LOTUS_PINK "lotus pink" [0x9C4560, 0xB65A74, 0xCD738A, 0xDF90A2, 0xEDAFBB, 0xF7D0D6], fall(0.4), grain(0.4), sheen(0.3);
    HENNA "henna" [0x4C1E12, 0x642A18, 0x7D3921, 0x954A2C, 0xAB5F3B, 0xBE7850], fall(0.45), grain(0.6), sheen(0.12);
    /// the moon's, who gets little of it
    MOON_SILVER "moon silver" [0x5C6474, 0x788292, 0x96A0AF, 0xB3BCC8, 0xCFD6DE, 0xECF0F3], fall(0.7), grain(0.5), edge(0.5), sheen(0.95);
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
/// On hafts and barrels they are written small, two squares high.
fn letters(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under) {
        return LEAVE;
    }
    if q.h < 5 {
        return skin::script(&Skin { rows: SMALL_SIGNS, size: 2.0, ..*k }, q);
    }
    if q.h > 6 && (q.v == (q.h - 4) / 2 - 2 || q.v == (q.h - 4) / 2 + 5) {
        return one(q.w > 5);
    }
    skin::script(k, q)
}
/// Cracks that go across it on the slant, each a square wide and none of them straight.
fn fissures(k: &Skin, q: &Spot) -> Ink {
    let x = q.s + q.t + (q.luck(q.t.div_euclid(2), 5) * 3.0) as i32;
    let n = k.size as i32;
    let nth = x.div_euclid(n);
    if q.luck(nth, 9) < 0.2 { return LEAVE }
    if x.rem_euclid(n) == 0 { ONE } else if x.rem_euclid(n) == 1 && q.luck(q.t, nth) < 0.3 { TWO } else { LEAVE }
}
/// Barbs of a feather, both ways from the quill, pointing where it flies.
fn barbs(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End) || q.w < 5 {
        return LEAVE;
    }
    let off = ((q.v as f32 - (q.h - 1) as f32 * 0.5).abs() + 0.5) as i32;
    if q.h > 4 && off == 0 { TWO } else { one((q.s - off).rem_euclid(k.gap as i32 + 1) == 0) }
}
/// Reeds along the water: stalks from the foot of every face, no two next to one another as high, and a bud on the high ones.
fn reeds(_: &Skin, q: &Spot) -> Ink {
    if !matches!(q.way, Facing::Side | Facing::Upper | Facing::Lower) || q.h < 3 || q.w < 6 {
        return LEAVE;
    }
    let high = match q.s.rem_euclid(6) { 0 => 0.85, 2 => 0.5, 4 => 0.7, _ => return LEAVE };
    let top = q.h - (q.h as f32 * high).round() as i32;
    if q.v == top && high > 0.6 { TWO } else { one(q.v >= top) }
}
/// Water, as it has always been written: up and down, up and down. A second line of it where there is depth enough.
fn water(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under) || q.h < 3 {
        return LEAVE;
    }
    let y = [0, 1, 2, 1][q.s.rem_euclid(4) as usize].min(if q.h < 5 { 1 } else { 2 });
    let from = ((q.h - if q.h > 7 { 6 } else { 3 }) as f32 * k.at).round() as i32;
    if q.v == from + y { ONE } else if q.h > 7 && q.v == from + y + 3 { TWO } else { LEAVE }
}
/// Stripes, but only over so much of the length, from `at` on.
fn banded(k: &Skin, q: &Spot) -> Ink {
    if q.along < k.at || q.along > k.at + 0.24 { LEAVE } else { skin::regimental(k, q) }
}
/// White, and black at both ends, as the bird is that stands in the ditch and thinks.
fn tipped(k: &Skin, q: &Spot) -> Ink {
    let x = q.along.min(1.0 - q.along) - if q.t & 1 == 0 { 0.02 } else { 0.0 };
    if x < k.at { ONE } else { LEAVE }
}
/// Rows of colours on a chest: blocks of three with a dark line between them, and a plain border above and below.
fn coffer(_: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under) || q.h < 3 || q.w < 5 {
        return LEAVE;
    }
    let edge = q.h > 4 && (q.v == 0 || q.v == q.h - 1);
    if edge { return ONE }
    match q.s.rem_euclid(8) { 0 | 1 => ONE, 4 | 5 => TWO, _ => LEAVE }
}
/// Stars in rows, each a cross of five, every other row between those of the last; on what is thin, a single one.
fn stars(_: &Skin, q: &Spot) -> Ink {
    let x = q.s;
    if q.h < 5 || matches!(q.way, Facing::Top | Facing::Under) {
        return one(q.v == q.h / 2 && x.rem_euclid(5) == 0 && !matches!(q.way, Facing::End));
    }
    let (row, y) = (q.v / 4, q.v % 4);
    let x = (x + (row & 1) * 3).rem_euclid(6);
    match (x, y) { (1, 1) => Ink(1, 1), (0 | 2, 1) | (1, 0 | 2) if q.h > 4 => ONE, _ => LEAVE }
}

const LOTUS: &[&str] = &[
    "1.1.1...2..",
    "11111..222.",
    ".111...222.",
    "..1.....1..",
    "",
    "1.1..2.",
    ".1...1.",
];
const KEY: &[&str] = &[
    "1111..",
    "1..1..",
    "1.11..",
    "1...11",
    "",
    "11..",
    ".111",
];
const EYES: &[&str] = &[
    ".1111..",
    "1.22.1.",
    ".1111..",
    ".1..1..",
    "",
    "11.",
    "2..",
];
const BEADS: &[&str] = &["11.22."];
const SIGNS: &[&str] = &[
    // a bird
    ".11", "11.", "111", "1.1",
    // a snake
    "11.", ".1.", "1..", "111",
    // water
    "1.1", ".1.", "1.1", ".1.",
    // a loaf over a basin
    ".1.", "111", "...", "111",
    // a reed
    ".1.", ".11", ".1.", ".1.",
    // the sun, and what he stands on
    "111", "1.1", "111", ".1.",
];
/// Two blossoms and a pad.
const POND: &[&str] = &[
    "1.1.1", "12221", ".111.",
    "..1..", ".121.", ".1.1.",
    ".....", ".2.2.", "..2..",
];

const SMALL_SIGNS: &[&str] = &["1.1", "111", "11.", ".11", "111", ".1.", "1..", "111", ".1.", "111", "111", "1.1"];

const EYE: &[&str] = &[
    "..bbbbb..",
    ".b#####b.",
    "b##wv##bb",
    ".b#vv#b..",
    "..bbbb...",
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
    ".w.",
    "wvw",
    ".w.",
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
        Page { name: "lotus and bud", weight: 1.3, least: 1, skin: |l, _| Skin::new(row, l.trim, l.accent).rows(LOTUS).gap(1.0).over(METAL | WOOD) },
        Page { name: "stepped key", weight: 1.2, least: 0, skin: |l, _| Skin::new(row, l.trim, l.trim).rows(KEY).over(METAL | WOOD) },
        Page { name: "eyes in a row", weight: 0.8, least: 2, skin: |l, _| Skin::new(row, l.trim, l.accent).rows(EYES).gap(1.0).over(METAL | WOOD) },
        Page { name: "a string of beads", weight: 1.3, least: 0, skin: |l, _| Skin::new(skin::frieze, l.trim, l.accent).rows(BEADS).over(METAL | WOOD | DARK) },
        Page { name: "water", weight: 1.1, least: 0, skin: |l, d| Skin::new(water, l.trim, l.trim).at(d.range(0.3, 0.7)).over(METAL | WOOD) },
        Page { name: "barbs", weight: 1.0, least: 1, skin: |l, d| Skin::new(barbs, l.trim, l.accent).gap(*d.pick(&[2.0, 3.0])).over(WOOD | METAL) },
        Page { name: "reeds", weight: 0.9, least: 0, skin: |l, _| Skin::new(reeds, l.trim, l.accent).over(METAL | WOOD) },
        Page { name: "letters", weight: 1.0, least: 2, skin: |l, _| Skin::new(letters, l.trim, l.trim).rows(SIGNS).size(4.0).gap(1.0).over(METAL | WOOD) },
        Page { name: "the headcloth", weight: 0.9, least: 1, skin: |l, d| Skin::new(banded, l.trim, l.accent).size(4.0).gap(2.0).at(d.range(0.3, 0.6)).over(METAL | WOOD) },
        Page { name: "gilt corners", weight: 1.0, least: 1, skin: |l, d| Skin::new(skin::corners, l.trim, l.trim).size(d.range(2.0, 4.0)).over(METAL | DARK | WOOD) },
        Page { name: "rings to the end", weight: 1.0, least: 0, skin: |l, d| Skin::new(skin::stripes, l.trim, l.trim).size(1.0).gap(*d.pick(&[4.0, 6.0])).over(WOOD | METAL) },
        Page { name: "a snake along it", weight: 0.9, least: 2, skin: |l, _| Skin::new(skin::serpent, l.trim, l.trim).size(1.0).gap(8.0).over(METAL | WOOD) },
        Page { name: "dipped by the river", weight: 0.7, least: 0, skin: |l, d| Skin::new(skin::halves, l.trim, l.accent).lean(d.range(-1.0, 1.0)).at(d.range(0.62, 0.78)).over(WOOD | METAL) },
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
    Look { metal: SAND_BRONZE.toned(d.range(0.94, 1.08), 1.0), dark: LAMP_SOOT, trim: FAIENCE.toned(0.95, 0.8), wood: LIMEWASH.stained(0xC8A878, d.range(0.4, 0.6)).weave(Weave::Grain), wrap: LAMP_SOOT.toned(1.2, 1.0).weave(Weave::Wrap), blade: SAND_BRONZE.toned(1.18, 1.0), accent: CARNELIAN, glow: NOON, bare: SUN_GOLD, ..BARE }
}
/// Gold, on blue. The house's own, and everybody else's idea of it.
pub fn sun_gold(d: &mut Dice) -> Look {
    Look { metal: SUN_GOLD, dark: KINGS_EBONY.toned(0.9, 1.0), trim: FAIENCE.toned(1.08, 1.05), wood: NIGHT_STONE.turned(d.range(-6.0, 6.0)), wrap: KINGS_EBONY, blade: SUN_GOLD.toned(1.05, 0.95), accent: CARNELIAN.toned(1.1, 1.1), glow: NOON, bare: SUN_GOLD, ..BARE }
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
    Look { metal: KINGS_EBONY.toned(1.35, 0.9), dark: LAMP_SOOT.toned(0.75, 0.8), trim: SUN_GOLD, wood: KINGS_EBONY.toned(0.85, 1.0), wrap: *d.pick(&[LINEN, CARNELIAN.weave(Weave::Wrap).sheen(0.1)]), blade: SUN_GOLD.toned(1.04, 1.0), accent: gem, glow: NOON, bare: SUN_GOLD, ..BARE }
}
/// The sky at night, with gold for whoever is buried under it.
pub fn blue_stone(d: &mut Dice) -> Look {
    Look { metal: NIGHT_STONE.turned(d.range(-8.0, 6.0)), dark: LAMP_SOOT, trim: SUN_GOLD, wood: ALABASTER, wrap: NIGHT_STONE.toned(0.7, 0.9).weave(Weave::Wrap), blade: SUN_GOLD.toned(1.05, 1.0), accent: CARNELIAN.toned(1.1, 1.1), glow: NOON, bare: SUN_GOLD, ..BARE }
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
    let n = *d.pick(&[2.0, 3.0]);
    let cloth = Skin::new(skin::stripes, NIGHT_STONE, NIGHT_STONE).size(n).gap(n).at(d.f()).over(METAL | WOOD);
    Look { metal: SUN_GOLD, dark: LAMP_SOOT, trim: CARNELIAN.toned(1.08, 1.1), wood: SUN_GOLD.toned(0.96, 1.0), wrap: LINEN, blade: PALE_GOLD, accent: FAIENCE.toned(1.15, 1.1), glow: NOON, bare: SUN_GOLD, skin: [cloth, Skin::none()], ..BARE }
}
/// A box for somebody's sandals, painted so that he finds them again.
pub fn painted_coffer(d: &mut Dice) -> Look {
    let cream = ALABASTER.stained(0xE8C888, 0.4).sheen(0.2);
    let (red, green) = (CARNELIAN.sheen(0.2), FAIENCE.turned(d.range(24.0, 44.0)).toned(0.95, 1.0).sheen(0.2));
    let rows = Skin::new(coffer, red, green).over(METAL | WOOD);
    Look { metal: cream, dark: NIGHT_STONE.toned(0.7, 0.8), trim: red, wood: cream.toned(0.82, 1.1), wrap: LEATHER.toned(0.8, 0.9), blade: SAND_BRONZE.toned(1.2, 1.0), accent: green, glow: NOON, bare: cream, skin: [rows, Skin::none()], ..BARE }
}
/// Still water, and what opens on it in the morning.
pub fn lotus_pool(d: &mut Dice) -> Look {
    let pool = FAIENCE.turned(d.range(-24.0, -4.0)).toned(0.98, 1.0);
    let open = Skin::new(skin::strewn, *d.pick(&[LOTUS_PINK, ALABASTER.toned(1.04, 0.6)]), SUN_GOLD.toned(1.05, 1.0)).rows(POND).size(3.0).gap(3.0).at(0.75).over(METAL | WOOD);
    Look { metal: pool, dark: WING_CASE.toned(0.6, 0.8).sheen(0.3), trim: LOTUS_PINK, wood: WING_CASE.toned(1.05, 0.8).fleck((0, 0.0)).sheen(0.3), wrap: LINEN, blade: ALABASTER, accent: SUN_GOLD, glow: NOON, bare: ALABASTER, skin: [open, Skin::none()], ..BARE }
}
/// It was black when he went in. Three days, he says; the side that was turned to it says four.
pub fn sandstorm(d: &mut Dice) -> Look {
    let sand = DESERT_SAND.turned(d.range(-6.0, 6.0));
    let blown = Skin::new(skin::fade, sand, sand).size(7.0).at(d.range(0.42, 0.62)).over(METAL | WOOD | DARK | TRIM);
    Look { metal: RIVER_MUD.toned(0.85, 0.7), dark: LAMP_SOOT, trim: SAND_BRONZE, wood: RIVER_MUD.toned(0.55, 0.8), wrap: CORD.toned(0.85, 0.8), blade: SAND_BRONZE.toned(1.1, 0.8), accent: sand, glow: NOON, bare: sand, skin: [blown, Skin::none()], ..BARE }
}
/// Green, unless one tilts it.
pub fn scarab(d: &mut Dice) -> Look {
    let case = WING_CASE.turned(d.range(-10.0, 24.0));
    let seam = Skin::new(skin::line, SUN_GOLD, SUN_GOLD).size(1.0).gap(0.0).at(0.5).over(METAL);
    Look { metal: case, dark: LAMP_SOOT, trim: SUN_GOLD, wood: LAMP_SOOT.toned(1.1, 1.0), wrap: case.toned(0.75, 0.9).weave(Weave::Scale), blade: SUN_GOLD.toned(1.05, 1.0), accent: NIGHT_STONE.toned(1.3, 1.2), glow: NOON, bare: SUN_GOLD, skin: [seam, Skin::none()], ..BARE }
}
/// Nobody else may have it. There is a man who goes round and looks.
pub fn the_kings_red(d: &mut Dice) -> Look {
    let red = CARNELIAN.turned(d.range(-6.0, 4.0)).toned(1.05, 1.1).weave(Weave::Glass);
    Look { metal: red, dark: LAMP_SOOT, trim: SUN_GOLD, wood: KINGS_EBONY, wrap: ALABASTER.weave(Weave::Wrap).sheen(0.1), blade: SUN_GOLD.toned(1.05, 1.0), accent: ALABASTER, glow: NOON, bare: SUN_GOLD, ..BARE }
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
    Look { metal: night, dark: LAMP_SOOT.toned(0.8, 0.8), trim: PALE_GOLD, wood: night.toned(0.85, 1.0), wrap: NIGHT_STONE.toned(0.95, 0.8).weave(Weave::Wrap), blade: MOON_SILVER, accent: MOON_SILVER, glow: NOON, bare: MOON_SILVER, skin: [sky, Skin::none()], ..BARE }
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
    let vine = Skin::new(row, paste, paste).rows(&["..1..1", ".111.1", "11.111", ".111.1", "..1..1", "", "1.1.", ".1.1"]).over(METAL | WOOD);
    Look { metal: BONE.toned(1.04, 0.8).fleck((0, 0.0)), dark: paste.toned(0.62, 0.8), trim: paste, wood: BONE.toned(0.84, 1.1), wrap: paste.toned(0.85, 0.9).weave(Weave::Wrap), blade: COPPER.toned(1.1, 1.0), accent: FAIENCE, glow: NOON, bare: BONE, skin: [vine, Skin::none()], ..BARE }
}
/// Cut out of the same quarry as the obelisk, on the same day, from what was left.
pub fn rose_granite(d: &mut Dice) -> Look {
    let stone = ROSE_GRANITE.turned(d.range(-10.0, 8.0));
    Look { metal: stone, dark: LAMP_SOOT, trim: *d.pick(&[SUN_GOLD, PALE_GOLD]), wood: KINGS_EBONY.toned(1.0, 0.6), wrap: KINGS_EBONY.weave(Weave::Wrap), blade: PALE_GOLD, accent: FAIENCE.toned(1.1, 1.0), glow: NOON, bare: stone, ..BARE }
}
/// White above, blue below, as every house in the village. It keeps off flies and tax collectors.
pub fn village_whitewash(d: &mut Dice) -> Look {
    let blue = WASH_BLUE.turned(d.range(-14.0, 10.0));
    let foot = Skin::new(skin::dip, blue, blue.toned(0.7, 1.0)).at(d.range(0.36, 0.52)).over(METAL | WOOD);
    Look { metal: LIMEWASH, dark: RIVER_MUD.toned(0.75, 0.8), trim: blue, wood: LIMEWASH.toned(0.86, 1.0), wrap: CORD, blade: SAND_BRONZE.toned(1.1, 0.9), accent: FIRED_CLAY.toned(1.1, 1.1), glow: NOON, bare: FIRED_CLAY, skin: [foot, Skin::none()], ..BARE }
}
/// The sun does not like it, and there was a good deal of talk.
pub fn silver_under_protest(d: &mut Dice) -> Look {
    Look { metal: MOON_SILVER.turned(d.range(-10.0, 6.0)), dark: LAMP_SOOT, trim: NIGHT_STONE, wood: KINGS_EBONY.toned(1.0, 1.3), wrap: NIGHT_STONE.toned(0.65, 0.8).weave(Weave::Wrap), blade: MOON_SILVER.toned(1.05, 0.9), accent: FAIENCE.toned(1.2, 1.1), glow: TANK, bare: MOON_SILVER, ..BARE }
}
/// Up to there the river came. It was a good year.
pub fn a_good_year(d: &mut Dice) -> Look {
    let mud = Skin::new(skin::dip, RIVER_MUD, WING_CASE.toned(1.1, 0.8).sheen(0.1)).at(d.range(0.42, 0.62)).over(METAL | WOOD | TRIM);
    Look { metal: FIRED_CLAY.stained(0xE0B080, 0.45), dark: RIVER_MUD.toned(0.6, 0.8), trim: PAPYRUS, wood: PAPYRUS.toned(0.9, 1.0).weave(Weave::Grain), wrap: LINEN.toned(0.8, 1.1), blade: SAND_BRONZE.toned(1.15, 0.9), accent: WING_CASE.toned(1.1, 0.8).sheen(0.2), glow: NOON, bare: FIRED_CLAY, skin: [mud, Skin::none()], ..BARE }
}
