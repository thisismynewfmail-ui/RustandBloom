fn main() { // lumps of a machine by height: below kuro hopper [y]
 let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let l = civ::own::mill::layout(n); let y: f32 = a[2].parse().unwrap(); let up = a.len() > 3;
 let m = l.machine(&a[1]).unwrap(); let r = bloom_mill::station::by_id(m.make).unwrap().bones(&m.spec); let f = r.solve(&r.still(), &[]);
 let mut all = std::collections::BTreeMap::new();
 for q in &r.lumps { let t = m.at * f.bones[q.bone as usize]; let v: Vec<glam::Vec3> = (0..8).map(|i| t.transform_point3(glam::Vec3::new(if i & 1 == 0 { q.lo.x } else { q.hi.x }, if i & 2 == 0 { q.lo.y } else { q.hi.y }, if i & 4 == 0 { q.lo.z } else { q.hi.z }))).collect(); let (a, b) = v.iter().fold((glam::Vec3::MAX, glam::Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
  if if up { b.y > y } else { a.y < y } { let e = all.entry(r.bones[q.bone as usize].name.to_string()).or_insert((a, b, 0)); e.0 = e.0.min(a); e.1 = e.1.max(b); e.2 += 1; } }
 println!("{} at {:.1}, variant {:?}", m.id, m.at.translation, m.spec);
 for (k, v) in all { println!("  {k}: {:.1} .. {:.1} ({})", v.0, v.1, v.2); }
 for p in &m.places { let q = m.at.transform_point3(p.1.into()); println!("  place {} {:.1}", p.0, q); }
}
