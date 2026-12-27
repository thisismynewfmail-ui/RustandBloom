//! What is in it: ordinary lead, or something that does more than make holes.

use crate::class::Harm;
use crate::look::*;
use crate::paint::Mat;
use serde::{Deserialize, Serialize};

macro_rules! loads {
    ($($(#[$doc:meta])* $id:ident $name:literal $word:literal $harm:expr, $mat:ident, [$($hue:literal)*], $share:literal;)*) => {
        /// (Saved by name.)
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[repr(u8)]
        pub enum Load { #[default] $($(#[$doc])* $id),* }
        impl Load {
            pub const ALL: &'static [Load] = &[$(Load::$id),*];
            pub fn name(self) -> &'static str { match self { $(Load::$id => $name),* } }
            /// as part of what the weapon is called
            pub fn word(self) -> &'static str { match self { $(Load::$id => $word),* } }
            /// what it does on top of what the weapon does anyway
            pub fn harm(self) -> Option<Harm> { match self { $(Load::$id => $harm),* } }
            pub fn mat(self) -> Mat { match self { $(Load::$id => $mat),* } }
            /// the colours it may shine in: light, and what is round it
            pub fn hues(self) -> &'static [u32] { match self { $(Load::$id => &[$($hue),*]),* } }
            /// how much of the harm is of its own kind
            pub fn share(self) -> f32 { match self { $(Load::$id => $share),* } }
        }
    };
}
loads! {
    Plain "ordinary" "" None, LAMP, [0xFFD890 0xFFC060 0xFFE8B0], 0.0;
    Spark "charged" "Galvanic" Some(Harm::Shock), WHITE_ARC, [0x9CD8FF 0xC0A0FF 0xF0FFFF 0x70FFE0], 0.45;
    Ember "incendiary" "Cinder" Some(Harm::Fire), LAVA, [0xFF8A30 0xFFB040 0xFF5A28 0x60A0FF], 0.45;
    Rime "freezing" "Hoar" Some(Harm::Cold), STARGLASS, [0xB0F0FF 0xD8F8FF 0x90C8FF], 0.40;
    Vitriol "corrosive" "Vitriol" Some(Harm::Acid), NEON_GREEN, [0xA8FF40 0xD0FF60 0x60F080], 0.40;
    Star "bright" "Star" Some(Harm::Plasma), TANK, [0x50F0F0 0xFF60C0 0x90FF70 0xFFE060 0xB080FF 0xFF5050], 0.60;
    Hum "ringing" "Humming" Some(Harm::Sonic), VIOLET, [0xD8C0FF 0xA0A0FF 0xFFC0E8], 0.45;
    Shove "heavy-handed" "Weighty" Some(Harm::Force), AMBER_EYE, [0xFFE090 0xFFB0A0 0xC0B0FF], 0.40;
    Sting "envenomed" "Nettle" Some(Harm::Toxin), NEON_GREEN, [0xC8E040 0x80C060 0xE0A0FF], 0.35;
    Burst "bursting" "Clap" Some(Harm::Blast), HOT, [0xFFC060 0xFF9040 0xFFF0C0], 0.45;
    Marrow "marrow-fed" "Marrow" Some(Harm::Toxin), MARROW, [0xFF6058 0xFF90A0 0xE04050], 0.40;
}
