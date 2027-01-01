//! What one house hands on to the next.
//!
//! Nobody here draws a house from nothing. Whoever builds has seen houses, and builds what they have seen, a little
//! different: a window wider, a steeper roof, a wheel where there was a bellows. What is handed on is sixteen numbers of four
//! bits. A people has its own range of them, a town has come from that, a street from its town, a house from its street; and
//! when a house turns out well, the next ones in the street come from it (`life::council`). So the houses of one street are
//! cousins, two towns of a people are two families, and a town that has been let be for long enough has an architecture
//! that nobody designed.

use crate::civ::style::*;
use crate::rng::{hash, Rng};

/// The numbers themselves. The first of them says that there are any: nought is a house as they were drawn before.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Gene(pub u64);

/// What each of them is for. Each language of building reads them in its own way; what they have in common is this.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Of {
    /// what it is painted, or what stone it is
    Hue = 1,
    /// what its foot is of
    Stone,
    /// how close the piers stand
    Rhythm,
    Window,
    /// what sort of a roof
    Crown,
    Pitch,
    /// how the whole of it is heaped up
    Mass,
    /// how high for its place
    Tall,
    /// how much is done that need not be done
    Show,
    /// what one meets on the ground: an arcade, a porch, a step
    Foot,
    Corner,
    /// what looks out of it: dormers, oriels, balconies
    Eyes,
    /// what keeps it going
    Heart,
    /// how far the other machinery has got into it
    Graft,
    /// left or right, and whatever else is a whim
    Whim,
}
impl Of {
    pub const ALL: [Of; 15] = [Of::Hue, Of::Stone, Of::Rhythm, Of::Window, Of::Crown, Of::Pitch, Of::Mass, Of::Tall, Of::Show, Of::Foot, Of::Corner, Of::Eyes, Of::Heart, Of::Graft, Of::Whim];
}

impl Gene {
    pub fn get(self, k: Of) -> u8 {
        (self.0 >> (k as u32 * 4) & 15) as u8
    }
    pub fn with(self, k: Of, v: u8) -> Gene {
        let at = k as u32 * 4;
        Gene(self.0 & !(15 << at) | (v.min(15) as u64) << at | 1)
    }
    /// From nought to one.
    pub fn much(self, k: Of) -> f32 {
        self.get(k) as f32 / 15.0
    }
    /// One of so many.
    pub fn one(self, k: Of, n: usize) -> usize {
        self.get(k) as usize * n.max(1) / 16
    }
    pub fn pick<T: Copy>(self, k: Of, v: &[T]) -> T {
        v[self.one(k, v.len())]
    }
    /// A coin that always falls the same way for the same house: more than `p` of them say no.
    pub fn coin(self, salt: i64, p: f32) -> bool {
        (hash(self.0, &[salt]) >> 40) as f32 / 16_777_216.0 < p
    }

    /// A design such as these people would have who have never seen another: a people keeps to part of each range.
    pub fn of(people: u8, seed: u64) -> Gene {
        let mut r = Rng::new(hash(seed, &[0x9E4E, people as i64]));
        let mut g = Gene(1);
        for k in Of::ALL {
            let (lo, hi) = range(people, k);
            g = g.with(k, r.int(lo as i32, hi as i32) as u8);
        }
        g
    }
    /// A child of it. `stray`, from nought to one, is how far it falls from the tree.
    pub fn child(self, people: u8, stray: f32, r: &mut Rng) -> Gene {
        let mut g = self;
        for k in Of::ALL {
            let (lo, hi) = range(people, k);
            // (left or right is nobody's to hand on)
            let loose = if k == Of::Whim { 1.0 } else { stray };
            if r.chance(loose * 0.35) {
                g = g.with(k, r.int(lo as i32, hi as i32) as u8);
            } else if r.chance(loose) {
                g = g.with(k, (self.get(k) as i32 + r.int(-2, 2)).clamp(lo as i32, hi as i32) as u8);
            }
        }
        g
    }
    /// Somebody has lived in two towns.
    pub fn cross(self, o: Gene, r: &mut Rng) -> Gene {
        Of::ALL.iter().fold(self, |g, k| if r.chance(0.5) { g.with(*k, o.get(*k)) } else { g })
    }
    /// How unlike two of them are, from nought to one.
    pub fn apart(self, o: Gene) -> f32 {
        Of::ALL.iter().filter(|k| **k != Of::Whim).map(|k| (self.get(*k) as f32 - o.get(*k) as f32).abs() / 15.0).sum::<f32>() / (Of::ALL.len() - 1) as f32
    }
}

/// What part of each range a people keeps to. What is not said here is open.
fn range(people: u8, k: Of) -> (u8, u8) {
    match (people, k) {
        (HEARTH, Of::Pitch) => (6, 15),
        (GRAU, Of::Pitch | Of::Tall) => (8, 15),
        (GRAU, Of::Graft) => (3, 11),
        (CROWN, Of::Show) => (5, 15),
        (METRO | KURO, Of::Tall) => (3, 15),
        (KURO, Of::Show) => (6, 15),
        (DEEP | KURO, Of::Graft) => (2, 10),
        // (nobody is born with much of it: it comes with the ground, and with the years)
        (_, Of::Graft) => (0, 7),
        (YUKI, Of::Pitch) => (4, 12),
        (OSSU, Of::Tall) => (0, 9),
        _ => (0, 15),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_street_is_a_family() {
        let mut r = Rng::new(3);
        for people in 0..9u8 {
            let town = Gene::of(people, 77 + people as u64);
            assert!(town.0 & 15 == 1);
            let street: Vec<Gene> = (0..40).map(|_| town.child(people, 0.25, &mut r)).collect();
            let far = |v: &[Gene]| v.iter().map(|g| g.apart(town)).sum::<f32>() / v.len() as f32;
            let strangers: Vec<Gene> = (0..40).map(|i| Gene::of(people, 1000 + i)).collect();
            assert!(far(&street) * 2.0 < far(&strangers), "people {people}: {} and {}", far(&street), far(&strangers));
            // and hardly two houses in it are the same one
            assert!(street.iter().enumerate().filter(|(i, a)| street[..*i].contains(a)).count() < 3);
            for g in street {
                for k in Of::ALL {
                    let (lo, hi) = range(people, k);
                    assert!((lo..=hi).contains(&g.get(k)));
                    assert_eq!(g.with(k, 9).get(k), 9);
                }
                assert!(g.cross(strangers[0], &mut r).0 & 15 == 1);
            }
        }
    }
}
