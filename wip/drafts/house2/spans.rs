use life::space::{step, Legs};
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let v: Vec<i32> = a[1..6].iter().map(|q| q.parse().unwrap()).collect(); let tall: f32 = a[6].parse().unwrap();
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); let legs = Legs { tall, swim: false, crawl: false, jump: false, arms: false, rungs: false, key: true, drop: 1.2, ..Default::default() };
 let w = civ::ways::Walk::among(&p.c, &legs, civ::own::mill::course::solid(n));
 for z in v[2]..=v[4] { for x in v[1]..=v[3] { for i in w.at(x, z) { let s = &w.v[i]; if s.y as i32 - p.c.below != v[0] { continue; } let out: Vec<String> = (0..4).map(|d| { let (a, b) = world::block::DIR[d]; let t = w.at(x + a, z + b).find(|j| (w.v[*j].height() - s.height()).abs() < 1.1); match t { None => "none".into(), Some(j) => format!("{}{}", if s.lets_out(d, false) { "" } else { "shut " }, step(s, &w.v[j], d, &legs).is_some()) } }).collect(); println!("{x} {z}: clear {} flags {:b} seen {} | N E S W {out:?}", s.clear, s.flags, w.seen[i]); } } }
}
