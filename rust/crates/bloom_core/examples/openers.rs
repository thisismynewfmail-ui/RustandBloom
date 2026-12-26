//! What the weather is, for each people, on the morning a story opens.
use bloom_core::civ::history::{History, NOW};
use bloom_core::civ::style::PEOPLES;
use bloom_core::time::Clock;
use bloom_core::world::{map::Map, weather::Weather};

fn main() {
    for seed in [1u64, 5, 7, 21] {
        let m = Map::generate(seed);
        let h = History::write(&m);
        let mut w = Weather::new(&m);
        let c = Clock::new(NOW, 4);
        w.spin_up(&c);
        for cul in 0..9u8 {
            let v: Vec<_> = h.living().filter(|p| p.culture == cul).map(|p| (w.at(p.x as f32, 70.0, p.z as f32, &c), m.temp[bloom_core::world::map::mi((p.x >> 5).max(0), (p.z >> 5).max(0))])).collect();
            let n = v.len() as f32;
            let first = h.living().find(|p| p.culture == cul).map(|p| (p.name.clone(), w.at(p.x as f32, 70.0, p.z as f32, &c)));
            println!("seed {seed:2} {:15} {:3} places: {:5.1} C at seven, yearly mean {:5.1}, lying snow {:.2}, snowed in {:3.0}%; first {:?}", PEOPLES[cul as usize], v.len(), v.iter().map(|x| x.0.temp).sum::<f32>() / n, v.iter().map(|x| bloom_core::world::weather::celsius(x.1)).sum::<f32>() / n, v.iter().map(|x| x.0.snow).sum::<f32>() / n, v.iter().filter(|x| x.0.snow > 0.15).count() as f32 / n * 100.0, first.map(|f| (f.0, f.1.temp, f.1.snow)));
        }
    }
}
