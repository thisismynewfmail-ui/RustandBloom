fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let v: Vec<i32> = a[1..].iter().map(|q| q.parse().unwrap()).collect(); let b = civ::own::mill::course::busy(n);
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o);
 for y in v[4]..=v[5] { println!("y {y}, x from {}", v[0]); for z in v[1]..=v[3] { println!("{z:02} {}", (v[0]..=v[2]).map(|x| { let s = p.c.get(x, y, z); if s != civ::canvas::KEEP && s != 0 && !world::block::passable(s) { '#' } else if b.contains(&glam::IVec3::new(x, y, z)) { 'x' } else { '.' } }).collect::<String>()); } } }
