//! How much of everything there is. `cargo run --release --example tally`
use bloom_core::civ::arch::{builds, Cat, ARCHES, COUNT};
use bloom_core::civ::style::PEOPLES;
use bloom_core::life::item;
use bloom_core::world::{block, props};

fn main() {
    println!("blocks {}", block::BLOCKS.iter().filter(|b| !b.name.is_empty()).count());
    println!("props {}", props::DEFS.len());
    println!("items of every kind {}", item::all().count());
    println!("garments {}", item::all().filter(|i| *i >= item::WEAR0).count());
    for c in 0..10u8 {
        let n = (0..COUNT as u16).filter(|a| builds(c, *a)).count();
        let mega = (0..COUNT as u16).filter(|a| builds(c, *a) && ARCHES[*a as usize].cat == Cat::Mega).map(|a| ARCHES[a as usize].name).collect::<Vec<_>>();
        println!("{:12} builds {n} kinds of structure, among them {mega:?}", PEOPLES[c as usize]);
    }
}
