//! How long it takes to put a world away, and to open it again, and how much room it has in its folder: `put_away SEED FOLDER words...`.
use bloom_core::civ::{history::{History, NOW}, land::Land};
use bloom_core::life::{folk, society::Society, stage::Stage};
use bloom_core::save::{copy, Keeper};
use bloom_core::time::{Clock, HOUR};
use bloom_core::world::{genesis::Genesis, map::Map};
use std::sync::Arc;
fn size(p: &std::path::Path) -> (u64, usize) {
    let mut s = (0, 0);
    for e in std::fs::read_dir(p).into_iter().flatten().flatten() { let q = e.path(); if q.is_dir() { let v = size(&q); s = (s.0 + v.0, s.1 + v.1); } else { s = (s.0 + e.metadata().map_or(0, |m| m.len()), s.1 + 1); } }
    s
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seed = a.first().and_then(|v| v.parse().ok()).unwrap_or(5);
    let dir = std::path::PathBuf::from(a.get(1).cloned().unwrap_or("/tmp/world".into()));
    let map = Arc::new(Map::made(seed, &Genesis::said(a.iter().skip(2).map(String::as_str))));
    let h = History::write(&map);
    let land = Arc::new(Land::settle(map, h, &|_, _| {}));
    let clock = Clock::new(NOW, 4);
    let (people, lots) = folk::populate(&land, &clock, seed, &|_, _| {});
    println!("{} people", people.len());
    let mut st = Stage::new(Society::new(land, clock, people, lots, seed), Arc::default());
    let mut k = Keeper::new(&dir);
    for round in 0..3 {
        let t = std::time::Instant::now();
        let c = copy(&st, "a try", false);
        let taken = t.elapsed();
        let t = std::time::Instant::now();
        let n = k.write(&c).expect("there is room");
        let s = size(&dir);
        println!("round {round}: {:.2} s for the copy, {:.1} s to write {n} people; {:.0} MB in {} files", taken.as_secs_f32(), t.elapsed().as_secs_f32(), s.0 as f32 / 1e6, s.1);
        st.soc.advance(st.soc.clock.t + HOUR);
    }
    for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() { if e.path().is_file() { println!("   {:16} {:.1} MB", e.file_name().to_string_lossy(), e.metadata().map_or(0, |m| m.len()) as f32 / 1e6); } }
    drop((st, k));
    let t = std::time::Instant::now();
    let mut k = Keeper::new(&dir);
    let card = k.card().expect("a card");
    let map = Arc::new(card.map());
    let t1 = t.elapsed().as_secs_f32();
    let land = Arc::new(k.land(map, &|_, _| {}).expect("its towns"));
    let t2 = t.elapsed().as_secs_f32();
    let st = k.open(land, Arc::default()).expect("a world");
    println!("opened again in {:.1} s (land {t1:.1}, towns {:.1}, people {:.1}): {} people", t.elapsed().as_secs_f32(), t2 - t1, t.elapsed().as_secs_f32() - t2, st.soc.people.len());
}
