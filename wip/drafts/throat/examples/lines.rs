use bloom_mill::{station::*}; use glam::*;
fn main() {
    let m = by_id("signal").unwrap(); let rig = m.rig(&Spec::default());
    let mut near = [[[0u32; 4]; 3]; 2]; let mut all = 0;
    let mut worst: std::collections::BTreeMap<String, [f32; 3]> = Default::default();
    for (o, c) in m.options.iter().enumerate() { for seed in 0..24u64 { for fear in [0.0, 0.8] { for state in [0.0, 2.0] {
        let mind = Mind { there: c.id != "empty", on: true, size: Vec3::splat(0.4), class: 1, fear, ..Default::default() };
        let mut now0 = Now { rate: 1.0, awake: 1.0, seed: seed as u32, state, eyes: Some(Vec3::new(0.3, 1.6, -2.0)), ..Default::default() }; now0.heads[0] = mind;
        now0.clocks = Clocks { near: 5.0, stare: -99.0, lost: -99.0, empty: if mind.there { -99.0 } else { 90_000.0 }, night: 0.0, rain: 0.0 };
        let j = Job { option: o as u8, seed, has: 1, tall: 1.65, grade: 4, awake: true, much: 0.9, at: Vec3::new(1.0 - 0.1 * seed as f32, 1.2, -2.0), mind, ..Default::default() };
        let s = (m.score)(&rig, &Spec::default(), &j);
        for k in 0..(s.long * 30.0) as usize { let t = k as f32 / 30.0;
            let mut now = now0; (now.clock, now.run, now.t) = (100.0 + t, 100.0 + t, Some(t)); throat::meanwhile(&mut now, m, &s, &j);
            let mut p = rig.still(); (p.now, p.rate) = (t, 1.0); (m.habit)(&rig, &Spec::default(), &mut p, &now); throat::by_degrees(&mut p, &rig, &Spec::default(), m, &now, &s, &j); s.pose(&mut p, t);
            let f = rig.solve(&p, &[]);
            for (i, a) in rig.arms.iter().enumerate() {
                let base = f.bones[a.foot as usize]; let d = -f.bones[a.tool as usize].transform_vector3(Vec3::Y).normalize();
                let front = base.transform_vector3(Vec3::NEG_Z); let x = base.transform_vector3(Vec3::X);
                // how far from the line that the roll is measured from: the front of the arm; the axis of its elbow; straight back
                let v = [d.dot(front).abs().min(1.0).acos().to_degrees(), d.dot(x).abs().min(1.0).acos().to_degrees(), d.dot(Vec3::Z).clamp(-1.0, 1.0).acos().to_degrees()];
                for r in 0..3 { for (b, lim) in [5.0, 10.0, 20.0, 30.0].into_iter().enumerate() { if v[r] < lim { near[i][r][b] += 1; } } let w = worst.entry(c.id.to_string()).or_insert([180.0; 3]); w[r] = w[r].min(v[r]); }
            }
            all += 1;
        }
    } } } }
    println!("{all} moments; nearer than 5, 10, 20, 30 degrees to the line it is measured from:");
    for (r, n) in ["the front of the arm", "the axis of the elbow", "straight back"].into_iter().enumerate() { println!("  {n:<24} left {:?} right {:?}", near[0][r], near[1][r]); }
    for (o, w) in worst { println!("  {o:<8} nearest {:>5.1} {:>5.1} {:>5.1}", w[0], w[1], w[2]); }
}
