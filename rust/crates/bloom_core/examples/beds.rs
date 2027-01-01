//! How many beds there are in each sort of house, and how many the planner thought there would be. A scratch tool.
use bloom_core::civ::history::{History, Kind};
use bloom_core::civ::town::*;
use bloom_core::world::map::Map;
use std::collections::BTreeMap;
fn main() {
    let m = Map::generate(5);
    let h = History::write(&m);
    let mut by: BTreeMap<(String, u8), (u32, f32, f32, f32)> = BTreeMap::new();
    for s in h.living().filter(|p| p.culture < 9 && matches!(p.kind, Kind::Capital | Kind::Town)).take(40) {
        let t = plan_town(&m, s, &[(0.9, 0.4), (-0.3, -0.95), (-0.8, 0.6)]);
        for l in t.lots.iter() {
            let a = l.arch();
            let top = l.mass.iter().map(|m| m.hi[1]).fold(0.0f32, f32::max) - l.stand.y as f32;
            let b = l.beds_for_locals() as f32;
            let e = by.entry((a.name.to_string(), l.order.culture)).or_default();
            e.0 += 1; e.1 += b; e.2 += (l.stand.w * l.stand.d) as f32; e.3 += if l.order.high > 0 { l.order.high as f32 } else { top / 4.0 };
        }
    }
    for ((n, c), (k, b, a, f)) in by { if b > 0.0 || n.contains("apart") { let k = k as f32; println!("{n:24} of {c}: {k:3} beds {:5.1} ground {:5.0} floors {:4.1} -> {:.0} m2 a bed", b / k, a / k, f / k, (a / k) * (f / k) / (b / k).max(0.01)); } }
}
