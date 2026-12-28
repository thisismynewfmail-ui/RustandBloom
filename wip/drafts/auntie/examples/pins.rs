//! Where a joint is and where it ought to be: pins <id> <seed> from to step
use bloom_mill::body::{Figure, WHOLE};
use bloom_mill::check;
use bloom_mill::station::{self, Job, Spec};
use glam::Vec3;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let m = station::by_id(&a[0]).unwrap();
    let spec = Spec { long: 6.0, ..Default::default() };
    let rig = m.rig(&spec);
    let seed: u64 = a[1].parse().unwrap();
    let op: u8 = a.get(5).map_or(0, |v| v.parse().unwrap());
    let q = seed as usize & 3;
    let fig = Figure { has: [WHOLE, WHOLE, 0b001111, 0b000011][q], ..Figure::new([1.65, 1.9, 1.6, 1.75][q]) };
    let j = Job { option: op, seed, has: fig.has, tall: fig.build.tall, grade: 5 - q as u8, awake: q != 2, cruel: q as f32 / 3.0, fight: q as f32 / 3.0, much: 0.5, at: Vec3::new(0.6, 1.5, -2.0), kind: (seed % 8) as u8, ..Default::default() };
    let s = (m.score)(&rig, &spec, &j);
    let (mut t, to, step): (f32, f32, f32) = (a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].parse().unwrap());
    while t < to {
        let (_, f, who) = check::moment(m, &spec, &rig, Some(&s), &fig, t);
        let mut p = rig.still(); s.pose(&mut p, t);
        print!("{t:6.2}");
        for (h, b) in s.held(&rig, &p, &f, &who, t).iter().zip(&who) { print!("  seat {:.2}", Vec3::from(h.seat.translation)); for (jt, at, w) in &h.pins { print!("  {jt:?} {:.2}{}", w, if *w > 0.9 && b.pos(*jt).distance(*at) > 0.05 { format!(" at {:.2} is {:.2}", at, b.pos(*jt)) } else { String::new() }); } }
        println!();
        t += step;
    }
}
