//! What a machine costs a frame (the middle one of many looks, in time of the processor and not of the clock on the wall), piece by piece: what it wants of its parts (habit and score), where they are, how somebody is held. `quick [times]`
use bloom_mill::body::Figure;
use bloom_mill::fly;
use bloom_mill::rig::Spot;
use bloom_mill::station::{self, Job, Now, Spec};
use glam::Vec3;
/// Seconds that this thread has had the processor for: on a machine with other things to do the clock on the wall says nothing.
fn cpu() -> f64 {
    #[repr(C)]
    struct Time { s: i64, n: i64 }
    unsafe extern "C" { fn clock_gettime(which: i32, t: *mut Time) -> i32; }
    let mut t = Time { s: 0, n: 0 };
    unsafe { clock_gettime(3, &mut t); }
    t.s as f64 + t.n as f64 * 1e-9
}
fn main() {
    let n: usize = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(600);
    println!("{:<10} {:>6} {:>6} | {:>8} {:>8} {:>8} {:>8}   microseconds", "", "parts", "cords", "wants", "parts", "all", "held");
    let mut sum = [0.0f64; 4];
    for m in station::ALL {
        let spec = Spec { long: 6.0, ..Default::default() };
        let rig = m.rig(&spec);
        let s = (m.score)(&rig, &spec, &Job { seed: 3, many: 1, has: 63, tall: 1.65, grade: 4, awake: true, cruel: 0.5, fight: 0.5, ..Default::default() });
        let fig = Figure::new(1.65);
        let mut t: [Vec<f64>; 4] = Default::default();
        let mut who = vec![];
        let mut f = rig.solve(&rig.still(), &[]);
        for i in 0..n {
            let at = s.long * i as f32 / n as f32;
            let t0 = cpu();
            let mut p = rig.still();
            (p.now, p.rate) = (at, 1.0);
            (m.habit)(&rig, &spec, &mut p, &Now { clock: at, run: at, rate: 1.0, t: Some(at), seed: 1, ..Default::default() });
            s.pose(&mut p, at);
            t[0].push((cpu() - t0));
            let t0 = cpu();
            rig.solve_parts(&p, &who, &mut f);
            t[1].push((cpu() - t0));
            let t0 = cpu();
            rig.solve_into(&p, &who, &mut f);
            t[2].push((cpu() - t0));
            let t0 = cpu();
            let h = s.held(&rig, &p, &f, &who, at);
            t[3].push((cpu() - t0));
            who = h.iter().map(|h| fig.pose(h, at)).collect();
        }
        let k = 1e6;
        let t = t.map(|mut v| { v.sort_by(f64::total_cmp); v[v.len() / 2] });
        println!("{:<10} {:>6} {:>6} | {:>8.1} {:>8.1} {:>8.1} {:>8.1}", m.id, rig.bones.len(), rig.joins.len(), t[0] * k, t[1] * k, t[2] * k, t[3] * k);
        (0..4).for_each(|i| sum[i] += t[i] * k);
    }
    println!("{:<24} | {:>8.1} {:>8.1} {:>8.1} {:>8.1}", "all together", sum[0], sum[1], sum[2], sum[3]);

    // ---- a whole hall of them at work, as the bridge does it each frame (`bloom_godot/src/mill.rs`): twice over, because whoever is in them has to be bent in
    // between, and then written on to the sheet and handed over
    let only = std::env::args().nth(3).unwrap_or_default();
    let many = std::env::args().nth(2).and_then(|v| v.parse().ok()).unwrap_or(28usize);
    let spec = Spec { long: 6.0, ..Default::default() };
    let all: Vec<_> = station::ALL.iter().filter(|m| if only.is_empty() { m.sort == station::Sort::Station } else { only.split(',').any(|o| o == m.id) }).cycle().take(many).enumerate().map(|(i, m)| {
        let rig = m.rig(&spec);
        let s = (m.score)(&rig, &spec, &Job { seed: i as u64, many: 1, has: 63, tall: 1.65, grade: 4, awake: true, cruel: 0.5, fight: 0.5, much: 0.5, ..Default::default() });
        (m, rig, s)
    }).collect();
    let mut kept: Vec<_> = all.iter().map(|(_, r, _)| (r.still(), r.solve(&r.still(), &[]), vec![], vec![0.0f32; r.bones.len()])).collect();
    let mut sheet = vec![0.0f32; all.iter().map(|a| a.1.bones.len() * 16).sum()];
    let fig = Figure::new(1.65);
    let mut v = vec![];
    let mut part = vec![[0.0f64; 6]; all.len()];
    for i in 0..n {
        let t0 = cpu();
        let mut to = 0;
        for (k, ((m, rig, s), (p, f, who, glow))) in all.iter().zip(&mut kept).enumerate() {
            let at = (i as f32 * 0.016 + k as f32 * 4.1) % s.long.max(1.0);
            let c0 = cpu();
            rig.still_into(p);
            (p.now, p.rate) = (at, 1.0);
            (m.habit)(rig, &spec, p, &Now { clock: at, run: at, rate: 1.0, t: Some(at), seed: 1, ..Default::default() });
            s.pose(p, at);
            let c1 = cpu();
            rig.solve_parts(p, who, f);
            let c2 = cpu();
            let h = s.held(rig, p, f, who, at);
            let c3 = cpu();
            *who = h.iter().map(|h| fig.pose(h, at)).collect();
            let c4 = cpu();
            rig.solve_into(p, who, f);
            let c5 = cpu();
            for (q, d) in part[k].iter_mut().zip([c1 - c0, c2 - c1, c3 - c2, c4 - c3, c5 - c4]) { *q += d; }
            rig.glow_into(p, glow);
            for (k, (b, q)) in f.bones.iter().zip(sheet[to..].chunks_exact_mut(16)).enumerate() {
                let (x, y, z, t) = (b.matrix3.x_axis, b.matrix3.y_axis, b.matrix3.z_axis, b.translation);
                q.copy_from_slice(&[x.x, y.x, z.x, t.x, x.y, y.y, z.y, t.y, x.z, y.z, z.z, t.z, p.heat[k], glow[k], 0.0, 0.0]);
            }
            to += f.bones.len() * 16;
        }
        std::hint::black_box(sheet.clone());
        v.push((cpu() - t0));
    }
    // ---- and what they spray, drip and light up meanwhile (`bloom_godot/src/mill_air.rs`), but for handing it to the card
    let (mut born, mut emits, mut air, mut sent) = (vec![], vec![], vec![], 0usize);
    for i in 0..n {
        let t0 = cpu();
        born.clear();
        for (k, ((_, rig, s), (p, f, who, _))) in all.iter().zip(&kept).enumerate() {
            let t1 = (i as f32 * 0.016 + k as f32 * 4.1) % s.long.max(1.0);
            let mut place = |q: Spot, w: Vec3, _: f32| { let x = rig.frame(q, p, who, &f.bones, 0); (Vec3::from(x.translation), x.transform_vector3(w)) };
            for (j, e) in s.fx.iter().enumerate().filter(|(_, e)| t1 >= e.t && t1 - 0.016 <= e.t + e.long) { fly::births(e, (k * 31 + j) as u64, t1 - 0.016, t1, 1.0, &mut place, &mut |_| (0.0, 9.0), &mut born); }
            std::hint::black_box(fly::glims(s, t1, false, &mut place));
            emits.clear();
            fly::leaks(rig, k as u64, t1 + 60.0, &mut emits);
            for (j, e) in emits.iter().enumerate() { fly::births(e, (k * 37 + j) as u64, t1 + 60.0 - 0.016, t1 + 60.0, 1.0, &mut place, &mut |_| (0.0, 9.0), &mut born); }
        }
        sent += born.len();
        air.push((cpu() - t0));
    }
    air.sort_by(f64::total_cmp);
    println!("their air: {:.2} ms a frame, {:.0} set out in each", air[air.len() / 2] * 1e3, sent as f64 / n as f64);
    v.sort_by(f64::total_cmp);
    for (k, (m, _, _)) in all.iter().enumerate().take(if only.is_empty() { 0 } else { only.split(',').count() }) {
        println!("  {:<9} wants {:>8.1}  parts {:>8.1}  held {:>8.1}  bodies {:>8.1}  all {:>8.1}", m.id, part[k][0] / n as f64 * 1e6, part[k][1] / n as f64 * 1e6, part[k][2] / n as f64 * 1e6, part[k][3] / n as f64 * 1e6, part[k][4] / n as f64 * 1e6);
    }
    println!("{many} machines at work, {} parts, {} KB on the sheet: {:.2} ms a frame, and one time in twenty no more than {:.2}", all.iter().map(|a| a.1.bones.len()).sum::<usize>(), sheet.len() * 4 / 1024, v[v.len() / 2] * 1e3, v[v.len() / 20] * 1e3);
}
