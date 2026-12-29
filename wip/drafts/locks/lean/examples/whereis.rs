// where a thing and a hand are: whereis <station> <option> <seed of the check> <thing> <arm> <from> <to> [step]
use bloom_mill::check::{about_them, moment};
use bloom_mill::body::Figure;
use bloom_mill::station::{self, Job, Spec};
use glam::Vec3;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let m = station::by_id(&a[0]).unwrap();
    let spec = Spec { long: 6.0, ..Default::default() };
    let rig = m.bones(&spec);
    let seed: u64 = a[2].parse().unwrap();
    let j = Job { option: m.option(&a[1]).unwrap(), seed, has: 63, tall: [1.65, 1.9, 1.6, 1.75][seed as usize % 4], grade: 4, awake: seed != 2, cruel: seed as f32 / 3.0, fight: seed as f32 / 3.0, much: 0.5, at: Vec3::new(0.6, 1.5, -2.0), things: about_them(seed), ..Default::default() };
    let s = (m.score)(&rig, &spec, &j);
    let (mut t, to): (f32, f32) = (a[5].parse().unwrap(), a[6].parse().unwrap());
    let step: f32 = a.get(7).map_or(0.1, |v| v.parse().unwrap());
    let fig = Figure::new(j.tall);
    let (i, arm) = (a[3].parse::<usize>().unwrap(), rig.arms.iter().position(|x| x.name == a[4]).unwrap());
    while t <= to {
        let (_, f, _) = moment(m, &spec, &rig, Some(&s), &fig, t);
        let q = &rig.arms[arm];
        println!("{t:6.2} thing {i} at {:.2}  {} at {:.2} short {:.2}", Vec3::from(f.things[i].translation), q.name, f.bones[q.tool as usize].transform_point3(Vec3::NEG_Y * q.l3), f.short[arm]);
        t += step;
    }
}
