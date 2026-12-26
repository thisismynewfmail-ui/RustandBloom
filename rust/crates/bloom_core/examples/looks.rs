//! What the interface is made of, on one sheet, to judge it by without starting the game:
//! `cargo run --release --example looks -- out.ppm`
use bloom_core::color::Canvas;
use bloom_core::world::plate;

fn main() {
    let (w, h) = (1600, 1000);
    let mut out = Canvas::filled(w, h, bloom_core::color::Rgb(70, 22, 24));
    let px = 1.0;
    let mut put = |c: Canvas, x: i32, y: i32| {
        for j in 0..c.h {
            for i in 0..c.w {
                let p = c.get(i, j);
                out.over(x + i, y + j, bloom_core::color::Rgb(p[0], p[1], p[2]), p[3] as f32 / 255.0);
            }
        }
    };
    let mut glass = Canvas::filled(560, 360, bloom_core::color::Rgb(0, 0, 0));
    glass.px.iter_mut().for_each(|p| p[3] = 255);
    put(glass, 26, 24);
    put(plate::draw("window", 620.0, 400.0, 190.0, px), 10, 10);
    put(plate::draw("help", 300.0, 120.0, 90.0, px), 660, 20);
    put(plate::draw("tray", 480.0, 84.0, 1.0, px), 660, 160);
    put(plate::draw("tray", 480.0, 84.0, -1.0, px), 660, 260);
    put(plate::draw("dial", 204.0, 204.0, 0.0, px), 1180, 20);
    put(plate::draw("scope", 168.0, 168.0, 0.0, px), 1400, 30);
    put(plate::draw("strip", 300.0, 40.0, 0.0, px), 660, 360);
    let mut x = 20;
    for (i, k) in plate::KINDS.iter().filter(|k| !["window", "help", "tray", "dial", "scope", "strip"].contains(k)).enumerate() {
        let (cw, ch) = if k.starts_with("bar") { (190.0, 24.0) } else if k.starts_with("lamp") { (120.0, 5.0) } else if *k == "tube" { (40.0, 90.0) } else { (90.0, 44.0) };
        let y = 430 + (i as i32 / 8) * 105;
        if i % 8 == 0 {
            x = 20;
        }
        put(plate::draw(k, cw, ch, 0.0, px), x, y);
        x += cw as i32 + 14;
    }
    let mut f = format!("P6\n{w} {h}\n255\n").into_bytes();
    f.extend(out.px.iter().flat_map(|p| [p[0], p[1], p[2]]));
    std::fs::write(std::env::args().nth(1).expect("a path"), f).expect("written");
}
