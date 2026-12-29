// route metro|kuro x,y,z|desk ..: on foot from one to the next, step by step: json
use civ::own::mill::{numbers::house, layout};
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8;
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); let legs = life::space::Legs { tall: 1.7, swim: false, crawl: false, jump: false, arms: false, rungs: false, key: true, drop: 1.2, ..Default::default() };
 let w = civ::ways::Walk::among(&p.c, &legs, civ::own::mill::course::solid(n)); let l = layout(n);
 let at = |s: &str| -> (i32, f32, i32) { let v: Vec<f32> = s.split(',').filter_map(|q| q.parse().ok()).collect(); if v.len() == 3 { return (v[0] as i32, v[1], v[2] as i32); } let h = l.machines.iter().find(|m| m.id == s).unwrap_or_else(|| panic!("no {s}")).hand(); (h.x.floor() as i32, h.y, h.z.floor() as i32) };
 let mut from = at(&a[1]); let mut path = vec![[from.0 as f32 + 0.5, from.1, from.2 as f32 + 0.5]]; let mut goals = vec![];
 for g in &a[2..] { let to = at(g); match w.route(&legs, from, to) { None => eprintln!("no way to {g} {to:?} from {from:?}"), Some(v) => { eprintln!("{g}: {} steps, to {:?}, {:?} is where one wants to be", v.len(), v.last(), to); path.extend(v.iter().skip(1).map(|c| [c.0 as f32 + 0.5, c.1, c.2 as f32 + 0.5])); goals.push(format!("[{}, \"{g}\"]", path.len() - 1)); from = *v.last().unwrap(); } } }
 println!("{{\"path\": [{}], \"goals\": [{}]}}", path.iter().map(|c| format!("[{}, {:.2}, {}]", c[0], c[1], c[2])).collect::<Vec<_>>().join(", "), goals.join(", ")); }
