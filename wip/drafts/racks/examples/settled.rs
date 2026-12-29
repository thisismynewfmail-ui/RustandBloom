// is everything where it was when a score begins, and when it is over? which part is not, and by how much
use bloom_mill::station::{self, Job, Mind, Spec, throat};
use glam::{Quat, Vec3};
use std::collections::BTreeMap;
fn main() {
    let spec = Spec::default();
    for id in ["rack", "frame", "post", "niche", "heap"] {
        let m = station::by_id(id).unwrap();
        let rig = m.bones(&spec);
        let mut bad: BTreeMap<String, (i32, f32, f32, f32)> = BTreeMap::new();
        for (o, c) in m.options.iter().enumerate() { for seed in 0..18u64 {
            let mind = Mind { there: c.id != "empty", on: c.id != "wake", class: (seed % 5) as u8, fear: [0.1, 0.9][(seed % 4 == 3) as usize], glad: [0.0, 0.8][(seed % 4 == 1) as usize], mute: [0.0, 0.8][(seed % 4 == 2) as usize], tag: 240.0, ..Default::default() };
            let j = Job { option: o as u8, seed, has: 1, tall: 1.65, grade: 3, awake: mind.on, place: (seed as usize % throat::places(&rig)) as u8, kind: (seed / 6 % 2) as u8, much: 1.0 + (seed % 8) as f32, at: Vec3::new(20.0, 1.5, -30.0), mind, ..Default::default() };
            let s = (m.score)(&rig, &spec, &j);
            for t in [0.0, s.long] {
                let mut p = rig.still();
                s.pose(&mut p, t);
                for (i, b) in rig.bones.iter().enumerate() {
                    let (d, a, g) = (p.slide[i].length(), p.turn[i].angle_between(Quat::IDENTITY).to_degrees(), (p.grow[i] - Vec3::ONE).length());
                    if d > 0.004 || a > 1.5 || g > 0.03 {
                        let e = bad.entry(format!("{} {} {}", c.id, if t > 0.0 { "end  " } else { "start" }, b.name.trim_end_matches(|c: char| c.is_ascii_digit()))).or_default();
                        e.0 += 1; e.1 = e.1.max(d); e.2 = e.2.max(a); e.3 = e.3.max(g);
                    }
                }
            }
        } }
        println!("== {id}: {} kinds", bad.len());
        for (k, v) in bad { println!("   {k}: {} times, up to {:.0} mm, {:.0} degrees, {:.2} of its size", v.0, v.1 * 1000.0, v.2, v.3); }
    }
}
