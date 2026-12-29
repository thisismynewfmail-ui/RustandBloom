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
use std::sync::Arc; use world::block::*;
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let k = bloom_core::save::Keeper::new(&a[0]); let card = k.card().unwrap(); let map = Arc::new(bloom_core::world::map::Map::of(card.seed, card.version)); let land = k.land(map, &|_, _| {}).unwrap();
 let pts: Vec<Vec<f32>> = a[1..].iter().map(|s| s.split(',').map(|q| q.parse().unwrap()).collect()).collect();
 for (t, w) in land.towns.iter().enumerate() { for (i, l) in w.lots.iter().enumerate().filter(|(_, l)| [299u16, 301].contains(&l.order.arch)) { let s = l.stand; let (ww, dd) = s.span();
  for p in &pts { if p[0] >= s.x as f32 && p[2] >= s.z as f32 && p[0] < (s.x + ww) as f32 && p[2] < (s.z + dd) as f32 {
   let n = (l.order.arch == 301) as u8; let (x, z) = s.uncell(p[0].floor() as i32, p[2].floor() as i32); let y = p[1].floor() as i32 - s.y;
   let o = civ::plan::Order { arch: l.order.arch, culture: l.order.culture, tier: l.order.tier, seed: l.order.seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None }; let q = civ::plan::build(&o);
   println!("{t}/{i} {} rot {} entry {:?} (own {:?}): {p:?} is {x} {y} {z}", ["metro", "kuro"][n as usize], s.rot, l.entry, s.uncell(l.entry[0], l.entry[2]));
   for yy in y - 2..=y + 2 { let b = q.c.get(x, yy, z); println!("   {yy}: {}", if b == civ::canvas::KEEP { "keep".into() } else { format!("{}/{}", BLOCKS[id(b) as usize].name, meta(b)) }); }
  } } } } }
