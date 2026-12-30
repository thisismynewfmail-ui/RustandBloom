//! The bench: solids that a weapon is put together from, and the paint that goes on each face.
//!
//! Measures are in texels, [`TEXEL`] of a metre each. The muzzle looks to -z, up is +y, the
//! shooter's right is +x, and the bore lies along x = 0, y = 0. Whatever is made between
//! `on(bone, ..)` belongs to a part that can move by itself.

use crate::dice::Dice;
use crate::look::Look;
use crate::paint::{Facing, Mat, Tile, HOLE, VOID};
use crate::parts::Slot;
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};

/// How big one square of a weapon is, in metres. A little finer than the world, so that a fist
/// closes on a grip and a sight has room for a notch.
pub const TEXEL: f32 = 1.0 / 48.0;

pub type P3 = [f32; 3];

macro_rules! bones {
    ($($(#[$doc:meta])* $id:ident),*) => {
        /// The parts of a weapon that move against one another.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
        #[repr(u8)]
        pub enum Bone { $($(#[$doc])* $id),* }
        impl Bone {
            pub const ALL: &'static [Bone] = &[$(Bone::$id),*];
        }
    };
}
bones! {
    #[default] Body, Trigger, /** slide, bolt or cocking handle: goes back */ Bolt, Hammer, /** whatever is taken out to load it */ Mag, /** turns with each shot */ Cylinder,
    /** what the cylinder hangs on */ Crane, /** a bundle of barrels */ Spin, Pump, /** barrels that drop open */ Hinge, Lever, /** the round, bolt or arrow that is up next */ Round,
    Ram, StringU, StringD, LimbU, LimbD, /** lights up with the charge */ Coil, Prong, Fan, /** hangs, and swings */ Charm, Cover, Crank
}

/// How one part moves: what it does as its share of the way goes from nought to one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    pub bone: Bone,
    pub pivot: Vec3,
    pub axis: Vec3,
    /// degrees at the end of the way
    pub turn: f32,
    /// and how far it has slid
    pub slide: Vec3,
    /// what it is fastened to
    pub on: Bone,
}

#[derive(Clone, Copy, Debug)]
pub struct Face {
    /// back above, back below, front below, front above
    pub p: [Vec3; 4],
    pub n: Vec3,
    /// in squares of its tile
    pub uv: [Vec2; 4],
    pub tile: u32,
    pub bone: Bone,
    /// which part of the weapon it is on
    pub slot: Slot,
    /// thin as paper, and seen from both sides
    pub two: bool,
}

/// How the other hand takes hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Palm {
    /// cupped under a fore-end
    #[default]
    Under,
    /// round a grip of its own that hangs down
    Upright,
    /// round the fingers of the first hand
    Over,
    /// on a handle across the top
    Top,
    /// closed round a shaft
    Shaft,
}

/// Places on a weapon that hands, eyes and smoke want to know of.
#[derive(Clone, Debug, Default)]
pub struct Points {
    /// the middle of the fist that has the trigger
    pub grip: Vec3,
    /// how far the grip leans, degrees: its foot toward the shooter
    pub rake: f32,
    /// a grip that is itself as large as a hand is taken hold of from outside: so far to the side of its middle (x, on whichever side that hand is), up and back; nought, and it goes through the fist
    pub palm: Vec3,
    pub fore: Option<(Vec3, Palm)>,
    /// where it meets the shoulder
    pub butt: Option<Vec3>,
    /// what the eye looks along: over the back sight
    pub eye: Vec3,
    pub muzzle: Vec3,
    /// more than one bore: where each of them is
    pub bores: Vec<Vec3>,
    pub eject: Option<Vec3>,
    /// where a hand takes hold of what is taken out to load it
    pub mag: Option<Vec3>,
    pub bolt: Option<Vec3>,
    /// where single rounds go in
    pub gate: Option<Vec3>,
    pub hammer: Option<Vec3>,
    /// the end of a ramrod
    pub ram: Option<Vec3>,
    pub sling: Option<[Vec3; 2]>,
    /// the part that does the harm in the hand: from the hilt to the tip
    pub edge: Option<[Vec3; 2]>,
    /// where sparks jump: pairs
    pub prongs: Vec<[Vec3; 2]>,
    /// where it glows, and how strongly it lights what is round it
    pub lamp: Option<(Vec3, f32)>,
}

/// Which faces of a solid are meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum F { R, L, Top, Under, Front, Back, UpR, UpL, LoR, LoL,
    // several at once
    Sides, Ends, Upper, Lower, Flanks, Round, All }
impl F {
    fn takes(self, f: F) -> bool {
        self == f
            || match self {
                F::Sides => matches!(f, F::R | F::L),
                F::Ends => matches!(f, F::Front | F::Back),
                F::Upper => matches!(f, F::UpR | F::UpL),
                F::Lower => matches!(f, F::LoR | F::LoL),
                F::Flanks => matches!(f, F::R | F::L | F::UpR | F::UpL | F::LoR | F::LoL),
                F::Round => !matches!(f, F::Front | F::Back),
                F::All => true,
                _ => false,
            }
    }
}

/// The box round one solid, and what it moves with: for seeing that nothing hangs in the air.
#[derive(Clone, Copy, Debug)]
pub struct Lump {
    pub bone: Bone,
    pub lo: Vec3,
    pub hi: Vec3,
}

pub struct Bench {
    pub lumps: Vec<Lump>,
    pub faces: Vec<Face>,
    pub tiles: Vec<Tile>,
    pub look: Look,
    pub at: Points,
    pub joints: Vec<Joint>,
    pub dice: Dice,
    /// which part is being made
    pub slot: Slot,
    bone: Bone,
    xf: Affine3A,
}

/// The faces of what has just been made, for painting on.
pub struct Cut<'a> {
    b: &'a mut Bench,
    of: Vec<(F, u32)>,
}

fn v(p: P3) -> Vec3 {
    Vec3::from(p)
}
fn turn(d: P3) -> Quat {
    Quat::from_rotation_y(d[1].to_radians()) * Quat::from_rotation_x(d[0].to_radians()) * Quat::from_rotation_z(d[2].to_radians())
}
fn count(len: f32) -> i32 {
    (len.abs() + 0.02).round().max(1.0) as i32
}
fn facing(n: Vec3) -> Facing {
    if n.y > 0.86 { Facing::Top } else if n.y > 0.32 { Facing::Upper } else if n.y < -0.86 { Facing::Under } else if n.y < -0.32 { Facing::Lower } else if n.z.abs() > 0.7 { Facing::End } else { Facing::Side }
}

impl Bench {
    pub fn new(look: Look, dice: Dice) -> Bench {
        Bench { lumps: vec![], faces: vec![], tiles: vec![], look, at: Points::default(), joints: vec![], dice, slot: Slot::Frame, bone: Bone::Body, xf: Affine3A::IDENTITY }
    }

    // ------------------------------------------------------------- where, and as part of what

    /// What is made inside belongs to a part that moves.
    pub fn on(&mut self, bone: Bone, f: impl FnOnce(&mut Bench)) {
        let was = std::mem::replace(&mut self.bone, bone);
        f(self);
        self.bone = was;
    }
    /// What is made inside is made in a space of its own, and that lies like this in the one outside.
    pub fn within(&mut self, xf: Affine3A, f: impl FnOnce(&mut Bench)) {
        let was = self.xf;
        self.xf = was * xf;
        f(self);
        self.xf = was;
    }
    /// Made straight, and then turned about a point: degrees about x (up toward the shooter),
    /// y and z.
    pub fn turned(&mut self, about: P3, deg: P3, f: impl FnOnce(&mut Bench)) {
        let c = v(about);
        self.within(Affine3A::from_translation(c) * Affine3A::from_quat(turn(deg)) * Affine3A::from_translation(-c), f);
    }
    pub fn moved(&mut self, by: P3, f: impl FnOnce(&mut Bench)) {
        self.within(Affine3A::from_translation(v(by)), f);
    }
    /// Once on the right, and once more on the left.
    pub fn both(&mut self, mut f: impl FnMut(&mut Bench)) {
        f(self);
        self.within(Affine3A::from_scale(Vec3::new(-1.0, 1.0, 1.0)), f);
    }
    /// Where a point of what is being made comes out.
    pub fn spot(&self, p: P3) -> Vec3 {
        self.xf.transform_point3(v(p))
    }

    /// Say how a part slides.
    pub fn slides(&mut self, bone: Bone, by: P3) {
        self.join(Joint { bone, pivot: Vec3::ZERO, axis: Vec3::X, turn: 0.0, slide: v(by), on: Bone::Body });
    }
    /// Say how a part turns: about a point and an axis, so many degrees.
    pub fn swings(&mut self, bone: Bone, about: P3, axis: P3, deg: f32) {
        self.join(Joint { bone, pivot: v(about), axis: v(axis), turn: deg, slide: Vec3::ZERO, on: Bone::Body });
    }
    pub fn join(&mut self, j: Joint) {
        self.joints.retain(|q| q.bone != j.bone);
        self.joints.push(j);
    }
    /// Fasten one moving part to another.
    pub fn hang(&mut self, bone: Bone, on: Bone) {
        if let Some(j) = self.joints.iter_mut().find(|j| j.bone == bone) {
            j.on = on;
        }
    }

    // ------------------------------------------------------------- faces

    fn lump(&mut self, p: impl IntoIterator<Item = Vec3>) {
        let (lo, hi) = p.into_iter().map(|p| self.xf.transform_point3(p)).fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(p), b.1.max(p)));
        self.lumps.push(Lump { bone: self.bone, lo, hi });
    }
    fn sheet(&mut self, t: Tile) -> u32 {
        self.tiles.push(t);
        self.tiles.len() as u32 - 1
    }
    /// A face from its four corners: back above, back below, front below, front above.
    fn face(&mut self, c: [Vec3; 4], n: Vec3, w: i32, h: i32, mat: Mat) -> u32 {
        let way = facing((self.xf.matrix3 * n).normalize_or(n));
        let t = Tile::of(mat, w, h, way, &mut self.dice);
        let tile = self.sheet(t);
        let (w, h) = (w as f32, h as f32);
        self.lay(c, n, [Vec2::ZERO, Vec2::new(0.0, h), Vec2::new(w, h), Vec2::new(w, 0.0)], tile, false);
        tile
    }
    fn lay(&mut self, c: [Vec3; 4], n: Vec3, uv: [Vec2; 4], tile: u32, two: bool) {
        let m = Mat3::from(self.xf.matrix3);
        let p = c.map(|q| self.xf.transform_point3(q));
        self.faces.push(Face { p, n: (m * n).normalize_or(Vec3::Y), uv, tile, bone: self.bone, slot: self.slot, two });
    }

    /// Eight corners: the back end first (left below, right below, right above, left above), then
    /// the front end the same way round.
    pub fn hull(&mut self, c: [P3; 8], mat: Mat) -> Cut<'_> {
        let q = c.map(v);
        self.lump(q);
        let [blb, brb, brt, blt, flb, frb, frt, flt] = q;
        let len = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| count(((a - b).length() + (c - d).length()) * 0.5);
        let mut of = vec![];
        for (f, p) in [(F::R, [brt, brb, frb, frt]), (F::L, [blt, blb, flb, flt]), (F::Top, [blt, brt, frt, flt]), (F::Under, [brb, blb, flb, frb]), (F::Front, [frt, frb, flb, flt]), (F::Back, [blt, blb, brb, brt])] {
            let (w, h) = (len(p[3], p[0], p[2], p[1]), len(p[1], p[0], p[2], p[3]));
            // away from the middle of the whole
            let mid = q.iter().sum::<Vec3>() / 8.0;
            let n = (p[2] - p[0]).cross(p[3] - p[1]);
            let at = p.iter().sum::<Vec3>() / 4.0;
            let n = if n.dot(at - mid) < 0.0 { -n } else { n };
            if n.length_squared() < 1e-6 {
                continue;
            }
            let t = self.face(p, n.normalize(), w, h, mat);
            of.push((f, t));
        }
        Cut { b: self, of }
    }
    /// A block, from its middle and how wide, high and long it is.
    pub fn cube(&mut self, c: P3, s: P3, mat: Mat) -> Cut<'_> {
        let (x, y, z) = (s[0] * 0.5, s[1] * 0.5, s[2] * 0.5);
        let q = |a: f32, b: f32, d: f32| [c[0] + a * x, c[1] + b * y, c[2] + d * z];
        self.hull([q(-1., -1., 1.), q(1., -1., 1.), q(1., 1., 1.), q(-1., 1., 1.), q(-1., -1., -1.), q(1., -1., -1.), q(1., 1., -1.), q(-1., 1., -1.)], mat)
    }
    /// The same, turned about its own middle.
    pub fn cube_r(&mut self, c: P3, s: P3, deg: P3, mat: Mat) -> Cut<'_> {
        let was = self.xf;
        self.xf = was * Affine3A::from_translation(v(c)) * Affine3A::from_quat(turn(deg)) * Affine3A::from_translation(-v(c));
        let of = self.cube(c, s, mat).of;
        self.xf = was;
        Cut { b: self, of }
    }
    /// A block that is one size at the back and another at the front: each end is where it lies
    /// along the weapon, the height of its middle, how wide and how high.
    pub fn taper(&mut self, back: [f32; 4], front: [f32; 4], mat: Mat) -> Cut<'_> {
        let end = |e: [f32; 4]| {
            let (z, y, w, h) = (e[0], e[1], e[2] * 0.5, e[3] * 0.5);
            [[-w, y - h, z], [w, y - h, z], [w, y + h, z], [-w, y + h, z]]
        };
        let (a, b) = (end(back), end(front));
        self.hull([a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]], mat)
    }

    /// A square bar set on its corner, as barrels are: `side` across each of its four faces,
    /// from `back` to `front` along the bore.
    pub fn bar(&mut self, c: [f32; 2], side: f32, back: f32, front: f32, mat: Mat) -> Cut<'_> {
        let r = side * std::f32::consts::FRAC_1_SQRT_2;
        let ring = [Vec2::new(0.0, r), Vec2::new(r, 0.0), Vec2::new(0.0, -r), Vec2::new(-r, 0.0)].map(|q| q + Vec2::from(c));
        let (w, h) = (count(back - front), count(side));
        self.lump(ring.iter().flat_map(|q| [q.extend(back), q.extend(front)]));
        let mut of = vec![];
        for (f, hi, lo, n) in [(F::UpR, 0, 1, [1.0, 1.0]), (F::UpL, 0, 3, [-1.0, 1.0]), (F::LoR, 1, 2, [1.0, -1.0]), (F::LoL, 3, 2, [-1.0, -1.0])] {
            let (a, b) = (ring[hi], ring[lo]);
            let p = [a.extend(back), b.extend(back), b.extend(front), a.extend(front)];
            let n = Vec3::new(n[0], n[1], 0.0).normalize();
            let t = self.face(p, n, w, h, mat);
            of.push((f, t));
        }
        for (f, z, n) in [(F::Front, front, Vec3::NEG_Z), (F::Back, back, Vec3::Z)] {
            let t = self.face([ring[0], ring[3], ring[2], ring[1]].map(|q| q.extend(z)), n, h, h, mat);
            of.push((f, t));
        }
        Cut { b: self, of }
    }

    /// Any round of corners, drawn out along the bore. The ends are painted square to the world.
    pub fn drum(&mut self, ring: &[[f32; 2]], back: f32, front: f32, mat: Mat) -> Cut<'_> {
        let r: Vec<Vec2> = ring.iter().map(|p| Vec2::from(*p)).collect();
        let of = self.extrude(&r, back, front, mat, &|q, d| q.extend(d));
        Cut { b: self, of }
    }
    /// The same drawn out from left to right: corners are where along the bore, and how high.
    pub fn slab(&mut self, ring: &[[f32; 2]], x0: f32, x1: f32, mat: Mat) -> Cut<'_> {
        let r: Vec<Vec2> = ring.iter().map(|p| Vec2::from(*p)).collect();
        let of = self.extrude(&r, x0, x1, mat, &|q, d| Vec3::new(d, q.y, q.x));
        Cut { b: self, of }
    }
    /// The same drawn out upward: corners are across, and along the bore. (What stands is painted lying down: `u` runs from its foot to
    /// its top, and what looks like the lowest row of a drawing is a column of it.)
    pub fn post(&mut self, ring: &[[f32; 2]], y0: f32, y1: f32, mat: Mat) -> Cut<'_> {
        let r: Vec<Vec2> = ring.iter().map(|p| Vec2::from(*p)).collect();
        let of = self.extrude(&r, y0, y1, mat, &|q, d| Vec3::new(q.x, d, q.y));
        Cut { b: self, of }
    }
    fn extrude(&mut self, r: &[Vec2], a: f32, b: f32, mat: Mat, put: &dyn Fn(Vec2, f32) -> Vec3) -> Vec<(F, u32)> {
        let n = r.len();
        let mid = r.iter().sum::<Vec2>() / n as f32;
        let core = put(mid, (a + b) * 0.5);
        let (lo, hi) = r.iter().fold((Vec2::MAX, Vec2::MIN), |q, p| (q.0.min(*p), q.1.max(*p)));
        let along = count(b - a);
        self.lump(r.iter().flat_map(|q| [put(*q, a), put(*q, b)]).collect::<Vec<_>>());
        let mut of = vec![];
        for i in 0..n {
            let (p, q) = (r[i], r[(i + 1) % n]);
            let c = [put(p, a), put(q, a), put(q, b), put(p, b)];
            // the higher edge is the top of the painting; what runs upward is painted along its rise
            let up = c[0].y >= c[1].y - 1e-4;
            let c = if up { c } else { [c[1], c[0], c[3], c[2]] };
            let m = (c[2] - c[0]).cross(c[3] - c[1]);
            let m = if m.dot((c[0] + c[2]) * 0.5 - core) < 0.0 { -m } else { m }.normalize_or(Vec3::Y);
            let t = self.face(c, m, along, count((q - p).length()), mat);
            let f = if m.y > 0.9 { F::Top } else if m.y < -0.9 { F::Under } else if m.x.abs() < 0.2 { if m.z < 0.0 { F::Front } else { F::Back } } else {
                match (m.x > 0.0, m.y) { (true, y) if y > 0.2 => F::UpR, (false, y) if y > 0.2 => F::UpL, (true, y) if y < -0.2 => F::LoR, (false, y) if y < -0.2 => F::LoL, (true, _) => F::R, _ => F::L }
            };
            of.push((f, t));
        }
        // the two ends, in one painting each
        let (w, h) = (count(hi.x - lo.x), count(hi.y - lo.y));
        for d in [a, b] {
            let nrm = (put(mid, d) - core).normalize_or(Vec3::Z);
            let way = facing((self.xf.matrix3 * nrm).normalize_or(nrm));
            let t = Tile::of(mat, w, h, way, &mut self.dice);
            let tile = self.sheet(t);
            let k = Vec2::new(w as f32, h as f32) / (hi - lo).max(Vec2::splat(1e-3));
            // squares run from the back of the weapon to the front, whichever way the corners do
            let uv = |p: Vec2| {
                let q = (p - lo) * k;
                let ahead = put(Vec2::new(1.0, 0.0), 0.0).z.abs() > 0.5;
                Vec2::new(if ahead { w as f32 - q.x } else { q.x }, h as f32 - q.y)
            };
            for i in (1..n - 1).step_by(2) {
                let c = [r[0], r[i], r[i + 1], r[(i + 2).min(n - 1)]];
                self.lay(c.map(|p| put(p, d)), nrm, c.map(uv), tile, false);
            }
            let f = if nrm.y.abs() > 0.7 { if nrm.y > 0.0 { F::Top } else { F::Under } } else if nrm.x.abs() > 0.7 { if nrm.x > 0.0 { F::R } else { F::L } } else if nrm.z < 0.0 { F::Front } else { F::Back };
            of.push((f, tile));
        }
        of
    }

    /// Eight-sided, flat on top: a drum, a cylinder, a heavy barrel. `r` is to the flats.
    pub fn oct(&mut self, c: [f32; 2], r: f32, back: f32, front: f32, mat: Mat) -> Cut<'_> {
        let k = r * 0.4142;
        let ring = [[-k, r], [k, r], [r, k], [r, -k], [k, -r], [-k, -r], [-r, -k], [-r, k]].map(|p| [p[0] + c[0], p[1] + c[1]]);
        self.drum(&ring, back, front, mat)
    }

    /// A rod from one point to another, square, set flat (or on its corner).
    pub fn rod(&mut self, a: P3, b: P3, thick: f32, cornered: bool, mat: Mat) -> Cut<'_> {
        let (p, q) = (v(a), v(b));
        let d = q - p;
        let len = d.length().max(0.01);
        let was = self.xf;
        // its own -z along the way it goes
        let f = d / len;
        let up = if f.y.abs() > 0.95 { Vec3::Z } else { Vec3::Y };
        let r = f.cross(up).normalize();
        let m = Mat3::from_cols(r, r.cross(f), -f);
        self.xf = was * Affine3A::from_mat3_translation(m, (p + q) * 0.5);
        let of = if cornered { self.bar([0.0, 0.0], thick, len * 0.5, -len * 0.5, mat).of } else { self.cube([0.0; 3], [thick, thick, len], mat).of };
        self.xf = was;
        Cut { b: self, of }
    }

    /// A square plate set on its corner against each flank, `x` out from the middle: `side`
    /// across, `out` thick.
    pub fn gem(&mut self, x: f32, y: f32, z: f32, side: f32, out: f32, mat: Mat) -> Cut<'_> {
        let mut of = self.cube_r([x + out * 0.5, y, z], [out, side, side], [45.0, 0.0, 0.0], mat).of;
        of.extend(self.cube_r([-x - out * 0.5, y, z], [out, side, side], [45.0, 0.0, 0.0], mat).of);
        Cut { b: self, of }
    }

    // ------------------------------------------------------------- thin as paper

    /// A picture cut out of sheet: rows of letters from the top, each letter a square, from the
    /// back to the front; full stops are where there is nothing. It stands along the bore at `x`,
    /// its upper back corner at height `y` and at `z`.
    pub fn plate(&mut self, x: f32, y: f32, z: f32, rows: &[&str], mat: Mat) -> Cut<'_> {
        self.plate_at([x, y, z], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0], rows, mat)
    }
    /// The same any way round: where its first corner is, one square along, and one square down.
    pub fn plate_at(&mut self, at: P3, along: P3, down: P3, rows: &[&str], mat: Mat) -> Cut<'_> {
        let (w, h) = (rows.iter().map(|r| r.chars().count()).max().unwrap_or(1) as i32, rows.len() as i32);
        let mut t = Tile::blank(w, h, mat);
        t.print(&self.look, 0, 0, rows);
        let tile = self.sheet(t);
        let (o, a, d) = (v(at), v(along) * w as f32, v(down) * h as f32);
        let (fw, fh) = (w as f32, h as f32);
        self.lump([o, o + d, o + d + a, o + a]);
        self.lay([o, o + d, o + d + a, o + a], a.cross(-d).normalize_or(Vec3::X), [Vec2::ZERO, Vec2::new(0.0, fh), Vec2::new(fw, fh), Vec2::new(fw, 0.0)], tile, true);
        Cut { b: self, of: vec![(F::R, tile)] }
    }
    /// A painting that is there already, thin as paper, and seen from both sides: where its first corner is, one square along, and one square down. (The squares may be
    /// as small as one likes.)
    pub fn sheet_at(&mut self, at: P3, along: P3, down: P3, t: Tile) {
        let (fw, fh) = (t.w as f32, t.h as f32);
        let tile = self.sheet(t);
        let (o, a, d) = (v(at), v(along) * fw, v(down) * fh);
        self.lump([o, o + d, o + d + a, o + a]);
        self.lay([o, o + d, o + d + a, o + a], a.cross(-d).normalize_or(Vec3::X), [Vec2::ZERO, Vec2::new(0.0, fh), Vec2::new(fw, fh), Vec2::new(fw, 0.0)], tile, true);
    }
}

impl Cut<'_> {
    /// Do something to the painting of some faces.
    pub fn draw(self, on: F, mut f: impl FnMut(&mut Tile, &mut Dice)) -> Self {
        for (k, t) in &self.of {
            if on.takes(*k) {
                f(&mut self.b.tiles[*t as usize], &mut self.b.dice);
            }
        }
        self
    }
    /// Print letters on them (`Look::ink`), the first at a square from the back and the top. A
    /// negative square counts from the other end.
    pub fn print(self, on: F, u: i32, v: i32, rows: &[&str]) -> Self {
        let look = self.b.look;
        let (rw, rh) = (rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32, rows.len() as i32);
        self.draw(on, |t, _| {
            let u = if u < 0 { t.w - rw + u + 1 } else { u };
            let v = if v < 0 { t.h - rh + v + 1 } else { v };
            t.print(&look, u, v, rows);
        })
    }
    /// The same for whatever has to be read, or must not be seen the wrong way round: in the same place, but on the left flank
    /// it runs from the muzzle back.
    pub fn write(mut self, on: F, u: i32, v: i32, rows: &[&str]) -> Self {
        let back: Vec<String> = { let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0); rows.iter().map(|r| format!("{r:<w$}").replace(' ', ".").chars().rev().collect()).collect() };
        let back: Vec<&str> = back.iter().map(|r| r.as_str()).collect();
        let all = std::mem::take(&mut self.of);
        let left = |f: F| matches!(f, F::L | F::UpL | F::LoL);
        self.of = all.iter().copied().filter(|q| !left(q.0)).collect();
        self = self.print(on, u, v, rows);
        self.of = all.iter().copied().filter(|q| left(q.0)).collect();
        self = self.print(on, u, v, &back);
        self.of = all;
        self
    }
    /// The dark mouth of a barrel in the middle of whatever looks forward, so many squares wide.
    pub fn bore(self, wide: i32) -> Self {
        self.draw(F::Front, |t, _| {
            let (u, v) = ((t.w - wide) / 2, (t.h - wide) / 2);
            t.rect(u, v, wide + (t.w - wide) % 2, wide + (t.h - wide) % 2, VOID);
        })
    }
    /// Openings one after another: the first at `u`, `w` wide, every `step` squares, from `v`
    /// down, `h` high. `through` cuts right through; otherwise one looks into the dark.
    #[allow(clippy::too_many_arguments)]
    pub fn vents(self, on: F, u: i32, v: i32, w: i32, h: i32, step: i32, n: i32, through: bool) -> Self {
        self.draw(on, |t, _| {
            for i in 0..n {
                t.rect(u + i * step, v, w, h, if through { HOLE } else { VOID });
            }
        })
    }
    /// A ring painted round: `n` squares from `u`, of another material.
    pub fn band(self, u: i32, n: i32, mat: Mat) -> Self {
        self.draw(F::Round, |t, d| {
            let q = Tile::of(mat, n, t.h, Facing::Side, d);
            for x in 0..n {
                for y in 0..t.h {
                    t.put(u + x, y, q.get(x, y));
                }
            }
        })
    }
    /// Paint a whole face over with something else, all but a rim.
    pub fn inlay(self, on: F, rim: i32, mat: Mat) -> Self {
        self.draw(on, |t, d| {
            let (w, h) = (t.w - rim * 2, t.h - rim * 2);
            if w > 0 && h > 0 {
                let q = Tile::of(mat, w, h, Facing::Side, d);
                for y in 0..h {
                    for x in 0..w {
                        t.put(rim + x, rim + y, q.get(x, y));
                    }
                }
            }
        })
    }
}
