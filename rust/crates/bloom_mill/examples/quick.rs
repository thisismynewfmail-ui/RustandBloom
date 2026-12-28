//! What a machine costs a frame (the middle one of many looks: the machine this runs on has other things to do as well), piece by piece: what it wants of its parts (habit and score), where they are, how somebody is held. `quick [times]`
use bloom_mill::body::Figure;
use bloom_mill::station::{self, Job, Now, Spec};
use std::time::Instant;
fn main() {
    let n: usize = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(600);
    println!("{:<10} {:>6} {:>6} | {:>8} {:>8} {:>8} {:>8}   microseconds", "", "parts", "cords", "wants", "parts", "all", "held");
    let mut sum = [0.0f64; 4];
    for m in station::ALL {
        let spec = Spec { long: 6.0, ..Default::default() };
        let rig = m.rig(&spec);
        let s = (m.score)(&rig, &spec, &Job { seed: 3, has: 63, tall: 1.65, grade: 4, awake: true, cruel: 0.5, fight: 0.5, ..Default::default() });
        let fig = Figure::new(1.65);
        let mut t: [Vec<f64>; 4] = Default::default();
        let mut who = vec![];
        let mut f = rig.solve(&rig.still(), &[]);
        for i in 0..n {
            let at = s.long * i as f32 / n as f32;
            let t0 = Instant::now();
            let mut p = rig.still();
            (p.now, p.rate) = (at, 1.0);
            (m.habit)(&rig, &spec, &mut p, &Now { clock: at, run: at, rate: 1.0, t: Some(at), seed: 1, ..Default::default() });
            s.pose(&mut p, at);
            t[0].push(t0.elapsed().as_secs_f64());
            let t0 = Instant::now();
            rig.solve_parts(&p, &who, &mut f);
            t[1].push(t0.elapsed().as_secs_f64());
            let t0 = Instant::now();
            rig.solve_into(&p, &who, &mut f);
            t[2].push(t0.elapsed().as_secs_f64());
            let t0 = Instant::now();
            let h = s.held(&rig, &p, &f, &who, at);
            t[3].push(t0.elapsed().as_secs_f64());
            who = h.iter().map(|h| fig.pose(h, at)).collect();
        }
        let k = 1e6;
        let t = t.map(|mut v| { v.sort_by(f64::total_cmp); v[v.len() / 2] });
        println!("{:<10} {:>6} {:>6} | {:>8.1} {:>8.1} {:>8.1} {:>8.1}", m.id, rig.bones.len(), rig.joins.len(), t[0] * k, t[1] * k, t[2] * k, t[3] * k);
        (0..4).for_each(|i| sum[i] += t[i] * k);
    }
    println!("{:<24} | {:>8.1} {:>8.1} {:>8.1} {:>8.1}", "all together", sum[0], sum[1], sum[2], sum[3]);
}
