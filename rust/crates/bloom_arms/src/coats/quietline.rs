//! Quietline: for the handbag and the glove box. What it paints with.
//!
//! Off `concept_weapons_hiddencivil_00`: olive drab in small patches with a pale one here and there, the grey of a car door on
//! rails and grips, magazines nearly black with a little brown. The rest is what comes of it when the same people hire
//! somebody who has worked for a perfumer: enamels in soft colours, leather, cloth, one good button. Whatever the colour is, the
//! body is one thing, the rails another, the grip a third; and the button is the only one that shines.

use super::*;
use crate::paint::Facing;

mats! {
    /// olive, and paler where it is touched: what has lived in a glove box
    GLOVE_BOX "glove-box drab" [0x554633, 0x63563A, 0x746746, 0x83764F, 0x958A58, 0xACA26E], grain(0.8), fall(0.42), belly(0.8), clump(1.4), sheen(0.22);
    /// blue in the shade, plain grey in the light
    CAR_DOOR "car-door grey" [0x4B5865, 0x5F6E79, 0x72838B, 0x869399, 0x9A9EA2, 0xB1B6B8], grain(0.9), fall(0.25), clump(1.2), sheen(0.22);
    /// nearly black, and a little brown where a sleeve has rubbed it
    INSIDE_POCKET "inside-pocket black" [0x1C1816, 0x26201E, 0x2F2A27, 0x3A3431, 0x463D38, 0x54483F], fall(0.25), grain(0.8), clump(1.0), edge(0.1), sheen(0.22);
    /// the webbing that comes out of the door post
    SEAT_BELT "seat-belt grey" [0x454743, 0x555753, 0x666863, 0x7A7774, 0x8B8B8B, 0x9DA19F], grain(0.7), fall(0.1), clump(1.2), sheen(0.22);
    /// for the summer
    BEACH_ROAD "beach-road sand" [0x7F674C, 0x907757, 0xA08762, 0xAE9972, 0xBCAB85, 0xC9BD9A], grain(0.7), fall(0.4), clump(1.8), sheen(0.2);
    SEASIDE_WEBBING "olive webbing" [0x332E19, 0x3F3A22, 0x4A472B, 0x555436, 0x616143, 0x6C6F50], grain(0.6), fall(0.4), sheen(0.1);
    /// every filing cabinet there has ever been
    FILING_PUTTY "cabinet putty" [0x78746E, 0x88837C, 0x97938A, 0xA7A39A, 0xB6B3AB, 0xC6C4BC], grain(0.5), fall(0.4), clump(2.2), sheen(0.25);
    OFFICE_TONER "toner" [0x202126, 0x2A2C31, 0x35373D, 0x404348, 0x4B4F54, 0x575B60], grain(0.5), fall(0.4), clump(1.8), sheen(0.22);
    DUCK_EGG "duck-egg enamel" [0x6A8689, 0x789799, 0x86A9A8, 0x97BAB7, 0xABCAC6, 0xC0DBD5], grain(0.4), fall(0.45), belly(1.2), clump(2.4), sheen(0.45);
    SCOOP_MINT "mint enamel" [0x6E9286, 0x7AA494, 0x86B6A1, 0x98C7B0, 0xAED6C0, 0xC5E6D1], grain(0.4), fall(0.45), belly(1.2), clump(2.4), sheen(0.45);
    SCOOP_CREAM "cream enamel" [0xB3A28D, 0xC1B099, 0xCFBFA6, 0xDCCFB6, 0xE8DFC9, 0xF4EEDC], grain(0.4), fall(0.45), clump(2.4), sheen(0.4);
    LIPSTICK_CORAL "coral enamel" [0x983337, 0xAD423E, 0xC15145, 0xD16552, 0xDB7C65, 0xE4937A], grain(0.4), fall(0.5), belly(1.2), clump(2.4), sheen(0.45);
    DUSK_LILAC "lilac enamel" [0x696386, 0x7B729A, 0x8F81AD, 0xA292BD, 0xB4A3CA, 0xC7B6D7], grain(0.4), fall(0.45), belly(1.2), clump(2.4), sheen(0.45);
    POWDER_PUFF "powder-blue enamel" [0x5C7392, 0x6885A5, 0x7598B9, 0x86ABC9, 0x9BBDD6, 0xB1CFE3], grain(0.4), fall(0.45), belly(1.2), clump(2.4), sheen(0.45);
    NAVY_GLOVE "navy enamel" [0x12192F, 0x1B243E, 0x23304E, 0x2C3C5C, 0x364969, 0x405677], grain(0.4), fall(0.5), belly(1.2), clump(2.2), sheen(0.4);
    /// what one puts on a trolley so that it is found again
    DEPARTURES_GREY "airport grey" [0x777B7F, 0x868A8F, 0x959A9F, 0xA4ABAF, 0xB5BBBF, 0xC5CCCF], grain(0.4), fall(0.4), clump(2.4), sheen(0.25);
    GATE_YELLOW "signboard yellow" [0xB16F23, 0xC18020, 0xD0921D, 0xDBA632, 0xE2BC53, 0xEAD070], grain(0.4), fall(0.4), clump(2.0), sheen(0.3);
    TEA_MATCHA "matcha" [0x586A42, 0x697B4B, 0x7B8C54, 0x8E9C62, 0xA2AC75, 0xB6BD89], grain(0.6), fall(0.45), clump(2.0), sheen(0.2);
    TEA_BLACK "black tea" [0x2D1A11, 0x3A2418, 0x472E20, 0x533A28, 0x604631, 0x6D523B], weave(Weave::Grain), sheen(0.15);
    FACE_POWDER "blush enamel" [0x9F7B81, 0xB28B8E, 0xC49B9A, 0xD4ADA9, 0xE2C1BA, 0xEFD4CC], grain(0.4), fall(0.45), belly(1.2), clump(2.4), sheen(0.45);
    SEAM_BURGUNDY "burgundy enamel" [0x3D0815, 0x4D111D, 0x5F1925, 0x6E252F, 0x7C333A, 0x8A4145], grain(0.4), fall(0.5), belly(1.2), clump(2.2), sheen(0.45);
    /// knitted, and darned at one elbow
    MUSTARD_WOOL "mustard cardigan" [0x804D18, 0x935E1A, 0xA56F1C, 0xB5832B, 0xC29843, 0xCEAD59], grain(0.4), fall(0.4), weave(Weave::Twill), sheen(0.05);
    POOL_TILE "pool tiles" [0x277389, 0x33879A, 0x409AAB, 0x57ADBA, 0x75BFC7, 0x91D1D5], grain(0.3), fall(0.4), belly(1.2), clump(2.4), sheen(0.45);
    PHONE_BOX_RED "telephone red" [0x6C0816, 0x830F19, 0x9B161B, 0xAE2A23, 0xBC4233, 0xCA5843], grain(0.35), fall(0.5), belly(1.2), clump(2.4), sheen(0.45);
    DINNER_CHOCOLATE "dark chocolate" [0x271511, 0x331F18, 0x40281F, 0x4D3226, 0x593D2E, 0x664836], grain(0.4), fall(0.5), belly(1.2), clump(2.4), sheen(0.4);
    NAVY_SUITING "navy suiting" [0x222631, 0x2B313E, 0x353D4C, 0x404859, 0x4C5465, 0x586171], grain(0.4), fall(0.4), clump(2.0), sheen(0.05);
    /// what one wears after eight
    EVENING_SATIN "evening satin" [0x1E1F26, 0x282A33, 0x333540, 0x3E414D, 0x494D5A, 0x555A67], fall(0.6), grain(0.3), belly(1.6), clump(2.6), edge(0.6), sheen(0.5);
    HANDBAG_HIDE "saddle leather" [0x623D2A, 0x744B31, 0x865838, 0x956843, 0xA37953, 0xB08A64], grain(0.6), clump(2.0), fall(0.4), sheen(0.15);
    /// for letters, mostly
    PAPER_KNIFE "paper-knife steel" [0x565B62, 0x6B7076, 0x80858A, 0x969BA0, 0xACB1B5, 0xC4C8CB], fall(0.6), grain(0.3), belly(1.6), clump(3.0), sheen(0.6);
    BOTTLE_HIDE "bottle-green hide" [0x172B1F, 0x213829, 0x2C4633, 0x37543D, 0x436248, 0x507053], grain(0.6), clump(2.0), fall(0.4), sheen(0.15);
    /// it is not leather. It costs more than leather
    COATED_CANVAS "coated canvas" [0x3C291E, 0x4B3425, 0x5A402D, 0x684D36, 0x765B40, 0x84694B], grain(0.4), clump(2.0), fall(0.35), sheen(0.15);
    /// black, sewn into cushions
    QUILTED_HIDE "quilted leather" [0x1B191C, 0x262327, 0x312E33, 0x3E3A40, 0x4C474E, 0x5C565E], fall(0.3), grain(0.3), clump(2.4), sheen(0.35);
    TORTOISE_SHELL "tortoiseshell" [0x4A200E, 0x602F12, 0x763F14, 0x8A5119, 0x9D6525, 0xAF7A31], fall(0.3), weave(Weave::Camo), sheen(0.5);
    BONE_CHINA "bone china" [0x9EA2A8, 0xADB2B7, 0xBDC2C7, 0xCED3D6, 0xDFE3E6, 0xF1F4F6], fall(0.45), grain(0.35), belly(1.2), edge(0.6), clump(2.4), sheen(0.5);
    WILLOW_BLUE "willow-pattern blue" [0x1C2F63, 0x233D76, 0x2B4C8A, 0x365B9A, 0x456CA4, 0x567CAF], grain(0.4), fall(0.5), sheen(0.4);
    OPERA_PLUSH "opera plush" [0x410011, 0x540517, 0x680C1D, 0x791B25, 0x872D30, 0x963D3B], grain(0.5), fall(0.5), belly(1.4), clump(2.0), sheen(0.05);
    BUMPER_CHROME "bumper chrome" [0x44484D, 0x5F6469, 0x7C8186, 0x9A9FA4, 0xBABEC2, 0xDBDEE2], fall(0.6), grain(0.4), belly(1.2), sheen(0.95);
}

// ------------------------------------------------------------- drawings

const CHAIN: &[&str] = &["333.", "1.11", "111."];
/// The house's own: a ring, a cross, a Q and a small flower. People queue for it.
const MONOGRAM: &[&str] = &[".1.", "1.1", ".1.", "1.1", ".1.", "1.1", "111", "1.1", "113", "3.3", ".1.", "3.3"];
const FAIR_ISLE: &[&str] = &["1..1", "2112", "1..1"];
const COLLAR: &[&str] = &["1...", ".1.1", "..1."];

/// Tiles: `size` squares each way, and the grout between them in the first colour. What is too small to be tiled is not.
fn tiled(k: &Skin, q: &Spot) -> Ink {
    let n = k.size as i32 + 1;
    let flat = matches!(q.way, Facing::Side | Facing::End | Facing::Top) && q.h > 3;
    skin::one(q.w > 2 && q.h > 1 && (q.s.rem_euclid(n) == 0 || flat && (q.t + 1).rem_euclid(n) == 0))
}
/// One ribbon tied round it, `size` squares broad, at `at` of the way along, hemmed in the second colour.
fn ribbon(k: &Skin, q: &Spot) -> Ink {
    // (counted in whole squares, so that both its hems are as broad)
    let long = (q.s as f32 / q.along.max(0.02)).round();
    let x = q.s - (long * k.at) as i32;
    if x < 0 || x >= k.size as i32 { skin::LEAVE } else if x == 0 || x == k.size as i32 - 1 { skin::TWO } else { skin::ONE }
}
/// Signs in one row along the middle of a face, one after another out of `rows`, each three squares high. Where a face is
/// lower than `size` there is one stud for each of them: squeezed in whole, they would be so many squares.
fn band(k: &Skin, q: &Spot) -> Ink {
    let (w, all) = (k.rows[0].len() as i32, k.rows.len() as i32 / 3);
    let step = w + k.gap as i32;
    let n = (q.w + k.gap as i32) / step;
    if q.h < k.size as i32 || q.way != Facing::Side {
        return studs(k, q);
    }
    let (x, y) = (q.u - (q.w - n * step + k.gap as i32) / 2, q.v - (q.h - 3) / 2);
    if n < 2 || x < 0 || x / step >= n || x % step >= w || !(0..3).contains(&y) {
        return skin::LEAVE;
    }
    match k.rows[(x / step % all * 3 + y) as usize].as_bytes()[(x % step) as usize] {
        b'1' => skin::ONE,
        b'2' => skin::TWO,
        b'3' => Ink(1, 1),
        _ => skin::LEAVE,
    }
}
/// Studs along the middle, every fourth square, as far from one end as from the other. At least three, or they are only dirt.
fn studs(_: &Skin, q: &Spot) -> Ink {
    let n = (q.w + 1) / 4;
    let x = q.u - (q.w - (n * 4 - 3)) / 2;
    skin::one(n > 2 && q.h > 2 && matches!(q.way, Facing::Side | Facing::Upper) && q.v == (q.h - 1) / 2 && x >= 0 && x < n * 4 && x % 4 == 0)
}
/// Dots, every other row of them between those of the last, and none of them cut in half by an edge.
fn polka(_: &Skin, q: &Spot) -> Ink {
    if q.w < 6 || q.h < 3 || matches!(q.way, Facing::Under | Facing::Lower) || q.u == 0 || q.u == q.w - 1 || q.v == 0 || q.v == q.h - 1 {
        return skin::LEAVE;
    }
    let y = q.v - 1;
    skin::one(y % 2 == 0 && (q.u - (q.w - 1) % 4 / 2 + y / 2 % 2 * 2).rem_euclid(4) == 0)
}
/// Sewn into cushions: the seams run aslant and lie deeper, every cushion has its light, and at every other crossing half-way up there is a stud.
fn cushions(_: &Skin, q: &Spot) -> Ink {
    if q.h < 3 || q.w < 7 || q.way != Facing::Side {
        return skin::LEAVE;
    }
    let (x, y) = (q.u - (q.w - 1) / 2, q.v - (q.h - 1) / 2);
    let n = if q.h < 5 { 4 } else { 6 };
    let (a, b) = ((x + y).rem_euclid(n) == 0, (x - y).rem_euclid(n) == 0);
    if a && b && y == 0 && x % (n * 2) == 0 { skin::ONE } else if a || b { Ink(0, -2) } else { Ink(0, 1) }
}
/// What a plate has round it: a line along the foot and scallops standing on it. And one flower, where there is a place for it.
fn willow(_: &Skin, q: &Spot) -> Ink {
    if q.h < 3 || q.w < 3 || !matches!(q.way, Facing::Side | Facing::End) {
        return skin::LEAVE;
    }
    let up = q.h - 1 - q.v;
    if up == 0 || up == 1 && q.h > 4 && (q.u - (q.w - 1) / 2) % 2 == 0 {
        return skin::ONE;
    }
    let (x, y) = ((q.u - (q.w - 1) / 2).abs(), (q.v - (q.h - 4) / 2).abs());
    if q.w < 8 || q.h < 6 || q.way != Facing::Side { skin::LEAVE } else if x + y == 0 { skin::TWO } else { skin::one(x + y == 1) }
}
/// Small panes in two rows, and the light in the upper corner of each.
fn panes(_: &Skin, q: &Spot) -> Ink {
    let (n, m) = ((q.w - 1) / 3, ((q.h - 1) / 3).min(2));
    if q.h == 3 && q.v == 1 && n > 1 && q.way == Facing::Side {
        let x = q.u - (q.w - n * 3 + 1) / 2;
        return if x < 0 || x >= n * 3 || x % 3 == 2 { skin::LEAVE } else { Ink(1, i32::from(x % 3 == 0)) };
    }
    if n < 2 || m < 1 || q.way != Facing::Side {
        return skin::LEAVE;
    }
    let (x, y) = (q.u - (q.w - n * 3 + 1) / 2, q.v - (q.h - m * 3 + 1) / 2);
    if x < 0 || y < 0 || x >= n * 3 || y >= m * 3 || x % 3 == 2 || y % 3 == 2 { skin::LEAVE } else { Ink(1, i32::from(x % 3 + y % 3 == 0)) }
}
/// A board, on whatever is large enough to be played on.
fn board(k: &Skin, q: &Spot) -> Ink {
    if q.h < 3 || q.w < 4 { skin::LEAVE } else { skin::chequers(k, q) }
}
/// An angle in each corner of whatever has room for four of them.
fn angles(k: &Skin, q: &Spot) -> Ink {
    if q.w < 8 || q.h < 4 || q.way != Facing::Side { skin::LEAVE } else { skin::corners(k, q) }
}

const KEYHOLE: &[&str] = &[".wwwww.", "ww###ww", "ww###ww", "www#www", "vv###vv", "vv###vv", ".uuuuu."];
const Q_LINE: &[&str] = &["xxxx.", "w..w.", "w..w.", "wwww.", "...vv", ".....", "vvvvv"];
const LIPS: &[&str] = &[".vw.wv.", "vwwvwwv", "u#####u", ".uvvvu."];
const HEART: &[&str] = &["vw.vv", "wxvvv", "vvvvu", ".vuu.", "..u.."];
const ROSE_MARK: &[&str] = &[".vwv.", "vuwuv", "vwuvu", ".uvu.", "..d..", ".dd..", "..d.."];
const UMBRELLA: &[&str] = &["...w...", "..xwv..", ".xwwvv.", "xw.w.vv", "...w...", "...w...", "..ww..."];
const CHERRIES: &[&str] = &["..dd.", ".d.d.", "d..d.", "vv.vv", "xv.xv", "uu.uu"];
const SPECTACLES: &[&str] = &["www.www", "w-wvw-w", "vvv.vvv"];

/// What a pattern is drawn in: the button, if it can be told from the body at arm's length, or else whatever can.
fn told(l: &Look) -> Mat {
    let all = [l.accent, l.trim, l.wood, l.dark];
    *all.iter().find(|m| m.apart(&l.metal) > 0.17).unwrap_or_else(|| all.iter().max_by(|a, b| a.apart(&l.metal).total_cmp(&b.apart(&l.metal))).unwrap_or(&l.dark))
}

pub const COAT: Coat = Coat {
    book: &[
        Page { name: "one line", weight: 1.6, least: 0, skin: |l, d| Skin::new(skin::line, told(l), l.trim).size(1.0).gap(*d.pick(&[0.0, 0.0, 2.0])).at(d.range(0.15, 0.55)).over(METAL) },
        Page { name: "corners", weight: 1.3, least: 1, skin: |l, d| Skin::new(angles, told(l), told(l)).size(d.range(2.0, 4.0)).over(METAL) },
        Page { name: "two halves", weight: 1.0, least: 1, skin: |l, d| Skin::new(skin::halves, l.wood, l.accent).lean(*d.pick(&[1.0, -1.0])).at(d.range(0.46, 0.62)).over(METAL) },
        Page { name: "dipped", weight: 0.9, least: 0, skin: |l, d| Skin::new(skin::fade, l.wood, l.wood).size(1.0).at(d.range(0.60, 0.78)).over(METAL) },
        Page { name: "a ribbon", weight: 1.2, least: 1, skin: |l, d| Skin::new(ribbon, told(l), l.trim).size(*d.pick(&[4.0, 5.0])).at(d.range(0.30, 0.66)).over(METAL | WOOD) },
        Page { name: "a chain", weight: 0.9, least: 2, skin: |l, _| Skin::new(band, told(l), told(l)).rows(CHAIN).gap(0.0).size(5.0).over(METAL | WOOD).only(skin::slot(Slot::Frame) | skin::slot(Slot::Stock)) },
        Page { name: "a row of pins", weight: 0.8, least: 1, skin: |l, _| Skin::new(studs, told(l), told(l)).over(METAL) },
        Page { name: "piping", weight: 0.9, least: 2, skin: |l, _| Skin::new(skin::piping, told(l), told(l)).over(METAL) },
        Page { name: "a chequered front", weight: 0.5, least: 3, skin: |l, d| Skin::new(board, l.dark, l.metal).size(2.0).gap(0.6).at(d.range(0.34, 0.46)).over(METAL).only(skin::slot(Slot::Frame)) },
        Page { name: "a stitch", weight: 0.9, least: 0, skin: |l, _| Skin::new(stitches, told(l), told(l)).over(METAL) },
        Page { name: "hatbox rings", weight: 1.0, least: 1, skin: |l, d| Skin::new(skin::stripes, told(l), told(l)).size(1.0).gap(*d.pick(&[2.0, 5.0, 7.0])).over(METAL).only(skin::slot(Slot::Barrel) | skin::slot(Slot::Muzzle)) },
        Page { name: "a tide line", weight: 0.7, least: 1, skin: |l, d| Skin::new(skin::dip, l.wood, told(l)).at(d.range(0.52, 0.66)).over(METAL) },
    ],
    marks: &[
        Stamp::drawn(KEYHOLE).weight(1.4), Stamp::drawn(Q_LINE).weight(1.6), Stamp::drawn(LIPS), Stamp::drawn(HEART).weight(0.8), Stamp::drawn(ROSE_MARK).least(1), Stamp::drawn(UMBRELLA).weight(1.2),
        Stamp::drawn(CHERRIES).least(1).weight(0.8), Stamp::drawn(SPECTACLES).weight(1.2), Stamp::words("SHH", 'w').weight(1.3), Stamp::number(3, 'w').weight(1.2), Stamp::words("NO 7", 'w').least(2).weight(0.6),
        Stamp::words("PTO", 'w').weight(0.5),
    ],
    laid: [8, 20, 45, 70, 90, 0],
    marked: [15, 40, 50, 60, 70, 0],
};

// ------------------------------------------------------------- finishes

/// For what has nobody's mark on it, or so much of its own already that one more would only be in the way.
const UNMARKED: Option<Stamp> = Some(Stamp::drawn(&["."]));
const fn worn(a: Skin) -> [Skin; 2] {
    [a, Skin::none()]
}
/// Sand and olive webbing: it has been to the seaside.
pub fn khaki(d: &mut Dice) -> Look {
    Look { metal: BEACH_ROAD.turned(d.range(-6.0, 8.0)), dark: INSIDE_POCKET, trim: INSIDE_POCKET.toned(1.65, 0.8), wood: SEASIDE_WEBBING.toned(1.1, 1.0), wrap: HANDBAG_HIDE, blade: PAPER_KNIFE, accent: LIPSTICK_CORAL.turned(-14.0), glow: LAMP, ..BARE }
}
/// As in the picture: nothing laid over it, and nobody's mark on it. (A skin that draws nothing is still one, so that none comes
/// out of the book.)
pub fn drab(_: &mut Dice) -> Look {
    Look { metal: GLOVE_BOX, dark: INSIDE_POCKET, trim: CAR_DOOR, wood: CAR_DOOR, wrap: CAR_DOOR, blade: SEAT_BELT, accent: GOLD, glow: LAMP, skin: worn(Skin::new(skin::nothing, GLOVE_BOX, GLOVE_BOX)), mark: UNMARKED, ..BARE }
}
/// The same after ten summers on the shelf behind the back seat: the olive has gone out of it and the black has gone brown.
pub fn faded_drab(d: &mut Dice) -> Look {
    let m = GLOVE_BOX.turned(d.range(-40.0, -26.0)).toned(d.range(1.12, 1.22), 0.42);
    Look { metal: m, dark: INSIDE_POCKET.toned(1.0, 1.2), trim: TEA_BLACK.toned(1.45, 1.1).weave(Weave::Plain), wood: OFFICE_TONER.toned(1.2, 0.6), wrap: TEA_BLACK.weave(Weave::Plain), blade: SEAT_BELT, accent: RUST.weave(Weave::Plain).toned(1.25, 1.15), glow: LAMP, ..BARE }
}
/// Putty, and the blue of carbon paper; and a tab, in the colour of whichever drawer it came out of.
pub fn office_grey(d: &mut Dice) -> Look {
    let tab = *d.pick(&[PHONE_BOX_RED, LIPSTICK_CORAL.turned(-20.0), GATE_YELLOW, TEA_MATCHA]);
    Look { metal: FILING_PUTTY.toned(d.range(0.94, 1.02), 1.0), dark: INSIDE_POCKET.toned(1.0, 0.3), trim: tab, wood: NAVY_SUITING.toned(1.15, 1.7), wrap: OFFICE_TONER.weave(Weave::Check), blade: SEAT_BELT, accent: tab, glow: LAMP, ..BARE }
}
/// The colour of a small car, and the leather that was in it.
pub fn duck_egg(d: &mut Dice) -> Look {
    Look { metal: DUCK_EGG.turned(d.range(-8.0, 8.0)), dark: NAVY_GLOVE.toned(0.9, 0.7), trim: BUMPER_CHROME, wood: HANDBAG_HIDE.toned(1.08, 1.0), wrap: HANDBAG_HIDE, blade: PAPER_KNIFE, accent: GOLD, glow: LAMP, ..BARE }
}
/// Good leather with a stitch along it. The leather is one of four.
pub fn handbag(d: &mut Dice) -> Look {
    let m = *d.pick(&[HANDBAG_HIDE, SEAM_BURGUNDY.sheen(0.15).toned(1.12, 0.9), BOTTLE_HIDE, NAVY_SUITING.sheen(0.15).toned(1.0, 1.5)]);
    let stitched = Skin::new(stitches, SCOOP_CREAM, SCOOP_CREAM).over(METAL);
    Look { metal: m, dark: INSIDE_POCKET, trim: GOLD, wood: DINNER_CHOCOLATE, wrap: m.toned(0.74, 1.0).weave(Weave::Plate), blade: PAPER_KNIFE, accent: GOLD, glow: LAMP, skin: worn(stitched), ..BARE }
}
/// Every other square along the upper edge; and along the lower one, where that is far enough off.
fn stitches(_: &Skin, q: &Spot) -> Ink {
    skin::one(q.h > 2 && q.w > 5 && q.way == Facing::Side && (q.v == 0 || q.v == q.h - 1 && q.h > 4) && q.s & 1 == 0)
}
/// A shirt front, studs, and black with something of midnight, plums or bottles in it.
pub fn evening_black(d: &mut Dice) -> Look {
    let (hue, deep) = *d.pick(&[(0.0, 1.5), (55.0, 2.2), (-90.0, 1.8)]);
    let m = EVENING_SATIN.turned(hue).toned(0.98, deep);
    Look { metal: m, dark: INSIDE_POCKET.toned(0.75, 0.4), trim: SILVER, wood: BONE_CHINA.toned(0.97, 0.7), wrap: QUILTED_HIDE.weave(Weave::Plain), blade: PAPER_KNIFE, accent: GOLD, glow: LAMP, ..BARE }
}
pub fn rose_gold(d: &mut Dice) -> Look {
    Look { metal: ROSE.turned(d.range(-6.0, 6.0)), dark: SEAM_BURGUNDY.toned(0.7, 0.6), trim: BUMPER_CHROME, wood: SCOOP_CREAM, wrap: FACE_POWDER.toned(0.95, 1.0), blade: PAPER_KNIFE, accent: PEARL, glow: LAMP, ..BARE }
}
/// Pearl, on gold, on black. It has its own small case and its own small key.
pub fn mother_of_pearl(d: &mut Dice) -> Look {
    let shell = PEARL.fleck((*d.pick(&[0x9EC6CC, 0xD9B4C4, 0xB9CDA8]), 0.24)).grain(0.6).clump(2.2);
    Look { metal: shell, dark: INSIDE_POCKET.toned(0.9, 0.4), trim: GOLD, wood: GOLD.toned(0.9, 0.95), wrap: EVENING_SATIN, blade: PAPER_KNIFE, accent: POOL_TILE.toned(0.85, 1.1), glow: LAMP, ..BARE }
}

/// As it is sold on the front, two scoops at a time.
pub fn mint_and_cream(d: &mut Dice) -> Look {
    Look { metal: SCOOP_MINT.turned(d.range(-10.0, 8.0)), dark: DINNER_CHOCOLATE, trim: BUMPER_CHROME, wood: SCOOP_CREAM, wrap: SCOOP_CREAM.toned(0.94, 1.1), blade: PAPER_KNIFE, accent: LIPSTICK_CORAL, glow: LAMP, ..BARE }
}
/// The shade is called after somebody who sued.
pub fn coral_lipstick(d: &mut Dice) -> Look {
    Look { metal: LIPSTICK_CORAL.turned(d.range(1.0, 8.0)), dark: INSIDE_POCKET.toned(0.9, 0.5), trim: GOLD, wood: OFFICE_TONER.toned(0.85, 0.6), wrap: QUILTED_HIDE, blade: PAPER_KNIFE, accent: SCOOP_CREAM, glow: LAMP, ..BARE }
}
/// Lilac going over into the dark, and the first star.
pub fn lilac_dusk(d: &mut Dice) -> Look {
    let night = DUSK_LILAC.turned(d.range(-14.0, 6.0)).toned(0.52, 1.35);
    let dusk = Skin::new(skin::fade, night, night).size(4.0).at(d.range(0.50, 0.62)).over(METAL);
    Look { metal: DUSK_LILAC.turned(d.range(-8.0, 10.0)), dark: night.toned(0.55, 0.9), trim: BONE_CHINA, wood: night, wrap: DUSK_LILAC.toned(0.78, 0.7), blade: PAPER_KNIFE, accent: GATE_YELLOW.toned(1.05, 0.9), glow: LAMP, skin: worn(dusk), ..BARE }
}
pub fn powder_blue(d: &mut Dice) -> Look {
    Look { metal: POWDER_PUFF.turned(d.range(-8.0, 8.0)), dark: NAVY_GLOVE.toned(0.7, 0.7), trim: SCOOP_CREAM, wood: NAVY_GLOVE.toned(1.15, 1.0), wrap: NAVY_GLOVE.toned(1.3, 0.9).weave(Weave::Check), blade: PAPER_KNIFE, accent: PHONE_BOX_RED, glow: LAMP, ..BARE }
}
/// Black and white, two squares by two. It is always somebody's move.
pub fn checkmate(d: &mut Dice) -> Look {
    let board = Skin::new(board, OFFICE_TONER.toned(0.85, 0.5), OFFICE_TONER).size(2.0).gap(0.0).over(METAL).only(skin::slot(Slot::Frame) | skin::slot(Slot::Stock));
    let felt = *d.pick(&[PHONE_BOX_RED, BOTTLE_HIDE.toned(1.25, 1.4), GATE_YELLOW]);
    Look { metal: SCOOP_CREAM.toned(0.97, 0.8), dark: INSIDE_POCKET.toned(0.9, 0.4), trim: BUMPER_CHROME, wood: OFFICE_TONER.toned(0.85, 0.5), wrap: felt, blade: PAPER_KNIFE, accent: felt, glow: LAMP, skin: worn(board), mark: UNMARKED, ..BARE }
}
/// Good cloth. It does not raise its voice, and it charges by the hour.
pub fn pinstripe(d: &mut Dice) -> Look {
    let suit = *d.pick(&[NAVY_SUITING.toned(0.92, 1.4), NAVY_SUITING.toned(1.0, 0.3), NAVY_SUITING.turned(-55.0).toned(0.92, 1.1)]);
    let chalk = suit.toned(1.75, 0.6);
    let chalk = Skin::new(skin::stripes, chalk, chalk).size(1.0).gap(3.0).over(METAL);
    Look { metal: suit, dark: INSIDE_POCKET.toned(0.85, 0.5), trim: BUMPER_CHROME, wood: TEA_BLACK.toned(1.35, 1.2), wrap: TEA_BLACK, blade: PAPER_KNIFE, accent: GOLD, glow: LAMP, skin: worn(chalk), ..BARE }
}
/// (Not in red with cream: that would be the telephone box, wherever a frame is too small for dots.)
pub fn polka_dots(d: &mut Dice) -> Look {
    let (m, w) = *d.pick(&[(LIPSTICK_CORAL.turned(16.0), NAVY_GLOVE), (NAVY_GLOVE.toned(1.15, 1.1), LIPSTICK_CORAL), (SCOOP_CREAM, PHONE_BOX_RED), (FACE_POWDER, SEAM_BURGUNDY)]);
    let dot = if m.light() > 0.7 { w } else { SCOOP_CREAM };
    let spots = Skin::new(polka, dot, dot).over(METAL);
    Look { metal: m, dark: INSIDE_POCKET.toned(0.9, 0.5), trim: BUMPER_CHROME, wood: dot, wrap: dot.toned(0.92, 1.0), blade: PAPER_KNIFE, accent: GOLD, glow: LAMP, skin: worn(spots), ..BARE }
}
/// One sees them in windows, on a little stand, with no price. The lining is burgundy.
pub fn quilted(d: &mut Dice) -> Look {
    let gold = if d.chance(0.6) { GOLD } else { SILVER };
    let sewn = Skin::new(cushions, gold, gold).over(METAL).only(skin::slot(Slot::Frame));
    Look { metal: QUILTED_HIDE.toned(1.12, 0.8), dark: INSIDE_POCKET.toned(0.8, 0.4), trim: gold, wood: SEAM_BURGUNDY.toned(1.12, 1.0), wrap: QUILTED_HIDE.toned(0.85, 1.0), blade: PAPER_KNIFE, accent: gold, glow: LAMP, skin: worn(sewn), mark: UNMARKED, ..BARE }
}
/// Nine in ten of them are copies. This is one of the nine, or else it is not.
pub fn monogram(d: &mut Dice) -> Look {
    let signs = Skin::new(band, GOLD, GOLD).rows(MONOGRAM).gap(1.0).size(5.0).over(METAL).only(skin::slot(Slot::Frame) | skin::slot(Slot::Barrel));
    Look { metal: COATED_CANVAS.turned(d.range(-4.0, 4.0)).toned(0.94, 1.0), dark: INSIDE_POCKET.toned(0.8, 0.7), trim: GOLD, wood: BEACH_ROAD.toned(1.06, 1.1), wrap: BEACH_ROAD.toned(0.98, 1.1), blade: PAPER_KNIFE, accent: GOLD, glow: LAMP, skin: worn(signs), mark: UNMARKED, ..BARE }
}
/// Grey, with a yellow line, and gate closes in ten minutes.
pub fn airport_grey(d: &mut Dice) -> Look {
    let line = Skin::new(skin::line, GATE_YELLOW, GATE_YELLOW).size(1.0).gap(0.0).at(d.range(0.3, 0.6)).over(METAL);
    Look { metal: DEPARTURES_GREY.toned(d.range(0.82, 0.88), 1.0), dark: OFFICE_TONER.toned(0.72, 0.6), trim: GATE_YELLOW, wood: OFFICE_TONER.toned(1.1, 1.0), wrap: OFFICE_TONER, blade: SEAT_BELT, accent: GATE_YELLOW, glow: LAMP, skin: worn(line), ..BARE }
}
/// Tiled. No running, no diving, no firearms.
pub fn swimming_pool(d: &mut Dice) -> Look {
    let grout = Skin::new(tiled, BONE_CHINA, BONE_CHINA).size(3.0).over(METAL);
    Look { metal: POOL_TILE.turned(d.range(-14.0, 0.0)), dark: NAVY_GLOVE.toned(0.8, 0.8), trim: BUMPER_CHROME, wood: BONE_CHINA, wrap: NAVY_GLOVE, blade: PAPER_KNIFE, accent: LIPSTICK_CORAL.turned(20.0).toned(1.15, 1.2), glow: LAMP, skin: worn(grout), ..BARE }
}
/// Whisked, not stirred.
pub fn matcha(d: &mut Dice) -> Look {
    Look { metal: TEA_MATCHA.turned(d.range(-14.0, -2.0)).toned(1.0, 1.2), dark: TEA_BLACK.toned(0.7, 0.8), trim: SCOOP_CREAM, wood: TEA_BLACK.toned(1.15, 1.0), wrap: SCOOP_CREAM.toned(0.92, 1.1), blade: PAPER_KNIFE, accent: SCOOP_CREAM, glow: LAMP, ..BARE }
}
/// One colour as far as the seam, and the other after it.
pub fn blush_and_burgundy(d: &mut Dice) -> Look {
    let two = Skin::new(skin::halves, SEAM_BURGUNDY.toned(1.15, 1.0), GOLD).lean(if d.chance(0.5) { 1.0 } else { -1.0 }).at(d.range(0.42, 0.56)).over(METAL | WOOD);
    Look { metal: FACE_POWDER, dark: SEAM_BURGUNDY.toned(0.62, 0.6), trim: GOLD, wood: FACE_POWDER.toned(0.82, 1.1), wrap: SEAM_BURGUNDY, blade: PAPER_KNIFE, accent: GOLD, glow: LAMP, skin: worn(two), ..BARE }
}
/// His mother's. She wants it back.
pub fn mustard_cardigan(d: &mut Dice) -> Look {
    let band = Skin::new(band, SCOOP_CREAM, PHONE_BOX_RED.toned(0.9, 0.9)).rows(if d.chance(0.5) { FAIR_ISLE } else { COLLAR }).gap(0.0).size(5.0).over(METAL);
    Look { metal: MUSTARD_WOOL.weave(Weave::Plain).clump(1.4).turned(d.range(-6.0, 6.0)), dark: TEA_BLACK.toned(0.72, 0.8), trim: SCOOP_CREAM, wood: TEA_BLACK.toned(1.2, 1.0), wrap: MUSTARD_WOOL.toned(0.72, 0.9), blade: SEAT_BELT, accent: PHONE_BOX_RED, glow: LAMP, skin: worn(band), mark: UNMARKED, ..BARE }
}
/// White, with a stripe of the firm's own colour along the door. To be brought back with a full tank.
pub fn hire_car(d: &mut Dice) -> Look {
    let firm = *d.pick(&[LIPSTICK_CORAL.turned(-20.0).toned(1.08, 1.15), POWDER_PUFF.toned(0.72, 1.7), SCOOP_MINT.toned(0.70, 2.2), PHONE_BOX_RED]);
    let door = Skin::new(skin::line, firm, firm).size(1.0).gap(2.0).at(0.6).over(METAL);
    Look { metal: BONE_CHINA.toned(0.99, 0.8), dark: OFFICE_TONER.toned(0.72, 0.6), trim: firm, wood: OFFICE_TONER.toned(1.2, 0.8), wrap: OFFICE_TONER.toned(0.9, 0.7), blade: SEAT_BELT, accent: firm, glow: LAMP, skin: worn(door), ..BARE }
}
/// Black, and an amber light on the roof if one is lucky.
pub fn last_cab_home(d: &mut Dice) -> Look {
    let band = Skin::new(skin::chequers, GATE_YELLOW, INSIDE_POCKET).size(1.0).gap(0.2).at(d.range(0.52, 0.66)).over(METAL);
    Look { metal: OFFICE_TONER.toned(1.1, 0.4), dark: INSIDE_POCKET.toned(0.75, 0.6), trim: BUMPER_CHROME, wood: GATE_YELLOW, wrap: TEA_BLACK, blade: PAPER_KNIFE, accent: GATE_YELLOW, glow: LAMP, skin: worn(band), ..BARE }
}
/// Red, with small panes. It takes coins.
pub fn telephone_red(d: &mut Dice) -> Look {
    let glass = DUCK_EGG.toned(1.02, 0.6);
    let door = Skin::new(panes, glass, glass).over(METAL).only(skin::slot(Slot::Frame));
    Look { metal: PHONE_BOX_RED.turned(d.range(-1.0, 5.0)), dark: INSIDE_POCKET.toned(0.8, 0.4), trim: GOLD, wood: BONE_CHINA.toned(0.96, 0.6), wrap: INSIDE_POCKET.toned(1.05, 0.4), blade: PAPER_KNIFE, accent: GOLD, glow: LAMP, skin: worn(door), mark: UNMARKED, ..BARE }
}
/// Thin, dark, and green in the middle. One each.
pub fn after_dinner_mint(d: &mut Dice) -> Look {
    let filling = Skin::new(skin::line, SCOOP_MINT.toned(1.0, 1.3), SCOOP_MINT).size(1.0).gap(0.0).at(0.5).over(METAL);
    Look { metal: DINNER_CHOCOLATE.toned(d.range(1.15, 1.25), 1.1), dark: DINNER_CHOCOLATE.toned(0.62, 0.8), trim: GOLD, wood: SCOOP_MINT.toned(0.62, 1.5), wrap: DINNER_CHOCOLATE, blade: PAPER_KNIFE, accent: SCOOP_MINT, glow: LAMP, skin: worn(filling), ..BARE }
}
/// It never came off a tortoise, and nobody has ever said it did.
pub fn tortoiseshell(d: &mut Dice) -> Look {
    Look { metal: TORTOISE_SHELL.turned(d.range(-5.0, 5.0)), dark: INSIDE_POCKET.toned(0.8, 0.7), trim: GOLD, wood: SCOOP_CREAM, wrap: DINNER_CHOCOLATE, blade: PAPER_KNIFE, accent: SCOOP_CREAM, glow: LAMP, ..BARE }
}
/// For visitors. It is counted before they come and after they have left.
pub fn the_good_china(d: &mut Dice) -> Look {
    let blue = WILLOW_BLUE.turned(d.range(-8.0, 8.0));
    let rim = Skin::new(willow, blue, GOLD).over(METAL);
    Look { metal: BONE_CHINA, dark: blue.toned(0.62, 0.9), trim: GOLD, wood: blue, wrap: blue.toned(0.85, 1.0), blade: PAPER_KNIFE, accent: GOLD, glow: LAMP, skin: worn(rim), mark: UNMARKED, ..BARE }
}
/// Plush, gilt and pearls, and somebody dies in the last act.
pub fn a_box_at_the_opera(d: &mut Dice) -> Look {
    let gilt = GOLD.toned(d.range(0.94, 1.04), 1.0);
    let edge = Skin::new(skin::piping, gilt, PEARL).over(METAL);
    Look { metal: OPERA_PLUSH.turned(d.range(-6.0, 4.0)).toned(1.1, 1.0), dark: INSIDE_POCKET.toned(0.75, 0.5), trim: PEARL, wood: gilt, wrap: OPERA_PLUSH.toned(0.8, 0.9).weave(Weave::Hide), blade: PAPER_KNIFE, accent: gilt, glow: LAMP, skin: worn(edge), ..BARE }
}
