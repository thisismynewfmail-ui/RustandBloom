// which part stands before a face, or in a head: hides <id> [option seed t]
use bloom_mill::{body::Figure, check, station::{self, Job, Spec}};
use glam::{Affine3A, Vec3};
use std::collections::BTreeMap;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = station::by_id(&a[1]).unwrap();
    let spec = Spec { long: 6.0, ..Default::default() };
    let rig = m.rig(&spec);
    let g = |i: usize, d: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let seed = g(3, 0.0) as u64;
    let fig = Figure::new([1.65, 1.9, 1.6, 1.75][seed as usize & 3]);
    let s = a.get(2).map(|o| (m.score)(&rig, &spec, &Job { option: m.option(o).unwrap(), seed, has: 63, tall: fig.build.tall, grade: 5, awake: seed != 2, cruel: seed as f32 / 3.0, fight: seed as f32 / 3.0, much: 0.5, at: Vec3::new(0.6, 1.5, -2.0), ..Default::default() }));
    let ts: Vec<f32> = if a.len() > 4 { vec![g(4, 0.0)] } else if let Some(s) = &s { (0..6).map(|k| s.long * (k as f32 + 0.5) / 6.0).collect() } else { (0..8).map(|k| k as f32 * 3.7).collect() };
    for t in ts {
        let (_, f, _) = check::moment(m, &spec, &rig, s.as_ref(), &fig, t);
        if std::env::var("AT").is_ok() { for n in std::env::var("AT").unwrap().split(',') { println!("{t:.2} {n} {:.3}", f.bones[rig.bone(n) as usize].translation); } }
        for i in 0..6 {
            let Some(k) = rig.sockets.iter().find(|s| s.name == format!("neck.{i}")) else { break };
            let back = (f.bones[k.bone as usize] * Affine3A::from_translation(k.at)).inverse();
            let v: Vec<Vec3> = rig.verts.iter().map(|v| back.transform_point3(f.bones[v.bone as usize].transform_point3(v.p))).collect();
            let mut n: BTreeMap<&str, i32> = BTreeMap::new();
            let eye = Vec3::new(0.0, 0.25, -2.0);
            for a in 0..5 { for b in 0..5 {
                let d = Vec3::new(-0.12 + 0.06 * a as f32, 0.09 + 0.06 * b as f32, -0.21) - eye;
                for t in rig.idx.chunks_exact(3) {
                    let [p, q, r] = [v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]];
                    let (e1, e2) = (q - p, r - p);
                    let h = d.cross(e2);
                    let det = e1.dot(h);
                    if det.abs() < 1e-9 { continue; }
                    let s = eye - p;
                    let u = s.dot(h) / det;
                    if !(0.0..=1.0).contains(&u) { continue; }
                    let w = s.cross(e1);
                    let vv = d.dot(w) / det;
                    if vv >= 0.0 && u + vv <= 1.0 && (0.05..0.99).contains(&(e2.dot(w) / det)) { *n.entry(&rig.bones[rig.verts[t[0] as usize].bone as usize].name).or_default() += 1; break; }
                }
            } }
            let mut ins: BTreeMap<&str, i32> = BTreeMap::new();
            for (q, w) in v.iter().zip(&rig.verts) { if (0..3).all(|k| q[k] > check::HEAD[0][k] + 0.012 && q[k] < check::HEAD[1][k] - 0.012) && q.y > 0.02 && !rig.bones[w.bone as usize].name.starts_with("tip") { *ins.entry(&rig.bones[w.bone as usize].name).or_default() += 1; if std::env::var("DOT").is_ok() { println!("    {} {:.3} (as made {:.3})", rig.bones[w.bone as usize].name, q, w.p); } } }
            if n.values().sum::<i32>() > 4 || !ins.is_empty() { println!("{t:6.2} place {i}: before the face {n:?}; in the head {ins:?}"); }
        }
    }
}
