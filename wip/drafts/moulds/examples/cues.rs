//! What is said and done when: cues <station> <option> <seed> [cruel] [fight] [has] [tall]
use bloom_mill::score::What;
use bloom_mill::station::{by_id, Job, Spec};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize, d: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let m = by_id(&a[0]).unwrap();
    let spec = Spec::default();
    let rig = m.bones(&spec);
    let j = Job { option: n(1, 0.0) as u8, seed: n(2, 1.0) as u64, cruel: n(3, 0.5), fight: n(4, 0.4), has: n(5, 63.0) as u8, tall: n(6, 1.63), awake: true, much: 0.5, grade: 4, at: glam::Vec3::new(0.6, 1.5, -2.0), place: n(7, 40.0) as u8, ..Default::default() };
    let s = (m.score)(&rig, &spec, &j);
    let mut line = String::new();
    for c in &s.cues { match c.what { What::Say(w, t) => line += &format!("{:.1} {w:?} {t} | ", c.t), What::Deed(d) => line += &format!("{:.1} **{d:?}** | ", c.t), _ => {} } }
    println!("{} {} seed {}: {:.1} s, {} cues, {} fx: {line}", a[0], m.options[j.option as usize].id, j.seed, s.long, s.cues.len(), s.fx.len());
}
