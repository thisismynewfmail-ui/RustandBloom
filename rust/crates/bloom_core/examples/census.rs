//! Who lives in the towns of a world, and how: `census SEED words...`. For every people and every size of place how many there are, how many of the grown ones have work, a bed
//! in a home of their own or somewhere else, how many go out exploring, how many houses stand empty, and who rules.
use bloom_core::civ::arch::{Cat, ARCHES};
use bloom_core::civ::history::{History, Kind, NOW};
use bloom_core::civ::land::Land;
use bloom_core::life::{folk, person::Role, society::Society};
use bloom_core::time::Clock;
use bloom_core::world::{genesis::Genesis, map::Map};
use std::collections::BTreeMap;
use std::sync::Arc;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seed = a.first().and_then(|v| v.parse().ok()).unwrap_or(5);
    let set = Genesis::said(a.iter().skip(1).map(String::as_str));
    let map = Arc::new(Map::made(seed, &set));
    let h = History::write(&map);
    let land = Arc::new(Land::settle(map, h, &|_, _| {}));
    let clock = Clock::new(NOW, 4);
    let (people, lots) = folk::populate(&land, &clock, seed, &|_, _| {});
    let s = Society::new(land.clone(), clock, people, lots, seed);
    #[derive(Default)]
    struct Sum { places: usize, folk: usize, made: usize, grown: usize, work: usize, own: usize, bunk: usize, none: usize, far: usize, homes: usize, empty: usize, beds: u32, rulers: usize, shops: usize, unmanned: usize }
    let mut all: BTreeMap<(u8, u8), Sum> = BTreeMap::new();
    for p in land.history.living().filter(|p| p.culture < 9 && matches!(p.kind, Kind::Capital | Kind::Town | Kind::Village | Kind::Hamlet)) {
        let t = &land.towns[p.id as usize];
        let q = all.entry((match p.kind { Kind::Capital => 0, Kind::Town => 1, Kind::Village => 2, _ => 3 }, p.culture)).or_default();
        q.places += 1;
        for i in &s.towns[p.id as usize].folk {
            let m = s.p(*i);
            if m.made() { q.made += 1; continue }
            q.folk += 1;
            if !m.adult(&clock) { continue }
            q.grown += 1;
            q.work += m.post.is_some() as usize;
            q.far += (m.role == Role::Explorer) as usize;
            q.rulers += matches!(m.role, Role::Ruler | Role::Mayor) as usize;
            match m.home { None => q.none += 1, Some(h) if ARCHES[s.arch((h.town, h.lot)) as usize].cat == Cat::Home => q.own += 1, _ => q.bunk += 1 }
        }
        for (k, l) in t.lots.iter().enumerate().filter(|(k, _)| land.stands((p.id, *k as u16))) {
            if l.arch().cat == Cat::Home { q.homes += 1; q.beds += l.beds_for_locals(); } else if !l.arch().staff.is_empty() { q.shops += 1; q.unmanned += s.lots.get(&(p.id, k as u16)).is_none_or(|f| f.staff.is_empty()) as usize; }
        }
        q.empty += s.standing_empty(p.id as usize).len();
    }
    println!("kind people places | folk made | grown work own bunk none | explorers rulers | homes empty beds | shops unmanned");
    for ((k, c), q) in &all {
        println!("{} {c} {:3} | {:5} {:4} | {:5} {:5} {:5} {:4} {:3} | {:3} {:2} | {:5} {:5} {:6} | {:5} {:5}", ["city   ", "town   ", "village", "hamlet "][*k as usize], q.places, q.folk, q.made, q.grown, q.work, q.own, q.bunk, q.none, q.far, q.rulers, q.homes, q.empty, q.beds, q.shops, q.unmanned);
    }
    for c in 0..9u8 { if let Some(cap) = land.history.capital(c) { if !s.towns[cap.id as usize].folk.iter().any(|i| s.p(*i).role == Role::Ruler) { println!("nobody rules {}; there is {:?}", cap.name, land.towns[cap.id as usize].lots.iter().filter(|l| l.arch().staff.contains("ruler")).map(|l| l.arch().name).collect::<Vec<_>>()); } } }
}
