//! The chart of a world: `cargo run --profile quick --example map -- seed out.ppm [zoom x z] [roads] [size=8000 shape=isles preset=orchard ...]`.
//! `zoom` 1 is all of it, and `x`, `z` are the middle of what is looked at, in metres; with `roads` the towns are settled first, which takes a while.
//! What it is made with is said as in the menu, by the names in `world::genesis`.
use bloom_core::civ::history::History;
use bloom_core::civ::land::{node, Land};
use bloom_core::world::chart::{self, Layers, View, Way};
use bloom_core::world::genesis::Genesis;
use bloom_core::world::map::Map;
use bloom_core::world::plate;
use std::sync::Arc;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Arc::new(Map::made(a.get(1).and_then(|s| s.parse().ok()).unwrap_or(42), &Genesis::said(a.iter().map(String::as_str))));
    let num = |i: usize, d: f32| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (n, side) = (1024, m.metres());
    let step = side / n as f32 / num(3, 1.0);
    let (x, z) = (num(4, side * 0.5) - step * n as f32 * 0.5, num(5, side * 0.5) - step * n as f32 * 0.5);
    let mut roads: Vec<Way> = vec![];
    if a.iter().any(|s| s == "roads") {
        let l = Land::settle(m.clone(), History::write(&m), &|_, _| {});
        let at = |i: usize| { let p = node(&m, i); [p.0, p.1] };
        for a in 0..m.cells() {
            roads.extend(l.roads.onward(a).into_iter().filter(|b| *b > a).map(|b| (at(a), at(b))));
        }
    }
    let t = std::time::Instant::now();
    let (under, c) = (plate::circuit(256), chart::draw(&m, &View { x, z, step, w: n, h: n }, &roads, &[], Layers::default()));
    eprintln!("drawn in {:?}", t.elapsed());
    let mut out = format!("P6\n{n} {n}\n255\n").into_bytes();
    for y in 0..n {
        for x in 0..n {
            let (p, q) = (c.get(x, y), under.get(x % 256, y % 256));
            out.extend((0..3).map(|i| ((p[i] as u32 * p[3] as u32 + q[i] as u32 * (255 - p[3] as u32)) / 255) as u8));
        }
    }
    std::fs::write(a.get(2).map_or("map.ppm", String::as_str), out).expect("written");
}
