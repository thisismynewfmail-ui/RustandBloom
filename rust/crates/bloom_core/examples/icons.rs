//! Contact sheet of item pictures: `cargo run --example icons -- out.ppm [first] [size] [columns]`
use bloom_core::life::item::{self, *};
use bloom_core::world::things;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize, d: i32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (first, size, cols) = (n(2, 2000), n(3, 48), n(4, 20));
    let ids: Vec<u16> = item::all().filter(|i| *i as i32 >= first && (*i as i32) / 1000 == first / 1000).collect();
    let rows = (ids.len() as i32 + cols - 1) / cols;
    let (w, h) = (cols * (size + 4), rows * (size + 4));
    let mut px = vec![[52u8, 46, 50]; (w * h) as usize];
    for (k, id) in ids.iter().enumerate() {
        let c = things::icon(*id, 1, size);
        let (ox, oy) = ((k as i32 % cols) * (size + 4) + 2, (k as i32 / cols) * (size + 4) + 2);
        for y in 0..size {
            for x in 0..size {
                let p = c.get(x, y);
                let q = &mut px[((oy + y) * w + ox + x) as usize];
                for i in 0..3 {
                    q[i] = (q[i] as u32 * (255 - p[3] as u32) / 255 + p[i] as u32 * p[3] as u32 / 255) as u8;
                }
            }
        }
    }
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    out.extend(px.iter().flatten());
    std::fs::write(&a[1], out).expect("written");
    let _ = WEAR0;
}
