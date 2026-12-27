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
    /// ribbon, and only once a year
    HOB_SHOW_BLUE "ribbon blue" [0x101949, 0x14245E, 0x163173, 0x193F86, 0x234E90, 0x305E9A], fall(0.5), grain(0.4), belly(1.3), edge(0.5), sheen(0.5);
}

// ------------------------------------------------------------- patterns and marks

/// An ear of it, lying down.
const WHEAT: &[&str] = &["3.3.3...", ".3.3.311", "3.3.3..."];
const HEARTS: &[&str] = &["1.1", "111", ".1."];
const BIG_HEART: &[&str] = &[".1.1.", "11111", ".111.", "..1.."];
const TULIP: &[&str] = &["1.1.1", "11111", ".111.", "2.2.2", ".222."];
const DAISIES: &[&str] = &[".3...", "32322", ".3..."];
/// They go to the muzzle, and nobody has ever seen one come back.
const HENS_FEET: &[&str] = &["..1", "11.", "..1"];
const SHOES: &[&str] = &["1..1", "1..1", ".11."];
const LEAVES: &[&str] = &["1...1.", ".1111.", "..1..1"];
const BRIAR: &[&str] = &["1..2..", ".11.11", "2..1.."];
const PLATE_RIM: &[&str] = &["..1..", ".121.", "1...1"];

pub const COAT: Coat = Coat {
    book: &[
        // as every wheelwright's apprentice has to learn it
        Page { name: "lined out", weight: 1.4, least: 0, skin: |l, d| Skin::new(skin::line, l.trim, l.accent).size(1.0).gap(*d.pick(&[0.0, 2.0])).at(d.range(0.2, 0.5)).over(METAL | WOOD) },
        Page { name: "wheat ears", weight: 1.4, least: 1, skin: |l, _| Skin::new(garland, l.accent, l.accent).rows(WHEAT).gap(2.0).over(METAL | WOOD) },
        Page { name: "hearts", weight: 1.1, least: 1, skin: |l, _| Skin::new(garland, l.accent, l.accent).rows(HEARTS).gap(2.0).over(METAL | WOOD) },
        Page { name: "tulips", weight: 0.8, least: 2, skin: |l, _| Skin::new(garland, l.accent, l.trim).rows(TULIP).gap(2.0).over(METAL | WOOD) },
        Page { name: "a chain of daisies", weight: 1.0, least: 1, skin: |l, _| Skin::new(garland, HOB_LINEN, l.accent).rows(DAISIES).over(METAL | WOOD) },
        Page { name: "somebody's hen", weight: 0.9, least: 0, skin: |l, _| Skin::new(garland, l.trim, l.trim).rows(HENS_FEET).gap(3.0).over(METAL | WOOD) },
        Page { name: "stitched", weight: 1.2, least: 0, skin: |l, _| Skin::new(stitched, l.trim, l.accent).size(2.0).gap(1.0).over(WOOD) },
        Page { name: "horseshoes", weight: 0.9, least: 1, skin: |l, _| Skin::new(garland, l.trim, l.accent).rows(SHOES).gap(3.0).over(METAL | WOOD) },
        Page { name: "hooped", weight: 1.2, least: 0, skin: |l, d| Skin::new(skin::stripes, l.trim, l.trim).size(1.0).gap(*d.pick(&[5.0, 6.0, 8.0])).at(d.f()).over(METAL | WOOD).only(skin::slot(Slot::Barrel) | skin::slot(Slot::Muzzle)) },
        Page { name: "cart corners", weight: 1.1, least: 0, skin: |l, d| Skin::new(skin::corners, l.trim, l.accent).size(d.range(2.0, 4.0)).over(METAL | WOOD) },
        Page { name: "trailing leaves", weight: 0.8, least: 3, skin: |l, _| Skin::new(garland, l.accent, l.trim).rows(LEAVES).over(METAL | WOOD) },
        Page { name: "a clean apron", weight: 0.6, least: 2, skin: |l, d| Skin::new(gingham, l.accent, HOB_LINEN).size(2.0).gap(0.16).at(d.range(0.05, 0.2)).over(METAL | WOOD) },
    ],
    marks: &[
        Stamp::drawn(&["ee...ee", "e.....e", "ee...ee", ".ee.ee.", "..eee.."]).weight(1.4),
        Stamp::drawn(&["..e..", "e.e.e", ".eee.", "e.e.e", ".eee.", "..d..", "..d.."]),
        Stamp::drawn(&[".w.w.", "wwwww", "wwwww", ".www.", "..w.."]).least(1).weight(1.2),
        Stamp::drawn(&[".v.....", "vwv....", ".wwv.vv", ".wwwww.", "..www..", "..e.e.."]).weight(1.2),
        Stamp::drawn(&[".ff.ff.", ".ffwff.", "..www..", ".ffwff.", ".ff.ff."]).least(1),
        Stamp::drawn(&["f.f.f", "e.e.e", "e.e.e", "e.e.e"]).weight(0.8),
        Stamp::drawn(&["e.e..e....ee.", "e.e.e.e.e.e.e", "eee..e....e.e", "e.e.e.ee..e.e", "e.e..ee.e.ee."]).weight(1.3),
        Stamp::number(1, 'g').weight(0.6).on(skin::slot(Slot::Stock)), Stamp::number(2, 'e').weight(1.2), Stamp::words("HOB", 'e').weight(1.1), Stamp::words("NO.1", 'e').weight(0.6), Stamp::words("DAD", 'e').weight(0.4),
    ],
    laid: [8, 20, 45, 70, 90, 0],
    marked: [15, 40, 50, 60, 70, 0],
};
/// A `frieze`; and where something is too narrow for it, a nail with a bright head every five squares, so that it is seen to go on.
fn garland(k: &Skin, q: &Spot) -> Ink {
    if q.h > k.rows.len() as i32 {
        return skin::frieze(k, q);
    }
    let from = (q.w - 1) % 5 / 2;
    skin::one(q.h > 2 && q.w > 7 && q.v == (q.h - 1) / 2 && q.u >= from.max(1) && q.u < q.w - 1 && (q.u - from) % 5 == 0 && !matches!(q.way, Facing::End | Facing::Under))
}
/// What grows: it hangs from the upper edges in tufts, three squares long, and leaves as much alone as it takes.
fn creeping(k: &Skin, q: &Spot) -> Ink {
    let tuft = q.luck(q.s.div_euclid(3), q.t.div_euclid(3) * matches!(q.way, Facing::Top) as i32);
    let deep = match q.way { _ if tuft > k.at => 0, Facing::Top => 99, Facing::Under | Facing::Lower | Facing::End => 0, _ => 1 + (q.luck(q.s, 23) * k.size) as i32 };
    skin::one(q.v < deep)
}
/// Thin lines both ways, a hand apart: what the good waistcoat has.
fn windowpane(k: &Skin, q: &Spot) -> Ink {
    let n = k.size as i32;
    skin::one(q.s.rem_euclid(n + 2) == 0 || q.t.rem_euclid(n) == 0)
}
/// Along the upper and the lower rim of a face: two squares of thread, one of what is under it.
fn stitched(k: &Skin, q: &Spot) -> Ink {
    if q.h < 4 || q.w < 5 || matches!(q.way, Facing::End) {
        return skin::LEAVE;
    }
    skin::one((q.v == 1 || q.v == q.h - 2) && (q.s as f32).rem_euclid(k.size + k.gap) < k.size)
}
/// Bands both ways: where two cross the first colour, where there is one the second, and between them the cloth. With a `gap`
/// only over so much of the length from `at` on, as if somebody had tied it round.
fn gingham(k: &Skin, q: &Spot) -> Ink {
    if k.gap > 0.0 && !(k.at..k.at + k.gap).contains(&q.along) {
        return skin::LEAVE;
    }
    let n = k.size as i32;
    match (q.s.div_euclid(n) & 1 == 0, q.t.div_euclid(n) & 1 == 0) { (true, true) => skin::ONE, (false, false) if k.gap == 0.0 => skin::LEAVE, _ => skin::TWO }
}

// ------------------------------------------------------------- finishes

/// As it comes off the anvil, on a new handle.
pub fn smithy_grey(d: &mut Dice) -> Look {
    Look { metal: HOB_RUBBED.toned(d.range(1.0, 1.1), 1.0), dark: HOB_FIRE_BLACK, trim: SMITHY.toned(0.95, 1.0), wood: *d.pick(&[HOB_NEW_ASH.toned(1.04, 0.72), HOB_NEW_ASH.toned(0.94, 0.8)]), wrap: LEATHER, blade: EDGE, accent: BRASS, glow: LAMP, ..BARE }
}
/// What hangs over the mantelpiece and is taken down for weddings.
pub fn sunday_grey(_: &mut Dice) -> Look {
    Look { metal: SMITHY, dark: IRON, trim: SMITHY.toned(0.8, 1.0), wood: OILED, wrap: LEATHER, blade: EDGE, accent: BRASS, glow: LAMP, ..BARE }
}
/// Out of the chimney, and one coal came with it.
pub fn soot(d: &mut Dice) -> Look {
    Look { metal: HOB_SOOT.toned(d.range(1.08, 1.2), 1.0), dark: HOB_TAR.toned(0.9, 0.5), trim: HOB_RUBBED, wood: HOB_SMOKED_OAK.toned(0.52, 0.5), wrap: HOB_BARN_RED.weave(Weave::Wrap), blade: EDGE, accent: HOB_COAL_GLOW, glow: LAMP, ..BARE }
}
/// A year, or two. Something has begun to grow on it.
pub fn left_in_the_hedge(d: &mut Dice) -> Look {
    let green = Skin::new(creeping, HOB_MOSS, HOB_MOSS).size(d.range(1.6, 2.8)).at(d.range(0.3, 0.5)).over(METAL | WOOD);
    Look { metal: BROWNED.toned(d.range(1.0, 1.12), 1.0), dark: HOB_FIRE_BLACK, trim: HOB_MOSS.toned(1.1, 0.8), wood: DRIFT.toned(d.range(0.92, 1.05), 0.9), wrap: CORD.toned(0.9, 0.9), blade: EDGE_RUST, accent: HOB_LEAF, glow: LAMP, skin: [if d.chance(0.7) { green } else { Skin::none() }, Skin::none()], ..BARE }
}
/// The hay cart: green, with red wheels and a yellow line.
pub fn carters_green(d: &mut Dice) -> Look {
    let lined = Skin::new(skin::line, HOB_CART_YELLOW, HOB_CART_YELLOW).size(1.0).gap(0.0).at(0.3).over(WOOD);
    Look { metal: HOB_FIRE_BLACK.toned(1.25, 1.0), dark: HOB_TAR, trim: HOB_CART_RED, wood: HOB_CART_GREEN.turned(d.range(-8.0, 10.0)).toned(d.range(1.0, 1.1), 1.0), wrap: HOB_HARNESS, blade: EDGE, accent: HOB_CART_YELLOW, glow: LAMP, skin: [lined, Skin::none()], ..BARE }
}
/// Silver, cherry and gold. It is a gun; what did they expect from a smith.
pub fn a_wedding_present(d: &mut Dice) -> Look {
    let hearts = Skin::new(garland, GOLD, GOLD).rows(BIG_HEART).gap(3.0).over(METAL | WOOD);
    Look { metal: OLD_SILVER.toned(d.range(0.98, 1.05), 0.8), dark: HOB_FIRE_BLACK, trim: GOLD, wood: CHERRY.toned(d.range(0.9, 1.05), 1.1), wrap: HOB_LINEN.weave(Weave::Wrap), blade: SILVER, accent: HOB_APRON_RED, glow: LAMP, skin: [hearts, Skin::none()], ..BARE }
}
/// The good cart, which goes to market: blue, a cream line, red wheels.
pub fn cart_blue(d: &mut Dice) -> Look {
    let lined = Skin::new(skin::line, HOB_MILK_PAINT, HOB_MILK_PAINT).size(1.0).gap(0.0).at(0.25).over(WOOD);
    Look { metal: SMITHY.toned(0.95, 0.8), dark: HOB_TAR, trim: HOB_MILK_PAINT, wood: HOB_CART_BLUE.turned(d.range(-10.0, 8.0)).toned(d.range(1.05, 1.2), 1.0), wrap: HOB_HARNESS, blade: EDGE, accent: HOB_CART_RED, glow: LAMP, skin: [lined, Skin::none()], ..BARE }
}
pub fn barn_red(d: &mut Dice) -> Look {
    Look { metal: HOB_FIRE_BLACK.toned(1.3, 0.8), dark: HOB_TAR, trim: HOB_LIMEWASH, wood: HOB_BARN_RED.toned(d.range(1.0, 1.12), 1.05), wrap: LEATHER.toned(0.8, 0.8), blade: EDGE, accent: BRASS, glow: LAMP, ..BARE }
}
/// The best is not lent out.
pub fn the_second_best_china(d: &mut Dice) -> Look {
    let blue = HOB_WILLOW.turned(d.range(-6.0, 6.0));
    let rim = Skin::new(garland, blue, blue).rows(*d.pick(&[PLATE_RIM, DAISIES, LEAVES])).gap(1.0).over(METAL | WOOD);
    Look { metal: HOB_CROCKERY, dark: HOB_WILLOW.toned(0.72, 0.8), trim: blue, wood: HOB_CROCKERY.toned(1.02, 0.9), wrap: HOB_HARNESS, blade: SILVER, accent: GOLD, glow: LAMP, skin: [rim, Skin::none()], ..BARE }
}
/// Red and white, two squares to a check. There will be crumbs.
pub fn picnic_cloth(d: &mut Dice) -> Look {
    let (red, pink) = if d.chance(0.6) { (HOB_APRON_RED, HOB_APRON_PINK) } else { (HOB_WILLOW, SLATE.turned(-20.0).toned(1.15, 1.6)) };
    let check = Skin::new(gingham, red, pink).size(2.0).gap(0.0).over(WOOD);
    Look { metal: HOB_RUBBED, dark: HOB_FIRE_BLACK, trim: HOB_NEW_ASH.weave(Weave::Plain), wood: HOB_LINEN, wrap: HOB_HARNESS, blade: EDGE, accent: red, glow: LAMP, skin: [check, Skin::none()], ..BARE }
}
/// Tulips, as on the chest that every daughter gets.
pub fn dower_chest(d: &mut Dice) -> Look {
    let flower = *d.pick(&[HOB_POPPY, HOB_POPPY, HOB_CART_YELLOW]);
    let row = Skin::new(garland, flower, HOB_MILK_PAINT).rows(*d.pick(&[TULIP, TULIP, BIG_HEART])).gap(2.0).over(WOOD | METAL);
    Look { metal: HOB_CHEST_BLUE.toned(0.95, 1.0), dark: HOB_FIRE_BLACK.toned(0.9, 1.0), trim: HOB_MILK_PAINT, wood: HOB_CHEST_BLUE.toned(1.25, 1.2), wrap: LEATHER, blade: EDGE, accent: flower, glow: LAMP, skin: [row, Skin::none()], ..BARE }
}
/// The last load, with everybody sitting on top of it.
pub fn harvest_home(d: &mut Dice) -> Look {
    let ears = Skin::new(garland, HOB_STRAW.toned(1.12, 1.1), HOB_CART_YELLOW).rows(WHEAT).gap(2.0).over(METAL);
    Look { metal: HOB_SMOKED_OAK.weave(Weave::Plain).toned(0.82, 1.1), dark: HOB_TAR.toned(0.9, 0.5), trim: HOB_CART_YELLOW, wood: HOB_STRAW.toned(d.range(1.0, 1.08), 1.1), wrap: HOB_HARNESS, blade: EDGE, accent: HOB_POPPY, glow: LAMP, skin: [ears, Skin::none()], ..BARE }
}
/// Black, purple, and one long green thing that has got in everywhere.
pub fn bramble(d: &mut Dice) -> Look {
    let runner = Skin::new(garland, HOB_LEAF.toned(1.1, 1.2), HOB_BERRY.toned(1.2, 1.1)).rows(BRIAR).over(METAL | WOOD);
    Look { metal: HOB_FIRE_BLACK.toned(1.1, 0.7), dark: HOB_BRAMBLE.toned(0.72, 0.9), trim: HOB_BERRY.turned(d.range(-14.0, 6.0)), wood: HOB_BRAMBLE.toned(1.1, 1.1), wrap: TAPE, blade: EDGE_DARK, accent: HOB_LEAF.toned(1.2, 1.2), glow: LAMP, skin: [runner, Skin::none()], ..BARE }
}
/// White on every edge that looks up, and blue below it.
pub fn first_frost(d: &mut Dice) -> Look {
    let rime = Skin::new(skin::frost, HOB_RIME, HOB_RIME).size(d.range(2.4, 3.6)).over(METAL | WOOD | DARK | TRIM);
    Look { metal: HOB_COLD_STEEL, dark: HOB_CHEST_BLUE.toned(0.8, 0.8), trim: HOB_CHEST_BLUE.toned(1.3, 0.8), wood: HOB_CART_BLUE.toned(0.9, 0.6).weave(Weave::Grain), wrap: LEATHER.toned(0.75, 0.6), blade: SILVER, accent: HOB_RIME, glow: LAMP, skin: [rime, Skin::none()], ..BARE }
}
/// Two blue bands, so that it comes back to the right dairy.
pub fn milk_churn(d: &mut Dice) -> Look {
    let bands = Skin::new(skin::regimental, HOB_CART_BLUE.toned(1.1, 1.0), HOB_CHURN).size(3.0).gap(*d.pick(&[8.0, 10.0])).at(d.f()).over(METAL);
    Look { metal: HOB_CHURN, dark: HOB_FIRE_BLACK, trim: HOB_CART_BLUE.toned(1.05, 1.0), wood: *d.pick(&[HOB_NEW_ASH.toned(1.08, 0.7), HOB_CART_BLUE.toned(1.1, 1.0)]), wrap: LEATHER, blade: EDGE, accent: HOB_LINEN, glow: LAMP, skin: [bands, Skin::none()], ..BARE }
}
/// He let nobody touch it, and then he was dead and everybody did.
pub fn grandfathers(d: &mut Dice) -> Look {
    Look { metal: BLUED.toned(d.range(1.0, 1.1), 0.8), dark: HOB_FIRE_BLACK.toned(0.9, 1.0), trim: OLD_SILVER, wood: HOB_BLACK_WALNUT.toned(1.05, 1.1), wrap: HOB_BLACK_WALNUT.weave(Weave::Check), blade: SILVER, accent: OLD_SILVER.toned(1.1, 0.8), glow: LAMP, ..BARE }
}
/// Green all over, and red where the birds have not been yet.
pub fn hips_and_haws(d: &mut Dice) -> Look {
    let berries = Skin::new(skin::strewn, HOB_POPPY, HOB_POPPY).rows(&["31", "11"]).size(2.0).gap(d.range(3.0, 5.0)).at(0.75).over(METAL | WOOD);
    Look { metal: HOB_HEDGE.toned(0.95, 1.0), dark: HOB_FIRE_BLACK, trim: BROWNED.toned(1.1, 1.0), wood: HOB_LEAF.toned(1.0, 0.9), wrap: HOB_HARNESS, blade: EDGE, accent: HOB_POPPY, glow: LAMP, skin: [berries, Skin::none()], ..BARE }
}
/// White above, tar below: the same bucket as the cottage.
pub fn whitewashed(d: &mut Dice) -> Look {
    let foot = Skin::new(skin::dip, HOB_TAR, HOB_TAR).at(d.range(0.34, 0.50)).over(METAL | WOOD);
    Look { metal: HOB_LIMEWASH, dark: HOB_TAR, trim: HOB_FIRE_BLACK.toned(1.35, 1.0), wood: HOB_LIMEWASH.toned(0.94, 1.1).weave(Weave::Grain), wrap: CORD, blade: EDGE, accent: HOB_CART_BLUE.toned(1.2, 1.0), glow: LAMP, skin: [foot, Skin::none()], ..BARE }
}
/// Four things that were left over, and all four of them were paint.
pub fn whatever_was_in_the_shed(d: &mut Dice) -> Look {
    let (a, b, c) = *d.pick(&[(HOB_CART_BLUE.toned(1.2, 0.9), HOB_BARN_RED, HOB_CART_YELLOW), (HOB_LEAF, HOB_SMOKED_OAK, HOB_APRON_PINK), (BROWNED, HOB_CART_GREEN.toned(1.1, 1.0), HOB_MILK_PAINT), (HOB_MUSTARD, HOB_CART_BLUE.toned(1.1, 0.9), HOB_LIMEWASH)]);
    Look { metal: a, dark: HOB_FIRE_BLACK, trim: c, wood: b, wrap: CORD, blade: EDGE_RUST, accent: HOB_RUBBED, glow: LAMP, ..BARE }
}
/// Black and white, and pink underneath. She is called Duchess.
pub fn heifer(d: &mut Dice) -> Look {
    let coat = Skin::new(skin::camo, HOB_TAR.toned(1.0, 0.4), HOB_TAR.toned(1.0, 0.4)).size(d.range(5.0, 7.0)).gap(d.range(0.4, 0.62)).over(METAL | WOOD);
    Look { metal: HOB_LINEN, dark: HOB_TAR, trim: HOB_PIG_PINK, wood: HOB_LINEN.toned(0.97, 1.0), wrap: HOB_HARNESS, blade: EDGE, accent: BRASS, glow: LAMP, skin: [coat, Skin::none()], ..BARE }
}
/// The colour of the pantry door, and what is behind it.
pub fn duck_egg(d: &mut Dice) -> Look {
    let other = *d.pick(&[HOB_MILK_PAINT, HOB_MILK_PAINT, HOB_NEW_ASH.weave(Weave::Plain)]);
    Look { metal: HOB_DUCK_EGG.turned(d.range(-14.0, 14.0)), dark: HOB_FIRE_BLACK.toned(1.2, 1.0), trim: other, wood: CHERRY.toned(0.8, 0.9), wrap: LEATHER, blade: EDGE, accent: HOB_CART_RED, glow: LAMP, ..BARE }
}
/// Mustard and brown, checked, with one button missing.
pub fn the_good_waistcoat(d: &mut Dice) -> Look {
    let check = Skin::new(windowpane, *d.pick(&[HOB_MUSTARD.toned(1.1, 1.1), HOB_APRON_RED, HOB_LINEN]), HOB_MUSTARD).size(4.0).over(WOOD);
    Look { metal: HOB_FIRE_BLACK.toned(1.25, 1.0), dark: HOB_TAR, trim: BRASS, wood: HOB_TWEED.weave(Weave::Plain), wrap: LEATHER, blade: EDGE, accent: HOB_MUSTARD.toned(1.15, 1.1), glow: LAMP, skin: [check, Skin::none()], ..BARE }
}
/// Blue ribbon, gold letters. The marrow was enormous.
pub fn first_prize(d: &mut Dice) -> Look {
    let gold = GOLD.toned(1.05, 1.0);
    let edged = Skin::new(skin::corners, gold, gold).size(3.0).over(METAL | WOOD);
    Look { metal: HOB_SHOW_BLUE.toned(d.range(1.0, 1.12), 1.0), dark: HOB_TAR, trim: gold, wood: HOB_LINEN, wrap: HOB_SHOW_BLUE.toned(0.9, 1.0).weave(Weave::Wrap), blade: SILVER, accent: HOB_APRON_RED.toned(1.1, 1.2), glow: LAMP, skin: [edged, Skin::none()], ..BARE }
}
/// She took a winter over it. Every ear of it is gold, and let in with a needle.
pub fn what_the_eldest_made(d: &mut Dice) -> Look {
    let gold = GOLD.toned(d.range(0.98, 1.08), 1.0);
    let ears = Skin::new(garland, gold, gold).rows(*d.pick(&[WHEAT, WHEAT, LEAVES])).gap(1.0).over(METAL | WOOD);
    Look { metal: HOB_FIRE_BLACK.toned(1.2, 0.8), dark: HOB_TAR.toned(0.9, 0.6), trim: gold, wood: HOB_BLACK_WALNUT.toned(1.35, 1.35), wrap: HOB_HARNESS.weave(Weave::Rope), blade: SILVER, accent: HOB_CROCKERY, glow: LAMP, skin: [ears, Skin::none()], ..BARE }
}
