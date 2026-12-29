use civ::own::mill::{numbers::house, layout};
use world::block::*;
use civ::canvas::KEEP;
/// Every hole in a floor somebody can step into, as one patch each: where, which ways go through it, and which of them at the height of a knee over its edge.
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = (a[0] == "kuro") as u8; let h = house(n); let l = layout(n);
    let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
    let p = civ::plan::build(&o);
    let w = civ::ways::Walk::among(&p.c, &life::space::Legs { tall: std::env::var("TALL").ok().and_then(|v| v.parse().ok()).unwrap_or(1.7), swim: false, crawl: false, jump: false, arms: false, rungs: false, key: true, drop: 1.2, ..Default::default() }, civ::own::mill::course::solid(n as u8));
    let falls = w.falls(&p.c, 1.4);
    for f in h.decks.iter().chain(h.hung) {
        // patches of open floor
        let open = |x: i32, z: i32| x > 0 && z > 0 && x < h.w - 1 && z < h.d - 1 && { let s = p.c.get(x, *f, z); s != KEEP && passable(s) && meta(s) & 31 != shape::CEIL } ;
        let mut seen = std::collections::HashSet::new();
        for z in 1..h.d - 1 { for x in 1..h.w - 1 { if !open(x, z) || seen.contains(&(x, z)) { continue; }
            let mut v = vec![(x, z)]; let mut st = vec![(x, z)]; seen.insert((x, z));
            while let Some((a, b)) = st.pop() { for (q, r) in DIR { let c = (a + q, b + r); if open(c.0, c.1) && seen.insert(c) { v.push(c); st.push(c); } } }
            if v.len() > 40 { continue; }
            let ways: Vec<String> = l.ways.iter().filter(|w| w.drawn).filter_map(|w| { let g = bloom_mill::lay::girth(w.kind); let m = (w.track.long() / 0.3).ceil() as i32; let mut span: Option<(f32, f32)> = None; for i in 0..=m { let q = w.track.at(w.track.long() * i as f32 / m as f32).0; if q.y > *f as f32 - 1.0 && q.y < *f as f32 + 2.2 && v.iter().any(|c| (q.x - c.0 as f32 - 0.5).abs() < 0.5 + g.side && (q.z - c.1 as f32 - 0.5).abs() < 0.5 + g.side) { let e = span.get_or_insert((99.0, -99.0)); e.0 = e.0.min(q.y); e.1 = e.1.max(q.y); } } span.map(|s| format!("{} {:.1}..{:.1}", w.id, s.0 - *f as f32 - 1.0, s.1 - *f as f32 - 1.0)) }).collect();
            let bad: Vec<_> = falls.iter().filter(|q| q.0.1 == *f + 1 && v.iter().any(|c| (c.0 - q.0.0).abs() + (c.1 - q.0.2).abs() == 1)).map(|q| (q.0.0, q.0.2)).collect();
            println!("{f}: {:?}{}  {}", v, if bad.is_empty() { String::new() } else { format!("  FALL {bad:?}") }, ways.join(", "));
        } }
    }
}
