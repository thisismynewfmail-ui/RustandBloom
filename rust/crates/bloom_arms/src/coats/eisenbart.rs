//! Eisenbart & Söhne: black steel for black days. What it paints with.
//!
//! There is no picture of theirs to go by. What holds it together is a church on a wet weekday: steel blacked in oil with a
//! blue light on its shoulder, silver that is rubbed on Saturdays, oak out of a bog, wax, lead, bone, and one red stone. It
//! is dark, but each step of it can be seen, and what lies beside the black is never another black.

use super::*;
use crate::dice::at;

mats! {
    /// steel blacked in oil: a violet dark at the foot of it, and a blue light on its shoulder
    MOURNING "mourning steel" [0x1B1A25, 0x262734, 0x303443, 0x3B4253, 0x465164, 0x506074], fall(0.6), clump(2.2), grain(0.7), edge(0.8), belly(1.1), sheen(0.55);
    /// the black that goes over it: dry, and it gives nothing back
    PALL "pall black" [0x121113, 0x1A1A1A, 0x232223, 0x2D2B2B, 0x363433, 0x403E3C], fall(0.45), clump(2.0), grain(0.6), edge(0.7), sheen(0.2);
    /// rubbed on Saturdays by somebody with other things on her mind
    TARNISHED "church silver" [0x4F525D, 0x676971, 0x808185, 0x9A9A9A, 0xB5B3AF, 0xD1CDC5], fall(0.6), clump(2.0), grain(0.7), belly(1.1), sheen(0.8);
    /// oak that has lain a thousand years in black water, and is brown again where it is planed
    BOG_OAK "bog oak" [0x2E1111, 0x3B1C18, 0x492720, 0x573327, 0x65402F, 0x734D37], grain(0.8), weave(Weave::Grain), sheen(0.15);
    GARNET "garnet glass" [0x4E0014, 0x67001F, 0x801529, 0x992734, 0xB4383F, 0xCF4949], fall(0.7), grain(0.4), glow(0.12), sheen(0.7);
    COFFIN_LEAD "coffin lead" [0x3D4046, 0x494C52, 0x55595F, 0x62666C, 0x6F7379, 0x7C8186], fall(0.5), clump(2.2), grain(0.8), sheen(0.3);
    /// new oak, waxed: it is seen for one morning
    COFFIN_OAK "coffin oak" [0x542711, 0x643518, 0x744520, 0x845428, 0x946531, 0xA3763B], grain(0.8), weave(Weave::Grain), sheen(0.15);
    /// pressed thin, and green in the corners already
    COFFIN_BRASS "coffin brass" [0x585027, 0x6E6233, 0x85743F, 0x9D874B, 0xB79A58, 0xD1AD65], fall(0.7), clump(2.0), grain(0.7), sheen(0.6);
    /// violet below and blue above, feather over feather
    RAVEN_BLACK "raven black" [0x211237, 0x291F48, 0x312D5A, 0x373C6C, 0x3C4B7D, 0x405B8F], fall(0.55), clump(2.0), edge(0.7), belly(1.2), sheen(0.5);
    JET_BLACK "jet" [0x131317, 0x1C1D22, 0x26282D, 0x313339, 0x3B3E45, 0x464A52], fall(0.5), grain(0.3), edge(0.8), weave(Weave::Glass), sheen(0.7);
    /// one coat for every year since, and nobody will say since what
    OXBLOOD "oxblood lacquer" [0x430319, 0x590B21, 0x701628, 0x87212E, 0x9F2C32, 0xB83835], fall(0.6), grain(0.3), edge(0.8), weave(Weave::Glass), sheen(0.7);
    ALTAR_VELVET "altar velvet" [0x2D1136, 0x391B45, 0x462555, 0x523065, 0x5E3B77, 0x6B4688], clump(2.0), grain(0.5), fall(0.35), sheen(0.05);
    WINDOW_GLASS "blue window glass" [0x162D77, 0x1C428A, 0x25579D, 0x306DB1, 0x3D83C4, 0x4B99D7], fall(0.6), grain(0.4), glow(0.14), sheen(0.7);
    WINDOW_RED "red window glass" [0x6B0018, 0x820820, 0x991B28, 0xB12B30, 0xC93B38, 0xE24A3F], fall(0.6), grain(0.4), glow(0.14), sheen(0.7);
    WINDOW_YELLOW "yellow window glass" [0x995600, 0xAC6B12, 0xBF8122, 0xD19832, 0xE3B043, 0xF4C855], fall(0.6), grain(0.4), glow(0.14), sheen(0.7);
    /// the lead that holds them apart
    WINDOW_LEAD "window lead" [0x15171C, 0x1F2126, 0x282B31, 0x33363C, 0x3D4147, 0x484C52], fall(0.4), grain(0.4), sheen(0.3);
    /// the ceiling of the side chapel, before the smoke got to it
    COMPLINE_BLUE "evening blue" [0x131247, 0x192057, 0x1F2E68, 0x253D79, 0x2A4C8A, 0x305C9C], fall(0.6), clump(2.2), grain(0.4), edge(0.7), sheen(0.45);
    /// they are not wasted. They are put in rows
    OSSUARY_BONE "old bone" [0x887054, 0x988368, 0xA8977C, 0xB9AB90, 0xCABFA6, 0xDCD4BC], fall(0.6), clump(2.2), grain(0.7), sheen(0.15);
    VAULT_MARBLE "vault marble" [0x989BA3, 0xA9ABB1, 0xBABCBE, 0xCCCCCC, 0xDEDDDA, 0xF0EEE9], fall(0.45), clump(2.4), grain(0.5), edge(0.4), sheen(0.55);
    /// what runs through it
    MARBLE_VEIN "marble vein" [0x4A5157, 0x585E65, 0x666D73, 0x757B81, 0x848A8F, 0x93999E], fall(0.4), grain(0.5), sheen(0.55);
    /// polished on the side with the name on it
    GRAVE_GRANITE "black granite" [0x151A1E, 0x1F2528, 0x2A3033, 0x343B3F, 0x3F474A, 0x4B5357], fall(0.4), grain(0.4), weave(Weave::Pebble), sheen(0.5);
    ALTAR_WAX "candle wax" [0x937853, 0xA38C67, 0xB4A07C, 0xC4B591, 0xD6C9A7, 0xE7DEBD], fall(0.4), clump(2.0), grain(0.5), sheen(0.35);
    /// what is on the inside, where nobody was to see it
    CRIMSON_SATIN "crimson satin" [0x610017, 0x770020, 0x8E0E29, 0xA52132, 0xBD313B, 0xD54143], fall(0.5), clump(2.4), grain(0.5), edge(0.6), sheen(0.5);
    /// palm leaves, last year's, burnt and sieved
    LENT_ASH "ash" [0x5D5A57, 0x6B6764, 0x797571, 0x86837E, 0x95918B, 0xA3A099], fall(0.4), clump(1.6), grain(0.9), sheen(0.05);
    PALM_CHAR "charred wood" [0x17110F, 0x201A18, 0x2A2421, 0x342E2A, 0x3E3834, 0x49423D], fall(0.3), grain(0.8), weave(Weave::Grain), sheen(0.05);
    BISHOPS_PURPLE "bishop's purple" [0x400243, 0x4E1156, 0x5D2069, 0x6B2E7D, 0x793D92, 0x874CA8], fall(0.55), clump(2.2), grain(0.4), edge(0.8), belly(1.2), sheen(0.45);
    /// lemons, sand, and forty years of the same rag
    VERGERS_BRASS "verger's brass" [0x6D4204, 0x865E20, 0xA07A38, 0xB99950, 0xD2B86A, 0xEBD886], fall(0.75), clump(2.2), grain(0.6), edge(0.5), sheen(0.85);
    CHURCH_SLATE "wet slate" [0x2B3741, 0x35444E, 0x40515C, 0x4B5E69, 0x566C77, 0x617B85], fall(0.5), clump(2.6), grain(0.4), edge(0.7), sheen(0.45);
    RAINWATER "rainwater" [0x5E7989, 0x6E8A99, 0x7F9CAA, 0x91AEBB, 0xA3C1CD, 0xB5D4DE], fall(0.4), grain(0.4), sheen(0.6);
    /// so dark a green that people argue about it
    BRIAR_GREEN "briar" [0x091E17, 0x132920, 0x1C3529, 0x274132, 0x324E3B, 0x3E5B44], fall(0.5), clump(2.0), grain(0.6), edge(0.7), sheen(0.4);
    DOG_ROSE "dog rose" [0xA6204B, 0xB83E61, 0xC95977, 0xDB718D, 0xEC8AA4, 0xFCA3BB], fall(0.4), grain(0.4), sheen(0.2);
    /// fir, holly, and the inside of the choir stalls
    CHOIR_GREEN "winter green" [0x002F1B, 0x043C25, 0x164B2F, 0x255A39, 0x356943, 0x44784D], fall(0.55), clump(2.2), grain(0.4), edge(0.8), belly(1.2), sheen(0.45);
    GRAVE_CLAY "grave clay" [0x643824, 0x71462D, 0x7F5437, 0x8D6241, 0x9B714C, 0xA88057], fall(0.35), clump(1.8), grain(0.9), sheen(0.05);
    /// the parish pays for the boards, and the boards are pine
    PLAIN_DEAL "plain deal" [0x91653F, 0xA0774C, 0xAF8859, 0xBE9A68, 0xCCAC77, 0xDBBF86], fall(0.35), grain(0.8), weave(Weave::Grain), sheen(0.15);
    /// wrought, never blacked, and brown wherever the rain has found it
    PARISH_IRON "parish iron" [0x341F1A, 0x3F2B24, 0x4B3830, 0x57453C, 0x635248, 0x6F6055], fall(0.45), clump(2.0), grain(0.8), fleck((0x693926, 0.20)), sheen(0.3);
    /// in sheets, with the seams where the plumber left them
    ROOF_LEAD "roof lead" [0x5A5E66, 0x666C74, 0x737A82, 0x818890, 0x8E979F, 0x9CA6AE], fall(0.4), clump(2.4), grain(0.6), weave(Weave::Plate), sheen(0.3);
    /// what is worn in the second year, when a colour may be thought of again
    HALF_MOURNING "half mourning" [0x594C69, 0x675B78, 0x766A87, 0x857A96, 0x948AA6, 0xA39BB6], fall(0.5), clump(2.2), grain(0.5), edge(0.7), sheen(0.45);
    KID_GLOVE "black kid" [0x1A1313, 0x241C1B, 0x2F2624, 0x39302D, 0x443A37, 0x4F4541], fall(0.45), clump(2.2), grain(0.5), edge(0.5), sheen(0.15);
    /// dark red, and worn where the thumb goes
    HYMNAL "hymn-book leather" [0x360F15, 0x44191D, 0x532425, 0x632F2E, 0x723A36, 0x82453E], fall(0.4), clump(2.2), grain(0.6), sheen(0.15);
    ALTAR_LINEN "altar linen" [0x938B7F, 0xA39C90, 0xB4ADA1, 0xC4BFB3, 0xD5D1C5, 0xE6E3D7], fall(0.35), grain(0.4), weave(Weave::Wrap), sheen(0.05);
    /// ground on a wheel in the yard, and finished indoors
    SEXTONS_EDGE "keen edge" [0x4A5156, 0x62686D, 0x7A8185, 0x949A9E, 0xAEB4B8, 0xC9CFD2], fall(0.4), clump(3.0), grain(0.5), belly(1.4), sheen(0.9);
}

// ------------------------------------------------------------- drawings of its own

/// Which pane it is, and so of which glass; the same for both skins that are laid one over the other. `None` is the lead, and
/// whatever is too short to have a window in it.
fn pane(k: &Skin, q: &Spot) -> Option<i32> {
    let row = q.t.div_euclid(4);
    let x = q.s + (row & 1) * 2;
    if q.w < 8 || x.rem_euclid(4) == 0 || q.t.rem_euclid(4) == 0 {
        return None;
    }
    // (no two side by side are of one colour)
    let col = x.div_euclid(4);
    Some((col + row * 2 + (at(col.div_euclid(4), row, k.at.to_bits() as u64) * 2.0) as i32 * 2).rem_euclid(4))
}
/// Half the panes of a window..
fn panes(k: &Skin, q: &Spot) -> Ink {
    match pane(k, q) { Some(0) => skin::ONE, Some(1) => skin::TWO, _ => skin::LEAVE }
}
/// ..and the other two.
fn more_panes(k: &Skin, q: &Spot) -> Ink {
    match pane(k, q) { Some(2) => skin::ONE, Some(3) => skin::TWO, _ => skin::LEAVE }
}
/// Short strokes on the slant, all of one length: `gap` squares from one to the next, `size` squares long, and every other one
/// begins lower down.
fn rain(k: &Skin, q: &Spot) -> Ink {
    let x = q.s - q.t;
    let lane = x.div_euclid(k.gap as i32);
    if q.w < 10 || q.h < 3 || x.rem_euclid(k.gap as i32) != 0 || matches!(q.way, crate::paint::Facing::Under | crate::paint::Facing::End) {
        return skin::LEAVE;
    }
    skin::one((q.t + (lane & 1) * 3).rem_euclid(6) < k.size as i32)
}
/// Where water has come down over a ledge, always in the same places: runs from the upper edge, some longer, and nothing on
/// top. `gap` squares from one to the next, `size` the longest.
fn runs(k: &Skin, q: &Spot) -> Ink {
    if q.w < 8 || matches!(q.way, crate::paint::Facing::Top | crate::paint::Facing::Under | crate::paint::Facing::Lower) {
        return skin::LEAVE;
    }
    let lane = q.s.div_euclid(k.gap as i32);
    let from = (at(lane, 3, 91) * (k.gap - 1.0)) as i32;
    let x = q.s.rem_euclid(k.gap as i32) - from;
    let long = 1 + (at(lane, 4, 91) * k.size) as i32 - if x == 1 { 1 } else { 0 };
    if (0..2).contains(&x) && q.v < long { if q.v == long - 1 { skin::TWO } else { skin::ONE } } else { skin::LEAVE }
}

/// Wax: a pool on top, and down the side below it one long run between two short ones, round at the end. `gap` squares from
/// one candle to the next, `size` the longest.
fn wax(k: &Skin, q: &Spot) -> Ink {
    use crate::paint::Facing;
    let lane = q.s.div_euclid(k.gap as i32);
    let x = q.s.rem_euclid(k.gap as i32) - (at(lane, 3, 91) * (k.gap - 3.0)) as i32;
    if q.w < 6 || !(0..3).contains(&x) || matches!(q.way, Facing::Under | Facing::Lower | Facing::End) {
        return skin::LEAVE;
    }
    if q.way == Facing::Top {
        return skin::ONE;
    }
    let deep = 2 + (at(lane, 4, 91) * (k.size - 1.0)) as i32;
    let long = [1 + (at(lane, 5, 91) * 1.9) as i32, deep, 1][x as usize];
    if q.v < long { Ink(1, (q.v == long - 1 && long > 1) as i32) } else { skin::LEAVE }
}
/// Quill beside quill, all of them laid back toward the hand: a dark line on the slant, and the light on the next one.
fn feathers(k: &Skin, q: &Spot) -> Ink {
    if q.w < 7 || matches!(q.way, crate::paint::Facing::End | crate::paint::Facing::Under) {
        return skin::LEAVE;
    }
    Ink(0, match (q.s + q.v).rem_euclid(k.gap as i32) { 0 => -1, 1 => 1, _ => 0 })
}

/// A thin vein that comes down through it on the slant and goes in at the other side, and a thinner one that crosses it.
fn vein(k: &Skin, q: &Spot) -> Ink {
    if q.w < 8 {
        return skin::LEAVE;
    }
    let slip = (at(q.t.div_euclid(3), 7, 53) * 4.0) as i32;
    let (a, b) = ((q.s + q.t * 2 + slip).rem_euclid(k.gap as i32), (q.s - q.t - slip).rem_euclid(k.gap as i32 * 2 - 3));
    if a < 2 { Ink(1, (a == 1) as i32) } else { skin::one(b == 0) }
}
/// A nail near either end of every board, and none between: they are counted out.
fn nails(_: &Skin, q: &Spot) -> Ink {
    skin::one(q.w > 5 && q.h > 2 && (q.u == 1 || q.u == q.w - 2) && q.v == (q.h - 1) / 2 && !matches!(q.way, crate::paint::Facing::End | crate::paint::Facing::Under))
}

// (All of these leave short faces alone, and so do three more: the limbs of a crossbow are a dozen of those, and would be nothing but spots.)
fn stars(k: &Skin, q: &Spot) -> Ink {
    if q.w < 6 { skin::LEAVE } else { skin::motif(k, q) }
}
fn bands(k: &Skin, q: &Spot) -> Ink {
    if q.w < 6 { skin::LEAVE } else { skin::regimental(k, q) }
}
fn floor(k: &Skin, q: &Spot) -> Ink {
    if q.w < 6 { skin::LEAVE } else { skin::chequers(k, q) }
}
/// One row of single ones, every other square.
fn pearls(k: &Skin, q: &Spot) -> Ink {
    if q.w < 7 || q.h < 3 || matches!(q.way, crate::paint::Facing::End | crate::paint::Facing::Under) { skin::LEAVE } else if q.v == (q.h as f32 * k.at) as i32 && q.u & 1 == 1 && q.u < q.w - 1 { Ink(1, 1) } else { skin::LEAVE }
}

const STARS: &[&str] = &[".1.......", "131...1..", ".1.......", ".........", ".....1...", "..1......", "........."];
const ARCADE: &[&str] = &[".3.", "1-1", "1-1"];
const TALL_ARCADE: &[&str] = &["..3..", ".1-1.", "1---1", "1---1"];
const THORNS: &[&str] = &["..3.", "1111"];
const SKULLS: &[&str] = &["111", "212", "111", ".1."];
const ROSES: &[&str] = &["11.", "121", ".11"];
const SPRAY: &[&str] = &["..11.", "2131.", ".11.2"];
const STEEPLES: &[&str] = &["..3...", ".111..", "11111."];
const TEARS: &[&str] = &[".1.", "111", "131", ".1."];
const BELLS: &[&str] = &[".3.", "111", "131", ".2."];

// ------------------------------------------------------------- marks

const RAVEN: &[&str] = &[
    "....eee..",
    "....e#eff",
    "..deeee..",
    ".ddeeee..",
    "ddddeed..",
    "d....f.f.",
];
const HOURGLASS: &[&str] = &[
    "eeeee",
    "d+f+d",
    ".dfd.",
    "..f..",
    ".d+d.",
    "d.f.d",
    "eeeee",
];
const COFFIN: &[&str] = &[
    ".eee.",
    "eccce",
    "ecfce",
    "eccce",
    ".ece.",
    ".ece.",
    ".eee.",
];
const ROSE: &[&str] = &[
    ".ww..",
    "wuvw.",
    "vwuv.",
    ".vv..",
    "..d.e",
    "..ded",
    "..d..",
];
const BELL: &[&str] = &[
    "..e..",
    ".eee.",
    ".eed.",
    ".eed.",
    "eeedd",
    "..f..",
];
const SKULL: &[&str] = &[
    ".eee.",
    "eeeee",
    "e#e#e",
    "ee#ee",
    ".ded.",
];
const CANDLE: &[&str] = &[
    "..E..",
    "..C..",
    ".fff.",
    ".fef.",
    ".eee.",
    ".eee.",
    "ddddd",
];
const SONS: &[&str] = &[
    "eee...e...eee",
    "e....e.e..e..",
    "ee....e...eee",
    "e....e.ee...e",
    "eee...ee..eee",
];
const SUNBURST: &[&str] = &[
    "e.e.e",
    ".ewe.",
    "ewxwe",
    ".ewe.",
    "e.e.e",
];

pub const COAT: Coat = Coat {
    book: &[
        // the thin silver line they are known by
        Page { name: "lined in silver", weight: 1.5, least: 0, skin: |l, d| Skin::new(skin::line, l.trim, l.trim).size(1.0).gap(*d.pick(&[0.0, 2.0])).at(d.range(0.15, 0.7)).over(METAL | BLADE) },
        Page { name: "arcade", weight: 1.4, least: 1, skin: |l, _| Skin::new(skin::frieze, l.trim, l.dark).rows(ARCADE).gap(1.0).over(METAL) },
        Page { name: "tall arcade", weight: 0.8, least: 2, skin: |l, _| Skin::new(skin::frieze, l.trim, l.dark).rows(TALL_ARCADE).gap(1.0).over(METAL) },
        Page { name: "a branch of thorns", weight: 1.3, least: 1, skin: |l, _| Skin::new(skin::frieze, l.trim, l.trim).rows(THORNS).gap(0.0).over(METAL | BLADE) },
        Page { name: "black corners", weight: 1.0, least: 0, skin: |l, d| Skin::new(skin::corners, l.dark, l.trim).size(d.range(2.0, 4.0)).over(METAL | WOOD) },
        Page { name: "mourning bands", weight: 1.2, least: 0, skin: |l, d| Skin::new(bands, l.dark, l.trim).size(4.0).gap(*d.pick(&[9.0, 12.0, 15.0])).at(d.f()).over(METAL | WOOD) },
        Page { name: "the veil", weight: 0.9, least: 1, skin: |l, d| Skin::new(skin::halves, l.dark, l.trim).at(d.range(0.42, 0.66)).lean(*d.pick(&[-0.6, 0.6, 1.0])).over(METAL | WOOD) },
        Page { name: "tears", weight: 0.9, least: 2, skin: |l, _| Skin::new(skin::frieze, l.trim, l.trim).rows(TEARS).gap(3.0).over(METAL) },
        Page { name: "roses", weight: 1.0, least: 2, skin: |l, _| Skin::new(skin::frieze, l.accent, l.trim).rows(ROSES).gap(2.0).over(METAL | BLADE) },
        Page { name: "steeples", weight: 1.0, least: 1, skin: |l, _| Skin::new(skin::frieze, l.trim, l.trim).rows(STEEPLES).over(METAL | BLADE) },
        Page { name: "nave floor", weight: 0.7, least: 2, skin: |l, d| Skin::new(floor, l.trim, l.dark).size(2.0).gap(d.range(0.10, 0.2)).at(d.range(0.3, 0.7)).over(METAL) },
        Page { name: "bells", weight: 0.6, least: 2, skin: |l, _| Skin::new(skin::frieze, l.trim, l.accent).rows(BELLS).gap(3.0).over(METAL) },
        Page { name: "it dripped", weight: 0.8, least: 1, skin: |_, d| Skin::new(wax, ALTAR_WAX, ALTAR_WAX).size(d.range(3.0, 5.0)).gap(9.0).over(METAL) },
        Page { name: "a black border", weight: 0.9, least: 3, skin: |l, _| Skin::new(skin::piping, l.dark, l.dark).over(METAL) },
        // (these two are for steel that is carried bare)
        Page { name: "etched", weight: 1.3, least: 1, skin: |l, _| Skin::new(skin::frieze, l.dark, l.dark).rows(THORNS).gap(0.0).over(BLADE) },
        Page { name: "blued at the tip", weight: 1.0, least: 1, skin: |_, d| Skin::new(skin::fade, MOURNING.toned(1.1, 1.5), MOURNING).size(5.0).at(d.range(0.6, 0.82)).over(BLADE) },
        Page { name: "dipped in silver", weight: 0.8, least: 3, skin: |l, d| Skin::new(skin::fade, l.trim, l.trim).size(5.0).at(d.range(0.74, 0.88)).over(METAL | DARK) },
    ],
    marks: &[
        Stamp::drawn(RAVEN).weight(1.3), Stamp::drawn(HOURGLASS).weight(1.0), Stamp::drawn(COFFIN).weight(1.2), Stamp::drawn(ROSE).least(1), Stamp::drawn(BELL), Stamp::drawn(SKULL).weight(1.2), Stamp::drawn(CANDLE).least(1),
        Stamp::drawn(SUNBURST).least(1), Stamp::drawn(SONS).weight(1.2), Stamp::words("1783", 'e').weight(0.8), Stamp::words("1811", 'e').weight(0.6), Stamp::words("RIP", 'e').weight(0.7), Stamp::words("AMEN", 'e').weight(0.5), Stamp::words("PLOT 7", 'e').weight(0.4), Stamp::number(3, 'e').weight(0.9),
    ],
    laid: [9, 22, 46, 70, 88, 0],
    marked: [15, 38, 50, 60, 70, 0],
};

// ------------------------------------------------------------- finishes

pub fn mourning_black(_: &mut Dice) -> Look {
    Look { metal: MOURNING, dark: PALL, trim: TARNISHED, wood: BOG_OAK, wrap: KID_GLOVE, blade: MOURNING.toned(1.1, 1.0), accent: GARNET, glow: RED_EYE, ..BARE }
}
/// Wrought and never blacked; the parish pays by weight.
pub fn paupers_iron(d: &mut Dice) -> Look {
    Look { metal: PARISH_IRON.toned(d.range(0.95, 1.1), 1.0), dark: PALL, trim: ROOF_LEAD.toned(d.range(0.9, 1.05), 1.0).weave(Weave::Plain), wood: DRIFT.toned(d.range(0.8, 0.95), 0.9), wrap: CORD.toned(0.85, 0.9), blade: SEXTONS_EDGE.toned(0.88, 0.6).stained(0x6E5226, 0.36), accent: GRAVE_CLAY, glow: LAMP, ..BARE }
}
/// Wax and brass, and everything that could be made of oak made of oak.
pub fn coffin_oak(d: &mut Dice) -> Look {
    let oak = COFFIN_OAK.turned(d.range(-8.0, 6.0)).toned(d.range(0.95, 1.12), 1.0);
    Look { metal: PALL.toned(1.3, 1.2), dark: oak.toned(0.86, 0.95), trim: COFFIN_BRASS.toned(1.2, 1.1), wood: oak, wrap: HYMNAL.toned(0.8, 0.7), blade: PALL.toned(1.35, 1.2), accent: VERDIGRIS, glow: LAMP, ..BARE }
}
/// Feathers, all the way along, and as many blues in them as in a puddle with oil on it.
pub fn raven(d: &mut Dice) -> Look {
    let plume = RAVEN_BLACK.turned(d.range(-16.0, 14.0));
    let laid = if d.chance(0.6) { Skin::new(feathers, plume, plume).gap(*d.pick(&[5.0, 6.0])).over(METAL | WOOD | BLADE) } else { Skin::none() };
    Look { metal: plume.toned(1.1, 1.0), dark: PALL.toned(0.95, 0.8), trim: SILVER.toned(0.92, 0.7), wood: plume.toned(0.72, 0.5), wrap: KID_GLOVE, blade: plume.toned(1.2, 1.1), accent: WINDOW_YELLOW, glow: WINDOW_YELLOW.glow(0.7), skin: [laid, Skin::none()], ..BARE }
}
/// Piano keys.
pub fn bone_and_jet(d: &mut Dice) -> Look {
    Look { metal: JET_BLACK.toned(1.1, 1.0), dark: OSSUARY_BONE.toned(d.range(0.98, 1.08), d.range(0.6, 0.9)), trim: COFFIN_LEAD.toned(d.range(0.92, 1.08), 1.0), wood: OSSUARY_BONE.toned(0.9, 0.9), wrap: OSSUARY_BONE.weave(Weave::Check), blade: JET_BLACK.toned(1.55, 1.0), accent: GARNET, glow: RED_EYE, ..BARE }
}
/// One coat for every year since.
pub fn blood_lacquer(d: &mut Dice) -> Look {
    Look { metal: OXBLOOD.turned(d.range(-6.0, 8.0)).toned(d.range(0.98, 1.15), 1.0), dark: JET_BLACK, trim: TARNISHED.toned(1.05, 0.8), wood: JET_BLACK.toned(1.25, 0.9), wrap: KID_GLOVE, blade: SILVER, accent: GOLD, glow: RED_EYE, ..BARE }
}
pub fn church_silver(d: &mut Dice) -> Look {
    Look { metal: TARNISHED.toned(1.02, 0.9), dark: MOURNING, trim: GOLD.toned(0.98, 0.95), wood: BOG_OAK, wrap: *d.pick(&[ALTAR_VELVET, HYMNAL]), blade: SILVER, accent: GARNET, glow: LAMP, ..BARE }
}
/// The ceiling over the altar: blue, and somebody has counted the stars.
pub fn high_mass(d: &mut Dice) -> Look {
    let sky = Skin::new(stars, GOLD, GOLD).rows(STARS).lean(4.0).over(METAL);
    Look { metal: COMPLINE_BLUE.turned(d.range(-8.0, 10.0)), dark: JET_BLACK, trim: GOLD, wood: BOG_OAK.toned(0.95, 1.0), wrap: if d.chance(0.5) { ALTAR_VELVET } else { HYMNAL }, blade: COMPLINE_BLUE.toned(1.1, 0.9), accent: WINDOW_RED, glow: WINDOW_YELLOW.glow(0.8), skin: [sky, Skin::none()], ..BARE }
}

/// Black lead, and three sorts of glass between it. At five in the afternoon it lies on the floor.
pub fn the_west_window(d: &mut Dice) -> Look {
    let (n, over) = (d.range(0.1, 0.9), METAL | BLADE);
    let one = Skin::new(panes, WINDOW_RED, WINDOW_GLASS).at(n).over(over);
    let two = Skin::new(more_panes, WINDOW_YELLOW, *d.pick(&[WINDOW_RED, WINDOW_GLASS])).at(n).over(over);
    Look { metal: WINDOW_LEAD, dark: BOG_OAK.toned(1.12, 1.15), trim: TARNISHED, wood: BOG_OAK.toned(1.2, 1.15), wrap: KID_GLOVE, blade: SEXTONS_EDGE, accent: WINDOW_RED, glow: WINDOW_YELLOW.glow(0.8), skin: [one, two], ..BARE }
}
/// Nobody snuffed them, and it went on for days.
pub fn all_the_candles(d: &mut Dice) -> Look {
    let drips = Skin::new(wax, ALTAR_WAX, ALTAR_WAX).size(d.range(3.0, 5.0)).gap(*d.pick(&[6.0, 7.0])).over(METAL | DARK | BLADE);
    Look { metal: PALL.toned(1.04, 1.0), dark: BOG_OAK.toned(1.16, 1.15), trim: COFFIN_BRASS.toned(1.05, 1.0), wood: BOG_OAK.toned(1.25, 1.1), wrap: HYMNAL, blade: SEXTONS_EDGE.toned(0.82, 0.6), accent: ALTAR_WAX, glow: LAMP, skin: [drips, Skin::none()], ..BARE }
}
/// White, with a grey vein; and black beside it, with the names on.
pub fn the_family_vault(d: &mut Dice) -> Look {
    let grey = Skin::new(vein, MARBLE_VEIN, MARBLE_VEIN).gap(*d.pick(&[13.0, 15.0, 17.0])).over(METAL);
    Look { metal: VAULT_MARBLE, dark: GRAVE_GRANITE, trim: GOLD, wood: GRAVE_GRANITE.toned(1.35, 1.0).weave(Weave::Plain), wrap: KID_GLOVE, blade: SILVER, accent: GARNET, glow: LAMP, skin: [grey, Skin::none()], ..BARE }
}
/// Black outside, for the street.
pub fn lined_in_crimson(d: &mut Dice) -> Look {
    Look { metal: MOURNING.toned(0.88, 0.3), dark: CRIMSON_SATIN.turned(d.range(-10.0, 6.0)).toned(d.range(0.9, 1.05), 1.0), trim: TARNISHED, wood: HYMNAL.toned(1.08, 1.1), wrap: CRIMSON_SATIN.toned(0.72, 0.9).weave(Weave::Hide), blade: MOURNING.toned(1.3, 0.3), accent: CRIMSON_SATIN.toned(1.15, 1.0), glow: RED_EYE, ..BARE }
}
pub fn ash_wednesday(d: &mut Dice) -> Look {
    let smudge = Skin::new(skin::fade, PALM_CHAR, PALM_CHAR).size(7.0).at(d.range(0.62, 0.8)).lean(if d.chance(0.5) { -1.0 } else { 1.0 }).over(METAL | BLADE);
    Look { metal: LENT_ASH.toned(d.range(1.0, 1.12), 1.0), dark: PALM_CHAR, trim: ALTAR_VELVET.toned(1.45, 1.1), wood: PALM_CHAR.toned(1.15, 1.0), wrap: ALTAR_LINEN.toned(0.8, 0.7), blade: SEXTONS_EDGE.toned(0.8, 0.3), accent: ALTAR_VELVET.toned(1.8, 1.2), glow: LAMP, skin: [smudge, Skin::none()], ..BARE }
}
pub fn the_bishops_own(d: &mut Dice) -> Look {
    let lined = Skin::new(skin::line, GOLD, GOLD).size(1.0).gap(*d.pick(&[0.0, 2.0])).at(0.25).over(METAL | BLADE);
    Look { metal: BISHOPS_PURPLE.turned(d.range(-10.0, 8.0)).toned(d.range(1.0, 1.12), 1.0), dark: JET_BLACK, trim: GOLD, wood: BOG_OAK, wrap: ALTAR_LINEN, blade: SILVER, accent: WINDOW_GLASS, glow: WINDOW_YELLOW.glow(0.8), skin: [lined, Skin::none()], ..BARE }
}
/// Forty years of the same rag.
pub fn the_vergers_brass(d: &mut Dice) -> Look {
    Look { metal: VERGERS_BRASS.turned(d.range(-4.0, 6.0)), dark: PALL, trim: *d.pick(&[MOURNING.toned(1.15, 1.2), TARNISHED.toned(1.12, 0.6)]), wood: BOG_OAK, wrap: HYMNAL, blade: VERGERS_BRASS.toned(0.94, 0.75), accent: WINDOW_GLASS, glow: LAMP, ..BARE }
}
/// It has been like this since Tuesday.
pub fn rain_on_slate(d: &mut Dice) -> Look {
    let wet = Skin::new(rain, RAINWATER.toned(0.86, 1.0), RAINWATER).size(3.0).gap(*d.pick(&[5.0, 6.0])).over(METAL);
    Look { metal: CHURCH_SLATE.toned(d.range(0.98, 1.12), 1.0), dark: PALL, trim: ROOF_LEAD.toned(1.15, 1.0).weave(Weave::Plain), wood: BOG_OAK.toned(0.95, 0.7), wrap: KID_GLOVE, blade: CHURCH_SLATE.toned(1.42, 0.85), accent: GARNET, glow: LAMP, skin: [wet, Skin::none()], ..BARE }
}
/// The wall of the churchyard, on the side where nobody cuts it.
pub fn briar_and_rose(d: &mut Dice) -> Look {
    let roses = Skin::new(skin::frieze, DOG_ROSE, TARNISHED).rows(SPRAY).gap(d.int(4, 7) as f32).over(METAL);
    Look { metal: BRIAR_GREEN.toned(d.range(1.08, 1.2), 1.15), dark: PALL.toned(0.92, 0.8), trim: TARNISHED, wood: BOG_OAK, wrap: KID_GLOVE, blade: MOURNING.toned(1.15, 0.5), accent: DOG_ROSE, glow: RED_EYE, skin: [roses, Skin::none()], ..BARE }
}
/// Four thousand of them, up to the vaulting. One is asked not to touch.
pub fn the_bone_chapel(d: &mut Dice) -> Look {
    let rows = Skin::new(skin::frieze, OSSUARY_BONE.toned(1.12, 0.8), PALL).rows(SKULLS).gap(1.0).over(DARK | WOOD);
    Look { metal: OSSUARY_BONE.toned(d.range(0.96, 1.06), 1.0), dark: BOG_OAK.toned(0.9, 0.7), trim: COFFIN_LEAD.toned(0.75, 0.6), wood: BOG_OAK.toned(1.1, 0.8).weave(Weave::Plain), wrap: HYMNAL.toned(0.8, 0.8), blade: OSSUARY_BONE.toned(1.05, 0.9), accent: GARNET, glow: LAMP, skin: [rows, Skin::none()], ..BARE }
}
/// Fir, wax and red ribbon; it is the one day on which they have been heard to sing.
pub fn midwinter_mass(d: &mut Dice) -> Look {
    let holly = Skin::new(skin::frieze, GOLD, CRIMSON_SATIN.toned(1.1, 1.0)).rows(ROSES).gap(d.int(2, 4) as f32);
    Look { metal: CHOIR_GREEN.turned(d.range(-10.0, 8.0)).toned(d.range(1.0, 1.12), 1.0), dark: CRIMSON_SATIN.toned(0.95, 1.0), trim: GOLD, wood: BOG_OAK, wrap: CRIMSON_SATIN.toned(0.74, 0.9), blade: SILVER, accent: ALTAR_WAX, glow: LAMP, skin: [holly.over(METAL), Skin::none()], ..BARE }
}
/// Black japan, and silver at every corner where it could catch a lamp.
pub fn the_last_carriage(_: &mut Dice) -> Look {
    let lined = Skin::new(skin::corners, TARNISHED, SILVER.toned(1.05, 0.8)).size(3.0).over(METAL | WOOD);
    Look { metal: JET_BLACK.toned(1.12, 0.6), dark: ALTAR_VELVET.toned(1.12, 1.1), trim: SILVER, wood: JET_BLACK.toned(1.8, 0.8), wrap: KID_GLOVE, blade: JET_BLACK.toned(1.2, 0.6), accent: GOLD, glow: LAMP, skin: [lined, Skin::none()], ..BARE }
}
/// The sexton found it, and said it was a turnip.
pub fn dug_up_again(d: &mut Dice) -> Look {
    let clay = Skin::new(skin::dip, GRAVE_CLAY, GRAVE_CLAY.toned(0.72, 1.0)).at(d.range(0.42, 0.6)).over(METAL | DARK | WOOD);
    Look { metal: COFFIN_LEAD.toned(0.9, 1.2), dark: PALL.toned(1.05, 1.0), trim: LENT_ASH.toned(1.1, 1.0), wood: PALM_CHAR.toned(1.25, 1.2), wrap: CORD.toned(0.62, 0.8), blade: SEXTONS_EDGE.toned(0.88, 0.6).stained(0x6E5226, 0.36), accent: GRAVE_CLAY.toned(1.15, 1.1), glow: LAMP, skin: [clay, Skin::none()], ..BARE }
}
/// Pine boards and iron nails.
pub fn plain_deal(d: &mut Dice) -> Look {
    let nails = Skin::new(nails, PALL, PALL).over(METAL | WOOD);
    let deal = PLAIN_DEAL.toned(d.range(0.92, 1.04), 1.0);
    Look { metal: deal, dark: PARISH_IRON.toned(0.85, 0.8), trim: COFFIN_LEAD, wood: deal.toned(0.84, 1.0), wrap: CORD.toned(0.7, 0.8), blade: SEXTONS_EDGE.toned(0.78, 0.4), accent: HYMNAL.toned(1.2, 1.2), glow: LAMP, skin: [nails, Skin::none()], ..BARE }
}
/// They noticed when it rained.
pub fn lead_off_the_roof(d: &mut Dice) -> Look {
    let streaks = Skin::new(runs, VERDIGRIS.toned(0.86, 1.5), VERDIGRIS.toned(0.74, 1.4)).size(d.range(3.0, 5.0)).gap(7.0).over(METAL);
    Look { metal: ROOF_LEAD.toned(d.range(0.94, 1.04), 1.0), dark: PALL, trim: MOURNING.toned(1.15, 1.3), wood: DRIFT.toned(0.62, 0.8), wrap: KID_GLOVE, blade: COFFIN_LEAD.toned(0.96, 1.3), accent: COFFIN_BRASS, glow: LAMP, skin: [streaks, Skin::none()], ..BARE }
}
/// From the second year on.
pub fn half_mourning(d: &mut Dice) -> Look {
    let row = Skin::new(pearls, PEARL, PEARL).at(d.range(0.2, 0.6)).over(METAL);
    Look { metal: HALF_MOURNING.turned(d.range(-14.0, 14.0)).toned(d.range(0.98, 1.08), 1.0), dark: PALL, trim: PEARL.toned(0.97, 0.8), wood: PALL.toned(1.35, 1.0).weave(Weave::Grain), wrap: KID_GLOVE, blade: HALF_MOURNING.toned(1.3, 0.55), accent: ALTAR_VELVET.toned(1.2, 1.1), glow: LAMP, skin: [row, Skin::none()], ..BARE }
}
