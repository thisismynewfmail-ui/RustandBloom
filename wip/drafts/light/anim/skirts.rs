//! (for looking only: somebody in a skirt in a station, by themselves, at a few moments of it)
use super::gait::tests::{drive, FLAT};
use super::grasp::Measure;
use super::held::Hold;
use super::{Animator, Stance, Style};
use crate::anim::servo::Make;
use crate::body::build::{build, PersonLook, PersonMesh};
use crate::body::face::paint;
use crate::body::mesh::Surf;
use crate::body::shape::Condition;
use crate::body::skeleton::NB;
use crate::body::wardrobe::{def, Garment, Outfit};
use crate::color::Canvas;
use crate::droid::{book, code, form, founder, Class, Droid};
use crate::rng::Rng;
use bloom_mill::rig::Frame;
use bloom_mill::station::{self, Job, Now, Spec};
use glam::{Affine3A, Quat, Vec3};

struct Pic { w: i32, h: i32, px: Vec<[u8; 3]>, z: Vec<f32> }

/// One surface into a box of the picture.
#[allow(clippy::too_many_arguments)]
fn draw(p: &mut Pic, at: (i32, i32), box_: (i32, i32), s: &Surf, tex: &Canvas, m: Option<&[Affine3A]>, view: Quat, mid: Vec3, scale: f32) {
    let lamp = Vec3::new(-0.42, 0.62, 0.66).normalize();
    let half = (box_.0 as f32 * 0.5, box_.1 as f32 * 0.5);
    let pos: Vec<Vec3> = s.pos.iter().enumerate().map(|(i, q)| {
        let q = Vec3::from(*q);
        match m { Some(m) => (0..4).filter(|k| s.wgt[i][*k] > 0.0).map(|k| m[s.bone[i][k] as usize].transform_point3(q * 32.0) / 32.0 * s.wgt[i][k]).sum(), None => q }
    }).collect();
    let nrm: Vec<Vec3> = s.nrm.iter().enumerate().map(|(i, q)| {
        let q = Vec3::from(*q);
        match m { Some(m) => (0..4).filter(|k| s.wgt[i][*k] > 0.0).map(|k| m[s.bone[i][k] as usize].transform_vector3(q) * s.wgt[i][k]).sum(), None => q }
    }).collect();
    let to = |v: Vec3| { let q = view * (v - mid); Vec3::new(half.0 + q.x * scale, half.1 - q.y * scale, q.z) };
    for t in s.idx.chunks_exact(3) {
        let i = [t[0] as usize, t[1] as usize, t[2] as usize];
        let (a, b, d) = (to(pos[i[0]]), to(pos[i[1]]), to(pos[i[2]]));
        let area = (b.x - a.x) * (d.y - a.y) - (b.y - a.y) * (d.x - a.x);
        if area.abs() < 1e-6 { continue; }
        let (x0, x1) = (a.x.min(b.x).min(d.x).floor().max(0.0) as i32, (a.x.max(b.x).max(d.x).ceil() as i32).min(box_.0 - 1));
        let (y0, y1) = (a.y.min(b.y).min(d.y).floor().max(0.0) as i32, (a.y.max(b.y).max(d.y).ceil() as i32).min(box_.1 - 1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let w1 = ((px - a.x) * (d.y - a.y) - (py - a.y) * (d.x - a.x)) / area;
                let w2 = ((b.x - a.x) * (py - a.y) - (b.y - a.y) * (px - a.x)) / area;
                let w0 = 1.0 - w1 - w2;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 { continue; }
                let z = a.z * w0 + b.z * w1 + d.z * w2;
                let j = ((at.1 + y) * p.w + at.0 + x) as usize;
                if z <= p.z[j] { continue; }
                let uv = [0, 1].map(|k| s.uv[i[0]][k] * w0 + s.uv[i[1]][k] * w1 + s.uv[i[2]][k] * w2);
                let q = tex.get((uv[0] * tex.w as f32) as i32, (uv[1] * tex.h as f32) as i32);
                if q[3] < 128 { continue; }
                let c = [0, 1, 2].map(|k| (s.col[i[0]][k] as f32 * w0 + s.col[i[1]][k] as f32 * w1 + s.col[i[2]][k] as f32 * w2) / 255.0);
                let mut n = (nrm[i[0]] * w0 + nrm[i[1]] * w1 + nrm[i[2]] * w2).normalize_or(Vec3::Y);
                if (view * n).z < 0.0 { n = -n; }
                let v = view * n;
                let a2 = n * n;
                let face = a2.x * 0.74 + a2.z * 0.88 + a2.y * if n.y > 0.0 { 1.04 } else { 0.50 };
                let l = if (230..252).contains(&q[3]) { 1.25 } else { 0.46 * face + 0.60 * ((v.dot(lamp) + 0.10) / 1.10).max(0.0) };
                p.z[j] = z;
                p.px[j] = [0, 1, 2].map(|k| (q[k] as f32 * c[k] * l * 1.04).min(255.0) as u8);
            }
        }
    }
}

fn dressed(what: &str, a: u32) -> Outfit {
    let mut o = Outfit::default();
    for w in what.split('+') {
        let (id, col) = w.split_once(':').map_or((w, None), |(i, c)| (i, u32::from_str_radix(c, 16).ok()));
        if let Some(d) = def(id) {
            let mut g = Garment::make(d, 1, &mut Rng::new(5));
            if let Some(c) = col.or((id.contains("nanny") || id.contains("maid")).then_some(a)) { g.a = bloom_core::color::Rgb::hex(c); }
            o.put(g);
        }
    }
    o
}


#[test]
fn sheet() {
    let w = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
    let n = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let m = station::by_id(&w("STATION", "undoer")).expect("no such station");
    let spec = Spec { variant: n("VARIANT", 0.0) as u8, long: 6.0, house: n("HOUSE", 0.0) as u8 };
    let rig = m.rig(&spec);
    let option = m.option(&w("OPTION", "drawing")).expect("no such option") as u8;
    let wear = w("WEAR", "maiddress");
    let mut r = Rng::new(977);
    let mut d = Droid::new(Class::by_name(&w("CLASS", "nandroid")).unwrap(), n("MODEL", 0.0) as u8, &mut r);
    let genes = founder(Class::Nandroid, &mut r);
    let cast = code::Cast::of(&genes);
    let grade = n("GRADE", 4.0) as u8;
    d.head.grade = grade;
    for l in d.limbs.iter_mut().flatten().chain(d.torso.iter_mut()) { l.grade = grade; }
    let make = Make::of(&d, &cast);
    let f = form::Figure::of(&d, cast, 0.9);
    let dress = match d.model().art { book::Art::Nan(a) => a.dress, _ => 0x3A4A6A };
    let look = PersonLook { pheno: d.model().build.person(cast.size), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, outfit: dressed(&wear, dress), seed: 7, droid: Some(std::sync::Arc::new(f.clone())), ..PersonLook::reference(d.model().build.person(cast.size)) };
    let p: PersonMesh = build(&look);
    let measure = Measure::of(&p, &f);
    let seed: u64 = w("SEED", "1").parse().unwrap();
    let job = Job { option, seed, has: 63, tall: measure.tall, grade, awake: true, cruel: n("CRUEL", 0.5), fight: n("FIGHT", 0.8), ..Default::default() };
    let score = (m.score)(&rig, &spec, &job);
    let mut an = Animator::new(p.shape.clone(), Style::of(false, 0.5, 0.4, 0.6), true, 10);
    println!("{} {}: {:.1} s, a skirt: {}", m.id, w("OPTION", "drawing"), score.long, an.cloth.is_some());
    let times: Vec<f32> = match std::env::var("TIMES") { Ok(v) => v.split(',').filter_map(|x| x.parse().ok()).collect(), Err(_) => (0..8).map(|i| score.long * (i as f32 + 0.5) / 8.0).collect() };
    let views: Vec<f32> = w("VIEWS", "0,1.57").split(',').filter_map(|x| x.parse().ok()).collect();
    let (cw, ch) = (230, 330);
    let (cols, rows) = (times.len() as i32, views.len() as i32);
    let mut pic = Pic { w: cols * cw, h: rows * ch, px: vec![[0x70, 0x72, 0x64]; (cols * cw * rows * ch) as usize], z: vec![f32::MIN; (cols * cw * rows * ch) as usize] };
    let room = Affine3A::IDENTITY;
    let mut who = vec![];
    let mut frame = Frame::default();
    let (dt, mut t, mut k) = (1.0 / 30.0, 0.0f32, 0usize);
    let mut worst = (0.0f32, 0.0f32);
    while k < times.len() && t < score.long {
        let mut q = rig.still();
        (q.now, q.rate) = (t, 1.0);
        (m.habit)(&rig, &spec, &mut q, &Now { clock: t, run: t, t: Some(t), ..Default::default() });
        score.pose(&mut q, t);
        rig.solve_into(&q, &who, &mut frame);
        let held = score.held(&rig, &q, &frame, &who, t);
        let Some(h) = held.first() else { break };
        an.held_by(Some(Hold::of(h, &room, &an, &measure)));
        let mut dr = drive(&FLAT, &make, Stance::Stand);
        (dr.mood.fear, dr.mood.anger) = (0.7, 0.3);
        an.update(dt, &dr);
        let node = an.node().unwrap();
        who = vec![an.body(&node, &room, &measure, score.left(63, t))];
        // how far a thigh goes out from under them, and how far ahead, as the hips see it
        use crate::body::skeleton::B;
        let hips = an.frames.rot(B::Pelvis).inverse();
        for (a, b) in [(B::ThighL, B::ShinL), (B::ThighR, B::ShinR)] {
            let v = (hips * (an.frames.pos(b) - an.frames.pos(a))).normalize();
            let out = (v.x * if a == B::ThighL { -1.0 } else { 1.0 }).atan2(-v.y).to_degrees();
            let ahead = (-v.z).atan2(-v.y).to_degrees();
            worst = (worst.0.max(out), worst.1.max(ahead));
        }
        if std::env::var("PATH_OF").is_ok() && (t - times[0]).abs() < 0.4 { let q = h.seat.translation; println!("    {t:.2}: seat {:.2} {:.2} {:.2}  drop {:?} fold {:.2}", q.x, q.y, q.z, h.pins.len(), h.fold); }
        if t >= times[k] {
            let mats: Vec<Affine3A> = (0..NB).map(|b| Affine3A::from_rotation_translation(Quat::from_mat3a(&node.matrix3), Vec3::from(node.translation) * 32.0) * an.frames.skin(&p.rest, b)).collect();
            let mid = node.transform_point3(an.frames.pos(B::Pelvis) / 32.0) + Vec3::Y * 0.05;
            for (row, yaw) in views.iter().enumerate() {
                let view = Quat::from_rotation_x(n("PITCH", 0.12)) * Quat::from_rotation_y(*yaw + std::f32::consts::PI - Quat::from_mat3a(&node.matrix3).to_euler(glam::EulerRot::YXZ).0);
                let at = (k as i32 * cw, row as i32 * ch);
                draw(&mut pic, at, (cw, ch), &p.body, &p.atlas, Some(&mats), view, mid, 140.0);
                draw(&mut pic, at, (cw, ch), &p.face, &paint(&p.look, &an.face), Some(&mats), view, mid, 140.0);
            }
            println!("  {t:.1} s: parts {:06b}, fight {:.2}, pins {:?}", score.left(63, t), h.fight, h.pins.iter().filter(|p| p.2 > 0.05).map(|p| p.0).collect::<Vec<_>>());
            k += 1;
        }
        t += dt;
    }
    println!("  a thigh goes at most {:.0} degrees outwards and {:.0} ahead", worst.0, worst.1);
    let mut out = format!("P6 {} {} 255\n", pic.w, pic.h).into_bytes();
    out.extend(pic.px.iter().flatten());
    std::fs::write(w("OUT", "/tmp/claude-0/s/988394540130/scratchpad/mill/light/anim/sheet.ppm"), out).expect("somewhere to write");
}

/// Every station with every choice, twice: how far the hem comes up, and how far the knees.
#[test]
fn sweep() {
    use crate::body::skeleton::B;
    use bloom_mill::station::Sort;
    let only = std::env::var("ONLY").ok();
    let mut r = Rng::new(977);
    let d = Droid::new(Class::Nandroid, 0, &mut r);
    let genes = founder(Class::Nandroid, &mut r);
    let cast = code::Cast::of(&genes);
    let make = Make::of(&d, &cast);
    let f = form::Figure::of(&d, cast, 0.9);
    let look = PersonLook { outfit: dressed("maiddress", 0x3A4A6A), seed: 7, droid: Some(std::sync::Arc::new(f.clone())), ..PersonLook::reference(d.model().build.person(cast.size)) };
    let p: PersonMesh = build(&look);
    let measure = Measure::of(&p, &f);
    let room = Affine3A::IDENTITY;
    let mut lines = vec![];
    for m in station::ALL.iter().filter(|m| only.as_ref().is_none_or(|o| o.split(',').any(|o| o == m.id))) {
        for house in 0..2u8 {
            let spec = Spec { variant: 0, long: 6.0, house };
            let rig = m.rig(&spec);
            for (option, c) in m.options.iter().enumerate() {
                for seed in [house as u64 * 7919 + 3, house as u64 * 104729 + 41] {
                    let job = Job { option: option as u8, seed, has: 63, tall: measure.tall, grade: 4, awake: true, cruel: 0.5, fight: 0.8, ..Default::default() };
                    let score = (m.score)(&rig, &spec, &job);
                    let mut an = Animator::new(p.shape.clone(), Style::of(false, 0.5, 0.4, 0.6), true, 10);
                    let (mut who, mut frame) = (vec![], Frame::default());
                    let (dt, mut t) = (1.0 / 20.0, 0.0f32);
                    // (the share of the way from hem to hips that any part of the hem has come up; when; how much folded; a thigh)
                    let (mut worst, mut thigh, mut seen, mut mean) = ((0.0f32, 0.0f32, 0.0f32), (0.0f32, 0.0f32), 0, (0.0f32, 0.0f32));
                    while t < score.long.min(150.0) {
                        let mut q = rig.still();
                        (q.now, q.rate) = (t, 1.0);
                        (m.habit)(&rig, &spec, &mut q, &Now { clock: t, run: t, t: Some(t), ..Default::default() });
                        score.pose(&mut q, t);
                        rig.solve_into(&q, &who, &mut frame);
                        let held = score.held(&rig, &q, &frame, &who, t);
                        let Some(h) = held.first() else { break };
                        if h.neck { break }
                        an.held_by(Some(Hold::of(h, &room, &an, &measure)));
                        let mut dr = drive(&FLAT, &make, Stance::Stand);
                        (dr.mood.fear, dr.mood.anger) = (0.7, 0.3);
                        an.update(dt, &dr);
                        let node = an.node().unwrap();
                        let left = score.left(63, t);
                        who = vec![an.body(&node, &room, &measure, left)];
                        // (as long as there are hips and legs, and they are not packed up)
                        use bloom_mill::body::Part;
                        if left & Part::LegL.bit() == 0 || left & Part::LegR.bit() == 0 || left & Part::Torso.bit() == 0 { break; }
                        if h.fold < 0.3 && h.crush.is_none() && t > 0.3 {
                            seen += 1;
                            let hips = an.frames.rot(B::Pelvis).inverse();
                            let (mut up, mut all) = (0.0f32, 0.0f32);
                            for c in 0..12 {
                                let k = B::knot(c, 5);
                                let long = an.rest.at(B::Pelvis).y - an.rest.at(k).y;
                                let y = -(hips * (an.frames.pos(k) - an.frames.pos(B::Pelvis))).y;
                                up = up.max(1.0 - y / long);
                                all += (1.0 - y / long) / 12.0;
                            }
                            if up > worst.0 { worst = (up, t, h.fold); }
                            if all > mean.0 { mean = (all, t); }
                            for (a, b) in [(B::ThighL, B::ShinL), (B::ThighR, B::ShinR)] {
                                let v = (hips * (an.frames.pos(b) - an.frames.pos(a))).normalize();
                                let g = (-v.y).clamp(-1.0, 1.0).acos().to_degrees();
                                if g > thigh.0 { thigh = (g, t); }
                            }
                        }
                        t += dt;
                    }
                    if seen > 0 { lines.push((worst.0, format!("{:.2} at {:5.1} s  all round {:.2} at {:5.1} s  thigh {:2.0} at {:5.1} s   {} {} house {house} seed {seed}, {:.0} s of {:.0}", worst.0, worst.1, mean.0, mean.1, thigh.0, thigh.1, m.id, c.id, seen as f32 * dt, score.long))); }
                }
            }
        }
    }
    lines.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{} times", lines.len());
    for l in &lines { println!("{}", l.1); }
}

/// Whoever is in it: does a machine have them somewhere else from one picture to the next?
#[test]
fn jumps() {
    use bloom_mill::body::Figure;
    let mut lines = vec![];
    for m in station::ALL.iter() {
        for house in 0..2u8 {
            let spec = Spec { variant: 0, long: 6.0, house };
            let rig = m.rig(&spec);
            for (option, c) in m.options.iter().enumerate() {
                for seed in [house as u64 * 7919 + 3, house as u64 * 104729 + 41, 77] {
                    let job = Job { option: option as u8, seed, has: 63, tall: 1.7, grade: 4, awake: true, cruel: 0.5, fight: 0.8, at: Vec3::new(0.6, 1.5, -2.0), ..Default::default() };
                    let score = (m.score)(&rig, &spec, &job);
                    let (mut who, mut frame) = (vec![], Frame::default());
                    let (dt, mut t) = (1.0 / 60.0, 0.0f32);
                    let mut was: Vec<Option<(Vec3, Vec3)>> = vec![];
                    let mut worst = (0.0f32, 0.0f32, 0usize, Vec3::ZERO, Vec3::ZERO);
                    while t < score.long {
                        let mut q = rig.still();
                        (q.now, q.rate) = (t, 1.0);
                        (m.habit)(&rig, &spec, &mut q, &Now { clock: t, run: t, t: Some(t), ..Default::default() });
                        score.pose(&mut q, t);
                        let mut held = vec![];
                        for _ in 0..2 {
                            rig.solve_into(&q, &who, &mut frame);
                            held = score.held(&rig, &q, &frame, &who, t);
                            who = held.iter().map(|h| Figure { has: score.left(63, t), ..Figure::new(1.7) }.pose(h, t)).collect();
                        }
                        was.resize(held.len().max(was.len()), None);
                        for (i, h) in held.iter().enumerate() {
                            let at = Vec3::from(h.seat.translation);
                            if let Some((a, _)) = was[i] {
                                let far = at.distance(a);
                                if far > worst.0 { worst = (far, t, i, a, at); }
                            }
                            was[i] = Some((at, at));
                        }
                        t += dt;
                    }
                    lines.push((worst.0, format!("{:.2} m at {:5.2} s of {:5.1}  {} {} house {house} seed {seed}, the {} of them, from {:.2} to {:.2}", worst.0, worst.1, score.long, m.id, c.id, worst.2 + 1, worst.3, worst.4)));
                }
            }
        }
    }
    lines.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{} times, {} of them further than 0.2 m", lines.len(), lines.iter().filter(|l| l.0 > 0.2).count());
    for l in lines.iter().take(90) { println!("{}", l.1); }
}
