//! Hob & Daughters: the smithy at the end of the lane. What it paints with.
//!
//! Off `concept_blunderbust_00`: warm grey steel that goes light on the shoulder, black iron round it, walnut that is nearly red.
//! The rest is what stands about on a farm: carts, churns, crockery, a dower chest, washing on the line, one cow. A thing
//! is painted in one colour and has its fittings in another, and there is one small thing on it that somebody has taken trouble with.

use super::*;
use crate::paint::Facing;

mats! {
    /// what comes out of a village forge: grey, warm, never quite even
    SMITHY "forge steel" [0x2F2724, 0x3C3632, 0x4A423F, 0x5A514E, 0x69615E, 0x7B706B], fall(0.5), grain(1.0), belly(1.0), fleck((0x5E514B, 0.14));
    /// the same, and somebody has been over it with a wet stone
    HOB_RUBBED "rubbed steel" [0x4C4541, 0x5B534F, 0x6A635F, 0x7B746E, 0x8C857F, 0x9C958F], fall(0.55), grain(0.8), belly(1.2), fleck((0x75685F, 0.12)), sheen(0.6);
    /// the skin that iron has when it comes out of the fire
    HOB_FIRE_BLACK "fire black" [0x1B1A18, 0x25231F, 0x302D29, 0x3C3733, 0x48423D, 0x544E48], fall(0.45), grain(0.8), fleck((0x3A332C, 0.12));
    /// (There is another soot; this one is browner.)
    HOB_SOOT "soot and iron" [0x231D1A, 0x2E2723, 0x39312C, 0x463D37, 0x534942, 0x61564E], fall(0.4), grain(0.9), fleck((0x4A3830, 0.14)), sheen(0.2);
    /// what the soot has not got at
    HOB_COAL_GLOW "a coal in the grate" [0x9B200E, 0xAF380A, 0xC24B0F, 0xD0601B, 0xD97A32, 0xE1944B], fall(0.4), grain(0.8), sheen(0.2);
    /// left out in the rain, and rubbed down again with a brick
    BROWNED "browned iron" [0x3B1D14, 0x4B2719, 0x5D321D, 0x6D3D21, 0x7D4C2B, 0x8B5A33], fall(0.4), grain(1.0), clump(2.0), fleck((0x7A4A22, 0.18)), sheen(0.1);
    /// what grows on it if one leaves it any longer
    HOB_MOSS "moss" [0x414D2B, 0x4E5932, 0x5D6639, 0x6C7242, 0x7B7E4F, 0x8B8B5C], fall(0.4), grain(0.9), sheen(0.05);
    /// from the hedge behind the forge, planed on Tuesday
    HOB_NEW_ASH "new ash" [0x885F3A, 0x986E40, 0xA87D46, 0xB68D4F, 0xC19F61, 0xCCB174], fall(0.4), weave(Weave::Grain), sheen(0.15);
    /// a year behind the stove
    HOB_SMOKED_OAK "smoked oak" [0x3B2920, 0x483428, 0x563F30, 0x644B39, 0x725942, 0x81674D], fall(0.4), weave(Weave::Grain), sheen(0.12);
    /// and thirty years beside it
    HOB_BLACK_WALNUT "black walnut" [0x20120E, 0x2B1B15, 0x37241C, 0x432D23, 0x4F372A, 0x5C4132], fall(0.4), weave(Weave::Grain), sheen(0.25);
    /// off the old mare's Sunday harness
    HOB_HARNESS "harness leather" [0x5D2E1B, 0x6E3B21, 0x7F4826, 0x8F562D, 0x9D663A, 0xAA7648], grain(0.8), clump(2.0), sheen(0.2);
    /// cart paint: one coat a year, on top of the last
    HOB_CART_GREEN "cart green" [0x0D3325, 0x17412D, 0x235035, 0x315E3C, 0x446C45, 0x577A4F], fall(0.45), grain(0.6), belly(1.2), sheen(0.3);
    HOB_CART_BLUE "cart blue" [0x132548, 0x16325A, 0x19416D, 0x1C507D, 0x2A5F88, 0x3A6F92], fall(0.45), grain(0.6), belly(1.2), sheen(0.3);
    HOB_CART_YELLOW "cart yellow" [0x97571C, 0xA76619, 0xB67714, 0xC38919, 0xCB9D34, 0xD3B04C], fall(0.45), grain(0.5), sheen(0.3);
    HOB_CART_RED "wheel red" [0x5C0D15, 0x701618, 0x861F19, 0x992D1C, 0xA4442C, 0xAF583D], fall(0.45), grain(0.5), sheen(0.3);
    /// ox blood, skimmed milk and rust: it keeps a barn standing
    HOB_BARN_RED "barn red" [0x4A1212, 0x5C1C17, 0x6D251B, 0x7D3120, 0x89422D, 0x93523A], fall(0.4), grain(0.7), weave(Weave::Grain), sheen(0.12);
    /// and this keeps the flies out of the dairy
    HOB_LIMEWASH "limewash" [0xA0978A, 0xAFA79A, 0xBDB7AB, 0xCCC7BC, 0xDBD7CD, 0xEAE8DF], fall(0.35), grain(0.9), clump(2.2), sheen(0.05);
    /// coal tar, a hand's breadth up from the ground
    HOB_TAR "coal tar" [0x15161A, 0x1D1E22, 0x25262B, 0x2E2F34, 0x37383C, 0x404146], fall(0.4), grain(0.7), sheen(0.35);
    HOB_MILK_PAINT "milk paint" [0xB19B7C, 0xBEAA8C, 0xCCBA9C, 0xD9CAAC, 0xE7DBBD, 0xF5EBCE], fall(0.4), grain(0.5), sheen(0.2);
    /// what one eats off when the vicar comes
    HOB_CROCKERY "crockery" [0xA29282, 0xB0A392, 0xBFB4A3, 0xCEC5B4, 0xDDD6C6, 0xECE8D8], fall(0.6), grain(0.5), belly(0.9), edge(0.6), sheen(0.6);
    HOB_WILLOW "plate blue" [0x1B295A, 0x20366F, 0x244485, 0x295397, 0x39649E, 0x4B74A5], fall(0.5), grain(0.5), sheen(0.5);
    /// an apron, boiled
    HOB_LINEN "linen" [0xA59D96, 0xB4ACA5, 0xC3BCB5, 0xD2CDC6, 0xE2DDD6, 0xF1EEE7], fall(0.4), grain(0.6), sheen(0.05);
    HOB_APRON_RED "apron red" [0x62141C, 0x741E23, 0x87292A, 0x983732, 0xA44A40, 0xAF5C50], fall(0.4), grain(0.4), sheen(0.05);
    HOB_APRON_PINK "apron pink" [0xA35D63, 0xB46C6F, 0xC57C7A, 0xD48D88, 0xDDA299, 0xE6B8AC], fall(0.4), grain(0.4), sheen(0.05);
    /// the blue that is nearly black, behind the tulips
    HOB_CHEST_BLUE "chest paint" [0x0C272F, 0x12323A, 0x1B3D45, 0x274950, 0x36555B, 0x456267], fall(0.4), grain(0.6), sheen(0.25);
    HOB_POPPY "poppy red" [0x80070D, 0x95160B, 0xAC2404, 0xBF3606, 0xC95226, 0xD36A3E], fall(0.4), grain(0.4), sheen(0.2);
    /// ripe, and cut before the rain
    HOB_STRAW "straw" [0x82592E, 0x936A33, 0xA47C39, 0xB38F43, 0xBDA35B, 0xC8B873], fall(0.4), weave(Weave::Grain), sheen(0.1);
    HOB_BRAMBLE "bramble juice" [0x28132D, 0x361B3A, 0x462347, 0x562B53, 0x64365E, 0x734169], fall(0.5), grain(0.6), belly(1.2), sheen(0.35);
    HOB_BERRY "blackberry stain" [0x5A1348, 0x6E1E56, 0x832A64, 0x973872, 0xA64C7E, 0xB4608A], fall(0.4), grain(0.5), sheen(0.3);
    HOB_LEAF "leaf green" [0x194224, 0x295028, 0x3B5F2C, 0x4F6D30, 0x657A3B, 0x7B8847], fall(0.4), grain(0.6), sheen(0.15);
    HOB_HEDGE "hedge green" [0x0D2B1C, 0x173723, 0x224528, 0x31512D, 0x425E34, 0x546A3C], fall(0.4), grain(1.0), clump(2.0), sheen(0.15);
    /// what is on the pump at six in the morning
    HOB_RIME "rime" [0x8FA1B0, 0xA0B1BD, 0xB0C1CA, 0xC2D0D7, 0xD5E0E5, 0xE7F0F3], fall(0.35), grain(0.7), sheen(0.3);
    HOB_COLD_STEEL "cold steel" [0x495362, 0x596473, 0x697683, 0x7A8894, 0x8C9BA5, 0x9EADB7], fall(0.55), grain(0.7), belly(1.2), sheen(0.6);
    /// tinned plate, dented on the off side
    HOB_CHURN "churn tin" [0x636A6F, 0x71797C, 0x7F8889, 0x8F9797, 0x9FA6A4, 0xB0B6B2], fall(0.5), grain(0.6), belly(1.4), edge(0.6), sheen(0.55);
    HOB_DUCK_EGG "duck egg" [0x5A8287, 0x689395, 0x76A3A4, 0x86B4B2, 0x9BC3BF, 0xB0D3CE], fall(0.45), grain(0.5), belly(1.1), edge(0.5), sheen(0.3);
    HOB_PIG_PINK "pig pink" [0xA37074, 0xB57F7E, 0xC68E89, 0xD59F95, 0xDFB2A6, 0xE9C5B8], fall(0.4), grain(0.5), sheen(0.1);
    /// what the good waistcoat is made of
    HOB_TWEED "tweed" [0x584332, 0x644F3B, 0x715C45, 0x7D6A4F, 0x89785A, 0x968665], fall(0.35), weave(Weave::Twill), sheen(0.05);
    HOB_MUSTARD "mustard" [0x744F26, 0x855D26, 0x966B27, 0xA57A2D, 0xB28C3C, 0xBD9E4F], fall(0.4), grain(0.5), sheen(0.05);
    HOB_APRON_BLUE "apron blue" [0x5C7899, 0x6B87A6, 0x7B97B3, 0x8CA7BF, 0xA1B8CA, 0xB6C9D5], fall(0.4), grain(0.4), sheen(0.05);
    /// split willow, soaked, and bent round a handle
    HOB_WICKER "wicker" [0x8A6236, 0x9B733C, 0xAC8442, 0xBB964E, 0xC6A965, 0xD1BC7D], fall(0.35), weave(Weave::Wrap), sheen(0.1);
    /// How hot it was when it went into the water: one sees it on the blade for ever after. Straw is for cutting,
    HOB_TEMPER_STRAW "tempered straw" [0x4D4230, 0x5F5237, 0x71623E, 0x84744A, 0x988759, 0xAC9B6C], fall(0.6), clump(2.4), belly(1.6), sheen(0.6);
    /// plum is for hitting,
    HOB_TEMPER_PLUM "tempered plum" [0x3B2C40, 0x4A394F, 0x5A475F, 0x6B5770, 0x7E6A82, 0x927E95], fall(0.6), clump(2.4), belly(1.6), sheen(0.6);
    /// and blue is because it is pretty.
    HOB_TEMPER_BLUE "tempered blue" [0x26344C, 0x324360, 0x405474, 0x516788, 0x667C9B, 0x7D93AE], fall(0.6), clump(2.4), belly(1.6), sheen(0.6);
    /// never been near a stone, except along the edge
    HOB_SCALE "fire scale" [0x24201E, 0x2F2A27, 0x3B3531, 0x48413C, 0x564E48, 0x655C55], fall(0.5), clump(2.4), belly(1.4);
    HOB_FILED "filed bright" [0x5E5B56, 0x706D67, 0x837F79, 0x96928B, 0xAAA69E, 0xBEBAB1], fall(0.6), clump(2.4), belly(1.6), sheen(0.6);
    /// ribbon, and only once a year
    HOB_SHOW_BLUE "ribbon blue" [0x101949, 0x14245E, 0x163173, 0x193F86, 0x234E90, 0x305E9A], fall(0.5), grain(0.4), belly(1.3), edge(0.5), sheen(0.5);
}

// ------------------------------------------------------------- patterns and marks

// Every row of flowers is drawn three squares high, and under that as rings: what is thinner than three squares has no room for a
// tulip, and somebody who has made a great many of them knows which rings are the tulips.

/// An ear of it, lying down.
const WHEAT: &[&str] = &["1.1.1...", "11111111", "1.1.1...", "1.1.1"];
const HEARTS: &[&str] = &["1.1", "111", ".1.", "11.11"];
/// These lie down as well, or there would be nothing left of the stalk.
const TULIPS: &[&str] = &["..2111", "22211.", "..2111", "2.1.2"];
const DAISIES: &[&str] = &[".1.", "121", ".1.", "121"];
/// They go to the muzzle, and nobody has ever seen one come back.
const HENS_FEET: &[&str] = &["..1", "11.", "..1", "1..1"];
const SHOES: &[&str] = &["1.1", "1.1", "111", "111"];
const LEAVES: &[&str] = &["11....", "222222", "...11.", "12.21"];
const BRIAR: &[&str] = &["..2...", "111111", ".....2", "1.2"];

pub const COAT: Coat = Coat {
    book: &[
        // as every wheelwright's apprentice has to learn it
        Page { name: "lined out", weight: 1.3, least: 0, skin: |l, d| Skin::new(lined, or_plain(l, l.trim), l.accent).size(1.0).gap(*d.pick(&[0.0, 2.0])).at(d.range(0.2, 0.5)).over(METAL | WOOD) },
        Page { name: "wheat ears", weight: 1.3, least: 1, skin: |l, d| few(l, WHEAT, 1.0 + d.below(2) as f32) },
        Page { name: "hearts", weight: 1.1, least: 1, skin: |l, _| few(l, HEARTS, 3.0) },
        Page { name: "tulips", weight: 0.9, least: 2, skin: |l, d| Skin { mats: [or_plain(l, l.accent), or_plain(l, l.trim)], ..few(l, TULIPS, 1.0 + d.below(2) as f32) } },
        Page { name: "a chain of daisies", weight: 1.0, least: 1, skin: |l, _| Skin::new(garland, if l.wood.light() > 0.7 { l.accent } else { HOB_LINEN }, HOB_CART_YELLOW).rows(DAISIES).size(99.0).gap(1.0).over(METAL | WOOD) },
        Page { name: "somebody's hen", weight: 0.9, least: 0, skin: |l, _| Skin { gap: 3.0, size: 99.0, lean: 0.0, ..few(l, HENS_FEET, 9.0) } },
        Page { name: "stitched", weight: 1.2, least: 0, skin: |l, _| Skin::new(stitched, if l.wood.light() < 0.58 { CORD } else { LEATHER }, l.accent).size(2.0).gap(1.0).over(WOOD) },
        Page { name: "horseshoes", weight: 0.9, least: 1, skin: |l, _| Skin { lean: 0.0, ..few(l, SHOES, 4.0) } },
        Page { name: "hooped", weight: 1.2, least: 0, skin: |l, d| Skin::new(hooped, or_plain(l, l.trim), l.trim).size(1.0).gap(*d.pick(&[5.0, 6.0, 8.0])).at(d.f()).over(METAL | WOOD) },
        Page { name: "edged", weight: 1.2, least: 0, skin: |l, _| Skin::new(edged, plain_to_see(l), l.accent).over(METAL | WOOD) },
        Page { name: "trailing leaves", weight: 0.8, least: 3, skin: |l, _| Skin::new(garland, or_plain(l, l.accent), or_plain(l, l.trim)).rows(LEAVES).size(99.0).gap(0.0).over(METAL | WOOD) },
// (or it is somebody else's by Michaelmas)
        Page { name: "painted at the end", weight: 1.0, least: 0, skin: |l, d| Skin::new(tail_end, plain_to_see(l), l.dark).at(d.range(0.10, 0.17)).over(METAL | WOOD) },
        // what the children dance round on the first of May
        Page { name: "maypole", weight: 0.9, least: 1, skin: |l, d| Skin::new(maypole, plain_to_see(l), l.accent).size(2.0).gap(*d.pick(&[3.0, 4.0])).lean(1.0).over(METAL | WOOD) },
        Page { name: "a bit of the tablecloth", weight: 0.8, least: 1, skin: |l, d| Skin::new(skin::chequers, HOB_LINEN, plain_to_see(&Look { metal: HOB_LINEN, ..*l })).size(1.0).gap(0.09).at(d.range(0.5, 0.62)).over(METAL | WOOD) },
    ],
    marks: &[
        Stamp::drawn(&["ee...ee", "e.....e", "ee...ee", ".ee.ee.", "..eee.."]).weight(1.4),
        Stamp::drawn(&["..e..", "e.e.e", ".eee.", "e.e.e", ".eee.", "..d..", "..d.."]),
        Stamp::drawn(&[".w.w.", "wwwww", "wwwww", ".www.", "..w.."]).least(1).weight(1.2),
        Stamp::drawn(&[".v.....", "vwv....", ".wwv.vv", ".wwwww.", "..www..", "..e.e.."]).weight(1.2),
        Stamp::drawn(&["..f..", "f.f.f", ".fwf.", "f.f.f", "..f.."]).least(1),
        Stamp::drawn(&["f.f.f", "e.e.e", "e.e.e", "e.e.e"]).weight(0.8),
        Stamp::drawn(&["e.e..e....ee.", "e.e.e.e.e.e.e", "eee..e....e.e", "e.e.e.ee..e.e", "e.e..ee.e.ee."]).weight(1.3),
        Stamp::number(1, 'g').weight(0.6).on(skin::slot(Slot::Stock)), Stamp::number(2, 'e').weight(1.2), Stamp::words("HOB", 'e').weight(1.1), Stamp::words("NO.1", 'e').weight(0.6), Stamp::words("DAD", 'e').weight(0.4),
    ],
    laid: [8, 20, 45, 70, 90, 0],
    marked: [15, 40, 50, 60, 70, 0],
};
/// Hafts and thin barrels: a square on its corner, whose four sides one sees two at a time.
fn round(q: &Spot) -> bool {
    matches!(q.way, Facing::Upper | Facing::Lower)
}
/// One limb of a bow. It stands on end, and so do the squares on it: how far along it one is says `up`.
fn limb(q: &Spot) -> bool {
    q.slot == Slot::Barrel && q.along < 0.34
}
/// From the handle to where it hurts, 0 .. 1; from the middle of a bow to its tips.
fn far(q: &Spot) -> f32 {
    if limb(q) { (q.up - 0.5).abs() * 2.0 } else { q.along }
}
/// So many of these between two rings, in whatever is the easiest to see.
fn few(l: &Look, rows: &'static [&'static str], many: f32) -> Skin {
    Skin::new(garland, plain_to_see(l), plain_to_see(l)).rows(rows).size(many).gap(2.0).lean(1.0).over(METAL | WOOD)
}
/// A row of flowers: along the shoulder of a barrel, on all four sides of a haft, across whatever is flat and broad enough. No more
/// than `size` of them, in the middle, with a ring at either end if `lean` is anything: what is all flowers is wallpaper. (A
/// stock has a cushion on it, as a rule, just where they would be.)
fn garland(k: &Skin, q: &Spot) -> Ink {
    let (barrel, flat, stem) = (q.slot == Slot::Barrel, q.h > 4, limb(q));
    if q.slot == Slot::Stock || q.h < 2 || q.way == Facing::End || !(barrel || flat || round(q)) || barrel && flat || flat && matches!(q.way, Facing::Top | Facing::Under) {
        return skin::LEAVE;
    }
    let ink = |c: Option<&u8>| match c { Some(b'1') => skin::ONE, Some(b'2') => skin::TWO, _ => skin::LEAVE };
    let (rows, gap, ringed) = (&k.rows[..3], k.gap as i32, k.lean != 0.0 && !flat);
    let (w, long) = (rows[0].len() as i32 + gap, |n: i32| n * (rows[0].len() as i32 + gap) - gap);
    // (between two rings on a haft there is one of them, or one sees gold squares and no heart; `size` 0: the rings and no more)
    let most = if ringed { (k.size as i32).min(1) } else if flat { (k.size as i32).max(1) } else { k.size as i32 };
    let n = ((q.w - if ringed { 6 } else { 2 } + gap) / w).min(most);
    if stem {
        // (one to each length of it, or a bow looks like a caterpillar)
        return match q.u - q.w / 2 { 0 => skin::ONE, 1 if q.w > 4 && k.mats[0].ramp != k.mats[1].ramp => skin::TWO, _ => skin::LEAVE };
    }
    if q.h < 3 || n < 1 || barrel && ringed {
        // the rings, all the way round: on a barrel one lot toward each end, since it has a band of its own in the middle
        let rings = k.rows[3].as_bytes();
        let m = rings.len() as i32;
        let twice = barrel && q.w > 21;
        if flat || q.w < m + 2 {
            return skin::LEAVE;
        }
        let u = if twice && q.u >= q.w / 2 { q.w - 1 - q.u } else { q.u };
        let x = u - if twice { (q.w as f32 * 0.3) as i32 - m / 2 } else if barrel && q.w > 11 { (q.w as f32 * 0.35) as i32 - m / 2 } else { (q.w - m) / 2 };
        return if x < 0 { skin::LEAVE } else { ink(rings.get(x as usize)) };
    }
    let (long, x) = (long(n), q.u - (q.w - long(n)) / 2);
    // (the ring goes all the way round, and the flowers do not)
    if ringed && (x == -2 || x == long + 1) {
        return skin::ONE;
    }
    let y = q.v - (q.h - 3) / 2;
    if !(flat || q.way == Facing::Upper || q.way == Facing::Lower && !barrel) || x < 0 || x >= long || !(0..3).contains(&y) {
        return skin::LEAVE;
    }
    ink(rows[y as usize].as_bytes().get((x % w) as usize))
}
/// One rim of whatever is flat, picked out as one picks out the edge of a tailboard: the upper one, and of a stock the lower. What
/// is round has a ring at either end.
fn edged(_: &Skin, q: &Spot) -> Ink {
    if q.way == Facing::End || q.w < 7 {
        skin::LEAVE
    } else if q.slot == Slot::Barrel || round(q) {
        skin::one(!limb(q) && (q.u == 1 || q.w > 9 && q.u == q.w - 2))
    } else {
        skin::one(q.way == Facing::Side && q.h > 3 && q.v == if q.slot == Slot::Stock { q.h - 1 } else { 0 })
    }
}
/// Rings on what is round, and on the limbs of a bow, and nothing anywhere else.
fn rings(k: &Skin, q: &Spot) -> Ink {
    if (round(q) || limb(q)) && q.w > 4 { skin::stripes(k, q) } else { skin::LEAVE }
}
/// A line, or two, along everything but the head of a hammer: there is something drawn on that already.
fn lined(k: &Skin, q: &Spot) -> Ink {
    if q.slot == Slot::Barrel && q.h > 5 { skin::LEAVE } else { skin::line(k, q) }
}
/// As on a cask: at even distances on whatever is long and round.
fn hooped(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.slot, Slot::Barrel | Slot::Muzzle) || round(q) && q.w > 4 { skin::stripes(k, q) } else { skin::LEAVE }
}
/// Ribbons wound round a pole. Round a barrel, which has eight sides and a will of its own, they go straight.
fn maypole(k: &Skin, q: &Spot) -> Ink {
    if q.slot == Slot::Stock { skin::LEAVE } else if q.slot == Slot::Barrel && q.h < 5 && q.w > 5 && !limb(q) { skin::stripes(&k.lean(0.0), q) } else { rings(k, q) }
}
/// The front half of a handle dipped in paint, so that one finds the thing again in the grass; and a line where it stops. Of a
/// bow the tips.
fn dipped(k: &Skin, q: &Spot) -> Ink {
    let at = if limb(q) { k.at.max(0.55) } else { k.at };
    if !(round(q) || q.slot == Slot::Barrel) || far(q) < at { skin::LEAVE } else if far(q) < at + 0.035 { skin::TWO } else { skin::ONE }
}
/// The other end of it: the butt of a gun, the foot of a haft.
fn tail_end(k: &Skin, q: &Spot) -> Ink {
    if limb(q) || q.along > k.at + 0.03 { skin::LEAVE } else if q.along > k.at { skin::TWO } else { skin::ONE }
}
/// One ring that has not gone out yet, between two of soot: round the handle, and round the barrel.
fn ember(k: &Skin, q: &Spot) -> Ink {
    if !(round(q) || q.slot == Slot::Barrel) || q.w < 7 || q.h > 4 || q.slot == Slot::Frame && q.along > 0.6 {
        return skin::LEAVE;
    }
    match q.u - (q.w as f32 * k.at) as i32 { 0 => skin::ONE, 1 => Ink(1, 1), _ => skin::LEAVE }
}
/// The blue rim of a plate, on whatever is not a plate: along its upper edge, and round it where one length of it ends.
fn rimmed(_: &Skin, q: &Spot) -> Ink {
    let edge = if matches!(q.way, Facing::Lower | Facing::Under) { q.h - 1 } else { 0 };
    skin::one(q.way != Facing::End && q.w > 4 && q.h > 1 && (q.u == 0 || q.h > 2 && q.v == edge && q.way != Facing::Top))
}
/// A board with a frame painted on it, one square in from the edge, and a heart in the middle if there is room. A stock has a cushion
/// where the heart would be, and has to do with a line.
fn panel(k: &Skin, q: &Spot) -> Ink {
    if q.slot == Slot::Stock {
        return skin::line(&k.size(1.0).gap(0.0).at(0.5), q);
    }
    if q.way != Facing::Side || q.w < 7 || q.h < 5 {
        return skin::LEAVE;
    }
    let (x, y) = (q.u.min(q.w - 1 - q.u), q.v.min(q.h - 1 - q.v));
    if x.min(y) == 1 {
        return skin::TWO;
    }
    let (a, b) = (q.u - (q.w - 3) / 2, q.v - (q.h - 3) / 2);
    skin::one(q.w > 8 && q.h > 6 && (0..3).contains(&b) && HEARTS[b as usize].as_bytes().get(a as usize) == Some(&b'1'))
}
/// Red ones, each with a leaf, in rows as on a christening mug.
fn berried(_: &Skin, q: &Spot) -> Ink {
    if q.h < 2 || q.w < 5 || matches!(q.way, Facing::End | Facing::Under) {
        return skin::LEAVE;
    }
    let (row, y) = (q.v / 3, q.v % 3);
    if row * 3 + 1 >= q.h {
        return skin::LEAVE;
    }
    match ((q.u + 4 + 3 * (row & 1)).rem_euclid(6), y) { (0, 1) => skin::ONE, (1, 0) => skin::TWO, _ => skin::LEAVE }
}
/// Dipped as a cottage is, up to a line; a haft stands on its foot, and so has its foot in the tar and not one side of it.
fn tarred(k: &Skin, q: &Spot) -> Ink {
    if round(q) && q.slot == Slot::Frame { skin::one(q.along < 0.3) } else { skin::dip(k, q) }
}
/// Whichever of the two that things are trimmed with is the easier to see on both the iron and the wood.
fn plain_to_see(l: &Look) -> Mat {
    let far = |m: &Mat| m.apart(&l.metal).min(m.apart(&l.wood));
    if far(&l.trim) > far(&l.accent) { l.trim } else { l.accent }
}
/// The one that was asked for, unless one would have to look for it on what it goes on.
fn or_plain(l: &Look, m: Mat) -> Mat {
    if m.apart(&l.metal).min(m.apart(&l.wood)) < 0.11 { plain_to_see(l) } else { m }
}
/// What grows: one cushion of it, from `at` on and `size` long, over everything that looks up, and hanging down a little from there.
fn creeping(k: &Skin, q: &Spot) -> Ink {
    let x = far(q);
    if !(k.at..k.at + k.size).contains(&x) {
        return skin::LEAVE;
    }
    let deep = match q.way { Facing::Top | Facing::Upper => 99, Facing::Side => [1, 2, 3, 2, 1, 2][(q.s.div_euclid(2)).rem_euclid(6) as usize], Facing::Lower => [0, 1, 1, 0][(q.s.div_euclid(2)).rem_euclid(4) as usize], _ => 0 };
    skin::one(q.v < deep)
}
/// White on what looks up, and a hem of it: one square, and here and there two.
fn rimed(_: &Skin, q: &Spot) -> Ink {
    match q.way {
        Facing::Top => Ink(1, 1),
        Facing::Upper | Facing::Side => skin::one(q.v == 0 || q.v == 1 && q.h > 3 && q.s.rem_euclid(5) < 2),
        _ => skin::LEAVE,
    }
}
/// Thin lines both ways, a hand apart: what the good waistcoat has.
fn windowpane(k: &Skin, q: &Spot) -> Ink {
    let n = k.size as i32;
    // (on something short it would only be a cross, and look like a parcel)
    skin::one(q.way != Facing::End && q.w > if round(q) { 4 } else { 7 } && ((q.u + n / 2).rem_euclid(n + 1) == 0 || q.h > 2 && (q.v - q.h / 2).rem_euclid(n) == 0))
}
/// Along the upper and the lower rim of a face: two squares of thread, one of what is under it.
fn stitched(k: &Skin, q: &Spot) -> Ink {
    // (on a haft one seam to a side, and no more)
    if round(q) && q.h == 3 && q.w > 4 && q.slot != Slot::Barrel {
        return skin::one(q.v == 1 && (q.u as f32).rem_euclid(k.size + k.gap) < k.size);
    }
    if q.h < 4 || q.w < 5 || matches!(q.way, Facing::End) {
        return skin::LEAVE;
    }
    skin::one((q.v == 1 || q.v == q.h - 2) && (q.s as f32).rem_euclid(k.size + k.gap) < k.size)
}
/// Bands both ways: where two cross the first colour, where there is one the second, and between them the cloth.
fn gingham(k: &Skin, q: &Spot) -> Ink {
    let n = k.size as i32;
    // (each board has its own piece of it, cut straight)
    match (q.u.div_euclid(n) & 1 == 0, q.v.div_euclid(n) & 1 == 0) { (true, true) => skin::ONE, (false, false) => skin::LEAVE, _ => skin::TWO }
}

// ------------------------------------------------------------- finishes

/// As it comes off the anvil, on a new handle.
pub fn smithy_grey(d: &mut Dice) -> Look {
    Look { metal: HOB_RUBBED.toned(d.range(1.0, 1.1), 1.0), dark: HOB_FIRE_BLACK, trim: SMITHY.toned(0.95, 1.0), wood: *d.pick(&[HOB_NEW_ASH.toned(1.04, 0.72), HOB_NEW_ASH.toned(0.94, 0.8)]), wrap: LEATHER, blade: EDGE, accent: BRASS, glow: LAMP, ..BARE }
}
/// What hangs over the mantelpiece and is taken down for weddings.
pub fn sunday_grey(_: &mut Dice) -> Look {
    Look { metal: SMITHY, dark: IRON, trim: HOB_RUBBED, wood: OILED, wrap: LEATHER, blade: EDGE, accent: BRASS, glow: LAMP, ..BARE }
}
/// Out of the chimney, and one coal came with it.
pub fn soot(d: &mut Dice) -> Look {
    Look { metal: HOB_SOOT.toned(d.range(1.08, 1.2), 1.0), dark: HOB_TAR.toned(0.9, 0.5), trim: HOB_RUBBED, wood: HOB_SMOKED_OAK.toned(0.52, 0.5), wrap: HOB_BARN_RED.weave(Weave::Wrap), blade: HOB_SCALE, accent: HOB_COAL_GLOW, glow: LAMP, skin: [Skin::new(ember, HOB_COAL_GLOW, HOB_COAL_GLOW).at(d.range(0.45, 0.7)).over(WOOD | METAL), Skin::none()], ..BARE }
}
/// A year, or two. Something has begun to grow on it.
pub fn left_in_the_hedge(d: &mut Dice) -> Look {
    let green = Skin::new(creeping, HOB_MOSS, HOB_MOSS).size(d.range(0.22, 0.4)).at(d.range(0.0, 0.55)).over(METAL | WOOD);
    Look { metal: BROWNED.toned(d.range(1.0, 1.12), 1.0), dark: HOB_FIRE_BLACK, trim: HOB_MOSS.toned(1.1, 0.8), wood: DRIFT.toned(d.range(0.92, 1.05), 0.9), wrap: CORD.toned(0.9, 0.9), blade: EDGE_RUST, accent: HOB_LEAF, glow: LAMP, skin: [if d.chance(0.7) { green } else { Skin::none() }, Skin::none()], ..BARE }
}
/// The hay cart: green, with red wheels and a yellow line.
pub fn carters_green(d: &mut Dice) -> Look {
    let lined = Skin::new(skin::line, HOB_CART_YELLOW, HOB_CART_YELLOW).size(1.0).gap(0.0).at(0.3).over(WOOD);
    Look { metal: HOB_FIRE_BLACK.toned(1.25, 1.0), dark: HOB_TAR, trim: HOB_CART_RED, wood: HOB_CART_GREEN.turned(d.range(-8.0, 10.0)).toned(d.range(1.0, 1.1), 1.0), wrap: TAPE, blade: HOB_TEMPER_STRAW, accent: HOB_CART_YELLOW, glow: LAMP, skin: [lined, Skin::none()], ..BARE }
}
/// Silver, cherry and gold. It is a gun; what did they expect from a smith.
pub fn a_wedding_present(d: &mut Dice) -> Look {
    let hearts = Skin::new(garland, GOLD, GOLD).rows(HEARTS).size(3.0).gap(2.0).lean(1.0).over(METAL | WOOD);
    Look { metal: OLD_SILVER.toned(d.range(0.98, 1.05), 0.8), dark: HOB_FIRE_BLACK, trim: GOLD, wood: CHERRY.toned(d.range(0.9, 1.05), 1.1), wrap: HOB_LINEN.weave(Weave::Wrap), blade: SILVER, accent: HOB_APRON_RED, glow: LAMP, skin: [hearts, Skin::none()], ..BARE }
}
/// The good cart, which goes to market: blue, a cream line, red wheels.
pub fn cart_blue(d: &mut Dice) -> Look {
    let lined = Skin::new(skin::line, HOB_MILK_PAINT, HOB_MILK_PAINT).size(1.0).gap(0.0).at(0.25).over(WOOD);
    Look { metal: SMITHY.toned(0.95, 0.8), dark: HOB_TAR, trim: HOB_MILK_PAINT, wood: HOB_CART_BLUE.turned(d.range(-10.0, 8.0)).toned(d.range(1.05, 1.2), 1.0), wrap: HOB_BARN_RED.toned(1.0, 1.1).weave(Weave::Wrap), blade: HOB_FILED, accent: HOB_CART_RED, glow: LAMP, skin: [lined, Skin::none()], ..BARE }
}
/// Red boards, and white wherever two of them meet.
pub fn barn_red(d: &mut Dice) -> Look {
    let white = Skin::new(edged, HOB_LIMEWASH, HOB_LIMEWASH).over(WOOD);
    Look { metal: HOB_FIRE_BLACK.toned(1.3, 0.8), dark: HOB_TAR, trim: HOB_LIMEWASH, wood: HOB_BARN_RED.toned(d.range(1.0, 1.12), 1.05), wrap: LEATHER.toned(0.8, 0.8), blade: EDGE, accent: BRASS, glow: LAMP, skin: [white, Skin::none()], ..BARE }
}
/// The best is not lent out.
pub fn the_second_best_china(d: &mut Dice) -> Look {
    let blue = HOB_WILLOW.turned(d.range(-6.0, 6.0));
    let rim = Skin::new(rimmed, blue, blue).over(METAL | WOOD);
    Look { metal: HOB_CROCKERY, dark: HOB_WILLOW.toned(0.72, 0.8), trim: blue, wood: HOB_CROCKERY.toned(1.02, 0.9), wrap: HOB_WICKER, blade: HOB_TEMPER_BLUE, accent: GOLD, glow: LAMP, skin: [rim, Skin::none()], ..BARE }
}
/// Red and white, two squares to a check. There will be crumbs.
pub fn picnic_cloth(d: &mut Dice) -> Look {
    let (red, pink) = if d.chance(0.6) { (HOB_APRON_RED, HOB_APRON_PINK) } else { (HOB_WILLOW, HOB_APRON_BLUE) };
    let check = Skin::new(gingham, red, pink).size(2.0).gap(0.0).over(WOOD);
    Look { metal: HOB_RUBBED, dark: HOB_FIRE_BLACK, trim: HOB_NEW_ASH.weave(Weave::Plain), wood: HOB_LINEN, wrap: HOB_HARNESS, blade: SILVER, accent: red, glow: LAMP, skin: [check, Skin::none()], ..BARE }
}
/// Tulips, as on the chest that every daughter gets.
pub fn dower_chest(d: &mut Dice) -> Look {
    let flower = *d.pick(&[HOB_POPPY, HOB_POPPY, HOB_CART_YELLOW]);
    let row = Skin::new(garland, flower, HOB_MILK_PAINT).rows(TULIPS).size(0.0).gap(2.0).lean(1.0).over(WOOD | METAL);
    Look { metal: HOB_FIRE_BLACK.toned(1.25, 0.9), dark: HOB_TAR.toned(0.9, 0.8), trim: HOB_MILK_PAINT, wood: HOB_CHEST_BLUE.toned(1.45, 1.3), wrap: HOB_APRON_RED.toned(0.85, 0.9).weave(Weave::Wrap), blade: HOB_FILED, accent: flower, glow: LAMP, skin: [row, Skin::new(panel, flower, HOB_MILK_PAINT).over(WOOD)], ..BARE }
}
/// The last load, with everybody sitting on top of it.
pub fn harvest_home(d: &mut Dice) -> Look {
    let ears = Skin::new(garland, HOB_STRAW.toned(1.12, 1.1), HOB_CART_YELLOW).rows(WHEAT).size(2.0).gap(2.0).lean(1.0).over(METAL);
    Look { metal: HOB_SMOKED_OAK.weave(Weave::Plain).toned(0.82, 1.1), dark: HOB_TAR.toned(0.9, 0.5), trim: HOB_CART_YELLOW, wood: HOB_STRAW.toned(d.range(1.0, 1.08), 1.1), wrap: HOB_HARNESS, blade: HOB_TEMPER_STRAW, accent: HOB_POPPY, glow: LAMP, skin: [ears, Skin::none()], ..BARE }
}
/// Black, purple, and one long green thing that has got in everywhere.
pub fn bramble(d: &mut Dice) -> Look {
    let runner = Skin::new(garland, HOB_LEAF.toned(1.1, 1.2), HOB_BERRY.toned(1.2, 1.1)).rows(BRIAR).size(99.0).gap(0.0).over(METAL | WOOD);
    Look { metal: HOB_FIRE_BLACK.toned(1.1, 0.7), dark: HOB_BRAMBLE.toned(0.72, 0.9), trim: HOB_BERRY.toned(0.92, 0.9).turned(d.range(-14.0, 6.0)), wood: HOB_BRAMBLE.toned(1.1, 1.1), wrap: TAPE, blade: HOB_TEMPER_PLUM, accent: HOB_LEAF.toned(1.2, 1.2), glow: LAMP, skin: [runner, Skin::none()], ..BARE }
}
/// White on every edge that looks up, and blue below it.
pub fn first_frost(d: &mut Dice) -> Look {
    let rime = Skin::new(rimed, HOB_RIME, HOB_RIME).over(METAL | WOOD | TRIM);
    Look { metal: HOB_COLD_STEEL.toned(d.range(0.8, 0.9), 1.3), dark: HOB_CHEST_BLUE.toned(0.8, 0.8), trim: HOB_CHEST_BLUE.toned(1.3, 0.8), wood: HOB_CART_BLUE.toned(0.9, 0.6).weave(Weave::Grain), wrap: LEATHER.toned(0.75, 0.6), blade: SILVER, accent: HOB_RIME, glow: LAMP, skin: [rime, Skin::none()], ..BARE }
}
/// Two blue bands, so that it comes back to the right dairy.
pub fn milk_churn(d: &mut Dice) -> Look {
    let bands = Skin::new(skin::regimental, HOB_CART_BLUE.toned(1.1, 1.0), HOB_CHURN).size(3.0).gap(*d.pick(&[8.0, 10.0])).at(d.f()).over(METAL);
    Look { metal: HOB_CHURN, dark: HOB_FIRE_BLACK, trim: HOB_CART_BLUE.toned(1.05, 1.0), wood: HOB_LIMEWASH.toned(0.98, 1.3).weave(Weave::Grain), wrap: LEATHER, blade: HOB_FILED, accent: HOB_LINEN, glow: LAMP, skin: [bands, Skin::new(rings, HOB_CART_BLUE.toned(1.1, 1.0), HOB_CHURN).size(2.0).gap(8.0).over(WOOD)], ..BARE }
}
/// He let nobody touch it, and then he was dead and everybody did.
pub fn grandfathers(d: &mut Dice) -> Look {
    Look { metal: BLUED.toned(d.range(1.0, 1.1), 0.8), dark: HOB_FIRE_BLACK.toned(0.82, 1.0), trim: OLD_SILVER, wood: HOB_BLACK_WALNUT.toned(1.05, 1.1), wrap: HOB_BLACK_WALNUT.weave(Weave::Check), blade: SILVER, accent: GOLD.toned(0.9, 0.9), glow: LAMP, skin: [Skin::new(rings, OLD_SILVER, OLD_SILVER).size(1.0).gap(9.0).over(WOOD), Skin::none()], ..BARE }
}
/// Green all over, and red where the birds have not been yet.
pub fn hips_and_haws(d: &mut Dice) -> Look {
    let berries = Skin::new(berried, HOB_POPPY.toned(1.08, 1.1), HOB_LEAF.toned(d.range(1.35, 1.5), 1.1)).over(METAL | WOOD);
    Look { metal: HOB_HEDGE.toned(0.95, 1.0), dark: HOB_FIRE_BLACK, trim: BROWNED.toned(1.1, 1.0), wood: HOB_LEAF.toned(1.04, 0.9), wrap: HOB_HARNESS, blade: HOB_SCALE, accent: HOB_POPPY, glow: LAMP, skin: [berries, Skin::none()], ..BARE }
}
/// White above, tar below: the same bucket as the cottage.
pub fn whitewashed(d: &mut Dice) -> Look {
    let foot = Skin::new(tarred, HOB_TAR, HOB_TAR).at(d.range(0.34, 0.50)).over(METAL | WOOD);
    Look { metal: HOB_LIMEWASH, dark: HOB_TAR, trim: HOB_FIRE_BLACK.toned(1.35, 1.0), wood: HOB_LIMEWASH.toned(0.94, 1.1).weave(Weave::Grain), wrap: CORD, blade: EDGE, accent: HOB_CART_BLUE.toned(1.2, 1.0), glow: LAMP, skin: [foot, Skin::none()], ..BARE }
}
/// Four things that were left over, and all four of them were paint.
pub fn whatever_was_in_the_shed(d: &mut Dice) -> Look {
    let (a, b, c) = *d.pick(&[(HOB_CART_BLUE.toned(1.2, 0.9), HOB_BARN_RED, HOB_CART_YELLOW), (HOB_LEAF, HOB_SMOKED_OAK, HOB_APRON_PINK), (BROWNED, HOB_CART_GREEN.toned(1.1, 1.0), HOB_MILK_PAINT), (HOB_MUSTARD, HOB_CART_BLUE.toned(1.1, 0.9), HOB_LIMEWASH)]);
    Look { metal: a, dark: HOB_FIRE_BLACK, trim: c, wood: b, wrap: CORD, blade: EDGE_RUST, accent: HOB_RUBBED, glow: LAMP, skin: [Skin::new(dipped, a, c).at(d.range(0.3, 0.5)).over(WOOD), Skin::none()], ..BARE }
}
/// Black and white, and pink underneath. She is called Duchess.
pub fn heifer(d: &mut Dice) -> Look {
    let coat = Skin::new(skin::camo, HOB_TAR.toned(1.0, 0.4), HOB_TAR.toned(1.0, 0.4)).size(d.range(5.0, 7.0)).gap(d.range(0.4, 0.62)).over(METAL | WOOD);
    Look { metal: HOB_LINEN, dark: HOB_TAR, trim: HOB_PIG_PINK, wood: HOB_LINEN.toned(0.97, 1.0), wrap: HOB_HARNESS, blade: EDGE_DARK, accent: BRASS, glow: LAMP, skin: [coat, Skin::none()], ..BARE }
}
/// The colour of the pantry door, and what is behind it.
pub fn duck_egg(d: &mut Dice) -> Look {
    let other = *d.pick(&[HOB_MILK_PAINT, HOB_MILK_PAINT, HOB_NEW_ASH.weave(Weave::Plain)]);
    let egg = HOB_DUCK_EGG.turned(d.range(-14.0, 14.0));
    Look { metal: egg, dark: HOB_FIRE_BLACK.toned(1.2, 1.0), trim: other, wood: CHERRY.toned(0.8, 0.9), wrap: LEATHER, blade: HOB_FILED, accent: HOB_CART_RED, glow: LAMP, skin: [Skin::new(dipped, egg, other).at(0.36).over(WOOD), Skin::none()], ..BARE }
}
/// Mustard and brown, checked, with one button missing.
pub fn the_good_waistcoat(d: &mut Dice) -> Look {
    let check = Skin::new(windowpane, *d.pick(&[HOB_MUSTARD.toned(1.1, 1.1), HOB_APRON_RED, HOB_LINEN]), HOB_MUSTARD).size(5.0).over(WOOD);
    Look { metal: HOB_FIRE_BLACK.toned(1.25, 1.0), dark: HOB_TAR, trim: BRASS, wood: HOB_TWEED.weave(Weave::Plain), wrap: HOB_BRAMBLE.toned(1.2, 1.1).weave(Weave::Wrap), blade: HOB_TEMPER_STRAW, accent: HOB_MUSTARD.toned(1.15, 1.1), glow: LAMP, skin: [check, Skin::none()], ..BARE }
}
/// Blue ribbon, gold letters. The marrow was enormous.
pub fn first_prize(d: &mut Dice) -> Look {
    let gold = GOLD.toned(1.05, 1.0);
    let rim = Skin::new(edged, gold, gold).over(METAL | WOOD);
    Look { metal: HOB_SHOW_BLUE.toned(d.range(1.0, 1.12), 1.0), dark: HOB_TAR, trim: gold, wood: HOB_LINEN, wrap: HOB_SHOW_BLUE.toned(0.9, 1.0).weave(Weave::Wrap), blade: SILVER, accent: HOB_APRON_RED.toned(1.1, 1.2), glow: LAMP, skin: [rim, Skin::new(dipped, HOB_SHOW_BLUE.toned(1.05, 1.0), gold).at(0.4).over(WOOD)], ..BARE }
}
/// She took a winter over it. Every ear of it is gold, and let in with a needle.
pub fn what_the_eldest_made(d: &mut Dice) -> Look {
    let gold = GOLD.toned(d.range(0.98, 1.08), 1.0);
    let ears = Skin::new(garland, gold, gold).rows(*d.pick(&[WHEAT, WHEAT, HEARTS])).size(0.0).gap(1.0).lean(1.0).over(METAL | WOOD);
    Look { metal: HOB_TAR.toned(1.55, 1.7), dark: HOB_FIRE_BLACK.toned(0.8, 0.8), trim: gold, wood: HOB_BLACK_WALNUT.toned(1.45, 1.45), wrap: HOB_CART_GREEN.toned(0.95, 0.9).weave(Weave::Rope), blade: HOB_TEMPER_BLUE, accent: HOB_CROCKERY, glow: LAMP, skin: [ears, Skin::new(skin::line, gold, gold).size(1.0).gap(0.0).at(0.5).over(WOOD).only(skin::slot(Slot::Stock) | skin::slot(Slot::Under))], ..BARE }
}
