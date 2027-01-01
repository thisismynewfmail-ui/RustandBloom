//! How many places of each kind every people has in a world: `kinds SEED words...`
use bloom_core::world::genesis::Genesis;
use bloom_core::civ::history::History;
use bloom_core::world::map::Map;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seed = a.first().and_then(|v| v.parse().ok()).unwrap_or(5);
    let set = Genesis::said(a.iter().skip(1).map(|s| s.as_str()));
    let m = Map::made(seed, &set);
    let h = History::write(&m);
    println!("size {} places {} people {}", m.side * 32, h.places.len(), h.living().map(|p| p.people).sum::<u32>());
    for c in 0..10u8 {
        let n = |k: &str| h.living().filter(|p| p.culture == c && format!("{:?}", p.kind) == k).map(|p| p.people.to_string()).collect::<Vec<_>>().join(",");
        println!("{c}: C {} | T {} | V {} | H {} | O {}", n("Capital"), n("Town"), n("Village"), n("Hamlet"), n("Outpost").split(',').filter(|s| !s.is_empty()).count());
    }
}
