//! Cuckoos, and the nests they sit in.
//!
//! They are not machines and not beasts. They think, talk, get tired of one another and are afraid of being found; and what they are here for is people. They want *lines*: what goes from a mother to her daughter
//! and has never been broken (`Genome::mt`). A line ends in a son, so what they carry off is women, grown ones, and nobody else; of a man they have a use for the face, and that they can copy without taking him along.
//! What is not wanted for its line any more, or has been read, is put to work. A nest has no fire, no wheel and no coal in it. It has people.
//!
//! * `kind.rs`: who is one ([`Cuckoo`]), and the face they have on ([`Mask`]).
//!
//! **Nobody under eighteen, nobody who is expecting a child, and nobody who was made.** Everything that takes anybody asks [`Society::has_a_line`], and what puts them into anything asks `may_be_held` (`life/fast.rs`)
//! as well. What is done to them there is work, and never anything else: whoever is in it keeps what they have on, or has the smock.

pub mod kind;
pub use kind::{Cuckoo, Mask};
pub use crate::body::cuckoo::Caste;

use super::person::{Id, Role};
use super::society::Society;

impl Society {
    /// Is that somebody they would take? A grown woman, alive, born, and not with a child under her heart; and not in their hands already, nor in anybody's else.
    pub fn has_a_line(&self, id: Id) -> bool {
        let p = self.p(id);
        id > super::person::PLAYER && p.alive() && !p.male && !p.made() && p.cuckoo.is_none() && p.adult(&self.clock) && p.expecting.is_none() && p.role != Role::Stock && p.fast.is_none()
    }
}
