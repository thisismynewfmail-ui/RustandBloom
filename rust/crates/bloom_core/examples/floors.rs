//! Which spots of a town's buildings cannot be reached from their own front door, and what
//! the floors there look like. `cargo run --release --example floors -- [seed] [culture] [kind]`
use bloom_core::civ::arch::ARCHES;
use bloom_core::civ::history::{History, Kind as Size};
use bloom_core::civ::land::Land;
use bloom_core::life::space::{Legs, Space};
use bloom_core::world::block::{self, meta, shape, BLOCKS};
use bloom_core::world::{chunk::*, gen::Generator, map::Map};
use glam::Vec3;
use std::sync::{Arc, Mutex};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let arg = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (seed, culture) = (arg(1, 5), arg(2, 0) as u8);
    let kind = match a.get(3).map(|s| s.as_str()) { Some("village") => Size::Village, Some("capital") => Size::Capital, _ => Size::Town };
    let m = Arc::new(Map::generate(seed));
    let h = History::write(&m);
    let land = Arc::new(Land::settle(m.clone(), h, &|_, _| {}));
    let Some(s) = land.history.living().find(|p| p.culture == culture && p.kind == kind).cloned() else { return };
    // every plot built on, as if the crews had finished
    let ti = land.towns.iter().position(|t| land.history.places[t.place as usize].name == s.name).expect("laid out") as u16;
    for (li, l) in land.towns[ti as usize].lots.iter().enumerate().filter(|l| l.1.plot != 0) {
        let _ = l;
        land.gone.lock().insert((ti, li as u16));
    }
    let gen = Generator { map: m, over: Some(land.clone()) };
    let store = Arc::new(Store::default());
    let q = Mutex::new((-9..=9).flat_map(|a| (-9..=9).map(move |b| ((s.x >> 5) + a, (s.z >> 5) + b))).collect::<Vec<(i32, i32)>>());
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| loop {
                let Some((x, z)) = q.lock().expect("no panics").pop() else { return };
                store.insert(gen.column(x, z));
            });
        }
    });
    let t = &land.towns[ti as usize];
    let mut space = Space::default();
    let legs = Legs { key: true, ..Default::default() };
    let (mut all, mut bad, mut far) = (0, 0, 0);
    let mut kinds: std::collections::BTreeMap<&str, u32> = Default::default();
    for (li, l) in t.lots.iter().enumerate() {
        if !land.stands((ti, li as u16)) {
            continue; // still an empty plot
        }
        let from = Vec3::new(l.entry[0] as f32 + 0.5, l.entry[1] as f32, l.entry[2] as f32 + 0.5);
        let (mut lost, mut end) = (vec![], vec![]);
        for sp in &l.spots {
            let to = Vec3::from(sp.at);
            all += 1;
            let (w, ok) = space.path(&store, from, to, 1.6, &legs, 40000);
            if !ok && space.path(&store, from, to, 1.6, &legs, 2_000_000).1 {
                far += 1;
            } else if !ok {
                end.push(w.last().map_or(from, |w| w.at));
                lost.push(sp);
            }
        }
        if !lost.is_empty() {
            bad += lost.len();
            *kinds.entry(ARCHES[l.order.arch as usize].name).or_default() += lost.len() as u32;
            println!("{li} {} (tier {}), door {from:?}: {} of {} spots out of reach, {:?}", ARCHES[l.order.arch as usize].name, l.order.tier, lost.len(), l.spots.len(), lost.iter().zip(&end).take(3).map(|(s, e)| format!("{:?} at {:?} but only as far as {e:.1}", s.what, s.at)).collect::<Vec<_>>());
            if a.iter().any(|x| x == "draw" || *x == format!("lot={li}")) {
                // each level from where one gets to up to where one cannot: solid #, stairs z,
                // doors D, ladders H, somewhere to stand ., furniture in the way f, spots o,
                // the first that is lost X, the end of the road @
                let (x0, x1) = (l.spots.iter().map(|s| s.at[0] as i32).min().unwrap_or(0) - 3, l.spots.iter().map(|s| s.at[0] as i32).max().unwrap_or(0) + 3);
                let (z0, z1) = (l.spots.iter().map(|s| s.at[2] as i32).min().unwrap_or(0) - 3, l.spots.iter().map(|s| s.at[2] as i32).max().unwrap_or(0) + 3);
                let (e, to) = (end[0], Vec3::from(lost[0].at));
                // and the drawing it was made from, front at the top
                let p = bloom_core::civ::plan::build(&l.order);
                let y = to.y as i32 - l.stand.y;
                println!("  drawn at {y}, turned {}: {:?}", l.stand.rot, l.order);
                for z in 0..p.c.d {
                    let row: String = (0..p.c.w).map(|x| {
                        let c = p.c.get(x, y, z);
                        if c == bloom_core::civ::canvas::KEEP { return ' ' }
                        let b = &BLOCKS[block::id(c) as usize];
                        match b.kind {
                            block::Kind::Air => '.',
                            block::Kind::Door => 'D',
                            block::Kind::Ladder => 'H',
                            block::Kind::Mat if (shape::STAIR..shape::STAIR_TOP).contains(&(meta(c) & 31)) => 'z',
                            block::Kind::Mat if meta(c) & 31 == 0 => '#',
                            _ => '-',
                        }
                    }).collect();
                    println!("          {row}");
                }
                let mut ys: Vec<i32> = (e.y.min(to.y) as i32..=e.y.max(to.y) as i32).collect();
                ys.truncate(8);
                for y in ys {
                    println!("  y {y}");
                    for z in z0..=z1.min(z0 + 40) {
                        let row: String = (x0..=x1.min(x0 + 60)).map(|x| {
                            let c = store.get(x, y, z).unwrap_or(0);
                            let b = &BLOCKS[block::id(c) as usize];
                            let here = |p: Vec3| p.x.floor() as i32 == x && p.z.floor() as i32 == z && (p.y - y as f32).abs() < 1.0;
                            if here(e) { return '@' }
                            if here(to) { return 'X' }
                            if l.spots.iter().any(|s| here(Vec3::from(s.at))) { return 'o' }
                            match b.kind {
                                block::Kind::Door => 'D',
                                block::Kind::Ladder => 'H',
                                block::Kind::Mat if (shape::STAIR..shape::STAIR_TOP).contains(&(meta(c) & 31)) => 'z',
                                block::Kind::Mat if meta(c) & 31 == 0 => '#',
                                block::Kind::Mat | block::Kind::Glass => '-',
                                _ => match space.stand(&store, Vec3::new(x as f32 + 0.5, y as f32 + 0.2, z as f32 + 0.5)) {
                                    Some(s) if (s.height() - y as f32).abs() < 0.6 => '.',
                                    _ if store.get(x, y - 1, z).unwrap_or(0) != 0 => 'f',
                                    _ => ' ',
                                },
                            }
                        }).collect();
                        println!("   {z:6} {row}");
                    }
                }
            }
        }
    }
    println!("{} ({:?}): {bad} of {all} spots out of reach {kinds:?}; {far} a long way off", s.name, s.kind);
}
