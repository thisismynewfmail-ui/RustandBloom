// what a score says and does, second by second: times <station> <option> <seed> <things> [tall] [cruel]
use bloom_mill::score::What;
use bloom_mill::station::{self, Job, Spec, Thing, THINGS};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let m = station::by_id(&a[0]).unwrap();
    let spec = Spec { long: 6.0, ..Default::default() };
    let rig = m.bones(&spec);
    let mut things = [Thing::default(); THINGS];
    for (q, w) in things.iter_mut().zip(a.get(3).map(|s| s.as_str()).unwrap_or("").split(',')) { *q = Thing { to: 1, ..Thing::common(w) }; }
    if a[0] == "broker" { for (i, q) in things.iter_mut().enumerate() { q.to = [1u8, 3, 2, 4, 5, 6, 7, 1][i]; } }
    let j = Job { option: m.option(&a[1]).unwrap(), seed: a[2].parse().unwrap(), has: 63, tall: a.get(4).map_or(1.65, |v| v.parse().unwrap()), grade: 4, awake: true, cruel: a.get(5).map_or(0.5, |v| v.parse().unwrap()), fight: 0.5, much: 0.5, things, ..Default::default() };
    let s = (m.score)(&rig, &spec, &j);
    for c in &s.cues { match c.what { What::Say(w, x) => println!("{:6.2}  {w:?} {x}", c.t), What::Deed(d) => println!("{:6.2}      {d:?}", c.t), _ => {} } }
    println!("{:6.2}  over", s.long);
}
