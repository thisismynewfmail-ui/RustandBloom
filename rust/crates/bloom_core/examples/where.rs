//! Where the cities of a world are, and what is large in them: `where SEED culture words...`, or with 99 all the capitals. For whoever wants to stand before one of them with the camera.
use bloom_core::civ::{arch::ARCHES, history::{History, Kind}, land::Land, town::run};
use bloom_core::world::{genesis::Genesis, map::Map};
use std::sync::Arc;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seed = a.first().and_then(|v| v.parse().ok()).unwrap_or(5);
    let c: u8 = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(2);
    let map = Arc::new(Map::made(seed, &Genesis::said(a.iter().skip(2).map(String::as_str))));
    let h = History::write(&map);
    let land = Arc::new(Land::settle(map, h, &|_, _| {}));
    for p in land.history.living().filter(|p| (p.culture == c || c > 9 && p.kind == Kind::Capital) && matches!(p.kind, Kind::Capital | Kind::Town | Kind::Village)) {
        let t = &land.towns[p.id as usize];
        println!("{:?} {} at {} {}, {:.0} m out, lives by {:?}", p.kind, p.name, p.x, p.z, t.radius, p.calling);
        let mut v: Vec<_> = t.lots.iter().filter(|l| l.stand.w * l.stand.d > 1600).collect();
        v.sort_by_key(|l| -(l.stand.w * l.stand.d));
        for l in v.iter().take(if c > 9 { 7 } else { 40 }) { println!("   {:28} {:3} x {:3} door {:?} turned {}", ARCHES[l.order.arch as usize].name, l.stand.w, l.stand.d, l.entry, l.stand.rot); }
        for r in t.runs.iter().filter(|r| r.sort == run::STOP) { println!("   platform {:?} {:?} at {}", r.a, r.b, r.y[0]); }
    }
}
