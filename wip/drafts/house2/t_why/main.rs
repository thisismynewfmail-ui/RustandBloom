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
use civ::own::mill::{numbers::house, layout};
use world::block::*;
use civ::canvas::KEEP;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = (a[0] == "kuro") as u8;
    let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
    let p = civ::plan::build(&o);
    let nm = |x: i32, y: i32, z: i32| { let s = p.c.get(x, y, z); if s == KEEP { "keep".to_string() } else if s == AIR { "-".into() } else { format!("{}/{}", BLOCKS[id(s) as usize].name, meta(s)) } };
    if a.len() > 3 { // a level as a plan: kuro plan y x0 z0 x1 z1
        let v: Vec<i32> = a[2..].iter().map(|q| q.parse().unwrap()).collect();
        let w = civ::ways::Walk::among(&p.c, &life::space::Legs { tall: std::env::var("TALL").ok().and_then(|v| v.parse().ok()).unwrap_or(1.7), swim: false, crawl: false, jump: false, arms: false, rungs: false, key: true, drop: 1.2, ..Default::default() }, civ::own::mill::course::solid(n as u8));
        for z in v[2]..=v[4] { let s: String = (v[1]..=v[3]).map(|x| { let g = p.c.get(x, v[0], z); let (fx, fy, fz) = (x as f32 + 0.5, v[0] as f32, z as f32 + 0.5); if civ::own::mill::course::solid(n).iter().any(|b| b[0] < fx + 0.2 && b[3] > fx - 0.2 && b[2] < fz + 0.2 && b[5] > fz - 0.2 && b[1] < fy + 1.3 && b[4] > fy + 0.3) { return 'X'; } if g == KEEP { '?' } else if g == AIR { if w.near(x, v[0], z) { '.' } else { ' ' } } else { let m = meta(g) & 31; match (m, passable(g)) { (0, _) => '#', (22, _) => '^', (23, _) => ']', (24, _) => '_', (25, _) => '[', (26, _) => '~', (3..=6, _) => 's', (7..=10, _) => 'S', (1, _) => 'l', (19, _) => 'o', _ => '+' } } }).collect(); println!("{z:02} {s}"); }
        return;
    }
    let w = civ::ways::Walk::among(&p.c, &life::space::Legs { tall: std::env::var("TALL").ok().and_then(|v| v.parse().ok()).unwrap_or(1.7), swim: false, crawl: false, jump: false, arms: false, rungs: false, key: true, drop: 1.2, ..Default::default() }, civ::own::mill::course::solid(n as u8));
    let l = layout(n);
    for ((x, y, z), d) in w.falls(&p.c, 1.4) {
        let to: Vec<String> = (0..4).filter(|k| { let (a, b) = (x + DIR[*k].0, z + DIR[*k].1); let f = |y: i32| { let s = p.c.get(a, y, b); s == KEEP || passable(s) }; f(y - 1) && f(y) }).map(|k| format!("{}: {} | {} | {}", ["N", "E", "S", "W"][k], nm(x + DIR[k].0, y + 1, z + DIR[k].1), nm(x + DIR[k].0, y, z + DIR[k].1), nm(x + DIR[k].0, y - 1, z + DIR[k].1))).collect();
        let near: Vec<&str> = l.ways.iter().filter(|w| w.drawn && w.track.points().windows(2).any(|q| { let n = 6; (0..=n).any(|i| { let p = q[0].lerp(q[1], i as f32 / n as f32); (p.x - x as f32 - 0.5).abs() < 1.6 && (p.z - z as f32 - 0.5).abs() < 1.6 && (p.y - y as f32).abs() < 2.4 }) })).map(|w| w.id.as_str()).collect();
        println!("{x} {y} {z} falls {d:.0}: on {} in {}; to {to:?}; ways {near:?}", nm(x, y - 1, z), nm(x, y, z));
    }
}
