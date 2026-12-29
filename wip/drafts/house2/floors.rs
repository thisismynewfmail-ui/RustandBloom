// floors metro|kuro every: squares on every floor on which somebody can stand, one in so many
use world::block::*; use civ::canvas::KEEP;
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let e: usize = a[1].parse().unwrap();
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); let h = civ::own::mill::numbers::house(n); let so = civ::own::mill::course::solid(n); let mut v = vec![]; let mut i = 0;
 for f in h.decks.iter().chain(h.hung).chain([&h.hall]) { for z in 1..h.d - 1 { for x in 1..h.w - 1 { let c = |y: i32| p.c.get(x, y, z);
  if c(*f) == KEEP || !stand_height(c(*f)).is_some_and(|v| v >= 0.94) || !(1..=2).all(|y| { let s = c(f + y); s == KEEP || s == AIR }) { continue; }
  if so.iter().chain(&p.c.props.iter().filter(|q| world::props::DEFS[q.kind as usize].solid).map(life::space::prop_box).collect::<Vec<_>>()).any(|b| b[0] < x as f32 + 0.85 && b[3] > x as f32 + 0.15 && b[2] < z as f32 + 0.85 && b[5] > z as f32 + 0.15 && b[1] < *f as f32 + 3.0 && b[4] > *f as f32 + 1.05) { continue; }
  let grate = meta(c(*f)) & 31 == shape::CEIL; i += 1; if i % e == 0 || grate && i % 2 == 0 { v.push(format!("[{x}, {}, {z}]", f + 1)); } } } }
 eprintln!("{} of {i} squares", v.len()); println!("[{}]", v.join(", ")); }
