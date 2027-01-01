//! What is in a house: `rooms arch culture w d high tier seed`. A scratch tool.
use bloom_core::civ::{arch, canvas::Stand, plan::Order, town};
fn main() {
    let a: Vec<i64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let g = |i: usize, d: i64| a.get(i).copied().unwrap_or(d);
    let o = Order { arch: g(0, 6) as u16, culture: g(1, 1) as u8, tier: g(5, 2) as u8, seed: g(6, 3) as u64, attached: [false, true, false, true], w: g(2, 16) as i32, d: g(3, 15) as i32, look: 0, wear: 0, fit: None, form: 77 + g(6, 3) as u64 * 0x9E37_79B9, face: 0, high: g(4, 5) as u8 };
    let p = bloom_core::civ::plan::build(&o);
    println!("{} {}x{}", arch::ARCHES[o.arch as usize].name, p.c.w, p.c.d);
    let mut r: Vec<_> = p.c.rooms.iter().map(|r| (r.y, r.unit, r.kind, r.x0, r.z0, r.x1, r.z1)).collect();
    r.sort();
    for q in r { println!("  y{:3} unit {:2} {:10} {:2},{:2} - {:2},{:2}  {} m2", q.0, q.1, q.2, q.3, q.4, q.5, q.6, (q.5 - q.3 + 1) * (q.6 - q.4 + 1)); }
    if let Some(y) = a.get(7) {
        use bloom_core::world::block::*;
        for z in 0..p.c.d {
            let line: String = (0..p.c.w).map(|x| {
                let s = p.c.get(x, *y as i32, z);
                let k = fast()[id(s) as usize].kind;
                let on = p.c.props.iter().find(|q| q.pos[0] as i32 == x && q.pos[2] as i32 == z && (q.pos[1] - *y as f32).abs() < 1.2);
                if k == Kind::Door { 'D' } else if s == AIR { on.map_or('.', |q| q.def().name.chars().next().unwrap_or('?')) } else if format!("{:?}", k).contains("Glass") { '=' } else if full_opaque(s) { '#' } else { '+' }
            }).collect();
            println!("  {line}");
        }
    }
    let l = town::inspect(&o, Stand { x: 0, y: 64, z: 0, rot: 0, w: p.c.w, d: p.c.d });
    println!("beds {} seats {}", l.beds(), l.spots.iter().filter(|s| matches!(s.what, town::SpotKind::Seat)).count());
    for s in l.spots.iter().filter(|s| matches!(s.what, town::SpotKind::Bed(_))) { println!("  bed at {:?} in {} unit {}", s.at, s.room, s.unit); }
}
