//! What is said, heard and done, second by second:  cues <id> option seed cruel fight kind [says|all]
use bloom_mill::score::What;
use bloom_mill::station::{self, Job, Spec};
use glam::Vec3;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let m = station::by_id(&a[0]).unwrap();
    let spec = Spec { long: 6.0, ..Default::default() };
    let rig = m.rig(&spec);
    let n = |i: usize, d: f32| a.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(d);
    let j = Job { option: n(1, 0.0) as u8, seed: n(2, 1.0) as u64, has: n(6, 63.0) as u8, tall: 1.65, grade: n(7, 4.0) as u8, awake: true, cruel: n(3, 0.5), fight: n(4, 0.5), much: 0.5, at: Vec3::new(0.6, 1.5, -2.0), kind: n(5, 3.0) as u8, ..Default::default() };
    let s = (m.score)(&rig, &spec, &j);
    println!("{:.1} s", s.long);
    for c in &s.cues {
        match c.what {
            What::Say(w, t) => println!("{:6.2}  {w:?}: {t}", c.t),
            What::Deed(d) => println!("{:6.2}      {d:?}", c.t),
            What::Sound(n, ..) if a.last().is_some_and(|w| w == "all") => println!("{:6.2}          {n}", c.t),
            _ => {}
        }
    }
}
