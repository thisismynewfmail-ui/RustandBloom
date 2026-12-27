//! Cinderlock Works: red brass, black iron and steam. What it paints with.
//!
//! Off `concept_rifle_01`, `concept_shotgun_scrap_00`, `concept_steampunk_00` and `concept_minigun_00`: brass that goes from ochre
//! through copper to ox-blood as it goes down a face, iron that is nearly black and has a little brown in it, oak that has
//! drunk oil. Whatever else they paint, those three can be told from one another across a street.

use super::*;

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
    "..D..",
    ".DE..",
    ".DEED",
    "eeeee",
    "ed#de",
    "ed#de",
    "ddddd",
];
const COG: &[&str] = &[
    ".e.e.",
    "eeeee",
    ".e#e.",
    "ddddd",
    ".d.d.",
];
const GAUGE: &[&str] = &[
    ".fff.",
    "f+wwf",
    "f+#wf",
    "e+++e",
    ".eee.",
];
const TEETH: &[&str] = &["1.1.", "1111"];
const PICKS: &[&str] = &["11.11", "1.1.1", "..1..", "..1.."];
const RIVETS: &[&str] = &["3...", "-..."];

pub const COAT: Coat = Coat {
    book: &[
        // lined out by hand, as an engine is
        Page { name: "lined", weight: 1.6, least: 1, skin: |l, d| Skin::new(skin::line, l.trim, l.accent).size(1.0).gap(*d.pick(&[0.0, 2.0])).at(d.range(0.2, 0.6)).over(METAL | DARK | WOOD) },
        Page { name: "corners", weight: 1.4, least: 1, skin: |l, d| Skin::new(skin::corners, l.trim, l.trim).size(d.range(2.0, 4.0)).over(METAL | DARK | WOOD) },
        Page { name: "a row of rivets", weight: 1.4, least: 0, skin: |l, _| Skin::new(skin::frieze, l.trim, l.dark).rows(RIVETS).over(METAL | DARK) },
        Page { name: "mind the front", weight: 0.9, least: 0, skin: |_, _| Skin::new(front, LOOK_OUT, WORKS_BLACK).size(2.0).gap(2.0).lean(1.0).at(0.74).over(METAL | DARK | TRIM) },
        Page { name: "cog teeth", weight: 0.9, least: 2, skin: |l, _| Skin::new(skin::frieze, l.trim, l.trim).rows(TEETH).over(METAL | DARK) },
        Page { name: "picks", weight: 0.7, least: 2, skin: |l, _| Skin::new(skin::frieze, l.trim, l.accent).rows(PICKS).gap(2.0).over(METAL | WOOD) },
        Page { name: "out of the fire", weight: 0.9, least: 2, skin: |_, d| Skin::new(skin::fade, HOT_IRON, HOT_IRON).size(4.0).at(d.range(0.80, 0.90)).over(METAL | DARK | TRIM) },
        Page { name: "chimney rings", weight: 1.0, least: 1, skin: |l, d| Skin::new(skin::stripes, l.trim, l.trim).size(1.0).gap(*d.pick(&[5.0, 7.0])).over(METAL | DARK).only(skin::slot(Slot::Barrel) | skin::slot(Slot::Muzzle)) },
        Page { name: "flames", weight: 0.6, least: 3, skin: |l, d| Skin::new(skin::flames, l.accent, l.trim).at(d.range(0.45, 0.7)).over(METAL | DARK) },
        Page { name: "a seam of it", weight: 0.6, least: 3, skin: |l, d| Skin::new(skin::cracks, l.trim, l.trim).size(d.range(7.0, 10.0)).over(METAL | DARK) },
    ],
    marks: &[
        Stamp::drawn(HAMMERS), Stamp::drawn(LOCK).least(1), Stamp::drawn(COG).weight(1.4), Stamp::drawn(GAUGE).least(2),
        Stamp::number(2, 'e').weight(1.6), Stamp::number(3, 'e').weight(1.2), Stamp::words("CW", 'e').weight(1.2), Stamp::words("HOT", 'E').weight(0.8), Stamp::words("PIT 4", 'e').weight(0.6),
    ],
    laid: [10, 26, 50, 74, 92, 0],
    marked: [16, 42, 52, 60, 70, 0],
};
/// Stripes, but only from `at` of the way on: for the end that one had better not touch.
fn front(k: &Skin, q: &Spot) -> Ink {
    if q.along < k.at { skin::LEAVE } else if skin::stripes(k, q) == skin::ONE { skin::ONE } else { skin::TWO }
}

// ------------------------------------------------------------- finishes

pub fn red_brass(_: &mut Dice) -> Look {
    Look { metal: WORKS_IRON.toned(1.3, 0.7), dark: WORKS_IRON, trim: WORKS_BRASS, wood: PIT_OAK, wrap: PIT_CHEQUER, blade: EDGE_DARK, accent: STEEL, glow: LAMP, ..BARE }
}
/// Nobody has cleaned it since it was new, and the lamp drips.
pub fn soot_and_tallow(d: &mut Dice) -> Look {
    let runs = Skin::new(skin::drips, TALLOW, TALLOW).size(d.range(2.0, 4.0)).over(METAL | DARK);
    Look { metal: WORKS_BLACK.toned(1.45, 0.6), dark: WORKS_BLACK.toned(0.85, 0.5), trim: WORKS_BRASS.stained(0x4A3426, d.range(0.34, 0.46)), wood: PIT_OAK.toned(0.8, 0.6), wrap: LEATHER.toned(0.7, 0.8), blade: EDGE_RUST, accent: TALLOW, glow: LAMP, skin: [runs, Skin::none()], ..BARE }
}
/// Up to there the water stood.
pub fn out_of_the_flooded_pit(d: &mut Dice) -> Look {
    let water = Skin::new(skin::dip, DROWNED_IRON, TIDE_MARK).at(d.range(0.42, 0.66)).over(METAL | DARK | TRIM);
    Look { metal: WORKS_IRON.toned(1.1, 0.8), dark: WORKS_BLACK, trim: WORKS_BRASS.stained(0x5E8272, d.range(0.30, 0.5)), wood: DRIFT.toned(0.72, 1.0), wrap: CORD.toned(0.8, 0.9), blade: EDGE_RUST, accent: DROWNED_IRON, glow: LAMP, skin: [water, Skin::none()], ..BARE }
}
pub fn zinc_bath(d: &mut Dice) -> Look {
    Look { metal: ZINC_BATH.toned(d.range(0.82, 1.0), 1.0), dark: WORKS_BLACK, trim: WORKS_BRASS, wood: PIT_OAK, wrap: TAPE, blade: EDGE, accent: ZINC_BATH.toned(1.15, 1.0).weave(Weave::Plain), glow: LAMP, ..BARE }
}
pub fn black_lead(d: &mut Dice) -> Look {
    Look { metal: BLACK_LEAD.toned(d.range(1.0, 1.15), 1.0), dark: WORKS_BLACK.toned(0.9, 0.7), trim: *d.pick(&[STEEL.toned(1.1, 0.8), SCOURED_BRASS]), wood: PIT_OAK, wrap: PIT_CHEQUER, blade: EDGE, accent: SCOURED_BRASS, glow: LAMP, ..BARE }
}
/// Green, lined out in gold: the engine itself.
pub fn engine_green(d: &mut Dice) -> Look {
    let green = ENGINE_GREEN.turned(d.range(-14.0, 18.0)).toned(d.range(0.95, 1.2), 1.0);
    let lined = Skin::new(skin::line, SCOURED_BRASS, SCOURED_BRASS).size(1.0).gap(0.0).at(0.3).over(METAL);
    Look { metal: green, dark: WORKS_BLACK, trim: WORKS_BRASS, wood: PIT_OAK, wrap: PIT_CHEQUER, blade: EDGE_DARK, accent: OX_BLOOD.toned(1.1, 1.0), glow: LAMP, skin: [lined, Skin::none()], ..BARE }
}
/// Red, with black corners: the trucks behind it.
pub fn ox_blood(d: &mut Dice) -> Look {
    let red = OX_BLOOD.turned(d.range(-6.0, 10.0)).toned(d.range(0.95, 1.15), 1.0);
    let edged = Skin::new(skin::corners, WORKS_BLACK, WORKS_BRASS).size(3.0).over(METAL);
    Look { metal: red, dark: WORKS_BLACK, trim: WORKS_IRON.toned(1.35, 0.7), wood: PIT_OAK.toned(0.85, 0.7), wrap: LEATHER.toned(0.8, 0.8), blade: EDGE_DARK, accent: SCOURED_BRASS, glow: LAMP, skin: [edged, Skin::none()], ..BARE }
}
pub fn scoured_copper(d: &mut Dice) -> Look {
    Look { metal: COPPER.turned(d.range(-5.0, 5.0)), dark: WORKS_BLACK, trim: SCOURED_BRASS, wood: PIT_OAK, wrap: CHEQUER, blade: EDGE, accent: SILVER, glow: LAMP, ..BARE }
}
/// Brass from one end to the other, and somebody else polishes it.
pub fn the_foremans_own(d: &mut Dice) -> Look {
    let other = *d.pick(&[OX_BLOOD.toned(1.2, 1.1), ENGINE_GREEN.toned(1.15, 1.1), ENGINE_BLUE]);
    Look { metal: SCOURED_BRASS.toned(d.range(0.92, 1.02), 1.0), dark: WORKS_BLACK, trim: other, wood: PIT_OAK.toned(1.2, 1.1), wrap: LEATHER, blade: EDGE, accent: COACH_CREAM, glow: LAMP, ..BARE }
}
pub fn gold_let_into_black(d: &mut Dice) -> Look {
    let gold = GOLD.toned(d.range(0.96, 1.06), 1.0);
    let vine = if d.chance(0.5) { Skin::new(skin::serpent, gold, gold).size(1.0).gap(8.0).lean(1.0) } else { Skin::new(skin::frieze, gold, gold).rows(&["1..1", ".11.", "1..1"]).gap(1.0) };
    Look { metal: WORKS_BLACK.toned(1.25, 0.8), dark: WORKS_BLACK.toned(0.8, 0.8), trim: gold, wood: PIT_OAK.toned(1.1, 1.2), wrap: OX_BLOOD.weave(Weave::Wrap), blade: SILVER, accent: OX_BLOOD.toned(1.3, 1.2), glow: LAMP, skin: [vine.over(METAL | DARK), Skin::none()], ..BARE }
}
/// The engine that runs once a year.
pub fn engine_blue(d: &mut Dice) -> Look {
    let blue = ENGINE_BLUE.turned(d.range(-12.0, 12.0)).toned(d.range(0.95, 1.15), 1.0);
    let lined = Skin::new(skin::line, COACH_CREAM, OX_BLOOD.toned(1.3, 1.1)).size(1.0).gap(2.0).at(0.25).over(METAL);
    Look { metal: blue, dark: WORKS_BLACK, trim: SCOURED_BRASS, wood: PIT_OAK, wrap: LEATHER, blade: EDGE, accent: OX_BLOOD.toned(1.2, 1.0), glow: LAMP, skin: [lined, Skin::none()], ..BARE }
}
/// Cream above, brown below: how the manager travels.
pub fn first_class(d: &mut Dice) -> Look {
    let low = OX_BLOOD.turned(d.range(0.0, 16.0)).toned(0.9, 0.85);
    let two = Skin::new(skin::dip, low, SCOURED_BRASS).at(d.range(0.5, 0.62)).over(METAL);
    Look { metal: COACH_CREAM, dark: WORKS_BLACK, trim: SCOURED_BRASS, wood: PIT_OAK.toned(1.15, 1.0), wrap: LEATHER, blade: EDGE, accent: low, glow: LAMP, skin: [two, Skin::none()], ..BARE }
}
/// Yellow and black, for whoever is standing in front of it.
pub fn look_out_below(d: &mut Dice) -> Look {
    let bars = Skin::new(skin::stripes, WORKS_BLACK, WORKS_BLACK).size(2.0).gap(3.0).lean(if d.chance(0.5) { 1.0 } else { -1.0 }).over(METAL);
    Look { metal: LOOK_OUT.turned(d.range(-8.0, 6.0)), dark: WORKS_BLACK, trim: WORKS_IRON.toned(1.2, 0.8), wood: PIT_OAK, wrap: TAPE, blade: EDGE_DARK, accent: OX_BLOOD.toned(1.3, 1.2), glow: LAMP, skin: [bars, Skin::none()], ..BARE }
}
/// Sheet by sheet, a rivet in every corner.
pub fn boiler_plate(d: &mut Dice) -> Look {
    Look { metal: WORKS_IRON.toned(d.range(1.0, 1.3), 0.9).weave(Weave::Plate).grain(0.6), dark: WORKS_BLACK, trim: WORKS_BRASS.weave(Weave::Plate), wood: WORKS_IRON.toned(0.9, 1.0), wrap: PIT_CHEQUER, blade: EDGE_DARK, accent: SCOURED_BRASS, glow: HOT_IRON, ..BARE }
}
/// It has been fired until it glows, and nobody waited.
pub fn not_yet_cold(d: &mut Dice) -> Look {
    let heat = Skin::new(skin::fade, HOT_IRON, HOT_IRON).size(6.0).at(d.range(0.66, 0.80)).over(METAL | DARK | TRIM);
    Look { metal: WORKS_BLACK.toned(1.35, 1.0), dark: WORKS_BLACK.toned(0.85, 0.9), trim: WORKS_IRON.toned(1.3, 1.2), wood: PIT_OAK.toned(0.75, 0.7), wrap: TAPE, blade: EDGE_DARK, accent: HOT_IRON, glow: HOT_IRON, skin: [heat, Skin::none()], ..BARE }
}
/// Black rock, and what everybody is down there for.
pub fn mother_lode(d: &mut Dice) -> Look {
    let seam = Skin::new(skin::cracks, GOLD, SCOURED_BRASS).size(d.range(7.0, 10.0)).over(METAL | WOOD);
    Look { metal: WORKS_BLACK.toned(1.4, 0.7).weave(Weave::Stone), dark: WORKS_BLACK.toned(0.8, 0.6), trim: GOLD, wood: WORKS_BLACK.toned(1.25, 0.8).weave(Weave::Stone), wrap: LEATHER, blade: SILVER, accent: GOLD, glow: LAMP, skin: [seam, Skin::none()], ..BARE }
}
