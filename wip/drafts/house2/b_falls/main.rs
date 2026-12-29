#![allow(warnings)]
//! The drawing of the house as it stands in my copy, with everything else out of the ready-made core: its own tests (rustc --test), and whatever program is called for at the end.
pub mod life { pub use bloom_core::life::*; pub mod space; }
pub use bloom_core::{anim, body, color, crew, droid, genome, ledger, mood, noise, rng, sound, time, world};
pub mod civ {
    pub use bloom_core::civ::*;
    pub mod ways;
    pub mod plan {
        pub use bloom_core::civ::plan::*;
        use bloom_core::civ::style::style_as;
        pub fn build(o: &Order) -> Plan {
            let kuro = o.arch == bloom_core::civ::own::machina::RECLAIM_YARD;
            let h = crate::civ::own::mill::numbers::house(kuro as u8);
            let mut r = crate::rng::Rng::new(o.seed ^ (o.arch as u64) << 40 ^ (o.culture as u64) << 52).fork("body");
            let st = style_as(o.culture, o.tier, o.look, r.next_u64());
            let mut k = bloom_core::civ::own::kit::Work::new(o, &st, h.w, h.d, &mut r);
            crate::civ::own::mill::draw(&mut k, h);
            let (mut c, bulk, storeys) = (std::mem::replace(&mut k.c, bloom_core::civ::canvas::Canvas::new(1, 1, 1, 1)), std::mem::take(&mut k.bulk), k.storeys);
            crate::civ::ways::open_up(&mut c);
            Plan { order: *o, c, bulk, storeys }
        }
    }
    pub mod own {
        pub use bloom_core::civ::own::*;
        pub mod mill;
        pub mod machina {
            pub use bloom_core::civ::own::machina::*;
            pub mod tests {
                use crate::civ::canvas::KEEP;
                use crate::civ::plan::Plan;
                use crate::world::block::STONE;
                pub fn lit(q: &Plan) -> impl Fn(i32, i32, i32) -> [u8; 4] {
                    use crate::world::chunk::{ix, ColRef, Column};
                    const UP: i32 = 56;
                    let v: Vec<ColRef> = (0..16).map(|i| {
                        let (cx, cz) = (i % 4 - 1, i / 4 - 1);
                        let mut c = Column::empty(cx, cz);
                        for z in 0..32 { for x in 0..32 {
                            for y in 0..=UP { c.set(x, y, z, STONE); }
                            for y in -q.c.below..q.c.h { let s = q.c.get(cx * 32 + x, y, cz * 32 + z); if s != KEEP { c.set(x, UP + y, z, s); } }
                        } }
                        c.rebuild_top();
                        std::sync::Arc::new(parking_lot::RwLock::new(c))
                    }).collect();
                    let l: Vec<_> = (0..4).map(|i| crate::world::light::solve(&std::array::from_fn(|k| v[(i / 2 + k / 3) * 4 + i % 2 + k % 3].clone()), &mut Default::default())).collect();
                    move |x, y, z| { let v = l[((z >> 5) * 2 + (x >> 5)) as usize][((UP + y) >> 5) as usize].get(ix(x & 31, UP + y, z & 31)); [8, 4, 0, 12].map(|s| (v >> s & 15) as u8) }
                }
            }
        }
    }
}
use civ::own::mill::{numbers::house, layout};
use world::block::*;
use civ::canvas::KEEP;
fn main() {
    // where somebody steps off, by height and how deep
    for n in 0..2u8 {
        let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
        let p = civ::plan::build(&o);
        let w = civ::ways::Walk::of(&p.c);
        let v = w.falls(&p.c, 1.4);
        let mut m = std::collections::BTreeMap::new();
        for ((x, y, z), d) in &v { m.entry(*y).or_insert(vec![]).push((*x, *z, *d as i32)); }
        println!("=== {n}: {}", v.len());
        for (y, l) in m { println!("feet {y}: {}", l.len()); if std::env::args().any(|a| a == "map") {
            for z in 0..p.c.d { let s: String = (0..p.c.w).map(|x| { let a = p.c.get(x, y, z); let b = p.c.get(x, y - 1, z); if l.iter().any(|q| q.0 == x && q.1 == z) { '!' } else if a != KEEP && !passable(a) { if full_opaque(a) { '#' } else { '+' } } else if b == KEEP || passable(b) { ' ' } else { if w.near(x, y, z) { '.' } else { ',' } } }).collect(); println!("{z:02} {s}"); } } }
    }
}
