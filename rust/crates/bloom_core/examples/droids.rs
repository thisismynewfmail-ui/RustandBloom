//! Androids on a sheet, without the engine: the real bodies, painted, posed and lit by one lamp.
//! `cargo run --profile quick -p bloom_core --example droids -- out.ppm [class=nandroid] [model=0,3 | first=0 count=20] [grade=5] [view=front,three,side,back]
//!  [wear=maid] [cell=300x420] [cols=5] [zoom=1] [at=body|head|hand|foot] [mood=joy:0.8] [lid=1] [off=1] [seed=1] [mix=arm_r:labor:0,...] [loose=arm_l|head|torso] [atlas=1] [names=1]`
//!
//! `atlas` lays the picture on the body out instead. `loose` shows a part as it lies on a heap.
use bloom_core::anim::{expr::Signs, Animator, Drive, Stance, Style};
use bloom_core::body::build::{build, PersonLook, PersonMesh};
use bloom_core::body::face::{paint, FaceState};
use bloom_core::body::mesh::Surf;
use bloom_core::body::shape::Condition;
use bloom_core::body::skeleton::NB;
use bloom_core::body::wardrobe::{def, Garment, Outfit};
use bloom_core::color::Canvas;
use bloom_core::droid::{book, code, form, founder, Class, Droid, Limb, Lump, Seat};
use bloom_core::mood::Mood;
use bloom_core::rng::Rng;
use glam::{Affine3A, Quat, Vec3};
use std::collections::HashMap;
use std::sync::Arc;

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

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let o: HashMap<&str, &str> = a.iter().skip(2).filter_map(|s| s.split_once('=')).collect();
    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let class = o.get("class").and_then(|c| Class::by_name(c)).unwrap_or(Class::Nandroid);
    let all = book::models(class).len();
    let list: Vec<usize> = match o.get("model") {
        Some(v) => v.split(',').filter_map(|w| w.parse().ok().or_else(|| book::models(class).iter().position(|m| m.id == w))).collect(),
        None => (n("first", 0.0) as usize..all).take(n("count", 99.0) as usize).collect(),
    };
    let views: Vec<&str> = o.get("view").copied().unwrap_or("three").split(',').collect();
    let grades: Vec<u8> = o.get("grade").copied().unwrap_or("5").split(',').filter_map(|g| g.parse().ok()).collect();
    let (cw, ch) = o.get("cell").and_then(|c| c.split_once('x')).map_or((300, 420), |(a, b)| (a.parse().unwrap_or(300), b.parse().unwrap_or(420)));
    let shots: Vec<(usize, u8, &str)> = list.iter().flat_map(|m| grades.iter().flat_map(|g| views.iter().map(|v| (*m, *g, *v)).collect::<Vec<_>>()).collect::<Vec<_>>()).collect();
    let cols = n("cols", (shots.len() as f32).min(5.0)).max(1.0) as i32;
    let rows = (shots.len() as i32 + cols - 1) / cols;
    let mut p = Pic { w: cols * cw, h: rows * ch, px: vec![[0x70, 0x72, 0x64]; (cols * cw * rows * ch) as usize], z: vec![f32::MIN; (cols * cw * rows * ch) as usize] };
    let (mut tris, mut took) = (0, 0.0f32);
    for (i, (mi, grade, v)) in shots.iter().enumerate() {
        let mut r = Rng::new(n("seed", 1.0) as u64 * 977 + *mi as u64);
        let mut d = Droid::new(class, *mi as u8, &mut r);
        let genes = founder(class, &mut r);
        let cast = if n("plain", 0.0) > 0.5 { code::Cast::plain() } else { code::Cast::of(&genes) };
        d.head.grade = *grade;
        for l in d.limbs.iter_mut().flatten().chain(d.torso.iter_mut()) { l.grade = *grade; }
        cast.stamp(&mut d.head);
        for l in d.limbs.iter_mut().flatten().chain(d.torso.iter_mut()) { cast.stamp(l); }
        for w in o.get("mix").copied().unwrap_or("").split(',').filter(|w| !w.is_empty()) {
            let q: Vec<&str> = w.split(':').collect();
            let Some(s) = Seat::by_name(q[0]) .or_else(|| match q[0] { "arm_l" => Some(Seat::ArmL), "arm_r" => Some(Seat::ArmR), "leg_l" => Some(Seat::LegL), "leg_r" => Some(Seat::LegR), "body" => Some(Seat::Torso), _ => None }) else { continue };
            d.take(s);
            if q.len() < 2 || q[1] == "none" { continue; }
            let c = Class::by_name(q[1]).unwrap_or(Class::Basic);
            let m = q.get(2).and_then(|m| m.parse().ok()).unwrap_or(0);
            let lump = if s == Seat::Torso { let mut x = Droid::new(c, m, &mut r); let mut l = x.take(Seat::Torso).expect("a body"); l.limb.grade = *grade; l } else { Limb { grade: *grade, ..Limb::new(c, m, s, r.next_u64() as u32) }.into() };
            if let Err(e) = d.fit(lump, s) { eprintln!("{w}: {}", e.text()); }
        }
        d.on = n("off", 0.0) < 0.5;
        let f = form::Figure::of(&d, cast, 0.9);
        let dress = match d.model().art { book::Art::Nan(a) => a.dress, _ => 0x3A4A6A };
        let look = PersonLook { pheno: d.model().build.person(cast.size), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: o.get("wear").map(|w| dressed(w, dress)).unwrap_or_default(), seed: 7 + *mi as u64, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: Some(Arc::new(f.clone())) };
        let (ox, oy) = ((i as i32 % cols) * cw, (i as i32 / cols) * ch);
        let yaw = match *v { "front" => std::f32::consts::PI, "side" => std::f32::consts::FRAC_PI_2, "back" => 0.0, "left" => -std::f32::consts::FRAC_PI_2, "rear" => 0.65, _ => std::f32::consts::PI - 0.62 };
        let view = Quat::from_rotation_x(n("pitch", 0.10)) * Quat::from_rotation_y(yaw);
        if let Some(w) = o.get("loose") {
            let s = match *w { "arm_l" => Seat::ArmL, "arm_r" => Seat::ArmR, "leg_l" => Seat::LegL, "leg_r" => Seat::LegR, "torso" => Seat::Torso, _ => Seat::Head };
            let l = if s == Seat::Head { Lump::from(d.head) } else if let Some(l) = d.limb(s).copied() { if s == Seat::Torso && n("whole", 0.0) > 0.5 { d.take(s).expect("a body") } else { l.into() } } else { continue };
            let q = form::loose(&l);
            let big = (q.hi - q.lo).max_element().max(0.1);
            let sc = ch.min(cw) as f32 * 0.86 / big * n("zoom", 1.0);
            draw(&mut p, (ox, oy), (cw, ch), &q.body, &q.atlas, None, view, Vec3::ZERO, sc);
            draw(&mut p, (ox, oy), (cw, ch), &q.face, &q.mien, None, view, Vec3::ZERO, sc);
            continue;
        }
        let t = std::time::Instant::now();
        let m: PersonMesh = build(&look);
        took += t.elapsed().as_secs_f32() * 1e3;
        tris += m.body.idx.len() / 3;
        if n("atlas", 0.0) > 0.5 {
            let z = (cw.min(ch) / 256).max(1);
            for y in 0..256 * z { for x in 0..256 * z { let q = m.atlas.get(x / z, y / z); if q[3] > 0 && x < cw && y < ch { p.px[((oy + y) * p.w + ox + x) as usize] = [q[0], q[1], q[2]]; } } }
            continue;
        }
        let mut an = Animator::new(m.shape.clone(), Style::of(false, 0.5, 0.4, 0.6), true, 3 + *mi as u64);
        let mut mood = Mood::default();
        for w in o.get("mood").copied().unwrap_or("").split(',') { if let Some((k, v)) = w.split_once(':') { mood.add(k, v.parse().unwrap_or(0.0)); } }
        let ground = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let run = n("speed", 0.0);
        let mut pos = Vec3::ZERO;
        for _ in 0..(n("secs", 1.6) * 60.0) as i32 {
            pos += Vec3::new(0.0, 0.0, -run) / 60.0;
            an.update(1.0 / 60.0, &Drive { pos, yaw: 0.0, vel: Vec3::new(0.0, 0.0, -run), stance: Stance::Stand, act: bloom_core::anim::Act::from_name(o.get("act").copied().unwrap_or("")), rate: 1.0, tgt: None, gaze: Some(pos + Vec3::new(0.0, m.shape.h / 32.0 * 0.9, -4.0)), mood, signs: Signs { light: 1.0, ..Default::default() }, talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.45, wind: Vec3::ZERO, hold: [0, 0], arm: None, view: None, reel: None, woe: Default::default(), ground: &ground });
        }
        let mut st: FaceState = an.face;
        if o.contains_key("lid") { st.lid = [n("lid", 1.0); 2]; }
        if o.contains_key("smile") { st.smile = n("smile", 0.0); }
        if o.contains_key("open") { st.open = n("open", 0.0); }
        if o.contains_key("tears") { st.tears = n("tears", 0.0); }
        let mats: Vec<Affine3A> = (0..NB).map(|b| an.frames.skin(&m.rest, b)).collect();
        let tall = m.shape.h / 32.0;
        let hy = an.frames.pos(bloom_core::body::skeleton::B::Head) / 32.0;
        let (mid, sc) = match o.get("at").copied().unwrap_or("body") {
            "head" => (Vec3::new(0.0, hy.y + m.shape.head_h / 64.0 * 1.15, 0.0), ch as f32 / (m.shape.head_h / 32.0 * 2.15)),
            "hand" => (an.frames.pos(bloom_core::body::skeleton::B::HandR) / 32.0, ch as f32 / 0.42),
            "foot" => (an.frames.pos(bloom_core::body::skeleton::B::FootR) / 32.0, ch as f32 / 0.62),
            "chest" => (an.frames.pos(bloom_core::body::skeleton::B::Chest) / 32.0, ch as f32 / 0.95),
            _ => (Vec3::new(0.0, tall * 0.53, 0.0), ch as f32 * 0.86 / n("tall", tall)),
        };
        let sc = sc * n("zoom", 1.0);
        draw(&mut p, (ox, oy), (cw, ch), &m.body, &m.atlas, Some(&mats), view, mid, sc);
        draw(&mut p, (ox, oy), (cw, ch), &m.face, &paint(&m.look, &st), Some(&mats), view, mid, sc);
    }
    let mut out = format!("P6 {} {} 255\n", p.w, p.h).into_bytes();
    out.extend(p.px.iter().flatten());
    std::fs::write(&a[1], out).expect("somewhere to write");
    println!("{} pictures, {} triangles each, {:.1} ms each to build", shots.len(), tris / shots.len().max(1), took / shots.len().max(1) as f32);
    for (i, (m, g, v)) in shots.iter().enumerate() {
        println!("{},{}: {} grade {g} {v}", i as i32 % cols, i as i32 / cols, book::models(class)[*m].id);
    }
}
