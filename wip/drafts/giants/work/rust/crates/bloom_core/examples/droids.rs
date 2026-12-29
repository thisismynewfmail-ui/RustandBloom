//! Androids on a sheet, without the engine: the real bodies, painted, posed and lit by one lamp.
//! `cargo run --profile quick -p bloom_core --example droids -- out.ppm [class=nandroid] [model=0,3 | first=0 count=20] [grade=5] [view=front,three,side,back]
//!  [wear=maid] [cell=300x420] [cols=5] [zoom=1] [at=body|head|hand|foot] [mood=joy:0.8] [lid=1] [off=1] [seed=1] [mix=arm_r:labor:0,...] [loose=arm_l|head|torso] [atlas=1] [names=1]`
//!
//! `atlas` lays the picture on the body out instead. `loose` shows a part as it lies on a heap.
//!
//! How they move: `[frames=8]` gives a strip for each of them, so many moments out of `[span=1.6]` seconds, after `[warm=2]` seconds of
//! the same, on ground that is ruled in quarters of a metre. `[act=Curtsy] [stance=kneel] [speed=0.6] [turn=0.8] [gear=paws|hover|skirt|wheels|tracks]
//! [left=1] [tgt=0.1,1.2,-0.5] [gaze=2,1.5,-3] [mood=fear:0.7] [charge=0.05] [sick=2]` (the grade of its left arm and its left leg; `[which=45]`: of
//! the parts with those numbers) `[wall=0.5]` (something to hold on to there, `[rail=1]` high), and what happens to them as the strip begins: `[blow=shock:chest:0.9] [dark=1] [boot=3] [stop=1] [start=1] [throw=1]`.
//! `[follow=1]` keeps on the same side of whoever turns.
//! `mix=torso:none` leaves only a head, `mix=leg_l:none` one leg.
//!
//! What is done to them (`life/iron`): `[whole=14.6/11.2]` is one touch of a baton from beginning to end, for so many seconds it has hold of them
//! and for so many more there is nobody in; `[when=0.7,3,6,9,12,15,20,27]` are the moments themselves, and `[falls=99]` keeps the strip from laying them
//! down. `[loose=arm_l] [shut=0,0.5,1] [view=side,side,side]` is an arm that does not know yet that it has come off, with its hand so far closed;
//! `[ruined=0,1] [at=head]` an eye behind which the lamp has gone.
use bloom_core::anim::reel::{Reel, Woe};
use bloom_core::anim::servo::Make;
use bloom_core::anim::{expr::Signs, Animator, Drive, Stance, Style};
use bloom_core::body::build::{build, PersonLook, PersonMesh};
use bloom_core::body::face::{paint, FaceState};
use bloom_core::body::mesh::Surf;
use bloom_core::body::shape::Condition;
use bloom_core::body::skeleton::NB;
use bloom_core::body::wardrobe::{def, Garment, Outfit};
use bloom_core::color::Canvas;
use bloom_core::droid::{book, code, form, founder, Class, Droid, Gear, Go, Limb, Lump, Seat};
use bloom_core::life::med::Part;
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

/// The ground under them, ruled in quarters of a metre, as far as it matters.
fn floor(p: &mut Pic, at: (i32, i32), box_: (i32, i32), about: Vec3, view: Quat, mid: Vec3, scale: f32, high: &dyn Fn(f32, f32) -> f32) {
    let back = view.inverse();
    let dir = back * Vec3::NEG_Z;
    if dir.y > -0.02 { return; }
    for y in 0..box_.1 {
        for x in 0..box_.0 {
            let o = back * (Vec3::new(x as f32 + 0.5 - box_.0 as f32 * 0.5, box_.1 as f32 * 0.5 - y as f32 - 0.5, 0.0) / scale) + mid;
            let q = o + dir * (-o.y / dir.y);
            if (q - about).length() > 1.05 { continue; }
            let up = high(q.x, q.z);
            let q = Vec3::new(q.x, 0.0, q.z);
            let z = (view * (q - mid)).z;
            let j = ((at.1 + y) * p.w + at.0 + x) as usize;
            if z <= p.z[j] { continue; }
            let odd = ((q.x * 4.0).floor() as i32 + (q.z * 4.0).floor() as i32).rem_euclid(2) == 1;
            p.z[j] = z;
            p.px[j] = if up > 0.2 { [0x8A, 0x6E, 0x5A] } else if odd { [0x5E, 0x60, 0x56] } else { [0x68, 0x6A, 0x5E] };
        }
    }
}

/// Everything that is to be done with one of them, moment by moment.
struct Turn<'a> { o: &'a HashMap<&'a str, &'a str>, make: Make, shape_h: f32 }
impl Turn<'_> {
    fn n(&self, k: &str, d: f32) -> f32 { self.o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d) }
    fn v(&self, k: &str) -> Option<Vec3> { let v: Vec<f32> = self.o.get(k)?.split(',').filter_map(|w| w.parse().ok()).collect(); (v.len() == 3).then(|| Vec3::new(v[0], v[1], v[2])) }
    /// Moments of it, and where they were at each: the joints, and the face.
    fn play(&self, an: &mut Animator, rest: &bloom_core::body::skeleton::Rest, mood: Mood, shots: usize) -> Vec<(Vec<Affine3A>, FaceState, Vec3, f32)> {
        let (warm, span) = (self.n("warm", 2.0), self.n("span", 1.6));
        let wall = self.n("wall", 0.0);
        let rail = self.n("rail", 3.0);
        // (as `space::footing` has it: a wall is made of blocks, and one sees the top of whichever one could step up to)
        let ground = |x: f32, _z: f32, y: f32| (if wall != 0.0 && (x - wall) * wall.signum() > 0.0 { if rail > y + 0.62 { (y + 0.62).floor() } else { rail } } else { 0.0 }, Vec3::Y);
        let stance = match self.o.get("stance").copied().unwrap_or("") { "crouch" => Stance::Crouch, "crawl" => Stance::Crawl, "sit" => Stance::Sit, "floor" => Stance::Floor, "kneel" => Stance::Kneel, "lie" => Stance::Lie, "down" => Stance::Down, "hang" => Stance::Hang, "fall" => Stance::Fall, "climb" => Stance::Climb, "swim" => Stance::Swim, "side" => Stance::Side, _ => Stance::Stand };
        let blow: Vec<&str> = self.o.get("blow").map_or(vec![], |b| b.split(':').collect());
        let (boot, dark) = (self.n("boot", 0.0), self.n("dark", 0.0) > 0.5);
        let throw = self.n("throw", 0.0) > 0.5;
        let dt = 1.0 / 60.0;
        let (mut pos, mut yaw, mut t) = (Vec3::ZERO, 0.0f32, -warm);
        let mut fall = 0.0f32;
        let mut out = vec![];
        let every = span / (shots.max(2) - 1) as f32;
        let list = |k: &str, by: char| -> Vec<f32> { self.o.get(k).map_or(vec![], |w| w.split(by).filter_map(|x| x.parse().ok()).collect()) };
        let (whole, when) = (list("whole", '/'), list("when", ','));
        let grip = self.n("fit", 0.75);
        while out.len() < shots {
            let on = t >= 0.0;
            let run = if self.n("stop", 0.0) > 0.5 && t > span * 0.3 || self.n("start", 0.0) > 0.5 && t < span * 0.2 { 0.0 } else { self.n("speed", 0.0) };
            yaw += if on || self.n("stop", 0.0) < 0.5 { self.n("turn", 0.0) } else { 0.0 } * dt;
            let mut vel = Quat::from_rotation_y(yaw) * Vec3::new(0.0, 0.0, -run);
            if throw {
                // up in an arc, down again, and on along the ground until it has had enough
                if t < 0.0 { vel = Vec3::ZERO; pos.y = 1.1; fall = 1.6; } else {
                    fall -= 9.8 * dt;
                    pos.y = (pos.y + fall * dt).max(0.0);
                    if pos.y <= 0.0 { fall = if fall < -1.0 { -fall * 0.3 } else { 0.0 } }
                    vel = Vec3::new(0.0, if pos.y > 0.0 { fall } else { 0.0 }, -(2.4 - (t - 0.5).max(0.0) * 2.2).max(0.0));
                }
            }
            pos += Vec3::new(vel.x, 0.0, vel.z) * dt;
            let mut make = self.make;
            if dark && on { make.on = false; }
            if boot > 0.0 { make.on = on; make.boot = if on { (boot - t).max(0.0) } else { 0.0 }; }
            let reel = (blow.len() > 1 && on).then(|| {
                let how = bloom_arms::Harm::ALL.into_iter().find(|h| format!("{h:?}").eq_ignore_ascii_case(blow[0])).unwrap_or(bloom_arms::Harm::Shock);
                let part = Part::ALL.into_iter().find(|p| p.name().replace(' ', "_") == blow[1] || format!("{p:?}").eq_ignore_ascii_case(blow[1])).unwrap_or(Part::Chest);
                Reel { part, how, force: blow.get(2).and_then(|f| f.parse().ok()).unwrap_or(0.8), t, dir: Vec3::new(0.2, 0.0, 1.0).normalize(), n: 1, at: [0.04, 0.5] }
            });
            let shock = if reel.is_some_and(|r| r.how == bloom_arms::Harm::Shock) { (0.95 - 0.22 * t).max(0.0) } else { 0.0 };
            let down = self.n("falls", 9.0);
            let (mut woe, mut shock, mut mood, mut stance) = (Woe::default(), shock, mood, stance);
            if whole.len() > 1 && on {
                let (fit, dk) = (whole[0], whole[1]);
                let (held, past) = (t < fit, t - fit);
                let limp = if held { 0.0 } else { (self.n("slack", 0.85) - 0.022 * (past - dk).max(0.0)).max(0.0) };
                woe.fit = if held { grip } else { 0.0 };
                woe.limp = [limp, limp * 0.92, limp * 0.8, limp * 0.86];
                woe.smoke = if held { (t / fit).min(0.45) } else { (0.45 - past / 70.0).max(0.0) };
                make.on = held || past >= dk;
                make.boot = if held { 0.0 } else { (dk - past).max(0.0) };
                if !held && dk > 0.0 && past < dk + 0.4 { stance = Stance::Down; }
                shock = if held { 0.8 } else { (0.8 - past * 0.22).max(0.0) };
                mood = Mood::default();
                for (k, v) in if held { [("pain", 0.9), ("fear", 0.8)] } else { [("fear", 0.6), ("sadness", 0.4)] } { mood.add(k, v); }
            }
            let turned = Quat::from_rotation_y(yaw);
            let gaze = self.v("gaze").map_or(turned * Vec3::new(0.0, self.shape_h * 0.9, -4.0), |g| turned * g) + pos;
            an.update(dt, &Drive {
                pos, yaw, vel, stance: if on && t > down { Stance::Down } else { stance }, act: if on || self.n("act_late", 1.0) < 0.5 { bloom_core::anim::Act::from_name(self.o.get("act").copied().unwrap_or("")) } else { bloom_core::anim::Act::None }, rate: 1.0,
                tgt: self.v("tgt").map(|g| turned * g + pos), gaze: Some(gaze), mood, signs: Signs { light: 1.0, ..Default::default() }, talk: self.n("talk", 0.0), hurt: [0.0; 6], shock, seat: self.n("seat", if stance == Stance::Sit { 0.45 } else { 0.0 }), wind: Vec3::ZERO, hold: [0, 0],
                arm: None, view: None, reel, woe, make: Some(&make), ground: &ground,
            });
            if on && t >= when.get(out.len()).copied().unwrap_or(every * out.len() as f32) - 1e-4 {
                out.push(((0..NB).map(|b| an.frames.skin(rest, b)).collect(), an.face, pos, yaw));
            }
            t += dt;
        }
        out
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
    let (cw, ch) = o.get("cell").and_then(|c| c.split_once('x')).map_or(if o.contains_key("frames") { (190, 260) } else { (300, 420) }, |(a, b)| (a.parse().unwrap_or(300), b.parse().unwrap_or(420)));
    let shots: Vec<(usize, u8, &str)> = list.iter().flat_map(|m| grades.iter().flat_map(|g| views.iter().map(|v| (*m, *g, *v)).collect::<Vec<_>>()).collect::<Vec<_>>()).collect();
    let frames = o.get("when").map_or(n("frames", 0.0) as usize, |w| w.split(',').count());
    let cols = if frames > 0 { frames as i32 } else { n("cols", (shots.len() as f32).min(5.0)).max(1.0) as i32 };
    let rows = if frames > 0 { shots.len() as i32 } else { (shots.len() as i32 + cols - 1) / cols };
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
        if o.contains_key("sick") {
            for s in n("which", 24.0).to_string().chars().filter_map(|c| Seat::ALL.get(c.to_digit(10)? as usize).copied()) { if let Some(l) = d.limb_mut(s) { l.grade = n("sick", 2.0) as u8; } }
        }
        let mut make = Make::of(&d, &cast);
        make.charge = n("charge", 1.0);
        make.left = n("left", 0.0) > 0.5;
        if let Some(g) = o.get("gear") {
            make.gear = match *g { "paws" => Gear::Paws, "hover" => Gear::Hover, "skirt" => Gear::Skirt, "wheels" => Gear::Wheels, _ => Gear::Tracks };
            make.go = if make.gear == Gear::Paws { Go::Trot } else { Go::Roll };
        }
        let f = form::Figure::of(&d, cast, 0.9);
        let dress = match d.model().art { book::Art::Nan(a) => a.dress, _ => 0x3A4A6A };
        let look = PersonLook { pheno: d.model().build.person(cast.size), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: o.get("wear").map(|w| dressed(w, dress)).unwrap_or_default(), seed: 7 + *mi as u64, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: Some(Arc::new(f.clone())) };
        let (ox, oy) = ((i as i32 % cols) * cw, (i as i32 / cols) * ch);
        let yaw = match *v { "front" => std::f32::consts::PI, "side" => std::f32::consts::FRAC_PI_2, "back" => 0.0, "left" => -std::f32::consts::FRAC_PI_2, "rear" => 0.65, _ => std::f32::consts::PI - 0.62 };
        let view = Quat::from_rotation_x(n("pitch", 0.10)) * Quat::from_rotation_y(yaw);
        if let Some(w) = o.get("loose") {
            let s = match *w { "arm_l" => Seat::ArmL, "arm_r" => Seat::ArmR, "leg_l" => Seat::LegL, "leg_r" => Seat::LegR, "torso" => Seat::Torso, _ => Seat::Head };
            let l = if s == Seat::Head { Lump::from(d.head) } else if let Some(l) = d.limb(s).copied() { if s == Seat::Torso && n("whole", 0.0) > 0.5 { d.take(s).expect("a body") } else { l.into() } } else { continue };
            let mut q = form::loose(&l);
            if o.contains_key("shut") {
                // (the hand that opens and shuts, so far closed in this picture)
                let k: f32 = o["shut"].split(',').nth(i).and_then(|x| x.parse().ok()).unwrap_or(0.0);
                let c = form::clenched(&l, &q);
                assert_eq!(c.len(), q.body.pos.len());
                for (a, b) in q.body.pos.iter_mut().zip(&c) { *a = (Vec3::from(*a) * (1.0 - k) + b.0 * k).into(); }
                for (a, b) in q.body.nrm.iter_mut().zip(&c) { *a = (Vec3::from(*a) * (1.0 - k) + b.1 * k).normalize_or(Vec3::Y).into(); }
            }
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
        if frames > 0 {
            let play = Turn { o: &o, make, shape_h: m.shape.h / 32.0 }.play(&mut an, &m.rest, mood, frames);
            let view = Quat::from_rotation_x(n("pitch", 0.22)) * Quat::from_rotation_y(yaw);
            let tall = n("tall", (m.shape.h / 32.0).max(0.9));
            let wall = n("wall", 0.0);
            for (k, (mats, face, pos, facing)) in play.iter().enumerate() {
                let (ox, oy) = (k as i32 * cw, i as i32 * ch);
                let mats: Vec<Affine3A> = mats.iter().map(|q| Affine3A::from_scale_rotation_translation(Vec3::ONE, Quat::from_rotation_y(*facing), *pos * 32.0) * *q).collect();
                let view = if n("follow", 0.0) > 0.5 { view * Quat::from_rotation_y(-*facing) } else { view };
                let mid = Vec3::new(pos.x, if n("throw", 0.0) > 0.5 { 0.5 } else { tall * 0.5 }, pos.z);
                let sc = ch as f32 * 0.84 / tall * n("zoom", 1.0);
                floor(&mut p, (ox, oy), (cw, ch), Vec3::new(pos.x, 0.0, pos.z), view, mid, sc, &|x, _| if wall != 0.0 && (x - wall) * wall.signum() > 0.0 { 1.0 } else { 0.0 });
                draw(&mut p, (ox, oy), (cw, ch), &m.body, &m.atlas, Some(&mats), view, mid, sc);
                draw(&mut p, (ox, oy), (cw, ch), &m.face, &paint(&m.look, face), Some(&mats), view, mid, sc);
            }
            continue;
        }
        let ground = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let run = n("speed", 0.0);
        let mut pos = Vec3::ZERO;
        for _ in 0..(n("secs", 1.6) * 60.0) as i32 {
            pos += Vec3::new(0.0, 0.0, -run) / 60.0;
            an.update(1.0 / 60.0, &Drive { pos, yaw: 0.0, vel: Vec3::new(0.0, 0.0, -run), stance: Stance::Stand, act: bloom_core::anim::Act::from_name(o.get("act").copied().unwrap_or("")), rate: 1.0, tgt: None, gaze: Some(pos + Vec3::new(0.0, m.shape.h / 32.0 * 0.9, -4.0)), mood, signs: Signs { light: 1.0, ..Default::default() }, talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.45, wind: Vec3::ZERO, hold: [0, 0], arm: None, view: None, reel: None, woe: Default::default(), make: Some(&make), ground: &ground });
        }
        let mut st: FaceState = an.face;
        if o.contains_key("lid") { st.lid = [n("lid", 1.0); 2]; }
        if let Some(w) = o.get("ruined") { for (e, w) in st.ruined.iter_mut().zip(w.split(',')) { *e = w.parse().unwrap_or(0.0); } }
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
