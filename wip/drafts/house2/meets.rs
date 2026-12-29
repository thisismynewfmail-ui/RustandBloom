fn main() { // which lumps of a machine are in a box: meets kuro cast x0 y0 z0 x1 y1 z1; and its extents near the floor
 let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let l = civ::own::mill::layout(n);
 let m = l.machine(&a[1]).unwrap(); let r = bloom_mill::station::by_id(m.make).unwrap().bones(&m.spec); let f = r.solve(&r.still(), &[]);
 let mut lo = glam::Vec3::MAX; let mut hi = glam::Vec3::MIN; let d = m.desk();
 let mut near = vec![];
 for q in &r.lumps { let t = m.at * f.bones[q.bone as usize]; let v: Vec<glam::Vec3> = (0..8).map(|i| t.transform_point3(glam::Vec3::new(if i & 1 == 0 { q.lo.x } else { q.hi.x }, if i & 2 == 0 { q.lo.y } else { q.hi.y }, if i & 4 == 0 { q.lo.z } else { q.hi.z }))).collect(); let (a, b) = v.iter().fold((glam::Vec3::MAX, glam::Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p))); lo = lo.min(a); hi = hi.max(b); if a.x < d.x + 0.5 && b.x > d.x - 0.5 && a.z < d.z + 0.5 && b.z > d.z - 0.5 && a.y < d.y + 1.4 && b.y > d.y { near.push((a, b)); } }
 println!("{} at {:.1} looks {}: {lo:.1} to {hi:.1}; desk {d:.1}; there: {near:.1?}", m.id, m.at.translation, m.dir);
}
