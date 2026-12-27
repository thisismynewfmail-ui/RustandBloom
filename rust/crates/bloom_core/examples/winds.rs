//! How hard it blows where the ground is loose, over a year.
use bloom_core::time::*;
use bloom_core::world::map::*;
use bloom_core::world::weather::*;
fn main() {
    let seed = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(5);
    let m = Map::generate(seed);
    let mut w = Weather::new(&m);
    let mut c = Clock::new(600, 4);
    w.spin_up(&c);
    for b in [Biome::Desert, Biome::Badlands, Biome::Steppe, Biome::SaltFlat, Biome::Oakwood] {
        let v: Vec<(f32, f32)> = (0..(MAP * MAP) as usize).filter(|i| m.biome[*i] == b as u8).map(|i| ((i as i32 % MAP) as f32 * 32.0 + 16.0, (i as i32 / MAP) as f32 * 32.0 + 16.0)).step_by(97).take(60).collect();
        let (mut speeds, mut dust, mut wet) = (vec![], vec![], 0.0);
        let mut c2 = c;
        let mut w2 = w.clone();
        for h in 0..30 * 24 {
            c2.t += if h % 120 == 0 { DAY * 6.0 } else { HOUR };
            w2.advance(&c2);
            for (x, z) in &v { let l = w2.at(*x, 80.0, *z, &c2); let i = ((z / 512.0) as usize).min(N - 1) * N + ((x / 512.0) as usize).min(N - 1); speeds.push(w2.gust(i)); dust.push(l.dust); wet += l.wet; }
        }
        let n = speeds.len().max(1);
        speeds.sort_by(f32::total_cmp); dust.sort_by(f32::total_cmp);
        let q = |v: &Vec<f32>, k: f32| v.get(((v.len().max(1) - 1) as f32 * k) as usize).copied().unwrap_or(0.0);
        println!("{b:?} {} spots: wind half {:.1}, 90% {:.1}, 97% {:.1}, most {:.1}; dust 90% {:.2} 97% {:.2} most {:.2}; storms {:.1}%; wet {:.2}", v.len(), q(&speeds, 0.5), q(&speeds, 0.9), q(&speeds, 0.97), q(&speeds, 1.0), q(&dust, 0.9), q(&dust, 0.97), q(&dust, 1.0), dust.iter().filter(|d| **d > 0.45).count() as f32 / n as f32 * 100.0, wet / n as f32);
    }
    let _ = &mut c;
}
