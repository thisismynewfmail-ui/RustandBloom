use std::sync::Arc; use world::block::*;
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let k = bloom_core::save::Keeper::new(&a[0]); let card = k.card().unwrap(); let map = Arc::new(bloom_core::world::map::Map::of(card.seed, card.version)); let land = k.land(map, &|_, _| {}).unwrap();
 let pts: Vec<Vec<f32>> = a[1..].iter().map(|s| s.split(',').map(|q| q.parse().unwrap()).collect()).collect();
 for (t, w) in land.towns.iter().enumerate() { for (i, l) in w.lots.iter().enumerate().filter(|(_, l)| [299u16, 301].contains(&l.order.arch)) { let s = l.stand; let (ww, dd) = s.span();
  for p in &pts { if p[0] >= s.x as f32 && p[2] >= s.z as f32 && p[0] < (s.x + ww) as f32 && p[2] < (s.z + dd) as f32 {
   let n = (l.order.arch == 301) as u8; let (x, z) = s.uncell(p[0].floor() as i32, p[2].floor() as i32); let y = p[1].floor() as i32 - s.y;
   let o = civ::plan::Order { arch: l.order.arch, culture: l.order.culture, tier: l.order.tier, seed: l.order.seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None }; let q = civ::plan::build(&o);
   println!("{t}/{i} {} rot {} entry {:?} (own {:?}): {p:?} is {x} {y} {z}", ["metro", "kuro"][n as usize], s.rot, l.entry, s.uncell(l.entry[0], l.entry[2]));
   for yy in y - 2..=y + 2 { let b = q.c.get(x, yy, z); println!("   {yy}: {}", if b == civ::canvas::KEEP { "keep".into() } else { format!("{}/{}", BLOCKS[id(b) as usize].name, meta(b)) }); }
  } } } } }
