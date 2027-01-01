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
pub const TABLES: [&[Arch]; 19 + crate::civ::guild::marks::TABLES.len()] = [
    &hearth::TABLE, &crown::TABLE, &metro::TABLE, &kuro::TABLE, &grau::TABLE, &yuki::TABLE, &deep::TABLE, &salt::TABLE, &ossu::TABLE, &machina::LINES,
    &hearth::since::TABLE, &crown::since::TABLE, &metro::since::TABLE, &yuki::since::TABLE, &deep::since::TABLE, &salt::since::TABLE, &ossu::since::TABLE,
    &great::LINES,
    &nest::TABLE,
    // and after all of those, what each people has one of to a town (`guild::marks`)
    crate::civ::guild::marks::TABLES[0],
    crate::civ::guild::marks::TABLES[1],
    crate::civ::guild::marks::TABLES[2],
    crate::civ::guild::marks::TABLES[3],
    crate::civ::guild::marks::TABLES[4],
    crate::civ::guild::marks::TABLES[5],
    crate::civ::guild::marks::TABLES[6],
    crate::civ::guild::marks::TABLES[7],
    crate::civ::guild::marks::TABLES[8],
    crate::civ::guild::marks::TABLES[9],
];
pub const COUNT: usize = crate::civ::guild::marks::END as usize - PLAIN;

/// What of all this somebody would build who has to live with it, and pay for it: barns, markets, baths, stations, an opera. In worlds
/// that are laid out as towns are now (`civ::scheme`) nothing else of it is built, by anybody. The rest is there for the worlds in
/// which it stands already. (What was made for the machines, and the nests, go by rules of their own.)
const SOBER: &[&str] = &[
    "oast houses", "dovecote", "common ovens", "hill burrows", "maypole green", "bell of the counted", "mill of five sails", "bridge inn", "the Long Barrow",
    "carousel", "iron lift", "catacomb bar", "painters hive", "chapel of glass", "gaming boat", "palm house", "panorama", "the Iron Tower", "the Grand Opera",
    "lantern alley", "tower of lights", "shrine on the roof", "plug-in flats", "singing boxes", "market under the rails", "sunken garden", "parts exchange", "the Stack",
    "gibbet court", "flying library", "raven tower", "clock of the ages", "anatomist's theatre", "the Black Minster",
    "thousand gates", "outdoor springs", "cedar-ball brewery", "drum bridge garden", "wrestlers' ring", "silk house", "swordsmith's hammer", "ice house", "doll temple", "pier of lanterns", "lane of long houses",
    "fire-watch tower", "White Heron Castle", "the Seated Giant", "hall of petitions",
    "stamp mill", "beam engine house", "ore bridge", "powder magazine", "gasworks", "rescue station", "drift houses", "the Furnace Cathedral",
    "lifeboat station", "salt pans", "net towers", "houseboat row", "sea baths", "tide bell", "wreckers' yard", "the Pleasure Pier", "the Storm Wall", "prison hulk",
    "stepwell", "vaulted souk", "beehive houses", "pigeon tower", "tower of silence", "ice dome", "house of winds", "court of instruments", "the Carved Cliff",
];
/// Would anybody build that today? What everybody builds, always.
pub fn sober(a: u16) -> bool {
    use std::sync::OnceLock;
    static YES: OnceLock<Vec<bool>> = OnceLock::new();
    YES.get_or_init(|| super::arch::ARCHES.iter().enumerate().map(|(i, q)| q.own.is_none() || crate::civ::guild::marks::is_mark(i as u16) || SOBER.contains(&q.name) || machina::makes(i as u16) || machina::unmakes(i as u16) || great::is_great(i as u16) || nest::is_nest(i as u16)).collect())[a as usize]
}

/// May anybody put that up, in a world whose towns are laid out so (`Genesis::plans`)? What has been drawn since is for new worlds only, and there
/// nothing is built that nobody would have a use for.
pub fn allowed(plans: u8, a: u16) -> bool {
    if plans == 0 { !crate::civ::guild::marks::is_mark(a) } else { sober(a) }
}

pub(super) fn raise(draw: fn(&mut Work), o: &Order, st: &Style, w: i32, d: i32, r: &mut Rng) -> Out {
    let mut k = Work::new(o, st, w, d, r);
    draw(&mut k);
    k.done()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::arch::ARCHES;

    /// Whoever is on the list is a house somewhere; and nobody puts a television there again.
    #[test]
    fn nobody_builds_a_joke() {
        for n in SOBER {
            assert!(ARCHES.iter().any(|a| a.own.is_some() && a.name == *n), "nothing is called {n}");
        }
        for n in ["television house", "print hall", "white elephant", "laundromat", "moot lock-up", "cobra court", "divers' guild"] {
            let a = ARCHES.iter().position(|a| a.name == n).expect("it is there yet") as u16;
            assert!(!sober(a), "{n}");
        }
        assert!((0..PLAIN as u16).all(sober));
    }
}
