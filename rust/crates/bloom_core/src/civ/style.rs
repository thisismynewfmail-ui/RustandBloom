//! How each people builds, from the hovel to the palace.

use crate::rng::Rng;
use crate::world::block::*;

pub const HEARTH: u8 = 0;
pub const CROWN: u8 = 1;
pub const METRO: u8 = 2;
pub const KURO: u8 = 3;
pub const GRAU: u8 = 4;
pub const YUKI: u8 = 5;
pub const DEEP: u8 = 6;
pub const SALT: u8 = 7;
pub const OSSU: u8 = 8;
pub const HUSK: u8 = 9;

/// Not a people but a look: that of whoever was here before all of them (`Order::look`).
pub const ELDER: u8 = 200;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Win {
    /// Small panes with shutters and a box of flowers.
    Cottage,
    /// Tall single sashes in moulded surrounds.
    Sash,
    /// Punched pairs.
    Grid,
    /// Unbroken bands.
    Ribbon,
    /// Glass from slab to slab.
    Curtain,
    /// Pointed and traceried.
    Lancet,
    /// Paper between posts.
    Screen,
    /// Slits and shadows.
    Slit,
    /// Pods with lit frames.
    Pod,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Roof {
    Gable,
    /// Twice as steep.
    Steep,
    Low,
    Hip,
    Barn,
    Mansard,
    Flat,
    /// Swept eaves with a gable riding on top.
    Swept,
    Spire,
    Dome,
    Onion,
    /// Battlements.
    Crown,
    Saw,
    Vault,
    Shed,
    None,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edge { None, Log, Quoin, Pilaster, Buttress, Pipe }

#[derive(Clone, Debug)]
pub struct Style {
    pub culture: u8,
    pub tier: u8,
    pub base: Id,
    pub wall: Id,
    pub upper: Id,
    pub frame: Id,
    pub trim: Id,
    pub roof: Id,
    pub gable: Id,
    pub glass: Id,
    pub shutter: Id,
    pub door: Id,
    pub floor: Id,
    pub floor_up: Id,
    pub wet: Id,
    pub inner: Id,
    pub ceil: Id,
    pub stair: Id,
    pub path: Id,
    pub awning: Id,
    pub fence: State,
    pub lamp: State,
    pub lamp_in: State,
    pub sign: Id,
    pub win: Win,
    pub edge: Edge,
    pub cornice: bool,
    pub roofs: [Roof; 3],
    pub eave: i32,
    /// clear height is one less
    pub storey: i32,
    pub vines: f32,
    pub decay: f32,
    /// which of its people's families of building it belongs to (`face`)
    pub fam: u8,
}

type Pal = (Id, Id, Id, Id, Id, Id, Id);
// base, ground wall, upper wall, frame, trim, roof, gable

pub fn style(culture: u8, tier: u8, seed: u64) -> Style {
    style_as(culture, tier, 0, seed)
}
/// The same, in the family a street has settled on: `look` counts from one, nought has no opinion.
pub fn style_as(culture: u8, tier: u8, look: u8, seed: u64) -> Style {
    let mut r = Rng::new(seed ^ 0x57F1);
    let t = tier.min(4) as usize;
    let pals: &[Pal] = match (culture, t) {
        (HEARTH, 0) => &[(MOSSY_COBBLE, GREY_WOOD, GREY_WOOD, SPRUCE_LOG, GREY_WOOD, THATCH, GREY_WOOD), (COBBLE, SPRUCE, GREY_WOOD, DEAD_LOG, GREY_WOOD, THATCH, GREY_WOOD)],
        (HEARTH, 1) => &[(COBBLE, PLASTER_CREAM, FRAME, OAK_LOG, SPRUCE, THATCH, FRAME), (FIELD_STONE, SPRUCE, SPRUCE, SPRUCE_LOG, OAK, ROOF_WOOD, SPRUCE), (FIELD_STONE, FIELD_STONE, FRAME_DIAG, OAK_LOG, SPRUCE, THATCH, FRAME)],
        (HEARTH, 2) => &[(FIELD_STONE, PLASTER_WHITE, FRAME_CROSS, OAK_LOG, OAK, ROOF_BROWN, FRAME), (FIELD_STONE, PLASTER_YELLOW, FRAME, SPRUCE_LOG, SPRUCE, ROOF_WOOD, SPRUCE), (COBBLE, FIELD_STONE, FRAME_DIAG, DARK_LOG, DARK_OAK, ROOF_RUST, FRAME), (FIELD_STONE, PLASTER_GREEN, FRAME, OAK_LOG, OAK, ROOF_BROWN, OAK)],
        (HEARTH, 3) => &[(STONE_BRICK, PLASTER_WHITE, FRAME_CROSS, DARK_LOG, DARK_OAK, ROOF_RED, FRAME_DIAG), (FIELD_STONE, RED_BRICK, FRAME, DARK_LOG, DARK_OAK, ROOF_SLATE, FRAME), (FIELD_STONE, PLASTER_BLUE, FRAME_CROSS, DARK_LOG, OAK, ROOF_BROWN, FRAME_CROSS)],
        (HEARTH, _) => &[(STONE_BRICK, FIELD_STONE, FRAME_CROSS, DARK_LOG, CHERRY, ROOF_SLATE, FRAME_CROSS), (STONE_BRICK, RED_BRICK, FRAME_CROSS, DARK_LOG, STONE_TRIM, ROOF_RED, FRAME_DIAG)],
        (CROWN, 0) => &[(BROWN_BRICK, CRACKED_BRICK, PLASTER_CREAM, BEAM, BROWN_BRICK, ROOF_RUST, PLASTER_CREAM), (COBBLE, BROWN_BRICK, BROWN_BRICK, BEAM, SPRUCE, ROOF_RUST, BROWN_BRICK)],
        (CROWN, 1) => &[(STONE_BRICK, PLASTER_CREAM, PLASTER_CREAM, LIMESTONE_BRICK, STONE_TRIM, ROOF_RUST, PLASTER_CREAM), (STONE_BRICK, RED_BRICK, RED_BRICK, LIMESTONE_BRICK, STONE_TRIM, ROOF_RED, RED_BRICK), (STONE_BRICK, PLASTER_WHITE, FRAME, BEAM, DARK_OAK, ROOF_RED, FRAME)],
        (CROWN, 2) => &[(LIMESTONE_BRICK, PLASTER_YELLOW, PLASTER_YELLOW, LIMESTONE_BRICK, STONE_TRIM, ROOF_RED, PLASTER_YELLOW), (LIMESTONE_BRICK, PLASTER_WHITE, PLASTER_WHITE, LIMESTONE_BRICK, STONE_TRIM, ROOF_RED, PLASTER_WHITE), (LIMESTONE_BRICK, PLASTER_PINK, PLASTER_PINK, STONE_TRIM, STONE_TRIM, ROOF_RUST, PLASTER_PINK), (STONE_BRICK, PLASTER_BLUE, PLASTER_BLUE, STONE_TRIM, STONE_TRIM, ROOF_RED, PLASTER_BLUE), (LIMESTONE_BRICK, RED_BRICK, PLASTER_CREAM, LIMESTONE_BRICK, STONE_TRIM, ROOF_SLATE, RED_BRICK)],
        (CROWN, 3) => &[(LIMESTONE_BRICK, LIMESTONE_BRICK, PLASTER_CREAM, COLUMN, STONE_TRIM, ROOF_SLATE, PLASTER_CREAM), (LIMESTONE_BRICK, YELLOW_BRICK, PLASTER_YELLOW, COLUMN, STONE_TRIM, ROOF_SLATE, PLASTER_YELLOW), (STONE_BRICK, LIMESTONE_BRICK, PLASTER_WHITE, COLUMN, STONE_TRIM, ROOF_BLUE, PLASTER_WHITE)],
        (CROWN, _) => &[(MARBLE_BRICK, MARBLE_BRICK, PLASTER_WHITE, COLUMN, STONE_TRIM, ROOF_COPPER, PLASTER_WHITE), (LIMESTONE_BRICK, MARBLE_BRICK, PLASTER_CREAM, COLUMN, STONE_TRIM, ROOF_SLATE, PLASTER_CREAM)],
        (METRO, 0) => &[(CONCRETE_DARK, BROWN_BRICK, BROWN_BRICK, CONCRETE, CONCRETE, CONCRETE, BROWN_BRICK), (CONCRETE_DARK, CONCRETE, CONCRETE, CONCRETE_DARK, CONCRETE, CONCRETE, CONCRETE)],
        (METRO, 1) => &[(CONCRETE, RED_BRICK, RED_BRICK, CONCRETE, CONCRETE_WHITE, CONCRETE, RED_BRICK), (CONCRETE, CONCRETE_PANEL, CONCRETE_PANEL, CONCRETE, CONCRETE_WHITE, CONCRETE, CONCRETE), (CONCRETE, YELLOW_BRICK, YELLOW_BRICK, CONCRETE, CONCRETE_WHITE, CONCRETE, YELLOW_BRICK)],
        (METRO, 2) => &[(CONCRETE_DARK, WHITE_BRICK, CLAD_WHITE, CONCRETE_WHITE, STEEL_DARK, CONCRETE, WHITE_BRICK), (CONCRETE_DARK, CLAD_BLUE, CLAD_WHITE, CONCRETE_WHITE, CONCRETE_WHITE, CONCRETE, CLAD_WHITE), (CONCRETE_DARK, DARK_BRICK, RED_BRICK, CONCRETE_WHITE, CONCRETE_WHITE, CONCRETE, RED_BRICK), (CONCRETE_DARK, CLAD_WHITE, CONCRETE_PANEL, CONCRETE_WHITE, CLAD_RED, CONCRETE, CLAD_WHITE)],
        (METRO, 3) => &[(BLACK_MARBLE, CLAD_WHITE, CURTAIN_WALL, STEEL, CLAD_WHITE, CONCRETE_WHITE, CLAD_WHITE), (BLACK_MARBLE, CONCRETE_WHITE, CURTAIN_WALL, CONCRETE_WHITE, STEEL_DARK, CONCRETE_WHITE, CONCRETE_WHITE)],
        (METRO, _) => &[(BLACK_MARBLE, MARBLE, CURTAIN_WALL, BLACK_MARBLE, BRASS, CONCRETE_WHITE, MARBLE), (BLACK_MARBLE, CLAD_BLACK, CURTAIN_WALL, STEEL_DARK, BRASS, CONCRETE_WHITE, CLAD_BLACK)],
        (KURO, 0) => &[(CONCRETE_DARK, CORRUGATED_RUST, CORRUGATED, RUST_PLATE, PIPES, CORRUGATED_RUST, CORRUGATED), (CONCRETE_DARK, CONCRETE_DARK, CORRUGATED_RUST, STEEL_DARK, VENT, CORRUGATED, CORRUGATED)],
        (KURO, 1) => &[(CONCRETE_DARK, DARK_BRICK, CONCRETE_DARK, STEEL_DARK, VENT, CONCRETE_DARK, DARK_BRICK), (CONCRETE_DARK, CLAD_BLUE, CONCRETE_PANEL, STEEL_DARK, CONCRETE_DARK, CONCRETE_DARK, CONCRETE_PANEL)],
        (KURO, 2) => &[(STEEL_DARK, CLAD_BLACK, CONCRETE_PANEL, STEEL_DARK, NEON_BAR_CYAN, CONCRETE_DARK, CLAD_BLACK), (STEEL_DARK, BLACK_BRICK, CLAD_BLACK, STEEL, NEON_BAR_PINK, CONCRETE_DARK, CLAD_BLACK), (STEEL_DARK, CLAD_RED, CLAD_BLACK, STEEL_DARK, NEON_BAR_VIOLET, CONCRETE_DARK, CLAD_BLACK)],
        (KURO, 3) => &[(BLACK_MARBLE, CLAD_BLACK, GLASS_DARK, STEEL, NEON_BAR_CYAN, CONCRETE_DARK, CLAD_BLACK), (BLACK_MARBLE, STEEL_DARK, GLASS_DARK, STEEL_DARK, NEON_BAR_VIOLET, CONCRETE_DARK, CLAD_BLACK)],
        (KURO, _) => &[(BLACK_MARBLE, BLACK_MARBLE, GLASS_DARK, BRASS, NEON_BAR_VIOLET, CONCRETE_DARK, BLACK_MARBLE), (BLACK_MARBLE, CIRCUIT, GLASS_DARK, STEEL, NEON_BAR_CYAN, CONCRETE_DARK, CLAD_BLACK)],
        (GRAU, 0) => &[(DEEP_COBBLE, COBBLE, GREY_WOOD, DARK_LOG, DARK_OAK, ROOF_WOOD, GREY_WOOD), (MOSSY_COBBLE, MOSSY_COBBLE, SPRUCE, DARK_LOG, SPRUCE, THATCH, SPRUCE)],
        (GRAU, 1) => &[(COBBLE, STONE_BRICK, FRAME_DIAG, DARK_LOG, DARK_OAK, ROOF_SLATE, FRAME_DIAG), (DEEP_COBBLE, PLASTER_CREAM, FRAME_CROSS, DARK_LOG, DARK_OAK, ROOF_BROWN, FRAME)],
        (GRAU, 2) => &[(GOTHIC_BRICK, STONE_BRICK, FRAME_CROSS, DARK_LOG, GOTHIC_TRIM, ROOF_SLATE, FRAME_CROSS), (GOTHIC_BRICK, GOTHIC_BRICK, STONE_BRICK, GOTHIC_TRIM, GOTHIC_TRIM, ROOF_SLATE, GOTHIC_BRICK), (GOTHIC_BRICK, DARK_BRICK, FRAME, DARK_LOG, DARK_OAK, ROOF_SLATE, FRAME)],
        (GRAU, 3) => &[(GOTHIC_BRICK, GOTHIC_BRICK, GOTHIC_BRICK, GOTHIC_TRIM, GOTHIC_TRIM, ROOF_SLATE, GOTHIC_TRIM), (BASALT, GOTHIC_BRICK, STONE_BRICK, GOTHIC_TRIM, GOTHIC_TRIM, ROOF_BLACK, GOTHIC_TRIM)],
        (GRAU, _) => &[(BASALT, GOTHIC_BRICK, GOTHIC_BRICK, GOTHIC_TRIM, GOTHIC_TRIM, ROOF_COPPER, GOTHIC_TRIM), (BASALT, GOTHIC_BRICK, GOTHIC_TRIM, GOTHIC_TRIM, GOTHIC_TRIM, ROOF_BLACK, GOTHIC_TRIM)],
        (YUKI, 0) => &[(COBBLE, GREY_WOOD, GREY_WOOD, SPRUCE_LOG, SPRUCE, THATCH, GREY_WOOD)],
        (YUKI, 1) => &[(STONE_BRICK, SPRUCE, PLASTER_WHITE, DARK_LOG, DARK_OAK, ROOF_WOOD, PLASTER_WHITE), (STONE_BRICK, PLASTER_CREAM, SPRUCE, DARK_LOG, DARK_OAK, THATCH, SPRUCE)],
        (YUKI, 2) => &[(STONE_BRICK, PLASTER_WHITE, PLASTER_WHITE, DARK_LOG, DARK_OAK, ROOF_BLACK, PLASTER_WHITE), (STONE_BRICK, SPRUCE, PLASTER_WHITE, DARK_LOG, DARK_OAK, ROOF_SLATE, PLASTER_WHITE)],
        (YUKI, 3) => &[(STONE_BRICK, PLASTER_WHITE, RED_LACQUER, DARK_LOG, RED_LACQUER, ROOF_BLUE, PLASTER_WHITE), (STONE_BRICK, RED_LACQUER, PLASTER_WHITE, RED_LACQUER, DARK_OAK, ROOF_BLACK, PLASTER_WHITE)],
        (YUKI, _) => &[(STONE_BRICK, RED_LACQUER, PLASTER_WHITE, RED_LACQUER, GOLD, ROOF_BLACK, PLASTER_WHITE), (MARBLE_BRICK, PLASTER_WHITE, PLASTER_WHITE, RED_LACQUER, GOLD, ROOF_BLUE, PLASTER_WHITE)],
        (DEEP, 0) => &[(DEEP_COBBLE, GREY_WOOD, CORRUGATED_RUST, SPRUCE_LOG, RUST_PLATE, CORRUGATED_RUST, CORRUGATED_RUST)],
        (DEEP, 1) => &[(DEEP_COBBLE, SPRUCE, SPRUCE, SPRUCE_LOG, DARK_OAK, CORRUGATED, SPRUCE), (COBBLE, COBBLE, GREY_WOOD, DARK_LOG, SPRUCE, CORRUGATED_RUST, GREY_WOOD)],
        (DEEP, 2) => &[(COBBLE, DARK_BRICK, SPRUCE, DARK_LOG, COPPER, ROOF_BROWN, SPRUCE), (DEEP_COBBLE, BROWN_BRICK, DARK_OAK, BEAM, RUST_PLATE, ROOF_SLATE, DARK_OAK)],
        (DEEP, 3) => &[(STONE_BRICK, BROWN_BRICK, DARK_OAK, BEAM, BRASS, VERDIGRIS, DARK_OAK), (BASALT, DARK_BRICK, BROWN_BRICK, STEEL_DARK, COPPER, ROOF_SLATE, BROWN_BRICK)],
        (DEEP, _) => &[(BASALT, BLACK_BRICK, TEAK, BRASS, BRASS, ROOF_COPPER, TEAK)],
        (SALT, 0) => &[(GREY_WOOD, GREY_WOOD, CORRUGATED_RUST, DEAD_LOG, RUST_PLATE, CORRUGATED_RUST, CORRUGATED_RUST), (COBBLE, CORRUGATED_RUST, GREY_WOOD, DEAD_LOG, GREY_WOOD, CORRUGATED, GREY_WOOD)],
        (SALT, 1) => &[(COBBLE, GREY_WOOD, PLASTER_TEAL, SPRUCE_LOG, GREY_WOOD, ROOF_WOOD, GREY_WOOD), (COBBLE, PLASTER_BLUE, GREY_WOOD, DEAD_LOG, SPRUCE, CORRUGATED, GREY_WOOD)],
        (SALT, 2) => &[(FIELD_STONE, PLASTER_BLUE, BIRCH, SPRUCE_LOG, BIRCH, ROOF_BROWN, BIRCH), (FIELD_STONE, PLASTER_TEAL, GREY_WOOD, OAK_LOG, OAK, ROOF_WOOD, GREY_WOOD), (FIELD_STONE, PLASTER_WHITE, PLASTER_BLUE, OAK_LOG, OAK, ROOF_BROWN, BIRCH)],
        (SALT, 3) => &[(LIMESTONE_BRICK, PLASTER_WHITE, PLASTER_TEAL, OAK_LOG, STONE_TRIM, ROOF_BLUE, BIRCH), (FIELD_STONE, WHITE_BRICK, PLASTER_WHITE, OAK_LOG, STONE_TRIM, ROOF_BLUE, PLASTER_WHITE)],
        (SALT, _) => &[(LIMESTONE_BRICK, PLASTER_WHITE, PLASTER_WHITE, TEAK, BRASS, VERDIGRIS, TEAK)],
        (OSSU, 0) => &[(SANDSTONE, SANDSTONE, SANDSTONE, PALM_LOG, SANDSTONE, SANDSTONE, SANDSTONE)],
        (OSSU, 1) => &[(SANDSTONE, SANDSTONE, SANDSTONE_BRICK, PALM_LOG, SANDSTONE_BRICK, SANDSTONE, SANDSTONE), (RED_SANDSTONE, RED_SANDSTONE, SANDSTONE, PALM_LOG, SANDSTONE_BRICK, RED_SANDSTONE, SANDSTONE)],
        (OSSU, 2) => &[(SANDSTONE_BRICK, SANDSTONE_BRICK, SANDSTONE, SANDSTONE_BRICK, SANDSTONE_GLYPH, SANDSTONE, SANDSTONE_BRICK), (RED_SANDSTONE, PLASTER_CREAM, SANDSTONE, SANDSTONE_BRICK, SANDSTONE_GLYPH, SANDSTONE, SANDSTONE)],
        (OSSU, 3) => &[(SANDSTONE_BRICK, SANDSTONE_BRICK, SANDSTONE_BRICK, SANDSTONE_GLYPH, SANDSTONE_GLYPH, TILE_TEAL, SANDSTONE_BRICK), (SANDSTONE_BRICK, PLASTER_WHITE, SANDSTONE_BRICK, SANDSTONE_GLYPH, SANDSTONE_GLYPH, BLUE_BRICK, SANDSTONE_BRICK)],
        (OSSU, _) => &[(BLACK_MARBLE, SANDSTONE_BRICK, BONE_BRICK, SANDSTONE_GLYPH, GOLD, ROOF_GOLD, BONE_BRICK), (MARBLE, SANDSTONE_GLYPH, SANDSTONE_BRICK, COLUMN, GOLD, ROOF_GOLD, SANDSTONE_BRICK)],
        _ => &[(BIO_PLATE, BIO_RIB, BIO_SINEW, BIO_SPINE, BIO_CONDUIT, BIO_PLATE, BIO_FLESH), (BIO_PLATE, BIO_PLATE, BIO_RIB, BIO_SPINE, BIO_BONE, BIO_RIB, BIO_SINEW)],
    };
    let p = pals[r.below(pals.len())];
    let pick = |r: &mut Rng, v: &[Id]| v[r.below(v.len())];
    let woods: [Id; 5] = [GREY_WOOD, SPRUCE, OAK, DARK_OAK, TEAK];
    let fence_of = |i: Id| st(i, shape::FENCE);
    let wall_of = |i: Id| st(i, shape::WALL);
    let mut s = Style {
        culture, tier: t as u8, base: p.0, wall: p.1, upper: p.2, frame: p.3, trim: p.4, roof: p.5, gable: p.6,
        glass: WINDOW, shutter: AIR, door: DOOR_OAK, floor: woods[t], floor_up: woods[t], wet: TILE_WHITE, inner: PLASTER_CREAM, ceil: woods[t.min(3)],
        stair: woods[t], path: PATH, awning: AWNING_RED, fence: fence_of(SPRUCE), lamp: LANTERN, lamp_in: st(LANTERN, 1), sign: OAK,
        win: Win::Cottage, edge: Edge::Log, cornice: false, roofs: [Roof::Gable; 3], eave: 1, storey: 4, vines: 0.0, decay: [0.10, 0.04, 0.0, 0.0, 0.0][t], fam: 0,
    };
    match culture {
        HEARTH => {
            s.shutter = [AIR, SPRUCE, pick(&mut r, &[SPRUCE, DARK_OAK, OAK]), DARK_OAK, CHERRY][t];
            s.door = [DOOR_OAK, DOOR_OAK, pick(&mut r, &[DOOR_OAK, DOOR_GREEN]), DOOR_GREEN, DOOR_DARK][t];
            s.inner = [GREY_WOOD, PLASTER_CREAM, pick(&mut r, &[PLASTER_CREAM, PLASTER_WHITE, OAK]), PANEL_OAK, PANEL_OAK][t];
            s.floor = [COARSE_DIRT, SPRUCE, OAK, OAK, PARQUET][t];
            s.wet = [COBBLE, COBBLE, TILE_WHITE, TILE_TEAL, TILE_MOSAIC][t];
            s.roofs = [Roof::Gable, if t < 2 { Roof::Gable } else { Roof::Steep }, Roof::Barn];
            s.fence = fence_of(if t < 2 { GREY_WOOD } else { OAK });
            s.vines = 0.22;
            s.awning = pick(&mut r, &[AWNING_RED, AWNING_GREEN, AWNING_OCHRE]);
            s.path = if t >= 3 { GRAVEL } else { PATH };
        }
        CROWN => {
            s.win = Win::Sash;
            s.edge = if t >= 3 { Edge::Pilaster } else { Edge::Quoin };
            s.cornice = t >= 1;
            s.door = [DOOR_OAK, DOOR_OAK, pick(&mut r, &[DOOR_GREEN, DOOR_RED, DOOR_DARK]), DOOR_DARK, DOOR_DARK][t];
            s.shutter = if t == 1 || t == 2 { pick(&mut r, &[AIR, SPRUCE, DARK_OAK]) } else { AIR };
            s.inner = [PLASTER_CREAM, PLASTER_CREAM, WAINSCOT, pick(&mut r, &[WAINSCOT, PANEL_WHITE]), PANEL_WHITE][t];
            s.floor = [SPRUCE, OAK, OAK, PARQUET, MARBLE][t];
            s.floor_up = [SPRUCE, OAK, OAK, PARQUET, PARQUET][t];
            s.wet = [COBBLE, TILE_WHITE, TILE_CHECK, TILE_CHECK, TILE_MOSAIC][t];
            s.ceil = if t >= 2 { PLASTER_WHITE } else { OAK };
            s.roofs = match t { 0 | 1 => [Roof::Gable, Roof::Hip, Roof::Gable], 2 => [Roof::Hip, Roof::Gable, Roof::Mansard], _ => [Roof::Mansard, Roof::Mansard, Roof::Hip] };
            s.fence = if t >= 2 { st(BARS, shape::PANE) } else { fence_of(SPRUCE) };
            s.path = [COBBLE, PAVER_WARM, PAVER_WARM, PLAZA, PLAZA][t];
            s.awning = pick(&mut r, &[AWNING_RED, AWNING_GREEN]);
            s.vines = 0.05;
            s.sign = DARK_OAK;
        }
        METRO => {
            s.win = [Win::Grid, Win::Grid, pick_win(&mut r, &[Win::Grid, Win::Ribbon]), Win::Curtain, Win::Curtain][t];
            s.edge = Edge::Quoin;
            s.cornice = t < 3;
            s.glass = [WINDOW, GLASS, GLASS, CURTAIN_WALL, CURTAIN_WALL][t];
            s.door = if t == 0 { DOOR_STEEL } else { DOOR_GLASS };
            s.inner = [CONCRETE, PLASTER_CREAM, PLASTER_WHITE, PLASTER_WHITE, PANEL_WHITE][t];
            s.floor = [CONCRETE, CARPET_OFFICE, TERRAZZO, TERRAZZO, MARBLE][t];
            s.floor_up = [CONCRETE, CARPET_OFFICE, BIRCH, PARQUET, PARQUET][t];
            s.wet = [TILE_WHITE, TILE_WHITE, TILE_CHECK, TILE_WHITE, MARBLE][t];
            s.ceil = PLASTER_WHITE;
            s.lamp = LAMP_STREET;
            s.lamp_in = st(LAMP, shape::CEIL);
            s.stair = CONCRETE;
            s.roofs = [Roof::Flat; 3];
            s.fence = st(BARS, shape::PANE);
            s.path = PAVER;
            s.sign = pick(&mut r, &[CLAD_RED, CLAD_BLUE, CLAD_BLACK]);
            s.awning = pick(&mut r, &[AWNING_RED, AWNING_GREEN]);
        }
        KURO => {
            s.win = [Win::Slit, Win::Grid, Win::Pod, Win::Ribbon, Win::Curtain][t];
            s.edge = [Edge::Pipe, Edge::Pipe, Edge::Quoin, Edge::Quoin, Edge::Quoin][t];
            s.cornice = t >= 2;
            s.glass = GLASS_DARK;
            s.door = if t >= 3 { DOOR_GLASS } else { DOOR_STEEL };
            s.inner = [CORRUGATED, CONCRETE_DARK, CLAD_BLACK, CLAD_WHITE, BLACK_MARBLE][t];
            s.floor = [CONCRETE_DARK, CONCRETE_DARK, STEEL_DARK, TERRAZZO, BLACK_MARBLE][t];
            s.floor_up = [CONCRETE_DARK, CARPET_OFFICE, CARPET_OFFICE, PARQUET, BLACK_MARBLE][t];
            s.wet = [CONCRETE_DARK, TILE_WHITE, TILE_TEAL, TILE_TEAL, BLACK_MARBLE][t];
            s.ceil = CONCRETE_DARK;
            s.lamp = LAMP_TUBE;
            s.lamp_in = st(LAMP_TUBE, shape::CEIL);
            s.stair = STEEL_DARK;
            s.roofs = [Roof::Flat; 3];
            s.fence = st(BARS, shape::PANE);
            s.path = PAVER_DARK;
            s.sign = pick(&mut r, &[NEON_PINK, NEON_CYAN, NEON_YELLOW, NEON_RED, NEON_FRAME]);
        }
        GRAU => {
            s.win = [Win::Slit, Win::Cottage, Win::Lancet, Win::Lancet, Win::Lancet][t];
            s.edge = if t >= 3 { Edge::Buttress } else if p.3 == DARK_LOG { Edge::Log } else { Edge::Quoin };
            s.cornice = t >= 2;
            s.glass = if t >= 1 { LATTICE } else { WINDOW };
            s.shutter = if t == 1 { DARK_OAK } else { AIR };
            s.door = DOOR_DARK;
            s.inner = [COBBLE, PLASTER_CREAM, STONE_BRICK, PANEL_DARK, PANEL_DARK][t];
            s.floor = [COBBLE, SPRUCE, STONE_BRICK, TILE_CHECK, MARBLE][t];
            s.floor_up = [SPRUCE, SPRUCE, DARK_OAK, CARPET_RED, CARPET_RED][t];
            s.wet = COBBLE;
            s.ceil = DARK_OAK;
            s.roofs = [Roof::Steep, Roof::Steep, if t >= 3 { Roof::Crown } else { Roof::Gable }];
            s.fence = if t >= 2 { wall_of(GOTHIC_BRICK) } else { wall_of(COBBLE) };
            s.stair = if t >= 2 { STONE_BRICK } else { SPRUCE };
            s.path = [COBBLE, COBBLE, COBBLE, STONE_BRICK, STONE_BRICK][t];
            s.vines = 0.12;
            s.awning = pick(&mut r, &[AWNING_OCHRE, AWNING_INDIGO]);
            s.sign = DARK_OAK;
        }
        YUKI => {
            s.win = Win::Screen;
            s.glass = SHOJI;
            s.door = if t >= 1 { DOOR_SHOJI } else { DOOR_OAK };
            s.inner = [GREY_WOOD, PLASTER_CREAM, PLASTER_WHITE, PLASTER_WHITE, RED_LACQUER][t];
            s.floor = [SPRUCE, SPRUCE, TATAMI, TATAMI, TATAMI][t];
            s.floor_up = [SPRUCE, TATAMI, TATAMI, TATAMI, TATAMI][t];
            s.wet = [COBBLE, SPRUCE, SPRUCE, TILE_TEAL, TILE_TEAL][t];
            s.ceil = if t >= 2 { DARK_OAK } else { SPRUCE };
            s.lamp = PAPER_LANTERN;
            s.lamp_in = st(PAPER_LANTERN, 1);
            s.roofs = if t == 0 { [Roof::Steep; 3] } else { [Roof::Swept; 3] };
            s.eave = 2;
            s.fence = fence_of(if t >= 3 { RED_LACQUER } else { DARK_OAK });
            s.stair = DARK_OAK;
            s.path = GRAVEL;
            s.awning = if t >= 3 { pick(&mut r, &[AWNING_INDIGO, AWNING_RED]) } else { AWNING_INDIGO };
            s.sign = DARK_OAK;
        }
        DEEP => {
            s.win = [Win::Slit, Win::Cottage, Win::Grid, Win::Grid, Win::Sash][t];
            s.edge = if t >= 3 { Edge::Quoin } else { Edge::Log };
            s.cornice = t >= 2;
            s.shutter = if t == 1 { RUST_PLATE } else { AIR };
            s.door = [DOOR_OAK, DOOR_OAK, DOOR_STEEL, DOOR_DARK, DOOR_DARK][t];
            s.inner = [GREY_WOOD, SPRUCE, SPRUCE, PANEL_DARK, TEAK][t];
            s.floor = [GRAVEL, SPRUCE, STEEL_DARK, DARK_OAK, BLACK_MARBLE][t];
            s.wet = [COBBLE, COBBLE, TILE_WHITE, TILE_TEAL, TILE_MOSAIC][t];
            s.roofs = [Roof::Low, Roof::Gable, if t >= 2 { Roof::Barn } else { Roof::Shed }];
            s.fence = fence_of(SPRUCE);
            s.path = [GRAVEL, GRAVEL, COBBLE, PAVER_DARK, PAVER_DARK][t];
            s.awning = AWNING_OCHRE;
            s.sign = COPPER;
        }
        SALT => {
            s.win = [Win::Slit, Win::Cottage, Win::Cottage, Win::Sash, Win::Sash][t];
            s.edge = Edge::Log;
            s.shutter = [AIR, GREY_WOOD, OAK, AIR, AIR][t];
            s.door = [DOOR_OAK, DOOR_OAK, DOOR_GREEN, DOOR_GREEN, DOOR_GLASS][t];
            s.inner = [GREY_WOOD, GREY_WOOD, BIRCH, PLASTER_WHITE, TEAK][t];
            s.floor = [GREY_WOOD, GREY_WOOD, BIRCH, OAK, TEAK][t];
            s.wet = [GREY_WOOD, COBBLE, TILE_WHITE, TILE_TEAL, TILE_MOSAIC][t];
            s.roofs = [Roof::Shed, Roof::Gable, if t < 2 { Roof::Low } else { Roof::Hip }];
            s.fence = fence_of(GREY_WOOD);
            s.path = [SAND, GREY_WOOD, GRAVEL, PAVER, PAVER][t];
            s.awning = pick(&mut r, &[AWNING_INDIGO, AWNING_GREEN]);
            s.sign = GREY_WOOD;
        }
        OSSU => {
            s.win = [Win::Slit, Win::Slit, Win::Slit, Win::Lancet, Win::Lancet][t];
            s.glass = [AIR, BARS, LATTICE, LATTICE, STAINED][t];
            s.edge = if t >= 3 { Edge::Pilaster } else { Edge::None };
            s.cornice = t >= 1;
            s.door = [DOOR_OAK, DOOR_OAK, DOOR_DARK, DOOR_DARK, DOOR_DARK][t];
            s.inner = [SANDSTONE, SANDSTONE, PLASTER_CREAM, SANDSTONE_BRICK, SANDSTONE_GLYPH][t];
            s.floor = [SAND, SANDSTONE, SANDSTONE_BRICK, TILE_MOSAIC, MARBLE][t];
            s.floor_up = [SANDSTONE, SANDSTONE, SANDSTONE_BRICK, CARPET_RED, CARPET_RED][t];
            s.wet = [SANDSTONE, SANDSTONE, TILE_TEAL, TILE_TEAL, TILE_MOSAIC][t];
            s.ceil = if t >= 2 { SANDSTONE_BRICK } else { PALM_LOG };
            s.stair = SANDSTONE_BRICK;
            s.roofs = if t >= 3 { [Roof::Dome, Roof::Flat, Roof::Dome] } else { [Roof::Flat; 3] };
            s.fence = wall_of(SANDSTONE);
            s.path = [SAND, SANDSTONE, SANDSTONE, SANDSTONE_BRICK, PLAZA][t];
            s.awning = pick(&mut r, &[AWNING_OCHRE, AWNING_RED, AWNING_INDIGO]);
            s.sign = SANDSTONE_GLYPH;
        }
        _ => {
            s.win = Win::Slit;
            s.glass = BIO_MEMBRANE;
            s.edge = Edge::Buttress;
            s.door = DOOR_BIO;
            s.inner = BIO_SINEW;
            s.floor = BIO_GRATE;
            s.floor_up = BIO_PLATE;
            s.wet = BIO_GRATE;
            s.ceil = BIO_RIB;
            s.stair = BIO_PLATE;
            s.lamp = BIO_SAC;
            s.lamp_in = st(BIO_SAC, shape::CEIL);
            s.roofs = [Roof::Vault, Roof::Spire, Roof::Vault];
            s.fence = st(BIO_BONE, shape::FENCE);
            s.path = BIO_SINEW;
            s.sign = BIO_TAG;
            s.awning = BIO_HIDE;
        }
    }
    super::face::kit(&mut s, look, &mut r);
    if look == ELDER {
        elder(&mut s, &mut r);
    }
    s
}

/// Any people's building, as the first people would have had it: black stone, green metal, gold in the
/// joints, and a light in it from somewhere.
fn elder(s: &mut Style, r: &mut Rng) {
    let mut pick = |v: &[Id]| v[r.below(v.len())];
    s.base = pick(&[OBSIDIAN, BASALT, OBSIDIAN]);
    s.wall = pick(&[BLACK_MARBLE, SLATE_ROCK, BASALT, BLACK_MARBLE]);
    s.upper = pick(&[s.wall, s.wall, HIERO, GLAZED_LAPIS]);
    s.gable = s.wall;
    s.frame = pick(&[GOTHIC_TRIM, VERDIGRIS, BONE_INLAY]);
    s.trim = pick(&[VERDIGRIS, GILT, VERDIGRIS]);
    s.roof = pick(&[VERDIGRIS, ROOF_PATINA, ROOF_SCALE]);
    s.glass = pick(&[GLASS_LANCET, GLASS_AMBER, MASHRAB]);
    s.shutter = AIR;
    s.floor = pick(&[TILE_STAR, BLACK_MARBLE, HERRING_STONE]);
    s.floor_up = BLACK_MARBLE;
    s.inner = pick(&[BONE_INLAY, BLACK_MARBLE, SLATE_ROCK]);
    s.ceil = pick(&[COFFER_BLUE, BLACK_MARBLE]);
    s.stair = BLACK_MARBLE;
    s.path = SLATE_ROCK;
    s.lamp = st(CRYSTAL_BLUE, shape::POST);
    s.lamp_in = st(CRYSTAL_GREEN, shape::CEIL);
    s.fence = st(BLACK_MARBLE, shape::WALL);
    s.awning = VERDIGRIS;
}

fn pick_win(r: &mut Rng, v: &[Win]) -> Win {
    v[r.below(v.len())]
}

/// Name of a culture as its own people say it.
pub const PEOPLES: [&str; 10] = [
    "Hearthvale", "the Crownlands", "Meridian", "Kurogane", "Grauholt", "Yukimori", "the Deepworks", "the Saltmarch", "Ossuun", "the Husbandry",
];
