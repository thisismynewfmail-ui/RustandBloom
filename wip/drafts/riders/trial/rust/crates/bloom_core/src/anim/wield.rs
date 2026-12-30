//! A weapon in the hands.
//!
//! The weapon is put first, where it ought to be for what is being done with it: the butt in the shoulder and
//! the bore on whoever it is meant for, the blade over the head, the magazine well in front of the nose. The
//! body turns to suit, and then each hand is brought to the place on the weapon that is its own, as the gunsmith
//! has marked it (`bloom_arms::kit::Points`). So a rifle nobody has ever seen before is held by its grip and its
//! fore-end, and one with a longer stock is held further out.
//!
//! What the parts and the hands do while it is fired and loaded is in `bloom_arms::mech`.

use super::ik::limb;
use super::*;
use crate::droid::wrought::weapon::{closes_round, Hers};
use bloom_arms::kit::{Bone, Palm};
use bloom_arms::mech::{Cargo, Kept, Moment, Reach, Shares, Swing, Where};
use bloom_arms::{Action, Class, Frame, Hold, Piece};
use glam::{Affine3A, Mat3};
use std::sync::Arc;

/// One texel of a weapon, in texels of a body.
pub const TEXEL: f32 = 32.0 / 48.0;

/// What somebody is doing with what they hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Do {
    /// carried, at rest
    #[default]
    Carry,
    /// out of the holster, off the shoulder, from under the coat
    Draw,
    Stow,
    /// in both hands, pointed at the ground
    Ready,
    /// at somebody
    Aim,
    /// it has gone off, and is being worked for the next one
    Fire,
    Load,
    /// it has jammed
    Clear,
    /// gathering itself: a bow drawn, a coil winding up, a prod held down until it sings
    Charge,
    /// shown to somebody, so that it need not be used
    Warn,
    /// swung or thrust: which of `Class::swings`
    Swing(u8),
    Block,
    /// turned over by somebody who likes it
    Admire,
    /// turned over by somebody who has no idea what it is
    Puzzle,
    /// held out to somebody, with the wrong end toward oneself
    Offer,
}
impl Do {
    /// Is it meant for somebody?
    pub fn raised(self) -> bool {
        matches!(self, Do::Aim | Do::Fire | Do::Charge | Do::Warn | Do::Swing(_) | Do::Block)
    }
}

/// A weapon in somebody's hands, and what is being done with it this instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grasp {
    pub piece: Piece,
    pub what: Do,
    /// seconds into it, and how long it takes in all (0: as long as they like)
    pub t: f32,
    pub of: f32,
    /// what it is meant for, world metres
    pub at: Option<Vec3>,
    /// how many are in it
    pub load: u16,
    /// and how many are being put in
    pub need: u8,
    /// wound up, 0 .. 1
    pub charge: f32,
    /// red hot, 0 .. 1
    pub heat: f32,
    /// a steady hand, 0 .. 1
    pub sure: f32,
    /// how many times it has gone off: one more is another shot
    pub shots: u32,
    /// bloodied
    pub blood: f32,
    /// in the left hand, the other being no use
    pub left: bool,
    /// how this one carries things: any number
    pub manner: u8,
    /// what is to be seen of whoever has been made into it
    pub hers: Hers,
}
impl Grasp {
    pub fn of(piece: Piece) -> Grasp {
        Grasp { piece, what: Do::Carry, t: 0.0, of: 0.0, at: None, load: piece.facts().load as u16, need: 0, charge: 0.0, heat: 0.0, sure: 0.8, shots: 0, blood: 0.0, left: false, manner: 0, hers: Hers::default() }
    }
}

/// For one's own arms: where the eye is and where it looks, in the body's space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub eye: Vec3,
    /// 0 from the hip .. 1 along the sights
    pub sight: f32,
    /// how the head has just turned, degrees a second: left, up
    pub turn: [f32; 2],
    /// under way, 0 .. 1 at a run
    pub run: f32,
}

/// Where the weapon is and what its parts are doing: for whoever draws it.
#[derive(Clone, Debug)]
pub struct Shown {
    pub piece: Piece,
    /// from its own texels to the body's space (texels as well)
    pub at: Affine3A,
    pub shares: Shares,
    pub mag: Kept,
    /// the magazine, when it is in a hand: from its own place on the weapon to the body's space
    pub mag_at: Option<Affine3A>,
    /// what else is in each hand, and where: the middle of the fist, thumb up
    pub cargo: [Option<(Cargo, Affine3A)>; 2],
    pub charge: f32,
    pub heat: f32,
    pub blood: f32,
    pub load: u16,
    pub what: Do,
    pub shots: u32,
    /// where a lash is while it is out: one point more than it has lengths, in the body's space
    pub lash: Option<Vec<Vec3>>,
    pub hers: Hers,
}

/// All that has to be remembered from one picture to the next.
#[derive(Clone, Debug)]
pub struct Wielding {
    frame: Option<Arc<Frame>>,
    piece: Option<Piece>,
    what: Do,
    t: f32,
    told: f32,
    since: f32,
    shots: u32,
    /// grip and turn of it, in the body's space
    p: Follow<Vec3>,
    q: Quat,
    fresh: bool,
    /// how far each arm belongs to it: left, right
    on: [Follow<f32>; 2],
    /// how far each of one's own arms has been moved bodily to reach it, out of the picture
    slip: [Vec3; 2],
    /// bent forward, right shoulder back, right side down: degrees
    body: Follow<Vec3>,
    head: Follow<Vec3>,
    aim: Follow<f32>,
    spin: f32,
    turn: f32,
    lag: Follow<Vec3>,
    /// the hips: down, and forward
    pub(super) hips: Follow<Vec3>,
    /// what dangles from it: where that was, how fast, and how far it has swung, degrees and degrees a second
    hung: (Vec3, Vec3, f32, f32),
    /// for the moment after it has been put away
    last: Option<Grasp>,
    pub shown: Option<Shown>,
}
impl Default for Wielding {
    fn default() -> Self {
        Wielding {
            frame: None, piece: None, what: Do::Carry, t: 0.0, told: -1.0, since: 9.0, shots: 0, p: Follow::default(), q: Quat::IDENTITY, fresh: true, on: [Follow::default(); 2], slip: [Vec3::ZERO; 2], body: Follow::default(), head: Follow::default(),
            aim: Follow::default(), spin: 0.0, turn: 0.0, lag: Follow::default(), hips: Follow::default(), hung: Default::default(), last: None, shown: None,
        }
    }
}

/// Where a weapon should be, and how the body goes with it.
#[derive(Clone, Copy, Debug)]
struct Spot {
    p: Vec3,
    q: Quat,
    /// how far the other hand is on it
    two: f32,
    body: [f32; 3],
    head: [f32; 3],
}
impl Spot {
    fn lerp(self, o: Spot, k: f32) -> Spot {
        let l = |a: [f32; 3], b: [f32; 3]| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k);
        Spot { p: self.p.lerp(o.p, k), q: self.q.slerp(o.q, k), two: self.two + (o.two - self.two) * k, body: l(self.body, o.body), head: l(self.head, o.head) }
    }
}

/// Muzzle up, muzzle to the left, top to the left: degrees.
fn aimed(up: f32, left: f32, roll: f32) -> Quat {
    ry(left) * rx(up) * rz(roll)
}
/// Bore along `dir`, sights up.
fn along(dir: Vec3) -> Quat {
    let z = -dir.normalize_or(Vec3::NEG_Z);
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
}
/// What is swung: its tip along `tip`, its edge as nearly as may be along `edge`.
fn blade(tip: Vec3, edge: Vec3) -> Quat {
    let y = tip.normalize_or(Vec3::Y);
    let z = (-(edge - y * edge.dot(y))).normalize_or(Vec3::Z);
    Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z))
}
fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// How somebody stands to it. Metres, for legs of ordinary length.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Footing {
    /// how far ahead of where it would be each foot is: left, right
    pub ahead: [f32; 2],
    pub wide: f32,
    /// toes to the left, radians
    pub turn: [f32; 2],
    /// how far the hips go down, and forward: texels
    pub sink: f32,
    pub lunge: f32,
    /// seconds for one step; none: as long as a step takes
    pub quick: f32,
}

/// One moment of a blow: when; the fist from its own shoulder (outward, up, ahead, in lengths of that arm); where
/// the tip and the edge look (right, up, ahead); and what the back does.
struct Beat(f32, [f32; 3], [f32; 3], [f32; 3], [f32; 3]);

/// The blow lands at this share of it.
pub const LANDS: f32 = 0.42;

fn beats(s: Swing, two: bool) -> &'static [Beat] {
    // (the first and the last are the guard it starts from and goes back to)
    match (s, two) {
        (Swing::Down, false) => &[Beat(0.28, [0.30, 0.42, 0.05], [0.35, 0.75, -0.55], [0.1, 0.6, 0.8], [-6.0, 30.0, 4.0]), Beat(0.42, [-0.28, 0.02, 0.86], [-0.30, 0.30, 0.90], [-0.45, -0.85, 0.2], [12.0, -14.0, -2.0]), Beat(0.60, [-0.85, -0.55, 0.42], [-0.85, -0.45, 0.25], [-0.4, -0.8, -0.4], [18.0, -34.0, -6.0])],
        (Swing::Down, true) => &[Beat(0.30, [-0.10, 0.50, 0.10], [0.45, 0.60, -0.65], [0.0, 0.7, 0.7], [-8.0, 32.0, 4.0]), Beat(0.42, [-0.52, 0.02, 0.80], [-0.25, 0.32, 0.92], [-0.5, -0.85, 0.2], [14.0, -10.0, -2.0]), Beat(0.60, [-0.95, -0.62, 0.40], [-0.80, -0.55, 0.25], [-0.4, -0.7, -0.5], [22.0, -32.0, -6.0])],
        (Swing::Back, false) => &[Beat(0.28, [-0.95, -0.40, 0.28], [-0.85, -0.45, -0.20], [-0.3, 0.6, 0.6], [12.0, -36.0, -4.0]), Beat(0.42, [-0.20, -0.02, 0.88], [0.05, 0.30, 0.95], [0.7, 0.6, 0.1], [4.0, 2.0, 0.0]), Beat(0.60, [0.45, 0.35, 0.35], [0.75, 0.60, -0.10], [0.5, 0.4, -0.7], [-4.0, 30.0, 4.0])],
        (Swing::Back, true) => &[Beat(0.28, [-0.95, -0.50, 0.30], [-0.80, -0.50, -0.20], [-0.3, 0.6, 0.6], [14.0, -34.0, -4.0]), Beat(0.42, [-0.50, -0.05, 0.80], [0.05, 0.30, 0.95], [0.7, 0.6, 0.1], [4.0, 2.0, 0.0]), Beat(0.60, [0.05, 0.28, 0.40], [0.75, 0.60, -0.10], [0.5, 0.4, -0.7], [-4.0, 30.0, 4.0])],
        (Swing::Across, false) => &[Beat(0.30, [0.72, -0.06, 0.05], [0.75, 0.28, -0.60], [0.6, 0.0, 0.8], [-2.0, 38.0, 0.0]), Beat(0.42, [-0.05, -0.10, 0.90], [-0.05, 0.12, 0.99], [-1.0, -0.05, 0.1], [6.0, -8.0, 0.0]), Beat(0.60, [-0.90, -0.16, 0.36], [-0.95, 0.05, -0.05], [-0.1, -0.1, -1.0], [8.0, -40.0, 0.0])],
        (Swing::Across, true) => &[Beat(0.30, [0.10, -0.10, 0.22], [0.70, 0.34, -0.62], [0.6, 0.0, 0.8], [-2.0, 42.0, 0.0]), Beat(0.42, [-0.50, -0.14, 0.78], [-0.05, 0.10, 0.99], [-1.0, -0.05, 0.1], [6.0, -8.0, 0.0]), Beat(0.62, [-1.05, -0.14, 0.32], [-0.92, 0.20, -0.30], [-0.1, -0.1, -1.0], [8.0, -44.0, 0.0])],
        (Swing::Over, false) => &[Beat(0.32, [0.08, 0.66, 0.05], [0.10, 0.45, -0.90], [0.0, 0.8, 0.5], [-12.0, 12.0, 0.0]), Beat(0.42, [-0.16, 0.18, 0.86], [-0.05, 0.42, 0.90], [0.0, -0.9, 0.4], [14.0, -6.0, 0.0]), Beat(0.60, [-0.24, -0.62, 0.66], [-0.05, -0.35, 0.93], [0.0, -0.9, -0.4], [26.0, -10.0, 0.0])],
        (Swing::Over, true) => &[Beat(0.34, [-0.34, 0.70, 0.10], [0.10, 0.30, -0.95], [0.0, 0.8, 0.5], [-16.0, 8.0, 0.0]), Beat(0.42, [-0.50, 0.12, 0.80], [0.0, 0.40, 0.91], [0.0, -0.9, 0.4], [16.0, -2.0, 0.0]), Beat(0.60, [-0.52, -0.68, 0.62], [0.0, -0.40, 0.91], [0.0, -0.9, -0.4], [32.0, -4.0, 0.0])],
        (Swing::Thrust, false) => &[Beat(0.28, [0.06, -0.30, -0.12], [-0.05, 0.10, 0.99], [0.0, -1.0, 0.0], [-4.0, 30.0, 0.0]), Beat(0.42, [-0.20, -0.05, 0.98], [-0.05, 0.02, 1.0], [0.0, -1.0, 0.0], [12.0, -20.0, 0.0]), Beat(0.54, [-0.20, -0.06, 0.96], [-0.05, 0.02, 1.0], [0.0, -1.0, 0.0], [12.0, -22.0, 0.0])],
        (Swing::Thrust, true) => &[Beat(0.28, [0.10, -0.50, -0.30], [-0.03, 0.10, 0.99], [0.0, -1.0, 0.0], [-2.0, 34.0, 0.0]), Beat(0.42, [-0.30, -0.28, 0.66], [-0.05, 0.10, 0.99], [0.0, -1.0, 0.0], [14.0, 8.0, 0.0]), Beat(0.55, [-0.30, -0.28, 0.64], [-0.05, 0.10, 0.99], [0.0, -1.0, 0.0], [14.0, 6.0, 0.0])],
        (Swing::Low, _) => &[Beat(0.30, [0.20, -0.40, -0.10], [0.45, -0.20, 0.85], [0.3, 0.0, 0.9], [8.0, 34.0, 0.0]), Beat(0.42, [-0.20, -0.62, 0.62], [-0.05, -0.55, 0.83], [-1.0, 0.0, 0.0], [24.0, -4.0, 0.0]), Beat(0.60, [-0.70, -0.60, 0.40], [-0.70, -0.45, 0.55], [-0.6, 0.0, -0.6], [22.0, -26.0, 0.0])],
        (Swing::Lash, _) => &[Beat(0.30, [0.42, 0.55, -0.10], [0.30, 0.35, -0.88], [0.0, 0.7, 0.7], [-10.0, 26.0, 4.0]), Beat(0.40, [0.02, 0.32, 0.80], [-0.05, 0.35, 0.94], [0.0, -0.9, 0.4], [10.0, -14.0, 0.0]), Beat(0.52, [-0.05, -0.05, 0.86], [-0.05, -0.15, 0.98], [0.0, -1.0, 0.0], [12.0, -16.0, 0.0])],
        (Swing::Butt, _) => &[Beat(0.30, [-0.10, -0.30, 0.20], [0.55, 0.70, -0.30], [0.0, 0.0, 1.0], [0.0, 30.0, 0.0]), Beat(0.42, [-0.40, -0.02, 0.62], [-0.35, 0.85, 0.05], [0.0, 0.0, 1.0], [10.0, -26.0, 0.0]), Beat(0.56, [-0.44, -0.04, 0.60], [-0.40, 0.82, 0.05], [0.0, 0.0, 1.0], [10.0, -30.0, 0.0])],
    }
}

/// How long it takes to have it in the hand, or out of it.
pub fn draw_secs(c: Class) -> f32 {
    match c.hold() {
        Hold::Pistol => 0.50,
        Hold::Fist | Hold::Lash => 0.42,
        Hold::Shoulder => 0.75,
        Hold::Both | Hold::Pole | Hold::Bow => 0.70,
        Hold::Hip => 1.1,
    }
}

/// Where one hangs when it is not in the hand: what it is fastened to, and how it hangs there. `second` for
/// another of the same sort.
pub fn stowed(s: &Shape, rest: &Rest, f: &Frame, second: bool) -> (B, Affine3A) {
    let k = s.s;
    let c = f.weapon.piece.class;
    let side = if second { -1.0f32 } else { 1.0 };
    let scale = Affine3A::from_scale(Vec3::splat(TEXEL));
    let hang = |b: B, p: Vec3, q: Quat| (b, Affine3A::from_rotation_translation(q, p - rest.at(b)) * scale);
    let hip = s.torso(13.6);
    match c.hold() {
        // muzzle down in a holster, the grip where the hand falls on it
        Hold::Pistol => hang(B::Pelvis, v3(side * (hip.hw + 1.3 * k), s.torso(13.4).y, -0.3 * k), aimed(-84.0, 0.0, side * 4.0)),
        // on the other hip, the hilt forward
        Hold::Fist | Hold::Lash if f.long() < 0.62 => hang(B::Pelvis, v3(-side * (hip.hw + 1.0 * k), s.torso(13.2).y, 0.4 * k), rx(188.0)),
        Hold::Fist => hang(B::Pelvis, v3(-side * (hip.hw + 1.1 * k), s.torso(12.6).y, -1.2 * k), rx(143.0)),
        _ => {
            // flat across the back, whatever sticks out of its left side away from the spine
            let up = v3(-0.42 * side, 0.90, 0.0).normalize();
            let q = if c.action() == Action::Hand { blade(up, v3(-up.y, up.x, 0.0)) } else { Quat::from_mat3(&Mat3::from_cols(Vec3::Z, (-up).cross(Vec3::Z), -up)) };
            let mid = (f.lo + f.hi) * 0.5 * TEXEL;
            let thick = (f.hi.x - f.lo.x) * 0.5 * TEXEL;
            let row = s.torso(6.5);
            let at = v3(0.0, row.y, row.cz + row.hb + thick * 0.7 + if second { 2.4 } else { 0.9 } * k);
            hang(B::Chest, at - q * mid, q)
        }
    }
}

/// A lash on its way: laid out behind, rolled out along `to` with the fold running down it, straight for the moment in
/// which it cracks, and then it falls and is drawn in again. `u`: how far through the blow; `over`: the side of it the
/// fold is on; `long`: how long it is.
fn rolled(u: f32, root: Vec3, to: Vec3, over: Vec3, long: f32) -> Option<Vec<Vec3>> {
    if !(0.05..0.95).contains(&u) {
        return None;
    }
    let fold = |k: f32, s: f32| {
        let (front, r) = (long * k, long * (0.05 + 0.10 * (1.0 - k)));
        let half = std::f32::consts::PI * r;
        if s <= front {
            root + to * s
        } else if s <= front + half {
            let a = (s - front) / r;
            root + to * (front + r * a.sin()) + over * (r - r * a.cos())
        } else {
            root + to * (front - (s - front - half)) + over * (2.0 * r) - Vec3::Y * ((s - front - half) / long).powi(2) * long * 0.12
        }
    };
    let n = bloom_arms::piece::LASH;
    let v = (0..=n).map(|i| {
        let f = i as f32 / n as f32;
        let s = f * long;
        let mut p = if u < 0.28 {
            // let down off the arm, and thrown back over it
            let k = ease((u - 0.05) / 0.23);
            let hang = root + (Vec3::NEG_Y * 0.9 - to * 0.35).normalize() * s * k;
            hang.lerp(fold(0.0, s * k), k)
        } else if u < LANDS {
            fold(((u - 0.28) / (LANDS - 0.28)).powf(1.5), s)
        } else {
            let t = ((u - LANDS) / 0.24).min(1.0);
            // it rings for a moment, goes slack, and comes back to the hand
            let ring = (f * 10.0 - t * 16.0).sin() * f * (1.0 - t) * (1.0 - t) * long * 0.05;
            let w = ease((u - 0.64) / 0.31);
            root + to * s * (1.0 - 0.25 * t * f) * (1.0 - w) + over * ring - Vec3::Y * long * 0.42 * t * t * f.powf(1.4) * (1.0 - 0.6 * w)
        };
        // (and not into the ground)
        p.y = p.y.max(0.5);
        p
    });
    Some(v.collect())
}

impl Animator {
    /// From the shoulder to the middle of the fist, the arm straight. (They need not be a pair.)
    pub(super) fn arm_len(&self, side: f32) -> f32 {
        let [_, ua, fa, ha, ..] = B::arm(side);
        let (u, f, h) = (self.rest.at(ua), self.rest.at(fa), self.rest.at(ha));
        (f - u).length() + (h - f).length() + self.hand_len(side > 0.0) * 0.45
    }
    /// How far the arms have a weapon to see to, the busier of the two.
    pub(super) fn arms_on(&self) -> f32 {
        self.arms.on[0].x.max(self.arms.on[1].x).clamp(0.0, 1.0)
    }

    /// Before the body is bent into shape: what the weapon has the back and the head do. Forward, right shoulder
    /// back, right side down.
    pub(super) fn brace(&mut self, dt: f32, d: &Drive) -> ([f32; 3], [f32; 3]) {
        let w = &mut self.arms;
        let same = match (d.arm, w.piece) { (Some(g), Some(p)) => g.piece == p, (None, None) => true, _ => false };
        if !same {
            w.piece = d.arm.map(|g| g.piece);
            w.shown = None;
            w.fresh = true;
            w.told = -1.0;
            if let Some(g) = d.arm {
                w.frame = Some(g.piece.frame());
                w.shots = g.shots;
                w.since = 9.0;
            }
        }
        if let Some(g) = d.arm {
            let new = g.what != w.what || g.shots != w.shots || g.t + 0.02 < w.told;
            if new {
                w.t = g.t;
            } else {
                w.t += dt;
                if g.t != w.told {
                    // (told twenty times a second how far along it is; in between one goes by one's own clock)
                    w.t += (g.t - w.t).clamp(-0.2, 0.2) * 0.25;
                }
            }
            w.told = g.t;
            w.what = g.what;
            w.since += dt;
            if g.shots != w.shots {
                w.shots = g.shots;
                w.since = 0.0;
            }
            let pace = w.frame.as_ref().map_or(1.0, |f| f.works.pace);
            // a stream of them, faster than anybody is told about
            if g.what == Do::Fire && pace < 0.2 && w.since > pace {
                w.since %= pace;
            }
            let want = if matches!(g.what, Do::Fire | Do::Charge) && w.frame.as_ref().is_some_and(|f| f.works.action == Action::Spin) { 1.0 } else { 0.0 };
            w.spin += (want - w.spin) * (1.0 - (-dt / if want > w.spin { 0.25 } else { 0.9 }).exp());
            w.turn = (w.turn + w.spin * dt * 9.0).fract();
            w.last = Some(*g);
        }
        let (mut body, mut head) = (w.body.x, w.head.x);
        if let Some(g) = d.arm.filter(|g| g.what == Do::Fire && d.view.is_none()) {
            // the shove of it goes through the whole of them, and is over at once
            let kick = w.frame.as_ref().map_or(0.0, |f| f.works.kick).clamp(0.0, 16.0) * (1.25 - 0.5 * g.sure);
            let k = (w.since / 0.035).min(1.0) * (-(w.since - 0.035).max(0.0) / 0.11).exp();
            body += v3(-0.55, 0.65 * if g.left { -1.0 } else { 1.0 }, 0.1) * kick * k;
            head += v3(0.30, 0.0, 0.0) * kick * k;
        }
        ([body.x, body.y, body.z], [head.x, head.y, head.z])
    }

    /// Where the feet go for it. Nobody shoots a rifle with their heels together, and nobody who means it swings
    /// anything without a step.
    pub(super) fn footing(&self, d: &Drive) -> Option<Footing> {
        let g = d.arm.filter(|_| d.view.is_none())?;
        let c = g.piece.class;
        let hold = c.hold();
        // (whoever has never held one stands like somebody waiting for a coach)
        let sure = 0.35 + 0.65 * (g.sure * 1.6).clamp(0.0, 1.0);
        let side = if g.left { 1usize } else { 0 };
        // the foot on the far side from the weapon ahead, or the one under it
        let put = |lead: usize, front: f32, back: f32, wide: f32, out: f32, sink: f32| {
            let (mut ahead, mut turn) = ([0.0; 2], [0.0; 2]);
            (ahead[lead], ahead[1 - lead]) = (front * sure, -back * sure);
            turn[1 - lead] = if lead == 0 { -out } else { out } * sure;
            Footing { ahead, wide: wide * sure, turn, sink: sink * sure, lunge: 0.0, quick: 0.0 }
        };
        let far = side;
        let near = 1 - side;
        let heavy = matches!(c, Class::Sledge | Class::Board | Class::Great | Class::Mace);
        let guard = match hold {
            Hold::Shoulder => put(far, 0.15, 0.11, 0.03, 0.75, 0.8),
            Hold::Hip => put(far, 0.17, 0.15, 0.06, 0.8, 1.7),
            Hold::Bow => put(far, 0.13, 0.15, 0.02, 1.15, 0.3),
            Hold::Pistol if g.manner % 5 == 4 => put(near, 0.14, 0.12, 0.0, 0.9, 0.2),
            Hold::Pistol => put(far, 0.06, 0.05, 0.05, 0.35, 0.9),
            Hold::Pole => put(far, 0.17, 0.15, 0.04, 0.8, 1.5),
            Hold::Both if heavy => put(far, 0.13, 0.14, 0.05, 0.6, 1.0),
            _ => put(near, 0.15, 0.13, 0.02, 0.75, 1.1),
        };
        let much = |k: f32| Footing { ahead: guard.ahead.map(|v| v * k), turn: guard.turn.map(|v| v * k), wide: guard.wide * k, sink: guard.sink * k, ..guard };
        Some(match g.what {
            Do::Aim | Do::Fire | Do::Charge => guard,
            Do::Warn | Do::Block | Do::Clear => much(0.8),
            Do::Ready => much(0.7),
            Do::Load => much(0.45),
            Do::Swing(n) => {
                let u = if g.of > 0.0 { (self.arms.t / g.of).clamp(0.0, 1.0) } else { 0.0 };
                let s = c.swings()[n as usize % c.swings().len()];
                // which foot goes with it, how far, and how low it takes them
                let (foot, step, sink) = match s {
                    Swing::Thrust if hold == Hold::Pole => (far, 0.34, 2.6),
                    Swing::Thrust => (near, 0.38, 2.8),
                    Swing::Over => (far, 0.27, 3.0),
                    Swing::Low => (near, 0.26, 4.4),
                    Swing::Butt => (near, 0.20, 1.2),
                    Swing::Lash => (near, 0.18, 0.8),
                    _ => (near, 0.27, 1.9),
                };
                let mut f = guard;
                f.quick = (g.of * 0.24).clamp(0.09, 0.24);
                if (0.13..0.74).contains(&u) {
                    f.ahead[foot] = step * sure;
                    f.ahead[1 - foot] = -0.16 * sure;
                }
                // weight on the back foot, then all of it on the front one
                let out = ease((u - 0.18) / (LANDS - 0.18)) * (1.0 - ease((u - 0.62) / 0.34));
                let back = ease(u / 0.2) * (1.0 - ease((u - 0.24) / 0.14));
                f.sink += (sink - f.sink) * out;
                f.lunge = (out * step * 0.55 * 32.0 - back * 1.8) * sure;
                f
            }
            Do::Draw => much(0.5),
            _ => return None,
        })
    }

    /// The place for it, in the body's own space, for one way of holding it.
    fn spot(&self, g: &Grasp, f: &Frame, what: Do, fr: &Frames, d: &Drive, local: &dyn Fn(Vec3) -> Vec3) -> Spot {
        let s = &self.shape;
        let k = s.s;
        let c = g.piece.class;
        let hold = c.hold();
        let bow = hold == Hold::Bow;
        // a bow is held in the other hand
        let side = if g.left != bow { -1.0f32 } else { 1.0 };
        let ch = fr.rot(B::Chest);
        let arm = self.arm_len(side);
        let speed = Vec3::new(d.vel.x, 0.0, d.vel.z).length();
        let (main, eye, body) = match d.view {
            // one's own shoulders are wherever they are least in the way
            Some(v) => (v.eye + v3(side * 7.6, -5.4, 1.5), v.eye, Quat::IDENTITY),
            None => (fr.pos(if side > 0.0 { B::UArmR } else { B::UArmL }), self.eye_in(fr), ch),
        };
        let level = {
            // the chest leans with every step; what it carries does so less
            let (y, ..) = body.to_euler(glam::EulerRot::YXZ);
            Quat::from_rotation_y(y).slerp(body, 0.45)
        };
        let at = |x: f32, y: f32, z: f32| main + level * (v3(x * side, y, -z) * arm);
        let to = g.at.map(local);
        // whoever is aimed at, from about where the weapon is
        let line = |from: Vec3| match (to, d.view) {
            (_, Some(v)) => (v.eye + Vec3::NEG_Z * 900.0 - from).normalize_or(Vec3::NEG_Z),
            (Some(t), _) if (t - from).length() > 4.0 => {
                // (no further round than the waist will turn)
                let q = (t - from).normalize_or(Vec3::NEG_Z);
                let yaw = (-q.x).atan2(-q.z).clamp(-1.1, 1.1);
                let flat = (1.0 - q.y * q.y).max(0.05).sqrt();
                v3(-yaw.sin() * flat, q.y, -yaw.cos() * flat)
            }
            _ => Vec3::NEG_Z,
        };
        // an unsteady hand
        let shake = {
            let w = (1.0 - g.sure).clamp(0.0, 1.0) * 2.6 + 0.35;
            let t = self.clock;
            aimed(((t * 1.7).sin() + 0.5 * (t * 4.3 + 1.0).sin() + 0.25 * (t * 11.0).sin() * (1.0 - g.sure)) * w * 0.5, ((t * 1.3 + 2.0).sin() + 0.5 * (t * 3.7).sin()) * w * 0.5, 0.0)
        };
        let spot = |p: Vec3, q: Quat, two: f32, body: [f32; 3], head: [f32; 3]| Spot { p, q, two, body, head };
        let grip2 = f.at.fore.is_some();
        let running = speed > 2.4;

        // ---- first, the ways that are the same whatever it is
        match what {
            Do::Admire | Do::Puzzle | Do::Load | Do::Clear => {
                // brought up in front of the chest, where the eyes and the other hand can get at it
                let long = c.is_long() && f.at.butt.is_some();
                let (p, q) = match d.view {
                    Some(v) if long => (v.eye + v3(4.6 * side, -7.4, -14.0), aimed(10.0, 10.0, 0.0)),
                    Some(v) => (v.eye + v3(3.4 * side, -5.0, -14.0), aimed(10.0, 6.0, 0.0)),
                    None if long => (at(-0.34, -0.44, 0.40), level * aimed(18.0, 24.0, 0.0)),
                    None => (at(-0.46, -0.24, 0.62), level * aimed(12.0, 14.0, 0.0)),
                };
                let q = if c.action() == Action::Hand { q * rx(-38.0) } else { q };
                return spot(p, q, 1.0, [6.0, 8.0, 0.0], [16.0, -6.0, 0.0]);
            }
            Do::Offer => {
                let q = if c.action() == Action::Hand { level * blade(v3(-0.95, 0.12, -0.1), Vec3::Y) } else { level * aimed(4.0, 88.0, 0.0) };
                return spot(at(-0.40, -0.30, 0.78), q, 0.0, [8.0, -6.0, 0.0], [2.0, 0.0, 0.0]);
            }
            _ => {}
        }

        match hold {
            Hold::Shoulder | Hold::Hip if d.view.is_some() => {
                let v = d.view.expect("asked above");
                let q = along(line(v.eye + v3(4.0, -5.0, -20.0))) * shake;
                let low = hold == Hold::Hip;
                // from the hip: to one side, so that one can see where one is going
                let long = (f.at.muzzle.z.abs() * TEXEL).max(8.0);
                let p = v.eye + if low { v3(6.6 * side, -9.0, -17.0) } else { v3(5.6 * side, -6.9 - (f.at.eye.y * TEXEL - 3.4).max(0.0) * 0.35, -(12.4 + (24.0 - long).clamp(-6.0, 10.0) * 0.14)) };
                let hip = spot(p, q, 1.0, [0.0; 3], [0.0; 3]);
                // along the sights: the back sight a hand's breadth from the eye
                let sights = f.at.eye * TEXEL;
                let far = if low { 15.0 } else { 12.0 };
                let ads = spot(v.eye + v3(0.0, if low { -4.2 } else { 0.0 }, -far) - q * sights, q, 1.0, [0.0; 3], [0.0; 3]);
                match what {
                    Do::Carry | Do::Stow | Do::Draw => spot(p + v3(-0.6 * side, -1.6, 1.2), q * aimed(-14.0 - 16.0 * v.run, 12.0 * side + 26.0 * v.run * side, 8.0 * side), 1.0, [0.0; 3], [0.0; 3]),
                    _ => hip.lerp(ads, ease(v.sight)),
                }
            }
            Hold::Shoulder => {
                let butt = f.at.butt.map(|b| b * TEXEL);
                // the hollow inside the shoulder
                let pocket = main + ch * v3(-0.30 * side * s.arm_at(side).x, -0.9 * k, -1.7 * k);
                let shouldered = |dir: Vec3| {
                    let q = along(dir) * shake;
                    match butt { Some(b) => (pocket - q * v3(0.0, b.y.clamp(-3.4, -0.6), b.z), q), None => (main + (dir + v3(-0.22 * side, -0.04, 0.0)).normalize() * arm * 0.78, q) }
                };
                match what {
                    Do::Aim | Do::Fire | Do::Charge => {
                        let (p, q) = shouldered(line(pocket));
                        spot(p, q, 1.0, [7.0, 34.0 * side, 1.0], [7.0, 0.0, 9.0 * side])
                    }
                    Do::Warn => {
                        // where they can see it, and hear it
                        let (p, q) = shouldered(line(pocket));
                        spot(p + v3(0.0, 1.0, 0.0), q * aimed(26.0, 10.0 * side, 0.0), 1.0, [0.0, 24.0 * side, 0.0], [-2.0, 0.0, 0.0])
                    }
                    Do::Ready | Do::Block => {
                        let (p, q) = shouldered((line(pocket) + v3(-0.14 * side, -0.62, 0.0)).normalize());
                        spot(p, q, 1.0, [4.0, 26.0 * side, 0.0], [0.0; 3])
                    }
                    _ => match (g.manner % 4, running) {
                        // muzzle to the sky, across the body: what one runs with
                        (_, true) | (1, _) => spot(at(-0.34, -0.64, 0.36), level * aimed(50.0, 40.0 * side, 0.0), 1.0, [2.0, 8.0 * side, 0.0], [0.0; 3]),
                        // over the shoulder, in one hand
                        (2, _) if !grip2 || f.long() < 1.35 => spot(at(0.03, -0.62, 0.40), level * aimed(118.0, -6.0 * side, 0.0), 0.0, [0.0; 3], [0.0; 3]),
                        // hanging from one hand
                        (3, _) if f.weapon.weight < 4.5 => spot(at(0.06, -0.98, 0.04), level * aimed(-30.0, 4.0 * side, 0.0), 0.0, [0.0, 0.0, 2.0 * side], [0.0; 3]),
                        // muzzle to the ground, across the body
                        _ => spot(at(-0.40, -0.58, 0.40), level * aimed(-34.0, 54.0 * side, -6.0 * side), 1.0, [1.0, 10.0 * side, 0.0], [0.0; 3]),
                    },
                }
            }
            Hold::Hip => {
                let p = at(0.02, -0.72, 0.14);
                let q = along(line(p)) * shake;
                match what {
                    Do::Aim | Do::Fire | Do::Charge | Do::Warn => spot(p, q, 1.0, [-7.0, 24.0 * side, 0.0], [4.0, 0.0, 0.0]),
                    _ => spot(at(-0.08, -0.80, 0.18), level * aimed(-20.0, 26.0 * side, 0.0), 1.0, [-4.0, 14.0 * side, 0.0], [0.0; 3]),
                }
            }
            Hold::Pistol if d.view.is_some() => {
                let v = d.view.expect("asked above");
                let q = along(line(v.eye + v3(4.0, -4.0, -16.0))) * shake;
                let p = v.eye + v3(5.3 * side, -5.2, -14.6);
                let hip = spot(p, q, 0.0, [0.0; 3], [0.0; 3]);
                let ads = spot(v.eye + v3(0.0, 0.0, -15.6) - q * (f.at.eye * TEXEL), q, 1.0, [0.0; 3], [0.0; 3]);
                match what {
                    Do::Carry | Do::Stow | Do::Draw => spot(p + v3(0.6 * side, -1.8, 1.8), q * aimed(-20.0 - 22.0 * v.run, 8.0 * side, 0.0), 0.0, [0.0; 3], [0.0; 3]),
                    Do::Warn => spot(p + v3(-1.6 * side, 1.4, 0.0), q * aimed(34.0, 14.0 * side, 0.0), 0.0, [0.0; 3], [0.0; 3]),
                    _ => hip.lerp(ads, ease(v.sight)),
                }
            }
            Hold::Pistol => {
                // one hand, side on: duellists, show-offs, and whoever has only one to spare
                let alone = g.manner % 5 == 4 || d.hurt[if side > 0.0 { 2 } else { 3 }] > 0.7;
                let sight = f.at.eye.y * TEXEL;
                let from = v3(main.x * if alone { 0.95 } else { 0.30 }, eye.y - sight - 1.6 * k, main.z);
                match what {
                    Do::Aim | Do::Fire | Do::Charge => {
                        let dir = line(from);
                        let roll = if alone && g.manner % 10 == 9 { 62.0 * side } else { 0.0 };
                        let out = from + dir * arm * if alone { 0.96 } else { 0.88 };
                        // (no further than the arm is long)
                        let out = main + (out - main).clamp_length_max(arm * 0.985);
                        spot(out, along(dir) * shake * rz(roll), if alone { 0.0 } else { 1.0 }, if alone { [0.0, -30.0 * side, 0.0] } else { [5.0, 6.0 * side, 0.0] }, [if alone { 0.0 } else { 4.0 }, 0.0, 0.0])
                    }
                    Do::Warn => spot(at(0.02, -0.02, 0.50), level * aimed(64.0, 6.0 * side, 0.0) * shake, 0.0, [0.0, 10.0 * side, 0.0], [0.0; 3]),
                    Do::Ready | Do::Block => {
                        let dir = line(from);
                        spot(at(-0.48, -0.44, 0.62), along((dir + v3(0.0, -0.75, 0.0)).normalize()), if alone { 0.0 } else { 1.0 }, [4.0, 6.0 * side, 0.0], [0.0; 3])
                    }
                    _ if running => spot(at(-0.02, -0.36, 0.44), level * aimed(38.0, 14.0 * side, 0.0), 0.0, [0.0; 3], [0.0; 3]),
                    _ => spot(at(0.05, -0.985, 0.05), level * aimed(-72.0, 0.0, 0.0), 0.0, [0.0; 3], [0.0; 3]),
                }
            }
            Hold::Bow => {
                // the arm that holds it straight out, the other shoulder drawn back
                let own = d.view.map_or(main, |v| v.eye + v3(side * 7.0, -5.0, 0.0));
                let dir = line(own);
                match (what, d.view) {
                    (Do::Aim | Do::Charge | Do::Fire, Some(v)) => {
                        // (further out than it is, or one would have one's own thumb in one's eye)
                        let p = v.eye + v3(5.2 * side, -6.6, -20.5).lerp(v3(4.1 * side, -5.9, -21.5), v.sight);
                        spot(p, along(line(p)) * shake * rz(24.0 * side), 1.0, [0.0; 3], [0.0; 3])
                    }
                    (_, Some(v)) => spot(v.eye + v3(4.6 * side, -7.4, -11.5), aimed(-8.0, -16.0 * side, 0.0) * rz(66.0 * side), 1.0, [0.0; 3], [0.0; 3]),
                    (Do::Aim | Do::Charge | Do::Fire, None) => spot(own + dir * arm * 0.97, along(dir) * shake * rz(9.0 * side), 1.0, [0.0, -58.0 * side, 0.0], [2.0, 0.0, 3.0 * side]),
                    (Do::Ready | Do::Warn | Do::Block, None) => spot(at(-0.20, -0.62, 0.56), level * aimed(-34.0, -20.0 * side, 0.0) * rz(48.0 * side), 1.0, [2.0, -16.0 * side, 0.0], [0.0; 3]),
                    _ => spot(at(0.07, -0.97, 0.06), level * aimed(-64.0, 0.0, 0.0), 0.0, [0.0; 3], [0.0; 3]),
                }
            }
            Hold::Fist | Hold::Lash | Hold::Both | Hold::Pole => self.hand_spot(g, f, what, side, main, level, arm, line(at(-0.1, -0.3, 0.5)), d, running),
        }
    }

    /// The same for what is swung.
    #[allow(clippy::too_many_arguments)]
    fn hand_spot(&self, g: &Grasp, f: &Frame, what: Do, side: f32, main: Vec3, level: Quat, arm: f32, dir: Vec3, d: &Drive, running: bool) -> Spot {
        let c = g.piece.class;
        let hold = c.hold();
        let two = matches!(hold, Hold::Both | Hold::Pole);
        let at = |x: f32, y: f32, z: f32| main + level * (v3(x * side, y, -z) * arm);
        // where the tip looks and where the edge does, the first number away from the body's middle
        let turn = |tip: [f32; 3], edge: [f32; 3]| level * blade(v3(tip[0] * side, tip[1], -tip[2]), v3(edge[0] * side, edge[1], -edge[2]));
        let spot = |p: Vec3, q: Quat, two: f32, body: [f32; 3]| Spot { p, q, two, body: [body[0], body[1] * side, body[2] * side], head: [0.0; 3] };
        // for thrusts: at somebody
        let toward = along(dir);
        let heavy = matches!(c, Class::Sledge | Class::Board | Class::Great | Class::Mace);
        let own = d.view.is_some();
        // the prongs of a prod jump about when it is on
        let hum = if g.charge > 0.02 { rx((self.clock * 71.0).sin() * 0.5 * g.charge) * rz((self.clock * 57.0).cos() * 0.5 * g.charge) } else { Quat::IDENTITY };
        match what {
            Do::Swing(_) => {
                // (from guard to guard: `blow` has the rest)
                self.hand_spot(g, f, Do::Ready, side, main, level, arm, dir, d, running)
            }
            Do::Block => match hold {
                Hold::Pole => spot(at(-0.50, -0.10, 0.60), turn([-0.80, 0.58, 0.12], [0.3, 0.4, 0.9]), 1.0, [2.0, 10.0, 0.0]),
                Hold::Both => spot(at(-0.20, 0.02, 0.58), turn([-0.90, 0.36, 0.22], [0.0, 0.5, 0.9]), 1.0, [0.0, 10.0, 0.0]),
                _ => spot(at(-0.24, -0.02, 0.66), turn([-0.72, 0.66, 0.20], [0.1, 0.3, 0.9]), 0.0, [0.0, 8.0, 0.0]),
            },
            Do::Aim | Do::Charge | Do::Warn if hold == Hold::Pole => {
                // levelled at them, both hands
                let up = if what == Do::Warn { 13.0 } else { 3.0 };
                let back = if what == Do::Charge { 0.16 * g.charge } else { 0.0 };
                let p = if own { at(-0.20, -0.09, 0.78 - back) } else { at(-0.10, -0.50, 0.24 - back) };
                spot(p, toward * aimed(up, 0.0, 0.0) * rx(-90.0) * hum, 1.0, [6.0, 26.0, 0.0])
            }
            Do::Aim | Do::Charge | Do::Warn if hold == Hold::Lash => spot(at(0.30, 0.10, 0.20), turn([0.25, 0.60, -0.70], [0.0, 0.7, 0.7]), 0.0, [-4.0, 18.0, 0.0]),
            Do::Aim | Do::Charge | Do::Warn if hold == Hold::Both => spot(at(-0.24, 0.10, 0.34), turn([0.30, 0.86, -0.42], [0.0, 0.4, 0.9]), 1.0, [-2.0, 24.0, 0.0]),
            Do::Aim | Do::Charge | Do::Warn => {
                let up = if what == Do::Warn { 42.0 } else { 10.0 };
                spot(at(-0.12, -0.12, 0.80), toward * aimed(up, 0.0, 0.0) * rx(-90.0) * hum, 0.0, [2.0, -10.0, 0.0])
            }
            Do::Ready => match hold {
                Hold::Pole if own => spot(at(-0.15, -0.13, 0.70), toward * aimed(7.0, 7.0 * side, 0.0) * rx(-90.0) * hum, 1.0, [0.0; 3]),
                Hold::Pole => spot(at(-0.04, -0.66, 0.10), toward * aimed(11.0, 5.0 * side, 0.0) * rx(-90.0) * hum, 1.0, [6.0, 28.0, 0.0]),
                // (one's own: where one can see the head of it, or the flat of the blade)
                Hold::Both if own && heavy && c != Class::Great => spot(at(-0.05, -0.12, 0.78), turn([-0.16, 0.86, 0.34], [-0.3, -0.3, 0.9]), 1.0, [0.0; 3]),
                Hold::Both if own => spot(at(-0.14, -0.12, 0.80), turn([-0.34, 0.80, 0.46], [-0.75, -0.40, 0.45]), 1.0, [0.0; 3]),
                Hold::Both if heavy && c != Class::Great => spot(at(-0.20, -0.10, 0.34), turn([0.26, 0.82, -0.50], [0.0, 0.5, 0.9]), 1.0, [0.0, 24.0, 0.0]),
                Hold::Both => spot(at(-0.46, -0.48, 0.56), turn([-0.12, 0.80, 0.58], [0.0, -0.5, 0.8]), 1.0, [2.0, 14.0, 0.0]),
                Hold::Lash if own => spot(at(-0.08, -0.13, 0.80), turn([-0.30, 0.66, 0.60], [-0.4, -0.5, 0.7]), 0.0, [0.0; 3]),
                Hold::Lash => spot(at(0.10, -0.40, 0.34), turn([0.20, 0.40, 0.70], [0.0, -0.6, 0.8]), 0.0, [2.0, 12.0, 0.0]),
                _ if own => spot(at(-0.06, -0.12, 0.74), turn([-0.24, 0.88, 0.42], [-0.1, -0.4, 0.9]) * hum, 0.0, [0.0; 3]),
                _ => spot(at(-0.10, -0.42, 0.62), turn([-0.12, 0.72, 0.62], [0.0, -0.6, 0.7]) * hum, 0.0, [3.0, 14.0, 0.0]),
            },
            // ---- carried
            _ if own => match hold {
                Hold::Pole => spot(at(-0.06, -0.28, 0.62), turn([-0.34, 0.62, 0.72], [0.0, -0.6, 0.8]) * hum, 1.0, [0.0; 3]),
                Hold::Both => spot(at(-0.10, -0.26, 0.74), turn([-0.26, 0.86, 0.30], [-0.6, -0.4, 0.6]), 1.0, [0.0; 3]),
                _ => spot(at(0.02, -0.34, 0.72), turn([-0.20, 0.80, 0.52], [0.0, -0.5, 0.8]), 0.0, [0.0; 3]),
            },
            _ => match (hold, g.manner % 3) {
                // like a staff; over the shoulder; level, at the length of the arm
                (Hold::Pole, 0) if !running && c != Class::Stick => spot(at(0.20, -0.62, 0.34), turn([0.04, 1.0, 0.03], [0.0, 0.0, 1.0]), 0.0, [0.0; 3]),
                (Hold::Pole, 1) => spot(at(0.02, -0.58, 0.44), turn([0.05, 0.80, -0.60], [0.0, 0.6, 0.8]), 0.0, [0.0; 3]),
                (Hold::Pole, _) => spot(at(0.07, -0.98, 0.04), turn([-0.03, -0.20, 0.98], [0.0, -1.0, -0.2]) * hum, 0.0, [0.0; 3]),
                // on the shoulder, the haft in one hand
                (Hold::Both, _) if heavy => spot(at(0.02, -0.52, 0.50), turn([0.04, 0.68, -0.74], [0.0, 0.74, 0.68]), 0.0, [0.0; 3]),
                (Hold::Both, _) => spot(at(0.06, -0.97, 0.06), turn([-0.05, -0.62, -0.78], [0.0, -0.78, 0.62]), 0.0, [0.0; 3]),
                (Hold::Lash, _) => spot(at(0.07, -0.97, 0.06), turn([0.0, -0.50, 0.86], [0.0, -0.86, -0.5]), 0.0, [0.0; 3]),
                (_, 1) if f.long() > 0.5 => spot(at(0.02, -0.48, 0.52), turn([0.10, 0.62, -0.78], [0.0, 0.78, 0.62]), 0.0, [0.0; 3]),
                _ => spot(at(0.06, -0.98, 0.06), turn([-0.06, -0.72, 0.68], [0.0, -0.68, -0.72]), 0.0, [0.0; 3]),
            },
        }
        .with_two(two)
    }

    /// A blow, from guard to guard.
    fn blow(&self, g: &Grasp, n: u8, u: f32, guard: Spot, fr: &Frames, d: &Drive, local: &dyn Fn(Vec3) -> Vec3) -> Spot {
        let c = g.piece.class;
        let two = matches!(c.hold(), Hold::Both | Hold::Pole | Hold::Shoulder | Hold::Hip);
        let ways = c.swings();
        let s = ways[n as usize % ways.len()];
        let side = if g.left { -1.0f32 } else { 1.0 };
        let arm = self.arm_len(side);
        let main = match d.view { Some(v) => v.eye + v3(side * 7.6, -5.4, 1.5), None => fr.pos(if side > 0.0 { B::UArmR } else { B::UArmL }) };
        // toward whoever it is for
        let dir = match (d.view, g.at.map(local)) {
            (Some(_), _) | (_, None) => Vec3::NEG_Z,
            (None, Some(t)) => { let v = (t - main).normalize_or(Vec3::NEG_Z); v3(v.x.clamp(-0.7, 0.7), v.y.clamp(-0.6, 0.5), -0.75).normalize() }
        };
        let way = along(dir);
        let gun = c.flies();
        let own = d.view.is_some();
        let one = |b: &Beat| {
            // (one's own fists never go behind one's own eyes)
            let far = if own { 0.30 + 0.74 * b.1[2] } else { b.1[2] };
            let p = main + way * (v3(b.1[0] * side, b.1[1], -far) * arm);
            let tip = way * v3(b.2[0] * side, b.2[1], -b.2[2]);
            let edge = way * v3(b.3[0] * side, b.3[1], -b.3[2]);
            // (of a gun it is the butt that lands: the bore looks where the tip would)
            let q = if gun { blade(tip, edge) * rx(90.0) } else { blade(tip, edge) };
            Spot { p, q, two: two as i32 as f32, body: [b.4[0], b.4[1] * side, b.4[2] * side], head: [0.0; 3] }
        };
        let v = beats(s, two);
        let mut last = (0.0, guard);
        for (i, b) in v.iter().enumerate() {
            let here = one(b);
            if u < b.0 {
                let k = (u - last.0) / (b.0 - last.0);
                // drawn back slowly, let go all at once
                let k = match i { 0 => ease(k), 1 => k * k, _ => 1.0 - (1.0 - k) * (1.0 - k) };
                return last.1.lerp(here, k);
            }
            last = (b.0, here);
        }
        last.1.lerp(guard, ease((u - last.0) / (1.0 - last.0)))
    }

    fn eye_in(&self, fr: &Frames) -> Vec3 {
        let hh = self.shape.head_h / 13.0;
        fr.0[B::Head.i()].transform_point3(v3(0.0, 3.6 * hh - 0.5 * self.shape.s, -self.shape.head_d * 0.5))
    }

    /// Weapon, then hands. Everything else about the pose is settled by now.
    pub(super) fn wield(&mut self, pose: &mut Pose, fr: &mut Frames, dt: f32, d: &Drive, local: &dyn Fn(Vec3) -> Vec3) {
        let Some(g) = d.arm else {
            self.let_go(dt);
            return;
        };
        let Some(f) = self.arms.frame.clone() else { return };
        let mut st = std::mem::take(&mut self.arms);
        let (t, u) = (st.t, if g.of > 0.0 { (st.t / g.of).clamp(0.0, 1.0) } else { 0.0 });
        let c = g.piece.class;
        let bow = c.hold() == Hold::Bow;
        let mut m = Moment::default();
        let ready = |a: &Animator, what: Do| a.spot(g, &f, what, fr, d, local);
        let mut half = 0.09;
        // ---- where it ought to be
        let mut now = match g.what {
            Do::Swing(n) => {
                half = 0.012;
                self.blow(g, n, u, ready(self, Do::Ready), fr, d, local)
            }
            Do::Fire => {
                half = 0.05;
                m = f.works.firing(st.since);
                ready(self, Do::Aim)
            }
            Do::Load => {
                let r = f.works.loading(g.need.max(1));
                m = r.at(t * r.secs() / if g.of > 0.0 { g.of } else { r.secs() });
                half = 0.05;
                ready(self, if d.view.is_some() || g.at.is_none() { Do::Ready } else { Do::Aim }).lerp(ready(self, Do::Load), ease(m.work))
            }
            Do::Clear => {
                m = f.works.clearing(u);
                ready(self, Do::Ready).lerp(ready(self, Do::Load), ease(m.work))
            }
            Do::Admire => {
                m = f.works.admired(t);
                ready(self, Do::Carry).lerp(ready(self, Do::Admire), m.work)
            }
            Do::Puzzle => {
                m = f.works.puzzled(t, g.manner as f32 / 255.0);
                ready(self, Do::Carry).lerp(ready(self, Do::Puzzle), m.work)
            }
            Do::Draw | Do::Stow => {
                half = 0.03;
                let k = if g.what == Do::Draw { u } else { 1.0 - u };
                let out = ready(self, if g.what == Do::Draw { Do::Ready } else { Do::Carry });
                self.unslung(&f, fr, d, k, out)
            }
            Do::Charge => {
                half = 0.05;
                m = f.works.drawn(g.charge);
                ready(self, if bow { Do::Aim } else { Do::Charge })
            }
            w => {
                half = match w { Do::Aim => 0.075, Do::Block => 0.05, _ => 0.13 };
                if bow && w != Do::Carry {
                    m = f.works.drawn(g.charge);
                }
                ready(self, w)
            }
        };
        if f.works.action == Action::Spin {
            m.shares.set(Bone::Spin, st.turn, 0.0);
        }
        if g.charge > 0.0 {
            m.shares.both(Bone::Coil, g.charge);
        }
        if bow && g.what == Do::Load {
            // the arrow is drawn from behind the shoulder and laid on; the bow stays where it is
            now = ready(self, Do::Ready);
        }
        // stood on its butt, or on its nose
        if m.post.abs() > 0.01 {
            let up = m.post > 0.0;
            let end = if up { f.at.butt.map_or(f.hi.z, |b| b.z) } else { -f.lo.z } * TEXEL;
            let arm = self.arm_len(if g.left != bow { -1.0 } else { 1.0 });
            let x = fr.pos(B::UArmR).x * 0.35;
            let post = match d.view {
                Some(v) => Spot { p: v.eye + v3(3.0, -13.5, -13.0), q: aimed(if up { 78.0 } else { -70.0 }, 10.0, 0.0), ..now },
                None => Spot { p: v3(x, end, -arm * 0.62), q: aimed(if up { 82.0 } else { -84.0 }, 6.0, 0.0), body: [if up { 8.0 } else { 34.0 }, 0.0, 0.0], head: [14.0, 0.0, 0.0], ..now },
            };
            now = now.lerp(post, m.post.abs());
        }
        // ---- smoothly there from where it was
        if st.fresh {
            st.fresh = false;
            (st.p, st.q) = (Follow::at(now.p), now.q);
            st.on = [Follow::at(0.0), Follow::at(if d.view.is_some() { 1.0 } else { 0.4 })];
        }
        let p = st.p.to(now.p, half, dt);
        st.q = st.q.slerp(now.q, 1.0 - (-dt / (half * 1.44)).exp());
        st.body.to(Vec3::from(now.body), if matches!(g.what, Do::Swing(_)) { 0.03 } else { 0.11 }, dt);
        st.head.to(Vec3::from(now.head), 0.10, dt);
        st.aim.to((g.what == Do::Aim || g.what == Do::Fire) as i32 as f32, 0.08, dt);
        // what the mechanism wants of it on top of that is not smoothed: a kick is a kick
        let mut q = st.q * aimed(m.tip[0], m.tip[1], m.tip[2]);
        let mut p = p + st.q * (v3(m.push[0], m.push[1], m.push[2]) * TEXEL);
        if let Some(v) = d.view {
            // it is a moment behind the eyes, and goes with the step
            let lag = st.lag.to(v3(v.turn[0], v.turn[1], 0.0).clamp_length_max(420.0) * (1.0 - 0.6 * v.sight), 0.07, dt);
            q = aimed(-lag.y * 0.012, -lag.x * 0.014, -lag.x * 0.010) * q;
            p += v3(lag.x * 0.0045, -lag.y * 0.004, 0.0);
        }
        // whatever strikes them strikes what they hold (`reel`)
        let (shove, turn) = self.weapon_jolt();
        (p, q) = (p + shove * self.arm_len(if g.left != bow { -1.0 } else { 1.0 }), turn * q);
        // ---- the hands
        let main = if g.left != bow { 0usize } else { 1 };
        let other = 1 - main;
        let share = |b: Bone| m.shares.of(b);
        let to = |b: Bone, x: Vec3| f.moved(b, &share).transform_point3(x);
        let mut shown_mag = None;
        let mut cargo = [None, None];
        let fists = |me: &Animator, fr: &Frames, r: Reach, right: bool, home: Option<(Vec3, Quat)>, p: Vec3, q: Quat| -> Option<(Vec3, Quat, f32)> {
            let one = |w: Where| if w == Where::Home { home } else { me.place(w, right, &f, p, q, &to, fr, d, bow) };
            match (one(r.from), one(r.to)) {
                (Some(a), Some(b)) => Some((a.0.lerp(b.0, r.k), a.1.slerp(b.1, r.k), 1.0)),
                (Some(a), None) => Some((a.0, a.1, 1.0 - r.k)),
                (None, Some(b)) => Some((b.0, b.1, r.k)),
                _ => None,
            }
        };
        let stood = c.action() == Action::Hand;
        // (what is itself as thick as a hand is taken from outside: `Points::palm`)
        let palm = f.at.palm * TEXEL;
        let fist = |p: Vec3, q: Quat| (p + q * v3(if main == 1 { palm.x } else { -palm.x }, palm.y, palm.z), q * rx(if stood { 90.0 } else { 90.0 - f.at.rake }));
        let hands = [m.left, m.right];
        // (`left` and `right` in `mech` are the hand that is free and the hand that has the grip)
        let (mr, or) = if main == 1 { (hands[1], hands[0]) } else { (hands[0], hands[1]) };
        let hold = mr.from == Where::Home && mr.to == Where::Home;
        let on = |st: &mut Wielding, i: usize, want: f32, dt: f32| st.on[i].to(want, 0.06, dt).clamp(0.0, 1.0);
        let side = |i: usize| if i == 1 { 1.0f32 } else { -1.0 };
        // the one that has the grip; and the weapon goes where that hand can go
        let reachable = d.hurt[2 + main] < 0.97;
        if let Some((a, r, w)) = fists(self, fr, mr, main == 1, Some(fist(p, q)), p, q) {
            let k = on(&mut st, main, if reachable { w } else { 0.0 }, dt);
            let (short, slip) = self.take(pose, fr, side(main), a, r, k, self.elbow(c, g.what, true, side(main), fr), d.view.is_some());
            st.slip[main] = slip;
            closes_round(&f.at, pose, side(main), k).into_iter().for_each(|b| fr.one(&self.rest, pose, b.i()));
            if hold && k > 0.6 {
                p += short;
            }
        }
        let home = self.second(&f, p, q, &to, fr, other == 1, bow, m.shares.of(Bone::Pump).1);
        let need = now.two.max((m.work > 0.05 || m.post.abs() > 0.05) as i32 as f32);
        let free = matches!((or.from, or.to), (Where::Home, Where::Home));
        if let Some((a, r, w)) = fists(self, fr, or, other == 1, home, p, q) {
            let k = on(&mut st, other, if d.hurt[2 + other] > 0.85 { 0.0 } else if free { w * need } else { w }, dt);
            st.slip[other] = if k > 0.01 { self.take(pose, fr, side(other), a, r, k, self.elbow(c, g.what, false, side(other), fr), d.view.is_some()).1 } else { Vec3::ZERO };
        } else {
            on(&mut st, other, 0.0, dt);
            st.slip[other] = Vec3::ZERO;
        }
        // ---- what is in them besides
        for i in 0..2 {
            let which = if main == 1 { i } else { 1 - i };
            let Some(what) = m.cargo[which] else { continue };
            let hand = fr.0[if i == 1 { B::HandR } else { B::HandL }.i()] * Affine3A::from_translation(v3(0.0, -self.hand_len(i == 1) * 0.45, 0.0));
            // thumb up, as a weapon's grip lies in it
            let at = hand * Affine3A::from_quat(rx(-90.0));
            if matches!(what, Cargo::Mag | Cargo::Empty) && m.mag == Kept::Hand || what == Cargo::Empty {
                let hold = f.at.mag.unwrap_or_default();
                shown_mag = Some(at * Affine3A::from_scale(Vec3::splat(TEXEL)) * Affine3A::from_translation(-hold));
            }
            cargo[i] = Some((what, at));
        }
        let at = Affine3A::from_scale_rotation_translation(Vec3::splat(TEXEL), q, p);
        // whatever dangles from it hangs, and is always a little late
        if let Some(j) = f.joints.iter().find(|j| j.bone == Bone::Charm && j.turn.abs() > 1.0) {
            let here = p + q * (j.pivot * TEXEL);
            let step = dt.max(1e-3);
            let (was, v, a, w) = st.hung;
            let speed = if (here - was).length() > 40.0 { Vec3::ZERO } else { (here - was) / step };
            let pull = Vec3::NEG_Y * 314.0 - ((speed - v) / step).clamp_length_max(1100.0) * 0.6;
            let x = j.axis.normalize_or(Vec3::X);
            let l = q.inverse() * pull;
            let want = x.dot(Vec3::NEG_Y.cross(l)).atan2(Vec3::NEG_Y.dot(l)).to_degrees().clamp(-j.turn.abs(), j.turn.abs());
            // (in small steps: it is a quick little thing)
            let (mut a, mut w) = (a, w);
            let k = (dt.min(0.1) / 0.008).ceil().max(1.0);
            for _ in 0..k as usize {
                w += ((want - a) * 190.0 - w * 5.0) * dt.min(0.1) / k;
                a += w * dt.min(0.1) / k;
            }
            st.hung = (here, v.lerp(speed, 0.6), a.clamp(-130.0, 130.0), w.clamp(-2500.0, 2500.0));
            m.shares.set(Bone::Charm, (a / j.turn).clamp(-1.0, 1.0), 0.0);
            m.shares.set(Bone::Cover, (a / j.turn).clamp(-1.0, 1.0), 0.0);
        }
        // the lid of whoever has been made into it
        if let Some((b, k)) = g.hers.lid_of(g) {
            m.shares.both(b, k);
        }
        // and a lash, while it is out
        let lash = match g.what {
            Do::Swing(n) if c == Class::Whip => {
                let ways = c.swings();
                let root = at.transform_point3(f.at.edge.map_or(v3(0.0, 8.0, 0.0), |e| e[0]));
                let to = match (d.view, g.at.map(local)) { (None, Some(t)) if (t - root).length() > 8.0 => (t - root).normalize(), (Some(v), _) => (v.eye + v3(0.0, -2.0, -60.0) - root).normalize_or(Vec3::NEG_Z), _ => v3(0.0, -0.08, -1.0).normalize() };
                let aside = to.cross(Vec3::Y).normalize_or(Vec3::X) * if g.left { -1.0 } else { 1.0 };
                let over = if ways[n as usize % ways.len()] == Swing::Across { (aside + Vec3::Y * 0.25).normalize() } else { (Vec3::Y + aside * 0.2).normalize() };
                rolled(u, root, to, over, (f.weapon.reach - 0.7).max(1.2) * 32.0)
            }
            _ => None,
        };
        st.shown = Some(Shown { hers: g.hers, lash, piece: g.piece, at, shares: m.shares, mag: m.mag, mag_at: shown_mag.filter(|_| m.mag == Kept::Hand), cargo, charge: g.charge, heat: g.heat, blood: g.blood, load: g.load, what: g.what, shots: g.shots });
        self.arms = st;
    }

    /// Nothing in the hands any more: the back straightens again.
    fn let_go(&mut self, dt: f32) {
        let st = &mut self.arms;
        st.shown = None;
        st.fresh = true;
        st.slip = [Vec3::ZERO; 2];
        st.body.to(Vec3::ZERO, 0.14, dt);
        st.head.to(Vec3::ZERO, 0.14, dt);
        for o in &mut st.on {
            o.to(0.0, 0.06, dt);
        }
    }

    /// Coming out of wherever it hangs: `k` 0 there .. 1 where it is wanted.
    fn unslung(&self, f: &Frame, fr: &Frames, d: &Drive, k: f32, out: Spot) -> Spot {
        if let Some(v) = d.view {
            // from out of the picture, on the side it hangs on
            let low = matches!(f.weapon.piece.class.hold(), Hold::Pistol | Hold::Fist | Hold::Lash);
            let from = Spot { p: v.eye + if low { v3(7.5, -15.0, -5.0) } else { v3(12.0, 5.0, 2.0) }, q: if low { aimed(-70.0, 10.0, 0.0) } else { aimed(70.0, -30.0, 30.0) } * if f.weapon.piece.class.flies() { Quat::IDENTITY } else { rx(-60.0) }, ..out };
            return from.lerp(out, ease(k));
        }
        let (b, at) = stowed(&self.shape, &self.rest, f, false);
        let (_, q, p) = (fr.0[b.i()] * at).to_scale_rotation_translation();
        let there = Spot { p, q, two: 0.0, body: [0.0, -14.0, 0.0], head: [4.0, 0.0, 0.0] };
        // the hand goes to it first; then it comes, past the hip or over the shoulder
        let k = ((k - 0.38) / 0.62).clamp(0.0, 1.0);
        let mut m = there.lerp(out, ease(k));
        let bulge = (k * std::f32::consts::PI).sin();
        m.p += if b == B::Pelvis { v3(1.6 * p.x.signum(), 0.6, -1.2) } else { v3(4.6, 3.4, 1.0) } * bulge * self.shape.s;
        m
    }

    /// Where the hand that does not have the grip belongs.
    #[allow(clippy::too_many_arguments)]
    fn second(&self, f: &Frame, p: Vec3, q: Quat, to: &dyn Fn(Bone, Vec3) -> Vec3, fr: &Frames, right: bool, bow: bool, pumped: f32) -> Option<(Vec3, Quat)> {
        let side = if right { 1.0f32 } else { -1.0 };
        let c = f.weapon.piece.class;
        let model = |x: Vec3| p + q * (x * TEXEL);
        if bow {
            // two fingers on the string
            let at = model(to(Bone::StringU, f.at.bolt.or(f.at.gate).unwrap_or(v3(0.0, 0.0, 9.0))));
            return Some((at, self.facing(q * Vec3::NEG_Z, q * v3(side * 0.2, 0.0, 1.0), side)));
        }
        let thick = self.shape.s * 1.35;
        let Some((at, palm)) = f.at.fore else {
            // round the fingers of the first
            if !matches!(c.hold(), Hold::Pistol) {
                return None;
            }
            let turn = q * rx(-f.at.rake);
            // (and where there is another hand between the two, on the far side of that)
            let at = p + turn * v3(side * (0.95 * self.shape.s).max(f.at.palm.x * TEXEL), -0.5 * self.shape.s, -0.55 * self.shape.s);
            return Some((at, self.facing(turn * v3(-side * 0.30, -0.16, -0.94), turn * v3(-side, -0.10, -0.12), side)));
        };
        let at = if pumped != 0.0 { to(Bone::Pump, at) } else { at };
        // no further out than the arm goes: a hand slides along a fore-end, or a haft
        let sh = fr.pos(if right { B::UArmR } else { B::UArmL });
        let arm = self.arm_len(side) * 1.04;
        let mut point = model(at);
        if matches!(palm, Palm::Under | Palm::Shaft) {
            for _ in 0..3 {
                let over = (point - sh).length() - arm;
                if over <= 0.0 {
                    break;
                }
                let back = (p - point).normalize_or_zero();
                let left = (p - point).length();
                // (not into the other hand)
                point += back * over.min((left - 4.4 * self.shape.s).max(0.0));
            }
        }
        let stood = c.action() == Action::Hand;
        Some(match palm {
            Palm::Under => (point - q * Vec3::Y * thick * 0.75, self.facing(q * v3(-side * 0.72, 0.18, -0.67), q * Vec3::Y, side)),
            Palm::Upright => (point, q * rx(90.0)),
            Palm::Over => (point + q * v3(side * thick * 0.5, 0.0, 0.0), self.facing(q * v3(-side * 0.35, -0.10, -0.93), q * v3(-side, 0.0, -0.1), side)),
            Palm::Top => (point, self.round(q * Vec3::NEG_Z, Vec3::NEG_Y)),
            Palm::Shaft => {
                let axis = q * if stood { Vec3::Y } else { Vec3::NEG_Z };
                let elbow = fr.pos(if right { B::FArmR } else { B::FArmL });
                (point, self.round(axis, point - (sh + elbow) * 0.5))
            }
        })
    }

    /// A hand whose fingers point along `fingers` and whose palm looks along `palm`.
    fn facing(&self, fingers: Vec3, palm: Vec3, side: f32) -> Quat {
        let y = -fingers.normalize_or(Vec3::NEG_Y);
        let x = palm * -side;
        let x = (x - y * x.dot(y)).normalize_or(Vec3::X);
        Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
    }
    /// A fist closed round something that runs along `axis`, the thumb that way, and the back of the hand as nearly
    /// as may be in line with a forearm that points along `arm`.
    fn round(&self, axis: Vec3, arm: Vec3) -> Quat {
        let z = -axis.normalize_or(Vec3::Y);
        let y = -(arm - z * arm.dot(z)).normalize_or(Vec3::NEG_Y);
        Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z))
    }

    /// Any other place a hand is sent to.
    #[allow(clippy::too_many_arguments)]
    fn place(&self, w: Where, right: bool, f: &Frame, p: Vec3, q: Quat, to: &dyn Fn(Bone, Vec3) -> Vec3, fr: &Frames, d: &Drive, bow: bool) -> Option<(Vec3, Quat)> {
        let side = if right { 1.0f32 } else { -1.0 };
        let s = &self.shape;
        let k = s.s;
        let at = &f.at;
        let model = |x: Vec3| p + q * (x * TEXEL);
        let mid = v3(0.0, (f.lo.y + f.hi.y) * 0.25, (at.muzzle.z * 0.25).min(-3.0));
        let on = |b: B, x: Vec3| fr.0[b.i()].transform_point3(x - self.rest.at(b));
        // palm toward the weapon, from its own side
        let from = |x: Vec3, palm: Vec3, fingers: Vec3| (x, self.facing(q * fingers, q * palm, side));
        Some(match w {
            Where::Home => return None,
            Where::Mag | Where::Well => {
                let m = at.mag.unwrap_or(v3(0.0, f.lo.y, 0.0));
                let x = model(if w == Where::Mag { to(Bone::Mag, m) } else { m });
                let (h, r) = (x - q * Vec3::Y * 0.5 * k, self.facing(q * v3(-side * 0.25, 0.55, -0.80), q * v3(-side * 0.35, 0.90, 0.25), side));
                (h, r)
            }
            Where::Pouch => match d.view {
                Some(v) => (v.eye + v3(side * 5.0, -17.0, -5.0), aimed(-60.0, 0.0, 0.0)),
                None => {
                    let r = s.torso(12.6);
                    (on(B::Pelvis, v3(side * r.hw * 0.74, r.y, r.cz - r.hf - 1.0 * k)), self.facing(v3(side * 0.10, -0.92, -0.36), v3(0.0, -0.3, 0.95), side))
                }
            },
            Where::Quiver => match d.view {
                Some(v) => (v.eye + v3(side * 9.0, 2.5, 3.0), self.facing(v3(0.0, 0.2, 1.0), v3(-side, 0.0, 0.0), side)),
                None => {
                    let r = s.torso(1.5);
                    (on(B::Chest, v3(side * s.arm_at(side).x * 0.62, r.y + 3.4 * k, r.cz + r.hb + 1.6 * k)), self.facing(v3(-side * 0.2, -0.75, 0.62), v3(-side * 0.4, 0.0, -0.9), side))
                }
            },
            Where::Bolt => {
                let b = at.bolt.unwrap_or(v3(side * 1.5, at.eye.y * 0.7, 3.0));
                let x = model(to(Bone::Bolt, b));
                // a slide is taken from above, a handle from its own side
                if f.works.action == Action::Slide { (x + q * v3(0.0, 0.9 * k, 0.0), self.facing(q * v3(-side * 0.92, 0.0, -0.38), q * Vec3::NEG_Y, side)) } else { from(x + q * v3(side * 0.6 * k, 0.0, 0.0), v3(-side, -0.25, 0.0), v3(-side * 0.30, 0.20, -0.93)) }
            }
            Where::Gate => {
                let g = at.gate.or(at.eject).unwrap_or(mid);
                let g = if matches!(f.works.action, Action::Wheel) { to(Bone::Cylinder, to(Bone::Crane, g)) } else { g };
                let below = g.y < 0.0 || matches!(f.works.action, Action::Pump);
                let x = model(g);
                if below { (x - q * Vec3::Y * 0.8 * k, self.facing(q * v3(-side * 0.3, 0.5, -0.8), q * Vec3::Y, side)) } else { (x + q * v3(side * 0.4, 1.0, 0.4) * k, self.facing(q * v3(-side * 0.35, -0.65, -0.68), q * v3(-side * 0.6, -0.5, -0.3), side)) }
            }
            Where::Hammer => from(model(at.hammer.unwrap_or(v3(0.0, at.eye.y, 3.0))) + q * v3(0.0, 0.8, 0.5) * k, v3(-side * 0.3, -0.9, 0.0), v3(-side * 0.2, -0.3, -0.93)),
            Where::Ram => (model(to(Bone::Ram, at.ram.unwrap_or(at.muzzle))), self.round(q * Vec3::NEG_Z, p - fr.pos(if right { B::UArmR } else { B::UArmL }))),
            Where::Muzzle => from(model(at.muzzle + v3(0.0, 0.0, -2.4)), v3(-side * 0.4, -0.2, 0.9), v3(-side * 0.5, 0.0, 0.85)),
            Where::Pump => return self.second(f, p, q, to, fr, right, bow, 1.0),
            Where::Lever => { let x = model(to(Bone::Lever, Vec3::ZERO)); (x, q * rx(90.0 - at.rake)) }
            Where::Crank => from(model(to(Bone::Crank, at.bolt.unwrap_or(v3(side * 2.5, 1.0, 1.0)))) + q * v3(side * 0.8, 0.0, 0.0) * k, v3(-side, 0.0, 0.0), v3(0.0, -0.2, -0.98)),
            Where::String => {
                if bow {
                    return self.second(f, p, q, to, fr, right, true, 0.0);
                }
                // a crossbow: both hands, one either side of the stock
                let n = at.gate.unwrap_or(v3(0.0, 2.0, -6.0));
                (model(to(Bone::StringU, n) + v3(side * 3.0, 0.4, 0.0)), self.facing(q * v3(0.0, 0.1, -1.0), q * Vec3::NEG_Y, side))
            }
            Where::Wheel => from(model(at.gate.unwrap_or(mid)) + q * v3(side * 0.9, 0.0, 0.0) * k, v3(-side, 0.2, 0.0), v3(0.0, 0.2, -0.98)),
            Where::Side => from(model(mid) + q * v3(side * 1.7, 0.0, 0.0) * k, v3(-side, 0.0, 0.0), v3(0.0, 0.25, -0.97)),
            Where::Loose => return None,
        })
    }

    /// Which way the elbow goes.
    fn elbow(&self, c: Class, what: Do, main: bool, side: f32, fr: &Frames) -> Vec3 {
        let ch = fr.rot(B::Chest);
        ch * match (c.hold(), what, main) {
            (Hold::Shoulder, Do::Aim | Do::Fire, true) => v3(side * 0.90, -0.55, 0.35),
            (Hold::Shoulder, _, false) => v3(side * 0.30, -1.0, 0.10),
            (Hold::Pistol, Do::Aim | Do::Fire, _) => v3(side * 0.60, -0.80, 0.10),
            (Hold::Bow, _, false) => v3(side * 0.85, 0.30, 0.75),
            (_, Do::Swing(_), _) => v3(side * 0.85, -0.45, 0.35),
            (_, _, true) => v3(side * 0.62, -0.55, 0.62),
            _ => v3(side * 0.70, -0.80, 0.20),
        }
    }

    /// Take hold of something: the middle of the fist at `p`, the hand turned as `h`. Returns by how much the arm
    /// fell short of it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn take(&self, pose: &mut Pose, fr: &mut Frames, side: f32, p: Vec3, h: Quat, w: f32, bend: Vec3, own: bool) -> (Vec3, Vec3) {
        let [cl, ua, fa, ha, fi, tb] = B::arm(side);
        let ru = self.rest.at(fa) - self.rest.at(ua);
        let rl = self.rest.at(ha) - self.rest.at(fa);
        let wrist = p + h * Vec3::Y * self.hand_len(side > 0.0) * 0.45;
        let long = (ru.length() + rl.length()) * 0.985;
        // a shoulder comes forward for something just out of reach
        let mut sh = fr.pos(ua);
        let short = (wrist - sh).length() - long;
        if short > 0.0 && !own {
            let root = fr.pos(cl);
            let (a, b) = ((sh - root).normalize_or(Vec3::X), (wrist - root).normalize_or(Vec3::NEG_Z));
            let most = (short / (sh - root).length().max(1.0)).clamp(0.0, 0.44) * w;
            let turn = clamp_rot(Quat::from_rotation_arc(a, b), most);
            let par = fr.rot(PARENT[cl.i()]);
            pose.rot[cl.i()] = par.inverse() * turn * par * pose.rot[cl.i()];
            for b in [cl, ua, fa, ha, fi, tb] {
                fr.one(&self.rest, pose, b.i());
            }
            sh = fr.pos(ua);
        }
        // (one's own shoulders are out of the picture, and may be where they like)
        let slip = if own { (wrist - sh).normalize_or_zero() * ((wrist - sh).length() - long * 0.93).max(0.0) } else { Vec3::ZERO };
        let l = limb(sh + slip, wrist, bend, ru, rl, false);
        let clav = fr.rot(PARENT[ua.i()]);
        let to = |a: &mut Quat, b: Quat| *a = a.slerp(b, w);
        to(&mut pose.rot[ua.i()], clav.inverse() * l.upper);
        // the forearm supplies most of the twist, the wrist the rest
        let rel = l.lower.inverse() * h;
        let twist = Quat::from_xyzw(0.0, rel.y, 0.0, rel.w).normalize();
        let tw = clamp_rot(Quat::IDENTITY.slerp(twist, 0.6), 1.6);
        to(&mut pose.rot[fa.i()], l.upper.inverse() * l.lower * tw);
        to(&mut pose.rot[ha.i()], clamp_rot(tw.inverse() * rel, 1.45));
        // no fingers on a weapon: the hand is one block, and what it holds goes through the middle of it
        to(&mut pose.rot[fi.i()], Quat::IDENTITY);
        to(&mut pose.rot[tb.i()], Quat::IDENTITY);
        for b in [ua, fa, ha, fi, tb] {
            fr.one(&self.rest, pose, b.i());
        }
        if own && slip != Vec3::ZERO {
            for b in [ua, fa, ha, fi, tb] {
                fr.0[b.i()].translation += glam::Vec3A::from(slip * w);
            }
        }
        (l.end - wrist, slip * w)
    }

    /// After everything has been solved once more: one's own arms are put where they were, and the thumb of a hand that
    /// holds a weapon goes into the block that the hand is.
    pub(super) fn close_fists(&mut self) {
        for i in 0..2 {
            // (a hand that has been called away to where it hurts is not closed round anything)
            let here = 1.0 - self.reels.taken(i);
            let w = self.arms.on[i].x.clamp(0.0, 1.0) * here;
            if w < 0.02 {
                continue;
            }
            let [_, ua, fa, ha, fi, tb] = B::arm(if i == 1 { 1.0 } else { -1.0 });
            let slip = glam::Vec3A::from(self.arms.slip[i]) * here;
            for b in [ua, fa, ha, fi, tb] {
                self.frames.0[b.i()].translation += slip;
            }
            // (round another hand a thumb is a thumb)
            if self.arms.shown.as_ref().is_some_and(|s| s.piece.wrought != 0 && s.piece.frame().at.palm.x > 0.0) {
                continue;
            }
            let mid = self.rest.at(ha) + v3(0.0, -self.hand_len(i == 1) * 0.25, 0.0);
            let small = Affine3A::from_translation(mid) * Affine3A::from_scale(Vec3::splat((1.0 - w).max(1e-3))) * Affine3A::from_translation(-mid);
            // (everything the thumb moves is drawn in toward the middle of the hand)
            let hand = self.frames.skin(&self.rest, ha.i());
            let own = self.frames.skin(&self.rest, tb.i());
            let at = if w > 0.98 { hand * small } else { own * small };
            self.frames.0[tb.i()] = at * Affine3A::from_translation(self.rest.at(tb));
        }
    }

    /// Where the weapon in the hand is, for whoever draws it; and the last thing known of it.
    pub fn weapon(&self) -> Option<&Shown> {
        self.arms.shown.as_ref()
    }
}

impl Spot {
    fn with_two(mut self, two: bool) -> Spot {
        if !two {
            self.two = 0.0;
        }
        self
    }
}
