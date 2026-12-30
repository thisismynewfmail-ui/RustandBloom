//! Out of whom a weapon has been made, so far as that is to be seen on it.
//!
//! A [`Piece`](crate::Piece) that comes out of the great works bears a number, and there is a page to that number, somewhere where weapons know nothing of it. What a gunsmith has to know of the page
//! is so little that it can be told them: which model, seven colours, how many holes, how good. Whoever is about to show such a piece tells it beforehand ([`tell`]); and whoever draws it finds it
//! under its number, on whatever thread they are.

use crate::look::{self, Look};
use crate::maker::Maker;
use crate::model::Model;
use crate::paint::{blend, tidy, tone, Mat};
use crate::piece::Piece;
use std::collections::BTreeMap;
use std::sync::{OnceLock, RwLock};

/// Plain numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Of {
    /// which of the five classes, and which of its models
    pub class: u8,
    pub model: u8,
    /// how often something went through it, and how good it is, 1 to 5
    pub holes: u8,
    pub grade: u8,
    /// the shell, the second coat, the edges; what is in the gaps; what glows; the hair, and the eyes
    pub shell: u32,
    pub second: u32,
    pub trim: u32,
    pub gaps: u32,
    pub glow: u32,
    pub hair: u32,
    pub iris: u32,
    /// out of the black house: steel for brass
    pub steel: bool,
    /// how many times nearer things are through that eye, in tenths; 0 is as through most of them
    pub glass: u8,
}

static KNOWN: RwLock<BTreeMap<u32, Of>> = RwLock::new(BTreeMap::new());
/// So many are kept in mind, those with the highest numbers.
const MOST: usize = 4000;

/// Number so and so has been made out of that one.
pub fn tell(no: u32, o: Of) {
    if no == 0 || KNOWN.read().is_ok_and(|k| k.get(&no) == Some(&o)) {
        return;
    }
    let Ok(mut k) = KNOWN.write() else { return };
    if k.len() >= MOST { k.pop_first(); }
    k.insert(no, o);
}
pub fn known(no: u32) -> Option<Of> {
    if no == 0 { return None }
    KNOWN.read().ok()?.get(&no).copied()
}
/// Whoever can draw such a weapon as it is, out of her own arm: nobody in here has ever seen one. (`bloom_core::life::wrought::trigger`.)
pub type Draws = fn(&Piece) -> Option<Model>;
static DRAWS: OnceLock<Draws> = OnceLock::new();
pub fn is_drawn_by(f: Draws) {
    let _ = DRAWS.set(f);
}
pub fn drawn(p: &Piece) -> Option<Model> {
    if p.maker != Maker::Works { return None }
    DRAWS.get().and_then(|f| f(p))
}
/// Another world has other numbers.
pub fn forget() {
    if let Ok(mut k) = KNOWN.write() { k.clear() }
}

/// Six steps of a colour.
fn paint(c: u32, sheen: f32) -> Mat {
    let r = [0.50f32, 0.66, 0.83, 1.0, 1.16, 1.32].map(|k| tone(c, k, if k > 1.0 { 0.94 } else { 1.0 }));
    Mat { sheen, ..Mat::new(tidy(r, sheen)) }
}
impl Of {
    /// Changes when it is to be seen.
    pub fn key(&self) -> u64 {
        [self.class as u64 | (self.model as u64) << 8 | (self.holes as u64) << 16 | (self.grade as u64) << 24 | (self.steel as u64) << 32 | (self.glass as u64) << 40, self.shell as u64 | (self.second as u64) << 32, self.trim as u64 | (self.gaps as u64) << 32, self.glow as u64 | (self.hair as u64) << 32, self.iris as u64]
            .into_iter()
            .fold(0x0F, |k, v| crate::dice::mix(k ^ v))
    }
    /// What it is made of then: the iron has something of the shell in it, fittings are in the second coat, cord is dyed like the hair, bone is as the shell was, and what glows are the eyes.
    pub fn laid_over(&self, l: Look) -> Look {
        Look {
            metal: l.metal.stained(self.shell, 0.08),
            trim: if self.steel { look::GREAT_PIN } else { l.trim },
            wrap: look::CORD.stained(self.hair, 0.88),
            blade: l.blade.stained(self.trim, 0.10),
            accent: paint(blend(self.shell, 0xD8CCB4, 0.45), 0.35),
            dark: l.dark.stained(self.gaps, 0.20),
            glow: paint(blend(self.iris, 0xFFF4DC, 0.45), 0.4).glow(0.85),
            ..l
        }
    }
}
