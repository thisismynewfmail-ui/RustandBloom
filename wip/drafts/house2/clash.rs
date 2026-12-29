// which machines of a house stick in one another: pairs of lumps (thicker than a hand) that share more than so much
fn main() {
 for n in 0..2u8 { let l = civ::own::mill::layout(n);
  let lumps: Vec<Vec<(glam::Vec3, glam::Vec3, String)>> = l.machines.iter().map(|m| { let Some(k) = bloom_mill::station::by_id(m.make) else { return vec![] }; let r = k.bones(&m.spec); let f = r.solve(&r.still(), &[]);
   r.lumps.iter().map(|q| { let t = m.at * f.bones[q.bone as usize]; let v: Vec<glam::Vec3> = (0..8).map(|i| t.transform_point3(glam::Vec3::new(if i & 1 == 0 { q.lo.x } else { q.hi.x }, if i & 2 == 0 { q.lo.y } else { q.hi.y }, if i & 4 == 0 { q.lo.z } else { q.hi.z }))).collect(); let (a, b) = v.iter().fold((glam::Vec3::MAX, glam::Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p))); (a, b, r.bones[q.bone as usize].name.to_string()) }).collect() }).collect();
  for i in 0..l.machines.len() { for j in i + 1..l.machines.len() { let mut much = vec![];
    for a in &lumps[i] { for b in &lumps[j] { let (lo, hi) = (a.0.max(b.0), a.1.min(b.1)); let d = hi - lo; if d.min_element() > 0.12 { much.push((d.x * d.y * d.z, lo, hi, a.2.clone(), b.2.clone())); } } }
    much.sort_by(|a, b| b.0.total_cmp(&a.0));
    if let Some(q) = much.first() { println!("{} {} / {}: {} pairs, {:.2} m3 at {:.1}..{:.1} ({} in {})", ["metro", "kuro"][n as usize], l.machines[i].id, l.machines[j].id, much.len(), q.0, q.1, q.2, q.3, q.4); }
  } } }
}
