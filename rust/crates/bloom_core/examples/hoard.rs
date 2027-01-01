//! How much room a world takes up while somebody goes from one city to the next: `hoard SEED words...`.
use bloom_core::civ::{history::{History, Kind}, land::Land};
use bloom_core::world::{chunk::Store, gen::Generator, genesis::Genesis, map::Map};
use std::sync::{Arc, Mutex};
fn rss() -> f32 {
    std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split(' ').nth(1).and_then(|v| v.parse::<f32>().ok())).unwrap_or(0.0) * 4096.0 / 1e6
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seed = a.first().and_then(|v| v.parse().ok()).unwrap_or(5);
    let map = Arc::new(Map::made(seed, &Genesis::said(a.iter().skip(1).map(String::as_str))));
    println!("land {:.0} MB", rss());
    let h = History::write(&map);
    let land = Arc::new(Land::settle(map.clone(), h, &|_, _| {}));
    println!("towns {:.0} MB", rss());
    let gen = Generator { map, over: Some(land.clone()) };
    for p in land.history.living().filter(|p| matches!(p.kind, Kind::Capital | Kind::Town)).take(14) {
        let t = std::time::Instant::now();
        let store = Store::default();
        let (cx, cz) = (p.x >> 5, p.z >> 5);
        let jobs = Mutex::new((-8..=8).flat_map(|a| (-8..=8).map(move |b| (cx + a, cz + b))).collect::<Vec<_>>());
        std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop { let Some((x, z)) = jobs.lock().unwrap().pop() else { break }; store.insert(gen.column(x, z)); }); });
        let with = rss();
        drop(store);
        println!("{:?} of {}: {:.1} s, {with:.0} MB with the ground, {:.0} MB without", p.kind, p.culture, t.elapsed().as_secs_f32(), rss());
    }
}
