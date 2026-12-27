//! Animals: bones, a skin drawn over them, and a hide painted for each one from what it inherited.
//!
//! `book.rs` has a page for every kind: numbers and colours. `four.rs`, `wing.rs` and `odd.rs` make
//! bodies of the numbers, `horn.rs` what is worn on the head and neck, `shop.rs` is what they are all
//! put together with, and `pelt.rs` paints. How a body stands and moves is in `anim/beast.rs`.
//!
//! A kind has one mesh, whoever it belongs to: what only the grown, or only the males, have hangs on a
//! bone of its own and is drawn in by the others. So all of a kind on the screen can be drawn at once.

pub mod book;
pub mod four;
pub mod horn;
pub mod odd;
pub mod pelt;
pub mod shop;
pub mod wing;

use crate::genome::Coat;
use crate::life::beast::KINDS;
use book::Plan;
use glam::Vec3;
pub use pelt::{Look, Skin};
use shop::{Cut, Shop};
use std::sync::OnceLock;

/// A leg, as the animator wants it: which bones, and where its joints are at rest.
#[derive(Clone, Copy, Debug, Default)]
pub struct Leg {
    pub up: u8,
    pub low: u8,
    pub foot: u8,
    /// what it hangs on
    pub root: u8,
    pub hip: Vec3,
    pub knee: Vec3,
    pub ankle: Vec3,
    pub front: bool,
    /// -1 left, 1 right
    pub side: f32,
    /// the way the middle joint gives
    pub bend: Vec3,
}

/// Which bone is what.
#[derive(Clone, Debug)]
pub enum Form {
    Four(four::FourForm),
    Bird(wing::BirdForm),
    Fish(odd::FishForm),
    Snake(odd::SnakeForm),
    Bug(odd::BugForm),
    Swarm(odd::SwarmForm),
    Jelly(odd::JellyForm),
    Snail(odd::SnailForm),
}

pub struct Body {
    pub cut: Cut,
    pub form: Form,
    /// size of the head
    pub skull: [f32; 3],
    /// from the middle of it to the furthest point, metres
    pub reach: f32,
}
impl Shop {
    pub(super) fn into_body(self, form: Form) -> Body {
        let cut = self.done();
        let reach = cut.faces.iter().flat_map(|f| f.v.iter().map(|v| v.p.length())).fold(0.0, f32::max) / 32.0;
        Body { cut, form, skull: [1.0; 3], reach }
    }
}

/// No kind has more bones than there is room for on a row of the sheet they are sent on.
pub const BONES: usize = 60;

fn make(k: u8) -> Option<Body> {
    let mut b = match book::entry(k).0 {
        Plan::Four(q) => { let mut b = four::build(&q); b.skull = q.skull; b }
        Plan::Bird(q) => { let mut b = wing::build(&q); b.skull = q.skull; b }
        Plan::Fish(q) => odd::fish(&q),
        Plan::Snake(q) => { let mut b = odd::snake(&q); b.skull = q.head; b }
        Plan::Bug(q) => { let mut b = odd::bug(&q); b.skull = q.head; b }
        Plan::Swarm(q) => odd::swarm(&q),
        Plan::Jelly(f, w, l) => odd::jelly(f, w, l),
        Plan::Snail(f, l, w, s) => odd::snail(f, l, w, s),
        Plan::Machine => return None,
    };
    b.cut.faces.shrink_to_fit();
    Some(b)
}

/// The body of a kind, made the first time anybody asks. None for what is made of iron.
pub fn body(k: u8) -> Option<&'static Body> {
    static ALL: OnceLock<Vec<OnceLock<Option<Body>>>> = OnceLock::new();
    ALL.get_or_init(|| KINDS.iter().map(|_| OnceLock::new()).collect()).get(k as usize)?.get_or_init(|| make(k)).as_ref()
}

/// The hide of one of them.
pub fn skin(k: u8, coat: &Coat, look: &Look) -> Option<Skin> {
    let b = body(k)?;
    let (_, p) = book::entry(k);
    Some(pelt::paint(&b.cut, &b.form, b.skull, &p, coat, look))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::{Genome, Population, BEAST};
    use crate::life::beast::*;
    use crate::rng::Rng;

    #[test]
    fn every_animal_has_a_body_that_stands() {
        let t = std::time::Instant::now();
        let mut most = (0, 0, 0);
        for (i, q) in KINDS.iter().enumerate().filter(|k| !k.1.machine) {
            let b = body(i as u8).unwrap_or_else(|| panic!("{} has no body", q.name));
            let all = || b.cut.faces.iter().flat_map(|f| f.v.iter().map(|v| v.p));
            let (lo, hi) = all().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, p| (a.0.min(p), a.1.max(p)));
            assert!(all().all(|p| p.is_finite()), "{}", q.name);
            assert!(b.cut.bones.len() <= BONES, "{} has {} bones", q.name, b.cut.bones.len());
            assert!(b.cut.bones.iter().enumerate().all(|(i, k)| (k.up as usize) <= i), "{}: a bone hangs on one that comes later", q.name);
            assert!(b.cut.w <= 1024 && b.cut.h <= 1024, "{} wants a hide of {}x{}", q.name, b.cut.w, b.cut.h);
            for f in &b.cut.faces {
                assert!(f.n.is_finite(), "{}", q.name);
                for v in &f.v {
                    assert!((v.b[0] as usize) < b.cut.bones.len() && (v.b[1] as usize) < b.cut.bones.len(), "{}: {:?}", q.name, v.b);
                    assert!(v.uv.x > -0.01 && v.uv.y > -0.01 && v.uv.x < b.cut.w as f32 + 0.01 && v.uv.y < b.cut.h as f32 + 0.01, "{}: {:?} on {}x{}, {:?}", q.name, v.uv, b.cut.w, b.cut.h, f.reg);
                }
            }
            if q.fly == 0.0 && nature(i as u8).way == nature::Way::Foot {
                let low = b.cut.faces.iter().find(|f| f.v.iter().any(|v| v.p.y == lo.y)).map(|f| (f.reg, f.v[0].b, f.v[0].p));
                assert!(lo.y.abs() < 1.4, "{} stands at {}: {low:?}", q.name, lo.y);
                let long = (hi.z - lo.z) / 32.0;
                assert!((0.6..2.6).contains(&(long / q.size[2])), "{} is {long:.2} m long, not {}", q.name, q.size[2]);
            }
            most = (most.0.max(b.cut.faces.len()), most.1.max(b.cut.w * b.cut.h), most.2.max(b.cut.bones.len()));
        }
        eprintln!("{} bodies in {:?}; at most {} faces, {} texels of hide, {} bones", KINDS.len(), t.elapsed(), most.0, most.1, most.2);
    }

    #[test]
    fn hides_follow_the_genes_and_the_same_beast_has_the_same_hide_twice() {
        let mut r = Rng::new(4);
        let t = std::time::Instant::now();
        let mut n = 0;
        for (i, q) in KINDS.iter().enumerate().filter(|k| !k.1.machine) {
            let c = Coat::of(&Genome::founder(&BEAST, &Population::default(), true, &mut r));
            let l = Look { male: true, age: 1, seed: 7, ..Default::default() };
            let a = skin(i as u8, &c, &l).expect("a hide");
            assert_eq!(a.px.len(), (a.w * a.h * 4) as usize);
            assert!(a.px.chunks(4).any(|p| p[3] > 200), "{} is not there", q.name);
            if i % 5 == 0 {
                assert_eq!(a.px, skin(i as u8, &c, &l).expect("again").px, "{}", q.name);
            }
            n += 1;
        }
        eprintln!("{n} hides in {:?}", t.elapsed());
        // a lioness is not a lion, and neither is a cub
        let g = Coat::of(&Genome::founder(&BEAST, &Population::default(), true, &mut r));
        let there = |male: bool, age: u8| skin(LION, &g, &Look { male, age, seed: 1, ..Default::default() }).expect("a lion").px.chunks(4).filter(|p| p[3] > 200).count();
        assert!(there(true, 1) > there(false, 1) + 500 && there(true, 1) > there(true, 0) + 500 && there(true, 1) == there(true, 2));
        // two horses are not one horse
        let two: Vec<Vec<u8>> = (0..2).map(|k| skin(HORSE, &Coat::of(&Genome::founder(&BEAST, &Population::default(), true, &mut r)), &Look { seed: k, age: 1, ..Default::default() }).expect("a horse").px).collect();
        assert_ne!(two[0], two[1]);
    }
}
