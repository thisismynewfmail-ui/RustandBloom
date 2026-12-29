//! For the lead: what an arm is told that stays short in its habit.
use bloom_mill::rig::Frame;
use bloom_mill::station::{self, Clocks, Now, Spec};
use glam::Vec3;
fn main() {
    let w: Vec<String> = std::env::args().skip(1).collect();
    let m = station::by_id(&w[0]).unwrap();
    let mut seen = std::collections::BTreeMap::new();
    for (house, seed) in [(0u8, 1u32), (1, 7), (0, 23), (0, 5), (1, 11)] {
        let spec = Spec { long: 6.0, house, ..Default::default() };
        let rig = m.bones(&spec);
        let k = rig.arms.iter().position(|a| a.name == w[1]).unwrap();
        let (mut p, mut f) = (rig.still(), Frame::default());
        for i in 0..6000 {
            let t = i as f32 * 0.1;
            let near = if t % 60.0 > 40.0 { t % 60.0 - 40.0 } else if t < 60.0 { -99.0 } else { -(t % 60.0) - 0.001 };
            let now = Now { clock: t, run: t, rate: 1.0, awake: 1.0, seed, eyes: (near >= 0.0).then_some(Vec3::new(0.3, 1.6, -2.0)), clocks: Clocks { near, ..Default::default() }, ..Default::default() };
            rig.still_into(&mut p); (m.habit)(&rig, &spec, &mut p, &now); rig.solve_parts(&p, &[], &mut f);
            if f.short[k] > 0.06 {
                let r = p.reach[k].unwrap(); let a = &rig.arms[k];
                let says: Vec<f32> = p.says.iter().map(|s| (s.1 * 10.0).round() / 10.0).collect();
                let key = format!("{:?} -> {:?}", r.from, r.to);
                let foot = f.bones[a.foot as usize].translation;
                let goal = Vec3::from(rig.frame(r.to, &p, &[], &f.bones, 0).translation); let from = Vec3::from(rig.frame(r.from, &p, &[], &f.bones, 0).translation);
                let e = seen.entry(key).or_insert((0, 0.0f32, format!("house {house} seed {seed} t {t:.1} near {near:.1} act at {says:?} foot {:.2} from {from:.2} to {goal:.2} long {:.2}+{:.2}+{:.2} was {}", Vec3::from(foot), a.l1, a.l2, a.l3, p.was[k].is_some())));
                e.0 += 1; if f.short[k] > e.1 { e.1 = f.short[k]; }
            }
        }
    }
    for (k, (n, much, x)) in seen { println!("{n:5} x, up to {much:.2} m: {k}\n        {x}"); }
}
