//! Is a world opened from its folder the one that was put there? Do people's beds still stand
//! where they slept, and their benches where they worked? Try it on a world saved before a change.
//! `cargo run --release --example reopen -- <folder>`
use bloom_core::civ::{history::History, land::Land};
use bloom_core::civ::town::SpotKind;
use bloom_core::life::folk;
use bloom_core::save::Keeper;
use bloom_core::world::map::Map;
use std::sync::Arc;

fn main() {
    let dir = std::env::args().nth(1).expect("a folder");
    let mut k = Keeper::new(dir);
    let card = k.card().expect("a card");
    let map = Arc::new(Map::of(card.seed, card.version));
    let fresh = History::write(&map);
    let kept = k.history().expect("a history");
    println!("seed {}: {} places anew, {} kept", card.seed, fresh.places.len(), kept.places.len());
    let a = Land::settle(map.clone(), fresh, &|_, _| {});
    let b = Land::settle(map.clone(), kept, &|_, _| {});
    let mut bad = 0;
    for (i, (x, y)) in a.towns.iter().zip(&b.towns).enumerate() {
        if x.lots.len() != y.lots.len() || x.lots.iter().zip(&y.lots).any(|(p, q)| p.order.arch != q.order.arch || p.entry != q.entry) {
            bad += 1;
            if bad < 12 {
                let (p, q) = (&a.history.places[i], &b.history.places[i]);
                println!("{i}: {} lots anew, {} kept\n   {p:?}\n   {q:?}", x.lots.len(), y.lots.len());
            }
        }
    }
    println!("{bad} of {} towns differ", a.towns.len());
    let land = Arc::new(k.land(map.clone(), &|_, _| {}).expect("its towns"));
    let st = k.open(land, Arc::default()).expect("a world");
    println!("{} souls, {} of them awake in it; {}", st.soc.people.len(), st.soc.people.iter().filter(|p| p.alive()).count(), st.soc.clock.date());
    // everybody's own places, by the numbers they were saved under
    let (mut beds, mut benches, mut lost) = ([0; 2], [0; 2], vec![]);
    for p in st.soc.people.iter().skip(1).filter(|p| p.alive()) {
        let spot = |h: &bloom_core::life::person::Post| st.soc.land.towns.get(h.town as usize)?.lots.get(h.lot as usize)?.spots.get(h.spot as usize);
        if let Some(h) = p.home.as_ref().filter(|h| h.spot != u16::MAX) {
            let ok = matches!(spot(h).map(|s| s.what), Some(SpotKind::Bed(_)));
            beds[ok as usize] += 1;
            if !ok {
                lost.push(format!("{} sleeps on {:?} in {} {:?}", p.name(), spot(h).map(|s| s.what), bloom_core::civ::arch::ARCHES[st.soc.arch((h.town, h.lot)) as usize].name, (h.town, h.lot)));
            }
        }
        if let Some(h) = p.post.as_ref().filter(|h| h.spot != u16::MAX) {
            let arch = st.soc.arch((h.town, h.lot));
            let ok = matches!(spot(h).map(|s| s.what), Some(SpotKind::Bench(b)) if folk::role_at(b, arch) == p.role);
            benches[ok as usize] += 1;
            if !ok {
                lost.push(format!("{}, {}, works at {:?} in {} {:?}", p.name(), p.role.title(), spot(h).map(|s| s.what), bloom_core::civ::arch::ARCHES[arch as usize].name, (h.town, h.lot)));
            }
        }
    }
    println!("beds: {} right, {} not; benches: {} right, {} not", beds[1], beds[0], benches[1], benches[0]);
    lost.iter().take(12).for_each(|l| println!("  {l}"));
}
