use bloom_mill::station::{Job, Spec, ALL};
use std::time::Instant;
fn main() {
    for m in ALL {
        let s = Spec { long: 6.0, ..Default::default() };
        let t = Instant::now(); let mut rig = m.rig(&s); for _ in 0..4 { rig = m.rig(&s); } let build = t.elapsed().as_secs_f64() * 200.0;
        let t = Instant::now(); let mut n = 0; let mut long = 0.0; let mut deeds = vec![];
        for seed in 0..40 { let q = (m.score)(&rig, &s, &Job { seed, has: 63, tall: 1.65, grade: 4, awake: true, cruel: 0.6, fight: 0.6, ..Default::default() }); n += q.cues.len(); long += q.long; if seed == 0 { deeds = q.cues.iter().filter(|c| matches!(c.what, bloom_mill::score::What::Deed(_))).map(|c| format!("{:.1}:{:?}", c.t, c.what)).collect(); } }
        println!("{:8} rig {build:6.1} ms, a score {:6.3} ms, {:.0} cues, {:.1} s long; deeds {deeds:?}", m.id, t.elapsed().as_secs_f64() * 25.0, n as f32 / 40.0, long / 40.0);
        // do variants have the same parts in the same order, whatever the look?
        let names = |s: &Spec| m.rig(s).bones.iter().map(|b| b.name.clone()).collect::<Vec<_>>();
        let a = names(&s); println!("         the same parts whatever the variant: {}, whatever the house: {}", (0..4).all(|v| names(&Spec { variant: v, ..s }) == a), names(&Spec { house: 1, ..s }) == a);
    }
}
