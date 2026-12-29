pub use bloom_mill::{arm, bale, body, cage, check, dice, doll, draw, flow, fly, growth, hall, heard, kit, lay, lights, line, paint, phrases, plan, ride, rig, score, shapes, shown, squash, stuff, toy, track, ways, works};
pub mod station {
    pub use bloom_mill::station::*;
    #[allow(unused_imports)]
    use {crate::kit::Bench, crate::rig::{Pose, Rig}, crate::score::Score, glam::Vec3};
    pub mod rattle_plate;
    pub mod porter;
    pub mod porter_hands;
    pub mod porter_score;
    pub mod magpie;
    pub mod magpie_score;
    pub const ALL: &[Make] = &[porter::MAKE, magpie::MAKE];
    pub fn lines(id: &str) -> &'static [Line] { match id { "porter" => porter::LINES, "magpie" => magpie::LINES, _ => bloom_mill::station::lines(id) } }
    pub fn by_id(id: &str) -> Option<&'static Make> { ALL.iter().find(|m| m.id == id).or_else(|| bloom_mill::station::by_id(id)) }
}
mod tool;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(|s| s.as_str()) {
        Some("tris") => {
            let m = station::by_id(&a[1]).unwrap();
            let r = m.rig(&station::Spec { house: a.get(2).and_then(|h| h.parse().ok()).unwrap_or(0), ..Default::default() });
            let mut n: std::collections::BTreeMap<String, usize> = Default::default();
            for t in r.idx.chunks(3).chain(r.open.chunks(3)) { let b = &r.bones[r.verts[t[0] as usize].bone as usize].name; let k = b.split('.').next().unwrap().to_string(); *n.entry(k).or_default() += 1; }
            let mut v: Vec<_> = n.into_iter().collect(); v.sort_by_key(|q| std::cmp::Reverse(q.1));
            println!("{} in all, {} parts: {:?}", r.triangles(), r.bones.len(), v);
        }
        _ => tool::main(),
    }
}
#[cfg(test)]
mod tries {
    use crate::station::*;
    /// How long each thing lasts, and whether he is through with it in time.
    #[test]
    fn long() {
        for m in [porter::MAKE, magpie::MAKE] {
        let spec = Spec { long: 6.0, ..Default::default() };
        let rig = m.bones(&spec);
        for i in 0..14u64 { let mut s = crate::score::Score::new(&rig, i * 7 + 1); if m.id == "porter" { porter_score::act(&mut s, &rig, i) } else { magpie_score::act(&mut s, &rig, i) }; println!("{} act {i}: {:.1} s", m.id, s.long); }
        for (o, c) in m.options.iter().enumerate() {
            let v: Vec<String> = (0..8u64).map(|n| { let j = Job { option: o as u8, seed: n * 31 + 3, has: 63, tall: 1.65, awake: true, cruel: (n % 4) as f32 / 3.0, fight: (n % 3) as f32 / 2.0, things: crate::check::about_them(n), ..Default::default() }; format!("{:.0}", (m.score)(&rig, &spec, &j).long) }).collect();
            println!("{} {}: {}", m.id, c.id, v.join(" "));
        }
        }
    }

    /// Does anything of it pass before somebody's face or front, nearer than an arm's length?
    #[test]
    fn crosses() {
        use crate::body::{Figure, J, WHOLE};
        use crate::check::{about_them, moment};
        use glam::Vec3;
        let mut all = std::collections::BTreeMap::<String, (f32, String)>::new();
        for m in [porter::MAKE, magpie::MAKE] {
            let spec = Spec { long: 6.0, house: 0, variant: 0 };
            let rig = m.bones(&spec);
            for (o, c) in m.options.iter().enumerate() { for n in 0..14u64 {
                let tall = [1.65f32, 1.75, 1.55, 2.0][n as usize % 4];
                let fig = Figure { has: WHOLE, ..Figure::new(tall) };
                let mut things = about_them(n + 40);
                if n % 3 == 0 { for (i, q) in things.iter_mut().enumerate().take(5) { *q = Thing { to: 1, dear: (i * 60) as u8, from: if i == 0 { from::HAND_L } else { from::NOWHERE }, ..Thing::common(["letter", "loaf", "hammer", "bottle", "knife"][i]) }; } }
                let j = Job { option: o as u8, seed: n * 31 + 9, has: WHOLE, tall: fig.build.tall, awake: true, cruel: (n % 3) as f32 / 2.0, fight: (n % 4) as f32 / 3.0, things, ..Default::default() };
                let s = (m.score)(&rig, &spec, &j);
                let step = 0.1;
                for i in 0..(s.long / step) as usize {
                    let t = i as f32 * step;
                    let (_, f, who) = moment(m, &spec, &rig, Some(&s), &fig, t);
                    let Some(b) = who.first() else { continue };
                    let (head, hip) = (b.pos(J::Head), b.pos(J::Seat));
                    let k = tall / 1.65;
                    for a in &rig.arms {
                        if a.name == "spine" || a.name.starts_with("leg") || a.name == "neck" { continue; }
                        let p = |x: crate::kit::Id| Vec3::from(f.bones[x as usize].translation);
                        for (x, y) in [(p(a.upper), p(a.fore)), (p(a.fore), p(a.wrist)), (p(a.wrist), Vec3::from(f.bones[a.tool as usize].transform_point3(Vec3::NEG_Y * a.l3)))] {
                            for u in 0..9 {
                                let q = x.lerp(y, u as f32 / 8.0);
                                let ahead = head.z - q.z;
                                if (q.x - head.x).abs() < 0.24 * k && q.y > hip.y - 0.1 && q.y < head.y + 0.22 * k && ahead > 0.02 && ahead < 0.62 { let e = all.entry(format!("{}:{} {n}", m.id, c.id)).or_insert((0.0, String::new())); if e.1.len() < 90 && !e.1.contains(&format!("{t:.0} ")) { e.1 += &format!("{t:.0} {} {:.2} before, {:.2} high; ", a.name, ahead, q.y); } e.0 += step / 9.0; }
                            }
                        }
                    }
                }
            } }
        }
        for (k, (t, w)) in &all { println!("CROSS {k}: {t:.2} s; {w}"); }
    }
}
