use civ::own::mill::{numbers::house, layout};
use world::block::*;
use civ::canvas::KEEP;
fn main() {
    // where somebody steps off, by height and how deep
    for n in 0..2u8 {
        let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
        let p = civ::plan::build(&o);
        let w = civ::ways::Walk::among(&p.c, &life::space::Legs { tall: std::env::var("TALL").ok().and_then(|v| v.parse().ok()).unwrap_or(1.7), swim: false, crawl: false, jump: false, arms: false, rungs: false, key: true, drop: 1.2, ..Default::default() }, civ::own::mill::course::solid(n as u8));
        let v = w.falls(&p.c, 1.4);
        let mut m = std::collections::BTreeMap::new();
        for ((x, y, z), d) in &v { m.entry(*y).or_insert(vec![]).push((*x, *z, *d as i32)); }
        println!("=== {n}: {}", v.len());
        for (y, l) in m { println!("feet {y}: {}", l.len()); if std::env::args().any(|a| a == "map") {
            for z in 0..p.c.d { let s: String = (0..p.c.w).map(|x| { let a = p.c.get(x, y, z); let b = p.c.get(x, y - 1, z); if l.iter().any(|q| q.0 == x && q.1 == z) { '!' } else if a != KEEP && !passable(a) { if full_opaque(a) { '#' } else { '+' } } else if b == KEEP || passable(b) { ' ' } else { if w.near(x, y, z) { '.' } else { ',' } } }).collect(); println!("{z:02} {s}"); } } }
    }
}
