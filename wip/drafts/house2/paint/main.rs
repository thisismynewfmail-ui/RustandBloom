#![allow(warnings)]
pub use bloom_core::{color, noise, rng};
mod tex;
/// A sheet of the squares whose names begin with one of the words, each three by three beside itself, `k` times as large: sheet out.ppm k cols words..
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (k, cols): (i32, i32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let rep: i32 = std::env::var("REP").ok().and_then(|v| v.parse().ok()).unwrap_or(2);
    let v: Vec<(&str, &color::Canvas)> = tex::names().zip(tex::all()).filter(|(n, _)| a[3..].iter().any(|w| n.starts_with(w.as_str()))).collect();
    let v: Vec<_> = if a[3..].iter().any(|w| w.starts_with('=')) { a[3..].iter().filter_map(|w| { let w = w.trim_start_matches('='); tex::names().zip(tex::all()).find(|q| q.0 == w) }).collect() } else { v };
    let s = 32 * k * rep; let gap = 6; let rows = (v.len() as i32 + cols - 1) / cols;
    let (w, h) = (cols * (s + gap) + gap, rows * (s + gap) + gap);
    let mut px = vec![40u8; (w * h * 3) as usize];
    for (i, (n, c)) in v.iter().enumerate() { let (ox, oy) = (gap + i as i32 % cols * (s + gap), gap + i as i32 / cols * (s + gap)); println!("{} {}: {n}", i as i32 / cols, i as i32 % cols);
        for y in 0..s { for x in 0..s { let p = c.get(x / k % 32, y / k % 32); let o = ((oy + y) * w + ox + x) as usize * 3; let b = if (x / 8 + y / 8) % 2 == 0 { 70 } else { 90 }; for q in 0..3 { px[o + q] = if p[3] < 40 { b } else { p[q] }; } } } }
    let mut f = format!("P6 {w} {h} 255\n").into_bytes(); f.extend(px); std::fs::write(&a[0], f).unwrap();
}
