//! Where in a world there is something to be found that nobody has been back for, and what: for a look at it
//! (`spot=` in `godot/scripts/game.gd`), or for whoever has walked for an hour and found nothing.
//! `cargo run -p bloom_core --example finds -- <seed>`
use bloom_core::civ::history::{History, Kind, NOW};
use bloom_core::civ::land::Land;
use bloom_core::life::{folk, society::Society};
use bloom_core::time::Clock;
use bloom_core::world::map::Map;
use bloom_core::world::props::{p, DEFS};
use std::sync::Arc;

fn main() {
    let seed: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    let m = Arc::new(Map::generate(seed));
    let h = History::write(&m);
    let land = Arc::new(Land::settle(m, h, &|_, _| {}));
    let clock = Clock::new(NOW, 4);
    let (people, lots) = folk::populate(&land, &clock, seed, &|_, _| {});
    let s = Society::new(land, clock, people, lots, seed);
    let what = |v: &[bloom_core::life::item::Stack]| v.iter().map(|q| if q.n > 1 { format!("{} {}", q.n, q.name()) } else { q.name() }).collect::<Vec<_>>().join(", ");
    for (i, w) in s.land.map.wonders.iter().enumerate() {
        for (k, q) in w.holders(s.land.map.seed as u32).iter().enumerate() {
            println!("{} ({}), {} at {},{},{}: {}", w.name(), w.kind.what(), DEFS[q.kind as usize].name, q.x, q.y, q.z, what(&s.out_there(i, k)));
        }
    }
    for t in s.land.history.places.iter().filter(|t| s.deserted(t.id)) {
        for li in 0..s.land.towns[t.id as usize].lots.len() as u16 {
            let q = s.land.raise(t.id, li);
            let holds = q.plan.c.props.iter().find(|q| matches!(q.kind, p::BIER | p::STRONGBOX | p::GOAD_RAIL));
            if let Some(b) = holds {
                let (x, z) = q.stand.point(b.pos[0], b.pos[2]);
                println!("{} ({}), {} at {x:.0},{:.0},{z:.0}: {}", t.name, match t.kind { Kind::Works => "works", _ => "ruin" }, DEFS[b.kind as usize].name, b.pos[1] + q.stand.y as f32, what(&s.left_behind((t.id, li))));
            }
        }
    }
    for t in &s.tales {
        println!("{}: {:?}", bloom_arms::story::STORIES[t.story as usize].name, t.at);
    }
}
