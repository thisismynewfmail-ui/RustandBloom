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
use world::block::*; use civ::canvas::KEEP; use world::props::DEFS; use life::space::prop_box; use std::collections::{BTreeSet, VecDeque};
fn main() { for n in 0..2u8 {
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); let c = &p.c;
 let furn: Vec<[f32; 6]> = c.props.iter().filter(|q| DEFS[q.kind as usize].solid && (0.0..2.0).contains(&q.pos[1])).map(prop_box).collect();
 let block = |x: i32, z: i32| (1..=3).all(|y| { let s = c.get(x, y, z); matches!(s, AIR | KEEP) || passable(s) && fast()[id(s) as usize].kind != Kind::Door });
 let under = |x: i32, z: i32| furn.iter().any(|b| x as f32 + 0.95 > b[0] && (x as f32 + 0.05) < b[3] && z as f32 + 0.95 > b[2] && (z as f32 + 0.05) < b[5]);
 let free = |x: i32, z: i32| x >= 0 && z >= 0 && x < c.w && z < c.d && block(x, z) && !under(x, z);
 let mut seen = BTreeSet::new(); let mut open: VecDeque<(i32, i32)> = (0..c.w).filter(|x| free(*x, 0)).map(|x| (x, 0)).collect();
 while let Some((x, z)) = open.pop_front() { for (a, b) in DIR { if free(x + a, z + b) && seen.insert((x + a, z + b)) { open.push_back((x + a, z + b)); } } }
 for r in c.rooms.iter().filter(|r| r.kind == "intake" || r.kind == "scrapyard" || r.kind == "partsyard") { println!("{} {:?}", r.kind, (r.x0, r.z0, r.x1, r.z1, r.y)); }
 println!("   {}", (0..c.w).map(|x| char::from_digit((x % 10) as u32, 10).unwrap()).collect::<String>());
 for z in 0..14 { println!("{z:02} {}", (0..c.w).map(|x| if seen.contains(&(x, z)) { '.' } else if free(x, z) { 'o' } else if !block(x, z) { let s = c.get(x, 1, z); if s != KEEP && fast()[id(s) as usize].kind == Kind::Door { 'D' } else if matches!(s, AIR | KEEP) || passable(s) { '^' } else { '#' } } else { 'f' }).collect::<String>()); }
} }
