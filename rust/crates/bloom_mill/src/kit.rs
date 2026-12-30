//! The bench: solids that a machine is put together from, and the paint that goes on each face.
//!
//! Measures are metres. A machine stands on y = 0 about its own middle and looks towards -z; behind it, at +z, is the wall.
//! Up is +y, and its right hand, for whoever stands before it, is -x (as with furniture).
//!
//! Whatever moves is a *bone*: a part with a name, fastened to another ([`Bench::part`]). What is made inside `on(bone, ..)` belongs
//! to it and is measured from its joint. Angles are degrees: about x, y, z.
//!
//! Nothing may hang in the air, and no two faces may lie in one plane: `check.rs` looks.

use crate::dice::Dice;
use crate::paint::{Facing, Rgba, Stuff, Tile};
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};

/// How big one square of the paint is.
pub const TEXEL: f32 = 1.0 / 32.0;

pub type P3 = [f32; 3];
/// A part that moves by itself. 0 is the housing, which does not.
pub type Id = u16;
/// The housing.
pub const BASE: Id = 0;

#[derive(Clone, Debug)]
pub struct Bone {
    pub name: String,
    pub on: Id,
    /// where its joint is and how it stands on what carries it, when nothing has moved
    pub rest: Affine3A,
    /// nobody moves it: it follows from two others (hoses, chains, rams), and says where it is by itself
    pub free: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub p: [Vec3; 4],
    pub n: Vec3,
    /// in squares of its tile
    pub uv: [Vec2; 4],
    pub tile: u32,
    pub bone: Id,
    /// thin as paper, and seen from both sides
    pub two: bool,
}

/// The box round one solid, and what it moves with: for seeing that nothing hangs in the air.
#[derive(Clone, Copy, Debug)]
pub struct Lump {
    pub bone: Id,
    pub lo: Vec3,
    pub hi: Vec3,
}

/// A place on a machine that something comes out of, goes into or is held at.
#[derive(Clone, Debug)]
pub struct Socket {
    pub name: String,
    pub bone: Id,
    pub at: Vec3,
    /// which way it looks
    pub way: Vec3,
}

/// Something on it that gives light.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub bone: Id,
    pub at: Vec3,
    pub rgb: [f32; 3],
    /// how far it is to be seen by, in metres
    pub reach: f32,
}

/// What a part has the colour of, if it was somebody's: of whoever is in the machine just now. It is painted in some pale stuff, and the colour is laid over that by whoever draws it, who knows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Hers { /** their casing */ Shell, /** its second colour, and its edges */ Second, Trim, Hair, /** the two colours of the coat they came in */ Coat, Lining, /** what looks out of their eyes */ Eyes }

/// Which faces of a solid are meant. `L` is at -x, `Front` at -z.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum F { R, L, Top, Under, Front, Back, Skin, Sides, Ends, All }
impl F {
    fn takes(self, f: F) -> bool {
        self == f
            || match self {
                F::Sides => matches!(f, F::R | F::L | F::Front | F::Back | F::Skin),
                F::Ends => matches!(f, F::Top | F::Under),
                F::All => true,
                _ => false,
            }
    }
}

/// Something made once and put in many places: a link, a rib, a bolt.
#[derive(Clone, Debug, Default)]
pub struct Cast {
    faces: Vec<Face>,
    lumps: Vec<Lump>,
}

pub struct Bench {
    pub bones: Vec<Bone>,
    pub faces: Vec<Face>,
    pub tiles: Vec<Tile>,
    pub lumps: Vec<Lump>,
    pub sockets: Vec<Socket>,
    pub lamps: Vec<Lamp>,
    pub joins: Vec<crate::rig::Join>,
    pub arms: Vec<crate::rig::Arm>,
    /// which of them have a shoulder that looks to the side (`Rig::sideways`)
    pub sideways: Vec<usize>,
    /// and which have a hand that has come to where it points the shortest way from straight ahead (`Rig::shortest`)
    pub shortest: Vec<usize>,
    /// what nobody walks through: corners below and above, in the room it stands in
    pub solid: Vec<[f32; 6]>,
    /// parts that have the colour of whoever is in it ([`Hers`])
    pub hers: Vec<(Id, Hers)>,
    pub dice: Dice,
    /// for the painting only, so that whatever is made has the same parts whether it is painted or not
    paint: Dice,
    /// nothing is skinned or painted: only parts, joints, places and arms are wanted, and how large every lump of it is
    pub dry: bool,
    /// arms are made without the hoses that feed them, from now on: for thin ones, and where there are many
    pub bare: bool,
    bone: Id,
    xf: Affine3A,
}

/// The faces of what has just been made, for painting on.
pub struct Cut<'a> {
    b: &'a mut Bench,
    of: Vec<(F, u32)>,
}

pub(crate) fn v(p: P3) -> Vec3 {
    Vec3::from(p)
}
pub fn turn(d: P3) -> Quat {
    Quat::from_rotation_y(d[1].to_radians()) * Quat::from_rotation_x(d[0].to_radians()) * Quat::from_rotation_z(d[2].to_radians())
}
fn count(len: f32) -> i32 {
    ((len.abs() / TEXEL) + 0.02).round().clamp(1.0, 480.0) as i32
}
/// A direction, and two more across it.
pub fn across(d: Vec3) -> (Vec3, Vec3, Vec3) {
    let d = d.normalize_or(Vec3::Y);
    let up = if d.y.abs() > 0.94 { Vec3::NEG_Z } else { Vec3::Y };
    let r = d.cross(up).normalize();
    (r, r.cross(d), d)
}

impl Bench {
    pub fn new(seed: u64) -> Bench {
        Bench {
            bones: vec![Bone { name: "base".into(), on: 0, rest: Affine3A::IDENTITY, free: false }],
            faces: vec![], tiles: vec![], lumps: vec![], sockets: vec![], lamps: vec![], joins: vec![], arms: vec![], sideways: vec![], shortest: vec![], solid: vec![], hers: vec![], dice: Dice::new(seed), paint: Dice::new(crate::dice::mix(seed ^ 0xC010)), dry: false, bare: false, bone: BASE, xf: Affine3A::IDENTITY,
        }
    }

    // ------------------------------------------------------------- parts that move

    /// A part whose joint is here, on whatever is being made just now. It stands as that stands.
    pub fn bone(&mut self, name: &str, at: P3) -> Id {
        self.bone_r(name, at, [0.0; 3])
    }
    /// The same, turned: its own up and front lie elsewhere.
    pub fn bone_r(&mut self, name: &str, at: P3, deg: P3) -> Id {
        let rest = self.xf * Affine3A::from_rotation_translation(turn(deg), v(at));
        self.bones.push(Bone { name: name.into(), on: self.bone, rest, free: false });
        self.bones.len() as Id - 1
    }
    /// One that follows from others and is told by nobody where to go.
    pub(crate) fn free_bone(&mut self, name: String) -> Id {
        self.bones.push(Bone { name, on: BASE, rest: Affine3A::IDENTITY, free: true });
        self.bones.len() as Id - 1
    }
    /// What is made inside belongs to a part, and is measured from its joint.
    pub fn on<R>(&mut self, bone: Id, f: impl FnOnce(&mut Bench) -> R) -> R {
        let was = (std::mem::replace(&mut self.bone, bone), std::mem::replace(&mut self.xf, Affine3A::IDENTITY));
        let r = f(self);
        (self.bone, self.xf) = was;
        r
    }
    /// A part and what it consists of, at once.
    pub fn part(&mut self, name: &str, at: P3, f: impl FnOnce(&mut Bench)) -> Id {
        let b = self.bone(name, at);
        self.on(b, f);
        b
    }
    pub fn part_r(&mut self, name: &str, at: P3, deg: P3, f: impl FnOnce(&mut Bench)) -> Id {
        let b = self.bone_r(name, at, deg);
        self.on(b, f);
        b
    }
    /// All there is on that part has such a colour of whoever is in the machine. (What is not to have it goes on a part of its own.)
    pub fn hers(&mut self, b: Id, what: Hers) {
        self.hers.push((b, what));
    }
    /// What is being made just now.
    pub fn now(&self) -> Id {
        self.bone
    }

    // ------------------------------------------------------------- where

    pub fn within<R>(&mut self, xf: Affine3A, f: impl FnOnce(&mut Bench) -> R) -> R {
        let was = self.xf;
        self.xf = was * xf;
        let r = f(self);
        self.xf = was;
        r
    }
    pub fn moved<R>(&mut self, by: P3, f: impl FnOnce(&mut Bench) -> R) -> R {
        self.within(Affine3A::from_translation(v(by)), f)
    }
    /// Made straight, and then turned about a point.
    pub fn turned<R>(&mut self, about: P3, deg: P3, f: impl FnOnce(&mut Bench) -> R) -> R {
        let c = v(about);
        self.within(Affine3A::from_translation(c) * Affine3A::from_quat(turn(deg)) * Affine3A::from_translation(-c), f)
    }
    /// Once at +x, and once more at -x, the other way round.
    pub fn both(&mut self, mut f: impl FnMut(&mut Bench)) {
        f(self);
        self.within(Affine3A::from_scale(Vec3::new(-1.0, 1.0, 1.0)), f);
    }
    /// So many times in a ring round an upright axis; the thing is made looking along -z, `r` away from the middle.
    pub fn ring(&mut self, c: P3, n: usize, r: f32, mut f: impl FnMut(&mut Bench, usize)) {
        for i in 0..n {
            let q = Quat::from_rotation_y(i as f32 / n as f32 * std::f32::consts::TAU);
            self.within(Affine3A::from_rotation_translation(q, v(c)) * Affine3A::from_translation(Vec3::new(0.0, 0.0, -r)), |k| f(k, i));
        }
    }
    /// So many times along a line, evenly, the first and last at its ends.
    pub fn row(&mut self, a: P3, b: P3, n: usize, mut f: impl FnMut(&mut Bench, usize)) {
        for i in 0..n {
            let q = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 };
            self.within(Affine3A::from_translation(v(a).lerp(v(b), q)), |k| f(k, i));
        }
    }
    /// Where a point of what is being made comes out on the part it belongs to.
    pub fn spot(&self, p: P3) -> Vec3 {
        self.xf.transform_point3(v(p))
    }
    /// A named place, and which way it looks: a mouth, a nozzle, a hook.
    pub fn socket(&mut self, name: &str, at: P3, way: P3) {
        let s = Socket { name: name.into(), bone: self.bone, at: self.spot(at), way: self.xf.transform_vector3(v(way)).normalize_or(Vec3::Y) };
        self.sockets.push(s);
    }
    /// Nobody walks through here: from the middle of its foot, so large. (The housing only; what moves is nobody's wall.) A handful is enough.
    pub fn block(&mut self, foot: P3, s: P3) {
        let (lo, hi) = boxed((0..8).map(|i| self.xf.transform_point3(v(foot) + Vec3::new((i & 1) as f32 - 0.5, (i >> 1 & 1) as f32, (i >> 2) as f32 - 0.5) * v(s))));
        self.solid.push([lo.x, lo.y, lo.z, hi.x, hi.y, hi.z]);
    }
    /// It gives light here, in this colour (0..1), to be seen by so far off.
    pub fn lamp(&mut self, at: P3, rgb: [f32; 3], reach: f32) {
        let l = Lamp { bone: self.bone, at: self.spot(at), rgb, reach };
        self.lamps.push(l);
    }

    // ------------------------------------------------------------- made once, put in many places

    pub fn cast(&mut self, f: impl FnOnce(&mut Bench)) -> Cast {
        let (was, xf) = ((self.faces.len(), self.lumps.len()), std::mem::replace(&mut self.xf, Affine3A::IDENTITY));
        f(self);
        self.xf = xf;
        Cast { faces: self.faces.split_off(was.0), lumps: self.lumps.split_off(was.1) }
    }
    pub fn put(&mut self, c: &Cast, xf: Affine3A) {
        let x = self.xf * xf;
        let m = Mat3::from(x.matrix3);
        for f in &c.faces {
            self.faces.push(Face { p: f.p.map(|p| x.transform_point3(p)), n: (m * f.n).normalize_or(Vec3::Y), bone: self.bone, ..*f });
        }
        for l in &c.lumps {
            let (lo, hi) = boxed((0..8).map(|i| x.transform_point3(Vec3::new(if i & 1 == 0 { l.lo.x } else { l.hi.x }, if i & 2 == 0 { l.lo.y } else { l.hi.y }, if i & 4 == 0 { l.lo.z } else { l.hi.z }))));
            self.lumps.push(Lump { bone: self.bone, lo, hi });
        }
    }
    pub fn put_at(&mut self, c: &Cast, at: P3, deg: P3) {
        self.put(c, Affine3A::from_rotation_translation(turn(deg), v(at)));
    }

    // ------------------------------------------------------------- faces

    fn lump(&mut self, p: impl IntoIterator<Item = Vec3>) {
        let x = self.xf;
        let (lo, hi) = boxed(p.into_iter().map(|p| x.transform_point3(p)));
        self.lumps.push(Lump { bone: self.bone, lo, hi });
    }
    fn tile(&mut self, m: Stuff, w: i32, h: i32, n: Vec3) -> u32 {
        if self.dry { return 0; }
        // (what stands on a part that turns is painted as it stands when nothing has moved)
        let q = self.rest_of(self.bone).transform_vector3(self.xf.transform_vector3(n)).normalize_or(n);
        let seed = self.paint.next();
        self.tiles.push(Tile::of(m, w, h, Facing::of(q), seed));
        self.tiles.len() as u32 - 1
    }
    /// Where a part is as long as nothing has moved.
    pub fn rest_of(&self, b: Id) -> Affine3A {
        let q = &self.bones[b as usize];
        if b == BASE || q.free { q.rest } else { self.rest_of(q.on) * q.rest }
    }
    fn lay(&mut self, c: [Vec3; 4], n: Vec3, uv: [Vec2; 4], tile: u32, two: bool) {
        if self.dry { return; }
        let x = self.xf;
        self.faces.push(Face { p: c.map(|q| x.transform_point3(q)), n: (Mat3::from(x.matrix3) * n).normalize_or(Vec3::Y), uv, tile, bone: self.bone, two });
    }
    /// A face from its four corners: left above, left below, right below, right above, as whoever stands before it sees them.
    fn face(&mut self, c: [Vec3; 4], n: Vec3, m: Stuff, two: bool) -> u32 {
        let (w, h) = (count(((c[3] - c[0]).length() + (c[2] - c[1]).length()) * 0.5), count(((c[1] - c[0]).length() + (c[2] - c[3]).length()) * 0.5));
        let t = self.tile(m, w, h, n);
        let (w, h) = (w as f32, h as f32);
        self.lay(c, n, [Vec2::ZERO, Vec2::new(0.0, h), Vec2::new(w, h), Vec2::new(w, 0.0)], t, two);
        t
    }

    /// Eight corners: the four at the foot first (front left, front right, back right, back left, seen from above with the front
    /// at -z and the right at +x), then the four above them.
    pub fn hull(&mut self, c: [P3; 8], m: Stuff) -> Cut<'_> {
        let q = c.map(v);
        self.lump(q);
        if self.dry { return Cut { b: self, of: vec![] }; }
        let [a, b, c, d, e, f, g, h] = q;
        let mid = q.iter().sum::<Vec3>() / 8.0;
        let mut of = vec![];
        for (w, p) in [(F::Front, [f, b, a, e]), (F::Back, [h, d, c, g]), (F::L, [e, a, d, h]), (F::R, [g, c, b, f]), (F::Top, [h, e, f, g]), (F::Under, [a, d, c, b])] {
            let n = (p[2] - p[0]).cross(p[3] - p[1]);
            if n.length_squared() < 1e-8 {
                continue;
            }
            let n = if n.dot(p.iter().sum::<Vec3>() / 4.0 - mid) < 0.0 { -n } else { n };
            let t = self.face(p, n.normalize(), m, false);
            of.push((w, t));
        }
        Cut { b: self, of }
    }
    /// A block, from its middle and how wide, high and deep it is.
    pub fn cube(&mut self, c: P3, s: P3, m: Stuff) -> Cut<'_> {
        let (x, y, z) = (s[0] * 0.5, s[1] * 0.5, s[2] * 0.5);
        let q = |a: f32, b: f32, d: f32| [c[0] + a * x, c[1] + b * y, c[2] + d * z];
        self.hull([q(-1., -1., -1.), q(1., -1., -1.), q(1., -1., 1.), q(-1., -1., 1.), q(-1., 1., -1.), q(1., 1., -1.), q(1., 1., 1.), q(-1., 1., 1.)], m)
    }
    /// A block that stands on something: from the middle of its foot.
    pub fn stand(&mut self, foot: P3, s: P3, m: Stuff) -> Cut<'_> {
        self.cube([foot[0], foot[1] + s[1] * 0.5, foot[2]], s, m)
    }
    /// A block, turned about its own middle.
    pub fn cube_r(&mut self, c: P3, s: P3, deg: P3, m: Stuff) -> Cut<'_> {
        let was = self.xf;
        self.xf = was * Affine3A::from_translation(v(c)) * Affine3A::from_quat(turn(deg)) * Affine3A::from_translation(-v(c));
        let of = self.cube(c, s, m).of;
        self.xf = was;
        Cut { b: self, of }
    }
    /// A block that is one size at its foot and another at its head: each is a middle, how wide and how deep.
    pub fn taper(&mut self, foot: P3, fs: [f32; 2], head: P3, hs: [f32; 2], m: Stuff) -> Cut<'_> {
        let end = |c: P3, s: [f32; 2]| [[c[0] - s[0] * 0.5, c[1], c[2] - s[1] * 0.5], [c[0] + s[0] * 0.5, c[1], c[2] - s[1] * 0.5], [c[0] + s[0] * 0.5, c[1], c[2] + s[1] * 0.5], [c[0] - s[0] * 0.5, c[1], c[2] + s[1] * 0.5]];
        let (a, b) = (end(foot, fs), end(head, hs));
        self.hull([a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]], m)
    }
    /// A bar from one point to another, so wide across and so high.
    pub fn beam(&mut self, a: P3, b: P3, w: f32, h: f32, m: Stuff) -> Cut<'_> {
        let (p, q) = (v(a), v(b));
        let (r, u, d) = across(q - p);
        let was = self.xf;
        self.xf = was * Affine3A::from_mat3_translation(Mat3::from_cols(r, u, -d), (p + q) * 0.5);
        let of = self.cube([0.0; 3], [w, h, (q - p).length()], m).of;
        self.xf = was;
        Cut { b: self, of }
    }

    /// Rings of corners, one after another, with skin between them: everything round is made of this. Every ring has as many corners as
    /// the first. `ends`: are the two ends closed?
    pub fn skin(&mut self, rings: &[Vec<Vec3>], ends: [bool; 2], m: Stuff) -> Cut<'_> {
        let n = rings[0].len();
        self.lump(rings.iter().flatten().copied());
        if self.dry { return Cut { b: self, of: vec![] }; }
        let long = |r: &Vec<Vec3>| (0..n).map(|i| (r[(i + 1) % n] - r[i]).length()).sum::<f32>();
        // one painting for the whole of it, as wide as its widest ring is round
        let round = rings.iter().map(long).fold(0.0f32, f32::max);
        let mid = |r: &Vec<Vec3>| r.iter().sum::<Vec3>() / n as f32;
        let mut way = vec![0.0f32];
        for w in rings.windows(2) {
            let step = (0..n).map(|i| (w[1][i] - w[0][i]).length()).sum::<f32>() / n as f32;
            way.push(way[way.len() - 1] + step.max(0.002));
        }
        let all = way[way.len() - 1];
        let (w, h) = (count(round).max(n as i32), count(all));
        let axis = mid(&rings[rings.len() - 1]) - mid(&rings[0]);
        // (what lies is lit from above all the same; its painting is of one light all round)
        let face = if axis.normalize_or(Vec3::Y).y.abs() < 0.5 { Vec3::new(0.0, 0.3, -1.0) } else { Vec3::NEG_Z };
        let t = self.tile(m, w, h, face);
        // v runs down: from whichever end is higher
        let up = self.rest_of(self.bone).transform_vector3(self.xf.transform_vector3(axis)).y >= 0.0;
        for (j, r) in rings.windows(2).enumerate() {
            let (v0, v1) = (way[j] / all * h as f32, way[j + 1] / all * h as f32);
            let (v0, v1) = if up { (h as f32 - v0, h as f32 - v1) } else { (v0, v1) };
            let core = (mid(&r[0]) + mid(&r[1])) * 0.5;
            for i in 0..n {
                let k = (i + 1) % n;
                let p = [r[1][i], r[0][i], r[0][k], r[1][k]];
                let q = (p[2] - p[0]).cross(p[3] - p[1]);
                if q.length_squared() < 1e-10 {
                    continue;
                }
                let at = p.iter().sum::<Vec3>() / 4.0;
                // away from the middle; and where that says nothing (a flat ring), along the axis
                let out = at - core;
                let q = if q.dot(out) < 0.0 && out.length_squared() > 1e-8 { -q } else { q };
                let (a, b) = (i as f32 / n as f32 * w as f32, (i + 1) as f32 / n as f32 * w as f32);
                self.lay(p, q.normalize(), [Vec2::new(a, v1), Vec2::new(a, v0), Vec2::new(b, v0), Vec2::new(b, v1)], t, false);
            }
        }
        let mut of = vec![(F::Skin, t)];
        for (end, r, d) in [(0, &rings[0], -axis), (1, &rings[rings.len() - 1], axis)] {
            if ends[end] {
                let t = self.lid(r, d.normalize_or(Vec3::Y), m);
                of.push((if self.xf.transform_vector3(d).y > 0.0 { F::Top } else { F::Under }, t));
            }
        }
        Cut { b: self, of }
    }
    /// A flat piece within a round of corners.
    pub fn lid(&mut self, r: &[Vec3], n: Vec3, m: Stuff) -> u32 {
        if self.dry { return 0; }
        let (x, y, _) = across(n);
        let c = r.iter().sum::<Vec3>() / r.len() as f32;
        let flat: Vec<Vec2> = r.iter().map(|p| Vec2::new((*p - c).dot(x), -(*p - c).dot(y))).collect();
        let (lo, hi) = flat.iter().fold((Vec2::MAX, Vec2::MIN), |b, p| (b.0.min(*p), b.1.max(*p)));
        let (w, h) = (count(hi.x - lo.x), count(hi.y - lo.y));
        let t = self.tile(Stuff { weave: match m.weave { crate::paint::Weave::Rings(_) | crate::paint::Weave::Ribs(_) | crate::paint::Weave::Sinew => crate::paint::Weave::Cast, w => w }, ..m }, w, h, n);
        let k = Vec2::new(w as f32, h as f32) / (hi - lo).max(Vec2::splat(1e-4));
        let uv = |i: usize| (flat[i] - lo) * k;
        let l = r.len();
        for i in (1..l - 1).step_by(2) {
            let q = [0, i, i + 1, (i + 2).min(l - 1)];
            self.lay(q.map(|i| r[i]), n, q.map(uv), t, false);
        }
        t
    }
    /// Corners on a circle, across a direction.
    pub fn round(c: Vec3, d: Vec3, r: f32, n: usize) -> Vec<Vec3> {
        let (x, y, _) = across(d);
        (0..n).map(|i| { let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU; c + (x * a.cos() + y * a.sin()) * r }).collect()
    }
    /// A round bar or a drum, `n` sides to it.
    pub fn tube(&mut self, a: P3, b: P3, r: f32, n: usize, m: Stuff) -> Cut<'_> {
        self.cone(a, b, r, r, n, m)
    }
    pub fn cone(&mut self, a: P3, b: P3, ra: f32, rb: f32, n: usize, m: Stuff) -> Cut<'_> {
        let (a, b) = (v(a), v(b));
        let rings = [Self::round(a, b - a, ra.max(0.002), n), Self::round(b, b - a, rb.max(0.002), n)];
        self.skin(&rings, [ra > 0.004, rb > 0.004], m)
    }
    /// Turned on a lathe: along an axis from `at`, how far out it is at which height. An open end is one that begins or ends in the middle.
    pub fn lathe(&mut self, at: P3, way: P3, line: &[[f32; 2]], n: usize, m: Stuff) -> Cut<'_> {
        let (c, d) = (v(at), v(way).normalize_or(Vec3::Y));
        let rings: Vec<Vec<Vec3>> = line.iter().map(|q| Self::round(c + d * q[1], d, q[0].max(0.002), n)).collect();
        self.skin(&rings, [line[0][0] > 0.004, line[line.len() - 1][0] > 0.004], m)
    }
    /// A vessel: the same, with a wall so thick and open at the top, so that one can look into it. The line is of its outside, from
    /// the foot up.
    pub fn vessel(&mut self, at: P3, line: &[[f32; 2]], wall: f32, n: usize, out: Stuff, inside: Stuff) -> Cut<'_> {
        let c = v(at);
        let ring = |r: f32, y: f32| Self::round(c + Vec3::Y * y, Vec3::Y, r.max(0.002), n);
        let outer: Vec<Vec<Vec3>> = line.iter().map(|q| ring(q[0], q[1])).collect();
        if self.dry { return self.skin(&outer, [true, false], out); }
        let foot = line[0][1] + wall;
        let mut inner: Vec<[f32; 2]> = line.iter().map(|q| [(q[0] - wall).max(0.01), q[1].max(foot)]).collect();
        inner[0][1] = foot;
        let hi = line[line.len() - 1];
        // (the inside looks inward: its skin is laid from the top down and turned over)
        let rings: Vec<Vec<Vec3>> = inner.iter().map(|q| ring(q[0], q[1])).collect();
        let at = self.faces.len();
        self.skin(&rings, [false, false], inside);
        for f in &mut self.faces[at..] {
            f.n = -f.n;
        }
        self.lumps.pop();
        let l: Vec<Vec3> = rings[0].clone();
        self.lid(&l, Vec3::Y, inside);
        // the rim
        let (a, b) = (ring(hi[0], hi[1]), ring((hi[0] - wall).max(0.01), hi[1]));
        self.brim(&a, &b, out);
        self.skin(&outer, [true, false], out)
    }
    /// A ring that is open in the middle, so that one can look or fall through it (a [`Bench::lathe`] is closed at its ends). The line goes once round its section: how far from the middle, how high.
    pub fn collar(&mut self, at: P3, line: &[[f32; 2]], n: usize, m: Stuff) -> Cut<'_> {
        let c = v(at);
        let rings: Vec<Vec<Vec3>> = line.iter().map(|q| Self::round(c + Vec3::Y * q[1], Vec3::Y, q[0].max(0.002), n)).collect();
        self.lump(rings.iter().flatten().copied());
        if self.dry { return Cut { b: self, of: vec![] }; }
        let mid = line.iter().fold(Vec2::ZERO, |a, q| a + Vec2::from(*q)) / line.len() as f32;
        let mut of = vec![];
        for j in 0..line.len() {
            let l = (j + 1) % line.len();
            let (a, b, p, q) = (&rings[j], &rings[l], Vec2::from(line[j]), Vec2::from(line[l]));
            // (which way this side of it looks: away from the middle of the section)
            let side = (q - p).perp().normalize_or(Vec2::Y);
            let side = if side.dot((p + q) * 0.5 - mid) < 0.0 { -side } else { side };
            let (w, h) = (count(p.x.max(q.x) * std::f32::consts::TAU).max(n as i32), count((q - p).length()));
            let t = self.tile(m, w, h, if side.y.abs() > 0.7 { Vec3::Y * side.y } else { Vec3::NEG_Z });
            for i in 0..n {
                let k = (i + 1) % n;
                let to = (a[i] + a[k] + b[i] + b[k]) * 0.25 - c;
                let out = Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::Z) * side.x + Vec3::Y * side.y;
                let (u0, u1) = (i as f32 / n as f32 * w as f32, (i + 1) as f32 / n as f32 * w as f32);
                self.lay([b[i], a[i], a[k], b[k]], out, [Vec2::new(u0, 0.0), Vec2::new(u0, h as f32), Vec2::new(u1, h as f32), Vec2::new(u1, 0.0)], t, false);
            }
            of.push((if side.y > 0.7 { F::Top } else if side.y < -0.7 { F::Under } else { F::Skin }, t));
        }
        Cut { b: self, of }
    }
    /// A flat ring between two rounds of corners, looking up.
    fn brim(&mut self, a: &[Vec3], b: &[Vec3], m: Stuff) {
        if self.dry { return; }
        let n = a.len();
        let long: f32 = (0..n).map(|i| (a[(i + 1) % n] - a[i]).length()).sum();
        let wide = (a[0] - b[0]).length();
        let (w, h) = (count(long), count(wide));
        let t = self.tile(m, w, h, Vec3::Y);
        for i in 0..n {
            let k = (i + 1) % n;
            let (u0, u1) = (i as f32 / n as f32 * w as f32, (i + 1) as f32 / n as f32 * w as f32);
            self.lay([b[i], a[i], a[k], b[k]], Vec3::Y, [Vec2::new(u0, 0.0), Vec2::new(u0, h as f32), Vec2::new(u1, h as f32), Vec2::new(u1, 0.0)], t, false);
        }
    }
    /// A pipe through a row of points, mitred where it bends.
    pub fn pipe(&mut self, path: &[P3], r: f32, n: usize, m: Stuff) -> Cut<'_> {
        let w: Vec<(Vec3, f32)> = path.iter().map(|p| (v(*p), r)).collect();
        self.gut(&w, n, m)
    }
    /// The same, as thick at each point as one likes: a gut, a neck, a horn.
    pub fn gut(&mut self, path: &[(Vec3, f32)], n: usize, m: Stuff) -> Cut<'_> {
        let l = path.len();
        let dir = |i: usize| { let a = path[i.saturating_sub(1)].0; let b = path[(i + 1).min(l - 1)].0; (b - a).normalize_or(Vec3::Y) };
        // carry one direction along so that it does not twist
        let (mut x, _, _) = across(dir(0));
        let mut rings = vec![];
        for (i, (c, r)) in path.iter().enumerate() {
            let d = dir(i);
            x = (x - d * x.dot(d)).normalize_or(across(d).0);
            let y = d.cross(x);
            // (at a bend the ring lies on the slant, and has to be longer there)
            let k = if i > 0 && i + 1 < l { let e = (path[i + 1].0 - *c).normalize_or(d); 1.0 / d.dot(e).max(0.5) } else { 1.0 };
            let bend = if i > 0 && i + 1 < l { ((path[i + 1].0 - *c).normalize_or(d) - (*c - path[i - 1].0).normalize_or(d)).normalize_or(Vec3::ZERO) } else { Vec3::ZERO };
            rings.push((0..n).map(|j| { let a = (j as f32 + 0.5) / n as f32 * std::f32::consts::TAU; let o = x * a.cos() + y * a.sin(); let o = o + bend * o.dot(bend) * (k - 1.0); *c + o * r.max(0.002) }).collect::<Vec<Vec3>>());
        }
        self.skin(&rings, [path[0].1 > 0.004, path[l - 1].1 > 0.004], m)
    }
    /// Through points with something round and soft between them: where it is, how wide and how high there, how square (2 a circle, 4 nearly a
    /// block). For necks, skulls, bellies of machines.
    pub fn loft(&mut self, rings: &[(P3, [f32; 2], f32)], way: P3, n: usize, m: Stuff) -> Cut<'_> {
        let (x, y, _) = across(v(way));
        let r: Vec<Vec<Vec3>> = rings.iter().map(|(c, s, pow)| {
            (0..n).map(|i| {
                let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
                let f = |t: f32| t.signum() * t.abs().powf(2.0 / pow);
                v(*c) + x * f(a.cos()) * s[0] * 0.5 + y * f(a.sin()) * s[1] * 0.5
            }).collect()
        }).collect();
        self.skin(&r, [rings[0].1[0] > 0.01, rings[rings.len() - 1].1[0] > 0.01], m)
    }
    /// A flat shape cut out of plate: corners across x and y, so thick along z, its middle at `at`. Corners go round one way; it need not be
    /// convex as long as every corner can be seen from its middle.
    pub fn plate(&mut self, at: P3, ring: &[[f32; 2]], thick: f32, m: Stuff) -> Cut<'_> {
        let c = v(at);
        let put = |z: f32| ring.iter().map(|p| c + Vec3::new(p[0], p[1], z)).collect::<Vec<_>>();
        let (a, b) = (put(-thick * 0.5), put(thick * 0.5));
        let n = ring.len();
        self.lump(a.iter().chain(&b).copied());
        if self.dry { return Cut { b: self, of: vec![] }; }
        let mut of = vec![];
        let long: f32 = (0..n).map(|i| (a[(i + 1) % n] - a[i]).length()).sum();
        let (w, h) = (count(long), count(thick));
        let t = self.tile(m, w, h, Vec3::X);
        let mid = a.iter().sum::<Vec3>() / n as f32;
        let mut u = 0.0;
        for i in 0..n {
            let k = (i + 1) % n;
            let e = (a[k] - a[i]).length() / long * w as f32;
            let q = (a[k] - a[i]).cross(Vec3::Z);
            let q = if q.dot((a[i] + a[k]) * 0.5 - mid) < 0.0 { -q } else { q };
            self.lay([a[i], b[i], b[k], a[k]], q.normalize_or(Vec3::Y), [Vec2::new(u, 0.0), Vec2::new(u, h as f32), Vec2::new(u + e, h as f32), Vec2::new(u + e, 0.0)], t, false);
            u += e;
        }
        of.push((F::Skin, t));
        for (r, d, f) in [(&a, Vec3::NEG_Z, F::Front), (&b, Vec3::Z, F::Back)] {
            // a fan about its middle, so that teeth come out right
            let (lo, hi) = r.iter().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p)));
            let (w, h) = (count(hi.x - lo.x), count(hi.y - lo.y));
            let t = self.tile(m, w, h, d);
            let s = Vec2::new(w as f32 / (hi.x - lo.x).max(1e-3), h as f32 / (hi.y - lo.y).max(1e-3));
            let uv = |p: Vec3| Vec2::new((p.x - lo.x) * s.x, (hi.y - p.y) * s.y);
            let c = r.iter().sum::<Vec3>() / n as f32;
            for i in 0..n {
                let (p, q) = (r[i], r[(i + 1) % n]);
                self.lay([c, p, q, q], d, [uv(c), uv(p), uv(q), uv(q)], t, false);
            }
            of.push((f, t));
        }
        Cut { b: self, of }
    }
    /// A sheet thin as paper, seen from both sides: a corner of it above, one side along, one side down.
    pub fn sheet(&mut self, at: P3, along: P3, down: P3, m: Stuff) -> Cut<'_> {
        let (o, a, d) = (v(at), v(along), v(down));
        self.lump([o, o + a, o + d, o + a + d]);
        if self.dry { return Cut { b: self, of: vec![] }; }
        let t = self.face([o, o + d, o + d + a, o + a], a.cross(-d).normalize_or(Vec3::X), m, true);
        Cut { b: self, of: vec![(F::Skin, t)] }
    }
    /// One face between any four corners (left above, left below, right below, right above). It looks as nearly as it can along `out`; without
    /// one it is thin and seen from both sides.
    pub fn quad(&mut self, c: [Vec3; 4], out: Option<Vec3>, m: Stuff) {
        self.lump(c);
        let n = (c[2] - c[0]).cross(c[3] - c[1]).normalize_or(Vec3::Y);
        let n = if out.is_some_and(|o| n.dot(o) < 0.0) { -n } else { n };
        self.face(c, n, m, out.is_none());
    }
}

pub(crate) fn boxed(p: impl IntoIterator<Item = Vec3>) -> (Vec3, Vec3) {
    p.into_iter().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(p), b.1.max(p)))
}

impl Cut<'_> {
    /// Do something to the painting of some faces.
    pub fn draw(self, on: F, mut f: impl FnMut(&mut Tile, &mut Dice)) -> Self {
        // (nothing is painted on what is only bones)
        if self.b.dry { return self; }
        for (k, t) in &self.of {
            if on.takes(*k) {
                f(&mut self.b.tiles[*t as usize], &mut self.b.paint);
            }
        }
        self
    }
    /// Another stuff on some faces.
    pub fn clad(self, on: F, m: Stuff) -> Self {
        self.draw(on, |t, d| *t = Tile::of(m, t.w, t.h, Facing::Side, d.next()))
    }
    /// A band of another stuff across them, from so far down, so high (metres; from below if the first is negative).
    pub fn band(self, on: F, from: f32, high: f32, m: Stuff) -> Self {
        self.draw(on, |t, d| {
            let (a, h) = ((from / TEXEL).round() as i32, (high / TEXEL).round().max(1.0) as i32);
            let a = if from < 0.0 { t.h + a } else { a };
            let q = Tile::of(m, t.w, h, Facing::Side, d.next());
            for y in 0..h { for x in 0..t.w { t.put(x, a + y, q.get(x, y)); } }
        })
    }
    /// All of them but a rim so wide, of another stuff, sunk into it.
    pub fn inlay(self, on: F, rim: f32, m: Stuff) -> Self {
        self.draw(on, |t, d| {
            let r = (rim / TEXEL).round().max(1.0) as i32;
            let (w, h) = (t.w - r * 2, t.h - r * 2);
            if w > 0 && h > 0 {
                let q = Tile::of(m, w, h, Facing::Side, d.next());
                for y in 0..h { for x in 0..w { t.put(r + x, r + y, q.get(x, y)); } }
                t.frame(r - 1, -1.4);
            }
        })
    }
    /// A panel let into them, no larger than a rim: a line round it, and rivets in its corners.
    pub fn panel(self, on: F, rim: f32) -> Self {
        self.draw(on, |t, _| {
            let r = (rim / TEXEL).round().max(1.0) as i32;
            if t.w > r * 2 + 4 && t.h > r * 2 + 4 {
                t.frame(r, -1.5);
                t.frame(r + 1, 0.8);
                for (x, y) in [(r + 3, r + 3), (t.w - r - 4, r + 3), (r + 3, t.h - r - 4), (t.w - r - 4, t.h - r - 4)] {
                    t.lift(x, y, 2.2);
                    t.lift(x, y + 1, -1.6);
                }
            }
        })
    }
    /// Openings one looks into the dark through: the first so far from the left and from above (metres), so large, so many across and down.
    #[allow(clippy::too_many_arguments)]
    pub fn vents(self, on: F, at: [f32; 2], size: [f32; 2], step: [f32; 2], n: [i32; 2], c: Rgba) -> Self {
        let t_ = |m: f32| (m / TEXEL).round() as i32;
        self.draw(on, |t, _| {
            for j in 0..n[1] {
                for i in 0..n[0] {
                    let (u, v) = (t_(at[0] + step[0] * i as f32), t_(at[1] + step[1] * j as f32));
                    let (w, h) = (t_(size[0]).max(1), t_(size[1]).max(1));
                    t.rect(u, v, w, h, c);
                    for x in u..u + w { t.lift(x, v - 1, -1.2); t.lift(x, v + h, 1.0); }
                }
            }
        })
    }
    /// Stencilled letters: so far from the left and from above, in metres, `size` squares to a stroke.
    pub fn stencil(self, on: F, at: [f32; 2], s: &str, size: i32, c: u32) -> Self {
        self.draw(on, |t, _| t.stencil((at[0] / TEXEL) as i32, (at[1] / TEXEL) as i32, s, size, c, 0.34))
    }
    /// Letters in the middle of the face that somebody goes over with a brush every year: nothing of them has come off.
    pub fn kept(self, on: F, s: &str, size: i32, c: u32) -> Self {
        self.draw(on, |t, _| {
            let w = s.chars().count() as i32 * 4 * size - size;
            let (u, v) = ((t.w - w) / 2, (t.h - 5 * size) / 2);
            t.stencil(u, v, s, size, c, 0.0);
        })
    }
    /// The same in the middle of the face.
    pub fn sign(self, on: F, s: &str, size: i32, c: u32) -> Self {
        self.draw(on, |t, _| {
            let w = s.chars().count() as i32 * 4 * size - size;
            t.stencil((t.w - w) / 2, (t.h - 5 * size) / 2, s, size, c, 0.30);
        })
    }
}
