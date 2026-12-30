//! The head of one of them in the pieces that it is put together from: for the copyist, who builds a second one before the eyes of the first
//! (`life::double`).
//!
//! It is the head that `form` draws, to the last corner of it, and cut up. What stands in the pot is an iron skull; then come two eyes, the
//! back of the shell, the crown, both cheeks, the jaw, the plate with the face on it, and the hair in bunches, from the nape round to the
//! forehead. Which corner belongs to which is written into it, in a number that nobody else has any use for (`COLOR.a`): so it is one mesh,
//! and a matrix for each piece. When every one of them is at home there is nothing to be seen that was not there all along, and the doll that
//! takes over at that moment is the same mesh.
//!
//! And the face is painted in order ([`Strokes`]): the ground, the cheeks, the lids, the brows; the mouth last. Where the brush has not been one
//! sees what the plate is made of, and what somebody has drawn on it in pencil. What is a lid on this face, and what is a brow, nobody has written
//! down for every make there is. The painter is asked: what changes when the eyes are shut is a lid, and what changes when it smiles is a mouth.

use super::code::Cast;
use super::form::{self, Figure};
use super::kit::{Clad, Dab, Kit};
use super::shell;
use super::{Class, Limb, Seat};
use crate::body::face::{self, FaceLook, FaceState, FACE};
use crate::body::mesh::{Builder, Hair, Surf, V, W, WHITE};
use crate::body::paint::ATLAS;
use crate::body::shape::{Shape, PX};
use crate::body::skeleton::{Rest, B};
use crate::color::{Canvas, Rgb};
use crate::rng::hash01;
use glam::{Affine3A, Quat, Vec2, Vec3};
use rustc_hash::FxHashMap;

/// How many pieces there may be, and which is which. (Those are for good: a score names them by their numbers.)
pub const PIECES: usize = 24;
/// what is under the shell: all that there is of it when it comes up out of the pot
pub const FRAME: usize = 0;
/// their left, and their right
pub const EYES: [usize; 2] = [1, 2];
pub const BACK: usize = 3;
pub const CROWN: usize = 4;
pub const CHEEKS: [usize; 2] = [5, 6];
pub const JAW: usize = 7;
/// with the face on it
pub const PLATE: usize = 8;
/// what the hair is sewn to; and the hair, bunch by bunch, from the nape round to the forehead. What is tied into it comes last
pub const CAP: usize = 9;
pub const LOCKS: std::ops::RangeInclusive<usize> = 10..=22;

/// Somebody's head, taken to pieces.
#[derive(Clone)]
pub struct HeadKit {
    pub class: Class,
    /// metres, the end of the neck at nought, and it looks to -z (as `world::berths::seat_at` has it): so all of it is at home where the neck is.
    /// The last number of each colour says which piece a corner belongs to
    pub body: Surf,
    /// the plate itself, on which the face goes: all of it belongs to `PLATE`
    pub face: Surf,
    pub atlas: Canvas,
    /// for the painter of all faces (`body::face::paint`), or for whoever paints one little by little (`Strokes::paint`)
    pub look: FaceLook,
    /// the middle of each piece as it lies at home, and half of what it measures; nothing, where this head has no such piece
    pub mid: [Option<Vec3>; PIECES],
    pub half: [Vec3; PIECES],
    /// where a bunch of hair goes in; of everything else its middle
    pub root: [Vec3; PIECES],
    /// a cage, a glass, a pot with something growing in it: one can see right through it when it is finished, and there is no iron skull in the doll that takes
    /// over then. So whoever draws this leaves out `FRAME` and `EYES` from the moment at which the plate is on
    pub sees_through: bool,
}

impl HeadKit {
    pub fn has(&self, piece: usize) -> bool {
        self.mid.get(piece).is_some_and(|m| m.is_some())
    }
    /// The pieces in the order in which they go on.
    pub fn order(&self) -> Vec<usize> {
        (0..PIECES).filter(|i| self.has(*i)).collect()
    }
    /// Every piece where its matrix puts it, for whoever has no other way to draw it: what is not in `at` is at home.
    pub fn posed(&self, at: &[(usize, Affine3A)]) -> (Surf, Surf) {
        let moved = |s: &Surf| {
            let mut s = s.clone();
            for i in 0..s.pos.len() {
                if let Some((_, m)) = at.iter().find(|q| q.0 == s.col[i][3] as usize) {
                    s.pos[i] = m.transform_point3(s.pos[i].into()).into();
                    s.nrm[i] = m.transform_vector3(s.nrm[i].into()).normalize_or(Vec3::Y).into();
                }
            }
            s
        };
        (moved(&self.body), moved(&self.face))
    }
}

/// The face of it by itself, with such a look: as somebody has kept it in mind.
pub fn face_of(head: &Limb, cast: Cast, st: &FaceState) -> Canvas {
    let f = Figure { head: Some(*head), torso: None, limbs: [None; 4], cast, on: true, charge: 1.0, dread: 0.0, pressed: None, free: false };
    face::paint(&form::face_of(&f, head.seed as u64), st)
}

/// The head as `form` draws it, taken to pieces. (Some sixty milliseconds: for a thread that has the time.)
pub fn kit_of(head: &Limb, cast: Cast) -> HeadKit {
    let f = Figure { head: Some(*head), torso: None, limbs: [None; 4], cast, on: true, charge: 1.0, dread: 0.0, pressed: None, free: false };
    let m = form::make(&f, None, head.seed as u64);
    let look = form::face_of(&f, head.seed as u64);
    let s = &m.shape;
    let (mut b, mut plate, mut atlas) = (m.body, m.face, m.atlas);
    let room = Room::of(s);

    let mut of = sorted(&b, &room);
    let sees_through = shut(&b, &of, &plate, &room) < 0.80;
    if sees_through {
        // (what stands in there stands in there when it is finished as well)
        of.iter_mut().filter(|p| **p == FRAME as u8).for_each(|p| *p = JAW as u8);
    }
    // ---- it is dark on the other side of a shell, and it has another side as long as somebody has it in his hand
    let skull = Hollow::of(&b, &of, &plate, &room);
    if !shell::open(head) {
        line_it(&mut b, &mut of, s);
    }
    back_of_the_plate(&mut b, &mut of, &plate, s);
    // ---- and what is inside
    let eyes = where_the_eyes_are(&look, &plate, &room);
    inside(&mut b, &mut of, head, cast, s, &m.rest, &eyes, &skull, &room);
    swatches(&mut atlas, head.seed as u64);

    for (q, p) in b.v.chunks_exact_mut(4).zip(&of) {
        q.iter_mut().for_each(|v| v.c[3] = *p);
    }
    plate.v.iter_mut().for_each(|v| v.c[3] = PLATE as u8);
    let scale = 1.0 / PX;
    let (body, front) = (b.finish(form::FACET, scale, Vec2::splat(ATLAS as f32)), plate.finish(form::FACET, scale, Vec2::splat(FACE as f32)));
    let mut kit = HeadKit { class: head.class, body, face: front, atlas, look, mid: [None; PIECES], half: [Vec3::ZERO; PIECES], root: [Vec3::ZERO; PIECES], sees_through };
    kit.measure();
    kit
}

impl HeadKit {
    fn measure(&mut self) {
        let mut lo = [Vec3::splat(f32::MAX); PIECES];
        let mut hi = [Vec3::splat(f32::MIN); PIECES];
        for s in [&self.body, &self.face] {
            for (p, c) in s.pos.iter().zip(&s.col) {
                let i = c[3] as usize;
                (lo[i], hi[i]) = (lo[i].min(Vec3::from(*p)), hi[i].max(Vec3::from(*p)));
            }
        }
        for i in 0..PIECES {
            if lo[i].x <= hi[i].x {
                self.mid[i] = Some((lo[i] + hi[i]) * 0.5);
                self.half[i] = (hi[i] - lo[i]) * 0.5;
                self.root[i] = (lo[i] + hi[i]) * 0.5;
            }
        }
        // (hair goes in by its upper end)
        for i in LOCKS {
            let top = hi[i].y - 0.25 * (hi[i].y - lo[i].y).min(0.10);
            let (mut sum, mut n) = (Vec3::ZERO, 0.0);
            for (p, c) in self.body.pos.iter().zip(&self.body.col).filter(|q| q.1[3] as usize == i && q.0[1] >= top) {
                let _ = c;
                sum += Vec3::from(*p);
                n += 1.0;
            }
            if n > 0.0 {
                self.root[i] = sum / n;
            }
        }
    }
}

// ---------------------------------------------------------------- which corner belongs to what

/// The head measured in thirteenths of itself, as hair is, and everything else about a face: right, up from the chin, and back.
struct Room {
    chin: f32,
    hk: f32,
    wide: f32,
    deep: f32,
}
impl Room {
    fn of(s: &Shape) -> Room {
        Room { chin: s.chin, hk: s.head_h / 13.0, wide: s.head_w / 13.0, deep: s.head_d / 13.0 }
    }
    fn at(&self, p: Vec3) -> Vec3 {
        Vec3::new(p.x / self.wide, (p.y - self.chin) / self.hk, (p.z + 0.35 * self.hk) / self.deep)
    }
    fn to(&self, q: Vec3) -> Vec3 {
        Vec3::new(q.x * self.wide, self.chin + q.y * self.hk, q.z * self.deep - 0.35 * self.hk)
    }
}

/// One solid of all that it is built of: whatever hangs together.
#[derive(Clone, Copy)]
struct Solid {
    lo: Vec3,
    hi: Vec3,
}

/// Where a part of the shell belongs that has its middle there.
fn belongs(c: Vec3) -> usize {
    if c.z < -5.35 {
        PLATE
    } else if c.y > 10.0 {
        CROWN
    } else if c.y < 3.3 {
        JAW
    } else if c.z > 2.0 {
        BACK
    } else {
        CHEEKS[(c.x > 0.0) as usize]
    }
}

/// Every quad of it, and which piece it goes with.
fn sorted(b: &Builder, room: &Room) -> Vec<u8> {
    let nq = b.v.len() / 4;
    let mut of = vec![u8::MAX; nq];
    // ---- the hair, as far as whoever sewed it on has written down which is which
    let mut locks: Vec<(f32, usize, usize)> = vec![];
    let tied = b.hair.iter().any(|h| h.2 == Hair::Tied && h.1 > h.0);
    for (from, to, what) in &b.hair {
        let (from, to) = (*from as usize / 4, *to as usize / 4);
        if from >= to {
            continue;
        }
        match what {
            Hair::Sewn => of[from..to].fill(CAP as u8),
            Hair::Tied => of[from..to].fill(*LOCKS.end() as u8),
            Hair::Lock => {
                let c = b.v[from * 4..to * 4].iter().map(|v| v.p).sum::<Vec3>() / ((to - from) * 4) as f32;
                let c = room.at(c);
                // (from the nape upwards, and then round to the front: a fringe is the last thing that anybody cuts)
                locks.push((-c.z + 0.30 * c.y.clamp(0.0, 14.0), from, to));
            }
        }
    }
    locks.sort_by(|a, b| a.0.total_cmp(&b.0));
    let room_for = LOCKS.count() - tied as usize;
    let all: usize = locks.iter().map(|l| l.2 - l.1).sum();
    let (mut n, mut gone) = (0usize, 0usize);
    for (k, (_, from, to)) in locks.iter().enumerate() {
        // as many to a bunch as make all of them about as thick, and never an empty one
        let due = (gone * room_for / all.max(1)).min(room_for - 1);
        let left = locks.len() - k;
        n = if locks.len() <= room_for { k } else { n.max(due).max(room_for.saturating_sub(left)) };
        of[*from..*to].fill((*LOCKS.start() + n) as u8);
        gone += to - from;
    }
    // ---- the rest: what hangs together, is together, as long as it is small. The shell itself is cut where a shell is cut
    let whole = solids(b, &of);
    for (q, s) in whole.iter().enumerate() {
        let Some(s) = s else { continue };
        let (lo, hi) = (room.at(s.lo), room.at(s.hi));
        let (mid, size) = ((lo + hi) * 0.5, hi - lo);
        let own = b.v[q * 4..q * 4 + 4].iter().map(|v| room.at(v.p)).sum::<Vec3>() * 0.25;
        let small = size.max_element() < 5.4;
        let buried = lo.cmpgt(Vec3::new(-5.95, 0.2, -6.15)).all() && hi.cmplt(Vec3::new(5.95, 12.4, 6.05)).all();
        of[q] = if small && buried && mid.z < -3.4 && (4.5..9.5).contains(&mid.y) && size.min_element() > 1.6 && mid.x.abs() > 1.2 {
            // (one of the balls that can be seen through a hole in her)
            EYES[(mid.x > 0.0) as usize]
        } else if buried && size.x > 5.0 && hi.z < -2.2 {
            // (the box that the glass sits in)
            PLATE
        } else if buried || small && mid.y < 0.45 && mid.x.abs() < 2.4 && mid.z.abs() < 3.2 || hi.y < 0.75 && size.x < 6.0 {
            // (or the end of it, that goes over a neck)
            FRAME
        } else {
            belongs(if small { mid } else { own })
        } as u8;
    }
    of
}

/// For every quad that is nobody's hair, the solid that it is part of.
fn solids(b: &Builder, of: &[u8]) -> Vec<Option<Solid>> {
    fn top(up: &mut [u32], mut i: u32) -> u32 {
        while up[i as usize] != i {
            up[i as usize] = up[up[i as usize] as usize];
            i = up[i as usize];
        }
        i
    }
    let n = of.len();
    let mut up: Vec<u32> = (0..n as u32).collect();
    let mut seen: FxHashMap<(i32, i32, i32), u32> = FxHashMap::default();
    let key = |p: Vec3| ((p.x * 48.0).round() as i32, (p.y * 48.0).round() as i32, (p.z * 48.0).round() as i32);
    for q in (0..n).filter(|q| of[*q] == u8::MAX) {
        for v in &b.v[q * 4..q * 4 + 4] {
            let first = *seen.entry(key(v.p)).or_insert(q as u32);
            let (a, c) = (top(&mut up, first), top(&mut up, q as u32));
            up[a as usize] = c;
        }
    }
    let mut size: FxHashMap<u32, Solid> = FxHashMap::default();
    for q in (0..n).filter(|q| of[*q] == u8::MAX) {
        let r = top(&mut up, q as u32);
        let s = size.entry(r).or_insert(Solid { lo: Vec3::splat(f32::MAX), hi: Vec3::splat(f32::MIN) });
        for v in &b.v[q * 4..q * 4 + 4] {
            (s.lo, s.hi) = (s.lo.min(v.p), s.hi.max(v.p));
        }
    }
    (0..n).map(|q| (of[q] == u8::MAX).then(|| size[&top(&mut up, q as u32)])).collect()
}

/// Of all the ways out of the middle of a head, how many end at the inside of it: 1 a pot with its lid on .. 0 nothing there at all.
fn shut(b: &Builder, of: &[u8], plate: &Builder, room: &Room) -> f32 {
    let c = room.to(Vec3::new(0.0, 6.8, -0.4));
    let shell = |p: u8| (BACK..=PLATE).contains(&(p as usize));
    let quads: Vec<[Vec3; 4]> = b.v.chunks_exact(4).zip(of).filter(|q| shell(*q.1)).map(|q| q.0).chain(plate.v.chunks_exact(4)).map(|q| [0, 1, 2, 3].map(|i| q[i].p - c)).filter(|q| (q[2] - q[0]).cross(q[3] - q[1]).length() > 0.4).collect();
    let hits = |d: Vec3| quads.iter().any(|q| [[0, 1, 2], [0, 2, 3]].iter().any(|t| {
        let [a, b, c] = t.map(|i| q[i]);
        let n = (b - a).cross(c - a);
        let k = n.dot(d);
        if k.abs() < 1e-6 { return false }
        let far = n.dot(a) / k;
        if far <= 0.0 { return false }
        let p = d * far;
        let s = [(b - a).cross(p - a).dot(n), (c - b).cross(p - b).dot(n), (a - c).cross(p - c).dot(n)];
        s.iter().all(|v| *v >= -1e-3)
    }));
    const N: usize = 160;
    let n = (0..N).filter(|i| {
        // (evenly over a ball, but not straight down: there the neck is)
        let y = 1.0 - 1.62 * (*i as f32 + 0.5) / N as f32;
        let (r, a) = ((1.0 - y * y).max(0.0).sqrt(), *i as f32 * 2.399_963);
        hits(Vec3::new(r * a.cos(), y, r * a.sin()))
    }).count();
    n as f32 / N as f32
}

/// How much room there is inside a head, row by row from the chin up, in thirteenths: half as wide, how far to the front, how far to the back; and
/// where the lid of it is. What stands in there has been made to go in.
struct Hollow {
    row: [[f32; 3]; 14],
    top: f32,
}
impl Hollow {
    fn of(b: &Builder, of: &[u8], plate: &Builder, room: &Room) -> Hollow {
        // (the shell and the plate are looked at from the inside, point by point: what is as large as a hand may lean)
        let mut row = [[0.0f32; 3]; 14];
        let mut near = [f32::MIN; 14];
        let mut top = 0.0f32;
        let shell = |p: u8| [BACK, CROWN, CHEEKS[0], CHEEKS[1], JAW].contains(&(p as usize));
        let points = |q: &[V], f: &mut dyn FnMut(Vec3)| {
            let v = [0, 1, 2, 3].map(|i| room.at(q[i].p));
            if (v[2] - v[0]).cross(v[3] - v[1]).length() < 0.8 { return }
            for i in 0..=8 {
                for j in 0..=8 {
                    let (s, t) = (i as f32 / 8.0, j as f32 / 8.0);
                    f(v[0].lerp(v[1], s).lerp(v[3].lerp(v[2], s), t));
                }
            }
        };
        for (q, _) in b.v.chunks_exact(4).zip(of).filter(|q| shell(*q.1)) {
            points(q, &mut |p| {
                top = top.max(p.y);
                let Some(r) = row.get_mut((p.y + 0.5).floor().clamp(0.0, 20.0) as usize) else { return };
                r[0] = r[0].max(p.x.abs().min(6.6));
                r[1] = r[1].min(p.z.max(-6.6));
                r[2] = r[2].max(p.z.min(6.6));
            });
        }
        // (nothing is to come out through the glass of it)
        for (q, p) in b.v.chunks_exact(4).zip(of).map(|q| (q.0, *q.1)).chain(plate.v.chunks_exact(4).map(|q| (q, PLATE as u8))) {
            if p == PLATE as u8 {
                points(q, &mut |p| if let Some(n) = near.get_mut((p.y + 0.5).floor().clamp(0.0, 20.0) as usize).filter(|_| p.x.abs() < 3.6 && p.z < -1.5) { *n = n.max(p.z.max(-6.6)) });
            }
        }
        for y in 0..14 {
            if near[y] > -6.6 {
                row[y][1] = row[y][1].min(-2.4).max(near[y]);
            }
        }
        // (a row in which there is nothing is as wide as the one below it)
        for y in 0..14 {
            if row[y][0] < 1.0 {
                row[y] = if y > 0 && row[y - 1][0] >= 1.0 { row[y - 1] } else { [6.0, -6.0, 6.0] };
            }
        }
        Hollow { row, top: if top < 4.0 { 13.0 } else { top.min(13.2) } }
    }
    /// Something that was drawn for an ordinary head, drawn in where this one is narrower.
    fn into(&self, p: Vec3) -> Vec3 {
        let y = p.y * ((self.top - 0.8) / 12.3).min(1.0);
        let i = (y.clamp(0.0, 12.99)) as usize;
        // (the narrower of the two rows that it lies between, and round: hardly any of them is a box)
        let g = |k: usize| self.row[i][k].abs().min(self.row[i + 1][k].abs());
        let k = |room: f32, own: f32| ((room - 0.62) / own).clamp(0.22, 1.0);
        let (x, z) = (p.x * k(g(0), 5.7), p.z * if p.z < 0.0 { k(g(1), 5.75) } else { k(g(2), 5.7) });
        let (a, b) = (g(0) - 0.5, if z < 0.0 { g(1) } else { g(2) } - 0.45);
        let out = ((x / a.max(0.6)).abs().powf(2.6) + (z / b.max(0.6)).abs().powf(2.6)).powf(1.0 / 2.6);
        let k = if out > 1.0 { 1.0 / out } else { 1.0 };
        Vec3::new(x * k, y, z * k)
    }
}

/// The inside of what has just been cut apart: the same once more, a little further in, and as black as the inside of a boot.
fn line_it(b: &mut Builder, of: &mut Vec<u8>, s: &Shape) {
    let deep = 0.34 * s.head_h / 13.0;
    let shell = |p: u8| [BACK, CROWN, CHEEKS[0], CHEEKS[1], JAW].contains(&(p as usize));
    let c = Vec3::new(0.0, s.chin + s.head_h * 0.5, 0.0);
    let n = of.len();
    for q in 0..n {
        if !shell(of[q]) {
            continue;
        }
        let v = [0, 1, 2, 3].map(|i| b.v[q * 4 + i]);
        let out = (v[2].p - v[0].p).cross(v[3].p - v[1].p);
        // (only of what is as large as a hand: nobody looks into a screw)
        if out.length() < 5.0 || out.dot((v[0].p + v[2].p) * 0.5 - c) < 0.0 {
            continue;
        }
        let o = out.normalize() * deep;
        let m = |v: V| V { p: v.p - o, c: [34, 31, 30, 255], ..v };
        b.quad(m(v[3]), m(v[2]), m(v[1]), m(v[0]));
        of.push(of[q]);
    }
}

/// The plate from behind: black, with a rim to it.
fn back_of_the_plate(b: &mut Builder, of: &mut Vec<u8>, plate: &Builder, s: &Shape) {
    let deep = Vec3::Z * 0.40 * s.head_h / 13.0;
    let uv = super::kit::dab(Seat::Head, Dab::Black) + Vec2::splat(3.0);
    for v in plate.v.chunks_exact(4) {
        if (v[2].p - v[0].p).cross(v[3].p - v[1].p).length() < 0.05 {
            continue;
        }
        let m = |v: &V| V { p: v.p + deep, uv, w: W::one(B::Head), c: WHITE };
        b.quad(m(&v[3]), m(&v[2]), m(&v[1]), m(&v[0]));
        of.push(PLATE as u8);
    }
}

// ---------------------------------------------------------------- what is under it

/// An eye: the middle of it, how large, and what colour it is.
#[derive(Clone, Copy, Debug)]
struct Eye {
    at: Vec3,
    r: f32,
    hue: Rgb,
}

/// Where the eyes of such a face are, their left and their right. The painter is asked, for there are a hundred faces: what moves when it looks to the
/// side, that is an eye. A face on which nothing moves has two lamps behind it, where one would expect them.
fn where_the_eyes_are(look: &FaceLook, plate: &Builder, room: &Room) -> [Eye; 2] {
    let calm = FaceState { lid: [1.15; 2], ..FaceState::default() };
    let at = |x: f32, y: f32| face::paint(look, &FaceState { gaze: [[x, y]; 2], ..calm });
    let glass = either(&changed(&at(-0.9, 0.0), &at(0.9, 0.0), 40), &changed(&at(0.0, 0.7), &at(0.0, -0.7), 40));
    let base = at(0.0, 0.0);
    let glow = look.mask.as_ref().map_or(Rgb::hex(0xF0E6B0), |m| m.tints().glow);
    let both = [0usize, 1].map(|i| {
        // (their right eye is on the left of the picture)
        let mine = |x: i32| (x >= FACE / 2) == (i == 0);
        let (mut sum, mut n, mut wide) = (Vec2::ZERO, 0.0f32, 0.0f32);
        let mut hue: (f32, Rgb) = (0.0, glow);
        for (k, _) in glass.iter().enumerate().filter(|g| *g.1) {
            let (x, y) = (k as i32 % FACE, k as i32 / FACE);
            if !mine(x) {
                continue;
            }
            sum += Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            n += 1.0;
            let c = base.rgb(x, y);
            let [_, a, b] = c.lab();
            let much = a.hypot(b) * (0.4 + c.lum());
            if much > hue.0 {
                hue = (much, c);
            }
        }
        let side = if i == 0 { -1.0 } else { 1.0 };
        let there = (n > 6.0 && n < 900.0).then(|| sum / n).and_then(|uv| on_the_plate(plate, uv));
        if there.is_some() {
            wide = (n / std::f32::consts::PI).sqrt() * 0.25;
        }
        let r = if there.is_some() { wide.clamp(1.25, 1.95) } else { 1.35 };
        (there.map(|p| { let q = room.at(p); Vec3::new(q.x, q.y, (q.z + r + 0.75).clamp(-5.6, -2.6)) }), Eye { at: Vec3::new(side * 2.7, 7.0, -4.6), r, hue: hue.1 }, side)
    });
    // (two that lie on one line, and where eyes lie, are eyes. One in the middle, or a word that changes, is a face with something else behind it)
    let pair = match (both[0].0, both[1].0) { (Some(a), Some(b)) => (a.y - b.y).abs() < 1.3 && (a.x + b.x).abs() < 1.4 && a.x < -1.3 && b.x > 1.3 && (5.2..9.8).contains(&a.y), _ => false };
    both.map(|(at, e, side)| match at.filter(|_| pair) {
        Some(p) => Eye { at: Vec3::new(p.x.abs().clamp(1.7, 4.2) * side, p.y, p.z), ..e },
        None => Eye { r: 1.35, ..e },
    })
}

/// Four colours of its own, for what is inside: iron that has just come up out of something black, the edges of it, teeth, and the white of an eye. They lie
/// where the picture of a whole body has a trunk, and a head by itself has nothing.
#[derive(Clone, Copy)]
enum Swatch { Iron, Edge, Tooth, White }
fn swatch(s: Swatch) -> Vec2 {
    let (x, y) = super::kit::bank(Seat::Torso);
    Vec2::new((x + s as i32 * 8) as f32, y as f32)
}
fn swatches(c: &mut Canvas, seed: u64) {
    let fine = shell::FINE;
    for (s, col) in [(Swatch::Iron, 0x26272B), (Swatch::Edge, 0x5C6066), (Swatch::Tooth, 0xD9CFB4), (Swatch::White, 0xEDE8DF)] {
        let at = swatch(s) * fine as f32;
        for y in 0..8 * fine {
            for x in 0..8 * fine {
                let h = |k: i64| hash01(seed ^ 0x5A7C, &[s as i64, x as i64, y as i64, k]);
                let run = hash01(seed ^ 0x5A7D, &[s as i64, x as i64 / 2]);
                let q = Rgb::hex(col);
                let c2 = match s {
                    // wet: light runs down it in lines, and it is darker in between
                    Swatch::Iron => q.shift(if run > 0.80 { 0.16 } else if run < 0.25 { -0.05 } else { 0.0 } + 0.03 * (h(1) - 0.5), 1.0, 0.0),
                    Swatch::Edge => q.shift(if run > 0.72 { 0.14 } else if run < 0.30 { -0.09 } else { 0.0 } + 0.04 * (h(1) - 0.5), 1.0, 0.0),
                    // darker towards the root, and between them
                    Swatch::Tooth => q.shift(-0.014 * (y - 6).max(0) as f32 - if x % 7 == 0 { 0.05 } else { 0.0 } + 0.03 * (h(1) - 0.5), 1.0, 0.0),
                    Swatch::White => if (x + (hash01(seed, &[y as i64 / 2, 9]) * 4.0) as i32) % 11 == 0 && h(3) < 0.45 { q.mix(Rgb::hex(0xA84A40), 0.38) } else { q.shift(0.02 * (h(1) - 0.5), 1.0, 0.0) },
                };
                c.put(at.x as i32 + x, at.y as i32 + y, c2.a(255));
            }
        }
    }
}
/// What was cut from the head's own sixteen squares is cut from one of these instead.
fn recut(v: &mut [V], to: impl Fn(Dab) -> Option<Swatch>) {
    const ALL: [Dab; 16] = [Dab::Shell, Dab::ShellDark, Dab::ShellLight, Dab::Second, Dab::SecondDark, Dab::Trim, Dab::Joint, Dab::JointDark, Dab::Rubber, Dab::Glow, Dab::Wire, Dab::Rust, Dab::Glass, Dab::Black, Dab::Bone, Dab::Own];
    let (x, y) = super::kit::bank(Seat::Head);
    for q in v.chunks_exact_mut(4) {
        let m = q.iter().map(|v| v.uv).sum::<Vec2>() * 0.25 - Vec2::new(x as f32, y as f32);
        let i = (m.x / 8.0).floor().clamp(0.0, 7.0) as usize + 8 * (m.y / 8.0).floor().clamp(0.0, 1.0) as usize;
        let Some(s) = to(ALL[i]) else { continue };
        let from = Vec2::new((x + i as i32 % 8 * 8) as f32, (y + i as i32 / 8 * 8) as f32);
        q.iter_mut().for_each(|v| v.uv = swatch(s) + (v.uv - from).clamp(Vec2::splat(0.1), Vec2::splat(7.9)));
    }
}

/// Where a point of the picture lies on the plate, in the room of the body.
fn on_the_plate(plate: &Builder, uv: Vec2) -> Option<Vec3> {
    plate.v.chunks_exact(4).find_map(|q| {
        let (o, a, b) = (q[0].uv, q[1].uv - q[0].uv, q[3].uv - q[0].uv);
        let det = a.x * b.y - a.y * b.x;
        if det.abs() < 1.0 {
            return None;
        }
        let d = uv - o;
        let (s, t) = ((d.x * b.y - d.y * b.x) / det, (a.x * d.y - a.y * d.x) / det);
        ((-0.01..=1.01).contains(&s) && (-0.01..=1.01).contains(&t)).then(|| q[0].p + (q[1].p - q[0].p) * s + (q[3].p - q[0].p) * t)
    })
}

/// A skull of black iron, with sockets, teeth, and what it turns on: all that there is when it comes up out of the pot. And the eyes, that are pressed
/// into it afterwards.
#[allow(clippy::too_many_arguments)]
fn inside(b: &mut Builder, of: &mut Vec<u8>, head: &Limb, cast: Cast, s: &Shape, rest: &Rest, eyes: &[Eye; 2], hollow: &Hollow, room: &Room) {
    let h = W::one(B::Head);
    let (mut own, mut none) = (Builder::default(), Builder::default());
    let mut k = Kit { b: &mut own, f: &mut none, s, rest, l: *head, m: head.model(), seat: Seat::Head, k: s.head_h / 12.6, clad: Clad::default(), bare: [false; 5], free: false, cast, r: head.dice(0x1407) };
    let hk = k.hk();
    // (drawn in thirteenths of a head like anybody's, and drawn in afterwards where this one is narrower)
    let p = |x: f32, y: f32, z: f32| room.to(Vec3::new(x, y, z));
    let bone = |k: &mut Kit, v: &[Vec3], r: f32, d: Dab| k.hose(v, r * hk, d, &|_| h);

    // ---- what it stands on, and what it turns on
    k.hub(p(0.0, 0.62, 0.4), Vec3::Y, 2.05 * hk, 0.62 * hk, 10, Dab::JointDark, Dab::Black, h);
    k.hub(p(0.0, 1.15, 0.4), Vec3::Y, 1.45 * hk, 0.60 * hk, 10, Dab::Joint, Dab::JointDark, h);
    for i in 0..4 {
        let y = 1.75 + i as f32 * 0.78;
        k.hub(p(0.0, y, 0.7 + 0.16 * i as f32), Vec3::Y, if i % 2 == 0 { 1.32 } else { 0.92 } * hk, 0.74 * hk, 8, Dab::Bone, Dab::JointDark, h);
    }
    // ---- where whoever it is going to be will be: a black thing with a lid, and ribs over it
    k.dome(p(0.0, 7.9, 0.9), Vec3::new(4.15, 4.1, 4.3) * hk, Quat::IDENTITY, -0.55, 1.0, 5, 12, Dab::Black, h);
    for x in [-3.6f32, -1.8, 0.0, 1.8, 3.6] {
        let low = (x / 4.6f32).powi(2);
        let v = [p(x, 9.2 - 0.6 * low, -5.1 + 0.9 * low), p(x * 1.04, 11.6 - 1.2 * low, -3.0 + 0.5 * low), p(x * 1.06, 12.3 - 1.5 * low, 0.6), p(x * 1.02, 10.6 - 0.8 * low, 4.6 - 0.6 * low), p(x * 0.72, 6.6, 5.5 - 0.6 * low), p(x * 0.36, 3.4, 4.0)];
        bone(&mut k, &v, if x == 0.0 { 0.42 } else { 0.32 }, if x == 0.0 { Dab::Joint } else { Dab::Bone });
    }
    // round the back of it, twice
    for (y, z) in [(9.6f32, 4.9f32), (6.9, 5.3)] {
        bone(&mut k, &[p(-4.9, y, -0.4), p(-4.4, y + 0.1, 3.0), p(0.0, y + 0.2, z), p(4.4, y + 0.1, 3.0), p(4.9, y, -0.4)], 0.27, Dab::JointDark);
    }
    // ---- the brow, the sockets, and what comes down between them
    bone(&mut k, &[p(-5.2, 8.0, -2.6), p(-4.2, 9.1, -4.6), p(0.0, 9.5, -5.6), p(4.2, 9.1, -4.6), p(5.2, 8.0, -2.6)], 0.46, Dab::Joint);
    for e in eyes {
        let c = p(e.at.x, e.at.y, e.at.z);
        let r = e.r * hk;
        k.hub(c + Vec3::Z * 0.95 * r, Vec3::Z, 0.96 * r, 0.9 * r, 10, Dab::Black, Dab::Black, h);
        // a ring of it, in eight pieces, and three claws that let the thing itself in, and not out again
        for i in 0..8 {
            let a = i as f32 / 8.0 * std::f32::consts::TAU;
            k.plate(c + Vec3::new(a.sin(), a.cos(), -0.10) * 1.20 * r, Vec3::new(1.02 * r, 0.30 * hk, 0.85 * hk), Quat::from_rotation_z(-a), if i % 2 == 0 { Dab::JointDark } else { Dab::Bone }, h);
        }
        for i in 0..3 {
            let a = 0.5 + i as f32 / 3.0 * std::f32::consts::TAU;
            k.plate(c + Vec3::new(a.sin() * 1.0 * r, a.cos() * 1.0 * r, -0.52 * r), Vec3::new(0.24 * hk, 0.62 * hk, 0.24 * hk), Quat::from_rotation_z(-a), Dab::Joint, h);
        }
        // and from behind it to where all of it goes
        let side = e.at.x.signum();
        k.cable(&[c + Vec3::Z * 1.3 * r, p(side * 1.9, e.at.y + 0.6, -1.2), p(side * 1.0, 6.2, 2.2), p(side * 0.7, 3.2, 2.0)], 0.20 * hk, (side > 0.0) as usize, &|_| h);
        bone(&mut k, &[p(side * 4.7, e.at.y - 0.9, -3.4), p(side * 4.5, 4.7, -3.3), p(side * 4.4, 3.7, -1.2)], 0.36, Dab::Bone);
    }
    bone(&mut k, &[p(0.0, 9.2, -5.5), p(0.0, 6.6, -5.55), p(0.0, 5.0, -5.4)], 0.30, Dab::Bone);
    // ---- teeth. Nobody will ever see them again
    let arch = |t: f32, y: f32, z: f32| p(3.5 * (t * 1.35).sin(), y, z + 2.9 * (1.0 - (t * 1.35).cos()));
    let bar = |y: f32, z: f32| -> Vec<Vec3> { (0..=6).map(|i| arch(i as f32 / 3.0 - 1.0, y, z)).collect() };
    bone(&mut k, &bar(4.86, -5.15), 0.33, Dab::JointDark);
    for i in 0..8 {
        let t = (i as f32 + 0.5) / 4.0 - 1.0;
        for (y, d) in [(4.24f32, 0.92f32), (3.02, 0.84)] {
            k.wedge(arch(t, y, -5.25), Vec3::new(0.72, d, 0.46) * hk, Quat::from_rotation_y(-t * 1.35), Vec2::new(0.86, 0.9), Dab::ShellLight, h);
        }
    }
    // the jaw, and the two rams that shut it
    bone(&mut k, &bar(2.32, -5.10), 0.38, Dab::Joint);
    for side in [-1.0f32, 1.0] {
        let hinge = p(side * 4.5, 4.4, 0.2);
        bone(&mut k, &[arch(side, 2.32, -5.10), p(side * 4.4, 2.5, -1.9), hinge], 0.38, Dab::Joint);
        k.hub(hinge, Vec3::X, 0.80 * hk, 0.8 * hk, 8, Dab::JointDark, Dab::Joint, h);
        k.piston(p(side * 4.9, 7.6, -0.4), p(side * 4.6, 2.9, -2.2), 0.34 * hk, h, h);
        k.cog(p(side * 4.7, 8.3, 1.9), Vec3::X, 1.55 * hk, 0.36 * hk, 9, if side > 0.0 { Dab::Joint } else { Dab::JointDark }, h);
    }
    // ---- the reed that it will speak with, once somebody has filed it down to her voice
    k.block(p(0.0, 2.1, -2.5), Vec3::new(2.5, 1.5, 2.2) * hk, Quat::IDENTITY, 0.24 * hk, Dab::JointDark, h);
    k.grille(p(0.0, 2.1, -3.75), Vec3::new(2.0, 1.1, 0.4) * hk, Quat::IDENTITY, 4, Dab::Trim, h);
    // and the hole at the back of it, for the thread
    k.boss(p(0.0, 2.75, 4.7), Vec3::Z, 1.5 * hk, 2.0 * hk, 0.7 * hk, 0.18 * hk, Dab::Joint, h);
    k.hub(p(0.0, 2.75, 5.1), Vec3::Z, 0.42 * hk, 0.4 * hk, 8, Dab::Black, Dab::Black, h);
    drop(k);
    recut(&mut own.v, |d| match d { Dab::Joint | Dab::Trim => Some(Swatch::Edge), Dab::JointDark | Dab::Bone => Some(Swatch::Iron), Dab::ShellLight => Some(Swatch::Tooth), _ => None });
    // (whatever would have come through the shell is drawn in under it)
    for v in &mut own.v {
        v.p = room.to(hollow.into(room.at(v.p)));
    }
    of.extend(std::iter::repeat_n(FRAME as u8, own.v.len() / 4));
    b.v.append(&mut own.v);

    // ---- the eyes. They look straight ahead, and turn about their own middle
    for (i, e) in eyes.iter().enumerate() {
        let c = room.to(hollow.into(e.at));
        let r = e.r * hk;
        let mut k = Kit { b: &mut own, f: &mut none, s, rest, l: *head, m: head.model(), seat: Seat::Head, k: s.head_h / 12.6, clad: Clad::default(), bare: [false; 5], free: false, cast, r: head.dice(0x1408) };
        let from = k.b.v.len();
        let tint = |k: &mut Kit, from: usize, c: Rgb| k.b.v[from..].iter_mut().for_each(|v| v.c = c.a(255));
        if matches!(head.class, Class::Nandroid | Class::Fembot) {
            // glass, with a colour in it
            k.dome(c, Vec3::splat(r), Quat::IDENTITY, -1.0, 1.0, 6, 12, Dab::ShellLight, h);
            tint(&mut k, from, Rgb::hex(0xF4F0EA));
            for (out, wide, col) in [(0.80f32, 0.62f32, e.hue.scale(0.55)), (0.86, 0.54, e.hue), (0.93, 0.27, Rgb::hex(0x0C0B10))] {
                let at = k.b.v.len();
                k.hub(c - Vec3::Z * out * r, Vec3::Z, wide * r, 0.10 * r, 12, Dab::ShellLight, Dab::ShellLight, h);
                tint(&mut k, at, col);
            }
            k.plate(c + Vec3::new(0.24, 0.26, -0.99) * r, Vec3::new(0.22, 0.22, 0.05) * r, Quat::IDENTITY, Dab::Glow, h);
        } else {
            // a lamp in a ring, that will be behind whatever there is for a face
            k.hub(c + Vec3::Z * 0.2 * r, Vec3::Z, r, 1.1 * r, 10, Dab::JointDark, Dab::Black, h);
            k.collar(c - Vec3::Z * 0.36 * r, Vec3::Z, 1.06 * r, 0.26 * r, Dab::Joint, h);
            k.dome(c - Vec3::Z * 0.34 * r, Vec3::new(0.80, 0.80, 0.62) * r, Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2), 0.0, 1.0, 3, 10, Dab::Glow, h);
        }
        drop(k);
        recut(&mut own.v[from..], |d| match d { Dab::ShellLight => Some(Swatch::White), Dab::Joint => Some(Swatch::Edge), Dab::JointDark => Some(Swatch::Iron), _ => None });
        of.extend(std::iter::repeat_n(EYES[i] as u8, (own.v.len() - from) / 4));
        b.v.append(&mut own.v);
    }
}

// ---------------------------------------------------------------- the face, little by little

fn changed(a: &Canvas, b: &Canvas, least: i32) -> Vec<bool> {
    a.px.iter().zip(&b.px).map(|(a, b)| (0..3).map(|i| (a[i] as i32 - b[i] as i32).abs()).sum::<i32>() > least).collect()
}
fn either(a: &[bool], b: &[bool]) -> Vec<bool> {
    a.iter().zip(b).map(|(a, b)| *a || *b).collect()
}

/// What the brush does, in the order in which it does it.
pub const STROKES: [&str; 5] = ["ground", "cheeks", "lids", "brows", "mouth"];

/// In what order a face is painted. It is worked out once for each face; and then it can be painted as far as one likes, as it is at that moment.
#[derive(Clone)]
pub struct Strokes {
    /// of every point, which of the five it is part of, counted from one; nought is there from the start: glass, with something behind it
    when: Vec<u8>,
    /// how late it comes within that, and how late the ground comes there that is under everything: 0..1
    late: Vec<f32>,
    bed: Vec<f32>,
    /// the ground by itself, and the plate before anybody has touched it
    under: Canvas,
    raw: Canvas,
}

impl Strokes {
    pub fn of(look: &FaceLook) -> Strokes {
        let n = (FACE * FACE) as usize;
        let calm = FaceState::default();
        let p = |s: FaceState| face::paint(look, &s);
        let base = p(calm);
        let glass = either(&changed(&p(FaceState { gaze: [[-0.9, 0.0]; 2], lid: [1.15; 2], ..calm }), &p(FaceState { gaze: [[0.9, 0.0]; 2], lid: [1.15; 2], ..calm }), 30), &changed(&p(FaceState { gaze: [[0.0, 0.7]; 2], lid: [1.15; 2], ..calm }), &p(FaceState { gaze: [[0.0, -0.7]; 2], lid: [1.15; 2], ..calm }), 30));
        let lids = changed(&p(FaceState { lid: [0.0; 2], ..calm }), &p(FaceState { lid: [1.2; 2], ..calm }), 24);
        let brows = changed(&p(FaceState { brow: [-1.0; 2], furrow: [-1.0; 2], ..calm }), &p(FaceState { brow: [1.0; 2], furrow: [1.0; 2], ..calm }), 24);
        let mouth = either(&changed(&p(FaceState { smile: -1.0, ..calm }), &p(FaceState { smile: 1.0, ..calm }), 24), &changed(&base, &p(FaceState { open: 1.0, ..calm }), 24));
        let cheeks = changed(&p(FaceState { blush: 0.0, ..calm }), &p(FaceState { blush: 1.0, ..calm }), 18);
        // (on a face that is all one screen everything moves when anything does: then there is only a ground, and what is lit on it)
        let share = |v: &[bool]| v.iter().filter(|b| **b).count() as f32 / n as f32;
        let glass = if share(&glass) < 0.42 { glass } else { vec![false; n] };
        let mut when: Vec<u8> = (0..n).map(|i| {
            let y = i as i32 / FACE;
            if glass[i] { 0 } else if lids[i] || mouth[i] && y < 28 { 3 } else if brows[i] && y < 34 { 4 } else if mouth[i] || brows[i] { 5 } else if cheeks[i] { 2 } else { 1 }
        }).collect();
        // a stroke is a little wider than what it leaves behind when it moves
        for (w, times) in [(3u8, 1), (4, 1), (5, 2), (2, 1)] {
            for _ in 0..times {
                let was = when.clone();
                for i in 0..n {
                    let (x, y) = (i as i32 % FACE, i as i32 / FACE);
                    let by = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| (0..FACE).contains(&(x + a)) && (0..FACE).contains(&(y + b)) && was[((y + b) * FACE + x + a) as usize] == w);
                    if was[i] == 1 && by {
                        when[i] = w;
                    }
                }
            }
        }
        // ---- the ground under it all: whatever is nearest to a place, and is only ground
        let mut under = base.clone();
        let plain = {
            let mut v: Vec<(u32, usize)> = (0..n).filter(|i| when[*i] == 1).map(|i| { let c = base.px[i]; (c[0] as u32 * 3 + c[1] as u32 * 5 + c[2] as u32 * 2, i) }).collect();
            v.sort_unstable();
            v.get(v.len() / 2).map_or([0; 4], |m| base.px[m.1])
        };
        let far = |c: [u8; 4]| (0..3).map(|k| (c[k] as i32 - plain[k] as i32).abs()).sum::<i32>();
        // (a line that belongs to a brow, and did not move with it)
        for _ in 0..3 {
            let was = when.clone();
            for i in (0..n).filter(|i| was[*i] == 1 && far(base.px[*i]) > 110) {
                let (x, y) = (i as i32 % FACE, i as i32 / FACE);
                let by = |w: u8| [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)].iter().any(|(a, b)| (0..FACE).contains(&(x + a)) && (0..FACE).contains(&(y + b)) && was[((y + b) * FACE + x + a) as usize] == w);
                if (2..FACE - 2).contains(&x) && (2..FACE - 2).contains(&y) {
                    if let Some(w) = [4u8, 3, 5].into_iter().find(|w| by(*w)) { when[i] = w }
                }
            }
        }
        let mut known: Vec<bool> = (0..n).map(|i| when[i] == 1 && far(base.px[i]) < 100).collect();
        if share(&known) > 0.02 {
            while known.iter().any(|k| !k) {
                let was = known.clone();
                for i in (0..n).filter(|i| !was[*i]) {
                    let (x, y) = (i as i32 % FACE, i as i32 / FACE);
                    let (mut sum, mut m) = ([0u32; 3], 0);
                    for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                        let (u, v) = (x + a, y + b);
                        if (0..FACE).contains(&u) && (0..FACE).contains(&v) && was[(v * FACE + u) as usize] && far(under.px[(v * FACE + u) as usize]) < 100 {
                            let c = under.px[(v * FACE + u) as usize];
                            (0..3).for_each(|k| sum[k] += c[k] as u32);
                            m += 1;
                        }
                    }
                    if m == 0 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| (0..FACE).contains(&(x + a)) && (0..FACE).contains(&(y + b)) && was[((y + b) * FACE + x + a) as usize]) {
                        (sum, m) = ([plain[0] as u32, plain[1] as u32, plain[2] as u32], 1);
                    }
                    if m > 0 {
                        // (what is only ground, and of another colour, is as it is: a seam, a tear, a gasket)
                        if when[i] != 1 { under.px[i] = [(sum[0] / m) as u8, (sum[1] / m) as u8, (sum[2] / m) as u8, 255] }
                        known[i] = true;
                    }
                }
            }
        }
        // ---- when each of them gets its turn
        let h = |a: i32, b: i32, k: i64| hash01(look.seed ^ 0xB2C5, &[a as i64, b as i64, k]);
        // broad, across it and back again, from the top down
        let bed: Vec<f32> = (0..n).map(|i| {
            let (x, y) = (i as i32 % FACE, i as i32 / FACE);
            let ragged = y + (h(x / 3, 0, 1) * 3.0) as i32;
            let band = (ragged / 8).min(6);
            let along = x as f32 / FACE as f32;
            let along = if band % 2 == 0 { along } else { 1.0 - along };
            ((band as f32 + along * 0.96 + 0.04 * h(x, y / 2, 2)) / 7.0).min(1.0)
        }).collect();
        let first = h(0, 0, 3) < 0.5;
        let mut late = bed.clone();
        for w in 2..=5u8 {
            for side in 0..2 {
                let mine = |i: usize| when[i] == w && (w == 5 || (i as i32 % FACE < FACE / 2) == (side == 0));
                let (mut lo, mut hi) = (i32::MAX, i32::MIN);
                for i in (0..n).filter(|i| mine(*i)) {
                    (lo, hi) = (lo.min(i as i32 % FACE), hi.max(i as i32 % FACE));
                }
                if lo > hi || w == 5 && side == 1 {
                    continue;
                }
                for i in (0..n).filter(|i| mine(*i)) {
                    let (x, y) = (i as i32 % FACE, i as i32 / FACE);
                    let t = (x - lo) as f32 / (hi - lo).max(1) as f32;
                    // (each of the two from beside the nose outwards; the mouth from one corner to the other)
                    let t = if w == 5 { t } else if side == 0 { 1.0 - t } else { t };
                    let t = (t * 0.94 + 0.06 * h(x, y, 4)).min(1.0);
                    late[i] = if w == 5 { t } else { (t + ((side == 0) != first) as u8 as f32) * 0.5 };
                }
            }
        }
        // ---- and what it is before that: biscuit, and a few lines in pencil
        let tints = look.mask.as_ref().map(|m| m.tints());
        let clay = tints.map_or(Rgb::hex(0xB8A898), |t| t.primer.mix(t.shell, 0.30));
        let mut raw = Canvas::filled(FACE, FACE, clay);
        for y in 0..FACE {
            for x in 0..FACE {
                let g = h(x / 2, y / 2, 5) - 0.5 + 0.6 * (h(x, y, 6) - 0.5);
                raw.set(x, y, clay.shift(0.035 * g, 1.0, 0.0));
            }
        }
        let lead = Rgb::hex(0x4A464C);
        let eye_row = { let (s, m) = (0..n).filter(|i| when[*i] == 0 || when[*i] == 3).fold((0i64, 0i64), |(s, m), i| (s + (i as i32 / FACE) as i64, m + 1)); if m > 0 { (s / m) as i32 } else { 24 } };
        for t in 0..FACE {
            if h(t, 1, 7) > 0.10 { raw.over(26 + (h(t / 9, 2, 7) * 1.6) as i32, t, lead, 0.42) }
            if h(t, 3, 7) > 0.10 { raw.over(t, eye_row + (h(t / 11, 4, 7) * 1.6) as i32, lead, 0.42) }
            if (15..38).contains(&t) && h(t, 5, 7) > 0.15 { raw.over(t, 45, lead, 0.32) }
        }
        Strokes { when, late, bed, under, raw }
    }

    /// Which of the five a point belongs to, counted from one. Nought: it is nobody's stroke, but glass.
    pub fn part(&self, x: i32, y: i32) -> u8 {
        self.when.get((y * FACE + x) as usize).copied().unwrap_or(1)
    }
    /// Where the brush is, in points of the picture, when so much has been done; for the hand that holds it.
    pub fn brush(&self, done: f32) -> [f32; 2] {
        let w = (done.floor() as i32 + 1).clamp(1, 5) as u8;
        let t = (done - (w - 1) as f32).clamp(0.0, 1.0);
        let (mut sum, mut n) = ([0.0f32; 2], 0.0f32);
        for i in (0..self.when.len()).filter(|i| self.when[*i] == w && (self.late[*i] - t).abs() < 0.05) {
            sum = [sum[0] + (i as i32 % FACE) as f32, sum[1] + (i as i32 / FACE) as f32];
            n += 1.0;
        }
        if n > 0.0 { [sum[0] / n, sum[1] / n] } else { [26.0, [20.0, 40.0, 26.0, 14.0, 46.0][w as usize - 1]] }
    }
    /// The face as it is at this moment, with so much of it painted: 0 nothing, 1 the ground, 2 the cheeks as well, 3 the lids, 4 the brows, 5 all of it.
    pub fn paint(&self, look: &FaceLook, st: &FaceState, done: f32) -> Canvas {
        self.paint_by(look, st, std::array::from_fn(|i| (done - i as f32).clamp(0.0, 1.0)))
    }
    /// The same, for whoever does not keep to that order: how far each of the five has got, 0 .. 1.
    pub fn paint_by(&self, look: &FaceLook, st: &FaceState, coats: [f32; 5]) -> Canvas {
        let mut c = face::paint(look, st);
        if coats.iter().all(|k| *k >= 1.0) {
            return c;
        }
        // (from the first touch to the last a stroke takes nearly all the time there is for it)
        let on = |late: f32, t: f32| t - (0.02 + 0.93 * late);
        for i in 0..self.when.len() {
            let w = self.when[i];
            if w == 0 {
                continue;
            }
            let t = on(if w == 1 { self.bed[i] } else { self.late[i] }, coats[w as usize - 1]);
            if t >= 0.0 {
                if t < 0.05 {
                    // still wet
                    let k = 0.28 * (1.0 - t / 0.05);
                    for v in &mut c.px[i][..3] {
                        *v = (*v as f32 + (255.0 - *v as f32) * k) as u8;
                    }
                }
                continue;
            }
            c.px[i] = if on(self.bed[i], coats[0]) >= 0.0 { self.under.px[i] } else { self.raw.px[i] };
        }
        c
    }
}

#[cfg(test)]
mod tests {
    use super::super::{book, founder};
    use super::*;
    use crate::rng::Rng;
    use std::collections::HashSet;

    fn heads() -> Vec<(Limb, Cast)> {
        let mut r = Rng::new(77);
        let mut v = vec![];
        for c in Class::ALL {
            for i in 0..book::models(c).len() as u8 {
                let grade = [5u8, 4, 2, 3, 1][i as usize % 5];
                v.push((Limb { grade, ..Limb::new(c, i, Seat::Head, 900 + i as u32) }, Cast::of(&founder(c, &mut r))));
            }
        }
        v
    }

    /// Whatever make it is, there is a skull, two eyes and a face to it, and something to put over them; nothing of it is left over, and no
    /// piece is as large as all the rest together.
    #[test]
    fn every_head_comes_to_pieces() {
        for (l, cast) in heads() {
            let k = kit_of(&l, cast);
            let id = l.model().id;
            for p in [FRAME, EYES[0], EYES[1], PLATE] {
                assert!(k.has(p), "{id} has no piece {p}");
            }
            let shells = [BACK, CROWN, CHEEKS[0], CHEEKS[1], JAW].iter().filter(|p| k.has(**p)).count();
            assert!(shells >= if matches!(l.class, Class::Nandroid | Class::Fembot) { 4 } else { 2 }, "{id}: {shells} pieces of shell");
            for t in k.body.idx.chunks_exact(3) {
                let p = [0, 1, 2].map(|i| k.body.col[t[i] as usize][3]);
                assert!(p[0] == p[1] && p[1] == p[2] && (p[0] as usize) < PIECES - 1, "{id}: a corner of {p:?}");
            }
            assert!(k.face.col.iter().all(|c| c[3] == PLATE as u8) && !k.face.idx.is_empty(), "{id}");
            // their left is on their left; and each is where a hand would look for it
            let mid = |p: usize| k.mid[p].expect("it has one");
            assert!(mid(EYES[0]).x < -0.02 && mid(EYES[1]).x > 0.02 && mid(EYES[0]).z < 0.0, "{id}: {:?} {:?}", mid(EYES[0]), mid(EYES[1]));
            for p in 0..PIECES {
                if let Some(m) = k.mid[p] {
                    assert!(m.is_finite() && k.half[p].max_element() < 0.95 && k.root[p].is_finite(), "{id}: piece {p} is {:?}", k.half[p]);
                }
            }
        }
    }

    /// When every piece is at home it is her: every corner of the head that `form` draws is there, with the same paint on it. (What there is besides is
    /// inside, where nobody will ever look.)
    #[test]
    fn put_together_it_is_the_head_itself() {
        for (l, cast) in heads().into_iter().step_by(3) {
            let k = kit_of(&l, cast);
            let f = Figure { head: Some(l), torso: None, limbs: [None; 4], cast, on: true, charge: 1.0, dread: 0.0, pressed: None, free: false };
            let m = form::make(&f, None, l.seed as u64);
            let key = |p: &[f32; 3], uv: &[f32; 2]| ([p[0], p[1], p[2]].map(|v| (v * 4000.0).round() as i32), uv.map(|v| (v * 6000.0).round() as i32));
            for (own, there) in [(m.body.finish(form::FACET, 1.0 / PX, Vec2::splat(ATLAS as f32)), &k.body), (m.face.finish(form::FACET, 1.0 / PX, Vec2::splat(FACE as f32)), &k.face)] {
                let have: HashSet<_> = there.pos.iter().zip(&there.uv).map(|(p, uv)| key(p, uv)).collect();
                let gone = own.pos.iter().zip(&own.uv).filter(|(p, uv)| !have.contains(&key(p, uv))).count();
                assert_eq!(gone, 0, "{}: {gone} corners of {} are nowhere", l.model().id, own.pos.len());
            }
            assert!(m.atlas.px.iter().zip(&k.atlas.px).all(|(a, b)| a[3] == 0 || a == b), "{}: another coat of paint", l.model().id);
        }
    }

    /// The ground first and the mouth last; nothing is painted twice, nothing is left out; and what has been done stays done.
    #[test]
    fn the_mouth_is_painted_last() {
        for (l, cast) in heads().into_iter().step_by(2) {
            let k = kit_of(&l, cast);
            let s = Strokes::of(&k.look);
            let st = FaceState { smile: -0.6, ..FaceState::default() };
            let whole = face::paint(&k.look, &st);
            let like = |c: &Canvas| c.px.iter().zip(&whole.px).filter(|(a, b)| a == b).count();
            let steps: Vec<usize> = (0..=10).map(|i| like(&s.paint(&k.look, &st, i as f32 * 0.5))).collect();
            assert!(steps.windows(2).all(|w| w[1] + 90 >= w[0]) && steps[10] == whole.px.len(), "{}: {steps:?}", l.model().id);
            assert!(steps[0] < whole.px.len() / 2, "{}: {steps:?}", l.model().id);
            if matches!(l.class, Class::Nandroid | Class::Fembot) {
                let (mut n, c) = (0, s.paint(&k.look, &st, 3.99));
                for y in 0..FACE {
                    for x in 0..FACE {
                        if s.part(x, y) == 5 {
                            n += 1;
                            assert!(c.get(x, y) == s.under.get(x, y), "{}: somebody has been at the mouth", l.model().id);
                        }
                    }
                }
                assert!(n > 10, "{} has no mouth", l.model().id);
                assert!([0u8, 1, 3, 5].iter().all(|w| s.when.contains(w)), "{}", l.model().id);
            }
        }
    }

    /// (Not a test: pictures, for whoever wants to look at them. `KIT=/some/folder`, and one file for each class.)
    #[test]
    #[ignore]
    fn pictures() {
        let Ok(dir) = std::env::var("KIT") else { return };
        let mut r = Rng::new(5);
        for c in Class::ALL {
            let list: Vec<u8> = std::env::var("MODELS").ok().map_or(vec![0, 3, 7], |v| v.split(',').filter_map(|x| x.parse().ok()).collect());
            let grade: u8 = std::env::var("GRADE").ok().and_then(|g| g.parse().ok()).unwrap_or(5);
            const N: i32 = 300;
            let mut sheet = Canvas::filled(N * 6, N * list.len() as i32, Rgb::hex(0x3A3836));
            for (row, i) in list.iter().enumerate() {
                let l = Limb { grade, ..Limb::new(c, *i % book::models(c).len() as u8, Seat::Head, 40 + *i as u32) };
                let k = kit_of(&l, Cast::of(&founder(c, &mut r)));
                let s = Strokes::of(&k.look);
                let calm = FaceState::default();
                let away = |far: f32, only: &dyn Fn(usize) -> bool| -> Vec<(usize, Affine3A)> {
                    let c = k.mid[FRAME].unwrap_or(Vec3::Y * 0.2);
                    k.order().into_iter().map(|p| {
                        let m = k.mid[p].unwrap_or(c);
                        let o = match p { FRAME => Vec3::ZERO, 1 | 2 => Vec3::new(m.x, 0.0, -0.10), _ => (m - c).normalize_or(Vec3::Y) } * Vec3::new(1.0, 1.0, 1.0);
                        (p, if only(p) { Affine3A::from_translation(o * far) } else { Affine3A::from_translation(Vec3::Y * 99.0) })
                    }).collect()
                };
                let all = |_: usize| true;
                let cells: [(Vec<(usize, Affine3A)>, f32, f32); 6] = [
                    (away(0.0, &all), 0.45, 5.0),
                    (away(0.0, &|p| p == FRAME), 0.45, 0.0),
                    (away(0.0, &|p| p <= 2), 0.45, 0.0),
                    (away(0.0, &|p| p <= 7 && p != CHEEKS[1]), 0.45, 0.0),
                    (away(0.30, &all), 0.45, 2.0),
                    (away(0.0, &|p| p < 9 || p > 9 && p < 16), 2.6, 5.0),
                ];
                for (col, (at, yaw, done)) in cells.into_iter().enumerate() {
                    let (b, f) = k.posed(&at);
                    draw(&mut sheet, (col as i32 * N, row as i32 * N), N, &[(&b, &k.atlas), (&f, &s.paint(&k.look, &calm, done))], yaw, if col == 4 { 0.92 } else { 0.56 }, k.mid[FRAME].map_or(0.18, |m| m.y));
                }
                // the face, little by little
                let mut strip = Canvas::filled(FACE * 11, FACE, Rgb::BLACK);
                for j in 0..11 {
                    strip.blit(&s.paint(&k.look, &calm, j as f32 * 0.5), j * FACE, 0);
                }
                save(&format!("{dir}/face_{}_{}.ppm", ["basic", "fem", "nan", "labor", "misc"][c as usize], i), &strip);
            }
            save(&format!("{dir}/kit_{}.ppm", ["basic", "fem", "nan", "labor", "misc"][c as usize]), &sheet);
        }
    }
    fn save(path: &str, c: &Canvas) {
        let mut v = format!("P6\n{} {}\n255\n", c.w, c.h).into_bytes();
        v.extend(c.px.iter().flat_map(|p| [p[0], p[1], p[2]]));
        std::fs::write(path, v).expect("a folder that is there");
    }
    /// A lamp, and no more art than that.
    fn draw(out: &mut Canvas, at: (i32, i32), n: i32, list: &[(&Surf, &Canvas)], yaw: f32, span: f32, high: f32) {
        let mut z = vec![f32::MIN; (n * n) as usize];
        let view = Quat::from_rotation_x(-0.16) * Quat::from_rotation_y(std::f32::consts::PI + yaw);
        let lamp = Vec3::new(-0.42, 0.62, 0.66).normalize();
        for (s, tex) in list {
            let to = |p: [f32; 3]| { let q = view * (Vec3::from(p) - Vec3::Y * high); Vec3::new(n as f32 * (0.5 + q.x / span), n as f32 * (0.5 - q.y / span), q.z) };
            for t in s.idx.chunks_exact(3) {
                let i = [0, 1, 2].map(|k| t[k] as usize);
                let [a, b, c] = i.map(|i| to(s.pos[i]));
                let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
                if area.abs() < 1e-6 { continue }
                for y in (a.y.min(b.y).min(c.y).floor().max(0.0) as i32)..=(a.y.max(b.y).max(c.y).ceil() as i32).min(n - 1) {
                    for x in (a.x.min(b.x).min(c.x).floor().max(0.0) as i32)..=(a.x.max(b.x).max(c.x).ceil() as i32).min(n - 1) {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let w1 = ((px - a.x) * (c.y - a.y) - (py - a.y) * (c.x - a.x)) / area;
                        let w2 = ((b.x - a.x) * (py - a.y) - (b.y - a.y) * (px - a.x)) / area;
                        let w0 = 1.0 - w1 - w2;
                        if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 { continue }
                        let d = a.z * w0 + b.z * w1 + c.z * w2;
                        let j = (y * n + x) as usize;
                        if d <= z[j] { continue }
                        let uv = [0, 1].map(|k| s.uv[i[0]][k] * w0 + s.uv[i[1]][k] * w1 + s.uv[i[2]][k] * w2);
                        let q = tex.get(((uv[0] * tex.w as f32) as i32).clamp(0, tex.w - 1), ((uv[1] * tex.h as f32) as i32).clamp(0, tex.h - 1));
                        if q[3] < 128 { continue }
                        let mut m = view * Vec3::from(s.nrm[i[0]]);
                        if m.z < 0.0 { m = -m }
                        let light = if (230..252).contains(&q[3]) { 1.25 } else { 0.42 + 0.62 * m.dot(lamp).max(0.0) };
                        z[j] = d;
                        let c = s.col[i[0]];
                        out.set(at.0 + x, at.1 + y, Rgb((q[0] as f32 * c[0] as f32 / 255.0 * light).min(255.0) as u8, (q[1] as f32 * c[1] as f32 / 255.0 * light).min(255.0) as u8, (q[2] as f32 * c[2] as f32 / 255.0 * light).min(255.0) as u8));
                    }
                }
            }
        }
    }
}
