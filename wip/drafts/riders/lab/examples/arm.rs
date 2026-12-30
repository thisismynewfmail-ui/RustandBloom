//! Weapons that are somebody's arm, by themselves and in somebody's hand: `arm <out.ppm> <w> <h> <cells ...>`
//! a cell: kind/class/model[:key=value,...]; keys: yaw pitch near=x_y_z_high; lid hinge bolt mag pump cyl (0..1); held=1 act=ready|aim|fire|load|carry|stow|draw t= of= ; own=1 (one's own eyes) sight=; male seed; picture=1 set= step=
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

use bloom_arms::kit::Bone;
use bloom_arms::mech::Kept;
use bloom_arms::{Class as Arm, Model, Piece};
use bloom_core::anim::wield::{Do, Grasp, View};
use std::collections::BTreeMap;
use std::sync::Mutex;

static KNOWN: Mutex<BTreeMap<u32, Drawn>> = Mutex::new(BTreeMap::new());
fn as_it_is(p: &Piece) -> Option<Model> { let d = KNOWN.lock().unwrap().get(&p.wrought).cloned()?; weapon::model(&d) }

fn thing(kind: &'static str, c: Class, m: u8, seed: u32) -> Drawn {
    let head = Limb::new(c, m, Seat::Head, seed * 131 + 9);
    let (hair, eyes) = hair_and_eyes(&head, &Cast::plain());
    let hex = |c: Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
    let one = |p: [i16; 4]| [p, p];
    let pose = match kind { "sidearm" => one([0, 78, 84, 58]), _ => one([0, 0, 12, 30]) };
    Drawn { kind, parts: vec![Limb::new(c, m, Seat::ArmR, seed * 131 + 2)], head: Some(head), pose, hair: hex(hair), iris: hex(eyes), no: 1040 + seed, plate: book::model(c, m).name.split(' ').next_back().unwrap_or("").to_string(), ..Drawn::default() }
}
fn shown(m: &Model, at: &Affine3A, share: &dyn Fn(Bone) -> (f32, f32), mag: Option<Affine3A>) -> (Surf, Canvas) {
    let mut s = Surf::default();
    for p in &m.parts {
        let q = *at * match (p.bone, mag) { (Bone::Mag, Some(x)) => x, _ => m.moved(p.bone, share) };
        let base = s.pos.len() as u32;
        s.pos.extend(p.pos.iter().map(|v| <[f32; 3]>::from(q.transform_point3(*v))));
        s.nrm.extend(p.nrm.iter().map(|v| <[f32; 3]>::from(q.transform_vector3(*v).normalize_or(Vec3::Y))));
        s.uv.extend(p.uv.iter().map(|v| <[f32; 2]>::from(*v)));
        s.col.extend(vec![[255u8; 4]; p.pos.len()]);
        s.idx.extend(p.idx.chunks_exact(3).flat_map(|t| [t[0] + base, t[2] + base, t[1] + base]));
    }
    let mut c = Canvas::new(m.w, m.h);
    for (i, p) in m.px.iter().enumerate() { c.px[i] = [p[0], p[1], p[2], match p[3] { 0..=127 => 0, 128..=254 => 245, _ => 255 }]; }
    (s, c)
}
fn main() {
    bloom_arms::of::is_drawn_by(as_it_is);
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (w, h): (i32, i32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let mut cells: Vec<String> = a[3..].to_vec();
    if let Some(k) = cells.first().and_then(|c| c.strip_prefix("all/")).map(|s| s.to_string()) {
        let (kind, keys) = k.split_once(':').map_or((k.clone(), String::new()), |(a, b)| (a.to_string(), format!(":{b}")));
        let only: Option<usize> = cells.get(1).and_then(|c| c.parse().ok());
        cells = Class::ALL.into_iter().filter(|c| only.is_none_or(|o| o == *c as usize)).flat_map(|c| { let (kind, keys) = (kind.clone(), keys.clone()); book::sold(c).filter(|(_, m)| m.arms).map(move |(i, _)| format!("{kind}/{}/{i}{keys}", c as usize)) }).collect();
    }
    let n = cells.len() as i32;
    let cols = (1..=n).min_by_key(|c| { let r = (n + c - 1) / c; let (cw, ch) = (w / c, h / r); (-((cw as f32 * 0.6) as i32).min(ch), *c) }).unwrap_or(1);
    let rows = (n + cols - 1) / cols;
    let mut e = Easel::new(w, h);
    for (i, c) in cells.iter().enumerate() {
        let v: Vec<&str> = c.split(':').collect();
        let q: Vec<&str> = v[0].split('/').collect();
        let kind = if q[0].starts_with('l') { "longeye" } else { "sidearm" };
        let class = Class::ALL[q[1].parse::<usize>().unwrap()];
        let mut d = thing(kind, class, q[2].parse().unwrap(), i as u32 + 3);
        let mut o: BTreeMap<&str, &str> = Default::default();
        for kv in v.get(1).into_iter().flat_map(|s| s.split(',')).filter(|s| !s.is_empty()) { let (k, x) = kv.split_once('=').unwrap(); o.insert(k, x); }
        let num = |k: &str, or: f32| o.get(k).map_or(or, |v| v.parse().unwrap());
        d.set = num("set", 0.0) as u8;
        d.step = num("step", 255.0) as u8;
        d.steel = num("steel", 0.0) > 0.0;
        KNOWN.lock().unwrap().insert(d.no, d.clone());
        let arm = if kind == "longeye" { Arm::Long } else { match class { Class::Fembot => Arm::Revolver, Class::Labor => Arm::Shotgun, _ => Arm::Pistol } };
        let p = Piece::great_of(arm, class == Class::Labor, class == Class::Nandroid && kind == "sidearm", 2, 7, d.no);
        let t = std::time::Instant::now();
        let m = p.model();
        let f = p.frame();
        let (cw, ch) = (w / cols, h / rows);
        let cell = (i as i32 % cols * cw + 1, i as i32 / cols * ch + 1, cw - 2, ch - 2);
        let (yaw, pitch) = (num("yaw", -70.0), num("pitch", 12.0));
        let mut all: Vec<(Surf, Canvas)> = vec![];
        let near: Option<[f32; 4]> = o.get("near").map(|x| { let q: Vec<f32> = x.split('_').map(|v| v.parse().unwrap()).collect(); [q[0], q[1], q[2], q[3]] });
        let look = Mat3::from_rotation_x(pitch.to_radians()) * Mat3::from_rotation_y((180.0 + yaw).to_radians());
        let framed = |mid: Vec3, high: f32| { let far = high * 3.4; Eye { cell, look, at: mid, k: ch as f32 / high * far, far } };
        let eye;
        if num("picture", 0.0) > 0.0 {
            let q = shaped(&d);
            let (lo, hi) = (q.loose.lo, q.loose.hi);
            all.push((q.loose.body.clone(), q.loose.atlas.clone()));
            eye = framed((lo + hi) * 0.5, (hi - lo).max_element().max(0.2) * if cw > ch * 2 { 0.55 } else { 0.8 });
        } else if num("held", 0.0) > 0.0 || num("own", 0.0) > 0.0 {
            let own = num("own", 0.0) > 0.0;
            let seed = num("seed", 3.0) as u64;
            let mut r = Rng::new(seed);
            let ph = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), num("male", 0.0) > 0.0, &mut r));
            let mut who = PersonLook::reference(ph.clone());
            who.cond = Condition::natural(&ph, 34.0);
            let b = build(&who);
            let mut an = Animator::new(b.shape.clone(), Style::default(), false, seed);
            let flat = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
            let what = match o.get("act").copied().unwrap_or("ready") { "aim" => Do::Aim, "fire" => Do::Fire, "load" => Do::Load, "carry" => Do::Carry, "stow" => Do::Stow, "draw" => Do::Draw, _ => Do::Ready };
            let (t1, of) = (num("t", 0.4), num("of", if what == Do::Load { f.weapon.reload } else if what == Do::Fire { f.weapon.pace } else { 0.0 }));
            let tall = an.eye_pos().y;
            for k in 0..60 {
                let on = k >= 40;
                let t2 = if on { t1 * (k - 39) as f32 / 20.0 } else { 0.0 };
                let g = Grasp { what: if on { what } else { Do::Ready }, t: t2, of: if on { of } else { 0.0 }, at: Some(Vec3::new(0.0, tall / 32.0 - 0.1, -9.0)), need: f.weapon.load, load: f.weapon.load as u16, sure: 0.95, shut: num("shut", 0.0) > 0.0, ..Grasp::of(p) };
                an.update(1.0 / 30.0, &Drive {
                    pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: None, mood: Default::default(), signs: Default::default(), talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 22.5 / 32.0,
                    wind: Vec3::ZERO, hold: [0, 0], arm: Some(&g), view: own.then(|| View { eye: Vec3::new(0.0, tall, 0.0), sight: num("sight", 0.0), turn: [0.0; 2], run: 0.0 }), reel: None, woe: Default::default(), make: None, ground: &flat,
                });
            }
            let node = Affine3A::IDENTITY;
            let sh = an.weapon().expect("in hand").clone();
            let at = Affine3A::from_scale(Vec3::splat(1.0 / 32.0)) * sh.at;
            let mag = match sh.mag { Kept::In => None, Kept::Gone => Some(Affine3A::from_scale(Vec3::splat(1e-4))), Kept::Hand => sh.mag_at.map(|m| sh.at.inverse() * m) };
            all.push(shown(&m, &at, &|b| sh.shares.of(b), mag));
            all.push((bent(&b.body, &an, &node), b.atlas.clone()));
            if !own { all.push((bent(&b.face, &an, &node), paint(&b.look, &FaceState::default()))) }
            println!("{c}: held at {:.1}, eye {:.1}", sh.at.translation, an.eye_pos());
            eye = if own { Eye { cell, look: Mat3::from_rotation_x(num("down", 0.0).to_radians()), at: Vec3::new(0.0, tall / 32.0, 0.0), k: ch as f32 * 0.5 / (num("fov", 75.0) * 0.5).to_radians().tan(), far: 0.0 } }
                else { let n = near.unwrap_or([0.0, 1.25, -0.25, 1.1]); framed(Vec3::new(n[0], n[1], n[2]), n[3]) };
        } else {
            let share = |b: Bone| { let k = match b { Bone::Hammer | Bone::Cover => num("lid", 0.0), Bone::Hinge => num("hinge", 0.0), Bone::Bolt => num("bolt", 0.0), Bone::Mag => num("mag", 0.0), Bone::Pump => num("pump", 0.0), Bone::Cylinder => num("cyl", 0.0), Bone::Trigger => num("trigger", 0.0), _ => 0.0 }; (k, k) };
            let at = Affine3A::from_scale(Vec3::splat(1.0 / 48.0));
            all.push(shown(&m, &at, &share, None));
            let (lo, hi) = m.bounds();
            let n = near.unwrap_or({ let c = (lo + hi) / 96.0; [c.x, c.y, c.z, (hi - lo).max_element() / 48.0 * if cw > ch * 2 { 0.5 } else { 0.75 }] });
            eye = framed(Vec3::new(n[0], n[1], n[2]), n[3]);
        }
        println!("{c}: {} triangles, painting {}x{}, muzzle {:.1}, eye {:.1}, palm {:.1}, long {:.2} m, {:.0} ms", m.triangles(), m.w, m.h, m.at.muzzle, m.at.eye, m.at.palm, f.long(), t.elapsed().as_secs_f32() * 1000.0);
        let v: Vec<(Surf, &Canvas)> = all.iter().map(|(s, c)| (s.clone(), c)).collect();
        draw(&mut e, &eye, &v);
    }
    let mut t = format!("P6\n{w} {h}\n255\n").into_bytes();
    e.px.iter().for_each(|p| t.extend(p.map(|v| v as u8)));
    std::fs::write(&a[0], t).unwrap();
}
