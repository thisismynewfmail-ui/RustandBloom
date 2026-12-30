pub use bloom_mill::{arm, bale, body, cage, check, dice, doll, draw, flow, fly, growth, hall, heard, kit, lay, lights, line, paint, phrases, plan, ride, rig, score, shapes, shown, squash, stuff, toy, track, ways, works};
pub mod station {
    pub use bloom_mill::station::*;
    #[allow(unused_imports)]
    use {crate::kit::Bench, crate::rig::{Pose, Rig}, crate::score::Score, glam::Vec3};
    pub mod rattle_plate;
    pub mod porter;
    pub mod porter_hands;
    pub mod porter_score;
    pub mod porter_idle;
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
            // the quickest an elbow or a hand goes at each run, and when; worked out as the running game does it, with what was a moment ago still there
            use body::{Body, Figure, Held, WHOLE};
            let m = station::by_id(&a[1]).unwrap();
            let least: f32 = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(0.16);
            let dt = 1.0 / 30.0;
            let spec = station::Spec { long: 6.0, house: 0, variant: 0 };
            let rig = m.rig(&spec);
            let mut all = vec![];
            let turning: Vec<usize> = (0..rig.bones.len()).filter(|b| ["cap", "head", "horn", "crown", "bird"].contains(&rig.bones[*b].name.as_str())).collect();
            for n in 0..(m.options.len() as u64) * 4 + 24 {
                let o = n as usize % m.options.len();
                let job = (n as usize) < m.options.len() * 4;
                let j = station::Job { option: o as u8, seed: n * 31 + 9, has: WHOLE, tall: [1.65f32, 1.9, 1.5, 1.75][n as usize % 4], awake: true, cruel: 0.5, fight: (n % 4) as f32 / 3.0, things: check::about_them(n + 41), ..Default::default() };
                let s = (m.score)(&rig, &spec, &j);
                let fig = Figure::new(j.tall);
                let long = if job { s.long } else { 26.0 };
                let mut f = rig.solve(&rig.still(), &[]);
                let mut who: Vec<Body> = vec![];
                let mut was: Option<Vec<glam::Affine3A>> = None;
                let mut top = vec![(0.0f32, 0.0f32); rig.arms.len() * 2];
                let mut turns = vec![(0.0f32, 0.0f32); turning.len()];
                for u in 0..(long / dt) as usize {
                    let at = u as f32 * dt;
                    let mut p = rig.still();
                    (p.now, p.rate) = (at, 1.0);
                    let mut now = station::Now { clock: at, run: at, rate: 1.0, t: job.then_some(at), eyes: Some(glam::Vec3::new(1.5, 1.6, -3.0)), awake: 1.0, seed: n as u32 * 97 + 3, state: 0.6, ..Default::default() };
                    (now.clocks.near, now.clocks.stare, now.clocks.empty) = (if !job && n % 2 == 0 && at >= 3.0 { at - 3.0 } else { -90.0 }, -90.0, if job { -1.0 } else { 50.0 });
                    (m.habit)(&rig, &spec, &mut p, &now);
                    if job {
                        s.pose(&mut p, at);
                        if u == 0 { who = vec![fig.pose(&Held { seat: glam::Affine3A::from_translation(glam::Vec3::Y * 1.2), ..Default::default() }, 0.0)]; }
                        for _ in 0..if u == 0 { 4 } else { 1 } { rig.solve_parts(&p, &who, &mut f); who = s.held(&rig, &p, &f, &who, at).iter().map(|h| fig.pose(h, at)).collect(); }
                    }
                    rig.solve_into(&p, &who, &mut f);
                    if u == 0 && job { for _ in 0..3 { rig.solve_into(&p, &who, &mut f); } }
                    if let Some(w) = &was {
                        for (k, a) in rig.arms.iter().enumerate() { for (q, b) in [a.fore, a.tool].into_iter().enumerate() {
                            let far = glam::Vec3::from(w[b as usize].translation - f.bones[b as usize].translation).length();
                            if far > top[k * 2 + q].0 { top[k * 2 + q] = (far, at); }
                        } }
                        for (k, b) in turning.iter().enumerate() {
                            let deg = w[*b].to_scale_rotation_translation().1.angle_between(f.bones[*b].to_scale_rotation_translation().1).to_degrees();
                            if deg > turns[k].0 { turns[k] = (deg, at); }
                        }
                    }
                    was = Some(f.bones.clone());
                }
                let whose = if job { format!("{} (n {n})", m.options[o].id) } else { format!("by itself, {n}") };
                for (i, (far, at)) in top.iter().enumerate() { if *far > least { all.push((*far, format!("m  {} {whose}: {}.{} at {at:.2}", m.id, rig.arms[i / 2].name, ["elbow", "hand"][i % 2]))); } }
                for (k, (deg, at)) in turns.iter().enumerate() { if *deg > 20.0 { all.push((*deg / 100.0, format!("x 100 degrees  {} {whose}: {} at {at:.2}", m.id, rig.bones[turning[k]].name))); } }
            }
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!("{} of them", all.len());
            for (f, w) in all.iter().take(90) { println!("  {f:.2} {w}"); }
        }
        Some("own") => {
            // own <id> <n> <arm> <second>: the same as `elbow` for what it does by itself, as in `speeds`
            let m = station::by_id(&a[1]).unwrap();
            let (n, t0): (u64, f32) = (a[2].parse().unwrap(), a[4].parse().unwrap());
            let spec = station::Spec { long: 6.0, house: 0, variant: 0 };
            let rig = m.rig(&spec);
            let arm = &rig.arms[rig.arm(&a[3])];
            let i = rig.arm(&a[3]);
            for u in -12i32..13 {
                let at = t0 + u as f32 / 30.0;
                let mut p = rig.still();
                (p.now, p.rate) = (at, 1.0);
                let mut now = station::Now { clock: at, run: at, rate: 1.0, eyes: Some(glam::Vec3::new(1.5, 1.6, -3.0)), awake: 1.0, seed: n as u32 * 97 + 3, state: 0.6, ..Default::default() };
                (now.clocks.near, now.clocks.stare, now.clocks.empty) = (if n % 2 == 0 && at >= 3.0 { at - 3.0 } else { -90.0 }, -90.0, 50.0);
                (m.habit)(&rig, &spec, &mut p, &now);
                let f = rig.solve(&p, &[]);
                let foot = f.bones[rig.bones[arm.foot as usize].on as usize] * rig.bones[arm.foot as usize].rest;
                let l = |b: kit::Id| foot.inverse().transform_point3(f.bones[b as usize].translation.into());
                let (w, e) = (l(arm.wrist), l(arm.fore));
                let r = p.reach[i].unwrap();
                if let Some(b) = (0..rig.bones.len()).find(|b| rig.bones[*b].name == "cap") { let peg = rig.bones[b].on as usize; println!("    cap at {:.2} looks {:.2}, slid {:.2}; peg looks {:.2}; heeds {:.2?}", f.bones[b].translation, f.bones[b].transform_vector3a((-glam::Vec3::Z).into()), p.slide[b], f.bones[peg].transform_vector3a((-glam::Vec3::Z).into()), p.heeds.iter().map(|h| (h.from, h.to, h.mix, h.much)).collect::<Vec<_>>()); }
                println!("{at:.2}: wrist {w:.2} ({:.2} off), elbow {e:.2}; in the room {:.2}; from {:.2?} to {:.2?} {:.2} arc {:.2}; was {:.2?}", w.x.hypot(w.z), glam::Vec3::from(f.bones[arm.wrist as usize].translation), r.from, r.to, r.mix, r.arc, p.was[i].map(|w| (w.0.from, w.0.to, w.0.mix, w.1)));
            }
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
                let (p, f, who) = check::moment(&m, &spec, &rig, Some(&s), &fig, at);
                let foot = f.bones[rig.bones[arm.foot as usize].on as usize] * rig.bones[arm.foot as usize].rest;
                let l = |b: kit::Id| foot.inverse().transform_point3(f.bones[b as usize].translation.into());
                let (w, e) = (l(arm.wrist), l(arm.fore));
                let r = p.reach[i].unwrap();
                if a.len() > 5 { if let Some(b) = (0..rig.bones.len()).find(|b| rig.bones[*b].name == "cap") {
                    let peg = rig.bones[b].on as usize;
                    let on = f.bones[rig.bones[peg].on as usize] * rig.bones[peg].rest;
                    let to = |s: rig::Spot| { let q = glam::Vec3::from(rig.frame(s, &p, &who, &f.bones, 0).translation); let l = on.inverse().transform_point3(q); (q, (-l.x).atan2(-l.z).to_degrees(), l.x.hypot(l.z)) };
                    println!("{at:.2} peg looks {:.2}; {}", f.bones[peg].transform_vector3a((-glam::Vec3::Z).into()), p.heeds.iter().filter(|h| h.bone as usize == peg).map(|h| { let (a, b) = (to(h.from), to(h.to)); format!("{:?} {:.2} {:.0} deg {:.2} off -> {:?} {:.2} {:.0} deg {:.2} off, {:.2}, much {:.2}", h.from, a.0, a.1, a.2, h.to, b.0, b.1, b.2, h.mix, h.much) }).collect::<Vec<_>>().join(" / "));
                } continue; }
                println!("{at:.2}: wrist {w:.2} ({:.2} off), elbow {e:.2}; in the room {:.2}; from {:.2?} to {:.2?} {:.2} arc {:.2}", w.x.hypot(w.z), glam::Vec3::from(f.bones[arm.wrist as usize].translation), r.from, r.to, r.mix, r.arc);
            }
        }
        Some("writes") => {
            // how long it takes to write a job
            use body::{Figure, WHOLE};
            let m = station::by_id(&a[1]).unwrap();
            let spec = station::Spec { long: 6.0, house: 0, variant: 0 };
            let rig = m.rig(&spec);
            for (o, c) in m.options.iter().enumerate() {
                let (mut all, mut most) = (0.0f64, 0.0f64);
                for n in 0..12u64 {
                    let j = station::Job { option: o as u8, seed: n * 31 + 9, has: WHOLE, tall: Figure::new(1.7).build.tall, awake: true, cruel: 0.5, fight: 0.6, things: check::about_them(n + 41), ..Default::default() };
                    let t = std::time::Instant::now();
                    let s = (m.score)(&rig, &spec, &j);
                    let q = t.elapsed().as_secs_f64() * 1e3;
                    all += q; most = most.max(q);
                    assert!(s.long > 0.0);
                }
                println!("{} {}: {:.2} ms, {:.2} at the most", m.id, c.id, all / 12.0, most);
            }
        }
        Some("crosses") => {
        use crate::body::{Figure, J, WHOLE};
        use crate::check::{about_them, moment};
        use glam::Vec3;
        let mut all = std::collections::BTreeMap::<String, (f32, String)>::new();
        for m in [station::porter::MAKE] {
            let spec = station::Spec { long: 6.0, house: 0, variant: 0 };
            let rig = m.bones(&spec);
            for (o, c) in m.options.iter().enumerate() { for n in 0..14u64 {
                let tall = [1.65f32, 1.75, 1.55, 2.0][n as usize % 4];
                let fig = Figure { has: WHOLE, ..Figure::new(tall) };
                let mut things = about_them(n + 40);
                if n % 3 == 0 { for (i, q) in things.iter_mut().enumerate().take(5) { *q = station::Thing { to: 1, dear: (i * 60) as u8, from: if i == 0 { station::from::HAND_L } else { station::from::NOWHERE }, ..station::Thing::common(["letter", "loaf", "hammer", "bottle", "knife"][i]) }; } }
                let j = station::Job { option: o as u8, seed: n * 31 + 9, has: WHOLE, tall: fig.build.tall, awake: true, cruel: (n % 3) as f32 / 2.0, fight: (n % 4) as f32 / 3.0, things, ..Default::default() };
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
        Some("sums") => {
            // every machine there is, in all it does and while it does nothing: one number for where all its parts are, to the bit
            use body::{Figure, WHOLE};
            let mix = |h: u64, v: f32| (h ^ v.to_bits() as u64).wrapping_mul(0x100000001b3).rotate_left(7);
            for m in bloom_mill::station::ALL.iter() {
                let mut h = 0xcbf29ce484222325u64;
                let mut n = 0u32;
                for house in 0..2u8 {
                    let spec = station::Spec { long: 6.0, house, variant: house };
                    let rig = m.rig(&spec);
                    let fig = Figure::new(1.7);
                    let mut take = |f: &rig::Frame| { for b in &f.bones { for v in b.to_cols_array() { h = mix(h, v); n += 1; } } };
                    for (o, _) in m.options.iter().enumerate() {
                        let j = station::Job { option: o as u8, seed: o as u64 * 31 + 9, has: WHOLE, tall: 1.7, awake: true, cruel: 0.5, fight: 0.6, things: check::about_them(o as u64 + 1), ..Default::default() };
                        let s = (m.score)(&rig, &spec, &j);
                        for k in 0..12 { take(&check::moment(m, &spec, &rig, Some(&s), &fig, s.long * (k as f32 + 0.37) / 12.0).1); }
                    }
                    for k in 0..12 { take(&check::moment(m, &spec, &rig, None, &fig, k as f32 * 3.3 + 0.7).1); }
                }
                println!("{} {h:016x} {n}", m.id);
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
