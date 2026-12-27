//! Tarnish: copper that has been in the ground. What it paints with.
//!
//! Off `concept_weapons_scrap_00`, sixteen weapons on one sheet: copper that is brown at both ends of a thing and rosy in the
//! middle, windows of the same copper gone violet and wine-red, wood that has drunk the wine, slate-black magazines. The rest
//! is what else turns up in the window of a pawnbroker, and everything in it has been copper at some time.

use super::*;
use crate::paint::Facing;

mats! {
    /// dug up and wiped: brown at the ends, orange in the light, and rosy where the hand has been
    DUG_COPPER "dug copper" [0x672F20, 0x743B2B, 0x834735, 0x96523B, 0xAA5E44, 0xC26F50], fall(0.24), belly(1.4), grain(0.75), clump(2.0), fleck((0x8E4E42, 0.10)), sheen(0.55);
    /// what the ground makes of it: violet at the ends, wine-red in the middle
    CORRODED "corroded copper" [0x331A30, 0x42213B, 0x512A43, 0x623346, 0x743E4C, 0x884955], fall(0.26), belly(2.2), grain(0.75), clump(2.0), fleck((0x54284C, 0.12)), sheen(0.35);
    /// what the rain makes of it, given thirty years
    ROOF_GREEN "green copper" [0x1F3A29, 0x2D4A34, 0x3C5C40, 0x4E6D4B, 0x637E55, 0x798F5F], fall(0.35), belly(1.4), clump(1.8), fleck((0x3E6A5C, 0.18)), sheen(0.15);
    /// and given three hundred, on roofs and saints
    VERDIGRIS_BLOOM "verdigris in bloom" [0x1D5B55, 0x286D65, 0x338175, 0x479384, 0x63A493, 0x7EB7A4], fall(0.3), belly(1.3), grain(0.8), clump(2.0), fleck((0x6E9E78, 0.14)), sheen(0.15);
    /// what heat makes of it, if one stops in time
    PEACOCK "peacock copper" [0x0D3C56, 0x0D5264, 0x0C6973, 0x1D7F7E, 0x369687, 0x4DAD8F], fall(0.7), belly(1.2), grain(0.6), clump(2.2), sheen(0.75);
    /// and if one does not
    INDIGO_COPPER "indigo copper" [0x21154C, 0x2E205F, 0x3B2B73, 0x4A3784, 0x5A4592, 0x6A52A0], fall(0.6), belly(1.3), grain(0.6), clump(2.0), sheen(0.6);
    /// blue glass melted on to copper, from when people had time
    KILN "kiln enamel" [0x074F69, 0x08667D, 0x0A7D91, 0x2995A2, 0x4DACAF, 0x6BC3BB], fall(0.5), grain(0.35), weave(Weave::Glass), sheen(0.7);
    /// grips and fore-ends that were wood once, and drank the wine of it
    STAINED "stained wood" [0x241110, 0x2F1817, 0x391F1F, 0x432727, 0x4E302F, 0x5C3B38], fall(0.3), belly(1.2), grain(0.8), clump(2.0), sheen(0.15);
    /// magazines and tubes: slate-grey sheet, nearly black
    SLATE_SHEET "slate sheet" [0x1C1718, 0x251F1F, 0x2E2826, 0x37312E, 0x403A37, 0x4A4440], fall(0.35), belly(1.2), clump(1.8), fleck((0x33302A, 0.12));
    /// the pale grey of pump handles
    PEWTER "pewter" [0x3F3734, 0x4D453F, 0x5B534C, 0x6C635A, 0x7F756A, 0x92877A], fall(0.6), belly(1.1), grain(0.7), clump(2.0), sheen(0.55);
    /// boiled in liver of sulphur until it was as black as copper gets
    BLACK_PATINA "black patina" [0x241B1E, 0x2E2427, 0x382D30, 0x43373A, 0x4F4245, 0x5B4D4F], fall(0.45), belly(1.4), grain(0.7), clump(2.2), sheen(0.5);
    /// a little gold in it, and a good deal of rubbing
    ROSE_COPPER "rose copper" [0x8C4547, 0xA45B58, 0xBD7269, 0xD28C7F, 0xE2A998, 0xF2C6B2], fall(0.6), grain(0.5), clump(2.4), belly(1.1), sheen(0.75);
    ROSEWOOD "rosewood" [0x371210, 0x4B1C17, 0x61261F, 0x743328, 0x864433, 0x97543D], fall(0.25), belly(0.9), weave(Weave::Grain), sheen(0.2);
    /// what the case is lined with
    VELVET "plum velvet" [0x310F3F, 0x431952, 0x572365, 0x693176, 0x7A4284, 0x8C5292], fall(0.35), belly(1.3), grain(0.5), clump(2.2), sheen(0.05);
    MIDNIGHT_COPPER "midnight copper" [0x111B42, 0x1B2B5A, 0x243C73, 0x314F86, 0x416393, 0x5277A0], fall(0.55), belly(1.4), grain(0.6), clump(2.2), fleck((0x3A3A86, 0.12)), sheen(0.55);
    MOSS "moss" [0x2C3812, 0x3D4B1A, 0x4F5E23, 0x63722E, 0x798639, 0x8F9A46], fall(0.3), grain(1.0), fleck((0x7A7A2A, 0.18)), sheen(0.05);
    /// the paint of a saloon bar, seven coats of it
    SALOON_RED "saloon red" [0x3F0C14, 0x55151D, 0x6C1E27, 0x812A30, 0x963939, 0xAA4842], fall(0.55), grain(0.35), belly(1.2), edge(0.7), sheen(0.5);
    /// sand, vinegar and an afternoon
    SCOURED_COPPER "scoured copper" [0x913F1B, 0xAC5428, 0xC86935, 0xDE844C, 0xEDA26B, 0xFBC189], fall(0.65), grain(0.5), belly(1.1), edge(0.5), clump(2.2), sheen(0.8);
    /// the outside of a kettle, the lower half
    STOVE_BLACK "stove black" [0x16161A, 0x1D1E23, 0x26262D, 0x2E2F37, 0x373842, 0x40424D], fall(0.4), grain(0.6), belly(1.1), sheen(0.3);
    /// pennies: the brown of ten thousand pockets
    PENNY "penny brown" [0x3C2115, 0x4D3020, 0x5F3F2C, 0x714F38, 0x836144, 0x957350], fall(0.45), belly(1.4), grain(0.7), clump(2.0), sheen(0.45);
    /// somebody paid for this
    OLD_GILT "old gilt" [0x7D4A16, 0x95621F, 0xAE7B28, 0xC49641, 0xD7B264, 0xEACF86], fall(0.6), belly(1.1), grain(0.6), clump(2.0), fleck((0xB07848, 0.10)), sheen(0.75);
    /// what it was dug up out of
    CLAY "clay" [0x654E2F, 0x755C38, 0x866B42, 0x967A4D, 0xA68A5A, 0xB69A68], fall(0.3), grain(0.9), clump(2.0), sheen(0.05);
    /// the same when it is wet
    WET_CLAY "wet clay" [0x3E2E1E, 0x4D3A26, 0x5C4830, 0x6B563A, 0x7A6445, 0x8A7352], fall(0.3), grain(0.8), sheen(0.2);
    BROWN_PAPER "brown paper" [0x7E5B37, 0x8E6A40, 0x9F7A49, 0xAF8A56, 0xBE9A66, 0xCDAB76], fall(0.25), grain(0.45), belly(1.0), clump(2.2), sheen(0.05);
    /// what sugar came in, and whatever was sold with it
    SUGAR_PAPER "sugar paper" [0x26344E, 0x32425F, 0x3F5171, 0x4D6083, 0x5D7094, 0x6F82A4], fall(0.25), grain(0.45), belly(1.0), clump(2.2), sheen(0.05);
    /// there was a name etched into it once, and "Ales"
    BAR_MIRROR "bar mirror" [0x5E7A78, 0x708C89, 0x839E9A, 0x98B1AC, 0xAEC4BE, 0xC6D6D0], fall(0.45), grain(0.35), belly(1.0), weave(Weave::Glass), sheen(0.7);
    /// how far down it was
    SEA_WATER "sea water" [0x08373B, 0x0E494A, 0x145B59, 0x216E67, 0x348074, 0x459480], fall(0.4), belly(1.2), clump(2.2), sheen(0.2);
    CHALK "chalk" [0x989282, 0xA8A292, 0xB9B3A2, 0xCAC5B4, 0xDBD6C8, 0xECE8DC], fall(0.3), grain(0.6), clump(2.0), sheen(0.05);
    /// jugs, basins, bread bins
    KITCHEN_CREAM "kitchen enamel" [0xA99D81, 0xB9AE92, 0xC9BFA2, 0xD9D1B5, 0xE8E2CC, 0xF8F4E2], fall(0.45), grain(0.35), edge(0.5), sheen(0.55);
    RIM_BLUE "the blue of the rim" [0x13275A, 0x1A3777, 0x224795, 0x2F5AAB, 0x4270B7, 0x5685C3], fall(0.5), grain(0.35), belly(1.1), sheen(0.55);
    TIN_PLATE "tin plate" [0x606462, 0x737875, 0x878C89, 0x9CA19D, 0xB2B6B1, 0xC8CCC6], fall(0.5), grain(0.6), weave(Weave::Brush), sheen(0.7);
    GUTTER_LEAD "roof lead" [0x363E48, 0x454E59, 0x555F6A, 0x66707B, 0x77818C, 0x8A939D], fall(0.35), belly(1.2), clump(2.2), sheen(0.25);
    /// billiard cloth, with one careful repair
    BILLIARD_BAIZE "baize" [0x0A3A20, 0x0E4C2A, 0x135F35, 0x1F7241, 0x31854E, 0x42985B], fall(0.3), grain(0.5), belly(1.1), sheen(0.05);
    /// the colour of the last week of it
    OCTOBER "October" [0x7E3312, 0x984315, 0xB25518, 0xC86B1F, 0xD8862B, 0xE7A136], fall(0.4), grain(0.7), clump(2.0), sheen(0.2);
    TAR "tar" [0x1C1618, 0x261F21, 0x30282A, 0x3A3233, 0x453C3D, 0x504647], fall(0.4), grain(0.8), clump(2.0), sheen(0.3);
}

// ------------------------------------------------------------- drawings that are only his, or hers

/// A row along the middle of a flank, like `skin::frieze`, but there are two drawings of it in `rows`, the large one first and a
/// `/` between them; and after a `//` one that is two squares high, for bars that are set on their corner. That one begins at
/// the ridge, so that from above one sees both halves of it.
fn row(k: &Skin, q: &Spot) -> Ink {
    let mut two = k.rows.split(|r| *r == "//");
    let (flat, bar) = (two.next().unwrap_or(&[]), two.next().unwrap_or(&[]));
    // what comes on a square of a row that is so wide and begins so far down, if it has room for at least so many
    let square = |rows: &[&str], top: i32, gap: i32, least: i32| {
        let (h, w) = (rows.len() as i32, rows[0].len() as i32 - rows.iter().map(|r| r.len() - r.trim_end_matches('.').len()).min().unwrap_or(0) as i32);
        let step = rows[0].len() as i32 + gap;
        let gap = step - w;
        let n = (q.w - 1 + gap) / step;
        if n < least {
            return None;
        }
        let long = n * step - gap;
        let (x, y) = (q.u - (q.w - long) / 2, q.v - top);
        if x < 0 || x >= long || y < 0 || y >= h || x % step >= w {
            return Some(skin::LEAVE);
        }
        Some(match rows[y as usize].as_bytes()[(x % step) as usize] { b'1' => skin::ONE, b'2' => skin::TWO, b'3' => Ink(1, 1), b'4' => Ink(2, 1), b'0' => Ink(1, -1), _ => skin::LEAVE })
    };
    match q.way {
        Facing::Upper if q.h > 1 && !bar.is_empty() => square(bar, 0, 0, if bar[0].len() > 6 { 1 } else { 2 }).unwrap_or(skin::LEAVE),
        // (one small thing by itself is only a spot)
        Facing::Side | Facing::Top if q.h > 2 => flat.split(|r| *r == "/").find_map(|rows| { let h = rows.len() as i32; if q.h <= h { None } else { square(rows, (q.h - h) / 2, k.gap as i32, if h > 3 { 1 } else { 2 }) } }).unwrap_or(skin::LEAVE),
        _ => skin::LEAVE,
    }
}
/// A stalk that winds along a thing, and a leaf at every bend.
const IVY: &[&str] = &[".22...22", "..2.1.2.", "111.1.11", "..2111..", ".22..22.", "/", "22.....", ".111.11", "1..221.", "//", "111111", "22...."];
/// What one sees on a puddle outside a garage: broad bands on the slant, blue-green in the violet, with a thin gold rim to each.
fn puddle(k: &Skin, q: &Spot) -> Ink {
    match (q.s + q.t + (k.at * 14.0) as i32).rem_euclid(14) { 0..=4 => skin::ONE, 5 => skin::TWO, 6 => Ink(2, -1), _ => skin::LEAVE }
}
/// Everything from so far down on (`at`, in squares above the bore), as if it had stood in something: in tongues three squares
/// wide if there is any `lean`, and else as level as water. The edge is in the second colour.
fn stood_in(k: &Skin, q: &Spot) -> Ink {
    let top = k.at.round() as i32 + if k.lean > 0.0 { (q.luck(q.s.div_euclid(3), 71) * 3.0) as i32 - 1 } else { 0 };
    if q.t < top { skin::ONE } else if q.t == top { skin::TWO } else { skin::LEAVE }
}
/// Corners as on a trunk. Barrels have a ring at either end instead: four corners on every side of a pipe is a rash.
fn mounts(k: &Skin, q: &Spot) -> Ink {
    match q.way {
        Facing::Side | Facing::Top | Facing::End => skin::corners(k, q),
        Facing::Upper | Facing::Lower => skin::one(q.w > 7 && (q.u == 0 || q.u == q.w - 1)),
        _ => skin::LEAVE,
    }
}
/// A line where it has some way to go; and on whatever is set on its corner it runs along the ridge.
fn long_line(k: &Skin, q: &Spot) -> Ink {
    match q.way {
        Facing::Side if q.w > 6 => skin::line(k, q),
        Facing::Upper => skin::one(q.h > 1 && q.v == 0),
        _ => skin::LEAVE,
    }
}
/// What rain draws down a wall under a copper roof: all of what looks up, and as far down as `at` squares above the bore; and
/// from there streaks, one to every six squares, two wide, one of the two further down than the other. The end of it is wet.
fn runs(k: &Skin, q: &Spot) -> Ink {
    let (n, x) = (q.s.div_euclid(6), q.s.rem_euclid(6));
    let deep = (q.luck(n, 17) * k.size) as i32;
    let last = k.at as i32 - match x { 0 => deep, 1 => deep - 2, _ => 0 }.max(0);
    if q.way == Facing::Top || q.t > last { skin::ONE } else if q.t == last && x == 0 && deep > 0 { Ink(1, 1) } else { skin::LEAVE }
}
/// A rim of the first colour round everything that is flat, and round the ends of everything that is not.
fn rimmed(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::Upper | Facing::Lower) { mounts(k, q) } else { skin::piping(k, q) }
}
/// Cushions of it along whatever looks up, and a square or two down the sides.
fn overgrown(k: &Skin, q: &Spot) -> Ink {
    skin::one(match q.way {
        Facing::Top => q.luck(q.s.div_euclid(3), q.v / 2 + 40) < 0.62,
        Facing::Side | Facing::Upper | Facing::End => q.v < ((q.luck(q.s.div_euclid(3), 23) * k.size) as i32).min(q.h / 3),
        _ => false,
    })
}
const PETALS: &[&str] = &[".1.", "121", ".1.", "//", "121...", ".1...."];
const COINS: &[&str] = &[".11.", "1331", "1311", ".11.", "/", ".1.", "131", ".1.", "//", "13...", "11..."];
const EYES: &[&str] = &[".11.", "1221", ".11.", "//", "1221..", ".11..."];
const LEAVES: &[&str] = &["..11.", ".1311", "131..", "2....", "/", "..11", ".13.", "2...", "//", ".13..", "11..."];
const DIAMOND: &[&str] = &["..1..", ".111.", "11311", ".111.", "..1..", "/", ".1.", "131", ".1.", "//", "111...", ".1...."];
/// two that have come down, one either way round
const FALLEN: &[&str] = &["..11", ".131", "131.", "1...", "22..", "242.", ".242", "...2"];
const PATCH: &[&str] = &["21112", "11111", "11111", "21112", "/", "2112", "1111", "2112", "//", "2112.......", "1111......."];
const TALLY: &[&str] = &["1.1.1.1.1", "1.1.1.1.1", "1.1.1.1.1", "//", "1.1.1.....", "1.1.1....."];
/// waxing, full, and waning
const MOONS: &[&str] = &["11....11....11", ".11..1331..11.", ".11..1331..11.", "11....11....11", "/", "11..11..11", ".1..33..1.", "11..11..11", "/", ".1.", "131", ".1.", "//", "1.11.1....", "1.11.1...."];

// ------------------------------------------------------------- marks

// (most of a frame is five squares high, and there has to be a bare one all round: so the small ones are what one sees)
const T_LEAF: &[&str] = &["XXXXX", "X.X.X", "..XWW", "..XW.", "..X..", ".XXX."];
const T_SMALL: &[&str] = &["XXXW", ".XW.", ".X.."];
const MOTH: &[&str] = &["XXX...XXX", "XW#X.X#WX", ".XWWVWWX.", "..XWVWX..", ".XWXVXWX.", ".XX...XX."];
const MOTH_SMALL: &[&str] = &["XX.XX", "XWVWX", ".XVX.", "XX.XX"];
const COIN: &[&str] = &[".XXX.", "XWWWV", "XW.WV", "XWWWV", ".VVV."];
const COIN_SMALL: &[&str] = &[".XX.", "XXWV", "XWWV", ".VV."];
const MOON: &[&str] = &["..XX.", ".XW..", "XW...", "XW...", ".XW..", "..XX."];
const MOON_SMALL: &[&str] = &[".XX", "XW.", ".XX"];
const KEY: &[&str] = &[".XX.....", "X..XXXXX", ".XX..W.W"];
/// what hangs over the door of the shop
const THREE_BALLS: &[&str] = &["VVVVVVVV", ".XW..XW.", ".WV..WV.", "...XW...", "...WV..."];
const THREE_SMALL: &[&str] = &["VVVVV", "X...X", "..X.."];
const RAM: &[&str] = &[".XX...XX.", "X..XXX..X", "X.XXWXX.X", ".X.#W#.X.", "...WWW...", "....V...."];
/// and these for a window that is four squares high
const T_TINY: &[&str] = &["XXX", ".W."];
const KEY_TINY: &[&str] = &["XXWWX", "XX.W."];
const WASHER: &[&str] = &["XXX", "X.W", "XWW"];
const MOON_TINY: &[&str] = &["XW", "X.", "XW"];
const TEAPOT: &[&str] = &["...X...", "X.WWWXX", "XWWWWWX", ".VWWVX."];
const HORSESHOE: &[&str] = &["XX.XX", "X...X", "W...W", "WW.WW", ".WWW."];

/// Whichever of its own materials stands out from this one, those that are meant to be seen first.
fn loud(l: &Look, on: &Mat) -> Mat {
    [l.trim, l.accent, l.blade, l.metal, l.wood].into_iter().find(|m| m.apart(on) > 0.13).unwrap_or(CHALK)
}
/// And what stands out from frames and windows both.
fn louder(l: &Look) -> Mat {
    [l.trim, OLD_GILT, CHALK, l.blade].into_iter().find(|m| m.apart(&l.metal) > 0.13 && m.apart(&l.accent) > 0.13).unwrap_or(l.dark)
}
/// Over all of it, if there is anything on the weapon already that stands out from frames and windows both. If not, over the
/// frames in whatever stands out from them, or over the windows in what the frames are of.
fn over(l: &Look, d: &mut Dice, k: Skin) -> Skin {
    let half = d.chance(0.35);
    let (on, m) = if l.trim.apart(&l.metal) > 0.13 && l.trim.apart(&l.accent) > 0.13 { (METAL | ACCENT, l.trim) } else if half { (METAL, loud(l, &l.metal)) } else { (ACCENT, loud(l, &l.accent)) };
    Skin { mats: [m, l.dark], on, ..k }
}
fn rowed(l: &Look, d: &mut Dice, rows: &'static [&'static str], gap: f32) -> Skin {
    let k = over(l, d, Skin::new(row, l.trim, l.trim).rows(rows).gap(gap));
    Skin { mats: [k.mats[0], k.mats[0]], ..k }
}
/// A band round the whole of it, a hand's breadth wide, with an edge of the second colour: somebody won something with it.
fn armband(k: &Skin, q: &Spot) -> Ink {
    let x = q.along - k.at;
    if !(0.0..k.size).contains(&x) { skin::LEAVE } else if x < 0.03 || x > k.size - 0.03 { skin::TWO } else { skin::ONE }
}
const BARRELS: u16 = skin::slot(Slot::Barrel) | skin::slot(Slot::Under) | skin::slot(Slot::Muzzle);

pub const COAT: Coat = Coat {
    book: &[
        Page { name: "ivy", weight: 1.2, least: 1, skin: |l, d| rowed(l, d, IVY, 0.0) },
        Page { name: "fallen leaves", weight: 1.0, least: 1, skin: |l, d| rowed(l, d, LEAVES, 1.0) },
        Page { name: "small change", weight: 1.0, least: 0, skin: |l, d| rowed(l, d, COINS, 2.0) },
        Page { name: "moons", weight: 0.9, least: 2, skin: |l, d| rowed(l, d, MOONS, 3.0) },
        Page { name: "diamonds", weight: 0.9, least: 2, skin: |l, d| rowed(l, d, DIAMOND, 1.0) },
        Page { name: "somebody's tally", weight: 0.7, least: 0, skin: |l, d| Skin { mats: [CHALK, CHALK], ..rowed(l, d, TALLY, 3.0) } },
        Page { name: "a tinker's patch", weight: 0.9, least: 0, skin: |l, d| over(l, d, Skin::new(row, l.trim, l.dark).rows(PATCH).gap(8.0)) },
        Page { name: "corners", weight: 1.1, least: 0, skin: |l, d| { let n = d.range(2.0, 3.6); let k = over(l, d, Skin::new(mounts, l.trim, l.trim).size(n)); Skin { mats: [k.mats[0], k.mats[0]], ..k } } },
        Page { name: "one line", weight: 0.9, least: 0, skin: |l, d| { let at = *d.pick(&[0.25, 0.75]); over(l, d, Skin::new(long_line, l.trim, l.trim).size(1.0).gap(0.0).at(at)) } },
        Page { name: "rings", weight: 1.0, least: 0, skin: |l, d| { let m = loud(l, &l.accent); Skin::new(skin::stripes, m, m).size(1.0).gap(*d.pick(&[2.0, 3.0, 5.0])).over(ACCENT).only(BARRELS) } },
        Page { name: "dipped in something", weight: 1.1, least: 0, skin: |l, d| { let m = louder(l); Skin::new(skin::fade, m, m).size(1.0).at(d.range(0.66, 0.84)).lean(*d.pick(&[1.0, 1.0, -1.0])).over(METAL | ACCENT | TRIM) } },
        Page { name: "an armband", weight: 1.1, least: 0, skin: |l, d| { let m = louder(l); Skin::new(armband, m, l.dark).size(d.range(0.13, 0.20)).at(d.range(0.42, 0.66)).over(METAL | ACCENT | WOOD) } },
        Page { name: "half of another one", weight: 0.9, least: 1, skin: |l, d| { let m = loud(l, &l.metal); Skin::new(skin::halves, m, l.dark).at(d.range(0.42, 0.62)).lean(*d.pick(&[-1.0, 1.0])).over(METAL | WOOD) } },
        Page { name: "weeping", weight: 1.0, least: 1, skin: |l, d| Skin::new(runs, if VERDIGRIS_BLOOM.apart(&l.metal) > 0.13 { VERDIGRIS_BLOOM } else { DUG_COPPER }, CHALK).size(d.range(4.0, 6.5)).at(0.0).over(METAL | ACCENT) },
    ],
    marks: &[
        Stamp::drawn(T_LEAF).weight(1.6), Stamp::drawn(MOTH).least(1), Stamp::drawn(COIN), Stamp::drawn(MOON), Stamp::drawn(THREE_BALLS), Stamp::drawn(RAM).least(2), Stamp::drawn(TEAPOT).weight(1.1), Stamp::drawn(HORSESHOE),
        Stamp::drawn(T_SMALL).on(skin::ALL).weight(1.2), Stamp::drawn(MOTH_SMALL).weight(0.9), Stamp::drawn(COIN_SMALL), Stamp::drawn(MOON_SMALL).on(skin::ALL).weight(0.8), Stamp::drawn(KEY).weight(1.3), Stamp::drawn(THREE_SMALL).weight(0.9),
        Stamp::drawn(T_TINY).on(skin::ALL).weight(6.0), Stamp::drawn(KEY_TINY).on(skin::ALL).weight(2.0), Stamp::drawn(MOON_TINY).on(skin::ALL).weight(3.0), Stamp::drawn(WASHER).on(skin::ALL).weight(3.0),
        Stamp::number(2, 'X').weight(1.4), Stamp::words("1862", 'X').weight(0.8), Stamp::words("SOLD", 'X').weight(0.7), Stamp::words("AS IS", 'X').weight(0.5),
    ],
    laid: [8, 20, 42, 66, 88, 0],
    marked: [16, 40, 50, 60, 70, 0],
};

// ------------------------------------------------------------- finishes

/// For whatever has so much drawn on it that a stamp on top would be one thing too many.
const NO_MARK: Option<Stamp> = Some(Stamp::drawn(&["."]));
/// With this number the dice leave the sixteen that are in the picture as they are in the picture.
const SHEET: u64 = 1449;
/// As it comes: no two of them went into the same ground.
pub fn tarnish(d: &mut Dice) -> Look {
    let (t, v) = (d.near(0.0, 2.5), d.near(1.0, 0.03));
    let c = DUG_COPPER.turned(t).toned(v, 1.0);
    // half of them are as plain as those on the sheet, and all of those that are on it (`SHEET`)
    let (skin, mark) = if Dice::new(d.next() ^ SHEET).chance(0.5) { ([Skin::none(), Skin::none()], None) } else { ([Skin::new(skin::nothing, CHALK, CHALK), Skin::none()], NO_MARK) };
    Look { skin, mark, metal: c, dark: SLATE_SHEET, trim: c, wood: STAINED, wrap: STAINED, blade: PEWTER, accent: CORRODED.turned(-t * 1.5), glow: LAMP, ..BARE }
}
/// Nobody has so much as rinsed it: the clay is still on it up to the knees.
pub fn straight_from_the_ground(d: &mut Dice) -> Look {
    let dry = CLAY.toned(d.range(1.16, 1.3), 0.9);
    let mud = Skin::new(stood_in, dry, WET_CLAY).lean(1.0).at(d.range(-4.8, -2.8)).over(METAL | ACCENT | TRIM | DARK | WOOD);
    Look { metal: PENNY.turned(d.range(-6.0, 4.0)).toned(0.86, 1.05), dark: SLATE_SHEET, trim: DUG_COPPER.toned(1.08, 1.1), wood: STAINED, wrap: STAINED, blade: PEWTER, accent: dry, glow: LAMP, bare: DUG_COPPER, skin: [mud, Skin::none()], ..BARE }
}
/// All the way, two greens of it.
pub fn gone_green(d: &mut Dice) -> Look {
    let g = ROOF_GREEN.turned(d.range(-10.0, 10.0)).toned(d.range(1.02, 1.16), 1.05);
    Look { metal: g, dark: SLATE_SHEET, trim: DUG_COPPER, wood: STAINED, wrap: STAINED, blade: PEWTER, accent: SEA_WATER.toned(d.range(0.78, 0.9), 0.9), glow: LAMP, bare: DUG_COPPER, ..BARE }
}
/// Bright where the sleeve got to, brown where it did not.
pub fn wiped_on_a_sleeve(d: &mut Dice) -> Look {
    let c = SCOURED_COPPER.toned(d.range(0.90, 1.0), 0.95).turned(d.range(-4.0, 4.0));
    Look { metal: c, dark: SLATE_SHEET, trim: c, wood: WALNUT, wrap: LEATHER.toned(0.75, 0.9), blade: PEWTER, accent: PENNY.toned(0.74, 1.0), glow: LAMP, ..BARE }
}
/// Black, and one line that somebody scratched down to the copper.
pub fn black_to_the_bone(d: &mut Dice) -> Look {
    let line = Skin::new(long_line, SCOURED_COPPER, SCOURED_COPPER).size(1.0).gap(0.0).at(d.range(0.2, 0.45)).over(METAL | ACCENT);
    Look { metal: BLACK_PATINA.toned(d.range(1.04, 1.14), 1.0), dark: STOVE_BLACK.toned(0.80, 1.0), trim: DUG_COPPER, wood: ROSEWOOD.toned(0.66, 0.8), wrap: TAR.toned(0.95, 1.0), blade: PEWTER, accent: CORRODED.toned(0.96, 1.35), glow: LAMP, bare: SCOURED_COPPER, skin: [line, Skin::none()], ..BARE }
}
/// The violet outside, the copper in the windows.
pub fn inside_out(d: &mut Dice) -> Look {
    let t = d.range(-12.0, 8.0);
    Look { metal: CORRODED.turned(t).toned(1.10, 1.3), dark: SLATE_SHEET, trim: PEWTER, wood: STAINED, wrap: STAINED, blade: PEWTER.toned(1.1, 0.8), accent: SCOURED_COPPER.toned(0.92, 0.95), glow: LAMP, ..BARE }
}
pub fn peacock(d: &mut Dice) -> Look {
    let eyes = Skin::new(row, OLD_GILT, INDIGO_COPPER).rows(EYES).gap(2.0).over(METAL);
    Look { metal: PEACOCK.turned(d.range(-10.0, 12.0)), dark: STOVE_BLACK, trim: OLD_GILT, wood: EBONY, wrap: EBONY, blade: OLD_SILVER, accent: INDIGO_COPPER.turned(d.range(-10.0, 14.0)), glow: LAMP, bare: SCOURED_COPPER, skin: [eyes, Skin::none()], mark: NO_MARK, ..BARE }
}
/// The roof went for the lead, and this came with it.
pub fn off_a_church_roof(d: &mut Dice) -> Look {
    let edged = Skin::new(mounts, DUG_COPPER, SCOURED_COPPER).size(d.range(2.0, 4.0)).over(METAL);
    Look { metal: VERDIGRIS_BLOOM.turned(d.range(-8.0, 6.0)), dark: STOVE_BLACK, trim: DUG_COPPER, wood: OILED, wrap: OILED, blade: EDGE, accent: GUTTER_LEAD, glow: LAMP, bare: DUG_COPPER, skin: [edged, Skin::none()], ..BARE }
}
pub fn rubbed_up_and_gilded(d: &mut Dice) -> Look {
    Look { metal: OLD_GILT.toned(d.range(0.95, 1.04), 1.0), dark: TAR, trim: DUG_COPPER.toned(1.05, 1.1), wood: OILED, wrap: LEATHER.toned(0.62, 0.9), blade: SILVER, accent: SALOON_RED.turned(d.range(-4.0, 14.0)).toned(1.05, 1.05), glow: LAMP, bare: SCOURED_COPPER, ..BARE }
}
/// Blue glass on copper, with little flowers in gold wire.
pub fn enamelled(d: &mut Dice) -> Look {
    let heart = *d.pick(&[SALOON_RED.toned(1.35, 1.2), CHALK, SCOURED_COPPER]);
    let flowers = Skin::new(row, OLD_GILT, heart).rows(PETALS).gap(1.0).over(METAL | ACCENT);
    Look { metal: RIM_BLUE.turned(d.range(-10.0, 6.0)).toned(0.96, 1.0).weave(Weave::Glass), dark: STOVE_BLACK, trim: OLD_GILT, wood: EBONY, wrap: RAY, blade: SILVER, accent: KILN.turned(d.range(-8.0, 14.0)).toned(1.12, 0.95), glow: LAMP, bare: SCOURED_COPPER, skin: [flowers, Skin::none()], mark: NO_MARK, ..BARE }
}

/// The copper was only ever a wash, and where it has gone it is lead.
pub fn a_bad_penny(d: &mut Dice) -> Look {
    let c = PENNY.toned(d.range(1.02, 1.16), 1.05).turned(d.range(-5.0, 5.0));
    Look { metal: c, dark: TAR, trim: SCOURED_COPPER.toned(0.86, 0.95), wood: STAINED, wrap: STAINED, blade: BONE, accent: GUTTER_LEAD.turned(d.range(-20.0, 20.0)).toned(1.0, 0.7), glow: LAMP, bare: GUTTER_LEAD, mark: Some(Stamp::drawn(if d.chance(0.5) { COIN } else { COIN_SMALL })), ..BARE }
}
pub fn under_a_hedge_since_spring(d: &mut Dice) -> Look {
    let moss = Skin::new(overgrown, MOSS.turned(d.range(-10.0, 12.0)), MOSS).size(d.range(2.6, 4.0)).over(METAL | DARK | WOOD);
    // (and the bindweed has been at the end of it)
    Look { metal: DUG_COPPER.toned(0.95, 0.95), dark: SLATE_SHEET, trim: CHALK, wood: DRIFT.toned(0.7, 1.0), wrap: STAINED, blade: PEWTER, accent: MOSS.toned(0.66, 0.9), glow: LAMP, skin: [moss, Skin::none()], ..BARE }
}
/// Every time it rains.
pub fn runs_in_the_rain(d: &mut Dice) -> Look {
    let runs = Skin::new(runs, VERDIGRIS_BLOOM.turned(d.range(-8.0, 8.0)), CHALK).size(d.range(4.0, 7.0)).at(0.0).over(METAL | ACCENT);
    Look { metal: DUG_COPPER.toned(0.86, 0.95), dark: STOVE_BLACK, trim: SCOURED_COPPER.toned(0.92, 1.0), wood: DRIFT.toned(0.72, 1.0), wrap: STAINED, blade: PEWTER, accent: PENNY.toned(0.62, 0.95), glow: LAMP, bare: SCOURED_COPPER, skin: [runs, Skin::none()], ..BARE }
}
/// Blue-green as far as the water stood, with a white line where it stopped.
pub fn off_the_sea_bed(d: &mut Dice) -> Look {
    let water = Skin::new(stood_in, SEA_WATER.turned(d.range(-14.0, 10.0)).toned(1.12, 1.1), CHALK).at(d.range(-3.4, -0.6)).over(METAL | ACCENT | TRIM | DARK | WOOD);
    Look { metal: DUG_COPPER, dark: SLATE_SHEET, trim: VERDIGRIS_BLOOM, wood: STAINED, wrap: CORD.toned(0.7, 0.9).weave(Weave::Plain), blade: PEWTER, accent: CORRODED, glow: LAMP, skin: [water, Skin::none()], ..BARE }
}
/// Bright above, and below as black as the stove it stood on.
pub fn put_the_kettle_on(d: &mut Dice) -> Look {
    let soot = Skin::new(stood_in, STOVE_BLACK.toned(1.05, 1.0), STOVE_BLACK.toned(1.45, 0.6)).lean(1.0).at(d.range(-3.4, -1.4)).over(METAL | ACCENT | TRIM);
    Look { metal: SCOURED_COPPER, dark: STOVE_BLACK, trim: TIN_PLATE, wood: EBONY, wrap: EBONY, blade: TIN_PLATE, accent: DUG_COPPER.toned(0.95, 1.0), glow: LAMP, bare: SCOURED_COPPER, skin: [soot, Skin::none()], ..BARE }
}
/// Cream, with a blue rim: there was a jug that went with it.
pub fn part_of_a_set(d: &mut Dice) -> Look {
    let blue = *d.pick(&[RIM_BLUE, RIM_BLUE, BILLIARD_BAIZE, SALOON_RED.toned(1.2, 1.1)]);
    let rim = Skin::new(rimmed, blue, blue).over(METAL | ACCENT);
    Look { metal: KITCHEN_CREAM, dark: STOVE_BLACK, trim: blue, wood: blue.toned(0.8, 0.9), wrap: STOVE_BLACK.toned(1.2, 0.8), blade: GUTTER_LEAD, accent: KITCHEN_CREAM.toned(0.88, 1.15), glow: LAMP, bare: STOVE_BLACK, skin: [rim, Skin::none()], ..BARE }
}
/// So that nobody would see what was underneath. The corners have told.
pub fn tinned_inside_and_out(d: &mut Dice) -> Look {
    let gone = Skin::new(mounts, SCOURED_COPPER.toned(0.85, 1.0), DUG_COPPER).size(d.range(2.0, 4.0)).over(METAL);
    Look { metal: TIN_PLATE.toned(d.range(0.92, 1.02), 1.0), dark: STOVE_BLACK, trim: SCOURED_COPPER.toned(0.95, 1.0), wood: DRIFT.toned(0.62, 1.0), wrap: TAPE.weave(Weave::Plain), blade: GUTTER_LEAD, accent: DUG_COPPER.toned(0.92, 1.0), glow: LAMP, bare: SCOURED_COPPER, skin: [gone, Skin::none()], ..BARE }
}
/// Nobody has ever undone the string, or the sealing wax.
pub fn still_in_its_paper(d: &mut Dice) -> Look {
    let string = Skin::new(skin::stripes, CHALK, CHALK).size(1.0).gap(*d.pick(&[7.0, 9.0, 11.0])).at(d.f()).over(METAL | ACCENT);
    Look { metal: BROWN_PAPER, dark: TAR, trim: SALOON_RED.toned(1.15, 1.1), wood: BROWN_PAPER.toned(0.72, 0.95), wrap: LEATHER.toned(0.8, 0.9), blade: STOVE_BLACK, accent: SUGAR_PAPER.turned(d.range(-10.0, 14.0)), glow: LAMP, bare: DUG_COPPER, skin: [string, Skin::none()], mark: Some(Stamp::number(2, 'T')), ..BARE }
}
/// Silver, and plum velvet wherever there was a window. The case has gone; the lining was kept.
pub fn in_its_velvet_case(d: &mut Dice) -> Look {
    let plush = VELVET.turned(d.range(-18.0, 16.0));
    Look { metal: OLD_SILVER, dark: STOVE_BLACK, trim: OLD_GILT, wood: plush.toned(0.8, 0.9), wrap: plush, blade: STOVE_BLACK.toned(1.3, 1.0), accent: plush.weave(Weave::Hide), glow: LAMP, bare: SILVER, ..BARE }
}
pub fn a_puddle_outside_a_garage(d: &mut Dice) -> Look {
    let film = Skin::new(puddle, PEACOCK.toned(1.05, 1.1), OLD_GILT).at(d.f()).over(METAL | ACCENT);
    let oil = INDIGO_COPPER.turned(d.range(-6.0, 24.0));
    Look { metal: oil.toned(1.12, 1.1), dark: STOVE_BLACK.toned(0.9, 1.0), trim: OLD_SILVER, wood: TAR, wrap: TAR, blade: PEWTER, accent: oil.toned(0.72, 0.9), glow: LAMP, bare: SCOURED_COPPER, skin: [film, Skin::none()], ..BARE }
}
/// Pink, warm, and heavier than it looks.
pub fn rose_copper_and_rosewood(d: &mut Dice) -> Look {
    let wood = ROSEWOOD.turned(d.range(-8.0, 8.0));
    Look { metal: ROSE_COPPER.turned(d.range(-7.0, 1.0)), dark: TAR, trim: OLD_GILT.toned(0.9, 1.15), wood, wrap: wood.toned(0.85, 1.0), blade: TAR.toned(1.3, 1.0), accent: wood, glow: LAMP, ..BARE }
}
/// Blue as it gets after the last bus, with the street lamps at its corners.
pub fn after_the_last_bus(d: &mut Dice) -> Look {
    let lamps = if d.chance(0.5) { Skin::new(mounts, SCOURED_COPPER, OLD_GILT).size(2.0).over(METAL | ACCENT) } else { Skin::new(row, OLD_GILT, OLD_GILT).rows(MOONS).gap(3.0).over(METAL | ACCENT) };
    Look { metal: MIDNIGHT_COPPER.turned(d.range(-10.0, 10.0)), dark: TAR.toned(0.92, 1.0), trim: SCOURED_COPPER, wood: STAINED, wrap: STAINED, blade: OLD_SILVER, accent: BLACK_PATINA, glow: LAMP, bare: SCOURED_COPPER, skin: [lamps, Skin::none()], mark: NO_MARK, ..BARE }
}
/// Red paint, brass rail, and the mirror behind the bottles.
pub fn the_saloon_bar(d: &mut Dice) -> Look {
    let rail = Skin::new(long_line, OLD_GILT, OLD_GILT).size(1.0).gap(0.0).at(*d.pick(&[0.0, 0.25, 0.8])).over(METAL);
    Look { metal: SALOON_RED.turned(d.range(-6.0, 6.0)), dark: TAR, trim: OLD_GILT, wood: OILED, wrap: OILED, blade: SILVER, accent: BAR_MIRROR.toned(d.range(0.84, 0.96), 1.0), glow: LAMP, bare: DUG_COPPER, skin: [rail, Skin::none()], ..BARE }
}
/// Mahogany and green cloth, with bone let into the wood. The table was too large to carry.
pub fn off_a_billiard_table(d: &mut Dice) -> Look {
    let inlay = Skin::new(row, BONE, BONE).rows(DIAMOND).gap(4.0).over(METAL | WOOD);
    let cloth = BILLIARD_BAIZE.turned(d.range(-8.0, 8.0));
    Look { metal: ROSEWOOD.toned(d.range(0.95, 1.1), 1.0), dark: TAR, trim: OLD_GILT, wood: EBONY, wrap: cloth, blade: BONE, accent: cloth, glow: LAMP, bare: OLD_GILT, skin: [inlay, Skin::none()], mark: NO_MARK, ..BARE }
}
pub fn swept_up_in_october(d: &mut Dice) -> Look {
    let leaves = Skin::new(skin::strewn, OCTOBER.turned(d.range(-10.0, 6.0)), OLD_GILT).rows(FALLEN).size(4.0).gap(4.0).at(0.7).over(METAL | WOOD);
    Look { metal: BLACK_PATINA.toned(1.18, 1.0), dark: STOVE_BLACK.toned(0.82, 0.8), trim: OLD_GILT, wood: PENNY.toned(1.12, 1.25), wrap: LEATHER.toned(0.7, 1.0), blade: PEWTER, accent: OCTOBER.toned(0.9, 0.95), glow: LAMP, skin: [leaves, Skin::none()], ..BARE }
}
/// Limewash, and a gardener who did not come for some years.
pub fn the_ivy_had_it_first(d: &mut Dice) -> Look {
    let vine = Skin::new(row, ROOF_GREEN.toned(0.8, 1.1), BILLIARD_BAIZE.turned(d.range(-30.0, 0.0))).rows(IVY).gap(0.0).over(METAL);
    Look { metal: CHALK, dark: STOVE_BLACK, trim: DUG_COPPER, wood: ROSEWOOD, wrap: ROSEWOOD.toned(0.85, 1.0), blade: STOVE_BLACK.toned(1.2, 1.0), accent: ROOF_GREEN, glow: LAMP, bare: DUG_COPPER, skin: [vine, Skin::none()], mark: NO_MARK, ..BARE }
}
/// Black, gold and wine, and a price on it that is a joke.
pub fn too_good_to_sell(d: &mut Dice) -> Look {
    let gold = OLD_GILT.toned(d.range(0.98, 1.06), 1.05);
    let rings = Skin::new(skin::stripes, gold, gold).size(1.0).gap(*d.pick(&[5.0, 6.0, 8.0])).at(d.f()).over(ACCENT);
    let vine = if d.chance(0.6) { Skin::new(row, gold, gold).rows(IVY).gap(0.0) } else { Skin::new(row, gold, SALOON_RED.toned(1.3, 1.2)).rows(COINS).gap(2.0) };
    Look { metal: BLACK_PATINA.toned(1.24, 0.9).weave(Weave::Glass), dark: STOVE_BLACK.toned(0.82, 0.8), trim: gold, wood: EBONY, wrap: SALOON_RED.toned(0.9, 1.0), blade: SILVER, accent: SALOON_RED.turned(d.range(-3.0, 9.0)).toned(0.96, 1.05), glow: LAMP, bare: gold, skin: [vine.over(METAL | WOOD), rings], mark: NO_MARK, ..BARE }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::STORIES;
    use crate::{Maker, Piece};

    /// The sixteen of the picture have nothing laid over them that is not in the picture.
    #[test]
    fn those_on_the_sheet_are_plain() {
        for (k, s) in STORIES.iter().enumerate().filter(|s| s.1.maker == Maker::Tarnish && s.1.finish == "tarnish") {
            let l = tarnish(&mut Piece::storied(k, &mut Dice::new(1)).dice("look"));
            assert!(!l.skin[0].is_none() && l.mark.is_some(), "{} would get something out of the book: another number for SHEET", s.name);
        }
    }
}
