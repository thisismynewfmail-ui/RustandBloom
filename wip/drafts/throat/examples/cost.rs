use bloom_mill::check; use bloom_mill::body::Figure; use bloom_mill::station::*; use glam::Vec3;
/// how long this program has been on a processor
fn busy() -> f64 { std::fs::read_to_string("/proc/thread-self/schedstat").unwrap().split(' ').next().unwrap().parse::<f64>().unwrap() / 1000.0 }
fn main() {
    for id in std::env::args().skip(1) {
        let m = by_id(&id).expect("no such"); let spec = Spec::default(); let rig = m.rig(&spec);
        let now = |t: f32| Now { clock: t, run: t, rate: 1.0, awake: 1.0, seed: 1, state: 1.0, eyes: Some(Vec3::new(0.2, 1.6, -3.0)), heads: [Mind { there: true, on: true, size: Vec3::splat(0.4), class: 1, ..Default::default() }; 6], clocks: Clocks { near: 6.0, stare: 4.0, lost: -99.0, empty: -99.0, ..Default::default() }, ..Default::default() };
        let n = 6000; let mut sum = 0.0f32;
        let t0 = busy(); for i in 0..n { let mut p = rig.still(); (m.habit)(&rig, &spec, &mut p, &now(i as f32 * 0.02)); sum += p.now; } let habit = (busy() - t0) / n as f64;
        let mut p = rig.still(); (m.habit)(&rig, &spec, &mut p, &now(3.0));
        let t0 = busy(); for _ in 0..n { sum += rig.solve(&p, &[]).bones[0].translation.x; } let solve = (busy() - t0) / n as f64;
        let s = (m.score)(&rig, &spec, &Job { option: 0, seed: 3, has: 1, tall: 1.65, grade: 4, awake: true, mind: Mind { there: true, on: true, size: Vec3::splat(0.4), ..Default::default() }, at: Vec3::new(1.0, 1.0, -2.0), ..Default::default() });
        let fig = Figure::new(1.65);
        let t0 = busy(); for i in 0..n / 10 { sum += check::moment(m, &spec, &rig, Some(&s), &fig, s.long * i as f32 / (n / 10) as f32).0.now; } let whole = (busy() - t0) / (n / 10) as f64;
        let t0 = busy(); for i in 0..200u64 { sum += (m.score)(&rig, &spec, &Job { option: (i % m.options.len() as u64) as u8, seed: i, has: 1, tall: 1.65, grade: 4, awake: true, mind: Mind { there: true, on: true, size: Vec3::splat(0.4), ..Default::default() }, at: Vec3::new(1.0, 1.0, -2.0), ..Default::default() }).long; } let score = (busy() - t0) / 200.0;
        println!("{id:<9} {:>5} triangles {:>3} parts {:>3} joins; habit {habit:>6.1} us, solve {solve:>6.1} us, five solves with bodies and score {whole:>6.1} us, a score is made in {score:>7.1} us ({sum:.0})", rig.triangles(), rig.bones.len(), rig.joins.len());
    }
}
