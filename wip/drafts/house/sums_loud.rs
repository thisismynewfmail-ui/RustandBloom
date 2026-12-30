//! What the two town works come to, in one number each: before anything of the clockwork is touched, and after.
use bloom_mill::toy::{Toy, Trade};
use bloom_mill::works::Rules;
fn main() {
    std::panic::set_hook(Box::new(|i| { let l = i.location().map(|l| l.file().to_string()).unwrap_or_default(); if !l.contains("station") && !l.contains("score") { eprintln!("{i}") } }));
    let days: u64 = std::env::args().nth(1).and_then(|d| d.parse().ok()).unwrap_or(3);
    let mut h = Vec::new();
    for house in [0u8, 1] { for full in [false, true] { for seed in 1..=3u64 { h.push(std::thread::spawn(move || {
        let g = bloom_mill::plan::graph(house, &|_| None);
        let mut rules = Rules::of(&g, house, true);
        if full { rules.full = true; rules.keep = Rules::crowded(house, true); }
        let mut t = Toy::new(house, seed, if seed == 2 { Trade::TOWN } else { Trade::CAPITAL }, rules);
        t.run(days * 2_400_000);
        t.w.sound(&t.g).expect("sound");
        let text = serde_json::to_string(&t.w.flow.lanes).unwrap() + &serde_json::to_string(&t.w.flow.posts).unwrap();
        let mut x = 0u64; for b in text.bytes() { x = bloom_mill::dice::mix(x ^ b as u64); }
        let toks: u64 = t.w.flow.toks.iter().fold(0, |x, q| bloom_mill::dice::mix(x ^ q.id as u64 ^ serde_json::to_string(&q.at).unwrap().bytes().fold(0u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64))));
        (house, full, seed, t.sum, x, toks, t.w.jobs)
    })); } } }
    for t in h { let (a, b, c, d, e, f, g) = t.join().unwrap(); println!("house {a} full {b} seed {c}: sum {d:016x} state {e:016x} toks {f:016x} jobs {g}"); }
}
