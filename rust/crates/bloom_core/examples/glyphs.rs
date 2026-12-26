//! Contact sheet of interface pictograms: `cargo run --example glyphs -- out.ppm`
use bloom_core::world::glyph;
fn main() {
    let s = 56;
    let cols = 14;
    let rows = (glyph::NAMES.len() as i32 + cols - 1) / cols;
    let (w, h) = (cols * s, rows * s);
    let mut px = vec![[118u8, 122, 200]; (w * h) as usize];
    for (k, n) in glyph::NAMES.iter().enumerate() {
        let c = glyph::draw(n, 48);
        let (ox, oy) = ((k as i32 % cols) * s + 4, (k as i32 / cols) * s + 4);
        for y in 0..48 {
            for x in 0..48 {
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
    std::fs::write(std::env::args().nth(1).expect("a path"), out).expect("written");
}
