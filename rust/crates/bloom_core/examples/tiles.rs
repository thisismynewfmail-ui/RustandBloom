//! Every texture as it looks on a wall: `cargo run -p bloom_core --example tiles -- out.ppm [first] [count] [columns]`.
//! Each is laid two by two, twice as large as life, on a checkered ground where it has holes.
use bloom_core::world::tex;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize, d: usize| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (first, count, cols) = (n(1, 0), n(2, 1000), n(3, 14));
    let all: Vec<_> = tex::names().zip(tex::all()).skip(first).take(count).collect();
    const S: usize = 128;
    const GAP: usize = 8;
    let rows = all.len().div_ceil(cols);
    let (w, h) = (cols * (S + GAP) + GAP, rows * (S + GAP) + GAP);
    let mut px = vec![24u8; w * h * 3];
    for (k, (name, c)) in all.iter().enumerate() {
        let (ox, oy) = (GAP + k % cols * (S + GAP), GAP + k / cols * (S + GAP));
        println!("{:3} row {:2} col {:2}  {name}", first + k, k / cols, k % cols);
        for y in 0..S {
            for x in 0..S {
                let p = c.get((x / 2 % 32) as i32, (y / 2 % 32) as i32);
                let back = if (x / 8 + y / 8) % 2 == 0 { 70.0 } else { 100.0 };
                // what takes the climate's colour is shown in a summer's
                let dye = if p[3] == tex::TINT { [0.55, 0.78, 0.36] } else { [1.0; 3] };
                let al = if matches!(p[3], tex::TINT | tex::GLOW) { 1.0 } else { p[3] as f32 / 255.0 };
                for i in 0..3 {
                    px[((oy + y) * w + ox + x) * 3 + i] = (p[i] as f32 * dye[i] * al + back * (1.0 - al)) as u8;
                }
            }
        }
    }
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    out.extend(px);
    std::fs::write(a.first().map_or("tiles.ppm", |s| s.as_str()), out).expect("cannot write there");
}
