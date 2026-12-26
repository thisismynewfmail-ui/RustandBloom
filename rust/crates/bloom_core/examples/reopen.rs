//! Is a world opened from its folder the one that was put there?
//! `cargo run --release --example reopen -- <folder>`
use bloom_core::civ::{history::History, land::Land};
use bloom_core::save::Keeper;
use bloom_core::world::map::Map;
use std::sync::Arc;

fn main() {
    let dir = std::env::args().nth(1).expect("a folder");
    let mut k = Keeper::new(dir);
    let card = k.card().expect("a card");
    let map = Arc::new(Map::generate(card.seed));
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
    let st = k.open(Arc::new(b), Arc::default()).expect("a world");
    println!("{} souls, {} of them awake in it; {}", st.soc.people.len(), st.soc.people.iter().filter(|p| p.alive()).count(), st.soc.clock.date());
}
