//! Has every town of the modern peoples what it is not to be without: where androids are made, and where they are taken apart? `great words...` goes through eight worlds of that sort.
//! With `BLOOM_GREAT=1` the capitals have the great works in place of the others, one each, and it looks for those.
use bloom_core::civ::{arch::ARCHES, history::{History, Kind}, land::Land, own::{great, machina}};
use bloom_core::world::{genesis::Genesis, map::Map};
use std::sync::Arc;
fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    for seed in [5u64, 1, 2, 3, 7, 42, 77, 1234] {
        let map = Arc::new(Map::made(seed, &Genesis::said(words.iter().map(String::as_str))));
        let h = History::write(&map);
        let land = Arc::new(Land::settle(map, h, &|_, _| {}));
        for p in land.history.living().filter(|p| matches!(p.culture, 2 | 3) && matches!(p.kind, Kind::Capital | Kind::Town)) {
            let t = &land.towns[p.id as usize];
            let n = |f: &dyn Fn(u16) -> bool| t.lots.iter().filter(|l| f(l.order.arch)).count();
            let (g, u, m) = (n(&great::is_great), n(&|a| machina::unmakes(a) && !great::is_great(a)), n(&machina::makes));
            let gone: f32 = t.lots.iter().find(|l| great::is_great(l.order.arch)).map_or(0.0, |l| ((l.stand.x - p.x) as f32).hypot((l.stand.z - p.z) as f32) / t.radius);
            let bad = if p.kind == Kind::Capital { (great::stand() && g != 1) || (!great::stand() && (g != 0 || u < 1)) || m < 1 } else { u < 1 || m < 1 || g != 0 };
            if p.kind == Kind::Capital || bad { println!("seed {seed} {:?} {} of {}: {g} great ({gone:.2} out), {u} works, {m} factories{}", p.kind, p.name, p.culture, if bad { "   <---- WRONG" } else { "" }); }
        }
    }
    let _ = ARCHES.len();
}
