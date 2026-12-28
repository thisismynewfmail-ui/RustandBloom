// everything that can be asked of my five, in every dress, place and mood, at a few moments: does anything fall over, is anything nowhere?
use bloom_mill::{body::Figure, check, station::{self, Job, Mind, Spec, throat}};
use glam::Vec3;
fn main() {
    let fig = Figure::new(1.65);
    for id in ["rack", "frame", "post", "niche", "heap"] {
        let m = station::by_id(id).unwrap();
        let (mut n, mut longest, mut shortest) = (0, 0.0f32, 999.0f32);
        for (variant, house) in [(0u8, 0u8), (1, 0), (0, 1), (1, 1)] {
            let spec = Spec { variant, house, ..Default::default() };
            let (rig, dry) = (m.rig(&spec), m.bones(&spec));
            assert_eq!(rig.bones.len(), dry.bones.len(), "{id} has other parts without its paint");
            for (a, b) in rig.bones.iter().zip(&dry.bones) { assert_eq!(a.name, b.name); }
            for o in 0..m.options.len() as u8 { for place in 0..throat::places(&rig) as u8 { for (k, mood) in [Mind::default(), Mind { glad: 0.9, ..Default::default() }, Mind { fear: 0.95, ..Default::default() }, Mind { mute: 0.8, ..Default::default() }, Mind { mute: 1.0, ..Default::default() }, Mind { cross: 0.9, ..Default::default() }].into_iter().enumerate() { for on in [true, false] {
                let seed = (o as u64) << 20 ^ (place as u64) << 12 ^ (k as u64) << 4 ^ on as u64 ^ variant as u64 * 77;
                let class = (seed % 5) as u8;
                let mind = Mind { there: true, on, size: [Vec3::new(0.40, 0.38, 0.40), Vec3::new(0.40, 0.44, 0.46), Vec3::new(0.60, 0.70, 0.56), Vec3::new(0.44, 0.44, 0.50), Vec3::new(0.40, 0.62, 0.30)][class as usize], class, tag: 1240.0, ..mood };
                let j = Job { option: o, seed, place, has: 1, tall: 1.65, grade: (k as u8 % 5) + 1, awake: on, much: k as f32 * 2.0, kind: (k % 2) as u8, cruel: k as f32 / 5.0, at: Vec3::new(k as f32 * 9.0 - 20.0, 1.5, on as u8 as f32 * 60.0 - 30.0), mind, ..Default::default() };
                let s = (m.score)(&dry, &spec, &j);
                assert!(s.long.is_finite() && s.long > 0.3 && s.long < 60.0, "{id} {} takes {}", m.options[o as usize].id, s.long);
                assert!(s.cues.windows(2).all(|w| w[0].t <= w[1].t), "{id} {}: its cues are not in order", m.options[o as usize].id);
                longest = longest.max(s.long); shortest = shortest.min(s.long); n += 1;
                if (k + place as usize + o as usize) % 3 == 0 { for i in 0..3 { let t = s.long * (i as f32 + 0.5) / 3.0; let (_, f, who) = check::moment(m, &spec, &dry, Some(&s), &fig, t); assert!(f.bones.iter().all(|b| b.translation.is_finite() && b.translation.length() < 90.0), "{id} {} at {t:.2}: something is nowhere", m.options[o as usize].id); assert!(!who.is_empty()); } }
            } } } }
        }
        println!("{id}: {n} scores in four dresses, {shortest:.1} to {longest:.1} s, nothing falls over");
    }
}
