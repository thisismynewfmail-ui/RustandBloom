//! Contact sheet of the interface's painted pictograms, in four sizes:
//! `cargo run --release --example emblems -- out.ppm`
use bloom_core::color::{Canvas, Rgb};
use bloom_core::world::emblem;

fn main() {
    let (cw, ch, cols) = (150, 104, 13);
    let names: Vec<_> = emblem::names().collect();
    let rows = (names.len() as i32 + cols - 1) / cols;
    let (w, h) = (cols * cw, rows * ch);
    let mut out = Canvas::filled(w, h, Rgb(18, 20, 26));
    for (k, n) in names.iter().enumerate() {
        let (x, y) = ((k as i32 % cols) * cw, (k as i32 / cols) * ch);
        for j in 0..ch - 4 {
            for i in 0..cw - 4 {
                let c = if j < 56 { Rgb(0, 64, 47) } else { Rgb(74, 104, 150) };
                out.over(x + i, y + j, c, 1.0);
            }
        }
        for (dx, dy, s) in [(4, 4, 48), (58, 8, 40), (104, 14, 24), (8, 66, 24), (42, 68, 18), (70, 70, 16), (96, 70, 14)] {
            let c = emblem::paint(n, s, 0x05C294);
            for j in 0..s {
                for i in 0..s {
                    let p = c.get(i, j);
                    out.over(x + dx + i, y + dy + j, Rgb(p[0], p[1], p[2]), p[3] as f32 / 255.0);
                }
            }
        }
    }
    let mut f = format!("P6\n{w} {h}\n255\n").into_bytes();
    f.extend(out.px.iter().flat_map(|p| [p[0], p[1], p[2]]));
    std::fs::write(std::env::args().nth(1).expect("a path"), f).expect("written");
    println!("{}", names.join(" "));
}
