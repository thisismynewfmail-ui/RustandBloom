#![allow(warnings)]
//! The drawing of the house as it stands in my copy, with everything else out of the ready-made core: its own tests (rustc --test), and whatever program is called for at the end.
pub mod life { pub use bloom_core::life::*; pub mod space; }
pub use bloom_core::{anim, body, color, crew, droid, genome, ledger, mood, noise, rng, sound, time};
pub mod world { pub use bloom_core::world::*; pub mod block; pub mod tex; pub mod goods { pub use bloom_core::world::goods::*; pub mod aged; } }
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
use civ::own::mill::{numbers::house, layout};
use world::block::*;
use civ::canvas::KEEP;
use std::collections::{HashMap, VecDeque, HashSet};
// film metro|kuro every x,y,z|desk x,y,z|desk ..: where somebody's eyes are on the way from one place to the next, one line for every picture: at yaw
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = (a[0] == "kuro") as u8;
    let every: usize = a[1].parse().unwrap();
    let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
    let p = civ::plan::build(&o);
    let w = civ::ways::Walk::among(&p.c, &life::space::Legs { tall: 1.7, swim: false, crawl: false, jump: false, arms: false, rungs: false, key: true, drop: 1.2, ..Default::default() }, civ::own::mill::course::solid(n as u8));
    let l = layout(n);
    let shut = |s: State, d: usize| s != KEEP && matches!(meta(s) & 31, m if (22..=25).contains(&m) && m as usize - 22 == d || (28..=31).contains(&m) && { let c = m as usize - 28; c == d || (c + 1) % 4 == d });
    let goal = |s: &str| -> (i32, i32, i32) { let v: Vec<i32> = s.split(',').filter_map(|q| q.parse().ok()).collect(); if v.len() == 3 { return (v[0], v[1], v[2]); } let m = l.machines.iter().find(|m| m.id == s).unwrap_or_else(|| panic!("no {s}")); let h = m.hand(); let c = (h.x.floor() as i32, h.y.round() as i32, h.z.floor() as i32);
        let mut best = (1e9, c); for y in c.1 - 2..=c.1 + 2 { for z in c.2 - 3..=c.2 + 3 { for x in c.0 - 3..=c.0 + 3 { if w.near(x, y, z) { let d = ((x - c.0).pow(2) + (z - c.2).pow(2) + 2 * (y - c.1).pow(2)) as f32; if d < best.0 { best = (d, (x, y, z)); } } } } } best.1 };
    let mut from = goal(&a[2]);
    let mut all: Vec<(i32, i32, i32)> = vec![from];
    for g in &a[3..] {
        let to = goal(g);
        let mut was: HashMap<(i32, i32, i32), (i32, i32, i32)> = HashMap::new(); let mut q = VecDeque::from([from]); was.insert(from, from);
        while let Some(c) = q.pop_front() { if c == to { break; }
            for d in 0..4 { let (dx, dz) = DIR[d]; if shut(p.c.get(c.0, c.1, c.2), d) || shut(p.c.get(c.0, c.1 + 1, c.2), d) { continue; }
                for dy in [0, 1, -1] { let t = (c.0 + dx, c.1 + dy, c.2 + dz); if was.contains_key(&t) || !w.near(t.0, t.1, t.2) || shut(p.c.get(t.0, t.1, t.2), (d + 2) % 4) || shut(p.c.get(t.0, t.1 + 1, t.2), (d + 2) % 4) { continue; } was.insert(t, c); q.push_back(t); } } }
        if !was.contains_key(&to) { eprintln!("no way to {g} {to:?}"); continue; }
        let mut v = vec![to]; let mut c = to; while c != from { c = was[&c]; v.push(c); } v.reverse(); eprintln!("{g} {to:?}: {} steps", v.len()); all.extend(&v[1..]); from = to;
    }
    let mut i = 0; while i < all.len() { let (c, t) = (all[i], all[(i + 4).min(all.len() - 1)]); let b = if t == c { all[i.saturating_sub(4)] } else { t }; let mut d = glam::Vec2::new((b.0 - c.0) as f32, (b.2 - c.2) as f32); if t == c { d = -d; }
        // yaw: direction = (-sin yaw, cos yaw)
        let yaw = (-d.x).atan2(d.y).to_degrees(); let pitch = ((t.1 - c.1) as f32 / d.length().max(1.0)).atan().to_degrees().clamp(-32.0, 32.0);
        println!("{:.1},{:.2},{:.1} {:.0} {:.0}", c.0 as f32 + 0.5, c.1 as f32 + 1.62, c.2 as f32 + 0.5, yaw.rem_euclid(360.0), pitch); i += every; }
}
