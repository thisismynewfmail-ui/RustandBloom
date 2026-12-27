//! How animals carry themselves.
//!
//! `Walker` is one body on the screen. Told twenty times a second where it is and what it is about, it
//! works out for every frame where each bone is. A foot that is down stays where it was put, on the
//! ground that is really there, until the body has gone on without it; how long a stride is for its
//! speed is what is measured on living ones (2.3 legs, times Froude's number to the 0.3), and out of
//! that come walk, trot and gallop by themselves.
//!
//! Nothing here decides anything: `life/beast.rs` does.

use crate::life::beast::{kind, Doing, Shape};
use crate::life::live::{wrap, yaw_of};
use crate::rng::hash01;
use crate::world::fauna::four::FourForm;
use crate::world::fauna::odd::*;
use crate::world::fauna::wing::BirdForm;
use crate::world::fauna::{Body, Form, Leg};
use glam::{Affine3A, Mat3, Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// Height of whatever a foot at this place comes down on, looked for near the height given.
pub type Ground<'a> = &'a mut dyn FnMut(Vec3) -> f32;

#[derive(Clone, Copy, Debug, Default)]
struct Foot {
    /// in the world
    at: Vec3,
    from: Vec3,
    /// 1 down, below that part of the way through a step
    t: f32,
    secs: f32,
    /// has been down since it last stepped
    armed: bool,
}

/// Something that goes to where it is wanted, not at once.
#[derive(Clone, Copy, Debug, Default)]
struct Ease(f32);
impl Ease {
    fn to(&mut self, goal: f32, rate: f32, dt: f32) -> f32 {
        self.0 += (goal - self.0) * (1.0 - (-rate * dt).exp());
        self.0
    }
}

#[derive(Default)]
pub struct Walker {
    /// one for every bone: from the body at rest, in texels, to the world about `pos`, in metres
    pub m: Vec<Affine3A>,
    /// where feet came down since last asked, and how hard
    pub steps: Vec<(Vec3, f32)>,
    feet: Vec<Foot>,
    phase: f32,
    off: [f32; 8],
    started: bool,
    y: f32,
    pitch: Ease,
    lie: Ease,
    sit: Ease,
    low: Ease,
    neck: Ease,
    dip: Ease,
    head: Ease,
    turn: Ease,
    nod: Ease,
    ears: Ease,
    tail: Ease,
    jaw: Ease,
    curl: Ease,
    swim: Ease,
    fold: Ease,
    beat: f32,
    effort: Ease,
    bank: Ease,
    rate: Ease,
    fall: f32,
    was: f32,
    look: Vec3,
    /// where the head of something long has been
    trail: Vec<Vec3>,
    gone: f32,
    spread: Ease,
    up: Ease,
    last: Vec<Vec3>,
}

/// A frame out of a direction and a hint which way it gives.
fn frame(d: Vec3, b: Vec3) -> Mat3 {
    let x = d.normalize_or(Vec3::NEG_Y);
    let y = (b - x * b.dot(x)).normalize_or(x.any_orthonormal_vector());
    Mat3::from_cols(x, y, x.cross(y))
}

struct Limb {
    up: Mat3,
    low: Mat3,
    mid: Vec3,
    end: Vec3,
}
/// Two bones from `a` as near to `to` as they reach, giving toward `bend`; `ru`, `rl` and `rb` are how
/// they lie at rest.
fn two(a: Vec3, to: Vec3, bend: Vec3, ru: Vec3, rl: Vec3, rb: Vec3) -> Limb {
    let (l1, l2) = (ru.length(), rl.length());
    let d = to - a;
    let dist = d.length().clamp((l1 - l2).abs() + 0.04 * l1, (l1 + l2) * 0.999);
    let dir = d.normalize_or(Vec3::NEG_Y);
    let ca = ((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist)).clamp(-1.0, 1.0);
    let b = (bend - dir * bend.dot(dir)).normalize_or(dir.any_orthonormal_vector());
    let mid = a + (dir * ca + b * (1.0 - ca * ca).sqrt()) * l1;
    let end = a + dir * dist;
    Limb { up: frame(mid - a, b) * frame(ru, rb).transpose(), low: frame(end - mid, b) * frame(rl, rb).transpose(), mid, end }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn rx(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
fn ry(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
fn rz(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}

/// What a frame is made of.
struct Now<'a> {
    b: &'a Body,
    s: &'a Shape,
    pos: Vec3,
    yaw: f32,
    dt: f32,
    time: f32,
    /// metres to a texel
    k: f32,
    speed: f32,
    id: f32,
}

impl Walker {
    /// Stand a bone where its parent has it, turned by `q` about its own joint, `s` as large, moved by `t` texels.
    fn hang(&mut self, b: &Body, i: u8, q: Quat, s: Vec3, t: Vec3) {
        let k = &b.cut.bones[i as usize];
        let up = self.m[k.up as usize];
        self.m[i as usize] = up * Affine3A::from_scale_rotation_translation(s, q, k.at + t) * Affine3A::from_translation(-k.at);
    }
    fn turn(&mut self, b: &Body, i: u8, q: Quat) {
        self.hang(b, i, q, Vec3::ONE, Vec3::ZERO);
    }
    /// Set a bone down in the world: where its joint is, how it lies, how large.
    fn set(&mut self, b: &Body, i: u8, at: Vec3, r: Mat3, k: f32) {
        self.m[i as usize] = Affine3A::from_mat3_translation(r * k, at) * Affine3A::from_translation(-b.cut.bones[i as usize].at);
    }

    /// The next frame. `pos` and `yaw` are where the simulation has it by now.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, b: &Body, s: &Shape, pos: Vec3, yaw: f32, look: Vec3, dt: f32, time: f32, ground: Ground) {
        let n = b.cut.bones.len();
        if self.m.len() != n {
            self.m = vec![Affine3A::IDENTITY; n];
        }
        let first = !self.started;
        if first {
            self.started = true;
            (self.y, self.was, self.look) = (pos.y, yaw, look);
            self.fold.0 = if s.air { 0.0 } else { 1.0 };
            self.fall = if s.doing == Doing::Dead { 1.0 } else { 0.0 };
            self.phase = hash01(s.id as u64, &[1]);
            self.beat = self.phase;
        }
        if (pos.y - self.y).abs() > 4.0 {
            self.y = pos.y;
        }
        let dt = dt.clamp(1e-4, 0.2);
        self.look += (look - self.look) * (1.0 - (-dt * 7.0).exp());
        let dead = s.doing == Doing::Dead;
        self.fall = (self.fall + if dead { dt * 1.15 } else { -dt * 3.0 }).clamp(0.0, 1.0);
        let turned = wrap(yaw - self.was) / dt;
        self.was = yaw;
        self.rate.to(turned.clamp(-6.0, 6.0), 6.0, dt);
        let n = Now { b, s, pos, yaw, dt, time, k: s.size / 32.0, speed: Vec3::new(s.vel.x, 0.0, s.vel.z).length(), id: (s.id % 997) as f32 };
        match &b.form {
            Form::Four(f) => self.four(&n, f, ground),
            Form::Bird(f) => self.bird(&n, f, ground),
            Form::Fish(f) => self.fish(&n, f, ground),
            Form::Snake(f) => self.snake(&n, f, ground),
            Form::Bug(f) => self.bug(&n, f, ground),
            Form::Swarm(f) => self.swarm(&n, f, ground),
            Form::Jelly(f) => self.jelly(&n, f),
            Form::Snail(f) => self.snail(&n, f, ground),
        }
    }

    // ------------------------------------------------------------- feet

    /// Move the feet: each stays down until its turn comes. `home` is where each would stand under the
    /// body as it is now, `tall` the height of the hips, `duty` the part of a stride a foot is down.
    fn feet(&mut self, n: &Now, home: &[Vec3], tall: f32, duty: f32, off: &[f32], raise: f32, ground: Ground) {
        let c = home.len();
        if self.feet.len() != c {
            self.feet = home.iter().map(|h| { let y = ground(*h); Foot { at: Vec3::new(h.x, y, h.z), t: 1.0, secs: 0.2, armed: true, ..Default::default() } }).collect();
            self.off[..c.min(8)].copy_from_slice(&off[..c.min(8)]);
        }
        let v = Vec3::new(n.s.vel.x, 0.0, n.s.vel.z);
        let fr = n.speed * n.speed / (9.81 * tall).max(0.01);
        let stride = (2.3 * tall * fr.max(0.012).powf(0.30)).max(tall * 0.5);
        let period = (stride / n.speed.max(0.05)).min(3.0);
        let going = n.speed > 0.12;
        if going {
            self.phase = (self.phase + n.dt / period).rem_euclid(1.0);
        }
        for i in 0..c.min(8) {
            let d = (off[i] - self.off[i] + 0.5).rem_euclid(1.0) - 0.5;
            self.off[i] = (self.off[i] + d * (n.dt * 4.0).min(1.0)).rem_euclid(1.0);
        }
        let mut moving = self.feet.iter().filter(|f| f.t < 1.0).count();
        for i in 0..c {
            let h = home[i];
            let ph = (self.phase - self.off[i.min(7)]).rem_euclid(1.0);
            let sore = n.s.limp as usize == i + 1;
            let duty = if sore { duty * 0.55 } else { duty };
            let mut f = self.feet[i];
            let flat = |a: Vec3, b: Vec3| (a.x - b.x).hypot(a.z - b.z);
            if flat(f.at, h) > tall * 2.4 + 0.4 {
                // it has been picked up and put somewhere else
                f = Foot { at: Vec3::new(h.x, ground(h), h.z), t: 1.0, secs: 0.2, armed: true, from: h };
            }
            if ph < duty {
                f.armed = true;
            }
            if f.t >= 1.0 {
                let far = flat(f.at, h);
                let go = if going { ph >= duty && f.armed || far > tall * 0.95 } else { far > tall * (0.10 + 0.03 * i as f32) && moving < c.div_ceil(4).max(1) || far > tall * 0.5 };
                if go {
                    (f.from, f.t, f.armed) = (f.at, 0.0, false);
                    f.secs = if going { ((1.0 - duty) * period).clamp(0.07, 0.55) } else { 0.30 };
                    moving += 1;
                }
            }
            if f.t < 1.0 {
                f.t = (f.t + n.dt / f.secs).min(1.0);
                // where the body will have it by then, and half a stance ahead of that
                let ahead = if going { (1.0 - f.t) * f.secs + duty * period * 0.5 } else { 0.0 };
                let mut to = h + v * ahead;
                to.y = ground(Vec3::new(to.x, n.pos.y + 0.3, to.z));
                let e = smooth(f.t);
                f.at = f.from.lerp(to, e) + Vec3::Y * (f.t * PI).sin() * tall * raise * if sore { 0.5 } else { 1.0 };
                if f.t >= 1.0 {
                    f.at = to;
                    self.steps.push((to, tall));
                }
            }
            self.feet[i] = f;
        }
    }

    // ------------------------------------------------------------- four legs

    fn four(&mut self, n: &Now, f: &FourForm, ground: Ground) {
        let (b, s, dt, t) = (n.b, n.s, n.dt, n.time);
        let q = kind(s.kind);
        let fall = self.fall;
        let awake = 1.0 - smooth(fall * 2.0);
        let grown = s.age;
        // the young are all legs and head
        let (kb, kl) = (n.k * lerp(0.88, 1.0, grown), n.k * lerp(1.14, 1.0, grown));
        let hip_y = f.legs[2].hip.y * kl;
        let facing = ry(n.yaw);
        let fwd = facing * Vec3::NEG_Z;
        let fr = n.speed * n.speed / (9.81 * hip_y.max(0.05));
        let run = smooth((fr - 1.6) / 2.4);
        let going = smooth(n.speed / 0.4);
        let small = hip_y < 0.42;
        let air = !s.air && s.vel.y.abs() > 2.6;
        // ---- what it is about
        let d = s.doing;
        let lies = matches!(d, Doing::Lie | Doing::Sleep);
        let lie = self.lie.to(if lies && !dead(s) { 1.0 } else { 0.0 }, 2.2, dt);
        let curls = d == Doing::Sleep && q.size[1] < 1.3 && f.splay == 0.0 && !f.shell;
        let curl = self.curl.to(if curls { 1.0 } else { 0.0 }, 1.6, dt);
        let swim = self.swim.to(if s.water > 0.45 && !dead(s) { 1.0 } else { 0.0 }, 5.0, dt);
        let up_sits = matches!(d, Doing::Alert | Doing::Groom) && small && n.speed < 0.3 && f.splay == 0.0;
        let sit = self.sit.to(if d == Doing::Scratch { 0.5 } else if up_sits { if q.size[1] < 0.55 { 1.0 } else { 0.7 } } else { 0.0 }, 5.0, dt) * (1.0 - swim);
        let low = self.low.to(if d == Doing::Stalk { 0.30 } else if d == Doing::Rut { 0.06 } else if s.alarm > 0.5 && n.speed < 0.3 { 0.08 } else { 0.0 }, 5.0, dt);
        let feeds = matches!(d, Doing::Graze | Doing::Drink | Doing::Eat | Doing::Dig) && lie < 0.5;
        let down = self.neck.to(if feeds { 1.0 } else { 0.0 }, if feeds { 2.6 } else { 4.5 }, dt) * (1.0 - swim) * awake;
        // ---- legs: walk in fours, trot on the diagonal, gallop hind and front
        let (duty, off) = if f.splay > 0.3 {
            (0.60, [0.0, 0.5, 0.5, 0.0])
        } else if fr < 0.45 {
            (lerp(0.68, 0.60, fr / 0.45), [0.25, 0.75, 0.0, 0.5])
        } else if fr < 2.2 && f.flex < 0.95 {
            (lerp(0.52, 0.42, (fr - 0.45) / 1.75), [0.0, 0.5, 0.5, 0.0])
        } else {
            (lerp(0.40, 0.24, smooth((fr - 2.2) / 6.0)), if f.flex >= 0.95 { [0.46, 0.56, 0.0, 0.06] } else { [0.42, 0.58, 0.0, 0.14] })
        };
        let home: Vec<Vec3> = f.legs.iter().map(|l| n.pos + facing * (Vec3::new(l.ankle.x * (1.0 + 0.25 * lie), 0.0, l.ankle.z) * kb)).collect();
        if swim < 0.5 && fall < 0.35 && !air {
            self.feet(n, &home, hip_y, duty, &off, lerp(0.16, 0.26, run), ground);
        }
        // ---- the trunk hangs between them
        let foot = |i: usize, w: &Walker| w.feet.get(i).map_or(n.pos.y, |f| if f.t < 1.0 { f.from.y.min(f.at.y) } else { f.at.y });
        let (hf, hh) = ((foot(0, self) + foot(1, self)) * 0.5, (foot(2, self) + foot(3, self)) * 0.5);
        let wheel = ((f.legs[2].ankle.z - f.legs[0].ankle.z) * kb).max(0.02);
        let held = swim < 0.5 && !air && (n.pos.y - (hf + hh) * 0.5).abs() < hip_y.max(0.5) * 1.3;
        let floor = if held { (hf + hh) * 0.5 } else { n.pos.y };
        self.y += (floor - self.y) * (1.0 - (-dt * if held { 9.0 } else { 26.0 }).exp());
        let slope = self.pitch.to(if held { ((hf - hh) / wheel).atan().clamp(-0.6, 0.6) } else if air { (s.vel.y * 0.10).clamp(-0.5, 0.5) } else { 0.0 }, 8.0, dt);
        let a = self.phase * TAU;
        // (what goes on its elbows does not leave the ground)
        let spry = if f.splay > 0.3 { 0.2 } else { 1.0 };
        let bob = going * (if fr < 0.45 { (a * 2.0).cos() * -0.012 } else { (a * 2.0).sin() * 0.022 } * (1.0 - run) + (a + 1.2).sin() * 0.055 * run * f.flex.max(0.4) * spry) * hip_y;
        let sore = if s.limp > 0 && going > 0.5 { let i = s.limp as usize - 1; let p = (self.phase - self.off[i]).rem_euclid(1.0); if p < duty { -1.0 } else { 0.3 } } else { 0.0 };
        let breath = (t * lerp(1.5, 3.4, (n.speed / q.run.max(1.0)).min(1.0)) + n.id).sin();
        let gait_pitch = (a + 0.6).sin() * 0.10 * run * f.flex.max(0.35) * going * spry;
        // how far the shoulders come down to feed, as a lean
        let dip = self.dip.to(if feeds { f.graze[1] * kb } else { 0.0 }, 3.0, dt);
        let lean = -(dip / wheel).min(0.6).atan() * 0.8;
        // on its haunches, or up on them
        let upright = if up_sits && q.size[1] < 0.55 { 1.05 } else { 0.62 };
        let legs_h = f.belly * kl;
        let sink = lie * (legs_h - f.girth * kb * 0.06) + low * legs_h + dip * 0.42 + sit * legs_h * 0.42;
        let buckle = smooth(fall / 0.40) * legs_h * 0.9;
        let shake = if d == Doing::Shake { (t * 46.0).sin() * 0.16 } else { 0.0 };
        // it goes down on one side
        let over = smooth((fall - 0.22) / 0.62);
        let side = if s.id % 2 == 0 { 1.0 } else { -1.0 };
        let pitch = (slope + gait_pitch + lean + sit * upright - s.strike * 0.10 + sore * 0.02) * (1.0 - over);
        let roll = shake + side * over * PI * 0.5 * 0.97 - self.rate.0 * (n.speed / 60.0).min(0.10);
        let pivot = Vec3::new(0.0, b.cut.bones[0].at.y, if sit > 0.05 { f.legs[2].hip.z * sit } else { 0.0 });
        let stood = Vec3::new(0.0, f.legs[2].hip.y * (kl - kb), 0.0);
        let bed = f.girth * kb * 0.94;
        let height = lerp(pivot.y * kb + stood.y + bob - sink - buckle, bed, over);
        let rel = self.y - n.pos.y;
        let sunk = swim * (pivot.y * kb * 0.55 - (t * 2.1 + n.id).sin() * 0.02);
        let mid = Vec3::new(0.0, height + rel - sunk, 0.0) + facing * Vec3::new(0.0, 0.0, pivot.z * kb) + fwd * s.strike * 0.10 * hip_y;
        self.m[0] = Affine3A::from_scale_rotation_translation(Vec3::splat(kb), facing * rz(roll) * rx(pitch), mid) * Affine3A::from_translation(-pivot);
        // ---- the back: it bends at the gallop, and to the side on a turn
        let flex = (a + 0.4).sin() * 0.30 * run * f.flex * going + lie * 0.05;
        let bend = self.rate.0.clamp(-3.0, 3.0) * 0.07 * (1.0 + f.splay) + curl * 0.75 * side + if f.splay > 0.3 { (a).sin() * 0.16 * going } else { 0.0 } + if swim > 0.3 && f.splay > 0.3 { (t * 3.0 + n.id).sin() * 0.14 } else { 0.0 };
        let puff = Vec3::new(1.0 + 0.012 * breath, 1.0 + 0.008 * breath, 1.0) * lerp(1.0, 1.0, grown);
        self.hang(b, f.chest, ry(bend) * rx(-flex * 0.5), puff, Vec3::ZERO);
        self.hang(b, f.hips, ry(-bend) * rx(flex), Vec3::new(1.0 + 0.010 * breath * (1.0 - run), 1.0, 1.0), Vec3::ZERO);
        // ---- neck and head
        let from = Vec3::new(0.0, f.back * kb * 1.1, 0.0);
        let to = facing.inverse() * (self.look - n.pos - from);
        let seen = to.length() > 0.2;
        let want = if seen { wrap(yaw_of(to)) } else { 0.0 };
        let reach = if feeds { 0.35 } else { 1.0 } * (1.0 - curl) * awake;
        let hy = self.turn.to(want.clamp(-1.5, 1.5) * reach, 5.0, dt);
        let hp = self.nod.to(if seen { (to.y / to.length()).clamp(-0.9, 0.9).asin() * 0.8 * reach } else { 0.0 }, 5.0, dt);
        let howl = if d == Doing::Howl { 1.0 } else { 0.0 };
        let proud = match d { Doing::Alert => 0.24, Doing::Browse => 0.18, Doing::Stalk => -0.34, Doing::Rut => -0.50, _ => 0.0 } + howl * 0.7 - run * 0.10 + s.alarm * 0.10 - if s.limp > 0 { 0.12 } else { 0.0 } + sore * if s.limp < 3 { -0.10 } else { 0.05 } + swim * 0.25;
        let raise = self.head.to(proud, 4.0, dt);
        let nod = going * (a * 2.0 + 0.5).sin() * 0.035 * (1.0 - run) + run * (a + 2.2).sin() * 0.07;
        let chew = (t * 7.0 + n.id).sin();
        let tug = if d == Doing::Eat { (t * 5.3 + n.id).sin().max(0.0) * 0.14 } else { 0.0 };
        let g = -f.graze[0] * down;
        let limp_neck = smooth((fall - 0.3) * 1.8);
        let hang = Vec3::new(limp_neck * 0.10, side * -0.26 * limp_neck, 0.0);
        let pose = |y: f32, p: f32| ry(y * (1.0 - limp_neck) + hang.y) * rx(p * (1.0 - limp_neck) - hang.x);
        let curl_y = curl * side * 0.62;
        self.turn(b, f.neck[0], pose(hy * 0.34 - curl_y, g * 0.55 + raise * 0.55 + nod - pitch * 0.45 + tug - lie * 0.10 + hp * 0.20));
        self.turn(b, f.neck[1], pose(hy * 0.30 - curl_y, g * 0.45 + raise * 0.30 + nod * 0.5 - pitch * 0.25 - curl * 0.3 + hp * 0.15));
        // with the neck down the face hangs straight, and with the neck up it still looks ahead
        let face = -(g * 0.82) * down.min(1.0) + (f.droop - 0.9).min(0.0) * down * if f.graze[0] > 1.2 { 0.5 } else { 0.2 };
        self.hang(b, f.head, pose(hy * 0.36 - curl_y * 0.7, hp * 0.65 - raise * 0.55 * (1.0 - howl) + face - pitch * 0.30 + if feeds { chew * 0.02 } else { 0.0 } - s.strike * 0.25), Vec3::splat(lerp(1.42, 1.0, grown)), Vec3::ZERO);
        let gape = match d { Doing::Eat => 0.10 + 0.22 * chew.max(0.0), Doing::Graze | Doing::Browse => 0.05 + 0.05 * chew, Doing::Drink => 0.06, Doing::Howl => 0.32, _ => 0.0 } + s.voice * 0.36 + s.strike * 0.55 + if q.diet == crate::life::beast::Diet::Meat && n.speed > q.walk * 1.8 { 0.14 + 0.05 * breath } else { 0.0 } + smooth(fall) * 0.12;
        let j = self.jaw.to(gape, 22.0, dt);
        self.turn(b, f.jaw, rx(-j));
        let shut = if d == Doing::Sleep { 1.0 } else if dead(s) { 0.55 * smooth(fall) } else { blink(n) };
        self.hang(b, f.lids, Quat::IDENTITY, Vec3::splat(if shut > 0.02 { 1.0 } else { 0.0 }), Vec3::ZERO);
        // ---- ears, horns, manes
        let keen = self.ears.to(match d { Doing::Alert | Doing::Stalk => 1.0, Doing::Rut => -1.0, Doing::Sleep => -0.3, _ => if s.alarm > 0.55 && n.speed > q.walk * 1.5 || s.strike > 0.1 { -1.0 } else { 0.0 } }, 7.0, dt);
        for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
            let flick = if hash01(s.id as u64, &[(t * 1.3) as i64, i as i64, 5]) < 0.10 { ((t * 1.3).fract() * TAU * 2.0).sin() * 0.5 } else { 0.0 };
            if f.trunk.is_empty() {
                self.turn(b, f.ears[i], ry(x * (keen.max(0.0) * -0.35 + flick)) * rx(keen.min(0.0) * -0.9 * 1.0 + keen.max(0.0) * 0.18) * rz(x * keen.min(0.0) * 0.35));
            } else {
                // a fan, for heat and for being looked at
                let fan = (t * 1.1 + n.id).sin() * 0.16 + 0.10 + keen.max(0.0) * 0.8 + s.alarm * 0.4;
                self.turn(b, f.ears[i], ry(-x * fan));
            }
        }
        self.hang(b, f.horn, Quat::IDENTITY, Vec3::splat(s.horn.max(0.0)), Vec3::ZERO);
        self.hang(b, f.mane, Quat::IDENTITY, Vec3::ONE, Vec3::ZERO);
        self.trunk(n, f, down, awake);
        self.tail(n, f, run, curl * side, awake);
        // ---- limbs, last, for they hold on to the ground
        for (i, l) in f.legs.iter().enumerate() {
            self.limb(n, l, i, LimbDo { kl, lie, swim, air, fall, facing, scratch: d == Doing::Scratch && i == 2 + (s.id % 2) as usize, paw: matches!(d, Doing::Rut | Doing::Dig) && i == (s.id % 2) as usize || d == Doing::Dig && i < 2, sit, splay: f.splay, upright: up_sits }, f);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn limb(&mut self, n: &Now, l: &Leg, i: usize, w: LimbDo, f: &FourForm) {
        let (b, s, t) = (n.b, n.s, n.time);
        let hip = Vec3::from(self.m[l.root as usize].transform_point3(l.hip));
        let (ru, rl) = ((l.knee - l.hip) * w.kl, (l.ankle - l.knee) * w.kl);
        let long = ru.length() + rl.length();
        let fwd = w.facing * Vec3::NEG_Z;
        let right = w.facing * Vec3::X;
        let bend = w.facing * l.bend;
        let root = Mat3::from_quat(self.m[l.root as usize].to_scale_rotation_translation().1);
        let limp = smooth((w.fall - 0.18) * 1.7);
        let ankle = l.ankle.y * w.kl;
        let mut to = self.feet.get(i).map_or(hip - Vec3::Y * long * 0.9, |f| f.at - n.pos) + Vec3::Y * ankle;
        let mut foot = w.facing;
        let mut give = bend;
        if let Some(p) = self.feet.get(i).filter(|p| p.t < 1.0) {
            // the toe trails as it is picked up and reaches as it comes down
            foot = w.facing * rx(-(p.t * PI).sin() * 0.9 * (1.0 - p.t));
        }
        if w.air || w.swim > 0.4 {
            // off the ground there is nothing to hold on to
            let p = if w.swim > 0.4 { (t * 5.0 + i as f32 * 1.6 + n.id).sin() * 0.30 } else if s.vel.y > 0.0 { if l.front { 0.35 } else { -0.45 } } else if l.front { 0.45 } else { 0.10 };
            let c = if w.swim > 0.4 { 0.78 } else { 0.72 };
            to = hip + (Vec3::NEG_Y * c + fwd * p * 0.8 + if w.splay > 0.3 { right * l.side * 0.5 } else { Vec3::ZERO }) * long;
            foot = w.facing * rx(-0.5);
            if let Some(p) = self.feet.get_mut(i) {
                (p.at, p.t, p.armed) = (to + n.pos, 1.0, true);
            }
        }
        if w.lie > 0.02 && w.splay < 0.3 {
            // folded under, hoof by elbow
            let bed = hip + if l.front { fwd * long * 0.16 + right * l.side * long * 0.03 } else { fwd * long * 0.34 + right * l.side * long * 0.16 };
            let bed = Vec3::new(bed.x, self.y - n.pos.y + ankle * 0.8, bed.z);
            to = to.lerp(bed, smooth(w.lie));
            give = bend.lerp(if l.front { fwd + right * l.side * 0.3 } else { -fwd * 0.6 + right * l.side * 0.7 }, w.lie);
        }
        if w.upright && l.front && w.sit > 0.3 {
            // hands on the chest
            to = to.lerp(hip + fwd * long * 0.42 - Vec3::Y * long * 0.40, smooth(w.sit * 1.2));
            foot = w.facing * rx(-0.9);
        }
        if w.scratch {
            let ear = Vec3::from(self.m[f.neck[1] as usize].transform_point3(b.cut.bones[f.neck[1] as usize].at));
            to = to.lerp(ear + right * l.side * 0.08 + Vec3::Y * (t * 34.0).sin() * 0.05, 0.82);
            give = right * l.side + Vec3::Y * 0.4;
        } else if w.paw {
            let k = (t * if s.doing == Doing::Dig { 9.0 } else { 3.2 } + i as f32 * PI).sin();
            to += fwd * k * long * 0.18 + Vec3::Y * k.max(0.0) * long * 0.10;
        }
        if limp > 0.0 {
            // whichever way it fell they lie as they please
            let j = |k: i64| hash01(s.id as u64, &[k, i as i64]) - 0.5;
            let d = root * (Vec3::new(0.0, -1.0, 0.0) + Vec3::NEG_Z * (if l.front { 0.42 } else { -0.30 } + j(1) * 0.5) + Vec3::X * j(2) * 0.10);
            let mut p = hip + d.normalize() * long * (0.88 + 0.08 * j(3));
            p.y = p.y.max(self.y - n.pos.y + ankle * 0.4);
            to = to.lerp(p, limp);
            give = give.lerp(root * l.bend, limp);
            foot = foot.slerp(Quat::from_mat3(&root), limp);
        }
        let q = two(hip, to, give, ru, rl, l.bend);
        self.set(b, l.up, hip, q.up, w.kl);
        self.set(b, l.low, q.mid, q.low, w.kl);
        let reach = (to - q.end).length();
        let foot = if reach > long * 0.05 { Quat::from_mat3(&(q.low * frame(l.ankle - l.knee, l.bend) * frame(Vec3::NEG_Y, l.bend).transpose())) } else { foot };
        self.set(b, l.foot, q.end, Mat3::from_quat(foot), w.kl);
    }

    /// An elephant's nose: down by itself, to the ground for grass, up in alarm.
    fn trunk(&mut self, n: &Now, f: &FourForm, down: f32, awake: f32) {
        let c = f.trunk.len();
        for (i, k) in f.trunk.iter().enumerate() {
            let x = i as f32 / c as f32;
            let sway = (n.time * 0.9 + n.id - x * 1.8).sin();
            let curl = (n.time * 0.45 + n.id).sin().max(0.0);
            let up = n.s.alarm * 0.55 + n.s.voice * 0.7;
            let bend = if down > 0.3 { lerp(0.10, -0.55 * curl, x) } else { 0.05 - 0.13 * x } * awake + up * lerp(0.9, 0.5, x) * awake;
            self.turn(n.b, *k, rz(sway * 0.07 * awake) * rx(bend + 0.03 * sway));
        }
    }

    fn tail(&mut self, n: &Now, f: &FourForm, run: f32, curl: f32, awake: f32) {
        use crate::life::beast::*;
        let (s, t) = (n.s, n.time);
        let fear = s.alarm;
        // below nought is up
        let (hold, wag) = match s.kind {
            DEER | GAZELLE | RABBIT | HARE | CHAMOIS | IBEX | GOAT => (-1.7 * smooth(fear * 1.6 - 0.3), 0.10),
            DOG => (if matches!(s.urge, Urge::Heel(_)) { -1.0 } else { -0.5 } + fear * 1.2, if matches!(s.urge, Urge::Heel(_)) { 0.6 } else { 0.15 }),
            CAT | LYNX => (-1.0 + run * 0.8 - fear * 0.4, 0.22),
            WOLF | JACKAL | FOX | RASPER => (-0.30 * run - if s.doing == Doing::Alert { 0.5 } else { 0.0 } + 0.4 * fear, 0.10),
            SQUIRREL => (-1.9 + run * 1.5, 0.10),
            HORSE | TARPAN | ZEBRA => (-0.5 * run, 0.16),
            COW | BUFFALO | BISON | GIRAFFE | LION | ELEPHANT | MAMMOTH | ORYX | CAMEL => (-0.35 * run - if s.kind == BISON { fear * 1.2 } else { 0.0 }, 0.26),
            SNOW_LEOPARD | LEOPARD | TIGER => (-0.28 - 0.25 * run, 0.20),
            PIG | BOAR | CYST_SOW => (-0.9 * fear, 0.3),
            _ => (0.0, 0.08),
        };
        let up = self.tail.to(hold, 5.0, n.dt) * awake;
        let fast = if s.kind == DOG && wag > 0.4 { 13.0 } else { 1.7 };
        // swished at flies, by whoever has something to do it with
        let fly = if hash01(s.id as u64, &[(t * 0.5) as i64, 9]) < 0.35 { ((t * 0.5).fract() * TAU * 2.0).sin() * wag * 1.8 } else { 0.0 };
        let w = ((t * fast + n.id).sin() * wag + fly) * awake;
        let lag = -self.rate.0 * 0.10;
        let wave = if f.splay > 0.3 { (self.phase * TAU).sin() * 0.20 * smooth(n.speed / 0.3) + self.swim.0 * (t * 4.6 + n.id).sin() * 0.34 } else { 0.0 };
        for (i, k) in f.tail.iter().enumerate() {
            let x = i as f32;
            let late = if f.splay > 0.3 { (self.phase * TAU - x * 0.9).sin() * 0.22 * smooth(n.speed / 0.3) + self.swim.0 * (t * 4.6 + n.id - x * 0.9).sin() * 0.36 } else { w * (0.5 + 0.35 * x) };
            let _ = wave;
            let lift = if s.kind == SQUIRREL { up * [0.55, 0.15, -0.55][i] } else { up * [0.62, 0.30, 0.12][i] };
            self.turn(n.b, *k, ry(late + lag + curl * 0.7) * rx(lift));
        }
    }

    // ------------------------------------------------------------- wings

    fn bird(&mut self, n: &Now, f: &BirdForm, ground: Ground) {
        use crate::life::beast::{CRANE, FLAMINGO, GOOSE, HERON, LANCET};
        let (b, s, dt, t, k) = (n.b, n.s, n.dt, n.time, n.k);
        let facing = ry(n.yaw);
        let fall = smooth(self.fall * 1.6);
        let fold = self.fold.to(if s.air { 0.0 } else if dead(s) { 0.35 } else if s.strike > 0.2 || s.alarm > 0.8 && n.speed > 1.0 { 0.45 } else { 1.0 }, if s.air { 14.0 } else { 6.0 }, dt);
        let fly = 1.0 - smooth(fold);
        let d = s.doing;
        let float = !s.air && s.water > 0.08;
        // ---- legs and height
        let hip = f.legs[0].hip.y * k;
        let tall = f.leg * k;
        let mut lift = 0.0;
        if !s.air && !float && fall < 0.3 {
            let home: Vec<Vec3> = f.legs.iter().map(|l| n.pos + facing * Vec3::new(l.ankle.x, 0.0, l.ankle.z) * k).collect();
            let fr = n.speed * n.speed / (9.81 * hip.max(0.03));
            self.feet(n, &home, hip, lerp(0.64, 0.36, smooth(fr)), &[0.0, 0.5], 0.30, ground);
            let y = self.feet.iter().map(|q| if q.t < 1.0 { q.from.y.min(q.at.y) } else { q.at.y }).sum::<f32>() / 2.0;
            self.y += (if (y - n.pos.y).abs() < 1.0 { y } else { n.pos.y } - self.y) * (1.0 - (-dt * 12.0).exp());
            lift = self.y - n.pos.y;
        } else {
            self.y = n.pos.y;
            self.feet.clear();
        }
        let sleep = d == Doing::Sleep;
        let rest = self.lie.to(if sleep || d == Doing::Lie { 1.0 } else { 0.0 }, 2.5, dt);
        // ---- the beat: large ones slowly, and only when they have to
        let span = (b.reach * s.size * 0.8).max(0.12);
        let hz = (2.7 * span.powf(-0.62)).clamp(1.6, 13.0);
        let climb = s.vel.y;
        let want = if !s.air { 0.0 } else if d == Doing::Soar { 0.04 } else { (0.45 + climb * 0.28 + (4.0 - n.speed).max(0.0) * 0.14).clamp(0.0, 1.0) };
        let burst = if s.air && d != Doing::Soar && span > 0.45 { smooth((t * 0.55 + n.id).sin() * 2.0 + 1.1) } else { 1.0 };
        let effort = self.effort.to((want * burst).max(if climb > 0.8 { 0.8 } else { 0.0 }), 5.0, dt);
        self.beat = (self.beat + dt * hz * (0.75 + 0.4 * effort)).rem_euclid(1.0);
        let ph = self.beat * TAU;
        let bank = self.bank.to(if s.air { (self.rate.0 * n.speed * 0.10).clamp(-0.85, 0.85) } else { 0.0 }, 5.0, dt);
        let bob = -(ph + 0.6).cos() * 0.10 * effort * span * fly;
        // ---- the trunk
        let stand = if sleep { f.stand * 0.7 } else { f.stand };
        let feed = self.neck.to(if matches!(d, Doing::Graze | Doing::Eat | Doing::Drink) && !s.air { 1.0 } else { 0.0 }, 5.0, dt);
        let peck = if feed > 0.5 { let c = (t * 1.6 + n.id).fract(); if c < 0.5 { smooth((c * 8.0).sin().max(0.0)) } else { 0.0 } } else { 0.0 };
        let keen = self.head.to(match d { Doing::Alert => 1.0, _ => 0.0 }, 5.0, dt);
        let long = f.leg > 9.0;
        let ground_pitch = stand * (1.0 - feed * if long { 1.1 } else { 1.3 }) + keen * 0.10 - feed * if long { 0.25 } else { 0.42 };
        let air_pitch = (climb * 0.10).clamp(-0.45, 0.4) + (3.2 - n.speed).max(0.0) * 0.16;
        let pitch = lerp(if float { stand * 0.25 } else { ground_pitch }, air_pitch, fly) * (1.0 - fall);
        let pivot = b.cut.bones[f.body as usize].at;
        let crouch = rest * tall * 0.72 + if s.perch { tall * 0.22 } else { 0.0 };
        let belly = f.half * k;
        let height = if s.air { belly + bob } else if float { belly * 0.55 + (t * 1.7 + n.id).sin() * 0.008 } else { pivot.y * k - crouch + lift };
        let height = lerp(height, belly * 0.9 + lift, fall);
        self.m[0] = Affine3A::from_scale_rotation_translation(Vec3::splat(k), facing * rz(bank + fall * 1.9 * if s.id % 2 == 0 { 1.0 } else { -1.0 }) * rx(pitch), Vec3::Y * height) * Affine3A::from_translation(-pivot);
        self.turn(b, f.body, Quat::IDENTITY);
        // ---- neck: long ones are held in the air as their owners have it
        let to = (facing * rx(pitch)).inverse() * (self.look - n.pos - Vec3::Y * pivot.y * k);
        let seen = to.length() > 0.3 && !s.air;
        let hy = self.turn.to(if sleep { 2.5 } else if seen { wrap(yaw_of(to)).clamp(-2.0, 2.0) * (1.0 - feed) } else { 0.0 }, 7.0, dt) * (1.0 - fall);
        let hp = self.nod.to(if seen { (to.y / to.length()).clamp(-0.8, 0.8).asin() * 0.5 * (1.0 - feed) } else { 0.0 }, 6.0, dt);
        let flat = -f.neck_up * fly * if matches!(s.kind, HERON | LANCET) { 0.45 } else { 0.95 };
        // the head holds still and the body walks out from under it
        let thrust = if s.air || n.speed < 0.15 { 0.0 } else { (self.phase * 2.0).fract() - 0.5 };
        let drop = -feed * (f.neck_up + if long { 1.05 } else { 0.62 } + 0.25 * peck) - rest * 0.35;
        // a heron's neck is never straight but when it strikes
        let s_bend = match s.kind { HERON | LANCET => 0.46, FLAMINGO | CRANE | GOOSE => 0.16, _ => 0.0 } * (1.0 - s.strike) * (1.0 - feed * 0.5) * (1.0 + fly * if long { 0.7 } else { 0.0 });
        self.turn(b, f.neck[0], ry(hy * 0.36) * rx(s_bend * 0.75 + flat + drop * 0.62 - pitch * 0.4 * (1.0 - feed) + keen * 0.14 + thrust * 0.16 + fall * -0.5));
        self.turn(b, f.neck[1], ry(hy * 0.32) * rx(-s_bend * 1.6 + drop * 0.38 - pitch * 0.2 * (1.0 - feed) - thrust * 0.12 + fly * 0.10 + fall * -0.4));
        let level = s_bend * 0.85 - (flat + drop) * 0.72 + if feed > 0.0 { -feed * 0.35 } else { 0.0 };
        self.hang(b, f.head, ry(hy * 0.32) * rx(level - pitch * 0.35 * (1.0 - feed) + hp + s.strike * -0.3), Vec3::splat(lerp(1.35, 1.0, s.age)), Vec3::new(0.0, 0.0, -thrust * 0.8));
        let j = self.jaw.to(s.voice * 0.45 + s.strike * 0.4 + peck * 0.16, 24.0, dt);
        self.turn(b, f.beak, rx(-j));
        self.hang(b, f.lids, Quat::IDENTITY, Vec3::splat(if sleep || dead(s) || blink(n) > 0.0 { 1.0 } else { 0.0 }), Vec3::ZERO);
        let brake = if s.air { (2.6 - n.speed).max(0.0) * 0.18 - climb.min(0.0) * 0.04 } else { 0.0 };
        self.hang(b, f.tail, rx(-0.06 + brake - feed * 0.2 + (t * 3.0 + n.id).sin() * 0.03) * rz(bank * 0.4), Vec3::new(lerp(0.55, 1.0 + brake, fly), 1.0, 1.0), Vec3::ZERO);
        // ---- wings
        let soar = 1.0 - effort;
        for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
            let [a, m, h] = f.wings[i];
            let out = fly.max(fall * 0.7);
            let amp = lerp(0.05, 0.85, effort);
            let beat = (ph).sin();
            let rise = ph.cos() > 0.0;
            let arm = amp * beat + soar * 0.14 + if fall > 0.0 { -0.3 * fall } else { 0.0 };
            let fore = amp * 0.45 * (ph - 0.6).sin() - soar * 0.05;
            let hand = amp * 0.60 * (ph - 1.1).sin() + soar * 0.10;
            // drawn in on the way up
            let tuck = if rise { effort * 0.45 * ph.cos() } else { 0.0 } + (1.0 - out) * 1.1;
            let kx = lerp(0.12, 1.0, out);
            let s3 = Vec3::new(kx, 1.0, lerp(0.35, 1.0, out)) * if out < 0.06 { 0.0 } else { 1.0 };
            self.hang(b, a, rz(x * arm) * ry(-x * tuck * 0.55), s3, Vec3::ZERO);
            self.turn(b, m, rz(x * fore) * ry(x * tuck * 0.9));
            self.turn(b, h, rz(x * hand) * ry(-x * tuck * 1.3));
            let kept = 1.0 - smooth((out - 0.25) / 0.3);
            self.hang(b, f.folds[i], rx(if feed > 0.3 { 0.06 } else { 0.0 }) * rz(-x * rest * 0.05), Vec3::splat(kept), Vec3::ZERO);
        }
        // ---- legs
        for (i, l) in f.legs.iter().enumerate() {
            let hip = Vec3::from(self.m[l.root as usize].transform_point3(l.hip));
            let (ru, rl) = ((l.knee - l.hip) * k, (l.ankle - l.knee) * k);
            let reach = ru.length() + rl.length();
            let fwd = facing * Vec3::NEG_Z;
            let right = facing * Vec3::X;
            let (to, foot, give) = if s.air || fall > 0.4 {
                // stretched out behind, or drawn up under the feathers, or reaching for a branch
                let near = smooth((2.4 - n.speed) * 0.7) * if climb < 0.2 { 1.0 } else { 0.0 };
                let tucked = if long { -fwd * 0.96 - Vec3::Y * 0.10 } else { fwd * 0.20 - Vec3::Y * 0.42 };
                let d = tucked.lerp(fwd * 0.45 - Vec3::Y * 0.80, near * (1.0 - fall)) + right * l.side * 0.04;
                (hip + d * reach, facing * rx(if long { -1.2 } else { -0.5 }), -fwd)
            } else if float {
                let p = (t * 4.0 + i as f32 * PI + n.id).sin() * smooth(n.speed / 0.3);
                (hip - Vec3::Y * reach * 0.5 - fwd * p * reach * 0.4, facing * rx(-0.6 + p * 0.5), -fwd)
            } else {
                let p = self.feet.get(i).copied().unwrap_or_default();
                let turn = if p.t < 1.0 { rx(-(p.t * PI).sin() * 1.1) } else { Quat::IDENTITY };
                (p.at - n.pos + Vec3::Y * l.ankle.y * k, facing * turn, -fwd + Vec3::Y * 0.1)
            };
            let q = two(hip, to, give, ru, rl, l.bend);
            self.set(b, l.up, hip, q.up, k);
            self.set(b, l.low, q.mid, q.low, k);
            self.set(b, l.foot, q.end, Mat3::from_quat(foot), k);
        }
    }

    // ------------------------------------------------------------- fins

    fn fish(&mut self, n: &Now, f: &FishForm, ground: Ground) {
        let (b, s, k) = (n.b, n.s, n.k);
        let dry = s.water < 0.3 && s.doing != Doing::Dead;
        let long = f.long * k;
        // a tail beats about once for every seven tenths of a length gone
        let hz = if dry { 5.0 } else { (n.speed / (long * 0.7)).clamp(0.35, 7.0) };
        self.beat = (self.beat + n.dt * hz).rem_euclid(1.0);
        let a = self.beat * TAU;
        let live = 1.0 - smooth(self.fall * 2.0);
        let amp = if dry { 0.55 } else { (0.10 + n.speed / (long * 7.0)).min(0.34) } * live;
        let bank = self.bank.to(self.rate.0.clamp(-3.0, 3.0) * 0.10, 5.0, n.dt);
        let dive = self.pitch.to((s.vel.y / n.speed.max(0.4)).atan().clamp(-0.7, 0.7) * live, 5.0, n.dt);
        let pivot = b.cut.bones[f.spine[0] as usize].at + Vec3::Z * f.long * 0.24;
        let mut y = f.half * k;
        let mut roll = bank + smooth(self.fall) * PI * 0.92;
        if dry {
            y = ground(n.pos) - n.pos.y + f.half * k * 0.6 + (a * 1.3).sin().max(0.0) * long * 0.10;
            roll = PI * 0.5;
        }
        self.m[0] = Affine3A::from_scale_rotation_translation(Vec3::splat(k), ry(n.yaw) * rz(roll) * rx(dive), Vec3::Y * y) * Affine3A::from_translation(-pivot);
        let c = f.spine.len();
        for (i, h) in f.spine.iter().enumerate() {
            let x = i as f32 / (c - 1) as f32;
            let curve = self.rate.0.clamp(-3.0, 3.0) * -0.09;
            self.turn(b, *h, ry((a - x * 2.4).sin() * amp * lerp(0.12, 1.25, x) + if i > 0 { curve } else { 0.0 }));
        }
        for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
            let w = (n.time * 3.0 + n.id + i as f32).sin() * 0.22 * live;
            self.turn(b, f.fins[i], rz(x * (w - 0.1)) * ry(-x * 0.35 * smooth(n.speed)));
        }
        let gill = (n.time * 2.6 + n.id).sin().max(0.0) * 0.10;
        self.turn(b, f.jaw, rx(-(gill + s.strike * 0.7 + if dry { gill * 2.0 } else { 0.0 })));
    }

    // ------------------------------------------------------------- no legs at all

    fn snake(&mut self, n: &Now, f: &SnakeForm, ground: Ground) {
        let (b, s, k, dt) = (n.b, n.s, n.k, n.dt);
        let link = f.link * k;
        let c = f.links.len();
        let head = n.pos;
        let back = ry(n.yaw) * Vec3::Z;
        // where the head has been, a point for every third of a link
        let gap = link / 3.0;
        if self.trail.is_empty() || (self.trail[0] - head).length() > link * 8.0 {
            self.trail = (0..c * 3 + 4).map(|i| head + back * gap * i as f32).collect();
        }
        while (self.trail[0] - head).length() > gap {
            let p = self.trail[0] + (head - self.trail[0]).normalize_or_zero() * gap;
            self.trail.insert(0, p);
            self.trail.truncate(c * 3 + 5);
            self.gone += gap;
        }
        let wet = s.water > 0.5;
        let still = n.speed < 0.08 && !wet;
        let coil = self.curl.to(if still && matches!(s.doing, Doing::Lie | Doing::Sleep | Doing::Alert | Doing::Stalk) { 1.0 } else { 0.0 }, 1.1, dt);
        let rear = self.head.to(if s.doing == Doing::Alert || s.strike > 0.0 || s.alarm > 0.5 { 1.0 } else { 0.0 }, 4.0, dt);
        let part = (self.trail[0] - head).length();
        let mut pts = vec![Vec3::ZERO; c + 1];
        for (i, p) in pts.iter_mut().enumerate() {
            let at = i as f32 * 3.0 - part / gap;
            let j = (at.max(0.0) as usize).min(self.trail.len() - 2);
            let t = (at.max(0.0) - j as f32).clamp(0.0, 1.0);
            let q = if at <= 0.0 { head } else { self.trail[j].lerp(self.trail[j + 1], t) };
            // the bends stay where they are, and the body goes through them
            let dir = (self.trail[j] - self.trail[(j + 2).min(self.trail.len() - 1)]).normalize_or(-back);
            let side = Vec3::new(-dir.z, 0.0, dir.x);
            let w = link * 0.62 * smooth(i as f32 / 2.5) * (1.0 - coil);
            let x = (self.gone - at.max(0.0) * gap) / (link * 4.4) * TAU + if wet { n.time * 5.0 } else { 0.0 };
            let mut v = q + side * x.sin() * w;
            if coil > 0.01 {
                let o = i as f32 / c as f32;
                let r = link * lerp(0.35, 1.25, o);
                let a = n.yaw + o * TAU * 1.9;
                v = v.lerp(head + Vec3::new(a.sin() * r, 0.0, a.cos() * r) + back * link * 0.8 * (1.0 - o), coil);
            }
            v.y = if wet { q.y + (n.time * 2.0 + i as f32 * 0.4).sin() * 0.02 } else { ground(Vec3::new(v.x, n.pos.y + 0.2, v.z)) + coil * link * 0.26 * (1.0 - i as f32 / c as f32) };
            if i < 3 && self.fall < 0.3 {
                let up = rear * link * [1.25, 0.95, 0.42][i] + s.strike * link * 0.2;
                v.y += up;
                v += -back * (s.strike * link * [1.5, 0.9, 0.3][i] + rear * -link * [0.2, 0.5, 0.3][i]);
            }
            *p = v - n.pos;
        }
        let dead = smooth(self.fall * 1.5);
        for (i, h) in f.links.iter().enumerate() {
            let d = pts[i + 1] - pts[i];
            let r = frame(d, Vec3::Y) * frame(Vec3::Z, Vec3::Y).transpose() * Mat3::from_rotation_z(dead * PI * 0.9);
            let at = pts[i] + Vec3::Y * f.half * k;
            self.set(b, *h, at, r, k);
        }
        let l = f.links[0];
        // the head looks where it is going, not where the neck happens to point
        if self.fall < 0.3 {
            let to = (self.look - n.pos - pts[0]).normalize_or(-back);
            let fwd = (-back).lerp(to, if rear > 0.3 { 0.8 } else { 0.3 }).normalize_or(-back);
            let r = frame(-fwd, Vec3::Y) * frame(Vec3::Z, Vec3::Y).transpose();
            self.set(b, l, pts[0] + Vec3::Y * f.half * k, r, k);
        }
        let j = self.jaw.to(s.strike * 1.1 + s.voice * 0.3 + if rear > 0.6 { 0.10 } else { 0.0 }, 20.0, dt);
        self.turn(b, f.jaw, rx(-j));
    }

    // ------------------------------------------------------------- many legs

    fn bug(&mut self, n: &Now, f: &BugForm, ground: Ground) {
        let (b, s, k, dt, t) = (n.b, n.s, n.k, n.dt, n.time);
        // what goes sideways has its face to one side of where it is going
        let yaw = n.yaw + if f.crab { if s.id % 2 == 0 { PI * 0.5 } else { -PI * 0.5 } } else { 0.0 };
        let facing = ry(yaw);
        let dead = smooth(self.fall * 1.5);
        let c = f.legs.len();
        let tall = f.legs.first().map_or(1.0, |l| l.knee.y) * k;
        let off: Vec<f32> = (0..c).map(|i| ((i / 2 + i % 2) % 2) as f32 * 0.5 + (i / 2) as f32 * 0.06).collect();
        let quest = self.sit.to(if f.snout && matches!(s.doing, Doing::Alert | Doing::Stalk) { 1.0 } else { 0.0 }, 2.0, dt);
        let hunker = self.lie.to(if matches!(s.doing, Doing::Lie | Doing::Sleep) { 1.0 } else { 0.0 }, 2.5, dt);
        let home: Vec<Vec3> = f.legs.iter().map(|l| n.pos + facing * Vec3::new(l.ankle.x, 0.0, l.ankle.z) * k).collect();
        if s.water < 0.6 && dead < 0.5 {
            self.feet(n, &home, tall, 0.58, &off, 0.34, ground);
        }
        let y = if self.feet.is_empty() { n.pos.y } else { self.feet.iter().map(|q| q.at.y.min(q.from.y.max(q.at.y - 0.2))).sum::<f32>() / c as f32 };
        self.y += (if (y - n.pos.y).abs() < 1.2 { y } else { n.pos.y } - self.y) * (1.0 - (-dt * 10.0).exp());
        let pivot = b.cut.bones[f.body as usize].at;
        let bob = (self.phase * TAU * 2.0).sin() * 0.02 * tall * smooth(n.speed / 0.4);
        let height = lerp(pivot.y * k + bob - hunker * f.ride * k * 0.8, pivot.y * k * 0.55, dead) + self.y - n.pos.y;
        let jerk = if s.stun > 0.0 { (t * 40.0).sin() * 0.04 } else { 0.0 };
        self.m[0] = Affine3A::from_scale_rotation_translation(Vec3::splat(k), facing * rz(dead * PI * 0.96 + jerk) * rx(quest * 0.30 + s.strike * 0.20), Vec3::Y * height) * Affine3A::from_translation(-pivot);
        self.turn(b, f.body, Quat::IDENTITY);
        // the bag behind says how long ago it ate
        let full = lerp(0.62, 1.18, s.full);
        let pulse = 1.0 + 0.015 * (t * 1.9 + n.id).sin();
        self.hang(b, f.tail, rx(-0.04 - quest * 0.2 + (t * 1.3 + n.id).sin() * 0.02), if f.snout { Vec3::new(full * pulse, full * pulse, lerp(0.85, 1.1, s.full)) } else { Vec3::splat(1.0) }, Vec3::ZERO);
        let to = facing.inverse() * (self.look - n.pos - Vec3::Y * pivot.y * k);
        let hy = self.turn.to(if to.length() > 0.2 { wrap(yaw_of(to)).clamp(-0.5, 0.5) } else { 0.0 }, 6.0, dt);
        self.turn(b, f.head, ry(hy * 0.7) * rx(s.strike * -0.2));
        let keen = matches!(s.urge, crate::life::beast::Urge::Hunt(_)) as u8 as f32;
        let gape = self.jaw.to(0.10 + keen * 0.35 + s.voice * 0.3 + if s.strike > 0.4 { -0.3 } else { s.strike * 0.8 } + if s.doing == Doing::Eat { (t * 9.0 + n.id).sin() * 0.18 } else { 0.0 }, 20.0, dt);
        for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
            let alone = if f.snout { 0.4 } else { 1.0 };
            if f.arms[i][0] != 0 {
                let w = (t * 1.7 + n.id + x).sin();
                let eats = if s.doing == Doing::Eat || s.doing == Doing::Graze { (t * 3.0 + x * 1.6).sin().max(0.0) } else { 0.0 };
                let threat = keen.max(s.alarm);
                self.turn(b, f.arms[i][0], ry(x * (0.08 * w - 0.5 * s.strike)) * rx(0.10 + threat * 0.75 + s.strike * 0.3 + 0.05 * w));
                self.turn(b, f.arms[i][1], ry(x * (0.25 + 0.6 * eats - threat * 0.5)) * rx(-eats * 0.4 + threat * 0.35));
                self.turn(b, f.jaws[i], rx(gape * 0.9));
            } else {
                self.turn(b, f.jaws[i], ry(-x * gape * alone) * if x > 0.0 { rx((t * 17.0).sin() * 0.10 * keen) } else { rx((t * 17.0).cos() * 0.10 * keen) });
            }
            self.turn(b, f.feel[i], ry(x * (t * 2.3 + n.id + x).sin() * 0.25) * rx((t * 3.1 + x * 2.0).sin() * 0.18));
        }
        for (i, l) in f.legs.iter().enumerate() {
            let hip = Vec3::from(self.m[l.root as usize].transform_point3(l.hip));
            let (ru, rl) = ((l.knee - l.hip) * k, (l.ankle - l.knee) * k);
            let out = facing * (l.knee - l.hip).with_y(0.0).normalize_or(Vec3::X);
            let mut to = self.feet.get(i).map_or(hip + out * rl.length(), |q| q.at - n.pos) + Vec3::Y * l.ankle.y * k;
            let mut give = Vec3::Y + out * 0.5;
            if quest > 0.0 && i < 2 {
                // held out to whatever may come by
                let w = Vec3::new((t * 0.8 + i as f32).sin(), 0.4 * (t * 1.1 + i as f32 * 2.0).sin(), (t * 0.7).cos()) * 0.12;
                to = to.lerp(hip + (facing * Vec3::new(l.side * 0.55, 0.75, -0.8) + w).normalize() * (ru.length() + rl.length()) * 0.92, quest);
            }
            if dead > 0.0 {
                // folded over what is now the top
                let up = hip + (Vec3::Y * 0.42 + out * 0.10).normalize() * (ru.length() + rl.length()) * 0.42;
                to = to.lerp(up, dead);
                give = give.lerp(out + Vec3::Y * 0.3, dead);
            }
            let q = two(hip, to, give, ru, rl, l.bend);
            self.set(b, l.up, hip, q.up, k);
            self.set(b, l.low, q.mid, q.low, k);
            self.set(b, l.foot, q.end, q.low, k);
        }
    }

    // ------------------------------------------------------------- by the dozen

    fn swarm(&mut self, n: &Now, f: &SwarmForm, ground: Ground) {
        let (b, s, k, dt, t) = (n.b, n.s, n.k, n.dt, n.time);
        let kind = f.kind.unwrap_or(Mite::Fry);
        let c = f.each.len();
        if self.last.len() != c {
            self.last = vec![Vec3::ZERO; c];
        }
        self.m[0] = Affine3A::IDENTITY;
        let len = f.size * k;
        let left = ((c as f32 * s.hp).ceil() as usize).clamp(if s.hp > 0.0 { 1 } else { 0 }, c);
        // fear throws them apart, and they draw together again
        let wide = self.spread.to(1.0 + s.alarm * match kind { Mite::Fry => 1.6, Mite::Bird => 0.9, _ => 0.5 }, if s.alarm > 0.4 { 9.0 } else { 1.2 }, dt);
        let up = self.up.to(if s.air { 1.0 } else { 0.0 }, 2.6, dt);
        let v = s.vel;
        let ahead = v.normalize_or(ry(n.yaw) * Vec3::NEG_Z);
        let side = Vec3::new(-ahead.z, 0.0, ahead.x).normalize_or(Vec3::X);
        let above = side.cross(ahead);
        let r = kind_reach(kind);
        for i in 0..c {
            let h = |j: i64| hash01(s.id as u64, &[i as i64, j]);
            let w = |a: f32, j: i64| (t * a * (0.75 + 0.5 * h(j)) + h(j + 50) * TAU).sin();
            // its own place in the crowd, which is never quite the same place
            let (at, tame): (Vec3, f32) = match kind {
                Mite::Fry => (ahead * (w(0.55, 1) * 0.8 + (h(2) - 0.5) * 1.5) + side * (w(0.7, 3) * 0.55 + (h(4) - 0.5) * 0.8) + above * (w(0.8, 5) * 0.25 + (h(6) - 0.5) * 0.6), 1.0),
                Mite::Bird => (ahead * (w(0.8, 1) * 0.9 + (h(2) - 0.5) * 1.8) + side * (w(0.6, 3) * 1.1 + (h(4) - 0.5) * 1.2) + above * (w(0.9, 5) * 0.55 + (h(6) - 0.5) * 0.8), 1.0),
                Mite::Bat => (Vec3::new(w(1.9, 1) + w(3.1, 2) * 0.5, w(2.3, 3) * 0.7, w(1.7, 4) + w(2.9, 5) * 0.5), 0.6),
                Mite::Bee => (Vec3::new(w(2.1, 1) + w(5.3, 2) * 0.4, w(2.7, 3) * 0.8, w(1.9, 4) + w(4.7, 5) * 0.4) * 0.8, 0.3),
                Mite::Spark => (Vec3::new(w(0.30, 1) * 1.6 + (h(7) - 0.5) * 2.0, w(0.41, 3) * 0.6 + (h(8) - 0.5), w(0.27, 4) * 1.6 + (h(9) - 0.5) * 2.0), 0.0),
                Mite::Moth if c <= 3 => (Vec3::new(w(0.7, 1) * 1.3, w(1.1, 3) * 0.6, w(0.6, 4) * 1.3), 0.2),
                _ => (Vec3::new(w(0.9, 1) + w(2.3, 2) * 0.4, w(1.3, 3) * 0.6 + w(3.7, 6) * 0.2, w(0.8, 4) + w(2.1, 5) * 0.4), 0.2),
            };
            let mut p = at * r * wide * s.size;
            let mut perched = 0.0;
            if matches!(kind, Mite::Bird | Mite::Butterfly | Mite::Moth) && up < 0.98 {
                // come down among the grass, each to a spot of its own
                let a = h(20) * TAU;
                let hop = if kind == Mite::Bird { ((t * 0.7 + h(21) * 9.0).floor() * 1.7 + h(22) * 6.0).sin() * 0.25 } else { 0.0 };
                let d = r * (0.3 + 0.9 * h(23)) * s.size;
                let g = Vec3::new(a.sin() * d + hop, 0.0, a.cos() * d - hop);
                let y = ground(n.pos + g + Vec3::Y * 0.2) - n.pos.y;
                let jump = if kind == Mite::Bird { ((t * 0.7 + h(21) * 9.0).fract() * 7.0).min(PI).sin() * 0.05 } else { 0.0 };
                p = (g + Vec3::Y * (y + len * 0.13 + jump)).lerp(p, up);
                perched = 1.0 - up;
            }
            if kind == Mite::Fry {
                p.y = p.y.clamp(-0.9, 0.45);
            }
            let was = self.last[i];
            let go = (p - was) / dt.max(1e-3) + v * tame.max(0.4);
            self.last[i] = p;
            let [body, wa, wb] = f.each[i];
            let rest = b.cut.bones[body as usize].at;
            let flat = Vec3::new(go.x, go.y * if kind == Mite::Fry { 0.5 } else { 0.35 }, go.z);
            let dir = if perched > 0.5 { let a = h(24) * TAU + (t * 0.4 + h(25) * 5.0).floor() * 1.3; Vec3::new(a.sin(), if kind == Mite::Bird && (t * 1.3 + h(26) * 4.0).fract() < 0.3 { -0.6 } else { 0.1 }, a.cos()) } else { flat.normalize_or(ahead) };
            let q = frame(-dir, Vec3::Y) * frame(Vec3::Z, Vec3::Y).transpose();
            let here = if i < left { k * lerp(0.85, 1.1, h(30)) } else { 0.0 };
            let die = smooth(self.fall * 2.0);
            let p = p - Vec3::Y * die * (p.y + s.pos.y - n.pos.y).max(0.0);
            self.m[body as usize] = Affine3A::from_mat3_translation(q * here, p) * Affine3A::from_translation(-rest);
            let beat = |hz: f32| (t * hz * (0.9 + 0.2 * h(31)) * TAU + h(32) * TAU).sin();
            match kind {
                Mite::Fry => {
                    let hz = (go.length() / (len * 0.8)).clamp(1.0, 9.0);
                    self.turn(b, wa, ry((t * hz * TAU + h(33) * TAU).sin() * 0.42));
                    self.m[wb as usize] = self.m[body as usize];
                }
                _ => {
                    let a = match kind {
                        Mite::Bird => lerp(beat(9.0) * 0.95 * if beat(0.5) > -0.6 { 1.0 } else { 0.12 }, -1.35, perched),
                        Mite::Bat => beat(8.0) * 0.95 + 0.1,
                        Mite::Butterfly => lerp(beat(5.5) * 1.05 + 0.35, 1.35 + beat(0.6) * 0.18, perched),
                        Mite::Moth => lerp(beat(if c <= 3 { 3.4 } else { 13.0 }) * 0.85 + 0.15, 0.05, perched),
                        Mite::Bee => beat(27.0) * 0.8,
                        _ => 0.0,
                    };
                    self.turn(b, wa, rz(-a));
                    self.turn(b, wb, rz(a));
                }
            }
        }
    }

    // ------------------------------------------------------------- soft ones

    fn jelly(&mut self, n: &Now, f: &JellyForm) {
        let (b, k) = (n.b, n.k);
        let live = 1.0 - smooth(self.fall);
        let p = (n.time * 0.55 + n.id * 0.37).fract();
        // a push, and a long glide
        let squeeze = if p < 0.28 { smooth(p / 0.28) } else { 1.0 - smooth((p - 0.28) / 0.72) } * live;
        let tilt = (n.time * 0.31 + n.id).sin() * 0.22 * live;
        let bell = b.cut.bones[f.bell as usize].at;
        self.m[0] = Affine3A::from_scale_rotation_translation(Vec3::splat(k), ry(n.yaw) * rx(tilt) * rz(tilt * 0.7), Vec3::Y * (f.half * k * 0.5 + squeeze * 0.05)) * Affine3A::from_translation(-bell);
        self.hang(b, f.bell, Quat::IDENTITY, Vec3::new(1.0 - 0.10 * squeeze, 1.0 + 0.14 * squeeze, 1.0 - 0.10 * squeeze) * lerp(0.7, 1.0, live), Vec3::ZERO);
        self.hang(b, f.rim, Quat::IDENTITY, Vec3::new(1.0 - 0.26 * squeeze, 1.0, 1.0 - 0.26 * squeeze), Vec3::ZERO);
        for (i, a) in f.arms.iter().enumerate() {
            for (j, h) in a.iter().enumerate() {
                let w = (n.time * 1.3 + n.id + i as f32 * 0.8 - j as f32 * 1.1).sin();
                self.turn(b, *h, rx(w * 0.16 - 0.10 * squeeze) * rz((n.time * 1.1 + i as f32 * 1.7 - j as f32).cos() * 0.13));
            }
        }
    }

    fn snail(&mut self, n: &Now, f: &SnailForm, ground: Ground) {
        let (b, s, k, t) = (n.b, n.s, n.k, n.time);
        let hide = self.sit.to(if s.alarm > 0.3 || dead(s) { 1.0 } else { 0.0 }, 3.0, n.dt);
        let fwd = ry(n.yaw) * Vec3::NEG_Z;
        let l = 0.5 * n.s.size;
        let (a, c) = (ground(n.pos + fwd * l + Vec3::Y * 0.3), ground(n.pos - fwd * l + Vec3::Y * 0.3));
        let slope = self.pitch.to(((a - c) / (2.0 * l)).atan().clamp(-0.7, 0.7), 2.0, n.dt);
        self.y += ((a + c) * 0.5 - self.y) * (1.0 - (-n.dt * 3.0).exp());
        let wave = (t * 1.4 + n.id).sin();
        self.m[0] = Affine3A::from_scale_rotation_translation(Vec3::splat(k), ry(n.yaw) * rx(slope), Vec3::Y * (self.y - n.pos.y));
        let short = 1.0 - hide * 0.42;
        self.hang(b, f.foot[1], Quat::IDENTITY, Vec3::new(1.0, 1.0, short), Vec3::ZERO);
        let look = self.turn.to((t * 0.23 + n.id).sin() * 0.35 * (1.0 - hide), 2.0, n.dt);
        self.hang(b, f.foot[0], ry(look) * rx(0.10 + 0.05 * wave), Vec3::new(1.0, 1.0, 1.0 + 0.05 * wave), Vec3::ZERO);
        self.hang(b, f.foot[2], ry(-look * 0.5), Vec3::new(1.0, 1.0, 1.0 - 0.05 * wave), Vec3::ZERO);
        self.turn(b, f.shell, rx(-slope * 0.3 + 0.04 * wave - hide * 0.10) * rz(0.03 * (t * 0.7).sin()));
        for (i, h) in f.horns.iter().enumerate() {
            self.hang(b, *h, rx((t * 0.9 + i as f32 * 2.0).sin() * 0.25) * rz((t * 0.7 + i as f32).cos() * 0.2), Vec3::splat(1.0 - hide * 0.85), Vec3::ZERO);
        }
    }
}

struct LimbDo {
    kl: f32,
    lie: f32,
    swim: f32,
    air: bool,
    fall: f32,
    facing: Quat,
    scratch: bool,
    paw: bool,
    sit: f32,
    splay: f32,
    upright: bool,
}

fn dead(s: &Shape) -> bool {
    s.doing == Doing::Dead
}
/// Now and then, for a tenth of a second.
fn blink(n: &Now) -> f32 {
    let x = n.time * 0.27 + n.id * 0.619;
    if x.fract() < 0.03 || hash01(n.id as u64, &[x as i64]) < 0.25 && (0.07..0.10).contains(&x.fract()) { 1.0 } else { 0.0 }
}
/// How far a crowd of them spreads, metres.
fn kind_reach(k: Mite) -> f32 {
    match k { Mite::Bird => 2.6, Mite::Bat => 2.4, Mite::Butterfly => 1.5, Mite::Moth => 0.9, Mite::Bee => 0.7, Mite::Spark => 2.8, Mite::Fry => 0.7 }
}
