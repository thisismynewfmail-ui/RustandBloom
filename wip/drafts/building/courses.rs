//! Lays the ways of both houses that are not laid yet: courses [metro|kuro] [anew] -> mill/courses.txt
pub use bloom_core::{civ, noise, rng, world};
mod mill;
use bloom_core::civ::{own::kit::Work, plan::Order, style::*};
use bloom_core::rng::Rng;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let keep = if a.iter().any(|v| v == "anew") { String::new() } else { std::fs::read_to_string("mill/courses.txt").unwrap_or_default() };
    let mut out = String::new();
    for n in 0..2u8 {
        let name = ["metro", "kuro"][n as usize];
        if a.first().is_some_and(|v| v != name && v != "anew") { out += &std::fs::read_to_string("mill/courses.txt").unwrap().lines().filter(|l| l.starts_with(name)).map(|l| format!("{l}\n")).collect::<String>(); continue }
        let h = mill::numbers::house(n);
        let o = Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { KURO } else { METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
        let mut r = Rng::new(5); let s = style_as(o.culture, 2, 0, 3); let mut k = Work::new(&o, &s, h.w, h.d, &mut r);
        mill::bare(&mut k, h, &mill::Layout::new(n, ""));
        let t = std::time::Instant::now();
        out += &mill::course::lay_all(n, &k.c, &keep, &mut |s| println!("{s}"));
        eprintln!("{name}: {:.1} s", t.elapsed().as_secs_f32());
    }
    std::fs::write("mill/courses.txt", out).unwrap();
}
