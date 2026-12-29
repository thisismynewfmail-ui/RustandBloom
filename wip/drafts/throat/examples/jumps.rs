//! every score played as the game plays it, sixty times a second: which part is somewhere else from one picture to the next, though it was hardly moving before nor after?
use bloom_mill::{body::Figure, check, rig::Rig, score::Score, station::*}; use glam::*;
fn at(m: &Make, rig: &Rig, s: &Score, j: &Job, mut now: Now, t: f32, fig: &Figure) -> Vec<(Vec3, Quat)> {
    (now.clock, now.run, now.t) = (100.0 + t, 100.0 + t, Some(t));
    throat::meanwhile(&mut now, m, s, j);
    let mut p = rig.still(); (p.now, p.rate) = (t, 1.0);
    (m.habit)(rig, &Spec::default(), &mut p, &now); throat::by_degrees(&mut p, rig, &Spec::default(), m, &now, s, j); s.pose(&mut p, t);
    let mut who = vec![]; let mut f = rig.solve(&p, &who);
    for _ in 0..3 { let held = s.held(rig, &p, &f, &who, t); who = check::company(rig, &f, &held, &|_| fig.clone(), (fig, Some(check::before(m))), t); f = rig.solve(&p, &who); }
    f.bones.iter().map(|b| (Vec3::from(b.translation), Quat::from_mat3a(&b.matrix3.mul_scalar(1.0 / b.matrix3.y_axis.length().max(1e-6))).normalize())).collect()
}
fn main() {
    let far: f32 = std::env::var("FAR").ok().and_then(|v| v.parse().ok()).unwrap_or(0.05);
    for id in std::env::args().skip(1) {
        let m = by_id(&id).expect("no such"); let rig = m.rig(&Spec::default()); let fig = Figure::new(1.65);
        let mut seen: std::collections::BTreeMap<(String, String), (f32, u64, f32, String, u32)> = Default::default();
        for (o, c) in m.options.iter().enumerate() { for seed in 0..8u64 { for (mood, fear, mute) in [("calm", 0.0, 0.0), ("afraid", 0.8, 0.0), ("quiet", 0.0, 0.8)] { for (when, night, state) in [("day", 0.0, 0.0), ("night", 1.0, 1.0), ("two", 0.0, 2.0)] {
            if m.id == "lamp" && when == "two" { continue; }
            let there = c.id != "empty";
            let mut now = Now { rate: 1.0, awake: 1.0, seed: 1, state, eyes: Some(Vec3::new(0.3, 1.6, -2.0)), ..Default::default() };
            let mind = Mind { there, on: true, size: Vec3::splat(0.4), class: 1, fear, mute, ..Default::default() };
            now.heads[0] = mind; for h in 1..throat::places(&rig).min(6) { now.heads[h] = mind; }
            now.clocks = Clocks { near: 5.0, stare: -99.0, lost: -99.0, empty: if there { -99.0 } else { 90_000.0 }, night, rain: 0.0 };
            let j = Job { option: o as u8, seed, has: 1, tall: 1.65, grade: 4, awake: true, much: 0.9, at: Vec3::new(1.0 - 0.4 * seed as f32, 1.2, -2.0), mind, ..Default::default() };
            let s = (m.score)(&rig, &Spec::default(), &j);
            let n = (s.long * 60.0) as usize;
            let mut v = vec![at(m, &rig, &s, &j, now, 0.0, &fig), at(m, &rig, &s, &j, now, 1.0 / 60.0, &fig), at(m, &rig, &s, &j, now, 2.0 / 60.0, &fig)];
            for i in 3..n {
                v.push(at(m, &rig, &s, &j, now, i as f32 / 60.0, &fig));
                for b in 0..v[0].len() {
                    let name = &rig.bones[b].name;
                    if name.starts_with("rest") || name == "aim" { continue; }
                    let d = |k: usize| v[k][b].0.distance(v[k + 1][b].0);
                    let r = |k: usize| v[k][b].1.angle_between(v[k + 1][b].1).to_degrees();
                    let mut note = |what: &str, much: f32| { let e = seen.entry((c.id.into(), format!("{what} {name}"))).or_default(); e.4 += 1; if much > e.0 { *e = (much, seed, (i - 1) as f32 / 60.0, format!("{mood}, {when}"), e.4); } };
                    if d(1) > far && d(1) > 3.0 * d(0).max(d(2)) + 0.02 { note("GOES", d(1)); }
                    if r(1) > 30.0 && r(1) > 3.0 * r(0).max(r(2)) + 10.0 { note("spins", r(1)); }
                }
                v.remove(0);
            }
        } } } }
        for what in ["GOES", "spins"] {
            let mut w: Vec<_> = seen.iter().filter(|e| e.0.1.starts_with(what)).collect(); w.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
            println!("{id}: {} parts {}", w.len(), if what == "GOES" { "are somewhere else from one picture to the next (metres)" } else { "spin round (degrees)" });
            for ((o, b), (d, seed, t, how, n)) in w.into_iter().filter(|e| what == "GOES" || ["neck", "lid", "seat", "ring", "tip.left.tool", "tip.right.tool", "fore", "upper"].iter().any(|k| e.0.1.contains(k))).take(22) { println!("  {o:<8} {b:<22} {d:.2} at {t:.2} s, seed {seed}, {how} ({n} times)"); }
        }
    }
}
