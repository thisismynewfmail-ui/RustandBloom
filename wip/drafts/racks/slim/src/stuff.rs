//! What machines are made of. A name to a stuff, so that one can say `HOSE` and get the same hose everywhere.
//!
//! The whole works lives between two colours: the orange of the fire and the black of what stands in front of it. So most of
//! this is dark, a little green or blue where no fire comes, and only what is hot, what warns, and what was once somebody has a colour.

use crate::paint::{Ramp, Stuff, Weave, DARK_RUST, HOT, RUST};

const BLACK: Ramp = [0x121113, 0x1C1B1D, 0x29282B, 0x39373A, 0x4C494B, 0x646061];
const IRON_: Ramp = [0x1D1C1E, 0x2B2A2C, 0x3D3B3C, 0x524F4E, 0x6A6664, 0x878280];
const STEEL_: Ramp = [0x33363A, 0x4A4E53, 0x656A6F, 0x82878B, 0xA2A7AA, 0xC8CCCD];
const BONE_: Ramp = [0x39332B, 0x564D40, 0x776B58, 0x988A72, 0xB7A98E, 0xD6CAB0];
const RUBBER_: Ramp = [0x100F11, 0x191719, 0x242224, 0x312E30, 0x413D3E, 0x575251];
const FLESHY: Ramp = [0x22161A, 0x342126, 0x4A3036, 0x634248, 0x7E575B, 0x9C7272];
const COPPER_: Ramp = [0x2E170F, 0x4C2616, 0x70391F, 0x97522D, 0xBC7242, 0xDE9C66];
const VERDIGRIS: Ramp = [0x182420, 0x243A33, 0x345248, 0x48705F, 0x628E79, 0x86AE97];
const BRASS_: Ramp = [0x30230F, 0x4E3A17, 0x715623, 0x957634, 0xBA984C, 0xDDC077];
const YELLOW: Ramp = [0x5C3F0C, 0x7D560D, 0xA07010, 0xC28C16, 0xDCA824, 0xF0C64A];
const SHELL_: Ramp = [0x7E7A74, 0x9A968F, 0xB4B0A9, 0xCAC7C0, 0xD9D6D5, 0xEEECEA];
const CREAM: Ramp = [0x54503F, 0x757058, 0x969073, 0xB3AD8E, 0xCDC8A9, 0xE4E0C6];
const GREEN: Ramp = [0x1A2620, 0x27382E, 0x384E40, 0x4C6755, 0x65826D, 0x86A28B];
const OXBLOOD: Ramp = [0x260C0B, 0x3C1210, 0x561A16, 0x73241E, 0x923329, 0xB24B3C];
const HIDE_: Ramp = [0x20150F, 0x332117, 0x4A3122, 0x644430, 0x815B42, 0xA0775A];
const BRICK_: Ramp = [0x2C1A14, 0x44271C, 0x613827, 0x804C35, 0x9F6447, 0xBC825F];
const GLASS_: Ramp = [0x0C1412, 0x14231F, 0x1E3831, 0x2C5248, 0x427467, 0x74A898];
const OIL_: Ramp = [0x08080A, 0x0F0E11, 0x18161A, 0x242126, 0x363238, 0x5C565E];
const PHOSPHOR: Ramp = [0x03110A, 0x06331A, 0x0B6A34, 0x18A452, 0x44DA7C, 0xB4FFC8];
const AMBER_: Ramp = [0x2A1200, 0x5C2A02, 0x9C4C06, 0xD8780E, 0xFFA82C, 0xFFDC8A];
const RED_: Ramp = [0x2A0203, 0x5E0507, 0x9C0C0D, 0xDA1A14, 0xFF4A2E, 0xFFA88C];
const COLD: Ramp = [0x0A1A2A, 0x123450, 0x1E5C84, 0x3A8CBC, 0x74C0E4, 0xD4F2FF];

macro_rules! stuffs {
    ($($(#[$doc:meta])* $id:ident $name:literal = $e:expr;)*) => {
        $($(#[$doc])* pub const $id: Stuff = $e;)*
        /// Every one of them by name, for sheets and for tests.
        pub const ALL: &[(&str, Stuff)] = &[$(($name, $id)),*];
    };
}
stuffs! {
    /// What most of it is cast from.
    BLACK_IRON "black iron" = Stuff::new(BLACK, Weave::Cast).into(DARK_RUST, 0.20, 11.0).run(0.4);
    IRON "iron" = Stuff::new(IRON_, Weave::Cast).into(DARK_RUST, 0.24, 9.0);
    /// Boiler plate, riveted.
    PLATE "plate" = Stuff::new(IRON_, Weave::Plate(24)).into(DARK_RUST, 0.30, 12.0).run(0.6);
    PLATE_DARK "dark plate" = Stuff::new(BLACK, Weave::Plate(20)).into(DARK_RUST, 0.24, 11.0).run(0.6);
    /// Plate that has stood in the wet for as long as anybody remembers.
    PLATE_RUST "rusted plate" = Stuff::new(DARK_RUST, Weave::Plate(24)).into(RUST, 0.36, 13.0).run(0.8);
    RUSTED "rust" = Stuff::new(DARK_RUST, Weave::Cast).into(RUST, 0.38, 12.0).run(0.6);
    /// Pale paint over boiler plate, most of it gone.
    TANK "tank" = Stuff::new(CREAM, Weave::Plate(32)).into(RUST, 0.40, 17.0).run(0.8).soot(-0.35);
    STEEL "steel" = Stuff::new(STEEL_, Weave::Brushed).into(DARK_RUST, 0.08, 5.0).polish(0.75).edge(1.0);
    /// What cuts.
    BLADE "blade" = Stuff::new(STEEL_, Weave::Brushed).polish(0.95).edge(1.6).run(0.1);
    /// A piston: wet with oil, and as bright as anything here.
    ROD "rod" = Stuff::new(STEEL_, Weave::Ribs(5)).polish(1.0).run(0.0).grain(0.4);
    /// Castings the colour of old bone. Nobody asked for that; the sand they are cast in makes it so.
    BONE "bone" = Stuff::new(BONE_, Weave::Bone).into(DARK_RUST, 0.14, 7.0).run(0.5).polish(0.25);
    /// The same, in rings: a windpipe.
    GULLET "gullet" = Stuff::new(BONE_, Weave::Rings(4)).into(DARK_RUST, 0.16, 7.0).polish(0.25);
    BONE_RIBS "bone ribs" = Stuff::new(BONE_, Weave::Ribs(4)).into(DARK_RUST, 0.15, 7.0).polish(0.25);
    /// Hose, ribbed, black, wet.
    HOSE "hose" = Stuff::new(RUBBER_, Weave::Rings(3)).run(0.0).polish(0.45).edge(0.2).grain(0.5);
    RUBBER "rubber" = Stuff::new(RUBBER_, Weave::Cast).run(0.3).polish(0.2).grain(0.6);
    /// A conveyor's belt.
    BELT "belt" = Stuff::new(RUBBER_, Weave::Rings(8)).run(0.0).polish(0.15).into(DARK_RUST, 0.18, 6.0);
    /// Cables in a bundle, as tendons lie.
    SINEW "sinew" = Stuff::new(FLESHY, Weave::Sinew).run(0.2).polish(0.5);
    SINEW_DARK "dark sinew" = Stuff::new(BLACK, Weave::Sinew).run(0.2).polish(0.5);
    NEST "wires" = Stuff::new(COPPER_, Weave::Nest).into(OXBLOOD, 0.3, 4.0).polish(0.4);
    COPPER "copper" = Stuff::new(COPPER_, Weave::Brushed).into(VERDIGRIS, 0.16, 7.0).polish(0.6);
    COPPER_PIPE "copper pipe" = Stuff::new(COPPER_, Weave::Cast).into(VERDIGRIS, 0.24, 6.0).polish(0.55);
    COIL "coil" = Stuff::new(COPPER_, Weave::Coil).polish(0.6).run(0.0);
    BRASS "brass" = Stuff::new(BRASS_, Weave::Brushed).into(VERDIGRIS, 0.12, 5.0).polish(0.7);
    HAZARD "hazard" = Stuff::new(YELLOW, Weave::Hazard(6)).into(BLACK, 0.34, 6.0).run(0.6);
    WARNING "warning yellow" = Stuff::new(YELLOW, Weave::Enamel).into(DARK_RUST, 0.22, 6.0).run(0.7);
    /// The colour an android comes out of the works in.
    SHELL "shell" = Stuff::new(SHELL_, Weave::Enamel).into(IRON_, 0.05, 4.0).run(0.1).polish(0.35).grain(0.4);
    /// The enamel of kitchens, clinics and scales.
    ENAMEL "enamel" = Stuff::new(CREAM, Weave::Enamel).into(RUST, 0.17, 5.0).run(0.6).polish(0.4);
    ENAMEL_GREEN "green enamel" = Stuff::new(GREEN, Weave::Enamel).into(RUST, 0.18, 6.0).run(0.6).polish(0.4);
    ENAMEL_RED "red enamel" = Stuff::new(OXBLOOD, Weave::Enamel).into(IRON_, 0.18, 5.0).run(0.5).polish(0.4);
    TREAD "tread" = Stuff::new(IRON_, Weave::Tread).into(DARK_RUST, 0.18, 8.0).polish(0.5);
    GRATE "grate" = Stuff::new(IRON_, Weave::Grate(4)).into(DARK_RUST, 0.26, 5.0);
    GRILLE "grille" = Stuff::new(BLACK, Weave::Grate(3)).into(DARK_RUST, 0.30, 5.0);
    NETTING "netting" = Stuff::new(IRON_, Weave::Links(6)).into(DARK_RUST, 0.26, 5.0);
    SLATS "slats" = Stuff::new(IRON_, Weave::Slats).into(DARK_RUST, 0.20, 7.0);
    FIREBRICK "firebrick" = Stuff::new(BRICK_, Weave::Brick).into(BLACK, 0.22, 9.0).soot(-0.7);
    SOOTED "sooted iron" = Stuff::new(IRON_, Weave::Plate(28)).into(DARK_RUST, 0.26, 10.0).soot(-0.8);
    HIDE "hide" = Stuff::new(HIDE_, Weave::Strap).run(0.2).polish(0.2);
    WEBBING "webbing" = Stuff::new(YELLOW, Weave::Strap).into(BLACK, 0.2, 4.0).run(0.5).polish(0.05);
    GLASS "glass" = Stuff::new(GLASS_, Weave::Cast).run(0.0).polish(1.0).edge(1.8).grain(0.5);
    /// Oil that has not finished running.
    OIL "oil" = Stuff::new(OIL_, Weave::Cast).run(0.0).polish(1.0).grain(1.1);
    MOLTEN "molten" = Stuff::new(HOT, Weave::Molten).glow(1.0).run(0.0).polish(0.0).edge(0.0);
    /// Red hot, and holding its shape.
    EMBER "ember" = Stuff::new([0x7A1404, 0xA82206, 0xD23A08, 0xF05C10, 0xFF8826, 0xFFC060], Weave::Cast).glow(0.8).run(0.0).polish(0.0).edge(0.0);
    SCREEN "screen" = Stuff::new(PHOSPHOR, Weave::Screen).glow(0.8).run(0.0).edge(0.0);
    SCREEN_AMBER "amber screen" = Stuff::new(AMBER_, Weave::Screen).glow(0.8).run(0.0).edge(0.0);
    LAMP_AMBER "amber lamp" = Stuff::new(AMBER_, Weave::Cast).glow(0.9).run(0.0).grain(0.3).edge(0.0);
    LAMP_RED "red lamp" = Stuff::new(RED_, Weave::Cast).glow(0.9).run(0.0).grain(0.3).edge(0.0);
    LAMP_GREEN "green lamp" = Stuff::new(PHOSPHOR, Weave::Cast).glow(0.8).run(0.0).grain(0.3).edge(0.0);
    LAMP_COLD "cold lamp" = Stuff::new(COLD, Weave::Cast).glow(0.9).run(0.0).grain(0.3).edge(0.0);
    ARC "arc" = Stuff::new([0x3A6CFF, 0x5C96FF, 0x8CBCFF, 0xB8DAFF, 0xDCEEFF, 0xFFFFFF], Weave::Cast).glow(1.0).run(0.0).edge(0.0);
}

