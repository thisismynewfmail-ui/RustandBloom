//! What only one people builds.
//!
//! Everybody has bakeries. Only the Saltmarch has a chapel roofed with the ribs of a whale, and only
//! Kurogane buries its dead in a tower with a light for each of them. Every people has a file here with a
//! table of its own structures and the functions that draw them. A line of a table says what the structure
//! is, what it counts as when somebody asks what it is good for (`like`), how many people want one, and
//! where in a town it stands; the last word is the function that draws it with the tools in `kit`.

use super::arch::{Arch, PLAIN};
use super::plan::Order;
use super::special::Out;
use super::style::Style;
use crate::rng::Rng;

pub mod crown;
pub mod deep;
pub mod grau;
pub mod great;
pub mod hearth;
pub mod kit;
pub mod kuro;
pub mod machina;
pub mod metro;
pub mod mill;
pub mod nest;
pub mod ossu;
pub mod salt;
pub mod yuki;

pub use kit::Work;

/// Structures, one to a line: constant, name, category, width, depth, storeys, tiers, what the first
/// room is, staff, yard features; then what it is like, how many want it, where it stands, who draws it.
macro_rules! own {
    ($at:expr, $who:expr; $($id:ident $n:literal $cat:ident $w:tt $d:tt $f:tt $t:tt $g:literal, $staff:literal, $feat:literal, $like:ident $want:tt $site:ident $draw:ident;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(u16)]
        enum Ox { $($id,)* COUNT }
        $(#[allow(dead_code)] pub const $id: u16 = $at + Ox::$id as u16;)*
        pub const SIZE: usize = Ox::COUNT as usize;
        /// Where the next people's structures begin.
        pub const END: u16 = $at + SIZE as u16;
        pub const TABLE: [crate::civ::arch::Arch; SIZE] = [$(crate::civ::arch::Arch {
            name: $n, cat: crate::civ::arch::Cat::$cat, w: $w, d: $d, floors: $f, tier: $t, mass: &[crate::civ::arch::Mass::Special], front: crate::civ::shell::Front::Open, tall: 4,
            roof: None, ground: $g, upper: "", staff: $staff, feat: $feat, yard: (0, 0, 0), who: 1 << $who,
            own: Some(crate::civ::arch::Own { like: crate::civ::arch::$like, want: $want, site: crate::civ::arch::Site::$site, draw: $draw }),
        }),*];
    };
}
pub(crate) use own;

/// Where the numbers of the first people's structures begin.
pub const START: u16 = PLAIN as u16;
/// Everybody's, one after the other; and then, behind the last of them, what has come since.
pub const TABLES: [&[Arch]; 19] = [
    &hearth::TABLE, &crown::TABLE, &metro::TABLE, &kuro::TABLE, &grau::TABLE, &yuki::TABLE, &deep::TABLE, &salt::TABLE, &ossu::TABLE, &machina::LINES,
    &hearth::since::TABLE, &crown::since::TABLE, &metro::since::TABLE, &yuki::since::TABLE, &deep::since::TABLE, &salt::since::TABLE, &ossu::since::TABLE,
    &great::LINES,
    &nest::TABLE,
];
pub const COUNT: usize = nest::END as usize - PLAIN;

pub(super) fn raise(draw: fn(&mut Work), o: &Order, st: &Style, w: i32, d: i32, r: &mut Rng) -> Out {
    let mut k = Work::new(o, st, w, d, r);
    draw(&mut k);
    k.done()
}
