//! What the interface is made of, laid out as it is in the game, to judge it by without starting
//! one: `cargo run --release --example looks -- out.ppm`
use bloom_core::color::{Canvas, Rgb};
use bloom_core::world::plate::{self, BELT};

fn main() {
    let (w, h) = (1600, 900);
    let mut out = Canvas::filled(w, h, Rgb(74, 104, 150));
    let mut put = |c: Canvas, x: f32, y: f32| {
        for j in 0..c.h {
            for i in 0..c.w {
                let p = c.get(i, j);
                let (x, y) = (x.round() as i32 + i, y.round() as i32 + j);
                if x >= 0 && y >= 0 && x < w && y < h {
                    out.over(x, y, Rgb(p[0], p[1], p[2]), p[3] as f32 / 255.0);
                }
            }
        }
    };
    let mut p = |kind: &str, x: f32, y: f32, w: f32, h: f32, t: f32| put(plate::draw(kind, w, h, t, 1.0), x, y);
    // the console on the left
    let y = 787.0;
    p("console", 8.0, y, 495.0, 107.0, 1.0);
    for (i, (k, v)) in [("bar_green", 1.0), ("bar_red", 0.7), ("bar_amber", 0.4)].iter().enumerate() {
        let y = y + 27.0 + i as f32 * 24.0;
        p("cell", 19.0, y, 174.0, 21.0, 0.0);
        p(k, 20.0, y + 1.0, 172.0 * v, 19.0, 0.0);
        p("cell", 199.0, y, 45.0, 21.0, 0.0);
    }
    p("ckey", 251.5, y + 26.5, 53.0, 68.5, 0.0);
    p("ckey_hot", 307.5, y + 26.5, 51.5, 33.0, 0.0);
    p("ckey_on", 307.5, y + 61.5, 51.5, 33.5, 0.0);
    p("cell", 365.6, y + 26.5, 65.0, 68.0, 1.0);
    // the belt
    p("belt", 555.7, 819.4, 488.5, 75.0, 0.0);
    p("slab", 555.7 + BELT[0], 740.0, 60.0, 50.0, 0.0);
    // the console on the right
    p("console", 1226.3, y, 366.0, 107.0, -1.0);
    for i in 0..3 {
        p("cell", 1236.6 + i as f32 * 59.0, y + 26.5, 55.0, 68.0, 1.0);
    }
    p("cell", 1416.6, y + 26.5, 165.0, 68.0, 0.0);
    // above
    p("roof", 459.5, 0.0, 681.0, 53.0, 0.0);
    p("bezel", 1392.0, 8.0, 200.0, 154.0, 0.0);
    // the window over the console
    p("window", 6.0, 560.0, 432.0, 228.0, 133.0);
    p("lkey", 389.0, 570.0, 37.5, 36.0, 0.0);
    for (i, k) in ["card", "card", "card_hot", "card", "card_amber", "card_red"].iter().enumerate() {
        p(k, 129.0 + (i % 2) as f32 * 125.0, 626.0 + (i / 2) as f32 * 49.0, 121.0, 45.0, 0.0);
    }
    // and a large one, with a panel in it
    p("window", 500.0, 120.0, 820.0, 560.0, 250.0);
    p("lkey", 1271.0, 130.0, 37.5, 36.0, 0.0);
    p("panel", 530.0, 150.0, 214.0, 420.0, 0.0);
    let (mut x, mut y) = (770.0, 160.0);
    for k in plate::KINDS.iter().filter(|k| !["window", "signed", "console", "belt", "roof", "bezel", "panel"].contains(k)) {
        let (cw, ch) = if k.starts_with("bar") { (110.0, 19.0) } else if k.starts_with("lamp") { (110.0, 7.0) } else { (74.0, 34.0) };
        if x + cw > 1240.0 {
            (x, y) = (770.0, y + 42.0);
        }
        p(k, x, y, cw, ch, if *k == "help" { 40.0 } else { 0.0 });
        x += cw + 8.0;
    }
    let mut f = format!("P6\n{w} {h}\n255\n").into_bytes();
    f.extend(out.px.iter().flat_map(|p| [p[0], p[1], p[2]]));
    std::fs::write(std::env::args().nth(1).expect("a path"), f).expect("written");
}
