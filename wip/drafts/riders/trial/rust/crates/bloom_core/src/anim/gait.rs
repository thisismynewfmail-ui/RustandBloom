//! Getting about on whatever there is.
//!
//! Two legs are one way of doing it (`Animator::upright`). An android that has lost one hops, puts out its arms, and takes
//! hold of anything that stands at the right height beside it. One that has lost both lies down on its front and pulls itself
//! along by its hands, and when it has got there it pushes itself up and sits on what is left of its hips, so as to look
//! people in the face. Others were never given legs: they roll, and everything they do about it is in how the body rides on
//! what it stands on, leaning, dipping and coming to rest. Some go on all fours, and mean to. And a head by itself does not
//! go anywhere. It looks about; it tips itself this way and that on the end of its neck; if it is thrown it rolls, and lies as
//! it comes to lie, with its eyes open.
//!
//! One rule holds for all of it: what bears on the ground stays where it was put, a hand as much as a foot, until it is taken
//! up again (`Tread`). What a body does in between is worked out from where those are.
//!
//! `way` says which it is; `bears` what becomes of a way of standing that was thought of for somebody with legs.

use super::ik::{clamp_rot, folds, limb};
use super::servo::{drifts, Fuse, Make};
use super::*;
use crate::droid::{Class, Gear, Go};

/// What it goes by, this instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    /// two legs, whatever state they are in
    Legs,
    Hop,
    /// on its front, by the arms
    Haul,
    /// sitting on the end of itself
    Stump,
    Roll,
    Trot,
    Head,
}
impl Way {
    pub fn walks(self) -> bool {
        matches!(self, Way::Legs | Way::Hop)
    }
    /// Are the hands free?
    pub fn stands(self) -> bool {
        matches!(self, Way::Legs | Way::Roll)
    }
    /// Has it its hands on the ground, and needs them there?
    pub fn crawls(self) -> bool {
        matches!(self, Way::Haul | Way::Trot)
    }
}

/// Which it is: for what there is of it, how it was to stand, and whether it is under way.
pub(super) fn way(m: &Make, s: Stance, moving: bool) -> Way {
    if m.only_head() {
        return Way::Head;
    }
    match m.go {
        Go::Walk => Way::Legs,
        Go::Hop if s == Stance::Crawl && (m.works(0) || m.works(1)) => Way::Haul,
        Go::Hop => Way::Hop,
        Go::Trot => Way::Trot,
        Go::Roll => Way::Roll,
        // (whoever has only just stopped stays down for a moment, in case there is further to go)
        Go::Drag if moving => Way::Haul,
        Go::Drag => Way::Stump,
        Go::Not if m.gear.rolls() => Way::Roll,
        Go::Not => Way::Stump,
    }
}
/// What becomes of a stance on a body like that.
pub(super) fn bears(w: Way, s: Stance) -> Stance {
    use Stance::*;
    match (w, s) {
        (Way::Legs, s) => s,
        (Way::Head, _) => Head,
        // (what stands on its own works can neither sit nor lie: it is as low as it gets already)
        (Way::Roll, Hang | Held) => s,
        (Way::Roll, _) => Stand,
        (_, Lie | Side | Down | Fall | Hang | Swim | Held) => s,
        (Way::Hop, Stand | Crawl | Climb) => Stand,
        (Way::Hop, Kneel) => Floor,
        (Way::Hop, s) => s,
        (Way::Haul, _) => Haul,
        (Way::Stump, Sit) => Sit,
        (Way::Stump, _) => Floor,
        (Way::Trot, _) => Trot,
    }
}
/// The same for whoever only wants to know how high somebody's eyes are, how much room they take up and what to call it: in
/// the words there have always been. `moving`: are they under way?
pub fn stance_of(go: Go, moving: bool, s: Stance) -> Stance {
    use Stance::*;
    match (go, s) {
        (Go::Walk, s) | (Go::Not, s) => s,
        (_, Lie | Side | Down | Fall | Hang | Swim | Held) => s,
        (Go::Roll, _) => Stand,
        (Go::Hop, Climb) => Stand,
        (Go::Hop, Kneel) => Floor,
        (Go::Hop, s) => s,
        (Go::Drag, Sit) if !moving => Sit,
        (Go::Drag, _) => if moving { Crawl } else { Floor },
        (Go::Trot, Sit | Floor | Kneel) => Floor,
        (Go::Trot, _) => Stand,
    }
}

// ------------------------------------------------------------------------------------------ what is remembered

/// Something that is put down, bears on the ground for a while, and is taken up again: a paw, the hand of somebody who pulls
/// themselves along, a palm against a wall. World metres.
#[derive(Clone, Copy, Debug, Default)]
struct Tread {
    at: Vec3,
    from: Vec3,
    /// where it was going to come down when that was last thought about
    to: Vec3,
    up: bool,
    live: bool,
    /// how far through the air it is, 1 when it is down
    u: f32,
}
impl Tread {
    fn put(&mut self, at: Vec3) {
        *self = Tread { at, from: at, to: at, up: false, live: true, u: 1.0 };
    }
    /// `p`: how far round it is, down for the first `duty` of it; `land`: where it will come down; `lift`: how high it goes.
    /// Has it just come down?
    fn go(&mut self, p: f32, duty: f32, land: Vec3, lift: f32) -> bool {
        if !self.live {
            self.put(land);
        }
        if p < duty {
            let was = self.up;
            if was {
                (self.up, self.u, self.at) = (false, 1.0, self.to);
            }
            return was;
        }
        if !self.up {
            (self.up, self.from) = (true, self.at);
        }
        self.u = ((p - duty) / (1.0 - duty)).clamp(0.0, 1.0);
        self.to = land;
        let e = ease(self.u);
        self.at = self.from.lerp(land, e);
        self.at.y += lift * (PI * self.u.powf(0.8)).sin();
        false
    }
}

/// What the one that was made to float has under it to stand on: a corner of that, in its own space (`droid/trade_street.rs`, `bead`).
const SKID: Vec3 = Vec3::new(4.2, 35.8, 4.0);
const BEAD: (Class, u8) = (Class::Misc, 13);
/// How something rides on what it stands on.
#[derive(Clone, Debug, Default)]
struct Hull {
    y: Follow<f32>,
    /// the ground under it: up in front, up on their right
    tilt: [Follow<f32>; 2],
    /// how the body hangs back, goes over and is turned, and how far down it is on its springs
    lean: Wobble,
    dip: Wobble,
    last: Vec3,
    /// which way it faced, and how fast it has been turning, radians a second
    yaw: f32,
    turn: Follow<f32>,
    /// how far each side has gone, metres
    gone: [f32; 2],
    /// how far whatever floats has come down since there is nothing left that holds it up, texels, and how fast it does
    sunk: [f32; 2],
    fresh: bool,
}

/// All that a way of going has to remember.
#[derive(Clone, Debug, Default)]
pub(super) struct Going {
    /// how far each arm bears on something, and is not to be moved from it
    pub held: [f32; 2],
    /// hands left and right, feet left and right
    treads: [Tread; 4],
    off: [f32; 4],
    hull: Hull,
    /// under way
    go: Follow<f32>,
    /// catching itself on the spot, and how often it has had to
    saves: bool,
    saved: i64,
    /// hops it has done; and every so often one that is as much a fall as a hop, all of it ahead of the foot
    hops: u64,
    lunge: Follow<f32>,
    lunges: bool,
    /// how near it is to going over, 0..1
    wild: Follow<f32>,
    /// a hand on a wall, or on whatever stands there: where it is, and which way that looks
    rail: Follow<f32>,
    rail_side: usize,
    rail_at: Option<(Vec3, Vec3)>,
    rail_t: f32,
    /// leaning over to it, where it is a little further than an arm is long: degrees
    heel: Follow<f32>,
    /// bent down far enough for the hands to reach the ground, degrees
    bow: Follow<f32>,
    bow_goal: f32,
    prop: [Follow<f32>; 2],
    /// down on its haunches
    haunch: Follow<f32>,
    /// of a head by itself: how it lies, how it turns, where it was
    lie: Quat,
    spin: Vec3,
    was: Option<Vec3>,
    /// and how it holds itself on the end of its neck: ahead, round, over
    cock: Follow<Vec3>,
}
impl Going {
    /// What going about like this does to an arm with nothing else to do: away from the side, ahead, bent, degrees.
    pub fn arms(&self, i: usize, w: Way, t: f32) -> (f32, f32, f32) {
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        match w {
            Way::Hop => {
                // out for balance, up with every hop, and round and round when it is a near thing
                let up = self.off[0];
                let (s, c) = (t * 9.5 + if i == 0 { 0.0 } else { 0.7 }).sin_cos();
                let wild = self.wild.x.clamp(0.0, 1.0);
                let ahead = self.lunge.x.clamp(0.0, 1.0);
                (20.0 + 14.0 * up + wild * (26.0 + 16.0 * s) + 5.0 * drifts(t * 1.7, side) + 14.0 * ahead, 14.0 * up - 4.0 + wild * 34.0 * c + 46.0 * ahead, 16.0 + 18.0 * up)
            }
            Way::Roll => {
                // held in before it, out of the way of what it runs on; and they swing with the rest of it
                let a = self.hull.lean.x;
                (3.0 + 40.0 * (a.z * side).max(0.0), -60.0 * a.x, 22.0 + 30.0 * a.x.abs())
            }
            _ => (0.0, 0.0, 0.0),
        }
    }
}

/// So much of a hop is spent on the ground.
const DOWN: f32 = 0.60;
/// And so much of a pull with its hand in one place.
const PULLS: f32 = 0.64;

impl Animator {
    /// What they go by: on two legs, whoever was born.
    pub(super) fn way(&self) -> Way {
        self.plan.way
    }
    /// Is there anything to them but a head?
    pub fn has_trunk(&self) -> bool {
        self.way() != Way::Head
    }
    /// Where whatever has just come down is (`footfall`), in the body's own space, of whoever goes otherwise than on two feet:
    /// the one foot, a paw, the hand of somebody who pulls themselves along.
    pub fn put_down(&self) -> Option<Vec3> {
        let i = self.footfall?.0.min(1);
        let foot = || self.frames.pos(B::leg(i as f32 * 2.0 - 1.0)[2]);
        match self.way() {
            Way::Hop | Way::Trot => Some(foot()),
            Way::Haul => Some(self.grip(i == 1).translation.into()),
            _ => None,
        }
    }
    /// Whoever has no feet to put down has what they stand on instead.
    pub(super) fn no_feet(&mut self, dt: f32, d: &Drive) {
        let yawq = Quat::from_rotation_y(d.yaw);
        for (f, side) in self.feet.iter_mut().zip([-1.0f32, 1.0]) {
            let p = d.pos + yawq * Vec3::new(side * self.shape.leg_at(side).x / 32.0, 0.0, 0.0);
            *f = Foot { pos: Vec3::new(p.x, (d.ground)(p.x, p.z, d.pos.y + 0.45).0, p.z), yaw: d.yaw, from: p, from_yaw: d.yaw, t: 1.0, dur: 0.3, swing: false, pitch: 0.0, nrm: Vec3::Y };
        }
        self.placed = false;
        if self.way() == Way::Roll {
            self.rides(dt, d);
        }
        if self.works.as_ref().is_some_and(|w| w.fresh) {
            // (it does not come up out of the ground)
            self.pel_y = Follow::at(self.hips_of(self.rest.at(B::Pelvis).y, d));
        }
    }

    /// How far round it goes in this much time, whatever it goes by. No: it goes on two legs, and somebody else sees to that.
    pub(super) fn paced(&mut self, v: f32, dt: f32, d: &Drive) -> bool {
        let Some(m) = d.make else { return false };
        let Some(mut w) = self.works.take() else { return false };
        let leg = (self.stands() / 32.0).max(0.2);
        let turn = |p: f32, f: f32| (p + f * dt).fract();
        let done = match self.plan.way {
            Way::Legs => false,
            Way::Hop => {
                // standing on one leg is a thing one keeps on doing. Every so often it is not enough
                let n = ((w.clock + 3.0) / 6.4).floor() as i64;
                let up = matches!(d.stance, Stance::Stand | Stance::Crouch) && w.power[Fuse::Knees as usize] > 0.9;
                let g = &mut w.gait;
                let due = crate::rng::hash01(m.parts[0].map_or(1, |p| p.seed as u64), &[n, 77]) * 4.8;
                if n != g.saved && (w.clock + 3.0) % 6.4 > due {
                    (g.saved, g.saves) = (n, v < 0.06 && up);
                    if g.saves {
                        self.phase = 0.30 * DOWN;
                    }
                }
                let f = 1.42 * (0.85 / leg).sqrt().clamp(0.68, 1.45) * (0.92 + 0.22 * v.min(1.6)) * (1.0 + 0.05 * m.tempo.clamp(-2.0, 2.0));
                if v > 0.06 || g.saves || self.phase >= DOWN {
                    let was = self.phase;
                    self.phase = turn(self.phase, f);
                    if self.phase < was {
                        g.saves = false;
                    }
                }
                true
            }
            Way::Haul => {
                if v > 0.03 {
                    self.phase = turn(self.phase, (v * PULLS / self.stroke(m)).clamp(0.10, 1.5));
                }
                true
            }
            Way::Trot => {
                if v > 0.06 {
                    let tall = self.long_leg(1.0).max(6.0) / 32.0;
                    let fr = v * v / (9.81 * tall);
                    let long = (2.3 * tall * fr.max(0.012).powf(0.30)).max(tall * 0.5);
                    self.phase = turn(self.phase, (v / long).clamp(0.33, 4.5));
                }
                true
            }
            Way::Roll | Way::Stump | Way::Head => true,
        };
        self.works = Some(w);
        done
    }
    /// How far one pull of an arm takes it, metres.
    fn stroke(&self, m: &Make) -> f32 {
        let long = [0, 1].iter().filter(|i| m.works(**i)).map(|i| self.span(*i)).fold(f32::MAX, f32::min).min(60.0) / 32.0;
        // (some take a great deal of ground at a time, and some patter)
        long * match m.class { Class::Labor => 0.86, Class::Nandroid => 0.56, Class::Basic => 0.70, _ => 0.74 }
    }
    fn span(&self, i: usize) -> f32 {
        self.arm_len(i as f32 * 2.0 - 1.0)
    }

    // ------------------------------------------------------------------------------------ on one leg

    /// The one foot there is: down, and under the middle of them; gathered; and off again. What the rest of the body makes of
    /// it goes into `Works::take`.
    pub(super) fn hop_foot(&mut self, dt: f32, d: &Drive, v: f32) {
        let (Some(m), Some(mut w)) = (d.make, self.works.take()) else { return };
        let i = m.works(3) as usize;
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        let yawq = Quat::from_rotation_y(d.yaw);
        let fwd = if v > 0.05 { Vec3::new(d.vel.x, 0.0, d.vel.z) / v } else { yawq * Vec3::NEG_Z };
        let leg = self.stands() / 32.0;
        let across = side * self.shape.leg_at(side).x / 32.0 * 0.30;
        let home = |at: Vec3| {
            let mut p = at + yawq * Vec3::new(across, 0.0, -0.01);
            p.y = (d.ground)(p.x, p.z, d.pos.y + 0.55).0;
            p
        };
        let here = home(d.pos);
        if !self.placed {
            self.feet = [Foot { pos: here, yaw: d.yaw, from: here, from_yaw: d.yaw, t: 1.0, dur: 0.3, swing: false, pitch: 0.0, nrm: Vec3::Y }; 2];
            self.pel_y = Follow::at(self.rest.at(B::Pelvis).y + (here.y - d.pos.y) * 32.0);
            self.placed = true;
            self.phase = 0.4 * DOWN;
            self.works = Some(w);
            return;
        }
        let (t, class) = (w.clock, m.class);
        let up = matches!(d.stance, Stance::Stand | Stance::Crouch) && w.power[Fuse::Knees as usize] > 0.9;
        let g = &mut w.gait;
        let going = v > 0.10;
        let go = g.go.to((going || g.saves) as i32 as f32, 0.09, dt);
        let f = &mut self.feet[i];
        let period = 1.0 / (1.42 * (0.85 / leg.max(0.2)).sqrt().clamp(0.68, 1.45) * (0.92 + 0.22 * v.min(1.6)));
        let ahead = if going { v * DOWN * period * 0.5 } else { 0.0 };
        let off = f.pos - here;
        let far = Vec3::new(off.x, 0.0, off.z).length();
        if far > (0.55 * leg).max(ahead * 1.3 + 0.06) || off.y.abs() > 0.75 {
            (f.pos, f.from, f.yaw, f.from_yaw) = (here, here, d.yaw, d.yaw);
        } else if far > 0.10 + ahead * 1.05 && !going && up && self.phase < DOWN && !g.saves {
            // the rest of them has got away from it: a hop on the spot, to be under them again
            (g.saves, self.phase) = (true, 0.30 * DOWN);
        }
        f.nrm = f.nrm.lerp((d.ground)(f.pos.x, f.pos.z, f.pos.y + 0.35).1, 1.0 - (-dt / 0.045).exp()).normalize_or(Vec3::Y);
        let p = self.phase;
        let lift = (1.5 + 1.5 * v.min(1.6)) * if going { 1.0 } else { 0.55 } * match class { Class::Labor => 0.55, Class::Nandroid => 1.15, _ => 1.0 };
        let (mut rise, mut give) = (0.0f32, 0.0f32);
        let arms;
        if p < DOWN {
            if f.swing {
                f.swing = false;
                self.footfall = Some((i, v.max(1.0)));
                g.hops += 1;
                g.lunges = going && crate::rng::hash01(m.parts[0].map_or(1, |p| p.seed as u64), &[g.hops as i64, 5]) < 0.17;
            }
            let q = p / DOWN;
            // the knee gives as it lands; then it gathers itself, and is on its toes
            give = if q < 0.36 { 2.3 * (PI * q / 0.36).sin() } else { 0.0 } + if q > 0.46 { 2.9 * (PI * (q - 0.46) / 0.54).sin() } else { 0.0 };
            f.pitch = ((q - 0.80) / 0.20).max(0.0).powf(1.3) * 0.72 * go;
            arms = -0.7 * ease((q - 0.40) / 0.30) * (1.0 - ease((q - 0.72) / 0.22)) + ease((q - 0.76) / 0.24);
        } else {
            let u = (p - DOWN) / (1.0 - DOWN);
            if !f.swing {
                (f.swing, f.from, f.from_yaw) = (true, f.pos, f.yaw);
            }
            let left = (1.0 - u) * (1.0 - DOWN) * period;
            let land = home(d.pos + d.vel * left + fwd * ahead);
            f.pos = f.from.lerp(land, ease(u));
            // (drawn up under them on the way)
            f.pos.y += 0.050 * (PI * u).sin() * (self.shape.s).min(1.5);
            f.pos.y = f.pos.y.max((d.ground)(f.pos.x, f.pos.z, f.pos.y + 0.6).0);
            f.yaw = f.from_yaw + wrap(d.yaw - f.from_yaw) * ease(u);
            f.pitch = 0.72 * (1.0 - u * 1.7).max(0.0) - 0.10 * (PI * u).sin();
            rise = 4.0 * u * (1.0 - u) * lift;
            arms = 1.0 - ease(u / 0.85);
        }
        self.feet[1 - i] = self.feet[i];
        g.off[0] = arms * go;
        // how near they are to going over
        let near = drifts(t * 1.25, 4.0);
        let wild = g.wild.to(((near.abs() - 0.52) * 2.6).clamp(0.0, 1.0).max(0.75 * g.saves as i32 as f32) * (1.0 - g.rail.x.clamp(0.0, 1.0)), 0.12, dt);
        // (over its own foot, and only just in time with it: down in the knee, and up again)
        let ahead = g.lunge.to((g.lunges && g.rail.x < 0.5) as i32 as f32, 0.085, dt).clamp(0.0, 1.0);
        let k = self.shape.s;
        let a = &mut w.take;
        a.hips.z -= 2.4 * ahead;
        a.tip[0] += 9.0 * ahead;
        a.back[0] += 11.0 * ahead;
        a.head[0] -= 13.0 * ahead;
        a.hop += rise * k * go.max((p >= DOWN) as i32 as f32);
        a.drop += (give * (1.0 + 0.5 * ahead) + 1.1 * ahead) * go;
        let flies = (p >= DOWN) as i32 as f32;
        a.tip[0] += (4.0 + 3.0 * give * 0.6 - 5.0 * flies * (p - DOWN)) * go;
        a.back[0] += (5.0 + 2.6 * give - 7.0 * arms) * go;
        // the hip with nothing under it is carried high, and the back makes up for it
        a.tip[2] += 5.5 * side + 3.0 * near * (1.0 - 0.5 * go);
        a.tip[0] += 2.2 * drifts(t, 9.0) + 5.0 * wild * (t * 9.5).sin();
        a.back[2] += -2.5 * side - 6.5 * near - 5.0 * wild * (t * 9.5).cos();
        let heel = g.heel.x * (g.rail_side as f32 * 2.0 - 1.0);
        a.tip[2] += 0.35 * heel;
        a.back[2] += 0.65 * heel;
        a.head[2] += 2.5 * side + 3.0 * near - 0.7 * heel;
        a.hips.x += -0.5 * side;
        self.works = Some(w);
    }

    /// Something to hold on to: on either side, no further off than an arm, at a height for a hand.
    fn seek(&self, d: &Drive, i: usize, fwd: Vec3) -> Option<(Vec3, Vec3)> {
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        let yawq = Quat::from_rotation_y(d.yaw);
        let out = yawq * Vec3::new(side, 0.0, 0.0);
        let q = self.shape.arm_at(side);
        let (sh, long) = ((q.joint + 0.0) / 32.0, self.span(i) / 32.0);
        let from = d.pos + fwd * 0.16;
        let high = |r: f32, up: f32| { let p = from + out * r; (d.ground)(p.x, p.z, d.pos.y + up).0 - d.pos.y };
        let (near, most) = (q.x / 32.0 + 0.06, q.x / 32.0 + long * 0.86);
        let mut r = near;
        while r <= most {
            let h = high(r, 0.55);
            if (0.42 * sh..1.30).contains(&h) {
                // (as near as may be, where it begins)
                let (mut a, mut b) = ((r - 0.07).max(near - 0.07), r);
                for _ in 0..4 {
                    let c = (a + b) * 0.5;
                    if (0.42 * sh..1.30).contains(&high(c, 0.55)) { b = c } else { a = c }
                }
                let tall = high(b + 0.04, 1.6);
                let (p, n) = if tall > h + 0.25 || h > sh * 0.92 {
                    // a wall: flat against it
                    (from + out * (b - 0.02) + Vec3::Y * (sh * 0.80).min(tall.max(h) - 0.06), -out)
                } else {
                    (from + out * (b + 0.07) + Vec3::Y * h, Vec3::Y)
                };
                let reach = p - (d.pos + out * q.x / 32.0 + Vec3::Y * sh);
                // (one leans over to it as well, if one has to)
                return (reach.length() < long * 1.02 + 0.15).then_some((p, n));
            }
            r += 0.07;
        }
        None
    }
    /// A hand along whatever stands beside them, hop by hop.
    pub(super) fn holds_on(&mut self, pose: &mut Pose, fr: &mut Frames, dt: f32, d: &Drive, local: &dyn Fn(Vec3) -> Vec3) {
        let (Some(m), Some(mut w)) = (d.make, self.works.take()) else { return };
        let g = &mut w.gait;
        let v = Vec3::new(d.vel.x, 0.0, d.vel.z);
        let fwd = v.normalize_or_zero();
        let free = |a: &Animator, i: usize| m.works(i) && d.hold[i] == 0 && a.reels.taken(i) < 0.3 && d.arm.is_none() && a.act_w < 0.5 && w.power[Fuse::Arms as usize] > 0.6;
        g.rail_t -= dt;
        if self.plan.way != Way::Hop || is_special(d.stance) || !matches!(d.stance, Stance::Stand | Stance::Crouch) {
            g.rail_at = None;
        } else if let Some((p, _)) = g.rail_at {
            // left behind, or in front of them: the next one, when they are off the ground
            let i = g.rail_side;
            let q = self.shape.arm_at(i as f32 * 2.0 - 1.0);
            let sh = d.pos + Quat::from_rotation_y(d.yaw) * Vec3::new((i as f32 * 2.0 - 1.0) * q.x, q.joint, 0.0) / 32.0;
            let gone = (p - sh).dot(fwd);
            if gone < -0.12 && self.phase >= DOWN || (p - sh).length() > self.span(i) / 32.0 * 1.10 + 0.17 || !free(self, i) || g.rail_t < 0.0 && v.length() < 0.1 {
                g.rail_at = if free(self, i) { self.seek(d, i, fwd) } else { None };
                g.rail_t = 0.8;
            }
        } else if g.rail_t < 0.0 {
            g.rail_t = 0.22;
            for i in [m.works(2) as usize, m.works(3) as usize] {
                // (first on the side where there is no leg)
                if g.rail_at.is_none() && free(self, i) {
                    if let Some(q) = self.seek(d, i, fwd) {
                        (g.rail_at, g.rail_side) = (Some(q), i);
                        g.treads[i].put(q.0);
                    }
                }
            }
        }
        let i = g.rail_side;
        let on = g.rail.to(g.rail_at.is_some() as i32 as f32, 0.10, dt).clamp(0.0, 1.0);
        if let Some((p, n)) = g.rail_at {
            let r = 1.0 - (-dt / 0.055).exp();
            let q = &mut g.treads[i];
            // (it leaves one place before it is at the next)
            let far = (p - q.at).length();
            q.at = q.at.lerp(p + n * (far * 0.35).min(0.07), r);
            q.from = n;
        }
        if on < 0.01 {
            g.heel = Follow::default();
        } else {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let q = g.treads[i];
            let short = (local(q.at) - fr.pos(B::arm(side)[1])).length() - self.span(i) * 0.96;
            g.heel.to((g.heel.x + 2.4 * short).clamp(0.0, 15.0) * g.rail_at.is_some() as i32 as f32, 0.12, dt);
            let (p, flat) = (local(q.at), q.from.y > 0.5);
            let thick = if flat { Vec3::Y } else { (Quat::from_rotation_y(d.yaw).inverse() * q.from).normalize_or(Vec3::Y) } * 0.9 * self.shape.s;
            if flat {
                self.plant(pose, fr, side, p + thick, Vec3::new(side * 0.35, 0.0, -0.94), on, 0.10, A::Tgt);
            } else {
                self.reach(pose, fr, side, p + thick, on, P::Auto, 0.05, A::Tgt);
                self.palm_to(pose, fr, side, -thick.normalize_or(Vec3::X), on);
            }
            g.held[i] = g.held[i].max(on);
        }
        self.works = Some(w);
    }
    /// Turn a hand so that its palm looks along `n`, the fingers up and ahead.
    fn palm_to(&self, pose: &mut Pose, fr: &mut Frames, side: f32, n: Vec3, k: f32) {
        let [_, _, fa, ha, fi, _] = B::arm(side);
        let up = Vec3::new(0.0, 0.82, -0.57);
        let y = -(up - n * up.dot(n)).normalize_or(Vec3::NEG_Y);
        let x = n * -side;
        let h = Quat::from_mat3(&glam::Mat3::from_cols(x, y, x.cross(y)));
        let q = clamp_rot(fr.rot(fa).inverse() * h, 1.5);
        pose.rot[ha.i()] = pose.rot[ha.i()].slerp(q, k);
        pose.rot[fi.i()] = pose.rot[fi.i()].slerp(rz(-side * 4.0), k);
        fr.update_from(&self.rest, pose, ha.i());
    }

    /// A hand flat on the ground, or on whatever `p` is on, with its fingers along `f`: put down on its palm, and not on the ends
    /// of its fingers. `grip`: how far they are drawn in.
    #[allow(clippy::too_many_arguments)]
    fn plant(&self, pose: &mut Pose, fr: &mut Frames, side: f32, p: Vec3, f: Vec3, w: f32, grip: f32, a: A) {
        let [_, ua, fa, ha, fi, _] = B::arm(side);
        let long = self.hand_len(side > 0.0);
        let wrist = p - f * long * 0.45;
        let out = (wrist - fr.pos(ua)).normalize_or(Vec3::NEG_Y);
        self.reach(pose, fr, side, wrist + out * long * 0.42, w, P::Down, grip, a);
        let x = Vec3::Y * side;
        let y = -(f - x * f.dot(x)).normalize_or(Vec3::NEG_Z);
        let h = Quat::from_mat3(&glam::Mat3::from_cols(x, y, x.cross(y)));
        let q = clamp_rot(fr.rot(fa).inverse() * h, 1.6);
        pose.rot[ha.i()] = pose.rot[ha.i()].slerp(q, w);
        pose.rot[fi.i()] = pose.rot[fi.i()].slerp(rz(-side * (3.0 + 70.0 * grip)), w);
        fr.update_from(&self.rest, pose, ha.i());
    }

    // ------------------------------------------------------------------------------------ rolling

    /// How far over the ground they are who touch it with nothing, as long as something holds them up there: metres.
    pub(super) fn floats(&self) -> f32 {
        let gear = self.works.as_ref().map_or(Gear::None, |w| w.gear);
        if gear == Gear::Hover { SKID.y * self.shape.s / 32.0 } else { 0.0 }
    }
    /// The ground under something that rolls, how the body goes over it, and how far each side of it has run.
    pub(super) fn rides(&mut self, dt: f32, d: &Drive) {
        let (Some(m), Some(mut w)) = (d.make, self.works.take()) else { return };
        let s = &self.shape;
        let k = s.s;
        let yawq = Quat::from_rotation_y(d.yaw);
        let inv = yawq.inverse();
        let live = w.live(Fuse::Knees);
        let (clock, feels) = (w.clock, w.live(Fuse::Waist));
        let g = &mut w.gait;
        let h = &mut g.hull;
        let (wide, long) = (s.leg_at(1.0).x.max(3.2 * k) / 32.0, (s.foot_len * 0.75).max(4.0 * k) / 32.0);
        let at = |x: f32, z: f32| { let p = d.pos + yawq * Vec3::new(x * wide, 0.0, z * long); (d.ground)(p.x, p.z, d.pos.y + 0.45).0 };
        let c = [at(-1.0, -1.0), at(1.0, -1.0), at(-1.0, 1.0), at(1.0, 1.0)];
        let floats = m.gear == Gear::Hover;
        // (as they were seen last: how much air there is under them)
        let lands = floats && m.parts[1].is_some_and(|p| (p.class, p.model) == BEAD);
        let under = if lands && live < 0.999 {
            let on = [B::ThighL, B::ThighR].map(|b| self.frames.skin(&self.rest, b.i()));
            [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].iter().map(|(x, z)| { let p = Vec3::new(SKID.x * x, SKID.y, SKID.z * z) * k; (on[0].transform_point3(p).y + on[1].transform_point3(p).y) * 0.5 }).fold(f32::MAX, f32::min)
        } else { 0.0 };
        // (no further than what it stands on can follow)
        let mid = (c.iter().sum::<f32>() / 4.0).clamp(d.pos.y - 0.30, d.pos.y + 0.30);
        let slope = [((c[0] + c[1] - c[2] - c[3]) * 0.5 / (2.0 * long)).atan(), ((c[1] + c[3] - c[0] - c[2]) * 0.5 / (2.0 * wide)).atan()].map(|a| a.clamp(-0.42, 0.42));
        let y = (mid - d.pos.y) * 32.0;
        let begins = !h.fresh;
        if begins {
            *h = Hull { y: Follow::at(y), tilt: slope.map(Follow::at), last: d.vel, yaw: d.yaw, fresh: true, ..Hull::default() };
        }
        let half = if floats { 0.16 } else { 0.05 };
        h.y.to(y, half, dt);
        for (f, a) in h.tilt.iter_mut().zip(slope) {
            f.to(a * if floats { 0.4 } else { 1.0 }, half * 1.2, dt);
        }
        // ---- what the way it goes does to the body on top of it
        let dv = inv * (d.vel - h.last).clamp_length_max(3.0);
        let round = wrap(d.yaw - h.yaw);
        (h.last, h.yaw) = (d.vel, d.yaw);
        let was = h.turn.x;
        let turn = h.turn.to((round / dt.max(1e-3)).clamp(-5.0, 5.0), 0.06, dt);
        // (back when it sets off, over the front when it stops, into a turn, and round after everything else)
        let (much, hz, damp) = match m.gear { Gear::Tracks => (1.60, 1.25, 0.32), Gear::Wheels => (2.40, 1.35, 0.26), Gear::Skirt => (1.60, 1.0, 0.36), _ => (2.2, 0.62, 0.42) };
        // what floats goes nose down to go anywhere; everybody else is left behind by their own feet
        let ahead = if floats { -dv.z * 0.62 } else { dv.z };
        h.lean.kick(Vec3::new(ahead * much, (turn - was) * 0.20 * much, dv.x * much * if floats { 1.0 } else { 2.6 }) * live);
        h.lean.step(hz, damp, dt);
        h.lean.x = h.lean.x.clamp(Vec3::splat(-0.30), Vec3::splat(0.30));
        h.dip.kick(Vec3::Y * dv.z.max(0.0) * 16.0 * live);
        h.dip.step(2.0, 0.34, dt);
        // ---- how far it has gone
        let speed = -(inv * d.vel).z;
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            // (turning to its left, the right side has further to go)
            h.gone[i] += speed * dt + round * side * wide;
        }
        // ---- and what of it is seen
        let v = speed.abs();
        let a = &mut w.take;
        let lean = h.lean.x * (180.0 / PI);
        let (l, up) = if m.gear == Gear::Skirt { (&mut a.back, 0.9) } else { (&mut a.tip, 0.62) };
        for (n, x) in [lean.x, lean.y, lean.z].into_iter().enumerate() {
            l[n] += x * up;
        }
        for (n, x) in [lean.x, lean.y, lean.z].into_iter().enumerate() {
            a.back[n] += x * (1.0 - up).max(0.25);
            a.head[n] -= x * 0.12;
        }
        a.drop += h.dip.x.y.clamp(-1.2, 2.6);
        match m.gear {
            // iron on stone: it is felt all the way up
            Gear::Tracks => {
                let shake = (v / 1.2).min(1.0) * live;
                a.drop += 0.16 * shake * ((clock * 61.0).sin() + 0.6 * (clock * 83.0).sin());
                a.tip[0] += 0.35 * shake * (clock * 47.0).sin();
            }
            // it hangs there, and never quite in the same place
            Gear::Hover => {
                a.drop -= (2.2 + 1.1 * (clock * 1.9).sin() + 0.5 * (clock * 3.1 + 1.0).sin()) * live;
                a.tip[2] += 2.2 * drifts(clock * 0.9, 2.0) * live;
                a.tip[0] += (1.8 * drifts(clock * 0.8, 5.0) + 4.0 * speed.clamp(-1.0, 1.8)) * live;
                a.hips.x += 0.8 * drifts(clock * 0.7, 7.0) * live;
                // the rotors run out: it comes down as fast as they let it, stands on what it has to stand on with a bump, and rocks. And when they turn again it goes up as it always does
                let [sunk, falls] = &mut h.sunk;
                if lands && live < 0.999 {
                    let room = (under - h.y.x + *sunk).max(0.0);
                    *falls += (300.0 * (1.0 - live) - 6.5 * *falls) * dt;
                    *sunk += *falls * dt;
                    // (whoever comes into sight dark has been down there for a while)
                    if begins && live < 0.01 { (*sunk, *falls) = (room, 0.0); }
                    if *sunk >= room {
                        (*sunk, *falls) = (room, if *falls > 9.0 { h.lean.kick(Vec3::new(0.05, 0.0, -0.09) * *falls); -0.28 * *falls } else { 0.0 });
                    }
                } else {
                    (*sunk, *falls) = (*sunk * (-1.5 * dt).exp(), 0.0);
                }
                a.drop += *sunk / k;
            }
            // to and fro, as whoever sweeps does
            Gear::Skirt => {
                let sweep = (v / 0.5).min(1.0) * live;
                a.back[1] += 7.0 * sweep * (clock * 2.6).sin();
                a.back[2] += 2.4 * sweep * (clock * 2.6 + 0.7).sin();
            }
            _ => {}
        }
        // (an engine that is running, a pump, a fan: nothing with a motor in it is quite still)
        a.drop += 0.05 * feels * (clock * 39.0).sin() * (m.gear != Gear::Hover) as i32 as f32;
        self.works = Some(w);
    }

    /// Where the hips of whoever does not stand on legs have to be, texels over where they are: what they would have been, if
    /// they do.
    pub(super) fn hips_of(&self, goal: f32, d: &Drive) -> f32 {
        let (Some(m), Some(w)) = (d.make, &self.works) else { return goal };
        let rest = self.rest.at(B::Pelvis).y;
        let k = self.shape.s;
        match self.plan.way {
            Way::Roll => w.gait.hull.y.x + rest - (w.take.drop + self.reels.take.drop) * k,
            Way::Stump if !self.plan.there[2] && !self.plan.there[3] => {
                let base = if d.stance == Stance::Sit { d.seat * 32.0 } else { ((d.ground)(d.pos.x, d.pos.z, d.pos.y + 0.3).0 - d.pos.y).clamp(-1.0, 1.0) * 32.0 };
                base + rest - 0.5 * k * self.squat_of(w)
            }
            Way::Legs | Way::Hop => {
                // back on her heels
                // (or on that heel; and on the higher of two)
                let fold = w.folded(m.class, self.plan.way) * !matches!(d.stance, Stance::Sit | Stance::Floor) as i32 as f32;
                let heel = |i: usize| { let side = i as f32 * 2.0 - 1.0; self.shape.leg_at(side).ankle * 0.9 + self.shape.leg(side, 6.0).hb * 0.55 };
                let low = [0, 1].into_iter().filter(|i| m.works(2 + i)).map(heel).fold(0.0, f32::max) + 2.6 * k;
                goal + (low - goal) * fold
            }
            _ => goal,
        }
    }
    fn squat_of(&self, w: &super::servo::Works) -> f32 {
        1.0 - w.live(Fuse::Waist)
    }

    /// The hips laid on what is under them. (Everything else rides on the hips.)
    pub(super) fn levelled(&self, pose: &mut Pose, d: &Drive) {
        let Some(w) = &self.works else { return };
        if self.plan.way != Way::Roll || d.make.is_none() {
            return;
        }
        let h = &w.gait.hull;
        let t = Quat::from_rotation_x(h.tilt[0].x) * Quat::from_rotation_z(h.tilt[1].x);
        let up = Vec3::Y * self.rest.at(B::Pelvis).y;
        pose.rot[B::Pelvis.i()] = t * pose.rot[B::Pelvis.i()];
        pose.shift += t * up - up;
    }
    /// A leg that does not carry them, or is not one: how it is held, from the thigh to the toes, and how much of that is so.
    /// Nothing, if it is a leg and stands.
    pub(super) fn idle_leg(&self, fr: &Frames, i: usize, d: &Drive) -> Option<([Quat; 4], f32)> {
        let (m, w) = (d.make?, self.works.as_ref()?);
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        let t = w.clock;
        let hips = fr.rot(B::Pelvis);
        match self.plan.way {
            Way::Roll => {
                // what it runs on stays on the ground, whatever the rest of it does
                let h = &w.gait.hull;
                let ground = Quat::from_rotation_x(h.tilt[0].x) * Quat::from_rotation_z(h.tilt[1].x);
                let q = if m.gear == Gear::Hover {
                    // (and what hangs under something that floats hangs)
                    let a = h.lean.x * -0.55;
                    ground * Quat::from_scaled_axis(Vec3::new(a.x, 0.0, a.z)) * rx(2.0 * (t * 1.7 + i as f32).sin())
                } else {
                    ground
                };
                Some(([hips.inverse() * q, Quat::IDENTITY, Quat::IDENTITY, Quat::IDENTITY], 1.0))
            }
            Way::Hop | Way::Legs if !m.works(2 + i) => {
                // a broken one is carried along, and swings; and where there is none, the place for it goes as it would
                let up = w.take.hop / self.shape.s.max(0.1);
                let swing = (7.0 * (t * 3.1).sin() + 2.2 * up) * w.live(Fuse::Knees);
                let mut q = [rz(side * 3.0) * rx(8.0 + 0.8 * swing), rx(-58.0 - swing), rx(-26.0), Quat::IDENTITY];
                // (and trails behind them when there is not that much room between the hip and the ground)
                let [th, sh, ft, _] = B::leg(side);
                let (ru, rl, hip, g) = (self.rest.at(sh) - self.rest.at(th), self.rest.at(ft) - self.rest.at(sh), fr.pos(th), self.shape.leg_at(side));
                let ankle = hip + hips * (q[0] * (ru + q[1] * rl));
                let low = ((d.ground)(d.pos.x, d.pos.z, d.pos.y + 0.4).0 - d.pos.y).clamp(-0.5, 0.5) * 32.0 + g.ankle + 0.42 * g.foot_len;
                if ankle.y < low {
                    let l = limb(hip, Vec3::new(ankle.x, low, ankle.z + 0.5 * (low - ankle.y)), hips * Vec3::new(side * 0.12, 0.0, -1.0), ru, rl, true);
                    (q[0], q[1]) = (hips.inverse() * l.upper, l.upper.inverse() * l.lower);
                }
                // (folded under them with the other when that gives; and sitting it lies there beside the other, and nobody could tell)
                let f = w.folded(m.class, self.plan.way) * !matches!(d.stance, Stance::Sit | Stance::Floor) as i32 as f32;
                Some((q, (1.0 - self.sit.x.clamp(0.0, 1.0)) * (1.0 - f)))
            }
            Way::Stump if !self.plan.there[2 + i] => Some(([Quat::IDENTITY; 4], 1.0)),
            _ => None,
        }
    }
    /// Folded up on her heels: where the sole goes, how it is tipped and which way the knee looks. The knee is on the ground as
    /// far ahead of the hip as the thigh has it, and the foot behind it on the ends of its toes, however long either of them is.
    pub(super) fn heels(&self, i: usize, hip: Vec3, d: &Drive, sole: &mut Vec3, pitch: &mut f32, knee: &mut Vec3) {
        let (Some(m), Some(w)) = (d.make, &self.works) else { return };
        let f = w.folded(m.class, self.plan.way);
        if f < 0.001 || matches!(d.stance, Stance::Sit | Stance::Floor) || !self.plan.way.walks() {
            return;
        }
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        let (g, k, [thigh, shin]) = (self.shape.leg_at(side), self.shape.s, self.bones_of(side));
        let ground = ((d.ground)(d.pos.x, d.pos.z, d.pos.y + 0.4).0 - d.pos.y).clamp(-0.5, 0.5) * 32.0;
        let down = (hip.y - ground - self.shape.leg(side, 13.0).hf * 0.9).clamp(-0.2 * thigh, 0.97 * thigh);
        let at = hip + Vec3::new(side * 0.20 * thigh, -down, -(0.96 * thigh * thigh - down * down).max(0.0).sqrt());
        let (tip, ball) = (1.30f32, g.foot_len * 0.42);
        let up = Quat::from_rotation_x(-tip) * Vec3::new(0.0, g.ankle, ball);
        let high = ground + 0.3 * k + up.y;
        let ankle = Vec3::new(at.x, high, at.z + (shin * shin - (high - at.y).powi(2)).max(0.0).sqrt());
        *sole = sole.lerp(ankle - up + Vec3::new(0.0, 0.0, ball), f);
        *pitch += (tip - *pitch) * f;
        *knee = knee.lerp((at - (hip + ankle) * 0.5).normalize_or(Vec3::NEG_Z), f);
    }

    /// A head laid down on whatever is under it, and not in it: the neck gives, whichever way is the shortest, as far as that
    /// takes. `floor`: how high that is, texels; `w`: how much of it is done; `was`: how far it had given a moment ago, and what
    /// comes back is how far it has now (forward, 0, over: radians).
    pub(super) fn rests(&self, q: &mut Pose, floor: f32, w: f32, was: Vec3) -> Vec3 {
        let s = &self.shape;
        let (hh, hw, hd) = (s.head_h, s.head_w * 0.5 - 0.3, s.head_d * 0.5 - 0.3);
        let (neck, head) = (q.rot[B::Neck.i()], q.rot[B::Head.i()]);
        let turned = |a: Vec3| (neck * Quat::from_scaled_axis(a * 0.6), head * Quat::from_scaled_axis(a * 0.4));
        // (nothing moves but the neck and what is on it)
        let at = |r: Quat, b: B| glam::Affine3A::from_rotation_translation(r, self.rest.at(b) - self.rest.at(PARENT[b.i()]));
        let chest = Frames::solve(&self.rest, q).0[PARENT[B::Neck.i()].i()];
        let short = |a: Vec3| {
            let (n, h) = turned(a);
            let m = chest * at(n, B::Neck) * at(h, B::Head);
            let mut y = f32::MAX;
            for x in [-hw, hw] {
                for z in [-hd, hd] {
                    y = y.min(m.transform_point3(Vec3::new(x, 0.8, z)).y).min(m.transform_point3(Vec3::new(x, hh - 0.4, z)).y);
                }
            }
            floor - y
        };
        let mut a = was;
        let mut far = short(a);
        if a != Vec3::ZERO && far < 0.0 {
            // further than it has to: back again the way it came
            let way = a.normalize_or_zero();
            let much = (short(a - way * 0.04) - far) / 0.04;
            a -= way * if much > 0.6 { -far / much } else { 0.1 }.min(0.2).min(a.length());
            far = short(a);
        }
        for _ in 0..7 {
            if far <= 0.05 || a.length() > 1.7 {
                break;
            }
            // which way there is the most to be had for the least
            let way = Vec3::new(far - short(a + Vec3::X * 0.04), 0.0, far - short(a + Vec3::Z * 0.04)) / 0.04;
            let much = way.length();
            if much < 0.6 {
                break;
            }
            a += way / much * (far / much).min(0.40);
            far = short(a);
        }
        let (n, h) = turned(a);
        (q.rot[B::Neck.i()], q.rot[B::Head.i()]) = (neck.slerp(n, w), head.slerp(h, w));
        a
    }

    /// What turns under something that rolls. Of the bones a leg has, a body with no legs has no other use for them: `Shin`
    /// goes round once for every time its own height is run out on the ground, `Foot` and `Toe` likewise with theirs, each
    /// about where its joint is when it stands still. Under a sweeper the `Toe` bones go round upright, as brushes do.
    pub(super) fn wheels(&mut self, d: &Drive) {
        let (Some(m), Some(w)) = (d.make, &self.works) else { return };
        if self.plan.way != Way::Roll {
            return;
        }
        let g = &w.gait.hull;
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let [th, sh, ft, to] = B::leg(side);
            let base = self.frames.0[th.i()] * glam::Affine3A::from_translation(-self.rest.at(th));
            let floor = self.shape.leg_at(side).sole;
            for b in [sh, ft, to] {
                let at = self.rest.at(b);
                let r = ((at.y - floor) / 32.0).max(0.02);
                let q = if m.gear == Gear::Hover {
                    Quat::IDENTITY
                } else if m.gear == Gear::Skirt && b == to {
                    Quat::from_rotation_y(side * (w.clock * 5.5 * w.live(Fuse::Waist) + g.gone[i] * 9.0) % TAU)
                } else {
                    Quat::from_rotation_x(-(g.gone[i] / r) % TAU)
                };
                self.frames.0[b.i()] = base * glam::Affine3A::from_rotation_translation(q, at);
            }
        }
    }
    /// How far whatever is on its left and on its right has run, metres: for the belts of something that goes on tracks, and
    /// for the marks it leaves. Nought for whoever does not roll.
    pub fn rolled(&self) -> [f32; 2] {
        self.works.as_ref().map_or([0.0; 2], |w| w.gait.hull.gone)
    }

    // ------------------------------------------------------------------------------------ sitting on the end of itself

    /// Whoever sits on the ends of their hips holds themselves up with whatever hands they have to spare. And whoever goes about
    /// lower than their arms are long, because the arms were made for somebody else, carries them folded: elbows out, hands
    /// clear of the ground.
    pub(super) fn props(&mut self, pose: &mut Pose, fr: &mut Frames, dt: f32, d: &Drive) {
        let (Some(m), Some(mut w)) = (d.make, self.works.take()) else { return };
        let here = self.plan.way == Way::Stump && !is_special(d.stance) && !(self.plan.there[2] && self.plan.there[3]);
        let rolls = self.plan.way == Way::Roll && !is_special(d.stance);
        let mut short = f32::MIN;
        let live = w.live(Fuse::Arms);
        for i in 0..2 {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let clip = self.act.clip().is_some_and(|c| !self.track(c, i, false).is_empty());
            let k = self.shape.s;
            let q = self.shape.arm_at(side);
            let seat = if d.stance == Stance::Sit && !rolls { d.seat * 32.0 } else { 0.0 };
            let p = Vec3::new(side * (q.x + 1.6 * k), 0.0, if m.works(1 - i) { 0.4 } else { -2.0 } * k);
            let gy = if seat > 0.0 { seat } else { let c = d.pos + Quat::from_rotation_y(d.yaw) * p / 32.0; ((d.ground)(c.x, c.z, d.pos.y + 0.4).0 - d.pos.y).clamp(-0.6, 0.6) * 32.0 };
            let sh = fr.pos(B::arm(side)[1]);
            let low = rolls && self.has_arm(i) && sh.y - gy < self.span(i) * 1.04;
            // (from the moment it is wanted for something it is the arm's own works that lift it, or it would be there at once)
            let spare = d.hold[i] == 0 && d.arm.is_none() && self.reels.taken(i) < 0.3 && !(clip && (self.act_w > 0.25 || self.act_t < 0.25));
            let free = here && m.works(i) && spare && live > 0.5 || low && (spare || live <= 0.5);
            let on = w.gait.prop[i].to(free as i32 as f32, 0.13, dt).clamp(0.0, 1.0);
            w.gait.held[i] = if here { on * free as i32 as f32 } else { 0.0 };
            if on < 0.01 {
                continue;
            }
            if rolls {
                let long = self.span(i);
                // (it sways a little with whatever it is on)
                let sway = w.gait.hull.lean.x;
                let goal = Vec3::new(side * (sh.x.abs() + 0.16 * long), gy + (2.4 * k).max(0.10 * long), sh.z - 0.40 * long - 6.0 * sway.x * k);
                self.reach(pose, fr, side, goal, on, P::Down, 0.30, A::Back);
                continue;
            }
            let goal = Vec3::new(p.x, gy + 0.9 * k, p.z);
            // (flat, the wrist is where the reaching ends)
            short = short.max((goal + Vec3::Z * self.hand_len(i == 1) * 0.45 - sh).length() - (self.span(i) - self.hand_len(i == 1) * 0.45) * 0.985);
            self.plant(pose, fr, side, goal, Vec3::new(side * 0.30, 0.0, -0.95), on, 0.05, A::Back);
        }
        // short of the ground: the back bends by as much as is missing, and no more than that
        let g = &mut w.gait;
        g.bow_goal = if here && short > f32::MIN { (g.bow.x + short * 3.2).clamp(0.0, 34.0) } else { 0.0 };
        g.bow.to(g.bow_goal, 0.16, dt);
        self.works = Some(w);
    }
    /// What it takes to stay up on that: added to `Works::take` before anything is bent.
    pub(super) fn sits_up(&mut self, d: &Drive) {
        let (Some(m), Some(w)) = (d.make, &mut self.works) else { return };
        if self.plan.way != Way::Stump {
            return;
        }
        let t = w.clock;
        let hands = [m.works(0), m.works(1)];
        let live = w.live(Fuse::Waist);
        let bow = w.gait.bow.x;
        let a = &mut w.take;
        a.back[0] += bow * 0.70;
        a.tip[0] += bow * 0.45;
        a.head[0] -= bow * 0.80;
        // the fewer hands, the less there is to stay up with
        let sway = match hands { [true, true] => 0.5, [false, false] => 3.2, _ => 1.5 } * live;
        a.back[2] += sway * drifts(t * 0.9, 3.0) + if hands[0] != hands[1] { if hands[1] { 6.0 } else { -6.0 } } else { 0.0 };
        a.back[0] += 0.8 * sway * drifts(t * 0.8, 6.0);
        a.tip[2] += 0.9 * sway * drifts(t * 0.9 - 0.5, 3.0);
        if hands == [false; 2] {
            // and with nothing at all to do it with, whoever is beside themselves rocks
            let up = (d.mood.fear + d.mood.anger + 0.8 * d.mood.sadness + 0.5 * d.mood.grief).min(1.0) * live;
            a.back[0] += 11.0 * up * (t * 7.4).sin();
            a.tip[0] += 5.0 * up * (t * 7.4 - 0.6).sin();
        }
    }

    // ------------------------------------------------------------------------------------ on its front

    /// Flat on the belly, and forward on the hands. What legs there are come along.
    fn haul(&mut self, q: &mut Pose, dt: f32, d: &Drive, m: &Make, v: f32) {
        let Some(mut w) = self.works.take() else { return };
        let s = self.shape.clone();
        let k = s.s;
        let hip = self.rest.at(B::Pelvis).y;
        let t = w.clock;
        let yawq = Quat::from_rotation_y(d.yaw);
        let local = |p: Vec3| yawq.inverse() * (p - d.pos) * 32.0;
        let hands = [m.works(0), m.works(1)];
        let both = hands == [true; 2];
        // both at once and all of its weight behind them, or one after the other
        let heaves = both && m.class == Class::Labor;
        let off = if both && !heaves { [0.0, 0.5] } else { [0.0, 0.0] };
        let mv = w.gait.go.to((v > 0.05) as i32 as f32, 0.14, dt).clamp(0.0, 1.0);
        let live = w.live(Fuse::Arms);
        let p = self.phase;
        let at = [0, 1].map(|i| (p + off[i]).fract());
        // how hard each hand is pulling
        let pull = [0, 1].map(|i| if hands[i] && at[i] < PULLS { (PI * at[i] / PULLS).sin() } else { 0.0 } * mv);
        let up = (pull[0].max(pull[1]) * 0.75 + 0.25 * (1.0 - mv) * 2.2).min(1.0) * live;
        let round = (pull[1] - pull[0]) * if both { 1.0 } else { 1.5 };
        let stroke = self.stroke(m);
        // they go on in jerks: so far with every pull, and in between nothing
        let beat = if both && !heaves { (p * 2.0).fract() } else { p };
        let each = stroke / PULLS * if both && !heaves { 0.5 } else { 1.0 };
        let surge = ((ease(beat / 0.66) - beat) * each * 0.62).clamp(-0.10, 0.10) * 32.0 * mv;
        let deep = s.torso(4.0).hf.max(s.torso(11.0).hf);
        let slide = Vec3::new(0.7 * k * round, 0.0, 8.0 * k - surge);
        q.shift = Vec3::new(slide.x, deep + 0.4 * k - hip, slide.z);
        q.rot[B::Pelvis.i()] = euler([88.0, 5.0 * round, -5.0 * round]);
        q.rot[B::Spine.i()] = euler([-7.0 - 9.0 * up, 5.0 * round, 4.0 * round]);
        q.rot[B::Chest.i()] = euler([-9.0 - 12.0 * up, 9.0 * round, 9.0 * round]);
        for i in 0..2 {
            if !self.plan.there[2 + i] {
                continue;
            }
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let [th, sh, ft, _] = B::leg(side);
            // a leg that is any use pushes; one that is not is brought along
            let kick = if m.works(2 + i) { (((p + 0.5 * (1 - i) as f32) * TAU).sin()).max(0.0) * mv } else { 0.0 };
            q.rot[th.i()] = rz(side * (7.0 + 38.0 * kick)) * rx(2.0 + 26.0 * kick);
            q.rot[sh.i()] = rx(-5.0 - 74.0 * kick);
            q.rot[ft.i()] = rx(-54.0 + 20.0 * kick) * ry(side * if m.works(2 + i) { -8.0 } else { -34.0 });
        }
        let low = self.lowest_of(&Frames::solve(&self.rest, q), false).1 - 0.15 * k;
        q.shift.y -= low;
        let mut fr = Frames::solve(&self.rest, q);
        // ---- the hands, each where it was put until it is taken up again
        let flat = Vec3::new(d.vel.x, 0.0, d.vel.z);
        let fwd = if v > 0.03 { flat / v } else { yawq * Vec3::NEG_Z };
        let period = 1.0 / (v * PULLS / stroke).clamp(0.10, 1.5);
        let from = 8.0 * k - (s.shoulder - s.hip) * 0.98;
        for i in [0, 1] {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            w.gait.held[i] = 0.0;
            if !self.plan.there[i] {
                continue;
            }
            let long = self.span(i);
            let sh = fr.pos(B::arm(side)[1]);
            let out = s.arm_at(side).x + 1.4 * k;
            if !hands[i] || live < 0.4 {
                // it is only something that hangs there: along the side, the back of the hand on the ground
                let y = ((d.ground)(d.pos.x, d.pos.z, d.pos.y + 0.4).0 - d.pos.y) * 32.0;
                let p = Vec3::new(side * (out + 1.0 * k), y.clamp(-8.0, 8.0) + 0.8 * k, sh.z + long * 0.90);
                self.reach(q, &mut fr, side, p, 1.0, P::Up, 0.35, A::Back);
                w.gait.treads[i].live = false;
                continue;
            }
            // from as far ahead as it reaches to nearly under the shoulder
            let mid = long * 0.50;
            let put = |z: f32| {
                let mut p = d.pos + yawq * Vec3::new(side * out, 0.0, from - z) / 32.0;
                p.y = (d.ground)(p.x, p.z, d.pos.y + 0.5).0;
                p
            };
            let mut tr = w.gait.treads[i];
            let left = (1.0 - at[i]).max(0.0) * period;
            let mut land = put(mid) + (flat * left + fwd * stroke * 0.5) * mv;
            land.y = (d.ground)(land.x, land.z, d.pos.y + 0.5).0;
            let far = Vec3::new(tr.at.x - put(mid).x, 0.0, tr.at.z - put(mid).z).length();
            if !tr.live || far > long / 32.0 * 1.1 {
                tr.put(put(mid + (0.5 - (at[i] / PULLS).min(1.0)) * stroke * 32.0 * mv));
            }
            if tr.go(if mv > 0.05 { at[i] } else { 0.0 }, PULLS, land, 0.10 * k) && mv > 0.3 {
                self.footfall = Some((i, 0.35 + 0.3 * (m.class == Class::Labor) as i32 as f32));
            }
            w.gait.treads[i] = tr;
            let g = local(tr.at) + Vec3::Y * 0.9 * k;
            self.plant(q, &mut fr, side, g, Vec3::new(-side * 0.18, 0.0, -0.98), 1.0, 0.05 + 0.30 * pull[i], A::Back);
            w.gait.held[i] = 1.0;
        }
        fr = Frames::solve(&self.rest, q);
        // the head held up, to see where they are going; and let down again between one pull and the next
        let lie = w.live(Fuse::Neck);
        let nod = w.own.as_ref().map_or([0.0; 3], |o| o.now().head());
        self.works = Some(w);
        self.look(q, &fr, dt, d, [-10.0 + 6.0 * (1.0 - up) + 2.0 * (t * 1.1).sin() + nod[0], nod[1], 5.0 * round + nod[2]], Vec3::ZERO);
        if lie < 0.99 {
            // (on its cheek)
            for (b, e) in [(B::Neck, [-12.0, 24.0, 4.0]), (B::Head, [-6.0, 42.0, 6.0])] {
                q.rot[b.i()] = euler(e).slerp(q.rot[b.i()], lie);
            }
        }
    }

    // ------------------------------------------------------------------------------------ on all fours

    /// On hands and feet, as it was built to: corner and corner when it hurries, one after another when it does not. It sits
    /// as a dog does.
    fn trot(&mut self, q: &mut Pose, dt: f32, d: &Drive, v: f32) {
        /// how far up from the flat a hand is held that is bent back at the wrist, so that the whole of it lies there: its fingers hang a little of themselves
        const LAID: f32 = 0.24;
        let Some(mut w) = self.works.take() else { return };
        let s = self.shape.clone();
        let k = s.s;
        let rest = self.rest.at(B::Pelvis);
        let t = w.clock;
        let yawq = Quat::from_rotation_y(d.yaw);
        let local = |p: Vec3| yawq.inverse() * (p - d.pos) * 32.0;
        let going = ease(v / 0.35);
        let live = w.live(Fuse::Knees);
        let sits = matches!(w.asked, Stance::Sit | Stance::Floor | Stance::Kneel);
        let sit = w.gait.haunch.to(sits as i32 as f32, 0.14, dt).clamp(0.0, 1.0) * (1.0 - going);
        // ---- how high each end of it is carried
        let legs = [-1.0f32, 1.0].map(|side| self.long_leg(side) + s.leg_at(side).ankle);
        let leg = legs[0].min(legs[1]);
        let arm = self.span(0).min(self.span(1));
        let crouch = if matches!(w.asked, Stance::Crouch | Stance::Crawl) { 0.72 } else { 1.0 };
        let sink = 1.0 - live;
        let trunk = (self.rest.at(B::UArmL).y - self.rest.at(B::ThighL).y).max(4.0);
        let shoulder = (arm * (0.94 - 0.04 * going) * crouch) * (1.0 - 0.66 * sink) + 0.6 * k * sink;
        // (legs that are too long for the arms go with bent knees, or it would have its face on the ground)
        let hip = (leg * (0.90 - 0.05 * going) * crouch).min(shoulder + trunk * 0.12) * (1.0 - 0.55 * sit) * (1.0 - 0.74 * sink) + 1.2 * k * sink;
        let rake = ((shoulder - hip) / trunk).clamp(-0.72, 0.92).asin().to_degrees();
        // ---- the beat of it
        let fr2 = v * v / (9.81 * (leg / 32.0));
        let quick = ease((fr2 - 0.25) / 0.35);
        // hands left and right, feet left and right: how far round each is ahead of the beat
        let (walk, trot) = ([0.75f32, 0.25, 0.0, 0.5], [0.5f32, 0.0, 0.0, 0.5]);
        let duty = 0.68 - 0.18 * quick;
        for i in 0..4 {
            let to = if quick > 0.5 { trot[i] } else { walk[i] };
            let x = (to - w.gait.off[i] + 0.5).rem_euclid(1.0) - 0.5;
            w.gait.off[i] = (w.gait.off[i] + x * (dt * 4.0).min(1.0)).rem_euclid(1.0);
        }
        let ph = self.phase * TAU;
        let bob = (2.0 * ph + 0.6).sin() * (0.35 + 0.65 * quick) * k * going;
        let ribs = 0.8 * (t * 2.3).sin() * (1.0 - going) * w.live(Fuse::Waist);
        let zh = trunk * 0.5;
        q.shift = Vec3::new(0.35 * k * ph.sin() * going, hip + (rest.y - self.rest.at(B::ThighL).y) + bob - rest.y, zh - rest.z - 4.0 * k * sit);
        q.rot[B::Pelvis.i()] = euler([90.0 - rake + 5.0 * sit, 3.0 * ph.cos() * going, 2.4 * ph.sin() * going]);
        // (and what only this one does: as much of it as a back has that bears on both ends)
        let own = w.own.as_ref().map_or(Default::default(), |o| *o.now());
        let (back, nod) = (own.back().map(|v| 0.4 * v), own.head());
        q.rot[B::Spine.i()] = euler([-3.0 + 3.0 * (2.0 * ph).sin() * quick * going + 9.0 * sit + back[0], -3.0 * ph.cos() * going + back[1], back[2]]);
        q.rot[B::Chest.i()] = euler([-4.0 - ribs + 8.0 * sit, -2.0 * ph.cos() * going, -2.0 * ph.sin() * going]);
        q.shift.y -= own.drop() * 0.7 * k;
        let mut fr = Frames::solve(&self.rest, q);
        // ---- four feet
        let flat = Vec3::new(d.vel.x, 0.0, d.vel.z);
        let fwd = if v > 0.05 { flat / v } else { Vec3::ZERO };
        let long = (2.3 * leg / 32.0 * fr2.max(0.012).powf(0.30)).max(leg / 64.0);
        let period = 1.0 / (v / long).clamp(0.33, 4.5);
        let ends = [fr.pos(B::UArmL), fr.pos(B::UArmR), fr.pos(B::ThighL), fr.pos(B::ThighR)];
        let lifted = if going < 0.5 { self.paw() } else { None };
        for i in 0..4 {
            let side = if i % 2 == 0 { -1.0f32 } else { 1.0 };
            if !self.plan.there[i] {
                continue;
            }
            // under its own end of the body, and with the haunches down a little ahead of that
            let z = if i < 2 { ends[i].z - 0.8 * k } else { zh - 0.4 * k - (4.0 * k + leg * 0.20) * sit };
            let x = if i < 2 { s.arm_at(side).x * 0.86 } else { s.leg_at(side).x + 0.7 * k * sit };
            let home = |p: Vec3| {
                let mut p = p + yawq * Vec3::new(side * x, 0.0, z) / 32.0;
                p.y = (d.ground)(p.x, p.z, d.pos.y + 0.5).0;
                p
            };
            let here = home(d.pos);
            let u = (self.phase + w.gait.off[i]).fract();
            let mut tr = w.gait.treads[i];
            let far = Vec3::new(tr.at.x - here.x, 0.0, tr.at.z - here.z).length();
            let ahead = v * duty * period * 0.5;
            if !tr.live || far > (0.62 * leg / 32.0).max(ahead * 1.4 + 0.08) || (tr.at.y - here.y).abs() > 0.8 {
                tr.put(here);
            }
            if v > 0.10 {
                let land = home(d.pos + flat * (1.0 - u) * period + fwd * ahead);
                if tr.go(u, duty, land, leg / 32.0 * (0.11 + 0.10 * quick)) {
                    self.footfall = Some((i % 2, v));
                }
            } else {
                // standing: whichever is furthest from where it ought to be takes a step
                let other = (0..4).any(|n| n != i && w.gait.treads[n].up);
                if tr.up || far > 0.075 && !other {
                    let n = if tr.up { (tr.u + dt / 0.26).min(1.0) } else { 0.0 };
                    tr.go(0.5 + 0.5 * n, 0.5, here, 0.05);
                    if n >= 1.0 {
                        tr.put(here);
                    }
                } else {
                    tr.at.y += (here.y - tr.at.y) * (1.0 - (-dt / 0.05).exp());
                }
            }
            w.gait.treads[i] = tr;
            let to = local(tr.at);
            if i < 2 {
                w.gait.held[i] = 1.0;
                // (one of them can be spared for a moment, by whoever stands still)
                let up = w.gait.prop[i].to(if lifted == Some(i) { self.act_w } else { 0.0 }, 0.09, dt).clamp(0.0, 1.0);
                // (a paw is put down. A hand is laid there, flat, with the wrist bent right back, and the arm stands on it)
                let laid = d.make.and_then(|m| m.parts[2 + i]).is_some_and(|l| l.class != crate::droid::Class::Misc) as u8 as f32 * (1.0 - up);
                let goal = to + Vec3::new(0.0, 0.9 * k + (3.0 * k + 0.7 * self.hand_len(i == 1)) * up, -4.5 * k * up);
                self.plant(q, &mut fr, side, goal, Vec3::new(0.0, LAID * laid - 0.8 * up, -1.0).normalize(), 1.0, 0.10 + 0.3 * up - 0.14 * laid, A::Floor);
            } else {
                let [th, sh, ft, toe] = B::leg(side);
                let g = s.leg_at(side);
                let air = if tr.up { (PI * tr.u).sin() } else { 0.0 };
                let pitch = 0.62 * air + 0.10 * going;
                let ankle = to + Quat::from_rotation_x(-pitch) * Vec3::new(0.0, g.ankle, 0.0) + Vec3::Y * pitch.sin() * g.foot_len * 0.3;
                // (the lower it is, the further its knees stick out on either side)
                let low = sit.max(sink).max(0.5 * (crouch < 1.0) as i32 as f32);
                let l = folds(fr.pos(th), ankle, Vec3::new(side * (0.10 + 0.75 * low), 0.95 * low, -1.0), self.rest.at(sh) - self.rest.at(th), self.rest.at(ft) - self.rest.at(sh), true);
                q.rot[th.i()] = fr.rot(B::Pelvis).inverse() * l.upper;
                q.rot[sh.i()] = l.upper.inverse() * l.lower;
                q.rot[ft.i()] = clamp_rot(l.lower.inverse() * Quat::from_rotation_x(-pitch), 1.4);
                q.rot[toe.i()] = Quat::from_rotation_x(pitch.clamp(0.0, 0.7));
            }
        }
        fr = Frames::solve(&self.rest, q);
        let neck = w.live(Fuse::Neck);
        self.works = Some(w);
        self.look(q, &fr, dt, d, [-8.0 * (1.0 - sit) + nod[0], nod[1], nod[2]], Vec3::ZERO);
        if neck < 0.99 {
            // (its chin on the ground, and its head a little to one side)
            let to = clamp_rot(Frames::solve(&self.rest, q).rot(B::Chest).inverse() * euler([13.0, 12.0, 14.0]), 1.9);
            let half = Quat::IDENTITY.slerp(to, 0.38);
            for (b, r) in [(B::Neck, half), (B::Head, half.inverse() * to)] {
                q.rot[b.i()] = r.slerp(q.rot[b.i()], neck);
            }
        }
    }
    /// Which of its hands it is doing something with, if it is only one.
    fn paw(&self) -> Option<usize> {
        let c = self.act.clip()?;
        let has = [0, 1].map(|i| !self.track(c, i, false).is_empty());
        match has { [true, false] => Some(0), [_, true] => Some(1), _ => None }
    }

    // ------------------------------------------------------------------------------------ only a head

    /// A head by itself, on the end of its neck or however it has come to lie. Nothing about it can be moved but the eyes, and
    /// a ring in the neck that was never meant to carry anything.
    fn only_head(&mut self, q: &mut Pose, dt: f32, d: &Drive, m: &Make) {
        let Some(mut w) = self.works.take() else { return };
        let s = self.shape.clone();
        let t = w.clock;
        let yawq = Quat::from_rotation_y(d.yaw);
        let inv = yawq.inverse();
        let (hx, hy, hz) = (s.head_w * 0.5, s.h * 0.5, s.head_d * 0.5);
        let round = (hx + hy + hz) / 3.0 / 32.0;
        // (and what something has hold of has only so much play)
        let live = w.live(Fuse::Neck) * self.head_free();
        let own = w.own.as_ref().map_or(Vec3::ZERO, |o| Vec3::from(o.now().head())) * live;
        let g = &mut w.gait;
        // ---- thrown, kicked, or set down: how it lies
        let was = g.was.replace(d.pos).unwrap_or(d.pos);
        let gone = d.pos - was;
        if m.held || gone.length() > 1.5 {
            // (in somebody's hands, on a shelf, in a socket: as it was put)
            (g.lie, g.spin) = (Quat::IDENTITY, Vec3::ZERO);
        } else if let Some(turn) = m.turn {
            (g.lie, g.spin) = (inv * turn, Vec3::ZERO);
        } else {
            let floor = (d.ground)(d.pos.x, d.pos.z, d.pos.y + 0.3).0;
            let flat = Vec3::new(d.vel.x, 0.0, d.vel.z);
            let (v, down) = (flat.length(), d.pos.y - floor < 0.05);
            if down && v > 0.25 {
                // it rolls as far as it goes, the way it goes
                g.spin = Vec3::Y.cross(flat / v) * (v / round);
            } else if !down {
                // in the air it goes on turning as it did when it left whatever threw it
                if g.spin.length() < 0.5 && v > 0.5 {
                    g.spin = Vec3::Y.cross(flat / v) * (v / round) * 0.7;
                }
            } else {
                g.spin *= (-dt / 0.08).exp();
            }
            let turn = inv * g.spin;
            g.lie = (Quat::from_scaled_axis(turn * dt) * g.lie).normalize();
            if down && v < 0.9 {
                // over onto whichever side of it is nearest to the ground
                let up = g.lie.inverse() * Vec3::Y;
                let a = up.abs();
                let face = if a.y >= a.x && a.y >= a.z { Vec3::Y * up.y.signum() } else if a.x >= a.z { Vec3::X * up.x.signum() } else { Vec3::Z * up.z.signum() };
                let fall = Quat::from_rotation_arc((g.lie * face).normalize_or(Vec3::Y), Vec3::Y);
                g.lie = (Quat::IDENTITY.slerp(fall, 1.0 - (-dt / (0.05 + 0.25 * v)).exp()) * g.lie).normalize();
            }
        }
        // ---- standing on its neck: it leans to where it is looking, and rocks when it is beside itself
        let stands = (g.lie * Vec3::Y).y > 0.96;
        let to = d.gaze.map_or(Vec3::NEG_Z, |p| (inv * (p - d.pos) * 32.0 - Vec3::Y * s.h * 0.55).normalize_or(Vec3::NEG_Z));
        let to = g.lie.inverse() * to;
        let (yaw, pitch) = ((-to.x).atan2(-to.z), to.y.clamp(-1.0, 1.0).asin());
        let most = if m.held { 9.0f32 } else { 13.0 };
        let mut want = Vec3::new((-pitch.to_degrees() * 0.22).clamp(-7.0, 6.0), (yaw.to_degrees() * 0.30).clamp(-most, most), -(yaw.to_degrees() * 0.10).clamp(-6.0, 6.0));
        want.z += 2.6 * drifts(t * 0.45, 1.0) + 5.0 * d.mood.love - 3.0 * d.mood.sadness;
        let mut cock = g.cock.to(want * live * stands as i32 as f32, 0.12, dt);
        let beside = (1.25 * d.mood.fear + d.mood.anger + 0.75 * d.mood.sadness.max(d.mood.grief) + 0.6 * d.mood.pain - 0.42).clamp(0.0, 1.0) * live;
        if beside > 0.01 {
            // to and fro on the edge of its neck, or from ear to ear, whichever way it lies
            let hz = 5.6 + 3.4 * d.mood.fear;
            let (a, b) = ((t * hz).sin(), (t * hz * 0.5 + 0.7).sin());
            cock += Vec3::new(8.5 * a, 3.0 * b, 5.0 * b) * beside;
        }
        // the current is off: it tips forward onto its chin
        cock.x += 9.0 * (1.0 - w.power[Fuse::Neck as usize]) * stands as i32 as f32;
        let nod = [self.clip_head(0), self.clip_head(1), self.clip_head(2)];
        cock += Vec3::new(nod[0], nod[1], nod[2]) * 0.30 * live;
        // (and what only this one does, that is written for as much as a neck like that can do; and one that has come to lie on its cheek can do little enough of it)
        let own = Vec3::new(own.x, own.y.clamp(-34.0, 34.0), own.z);
        cock += if stands { own } else { (own * 0.35).clamp_length_max(7.0) };
        let shake = self.reels.take;
        cock += Vec3::new(shake.head[0], shake.head[1], shake.head[2]) * 0.35;
        if stands {
            // (a broad head has its edge in whatever it stands on long before a narrow one)
            let most = ((1.2 + s.stub()) / (s.head_w.hypot(s.head_d) * 0.5)).clamp(0.05, 1.0).asin().to_degrees();
            let tilt = cock.x.hypot(cock.z);
            if tilt > most {
                (cock.x, cock.z) = (cock.x * most / tilt, cock.z * most / tilt);
            }
        }
        let mut skull = shake.skull * 0.6;
        if s.block.is_some() {
            // (all of it is one block. What goes through it when it is beside itself one can feel with a hand on it, and hardly see)
            cock = Vec3::new((t * 61.0).sin(), (t * 53.0 + 0.7).sin(), (t * 71.0 + 1.9).sin()) * (0.45 * beside * (16.0 / s.h.max(s.head_w)).min(1.0));
            skull = Vec3::ZERO;
        }
        let r = g.lie * euler([cock.x, cock.y, cock.z]) * Quat::from_scaled_axis(skull);
        // ---- its middle as high as however it lies has it
        let mid = middle(&s);
        let low = lowest(&s, r);
        let pel = self.rest.at(B::Pelvis);
        q.rot[B::Pelvis.i()] = r;
        q.shift = Vec3::new(0.0, -low, 0.0) - r * (mid - pel) - pel + Vec3::new(0.0, 0.0, mid.z);
        self.works = Some(w);
        // ---- and the eyes, which are all that is left
        let fr = Frames::solve(&self.rest, q);
        let dir = d.gaze.map_or(r * Vec3::new(0.0, -0.05, -1.0), |p| (inv * (p - d.pos) * 32.0 - fr.pos(B::Head)).normalize_or(Vec3::NEG_Z));
        self.wanders(dt, d);
        self.eyes(q, dt, d, dir);
    }
    /// How the clip it is in the middle of would have the head: forward, round to its right, over to its right.
    pub(super) fn clip_head(&self, n: usize) -> f32 {
        let one = |a: Act, t: f32, w: f32| a.clip().map_or(0.0, |c| (clip::body(c, t.min(c.len)).head[n] + 0.4 * clip::body(c, t.min(c.len)).spine[n]) * w);
        let turned = if n > 0 && self.turned(false) { -1.0 } else { 1.0 };
        (one(self.act, self.felt(), self.act_w) + self.old.map_or(0.0, |(a, t, w)| one(a, t, w))) * turned
    }

    /// Whatever is neither standing nor sitting nor any of the things a person does.
    pub(super) fn goes(&mut self, q: &mut Pose, st: Stance, dt: f32, d: &Drive, v: f32) {
        let Some(m) = d.make else { return };
        match st {
            Stance::Haul => self.haul(q, dt, d, m, v),
            Stance::Trot => self.trot(q, dt, d, v),
            Stance::Head => self.only_head(q, dt, d, m),
            _ => {}
        }
    }
}

/// How far the lowest of a head by itself is from the middle of it (under it, so less than nought), turned so: texels.
pub(super) fn lowest(s: &Shape, r: Quat) -> f32 {
    let (hx, hy, hz) = (s.head_w * 0.5, s.h * 0.5, s.head_d * 0.5);
    // (its neck is narrower than the rest of it: on that it can be tipped without leaving the ground)
    let n = s.neck_r.min(hx * 0.7);
    let mut y = f32::MAX;
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            y = y.min((r * Vec3::new(x * n, -hy, z * n)).y).min((r * Vec3::new(x * hx, -hy + s.chin, z * hz)).y).min((r * Vec3::new(x * hx, hy, z * hz)).y);
        }
    }
    y
}
/// And where that middle is, over the end of its neck.
pub(super) fn middle(s: &Shape) -> Vec3 {
    Vec3::new(0.0, s.h * 0.5, if s.block.is_some() { 0.0 } else { -0.35 * s.head_h / 13.0 })
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::droid::code::Cast;
    use crate::droid::form::Figure;
    use crate::droid::{book, founder, Droid, Seat};
    use crate::life::med::Part;
    use bloom_arms::Harm;

    pub const FLAT: fn(f32, f32, f32) -> (f32, Vec3) = |_, _, _| (0.0, Vec3::Y);

    /// One of them, and what the animator is told of it.
    pub fn one(d: &Droid, c: &Cast, seed: u64) -> (Animator, Make) {
        (Animator::new(Figure::of(d, *c, 1.0).shape(), Style::of(false, 0.5, 0.4, 0.6), true, seed), Make::of(d, c))
    }
    /// All sorts of bodies: whole ones of every class; and what becomes of them.
    pub fn sorts() -> Vec<(String, Animator, Make)> {
        let mut r = Rng::new(31);
        let mut v = vec![];
        for (n, class) in Class::ALL.into_iter().enumerate() {
            let c = Cast::of(&founder(class, &mut r));
            let whole = |r: &mut Rng| Droid::new(class, (n * 3 % book::models(class).len()) as u8, r);
            let mut add = |what: &str, d: &Droid, f: &dyn Fn(&mut Make)| {
                let (a, mut m) = one(d, &c, 5 + v.len() as u64);
                f(&mut m);
                v.push((format!("{} {what}", class.name()), a, m));
            };
            let d = whole(&mut r);
            add("whole", &d, &|_| {});
            for (what, gone) in [("one leg", &[Seat::LegL][..]), ("the other leg", &[Seat::LegR]), ("one arm", &[Seat::ArmR]), ("no arms", &[Seat::ArmL, Seat::ArmR]), ("no legs", &[Seat::LegL, Seat::LegR]), ("one arm and no legs", &[Seat::ArmL, Seat::LegL, Seat::LegR]), ("a trunk", &Seat::LIMBS), ("a head", &[Seat::Torso])] {
                let mut d = whole(&mut r);
                for s in gone {
                    d.take(*s);
                }
                add(what, &d, &|_| {});
            }
            // (and with something of everybody else's)
            for (what, other, seat) in [("a labour robot's arm", Class::Labor, Seat::ArmR), ("a nandroid's leg", Class::Nandroid, Seat::LegL), ("a labour robot's leg", Class::Labor, Seat::LegR)] {
                let (mut d, mut o) = (whole(&mut r), Droid::new(other, 0, &mut r));
                d.take(seat);
                if let Some(l) = o.take(seat) {
                    let _ = d.fit(l, seat);
                }
                add(what, &d, &|_| {});
            }
            let mut d = whole(&mut r);
            for l in d.limbs.iter_mut().flatten().chain(d.torso.iter_mut()) {
                l.grade = 1;
            }
            d.head.grade = 1;
            add("hardly any of it left", &d, &|m| (m.servo, m.ghost) = (2.0, true));
            let mut d = whole(&mut r);
            if let Some(l) = &mut d.limbs[2] { l.grade = 0 }
            if let Some(l) = &mut d.limbs[1] { l.grade = 0 }
            add("a leg and an arm broken", &d, &|_| {});
            for g in [Gear::Paws, Gear::Wheels, Gear::Skirt, Gear::Hover, Gear::Tracks] {
                let d = whole(&mut r);
                add(&format!("on {g:?}"), &d, &|m| (m.gear, m.go) = (g, if g == Gear::Paws { Go::Trot } else { Go::Roll }));
            }
        }
        v
    }
    pub fn drive<'a>(g: Ground<'a>, m: &'a Make, stance: Stance) -> Drive<'a> {
        Drive {
            pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance, act: Act::None, rate: 1.0, tgt: None, gaze: Some(Vec3::new(0.3, 1.2, -4.0)), mood: Mood::default(), signs: Signs { light: 1.0, ..Default::default() }, talk: 0.0, hurt: [0.0; 6], shock: 0.0,
            seat: if stance == Stance::Sit { 0.45 } else { 0.0 }, wind: Vec3::ZERO, hold: [0, 0], arm: None, view: None, reel: None, woe: Default::default(), make: Some(m), ground: g,
        }
    }
    pub fn whole(a: &Animator) -> bool {
        a.frames.0.iter().all(|m| m.is_finite() && Vec3::from(m.translation).length() < 190.0) && a.pose.rot.iter().all(|q| q.is_finite())
    }
    /// The floor shakes under them when a press comes down, and whatever hangs over it shakes too: a head by itself, which has neither a back nor hips, shuts its eyes, and is as whole as anybody
    /// when it is put on a body again, or lies there.
    #[test]
    fn a_blow_on_whatever_there_is_of_them() {
        for (what, mut a, m) in sorts() {
            for (n, on) in [B::Chest, B::Head, B::Pelvis, B::FootL].into_iter().enumerate() {
                a.hit(on, Vec3::new((n as f32).cos(), 0.0, (n as f32).sin()), 9.0);
                a.hit(on, Vec3::ZERO, 40.0);
                assert!(a.head_w.v.is_finite() && a.spine_w.v.is_finite() && a.head_w.v.length() < 60.0, "{what}, struck on {on:?}: {} {}", a.head_w.v, a.spine_w.v);
                for i in 0..12 {
                    a.update([0.02, 0.5][i & 1], &drive(&FLAT, &m, Stance::Stand));
                    assert!(whole(&a), "{what}, struck on {on:?}, {i} pictures later");
                }
            }
        }
    }
    /// Whoever comes to nothing all the same is themselves again in the next picture.
    #[test]
    fn nobody_stays_nowhere() {
        for (what, mut a, m) in sorts() {
            for _ in 0..4 { a.update(0.05, &drive(&FLAT, &m, Stance::Stand)); }
            (a.head_w.v, a.pel_y.x, a.mood.fear) = (Vec3::splat(f32::INFINITY), f32::NAN, f32::NAN);
            if let Some(w) = &mut a.works { w.gait.cock.x = Vec3::NAN; }
            for _ in 0..3 { a.update(0.05, &drive(&FLAT, &m, Stance::Stand)); }
            assert!(whole(&a), "{what}");
        }
    }
    /// The lowest hand of whoever has any.
    pub fn hands(a: &Animator) -> f32 {
        [0, 1].into_iter().filter(|i| a.has_arm(*i)).map(|i| a.grip(i == 1).translation.y).fold(99.0, f32::min)
    }
    fn go(a: &mut Animator, d: &mut Drive, secs: f32, see: &mut dyn FnMut(&Animator, &Drive, f32)) {
        let mut t = 0.0;
        while t < secs {
            d.pos += d.vel / 60.0;
            a.update(1.0 / 60.0, d);
            see(a, d, t);
            t += 1.0 / 60.0;
        }
    }

    /// Whatever they are put together out of, whatever they are told to do and however fast they are going: nobody comes to
    /// pieces, and nobody goes through the floor.
    #[test]
    fn nobody_comes_to_pieces() {
        use crate::body::shape::Condition;
        use crate::genome::{Genome, Pheno, Population, HUMAN};
        let mut bad = vec![];
        // (first somebody who was born: nobody else has to do any of it better than they do)
        let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut Rng::new(3)));
        let born = Animator::new(Shape::new(&p, &Condition::natural(&p, 27.0)), Style::of(false, 0.6, 0.3, 0.6), true, 3);
        let mut theirs = std::collections::HashMap::new();
        for (who, (what, mut a, m)) in [("somebody".to_string(), born, sorts().remove(0).2)].into_iter().chain(sorts()).enumerate() {
            for (n, stance) in [Stance::Stand, Stance::Crouch, Stance::Crawl, Stance::Climb, Stance::Swim, Stance::Sit, Stance::Floor, Stance::Kneel, Stance::Lie, Stance::Side, Stance::Fall, Stance::Hang, Stance::Down, Stance::Held].into_iter().enumerate() {
                // (each of them a third of it, and another third for the next)
                for (k, act) in Act::ALL.iter().enumerate().filter(|(k, _)| (*k >= 127 || (k + n) % 9 == 0) && (who == 0 || (k + n + who) % 3 == 0)) {
                    let mut d = drive(&FLAT, &m, stance);
                    if who == 0 {
                        d.make = None;
                    }
                    (d.act, d.tgt) = (*act, Some(Vec3::new(0.1, 0.9, -0.5)));
                    d.vel = Vec3::new(0.0, 0.0, -[0.0, 0.4, 1.3, 3.6, 0.0][(k + n) % 5]);
                    if matches!(stance, Stance::Sit | Stance::Floor | Stance::Kneel | Stance::Lie | Stance::Side | Stance::Hang | Stance::Down | Stance::Held) {
                        d.vel = Vec3::ZERO;
                    }
                    for _ in 0..7 {
                        d.pos += d.vel / 15.0;
                        a.update(1.0 / 15.0, &d);
                        assert!(whole(&a), "{what}, {stance:?}, {act:?}");
                    }
                    if matches!(stance, Stance::Climb | Stance::Swim | Stance::Fall | Stance::Hang | Stance::Held) {
                        continue;
                    }
                    let ((b, low), hand) = (a.lowest_of(&a.frames, true), hands(&a));
                    if who == 0 {
                        theirs.insert((n, k), low);
                    } else if low < (theirs[&(n, k)] - 0.8).min(-2.3) || hand < -1.4 {
                        bad.push(format!("{what}, {stance:?}, {act:?}, {:.1} m/s: {b:?} {low:.1} (somebody: {:.1}), hands {hand:.1}", d.vel.length(), theirs[&(n, k)]));
                    }
                }
            }
        }
        let some: Vec<String> = bad.iter().step_by((bad.len() / 50).max(1)).cloned().collect();
        assert!(bad.is_empty(), "{} times, in texels:\n  {}", bad.len(), some.join("\n  "));
    }

    /// A vacuum cleaner with a building worker's arm on it does not reach through the floor, standing, going along or turning.
    #[test]
    fn long_arms_on_a_low_body() {
        let mut r = Rng::new(77);
        let mut bad = vec![];
        for i in 0..book::models(Class::Misc).len() as u8 {
            let c = Cast::of(&founder(Class::Misc, &mut r));
            let mut d = Droid::new(Class::Misc, i, &mut r);
            for (from, s) in [(Class::Labor, Seat::ArmR), (Class::Nandroid, Seat::ArmL)] {
                d.take(s);
                let _ = d.fit(Droid::new(from, 0, &mut r).take(s).expect("it has arms"), s);
            }
            if d.go() != Go::Roll {
                continue;
            }
            let (mut a, m) = one(&d, &c, 9);
            let mut dr = drive(&FLAT, &m, Stance::Stand);
            let mut low = 99.0f32;
            for (secs, v, turn) in [(1.0, 0.0, 0.0), (1.2, 0.9, 0.0), (0.8, 0.9, 1.4), (1.0, 0.0, 0.0)] {
                dr.vel = Quat::from_rotation_y(dr.yaw) * Vec3::new(0.0, 0.0, -v);
                dr.yaw += turn * 0.2;
                let from = dr.pos;
                go(&mut a, &mut dr, secs, &mut |a, d, t| if (d.pos - from).length() > 0.0 || t > 0.6 { low = low.min(hands(a)) });
            }
            if low < -0.6 {
                bad.push(format!("{}: {low:.1}", d.model().id));
            }
        }
        assert!(bad.is_empty(), "their hands are under the ground by so many texels: {}", bad.join(", "));
    }

    /// What bears on the ground is on the ground, and where it was a moment ago.
    #[test]
    fn what_bears_on_the_ground_stays_there() {
        let mut bad = vec![];
        for (what, mut a, m) in sorts() {
            if !matches!(m.go, Go::Walk | Go::Hop) {
                continue;
            }
            for speed in [0.5f32, 1.2, 2.6] {
                let speed = if m.go == Go::Hop { speed * 0.42 } else { speed };
                a.teleport();
                let mut d = drive(&FLAT, &m, Stance::Stand);
                d.vel = Vec3::new(0.0, 0.0, -speed);
                let mut last = [None::<(Vec3, f32)>; 2];
                let (mut slid, mut off, mut down) = (0.0f32, 0.0f32, 0);
                go(&mut a, &mut d, 7.0, &mut |a, d, t| {
                    for i in 0..2 {
                        let f = a.feet[i];
                        if !m.works(2 + i) || f.swing || t < 1.5 {
                            last[i] = None;
                            continue;
                        }
                        down += 1;
                        // where the sole is that can be seen
                        let b = B::leg(i as f32 * 2.0 - 1.0);
                        let g = a.shape.leg_at(i as f32 * 2.0 - 1.0);
                        let ankle = d.pos + a.frames.pos(b[2]) / 32.0;
                        let toe = d.pos + a.frames.0[b[2].i()].transform_point3(Vec3::new(0.0, -g.ankle, -g.foot_len * 0.42)) / 32.0;
                        off = off.max(toe.y.abs());
                        if let Some((p, y)) = last[i] {
                            slid = slid.max(Vec3::new(f.pos.x - p.x, 0.0, f.pos.z - p.z).length()).max((ankle.y - y).abs() - 0.05);
                        }
                        last[i] = Some((f.pos, ankle.y));
                    }
                });
                if slid > 1e-3 || off > 0.10 * a.shape.s.max(1.0) || down < 60 {
                    bad.push(format!("{what} at {speed:.1}: slid {slid:.4} m in a picture, a toe {off:.3} m off the ground, {down} pictures of a foot down"));
                }
            }
        }
        assert!(bad.is_empty(), "\n  {}", bad.join("\n  "));
    }

    /// Whoever pulls themselves along has a hand on the ground, and it stays where it is while they do.
    #[test]
    fn hands_that_pull_do_not_slide() {
        for (what, mut a, m) in sorts() {
            if m.go != Go::Drag {
                continue;
            }
            let mut d = drive(&FLAT, &m, Stance::Stand);
            d.vel = Vec3::new(0.0, 0.0, -0.26);
            let mut was = [None::<Vec3>; 2];
            let (mut pulls, mut taken, mut worst) = (0, 0, 0.0f32);
            go(&mut a, &mut d, 14.0, &mut |a, d, t| {
                assert_eq!(a.way(), Way::Haul, "{what}");
                let w = a.works.as_ref().unwrap();
                for i in 0..2 {
                    let tr = w.gait.treads[i];
                    if !m.works(i) || t < 1.0 {
                        continue;
                    }
                    taken += tr.up as i32;
                    let p = d.pos + Vec3::from(a.grip(i == 1).translation) / 32.0;
                    if tr.up {
                        was[i] = None;
                    } else {
                        if let Some(q) = was[i] {
                            worst = worst.max(Vec3::new(p.x - q.x, 0.0, p.z - q.z).length());
                            pulls += 1;
                        }
                        was[i] = Some(p);
                    }
                }
                let up = (a.frames.rot(B::Pelvis) * Vec3::Y).y;
                assert!(t < 0.6 || up < 0.45, "{what}: it is lying down, {up}");
                assert!(a.lowest(&a.frames) > -1.4 && a.lowest_of(&a.frames, false).1 < 1.2, "{what}: on the ground, and not in it or over it: {:?}", a.lowest_of(&a.frames, false));
            });
            assert!(pulls > 100 && taken > 20, "{what}: {pulls} {taken}");
            assert!(worst < 0.014, "{what}: a hand that pulls slid {worst:.4} m in a picture");
        }
    }

    /// On the leg there is, whichever that is, and never on the other.
    #[test]
    fn the_hop_lands_on_the_leg_that_is_there() {
        for (what, mut a, m) in sorts() {
            if m.go != Go::Hop {
                continue;
            }
            let i = m.works(3) as usize;
            let mut d = drive(&FLAT, &m, Stance::Stand);
            d.vel = Vec3::new(0.0, 0.0, -0.55);
            let (mut hops, mut high, mut low) = (0, 0.0f32, 99.0f32);
            go(&mut a, &mut d, 6.0, &mut |a, _, t| {
                if let Some((f, _)) = a.footfall {
                    assert_eq!(f, i, "{what}");
                    hops += 1;
                }
                if t > 1.0 {
                    let y = a.frames.pos(B::leg(i as f32 * 2.0 - 1.0)[2]).y - a.shape.leg_at(i as f32 * 2.0 - 1.0).ankle;
                    (high, low) = (high.max(y), low.min(y));
                }
            });
            assert!((5..14).contains(&hops), "{what}: {hops} hops in six seconds");
            assert!(high > 1.2 && low < 0.9, "{what}: its foot goes from {low:.2} to {high:.2} texels");
        }
    }

    /// Nothing is anywhere from one picture to the next without having been in between: not when a stride begins again, not
    /// when something begins or is broken off, not when they are struck.
    #[test]
    fn nothing_jumps() {
        let mut bad = vec![];
        for (what, mut a, m) in sorts() {
            for (n, speed) in [0.0f32, 0.3, 1.2].into_iter().enumerate() {
                let speed = match m.go { Go::Hop | Go::Drag => speed * 0.45, Go::Not => 0.0, _ => speed };
                let mut d = drive(&FLAT, &m, Stance::Stand);
                a.teleport();
                d.vel = Vec3::new(0.0, 0.0, -speed);
                let mut was: Option<Vec<Vec3>> = None;
                let acts = [Act::None, Act::SeeHand, Act::Curtsy, Act::Wave, Act::TryArm, Act::None, Act::Dust, Act::MissArm, Act::Scan, Act::TakeUp, Act::WristRound, Act::None];
                let mut worst = (0.0f32, B::Root, 0.0f32, Act::None);
                for f in 0..720 {
                    let t = f as f32 / 60.0;
                    // (broken off whenever it happens to be)
                    d.act = acts[(t / 0.93) as usize % acts.len()];
                    d.pos += d.vel / 60.0;
                    a.update(1.0 / 60.0, &d);
                    let now: Vec<Vec3> = (0..B::Tail1.i()).map(|b| Vec3::from(a.frames.0[b].translation)).collect();
                    if let Some(w) = was.as_ref().filter(|_| f > 40) {
                        for b in 1..B::Tail1.i() {
                            let b = B::from_index(b);
                            // (what is not there may be anywhere)
                            let gone = [(B::UArmL, 0), (B::UArmR, 1), (B::ThighL, 2), (B::ThighR, 3)].iter().any(|(r, i)| crate::body::build::descends(b, *r) && !m.there()[*i]);
                            let far = (now[b.i()] - w[b.i()]).length() / a.shape.s.max(0.8);
                            if !gone && far > worst.0 {
                                worst = (far, b, t, d.act);
                            }
                        }
                    }
                    was = Some(now);
                }
                // (the hand on an arm that is flung out does seven metres a second, and nothing does much more but the knee of
                // a leg that is dragged along by another that it does not match)
                if worst.0 > if what.contains("whole") { 4.4 } else if what.contains("'s leg") { 6.6 } else { 5.6 } {
                    bad.push(format!("{what} at {:.2} m/s [{n}]: {:?} goes {:.1} texels in a sixtieth of a second, {:.2} s in, {:?}", speed, worst.1, worst.0, worst.2, worst.3));
                }
            }
        }
        assert!(bad.is_empty(), "\n  {}", bad.join("\n  "));
    }

    /// Every way of going comes round to where it began: whoever is seen at one moment of a stride is seen like that again a
    /// stride later, all of them, and on the same feet.
    #[test]
    fn a_stride_ends_where_it_began() {
        for (what, mut a, m) in sorts() {
            let speed = match m.go { Go::Walk => 1.0f32, Go::Hop => 0.5, Go::Drag => 0.24, Go::Trot => 0.9, _ => continue };
            let mut d = drive(&FLAT, &m, Stance::Stand);
            // (straight on, and nothing to look at: what is left is the way it goes)
            (d.vel, d.gaze) = (Vec3::new(0.0, 0.0, -speed), None);
            let (mut was, mut seen, mut last) = (0.0f32, vec![], None::<Vec<Vec3>>);
            for f in 0..(60 * 24) {
                d.pos += d.vel / 60.0;
                a.update(1.0 / 60.0, &d);
                let now: Vec<Vec3> = (0..B::Tail1.i()).map(|b| Vec3::from(a.frames.0[b].translation)).collect();
                if let Some(l) = last.as_ref().filter(|_| a.phase < was && f > 300) {
                    // (exactly there, and not whenever the next picture happens to be)
                    let k = (1.0 - was) / (a.phase + 1.0 - was);
                    seen.push(l.iter().zip(&now).map(|(x, y)| x.lerp(*y, k)).collect::<Vec<_>>());
                }
                (was, last) = (a.phase, Some(now));
            }
            assert!(seen.len() >= 3, "{what}: {} strides", seen.len());
            // (nor does anybody whose joints stick, quite)
            let most = if m.go == Go::Hop { 8.4 } else if what.contains("left") { 7.0 } else { 3.0 };
            for w in seen.windows(2) {
                for b in [B::Pelvis, B::Chest, B::Head, B::FootL, B::FootR, B::HandL, B::HandR].into_iter().take(if m.go == Go::Hop { 5 } else { 7 }) {
                    let gone = [(B::UArmL, 0), (B::UArmR, 1), (B::ThighL, 2), (B::ThighR, 3)].iter().any(|(r, i)| crate::body::build::descends(b, *r) && !m.works(*i));
                    // (whoever balances on one leg does not do it twice in the same way, and what their arms do nobody can say)
                    let far = (w[0][b.i()] - w[1][b.i()]).length() / a.shape.s.max(0.8);
                    assert!(gone || far < most, "{what}: {b:?} is {far:.1} texels from where it was a stride ago");
                }
            }
        }
    }

    /// Broken off at any moment for anything else: told to sit, to crawl, to lie down and to get up again before it has done any
    /// of it, switched off in the middle of that, and with a leg or an arm gone from one picture to the next.
    #[test]
    fn from_anything_to_anything() {
        let mut bad = vec![];
        for (n, (what, mut a, m)) in sorts().into_iter().enumerate() {
            let list = [Stance::Stand, Stance::Floor, Stance::Stand, Stance::Crawl, Stance::Crouch, Stance::Down, Stance::Stand, Stance::Sit, Stance::Stand, Stance::Lie, Stance::Stand, Stance::Kneel, Stance::Crawl, Stance::Down, Stance::Crawl, Stance::Stand];
            let mut was: Option<Vec<Vec3>> = None;
            let mut worst = (0.0f32, B::Root, 0.0f32, Stance::Stand);
            let mut now = m;
            let mut under = 0;
            for f in 0..(60 * 13) {
                let t = f as f32 / 60.0;
                let stance = list[(t / [0.31, 0.47, 0.83][n % 3]) as usize % list.len()];
                now.on = !(5.0..7.0).contains(&t);
                // (something comes off it, and is put back)
                let off = (9.0..10.4).contains(&t);
                for i in [2 + n % 4, 2 + (n + 1) % 4] {
                    now.parts[i] = m.parts[i].filter(|_| !off);
                }
                let legs = now.works(2) as i32 + now.works(3) as i32;
                now.go = match m.go {
                    Go::Walk | Go::Hop | Go::Drag => match legs { 2 => Go::Walk, 1 => Go::Hop, _ if now.works(0) || now.works(1) => Go::Drag, _ => Go::Not },
                    Go::Trot if off => Go::Drag,
                    g => g,
                };
                let mut d = drive(&FLAT, &now, stance);
                d.seat = if matches!(stance, Stance::Sit | Stance::Lie) { 0.45 } else { 0.0 };
                a.update(1.0 / 60.0, &d);
                assert!(whole(&a), "{what} at {t:.2}, {stance:?}");
                let at: Vec<Vec3> = [B::Pelvis, B::Chest, B::Head].iter().map(|b| Vec3::from(a.frames.0[b.i()].translation)).collect();
                if let Some(w) = &was {
                    for (k, b) in [B::Pelvis, B::Chest, B::Head].into_iter().enumerate() {
                        let far = (at[k] - w[k]).length() / a.shape.s.max(0.8);
                        if far > worst.0 {
                            worst = (far, b, t, stance);
                        }
                    }
                }
                was = Some(at);
                let (b, low) = a.lowest_of(&a.frames, true);
                // (what is put back on it has to be got out of the ground first; and a knee that goes to the floor under somebody whose light has
                // just gone out may be in it for two pictures, which is the thirtieth part of a second)
                under = if low < -2.4 { under + 1 } else { 0 };
                if under > if now.on { 0 } else { 2 } && !matches!(stance, Stance::Lie) && !(10.4..10.7).contains(&t) {
                    bad.push(format!("{what} at {t:.2}, {stance:?}: {b:?} is {low:.1} under the ground"));
                }
            }
            // (whoever falls, falls, and has got up again before anybody could say so; and whoever comes round on one leg, with the other
            // hanging there, is thrown onto it)
            if worst.0 > if what.contains("broken") || what.contains("leg") { 12.0 } else { 7.6 } {
                bad.push(format!("{what} at {:.2}, {:?}: {:?} goes {:.1} texels in a picture", worst.2, worst.3, worst.1, worst.0));
            }
        }
        let some: Vec<String> = bad.iter().step_by((bad.len() / 40).max(1)).cloned().collect();
        assert!(bad.is_empty(), "{} times:\n  {}", bad.len(), some.join("\n  "));
    }

    /// The same twice over, to the last bit.
    #[test]
    fn it_is_the_same_twice_over() {
        for ((what, mut a, m), (_, mut b, _)) in sorts().into_iter().zip(sorts()) {
            let mut d = drive(&FLAT, &m, Stance::Stand);
            d.vel = Vec3::new(0.0, 0.0, if m.go == Go::Not { 0.0 } else { -0.25 });
            for f in 0..240 {
                (d.pos, d.act) = (d.pos + d.vel / 60.0, if f % 90 > 40 { Act::SeeHand } else { Act::None });
                a.update(1.0 / 60.0, &d);
                b.update(1.0 / 60.0, &d);
            }
            assert!(a.frames.0.iter().zip(&b.frames.0).all(|(x, y)| x == y) && a.face == b.face, "{what}");
        }
    }

    /// What is under something that rolls has turned as often as the ground it has covered makes it; round a corner the outer
    /// side has gone further; and it is over the ground, on a slope as well.
    #[test]
    fn wheels_turn_as_far_as_they_have_gone() {
        let hill = |_: f32, z: f32, _: f32| (-z * 0.2, Vec3::Y);
        for (what, mut a, m) in sorts() {
            if !m.gear.rolls() {
                continue;
            }
            let mut d = drive(&FLAT, &m, Stance::Stand);
            d.vel = Vec3::new(0.0, 0.0, -1.0);
            go(&mut a, &mut d, 3.0, &mut |_, _, _| {});
            let [l, r] = a.rolled();
            assert!((l - 3.0).abs() < 0.08 && (r - 3.0).abs() < 0.08, "{what}: {l} {r}");
            // (to its left)
            for _ in 0..90 {
                d.yaw += 1.0 / 60.0;
                d.vel = Quat::from_rotation_y(d.yaw) * Vec3::NEG_Z;
                d.pos += d.vel / 60.0;
                a.update(1.0 / 60.0, &d);
            }
            let [l2, r2] = a.rolled();
            assert!(r2 - r > l2 - l + 0.1, "{what}: {} and {}", l2 - l, r2 - r);
            let mut d = drive(&hill, &m, Stance::Stand);
            a.teleport();
            for _ in 0..120 {
                d.vel = Vec3::new(0.0, 0.2, -1.0);
                d.pos += d.vel / 60.0;
                a.update(1.0 / 60.0, &d);
            }
            let up = a.frames.rot(B::ThighL) * Vec3::Y;
            if m.gear != Gear::Hover {
                assert!((up.z - 0.196).abs() < 0.05, "{what}: what it stands on does not lie on the hill: {up}");
            }
        }
    }

    /// What floats comes down when there is nothing left in it that turns its rotors: not like a stone, and not into the ground; and it goes up again with the first of them.
    #[test]
    fn nothing_dark_stays_in_the_air() {
        for (class, model) in Class::ALL.into_iter().flat_map(|c| (0..crate::droid::book::models(c).len()).map(move |m| (c, m))) {
            let (mut an, mut m) = one(&Droid::new(class, model as u8, &mut Rng::new(3)), &Cast::plain(), 4);
            if m.gear != Gear::Hover { continue; }
            assert_eq!((class, model as u8), BEAD, "somebody else floats who has something else to stand on");
            let d = drive(&FLAT, &m, Stance::Stand);
            let low = |an: &Animator| [B::ThighL, B::ThighR].map(|b| an.frames.skin(&an.rest, b.i()).transform_point3(Vec3::Y * SKID.y * an.shape.s).y).iter().sum::<f32>() * 0.5;
            for _ in 0..120 { an.update(1.0 / 60.0, &d); }
            let high = low(&an);
            assert!(high > 25.0, "it floats {high} texels over the ground");
            m.on = false;
            let (mut was, mut most) = (high, 0.0f32);
            for _ in 0..480 {
                an.update(1.0 / 60.0, &drive(&FLAT, &m, Stance::Stand));
                let now = low(&an);
                (most, was) = (most.max((was - now) * 60.0 / 32.0), now);
                assert!(now > -1.2, "into the ground, {now}");
            }
            assert!(was.abs() < 1.5 && most < 2.2 && most > 0.5, "{was} texels over the ground, and it came down at {most} metres a second");
            m.on = true;
            for _ in 0..900 { an.update(1.0 / 60.0, &drive(&FLAT, &m, Stance::Stand)); }
            assert!((low(&an) - high).abs() < 5.0, "up again: {} of {high}", low(&an));
        }
    }

    /// Thrown, a head goes over and over; left alone, it lies on one side of itself, on the ground and not in it, and looks at
    /// whoever is there.
    #[test]
    fn a_head_rolls_and_comes_to_rest() {
        for (what, mut a, m) in sorts() {
            if !m.only_head() {
                continue;
            }
            let mut d = drive(&FLAT, &m, Stance::Stand);
            for _ in 0..30 {
                a.update(1.0 / 60.0, &d);
            }
            assert!((a.frames.rot(B::Head) * Vec3::Y).y > 0.95, "{what}: it stands on its neck");
            let (mut v, mut turned, mut last) = (Vec3::new(0.5, 0.0, -3.0), 0.0f32, a.frames.rot(B::Head));
            for f in 0..240 {
                v *= if f > 40 { 0.965 } else { 1.0 };
                if v.length() < 0.05 {
                    v = Vec3::ZERO;
                }
                (d.vel, d.pos) = (v, d.pos + v / 60.0);
                d.gaze = Some(d.pos + Vec3::new(1.0, 1.2, -1.5));
                a.update(1.0 / 60.0, &d);
                let q = a.frames.rot(B::Head);
                turned += last.angle_between(q);
                last = q;
                assert!(whole(&a));
                let s = &a.shape;
                let m = a.frames.0[B::Head.i()];
                let low = [-0.5f32, 0.5].into_iter().flat_map(|x| [0.0f32, 1.0].into_iter().flat_map(move |y| [-0.5f32, 0.5].map(|z| Vec3::new(x, y, z)))).map(|c| m.transform_point3(c * Vec3::new(s.head_w, s.head_h, s.head_d)).y).fold(99.0, f32::min);
                assert!((-1.2..2.4).contains(&low), "{what}: {low:.2} texels off the ground, {f}");
            }
            assert!(turned > 6.0, "{what}: it hardly turned: {turned}");
            let up = (a.frames.rot(B::Head).inverse() * Vec3::Y).abs();
            assert!(up.max_element() > 0.93, "{what}: it lies on an edge: {up}");
            assert!(a.face.gaze.iter().any(|g| g[0].abs() + g[1].abs() > 0.3), "{what}: it looks at nobody");
        }
    }

    /// Somebody hopping past a wall has a hand on it. Somebody hopping across a field has not.
    #[test]
    fn a_hand_along_the_wall() {
        let mut r = Rng::new(8);
        let wall = |x: f32, _: f32, y: f32| (if x > 0.46 { if y > 1.5 { 3.0f32 } else { 1.0 } } else { 0.0 }, Vec3::Y);
        for class in [Class::Basic, Class::Fembot, Class::Nandroid] {
            for gone in [Seat::LegL, Seat::LegR] {
                let mut d = Droid::new(class, 0, &mut r);
                d.take(gone);
                for (g, there) in [(&wall as Ground, true), (&FLAT as Ground, false)] {
                    let (mut a, m) = one(&d, &Cast::plain(), 3);
                    let mut d = drive(g, &m, Stance::Stand);
                    d.vel = Vec3::new(0.0, 0.0, -0.5);
                    let (mut near, mut finds) = (0, 0);
                    go(&mut a, &mut d, 4.0, &mut |a, d, t| {
                        let h = d.pos + Vec3::from(a.grip(true).translation) / 32.0;
                        near += (t > 1.0 && (h.x - 0.46).abs() < 0.09 && h.y > 0.6) as i32;
                        finds += a.works.as_ref().unwrap().gait.rail_at.is_some() as i32;
                        assert!(h.x < 0.55 || !there, "{class:?}: a hand is in the wall");
                    });
                    assert!(near > 90 || !there, "{class:?} without its {}: {near}", gone.name());
                    assert_eq!(finds > 0, there, "{class:?} without its {}", gone.name());
                }
            }
        }
    }

    /// Struck by anything anywhere, and with current in them for as long as it likes: on the ground, not in it, and still again
    /// in the end.
    #[test]
    fn current_and_blows() {
        let mut bad = vec![];
        for (n, (what, mut a, m)) in sorts().into_iter().enumerate() {
            for (k, (part, how)) in [(Part::Chest, Harm::Shock), (Part::ForeArmL, Harm::Shock), (Part::ThighR, Harm::Shock), (Part::Head, Harm::Shock), (Part::Belly, Harm::Club), (Part::UpArmR, Harm::Gun), (Part::ShinL, Harm::Heavy)].into_iter().enumerate() {
                let mut d = drive(&FLAT, &m, Stance::Stand);
                for _ in 0..10 {
                    a.update(1.0 / 20.0, &d);
                }
                for f in 0..70 {
                    let t = f as f32 / 15.0;
                    d.reel = Some(crate::anim::reel::Reel { part, how, force: [0.5, 1.0, 1.4][(n + k) % 3], t, dir: Vec3::new(0.1, 0.0, 1.0).normalize(), n: (n * 10 + k) as u32 + 1, at: [0.05, 0.5] });
                    d.shock = if how == Harm::Shock { (1.0 - 0.22 * t).max(0.0) } else { 0.0 };
                    d.stance = if (n + k) % 2 == 0 && (3..40).contains(&f) { Stance::Down } else { Stance::Stand };
                    a.update(1.0 / 15.0, &d);
                    assert!(whole(&a), "{what}: {how:?} on the {part:?}");
                    let ((b, low), hand) = (a.lowest_of(&a.frames, true), hands(&a));
                    if low < -2.0 || hand < -1.4 {
                        bad.push(format!("{what}: {how:?} on the {part:?}, {t:.1} s, {:?}: {b:?} {low:.1}, hands {hand:.1}", d.stance));
                    }
                }
            }
        }
        let some: Vec<String> = bad.iter().step_by((bad.len() / 40).max(1)).cloned().collect();
        assert!(bad.is_empty(), "{} times, in texels:\n  {}", bad.len(), some.join("\n  "));
    }
}
