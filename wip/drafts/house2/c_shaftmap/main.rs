#![allow(warnings)]
//! The drawing of the house as it stands in my copy, with everything else out of the ready-made core: its own tests (rustc --test), and whatever program is called for at the end.
pub mod life { pub use bloom_core::life::*; pub mod space; }
pub use bloom_core::{anim, body, color, crew, droid, genome, ledger, mood, noise, rng, sound, time};
pub mod world { pub use bloom_core::world::*; pub mod block; pub mod tex; }
/// A block the ready-made core does not know yet, as one that lets as much light through.
pub fn known(s: u16) -> u16 { use world::block::*; if s == u16::MAX || (id(s) as usize) < bloom_core::world::block::COUNT { s } else if fast()[id(s) as usize].kind == Kind::Mat { st(STEEL_DARK, meta(s)) } else { st(GRATE, meta(s)) } }
pub mod lay;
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
                            for y in -q.c.below..q.c.h { let s = q.c.get(cx * 32 + x, y, cz * 32 + z); if s != KEEP { c.set(x, UP + y, z, crate::known(s)); } }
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
fn main() { use civ::own::mill::*; for n in 0..2u8 { let h = numbers::house(n); let full = course::busy(n); let (top, low) = (h.lid - 4, h.decks.last().unwrap() - 6);
 println!("house {n}: shaft {:?}, how many heights between {low} and {top} something goes by", h.sh);
 for z in h.sh.1..=h.sh.3 { let s: String = (h.sh.0..=h.sh.2).map(|x| { let k = (low..=top).filter(|y| full.contains(&glam::IVec3::new(x, *y, z))).count(); if k == 0 { " .".into() } else { format!("{:2}", k.min(99)) } }).collect(); println!("{z:02} {s}"); }
 if n == 0 { for y in (low..=top).rev() { let v: Vec<(i32, i32)> = (17..=21).flat_map(|z| (13..=19).map(move |x| (x, z))).filter(|(x, z)| full.contains(&glam::IVec3::new(*x, y, *z))).collect(); if !v.is_empty() { println!("  y {y}: {v:?}"); } } }
 for w in &course::layout(n).ways { let m = (w.track.long() / 0.3).ceil() as i32; let (mid_x, mid_z) = ((h.sh.0 + h.sh.2 + 1) as f32 * 0.5, (h.sh.1 + h.sh.3 + 1) as f32 * 0.5); let hit: Vec<_> = (0..=m).map(|i| w.track.at(w.track.long() * i as f32 / m as f32).0).filter(|p| p.y > low as f32 && (p.x - mid_x).abs() < 3.0 && (p.z - mid_z).abs() < 3.6).collect(); if let (Some(a), Some(b)) = (hit.first(), hit.last()) { println!("  {} {:?} {a:.1} .. {b:.1}", w.id, w.kind); } } } }
