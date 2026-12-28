//! Cinderlock Works: red brass, black iron and steam. What it paints with.
//!
//! Off `concept_rifle_01`, `concept_shotgun_scrap_00`, `concept_steampunk_00` and `concept_minigun_00`: brass that goes from ochre
//! through copper to ox-blood as it goes down a face, iron that is nearly black and has a little brown in it, oak that has
//! drunk oil. Whatever else they paint, those three can be told from one another across a street.

use super::*;
use crate::paint::Facing;

mats! {
    /// red brass as the deep people pour it: ochre on top, rust in the middle, ox-blood at the foot
    WORKS_BRASS "works brass" [0x72342A, 0x8A4534, 0xA05A3C, 0xB2724A, 0xBE8C52, 0xCFA764], fall(0.85), edge(0.3), belly(0.9), grain(1.0), fleck((0xAB6F50, 0.14)), sheen(0.6);
    /// black iron, warm, with a breath of grey where hands have been
    WORKS_IRON "works iron" [0x201C1A, 0x2B2521, 0x3A312C, 0x494039, 0x5C514B, 0x70665F], fall(0.5), grain(1.0), belly(1.2), fleck((0x46403F, 0.18)), sheen(0.55);
    /// the same before anybody has touched it
    WORKS_BLACK "works black" [0x161514, 0x1E1C1A, 0x282522, 0x322E2A, 0x3E3934, 0x4B4640], fall(0.5), grain(0.9), fleck((0x2E2A20, 0.14));
    /// pit props that have drunk oil for forty years: nearly black, and red where they are worn
    PIT_OAK "pit oak" [0x210E0B, 0x2D1511, 0x3A1C16, 0x49251B, 0x593021, 0x6A3D2A], grain(1.0), belly(1.2), fall(0.35), fleck((0x4A1F1C, 0.26)), sheen(0.15);
    /// the same, cut in squares for the hand
    PIT_CHEQUER "pit oak, chequered" [0x210E0B, 0x2D1511, 0x3A1C16, 0x49251B, 0x593021, 0x6A3D2A], grain(0.8), fall(0.3), fleck((0x4A1F1C, 0.25)), weave(Weave::Check), sheen(0.15);
    /// stove blacking on cast iron: a little blue, and grey where it has been rubbed
    BLACK_LEAD "black lead" [0x1D2026, 0x282C34, 0x353A44, 0x434955, 0x535A67, 0x666D7A], fall(0.6), grain(0.6), belly(1.4), edge(0.7), sheen(0.55);
    /// enamel, as on a winding engine
    ENGINE_GREEN "engine green" [0x12281E, 0x1A392B, 0x234B38, 0x2E5F47, 0x3D7358, 0x54896D], fall(0.55), grain(0.35), belly(1.3), edge(0.8), sheen(0.45);
    /// enamel again, as on the trucks that go behind it
    OX_BLOOD "ox-blood" [0x340D0E, 0x491416, 0x5F1D1D, 0x762926, 0x8C3932, 0xA04D42], fall(0.55), grain(0.35), belly(1.3), edge(0.8), sheen(0.45);
    /// what every handle is painted that one had better not turn
    VALVE_RED "valve red" [0x5A1512, 0x721D18, 0x8A271F, 0xA23428, 0xB74635, 0xC85C47], fall(0.45), grain(0.3), belly(1.0), edge(0.6), sheen(0.45);
    /// and as on the engine that only runs on the owner's birthday
    ENGINE_BLUE "engine blue" [0x101E3A, 0x182B4F, 0x223A64, 0x2F4B7A, 0x415F8F, 0x5975A4], fall(0.55), grain(0.35), belly(1.3), edge(0.8), sheen(0.45);
    /// the inside of the manager's coach
    COACH_CREAM "coach cream" [0x9A8558, 0xB09A6A, 0xC5AF7E, 0xD6C294, 0xE4D3AB, 0xF0E3C4], fall(0.45), grain(0.35), edge(0.5), sheen(0.4);
    /// what is painted on everything that comes down from above
    LOOK_OUT "look-out yellow" [0x8E6118, 0xA5761D, 0xBB8A24, 0xCF9F31, 0xE0B446, 0xEDC865], fall(0.4), grain(0.5), sheen(0.25);
    /// brass that an apprentice has stood over with sand and vinegar
    SCOURED_BRASS "scoured brass" [0x94603A, 0xAE7A42, 0xC5934E, 0xD9AC61, 0xEAC37D, 0xF6DAA2], fall(0.75), grain(0.6), edge(0.6), belly(1.0), sheen(0.75);
    /// iron dipped in hot zinc, in flowers of frost
    ZINC_BATH "zinc bath" [0x565C60, 0x656C70, 0x767D80, 0x878E90, 0x999F9F, 0xABB0AE], fall(0.35), grain(0.6), weave(Weave::Stone), sheen(0.5);
    /// iron that has stood a year in a flooded gallery
    DROWNED_IRON "drowned iron" [0x3A1F14, 0x4F2B1B, 0x653924, 0x7B4A2E, 0x905D3C, 0xA4734F], fall(0.45), grain(0.9), weave(Weave::Rot), sheen(0.05);
    /// how high the water stood
    TIDE_MARK "tide mark" [0x35493E, 0x445C4E, 0x557060, 0x688573, 0x7E9A87, 0x97AE9B], grain(0.6), sheen(0.1);
    /// what runs off the lamps
    TALLOW "tallow" [0x8E7A56, 0xA5906A, 0xBAA680, 0xCDBB97, 0xDDCFB0, 0xEBE1C9], fall(0.3), grain(0.5), sheen(0.35);
    /// iron out of the fire, going cold from the edges inward
    HOT_IRON "iron out of the fire" [0x8E1E0C, 0xB23410, 0xD04E16, 0xE86C22, 0xF68E38, 0xFFB45C], fall(0.3), grain(0.8), glow(0.55);
    /// black tape, gone smooth where the hand is
    GRIP_TAPE "grip tape" [0x181716, 0x201E1D, 0x292725, 0x32302D, 0x3C3936, 0x474441], fall(0.3), grain(0.2), weave(Weave::Wrap), sheen(0.05);
    /// the line that holds the props up, and has been through the tar
    PROP_LINE "prop line" [0x51432F, 0x5E4E38, 0x6B5A41, 0x79674B, 0x877457, 0x958264], fall(0.3), grain(0.2), weave(Weave::Wrap), sheen(0.05);
    /// lime and water, slapped on with a broad brush
    PIT_LIMEWASH "pit limewash" [0x9A9788, 0xADAA9B, 0xBFBCAD, 0xD0CEC0, 0xE0DED2, 0xEFEEE5], fall(0.3), grain(0.7), sheen(0.1);
    /// what goes on iron before the paint does: it is pink, and nobody who has it on his gun wants to hear about it
    FIRST_COAT "first coat" [0x8A4A45, 0x9F5C55, 0xB47067, 0xC6857A, 0xD59B8E, 0xE2B2A5], fall(0.4), grain(0.4), sheen(0.15);
    /// the enamel of a tin mug
    CANTEEN_WHITE "canteen white" [0xA3ACB2, 0xB6BEC2, 0xC8CED1, 0xD9DEDF, 0xE8EBEB, 0xF6F8F6], fall(0.45), grain(0.3), belly(0.8), edge(0.4), sheen(0.45);
    /// a blackboard, wiped with a sleeve
    SUMS_BOARD "board for sums" [0x1B2B25, 0x263A32, 0x334A40, 0x405A4F, 0x506B5F, 0x627E71], fall(0.35), grain(0.5), weave(Weave::Brush), sheen(0.1);
    /// what every train stops for
    DANGER_RED "danger red" [0x76100F, 0x901814, 0xAA221B, 0xC23226, 0xD44B39, 0xE16A55], fall(0.45), grain(0.3), belly(1.1), edge(0.6), sheen(0.45);
    /// firedamp, burning low along the roof
    DAMP_FLAME "burning damp" [0x1C45A8, 0x2559C2, 0x2F72D8, 0x428DE6, 0x62ABF0, 0x90C9F6], fall(0.3), grain(0.8), glow(0.5);
    /// a spot on something that lives in the ashes
    SALAMANDER_SPOT "salamander yellow" [0xAA5C12, 0xC06F17, 0xD48422, 0xE49A30, 0xEEAF48, 0xF4C466], fall(0.4), grain(0.4), sheen(0.45);
    /// the silk of the banner that goes in front of the band
    GALA_SILK "gala silk" [0x4E0A1E, 0x660F28, 0x7F1734, 0x972443, 0xAD3A57, 0xC0566F], fall(0.6), grain(0.3), belly(1.6), sheen(0.5);
    /// copper ore, cut and polished (the waves in it are laid over it: `layers`)
    WORKS_MALACHITE "works malachite" [0x0E3E32, 0x145142, 0x1D6552, 0x2C7A64, 0x429078, 0x5EA68C], fall(0.35), grain(0.3), sheen(0.55);
}

const HAMMERS: &[&str] = &[
    "ee...ee",
    "eed.dee",
    ".ed.de.",
    "..ddd..",
    "..ddd..",
    ".dd.dd.",
    "dd...dd",
];
const LOCK: &[&str] = &[
    ".ggg.",
    ".g.g.",
    "ggggg",
    "ggDgg",
    "ggEDg",
    "gDEEg",
    "ggggg",
];
const COG: &[&str] = &[
    ".e.e.",
    "eeeee",
    ".e#e.",
    "ddddd",
    ".d.d.",
];
const PIT_LAMP: &[&str] = &[
    "..h..",
    ".hhh.",
    ".hEh.",
    ".hEh.",
    "hhhhh",
];
const CANARY: &[&str] = &[
    "...DD..",
    "..D#DD.",
    "..DDDEE",
    "DDDDE..",
    "..C....",
];
const BOLT: &[&str] = &[
    "ggggg",
    "gggEg",
    "ggEgg",
    "gEEEg",
    "ggEgg",
    "gEggg",
    "ggggg",
];
/// Where the frame is, and everywhere but there.
const BODY: u16 = skin::slot(Slot::Frame);
const OFF: u16 = skin::slot(Slot::Stock) | skin::slot(Slot::Mag) | skin::slot(Slot::Barrel);
const GAUGE: &[&str] = &[
    ".ggg.",
    "gFFgg",
    "gFgFg",
    "gEEEg",
    ".ggg.",
];
const TEETH: &[&str] = &["1.1.", "1111"];
const PICKS: &[&str] = &["11.11", "1.1.1", "..1..", "..1.."];
const RIVETS: &[&str] = &["3...", "-..."];
const SUMS: &[&str] = &[
    "1.1.1", "1.1.1",
    ".1.1.", "1.1.1",
    "11111", ".111.",
    "1..11", "11..1",
];

/// On the brass, in black; or on the black, in brass. (Half of what they make is mostly the one, and half mostly the other.)
fn either(l: &Look, d: &mut Dice) -> (Mat, u16) {
    if d.chance(0.55) { (l.dark, TRIM | METAL) } else { (l.trim, METAL | DARK | WOOD) }
}

pub const COAT: Coat = Coat {
    book: &[
        // lined out by hand, as an engine is
        Page { name: "lined", weight: 1.5, least: 1, skin: |l, d| { let (m, on) = either(l, d); Skin::new(skin::line, m, m).size(1.0).gap(*d.pick(&[0.0, 2.0])).at(d.range(0.2, 0.6)).over(on & !WOOD) } },
        Page { name: "corners", weight: 1.4, least: 1, skin: |l, d| { let (m, on) = either(l, d); Skin::new(skin::corners, m, m).size(d.range(2.0, 4.0)).over(on) } },
        Page { name: "a row of rivets", weight: 1.2, least: 0, skin: |l, _| Skin::new(skin::frieze, l.trim, l.dark).rows(RIVETS).over(METAL | DARK) },
        Page { name: "mind the front", weight: 0.7, least: 0, skin: |_, _| Skin::new(front, LOOK_OUT, WORKS_BLACK).size(2.0).gap(2.0).lean(1.0).at(0.87).over(METAL | DARK | TRIM) },
        Page { name: "red end", weight: 0.9, least: 0, skin: |l, d| Skin::new(skin::halves, VALVE_RED, l.dark).at(d.range(0.72, 0.86)).over(METAL | DARK | TRIM) },
        Page { name: "bundles of five", weight: 0.8, least: 1, skin: |l, d| { let (m, on) = either(l, d); Skin::new(bundles, m, m).gap(6.0).at(d.range(0.0, 1.0)).over(on) } },
        Page { name: "cog teeth", weight: 0.9, least: 2, skin: |l, d| { let (m, on) = either(l, d); Skin::new(skin::frieze, m, m).rows(TEETH).over(on & !WOOD) } },
        Page { name: "lozenges", weight: 1.0, least: 2, skin: |l, d| { let (m, on) = either(l, d); Skin::new(lozenges, m, m).gap(*d.pick(&[3.0, 5.0])).over(on) } },
        Page { name: "picks", weight: 0.7, least: 2, skin: |l, d| { let (m, on) = either(l, d); Skin::new(skin::frieze, m, m).rows(PICKS).gap(2.0).over(on) } },
        Page { name: "out of the fire", weight: 0.9, least: 2, skin: |_, d| Skin::new(skin::fade, HOT_IRON, HOT_IRON).size(4.0).at(d.range(0.80, 0.90)).over(METAL | DARK | TRIM) },
        Page { name: "chimney rings", weight: 1.0, least: 1, skin: |l, d| Skin::new(skin::stripes, l.trim, l.trim).size(1.0).gap(*d.pick(&[5.0, 7.0])).over(METAL | DARK).only(skin::slot(Slot::Barrel) | skin::slot(Slot::Muzzle)) },
        Page { name: "flames", weight: 0.6, least: 3, skin: |l, d| Skin::new(skin::flames, HOT_IRON.toned(0.8, 0.9).glow(0.0), l.trim).at(d.range(0.35, 0.6)).over(METAL | DARK) },
        Page { name: "a seam of it", weight: 0.6, least: 3, skin: |l, d| Skin::new(seam, l.trim, l.trim).size(d.range(10.0, 13.0)).over(METAL | DARK) },
    ],
    // (on a frame, which is brass or paint as a rule, in black; on whatever else there is room, in the metal of the frame)
    marks: &[
        Stamp::drawn(HAMMERS).on(OFF), Stamp::drawn(LOCK).least(1), Stamp::drawn(COG).weight(1.2).on(OFF), Stamp::drawn(PIT_LAMP), Stamp::drawn(CANARY).least(1), Stamp::drawn(GAUGE).least(2), Stamp::drawn(BOLT).least(1),
        Stamp::number(2, 'g').weight(1.4).on(BODY), Stamp::number(2, 'e').weight(1.0).on(OFF), Stamp::number(3, 'g').weight(1.0).on(BODY), Stamp::words("CW", 'g').on(BODY), Stamp::words("CW", 'e').on(OFF),
        Stamp::words("HOT", 'g').weight(0.7).on(BODY), Stamp::words("PIT 4", 'g').weight(0.6).on(BODY), Stamp::words("NO", 'g').weight(0.5).on(BODY),
    ],
    laid: [10, 26, 50, 74, 92, 0],
    marked: [16, 42, 52, 60, 70, 0],
};
/// Stripes, but only from `at` of the way on: for the end that one had better not touch.
fn front(k: &Skin, q: &Spot) -> Ink {
    if q.along < k.at { skin::LEAVE } else if bars(k, q) == skin::ONE { skin::ONE } else { skin::TWO }
}
/// Bars as on a barrier: on the slant where a flank is high enough to show one, straight across everything that is not. Each is
/// counted from the upper edge of its face, so that it meets there the one that comes over the top.
fn bars(k: &Skin, q: &Spot) -> Ink {
    let down = if q.way == Facing::Side && q.h > 4 { q.v } else { 0 };
    skin::one((q.s + down * k.lean as i32).rem_euclid((k.size + k.gap) as i32) < k.size as i32)
}

/// One band across it, once, at `at` of the way, `size` hundredths of the whole long; the second colour on either side of it.
fn band(k: &Skin, q: &Spot) -> Ink {
    let x = (q.along - k.at) * 100.0;
    if (0.0..k.size).contains(&x) { skin::ONE } else if (-2.6..k.size + 2.6).contains(&x) { skin::TWO } else { skin::LEAVE }
}
/// Rings in bundles, four to each, as one counts on a wall.
fn bundles(k: &Skin, q: &Spot) -> Ink {
    let x = (q.s + (k.at * 16.0) as i32).rem_euclid(7 + k.gap as i32);
    skin::one(x < 7 && x & 1 == 0)
}
/// Lozenges in a row along the middle of a flank, light in the middle, `gap` squares from one to the next: as many as go on it
/// whole, and none cut in two at the end of a face. Where there is no height for a proper one it is a nut.
fn lozenges(k: &Skin, q: &Spot) -> Ink {
    let rows: &'static [&'static str] = if q.h > 6 { &["..1..", ".111.", "11311", ".111.", "..1.."] } else { &[".11.", "1331", ".11."] };
    if q.way == Facing::Side || q.way == Facing::Upper && q.slot == Slot::Barrel { skin::frieze(&k.rows(rows), q) } else { skin::LEAVE }
}
/// What is owed: strokes in fours along a flank, as high as there is room for and no higher than four.
fn owed(_: &Skin, q: &Spot) -> Ink {
    let (n, high) = ((q.w + 1) / 10, (q.h - 2).min(4));
    let (x, y) = (q.u - (q.w - n * 10 + 3) / 2, q.v - (q.h - high) / 2);
    if q.h < 4 || matches!(q.way, Facing::Top | Facing::Under | Facing::End) || !(0..n * 10).contains(&x) || !(0..high).contains(&y) {
        return skin::LEAVE;
    }
    skin::one(x % 10 < 7 && x % 10 % 2 == 0)
}
/// A seam of something, every `size` squares or so: over the top of a thing and down both flanks of it on the slant, in one piece
/// all the way.
fn seam(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under) {
        return skin::LEAVE;
    }
    let (wide, v) = (k.size as i32, if q.way == Facing::Side { q.v } else { 0 });
    let here = q.s.div_euclid(wide);
    // (one that began over the last stretch may have come as far as this one)
    skin::one((here - 1..=here + 1).any(|n| {
        let runs = |v: i32| n * wide + (q.luck(n, 41) * wide as f32 * 0.6) as i32 + (v * 3 / 4) * if q.luck(n, 43) < 0.5 { 1 } else { -1 };
        let (a, b) = (runs(v), runs(v + 1));
        (a.min(b)..=a.max(b)).contains(&q.s)
    }))
}
/// A wire along the upper and the lower edge of a flank.
fn edged(_: &Skin, q: &Spot) -> Ink {
    skin::one(q.way == Facing::Side && q.w > 7 && q.h > 3 && (q.v == 0 || q.v == q.h - 1))
}
/// Layers, one wave under the other: a dark line in every three, in what is there already.
fn layers(_: &Skin, q: &Spot) -> Ink {
    let wave = [0, 0, 1, 1, 2, 2, 1, 1][q.s.rem_euclid(8) as usize];
    if q.w > 4 && q.h > 2 && (q.v + wave).rem_euclid(4) == 2 { Ink(0, -2) } else { skin::LEAVE }
}
/// Patches over the back of it, as if something had been poured there and had come down either side; no two of a length.
fn saddles(_: &Skin, q: &Spot) -> Ink {
    let (n, x) = (q.s.div_euclid(10), q.s.rem_euclid(10));
    let (from, long) = ((q.luck(n, 3) * 4.0) as i32, 3 + (q.luck(n, 5) * 3.0) as i32);
    let (deep, less) = match q.way {
        Facing::Top | Facing::Upper => (99, 0),
        Facing::Side => (2 + (q.luck(n, 7) * 3.0) as i32, (q.v + 1) / 2),
        _ => return skin::LEAVE,
    };
    skin::one(q.v < deep && x >= from + less && x < from + long - less)
}
/// What has run down here and there, and set: from the upper edge of a face, two squares wide, each as long as it got (`size`
/// at the most). `at` is how many of the places have one.
fn runs_down(k: &Skin, q: &Spot) -> Ink {
    let n = q.s.div_euclid(3);
    if q.luck(n, 5) > k.at || q.s.rem_euclid(3) == 2 && q.luck(n, 6) < 0.7 {
        return skin::LEAVE;
    }
    let long = 1 + (q.luck(q.s, 17) * k.size) as i32;
    match q.way {
        Facing::Top => skin::ONE,
        Facing::Side | Facing::Upper | Facing::End => if q.v < long - 1 { skin::ONE } else if q.v < long { Ink(1, 1) } else { skin::LEAVE },
        _ => skin::LEAVE,
    }
}
/// A fringe along the foot of everything that hangs: a braid, and every other thread below it.
fn fringe(_: &Skin, q: &Spot) -> Ink {
    if q.h < 4 || matches!(q.way, Facing::Top | Facing::Under | Facing::End) {
        skin::LEAVE
    } else if q.v == q.h - 2 {
        Ink(1, 1)
    } else {
        skin::one(q.v == q.h - 1 && q.s & 1 == 0)
    }
}

// ------------------------------------------------------------- finishes
//
// (Most of what comes out of the works has its body in `trim` and its barrel in `metal`: so what a thing is painted is `trim`.)

pub fn red_brass(_: &mut Dice) -> Look {
    Look { metal: WORKS_IRON.toned(1.36, 0.7), dark: WORKS_IRON, trim: WORKS_BRASS, wood: PIT_OAK, wrap: PIT_CHEQUER, blade: EDGE_DARK, accent: STEEL, glow: LAMP, ..BARE }
}
/// Nobody has cleaned it since it was new, and the lamp drips.
pub fn soot_and_tallow(d: &mut Dice) -> Look {
    let runs = Skin::new(runs_down, TALLOW, TALLOW).size(d.range(2.0, 4.0)).at(0.34).over(METAL | DARK | TRIM | WOOD);
    Look { metal: STEEL.toned(1.05, 0.3), dark: WORKS_BLACK.toned(0.85, 0.5), trim: WORKS_BRASS.stained(0x33241C, d.range(0.46, 0.58)), wood: PIT_OAK.toned(0.9, 0.6), wrap: LEATHER.toned(0.7, 0.8), blade: EDGE_RUST, accent: TALLOW, glow: LAMP, skin: [runs, Skin::none()], ..BARE }
}
/// Green down to where the water stood, and rust from there on.
pub fn out_of_the_flooded_pit(d: &mut Dice) -> Look {
    let water = Skin::new(skin::dip, DROWNED_IRON, TIDE_MARK).at(d.range(0.60, 0.76)).over(METAL | DARK | TRIM);
    Look { metal: STEEL.toned(1.1, 0.7), dark: WORKS_BLACK, trim: WORKS_BRASS.stained(0x4E9A86, d.range(0.62, 0.8)), wood: DRIFT.toned(0.72, 1.0), wrap: PROP_LINE, blade: EDGE_RUST, accent: WORKS_BRASS, glow: LAMP, skin: [water, Skin::none()], ..BARE }
}
pub fn zinc_bath(d: &mut Dice) -> Look {
    Look { metal: WORKS_IRON.toned(1.2, 0.7), dark: WORKS_BLACK, trim: ZINC_BATH.toned(d.range(0.95, 1.12), 1.0), wood: PIT_OAK, wrap: GRIP_TAPE, blade: EDGE, accent: WORKS_BRASS, glow: LAMP, ..BARE }
}
/// Rubbed with a rag until one can see who is behind one.
pub fn black_lead(d: &mut Dice) -> Look {
    Look { metal: STEEL.toned(1.15, 0.6), dark: WORKS_BLACK.toned(0.9, 0.7), trim: BLACK_LEAD.toned(d.range(1.0, 1.12), 1.0), wood: PIT_OAK, wrap: PIT_CHEQUER, blade: EDGE, accent: SCOURED_BRASS, glow: LAMP, ..BARE }
}
/// Green, lined out in gold: the engine itself.
pub fn engine_green(d: &mut Dice) -> Look {
    let green = ENGINE_GREEN.turned(d.range(-14.0, 18.0)).toned(d.range(1.0, 1.2), 1.1);
    let lined = Skin::new(skin::line, SCOURED_BRASS, SCOURED_BRASS).size(1.0).gap(0.0).at(0.25).over(TRIM);
    Look { metal: WORKS_BRASS.toned(1.05, 1.0), dark: WORKS_BLACK, trim: green, wood: PIT_OAK, wrap: PIT_CHEQUER, blade: EDGE_DARK, accent: OX_BLOOD.toned(1.1, 1.0), glow: LAMP, skin: [lined, Skin::none()], ..BARE }
}
/// Red, with black corners: the trucks behind it.
pub fn ox_blood(d: &mut Dice) -> Look {
    let red = OX_BLOOD.turned(d.range(-4.0, 1.0)).toned(d.range(1.0, 1.15), 1.0);
    let edged = Skin::new(skin::corners, WORKS_BLACK, WORKS_BLACK).size(3.0).over(TRIM);
    Look { metal: WORKS_IRON.toned(1.35, 0.7), dark: WORKS_BLACK, trim: red, wood: PIT_OAK.toned(0.95, 0.7), wrap: LEATHER.toned(0.8, 0.8), blade: EDGE_DARK, accent: SCOURED_BRASS, glow: LAMP, skin: [edged, Skin::none()], ..BARE }
}
pub fn scoured_copper(d: &mut Dice) -> Look {
    Look { metal: SILVER.toned(0.72, 0.9), dark: WORKS_BLACK, trim: COPPER.turned(d.range(-9.0, 0.0)), wood: PIT_OAK, wrap: CHEQUER, blade: EDGE, accent: SCOURED_BRASS, glow: LAMP, ..BARE }
}
/// Brass that shines, a barrel in the colour of his front door, and somebody else polishes it.
pub fn the_foremans_own(d: &mut Dice) -> Look {
    let other = *d.pick(&[ENGINE_GREEN.toned(1.15, 1.1), ENGINE_BLUE.toned(1.1, 1.0)]);
    Look { metal: other, dark: WORKS_BLACK, trim: SCOURED_BRASS.toned(d.range(0.94, 1.04), 1.0), wood: PIT_OAK.toned(1.2, 1.1), wrap: LEATHER, blade: EDGE, accent: OX_BLOOD.toned(1.25, 1.1), glow: LAMP, ..BARE }
}
/// Black, with a gold barrel, and gold let into the black, over which somebody went half blind.
pub fn gold_let_into_black(d: &mut Dice) -> Look {
    let gold = GOLD.toned(d.range(0.96, 1.06), 1.0);
    let lines = match d.below(3) {
        0 => Skin::new(edged, gold, gold).only(skin::slot(Slot::Frame) | skin::slot(Slot::Mag)),
        1 => Skin::new(lozenges, gold, gold).gap(3.0).only(skin::slot(Slot::Frame) | skin::slot(Slot::Mag)),
        _ => Skin::new(skin::corners, gold, gold).size(3.0),
    };
    Look { metal: gold, dark: WORKS_IRON.toned(1.06, 0.9), trim: WORKS_BLACK, wood: PIT_OAK.toned(1.0, 1.1), wrap: OX_BLOOD.weave(Weave::Wrap), blade: SILVER, accent: OX_BLOOD.toned(1.3, 1.2), glow: LAMP, skin: [lines.over(TRIM | DARK), Skin::none()], ..BARE }
}
/// The engine that runs once a year.
pub fn engine_blue(d: &mut Dice) -> Look {
    let blue = ENGINE_BLUE.turned(d.range(-12.0, 12.0)).toned(d.range(1.0, 1.15), 1.05);
    let lined = Skin::new(skin::line, COACH_CREAM, OX_BLOOD.toned(1.3, 1.1)).size(1.0).gap(2.0).at(0.2).over(TRIM);
    Look { metal: SCOURED_BRASS, dark: WORKS_BLACK, trim: blue, wood: PIT_OAK, wrap: LEATHER, blade: EDGE, accent: OX_BLOOD.toned(1.2, 1.0), glow: LAMP, skin: [lined, Skin::none()], ..BARE }
}
/// Cream above, brown below: how the manager travels.
pub fn first_class(d: &mut Dice) -> Look {
    let low = OX_BLOOD.turned(d.range(-9.0, -3.0)).toned(0.95, 0.85);
    let two = Skin::new(skin::dip, low, SCOURED_BRASS).at(d.range(0.5, 0.62)).over(TRIM);
    Look { metal: low.toned(1.35, 1.0), dark: low.toned(0.62, 0.8), trim: COACH_CREAM, wood: PIT_OAK.toned(1.15, 1.0), wrap: LEATHER, blade: EDGE, accent: SCOURED_BRASS.toned(0.9, 1.0), glow: LAMP, skin: [two, Skin::none()], ..BARE }
}
/// Yellow and black, for whoever is standing in front of it.
pub fn look_out_below(d: &mut Dice) -> Look {
    let bars = Skin::new(bars, WORKS_BLACK, WORKS_BLACK).size(3.0).gap(4.0).lean(if d.chance(0.5) { 1.0 } else { -1.0 }).over(TRIM).only(skin::slot(Slot::Frame) | skin::slot(Slot::Muzzle));
    Look { metal: WORKS_IRON.toned(1.3, 0.7), dark: WORKS_BLACK, trim: LOOK_OUT.turned(d.range(-8.0, 6.0)), wood: PIT_OAK, wrap: GRIP_TAPE, blade: EDGE_DARK, accent: OX_BLOOD.toned(1.3, 1.2), glow: LAMP, skin: [bars, Skin::none()], ..BARE }
}
/// Sheet by sheet, a rivet in every corner.
pub fn boiler_plate(d: &mut Dice) -> Look {
    Look { metal: WORKS_BRASS, dark: WORKS_BLACK, trim: WORKS_IRON.toned(d.range(1.15, 1.35), 0.8).weave(Weave::Plate).grain(0.6), wood: PIT_OAK, wrap: PIT_CHEQUER, blade: EDGE_DARK, accent: SCOURED_BRASS, glow: HOT_IRON, ..BARE }
}
/// It has been fired until it glows, and nobody waited.
pub fn not_yet_cold(d: &mut Dice) -> Look {
    let heat = Skin::new(skin::fade, HOT_IRON, HOT_IRON).size(6.0).at(d.range(0.68, 0.80)).over(METAL | DARK | TRIM);
    Look { metal: WORKS_IRON.toned(1.45, 0.8), dark: WORKS_BLACK.toned(0.9, 0.9), trim: WORKS_IRON.toned(1.08, 1.3), wood: PIT_OAK.toned(0.9, 0.7), wrap: GRIP_TAPE, blade: EDGE_DARK, accent: HOT_IRON, glow: HOT_IRON, skin: [heat, Skin::none()], ..BARE }
}
/// Black rock, and what everybody is down there for.
pub fn mother_lode(d: &mut Dice) -> Look {
    let seam = Skin::new(seam, GOLD, SCOURED_BRASS).size(d.range(10.0, 14.0)).over(TRIM | WOOD).only(skin::slot(Slot::Frame) | skin::slot(Slot::Stock) | skin::slot(Slot::Barrel));
    let rock = BLACK_LEAD.toned(0.95, 0.4).weave(Weave::Stone);
    Look { metal: GOLD, dark: WORKS_BLACK.toned(0.8, 0.6), trim: rock, wood: rock.toned(0.85, 1.0), wrap: LEATHER, blade: SILVER, accent: STEEL.toned(1.2, 0.8), glow: LAMP, skin: [seam, Skin::none()], ..BARE }
}
/// So that one finds it again in the dark. It comes off on the sleeves.
pub fn whitewashed(d: &mut Dice) -> Look {
    let runs = Skin::new(runs_down, PIT_LIMEWASH, PIT_LIMEWASH).size(d.range(2.0, 4.0)).at(0.4).over(METAL | WOOD);
    Look { metal: WORKS_IRON.toned(1.3, 0.7), dark: WORKS_BLACK, trim: PIT_LIMEWASH.toned(d.range(0.94, 1.0), 1.0), wood: PIT_OAK, wrap: PROP_LINE, blade: EDGE_RUST, accent: WORKS_BRASS, glow: LAMP, skin: [if d.chance(0.6) { runs } else { Skin::none() }, Skin::none()], ..BARE }
}
/// There was to have been a second.
pub fn only_the_first_coat(d: &mut Dice) -> Look {
    Look { metal: WORKS_IRON.toned(1.2, 0.7), dark: WORKS_BLACK, trim: FIRST_COAT.turned(d.range(-2.0, 10.0)), wood: PIT_OAK, wrap: GRIP_TAPE, blade: EDGE_RUST, accent: ZINC_BATH, glow: LAMP, ..BARE }
}
/// White enamel with a blue rim. Everybody has one, and everybody's is chipped.
pub fn canteen_mug(_: &mut Dice) -> Look {
    let rim = Skin::new(skin::piping, ENGINE_BLUE, ENGINE_BLUE).over(TRIM);
    Look { metal: ENGINE_BLUE.toned(1.05, 1.0), dark: WORKS_BLACK, trim: CANTEEN_WHITE, wood: PIT_OAK, wrap: PIT_CHEQUER, blade: EDGE, accent: STEEL.toned(1.1, 0.8), glow: LAMP, bare: WORKS_BLACK, skin: [rim, Skin::none()], ..BARE }
}
/// What everybody owes, in chalk.
pub fn chalked_up(d: &mut Dice) -> Look {
    let sums = if d.chance(0.6) { Skin::new(owed, PIT_LIMEWASH, PIT_LIMEWASH) } else { Skin::new(skin::script, PIT_LIMEWASH, PIT_LIMEWASH).rows(SUMS).size(2.0).gap(2.0) }.over(TRIM | DARK);
    Look { metal: STEEL.toned(d.range(1.0, 1.15), 0.7), dark: WORKS_BLACK, trim: SUMS_BOARD, wood: PIT_OAK, wrap: LEATHER, blade: EDGE, accent: PIT_LIMEWASH, glow: LAMP, skin: [sums, Skin::none()], ..BARE }
}
/// Red, with one white band. It means stop.
pub fn signal_at_danger(d: &mut Dice) -> Look {
    let arm = Skin::new(band, CANTEEN_WHITE, WORKS_BLACK).size(8.0).at(d.range(0.30, 0.42)).over(TRIM | METAL | DARK);
    Look { metal: WORKS_IRON.toned(1.35, 0.7), dark: WORKS_BLACK, trim: DANGER_RED.turned(d.range(-3.0, 5.0)), wood: PIT_OAK, wrap: GRIP_TAPE, blade: EDGE, accent: CANTEEN_WHITE, glow: RED_EYE, skin: [arm, Skin::none()], ..BARE }
}
/// When the lamp burns blue, one puts it down and walks. This does it all the time.
pub fn burning_blue(d: &mut Dice) -> Look {
    let fire = Skin::new(skin::flames, DAMP_FLAME.toned(0.8, 1.0), DAMP_FLAME.toned(1.25, 0.9)).at(d.range(0.4, 0.62)).over(METAL | DARK | TRIM);
    Look { metal: STEEL.toned(1.1, 0.5), dark: WORKS_BLACK, trim: BLACK_LEAD.toned(0.98, 1.4), wood: PIT_OAK.toned(0.9, 0.5), wrap: GRIP_TAPE, blade: FOLDED, accent: DAMP_FLAME, glow: DAMP_FLAME, skin: [fire, Skin::none()], ..BARE }
}
/// Black, with yellow all down its back. It lives in the grate and takes no harm.
pub fn salamander(d: &mut Dice) -> Look {
    let yellow = SALAMANDER_SPOT.turned(d.range(-6.0, 8.0));
    let spots = Skin::new(saddles, yellow, yellow).over(TRIM | METAL | WOOD | DARK);
    Look { metal: STEEL.toned(0.9, 0.5), dark: WORKS_IRON.toned(1.06, 0.7), trim: WORKS_BLACK.sheen(0.45), wood: WORKS_BLACK.toned(1.1, 0.8), wrap: LEATHER.toned(0.75, 0.9), blade: EDGE, accent: yellow, glow: HOT_IRON, skin: [spots, Skin::none()], ..BARE }
}
/// The whole village walks behind it, and the band in front.
pub fn gala_day(d: &mut Dice) -> Look {
    let gold = GOLD.toned(d.range(0.98, 1.08), 1.0);
    let hem = Skin::new(fringe, gold, gold).over(TRIM | WOOD);
    Look { metal: gold, dark: WORKS_BLACK, trim: GALA_SILK.turned(d.range(-8.0, 6.0)).toned(1.1, 1.0), wood: PIT_OAK.toned(1.1, 1.1), wrap: GALA_SILK.toned(0.8, 0.9).weave(Weave::Wrap), blade: SILVER, accent: COACH_CREAM, glow: LAMP, skin: [hem, Skin::none()], ..BARE }
}
/// Copper as it comes out of the hill, and copper as it leaves the works.
pub fn malachite(d: &mut Dice) -> Look {
    let waves = Skin::new(layers, WORKS_MALACHITE, WORKS_MALACHITE).over(TRIM);
    Look { metal: COPPER.toned(1.05, 1.0), dark: WORKS_BLACK, trim: WORKS_MALACHITE.turned(d.range(-10.0, 8.0)).toned(d.range(1.0, 1.15), 1.0), wood: PIT_OAK, wrap: LEATHER, blade: SILVER, accent: SCOURED_BRASS, glow: LAMP, skin: [waves, Skin::none()], ..BARE }
}
