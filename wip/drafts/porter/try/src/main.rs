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
#[allow(dead_code)]
mod checks;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(|s| s.as_str()) {
        Some("every") => {
            let m = station::by_id(&a[1]).unwrap();
            let mut n = 0;
            for house in 0..2u8 { for variant in 0..3u8 {
                let v = checks::looked(m, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 1.0, station::Spec { long: 6.0, house, variant });
                n += v.len();
                println!("{} house {house}, variant {variant}, {} options, ten people each: {}", m.id, m.options.len(), if v.is_empty() { "nothing wrong".into() } else { v.join("\n    ") });
            } }
            std::process::exit((n > 0) as i32);
        }
        Some("seams") => {
            // what jumps when a job comes in the middle of whatever a machine does by itself, and when it goes on with that afterwards
            use body::{Body, Figure, WHOLE};
            use glam::Vec3;
            let m = station::by_id(&a[1]).unwrap();
            let show = a.get(2).is_some();
            let spec = station::Spec { long: 6.0, house: 0, variant: 0 };
            let rig = m.rig(&spec);
            let dt = 1.0 / 30.0;
            let mut worst = std::collections::BTreeMap::<String, (f32, String)>::new();
            for n in 0..40u64 { for near in [false, true] {
                let run = 3.0 + n as f32 * 7.3;
                let o = (n % m.options.len() as u64) as u8;
                let j = station::Job { option: o, seed: n * 31 + 9, has: WHOLE, tall: 1.65, awake: true, cruel: 0.5, fight: 0.5, things: check::about_them(n + 40), ..Default::default() };
                let s = (m.score)(&rig, &spec, &j);
                let fig = Figure::new(1.65);
                for end in [false, true] {
                    let mut was: Option<Vec<glam::Affine3A>> = None;
                    let mut grown: Vec<Vec3> = vec![];
                    let mut last: Vec<f32> = vec![0.0; rig.bones.len()];
                    let out = |g: &Vec<Vec3>, mut i: usize| loop { if g[i].min_element() < 0.05 { break true; } let on = rig.bones[i].on as usize; if on >= i { break false; } i = on; };
                    for u in -6i32..60 {
                        let at = u as f32 * dt;
                        let job = if end { if u < 0 { Some(s.long + at) } else { None } } else if u >= 0 { Some(at) } else { None };
                        let mut p = rig.still();
                        (p.now, p.rate) = (run + at, 1.0);
                        let mut now = station::Now { clock: run + at, run: run + at, rate: 1.0, t: job, eyes: Some(Vec3::new(1.5, 1.6, -3.0)), mood: 0.0, awake: 1.0, seed: n as u32 * 97 + 3, state: 0.6, ..Default::default() };
                        now.clocks.near = if near { 4.0 + at } else { -90.0 };
                        now.clocks.stare = -90.0;
                        now.clocks.empty = if end { if u < 0 { -1.0 } else { at } } else if u < 0 { 50.0 } else { -1.0 };
                        (m.habit)(&rig, &spec, &mut p, &now);
                        if let Some(t) = job { s.pose(&mut p, t); }
                        let mut who = vec![Body::default()];
                        let mut f = rig.solve(&p, &who);
                        if let Some(t) = job { for _ in 0..3 { let h = s.held(&rig, &p, &f, &who, t); who = h.iter().map(|h| fig.pose(h, t)).collect(); f = rig.solve(&p, &who); } }
                        if a.get(2).map(|q| q == &format!("{n}")).unwrap_or(false) && !end && !near && (-2..3).contains(&u) {
                            for (i, c) in p.cords.iter().enumerate().filter(|(_, c)| c.long.is_some() || c.live > 0.0 || c.wave[1] != 0.0) { println!("frame {u}: hose {i} {c:?}"); }
                            for q in &a[3..] { let b = rig.bone(q); println!("frame {u}: {q} at {:.3?} turn {:.3?}", f.bones[b as usize].translation, p.turn[b as usize]); }
                            for (b, r) in &p.rides { println!("frame {u}: rides {} {:.2?} -> {:.2?} {:.2}", rig.bones[*b as usize].name, r.from.0, r.to.0, r.mix); }
                            for (b, r, k) in &p.rode { println!("frame {u}: rode {} {:.2?} -> {:.2?} {:.2}, {k:.2} left", rig.bones[*b as usize].name, r.from.0, r.to.0, r.mix); }
                        }
                        if let Some(w) = &was {
                            for (i, (x, y)) in w.iter().zip(&f.bones).enumerate() {
                                let b = &rig.bones[i];
                                if out(&p.grow, i) || out(&grown, i) || b.name.starts_with("plate") || b.name.starts_with("you") { continue; }
                                let far = [Vec3::ZERO, Vec3::new(0.12, 0.0, 0.0), Vec3::new(0.0, -0.12, 0.0), Vec3::new(0.0, 0.0, 0.12)].into_iter().map(|q| (x.transform_point3(q) - y.transform_point3(q)).length()).fold(0.0, f32::max);
                                let k = format!("{} {}{}", if end { "end  " } else { "begin" }, b.name, if u == 0 { " AT THE SEAM" } else { "" });
                                let e = worst.entry(k).or_insert((0.0, String::new()));
                                if far > e.0 { *e = (far, format!("job {o}, n {n}, run {run:.1}, near {near}, frame {u}, {:.3} the frame before", last[i])); }
                                last[i] = far;
                            }
                        }
                        was = Some(f.bones.clone());
                        grown = p.grow.clone();
                    }
                }
            } }
            let mut v: Vec<_> = worst.into_iter().filter(|(k, v)| v.0 > if show { 0.05 } else { 0.10 } && (show || k.contains("SEAM"))).collect();
            v.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0));
            println!("{}: {} parts jump", m.id, v.len());
            for (k, (far, w)) in v.iter().take(60) { println!("  {far:.2} m  {k}: {w}"); }
        }
        Some("flips") => {
            // where the joints of a spine turn over about themselves within one picture
            use body::{Figure, WHOLE};
            let m = station::by_id(&a[1]).unwrap();
            let dt = 1.0 / 30.0;
            let spec = station::Spec { long: 6.0, house: 0, variant: 0 };
            let rig = m.rig(&spec);
            let mut all = 0;
            for n in 0..m.options.len() as u64 + 8 {
                let o = n as usize;
                let job = o < m.options.len();
                let j = station::Job { option: o as u8, seed: n * 31 + 9, has: WHOLE, tall: 1.65, awake: true, cruel: 0.5, fight: 0.5, things: check::about_them(n + 41), ..Default::default() };
                let s = (m.score)(&rig, &spec, &j);
                let fig = Figure::new(1.65);
                let long = if job { s.long } else { 26.0 };
                let mut was: Option<Vec<glam::Affine3A>> = None;
                for u in 0..(long / dt) as usize {
                    let at = u as f32 * dt;
                    let f = if job { check::moment(&m, &spec, &rig, Some(&s), &fig, at).1 } else {
                        let mut p = rig.still();
                        (p.now, p.rate) = (at, 1.0);
                        let mut now = station::Now { clock: at, run: at, rate: 1.0, eyes: Some(glam::Vec3::new(1.5, 1.6, -3.0)), awake: 1.0, seed: n as u32 * 97 + 3, state: 0.6, ..Default::default() };
                        (now.clocks.near, now.clocks.stare, now.clocks.empty) = (-90.0, -90.0, 50.0);
                        (m.habit)(&rig, &spec, &mut p, &now);
                        rig.solve(&p, &[])
                    };
                    if let Some(w) = &was {
                        for (k, c) in rig.joins.iter().enumerate() {
                            let rig::Join::Cord(c) = c else { continue };
                            let l = c.links[c.links.len() * 3 / 4] as usize;
                            let (x, y) = (w[l], f.bones[l]);
                            if x.matrix3.x_axis.length() < 0.05 || y.matrix3.x_axis.length() < 0.05 { continue; }
                            // (how far it has swung, and how far it has turned about itself on top of that)
                            let (dx, dy) = (glam::Vec3::from(x.matrix3.y_axis).normalize(), glam::Vec3::from(y.matrix3.y_axis).normalize());
                            let swung = dx.angle_between(dy).to_degrees();
                            let deg = (glam::Quat::from_rotation_arc(dx, dy) * glam::Vec3::from(x.matrix3.x_axis).normalize()).angle_between(glam::Vec3::from(y.matrix3.x_axis).normalize()).to_degrees();
                            if deg > 25.0 { all += 1; println!("{} {}: hose {k} ({}) at {at:.2}: {deg:.0} degrees about itself, and swings {swung:.0}", m.id, if job { m.options[o].id.into() } else { format!("by itself, {n}") }, rig.bones[c.links[0] as usize].name); }
                        }
                    }
                    was = Some(f.bones);
                }
            }
            println!("{all} of them");
        }
        Some("speeds") => {
            // the quickest an elbow or a hand goes: at each run, and when
            use body::{Figure, WHOLE};
            let m = station::by_id(&a[1]).unwrap();
            let least: f32 = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(0.16);
            let dt = 1.0 / 30.0;
            let spec = station::Spec { long: 6.0, house: 0, variant: 0 };
            let rig = m.rig(&spec);
            let mut all = vec![];
            for n in 0..(m.options.len() as u64) * 4 + 24 {
                let o = n as usize % m.options.len();
                let job = (n as usize) < m.options.len() * 4;
                let j = station::Job { option: o as u8, seed: n * 31 + 9, has: WHOLE, tall: [1.65f32, 1.9, 1.5, 1.75][n as usize % 4], awake: true, cruel: 0.5, fight: (n % 4) as f32 / 3.0, things: check::about_them(n + 41), ..Default::default() };
                let s = (m.score)(&rig, &spec, &j);
                let fig = Figure::new(j.tall);
                let long = if job { s.long } else { 26.0 };
                let mut was: Option<Vec<glam::Affine3A>> = None;
                let mut top = vec![(0.0f32, 0.0f32); rig.arms.len() * 2];
                for u in 0..(long / dt) as usize {
                    let at = u as f32 * dt;
                    let f = if job { check::moment(&m, &spec, &rig, Some(&s), &fig, at).1 } else {
                        let mut p = rig.still();
                        (p.now, p.rate) = (at, 1.0);
                        let mut now = station::Now { clock: at, run: at, rate: 1.0, eyes: Some(glam::Vec3::new(1.5, 1.6, -3.0)), awake: 1.0, seed: n as u32 * 97 + 3, state: 0.6, ..Default::default() };
                        (now.clocks.near, now.clocks.stare, now.clocks.empty) = (if n % 2 == 0 && at >= 3.0 { at - 3.0 } else { -90.0 }, -90.0, 50.0);
                        (m.habit)(&rig, &spec, &mut p, &now);
                        rig.solve(&p, &[])
                    };
                    if let Some(w) = &was {
                        for (k, a) in rig.arms.iter().enumerate() { for (q, b) in [a.fore, a.tool].into_iter().enumerate() {
                            let far = glam::Vec3::from(w[b as usize].translation - f.bones[b as usize].translation).length();
                            if far > top[k * 2 + q].0 { top[k * 2 + q] = (far, at); }
                        } }
                    }
                    was = Some(f.bones);
                }
                for (i, (far, at)) in top.iter().enumerate() { if *far > least { all.push((*far, format!("{} {}: {}.{} at {at:.2}", m.id, if job { format!("{} (n {n})", m.options[o].id) } else { format!("by itself, {n}") }, rig.arms[i / 2].name, ["elbow", "hand"][i % 2]))); } }
            }
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!("{} of them", all.len());
            for (f, w) in all.iter().take(70) { println!("  {f:.2} m  {w}"); }
        }
        Some("elbow") => {
            // elbow <id> <n> <arm> <second>: where a hand and its elbow are from its shoulder, as in `speeds`
            use body::{Figure, WHOLE};
            let m = station::by_id(&a[1]).unwrap();
            let (n, t0): (u64, f32) = (a[2].parse().unwrap(), a[4].parse().unwrap());
            let spec = station::Spec { long: 6.0, house: 0, variant: 0 };
            let rig = m.rig(&spec);
            let o = n as usize % m.options.len();
            let j = station::Job { option: o as u8, seed: n * 31 + 9, has: WHOLE, tall: [1.65f32, 1.9, 1.5, 1.75][n as usize % 4], awake: true, cruel: 0.5, fight: (n % 4) as f32 / 3.0, things: check::about_them(n + 41), ..Default::default() };
            let s = (m.score)(&rig, &spec, &j);
            let fig = Figure::new(j.tall);
            let arm = &rig.arms[rig.arm(&a[3])];
            let i = rig.arm(&a[3]);
            println!("{} of {:.1} s", m.options[o].id, s.long);
            for u in -14i32..15 {
                let at = t0 + u as f32 / 30.0;
                let (p, f, _) = check::moment(&m, &spec, &rig, Some(&s), &fig, at);
                let foot = f.bones[rig.bones[arm.foot as usize].on as usize] * rig.bones[arm.foot as usize].rest;
                let l = |b: kit::Id| foot.inverse().transform_point3(f.bones[b as usize].translation.into());
                let (w, e) = (l(arm.wrist), l(arm.fore));
                let r = p.reach[i].unwrap();
                println!("{at:.2}: wrist {w:.2} ({:.2} off), elbow {e:.2}; in the room {:.2}; from {:.2?} to {:.2?} {:.2} arc {:.2}", w.x.hypot(w.z), glam::Vec3::from(f.bones[arm.wrist as usize].translation), r.from, r.to, r.mix, r.arc);
            }
        }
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
                    let (_, f, who) = moment(&m, &spec, &rig, Some(&s), &fig, t);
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
                                if (q.x - head.x).abs() < 0.24 * k && q.y > hip.y - 0.1 && q.y < head.y + 0.22 * k && ahead > 0.0 && ahead < 0.46 { let e = all.entry(format!("{}:{} {n}", m.id, c.id)).or_insert((0.0, String::new())); if e.1.len() < 400 && !e.1.contains(&format!("[{t:.0}]")) { e.1 += &format!("[{t:.0}]{t:.1} {} {:.2} before, {:.2} high, {:.2} aside of {:.2}, head {:.2} {:.2}; ", a.name, ahead, q.y, q.x, head.x, head.y, tall); } e.0 += step / 9.0; }
                            }
                        }
                    }
                }
            } }
        }
        for (k, (t, w)) in &all { println!("CROSS {k}: {t:.2} s; {w}"); }
    }
}
