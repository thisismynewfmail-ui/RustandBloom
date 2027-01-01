//! The chronicle and the towns of two worlds from before, in numbers, for whoever has changed something and wants to know that those are still what they were.
use bloom_core::{civ::{history::{History, Kind}, town::plan_town}, world::map::Map};
fn main() {
    for seed in [5u64, 42] {
        let m = Map::of(seed, 2, None);
        let h = History::write(&m);
        let mut a = 0xcbf29ce484222325u64;
        let mut eat = |s: &str| for b in s.bytes() { a = (a ^ b as u64).wrapping_mul(0x100000001b3); };
        for p in h.places.iter() { eat(&format!("{} {} {:?} {} {} {} {:?} {} {:.4} {:?} {} {}|", p.name, p.culture, p.kind, p.x, p.z, p.founded, p.ended, p.people, p.wealth, p.parent, p.seed, p.purpose)); }
        let places = a;
        let mut a = 0xcbf29ce484222325u64;
        for e in &h.events { for b in format!("{} {:?} {:?} {}|", e.year, e.deed, e.place, e.text).bytes() { a = (a ^ b as u64).wrapping_mul(0x100000001b3); } }
        println!("seed {seed}: {} places {places:016x}, {} events {a:016x}", h.places.len(), h.events.len());
        for s in h.places.iter().filter(|p| matches!(p.kind, Kind::Capital | Kind::Town | Kind::Ruin | Kind::Village)).step_by(7).take(24) {
            let t = plan_town(&m, s, &[(0.9, 0.4), (-0.3, -0.95)]);
            let mut a = 0xcbf29ce484222325u64;
            let mut eat = |s: &str| for b in s.bytes() { a = (a ^ b as u64).wrapping_mul(0x100000001b3); };
            for l in t.lots.iter() { eat(&format!("{} {} {} {} {} {} {} {} {} {} {} {}|", l.arch().name, l.order.culture, l.order.tier, l.order.seed, l.order.look, l.order.wear, l.stand.x, l.stand.y, l.stand.z, l.stand.rot, l.spots.len(), l.plot)); }
            for i in (0..t.tile.len()).step_by(3) { eat(&format!("{}{}", t.tile.at(i), t.h2.at(i))); }
            println!("  {} {:?} of {}: {} lots {} streets {a:016x}", s.name, s.kind, s.culture, t.lots.len(), t.streets.len());
        }
    }
}
