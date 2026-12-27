//! The signs of settlements as they stand on the map: `cargo run --profile quick --example seals -- out.ppm [scale]`. A row for each
//! sort of place, then sizes, realms and what is known of them, at the sizes they are really drawn.
use bloom_core::color::{Canvas, Rgb};
use bloom_core::life::bearings::{Ken, Sort};
use bloom_core::world::seals::{seal, SPAN};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let k: i32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let (w, h) = (900, 560);
    let mut out = Canvas::filled(w, h, Rgb(4, 40, 34));
    let mut put = |c: Canvas, x: i32, y: i32| {
        for j in 0..c.h {
            for i in 0..c.w {
                let p = c.get(i, j);
                out.over(x - c.w / 2 + i, y - c.h / 2 + j, Rgb(p[0], p[1], p[2]), p[3] as f32 / 255.0);
            }
        }
    };
    let px = |z: usize, base: f32| (base * SPAN[z]) as i32;
    for (i, s) in Sort::ALL.iter().enumerate() {
        let x = 34 + i as i32 * 62;
        let z = match s { Sort::Metropolis => 5, Sort::City => 4, Sort::Town => 3, Sort::Hamlet => 1, Sort::Camp => 0, Sort::Ruins => 2, _ => 2 };
        let gone = *s == Sort::Ruins;
        put(seal(*s, z as u8, (i % 9) as u8, Ken::Been, gone, 58), x, 40);
        put(seal(*s, z as u8, (i % 9) as u8, Ken::Been, gone, px(z, 32.0)), x, 100);
        put(seal(*s, z as u8, (i % 9) as u8, Ken::Seen, gone, px(z, 32.0)), x, 145);
        put(seal(*s, z as u8, (i % 9) as u8, Ken::Told, gone, px(z, 32.0)), x, 190);
        put(seal(*s, z as u8, (i % 9) as u8, Ken::Been, gone, px(z, 22.0)), x, 228);
    }
    for z in 0..6usize {
        for r in 0..10 {
            put(seal(if r == 9 { Sort::Works } else { [Sort::Camp, Sort::Hamlet, Sort::Village, Sort::Town, Sort::City, Sort::Metropolis][z] }, z as u8, r as u8, Ken::Been, false, px(z, 36.0)), 40 + r * 62, 270 + z as i32 * 52);
        }
    }
    let mut f = format!("P6\n{} {}\n255\n", w * k, h * k).into_bytes();
    for y in 0..h * k {
        for x in 0..w * k {
            let p = out.get(x / k, y / k);
            f.extend([p[0], p[1], p[2]]);
        }
    }
    std::fs::write(a.get(1).expect("a path"), f).expect("written");
}
