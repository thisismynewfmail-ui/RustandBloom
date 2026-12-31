//! Blocks. A state is 10 bits of material and 6 bits of detail.
//!
//! Any building material can take any building shape (slab, stair, wall, beam...), so
//! there is no separate "oak stair" block: there is oak, and there are stairs.

use super::tex;
use crate::color::Rgb;
use std::sync::OnceLock;

pub type State = u16;
pub type Id = u16;

#[inline]
pub const fn st(id: Id, meta: u16) -> State {
    id | (meta << 10)
}
#[inline]
pub const fn id(s: State) -> Id {
    s & 0x3FF
}
#[inline]
pub const fn meta(s: State) -> u16 {
    s >> 10
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Air,
    /// Building material; detail bits are a `shape`.
    Mat,
    /// Same, but see-through.
    Glass,
    Leaves,
    /// Crossed billboards.
    Plant,
    /// Four planes, for rows of crops.
    Crop,
    Liquid,
    /// facing 0-3 | open 4 | upper 8 | locked 16
    Door,
    Ladder,
    Torch,
    Lantern,
    Rail,
    /// 1-8 eighths of a block
    Layer,
    /// Flat on the ground: lily pads, papers.
    Flat,
    Vine,
    Chain,
    /// A modelled workstation; facing 0-3 | variant << 2
    Model,
}

pub mod f {
    pub const OPAQUE: u32 = 1;
    pub const GRASS: u32 = 2;
    pub const FOLIAGE: u32 = 4;
    pub const WATER: u32 = 8;
    pub const GLOW: u32 = 16;
    pub const SOIL: u32 = 32;
    pub const ROCK: u32 = 64;
    pub const WOOD: u32 = 128;
    pub const METAL: u32 = 256;
    pub const SAND: u32 = 512;
    pub const BIO: u32 = 1024;
    pub const CUT: u32 = 2048;
    pub const NATURAL: u32 = 4096;
    pub const SOFT: u32 = 8192;
    /// Hides whoever stands in it.
    pub const COVER: u32 = 16384;
    pub const ROOF: u32 = 32768;
    pub const FLOOR: u32 = 65536;
    pub const FINE: u32 = 131072;
}

pub struct Block {
    pub name: &'static str,
    pub kind: Kind,
    /// top, side, bottom
    pub tex: [&'static str; 3],
    pub light: (u8, u8, u8),
    /// seconds to break by hand
    pub hard: f32,
    pub flags: u32,
    /// how much people like looking at it, -1..1
    pub beauty: f32,
    pub cost: f32,
}

/// Shapes a material can be cut to.
pub mod shape {
    pub const CUBE: u16 = 0;
    pub const SLAB: u16 = 1;
    pub const SLAB_TOP: u16 = 2;
    /// + facing; the high side is toward the facing
    pub const STAIR: u16 = 3;
    pub const STAIR_TOP: u16 = 7;
    /// + side; half a block against that side
    pub const PANEL: u16 = 11;
    pub const WALL: u16 = 15;
    pub const FENCE: u16 = 16;
    pub const BEAM_X: u16 = 17;
    pub const BEAM_Z: u16 = 18;
    pub const POST: u16 = 19;
    pub const PANE: u16 = 20;
    pub const CARPET: u16 = 21;
    /// + side; an eighth of a block against that side
    pub const PLATE: u16 = 22;
    pub const CEIL: u16 = 26;
    pub const THIN: u16 = 27;
    /// + corner; thin leaves on two adjoining sides: N+E, E+S, S+W, W+N
    pub const PLATE_L: u16 = 28;
}

pub const N: usize = 0;
pub const E: usize = 1;
pub const S: usize = 2;
pub const W: usize = 3;
pub const DIR: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

macro_rules! blocks {
    ($($id:ident $name:literal $kind:ident [$t:literal $s:literal $b:literal] $l:tt $h:literal $fl:expr, $be:literal $co:literal;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(u16)]
        enum Ix { $($id),*, COUNT }
        $(pub const $id: Id = Ix::$id as u16;)*
        pub const COUNT: usize = Ix::COUNT as usize;
        pub static BLOCKS: [Block; COUNT] = [$(Block {
            name: $name, kind: Kind::$kind, tex: [$t, $s, $b], light: $l, hard: $h, flags: { #[allow(unused_imports)] use f::*; $fl }, beauty: $be, cost: $co,
        }),*];
    };
}
const D: (u8, u8, u8) = (0, 0, 0);

blocks! {
    AIR "air" Air ["stone" "stone" "stone"] D 0.0 0, 0.0 0.0;
    // ---- earth
    GRASS "grass" Mat ["grass_top" "grass_side" "dirt"] D 0.8 OPAQUE|GRASS|SOIL|NATURAL, 0.1 0.1;
    DIRT "dirt" Mat ["dirt" "dirt" "dirt"] D 0.7 OPAQUE|SOIL|NATURAL, -0.2 0.1;
    COARSE_DIRT "coarse dirt" Mat ["coarse_dirt" "coarse_dirt" "coarse_dirt"] D 0.8 OPAQUE|SOIL|NATURAL, -0.2 0.1;
    MUD "mud" Mat ["mud" "mud" "mud"] D 0.6 OPAQUE|SOIL|NATURAL, -0.4 0.1;
    FARMLAND "tilled soil" Mat ["farmland" "dirt" "dirt"] D 0.7 OPAQUE|SOIL, 0.0 0.2;
    PATH "trodden path" Mat ["path_top" "dirt" "dirt"] D 0.8 OPAQUE|SOIL|FLOOR, 0.0 0.2;
    SAND "sand" Mat ["sand" "sand" "sand"] D 0.6 OPAQUE|SAND|NATURAL, 0.0 0.2;
    RED_SAND "red sand" Mat ["red_sand" "red_sand" "red_sand"] D 0.6 OPAQUE|SAND|NATURAL, 0.0 0.2;
    GRAVEL "gravel" Mat ["gravel" "gravel" "gravel"] D 0.8 OPAQUE|SAND|NATURAL|FLOOR, -0.1 0.2;
    CLAY "clay" Mat ["clay" "clay" "clay"] D 0.8 OPAQUE|SOIL|NATURAL, 0.0 0.5;
    MOSS "moss" Mat ["moss" "moss" "moss"] D 0.4 OPAQUE|SOIL|NATURAL|SOFT, 0.2 0.3;
    SNOW "snow" Mat ["snow" "snow" "snow"] D 0.4 OPAQUE|NATURAL|SOFT, 0.2 0.1;
    SNOW_LAYER "snowfall" Layer ["snow" "snow" "snow"] D 0.1 NATURAL|SOFT, 0.1 0.0;
    ICE "ice" Glass ["ice" "ice" "ice"] D 0.8 NATURAL, 0.2 0.3;
    PACKED_ICE "packed ice" Mat ["packed_ice" "packed_ice" "packed_ice"] D 1.0 OPAQUE|NATURAL, 0.2 0.3;
    WATER "water" Liquid ["water" "water" "water"] D 0.0 WATER|NATURAL, 0.3 0.0;
    ICHOR "ichor" Liquid ["ichor" "ichor" "ichor"] (3, 0, 0) 0.0 BIO, -0.9 0.0;
    LAVA "lava" Liquid ["lava" "lava" "lava"] (15, 7, 2) 0.0 GLOW|NATURAL, -0.3 0.0;
    // ---- rock
    STONE "stone" Mat ["stone" "stone" "stone"] D 4.0 OPAQUE|ROCK|NATURAL, 0.0 1.0;
    DEEPSTONE "deepstone" Mat ["deepstone" "deepstone" "deepstone"] D 6.0 OPAQUE|ROCK|NATURAL, 0.0 1.2;
    GRANITE "granite" Mat ["granite" "granite" "granite"] D 5.0 OPAQUE|ROCK|NATURAL, 0.1 1.4;
    BASALT "basalt" Mat ["basalt" "basalt" "basalt"] D 5.0 OPAQUE|ROCK|NATURAL, 0.0 1.2;
    LIMESTONE "limestone" Mat ["limestone" "limestone" "limestone"] D 3.5 OPAQUE|ROCK|NATURAL, 0.2 1.2;
    SANDSTONE "sandstone" Mat ["sandstone" "sandstone" "sandstone"] D 3.0 OPAQUE|ROCK|NATURAL, 0.2 1.0;
    RED_SANDSTONE "red sandstone" Mat ["red_sandstone" "red_sandstone" "red_sandstone"] D 3.0 OPAQUE|ROCK|NATURAL, 0.2 1.0;
    MARBLE "marble" Mat ["marble" "marble" "marble"] D 4.0 OPAQUE|ROCK|NATURAL|FINE, 0.7 6.0;
    BLACK_MARBLE "black marble" Mat ["black_marble" "black_marble" "black_marble"] D 4.0 OPAQUE|ROCK|FINE, 0.7 7.0;
    CHALK "chalk" Mat ["chalk" "chalk" "chalk"] D 2.5 OPAQUE|ROCK|NATURAL, 0.1 0.8;
    COBBLE "cobblestone" Mat ["cobble" "cobble" "cobble"] D 4.0 OPAQUE|ROCK, 0.0 1.0;
    MOSSY_COBBLE "mossy cobblestone" Mat ["mossy_cobble" "mossy_cobble" "mossy_cobble"] D 4.0 OPAQUE|ROCK, 0.1 1.0;
    DEEP_COBBLE "deepstone cobble" Mat ["deep_cobble" "deep_cobble" "deep_cobble"] D 5.0 OPAQUE|ROCK, 0.0 1.2;
    FIELD_STONE "field stone" Mat ["field_stone" "field_stone" "field_stone"] D 4.0 OPAQUE|ROCK, 0.2 1.0;
    ORE_COAL "coal seam" Mat ["ore_coal" "ore_coal" "ore_coal"] D 5.0 OPAQUE|ROCK|NATURAL, 0.0 2.0;
    ORE_COPPER "copper ore" Mat ["ore_copper" "ore_copper" "ore_copper"] D 5.0 OPAQUE|ROCK|NATURAL, 0.1 3.0;
    ORE_IRON "iron ore" Mat ["ore_iron" "ore_iron" "ore_iron"] D 6.0 OPAQUE|ROCK|NATURAL, 0.1 4.0;
    ORE_SILVER "silver ore" Mat ["ore_silver" "ore_silver" "ore_silver"] D 6.0 OPAQUE|ROCK|NATURAL, 0.3 9.0;
    ORE_GOLD "gold ore" Mat ["ore_gold" "ore_gold" "ore_gold"] D 6.0 OPAQUE|ROCK|NATURAL, 0.4 16.0;
    ORE_RUBY "ruby vein" Mat ["ore_ruby" "ore_ruby" "ore_ruby"] D 7.0 OPAQUE|ROCK|NATURAL, 0.6 24.0;
    ORE_SAPPHIRE "sapphire vein" Mat ["ore_sapphire" "ore_sapphire" "ore_sapphire"] D 7.0 OPAQUE|ROCK|NATURAL, 0.6 24.0;
    ORE_SALT "rock salt" Mat ["ore_salt" "ore_salt" "ore_salt"] D 4.0 OPAQUE|ROCK|NATURAL, 0.1 2.0;
    ORE_SULFUR "sulfur" Mat ["ore_sulfur" "ore_sulfur" "ore_sulfur"] D 4.0 OPAQUE|ROCK|NATURAL, 0.0 2.5;
    ORE_MARROW "marrow vein" Mat ["ore_marrow" "ore_marrow" "ore_marrow"] (2, 0, 0) 7.0 OPAQUE|ROCK|NATURAL|BIO, -0.6 18.0;
    CRYSTAL "resonant crystal" Mat ["crystal" "crystal" "crystal"] (6, 3, 9) 5.0 OPAQUE|ROCK|NATURAL|GLOW|FINE, 0.8 20.0;
    // ---- masonry
    STONE_BRICK "stone brick" Mat ["stone_brick" "stone_brick" "stone_brick"] D 5.0 OPAQUE|ROCK, 0.2 2.0;
    MOSSY_BRICK "mossy brick" Mat ["mossy_brick" "mossy_brick" "mossy_brick"] D 5.0 OPAQUE|ROCK, 0.1 2.0;
    CRACKED_BRICK "cracked brick" Mat ["cracked_brick" "cracked_brick" "cracked_brick"] D 4.0 OPAQUE|ROCK, -0.2 1.0;
    GOTHIC_BRICK "gothic stone" Mat ["gothic_brick" "gothic_brick" "gothic_brick"] D 6.0 OPAQUE|ROCK, 0.3 2.6;
    GOTHIC_TRIM "gothic tracery" Mat ["gothic_trim" "gothic_trim" "gothic_trim"] D 6.0 OPAQUE|ROCK|FINE, 0.5 3.4;
    MARBLE_BRICK "marble brick" Mat ["marble_brick" "marble_brick" "marble_brick"] D 5.0 OPAQUE|ROCK|FINE, 0.7 7.0;
    LIMESTONE_BRICK "limestone brick" Mat ["limestone_brick" "limestone_brick" "limestone_brick"] D 4.5 OPAQUE|ROCK, 0.4 2.4;
    SANDSTONE_BRICK "sandstone brick" Mat ["sandstone_brick" "sandstone_brick" "sandstone_brick"] D 4.0 OPAQUE|ROCK, 0.3 2.0;
    SANDSTONE_GLYPH "glyph stone" Mat ["sandstone_brick" "sandstone_glyph" "sandstone_brick"] D 4.0 OPAQUE|ROCK|FINE, 0.6 5.0;
    BONE_BRICK "bone brick" Mat ["bone_brick" "bone_brick" "bone_brick"] D 4.0 OPAQUE|ROCK|BIO, -0.1 3.0;
    RED_BRICK "red brick" Mat ["red_brick" "red_brick" "red_brick"] D 4.5 OPAQUE|ROCK, 0.2 2.2;
    DARK_BRICK "dark brick" Mat ["dark_brick" "dark_brick" "dark_brick"] D 4.5 OPAQUE|ROCK, 0.1 2.0;
    BROWN_BRICK "brown brick" Mat ["brown_brick" "brown_brick" "brown_brick"] D 4.5 OPAQUE|ROCK, 0.1 2.0;
    WHITE_BRICK "white brick" Mat ["white_brick" "white_brick" "white_brick"] D 4.5 OPAQUE|ROCK, 0.3 2.6;
    YELLOW_BRICK "yellow brick" Mat ["yellow_brick" "yellow_brick" "yellow_brick"] D 4.5 OPAQUE|ROCK, 0.3 2.4;
    BLUE_BRICK "glazed blue brick" Mat ["blue_brick" "blue_brick" "blue_brick"] D 4.5 OPAQUE|ROCK, 0.3 3.0;
    BLACK_BRICK "black brick" Mat ["black_brick" "black_brick" "black_brick"] D 4.5 OPAQUE|ROCK, 0.1 2.4;
    STONE_TRIM "moulded stone" Mat ["plaster_white" "stone_trim" "plaster_white"] D 4.0 OPAQUE|ROCK|FINE, 0.5 3.4;
    COLUMN "fluted stone" Mat ["plaster_white" "column" "plaster_white"] D 4.0 OPAQUE|ROCK|FINE, 0.6 4.0;
    // ---- plaster and frame
    PLASTER_WHITE "white plaster" Mat ["plaster_white" "plaster_white" "plaster_white"] D 2.0 OPAQUE, 0.2 1.0;
    PLASTER_CREAM "cream plaster" Mat ["plaster_cream" "plaster_cream" "plaster_cream"] D 2.0 OPAQUE, 0.2 1.0;
    PLASTER_YELLOW "ochre plaster" Mat ["plaster_yellow" "plaster_yellow" "plaster_yellow"] D 2.0 OPAQUE, 0.3 1.2;
    PLASTER_RED "oxblood plaster" Mat ["plaster_red" "plaster_red" "plaster_red"] D 2.0 OPAQUE, 0.2 1.2;
    PLASTER_PINK "rose plaster" Mat ["plaster_pink" "plaster_pink" "plaster_pink"] D 2.0 OPAQUE, 0.3 1.2;
    PLASTER_GREEN "sage plaster" Mat ["plaster_green" "plaster_green" "plaster_green"] D 2.0 OPAQUE, 0.2 1.2;
    PLASTER_BLUE "sky plaster" Mat ["plaster_blue" "plaster_blue" "plaster_blue"] D 2.0 OPAQUE, 0.3 1.2;
    PLASTER_TEAL "sea plaster" Mat ["plaster_teal" "plaster_teal" "plaster_teal"] D 2.0 OPAQUE, 0.2 1.2;
    WAINSCOT "wainscot" Mat ["plaster_white" "wainscot" "panel_dark"] D 2.4 OPAQUE|WOOD|FINE, 0.5 2.8;
    FRAME "timber frame" Mat ["oak_planks" "frame_plain" "oak_planks"] D 2.4 OPAQUE|WOOD, 0.4 1.6;
    FRAME_CROSS "braced frame" Mat ["oak_planks" "frame_cross" "oak_planks"] D 2.4 OPAQUE|WOOD, 0.5 1.8;
    FRAME_DIAG "strutted frame" Mat ["oak_planks" "frame_diag" "oak_planks"] D 2.4 OPAQUE|WOOD, 0.4 1.8;
    SHOJI "paper screen" Glass ["shoji" "shoji" "shoji"] (5, 4, 3) 0.8 WOOD|FINE, 0.5 2.0;
    RED_LACQUER "red lacquer" Mat ["red_lacquer" "red_lacquer" "red_lacquer"] D 2.6 OPAQUE|WOOD|FINE, 0.5 3.0;
    // ---- city
    CONCRETE "concrete" Mat ["concrete" "concrete" "concrete"] D 5.0 OPAQUE|ROCK, -0.1 1.6;
    CONCRETE_DARK "dark concrete" Mat ["concrete_dark" "concrete_dark" "concrete_dark"] D 5.0 OPAQUE|ROCK, -0.1 1.6;
    CONCRETE_WHITE "white concrete" Mat ["concrete_white" "concrete_white" "concrete_white"] D 5.0 OPAQUE|ROCK, 0.2 1.8;
    CONCRETE_PANEL "precast panel" Mat ["concrete" "concrete_panel" "concrete"] D 5.0 OPAQUE|ROCK, 0.0 1.8;
    CLAD_WHITE "white cladding" Mat ["cladding_white" "cladding_white" "cladding_white"] D 3.0 OPAQUE|METAL, 0.3 3.0;
    CLAD_BLUE "blue tile cladding" Mat ["cladding_blue" "cladding_blue" "cladding_blue"] D 3.0 OPAQUE, 0.3 3.0;
    CLAD_BLACK "black cladding" Mat ["cladding_black" "cladding_black" "cladding_black"] D 3.0 OPAQUE|METAL, 0.3 3.4;
    CLAD_RED "red cladding" Mat ["cladding_red" "cladding_red" "cladding_red"] D 3.0 OPAQUE|METAL, 0.3 3.0;
    ASPHALT "asphalt" Mat ["asphalt" "asphalt" "asphalt"] D 4.0 OPAQUE|ROCK|FLOOR, -0.2 1.0;
    ASPHALT_LINE "lane marking" Mat ["asphalt_line" "asphalt" "asphalt"] D 4.0 OPAQUE|ROCK|FLOOR, -0.1 1.1;
    CROSSWALK "crosswalk" Mat ["crosswalk" "asphalt" "asphalt"] D 4.0 OPAQUE|ROCK|FLOOR, 0.0 1.1;
    PAVER "pavers" Mat ["paver" "concrete" "concrete"] D 4.0 OPAQUE|ROCK|FLOOR, 0.1 1.4;
    PAVER_DARK "dark pavers" Mat ["paver_dark" "concrete_dark" "concrete_dark"] D 4.0 OPAQUE|ROCK|FLOOR, 0.1 1.4;
    PAVER_WARM "brick paving" Mat ["paver_warm" "paver_warm" "paver_warm"] D 4.0 OPAQUE|ROCK|FLOOR, 0.3 1.8;
    TACTILE "tactile paving" Mat ["tactile" "concrete" "concrete"] D 4.0 OPAQUE|ROCK|FLOOR, 0.0 1.4;
    CURB "kerbstone" Mat ["curb" "curb" "curb"] D 4.0 OPAQUE|ROCK|FLOOR, 0.0 1.2;
    PLAZA "plaza stone" Mat ["plaza" "limestone" "limestone"] D 4.0 OPAQUE|ROCK|FLOOR|FINE, 0.5 3.0;
    // ---- floors
    TILE_CHECK "chequered tile" Mat ["tile_check" "tile_check" "plaster_white"] D 3.0 OPAQUE|FLOOR|FINE, 0.4 2.4;
    TILE_WHITE "white tile" Mat ["tile_white" "tile_white" "plaster_white"] D 3.0 OPAQUE|FLOOR, 0.2 2.0;
    TILE_TEAL "teal tile" Mat ["tile_teal" "tile_teal" "plaster_white"] D 3.0 OPAQUE|FLOOR, 0.3 2.2;
    TILE_MOSAIC "mosaic" Mat ["tile_mosaic" "tile_mosaic" "plaster_white"] D 3.0 OPAQUE|FLOOR|FINE, 0.6 4.0;
    TERRAZZO "terrazzo" Mat ["terrazzo" "terrazzo" "plaster_white"] D 3.6 OPAQUE|FLOOR, 0.3 2.8;
    PARQUET "parquet" Mat ["parquet" "parquet" "plaster_white"] D 2.2 OPAQUE|WOOD|FLOOR|FINE, 0.5 3.0;
    TATAMI "tatami" Mat ["tatami" "tatami" "dark_planks"] D 1.2 OPAQUE|FLOOR|SOFT|FINE, 0.5 2.4;
    CARPET_RED "red carpet" Mat ["carpet_red" "carpet_red" "plaster_white"] D 0.8 OPAQUE|FLOOR|SOFT|FINE, 0.6 3.4;
    CARPET_BLUE "blue carpet" Mat ["carpet_blue" "carpet_blue" "plaster_white"] D 0.8 OPAQUE|FLOOR|SOFT|FINE, 0.6 3.4;
    CARPET_BROWN "brown carpet" Mat ["carpet_brown" "carpet_brown" "plaster_white"] D 0.8 OPAQUE|FLOOR|SOFT, 0.3 2.0;
    CARPET_OFFICE "office carpet" Mat ["carpet_office" "carpet_office" "concrete_panel"] D 0.8 OPAQUE|FLOOR|SOFT, 0.0 1.4;
    // ---- wood
    OAK "oak planks" Mat ["oak_planks" "oak_planks" "oak_planks"] D 2.0 OPAQUE|WOOD|FLOOR, 0.2 1.0;
    BIRCH "birch planks" Mat ["birch_planks" "birch_planks" "birch_planks"] D 2.0 OPAQUE|WOOD|FLOOR, 0.3 1.0;
    SPRUCE "spruce planks" Mat ["spruce_planks" "spruce_planks" "spruce_planks"] D 2.0 OPAQUE|WOOD|FLOOR, 0.2 1.0;
    DARK_OAK "dark oak planks" Mat ["dark_planks" "dark_planks" "dark_planks"] D 2.2 OPAQUE|WOOD|FLOOR, 0.3 1.4;
    CHERRY "cherry planks" Mat ["cherry_planks" "cherry_planks" "cherry_planks"] D 2.0 OPAQUE|WOOD|FLOOR, 0.4 1.6;
    TEAK "teak planks" Mat ["teak_planks" "teak_planks" "teak_planks"] D 2.4 OPAQUE|WOOD|FLOOR|FINE, 0.4 2.2;
    GREY_WOOD "weathered planks" Mat ["grey_planks" "grey_planks" "grey_planks"] D 1.6 OPAQUE|WOOD|FLOOR, -0.2 0.5;
    OAK_LOG "oak log" Mat ["log_top" "oak_log" "log_top"] D 2.6 OPAQUE|WOOD|NATURAL, 0.1 0.8;
    BIRCH_LOG "birch log" Mat ["log_top" "birch_log" "log_top"] D 2.6 OPAQUE|WOOD|NATURAL, 0.2 0.8;
    SPRUCE_LOG "spruce log" Mat ["dark_top" "spruce_log" "dark_top"] D 2.6 OPAQUE|WOOD|NATURAL, 0.1 0.8;
    DARK_LOG "dark oak log" Mat ["dark_top" "dark_log" "dark_top"] D 2.8 OPAQUE|WOOD|NATURAL, 0.2 1.0;
    CHERRY_LOG "cherry log" Mat ["dark_top" "cherry_log" "dark_top"] D 2.6 OPAQUE|WOOD|NATURAL, 0.2 1.0;
    PALM_LOG "palm log" Mat ["log_top" "palm_log" "log_top"] D 2.4 OPAQUE|WOOD|NATURAL, 0.1 0.8;
    DEAD_LOG "dead log" Mat ["log_top" "dead_log" "log_top"] D 2.0 OPAQUE|WOOD|NATURAL, -0.2 0.4;
    BEAM "dressed beam" Mat ["dark_top" "beam" "dark_top"] D 2.6 OPAQUE|WOOD, 0.3 1.2;
    PANEL_OAK "oak panelling" Mat ["oak_planks" "panel_oak" "oak_planks"] D 2.2 OPAQUE|WOOD|FINE, 0.4 2.0;
    PANEL_DARK "dark panelling" Mat ["dark_planks" "panel_dark" "dark_planks"] D 2.2 OPAQUE|WOOD|FINE, 0.5 2.6;
    PANEL_WHITE "painted panelling" Mat ["plaster_white" "panel_white" "plaster_white"] D 2.2 OPAQUE|WOOD|FINE, 0.4 2.2;
    // ---- roofs
    ROOF_RED "red roof tile" Mat ["roof_red" "roof_red" "roof_red"] D 2.6 OPAQUE|ROOF, 0.4 1.8;
    ROOF_RUST "burnt roof tile" Mat ["roof_rust" "roof_rust" "roof_rust"] D 2.6 OPAQUE|ROOF, 0.2 1.6;
    ROOF_BROWN "wood-brown shingle" Mat ["roof_brown" "roof_brown" "roof_brown"] D 2.2 OPAQUE|ROOF|WOOD, 0.2 1.2;
    ROOF_SLATE "slate" Mat ["roof_slate" "roof_slate" "roof_slate"] D 3.0 OPAQUE|ROOF|ROCK, 0.3 2.2;
    ROOF_BLUE "blue roof tile" Mat ["roof_blue" "roof_blue" "roof_blue"] D 2.6 OPAQUE|ROOF, 0.4 2.2;
    ROOF_BLACK "black roof tile" Mat ["roof_black" "roof_black" "roof_black"] D 2.6 OPAQUE|ROOF, 0.4 2.4;
    ROOF_COPPER "copper roofing" Mat ["roof_copper" "roof_copper" "roof_copper"] D 3.0 OPAQUE|ROOF|METAL|FINE, 0.6 5.0;
    ROOF_GOLD "gilt tile" Mat ["roof_gold" "roof_gold" "roof_gold"] D 3.0 OPAQUE|ROOF|METAL|FINE, 0.9 22.0;
    ROOF_WOOD "wooden shakes" Mat ["roof_wood" "roof_wood" "roof_wood"] D 2.0 OPAQUE|ROOF|WOOD, 0.1 0.9;
    THATCH "thatch" Mat ["thatch" "thatch" "thatch"] D 1.0 OPAQUE|ROOF|SOFT, 0.1 0.4;
    HAY "hay bale" Mat ["hay" "hay" "hay"] D 0.8 OPAQUE|SOFT, 0.0 0.6;
    CORRUGATED "corrugated sheet" Mat ["corrugated" "corrugated" "corrugated"] D 2.0 OPAQUE|ROOF|METAL, -0.3 0.8;
    CORRUGATED_RUST "rusted sheet" Mat ["corrugated_rust" "corrugated_rust" "corrugated_rust"] D 1.6 OPAQUE|ROOF|METAL, -0.6 0.3;
    // ---- metal
    IRON "iron plate" Mat ["iron" "iron" "iron"] D 7.0 OPAQUE|METAL, 0.0 6.0;
    STEEL "steel plate" Mat ["steel" "steel" "steel"] D 8.0 OPAQUE|METAL, 0.0 7.0;
    STEEL_DARK "blackened steel" Mat ["steel_dark" "steel_dark" "steel_dark"] D 8.0 OPAQUE|METAL, 0.1 7.0;
    RUST_PLATE "rusting plate" Mat ["rust_plate" "rust_plate" "rust_plate"] D 5.0 OPAQUE|METAL, -0.5 2.0;
    RUST_HEAVY "rotten iron" Mat ["rust_heavy" "rust_heavy" "rust_heavy"] D 4.0 OPAQUE|METAL, -0.7 1.0;
    COPPER "copper plate" Mat ["copper" "copper" "copper"] D 6.0 OPAQUE|METAL, 0.4 5.0;
    VERDIGRIS "aged copper" Mat ["verdigris" "verdigris" "verdigris"] D 6.0 OPAQUE|METAL, 0.4 5.0;
    BRASS "brass plate" Mat ["brass" "brass" "brass"] D 6.0 OPAQUE|METAL|FINE, 0.5 7.0;
    GOLD "gold" Mat ["gold" "gold" "gold"] D 5.0 OPAQUE|METAL|FINE, 1.0 80.0;
    GRATE "steel grate" Glass ["grate" "grate" "grate"] D 5.0 METAL|CUT, -0.2 3.0;
    BARS "iron bars" Glass ["steel_dark" "bars" "steel_dark"] D 6.0 METAL|CUT, -0.3 3.0;
    VENT "vent" Mat ["vent" "vent" "vent"] D 4.0 OPAQUE|METAL, -0.3 2.4;
    PIPES "pipework" Mat ["steel_dark" "pipes" "steel_dark"] D 5.0 OPAQUE|METAL, -0.3 3.0;
    CIRCUIT "light circuit" Mat ["circuit" "circuit" "circuit"] (1, 5, 5) 4.0 OPAQUE|METAL|GLOW, 0.4 6.0;
    HAZARD "hazard plate" Mat ["hazard" "hazard" "hazard"] D 5.0 OPAQUE|METAL, -0.2 2.4;
    // ---- glass and light
    GLASS "glass" Glass ["glass" "glass" "glass"] D 0.6 0, 0.4 1.6;
    WINDOW "paned window" Glass ["glass_pane" "glass_pane" "glass_pane"] D 0.6 0, 0.5 2.0;
    GLASS_DARK "tinted glass" Glass ["glass_dark" "glass_dark" "glass_dark"] D 0.8 0, 0.4 2.4;
    CURTAIN_WALL "curtain wall" Glass ["glass_curtain" "glass_curtain" "glass_curtain"] D 1.0 METAL, 0.5 3.0;
    LATTICE "leaded glass" Glass ["glass_lattice" "glass_lattice" "glass_lattice"] D 0.7 FINE, 0.5 2.4;
    STAINED "stained glass" Glass ["glass_stained" "glass_stained" "glass_stained"] D 0.7 FINE, 0.9 8.0;
    LAMP "white lamp" Mat ["lamp_white" "lamp_white" "lamp_white"] (15, 14, 12) 0.8 GLOW, 0.4 3.0;
    LAMP_WARM "amber lamp" Mat ["lamp_warm" "lamp_warm" "lamp_warm"] (15, 11, 6) 0.8 GLOW, 0.5 3.0;
    LAMP_TUBE "strip light" Mat ["lamp_tube" "lamp_tube" "lamp_tube"] (13, 14, 15) 0.8 GLOW, 0.0 2.4;
    LAMP_STREET "street lamp" Mat ["steel_dark" "lamp_street" "lamp_street"] (15, 14, 11) 0.8 GLOW, 0.3 4.0;
    EMBER "embers" Mat ["ember" "ember" "ember"] (14, 7, 2) 1.0 OPAQUE|GLOW, 0.1 0.5;
    FIRE "fire" Plant ["fire" "fire" "fire"] (15, 9, 3) 0.0 GLOW, 0.1 0.0;
    SCREEN "display wall" Mat ["steel_dark" "screen" "steel_dark"] (2, 8, 7) 2.0 OPAQUE|GLOW, 0.3 12.0;
    NEON_PINK "pink neon sign" Mat ["clad" "neon_pink" "clad"] (15, 3, 8) 1.0 OPAQUE|GLOW, 0.5 7.0;
    NEON_CYAN "cyan neon sign" Mat ["clad" "neon_cyan" "clad"] (2, 13, 13) 1.0 OPAQUE|GLOW, 0.5 7.0;
    NEON_YELLOW "yellow neon sign" Mat ["clad" "neon_yellow" "clad"] (15, 12, 3) 1.0 OPAQUE|GLOW, 0.5 7.0;
    NEON_RED "red neon sign" Mat ["clad" "neon_red" "clad"] (15, 3, 2) 1.0 OPAQUE|GLOW, 0.4 7.0;
    NEON_BAR_PINK "pink light bar" Mat ["clad" "neon_bar_pink" "clad"] (13, 3, 8) 1.0 OPAQUE|GLOW, 0.4 5.0;
    NEON_BAR_CYAN "cyan light bar" Mat ["clad" "neon_bar_cyan" "clad"] (2, 12, 12) 1.0 OPAQUE|GLOW, 0.4 5.0;
    NEON_BAR_VIOLET "violet light bar" Mat ["clad" "neon_bar_violet" "clad"] (8, 4, 15) 1.0 OPAQUE|GLOW, 0.4 5.0;
    NEON_FRAME "framed neon" Mat ["clad" "neon_frame" "clad"] (9, 13, 4) 1.0 OPAQUE|GLOW, 0.4 6.0;
    POLICE_LAMP "watch lamp" Mat ["steel_dark" "police_blue" "steel_dark"] (3, 7, 15) 1.0 GLOW, 0.2 5.0;
    TORCH "torch" Torch ["fire" "oak_log" "oak_log"] (14, 10, 5) 0.1 GLOW, 0.2 0.3;
    LANTERN "lantern" Lantern ["steel_dark" "lamp_warm" "steel_dark"] (15, 11, 6) 0.4 GLOW, 0.5 2.4;
    PAPER_LANTERN "paper lantern" Lantern ["dark_planks" "shoji" "dark_planks"] (15, 9, 5) 0.3 GLOW, 0.6 2.0;
    CANDLE "candle" Torch ["fire" "wax" "wax"] (10, 7, 3) 0.1 GLOW, 0.4 0.6;
    // ---- cloth and stuff
    AWNING_RED "red awning" Mat ["awning_red" "awning_red" "awning_red"] D 0.8 SOFT, 0.4 1.4;
    AWNING_GREEN "green awning" Mat ["awning_green" "awning_green" "awning_green"] D 0.8 SOFT, 0.4 1.4;
    GINGHAM "chequered cloth" Mat ["gingham" "gingham" "gingham"] D 0.8 OPAQUE|SOFT, 0.4 1.4;
    BOOKSHELF "bookshelf" Mat ["oak_planks" "books" "oak_planks"] D 1.8 OPAQUE|WOOD|FINE, 0.6 6.0;
    CRATE "crate" Mat ["crate" "crate" "crate"] D 1.4 OPAQUE|WOOD, -0.1 1.4;
    HEDGE "hedge" Mat ["hedge" "hedge" "hedge"] D 0.6 OPAQUE|FOLIAGE|COVER, 0.4 0.8;
    FLOWER_BOX "flower box" Mat ["flower_box" "flower_box" "crate"] D 0.6 OPAQUE, 0.7 2.0;
    LADDER "ladder" Ladder ["oak_planks" "oak_planks" "oak_planks"] D 0.6 WOOD, 0.0 0.8;
    CHAIN "chain" Chain ["chain" "chain" "chain"] D 3.0 METAL|CUT, 0.0 2.0;
    RAIL "rail" Rail ["steel" "spruce_planks" "steel"] D 1.5 METAL, 0.0 2.0;
    VINE "vine" Vine ["vine" "vine" "vine"] D 0.2 FOLIAGE|CUT|NATURAL, 0.4 0.2;
    // ---- doors
    DOOR_OAK "oak door" Door ["door_oak_up" "door_oak" "door_oak"] D 2.0 WOOD, 0.2 3.0;
    DOOR_DARK "dark door" Door ["door_dark_up" "door_dark" "door_dark"] D 2.4 WOOD, 0.3 4.0;
    DOOR_RED "red door" Door ["door_red_up" "door_red" "door_red"] D 2.2 WOOD, 0.4 4.0;
    DOOR_GREEN "green door" Door ["door_green_up" "door_green" "door_green"] D 2.2 WOOD, 0.4 4.0;
    DOOR_GLASS "glass door" Door ["glass_shop" "glass_shop" "glass_shop"] D 1.0 0, 0.4 5.0;
    DOOR_STEEL "steel door" Door ["door_iron_up" "door_iron" "door_iron"] D 9.0 METAL, -0.1 10.0;
    DOOR_SHOJI "sliding screen" Door ["shoji" "shoji" "shoji"] D 0.8 WOOD, 0.6 4.0;
    DOOR_BARS "cell door" Door ["bars" "bars" "bars"] D 9.0 METAL|CUT, -0.4 9.0;
    DOOR_BIO "sphincter door" Door ["bio_membrane" "bio_membrane" "bio_membrane"] D 6.0 BIO, -0.8 9.0;
    // ---- leaves
    LEAVES_OAK "oak leaves" Leaves ["leaves_oak" "leaves_oak" "leaves_oak"] D 0.2 FOLIAGE|CUT|NATURAL|COVER, 0.3 0.1;
    LEAVES_BIRCH "birch leaves" Leaves ["leaves_birch" "leaves_birch" "leaves_birch"] D 0.2 FOLIAGE|CUT|NATURAL|COVER, 0.3 0.1;
    LEAVES_SPRUCE "spruce needles" Leaves ["leaves_spruce" "leaves_spruce" "leaves_spruce"] D 0.2 CUT|NATURAL|COVER, 0.3 0.1;
    LEAVES_CHERRY "cherry blossom" Leaves ["leaves_cherry" "leaves_cherry" "leaves_cherry"] D 0.2 CUT|NATURAL|COVER, 0.8 0.3;
    LEAVES_MAPLE "maple leaves" Leaves ["leaves_maple" "leaves_maple" "leaves_maple"] D 0.2 CUT|NATURAL|COVER, 0.6 0.2;
    LEAVES_PALM "palm fronds" Leaves ["leaves_palm" "leaves_palm" "leaves_palm"] D 0.2 FOLIAGE|CUT|NATURAL|COVER, 0.3 0.1;
    // ---- plants
    SHORT_GRASS "grass tuft" Plant ["short_grass" "short_grass" "short_grass"] D 0.0 GRASS|CUT|NATURAL, 0.1 0.0;
    TALL_GRASS "tall grass" Plant ["tall_grass" "tall_grass" "tall_grass"] D 0.0 GRASS|CUT|NATURAL|COVER, 0.1 0.0;
    DRY_GRASS "dry grass" Plant ["dry_grass" "dry_grass" "dry_grass"] D 0.0 CUT|NATURAL|COVER, 0.1 0.0;
    FERN "fern" Plant ["fern" "fern" "fern"] D 0.0 FOLIAGE|CUT|NATURAL|COVER, 0.2 0.1;
    REED "reeds" Plant ["reed" "reed" "reed"] D 0.0 CUT|NATURAL|COVER, 0.2 0.2;
    DEAD_BUSH "dead bush" Plant ["dead_bush" "dead_bush" "dead_bush"] D 0.0 CUT|NATURAL, -0.1 0.1;
    LAVENDER "lavender" Plant ["lavender" "lavender" "lavender"] D 0.0 CUT|NATURAL|COVER, 0.8 0.6;
    POPPY "poppy" Plant ["poppy" "poppy" "poppy"] D 0.0 CUT|NATURAL, 0.6 0.4;
    DAISY "daisies" Plant ["daisy" "daisy" "daisy"] D 0.0 CUT|NATURAL, 0.6 0.3;
    CORNFLOWER "cornflowers" Plant ["cornflower" "cornflower" "cornflower"] D 0.0 CUT|NATURAL, 0.6 0.4;
    TULIP "tulip" Plant ["tulip" "tulip" "tulip"] D 0.0 CUT|NATURAL, 0.7 0.6;
    SUNFLOWER "sunflower" Plant ["sunflower" "sunflower" "sunflower"] D 0.0 CUT|NATURAL|COVER, 0.7 0.7;
    GOLDENROD "goldenrod" Plant ["goldenrod" "goldenrod" "goldenrod"] D 0.0 CUT|NATURAL, 0.6 0.4;
    MUSHROOM "red mushroom" Plant ["mushroom_red" "mushroom_red" "mushroom_red"] D 0.0 CUT|NATURAL, 0.2 0.8;
    GLOWCAP "glowcap" Plant ["mushroom_glow" "mushroom_glow" "mushroom_glow"] (2, 7, 7) 0.0 CUT|NATURAL|GLOW, 0.6 2.0;
    BERRY_BUSH "berry bush" Plant ["berry_bush" "berry_bush" "berry_bush"] D 0.2 CUT|NATURAL|COVER, 0.4 0.8;
    SAPLING "sapling" Plant ["sapling" "sapling" "sapling"] D 0.0 CUT|NATURAL, 0.2 0.5;
    LILY "lily pad" Flat ["lily" "lily" "lily"] D 0.0 CUT|NATURAL, 0.4 0.2;
    // detail bits are growth, 0-7
    WHEAT "wheat" Crop ["wheat_0" "wheat_1" "wheat_2"] D 0.0 CUT, 0.3 0.8;
    CARROT "carrots" Crop ["leafcrop_0" "leafcrop_1" "leafcrop_2"] D 0.0 CUT, 0.2 0.8;
    CORN "maize" Crop ["leafcrop_0" "leafcrop_1" "corn_2"] D 0.0 CUT|COVER, 0.3 0.9;
    TOMATO "tomatoes" Crop ["leafcrop_0" "leafcrop_1" "vinecrop_2"] D 0.0 CUT, 0.3 0.9;
    // ---- the Husbandry
    BIO_RIB "ribbing" Mat ["bio_rib" "bio_rib" "bio_rib"] D 7.0 OPAQUE|BIO|METAL, -0.6 4.0;
    BIO_CONDUIT "conduit" Mat ["bio_conduit" "bio_conduit" "bio_conduit"] D 7.0 OPAQUE|BIO|METAL, -0.6 4.0;
    BIO_SPINE "vertebral column" Mat ["bio_bone" "bio_spine" "bio_bone"] D 6.0 OPAQUE|BIO, -0.7 5.0;
    BIO_PLATE "carapace" Mat ["bio_plate" "bio_plate" "bio_plate"] D 9.0 OPAQUE|BIO|METAL, -0.6 5.0;
    BIO_SINEW "sinew" Mat ["bio_sinew" "bio_sinew" "bio_sinew"] D 3.0 OPAQUE|BIO|SOFT, -0.8 2.0;
    BIO_FLESH "flesh" Mat ["bio_flesh" "bio_flesh" "bio_flesh"] D 1.4 OPAQUE|BIO|SOFT, -0.9 1.0;
    BIO_VEIN "vascular flesh" Mat ["bio_vein" "bio_vein" "bio_vein"] (1, 0, 0) 1.4 OPAQUE|BIO|SOFT, -0.9 1.0;
    BIO_BONE "grown bone" Mat ["bio_bone" "bio_bone" "bio_bone"] D 5.0 OPAQUE|BIO, -0.5 3.0;
    BIO_CHOIR "the choir" Mat ["bio_flesh" "bio_choir" "bio_flesh"] D 3.0 OPAQUE|BIO|SOFT, -1.0 2.0;
    BIO_EYE "watching node" Mat ["bio_vein" "bio_eye" "bio_vein"] (9, 5, 1) 3.0 OPAQUE|BIO|GLOW, -1.0 9.0;
    BIO_SAC "amber sac" Mat ["bio_sac" "bio_sac" "bio_sac"] (13, 7, 2) 1.0 OPAQUE|BIO|GLOW|SOFT, -0.7 4.0;
    BIO_GRATE "drain grating" Glass ["bio_grate" "bio_grate" "bio_grate"] D 6.0 BIO|METAL|CUT, -0.7 3.0;
    BIO_TEETH "grinding wall" Mat ["bio_flesh" "bio_teeth" "bio_flesh"] D 5.0 OPAQUE|BIO, -1.0 4.0;
    BIO_MEMBRANE "membrane" Glass ["bio_membrane" "bio_membrane" "bio_membrane"] D 0.8 BIO|SOFT, -0.9 1.0;
    BIO_HIDE "stitched hide" Mat ["hide" "hide" "hide"] D 1.2 OPAQUE|BIO|SOFT, -1.0 1.0;
    SKULLS "ossuary wall" Mat ["bio_bone" "skull" "bio_bone"] D 4.0 OPAQUE|BIO, -0.6 3.0;
    BIO_TAG "ledger plate" Mat ["bio_plate" "bio_tag" "bio_plate"] D 5.0 OPAQUE|BIO, -0.6 3.0;
    // ---- workstations: modelled, one owner each
    ST_WORKBENCH "workbench" Model ["oak_planks" "oak_planks" "oak_planks"] D 2.0 WOOD, 0.1 8.0;
    ST_FORGE "forge" Model ["ember" "cobble" "cobble"] (13, 7, 2) 5.0 ROCK, 0.1 30.0;
    ST_ANVIL "anvil" Model ["steel_dark" "steel_dark" "steel_dark"] D 8.0 METAL, 0.0 40.0;
    ST_OVEN "baker's oven" Model ["red_brick" "red_brick" "red_brick"] (10, 6, 2) 5.0 ROCK, 0.2 28.0;
    ST_STOVE "stove" Model ["burner" "brushed" "steel"] (3, 2, 1) 5.0 METAL, 0.1 34.0;
    ST_BUTCHER "butcher's block" Model ["meat" "oak_log" "oak_log"] D 2.4 WOOD, -0.1 18.0;
    ST_COUNTER "shop counter" Model ["oak_planks" "panel_oak" "oak_planks"] D 2.4 WOOD, 0.3 16.0;
    ST_REGISTER "till" Model ["brass" "keys" "brass"] D 2.0 METAL, 0.2 45.0;
    ST_ESPRESSO "coffee bar" Model ["brushed" "panel_dark" "panel_dark"] D 2.0 METAL, 0.4 80.0;
    ST_TAP "tavern bar" Model ["oak_planks" "panel_dark" "panel_dark"] D 2.4 WOOD, 0.3 36.0;
    ST_LOOM "loom" Model ["oak_planks" "cloth_rib" "oak_planks"] D 2.0 WOOD, 0.2 26.0;
    ST_SEWING "tailor's table" Model ["cloth" "oak_planks" "oak_planks"] D 2.0 WOOD, 0.2 24.0;
    ST_WHEEL "potter's wheel" Model ["terracotta" "oak_planks" "oak_planks"] D 2.0 WOOD, 0.1 16.0;
    ST_KILN "kiln" Model ["terracotta" "terracotta" "terracotta"] (9, 5, 2) 4.0 ROCK, 0.1 26.0;
    ST_SAW "saw table" Model ["steel" "oak_planks" "oak_planks"] D 2.4 WOOD|METAL, 0.0 32.0;
    ST_TANNER "tanning rack" Model ["leather" "oak_log" "oak_log"] D 1.6 WOOD, -0.1 14.0;
    ST_BREWER "brewing copper" Model ["copper" "copper" "copper"] (3, 2, 1) 4.0 METAL, 0.2 38.0;
    ST_CHEESE "cheese press" Model ["cheese" "oak_planks" "oak_planks"] D 2.0 WOOD, 0.1 18.0;
    ST_MILL "millstone" Model ["stone" "stone" "stone"] D 5.0 ROCK, 0.1 28.0;
    ST_APOTHECARY "apothecary bench" Model ["glass" "panel_dark" "panel_dark"] D 2.0 WOOD, 0.3 34.0;
    ST_SURGERY "operating table" Model ["brushed" "steel" "steel"] D 4.0 METAL, -0.1 70.0;
    ST_DESK "clerk's desk" Model ["oak_planks" "panel_oak" "panel_oak"] D 2.0 WOOD, 0.2 20.0;
    ST_TERMINAL "terminal" Model ["screen" "plastic" "steel_dark"] (2, 6, 5) 2.0 METAL, 0.2 90.0;
    ST_LECTERN "lectern" Model ["paper" "panel_dark" "panel_dark"] D 1.6 WOOD, 0.4 14.0;
    ST_ALTAR "altar" Model ["marble" "gold" "marble"] (6, 5, 3) 4.0 ROCK, 0.8 60.0;
    ST_GUARD "duty desk" Model ["map" "panel_dark" "panel_dark"] D 2.4 WOOD, 0.1 22.0;
    ST_VAULT "vault" Model ["steel" "steel" "steel"] D 14.0 METAL, 0.2 200.0;
    ST_PRESS "printing press" Model ["paper" "steel_dark" "oak_planks"] D 3.0 WOOD|METAL, 0.2 60.0;
    ST_JEWELER "jeweller's bench" Model ["cloth" "panel_dark" "panel_dark"] D 2.0 WOOD, 0.5 48.0;
    ST_BARBER "barber's chair" Model ["leather" "brushed" "brushed"] D 2.0 METAL, 0.3 30.0;
    ST_STAGE "music stand" Model ["paper" "steel_dark" "steel_dark"] D 1.0 METAL, 0.4 12.0;
    ST_BOARD "notice board" Model ["paper" "sign" "oak_log"] D 1.6 WOOD, 0.1 8.0;
    ST_GENERATOR "generator" Model ["hazard" "steel" "steel"] (3, 3, 2) 6.0 METAL, -0.3 90.0;
    ST_LAB "laboratory bench" Model ["glass" "cladding_white" "steel"] (2, 3, 3) 3.0 METAL, 0.2 80.0;
    ST_STALL "market stall" Model ["crate" "awning_red" "oak_planks"] D 1.6 WOOD, 0.4 14.0;
    ST_BEEHIVE "beehive" Model ["wax" "birch_planks" "birch_planks"] D 1.2 WOOD, 0.3 12.0;
    ST_COOP "nest box" Model ["hay" "oak_planks" "oak_planks"] D 1.2 WOOD, 0.1 8.0;
    ST_TROUGH "trough" Model ["hay" "oak_planks" "oak_planks"] D 1.4 WOOD, 0.0 6.0;
    ST_COMPOST "compost bin" Model ["coarse_dirt" "grey_planks" "grey_planks"] D 1.2 WOOD, -0.2 5.0;
    ST_LEVER "control lever" Model ["steel" "steel_dark" "steel_dark"] D 3.0 METAL, 0.0 10.0;
    ST_CHEST "chest" Model ["oak_planks" "oak_planks" "oak_planks"] D 2.0 WOOD, 0.2 8.0;
    ST_BED "bed" Model ["cloth" "oak_planks" "oak_planks"] D 1.4 WOOD, 0.3 16.0;
    // things the Husbandry works with
    ST_HOOKRAIL "hook rail" Model ["steel_dark" "rust_plate" "steel_dark"] D 6.0 BIO|METAL, -1.0 20.0;
    ST_VAT "growth vat" Model ["bio_membrane" "bio_rib" "bio_plate"] (8, 5, 2) 5.0 BIO, -1.0 90.0;
    ST_GRAFTER "grafting cradle" Model ["steel" "bio_rib" "bio_plate"] (4, 1, 1) 7.0 BIO|METAL, -1.0 140.0;
    AWNING_INDIGO "indigo awning" Mat ["awning_indigo" "awning_indigo" "awning_indigo"] D 0.8 SOFT, 0.5 1.6;
    AWNING_OCHRE "ochre awning" Mat ["awning_ochre" "awning_ochre" "awning_ochre"] D 0.8 SOFT, 0.4 1.4;
    ST_RENDERER "rendering drum" Model ["bio_flesh" "rust_plate" "rust_heavy"] (6, 2, 1) 7.0 BIO|METAL, -1.0 120.0;
    SLUICE "floodgate" Mat ["steel_dark" "sluice" "steel_dark"] D 4.0 OPAQUE|WOOD|METAL, 0.0 12.0;
    SLUICE_UP "raised floodgate" Mat ["sluice" "sluice" "sluice"] D 4.0 WOOD|METAL, 0.0 12.0;
    // ---- dressed and carved stone
    ASHLAR "cream ashlar" Mat ["dressed_cream" "dressed_cream" "dressed_cream"] D 4.0 OPAQUE|ROCK, 0.45 2.8;
    ASHLAR_WHITE "white ashlar" Mat ["dressed_white" "dressed_white" "dressed_white"] D 4.0 OPAQUE|ROCK, 0.5 3.2;
    ASHLAR_GREY "grey ashlar" Mat ["dressed_grey" "dressed_grey" "dressed_grey"] D 4.0 OPAQUE|ROCK, 0.35 2.6;
    ASHLAR_ROSE "rose ashlar" Mat ["dressed_rose" "dressed_rose" "dressed_rose"] D 4.0 OPAQUE|ROCK, 0.45 3.0;
    RUSTIC "rusticated stone" Mat ["rustic_cream" "rustic_cream" "rustic_cream"] D 4.0 OPAQUE|ROCK, 0.4 2.8;
    RUSTIC_GREY "grey rusticated stone" Mat ["rustic_grey" "rustic_grey" "rustic_grey"] D 4.0 OPAQUE|ROCK, 0.3 2.6;
    RUSTIC_DARK "dark rusticated stone" Mat ["rustic_dark" "rustic_dark" "rustic_dark"] D 4.0 OPAQUE|ROCK, 0.3 2.8;
    DENTIL "dentil course" Mat ["dressed_cream" "dentil" "dressed_cream"] D 4.0 OPAQUE|ROCK|FINE, 0.6 4.0;
    DENTIL_WHITE "white dentil course" Mat ["dressed_white" "dentil_white" "dressed_white"] D 4.0 OPAQUE|ROCK|FINE, 0.6 4.4;
    DENTIL_DARK "dark dentil course" Mat ["gothic_brick" "dentil_dark" "gothic_brick"] D 4.0 OPAQUE|ROCK|FINE, 0.5 4.0;
    FRIEZE "carved frieze" Mat ["dressed_cream" "frieze" "dressed_cream"] D 4.0 OPAQUE|ROCK|FINE, 0.75 6.0;
    FRIEZE_GOLD "gilt frieze" Mat ["dressed_cream" "frieze_gold" "dressed_cream"] D 4.0 OPAQUE|ROCK|FINE, 0.9 14.0;
    FRIEZE_DARK "dark frieze" Mat ["gothic_brick" "frieze_dark" "gothic_brick"] D 4.0 OPAQUE|ROCK|FINE, 0.65 6.0;
    CAPITAL "capital" Mat ["dressed_cream" "capital" "dressed_cream"] D 4.0 OPAQUE|ROCK|FINE, 0.75 6.0;
    CAPITAL_DARK "dark capital" Mat ["gothic_brick" "capital_dark" "gothic_brick"] D 4.0 OPAQUE|ROCK|FINE, 0.65 6.0;
    CAPITAL_GOLD "gilt capital" Mat ["gilt" "capital_gold" "gilt"] D 4.0 OPAQUE|ROCK|FINE, 0.95 18.0;
    MEDALLION "stone face" Mat ["dressed_cream" "stone_face" "dressed_cream"] D 4.0 OPAQUE|ROCK|FINE, 0.7 8.0;
    MEDALLION_DARK "dark stone face" Mat ["gothic_brick" "medallion_dark" "gothic_brick"] D 4.0 OPAQUE|ROCK|FINE, 0.5 8.0;
    BALUSTER "stone balustrade" Glass ["dressed_white" "baluster" "dressed_white"] D 4.0 ROCK|CUT|FINE, 0.6 4.0;
    BALUSTER_DARK "dark balustrade" Glass ["gothic_brick" "baluster_dark" "gothic_brick"] D 4.0 ROCK|CUT|FINE, 0.5 4.0;
    WROUGHT "wrought iron" Glass ["steel_dark" "wrought" "steel_dark"] D 4.0 METAL|CUT|FINE, 0.6 5.0;
    MASHRAB "carved lattice" Glass ["teak_planks" "mashrab" "teak_planks"] D 2.0 WOOD|CUT|FINE, 0.7 5.0;
    BLIND_ARCH "blind arcade" Mat ["gothic_brick" "blind_arch" "gothic_brick"] D 4.0 OPAQUE|ROCK|FINE, 0.6 4.6;
    QUATREFOIL "quatrefoil panel" Mat ["gothic_brick" "quatrefoil" "gothic_brick"] D 4.0 OPAQUE|ROCK|FINE, 0.65 5.0;
    // ---- brick
    BRICK_DIAPER "diapered brick" Mat ["brick_diaper" "brick_diaper" "brick_diaper"] D 4.0 OPAQUE|ROCK, 0.4 2.8;
    BRICK_BANDED "banded brick" Mat ["brick_banded" "brick_banded" "brick_banded"] D 4.0 OPAQUE|ROCK, 0.4 2.8;
    BRICK_LONG "long brick" Mat ["brick_long" "brick_long" "brick_long"] D 4.0 OPAQUE|ROCK, 0.3 2.8;
    BRICK_IVORY "ivory brick" Mat ["brick_ivory" "brick_ivory" "brick_ivory"] D 4.0 OPAQUE|ROCK, 0.35 2.6;
    GLAZED_GREEN "green glazed brick" Mat ["glazed_green" "glazed_green" "glazed_green"] D 4.0 OPAQUE|ROCK, 0.5 3.6;
    GLAZED_WHITE "white glazed brick" Mat ["glazed_white" "glazed_white" "glazed_white"] D 4.0 OPAQUE|ROCK, 0.35 3.2;
    GLAZED_OXBLOOD "oxblood glazed brick" Mat ["glazed_oxblood" "glazed_oxblood" "glazed_oxblood"] D 4.0 OPAQUE|ROCK, 0.5 3.6;
    GLAZED_LAPIS "lapis glazed brick" Mat ["glazed_lapis" "glazed_lapis" "glazed_lapis"] D 4.0 OPAQUE|ROCK, 0.65 5.0;
    // ---- boards
    SIDING_WHITE "white clapboard" Mat ["siding_white" "siding_white" "siding_white"] D 2.0 OPAQUE|WOOD, 0.35 1.4;
    SIDING_BLUE "blue clapboard" Mat ["siding_blue" "siding_blue" "siding_blue"] D 2.0 OPAQUE|WOOD, 0.35 1.4;
    SIDING_RED "red clapboard" Mat ["siding_red" "siding_red" "siding_red"] D 2.0 OPAQUE|WOOD, 0.35 1.4;
    SIDING_GREEN "green clapboard" Mat ["siding_green" "siding_green" "siding_green"] D 2.0 OPAQUE|WOOD, 0.35 1.4;
    SIDING_YELLOW "yellow clapboard" Mat ["siding_yellow" "siding_yellow" "siding_yellow"] D 2.0 OPAQUE|WOOD, 0.35 1.4;
    SIDING_TEAL "teal clapboard" Mat ["siding_teal" "siding_teal" "siding_teal"] D 2.0 OPAQUE|WOOD, 0.25 1.2;
    SIDING_BLACK "black clapboard" Mat ["siding_black" "siding_black" "siding_black"] D 2.0 OPAQUE|WOOD, 0.3 1.6;
    SIDING_PEELING "peeling clapboard" Mat ["siding_peeling" "siding_peeling" "siding_peeling"] D 1.6 OPAQUE|WOOD, -0.35 0.5;
    BATTEN_DARK "dark board and batten" Mat ["batten_dark" "batten_dark" "batten_dark"] D 2.0 OPAQUE|WOOD, 0.25 1.2;
    BATTEN_RED "red board and batten" Mat ["batten_red" "batten_red" "batten_red"] D 2.0 OPAQUE|WOOD, 0.35 1.4;
    BATTEN_TAR "tarred board and batten" Mat ["batten_tar" "batten_tar" "batten_tar"] D 2.0 OPAQUE|WOOD, 0.15 1.2;
    BATTEN_PALE "pale board and batten" Mat ["batten_pale" "batten_pale" "batten_pale"] D 2.0 OPAQUE|WOOD, 0.25 1.0;
    SHUTTER_GREEN "green shutter" Mat ["shutter_green" "shutter_green" "shutter_green"] D 1.6 OPAQUE|WOOD, 0.35 1.6;
    SHUTTER_BLUE "blue shutter" Mat ["shutter_blue" "shutter_blue" "shutter_blue"] D 1.6 OPAQUE|WOOD, 0.35 1.6;
    SHUTTER_RED "red shutter" Mat ["shutter_red" "shutter_red" "shutter_red"] D 1.6 OPAQUE|WOOD, 0.35 1.6;
    SHUTTER_WHITE "white shutter" Mat ["shutter_white" "shutter_white" "shutter_white"] D 1.6 OPAQUE|WOOD, 0.35 1.6;
    FRAME_BRICK "brick-filled frame" Mat ["oak_planks" "frame_brick" "oak_planks"] D 3.0 OPAQUE|WOOD, 0.45 2.0;
    FRAME_CURVED "curved frame" Mat ["dark_planks" "frame_curved" "dark_planks"] D 2.4 OPAQUE|WOOD, 0.5 2.0;
    // ---- ceilings, papers, floors
    COFFER_WOOD "coffered ceiling" Mat ["dark_planks" "panel_dark" "coffer_wood"] D 2.2 OPAQUE|WOOD|FINE, 0.65 4.0;
    COFFER_WHITE "white coffered ceiling" Mat ["oak_planks" "panel_white" "coffer_white"] D 2.2 OPAQUE|WOOD|FINE, 0.7 5.0;
    COFFER_BLUE "starry coffered ceiling" Mat ["oak_planks" "panel_white" "coffer_blue"] D 2.2 OPAQUE|WOOD|FINE, 0.8 7.0;
    DAMASK_RED "red damask" Mat ["damask_red" "damask_red" "damask_red"] D 1.6 OPAQUE|FINE, 0.6 3.0;
    DAMASK_GREEN "green damask" Mat ["damask_green" "damask_green" "damask_green"] D 1.6 OPAQUE|FINE, 0.6 3.0;
    DAMASK_BLUE "blue damask" Mat ["damask_blue" "damask_blue" "damask_blue"] D 1.6 OPAQUE|FINE, 0.6 3.0;
    DAMASK_GOLD "gold damask" Mat ["damask_gold" "damask_gold" "damask_gold"] D 1.6 OPAQUE|FINE, 0.75 5.0;
    DAMASK_FADED "stained wallpaper" Mat ["damask_faded" "damask_faded" "damask_faded"] D 1.6 OPAQUE, -0.3 0.6;
    PAPER_STRIPE "striped wallpaper" Mat ["paper_stripe" "paper_stripe" "paper_stripe"] D 1.6 OPAQUE, 0.4 1.6;
    HERRING_OAK "oak herringbone" Mat ["herring_oak" "herring_oak" "herring_oak"] D 3.0 OPAQUE|WOOD|FLOOR|FINE, 0.55 3.2;
    HERRING_DARK "dark herringbone" Mat ["herring_dark" "herring_dark" "herring_dark"] D 3.0 OPAQUE|WOOD|FLOOR|FINE, 0.55 3.4;
    HERRING_BRICK "herringbone brick" Mat ["herring_brick" "herring_brick" "herring_brick"] D 3.0 OPAQUE|ROCK|FLOOR, 0.4 2.0;
    HERRING_STONE "herringbone stone" Mat ["herring_stone" "herring_stone" "herring_stone"] D 3.0 OPAQUE|ROCK|FLOOR, 0.4 2.2;
    TILE_STAR "star tile" Mat ["tile_star" "tile_star" "tile_star"] D 3.0 OPAQUE|FLOOR|FINE, 0.65 4.0;
    TILE_AZUL "blue painted tile" Mat ["tile_azul" "tile_azul" "tile_azul"] D 3.0 OPAQUE|FLOOR|FINE, 0.65 4.0;
    TILE_CEMENT "encaustic tile" Mat ["tile_cement" "tile_cement" "tile_cement"] D 3.0 OPAQUE|FLOOR|FINE, 0.55 3.4;
    TILE_OCTAGON "octagon tile" Mat ["tile_octagon" "tile_octagon" "tile_octagon"] D 3.0 OPAQUE|FLOOR, 0.4 2.6;
    TILE_TERRACOTTA "terracotta tile" Mat ["tile_terracotta" "tile_terracotta" "tile_terracotta"] D 3.0 OPAQUE|FLOOR, 0.35 1.8;
    TILE_SLATE "slate tile" Mat ["tile_slate" "tile_slate" "tile_slate"] D 3.0 OPAQUE|FLOOR, 0.3 2.4;
    CARPET_WEAVE "woven carpet" Mat ["carpet_weave" "carpet_weave" "carpet_weave"] D 0.8 OPAQUE|FLOOR|SOFT|FINE, 0.45 2.4;
    CARPET_GREEN "green carpet" Mat ["carpet_green" "carpet_green" "carpet_green"] D 0.8 OPAQUE|FLOOR|SOFT|FINE, 0.6 3.4;
    CARPET_GREY "grey carpet" Mat ["carpet_grey" "carpet_grey" "carpet_grey"] D 0.8 OPAQUE|FLOOR|SOFT, 0.35 2.4;
    RUG_EDGE "bordered rug" Mat ["rug_edge" "rug_edge" "rug_edge"] D 0.8 OPAQUE|FLOOR|SOFT|FINE, 0.6 3.6;
    TREAD_PLATE "tread plate" Mat ["tread_plate" "tread_plate" "tread_plate"] D 3.0 OPAQUE|METAL|FLOOR, -0.1 3.0;
    // ---- roofs
    ROOF_BARREL "clay roof tile" Mat ["roof_barrel" "roof_barrel" "roof_barrel"] D 2.6 OPAQUE|ROOF, 0.45 1.8;
    ROOF_BARREL_OLD "mossy roof tile" Mat ["roof_barrel_old" "roof_barrel_old" "roof_barrel_old"] D 2.6 OPAQUE|ROOF, 0.25 1.4;
    ROOF_TEAL "jade roof tile" Mat ["roof_teal" "roof_teal" "roof_teal"] D 2.6 OPAQUE|ROOF|FINE, 0.6 3.0;
    ROOF_ASH "ash-grey roof tile" Mat ["roof_ash" "roof_ash" "roof_ash"] D 2.6 OPAQUE|ROOF, 0.4 2.0;
    ROOF_ZINC "zinc roofing" Mat ["roof_zinc" "roof_zinc" "roof_zinc"] D 2.6 OPAQUE|ROOF|METAL, 0.4 3.0;
    ROOF_PATINA "patinated copper roofing" Mat ["roof_patina" "roof_patina" "roof_patina"] D 2.6 OPAQUE|ROOF|METAL|FINE, 0.6 5.0;
    ROOF_SCALE "fish-scale slate" Mat ["roof_scale" "roof_scale" "roof_scale"] D 2.6 OPAQUE|ROOF|ROCK, 0.5 3.0;
    ROOF_SCALE_RED "red fish-scale tile" Mat ["roof_scale_red" "roof_scale_red" "roof_scale_red"] D 2.6 OPAQUE|ROOF, 0.5 2.6;
    ROOF_HARLEQUIN "harlequin roof tile" Mat ["roof_harlequin" "roof_harlequin" "roof_harlequin"] D 2.6 OPAQUE|ROOF|FINE, 0.85 6.0;
    ROOF_MOSS "mossy thatch" Mat ["roof_moss" "roof_moss" "roof_moss"] D 2.6 OPAQUE|ROOF|SOFT, 0.15 0.4;
    ROOF_SEDUM "living roof" Mat ["roof_sedum" "roof_sedum" "roof_sedum"] D 2.6 OPAQUE|ROOF|SOFT, 0.5 2.0;
    SOLAR "solar panel" Mat ["solar" "solar" "solar"] D 2.6 OPAQUE|ROOF|METAL, 0.1 9.0;
    // ---- the city
    TRAVERTINE "travertine" Mat ["travertine" "travertine" "travertine"] D 4.0 OPAQUE|ROCK|FINE, 0.5 4.0;
    CORTEN "weathering steel" Mat ["corten" "corten" "corten"] D 4.0 OPAQUE|METAL, 0.3 4.0;
    BOARD_CONCRETE "board-marked concrete" Mat ["board_concrete" "board_concrete" "board_concrete"] D 4.0 OPAQUE|ROCK, 0.1 1.8;
    CONCRETE_RIB "ribbed concrete" Mat ["concrete_rib" "concrete_rib" "concrete_rib"] D 4.0 OPAQUE|ROCK, 0.2 2.0;
    FIN_STEEL "steel fins" Mat ["fin_steel" "fin_steel" "fin_steel"] D 4.0 OPAQUE|METAL, 0.35 4.0;
    FIN_WOOD "timber fins" Mat ["fin_wood" "fin_wood" "fin_wood"] D 4.0 OPAQUE|WOOD, 0.45 3.0;
    GREEN_WALL "planted wall" Mat ["green_wall" "green_wall" "green_wall"] D 4.0 OPAQUE, 0.75 4.0;
    GLASS_BLUE "blue glass" Glass ["glass_blue" "glass_blue" "glass_blue"] D 0.7 METAL, 0.5 3.0;
    GLASS_BRONZE "bronze glass" Glass ["glass_bronze" "glass_bronze" "glass_bronze"] D 0.7 METAL, 0.5 3.4;
    GLASS_GREEN "green glass" Glass ["glass_green" "glass_green" "glass_green"] D 0.7 METAL, 0.5 3.0;
    GLASS_SHOP "plate glass" Glass ["glass_shop" "glass_shop" "glass_shop"] D 0.7 0, 0.4 2.4;
    GLASS_CURTAINED "curtained window" Glass ["glass_curtained" "glass_curtained" "glass_curtained"] D 0.7 0, 0.5 2.4;
    GLASS_DRAPE "draped window" Glass ["glass_drape" "glass_drape" "glass_drape"] D 0.7 FINE, 0.55 3.0;
    GLASS_FROST "frosted glass" Glass ["glass_frost" "glass_frost" "glass_frost"] D 0.7 0, 0.3 2.0;
    GLASS_AMBER "amber leaded glass" Glass ["glass_amber" "glass_amber" "glass_amber"] D 0.7 FINE, 0.65 3.4;
    GLASS_LANCET "lancet window" Glass ["glass_lancet" "glass_lancet" "glass_lancet"] D 0.7 FINE, 0.85 9.0;
    GLASS_ROSE "rose window" Glass ["glass_rose" "glass_rose" "glass_rose"] D 0.7 FINE, 1.0 14.0;
    ROLLER "roller shutter" Mat ["roller" "roller" "roller"] D 4.0 OPAQUE|METAL, -0.1 2.4;
    ROLLER_TAGGED "tagged shutter" Mat ["roller_tagged" "roller_tagged" "roller_tagged"] D 4.0 OPAQUE|METAL, -0.2 1.6;
    GREEBLE_DARK "machine cladding" Mat ["greeble_dark" "greeble_dark" "greeble_dark"] D 4.0 OPAQUE|METAL, 0.1 4.0;
    GREEBLE_LIGHT "pale machine cladding" Mat ["greeble_light" "greeble_light" "greeble_light"] D 4.0 OPAQUE|METAL, 0.2 4.4;
    GREEBLE_RUST "rusted machine cladding" Mat ["greeble_rust" "greeble_rust" "greeble_rust"] D 4.0 OPAQUE|METAL, -0.4 1.6;
    AC_UNIT "air conditioner" Mat ["ac_unit" "ac_unit" "ac_unit"] D 4.0 OPAQUE|METAL, -0.2 6.0;
    CABLES "cable run" Mat ["cables" "cables" "cables"] D 4.0 OPAQUE|METAL, -0.4 2.0;
    GLYPH_PINK "pink sign writing" Mat ["cladding_black" "glyph_pink" "cladding_black"] (14, 3, 8) 1.0 OPAQUE|GLOW, 0.5 7.0;
    GLYPH_PINK2 "pink vertical sign writing" Mat ["cladding_black" "glyph_pink2" "cladding_black"] (14, 3, 8) 1.0 OPAQUE|GLOW, 0.5 7.0;
    GLYPH_CYAN "cyan sign writing" Mat ["cladding_black" "glyph_cyan" "cladding_black"] (2, 13, 13) 1.0 OPAQUE|GLOW, 0.5 7.0;
    GLYPH_CYAN2 "cyan vertical sign writing" Mat ["cladding_black" "glyph_cyan2" "cladding_black"] (2, 13, 13) 1.0 OPAQUE|GLOW, 0.5 7.0;
    GLYPH_AMBER "amber sign writing" Mat ["cladding_black" "glyph_amber" "cladding_black"] (14, 9, 2) 1.0 OPAQUE|GLOW, 0.5 7.0;
    GLYPH_AMBER2 "amber vertical sign writing" Mat ["cladding_black" "glyph_amber2" "cladding_black"] (14, 9, 2) 1.0 OPAQUE|GLOW, 0.5 7.0;
    GLYPH_RED "red sign writing" Mat ["cladding_black" "glyph_red" "cladding_black"] (14, 3, 2) 1.0 OPAQUE|GLOW, 0.5 7.0;
    GLYPH_GREEN "green sign writing" Mat ["cladding_black" "glyph_green" "cladding_black"] (4, 13, 5) 1.0 OPAQUE|GLOW, 0.5 7.0;
    GLYPH_PAPER "painted sign writing" Mat ["cladding_black" "glyph_paper" "cladding_black"] (12, 5, 4) 1.0 OPAQUE|GLOW, 0.5 7.0;
    AD_BOWL "noodle advertisement" Mat ["cladding_black" "ad_bowl" "cladding_black"] (14, 6, 3) 1.0 OPAQUE|GLOW, 0.4 12.0;
    AD_EYE "watching advertisement" Mat ["cladding_black" "ad_eye" "cladding_black"] (4, 9, 13) 1.0 OPAQUE|GLOW, 0.4 12.0;
    AD_CAN "drink advertisement" Mat ["cladding_black" "ad_can" "cladding_black"] (4, 9, 14) 1.0 OPAQUE|GLOW, 0.4 12.0;
    AD_CARP "carp advertisement" Mat ["cladding_black" "ad_carp" "cladding_black"] (9, 7, 7) 1.0 OPAQUE|GLOW, 0.4 12.0;
    AD_LOTUS "lotus advertisement" Mat ["cladding_black" "ad_lotus" "cladding_black"] (11, 4, 11) 1.0 OPAQUE|GLOW, 0.4 12.0;
    AD_CROSS "chemist's light" Mat ["cladding_black" "ad_cross" "cladding_black"] (3, 13, 6) 1.0 OPAQUE|GLOW, 0.4 12.0;
    LED_BLUE "blue lamp wall" Mat ["cladding_black" "led_blue" "cladding_black"] (3, 9, 13) 1.0 OPAQUE|GLOW, 0.45 9.0;
    LED_ROSE "rose lamp wall" Mat ["cladding_black" "led_rose" "cladding_black"] (12, 4, 11) 1.0 OPAQUE|GLOW, 0.45 9.0;
    LED_WHITE "white lamp wall" Mat ["cladding_black" "led_white" "cladding_black"] (12, 12, 11) 1.0 OPAQUE|GLOW, 0.45 9.0;
    NEON_BAR_AMBER "amber light bar" Mat ["cladding_black" "neon_bar_amber" "cladding_black"] (13, 8, 2) 1.0 OPAQUE|GLOW, 0.4 5.0;
    NEON_BAR_GREEN "green light bar" Mat ["cladding_black" "neon_bar_green" "cladding_black"] (4, 12, 5) 1.0 OPAQUE|GLOW, 0.4 5.0;
    NEON_BAR_WHITE "white light bar" Mat ["cladding_black" "neon_bar_white" "cladding_black"] (12, 12, 13) 1.0 OPAQUE|GLOW, 0.4 5.0;
    // ---- old Japan, the mine, the sea, the dry country
    NAMAKO "namako wall" Mat ["plaster_white" "namako" "plaster_white"] D 3.0 OPAQUE|FINE, 0.55 2.6;
    KUMIKO "kumiko screen" Glass ["kumiko" "kumiko" "kumiko"] (5, 4, 3) 0.8 WOOD|FINE, 0.8 5.0;
    SCREEN_CRANE "painted screen" Mat ["lacquer_black" "screen_crane" "lacquer_black"] D 1.2 OPAQUE|WOOD|FINE, 0.95 16.0;
    BAMBOO_WALL "bamboo wall" Mat ["bamboo_wall" "bamboo_wall" "bamboo_wall"] D 1.6 OPAQUE|WOOD, 0.35 1.0;
    LACQUER_BLACK "black lacquer" Mat ["lacquer_black" "lacquer_black" "lacquer_black"] D 2.6 OPAQUE|WOOD|FINE, 0.65 5.0;
    RIVETED "riveted iron" Mat ["riveted" "riveted" "riveted"] D 7.0 OPAQUE|METAL, 0.05 5.0;
    GAUGES "gauge board" Mat ["riveted" "gauges" "riveted"] D 5.0 OPAQUE|METAL|FINE, 0.45 12.0;
    PIPES_BRASS "brass pipework" Mat ["riveted" "pipes_brass" "riveted"] D 5.0 OPAQUE|METAL|FINE, 0.45 7.0;
    MINE_TIMBER "pit prop" Mat ["dark_top" "mine_timber" "dark_top"] D 2.8 OPAQUE|WOOD, 0.0 1.2;
    TARRED "tarred planks" Mat ["tarred" "tarred" "tarred"] D 2.0 OPAQUE|WOOD|FLOOR, 0.05 1.0;
    HULL_RED "red hull planking" Mat ["hull_red" "hull_red" "hull_red"] D 2.4 OPAQUE|WOOD, 0.3 1.6;
    HULL_GREEN "green hull planking" Mat ["hull_green" "hull_green" "hull_green"] D 2.4 OPAQUE|WOOD, 0.3 1.6;
    DRIFTWOOD "driftwood" Mat ["driftwood" "driftwood" "driftwood"] D 1.6 OPAQUE|WOOD|FLOOR, 0.05 0.4;
    BARNACLES "barnacled stone" Mat ["barnacles" "barnacles" "barnacles"] D 4.0 OPAQUE|ROCK, 0.05 1.0;
    ROPE_BALE "bale of rope" Mat ["rope_bale" "rope_bale" "rope_bale"] D 1.0 OPAQUE|SOFT, 0.2 1.4;
    SAILCLOTH "sailcloth" Mat ["sailcloth" "sailcloth" "sailcloth"] D 0.6 OPAQUE|SOFT, 0.25 1.2;
    ADOBE "adobe" Mat ["adobe" "adobe" "adobe"] D 2.4 OPAQUE|ROCK, 0.15 0.8;
    ADOBE_WHITE "limewashed adobe" Mat ["adobe_white" "adobe_white" "adobe_white"] D 2.4 OPAQUE|ROCK, 0.3 1.0;
    GLAZE_BEAST "glazed beast" Mat ["glazed_lapis" "glaze_beast" "glazed_lapis"] D 4.0 OPAQUE|ROCK|FINE, 0.95 14.0;
    GLAZE_ROSETTE "glazed rosettes" Mat ["glazed_lapis" "glaze_rosette" "glazed_lapis"] D 4.0 OPAQUE|ROCK|FINE, 0.85 8.0;
    HIERO "painted writing" Mat ["sandstone_brick" "hiero" "sandstone_brick"] D 4.0 OPAQUE|ROCK|FINE, 0.8 7.0;
    BONE_INLAY "bone inlay" Mat ["bone_inlay" "bone_inlay" "bone_inlay"] D 2.4 OPAQUE|WOOD|FINE, 0.75 7.0;
    REED_MAT "reed matting" Mat ["reed_mat" "reed_mat" "reed_mat"] D 0.6 OPAQUE|SOFT|FLOOR, 0.15 0.5;
    GILT "gilt panel" Mat ["gilt" "gilt" "gilt"] D 3.0 OPAQUE|METAL|FINE, 1.0 40.0;
    // ---- doors
    DOOR_PLANK "plank door" Door ["door_plank_up" "door_plank" "door_plank"] D 2.2 WOOD, 0.05 2.0;
    DOOR_BLUE "blue door" Door ["door_blue_up" "door_blue" "door_blue"] D 2.2 WOOD, 0.4 4.0;
    DOOR_BLACK "black door" Door ["door_black_up" "door_black" "door_black"] D 2.2 WOOD, 0.4 4.4;
    DOOR_WHITE "white door" Door ["door_white_up" "door_white" "door_white"] D 2.2 WOOD, 0.35 4.0;
    DOOR_GILT "gilded door" Door ["door_gilt_up" "door_gilt" "door_gilt"] D 2.2 WOOD|FINE, 0.85 20.0;
    DOOR_PANE "shop door" Door ["door_pane_up" "door_pane" "door_pane"] D 2.2 METAL, 0.35 4.6;
    // ---- rock and ground
    SLATE_ROCK "slate rock" Mat ["slate_rock" "slate_rock" "slate_rock"] D 4.0 OPAQUE|ROCK|NATURAL, 0.05 1.2;
    MOSS_ROCK "mossy rock" Mat ["moss_rock" "moss_rock" "moss_rock"] D 4.0 OPAQUE|ROCK|NATURAL, 0.25 1.0;
    LICHEN_ROCK "lichened rock" Mat ["lichen_rock" "lichen_rock" "lichen_rock"] D 4.0 OPAQUE|ROCK|NATURAL, 0.15 1.0;
    MESA_RED "red mesa rock" Mat ["mesa_red" "mesa_red" "mesa_red"] D 3.0 OPAQUE|ROCK|NATURAL, 0.25 1.0;
    MESA_CREAM "cream mesa rock" Mat ["mesa_cream" "mesa_cream" "mesa_cream"] D 3.0 OPAQUE|ROCK|NATURAL, 0.25 1.0;
    MESA_VIOLET "violet mesa rock" Mat ["mesa_violet" "mesa_violet" "mesa_violet"] D 3.0 OPAQUE|ROCK|NATURAL, 0.3 1.2;
    MESA_OCHRE "ochre mesa rock" Mat ["mesa_ochre" "mesa_ochre" "mesa_ochre"] D 3.0 OPAQUE|ROCK|NATURAL, 0.25 1.0;
    GNEISS "gneiss" Mat ["gneiss" "gneiss" "gneiss"] D 5.0 OPAQUE|ROCK|NATURAL, 0.15 1.4;
    OBSIDIAN "obsidian" Mat ["obsidian" "obsidian" "obsidian"] D 9.0 OPAQUE|ROCK|NATURAL, 0.5 6.0;
    CINDER "cinder rock" Mat ["cinder" "cinder" "cinder"] D 3.0 OPAQUE|ROCK|NATURAL, -0.1 0.8;
    CINDER_RED "red cinder" Mat ["cinder_red" "cinder_red" "cinder_red"] D 3.0 OPAQUE|ROCK|NATURAL, 0.0 0.8;
    DRIPSTONE "dripstone" Mat ["dripstone" "dripstone" "dripstone"] D 3.0 OPAQUE|ROCK|NATURAL, 0.3 1.2;
    MAGMA "cracked magma" Mat ["magma" "magma" "magma"] (11, 5, 1) 4.0 OPAQUE|ROCK|NATURAL|GLOW, 0.1 1.0;
    CRYSTAL_BLUE "blue crystal" Mat ["crystal_blue" "crystal_blue" "crystal_blue"] (2, 6, 11) 5.0 OPAQUE|ROCK|NATURAL|GLOW|FINE, 0.85 22.0;
    CRYSTAL_GREEN "green crystal" Mat ["crystal_green" "crystal_green" "crystal_green"] (2, 10, 5) 5.0 OPAQUE|ROCK|NATURAL|GLOW|FINE, 0.85 22.0;
    ASH "ash" Mat ["ash" "ash" "dirt"] D 0.5 OPAQUE|SOIL|NATURAL, -0.3 0.2;
    CRACKED_EARTH "cracked earth" Mat ["cracked_earth" "cracked_earth" "dirt"] D 0.9 OPAQUE|SOIL|NATURAL, -0.1 0.2;
    PEAT "peat" Mat ["peat" "peat" "dirt"] D 0.6 OPAQUE|SOIL|NATURAL, -0.2 0.2;
    LITTER "fallen leaves" Mat ["litter" "podzol" "dirt"] D 0.5 OPAQUE|SOIL|NATURAL, 0.3 0.2;
    NEEDLES "needle litter" Mat ["needles" "podzol" "dirt"] D 0.5 OPAQUE|SOIL|NATURAL, 0.1 0.2;
    FROST_SOIL "frozen soil" Mat ["frost_soil" "frost_soil" "dirt"] D 1.4 OPAQUE|SOIL|NATURAL, 0.0 0.2;
    MYCELIUM "mycelium" Mat ["mycelium" "mycelium" "dirt"] D 0.7 OPAQUE|SOIL|NATURAL, 0.1 0.2;
    PODZOL "podzol" Mat ["podzol" "dirt" "dirt"] D 0.7 OPAQUE|SOIL|NATURAL, 0.0 0.1;
    GLOW_MOSS "glowing moss" Mat ["glow_moss" "glow_moss" "glow_moss"] (1, 6, 4) 0.5 OPAQUE|SOIL|NATURAL|GLOW|SOFT, 0.7 2.0;
    SALT_CRUST "salt crust" Mat ["salt_crust" "salt_crust" "salt_crust"] D 0.8 OPAQUE|SAND|NATURAL, 0.15 0.6;
    GLACIER "glacier ice" Mat ["glacier" "glacier" "glacier"] D 2.0 OPAQUE|NATURAL|FINE, 0.5 0.6;
    SHROOM_RED "red mushroom cap" Mat ["shroom_red" "shroom_red" "shroom_gill"] D 0.6 OPAQUE|SOFT|NATURAL, 0.5 1.0;
    SHROOM_BLUE "blue mushroom cap" Mat ["shroom_blue" "shroom_blue" "shroom_gill"] (2, 5, 8) 0.6 OPAQUE|SOFT|NATURAL|GLOW, 0.8 2.0;
    SHROOM_STEM "mushroom stem" Mat ["shroom_stem" "shroom_stem" "shroom_stem"] D 0.8 OPAQUE|SOFT|NATURAL, 0.2 0.6;
    // ---- trees
    REDWOOD_LOG "redwood log" Mat ["dark_top" "redwood_log" "dark_top"] D 2.6 OPAQUE|WOOD|NATURAL, 0.3 1.0;
    PINE_LOG "pine log" Mat ["log_top" "pine_log" "log_top"] D 2.6 OPAQUE|WOOD|NATURAL, 0.15 1.0;
    WILLOW_LOG "willow log" Mat ["log_top" "willow_log" "log_top"] D 2.6 OPAQUE|WOOD|NATURAL, 0.15 1.0;
    JUNGLE_LOG "jungle log" Mat ["log_top" "jungle_log" "log_top"] D 2.6 OPAQUE|WOOD|NATURAL, 0.15 1.0;
    MANGROVE_LOG "mangrove log" Mat ["dark_top" "mangrove_log" "dark_top"] D 2.6 OPAQUE|WOOD|NATURAL, 0.1 1.0;
    ACACIA_LOG "acacia log" Mat ["log_top" "acacia_log" "log_top"] D 2.6 OPAQUE|WOOD|NATURAL, 0.1 1.0;
    JACARANDA_LOG "jacaranda log" Mat ["log_top" "jacaranda_log" "log_top"] D 2.6 OPAQUE|WOOD|NATURAL, 0.2 1.0;
    BAMBOO "bamboo" Glass ["bamboo" "bamboo" "bamboo"] D 1.0 WOOD|CUT|NATURAL|COVER, 0.4 0.6;
    CACTUS "cactus" Mat ["cactus_top" "cactus" "cactus_top"] D 1.0 OPAQUE|NATURAL, 0.2 0.6;
    LEAVES_WILLOW "willow leaves" Leaves ["leaves_willow" "leaves_willow" "leaves_willow"] D 0.2 FOLIAGE|CUT|NATURAL|COVER, 0.5 0.2;
    LEAVES_JUNGLE "broad leaves" Leaves ["leaves_jungle" "leaves_jungle" "leaves_jungle"] D 0.2 FOLIAGE|CUT|NATURAL|COVER, 0.35 0.2;
    LEAVES_PINE "pine needles" Leaves ["leaves_pine" "leaves_pine" "leaves_pine"] D 0.2 CUT|NATURAL|COVER, 0.3 0.2;
    LEAVES_REDWOOD "redwood needles" Leaves ["leaves_redwood" "leaves_redwood" "leaves_redwood"] D 0.2 CUT|NATURAL|COVER, 0.35 0.2;
    LEAVES_ACACIA "acacia leaves" Leaves ["leaves_acacia" "leaves_acacia" "leaves_acacia"] D 0.2 CUT|NATURAL|COVER, 0.3 0.2;
    LEAVES_OLIVE "olive leaves" Leaves ["leaves_olive" "leaves_olive" "leaves_olive"] D 0.2 CUT|NATURAL|COVER, 0.35 0.2;
    LEAVES_JACARANDA "jacaranda blossom" Leaves ["leaves_jacaranda" "leaves_jacaranda" "leaves_jacaranda"] D 0.2 CUT|NATURAL|COVER, 0.85 0.2;
    LEAVES_GOLD "golden leaves" Leaves ["leaves_gold" "leaves_gold" "leaves_gold"] D 0.2 CUT|NATURAL|COVER, 0.75 0.2;
    LEAVES_CRIMSON "crimson leaves" Leaves ["leaves_crimson" "leaves_crimson" "leaves_crimson"] D 0.2 CUT|NATURAL|COVER, 0.75 0.2;
    LEAVES_BAMBOO "bamboo leaves" Leaves ["leaves_bamboo" "leaves_bamboo" "leaves_bamboo"] D 0.2 CUT|NATURAL|COVER, 0.4 0.2;
    LEAVES_MANGROVE "mangrove leaves" Leaves ["leaves_mangrove" "leaves_mangrove" "leaves_mangrove"] D 0.2 CUT|NATURAL|COVER, 0.3 0.2;
    LEAVES_BLOOM "flowering leaves" Leaves ["leaves_bloom" "leaves_bloom" "leaves_bloom"] D 0.2 FOLIAGE|CUT|NATURAL|COVER, 0.75 0.2;
    // ---- what stands on the ground, or hangs, or sways under water
    HEATHER "heather" Plant ["heather" "heather" "heather"] D 0.0 CUT|NATURAL|COVER, 0.6 0.3;
    BLUEBELL "bluebells" Plant ["bluebell" "bluebell" "bluebell"] D 0.0 CUT|NATURAL, 0.7 0.5;
    FOXGLOVE "foxglove" Plant ["foxglove" "foxglove" "foxglove"] D 0.0 CUT|NATURAL, 0.7 0.6;
    IRIS "iris" Plant ["iris" "iris" "iris"] D 0.0 CUT|NATURAL, 0.75 0.8;
    LILY_FLOWER "white lily" Plant ["lily_flower" "lily_flower" "lily_flower"] D 0.0 CUT|NATURAL, 0.8 1.0;
    SPIDER_LILY "spider lily" Plant ["spider_lily" "spider_lily" "spider_lily"] D 0.0 CUT|NATURAL, 0.7 0.8;
    HYDRANGEA "hydrangea" Plant ["hydrangea" "hydrangea" "hydrangea"] D 0.0 CUT|NATURAL|COVER, 0.8 0.9;
    PEONY "peony" Plant ["peony" "peony" "peony"] D 0.0 CUT|NATURAL, 0.8 1.0;
    WILD_ROSE "wild rose" Plant ["wild_rose" "wild_rose" "wild_rose"] D 0.0 CUT|NATURAL|COVER, 0.8 0.9;
    THISTLE "thistle" Plant ["thistle" "thistle" "thistle"] D 0.0 CUT|NATURAL, 0.5 0.3;
    PAMPAS "pampas grass" Plant ["pampas" "pampas" "pampas"] D 0.0 CUT|NATURAL|COVER, 0.5 0.3;
    CLOVER "clover" Plant ["clover" "clover" "clover"] D 0.0 CUT|NATURAL, 0.4 0.2;
    SNOWDROP "snowdrops" Plant ["snowdrop" "snowdrop" "snowdrop"] D 0.0 CUT|NATURAL, 0.7 0.5;
    CROCUS "crocus" Plant ["crocus" "crocus" "crocus"] D 0.0 CUT|NATURAL, 0.7 0.5;
    AGAVE "agave" Plant ["agave" "agave" "agave"] D 0.0 CUT|NATURAL, 0.4 0.6;
    ALOE_BLOOM "aloe" Plant ["aloe_bloom" "aloe_bloom" "aloe_bloom"] D 0.0 CUT|NATURAL, 0.6 0.8;
    MUSHROOM_BROWN "brown mushroom" Plant ["mushroom_brown" "mushroom_brown" "mushroom_brown"] D 0.0 CUT|NATURAL, 0.2 0.7;
    BONE_FLOWER "bone flower" Plant ["bone_flower" "bone_flower" "bone_flower"] D 0.0 CUT|NATURAL, -0.2 2.0;
    EYE_STALK "eye stalk" Plant ["eye_stalk" "eye_stalk" "eye_stalk"] D 0.0 CUT|NATURAL, -0.6 3.0;
    HANGING_MOSS "hanging moss" Plant ["hanging_moss" "hanging_moss" "hanging_moss"] D 0.0 CUT|NATURAL, 0.4 0.2;
    GLOW_VINE "glowing vine" Plant ["glow_vine" "glow_vine" "glow_vine"] (10, 7, 3) 0.0 CUT|NATURAL|GLOW, 0.8 1.6;
    KELP "kelp" Liquid ["kelp" "kelp" "kelp"] D 0.0 WATER|NATURAL|CUT, 0.3 0.5;
    SEAGRASS "seagrass" Liquid ["seagrass" "seagrass" "seagrass"] D 0.0 WATER|NATURAL|CUT, 0.3 0.5;
    CORAL_ROSE "rose coral" Liquid ["coral_rose" "coral_rose" "coral_rose"] D 0.0 WATER|NATURAL|CUT, 0.8 0.5;
    CORAL_FLAME "flame coral" Liquid ["coral_flame" "coral_flame" "coral_flame"] D 0.0 WATER|NATURAL|CUT, 0.8 0.5;
    CORAL_VIOLET "violet coral" Liquid ["coral_violet" "coral_violet" "coral_violet"] D 0.0 WATER|NATURAL|CUT, 0.8 0.5;
    // ---- streets with a tram in them
    TRAM_RAIL_X "tram rail (crosswise)" Mat ["tram_rail_x" "concrete_dark" "concrete_dark"] D 4.0 OPAQUE|ROCK|FLOOR, 0.1 1.6;
    TRAM_RAIL_Z "tram rail" Mat ["tram_rail_z" "concrete_dark" "concrete_dark"] D 4.0 OPAQUE|ROCK|FLOOR, 0.1 1.6;
    // ---- the light of a lamp that is a thing and not a block (`civ/own/mill/lamps.rs`): there is nothing to be seen of it but what it shines on
    LAMPLIGHT "lamplight" Air ["stone" "stone" "stone"] (13, 9, 4) 0.0 0, 0.0 0.0;
    // ---- the scrap works: what the years have made of its walls (`tex/soot.rs`, `civ/own/mill/decay.rs`)
    TEETH "tooth-coloured tile" Mat ["teeth" "teeth" "teeth"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    TEETH_FOOT "tooth-coloured tile, sooty foot" Mat ["teeth_foot" "teeth_foot" "teeth_foot"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    TEETH_HANDS "tooth-coloured tile, scratched" Mat ["teeth_hands" "teeth_hands" "teeth_hands"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    TEETH_RUN "tooth-coloured tile, run down" Mat ["teeth_run" "teeth_run" "teeth_run"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    TEETH_GONE "tooth-coloured tile, fallen off" Mat ["teeth_gone" "teeth_gone" "teeth_gone"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    TEETH_TOP "tooth-coloured tile, under soot" Mat ["teeth_top" "teeth_top" "teeth_top"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    BILE "bile-green tile" Mat ["bile" "bile" "bile"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    BILE_FOOT "bile-green tile, sooty foot" Mat ["bile_foot" "bile_foot" "bile_foot"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    BILE_HANDS "bile-green tile, scratched" Mat ["bile_hands" "bile_hands" "bile_hands"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    BILE_RUN "bile-green tile, run down" Mat ["bile_run" "bile_run" "bile_run"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    BILE_GONE "bile-green tile, fallen off" Mat ["bile_gone" "bile_gone" "bile_gone"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    BILE_TOP "bile-green tile, under soot" Mat ["bile_top" "bile_top" "bile_top"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    DRAWERS "small iron doors" Mat ["iron_weep" "drawers" "soffit"] D 4.0 OPAQUE|METAL, -0.5 1.6;
    DRAWERS_OPEN "small iron doors, one open" Mat ["iron_weep" "drawers_open" "soffit"] D 4.0 OPAQUE|METAL, -0.7 1.6;
    DRAWERS_FOOT "small iron doors, sooty foot" Mat ["iron_weep" "drawers_foot" "soffit"] D 4.0 OPAQUE|METAL, -0.5 1.6;
    DRAWERS_TOP "small iron doors, under soot" Mat ["iron_weep" "drawers_top" "soffit"] D 4.0 OPAQUE|METAL, -0.5 1.6;
    IRON_WEEP "weeping plate" Mat ["iron_weep" "iron_weep" "iron_weep"] D 4.0 OPAQUE|METAL, -0.4 1.6;
    IRON_FOOT "weeping plate, sooty foot" Mat ["iron_weep" "iron_foot" "soffit"] D 4.0 OPAQUE|METAL, -0.4 1.6;
    IRON_HANDS "weeping plate, scratched" Mat ["iron_weep" "iron_hands" "soffit"] D 4.0 OPAQUE|METAL, -0.5 1.6;
    IRON_PATCH "patched plate" Mat ["iron_patch" "iron_patch" "iron_patch"] D 4.0 OPAQUE|METAL, -0.4 1.6;
    IRON_NUMBER "plate with old numbers" Mat ["iron_weep" "iron_number" "soffit"] D 4.0 OPAQUE|METAL, -0.3 1.6;
    IRON_NUMBER2 "plate with older numbers" Mat ["iron_weep" "iron_number2" "soffit"] D 4.0 OPAQUE|METAL, -0.3 1.6;
    IRON_NUMBER3 "plate with the oldest numbers" Mat ["iron_weep" "iron_number3" "soffit"] D 4.0 OPAQUE|METAL, -0.3 1.6;
    UMBER "umber plaster" Mat ["umber" "umber" "umber"] D 3.0 OPAQUE|ROCK, -0.3 1.0;
    UMBER_TOP "umber plaster, under soot" Mat ["umber_top" "umber_top" "umber_top"] D 3.0 OPAQUE|ROCK, -0.3 1.0;
    UMBER_RUN "umber plaster, run down" Mat ["umber_run" "umber_run" "umber_run"] D 3.0 OPAQUE|ROCK, -0.3 1.0;
    UMBER_PEEL "umber plaster, peeling" Mat ["umber_peel" "umber_peel" "umber_peel"] D 3.0 OPAQUE|ROCK, -0.3 1.0;
    UMBER_RIBS_L "umber plaster, ribs under it (left)" Mat ["umber" "umber_ribs_l" "umber"] D 4.0 OPAQUE|BIO, -0.7 1.6;
    UMBER_RIBS_R "umber plaster, ribs under it (right)" Mat ["umber" "umber_ribs_r" "umber"] D 4.0 OPAQUE|BIO, -0.7 1.6;
    UMBER_SPINE "umber plaster, a spine under it" Mat ["umber" "umber_spine" "umber"] D 4.0 OPAQUE|BIO, -0.7 1.6;
    UMBER_TUBES "umber plaster, pipes under it" Mat ["umber" "umber_tubes" "umber"] D 4.0 OPAQUE|BIO, -0.6 1.6;
    JET "jet tile" Mat ["jet" "jet" "jet"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    JET_FOOT "jet tile, crusted foot" Mat ["jet_foot" "jet_foot" "jet_foot"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    JET_HANDS "jet tile, scratched" Mat ["jet_hands" "jet_hands" "jet_hands"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    JET_RUN "jet tile, run down" Mat ["jet_run" "jet_run" "jet_run"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    JET_GONE "jet tile, fallen off" Mat ["jet_gone" "jet_gone" "jet_gone"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    HIDE_BLACK "black hide" Mat ["hide_black" "hide_black" "hide_black"] D 4.0 OPAQUE|BIO, -0.4 1.6;
    HIDE_TOP "black hide, under soot" Mat ["hide_top" "hide_top" "hide_top"] D 4.0 OPAQUE|BIO, -0.4 1.6;
    HIDE_RIBS_L "black hide, ribs under it (left)" Mat ["hide_black" "hide_ribs_l" "hide_black"] D 4.0 OPAQUE|BIO, -0.7 1.6;
    HIDE_RIBS_R "black hide, ribs under it (right)" Mat ["hide_black" "hide_ribs_r" "hide_black"] D 4.0 OPAQUE|BIO, -0.7 1.6;
    HIDE_SPINE "black hide, a spine under it" Mat ["hide_black" "hide_spine" "hide_black"] D 4.0 OPAQUE|BIO, -0.7 1.6;
    HIDE_TUBES "black hide, pipes under it" Mat ["hide_black" "hide_tubes" "hide_black"] D 4.0 OPAQUE|BIO, -0.6 1.6;
    LUGS "worn tread plate" Mat ["lugs" "iron_weep" "soffit"] D 4.0 OPAQUE|METAL|FLOOR, -0.2 1.6;
    LUGS_X "worn tread plate, trodden (crosswise)" Mat ["lugs_x" "iron_weep" "soffit"] D 4.0 OPAQUE|METAL|FLOOR, -0.2 1.6;
    LUGS_Z "worn tread plate, trodden" Mat ["lugs_z" "iron_weep" "soffit"] D 4.0 OPAQUE|METAL|FLOOR, -0.2 1.6;
    LUGS_POOL "worn tread plate, greasy" Mat ["lugs_pool" "iron_weep" "soffit"] D 4.0 OPAQUE|METAL|FLOOR, -0.2 1.6;
    SLABS "grimed slabs" Mat ["slabs" "iron_weep" "soffit"] D 4.0 OPAQUE|ROCK|FLOOR, -0.3 1.6;
    SLABS_X "grimed slabs, drag marks (crosswise)" Mat ["slabs_x" "iron_weep" "soffit"] D 4.0 OPAQUE|ROCK|FLOOR, -0.3 1.6;
    SLABS_Z "grimed slabs, drag marks" Mat ["slabs_z" "iron_weep" "soffit"] D 4.0 OPAQUE|ROCK|FLOOR, -0.3 1.6;
    SLABS_POOL "grimed slabs, stained" Mat ["slabs_pool" "iron_weep" "soffit"] D 4.0 OPAQUE|ROCK|FLOOR, -0.3 1.6;
    SLABS_DEEP "grimed slabs over ribs" Mat ["slabs" "iron_weep" "soffit_ribs"] D 4.0 OPAQUE|ROCK|FLOOR, -0.4 1.6;
    SLABS_DEEP_X "grimed slabs over ribs, drag marks (crosswise)" Mat ["slabs_x" "iron_weep" "soffit_ribs"] D 4.0 OPAQUE|ROCK|FLOOR, -0.4 1.6;
    SLABS_DEEP_Z "grimed slabs over ribs, drag marks" Mat ["slabs_z" "iron_weep" "soffit_ribs"] D 4.0 OPAQUE|ROCK|FLOOR, -0.4 1.6;
    SLABS_DEEP_POOL "grimed slabs over ribs, stained" Mat ["slabs_pool" "iron_weep" "soffit_ribs"] D 4.0 OPAQUE|ROCK|FLOOR, -0.4 1.6;
    SLABS_BLACK "black slabs" Mat ["slabs_black" "iron_weep" "soffit_black"] D 4.0 OPAQUE|ROCK|FLOOR, -0.4 1.6;
    SLABS_BLACK_X "black slabs, drag marks (crosswise)" Mat ["slabs_black_x" "iron_weep" "soffit_black"] D 4.0 OPAQUE|ROCK|FLOOR, -0.4 1.6;
    SLABS_BLACK_Z "black slabs, drag marks" Mat ["slabs_black_z" "iron_weep" "soffit_black"] D 4.0 OPAQUE|ROCK|FLOOR, -0.4 1.6;
    SLABS_BLACK_POOL "black slabs, stained" Mat ["slabs_black_pool" "iron_weep" "soffit_black"] D 4.0 OPAQUE|ROCK|FLOOR, -0.4 1.6;
    SLAG "slag" Mat ["slag" "slag" "slag"] D 4.0 OPAQUE|ROCK|FLOOR, -0.4 0.4;
    SLAG_HOT "slag that has not gone out" Mat ["slag_hot" "slag_hot" "slag_hot"] D 4.0 OPAQUE|ROCK|FLOOR, -0.4 0.4;
    BURNT "burnt brick" Mat ["burnt" "burnt" "burnt"] D 4.0 OPAQUE|ROCK, -0.3 1.6;
    BURNT_RUN "brick that has run" Mat ["burnt_run" "burnt_run" "burnt_run"] D 4.0 OPAQUE|ROCK, -0.4 1.6;
    BACKBONE "backbone" Mat ["marrow" "backbone" "marrow"] D 6.0 OPAQUE|BIO, -0.7 5.0;
    BACKBONE_OLD "old backbone" Mat ["marrow" "backbone_old" "marrow"] D 6.0 OPAQUE|BIO, -0.8 5.0;
    BACKBONE_WET "backbone, wet" Mat ["marrow" "backbone_wet" "marrow"] D 6.0 OPAQUE|BIO, -0.9 5.0;
    BACKBONE_BLACK "black backbone" Mat ["marrow_black" "backbone_black" "marrow_black"] D 6.0 OPAQUE|BIO|METAL, -0.8 5.0;
    BACKBONE_BLACK_WET "black backbone, wet" Mat ["marrow_black" "backbone_black_wet" "marrow_black"] D 6.0 OPAQUE|BIO|METAL, -0.9 5.0;
    RAILING "pipe rail" Glass ["iron_weep" "railing" "iron_weep"] D 4.0 METAL|CUT, -0.1 2.0;
    RAILING_BLACK "black pipe rail" Glass ["iron_weep" "railing_black" "iron_weep"] D 4.0 METAL|CUT, -0.1 2.0;
    NETTING "rusted wire mesh" Glass ["wire" "wire" "wire"] D 4.0 METAL|CUT, -0.3 1.0;
    LAGGED "bandaged pipe" Mat ["lagged" "lagged" "lagged"] D 4.0 OPAQUE|METAL, -0.4 2.0;
    WARNED "worn hazard plate" Mat ["warned" "warned" "soffit"] D 4.0 OPAQUE|METAL|FLOOR, -0.3 1.6;
    PAINTED "plate painted with a broom" Mat ["iron_weep" "painted" "iron_weep"] D 4.0 OPAQUE|METAL, -0.2 3.0;
    PAINTED_RED "plate painted red with a broom" Mat ["iron_weep" "painted_red" "iron_weep"] D 4.0 OPAQUE|METAL, -0.2 3.0;
    BULBS "bulbs in enamel" Mat ["iron_weep" "bulbs" "iron_weep"] (9, 6, 3) 4.0 OPAQUE|METAL|GLOW, -0.2 3.0;
    BULBS_RED "red bulbs in enamel" Mat ["iron_weep" "bulbs_red" "iron_weep"] (9, 1, 1) 4.0 OPAQUE|METAL|GLOW, -0.2 3.0;
    // (one goes through between them, and no light does: `dims`)
    STRIPS "black rubber strips" Chain ["strips" "strips" "strips"] D 1.0 CUT, -0.4 1.0;
    STRIPS_FOOT "black rubber strips, worn" Chain ["strips_foot" "strips_foot" "strips_foot"] D 1.0 CUT, -0.5 1.0;
    // (and these are for whoever is carried through: nobody pushes past them)
    CURTAIN "curtain of black rubber" Mat ["strips_shut" "strips_shut" "strips_shut"] D 1.0 OPAQUE, -0.4 1.0;
    PANES "sooty panes" Mat ["iron_weep" "panes" "iron_weep"] D 2.0 OPAQUE|METAL, -0.2 2.0;
    PANES_LIT "sooty panes with fire behind them" Mat ["iron_weep" "panes_lit" "iron_weep"] (6, 3, 1) 2.0 OPAQUE|METAL|GLOW, -0.2 2.0;
    PLATE_I "enamel plate: I" Mat ["iron_weep" "plate_i" "iron_weep"] D 4.0 OPAQUE|METAL, 0.0 2.0;
    PLATE_N "enamel plate: N" Mat ["iron_weep" "plate_n" "iron_weep"] D 4.0 OPAQUE|METAL, 0.0 2.0;
    PLATE_T "enamel plate: T" Mat ["iron_weep" "plate_t" "iron_weep"] D 4.0 OPAQUE|METAL, 0.0 2.0;
    PLATE_A "enamel plate: A" Mat ["iron_weep" "plate_a" "iron_weep"] D 4.0 OPAQUE|METAL, 0.0 2.0;
    PLATE_K "enamel plate: K" Mat ["iron_weep" "plate_k" "iron_weep"] D 4.0 OPAQUE|METAL, 0.0 2.0;
    PLATE_E "enamel plate: E" Mat ["iron_weep" "plate_e" "iron_weep"] D 4.0 OPAQUE|METAL, 0.0 2.0;
    PLATE_S "enamel plate: S" Mat ["iron_weep" "plate_s" "iron_weep"] D 4.0 OPAQUE|METAL, 0.0 2.0;
    PLATE_O "enamel plate: O" Mat ["iron_weep" "plate_o" "iron_weep"] D 4.0 OPAQUE|METAL, 0.0 2.0;
    PLATE_R "enamel plate: R" Mat ["iron_weep" "plate_r" "iron_weep"] D 4.0 OPAQUE|METAL, 0.0 2.0;
    TUBE_I "tubes: I" Mat ["iron_weep" "tube_i" "iron_weep"] (8, 1, 1) 4.0 OPAQUE|METAL|GLOW, 0.0 3.0;
    TUBE_N "tubes: N" Mat ["iron_weep" "tube_n" "iron_weep"] (8, 1, 1) 4.0 OPAQUE|METAL|GLOW, 0.0 3.0;
    TUBE_T "tubes: T" Mat ["iron_weep" "tube_t" "iron_weep"] (8, 1, 1) 4.0 OPAQUE|METAL|GLOW, 0.0 3.0;
    TUBE_A "tubes: A" Mat ["iron_weep" "tube_a" "iron_weep"] (8, 1, 1) 4.0 OPAQUE|METAL|GLOW, 0.0 3.0;
    TUBE_K "tubes: K" Mat ["iron_weep" "tube_k" "iron_weep"] (8, 1, 1) 4.0 OPAQUE|METAL|GLOW, 0.0 3.0;
    TUBE_E "tubes: E" Mat ["iron_weep" "tube_e" "iron_weep"] (8, 1, 1) 4.0 OPAQUE|METAL|GLOW, 0.0 3.0;
    TUBE_S "tubes: S" Mat ["iron_weep" "tube_s" "iron_weep"] (8, 1, 1) 4.0 OPAQUE|METAL|GLOW, 0.0 3.0;
    TUBE_O "tubes: O" Mat ["iron_weep" "tube_o" "iron_weep"] (8, 1, 1) 4.0 OPAQUE|METAL|GLOW, 0.0 3.0;
    TUBE_R "tubes: R" Mat ["iron_weep" "tube_r" "iron_weep"] (8, 1, 1) 4.0 OPAQUE|METAL|GLOW, 0.0 3.0;
    // ---- what a nest is lined with (`civ/own/nest.rs`)
    NEST_KEY "patterned bronze" Mat ["nest_key" "nest_key" "nest_key"] D 8.0 OPAQUE|METAL|FLOOR, 0.1 6.0;
    NEST_KEY_LIT "patterned bronze, with a light in it" Mat ["nest_key_lit" "nest_key_lit" "nest_key"] (6, 4, 11) 8.0 OPAQUE|METAL|FLOOR|GLOW, 0.1 9.0;
    NEST_RIBBED "ribbed chitin" Mat ["nest_scale" "nest_ribbed" "nest_scale"] D 6.0 OPAQUE|BIO|METAL, -0.5 4.0;
    NEST_TUBES "chitin over pipes" Mat ["nest_scale" "nest_tubes" "nest_scale"] D 6.0 OPAQUE|BIO|METAL, -0.6 4.0;
    NEST_SCALE "chitin plates" Mat ["nest_scale" "nest_scale" "nest_scale"] D 7.0 OPAQUE|BIO|METAL|FLOOR, -0.5 4.0;
    NEST_SPINE "black vertebrae" Mat ["nest_scale" "nest_spine" "nest_scale"] D 7.0 OPAQUE|BIO|METAL, -0.6 5.0;
    NEST_FACES "a wall with faces under it" Mat ["nest_scale" "nest_faces" "nest_scale"] D 5.0 OPAQUE|BIO, -1.0 4.0;
    NEST_RESIN "set resin" Mat ["nest_resin" "nest_resin" "nest_resin"] D 3.0 OPAQUE|BIO|FLOOR, -0.5 2.0;
    NEST_SLIT "slit with a green light behind it" Mat ["nest_scale" "nest_slit" "nest_scale"] (8, 14, 4) 6.0 OPAQUE|BIO|GLOW, -0.4 6.0;
    NEST_RUNES "stone with signs in it" Mat ["nest_runes" "nest_runes" "nest_runes"] (9, 5, 14) 8.0 OPAQUE|ROCK|GLOW, 0.0 9.0;
    NEST_AMBER "lit resin" Mat ["nest_amber" "nest_amber" "nest_amber"] (14, 9, 4) 2.0 OPAQUE|BIO|GLOW, -0.3 5.0;
    NEST_VOID "nothing, with stars in it" Mat ["nest_void" "nest_void" "nest_void"] (4, 3, 8) 60.0 OPAQUE|ROCK|GLOW, 0.4 20.0;
    NEST_GLARE "watching eye" Mat ["nest_scale" "nest_glare" "nest_scale"] (13, 4, 2) 5.0 OPAQUE|BIO|GLOW, -0.8 7.0;
    NEST_MESH "spun lattice" Glass ["nest_mesh" "nest_mesh" "nest_mesh"] D 3.0 BIO|CUT, -0.4 2.0;
    NEST_HIDE "stretched hide" Mat ["nest_hide" "nest_hide" "nest_hide"] D 1.4 OPAQUE|BIO|SOFT, -0.7 1.0;
    NEST_CRUST "crust" Mat ["nest_crust" "nest_crust" "nest_crust"] D 1.6 OPAQUE|ROCK|FLOOR, -0.5 0.3;
    NEST_LAMP "lamp that comes apart at its edge" Mat ["nest_scale" "nest_lamp" "nest_scale"] (15, 9, 9) 4.0 OPAQUE|METAL|GLOW, 0.0 6.0;
    NEST_STOKE "concrete, red with heat" Mat ["nest_stoke" "nest_stoke" "nest_stoke"] D 8.0 OPAQUE|ROCK|FLOOR, -0.3 1.0;
    NEST_BLACK "black water" Liquid ["nest_black" "nest_black" "nest_black"] D 0.0 BIO, -0.6 0.0;
}

#[inline]
pub fn block(s: State) -> &'static Block {
    // unknown ids read as air so a bad save cannot crash the mesher
    &BLOCKS[(id(s) as usize).min(COUNT * ((id(s) as usize) < COUNT) as usize)]
}

/// Per-block facts laid out for the mesher.
pub struct Fast {
    pub kind: Kind,
    pub flags: u32,
    pub layers: [u16; 3],
    pub light: u16,
}

pub fn pack_light(l: (u8, u8, u8)) -> u16 {
    ((l.0 as u16) << 8) | ((l.1 as u16) << 4) | l.2 as u16
}

pub fn fast() -> &'static [Fast; 1024] {
    static F: OnceLock<Box<[Fast; 1024]>> = OnceLock::new();
    F.get_or_init(|| {
        let v: Vec<Fast> = (0..1024)
            .map(|i| {
                let b = &BLOCKS[if i < COUNT { i } else { 0 }];
                let layer = |n: &str| tex::id(if n == "clad" { "cladding_black" } else { n });
                Fast { kind: b.kind, flags: b.flags, layers: [layer(b.tex[0]), layer(b.tex[1]), layer(b.tex[2])], light: pack_light(b.light) }
            })
            .collect();
        match v.try_into() {
            Ok(a) => Box::new(a),
            Err(_) => unreachable!("exactly 1024 entries"),
        }
    })
}

/// A lamp that has been put out keeps its place and its shape: this bit of its detail is set, which no shape uses.
pub const OUT: u16 = 32;

/// Is this a light that somebody can put out? (Fires, crystals and advertisements are not.)
pub fn lamp(i: Id) -> bool {
    matches!(i, LAMP | LAMP_WARM | LAMP_TUBE | LAMP_STREET | TORCH | LANTERN | PAPER_LANTERN | CANDLE | NEON_PINK..=NEON_FRAME | GLYPH_PINK..=GLYPH_PAPER | AD_CROSS | NEON_BAR_AMBER..=NEON_BAR_WHITE)
}
/// A lamp, and it is out.
#[inline]
pub fn unlit(s: State) -> bool {
    meta(s) & OUT != 0 && lamp(id(s))
}
/// The same lamp, burning or not.
pub fn lit(s: State, on: bool) -> State {
    if !lamp(id(s)) { s } else if on { st(id(s), meta(s) & !OUT) } else { st(id(s), meta(s) | OUT) }
}
/// The facts of a state as it is just now: a lamp that is out shines on nobody, and looks it.
#[inline]
pub fn facts(s: State) -> &'static Fast {
    if meta(s) & OUT != 0 && lamp(id(s)) { &dull()[id(s) as usize] } else { &fast()[id(s) as usize] }
}
fn dull() -> &'static [Fast] {
    static F: OnceLock<Vec<Fast>> = OnceLock::new();
    F.get_or_init(|| fast().iter().map(|q| Fast { kind: q.kind, flags: q.flags & !f::GLOW, layers: q.layers.map(tex::out), light: 0 }).collect())
}

/// Fills its cell completely and hides what is behind it.
#[inline]
pub fn full_opaque(s: State) -> bool {
    let q = &fast()[id(s) as usize];
    q.flags & f::OPAQUE != 0 && (q.kind != Kind::Mat || meta(s) & 31 == shape::CUBE)
}

/// How much a cell dims light passing through: 15 stops it.
#[inline]
pub fn dims(s: State) -> u16 {
    let q = &fast()[id(s) as usize];
    match q.kind {
        Kind::Air => 0,
        Kind::Leaves => 1,
        Kind::Liquid => 1,
        _ if full_opaque(s) || matches!(id(s), STRIPS | STRIPS_FOOT) => 15,
        _ => 0,
    }
}

/// Which sides of its cell a cut block closes, so that no light gets past it there: bit 0 to 3 north,
/// east, south, west, 4 above, 5 below. A roof is mostly stairs, and a wall between two rooms may be a
/// board.
#[inline]
pub fn closes(s: State) -> u8 {
    let q = &fast()[id(s) as usize];
    if q.kind != Kind::Mat || q.flags & f::OPAQUE == 0 || q.flags & f::CUT != 0 {
        return 0;
    }
    match meta(s) & 31 {
        shape::CUBE => 63,
        shape::SLAB | shape::CARPET => 32,
        shape::SLAB_TOP | shape::CEIL => 16,
        v @ 3..=6 => 32 | 1 << (v - shape::STAIR),
        v @ 7..=10 => 16 | 1 << (v - shape::STAIR_TOP),
        v @ 11..=14 => 1 << (v - shape::PANEL),
        v @ 22..=25 => 1 << (v - shape::PLATE),
        v @ 28..=31 => { let k = v - shape::PLATE_L; 1 << k | 1 << ((k + 1) % 4) }
        _ => 0,
    }
}

/// Axis-aligned pieces of a block, unit cube coordinates. `c` marks which of the
/// four sides (N E S W) a fence, wall or pane should connect to; for stairs it
/// carries the corner form (see `stair_form`).
pub fn boxes(s: State, c: u8, out: &mut Vec<[f32; 6]>) {
    out.clear();
    let k = fast()[id(s) as usize].kind;
    let m = meta(s);
    let side = |d: u16, t: f32| -> [f32; 6] {
        match d {
            0 => [0.0, 0.0, 0.0, 1.0, 1.0, t],
            1 => [1.0 - t, 0.0, 0.0, 1.0, 1.0, 1.0],
            2 => [0.0, 0.0, 1.0 - t, 1.0, 1.0, 1.0],
            _ => [0.0, 0.0, 0.0, t, 1.0, 1.0],
        }
    };
    let arms = |w: f32, y0: f32, y1: f32, out: &mut Vec<[f32; 6]>| {
        let (a, b) = (0.5 - w, 0.5 + w);
        for d in 0..4 {
            if c >> d & 1 == 1 {
                out.push(match d {
                    0 => [a, y0, 0.0, b, y1, a],
                    1 => [b, y0, a, 1.0, y1, b],
                    2 => [a, y0, b, b, y1, 1.0],
                    _ => [0.0, y0, a, a, y1, b],
                });
            }
        }
    };
    match k {
        Kind::Mat | Kind::Glass => match m & 31 {
            shape::CUBE => out.push([0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            shape::SLAB => out.push([0.0, 0.0, 0.0, 1.0, 0.5, 1.0]),
            shape::SLAB_TOP => out.push([0.0, 0.5, 0.0, 1.0, 1.0, 1.0]),
            v @ 3..=10 => {
                let top = v >= shape::STAIR_TOP;
                let d = if top { v - shape::STAIR_TOP } else { v - shape::STAIR };
                let (y0, y1) = if top { (0.5, 1.0) } else { (0.0, 0.5) };
                out.push([0.0, y0, 0.0, 1.0, y1, 1.0]);
                let (h0, h1) = if top { (0.0, 0.5) } else { (0.5, 1.0) };
                // quadrants of the raised half: bit x + 2z
                let q = stair_quads(d as usize, c);
                let cell = |x: usize, z: usize| q >> (x + 2 * z) & 1 == 1;
                match q {
                    0b0011 => out.push([0.0, h0, 0.0, 1.0, h1, 0.5]),
                    0b1100 => out.push([0.0, h0, 0.5, 1.0, h1, 1.0]),
                    0b0101 => out.push([0.0, h0, 0.0, 0.5, h1, 1.0]),
                    0b1010 => out.push([0.5, h0, 0.0, 1.0, h1, 1.0]),
                    _ => {
                        for z in 0..2 {
                            if cell(0, z) && cell(1, z) {
                                out.push([0.0, h0, z as f32 * 0.5, 1.0, h1, z as f32 * 0.5 + 0.5]);
                            } else {
                                for x in 0..2 {
                                    if cell(x, z) {
                                        out.push([x as f32 * 0.5, h0, z as f32 * 0.5, x as f32 * 0.5 + 0.5, h1, z as f32 * 0.5 + 0.5]);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            v @ 11..=14 => out.push(side(v - 11, 0.5)),
            shape::WALL => {
                let straight = c == 0b0101 || c == 0b1010;
                if !straight {
                    out.push([0.25, 0.0, 0.25, 0.75, 1.0, 0.75]);
                    arms(0.1875, 0.0, 0.875, out);
                } else if c == 0b0101 {
                    out.push([0.3125, 0.0, 0.0, 0.6875, 0.875, 1.0]);
                } else {
                    out.push([0.0, 0.0, 0.3125, 1.0, 0.875, 0.6875]);
                }
            }
            shape::FENCE => {
                out.push([0.375, 0.0, 0.375, 0.625, 1.0, 0.625]);
                arms(0.0625, 0.375, 0.5625, out);
                arms(0.0625, 0.75, 0.9375, out);
            }
            shape::BEAM_X => out.push([0.0, 0.25, 0.25, 1.0, 0.75, 0.75]),
            shape::BEAM_Z => out.push([0.25, 0.25, 0.0, 0.75, 0.75, 1.0]),
            shape::POST => out.push([0.25, 0.0, 0.25, 0.75, 1.0, 0.75]),
            shape::PANE => match c {
                0b0101 | 0b0001 | 0b0100 => out.push([0.4375, 0.0, 0.0, 0.5625, 1.0, 1.0]),
                0b1010 | 0b0010 | 0b1000 => out.push([0.0, 0.0, 0.4375, 1.0, 1.0, 0.5625]),
                0 => {
                    out.push([0.0, 0.0, 0.4375, 1.0, 1.0, 0.5625]);
                }
                _ => {
                    out.push([0.4375, 0.0, 0.4375, 0.5625, 1.0, 0.5625]);
                    arms(0.0625, 0.0, 1.0, out);
                }
            },
            shape::CARPET => out.push([0.0, 0.0, 0.0, 1.0, 0.0625, 1.0]),
            v @ 22..=25 => out.push(side(v - 22, 0.125)),
            shape::CEIL => out.push([0.0, 0.8125, 0.0, 1.0, 1.0, 1.0]),
            shape::THIN => out.push([0.40, 0.0, 0.40, 0.60, 1.0, 0.60]),
            v @ 28..=31 => {
                let k = v - shape::PLATE_L;
                out.push(side(k, 0.125));
                out.push(side((k + 1) % 4, 0.125));
            }
            _ => out.push([0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
        },
        Kind::Leaves => out.push([0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
        Kind::Door => {
            // closed it stands on its facing side; open it swings to the left
            let d = (m & 3) as usize;
            let d = if m & 4 != 0 { (d + 3) % 4 } else { d };
            out.push(side(d as u16, 0.1875));
        }
        Kind::Ladder => out.push(side(m & 3, 0.125)),
        Kind::Layer => out.push([0.0, 0.0, 0.0, 1.0, ((m & 7) + 1) as f32 / 8.0, 1.0]),
        Kind::Model => out.push([0.03, 0.0, 0.03, 0.97, 0.94, 0.97]),
        Kind::Torch => out.push([0.4375, 0.0, 0.4375, 0.5625, 0.6, 0.5625]),
        Kind::Lantern => out.push([0.3, 0.1, 0.3, 0.7, 0.6, 0.7]),
        Kind::Rail | Kind::Flat => out.push([0.0, 0.0, 0.0, 1.0, 0.0625, 1.0]),
        Kind::Chain => out.push([0.40, 0.0, 0.40, 0.60, 1.0, 0.60]),
        _ => {}
    }
}

/// How a block is cut, as whoever cuts one would say it: its place in `life::hands::FORMS`. Nought is whole.
pub fn cut(s: State) -> u8 {
    if !matches!(fast()[id(s) as usize].kind, Kind::Mat | Kind::Glass) {
        return 0;
    }
    match meta(s) & 31 {
        shape::SLAB | shape::SLAB_TOP => 1,
        3..=10 => 2,
        11..=14 => 3,
        shape::WALL => 4,
        shape::FENCE => 5,
        shape::BEAM_X | shape::BEAM_Z => 6,
        shape::POST => 7,
        shape::PANE => 8,
        22..=25 | 28..=31 => SHEET,
        shape::CARPET => 10,
        shape::CEIL => 11,
        shape::THIN => 12,
        _ => 0,
    }
}
/// The cut of whatever lines a wall.
pub const SHEET: u8 = 9;

/// Kelp, seagrass, coral: it stands in the water as a flower stands in the air, and water is what it leaves behind.
pub fn sea_grown(s: State) -> bool {
    let q = &fast()[id(s) as usize];
    q.kind == Kind::Liquid && q.flags & f::CUT != 0
}

/// Is it a thing on a wall, on a floor or by itself, rather than a piece of the building: a lining, a rug, a ladder, a lamp, a
/// bench? One looks at it as one looks at furniture.
pub fn apart(s: State) -> bool {
    match fast()[id(s) as usize].kind {
        Kind::Mat | Kind::Glass => matches!(meta(s) & 31, shape::CARPET | shape::CEIL | shape::THIN | 22..=25 | 28..=31),
        Kind::Liquid => sea_grown(s),
        Kind::Air | Kind::Leaves | Kind::Layer => false,
        _ => true,
    }
}

/// The edges one sees on a cut block: wherever two of its faces meet, and not where two of the boxes do that it is put together
/// from. Both ends of each, unit cube coordinates.
pub fn edges(bs: &[[f32; 6]]) -> Vec<[[f32; 3]; 2]> {
    // everything happens on the lines where some box begins or ends
    let mut cut: [Vec<f32>; 3] = Default::default();
    for (k, c) in cut.iter_mut().enumerate() {
        c.extend(bs.iter().flat_map(|b| [b[k], b[k + 3]]));
        c.sort_by(f32::total_cmp);
        c.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    }
    let n = [0, 1, 2].map(|k| cut[k].len() as i32 - 1);
    let full = |c: [i32; 3]| {
        (0..3).all(|k| (0..n[k]).contains(&c[k])) && {
            let m = [0, 1, 2].map(|k| (cut[k][c[k] as usize] + cut[k][c[k] as usize + 1]) * 0.5);
            bs.iter().any(|b| (0..3).all(|k| b[k] < m[k] && m[k] < b[k + 3]))
        }
    };
    let mut out = vec![];
    for k in 0..3 {
        let (u, v) = ((k + 1) % 3, (k + 2) % 3);
        for i in 0..=n[u] {
            for j in 0..=n[v] {
                let mut from: Option<f32> = None;
                for t in 0..=n[k] {
                    // the four corners of space that meet along this line
                    let q = [(-1, -1), (0, -1), (0, 0), (-1, 0)].map(|(a, b)| {
                        let mut c = [0; 3];
                        (c[k], c[u], c[v]) = (t, i + a, j + b);
                        t < n[k] && full(c)
                    });
                    let some = q.iter().filter(|x| **x).count();
                    let sharp = some % 2 == 1 || some == 2 && q[0] == q[2];
                    let here = cut[k][(t as usize).min(n[k] as usize)];
                    if sharp {
                        from.get_or_insert(here);
                    } else if let Some(a) = from.take() {
                        let (mut p, mut o) = ([0.0; 3], [0.0; 3]);
                        (p[k], p[u], p[v]) = (a, cut[u][i as usize], cut[v][j as usize]);
                        (o[k], o[u], o[v]) = (here, p[u], p[v]);
                        out.push([p, o]);
                    }
                }
            }
        }
    }
    out
}

/// Raised quadrants of a stair. `form`: 0 straight, 1/2 outer corner missing the
/// left/right side, 3/4 inner corner filled on the left/right.
fn stair_quads(d: usize, form: u8) -> u8 {
    let half = |d: usize| -> u8 {
        match d {
            N => 0b0011,
            S => 0b1100,
            W => 0b0101,
            _ => 0b1010,
        }
    };
    let left = (d + 3) % 4;
    let right = (d + 1) % 4;
    match form {
        1 => half(d) & half(left),
        2 => half(d) & half(right),
        3 => half(d) | half(left),
        4 => half(d) | half(right),
        _ => half(d),
    }
}

/// Which corner form a stair takes from its neighbours, as roofs need.
pub fn stair_form(s: State, near: impl Fn(usize) -> State) -> u8 {
    let v = meta(s) & 31;
    let top = v >= shape::STAIR_TOP;
    let base = if top { shape::STAIR_TOP } else { shape::STAIR };
    let d = (v - base) as usize;
    let dir = |n: State| -> Option<usize> {
        if !matches!(fast()[id(n) as usize].kind, Kind::Mat | Kind::Glass) {
            return None;
        }
        let w = meta(n) & 31;
        (w >= base && w < base + 4).then(|| (w - base) as usize)
    };
    let (left, right) = ((d + 3) % 4, (d + 1) % 4);
    // the stair in front turns the corner outward
    if let Some(e) = dir(near(d)) {
        if e == left && dir(near(right)) != Some(d) {
            return 1;
        }
        if e == right && dir(near(left)) != Some(d) {
            return 2;
        }
    }
    // the stair behind turns it inward
    if let Some(e) = dir(near((d + 2) % 4)) {
        if e == left && dir(near(left)) != Some(d) {
            return 3;
        }
        if e == right && dir(near(right)) != Some(d) {
            return 4;
        }
    }
    0
}

/// Does `n`, standing on our side `d`, join up with a fence, wall or pane?
pub fn joins(me: State, n: State) -> bool {
    let q = &fast()[id(n) as usize];
    if full_opaque(n) {
        return true;
    }
    match q.kind {
        Kind::Mat | Kind::Glass => {
            let (a, b) = (meta(me) & 31, meta(n) & 31);
            a == b || matches!(b, shape::POST | shape::CUBE | shape::PANE | shape::WALL) && !matches!(b, shape::SLAB)
        }
        Kind::Door => true,
        _ => false,
    }
}

/// Can a person walk through this cell?
pub fn passable(s: State) -> bool {
    match fast()[id(s) as usize].kind {
        Kind::Air | Kind::Plant | Kind::Crop | Kind::Liquid | Kind::Torch | Kind::Rail | Kind::Flat | Kind::Vine | Kind::Ladder | Kind::Lantern | Kind::Chain => true,
        Kind::Layer => meta(s) & 7 < 4,
        Kind::Door => true, // people open doors
        Kind::Mat | Kind::Glass => matches!(meta(s) & 31, shape::CARPET | shape::CEIL | 22..=25 | 28..=31),
        _ => false,
    }
}
/// Does it have a surface to stand on, and how high?
pub fn stand_height(s: State) -> Option<f32> {
    match fast()[id(s) as usize].kind {
        Kind::Mat | Kind::Glass => match meta(s) & 31 {
            shape::SLAB => Some(0.5),
            shape::CARPET => Some(0.0625),
            shape::STAIR..=6 => Some(1.0),
            shape::WALL | shape::FENCE => Some(1.0),
            shape::CEIL => Some(1.0),
            shape::PLATE..=31 | shape::PANE | shape::POST => None,
            _ => Some(1.0),
        },
        Kind::Leaves => Some(1.0),
        Kind::Model => Some(0.94),
        Kind::Layer => Some(((meta(s) & 7) + 1) as f32 / 8.0),
        _ => None,
    }
}

/// Map colour.
pub fn color(s: State) -> Rgb {
    let q = &fast()[id(s) as usize];
    let c = tex::mean(q.layers[0]);
    if q.flags & f::GRASS != 0 {
        c.mul(Rgb::hex(0x8FBF5A))
    } else if q.flags & f::FOLIAGE != 0 {
        c.mul(Rgb::hex(0x6EA046))
    } else if q.flags & f::WATER != 0 {
        Rgb::hex(0x3F6FA8)
    } else {
        c
    }
}

pub fn by_name(n: &str) -> Option<Id> {
    BLOCKS.iter().position(|b| b.name == n).map(|i| i as u16)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_resolves() {
        assert!(COUNT > 480 && COUNT < 1024, "{COUNT}");
        let _ = fast();
        for (i, b) in BLOCKS.iter().enumerate() {
            assert_eq!(by_name(b.name), Some(i as u16), "duplicate name {}", b.name);
        }
    }
    #[test]
    fn a_lamp_that_is_out() {
        for i in (0..COUNT as u16).filter(|i| lamp(*i)) {
            for m in [0, 1, shape::CEIL, shape::PLATE] {
                let (on, off) = (st(i, m), lit(st(i, m), false));
                assert!(unlit(off) && !unlit(on) && lit(off, true) == on && id(off) == i, "{}", BLOCKS[i as usize].name);
                assert!(facts(on).light != 0 && facts(off).light == 0 && facts(off).flags & f::GLOW == 0);
                assert!((passable(on), full_opaque(on), stand_height(on)) == (passable(off), full_opaque(off), stand_height(off)), "putting it out moves nothing");
                let (mut a, mut b) = (vec![], vec![]);
                boxes(on, 0, &mut a);
                boxes(off, 0, &mut b);
                assert_eq!(a, b);
            }
        }
        assert!(!unlit(st(ST_FORGE, 33)) && lit(st(FIRE, 0), false) == st(FIRE, 0), "what is no lamp has no switch");
    }
    /// However a block is cut: its edges lie on it from end to end, they go as far as it goes and no further, and there is none
    /// where two of its boxes only lie side by side.
    #[test]
    fn edges_follow_the_shape() {
        let mut bs = vec![];
        for (m, n) in [(shape::CUBE, 12), (shape::SLAB, 12), (shape::PLATE, 12), (shape::CARPET, 12), (shape::STAIR, 18), (shape::PLATE_L, 18), (shape::POST, 12)] {
            boxes(st(OAK, m), 0, &mut bs);
            assert_eq!(edges(&bs).len(), n, "shape {m}");
        }
        for s in (0..32).map(|m| st(OAK, m)).chain((0..4).map(|m| st(LADDER, m))).chain((0..8).map(|m| st(DOOR_OAK, m))) {
            for c in 0..16 {
                boxes(s, c, &mut bs);
                let e = edges(&bs);
                let on = |p: [f32; 3]| bs.iter().any(|b| (0..3).all(|k| p[k] > b[k] - 1e-3 && p[k] < b[k + 3] + 1e-3));
                let deep = |p: [f32; 3]| bs.iter().any(|b| (0..3).all(|k| p[k] > b[k] + 1e-3 && p[k] < b[k + 3] - 1e-3));
                for [a, b] in &e {
                    for t in 0..=8 {
                        let p = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t as f32 / 8.0);
                        assert!(on(p) && !deep(p), "{s} {c}: {p:?} is not on the edge of it");
                    }
                }
                let far = |k: usize, up: bool| if up { (bs.iter().map(|b| b[k + 3]).fold(0.0, f32::max), e.iter().flatten().map(|p| p[k]).fold(0.0, f32::max)) } else { (bs.iter().map(|b| b[k]).fold(1.0, f32::min), e.iter().flatten().map(|p| p[k]).fold(1.0, f32::min)) };
                assert!((0..3).all(|k| { let (l, h) = (far(k, false), far(k, true)); (l.0 - l.1).abs() < 1e-3 && (h.0 - h.1).abs() < 1e-3 }), "{s} {c}");
            }
        }
        // what lines a wall is a thing on it, and so is a ladder; a wall is a wall
        assert!(apart(st(PANEL_OAK, shape::PLATE + 2)) && apart(st(LADDER, 0)) && apart(st(ST_COUNTER, 0)) && apart(st(DOOR_OAK, 0)));
        assert!(!apart(st(PANEL_OAK, 0)) && !apart(st(OAK, shape::STAIR)) && !apart(GRASS));
        // a flower is a thing as well, and so is what grows in the sea; the sea is not
        assert!([POPPY, KELP, SEAGRASS, CORAL_ROSE, CORAL_FLAME, CORAL_VIOLET].iter().all(|b| apart(*b)) && !apart(WATER) && !apart(LAVA));
        assert!(cut(st(PANEL_OAK, shape::PLATE + 3)) == SHEET && cut(st(PANEL_OAK, shape::PLATE_L)) == SHEET && cut(PANEL_OAK) == 0 && cut(st(LADDER, 2)) == 0);
    }
    #[test]
    fn stairs_turn_corners() {
        let mk = |d: usize| st(OAK, shape::STAIR + d as u16);
        // facing north, the block to the north faces west: outer corner
        assert_eq!(stair_form(mk(N), |d| if d == N { mk(W) } else { AIR }), 1);
        assert_eq!(stair_form(mk(N), |d| if d == S { mk(E) } else { AIR }), 4);
        assert_eq!(stair_form(mk(N), |_| AIR), 0);
        let mut v = vec![];
        boxes(mk(N), 1, &mut v);
        assert_eq!(v.len(), 2);
    }
}
