fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let v: Vec<f32> = a[1..7].iter().map(|q| q.parse().unwrap()).collect();
 let l = civ::own::mill::layout(n);
 for m in &l.machines { let Some(k) = bloom_mill::station::by_id(m.make) else { continue }; for b in k.bones(&m.spec).solid.iter().map(|b| civ::own::mill::course::boxed(&m.at, b)) { if (0..3).all(|i| b[i] < v[i + 3] && b[i + 3] > v[i]) { println!("{} {b:.1?}", m.id); } } } }
