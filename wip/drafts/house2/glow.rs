use civ::own::mill::{numbers::house, layout};
use world::block::*;
fn main() {
    for n in 0..2u8 {
        let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
        let p = civ::plan::build(&o);
        println!("=== {n}: {} props, sheet {} high {} below", p.c.props.len(), p.c.h, p.c.below);
        let mut v = std::collections::BTreeMap::new();
        for y in -p.c.below..p.c.h { for z in 0..p.c.d { for x in 0..p.c.w { let s = p.c.get(x, y, z); if s == civ::canvas::KEEP { continue; } let q = &fast()[id(s) as usize]; if q.light != 0 { v.entry((BLOCKS[id(s) as usize].name, meta(s) & 31, y)).or_insert(vec![]).push((x, z)); } } } }
        for (k, w) in v { println!("{:?} n={} {:?}", k, w.len(), w.iter().take(24).collect::<Vec<_>>()); }
        for q in &p.c.props { let d = &world::props::DEFS[q.kind as usize]; if matches!(d.what, world::props::Use::Light | world::props::Use::Warm(_)) { println!("prop {} at {:?}", d.name, q.pos); } }
        for m in &p.c.movers { println!("mover at {:?}", m.at); }
    }
}
