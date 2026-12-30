//! The two of them among all the kinds of building there are: a line each in the table (`civ/own/mod.rs`), and who has one. A capital of the modern peoples has the great one in place of the works that every town has; nobody
//! else ever builds one, however many live there.

use crate::civ::arch::Arch;
use crate::civ::own::machina::{RECLAIM_YARD, RECYCLER};
use crate::civ::own::{own, Work};
use crate::civ::shell::Front;
use crate::civ::style::{KURO, METRO};

own! {
    crate::civ::own::ossu::since::END, METRO;
    GREAT_WORKS "great reclamation works" Works (92, 92) (92, 92) (2, 2) (0, 4) "one:scrapyard", "labourer*2,foreman,guard", "", RECYCLER (60_000, 1) Outer municipal;
    GREAT_YARD "great reclamation yard" Works (92, 92) (92, 92) (3, 3) (0, 4) "one:scrapyard", "labourer*2,foreman,guard", "", RECYCLER (60_000, 1) Outer black;
}
/// The table as it stands: the second is Kurogane's, and both of them have a door with the hours on it.
pub const LINES: [Arch; SIZE] = {
    let mut v = TABLE;
    v[(GREAT_YARD - GREAT_WORKS) as usize].who = 1 << KURO;
    let mut n = 0;
    while n < SIZE {
        v[n].front = Front::Shop;
        n += 1;
    }
    v
};
fn municipal(k: &mut Work) {
    super::draw(k, 2);
}
fn black(k: &mut Work) {
    super::draw(k, 3);
}

/// Is it one of these two?
pub fn is_great(a: u16) -> bool {
    matches!(a, GREAT_WORKS | GREAT_YARD)
}
/// Which of the four houses that is where they are taken apart (`mill/numbers.rs`): 0 and 1 stand in the towns, 2 and 3 are the great ones, and the odd ones are black.
pub fn house_of(a: u16) -> u8 {
    match a { RECLAIM_YARD => 1, GREAT_WORKS => 2, GREAT_YARD => 3, _ => 0 }
}
/// The one that a people has in its capital, if it has any.
pub fn of(who: u8) -> Option<u16> {
    match who { METRO => Some(GREAT_WORKS), KURO => Some(GREAT_YARD), _ => None }
}
/// Do the capitals have them? Not before everything in them runs: until then only where somebody asks for it to look at it.
pub fn stand() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| std::env::var_os("BLOOM_GREAT").is_some())
}
