//! The chart of a world: `cargo run --release --example map seed out.ppm`
use bloom_core::world::chart::{self, View};
use bloom_core::world::map::{Map, CELL, MAP};
use bloom_core::world::plate;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Map::generate(a.get(1).and_then(|s| s.parse().ok()).unwrap_or(42));
    let n = 1024;
    let (under, c) = (plate::circuit(256), chart::draw(&m, &View { x: 0.0, z: 0.0, step: MAP as f32 * CELL / n as f32, w: n, h: n }, &[]));
    let mut out = format!("P6\n{n} {n}\n255\n").into_bytes();
    for y in 0..n {
        for x in 0..n {
            let (p, q) = (c.get(x, y), under.get(x % 256, y % 256));
            out.extend((0..3).map(|i| ((p[i] as u32 * p[3] as u32 + q[i] as u32 * (255 - p[3] as u32)) / 255) as u8));
        }
    }
    std::fs::write(a.get(2).map_or("map.ppm", String::as_str), out).expect("written");
}
