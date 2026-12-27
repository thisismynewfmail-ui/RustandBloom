//! Wrackham & Gannet: for decks, in weather. What it paints with.
//!
//! There is no picture of one of theirs. What there is, is a harbour: bronze that has gone the green of the water, brass that
//! has not, tar, twine, boards that have been washed up, and red lead on whatever goes below the line. Everything is painted
//! as a boat is, flat and in few colours, and by somebody who will have to do it again in spring.

use super::*;
use crate::paint::Facing;

mats! {
    /// brass that has been to sea: ochre, brown at the foot, and green where the salt got at it
    SEA_BRASS "sea brass" [0x5C3A22, 0x73491F, 0x8A5E22, 0x9F742C, 0xB18A3E, 0xC2A258], fall(0.6), grain(0.8), clump(2.2), belly(1.2), sheen(0.55);
    /// the same, where somebody is made to polish it
    SEA_GILT "ship's brass" [0x7E4820, 0x9A6124, 0xB47C2C, 0xCA983C, 0xDDB45C, 0xEECF84], fall(0.7), grain(0.6), belly(1.1), edge(0.5), sheen(0.75);
    /// bronze that has given in
    SEA_GREEN "gone green" [0x1E4849, 0x295B59, 0x376F69, 0x4A847A, 0x629A8C, 0x7FB0A0], fall(0.55), grain(0.9), clump(2.0), belly(1.2), fleck((0x4C7E80, 0.18)), sheen(0.35);
    TARRED "tarred iron" [0x1D1712, 0x28201A, 0x342A21, 0x41352A, 0x4F4233, 0x5E4F3E], fall(0.5), grain(0.9), fleck((0x3E2A1C, 0.16));
    /// tar that is still wet: black, and blue where the sky is in it
    WET_TAR "wet tar" [0x131519, 0x1B1E24, 0x242930, 0x2F353D, 0x3B434C, 0x4A535D], fall(0.55), grain(0.6), belly(1.3), sheen(0.55);
    GANNET "white lead" [0x858E94, 0x99A1A4, 0xAEB3B2, 0xC2C5C0, 0xD6D6CC, 0xE9E6DA], fall(0.5), grain(0.6), clump(2.2), belly(1.1), sheen(0.25);
    /// the head of the bird it is called after
    GANNET_HEAD "gannet's head" [0x966633, 0xA9793C, 0xBB8D48, 0xCAA15A, 0xD8B673, 0xE4CA92], fall(0.4), grain(0.5), sheen(0.2);
    DEEP "bronze from deep water" [0x102127, 0x172D34, 0x1E3A40, 0x27484D, 0x33575A, 0x426869], fall(0.55), grain(0.8), clump(2.0), belly(1.3), fleck((0x2E4A44, 0.16)), sheen(0.45);
    /// silver, and split along the grain
    SEA_DRIFT "silver driftwood" [0x5A5650, 0x6A665E, 0x7B766C, 0x8C877B, 0x9D988B, 0xAFAA9C], fall(0.4), grain(0.7), weave(Weave::Grain), sheen(0.05);
    TEAK "scrubbed teak" [0x5E4026, 0x704E2C, 0x825D34, 0x946E3E, 0xA6804C, 0xB7925E], weave(Weave::Grain), sheen(0.15);
    MAHOGANY "ship's mahogany" [0x2E110D, 0x411A12, 0x552418, 0x69301F, 0x7D3E28, 0x904E34], weave(Weave::Grain), fall(0.5), sheen(0.15);
    SEA_NAVY "navy wool" [0x111A33, 0x1A2643, 0x243253, 0x304064, 0x3E5076, 0x4F6289], fall(0.45), grain(0.6), sheen(0.05);
    SEA_WOOL "undyed wool" [0x958D7C, 0xA59D8A, 0xB5AE99, 0xC5BFAA, 0xD5CFBC, 0xE4DFCF], fall(0.4), grain(0.6), sheen(0.05);
    SAILCLOTH "sailcloth" [0x9C8C6A, 0xAC9C79, 0xBCAD89, 0xCBBE9A, 0xDACFAF, 0xE9E0C4], fall(0.35), grain(0.6), clump(2.0), sheen(0.08);
    FLAG_RED "flag red" [0x5E1719, 0x761B1A, 0x8E1F1B, 0xA62A20, 0xBA3D2B, 0xCC543C], fall(0.45), grain(0.5), sheen(0.2);
    FLAG_BLUE "flag blue" [0x17336C, 0x1E4080, 0x274E94, 0x345EA6, 0x4770B6, 0x5F86C6], fall(0.45), grain(0.5), sheen(0.2);
    FLAG_YELLOW "flag yellow" [0x9E6A1A, 0xB27D18, 0xC5911C, 0xD6A52C, 0xE4BA4A, 0xEFCF70], fall(0.4), grain(0.5), sheen(0.2);
    /// what keeps the worm out
    BOTTOM_RED "red lead" [0x6E2519, 0x84301D, 0x9A3D24, 0xAE4C2E, 0xC05F3D, 0xD07552], fall(0.45), grain(0.6), sheen(0.2);
    WHALE_IVORY "whale ivory" [0x9C8A62, 0xAE9D76, 0xC0B08A, 0xD1C39F, 0xE0D5B7, 0xEFE7D0], fall(0.4), grain(0.6), clump(2.2), belly(1.2), sheen(0.35);
    /// what a whale has instead of teeth: horn, in long thin leaves
    BALEEN "baleen" [0x1C1613, 0x271F1B, 0x322925, 0x3F352F, 0x4D423A, 0x5C5047], fall(0.4), weave(Weave::Grain), sheen(0.3);
    PETREL "storm petrel" [0x1B1A1F, 0x25242A, 0x302F36, 0x3C3B43, 0x4A4851, 0x595760], fall(0.45), grain(0.7), clump(2.0), sheen(0.12);
    SEA_CORAL "coral" [0x96383A, 0xAC4842, 0xC2594C, 0xD46D5A, 0xE0866F, 0xEAA289], fall(0.45), grain(0.8), clump(1.4), fleck((0xD8705E, 0.12)), sheen(0.2);
    SEA_SAND "wet sand" [0x927A55, 0xA38B63, 0xB49C72, 0xC5AE83, 0xD5C098, 0xE3D2AF], fall(0.35), grain(0.8), sheen(0.12);
    KELP "kelp" [0x2C2E14, 0x3A3D18, 0x494C1C, 0x5A5D22, 0x6E702C, 0x84843C], fall(0.55), grain(0.8), clump(2.4), belly(1.2), fleck((0x5E5220, 0.16)), sheen(0.45);
    KELP_BLADDER "kelp bladder" [0x824C20, 0x986022, 0xAE7626, 0xC28C30, 0xD3A344, 0xE1B962], fall(0.5), grain(0.5), sheen(0.55);
    HERRING "herring silver" [0x74858F, 0x85969F, 0x97A7AF, 0xAAB8BE, 0xBDC9CD, 0xD1DADB], fall(0.4), grain(0.4), belly(1.0), weave(Weave::Scale), sheen(0.55);
    /// and its back, that a gull is meant to take for water
    MACKEREL "herring blue" [0x0F2C3C, 0x173B4C, 0x204A5D, 0x2B5A6D, 0x3A6C7E, 0x4D7F90], fall(0.45), grain(0.4), weave(Weave::Scale), sheen(0.55);
    GHOST "not quite there" [0x60786C, 0x728A7C, 0x859D8E, 0x99B0A0, 0xAEC3B3, 0xC4D6C7], fall(0.35), grain(0.6), clump(2.4), belly(1.3), sheen(0.2);
    GHOST_WOOD "wood of a ship nobody met" [0x27332F, 0x33413C, 0x404F49, 0x4E5F57, 0x5E7067, 0x708379], fall(0.4), weave(Weave::Grain), sheen(0.08);
    GHOST_LIGHT "marsh light" [0x2AA07E, 0x40B58E, 0x5CC9A0, 0x80DBB4, 0xA8EBCB, 0xD0F8E2], fall(0.2), grain(0.4), glow(0.7);
    /// what swims down there has its own
    ANGLER "angler's lamp" [0x1C98A6, 0x30ADB5, 0x4CC2C5, 0x74D5D3, 0xA2E6E0, 0xD0F5EE], fall(0.2), grain(0.4), glow(0.8);
    STAVES "barrel staves" [0x4E2D18, 0x62391B, 0x764720, 0x8A5628, 0x9D6732, 0xB07A42], fall(0.45), weave(Weave::Grain), sheen(0.15);
    HOOPS "hoop iron" [0x1C2024, 0x272C31, 0x33393F, 0x40474E, 0x4F575E, 0x60686F], fall(0.5), grain(0.7), sheen(0.45);
    AGROUND "iron on the rocks" [0x4C281C, 0x5F3320, 0x734026, 0x874E2D, 0x9A5F38, 0xAC7247], fall(0.45), grain(0.9), clump(2.0), fleck((0x7A4A34, 0.18)), sheen(0.05);
    BARNACLE "barnacle" [0x8C8678, 0x9D9788, 0xAEA899, 0xBFB9AA, 0xCFCABC, 0xDFDBCF], fall(0.3), grain(0.6), sheen(0.08);
    OILSKIN "oilskin" [0x91601A, 0xA57218, 0xB9861A, 0xCB9A26, 0xDBAF40, 0xE8C462], fall(0.5), grain(0.5), clump(2.4), belly(1.4), sheen(0.45);
    SHEATHING "copper sheathing" [0x6E3020, 0x853F28, 0x9C5032, 0xB2633E, 0xC57850, 0xD69068], fall(0.45), grain(0.6), weave(Weave::Plate), sheen(0.6);
    SHEATH_GREEN "copper below the line" [0x2C6658, 0x3B7767, 0x4C8876, 0x609A86, 0x78AC98, 0x94BEAC], fall(0.35), grain(0.7), weave(Weave::Plate), sheen(0.25);
    LOBSTER "lobster" [0x111E3E, 0x192B50, 0x233962, 0x2F4974, 0x3E5B86, 0x517098], fall(0.55), grain(0.7), clump(2.0), belly(1.3), fleck((0x2A3A6A, 0.16)), sheen(0.5);
    BOILED "lobster, boiled" [0x7C1A14, 0x942414, 0xAC3116, 0xC0421D, 0xD1562C, 0xDF6E42], fall(0.55), grain(0.7), clump(2.0), belly(1.3), fleck((0xC8501E, 0.16)), sheen(0.5);
    SEA_GLASS "bottle glass" [0x1A5A44, 0x256E54, 0x338264, 0x479775, 0x62AC88, 0x84C2A0], fall(0.7), grain(0.4), weave(Weave::Glass), sheen(0.7);
    CORKWOOD "cork" [0x7E5834, 0x90683E, 0xA2784A, 0xB38958, 0xC39A69, 0xD1AC7E], fall(0.35), grain(0.9), clump(1.4), fleck((0x8E5E3C, 0.14)), sheen(0.05);
    SEALING_WAX "sealing wax" [0x560E14, 0x6D1218, 0x85181D, 0x9B2224, 0xAF3130, 0xC04440], fall(0.4), grain(0.4), sheen(0.5);
    PIECES "pieces of eight" [0x865014, 0xA06A1C, 0xBA8528, 0xD1A03A, 0xE4BB5C, 0xF3D68A], fall(0.5), grain(0.5), edge(0.5), sheen(0.75);
    /// new rope
    MANILA "manila" [0x948262, 0xA08D6B, 0xAB9973, 0xB7A47E, 0xC2B08C, 0xCDBC99], fall(0.4), grain(0.5), weave(Weave::Ribs), sheen(0.05);
    TARRED_CORD "tarred cord" [0x30251C, 0x3A2F24, 0x45382C, 0x504234, 0x5B4C3B, 0x665742], fall(0.4), grain(0.5), weave(Weave::Ribs), sheen(0.05);
    /// the skin of whatever took the bait
    DOGFISH "dogfish skin" [0x424C54, 0x4C565E, 0x566169, 0x606C74, 0x6B777E, 0x768388], fall(0.4), grain(0.7), clump(1.4), fleck((0x6A6660, 0.12)), sheen(0.12);
    SEA_EDGE "edge, in salt air" [0x4A4644, 0x5C5855, 0x6F6B67, 0x837E79, 0x98938D, 0xAEA9A1], fall(0.6), grain(0.7), clump(2.6), belly(1.6), fleck((0x7E6452, 0.10)), sheen(0.45);
}

// ------------------------------------------------------------- drawings of their own

/// On a bar that is set on its corner a flank is two faces. For whatever is drawn on it they are one, twice as high.
fn flank(q: &Spot) -> Spot {
    match q.way {
        Facing::Upper if q.t == q.h - 1 - q.v => Spot { h: q.h * 2, way: Facing::Side, ..*q },
        Facing::Lower if q.t == -1 - q.v => Spot { v: q.v + q.h, h: q.h * 2, way: Facing::Side, ..*q },
        _ => *q,
    }
}
/// The flank of a lock has something let into it already, and one drawing on another is none. And nobody draws on the edge of a
/// board.
fn taken(q: &Spot) -> bool {
    q.slot == Slot::Frame && q.w < 12 || q.slot == Slot::Stock && q.h < 4
}
/// Flags in a row, six squares each and one between them, over something white. Two skins of it make the whole hoist: the first
/// (`size` 0) has blue and red, the other yellow and blue. They must be `at` the same place.
fn hoist(k: &Skin, q: &Spot) -> Ink {
    let s = q.s + (k.at * 35.0) as i32;
    let (n, x) = (s.div_euclid(7).rem_euclid(5), s.rem_euclid(7));
    if x == 6 || taken(q) {
        return skin::LEAVE;
    }
    let f = flank(q);
    let (y, h) = if matches!(q.way, Facing::Top | Facing::Under) { (0, 1) } else { (f.v, f.h) };
    let (low, ahead) = (y * 2 >= h, x > 2);
    let hub = (1..5).contains(&x) && (h < 3 || y * 4 >= h && y * 4 < h * 3);
    let (first, second) = match n {
        // blue, and a white square in it
        0 => (if hub { 0 } else { 1 }, 0),
        // white and red
        1 => (if ahead { 2 } else { 0 }, 0),
        // yellow and blue
        2 => (0, if ahead { 2 } else { 1 }),
        // red over yellow, on the slant
        3 => if (y * 6) / h.max(1) < 6 - x { (2, 0) } else { (0, 1) },
        // blue and white in quarters
        _ => (if h > 1 && low ^ ahead { 1 } else { 0 }, 0),
    };
    Ink(if k.size < 0.5 { first } else { second }, 0)
}


/// Rings go round. What looks forward or back has none, and the two halves of a crossbow look forward.
fn ringed(k: &Skin, q: &Spot) -> Ink {
    if q.way == Facing::End { skin::LEAVE } else { skin::stripes(k, q) }
}
/// The same, but none across whatever has been let into the lock.
fn hooped(k: &Skin, q: &Spot) -> Ink {
    if taken(q) { skin::LEAVE } else { ringed(k, q) }
}
fn settled(k: &Skin, q: &Spot) -> Ink {
    if taken(q) || q.way == Facing::End { skin::LEAVE } else { skin::strewn(k, q) }
}
/// One band, `size` squares wide, that begins `at` of the way along.
fn girdle(k: &Skin, q: &Spot) -> Ink {
    let x = q.along - k.at;
    if !(0.0..k.size * 0.022).contains(&x) { skin::LEAVE } else { skin::ONE }
}
/// Weed that stands up from the foot of every face, two squares to a stalk, and sways.
fn weed(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::Top | Facing::Under | Facing::End) || flank(q).h < 3 || taken(q) {
        return skin::LEAVE;
    }
    let q = &flank(q);
    let up = q.h - 1 - q.v;
    let s = q.s + [0, 1, 1, 0][(up & 3) as usize];
    let wide = (k.size + k.gap) as i32;
    let (n, x) = (s.div_euclid(wide), s.rem_euclid(wide));
    let long = 1 + (q.luck(n, 5) * q.h as f32) as i32;
    if x >= k.size as i32 || up >= long { skin::LEAVE } else if up == long - 1 && long > 2 { skin::TWO } else { skin::ONE }
}
/// How deep she sits. Everything below `at` squares over the bore is the first colour, with a line of the second where it stops,
/// so that it runs straight from the breech to the mouth, whatever has been put on top or hangs underneath. With `size` the water
/// was not quite still.
fn laden(k: &Skin, q: &Spot) -> Ink {
    let wave = if k.size < 1.0 { 0 } else { [0, 0, 1, 1, 1, 0][(q.s.rem_euclid(12) / 2) as usize] };
    let line = k.at as i32 + wave;
    if q.t < line { skin::ONE } else if q.t == line { skin::TWO } else { skin::LEAVE }
}
/// A back of another colour: all of the top, and the uppermost part of whatever hangs down from it.
fn backed(_: &Skin, q: &Spot) -> Ink {
    let deep = match q.way { Facing::Top => q.h, Facing::Upper => (q.h + 1) / 2, Facing::Side => q.h * 2 / 5, _ => 0 };
    if q.v < deep - 1 || q.way == Facing::Top { skin::ONE } else if q.v == deep - 1 { if q.s & 1 == 0 || q.h < 4 { skin::ONE } else { skin::TWO } } else { skin::LEAVE }
}
/// Braid: round the corners of what has corners, and across both ends of what is only long.
fn laced(k: &Skin, q: &Spot) -> Ink {
    let q = &flank(q);
    if taken(q) { skin::LEAVE } else if q.h >= 4 && q.w > 8 { skin::corners(k, q) } else { skin::one(q.w > 6 && q.h > 1 && !matches!(q.way, Facing::End) && (q.u == 1 || q.u == q.w - 2)) }
}
/// One row of a drawing, and which one depends on how high the face is: the first that goes on it with a square to spare above and
/// below, tallest first. (There is more that is three squares high on one of these guns than there is that is six.)
fn tallest(k: &Skin, q: &Spot, sizes: &[&'static [&'static str]]) -> Ink {
    let q = &flank(q);
    if taken(q) {
        return skin::LEAVE;
    }
    sizes.iter().find(|r| q.h > r.len() as i32 + matches!(r.len(), 2 | 3) as i32).map_or(skin::LEAVE, |r| skin::frieze(&Skin { rows: r, ..*k }, q))
}
fn sea(k: &Skin, q: &Spot) -> Ink {
    tallest(k, q, &[WAVES, RIPPLES, DASHES])
}
fn shoal(k: &Skin, q: &Spot) -> Ink {
    tallest(k, q, &[FISH, SPRATS, DASHES])
}
fn chained(k: &Skin, q: &Spot) -> Ink {
    tallest(k, q, &[CHAIN, LAID, DASHES])
}
fn gunports(k: &Skin, q: &Spot) -> Ink {
    tallest(k, q, &[PORTS, SCUTTLES, &["22...."]])
}
fn gulls(k: &Skin, q: &Spot) -> Ink {
    tallest(k, q, &[GULLS, &["1..."]])
}
fn hove_taut(k: &Skin, q: &Spot) -> Ink {
    tallest(k, q, &[LAID, DASHES])
}
fn points(k: &Skin, q: &Spot) -> Ink {
    tallest(k, q, &[POINTS, &[".1.", "121"], &["12...."]])
}
fn arms(k: &Skin, q: &Spot) -> Ink {
    // (it needs room, or all one sees of it are spots)
    if taken(q) || q.w < 12 || flank(q).h < 4 { skin::LEAVE } else { skin::serpent(k, &flank(q)) }
}
fn strake(k: &Skin, q: &Spot) -> Ink {
    if taken(q) { skin::LEAVE } else { skin::line(k, &flank(q)) }
}
/// Green where the salt water stands: along the foot of everything, three squares here and three there.
fn crusted(k: &Skin, q: &Spot) -> Ink {
    let foot = matches!(q.way, Facing::Side | Facing::Lower | Facing::End) && q.v == q.h - 1 && q.h > 1;
    skin::one(foot && q.luck(q.s.div_euclid(3), q.t) < k.at)
}
/// (it has them along its side, in one row)
fn lamps(k: &Skin, q: &Spot) -> Ink {
    tallest(k, q, &[&["1.", "..", ".1"], &["1..."]])
}
/// (where there is no room for a drawing they cut two rings and called it a day)
fn etched(k: &Skin, q: &Spot) -> Ink {
    if flank(q).h > 3 && !matches!(q.way, Facing::Top | Facing::Under) { tallest(k, q, &[SCRIMSHAW, WAVES]) } else { skin::one(!taken(q) && q.way != Facing::End && matches!(q.s.rem_euclid(8), 0 | 2)) }
}
/// There is a light on below, and it shows between the planks: along the middle of whatever is a side or a top, and a
/// square lower down where the next plank begins.
fn seams(k: &Skin, q: &Spot) -> Ink {
    let f = flank(q);
    if matches!(q.way, Facing::Under | Facing::End | Facing::Lower) && f.way != Facing::Side || f.w < 4 {
        return skin::LEAVE;
    }
    let x = (q.s + (k.at * 12.0) as i32).rem_euclid(12);
    let step = (x > 5 && f.h > 3) as i32;
    skin::one(x != 5 && x != 11 && (step == 1 || x < 5) && f.v == f.h / 2 + step)
}
fn paid_out(k: &Skin, q: &Spot) -> Ink {
    tallest(k, q, &[COIN, SMALL_CHANGE, &["31.."]])
}

// ------------------------------------------------------------- drawn in letters

const WAVES: &[&str] = &[
    "..11..",
    ".1..1.",
    "11...1",
];
const FISH: &[&str] = &[
    "1..11.",
    "111121",
    "1..11.",
];
/// a line that has been hauled taut
const LAID: &[&str] = &["31-", "-31"];
const CHAIN: &[&str] = &[
    "111.",
    "1.13",
    "111.",
];
const GULLS: &[&str] = &["11.11", "..1.."];
/// A band as on a ship of the line, and her ports.
const PORTS: &[&str] = &[
    "1111",
    "1221",
    "1111",
];
const POINTS: &[&str] = &[
    "..1..",
    "11211",
    "..1..",
];
const LIMPETS: &[&str] = &[
    ".3..",
    "3-3.",
    ".1..",
    "...3",
    ".33.",
    ".1-1",
];
const COIN: &[&str] = &[
    ".33.",
    "3113",
    "1131",
    ".11.",
];
const SMALL_CHANGE: &[&str] = &["31", "11"];
const RIPPLES: &[&str] = &[".11.", "1..1"];
const SPRATS: &[&str] = &["1.11", ".11."];
const SCUTTLES: &[&str] = &["1121", "1111"];
/// (a stitch here and there, for the thin barrels that come in bundles: any more, and all four of them are a chequerboard)
const DASHES: &[&str] = &["11...."];
/// Done with a sail needle and lamp black, on the way home.
const SCRIMSHAW: &[&str] = &[
    "1.1......",
    ".1..1111.",
    ".11111-11",
    "..11111..",
];

const ANCHOR: &[&str] = &[
    "...f...",
    "..f#f..",
    "...e...",
    ".eeeee.",
    "...e...",
    "d..e..d",
    "dd.d.dd",
    ".ddddd.",
];
const FLUKE: &[&str] = &[
    "ee.....ee",
    "eeee.eeee",
    ".deeeeed.",
    "...ddd...",
    "...ddd...",
    "....d....",
];
const COD: &[&str] = &[
    "e...eee..",
    "ee.eeeee.",
    ".eeeee#ee",
    "dd.ddddd.",
    "d...ddd..",
];
const ROSE_OF_WINDS: &[&str] = &[
    "...f...",
    "...e...",
    "..ded..",
    "feexeef",
    "..ded..",
    "...e...",
    "...d...",
];
const GULL: &[&str] = &[
    "ee.....ee",
    ".eee.eee.",
    "...eee...",
    "....d....",
];
/// Nobody knows any more whose it was. It has two oars, so it was not anybody rich.
const BOSUN: &[&str] = &[
    "..eee..",
    ".eeeee.",
    ".e#e#e.",
    ".eeeee.",
    "..e#e..",
    "dd...dd",
    "..ddd..",
    "dd...dd",
];
const SWALLOW: &[&str] = &[
    "...ee...",
    "....ee..",
    "d...eee.",
    ".ddeee#e",
    "d....ee.",
];
const LAMP_ROOM: &[&str] = &[
    "..f..",
    ".fEf.",
    "..e..",
    ".eee.",
    ".sss.",
    ".eee.",
    ".sss.",
    "eeeee",
];
const SHELL: &[&str] = &[
    ".e.e.e.",
    "eededee",
    "eededee",
    ".edede.",
    "..eee..",
    ".ddddd.",
];

pub const COAT: Coat = Coat {
    book: &[
        Page { name: "ship of the line", weight: 1.3, least: 1, skin: |l, _| Skin::new(gunports, l.trim, l.dark).gap(0.0).over(METAL) },
        Page { name: "running sea", weight: 1.2, least: 1, skin: |l, _| Skin::new(sea, l.trim, l.trim).gap(0.0).over(METAL | WOOD) },
        Page { name: "laid rope", weight: 1.3, least: 0, skin: |l, _| Skin::new(hove_taut, l.trim, l.trim).gap(0.0).over(METAL) },
        Page { name: "a shoal", weight: 1.0, least: 1, skin: |l, _| Skin::new(shoal, l.trim, l.dark).gap(2.0).over(METAL | WOOD) },
        Page { name: "anchor chain", weight: 1.0, least: 1, skin: |l, _| Skin::new(chained, l.trim, l.trim).gap(0.0).over(METAL) },
        Page { name: "gulls", weight: 0.8, least: 0, skin: |l, _| Skin::new(gulls, l.trim, l.trim).gap(2.0).over(METAL | WOOD) },
        Page { name: "points of the compass", weight: 0.9, least: 2, skin: |l, _| Skin::new(points, l.trim, l.accent).gap(1.0).over(METAL | WOOD) },
        Page { name: "one for each whale", weight: 1.1, least: 0, skin: |l, d| Skin::new(ringed, l.trim, l.trim).size(1.0).gap(*d.pick(&[4.0, 6.0])).over(METAL | DARK).only(skin::slot(Slot::Barrel) | skin::slot(Slot::Muzzle)) },
        Page { name: "below the line", weight: 1.0, least: 0, skin: |l, d| Skin::new(laden, l.dark, l.trim).size(0.0).at(*d.pick(&[-1.0, 0.0])).over(METAL) },
        Page { name: "corners", weight: 1.0, least: 1, skin: |l, d| Skin::new(laced, l.trim, l.trim).size(d.range(2.0, 4.0)).over(METAL | WOOD) },
        Page { name: "strake", weight: 1.2, least: 0, skin: |l, d| Skin::new(strake, l.trim, l.accent).size(1.0).gap(*d.pick(&[0.0, 0.0, 2.0])).at(d.range(0.2, 0.5)).over(METAL) },
        Page { name: "something with arms", weight: 0.6, least: 3, skin: |l, _| Skin::new(arms, l.trim, l.trim).size(2.0).gap(11.0).lean(1.0).over(METAL) },
    ],
    marks: &[
        Stamp::drawn(ANCHOR).weight(1.5), Stamp::drawn(FLUKE).weight(1.2), Stamp::drawn(COD), Stamp::drawn(ROSE_OF_WINDS).least(1), Stamp::drawn(GULL), Stamp::drawn(BOSUN).weight(0.8),
        Stamp::drawn(SWALLOW).least(1), Stamp::drawn(LAMP_ROOM).weight(0.8).least(1), Stamp::drawn(SHELL).weight(0.8),
        // (how deep it lay, in fathoms, for those that were fetched up again)
        Stamp::number(2, 'e').weight(1.4), Stamp::words("SOS", 'e').weight(0.8), Stamp::words("WG", 'e').weight(1.2), Stamp::words("DRY", 'e').weight(0.5),
    ],
    laid: [8, 20, 44, 70, 90, 0],
    marked: [15, 40, 50, 60, 70, 0],
};

// ------------------------------------------------------------- finishes

/// How they leave the shop after a month on a hook by the harbour.
pub fn salt_worn(d: &mut Dice) -> Look {
    Look { metal: SEA_GREEN.turned(d.range(-5.0, 6.0)), dark: TARRED, trim: SEA_BRASS, wood: SEA_DRIFT, wrap: MANILA, blade: SEA_EDGE.stained(0x4A847A, 0.30), accent: BARNACLE, glow: LAMP, ..BARE }
}
pub fn harbour_brass(d: &mut Dice) -> Look {
    let green = SEA_GREEN.toned(1.05, 1.1);
    let crust = Skin::new(crusted, green, green).at(d.range(0.3, 0.6)).over(METAL);
    Look { metal: SEA_BRASS.toned(d.range(1.0, 1.1), 1.0), dark: TARRED, trim: green, wood: MAHOGANY.toned(d.range(0.9, 1.1), 0.9), wrap: MANILA, blade: SEA_BRASS.toned(1.0, 0.7).weave(Weave::Plain).clump(2.4), accent: SAILCLOTH, glow: LAMP, skin: [crust, Skin::none()], ..BARE }
}
/// Black all over, and bound in new string wherever it had come apart.
pub fn tar_and_twine(d: &mut Dice) -> Look {
    let twine = MANILA.toned(d.range(1.0, 1.1), 0.95);
    let turns = Skin::new(ringed, twine, twine).size(2.0).gap(*d.pick(&[7.0, 9.0])).over(METAL).only(skin::slot(Slot::Barrel));
    Look { metal: TARRED.toned(1.3, 1.0), dark: WET_TAR.toned(0.78, 1.0), trim: twine, wood: TEAK.toned(d.range(0.84, 0.94), 0.9), wrap: twine, blade: WET_TAR.toned(1.35, 0.6).clump(2.4), accent: BOTTOM_RED, glow: LAMP, skin: [turns, Skin::none()], ..BARE }
}
/// White, black at the tips, and the head the colour of straw.
pub fn gannet_white(d: &mut Dice) -> Look {
    let tips = Skin::new(skin::fade, WET_TAR, WET_TAR).size(2.0).at(d.range(0.80, 0.88)).over(METAL | TRIM | BLADE);
    Look { metal: GANNET, dark: WET_TAR, trim: GANNET_HEAD, wood: TEAK.toned(0.9, 1.0), wrap: SAILCLOTH.weave(Weave::Ribs), blade: SILVER, accent: FLAG_BLUE.toned(1.25, 0.7), glow: LAMP, skin: [tips, Skin::none()], ..BARE }
}
/// Blue, with lace on it, and somebody else to polish the buttons.
pub fn the_captains_own(d: &mut Dice) -> Look {
    let lace = Skin::new(laced, SEA_GILT, SEA_GILT).size(3.0).over(METAL);
    Look { metal: SEA_NAVY.toned(d.range(0.92, 1.06), 1.1).sheen(0.45).belly(1.3), dark: WET_TAR.toned(0.8, 0.5), trim: SEA_GILT, wood: MAHOGANY.toned(d.range(1.0, 1.15), 1.1), wrap: SAILCLOTH.weave(Weave::Ribs), blade: SILVER, accent: GANNET, glow: LAMP, skin: [lace, Skin::none()], ..BARE }
}
/// There is no light down there but what one brings.
pub fn from_deep_water(d: &mut Dice) -> Look {
    let lamps = Skin::new(lamps, ANGLER, ANGLER).gap(*d.pick(&[2.0, 3.0])).over(METAL);
    Look { metal: DEEP.turned(d.range(-8.0, 10.0)).toned(1.12, 1.1), dark: WET_TAR.toned(0.7, 1.0), trim: SEA_GREEN.toned(1.15, 0.8), wood: SEA_DRIFT.toned(0.66, 1.3), wrap: DOGFISH.toned(0.9, 1.2), blade: FOLDED, accent: ANGLER, glow: ANGLER, skin: [lamps, Skin::none()], ..BARE }
}

// ---- more of them

/// Black above, red below, and a white line where the water is supposed to stop.
pub fn waterline(d: &mut Dice) -> Look {
    let below = Skin::new(laden, BOTTOM_RED, GANNET).size(0.0).at(*d.pick(&[-1.0, 0.0, 0.0])).over(METAL);
    Look { metal: WET_TAR.toned(1.35, 0.8), dark: WET_TAR.toned(0.72, 0.8), trim: HOOPS.toned(0.62, 0.8).stained(0x9AA0A4, 0.42), wood: TEAK, wrap: TARRED_CORD, blade: HOOPS.toned(1.7, 0.8).clump(2.4), accent: BOTTOM_RED, glow: LAMP, skin: [below, Skin::none()], ..BARE }
}
/// His mother knitted it, and every village has another row.
pub fn fishermans_jersey(d: &mut Dice) -> Look {
    let rows = Skin::new(hooped, SEA_WOOL, SEA_WOOL).size(1.0).gap(*d.pick(&[2.0, 3.0])).over(METAL);
    Look { metal: SEA_NAVY.toned(d.range(0.95, 1.1), 1.0).weave(Weave::Plain), dark: SEA_NAVY.toned(0.5, 0.7), trim: SEA_WOOL, wood: SEA_DRIFT, wrap: SEA_WOOL.toned(0.85, 0.9).weave(Weave::Ribs), blade: HERRING.toned(0.84, 0.8).weave(Weave::Plain).clump(2.4), accent: FLAG_RED, glow: LAMP, skin: [rows, Skin::none()], ..BARE }
}
/// White, with red rings, so that nobody can say they had not seen it.
pub fn lighthouse(d: &mut Dice) -> Look {
    let rings = Skin::new(ringed, FLAG_RED, FLAG_RED).size(5.0).gap(5.0).at(d.f()).over(METAL | WOOD);
    Look { metal: GANNET.toned(1.04, 0.9), dark: WET_TAR, trim: HOOPS.toned(1.1, 1.0), wood: GANNET.toned(0.84, 1.0), wrap: TARRED_CORD, blade: GANNET.toned(0.92, 0.9), accent: FLAG_YELLOW, glow: LAMP, skin: [rings, Skin::none()], ..BARE }
}
/// Hoisted all together, and nobody has ever found out what it says.
pub fn signal_flags(d: &mut Dice) -> Look {
    let at = d.f();
    let (a, b) = (Skin::new(hoist, FLAG_BLUE, FLAG_RED).size(0.0).at(at).over(METAL), Skin::new(hoist, FLAG_YELLOW, FLAG_BLUE).size(1.0).at(at).over(METAL));
    Look { metal: GANNET, dark: WET_TAR, trim: HOOPS.toned(1.4, 0.9), wood: TEAK, wrap: MANILA, blade: FLAG_BLUE.toned(1.05, 0.75).sheen(0.45).clump(2.4), accent: FLAG_YELLOW, glow: LAMP, skin: [a, b], ..BARE }
}
/// Three years out, nothing to do, and a whale's tooth.
pub fn scrimshaw(d: &mut Dice) -> Look {
    let done = Skin::new(etched, BALEEN, BALEEN).gap(d.int(0, 1) as f32).over(METAL);
    Look { metal: WHALE_IVORY.toned(d.range(0.95, 1.03), 1.0), dark: BALEEN, trim: BALEEN.toned(1.5, 1.4), wood: MAHOGANY.toned(1.05, 0.9), wrap: TARRED_CORD, blade: WHALE_IVORY, accent: SEALING_WAX, glow: LAMP, skin: [done, Skin::none()], ..BARE }
}
/// Black as soot, with a white rump. It is said that they do not come ashore.
pub fn storm_petrel(d: &mut Dice) -> Look {
    let rump = Skin::new(girdle, GANNET, GANNET).size(d.range(5.0, 7.0)).at(d.range(0.26, 0.38)).over(METAL | DARK | TRIM);
    Look { metal: PETREL.toned(d.range(1.2, 1.32), 1.0), dark: PETREL.toned(0.68, 0.9), trim: SLATE.toned(0.95, 0.8), wood: SEA_DRIFT.toned(0.78, 0.8), wrap: DOGFISH, blade: EDGE_DARK, accent: GANNET, glow: LAMP, skin: [rump, Skin::none()], ..BARE }
}
/// It lay on a reef for eleven years, and the reef had begun with it.
pub fn grown_over(d: &mut Dice) -> Look {
    let coral = SEA_CORAL.turned(d.range(-14.0, 10.0));
    Look { metal: coral, dark: DEEP, trim: SEA_SAND.toned(1.08, 0.8), wood: SEA_DRIFT, wrap: DOGFISH, blade: PEARL, accent: PEARL, glow: ANGLER, ..BARE }
}
pub fn kelp(d: &mut Dice) -> Look {
    let fronds = Skin::new(weed, KELP.toned(0.62, 1.1), KELP_BLADDER).size(2.0).gap(3.0).over(METAL);
    Look { metal: KELP.turned(d.range(-10.0, 12.0)).toned(1.12, 1.0), dark: TARRED, trim: KELP_BLADDER, wood: TEAK.toned(0.62, 0.8), wrap: TARRED_CORD, blade: SEA_GREEN.toned(0.86, 0.9).turned(-14.0), accent: BARNACLE, glow: LAMP, skin: [fronds, Skin::none()], ..BARE }
}
/// Silver below, for whatever looks up, and blue above, for whatever looks down.
pub fn herring(d: &mut Dice) -> Look {
    let back = Skin::new(backed, MACKEREL, HERRING).over(METAL);
    Look { metal: HERRING.toned(d.range(0.96, 1.05), 1.0), dark: MACKEREL.toned(0.62, 0.8).weave(Weave::Plain), trim: MACKEREL, wood: SEA_DRIFT.toned(0.68, 0.8), wrap: DOGFISH, blade: SILVER, accent: FLAG_RED, glow: LAMP, skin: [back, Skin::none()], ..BARE }
}
/// She was sighted twice, both times by the same man.
pub fn ghost_ship(d: &mut Dice) -> Look {
    let light = Skin::new(seams, GHOST_LIGHT, GHOST_LIGHT).at(d.f()).over(METAL);
    Look { metal: GHOST.turned(d.range(-8.0, 8.0)), dark: GHOST_WOOD.toned(0.6, 0.8), trim: GHOST_WOOD.toned(0.95, 1.0).weave(Weave::Plain), wood: GHOST_WOOD, wrap: TARRED_CORD.stained(0x2E3E3A, 0.5), blade: GHOST.toned(1.08, 0.8).sheen(0.5), accent: GHOST_LIGHT, glow: GHOST_LIGHT, skin: [light, Skin::none()], ..BARE }
}
/// Staves and hoops. Whoever puts his ear to it says that there is still some in it.
pub fn rum_ration(d: &mut Dice) -> Look {
    let hoops = Skin::new(hooped, HOOPS, HOOPS).size(1.0).gap(*d.pick(&[5.0, 6.0])).over(METAL | WOOD);
    Look { metal: STAVES.toned(d.range(1.0, 1.12), 1.0), dark: HOOPS.toned(0.75, 0.8), trim: HOOPS.toned(1.4, 0.9), wood: STAVES.toned(0.72, 0.9), wrap: MANILA, blade: HOOPS.toned(1.35, 0.7).clump(2.4), accent: FLAG_RED, glow: LAMP, skin: [hoops, Skin::none()], ..BARE }
}
pub fn gone_aground(d: &mut Dice) -> Look {
    let limpets = Skin::new(settled, BARNACLE, BARNACLE).rows(LIMPETS).size(3.0).gap(2.0).at(d.range(0.5, 0.66)).over(METAL);
    Look { metal: AGROUND.toned(d.range(0.92, 1.06), 1.0), dark: TARRED, trim: SEA_GREEN.toned(0.95, 0.9), wood: SEA_DRIFT, wrap: TARRED_CORD, blade: AGROUND.toned(0.92, 0.9), accent: BARNACLE, glow: LAMP, skin: [limpets, Skin::none()], ..BARE }
}
/// Yellow, so that they can find you, and it has been needed.
pub fn oilskin(d: &mut Dice) -> Look {
    Look { metal: OILSKIN.turned(d.range(-7.0, 5.0)), dark: WET_TAR, trim: WET_TAR.toned(1.45, 0.8), wood: TARRED.toned(0.9, 0.9), wrap: TARRED_CORD, blade: WET_TAR.toned(1.6, 0.8).clump(2.4), accent: GANNET, glow: LAMP, ..BARE }
}
/// Plates of it, nailed on, and green as far up as she sat in the water.
pub fn copper_bottomed(d: &mut Dice) -> Look {
    let sat = Skin::new(laden, SHEATH_GREEN, SHEATH_GREEN.toned(1.25, 0.8)).size(1.0).at(*d.pick(&[-1.0, 0.0])).over(METAL);
    Look { metal: SHEATHING, dark: TARRED, trim: SHEATHING.toned(1.3, 0.85).weave(Weave::Plain), wood: SEA_DRIFT.toned(0.7, 0.8), wrap: TARRED_CORD, blade: SHEATHING.toned(0.95, 1.0).weave(Weave::Plain).clump(2.4), accent: SHEATH_GREEN.weave(Weave::Plain), glow: LAMP, skin: [sat, Skin::none()], ..BARE }
}
/// One end was in the pot when the boat was called out.
pub fn half_boiled(d: &mut Dice) -> Look {
    let pot = Skin::new(skin::halves, BOILED, BOILED.toned(1.25, 1.1)).at(d.range(0.42, 0.56)).lean(if d.chance(0.5) { 1.0 } else { -1.0 }).over(METAL | TRIM);
    Look { metal: LOBSTER, dark: LOBSTER.toned(0.6, 0.6), trim: LOBSTER.toned(1.7, 0.9), wood: WHALE_IVORY.toned(0.85, 1.0), wrap: TARRED_CORD, blade: SILVER, accent: BOILED, glow: LAMP, skin: [pot, Skin::none()], ..BARE }
}
/// Glass, cork and wax: the letter was addressed to somebody else.
pub fn sea_post(d: &mut Dice) -> Look {
    Look { metal: SEA_GLASS.turned(d.range(-12.0, 14.0)), dark: SEA_GLASS.toned(0.42, 0.8).weave(Weave::Plain), trim: CORKWOOD, wood: CORKWOOD.toned(0.9, 1.0), wrap: MANILA, blade: SEA_GLASS.weave(Weave::Plain).toned(1.1, 0.9).clump(2.4), accent: SEALING_WAX.toned(1.15, 1.0), glow: LAMP, ..BARE }
}
/// Out of a chest, and what was in it.
pub fn pieces_of_eight(d: &mut Dice) -> Look {
    let coins = Skin::new(paid_out, PIECES, PIECES).gap(*d.pick(&[1.0, 2.0])).over(METAL);
    Look { metal: WET_TAR.toned(1.35, 0.7), dark: WET_TAR.toned(0.7, 0.7), trim: PIECES, wood: MAHOGANY.toned(0.85, 1.0), wrap: SEALING_WAX.weave(Weave::Ribs), blade: PIECES.clump(2.4), accent: *d.pick(&[SEALING_WAX.toned(1.35, 1.2), SEA_GLASS.toned(1.05, 1.2), FLAG_BLUE]), glow: LAMP, skin: [coins, Skin::none()], ..BARE }
}
