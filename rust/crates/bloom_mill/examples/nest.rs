//! For looking at what comes out of a nest without starting anything.
//!
//!   nest cuckoos out.png [who=warder,wright|all] [seed=1,2] [yaw=20,-90,180] [pitch=6] [size=420x620] [cols=6] [zoom=1] [at=body|head] [open=0..1] [lid=0..1] [light=nest|plain]
//!   nest faces out.png [who=all] [scale=4]             the nine faces, shut, open, looking aside, hurt
//!   nest stuffs out.png [scale]                         what it is all made of
//!   nest count                                          how many triangles, and how large the painting, of each
use bloom_mill::draw::*;
use bloom_mill::nest::cuckoo::{body, Caste, Patch};
use bloom_mill::nest::mien::{self, Mien, FACE};
use bloom_mill::nest::stuff;
use bloom_mill::paint::{Facing, Tile};
use bloom_mill::rig::{Rig, Vert};
use glam::{Affine3A, Vec2, Vec3};
use std::collections::HashMap;

/// The face that moves, as something that can be drawn beside the rest.
fn face(p: &Patch, px: Vec<[u8; 4]>) -> Rig {
    let mut r = Rig::bare(FACE, FACE);
    r.px = px;
    const N: usize = 8;
    for j in 0..=N { for i in 0..=N {
        let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
        let (at, n) = p.spot(u, v);
        r.verts.push(Vert { p: at, n, uv: Vec2::new(u.clamp(0.01, 0.99), v.clamp(0.01, 0.99)), bone: 0, polish: 0.2, tint: [255; 3], mark: 0 });
        if i < N && j < N { let k = (j * (N + 1) + i) as u32; let w = N as u32 + 1; r.open.extend([k, k + w, k + w + 1, k, k + w + 1, k + 1]); }
    } }
    r
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let o: HashMap<&str, &str> = a.iter().filter_map(|s| s.split_once('=')).collect();
    let f = |k: &str, d: f32| o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let who: Vec<Caste> = match o.get("who").copied().unwrap_or("all") { "all" => Caste::ALL.to_vec(), s => s.split(',').filter_map(|n| Caste::ALL.into_iter().find(|c| c.name() == n)).collect() };
    let list = |k: &str, d: &str| -> Vec<f32> { o.get(k).copied().unwrap_or(d).split(',').filter_map(|v| v.parse().ok()).collect() };
    match a.first().map(|s| s.as_str()) {
        Some("cuckoos") => {
            let (w, h) = o.get("size").and_then(|s| s.split_once('x')).map_or((420, 620), |(a, b)| (a.parse().unwrap(), b.parse().unwrap()));
            let (seeds, yaws) = (list("seed", "1"), list("yaw", "24,-90,180"));
            let m = Mien { open: f("open", 0.0), lid: [f("lid", 1.0); 2], gaze: [[f("gx", 0.0), f("gy", 0.0)]; 2], ..Default::default() };
            let mut pics = vec![];
            for c in &who { for s in &seeds {
                let j = c.build().joints();
                let b = body(*c, *s as u32, &j);
                let rig = match &b.face { Some(p) => b.rig.beside(&face(p, mien::paint(*c, *s as u32, &m))), None => b.rig };
                let frame = rig.solve(&rig.still(), &[]);
                let n = rig.bones.len();
                let mut room = if o.get("light") == Some(&"plain") { Room::plain() } else { Room { dim: [0.16, 0.17, 0.19], lights: vec![(Vec3::new(-1.8, 2.9, -2.6), [1.0, 0.94, 0.84], 9.0), (Vec3::new(2.4, 1.6, 1.4), [0.36, 0.70, 0.30], 7.0), (Vec3::new(-1.6, 0.6, 2.2), [0.60, 0.22, 0.70], 6.0)], haze: ([0.02, 0.03, 0.025], 0.02), floor: true, wall: None, hall: None } };
                room.floor = true;
                for y in &yaws {
                    let head = o.get("at") == Some(&"head");
                    let to = if head { Vec3::new(0.0, (j.chin + j.crown) * 0.5, 0.0) } else { Vec3::new(0.0, j.crown * 0.52, 0.0) };
                    let mut eye = Eye::round(to, *y, f("pitch", 5.0), if head { 1.55 } else { j.crown * 1.62 + 0.55 } / f("zoom", 1.0));
                    eye.fov = 38.0;
                    let mut p = picture(w, h, &eye, &room, &Scene { rigs: vec![(&rig, &frame, Affine3A::IDENTITY, &vec![0.0; n], &vec![1.0; n])], loose: vec![], motes: vec![] });
                    p.note(6, 6, &format!("{} {}", c.name(), s), 2);
                    pics.push(p);
                }
            } }
            let cols = f("cols", 6.0) as i32;
            let mut out = Picture::new(cols.min(pics.len() as i32) * w, (pics.len() as i32 + cols - 1) / cols * h, [18, 17, 19, 255]);
            for (i, p) in pics.iter().enumerate() { out.stamp(p, i as i32 % cols * w, i as i32 / cols * h); }
            std::fs::write(&a[1], out.png()).unwrap();
        }
        Some("faces") => {
            let k = f("scale", 4.0) as i32;
            let all = [Mien::default(), Mien { open: 0.8, ..Default::default() }, Mien { gaze: [[0.9, -0.5]; 2], ..Default::default() }, Mien { lid: [0.35; 2], squint: [0.6; 2], furrow: 0.8, ..Default::default() }, Mien { lid: [0.0; 2], life: 0.0, ..Default::default() }];
            let s = FACE * k + 6;
            let mut out = Picture::new(who.len() as i32 * s, all.len() as i32 * s, [70, 62, 58, 255]);
            for (i, c) in who.iter().enumerate() { for (j, m) in all.iter().enumerate() {
                let px = mien::paint(*c, 1, m);
                for y in 0..FACE * k { for x in 0..FACE * k { let q = px[(y / k * FACE + x / k) as usize]; if q[3] > 0 { let n = ((j as i32 * s + y) * out.w + i as i32 * s + x) as usize; out.px[n] = [q[0], q[1], q[2], 255]; } } }
            } }
            std::fs::write(&a[1], out.png()).unwrap();
        }
        Some("rigs") => {
            use bloom_mill::nest::carriers as C;
            let (w, h) = o.get("size").and_then(|s| s.split_once('x')).map_or((520, 620), |(a, b)| (a.parse().unwrap(), b.parse().unwrap()));
            let t = f("t", 0.5);
            let mut pics = vec![];
            for name in o.get("of").copied().unwrap_or("rack").split(',') {
                let (rig, pose): (Rig, Box<dyn Fn(&Rig, &mut bloom_mill::rig::Pose)>) = match name {
                    "rack" => (C::rack(), Box::new(move |r, p| C::pose_rack(r, p, t > 0.1, t > 0.1, t))),
                    "bearer" => (C::bearer(), Box::new(move |r, p| C::pose_bearer(r, p, t, if t > 0.0 { 1.4 } else { 0.0 }, f("shut", 1.0), [0.4, 0.1], 0.3))),
                    "crane" => (C::crane(-6.0, 6.0, 6.0), Box::new(move |r, p| C::pose_crane(r, p, 6.0, Vec3::new(0.0, 1.0 + 3.0 * t, 1.0), t, true))),
                    "rail" => { let v: Vec<Vec3> = (0..64).map(|i| { let a = i as f32 / 64.0 * std::f32::consts::TAU; Vec3::new(a.cos() * 3.0, 3.0, a.sin() * 2.0) }).collect(); (C::rail(&v, &|_| 1.4), Box::new(|_, _| {})) }
                    n if n.starts_with("shell.") => {
                        let Some(q) = bloom_mill::nest::forms::Form::ALL.into_iter().find(|w| w.name() == &n[6..]) else { eprintln!("there is no {n}"); continue };
                        (bloom_mill::nest::shells::shell(q), Box::new(move |r, p| bloom_mill::nest::shells::pose(q, r, p, f("shut", 1.0), true, 0.5, f("now", 3.0), 7)))
                    }
                    "craft" => (bloom_mill::nest::craft::craft(), Box::new(move |r, p| bloom_mill::nest::craft::pose_craft(r, p, f("now", 3.0), f("open", 0.0), t, Vec3::new(0.0, 0.0, f("lean", 0.0)), 1.0))),
                    "armful" => (C::armful(), Box::new(move |r, p| C::pose_armful(r, p, f("sort", 0.0) as usize, 0.0))),
                    "load" => (C::load(), Box::new(move |r, p| C::pose_load(r, p, f("sort", 0.0) as usize, 0.0))),
                    "stem" => (bloom_mill::nest::places::stem(15.0), Box::new(move |r, p| bloom_mill::nest::places::pose_stem(r, p, f("now", 3.0), 0.5, None))),
                    "idol" => (bloom_mill::nest::places::idol(), Box::new(move |r, p| bloom_mill::nest::places::pose_idol(r, p, t, 1.0))),
                    "belt" => (bloom_mill::nest::places::belt(6.0), Box::new(move |r, p| bloom_mill::nest::places::pose_belt(r, p, 6.0, t))),
                    "bin" => (bloom_mill::nest::places::bin(3, 2), Box::new(|_, _| {})),
                    n if n.starts_with("place.") => {
                        let Some(q) = bloom_mill::nest::forms::Form::ALL.into_iter().find(|w| w.name() == &n[6..]) else { eprintln!("there is no {n}"); continue };
                        (bloom_mill::nest::places::place(q), Box::new(move |r, p| bloom_mill::nest::places::pose(q, r, p, true, true, 1.0, f("now", 3.0), 0, 6.0)))
                    }
                    n if n.starts_with("bench.") => {
                        let Some(w) = bloom_mill::nest::forms::Works::ALL.into_iter().find(|w| w.name() == &n[6..]) else { eprintln!("there is no {n}"); continue };
                        (bloom_mill::nest::benches::bench(w), Box::new(move |r, p| bloom_mill::nest::benches::pose(w, r, p, t, t > 0.0, true, true, false, f("now", 3.0))))
                    }
                    n => { eprintln!("nothing is called {n}"); continue }
                };
                let mut p = rig.still();
                pose(&rig, &mut p);
                let frame = rig.solve(&p, &[]);
                let n = rig.bones.len();
                let (lo, hi) = rig.bounds();
                let mid = (lo + hi) * 0.5;
                let far = (hi - lo).length();
                let mut room = Room { dim: [0.20, 0.21, 0.22], lights: vec![(mid + Vec3::new(-0.9, 1.1, -1.3) * far * 0.6, [1.0, 0.95, 0.86], far * 3.0), (mid + Vec3::new(1.2, 0.5, 0.5) * far * 0.6, [0.42, 0.76, 0.34], far * 2.2), (mid + Vec3::new(-0.8, -0.2, 1.1) * far * 0.6, [0.60, 0.24, 0.72], far * 2.0)], haze: ([0.02, 0.03, 0.025], 0.01), floor: true, wall: None, hall: None };
                if o.get("light") == Some(&"plain") { room = Room::plain(); }
                for y in list("yaw", "28,-90,200") {
                    let mut eye = Eye::round(mid + Vec3::new(0.0, f("up", 0.0), 0.0), y, f("pitch", 12.0), far * 1.12 / f("zoom", 1.0));
                    eye.fov = 45.0;
                    let mut q = picture(w, h, &eye, &room, &Scene { rigs: vec![(&rig, &frame, Affine3A::IDENTITY, &p.heat, &vec![1.0; n])], loose: vec![], motes: vec![] });
                    q.note(6, 6, &format!("{name} {} sides, {n} parts, {}x{}", rig.triangles(), rig.w, rig.h), 1);
                    pics.push(q);
                }
            }
            let cols = f("cols", 3.0) as i32;
            let mut out = Picture::new(cols.min(pics.len() as i32) * w, (pics.len() as i32 + cols - 1) / cols * h, [18, 17, 19, 255]);
            for (i, p) in pics.iter().enumerate() { out.stamp(p, i as i32 % cols * w, i as i32 / cols * h); }
            std::fs::write(&a[1], out.png()).unwrap();
        }
        Some("stuffs") => {
            let k = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(3);
            let (cw, ch, cols) = (54 * k + 6, 62 * k + 6, 8);
            let n = stuff::ALL.len() as i32;
            let mut out = Picture::new(cols * cw, (n + cols - 1) / cols * ch, [26, 24, 26, 255]);
            for (i, (name, m)) in stuff::ALL.iter().enumerate() {
                let (x, y) = (i as i32 % cols * cw + 3, i as i32 / cols * ch + 3);
                let t = Tile::of(*m, 50, 50, Facing::Side, 11 + i as u64);
                for v in 0..50 * k { for u in 0..50 * k { let p = t.get(u / k, v / k); if p[3] > 0 { let i = ((y + v) * out.w + x + u) as usize; out.px[i] = [p[0], p[1], p[2], 255]; } } }
                out.note(x + 2, y + 52 * k, name, 2);
            }
            std::fs::write(&a[1], out.png()).unwrap();
        }
        Some("count") => for c in Caste::ALL { let b = body(c, 1, &c.build().joints()); println!("{:8} {:6} triangles, {:3} parts, painted on {}x{}", c.name(), b.rig.triangles(), b.rig.bones.len(), b.rig.w, b.rig.h); },
        _ => eprintln!("nest cuckoos|faces|stuffs|count: see the head of examples/nest.rs"),
    }
}
