//! For the lead: where somebody's joints are, moment by moment, and what holds them:  joints <station> <option> <seed> <from> <to> <step> <joints..>
use bloom_mill::body::{Figure, J};
use bloom_mill::check;
use bloom_mill::station::{self, Job, Spec};
fn main() {
    let w: Vec<String> = std::env::args().skip(1).collect();
    let f = |i: usize| w[i].parse::<f32>().unwrap();
    let m = station::by_id(&w[0]).unwrap();
    let spec = Spec { long: 6.0, ..Default::default() };
    let rig = m.bones(&spec);
    let seed = f(2) as u64;
    let fig = Figure { has: [63, 63, 0b001111, 0b000011][seed as usize & 3], ..Figure::new([1.65, 1.9, 1.6, 1.75][seed as usize & 3]) };
    let s = (m.score)(&rig, &spec, &Job { option: f(1) as u8, seed, has: fig.has, tall: fig.build.tall, grade: 5 - (seed as u8 & 3), awake: seed != 2, cruel: seed as f32 / 3.0, fight: 1.0 - seed as f32 / 3.0, much: 0.4 + 0.2 * seed as f32, ..Default::default() });
    println!("{} long {:.2}, has {:06b}", w[0], s.long, fig.has);
    let mut t = f(3);
    while t < f(4) {
        let (_, _, who) = check::moment(m, &spec, &rig, Some(&s), &fig, t);
        let b = &who[0];
        let p = |j: J| { let v = b.pos(j); format!("[{:.2} {:.2} {:.2}]", v.x, v.y, v.z) };
        println!("{t:6.2} seat {} chest {} neck {} head {} wl {} wr {}", p(J::Seat), p(J::Chest), p(J::Neck), p(J::Head), p(J::WristL), p(J::WristR));
        t += f(5);
    }
}
