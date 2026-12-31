//! What hangs from somebody and swings: a ponytail, a braid, the ends of a sash, a cape, an earring.
//!
//! A strand is a row of links hung from a place on the head, the chest or the hips, each from the end of the one above. How it is worn when nothing pulls at it, and how much of that it
//! keeps, is written down here as it is made; how it swings is a matter of whoever moves them (`anim::strand`).

use crate::body::skeleton::{B, LINKS};
use glam::Vec3;

/// What a strand is kept out of.
pub mod keep {
    pub const HEAD: u8 = 1;
    pub const BACK: u8 = 2;
    pub const ARMS: u8 = 4;
    pub const LEGS: u8 = 8;
    pub const CHEST: u8 = 16;
}

/// How something hangs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hang {
    /// how much it holds its shape, 0..1; the same of its first link, when that is held by a ribbon
    pub stiff: f32,
    pub root: f32,
    pub drag: f32,
    pub weight: f32,
    /// what it is kept out of (`keep`), and how thick it is itself, in squares
    pub keep: u8,
    pub thick: f32,
    /// it hangs down somebody's back: out of that it comes backwards; and it never slips off to one side
    pub back: bool,
    pub flat: bool,
}
impl Default for Hang {
    fn default() -> Hang {
        Hang { stiff: 0.2, root: 0.0, drag: 0.1, weight: 1.0, keep: 0, thick: 0.35, back: false, flat: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Strand {
    /// the bone it hangs from, its own first one, and how many of them there are
    pub from: B,
    pub first: B,
    /// where it is fastened, texels from the ground between their feet
    pub at: Vec3,
    /// each of its links: which way it goes, and how far, texels
    pub links: Vec<Vec3>,
    pub how: Hang,
}
impl Strand {
    /// Its bones, and where each of them is when nothing pulls at it.
    pub fn rest(&self) -> impl Iterator<Item = (B, Vec3)> + '_ {
        let mut at = self.at;
        self.links.iter().enumerate().map(move |(i, l)| {
            let q = (B::from_index(self.first.i() + i), at);
            at += *l;
            q
        })
    }
}

/// Bones for links, as long as there are any. There is a row of them for the head, one for the chest and one for the hips.
#[derive(Clone, Copy, Debug, Default)]
pub struct Row([usize; 3]);
impl Row {
    /// So many together, hanging from that. Nothing, when there are not so many left.
    pub fn take(&mut self, from: B, n: usize) -> Option<B> {
        let k = match from { B::Head => 0, B::Chest => 1, _ => 2 };
        let (first, all) = LINKS[k];
        if self.0[k] + n > all { return None; }
        let b = B::from_index(first.i() + self.0[k]);
        self.0[k] += n;
        Some(b)
    }
}
