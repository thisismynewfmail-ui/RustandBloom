//! The ones before: black stone, from before anybody. What it paints with.
//!
//! Large quiet planes, a light edge where two of them meet, and gold in lines that nobody has ever found a bend in. It is the
//! calmest paint there is: hardly any grain, no flecks, and whatever is drawn is drawn with a ruler. What sets one stone off
//! from the next is another stone.

use super::*;

mats! {
    /// what most of it is: black, a little violet in it, and grey along the edge
    ELDER_STONE "black stone" [0x19191F, 0x23222A, 0x2D2C35, 0x373741, 0x42424D, 0x4D4D59], fall(0.4), grain(0.25), clump(5.0), edge(1.4), belly(0.6), sheen(0.2);
    /// the second stone of the black ones: the same quarry, further up
    ELDER_ASHLAR "grey ashlar" [0x3C3C48, 0x474855, 0x535461, 0x5F616E, 0x6C6D7C, 0x797B89], fall(0.4), grain(0.25), clump(5.0), edge(1.2), belly(0.6), sheen(0.2);
    /// and the third, from below, where it is no colour at all until one holds a lamp to it
    ELDER_DUSK "dusk stone" [0x201433, 0x2B1E41, 0x372850, 0x43335F, 0x4F3F6E, 0x5B4A7E], fall(0.4), grain(0.25), clump(5.0), edge(1.0), belly(0.6), sheen(0.3);
    ELDER_GOLD "thin gold" [0x87571F, 0x986B2D, 0xA97F3C, 0xBA944C, 0xCAA95D, 0xD9BF6E], fall(0.4), grain(0.2), clump(5.0), edge(0.6), sheen(0.75);
    /// for whatever is as pale as gold is itself
    ELDER_REDGOLD "red gold" [0x733C25, 0x854D32, 0x975F3F, 0xA9714C, 0xBB845A, 0xCE9869], fall(0.4), grain(0.2), clump(5.0), edge(0.6), sheen(0.7);
    ELDER_CHIP "where the stone was struck" [0x4C4C55, 0x5B5B64, 0x6A6B73, 0x7A7B83, 0x8A8B94, 0x9B9CA4], fall(0.5), clump(3.0), grain(0.4), belly(0.8), sheen(0.3);
    ELDER_BONE "bone gone brown" [0x5D4936, 0x6B5741, 0x79654D, 0x887459, 0x968366, 0xA59372], grain(0.4), clump(4.0), fall(0.35), sheen(0.2);
    ELDER_BASALT "basalt" [0x3B3B3C, 0x464647, 0x515253, 0x5D5E5E, 0x696A6A, 0x767776], fall(0.4), grain(0.5), clump(4.0), edge(0.8), belly(0.6), sheen(0.15);
    /// it grows in columns, and somebody has let it
    ELDER_COLUMNS "basalt, in columns" [0x26201E, 0x302A27, 0x3A3431, 0x453E3B, 0x504945, 0x5B534F], fall(0.3), grain(0.2), belly(0.4), weave(Weave::Ribs), sheen(0.15);
    ELDER_DULL "where the gold was" [0x6A4A2C, 0x785835, 0x86663F, 0x94754A, 0xA28456, 0xB09463], fall(0.4), grain(0.4), clump(3.0), sheen(0.3);
    ELDER_SERPENT "serpentine" [0x0D2D21, 0x16392A, 0x204533, 0x2A513C, 0x355D45, 0x406A4F], fall(0.4), grain(0.35), clump(5.0), edge(1.2), belly(0.7), sheen(0.4);
    ELDER_LICHEN "pale serpentine" [0x3B5536, 0x4A633F, 0x5A7148, 0x6B8051, 0x7C8E5B, 0x8F9D64], fall(0.4), grain(0.35), clump(5.0), edge(1.0), belly(0.7), sheen(0.3);
    ELDER_ALABASTER "alabaster" [0xB4997D, 0xC0AA90, 0xCCBBA3, 0xD9CCB7, 0xE6DDCB, 0xF4EEE0], fall(0.45), grain(0.3), clump(6.0), edge(0.8), belly(0.7), sheen(0.3);
    ELDER_HONEY "honey stone" [0x8A5D3E, 0x986D4A, 0xA67D57, 0xB48D65, 0xC19E73, 0xCFAE82], fall(0.4), grain(0.3), clump(6.0), edge(0.8), belly(0.7), sheen(0.3);
    ELDER_GRANITE "red granite" [0x5B2E2D, 0x683B37, 0x754842, 0x82554D, 0x906358, 0x9D7163], fall(0.35), grain(0.6), clump(2.0), edge(1.0), belly(0.6), fleck((0x67564F, 0.12)), sheen(0.3);
    ELDER_IRON "star iron" [0x414851, 0x4D555E, 0x5A626B, 0x676F78, 0x747D85, 0x818A92], fall(0.25), grain(0.0), clump(5.0), edge(0.9), belly(0.3), sheen(0.55);
    ELDER_WHITE_IRON "star iron, polished" [0x7C8088, 0x90949A, 0xA4A8AD, 0xB8BDC1, 0xCED1D5, 0xE3E7E9], fall(0.5), grain(0.2), clump(5.0), belly(0.9), sheen(0.9);
    ELDER_LAPIS "lapis" [0x0A1554, 0x102266, 0x162F78, 0x1D3C8B, 0x244A9E, 0x2B58B1], fall(0.4), grain(0.35), clump(4.0), edge(0.9), belly(0.7), sheen(0.4);
    /// stone that has stood out in the rain for as long as there has been any
    ELDER_RUIN "ruin" [0x615647, 0x6D6352, 0x7A705E, 0x867D6A, 0x928A77, 0x9F9884], fall(0.35), grain(0.6), clump(3.0), edge(0.8), belly(0.5), sheen(0.05);
    ELDER_MOSS "moss" [0x3D4E27, 0x4B5C2F, 0x596A37, 0x68783F, 0x778647, 0x87944F], fall(0.3), grain(0.8), clump(1.6), edge(0.4), sheen(0.05);
    ELDER_CLAY "fired clay" [0x783727, 0x874631, 0x96553B, 0xA56446, 0xB57452, 0xC4845D], fall(0.4), grain(0.3), clump(4.0), edge(0.6), belly(0.8), sheen(0.1);
    /// what is painted on it before it goes into the kiln
    ELDER_SLIP "black slip" [0x201612, 0x2A1F1A, 0x342823, 0x3E322C, 0x493D36, 0x54473F], fall(0.4), grain(0.3), clump(4.0), edge(0.6), belly(0.8), sheen(0.3);
    ELDER_SAND "sandstone" [0x946A45, 0xA17A52, 0xAE895F, 0xBB996D, 0xC8AA7B, 0xD4BA8A], fall(0.25), grain(0.3), clump(5.0), edge(0.6), belly(0.4), sheen(0.05);
    ELDER_REDSAND "red sandstone" [0x6C362B, 0x794335, 0x865040, 0x945D4B, 0xA16B56, 0xAE7962], fall(0.25), grain(0.3), clump(5.0), edge(0.6), belly(0.4), sheen(0.05);
    ELDER_SALT "rock salt" [0xBF9A99, 0xCBAAA5, 0xD6BBB3, 0xE1CBC2, 0xECDCD2, 0xF7ECE4], fall(0.5), grain(0.3), clump(4.0), edge(0.8), belly(0.8), weave(Weave::Glass), sheen(0.4);
    ELDER_BLOODSTONE "bloodstone" [0x091E16, 0x13281F, 0x1C3328, 0x263D32, 0x30483C, 0x3B5446], fall(0.4), grain(0.25), clump(5.0), edge(1.2), belly(0.7), sheen(0.45);
    ELDER_CARNELIAN "carnelian" [0x79191B, 0x8C2A24, 0xA03B2D, 0xB54B36, 0xC95C40, 0xDD6D49], fall(0.4), grain(0.25), clump(4.0), edge(0.6), sheen(0.45);
    ELDER_DROWNED "drowned stone" [0x093139, 0x153D44, 0x20494F, 0x2B555A, 0x366266, 0x426F71], fall(0.4), grain(0.4), clump(4.0), edge(1.0), belly(0.6), sheen(0.3);
    ELDER_VERDIGRIS "bell green" [0x396F64, 0x487D71, 0x578D7D, 0x679C8A, 0x77AC97, 0x87BBA4], fall(0.35), grain(0.4), clump(3.0), sheen(0.2);
    ELDER_JADE "jade" [0x4E816B, 0x5F8F77, 0x709D83, 0x80AC90, 0x92BA9C, 0xA3C9AA], fall(0.5), grain(0.25), clump(6.0), edge(1.0), belly(0.9), sheen(0.45);
    /// the sort that is dearest, and has hardly any green in it
    ELDER_WHITE_JADE "white jade" [0xA3B093, 0xB1BDA1, 0xBFCAAF, 0xCDD6BE, 0xDCE3CE, 0xEAF0DE], fall(0.5), grain(0.25), clump(6.0), edge(0.8), belly(0.9), sheen(0.45);
    ELDER_OLD_JADE "jade, the dark sort" [0x0B3326, 0x173F30, 0x234B3B, 0x2F5745, 0x3A644F, 0x46715A], fall(0.5), grain(0.25), clump(6.0), edge(1.0), belly(0.9), sheen(0.45);
    ELDER_MOON "moonstone" [0x8F90A7, 0x9C9FB5, 0xAAAFC2, 0xB9BFD0, 0xC8CFDD, 0xD7DEEA], fall(0.5), grain(0.2), clump(6.0), edge(0.8), belly(1.1), weave(Weave::Glass), sheen(0.5);
    ELDER_INDIGO "indigo stone" [0x161635, 0x1F2043, 0x282B51, 0x31365F, 0x3B416E, 0x444D7D], fall(0.4), grain(0.2), clump(6.0), edge(1.0), belly(0.7), sheen(0.3);
    ELDER_CHALK "white stone" [0xB4B1A9, 0xC1BEB7, 0xCECCC6, 0xDCDAD4, 0xEAE8E3, 0xF8F7F2], fall(0.45), grain(0.2), clump(6.0), edge(0.6), belly(0.6), sheen(0.2);
    /// glass out of a mountain, rubbed until one can see oneself in it, and somebody behind one
    ELDER_MIRROR "black mirror" [0x121720, 0x1A222D, 0x232D3B, 0x2C3948, 0x364557, 0x3F5265], fall(0.35), grain(0.0), clump(6.0), edge(1.2), belly(0.2), sheen(0.9);
    ELDER_TURQUOISE "turquoise" [0x00717C, 0x168187, 0x309193, 0x46A2A0, 0x5AB2AC, 0x6DC3B8], fall(0.4), grain(0.3), clump(4.0), edge(0.8), belly(0.7), sheen(0.35);
    ELDER_NIGHT "night" [0x13163E, 0x1A214D, 0x212C5D, 0x29386D, 0x30447D, 0x37518E], fall(0.4), grain(0.15), clump(6.0), edge(0.8), belly(0.7), sheen(0.3);
    ELDER_MALACHITE "malachite" [0x004B34, 0x00593E, 0x0E6848, 0x237752, 0x34875C, 0x459666], fall(0.4), grain(0.2), clump(5.0), edge(0.8), belly(0.7), sheen(0.45);
    ELDER_MALACHITE_PALE "malachite, the pale of it" [0x33805F, 0x428F6C, 0x519D79, 0x60AC86, 0x6FBB93, 0x7ECAA0], fall(0.4), grain(0.2), clump(5.0), edge(0.8), belly(0.7), sheen(0.45);
    ELDER_PORPHYRY "porphyry" [0x3E1837, 0x4D2243, 0x5B2D4E, 0x6B375A, 0x7A4265, 0x8B4D71], fall(0.4), grain(0.25), clump(5.0), edge(1.0), belly(0.7), sheen(0.45);
    ELDER_AMBER "amber" [0x8A4011, 0x9B5216, 0xAD651D, 0xBD7925, 0xCD8D2F, 0xDCA23A], fall(0.55), grain(0.25), clump(5.0), edge(0.8), belly(1.0), weave(Weave::Glass), sheen(0.6);
    ELDER_CINDER "dead cinder" [0x26201E, 0x302A27, 0x3A3431, 0x453E3B, 0x504945, 0x5B534F], fall(0.35), grain(0.5), clump(3.0), edge(0.8), belly(0.6), sheen(0.1);
    /// what is under it
    ELDER_FIRE "what is under it" [0xA8330F, 0xC24A14, 0xD9631B, 0xEC7E28, 0xF89B3E, 0xFFBA60], fall(0.2), grain(0.3), glow(0.6);
    /// the light that goes on in the black ones by itself
    ELDER_VEIN "the light in the stone" [0x5A45A0, 0x6B56B2, 0x7D68C4, 0x907CD4, 0xA592E2, 0xBBAAEE], fall(0.2), grain(0.3), glow(0.5);
    /// all that is left of the sun, once in a while
    ELDER_RIM "the rim of the sun" [0xC98A3A, 0xD99C46, 0xE8AF56, 0xF4C36E, 0xFBD690, 0xFFE8B8], fall(0.2), grain(0.2), glow(0.7);
}

/// Stone that a part has drawn something on (`drawn`, in `parts/star.rs`): what grows in the stone goes over it, a pattern does not.
const OWN: u16 = crate::paint::Role::Own.bit();

// ------------------------------------------------------------- finishes

pub fn black_stone(d: &mut Dice) -> Look {
    Look { metal: ELDER_STONE.toned(d.range(0.95, 1.1), 1.0), dark: ELDER_DUSK.toned(1.3, 1.25), trim: ELDER_GOLD, wood: ELDER_ASHLAR.toned(d.range(0.88, 1.05), 1.0), wrap: ELDER_BONE, blade: ELDER_CHIP, accent: ELDER_ALABASTER, glow: VIOLET, ..BARE }
}
/// Nobody has left any gold on these.
pub fn basalt(d: &mut Dice) -> Look {
    let a = d.range(0.94, 1.1);
    Look { metal: ELDER_BASALT.toned(a, 1.0), dark: ELDER_COLUMNS.toned(0.8, 1.0).weave(Weave::Plain), trim: ELDER_BONE.toned(1.32, 0.75), wood: ELDER_COLUMNS, wrap: ELDER_COLUMNS.toned(1.15, 1.6).weave(Weave::Plain), blade: ELDER_BASALT.toned(1.55, 0.7), accent: ELDER_DULL, glow: VIOLET, ..BARE }
}
pub fn red_granite(d: &mut Dice) -> Look {
    let a = d.range(-8.0, 6.0);
    Look { metal: ELDER_GRANITE.turned(a), dark: ELDER_STONE, trim: ELDER_GOLD, wood: ELDER_STONE.toned(1.1, 0.6), wrap: ELDER_STONE.toned(1.5, 0.6), blade: ELDER_GRANITE.turned(a).toned(1.4, 0.7).fleck((0, 0.0)), accent: ELDER_ALABASTER, glow: VIOLET, ..BARE }
}
/// Dark green and light green, one above the other, as they came out of the hill.
pub fn serpentine(d: &mut Dice) -> Look {
    let a = d.range(-10.0, 10.0);
    Look { metal: ELDER_SERPENT.turned(a), dark: ELDER_STONE, trim: ELDER_GOLD, wood: ELDER_LICHEN.turned(a * 0.5), wrap: ELDER_BONE, blade: ELDER_LICHEN.toned(1.4, 0.7), accent: ELDER_ALABASTER, glow: VIOLET, ..BARE }
}
pub fn alabaster(d: &mut Dice) -> Look {
    let a = d.range(-6.0, 6.0);
    Look { metal: ELDER_ALABASTER.turned(a), dark: ELDER_STONE, trim: ELDER_REDGOLD, wood: ELDER_HONEY.turned(a), wrap: ELDER_STONE.toned(1.3, 1.0), blade: ELDER_ALABASTER.toned(1.05, 0.5), accent: ELDER_LAPIS, glow: VIOLET, ..BARE }
}
/// Black glass, and what goes through it does not always go the same way.
pub fn veined(d: &mut Dice) -> Look {
    let a = d.range(-14.0, 16.0);
    let v = ELDER_VEIN.turned(a);
    let lit = Skin::new(vein, v, v.toned(1.12, 0.9)).size(d.range(4.0, 6.0)).over(METAL);
    Look { metal: ELDER_DUSK.turned(a).toned(0.82, 0.85), dark: ELDER_INDIGO.toned(1.45, 1.0), trim: ELDER_WHITE_IRON.stained(0x9088C0, 0.25), wood: ELDER_ASHLAR.stained(0x5A4C94, 0.3), wrap: ELDER_STONE.toned(1.1, 1.0), blade: ELDER_CHIP.stained(0x7A68B8, 0.35), accent: v, glow: VIOLET, skin: [lit, below(lit)], ..BARE }
}
/// Iron that came down by itself. Etched, it has bands in it that took a million years to grow and cannot be copied.
pub fn star_iron(d: &mut Dice) -> Look {
    let grown = Skin::new(lattice, ELDER_IRON.toned(1.5, 0.8), ELDER_IRON).over(METAL);
    Look { metal: ELDER_IRON.toned(d.range(0.94, 1.08), 1.2), dark: ELDER_STONE, trim: ELDER_WHITE_IRON, wood: ELDER_IRON.toned(0.66, 1.4), wrap: ELDER_INDIGO.toned(1.0, 0.7), blade: ELDER_WHITE_IRON.toned(1.04, 0.6), accent: ELDER_GOLD, glow: VIOLET, skin: [grown, Skin::none()], ..BARE }
}
/// Blue, gold and white, and all three of them mean it.
pub fn lapis_and_gold(d: &mut Dice) -> Look {
    let a = d.range(-6.0, 8.0);
    Look { metal: ELDER_LAPIS.turned(a).toned(d.range(1.0, 1.12), 1.0), dark: ELDER_STONE, trim: ELDER_GOLD.toned(1.04, 1.1), wood: ELDER_ALABASTER, wrap: ELDER_INDIGO.toned(1.2, 0.8), blade: ELDER_GOLD.toned(1.1, 0.9), accent: ELDER_CARNELIAN, glow: VIOLET, ..BARE }
}
/// All of it. What is black is only there so that one can see the rest.
pub fn all_of_gold(d: &mut Dice) -> Look {
    let a = d.range(-4.0, 4.0);
    Look { metal: ELDER_GOLD.turned(a).edge(1.0), dark: ELDER_REDGOLD.toned(0.8, 1.0), trim: ELDER_STONE, wood: ELDER_REDGOLD, wrap: ELDER_STONE.toned(1.2, 1.0), blade: ELDER_GOLD.toned(1.16, 0.7), accent: ELDER_CHALK, glow: VIOLET, ..BARE }
}
/// It has lain there since they went, and the moss has got as far as that.
pub fn left_out_in_the_rain(d: &mut Dice) -> Look {
    let green = ELDER_MOSS.turned(d.range(-10.0, 12.0));
    let up = Skin::new(moss, green, green.toned(1.25, 1.0)).at(d.range(0.3, 0.5)).over(OWN | METAL | WOOD | TRIM | DARK);
    Look { metal: ELDER_RUIN.toned(d.range(1.12, 1.24), 0.9), dark: ELDER_CINDER, trim: ELDER_REDGOLD.toned(0.80, 1.15), wood: ELDER_RUIN.toned(0.86, 0.9), wrap: ELDER_CINDER.toned(1.2, 1.0), blade: ELDER_RUIN.toned(1.42, 0.8), accent: green.toned(1.5, 1.1), glow: VIOLET, skin: [up, Skin::none()], ..BARE }
}
/// Somebody wanted one as well and knew a potter.
pub fn a_copy_in_clay(d: &mut Dice) -> Look {
    let slip = ELDER_SLIP;
    let round = Skin::new(maze, slip, slip).over(METAL | WOOD);
    Look { metal: ELDER_CLAY.turned(d.range(-8.0, 8.0)), dark: ELDER_REDSAND.toned(0.72, 1.1), trim: slip, wood: ELDER_CLAY.toned(0.70, 1.05), wrap: CORD, blade: ELDER_CLAY.toned(1.25, 0.8), accent: ELDER_ALABASTER, glow: VIOLET, skin: [round, Skin::none()], ..BARE }
}
/// It stood in a stable for eighty years, and every spring the stable was done.
pub fn whitewashed(d: &mut Dice) -> Look {
    let lime = ELDER_CHALK.toned(0.97, 1.0);
    let coat = Skin::new(wash, lime, lime).size(d.range(3.0, 5.0)).over(OWN | METAL | DARK | WOOD);
    Look { metal: ELDER_STONE.toned(1.25, 0.6), dark: ELDER_ASHLAR.toned(1.05, 0.6), trim: ELDER_DULL, wood: ELDER_BONE.toned(0.86, 0.9), wrap: DRIFT.weave(Weave::Plain).grain(0.4), blade: ELDER_CHIP, accent: lime, glow: VIOLET, skin: [coat, Skin::none()], ..BARE }
}
/// Every hundred years a hand's breadth.
pub fn layer_on_layer(d: &mut Dice) -> Look {
    let beds = Skin::new(strata, ELDER_REDSAND, ELDER_ALABASTER.toned(0.98, 1.0)).at(d.range(0.0, 1.0)).over(METAL | OWN);
    Look { metal: ELDER_SAND.turned(d.range(-6.0, 6.0)).toned(1.06, 1.1), dark: ELDER_REDSAND.toned(0.82, 1.5), trim: ELDER_SLIP, wood: ELDER_REDSAND, wrap: LEATHER.grain(0.4), blade: ELDER_ALABASTER, accent: ELDER_ALABASTER, glow: VIOLET, skin: [beds, Skin::none()], ..BARE }
}
/// It looked back.
pub fn pillar_of_salt(d: &mut Dice) -> Look {
    let a = d.range(-14.0, 10.0);
    Look { metal: ELDER_SALT.turned(a), dark: ELDER_STONE.toned(1.1, 0.7), trim: ELDER_ASHLAR, wood: ELDER_SALT.turned(a).toned(0.80, 1.7), wrap: ELDER_ASHLAR.toned(0.72, 0.7), blade: ELDER_SALT.toned(1.06, 0.4), accent: ELDER_CARNELIAN, glow: VIOLET, ..BARE }
}
/// Green so dark that one only sees the red.
pub fn bloodstone(d: &mut Dice) -> Look {
    let red = ELDER_CARNELIAN.turned(d.range(-10.0, 4.0));
    let spots = Skin::new(skin::strewn, red, red).rows(&["11", "11"]).size(2.0).gap(6.0).at(1.0).over(METAL);
    Look { metal: ELDER_BLOODSTONE, dark: ELDER_ASHLAR.toned(0.85, 0.5), trim: red, wood: ELDER_BLOODSTONE.toned(1.7, 1.1), wrap: ELDER_STONE.toned(1.4, 0.3), blade: ELDER_CHIP.stained(0x3A7058, 0.25), accent: ELDER_GOLD, glow: VIOLET, skin: [spots, Skin::none()], ..BARE }
}
/// It was a temple. Fish have been in it since.
pub fn drowned_temple(d: &mut Dice) -> Look {
    let lime = ELDER_CHALK.stained(0xA8C8B8, 0.4);
    let sea = Skin::new(skin::dip, ELDER_VERDIGRIS.turned(d.range(-14.0, 10.0)), lime).at(d.range(0.44, 0.6)).over(OWN | METAL | DARK | WOOD);
    Look { metal: ELDER_DROWNED, dark: ELDER_DROWNED.toned(0.72, 0.9), trim: ELDER_REDGOLD, wood: ELDER_DROWNED.toned(1.35, 0.8), wrap: CORD.toned(0.85, 0.8), blade: lime, accent: ELDER_VERDIGRIS, glow: VIOLET, skin: [sea, Skin::none()], ..BARE }
}
/// (it is two, if one looks for long enough)
pub fn jade(d: &mut Dice) -> Look {
    let a = d.range(-18.0, 12.0);
    Look { metal: ELDER_JADE.turned(a).toned(d.range(0.96, 1.08), 1.0), dark: ELDER_OLD_JADE, trim: ELDER_GOLD, wood: ELDER_WHITE_JADE.turned(a * 0.5), wrap: ELDER_STONE.toned(1.1, 0.6), blade: ELDER_JADE.toned(1.22, 0.6), accent: ELDER_CARNELIAN, glow: VIOLET, ..BARE }
}
/// Pale, and paler where it is turned to the light. There is something white that moves about inside.
pub fn moonstone(d: &mut Dice) -> Look {
    let a = d.range(-14.0, 14.0);
    Look { metal: ELDER_MOON.turned(a), dark: ELDER_ASHLAR.toned(1.0, 1.0), trim: ELDER_INDIGO.toned(1.1, 1.1), wood: ELDER_MOON.turned(a).toned(0.70, 1.6).weave(Weave::Plain), wrap: ELDER_INDIGO.toned(0.95, 0.8), blade: ELDER_CHALK, accent: ELDER_DUSK.toned(1.7, 1.0), glow: VIOLET, ..BARE }
}
/// White, with black lines. There were always going to be two sides.
pub fn the_other_side(d: &mut Dice) -> Look {
    let black = ELDER_STONE;
    let drawn = [Skin::new(maze, black, black), Skin::new(skin::piping, black, black), Skin::new(long_line, black, black).size(1.0).gap(2.0).at(0.3)];
    Look { metal: ELDER_CHALK, dark: ELDER_ASHLAR, trim: black, wood: ELDER_CHALK.toned(0.8, 0.8), wrap: black.toned(1.2, 0.8), blade: ELDER_CHALK.toned(1.03, 0.6), accent: ELDER_GOLD, glow: VIOLET, skin: [d.pick(&drawn).over(METAL | WOOD), Skin::none()], ..BARE }
}
/// One can see oneself in it. It is a moment late.
pub fn black_mirror(d: &mut Dice) -> Look {
    let seen = Skin::new(reflection, ELDER_MIRROR.toned(1.9, 0.9), ELDER_MIRROR.toned(1.5, 0.9)).at(d.range(0.0, 1.0)).size(26.0).over(METAL);
    Look { metal: ELDER_MIRROR, dark: ELDER_ASHLAR.toned(0.85, 0.6), trim: ELDER_WHITE_IRON, wood: ELDER_MIRROR.toned(1.5, 1.0), wrap: ELDER_STONE.toned(1.1, 0.3), blade: ELDER_WHITE_IRON.toned(0.9, 1.4), accent: ELDER_GOLD, glow: VIOLET, skin: [seen, Skin::none()], ..BARE }
}
pub fn turquoise(d: &mut Dice) -> Look {
    let web = Skin::new(vein, ELDER_SLIP, ELDER_SLIP).size(d.range(5.0, 7.0)).over(METAL);
    Look { metal: ELDER_TURQUOISE.turned(d.range(-10.0, 12.0)), dark: ELDER_SLIP, trim: ELDER_WHITE_IRON, wood: ELDER_SLIP.toned(1.4, 1.2), wrap: LEATHER.grain(0.4), blade: ELDER_WHITE_IRON, accent: ELDER_CARNELIAN, glow: VIOLET, skin: [web, below(web)], ..BARE }
}
/// It is not the sky one has now. People have looked.
pub fn the_sky_that_night(d: &mut Dice) -> Look {
    let stars = Skin::new(sky, ELDER_MOON.toned(0.72, 1.2), ELDER_CHALK);
    Look { metal: ELDER_NIGHT.turned(d.range(-10.0, 10.0)).toned(1.06, 1.05), dark: ELDER_STONE.toned(0.92, 0.5), trim: ELDER_GOLD.toned(1.08, 0.8), wood: ELDER_MOON.toned(0.8, 1.1).weave(Weave::Plain), wrap: ELDER_STONE.toned(1.2, 1.0), blade: ELDER_WHITE_IRON, accent: ELDER_WHITE_IRON, glow: VIOLET, skin: [stars.over(METAL), stars.size(0.0).over(OWN)], ..BARE }
}
/// Rings within rings, except that somebody has had a word with it about corners.
pub fn malachite(d: &mut Dice) -> Look {
    let (a, wide) = (d.range(-8.0, 8.0), *d.pick(&[11.0, 13.0, 15.0]));
    let rings = Skin::new(rings, ELDER_MALACHITE_PALE.turned(a).toned(1.18, 1.0), ELDER_MALACHITE.turned(a)).size(wide).over(METAL | OWN);
    Look { metal: ELDER_MALACHITE.turned(a), dark: ELDER_STONE, trim: ELDER_GOLD, wood: ELDER_STONE.toned(1.15, 0.5), wrap: ELDER_STONE.toned(1.4, 0.5), blade: ELDER_GOLD.toned(1.1, 0.9), accent: ELDER_MALACHITE_PALE, glow: VIOLET, skin: [rings, Skin::none()], ..BARE }
}
/// The purple that people have been hanged for wearing.
pub fn porphyry(d: &mut Dice) -> Look {
    let grains = Skin::new(skin::dots, ELDER_SALT.toned(0.86, 1.2).weave(Weave::Plain), ELDER_SALT).size(*d.pick(&[5.0, 6.0])).over(METAL);
    Look { metal: ELDER_PORPHYRY.turned(d.range(-10.0, 10.0)), dark: ELDER_STONE, trim: ELDER_GOLD.toned(1.04, 1.1), wood: ELDER_ALABASTER, wrap: ELDER_PORPHYRY.toned(0.66, 0.8), blade: ELDER_GOLD.toned(1.1, 0.8), accent: ELDER_ALABASTER, glow: VIOLET, skin: [grains, Skin::none()], ..BARE }
}
/// (for what has something in it already)
const NOTHING_ELSE: Stamp = Stamp::drawn(&["."]);
/// It is not known what, and it has been moved.
pub fn amber_with_something_in_it(d: &mut Dice) -> Look {
    let it = Skin::new(in_it, ELDER_SLIP.toned(0.8, 1.0), ELDER_CARNELIAN).over(METAL);
    Look { metal: ELDER_AMBER.turned(d.range(-6.0, 5.0)), dark: ELDER_REDGOLD.toned(0.75, 1.1), trim: ELDER_SLIP, wood: ELDER_SLIP.toned(1.35, 1.4), wrap: ELDER_SLIP.toned(1.1, 1.0), blade: ELDER_AMBER.toned(1.2, 0.8), accent: ELDER_ALABASTER, glow: VIOLET, skin: [it, Skin::none()], mark: Some(NOTHING_ELSE), ..BARE }
}
/// Nobody has made a fire anywhere near it.
pub fn still_warm(d: &mut Dice) -> Look {
    let under = Skin::new(vein, ELDER_FIRE, ELDER_FIRE.toned(1.1, 1.0)).size(d.range(3.0, 4.0)).over(METAL);
    Look { metal: ELDER_CINDER, dark: ELDER_REDSAND.toned(0.74, 1.4), trim: ELDER_FIRE.toned(0.78, 1.05).glow(0.3), wood: ELDER_CINDER.toned(1.55, 0.7), wrap: ELDER_CINDER.toned(1.25, 1.0).weave(Weave::Ribs), blade: ELDER_REDGOLD.toned(1.2, 1.0), accent: ELDER_FIRE, glow: VIOLET, skin: [under, below(under)], ..BARE }
}
/// Black, and round it the light of whatever it is standing in front of.
pub fn what_was_left_of_the_sun(d: &mut Dice) -> Look {
    let rim = ELDER_RIM.turned(d.range(-14.0, 6.0));
    let ring = Skin::new(ring, rim, rim.toned(1.08, 0.8)).over(METAL | WOOD | OWN);
    Look { metal: ELDER_STONE.toned(0.78, 0.7), dark: ELDER_STONE.toned(1.35, 0.5), trim: ELDER_GOLD.toned(1.12, 0.9), wood: ELDER_ASHLAR.toned(0.8, 0.5), wrap: ELDER_STONE.toned(1.3, 0.5), blade: rim, accent: rim, glow: VIOLET, skin: [ring, Skin::none()], ..BARE }
}

// ------------------------------------------------------------- how they draw: with a ruler, and slowly

/// A row of square spirals where there is room for them, a wall with battlements where there is less, and one line where
/// there is hardly any.
fn maze(k: &Skin, q: &Spot) -> Ink {
    let k = match q.h {
        0..=2 => return skin::LEAVE,
        3 => return skin::one(q.v == 1 && q.u > 0 && q.u < q.w - 1 && !matches!(q.way, crate::paint::Facing::End | crate::paint::Facing::Under)),
        4 | 5 => k.rows(&["111.", "1.1.", "1.11"]).gap(0.0),
        _ => k.rows(&["11111", "....1", "111.1", "1...1", "11111"]).gap(1.0),
    };
    skin::frieze(&k, q)
}
/// A line, where there is far enough for one to go; on anything short it is only a bar across the bands.
fn long_line(k: &Skin, q: &Spot) -> Ink {
    if q.w < 9 { skin::LEAVE } else { skin::line(k, q) }
}
/// Needles of brighter iron, along it and across it by turns, and none of them touches another. Where there is no room for that
/// there are two of them side by side, or one.
fn lattice(k: &Skin, q: &Spot) -> Ink {
    if q.w < 5 || q.h < 3 || matches!(q.way, crate::paint::Facing::End | crate::paint::Facing::Under | crate::paint::Facing::Lower) {
        return skin::LEAVE;
    }
    if q.w > 11 && q.h > 6 {
        return skin::frieze(&k.rows(&["111111..1.", "........1.", "........1.", ".1.111111.", ".1........", ".1........"]).gap(0.0), q);
    }
    if q.w > 11 && q.h > 3 {
        return skin::frieze(&k.rows(&["1.11111.1", "1.......1", "1.11111.1"]).gap(1.0), q);
    }
    let from = (q.h - 2) / 2;
    if q.h < 5 { skin::one(q.v == from && q.u > 0 && q.u < q.w - 1) } else { skin::one(q.v == from && q.u > 0 && q.u < q.w - 2 || q.v == from + 2 && q.u > 1 && q.u < q.w - 1) }
}
/// Squares with something in them, by how high the face is.
fn squares(k: &Skin, q: &Spot) -> Ink {
    let k = if q.h < 6 { k.rows(&["111", "121", "111"]).gap(3.0) } else { k.rows(&["11111", "1...1", "1.2.1", "1...1", "11111"]).gap(3.0) };
    skin::frieze(&k, q)
}
/// A crack that goes on from one end to the other, level for a while and then up or down, never on the slant: once in every
/// `size` squares it has made up its mind. On what is high and short it goes down instead, with one bend in it, and not on
/// every one of them; and what is long and thin has a straight piece of it.
fn vein(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, crate::paint::Facing::End | crate::paint::Facing::Under | crate::paint::Facing::Lower) {
        return skin::LEAVE;
    }
    let from = q.s - q.u;
    if q.w < 9 {
        if q.w < 3 || q.h < 6 || q.luck(from, 47) > 0.42 { return skin::LEAVE }
        let a = 1 + (q.luck(from, 53) * (q.w - 2) as f32) as i32;
        let b = if a * 2 >= q.w - 1 { a - 1 } else { a + 1 };
        let bend = q.h / 3 + (q.luck(from, 59) * (q.h / 3) as f32) as i32;
        return if q.v == bend && (q.u == a || q.u == b) { skin::TWO } else { skin::one(q.u == if q.v < bend { a } else { b }) };
    }
    if q.h < 4 {
        let (a, long) = (1 + (q.luck(from, 61) * q.w as f32 * 0.4) as i32, (q.w as f32 * (0.3 + 0.25 * q.luck(from, 67))) as i32);
        let there = q.h > 1 && (q.w > 13 || q.slot == Slot::Frame) && matches!(q.way, crate::paint::Facing::Side | crate::paint::Facing::Upper) && q.v == q.h / 2 && (a..a + long).contains(&q.u);
        return if !there { skin::LEAVE } else if q.u == a || q.u == a + long - 1 { skin::TWO } else { skin::ONE };
    }
    // (not along the very edge, where there is a light one already)
    let (top, room) = if q.h > 4 { (1, q.h - 2) } else { (0, q.h) };
    let at = |s: i32| top + (q.luck((s as f32 / k.size).floor() as i32, 31) * room as f32) as i32;
    let (now, was) = (at(q.s), if q.u > 0 { at(q.s - 1) } else { at(q.s) });
    if q.v == now && now == was { skin::ONE } else if (now.min(was)..=now.max(was)).contains(&q.v) { skin::TWO } else { skin::LEAVE }
}
/// The same crack where a part has drawn something: it keeps to the foot of it, below whatever that is.
fn below(k: Skin) -> Skin {
    Skin::new(low_vein, k.mats[0], k.mats[1]).size(k.size * 1.6).over(OWN)
}
fn low_vein(k: &Skin, q: &Spot) -> Ink {
    if q.h < 7 || q.w < 9 || !matches!(q.way, crate::paint::Facing::Side) {
        return skin::LEAVE;
    }
    let at = |s: i32| q.h - 1 - (q.luck((s as f32 / k.size).floor() as i32, 71) < 0.5) as i32;
    let (now, was) = (at(q.s), if q.u > 0 { at(q.s - 1) } else { at(q.s) });
    if now != was && q.v >= q.h - 2 { skin::TWO } else { skin::one(q.v == now) }
}
/// The night: on a face that is large enough somebody has joined the points up, on the others (and with a `size` of nought)
/// there are only the points.
fn sky(k: &Skin, q: &Spot) -> Ink {
    if k.size > 0.0 && q.h > 5 && q.w > 9 && !matches!(q.way, crate::paint::Facing::Under) {
        return skin::frieze(&k.rows(if q.w > 15 { STARS } else { FEWER_STARS }).gap(3.0), q);
    }
    if q.luck(q.s.div_euclid(5), q.t.div_euclid(3)) < 0.34 && q.s.rem_euclid(5) == (q.luck(q.s.div_euclid(5), q.t.div_euclid(3) + 50) * 5.0) as i32 && q.t.rem_euclid(3) == 1 { skin::TWO } else { skin::LEAVE }
}
/// Whitewash: over the top of everything, and down from there in runs two squares wide. What is thin has had all of it.
fn wash(k: &Skin, q: &Spot) -> Ink {
    use crate::paint::Facing::{Lower, Under};
    let long = match q.way { Under | Lower => 0, _ if q.h < 4 => q.h, _ => 1 + (q.luck(q.s.div_euclid(2), 17).powi(2) * k.size) as i32 };
    skin::one(q.v < long)
}
/// It. Four legs, as far as one can count them, and an eye; once to a face at the most.
fn in_it(_: &Skin, q: &Spot) -> Ink {
    if q.w < 9 || q.h < 4 || q.luck(q.s - q.u, q.w) > 0.8 || matches!(q.way, crate::paint::Facing::End | crate::paint::Facing::Under | crate::paint::Facing::Lower) {
        return skin::LEAVE;
    }
    let it: &[&str] = if q.h > 5 { &[".1..1.", ".1111.", "111112", ".1111.", ".1..1."] } else { &[".1111.", "111112", ".1111."] };
    let (x, y) = (q.u - 1 - (q.luck(q.h, q.w + 9) * (q.w - 7) as f32) as i32, q.v - (q.h - it.len() as i32) / 2);
    match it.get(y as usize).and_then(|r| r.as_bytes().get(x as usize)) { Some(b'1') => skin::ONE, Some(b'2') => skin::TWO, _ => skin::LEAVE }
}
/// Beds of stone, each a row or two or three, level from one end of the thing to the other.
fn strata(k: &Skin, q: &Spot) -> Ink {
    const BED: &[u8] = &[0, 0, 1, 1, 0, 2, 0, 0, 1, 2, 1, 0];
    match BED[(q.t + (k.at * 12.0) as i32).rem_euclid(BED.len() as i32) as usize] { 1 => skin::ONE, 2 => skin::TWO, _ => skin::LEAVE }
}
/// Moss: up to `at` of the height of it, in tufts, light where it is youngest.
fn moss(k: &Skin, q: &Spot) -> Ink {
    let high = k.at + (q.luck(q.s.div_euclid(3), 5) - 0.5) * 0.24;
    if q.up < high - 0.09 { skin::ONE } else if q.up < high { skin::TWO } else { skin::LEAVE }
}
/// A light that falls across it on the slant, broad and then narrow, and again after `size` squares and some.
fn reflection(k: &Skin, q: &Spot) -> Ink {
    let x = (q.s + q.t + (k.at * k.size) as i32).rem_euclid(k.size as i32);
    if q.h < 4 || q.w < 7 || !matches!(q.way, crate::paint::Facing::Side | crate::paint::Facing::Upper) { skin::LEAVE } else { match x { 0..=4 => skin::ONE, 7 | 8 => skin::TWO, _ => skin::LEAVE } }
}
/// Squares round one another, `size` from the middle of one to the middle of the next.
fn rings(k: &Skin, q: &Spot) -> Ink {
    // (what is too short for two of them has one, in the middle)
    let n = if q.w < k.size as i32 * 2 { q.w } else { k.size as i32 };
    let (x, y) = ((2 * (q.u % n) - (n - 1)).abs() / 2, (2 * q.v - (q.h - 1)).abs() / 2);
    skin::one((x - (n / 2 - 3).max(0)).max(if q.h < 4 { 0 } else { y }).max(0) / 2 & 1 == 1)
}
/// Every plane with a bright line round it, and brighter at the corners. What is low has it along the top, or there would be
/// nothing left that is black.
fn ring(_: &Skin, q: &Spot) -> Ink {
    let (a, b) = (q.u == 0 || q.u == q.w - 1, q.v == 0 || q.v == q.h - 1);
    if q.w < 4 || q.h < 3 { skin::LEAVE } else if q.h < 4 { skin::one(q.v == 0 && matches!(q.way, crate::paint::Facing::Upper)) } else if a && b { skin::TWO } else { skin::one(a || b) }
}
/// A rule: a line along the upper edge, a mark down from it every third square, and a longer one every ninth. On what is low there is only
/// the line.
fn ruler(_: &Skin, q: &Spot) -> Ink {
    if q.h < 3 || q.w < 9 || !matches!(q.way, crate::paint::Facing::Side | crate::paint::Facing::Upper) {
        return skin::LEAVE;
    }
    skin::one(q.v == 0 || q.h > 4 && (q.v == 1 && q.u % 3 == 1 || q.v == 2 && q.u % 9 == 4))
}
/// The same points and lines for whoever has them in gold; where there is no room for a drawing they lie in a row.
fn joined(k: &Skin, q: &Spot) -> Ink {
    if q.w < 9 || q.h < 3 || matches!(q.way, crate::paint::Facing::End | crate::paint::Facing::Under | crate::paint::Facing::Lower) {
        return skin::LEAVE;
    }
    if q.h > 5 { sky(&k.size(1.0), q) } else { skin::frieze(&k.rows(&["2111"]).gap(0.0), q) }
}
/// From `at` of the way on it is another stone, and one goes up to it by steps; the edge of them in the second.
fn stairs(k: &Skin, q: &Spot) -> Ink {
    let x = q.along * 60.0 - k.at * 60.0 - (q.t.div_euclid(2) * 2) as f32;
    if x > 1.2 { skin::ONE } else if x > 0.0 { skin::TWO } else { skin::LEAVE }
}

/// Points, and the lines somebody has seen between them.
const STARS: &[&str] = &[
    "2.........2..",
    "1.........1..",
    "1...2111111..",
    "2...1.......2",
    "....2........",
];
const FEWER_STARS: &[&str] = &[
    "2......",
    "1....2.",
    "21112..",
    "....1..",
    "....2..",
];
/// What they write: straight strokes, three by three. Nobody has got further than that.
const SIGNS: &[&str] = &[
    "1.1", "1.1", "111",
    "111", "1..", "1..",
    "111", "...", "111",
    "111", "..1", "111",
    "1.1", "1.1", "1.1",
    "1..", "1.1", "111",
    "111", "1.1", "..1",
    ".1.", ".1.", "111",
];

/// Where a line may run along it: not over a grip or a guard, where there are lines already that go the other way.
const LONG: u16 = skin::slot(Slot::Frame) | skin::slot(Slot::Barrel) | skin::slot(Slot::Stock) | skin::slot(Slot::Under);
/// And where there is a flank to put a small thing on that nobody would look for on a blade.
const BLOCK: u16 = skin::slot(Slot::Frame) | skin::slot(Slot::Stock) | skin::slot(Slot::Mag);

pub const COAT: Coat = Coat {
    book: &[
        Page { name: "one line", weight: 1.4, least: 0, skin: |l, d| Skin::new(long_line, l.trim, l.trim).size(1.0).gap(*d.pick(&[0.0, 0.0, 2.0])).at(d.range(0.2, 0.5)).over(METAL | WOOD).only(LONG) },
        Page { name: "corners", weight: 1.3, least: 0, skin: |l, d| Skin::new(skin::corners, l.trim, l.trim).size(d.range(2.0, 4.0)).over(METAL | DARK | WOOD | OWN) },
        Page { name: "a straight maze", weight: 1.3, least: 1, skin: |l, _| Skin::new(maze, l.trim, l.trim).over(METAL | WOOD) },
        Page { name: "measured", weight: 1.1, least: 0, skin: |l, _| Skin::new(ruler, l.trim, l.trim).over(METAL | WOOD) },
        Page { name: "a square in a square", weight: 1.0, least: 1, skin: |l, _| Skin::new(squares, l.trim, l.accent).over(METAL | WOOD) },
        Page { name: "written on", weight: 1.0, least: 2, skin: |l, d| Skin::new(skin::script, if d.chance(0.35) { l.accent } else { l.trim }, l.trim).rows(SIGNS).size(3.0).gap(1.0).over(METAL | WOOD) },
        Page { name: "steps up", weight: 1.1, least: 1, skin: |l, d| Skin::new(stairs, l.wood, l.trim).at(d.range(0.45, 0.7)).over(METAL | OWN) },
        Page { name: "gold from there on", weight: 0.8, least: 2, skin: |l, d| Skin::new(stairs, l.trim, l.blade).at(d.range(0.66, 0.84)).over(METAL | WOOD | OWN) },
        Page { name: "drawn round", weight: 1.0, least: 2, skin: |l, _| Skin::new(skin::piping, l.trim, l.trim).over(METAL | WOOD) },
        Page { name: "a line that is lit", weight: 0.8, least: 3, skin: |l, _| Skin::new(long_line, l.glow, l.glow).size(1.0).gap(0.0).at(0.5).over(METAL).only(LONG) },
        Page { name: "cut across", weight: 0.8, least: 2, skin: |l, d| Skin::new(skin::halves, l.wood, l.trim).at(d.range(0.4, 0.62)).lean(*d.pick(&[-1.0, 0.0, 1.0])).over(METAL | OWN) },
        Page { name: "joined up", weight: 0.6, least: 3, skin: |l, _| Skin::new(joined, l.trim.toned(0.78, 0.9), l.trim.toned(1.15, 0.9)).over(METAL) },
    ],
    marks: &[
        Stamp::drawn(SQUARE).weight(1.4), Stamp::drawn(SPIRAL).weight(1.2), Stamp::drawn(EYE).weight(1.2), Stamp::drawn(THREE).on(BLOCK), Stamp::drawn(DOOR).least(1), Stamp::drawn(KEY), Stamp::drawn(HOOK).weight(0.8),
        Stamp::drawn(STAIR), Stamp::drawn(NEEDLE).least(2),
        // and what a museum paints on, small, where it does not show
        Stamp::number(3, 'X').weight(0.9), Stamp::words("LOT 9", 'X').weight(0.4), Stamp::words("NO", 'X').weight(0.4),
    ],
    laid: [8, 22, 45, 68, 88, 0],
    marked: [16, 36, 44, 50, 56, 0],
};

const SQUARE: &[&str] = &["eeeee", "e...e", "e.E.e", "e...e", "eeeee"];
const SPIRAL: &[&str] = &["eeeee", "....e", "eee.e", "e...e", "eeeee"];
const EYE: &[&str] = &["eeeeeee", "...E...", "eeeeeee"];
const THREE: &[&str] = &["e.E.e"];
const DOOR: &[&str] = &["eeeee", "e#D#e", "e#E#e", "e#E#e"];
const KEY: &[&str] = &["eee.....", "e.eeeeee", "eee..e.e"];
const HOOK: &[&str] = &["eee", "e.e", "..e", "..e"];
const STAIR: &[&str] = &["....e", "...ee", "..ee.", ".ee..", "ee..."];
const NEEDLE: &[&str] = &[".E.", ".e.", ".e.", "eee"];
