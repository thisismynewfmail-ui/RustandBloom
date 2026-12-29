//! What happens when in a score: `cues <id> option=0 seed=1 has=63 tall=1.65 cruel= fight= much= kind= ax= ay= az= house= long= [sounds=1]`.
use bloom_mill::score::What;
use bloom_mill::station::{self, Job, Spec};
use glam::Vec3;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |k: &str, d: f32| a.iter().find_map(|w| w.strip_prefix(&format!("{k}="))).and_then(|v| v.parse().ok()).unwrap_or(d);
    let m = station::by_id(&a[0]).expect("no such station");
    let spec = Spec { house: n("house", 0.0) as u8, long: n("long", 6.0), variant: n("variant", 0.0) as u8 };
    let rig = m.rig(&spec);
    let o = a.iter().find_map(|w| w.strip_prefix("option=")).unwrap_or("0");
    let option = o.parse().ok().or_else(|| m.option(o)).expect("no such option");
    let j = Job { option, seed: n("seed", 1.0) as u64, has: n("has", 63.0) as u8, tall: n("tall", 1.65), grade: 4, awake: n("awake", 1.0) > 0.5, cruel: n("cruel", 0.5), fight: n("fight", 0.7), much: n("much", 0.5), kind: n("kind", 0.0) as u8, at: Vec3::new(n("ax", 0.6), n("ay", 1.5), n("az", -2.0)), ..Default::default() };
    let s = (m.score)(&rig, &spec, &j);
    println!("{:.1} s, {} cues, {} hums, {} fx", s.long, s.cues.len(), s.hums.len(), s.fx.len());
    for c in &s.cues {
        match c.what {
            What::Deed(d) => println!("{:6.1}  DEED {d:?}", c.t),
            What::Say(w, about) => println!("{:6.1}  {w:?}: {about}", c.t),
            What::Sound(name, ..) if n("sounds", 0.0) > 0.5 => println!("{:6.1}      {name}", c.t),
            _ => {}
        }
    }
    let mut v: Vec<&str> = s.cues.iter().filter_map(|c| if let What::Sound(n, ..) = c.what { Some(n) } else { None }).chain(s.hums.iter().map(|h| h.name)).collect();
    v.sort(); v.dedup();
    println!("{}", v.join(" "));
}
