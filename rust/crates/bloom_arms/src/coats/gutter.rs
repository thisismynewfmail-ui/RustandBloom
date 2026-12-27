//! Gutterwork: pipes, heat and optimism. What it paints with.
//!
//! Off `concept_pistol_scrap_00` and `_01`, `concept_rifle_scrap_00` and `concept_spear_scrap_00`: black iron, gas pipe, pale bronze off a
//! bedstead, dark wood off a chair, and rust that glows. Everything else is whatever the thing was before it was this:
//! a bath, a railing, a sign, somebody's door (`HEAP_`: off the heap). Each of them is painted as cleanly as it was the first time; it is only
//! that no two of them belong together.

use super::*;
use crate::paint::Facing::*;

mats! {
    // ---- as in the pictures, step for step: for the four that are in one (`as_in_the_picture`), and for whoever likes them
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
    COOLING_RUST "cooling rust" [0x692C07, 0x8A3A08, 0xA04708, 0xAE5C2C, 0xC16336, 0xCE794A], fall(0.45), grain(1.3), belly(1.0), fleck((0x9C392C, 0.2)), glow(0.25);
    KILN_WOOD "singed wood" [0x21120C, 0x2B1910, 0x3A1D16, 0x452721, 0x562B22, 0x693125], fall(0.55), grain(0.9), clump(2.2), belly(1.4), fleck((0x3A2A1C, 0.16)), sheen(0.15);
    /// cut out of whatever sheet there was
    TIN_BLADE "a blade out of sheet" [0x433D39, 0x524B48, 0x615B53, 0x756A67, 0x867A74, 0x978A83], fall(0.7), clump(2.2), belly(1.0);
    /// brown and heavy: hammers, anvils, bedsteads
    ANVIL "anvil iron" [0x211D1C, 0x2D2725, 0x362F2B, 0x433731, 0x4D3F39, 0x5D4E45], fall(0.6), grain(0.7), belly(0.7), fleck((0x33302C, 0.18));
    ANVIL_FACE "anvil face" [0x27221E, 0x2F2A26, 0x39322C, 0x463A30, 0x564840, 0x68574D], fall(0.5), grain(0.7), belly(1.0);
    BED_BRONZE "bedstead bronze" [0x43372D, 0x4D3F39, 0x574A40, 0x655550, 0x77645B, 0x887469], fall(0.6), grain(1.0), clump(1.7), belly(1.0), fleck((0x67625C, 0.28));
    RED_LEAD "red lead" [0x21140E, 0x301712, 0x392018, 0x44271B, 0x4F2E27, 0x5B3629], fall(0.6), grain(0.7), belly(0.4), sheen(0.22);
    GREY_SHEET "grey sheet" [0x443E3A, 0x4F4843, 0x5C5550, 0x6B6662, 0x7B7672, 0x8C8682], fall(0.3), grain(0.9), clump(2.0), belly(0.6), fleck((0x6A584C, 0.16));
    /// what one sees through the cracks: dark red, and the colour of a coal where it is thin
    KILN_FIRE "the fire in the kiln" [0x620B04, 0x790C02, 0x8C1408, 0xAA1C02, 0xC23A0A, 0xD8601A], grain(1.2), glow(0.75);
    // ---- iron, and what is as good as iron
    /// pipe that has been in a wall, and hands that have been on the pipe
    HEAP_GAS_PIPE "rubbed gas pipe" [0x3B3331, 0x49403D, 0x574D49, 0x655B55, 0x746A62, 0x827870], fall(0.5), grain(0.7), belly(1.5), fleck((0x5E4A3C, 0.14));
    HEAP_WIPED_BLACK "wiped black" [0x1C1917, 0x25211F, 0x2E2A28, 0x383331, 0x423D39, 0x4C4643], fall(0.5), grain(0.7), belly(0.9), fleck((0x33281F, 0.12));
    /// lamps and bedsteads, with the dust off
    HEAP_PALE_BRONZE "bedstead, wiped" [0x6E5044, 0x805F51, 0x936F5E, 0xA47F6D, 0xB3917F, 0xC3A391], fall(0.6), grain(0.6), clump(1.8), belly(1.6), fleck((0x98806A, 0.20)), sheen(0.6);
    /// grey, from the stove: soot takes the shine off it
    HEAP_CHARCOAL "charcoal" [0x191716, 0x211E1D, 0x2A2625, 0x322F2D, 0x3B3735, 0x45403D], fall(0.4), grain(0.6), belly(0.8), sheen(0.2);
    /// iron that has been so hot that it went violet, and stayed so
    HEAP_TEMPERED "tempered iron" [0x292841, 0x393451, 0x4B4062, 0x5E4D70, 0x715B7E, 0x84698B], fall(0.55), grain(0.7), clump(2.2), belly(1.6), fleck((0x7A4A52, 0.16)), sheen(0.5);
    /// and where it was only nearly as hot
    HEAP_STRAW "straw-coloured iron" [0x845738, 0x96663E, 0xA77643, 0xB5874C, 0xC3995A, 0xCFAB69], fall(0.6), grain(0.6), belly(1.0), sheen(0.6);
    /// rust with the fire still in it
    HEAP_RED_HOT "red-hot rust" [0x952109, 0xAA3305, 0xBC480E, 0xD1590A, 0xE26E16, 0xED8637], fall(0.45), grain(0.9), belly(1.0), fleck((0xB03A20, 0.16)), glow(0.25);
    /// a stove pipe with the stove still on: red-brown, and in places it has gone orange
    HEAP_HOT_PIPE "stove pipe, in use" [0x33211C, 0x442B24, 0x55372D, 0x674236, 0x794F40, 0x8B5D4B], fall(0.5), grain(0.7), clump(2.6), belly(1.5), fleck((0x94401A, 0.24)), sheen(0.3);
    HEAP_BEDSTEAD "bedstead brown" [0x664432, 0x76523C, 0x866146, 0x957053, 0xA28163, 0xAF9274], fall(0.65), grain(0.7), belly(1.4), fleck((0x8C6A58, 0.18)), sheen(0.6);
    HEAP_BED_KNOB "bed knob" [0xA07844, 0xB1884D, 0xC19A57, 0xD0AC67, 0xDDBF7D, 0xEAD293], fall(0.7), grain(0.5), belly(0.9), edge(0.5), sheen(0.75);
    /// what mattresses are made of
    HEAP_TICKING "mattress ticking" [0x989186, 0xA69F93, 0xB4AEA1, 0xC2BDAF, 0xD0CBBE, 0xDFDBCE], fall(0.3), grain(0.4), weave(Weave::Ribs), sheen(0.05);
    HEAP_WASH_TUB "wash tub zinc" [0x676D6F, 0x757C7E, 0x848C8D, 0x949C9D, 0xA4ACAC, 0xB5BCBB], fall(0.5), grain(0.5), clump(2.8), belly(1.1), sheen(0.5);
    HEAP_TUB_BLUE "enamel rim" [0x1E3663, 0x254577, 0x2B548A, 0x35649B, 0x4374A7, 0x5385B4], fall(0.5), grain(0.4), belly(1.1), edge(0.6), sheen(0.45);
    /// it stood in the garden, and then it stood in the garden all winter
    HEAP_GARDEN_RUST "garden rust" [0x5E2D1E, 0x703923, 0x824526, 0x93532D, 0xA16337, 0xB07343], fall(0.45), grain(0.9), clump(2.2), belly(1.2), fleck((0x8E3A22, 0.18)), sheen(0.05);
    // ---- paint
    /// what is on every railing
    HEAP_RAILING_GREEN "railing green" [0x153524, 0x1F442E, 0x2A5338, 0x386242, 0x49714F, 0x59805C], fall(0.55), grain(0.45), belly(1.2), edge(0.6), sheen(0.35);
    HEAP_DIGGER_YELLOW "digger yellow" [0xA56C26, 0xB77C21, 0xC98C16, 0xD79F21, 0xE3B23B, 0xEEC651], fall(0.5), grain(0.5), belly(1.0), edge(0.4), sheen(0.3);
    HEAP_BARRIER_RED "barrier red" [0x7C1119, 0x911D1E, 0xA62822, 0xB8392B, 0xC64E39, 0xD46248], fall(0.5), grain(0.45), belly(1.0), sheen(0.3);
    HEAP_ASPHALT "asphalt" [0x1E1F22, 0x27292D, 0x313438, 0x3C3F43, 0x474A4E, 0x52565A], fall(0.4), grain(0.8), clump(1.2), belly(0.7), sheen(0.1);
    HEAP_KERB_YELLOW "kerb yellow" [0xB07A20, 0xC18B16, 0xD19C03, 0xDEAF19, 0xE8C43B, 0xF2D855], fall(0.45), grain(0.5), belly(0.8), sheen(0.15);
    /// a bath in a colour that nobody has asked for since
    HEAP_BATHROOM "bathroom suite" [0x6F8E82, 0x7C9F91, 0x89B0A0, 0x9AC0B0, 0xADD0C0, 0xC0E0D1], fall(0.5), grain(0.4), belly(1.0), edge(0.5), sheen(0.5);
    HEAP_FRIDGE_WHITE "refrigerator white" [0x9B9FA1, 0xABAFB2, 0xBBC0C2, 0xCBD1D3, 0xDDE1E3, 0xEFF2F4], fall(0.5), grain(0.4), belly(0.9), edge(0.3), sheen(0.5);
    HEAP_WARD_CREAM "ward cream" [0xA19780, 0xAFA68D, 0xBEB599, 0xCBC4A8, 0xD9D3BA, 0xE6E2CC], fall(0.4), grain(0.45), belly(0.8), sheen(0.3);
    HEAP_PEA_GREEN "corridor green" [0x475843, 0x54664C, 0x617456, 0x708261, 0x81906E, 0x919E7D], fall(0.45), grain(0.45), belly(1.0), sheen(0.3);
    HEAP_PINK_PRIMER "pink primer" [0x895153, 0x9B5F5F, 0xAE6D6B, 0xBE7D78, 0xCC8F88, 0xDAA198], fall(0.45), grain(0.6), belly(1.0), sheen(0.1);
    HEAP_GREY_PRIMER "grey primer" [0x505356, 0x5C6063, 0x696D71, 0x767A7E, 0x83888C, 0x91969A], fall(0.45), grain(0.6), belly(1.0), sheen(0.1);
    HEAP_STOP_RED "stop red" [0x770112, 0x8E0E18, 0xA61B1E, 0xBA2F29, 0xCA4539, 0xDB5A49], fall(0.5), grain(0.4), belly(1.0), sheen(0.3);
    HEAP_SIGN_WHITE "sign white" [0xA9A7A3, 0xB7B6B2, 0xC6C5C0, 0xD5D3CF, 0xE3E2DF, 0xF2F2EF], fall(0.35), grain(0.4), belly(0.7), sheen(0.3);
    /// printed on tin
    HEAP_TOMATO "label red" [0x80070D, 0x97150E, 0xAE220D, 0xC13718, 0xD04F2D, 0xDE6640], fall(0.5), grain(0.35), belly(1.1), edge(0.4), sheen(0.45);
    HEAP_BASIL "label green" [0x194224, 0x24512C, 0x306033, 0x3F703C, 0x517F49, 0x638E55], fall(0.45), grain(0.35), belly(0.9), sheen(0.4);
    HEAP_TOY_BLUE "toy blue" [0x18417C, 0x185092, 0x145FAA, 0x1D70BB, 0x3281C6, 0x4692D0], fall(0.5), grain(0.4), belly(1.1), edge(0.4), sheen(0.4);
    HEAP_TOY_RED "toy red" [0x86111B, 0x9C1D21, 0xB22A26, 0xC53C31, 0xD35342, 0xE16852], fall(0.5), grain(0.4), belly(1.1), edge(0.4), sheen(0.4);
    HEAP_TOY_YELLOW "toy yellow" [0xB2822D, 0xC4932A, 0xD5A425, 0xE2B737, 0xEDCA57, 0xF8DE73], fall(0.45), grain(0.4), belly(1.0), edge(0.3), sheen(0.4);
    /// gloss, over eleven other coats of gloss
    HEAP_DOOR "front door green" [0x053122, 0x0C412D, 0x155137, 0x246043, 0x377050, 0x497F5D], fall(0.6), grain(0.3), belly(1.3), edge(0.9), sheen(0.5);
    HEAP_LETTER_BRASS "letter-box brass" [0x936C3D, 0xA87F46, 0xBC934E, 0xCEA960, 0xDCC07B, 0xEBD696], fall(0.7), grain(0.4), belly(1.0), edge(0.5), sheen(0.75);
    /// brick, in the dark, where trains go over
    HEAP_BRICK_DUST "railway arch" [0x242228, 0x2E2B32, 0x38343C, 0x433E47, 0x4E4851, 0x5A525C], fall(0.4), grain(0.8), belly(0.8), sheen(0.05);
    HEAP_SPRAY_VIOLET "spray violet" [0x5E3685, 0x73419A, 0x884CAF, 0x9D5CBF, 0xAF6FCA, 0xC182D4], fall(0.4), grain(0.4), belly(0.8), sheen(0.3);
    HEAP_SPRAY_LIME "spray lime" [0x76923B, 0x87A438, 0x99B531, 0xADC63A, 0xC3D653, 0xD8E669], fall(0.4), grain(0.4), belly(0.8), sheen(0.3);
    HEAP_SHARK_BACK "shark's back" [0x313F4B, 0x3C4D5B, 0x485C6A, 0x566B79, 0x657A87, 0x758A95], fall(0.5), grain(0.5), belly(1.3), edge(0.4), sheen(0.35);
    HEAP_SHARK_BELLY "shark's belly" [0x97A0A4, 0xA4AFB2, 0xB2BEC0, 0xC1CCCE, 0xD0DBDC, 0xE1EAEA], fall(0.4), grain(0.4), belly(0.8), sheen(0.35);
    HEAP_GUMS "gums" [0x6E172C, 0x832134, 0x992C3B, 0xAC3C45, 0xBA5051, 0xC8635F], fall(0.4), grain(0.3), belly(0.8), sheen(0.4);
    HEAP_SMALL_TEETH "small teeth" [0xB5B1A3, 0xC3BEB0, 0xD0CCBE, 0xDDDACC, 0xEAE7DD, 0xF7F5EE], fall(0.3), grain(0.3), belly(0.5), sheen(0.4);
    HEAP_CANINES "other people's teeth" [0xA19780, 0xB0A68E, 0xBFB69C, 0xCDC5AC, 0xDBD5BF, 0xE9E5D2], fall(0.4), grain(0.4), belly(0.7), sheen(0.4);
    HEAP_FLAME_ORANGE "painted fire" [0xB6451F, 0xCC5510, 0xDF6902, 0xEE7F0B, 0xFB9728, 0xFFB258], fall(0.4), grain(0.3), belly(0.8), sheen(0.45);
    HEAP_FLAME_YELLOW "painted fire, the hot part" [0xCD9130, 0xDCA22C, 0xEBB327, 0xF4C53D, 0xFBD962, 0xFFEC94], fall(0.4), grain(0.3), belly(0.7), sheen(0.45);
    HEAP_DINER_TURQUOISE "diner turquoise" [0x2F757C, 0x36878D, 0x3E9A9D, 0x51ABAC, 0x6DBCBA, 0x88CDC8], fall(0.5), grain(0.3), belly(1.2), edge(0.6), sheen(0.5);
    HEAP_CHERRY_VINYL "cherry vinyl" [0x6B0621, 0x821228, 0x991D2F, 0xAD3038, 0xBC4645, 0xCC5B53], fall(0.5), grain(0.35), belly(1.1), edge(0.5), sheen(0.45);
    HEAP_FAIR_CRIMSON "fairground crimson" [0x5F0418, 0x74101F, 0x8A1D26, 0x9E2E2F, 0xAE413C, 0xBF5449], fall(0.55), grain(0.35), belly(1.2), edge(0.7), sheen(0.5);
    HEAP_FAIR_CREAM "fairground cream" [0xAEA082, 0xBDAE8E, 0xCBBD9B, 0xD8CDAB, 0xE5DCBE, 0xF2EBD1], fall(0.4), grain(0.35), belly(0.8), sheen(0.45);
    HEAP_FAIR_BLUE "fairground blue" [0x04405A, 0x024F6D, 0x085F7D, 0x036F90, 0x287F9C, 0x408FA8], fall(0.5), grain(0.35), belly(1.0), edge(0.5), sheen(0.45);
    // ---- what shines
    /// the sky, the road, and a dark line where they meet
    HEAP_BUMPER "bumper chrome" [0x464E57, 0x626B72, 0x80898E, 0xA0A8AB, 0xC2C8CA, 0xE5E9E9], fall(0.7), grain(0.4), clump(2.6), belly(0.8), edge(0.4), sheen(0.95);
    /// the black of sewing machines and hearses: five coats, and rubbed down between them
    HEAP_GLOSS_BLACK "black japan" [0x16161D, 0x22222A, 0x2E2F38, 0x3A3C46, 0x474A53, 0x545861], fall(0.65), grain(0.35), clump(3.0), edge(1.0), belly(1.4), sheen(0.5);
    HEAP_JAPAN_RED "japan red" [0x3D1014, 0x4D171A, 0x5F1F1F, 0x6E2925, 0x7B372E, 0x884538], fall(0.6), grain(0.35), clump(3.0), edge(0.8), belly(1.2), sheen(0.5);
    /// gold leaf, put on with a thumb
    HEAP_GILT "thumbed gilt" [0x845738, 0x9E6A3C, 0xB77F3D, 0xCA974C, 0xD9B167, 0xE8CB84], fall(0.65), grain(0.7), clump(2.0), belly(1.2), edge(0.4), fleck((0xAA6A38, 0.14)), sheen(0.75);
    // ---- soft things
    /// a rabbit, dyed; kings had it off something else
    HEAP_ERMINE "nearly ermine" [0xA8A49E, 0xB6B2AC, 0xC4C1BA, 0xD3D0CA, 0xE1DFDA, 0xF0EEEA], fall(0.3), grain(0.5), belly(0.6), sheen(0.05);
    HEAP_PLYWOOD "plywood" [0x8A6A4C, 0x9A7956, 0xA98961, 0xB7996F, 0xC4AA80, 0xD1BB92], fall(0.3), grain(0.5), weave(Weave::Grain), sheen(0.15);
    /// silver on the roll, and grey by the evening
    HEAP_DUCT_TAPE "duct tape" [0x616366, 0x707275, 0x7F8285, 0x8E9194, 0x9EA1A4, 0xAEB1B4], fall(0.4), grain(0.5), belly(1.0), sheen(0.35);
}

/// The four that hang in a picture are made of just what they are made of there, whatever has become of their finish since.
pub fn as_in_the_picture(l: Look) -> Look {
    let same = |m: Mat| l.metal.ramp == m.ramp;
    let chequer = |m: Mat| m.weave(Weave::Check).grain(0.7);
    let p = if same(HEAP_GAS_PIPE) {
        Look { metal: PIPE, dark: SCRAP, trim: LAMP_BRONZE, wood: CHAIR_LEG, wrap: chequer(CHAIR_LEG), blade: EDGE, accent: STEEL, ..l }
    } else if same(HEAP_HOT_PIPE) {
        Look { metal: STOVE_PIPE, dark: GRATE, trim: LAMP_BRONZE, wood: BOX_WOOD, wrap: chequer(BOX_WOOD), blade: EDGE_DARK, accent: HOT_RUST, ..l }
    } else if same(HEAP_TEMPERED) {
        Look { metal: KILN_PIPE, dark: KILN_IRON, trim: SCORCHED, wood: KILN_WOOD, wrap: chequer(KILN_WOOD), blade: TIN_BLADE, accent: COOLING_RUST, glow: KILN_FIRE, ..l }
    } else if same(HEAP_BEDSTEAD) {
        Look { metal: ANVIL_FACE, dark: ANVIL, trim: BED_BRONZE, wood: CHAIR_LEG, wrap: TAPE, blade: GREY_SHEET, accent: RED_LEAD, ..l }
    } else {
        return l;
    };
    p.sorted()
}

// ------------------------------------------------------------- drawings

const SCALLOP: &[&str] = &["11111", ".121.", "..1.."];

/// Whatever lies along the weapon. A magazine and a grip stand, and their squares are counted from the foot up: what is drawn for a
/// barrel comes out on them as squares lying about.
const LYING: u16 = skin::ALL & !(skin::slot(Slot::Mag) | skin::slot(Slot::Grip));

/// (Most of what they have is a pipe two squares high, or three: these find something to do on that as well. Once along the flank, and
/// not on every face there is all the way round.)
fn flank(q: &Spot) -> bool {
    q.h > 1 && q.w > 3 && matches!(q.way, Side)
}
/// Teeth, hanging from the upper edge of the flank.
fn fangs(_: &Skin, q: &Spot) -> Ink {
    let x = q.s.rem_euclid(4);
    skin::one(flank(q) && (q.v == 0 && x < 3 || q.v == 1 && x == 1))
}
/// Four strokes and one across them, as many times as there is room. (On a thin pipe they are five in a row, and nothing across.)
fn tally(_: &Skin, q: &Spot) -> Ink {
    let (rows, from) = (q.h.min(4), (q.h - q.h.min(4)) / 2);
    let (n, y) = ((q.w + 1) / 11, q.v - from);
    let u = q.u - (q.w - n * 11 + 2) / 2;
    if !flank(q) || n < 1 || u < 0 || u >= n * 11 || !(0..rows).contains(&y) {
        return skin::LEAVE;
    }
    let x = u % 11;
    if q.h < 3 {
        return skin::one(x < 9 && x % 2 == 0);
    }
    if (0..2).contains(&(x - (rows - 1 - y) * 6 / (rows - 1))) { skin::TWO } else { skin::one(x < 7 && x % 2 == 0) }
}
/// Sewn up along the middle, with whatever was in the needle.
fn stitches(_: &Skin, q: &Spot) -> Ink {
    let mid = (q.h - 1) / 2;
    skin::one(flank(q) && if q.h < 4 { q.v == mid && q.s.rem_euclid(3) != 2 } else { q.v == mid || (q.v - mid).abs() == 1 && q.s.rem_euclid(4) == 0 })
}
/// A patch of something else now and then, all the way round, and a row of stitches at either end of it.
fn patches(k: &Skin, q: &Spot) -> Ink {
    let x = (q.s + (k.at * 16.0) as i32).rem_euclid((k.size + k.gap) as i32);
    let n = k.size as i32;
    if x < n { skin::ONE } else if (x == n || x == (k.size + k.gap) as i32 - 1) && q.t & 1 == 0 { skin::TWO } else { skin::LEAVE }
}
/// One line, up and down, from the one end to the other: mind the current. (Where there is no room for up and down it goes straight on.)
fn zigzag(_: &Skin, q: &Spot) -> Ink {
    if !flank(q) || q.h < 3 {
        return skin::one(flank(q) && q.v == 1);
    }
    let n = (q.h - 1).min(3);
    let x = q.s.rem_euclid(n * 2);
    skin::one(q.v - (q.h - 1 - n) / 2 == if x < n { x } else { n * 2 - x })
}
/// A bolt head in every fourth square, and the dark of it underneath.
fn heads(_: &Skin, q: &Spot) -> Ink {
    let mid = (q.h - 1) / 2;
    if !flank(q) || q.s.rem_euclid(4) != 0 { skin::LEAVE } else if q.v == mid { Ink(1, 1) } else if q.v == mid + 1 { Ink(0, -2) } else { skin::LEAVE }
}

/// Three tins of paint that were not finished, one after the other, with a seam as straight as the masking tape.
fn thirds(k: &Skin, q: &Spot) -> Ink {
    if q.along < k.at - k.size * 0.5 { skin::ONE } else if q.along > k.at + k.size * 0.5 { skin::TWO } else { skin::LEAVE }
}
/// Round a tin: a pale panel on the middle of it, and on that what was in it. (The red of it is the red of the tin.)
fn label(_: &Skin, q: &Spot) -> Ink {
    let (mid, far) = ((q.w - 1) / 2, (q.u - (q.w - 1) / 2).abs());
    let half = if q.w > 14 { 3 } else { 2 };
    if q.w < 8 || matches!(q.way, End) || far > half || q.u > mid + half {
        return skin::LEAVE;
    }
    let top = (q.h - 3) / 2;
    if q.h > 4 && far == 0 && q.v == top { skin::TWO } else if q.h > 4 && far < 2 && (top + 1..top + 3).contains(&q.v) { skin::LEAVE } else { skin::ONE }
}
/// The rims of it, where the tin comes through at both ends.
fn rims(_: &Skin, q: &Spot) -> Ink {
    skin::one(q.w > 5 && (q.u == 0 || q.u == q.w - 1))
}
/// A door has panels: a groove a square in from the edge, dark above and light below.
fn panels(_: &Skin, q: &Spot) -> Ink {
    let (x, y) = (q.u.min(q.w - 1 - q.u), q.v.min(q.h - 1 - q.v));
    if q.w < 7 || q.h < 4 || x == 0 || y == 0 || x > 1 && y > 1 { skin::LEAVE } else if q.v == 1 || q.u == 1 { Ink(0, -2) } else { Ink(0, 1) }
}
/// A mouth, from `at` of the way on: teeth above, teeth below, and gums between.
fn mouth(k: &Skin, q: &Spot) -> Ink {
    if q.along < k.at {
        return skin::LEAVE;
    }
    let tooth = |odd: i32| if q.s.rem_euclid(2) == odd { skin::TWO } else { skin::ONE };
    // (only on the flank: a round thing has faces enough to be all mouth)
    if !matches!(q.way, Side) {
        return skin::LEAVE;
    }
    match (q.h, q.v - (q.h - 1) / 2) {
        (1, _) => skin::ONE,
        // (no room for both rows of them: teeth, and a lip)
        (2, 0) => if q.s.rem_euclid(3) == 0 { skin::ONE } else { skin::TWO },
        (2, _) => skin::ONE,
        (_, -1) => tooth(0),
        (_, 0) => skin::ONE,
        (_, 1) => tooth(1),
        _ => skin::LEAVE,
    }
}
/// It was leant against something wet: the foot of each larger face is gone, at one of its ends.
fn rusted_foot(k: &Skin, q: &Spot) -> Ink {
    if q.w < 6 || q.h < 3 || !matches!(q.way, Side) {
        return skin::LEAVE;
    }
    let u = if q.luck(q.w, q.h) < 0.5 { q.u } else { q.w - 1 - q.u };
    let up = q.h - 1 - q.v;
    let long = (k.size as i32).min(q.w / 2) - up * 2;
    if u < long - 1 { skin::ONE } else if u < long { skin::TWO } else { skin::LEAVE }
}
/// Black and white squares along the foot of whatever is high enough, as round a counter.
fn counter(_: &Skin, q: &Spot) -> Ink {
    if q.h < 4 || q.w < 5 || matches!(q.way, Top | Under) || q.v < q.h - 2 { skin::LEAVE } else if (q.s + q.v) & 1 == 0 { skin::ONE } else { skin::TWO }
}
/// Wound round with it, and every fifth turn is another roll.
fn wound(k: &Skin, q: &Spot) -> Ink {
    let x = q.s + (k.at * 16.0) as i32;
    if x.rem_euclid(20) < 3 { skin::ONE } else if x.rem_euclid(4) == 3 { Ink(0, -2) } else { skin::LEAVE }
}
/// Two lines along the foot of it, as at the side of a road, on whatever there is.
fn kerb(_: &Skin, q: &Spot) -> Ink {
    skin::one(match q.way {
        Side if q.h < 2 => false,
        Side if q.h < 4 => q.v == 1,
        Side => q.v == q.h - 1 - (q.h > 5) as i32 || q.v == q.h - 3 - (q.h > 5) as i32,
        Upper => q.h == 2 && q.v == 1,
        _ => false,
    })
}
/// The lower half of a wall is another colour, with a line where it begins.
fn wainscot(_: &Skin, q: &Spot) -> Ink {
    let from = (q.h + 1) / 2;
    match q.way {
        _ if matches!(q.slot, Slot::Mag | Slot::Grip) => skin::ONE,
        Lower | Under => skin::ONE,
        Side | End if q.v >= from => if q.v == from && q.h > 4 { skin::TWO } else { skin::ONE },
        _ => skin::LEAVE,
    }
}
/// Pale underneath, as fish are.
fn belly(_: &Skin, q: &Spot) -> Ink {
    skin::one(match q.way {
        _ if matches!(q.slot, Slot::Mag | Slot::Grip) => true,
        Lower | Under => true,
        Side => q.h > 3 && q.v >= q.h - q.h / 3,
        _ => false,
    })
}
/// Fire from the muzzle back: tongues two squares high, in front all of it, further back only the longer ones. (Counted in squares: on
/// a spear half the length of it would be no flame but a yellow spear.)
fn licks(k: &Skin, q: &Spot) -> Ink {
    if !LYING & skin::slot(q.slot) != 0 {
        return skin::LEAVE;
    }
    let all = (q.s as f32 + 0.5) / q.along.max(0.02);
    let x = all - q.s as f32;
    let n = q.t.div_euclid(2);
    let tongue = ((k.at * all).min(k.size) * (0.55 + 0.45 * q.luck(n, 13))).round() - (q.t & 1) as f32 * 2.0;
    if x < tongue - 2.0 { skin::ONE } else if x < tongue { skin::TWO } else { skin::LEAVE }
}
/// Somebody has walked along it with a tin: a stretch covered on top, down the flanks it has run in stripes two squares wide, then nothing,
/// then another stretch.
fn runs(k: &Skin, q: &Spot) -> Ink {
    if !LYING & skin::slot(q.slot) != 0 {
        return skin::LEAVE;
    }
    let (n, x) = (q.s.div_euclid(5), q.s.rem_euclid(5));
    match q.way {
        _ if n.rem_euclid(3) == (k.at * 3.0) as i32 => skin::LEAVE,
        Top | Upper => skin::ONE,
        Side if x < 2 => skin::one(q.v < 1 + (q.luck(n, 17) * k.size) as i32),
        Side => skin::one(q.v == 0 && q.h > 2),
        _ => skin::LEAVE,
    }
}

const SKULL: &[&str] = &[".WXW.", "W#X#W", "WXXXW", ".W#W.", ".V.V."];
const CROWN: &[&str] = &["w.w.w", "wwwww", "vvvvv"];
const ARROW: &[&str] = &["w...w..", "ww..ww.", "www.www", "vv..vv.", "v...v.."];
const FIVE: &[&str] = &["W.W.W.ww", "W.W.wwW.", "W.wwW.W.", "wwW.W.W."];
const MARROW: &[&str] = &["W.....W", "XWWWWWX", "W.....W"];
const DICE: &[&str] = &["XXXXX", "X#X#X", "XXXXX", "W#W#W", "WWWWW"];
const BITE: &[&str] = &["W.W.W.W", "WWWWWWW", "#######", "XXXXXXX", "X.X.X.X"];
const RAT: &[&str] = &["...ggg.g.", "..ggggggg", "g.gggggWg", ".gg.g..g."];
const KISS: &[&str] = &[".ww.ww.", "wwwwwww", "u#####u", ".vvvvv.", "..vvv.."];
const EYE: &[&str] = &["XXXX", "X##X", "XX#X", ".XX."];
const NOPE: &[&str] = &["w...w", ".w.w.", "..w..", ".w.w.", "w...w"];
const HEART: &[&str] = &["ww.ww", "wxwww", ".www.", "..v.."];

pub const COAT: Coat = Coat {
    book: &[
        Page { name: "teeth", weight: 1.4, least: 0, skin: |_, _| Skin::new(fangs, HEAP_CANINES, HEAP_CANINES).over(METAL | DARK).only(LYING) },
        Page { name: "keeping count", weight: 1.2, least: 0, skin: |l, _| Skin::new(tally, HEAP_CANINES, l.accent).over(METAL | DARK | WOOD).only(LYING) },
        Page { name: "stitched up", weight: 1.1, least: 1, skin: |l, _| Skin::new(stitches, l.trim, l.trim).over(METAL | DARK | WOOD).only(LYING) },
        Page { name: "patched", weight: 1.1, least: 0, skin: |l, d| Skin::new(patches, l.accent, l.trim).size(*d.pick(&[4.0, 5.0, 6.0])).gap(d.range(8.0, 13.0).floor()).at(d.f()).over(METAL | WOOD).only(LYING) },
        Page { name: "mind the current", weight: 1.0, least: 1, skin: |l, _| Skin::new(zigzag, l.accent, l.accent).over(METAL).only(LYING) },
        Page { name: "bolt heads", weight: 1.3, least: 0, skin: |l, _| Skin::new(heads, l.trim, l.trim).over(METAL | DARK).only(LYING) },
        Page { name: "hooped", weight: 0.9, least: 0, skin: |l, d| Skin::new(skin::stripes, l.accent, l.accent).size(3.0).gap(4.0).at(d.f()).over(METAL).only(skin::slot(Slot::Barrel)) },
        Page { name: "ran out of paint", weight: 1.1, least: 0, skin: |l, d| Skin::new(skin::halves, l.accent, l.dark).at(d.range(0.55, 0.75)).lean(d.range(-1.0, 1.0)).over(METAL | TRIM) },
        Page { name: "it dripped", weight: 0.9, least: 0, skin: |l, d| Skin::new(runs, l.accent, l.accent).at(d.range(0.0, 0.99)).size(d.range(3.0, 5.0)).over(METAL) },
        Page { name: "flames", weight: 0.9, least: 2, skin: |l, d| Skin::new(licks, l.accent, l.trim).at(d.range(0.35, 0.55)).size(26.0).over(METAL | DARK) },
        Page { name: "corners", weight: 1.0, least: 1, skin: |l, d| Skin::new(skin::corners, l.trim, l.trim).size(d.range(2.0, 4.0)).over(METAL | DARK | WOOD).only(LYING) },
        Page { name: "rings", weight: 1.0, least: 0, skin: |l, d| Skin::new(skin::stripes, l.trim, l.trim).size(1.0).gap(*d.pick(&[4.0, 6.0])).over(METAL).only(skin::slot(Slot::Barrel) | skin::slot(Slot::Muzzle)) },
    ],
    marks: &[
        Stamp::drawn(SKULL).weight(1.3), Stamp::drawn(CROWN).weight(1.4), Stamp::drawn(ARROW).weight(0.8), Stamp::drawn(FIVE).weight(1.4), Stamp::drawn(BITE), Stamp::drawn(RAT).weight(0.7), Stamp::drawn(KISS).weight(0.8),
        Stamp::drawn(NOPE).weight(1.2), Stamp::drawn(MARROW).weight(1.2), Stamp::drawn(DICE).weight(0.9), Stamp::drawn(HEART).weight(0.8), Stamp::words("NO", 'w').weight(1.2), Stamp::words("OW", 'W').weight(0.8), Stamp::words("MINE", 'w').weight(0.9),
        Stamp::words("OUT", 'W').weight(0.7), Stamp::number(2, 'W').weight(0.8),
    ],
    laid: [10, 24, 46, 70, 90, 0],
    marked: [18, 40, 52, 62, 72, 0],
};

// ------------------------------------------------------------- finishes

/// (`as_in_the_picture` knows the first four by their metal, so that has to stay as it is.)
pub fn black_iron(d: &mut Dice) -> Look {
    let leg = CHAIR_LEG.toned(d.range(1.15, 1.35), 1.1);
    Look { metal: HEAP_GAS_PIPE, dark: HEAP_WIPED_BLACK, trim: HEAP_PALE_BRONZE, wood: leg, wrap: leg.weave(Weave::Check).grain(0.7), blade: EDGE, accent: HEAP_BARRIER_RED.toned(d.range(0.72, 0.85), 0.8), glow: LAMP, ..BARE }
}
pub fn hot_rust(d: &mut Dice) -> Look {
    Look { metal: HEAP_HOT_PIPE, dark: HEAP_CHARCOAL, trim: HEAP_GARDEN_RUST.toned(d.range(0.98, 1.1), 1.0), wood: BOX_WOOD.toned(1.2, 1.1), wrap: BOX_WOOD.toned(1.1, 1.1).weave(Weave::Check).grain(0.7), blade: EDGE_DARK, accent: HEAP_RED_HOT, glow: LAMP, ..BARE }
}
/// Violet where it was hottest, straw where it was not, and there is still something going on inside.
pub fn through_the_fire(_: &mut Dice) -> Look {
    Look { metal: HEAP_TEMPERED, dark: HEAP_CHARCOAL.toned(0.9, 1.0), trim: HEAP_STRAW, wood: KILN_WOOD, wrap: KILN_WOOD.weave(Weave::Check).grain(0.7), blade: TIN_BLADE, accent: HEAP_RED_HOT, glow: LAVA, ..BARE }
}
/// The bed itself, and what was on it.
pub fn bedstead_bronze(d: &mut Dice) -> Look {
    Look { metal: HEAP_BEDSTEAD, dark: ANVIL.toned(0.85, 1.0), trim: HEAP_BED_KNOB, wood: CHAIR_LEG.toned(d.range(1.0, 1.2), 1.1), wrap: HEAP_TICKING.stained(*d.pick(&[0x3A4C7A, 0x7A3A3A, 0x4A4A4A]), 0.25), blade: GREY_SHEET.toned(1.1, 0.7), accent: HEAP_JAPAN_RED.toned(1.15, 1.0), glow: LAMP, ..BARE }
}
pub fn tin_and_string(d: &mut Dice) -> Look {
    Look { metal: HEAP_WASH_TUB.toned(d.range(0.92, 1.04), 1.0), dark: HEAP_WIPED_BLACK.toned(1.1, 1.3), trim: HEAP_TUB_BLUE.turned(d.range(-14.0, 14.0)), wood: HEAP_PLYWOOD.toned(d.range(0.62, 0.78), 1.0), wrap: CORD.toned(d.range(0.8, 1.0), 1.0), blade: GREY_SHEET.toned(1.15, 0.6), accent: *d.pick(&[HEAP_TOMATO, HEAP_BASIL, HEAP_TUB_BLUE.toned(1.35, 0.9)]), glow: LAMP, ..BARE }
}
pub fn council_green(d: &mut Dice) -> Look {
    Look { metal: HEAP_RAILING_GREEN.turned(d.range(-10.0, 14.0)).toned(d.range(0.95, 1.12), 1.0), dark: HEAP_WIPED_BLACK, trim: GREY_SHEET.toned(1.15, 0.6), wood: CHAIR_LEG.toned(1.2, 1.1), wrap: TAPE, blade: EDGE, accent: HEAP_DIGGER_YELLOW, glow: LAMP, ..BARE }
}
/// The digger, and the thing that was put up to keep people out from under it.
pub fn road_works(d: &mut Dice) -> Look {
    let bar = Skin::new(skin::stripes, HEAP_BARRIER_RED, HEAP_BARRIER_RED).size(3.0).gap(3.0).over(TRIM);
    Look { metal: HEAP_DIGGER_YELLOW.turned(d.range(-8.0, 6.0)).toned(d.range(0.94, 1.0), 1.0), dark: HEAP_ASPHALT, trim: HEAP_SIGN_WHITE, wood: HEAP_ASPHALT.toned(1.35, 1.2), wrap: RUBBER, blade: GREY_SHEET, accent: HEAP_BARRIER_RED, glow: RED_EYE, skin: [bar, Skin::none()], ..BARE }
}
/// Primrose, avocado, blush: and black wherever something heavy was dropped in it.
pub fn bath_enamel(d: &mut Dice) -> Look {
    let suite = *d.pick(&[HEAP_BATHROOM, HEAP_BATHROOM.turned(-70.0), HEAP_BATHROOM.turned(155.0), HEAP_BATHROOM.turned(55.0)]);
    let knocks = Skin::new(skin::corners, HEAP_WIPED_BLACK, HEAP_WIPED_BLACK).size(d.range(1.0, 2.9)).over(METAL);
    Look { metal: suite, dark: HEAP_WIPED_BLACK, trim: HEAP_BUMPER.toned(0.9, 0.8), wood: CHAIR_LEG.toned(d.range(1.1, 1.4), 1.1), wrap: RUBBER, blade: EDGE, accent: HEAP_CHERRY_VINYL, glow: LAMP, skin: [knocks, Skin::none()], ..BARE }
}
pub fn chrome_and_teeth(d: &mut Dice) -> Look {
    let bite = Skin::new(fangs, HEAP_CANINES, HEAP_CANINES).over(DARK | WOOD);
    Look { metal: HEAP_BUMPER, dark: HEAP_CHARCOAL.toned(0.95, 1.0), trim: HEAP_CHERRY_VINYL.toned(d.range(0.9, 1.1), 1.0), wood: HEAP_GLOSS_BLACK, wrap: LEATHER.toned(0.62, 0.8), blade: SILVER, accent: HEAP_CANINES, glow: RED_EYE, skin: [bite, Skin::none()], ..BARE }
}
/// Lined out in gold, as the machine was that made the curtains.
pub fn black_japan(d: &mut Dice) -> Look {
    let lined = Skin::new(skin::piping, HEAP_GILT.toned(d.range(0.9, 1.0), 1.0), HEAP_GLOSS_BLACK).over(METAL | DARK);
    Look { metal: HEAP_GLOSS_BLACK, dark: HEAP_JAPAN_RED.turned(d.range(-10.0, 8.0)).toned(0.9, 1.0), trim: HEAP_GILT, wood: REDWOOD.toned(d.range(1.1, 1.3), 1.0), wrap: LEATHER.toned(0.7, 1.0), blade: SILVER, accent: HEAP_FAIR_CREAM, glow: LAMP, skin: [lined, Skin::none()], ..BARE }
}
/// A crown is only a matter of what one has round the edges.
pub fn king_of_the_heap(d: &mut Dice) -> Look {
    let tails = Skin::new(skin::strewn, HEAP_GLOSS_BLACK, HEAP_GLOSS_BLACK).rows(&["1", "1"]).size(2.0).gap(2.0).at(0.8).over(WRAP);
    let robe = *d.pick(&[HEAP_SPRAY_VIOLET.toned(0.62, 0.85), HEAP_FAIR_CRIMSON, HEAP_TUB_BLUE.toned(0.95, 1.2)]);
    Look { metal: HEAP_GILT, dark: HEAP_GLOSS_BLACK, trim: robe, wood: robe.toned(0.75, 0.9), wrap: HEAP_ERMINE, blade: SILVER, accent: HEAP_BUMPER, glow: LAMP, skin: [tails, Skin::none()], ..BARE }
}

/// Brown, and nothing but brown, and it still works.
pub fn out_all_winter(d: &mut Dice) -> Look {
    Look { metal: HEAP_GARDEN_RUST.turned(d.range(-6.0, 8.0)).toned(d.range(0.92, 1.08), 1.0), dark: HEAP_WIPED_BLACK, trim: GREY_SHEET.toned(d.range(1.1, 1.25), 0.7), wood: DRIFT.toned(d.range(0.75, 0.95), 0.9), wrap: CORD.toned(0.75, 0.9), blade: EDGE_RUST, accent: HEAP_RAILING_GREEN.toned(1.1, 0.9), glow: LAMP, ..BARE }
}
/// Cream above, green below, and a line between them for the trolleys to follow.
pub fn hospital_corridor(d: &mut Dice) -> Look {
    let low = *d.pick(&[HEAP_PEA_GREEN, HEAP_PEA_GREEN, HEAP_PEA_GREEN.turned(60.0)]);
    let wall = Skin::new(wainscot, low, HEAP_WIPED_BLACK).over(METAL);
    Look { metal: HEAP_WARD_CREAM, dark: HEAP_WIPED_BLACK.toned(1.1, 1.0), trim: GREY_SHEET.toned(1.05, 0.5), wood: CHAIR_LEG.toned(1.25, 1.1), wrap: RUBBER, blade: EDGE, accent: HEAP_BARRIER_RED, glow: LAMP, skin: [wall, Skin::none()], ..BARE }
}
/// The other coats were going to come later.
pub fn pink_primer(d: &mut Dice) -> Look {
    let filler = Skin::new(skin::halves, HEAP_GREY_PRIMER, HEAP_CANINES).at(d.range(0.52, 0.7)).lean(d.range(-1.2, 1.2)).over(METAL);
    Look { metal: HEAP_PINK_PRIMER.turned(d.range(-10.0, 6.0)), dark: HEAP_WIPED_BLACK, trim: GREY_SHEET.toned(0.95, 0.5), wood: CHAIR_LEG.toned(1.2, 1.1), wrap: TAPE, blade: EDGE, accent: HEAP_CANINES, glow: LAMP, skin: [if d.chance(0.5) { filler } else { Skin::none() }, Skin::none()], ..BARE }
}
pub fn left_in_the_tins(d: &mut Dice) -> Look {
    let tins = [HEAP_TOY_BLUE.toned(0.95, 0.75), HEAP_DIGGER_YELLOW.toned(0.95, 0.85), HEAP_RAILING_GREEN.toned(1.2, 1.0), HEAP_BARRIER_RED.toned(0.95, 0.85), HEAP_WARD_CREAM, HEAP_PINK_PRIMER];
    let (a, e) = (d.below(6), d.int(1, 2) as usize);
    let (one, two, three) = (tins[a], tins[(a + e) % 6], tins[(a + e + 2) % 6]);
    let done = Skin::new(thirds, two, three).at(d.range(0.42, 0.58)).size(d.range(0.24, 0.34)).over(METAL);
    Look { metal: one, dark: HEAP_WIPED_BLACK, trim: HEAP_GAS_PIPE.toned(1.0, 0.8), wood: CHAIR_LEG.toned(1.2, 1.1), wrap: TAPE, blade: EDGE, accent: two, glow: LAMP, skin: [done, Skin::none()], ..BARE }
}
/// There is a gun in there.
pub fn mostly_tape(d: &mut Dice) -> Look {
    let other = *d.pick(&[HEAP_TOY_BLUE.toned(0.9, 0.9), HEAP_BARRIER_RED, HEAP_TOY_YELLOW, HEAP_CHARCOAL]);
    let roll = Skin::new(wound, other, other).at(d.f()).over(METAL | WOOD).only(LYING);
    Look { metal: HEAP_DUCT_TAPE, dark: HEAP_CHARCOAL.toned(1.05, 1.0), trim: HEAP_GAS_PIPE.toned(0.95, 1.0), wood: HEAP_DUCT_TAPE.toned(0.93, 1.0), wrap: TAPE, blade: EDGE, accent: other, glow: LAMP, skin: [roll, Skin::none()], ..BARE }
}
/// At any time.
pub fn double_yellow_lines(d: &mut Dice) -> Look {
    let kerb = Skin::new(kerb, HEAP_KERB_YELLOW, HEAP_KERB_YELLOW).over(METAL | WOOD).only(skin::ALL & !skin::slot(Slot::Grip));
    Look { metal: HEAP_ASPHALT.toned(d.range(1.1, 1.25), 1.0), dark: HEAP_ASPHALT.toned(0.70, 0.8), trim: HEAP_GREY_PRIMER.toned(1.2, 1.0), wood: HEAP_GREY_PRIMER.toned(0.82, 1.0).weave(Weave::Stone), wrap: RUBBER.toned(0.9, 1.0), blade: EDGE, accent: HEAP_KERB_YELLOW, glow: LAMP, skin: [kerb, Skin::none()], ..BARE }
}
/// It could have been more polite, but it was a sign.
pub fn it_said_stop(d: &mut Dice) -> Look {
    let rim = Skin::new(skin::piping, HEAP_SIGN_WHITE, HEAP_SIGN_WHITE).over(METAL);
    Look { metal: HEAP_STOP_RED.toned(d.range(0.92, 1.04), 1.0), dark: HEAP_WIPED_BLACK, trim: GREY_SHEET.toned(1.2, 0.5), wood: CHAIR_LEG, wrap: TAPE, blade: GREY_SHEET.toned(1.2, 0.5), accent: HEAP_SIGN_WHITE, glow: LAMP, skin: [rim, Skin::none()], mark: Some(Stamp::words("STOP", 'x')), ..BARE }
}
/// Four hundred grams, drained.
pub fn chopped_tomatoes(_: &mut Dice) -> Look {
    let round = Skin::new(label, HEAP_FAIR_CREAM, HEAP_BASIL).over(METAL);
    let tin = HEAP_WASH_TUB.toned(1.12, 0.6).weave(Weave::Plain);
    Look { metal: HEAP_TOMATO, dark: HEAP_BASIL.toned(0.62, 0.85), trim: tin, wood: BOX_WOOD.toned(1.2, 1.1), wrap: HEAP_BASIL.toned(0.7, 0.8).weave(Weave::Check), blade: tin, accent: HEAP_FAIR_CREAM, glow: LAMP, skin: [round, Skin::new(rims, tin, tin).over(METAL)], ..BARE }
}
pub fn refrigerator_white(d: &mut Dice) -> Look {
    let dent = Skin::new(rusted_foot, HEAP_GARDEN_RUST.toned(0.95, 1.1), HEAP_GARDEN_RUST.toned(1.4, 0.9)).size(d.range(4.0, 7.0)).over(METAL);
    Look { metal: HEAP_FRIDGE_WHITE, dark: HEAP_CHARCOAL, trim: HEAP_BUMPER.toned(0.72, 1.0), wood: HEAP_CHARCOAL.toned(1.25, 1.0), wrap: RUBBER, blade: EDGE, accent: d.pick(&[HEAP_BATHROOM, HEAP_BATHROOM.turned(-70.0)]).toned(1.0, 1.4), glow: LAMP, skin: [dent, Skin::none()], ..BARE }
}
/// Whoever it belonged to has grown up, or not.
pub fn out_of_the_toy_box(d: &mut Dice) -> Look {
    let (a, b, c) = *d.pick(&[(HEAP_TOY_BLUE, HEAP_TOY_RED, HEAP_TOY_YELLOW), (HEAP_TOY_RED, HEAP_TOY_BLUE, HEAP_TOY_YELLOW), (HEAP_TOY_YELLOW, HEAP_TOY_BLUE, HEAP_TOY_RED), (HEAP_BASIL.toned(1.25, 1.1), HEAP_TOY_RED, HEAP_TOY_YELLOW)]);
    Look { metal: a, dark: b.toned(0.72, 1.0), trim: c, wood: HEAP_PLYWOOD, wrap: b.toned(0.85, 1.0).weave(Weave::Ribs), blade: HEAP_BUMPER.toned(0.9, 0.5), accent: HEAP_SIGN_WHITE, glow: LAMP, ..BARE }
}
/// Nobody was in.
pub fn somebodys_front_door(d: &mut Dice) -> Look {
    let turn = d.range(-8.0, 30.0);
    let gloss = *d.pick(&[HEAP_DOOR, HEAP_DOOR.turned(turn), HEAP_TUB_BLUE.toned(0.78, 1.0)]);
    Look { metal: gloss, dark: HEAP_GLOSS_BLACK, trim: HEAP_LETTER_BRASS, wood: gloss.toned(0.72, 0.9), wrap: LEATHER.toned(0.75, 0.9), blade: EDGE, accent: HEAP_FAIR_CREAM, glow: LAMP, skin: [Skin::new(panels, gloss, gloss).over(METAL | WOOD), Skin::none()], mark: Some(Stamp::number(2, 'e')), ..BARE }
}
/// Several people have been there before, and one of them had violet.
pub fn under_the_railway_bridge(d: &mut Dice) -> Look {
    let (a, b) = *d.pick(&[(HEAP_SPRAY_VIOLET, HEAP_SPRAY_LIME), (HEAP_SPRAY_LIME, HEAP_SPRAY_VIOLET), (HEAP_SPRAY_VIOLET.turned(-42.0).toned(1.05, 1.1), HEAP_DINER_TURQUOISE.toned(1.1, 1.2))]);
    let run = Skin::new(runs, a, a).at(d.range(0.0, 0.99)).size(d.range(3.0, 6.0)).over(METAL);
    Look { metal: HEAP_BRICK_DUST.toned(1.1, 1.0), dark: HEAP_BRICK_DUST.toned(0.72, 0.7), trim: a, wood: HEAP_PLYWOOD.toned(d.range(0.66, 0.78), 1.1), wrap: TAPE, blade: EDGE_DARK, accent: b, glow: LAMP, skin: [run, Skin::none()], ..BARE }
}
/// The end with the teeth is the front.
pub fn it_has_teeth(d: &mut Dice) -> Look {
    let belly = Skin::new(belly, HEAP_SHARK_BELLY, HEAP_SHARK_BELLY).over(METAL);
    let bite = Skin::new(mouth, HEAP_GUMS, HEAP_SMALL_TEETH).at(d.range(0.62, 0.74)).over(METAL | DARK).only(LYING);
    Look { metal: HEAP_SHARK_BACK.turned(d.range(-14.0, 14.0)), dark: HEAP_SHARK_BACK.toned(0.58, 0.8), trim: HEAP_SHARK_BELLY.toned(0.95, 1.0), wood: HEAP_SHARK_BACK.toned(0.70, 0.9), wrap: RUBBER, blade: SILVER.toned(0.9, 1.0), accent: HEAP_GUMS, glow: RED_EYE, skin: [belly, bite], mark: Some(Stamp::drawn(EYE)), ..BARE }
}
/// It is no faster for it.
pub fn flames_down_the_side(d: &mut Dice) -> Look {
    let under = *d.pick(&[HEAP_GLOSS_BLACK.toned(1.25, 1.2), HEAP_GLOSS_BLACK.toned(1.25, 1.2), HEAP_FAIR_BLUE.toned(0.7, 1.0), HEAP_CHERRY_VINYL.toned(0.8, 1.0)]);
    let fire = Skin::new(licks, HEAP_FLAME_YELLOW, HEAP_FLAME_ORANGE).at(d.range(0.4, 0.55)).size(d.range(20.0, 32.0)).over(METAL | DARK | WOOD);
    Look { metal: under, dark: HEAP_WIPED_BLACK.toned(0.66, 0.8), trim: HEAP_BUMPER, wood: CHAIR_LEG.toned(1.3, 1.2), wrap: LEATHER.toned(0.62, 0.8), blade: SILVER, accent: HEAP_FLAME_ORANGE, glow: LAMP, skin: [fire, Skin::none()], ..BARE }
}
/// Coffee, pie, and a jukebox with two songs.
pub fn all_night_diner(d: &mut Dice) -> Look {
    let floor = Skin::new(counter, HEAP_SIGN_WHITE, HEAP_GLOSS_BLACK).over(METAL);
    let wall = HEAP_DINER_TURQUOISE.turned(d.range(-12.0, 10.0));
    Look { metal: wall, dark: HEAP_GLOSS_BLACK, trim: HEAP_BUMPER, wood: HEAP_CHERRY_VINYL.toned(0.85, 1.0), wrap: HEAP_CHERRY_VINYL.weave(Weave::Hide), blade: SILVER, accent: HEAP_CHERRY_VINYL.toned(1.1, 1.1), glow: LAMP, skin: [floor, Skin::none()], ..BARE }
}
/// Every one a winner.
pub fn roll_up_roll_up(d: &mut Dice) -> Look {
    // (what the wagon is, what its wheels are, and what is lined out on it)
    let (a, b, c) = *d.pick(&[(HEAP_FAIR_CRIMSON, HEAP_FAIR_BLUE, HEAP_FAIR_CREAM), (HEAP_FAIR_CREAM, HEAP_FAIR_CRIMSON, HEAP_FAIR_BLUE), (HEAP_FAIR_BLUE, HEAP_FAIR_CRIMSON, HEAP_FAIR_CREAM)]);
    let edge = Skin::new(skin::frieze, c, HEAP_GILT.toned(1.1, 1.0)).rows(SCALLOP).over(METAL);
    Look { metal: a, dark: b.toned(0.85, 1.0), trim: HEAP_GILT.toned(1.06, 1.1), wood: c.toned(0.92, 1.0), wrap: b.toned(0.7, 0.9).weave(Weave::Wrap), blade: SILVER, accent: c, glow: LAMP, skin: [edge, Skin::none()], ..BARE }
}
