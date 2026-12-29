//! When what happens in a score, for aiming pictures: when <station> [option= seed= has= tall= cruel= fight= much= kind=] [all=1]
use bloom_mill::body::Figure;
use bloom_mill::score::What;
use bloom_mill::station::{self, Job, Spec};
use glam::Vec3;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |k: &str, d: f32| a.iter().find_map(|w| w.strip_prefix(&format!("{k}=")).and_then(|v| v.parse().ok())).unwrap_or(d);
    let m = station::by_id(&a[0]).expect("a station");
    let spec = Spec { house: n("house", 0.0) as u8, variant: n("variant", 0.0) as u8, long: 6.0 };
    let rig = m.rig(&spec);
    let tall = n("tall", 1.65);
    let _ = Figure::new(tall);
    let j = Job { option: n("option", 0.0) as u8, seed: n("seed", 1.0) as u64, has: n("has", 63.0) as u8, tall, grade: 4, awake: n("awake", 1.0) > 0.5, cruel: n("cruel", 0.5), fight: n("fight", 0.7), much: n("much", 0.5), at: Vec3::new(0.6, 1.5, -2.0), kind: n("kind", 0.0) as u8, place: n("place", 0.0) as u8, ..Default::default() };
    let s = (m.score)(&rig, &spec, &j);
    println!("{} {}: {:.1} s", m.id, m.options[j.option as usize].id, s.long);
    for c in &s.cues {
        match c.what {
            What::Deed(d) => println!("  {:6.2}  DEED {d:?}", c.t),
            What::Say(v, w) => println!("  {:6.2}  {v:?}: {w}", c.t),
            What::Sound(w, _, l, p) if n("all", 0.0) > 0.5 => println!("  {:6.2}  sound {w} {l:.2} {p:.2}", c.t),
            _ => {}
        }
    }
    // every sound it uses, by name
    if n("names", 0.0) > 0.5 {
        let mut v: Vec<&str> = s.cues.iter().filter_map(|c| match c.what { What::Sound(w, ..) => Some(w), _ => None }).chain(s.hums.iter().map(|h| h.name)).collect();
        v.sort(); v.dedup(); println!("{}", v.join(" "));
    }
}
