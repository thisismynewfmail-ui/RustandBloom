//! What a nest is made of. Hardly any of it was ever forged: it has been grown, spat out and left to set, and where there is metal in it something has grown round that.
//!
//! The works of the towns live between the orange of a fire and black. This lives between black that is wet, bone, and three lights that no fire has: the yellow green that comes out of
//! the slits in the walls, the red of whatever looks at one, and the violet of the thing in the roof.

use crate::paint::{Ramp, Stuff, Weave};
pub use crate::stuff::{BONE, BONE_RIBS, BRASS, GLASS, GULLET, HIDE, HOSE, LAMP_COLD, OIL, ROD, SINEW, SINEW_DARK, STEEL};

const CHITIN_: Ramp = [0x090B0C, 0x12171A, 0x1E272B, 0x2F3C41, 0x486067, 0x7C9AA0];
const BROWN: Ramp = [0x120D0B, 0x221815, 0x382822, 0x543E35, 0x775C4F, 0xA58877];
const PALE_: Ramp = [0x3B2E33, 0x5C494D, 0x806A69, 0xA48E87, 0xC5B2A7, 0xE2D5C8];
const BRUISE: Ramp = [0x33262C, 0x51393F, 0x745557, 0x957370, 0xB39388, 0xD0B6A8];
const RAW: Ramp = [0x1E0C10, 0x38141A, 0x57222A, 0x7B383B, 0x9F5652, 0xC47F74];
const RESIN_: Ramp = [0x0C0D08, 0x191A10, 0x2A2C1A, 0x434526, 0x64673A, 0x969A5E];
const AMBERS: Ramp = [0x1E1004, 0x3A2008, 0x60380E, 0x8E5818, 0xBE8028, 0xE8B050];
const VIOLETS: Ramp = [0x130A1C, 0x241232, 0x3B1E52, 0x583075, 0x7C4A9D, 0xAB78C8];
const BRONZE_: Ramp = [0x14100B, 0x251D13, 0x3A2E1D, 0x55452B, 0x75613D, 0xA08A5A];
const VERDI: Ramp = [0x101A16, 0x1B2C25, 0x2A4438, 0x3F624F, 0x5C866D, 0x86AF94];
const GREENS: Ramp = [0x0B1A03, 0x1F4207, 0x427E0E, 0x7ABF1C, 0xB9F23E, 0xEEFFB8];
const REDS: Ramp = [0x2A0103, 0x620406, 0xA40A0B, 0xE41A12, 0xFF5230, 0xFFB39A];
const RUNES: Ramp = [0x2A0A3E, 0x5A1C86, 0x9238D0, 0xC46AF6, 0xE6A8FF, 0xFBE6FF];
const TEALS: Ramp = [0x03201C, 0x064840, 0x0E8474, 0x22C4A8, 0x6CF0D6, 0xD2FFF4];
/// What is grown there to be worn: it was never meant to look like anything.
const SHIFT: Ramp = [0x20282A, 0x2E393A, 0x3E4C4A, 0x52625C, 0x6A7A70, 0x8A9888];
const LINEN: Ramp = [0x5E5A52, 0x7E7A70, 0x9C988D, 0xB8B4A8, 0xCFCBC0, 0xE6E3DA];

macro_rules! stuffs {
    ($($(#[$doc:meta])* $id:ident $name:literal = $e:expr;)*) => {
        $($(#[$doc])* pub const $id: Stuff = $e;)*
        /// Every one of them by name, for sheets and for tests.
        pub const ALL: &[(&str, Stuff)] = &[$(($name, $id)),*];
    };
}
stuffs! {
    /// What they themselves are covered in, and what is over every machine: black, and wet.
    CHITIN "chitin" = Stuff::new(CHITIN_, Weave::Cast).into(BROWN, 0.22, 9.0).run(0.15).polish(0.9).edge(1.5).grain(0.7);
    /// The same in plates that lie over one another.
    SCALES "scales" = Stuff::new(CHITIN_, Weave::Scale).into(BROWN, 0.18, 7.0).run(0.1).polish(0.85).edge(1.2);
    /// And brown, where it is old.
    HUSK "husk" = Stuff::new(BROWN, Weave::Cast).into(CHITIN_, 0.24, 8.0).run(0.3).polish(0.6).edge(1.1);
    RIBBED "ribbed chitin" = Stuff::new(CHITIN_, Weave::Ribs(4)).into(BROWN, 0.16, 7.0).polish(0.8).edge(1.0);
    RINGED "ringed chitin" = Stuff::new(CHITIN_, Weave::Rings(4)).into(BROWN, 0.16, 7.0).polish(0.8).edge(0.6);
    /// Skin that no sun has been on, and that is too large for whoever has it on.
    PALE "pale hide" = Stuff::new(PALE_, Weave::Bone).into(BRUISE, 0.26, 4.0).run(0.1).polish(0.35).edge(0.7).grain(1.1);
    /// The same in folds.
    FOLDS "folded hide" = Stuff::new(PALE_, Weave::Rings(5)).into(BRUISE, 0.24, 4.0).run(0.1).polish(0.35).edge(0.4).grain(1.2);
    /// What is under that.
    RAWHIDE "raw" = Stuff::new(RAW, Weave::Cast).into(BRUISE, 0.20, 5.0).run(0.3).polish(0.85).edge(1.0).grain(1.1);
    TENDON "tendon" = Stuff::new(RAW, Weave::Sinew).run(0.1).polish(0.75).edge(0.6);
    /// Black cable, as thick as an arm, or as thin as a finger.
    CABLE "cable" = Stuff::new(CHITIN_, Weave::Sinew).run(0.0).polish(0.8).edge(0.8);
    /// Spat out, and set. It holds everything here together.
    RESIN "resin" = Stuff::new(RESIN_, Weave::Cast).into(BROWN, 0.26, 8.0).run(0.6).polish(0.95).edge(1.4).grain(1.2);
    WEB "web" = Stuff::new(RESIN_, Weave::Nest).into(BROWN, 0.2, 5.0).run(0.4).polish(0.8).edge(0.7);
    /// The same when there is a light behind it.
    AMBER "amber resin" = Stuff::new(AMBERS, Weave::Cast).into(RESIN_, 0.24, 6.0).run(0.4).polish(1.0).edge(1.6).glow(0.0);
    /// Of the thing in the roof.
    VIOLET "violet" = Stuff::new(VIOLETS, Weave::Cast).into(CHITIN_, 0.24, 8.0).run(0.2).polish(0.85).edge(1.2);
    VIOLET_RINGS "violet rings" = Stuff::new(VIOLETS, Weave::Rings(5)).into(CHITIN_, 0.2, 7.0).polish(0.8).edge(0.8);
    /// Metal that was here before they were, or that they have brought from wherever that is. There is a pattern in it.
    BRONZE "old bronze" = Stuff::new(BRONZE_, Weave::Cast).into(VERDI, 0.22, 7.0).run(0.4).polish(0.6).edge(1.3);
    BRONZE_RIBS "ribbed bronze" = Stuff::new(BRONZE_, Weave::Ribs(5)).into(VERDI, 0.18, 6.0).run(0.3).polish(0.6).edge(1.0);
    /// What comes out of the slits in the walls.
    SLIT "green light" = Stuff::new(GREENS, Weave::Cast).glow(0.95).run(0.0).grain(0.3).edge(0.0);
    /// What looks at one.
    GLARE "red light" = Stuff::new(REDS, Weave::Cast).glow(1.0).run(0.0).grain(0.2).edge(0.0);
    RUNE "violet light" = Stuff::new(RUNES, Weave::Cast).glow(1.0).run(0.0).grain(0.3).edge(0.0);
    /// What holds somebody by the wrists.
    HOLD "held light" = Stuff::new(TEALS, Weave::Cast).glow(1.0).run(0.0).grain(0.3).edge(0.0);
    LETTERS "letters of light" = Stuff::new(TEALS, Weave::Screen).glow(0.85).run(0.0).edge(0.0);
    LETTERS_GREEN "green letters" = Stuff::new(GREENS, Weave::Screen).glow(0.85).run(0.0).edge(0.0);
    /// What everybody has on who has been brought here. (And what of somebody has their own colour is painted in this, and in the one after it.)
    SMOCK "smock" = Stuff::new(SHIFT, Weave::Strap).run(0.4).polish(0.0).edge(0.3).grain(0.6);
    OWN "of theirs" = Stuff::new(LINEN, Weave::Cast).run(0.0).polish(0.1).edge(0.2).grain(0.5);
}

/// Light in one of three colours, or none.
pub const GLOWS: [Stuff; 4] = [SLIT, GLARE, RUNE, HOLD];
