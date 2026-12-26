//! World map picture: `cargo run --example map seed out.ppm`
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(42);
    let m = bloom_core::world::map::Map::generate(seed);
    let mut b = b"P6\n512 512\n255\n".to_vec();
    b.extend(m.picture(512));
    std::fs::write(a.get(2).map(String::as_str).unwrap_or("map.ppm"), b).unwrap();
}
