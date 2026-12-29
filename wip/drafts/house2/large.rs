use world::block::*; use civ::canvas::KEEP; use world::props::DEFS; use life::space::prop_box; use std::collections::{BTreeSet, VecDeque};
fn main() { for n in 0..2u8 {
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); let c = &p.c;
 let furn: Vec<[f32; 6]> = c.props.iter().filter(|q| DEFS[q.kind as usize].solid && (0.0..2.0).contains(&q.pos[1])).map(prop_box).collect();
 let block = |x: i32, z: i32| (1..=3).all(|y| { let s = c.get(x, y, z); matches!(s, AIR | KEEP) || passable(s) && fast()[id(s) as usize].kind != Kind::Door });
 let under = |x: i32, z: i32| furn.iter().any(|b| x as f32 + 0.95 > b[0] && (x as f32 + 0.05) < b[3] && z as f32 + 0.95 > b[2] && (z as f32 + 0.05) < b[5]);
 let free = |x: i32, z: i32| x >= 0 && z >= 0 && x < c.w && z < c.d && block(x, z) && !under(x, z);
 let mut seen = BTreeSet::new(); let mut open: VecDeque<(i32, i32)> = (0..c.w).filter(|x| free(*x, 0)).map(|x| (x, 0)).collect();
 while let Some((x, z)) = open.pop_front() { for (a, b) in DIR { if free(x + a, z + b) && seen.insert((x + a, z + b)) { open.push_back((x + a, z + b)); } } }
 for r in c.rooms.iter().filter(|r| r.kind == "intake" || r.kind == "scrapyard" || r.kind == "partsyard") { println!("{} {:?}", r.kind, (r.x0, r.z0, r.x1, r.z1, r.y)); }
 println!("   {}", (0..c.w).map(|x| char::from_digit((x % 10) as u32, 10).unwrap()).collect::<String>());
 for z in 0..14 { println!("{z:02} {}", (0..c.w).map(|x| if seen.contains(&(x, z)) { '.' } else if free(x, z) { 'o' } else if !block(x, z) { let s = c.get(x, 1, z); if s != KEEP && fast()[id(s) as usize].kind == Kind::Door { 'D' } else if matches!(s, AIR | KEEP) || passable(s) { '^' } else { '#' } } else { 'f' }).collect::<String>()); }
} }
