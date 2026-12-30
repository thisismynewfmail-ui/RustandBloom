//! What the porter does with somebody.
//!
//! His own two arms do whatever has to do with the person: they ask, they open hands, they take a strap off a shoulder, they brush. The six on the rail go round, a sixth at a time, with
//! a click: the first of them catches what falls out of the bag over the grating, the next has it already on its way behind, the one after that puts it down on the belt, and the rest of them come round
//! again with empty hands. So nothing ever waits, and nobody can say afterwards which of them it was.
//!
//! What a thing is decides how it is taken, looked at and put down (`regards`); who somebody is decides how long that lasts.

use super::porter::{hangs, rest_of, rests, ARM, BAG, BELL, CAR, DEEP, HOOK, LINING, MOUTH, RAIL, ROUND, SHOULDER, STANDS, TRAY, WAIST, WHOSE};
use super::porter_hands::{self as hands, aim, claw, finger, grip, laid, pinch, stands, upright, Grip, Shape, Way_, FIST, FLAT, HOOKED, POINTS, REST, SAUCER, WIDE};
use super::rattle_plate::{self as plate, Plate};
use super::*;
use crate::body::{Body, Figure, Held, Part, J};
use crate::dice::Dice;
use crate::kit::{Id, P3};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, PI};

/// His own hands, in the order of [`ARM`]: at their right side, and at their left.
const R: usize = 6;
const L: usize = 7;
/// Where the belt runs, and how high its top is.
const BELT_Z: f32 = 1.95;
const BELT_Y: f32 = 0.80;

/// A glove, and what it is about.
struct Glove {
    h: Hand,
    tool: Id,
    f: [[Id; 2]; 5],
    side: f32,
    big: f32,
    /// how it stands just now, in the room, and how far it has been turned for that; and where its wrist is
    q: Quat,
    roll: f32,
    at: Vec3,
    /// it goes round with the rail; if not, it is about something in the room, and the rail has to wait. And how far round that was when it was said where it is
    rides: bool,
    ring: f32,
    /// what it has
    has: Option<(u8, Grip)>,
}

/// Everything one has to know while a score is written.
struct Porter<'a> {
    rig: &'a Rig,
    j: &'a Job,
    p: Plate,
    /// how large they are, 1 for 1.65 m
    k: f32,
    /// how long things take: 1 as he likes it, less when there is a queue
    slow: f32,
    g: Vec<Glove>,
    /// how far round the rail has gone, all six of them together, in degrees
    ring: f32,
    /// how far it has been let down, or drawn up
    wheel: f32,
    him: Id,
    /// how far he leans to their right and over them just now; how he is turned with that; and both of them before he began to, and when that was and how long it took
    lean: Vec3,
    bent: Quat,
    was: (Vec3, Quat, f32, f32),
    /// the last time the rail went round: when, for how long, from where to where, and how
    round: (f32, f32, [f32; 2], Ease),
    /// which of their things are in their left hand, in their right, and in the bag
    hand: [Option<u8>; 2],
    bag: Vec<u8>,
    /// the bag itself, if it is one of the things; which of the three it looks like; is there one?
    whole: Option<u8>,
    kind: usize,
    has_bag: bool,
    /// how they are turned, degrees
    deg: f32,
    /// where their wrists are held, measured from the plate
    wrist: [Vec3; 2],
    /// how much they fight it, all told
    fights: f32,
    /// how far down he has to come for somebody small, as long as it is about them
    stoop: f32,
    /// how many things have been put down on the belt
    next: f32,
    /// the last time anybody said anything, so that nobody talks into it
    said: std::cell::Cell<f32>,
    /// until when his cap turns to what it is turned to; and where that is
    eyes: std::cell::Cell<(f32, Vec3)>,
}

/// What somebody has with them when they come to him, and how they have it: which of the things in the left hand, which in the right, which of them in the bag; the bag itself, if it is one of the things; which
/// of the three it looks like; and where their wrists are, measured from the plate, for somebody of 1.65 m.
struct Brings {
    hand: [Option<u8>; 2],
    bag: Vec<u8>,
    whole: Option<u8>,
    kind: usize,
    has_bag: bool,
    wrist: [Vec3; 2],
}
impl Brings {
    /// What nobody has said is decided here: what is large or long is in a hand, the rest in the bag. `Job::kind`: which bag it is, from 1 on; nought, and it is any of them.
    fn of(j: &Job, dice: &mut Dice) -> Brings {
        let arm = |i: usize| j.has & [Part::ArmL, Part::ArmR][i].bit() != 0;
        let (mut hand, mut bag, mut whole) = ([None, None], vec![], None);
        let n = j.things.iter().filter(|q| q.there()).count();
        for (i, q) in j.things.iter().enumerate().filter(|(_, q)| q.there()) {
            let i = i as u8;
            if q.sort == sort::BAG && whole.is_none() { whole = Some(i); continue; }
            let large = q.mass > 3.5 || q.size[1] > 0.45 || matches!(q.sort, sort::WEAPON | sort::PART | sort::SOMEBODY);
            let want = match q.from { from::HAND_L => Some(0), from::HAND_R | from::FIST => Some(1), from::NOWHERE if large || n == 1 && dice.chance(0.6) => Some(1), _ => None };
            match want { Some(w) if arm(w) && hand[w].is_none() => hand[w] = Some(i), Some(w) if arm(1 - w) && hand[1 - w].is_none() => hand[1 - w] = Some(i), _ => bag.push(i) }
        }
        let has_bag = whole.is_some() || !bag.is_empty();
        // (a satchel hangs from the shoulder; the other two are carried, if there is a hand for it)
        let kind = if hand[1].is_none() && arm(1) { let k = dice.below(3); if j.kind > 0 { (j.kind as usize - 1) % 3 } else { k } } else { 0 };
        let wrist = [0usize, 1].map(|i| {
            let x = [-1.0f32, 1.0][i];
            let q = hand[i].map(|n: u8| j.things[n as usize]);
            match q {
                Some(q) if q.mass > 8.0 => Vec3::new(x * 0.40, 0.80, -0.10),
                Some(q) if q.size[1] > 0.5 => Vec3::new(x * 0.38, 0.90, -0.20),
                Some(_) => Vec3::new(x * 0.34, 0.99, -0.33),
                None if i == 1 && has_bag && kind > 0 => Vec3::new(x * 0.32, 0.70, -0.04),
                None => Vec3::new(x * 0.27, 0.71, -0.05),
            }
        });
        Brings { hand, bag, whole, kind, has_bag, wrist }
    }
}
/// How somebody has a thing in a hand that is there, turned by so many degrees.
fn held_in(q: &Thing, hand: Vec3, deg: f32) -> Affine3A {
    let up = upright(q);
    let high = if up == Quat::IDENTITY { q.size[1] } else { q.size[2] };
    let at = match grip(q, 1.0, 1.0, 0).way {
        Way_::Edge => hand + Vec3::Y * (high * 0.5 - 0.030).max(0.012),
        Way_::Bar => hand + Vec3::Y * high * 0.06,
        Way_::Handle => hand - Vec3::Y * (high * 0.5 - 0.02),
        Way_::Over if q.mass > 8.0 => hand - Vec3::Y * (high * 0.5 - 0.03),
        Way_::Over => hand + Vec3::Y * (high * 0.5 + 0.022),
    };
    world(at, yaw(deg) * up)
}
/// Over which shoulder the satchel hangs, and how it is turned there.
const STRAP: Vec3 = Vec3::new(0.190, 1.218, 0.004);
fn at_the_hip() -> Quat {
    Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x((-13.0f32).to_radians())
}

/// What whoever is on the way to him has in their hands and over their shoulder, as he finds it in his first second: for whoever draws them on the way. Their soles are at nought, and they look to -z.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Carried {
    /// where their wrists are held, left and right; nothing: as they like
    pub wrists: [Option<Vec3>; 2],
    /// which of the things are in a hand: the middle of its box, and how it is turned
    pub things: Vec<(u8, Affine3A)>,
    /// which of the three bags they have, and where what it hangs from is
    pub bag: Option<(u8, Affine3A)>,
}
pub fn carried(j: &Job) -> Carried {
    let b = Brings::of(j, &mut Dice::new(j.seed));
    let (k, low) = (Plate::big(j), Plate::low(j));
    let on = |p: Vec3| Vec3::new(p.x, if low > 0.0 { (p.y - low).max(0.06) } else { p.y }, p.z) * k;
    let pins = vec![(J::WristL, on(b.wrist[0]), 1.0), (J::WristR, on(b.wrist[1]), 1.0)];
    let stands = Figure { has: j.has, ..Figure::new(j.tall) }.pose(&Held { seat: Affine3A::from_translation(Vec3::new(0.0, (0.770 - low) * k, 0.012)), pins, ..Default::default() }, 0.0);
    let hand = |w: usize| stands.pos([J::HandL, J::HandR][w]);
    let arm = |w: usize| j.has & [Part::ArmL, Part::ArmR][w].bit() != 0;
    Carried {
        wrists: [0usize, 1].map(|w| (arm(w) && (b.hand[w].is_some() || w == 1 && b.has_bag && b.kind > 0)).then(|| on(b.wrist[w]))),
        things: (0..2).filter_map(|w| b.hand[w].map(|n| (n, held_in(&j.things[n as usize], hand(w), 0.0)))).collect(),
        bag: b.has_bag.then(|| (b.kind as u8, if b.kind == 0 { world(on(STRAP), at_the_hip()) } else { world(hand(1), Quat::from_rotation_y(FRAC_PI_2)) })),
    }
}

pub fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut v = Porter::begins(&mut s, rig, j);
    match j.option {
        1 => v.all(&mut s),
        2 => v.hold(&mut s),
        3 => v.carry(&mut s),
        4 => v.back(&mut s),
        _ => v.one(&mut s),
    }
    s.done()
}

fn world(at: Vec3, q: Quat) -> Affine3A {
    Affine3A::from_rotation_translation(q, at)
}
fn yaw(deg: f32) -> Quat {
    Quat::from_rotation_y(deg.to_radians())
}
fn soft(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl<'a> Porter<'a> {
    // ------------------------------------------------------------- how it begins

    fn begins(s: &mut Score, rig: &'a Rig, j: &'a Job) -> Porter<'a> {
        let p = Plate::of(rig);
        let k = Plate::big(j);
        let g: Vec<Glove> = (0..8).map(|i| {
            let a = rig.arm(ARM[i]);
            let f = [0, 1, 2, 3, 4].map(|n| finger(ARM[i], n).map(|b| rig.bone(&b)));
            for (n, q) in f.iter().enumerate() { for m in 0..2 { s.mine(q[m]); s.set(q[m], Dof::RX, REST[n][m]); } }
            let (at, way, roll) = rest_of(rig, i);
            s.rests(a, at, way);
            s.rolled(a, roll);
            let (o, q) = rests(i);
            let x = if i < 6 { Affine3A::from_rotation_translation(yaw(STANDS[i]), RAIL.into()) } else { Affine3A::from_translation(WAIST.into()) } * Affine3A::from_rotation_translation(q, o);
            let (_, q, at) = x.to_scale_rotation_translation();
            Glove { h: s.hand(a), tool: rig.arms[a].tool, f, side: if WHOSE[i].1 { 1.0 } else { -1.0 }, big: rig.arms[a].l3 / hands::HOLD, q, roll, at, rides: i < 6, ring: 0.0, has: None }
        }).collect();
        for b in CAR { s.mine(rig.bone(b)); }
        for b in BAG.into_iter().chain(LINING).chain(["brush", "tag"]) { let b = rig.bone(b); s.mine(b); s.shown(b, 0.0, 0.0, false); }
        for b in MOUTH { s.mine(rig.bone(b)); }
        s.mine(rig.bone("weight"));
        s.set(rig.bone("weight"), Dof::RZ, -135.0);
        let him = rig.bone("him");
        // ---- what they have, and where
        let Brings { hand, bag, whole, kind, has_bag, wrist } = Brings::of(j, &mut s.dice);
        let slow = 0.74 + 0.36 * j.cruel;
        Porter { rig, j, p, k, slow, g, ring: 0.0, wheel: 0.0, him, lean: Vec3::ZERO, bent: Quat::IDENTITY, was: (Vec3::ZERO, Quat::IDENTITY, -9.0, 1.0), round: (-9.0, 1.0, [0.0; 2], Ease::Line), hand, bag, whole, kind, has_bag, deg: 0.0, wrist, fights: if j.awake { j.fight } else { 0.0 }, stoop: (1.02 * k - Plate::low(j) * k + 0.14 - 1.12).clamp(-0.62, 0.0) * 0.92, next: 0.0, said: std::cell::Cell::new(-9.0), eyes: std::cell::Cell::new((-9.0, plate::AT.into())) }
    }

    // ------------------------------------------------------------- where things are

    /// The middle of the rail, as high as it hangs just now.
    fn rail(&self) -> Vec3 {
        Vec3::from(RAIL) + Vec3::Y * self.wheel
    }
    /// The rail is let down for whoever is small, or sits, or drawn up again.
    fn lets_down(&mut self, s: &mut Score, t: f32, to: f32) {
        if (to - self.wheel).abs() < 0.01 { return; }
        let w = self.part("wheel");
        s.go(w, Dof::Y, t, 0.8, to, Ease::Oil);
        s.hum(t, 0.8, "arm.on.mill.hoistmotor", Spot::On(w, Vec3::ZERO), 0.35, 1.2);
        for a in 0..6 { if self.g[a].rides { self.g[a].at.y += to - self.wheel; } }
        self.wheel = to;
    }

    fn thing(&self, i: u8) -> Thing {
        self.j.things[i as usize]
    }
    fn part(&self, n: &str) -> Id {
        self.rig.bone(n)
    }
    /// A place on them, for somebody of 1.65 m who stands on the plate and looks before them.
    fn on(&self, p: Vec3) -> Vec3 {
        Plate::place(self.j, self.deg, p.into())
    }
    /// The same as something to hold them by, that goes with the plate.
    fn plate_at(&self, p: Vec3) -> Spot {
        let low = Plate::low(self.j);
        Spot::On(self.p.plate, Vec3::new(p.x, if low > 0.0 { (p.y - low).max(0.06) } else { p.y }, p.z) * self.k)
    }
    fn arm_there(&self, w: usize) -> bool {
        self.j.has & [Part::ArmL, Part::ArmR][w].bit() != 0
    }
    /// How they stand there, as nearly as one can know beforehand.
    fn body(&self) -> Body {
        let b = Figure { has: self.j.has, ..Figure::new(self.j.tall) };
        let x = Affine3A::from_rotation_translation(yaw(self.deg), plate::AT.into());
        let pins = vec![(J::WristL, self.on(self.wrist[0]), 1.0), (J::WristR, self.on(self.wrist[1]), 1.0)];
        b.pose(&Held { seat: x * Affine3A::from_translation(Vec3::new(0.0, (0.770 - Plate::low(self.j)) * self.k, 0.012)), pins, ..Default::default() }, 0.0)
    }
    /// Where the shoulder of an arm is just now.
    fn shoulder(&self, a: usize) -> Vec3 {
        if a < 6 { self.round_at(STANDS[a] + self.ring, ROUND, -0.09) } else { let x = if a == R { 1.0 } else { -1.0 }; Vec3::from(WAIST) + self.lean + Vec3::from(SHOULDER) * Vec3::new(x, 1.0, 1.0) }
    }
    /// How far round the rail is at that moment.
    fn ring_at(&self, t: f32) -> f32 {
        let (t0, secs, [a, b], e) = self.round;
        a + (b - a) * e.at((t - t0) / secs.max(0.02))
    }
    /// How a shoulder hangs at that moment: an arm turns about the up and down of it, and one of his own hangs from him, however he leans.
    fn hung_in(&self, a: usize, t: f32) -> Affine3A {
        let down = Quat::from_rotation_x(PI);
        if a < 6 { let phi = yaw(STANDS[a] + self.ring_at(t)); return world(self.rail() + phi * Vec3::new(0.0, -0.090, -ROUND), phi * down); }
        let (lean, bent, t0, secs) = self.was;
        let k = soft((t - t0) / secs.max(0.02));
        world(Vec3::from(WAIST) + lean.lerp(self.lean, k), bent.slerp(self.bent, k)) * world(Vec3::from(SHOULDER) * Vec3::new(if a == R { 1.0 } else { -1.0 }, 1.0, 1.0), down)
    }
    /// How far its elbow goes in one picture at the most, and its hand; and how much of the way they are where they should not be: if its wrist goes there from where it is (`car`: to a place
    /// that goes round with the rail) on that bow.
    #[allow(clippy::too_many_arguments)]
    fn swing(&self, a: usize, secs: f32, e: Ease, to: Vec3, car: bool, bow: Vec3) -> [f32; 3] {
        let q = &self.rig.arms[self.g[a].h.arm];
        let (from, rides, on, t0) = (self.g[a].at, self.g[a].rides && a < 6, self.g[a].ring, self.t(a));
        let pictures = (secs * 30.0).max(1.0);
        let n = (pictures.round() as usize).clamp(4, 15);
        let mut was: Option<(Vec3, Vec3)> = None;
        let (mut elbow, mut hand, mut ill) = (0.0f32, 0.0f32, 0.0f32);
        for i in 0..=n {
            let u = i as f32 / n as f32;
            let m = e.at(u);
            let hung = self.hung_in(a, t0 + u * secs);
            let ring = if a < 6 { self.ring_at(t0 + u * secs) } else { 0.0 };
            let there = |p: Vec3, goes: bool, on: f32| if goes { self.rail() + yaw(ring - on) * (p - self.rail()) } else { p };
            let w = there(from, rides, on).lerp(there(to, car, self.ring), m) + bow * (4.0 * m.clamp(0.0, 1.0) * (1.0 - m.clamp(0.0, 1.0)));
            let l = hung.inverse().transform_point3(w);
            let (r, y) = (l.x.hypot(l.z) - q.lead, l.y - q.lift);
            let far = r.hypot(y).clamp((q.l1 - q.l2).abs() + 0.01, q.l1 + q.l2 - 0.004);
            let k = y.atan2(r) + q.bend * ((q.l1 * q.l1 + far * far - q.l2 * q.l2) / (2.0 * q.l1 * far)).clamp(-1.0, 1.0).acos();
            let e = hung.transform_point3(Quat::from_rotation_y((-l.x).atan2(-l.z)) * Vec3::new(0.0, q.lift + k.sin() * q.l1, -q.lead - k.cos() * q.l1));
            if let Some((b, v)) = was { (elbow, hand) = (elbow.max((e - b).length()), hand.max((w - v).length())); }
            was = Some((e, w));
            // (before them, as far as one can still think that it is about them; or in his chest. His own two have to do with them, and are told each time how they go)
            for (p, k) in [(w, 1.0f32), (e, 1.0), (w.lerp(e, 0.5), 0.7)].into_iter().take(if a < 6 { 3 } else { 0 }) {
                let d = p - Vec3::from(plate::AT);
                if d.x.abs() < 0.42 * self.k && d.z > -1.45 && d.z < 0.30 && p.y > 0.45 * self.k && p.y < self.j.tall + 0.30 { ill += k * if d.z > -0.32 { 4.0 } else if d.z > -0.65 { 1.5 } else { 0.4 }; }
                let d = p - Vec3::from(WAIST) - self.lean;
                if d.x.abs() < 0.34 && d.z.abs() < 0.24 && (-0.05..1.30).contains(&d.y) { ill += k * 0.6; }
            }
        }
        [elbow * n as f32 / pictures, hand * n as f32 / pictures, ill / n as f32]
    }
    /// Whoever goes by right under their own shoulder with a hand has the elbow on the other side of them within a blink; and nobody passes with a hand before whoever stands there, but over
    /// them. So a hand goes round the one and over the other: this is the bow on which it does, the one it was to go on, or the nearest to it that will do.
    fn round_itself(&self, a: usize, secs: f32, e: Ease, to: Vec3, car: bool, bow: P3) -> P3 {
        let bow = Vec3::from(bow);
        // (a hand's breadth is no way)
        if (to - self.g[a].at).length() < 0.30 && !(car && a < 6) { return bow.into(); }
        let was @ [elbow, hand, ill] = self.swing(a, secs, e, to, car, bow);
        // (whoever is quick may swing it quickly)
        let easy = (1.3 / (secs * 30.0).max(1.0)).max(0.11);
        if elbow < easy && ill < 0.03 { return bow.into(); }
        let much = |v: [f32; 3], by: Vec3| (v[0] - easy).max(0.0) * 6.0 + (v[1] - hand.max(0.20)).max(0.0) * 9.0 + v[2] * 5.0 + by.length() * 0.35;
        let mut best = (much(was, Vec3::ZERO), Vec3::ZERO);
        let mut tries = |by: Vec3| { let m = much(self.swing(a, secs, e, to, car, bow + by), by); if m < best.0 { best = (m, by); } best.1 };
        let mut over = Vec3::ZERO;
        if ill >= 0.03 { for up in [0.35f32, 0.70, 1.05] { over = tries(Vec3::Y * up); } }
        // (first which way, and then how far)
        let mut round = over;
        for i in 0..8 { let q = i as f32 * PI / 4.0; round = tries(over + Vec3::new(q.cos(), 0.0, q.sin()) * 0.42); }
        for k in [0.5f32, 1.6] { tries(over + (round - over) * k); }
        (bow + best.1).into()
    }
    /// A place on the round of the rail: so many degrees, so far out, so much over it.
    fn round_at(&self, deg: f32, r: f32, y: f32) -> Vec3 {
        self.rail() + yaw(deg) * Vec3::new(0.0, y, -r)
    }
    /// Where each of the six has got to: 0 at the grating, 1 at the side, 2 over the belt, 3, 4, 5 on the way back.
    fn place(&self, a: usize) -> i32 {
        ((-(STANDS[a] + self.ring) - 30.0) / 60.0).round().rem_euclid(6.0) as i32
    }
    fn who(&self, place: i32) -> usize {
        (0..6).find(|a| self.place(*a) == place).expect("there is one at every place")
    }

    // ------------------------------------------------------------- what a glove does

    /// All its fingers go to that, one a little after the other.
    fn shape(&self, s: &mut Score, a: usize, t: f32, secs: f32, to: &Shape, e: Ease) {
        let first = s.dice.below(5);
        for i in 0..5 {
            let late = secs * 0.10 * ((i + first) % 5) as f32;
            for n in 0..2 { s.go(self.g[a].f[i][n], Dof::RX, t + late, secs * 0.8, to[i][n], e); }
        }
    }
    /// It goes somewhere and stands there like that: `x` is where its wrist is to be.
    fn goes(&mut self, s: &mut Score, a: usize, secs: f32, x: Affine3A, e: Ease, arc: P3) {
        let l3 = self.rig.arms[self.g[a].h.arm].l3;
        let (_, q, at) = x.to_scale_rotation_translation();
        let arc = self.round_itself(a, secs, e, at, false, arc);
        let (d, r) = aim(q);
        let g = &mut self.g[a];
        // (it never goes the long way round)
        let r = r + 360.0 * ((g.roll - r) / 360.0).round();
        s.point(&g.h, Way::Dir(d), secs);
        s.roll(&g.h, r, secs, Ease::Soft);
        s.over(&mut g.h, Spot::At(at + q * (Vec3::NEG_Y * l3)), secs, e, arc);
        (g.q, g.roll, g.at, g.rides) = (q, r, at, false);
    }
    /// The same, so far from where it is, and turned so much more about the room's axes.
    fn shifts(&mut self, s: &mut Score, a: usize, secs: f32, by: Vec3, turn: Quat, e: Ease) {
        let (at, q) = (self.g[a].at, self.g[a].q);
        if self.g[a].rides && a < 6 { let phi = yaw(STANDS[a] + self.ring); let l = phi.inverse() * (at + by - self.rail()); self.goes_with(s, a, secs, l, turn * q, secs, e); } else { self.goes(s, a, secs, world(at + by, turn * q), e, [0.0; 3]); }
    }
    fn t(&self, a: usize) -> f32 {
        self.g[a].h.t
    }
    /// It does nothing before then.
    fn until(&mut self, a: usize, t: f32) {
        self.g[a].h.t = self.g[a].h.t.max(t);
    }
    fn waits(&mut self, s: &mut Score, a: usize, secs: f32) {
        s.wait(&mut self.g[a].h, secs);
    }
    /// How something comes to lie on the grating, `deg` round or otherwise: so that a hand gets at it from where that arm comes from, and with its elbow out to the side, and not before whoever stands there.
    fn lies_there(&self, i: u8, at: Vec3, turn: Quat, deg: f32) -> Quat {
        let a = self.who(0);
        let wrist = |d: f32| self.holds(a, i, world(at, yaw(d) * turn)).1.translation.x;
        if wrist(deg) > 0.86 { return yaw(deg) * turn; }
        let d = [deg + 180.0, deg - 62.0, deg + 62.0, deg].into_iter().max_by(|a, b| wrist(*a).total_cmp(&wrist(*b))).expect("there are four");
        yaw(d) * turn
    }
    /// How it would stand to have hold of something that is there, like that: the best of the ways there are, for an arm that comes from where this one comes from.
    fn holds(&self, a: usize, i: u8, x: Affine3A) -> (Grip, Affine3A) {
        let from = self.shoulder(a);
        let q = self.thing(i);
        let mut best: Option<(f32, Grip, Affine3A)> = None;
        for n in 0..4 {
            let g = grip(&q, self.g[a].side, self.g[a].big, n);
            let t = x * g.lies.inverse();
            let away = (Vec3::from(t.translation) - from).with_y(0.0).normalize_or(Vec3::NEG_Z);
            let (f, p) = (t.transform_vector3(Vec3::NEG_Y), t.transform_vector3(Vec3::NEG_Z));
            // (a hand comes from its own shoulder, and never from under the table)
            let k = f.dot(away) - p.dot(away) * 0.6 - 2.0 * p.y.max(0.0) - 1.6 * f.y.max(0.0) - 6.0 * (f.dot(Vec3::Z) - 0.80).max(0.0);
            if best.as_ref().is_none_or(|b| k > b.0 + 0.01) { best = Some((k, g, t)); }
        }
        let (_, g, t) = best.expect("there are four of them");
        (g, t)
    }
    /// It has it: from now on the thing is where the glove is.
    fn has(&mut self, s: &mut Score, a: usize, i: u8, g: Grip, secs: f32) {
        let (_, q, at) = g.lies.to_scale_rotation_translation();
        s.lay(i, self.g[a].h.t, secs, Spot::On(self.g[a].tool, at), q, Ease::Soft, [0.0; 3]);
        self.g[a].has = Some((i, g));
    }
    /// A glove goes to something that is there, like that (`x`), shuts round it, and has it. Says when.
    fn takes(&mut self, s: &mut Score, a: usize, i: u8, x: Affine3A, secs: f32, arc: P3) -> f32 {
        let (g, to) = self.holds(a, i, x);
        let t = self.t(a);
        self.shape(s, a, t + secs * 0.3, secs * 0.5, &g.open, Ease::Soft);
        let e = *s.dice.pick(&[Ease::Soft, Ease::Snap, Ease::Stalk, Ease::Soft]);
        let back = to.transform_vector3(Vec3::Y) * 0.11 + Vec3::Y * 0.05;
        self.goes(s, a, secs, Affine3A::from_translation(back) * to, e, arc);
        self.goes(s, a, 0.18 * self.slow + 0.05, to, Ease::Soft, [0.0; 3]);
        let t = self.t(a);
        self.shape(s, a, t - 0.05, 0.16, &g.shut, Ease::Snap);
        self.waits(s, a, 0.09);
        self.has(s, a, i, g, 0.10);
        self.waits(s, a, 0.05);
        let q = self.thing(i);
        s.sound(self.t(a), touch(&q), Spot::On(self.g[a].tool, Vec3::ZERO), 0.35, s.dice.clone().range(0.9, 1.1));
        self.t(a)
    }
    /// It carries what it has there, so that the thing is there like that.
    fn brings(&mut self, s: &mut Score, a: usize, secs: f32, x: Affine3A, e: Ease, arc: P3) {
        let g = self.g[a].has.as_ref().expect("it has something").1;
        self.goes(s, a, secs, x * g.lies.inverse(), e, arc);
    }
    /// How somebody holds a thing up whose hand comes from where this one comes from: the thing at that place, upright, its face as nearly as may be towards `to`.
    fn shown_at(&self, a: usize, at: Vec3, to: Vec3) -> Affine3A {
        let (i, g) = self.g[a].has.as_ref().expect("it has something");
        let q = self.thing(*i);
        let look = (to - at).with_y(0.0).normalize_or(Vec3::NEG_Z);
        let up = upright(&q);
        let from = self.shoulder(a);
        let mut best = (f32::MIN, Affine3A::IDENTITY);
        for n in 0..4 {
            let x = world(at, yaw((-look.x).atan2(-look.z).to_degrees() + n as f32 * 90.0) * up);
            let t = x * g.lies.inverse();
            let away = (Vec3::from(t.translation) - from).with_y(0.0).normalize_or(Vec3::NEG_Z);
            let (f, p) = (t.transform_vector3(Vec3::NEG_Y), t.transform_vector3(Vec3::NEG_Z));
            let k = f.dot(away) - 0.6 * p.dot(away) - 2.0 * p.y.max(0.0) - 6.0 * (f.dot(Vec3::Z) - 0.80).max(0.0) - if n % 2 == 1 { 0.9 } else { 0.0 };
            if k > best.0 { best = (k, x); }
        }
        best.1
    }
    /// It lets go of what it has, that lies there from now on.
    fn leaves(&mut self, s: &mut Score, a: usize, x: Affine3A) -> f32 {
        let (i, g) = self.g[a].has.take().expect("it has something");
        let (_, q, at) = x.to_scale_rotation_translation();
        let t = self.t(a);
        self.shape(s, a, t, 0.16, &g.open, Ease::Out);
        s.lay(i, t, 0.10, Spot::At(at), q, Ease::Soft, [0.0; 3]);
        self.waits(s, a, 0.12);
        self.t(a)
    }
    /// One of his own goes back to where it belongs: the one over the other, before his belt.
    fn folds(&mut self, s: &mut Score, a: usize, secs: f32, arc: P3) {
        let (at, way, roll) = rest_of(self.rig, a);
        let (o, q) = rests(a);
        let arc = self.round_itself(a, secs, Ease::Soft, Vec3::from(WAIST) + o, false, arc);
        let g = &mut self.g[a];
        let r = roll + 360.0 * ((g.roll - roll) / 360.0).round();
        let t = g.h.t;
        s.point(&g.h, way, secs);
        s.roll(&g.h, r, secs, Ease::Soft);
        s.over(&mut g.h, at, secs, Ease::Soft, arc);
        (g.q, g.roll, g.at, g.rides) = (q, r, Vec3::from(WAIST) + o, false);
        self.shape(s, a, t + secs * 0.4, 0.4, &REST, Ease::Soft);
    }

    // ------------------------------------------------------------- the rail

    /// The rail goes on by a sixth (or by `n` of them): all six with it. Says when it stands.
    fn turns(&mut self, s: &mut Score, t: f32, secs: f32, n: f32, e: Ease) -> f32 {
        self.round = (t, secs, [self.ring, self.ring - 60.0 * n], e);
        self.ring -= 60.0 * n;
        for b in CAR { s.go(self.part(b), Dof::RY, t, secs, self.ring, e); }
        let rail = self.rail();
        for a in 0..6 {
            let g = &mut self.g[a];
            if !g.rides { continue; }
            // (a glove that goes round turns with its arm)
            g.q = yaw(-60.0 * n) * g.q;
            g.at = rail + yaw(-60.0 * n) * (g.at - rail);
            g.ring -= 60.0 * n;
            let r = aim(g.q).1;
            g.roll = r + 360.0 * ((g.roll + 60.0 * n - r) / 360.0).round();
            s.roll(&s.hand_at(g.h.arm, t), g.roll, secs, e);
        }
        let at = Spot::at([RAIL[0], RAIL[1] + 0.75, RAIL[2]]);
        s.hum(t, secs, "arm.on.mill.ringgear", at, 0.30 + 0.1 * n.abs().min(3.0), 0.85);
        for i in 0..n.abs().round() as i32 { s.sound(t + secs * (i as f32 + 0.94) / n.abs(), "arm.mill.ratchet", at, 0.40, 1.0); }
        t + secs
    }
    /// One of the six is, `secs` from now, there on its car (measured from the middle of the rail as it was made: its own way out is -z, and behind it is -x), stands like that when the rail
    /// has come to rest (`long` from now), and goes round with it.
    #[allow(clippy::too_many_arguments)]
    fn goes_with(&mut self, s: &mut Score, a: usize, secs: f32, at: Vec3, q: Quat, long: f32, e: Ease) {
        let car = self.part(CAR[a]);
        let l3 = self.rig.arms[self.g[a].h.arm].l3;
        let (phi, rail) = (yaw(STANDS[a] + self.ring), self.rail());
        let (d, r) = aim(q);
        let bow = self.round_itself(a, secs, e, rail + phi * at, true, [0.0; 3]);
        let g = &mut self.g[a];
        let r = r + 360.0 * ((g.roll - r) / 360.0).round();
        s.point(&g.h, Way::With(car, phi.inverse() * d), secs);
        s.roll(&g.h, r, long, Ease::Soft);
        s.over(&mut g.h, Spot::On(car, at + phi.inverse() * (q * (Vec3::NEG_Y * l3))), secs, e, bow);
        (g.q, g.roll, g.at, g.rides, g.ring) = (q, r, rail + phi * at, true, self.ring);
    }
    /// It hangs as it does when nothing is asked of it, wherever the rail has got to.
    fn hangs(&mut self, s: &mut Score, a: usize, secs: f32) {
        let (at, q) = hangs(self.place(a));
        let phi = yaw(STANDS[a] + self.ring);
        let t = self.t(a);
        self.goes_with(s, a, secs, at, phi * q, secs, Ease::Soft);
        self.shape(s, a, t + secs * 0.3, 0.4, &REST, Ease::Soft);
    }
    /// It is lifted out of the way of somebody who is wheeled past, palm to the front, and comes down again behind them.
    fn after_you(&mut self, s: &mut Score, place: i32, from: f32, to: f32) {
        let a = self.who(place);
        self.until(a, from);
        let phi = yaw(STANDS[a] + self.ring);
        let x = if place == 1 { 1.0 } else { -1.0 };
        let q = phi * stands(Vec3::new(0.35 * x, 0.55, -0.85), Vec3::new(-0.8 * x, 0.35, -0.2));
        self.goes_with(s, a, 0.7, Vec3::new(0.62 * x, -0.62, -1.62), q, 0.7, Ease::Soft);
        self.shape(s, a, from + 0.2, 0.4, &FLAT, Ease::Soft);
        self.until(a, to);
        self.hangs(s, a, 0.9);
    }
    /// Everybody on the rail is ready for it to go on.
    fn ready(&self, t: f32) -> f32 {
        (0..6).map(|a| self.t(a)).fold(t, f32::max)
    }

    // ------------------------------------------------------------- himself

    /// He leans: so far to their right, so far over them, so far down (degrees), so far to the side, so far round.
    #[allow(clippy::too_many_arguments)]
    fn leans(&mut self, s: &mut Score, t: f32, secs: f32, x: f32, z: f32, bow: f32, tilt: f32, round: f32) {
        let e = *s.dice.pick(&[Ease::Soft, Ease::Oil]);
        // (over whoever is before him he stoops, if they are small; for all the rest he stands up)
        let y = if z < -0.05 && x.abs() < 0.30 { self.stoop } else { 0.0 };
        for (d, v) in [(Dof::X, x), (Dof::Y, y), (Dof::Z, z), (Dof::RX, -bow), (Dof::RZ, tilt), (Dof::RY, round)] { s.go(self.him, d, t, secs, v, e); }
        s.sound(t + secs * 0.3, "arm.mill.joint", Spot::On(self.him, Vec3::ZERO), 0.30, 0.8);
        self.was = (self.lean, self.bent, t, secs);
        self.lean = Vec3::new(x, y, z);
        self.bent = yaw(round) * Quat::from_rotation_z(tilt.to_radians()) * Quat::from_rotation_x((-bow).to_radians());
    }
    /// The cap turns to something: as soon as it has done with the last, and from behind him to before him, or the other way, round by the side.
    fn minds(&self, s: &mut Score, t: f32, at: Spot) {
        let (last, was) = self.eyes.get();
        let to = match at {
            Spot::At(p) => p,
            Spot::Limb(j, _) => self.body().pos(j),
            Spot::Thing(i, _) => (0..8).find(|a| self.g[*a].has.is_some_and(|h| h.0 == i)).map_or(if self.hand.contains(&Some(i)) { plate::AT.into() } else { TRAY.into() }, |a| self.g[a].at),
            _ => plate::AT.into(),
        };
        let mut t = t.max(last);
        let turns = |s: &mut Score, t: f32, secs: f32, at: Spot| { s.heeds(self.part("peg"), t, secs, Some(at), 95.0, 16.0); s.heeds(self.part("horn"), t + 0.1, secs, Some(at), 60.0, 20.0); };
        let behind = |p: Vec3| p.z > WAIST[2] - 0.15;
        if behind(was) != behind(to) {
            let x = if behind(was) { was.x } else { to.x };
            turns(s, t, 0.26, Spot::At(Vec3::new(1.7f32.copysign(x), 1.8, 0.0)));
            t += 0.27;
        }
        turns(s, t, 0.40, at);
        self.eyes.set((t + 0.41, to));
    }
    /// He says something: the bellows go, and the cap nods to it. (Not into what somebody else is saying.)
    fn says(&self, s: &mut Score, t: f32, about: &'static str) {
        if t < self.said.get() + 1.5 { return; }
        self.said.set(t);
        s.say(t, Voice::Staff, about);
        let mut q = t;
        let n = s.dice.int(2, 4);
        for i in 0..n {
            let one = s.dice.range(0.14, 0.24);
            for l in ["lung.l", "lung.r"] { let l = self.part(l); s.go(l, Dof::Long, q, one, -0.34, Ease::Soft); s.go(l, Dof::Long, q + one, one * 1.1, 0.10, Ease::Soft); }
            let v = s.dice.range(4.0, 11.0);
            let c = self.part("cap");
            s.go(c, Dof::RX, q, one, -v, Ease::Out);
            s.go(c, Dof::RX, q + one, one, if i + 1 == n { 0.0 } else { 2.0 }, Ease::Soft);
            q += one * 2.0;
        }
        for l in ["lung.l", "lung.r"] { s.go(self.part(l), Dof::Long, q, 0.4, 0.0, Ease::Soft); }
    }
    fn answers(&self, s: &mut Score, t: f32, about: &'static str) {
        if !self.j.awake || self.j.has & 1 == 0 || t < self.said.get() + 1.2 { return; }
        self.said.set(t);
        s.say(t, Voice::Victim, about);
    }
    /// They look there from then on.
    fn sees(&self, s: &mut Score, t: f32, at: Spot) {
        if self.j.awake { s.sees(0, t, Some(at)); }
    }

    // ------------------------------------------------------------- they come

    /// They come in with what they have; and he makes his bow. Says when he may begin.
    fn comes(&mut self, s: &mut Score) -> f32 {
        let t = self.p.comes(s, self.rig, self.j);
        for (i, w) in [J::WristL, J::WristR].into_iter().enumerate() {
            if !self.arm_there(i) { continue; }
            if self.hand[i].is_some() || i == 1 && self.has_bag && self.kind > 0 {
                s.pin(0, w, 0.0, 0.0, self.plate_at(self.wrist[i]), 1.0, Ease::Line);
                s.fist(0, i, 0.0, 0.0, Some(if self.j.awake { 0.86 } else { 0.45 }));
            }
        }
        // ---- the things, first of all of them, in their order: in their hands, or out of sight in the bag
        let b = self.body();
        let n = self.j.things.iter().rposition(|q| q.there()).map_or(0, |i| i + 1);
        for i in 0..n as u8 {
            let q = self.thing(i);
            if let Some(w) = self.hand.iter().position(|h| *h == Some(i)) {
                let hand = [J::HandL, J::HandR][w];
                let l = b.at(hand).inverse() * self.in_hand(&b, w, i);
                let (_, r, at) = l.to_scale_rotation_translation();
                s.thing(Spot::Limb(hand, at), r);
            } else {
                s.thing(Spot::On(self.part(BAG[self.kind]), Vec3::new(0.0, -DEEP[self.kind][0], 0.0)), laid(&q).0);
                s.size(i, 0.0, 0.0, 0.0, Ease::Line);
            }
        }
        if self.has_bag {
            let bag = self.part(BAG[self.kind]);
            s.shown(bag, 0.0, 0.0, true);
            if self.kind == 0 {
                // (over the right shoulder, and it hangs at the hip)
                s.rides(self.rig, bag, 0.0, 0.0, self.plate_at(STRAP), at_the_hip(), Ease::Line, [0.0; 3]);
            } else {
                let hand = b.at(J::HandR);
                let l = hand.inverse() * world(Vec3::from(hand.translation), Quat::from_rotation_y(FRAC_PI_2));
                let (_, r, at) = l.to_scale_rotation_translation();
                s.rides(self.rig, bag, 0.0, 0.0, Spot::Limb(J::HandR, at), r, Ease::Line, [0.0; 3]);
            }
        }
        self.after_you(s, 1, 0.0, 1.7);
        // (whoever is taller than most finds the rail drawn up)
        let high = self.over_head();
        if high > 0.0 { let w = self.part("wheel"); s.set(w, Dof::Y, high); s.go(w, Dof::Y, t - 1.0, 0.9, 0.0, Ease::Oil); s.hum(t - 1.0, 0.9, "arm.on.mill.hoistmotor", Spot::On(w, Vec3::ZERO), 0.4, 1.2); }
        // ---- his bow
        self.minds(s, 0.6, Spot::Limb(J::Head, Vec3::ZERO));
        self.leans(s, t - 0.9, 0.9, 0.0, -0.10, 15.0, 0.0, 0.0);
        if s.dice.chance(0.55) || self.j.option == 0 { self.greets(s, t - 1.5); } else { self.rings(s, t - 0.4); }
        self.says(s, t + 0.1, if self.hand.iter().all(|h| h.is_none()) && !self.has_bag { "nothing" } else { "may" });
        // (they hear him before they see him: he is behind them, and a head taller)
        self.sees(s, t - 0.5, Spot::on(self.p.plate, [0.42, 2.10, -1.10]));
        self.leans(s, t + 0.5, 0.8, 0.0, 0.0, 4.0, 0.0, 0.0);
        t + 1.0 * self.slow
    }
    /// How far the rail has to be drawn up for them to be wheeled under it.
    fn over_head(&self) -> f32 {
        (self.j.tall + 0.14 - Plate::low(self.j) * self.k + 0.06 - (RAIL[1] - 0.03)).clamp(0.0, 0.34)
    }
    /// They hold what they have in that hand away from him; or he has them hold it out: beside them, where one can get at it. Says where their wrist is then.
    fn holds_out(&mut self, s: &mut Score, t: f32, secs: f32, w: usize) {
        let x = [-1.0f32, 1.0][w];
        let far = self.hand[w].is_none_or(|i| { let q = self.thing(i); q.mass <= 8.0 && q.size[1] <= 0.5 });
        if !far || !self.arm_there(w) { return; }
        self.wrist[w] = Vec3::new(x * 0.45, if Plate::low(self.j) > 0.0 { 1.30 } else { 1.04 }, -0.27);
        s.pin(0, [J::WristL, J::WristR][w], t, secs, self.plate_at(self.wrist[w]), 1.0, Ease::Soft);
    }
    /// How a thing is in their hand: what is small sticks out at the top of it, what is large stands on it, what is long goes through it.
    fn in_hand(&self, b: &Body, w: usize, i: u8) -> Affine3A {
        held_in(&self.thing(i), b.pos([J::HandL, J::HandR][w]), self.deg)
    }
    /// The cap is lifted to them, and one sees what is under it; and it is put on again.
    fn greets(&mut self, s: &mut Score, t: f32) {
        let a = R;
        self.until(a, t);
        let (peg, cap) = (self.part("peg"), self.part("cap"));
        let l3 = self.rig.arms[self.g[a].h.arm].l3;
        // (by the brim, half way from its side to the front: so his elbow goes out to the side and behind him, and not through where his head would be. From then on the hand is where the
        // cap is, however he bows)
        let q = yaw(50.0) * stands(Vec3::new(-1.0, 0.10, -0.1), Vec3::new(0.0, 0.2, -1.0));
        let hold = Vec3::new(0.198, 0.045, -0.238);
        let peg_at = Vec3::new(0.0, 1.06 + 0.235, 0.010);
        let at = |v: &Self, by: Vec3| Vec3::from(WAIST) + v.lean + v.bent * (peg_at + by + hold);
        self.shape(s, a, t + 0.2, 0.4, &pinch(0.05), Ease::Soft);
        let secs = 0.75;
        let bow = self.round_itself(a, secs, Ease::Soft, at(self, Vec3::ZERO), false, [-0.05, 0.0, -0.22]);
        let (d, r) = aim(q);
        let here = at(self, Vec3::ZERO);
        let g = &mut self.g[a];
        let r = r + 360.0 * ((g.roll - r) / 360.0).round();
        s.point(&g.h, Way::With(cap, d), secs);
        s.roll(&g.h, r, secs, Ease::Soft);
        s.over(&mut g.h, Spot::On(cap, hold + q * (Vec3::NEG_Y * l3)), secs, Ease::Soft, bow);
        (g.q, g.roll, g.at, g.rides) = (q, r, here, false);
        self.shape(s, a, self.t(a) - 0.05, 0.14, &pinch(0.0), Ease::Snap);
        self.waits(s, a, 0.12);
        // up, a little to the front, and back
        let t = self.t(a);
        let long = 0.55 * self.slow;
        for (d, v) in [(Dof::X, -0.03f32), (Dof::Y, 0.30), (Dof::Z, -0.07), (Dof::RZ, 15.0)] { s.go(cap, d, t, 0.46, v, Ease::Soft); s.go(cap, d, t + 0.46 + long, 0.42, 0.0, Ease::Soft); }
        self.waits(s, a, 0.46 + long + 0.42);
        s.sound(self.t(a), "arm.mill.felt", Spot::On(peg, Vec3::Y * 0.24), 0.4, 1.2);
        self.shape(s, a, self.t(a), 0.2, &REST, Ease::Soft);
        self.goes(s, a, 0.6, self.beside(a), Ease::Soft, [0.2, 0.0, -0.1]);
    }
    /// Where one of his own waits when it is about to be wanted: beside him, a little before him, open.
    fn beside(&self, a: usize) -> Affine3A {
        let x = if a == R { 1.0 } else { -1.0 };
        world(Vec3::new(0.80 * x, 1.86, -0.02) + self.lean, stands(Vec3::new(-0.35 * x, -0.9, -0.5), Vec3::new(-x, 0.0, 0.3)))
    }
    /// Somebody strikes the bell on its bracket: the one of the six that is nearest.
    fn rings(&mut self, s: &mut Score, t: f32) {
        let a = self.who(5);
        self.until(a, t);
        let q = stands(Vec3::new(-0.42, -0.84, -0.18), Vec3::new(0.3, -0.5, 0.6));
        let l3 = Vec3::new(self.g[a].side * 0.030, -0.205, -0.004) * self.g[a].big;
        let over = |up: f32| world(Vec3::from(BELL) + Vec3::Y * (0.018 + up) - q * l3, q);
        self.shape(s, a, t, 0.35, &POINTS, Ease::Soft);
        self.goes(s, a, 0.65, over(0.10), Ease::Soft, [0.0, 0.1, 0.0]);
        for _ in 0..s.dice.int(1, 2) {
            self.goes(s, a, 0.10, over(0.0), Ease::In, [0.0; 3]);
            let t = self.t(a);
            s.sound(t, "arm.mill.desk_bell", Spot::at(BELL), 0.75, 1.0);
            let b = self.part("bell");
            s.go(b, Dof::Y, t - 0.02, 0.03, -0.010, Ease::Line);
            s.go(b, Dof::Y, t + 0.06, 0.10, 0.0, Ease::Snap);
            self.goes(s, a, 0.16, over(0.09), Ease::Out, [0.0; 3]);
            self.waits(s, a, 0.12);
        }
        self.hangs(s, a, 0.8);
    }

    // ------------------------------------------------------------- one by one

    fn one(&mut self, s: &mut Score) {
        let mut t = self.comes(s);
        if self.hand.iter().all(|h| h.is_none()) && !self.has_bag { self.nothing(s, t); return; }
        for w in [1usize, 0] { if let Some(i) = self.hand[w] { t = self.asks(s, t, w, i); t = self.out_of_hand(s, t, w, i); } }
        if self.has_bag { t = self.the_bag(s, t); }
        self.dismisses(s, t);
    }
    /// He holds an open glove out under what they have in their hand, and waits. Most of them give it to him.
    fn asks(&mut self, s: &mut Score, t: f32, w: usize, i: u8) -> f32 {
        let a = [L, R][w];
        let x = [-1.0f32, 1.0][w];
        self.until(a, t);
        self.holds_out(s, t + 0.1, 0.8, w);
        let b = self.body();
        let hand = b.pos([J::HandL, J::HandR][w]);
        self.leans(s, t, 0.9, 0.12 * x, -0.20, 13.0, -3.0 * x, 0.0);
        self.minds(s, t, Spot::Thing(i, Vec3::ZERO));
        self.sees(s, t + 0.3, Spot::Limb([J::HandL, J::HandR][w], Vec3::ZERO));
        // (the back of it down, before them and to the side)
        let q = stands(Vec3::new(-0.45 * x, -0.12, -0.88), Vec3::new(0.0, 1.0, -0.15));
        let at = Vec3::new(hand.x + 0.17 * x, hand.y - 0.20, hand.z + 0.02);
        self.shape(s, a, t + 0.3, 0.5, &SAUCER, Ease::Soft);
        self.goes(s, a, 1.0 * self.slow, world(at - q * Vec3::new(0.0, -0.10, 0.0), q), Ease::Soft, [0.28 * x, 0.0, -0.05]);
        let t = self.t(a);
        // the fingers beckon, one after the other
        for n in 0..4 { let f = self.g[a].f[3 - n]; let u = t + 0.10 * n as f32; for (m, v) in [(0usize, 34.0f32), (1, 46.0)] { s.go(f[m], Dof::RX, u, 0.16, v, Ease::Soft); s.go(f[m], Dof::RX, u + 0.18, 0.22, SAUCER[3 - n][m], Ease::Soft); } }
        let waits = (0.55 + 0.9 * self.fights) * self.slow;
        self.answers(s, t + 0.2, if self.thing(i).dear > 140 { "dear" } else { "here" });
        self.waits(s, a, 0.45 + waits);
        if self.fights > 0.55 { s.cue(self.t(a), What::Dread(0.08)); }
        self.t(a)
    }
    /// What is in one of their hands leaves it; and behind with it.
    fn out_of_hand(&mut self, s: &mut Score, t: f32, w: usize, i: u8) -> f32 {
        let a = [L, R][w];
        let x = [-1.0f32, 1.0][w];
        self.until(a, t);
        let b = self.body();
        let at = self.in_hand(&b, w, i);
        self.takes(s, a, i, at, 0.62 * self.slow, [0.10 * x, 0.06, 0.0]);
        let t = self.t(a);
        if self.fights > 0.35 {
            // (it does not come at once. He pulls no harder than one has to)
            for _ in 0..s.dice.int(1, 2) { s.shake(&self.g[a].h, 0.35, 0.010, 16.0); self.waits(s, a, 0.35); }
            s.fist(0, w, self.t(a) - 0.30, 0.45, Some(0.3));
        }
        s.fist(0, w, self.t(a).max(t + 0.05), 0.30, Some(0.0));
        s.deed(self.t(a), Deed::Take(i));
        if self.arm_there(w) { s.fist(0, w, self.t(a) + 0.9, 0.4, None); if let Some(at) = s.pinned(0, [J::WristL, J::WristR][w]) { s.pin(0, [J::WristL, J::WristR][w], self.t(a) + 1.0, 0.9, at, 0.0, Ease::Soft); } }
        // up, and before the cap
        let see = Vec3::new(0.70 * x, 1.90, -0.80);
        let show = self.shown_at(a, see, Vec3::new(0.0, 1.9, -4.0));
        self.sees(s, self.t(a) + 0.2, Spot::Thing(i, Vec3::ZERO));
        self.brings(s, a, 0.9 * self.slow, show, Ease::Soft, [0.14 * x, 0.0, -0.10]);
        self.regards(s, a, i);
        self.behind(s, a, x)
    }
    /// A thing is looked at, as one looks at that sort of thing. The glove has it, and nothing is before it.
    fn regards(&mut self, s: &mut Score, a: usize, i: u8) {
        let q = self.thing(i);
        let long = (0.45 + 0.8 * q.dear as f32 / 255.0) * self.slow;
        let at = Spot::On(self.g[a].tool, Vec3::NEG_Y * 0.15);
        let away = (self.g[a].at - self.shoulder(a)).with_y(0.0).normalize_or(Vec3::NEG_Z);
        let side = Vec3::Y.cross(away);
        let about = |v: Vec3, deg: f32| Quat::from_axis_angle(v, deg.to_radians());
        let back = |p: &mut Self, s: &mut Score, was: (Vec3, Quat), secs: f32| { let (at, q) = (p.g[a].at, p.g[a].q); p.shifts(s, a, secs, was.0 - at, was.1 * q.inverse(), Ease::Soft); };
        let was = (self.g[a].at, self.g[a].q);
        let ride = self.g[a].has.map(|h| h.1.lies);
        // (what it has hops out of the glove, turns over once, and is caught again)
        let hop = |p: &Self, s: &mut Score, high: f32, turn: Quat| {
            let (Some(l), t) = (ride, p.g[a].h.t) else { return };
            let (_, r, o) = l.to_scale_rotation_translation();
            let up = (2.0 * high / 9.81f32).sqrt() * 2.0;
            s.lay(i, t, up, Spot::On(p.g[a].tool, o), r * turn, Ease::Line, [0.0, high, 0.0]);
            s.lay(i, t + up, 0.02, Spot::On(p.g[a].tool, o), r, Ease::Line, [0.0; 3]);
        };
        self.says(s, self.t(a) + 0.15, match q.sort { sort::PAPER => "paper", sort::MONEY => "money", sort::TRINKET => "trinket", sort::TOOL => "tool", sort::FOOD => "food", sort::BOTTLE => "bottle", sort::CLOTH => "cloth", sort::BOOK => "book", sort::WEAPON => "weapon", sort::PART => "limb", sort::SOMEBODY => "somebody", _ => "stuff" });
        match q.sort {
            sort::PAPER => {
                // held against the light, and turned over; he does not read it. He would never
                self.shifts(s, a, 0.40, Vec3::Y * 0.12, about(side, -38.0), Ease::Soft);
                self.waits(s, a, long);
                { let v = 60.0 * s.dice.sign(); self.shifts(s, a, 0.35, Vec3::ZERO, about(Vec3::Y, v), Ease::Snap); }
                self.waits(s, a, long * 0.6);
                back(self, s, was, 0.35);
            }
            sort::MONEY => {
                // counted by the sound of it
                for _ in 0..2 { hop(self, s, 0.10, Quat::IDENTITY); self.shape(s, a, self.t(a), 0.14, &SAUCER, Ease::Snap); self.waits(s, a, 0.30); s.sound(self.t(a), "arm.mill.coins", at, 0.45, s.dice.clone().range(0.9, 1.2)); if let Some(h) = self.g[a].has { self.shape(s, a, self.t(a), 0.14, &h.1.shut, Ease::Snap); } self.waits(s, a, 0.16); }
            }
            sort::TRINKET => for n in 0..s.dice.int(2, 3) {
                // it is let swing, and ticks or tinkles
                let v = if n % 2 == 0 { 26.0 } else { -26.0 };
                self.shifts(s, a, 0.22, Vec3::ZERO, about(away, v), Ease::Soft);
                s.sound(self.t(a), "arm.mill.tick", at, 0.35, 1.2);
                self.shifts(s, a, 0.22, Vec3::ZERO, about(away, -v), Ease::Soft);
            },
            sort::TOOL => {
                let v = s.dice.sign() * std::f32::consts::TAU * 0.999;
                hop(self, s, 0.26, Quat::from_rotation_z(v));
                self.shape(s, a, self.t(a), 0.12, &WIDE, Ease::Out);
                self.shifts(s, a, 0.24, Vec3::Y * -0.05, Quat::IDENTITY, Ease::Soft);
                self.shifts(s, a, 0.24, Vec3::Y * 0.05, Quat::IDENTITY, Ease::Soft);
                if let Some(h) = self.g[a].has { self.shape(s, a, self.t(a) - 0.08, 0.10, &h.1.shut, Ease::Snap); }
                s.sound(self.t(a), touch(&q), at, 0.5, 0.9);
                self.waits(s, a, long * 0.6);
            }
            sort::FOOD => {
                // it is smelt; there is nothing to smell it with
                let cap = self.part("cap");
                s.go(cap, Dof::RX, self.t(a) + 0.2, 0.3, -24.0, Ease::Soft);
                s.go(cap, Dof::RX, self.t(a) + 0.7 + long, 0.4, 0.0, Ease::Soft);
                self.shifts(s, a, 0.5, -away * 0.16 + Vec3::Y * 0.22, about(side, 14.0), Ease::Soft);
                self.waits(s, a, long);
                back(self, s, was, 0.45);
            }
            sort::BOTTLE => {
                self.shifts(s, a, 0.45, Vec3::Y * 0.10, about(away, 78.0), Ease::Soft);
                s.sound(self.t(a) - 0.1, "arm.mill.slosh", at, 0.35, 1.5);
                self.waits(s, a, long);
                back(self, s, was, 0.40);
            }
            sort::CLOTH => for _ in 0..2 {
                self.shifts(s, a, 0.12, Vec3::Y * 0.07, about(side, -30.0), Ease::Out);
                self.shifts(s, a, 0.10, Vec3::Y * -0.07, about(side, 30.0), Ease::In);
                s.sound(self.t(a), "arm.mill.whip", at, 0.25, 1.5);
                s.fx(self.t(a), 0.3, Fx::Dust, at, [0.0, -0.4, -0.6], 0.5);
                self.waits(s, a, 0.10);
            },
            sort::BOOK => {
                self.shifts(s, a, 0.30, Vec3::ZERO, about(Vec3::Y, 35.0), Ease::Soft);
                s.sound(self.t(a), "arm.mill.rustle", at, 0.4, 1.0);
                self.waits(s, a, long * 0.7);
                self.shifts(s, a, 0.42, Vec3::ZERO, about(Vec3::Y, -70.0), Ease::Soft);
                s.sound(self.t(a), "arm.mill.leaf", at, 0.4, 1.0);
                self.waits(s, a, long * 0.7);
                back(self, s, was, 0.30);
            }
            sort::WEAPON => {
                // at arm's length, and he looks the other way
                self.minds(s, self.t(a), Spot::At(Vec3::new(-1.8f32.copysign(away.x), 2.7, -0.5)));
                self.shifts(s, a, 0.55, away * 0.10 + Vec3::Y * 0.05, about(away, 12.0), Ease::Stalk);
                self.waits(s, a, long);
                back(self, s, was, 0.30);
            }
            sort::PART => {
                // whoever it was: how do you do
                for n in 0..3 { let v = if n % 2 == 0 { 0.055 } else { -0.055 }; self.shifts(s, a, 0.20, Vec3::Y * v, Quat::IDENTITY, Ease::Soft); }
                self.shifts(s, a, 0.20, Vec3::Y * -0.055, Quat::IDENTITY, Ease::Soft);
                self.waits(s, a, long * 0.6);
            }
            sort::SOMEBODY => {
                // it is turned round, slowly, so that they can see each other
                let v = 55.0 * s.dice.sign();
                self.shifts(s, a, 0.9 * self.slow, Vec3::ZERO, about(Vec3::Y, v), Ease::Soft);
                self.waits(s, a, long + 0.4);
                back(self, s, was, 0.7);
            }
            _ if q.mass > 8.0 => {
                // it is heavier than it looked
                self.shifts(s, a, 0.35, Vec3::Y * -0.13, Quat::IDENTITY, Ease::Out);
                s.sound(self.t(a) - 0.1, "arm.mill.groan", at, 0.5, 1.1);
                s.shake(&self.g[a].h, 0.5 + long, 0.010, 14.0);
                self.shifts(s, a, 0.5 + long, Vec3::Y * 0.10, Quat::IDENTITY, Ease::Oil);
            }
            _ => { let v = 40.0 * s.dice.sign(); self.shifts(s, a, 0.30, Vec3::ZERO, about(Vec3::Y, v), Ease::Soft); self.waits(s, a, long); back(self, s, was, 0.30); }
        }
    }
    /// Behind himself with what his own hand has, and down on the belt.
    fn behind(&mut self, s: &mut Score, a: usize, x: f32) -> f32 {
        let i = self.g[a].has.as_ref().expect("it has something").0;
        let t = self.t(a);
        self.leans(s, t, 1.0, 0.0, 0.06, -2.0, 0.0, -34.0 * x);
        self.minds(s, t, Spot::Thing(i, Vec3::ZERO));
        let (turn, high) = laid(&self.thing(i));
        let at = self.belt(s, 0.62 * x);
        let down = world(at + Vec3::Y * (high * 0.5), yaw(-58.0 * x) * turn);
        let mid = Vec3::new(1.20 * x, 1.66, 0.74);
        let show = self.shown_at(a, mid, mid + Vec3::new(4.0 * x, 0.0, 0.0));
        self.brings(s, a, 0.72 * self.slow, show, Ease::Line, [0.22 * x, 0.0, 0.0]);
        self.brings(s, a, 0.55 * self.slow, Affine3A::from_translation(Vec3::Y * 0.16) * down, Ease::Out, [0.10 * x, 0.05, 0.0]);
        self.brings(s, a, 0.20, down, Ease::Soft, [0.0; 3]);
        self.eyes.set((self.eyes.get().0, at));
        let t = self.puts_down(s, a, i, down);
        self.leans(s, t + 0.2, 1.0, 0.0, 0.0, 4.0, 0.0, 0.0);
        self.goes(s, a, 0.9, self.beside(a), Ease::Soft, [0.35 * x, 0.1, 0.0]);
        self.shape(s, a, t + 0.3, 0.4, &REST, Ease::Soft);
        t
    }
    /// It is on the belt, and is not his any more either.
    fn puts_down(&mut self, s: &mut Score, a: usize, i: u8, x: Affine3A) -> f32 {
        let at = Spot::At(x.translation.into());
        let q = self.thing(i);
        s.sound(self.t(a), lands(&q), at, if q.mass > 8.0 { 0.8 } else { 0.5 }, 1.0);
        if q.mass > 8.0 { s.cue(self.t(a), What::Jolt(0.10)); s.fx(self.t(a), 0.4, Fx::Dust, at, [0.0, 0.5, -0.5], 0.8); }
        let t = self.leaves(s, a, x);
        s.deed(t, Deed::Out(i, 1));
        s.size(i, t + 0.02, 0.04, 0.0, Ease::Line);
        t
    }
    /// The next free place on the belt, about there.
    fn belt(&mut self, s: &mut Score, x: f32) -> Vec3 {
        self.next += 1.0;
        let x = x + 0.24 * ((self.next * 0.618).fract() - 0.5) + s.dice.range(-0.03, 0.03);
        Vec3::new(x, BELT_Y, BELT_Z + s.dice.range(-0.05, 0.05))
    }

    // ------------------------------------------------------------- the bag

    /// Where the bag is that hangs with its middle there, turned so many degrees over.
    fn hung(&self, mid: Vec3, over: f32) -> Affine3A {
        world(mid, Quat::from_rotation_z(over.to_radians())) * Affine3A::from_translation(Vec3::Y * DEEP[self.kind][0])
    }
    /// The bag is taken off them and turned over, and everything in it falls out on the grating, one thing after another.
    fn the_bag(&mut self, s: &mut Score, t: f32) -> f32 {
        let (a, bag) = (R, self.part(BAG[self.kind]));
        let mut t = self.turns_it_over(s, t);
        // ---- what is in it. What they would miss most comes last
        let mut order = self.bag.clone();
        s.dice.shuffle(&mut order);
        order.sort_by_key(|i| self.thing(*i).dear / 90);
        let first = self.who(0);
        self.hovers(s, first, t - 0.5);
        for (n, i) in order.into_iter().enumerate() {
            t = self.ready(t).max(self.t(a));
            if n == 1 { s.say(t + 0.6, Voice::Watcher, "watches"); }
            t = self.falls(s, t, i);
            t = self.steps(s, t);
        }
        // ---- nothing more? He shakes it again; and then its lining comes out
        self.until(a, t - 0.4);
        self.last_of_it(s, a, bag);
        self.brings_in(s, t);
        self.t(a).max(t)
    }
    /// It is taken off them, hung up, weighed, opened, and turned over by its foot. Says when something may fall out of it.
    fn turns_it_over(&mut self, s: &mut Score, t: f32) -> f32 {
        let bag = self.part(BAG[self.kind]);
        let a = R;
        let [deep, high] = DEEP[self.kind];
        self.until(a, t);
        self.says(s, t, "bag");
        self.minds(s, t, Spot::On(bag, Vec3::ZERO));
        self.sees(s, t + 0.3, Spot::On(bag, Vec3::ZERO));
        self.leans(s, t, 0.9, 0.16, -0.18, 11.0, -4.0, 0.0);
        // ---- two fingers under the strap, or round the handle
        let b = self.body();
        let from = if self.kind == 0 { self.on(Vec3::new(0.190, 1.218, 0.004)) } else { b.pos(J::HandR) };
        let q = stands(Vec3::new(-0.20, -1.0, -0.10), Vec3::new(-0.4, 0.0, 1.0));
        let tip = Vec3::new(self.g[a].side * 0.02, -0.120, -0.055) * self.g[a].big;
        let hold = world(from - q * tip, q);
        let t0 = self.t(a);
        self.shape(s, a, t0 + 0.3, 0.4, &claw(0.07), Ease::Soft);
        self.goes(s, a, 0.85 * self.slow, Affine3A::from_translation(Vec3::new(0.05, 0.12, -0.02)) * hold, Ease::Soft, [0.12, 0.05, 0.0]);
        self.goes(s, a, 0.22, hold, Ease::Soft, [0.0; 3]);
        self.shape(s, a, self.t(a) - 0.04, 0.16, &HOOKED, Ease::Snap);
        self.waits(s, a, 0.18);
        s.sound(self.t(a), "arm.mill.strap", Spot::On(bag, Vec3::ZERO), 0.5, 1.0);
        if self.fights > 0.5 {
            // (somebody holds on to it: it goes to and fro between them)
            for _ in 0..2 { self.shifts(s, a, 0.20, Vec3::new(0.04, 0.05, -0.02), Quat::IDENTITY, Ease::Out); self.shifts(s, a, 0.26, Vec3::new(-0.04, -0.05, 0.02), Quat::IDENTITY, Ease::Soft); s.sound(self.t(a), "arm.mill.strain", Spot::On(bag, Vec3::ZERO), 0.4, 1.2); }
            self.answers(s, self.t(a) - 0.5, "bag");
        }
        let t = self.t(a);
        if self.kind > 0 { s.fist(0, 1, t - 0.1, 0.3, Some(0.0)); s.fist(0, 1, t + 1.0, 0.4, None); if let Some(at) = s.pinned(0, J::WristR) { s.pin(0, J::WristR, t + 0.8, 0.9, at, 0.0, Ease::Soft); } }
        // (it hangs from the hand from now on, and swings a little)
        let rel = q.inverse() * if self.kind == 0 { yaw(90.0) } else { yaw(90.0) };
        s.rides(self.rig, bag, t, 0.18, Spot::On(self.g[a].tool, tip), rel, Ease::Soft, [0.0; 3]);
        if let Some(i) = self.whole { s.size(i, t + 0.10, 0.02, 1.0, Ease::Line); s.deed(t + 0.15, Deed::Take(i)); }
        self.leans(s, t, 1.3 * self.slow, 0.34, -0.36, 13.0, -5.0, -12.0);
        // ---- over to the balance with it: past them, high enough
        let hook = Vec3::from(HOOK);
        let qh = stands(Vec3::new(0.05, -1.0, -0.10), Vec3::new(0.2, 0.0, 1.0));
        self.goes(s, a, 0.55 * self.slow, world(Vec3::new(0.78, 2.02, -0.72) - qh * tip, qh), Ease::In, [0.10, 0.10, 0.0]);
        for (d, v, u) in [(0.0f32, 13.0f32, 0.3f32), (0.4, -10.0, 0.4), (0.9, 6.0, 0.4), (1.4, -3.0, 0.4), (1.9, 0.0, 0.5)] { s.go(bag, Dof::RZ, t + d, u, v, Ease::Soft); }
        self.goes(s, a, 0.70 * self.slow, world(hook + Vec3::new(0.0, 0.10, -0.04) - qh * tip, qh), Ease::Out, [0.0, 0.08, 0.0]);
        self.goes(s, a, 0.22, world(hook - qh * tip, qh), Ease::Soft, [0.0; 3]);
        let t = self.t(a);
        s.rides(self.rig, bag, t, 0.14, Spot::On(self.part("hook"), Vec3::new(0.0, -0.155, 0.0)), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        self.weighed(s, t);
        self.shape(s, a, t, 0.20, &WIDE, Ease::Out);
        self.waits(s, a, 0.15);
        self.goes(s, a, 0.40, world(hook + Vec3::new(0.24, 0.10, 0.10) - qh * tip, qh), Ease::Soft, [0.0; 3]);
        // ---- it is opened with one finger
        let mouth = Vec3::new(0.0, high * 0.5 - deep + 0.02, -0.09);
        let qo = stands(Vec3::new(-0.55, -0.50, -0.45), Vec3::new(-0.4, 0.2, 0.9));
        let point = Vec3::new(self.g[a].side * 0.030, -0.200, -0.004) * self.g[a].big;
        let touch_it = world(hook + mouth + Vec3::new(0.10, 0.0, 0.03) - qo * point, qo);
        self.shape(s, a, self.t(a), 0.25, &POINTS, Ease::Soft);
        self.goes(s, a, 0.42 * self.slow, touch_it, Ease::Soft, [0.0; 3]);
        s.sound(self.t(a), ["arm.mill.button", "arm.mill.clip", "arm.mill.latch"][self.kind], Spot::On(bag, mouth), 0.5, 1.1);
        let m = self.part(MOUTH[self.kind]);
        s.go(m, Dof::RX, self.t(a), 0.22, [-118.0f32, -20.0, -16.0][self.kind], Ease::Snap);
        self.waits(s, a, 0.12);
        // ---- and turned over: by the foot of it, once round
        let grips = Vec3::new(0.0, -0.128, -0.052) * self.g[a].big;
        let foot = -(deep + high * 0.5);
        // (how the bag lies in the glove that has it by its foot: what was down in it is at the fingers)
        let lies = Affine3A::from_rotation_translation(Quat::from_rotation_z(PI), grips + Vec3::NEG_Y * (-foot));
        let by_foot: Shape = [[34.0, 40.0], [34.0, 42.0], [36.0, 40.0], [38.0, 38.0], [20.0, 20.0]];
        let mid0 = hook - Vec3::Y * deep;
        let x0 = self.hung(mid0, 0.0);
        self.shape(s, a, self.t(a) + 0.15, 0.3, &claw(0.15), Ease::Soft);
        self.goes(s, a, 0.50 * self.slow, Affine3A::from_translation(Vec3::new(0.06, -0.10, 0.0)) * (x0 * lies.inverse()), Ease::Soft, [0.22, 0.0, 0.05]);
        self.goes(s, a, 0.18, x0 * lies.inverse(), Ease::Soft, [0.0; 3]);
        self.shape(s, a, self.t(a) - 0.05, 0.15, &by_foot, Ease::Snap);
        self.waits(s, a, 0.10);
        let t = self.t(a);
        let (_, r, o) = lies.to_scale_rotation_translation();
        s.rides(self.rig, bag, t, 0.08, Spot::On(self.g[a].tool, o), r, Ease::Soft, [0.0; 3]);
        self.light(s, t);
        let hang = Vec3::new(hook.x, 2.36 - high * 0.5, hook.z);
        self.goes(s, a, 0.34 * self.slow, self.hung(Vec3::new(hook.x + 0.16, mid0.y.max(1.80) + 0.02, hook.z), 92.0) * lies.inverse(), Ease::In, [0.05, 0.0, 0.0]);
        self.goes(s, a, 0.38 * self.slow, self.hung(hang, 180.0) * lies.inverse(), Ease::Out, [0.05, 0.05, 0.0]);
        s.go(m, Dof::RX, self.t(a) - 0.3, 0.30, [-176.0f32, -42.0, -40.0][self.kind], Ease::Hit);
        self.t(a)
    }
    /// The needle goes up with what hangs on it, and thinks about it.
    fn weighed(&self, s: &mut Score, t: f32) {
        let m: f32 = self.bag.iter().map(|i| self.thing(*i).mass).sum::<f32>() + 1.2;
        let v = -135.0 + 270.0 * (m / 30.0).clamp(0.03, 1.0);
        let (b, w) = (self.part("balance"), self.part("weight"));
        s.go(b, Dof::Y, t, 0.10, -0.035, Ease::Out);
        s.go(b, Dof::Y, t + 0.10, 0.3, -0.022, Ease::Soft);
        s.go(b, Dof::RZ, t, 0.2, 5.0, Ease::Soft); s.go(b, Dof::RZ, t + 0.2, 0.4, -3.0, Ease::Soft); s.go(b, Dof::RZ, t + 0.6, 0.5, 0.0, Ease::Soft);
        for (d, u, q) in [(0.0f32, 0.22f32, v + 34.0), (0.22, 0.24, v - 16.0), (0.46, 0.24, v + 6.0), (0.70, 0.3, v)] { s.go(w, Dof::RZ, t + d, u, q, Ease::Soft); }
        s.sound(t, "arm.mill.hook_home", Spot::On(b, Vec3::ZERO), 0.55, 1.1);
        s.sound(t + 0.1, "arm.mill.poise", Spot::On(b, Vec3::ZERO), 0.4, 1.0);
    }
    fn light(&self, s: &mut Score, t: f32) {
        let (b, w) = (self.part("balance"), self.part("weight"));
        s.go(b, Dof::Y, t, 0.25, 0.0, Ease::Snap);
        s.go(w, Dof::RZ, t, 0.35, -135.0, Ease::Snap);
    }
    /// The one at the grating holds its open glove over it.
    fn hovers(&mut self, s: &mut Score, a: usize, t: f32) {
        self.until(a, t);
        let q = stands(Vec3::new(0.80, -0.35, -0.42), Vec3::new(0.15, -1.0, -0.1));
        let t = self.t(a);
        self.shape(s, a, t + 0.1, 0.4, &WIDE, Ease::Soft);
        self.goes(s, a, 0.55, world(Vec3::new(1.00, 1.30, -1.36), q), Ease::Soft, [0.12, 0.05, -0.05]);
    }
    /// The bag is shaken, and this falls out of it: into the glove, or past it on to the grating, where it is picked up. Says when somebody has it.
    fn falls(&mut self, s: &mut Score, t: f32, i: u8) -> f32 {
        let (a, bag) = (self.who(0), self.part(BAG[self.kind]));
        let [deep, high] = DEEP[self.kind];
        let q = self.thing(i);
        let big = Vec3::from(q.size).max_element();
        // ---- down with it, and up again: that is when it lets go
        self.until(R, t);
        let shakes = 1 + s.dice.below(2) + (big > 0.4) as usize;
        for n in 0..shakes {
            self.shifts(s, R, 0.13, Vec3::Y * -0.065, Quat::IDENTITY, Ease::Hit);
            s.sound(self.t(R), "arm.mill.strap", Spot::On(bag, Vec3::Y * -deep), 0.35, 0.9);
            self.shifts(s, R, 0.15, Vec3::Y * 0.065, Quat::IDENTITY, Ease::Out);
            if n + 1 < shakes { self.waits(s, R, 0.05); }
        }
        let t0 = self.t(R) - 0.16;
        let from = Vec3::new(TRAY[0], 2.36 - high - 0.02, TRAY[2]);
        let (turn, tall) = laid(&q);
        let deg = 110.0 + s.dice.range(-34.0, 34.0);
        let side = Vec3::new(s.dice.range(-0.12, 0.16), 0.0, s.dice.range(-0.08, 0.08));
        let rest = Vec3::new(TRAY[0] + side.x, TRAY[1] + 0.008 + tall * 0.5, TRAY[2] + side.z);
        let lie = self.lies_there(i, rest, turn, deg);
        let spin = Quat::from_rotation_x(s.dice.range(-2.4, 2.4)) * Quat::from_rotation_z(s.dice.range(-1.8, 1.8));
        s.lay(i, t0 - 0.24, 0.22, Spot::At(from), spin * lie, Ease::Line, [0.0; 3]);
        s.size(i, t0 - 0.01, if big > 0.3 { 0.22 } else { 0.08 }, 1.0, Ease::Line);
        let catches = !(q.mass > 3.0 && q.sort != sort::SOMEBODY) && s.dice.chance(match q.sort { sort::SOMEBODY => 1.0, sort::BOTTLE | sort::TRINKET => 0.62, sort::PAPER => 0.5, _ => 0.40 } * if self.j.option == 1 { 0.4 } else { 1.0 });
        self.sees(s, t0, Spot::Thing(i, Vec3::ZERO));
        self.minds(s, t0, Spot::Thing(i, Vec3::ZERO));
        if catches {
            // ---- out of the air
            let y = 1.20 + s.dice.range(-0.06, 0.10);
            let at = world(Vec3::new(TRAY[0] + side.x * 0.5, y, TRAY[2] + side.z), yaw(78.0 + s.dice.range(-20.0, 20.0)) * upright(&q));
            let (g, to) = self.holds(a, i, at);
            let down = (2.0 * (from.y - y).max(0.05) / 9.81).sqrt() * if q.sort == sort::PAPER { 1.8 } else { 1.0 };
            let (_, r, _) = at.to_scale_rotation_translation();
            s.lay(i, t0, down, Spot::At(at.translation.into()), r, Ease::Drop, [0.0; 3]);
            self.until(a, t0 - 0.12);
            self.shape(s, a, self.t(a), 0.2, &g.open, Ease::Out);
            let secs = (t0 + down - self.t(a)).max(0.12);
            self.goes(s, a, secs, to, Ease::Snap, [0.0; 3]);
            self.shape(s, a, self.t(a) - 0.04, 0.10, &g.shut, Ease::Hit);
            self.has(s, a, i, g, 0.05);
            s.sound(self.t(a) + 0.02, touch(&q), Spot::On(self.g[a].tool, Vec3::ZERO), 0.55, 1.1);
            // (it gives, a hand's breadth, and comes up again)
            self.shifts(s, a, 0.14, Vec3::Y * -0.09, Quat::IDENTITY, Ease::Out);
            s.deed(self.t(a), Deed::Take(i));
            self.shifts(s, a, 0.24, Vec3::Y * 0.11, Quat::IDENTITY, Ease::Soft);
            return self.t(a);
        }
        // ---- or it falls as it falls
        let mut end = s.drop(i, t0, Spot::At(rest), lie, from.y - rest.y);
        let hit = t0 + (2.0 * (from.y - rest.y) / 9.81).sqrt();
        let loud = (0.35 + q.mass * 0.05).min(1.0);
        s.sound(hit, lands(&q), Spot::At(rest), loud, s.dice.clone().range(0.9, 1.15));
        s.sound(hit + 0.02, "arm.mill.bars", Spot::At(rest), loud * 0.5, 1.2);
        let rack = self.part("rack");
        let v = (0.004 + q.mass * 0.0016).min(0.030);
        s.go(rack, Dof::Y, hit, 0.05, -v * 0.4, Ease::Out);
        s.go(rack, Dof::RZ, hit, 0.06, 26.0 * v * side.x.signum(), Ease::Out);
        for d in [Dof::Y, Dof::RZ] { s.go(rack, d, hit + 0.06, 0.25, 0.0, Ease::Snap); }
        if q.mass > 8.0 { s.cue(hit, What::Jolt(0.18)); s.fx(hit, 0.4, Fx::Dust, Spot::At(rest), [0.0, 0.7, 0.0], 0.6); }
        if matches!(q.sort, sort::MONEY | sort::TRINKET) || q.sort == sort::FOOD && q.size[0] < 0.12 {
            // (what is round rolls, until it finds the rim)
            let to = Vec3::new(TRAY[0] + if side.x < 0.0 { -0.20 } else { 0.32 }, rest.y, TRAY[2] + s.dice.range(-0.16, 0.16));
            let e = s.lay(i, end, 0.45, Spot::At(to), lie, Ease::Out, [0.0; 3]);
            s.sound(e, "arm.mill.tick", Spot::At(to), 0.4, 1.0);
            end = e;
            self.until(a, end - 0.35);
            let x = world(to, lie);
            self.takes(s, a, i, x, 0.40 * self.slow, [0.0, 0.06, 0.0]);
        } else {
            self.until(a, hit + 0.10);
            self.takes(s, a, i, world(rest, lie), (0.42 * self.slow).max(end - hit), [0.0, 0.05, 0.0]);
        }
        s.deed(self.t(a), Deed::Take(i));
        self.shifts(s, a, 0.30 * self.slow + if q.mass > 8.0 { 0.4 } else { 0.0 }, Vec3::Y * 0.34, Quat::IDENTITY, if q.mass > 8.0 { Ease::Oil } else { Ease::Soft });
        self.t(a)
    }
    /// The rail goes on by a sixth: whoever has something at the grating is at the side with it then, and shows it; whoever had something at the side is over the belt, and puts it down; whoever
    /// comes round next holds their glove out. Says when the next thing may fall.
    fn steps(&mut self, s: &mut Score, t: f32) -> f32 {
        let t = self.ready(t);
        let secs = 0.52 * self.slow + 0.18;
        let e = *s.dice.pick(&[Ease::Soft, Ease::Oil, Ease::Soft]);
        for a in 0..6 { self.until(a, t); }
        let end = self.turns(s, t, secs, 1.0, e);
        for a in 0..6 {
            let place = self.place(a);
            match (self.g[a].has.map(|h| h.0), place) {
                (Some(i), 1) => {
                    // ---- at the side, where they can see it
                    let at = Vec3::new(1.55, 1.74, -0.52);
                    let x = self.shown_at(a, at, Vec3::new(0.0, 1.5, -4.5)) * self.g[a].has.expect("it has").1.lies.inverse();
                    let (_, q, w) = x.to_scale_rotation_translation();
                    let l = yaw(STANDS[a] + self.ring).inverse() * (w - self.rail());
                    self.goes_with(s, a, secs * 0.96, l, q, secs, Ease::Soft);
                    self.sees(s, t + secs * 0.5, Spot::Thing(i, Vec3::ZERO));
                    if self.j.option == 0 || self.thing(i).dear > 150 {
                        if self.thing(i).dear > 150 { self.answers(s, self.t(a), "dear"); }
                        self.regards(s, a, i);
                    }
                }
                (Some(i), _) => {
                    // ---- over the belt, and down with it
                    let (turn, high) = laid(&self.thing(i));
                    let at = self.belt(s, 0.74);
                    let down = world(at + Vec3::Y * (high * 0.5), yaw(-52.0) * turn);
                    let g = self.g[a].has.expect("it has").1;
                    let over = Affine3A::from_translation(Vec3::new(0.0, 0.20, -0.06)) * down * g.lies.inverse();
                    let (_, q, w) = over.to_scale_rotation_translation();
                    let l = yaw(STANDS[a] + self.ring).inverse() * (w - self.rail());
                    self.goes_with(s, a, secs, l, q, secs, Ease::Soft);
                    self.brings(s, a, 0.20, down, Ease::Soft, [0.0; 3]);
                    self.puts_down(s, a, i, down);
                    self.shifts(s, a, 0.24, Vec3::new(0.0, 0.32, -0.10), Quat::IDENTITY, Ease::Out);
                }
                (None, 0) => self.hovers(s, a, t),
                (None, _) => self.hangs(s, a, 0.62),
            }
        }
        end
    }
    /// What is still on its way goes on to the belt.
    fn brings_in(&mut self, s: &mut Score, t: f32) -> f32 {
        let mut t = t;
        while (0..6).any(|a| self.g[a].has.is_some()) { t = self.steps(s, t); }
        t
    }
    /// The bag is shaken once more, and once more; its lining is turned out, and struck with the flat of the hand; and it goes to all the others.
    fn last_of_it(&mut self, s: &mut Score, a: usize, bag: Id) {
        let x = Spot::On(bag, Vec3::Y * -DEEP[self.kind][0]);
        for _ in 0..s.dice.int(2, 3) { self.shifts(s, a, 0.11, Vec3::Y * -0.07, Quat::IDENTITY, Ease::Hit); s.sound(self.t(a), "arm.mill.strap", x, 0.3, 1.1); self.shifts(s, a, 0.13, Vec3::Y * 0.07, Quat::IDENTITY, Ease::Out); }
        let t = self.t(a);
        let l = self.part(LINING[self.kind]);
        s.go(l, Dof::Size, t - 0.02, 0.02, 0.0, Ease::Line);
        s.set(l, Dof::Long, -0.9);
        s.go(l, Dof::Long, t, 0.30, 0.0, Ease::Snap);
        s.sound(t - 0.05, "arm.mill.lining", x, 0.6, 1.0);
        s.fx(t + 0.2, 0.3, Fx::Dust, Spot::On(bag, Vec3::Y * 0.1), [0.0, -0.8, 0.0], 0.3);
        self.waits(s, a, 0.35 + 0.25 * self.slow);
        self.says(s, self.t(a) - 0.2, "all");
        let t = self.t(a);
        s.go(l, Dof::Long, t, 0.25, -0.95, Ease::Soft);
        s.go(self.part(MOUTH[self.kind]), Dof::RX, t + 0.2, 0.3, 0.0, Ease::Soft);
        // ---- if it is one of the things it goes the way of all the others; if not, it is put behind the rest of the luggage
        self.minds(s, t, Spot::On(bag, Vec3::ZERO));
        self.leans(s, t, 1.1, 0.10, 0.05, 0.0, -3.0, -36.0);
        let lies = { let d = DEEP[self.kind]; let grips = Vec3::new(0.0, -0.128, -0.052) * self.g[a].big; Affine3A::from_rotation_translation(Quat::from_rotation_z(PI), grips + Vec3::NEG_Y * (d[0] + d[1] * 0.5)) };
        self.goes(s, a, 0.60 * self.slow, self.hung(Vec3::new(1.40, 1.95, -0.30), 150.0) * lies.inverse(), Ease::Line, [0.12, 0.0, 0.0]);
        if let Some(i) = self.whole {
            let at = self.belt(s, 0.80);
            let q = self.thing(i);
            let mid = at + Vec3::Y * (DEEP[self.kind][1] * 0.5);
            self.goes(s, a, 0.65 * self.slow, self.hung(mid + Vec3::Y * 0.12, 180.0) * lies.inverse(), Ease::Out, [0.12, 0.10, 0.0]);
            self.goes(s, a, 0.18, self.hung(mid, 180.0) * lies.inverse(), Ease::Soft, [0.0; 3]);
            let t = self.t(a);
            s.lay(i, t - 0.05, 0.02, Spot::At(at + Vec3::Y * q.size[1] * 0.5), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.deed(t, Deed::Out(i, 1));
            s.size(i, t + 0.02, 0.04, 0.0, Ease::Line);
            s.shown(bag, t + 0.02, 0.04, false);
            s.sound(t, "arm.mill.felt", Spot::At(at), 0.6, 0.7);
        } else {
            self.goes(s, a, 0.60 * self.slow, self.hung(Vec3::new(1.00, 1.45, 0.98), 180.0) * lies.inverse(), Ease::Out, [0.12, 0.05, 0.0]);
            self.goes(s, a, 0.26, self.hung(Vec3::new(1.00, 0.98, 1.10), 180.0) * lies.inverse(), Ease::In, [0.0; 3]);
            let t = self.t(a);
            s.shown(bag, t, 0.16, false);
            s.sound(t, "arm.mill.felt", Spot::at([1.0, 0.9, 1.0]), 0.6, 0.7);
        }
        let t = self.t(a);
        self.shape(s, a, t, 0.18, &WIDE, Ease::Out);
        self.waits(s, a, 0.10);
        self.goes(s, a, 0.75, self.beside(a), Ease::Soft, [0.30, 0.15, 0.0]);
        self.shape(s, a, t + 0.4, 0.4, &REST, Ease::Soft);
        self.leans(s, t + 0.1, 1.0, 0.0, 0.0, 4.0, 0.0, 0.0);
    }

    // ------------------------------------------------------------- finger by finger

    fn hold(&mut self, s: &mut Score) {
        let mut t = self.comes(s);
        for w in [1usize, 0] { if self.arm_there(w) && (self.hand[w].is_some() || w == 1) { t = self.fingers(s, t, w); } }
        let u = self.ready(t - 0.8);
        self.lets_down(s, u, 0.0);
        for a in 0..6 { self.until(a, u + 0.4); }
        if self.has_bag { t = self.the_bag(s, t); }
        self.dismisses(s, t);
    }
    /// The nearest of the six has them by the wrist, from below, as somebody does who counts a pulse. His own opens the hand, over their shoulder: from the smallest finger to the thumb.
    fn fingers(&mut self, s: &mut Score, t: f32, w: usize) -> f32 {
        let (a, o) = (self.who([5, 0][w]), [L, R][w]);
        let x = [-1.0f32, 1.0][w];
        let (jw, jh) = ([J::WristL, J::WristR][w], [J::HandL, J::HandR][w]);
        let what = self.hand[w];
        self.until(a, t);
        self.until(o, t);
        // ---- whoever has nothing in that hand has it shut all the same, and it is lifted up for them
        let sits = Plate::low(self.j) > 0.0;
        let lifted = Vec3::new(x * 0.45, if sits { 1.30 } else { 1.04 }, -0.27);
        self.lets_down(s, t, (self.on(lifted).y - 1.16).clamp(-0.42, 0.0) * 0.95);
        self.holds_out(s, t + 0.4, 0.9, w);
        s.fist(0, w, t, 0.3, Some(1.0));
        let b = self.body();
        let (wrist, hand) = (b.pos(jw), b.pos(jh));
        self.leans(s, t, 1.0, 0.06 * x, -0.26, 16.0, -3.0 * x, 0.0);
        self.minds(s, t, Spot::Limb(jh, Vec3::ZERO));
        self.sees(s, t + 0.4, Spot::Limb(jh, Vec3::ZERO));
        self.says(s, t + 0.2, "hold");
        // from outside and below: two fingers under the wrist, and the thumb over it
        let q = stands(Vec3::new(-0.93 * x, 0.06, 0.32), Vec3::new(-0.10 * x, 0.97, 0.05));
        let under = world(wrist - q * Vec3::new(0.0, -0.110, -0.052) * self.g[a].big - Vec3::Y * 0.012, q);
        self.shape(s, a, t + 0.3, 0.4, &claw(0.12), Ease::Soft);
        // (round its own shoulder, and never through under it)
        self.goes(s, a, 1.0 * self.slow, Affine3A::from_translation(Vec3::new(0.10 * x, -0.08, 0.0)) * under, Ease::Soft, [0.10 * x, 0.0, 0.24]);
        self.goes(s, a, 0.25, under, Ease::Soft, [0.0; 3]);
        self.shape(s, a, self.t(a) - 0.04, 0.20, &claw(0.055), Ease::Soft);
        self.waits(s, a, 0.2);
        s.sound(self.t(a), "arm.mill.glove", Spot::Limb(jw, Vec3::ZERO), 0.35, 1.0);
        // ---- his own comes from above, past their shoulder
        let qo = stands(Vec3::new(-0.12 * x, -0.95, -0.20), Vec3::new(-0.35 * x, -0.15, 1.0));
        let p = pinch(0.018);
        let tip = Vec3::new(self.g[o].side * 0.026, -0.122, -0.076) * self.g[o].big;
        let at = |n: usize, off: Vec3| { let f = hand + Vec3::new(x * (0.022 - 0.012 * n as f32), -0.030 + 0.016 * n as f32, -0.040) + off; world(f - qo * tip, qo) };
        self.shape(s, o, self.t(o) + 0.4, 0.5, &pinch(0.06), Ease::Soft);
        self.goes(s, o, 1.1 * self.slow, at(0, Vec3::new(0.05 * x, 0.12, -0.06)), Ease::Soft, [0.20 * x, 0.0, 0.0]);
        let t = self.t(a).max(self.t(o));
        self.until(a, t); self.until(o, t);
        let say = ["four", "three", "two", "one", "open"];
        let mut n = 0usize;
        // (once in a job, or twice: then even they know how it ends)
        let mut again = if self.fights > 0.62 { 2 } else if self.fights > 0.30 { 1 } else { 0 } - (self.next > 0.5) as i32;
        while n < 5 {
            // ---- to it, round it, and out with it
            self.shape(s, o, self.t(o), 0.14, &pinch(0.05), Ease::Soft);
            self.goes(s, o, 0.20 * self.slow + 0.08, at(n, Vec3::ZERO), Ease::Soft, [0.0; 3]);
            self.shape(s, o, self.t(o) - 0.03, 0.10, &p, Ease::Snap);
            self.waits(s, o, 0.10);
            let hard = (0.24 + 0.55 * self.fights * s.dice.range(0.6, 1.2)) * self.slow;
            s.shake(&self.g[o].h, hard, 0.004 + 0.007 * self.fights, 19.0);
            s.shake(&s.hand_at(self.g[a].h.arm, self.t(o)), hard, 0.003 + 0.004 * self.fights, 17.0);
            self.goes(s, o, hard, at(n, Vec3::new(0.045 * x, 0.026, -0.030)), Ease::Stalk, [0.0; 3]);
            let t = self.t(o);
            s.fist(0, w, t - hard * 0.8, hard * 0.8, Some(1.0 - 0.2 * (n + 1) as f32));
            s.sound(t - 0.26, "arm.mill.prise", Spot::Limb(jh, Vec3::ZERO), 0.55, 0.9 + 0.08 * n as f32);
            s.cue(t, What::Hurt(0.03 + 0.05 * self.fights));
            self.says(s, t + 0.04, say[n]);
            self.shape(s, o, t, 0.12, &pinch(0.045), Ease::Out);
            n += 1;
            if again > 0 && (2..5).contains(&n) && s.dice.chance(0.5 + 0.3 * self.fights) {
                // ---- and it is shut again. Then it is begun again, just as patiently
                again -= 1;
                let t = self.t(o) + 0.10;
                s.fist(0, w, t, 0.12, Some(1.0));
                s.sound(t + 0.10, "arm.mill.knuckle", Spot::Limb(jh, Vec3::ZERO), 0.5, 1.0);
                self.goes(s, o, 0.16, at(n, Vec3::new(0.10 * x, 0.12, -0.06)), Ease::Out, [0.0; 3]);
                self.answers(s, t + 0.2, "mine");
                self.waits(s, o, 0.5 * self.slow + 0.3);
                self.said.set(-9.0);
                self.says(s, self.t(o), "again");
                self.waits(s, o, 0.6 * self.slow);
                n = 0;
            }
        }
        // ---- it lies open, and nobody takes anything for a moment
        self.goes(s, o, 0.25, at(2, Vec3::new(0.08 * x, 0.14, -0.05)), Ease::Soft, [0.0; 3]);
        self.waits(s, o, 0.5 * self.slow + 0.2);
        s.fist(0, w, self.t(o), 0.1, Some(0.0));
        let end = if let Some(i) = what {
            let b = self.body();
            let at = self.in_hand(&b, w, i);
            self.takes(s, o, i, at, 0.40 * self.slow, [0.0, 0.05, 0.0]);
            s.deed(self.t(o), Deed::Take(i));
            self.says(s, self.t(o) + 0.1, "thanks");
            let see = Vec3::new(0.70 * x, 1.96, -0.72);
            let show = self.shown_at(o, see, Vec3::new(0.0, 1.9, -4.0));
            self.sees(s, self.t(o) + 0.2, Spot::Thing(i, Vec3::ZERO));
            self.brings(s, o, 0.8 * self.slow, show, Ease::Soft, [0.12 * x, 0.0, 0.0]);
            self.regards(s, o, i);
            self.behind(s, o, x)
        } else {
            // (there is nothing in it. He looks underneath as well)
            self.says(s, self.t(o), "empty");
            self.shifts(s, o, 0.4, Vec3::new(0.0, -0.10, -0.04), Quat::IDENTITY, Ease::Soft);
            self.waits(s, o, 0.5);
            let t = self.t(o);
            self.goes(s, o, 0.8, self.beside(o), Ease::Soft, [0.2 * x, 0.10, 0.0]);
            t
        };
        // ---- the fingers are shut for them again, round nothing, and the hand is patted
        self.until(a, end - 0.8 * self.slow);
        let t = self.t(a);
        s.fist(0, w, t, 0.5, Some(0.75));
        self.waits(s, a, 0.4);
        self.shape(s, a, self.t(a), 0.2, &claw(0.13), Ease::Out);
        self.goes(s, a, 0.3, Affine3A::from_translation(Vec3::new(0.12 * x, -0.09, 0.0)) * under, Ease::Soft, [0.0; 3]);
        s.pin(0, jw, self.t(a), 0.9, self.plate_at(lifted), 0.0, Ease::Soft);
        s.fist(0, w, self.t(a) + 0.5, 0.4, None);
        self.shifts(s, a, 0.45, Vec3::new(0.34 * x, -0.02, -0.02), Quat::IDENTITY, Ease::Soft);
        self.hangs(s, a, 0.7);
        end.max(t)
    }

    // ------------------------------------------------------------- all of it at once

    fn all(&mut self, s: &mut Score) {
        self.slow *= 0.62;
        let t = self.comes(s);
        if self.hand.iter().all(|h| h.is_none()) && !self.has_bag { self.nothing(s, t); return; }
        // ---- both hands, in the same moment, and over his shoulders with it
        let mut end = t;
        if self.hand.iter().any(|h| h.is_some()) {
            self.leans(s, t, 0.5, 0.0, -0.22, 15.0, 0.0, 0.0);
            self.says(s, t, "all_of_it");
        }
        for w in [1usize, 0] {
            let Some(i) = self.hand[w] else { continue };
            let (a, x) = ([L, R][w], [-1.0f32, 1.0][w]);
            self.until(a, t);
            self.holds_out(s, t, 0.40, w);
            let b = self.body();
            let at = self.in_hand(&b, w, i);
            self.sees(s, t + 0.2, Spot::Thing(i, Vec3::ZERO));
            self.takes(s, a, i, at, 0.62, [0.22 * x, 0.0, 0.0]);
            let u = self.t(a);
            s.fist(0, w, u - 0.14, 0.14, Some(0.0));
            s.deed(u, Deed::Take(i));
            s.cue(u, What::Dread(0.10));
            s.fist(0, w, u + 0.9, 0.4, None);
            if let Some(at) = s.pinned(0, [J::WristL, J::WristR][w]) { s.pin(0, [J::WristL, J::WristR][w], u + 0.5, 0.9, at, 0.0, Ease::Soft); }
            end = end.max(self.throws(s, a, x));
        }
        let mut t = end;
        if self.has_bag { t = self.in_a_heap(s, t); }
        self.dismisses(s, t);
    }
    /// What a hand of his own has goes over his shoulder, without his looking, and comes down on the belt.
    fn throws(&mut self, s: &mut Score, a: usize, x: f32) -> f32 {
        let i = self.g[a].has.expect("it has something").0;
        let q = self.thing(i);
        let (turn, high) = laid(&q);
        let at = self.belt(s, 0.70 * x);
        // (what is heavy, or somebody, or would break, he does not throw)
        if q.mass > 6.0 || matches!(q.sort, sort::SOMEBODY | sort::BOTTLE) { return self.behind(s, a, x); }
        let out = world(Vec3::new(0.98 * x, 1.50, -0.30) + self.lean, self.g[a].q);
        self.goes(s, a, 0.26, out, Ease::Soft, [0.08 * x, -0.05, 0.0]);
        let up = world(Vec3::new(0.92 * x, 2.36, 0.62), stands(Vec3::new(-0.20 * x, 0.55, 0.60), Vec3::new(-0.4 * x, 0.6, -0.4)));
        self.goes(s, a, 0.33, up, Ease::In, [0.16 * x, 0.0, 0.0]);
        let t = self.t(a);
        self.shape(s, a, t - 0.05, 0.10, &WIDE, Ease::Out);
        self.g[a].has = None;
        let end = Vec3::new(at.x, at.y + high * 0.5, at.z);
        let far = s.lay(i, t - 0.03, 0.56, Spot::At(end), yaw(-58.0 * x) * turn, Ease::Line, [0.0, 0.62, 0.0]);
        s.sound(t, "arm.mill.whip", Spot::At(up.translation.into()), 0.25, 1.4);
        s.sound(far, lands(&q), Spot::At(end), 0.7, 1.1);
        s.lay(i, far, 0.16, Spot::At(end - Vec3::X * 0.05), yaw(-58.0 * x) * turn, Ease::Line, [0.0, 0.05, 0.0]);
        let done = far + 0.17;
        s.deed(done, Deed::Out(i, 1));
        s.size(i, done + 0.02, 0.04, 0.0, Ease::Line);
        self.goes(s, a, 0.6, self.beside(a), Ease::Soft, [0.15 * x, 0.0, 0.0]);
        self.shape(s, a, t + 0.3, 0.4, &REST, Ease::Soft);
        done
    }
    /// The bag is turned over, and all of it comes at once. Then the rail runs, without stopping: whoever comes past the grating takes something with them, and lets go of it over the belt.
    fn in_a_heap(&mut self, s: &mut Score, t: f32) -> f32 {
        let t = self.turns_it_over(s, t);
        let (bag, a) = (self.part(BAG[self.kind]), R);
        let [_, high] = DEEP[self.kind];
        let from = Vec3::new(TRAY[0], 2.36 - high - 0.02, TRAY[2]);
        // ---- out with it: the largest first
        let mut order = self.bag.clone();
        order.sort_by(|a, b| self.thing(*b).mass.total_cmp(&self.thing(*a).mass));
        self.until(a, t);
        self.shifts(s, a, 0.13, Vec3::Y * -0.08, Quat::IDENTITY, Ease::Hit);
        self.shifts(s, a, 0.18, Vec3::Y * 0.08, Quat::IDENTITY, Ease::Out);
        let t0 = self.t(a) - 0.18;
        s.sound(t0, "arm.mill.strap", Spot::On(bag, Vec3::ZERO), 0.5, 0.8);
        let n = order.len();
        let mut lies = vec![];
        for (m, i) in order.iter().copied().enumerate() {
            let q = self.thing(i);
            let (turn, tall) = laid(&q);
            // (each finds a place of its own on it: two rows, from the middle outwards)
            let at = Vec3::new(TRAY[0] + [0.02f32, -0.16, 0.29, -0.05, 0.16, -0.20, 0.38, 0.08][m % 8] + s.dice.range(-0.02, 0.02), TRAY[1] + 0.008 + tall * 0.5, TRAY[2] + [0.05f32, -0.13, 0.13, 0.19, -0.17, 0.15, -0.09, -0.02][m % 8]);
            let deg = 110.0 + s.dice.range(-34.0, 34.0);
            let lie = self.lies_there(i, at, turn, deg);
            let spin = Quat::from_rotation_x(s.dice.range(-2.4, 2.4)) * Quat::from_rotation_z(s.dice.range(-1.8, 1.8));
            let u = t0 + 0.055 * m as f32;
            let out = from + Vec3::new(s.dice.range(-0.06, 0.06), 0.0, s.dice.range(-0.03, 0.03));
            s.lay(i, u - 0.32, 0.30, Spot::At(out), spin * lie, Ease::Line, [0.0; 3]);
            s.size(i, u - 0.01, if q.size[1] > 0.3 { 0.20 } else { 0.08 }, 1.0, Ease::Line);
            let end = s.drop(i, u, Spot::At(at), lie, from.y - at.y);
            let hit = u + (2.0 * (from.y - at.y) / 9.81).sqrt();
            s.sound(hit, lands(&q), Spot::At(at), (0.4 + q.mass * 0.05).min(1.0), 1.0);
            if q.mass > 8.0 { s.cue(hit, What::Jolt(0.16)); }
            lies.push((i, at, lie, end));
        }
        let rack = self.part("rack");
        s.go(rack, Dof::Y, t0 + 0.42, 0.06, -0.016, Ease::Out);
        s.go(rack, Dof::Y, t0 + 0.48, 0.30, 0.0, Ease::Snap);
        s.sound(t0 + 0.42, "arm.mill.bars", Spot::at(TRAY), 0.7, 1.0);
        s.fx(t0 + 0.42, 0.3, Fx::Dust, Spot::at(TRAY), [0.0, 0.8, 0.0], 0.35);
        self.minds(s, t0 + 0.3, Spot::at(TRAY));
        self.sees(s, t0 + 0.2, Spot::at(TRAY));
        // ---- and off it goes. A sixth of the round for each of them, and two more until the last has got there
        let one = 0.60 * self.slow + 0.34;
        let start = lies.iter().map(|l| l.3).fold(t0, f32::max).max(self.ready(t0)) - 0.10;
        let went = self.ring;
        let sixths = n as f32 + 2.0;
        for b in CAR { let b = self.part(b); s.go(b, Dof::RY, start, one * sixths, went - 60.0 * sixths, Ease::Line); }
        s.hum_to(start, one * sixths, "arm.on.mill.ringgear", Spot::at([RAIL[0], RAIL[1] + 0.75, RAIL[2]]), [0.5, 0.6], [1.0, 1.35]);
        let ring = |t: f32| went - 60.0 * ((t - start) / one).clamp(0.0, sixths);
        self.round = (start, one * sixths, [went, went - 60.0 * sixths], Ease::Line);
        let mut first = vec![];
        for (m, (i, at, lie, _)) in lies.iter().copied().enumerate() {
            let a = (0..6).find(|a| (((-(STANDS[*a] + went) - 30.0) / 60.0).round() as i32 + m as i32).rem_euclid(6) == 0).expect("there is always one next");
            let come = start + one * m as f32;
            first.push((a, m));
            // ---- it reaches out before it gets there
            self.ring = ring(come + 0.10);
            self.until(a, come - 0.50);
            let (g, to) = self.holds(a, i, world(at, lie));
            let back = to.transform_vector3(Vec3::Y) * 0.09 + Vec3::Y * 0.10;
            let u = self.t(a);
            self.shape(s, a, u, 0.25, &g.open, Ease::Soft);
            self.goes(s, a, (come - 0.02 - u).max(0.18), Affine3A::from_translation(back) * to, Ease::Soft, [0.0; 3]);
            self.goes(s, a, 0.11, to, Ease::Soft, [0.0; 3]);
            self.shape(s, a, self.t(a) - 0.05, 0.10, &g.shut, Ease::Snap);
            self.waits(s, a, 0.04);
            self.has(s, a, i, g, 0.05);
            s.deed(self.t(a) + 0.03, Deed::Take(i));
            s.sound(self.t(a), touch(&self.thing(i)), Spot::At(at), 0.5, 1.1);
            // ---- and is carried off with it, the hand behind the shoulder
            let u = self.t(a) + 0.03;
            self.g[a].h.t = u;
            let q0 = self.g[a].q;
            let away = come + one * 1.96;
            let phi = |t: f32| yaw(STANDS[a] + ring(t));
            // (it hangs from the hand: whichever way its shoulder has turned)
            let up = u + 0.34;
            let local = Vec3::new(0.0, -1.10, -1.72);
            let hang = phi(come + 0.10).inverse() * q0;
            let car = self.part(CAR[a]);
            let l3 = self.rig.arms[self.g[a].h.arm].l3;
            let rail = self.rail();
            let g_ = &mut self.g[a];
            let (d, r0) = aim(phi(up) * hang);
            let r0 = r0 + 360.0 * ((g_.roll - r0) / 360.0).round();
            s.point(&g_.h, Way::With(car, phi(up).inverse() * d), 0.34);
            s.roll(&g_.h, r0, 0.34, Ease::Soft);
            s.to(&mut g_.h, Spot::On(car, local + hang * (Vec3::NEG_Y * l3)), 0.34, Ease::Soft);
            let r1 = aim(phi(away) * hang).1;
            let turned = ring(up) - ring(away);
            let r1 = r1 + 360.0 * ((r0 + turned - r1) / 360.0).round();
            s.roll(&g_.h, r1, away - up, Ease::Line);
            g_.h.t = away;
            (g_.q, g_.roll, g_.at, g_.rides, g_.ring) = (phi(away) * hang, r1, rail + phi(away) * local, true, ring(away));
            // ---- over the belt it opens, and does not look after it
            let q = self.thing(i);
            let (turn, high) = laid(&q);
            let on = self.belt(s, 0.36);
            let end = on + Vec3::Y * high * 0.5;
            self.g[a].has = None;
            self.shape(s, a, away - 0.04, 0.10, &WIDE, Ease::Out);
            let far = s.lay(i, away - 0.02, 0.32, Spot::At(end), yaw(-70.0) * turn, Ease::In, [0.0, 0.10, 0.0]);
            s.sound(far, lands(&q), Spot::At(end), (0.45 + q.mass * 0.04).min(1.0), 1.0);
            if q.mass > 8.0 { s.cue(far, What::Jolt(0.10)); }
            s.deed(far + 0.02, Deed::Out(i, 1));
            s.size(i, far + 0.04, 0.04, 0.0, Ease::Line);
            self.g[a].h.t = away + 0.02;
        }
        // ---- whoever has nothing to take keeps their hand down, and it turns with them
        let end = start + one * sixths;
        for a in 0..6 {
            let mine: Vec<usize> = first.iter().filter(|q| q.0 == a).map(|q| q.1).collect();
            let from = if mine.is_empty() { start } else { self.t(a) };
            self.until(a, from);
            // (as it was at the beginning, or at the last word: from there on with the rail)
            let rail = self.rail();
            let g = &mut self.g[a];
            let was = if mine.is_empty() { went } else { ring(from) };
            let q = yaw(ring(end) - was) * g.q;
            let r = aim(q).1;
            let r = r + 360.0 * ((g.roll + was - ring(end) - r) / 360.0).round();
            s.roll(&g.h, r, (end - from).max(0.05), Ease::Line);
            g.at = rail + yaw(ring(end) - was) * (g.at - rail);
            g.ring = ring(end);
            (g.q, g.roll, g.rides) = (q, r, true);
            g.h.t = end;
        }
        self.ring = went - 60.0 * sixths;
        s.sound(end, "arm.mill.carrier_stop", Spot::at([RAIL[0], RAIL[1], RAIL[2]]), 0.6, 0.9);
        for a in 0..6 { self.hangs(s, a, 0.6); }
        // ---- the bag after them
        self.until(R, t0 + 0.9);
        self.last_of_it(s, R, bag);
        end.max(self.t(R) - 0.6)
    }

    // ------------------------------------------------------------- they carry it themselves

    fn carry(&mut self, s: &mut Score) {
        let t = self.comes(s);
        if self.hand.iter().all(|h| h.is_none()) && !self.has_bag { self.nothing(s, t); return; }
        // ---- the stand is pushed up to them: a glove on its rim
        let rack = self.part("rack");
        let by = Vec3::new(-0.70, 0.0, 0.08);
        let a = self.who(0);
        self.until(a, t);
        let rim = Vec3::new(TRAY[0] + 0.52, 0.93, TRAY[2] + 0.02);
        let q = stands(Vec3::new(-0.80, -0.55, -0.05), Vec3::new(-0.55, -0.8, 0.0));
        self.shape(s, a, t, 0.4, &claw(0.05), Ease::Soft);
        self.goes(s, a, 0.75, world(rim - q * Vec3::new(0.0, -0.10, -0.03), q), Ease::Soft, [0.10, 0.10, 0.0]);
        self.says(s, t + 0.2, "carry");
        self.leans(s, t, 1.0, 0.10, -0.12, 9.0, -3.0, -12.0);
        self.minds(s, t, Spot::at(TRAY));
        let u = self.t(a);
        let push = 1.15 * self.slow;
        for (d, v) in [(Dof::X, by.x), (Dof::Z, by.z)] { s.go(rack, d, u, push, v, Ease::Oil); }
        s.hum(u, push, "arm.on.mill.rollers", Spot::On(rack, Vec3::Y * 0.1), 0.35, 1.1);
        // (its own shoulder comes along, a part of the way)
        self.goes(s, a, push, world(rim + by - q * Vec3::new(0.0, -0.10, -0.03), q), Ease::Oil, [0.0; 3]);
        let t = self.t(a);
        self.shape(s, a, t, 0.2, &WIDE, Ease::Out);
        self.goes(s, a, 0.5, world(rim + Vec3::new(0.10, 0.36, 0.0), q), Ease::Soft, [0.10, 0.0, 0.0]);
        self.hangs(s, a, 0.6);
        // ---- they are turned to it
        let deg = -24.0;
        let t = self.p.turns(s, t - 0.3, 0.7, deg);
        self.deg = deg;
        self.sees(s, t - 0.4, Spot::On(rack, Vec3::new(0.0, 0.85, 0.0)));
        let on_rack = |at: Vec3| Spot::On(rack, at - Vec3::new(TRAY[0], 0.0, TRAY[2]));
        // ---- an open hand shows them where
        self.until(R, t - 0.3);
        let point = stands(Vec3::new(-0.10, -0.55, -0.80), Vec3::new(-0.75, 0.55, -0.15));
        self.shape(s, R, self.t(R), 0.4, &FLAT, Ease::Soft);
        self.goes(s, R, 0.8, world(Vec3::new(0.78, 1.62, -0.98), point), Ease::Soft, [0.15, 0.0, 0.0]);
        let mut t = self.t(R);
        let mut lies = vec![];
        // ---- what they have in their hands: held out over it, and let go
        for w in [1usize, 0] {
            let Some(i) = self.hand[w] else { continue };
            let x = [-1.0f32, 1.0][w];
            let jw = [J::WristL, J::WristR][w];
            let q = self.thing(i);
            self.wrist[w] = Vec3::new(0.17 * x, 0.98, -0.43);
            s.pin(0, jw, t, 0.9 * self.slow, self.plate_at(self.wrist[w]), 1.0, Ease::Soft);
            let there = t + 0.9 * self.slow;
            self.sees(s, there, Spot::Limb([J::HandL, J::HandR][w], Vec3::ZERO));
            self.answers(s, there + 0.1, if q.dear > 140 { "dear" } else { "here" });
            let stay = (0.7 + 1.5 * self.fights) * self.slow;
            self.said.set(-9.0);
            self.says(s, there + stay * 0.45, "let_go");
            self.minds(s, there, Spot::Limb([J::HandL, J::HandR][w], Vec3::ZERO));
            // (his hand turns over, and opens: like this)
            self.until(R, there + stay * 0.4);
            self.shape(s, R, self.t(R), 0.2, &FIST, Ease::Soft);
            self.waits(s, R, 0.35);
            self.shape(s, R, self.t(R), 0.25, &WIDE, Ease::Soft);
            let go = there + stay;
            s.fist(0, w, go - 0.05, 0.30, Some(0.0));
            let b = self.body();
            let hand = b.pos([J::HandL, J::HandR][w]);
            let (turn, tall) = laid(&q);
            let deg = 110.0 + s.dice.range(-30.0, 30.0);
            let at = Vec3::new(TRAY[0] + if w == 1 { 0.22 } else { -0.10 }, TRAY[1] + 0.008 + tall * 0.5, TRAY[2] + s.dice.range(-0.05, 0.10));
            let lie = self.lies_there(i, at, turn, deg);
            let now = at + by;
            let end = s.drop(i, go + 0.06, on_rack(at), lie, (hand.y - now.y).max(0.10));
            let hit = go + 0.06 + (2.0 * (hand.y - now.y).max(0.10) / 9.81).sqrt();
            s.sound(hit, lands(&q), Spot::At(now), (0.45 + q.mass * 0.04).min(1.0), 1.0);
            s.sound(hit + 0.02, "arm.mill.bars", Spot::At(now), 0.35, 1.2);
            if q.mass > 8.0 { s.cue(hit, What::Jolt(0.14)); }
            lies.push((i, at, lie));
            s.pin(0, jw, go + 0.9, 0.9, self.plate_at(self.wrist[w]), 0.0, Ease::Soft);
            s.fist(0, w, go + 1.1, 0.4, None);
            t = end.max(go + 0.5);
            // ---- applause, of gloves; it is not loud
            self.claps(s, end);
        }
        if self.has_bag {
            // ---- and the bag, by its strap, at arm's length; until it stands on it
            let bag = self.part(BAG[self.kind]);
            let [deep, high] = DEEP[self.kind];
            self.says(s, t, "bag");
            self.minds(s, t, Spot::On(bag, Vec3::ZERO));
            self.wrist[1] = Vec3::new(0.20, 1.12, -0.40);
            let long = 1.15 * self.slow;
            if self.arm_there(1) {
                s.pin(0, J::WristR, t, long, self.plate_at(self.wrist[1]), 1.0, Ease::Soft);
                s.fist(0, 1, t, 0.3, Some(0.9));
            }
            let b = self.body();
            let hand = if self.arm_there(1) { b.pos(J::HandR) } else { self.on(Vec3::new(0.20, 1.06, -0.46)) };
            let stands_at = Vec3::new(TRAY[0] + 0.02, TRAY[1] + 0.008, TRAY[2] - 0.02);
            let low = stands_at + by + Vec3::Y * (deep + high * 0.5);
            let up = Vec3::new(hand.x, hand.y.max(low.y + 0.06), hand.z);
            s.rides(self.rig, bag, t + long * 0.15, long * 0.85, Spot::At(up), yaw(deg), Ease::Soft, [0.10, 0.12, -0.05]);
            for (d, v) in [(0.5f32, 9.0f32), (0.9, -7.0), (1.3, 4.0), (1.7, 0.0)] { s.go(bag, Dof::RZ, t + long * d, long * 0.4, v, Ease::Soft); }
            let there = t + long + (0.4 + 1.2 * self.fights) * self.slow;
            self.answers(s, t + long, "bag");
            self.said.set(-9.0);
            self.says(s, there - 0.2, "let_go");
            let set = s.rides(self.rig, bag, there, 0.55, Spot::At(low), yaw(-6.0), Ease::Soft, [0.0; 3]);
            s.sound(set, "arm.mill.set", Spot::At(low), 0.6, 0.9);
            if let Some(i) = self.whole { s.size(i, set + 0.02, 0.02, 1.0, Ease::Line); s.deed(set + 0.08, Deed::Take(i)); }
            if self.arm_there(1) { s.fist(0, 1, set, 0.35, Some(0.0)); s.pin(0, J::WristR, set + 0.7, 0.9, self.plate_at(self.wrist[1]), 0.0, Ease::Soft); s.fist(0, 1, set + 0.9, 0.4, None); }
            self.claps(s, set + 0.2);
            // ---- one finger opens it, and a push tips it over: what is in it slides out
            let m = self.part(MOUTH[self.kind]);
            self.leans(s, set - 0.7, 0.9, 0.29, -0.40, 15.0, -4.0, -6.0);
            self.until(R, set - 0.3);
            let mouth = low + Vec3::new(0.0, high * 0.5 - deep + 0.02, -0.09);
            let qo = stands(Vec3::new(-0.45, -0.75, -0.25), Vec3::new(-0.4, 0.2, 0.9));
            let point = Vec3::new(self.g[R].side * 0.030, -0.200, -0.004) * self.g[R].big;
            self.shape(s, R, self.t(R), 0.25, &POINTS, Ease::Soft);
            self.goes(s, R, 0.55, world(mouth + Vec3::new(0.10, 0.01, 0.02) - qo * point, qo), Ease::Soft, [0.0, 0.06, 0.0]);
            s.sound(self.t(R), ["arm.mill.button", "arm.mill.clip", "arm.mill.latch"][self.kind], Spot::At(mouth), 0.5, 1.1);
            s.go(m, Dof::RX, self.t(R), 0.22, [-118.0f32, -26.0, -30.0][self.kind], Ease::Snap);
            self.waits(s, R, 0.15);
            self.shifts(s, R, 0.28, Vec3::new(0.10, 0.06, 0.0), Quat::IDENTITY, Ease::Soft);
            let t1 = self.t(R);
            self.shifts(s, R, 0.24, Vec3::new(-0.16, 0.02, 0.0), Quat::IDENTITY, Ease::Soft);
            // (it lies on its side from then on, its mouth to their left)
            let side = stands_at + by + Vec3::new(0.30, 0.09, 0.0);
            let over = s.rides(self.rig, bag, t1 + 0.14, 0.36, Spot::At(side + Vec3::new(-deep, 0.0, 0.0)), yaw(-6.0) * Quat::from_rotation_z(88.0f32.to_radians()), Ease::In, [0.0, 0.05, 0.0]);
            s.sound(over, "arm.mill.felt", Spot::At(side), 0.7, 0.7);
            let mut spots = [(-0.06f32, 0.10f32), (-0.20, -0.08), (0.06, -0.20), (-0.22, 0.16), (-0.10, -0.24), (0.02, 0.24), (0.20, 0.20), (0.26, -0.22)];
            s.dice.shuffle(&mut spots);
            let mut u = over - 0.05;
            for (m, i) in self.bag.clone().into_iter().enumerate() {
                let q = self.thing(i);
                let (turn, tall) = laid(&q);
                let at = Vec3::new(TRAY[0] + spots[m % 8].0, TRAY[1] + 0.008 + tall * 0.5, TRAY[2] + spots[m % 8].1);
                let deg = 110.0 + s.dice.range(-34.0, 34.0);
                let lie = self.lies_there(i, at, turn, deg);
                let out = side + Vec3::new(-(deep - high * 0.5) + 0.44, 0.02, 0.0) - Vec3::new(TRAY[0], 0.0, TRAY[2]);
                let anyhow = yaw(s.dice.range(0.0, 360.0)) * turn;
                s.lay(i, u - 0.32, 0.30, Spot::On(rack, out - by), anyhow, Ease::Line, [0.0; 3]);
                s.size(i, u, 0.16, 1.0, Ease::Line);
                let e = s.lay(i, u, 0.40, on_rack(at), lie, Ease::Out, [0.0, 0.04, 0.0]);
                s.sound(e - 0.15, lands(&q), Spot::At(at + by), (0.35 + q.mass * 0.04).min(0.9), 1.1);
                lies.push((i, at, lie));
                u += 0.16 + 0.10 * self.slow;
            }
            t = u + 0.4;
            self.sees(s, over, Spot::On(rack, Vec3::new(0.0, 0.85, 0.0)));
            // ---- the bag is had by its strap, and goes behind the others
            self.until(R, over + 0.35);
            let tip = Vec3::new(self.g[R].side * 0.02, -0.120, -0.055) * self.g[R].big;
            let qh = stands(Vec3::new(-0.25, -0.95, 0.0), Vec3::new(0.0, 0.2, 1.0));
            let handle = side + Vec3::new(-deep, 0.02, 0.0);
            self.shape(s, R, self.t(R), 0.3, &claw(0.07), Ease::Soft);
            self.goes(s, R, 0.55, world(handle - qh * tip, qh), Ease::Soft, [0.0, 0.16, 0.0]);
            self.shape(s, R, self.t(R) - 0.04, 0.14, &HOOKED, Ease::Snap);
            self.waits(s, R, 0.14);
            s.rides(self.rig, bag, self.t(R), 0.40, Spot::On(self.g[R].tool, tip), qh.inverse() * yaw(-6.0), Ease::Soft, [0.0; 3]);
            s.go(m, Dof::RX, self.t(R) + 0.3, 0.3, 0.0, Ease::Soft);
            self.puts_away(s, R, bag, tip);
        }
        // ---- the stand goes back to its place with what is on it; and the rail takes it from there, one after another
        self.until(R, t - 0.6);
        let back = t.max(self.ready(t));
        for d in [Dof::X, Dof::Z] { s.go(rack, d, back, 1.0 * self.slow, 0.0, Ease::Oil); }
        s.hum(back, 1.0 * self.slow, "arm.on.mill.rollers", Spot::On(rack, Vec3::Y * 0.1), 0.35, 1.0);
        self.p.turns(s, back, 0.7, 0.0);
        self.deg = 0.0;
        self.leans(s, back, 0.9, 0.0, 0.0, 4.0, 0.0, 0.0);
        let mut t = back + 1.0 * self.slow;
        let first = self.who(0);
        self.hovers(s, first, t - 0.6);
        for (i, at, lie) in lies {
            let a = self.who(0);
            t = self.ready(t);
            self.until(a, t);
            // (it lies there now, wherever the stand has come to rest)
            s.lay(i, t - 0.02, 0.01, Spot::At(at), lie, Ease::Line, [0.0; 3]);
            self.minds(s, t, Spot::Thing(i, Vec3::ZERO));
            self.takes(s, a, i, world(at, lie), 0.42 * self.slow + 0.10, [0.0, 0.05, 0.0]);
            s.deed(self.t(a), Deed::Take(i));
            let heavy = self.thing(i).mass > 8.0;
            self.shifts(s, a, 0.26 * self.slow + if heavy { 0.4 } else { 0.0 }, Vec3::Y * 0.34, Quat::IDENTITY, if heavy { Ease::Oil } else { Ease::Soft });
            t = self.steps(s, self.t(a));
        }
        t = self.brings_in(s, t);
        self.dismisses(s, t.max(self.t(R) - 0.6));
    }
    /// The two of the six that stand before them clap: glove on glove, so that one hardly hears it. (Each has only the one hand.)
    fn claps(&mut self, s: &mut Score, t: f32) {
        let (a, b) = (self.who(5), self.who(4));
        let at = Vec3::new(-1.36, 1.46, -0.98);
        for (g, x, late) in [(a, 1.0f32, 0.0f32), (b, -1.0, 0.08)] {
            self.until(g, t - 0.35 + late);
            let q = stands(Vec3::new(-0.15 * x, 0.82, -0.45), Vec3::new(-x, 0.05, -0.05));
            let l = Vec3::new(0.075 * x, -0.09, 0.03);
            self.shape(s, g, self.t(g), 0.3, &FLAT, Ease::Soft);
            self.goes(s, g, 0.55, world(at + l * Vec3::new(2.2, 1.0, 1.0), q), Ease::Soft, [0.0, 0.05, 0.0]);
            for n in 0..3 {
                self.goes(s, g, 0.13, world(at + l * Vec3::new(0.52, 1.0, 1.0), q), Ease::In, [0.0; 3]);
                if x > 0.0 { s.sound(self.t(g), "arm.mill.glove", Spot::At(at), 0.55, 1.0 + 0.04 * n as f32); }
                self.goes(s, g, 0.17, world(at + l * Vec3::new(1.9, 1.0, 1.0), q), Ease::Out, [0.0; 3]);
            }
            self.hangs(s, g, 0.8);
        }
    }
    /// An empty bag that hangs from a glove goes where all of them go: behind the luggage; or on to the belt, if it is one of the things.
    fn puts_away(&mut self, s: &mut Score, a: usize, bag: Id, tip: Vec3) {
        let [deep, high] = DEEP[self.kind];
        let t = self.t(a);
        self.leans(s, t, 1.1, 0.06, 0.05, 0.0, -3.0, -36.0);
        let q = stands(Vec3::new(0.10, -1.0, 0.05), Vec3::new(-0.6, 0.0, 0.8));
        self.goes(s, a, 0.65 * self.slow, world(Vec3::new(1.42, 2.05, -0.25) - q * tip, q), Ease::Line, [0.12, 0.10, 0.0]);
        if let Some(i) = self.whole {
            let at = self.belt(s, 0.80);
            let tall = self.thing(i).size[1];
            let top = at + Vec3::Y * (deep + high * 0.5);
            self.goes(s, a, 0.65 * self.slow, world(top + Vec3::new(0.0, 0.10, -0.03) - q * tip, q), Ease::Out, [0.10, 0.05, 0.0]);
            self.goes(s, a, 0.18, world(top - q * tip, q), Ease::Soft, [0.0; 3]);
            let t = self.t(a);
            s.lay(i, t - 0.05, 0.02, Spot::At(at + Vec3::Y * tall * 0.5), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.deed(t, Deed::Out(i, 1));
            s.size(i, t + 0.02, 0.04, 0.0, Ease::Line);
            s.shown(bag, t + 0.02, 0.04, false);
            s.sound(t, "arm.mill.felt", Spot::At(at), 0.6, 0.7);
        } else {
            self.goes(s, a, 0.60 * self.slow, world(Vec3::new(1.00, 1.98, 0.95) - q * tip, q), Ease::Out, [0.12, 0.05, 0.0]);
            self.goes(s, a, 0.28, world(Vec3::new(1.00, 1.50, 1.08) - q * tip, q), Ease::In, [0.0; 3]);
            let t = self.t(a);
            s.shown(bag, t, 0.16, false);
            s.sound(t, "arm.mill.felt", Spot::at([1.0, 0.9, 1.0]), 0.6, 0.7);
        }
        let t = self.t(a);
        self.shape(s, a, t, 0.18, &WIDE, Ease::Out);
        self.waits(s, a, 0.10);
        self.goes(s, a, 0.75, self.beside(a), Ease::Soft, [0.30, 0.15, 0.0]);
        self.shape(s, a, t + 0.4, 0.4, &REST, Ease::Soft);
        self.leans(s, t + 0.1, 1.0, 0.0, 0.0, 4.0, 0.0, 0.0);
    }

    // ------------------------------------------------------------- it is given back

    /// All of it backwards: it lies on the belt when it begins. What was in the bag goes into the bag; what was in their hands is brushed, and put into them, and the hand is shut round it.
    fn back(&mut self, s: &mut Score) {
        let (hand, bag, whole, has_bag, kind) = (self.hand, std::mem::take(&mut self.bag), self.whole, self.has_bag, self.kind);
        // (they come with nothing)
        (self.hand, self.whole, self.has_bag) = ([None, None], None, false);
        let n = self.j.things.iter().rposition(|q| q.there()).map_or(0, |i| i + 1);
        let mut lies = vec![];
        for i in 0..n as u8 {
            let q = self.thing(i);
            let (turn, high) = laid(&q);
            // (those his own hands fetch lie in the middle, the others where the rail comes by)
            let own = hand.contains(&Some(i));
            let k = lies.iter().filter(|l: &&(u8, Affine3A, bool)| l.2 == own).count() as f32;
            let left = hand[0] == Some(i);
            let at = Vec3::new(if left { -0.62 } else if own { 0.62 } else { 0.98 - 0.30 * k }, BELT_Y + high * 0.5, BELT_Z);
            let x = world(at, yaw(if left { 58.0 } else { -56.0 }) * turn);
            let (_, r, o) = x.to_scale_rotation_translation();
            s.thing(Spot::At(o), r);
            if !q.there() { s.size(i, 0.0, 0.0, 0.0, Ease::Line); }
            lies.push((i, x, own));
        }
        let t = self.comes(s);
        if n == 0 { self.nothing(s, t); return; }
        self.says(s, t, "back");
        let mut end = t;
        // ---- what he hands them himself: from behind him, past the brush, into the hand
        for w in [1usize, 0] {
            let Some(i) = hand[w] else { continue };
            let x = lies.iter().find(|l| l.0 == i).expect("it lies there").1;
            let to = if self.arm_there(w) { w } else { 1 - w };
            end = self.hands_back(s, end, to, i, x);
        }
        let u = self.ready(end - 0.8);
        self.lets_down(s, u, 0.0);
        for a in 0..6 { self.until(a, u + 0.5); }
        if has_bag {
            (self.kind, self.has_bag, self.whole) = (kind, true, whole);
            let mine: Vec<(u8, Affine3A)> = bag.iter().map(|i| (*i, lies.iter().find(|l| l.0 == *i).expect("it lies there").1)).collect();
            end = self.packs(s, end, mine, whole.and_then(|i| lies.iter().find(|l| l.0 == i)).map(|l| l.1));
        }
        self.dismisses(s, end);
    }
    /// A thing comes from behind him, is brushed, and is put into their hand; and the hand is shut round it, one finger after another, from the thumb.
    fn hands_back(&mut self, s: &mut Score, t: f32, w: usize, i: u8, lies: Affine3A) -> f32 {
        let x = [-1.0f32, 1.0][w];
        let jw = [J::WristL, J::WristR][w];
        let from = lies.translation.x.signum();
        self.leans(s, t, 0.9, 0.0, 0.10, -2.0, 0.0, -34.0 * from);
        // (whichever of the two is on that side)
        let f = if from > 0.0 { R } else { L };
        self.until(f, t);
        self.takes(s, f, i, lies, 1.15 * self.slow, [0.45 * from, 0.10, 0.0]);
        let mid = Vec3::new(1.12 * from, 1.80, 0.62);
        let show = self.shown_at(f, mid, mid + Vec3::new(4.0 * from, 0.0, 0.0));
        self.brings(s, f, 0.60 * self.slow, show, Ease::Line, [0.10 * from, 0.12, 0.0]);
        let u = self.t(f);
        self.leans(s, u, 0.9, 0.06 * x, -0.16, 10.0, 0.0, 0.0);
        self.minds(s, u, Spot::Thing(i, Vec3::ZERO));
        let see = Vec3::new(0.60 * from, 1.88, -0.86);
        let show = self.shown_at(f, see, Vec3::new(0.0, 1.9, -4.0));
        self.sees(s, u + 0.4, Spot::Thing(i, Vec3::ZERO));
        self.brings(s, f, 0.70 * self.slow, show, Ease::Out, [0.12 * from, 0.05, -0.10]);
        // ---- the brush, in the other
        let g = if f == R { L } else { R };
        let y = -from;
        let brush = self.part("brush");
        let hold = Affine3A::from_rotation_translation(Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.0, -0.100, -0.045) * self.g[g].big);
        self.until(g, u - 0.3);
        let away = world(Vec3::new(0.62 * y, 2.16, 0.18), stands(Vec3::new(-0.3 * y, -0.6, -0.7), Vec3::new(-y, 0.0, 0.0)));
        self.shape(s, g, self.t(g), 0.3, &claw(0.05), Ease::Soft);
        self.goes(s, g, 0.55, away, Ease::Soft, [0.0; 3]);
        // (he has it from somewhere in his tunic: it is behind his hand when one looks)
        let v = self.t(g);
        s.shown(brush, v - 0.12, 0.10, true);
        let (_, r, p) = hold.to_scale_rotation_translation();
        s.rides(self.rig, brush, 0.0, 0.0, Spot::On(self.g[g].tool, p), r, Ease::Line, [0.0; 3]);
        let thing = Vec3::from(show.translation);
        let q = stands(Vec3::new(from * 0.80, -0.20, -0.30), Vec3::new(from * 0.25, -0.2, 1.0));
        let on = |d: Vec3| world(thing + Vec3::new(-0.05 * from, 0.0, -0.13) + d - q * Vec3::new(0.0, -0.100, -0.062), q);
        self.until(g, self.t(f) - 0.5);
        self.goes(s, g, 0.55, on(Vec3::new(0.0, 0.10, -0.06)), Ease::Soft, [0.0, 0.0, -0.10]);
        for n in 0..s.dice.int(2, 4) {
            let up = 0.05 + 0.02 * (n % 2) as f32;
            self.goes(s, g, 0.12, on(Vec3::new(0.0, up, 0.0)), Ease::Soft, [0.0; 3]);
            self.goes(s, g, 0.22, on(Vec3::new(0.0, -up, 0.0)), Ease::Soft, [0.0; 3]);
            s.sound(self.t(g) - 0.18, "arm.mill.brush", Spot::At(thing), 0.35, 1.1);
            s.fx(self.t(g) - 0.15, 0.25, Fx::Dust, Spot::At(thing), [0.0, -0.6, -0.4], 0.35);
            self.goes(s, g, 0.12, on(Vec3::new(0.0, 0.0, -0.07)), Ease::Out, [0.0; 3]);
        }
        let v = self.t(g);
        s.shown(brush, v + 0.45, 0.10, false);
        self.goes(s, g, 0.55, away, Ease::Soft, [0.0, 0.0, -0.10]);
        self.shape(s, g, v + 0.5, 0.3, &REST, Ease::Soft);
        // ---- and into their hand, which is held out for it, whether they like it or not
        self.until(f, v - 0.1);
        let sits = Plate::low(self.j) > 0.0;
        self.wrist[w] = Vec3::new(x * 0.45, if sits { 1.30 } else { 1.04 }, -0.27);
        let low = (self.on(self.wrist[w]).y - 1.16).clamp(-0.42, 0.0) * 0.95;
        let u = self.ready(self.t(f) - 0.9);
        self.lets_down(s, u, low);
        s.pin(0, jw, self.t(f) - 0.8, 0.8, self.plate_at(self.wrist[w]), 1.0, Ease::Soft);
        s.fist(0, w, self.t(f) - 0.6, 0.4, Some(0.0));
        let b = self.body();
        let hand = b.pos([J::HandL, J::HandR][w]);
        self.hand[w] = Some(i);
        let in_hand = self.in_hand(&b, w, i);
        // (it is brought there as it is held; and by whichever of his is on that side of them)
        self.brings(s, f, 0.80 * self.slow, Affine3A::from_translation(Vec3::Y * 0.12) * in_hand, Ease::Soft, [0.08 * from, 0.05, -0.08]);
        self.brings(s, f, 0.28, in_hand, Ease::Soft, [0.0; 3]);
        let u = self.t(f);
        self.sees(s, u - 0.6, Spot::Limb([J::HandL, J::HandR][w], Vec3::ZERO));
        // ---- five fingers: each is laid round it by itself
        let c = self.who([5, 0][w]);
        self.until(c, u - 1.1);
        let qc = stands(Vec3::new(-0.72 * x, -0.62, 0.30), Vec3::new(-0.40 * x, 0.25, 0.85));
        let tip = Vec3::new(self.g[c].side * 0.026, -0.122, -0.076) * self.g[c].big;
        let at = |n: usize, off: Vec3| world(hand + Vec3::new(x * (0.050 - 0.004 * n as f32), 0.034 - 0.016 * n as f32, -0.030) + off * Vec3::new(1.0, 1.0, 1.0) - qc * tip, qc);
        self.shape(s, c, self.t(c), 0.3, &pinch(0.03), Ease::Soft);
        self.goes(s, c, 0.80 * self.slow, at(0, Vec3::new(0.12 * x, 0.08, -0.04)), Ease::Soft, [0.10 * x, 0.0, 0.20]);
        self.until(c, u);
        for n in 0..5 {
            self.goes(s, c, 0.13 * self.slow + 0.05, at(n, Vec3::new(0.032 * x, 0.01, -0.010)), Ease::Soft, [0.0; 3]);
            self.goes(s, c, 0.12, at(n, Vec3::ZERO), Ease::Soft, [0.0; 3]);
            let v = self.t(c);
            s.fist(0, w, v - 0.10, 0.12, Some(0.18 * (n + 1) as f32));
            s.sound(v, "arm.mill.finger", Spot::Limb([J::HandL, J::HandR][w], Vec3::ZERO), 0.30, 1.15 - 0.06 * n as f32);
        }
        // from now on it is theirs, and goes where their hand goes
        let v = self.t(c);
        let joint = [J::HandL, J::HandR][w];
        let l = b.at(joint).inverse() * in_hand;
        let (_, r, p) = l.to_scale_rotation_translation();
        s.lay(i, v, 0.12, Spot::Limb(joint, p), r, Ease::Soft, [0.0; 3]);
        s.deed(v + 0.05, Deed::Fit(i));
        self.wrist[w] = Vec3::new(x * 0.34, 0.99, -0.33);
        s.pin(0, jw, v + 1.3, 0.9, self.plate_at(self.wrist[w]), 1.0, Ease::Soft);
        self.said.set(-9.0);
        self.says(s, v + 0.1, "yours");
        self.answers(s, v + 1.4, "back");
        let g_ = self.g[f].has.take().expect("it had it").1;
        self.until(f, v);
        self.shape(s, f, v, 0.20, &g_.open, Ease::Out);
        self.waits(s, f, 0.15);
        self.shifts(s, f, 0.35, Vec3::new(0.10 * from, 0.18, -0.02), Quat::IDENTITY, Ease::Out);
        self.goes(s, f, 0.8, self.beside(f), Ease::Soft, [0.15 * from, 0.10, 0.0]);
        self.shape(s, f, v + 0.6, 0.4, &REST, Ease::Soft);
        // two pats on it
        self.shape(s, c, v, 0.2, &FLAT, Ease::Soft);
        for _ in 0..2 { self.goes(s, c, 0.16, at(2, Vec3::new(0.05 * x, 0.12, 0.0)), Ease::Out, [0.0; 3]); self.goes(s, c, 0.12, at(2, Vec3::new(0.01 * x, 0.062, 0.0)), Ease::In, [0.0; 3]); s.sound(self.t(c), "arm.mill.glove", Spot::Limb(joint, Vec3::ZERO), 0.35, 1.2); }
        self.shifts(s, c, 0.45, Vec3::new(0.34 * x, 0.06, -0.02), Quat::IDENTITY, Ease::Soft);
        self.hangs(s, c, 0.7);
        self.t(c) - 0.8
    }
    /// The bag hangs on the hook, open; the rail runs the other way, and lets into it one thing after another; and it is shut, and hung over their shoulder.
    fn packs(&mut self, s: &mut Score, t: f32, what: Vec<(u8, Affine3A)>, whole: Option<Affine3A>) -> f32 {
        let bag = self.part(BAG[self.kind]);
        let [deep, high] = DEEP[self.kind];
        let hook = Vec3::from(HOOK);
        let m = self.part(MOUTH[self.kind]);
        let a = R;
        self.until(a, t);
        self.leans(s, t, 1.0, 0.0, 0.06, -2.0, 0.0, -36.0);
        // ---- from behind the luggage, or from the belt: he shakes it out, and hangs it up
        let q = stands(Vec3::new(0.10, -1.0, 0.05), Vec3::new(-0.6, 0.0, 0.8));
        let tip = Vec3::new(self.g[a].side * 0.02, -0.120, -0.055) * self.g[a].big;
        let from = whole.map_or(Vec3::new(1.00, 1.50, 1.08), |x| Vec3::from(x.translation).with_y(BELT_Y) + Vec3::Y * (deep + high * 0.5));
        s.set(m, Dof::RX, 0.0);
        s.rides(self.rig, bag, 0.0, 0.0, Spot::At(from), yaw(20.0), Ease::Line, [0.0; 3]);
        self.shape(s, a, self.t(a) + 0.3, 0.3, &claw(0.07), Ease::Soft);
        self.goes(s, a, 1.0 * self.slow, world(from + Vec3::Y * 0.10 - q * tip, q), Ease::Soft, [0.40, 0.10, 0.0]);
        self.goes(s, a, 0.18, world(from - q * tip, q), Ease::Soft, [0.0; 3]);
        self.shape(s, a, self.t(a) - 0.04, 0.15, &HOOKED, Ease::Snap);
        self.waits(s, a, 0.14);
        let t = self.t(a);
        s.shown(bag, t - 0.12, 0.12, true);
        if let Some(i) = self.whole { s.size(i, t, 0.05, 0.0, Ease::Line); }
        s.rides(self.rig, bag, t, 0.12, Spot::On(self.g[a].tool, tip), q.inverse() * yaw(20.0), Ease::Soft, [0.0; 3]);
        self.leans(s, t, 1.2, 0.34, -0.36, 12.0, -4.0, -10.0);
        let qh = stands(Vec3::new(0.05, -1.0, -0.10), Vec3::new(0.2, 0.0, 1.0));
        self.goes(s, a, 0.75 * self.slow, world(Vec3::new(1.46, 2.30, -0.28) - qh * tip, qh), Ease::Line, [0.12, 0.05, 0.0]);
        for (d, v) in [(0.3f32, 14.0f32), (0.7, -11.0), (1.1, 7.0), (1.5, 0.0)] { s.go(bag, Dof::RZ, t + d, 0.4, v, Ease::Soft); }
        self.goes(s, a, 0.60 * self.slow, world(hook + Vec3::new(0.0, 0.10, -0.04) - qh * tip, qh), Ease::Out, [0.0; 3]);
        self.goes(s, a, 0.20, world(hook - qh * tip, qh), Ease::Soft, [0.0; 3]);
        let t = self.t(a);
        s.rides(self.rig, bag, t, 0.14, Spot::On(self.part("hook"), Vec3::new(0.0, -0.155, 0.0)), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        s.sound(t, "arm.mill.hook_home", Spot::At(hook), 0.5, 1.1);
        s.go(m, Dof::RX, t + 0.2, 0.3, [-128.0f32, -30.0, -34.0][self.kind], Ease::Snap);
        self.shape(s, a, t, 0.2, &WIDE, Ease::Out);
        self.waits(s, a, 0.15);
        self.goes(s, a, 0.5, world(hook + Vec3::new(0.34, -0.20, 0.30) - qh * tip, qh), Ease::Soft, [0.0; 3]);
        // ---- the rail the other way: whoever is over the belt has it, and is at the hook two sixths later
        let mut t = t;
        let mut left = what.clone().into_iter();
        let n = what.len();
        let mut kg = 1.2;
        let mut round = 0;
        while round < n + 2 {
            t = self.ready(t);
            for a in 0..6 { self.until(a, t); }
            // ---- at the belt
            if let Some((i, x)) = left.next() {
                let a = self.who(2);
                let c = Vec3::from(x.translation).x;
                // (what lies further on slides up to where the hand is)
                let at = Vec3::from(x.translation).with_x(0.74);
                let (_, r, _) = x.to_scale_rotation_translation();
                if (c - 0.74).abs() > 0.03 { s.lay(i, t - 0.5, 0.45, Spot::At(at), r, Ease::Soft, [0.0; 3]); }
                self.takes(s, a, i, world(at, r), 0.50 * self.slow + 0.10, [0.0, 0.05, 0.0]);
                self.shifts(s, a, 0.24 * self.slow, Vec3::new(0.0, 0.30, -0.10), Quat::IDENTITY, Ease::Soft);
            }
            // ---- at the hook: in with it
            let a = self.who(0);
            if let Some((i, _)) = self.g[a].has {
                let q = self.thing(i);
                let mouth = hook + Vec3::new(0.0, high * 0.5 - deep, 0.0);
                let up = upright(&q);
                let tall = if up == Quat::IDENTITY { q.size[1] } else { q.size[2] };
                let over = self.shown_at(a, mouth + Vec3::new(0.0, 0.05 + tall * 0.5, -0.02), Vec3::new(1.4, 1.5, -4.0));
                self.brings(s, a, 0.45 * self.slow + 0.08, over, Ease::Soft, [0.0, 0.06, 0.0]);
                self.brings(s, a, 0.26, Affine3A::from_translation(Vec3::Y * -(0.04 + tall * 0.4)) * over, Ease::Soft, [0.0; 3]);
                let u = self.t(a);
                let g = self.g[a].has.take().expect("it has it").1;
                self.shape(s, a, u, 0.14, &g.open, Ease::Out);
                s.lay(i, u, 0.16, Spot::On(bag, Vec3::new(0.0, -deep, 0.0)), laid(&q).0, Ease::In, [0.0; 3]);
                s.size(i, u + 0.02, 0.14, 0.0, Ease::Line);
                s.sound(u + 0.10, lands(&q), Spot::At(mouth), 0.4, 0.9);
                kg += q.mass;
                let w = self.part("weight");
                s.go(w, Dof::RZ, u + 0.1, 0.3, -135.0 + 270.0 * (kg / 30.0f32).clamp(0.03, 1.0), Ease::Snap);
                s.go(self.part("balance"), Dof::Y, u + 0.1, 0.12, -0.010 - 0.0010 * kg, Ease::Out);
                self.shifts(s, a, 0.26, Vec3::new(0.06, 0.24, -0.04), Quat::IDENTITY, Ease::Out);
            }
            round += 1;
            if round >= n + 2 { break; }
            // ---- a sixth back
            t = self.ready(t);
            let secs = 0.52 * self.slow + 0.18;
            for a in 0..6 { self.until(a, t); }
            let end = self.turns(s, t, secs, -1.0, Ease::Soft);
            for a in 0..6 {
                if let Some((i, g)) = self.g[a].has {
                    let at = if self.place(a) == 1 { Vec3::new(1.55, 1.86, -0.40) } else { hook + Vec3::new(0.10, 0.06, -0.06) };
                    let x = self.shown_at(a, at, Vec3::new(0.0, 1.5, -4.5)) * g.lies.inverse();
                    let (_, q, w) = x.to_scale_rotation_translation();
                    let l = yaw(STANDS[a] + self.ring).inverse() * (w - self.rail());
                    self.goes_with(s, a, secs * 0.96, l, q, secs, Ease::Soft);
                    self.sees(s, t + secs * 0.5, Spot::Thing(i, Vec3::ZERO));
                    if self.place(a) == 1 { self.minds(s, t + secs * 0.5, Spot::Thing(i, Vec3::ZERO)); }
                } else { self.hangs(s, a, 0.62); }
            }
            t = end;
        }
        // ---- it is shut, and hung over their shoulder; and the strap laid straight
        let a = R;
        self.until(a, self.ready(t) - 0.4);
        let t = self.t(a);
        s.go(m, Dof::RX, t + 0.25, 0.3, 0.0, Ease::Hit);
        s.sound(t + 0.5, ["arm.mill.button", "arm.mill.clip", "arm.mill.latch"][self.kind], Spot::On(bag, Vec3::ZERO), 0.55, 1.0);
        self.shape(s, a, t, 0.3, &claw(0.07), Ease::Soft);
        self.goes(s, a, 0.55, world(hook - qh * tip, qh), Ease::Soft, [0.08, 0.08, 0.0]);
        self.shape(s, a, self.t(a) - 0.04, 0.15, &HOOKED, Ease::Snap);
        self.waits(s, a, 0.20);
        let t = self.t(a);
        s.rides(self.rig, bag, t, 0.12, Spot::On(self.g[a].tool, tip), qh.inverse(), Ease::Soft, [0.0; 3]);
        self.light(s, t);
        s.go(self.part("balance"), Dof::Y, t, 0.25, 0.0, Ease::Snap);
        self.leans(s, t + 0.2, 1.1, 0.16, -0.18, 11.0, -4.0, 0.0);
        self.sees(s, t, Spot::On(bag, Vec3::ZERO));
        let shoulder = self.on(Vec3::new(0.190, 1.218, 0.004));
        let to = if self.kind == 0 || !self.arm_there(1) || self.hand[1].is_some() { None } else { Some(()) };
        let qs = stands(Vec3::new(-0.20, -1.0, -0.10), Vec3::new(-0.4, 0.0, 1.0));
        self.goes(s, a, 0.65 * self.slow, world(Vec3::new(0.82, 2.10, -0.76) - qs * tip, qs), Ease::In, [0.0, 0.16, 0.0]);
        for (d, v) in [(0.2f32, -12.0f32), (0.6, 9.0), (1.0, -5.0), (1.4, 0.0)] { s.go(bag, Dof::RZ, t + d, 0.4, v, Ease::Soft); }
        let done = if to.is_some() {
            // (what is carried by its handle goes into their hand)
            self.wrist[1] = Vec3::new(0.32, 0.70, -0.04);
            s.pin(0, J::WristR, self.t(a), 0.6, self.plate_at(self.wrist[1]), 1.0, Ease::Soft);
            let b = self.body();
            let hand = b.at(J::HandR);
            let at = Vec3::from(hand.translation);
            self.goes(s, a, 0.75 * self.slow, world(at + Vec3::Y * 0.02 - qs * tip, qs), Ease::Out, [0.14, 0.0, 0.0]);
            let v = self.t(a);
            s.fist(0, 1, v - 0.1, 0.25, Some(0.86));
            let l = hand.inverse() * world(at, Quat::from_rotation_y(FRAC_PI_2));
            let (_, r, p) = l.to_scale_rotation_translation();
            s.rides(self.rig, bag, v + 0.05, 0.25, Spot::Limb(J::HandR, p), r, Ease::Soft, [0.0; 3]);
            v + 0.30
        } else {
            self.goes(s, a, 0.75 * self.slow, world(shoulder + Vec3::new(0.05, 0.10, 0.0) - qs * tip, qs), Ease::Out, [0.12, 0.05, 0.0]);
            self.goes(s, a, 0.24, world(shoulder - qs * tip, qs), Ease::Soft, [0.0; 3]);
            let v = self.t(a);
            let q = Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x((-13.0f32).to_radians());
            s.rides(self.rig, bag, v, 0.25, self.plate_at(Vec3::new(0.190, 1.218, 0.004)), q, Ease::Soft, [0.0; 3]);
            v + 0.25
        };
        s.sound(done, "arm.mill.strap", Spot::On(bag, Vec3::ZERO), 0.5, 1.0);
        for (n, (i, _)) in what.iter().enumerate() { s.deed(done + 0.02 * n as f32, Deed::Fit(*i)); }
        if let Some(i) = self.whole { s.deed(done, Deed::Fit(i)); }
        self.says(s, done, "yours");
        self.shape(s, a, done, 0.2, &FLAT, Ease::Out);
        for _ in 0..2 { self.shifts(s, a, 0.16, Vec3::new(0.02, 0.06, 0.0), Quat::IDENTITY, Ease::Out); self.shifts(s, a, 0.14, Vec3::new(-0.02, -0.055, 0.0), Quat::IDENTITY, Ease::In); }
        self.goes(s, a, 0.8, self.beside(a), Ease::Soft, [0.2, 0.0, 0.0]);
        self.shape(s, a, self.t(a) - 0.4, 0.4, &REST, Ease::Soft);
        self.leans(s, done + 0.4, 0.9, 0.0, 0.0, 4.0, 0.0, 0.0);
        self.answers(s, done + 1.2, "back");
        done + 0.9
    }

    // ------------------------------------------------------------- nothing, and the end

    /// They have nothing. He cannot believe it; and then he does.
    fn nothing(&mut self, s: &mut Score, t: f32) {
        self.leans(s, t, 0.9, 0.0, -0.22, 15.0, 0.0, 0.0);
        self.minds(s, t, Spot::Limb(J::HandR, Vec3::ZERO));
        // both gloves held out, open; then turned over: nothing there either
        for (a, x) in [(R, 1.0f32), (L, -1.0)] {
            self.until(a, t);
            let q = stands(Vec3::new(-0.35 * x, -0.15, -0.90), Vec3::new(0.0, 1.0, -0.15));
            self.shape(s, a, t + 0.3, 0.5, &SAUCER, Ease::Soft);
            self.goes(s, a, 0.95 * self.slow, world(Vec3::new(0.78 * x, 1.24, -0.70), q), Ease::Soft, [0.25 * x, 0.0, 0.0]);
            self.waits(s, a, 0.8 * self.slow);
        }
        let t = self.t(R);
        for (w, jw, x) in [(0usize, J::WristL, -1.0f32), (1, J::WristR, 1.0)] {
            if !self.arm_there(w) { continue; }
            s.pin(0, jw, t - 0.9, 0.8, self.plate_at(Vec3::new(0.45 * x, 1.00, -0.27)), 1.0, Ease::Soft);
            s.fist(0, w, t - 0.6, 0.4, Some(0.0));
            s.pin(0, jw, t + 1.5, 0.9, self.plate_at(Vec3::new(0.45 * x, 1.00, -0.27)), 0.0, Ease::Soft);
        }
        self.answers(s, t - 0.3, "nothing");
        self.minds(s, t + 0.4, Spot::Limb(J::HandL, Vec3::ZERO));
        for (a, x) in [(R, 1.0f32), (L, -1.0)] {
            let q = stands(Vec3::new(-0.30 * x, -0.25, -0.88), Vec3::new(0.0, -1.0, 0.1));
            self.goes(s, a, 0.45, world(Vec3::new(0.80 * x, 1.19, -0.68), q), Ease::Snap, [0.0; 3]);
            self.waits(s, a, 0.5 * self.slow);
        }
        let t = self.t(R);
        self.said.set(-9.0);
        self.says(s, t, "poor");
        for a in [R, L] { let x = if a == R { 1.0 } else { -1.0 }; self.goes(s, a, 0.8, self.beside(a), Ease::Soft, [0.2 * x, 0.1, 0.0]); }
        self.leans(s, t, 0.9, 0.0, 0.0, 3.0, 0.0, 0.0);
        self.dismisses(s, t + 0.5);
    }
    /// The rail runs home, they are wheeled on beside the last of it, and he lays one glove over the other.
    fn dismisses(&mut self, s: &mut Score, t: f32) {
        self.says(s, t, "next");
        self.minds(s, t, Spot::Limb(J::Head, Vec3::ZERO));
        self.sees(s, t + 0.4, Spot::on(self.p.plate, [-1.2, 1.5, -1.6]));
        // ---- home: the shorter way round
        let r = self.ready(t);
        let gone = (-self.ring / 60.0).round() as i32;
        let more = (6 - gone.rem_euclid(6)) % 6;
        let n = if more <= 3 { more } else { more - 6 };
        let round = if n != 0 { 0.55 + 0.42 * n.abs() as f32 } else { 0.0 };
        // (nobody walks out through arms that are still going round: whoever is let go comes to where these hang when the rail stands)
        let end = self.p.goes(s, self.rig, self.j, (t + 0.2).max(r + round - 1.5));
        for a in 0..6 { self.until(a, r); }
        if n != 0 { self.turns(s, r, round, n as f32, Ease::Soft); }
        for a in 0..6 {
            let (o, q) = rests(a);
            let phi = yaw(STANDS[a]);
            let t0 = self.t(a);
            self.goes_with(s, a, 0.9 + 0.3 * n.abs() as f32, o, phi * q, round.max(0.55), Ease::Soft);
            self.shape(s, a, t0 + 0.2, 0.5, &REST, Ease::Soft);
        }
        self.after_you(s, 4, (end - 2.9).max(self.t(self.who(4))), end - 0.5);
        let high = self.over_head();
        if high > 0.0 { let w = self.part("wheel"); s.go(w, Dof::Y, end - 3.0, 0.9, high, Ease::Oil); s.go(w, Dof::Y, end - 0.1, 0.9, 0.0, Ease::Oil); s.end(end + 0.9); }
        let last = self.ready(end);
        for a in [R, L] { let x = if a == R { 1.0 } else { -1.0 }; self.until(a, end - 1.9); self.folds(s, a, 1.0, [0.25 * x, 0.0, -0.10]); }
        self.leans(s, end - 1.8, 1.2, 0.0, 0.0, 0.0, 0.0, 0.0);
        s.heeds(self.part("peg"), end - 1.4, 1.0, None, 95.0, 16.0);
        s.heeds(self.part("horn"), end - 1.4, 1.0, None, 60.0, 20.0);
        s.end(last.max(self.t(R)).max(self.t(L)) + 0.4);
    }
}

// ------------------------------------------------------------------------------------------------ what he does when nobody is there

/// How long he is about it then.
pub const ACT: f32 = 25.0;
/// One of the things he does when nobody has come: he himself is about one, and those on the rail about another, a little later. They have all done it very often.
pub fn act(s: &mut Score, rig: &Rig, i: u64) {
    let j = Job { tall: 1.65, has: crate::body::WHOLE, awake: true, cruel: 0.7, seed: i, ..Default::default() };
    let mut v = Porter::begins(s, rig, &j);
    // (never the same twice running)
    let (his, theirs) = (i * 3 % 4, (i * 2 + s.dice.below(2) as u64) % 3);
    let later = s.dice.range(7.0, 9.5);
    match his {
        0 => v.nobody_comes(s, 0.4),
        1 => v.counts(s, 0.8),
        2 => v.knocks(s, 0.8),
        _ => v.rehearses(s, 0.8),
    }
    // (and if that was over soon he looks whether anybody comes at all)
    let t = v.t(R).max(v.t(L));
    if t < 14.2 { v.looks_out(s, t + 1.0); }
    let round = |v: &mut Porter, s: &mut Score, what: u64, t: f32| match what {
        // (the bell wants one of them)
        0 if his != 0 => v.runs_empty(s, t),
        1 => v.wipes(s, t),
        _ => v.pulls_them_straight(s, t),
    };
    round(&mut v, s, theirs, later);
    // (and there is always something else to be seen to)
    let t = (0..6).map(|a| v.t(a)).fold(0.0f32, f32::max);
    if t < ACT - 11.0 { let next = if his == 0 { 3 - theirs.max(1) } else { (theirs + 1) % 3 }; round(&mut v, s, next, t + 0.8); }
    for a in 0..6 { if v.t(a) > 0.0 { v.hangs(s, a, 0.9); } }
    for a in [R, L] { if v.t(a) > 0.0 { let x = if a == R { 1.0 } else { -1.0 }; v.folds(s, a, 1.1, [0.2 * x, 0.0, -0.1]); } }
    s.heeds(v.part("peg"), ACT - 2.6, 1.2, None, 95.0, 16.0);
    s.heeds(v.part("horn"), ACT - 2.6, 1.2, None, 60.0, 20.0);
}
impl Porter<'_> {
    /// The bell; he takes off his cap to where they come in. Nobody. The bell again, a little louder.
    fn nobody_comes(&mut self, s: &mut Score, t0: f32) {
        let door = Spot::at([2.3, 1.45, -0.55]);
        self.rings(s, t0 + 0.6);
        self.minds(s, t0 + 1.2, door);
        self.leans(s, t0 + 1.8, 1.0, 0.09, 0.06, 5.0, -4.0, -10.0);
        self.greets(s, t0 + 2.0);
        let t = self.t(R);
        self.leans(s, t, 1.0, 0.0, 0.0, 2.0, 0.0, -10.0);
        self.rings(s, t + 1.6);
        self.minds(s, t + 3.0, Spot::at(BELL));
        self.leans(s, t + 3.4, 1.4, 0.0, 0.0, 0.0, 0.0, 0.0);
        self.until(R, t + 4.2);
    }
    /// One glove counts the fingers of the other. There are five. It counts them again.
    fn counts(&mut self, s: &mut Score, t0: f32) {
        self.until(L, t0);
        self.until(R, t0 + 0.4);
        let palm = stands(Vec3::new(0.10, 0.98, -0.12), Vec3::new(0.15, 0.05, -1.0));
        let at = Vec3::new(-0.14, 2.22, 0.03);
        self.minds(s, t0 + 0.2, Spot::At(at));
        self.leans(s, t0, 1.2, 0.0, 0.0, 10.0, 0.0, 0.0);
        self.shape(s, L, t0 + 0.1, 0.6, &FLAT, Ease::Soft);
        self.goes(s, L, 1.2, world(at, palm), Ease::Soft, [0.0, 0.0, -0.1]);
        let q = stands(Vec3::new(-0.86, 0.10, 0.24), Vec3::new(-0.2, -0.2, 1.0));
        let point = Vec3::new(self.g[R].side * 0.030, -0.200, -0.004) * self.g[R].big;
        let tip = |n: usize| at + palm * (Vec3::new(self_side(L) * [0.036, 0.012, -0.012, -0.036, 0.095][n], [-0.215, -0.226, -0.218, -0.198, -0.115][n], -0.020) * 1.1);
        self.shape(s, R, t0 + 0.5, 0.5, &POINTS, Ease::Soft);
        self.goes(s, R, 1.0, world(tip(3) + Vec3::new(0.07, 0.03, -0.04) - q * point, q), Ease::Soft, [0.1, 0.0, -0.1]);
        for round in 0..2 {
            for n in [3usize, 2, 1, 0, 4] {
                self.goes(s, R, 0.26, world(tip(n) + Vec3::new(0.05, 0.02, -0.04) - q * point, q), Ease::Soft, [0.0; 3]);
                self.goes(s, R, 0.12, world(tip(n) - q * point, q), Ease::In, [0.0; 3]);
                let t = self.t(R);
                s.sound(t, "arm.mill.finger", Spot::At(tip(n)), 0.22, 0.9 + 0.07 * n as f32);
                // (each goes down when it has been counted)
                if round == 1 { for (m, v) in [(0usize, FIST[n][0]), (1, FIST[n][1])] { let f = self.g[L].f[n][m]; s.go(f, Dof::RX, t + 0.05, 0.25, v, Ease::Soft); } }
                self.waits(s, R, 0.16 + 0.10 * round as f32);
            }
            self.goes(s, R, 0.35, world(tip(1) + Vec3::new(0.16, 0.10, -0.08) - q * point, q), Ease::Soft, [0.0; 3]);
            self.waits(s, R, 0.9);
        }
        self.until(L, self.t(R));
        self.leans(s, self.t(R), 1.2, 0.0, 0.0, 0.0, 0.0, 0.0);
    }
    /// The rail goes round by itself, sixth by sixth, and every one of them drags a finger along the rim of the grating as it comes past.
    fn runs_empty(&mut self, s: &mut Score, t0: f32) {
        let mut t = t0;
        self.minds(s, t0, Spot::at([TRAY[0], 1.0, TRAY[2]]));
        for _ in 0..6 {
            let a = self.who(0);
            self.until(a, t - 0.2);
            let q = stands(Vec3::new(0.55, -0.80, -0.20), Vec3::new(-0.2, 0.0, 1.0));
            let point = Vec3::new(self.g[a].side * 0.030, -0.200, -0.004) * self.g[a].big;
            let rim = |x: f32| world(Vec3::new(TRAY[0] + x, TRAY[1] + 0.030, TRAY[2] - 0.318) - q * point, q);
            self.shape(s, a, self.t(a), 0.4, &POINTS, Ease::Soft);
            self.goes(s, a, 0.70, rim(-0.30), Ease::Soft, [0.0, 0.05, 0.0]);
            let u = self.t(a);
            self.goes(s, a, 0.75, rim(0.34), Ease::Oil, [0.0; 3]);
            s.hum(u, 0.75, "arm.on.mill.brush", Spot::at([TRAY[0], 0.83, TRAY[2] - 0.3]), 0.25, 1.4);
            t = self.ready(t);
            for b in 0..6 { self.until(b, t); }
            let e = self.turns(s, t, 0.95, 1.0, Ease::Soft);
            for b in 0..6 { self.hangs(s, b, 0.85); }
            t = e + 0.35;
        }
    }
    /// He looks out for them, along the way they come from, and then along the way they have gone: with a hand over the eyes that he has not got.
    fn looks_out(&mut self, s: &mut Score, t0: f32) {
        self.until(R, t0);
        let q = stands(Vec3::new(-0.95, 0.14, -0.22), Vec3::new(0.05, -0.97, 0.20));
        self.shape(s, R, t0 + 0.2, 0.5, &FLAT, Ease::Soft);
        for (n, x) in [1.0f32, -1.0].into_iter().enumerate() {
            let t = self.t(R);
            self.minds(s, t + 0.1, Spot::at([2.3 * x, 1.40, -0.55]));
            self.leans(s, t, 1.3, 0.15 * x, 0.05, 3.0, -7.0 * x, -18.0 * x);
            // (before the brim, and not beside it: there it would be right over his own shoulder)
            let brim = Vec3::from(WAIST) + self.lean + self.bent * Vec3::new(0.10 + 0.02 * x, 1.31, -0.27);
            self.goes(s, R, if n == 0 { 1.2 } else { 1.3 }, world(brim, Quat::from_rotation_y((-14.0f32 * x).to_radians()) * q), Ease::Soft, [0.12, 0.0, -0.12]);
            self.waits(s, R, 1.5);
        }
        let t = self.t(R);
        self.minds(s, t, Spot::at([0.0, 1.5, -2.2]));
        self.leans(s, t, 1.2, 0.0, 0.0, 0.0, 0.0, 0.0);
    }
    /// He knocks on the luggage, and puts the cap to it, and waits. Something knocks back. He puts the lid straight.
    fn knocks(&mut self, s: &mut Score, t0: f32) {
        self.until(R, t0 + 0.1);
        self.leans(s, t0, 1.6, 0.30, 0.06, -4.0, -13.0, -34.0);
        let top = Vec3::new(0.92, 1.22, 0.66);
        self.minds(s, t0 + 0.2, Spot::At(top));
        let q = stands(Vec3::new(0.20, -0.82, 0.10), Vec3::new(-0.95, -0.2, 0.0));
        self.shape(s, R, t0 + 0.2, 0.5, &FIST, Ease::Soft);
        self.goes(s, R, 1.3, world(top + Vec3::new(0.0, 0.36, 0.0), q), Ease::Soft, [0.25, 0.0, 0.0]);
        let knock = |p: &mut Self, s: &mut Score| for _ in 0..3 { p.shifts(s, R, 0.10, Vec3::Y * -0.10, Quat::IDENTITY, Ease::In); s.sound(p.t(R), "arm.mill.knock", Spot::At(top), 0.35, 1.0); p.shifts(s, R, 0.16, Vec3::Y * 0.10, Quat::IDENTITY, Ease::Out); };
        knock(self, s);
        let t = self.t(R);
        let cap = self.part("cap");
        s.go(cap, Dof::RZ, t + 0.3, 0.6, 24.0, Ease::Soft);
        self.waits(s, R, 2.6);
        // (three, from inside; and none of it is in time with his)
        for d in [1.70f32, 1.98, 2.44] { s.sound(t + d, "arm.mill.knock", Spot::at([0.95, 0.60, 0.70]), 0.26, 0.72); }
        self.shape(s, R, self.t(R), 0.4, &FLAT, Ease::Soft);
        let flat = stands(Vec3::new(0.35, -0.20, 0.55), Vec3::new(0.0, -1.0, 0.0));
        self.goes(s, R, 0.7, world(top + Vec3::new(-0.10, 0.06, -0.10), flat), Ease::Soft, [0.0, 0.05, 0.0]);
        s.go(cap, Dof::RZ, self.t(R), 0.8, 0.0, Ease::Soft);
        for x in [0.16f32, -0.16, 0.10] { self.shifts(s, R, 0.45, Vec3::X * x, Quat::IDENTITY, Ease::Soft); }
        s.sound(self.t(R), "arm.mill.glove", Spot::At(top), 0.35, 1.1);
        self.waits(s, R, 1.2);
        self.leans(s, self.t(R), 1.4, 0.0, 0.0, 0.0, 0.0, 0.0);
    }
    /// The grating is wiped with the flat of a glove, corner by corner; and the glove is looked at.
    fn wipes(&mut self, s: &mut Score, t0: f32) {
        let a = self.who(0);
        self.until(a, t0);
        self.minds(s, t0 + 0.1, Spot::at(TRAY));
        let q = stands(Vec3::new(0.72, -0.10, -0.50), Vec3::new(0.0, -1.0, 0.05));
        let at = |x: f32, z: f32| world(Vec3::new(TRAY[0] + x, TRAY[1] + 0.040, TRAY[2] + z), q);
        self.shape(s, a, t0 + 0.1, 0.5, &FLAT, Ease::Soft);
        self.goes(s, a, 1.0, at(-0.34, 0.20), Ease::Soft, [0.0, 0.10, 0.0]);
        for (x, z) in [(0.18f32, 0.20f32), (0.16, 0.06), (-0.36, 0.04), (-0.34, -0.10), (0.16, -0.10)] {
            let u = self.t(a);
            self.goes(s, a, 0.75, at(x, z), Ease::Soft, [0.0; 3]);
            s.hum(u, 0.75, "arm.on.mill.brush", Spot::at(TRAY), 0.22, 0.9);
        }
        // before the lamp, and the thumb goes along the fingers: is there anything on it?
        let look = stands(Vec3::new(0.10, 0.90, -0.30), Vec3::new(-0.55, 0.15, 0.80));
        self.goes(s, a, 0.9, world(Vec3::new(1.26, 1.34, -1.40), look), Ease::Soft, [0.0; 3]);
        self.minds(s, self.t(a), Spot::On(self.g[a].tool, Vec3::NEG_Y * 0.15));
        for n in 0..4 { let t = self.t(a) + 0.30 * n as f32; for (m, v) in [(0usize, 44.0f32), (1, 40.0)] { let f = self.g[a].f[n][m]; s.go(f, Dof::RX, t, 0.22, v, Ease::Soft); s.go(f, Dof::RX, t + 0.26, 0.24, FLAT[n][m], Ease::Soft); } let th = self.g[a].f[4][0]; s.go(th, Dof::RX, t, 0.22, 50.0, Ease::Soft); s.go(th, Dof::RX, t + 0.24, 0.06, 40.0, Ease::Soft); }
        self.waits(s, a, 2.0);
        // (and wiped on nobody's trousers)
        self.shape(s, a, self.t(a), 0.3, &REST, Ease::Soft);
    }
    /// All of it, with nobody there: the glove held out, the bow, what is not in it lifted up and looked at, and put on the belt behind him.
    fn rehearses(&mut self, s: &mut Score, t0: f32) {
        self.minds(s, t0, Spot::at([0.3, 1.45, -0.85]));
        self.leans(s, t0 + 0.1, 1.3, 0.10, -0.20, 15.0, -3.0, 0.0);
        self.until(R, t0 + 0.2);
        let q = stands(Vec3::new(-0.45, -0.12, -0.88), Vec3::new(0.0, 1.0, -0.15));
        self.shape(s, R, t0 + 0.4, 0.6, &SAUCER, Ease::Soft);
        self.goes(s, R, 1.4, world(Vec3::new(0.60, 1.10, -0.80), q), Ease::Soft, [0.28, 0.0, 0.0]);
        for n in 0..4 { let t = self.t(R) + 0.10 * n as f32; for (m, v) in [(0usize, 34.0f32), (1, 46.0)] { let f = self.g[R].f[3 - n][m]; s.go(f, Dof::RX, t, 0.16, v, Ease::Soft); s.go(f, Dof::RX, t + 0.18, 0.22, SAUCER[3 - n][m], Ease::Soft); } }
        self.waits(s, R, 2.2);
        // it shuts round it, whatever it is
        self.shape(s, R, self.t(R), 0.5, &pinch(0.012), Ease::Soft);
        self.waits(s, R, 0.6);
        let up = stands(Vec3::new(0.05, -0.75, -0.55), Vec3::new(0.1, -0.3, 0.9));
        self.minds(s, self.t(R) + 0.2, Spot::On(self.g[R].tool, Vec3::NEG_Y * 0.18));
        self.goes(s, R, 1.1, world(Vec3::new(0.52, 2.12, -0.46), up), Ease::Soft, [0.1, 0.0, -0.1]);
        self.waits(s, R, 1.0);
        self.shifts(s, R, 0.4, Vec3::ZERO, yaw(40.0), Ease::Soft);
        self.waits(s, R, 0.6);
        let t = self.t(R);
        self.leans(s, t, 1.2, 0.0, 0.06, -2.0, 0.0, -34.0);
        let down = stands(Vec3::new(0.30, -0.80, 0.50), Vec3::new(-0.6, -0.4, 0.2));
        self.goes(s, R, 0.9, world(Vec3::new(1.20, 1.76, 0.62), down), Ease::Line, [0.2, 0.0, 0.0]);
        self.goes(s, R, 0.9, world(Vec3::new(0.62, 1.06, 1.84), down), Ease::Out, [0.1, 0.05, 0.0]);
        self.shape(s, R, self.t(R), 0.35, &WIDE, Ease::Soft);
        self.waits(s, R, 0.5);
        self.minds(s, self.t(R), Spot::at([-1.6, 1.4, -0.55]));
        self.leans(s, self.t(R), 1.4, 0.0, 0.0, 0.0, 0.0, 0.0);
    }
    /// Two of the six meet before him, and one pulls the other's fingers straight, one after another; there is a fold in the glove that will not go.
    fn pulls_them_straight(&mut self, s: &mut Score, t0: f32) {
        let (a, b) = (self.who(5), self.who(4));
        self.until(a, t0);
        self.until(b, t0 + 0.2);
        let at = Vec3::new(-1.20, 1.52, -0.86);
        self.minds(s, t0 + 0.2, Spot::At(at));
        let q = stands(Vec3::new(-0.20, 0.55, -0.70), Vec3::new(0.2, 0.8, 0.4));
        let p = stands(Vec3::new(0.40, -0.70, -0.45), Vec3::new(0.6, 0.0, 0.6));
        self.shape(s, a, t0 + 0.2, 0.5, &FLAT, Ease::Soft);
        self.goes(s, a, 1.1, world(at, q), Ease::Soft, [0.0; 3]);
        let grip = Vec3::new(self.g[b].side * 0.026, -0.122, -0.076) * self.g[b].big;
        let tip = |v: &Self, n: usize| at + q * (Vec3::new(v.g[a].side * [0.036, 0.012, -0.012, -0.036][n], -0.190, 0.0) * v.g[a].big);
        for n in [3usize, 2, 1, 0, 2] {
            self.shape(s, b, self.t(b), 0.2, &pinch(0.05), Ease::Soft);
            let x = tip(self, n);
            self.goes(s, b, 0.55, world(x - p * grip, p), Ease::Soft, [0.0, 0.05, 0.0]);
            self.shape(s, b, self.t(b) - 0.04, 0.12, &pinch(0.010), Ease::Snap);
            self.waits(s, b, 0.14);
            let far = q * Vec3::NEG_Y * 0.045;
            s.sound(self.t(b), "arm.mill.glove", Spot::At(x), 0.25, 1.3);
            self.shifts(s, b, 0.30, far, Quat::IDENTITY, Ease::Oil);
            for m in 0..2 { let f = self.g[a].f[n][m]; let t = self.t(b); s.go(f, Dof::RX, t - 0.3, 0.3, -4.0, Ease::Soft); s.go(f, Dof::RX, t, 0.12, FLAT[n][m] + 8.0, Ease::Snap); }
            self.shape(s, b, self.t(b), 0.12, &pinch(0.05), Ease::Out);
            self.shifts(s, b, 0.20, far * 0.6 + Vec3::Y * 0.03, Quat::IDENTITY, Ease::Out);
        }
        self.until(a, self.t(b));
        // both of them are held up and looked at, back and front
        let up = stands(Vec3::new(0.0, 0.95, -0.2), Vec3::new(0.3, 0.1, -0.9));
        for (g, x) in [(a, -1.05f32), (b, -1.42)] { self.goes(s, g, 0.7, world(Vec3::new(x, 1.50, -1.02), up), Ease::Soft, [0.0; 3]); self.shape(s, g, self.t(g) - 0.5, 0.4, &FLAT, Ease::Soft); self.waits(s, g, 0.7); self.shifts(s, g, 0.6, Vec3::ZERO, yaw(150.0), Ease::Soft); self.waits(s, g, 0.6); }
    }
}
fn self_side(a: usize) -> f32 {
    if WHOSE[a].1 { 1.0 } else { -1.0 }
}

/// Somebody has come and stands there. The cap comes off to them; and two gloves are held out, open, as far as they will go.
pub fn notice(s: &mut Score, rig: &Rig) {
    let j = Job { tall: 1.65, has: crate::body::WHOLE, awake: true, cruel: 0.6, seed: 77, ..Default::default() };
    let mut v = Porter::begins(s, rig, &j);
    let you = Spot::On(rig.bone("you"), Vec3::ZERO);
    v.minds(s, 0.0, you);
    v.leans(s, 0.2, 1.0, 0.0, -0.08, 14.0, 0.0, 0.0);
    v.greets(s, 0.3);
    let t = v.t(R);
    v.leans(s, t - 0.6, 0.9, 0.0, 0.0, 5.0, 0.0, 0.0);
    // ---- the two in front of him: palms up. The fingers of the one, then those of the other: come, come
    for (n, place) in [(0usize, 0i32), (1, 5)] {
        let a = v.who(place);
        let x = if place == 0 { 1.0f32 } else { -1.0 };
        v.until(a, 1.1 + 0.4 * n as f32);
        let q = stands(Vec3::new(-0.12 * x, -0.10, -0.98), Vec3::new(0.10 * x, 0.98, -0.16));
        v.shape(s, a, v.t(a) + 0.2, 0.5, &SAUCER, Ease::Soft);
        v.goes(s, a, 1.0, world(Vec3::new(0.98 * x, 1.30 + 0.05 * n as f32, -1.70), q), Ease::Soft, [0.06 * x, 0.05, 0.0]);
        for round in 0..3 {
            let u = v.t(a) + 0.4 + 2.1 * round as f32 + 0.9 * n as f32;
            for f in 0..4 { let id = v.g[a].f[3 - f]; for (m, b) in [(0usize, 36.0f32), (1, 50.0)] { s.go(id[m], Dof::RX, u + 0.10 * f as f32, 0.18, b, Ease::Soft); s.go(id[m], Dof::RX, u + 0.10 * f as f32 + 0.22, 0.24, SAUCER[3 - f][m], Ease::Soft); } }
        }
        v.waits(s, a, 7.0);
    }
    // ---- one more comes round from the side, and points: at what you have with you
    let a = v.who(1);
    v.until(a, 2.6);
    v.shape(s, a, 2.8, 0.4, &POINTS, Ease::Soft);
    let at = Vec3::new(1.62, 1.66, -1.05);
    let g = v.g[a].h;
    s.point(&g, Way::To(Spot::On(rig.bone("you"), Vec3::new(0.0, -0.62, 0.0))), 0.9);
    let l3 = rig.arms[v.g[a].h.arm].l3;
    s.over(&mut v.g[a].h, Spot::At(at + Vec3::new(-0.1, -0.05, -l3)), 1.1, Ease::Soft, [0.1, 0.05, 0.0]);
    v.waits(s, a, 6.0);
    s.end(12.0);
}

/// What one hears when a glove shuts round a thing; and when it is put down.
fn touch(q: &Thing) -> &'static str {
    match q.sort { sort::PAPER | sort::BOOK => "arm.mill.paper", sort::MONEY => "arm.mill.coin", sort::TRINKET => "arm.mill.key", sort::TOOL | sort::WEAPON => "arm.mill.clip", sort::BOTTLE => "arm.mill.ring1", _ => "arm.mill.felt" }
}
fn lands(q: &Thing) -> &'static str {
    match q.sort { sort::PAPER => "arm.mill.leaf", sort::BOOK | sort::CLOTH => "arm.mill.felt", sort::MONEY => "arm.mill.coins", sort::TRINKET => "arm.mill.coin", sort::TOOL | sort::WEAPON => "arm.mill.clang", sort::BOTTLE => "arm.mill.set", _ if q.mass > 8.0 => "arm.mill.dropload", _ => "arm.mill.drop" }
}
