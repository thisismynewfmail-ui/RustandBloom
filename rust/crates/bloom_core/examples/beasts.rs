//! Animals on a sheet, without the engine: the real bodies, hides and gaits, lit by one lamp.
//! `cargo run --profile quick -p bloom_core --example beasts -- out.ppm [names=deer,wolf | first=19 count=20] [doing=stand] [speed=0] [cell=240] [cols=6]
//!  [yaw=0.6] [pitch=0.2] [age=1] [male=1|0|both] [winter=1] [eaten=0..4] [secs=2] [strip=6] [air=1] [zoom=1] [seed=1] [hide=1] [step=0]`
//!
//! `strip` shows so many moments of one stride instead of so many kinds. `hide` lays the hide itself out.
use bloom_core::anim::beast::Walker;
use bloom_core::genome::{Coat, Genome, Population, BEAST};
use bloom_core::life::beast::*;
use bloom_core::rng::Rng;
use bloom_core::world::fauna::{self, Body, Look, Skin};
use glam::{Quat, Vec3};
use std::collections::HashMap;
use std::sync::Arc;

struct Pic {
    w: i32,
    h: i32,
    px: Vec<[u8; 3]>,
    z: Vec<f32>,
}

fn doing(n: &str) -> Doing {
    match n {
        "graze" => Doing::Graze, "browse" => Doing::Browse, "drink" => Doing::Drink, "eat" => Doing::Eat, "alert" => Doing::Alert, "stalk" => Doing::Stalk, "lie" => Doing::Lie, "sleep" => Doing::Sleep, "scratch" => Doing::Scratch, "shake" => Doing::Shake,
        "groom" => Doing::Groom, "howl" => Doing::Howl, "rut" => Doing::Rut, "dig" => Doing::Dig, "perch" => Doing::Perch, "soar" => Doing::Soar, "swim" => Doing::Swim, "dead" => Doing::Dead, _ => Doing::Stand,
    }
}

/// One body into a square of the picture: `at` its corner, `c` how wide it is.
#[allow(clippy::too_many_arguments)]
fn draw(p: &mut Pic, at: (i32, i32), c: i32, b: &Body, s: &Skin, m: &[glam::Affine3A], view: Quat, mid: Vec3, scale: f32) {
    let lamp = Vec3::new(-0.45, 0.80, 0.55).normalize();
    let half = c as f32 * 0.5;
    let to = |v: Vec3| { let q = view * (v - mid); Vec3::new(half + q.x * scale, half - q.y * scale, q.z) };
    for f in &b.cut.faces {
        let q = f.v.map(|v| {
            let (a, b) = (m[v.b[0] as usize].transform_point3(v.p), m[v.b[1] as usize].transform_point3(v.p));
            a.lerp(b, v.t)
        });
        let n = (q[2] - q[0]).cross(q[3] - q[1]).normalize_or(Vec3::Y);
        let n = if (view * n).z < 0.0 { -n } else { n };
        // as the shader has it: tops bright, sides a step darker, and the lamp over that
        let a = n * n;
        let face = a.x * 0.80 + a.z * 0.92 + a.y * if n.y > 0.0 { 1.08 } else { 0.62 };
        let l = 0.52 * face + 0.62 * (n.dot(lamp) + 0.15).max(0.0) / 1.15;
        let t = q.map(to);
        for tri in [[0, 1, 2], [0, 2, 3]] {
            let (a, b2, d) = (t[tri[0]], t[tri[1]], t[tri[2]]);
            let area = (b2.x - a.x) * (d.y - a.y) - (b2.y - a.y) * (d.x - a.x);
            if area.abs() < 1e-6 {
                continue;
            }
            let (x0, x1) = (a.x.min(b2.x).min(d.x).floor().max(0.0) as i32, (a.x.max(b2.x).max(d.x).ceil() as i32).min(c - 1));
            let (y0, y1) = (a.y.min(b2.y).min(d.y).floor().max(0.0) as i32, (a.y.max(b2.y).max(d.y).ceil() as i32).min(c - 1));
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let w1 = ((px - a.x) * (d.y - a.y) - (py - a.y) * (d.x - a.x)) / area;
                    let w2 = ((b2.x - a.x) * (py - a.y) - (b2.y - a.y) * (px - a.x)) / area;
                    let w0 = 1.0 - w1 - w2;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let z = a.z * w0 + b2.z * w1 + d.z * w2;
                    let i = ((at.1 + y) * p.w + at.0 + x) as usize;
                    if z <= p.z[i] {
                        continue;
                    }
                    let uv = f.v[tri[0]].uv * w0 + f.v[tri[1]].uv * w1 + f.v[tri[2]].uv * w2;
                    let (u, v) = ((uv.x as i32).clamp(0, s.w - 1), (uv.y as i32).clamp(0, s.h - 1));
                    let j = ((v * s.w + u) * 4) as usize;
                    if s.px[j + 3] < 128 {
                        continue;
                    }
                    p.z[i] = z;
                    p.px[i] = [0, 1, 2].map(|k| (s.px[j + k] as f32 * l * 1.06).min(255.0) as u8);
                }
            }
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let o: HashMap<&str, &str> = a.iter().skip(2).filter_map(|s| s.split_once('=')).collect();
    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let list: Vec<u8> = match o.get("names") {
        Some(v) => v.split(',').filter_map(|w| KINDS.iter().position(|k| k.name.replace(' ', "_") == w)).map(|i| i as u8).collect(),
        None => (n("first", 0.0) as u8..KINDS.len() as u8).filter(|k| !KINDS[*k as usize].machine).take(n("count", 200.0) as usize).collect(),
    };
    let (c, strip) = (n("cell", 240.0) as i32, n("strip", 0.0) as usize);
    let both = o.get("male") == Some(&"both");
    let shots: Vec<(u8, f32, bool)> = if strip > 0 { list.iter().flat_map(|k| (0..strip).map(move |i| (*k, i as f32 / strip as f32, true))).collect() } else if both { list.iter().flat_map(|k| [(*k, 0.0, true), (*k, 0.0, false)]).collect() } else { list.iter().map(|k| (*k, 0.0, n("male", 1.0) > 0.5)).collect() };
    let cols = n("cols", if strip > 0 { strip as f32 } else { 6.0 }) as i32;
    let rows = (shots.len() as i32 + cols - 1) / cols;
    let mut p = Pic { w: cols * c, h: rows * c, px: vec![[104, 112, 104]; (cols * c * rows * c) as usize], z: vec![f32::MIN; (cols * c * rows * c) as usize] };
    let view = Quat::from_rotation_x(n("pitch", 0.22)) * Quat::from_rotation_y(n("yaw", 0.62));
    let mut names = String::new();
    for (i, (k, when, male)) in shots.into_iter().enumerate() {
        let q = kind(k);
        let mut r = Rng::new(n("seed", 1.0) as u64 * 77 + k as u64);
        let genes = Genome::founder(&BEAST, &Population::default(), male, &mut r);
        let coat = Arc::new(Coat::of(&genes));
        let b = fauna::body(k).expect("a body");
        let age = n("age", 1.0);
        let hide = Look { male, age: if age < 0.95 { 0 } else if n("old", 0.0) > 0.5 { 2 } else { 1 }, winter: n("winter", 0.0) > 0.5, seed: r.next_u64() as u32, eaten: n("eaten", 0.0) as u8 };
        let t = std::time::Instant::now();
        let s = fauna::skin(k, &coat, &hide).expect("a hide");
        let took = t.elapsed().as_secs_f32() * 1e3;
        let (ox, oy) = ((i as i32 % cols) * c, (i as i32 / cols) * c);
        if n("hide", 0.0) > 0.5 {
            let z = (c / s.w.max(s.h)).max(1);
            for y in 0..(s.h * z).min(c) {
                for x in 0..(s.w * z).min(c) {
                    let j = ((y / z * s.w + x / z) * 4) as usize;
                    if s.px[j + 3] > 0 { p.px[((oy + y) * p.w + ox + x) as usize] = [s.px[j], s.px[j + 1], s.px[j + 2]]; }
                }
            }
            names += &format!("{ox}\t{}\t{} {}x{}\n", oy + c - 16, q.name, s.w, s.h);
            continue;
        }
        let speed = match o.get("speed") { Some(&"walk") => q.walk, Some(&"run") => q.run, Some(&"trot") => (q.walk * q.run).sqrt(), _ => n("speed", 0.0) };
        let air = n("air", 0.0) > 0.5 && q.fly > 0.0;
        let grown = q.size;
        let wet = matches!(b.form, fauna::Form::Fish(_) | fauna::Form::Jelly(_)) || k == MINNOW || k == MACKEREL || n("wet", 0.0) > 0.5;
        let vel = Vec3::NEG_Z * speed + Vec3::Y * n("climb", 0.0);
        let mut w = Walker::default();
        let mut pos = Vec3::ZERO;
        let mut sh = Shape { id: BEAST0 + 7 + i as u32 * (strip == 0) as u32, kind: k, pos, yaw: 0.0, vel, look: Vec3::ZERO, size: nature(k).size(&genes, coat.size, age), coat: coat.clone(), hide, urge: Urge::Graze, doing: doing(o.get("doing").copied().unwrap_or("stand")), strike: n("strike", 0.0), stun: 0.0, hp: 1.0, grab: 0, age, alarm: n("alarm", 0.0), limp: n("limp", 0.0) as u8, water: wet as u8 as f32, air, perch: false, voice: n("voice", 0.0), horn: nature(k).horn(&genes, age), full: n("full", 0.6) };
        // let it get going, and stop at the moment asked for
        let secs = n("secs", 2.0) + when * n("over", 0.8);
        let dt = 1.0 / 60.0;
        let step = n("step", 0.0);
        let level = |q: Vec3| if step > 0.0 { ((-q.z / 1.0).floor() * step).max(-40.0) } else { 0.0 };
        for f in 0..(secs / dt) as i32 {
            pos += vel * dt;
            if step > 0.0 { pos.y = level(pos); }
            sh.pos = pos;
            let look = pos + Vec3::new(n("lookx", 0.0), grown[1] * 0.8 + n("looky", 0.0), -4.0);
            w.step(b, &sh, pos, 0.0, look, dt, f as f32 * dt + 3.0, &mut |q| level(q));
        }
        // fill the square with it
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for f in &b.cut.faces {
            for v in &f.v {
                let q = view * w.m[v.b[0] as usize].transform_point3(v.p);
                (lo, hi) = (lo.min(q), hi.max(q));
            }
        }
        let mid = view.inverse() * ((lo + hi) * 0.5);
        let scale = c as f32 * 0.92 / (hi.x - lo.x).max(hi.y - lo.y).max(0.05) * n("zoom", 1.0);
        // the ground, so that one sees whether it stands on it
        if !wet && !air {
            for y in 0..c {
                for x in 0..c {
                    let d = view.inverse() * Vec3::new((x as f32 - c as f32 * 0.5) / scale, -(y as f32 - c as f32 * 0.5) / scale, 0.0) + mid;
                    let ray = view.inverse() * Vec3::NEG_Z;
                    if ray.y.abs() > 1e-4 {
                        let t = -d.y / ray.y;
                        let g = d + ray * t + pos * (step == 0.0) as u8 as f32;
                        let i = ((oy + y) * p.w + ox + x) as usize;
                        let chk = ((g.x * 4.0).floor() as i32 + (g.z * 4.0).floor() as i32).rem_euclid(2) == 0;
                        p.px[i] = if chk { [96, 116, 78] } else { [90, 109, 73] };
                        p.z[i] = (view * (d + ray * t - mid)).z - 0.002;
                    }
                }
            }
        }
        draw(&mut p, (ox, oy), c, b, &s, &w.m, view, mid, scale);
        names += &format!("{}\t{}\t{}{} {:.2}m\n", ox + 4, oy + c - 14, q.name, if both { if male { " m" } else { " f" } } else { "" }, (hi.y - lo.y));
        if n("tell", 0.0) > 0.5 {
            println!("{:16} {} faces, {} bones, hide {}x{} in {took:.1} ms", q.name, b.cut.faces.len(), b.cut.bones.len(), s.w, s.h);
        }
    }
    let mut out = format!("P6\n{} {}\n255\n", p.w, p.h).into_bytes();
    out.extend(p.px.iter().flatten());
    std::fs::write(&a[1], out).expect("written");
    std::fs::write(format!("{}.txt", a[1]), names).expect("written");
}
