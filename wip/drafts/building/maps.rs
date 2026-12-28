mod mill;
use bloom_core::civ::{canvas::*, own::kit::Work, plan::Order, style::*};
use bloom_core::world::block::*;
use bloom_core::rng::Rng;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let kuro = a[0] == "kuro";
    let h = if kuro { mill::kuro() } else { mill::metro() };
    let o = Order { arch: if kuro { 301 } else { 299 }, culture: if kuro { KURO } else { METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
    let mut r = Rng::new(5);
    let s = style_as(o.culture, 2, 0, 3);
    let mut k = Work::new(&o, &s, h.w, h.d, &mut r);
    let t = std::time::Instant::now();
    mill::draw(&mut k, &h);
    eprintln!("{:.0} ms", t.elapsed().as_secs_f32() * 1e3);
    let ys: Vec<i32> = a[1..].iter().filter_map(|v| v.parse().ok()).collect();
    for y in ys {
        println!("deck {y}   {}", (0..h.w).map(|x| char::from(b'0' + (x % 10) as u8)).collect::<String>());
        for z in 0..h.d {
            let row: String = (0..h.w).map(|x| {
                let (f, s, s2) = (k.c.get(x, y, z), k.c.get(x, y + 1, z), k.c.get(x, y + 2, z));
                let kd = fast()[id(s) as usize].kind;
                if s != KEEP && full_opaque(s) { '#' } else if kd == Kind::Door { 'D' } else if s != KEEP && s != AIR && matches!(meta(s) & 31, 3..=6) { '/' } else if s != KEEP && leaves(s) { 'r' } else if s != KEEP && !passable(s) { '+' } else if f == AIR || f == KEEP { ' ' } else if s2 != KEEP && full_opaque(s2) { '=' } else if full_opaque(f) { '.' } else { ',' }
            }).collect();
            println!("  z{z:02}     {row}");
        }
    }
}
fn leaves(s: State) -> bool { matches!(fast()[id(s) as usize].kind, Kind::Mat | Kind::Glass) && matches!(meta(s) & 31, 22..=25 | 28..=31) }
