//! What comes out of a press: the same android, as large as a stool.
//!
//! Nothing is made up for it. It is folded up out of its own parts, in its own paint, and whoever knew it can see who it was. If the head was in it and
//! came through, there is somebody in there, and one side of it is a face.
//!
//! How it is done: every part is laid against the walls first, as things are packed that have to go into too small a case, the trunk in the middle and
//! each limb bent wherever it has to be (`WAYS`, `packed`). Then the walls shut: whatever stands out is flat against them, whatever stood behind it is still
//! behind it, and no two things change places (`Walls::met`); and there are folds in it afterwards (`Walls::bent`). Where one could see in between two parts
//! there is wire (`heart`), and some of that has come out (`wires`). What nobody could see from anywhere is left out (`seen`).

use super::kit::{self, Dab};
use super::{misc, shell, Lump, Seat};
use crate::body::mesh::{Builder, V, W, WHITE};
use crate::body::paint::{HAIR, QUAD};
use crate::body::shape::Shape;
use crate::body::skeleton::{Rest, B};
use crate::color::{Canvas, Rgb};
use crate::life::tumble::{Block, Stone};
use crate::noise::{perlin3, tile_value};
use crate::rng::{hash01, splitmix, Rng};
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::f32::consts::{FRAC_PI_2, TAU};

/// In what sort of a press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum How {
    /// from six sides, one after another
    Cube,
    /// from above, on an anvil
    Slab,
    /// between two hands, or under a wheel: it is not square
    Crumple,
}

/// What was done to it, for whoever has to draw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Press {
    pub how: How,
    /// how long an edge of it is, texels: of a slab, how long an edge the cube would have
    pub edge: u8,
    pub seed: u16,
}
impl Press {
    /// So much of it: a cube of what has that many kilos.
    pub fn of(how: How, kilos: f32, seed: u32) -> Press {
        Press { how, edge: ((kilos / 900.0).cbrt() * 32.0).clamp(5.0, 26.0).round() as u8, seed: (seed ^ seed >> 16) as u16 }
    }
    /// Half of the box it fills, metres.
    pub fn half(&self) -> glam::Vec3 {
        let e = self.edge as f32 / 64.0;
        match self.how { How::Cube => glam::Vec3::splat(e), How::Slab => glam::Vec3::new(e * 2.6, e * 0.24, e * 1.6), How::Crumple => glam::Vec3::new(e * 1.25, e * 0.8, e * 1.05) }
    }
}

/// Somebody who has been through it, and is still there: what was pressed together with their head.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pressed {
    pub press: Press,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<Lump>,
    /// the head was left out of it: it is on top, by the end of its neck, and looks over the edge
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub out: bool,
}
impl Pressed {
    /// Where they look from, metres, from the middle of the underside of all of it. `head`: what is known of the head by itself (`Shape::only_head`).
    pub fn brow(&self, head: &Shape) -> Vec3 {
        if !self.out { return self.press.brow() }
        Vec3::new(0.0, self.press.half().y * 2.0 + (head.chin + head.head_h * 0.5) / 32.0, -(head.head_d * 0.5 - 0.3) / 32.0)
    }
    /// Changes when it has to be drawn again.
    pub fn key(&self) -> u64 {
        let p = &self.press;
        splitmix(self.with.map_or(5, |l| l.key()) ^ (self.out as u64) << 48 ^ (p.how as u64) << 40 ^ (p.edge as u64) << 32 ^ (p.seed as u64) << 16)
    }
}

/// For whoever has to put it somewhere. All of it is said from the middle of its underside, metres, with the box as it was when the walls opened: that is where
/// its place is taken to be (`Live::lie`), as that of a head is the end of its neck.
impl Press {
    /// How somebody lies in it, as they themselves have it, who thinks that they look to -z and that the top of them is up. In a cube they are right. On a slab they
    /// lie on their back.
    pub fn own(&self) -> Quat {
        if self.how == How::Slab { Quat::from_rotation_x(FRAC_PI_2) } else { Quat::IDENTITY }
    }
    /// Where they look out of it.
    pub fn brow(&self) -> Vec3 {
        let h = self.half();
        if self.how == How::Slab { Vec3::Y * h.y * 2.0 } else { Vec3::new(0.0, h.y * 1.12, -h.z) }
    }
    /// The same place, for whoever only knows where the middle of it is. (A machine says that of anything that is not a body or a head: `world::rig::Grip::at`.)
    pub fn under(&self, middle: &Affine3A) -> Affine3A {
        *middle * Affine3A::from_translation(Vec3::NEG_Y * self.half().y)
    }
    /// What it is when it is let go of: a box, and not a ball. It goes over from one side of it onto the next, once or twice, and stays there; it gives back next to
    /// nothing of a knock; and it sinks.
    pub fn stone(&self, mass: f32) -> Stone {
        let half = self.half();
        // (its edges are a good deal sharper than that. But the sharper they are, the more corners it has to be reckoned with)
        let round = half.min_element() * match self.how { How::Cube => 0.36, How::Slab => 1.0, How::Crumple => 0.5 };
        Stone::new(&[Block { mid: Vec3::Y * half.y, half, round }], Vec3::Y * half.y * 0.94, mass, 0.05, 0.30)
    }
}

// ------------------------------------------------------------------------------------------ what goes into it, and what comes out

/// Somebody as they stood, with everything on that goes into the press with them: what `form` has put together of them. Texels.
pub struct Whole<'a> {
    pub body: &'a Builder,
    pub face: &'a Builder,
    pub atlas: &'a Canvas,
    pub shape: &'a Shape,
    pub rest: &'a Rest,
    /// their face is to be in the front of it, or on top of a slab. (Nobody has seen to it which way up anybody else went in.)
    pub front: bool,
    /// and there is light in it
    pub lit: bool,
    /// the casting whose number is on the plate, by its seed; how much all of it weighs; and what they are painted: shell, second colour, trim, joints
    pub number: u32,
    pub kilos: f32,
    pub hues: [Rgb; 4],
}
/// And what has come of it: on the bone of the head, all of it, the middle of its underside at nought.
pub struct Squeezed {
    pub body: Builder,
    pub face: Builder,
    pub atlas: Canvas,
    /// how large the picture is, in the measure the corners have it in
    pub plan: Vec2,
}

/// What it is shut in: half of each edge of that, and half an edge of the cube it would have made. Texels.
#[derive(Clone, Copy)]
struct Case {
    how: How,
    half: Vec3,
    e: f32,
}

/// One face of it: the corners, where each of them is on the picture, and how light it is there.
#[derive(Clone, Copy)]
struct Bit {
    p: [Vec3; 4],
    uv: [Vec2; 4],
    c: [[f32; 3]; 4],
    /// it is painted on the square that lives
    live: bool,
    /// of a hand: 1 a finger, 2 the thumb
    digit: u8,
}
impl Bit {
    /// Something that is not a piece of anybody.
    fn new(p: [Vec3; 4], uv: [Vec2; 4]) -> Bit {
        Bit { p, uv, c: [[1.0; 3]; 4], live: false, digit: 0 }
    }
}
/// Where on the picture there is what one sees between two parts, what the wires are coloured from, and the plate: on a strip under the rest of it.
const NEST: Vec2 = Vec2::new(0.0, 256.0);
const CORDS: Vec2 = Vec2::new(66.0, 256.0);
const PLATE: Vec2 = Vec2::new(96.0, 256.0);

/// What a face of somebody is a piece of: 0 the trunk, 1 the head, and three to a limb, in the order of `Seat::LIMBS`.
fn piece(w: &W) -> usize {
    let b = w.0.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |b| b.0 as usize);
    if b == B::Head.i() || (B::Tail1.i()..=B::Ahoge.i()).contains(&b) {
        return 1;
    }
    for (i, s) in Seat::LIMBS.into_iter().enumerate() {
        let (v, last) = if s.arm() { let a = B::arm(s.side()); ([a[1].i(), a[2].i(), a[3].i()], a[5].i()) } else { let l = B::leg(s.side()); ([l[0].i(), l[1].i(), l[2].i()], l[3].i()) };
        if (v[0]..=last).contains(&b) {
            return 2 + i * 3 + if b >= v[2] { 2 } else { (b >= v[1]) as usize };
        }
    }
    0
}
/// Somebody in fourteen pieces, as `piece` counts them.
fn taken_apart(m: &Whole) -> Vec<Vec<Bit>> {
    let mut own: Vec<Vec<Bit>> = vec![vec![]; 14];
    for (b, live) in [(m.body, false), (m.face, true)] {
        for f in b.v.chunks_exact(4) {
            let on = |b: [B; 2]| f[0].w.0[0].1 > 0.5 && b.iter().any(|b| b.i() == f[0].w.0[0].0 as usize);
            let digit = if on([B::FingL, B::FingR]) { 1 } else if on([B::ThumbL, B::ThumbR]) { 2 } else { 0 };
            let c = |i: usize| [0, 1, 2].map(|k| f[i].c[k] as f32 / 255.0);
            own[if live { 1 } else { piece(&f[0].w) }].push(Bit { p: [f[0].p, f[1].p, f[2].p, f[3].p], uv: [f[0].uv, f[1].uv, f[2].uv, f[3].uv], c: [c(0), c(1), c(2), c(3)], live, digit });
        }
    }
    own
}

// ------------------------------------------------------------------------------------------ how they are packed

/// The walls of it: which way each looks, what is to the right on it, and what is up, for whoever stands before it. (Laid out flat: the right side, the
/// front, the left side, the back; the lid over the front, and the floor under it.)
const WALLS: [[Vec3; 3]; 6] = [
    [Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y],
    [Vec3::Z, Vec3::X, Vec3::Y],
    [Vec3::X, Vec3::NEG_Z, Vec3::Y],
    [Vec3::NEG_X, Vec3::Z, Vec3::Y],
    [Vec3::Y, Vec3::NEG_X, Vec3::Z],
    [Vec3::NEG_Y, Vec3::NEG_X, Vec3::NEG_Z],
];
const F: usize = 0;
const K: usize = 1;
const R: usize = 2;
const L: usize = 3;
const T: usize = 4;
const U: usize = 5;

/// A place on a wall: which, how far to the right, how far up; 1 is its edge.
type On = (usize, f32, f32);
fn at(o: On, deep: f32) -> Vec3 {
    let [n, u, v] = WALLS[o.0];
    n * deep + u * o.1 + v * o.2
}

/// How a limb is bent: where it begins, its two joints, and where it ends; on which wall each of the three pieces lies.
#[derive(Clone, Copy)]
struct Bend {
    p: [On; 4],
    on: [usize; 3],
    /// what one sees of a hand or a foot: its back and its sole, or its palm and its instep
    palm: bool,
    /// how far out it lies, 1 at the wall; and if it has that much room to fill, half as wide and half as thick as it is to be there
    deep: f32,
    fill: Option<[[f32; 2]; 3]>,
}
const fn bend(a: On, b: On, c: On, d: On, on: [usize; 3], palm: bool) -> Bend {
    Bend { p: [a, b, c, d], on, palm, deep: 0.84, fill: None }
}
/// Two arms, and two legs.
type Way = [Bend; 4];

/// Into a case as high as it is wide. There is a face in the front of it, and room for a hand or a foot beside that.
const WAYS: [Way; 7] = [
    // both hands before their face, as they had them when it shut
    [
        bend((L, 0.46, 0.10), (L, -0.20, -0.58), (L, -0.97, -0.30), (F, 0.52, -0.12), [L, L, F], true),
        bend((R, -0.55, 0.62), (R, 0.16, 0.10), (R, 0.96, 0.30), (F, -0.56, 0.46), [R, R, F], true),
        bend((K, 0.55, -0.20), (K, -0.30, 0.95), (T, 0.05, 0.10), (T, -0.35, -0.28), [K, T, T], false),
        bend((R, -0.35, -0.72), (R, 0.93, -0.66), (F, 0.0, -0.86), (F, 0.55, -0.80), [R, F, F], true),
    ],
    // an arm over their head
    [
        bend((T, 0.42, 0.55), (T, -0.42, 0.40), (T, -0.55, -0.28), (F, -0.42, 0.55), [T, T, F], false),
        bend((L, 0.70, 0.30), (L, 0.35, -0.46), (L, -0.30, -0.22), (L, -0.62, 0.18), [L, L, L], true),
        bend((R, -0.50, -0.70), (R, 0.56, 0.42), (R, 0.34, -0.46), (R, 0.80, -0.82), [R, R, R], false),
        bend((U, -0.5, 0.10), (U, 0.55, -0.95), (K, 0.25, -0.55), (K, 0.70, -0.22), [U, K, K], false),
    ],
    // an arm under their chin
    [
        bend((L, -0.35, -0.02), (L, -0.92, -0.66), (F, 0.24, -0.84), (F, -0.30, -0.76), [L, F, F], false),
        bend((K, 0.55, 0.55), (K, -0.20, 0.20), (K, 0.30, -0.28), (K, 0.62, -0.66), [K, K, K], true),
        bend((R, -0.30, -0.25), (R, 0.30, 0.95), (T, -0.10, -0.02), (T, 0.42, 0.10), [R, T, T], false),
        bend((L, 0.80, -0.55), (L, 0.15, 0.55), (L, 0.25, -0.35), (L, -0.10, -0.80), [L, L, L], true),
    ],
    // over on one side
    [
        bend((T, -0.50, 0.60), (T, 0.35, 0.45), (T, 0.30, -0.25), (T, 0.05, -0.66), [T, T, T], true),
        bend((R, 0.10, 0.60), (R, -0.62, 0.20), (R, -0.20, -0.36), (R, 0.28, -0.58), [R, R, R], false),
        bend((L, 0.40, -0.80), (L, -0.60, 0.10), (L, 0.25, 0.36), (L, 0.76, 0.56), [L, L, L], false),
        bend((U, 0.10, -0.30), (U, 0.80, 0.85), (F, 0.0, -0.86), (F, -0.55, -0.80), [U, F, F], true),
    ],
    // their knees at their ears
    [
        bend((K, 0.60, 0.30), (K, -0.25, 0.05), (K, -0.55, -0.55), (K, -0.10, -0.86), [K, K, K], false),
        bend((T, -0.10, 0.80), (T, 0.55, 0.30), (T, 0.10, -0.20), (T, -0.35, -0.42), [T, T, T], true),
        bend((L, 0.45, -0.55), (L, -0.55, 0.48), (L, -0.30, -0.44), (L, -0.72, -0.82), [L, L, L], false),
        bend((R, -0.40, -0.70), (R, 0.50, 0.35), (R, 0.92, -0.50), (F, -0.52, -0.78), [R, R, F], false),
    ],
    // an arm across their brow
    [
        bend((R, 0.10, 0.50), (R, 0.92, 0.80), (F, -0.25, 0.88), (F, 0.28, 0.80), [R, F, F], false),
        bend((L, 0.50, -0.10), (L, -0.20, 0.35), (L, -0.30, -0.34), (L, -0.10, -0.80), [L, L, L], true),
        bend((K, -0.70, -0.10), (K, 0.55, -0.60), (K, 0.20, 0.22), (K, -0.25, 0.55), [K, K, K], false),
        bend((R, -0.72, -0.30), (R, 0.45, -0.72), (R, -0.20, -0.20), (R, -0.62, 0.12), [R, R, R], true),
    ],
    // their legs over the top of them
    [
        bend((L, 0.72, 0.05), (L, 0.50, -0.75), (L, -0.15, -0.72), (L, -0.60, -0.86), [L, L, L], false),
        bend((K, 0.10, -0.55), (K, -0.65, -0.25), (K, -0.35, 0.36), (K, 0.08, 0.62), [K, K, K], true),
        bend((T, -0.15, 0.35), (T, 0.95, -0.30), (L, -0.42, 0.12), (L, -0.70, -0.38), [T, L, L], false),
        bend((T, 0.10, 0.75), (T, -0.95, 0.10), (R, -0.05, 0.08), (R, 0.40, -0.28), [T, R, R], false),
    ],
];
/// And flat: they lie on their back, and what is not under the hammer has been put there. (Their head is at the lesser end here, and `dealt` turns that round.)
const fn flat(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2], deep: f32, palm: bool) -> Bend {
    Bend { p: [(T, a[0], a[1]), (T, b[0], b[1]), (T, c[0], c[1]), (T, d[0], d[1])], on: [T; 3], palm, deep, fill: None }
}
const FLAT: [Way; 3] = [
    // as they fell
    [flat([-0.30, 0.52], [0.02, 0.86], [0.30, 0.80], [0.52, 0.88], 0.0, true), flat([-0.30, -0.52], [-0.04, -0.88], [-0.34, -0.86], [-0.56, -0.86], 0.0, true), flat([0.36, 0.24], [0.80, 0.78], [0.86, 0.16], [0.96, -0.10], 0.0, false), flat([0.36, -0.24], [0.86, -0.62], [0.52, -0.84], [0.30, -0.88], 0.0, true)],
    // with an arm up
    [flat([-0.32, 0.50], [-0.62, 0.86], [-0.92, 0.70], [-0.95, 0.30], 0.0, true), flat([-0.30, -0.52], [-0.02, -0.88], [0.28, -0.72], [0.44, -0.46], 0.0, false), flat([0.34, 0.22], [0.84, 0.50], [0.50, 0.86], [0.30, 0.90], 0.0, true), flat([0.36, -0.24], [0.88, -0.30], [0.82, -0.86], [0.62, -0.90], 0.0, false)],
    // with their arms across their breast
    [flat([-0.30, 0.50], [0.05, 0.74], [-0.06, 0.14], [-0.18, -0.24], 0.72, false), flat([-0.28, -0.50], [0.10, -0.78], [0.12, -0.18], [0.04, 0.22], 0.80, false), flat([0.36, 0.22], [0.88, 0.52], [0.60, 0.86], [0.36, 0.88], 0.0, false), flat([0.36, -0.22], [0.90, -0.24], [0.88, -0.80], [0.66, -0.88], 0.0, true)],
];
/// An arm by itself, or a leg: there is nothing to fold it round but itself.
const ALONE: Bend = Bend { p: [(K, -0.88, -0.32), (K, 0.86, -0.30), (F, 0.80, -0.30), (F, -0.86, -0.26)], on: [K, F, T], palm: false, deep: 0.46, fill: Some([[0.60, 0.50], [0.60, 0.50], [0.86, 0.34]]) };
const ALONE_FLAT: Bend = Bend { p: [(T, 0.90, 0.48), (T, -0.86, 0.50), (T, 0.05, -0.46), (T, 0.92, -0.44)], on: [T; 3], palm: true, deep: 0.0, fill: Some([[0.46, 0.92], [0.46, 0.92], [0.48, 0.92]]) };

/// The same the other way round, and nothing twice in quite the same place.
fn dealt(w: &Way, turned: bool, over: bool, r: &mut Rng) -> Way {
    w.map(|b| {
        let side = |w: usize| match w { R if turned => L, L if turned => R, w => w };
        let mut j = |k: f32| (r.f32() - 0.5) * 2.0 * k;
        Bend { p: b.p.map(|(w, x, y)| (side(w), if turned { -x } else { x } + j(0.07), if over { -y } else { y } + j(0.07))), on: b.on.map(side), ..b }
    })
}

/// Turn a thing over: along `was.0` it goes along `now.0` afterwards, and what looked along `was.1` looks along `now.1`.
#[derive(Clone, Copy)]
struct Turn {
    from: Vec3,
    was: [Vec3; 3],
    to: Vec3,
    now: [Vec3; 3],
    /// so much longer, thicker, and wider
    by: Vec3,
}
impl Turn {
    fn new(from: Vec3, was: (Vec3, Vec3), to: Vec3, now: (Vec3, Vec3), by: Vec3) -> Turn {
        let three = |(a, o): (Vec3, Vec3)| { let a = a.normalize_or(Vec3::Y); let o = (o - a * o.dot(a)).normalize_or(a.any_orthonormal_vector()); [a, o, a.cross(o)] };
        Turn { from, was: three(was), to, now: three(now), by }
    }
    /// Along it, out of it, and to its side.
    fn own(&self, p: Vec3) -> Vec3 {
        let d = p - self.from;
        Vec3::from_array(self.was.map(|a| d.dot(a)))
    }
    fn put(&self, q: Vec3) -> Vec3 {
        let q = q * self.by;
        self.to + self.now[0] * q.x + self.now[1] * q.y + self.now[2] * q.z
    }
}

/// How far most of it goes, along each axis: what a rod or a feather does beside that does not count.
fn reach(v: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    let v: Vec<Vec3> = v.collect();
    if v.is_empty() {
        return (Vec3::splat(-1.0), Vec3::splat(1.0));
    }
    let q = |k: usize| { let mut a: Vec<f32> = v.iter().map(|p| p[k]).collect(); a.sort_by(f32::total_cmp); (a[a.len() * 3 / 100], a[(a.len() * 97 / 100).min(a.len() - 1)]) };
    let (x, y, z) = (q(0), q(1), q(2));
    (Vec3::new(x.0, y.0, z.0), Vec3::new(x.1, y.1, z.1))
}

/// Fingers, and where they begin: under a press they go apart.
struct Hand {
    /// from where to where each of them is, across the hand
    fingers: Vec<(f32, f32)>,
    knuckles: f32,
    thumb: Vec3,
    wide: f32,
}
impl Hand {
    fn of(from: &[Bit], t: &Turn, long: f32) -> Hand {
        let mut v: Vec<(f32, f32)> = vec![];
        let (mut knuckles, mut n, mut thumb) = (f32::MAX, 0.0, Vec3::ZERO);
        for b in from.iter().filter(|b| b.digit > 0) {
            let q = b.p.map(|p| t.own(p));
            if b.digit == 2 {
                if q[0].x < long * 0.45 { (thumb, n) = (thumb + q[0], n + 1.0) }
                continue;
            }
            knuckles = q.iter().fold(knuckles, |a, q| a.min(q.x));
            v.push(q.iter().fold((f32::MAX, f32::MIN), |a, q| (a.0.min(q.z), a.1.max(q.z))));
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut fingers: Vec<(f32, f32)> = vec![];
        for (lo, hi) in v {
            match fingers.last_mut() { Some(f) if lo < f.1 - 0.02 * long => f.1 = f.1.max(hi), _ => fingers.push((lo, hi)) }
        }
        let wide = fingers.iter().fold(0.1f32, |a, f| a.max(f.0.abs()).max(f.1.abs()));
        Hand { fingers, knuckles, thumb: if n > 0.0 { thumb / n } else { thumb }, wide }
    }
    /// Where a point of it goes, along the hand, out of it, and across.
    fn spread(&self, q: Vec3, b: &Bit) -> Vec3 {
        let mid = |f: &(f32, f32)| (f.0 + f.1) * 0.5;
        let (at, by) = match b.digit {
            1 => match self.fingers.iter().min_by(|a, b| (mid(a) - q.z).abs().total_cmp(&(mid(b) - q.z).abs())) { Some(f) => (Vec3::new(self.knuckles, 0.0, mid(f)), 0.52 * mid(f) / self.wide), None => return q },
            2 => (self.thumb, 0.55 * self.thumb.z.signum()),
            _ => return q,
        };
        let (d, (s, c)) = (q - at, by.sin_cos());
        at + Vec3::new(d.x * c - d.z * s, d.y, d.x * s + d.z * c)
    }
}

/// Where the living part of a head is. What is let into it lies a hair behind it, and that is too near as soon as anything is bent.
struct Front {
    lo: Vec2,
    hi: Vec2,
    z: Vec<f32>,
    back: f32,
}
impl Front {
    const N: usize = 12;
    fn new(head: &[Bit]) -> Front {
        let live = || head.iter().filter(|b| b.live);
        let (lo, hi) = live().flat_map(|b| b.p).fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p.truncate()), b.max(p.truncate())));
        let mut f = Front { lo, hi, z: vec![f32::MAX; Self::N * Self::N], back: 0.20 * (hi - lo).max_element().clamp(1.0, 30.0) };
        for b in live() {
            let mut v = vec![];
            cut(b, 0.5, &mut v);
            for p in v.iter().flat_map(|b| b.p.into_iter().chain([(b.p[0] + b.p[2]) * 0.5])) {
                if let Some(i) = f.cell(p) { f.z[i] = f.z[i].min(p.z) }
            }
        }
        f
    }
    fn cell(&self, p: Vec3) -> Option<usize> {
        let n = Self::N as f32;
        let q = (p.truncate() - self.lo) / (self.hi - self.lo).max(Vec2::splat(0.01)) * n;
        (q.min_element() > -0.02 && q.max_element() < n + 0.02).then(|| q.y.clamp(0.0, n - 1.0) as usize * Self::N + q.x.clamp(0.0, n - 1.0) as usize)
    }
    /// How far forward it is, on the whole.
    fn deep(&self) -> f32 {
        let (sum, n) = self.z.iter().filter(|z| **z < 1e6).fold((0.0, 0.0f32), |a, z| (a.0 + z, a.1 + 1.0));
        sum / n.max(1.0)
    }
    /// So that nothing that is behind it comes through it.
    fn clear(&self, p: Vec3) -> Vec3 {
        match self.cell(p) { Some(i) if self.z[i] < 1e6 && p.z > self.z[i] - 0.01 => p + Vec3::Z * self.back, _ => p }
    }
}

/// Somebody, piece by piece, where each piece is to be when the walls shut. Texels, from the middle of the case.
fn packed(m: &Whole, case: &Case, r: &mut Rng) -> Vec<Bit> {
    let own = taken_apart(m);
    let (s, half, e, slab) = (m.shape, case.half, case.e, case.how == How::Slab);
    let there: [bool; 4] = std::array::from_fn(|i| (0..3).any(|n| !own[2 + i * 3 + n].is_empty()));
    let (trunk, head) = (!own[0].is_empty(), !own[1].is_empty());
    // (into a cube they go either way round. Under a hammer everybody lies on their back with their head to -x, as the arms have laid them there, and has what is
    // left of their arms and legs on the side it belongs to: `world::rigs::hammer`)
    let turned = slab || r.chance(0.5);
    let mut out: Vec<Bit> = vec![];

    // ---- where the face goes
    let mut j = |k: f32| (r.f32() - 0.5) * 2.0 * k;
    let front = if slab { T } else { F };
    let only = !trunk && there == [false; 4];
    let (o, tip): (On, f32) = if slab { ((T, if only { 0.0 } else { 0.63 }, j(0.12)), j(24.0)) } else { ((F, j(0.08), 0.08 + j(0.07)), j(13.0)) };
    // half as wide as it is to be, texels
    let big = if slab { e * if only { 1.1 } else { 0.78 } } else { e * if only { 0.74 } else { 0.62 } };
    // (nothing of the rest of them is to come through it)
    let room = |d: Vec3| (d.abs() * half).element_sum();
    let behind = |p: Vec3| {
        let [n, u, v] = WALLS[o.0];
        let k = p.dot(n) / room(n);
        if !head || k < 0.6 { return p }
        let d = (p.dot(u) - o.1 * room(u)).abs().max((p.dot(v) - o.2 * room(v)).abs()) - big;
        p - n * room(n) * (k - if slab { 0.2 } else { 0.6 }) * 0.9 * ease(1.0 - (d / e - 0.02) / 0.16)
    };

    // ---- how the limbs are bent, and either of a pair in either place
    let over = slab && r.chance(0.5);
    let ways: &[Way] = if slab { &FLAT } else { &WAYS };
    let pick = r.below(ways.len());
    let mut way = dealt(&ways[pick], turned, over, r);
    if !trunk && !head && there.iter().filter(|t| **t).count() == 1 {
        way = dealt(&[if slab { ALONE_FLAT } else { ALONE }; 4], turned, over, r);
    }
    let swap = if slab { [!over; 2] } else { [r.chance(0.5), r.chance(0.5)] };
    let bends: [Option<Bend>; 4] = std::array::from_fn(|i| there[i].then(|| way[i / 2 * 2 + (i % 2 ^ swap[i / 2] as usize)]));

    // ---- the trunk in the middle, and its breast against whichever wall has least on it
    let f = e * 2.0 / (19.5 * s.s) * if slab { 1.08 } else { 1.0 };
    if trunk {
        let mut full = [0.0f32; 6];
        for b in bends.iter().flatten() {
            for k in 0..3 {
                full[b.on[k]] += (at(b.p[k], 0.9) - at(b.p[k + 1], 0.9)).length() * [1.0, 0.8, 0.6][k];
            }
        }
        if !head { full[F] -= 1.0 }
        let best = if slab { T } else { [K, L, R, F].into_iter().filter(|w| *w != F || !head).min_by(|a, b| full[*a].total_cmp(&full[*b])).unwrap_or(K) };
        let [n, u, up] = WALLS[best];
        // (flat, with their feet away from their face; and in a case as they came, or on their head)
        let up = if slab { u } else if r.chance(0.36) { -up } else { up };
        let side = up.cross(n);
        let (lo, hi) = reach(own[0].iter().flat_map(|b| b.p));
        let (size, mid) = ((hi - lo) * 0.5, (lo + hi) * 0.5);
        // from where to where it lies, along itself, and how wide
        let (from, to, wide, thick) = if slab {
            (if there[2] || there[3] { -0.40 } else { -0.92 }, if head { 0.38 } else { 0.92 }, if there[0] || there[1] { 0.50 } else { 0.90 }, 0.92)
        } else if head || there != [false; 4] { (-0.82, 0.82, 0.82, 0.82) } else { (-0.95, 0.95, 0.95, 0.95) };
        let t = Turn::new(mid, (Vec3::Y, Vec3::NEG_Z), up * room(up) * (from + to) * 0.5, (up, n), Vec3::new(room(up) * (to - from) * 0.5 / size.y, room(n) * thick / size.z, room(side) * wide / size.x));
        // (what was drawn in at the waist is let out: there is nowhere for it to go but outward)
        const N: usize = 12;
        let mut drawn = [[0.0f32; 3]; N];
        let row = |a: f32| (a / size.y + 1.0) * 0.5 * N as f32;
        for p in own[0].iter().flat_map(|b| b.p) {
            let q = t.own(p);
            let w = &mut drawn[row(q.x).clamp(0.0, N as f32 - 1.0) as usize];
            *w = [w[0].max(q.y / size.z), w[1].max(-q.y / size.z), w[2].max(q.z.abs() / size.x)];
        }
        let let_out = |a: f32, k: usize| {
            let x = (row(a) - 0.5).clamp(0.0, N as f32 - 1.001);
            let (i, u) = (x as usize, x.fract());
            (drawn[i][k] * (1.0 - u) + drawn[i + 1][k] * u).clamp(0.36, 1.0).powf(-0.75)
        };
        // (and where there was nothing at the end of it but a black lid, one sees in)
        let black = kit::dab(Seat::Torso, Dab::Black);
        out.extend(own[0].iter().map(|b| {
            let mid = (b.uv[0] + b.uv[2]) * 0.5 - black;
            let lid = mid.min_element() > -0.6 && mid.max_element() < 7.6 && (b.p[0] - b.p[2]).length() > 2.0;
            let p = b.p.map(|p| { let q = t.own(p); let q = Vec3::new(q.x, q.y * let_out(q.x, (q.y < 0.0) as usize), q.z * let_out(q.x, 2)); behind(t.put(if lid { q * 0.90 } else { q })) });
            if !lid { return Bit { p, ..*b } }
            let uv = b.p.map(|p| { let q = t.own(p); NEST + (Vec2::new(q.z / size.x + q.x / size.y * 0.7, q.y / size.z + q.x / size.y * 0.7) * 17.0 + 32.0).clamp(Vec2::ONE, Vec2::splat(63.0)) });
            Bit { c: [[0.8; 3]; 4], ..Bit::new(p, uv) }
        }));
    }

    // ---- the limbs against the walls
    for (i, seat) in Seat::LIMBS.into_iter().enumerate() {
        let Some(b) = bends[i] else { continue };
        let side = seat.side();
        let outer = Vec3::X * side;
        let j = if seat.arm() { let a = B::arm(side); [a[1], a[2], a[3]] } else { let a = B::leg(side); [a[0], a[1], a[2]] }.map(|b| m.rest.at(b));
        for k in 0..3 {
            let from = &own[2 + i * 3 + k];
            if from.is_empty() {
                continue;
            }
            let n = WALLS[b.on[k]][0];
            // (over the face, where there is one, and otherwise only just out of the trunk)
            let deep = if b.on[k] == front && !slab && b.fill.is_none() { 0.97 } else { b.deep };
            // (a joint in the edge between two walls is on both of them)
            let on = |o: On| { let v = at(o, deep) * half; v - n * (v.dot(n) - deep * room(n)) };
            let (a, z) = (on(b.p[k]), on(b.p[k + 1]));
            let (axis, long, look) = match (k, seat.arm()) {
                (0 | 1, _) => (Vec3::NEG_Y, (j[k + 1] - j[k]).length(), outer),
                (_, true) => (Vec3::NEG_Y, s.arm_at(side).hand_len, if b.palm { -outer } else { outer }),
                _ => (Vec3::NEG_Z, s.leg_at(side).foot_len * 0.7, if b.palm { Vec3::Y } else { Vec3::NEG_Y }),
            };
            let along = (z - a).length() / long.max(0.5);
            let hand = k == 2 && seat.arm();
            let mut t = Turn::new(j[k], (axis, look), a, (z - a, n), Vec3::new(along, f * 0.72, f * 1.12 * if hand { 1.25 } else { 1.0 }));
            if slab || b.fill.is_some() {
                // as thick as there is room for, and in the middle of that
                let (lo, hi) = reach(from.iter().flat_map(|b| b.p).map(|p| t.own(p)));
                let thick = (hi.y - lo.y).max(0.1);
                let [w, h] = b.fill.map_or([0.0, if deep > 0.1 { 0.30 } else { 0.92 }], |f| f[k]);
                t.by.y = 2.0 * h * room(n) / thick;
                t.from += t.was[1] * (lo.y + hi.y) * 0.5;
                if w > 0.0 {
                    t.by.z = 2.0 * w * room(t.now[2]) / (hi.z - lo.z).max(0.1);
                    t.from += t.was[2] * (lo.z + hi.z) * 0.5;
                }
            }
            let fingers = Hand::of(from, &t, long);
            let beside = b.on[k] == front;
            out.extend(from.iter().map(|b| Bit { p: b.p.map(|p| { let p = t.put(if hand { fingers.spread(t.own(p), b) } else { t.own(p) }); if beside { p } else { behind(p) } }), ..*b }));
        }
    }

    // ---- and the head
    if head {
        let [n, _, up] = WALLS[o.0];
        let up = Quat::from_axis_angle(n, tip.to_radians()) * up;
        // (by the face and not by the head: some have a cage round it, or a hedge)
        let front = Front::new(&own[1]);
        let (mid, wide) = ((front.lo + front.hi) * 0.5, (front.hi - front.lo) * 0.5);
        let k = big / wide.x.max(wide.y * 0.9).max(0.31 * s.head_w).min(0.55 * s.head_w);
        let c = mid.extend(front.deep());
        let thick = if slab { 1.7 * half.y / s.head_d } else { k * 0.6 };
        let mut t = Turn::new(c, (Vec3::Y, Vec3::NEG_Z), at((o.0, o.1, o.2), if slab { 0.80 } else { 0.92 }) * half, (up, n), Vec3::new(k, thick, k));
        if only {
            // (there is nothing in there but that: it has all of the case to fill)
            let (lo, hi) = reach(own[1].iter().flat_map(|b| b.p).map(|p| t.own(p)));
            let mid = (lo + hi) * 0.5;
            t.from += t.was[0] * mid.x + t.was[1] * mid.y + t.was[2] * mid.z;
            t.to = Vec3::ZERO;
            t.by = Vec3::new(room(up), room(n), room(t.now[2])) * 1.88 / (hi - lo).max(Vec3::splat(0.1));
        }
        let mut near = vec![];
        for b in &own[1] {
            if b.live || b.p.iter().all(|p| p.z > c.z + 0.35 * s.head_d) { near.push(*b) } else { cut(b, 1.1 * s.head_h / 13.0, &mut near) }
        }
        out.extend(near.iter().map(|b| Bit { p: b.p.map(|p| t.put(t.own(if b.live { p } else { front.clear(p) }))), ..*b }));
    }
    out
}

// ------------------------------------------------------------------------------------------ and then it shuts

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Cut into pieces no longer than that.
fn cut(b: &Bit, most: f32, out: &mut Vec<Bit>) {
    let len = |i: usize, j: usize| (b.p[i] - b.p[j]).length();
    let n = ((len(0, 1).max(len(3, 2)) / most).ceil() as usize).clamp(1, 12);
    let m = ((len(0, 3).max(len(1, 2)) / most).ceil() as usize).clamp(1, 12);
    if n * m == 1 {
        out.push(*b);
        return;
    }
    let mix = |s: f32, t: f32| {
        let w = [(1.0 - s) * (1.0 - t), s * (1.0 - t), s * t, (1.0 - s) * t];
        let p = (0..4).map(|i| b.p[i] * w[i]).sum::<Vec3>();
        let uv = (0..4).map(|i| b.uv[i] * w[i]).sum::<Vec2>();
        let c = std::array::from_fn(|k| (0..4).map(|i| b.c[i][k] * w[i]).sum::<f32>());
        (p, uv, c)
    };
    for i in 0..n {
        for j in 0..m {
            let (s0, s1, t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32, j as f32 / m as f32, (j + 1) as f32 / m as f32);
            let v = [mix(s0, t0), mix(s1, t0), mix(s1, t1), mix(s0, t1)];
            out.push(Bit { p: v.map(|v| v.0), uv: v.map(|v| v.1), c: v.map(|v| v.2), ..*b });
        }
    }
}

/// The place on the walls that something is behind, seen from the middle.
fn on_the_wall(p: Vec3) -> Vec3 {
    p / p.abs().max_element().max(1e-3)
}

/// What the walls make of it: how far out the outermost of it was before each of them, and where it folds. From here on everything is said from the middle of
/// the case, and the wall is at 1, whichever wall it is.
struct Walls {
    how: How,
    /// half of each edge of the case, against half an edge of a cube
    long: Vec3,
    out: [Vec<f32>; 6],
    /// long folds, that go round corners: across which way, how far from the middle, how wide, how deep; and short ones, side by side: which way they go on,
    /// and how close
    creases: Vec<(Vec3, f32, f32, f32)>,
    folds: [Vec3; 3],
    /// where it was pinched, and across which way
    waist: (Vec3, f32),
    seed: u32,
    /// where the face is: on which wall, and from where to where
    face: Option<(usize, Vec2, Vec2)>,
}
impl Walls {
    const N: usize = 18;
    fn new(bits: &[Bit], case: &Case, seed: u64) -> Walls {
        const N: usize = Walls::N;
        let mut out: [Vec<f32>; 6] = std::array::from_fn(|_| vec![0.0; N * N]);
        let cell = |v: f32| (((v / 1.1 + 1.0) * 0.5 * N as f32) as i32).clamp(0, N as i32 - 1) as usize;
        for b in bits {
            let p = b.p.map(|p| p / case.half);
            for q in p.into_iter().chain([(p[0] + p[2]) * 0.5, (p[0] + p[1]) * 0.5, (p[1] + p[2]) * 0.5, (p[2] + p[3]) * 0.5, (p[3] + p[0]) * 0.5]) {
                for (w, o) in WALLS.iter().zip(out.iter_mut()) {
                    let c = &mut o[cell(q.dot(w[2])) * N + cell(q.dot(w[1]))];
                    *c = c.max(q.dot(w[0]));
                }
            }
        }
        // (whatever stands out takes its neighbours with it, a hand's breadth all round)
        for o in &mut out {
            for _ in 0..2 {
                let was = o.clone();
                let n = N as i32;
                for (x, y) in (0..n * n).map(|i| (i % n, i / n)) {
                    let near = (0..9).map(|i| was[((y + i / 3 - 1).clamp(0, n - 1) * n + (x + i % 3 - 1).clamp(0, n - 1)) as usize]);
                    let (sum, most) = near.fold((0.0, 0.0f32), |q, v| (q.0 + v, q.1.max(v)));
                    o[(y * n + x) as usize] = 0.5 * most + 0.5 * sum / 9.0;
                }
            }
        }
        let mut r = Rng::new(seed ^ 0xF01D);
        let creases = (0..11).map(|_| (Vec3::new(r.gauss(), r.gauss(), r.gauss()).normalize_or(Vec3::X), r.range(-0.8, 0.8), r.range(0.07, 0.17), r.range(0.03, 0.10))).collect();
        let folds = std::array::from_fn(|_| Vec3::new(r.f32() - 0.5, r.f32() - 0.5, r.f32() - 0.5).normalize_or(Vec3::Y) * r.range(2.2, 3.8));
        let waist = (Quat::from_rotation_y(r.range(-0.9, 0.9)) * Vec3::X, r.range(-0.35, 0.35));
        let mut w = Walls { how: case.how, long: case.half / case.e, out, creases, folds, waist, seed: seed as u32, face: None };
        let front = if case.how == How::Slab { T } else { F };
        let [_, u, v] = WALLS[front];
        let live = bits.iter().filter(|b| b.live).flat_map(|b| b.p).map(|p| on_the_wall(w.met(p / case.half))).map(|p| Vec2::new(p.dot(u), p.dot(v)));
        let (lo, hi) = live.fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p), b.max(p)));
        w.face = (lo.x < hi.x).then_some((front, lo, hi));
        w
    }
    fn reach(&self, w: usize, q: Vec3) -> f32 {
        let g = |v: f32| ((v / 1.1 + 1.0) * 0.5 * Self::N as f32 - 0.5).clamp(0.0, Self::N as f32 - 1.001);
        let (x, y) = (g(q.dot(WALLS[w][1])), g(q.dot(WALLS[w][2])));
        let (i, j, a, b) = (x as usize, y as usize, x.fract(), y.fract());
        let v = |i: usize, j: usize| self.out[w][j * Self::N + i];
        let v = (v(i, j) * (1.0 - a) + v(i + 1, j) * a) * (1.0 - b) + (v(i, j + 1) * (1.0 - a) + v(i + 1, j + 1) * a) * b;
        v.clamp(0.60, 1.6)
    }
    /// How near it is to the face: 1 in it, 0 a finger's breadth beside it.
    fn before(&self, w: Vec3) -> f32 {
        let Some((wall, lo, hi)) = self.face else { return 0.0 };
        let [n, u, v] = WALLS[wall];
        if w.dot(n) < 0.3 {
            return 0.0;
        }
        let p = Vec2::new(w.dot(u), w.dot(v));
        ease(1.0 - (lo - p).max(p - hi).max_element() / 0.14)
    }
    /// Against the wall: whatever stands out goes no further than that, and what is behind it stays behind it.
    fn met(&self, q: Vec3) -> Vec3 {
        let n = if self.how == How::Crumple { 4.5 } else { 8.0 };
        let one = |v: f32, up: usize, down: usize| { let q = v / self.reach(if v > 0.0 { up } else { down }, q) * 1.12; q / (1.0 + q.abs().powf(n)).powf(1.0 / n) };
        Vec3::new(one(q.x, R, L), one(q.y, T, U), one(q.z, K, F))
    }
    /// And bent there: where a point of it is in the end, and how light it is. (The further in, the darker; and it is darker in a fold.) How far it is driven in is
    /// asked of the place on the wall it is behind, and not of itself: so whatever lies behind something else goes in as far as that does, and never through it.
    fn bent(&self, p: Vec3) -> (Vec3, f32) {
        let w = on_the_wall(p);
        let fold = self.fold(w);
        let lit = (0.16 + 0.84 * ease((p.abs().max_element() - 0.68) / 0.24)) * (1.08 - 3.2 * fold).clamp(0.55, 1.0);
        let mut p = p * (1.0 - self.dent(w, fold));
        if self.how == How::Crumple {
            // (somebody's hand has gone round it, or a wheel has gone over it)
            let k = ease(1.0 - (w.dot(self.waist.0) - self.waist.1).abs() / 0.55) * (1.0 - 0.6 * self.before(w));
            p.y *= 1.0 - 0.34 * k;
            let lump = perlin3(self.seed ^ 0xC0, w.x * 0.9 + 4.0, w.y * 0.9, w.z * 0.9);
            p *= 1.0 - 0.13 * (lump + 0.4).clamp(0.0, 1.0) * (1.0 - 0.5 * self.before(w));
        }
        (p, lit)
    }
    /// How far in it is driven there, against how far out it was.
    fn dent(&self, w: Vec3, fold: f32) -> f32 {
        let sd = self.seed;
        let d = (perlin3(sd, w.x * 1.7, w.y * 1.7, w.z * 1.7) * 0.5 + 0.5).clamp(0.0, 1.0);
        let mut v = 0.07 * d * d;
        for (i, (n, at, wide, deep)) in self.creases.iter().enumerate() {
            let k = 1.0 - ((w.dot(*n) - at).abs() / wide);
            if k > 0.0 {
                let on = (perlin3(sd ^ (i as u32 * 77 + 5), w.x * 1.3, w.y * 1.3, w.z * 1.3) + 0.15).clamp(0.0, 0.5) * 2.0;
                v += deep * k * on;
            }
        }
        // (where two walls meet nothing gives way: an edge is straight, or nearly, and a corner is blunt)
        let a = w.abs();
        let (most, least) = (a.max_element(), a.min_element());
        let mid = a.element_sum() - most - least;
        let edge = if self.how == How::Cube { ease((mid - 0.66) / 0.24) } else { 0.0 };
        let b = self.before(w);
        (v + fold).min(0.2) * (1.0 - 0.75 * b) * (1.0 - 0.68 * edge) + 0.055 * b * (1.0 - edge) + 0.022 * edge + 0.045 * edge * ease((least - 0.62) / 0.32)
    }
    /// The small folds, that come in patches and lie side by side, as in a tin somebody has trodden on.
    fn fold(&self, w: Vec3) -> f32 {
        self.folds.iter().enumerate().map(|(i, d)| {
            let sd = self.seed ^ (i as u32 * 91 + 17);
            let here = (perlin3(sd, w.x * 1.2, w.y * 1.2, w.z * 1.2) * 2.2 + 0.25).clamp(0.0, 1.0);
            if here <= 0.0 {
                return 0.0;
            }
            let turn = w.dot(*d) + 0.9 * perlin3(sd ^ 0x533, w.x * 1.1, w.y * 1.1, w.z * 1.1);
            0.055 * here * (2.0 * turn.rem_euclid(1.0) - 1.0).abs()
        }).sum()
    }
}

/// How deep the dark in the middle of it begins, and below what nobody will ever see anything.
const HEART: f32 = 0.74;
const LOST: f32 = 0.60;
/// The dark in the middle of it: wire, and shell in pieces no larger than a coin. Where there is little else before a wall it has come out nearly as far as that.
fn heart(out: &mut Vec<Bit>, w: &Walls, relief: &Relief, ink: &Canvas, r: &mut Rng) {
    const N: usize = 8;
    let face = Relief::new(&out.iter().filter(|b| b.live).copied().collect::<Vec<_>>(), ink);
    // (and never through a face)
    let tucked = |p: Vec3| {
        let Some((wall, ..)) = w.face else { return p };
        let [n, u, v] = WALLS[wall];
        if on_the_wall(p).dot(n) < 0.999 { return p }
        let near = (0..25).map(|i| face.at(wall, p.dot(u) + (i % 5 - 2) as f32 * 0.07, p.dot(v) + (i / 5 - 2) as f32 * 0.07)).filter(|d| *d > 0.501);
        p - n * (p.dot(n) - near.fold(9.0, f32::min) + 0.07).max(0.0)
    };
    let sd = w.seed ^ 0x4EA7;
    let most = if w.how == How::Slab { 0.78 } else { 0.90 };
    // (an edge belongs to both walls, and a corner to three)
    let bare = |q: Vec3| { let v = (0..6).filter(|w| q.dot(WALLS[*w][0]) > 0.999).map(|w| relief.bare(w, q.dot(WALLS[w][1]), q.dot(WALLS[w][2]))); let (s, n) = v.fold((0.0, 0.0f32), |a, v| (a.0 + v, a.1 + 1.0)); s / n.max(1.0) };
    for [n, a, b] in WALLS {
        // (the picture of it is as large everywhere. Where there is not enough of it it begins again: it goes on over its own edge, `strip`)
        let far = |d: Vec3| (d.abs() * w.long).element_sum() * 38.0 / N as f32;
        let mut along = |f: f32| -> [[f32; 2]; N] {
            let t = (64.0 / f).round().max(1.0) as usize;
            let (step, from) = if t >= N { (f, r.f32() * (64.0 - f * N as f32)) } else { (64.0 / t as f32, r.below(t) as f32) };
            std::array::from_fn(|i| if t >= N { [0, 1].map(|k| from + (i + k) as f32 * step) } else { let i = ((i + from as usize) % t) as f32; [i * step, (i + 1.0) * step] }.map(|v| v.clamp(0.1, 63.9)))
        };
        let (us, vs) = (along(far(a)), along(far(b)));
        let p = |i: usize, j: usize| {
            let (x, y) = (i as f32 / N as f32 * 2.0 - 1.0, j as f32 / N as f32 * 2.0 - 1.0);
            let q = n + a * x + b * y;
            let d = perlin3(sd, q.x * 2.7, q.y * 2.7, q.z * 2.7) * 0.09;
            let q = q * (HEART + d + (most - HEART - d) * ease(1.6 * bare(q) - 0.45));
            // (a slab is mostly edge, and there is something in that too)
            let q = if w.how == How::Slab { (q * Vec3::new(1.22, 1.0, 1.20)).clamp(Vec3::splat(-0.96), Vec3::splat(0.96)) } else { q };
            tucked(w.bent(q).0)
        };
        for (i, j) in (0..N * N).map(|k| (k % N, k / N)) {
            let uv = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(x, y)| NEST + Vec2::new(us[i][x], vs[j][y]));
            out.push(Bit { c: [[0.55; 3]; 4], ..Bit::new([p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)], uv) });
        }
    }
}

// ------------------------------------------------------------------------------------------ what one sees of it

/// It, seen from one side: how far out, and which face of it. The picture is `n` points each way.
struct Glance {
    n: usize,
    deep: Vec<f32>,
    who: Vec<u32>,
}
impl Glance {
    fn new(n: usize) -> Glance {
        Glance { n, deep: vec![0.0; n * n], who: vec![0; n * n] }
    }
    /// From where `d` points, with `u` to the right and `v` up, and `wide` from the middle to the edge of the picture.
    fn look(&mut self, bits: &[Bit], ink: &Canvas, [d, u, v]: [Vec3; 3], wide: f32) {
        self.deep.fill(f32::MIN);
        self.who.fill(u32::MAX);
        let half = self.n as f32 * 0.5;
        let k = half / wide;
        let last = self.n as f32 - 1.0;
        for (i, b) in bits.iter().enumerate() {
            // (what is on the far side of the middle of it is behind the middle of it)
            let deep = b.p.map(|p| p.dot(d));
            if deep.iter().all(|z| *z < 0.0) {
                continue;
            }
            let q: [Vec3; 4] = std::array::from_fn(|j| Vec3::new(b.p[j].dot(u) * k + half, b.p[j].dot(v) * k + half, deep[j]));
            // (and a good many of them lie between two points of the picture)
            let (lo, hi) = (q[0].min(q[1]).min(q[2]).min(q[3]), q[0].max(q[1]).max(q[2]).max(q[3]));
            if (lo.x - 0.5).ceil().max(0.0) > (hi.x - 0.5).floor().min(last) || (lo.y - 0.5).ceil().max(0.0) > (hi.y - 0.5).floor().min(last) {
                continue;
            }
            for t in [[0, 1, 2], [0, 2, 3]] {
                let [a, z, c] = t.map(|i: usize| q[i]);
                let area = (z.x - a.x) * (c.y - a.y) - (c.x - a.x) * (z.y - a.y);
                if area.abs() < 1e-5 {
                    continue;
                }
                let (lo, hi) = (a.min(z).min(c), a.max(z).max(c));
                for y in (lo.y - 0.5).ceil().max(0.0) as usize..=((hi.y - 0.5).floor().max(0.0) as usize).min(self.n - 1) {
                    for x in (lo.x - 0.5).ceil().max(0.0) as usize..=((hi.x - 0.5).floor().max(0.0) as usize).min(self.n - 1) {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let wa = ((z.x - px) * (c.y - py) - (c.x - px) * (z.y - py)) / area;
                        let wz = ((c.x - px) * (a.y - py) - (a.x - px) * (c.y - py)) / area;
                        let wc = 1.0 - wa - wz;
                        // (a hair over its edge, or one would see through between two of them)
                        if wa.min(wz).min(wc) < -1e-4 {
                            continue;
                        }
                        let (deep, o) = (a.z * wa + z.z * wz + c.z * wc, y * self.n + x);
                        if deep > self.deep[o] {
                            // (where nothing is painted there is nothing)
                            let at = (b.uv[t[0]] * wa + b.uv[t[1]] * wz + b.uv[t[2]] * wc) * shell::FINE as f32;
                            if b.live || ink.get(at.x as i32, at.y as i32)[3] > 127 {
                                (self.deep[o], self.who[o]) = (deep, i as u32);
                            }
                        }
                    }
                }
            }
        }
    }
}
/// How much of each face of it anybody could see, from anywhere: from before every wall, every edge and every corner.
fn seen(bits: &[Bit], ink: &Canvas) -> Vec<u32> {
    let mut n = vec![0u32; bits.len()];
    let mut g = Glance::new(110);
    for d in (0..27).map(|i| Vec3::new((i % 3) as f32 - 1.0, (i / 3 % 3) as f32 - 1.0, (i / 9) as f32 - 1.0)).filter(|d| *d != Vec3::ZERO) {
        let d = d.normalize();
        let u = d.any_orthonormal_vector();
        g.look(bits, ink, [d, u, d.cross(u)], 1.75);
        for w in g.who.iter().filter(|w| **w != u32::MAX) {
            n[*w as usize] += 1;
        }
    }
    n
}
/// How far out it goes before each wall, now that it is shut: for whatever is laid over it.
struct Relief([Vec<f32>; 6]);
impl Relief {
    const N: usize = 40;
    fn new(bits: &[Bit], ink: &Canvas) -> Relief {
        let mut g = Glance::new(Self::N);
        Relief(WALLS.map(|w| { g.look(bits, ink, w, 1.0); g.deep.clone() }))
    }
    fn at(&self, w: usize, x: f32, y: f32) -> f32 {
        let c = |v: f32| (((v + 1.0) * 0.5 * Self::N as f32) as i32).clamp(0, Self::N as i32 - 1) as usize;
        self.0[w][c(y) * Self::N + c(x)].max(0.5)
    }
    /// How much of it there is nothing on, a hand's breadth round a place: 0..1.
    fn bare(&self, w: usize, x: f32, y: f32) -> f32 {
        let v = (0..49).map(|i| (self.at(w, (x + (i % 7 - 3) as f32 * 0.11).clamp(-0.98, 0.98), (y + (i / 7 - 3) as f32 * 0.11).clamp(-0.98, 0.98)) < 0.68) as u8 as f32);
        v.sum::<f32>() / 49.0
    }
    /// Over a point on the walls: which wall that is, where on it, and how far out it goes there. (Where the corner of the case has nothing in it, the nearest
    /// place that has.)
    fn over(&self, q: Vec3) -> (usize, Vec2, f32) {
        let w = (0..6).max_by(|a, b| q.dot(WALLS[*a][0]).total_cmp(&q.dot(WALLS[*b][0]))).unwrap_or(0);
        let p = Vec2::new(q.dot(WALLS[w][1]), q.dot(WALLS[w][2]));
        let p = (0..9).map(|i| p * (1.0 - 0.05 * i as f32)).find(|p| self.at(w, p.x, p.y) > LOST).unwrap_or(p);
        (w, p, self.at(w, p.x, p.y))
    }
}

// ------------------------------------------------------------------------------------------ what has come out of it, and what has been put on it

/// What has been squeezed out: it comes up out of a gap, goes over whatever lies there, along an edge if there is one, and in again; or it ends.
fn wires(out: &mut Vec<Bit>, relief: &Relief, walls: &Walls, case: &Case, r: &mut Rng) {
    const STEP: f32 = 0.075;
    let slab = case.how == How::Slab;
    // (out of an arm there comes less of it than out of a trunk)
    let most = 4 + (7.0 * ((case.e - 2.5) / 3.5).clamp(0.0, 1.0)) as usize + if case.how == How::Crumple { 3 } else { 0 };
    let mut n = 0;
    for _ in 0..120 {
        if n >= most {
            break;
        }
        // a line round it, that wanders
        let steps = (r.range(0.7, 1.8) / STEP) as usize;
        let mut line = vec![];
        if slab {
            let [d, u, v] = WALLS[if r.chance(0.75) { T } else { U }];
            let size = Vec2::new((u.abs() * walls.long).element_sum(), (v.abs() * walls.long).element_sum());
            let (mut p, mut a) = (Vec2::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0)) * size, r.f32() * TAU);
            for _ in 0..=steps {
                line.push(d + u * p.x / size.x + v * p.y / size.y);
                a += r.gauss() * 0.26;
                p += Vec2::from_angle(a) * STEP;
            }
            line.retain(|q| q.x.abs().max(q.z.abs()) < 0.98);
        } else {
            let mut q = Vec3::new(r.gauss(), r.gauss(), r.gauss()).normalize_or(Vec3::X);
            let mut way = Quat::from_axis_angle(q, r.f32() * TAU) * q.any_orthonormal_vector();
            for _ in 0..=steps {
                line.push(q / q.abs().max_element());
                way = Quat::from_axis_angle(q, r.gauss() * 0.26) * way;
                q = (q + way * STEP).normalize();
                way = (way - q * way.dot(q)).normalize_or(q.any_orthonormal_vector());
            }
        }
        let m = line.len();
        let on: Vec<(usize, Vec2, f32)> = line.iter().map(|q| relief.over(*q)).collect();
        if m < 6 || line.iter().any(|q| walls.before(*q) > 0.05) || on[0].2 > 0.86 {
            continue;
        }
        let thick = n < most.div_ceil(6);
        n += 1;
        let rad = (case.e * if thick { r.range(0.034, 0.046) } else { r.range(0.015, 0.025) }).max(0.07);
        let ends = r.chance(0.4);
        let mut p: Vec<Vec3> = (0..m).map(|i| {
            let (w, q, _) = on[i];
            let [n, u, v] = WALLS[w];
            let own = rad / (n.abs() * case.half).element_sum();
            let near = (i.saturating_sub(2)..(i + 3).min(m)).map(|k| on[k].2 * (1.0 - 0.05 * (k as f32 - i as f32).abs())).fold(0.0, f32::max);
            let k = ease(i as f32 / 3.0).min(if ends { 1.0 } else { ease((m - 1 - i) as f32 / 3.0) });
            (n * (LOST + (near + own * 0.9 - LOST) * k) + u * q.x + v * q.y) * case.half
        }).collect();
        // (it does not like corners)
        for _ in 0..3 {
            let was = p.clone();
            (1..m - 1).for_each(|i| p[i] = was[i] * 0.4 + (was[i - 1] + was[i + 1]) * 0.3);
        }
        let rim = case.half - Vec3::splat(rad * 1.06);
        p.iter_mut().for_each(|p| *p = p.clamp(-rim, rim));
        hose(out, &p, rad, if thick { 5 } else { r.below(5) }, case);
        if ends {
            // (frayed)
            let (a, b) = (p[m - 1], (p[m - 1] - p[m - 2]).normalize_or(Vec3::X));
            for _ in 0..4 {
                let to = a + (b + Vec3::new(r.gauss(), r.gauss(), r.gauss()) * 0.4) * rad * 4.5;
                hose(out, &[a, to.clamp(-rim, rim)], rad * 0.30, 6, case);
            }
        }
    }
}
/// A round thing along some points, texels, in one of the colours there are for that.
fn hose(out: &mut Vec<Bit>, p: &[Vec3], r: f32, hue: usize, case: &Case) {
    const N: usize = 5;
    let ring = |i: usize| -> [Vec3; N] {
        let d = (p[(i + 1).min(p.len() - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y);
        let up = (p[i] - d * p[i].dot(d)).normalize_or(d.any_orthonormal_vector());
        let side = d.cross(up);
        std::array::from_fn(|j| (p[i] + (up * (j as f32 / N as f32 * TAU).cos() + side * (j as f32 / N as f32 * TAU).sin()) * r) / case.half)
    };
    let at = CORDS + Vec2::new(hue as f32 * 4.0, 0.0);
    for i in 0..p.len() - 1 {
        let (a, b) = (ring(i), ring(i + 1));
        let v = (i % 8) as f32 * 1.9 + 0.2;
        for j in 0..N {
            let (e, u) = ((j + 1) % N, |j: usize| 0.25 + 3.5 * j as f32 / N as f32);
            out.push(Bit::new([a[j], b[j], b[e], a[e]], [Vec2::new(u(j), v), Vec2::new(u(j), v + 1.8), Vec2::new(u(j + 1), v + 1.8), Vec2::new(u(j + 1), v)].map(|c| at + c)));
        }
    }
}

/// The plate they stamp for it, with a number and what it weighs, on the flattest place there is.
fn plate(out: &mut Vec<Bit>, relief: &Relief, walls: &Walls, case: &Case, r: &mut Rng) {
    const NX: usize = 6;
    const NY: usize = 3;
    let on = |w: usize| if case.how == How::Slab { w >= T } else { !(w == F && walls.face.is_some()) && w != U };
    let size = |w: usize| { let s = |k: usize| case.e / (WALLS[w][k].abs() * case.half).element_sum(); Vec2::new(0.34 * s(1), 0.21 * s(2)) };
    // (where on the wall a point of it is, -1..1 along either edge of it)
    let place = |w: usize, c: Vec2, tip: f32, q: Vec2| { let s = |k: usize| case.e / (WALLS[w][k].abs() * case.half).element_sum(); c + Vec2::from_angle(tip).rotate(q * Vec2::new(0.34, 0.21)) * Vec2::new(s(1), s(2)) };
    let mut best: Option<(f32, usize, Vec2, f32)> = None;
    for _ in 0..60 {
        let w = r.below(6);
        let far = Vec2::ONE - size(w).max(Vec2::splat(0.0)) - 0.08;
        let (c, tip) = (Vec2::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0)) * far.max(Vec2::ZERO), r.gauss() * 0.16);
        if !on(w) {
            continue;
        }
        let v: Vec<(f32, f32)> = (0..15).map(|i| { let p = place(w, c, tip, Vec2::new((i % 5) as f32 * 0.5 - 1.0, (i / 5) as f32 - 1.0)); (relief.at(w, p.x, p.y), walls.before(at((w, p.x, p.y), 1.0))) }).collect();
        let (lo, hi, face) = v.iter().fold((9.0f32, 0.0f32, 0.0f32), |a, b| (a.0.min(b.0), a.1.max(b.0), a.2.max(b.1)));
        let score = hi - lo + 0.3 * (1.0 - hi) + face;
        if best.is_none_or(|b| score < b.0) {
            best = Some((score, w, c, tip));
        }
    }
    let Some((_, w, c, tip)) = best else { return };
    let corner = |i: usize, j: usize| Vec2::new(i as f32 / NX as f32, j as f32 / NY as f32) * 2.0 - 1.0;
    let high = |i: i32, j: i32| { let p = place(w, c, tip, corner(i.clamp(0, NX as i32) as usize, j.clamp(0, NY as i32) as usize)); relief.at(w, p.x, p.y) };
    let own = case.e / (WALLS[w][0].abs() * case.half).element_sum();
    let top = (0..(NX + 1) * (NY + 1)).map(|k| high((k % (NX + 1)) as i32, (k / (NX + 1)) as i32)).fold(0.0, f32::max).min(0.965);
    let grid = |i: usize, j: usize, under: f32| {
        // (it has taken on something of what is under it)
        let (x, y) = (i as i32, j as i32);
        let near = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|(a, b)| high(x + a, y + b)).fold(0.0, f32::max);
        let deep = ((top * 0.55 + near * 0.45).max(high(x, y)) + 0.022 * own).min(0.994);
        let (q, p) = (corner(i, j), place(w, c, tip, corner(i, j)));
        (at((w, p.x, p.y), deep - under * own), PLATE + Vec2::new((q.x + 1.0) * 9.0, (1.0 - q.y) * 5.5))
    };
    for (i, j) in (0..NX * NY).map(|k| (k % NX, k / NX)) {
        let c = [grid(i, j + 1, 0.0), grid(i, j, 0.0), grid(i + 1, j, 0.0), grid(i + 1, j + 1, 0.0)];
        out.push(Bit::new(c.map(|c| c.0), c.map(|c| c.1)));
    }
    let rim: Vec<(usize, usize)> = (0..NX).map(|i| (i, 0)).chain((0..NY).map(|j| (NX, j))).chain((0..NX).map(|i| (NX - i, NY))).chain((0..NY).map(|j| (0, NY - j))).collect();
    for (k, a) in rim.iter().enumerate() {
        let b = rim[(k + 1) % rim.len()];
        out.push(Bit::new([grid(a.0, a.1, 0.0).0, grid(a.0, a.1, 0.05).0, grid(b.0, b.1, 0.05).0, grid(b.0, b.1, 0.0).0], [PLATE + Vec2::splat(0.4); 4]));
    }
}

/// Everything that is painted for it besides what they were painted already.
fn strip(c: &mut Canvas, m: &Whole, how: How, seed: u64) {
    let px = |v: Vec2| ((v.x * shell::FINE as f32) as i32, (v.y * shell::FINE as f32) as i32);
    let h = |a: i32, b: i32, k: i64| hash01(seed, &[a as i64, b as i64, k]);
    let mut r = Rng::new(seed ^ 0x4E57);
    // ---- what one sees between two parts: dark, and in it pieces of their own shell, no larger than a coin, and all the wire there was
    let ((x0, y0), n) = (px(NEST), 128i32);
    for (x, y) in (0..n * n).map(|i| (i % n, i / n)) {
        let g = 20.0 + 26.0 * tile_value(seed ^ 3, x as f32 / 8.0, y as f32 / 8.0, 16) + 8.0 * h(x / 2, y / 2, 1);
        c.set(x0 + x, y0 + y, Rgb(g as u8, (g * 0.88) as u8, (g * 0.84) as u8));
    }
    let at = |x: i32, y: i32| (x0 + x.rem_euclid(n), y0 + y.rem_euclid(n));
    let dark = Rgb(8, 7, 8);
    for i in 0..46 {
        let (cx, cy, a, big) = (r.f32() * n as f32, r.f32() * n as f32, r.f32() * TAU, r.range(3.0, 9.0));
        let hue = m.hues[[0, 0, 0, 1, 1, 2, 3][r.below(7)]].scale(r.range(0.30, 0.62));
        let sides: Vec<(Vec2, f32)> = (0..4).map(|k| (Vec2::from_angle(a + k as f32 * FRAC_PI_2 + r.range(-0.5, 0.5)), big * r.range(0.35, 1.0))).collect();
        let far = big as i32 + 1;
        for (dx, dy) in (-far..=far).flat_map(|y| (-far..=far).map(move |x| (x, y))) {
            let p = Vec2::new(dx as f32, dy as f32);
            let d = sides.iter().map(|(n, d)| p.dot(*n) - d).fold(f32::MIN, f32::max);
            let (x, y) = at(cx as i32 + dx, cy as i32 + dy);
            if d < 0.0 {
                let lit = p.dot(Vec2::new(-0.5, -0.8)) > 0.0;
                c.set(x, y, hue.scale(if d < -1.0 { 0.95 + 0.10 * h(dx + i, dy, 2) } else if lit { 1.35 } else { 0.5 }));
            } else if d < 1.6 {
                c.over(x, y, dark, 0.75);
            }
        }
    }
    const CORD: [u32; 7] = [0x8E3830, 0x40587E, 0xA48A48, 0x4E6A50, 0x98948C, 0x26262A, 0xB87440];
    for i in 0..58 {
        let hue = Rgb::hex(CORD[if i % 9 == 0 { 5 } else { r.below(7) }]);
        let wide: i32 = if i < 22 { 0 } else if i < 48 { 1 } else { 2 };
        let (mut p, mut a, mut turn) = (Vec2::new(r.f32(), r.f32()) * n as f32, r.f32() * TAU, 0.0f32);
        let long = r.int(34, 110);
        for t in 0..long {
            turn = turn * 0.93 + (r.f32() - 0.5) * 0.10;
            a += turn;
            p += Vec2::from_angle(a);
            let side = Vec2::from_angle(a).perp();
            for k in -(wide + 1)..=wide + 1 {
                let q = (p + side * k as f32).round();
                let (x, y) = at(q.x as i32, q.y as i32);
                if k.abs() > wide {
                    c.over(x, y, dark, 0.8);
                } else {
                    // (the light is from above, whichever way it runs)
                    let l = if wide == 0 { 0.8 } else { 0.72 - 0.34 * (side.y * k as f32) / wide as f32 };
                    let ribbed = if wide == 2 && t % 3 == 0 { 0.55 } else { 1.0 };
                    let bare = if t > long - 5 && wide == 1 { Rgb::hex(CORD[6]) } else { hue };
                    c.set(x, y, bare.scale(l * ribbed * 0.95));
                }
            }
        }
    }
    // ---- a cord of every colour, light on top and dark underneath, and a bare end
    let (cx, cy) = px(CORDS);
    for (i, hue) in CORD.iter().enumerate() {
        for (x, y) in (0..8 * 32).map(|k| (k % 8, k / 8)) {
            let round = [1.12f32, 1.0, 0.82, 0.62, 0.55, 0.66, 0.86, 1.04][x as usize];
            let tick = if i == 5 { if y % 3 == 0 { 0.5 } else { 1.25 } } else if h(x, y, 40 + i as i64) < 0.10 { 0.7 } else { 1.0 };
            c.set(cx + i as i32 * 8 + x, cy + y, Rgb::hex(*hue).scale(round * tick));
        }
    }
    // ---- and the plate
    let ((x0, y0), w, high) = (px(PLATE), 36, 22);
    // (it is the number that is on their own shell, if there is one on it)
    let (number, kilos) = (misc::number(m.number, 4), format!("{} KG", m.kilos.round().max(1.0) as u32));
    let base = Rgb::hex(if how == How::Slab { 0xA8874A } else { 0x9A9C9A });
    for (x, y) in (0..w * high).map(|i| (i % w, i / w)) {
        let cut = |x: i32, y: i32| (3..13).contains(&y) && x > 2 && shell::written(&number, (x - 3) / 2, (y - 3) / 2) || shell::written(&kilos, x - (w - shell::long(&kilos)) / 2, y - 15);
        let mut q = base.scale(0.86 + 0.16 * h(x / 3, y, 60) - 0.004 * y as f32);
        if tile_value(seed ^ 0x7A, x as f32 / 5.0, y as f32 / 4.0, 64) > 0.74 { q = q.mix(Rgb::hex(0x4A3A2E), 0.45) }
        if cut(x, y) { q = q.scale(0.28) } else if cut(x - 1, y - 1) { q = q.scale(1.22) } else if x == 0 || y == 0 { q = q.scale(1.2) } else if x == w - 1 || y == high - 1 { q = q.scale(0.7) }
        if (x == 2 || x == w - 3) && (y == 2 || y == high - 3) { q = Rgb(26, 24, 26) }
        c.set(x0 + x, y0 + y, q);
    }
}

/// There is room on the picture for everything anybody might have on, and most of those who get here have nothing on any more. What there is of it is moved together,
/// and what is empty is left out: there are a good many of them in a yard.
fn gathered(bits: &mut [Bit], c: Canvas) -> Canvas {
    let q = QUAD as f32;
    let (hx, hy, hw, hh) = (HAIR.0 as f32, HAIR.1 as f32 + q, HAIR.2 as f32, HAIR.3 as f32);
    // from where, how large, and to where
    let parts = [(Vec2::ZERO, Vec2::splat(q), Vec2::ZERO), (Vec2::new(hx, hy), Vec2::new(hw, hh), Vec2::new(q + 1.0, 65.0)), (NEST, Vec2::splat(64.0), Vec2::new(q + 1.0, 0.0)), (CORDS, Vec2::new(28.0, 16.0), Vec2::new(q + 1.0, 106.0)), (PLATE, Vec2::new(18.0, 11.0), Vec2::new(q + 31.0, 106.0))];
    let of = |b: &Bit| { let m = (b.uv[0] + b.uv[1] + b.uv[2] + b.uv[3]) * 0.25; parts.iter().position(|p| m.cmpge(p.0).all() && m.cmple(p.0 + p.1).all()) };
    if bits.iter().any(|b| !b.live && of(b).is_none()) {
        return c;
    }
    for b in bits.iter_mut().filter(|b| !b.live) {
        if let Some(i) = of(b) { let by = parts[i].2 - parts[i].0; b.uv = b.uv.map(|v| v + by) }
    }
    let px = |v: f32| (v * shell::FINE as f32) as i32;
    let mut out = Canvas::new(px(q + 68.0), px(q));
    for (from, size, to) in parts {
        for (x, y) in (0..px(size.y)).flat_map(|y| (0..px(size.x)).map(move |x| (x, y))) {
            out.put(px(to.x) + x, px(to.y) + y, c.get(px(from.x) + x, px(from.y) + y));
        }
    }
    out
}

/// Whatever is lit on somebody goes out, when there is nobody there any more to light it for.
pub fn dark(c: &mut Canvas) {
    for p in c.px.iter_mut().filter(|p| (204..252).contains(&p[3])) {
        *p = Rgb(p[0], p[1], p[2]).scale(0.34).a(255);
    }
}

/// As many faces as there may be on one of them, two triangles each: on a body so many, and on an arm by itself, which is as large as a loaf, a good deal fewer.
fn most(e: f32) -> usize {
    1700 + (2600.0 * ((e - 2.5) / 3.0).clamp(0.0, 1.0)) as usize
}

/// Fold somebody up, and shut the walls on them.
pub fn squeezed(m: &Whole, p: &Press) -> Squeezed {
    let seed = splitmix(p.seed as u64 ^ 0x9E55 ^ (m.number as u64) << 20);
    let mut r = Rng::new(seed);
    let case = Case { how: p.how, half: p.half() * 32.0, e: p.edge as f32 * 0.5 };
    let mut atlas = Canvas::new(m.atlas.w, m.atlas.h + 128);
    atlas.blit(m.atlas, 0, 0);
    if !m.lit {
        dark(&mut atlas);
    }
    strip(&mut atlas, m, p.how, seed);

    // ---- in, and shut
    let all = packed(m, &case, &mut r);
    let mut fine = vec![];
    for b in &all {
        cut(b, case.e * if case.e < 4.5 { 0.19 } else { 0.15 }, &mut fine);
    }
    let walls = Walls::new(&fine, &case, seed);
    // (four faces meet in most corners, and what becomes of one is a good deal of work)
    let mut known: FxHashMap<[i32; 3], (Vec3, f32, bool)> = FxHashMap::default();
    fine.retain_mut(|b| {
        let v = b.p.map(|p| *known.entry((p * 512.0).round().as_ivec3().to_array()).or_insert_with(|| {
            let w = walls.met(p / case.half);
            if w.abs().max_element() < LOST - 0.08 { return (w, 0.0, true) }
            let (p, lit) = walls.bent(w);
            (p, lit, w.abs().max_element() < LOST)
        }));
        for k in 0..4 {
            b.p[k] = v[k].0;
            b.c[k] = b.c[k].map(|c| c * v[k].1);
        }
        !v.iter().all(|v| v.2)
    });
    let first = fine.len();
    let relief = Relief::new(&fine, &atlas);
    heart(&mut fine, &walls, &relief, &atlas, &mut r);
    let own = fine.len();
    let relief = Relief::new(&fine, &atlas);
    if p.how != How::Crumple {
        plate(&mut fine, &relief, &walls, &case, &mut r);
    }
    wires(&mut fine, &relief, &walls, &case, &mut r);

    // ---- what one can see of all that, and no more of it than there is room for
    let mut n = seen(&fine, &atlas);
    // (whoever puts their eye to a gap is to see wire there, and not that there is nothing behind it: of that all of it stays)
    n[first..own].iter_mut().for_each(|n| *n = (*n).max(1));
    let mut by: Vec<usize> = (0..first).filter(|i| n[*i] > 0 && !fine[*i].live).collect();
    let rest = (0..fine.len()).filter(|i| n[*i] > 0 && (*i >= first || fine[*i].live)).count();
    let most = most(case.e);
    if by.len() + rest > most {
        by.sort_by_key(|i| std::cmp::Reverse(n[*i]));
        by[most.saturating_sub(rest)..].iter().for_each(|i| n[*i] = 0);
    }
    // (nobody has seen to it that this one lies on its back)
    let turn = if m.front || p.how != How::Cube { Mat3::IDENTITY } else { any_way_up(&mut r) };
    let mut keep = n.iter();
    fine.retain(|_| keep.next().is_some_and(|n| *n > 0));
    let atlas = gathered(&mut fine, atlas);
    let (mut body, mut face) = (Builder::default(), Builder::default());
    for b in &fine {
        let q: [V; 4] = std::array::from_fn(|k| {
            let c = b.c[k].map(|c| (c * 255.0) as u8);
            V { p: (turn * b.p[k] + Vec3::Y) * case.half, uv: b.uv[k], w: W::one(B::Head), c: if b.live { WHITE } else { [c[0], c[1], c[2], 255] } }
        });
        (if b.live { &mut face } else { &mut body }).quad(q[0], q[1], q[2], q[3]);
    }
    let plan = Vec2::new(atlas.w as f32, atlas.h as f32) / shell::FINE as f32;
    Squeezed { body, face, atlas, plan }
}
/// One of the four and twenty ways a cube can lie.
fn any_way_up(r: &mut Rng) -> Mat3 {
    let q = |n: usize| n as f32 * FRAC_PI_2;
    let up = match r.below(6) { i @ 0..=3 => Quat::from_rotation_x(q(i)), i => Quat::from_rotation_z(q(i * 2 - 7)) };
    let m = Mat3::from_quat(up * Quat::from_rotation_y(q(r.below(4))));
    // (exactly so: it is multiplied with nothing but noughts and ones)
    Mat3::from_cols(m.x_axis.round(), m.y_axis.round(), m.z_axis.round())
}

#[cfg(test)]
mod tests {
    use super::super::code::Cast;
    use super::super::form::{self, Figure, Loose};
    use super::super::{book, Class, Droid};
    use super::*;
    use crate::body::build::{PersonLook, PersonMesh};
    use crate::body::mesh::Surf;

    const HOWS: [How; 3] = [How::Cube, How::Slab, How::Crumple];

    fn new(c: Class, i: u8, seed: u64) -> Droid {
        let mut d = Droid::new(c, i, &mut Rng::new(seed));
        d.head.soul = 7;
        d
    }
    /// Somebody in the press, with all that is still on them.
    fn shut(mut d: Droid, how: How, seed: u32) -> Droid {
        let press = Press::of(how, d.mass(), seed);
        let with = d.take(Seat::Torso);
        d.press = Some(Box::new(Pressed { press, with, out: false }));
        d
    }
    fn doll(d: &Droid) -> PersonMesh {
        let f = Figure::of(d, Cast::plain(), 0.9);
        let look = PersonLook { pheno: d.model().build.person(0.0), cond: crate::body::shape::Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: Default::default(), seed: 5, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: None };
        form::build(&look, &f)
    }
    /// The same as it lies there, in the space of the box: the middle of its underside at nought.
    fn as_it_lies(m: &PersonMesh, how: How) -> [Surf; 2] {
        [&m.body, &m.face].map(|s| {
            let q = (Press { how, edge: 10, seed: 0 }).own();
            Surf { pos: s.pos.iter().map(|p| (q * Vec3::from(*p)).into()).collect(), nrm: s.nrm.iter().map(|p| (q * Vec3::from(*p)).into()).collect(), ..s.clone() }
        })
    }
    fn part(l: &Loose) -> [Surf; 2] {
        [&l.body, &l.face].map(|s| Surf { pos: s.pos.iter().map(|p| (Vec3::from(*p) + l.mid).into()).collect(), ..s.clone() })
    }
    /// The head was left out of it. It stands on the block, by the end of its neck, and nothing of it has been bent; and it looks over the edge.
    #[test]
    fn a_head_is_left_out() {
        for (n, c) in Class::ALL.into_iter().enumerate() {
            for k in 0..3u8 {
                let mut d = shut(new(c, k * 5, 40 + k as u64), How::Cube, 9 + n as u32);
                let all = doll(&d);
                d.press.as_mut().expect("pressed").out = true;
                let m = doll(&d);
                let q = d.press.as_deref().expect("pressed");
                let (top, head) = (q.press.half().y * 2.0, d.head.shape().only_head());
                let high = |m: &PersonMesh| m.body.pos.iter().chain(&m.face.pos).map(|q| q[1]).fold(f32::MIN, f32::max);
                assert!(high(&all) < top + 0.1 && high(&m) > top + 0.6 * head.head_h / 32.0, "{c:?} {k}: {} and {} over {top}", high(&all), high(&m));
                assert!(!m.face.pos.is_empty() && m.face.pos.iter().all(|q| q[1] > top - 0.08), "{c:?} {k}: the face is in there with the rest");
                assert!(m.body.uv.iter().flatten().all(|v| (-0.002..=1.002).contains(v)) && m.atlas.w > all.atlas.w, "{c:?} {k}: it is painted on nothing");
                let b = q.brow(&head);
                assert!(b.y > top && b.z < 0.0 && m.shape.chin == 0.0 && m.shape.h > all.shape.h);
                assert_ne!(Figure::of(&d, Cast::plain(), 0.9).key(), { let mut o = d.clone(); o.press.as_mut().expect("pressed").out = false; Figure::of(&o, Cast::plain(), 0.9).key() });
            }
        }
    }

    /// It fills the box it says it does, and no more of the world than that; and it is not dearer to draw than whoever it was.
    fn fits(s: &[Surf; 2], p: &Press, what: &str) {
        let h = p.half();
        let (lo, hi) = s.iter().flat_map(|s| &s.pos).fold((Vec3::MAX, Vec3::MIN), |(a, b), q| (a.min(Vec3::from(*q)), b.max(Vec3::from(*q))));
        assert!(s.iter().flat_map(|s| &s.pos).all(|q| Vec3::from(*q).is_finite()), "{what}: it is nowhere");
        let (a, b) = (lo + Vec3::Y * -h.y, hi + Vec3::Y * -h.y);
        assert!(a.cmpge(-h - 0.001).all() && b.cmple(h + 0.001).all(), "{what}: from {a} to {b}, in a box of {h}");
        let least = if p.how == How::Crumple { 0.80 } else { 0.90 };
        assert!((b - a).cmpge(h * 2.0 * least).all(), "{what}: {} of it, and room for {}", b - a, h * 2.0);
        let tris = s.iter().map(|s| s.idx.len() / 3).sum::<usize>();
        assert!((1500..=9000).contains(&tris), "{what}: {tris} triangles");
        for uv in s.iter().flat_map(|s| &s.uv) {
            assert!(uv.iter().all(|v| (-0.003..=1.003).contains(v)), "{what}: {uv:?}");
        }
    }
    /// Whoever looks at the middle of it, from wherever they stand, sees something on this side of the middle.
    fn shuts(s: &[Surf; 2], ink: &Canvas, p: &Press, what: &str) {
        let h = p.half();
        let mut bits = vec![];
        for (s, live) in s.iter().zip([false, true]) {
            for t in s.idx.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| (Vec3::from(s.pos[t[k] as usize]) - Vec3::Y * h.y) / h);
                let [u, v, w] = [0, 1, 2].map(|k| Vec2::from(s.uv[t[k] as usize]) * Vec2::new(ink.w as f32, ink.h as f32) / shell::FINE as f32);
                bits.push(Bit { live, ..Bit::new([a, b, c, c], [u, v, w, w]) });
            }
        }
        let mut r = Rng::new(11);
        let mut g = Glance::new(80);
        // (what somebody's hand has gone round is less in the middle than at the ends)
        let wide = if p.how == How::Crumple { 0.26 } else { 0.36 };
        for _ in 0..40 {
            let d = Vec3::new(r.gauss(), r.gauss(), r.gauss()).normalize();
            let u = d.any_orthonormal_vector();
            g.look(&bits, ink, [d, u, d.cross(u)], wide);
            let through = g.deep.iter().filter(|z| **z < 0.0).count();
            assert!(through == 0, "{what}: from {d} one sees into it, or through it, in {through} places of {}", g.deep.len());
        }
    }

    /// Anybody, in any press, whole and with things missing; and any piece of anybody.
    #[test]
    fn a_box_and_nothing_beside_it() {
        let mut n = 0;
        for c in Class::ALL {
            for i in (0..book::models(c).len() as u8).step_by(7) {
                for (k, how) in HOWS.into_iter().enumerate() {
                    let mut d = new(c, i, 40 + i as u64);
                    for s in Seat::LIMBS.into_iter().filter(|s| (i as usize + k + s.i()) % 3 == 0) {
                        d.take(s);
                    }
                    let d = shut(d, how, n);
                    let p = d.press.as_ref().expect("it has just been in there").press;
                    let what = format!("{} {how:?}", d.model().id);
                    let m = doll(&d);
                    let s = as_it_lies(&m, how);
                    fits(&s, &p, &what);
                    shuts(&s, &m.atlas, &p, &what);
                    let size = Vec3::new(m.shape.head_w, m.shape.head_h, m.shape.head_d) / 32.0;
                    assert!((size - p.half() * 2.0).length() < 0.001 && (m.shape.h / 32.0 - size.y).abs() < 0.001, "{what}: whoever has to let it roll is told that it is {size}");
                    n += 1;
                }
                // a trunk; a trunk and two legs; an arm; a leg; a head with nobody in it
                let mut d = new(c, i, 90 + i as u64);
                let mut v: Vec<Lump> = [Seat::ArmL, Seat::LegR, Seat::Head].iter().filter_map(|s| d.limb(*s)).map(|l| Lump::from(super::super::Limb { soul: 0, ..*l })).collect();
                (d.take(Seat::ArmL), d.take(Seat::ArmR));
                v.extend(d.clone().take(Seat::Torso));
                (d.take(Seat::LegL), d.take(Seat::LegR));
                v.extend(d.take(Seat::Torso));
                for (k, l) in v.iter().enumerate() {
                    let p = Press::of(HOWS[(n as usize + k) % 3], l.mass(), n + k as u32);
                    let what = format!("{} {:?}", l.label(), p.how);
                    let q = form::pressed(l, &p);
                    fits(&part(&q), &p, &what);
                    shuts(&part(&q), &q.atlas, &p, &what);
                    assert!((q.hi - p.half()).length() < 1e-4 && (q.lo + p.half()).length() < 1e-4 && q.mid == Vec3::Y * p.half().y, "{what}");
                }
            }
        }
        assert!(n > 40);
    }

    /// Whoever is looked at twice is the same both times, and nobody is anybody else: not another of the same model, nor the same one if it had been put in
    /// otherwise.
    #[test]
    fn one_knows_whose_it_is() {
        let of = |c: Class, i: u8, seed: u64, press: u32| { let m = doll(&shut(new(c, i, seed), How::Cube, press)); (m.body.pos, m.body.idx, m.atlas.px) };
        let a = of(Class::Fembot, 3, 1, 9);
        assert!(a == of(Class::Fembot, 3, 1, 9), "it is somebody else the next time one looks");
        for (what, b) in [("another of the same make", of(Class::Fembot, 3, 2, 9)), ("another make", of(Class::Fembot, 4, 1, 9)), ("another time", of(Class::Fembot, 3, 1, 10))] {
            assert!(a.0 != b.0 && a.2 != b.2, "{what} looks the same");
        }
        // (and it is in its own paint: most of what is painted on it is there already on whoever it was)
        let d = new(Class::Labor, 2, 3);
        let was = doll(&d).atlas;
        let known: rustc_hash::FxHashSet<[u8; 3]> = was.px.iter().filter(|p| p[3] > 127).map(|p| [p[0] / 24, p[1] / 24, p[2] / 24]).collect();
        let now = doll(&shut(d, How::Cube, 4)).atlas;
        let all: Vec<_> = now.px.iter().filter(|p| p[3] > 127).collect();
        let same = all.iter().filter(|p| known.contains(&[p[0] / 24, p[1] / 24, p[2] / 24])).count();
        assert!(same * 10 > all.len() * 7, "{same} of {} colours are anybody's it knew", all.len());
    }

    /// If there is somebody in there one side of it is their face: in front, or on top of it if it is flat; looking out; and nothing is before their eyes.
    #[test]
    fn somebody_looks_out_of_it() {
        for c in Class::ALL {
            for i in (0..book::models(c).len() as u8).step_by(5) {
                for how in HOWS {
                    let d = shut(new(c, i, 7 + i as u64), how, i as u32);
                    let m = doll(&d);
                    let what = format!("{} {how:?}", d.model().id);
                    let half = d.press.as_ref().expect("pressed").press.half();
                    let [body, face] = as_it_lies(&m, how);
                    assert!(face.idx.len() >= 60, "{what} has no face");
                    // (as they themselves have it, it is in front, whatever they have been made into)
                    let (mut n, mut mid, mut all) = (Vec3::ZERO, Vec3::ZERO, 0.0);
                    for t in m.face.idx.chunks_exact(3) {
                        let [a, b, z] = [0, 1, 2].map(|k| Vec3::from(m.face.pos[t[k] as usize]));
                        let x = (z - a).cross(b - a);
                        (n, mid, all) = (n + x, mid + (a + b + z) / 3.0 * x.length(), all + x.length());
                    }
                    // (one of them had hers drawn from behind, and nobody can tell: a face is painted on both sides)
                    assert!(n.normalize().z.abs() > 0.8, "{what} looks to {}", n.normalize());
                    let far = if how == How::Slab { half.y * 2.0 } else { half.z };
                    assert!(-mid.z / all > 0.52 * far, "{what}: its face is {:.3} m in front of the middle, of {far:.3}", -mid.z / all);
                    assert!(m.body.bone.iter().chain(&m.face.bone).all(|b| b[0] as usize == B::Head.i()) && m.body.wgt.iter().chain(&m.face.wgt).all(|w| w[0] == 1.0), "{what}: something of it hangs on another bone");
                    // how much of what one sees from before it is face, where the face is
                    let front = if how == How::Slab { T } else { F };
                    let mut bits: Vec<Bit> = vec![];
                    for (s, live) in [(&body, false), (&face, true)] {
                        for t in s.idx.chunks_exact(3) {
                            let [a, b, c] = [0, 1, 2].map(|k| (Vec3::from(s.pos[t[k] as usize]) - Vec3::Y * half.y) / half);
                            let [u, v, w] = [0, 1, 2].map(|k| Vec2::from(s.uv[t[k] as usize]) * Vec2::new(m.atlas.w as f32, m.atlas.h as f32) / shell::FINE as f32);
                            bits.push(Bit { live, ..Bit::new([a, b, c, c], [u, v, w, w]) });
                        }
                    }
                    let mut g = Glance::new(90);
                    g.look(&bits, &m.atlas, WALLS[front], 1.0);
                    let seen = g.who.iter().filter(|w| **w != u32::MAX && bits[**w as usize].live).count();
                    let faces: Vec<Bit> = bits.iter().filter(|b| b.live).copied().collect();
                    g.look(&faces, &m.atlas, WALLS[front], 1.0);
                    let there = g.who.iter().filter(|w| **w != u32::MAX).count();
                    assert!(seen as f32 > 0.45 * there as f32, "{what}: one sees {seen} of {there} points of its face");
                }
                // (and that is where it stays, when there is nobody behind it any more)
                if i > 0 {
                    continue;
                }
                let mut d = shut(new(c, i, 7 + i as u64), How::Cube, i as u32);
                d.head.first = d.head.soul;
                let was = doll(&d).body.pos;
                d.head.soul = 0;
                assert!(doll(&d).body.pos == was, "{} turns over when they die in there", d.model().id);
            }
        }
    }

    /// Whoever is under a hammer lies on their back along it, their head to -x, and that is how they lie when it goes up again: their face at that end of it, and
    /// each arm and each leg on its own side. (`world::rigs::hammer::along_it`.)
    #[test]
    fn a_slab_lies_as_they_lay() {
        let back = Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_z(FRAC_PI_2);
        let (head, right) = (back * Vec3::Y, back * Vec3::X);
        assert!((head - Vec3::NEG_X).length() < 1e-5 && (right - Vec3::Z).length() < 1e-5);
        for c in Class::ALL {
            let m = (0..book::models(c).len() as u8).find(|i| book::model(c, *i).arms && book::model(c, *i).gear.legs());
            let Some(i) = m else { continue };
            // (one arm may lie across their breast, and there are wires and a plate somewhere on it: on the whole, then)
            let mut apart = 0.0;
            for k in 0..4 {
                let of = |but: Option<Seat>| {
                    let mut d = new(c, i, 31);
                    Seat::LIMBS.into_iter().filter(|s| Some(*s) != but).for_each(|s| { d.take(s); });
                    let mut d = shut(d, How::Slab, k);
                    // (what it weighs is not to make any difference here)
                    d.press.as_mut().expect("pressed").press.edge = 12;
                    let [body, face] = as_it_lies(&doll(&d), How::Slab);
                    let mid = |s: &Surf| s.pos.iter().map(|p| Vec3::from(*p)).sum::<Vec3>() / s.pos.len() as f32;
                    (mid(&body), mid(&face), d.press.expect("pressed").press.half())
                };
                let (_, face, half) = of(None);
                assert!((0.45..0.86).contains(&(face.dot(head) / half.x)), "{c:?} {k}: their face is at {face} on a slab of {half}");
                for (l, r) in [(Seat::ArmL, Seat::ArmR), (Seat::LegL, Seat::LegR)] {
                    let far = (of(Some(r)).0 - of(Some(l)).0).dot(right) / half.z;
                    apart += far;
                }
            }
            assert!(apart > 0.4, "{c:?}: {apart:.2}: their left is not on their left");
        }
    }

    /// Nobody in, and nothing lit; it hangs by the neck, and its hands are where the yoke has them.
    #[test]
    fn nobody_is_in() {
        let lit = |c: &Canvas| c.px.iter().filter(|p| (204..252).contains(&p[3])).count();
        let mut n = 0;
        for c in Class::ALL {
            for i in (1..book::models(c).len() as u8).step_by(5) {
                let mut d = new(c, i, 60 + i as u64);
                (d.head.soul, d.on) = (0, false);
                let q = form::husked(&d);
                let what = d.model().id;
                assert!(lit(&q.atlas) == 0 && lit(&q.mien) == 0, "{what}: there is light in it");
                let v = |p: &[f32; 3]| (Vec3::from(*p) + q.mid) * 32.0;
                let load = crate::world::rig::cargo(&d, 0.0);
                let (low, high) = q.body.pos.iter().map(|p| v(p).y).fold((f32::MAX, f32::MIN), |a, y| (a.0.min(y), a.1.max(y)));
                assert!(high > 0.55 * load.head[0] && high < 40.0 && low < -1.5 && low > -110.0, "{what}: it hangs from {high:.0} to {low:.0} texels");
                let held = crate::life::mill::view::yoked(&load);
                for (k, s) in [Seat::ArmL, Seat::ArmR].into_iter().enumerate().filter(|s| d.has(s.1)) {
                    let Some(at) = held.at[k] else { continue };
                    let hand = B::arm(s.side())[3].i();
                    let near = (0..q.body.pos.len()).filter(|j| q.body.bone[*j][0] as usize == hand && q.body.wgt[*j][0] > 0.9).map(|j| (v(&q.body.pos[j]) - at).length()).fold(f32::MAX, f32::min);
                    assert!(near < 6.0, "{what}: its {} is {near:.1} texels from the cuff", s.name());
                    n += 1;
                }
                // and pressed: whoever never was anybody lies as it fell, and has no light in it either
                let p = shut(d, How::Cube, i as u32);
                let q = form::husked(&p);
                let half = p.press.as_ref().expect("pressed").press.half();
                assert!(lit(&q.atlas) == 0 && lit(&q.mien) == 0 && (q.hi - half).length() < 1e-4, "{what}");
            }
        }
        assert!(n > 12);
    }

    /// Let go of over a floor, and spinning, it is on one side of itself before long, on the ground and not in it; it has not gone far, as a head would have, and it
    /// has not hopped about.
    #[test]
    fn it_comes_down_like_a_box() {
        use crate::life::tumble::{tumble, Fall, Round};
        let floor: Vec<[f32; 6]> = (-6..6).flat_map(|x| (-6..6).map(move |z| [x as f32, -1.0, z as f32, x as f32 + 1.0, 0.0, z as f32 + 1.0])).collect();
        for (how, kilos) in [(How::Cube, 48.0), (How::Cube, 3.0), (How::Cube, 420.0), (How::Slab, 48.0), (How::Slab, 6.0), (How::Crumple, 60.0)] {
            let p = Press::of(how, kilos, 5);
            let s = p.stone(kilos);
            let tall = [s.low(Quat::IDENTITY), s.high(Quat::IDENTITY) - 2.0 * p.half().y];
            assert!(tall.iter().all(|v| v.abs() < 0.001) && s.mass == kilos, "{how:?}, {kilos} kg: {tall:?} beside {}", p.half());
            for k in 0..10 {
                let a = k as f32 * 0.7;
                let mut f = Fall::new(Vec3::new(0.3, 0.9, 0.2), Quat::from_euler(glam::EulerRot::YXZ, a, 0.3 * a, 0.9 * a));
                (f.vel, f.spin) = (Vec3::new(a.cos(), 0.4, a.sin()) * 1.2, Vec3::new(a.sin(), 0.5, a.cos()) * 3.0);
                let (mut t, mut hops) = (0.0, 0);
                loop {
                    let mut knocks = vec![];
                    let up = f.vel.y;
                    let done = tumble(&s, &mut f, &mut Round { boxes: &floor, posts: &[], wet: &mut |_| false }, 0.05, &mut knocks);
                    hops += (up < -0.2 && f.vel.y > 0.9) as i32;
                    t += 0.05;
                    if done || t > 12.0 { break }
                }
                let down = f.turn.inverse() * Vec3::NEG_Y;
                assert!(t < 9.0 && down.abs().max_element() > 0.98, "{how:?}, {kilos} kg, {k}: {t:.1} s, and it stands on an edge of itself: {down}");
                assert!((f.at.y + s.low(f.turn)).abs() < 0.02 && f.at.with_y(0.0).length() < 2.6 && hops <= 2, "{how:?}, {kilos} kg, {k}: {} over the ground, {hops} hops, at {}", f.at.y + s.low(f.turn), f.at);
            }
        }
    }

    /// The four and twenty ways a cube lies are all different, and none of them turns it inside out.
    #[test]
    fn any_way_up_is_a_way_up() {
        let mut r = Rng::new(3);
        let mut v: Vec<[i32; 9]> = (0..900).map(|_| any_way_up(&mut r)).map(|m| { assert!((m.determinant() - 1.0).abs() < 1e-6); m.to_cols_array().map(|x| x as i32) }).collect();
        v.sort_unstable();
        v.dedup();
        assert_eq!(v.len(), 24);
    }
}
