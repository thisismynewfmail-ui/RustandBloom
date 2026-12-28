fn main() { for n in 0..2u8 { let l = civ::own::mill::layout(n); println!("{}", ["metro", "kuro"][n as usize]);
 for m in &l.machines { let Some(k) = bloom_mill::station::by_id(m.make) else { println!("  {:10} {:10} floor {} bay {}", m.id, m.make, m.floor, m.bay); continue }; let r = k.bones(&m.spec); let f = r.solve(&r.still(), &[]);
 let (mut lo, mut hi) = (glam::Vec3::MAX, glam::Vec3::MIN);
 for q in &r.lumps { let t = m.at * f.bones[q.bone as usize]; for i in 0..8 { let p = t.transform_point3(glam::Vec3::new(if i & 1 == 0 { q.lo.x } else { q.hi.x }, if i & 2 == 0 { q.lo.y } else { q.hi.y }, if i & 4 == 0 { q.lo.z } else { q.hi.z })); lo = lo.min(p); hi = hi.max(p); } }
 println!("  {:10} {:10} floor {} bay {} at {:.1} looks {} v{}: x {:.1}..{:.1} y {:.1}..{:.1} z {:.1}..{:.1}", m.id, m.make, m.floor, m.bay, m.at.translation, m.dir, m.spec.variant, lo.x, hi.x, lo.y, hi.y, lo.z, hi.z); } } }
