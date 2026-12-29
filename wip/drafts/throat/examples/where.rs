use bloom_mill::station::*; use glam::Vec3;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let m = by_id(&a[0]).expect("no such"); let rig = m.rig(&Spec::default());
    let state: f32 = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let mut p = rig.still();
    let mut now = Now { clock: 3.0, run: 3.0, rate: 1.0, awake: 1.0, seed: 1, state, ..Default::default() };
    now.heads[0] = Mind { there: true, on: true, ..Default::default() };
    (m.habit)(&rig, &Spec::default(), &mut p, &now);
    let f = rig.solve(&p, &[]);
    for (b, x) in rig.bones.iter().zip(&f.bones) { if b.name.starts_with(&a[1]) { println!("{:<14} {:.3}", b.name, Vec3::from(x.translation)); } }
}
