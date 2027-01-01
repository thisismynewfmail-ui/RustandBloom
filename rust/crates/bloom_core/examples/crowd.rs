//! How much it costs to have so many people: `crowd [seed] [key=value…]` makes a world, says what is in it, how long that took and how much room it
//! takes, and lets a day go by.
use bloom_core::civ::{history::{History, Kind}, land::Land};
use bloom_core::life::{folk, society::Society};
use bloom_core::time::{Clock, DAY};
use bloom_core::world::{genesis::Genesis, map::Map};
use std::sync::Arc;
fn rss() -> f32 {
    std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split(' ').nth(1).and_then(|v| v.parse::<f32>().ok())).unwrap_or(0.0) * 4096.0 / 1e6
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seed = a.first().and_then(|s| s.parse().ok()).unwrap_or(5);
    let g = Genesis::said(a.iter().map(String::as_str));
    let t = std::time::Instant::now();
    let map = Arc::new(Map::made(seed, &g));
    println!("land {} ({} cells a side): {:.1} s, {:.0} MB", g.text(), map.side, t.elapsed().as_secs_f32(), rss());
    let t = std::time::Instant::now();
    let h = History::write(&map);
    for k in [Kind::Capital, Kind::Town, Kind::Village, Kind::Hamlet, Kind::Outpost, Kind::Ruin, Kind::Works] {
        let v: Vec<u32> = h.places.iter().filter(|p| p.kind == k).map(|p| p.people).collect();
        println!("  {k:?}: {} with {} people", v.len(), v.iter().sum::<u32>());
    }
    let mut by = std::collections::BTreeMap::new();
    for p in h.living().filter(|p| matches!(p.kind, Kind::Town | Kind::Village)) { *by.entry(format!("{:?}", p.calling)).or_insert(0) += 1; }
    println!("  they live by {by:?}; {} things are carried from one to another; {} events", h.routes.len(), h.events.len());
    println!("history: {:.1} s", t.elapsed().as_secs_f32());
    let t = std::time::Instant::now();
    let land = Arc::new(Land::settle(map, h, &|_, _| {}));
    let lots: usize = land.towns.iter().map(|t| t.lots.len()).sum();
    let spots: usize = land.towns.iter().map(|t| t.lots.iter().map(|l| l.spots.len()).sum::<usize>()).sum();
    let beds: u32 = land.towns.iter().map(|t| t.lots.iter().map(|l| l.beds_for_locals()).sum::<u32>()).sum();
    println!("towns: {:.1} s, {lots} buildings, {spots} spots, {beds} beds, {:.0} MB", t.elapsed().as_secs_f32(), rss());
    if a.iter().any(|w| w == "nobody") { return }
    let was = rss();
    let t = std::time::Instant::now();
    let clock = Clock::new(bloom_core::civ::history::NOW, 4);
    let (people, lots) = folk::populate(&land, &clock, seed, &|_, _| {});
    let n = people.len();
    println!("{n} people: {:.1} s, {:.1} KB each", t.elapsed().as_secs_f32(), (rss() - was) * 1000.0 / n as f32);
    let t = std::time::Instant::now();
    let mut s = Society::new(land, clock, people, lots, seed);
    println!("together: {:.1} s, {:.0} MB", t.elapsed().as_secs_f32(), rss());
    let from = s.clock.t;
    for d in 1..=2 {
        let t = std::time::Instant::now();
        let k = s.advance(from + d as f64 * DAY);
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        println!("day {d}: {k} things happened in {ms:.0} ms: {:.2} us a head and hour, {:.0} MB", ms * 1000.0 / n as f32 / 24.0, rss());
    }
}
