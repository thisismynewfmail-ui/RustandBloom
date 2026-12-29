use bloom_mill::station::*; use bloom_mill::score::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    for id in &a {
        let m = by_id(id).expect("no such"); let rig = m.rig(&Spec::default());
        for (o, c) in m.options.iter().enumerate() {
            let mut v = vec![];
            for seed in 0..24u64 {
                let j = Job { option: o as u8, seed, has: 1, tall: 1.65, grade: 3, awake: true, cruel: 0.3, much: 0.9, at: glam::Vec3::new(1.4, 1.5, -2.5), mind: Mind { there: true, on: true, size: glam::Vec3::new(0.4, 0.4, 0.42), class: 2, fear: 0.1, ..Default::default() }, ..Default::default() };
                let s = (m.score)(&rig, &Spec::default(), &j);
                let at = s.cues.iter().find(|c| matches!(c.what, What::Deed(_))).map_or(-1.0, |c| c.t);
                v.push((s.long, at));
            }
            let f = |k: fn(&(f32, f32)) -> f32| { let mut x: Vec<f32> = v.iter().map(k).collect(); x.sort_by(f32::total_cmp); (x[0], x[12], x[23]) };
            let (l, s) = (f(|v| v.0), f(|v| v.1));
            println!("{:<8} {:<8} long {:.1} {:.1} {:.1}   done at {:.1} {:.1} {:.1}", m.id, c.id, l.0, l.1, l.2, s.0, s.1, s.2);
        }
    }
}
