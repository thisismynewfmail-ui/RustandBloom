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
// plan metro|kuro y0 y1: the ground floor from above, everything between two heights: # wall, x something goes by or stands there, o furniture, . free; and the floor itself (_ none, g grating)
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let v: Vec<i32> = a[1..].iter().map(|q| q.parse().unwrap()).collect(); let b = civ::own::mill::course::busy(n);
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); let h = civ::own::mill::numbers::house(n);
 let boxes: Vec<[f32; 6]> = p.c.props.iter().map(life::space::prop_box).collect();
 println!("   {}", (0..h.w).map(|x| char::from_digit((x / 10) as u32, 10).unwrap()).collect::<String>()); println!("   {}", (0..h.w).map(|x| char::from_digit((x % 10) as u32, 10).unwrap()).collect::<String>());
 for z in 0..h.d { println!("{z:02} {}", (0..h.w).map(|x| {
   let mut c = '.';
   let f = p.c.get(x, v[0] - 1, z);
   if f == civ::canvas::KEEP || !world::block::stand_height(f).is_some_and(|v| v >= 0.5) { c = '_' } else if world::block::meta(f) & 31 == world::block::shape::CEIL { c = 'g' }
   for q in &boxes { if q[0] < x as f32 + 0.95 && q[3] > x as f32 + 0.05 && q[2] < z as f32 + 0.95 && q[5] > z as f32 + 0.05 && q[1] < v[1] as f32 + 1.0 && q[4] > v[0] as f32 + 0.05 { c = 'o'; } }
   for y in v[0]..=v[1] { let s = p.c.get(x, y, z); if s != civ::canvas::KEEP && s != 0 && !world::block::passable(s) { if c != 'x' { c = '#' } } else if b.contains(&glam::IVec3::new(x, y, z)) { c = 'x' } }
   c }).collect::<String>()); }
 if a.len() > 3 { for (i, q) in p.c.props.iter().enumerate() { let q0 = boxes[i]; if q0[1] < 5.0 && q0[4] > 0.5 { println!("prop {} at {:?} box {:?}", world::props::DEFS[q.kind as usize].name, q.pos, q0); } } 
   let l = civ::own::mill::course::layout(n);
   for w in &l.ways { let pts = w.track.points(); let near: Vec<_> = pts.iter().filter(|p| p.y > 0.2 && p.y < 6.0).collect(); if !near.is_empty() { let lo = near.iter().fold(glam::Vec3::splat(1e9), |a, b| a.min(**b)); let hi = near.iter().fold(glam::Vec3::splat(-1e9), |a, b| a.max(**b)); println!("way {} {:?}: {:.1}..{:.1}  from {:.1} to {:.1} long {:.1}", w.id, w.kind, lo, hi, pts[0], pts[pts.len() - 1], w.track.long()); } }
   for m in &l.machines { if m.floor == 0 { println!("machine {} at {:.2} dir {}", m.id, m.at.translation, m.dir); for q in &m.places { println!("    {} at {:.2} way {:.2}", q.0, q.1, q.2); } } }
 } }
