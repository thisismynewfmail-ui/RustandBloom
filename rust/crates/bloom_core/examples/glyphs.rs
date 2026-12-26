//! Contact sheet of the interface's pictograms, flat, stamped and glowing:
//! `cargo run --release --example glyphs -- out.ppm`
use bloom_core::color::{Canvas, Rgb};
use bloom_core::world::{glyph, plate};

fn main() {
    let (s, cols) = (74, 21);
    let names: Vec<_> = glyph::names().collect();
    let rows = (names.len() as i32 + cols - 1) / cols;
    let (w, h) = (cols * s, rows * s * 2);
    let mut out = Canvas::filled(w, h, Rgb(0, 0, 0));
    let mut put = |c: Canvas, x: i32, y: i32, tint: [i32; 3]| {
        for j in 0..c.h {
            for i in 0..c.w {
                let p = c.get(i, j);
                let t = |k: usize| (p[k] as i32 * tint[k] / 255) as u8;
                out.over(x + i, y + j, Rgb(t(0), t(1), t(2)), p[3] as f32 / 255.0);
            }
        }
    };
    let white = [255; 3];
    for (k, n) in names.iter().enumerate() {
        let (x, y) = ((k as i32 % cols) * s, (k as i32 / cols) * s * 2);
        put(plate::draw("gkey", 70.0, 70.0, 0.0, 1.0), x + 2, y + 2, white);
        put(glyph::halo(n, 72), x + 1, y + 1, [0, 255, 190]);
        put(glyph::draw(n, 48), x + 13, y + 13, [0, 255, 190]);
        put(plate::draw("mkey", 70.0, 70.0, 0.0, 1.0), x + 2, y + s + 2, white);
        put(glyph::stamp(n, 46), x + 14, y + s + 14, white);
    }
    let mut f = format!("P6\n{w} {h}\n255\n").into_bytes();
    f.extend(out.px.iter().flat_map(|p| [p[0], p[1], p[2]]));
    std::fs::write(std::env::args().nth(1).expect("a path"), f).expect("written");
}
