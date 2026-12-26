//! Print one person as they are kept on disk.
use bloom_core::civ::{history::History, land::Land};
use bloom_core::life::folk;
use bloom_core::time::Clock;
use bloom_core::world::map::Map;
use std::sync::Arc;
fn main() {
    let m = Arc::new(Map::generate(5));
    let h = History::write(&m);
    let l = Arc::new(Land::settle(m, h, &|_, _| {}));
    let c = Clock::new(612, 4);
    let t = std::time::Instant::now();
    let (p, _) = folk::populate(&l, &c, 5, &|_, _| {});
    eprintln!("{} people in {:?}", p.len(), t.elapsed());
    let t = std::time::Instant::now();
    let n: usize = p.iter().map(|p| serde_json::to_string(p).map_or(0, |s| s.len())).sum();
    eprintln!("{} MB of text in {:?}", n / 1_000_000, t.elapsed());
    let t = std::time::Instant::now();
    let q = p.clone();
    eprintln!("cloned {} in {:?}", q.len(), t.elapsed());
    println!("{}", serde_json::to_string_pretty(&p[300]).unwrap_or_default());
}
