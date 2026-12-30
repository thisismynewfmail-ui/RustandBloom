//! Whoever goes about on another body: `beast <out.ppm> <w> <h> <cells ...>`
//! a cell: kind/class/model[:key=value,...]; keys: yaw pitch speed t near=x_y_z_high stance=stand|sit|down|crouch body=name set still=1 pieces=0
use bloom_core::anim::*;
use bloom_core::body::build::{build, PersonLook};
use bloom_core::body::face::{paint, FaceState};
use bloom_core::body::mesh::Surf;
use bloom_core::body::shape::Condition;
use bloom_core::body::skeleton::NB;
use bloom_core::color::{Canvas, Rgb};
use bloom_core::droid::code::Cast;
use bloom_core::droid::form::loose_as;
use bloom_core::droid::wrought::*;
use bloom_core::droid::{book, Class, Limb, Lump, Seat};
use bloom_core::genome::{Genome, Pheno, Population, HUMAN};
use bloom_core::rng::Rng;
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};

struct Easel { w: i32, px: Vec<[f32; 3]>, z: Vec<f32> }
impl Easel {
    fn new(w: i32, h: i32) -> Easel {
        let mut px = vec![[0.0; 3]; (w * h) as usize];
        for y in 0..h { for x in 0..w { let k = 0.34 + 0.14 * (1.0 - y as f32 / h as f32); px[(y * w + x) as usize] = [k * 200.0, k * 206.0, k * 214.0]; } }
        Easel { w, px, z: vec![f32::MAX; (w * h) as usize] }
    }
}
/// One way of looking: from a world point to the square of the picture; the third is how far off.
struct Eye { cell: (i32, i32, i32, i32), look: Mat3, at: Vec3, k: f32, far: f32 }
impl Eye {
    fn put(&self, p: Vec3) -> Option<Vec3> {
        let v = self.look * (p - self.at);
        let d = self.far - v.z;
        if d < 0.06 { return None }
        let (cx, cy, cw, ch) = self.cell;
        Some(Vec3::new(cx as f32 + cw as f32 * 0.5 + v.x / d * self.k, cy as f32 + ch as f32 * 0.5 - v.y / d * self.k, d))
    }
}
fn draw(e: &mut Easel, eye: &Eye, v: &[(Surf, &Canvas)]) {
    let sun = Vec3::new(-0.45, 0.75, 0.55).normalize();
    let (cx, cy, cw, ch) = eye.cell;
    for (s, atlas) in v {
        for t in s.idx.chunks_exact(3) {
            let q = [0, 1, 2].map(|i| eye.put(s.pos[t[i] as usize].into()));
            let [Some(p0), Some(p1), Some(p2)] = q else { continue };
            let p = [p0, p1, p2];
            let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
            if area.abs() < 1e-6 { continue }
            let n = eye.look * Vec3::from(s.nrm[t[0] as usize]);
            let light = 0.50 + 0.52 * n.dot(sun).max(0.0) + 0.10 * n.y;
            let uv = [0, 1, 2].map(|i| Vec2::from(s.uv[t[i] as usize]));
            let tint = s.col.get(t[0] as usize).map_or([1.0; 3], |c| [0, 1, 2].map(|k| c[k] as f32 / 255.0));
            let (a, b) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
            for y in (a.y.floor() as i32).max(cy)..=(b.y.ceil() as i32).min(cy + ch - 1) {
                for x in (a.x.floor() as i32).max(cx)..=(b.x.ceil() as i32).min(cx + cw - 1) {
                    let c = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let f = |a: Vec3, b: Vec3| ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)) / area;
                    let w = [f(p[1], p[2]), f(p[2], p[0]), f(p[0], p[1])];
                    if w.iter().any(|v| *v < -1e-4) { continue }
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
fn bent(s: &Surf, a: &Animator, node: &Affine3A) -> Surf {
    let m: Vec<Affine3A> = (0..NB).map(|i| a.frames.skin(&a.rest, i)).collect();
    let mut s = s.clone();
    for i in 0..s.pos.len() {
        let (p, n) = (Vec3::from(s.pos[i]) * 32.0, Vec3::from(s.nrm[i]));
        let (mut q, mut o) = (Vec3::ZERO, Vec3::ZERO);
        for k in 0..4 { let w = s.wgt[i][k]; if w > 0.0 { let m = &m[s.bone[i][k] as usize]; q += m.transform_point3(p) * w; o += m.transform_vector3(n) * w } }
        s.pos[i] = node.transform_point3(q / 32.0).into();
        s.nrm[i] = node.transform_vector3(o).normalize_or(Vec3::Y).into();
    }
    s
}
fn moved(s: &Surf, m: &Affine3A) -> Surf {
    let mut s = s.clone();
    s.pos.iter_mut().for_each(|p| *p = m.transform_point3((*p).into()).into());
    s.nrm.iter_mut().for_each(|p| *p = m.transform_vector3((*p).into()).normalize_or(Vec3::Y).into());
    s
}

use bloom_core::anim::servo::Make;
use bloom_core::droid::{form, founder, Droid};
use bloom_core::droid::wrought::borne::{another, on_her_own_arms, pieces};
use std::collections::BTreeMap;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (w, h): (i32, i32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let mut cells: Vec<String> = a[3..].to_vec();
    if let Some(k) = cells.first().and_then(|c| c.strip_prefix("all/")).map(|s| s.to_string()) {
        let (kind, keys) = k.split_once(':').map_or((k.clone(), String::new()), |(a, b)| (a.to_string(), format!(":{b}")));
        let only: Option<usize> = cells.get(1).and_then(|c| c.parse().ok());
        cells = Class::ALL.into_iter().filter(|c| only.is_none_or(|o| o == *c as usize)).flat_map(|c| { let (kind, keys) = (kind.clone(), keys.clone()); book::sold(c).map(move |(i, _)| format!("{kind}/{}/{i}{keys}", c as usize)) }).collect();
    }
    let n = cells.len() as i32;
    let cols = (1..=n).min_by_key(|c| { let r = (n + c - 1) / c; let (cw, ch) = (w / c, h / r); (-((cw as f32 * 0.8) as i32).min(ch), *c) }).unwrap_or(1);
    let rows = (n + cols - 1) / cols;
    let mut e = Easel::new(w, h);
    for (i, c) in cells.iter().enumerate() {
        let v: Vec<&str> = c.split(':').collect();
        let q: Vec<&str> = v[0].split('/').collect();
        let kind = BODIES_.into_iter().find(|k| k.starts_with(q[0])).unwrap();
        let class = Class::ALL[q[1].parse::<usize>().unwrap()];
        let m: u8 = q[2].parse().unwrap();
        let mut o: BTreeMap<&str, &str> = Default::default();
        for kv in v.get(1).into_iter().flat_map(|s| s.split(',')).filter(|s| !s.is_empty()) { let (k, x) = kv.split_once('=').unwrap(); o.insert(k, x); }
        let num = |k: &str, or: f32| o.get(k).map_or(or, |v| v.parse().unwrap());
        let seed = i as u32 + 3;
        let limb = |s: Seat| Limb::new(class, m, s, seed * 131 + s as u32);
        let hers: Vec<Limb> = if book::model(class, m).arms { vec![limb(Seat::Torso), limb(Seat::ArmL), limb(Seat::ArmR)] } else { vec![limb(Seat::Torso)] };
        let (hair, eyes) = hair_and_eyes(&limb(Seat::Head), &Cast::plain());
        let hex = |c: Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
        let d = Drawn { kind, parts: hers.clone(), head: Some(limb(Seat::Head)), pose: [[0, 0, 60, 40]; 2], hair: hex(hair), iris: hex(eyes), no: 1040 + seed, set: num("set", 0.0) as u8, plate: "Beatrix".into(), ..Drawn::default() };
        let (cw, ch) = (w / cols, h / rows);
        let cell = (i as i32 % cols * cw + 1, i as i32 / cols * ch + 1, cw - 2, ch - 2);
        let (yaw, pitch) = (num("yaw", 55.0), num("pitch", 10.0));
        let near: Option<[f32; 4]> = o.get("near").map(|x| { let q: Vec<f32> = x.split('_').map(|v| v.parse().unwrap()).collect(); [q[0], q[1], q[2], q[3]] });
        let mut all: Vec<(Surf, Canvas)> = vec![];
        let t0 = std::time::Instant::now();
        let mut tall = 1.0;
        if num("still", 0.0) > 0.0 {
            let q = shaped(&d);
            let up = Affine3A::from_translation(Vec3::Y * -q.loose.lo.y);
            tall = q.loose.hi.y - q.loose.lo.y;
            all.push((moved(&q.loose.body, &up), q.loose.atlas.clone()));
            all.push((moved(&q.loose.face, &up), q.loose.mien.clone()));
        } else {
            let name = o.get("body").copied().unwrap_or(match kind { "hound" => "mutt", "burden" => "burro", "scout" => "bead", "orderly" => "kidney", _ => "samovar" });
            let (torso, limbs) = another(name, &d.head.unwrap(), &hers, on_her_own_arms(kind), 4, seed).unwrap();
            let mut r = Rng::new(seed as u64);
            let mut b = Droid::new(class, m, &mut r);
            let cast = Cast::of(&founder(class, &mut r));
            (b.head, b.torso, b.limbs, b.into) = (d.head.unwrap(), Some(torso), limbs, Some(7));
            let look = PersonLook { cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: Default::default(), ..PersonLook::reference(b.model().build.person(cast.size)) };
            let p = form::build(&look, &form::Figure::of(&b, cast, 0.9));
            let make = Make::of(&b, &cast);
            let mut an = Animator::new(p.shape.clone(), Style::default(), true, seed as u64);
            let flat = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
            let stance = match o.get("stance").copied().unwrap_or("stand") { "sit" => Stance::Sit, "floor" => Stance::Floor, "lie" => Stance::Lie, "crouch" => Stance::Crouch, "down" => Stance::Down, _ => Stance::Stand };
            let v = num("speed", 0.0);
            let mut pos = Vec3::ZERO;
            for _ in 0..(num("t", 2.0) * 60.0) as i32 {
                pos.z -= v / 60.0;
                an.update(1.0 / 60.0, &Drive {
                    pos, yaw: 0.0, vel: Vec3::new(0.0, 0.0, -v), stance, act: Act::None, rate: 1.0, tgt: None, gaze: Some(pos + Vec3::new(0.0, 1.0, -6.0)), mood: bloom_core::mood::Mood { sadness: num("sad", 0.45), ..Default::default() }, signs: Default::default(), talk: 0.0, hurt: [0.0; 6], shock: 0.0,
                    seat: 0.5, wind: Vec3::ZERO, hold: [0, 0], arm: None, view: None, reel: None, woe: Default::default(), make: Some(&make), ground: &flat,
                });
            }
            let node = Affine3A::IDENTITY;
            tall = an.frames.pos(bloom_core::body::skeleton::B::Head).y / 32.0 + p.shape.head_h / 32.0;
            all.push((bent(&p.body, &an, &node), p.atlas.clone()));
            all.push((bent(&p.face, &an, &node), paint(&p.look, &an.face)));
            if num("pieces", 1.0) > 0.0 {
                for x in pieces(&d) {
                    let q = shaped(&x);
                    let size = if q.hold.plate == Vec3::ZERO { q.loose.hi - q.loose.lo } else { q.hold.plate };
                    let (b, lies) = worn_at(&x, size, &an.shape, &an.rest).unwrap();
                    let to = Affine3A::from_scale(Vec3::splat(1.0 / 32.0)) * an.frames.0[b.i()] * lies * q.hold.grip.inverse();
                    all.push((moved(&q.loose.body, &to), q.loose.atlas.clone()));
                }
            }
        }
        let mut floor = Surf::default();
        for x in -6..6 { for z in -8..8 {
            let b = floor.pos.len() as u32;
            for (dx, dz) in [(0, 0), (0, 1), (1, 1), (1, 0)] { floor.pos.push([(x + dx) as f32 * 0.5, 0.0, (z + dz) as f32 * 0.5]); floor.nrm.push([0.0, 1.0, 0.0]); floor.uv.push([if (x + z) % 2 == 0 { 0.25 } else { 0.75 }, 0.5]); floor.col.push([255; 4]); }
            floor.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        } }
        let mut two = Canvas::new(2, 1);
        two.px[0] = [92, 96, 98, 255]; two.px[1] = [84, 88, 90, 255];
        all.push((floor, two));
        let look = Mat3::from_rotation_x(pitch.to_radians()) * Mat3::from_rotation_y((180.0 + yaw).to_radians());
        let n = near.unwrap_or([0.0, tall * 0.48, 0.0, tall.max(0.8) * 1.35]);
        let far = n[3] * 3.4;
        let eye = Eye { cell, look, at: Vec3::new(n[0], n[1], n[2]), k: ch as f32 / n[3] * far, far };
        println!("{c}: {tall:.2} m high, {} triangles, {:.0} ms", all.iter().map(|q| q.0.idx.len() / 3).sum::<usize>(), t0.elapsed().as_secs_f32() * 1000.0);
        let v: Vec<(Surf, &Canvas)> = all.iter().map(|(s, c)| (s.clone(), c)).collect();
        draw(&mut e, &eye, &v);
    }
    let mut t = format!("P6\n{w} {h}\n255\n").into_bytes();
    e.px.iter().for_each(|p| t.extend(p.map(|v| v as u8)));
    std::fs::write(&a[0], t).unwrap();
}
const BODIES_: [&str; 5] = ["hound", "burden", "scout", "orderly", "post"];
