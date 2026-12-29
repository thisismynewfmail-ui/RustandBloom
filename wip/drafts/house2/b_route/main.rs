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
// route metro|kuro x,y,z|desk ..: on foot from one to the next, step by step: json
use civ::own::mill::{numbers::house, layout};
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8;
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); let legs = life::space::Legs { tall: 1.7, swim: false, crawl: false, jump: false, arms: false, rungs: false, key: true, drop: 1.2, ..Default::default() };
 let w = civ::ways::Walk::among(&p.c, &legs, civ::own::mill::course::solid(n)); let l = layout(n);
 let at = |s: &str| -> (i32, f32, i32) { let v: Vec<f32> = s.split(',').filter_map(|q| q.parse().ok()).collect(); if v.len() == 3 { return (v[0] as i32, v[1], v[2] as i32); } let h = l.machines.iter().find(|m| m.id == s).unwrap_or_else(|| panic!("no {s}")).hand(); (h.x.floor() as i32, h.y, h.z.floor() as i32) };
 let mut from = at(&a[1]); let mut path = vec![[from.0 as f32 + 0.5, from.1, from.2 as f32 + 0.5]]; let mut goals = vec![];
 for g in &a[2..] { let to = at(g); match w.route(&legs, from, to) { None => eprintln!("no way to {g} {to:?} from {from:?}"), Some(v) => { eprintln!("{g}: {} steps, to {:?}, {:?} is where one wants to be", v.len(), v.last(), to); path.extend(v.iter().skip(1).map(|c| [c.0 as f32 + 0.5, c.1, c.2 as f32 + 0.5])); goals.push(format!("[{}, \"{g}\"]", path.len() - 1)); from = *v.last().unwrap(); } } }
 println!("{{\"path\": [{}], \"goals\": [{}]}}", path.iter().map(|c| format!("[{}, {:.2}, {}]", c[0], c[1], c[2])).collect::<Vec<_>>().join(", "), goals.join(", ")); }
