fn main() { // propsat metro x y z r
 let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let v: Vec<f32> = a[1..].iter().map(|q| q.parse().unwrap()).collect();
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); for q in &p.c.props { let d = glam::Vec3::from(q.pos).distance(glam::Vec3::new(v[0], v[1], v[2])); if d < v[3] { println!("{:.1}: {} at {:?} yaw {:.1}", d, world::props::DEFS[q.kind as usize].name, q.pos, q.yaw); } } }
