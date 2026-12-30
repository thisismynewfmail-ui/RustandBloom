//! (mine, not for the tree) what the corners go to, part by part
use bloom_mill::station::{by_id, Spec};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let m = by_id(&a[0]).unwrap();
    let r = m.rig(&Spec { variant: a.get(1).and_then(|v| v.parse().ok()).unwrap_or(0), long: 6.0, house: a.get(2).and_then(|v| v.parse().ok()).unwrap_or(0) });
    let mut n = vec![0usize; r.bones.len()];
    for t in r.idx.chunks_exact(3).chain(r.open.chunks_exact(3)) { n[r.verts[t[0] as usize].bone as usize] += 1; }
    let mut v: Vec<(usize, String)> = n.iter().zip(&r.bones).map(|(n, b)| (*n, b.name.clone())).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    println!("{}: {} triangles, {} parts, painting {}x{}", m.id, r.triangles(), r.bones.len(), r.w, r.h);
    println!("{}", v.iter().take(40).map(|(n, b)| format!("{b} {n}")).collect::<Vec<_>>().join(", "));
    // with and without its skin it has the same bones; and every option says something, and ends where it began
    for (house, variant) in [(0u8, 0u8), (1, 0), (0, 1)] {
        let s = bloom_mill::station::Spec { house, variant, ..Default::default() };
        let (a, b) = (m.rig(&s), m.bones(&s));
        let same = a.bones.len() == b.bones.len() && a.bones.iter().zip(&b.bones).all(|(x, y)| x.name == y.name && x.on == y.on && x.rest.abs_diff_eq(y.rest, 1e-5)) && a.joins.len() == b.joins.len() && a.arms.len() == b.arms.len() && a.lamps.len() == b.lamps.len();
        println!("dry {house} {variant}: {} ({} triangles)", if same { "the same" } else { "NOT THE SAME" }, a.triangles());
    }
    let s = bloom_mill::station::Spec::default();
    let rig = m.bones(&s);
    let mut names = std::collections::BTreeSet::new();
    let mut said = std::collections::BTreeSet::new();
    for (o, c) in m.options.iter().enumerate() {
        let mut longs = vec![];
        let mut serves = vec![];
        for seed in 0..8u64 {
            let mind = bloom_mill::station::Mind { there: true, on: true, size: glam::Vec3::new(0.36, 0.39, 0.38), class: (seed % 5) as u8, fear: if seed == 3 { 0.8 } else { 0.1 }, glad: if seed == 4 { 0.8 } else { 0.0 }, cross: if seed == 5 { 0.8 } else { 0.0 }, mute: if seed == 6 { 0.8 } else { 0.0 }, ..Default::default() };
            let q = (m.score)(&rig, &s, &bloom_mill::station::Job { option: o as u8, seed, has: 1, tall: 1.65, grade: 3, awake: true, much: 3.0, at: glam::Vec3::new(0.4, 1.5, -1.0), mind, ..Default::default() });
            longs.push(q.long);
            for c in &q.cues { match c.what { bloom_mill::score::What::Sound(n, ..) => { names.insert(n); } bloom_mill::score::What::Say(_, n) => { said.insert(n); } bloom_mill::score::What::Deed(bloom_mill::score::Deed::Serve(0)) => serves.push(c.t), _ => {} } }
            for t in [0.2f32, 1.0, 2.0, 3.0] { for h in q.humming(t) { names.insert(h.0); } }
        }
        let f = |v: &[f32]| v.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(" ");
        println!("{:>8}  long {}   serves {}", c.id, f(&longs), f(&serves));
    }
    println!("sounds: {names:?}");
    println!("said: {said:?}");
    let mut bad = std::collections::BTreeMap::new();
    for (o, c) in m.options.iter().enumerate() {
        for seed in 0..12u64 {
            let mind = bloom_mill::station::Mind { there: c.id != "empty", on: c.id != "wake", class: (seed % 5) as u8, fear: [0.1, 0.9][(seed % 4 == 3) as usize], glad: [0.0, 0.8][(seed % 4 == 1) as usize], mute: [0.0, 0.8][(seed % 4 == 2) as usize], ..Default::default() };
            let q = (m.score)(&rig, &s, &bloom_mill::station::Job { option: o as u8, seed, has: 1, tall: 1.65, grade: 3, awake: mind.on, much: 1.0 + (seed % 8) as f32, at: glam::Vec3::new(0.5, 1.5, -1.0), mind, ..Default::default() });
            for t in [0.0, q.long] {
            let mut p = rig.still();
            q.pose(&mut p, t);
            for (i, b) in rig.bones.iter().enumerate() {
                let (d, a, g) = (p.slide[i].length(), p.turn[i].angle_between(glam::Quat::IDENTITY).to_degrees(), (p.grow[i] - glam::Vec3::ONE).length());
                if d > 0.004 || a > 1.5 || g > 0.03 { bad.entry(format!("{} {} at {}", c.id, b.name, if t > 0.0 { "the end" } else { "0" })).or_insert(format!("seed {seed}: off {:.0} mm, {a:.0} deg, {g:.2}", d * 1000.0)); }
            }
            }
        }
    }
    for (k, v) in bad { println!("LEFT {k}: {v}"); }
}
