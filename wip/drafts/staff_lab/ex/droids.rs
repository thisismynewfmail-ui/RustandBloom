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
//!
//! Somebody who is held (`anim/held.rs`), as the ways of a scrap works have them: `hold=rail` in a frame on the Line, `hold=cup` a head on the chain, `hold=rack` a head on a shelf,
//! `hold=belt` on their back or on their side (`[lies=0]`), `hold=tray` sitting in a hoist, `hold=free` by the hips and nothing else. `[who=clementine,kestrel,prompt]` whoever it is, of any class, one under the other;
//! `[tries=Wrench]` what they do about it from the first picture on (the names of `Effort`), `[side=-1]` which way, `[takes=3]` for so many seconds; `[fight=0.5]`, or as much as goes with
//! what they feel. `[sees=1,0.4,-2]` what they have before their eyes, from the middle of their seat; `[warm=2,1,-3]` where the fire is; `[soon=1.5]` something comes in so many seconds; `[gate=1]` they have been called. `[again=1]` over and over, as often as they like, and
//! `[told=1]` says in numbers how far each of them goes.
//! `droids out.ppm hold=rail who=prompt,vesper,clementine,yellowback,gutterbrush tries=Own frames=10 span=4 mood=fear:0.4`
use bloom_core::anim::grasp::Measure;
use bloom_core::anim::habit::Habit;
use bloom_core::anim::held::Hold;
use bloom_core::anim::own::About;
use bloom_core::anim::reel::{Reel, Woe};
use bloom_core::anim::servo::Make;
use bloom_core::anim::{expr::Signs, Animator, Drive, Stance, Style};
use bloom_core::body::build::{build, PersonLook, PersonMesh};
use bloom_core::body::face::{paint, FaceState};
use bloom_core::body::mesh::Surf;
use bloom_core::body::shape::Condition;
use bloom_core::body::skeleton::{B, NB};
use bloom_core::body::wardrobe::{def, Garment, Outfit};
use bloom_core::color::Canvas;
use bloom_core::droid::{book, code, form, founder, Class, Droid, Gear, Go, Limb, Lump, Seat};
use bloom_core::life::med::Part;
use bloom_core::mood::Mood;
use bloom_core::rng::{hash01, Rng};
use bloom_mill::body::{Held, J};
use bloom_mill::ride::Swing;
use bloom_mill::station::hanger;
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

/// A bar of whatever has them, from one place to another, metres.
#[derive(Clone, Copy)]
struct Bar { a: Vec3, b: Vec3, thick: f32, c: [u8; 3] }
const IRON: [u8; 3] = [0x3A, 0x38, 0x36];
const BONE: [u8; 3] = [0xA8, 0x9C, 0x84];
fn bar(p: &mut Pic, at: (i32, i32), box_: (i32, i32), q: &Bar, view: Quat, mid: Vec3, scale: f32) {
    let mut s = Surf::default();
    let y = (q.b - q.a).normalize_or(Vec3::Y);
    let x = y.any_orthonormal_vector();
    let z = x.cross(y);
    let (half, long) = (q.thick * 0.5, (q.b - q.a).length() * 0.5);
    for (n, a, b, ha, hb, hn) in [(x, y, z, long, half, half), (-x, z, y, half, long, half), (z, x, y, half, long, half), (-z, y, x, long, half, half), (y, z, x, half, half, long), (-y, x, z, half, half, long)] {
        let k = s.pos.len() as u32;
        for (i, j) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            s.pos.push(((q.a + q.b) * 0.5 + n * hn + a * ha * i + b * hb * j).into());
            s.nrm.push(n.into());
            s.uv.push([0.0; 2]);
            s.col.push([q.c[0], q.c[1], q.c[2], 255]);
        }
        s.idx.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
    }
    let mut white = Canvas::new(1, 1);
    white.px[0] = [255; 4];
    draw(p, at, box_, &s, &white, None, view, mid, scale);
}

/// One moment of somebody who is held: their joints, in the world and in texels; their face; what has them; and what they are in the middle of.
struct Moment { mats: Vec<Affine3A>, face: FaceState, bars: Vec<Bar>, doing: String }
/// How far each of so many numbers goes, from its least to its most, and the fastest that any of them goes, a second.
#[derive(Default)]
struct Reach { lo: Vec<f32>, hi: Vec<f32>, was: Vec<f32>, fast: Vec<f32> }
impl Reach {
    fn see(&mut self, v: &[f32], dt: f32) {
        if self.lo.is_empty() { (self.lo, self.hi, self.was, self.fast) = (v.to_vec(), v.to_vec(), v.to_vec(), vec![0.0; v.len()]); }
        for (i, v) in v.iter().enumerate() { (self.lo[i], self.hi[i], self.fast[i], self.was[i]) = (self.lo[i].min(*v), self.hi[i].max(*v), self.fast[i].max((v - self.was[i]).abs() / dt), *v); }
    }
}
/// Forward, round to their right and down on their right: a turn in the words that clips have for it, degrees.
fn words(q: Quat) -> [f32; 3] {
    let (y, x, z) = q.to_euler(glam::EulerRot::YXZ);
    [-x.to_degrees(), -y.to_degrees(), -z.to_degrees()]
}

/// So high over the ground the rail is in these pictures, metres.
const RAIL: f32 = 2.62;
impl Turn<'_> {
    /// The same for whoever is held. What holds them does as it does in a works (`works_ways.rs` in the bridge): a frame swings with them, and gives where they pull at it.
    fn hangs(&self, how: &str, an: &mut Animator, rest: &bloom_core::body::skeleton::Rest, of: &Measure, mood: Mood, shots: usize) -> Vec<Moment> {
        let (warm, span) = (self.n("warm", 3.0), self.n("span", 4.0));
        let every = span / (shots.max(2) - 1) as f32;
        let when: Vec<f32> = self.o.get("when").map_or(vec![], |w| w.split(',').filter_map(|x| x.parse().ok()).collect());
        let dt = 1.0 / 60.0;
        let gate = self.n("gate", 0.0) > 0.5;
        let raw = self.o.get("fight").and_then(|v| v.parse().ok()).unwrap_or(match how {
            "rail" => ((0.10 + 0.55 * mood.fear + 0.75 * mood.anger + 0.35 * mood.pain) * if gate { 1.5 } else { 1.0 }).clamp(0.0, 1.0),
            "cup" => 0.25,
            _ => 0.15 + 0.6 * (mood.fear + mood.anger).clamp(0.0, 1.0),
        });
        let wants: Vec<&str> = self.o.get("tries").map_or(vec![], |v| v.split(',').collect());
        let (mut swing, mut out, mut t) = (Swing::default(), vec![], -warm);
        let (up, seed) = ((of.tall / 1.65 - 1.0) * 0.26, self.n("seed", 1.0) as u64);
        let mut begun = 0;
        let mut far = Reach::default();
        while out.len() < shots {
            // ---- they pull at a cuff, and throw their weight about: the frame goes with it, and the cuff gives a hand's breadth
            let tug = an.tug();
            // ---- what holds them, and how
            let (room, held, bars) = match how {
                "rail" => {
                    let along = Vec3::new(0.0, RAIL, -self.n("speed", 0.0) * t);
                    swing.step(dt, along, 0.0, 1.35, 0.38, tug.weight);
                    let clock = t + warm + (seed % 97) as f32;
                    let stir = |hz: f32, k: u64| bloom_mill::dice::stir(clock * hz, seed ^ k);
                    let lean = swing.lean();
                    let turn = Quat::from_rotation_y((stir(0.11, 9) * 7.0 - tug.turn).to_radians()) * Quat::from_rotation_x((lean[0] + stir(0.33, 0) * 1.6).to_radians()) * Quat::from_rotation_z((lean[1] + stir(0.27, 5) * 1.9).to_radians());
                    let frame = Affine3A::from_rotation_translation(turn, Vec3::NEG_Y * 0.32);
                    let on = |x: f32, y: f32, z: f32| frame.transform_point3(Vec3::new(x, y, z));
                    let give = |i: usize| Vec3::new(0.0, -0.055, -0.03) * tug.cuff[i];
                    let cuff = [0, 1].map(|i| on(if i == 0 { -0.38 } else { 0.38 }, -0.80, -0.06) + give(i));
                    let loops = [0, 1].map(|i| on(if i == 0 { -hanger::ANKLE } else { hanger::ANKLE }, -2.12, 0.10));
                    let held = Held {
                        seat: frame * Affine3A::from_translation(Vec3::Y * (0.32 - hanger::SEAT - up)),
                        pins: vec![(J::WristL, cuff[0], 1.0), (J::WristR, cuff[1], 1.0), (J::AnkleL, loops[0], 0.7), (J::AnkleR, loops[1], 0.7)],
                        fight: raw * 0.8,
                        lifts: 0.08,
                        ..Default::default()
                    };
                    let mut v = vec![Bar { a: Vec3::NEG_Y * 0.32, b: Vec3::ZERO, thick: 0.05, c: IRON }, Bar { a: on(-0.52, -0.22, 0.02), b: on(0.52, -0.22, 0.02), thick: 0.05, c: BONE }];
                    let spine = [on(0.0, -0.16, 0.10), on(0.0, -0.62, 0.23), on(0.0, -1.10, 0.23), on(0.0, -1.54, 0.19)];
                    v.extend(spine.windows(2).map(|w| Bar { a: w[0], b: w[1], thick: 0.05, c: BONE }));
                    for i in 0..2 {
                        let s = if i == 0 { -1.0f32 } else { 1.0 };
                        v.push(Bar { a: on(s * 0.475, -0.22, 0.02), b: cuff[i], thick: 0.018, c: IRON });
                        v.push(Bar { a: cuff[i] + Vec3::Y * 0.05, b: cuff[i] - Vec3::Y * 0.05, thick: 0.10, c: IRON });
                        v.push(Bar { a: on(s * 0.1, -1.52, 0.16), b: loops[i], thick: 0.014, c: IRON });
                    }
                    (Affine3A::from_translation(along), held, v)
                }
                "cup" => (Affine3A::from_translation(Vec3::Y * 0.4), Held { seat: Affine3A::from_quat(Quat::from_rotation_y(0.05 * (t * 0.7).sin()) * Quat::from_rotation_z(0.04 * (t * 1.9).sin())), neck: true, fight: raw, ..Default::default() }, vec![Bar { a: Vec3::NEG_Y * 0.10, b: Vec3::NEG_Y * 0.005, thick: 0.22, c: BONE }]),
                "belt" => (Affine3A::from_translation(Vec3::Y * 0.8), Held { seat: Habit::laid(self.n("lies", self.make.lies(hash01(seed, &[41]))), of.tall / 1.65), floor: Some(0.0), fight: raw, ..Default::default() }, vec![Bar { a: Vec3::new(0.0, -0.04, -1.1), b: Vec3::new(0.0, -0.04, 1.1), thick: 0.07, c: IRON }]),
                "tray" => (Affine3A::from_translation(Vec3::Y * 0.5), Held { seat: Affine3A::from_translation(Vec3::new(0.0, 0.10, 0.14)), floor: Some(0.0), pins: vec![(J::AnkleL, Vec3::new(-0.055, 0.08, -0.24), 0.8), (J::AnkleR, Vec3::new(0.055, 0.08, -0.24), 0.8)], fight: raw, ..Default::default() }, vec![Bar { a: Vec3::new(-0.4, -0.02, 0.0), b: Vec3::new(0.4, -0.02, 0.0), thick: 0.04, c: IRON }]),
                _ => (Affine3A::from_translation(Vec3::Y * 1.4), Held { fight: raw, ..Default::default() }, vec![]),
            };
            let eyes = self.v("sees").map(|g| g + Vec3::from(held.seat.translation));
            let held = Held { sees: eyes, ..held };
            // (there is somebody before them and somebody after them, and whoever looks on)
            let face = |z: f32| Some(room.transform_point3(Vec3::new(0.0, 0.8, z)) + Vec3::from(held.seat.translation));
            an.hears(About { you: eyes.map(|g| room.transform_point3(g)), next: [face(-2.4), face(2.4)], soon: (self.n("soon", 0.0) > 0.0).then(|| (self.n("soon", 0.0) - t, room.transform_point3(Vec3::new(1.4, -0.4, -1.8)))).filter(|s| s.0 > 0.0), work: None, warm: self.v("warm").map(|p| (p, 0.8)), voice: None });
            // (a head on a shelf is not held: it stands there as it was put)
            if how != "rack" { an.held_by(Some(Hold::of(&held, &room, an, of))); }
            let again = self.n("again", 0.0) > 0.5 && t - begun as f32 * self.n("takes", 4.0) >= 0.0;
            if t >= 0.0 && begun == 0 || again {
                if let Some(w) = wants.get(begun % wants.len().max(1)) { if !an.tries(w, self.n("side", 1.0), self.n("takes", 4.0)) { eprintln!("there is no such thing as {w}"); } }
                begun += 1;
            }
            let ground = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
            let gaze = eyes.map(|g| room.transform_point3(g)).or(self.v("gaze"));
            an.update(dt, &Drive {
                pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: if how == "rack" { Stance::Head } else { Stance::Held }, act: bloom_core::anim::Act::from_name(self.o.get("act").copied().unwrap_or("")), rate: 1.0, tgt: None, gaze, mood, signs: Signs { light: 1.0, ..Default::default() },
                talk: self.n("talk", 0.0), hurt: [0.0; 6], shock: 0.0, seat: 0.0, wind: Vec3::ZERO, hold: [0, 0], arm: None, view: None, reel: None, woe: Woe::default(), make: Some(&self.make), ground: &ground,
            });
            if t >= 0.0 {
                let r = |b: B| an.frames.rot(b);
                let (chest, hips, head) = (words(r(B::Pelvis).inverse() * r(B::Chest)), words(r(B::Pelvis)), words(r(B::Chest).inverse() * r(B::Head)));
                let hand = |b: B, f: B| [words(r(f).inverse() * r(b))[1], an.pose.rot[b.i()].to_axis_angle().1.to_degrees(), an.pose.rot[(if b == B::HandL { B::FingL } else { B::FingR }).i()].to_axis_angle().1.to_degrees()];
                let sway = an.node().map_or([0.0; 2], |n| { let u = n.transform_vector3(Vec3::Y); [u.z.asin().to_degrees(), u.x.asin().to_degrees()] });
                far.see(&[chest.as_slice(), &hips, &head, &hand(B::HandL, B::FArmL), &hand(B::HandR, B::FArmR), &sway, &[an.face.lid[0] * 100.0, an.face.open * 100.0, an.face.power * 100.0]].concat(), dt);
            }
            if t >= when.get(out.len()).copied().unwrap_or(every * out.len() as f32) - 1e-4 {
                let node = an.node().unwrap_or(Affine3A::IDENTITY);
                let node = Affine3A { translation: node.translation * 32.0, ..node };
                let bars = bars.into_iter().map(|b| Bar { a: room.transform_point3(b.a), b: room.transform_point3(b.b), ..b }).collect();
                out.push(Moment { mats: (0..NB).map(|b| node * an.frames.skin(rest, b)).collect(), face: an.face, bars, doing: an.doing() });
            }
            t += dt;
        }
        if self.n("told", 0.0) > 0.5 {
            let v: Vec<String> = ["chest", "hips", "head", "left", "right", "frame", "face"].iter().enumerate().map(|(k, n)| { let (a, b) = [(0, 3), (3, 6), (6, 9), (9, 12), (12, 15), (15, 17), (17, 20)][k]; format!("{n} {}", (a..b).map(|i| format!("{:.0}", far.hi[i] - far.lo[i])).collect::<Vec<_>>().join("/")) }).collect();
            println!("goes: {} | fastest, degrees a second: chest {:.0}, head {:.0}", v.join("  "), far.fast[..3].iter().fold(0.0f32, |a, b| a.max(*b)), far.fast[6..9].iter().fold(0.0f32, |a, b| a.max(*b)));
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

/// Whoever has a looking-glass for a face, and somebody before it.
fn worn(l: &bloom_core::body::face::FaceLook, st: &FaceState) -> Canvas {
    static THEM: std::sync::OnceLock<Option<PersonMesh>> = std::sync::OnceLock::new();
    let them = THEM.get_or_init(|| {
        let w = std::env::args().find_map(|a| a.strip_prefix("wears=").map(|w| w.to_string()))?;
        let (c, m) = book::by_id(&w)?;
        let mut r = Rng::new(11);
        let d = Droid::new(c, m, &mut r);
        let mut l = PersonLook::reference(d.model().build.person(1.0));
        l.outfit = Default::default();
        l.droid = Some(Arc::new(form::Figure::of(&d, code::Cast::plain(), 0.9)));
        Some(build(&l))
    });
    let Some(t) = them else { return paint(l, st) };
    let mood = std::env::args().any(|a| a == "afraid=1");
    let mut o = FaceState::default();
    if mood { o.lid = [1.25; 2]; o.furrow = [-0.9; 2]; o.brow = [0.6; 2]; o.open = 0.35; o.smile = -0.5; o.gaze = [[0.0, 0.1]; 2]; o.tears = 0.6; }
    bloom_core::droid::staff::worn(l, st, &t.look, &o, 1.0).unwrap_or_else(|| paint(l, st))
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
    let list: Vec<(Class, usize)> = match o.get("who") {
        Some(v) => v.split(',').flat_map(|w| match (book::by_id(w), w.split_once(':')) {
            (Some((c, i)), _) => vec![(c, i as usize)],
            // (`nandroid:3-7`, or all of them: `nandroid:`)
            (_, Some((c, n))) => { let c = Class::by_name(c).unwrap_or(class); let (a, b) = n.split_once('-').unwrap_or((n, n)); (a.parse().unwrap_or(0)..=b.parse().unwrap_or(book::models(c).len() - 1).min(book::models(c).len() - 1)).map(|i| (c, i)).collect() }
            _ => { eprintln!("nobody is called {w}"); vec![] }
        }).collect(),
        None => list.into_iter().map(|m| (class, m)).collect(),
    };
    let hold = o.get("hold").copied();
    let views: Vec<&str> = o.get("view").copied().unwrap_or("three").split(',').collect();
    let grades: Vec<u8> = o.get("grade").copied().unwrap_or("5").split(',').filter_map(|g| g.parse().ok()).collect();
    let (cw, ch) = o.get("cell").and_then(|c| c.split_once('x')).map_or(if o.contains_key("frames") { (190, 260) } else { (300, 420) }, |(a, b)| (a.parse().unwrap_or(300), b.parse().unwrap_or(420)));
    let shots: Vec<((Class, usize), u8, &str)> = list.iter().flat_map(|m| grades.iter().flat_map(|g| views.iter().map(|v| (*m, *g, *v)).collect::<Vec<_>>()).collect::<Vec<_>>()).collect();
    let frames = o.get("when").map_or(n("frames", 0.0) as usize, |w| w.split(',').count());
    let cols = if frames > 0 { frames as i32 } else { n("cols", (shots.len() as f32).min(5.0)).max(1.0) as i32 };
    let rows = if frames > 0 { shots.len() as i32 } else { (shots.len() as i32 + cols - 1) / cols };
    let mut p = Pic { w: cols * cw, h: rows * ch, px: vec![[0x70, 0x72, 0x64]; (cols * cw * rows * ch) as usize], z: vec![f32::MIN; (cols * cw * rows * ch) as usize] };
    let (mut tris, mut took) = (0, 0.0f32);
    for (i, ((class, mi), grade, v)) in shots.iter().enumerate() {
        let class = *class;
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
        if matches!(hold, Some("cup" | "rack")) { d.take(Seat::Torso); }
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
        { let k = n("coat", 0.0) as u8; if k > 0 { d.head.coat = k; for x in d.torso.iter_mut().chain(d.limbs.iter_mut().flatten()) { x.coat = k; } } }
        let f = form::Figure::of(&d, cast, 0.9);
        let dress = match d.model().art { book::Art::Nan(a) => a.dress, _ => 0x3A4A6A };
        let look = PersonLook { pheno: d.model().build.person(cast.size), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: o.get("wear").copied().or((class == Class::Nandroid && frames > 0).then_some("maiddress")).map(|w| dressed(w, dress)).unwrap_or_default(), seed: 7 + *mi as u64, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: Some(Arc::new(f.clone())) };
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
        if let (Some(how), true) = (hold, frames > 0) {
            let of = Measure::of(&m, &f);
            let play = Turn { o: &o, make: Make { held: true, ..make }, shape_h: m.shape.h / 32.0 }.hangs(how, &mut an, &m.rest, &of, mood, frames);
            let view = Quat::from_rotation_x(n("pitch", if how == "belt" { 0.5 } else { 0.04 })) * Quat::from_rotation_y(yaw);
            let (mid, tall) = match how { "rail" => (Vec3::new(0.0, RAIL - 1.62, 0.0), 2.25), "cup" | "rack" => (Vec3::new(0.0, if how == "cup" { 0.4 } else { 0.0 } + m.shape.h / 64.0, 0.0), m.shape.h / 32.0 * 1.35), "belt" => (Vec3::new(0.0, 0.9, 0.0), 1.9), "tray" => (Vec3::new(0.0, 1.0, 0.0), 1.5), _ => (Vec3::new(0.0, 1.45, 0.0), 2.1) };
            let sc = ch as f32 / n("tall", tall) * n("zoom", 1.0);
            for (k, q) in play.iter().enumerate() {
                let at = (k as i32 * cw, i as i32 * ch);
                let mid = mid + Vec3::Z * if n("speed", 0.0) != 0.0 { Vec3::from(q.mats[1].translation).z / 32.0 } else { 0.0 };
                for b in &q.bars { bar(&mut p, at, (cw, ch), b, view, mid, sc); }
                draw(&mut p, at, (cw, ch), &m.body, &m.atlas, Some(&q.mats), view, mid, sc);
                draw(&mut p, at, (cw, ch), &m.face, &worn(&m.look, &q.face), Some(&q.mats), view, mid, sc);
            }
            if n("says", 0.0) > 0.5 { println!("{}: {}", d.model().id, play.iter().map(|q| q.doing.as_str()).collect::<Vec<_>>().join(" | ")); }
            continue;
        }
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
                draw(&mut p, (ox, oy), (cw, ch), &m.face, &worn(&m.look, face), Some(&mats), view, mid, sc);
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
        let hy = an.frames.pos(B::Head) / 32.0;
        let (mid, sc) = match o.get("at").copied().unwrap_or("body") {
            "head" => (Vec3::new(0.0, hy.y + m.shape.head_h / 64.0 * 1.15, 0.0), ch as f32 / (m.shape.head_h / 32.0 * 2.15)),
            "hand" => (an.frames.pos(B::HandR) / 32.0, ch as f32 / 0.42),
            "foot" => (an.frames.pos(B::FootR) / 32.0, ch as f32 / 0.62),
            "chest" => (an.frames.pos(B::Chest) / 32.0, ch as f32 / 0.95),
            _ => (Vec3::new(0.0, tall * 0.53, 0.0), ch as f32 * 0.86 / n("tall", tall)),
        };
        let sc = sc * n("zoom", 1.0);
        draw(&mut p, (ox, oy), (cw, ch), &m.body, &m.atlas, Some(&mats), view, mid, sc);
        draw(&mut p, (ox, oy), (cw, ch), &m.face, &worn(&m.look, &st), Some(&mats), view, mid, sc);
    }
    let mut out = format!("P6 {} {} 255\n", p.w, p.h).into_bytes();
    out.extend(p.px.iter().flatten());
    std::fs::write(&a[1], out).expect("somewhere to write");
    println!("{} pictures, {} triangles each, {:.1} ms each to build", shots.len(), tris / shots.len().max(1), took / shots.len().max(1) as f32);
    for (i, ((c, m), g, v)) in shots.iter().enumerate() {
        println!("{},{}: {} grade {g} {v}", i as i32 % cols, i as i32 / cols, book::models(*c)[*m].id);
    }
}
