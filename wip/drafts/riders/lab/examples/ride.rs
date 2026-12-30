//! The roadster, and somebody on her: `ride <out.ppm> <w> <h> <cells ...>`
//! a cell: class/model[:key=value,...]   keys: yaw pitch set steer rider (0/1) turn male seed eyes near=x,y,z,high as near=x_y_z_high ground kind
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
fn thing(c: Class, m: u8, seed: u32) -> Drawn {
    // (a service body has no arms of its own: two of the house, that do not match)
    let arm = |s: Seat, k: u32| if book::model(c, m).arms { Limb::new(c, m, s, seed * 131 + k) } else { let (c, m) = if s == Seat::ArmL { (Class::Basic, 3) } else { (Class::Fembot, 1) }; Limb::new(c, m, s, seed * 131 + k) };
    let head = Limb::new(c, m, Seat::Head, seed * 131 + 9);
    let (hair, eyes) = hair_and_eyes(&head, &Cast::plain());
    let hex = |c: Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
    Drawn { kind: "roadster", parts: vec![arm(Seat::ArmL, 1), arm(Seat::ArmR, 2)], head: Some(Limb { soul: 7, ..head }), pose: [[4, 12, 80, 55]; 2], hair: hex(hair), iris: hex(eyes), no: 1040 + seed, plate: book::model(c, m).name.split(' ').last().unwrap_or("").to_string(), set: 0, ..Drawn::default() }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (w, h): (i32, i32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let mut cells: Vec<String> = a[3..].to_vec();
    if let Some(k) = cells.first().and_then(|c| c.strip_prefix("all")).map(|s| s.to_string()) {
        let only: Option<usize> = cells.get(1).and_then(|c| c.parse().ok());
        cells = Class::ALL.into_iter().filter(|c| only.is_none_or(|o| o == *c as usize)).flat_map(|c| { let k = k.clone(); book::sold(c).map(move |(i, _)| format!("{}/{i}{}", c as usize, k)) }).collect();
    }
    let n = cells.len() as i32;
    let cols = (1..=n).min_by_key(|c| { let r = (n + c - 1) / c; let (cw, ch) = (w / c, h / r); (-((cw as f32 * 0.8) as i32).min(ch), *c) }).unwrap_or(1);
    let rows = (n + cols - 1) / cols;
    let mut e = Easel::new(w, h);
    for (i, c) in cells.iter().enumerate() {
        let v: Vec<&str> = c.split(':').collect();
        let (cl, m) = v[0].split_once('/').unwrap();
        let mut d = thing(Class::ALL[cl.parse::<usize>().unwrap()], m.parse().unwrap(), i as u32 + 3);
        let (mut yaw, mut pitch, mut male, mut seed, mut rider, mut eyes, mut steer, mut turns) = (62.0f32, 10.0f32, false, 3u64, false, false, 0.0f32, 0.12f32);
        let mut near: Option<[f32; 4]> = None;
        let mut whole = false;
        for kv in v.get(1).into_iter().flat_map(|s| s.split(',')).filter(|s| !s.is_empty()) {
            let (k, x) = kv.split_once('=').unwrap();
            match k {
                "yaw" => yaw = x.parse().unwrap(), "pitch" => pitch = x.parse().unwrap(), "set" => d.set = x.parse().unwrap(), "steer" => steer = x.parse::<f32>().unwrap().to_radians(), "male" => male = x == "1", "seed" => seed = x.parse().unwrap(), "rider" => rider = x == "1",
                "eyes" => { eyes = x == "1"; rider |= eyes }, "turn" => turns = x.parse().unwrap(), "near" => { let q: Vec<f32> = x.split('_').map(|v| v.parse().unwrap()).collect(); near = Some([q[0], q[1], q[2], q[3]]) }, "whole" => whole = x == "1", "step" => d.step = x.parse().unwrap(),
                "steel" => d.steel = x == "1", "mended" => d.mended = x.parse().unwrap(), _ => panic!("{k}"),
            }
        }
        let t = std::time::Instant::now();
        let mut made: Vec<(Surf, Canvas)> = vec![];
        let mut tris = 0;
        let xf = |p: [f32; 3], q: Quat| Affine3A::from_rotation_translation(q, Vec3::from(p) / 32.0);
        if whole {
            let q = shaped(&d);
            let m = Affine3A::from_translation(q.loose.mid);
            tris += q.loose.body.idx.len() / 3 + q.loose.face.idx.len() / 3;
            made.push((moved(&q.loose.body, &m), q.loose.atlas.clone()));
            made.push((moved(&q.loose.face, &m), q.loose.mien.clone()));
            println!("{c}: {} triangles, painting {}x{}, {:.0} ms", tris, q.loose.atlas.w, q.loose.atlas.h, t.elapsed().as_secs_f32() * 1000.0);
        } else {
            use roadster::*;
            let lean = Quat::from_rotation_x(STEM.1);
            let turned = lean * Quat::from_rotation_y(steer);
            let stem = Vec3::from(STEM.0);
            let round = turned * lean.inverse();
            let place = |p: Vec3| -> [f32; 3] { (stem + round * (p - stem)).into() };
            let mut said = String::new();
            for (s, at) in [
                (FRAME, Affine3A::IDENTITY), (FORK, xf(STEM.0, turned)), (FRONT_WHEEL, xf(place(Vec3::new(0.0, WHEEL, AXLES[0])), round)), (HIND_WHEEL, xf([0.0, WHEEL, AXLES[1]], Quat::IDENTITY)),
                (CRANK, xf(HUB, Quat::from_rotation_x(-turns * std::f32::consts::TAU))),
                (PEDAL, xf((Vec3::from(HUB) + Quat::from_rotation_x(-turns * std::f32::consts::TAU) * Vec3::new(TREAD, STEP, 0.0)).into(), Quat::IDENTITY)), (PEDAL, xf((Vec3::from(HUB) + Quat::from_rotation_x(-turns * std::f32::consts::TAU) * Vec3::new(-TREAD, -STEP, 0.0)).into(), Quat::IDENTITY)),
            ] {
                let q = shaped(&Drawn { shape: s, ..d.clone() });
                tris += q.loose.body.idx.len() / 3;
                said += &format!(" {s}:{}/{}x{}", q.loose.body.idx.len() / 3, q.loose.atlas.w, q.loose.atlas.h);
                made.push((moved(&q.loose.body, &(at * q.hold.grip.inverse())), q.loose.atlas));
            }
            // the head
            let lump = Lump::from(d.head.unwrap());
            let q = loose_as(&lump, &Default::default());
            let to = xf(place(Vec3::from(NECK)), round) * q.root.inverse();
            tris += q.body.idx.len() / 3 + q.face.idx.len() / 3;
            made.push((moved(&q.body, &to), q.atlas));
            let face = bloom_core::droid::wrought::roadster::face_for_a_picture(&d);
            made.push((moved(&q.face, &to), face));
            println!("{c}: {tris} triangles with the head,{said}, {:.0} ms", t.elapsed().as_secs_f32() * 1000.0);
        }
        // ---- somebody on her
        let mut body: Vec<(Surf, Canvas)> = vec![];
        let mut sees = Vec3::new(0.0, 1.7, 0.2);
        if rider {
            let mut r = Rng::new(seed);
            let ph = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut r));
            let mut look = PersonLook::reference(ph.clone());
            look.cond = Condition::natural(&ph, 34.0);
            let p = build(&look);
            let mut an = Animator::new(p.shape.clone(), Style::default(), false, seed);
            let flat = |_: f32, _: f32, _: f32| (5.5 / 32.0, Vec3::Y);
            let at = Vec3::new(0.0, 5.5, 8.0);
            for _ in 0..40 {
                an.update(1.0 / 30.0, &Drive {
                    pos: at / 32.0, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Sit, act: Act::None, rate: 1.0, tgt: None, gaze: None, mood: Default::default(), signs: Default::default(), talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 22.5 / 32.0,
                    wind: Vec3::ZERO, hold: [0, 0], arm: None, view: None, reel: None, woe: Default::default(), make: None, ground: &flat,
                });
                // (as `carts.rs` has whoever pedals)
                an.stoop(14.0);
                let lean = Quat::from_rotation_x(roadster::STEM.1) * Quat::from_rotation_y(steer);
                for (s, q) in [(false, -1.0f32), (true, 1.0)] {
                    let g = Vec3::from(roadster::STEM.0) + lean * Vec3::new(q * 9.0, 7.4, 3.6) - at;
                    an.present(s, g, 1.0, 0.9);
                    let f = Vec3::from(roadster::HUB) + Quat::from_rotation_x(-turns * std::f32::consts::TAU) * Vec3::new(q * roadster::TREAD, q * roadster::STEP, 0.0) + Vec3::new(0.0, 0.7, 1.6) - at;
                    an.tread(s, f, 1.0);
                }
            }
            let node = Affine3A::from_translation(at / 32.0);
            sees = node.transform_point3(an.eye_pos() / 32.0);
            body.push((bent(&p.body, &an, &node), p.atlas.clone()));
            if !eyes { body.push((bent(&p.face, &an, &node), paint(&p.look, &FaceState::default()))) }
        }
        let (cw, ch) = (w / cols, h / rows);
        let cell = (i as i32 % cols * cw + 2, i as i32 / cols * ch + 2, cw - 4, ch - 4);
        let mut all: Vec<(Surf, &Canvas)> = made.iter().map(|(s, c)| (s.clone(), c)).collect();
        all.extend(body.iter().map(|(s, c)| (s.clone(), c)));
        // (some ground, so that one sees where it stands)
        let mut floor = Surf::default();
        for x in -6..6 { for z in -8..8 {
            let b = floor.pos.len() as u32;
            for (dx, dz) in [(0, 0), (0, 1), (1, 1), (1, 0)] { floor.pos.push([(x + dx) as f32 * 0.5, 0.0, (z + dz) as f32 * 0.5]); floor.nrm.push([0.0, 1.0, 0.0]); floor.uv.push([if (x + z) % 2 == 0 { 0.25 } else { 0.75 }, 0.5]); floor.col.push([255; 4]); }
            floor.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        } }
        let mut two = Canvas::new(2, 1);
        two.px[0] = [92, 96, 98, 255]; two.px[1] = [84, 88, 90, 255];
        all.push((floor, &two));
        let look = Mat3::from_rotation_x(pitch.to_radians()) * Mat3::from_rotation_y((180.0 + yaw).to_radians());
        let eye = if eyes {
            // seventy-five degrees, a little down
            Eye { cell, look: Mat3::from_rotation_x((-pitch + 10.0 - 10.0f32).to_radians().min(0.0) + 0.24), at: sees, k: ch as f32 * 0.5 / 37.5f32.to_radians().tan(), far: 0.0 }
        } else {
            let (mid, high) = near.map_or((Vec3::new(0.0, if rider { 0.95 } else { 0.68 }, -0.02), if rider { 2.05 } else { 1.62 }), |n| (Vec3::new(n[0], n[1], n[2]), n[3]));
            let far = high * 3.4;
            Eye { cell, look, at: mid, k: ch as f32 / high * far, far }
        };
        draw(&mut e, &eye, &all);
    }
    let mut t = format!("P6\n{w} {h}\n255\n").into_bytes();
    e.px.iter().for_each(|p| t.extend(p.map(|v| v as u8)));
    std::fs::write(&a[0], t).unwrap();
}
