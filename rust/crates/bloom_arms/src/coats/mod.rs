//! What each maker paints with, one file to a maker: the materials that are only theirs, how each of their finishes is mixed
//! (`finish.rs` has the list), the book of patterns they lay over a weapon that has been paid for, and the marks they stamp
//! on it. So one of them can be painted anew without touching the others.

// (what every one of them needs; not every one of them needs all of it)
#[allow(unused_imports)]
pub(crate) use crate::dice::Dice;
pub(crate) use crate::look::*;
pub(crate) use crate::mark::Stamp;
pub(crate) use crate::paint::{Mat, Weave};
#[allow(unused_imports)]
pub(crate) use crate::parts::Slot;
#[allow(unused_imports)]
pub(crate) use crate::skin::{self, Ink, Skin, Spot, ACCENT, BLADE, DARK, METAL, TRIM, WOOD, WRAP};
use crate::maker::Maker;

/// Materials that are only this maker's. They go into a module of their own, `mats`, which `look.rs` hands on to everybody.
macro_rules! mats {
    ($($(#[$doc:meta])* $id:ident $name:literal $ramp:expr $(, $f:ident($v:expr))*;)*) => {
        pub mod mats {
            use super::*;
            $($(#[$doc])* pub const $id: Mat = Mat::new($ramp)$(.$f($v))*;)*
            /// All of them by name, for sheets and tests.
            pub const MATS: &[(&str, Mat)] = &[$(($name, $id)),*];
        }
        #[allow(unused_imports)]
        pub use mats::*;
    };
}

pub mod hob;
pub mod verrier;
pub mod union;
pub mod quietline;
pub mod raijin;
pub mod eisenbart;
pub mod shirakawa;
pub mod cinderlock;
pub mod wrackham;
pub mod sethar;
pub mod gutter;
pub mod tarnish;
pub mod visitor;
pub mod husbandry;
pub mod elder;
pub mod nobody;
pub mod works;
/// blades, whoever makes them
pub mod steel;

/// A page of a pattern book.
pub struct Page {
    /// what it is called in the shop
    pub name: &'static str,
    pub weight: f32,
    /// the least grade it is found on
    pub least: u8,
    /// drawn in what this weapon is made of already, as a rule
    pub skin: fn(&Look, &mut Dice) -> Skin,
}
/// What a maker has for whoever asks.
pub struct Coat {
    pub book: &'static [Page],
    pub marks: &'static [Stamp],
    /// how many of a hundred weapons have something laid over them, by grade
    pub laid: [u8; 6],
    /// and how many have a mark that can be read
    pub marked: [u8; 6],
}
/// How it is with somebody who does not think much of patterns.
pub const PLAINLY: Coat = Coat { book: &[], marks: &[], laid: [6, 14, 34, 62, 88, 0], marked: [10, 34, 48, 60, 72, 0] };

pub fn of(m: Maker) -> &'static Coat {
    match m {
        Maker::Hob => &hob::COAT,
        Maker::Verrier => &verrier::COAT,
        Maker::Union => &union::COAT,
        Maker::Quietline => &quietline::COAT,
        Maker::Raijin => &raijin::COAT,
        Maker::Eisenbart => &eisenbart::COAT,
        Maker::Shirakawa => &shirakawa::COAT,
        Maker::Cinderlock => &cinderlock::COAT,
        Maker::Wrackham => &wrackham::COAT,
        Maker::Sethar => &sethar::COAT,
        Maker::Gutter => &gutter::COAT,
        Maker::Tarnish => &tarnish::COAT,
        Maker::Visitor => &visitor::COAT,
        Maker::Husbandry => &husbandry::COAT,
        Maker::Elder => &elder::COAT,
        Maker::Nobody => &nobody::COAT,
        Maker::Works => &works::COAT,
    }
}
/// Those of one maker, by the name of its file.
pub fn by_name(maker: &str) -> &'static [(&'static str, Mat)] {
    match maker {
        "hob" => hob::mats::MATS,
        "verrier" => verrier::mats::MATS,
        "union" => union::mats::MATS,
        "quietline" => quietline::mats::MATS,
        "raijin" => raijin::mats::MATS,
        "eisenbart" => eisenbart::mats::MATS,
        "shirakawa" => shirakawa::mats::MATS,
        "cinderlock" => cinderlock::mats::MATS,
        "wrackham" => wrackham::mats::MATS,
        "sethar" => sethar::mats::MATS,
        "gutter" => gutter::mats::MATS,
        "tarnish" => tarnish::mats::MATS,
        "visitor" => visitor::mats::MATS,
        "husbandry" => husbandry::mats::MATS,
        "elder" => elder::mats::MATS,
        "nobody" => nobody::mats::MATS,
        "works" => works::mats::MATS,
        "steel" => steel::mats::MATS,
        _ => crate::look::MATS,
    }
}
/// Every material there is, by name.
pub fn mats() -> impl Iterator<Item = &'static (&'static str, Mat)> {
    [
        crate::look::MATS,
        hob::mats::MATS, verrier::mats::MATS, union::mats::MATS, quietline::mats::MATS, raijin::mats::MATS, eisenbart::mats::MATS, shirakawa::mats::MATS, cinderlock::mats::MATS, wrackham::mats::MATS, sethar::mats::MATS, gutter::mats::MATS, tarnish::mats::MATS, visitor::mats::MATS, husbandry::mats::MATS, elder::mats::MATS, nobody::mats::MATS, works::mats::MATS,
        steel::mats::MATS,
    ].into_iter().flatten()
}
