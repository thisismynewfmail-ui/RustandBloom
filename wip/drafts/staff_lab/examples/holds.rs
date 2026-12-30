//! Somebody who has one of them in their hand, or on them: `holds <out.ppm> <w> <h> <cells ...>`
//! a cell: kind:class/model[:key=value,...]   keys: yaw pitch set shape male seed near (1: only the hand) walk who (class/model of an android who has it)
use bloom_core::anim::*;
use bloom_core::body::build::{build, PersonLook};
use bloom_core::body::face::{paint, FaceState};
use bloom_core::body::mesh::Surf;
use bloom_core::body::shape::Condition;
use bloom_core::body::skeleton::{B, NB};
use bloom_core::body::wardrobe::{def, Garment};
use bloom_core::color::{Canvas, Rgb};
use bloom_core::droid::code::Cast;
use bloom_core::droid::wrought::*;
use bloom_core::droid::{book, Class, Limb, Seat};
use bloom_core::genome::{Genome, Pheno, Population, HUMAN};
use bloom_core::rng::Rng;
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};

struct Easel { w: i32, px: Vec<[f32; 3]>, z: Vec<f32> }
impl Easel {
    fn new(w: i32, h: i32) -> Easel {
        let mut px = vec![[0.0; 3]; (w * h) as usize];
        for y in 0..h { for x in 0..w { let k = 0.30 + 0.12 * (1.0 - y as f32 / h as f32); px[(y * w + x) as usize] = [k * 200.0, k * 206.0, k * 214.0]; } }
        Easel { w, px, z: vec![f32::MAX; (w * h) as usize] }
    }
}

fn thing(kind: &'static str, c: Class, m: u8, seed: u32) -> Drawn {
    let limb = |s: Seat, k: u32| Limb::new(c, m, s, seed * 131 + k);
    let head = limb(Seat::Head, 9);
    let (hair, eyes) = hair_and_eyes(&head, &Cast::plain());
    let hex = |c: Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
    let pose = match kind { "lantern" => [[0, 20, 35, 20]; 2], "helve" => [[0, 0, 88, 60]; 2], "latchkey" => [[0, 0, 70, 40]; 2], "whip" | "pistol" | "long" => [[0; 4]; 2], "stitch" => [[0, -35, 48, 46]; 2], "stick" => [[0, -62, 30, 25]; 2], "brolly" => [[0, 90, 30, 25]; 2], "sidearm" => [[0, 78, 84, 58]; 2], "longeye" => [[0, 0, 12, 30]; 2],
        "roadster" => [[4, 12, 80, 55]; 2], "doorward" => [[0, 0, 40, 40]; 2], "nightwatch" => [[35, 0, 84, 60]; 2], "wireless" => [[30, 25, 50, 45]; 2], "journeyman" => [[80, 0, 60, 50]; 2], "burden" => [[0, 0, 60, 40]; 2], _ => [[0; 4]; 2] };
    let one = matches!(kind, "helve" | "latchkey" | "stitch" | "stick" | "brolly" | "sidearm" | "longeye" | "doorward" | "nightwatch" | "wireless");
    let parts = if one { vec![limb(Seat::ArmR, 1)] } else { vec![limb(Seat::ArmL, 1), limb(Seat::ArmR, 2), limb(Seat::Torso, 3), limb(Seat::LegL, 4), limb(Seat::LegR, 5)] };
    Drawn { kind, parts, head: Some(head), pose, hair: hex(hair), iris: hex(eyes), no: 100 + seed, plate: book::model(c, m).name.split(' ').last().unwrap_or("").to_string(), ..Drawn::default() }
}


/// Several surfaces in one square, about one point.
fn draw(e: &mut Easel, cell: (i32, i32, i32, i32), v: &[(Surf, &Canvas)], yaw: f32, pitch: f32, mid: Vec3, high: f32) {
    let look = Mat3::from_rotation_x(pitch.to_radians()) * Mat3::from_rotation_y((180.0 + yaw).to_radians());
    let far = high * 4.0;
    let put = |p: Vec3| { let v = look * (p - mid); let k = far / (far - v.z); Vec3::new(v.x * k, v.y * k, v.z) };
    let (cx, cy, cw, ch) = cell;
    let k = ch as f32 / high;
    let sun = Vec3::new(-0.45, 0.75, 0.55).normalize();
    for (s, atlas) in v {
        let pos: Vec<Vec3> = s.pos.iter().map(|p| put((*p).into())).collect();
        for t in s.idx.chunks_exact(3) {
            let p = [0, 1, 2].map(|i| pos[t[i] as usize]).map(|v| Vec3::new(cx as f32 + cw as f32 * 0.5 + v.x * k, cy as f32 + ch as f32 * 0.5 - v.y * k, -v.z));
            let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
            if area.abs() < 1e-6 { continue }
            let n = look * Vec3::from(s.nrm[t[0] as usize]);
            let light = 0.52 + 0.50 * n.dot(sun).max(0.0) + 0.10 * n.y;
            let uv = [0, 1, 2].map(|i| Vec2::from(s.uv[t[i] as usize]));
            let tint = s.col.get(t[0] as usize).map_or([1.0; 3], |c| [0, 1, 2].map(|k| c[k] as f32 / 255.0));
            let (a, b) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
            for y in (a.y.floor() as i32).max(cy)..=(b.y.ceil() as i32).min(cy + ch - 1) {
                for x in (a.x.floor() as i32).max(cx)..=(b.x.ceil() as i32).min(cx + cw - 1) {
                    let c = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let f = |a: Vec3, b: Vec3| ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)) / area;
                    let w = [f(p[1], p[2]), f(p[2], p[0]), f(p[0], p[1])];
                    if w.iter().any(|v| *v < -1e-4) { continue }
                    let z = p[0].z * w[0] + p[1].z * w[1] + p[2].z * w[2];
                    let i = (y * e.w + x) as usize;
                    if z >= e.z[i] { continue }
                    let u = uv[0] * w[0] + uv[1] * w[1] + uv[2] * w[2];
                    let c = atlas.get(((u.x * atlas.w as f32) as i32).clamp(0, atlas.w - 1), ((u.y * atlas.h as f32) as i32).clamp(0, atlas.h - 1));
                    if c[3] < 128 { continue }
                    let g = match c[3] { 230..=251 => 1.5, 204..=229 => light.max(1.0), _ => light };
                    e.z[i] = z;
                    e.px[i] = [0, 1, 2].map(|k| (c[k] as f32 * g * tint[k]).min(255.0));
                }
            }
        }
    }
}
/// Out of one's own eyes, as wide as the game is with a field of 75 degrees, through the longer lens of the arms.
fn seen(e: &mut Easel, cell: (i32, i32, i32, i32), v: &[(Surf, &Canvas)], eye: Vec3) {
    let (cx, cy, cw, ch) = cell;
    let k = ch as f32 * 0.5 / (37.5f32.to_radians().tan()) * 1.45;
    let sun = Vec3::new(-0.45, 0.75, 0.55).normalize();
    for (s, atlas) in v {
        for t in s.idx.chunks_exact(3) {
            let q = [0, 1, 2].map(|i| Vec3::from(s.pos[t[i] as usize]) - eye);
            if q.iter().any(|q| q.z > -0.05) { continue }
            let p = q.map(|q| Vec3::new(cx as f32 + cw as f32 * 0.5 + q.x / -q.z * k, cy as f32 + ch as f32 * 0.5 - q.y / -q.z * k, -q.z));
            let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
            if area.abs() < 1e-6 { continue }
            let n = Vec3::from(s.nrm[t[0] as usize]);
            let light = 0.52 + 0.50 * n.dot(sun).max(0.0) + 0.10 * n.y;
            let uv = [0, 1, 2].map(|i| Vec2::from(s.uv[t[i] as usize]));
            let tint = s.col.get(t[0] as usize).map_or([1.0; 3], |c| [0, 1, 2].map(|k| c[k] as f32 / 255.0));
            let (a, b) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
            for y in (a.y.floor() as i32).max(cy)..=(b.y.ceil() as i32).min(cy + ch - 1) {
                for x in (a.x.floor() as i32).max(cx)..=(b.x.ceil() as i32).min(cx + cw - 1) {
                    let c = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let f = |a: Vec3, b: Vec3| ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)) / area;
                    let w = [f(p[1], p[2]), f(p[2], p[0]), f(p[0], p[1])];
                    if w.iter().any(|v| *v < -1e-4) { continue }
                    // (what is halfway between two corners on the screen is not halfway in the world)
                    let g = w[0] / p[0].z + w[1] / p[1].z + w[2] / p[2].z;
                    let z = 1.0 / g;
                    let i = (y * e.w + x) as usize;
                    if z >= e.z[i] { continue }
                    let u = (uv[0] * (w[0] / p[0].z) + uv[1] * (w[1] / p[1].z) + uv[2] * (w[2] / p[2].z)) * z;
                    let c = atlas.get(((u.x * atlas.w as f32) as i32).clamp(0, atlas.w - 1), ((u.y * atlas.h as f32) as i32).clamp(0, atlas.h - 1));
                    if c[3] < 128 { continue }
                    let g = match c[3] { 230..=251 => 1.5, 204..=229 => light.max(1.0), _ => light };
                    e.z[i] = z;
                    e.px[i] = [0, 1, 2].map(|k| (c[k] as f32 * g * tint[k]).min(255.0));
                }
            }
        }
    }
}
/// The mesh of somebody, bent as they stand.
fn bent(s: &Surf, a: &Animator) -> Surf {
    let m: Vec<Affine3A> = (0..NB).map(|i| a.frames.skin(&a.rest, i)).collect();
    let mut s = s.clone();
    for i in 0..s.pos.len() {
        let (p, n) = (Vec3::from(s.pos[i]) * 32.0, Vec3::from(s.nrm[i]));
        let (mut q, mut o) = (Vec3::ZERO, Vec3::ZERO);
        for k in 0..4 { let w = s.wgt[i][k]; if w > 0.0 { let m = &m[s.bone[i][k] as usize]; q += m.transform_point3(p) * w; o += m.transform_vector3(n) * w } }
        s.pos[i] = (q / 32.0).into();
        s.nrm[i] = o.normalize_or(Vec3::Y).into();
    }
    s
}
fn moved(s: &Surf, m: &Affine3A) -> Surf {
    let mut s = s.clone();
    s.pos.iter_mut().for_each(|p| *p = m.transform_point3((*p).into()).into());
    s.nrm.iter_mut().for_each(|p| *p = m.transform_vector3((*p).into()).normalize_or(Vec3::Y).into());
    s
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (w, h): (i32, i32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let cells = &a[3..];
    let n = cells.len() as i32;
    let wide = if cells.iter().any(|c| c.contains("eyes=1")) { 9.0 / 16.0 } else { 10.0 / 6.0 };
    let cols = (1..=n).min_by_key(|c| { let r = (n + c - 1) / c; let (cw, ch) = (w / c, h / r); (-((cw as f32 * wide) as i32).min(ch), *c) }).unwrap_or(1);
    let rows = (n + cols - 1) / cols;
    let mut e = Easel::new(w, h);
    for (i, c) in cells.iter().enumerate() {
        let v: Vec<&str> = c.split(':').collect();
        let kind: &'static str = Box::leak(v[0].to_string().into_boxed_str());
        let (cl, m) = v[1].split_once('/').unwrap();
        let mut d = thing(kind, Class::ALL[cl.parse::<usize>().unwrap()], m.parse().unwrap(), i as u32 + 3);
        let (mut yaw, mut pitch, mut male, mut seed, mut near, mut walk, mut eyes) = (28.0f32, 10.0f32, false, 3u64, 0.0f32, 0.0f32, false);
        for kv in v.get(2).into_iter().flat_map(|s| s.split(',')) {
            let (k, x) = kv.split_once('=').unwrap();
            match k { "yaw" => yaw = x.parse().unwrap(), "pitch" => pitch = x.parse().unwrap(), "set" => d.set = x.parse().unwrap(), "shape" => d.shape = x.parse().unwrap(), "male" => male = x == "1", "seed" => seed = x.parse().unwrap(), "near" => near = x.parse().unwrap(), "walk" => walk = x.parse().unwrap(), "eyes" => eyes = x == "1", _ => {} }
        }
        let mut r = Rng::new(seed);
        let ph = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut r));
        let mut look = PersonLook::reference(ph.clone());
        look.cond = Condition::natural(&ph, 34.0);
        // (the leather that the wardrobe has for it)
        for (g, k) in [("backplate", "shellback"), ("shinplates", "shellback"), ("armplates", "shellback"), ("hindsight", "hindsight")] {
            if k == kind { look.outfit.put(Garment { a: Rgb::hex(0x3A2A21), b: Rgb::hex(0x71767A), ..Garment::make(def(g).expect("it is in the wardrobe"), 1, &mut Rng::new(5)) }); }
        }
        let p = build(&look);
        let mut an = Animator::new(p.shape.clone(), Style::default(), false, seed);
        let flat = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let worn = matches!(kind, "shellback" | "hindsight");
        for k in 0..60 {
            an.update(1.0 / 60.0, &Drive {
                pos: Vec3::NEG_Z * walk * k as f32 / 60.0, yaw: 0.0, vel: Vec3::NEG_Z * walk, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: None, mood: Default::default(), signs: Default::default(), talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.0,
                wind: Vec3::ZERO, hold: [0, if worn { 0 } else if kind == "brolly" && d.set == 2 { 3 } else { 1 }], arm: None, view: None, reel: None, woe: Default::default(), make: None, ground: &flat,
            });
        }
        if eyes {
            // (as `play.rs` has one's own arms)
            let (h, k, at) = (an.shape.h * 0.925, an.shape.h / 53.0, before_the_eye(&d));
            an.present(true, Vec3::new(at.x * k, h + at.y * k, at.z * k), 1.0, 1.0);
        }
        let face = paint(&p.look, &FaceState::default());
        let grip = an.grip(true);
        let mut made: Vec<(Surf, Canvas)> = vec![];
        if worn {
            let shapes: &[u8] = if kind == "hindsight" { &[0] } else { &[4, 5, 6, 7, 8] };
            for s in shapes {
                let q = shaped(&Drawn { shape: *s, ..d.clone() });
                let size = if q.hold.plate == Vec3::ZERO { q.loose.hi - q.loose.lo } else { q.hold.plate };
                let Some((b, at)) = worn_at(&Drawn { shape: *s, ..d.clone() }, size, &an.shape, &an.rest) else { continue };
                let m = Affine3A::from_scale(Vec3::splat(1.0 / 32.0)) * an.frames.0[b.i()] * at * q.hold.grip.inverse();
                made.push((moved(&q.loose.body, &m), q.loose.atlas));
            }
        } else {
            let q = shaped(&d);
            let m = if eyes { in_ones_own(&grip, &q.hold) } else { in_fist(&grip, &q.hold) };
            made.push((moved(&q.loose.body, &m), q.loose.atlas));
        }
        let (cw, ch) = (w / cols, h / rows);
        let fist = Vec3::from(grip.translation) / 32.0;
        let tall = p.shape.h / 32.0;
        let (mid, high) = if near > 0.0 { (if worn { an.eye_pos() / 32.0 * Vec3::new(1.0, 0.98, 1.0) } else { fist }, near) } else { (Vec3::new(0.0, tall * 0.5, 0.0), tall * 1.12) };
        let (mut body, head) = (bent(&p.body, &an), bent(&p.face, &an));
        // (of oneself one sees the arms)
        if eyes { let arm = [B::UArmL, B::FArmL, B::HandL, B::FingL, B::ThumbL, B::UArmR, B::FArmR, B::HandR, B::FingR, B::ThumbR].map(|b| b.i()); let own = |v: u32| { let v = v as usize; let k = (0..4).max_by(|a, b| p.body.wgt[v][*a].total_cmp(&p.body.wgt[v][*b])).unwrap(); arm.contains(&(p.body.bone[v][k] as usize)) }; body.idx = body.idx.chunks_exact(3).filter(|t| t.iter().all(|v| own(*v))).flatten().copied().collect(); }
        let mut all: Vec<(Surf, &Canvas)> = if eyes { vec![(body, &p.atlas)] } else { vec![(body, &p.atlas), (head, &face)] };
        for (s, c) in &made { all.push((s.clone(), c)) }
        let cell = (i as i32 % cols * cw + 2, i as i32 / cols * ch + 2, cw - 4, ch - 4);
        if eyes { seen(&mut e, cell, &all, Vec3::Y * an.shape.h / 32.0 * 0.925) } else { draw(&mut e, cell, &all, yaw, pitch, mid, high) }
    }
    let mut t = format!("P6\n{w} {h}\n255\n").into_bytes();
    e.px.iter().for_each(|p| t.extend(p.map(|v| v as u8)));
    std::fs::write(&a[0], t).unwrap();
    let _ = (Rgb::BLACK, B::Head);
}
