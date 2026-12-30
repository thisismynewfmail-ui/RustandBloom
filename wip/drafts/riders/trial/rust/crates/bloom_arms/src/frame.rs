//! What hands, eyes and accountants have to know of a weapon, without the picture of it. Worked out
//! once for each piece and kept.

use crate::class::Class;
use crate::dice::Dice;
use crate::kit::{Bone, Joint, Points};
use crate::maker::Maker;
use crate::mech::Works;
use crate::model;
use crate::piece::{Piece, Weapon};
use glam::{Affine3A, Vec3};
use rustc_hash::FxHashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// How many are kept before all of them are thrown out and begun again.
const MOST: usize = 24_000;

/// Where everything on it is, in its own texels (48 to the metre), the middle of the fist that has the grip at
/// the origin: the muzzle toward -Z and the sky toward +Y, or, for what is swung, the tip toward +Y and the
/// edge toward -Z.
#[derive(Clone, Debug)]
pub struct Frame {
    pub weapon: Arc<Weapon>,
    pub works: Works,
    pub at: Points,
    pub joints: Vec<Joint>,
    /// the box it fits in
    pub lo: Vec3,
    pub hi: Vec3,
}
impl Frame {
    pub fn moved(&self, bone: Bone, share: &dyn Fn(Bone) -> (f32, f32)) -> Affine3A {
        model::moved(&self.joints, bone, share)
    }
    /// Its greatest length, metres.
    pub fn long(&self) -> f32 {
        (self.hi - self.lo).max_element() / 48.0
    }
}

struct Kept<T>(OnceLock<Mutex<FxHashMap<Piece, Arc<T>>>>);
impl<T> Kept<T> {
    fn get(&'static self, p: &Piece, make: impl FnOnce() -> T) -> Arc<T> {
        let m = self.0.get_or_init(Default::default);
        if let Some(v) = m.lock().unwrap_or_else(|e| e.into_inner()).get(p) {
            return v.clone();
        }
        // (made with the door open: two may make the same one, and then one of them is thrown away)
        let v = Arc::new(make());
        let mut m = m.lock().unwrap_or_else(|e| e.into_inner());
        if m.len() >= MOST {
            m.clear();
        }
        m.entry(*p).or_insert(v).clone()
    }
}
static FACTS: Kept<Weapon> = Kept(OnceLock::new());
static FRAMES: Kept<Frame> = Kept(OnceLock::new());

impl Piece {
    /// What it does and what it is worth.
    pub fn facts(&self) -> Arc<Weapon> {
        FACTS.get(self, || self.weapon())
    }
    /// And where to take hold of it.
    pub fn frame(&self) -> Arc<Frame> {
        FRAMES.get(self, || {
            let weapon = self.facts();
            if let Some(m) = crate::of::drawn(self) {
                let (lo, hi) = m.bounds();
                return Frame { works: Works::of(&weapon), weapon, at: m.at, joints: m.joints, lo, hi };
            }
            let (at, joints, lo, hi) = model::bare(self.build(), self.class.action() == crate::class::Action::Hand);
            Frame { works: Works::of(&weapon), weapon, at, joints, lo, hi }
        })
    }

    /// One of a kind about which nobody has said anything more: what comes out of a drawer, or out of a
    /// world made before anybody asked.
    pub fn plain(class: Class) -> Piece {
        static V: OnceLock<Vec<Piece>> = OnceLock::new();
        V.get_or_init(|| {
            Class::ALL.iter().map(|c| {
                // the arsenal makes what everybody has, the village smith the rest, and after them whoever is known for it
                let of = |m: &Maker| m.makes().iter().find(|k| k.0 == *c).map_or(0.0, |k| k.1);
                let by = [Maker::Union, Maker::Hob].into_iter().find(|m| of(m) >= 0.3).or_else(|| Maker::ALL.iter().copied().reduce(|a, b| if of(&b) > of(&a) { b } else { a })).unwrap_or(Maker::Nobody);
                Piece::forge(by, *c, 1, &mut Dice::new(0x5157 + *c as u64 * 7919))
            }).collect()
        })[class as usize]
    }
    /// The same weapon every time for the same number: for whoever owned one before weapons were anything in
    /// particular.
    pub fn of_number(class: Class, maker: Maker, grade: u8, n: u64) -> Piece {
        Piece::forge(maker, class, grade, &mut Dice::new(crate::dice::mix(n ^ 0x9E37_79B9_7F4A_7C15)))
    }
}
