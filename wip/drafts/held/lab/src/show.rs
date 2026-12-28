// Real androids in the machines, with the animator of the bench, drawn without the game.
#![allow(dead_code, unused_imports, unused)]
pub use bloom_core::{body, civ, color, crew, droid, genome, mood, noise, rng, world};
pub mod life {
    pub use bloom_core::life::*;
    pub mod passion {
        pub struct Show { pub act: crate::anim::Act, pub stance: crate::anim::Stance, pub feel: &'static str, pub secs: (f32, f32) }
        pub const SHOWS: &[Show] = &[];
    }
}
pub mod anim;
use anim::grasp::Measure;
use anim::{*, expr::Signs, held::*, servo::Make};
use bloom_core::body::{build::{PersonLook, PersonMesh, self}, face, skeleton::*, wardrobe::*};
use bloom_core::droid::{*, code::Cast, form::{self, Figure}};
use bloom_core::mood::Mood;
use bloom_core::rng::Rng;
use bloom_mill::{body::{Body, Held, Part, J}, draw::*, rig::{Frame, Rig, Vert, Spot, Pose as MPose}, score::{Deed, What}, station::{self, Clocks, Job, Mind, Now, Spec}, fly};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::collections::HashMap;

struct Who { d: Droid, cast: Cast, make: Make, mesh: PersonMesh, a: Animator, m: Measure, tall: f32, has: u8, sheds: Vec<(u8, Seat, Shed)>, off: u8 }

fn skin(p: &PersonMesh, x: &dyn Fn(usize) -> Affine3A, keep: &dyn Fn(B) -> bool, faced: Option<&face::FaceState>) -> Rig {
    let pic = faced.map(|f| face::paint(&p.look, f));
    let mut parts: Vec<(&bloom_core::body::mesh::Surf, &bloom_core::color::Canvas)> = vec![(&p.body, &p.atlas)];
    if let Some(c) = &pic { if !p.face.idx.is_empty() { parts.push((&p.face, c)); } }
    let w = parts.iter().map(|c| c.1.w).max().unwrap();
    let h: i32 = parts.iter().map(|c| c.1.h).sum();
    let mut out = Rig::bare(w, h);
    out.px = vec![[0; 4]; (w * h) as usize];
    let m: Vec<Affine3A> = (0..NB).map(|i| x(i)).collect();
    let mut y0 = 0;
    for (s, c) in parts {
        for y in 0..c.h { for x in 0..c.w { let mut p = c.get(x, y); p[3] = if p[3] < 128 { 0 } else if (230..252).contains(&p[3]) { 190 } else if (204..228).contains(&p[3]) { 236 } else { 255 }; out.px[((y0 + y) * w + x) as usize] = p; } }
        let base = out.verts.len() as u32;
        let mut own = vec![];
        for i in 0..s.pos.len() {
            let (mut q, mut n, mut top) = (Vec3::ZERO, Vec3::ZERO, (0.0, 0usize));
            for k in 0..4 {
                let g = s.wgt[i][k];
                if g <= 0.0 { continue; }
                let b = s.bone[i][k] as usize;
                q += m[b].transform_point3(Vec3::from(s.pos[i])) * g;
                n += m[b].transform_vector3(Vec3::from(s.nrm[i])) * g;
                if g > top.0 { top = (g, b); }
            }
            own.push(B::from_index(top.1));
            let c0 = s.col[i];
            out.verts.push(Vert { p: q, n: n.normalize_or(Vec3::Y), uv: Vec2::new(s.uv[i][0] * c.w as f32 / w as f32, (y0 as f32 + s.uv[i][1] * c.h as f32) / h as f32), bone: 0, polish: 0.3, tint: [c0[0], c0[1], c0[2]], mark: 0 });
        }
        for t in s.idx.chunks_exact(3) {
            if t.iter().any(|i| !keep(own[*i as usize])) { continue; }
            out.idx.extend([t[0] + base, t[1] + base, t[2] + base]);
        }
        y0 += c.h;
    }
    out
}
fn seat_of(b: B) -> Seat {
    Seat::LIMBS.into_iter().find(|s| build::descends(b, s.bone())).unwrap_or(if build::descends(b, B::Head) { Seat::Head } else { Seat::Torso })
}
fn metres(m: Affine3A) -> Affine3A { Affine3A { translation: m.translation / 32.0, ..m } }

impl Who {
    fn new(o: &HashMap<&str, &str>, class: Class, model: u8, grade: u8, has: u8, seed: u64) -> Who {
        let mut r = Rng::new(seed);
        let mut d = Droid::new(class, model, &mut r);
        let cast = Cast::of(&founder(class, &mut r));
        for s in Seat::ALL { if let Some(l) = d.limb_mut(s) { l.grade = grade; cast.stamp(l); } }
        let tall = d.tall();
        for s in Seat::ALL { if has & 1 << s.i() == 0 { d.take(s); } }
        d.on = o.get("off").is_none();
        let dress = match d.model().art { book::Art::Nan(a) => a.dress, _ => 0x3A4A6A };
        let mut outfit = Outfit::default();
        if let Some(w) = o.get("wear") { for (g) in w.split(',').filter(|g| !g.is_empty() && *g != "none") { let (id, hue) = g.split_once(':').map_or((g, 0x2A2A30), |(a, h)| (a, u32::from_str_radix(h, 16).unwrap())); outfit.put(Garment::named(id, hue, 0xE8E4DC, Pattern::Solid, 1)); } }
        else if class == Class::Nandroid { outfit.put(Garment::named("nanuniform", dress, 0xE8E4DC, Pattern::Solid, 1)); outfit.put(Garment::named("lobecap", 0xf2f0ec, 0xE8E4DC, Pattern::Solid, 1)); }
        let f = Figure::of(&d, cast, 0.9);
        let mut l = PersonLook::reference(d.model().build.person(cast.size));
        l.outfit = outfit;
        l.droid = Some(std::sync::Arc::new(f));
        let mesh = build::build(&l);
        let make = Make::of(&unsafe { std::mem::transmute::<&Droid, &Droid>(&d) }.clone(), &cast);
        let mut a = Animator::new(mesh.shape.clone(), Style::of(false, 0.5, 0.4, 0.6), true, seed);
        let m = Measure::of(&mesh, l.droid.as_ref().unwrap());
        Who { d, cast, make, mesh, a, m, tall, has, sheds: vec![], off: 0 }
    }
}

struct Stage<'a> { rig: Rig, spec: Spec, make: &'a station::Make, score: Option<bloom_mill::score::Score>, now: Now }
impl Stage<'_> {
    fn pose(&self, t: f32) -> MPose {
        let mut p = self.rig.still();
        (p.now, p.rate) = (t, 1.0);
        (self.make.habit)(&self.rig, &self.spec, &mut p, &Now { clock: t, run: t, t: self.score.as_ref().map(|_| t), ..self.now });
        if let Some(s) = &self.score { s.pose(&mut p, t); }
        p
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = a.iter().filter(|w| !w.contains('=')).map(|w| w.as_str()).collect();
    let o: HashMap<&str, &str> = a.iter().filter_map(|w| w.split_once('=')).collect();
    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    if words[0] == "bench" { return bench(&o, words[1]); }
    let m = station::by_id(words[0]).expect("no such station");
    let spec = Spec { variant: n("variant", 0.0) as u8, long: n("long", 6.0), house: n("house", 0.0) as u8 };
    let has = n("has", 63.0) as u8;
    let class = Class::by_name(o.get("droid").copied().unwrap_or("nandroid")).expect("class");
    let new_who = |k: u64| Who::new(&o, class, n("model", 0.0) as u8, n("grade", 4.0) as u8, has, n("who", 1.0) as u64 + k);
    let first = new_who(0);
    let mut mood = Mood::default();
    for q in o.get("mood").copied().unwrap_or("fear:0.8").split(',') { if let Some((k, v)) = q.split_once(':') { mood.add(k, v.parse().unwrap()); } }
    let job = Job { option: n("option", 0.0) as u8, seed: n("seed", 1.0) as u64, has, tall: first.tall, grade: n("grade", 4.0) as u8, awake: o.get("off").is_none(), cruel: n("cruel", 0.5), fight: if o.contains_key("off") { 0.0 } else { n("fight", 0.7) }, much: n("much", 0.5), at: Vec3::new(0.6, 1.5, -2.0), ..Default::default() };
    let rig = m.rig(&spec);
    let score = Some((m.score)(&rig, &spec, &job));
    let long = score.as_ref().map_or(6.0, |s| s.long);
    println!("{}: {:.1} s; {} {:.2} m", m.id, long, first.d.model().name, first.tall);
    if o.contains_key("cues") { if let Some(s) = &score { for c in &s.cues { if let What::Deed(d) = c.what { print!("{:.2} {d:?}  ", c.t); } } println!(); } }
    let st = Stage { rig, spec, make: m, score, now: Now { rate: 1.0, eyes: Some(Vec3::new(1.5, 1.6, -5.0)), mood: 0.3, awake: 1.0, seed: 1, ..Default::default() } };
    let times: Vec<f32> = match o.get("t") { Some(v) => v.split(',').filter_map(|v| v.parse().ok()).collect(), None => (0..6).map(|i| long * (i as f32 + 0.35) / 6.0).collect() };
    let (w, h) = o.get("size").and_then(|s| s.split_once('x')).map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap_or((620, 520));
    let cols = (n("cols", 3.0) as i32).min(times.len() as i32).max(1);
    let mut out = Picture::new(w * cols, h * ((times.len() as i32 + cols - 1) / cols), [0, 0, 0, 255]);
    let mut room = if o.get("light") == Some(&"plain") { Room::plain() } else { Room::mill() };
    room.wall = o.get("wall").and_then(|w| w.parse().ok());
    if o.contains_key("nofloor") { room.floor = false; }
    let fps = n("fps", 30.0);
    let mut spent = (0u128, 0usize);
    let mut who: Vec<Who> = vec![new_who(0)];
    let mut bodies: Vec<Body> = vec![Body::default()];
    let mut last = n("from", 0.0);
    let mut begun = false;
    let (mut p, mut f) = (st.pose(last), Frame::default());
    f = st.rig.solve(&p, &bodies);
    for (k, t1) in times.iter().enumerate() {
        let t0 = last;
        let steps = ((t1 - t0) * fps).round() as i32;
        let mut worst = (0.0f32, J::Seat, 0.0f32);
        let mut held: Vec<Held> = vec![];
        for i in (begun as i32)..=steps {
            begun = true;
            let t = t0 + i as f32 / fps;
            p = st.pose(t);
            f = st.rig.solve(&p, &bodies);
            let s = st.score.as_ref().unwrap();
            // (the first time round nobody knows where anybody is)
            for round in 0..(if i == 0 { 4 } else { 1 }) {
                held = s.held(&st.rig, &p, &f, &bodies, t);
                while who.len() < held.len() { who.push(new_who(who.len() as u64)); }
                if i == 0 {
                    for q in &mut who { q.a = Animator::new(q.mesh.shape.clone(), Style::of(false, 0.5, 0.4, 0.6), true, 1); }
                }
                let cues: Vec<_> = if i == 0 { vec![] } else { s.between(t - 1.0 / fps, t).to_vec() };
                bodies = held.iter().zip(who.iter_mut()).enumerate().map(|(wi, (h, q))| {
                    for c in &cues {
                        match c.what {
                            What::Hurt(v) => q.a.hurts(v),
                            What::Deed(Deed::Off(part, n)) if wi == 0 && part != Part::Head && part != Part::Torso => {
                                let seat = Seat::ALL[part as usize];
                                if let Some(l) = q.d.take(seat) {
                                    let lies = form_slack(&l);
                                    q.sheds.push((n, seat, Shed::of(&q.a, seat, &lies)));
                                    q.off |= part.bit();
                                    q.make = Make { on: q.make.on, ..Make::of(&q.d, &q.cast) };
                                    q.a.hurts(1.0);
                                }
                            }
                            _ => {}
                        }
                    }
                    if i == 0 {
                        // (what had come off by then)
                        for c in s.cues.iter().filter(|c| c.t <= t) { if let What::Deed(Deed::Off(part, n)) = c.what { let seat = Seat::ALL[part as usize]; if round == 0 { if let Some(l) = q.d.take(seat) { let lies = form_slack(&l); let mut sh = Shed::of(&q.a, seat, &lies); sh.settle(); q.sheds.push((n, seat, sh)); q.off |= part.bit(); q.make = Make { on: q.make.on, ..Make::of(&q.d, &q.cast) }; } } } }
                    }
                    let room = Affine3A::IDENTITY;
                    let now = std::time::Instant::now();
                    q.a.held_by(Some(Hold::of(h, &room, &q.a, &q.m)));
                    let make = Make { charge: 1.0, ..q.make };
                    let far = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
                    q.a.update(1.0 / fps, &Drive { pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::from_name(o.get("act").copied().unwrap_or("")), rate: 1.0, tgt: None, gaze: None, mood, signs: Signs { light: 0.3, ..Default::default() }, talk: n("talk", 0.0), hurt: [0.0; 6], shock: n("shock", 0.0), seat: 0.0, wind: Vec3::ZERO, hold: [0; 2], arm: None, view: None, reel: None, woe: Default::default(), make: Some(&make), ground: &far });
                    let node = q.a.node().unwrap();
                    let b = q.a.body(&node, &room, &q.m, q.has & !q.off);
                    spent.0 += now.elapsed().as_nanos(); spent.1 += 1;
                    b
                }).collect();
                f = st.rig.solve(&p, &bodies);
            }
            for q in &mut who { for (n, _, s) in &mut q.sheds { if let Some(x) = f.things.get(*n as usize) { s.step(x, 1.0 / fps); } } }
            last = t;
            if t > 0.2 { for (h, b) in held.iter().zip(&bodies) { for (j, at, w) in &h.pins { if *w > 0.97 && b.has(Part::of(*j)) { let e = (b.pos(*j) - *at).length(); if e > worst.0 { worst = (e, *j, t); } } } } }
        }
        println!("t {t1:5.1}: the worst of the pins is {:.1} cm off ({:?} at {:.2}); the seat has given {:.1} cm; {}", worst.0 * 100.0, worst.1, worst.2, held.iter().zip(&bodies).map(|(h, b)| (b.pos(J::Seat) - Vec3::from(h.seat.translation)).length()).fold(0.0, f32::max) * 100.0, who[0].a.doing());
        // ---- and drawn
        let mut dolls: Vec<Rig> = vec![];
        for q in &who {
            let node = q.a.node().unwrap();
            let gone = q.off;
            dolls.push(skin(&q.mesh, &|i| node * metres(q.a.frames.skin(&q.a.rest, i)), &|b| gone & 1 << seat_of(b).i() == 0, Some(&q.a.face)));
            for (n, seat, s) in &q.sheds {
                let Some(x) = f.things.get(*n as usize) else { continue };
                let at = s.frames(x, &q.a.rest);
                let root = *x * Affine3A::from_translation(-q.a.rest.at(seat.bone()) / 32.0);
                dolls.push(skin(&q.mesh, &|i| at.iter().find(|(b, _)| b.i() == i).map_or(root, |a| a.1), &|b| seat_of(b) == *seat, None));
            }
        }
        let motes = if o.contains_key("motes") { st.score.as_ref().map(|s| fly::all(s, *t1, &mut |spot: Spot, way: Vec3, t: f32| { let x = st.rig.frame(spot, &p, &bodies, &f.bones, 0); (x.translation.into(), x.transform_vector3(way).normalize_or(Vec3::Y)) })).unwrap_or_default() } else { vec![] };
        let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };
        let mut rigs = vec![];
        if !o.contains_key("bare") { rigs.push((&st.rig, &f, Affine3A::IDENTITY, &p.heat[..], &p.lamp[..])); }
        rigs.extend(dolls.iter().map(|d| (d, &one, Affine3A::IDENTITY, &[][..], &[][..])));
        let mut room = room.clone();
        for (l, k) in st.rig.lamps.iter().zip(&p.lamp) { room.lights.push((f.bones[l.bone as usize].transform_point3(l.at), l.rgb.map(|c| c * k), l.reach)); }
        let to = o.get("at").map(|v| if *v == "face" { bodies[0].pos(J::Head) } else if *v == "body" { bodies[0].pos(J::Chest) } else { let v: Vec<f32> = v.split(',').filter_map(|v| v.parse().ok()).collect(); Vec3::new(v[0], v[1], v[2]) }).unwrap_or(Vec3::new(0.0, n("high", m.view[0]), 0.0));
        let eye = Eye { fov: n("fov", 45.0), ..Eye::round(to, n("yaw", m.view[1]), n("pitch", m.view[2]), n("far", m.view[3])) };
        let mut q = picture(w * 2, h * 2, &eye, &room, &Scene { rigs, loose: vec![], motes }).half();
        q.note(4, 4, &format!("{t1:.1}"), 2);
        out.stamp(&q, k as i32 % cols * w, k as i32 / cols * h);
    }
    println!("{:.0} us an update", spent.0 as f32 / 1000.0 / spent.1.max(1) as f32);
    std::fs::write(words[1], out.png()).unwrap();
}
fn form_slack(l: &Lump) -> Pose { Pose::default() }

/// Nobody but whoever is held, by whatever the words say: `pins=wl,wr,al,ar,el,kl,c,n` `lie=1` `tilt=deg` `tries=Kick side=1 secs=2` `fold=` `move=1`.
fn bench(o: &HashMap<&str, &str>, file: &str) {
    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let class = Class::by_name(o.get("droid").copied().unwrap_or("nandroid")).expect("class");
    let mut q = Who::new(o, class, n("model", 0.0) as u8, n("grade", 4.0) as u8, n("has", 63.0) as u8, n("who", 1.0) as u64);
    let mut mood = Mood::default();
    for q in o.get("mood").copied().unwrap_or("fear:0.8").split(',') { if let Some((k, v)) = q.split_once(':') { mood.add(k, v.parse().unwrap()); } }
    let times: Vec<f32> = o.get("t").copied().unwrap_or("0.5,1,1.5,2").split(',').filter_map(|v| v.parse().ok()).collect();
    let (w, h) = o.get("size").and_then(|s| s.split_once('x')).map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap_or((240, 340));
    let cols = (n("cols", 8.0) as i32).min(times.len() as i32).max(1);
    let mut out = Picture::new(w * cols, h * ((times.len() as i32 + cols - 1) / cols), [0, 0, 0, 255]);
    let b = bloom_mill::body::Build::of(q.tall);
    let k = q.tall / 1.65;
    let room = Affine3A::IDENTITY;
    let mut last = 0.0;
    let fps = n("fps", 30.0);
    let mut began = false;
    for (i, t1) in times.iter().enumerate() {
        while last < *t1 {
            let t = last;
            let tilt = Quat::from_rotation_x(n("tilt", 0.0).to_radians()) * Quat::from_rotation_z(n("over", 0.0).to_radians());
            let mv = if o.contains_key("move") { Vec3::new((t * 2.2).sin() * 0.35, 0.0, 0.0) } else { Vec3::ZERO };
            let seat = Affine3A::from_rotation_translation(tilt, Vec3::new(0.0, n("high", 1.25), 0.0) + mv);
            let at = |x: f32, y: f32, z: f32| seat.transform_point3(Vec3::new(x, y, z) * k);
            let mut h = Held { seat, fight: n("fight", 1.0), fold: n("fold", 0.0), neck: q.has & 62 == 0, ..Default::default() };
            if let Some(v) = o.get("sees") { let v: Vec<f32> = v.split(',').filter_map(|v| v.parse().ok()).collect(); h.sees = Some(Vec3::new(v[0], v[1], v[2])); }
            for p in o.get("pins").copied().unwrap_or("").split(',') {
                let (j, p) = match p { "wl" => (J::WristL, at(-0.36, 0.70, -0.05)), "wr" => (J::WristR, at(0.36, 0.70, -0.05)), "al" => (J::AnkleL, at(-0.14, -0.64, 0.05)), "ar" => (J::AnkleR, at(0.14, -0.64, 0.05)), "el" => (J::ElbowL, at(-0.42, 0.50, 0.05)), "er" => (J::ElbowR, at(0.42, 0.50, 0.05)), "kl" => (J::KneeL, at(-0.12, -0.20, -0.33)), "kr" => (J::KneeR, at(0.12, -0.20, -0.33)), "c" => (J::Chest, at(0.0, 0.26, 0.0)), "n" => (J::Neck, at(0.0, 0.43, 0.0)), _ => continue };
                h.pins.push((j, p, 1.0));
            }
            q.a.held_by(Some(Hold::of(&h, &room, &q.a, &q.m)));
            if !began { began = true; if let Some(w) = o.get("tries") { assert!(q.a.tries(w, n("side", 1.0), n("secs", 2.4))); } }
            if let Some(v) = o.get("hurt") { let v: f32 = v.parse().unwrap(); if (t - v).abs() < 0.5 / fps { q.a.hurts(1.0); } }
            let far = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
            let make = q.make;
            q.a.update(1.0 / fps, &Drive { pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: None, mood, signs: Signs { light: 0.3, current: n("current", 0.0), ..Default::default() }, talk: n("talk", 0.0), hurt: [0.0; 6], shock: n("shock", 0.0), seat: 0.0, wind: Vec3::ZERO, hold: [0; 2], arm: None, view: None, reel: None, woe: Default::default(), make: Some(&make), ground: &far });
            for (j, p, _) in &h.pins { let node = q.a.node().unwrap(); let b = q.a.body(&node, &room, &q.m, q.has); let e = (b.pos(*j) - *p).length(); if e > 0.01 && t > 0.2 { println!("{t:.2}: {j:?} is {:.1} cm off", e * 100.0); } }
            last += 1.0 / fps;
        }
        let node = q.a.node().unwrap();
        let doll = skin(&q.mesh, &|i| node * metres(q.a.frames.skin(&q.a.rest, i)), &|_| true, Some(&q.a.face));
        let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };
        let eye = Eye { fov: n("fov", 40.0), ..Eye::round(Vec3::new(0.0, n("high", 1.25) + n("up", 0.1), 0.0), n("yaw", 24.0), n("pitch", 4.0), n("far", 2.6)) };
        let mut room = Room::plain();
        room.floor = false;
        let mut p = picture(w * 2, h * 2, &eye, &room, &Scene { rigs: vec![(&doll, &one, Affine3A::IDENTITY, &[], &[])], loose: vec![], motes: vec![] }).half();
        p.note(4, 4, &format!("{t1:.2}"), 1);
        out.stamp(&p, i as i32 % cols * w, i as i32 / cols * h);
    }
    std::fs::write(file, out.png()).unwrap();
}
