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
// at kuro|metro x y z [r]: everything near a place that somebody could knock against: blocks, furniture, machines and ways
use civ::own::mill::{numbers::house, layout}; use world::block::*; use civ::canvas::KEEP;
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let v: Vec<f32> = a[1..].iter().map(|q| q.parse().unwrap()).collect(); let r = v.get(3).copied().unwrap_or(1.5);
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); let at = glam::Vec3::new(v[0], v[1], v[2]);
 for q in &p.c.props { let b = life::space::prop_box(q); if b[0] < at.x + r && b[3] > at.x - r && b[2] < at.z + r && b[5] > at.z - r && b[1] < at.y + 3.2 && b[4] > at.y - 0.5 { println!("thing: {} {b:.2?} solid {}", world::props::DEFS[q.kind as usize].name, world::props::DEFS[q.kind as usize].solid); } }
 for b in civ::own::mill::course::solid(n).iter().filter(|b| b[0] < at.x + r && b[3] > at.x - r && b[2] < at.z + r && b[5] > at.z - r && b[1] < at.y + 3.2 && b[4] > at.y - 0.5) { println!("solid: {b:.2?}"); }
 for y in (at.y.floor() as i32 - 1..=at.y.floor() as i32 + 4).rev() { for z in (at.z - r).floor() as i32..=(at.z + r).floor() as i32 { let s: Vec<String> = ((at.x - r).floor() as i32..=(at.x + r).floor() as i32).map(|x| { let s = p.c.get(x, y, z); if s == KEEP || s == AIR { "-".into() } else { format!("{}/{}", BLOCKS[id(s) as usize].name, meta(s)) } }).collect(); if s.iter().any(|q| q != "-") { println!("y {y} z {z}: {}", s.join(" | ")); } } }
 let l = layout(n); for w in &l.ways { let long = w.track.long(); let m = (long / 0.2).ceil() as i32; if (0..=m).any(|i| { let q = w.track.at(long * i as f32 / m as f32).0; (q.x - at.x).abs() < r && (q.z - at.z).abs() < r && q.y > at.y - 0.5 && q.y < at.y + 3.4 }) { println!("way: {}", w.id); } }
 let _ = house(n); }
