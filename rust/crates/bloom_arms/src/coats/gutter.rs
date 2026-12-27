//! Gutterwork: pipes, heat and optimism. What it paints with.

use super::*;

mats! {
    /// lumps, straps and rails: black, going brown
    SCRAP "scrap iron" [0x1D1918, 0x26211D, 0x2E2925, 0x3B3633, 0x453F3B, 0x574D47], fall(0.55), grain(0.7), belly(0.8), fleck((0x3B3029, 0.16));
    /// pipe that has been in a wall
    PIPE "gas pipe" [0x292523, 0x38312D, 0x45403C, 0x4F4843, 0x63564F, 0x75655D], fall(0.5), grain(0.6), belly(1.5), fleck((0x453A30, 0.14));
    /// what a lamp or a bed was made of
    LAMP_BRONZE "lamp bronze" [0x674E40, 0x755B4B, 0x8B6957, 0x997A6A, 0xAD897D, 0xBB9783], fall(0.55), grain(0.6), clump(1.6), belly(2.0), edge(0.3), fleck((0x8D8070, 0.26));
    CHAIR_LEG "a chair leg" [0x20130F, 0x2F1715, 0x382016, 0x462B1F, 0x5A332A, 0x65402D], fall(0.35), grain(1.0), belly(1.0), sheen(0.15);
    /// the iron round a fire
    GRATE "grate iron" [0x1B1A1A, 0x282423, 0x312D2A, 0x403733, 0x4A403B, 0x564D47], fall(0.5), grain(0.7), belly(0.7), fleck((0x3A2C28, 0.12));
    STOVE_PIPE "stove pipe" [0x35302E, 0x3E3835, 0x4B403B, 0x564C45, 0x645A52, 0x706458], fall(0.5), grain(0.5), belly(1.6);
    /// rust that has not cooled down: it is lit from inside, but only just
    HOT_RUST "hot rust" [0x7C281B, 0x943301, 0xAE3B00, 0xA95729, 0xC16336, 0xCE794A], fall(0.45), grain(1.3), belly(1.0), fleck((0x9C392C, 0.2)), glow(0.25);
    BOX_WOOD "box wood" [0x1B130E, 0x241A14, 0x2F2119, 0x3D2B22, 0x4D3629, 0x5B4235], fall(0.35), grain(0.9), belly(1.0), sheen(0.15);
    /// iron that has been through it more than once
    KILN_IRON "fired iron" [0x1D1918, 0x2B2624, 0x36302D, 0x463E39, 0x504946, 0x63584D], fall(0.5), grain(0.9), belly(0.6), fleck((0x3C3030, 0.14));
    KILN_PIPE "fired pipe" [0x171413, 0x25211E, 0x342E2B, 0x423D3A, 0x534B45, 0x655A53], fall(0.5), grain(0.9), belly(1.2), fleck((0x4D4040, 0.14));
    /// where the fire has been under it
    SCORCHED "scorched copper" [0x543529, 0x624634, 0x745442, 0x9F473E, 0xA9514B, 0xA46852], grain(1.0), fall(0.3);
    /// hot rust an hour later, going brown from its edges inward
    COOLING_RUST "cooling rust" [0x73330D, 0x943301, 0xAE3B00, 0xA95729, 0xC16336, 0xCE794A], fall(0.45), grain(1.3), belly(1.0), fleck((0x9C392C, 0.2)), glow(0.25);
    KILN_WOOD "singed wood" [0x21120C, 0x2B1910, 0x3A1D16, 0x452721, 0x562B22, 0x693125], fall(0.55), grain(0.9), clump(2.2), belly(1.4), fleck((0x3A2A1C, 0.16)), sheen(0.15);
    /// cut out of whatever sheet there was
    TIN_BLADE "a blade out of sheet" [0x433D39, 0x524B48, 0x615B53, 0x756A67, 0x867A74, 0x978A83], fall(0.7), clump(2.2), belly(1.0);
    /// brown and heavy: hammers, anvils, bedsteads
    ANVIL "anvil iron" [0x211D1C, 0x2D2725, 0x362F2B, 0x433731, 0x4D3F39, 0x5D4E45], fall(0.6), grain(0.7), belly(0.7), fleck((0x33302C, 0.18));
    ANVIL_FACE "anvil face" [0x27221E, 0x2F2A26, 0x39322C, 0x463A30, 0x564840, 0x68574D], fall(0.5), grain(0.7), belly(1.0);
    BED_BRONZE "bedstead bronze" [0x43372D, 0x4D3F39, 0x574A40, 0x655550, 0x77645B, 0x887469], fall(0.6), grain(1.0), clump(1.7), belly(1.0), fleck((0x67625C, 0.28));
    RED_LEAD "red lead" [0x21140E, 0x301712, 0x392018, 0x44271B, 0x4F2E27, 0x5B3629], fall(0.6), grain(0.7), belly(0.4), sheen(0.22);
    GREY_SHEET "grey sheet" [0x443E3A, 0x4F4843, 0x5C5550, 0x6B6662, 0x7B7672, 0x8C8682], fall(0.3), grain(0.9), clump(2.0), belly(0.6), fleck((0x6A584C, 0.16));
    /// zinc, in spangles, and brown wherever it was folded
    TIN_BATH "a tin bath" [0x5A5E62, 0x696F71, 0x788081, 0x89908F, 0x9CA19E, 0xAFB2AE], fall(0.35), grain(1.25), clump(1.3), belly(0.7), fleck((0x8A6E54, 0.12));
    /// the green that is on every railing, and the rust that is under it, from the foot upward
    COUNCIL_GREEN "council green" [0x3F2A23, 0x4E382A, 0x47513D, 0x536149, 0x637255, 0x768164], fall(0.62), grain(1.45), clump(1.5), belly(0.8), fleck((0x5E4632, 0.12)), sheen(0.22);
    SIGN_YELLOW "sign yellow" [0x735A46, 0x8E6737, 0xA27729, 0xB58829, 0xC49C38, 0xCFB059], fall(0.62), grain(1.4), clump(1.6), belly(0.8), fleck((0x8E5E2E, 0.12)), sheen(0.22);
    SIGN_RED "sign red" [0x451F1A, 0x60241D, 0x7C281F, 0x943327, 0xA64535, 0xAE5F4D], fall(0.6), grain(1.35), clump(1.6), belly(0.8), fleck((0x6A4030, 0.12)), sheen(0.22);
    /// off a bath or a stove: white, and black where it has been hit
    BATH_ENAMEL "bath enamel" [0x938B88, 0xA19E92, 0xB2B0A4, 0xC3C1B6, 0xD5D3C9, 0xE7E5DD], fall(0.5), grain(1.45), clump(1.5), belly(0.6), fleck((0xA89478, 0.10)), sheen(0.22);
    /// the sky, the road, and a dark line where they meet
    BUMPER "bumper chrome" [0x4C5259, 0x656D77, 0x808B93, 0x9FA8AE, 0xC0C7CA, 0xE3E6E5], fall(0.75), grain(0.9), clump(2.6), belly(0.6), fleck((0x7A6450, 0.08)), sheen(0.95);
    /// gold leaf, put on with a thumb, and the black under it
    THUMBED_GILT "thumbed gilt" [0x52463D, 0x785734, 0x976B2C, 0xB38230, 0xC79E44, 0xD4BC73], fall(0.62), grain(1.45), clump(1.6), belly(0.9), fleck((0x7A4A2A, 0.10)), sheen(0.75);
    /// the black of sewing machines and hearses: five coats, and rubbed down between them
    BLACK_JAPAN "black japan" [0x161417, 0x1F1D21, 0x2B292F, 0x3A383F, 0x4D4B55, 0x61606A], fall(0.7), grain(0.45), clump(3.0), edge(0.9), belly(0.5), fleck((0x5A4A2A, 0.08)), sheen(0.7);
}

// ------------------------------------------------------------- finishes

pub fn black_iron(_: &mut Dice) -> Look {
    Look { metal: PIPE, dark: SCRAP, trim: LAMP_BRONZE, wood: CHAIR_LEG, wrap: CHAIR_LEG.weave(Weave::Check).grain(0.7), blade: EDGE, accent: STEEL, glow: LAMP, ..BARE }
}
pub fn hot_rust(_: &mut Dice) -> Look {
    Look { metal: STOVE_PIPE, dark: GRATE, trim: LAMP_BRONZE, wood: BOX_WOOD, wrap: BOX_WOOD.weave(Weave::Check).grain(0.7), blade: EDGE_DARK, accent: HOT_RUST, glow: LAMP, ..BARE }
}
pub fn through_the_fire(_: &mut Dice) -> Look {
    Look { metal: KILN_PIPE, dark: KILN_IRON, trim: SCORCHED, wood: KILN_WOOD, wrap: KILN_WOOD.weave(Weave::Check).grain(0.7), blade: TIN_BLADE, accent: COOLING_RUST, glow: LAVA, ..BARE }
}
pub fn bedstead_bronze(_: &mut Dice) -> Look {
    Look { metal: ANVIL_FACE, dark: ANVIL, trim: BED_BRONZE, wood: CHAIR_LEG, wrap: TAPE, blade: GREY_SHEET, accent: RED_LEAD, glow: LAMP, ..BARE }
}
pub fn tin_and_string(d: &mut Dice) -> Look {
    Look { metal: TIN_BATH.turned(d.range(-25.0, 25.0)).toned(d.range(0.85, 1.05), 1.0), dark: SCRAP.toned(1.15, 1.0), trim: RUST.toned(d.range(0.62, 0.85), 0.8), wood: ASH.toned(d.range(0.55, 0.78), 0.8), wrap: CORD.toned(d.range(0.65, 0.95), 0.9), blade: GREY_SHEET, accent: COUNCIL_GREEN, glow: LAMP, ..BARE }
}
pub fn council_green(d: &mut Dice) -> Look {
    Look { metal: COUNCIL_GREEN.turned(d.range(-16.0, 24.0)).toned(d.range(0.85, 1.1), d.range(0.8, 1.15)), dark: SCRAP, trim: PIPE.toned(1.15, 1.0), wood: CHAIR_LEG, wrap: TAPE, blade: EDGE, accent: SIGN_YELLOW, glow: LAMP, ..BARE }
}
pub fn road_works(d: &mut Dice) -> Look {
    Look { metal: SIGN_YELLOW.turned(d.range(0.0, 14.0)).toned(d.range(0.85, 1.0), d.range(0.75, 0.95)), dark: GRATE, trim: GREY_SHEET, wood: ASH.toned(d.range(0.5, 0.7), 0.7), wrap: RUBBER.toned(1.2, 1.0), blade: GREY_SHEET, accent: SIGN_RED, glow: LAMP, ..BARE }
}
pub fn bath_enamel(d: &mut Dice) -> Look {
    Look { metal: BATH_ENAMEL.stained(*d.pick(&[0xC6C4B9, 0x7FA6A0, 0xA8B890, 0xC79A8C]), 0.35).toned(d.range(0.82, 0.95), 1.0), dark: SCRAP, trim: BUMPER.toned(0.85, 0.7), wood: CHAIR_LEG.toned(d.range(0.9, 1.3), 1.0), wrap: RUBBER, blade: EDGE, accent: SIGN_RED, glow: LAMP, ..BARE }
}
pub fn chrome_and_teeth(d: &mut Dice) -> Look {
    Look { metal: BUMPER.toned(d.range(0.85, 1.0), 1.0), dark: PITCH.toned(1.1, 1.0), trim: BONE.toned(d.range(0.78, 0.92), 0.8), wood: LEATHER.toned(d.range(0.5, 0.7), 0.9), wrap: LEATHER.toned(d.range(0.55, 0.8), 1.0), blade: SILVER, accent: SIGN_RED, glow: RED_EYE, ..BARE }
}
pub fn black_japan(d: &mut Dice) -> Look {
    Look { metal: BLACK_JAPAN.turned(d.range(-60.0, 40.0)), dark: PITCH.toned(1.05, 1.0), trim: THUMBED_GILT, wood: REDWOOD.toned(d.range(1.0, 1.35), 1.0), wrap: LEATHER.toned(d.range(0.5, 0.75), 1.0), blade: SILVER.toned(0.85, 1.0), accent: *d.pick(&[LACQUER.toned(0.85, 0.9), COUNCIL_GREEN, BONE.toned(0.85, 0.8)]), glow: LAMP, ..BARE }
}
pub fn king_of_the_heap(d: &mut Dice) -> Look {
    Look { metal: THUMBED_GILT, dark: KILN_IRON, trim: GOLD, wood: LACQUER.turned(d.range(-20.0, 12.0)).toned(d.range(0.6, 0.85), 0.9), wrap: CORD.stained(*d.pick(&[0x5A1E50, 0x1E4A5A, 0x6A1C1C, 0x24502E]), 0.6), blade: SILVER, accent: BATH_ENAMEL.stained(*d.pick(&[0x1C7A78, 0x23479A, 0x7A1C54]), 0.72), glow: LAMP, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
