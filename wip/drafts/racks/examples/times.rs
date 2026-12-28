// how long each option takes, and when it serves: times <id> [much]
use bloom_mill::{score::{Deed, What}, station::{self, Job, Mind, Spec}};
use glam::Vec3;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = station::by_id(&a[1]).unwrap();
    let much = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(3.0);
    let spec = Spec::default();
    let rig = m.bones(&spec);
    let moods: [(&str, Mind); 5] = [("even", Mind::default()), ("glad", Mind { glad: 0.8, ..Default::default() }), ("afraid", Mind { fear: 0.8, ..Default::default() }), ("quiet", Mind { mute: 0.8, ..Default::default() }), ("lost", Mind { mute: 0.95, ..Default::default() })];
    for (o, c) in m.options.iter().enumerate() {
        print!("{:8}", c.id);
        for (name, mood) in moods {
            let (mut l, mut s0) = (vec![], vec![]);
            for seed in 0..16u64 {
                let mind = Mind { there: true, on: true, size: Vec3::new(0.40, 0.42, 0.42), class: 2, ..mood };
                let s = (m.score)(&rig, &spec, &Job { option: o as u8, seed: seed * 7919 + 3, has: 1, tall: 1.65, grade: 3, awake: true, much, at: Vec3::new(20.0, 1.5, -40.0), mind, ..Default::default() });
                l.push(s.long);
                if let Some(c) = s.cues.iter().find(|c| matches!(c.what, What::Deed(Deed::Serve(0)))) { s0.push(c.t) } else { s0.push(-1.0) }
            }
            l.sort_by(f32::total_cmp); s0.sort_by(f32::total_cmp);
            print!(" | {name} {:.1}-{:.1} S {:.1}-{:.1}", l[1], l[14], s0[1], s0[14]);
        }
        println!();
    }
}
