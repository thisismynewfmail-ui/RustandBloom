//! Contact sheet of every texture: `cargo run --example atlas out.ppm`
use bloom_core::color::{Canvas, Rgb};
use bloom_core::world::tex;
fn main() {
    let out = std::env::args().nth(1).unwrap_or("atlas.ppm".into());
    let a = tex::all();
    let w = 24;
    let h = (a.len() as i32 + w - 1) / w;
    let mut s = Canvas::filled(w * 34, h * 34, Rgb::hex(0x30343C));
    for (i, c) in a.iter().enumerate() {
        let (ox, oy) = ((i as i32 % w) * 34 + 1, (i as i32 / w) * 34 + 1);
        for y in 0..32 {
            for x in 0..32 {
                let p = c.get(x, y);
                let mut q = Rgb(p[0], p[1], p[2]);
                if p[3] == tex::TINT {
                    q = q.mul(Rgb::hex(0x8FBF5A));
                }
                if p[3] > 0 {
                    s.over(ox + x, oy + y, q, if p[3] < 199 { p[3] as f32 / 255.0 } else { 1.0 });
                }
            }
        }
    }
    let mut b = format!("P6\n{} {}\n255\n", s.w, s.h).into_bytes();
    s.px.iter().for_each(|p| b.extend_from_slice(&p[..3]));
    std::fs::write(out, b).unwrap();
    println!("{} textures", a.len());
}
