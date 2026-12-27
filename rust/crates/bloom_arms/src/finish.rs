//! Finishes: what a maker makes things of, and in what colours.

use crate::class::Class;
use crate::dice::Dice;
use crate::look::*;
use crate::maker::Maker;
use crate::mods;
use crate::paint::Weave;
use crate::parts::Mods;

pub struct Finish {
    /// what it is called on a card; never changes
    pub id: &'static str,
    pub maker: Maker,
    pub weight: f32,
    /// the least grade it is found on
    pub least: u8,
    /// the materials; the dice are for whatever may differ from one to the next
    pub look: fn(&mut Dice) -> Look,
    pub mods: Mods,
}

pub fn no(id: &str) -> Option<u16> {
    FINISHES.iter().position(|f| f.id == id).map(|i| i as u16)
}
pub fn pick(maker: Maker, _class: Class, grade: u8, d: &mut Dice) -> u16 {
    let w: Vec<f32> = FINISHES.iter().map(|f| if f.maker == maker && f.least <= grade { f.weight } else { 0.0 }).collect();
    d.weighted(&w) as u16
}

macro_rules! finishes {
    ($($id:literal $m:ident $w:literal $least:literal ($($f:ident $v:literal),*) $look:expr;)*) => {
        /// (Saved by place: add at the end.)
        pub static FINISHES: &[Finish] = &[$(Finish { id: $id, maker: Maker::$m, weight: $w, least: $least, mods: mods!($($f $v),*), look: $look }),*];
    };
}
finishes! {
    "red brass" Cinderlock 1.0 0 () |_| Look { metal: IRON, dark: PITCH.toned(1.15, 1.1), trim: BRASS, wood: REDWOOD, wrap: CHEQUER, blade: EDGE_DARK, accent: STEEL, glow: LAMP };
    "black iron" Gutter 1.0 0 () |_| Look { metal: GUNMETAL, dark: PITCH.toned(1.2, 1.0), trim: BRONZE, wood: WALNUT.toned(0.9, 1.0), wrap: CHEQUER, blade: EDGE, accent: STEEL, glow: LAMP };
    "parkerised" Union 1.0 0 () |_| Look { metal: GUNMETAL, dark: PITCH, trim: STEEL, wood: WALNUT, wrap: PLASTIC.weave(Weave::Check), blade: EDGE, accent: BRONZE, glow: LAMP };
    "smithy grey" Hob 1.0 0 () |_| Look { metal: STEEL, dark: IRON, trim: STEEL.toned(0.8, 1.0), wood: WALNUT, wrap: LEATHER, blade: EDGE, accent: BRASS, glow: LAMP };
    "case and gilt" Verrier 1.0 0 () |_| Look { metal: PITCH, dark: PITCH, trim: GOLD, wood: WALNUT, wrap: CHEQUER, blade: SILVER, accent: RAY, glow: LAMP };
    "khaki" Quietline 1.0 0 () |_| Look { metal: KHAKI, dark: RUBBER, trim: SLATE, wood: SLATE, wrap: SLATE, blade: EDGE, accent: GOLD, glow: LAMP };
    "coil works" Raijin 1.0 0 () |_| Look { metal: KHAKI, dark: RUBBER, trim: COIL, wood: SLATE, wrap: SLATE, blade: SILVER, accent: VIOLET, glow: WHITE_ARC };
    "mourning black" Eisenbart 1.0 0 () |_| Look { metal: PITCH, dark: PITCH.toned(0.8, 1.0), trim: SILVER, wood: WALNUT.toned(0.6, 0.6), wrap: LEATHER.toned(0.45, 0.5), blade: SILVER, accent: LACQUER, glow: RED_EYE };
    "red lacquer" Shirakawa 1.0 0 () |_| Look { metal: PITCH, dark: PITCH, trim: GOLD, wood: LACQUER, wrap: CORD, blade: FOLDED, accent: RAY, glow: LAMP };
    "salt-worn" Wrackham 1.0 0 () |_| Look { metal: VERDIGRIS, dark: IRON, trim: BRASS, wood: DRIFT, wrap: CORD, blade: EDGE_RUST, accent: BONE, glow: LAMP };
    "sun gold" Sethar 1.0 0 () |_| Look { metal: GOLD, dark: PITCH, trim: ALIEN_CYAN.glow(0.0), wood: ASH, wrap: LEATHER, blade: GOLD, accent: LACQUER, glow: LAMP };
    "tarnish" Tarnish 1.0 0 () |_| Look { metal: COPPER, dark: IRON, trim: COPPER, wood: PURPLE.toned(0.7, 0.7), wrap: PURPLE.toned(0.7, 0.7), blade: EDGE_RUST, accent: PURPLE, glow: LAMP };
    "red shell" Visitor 1.0 0 () |_| Look { metal: ALIEN_RED, dark: PITCH, trim: ALIEN_GOLD, wood: ALIEN_RED, wrap: TAPE, blade: STARGLASS, accent: ALIEN_CYAN, glow: TANK };
    "green bronze" Husbandry 1.0 0 () |_| Look { metal: VERDIGRIS, dark: PITCH, trim: STEEL, wood: LEATHER, wrap: LEATHER, blade: BONE, accent: FLESH, glow: MARROW };
    "black stone" Elder 1.0 0 () |_| Look { metal: PITCH.toned(0.8, 0.3), dark: PITCH.toned(0.6, 0.3), trim: ALIEN_GOLD, wood: PITCH.toned(0.9, 0.3), wrap: BONE, blade: PITCH.toned(1.3, 0.2), accent: ALIEN_GOLD, glow: VIOLET };
    "as found" Nobody 1.0 0 () |_| Look { metal: RUST, dark: IRON, trim: RUST, wood: DRIFT, wrap: CORD, blade: EDGE_RUST, accent: TAPE, glow: LAMP };
}
