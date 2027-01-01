//! How long a building takes to draw: `draw name times`, for whoever wants to know where the time goes.
use bloom_core::civ::{arch, guild::gene::Gene, plan::{build, Order}};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let arch = arch::find(&a[1].replace('_', " ")).expect("there is one");
    let n: u32 = a.get(2).and_then(|n| n.parse().ok()).unwrap_or(3);
    let culture = (0..9u8).find(|c| arch::builds(*c, arch)).unwrap_or(0);
    for k in 0..n {
        let t = std::time::Instant::now();
        let p = build(&Order { arch, culture, tier: arch::ARCHES[arch as usize].tier.1, seed: 8 + k as u64, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: Gene::of(culture, 8).0, face: 0, high: 0 });
        println!("{} x {} x {}: {} ms, {} things", p.c.w, p.c.d, p.c.h, t.elapsed().as_millis(), p.c.props.len());
    }
}
