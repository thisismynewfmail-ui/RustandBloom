//! For every machine that runs on a head, and everything it can do: how long it takes, when it has done it, when it has hold of somebody, until when a head is carried, what is said, and what hurts.
use bloom_mill::rig::Spot;
use bloom_mill::score::{Deed, What};
use bloom_mill::station::{self, Job, Mind, Sort, Spec};
use glam::Vec3;
fn main() {
    let _ = Spot::At(Vec3::ZERO);
    for m in station::ALL.iter().filter(|m| m.sort == Sort::Head) {
        for house in 0..1u8 {
            let spec = Spec { house, ..Default::default() };
            let rig = m.bones(&spec);
            for (i, o) in m.options.iter().enumerate() {
                let mut said = std::collections::BTreeSet::new();
                let (mut long, mut s0, mut s1, mut until, mut other, mut none) = (vec![], vec![], vec![], vec![], vec![], 0);
                for seed in 0..8u64 {
                    let mind = Mind { there: true, on: true, fear: (seed % 3) as f32 * 0.4, glad: if seed % 4 == 0 { 0.7 } else { 0.0 }, size: Vec3::new(0.36, 0.38, 0.37), ..Default::default() };
                    let j = Job { option: i as u8, seed: seed * 71 + 3, has: 1, tall: 1.65, grade: 3, awake: true, much: 3.0, at: Vec3::new(0.4, 1.5, -2.0), mind, ..Default::default() };
                    let s = (m.score)(&rig, &spec, &j);
                    long.push(s.long);
                    let f = |n: u8| s.cues.iter().find(|c| matches!(c.what, What::Deed(Deed::Serve(k)) if k == n)).map(|c| c.t);
                    match f(0) { Some(t) => s0.push(t), None => none += 1 }
                    if let Some(t) = f(1) { s1.push(t) }
                    for c in &s.cues { match c.what { What::Say(_, a) => { said.insert(a.to_string()); } What::Hurt(k) => { said.insert(format!("hurt{k:.1}")); } What::Deed(d) if !matches!(d, Deed::Serve(_)) => { other.push(format!("{d:?}")); } _ => {} } }
                    until.push(s.carried_until(0));
                }
                other.sort(); other.dedup();
                let r = |v: &Vec<f32>| if v.is_empty() { "-".to_string() } else { format!("{:.1}..{:.1}", v.iter().copied().fold(1e9f32, f32::min), v.iter().copied().fold(-1e9f32, f32::max)) };
                println!("{:9} {:8} long {:11} serves {:11}{} holds {:9} carried {:9} says {:?} {}", m.id, o.id, r(&long), r(&s0), if none > 0 { format!(" NONE in {none} of 8") } else { String::new() }, r(&s1), r(&until), said, other.join(","));
            }
        }
    }
}
