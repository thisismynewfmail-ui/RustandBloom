// columns two by two that nothing goes through from the foundry up to the street: column metro|kuro
fn main() { use civ::own::mill::*; for n in 0..2u8 { let h = numbers::house(n); let full = course::busy(n);
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o);
 let within = |r: (i32, i32, i32, i32), x: i32, z: i32| x >= r.0 && x <= r.2 && z >= r.1 && z <= r.3;
 println!("house {n}: shaft {:?} stairs {:?} hoist {:?} riser {:?}", h.sh, h.stairs, h.hoist, h.riser);
 for z in 1..h.d - 1 { let s: String = (1..h.w - 1).map(|x| {
   if within(h.sh, x, z) { return ' ' } if h.stairs.iter().any(|(r, _)| within((r.0 - 1, r.1 - 1, r.2 + 1, r.3 + 1), x, z)) { return 's' }
   // how many heights are taken
   let mut k = 0; for y in h.hall + 1..=3 { let c = p.c.get(x, y, z); let deck = h.decks.contains(&y) || h.hung.contains(&y); if full.contains(&glam::IVec3::new(x, y, z)) || !deck && c != world::block::AIR && c != civ::canvas::KEEP && !world::block::passable(c) { k += 1; } }
   if k == 0 { '.' } else if k < 10 { (b'0' + k as u8) as char } else { '#' } }).collect(); println!("{z:02} {s}"); } } }
