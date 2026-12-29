//! For the lead: what every machine does out of habit, ten minutes of it, both houses, with somebody coming near now and then: does an arm stay short, or jump?
use bloom_mill::rig::Frame;
use bloom_mill::station::{self, Clocks, Now, Spec};
use glam::Vec3;
use std::collections::BTreeMap;
fn main() {
    let only: Vec<String> = std::env::args().skip(1).collect();
    let picks: Vec<_> = station::ALL.iter().filter(|m| only.is_empty() || only.iter().any(|o| o == m.id)).collect();
    std::thread::scope(|sc| {
        for part in 0..3usize { let picks = &picks; sc.spawn(move || for m in picks.iter().skip(part).step_by(3) {
            for (house, seed, step, frames) in [(0u8, 1u32, 0.1f32, 6000), (1, 7, 0.1, 6000), (0, 23, 0.1, 6000), (0, 5, 1.0 / 60.0, 9000), (1, 11, 1.0 / 60.0, 9000)] { {
                let spec = Spec { long: 6.0, house, ..Default::default() };
                let rig = m.bones(&spec);
                let (mut p, mut f) = (rig.still(), Frame::default());
                let mut last: Vec<Vec3> = vec![];
                let mut bad: BTreeMap<String, (f32, f32, f32, u32)> = BTreeMap::new();
                for i in 0..frames {
                    let t = i as f32 * step + if step < 0.05 { 30.0 } else { 0.0 };
                    let near = if t % 60.0 > 40.0 { t % 60.0 - 40.0 } else if t < 60.0 { -99.0 } else { -(t % 60.0) - 0.001 };
                    let now = Now { clock: t, run: t, rate: 1.0, awake: 1.0, seed, eyes: (near >= -8.0).then_some(Vec3::new(0.3, 1.6, -2.0 + near.min(0.0) * 0.6)), clocks: Clocks { near, stood: 20.0 - step, ..Default::default() }, ..Default::default() };
                    rig.still_into(&mut p); (m.habit)(&rig, &spec, &mut p, &now); rig.solve_parts(&p, &[], &mut f);
                    let at: Vec<Vec3> = rig.arms.iter().map(|a| f.bones[a.tool as usize].transform_point3(Vec3::NEG_Y * a.l3)).collect();
                    for (k, a) in rig.arms.iter().enumerate() {
                        let s = f.short.get(k).copied().unwrap_or(0.0);
                        if s > 0.06 { let e = bad.entry(format!("{} short", a.name)).or_insert((t, s, t, 0)); e.2 = t; e.3 += 1; if s > e.1 { e.1 = s; } }
                        if step < 0.05 && !last.is_empty() && at[k].distance(last[k]) > 0.40 { let e = bad.entry(format!("{} jumps", a.name)).or_insert((t, at[k].distance(last[k]), t, 0)); e.2 = t; e.3 += 1; }
                    }
                    last = at;
                }
                for (k, (t0, much, t1, n)) in bad { println!("{:9} house {house} seed {seed:2}: {k}: first at {t0:.1} s, last at {t1:.1} s, {n} times, at the most {much:.2} m", m.id); }
            } }
        }); }
    });
    println!("done");
}
