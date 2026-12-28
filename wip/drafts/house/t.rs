use bloom_core::civ::{canvas::*, own::kit::*, plan::Order, style::*};
use bloom_core::world::block::*;
use bloom_core::rng::Rng;
use glam::Vec3;
fn main() {
    let o = Order { arch: 299, culture: METRO, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
    let mut r = Rng::new(5);
    let s = style_as(o.culture, 2, 0, 3);
    let mut k = Work::new(&o, &s, 33, 37, &mut r);
    k.sheet(60, 52);
    k.fill((0, -52, 0), (32, 0, 36), CONCRETE_DARK);
    println!("{} {}", k.w, k.c.b.len());
    let _ = Vec3::ZERO;
}
