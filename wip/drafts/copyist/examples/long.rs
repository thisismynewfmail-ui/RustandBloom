//! (mine only) how long each of its beats takes, for so many throws
use bloom_mill::score::{Deed, What};
use bloom_mill::station::{by_id, Job, Mind, Spec};
use glam::Vec3;
fn main() {
    let m = by_id("copyist").unwrap();
    let rig = m.bones(&Spec::default());
    let class: u8 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(2);
    for option in 7..15u8 {
        for seed in 0..12u64 {
            let j = Job { option, seed, has: 1, tall: 1.6, grade: 4, awake: true, cruel: seed as f32 / 7.0 % 1.0, much: 0.5, mind: Mind { there: true, on: true, class, fear: 0.3, size: Vec3::new(0.36, 0.38, 0.37), ..Default::default() }, kind: class, ..Default::default() };
            let s = (m.score)(&rig, &Spec::default(), &j);
            let at = |d: Deed| s.cues.iter().find(|c| c.what == What::Deed(d)).map_or("    -".into(), |c| format!("{:5.0}", c.t));
            let wrong: Vec<String> = s.cues.iter().filter_map(|c| match c.what { What::Deed(Deed::Wrong(n)) => Some(format!("{n}@{:.0}", c.t)), _ => None }).collect();
            println!("{:>7} {seed:>2}: {:5.0} s   frame {} eyes {} shell {} hair {} plate {} mouth {} thread {} opens {} over {}  {}", m.options[option as usize].id, s.long, at(Deed::Fit(0)), at(Deed::Fit(1)), at(Deed::Fit(3)), at(Deed::Fit(9)), at(Deed::Fit(8)), at(Deed::Fit(27)), at(Deed::Begin), at(Deed::Copy), at(Deed::Serve(0)), wrong.join(" "));
        }
    }
}
