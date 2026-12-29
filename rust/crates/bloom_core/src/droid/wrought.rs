//! What comes of somebody in the great works, as it looks.
//!
//! One engine for all of them. A thing is a few real limbs, of that very model, with their casting, their paint, their dirt and their holes, in the bend they were given and cut off where the thing
//! begins; and a handful of iron, brass, leather and glass round them, off the same bench that weapons are made on. All of it becomes one mesh with one painting (`Loose`), and that is what lies on the
//! ground, is in somebody's hand, stands behind a little door, and lies on the table while it is being made (`step`).
//!
//! The thing is built round the limb and not the limb into the thing: how long a hand is says how large the glass between two of them is. So a hundred models go through one recipe. Iron has the
//! colour of the shell in it, fittings that of the second coat, cord that of the hair; and what looks at one is the eye that they had.

use super::book::Art;
use super::code::Cast;
use super::form::{loose_as, Figure, Loose};
use self::husk::{Chalk, Gone};
use super::{shell, Limb, Lump, Seat};
use crate::body::mesh::Surf;
use crate::body::shape::PX;
use crate::body::skeleton::{Frames, Pose as Bent, Rest, B};
use crate::color::{Canvas, Rgb};
use crate::rng::{hash, hash01, splitmix};
use bloom_arms::dice::Dice;
use bloom_arms::kit::{Bench, F};
use bloom_arms::look::{self, Look, BARE};
use bloom_arms::model::Model;
use bloom_arms::paint::{blend, tidy, tone, Mat, Tile, HOLE};
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};

pub mod roadster;

/// All of it is there.
pub const WHOLE: u8 = u8::MAX;
/// Texels of iron to the metre: as fine as weapons are.
const T: f32 = 48.0;

/// The colour of somebody's hair, and of their eyes, as they came out of the works: that is what cord is dyed in, and what glass has for a colour, in whatever is made of them. Whoever never had any
/// hair has the colour of what is in the gaps of them; and whoever has lamps for eyes, that of the lamps.
pub fn hair_and_eyes(l: &Limb, cast: &Cast) -> (Rgb, Rgb) {
    let m = l.model();
    let (hair, eyes) = match m.art {
        Art::Nan(a) => (a.hair, a.iris),
        Art::Fem(a) => (if a.wig.is_some() { a.hair } else { m.paint.trim }, a.look.eyes.ring),
        Art::Basic(a) => (if a.wig.is_some() { a.hair } else { m.paint.rubber }, m.paint.glow),
        _ => (m.paint.rubber, m.paint.glow),
    };
    (cast.wig(Rgb::hex(hair)), cast.iris(Rgb::hex(eyes)))
}

/// What there is to know of a thing to draw it: off its page, or made up, for a sheet of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    /// which row it is (`life::wrought::wares`), and where that comes in several shapes, which
    pub kind: &'static str,
    pub shape: u8,
    pub parts: Vec<Limb>,
    pub head: Option<Limb>,
    /// elbow, wrist, fingers, thumb of the left hand and of the right, degrees
    pub pose: [[i16; 4]; 2],
    /// the two colours of the coat; of the hair; of the eyes
    pub cloth: [u32; 2],
    pub hair: u32,
    pub iris: u32,
    /// what each of the eleven days felt like, -100 .. 100, and which of them are lit
    pub feels: [i8; 11],
    pub beads: u16,
    pub no: u32,
    pub plate: String,
    pub mended: u8,
    /// how it is set: 0 shut, 1 half, 2 open
    pub set: u8,
    /// out of the black house: steel for brass
    pub steel: bool,
    /// there is somebody in it, and they are on
    pub awake: bool,
    /// how far whoever makes it has got (`WHOLE`: all of it)
    pub step: u8,
}
impl Default for Drawn {
    fn default() -> Self {
        Drawn { kind: "lantern", shape: 0, parts: vec![], head: None, pose: [[0; 4]; 2], cloth: [0x4A5A78, 0x2E3440], hair: 0x3A2E28, iris: 0x4A7A9A, feels: [40, -20, 70, 10, 55, -45, 25, 80, -65, 30, -30], beads: 0x7FF, no: 0, plate: String::new(), mended: 0, set: 2, steel: false, awake: true, step: WHOLE }
    }
}
impl Drawn {
    /// Changes when it has to be drawn again.
    pub fn key(&self) -> u64 {
        let mut k = crate::rng::hash_str(self.no as u64, self.kind);
        let mut on = |v: u64| k = splitmix(k.rotate_left(9) ^ v);
        self.parts.iter().chain(&self.head).for_each(|l| on(l.key()));
        self.pose.iter().flatten().for_each(|v| on(*v as u64));
        on((self.cloth[0] as u64) << 32 | self.cloth[1] as u64);
        on((self.hair as u64) << 32 | self.iris as u64);
        on((self.beads as u64) << 40 | (self.mended as u64) << 32 | (self.set as u64) << 24 | (self.shape as u64) << 16 | (self.steel as u64) << 9 | (self.awake as u64) << 8 | self.step as u64);
        k
    }
}

// ------------------------------------------------------------------ limbs

/// How much of a limb goes into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Share {
    All,
    /// from the elbow on
    Lower,
    /// the hand, and so much of what is over the wrist, in lengths of the hand
    Hand(f32),
}

/// A limb in its bend, cut off where the thing begins; in a space of its own, metres.
pub struct Bit {
    pub s: Surf,
    pub atlas: Canvas,
    /// its joints there: upper arm, forearm, hand, fingers, thumb. Of each, y goes back up the limb, -z is where the thumb is; and what the palm looks at is -x of a right hand and x of a left
    pub at: [Affine3A; 5],
    /// 1 for a right hand, -1 for a left
    pub side: f32,
    /// how long the hand is, and how thick
    pub hand: f32,
    pub thick: f32,
    /// the end that was cut: y goes on out of it. And how far it is from the middle of that to the skin
    pub end: Affine3A,
    pub r: f32,
    /// what its joints are called in the mesh
    ids: [u8; 5],
    /// where something sat that had been had off it before anybody made anything of it (`husk`)
    holes: Vec<Gone>,
}
const FARM: usize = 1;
const HAND: usize = 2;
const FING: usize = 3;
const THUMB: usize = 4;

/// One arm, bent like that: the elbow about its own fold, the wrist towards the palm, the fingers and the thumb shut, in degrees.
pub fn bit(l: &Limb, bend: [i16; 4], share: Share) -> Bit {
    let side = if l.seat == Seat::ArmL { -1.0 } else { 1.0 };
    let [_, ua, fa, ha, fi, th] = B::arm(side);
    let deg = |i: usize| (bend[i] as f32).to_radians();
    let mut p = Bent::default();
    p.rot[fa.i()] = Quat::from_rotation_x(deg(0));
    p.rot[ha.i()] = Quat::from_rotation_z(-side * deg(1));
    p.rot[fi.i()] = Quat::from_rotation_z(-side * deg(2));
    p.rot[th.i()] = Quat::from_rotation_z(-side * deg(3)) * Quat::from_rotation_y(side * 30.0f32.to_radians() * bend[3] as f32 / 40.0);
    let lump = Lump::from(*l);
    let q = loose_as(&lump, &p);
    let shape = Figure::lump(&lump).shape();
    let fr = Frames::solve(&Rest::new(&shape), &p);
    let at = [ua, fa, ha, fi, th].map(|b| { let m = fr.0[b.i()]; Affine3A { translation: m.translation / PX - glam::Vec3A::from(q.mid), ..m } });
    let a = shape.arm_at(side);
    let hand = a.hand_len / PX;
    let joint = |i: usize| Vec3::from(at[i].translation);
    let (body, mut holes) = husk::of_a_limb(&q.body, &[(ua.i() as u8, joint(0), joint(FARM)), (fa.i() as u8, joint(FARM), joint(HAND))]);
    let up = |m: &Affine3A, y: f32| *m * Affine3A::from_translation(Vec3::Y * y);
    let (s, end) = match share {
        Share::All => (body, up(&at[0], 0.0)),
        Share::Lower => { let e = up(&at[FARM], 0.0); (clipped(&body, &e, 0.0), e) }
        Share::Hand(k) => { let e = up(&Affine3A { translation: at[HAND].translation, ..at[FARM] }, hand * k); (clipped(&body, &e, 0.0), e) }
    };
    let there = end.inverse();
    holes.retain(|g| there.transform_point3(g.at).y < -0.012);
    let r = round(&s, &end, -0.022, 0.004);
    let palm = at[HAND].inverse();
    let thick = s.pos.iter().map(|p| palm.transform_point3((*p).into())).filter(|p| p.y < -hand * 0.10 && p.y > -hand * 0.45 && p.z > -hand * 0.22).map(|p| p.x.abs()).fold(0.0, f32::max).clamp(0.006, 0.09);
    Bit { s, atlas: q.atlas, at, side, hand, thick, end, r, ids: [ua, fa, ha, fi, th].map(|b| b.i() as u8), holes }
}
impl Bit {
    /// Does that corner of the mesh go with that joint?
    fn goes_with(&self, v: usize, joint: usize) -> bool {
        let k = (0..4).max_by(|a, b| self.s.wgt[v][*a].total_cmp(&self.s.wgt[v][*b])).unwrap_or(0);
        self.s.bone[v][k] == self.ids[joint]
    }
    /// Where fingers end, and which way each of them points there, in the space of the limb: `n` of them side by side, the one next to the thumb first. (They are bent in themselves, and
    /// there are hands with two, and with none: then it is where a finger would be.)
    fn tips(&self, joint: usize, n: usize) -> Vec<(Vec3, Vec3)> {
        let i = self.at[joint].inverse();
        let v: Vec<Vec3> = (0..self.s.pos.len()).filter(|v| self.goes_with(*v, joint)).map(|v| i.transform_point3(self.s.pos[v].into())).collect();
        let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.z), b.max(p.z)));
        (0..n).map(|k| {
            let (a, b) = (lo + (hi - lo) * k as f32 / n as f32, lo + (hi - lo) * (k + 1) as f32 / n as f32);
            let own: Vec<Vec3> = v.iter().copied().filter(|p| p.z >= a - 1e-4 && p.z <= b + 1e-4).collect();
            let Some(far) = own.iter().copied().max_by(|p, q| p.truncate().length().total_cmp(&q.truncate().length())) else {
                return (self.at[joint].transform_point3(Vec3::NEG_Y * self.hand * 0.4), self.at[joint].transform_vector3(Vec3::NEG_Y));
            };
            let mean = |lo: f32, hi: f32| { let w: Vec<Vec3> = own.iter().copied().filter(|p| { let d = (*p - far).length(); d >= lo && d <= hi }).collect(); w.iter().sum::<Vec3>() / w.len().max(1) as f32 };
            let (tip, back) = (mean(0.0, 0.016), mean(0.016, 0.045));
            let way = if back == Vec3::ZERO { Vec3::NEG_Y } else { (tip - back).normalize_or(Vec3::NEG_Y) };
            (self.at[joint].transform_point3(tip), self.at[joint].transform_vector3(way))
        }).collect()
    }
    /// The wrist, and y goes on up the forearm, however the hand is bent.
    fn wrist(&self) -> Affine3A {
        Affine3A { translation: self.at[HAND].translation, ..self.at[FARM] }
    }
}
/// How thick it is there, between so far below nought and so far above, metres: over most of its way round, and not where something sticks out of it.
fn round(s: &Surf, at: &Affine3A, lo: f32, hi: f32) -> f32 {
    share_of(s.pos.iter().map(|p| Vec3::from(*p)), at, lo, hi, 0.62).unwrap_or(0.035)
}
/// The radius that so large a share of all those corners lie within, which are between so far below nought and so far above.
fn share_of(v: impl Iterator<Item = Vec3>, at: &Affine3A, lo: f32, hi: f32, share: f32) -> Option<f32> {
    let i = at.inverse();
    let mut v: Vec<f32> = v.map(|p| i.transform_point3(p)).filter(|p| p.y > lo && p.y < hi).map(|p| p.x.hypot(p.z)).filter(|r| *r < 0.2).collect();
    v.sort_by(f32::total_cmp);
    v.get(((v.len() as f32 * share) as usize).min(v.len().saturating_sub(1))).map(|r| r.clamp(0.012, 0.15))
}

/// What there is of a mesh below nought in a space, cut clean.
fn clipped(s: &Surf, space: &Affine3A, y: f32) -> Surf {
    let back = space.inverse();
    let h: Vec<f32> = s.pos.iter().map(|p| back.transform_point3((*p).into()).y - y).collect();
    let mut o = Surf::default();
    let put = |o: &mut Surf, a: usize, b: usize, k: f32| -> u32 {
        let mix = |x: f32, y: f32| x + (y - x) * k;
        o.pos.push([0, 1, 2].map(|i| mix(s.pos[a][i], s.pos[b][i])));
        o.nrm.push(s.nrm[a]);
        o.uv.push([0, 1].map(|i| mix(s.uv[a][i], s.uv[b][i])));
        o.col.push(s.col[a]);
        o.bone.push(s.bone[a]);
        o.wgt.push(s.wgt[a]);
        o.pos.len() as u32 - 1
    };
    let mut kept = vec![u32::MAX; s.pos.len()];
    for t in s.idx.chunks_exact(3) {
        let v = [t[0] as usize, t[1] as usize, t[2] as usize];
        if v.iter().all(|i| h[*i] > 0.0) {
            continue;
        }
        let mut ring: Vec<u32> = vec![];
        for k in 0..3 {
            let (a, b) = (v[k], v[(k + 1) % 3]);
            if h[a] <= 0.0 {
                if kept[a] == u32::MAX { kept[a] = put(&mut o, a, a, 0.0) }
                ring.push(kept[a]);
            }
            if (h[a] <= 0.0) != (h[b] <= 0.0) {
                let k = h[a] / (h[a] - h[b]);
                ring.push(put(&mut o, a, b, k));
            }
        }
        for i in 1..ring.len().saturating_sub(1) {
            o.idx.extend([ring[0], ring[i], ring[i + 1]]);
        }
    }
    o
}

// ------------------------------------------------------------------ iron

/// Six steps of a colour, for whatever is painted in it.
fn paint(c: u32, sheen: f32) -> Mat {
    let r = [0.50f32, 0.66, 0.83, 1.0, 1.16, 1.32].map(|k| tone(c, k, if k > 1.0 { 0.94 } else { 1.0 }));
    Mat { sheen, ..Mat::new(tidy(r, sheen)) }
}
fn hex(c: Rgb) -> u32 {
    (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32
}
/// The materials of a thing. Those of the house are as its machines are, dark, dull and heavy (`bloom_arms::coats::works`): iron with a breath of the shell in it, dull brass (or steel), leather, zinc. What has a
/// colour is hers: cord as the hair was, the second coat, and the light behind an eye.
fn look_of(d: &Drawn) -> Look {
    let l = d.parts.first().or(d.head.as_ref());
    let t = l.map(|l| shell::tints(l, &l.model().paint));
    let (own, second) = t.map_or((0x8A8478, 0x4A4C52), |t| (hex(t.shell), hex(t.second)));
    Look {
        metal: look::GREAT_IRON.stained(own, 0.07),
        dark: look::PITCH.fall(0.2).belly(0.2),
        trim: if d.steel { look::GREAT_PIN } else { look::GREAT_BRASS },
        wood: look::GREAT_HIDE,
        wrap: look::CORD.stained(d.hair, 0.90),
        blade: look::GREAT_PIN,
        accent: paint(second, 0.22),
        glow: paint(blend(d.iris, 0xFFF4DC, 0.45), 0.4).glow(0.85),
        bare: look::GREAT_ZINC,
        ..BARE
    }
    .sorted()
}

/// Whatever is on the bench while a thing is put together.
struct Work<'a> {
    d: &'a Drawn,
    b: Bench,
    bits: Vec<(Surf, Canvas)>,
    /// a face, where there is one: it is painted apart, and finer
    face: Option<(Surf, Canvas)>,
    /// where the root joint of the first limb is; and what a hand closes on, y towards the thumb and -z where the knuckles are
    root: Option<Affine3A>,
    grip: Affine3A,
    /// where it shines from
    lamp: Option<Vec3>,
    /// it hangs straight down from the hand, however that is turned
    hangs: bool,
    /// where it stands, for whoever leans on it
    foot: Option<Vec3>,
    own: Option<Affine3A>,
    less: f32,
    /// how large the plate is itself, without its straps
    plate: Vec3,
    /// so many times as large, all of it, as it has been put together
    size: f32,
    k: Look,
}
impl<'a> Work<'a> {
    fn new(d: &'a Drawn) -> Work<'a> {
        let k = look_of(d);
        Work { d, b: Bench::new(k, Dice::new(hash(d.no as u64, &[0x17A6]))), bits: vec![], face: None, root: None, grip: Affine3A::IDENTITY, lamp: None, hangs: false, foot: None, own: None, less: 0.0, plate: Vec3::ZERO, size: 1.0, k }
    }
    /// Has whoever makes it got that far?
    fn at(&self, step: u8) -> bool {
        self.d.step >= step
    }
    /// Iron, in texels of its own, in a space that lies like that in the thing, metres.
    fn iron(&mut self, to: Affine3A, f: impl FnOnce(&mut Bench)) {
        self.b.within(Affine3A { translation: to.translation * T, ..to }, f);
    }
    fn limb(&mut self, q: &Bit, to: Affine3A) {
        let mut s = q.s.clone();
        let m = Mat3::from(to.matrix3);
        s.pos.iter_mut().for_each(|p| *p = to.transform_point3((*p).into()).into());
        s.nrm.iter_mut().for_each(|n| *n = (m * Vec3::from(*n)).normalize_or(Vec3::Y).into());
        // ---- what can be seen on it of those who had it in their hands: the rasp, the chalk of the Assessor on the outside of the forearm, and the seam where it was closed again
        let (a, b) = (Vec3::from(q.end.translation), Vec3::from(q.at[HAND].translation));
        let seed = hash(self.d.no as u64, &[0x5C2A, self.bits.len() as i64]);
        let whole = (b - a).length() > 0.12;
        let out = q.at[FARM].transform_vector3(Vec3::X * q.side);
        // (it is written along the arm: the way it was lying when that was done)
        let up = q.at[FARM].transform_vector3(Vec3::Z);
        let low = Vec3::from(q.at[FARM].translation).lerp(b, 0.72);
        let chalk = if whole { vec![Chalk { text: format!("{:04}", self.d.no % 10_000), at: low, out, up, high: 0.030 }] } else { vec![] };
        let mut own = q.s.clone();
        let atlas = husk::marked(&mut own, &q.atlas, seed, a, b, whole.then(|| q.at[FARM].transform_vector3(Vec3::new(-0.5 * q.side, 0.0, 0.86))), &chalk);
        s.uv = own.uv;
        self.bits.push((s, atlas));
        for g in &q.holes { self.hole(to * husk::at_a_hole(g), g.wide) }
        self.root.get_or_insert(to * q.at[0]);
    }
    /// Where something sat: a ring of zinc, and nothing in it.
    fn hole(&mut self, at: Affine3A, wide: f32) {
        let (r, k) = ((wide * T * 0.32).clamp(0.24, 0.80), self.k);
        self.iron(at, |b| {
            b.post(&ring(r + 0.12), -0.10, 0.10, k.bare);
            b.post(&ring(r), 0.08, 0.13, look::PITCH.fall(0.0));
        });
    }
    /// The arms there are, the left one first; and where there is only one, that.
    fn arms(&self) -> Vec<&'a Limb> {
        let mut v: Vec<&Limb> = self.d.parts.iter().filter(|l| l.seat.arm()).collect();
        v.sort_by_key(|l| l.seat != Seat::ArmL);
        v
    }
    fn bend(&self, l: &Limb) -> [i16; 4] {
        self.d.pose[(l.seat != Seat::ArmL) as usize]
    }
}

/// Where a limb goes, so that one of its joints lies like that in the thing.
fn so_that(q: &Bit, joint: usize, to: Affine3A) -> Affine3A {
    to * q.at[joint].inverse()
}
/// A joint at a place, with its fingers going that way and the palm looking there.
fn laid(q: &Bit, at: Vec3, fingers: Vec3, palm: Vec3) -> Affine3A {
    let u = fingers.normalize();
    let p = (palm - u * palm.dot(u)).normalize();
    let (x, y) = (p * -q.side, -u);
    Affine3A::from_mat3_translation(Mat3::from_cols(x, y, x.cross(y)), at)
}

/// Eight sides round nought, so many texels to the flats.
fn ring(r: f32) -> [[f32; 2]; 8] {
    let k = r * 0.4142;
    [[-k, r], [k, r], [r, k], [r, -k], [k, -r], [-k, -r], [-r, -k], [-r, k]]
}
/// A collar where a limb ends: a band, a rim, and a lid with a pin in it. y goes out of the end; `r` metres.
fn collar(b: &mut Bench, k: &Look, r: f32, high: f32) {
    let (r, h) = (r * T, high * T);
    b.post(&ring(r + 0.22), -h, 0.0, k.trim);
    b.post(&ring(r + 0.48), -0.7, 0.35, k.trim);
    b.post(&ring(r - 0.5), 0.3, 0.8, k.metal);
    b.post(&ring((r * 0.28).max(0.45)), 0.8, 1.3, k.blade);
}
/// A strap from one place to the next, so wide (that way) and so thick, in texels.
fn strap(b: &mut Bench, pts: &[Vec3], wide: Vec3, thick: f32, m: Mat) {
    for p in pts.windows(2) {
        let (a, c) = (p[0] * T, p[1] * T);
        let n = (c - a).cross(wide).normalize_or(Vec3::Y) * thick * 0.5;
        let w = wide * 0.5;
        let q = |p: Vec3, x: f32, y: f32| -> [f32; 3] { (p + w * x + n * y).into() };
        b.hull([q(a, -1., -1.), q(a, 1., -1.), q(a, 1., 1.), q(a, -1., 1.), q(c, -1., -1.), q(c, 1., -1.), q(c, 1., 1.), q(c, -1., 1.)], m);
    }
}
/// The number, and under it what is on the plate: small, on a plate of its own, where one's thumb comes to lie. `at` is the middle of it, x along the writing, y up, and it looks to z. `wide` metres.
fn number(w: &mut Work, at: Affine3A, wide: f32) {
    let k = w.k;
    let no = if w.d.no == 0 { "0000".to_string() } else { format!("{:04}", w.d.no % 10_000) };
    let name: String = w.d.plate.to_uppercase().chars().filter(|c| c.is_ascii_alphanumeric() || *c == ' ').take(12).collect();
    // (in the black house the number is large, and what somebody was called is small under it, and red)
    let much = if w.d.steel { 2 } else { 1 };
    let (long, high) = (shell::long(&no) * much, 5 * much);
    let across = long.max(shell::long(&name)) + 4;
    let down = if name.is_empty() { high + 4 } else { high + 10 };
    let called = |x: i32, y: i32| !name.is_empty() && shell::written(&name, x - (across - shell::long(&name)) / 2, y - high - 3);
    let mut rows: Vec<String> = vec![];
    for y in 0..down {
        rows.push((0..across).map(|x| {
            let rim = x == 0 || y == 0 || x == across - 1 || y == down - 1;
            let first = shell::written(&no, (x - (across - long) / 2).div_euclid(much), (y - 2).div_euclid(much));
            if rim { '2' } else if first || much == 1 && called(x, y) { '0' } else { '4' }
        }).collect());
    }
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    let red: Vec<String> = (0..down).map(|y| (0..across).map(|x| if called(x, y) { '3' } else { '_' }).collect()).collect();
    let red: Vec<&str> = red.iter().map(|r| r.as_str()).collect();
    let q = wide * T / across as f32;
    w.iron(at, |b| {
        b.cube([0.0, 0.0, -0.3], [wide * T + 0.4, down as f32 * q + 0.4, 0.5], k.metal);
        b.plate_at([-wide * T * 0.5, down as f32 * q * 0.5, 0.0], [q, 0.0, 0.0], [0.0, -q, 0.0], &rows, k.bare);
        if much > 1 && !name.is_empty() { b.plate_at([-wide * T * 0.5, down as f32 * q * 0.5, 0.03], [q, 0.0, 0.0], [0.0, -q, 0.0], &red, paint(0x9C2A24, 0.1)); }
    });
}
/// What a day felt like, as a colour.
fn felt(v: i8) -> u32 {
    match v { ..=-60 => 0xC8322A, -59..=-25 => 0x4A78D8, -24..=14 => 0xC8D4DC, 15..=49 => 0xF0A040, _ => 0xFFD45A }
}
/// Beads on a wire, from the first to the last: a small cube each, lit as that day was, or dark. `at` says where the n-th lies.
fn beads(w: &mut Work, which: std::ops::Range<usize>, size: f32, at: impl Fn(usize) -> Vec3) {
    let k = w.k;
    let v: Vec<(Vec3, bool, u32)> = which.clone().map(|i| (at(i - which.start) * T, w.d.beads >> i & 1 == 1 && w.d.awake, felt(w.d.feels[i]))).collect();
    let s = (size * T).max(0.28);
    for p in v.windows(2) {
        if (p[0].0 - p[1].0).length() < 14.0 { w.b.rod(p[0].0.into(), p[1].0.into(), s * 0.4, false, k.blade); }
    }
    for (p, lit, c) in v {
        w.b.cube(p.into(), [s, s, s], if lit { paint(c, 0.4).glow(0.9) } else { look::GREEN_GLASS.toned(0.5, 0.2) });
    }
}
/// Did they have lamps behind glass for eyes, and not eyes?
fn lenses(d: &Drawn) -> bool {
    d.head.is_some_and(|h| !matches!(h.class, super::Class::Fembot | super::Class::Nandroid))
}
/// The front of an eye as a picture `n` squares across: the iris with the flecks it always had, or a lens with its ring; `mid` where the middle of it looks to, `r` how large it is, `wide` how
/// far it is open, 0 to 1, `lit` how much light comes out of it.
fn iris(t: &mut Tile, d: &Drawn, mid: Vec2, r: f32, wide: f32, lit: f32) {
    let seed = d.no as u64 ^ (d.iris as u64) << 20;
    let lens = lenses(d);
    let glow = |k: f32| if lit * k > 0.02 { 254 - ((lit * k).min(1.0) * 126.0) as u8 } else { 255 };
    let rgb = |c: u32, a: u8| [(c >> 16) as u8, (c >> 8) as u8, c as u8, a];
    // (whatever is nearly white already is a lamp, or very pale: it has to stand out from what is round it)
    let own = { let l = (d.iris >> 16 & 255) + (d.iris >> 8 & 255) + (d.iris & 255); if l > 600 { tone(d.iris, 0.74, 1.3) } else { d.iris } };
    let pupil = 0.22 + 0.34 * wide;
    for v in 0..t.h {
        for u in 0..t.w {
            let p = (Vec2::new(u as f32 + 0.5, v as f32 + 0.5) - mid) / r;
            let q = p.length();
            if q > 1.0 { continue }
            let a = (p.y.atan2(p.x) * 14.0 / std::f32::consts::TAU).floor() as i64;
            let f = hash01(seed, &[a, (q * 4.0) as i64]);
            let c = if lens {
                match q { q if q < pupil * 0.7 => rgb(blend(own, 0xFFFFFF, 0.55), glow(1.0)), q if q < 0.62 => rgb(0x0C0D12, 255), q if q < 0.84 => rgb(tone(own, 0.9 + 0.2 * f, 1.1), glow(0.9)), _ => rgb(0x1A1C22, 255) }
            } else if q < pupil { rgb(0x0A090C, 255) } else {
                // (darker at the rim, lighter below, where the light falls in)
                let k = if q > 0.82 { 0.50 } else { 0.82 + 0.40 * f + 0.22 * p.y };
                let c = tone(own, k, 1.08);
                rgb(if f > 0.80 { blend(c, 0xF0D890, 0.38) } else { c }, glow(0.6))
            };
            // (and a window in it, high up)
            let w = p - Vec2::new(-0.36, -0.40);
            t.put(u, v, if w.x.abs() < 0.17 && w.y.abs() < 0.17 { [240, 244, 250, 255] } else { c });
        }
    }
}
/// An eye, looking to -z: the ball of it, and in front the iris. `r` metres.
fn eye(b: &mut Bench, d: &Drawn, r: f32, wide: f32, lit: f32) {
    let r = r * T;
    let white = if lenses(d) { paint(0x2A2C33, 0.6) } else { paint(0xE8E2D6, 0.6) };
    b.post(&ring(r * 0.80), -r * 0.80, r * 0.80, white);
    b.oct([0.0, 0.0], r * 0.92, r * 0.62, -r * 0.62, white);
    b.oct([0.0, 0.0], r * 0.66, -r * 0.6, -r * 0.88, white);
    let n = ((r * 9.0) as i32).max(13) | 1;
    let mut t = Tile::blank(n, n, white);
    iris(&mut t, d, Vec2::splat(n as f32 * 0.5), n as f32 * 0.5, wide, lit);
    let q = r * 1.36 / n as f32;
    // (what one sees of it from the front: its left is on the right)
    b.sheet_at([r * 0.68, r * 0.68, -r * 0.90], [-q, 0.0, 0.0], [0.0, -q, 0.0], t);
}

/// One mesh out of many, with one painting: of each picture only what is used of it, packed close.
fn gathered(v: Vec<(Surf, Canvas)>) -> (Surf, Canvas) {
    const C: i32 = 4;
    struct Isle { of: usize, x: i32, y: i32, w: i32, h: i32, to: (i32, i32) }
    let mut isles: Vec<Isle> = vec![];
    let mut home: Vec<Vec<usize>> = vec![];
    for (n, (s, c)) in v.iter().enumerate() {
        let (gw, gh) = ((c.w + C - 1) / C, (c.h + C - 1) / C);
        let mut up: Vec<u32> = (0..(gw * gh) as u32).collect();
        fn top(up: &mut [u32], mut i: u32) -> u32 { while up[i as usize] != i { up[i as usize] = up[up[i as usize] as usize]; i = up[i as usize]; } i }
        let mut used = vec![false; (gw * gh) as usize];
        let size = Vec2::new(c.w as f32, c.h as f32);
        let cell = |t: &[u32]| {
            let p = [0, 1, 2].map(|i| Vec2::from(s.uv[t[i] as usize]) * size);
            let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
            let at = |v: f32, n: i32, e: f32| (((v + e).floor() as i32) / C).clamp(0, n - 1);
            (at(lo.x, gw, 0.02), at(lo.y, gh, 0.02), at(hi.x, gw, -0.02), at(hi.y, gh, -0.02))
        };
        for t in s.idx.chunks_exact(3) {
            let (x0, y0, x1, y1) = cell(t);
            let first = top(&mut up, (y0 * gw + x0) as u32);
            for y in y0..=y1.max(y0) {
                for x in x0..=x1.max(x0) {
                    let i = (y * gw + x) as u32;
                    used[i as usize] = true;
                    let o = top(&mut up, i);
                    up[o as usize] = first;
                }
            }
        }
        // which isle a cell belongs to, and how large that is
        let mut of: rustc_hash::FxHashMap<u32, usize> = Default::default();
        for i in 0..up.len() as u32 {
            if !used[i as usize] { continue }
            let r = top(&mut up, i);
            let (x, y) = (i as i32 % gw * C, i as i32 / gw * C);
            let k = *of.entry(r).or_insert_with(|| { isles.push(Isle { of: n, x, y, w: C, h: C, to: (0, 0) }); isles.len() - 1 });
            let e = &mut isles[k];
            let (x1, y1) = ((e.x + e.w).max(x + C), (e.y + e.h).max(y + C));
            (e.x, e.y) = (e.x.min(x), e.y.min(y));
            (e.w, e.h) = (x1 - e.x, y1 - e.y);
        }
        home.push(s.idx.chunks_exact(3).map(|t| { let (x0, y0, ..) = cell(t); of[&top(&mut up, (y0 * gw + x0) as u32)] }).collect());
    }
    // the tall ones first, in rows, with a rim round each
    let area: i32 = isles.iter().map(|e| (e.w + 2) * (e.h + 2)).sum();
    let wide = isles.iter().map(|e| e.w + 2).max().unwrap_or(1);
    let mut w = 128;
    while w * w < area * 6 / 5 || w < wide { w *= 2 }
    let mut order: Vec<usize> = (0..isles.len()).collect();
    order.sort_by_key(|i| (-isles[*i].h, -isles[*i].w));
    let (mut x, mut y, mut row) = (0, 0, 0);
    for i in order {
        let e = &mut isles[i];
        if x + e.w + 2 > w { (x, y, row) = (0, y + row, 0) }
        e.to = (x + 1, y + 1);
        x += e.w + 2;
        row = row.max(e.h + 2);
    }
    let mut h = 32;
    while h < y + row { h += 32 }
    let mut c = Canvas::new(w, h);
    for e in &isles {
        let from = &v[e.of].1;
        for v in -1..=e.h {
            for u in -1..=e.w {
                c.put(e.to.0 + u, e.to.1 + v, from.get((e.x + u.clamp(0, e.w - 1)).clamp(0, from.w - 1), (e.y + v.clamp(0, e.h - 1)).clamp(0, from.h - 1)));
            }
        }
    }
    let mut o = Surf::default();
    let size = Vec2::new(w as f32, h as f32);
    for (n, (s, from)) in v.iter().enumerate() {
        let base = o.pos.len() as u32;
        let own = Vec2::new(from.w as f32, from.h as f32);
        o.pos.extend(&s.pos);
        o.nrm.extend(&s.nrm);
        o.col.extend(&s.col);
        o.uv.extend(&s.uv);
        o.bone.extend(vec![[0u8; 4]; s.pos.len()]);
        o.wgt.extend(vec![[1.0f32, 0.0, 0.0, 0.0]; s.pos.len()]);
        for (t, k) in s.idx.chunks_exact(3).zip(&home[n]) {
            let e = &isles[*k];
            for i in t {
                let q = Vec2::from(s.uv[*i as usize]) * own;
                o.uv[(base + i) as usize] = ((q - Vec2::new(e.x as f32, e.y as f32) + Vec2::new(e.to.0 as f32, e.to.1 as f32)) / size).into();
                o.idx.push(base + i);
            }
        }
    }
    (o, c)
}
/// What has been made on the bench, as a mesh in metres with a painting that says in our own way what shines.
fn off_the_bench(b: Bench) -> (Surf, Canvas) {
    let m = Model::of(b);
    let mut s = Surf::default();
    for p in &m.parts {
        let base = s.pos.len() as u32;
        s.pos.extend(p.pos.iter().map(|q| <[f32; 3]>::from(*q / T)));
        s.nrm.extend(p.nrm.iter().map(|q| <[f32; 3]>::from(*q)));
        s.uv.extend(p.uv.iter().map(|q| <[f32; 2]>::from(*q)));
        s.col.extend(vec![[255u8; 4]; p.pos.len()]);
        s.bone.extend(vec![[0u8; 4]; p.pos.len()]);
        s.wgt.extend(vec![[1.0f32, 0.0, 0.0, 0.0]; p.pos.len()]);
        // (they go round the other way there)
        s.idx.extend(p.idx.chunks_exact(3).flat_map(|t| [t[0] + base, t[2] + base, t[1] + base]));
    }
    let mut c = Canvas::new(m.w, m.h);
    for (i, p) in m.px.iter().enumerate() {
        let a = match p[3] { 0..=127 => 0, 128..=190 => crate::body::paint::GLOW, 191..=235 => 216, _ => 255 };
        c.px[i] = [p[0], p[1], p[2], a];
    }
    (s, c)
}

/// A thing as it is drawn: the mesh, with its middle at nought; and where in that space a hand takes hold of it and where the light comes from.
#[derive(Clone)]
pub struct Shaped {
    pub loose: Loose,
    pub hold: Hold,
}
/// How one takes hold of a thing, in its own space, metres.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hold {
    /// what a fist closes on: y towards the thumb, -z where the knuckles are
    pub grip: Affine3A,
    /// where the light comes from, if there is any in it
    pub lamp: Option<Vec3>,
    /// it hangs straight down from the hand, however that is turned
    pub hangs: bool,
    /// of a plate, how large that is without its straps
    pub plate: Vec3,
    /// the end of it that goes on the ground, for whoever leans on it
    pub foot: Option<Vec3>,
    /// what rests on one's own fist when one has it before one's own eyes, and which way it looks then: for what would hang below the edge of what one sees
    pub own: Option<Affine3A>,
    /// or it is in one's fist as in anybody's, and only so much smaller: what is as long as an arm would fill all that one sees. Nought: as large as it is
    pub less: f32,
}
/// The same for one's own hand before one's own eyes.
pub fn in_ones_own(fist: &Affine3A, hold: &Hold) -> Affine3A {
    match hold.own {
        Some(m) => Affine3A::from_translation(Vec3::from(fist.translation) / PX + Vec3::Y * 0.030) * m.inverse(),
        None if hold.less > 0.0 => {
            let g = Affine3A::from_translation(hold.grip.translation.into());
            in_fist(fist, hold) * g * Affine3A::from_scale(Vec3::splat(hold.less)) * g.inverse()
        }
        None => in_fist(fist, hold),
    }
}
/// From the space of a thing to that of whoever has it in their hand: metres, their feet at nought, and they look along -z. `fist` is how the animator has that hand (`Animator::grip`, texels).
pub fn in_fist(fist: &Affine3A, hold: &Hold) -> Affine3A {
    let at = Vec3::from(fist.translation) / PX;
    let from = Vec3::from(hold.grip.translation);
    if hold.hangs {
        // (upright, whichever way the hand is turned: a lamp is not carried sideways, and nor is a roof)
        return Affine3A::from_translation(at - from);
    }
    if let Some(foot) = hold.foot {
        // a cane goes from the hand to the ground: a little outside of the feet and a little ahead of them, and it swings less than the hand does. It is as long as whoever has it is tall, or nearly
        let (a, b) = (foot - from, Vec3::new(at.x + 0.05f32.copysign(at.x), 0.0, at.z * 0.35 - 0.14) - at);
        let k = (b.length() / a.length().max(0.01)).clamp(0.86, 1.22);
        let (a, b) = (a.normalize_or(Vec3::NEG_Y), b.normalize_or(Vec3::NEG_Y));
        let frame = |u: Vec3| { let f = (Vec3::NEG_Z - u * u.dot(Vec3::NEG_Z)).normalize_or(Vec3::X); Mat3::from_cols(u, f, u.cross(f)) };
        let long = Mat3::IDENTITY + Mat3::from_cols(a * a.x, a * a.y, a * a.z) * (k - 1.0);
        return Affine3A::from_mat3_translation(frame(b) * frame(a).transpose() * long, at) * Affine3A::from_translation(-from);
    }
    let up = Affine3A::from_quat(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)) * Affine3A::from_scale(Vec3::splat(PX));
    Affine3A::from_scale(Vec3::splat(1.0 / PX)) * *fist * up * hold.grip.inverse()
}
/// Where one has it before one's own eyes: aside, up and ahead of the eye, in 53rds of how tall one is. (An arm is as long as it is: whoever has their fist higher has it nearer.)
pub fn before_the_eye(d: &Drawn) -> Vec3 {
    match d.kind {
        "lantern" => Vec3::new(9.6, -6.2, -17.5),
        "stick" => Vec3::new(9.2, -5.6, -18.0),
        "brolly" => Vec3::new(9.4, -6.6, -17.0),
        "lodestar" => Vec3::new(8.2, -5.6, -17.5),
        "valuer" => Vec3::new(5.4, -1.6, -15.5),
        _ => Vec3::new(9.2, -5.8, -18.5),
    }
}

/// Put together, as far as it has got.
pub fn shaped(d: &Drawn) -> Shaped {
    let mut w = Work::new(d);
    match d.kind {
        "stick" => stick(&mut w),
        "helve" => helve(&mut w),
        "latchkey" => latchkey(&mut w),
        "stitch" => stitch(&mut w),
        "brolly" => brolly(&mut w),
        "lodestar" => lodestar(&mut w),
        "valuer" => valuer(&mut w),
        "backbone" => backbone(&mut w),
        "sidearm" => sidearm(&mut w),
        "longeye" => longeye(&mut w),
        "hindsight" => hindsight(&mut w),
        "shellback" => shellback(&mut w),
        "roadster" => roadster::roadster(&mut w),
        _ => lantern(&mut w),
    }
    let Work { b, mut bits, face, root, grip, lamp, hangs, foot, own, less, plate, size, .. } = w;
    if !b.faces.is_empty() { bits.push(off_the_bench(b)) }
    let (mut body, atlas) = gathered(bits);
    // (the arm of somebody who was built to lift walls is two metres long. What was made of it is made to be had in a hand, and so all of it is so much smaller; and a plate is fitted to whoever wears it, `worn_at`)
    let (size, plate) = { let (a, b) = boxed(&body); let k = size * (1.6 / ((b - a).max_element() * size).max(1.6)); (k, plate * k) };
    let large = |m: Affine3A| Affine3A { translation: m.translation * size, ..m };
    let (root, grip, lamp) = (root.map(large), large(grip), lamp.map(|p| p * size));
    if size != 1.0 { body.pos.iter_mut().flatten().for_each(|v| *v *= size) }
    let (mut lo, mut hi) = body.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
    if body.pos.is_empty() { (lo, hi) = (Vec3::splat(-0.05), Vec3::splat(0.05)) }
    let mid = (lo + hi) * 0.5;
    body.pos.iter_mut().for_each(|p| *p = (Vec3::from(*p) - mid).into());
    let (mut face, mien) = face.unwrap_or_else(|| (Surf::default(), Canvas::filled(1, 1, Rgb::BLACK)));
    face.pos.iter_mut().for_each(|p| *p = (Vec3::from(*p) * size - mid).into());
    let off = |m: Affine3A| Affine3A { translation: m.translation - glam::Vec3A::from(mid), ..m };
    Shaped { loose: Loose { body, face, atlas, mien, lo: lo - mid, hi: hi - mid, mid, root: off(root.unwrap_or(Affine3A::IDENTITY)) }, hold: Hold { grip: off(grip), lamp: lamp.map(|p| p - mid), hangs, plate, foot: foot.map(|p| p * size - mid), own: own.map(large).map(off), less } }
}
/// The same for whoever paints it for a square in a bag, who looks at everything from in front: turned so that one sees what it is.
pub fn for_a_picture(kind: &str, mut l: Loose) -> Loose {
    let m = match kind {
        // (what lies in a palm is looked at from above)
        "lodestar" => Mat3::from_rotation_x(-0.95),
        "valuer" => Mat3::from_rotation_y(0.35) * Mat3::from_rotation_x(-0.62),
        // its eyes are at the back
        "hindsight" => Mat3::from_rotation_y(2.45) * Mat3::from_rotation_x(0.10),
        "stitch" | "latchkey" => Mat3::from_rotation_y(-0.75),
        _ => return l,
    };
    l.body.pos.iter_mut().for_each(|p| *p = (m * Vec3::from(*p)).into());
    l.body.nrm.iter_mut().for_each(|p| *p = (m * Vec3::from(*p)).into());
    (l.lo, l.hi) = l.body.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
    l
}
pub fn shape(d: &Drawn) -> Loose {
    shaped(d).loose
}

// ------------------------------------------------------------------ what each of them is

/// Two hands heel to heel, as one shelters a match, and between them in a glass two eyes; the light comes from behind them. Its two little fingers are in front, and there it opens and shuts.
fn lantern(w: &mut Work) {
    let arms = w.arms();
    let set = w.d.set.min(2) as usize;
    let q: Vec<Bit> = arms.iter().take(2).map(|l| bit(l, { let mut p = w.bend(l); p[2] = [82, 58, 35][set]; p }, Share::Hand(0.27))).collect();
    let l = w.k;
    let hand = q.iter().map(|q| q.hand).fold(0.0, f32::max).max(0.09);
    let k = hand / 0.134;
    let thick = q.iter().map(|q| q.thick).fold(0.0, f32::max).max(0.008);
    let stub = q.iter().map(|q| q.r).fold(0.0, f32::max).max(0.012);
    // ---- it hangs from nought: a hand has to go in between, over the ends of the fingers
    let wrist = -(0.118 * k + 0.058);
    let glass = 0.031 * k;
    let out = glass + thick + 0.0015;
    let (round, low, rim) = (out - 0.009 * k + stub * 1.02 + 0.002, wrist - 0.050 * k, wrist - 0.024 * k);
    let turn = [50.0f32, 25.0, 3.0][set].to_radians();
    let mut wrists = vec![];
    for (i, q) in q.iter().enumerate() {
        let s = if i == 0 && arms.len() > 1 { -1.0f32 } else { 1.0 };
        let o = Vec3::new(s * turn.cos(), 0.0, -turn.sin());
        let to = so_that(q, HAND, laid(q, o * out + Vec3::Y * wrist, Vec3::Y, -o));
        // (china lets the light through, and is rosy at the edges)
        let china = arms[i].class == super::Class::Nandroid && w.d.awake && set > 0;
        w.limb(q, to);
        if china { rosy(&mut w.bits.last_mut().expect("just laid there").0, Vec3::Y * (wrist + 0.05 * k), 0.15 * k) }
        wrists.push((o * out + Vec3::Y * wrist, o, girth(q, HAND, -0.004, 0.02)));
    }
    let mid = wrist + 0.040 * k;
    // ---- the glass, and what is in it
    if w.at(1) {
        let (r, lo, hi) = (glass * T, (wrist - 0.010 * k) * T, (wrist + 0.076 * k) * T);
        w.b.post(&ring(r + 0.35), hi, hi + 0.7, l.metal);
        w.b.post(&ring(r * 0.55), hi + 0.7, hi + 1.3, l.metal);
        // (glass is what one sees through; now and then there is a streak of light on it)
        let mut n = 0;
        let mut streak = |t: &mut Tile, _: &mut Dice| {
            n += 1;
            for v in 0..t.h { for u in 0..t.w { if n % 3 != 0 || (u + v * 2 + n).rem_euclid(9) != 4 { t.put(u, v, HOLE) } } }
        };
        w.b.post(&ring(r), lo, hi, look::CLEAR_GLASS).draw(F::Flanks, &mut streak).draw(F::Ends, &mut streak);
        for i in 0..4 {
            let a = i as f32 * std::f32::consts::FRAC_PI_2 + 0.785;
            w.b.cube([a.cos() * r * 1.03, (lo + hi) * 0.5, a.sin() * r * 1.03], [0.36, hi - lo, 0.36], l.blade);
        }
        let lit = if !w.d.awake { 0.0 } else { [0.10, 0.6, 1.0][set] };
        let d = w.d.clone();
        for s in [-1.0f32, 1.0] {
            w.iron(Affine3A::from_translation(Vec3::new(s * glass * 0.47, mid, -glass * 0.34)), |b| eye(b, &d, glass * 0.43, if lit > 0.5 { 0.1 } else { 0.8 }, lit * 0.5));
        }
        // the light itself, behind them, and what it stands in
        let glow = if lit > 0.0 { paint(blend(w.d.iris, 0xFFF0D0, 0.62), 0.4).glow(0.4 + 0.6 * lit) } else { look::PITCH };
        let z = glass * 0.34 * T;
        w.b.moved([0.0, 0.0, z], |b| {
            b.post(&ring(r * 0.40), (mid - glass * 0.70) * T, (mid + glass * 0.85) * T, glow);
            b.post(&ring(r * 0.24), (mid + glass * 0.85) * T, (mid + glass * 1.15) * T, glow);
            b.post(&ring(r * 0.46), lo, (mid - glass * 0.70) * T, l.dark);
        });
        w.lamp = Some(Vec3::new(0.0, mid, glass * 0.2));
    }
    // ---- a shoe of brass, that both wrists stand in; and a strap over the backs of them
    if w.at(2) {
        let r = round * T;
        w.b.post(&ring(r), low * T, rim * T, l.metal);
        w.b.post(&ring(r + 0.18), rim * T - 0.42, rim * T - 0.02, l.trim);
        w.b.post(&ring(r - 0.55), rim * T, rim * T + 0.25, look::PITCH);
        // (what the glass stands on)
        w.b.post(&ring(glass * T * 0.9), rim * T, (wrist - 0.010 * k) * T, l.metal);
        w.b.post(&ring(r + 0.55), low * T - 0.8, low * T, l.metal);
        w.b.post(&ring(r * 0.98), low * T - 1.3, low * T - 0.8, look::RUBBER);
        let x = out + thick + 0.010 * k + 0.006;
        let (a, m) = (Vec3::new(round + 0.004, low + 0.010 * k, 0.0), Vec3::new(x.max(round), wrist + 0.012 * k, 0.0));
        for s in [-1.0f32, 1.0] {
            let v = [a, m, Vec3::new(x * 1.02, wrist + 0.070 * k, 0.0), Vec3::new(x * 0.84, wrist + 0.118 * k, 0.0), Vec3::new(0.036, -0.004, 0.0)].map(|p| Vec3::new(p.x * s, p.y, p.z));
            strap(&mut w.b, &v, Vec3::Z * 1.35 * k.max(0.9), 0.42, l.wood);
            w.b.cube((v[0] * T).into(), [0.8, 1.2, 1.7 * k.max(0.9)], l.bare);
            w.b.cube((v[2] * T).into(), [0.62, 0.6, 1.6 * k.max(0.9)], l.bare);
        }
        w.b.cube([0.0, -0.1, 0.0], [0.080 * T, 1.0, 1.5 * k.max(0.9)], l.wrap).draw(F::All, |t, _| for u in (1..t.w).step_by(2) { for v in 0..t.h { t.lift(u, v, -1) } });
    }
    // ---- eleven days, round the wrists
    if w.at(4) {
        for (i, (at, o, r)) in wrists.iter().enumerate() {
            let which = if i == 0 { 0..6 } else { 6..11 };
            let n = which.len();
            let (at, o, r) = (*at + Vec3::Y * 0.006 * k, *o, *r + 0.004);
            beads(w, which, 0.0085 * k.min(1.3), |j| { let a = (j as f32 - (n - 1) as f32 * 0.5) * 0.52; at + (o * a.cos() + Vec3::Y.cross(o) * a.sin()) * r });
        }
    }
    if w.at(5) {
        number(w, Affine3A::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(0.0, (low + rim) * 0.5, -round - 0.004)), (round * 0.80).min(0.052 * k));
    }
    w.hangs = true;
    // (one's own is held up, on the fist, and looks half ahead and half at whoever has it)
    w.own = Some(Affine3A::from_translation(Vec3::Y * (low - 0.030)) * Affine3A::from_rotation_y(-1.9) * Affine3A::from_scale(Vec3::splat((round / 0.058).max(1.0))));
}
/// Light goes through it: a hand of china round a lamp is a little rosy where it is thin and near.
fn rosy(s: &mut Surf, lamp: Vec3, far: f32) {
    for i in 0..s.pos.len() {
        let to = lamp - Vec3::from(s.pos[i]);
        let k = (1.0 - to.length() / far).clamp(0.0, 1.0) * (0.55 + 0.45 * to.normalize_or(Vec3::Y).dot(Vec3::from(s.nrm[i])).max(0.0));
        let c = &mut s.col[i];
        (c[1], c[2]) = ((c[1] as f32 * (1.0 - 0.07 * k)) as u8, (c[2] as f32 * (1.0 - 0.12 * k)) as u8);
    }
}

/// How thick a limb is about one of its joints, metres: between so far under it and so far over it.
fn girth(q: &Bit, joint: usize, lo: f32, hi: f32) -> f32 {
    girth_of(q, joint, lo, hi, 0.62)
}
/// The same, and for so large a share of its way round: what goes outside of nearly all of it, leather or cord, wants .85. (Of a hand that is bent nothing counts at the wrist but the arm.)
fn girth_of(q: &Bit, joint: usize, lo: f32, hi: f32, share: f32) -> f32 {
    let at = if joint == HAND { q.wrist() } else { q.at[joint] };
    let own: &[usize] = match joint { HAND => &[FARM], FARM => &[0, FARM], _ => &[0] };
    let v = (0..q.s.pos.len()).filter(|v| own.iter().any(|j| q.goes_with(*v, *j))).map(|v| Vec3::from(q.s.pos[v]));
    share_of(v, &at, lo, hi, share).unwrap_or_else(|| round(&q.s, &at, lo, hi))
}
/// The middle of what a hand closes on, in the space of the limb.
fn palm_of(q: &Bit) -> Vec3 {
    q.at[HAND].transform_point3(Vec3::new(-q.side * (q.thick + 0.010), -q.hand * 0.40, 0.0))
}
/// An arm on end, its hand at the top, straight as a rod between where it ends and the palm, the palm side of it to `palm`: all of it, if it is no longer than `most` metres so; and if it is, from the
/// elbow on. Back come the limb, where it goes, and how long it is.
fn upended(l: &Limb, mut bend: [i16; 4], most: f32, palm: Vec3) -> (Bit, Affine3A, f32) {
    bend[0] = 0;
    let far = |q: &Bit| (palm_of(q) - Vec3::from(q.end.translation)).length();
    let all = bit(l, bend, Share::All);
    let q = if far(&all) > most { bit(l, bend, Share::Lower) } else { all };
    let (a, b) = (Vec3::from(q.end.translation), palm_of(&q));
    let long = (b - a).length();
    // the line from its end to the palm is upright, and the inside of the forearm looks where it is to look
    let u = (b - a) / long;
    let side = { let v = q.at[FARM].transform_vector3(Vec3::X * -q.side); (v - u * v.dot(u)).normalize_or(u.any_orthonormal_vector()) };
    let own = Mat3::from_cols(side, u, side.cross(u));
    let p = { let v = palm - Vec3::Y * palm.y; v.normalize_or(Vec3::NEG_Z) };
    let want = Mat3::from_cols(p, Vec3::Y, p.cross(Vec3::Y));
    let m = want * own.transpose();
    let to = Affine3A::from_mat3_translation(m, -(m * b));
    (q, to, long)
}
/// A pin through the knuckles: they are to stay as they are.
fn pinned(w: &mut Work, q: &Bit, to: Affine3A) {
    let k = w.k;
    let i = q.at[FING].inverse();
    let (lo, hi) = (0..q.s.pos.len()).filter(|v| q.goes_with(*v, FING)).map(|v| i.transform_point3(q.s.pos[v].into()).z).fold((f32::MAX, f32::MIN), |(a, b), z| (a.min(z), b.max(z)));
    if hi <= lo { return }
    let g = (q.hand / 0.134).clamp(0.8, 1.8);
    w.iron(to * q.at[FING], |b| {
        let (lo, hi) = (lo * T - 0.35, hi * T + 0.35);
        b.rod([0.0, -0.1, lo], [0.0, -0.1, hi], 0.62 * g, true, k.metal);
        for z in [lo, hi] { b.cube([0.0, -0.1, z], [0.85 * g, 0.85 * g, 0.4], k.bare); }
    });
}
/// Leather wound round a limb, from so far over its joint to so far under it.
fn grip_on(b: &mut Bench, k: &Look, r: f32, lo: f32, hi: f32) {
    b.post(&ring(r * T + 0.30), lo * T, hi * T, k.wood).draw(F::Round, |t, _| for u in 0..t.w { if u % 3 == 0 { for v in 0..t.h { t.lift(u, v, -1) } } });
    // (and at either end some turns of cord hold it)
    let n = (hi - lo) * 0.16;
    for (a, c) in [(lo, lo + n), (hi - n, hi)] { wound(b, k, r + 0.006, a, c); }
}
/// Cord wound round a limb, in the colour of the hair: of two that are alike it is what tells the one from the other.
fn wound(b: &mut Bench, k: &Look, r: f32, lo: f32, hi: f32) {
    b.post(&ring(r * T + 0.22), lo * T, hi * T, k.wrap).draw(F::Flanks, turns).draw(F::Ends, turns);
}
/// The same round somebody's arm, from so far above the wrist to so far: it follows the arm, turn by turn, and is nowhere further from it than cord is thick. How far out it lies in the middle.
fn wound_on(w: &mut Work, q: &Bit, to: Affine3A, lo: f32, hi: f32) -> f32 {
    let k = w.k;
    let n = (((hi - lo) / 0.011).round() as i32).max(2);
    let step = (hi - lo) / n as f32;
    // (a cuff that stands off like a saucer is not what anybody winds a cord round: under that is an arm)
    let r: Vec<f32> = (0..n).map(|i| { let g = |share: f32| girth_of(q, HAND, lo + step * (i as f32 - 0.3), lo + step * (i as f32 + 1.3), share); g(0.82).min(g(0.28) * 1.45) }).collect();
    // (where one of them stands out by itself, there is something in the way, and the cord goes under it)
    let mut mid = r.clone();
    mid.sort_by(f32::total_cmp);
    let mid = mid[mid.len() / 2];
    w.iron(to * q.wrist(), |b| for (i, r) in r.iter().enumerate() { wound(b, &k, r.min(mid * 1.14), lo + step * i as f32, lo + step * (i + 1) as f32) });
    mid
}
/// And round the root of a hand, which is thin in everybody, whatever their arm is like: from so far under the wrist to so far. It is as flat as that hand is. Half of how thick it is there, and half of
/// how wide, with the cord on it.
fn wound_at_the_hand(w: &mut Work, q: &Bit, to: Affine3A, lo: f32, hi: f32) -> (f32, f32) {
    let back = q.at[HAND].inverse();
    let own: Vec<Vec3> = (0..q.s.pos.len()).filter(|v| q.goes_with(*v, HAND)).map(|v| back.transform_point3(q.s.pos[v].into())).filter(|p| p.y < 0.01 && p.y > -hi - 0.02).collect();
    let far = |f: fn(&Vec3) -> f32| { let mut v: Vec<f32> = own.iter().map(f).collect(); v.sort_by(f32::total_cmp); v.get(v.len() * 7 / 10).copied().unwrap_or(q.thick) };
    let (x, z) = (far(|p| p.x.abs()).clamp(0.012, 0.045), far(|p| p.z.abs()).clamp(0.014, 0.055));
    let k = w.k;
    let n = (((hi - lo) / 0.009).round() as i32).max(2);
    let ring: Vec<[f32; 2]> = ring(1.0).iter().map(|p| [p[0] * (x * T * 1.06 + 0.2), p[1] * (z * T * 1.06 + 0.2)]).collect();
    w.iron(to * q.at[HAND], |b| for i in 0..n {
        let y = |i: i32| -hi + (hi - lo) * i as f32 / n as f32;
        b.post(&ring, y(i) * T, y(i + 1) * T, k.wrap).draw(F::Flanks, turns).draw(F::Ends, turns);
    });
    (x * 1.06 + 0.2 / T, z * 1.06 + 0.2 / T)
}
/// (what stands on end is painted lying down, and one turn after the other goes across it)
fn turns(t: &mut Tile, _: &mut Dice) {
    for u in (0..t.w).step_by(2) { for v in 0..t.h { t.lift(u, v, -1) } }
}
/// A band round it, thin.
fn band(b: &mut Bench, m: Mat, r: f32, y: f32, high: f32) {
    b.post(&ring(r * T + 0.35), (y - high * 0.5) * T, (y + high * 0.5) * T, m);
}
/// A staple for every time it was mended.
fn staples(w: &mut Work, to: Affine3A, r: f32) {
    let k = w.k;
    let hers: u8 = w.d.parts.iter().map(|l| l.mended).fold(0, |a, m| a.saturating_add(m));
    for i in 0..w.d.mended.saturating_add(hers).min(7) {
        let a = 0.9 + i as f32 * 1.1;
        w.iron(to * Affine3A::from_rotation_y(a) * Affine3A::from_translation(Vec3::new(0.0, -0.03 - 0.022 * i as f32, -r - 0.004)), |b| {
            b.cube([0.0, 0.0, 0.0], [1.6, 0.45, 0.45], k.trim);
        });
    }
}

/// An arm on end, an iron foot under it, brass at the elbow; the hand on top, and open.
fn stick(w: &mut Work) {
    const HIGH: f32 = 0.88;
    let Some(l) = w.arms().first().copied() else { return };
    let mut p = w.bend(l);
    if w.d.set < 2 { p[2] = 70 }
    let (q, to, long) = upended(l, p, HIGH - 0.15, Vec3::NEG_Z);
    let k = w.k;
    w.limb(&q, to);
    let r = q.r;
    if w.at(1) {
        // the end of it sits in a cup, and out of that goes as much iron as there is wanting to the ground
        let (x, z) = { let s = (to * q.end).translation; (s.x, s.z) };
        let (top, foot) = (-long * T, -(HIGH - 0.018) * T);
        w.b.moved([x * T, 0.0, z * T], |b| {
            b.post(&ring(r * T * 0.92 + 0.3), top - 0.6, top + 1.6, k.metal);
            b.post(&ring(r * T * 0.62), top - 1.8, top - 0.6, k.metal);
            b.post(&ring(0.62 * r.max(0.04) / 0.04), foot, top - 1.8, k.metal);
            b.post(&ring(0.95), foot + 1.4, foot + 2.4, k.trim);
        });
        w.b.moved([x * T, 0.0, z * T], |b| {
            b.post(&ring(1.05), foot - 0.7, foot + 0.8, look::RUBBER);
        });
        w.foot = Some(Vec3::new(x, foot / T - 0.02, z));
    }
    if w.at(2) {
        let e = girth(&q, FARM, -0.03, 0.03);
        let at = to * q.at[FARM];
        w.iron(at, |b| band(b, k.trim, e, 0.0, 0.020));
        wound_on(w, &q, to, 0.012, 0.085);
        staples(w, to * q.at[FARM], e);
    }
    if w.at(3) {
        let r = girth(&q, FARM, 0.05, 0.12);
        let at = to * q.at[FARM] * Affine3A::from_translation(Vec3::new(0.0, 0.085, -r - 0.004)) * Affine3A::from_rotation_y(std::f32::consts::PI);
        number(w, at, 0.050);
    }
    // (one has it by the wrist, and the hand on top lies back over one's own)
    let m = to * q.wrist() * Affine3A::from_translation(Vec3::Y * 0.052);
    let y = -Vec3::from(m.matrix3.y_axis);
    let z = (Vec3::Z - y * y.z).normalize();
    w.grip = Affine3A::from_mat3_translation(Mat3::from_cols(y.cross(z), y, z), m.translation.into());
}

/// An arm, straight, with the fist shut round the iron. One holds it where it was thickest, and there is leather there.
fn helve(w: &mut Work) {
    let Some(l) = w.arms().first().copied() else { return };
    let q = bit(l, w.bend(l), Share::All);
    let k = w.k;
    // ---- on end, the palm to one side, so that what the fist holds goes from behind to in front
    let own = q.at[FARM];
    // (somebody who was built to lift has a longer arm, and a thicker one, and the leather lies outside of all of it)
    let g = ((Vec3::from(q.at[0].translation) - Vec3::from(q.at[FARM].translation)).length() / 0.27).clamp(0.6, 1.7);
    let r = girth_of(&q, 0, -0.16 * g, -0.06 * g, 0.68);
    let held = Affine3A::from_translation(Vec3::ZERO);
    let to = {
        let x = laid(&q, Vec3::ZERO, Vec3::Y, Vec3::X * -q.side) * own.inverse();
        let mid = x.transform_point3(q.at[0].transform_point3(Vec3::Y * -0.11 * g));
        Affine3A::from_translation(-mid) * x
    };
    w.limb(&q, to);
    let shoulder = to * q.at[0];
    if w.at(1) {
        w.iron(shoulder, |b| grip_on(b, &k, r, -0.17 * g, -0.055 * g));
        let c = girth(&q, 0, -0.03, 0.05);
        w.iron(shoulder, |b| {
            b.post(&ring(c * T * 0.86), 0.012 * T, 0.026 * T, k.trim);
            b.post(&ring(c * T * 0.5), 0.036 * T, 0.046 * T, k.metal);
        });
    }
    // ---- what the fist has hold of
    let fist = { let p = to.transform_point3(palm_of(&q)); Vec3::new(p.x, p.y, 0.0) + Vec3::Z * p.z };
    let big = (q.hand / 0.134).clamp(0.8, 1.7);
    if w.at(2) {
        pinned(w, &q, to);
        w.iron(Affine3A::from_translation(fist), |b| {
            let g = 0.85 * big;
            match w_shape(k.dark, big) { (haft, s) => {
                b.cube([0.0, 0.0, 0.0], [g * 1.7, g * 1.7, 7.4 * s], haft);
                for z in [-3.9f32, 3.9] { b.cube([0.0, 0.0, z * s], [g * 2.2, g * 2.2, 0.8], k.blade); }
            } }
        });
        let shape = w.d.shape % 4;
        w.iron(Affine3A::from_translation(fist), |b| {
            let s = big;
            match shape {
                0 => for f in [-1.0f32, 1.0] {
                    // two beaks, a little bent
                    let p = |z: f32, y: f32, h: f32, x: f32| [[-x, y - h, z], [x, y - h, z], [x, y + h, z], [-x, y + h, z]];
                    let (a, m, e) = (p(f * 4.2 * s, 0.1, 1.15 * s, 0.9 * s), p(f * 9.0 * s, -0.3 * s, 0.85 * s, 0.62 * s), p(f * 14.2 * s, -2.0 * s, 0.16 * s, 0.16 * s));
                    for (a, c, m) in [(a, m, k.metal), (m, e, k.blade)] { b.hull([a[0], a[1], a[2], a[3], c[0], c[1], c[2], c[3]], m); }
                },
                1 => {
                    for x in [-1.0f32, 1.0] { b.cube([x * 1.5 * s, 2.6 * s, 0.0], [0.5, 5.6 * s, 1.5 * s], k.metal); }
                    b.cube([0.0, 5.0 * s, 0.0], [3.6 * s, 1.0 * s, 1.3], k.metal);
                    let y = 5.3 * s;
                    // the blade: dished a little, and rounded where it goes in
                    b.hull([[-4.6 * s, y, 0.5], [4.6 * s, y, 0.5], [4.6 * s, y + 7.4 * s, 0.9], [-4.6 * s, y + 7.4 * s, 0.9], [-4.6 * s, y, -0.1], [4.6 * s, y, -0.1], [4.6 * s, y + 7.4 * s, 0.3], [-4.6 * s, y + 7.4 * s, 0.3]], k.metal);
                    b.hull([[-4.6 * s, y + 7.4 * s, 0.9], [4.6 * s, y + 7.4 * s, 0.9], [2.4 * s, y + 11.0 * s, 0.5], [-2.4 * s, y + 11.0 * s, 0.5], [-4.6 * s, y + 7.4 * s, 0.3], [4.6 * s, y + 7.4 * s, 0.3], [2.4 * s, y + 11.0 * s, 0.1], [-2.4 * s, y + 11.0 * s, 0.1]], k.blade);
                }
                2 => {
                    b.hull([[-0.75 * s, -1.6 * s, -4.2 * s], [0.75 * s, -1.6 * s, -4.2 * s], [0.75 * s, 1.5 * s, -4.2 * s], [-0.75 * s, 1.5 * s, -4.2 * s], [-0.42 * s, -4.6 * s, -9.0 * s], [0.42 * s, -4.6 * s, -9.0 * s], [0.42 * s, 2.5 * s, -9.0 * s], [-0.42 * s, 2.5 * s, -9.0 * s]], k.metal);
                    b.hull([[-0.42 * s, -4.6 * s, -9.0 * s], [0.42 * s, -4.6 * s, -9.0 * s], [0.42 * s, 2.5 * s, -9.0 * s], [-0.42 * s, 2.5 * s, -9.0 * s], [-0.08, -5.4 * s, -11.2 * s], [0.08, -5.4 * s, -11.2 * s], [0.08, 3.0 * s, -11.2 * s], [-0.08, 3.0 * s, -11.2 * s]], k.blade);
                    b.cube([0.0, 0.0, 5.2 * s], [1.7 * s, 2.6 * s, 2.0 * s], k.metal);
                }
                _ => for f in [-1.0f32, 1.0] {
                    b.cube([0.0, 0.0, f * 5.6 * s], [2.9 * s, 2.9 * s, 2.8 * s], k.metal);
                    b.cube([0.0, 0.0, f * 7.3 * s], [3.4 * s, 3.4 * s, 0.9 * s], k.blade);
                },
            }
        });
    }
    if w.at(3) {
        // (a paler ring, where a watch was)
        let r = girth(&q, HAND, 0.004, 0.04);
        let pale = paint(blend(hex(shell::tints(l, &l.model().paint).shell), 0xFFFFFF, 0.42), 0.2);
        w.iron(to * q.wrist(), |b| band(b, pale, r - 0.004, 0.030, 0.018));
        let e = girth(&q, FARM, -0.03, 0.03);
        w.iron(to * q.at[FARM], |b| band(b, k.metal, e, 0.0, 0.014));
        staples(w, to * q.at[FARM], e);
        let at = shoulder * Affine3A::from_translation(Vec3::new(0.0, -0.035 * g, -girth(&q, 0, -0.055, -0.02) - 0.003)) * Affine3A::from_rotation_y(std::f32::consts::PI) * Affine3A::from_rotation_z(std::f32::consts::PI);
        number(w, at, 0.050);
    }
    w.grip = held;
    // (from where one has it to the iron is as far as with any tool)
    w.less = { let far = q.s.pos.iter().map(|p| (to.transform_point3((*p).into()) - Vec3::from(held.translation)).length()).fold(0.1, f32::max); (0.27 / far).min(1.0) };
}
/// The bar in the fist: of what, and how much larger for a larger hand.
fn w_shape(dark: Mat, big: f32) -> (Mat, f32) {
    (dark, big)
}

/// A hand on an iron ring, with a bit let into the end of every finger, and the thumb filed thin.
fn latchkey(w: &mut Work) {
    let Some(l) = w.arms().first().copied() else { return };
    let mut p = w.bend(l);
    if w.d.set == 0 { p[2] = 10 }
    let q = bit(l, p, Share::Hand(0.62));
    let k = w.k;
    let to = { let x = laid(&q, Vec3::ZERO, Vec3::Y, Vec3::X * -q.side) * q.at[FARM].inverse(); let e = x.transform_point3(q.end.translation.into()); Affine3A::from_translation(-e - Vec3::Y * 0.004) * x };
    w.limb(&q, to);
    let (h, big) = (q.hand, (q.hand / 0.134).clamp(0.8, 1.8));
    if w.at(1) {
        let r = q.r;
        w.iron(to * q.end, |b| collar(b, &k, r, 0.014 * big));
        wound_on(w, &q, to, -0.002, 0.024 * big);
        // ---- the ring one has it by
        let (c, o) = (-0.034 * big * T - 1.3, 0.030 * big * T);
        for i in 0..8 {
            let a = |i: i32| { let a = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_4; [0.0, c + a.cos() * o, a.sin() * o] };
            w.b.rod(a(i), a(i + 1), 1.05, true, k.metal);
        }
        w.b.cube([0.0, -1.5, 0.0], [1.6, 1.4, 1.6], k.metal);
    }
    if w.at(1) { pinned(w, &q, to) }
    if w.at(2) {
        // ---- the bits: iron let into the finger ends, their steps cut by the number
        let seed = w.d.no as u64;
        let m = Mat3::from(to.matrix3);
        let across = m * Vec3::from(q.at[FING].matrix3.z_axis);
        let n = if l.class == super::Class::Labor { 3 } else { 4 };
        for (f, (tip, way)) in q.tips(FING, n).into_iter().enumerate() {
            let (tip, y) = (to.transform_point3(tip), (m * -way).normalize());
            let z = (across - y * across.dot(y)).normalize_or(Vec3::Z);
            let g = big * 0.92;
            w.iron(Affine3A::from_mat3_translation(Mat3::from_cols(y.cross(z), y, z), tip), |b| {
                b.cube([0.0, 0.05, 0.0], [0.80 * g, 0.55 * g, 0.86 * g], k.metal);
                b.rod([0.0, 0.0, 0.0], [0.0, -2.5 * g, 0.0], 0.40 * g, true, k.blade);
                for s in 0..3 {
                    let h = hash01(seed, &[f as i64, s]);
                    if h > 0.24 { let deep = (0.34 + 0.62 * h) * g; b.cube([0.0, -(0.92 + s as f32 * 0.66) * g, -deep * 0.5 - 0.1 * g], [0.24 * g, 0.46 * g, deep], k.blade); }
                }
            });
        }
        // the thumb filed thin, and hooked: that is the one that picks
        let (tip, way) = q.tips(THUMB, 1)[0];
        let (a, u) = (to.transform_point3(tip) * T, m * way);
        let e = a + u * 2.6 * big;
        w.b.cube(a.into(), [0.8 * big, 0.8 * big, 0.8 * big], k.metal);
        w.b.rod(a.into(), e.into(), 0.36 * big, true, k.blade);
        w.b.rod(e.into(), (e + (u + across * -0.9).normalize() * 0.9 * big).into(), 0.30 * big, true, k.blade);
    }
    if w.at(3) {
        let r = girth(&q, HAND, 0.02, 0.06);
        let at = to * q.wrist() * Affine3A::from_translation(Vec3::new(0.0, h * 0.34, -r - 0.004)) * Affine3A::from_rotation_y(std::f32::consts::PI) * Affine3A::from_rotation_z(std::f32::consts::PI);
        number(w, at, 0.046 * big);
        staples(w, to * q.end, r);
    }
    w.grip = Affine3A::from_translation(Vec3::new(0.0, 0.020, 0.0));
}

/// A hand on a foot of brass, a needle in the pinch of it, and at the wrist a reel.
fn stitch(w: &mut Work) {
    let Some(l) = w.arms().first().copied() else { return };
    let q = bit(l, w.bend(l), Share::Hand(0.22));
    let k = w.k;
    let big = (q.hand / 0.134).clamp(0.8, 1.8);
    let a = 26.0f32.to_radians();
    let x = laid(&q, Vec3::ZERO, Vec3::new(0.0, a.cos(), -a.sin()), Vec3::new(0.0, -a.sin(), -a.cos())) * q.at[FARM].inverse();
    let e = x.transform_point3(q.end.translation.into());
    let to = Affine3A::from_translation(Vec3::Y * 0.018 * big - e) * x;
    w.limb(&q, to);
    if w.at(1) {
        // ---- the foot: a plate that stands on a table, and on it a dome that the wrist comes out of
        let (s, r) = (big * T, q.r * T);
        w.b.post(&ring(r + 0.9), 0.0, 0.7, k.metal);
        w.b.post(&ring(r + 0.55), 0.7, 1.0, k.trim);
        for (i, g) in [1.12f32, 1.04, 0.90].into_iter().enumerate() { w.b.post(&ring(r * g + 0.15), 1.0 + i as f32 * 0.42, 1.42 + i as f32 * 0.42, k.metal); }
        w.b.cube([0.0, 0.35, -r - 0.022 * s], [0.040 * s, 0.7, 0.052 * s], k.metal);
    }
    if w.at(2) {
        // ---- the needle, where the first finger and the thumb come together, and the thread of it
        let m = Mat3::from(to.matrix3);
        let ((a, u), (b_, _)) = (q.tips(FING, 4)[0], q.tips(THUMB, 1)[0]);
        let (a, b_) = (to.transform_point3(a), to.transform_point3(b_));
        let p = a.lerp(b_, 0.42);
        let way = ((m * u) * 0.55 + Vec3::new(0.0, -1.0, 0.0)).normalize();
        let (up, down) = ((p - way * 0.020 * big) * T, (p + way * 0.050 * big) * T);
        w.b.rod(up.into(), down.into(), 0.40, true, k.blade);
        w.b.cube(up.into(), [0.55, 0.55, 0.55], k.blade);
        // a thimble, on the next one
        let (tip, u) = q.tips(FING, 4)[1];
        let (tip, y) = (to.transform_point3(tip), (m * -u).normalize());
        w.iron(Affine3A::from_mat3_translation(Mat3::from_quat(Quat::from_rotation_arc(Vec3::Y, y)), tip), |b| {
            b.post(&ring(0.40 * big), -0.32 * big, 0.62 * big, k.trim);
            b.post(&ring(0.48 * big), 0.52 * big, 0.74 * big, k.trim);
        });
        // ---- the reel, on a pin at the wrist, and from there the thread
        let r = girth(&q, HAND, 0.01, 0.05);
        let reel = to * q.wrist() * Affine3A::from_translation(Vec3::new(q.side * (r + 0.016 * big), 0.026 * big, 0.0));
        w.iron(reel, |b| {
            let s = big * T;
            b.post(&ring(0.0155 * s), -0.015 * s, 0.015 * s, k.wrap).draw(F::Flanks, turns).draw(F::Ends, turns);
            for y in [-0.017f32, 0.017] { b.post(&ring(0.018 * s), y * s - 0.3, y * s + 0.3, k.wood); }
            b.cube([-q.side * 0.012 * s, 0.0, 0.0], [0.020 * s, 0.6, 0.6], k.metal);
        });
        let from: Vec3 = reel.translation.into();
        w.b.rod((from * T).into(), up.into(), 0.24, false, k.wrap);
    }
    if w.at(3) {
        number(w, Affine3A::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI) * Quat::from_rotation_x(-1.4), Vec3::new(0.0, 0.0165, -q.r - 0.021 * big)), 0.036 * big);
        staples(w, to * q.end, q.r);
    }
    w.grip = Affine3A::from_translation(Vec3::new(0.0, 0.05 * big, 0.0));
}

/// A hand for a handle, an iron stick, and somebody's coat, cut in eight.
fn brolly(w: &mut Work) {
    let Some(l) = w.arms().first().copied() else { return };
    let mut p = w.bend(l);
    let open = w.d.set == 2;
    // (whoever has it, open or folded, is held by it)
    if w.d.set > 0 { p[2] = 70 }
    let q = bit(l, p, Share::Hand(0.72));
    let k = w.k;
    let big = (q.hand / 0.134).clamp(0.8, 1.6);
    // ---- the forearm goes up into the stick, and one has it by the wrist; the hand is under one's own, palm up, and closes over it from below, from the side that is turned away from whoever that is
    let x = laid(&q, Vec3::ZERO, Vec3::NEG_Y, Vec3::new(0.75, 0.0, -0.66)) * q.at[FARM].inverse();
    let to = Affine3A::from_translation(-x.transform_point3(Vec3::from(q.at[HAND].translation)) - Vec3::Y * 0.050) * x;
    w.limb(&q, to);
    let end = to * q.end;
    let at: Vec3 = end.translation.into();
    let cloth = paint(w.d.cloth[0], 0.05).grain(0.9).clump(2.4).belly(0.6);
    let other = paint(w.d.cloth[1], 0.05).grain(0.9);
    let (foot, rim, top) = (at.y + 0.03, 0.44f32, 0.80f32);
    if w.at(1) {
        let r = q.r;
        w.iron(end, |b| collar(b, &k, r, 0.018 * big));
        w.b.moved([at.x * T, 0.0, at.z * T], |b| {
            b.post(&ring(0.55), foot * T - 1.0, top * T, k.metal);
            b.post(&ring(0.95), foot * T, foot * T + 0.7, k.trim);
            b.post(&ring(0.85), foot * T + 0.7, foot * T + 4.6, k.wrap).draw(F::Flanks, turns).draw(F::Ends, turns);
            b.post(&ring(0.40), top * T, (top + 0.05) * T, k.trim);
        });
    }
    if w.at(2) {
        w.b.moved([at.x * T, 0.0, at.z * T], |b| {
            let crown = (top - 0.02) * T;
            for i in 0..8 {
                let a = |j: usize, r: f32| { let a = (j as f32 + 0.5) * std::f32::consts::FRAC_PI_4; (a.sin() * r, a.cos() * r) };
                if open {
                    // each eighth in two pieces: flat near the crown, falling towards the rim
                    let (r0, r1, r2) = (0.6, 0.27 * T, rim * T);
                    let (y0, y1, y2) = (crown, crown - 0.045 * T, crown - 0.155 * T);
                    let c = if i == 5 { other } else { cloth };
                    for (ra, ya, rb, yb) in [(r0, y0, r1, y1), (r1, y1, r2, y2)] {
                        let (p, q_) = (a(i, ra), a(i + 1, ra));
                        let (u, v) = (a(i, rb), a(i + 1, rb));
                        let d = 0.30;
                        b.hull([[u.0, yb - d, u.1], [v.0, yb - d, v.1], [v.0, yb, v.1], [u.0, yb, u.1], [p.0, ya - d, p.1], [q_.0, ya - d, q_.1], [q_.0, ya, q_.1], [p.0, ya, p.1]], c);
                    }
                    let (e, m, s) = (a(i, r2), a(i, r1), a(i, 0.55));
                    // a rib, a stay, and at the end of the rib one of the buttons
                    b.rod([m.0, y1 - 0.6, m.1], [e.0, y2 - 0.6, e.1], 0.30, false, k.metal);
                    b.rod([s.0, crown - 0.23 * T, s.1], [m.0, y1 - 0.6, m.1], 0.30, false, k.metal);
                    b.cube([e.0, y2 - 0.1, e.1], [0.9, 0.9, 0.9], if i % 2 == 0 { k.trim } else { look::BONE });
                } else {
                    // furled: a fold for each of them, wide at the rim and tied
                    let (p, u) = (a(i, 0.5), a(i, 1.55));
                    let low = foot * T + 3.2;
                    let c = if i == 5 { other } else if i % 2 == 0 { cloth } else { cloth.toned(0.86, 1.0) };
                    b.rod([u.0, low + 1.0, u.1], [p.0, crown, p.1], 1.5, true, c);
                    b.cube([u.0 * 1.12, low + 0.4, u.1 * 1.12], [0.7, 0.7, 0.7], if i % 2 == 0 { k.trim } else { look::BONE });
                }
            }
            if open {
                b.post(&ring(0.9), crown - 0.25 * T, crown - 0.215 * T, k.metal);
                // (one pocket has been left)
                let a = std::f32::consts::FRAC_PI_4 * 6.0;
                b.turned([0.0, crown, 0.0], [0.0, a.to_degrees(), 0.0], |b| {
                    b.turned([0.0, crown - 0.045 * T, 0.27 * T], [32.0, 0.0, 0.0], |b| { b.cube([0.0, crown - 0.030 * T, 0.33 * T], [5.4, 0.5, 4.6], other); b.cube([0.0, crown - 0.022 * T, 0.305 * T], [5.8, 0.5, 1.3], cloth); });
                });
            } else {
                b.post(&ring(2.35), (foot + 0.20) * T, (foot + 0.20) * T + 0.9, other);
                b.cube([0.0, (foot + 0.20) * T + 0.45, -2.5], [1.0, 1.0, 0.7], k.trim);
            }
        });
    }
    if w.at(3) {
        let r = girth(&q, HAND, 0.01, 0.04);
        // (on the end of the stick, under a brass thimble)
        let _ = r;
        number(w, Affine3A::from_translation(at + Vec3::new(0.0, 0.034, 0.024)), 0.040);
        staples(w, end, r);
    }
    // (up, it stands over one; furled, one leans on it like on any other. Before one's own eyes it is held upright either way)
    w.hangs = open;
    w.own = Some(Affine3A::IDENTITY);
    if !open { w.foot = Some(Vec3::new(at.x, top + 0.05, at.z)) }
    w.grip = Affine3A::IDENTITY;
}

/// A case of brass that lies in a palm; in oil, for a needle, an eye; and round the rim, where others have the points, eleven days. `set` says which way the eye looks (0 to 7, an eighth of a
/// turn each, 0 to whoever stands before it, so that 4 is straight on for whoever has it in their hand) and how wide it is (0, 8, 16: a pin, as usual, wide).
fn lodestar(w: &mut Work) {
    let k = w.k;
    let r = 0.038 * T;
    let d = w.d.clone();
    w.b.post(&ring(r), -0.75, 0.40, k.trim);
    w.b.post(&ring(r * 0.84), -1.05, -0.75, k.metal);
    w.b.post(&ring(r * 0.95), 0.40, 0.52, look::PITCH);
    if w.at(1) {
        let (way, wide) = ((d.set % 8) as f32 * std::f32::consts::FRAC_PI_4, [0.0, 0.5, 1.0][(d.set / 8).min(2) as usize]);
        // the ball of it, up to its middle in oil
        let ball = if lenses(&d) { paint(0x30333C, 0.6) } else { paint(0xE8E2D6, 0.6) };
        w.b.post(&ring(r * 0.72), 0.50, 0.60, ball);
        let n = 17;
        let mut t = Tile::blank(n, n, ball);
        iris(&mut t, &d, Vec2::splat(n as f32 * 0.5), n as f32 * 0.5, wide, if d.awake { 0.4 } else { 0.0 });
        let q = r * 0.94 / n as f32;
        // (it rolls: what looks somewhere else is turned there, all of it)
        w.iron(Affine3A::from_translation(Vec3::Y * 0.30 / T) * Affine3A::from_quat(Quat::from_axis_angle(Vec3::new(-way.cos(), 0.0, -way.sin()), 0.36)), |b| {
            // (round, as nearly as that can be had out of flat pieces)
            let high = 1.0;
            for i in 0..6 {
                let (a, c) = (i as f32 / 6.0, (i + 1) as f32 / 6.0);
                b.post(&ring(r * 0.66 * (1.0 - (a * 0.74) * (a * 0.74)).sqrt()), a * high, c * high, ball);
            }
            b.sheet_at([-r * 0.47, high + 0.03, -r * 0.47], [q, 0.0, 0.0], [0.0, 0.0, q], t);
        });
    }
    if w.at(2) {
        beads(w, 0..11, 0.0060, |i| { let a = (i as f32 + 0.5) / 11.0 * std::f32::consts::TAU; Vec3::new(a.sin() * 0.0318, 0.0135, -a.cos() * 0.0318) });
    }
    // ---- the lid, open, with the number inside; and a ring to hang it by
    if w.at(3) {
        const LEAN: f32 = -62.0;
        w.b.turned([0.0, 0.5, r], [LEAN, 0.0, 0.0], |b| {
            b.moved([0.0, 0.0, 2.0 * r], |b| { b.post(&ring(r), 0.30, 0.90, k.trim); b.post(&ring(r * 0.88), 0.90, 0.98, k.metal); });
            b.cube([0.0, 0.42, r], [2.2, 0.8, 0.8], k.metal);
        });
        w.b.cube([0.0, 0.0, -r - 0.5], [1.1, 0.5, 1.0], k.blade);
        // (on a cord, so that nobody drops it)
        let c = |a: f32| [a.sin() * 1.5, -0.1, -r - 2.2 - a.cos() * 1.7];
        for i in 0..7 { let a = |i: i32| i as f32 / 7.0 * std::f32::consts::TAU; w.b.rod(c(a(i)), c(a(i + 1)), 0.42, false, k.wrap); }
        // (whoever has it open reads that: its foot is at the hinge)
        let m = Affine3A::from_translation(Vec3::new(0.0, 0.5 / T, r / T)) * Affine3A::from_rotation_x(LEAN.to_radians()) * Affine3A::from_mat3_translation(Mat3::from_cols(Vec3::NEG_X, Vec3::Z, Vec3::Y), Vec3::new(0.0, 0.53 / T, r / T));
        number(w, m, 0.050);
    }
    // (it lies on top of the fist, under the thumb, and looks up at whoever has it)
    w.grip = Affine3A::from_rotation_y(std::f32::consts::PI) * Affine3A::from_rotation_x(-0.6) * Affine3A::from_translation(Vec3::NEG_Y * 0.042);
    w.own = Some(Affine3A::from_translation(Vec3::new(0.0, -0.030, 0.0)) * Affine3A::from_rotation_x(-0.80));
}

/// One eye behind a slot of brass, on a strap; three wheels with figures; and along the strap the days. (It is worn over the sleeve, and looks at whatever is held up before it.)
fn valuer(w: &mut Work) {
    let k = w.k;
    let d = w.d.clone();
    let (x, z) = (0.029 * T, 0.0185 * T);
    // the strap: round what would be a wrist, and buckled below
    let round = |a: f32, r: f32| Vec3::new(a.sin() * r, a.cos() * r - 0.033, 0.0);
    let v: Vec<Vec3> = (0..=14).map(|i| round(0.62 + i as f32 / 14.0 * (std::f32::consts::TAU - 1.24), 0.036)).collect();
    strap(&mut w.b, &v, Vec3::Z * 1.35, 0.30, k.wood);
    // (stitched down both its edges)
    for s in [-1.0f32, 1.0] { let e: Vec<Vec3> = v.iter().map(|p| *p + Vec3::Z * s * 0.0105).collect(); strap(&mut w.b, &e, Vec3::Z * 0.34, 0.44, k.wrap); }
    let b = round(std::f32::consts::PI + 0.25, 0.037) * T;
    w.b.cube(b.into(), [1.1, 0.6, 1.8], k.bare);
    w.b.cube([0.0, 0.15, 0.0], [2.0 * x, 0.8, 2.0 * z], k.trim);
    w.b.cube([0.0, 0.65, 0.0], [2.0 * x - 0.4, 0.3, 2.0 * z - 0.4], k.metal);
    if w.at(1) {
        let open = d.set > 0;
        let at = [0.0128 * T, 0.75];
        w.iron(Affine3A::from_translation(Vec3::new(0.0128, 0.0185, 0.0)) * Affine3A::from_rotation_x(std::f32::consts::FRAC_PI_2), |b| eye(b, &d, 0.0118, 0.35, 0.35));
        // a rim round it, and the lid
        for (cx, cz, sx, sz) in [(0.0f32, -0.76f32, 1.6f32, 0.34f32), (0.0, 0.76, 1.6, 0.34), (0.76, 0.0, 0.34, 1.2), (-0.76, 0.0, 0.34, 1.2)] { w.b.cube([at[0] + cx, at[1] + 0.35, cz], [sx, 0.7, sz], k.metal); }
        if open { w.b.cube([at[0], at[1] + 0.88, 0.94], [1.3, 0.9, 0.2], k.metal); } else { w.b.cube([at[0], at[1] + 0.78, 0.0], [1.5, 0.2, 1.5], k.metal); }
    }
    if w.at(2) {
        let v = [d.no / 100 % 10, d.no / 10 % 10, d.no % 10];
        for (i, n) in v.iter().enumerate() {
            let cx = (-0.0084 - 0.0074 * i as f32) * T;
            let mut t = Tile::blank(5, 9, paint(0xE8E2D6, 0.3));
            for y in 0..9 { for u in 0..5 { t.put(u, y, if shell::written(&n.to_string(), u - 1, y - 2) { [22, 20, 22, 255] } else { [226, 218, 200, 255] }) } }
            // (a wheel lying on its side: one sees its uppermost figure)
            w.b.turned([cx, 0.72, 0.0], [0.0, 0.0, 0.0], |b| { for a in [0.0f32, 45.0, 90.0, 135.0] { b.turned([cx, 0.72, 0.0], [a, 0.0, 0.0], |b| { b.cube([cx, 0.72, 0.0], [0.34, 1.0, 0.44], k.blade); }); } });
            w.b.sheet_at([cx + 0.16, 1.26, 0.34], [-0.064, 0.0, 0.0], [0.0, 0.0, -0.076], t);
        }
        w.b.cube([-0.0158 * T, 0.95, -0.62], [1.2, 0.5, 0.2], k.metal);
        w.b.cube([-0.0158 * T, 0.95, 0.62], [1.2, 0.5, 0.2], k.metal);
        // eleven days along the strap
        beads(w, 0..11, 0.0056, |i| round(0.80 + i as f32 / 10.0 * (std::f32::consts::TAU - 1.6), 0.0405));
    }
    if w.at(3) {
        number(w, Affine3A::from_translation(Vec3::new(0.0, 0.0035, -z / T - 0.001)) * Affine3A::from_rotation_y(std::f32::consts::PI), 0.044);
    }
    // (a sleeve goes in between, and a wrist is thicker than one thinks. Its front is to whoever has it on)
    w.size = 1.5;
    w.grip = Affine3A::from_translation(Vec3::NEG_Y * 0.033) * Affine3A::from_rotation_y(std::f32::consts::PI) * Affine3A::from_translation(Vec3::NEG_Z * 0.05);
}

/// Fourteen vertebrae on a cord of their own wire, the ball of a shoulder for a pommel, and a last piece of brass. As a thing by itself it hangs; in a hand it is a whip, and moves (`bloom_arms`).
fn backbone(w: &mut Work) {
    let k = w.k;
    let l = w.d.parts.first();
    let own = l.map_or(0xB8B2A6, |l| hex(shell::tints(l, &l.model().paint).shell));
    let labour = l.is_some_and(|l| l.class == super::Class::Labor);
    let s = if labour { 1.7 } else { 1.0 };
    let bone = paint(blend(own, 0xD8CCB4, 0.55), 0.35);
    // ---- the pommel and what one holds
    w.b.oct([0.0, 0.0], 1.5 * s, 1.4 * s, -1.4 * s, k.metal);
    w.b.post(&ring(1.45 * s), -1.5 * s, 1.4 * s, k.metal);
    w.b.post(&ring(0.85 * s), -8.6 * s, -1.4 * s, k.wrap).draw(F::Round, |t, _| for u in (0..t.w).step_by(2) { for v in 0..t.h { t.lift(u, v, -1) } });
    w.b.post(&ring(1.15 * s), -9.4 * s, -8.6 * s, k.metal);
    if w.at(1) {
        let mut p = Vec3::new(0.0, -9.4 * s, 0.0);
        let mut a = 0.0f32;
        for i in 0..14 {
            // (each a little smaller than the last)
            let g = s * (1.25 - 0.052 * i as f32);
            a += (hash01(w.d.no as u64, &[i, 3]) - 0.5) * 0.22 + if i > 9 { 0.16 } else { 0.0 };
            let to = p + Vec3::new(a.sin(), -a.cos(), 0.0) * 2.35 * g;
            let m = (p + to) * 0.5;
            let turn = [0.0, 0.0, a.to_degrees()];
            w.b.rod(p.into(), to.into(), 0.42, false, look::GREAT_WIRE);
            w.b.cube_r(m.into(), [1.5 * g, 1.35 * g, 1.5 * g], turn, bone);
            w.b.cube_r((m + Vec3::Z * 1.25 * g).into(), [0.55 * g, 1.0 * g, 1.3 * g], turn, bone);
            for x in [-1.0f32, 1.0] { w.b.cube_r((m + Vec3::new(a.cos(), a.sin(), 0.0) * x * 1.15 * g).into(), [1.1 * g, 0.6 * g, 0.6 * g], turn, bone); }
            p = to;
        }
        let e = p + Vec3::new(a.sin(), -a.cos(), 0.0) * 2.4 * s;
        w.b.rod(p.into(), e.into(), 0.9 * s, true, k.trim);
    }
    if w.at(2) {
        number(w, Affine3A::from_translation(Vec3::new(0.0, -5.0 * s / T, 0.95 * s / T)) * Affine3A::from_rotation_z(-std::f32::consts::FRAC_PI_2), 0.050 * s);
    }
    w.grip = Affine3A::from_translation(Vec3::new(0.0, -5.0 * s / T, 0.0));
}

/// How high somebody's limb stands there, once it has been put where it goes: the topmost of all that is over that spot, so far to each side of it and so far behind it.
fn top_of(q: &Bit, to: Affine3A, at: Vec3, x: f32, z: f32) -> f32 {
    q.s.pos.iter().map(|p| to.transform_point3((*p).into())).filter(|p| (p.x - at.x).abs() < x && p.z - at.z > z * -0.4 && p.z - at.z < z).map(|p| p.y).fold(f32::MIN, f32::max).max(at.y)
}
/// A forearm that houses a barrel; the wrist is bent down under a hood of brass, and the hand, shut, is what one holds on to: nothing is in its way. Where others wear a watch sits the eye, and its
/// lid is the hammer (`set` 2: cocked).
fn sidearm(w: &mut Work) {
    let Some(l) = w.arms().first().copied() else { return };
    let q = bit(l, w.bend(l), Share::Lower);
    let k = w.k;
    let d = w.d.clone();
    let big = (q.hand / 0.134).clamp(0.8, 1.6);
    // ---- the elbow in front, and the inside of the forearm down, so that the hand hangs from the back of it
    let x = laid(&q, Vec3::ZERO, Vec3::Z, Vec3::NEG_Y) * q.at[FARM].inverse();
    let to = Affine3A::from_translation(-x.transform_point3(q.at[HAND].transform_point3(Vec3::new(0.0, -q.hand * 0.42, 0.0)))) * x;
    w.limb(&q, to);
    let wrist: Vec3 = (to * q.at[HAND]).translation.into();
    if w.at(1) {
        // (y goes on out of the elbow: that is where it shoots to. A lid no wider than the arm, and a barrel, thin and dark)
        let c = if l.class == super::Class::Labor { 1.05 } else { 0.60 };
        w.iron(to * q.end, |b| {
            let r = q.r * T;
            b.post(&ring(r - 0.10), -0.5, 0.25, k.trim);
            b.post(&ring(r - 0.60), 0.25, 0.8, k.metal);
            b.post(&ring(c + 0.30), 0.8, 2.6 * big, k.metal);
            b.post(&ring(c), 2.6 * big, 5.6 * big, k.dark);
            b.post(&ring(c + 0.12), 5.0 * big, 5.6 * big, k.metal);
            b.post(&ring(c * 0.60), 5.55 * big, 5.72 * big, look::PITCH.toned(0.3, 0.3));
        });
    }
    // (of what stands over some wrists like a roof the hood knows nothing)
    let up = Vec3::new(wrist.x, top_of(&q, to, wrist, 0.012 * big, 0.016 * big).min(wrist.y + 0.024 * big + 0.004), wrist.z);
    if w.at(2) {
        // ---- a hood over the bent wrist, no wider than that, and on it the eye
        w.b.cube([wrist.x * T, up.y * T + 0.22, wrist.z * T - 0.5 * big], [1.9 * big, 0.55, 3.2 * big], k.trim);
        for s in [-1.0f32, 1.0] { w.b.cube([wrist.x * T + s * 0.98 * big, up.y * T - 0.35 * big, wrist.z * T - 0.6 * big], [0.34, 1.2 * big, 1.5 * big], k.trim); }
        let open = d.set == 2;
        // (it looks where the barrel does, and a little up)
        let e = up + Vec3::new(0.0, 0.017 * big, 0.0);
        w.iron(Affine3A::from_translation(e) * Affine3A::from_rotation_x(0.22), |b| eye(b, &d, 0.0125 * big, if open { 0.2 } else { 0.6 }, 0.35));
        for s in [-1.0f32, 1.0] { w.b.cube([e.x * T + s * 0.74 * big, e.y * T, e.z * T + 0.1], [0.3, 1.1 * big, 1.1 * big], k.metal); }
        w.b.turned([e.x * T, e.y * T, e.z * T + 0.3], [if open { 70.0 } else { 0.0 }, 0.0, 0.0], |b| {
            b.cube([e.x * T, e.y * T + 0.68 * big, e.z * T - 0.05], [1.7 * big, 0.3, 1.5 * big], k.metal);
            b.cube([e.x * T, e.y * T + 0.88 * big, e.z * T + 0.7 * big], [0.7, 0.45, 0.6], k.blade);
        });
        // a blade of steel in front to look along
        let f: Vec3 = (to * q.end).translation.into();
        w.b.cube([wrist.x * T, (f.y + q.r) * T + 0.2, f.z * T + 0.9], [0.4, 1.0, 0.8], k.blade);
    }
    if w.at(3) {
        // ---- cord in the colour of the hair round the root of the hand, under the hood; and on it the days, from the one side of the hood round to the other
        let (lo, hi) = (0.002 * big, 0.021 * big);
        let (x, z) = wound_at_the_hand(w, &q, to, lo, hi);
        let m = to * q.at[HAND];
        let front = m.inverse().transform_vector3(Vec3::NEG_Z);
        let from = front.x.atan2(front.z);
        beads(w, 0..11, 0.0062 * big, |i| { let a = from + 0.55 + i as f32 / 10.0 * (std::f32::consts::TAU - 1.1); m.transform_point3(Vec3::new(a.sin() * (x + 0.0042), -(lo + hi) * 0.5, a.cos() * (z + 0.0042))) });
    }
    if w.at(4) {
        let side = girth(&q, HAND, 0.07, 0.12);
        let m = Affine3A::from_translation(Vec3::new(wrist.x + side + 0.003, wrist.y, wrist.z - 0.095 * big)) * Affine3A::from_rotation_y(std::f32::consts::FRAC_PI_2);
        number(w, m, 0.042 * big);
        staples(w, to * q.at[FARM], q.r);
    }
    w.grip = Affine3A::IDENTITY;
}

/// A whole arm: the ball of the shoulder lies against one's own, the barrel goes through the forearm and comes out over the hand, and that lies open under it. The eye in a tube of brass.
fn longeye(w: &mut Work) {
    let Some(l) = w.arms().first().copied() else { return };
    let q = bit(l, w.bend(l), Share::All);
    let k = w.k;
    let d = w.d.clone();
    let big = (q.hand / 0.134).clamp(0.8, 1.7);
    // ---- the hand in front, its palm up
    let x = laid(&q, Vec3::ZERO, Vec3::NEG_Z, Vec3::Y) * q.at[FARM].inverse();
    let own: Vec3 = (x * q.at[0]).translation.into();
    let to = Affine3A::from_translation(-own + Vec3::new(0.0, 0.055, 0.22)) * x;
    w.limb(&q, to);
    let shoulder: Vec3 = (to * q.at[0]).translation.into();
    let elbow: Vec3 = (to * q.at[FARM]).translation.into();
    let hand: Vec3 = (to * q.at[HAND]).translation.into();
    let r = girth(&q, FARM, -0.05, 0.05);
    let over = elbow.y + r + 0.012;
    let end = hand.z - q.hand - 0.10 * big;
    if w.at(1) {
        // the barrel, on two rings over the forearm and out over the palm
        w.b.bar([elbow.x * T, over * T], 1.25, (elbow.z + 0.02) * T, end * T, k.metal);
        w.b.bar([elbow.x * T, over * T], 1.75, (end + 0.030) * T, end * T, k.blade).bore(1);
        for z in [elbow.z - 0.03, hand.z + 0.035] {
            w.b.cube([elbow.x * T, (over - 0.4 * (r + 0.012)) * T, z * T], [r * 2.0 * T + 1.0, (r * 2.0 + 0.02) * T * 0.72, 1.2], k.metal);
        }
        // the breech, where the elbow is, with its bolt; and a grip and a trigger under it
        w.b.cube([elbow.x * T, over * T, (elbow.z + 0.075) * T], [2.6, 2.6, 7.6], k.metal);
        w.b.rod([elbow.x * T + 1.2, over * T, (elbow.z + 0.09) * T], [elbow.x * T + 3.2, over * T - 1.0, (elbow.z + 0.10) * T], 0.7, false, k.blade);
        w.b.cube([elbow.x * T + 3.4, over * T - 1.2, (elbow.z + 0.10) * T], [1.1, 1.1, 1.1], k.blade);
        w.b.cube([0.0, -0.5, 0.2], [1.5, 5.2, 2.0], k.wood);
        w.b.rod([0.0, 2.0, 0.2], [elbow.x * T, over * T - 1.0, (elbow.z + 0.09) * T], 1.5, false, k.metal);
        w.b.cube([0.0, 1.2, -2.2], [0.5, 2.0, 0.5], k.blade);
        // the ball of the shoulder has a leather cap, where it lies against somebody's own
        let c = girth(&q, 0, -0.04, 0.05);
        w.b.cube([shoulder.x * T, shoulder.y * T, (shoulder.z + c * 0.86) * T], [c * 1.7 * T, c * 1.9 * T, 1.5], k.wood);
    }
    if w.at(2) {
        // ---- the tube, and in the back of it, looking forward out of the front of it, the eye
        let y = over * T + 2.9;
        w.b.oct([elbow.x * T, y], 1.35, (elbow.z + 0.12) * T, (elbow.z - 0.13) * T, k.metal);
        w.b.oct([elbow.x * T, y], 1.75, (elbow.z - 0.13) * T, (elbow.z - 0.165) * T, k.metal);
        w.b.oct([elbow.x * T, y], 1.88, (elbow.z - 0.150) * T, (elbow.z - 0.162) * T, k.trim);
        for z in [0.06f32, -0.07] { w.b.cube([elbow.x * T, over * T + 1.3, (elbow.z + z) * T], [0.9, 1.9, 1.3], k.metal); }
        w.iron(Affine3A::from_translation(Vec3::new(elbow.x, y / T, elbow.z - 0.158)), |b| eye(b, &d, 0.0155, 0.3, 0.3));
        let open = d.set > 0;
        w.b.turned([elbow.x * T, y + 1.7, (elbow.z - 0.168) * T], [if open { -100.0 } else { 0.0 }, 0.0, 0.0], |b| { b.cube([elbow.x * T, y, (elbow.z - 0.172) * T], [3.2, 3.2, 0.4], k.metal); });
    }
    if w.at(3) {
        beads(w, 0..11, 0.0080, |i| Vec3::new(elbow.x - r - 0.008, elbow.y + 0.012, elbow.z + 0.02 - 0.0165 * i as f32));
        number(w, Affine3A::from_translation(Vec3::new(elbow.x + 0.030, over, elbow.z + 0.045)) * Affine3A::from_rotation_y(std::f32::consts::FRAC_PI_2), 0.056);
        staples(w, to * q.at[FARM], r);
    }
    w.grip = Affine3A::IDENTITY;
}

/// Moved, and turned: a mesh with its picture.
fn put_there(s: &mut Surf, to: &Affine3A) {
    let m = Mat3::from(to.matrix3);
    s.pos.iter_mut().for_each(|p| *p = to.transform_point3((*p).into()).into());
    s.nrm.iter_mut().for_each(|n| *n = (m * Vec3::from(*n)).normalize_or(Vec3::Y).into());
}
fn boxed(s: &Surf) -> (Vec3, Vec3) {
    s.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))))
}
/// What there is of a mesh on that side of a plane: `out` is what is thrown away.
fn halved(s: &Surf, at: Vec3, out: Vec3) -> Surf {
    let y = out.normalize();
    let x = y.any_orthonormal_vector();
    clipped(s, &Affine3A::from_mat3_translation(Mat3::from_cols(x, y, x.cross(y)), at), 0.0)
}

/// What was a back is worn in front, and over it lie two shins and two forearms: as it lies in the shop. `shape` 1 is the back alone, 2 the shins, 3 the forearms; and as somebody has them on, one by
/// one, 4 the back, 5 and 6 the shins, 7 and 8 the forearms (`worn_at`).
fn shellback(w: &mut Work) {
    let k = w.k;
    let only = w.d.shape;
    let on = only > 3;
    let back = Affine3A::from_rotation_y(std::f32::consts::PI);
    let trunk = w.d.parts.iter().find(|l| l.seat == Seat::Torso).copied().filter(|_| only < 2 || only == 4);
    let mut wide = 0.0f32;
    if let Some(l) = trunk {
        let q = loose_as(&Lump::from(l), &Bent::default());
        // ---- the shell alone, without whatever was fastened to it; from the shoulders to the waist, and of that the back, as thick as a hand
        let line = |y: f32| Vec3::new(-q.mid.x, y, -q.mid.z);
        let mut plate: Option<(Surf, Vec<Gone>)> = husk::bare(&q.body, line(q.lo.y), line(q.hi.y)).map(|(s, holes)| {
            let (lo, hi) = boxed(&s);
            let high = hi.y - lo.y;
            let s = halved(&s, Vec3::Y * (lo.y + high * 0.47), Vec3::NEG_Y);
            // (nor the end of the neck, which stands up behind)
            let s = halved(&s, Vec3::Y * (lo.y + high * 0.94), Vec3::Y);
            (halved(&s, Vec3::Z * (line(0.0).z + (hi.z - line(0.0).z) * 0.12), Vec3::NEG_Z), holes)
        });
        plate = plate.filter(|(s, _)| { let (lo, hi) = boxed(s); !s.idx.is_empty() && hi.x - lo.x > 0.16 && hi.y - lo.y > 0.20 && hi.z - lo.z > 0.02 && husk::covers(s, Vec3::Z) > 0.74 });
        let (h, d);
        match plate {
            Some((mut s, holes)) => {
                let (lo, hi) = boxed(&s);
                wide = ((hi.x - lo.x) * 0.5).clamp(0.10, 0.5);
                (h, d) = ((hi.y - lo.y) * 0.5, (hi.z - lo.z) * 0.5);
                let mid = (lo + hi) * 0.5;
                let chalk = [Chalk { text: format!("{:04}", w.d.no % 10_000), at: mid + Vec3::new(-wide * 0.30, h * 0.16, 0.0), out: Vec3::Z, up: Vec3::new(0.12, 1.0, 0.0).normalize(), high: 0.050 }, Chalk { text: "X".into(), at: mid + Vec3::new(wide * 0.52, -h * 0.40, 0.0), out: Vec3::Z, up: Vec3::Y, high: 0.060 }];
                let atlas = husk::marked(&mut s, &q.atlas, hash(w.d.no as u64, &[0x5C2A]), line(lo.y), line(hi.y), Some(Vec3::new(0.30, 0.0, 0.95)), &chalk);
                // its outside looks to whoever is before one
                let to = back * Affine3A::from_translation(-mid);
                put_there(&mut s, &to);
                for g in holes.iter().filter(|g| g.at.cmpge(lo + 0.012).all() && g.at.cmple(hi - Vec3::new(0.012, 0.012, -0.05)).all()) { w.hole(to * husk::at_a_hole(g), g.wide) }
                if w.at(1) {
                    banded(w, &s, 0.95);
                    // where it was cut through one sees the ends of the ribs
                    for i in 0..5 {
                        let y = h * (0.72 - 0.36 * i as f32);
                        for x in [-1.0f32, 1.0] {
                            let far = s.pos.iter().filter(|p| (p[1] - y).abs() < 0.035 && p[2] > d - 0.03).map(|p| p[0] * x).fold(0.0, f32::max);
                            if far > 0.05 { w.b.rod([x * (far - 0.03) * T, y * T, (d - 0.012) * T], [x * (far + 0.012) * T, y * T, (d - 0.012) * T], 0.46, false, k.blade); }
                        }
                    }
                }
                w.bits.push((s, atlas));
            }
            None => {
                (wide, h, d) = (0.19, 0.17, 0.045);
                staves(w, &l, Affine3A::IDENTITY, Vec3::new(wide, h, d) * 2.0, 7);
            }
        }
        if on { w.plate = Vec3::new(wide, h, d) * 2.0 }
        if w.at(1) {
            // straps of belting, over the shoulders and round behind
            // (on somebody they go round behind them, and that is as deep as a chest)
            let far = if on { (0.262 - 2.0 * d).max(0.02) } else { 0.075 };
            for x in [-1.0f32, 1.0] {
                let v = [Vec3::new(x * wide * 0.52, h * 0.80, -d * 0.55), Vec3::new(x * wide * 0.52, h + 0.030, 0.02), Vec3::new(x * wide * 0.48, h * 0.95, d + far), Vec3::new(x * wide * 0.36, h * 0.10, d + far + 0.030), Vec3::new(x * wide * 0.30, -h * 0.62, d + far + 0.005)];
                strap(&mut w.b, &v, Vec3::X * 1.7, 0.45, k.wood);
                w.b.cube((v[0] * T).into(), [2.1, 1.3, 0.8], k.bare);
                let v = [Vec3::new(x * wide * 0.99, -h * 0.55, 0.0), Vec3::new(x * wide * 0.94, -h * 0.60, d + far - 0.025), Vec3::new(0.0, -h * 0.62, d + far + 0.010)];
                strap(&mut w.b, &v, Vec3::Y * 1.7, 0.45, k.wood);
                w.b.cube((v[0] * T).into(), [0.7, 2.1, 1.2], k.bare);
            }
        }
        if w.at(3) {
            number(w, Affine3A::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(-wide * 0.42, -h * 0.66, -d - 0.004)), 0.060);
            // (and the eleven days, along the upper edge of it)
            beads(w, 0..11, 0.0078, |i| { let x = (i as f32 - 5.0) / 5.0; Vec3::new(x * wide * 0.62, h * (0.80 - 0.10 * x * x), -d * (0.96 - 0.35 * x * x) - 0.008) });
        }
    }
    if w.at(2) {
        // ---- shins and forearms beside it, each with two straps
        let limbs: Vec<Limb> = w.d.parts.iter().filter(|l| l.seat != Seat::Torso && match only { 0 => true, 1 | 4 => false, 2 => l.seat.leg(), 3 => l.seat.arm(), 5 => l.seat == Seat::LegL, 6 => l.seat == Seat::LegR, 7 => l.seat == Seat::ArmL, _ => l.seat == Seat::ArmR }).copied().collect();
        let mut n = 0;
        for l in &limbs {
            let lump = Lump::from(*l);
            let q = loose_as(&lump, &Bent::default());
            // from the knee down, from the elbow down, but not the foot, nor the hand; and of that the half that looks out
            let shape = Figure::lump(&lump).shape();
            let rest = Rest::new(&shape);
            let bones = if l.seat.leg() { let [_, sh, ft, _] = B::leg(l.seat.side()); [sh, ft] } else { let [_, _, fa, ha, ..] = B::arm(l.seat.side()); [fa, ha] };
            let [a, b] = bones.map(|b| rest.at(b) / PX - q.mid);
            let own = husk::islands(&q.body).into_iter().filter(|p| { let y = p.iter().map(|t| q.body.pos[q.body.idx[t * 3] as usize][1]).sum::<f32>() / p.len() as f32; y < a.y + 0.03 && y > b.y - 0.02 }).flatten().collect::<Vec<_>>();
            let own = husk::only(&q.body, &own);
            let s = husk::bare(&own, b, a);
            let cut = |s: &Surf| { let s = halved(s, Vec3::Y * (b.y + (a.y - b.y) * 0.90), Vec3::Y); halved(&s, Vec3::Y * (b.y + (a.y - b.y) * 0.16), Vec3::NEG_Y) };
            let out = if l.seat.leg() { Vec3::NEG_Z } else { Vec3::X * l.seat.side() };
            let plate = s.map(|(s, holes)| {
                let s = cut(&s);
                let (lo, hi) = boxed(&s);
                let (mid, deep) = ((lo + hi) * 0.5, ((hi - lo) * 0.5).dot(out.abs()));
                (halved(&s, mid + out * deep * 0.16, -out), holes)
            }).filter(|(s, _)| { let (lo, hi) = boxed(s); !s.idx.is_empty() && (hi - lo).y > 0.07 && (hi - lo).min_element() > 0.008 && husk::covers(s, out) > 0.5 });
            let turn = if l.seat.leg() { 0.0 } else { l.seat.side() * std::f32::consts::FRAC_PI_2 };
            let size = plate.as_ref().map_or(if l.seat.leg() { Vec3::new(0.095, 0.20, 0.040) } else { Vec3::new(0.080, 0.15, 0.034) }, |(s, _)| { let (lo, hi) = boxed(s); (Mat3::from_rotation_y(turn) * (hi - lo)).abs() });
            let half = size * 0.5;
            let row = if on { 0.0 } else if wide > 0.0 { wide + if n < 2 { 0.105 } else { 0.225 } } else { half.x + 0.02 + if n < 2 { 0.0 } else { 0.13 } };
            let at = Vec3::new(if n % 2 == 0 { -row } else { row }, 0.0, 0.0);
            match plate {
                Some((mut s, holes)) => {
                    let (lo, hi) = boxed(&s);
                    let chalk = [Chalk { text: format!("{}", (w.d.no / 7 + n as u32 * 3) % 90 + 10), at: (lo + hi) * 0.5, out, up: Vec3::Y, high: 0.034 }];
                    let atlas = husk::marked(&mut s, &q.atlas, hash(w.d.no as u64, &[0x5C2B, n as i64]), b, a, None, &chalk);
                    let to = Affine3A::from_translation(at) * Affine3A::from_rotation_y(turn) * Affine3A::from_translation(-(lo + hi) * 0.5);
                    put_there(&mut s, &to);
                    for g in holes.iter().filter(|g| g.at.y > lo.y + 0.015 && g.at.y < hi.y - 0.015 && g.out.dot(out) > 0.3) { w.hole(to * husk::at_a_hole(g), g.wide) }
                    banded(w, &s, 0.62);
                    w.bits.push((s, atlas));
                }
                None => staves(w, l, Affine3A::from_translation(at), size, 5),
            }
            if on { w.plate = size }
            for y in [-0.55f32, 0.55] {
                // (round a leg, or round an arm)
                let far = if !on { 0.030 } else { (if l.seat.leg() { 0.185 } else { 0.125 } - 2.0 * half.z).max(0.01) };
                let v = [Vec3::new(-half.x, 0.0, -half.z * 0.2), Vec3::new(-half.x * 0.9, 0.0, half.z + far), Vec3::new(half.x * 0.9, 0.0, half.z + far), Vec3::new(half.x, 0.0, -half.z * 0.2)].map(|p| at + p + Vec3::Y * y * half.y);
                strap(&mut w.b, &v, Vec3::Y * 1.3, 0.4, k.wood);
                w.b.cube((v[3] * T).into(), [0.5, 1.6, 1.1], k.bare);
            }
            n += 1;
        }
        if only > 1 && !on && w.at(3) {
            let x = limbs.first().map_or(0.05, |_| 0.0);
            number(w, Affine3A::from_translation(Vec3::new(x, 0.0, 0.0)) * Affine3A::from_rotation_y(std::f32::consts::PI), 0.044);
        }
    }
    w.hangs = true;
}
/// Round the edge where a shell was cut open, which is as far back as it goes: a band of black iron, and zinc rivets in it.
fn banded(w: &mut Work, s: &Surf, broad: f32) {
    let k = w.k;
    let (_, hi) = boxed(s);
    let rim: Vec<Vec2> = s.pos.iter().filter(|p| p[2] > hi.z - 0.006).map(|p| Vec2::new(p[0], p[1])).collect();
    let mut v: Vec<Vec3> = vec![];
    for i in 0..28 {
        let a = i as f32 / 28.0 * std::f32::consts::TAU;
        let d = Vec2::new(a.sin(), a.cos());
        let Some(p) = rim.iter().copied().max_by(|p, q| p.dot(d).total_cmp(&q.dot(d))) else { return };
        let p = p.extend(hi.z - broad * 0.5 / T);
        if v.last().is_none_or(|q| (*q - p).length() > 0.012) { v.push(p) }
    }
    if v.len() < 3 { return }
    v.push(v[0]);
    let mid = v.iter().sum::<Vec3>() / v.len() as f32;
    strap(&mut w.b, &v, Vec3::Z * broad, 0.34, k.metal);
    for q in v.windows(2) {
        let long = (q[1] - q[0]).length();
        let n = (long / 0.050).ceil() as i32;
        for i in 0..n {
            let p = q[0].lerp(q[1], (i as f32 + 0.5) / n as f32);
            let p = p + (p - mid).normalize_or(Vec3::Y) * 0.0045;
            w.b.cube((p * T).into(), [0.30, 0.30, 0.34], k.bare);
        }
    }
}
/// For whoever never had a shell, but was a frame with things on it, the smiths beat one: so many staves out of her own sheet side by side over a last, bent back at the edges, and two hoops to hold them.
fn staves(w: &mut Work, l: &Limb, to: Affine3A, size: Vec3, n: i32) {
    let k = w.k;
    let t = shell::tints(l, &l.model().paint);
    let (own, second) = (paint(hex(t.shell), 0.05).grain(0.8).fall(0.2), paint(hex(t.second), 0.05).grain(0.8).fall(0.2));
    let half = size * 0.5;
    w.iron(to, |b| {
        for i in 0..n {
            let x = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let z = -half.z + size.z * (1.0 - (1.0 - x * x * 0.92).sqrt());
            let high = size.y * (1.0 - 0.16 * x * x) * T;
            b.turned([x * half.x * T, 0.0, z * T], [0.0, -x * 52.0, 0.0], |b| {
                b.cube([x * half.x * T, 0.0, z * T], [size.x / n as f32 * 1.10 * T / (1.0 - 0.38 * x * x), high, 0.42], if i == 0 || i == n - 1 { second } else { own });
                for y in [-0.36f32, 0.36] { b.cube([x * half.x * T, y * high, z * T - 0.26], [0.30, 0.30, 0.2], k.bare); }
            });
        }
        for y in [-0.30f32, 0.30] {
            let v: Vec<Vec3> = (0..=8).map(|i| { let x = i as f32 / 4.0 - 1.0; Vec3::new(x * half.x * 1.02, y * size.y, -half.z + size.z * (1.0 - (1.0 - x * x * 0.92).sqrt()) - 0.007) }).collect();
            strap(b, &v, Vec3::Y * 0.8, 0.25, k.metal);
        }
    });
}

/// A cap of leather with a shoulder over either ear and a ridge between them; and at the nape a slot of brass with two eyes in it, that look the other way. `shape` 1 is all of it but the cap, for
/// that is drawn with the head that wears it.
fn hindsight(w: &mut Work) {
    let k = w.k;
    let d = w.d.clone();
    let cap = d.shape == 0;
    let (r, h) = (HEAD, 0.205f32);
    if cap {
        // ---- the cap: rings that grow smaller, eight sides each
        let oval = |s: f32| ring(1.0).map(|p| [p[0] * r * s * T, p[1] * r * s * T]);
        for v in [(0.0f32, 1.0f32), (0.40, 0.99), (0.68, 0.92), (0.88, 0.76), (1.0, 0.50)].windows(2) {
            let (a, b) = (oval(v[0].1), oval(v[1].1));
            for i in 0..8 {
                let j = (i + 1) % 8;
                let (y0, y1) = (v[0].0 * h * T, v[1].0 * h * T);
                let inn = |p: [f32; 2]| [p[0] * 0.95, p[1] * 0.95];
                let (p, q, r, s) = (a[i], a[j], b[i], b[j]);
                let (pi, qi, ri, si) = (inn(p), inn(q), inn(r), inn(s));
                w.b.hull([[p[0], y0, p[1]], [q[0], y0, q[1]], [s[0], y1, s[1]], [r[0], y1, r[1]], [pi[0], y0, pi[1]], [qi[0], y0, qi[1]], [si[0], y1, si[1]], [ri[0], y1, ri[1]]], k.wood);
            }
        }
        w.b.post(&oval(0.52), h * 0.985 * T, h * 1.015 * T, k.wood);
        w.b.post(&oval(1.02), -0.5, 0.6, k.wrap);
    }
    if w.at(1) {
        // ---- the two shoulders, one over either ear, and an iron ridge from the one to the other
        for (i, l) in w.arms().iter().take(2).enumerate() {
            let s = if i == 0 { -1.0f32 } else { 1.0 };
            let q = loose_as(&Lump::from(**l), &Bent::default());
            // (the outside of the shoulder, outwards; and beaten, if it is that of somebody who was built to lift)
            let mut o = halved(&q.body, Vec3::Y * (q.hi.y - 0.27 * (q.hi.y - q.lo.y)), Vec3::NEG_Y);
            let (lo, hi) = boxed(&o);
            if o.idx.is_empty() { continue }
            let out = l.seat.side();
            o = halved(&o, Vec3::X * ((lo.x + hi.x) * 0.5 + out * (hi.x - lo.x) * 0.06), Vec3::X * -out);
            let (lo, hi) = boxed(&o);
            let g = Vec3::new(0.055 / (hi.x - lo.x).max(0.01), 0.185 / (hi.y - lo.y).max(0.02), 0.160 / (hi.z - lo.z).max(0.02));
            let from = Vec3::new(if out > 0.0 { lo.x } else { hi.x }, (lo.y + hi.y) * 0.5, (lo.z + hi.z) * 0.5);
            o.pos.iter_mut().for_each(|p| *p = ((Vec3::from(*p) - from) * g * Vec3::new(s * out, 1.0, 1.0) + Vec3::new(s * (r - 0.004), h * 0.12, 0.0)).into());
            o.nrm.iter_mut().for_each(|n| *n = (Vec3::from(*n) * Vec3::new(s * out, 1.0, 1.0)).into());
            if s * out < 0.0 { o.idx.chunks_exact_mut(3).for_each(|t| t.swap(1, 2)) }
            w.bits.push((o, q.atlas));
            for a in 0..6 { let a = a as f32 / 6.0 * std::f32::consts::TAU; w.b.cube([s * (r + 0.002) * T, (h * 0.12 + a.sin() * 0.094) * T, a.cos() * 0.082 * T], [0.9, 0.7, 0.7], k.bare); }
        }
        for i in 0..9 {
            let a = |i: usize| { let a = (i as f32 / 9.0 - 0.5) * 2.7; [a.sin() * (r + 0.010) * T, (h * 0.10 + a.cos() * (h * 0.98)) * T, 0.0] };
            w.b.rod(a(i), a(i + 1), 1.5, false, k.metal);
        }
    }
    if w.at(2) {
        // ---- the slot, and both eyes in it
        let (y, z) = (h * 0.22, r);
        w.b.cube([0.0, y * T, (z + 0.004) * T], [0.200 * T, 0.096 * T, 1.8], k.metal);
        w.b.cube([0.0, y * T, (z + 0.018) * T], [0.166 * T, 0.062 * T, 1.7], look::PITCH);
        for s in [-1.0f32, 1.0] {
            let m = Affine3A::from_translation(Vec3::new(s * 0.040, y, z + 0.026)) * Affine3A::from_rotation_y(std::f32::consts::PI);
            w.iron(m, |b| eye(b, &d, 0.029, 0.45, 0.3));
        }
        for s in [-1.0f32, 1.0] { w.b.cube([0.0, (y + s * 0.038) * T, (z + 0.040) * T], [0.200 * T, 1.0, 2.2], k.metal); w.b.cube([0.0, (y + s * 0.0265) * T, (z + 0.076) * T], [0.186 * T, 0.32, 0.4], k.trim); }
        for s in [-1.0f32, 1.0] { w.b.cube([s * 0.092 * T, y * T, (z + 0.034) * T], [1.0, 0.076 * T, 1.7], k.metal); }
    }
    if w.at(3) {
        beads(w, 0..11, 0.0125, |i| { let a = (i as f32 - 5.0) * 0.17; Vec3::new(a.sin() * (r + 0.016), -0.010 + h * 0.60, a.cos() * (r + 0.016)) });
        number(w, Affine3A::from_translation(Vec3::new(0.0, h * 0.22 - 0.075, r + 0.016)), 0.085);
        // two straps, and no more than that: it shuts round nobody
        if cap { for s in [-1.0f32, 1.0] { w.b.cube([s * r * 0.95 * T, -0.055 * T, 0.02 * T], [0.6, 0.12 * T, 2.0], k.wood); } }
    }
    // (one's hand is in it when it is carried; and nought is the middle of the rim)
    w.hangs = true;
}
/// How far it is from the middle of a head to the inside of a cap, metres: as heads are here.
const HEAD: f32 = 0.222;

/// By which joint somebody has a piece of plate on them, or the helm, and how: from its own metres (that is, from where it is taken hold of) to the texels of that joint. `size` is how large it is.
/// The pieces, by the shape they are drawn in: of a back 4; of shins 5 and 6, of forearms 7 and 8, the left one first; and of the helm 1.
pub fn worn_at(d: &Drawn, size: Vec3, s: &crate::body::shape::Shape, rest: &Rest) -> Option<(B, Affine3A)> {
    let big = |x: f32, y: f32, z: f32| Affine3A::from_scale(Vec3::new(x, y, z) * PX);
    let put = |x: f32, y: f32, z: f32| Affine3A::from_translation(Vec3::new(x, y, z));
    let size = size.max(Vec3::splat(0.02));
    Some(match (d.kind, d.shape) {
        ("hindsight", _) => {
            let k = (s.head_w * 0.5 + 1.8) / (HEAD * PX);
            (B::Head, put(0.0, s.chin + s.head_h * 0.50 - rest.at(B::Head).y, -rest.at(B::Head).z) * big(k, (s.head_h * 0.56) / (0.205 * PX), k))
        }
        ("shellback", 4) => {
            let row = |r: f32| s.torso(r);
            let deep = [2.0, 4.0, 6.0, 8.0, 10.0].map(|r| row(r).hf).into_iter().fold(0.0, f32::max);
            let wide = [2.0, 5.0, 8.0].map(|r| row(r).hw).into_iter().fold(0.0, f32::max);
            let k = ((wide * 2.0 + 1.6) / (size.x * PX)).clamp(0.45, 1.5);
            let high = ((row(0.6).y - row(12.0).y) / (size.y * PX)).clamp(0.5, 1.5);
            // its outside a hand's breadth before the chest, for there is a coat of leather in between, and its edges round the sides
            let front = -(deep + 2.6) + size.z * 0.5 * PX * k;
            (B::Chest, put(0.0, (row(0.6).y + row(12.0).y) * 0.5 - rest.at(B::Chest).y, front) * big(k, high, k))
        }
        ("shellback", 5 | 6) => {
            let side = if d.shape == 5 { -1.0 } else { 1.0 };
            let shin = B::leg(side)[1];
            let (a, b, m) = (s.leg(side, 14.0), s.leg(side, 23.5), s.leg(side, 18.0));
            let k = ((m.hw * 2.0 + 1.2) / (size.x * PX)).clamp(0.4, 1.6);
            let high = ((a.y - b.y) / (size.y * PX)).clamp(0.4, 1.6);
            (shin, put(m.cx - rest.at(shin).x, (a.y + b.y) * 0.5 - rest.at(shin).y, -(m.hf.max(a.hf) + 2.1) + size.z * 0.5 * PX * k) * big(k, high, k))
        }
        ("shellback", 7 | 8) => {
            let side = if d.shape == 7 { -1.0 } else { 1.0 };
            let farm = B::arm(side)[2];
            let (a, b, m) = (s.arm(side, 11.0), s.arm(side, 18.5), s.arm(side, 14.0));
            let k = ((m.hf * 2.0 + 1.2) / (size.x * PX)).clamp(0.35, 1.6);
            let high = ((a.y - b.y) / (size.y * PX)).clamp(0.4, 1.6);
            (farm, put(side * (m.hw + 1.0 - size.z * 0.5 * PX * k), (a.y + b.y) * 0.5 - rest.at(farm).y, 0.0) * Affine3A::from_rotation_y(-side * std::f32::consts::FRAC_PI_2) * big(k, high, k))
        }
        _ => return None,
    })
}

/// How one of them lies when it has been put down: turned like that in its own space, and then its lowest point is so far below its middle, metres. What has a foot stands on it; whatever is long
/// lies on its side; plates lie on their inside.
pub fn laid_down(kind: &str, lo: Vec3, hi: Vec3) -> (Quat, f32) {
    let down = match kind {
        "lantern" | "stitch" | "lodestar" | "valuer" | "hindsight" => Quat::IDENTITY,
        "shellback" => Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        // (flat, and not on edge)
        _ => if hi.x - lo.x <= hi.z - lo.z { Quat::from_rotation_z(std::f32::consts::FRAC_PI_2) } else { Quat::from_rotation_x(std::f32::consts::FRAC_PI_2) },
    };
    let low = (0..8).map(|i| (down * Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z })).y).fold(f32::MAX, f32::min);
    (down, low)
}

/// A shell, when everything loose has been had off it: the five machines behind the Intake have seen to that before anybody comes to the great works. No board, no lamp, no crate, no cone: what is left is what somebody
/// is made of, with the holes where those things sat (`stripped`), and with what can be seen on it of those who had it in their hands since: strokes of a rasp, chalk, and a seam where it was closed again (`marked`).
pub mod husk {
    use super::shell;
    use crate::body::mesh::Surf;
    use crate::color::{Canvas, Rgb};
    use crate::rng::hash01;
    use glam::{Mat3, Vec2, Vec3};

    /// The pieces of a mesh that hang together, each by its triangles.
    pub fn islands(s: &Surf) -> Vec<Vec<usize>> {
        let mut known: rustc_hash::FxHashMap<[i32; 3], usize> = Default::default();
        // (a corner stands there once for every way it looks: they are one all the same)
        let at: Vec<usize> = s.pos.iter().map(|p| { let n = known.len(); *known.entry(p.map(|v| (v * 8000.0).round() as i32)).or_insert(n) }).collect();
        let mut up: Vec<usize> = (0..known.len()).collect();
        fn root(up: &mut [usize], mut i: usize) -> usize {
            while up[i] != i {
                up[i] = up[up[i]];
                i = up[i];
            }
            i
        }
        for t in s.idx.chunks_exact(3) {
            for k in 1..3 {
                let (a, b) = (root(&mut up, at[t[0] as usize]), root(&mut up, at[t[k] as usize]));
                up[a] = b;
            }
        }
        let mut v: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
        for (i, t) in s.idx.chunks_exact(3).enumerate() { v.entry(root(&mut up, at[t[0] as usize])).or_default().push(i) }
        v.into_values().collect()
    }
    /// Where something sat: the middle of it on the shell, which way is out there, and how broad it was, metres.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Gone {
        pub at: Vec3,
        pub out: Vec3,
        pub wide: f32,
    }
    /// How far something may stand off the shell of a trunk and still be a part of it, metres: a lid, a seam, a row of slots. Of a limb it is so much of how thick that is, for there are pistons and hoses there, and they are what moves it.
    const FLUSH: f32 = 0.014;
    const HOSE: f32 = 0.45;

    /// How a shell stands round a line: at so many heights, and there in sixteen directions, how far off it is.
    struct Round {
        from: Vec3,
        along: Vec3,
        side: Vec3,
        other: Vec3,
        lo: f32,
        hi: f32,
        far: Vec<[f32; 16]>,
    }
    impl Round {
        /// how high a point is, how far off the line, and in which of the sixteen directions
        fn of(&self, p: Vec3) -> (f32, f32, usize) {
            let y = (p - self.from).dot(self.along);
            let r = p - self.from - self.along * y;
            (y, r.length(), ((r.dot(self.side).atan2(r.dot(self.other)) / std::f32::consts::TAU + 1.0) * 16.0) as usize % 16)
        }
        /// How far a point stands off it: over nought it is outside. What is higher than the shell goes, or lower, is held against the end of it.
        fn off(&self, p: Vec3) -> f32 {
            let (y, r, k) = self.of(p);
            let n = self.far.len();
            let i = (((y - self.lo) / (self.hi - self.lo).max(1e-3) * n as f32) as i32).clamp(0, n as i32 - 1) as usize;
            r - self.far[i][k]
        }
    }
    /// Points all over a triangle, no two of them further apart than that.
    fn all_over(q: [Vec3; 3], apart: f32, mut f: impl FnMut(Vec3)) {
        let m = ((q[1] - q[0]).length().max((q[2] - q[0]).length()).max((q[2] - q[1]).length()) / apart).ceil().clamp(1.0, 40.0) as i32;
        for a in 0..=m {
            for b in 0..=m - a {
                f(q[0] + (q[1] - q[0]) * (a as f32 / m as f32) + (q[2] - q[0]) * (b as f32 / m as f32));
            }
        }
    }

    /// Points along its three sides, and no two of them further apart than that.
    fn along_it(q: [Vec3; 3], apart: f32, mut f: impl FnMut(Vec3)) {
        for k in 0..3 {
            let d = q[(k + 1) % 3] - q[k];
            let m = (d.length() / apart).ceil().clamp(1.0, 40.0) as i32;
            for i in 0..m { f(q[k] + d * (i as f32 / m as f32)) }
        }
    }

    /// A shell without all that is only fastened to it, and where that was. What the shell is, is what goes round the line from the one of those two points to the other: of several about the same stretch the largest; for a ring or a vest over
    /// it is smaller, and so is whatever is inside. Of each triangle that is left it says whether that is shell. Nothing, where there is nothing of that sort: there are those who are a frame with things on it.
    fn stripped(s: &Surf, from: Vec3, to: Vec3, limb: bool) -> Option<(Surf, Vec<Gone>, Vec<bool>)> {
        let along = (to - from).normalize_or(Vec3::Y);
        let long = (to - from).length().max(0.01);
        let side = along.any_orthonormal_vector();
        let mut line = Round { from, along, side, other: along.cross(side), lo: 0.0, hi: long, far: vec![] };
        let corner = |t: usize| [0, 1, 2].map(|k| Vec3::from(s.pos[s.idx[t * 3 + k] as usize]));
        // ---- of each piece: from where to where it goes along the line, how far off it lies, and whether it goes round it
        struct Piece { of: Vec<usize>, lo: f32, hi: f32, far: f32, area: f32, round: bool }
        let mut v: Vec<Piece> = islands(s).into_iter().map(|of| {
            let (mut lo, mut hi, mut far, mut area) = (f32::MAX, f32::MIN, 0.0, 0.0);
            let mut round = 0u16;
            for t in &of {
                let q = corner(*t);
                let a = (q[1] - q[0]).cross(q[2] - q[0]).length() * 0.5;
                area += a;
                far += a * line.of((q[0] + q[1] + q[2]) / 3.0).1;
                along_it(q, 0.015, |p| { let (y, r, k) = line.of(p); (lo, hi) = (lo.min(y), hi.max(y)); if r > 0.003 { round |= 1 << k } });
            }
            Piece { of, lo, hi, far: far / area.max(1e-9), area, round: round.count_ones() >= 14 }
        }).collect();
        v.sort_by(|a, b| b.area.total_cmp(&a.area));
        // ---- the largest that goes round, and whatever else does so where that one does not
        let mut shell: Vec<usize> = vec![];
        for (i, p) in v.iter().enumerate().filter(|q| q.1.round && q.1.hi > -0.04 && q.1.lo < long + 0.04) {
            let own = (p.hi - p.lo).max(1e-3);
            let there: f32 = shell.iter().map(|j| (v[*j].hi.min(p.hi) - v[*j].lo.max(p.lo)).max(0.0)).sum();
            if there < 0.4 * own && p.area > 0.02 * v[0].area { shell.push(i) }
        }
        let (lo, hi) = shell.iter().fold((f32::MAX, f32::MIN), |a, i| (a.0.min(v[*i].lo), a.1.max(v[*i].hi)));
        if shell.iter().map(|i| v[*i].hi - v[*i].lo).sum::<f32>() < 0.30 * long { return None }
        // ---- how far off the line it is, all round and all along
        let n = (((hi - lo) / 0.016).ceil() as usize).clamp(4, 80);
        (line.lo, line.hi, line.far) = (lo, hi, vec![[0.0; 16]; n]);
        let mut on: Vec<(Vec3, Vec3)> = vec![];
        for t in shell.iter().flat_map(|i| &v[*i].of) {
            let out = Vec3::from(s.nrm[s.idx[t * 3] as usize]);
            all_over(corner(*t), 0.020, |p| {
                let (y, r, k) = line.of(p);
                let i = (((y - lo) / (hi - lo).max(1e-3) * n as f32) as i32).clamp(0, n as i32 - 1) as usize;
                line.far[i][k] = line.far[i][k].max(r);
                on.push((p, out));
            });
        }
        for i in 0..n { for k in 0..16 { if line.far[i][k] == 0.0 {
            // (a gap in it: as far as what is next to it)
            line.far[i][k] = (1..16).flat_map(|d| [(i, (k + d) % 16), (i, (k + 16 - d) % 16), (i.saturating_sub(d), k), ((i + d).min(n - 1), k)]).map(|q| line.far[q.0][q.1]).find(|r| *r > 0.0).unwrap_or(0.0);
        } } }
        let mut keep: Vec<usize> = vec![];
        let mut gone: Vec<Gone> = vec![];
        let thick = |y: f32| line.far[(((y - lo) / (hi - lo).max(1e-3) * n as f32) as i32).clamp(0, n as i32 - 1) as usize].iter().sum::<f32>() / 16.0;
        let flush = if limb { (thick((lo + hi) * 0.5) * HOSE).max(0.012) } else { FLUSH };
        for (i, p) in v.iter().enumerate() {
            if shell.contains(&i) { keep.extend(&p.of); continue }
            let (mut most, mut least, mut low, mut top) = (f32::MIN, f32::MAX, Vec3::MAX, Vec3::MIN);
            for t in &p.of { all_over(corner(*t), 0.02, |q| { (most, least) = (most.max(line.off(q)), least.min(line.of(q).1)); (low, top) = (low.min(q), top.max(q)) }) }
            // (what goes round the line close by is a cuff; and a joint is where the shell comes to its end, and is in the middle of it)
            let mid = (p.lo + p.hi) * 0.5;
            let cuff = p.round && p.far < thick(mid) + flush * 1.4;
            let joint = limb && (mid < lo + 0.10 * (hi - lo) || mid > hi - 0.10 * (hi - lo)) && least < 0.6 * thick(mid);
            if most <= flush || cuff || joint { keep.extend(&p.of); continue }
            let mid = (low + top) * 0.5;
            let near = on.iter().map(|q| ((q.0 - mid).length_squared(), *q)).min_by(|a, b| a.0.total_cmp(&b.0));
            let mut size = (top - low).to_array();
            size.sort_by(f32::total_cmp);
            if let Some((_, q)) = near.filter(|q| q.0.sqrt() < size[2] * 0.5 + 0.04) { gone.push(Gone { at: q.0, out: q.1, wide: size[1].clamp(0.012, 0.06) }) }
        }
        gone.sort_by(|a, b| b.wide.total_cmp(&a.wide));
        // (two that sat in the same place have left one hole)
        let mut holes: Vec<Gone> = vec![];
        for g in gone { if holes.len() < 7 && holes.iter().all(|h| (h.at - g.at).length() > 0.035) { holes.push(g) } }
        keep.sort_unstable();
        let mut own = vec![false; s.idx.len() / 3];
        shell.iter().flat_map(|i| &v[*i].of).for_each(|t| own[*t] = true);
        Some((only(s, &keep), holes, keep.iter().map(|t| own[*t]).collect()))
    }
    /// The same for an arm or a leg, stretch by stretch: each of those is a bone, and goes from there to there. What hangs on any other bone, a hand or a foot, stays as it is; and so do pistons, hoses and joints.
    pub fn of_a_limb(s: &Surf, v: &[(u8, Vec3, Vec3)]) -> (Surf, Vec<Gone>) {
        let bone = |t: usize| { let i = s.idx[t * 3] as usize; let k = (0..4).max_by(|a, b| s.wgt[i][*a].total_cmp(&s.wgt[i][*b])).unwrap_or(0); s.bone[i][k] };
        let mut own: Vec<Vec<usize>> = vec![vec![]; v.len()];
        let mut rest: Vec<usize> = vec![];
        for p in islands(s) {
            // (whatever has most of it on one bone goes with that)
            let of: Vec<usize> = v.iter().map(|q| p.iter().filter(|t| bone(**t) == q.0).count()).collect();
            match of.iter().enumerate().max_by_key(|q| *q.1).filter(|q| *q.1 * 2 > p.len()) { Some((i, _)) => own[i].extend(p), None => rest.extend(p) }
        }
        rest.sort_unstable();
        let mut out = only(s, &rest);
        // (of a hand whatever is a good part of it is the hand)
        let area = |s: &Surf, t: usize| { let q = [0, 1, 2].map(|k| Vec3::from(s.pos[s.idx[t * 3 + k] as usize])); (q[1] - q[0]).cross(q[2] - q[0]).length() };
        let all: f32 = (0..rest.len()).map(|t| area(&out, t)).sum();
        let mut firm = vec![false; rest.len()];
        for p in islands(&out) { if p.iter().map(|t| area(&out, *t)).sum::<f32>() > 0.06 * all { p.iter().for_each(|t| firm[*t] = true) } }
        let mut holes = vec![];
        for (q, mut tris) in v.iter().zip(own) {
            tris.sort_unstable();
            let own = only(s, &tris);
            let n = tris.len();
            let (a, h, shell) = stripped(&own, q.1, q.2, true).unwrap_or((own, vec![], vec![true; n]));
            firm.extend(shell);
            let base = out.pos.len() as u32;
            out.pos.extend(a.pos);
            out.nrm.extend(a.nrm);
            out.uv.extend(a.uv);
            out.col.extend(a.col);
            out.wgt.extend(a.wgt);
            out.bone.extend(a.bone);
            out.idx.extend(a.idx.iter().map(|i| i + base));
            holes.extend(h);
        }
        (in_one_piece(&out, &firm), holes)
    }
    /// A shell of somebody's trunk, or of a stretch of a limb, for a plate: nothing stays on it.
    pub fn bare(s: &Surf, from: Vec3, to: Vec3) -> Option<(Surf, Vec<Gone>)> {
        stripped(s, from, to, false).map(|(s, holes, shell)| (in_one_piece(&s, &shell), holes))
    }
    /// Without what hangs in the air, now that what it was fastened to is gone: whatever does not touch anything that touches what is firm, at a finger's breadth.
    fn in_one_piece(s: &Surf, firm: &[bool]) -> Surf {
        const CELL: f32 = 0.010;
        let corner = |t: usize| [0, 1, 2].map(|k| Vec3::from(s.pos[s.idx[t * 3 + k] as usize]));
        let (held, loose): (Vec<Vec<usize>>, Vec<Vec<usize>>) = islands(s).into_iter().partition(|of| of.iter().any(|t| firm[*t]));
        if loose.is_empty() { return s.clone() }
        let cell = |p: Vec3| (p / CELL).floor().as_ivec3();
        // ---- where each of those is of which one does not know yet whether it hangs on anything
        let mut there: rustc_hash::FxHashMap<glam::IVec3, Vec<usize>> = Default::default();
        let mut on: Vec<Vec<glam::IVec3>> = vec![vec![]; loose.len()];
        let mut rooms: Vec<(Vec3, Vec3)> = vec![];
        for (i, of) in loose.iter().enumerate() {
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            for t in of {
                all_over(corner(*t), CELL, |p| {
                    (lo, hi) = (lo.min(p), hi.max(p));
                    let e = there.entry(cell(p)).or_default();
                    if !e.contains(&i) { e.push(i); on[i].push(cell(p)) }
                });
            }
            rooms.push((lo - 2.0 * CELL, hi + 2.0 * CELL));
        }
        let round = |c: glam::IVec3, f: &mut dyn FnMut(usize)| for x in -1..=1 { for y in -1..=1 { for z in -1..=1 { there.get(&(c + glam::IVec3::new(x, y, z))).into_iter().flatten().for_each(|j| f(*j)) } } };
        // ---- what is firm holds whatever is near it, and that whatever is near that
        let (mut found, mut todo) = (vec![false; loose.len()], vec![]);
        let mut seen: rustc_hash::FxHashSet<glam::IVec3> = Default::default();
        for t in held.iter().flatten() {
            let q = corner(*t);
            let (lo, hi) = (q[0].min(q[1]).min(q[2]), q[0].max(q[1]).max(q[2]));
            if !rooms.iter().any(|r| r.0.cmple(hi).all() && r.1.cmpge(lo).all()) { continue }
            all_over(q, CELL, |p| if seen.insert(cell(p)) { round(cell(p), &mut |j| if !std::mem::replace(&mut found[j], true) { todo.push(j) }) });
        }
        while let Some(i) = todo.pop() {
            for c in &on[i] { round(*c, &mut |j| if !std::mem::replace(&mut found[j], true) { todo.push(j) }) }
        }
        let mut keep: Vec<usize> = held.into_iter().flatten().chain(loose.into_iter().enumerate().filter(|q| found[q.0]).flat_map(|q| q.1)).collect();
        keep.sort_unstable();
        only(s, &keep)
    }
    /// Does it keep anything off, seen from out there? How much of the box round it there is something in: one does not make a plate out of three shelves.
    pub fn covers(s: &Surf, out: Vec3) -> f32 {
        let (x, y) = { let x = out.any_orthonormal_vector(); (x, out.cross(x)) };
        let flat = |i: u32| { let p = Vec3::from(s.pos[i as usize]); Vec2::new(p.dot(x), p.dot(y)) };
        let (lo, hi) = s.idx.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), i| (a.min(flat(*i)), b.max(flat(*i))));
        const N: usize = 24;
        let mut there = [[false; N]; N];
        let cell = (hi - lo).max(Vec2::splat(1e-4)) / N as f32;
        for t in s.idx.chunks_exact(3).filter(|t| Vec3::from(s.nrm[t[0] as usize]).dot(out) > 0.05) {
            let q = [flat(t[0]), flat(t[1]), flat(t[2])];
            all_over(q.map(|p| p.extend(0.0)), cell.min_element(), |p| {
                let k = ((p.truncate() - lo) / cell).as_ivec2().clamp(glam::IVec2::ZERO, glam::IVec2::splat(N as i32 - 1));
                there[k.y as usize][k.x as usize] = true;
            });
        }
        there.iter().flatten().filter(|t| **t).count() as f32 / (N * N) as f32
    }
    /// So many triangles of a mesh and no others, with no corner that none of them has.
    pub fn only(s: &Surf, keep: &[usize]) -> Surf {
        let mut out = Surf::default();
        let mut to = vec![u32::MAX; s.pos.len()];
        for i in keep.iter().flat_map(|t| [s.idx[t * 3], s.idx[t * 3 + 1], s.idx[t * 3 + 2]]) {
            let i = i as usize;
            if to[i] == u32::MAX {
                to[i] = out.pos.len() as u32;
                out.pos.push(s.pos[i]);
                out.nrm.push(s.nrm[i]);
                out.uv.push(s.uv[i]);
                out.col.push(s.col[i]);
                out.wgt.push(s.wgt[i]);
                out.bone.push(s.bone[i]);
            }
            out.idx.push(to[i]);
        }
        out
    }

    /// How much finer a piece is painted than whoever it was a part of: what is painted on a shell comes in points of a centimetre and a half, and nobody writes with a piece of chalk as broad as that.
    const FINER: i32 = 3;
    /// A painting of its own for a piece that was cut out of a larger one: as much of it as is used.
    fn own_painting(s: &mut Surf, c: &Canvas) -> Canvas {
        let size = Vec2::new(c.w as f32, c.h as f32);
        let (lo, hi) = s.idx.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), i| { let p = Vec2::from(s.uv[*i as usize]) * size; (a.min(p), b.max(p)) });
        if s.idx.is_empty() { return Canvas::new(1, 1) }
        let (x, y) = ((lo.x + 0.02).floor().max(0.0) as i32, (lo.y + 0.02).floor().max(0.0) as i32);
        let (w, h) = (((hi.x - 0.02).ceil() as i32 - x).clamp(1, c.w), ((hi.y - 0.02).ceil() as i32 - y).clamp(1, c.h));
        let mut o = Canvas::new(w * FINER, h * FINER);
        for v in 0..h * FINER { for u in 0..w * FINER { o.put(u, v, c.get((x + u / FINER).min(c.w - 1), (y + v / FINER).min(c.h - 1))) } }
        let (at, own) = (Vec2::new(x as f32, y as f32), Vec2::new(w as f32, h as f32));
        s.uv.iter_mut().for_each(|p| *p = ((Vec2::from(*p) * size - at) / own).into());
        o
    }

    /// Every point of the paint on a mesh, in turn: where in the round it is, and which way is out there. What comes back is laid over it, as much of it as its last number says.
    pub fn over(s: &Surf, c: &mut Canvas, mut f: impl FnMut(Vec3, Vec3) -> Option<(Rgb, f32)>) {
        let (w, h) = (c.w as f32, c.h as f32);
        let mut done = vec![false; (c.w * c.h) as usize];
        for t in s.idx.chunks_exact(3) {
            let uv = [0, 1, 2].map(|i| { let u = s.uv[t[i] as usize]; Vec2::new(u[0] * w, u[1] * h) });
            let p = [0, 1, 2].map(|i| Vec3::from(s.pos[t[i] as usize]));
            let n = Vec3::from(s.nrm[t[0] as usize]);
            let area = (uv[1] - uv[0]).perp_dot(uv[2] - uv[0]);
            if area.abs() < 1e-6 { continue }
            let (lo, hi) = (uv[0].min(uv[1]).min(uv[2]), uv[0].max(uv[1]).max(uv[2]));
            for y in (lo.y.floor() as i32).max(0)..(hi.y.ceil() as i32).min(c.h) {
                for x in (lo.x.floor() as i32).max(0)..(hi.x.ceil() as i32).min(c.w) {
                    let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let k = [(uv[1] - q).perp_dot(uv[2] - q), (uv[2] - q).perp_dot(uv[0] - q), (uv[0] - q).perp_dot(uv[1] - q)].map(|v| v / area);
                    if k.iter().any(|v| *v < -0.02) { continue }
                    let i = (y * c.w + x) as usize;
                    if std::mem::replace(&mut done[i], true) { continue }
                    let was = c.get(x, y);
                    // (a hole is a hole, and what shines shines)
                    if was[3] != 255 { continue }
                    if let Some((ink, much)) = f(p[0] * k[0] + p[1] * k[1] + p[2] * k[2], n) {
                        let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * much.clamp(0.0, 1.0)) as u8;
                        c.put(x, y, [mix(was[0], ink.0), mix(was[1], ink.1), mix(was[2], ink.2), 255]);
                    }
                }
            }
        }
    }

    /// What has been written on a shell, and where: seen from out there, with that way up.
    #[derive(Clone, Debug)]
    pub struct Chalk {
        pub text: String,
        pub at: Vec3,
        pub out: Vec3,
        pub up: Vec3,
        /// how high a letter is, metres
        pub high: f32,
    }
    /// What is to be seen on it of those who had it in their hands: strokes of a rasp here and there, some chalk, and, where it was opened, the seam by which it was closed. The line goes through the middle of it; the seam runs
    /// along that on the side `seam` looks to. What comes back is its own painting, and it is laid out for that.
    pub fn marked(s: &mut Surf, c: &Canvas, seed: u64, from: Vec3, to: Vec3, seam: Option<Vec3>, chalk: &[Chalk]) -> Canvas {
        let mut own = own_painting(s, c);
        let die = |k: i64| hash01(seed, &[0x4A5C, k]);
        let along = (to - from).normalize_or(Vec3::Y);
        let long = (to - from).length().max(0.01);
        let side = along.any_orthonormal_vector();
        let other = along.cross(side);
        // a bout of the rasp: so many strokes side by side, as long as a finger, all of them the same way
        let bouts: Vec<(Vec3, Vec3, Vec3, f32, i32)> = (0..5).map(|i| {
            let a = die(i * 7) * std::f32::consts::TAU;
            let out = side * a.cos() + other * a.sin();
            let slant = (die(i * 7 + 1) - 0.5) * 2.4;
            let way = (along * slant.cos() + along.cross(out) * slant.sin()).normalize_or(along);
            (from + along * long * (0.08 + 0.84 * die(i * 7 + 2)), out, way, 0.018 + 0.030 * die(i * 7 + 3), 3 + (die(i * 7 + 4) * 4.0) as i32)
        }).collect();
        let pale = Rgb::hex(0xC9C7C2);
        let dark = Rgb::hex(0x1B1A1C);
        over(s, &mut own, |p, n| {
            // ---- chalk lies on top
            for t in chalk {
                if n.dot(t.out) < 0.55 { continue }
                let (r, d) = (t.up.cross(t.out), p - t.at);
                let q = t.high / 5.0;
                let wide = shell::long(&t.text);
                let (x, y) = ((d.dot(r) / q + wide as f32 * 0.5).floor() as i32, (2.5 - d.dot(t.up) / q).floor() as i32);
                if shell::written(&t.text, x, y) {
                    let grain = hash01(seed, &[(p.x * 900.0) as i64, (p.y * 900.0) as i64, (p.z * 900.0) as i64]);
                    return Some((Rgb::hex(0xE9E5DA), if grain < 0.16 { 0.25 } else { 0.86 }));
                }
            }
            let y = (p - from).dot(along);
            let r = p - from - along * y;
            // ---- the seam, and a stitch of weld every finger's breadth
            if let Some(way) = seam {
                let across = along.cross(way).normalize_or(side);
                let x = r.dot(across);
                if r.dot(way) > 0.0 && y > -0.01 && y < long + 0.01 {
                    if x.abs() < 0.0028 { return Some((dark, 0.85)) }
                    if x.abs() < 0.0085 && (y / 0.022).rem_euclid(1.0) < 0.30 { return Some((Rgb::hex(0x8F9498), 0.80)) }
                }
            }
            for (at, out, way, wide, n_) in &bouts {
                let d = p - *at;
                if n.dot(*out) < 0.45 || r.dot(*out) <= 0.0 { continue }
                let (x, l) = (d.dot(way.cross(*out)), d.dot(*way));
                let k = x / 0.0125;
                let i = k.floor();
                // (no two of them are quite as long)
                let own = wide * (0.62 + 0.38 * hash01(seed, &[i as i64, 0x77]));
                if l.abs() < own && k.abs() < *n_ as f32 * 0.5 && k - i < 0.44 && hash01(seed, &[i as i64, (l * 160.0) as i64]) > 0.10 {
                    return Some(if i as i32 % 3 == 0 { (dark, 0.50) } else { (pale, 0.60) });
                }
            }
            None
        });
        own
    }

    /// From the space of a hole in a shell to that of the shell: y goes out of it.
    pub fn at_a_hole(g: &Gone) -> glam::Affine3A {
        let x = g.out.any_orthonormal_vector();
        glam::Affine3A::from_mat3_translation(Mat3::from_cols(x, g.out, x.cross(g.out)), g.at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::droid::{book, Class};

    pub(crate) const HELD: [&str; 13] = ["lantern", "latchkey", "helve", "stitch", "stick", "brolly", "lodestar", "valuer", "backbone", "hindsight", "shellback", "sidearm", "longeye"];
    fn made_up(kind: &'static str, c: Class, m: u8) -> Drawn {
        let limb = |s: Seat| Limb::new(c, m, s, 7 + s as u32);
        let parts = match kind { "helve" | "latchkey" | "stitch" | "stick" | "brolly" | "sidearm" | "longeye" => vec![limb(Seat::ArmR)], _ => vec![limb(Seat::ArmL), limb(Seat::ArmR), limb(Seat::Torso), limb(Seat::LegL), limb(Seat::LegR)] };
        Drawn { kind, parts, head: Some(limb(Seat::Head)), pose: crate::life::wrought::pose_of(kind), no: 1234, plate: "Beatrix".into(), ..Drawn::default() }
    }

    /// Out of every model that has arms there comes a thing that one can have in one's hand: it is there, it is no larger than a person, it hangs together, and there is a place where one takes hold of
    /// it. (A third of all there are, another third for every sort of thing.)
    #[test]
    fn every_thing_can_be_made_of_every_model() {
        for (k, kind) in HELD.into_iter().enumerate() {
            let mut n = 0;
            for c in Class::ALL {
                for (i, m) in book::sold(c).filter(|(i, m)| m.arms && m.gear.legs() && (*i as usize + k) % 3 == 0) {
                    let q = shaped(&made_up(kind, c, i));
                    let l = &q.loose;
                    let size = l.hi - l.lo;
                    assert!(l.body.idx.len() / 3 > 40 && l.body.idx.len() / 3 < 7000, "{kind} of {}: {} triangles", m.id, l.body.idx.len() / 3);
                    assert!(size.min_element() > 0.01 && size.max_element() < 1.7, "{kind} of {}: {size:.2}", m.id);
                    assert!(l.atlas.w >= 128 && l.atlas.w <= 512 && l.atlas.h <= 512, "{kind} of {}: a painting of {} by {}", m.id, l.atlas.w, l.atlas.h);
                    assert!(l.body.pos.iter().flatten().chain(l.body.nrm.iter().flatten()).chain(l.body.uv.iter().flatten()).all(|v| v.is_finite()) && l.body.uv.iter().flatten().all(|v| (-0.001..=1.001).contains(v)), "{kind} of {}", m.id);
                    assert!(l.body.idx.iter().all(|i| (*i as usize) < l.body.pos.len()) && l.body.pos.len() == l.body.uv.len() && l.body.pos.len() == l.body.col.len());
                    let at = Vec3::from(q.hold.grip.translation);
                    assert!(at.cmpge(l.lo - 0.12).all() && at.cmple(l.hi + 0.12).all(), "{kind} of {}: held at {at:.2}, and it goes from {:.2} to {:.2}", m.id, l.lo, l.hi);
                    assert_eq!(q.hold.lamp.is_some(), kind == "lantern");
                    n += 1;
                }
            }
            assert!(n >= 25, "{kind}: {n}");
        }
    }

    /// Whoever comes to the great works has had everything loose off her by then: the shield is gone from the arm of whoever goes about with one, and where it sat there are holes. What is left hangs together, and when it is done
    /// once more nothing goes. China has nothing on it that would.
    #[test]
    fn nothing_is_on_it_that_was_only_fastened_to_her() {
        let of = |c: Class, m: u8| {
            let l = Lump::from(Limb::new(c, m, Seat::ArmR, 7));
            let q = loose_as(&l, &Bent::default());
            let rest = Rest::new(&Figure::lump(&l).shape());
            let [_, ua, fa, ha, ..] = B::arm(1.0);
            let at = |b: B| rest.at(b) / PX - q.mid;
            let v = [(ua.i() as u8, at(ua), at(fa)), (fa.i() as u8, at(fa), at(ha))];
            let (a, holes) = husk::of_a_limb(&q.body, &v);
            let (b, more) = husk::of_a_limb(&a, &v);
            assert!(a.idx.len() == b.idx.len() && more.is_empty(), "{c:?} {m}: something goes when it is done once more");
            assert!(a.idx.len() == q.body.idx.len() || !holes.is_empty(), "{c:?} {m}: it is gone, and nobody sees where it was");
            assert!(a.idx.len() * 2 > q.body.idx.len(), "{c:?} {m}: there is hardly anything left");
            (q.body.idx.len() - a.idx.len(), holes.len())
        };
        for c in Class::ALL {
            for (i, _) in book::sold(c).filter(|(i, m)| m.arms && i % 4 == 1) { of(c, i); }
        }
        let bulwark = book::sold(Class::Labor).find(|(_, m)| m.id == "bulwark").expect("whoever goes about with a shield").0;
        let (gone, holes) = of(Class::Labor, bulwark);
        assert!(gone > 300 && holes > 3, "{gone} {holes}");
        assert_eq!(of(Class::Nandroid, 0), (0, 0));
        // ---- and nobody makes a plate out of three shelves
        let flat = |s: &Surf| husk::covers(s, Vec3::Z);
        let shelf = |y: f32| [[-0.2, y, 0.0], [0.2, y, 0.0], [0.2, y + 0.01, 0.0], [-0.2, y + 0.01, 0.0]];
        let mut three = Surf::default();
        for y in [0.0f32, 0.15, 0.30] {
            let n = three.pos.len() as u32;
            for p in shelf(y) { three.pos.push(p); three.nrm.push([0.0, 0.0, 1.0]); three.uv.push([0.0; 2]); three.col.push([255; 4]); three.bone.push([0; 4]); three.wgt.push([1.0, 0.0, 0.0, 0.0]); }
            three.idx.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
        }
        assert!(flat(&three) < 0.3, "{}", flat(&three));
    }

    /// Two that come of two people are two things; the same one is the same whenever it is drawn; and while it is made there is more of it with every step.
    #[test]
    fn it_is_the_same_one_every_time_and_grows_while_it_is_made() {
        let (a, b) = (made_up("lantern", Class::Fembot, 0), made_up("lantern", Class::Fembot, 1));
        assert!(a.key() != b.key() && a.key() == a.clone().key() && a.key() != Drawn { set: 0, ..a.clone() }.key() && a.key() != Drawn { beads: 0x3FF, ..a.clone() }.key());
        let (p, q) = (shape(&a), shape(&a));
        assert!(p.body.pos == q.body.pos && p.atlas.px == q.atlas.px);
        let mut last = 0;
        for step in [0, 1, 2, 3, 4, 5, WHOLE] {
            let n = shape(&Drawn { step, ..a.clone() }).body.idx.len();
            assert!(n >= last, "step {step}: {n} and {last} before");
            last = n;
        }
        assert_eq!(last, p.body.idx.len());
    }

    /// Whoever leans on one has its end on the ground, small or tall and however their arm swings, and the other end in their hand; what hangs, hangs, and what is up is up, whichever way the hand is turned.
    #[test]
    fn a_stick_stands_on_the_ground_and_a_lamp_hangs() {
        let fists = [(7.0, 21.0, 0.0), (8.0, 23.5, -6.0), (9.0, 27.0, 5.0), (-8.0, 24.0, 2.0)].map(|(x, y, z)| Affine3A::from_rotation_translation(Quat::from_rotation_x(0.4) * Quat::from_rotation_z(0.2), Vec3::new(x, y, z)));
        for c in Class::ALL {
            let Some((i, _)) = book::sold(c).find(|(_, m)| m.arms && m.gear.legs()) else { continue };
            for (kind, set) in [("stick", 1), ("brolly", 1), ("brolly", 2), ("lantern", 2)] {
                let q = shaped(&Drawn { set, ..made_up(kind, c, i) });
                assert_eq!((q.hold.foot.is_some(), q.hold.hangs), (set == 1, set == 2), "{kind}");
                for fist in fists {
                    let m = in_fist(&fist, &q.hold);
                    let at = Vec3::from(fist.translation) / PX;
                    assert!((m.transform_point3(q.hold.grip.translation.into()) - at).length() < 1e-3, "{kind} of {c:?} is not in the hand");
                    match q.hold.foot {
                        Some(p) => assert!(m.transform_point3(p).y.abs() < 0.07, "{kind} of {c:?} ends at {:.2} for a hand at {:.2}", m.transform_point3(p).y, at.y),
                        None => assert!((Vec3::from(m.matrix3.y_axis) - Vec3::Y).length() < 1e-4, "{kind} of {c:?} is not upright"),
                    }
                }
            }
        }
    }

    /// It lies on the ground, and not in it.
    #[test]
    fn it_lies_on_what_it_is_put_on() {
        for kind in HELD {
            let l = shape(&made_up(kind, Class::Basic, 3));
            let (turn, low) = laid_down(kind, l.lo, l.hi);
            let least = l.body.pos.iter().map(|p| (turn * Vec3::from(*p)).y).fold(f32::MAX, f32::min);
            assert!((least - low).abs() < 0.02, "{kind}: {least} and {low}");
        }
    }
}
