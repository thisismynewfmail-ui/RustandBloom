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
    let up = |m: &Affine3A, y: f32| *m * Affine3A::from_translation(Vec3::Y * y);
    let (s, end) = match share {
        Share::All => (q.body, up(&at[0], 0.0)),
        Share::Lower => { let e = up(&at[FARM], 0.0); (clipped(&q.body, &e, 0.0), e) }
        Share::Hand(k) => { let e = up(&Affine3A { translation: at[HAND].translation, ..at[FARM] }, hand * k); (clipped(&q.body, &e, 0.0), e) }
    };
    // how thick it is where it was cut, and at the wrist
    let about = |m: &Affine3A, lo: f32, hi: f32| { let i = m.inverse(); s.pos.iter().map(|p| i.transform_point3((*p).into())).filter(|p| p.y > lo && p.y < hi).map(|p| p.x.hypot(p.z)).fold(0.0, f32::max) };
    let r = match about(&end, -0.02, 0.004) { v if v > 0.004 => v, _ => 0.04 };
    let palm = at[HAND].inverse();
    let thick = s.pos.iter().map(|p| palm.transform_point3((*p).into())).filter(|p| p.y < -hand * 0.10 && p.y > -hand * 0.45 && p.z > -hand * 0.22).map(|p| p.x.abs()).fold(0.0, f32::max).clamp(0.006, 0.09);
    Bit { s, atlas: q.atlas, at, side, hand, thick, end, r: r.clamp(0.012, 0.16) }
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
/// The eight materials of a thing: the iron with something of the shell in it, brass (or steel), leather, cord in the colour of the hair, the second coat, and the light behind an eye.
fn look_of(d: &Drawn) -> Look {
    let l = d.parts.first().or(d.head.as_ref());
    let t = l.map(|l| shell::tints(l, &l.model().paint));
    let (own, second, trim) = t.map_or((0x8A8478, 0x4A4C52, 0xB08A4A), |t| (hex(t.shell), hex(t.second), hex(t.trim)));
    Look {
        metal: look::IRON.stained(own, 0.26),
        dark: look::PITCH,
        trim: if d.steel { look::STEEL } else { look::BRASS },
        wood: look::LEATHER.toned(0.72, 0.8),
        wrap: look::CORD.stained(d.hair, 0.88),
        blade: look::STEEL.stained(trim, 0.10),
        accent: paint(second, 0.22),
        glow: paint(blend(d.iris, 0xFFF4DC, 0.45), 0.4).glow(0.85),
        bare: look::STEEL,
        ..BARE
    }
    .sorted()
}

/// Whatever is on the bench while a thing is put together.
struct Work<'a> {
    d: &'a Drawn,
    b: Bench,
    bits: Vec<(Surf, Canvas)>,
    /// where the root joint of the first limb is; and what a hand closes on, y towards the thumb and -z where the knuckles are
    root: Option<Affine3A>,
    grip: Affine3A,
    /// where it shines from, and how far as a share of what it can
    lamp: Option<Vec3>,
    k: Look,
}
impl<'a> Work<'a> {
    fn new(d: &'a Drawn) -> Work<'a> {
        let k = look_of(d);
        Work { d, b: Bench::new(k, Dice::new(hash(d.no as u64, &[0x17A6]))), bits: vec![], root: None, grip: Affine3A::IDENTITY, lamp: None, k }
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
        self.bits.push((s, q.atlas.clone()));
        self.root.get_or_insert(to * q.at[0]);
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
    let (r, h) = (r * T + 0.35, high * T);
    b.post(&ring(r + 0.25), -h, 0.0, k.trim).draw(F::Round, |t, _| { for v in 0..t.h { t.lift(0, v, -1); } });
    b.post(&ring(r + 0.75), -0.9, 0.35, k.trim);
    b.post(&ring(r - 0.5), 0.3, 0.8, k.metal);
    b.post(&ring((r * 0.28).max(0.45)), 0.8, 1.3, k.blade);
}
/// The number, and under it what is on the plate: small, on a plate of its own, where one's thumb comes to lie. `at` is the middle of it, x along the writing, y up, and it looks to z. `wide` metres.
fn number(w: &mut Work, at: Affine3A, wide: f32) {
    let k = w.k;
    let no = if w.d.no == 0 { "0000".to_string() } else { format!("{:04}", w.d.no % 10_000) };
    let name: String = w.d.plate.to_uppercase().chars().filter(|c| c.is_ascii_alphanumeric() || *c == ' ').take(12).collect();
    let across = shell::long(&no).max(shell::long(&name)) + 4;
    let down = if name.is_empty() { 9 } else { 15 };
    let mut rows: Vec<String> = vec![];
    for y in 0..down {
        rows.push((0..across).map(|x| {
            let rim = x == 0 || y == 0 || x == across - 1 || y == down - 1;
            let first = shell::written(&no, x - (across - shell::long(&no)) / 2, y - 2);
            let second = !name.is_empty() && shell::written(&name, x - (across - shell::long(&name)) / 2, y - 8);
            if rim { 'b' } else if first || second { 'g' } else { 'e' }
        }).collect());
    }
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    let q = wide * T / across as f32;
    w.iron(at, |b| {
        b.cube([0.0, 0.0, -0.3], [wide * T + 0.4, down as f32 * q + 0.4, 0.5], k.trim);
        b.plate_at([-wide * T * 0.5, down as f32 * q * 0.5, 0.0], [q, 0.0, 0.0], [0.0, -q, 0.0], &rows, k.trim);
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
    let s = (size * T).max(0.6);
    for p in v.windows(2) {
        if (p[0].0 - p[1].0).length() < 14.0 { w.b.rod(p[0].0.into(), p[1].0.into(), 0.28, false, k.blade); }
    }
    for (p, lit, c) in v {
        w.b.cube(p.into(), [s, s, s], if lit { paint(c, 0.4).glow(0.9) } else { look::GREEN_GLASS.toned(0.5, 0.2) });
    }
}
/// An eye, looking to -z out of a socket of brass: the white of it, the iris with its flecks, and how wide it is open. `r` metres.
fn eye(b: &mut Bench, d: &Drawn, r: f32, wide: f32, lit: f32) {
    let r = r * T;
    let white = paint(0xE8E2D6, 0.6);
    let n = ((r * 5.0) as i32).max(9) | 1;
    let seed = d.no as u64 ^ (d.iris as u64) << 20;
    // the ball
    b.post(&ring(r * 0.80), -r * 0.80, r * 0.80, white);
    b.oct([0.0, 0.0], r * 0.92, r * 0.62, -r * 0.62, white);
    b.oct([0.0, 0.0], r * 0.66, -r * 0.6, -r * 0.88, white);
    let mid = (n - 1) as f32 * 0.5;
    let mut t = Tile::blank(n, n, white);
    for v in 0..n {
        for u in 0..n {
            let (x, y) = ((u as f32 - mid) / mid, (v as f32 - mid) / mid);
            let q = x.hypot(y);
            let a = (y.atan2(x) * 12.0 / std::f32::consts::TAU).floor() as i64;
            let c = if q < 0.28 + 0.24 * wide { [10, 9, 12, 255] } else if q < 0.94 {
                // (darker at the rim, lighter where the light falls in; and the flecks it always had)
                let f = hash01(seed, &[a, (q * 5.0) as i64]);
                let k = if q > 0.80 { 0.55 } else { 0.86 + 0.42 * f - 0.25 * y };
                let c = tone(d.iris, k, 1.05);
                let c = if f > 0.82 { blend(c, 0xF0D890, 0.4) } else { c };
                [(c >> 16) as u8, (c >> 8) as u8, c as u8, if lit > 0.0 { 254 - (lit * 126.0) as u8 } else { 255 }]
            } else if q < 1.06 { [40, 34, 34, 255] } else { HOLE };
            t.put(u, v, if q < 0.28 + 0.24 * wide && x < -0.06 && x > -0.36 && y < -0.06 && y > -0.36 { [240, 244, 250, 255] } else { c });
        }
    }
    let q = r * 1.36 / n as f32;
    b.sheet_at([-r * 0.68, r * 0.68, -r * 0.90], [q, 0.0, 0.0], [0.0, -q, 0.0], t);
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
    /// what a fist closes on: y towards the thumb, -z where the knuckles are
    pub grip: Affine3A,
    pub lamp: Option<Vec3>,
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
        _ => lantern(&mut w),
    }
    let Work { b, mut bits, root, grip, lamp, .. } = w;
    if !b.faces.is_empty() { bits.push(off_the_bench(b)) }
    let (mut body, atlas) = gathered(bits);
    let (mut lo, mut hi) = body.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
    if body.pos.is_empty() { (lo, hi) = (Vec3::splat(-0.05), Vec3::splat(0.05)) }
    let mid = (lo + hi) * 0.5;
    body.pos.iter_mut().for_each(|p| *p = (Vec3::from(*p) - mid).into());
    let off = |m: Affine3A| Affine3A { translation: m.translation - glam::Vec3A::from(mid), ..m };
    Shaped { loose: Loose { body, face: Surf::default(), atlas, mien: Canvas::filled(1, 1, Rgb::BLACK), lo: lo - mid, hi: hi - mid, mid, root: off(root.unwrap_or(Affine3A::IDENTITY)) }, grip: off(grip), lamp: lamp.map(|p| p - mid) }
}
pub fn shape(d: &Drawn) -> Loose {
    shaped(d).loose
}

// ------------------------------------------------------------------ what each of them is

/// Two hands heel to heel, as one shelters a match, and between them in a glass two eyes; the light comes from behind them.
fn lantern(w: &mut Work) {
    let arms = w.arms();
    let bend = |l: &Limb, w: &Work| { let mut p = w.bend(l); p[2] = [82, 58, 35][w.d.set.min(2) as usize]; p };
    let q: Vec<Bit> = arms.iter().take(2).map(|l| bit(l, bend(l, w), Share::Hand(0.34))).collect();
    let hand = q.iter().map(|q| q.hand).fold(0.0, f32::max).max(0.09);
    let k = hand / 0.134;
    let l = w.k;
    // ---- the hands: palm to palm, a glass apart, and leaning a little outward
    let (glass, thick) = (0.030 * k, q.iter().map(|q| q.thick).fold(0.0, f32::max).max(0.008));
    let (foot, wrist) = (-0.30 * k.max(0.8), -0.30 * k.max(0.8) + 0.062 * k);
    for (i, q) in q.iter().enumerate() {
        let s = if i == 0 && arms.len() > 1 { -1.0 } else { 1.0 };
        let lean = 9.0f32.to_radians();
        let at = Vec3::new(s * (glass * 0.72 + thick), wrist + if i == 0 { 0.006 * k } else { 0.0 }, 0.006 * k * -s);
        let to = laid(q, at, Vec3::new(s * lean.sin(), lean.cos(), 0.0), Vec3::new(-s, 0.0, 0.0));
        let to = so_that(q, HAND, to);
        w.limb(q, to);
        if w.at(3) {
            let r = q.r;
            w.iron(to * q.end, |b| collar(b, &l, r, 0.022 * k));
        }
    }
    let mid = wrist + 0.046 * k;
    // ---- the glass, and what is in it
    if w.at(1) {
        let (r, lo, hi) = (glass * T, (wrist - 0.006 * k) * T, (wrist + 0.090 * k) * T);
        w.b.post(&ring(r + 0.4), lo - 1.0, lo + 0.4, l.trim);
        w.b.post(&ring(r + 0.3), hi, hi + 1.0, l.trim);
        // (glass is what one sees through, and here and there a streak of light on it)
        w.b.post(&ring(r), lo, hi, look::CLEAR_GLASS).draw(F::Round, |t, d| {
            let at = d.below(5) as i32;
            for v in 0..t.h { for u in 0..t.w { if (u + v + at).rem_euclid(9) > 0 || v == 0 { t.put(u, v, HOLE) } } }
        });
        for i in 0..4 {
            let a = i as f32 * std::f32::consts::FRAC_PI_2 + 0.785;
            let (x, z) = (a.cos() * r * 1.02, a.sin() * r * 1.02);
            w.b.cube([x, (lo + hi) * 0.5, z], [0.5, hi - lo, 0.5], l.trim);
        }
        let lit = if !w.d.awake { 0.0 } else { [0.10, 0.6, 1.0][w.d.set.min(2) as usize] };
        let gap = glass * 0.46;
        let d = w.d.clone();
        for s in [-1.0f32, 1.0] {
            w.iron(Affine3A::from_translation(Vec3::new(s * gap, mid, -glass * 0.30)), |b| eye(b, &d, glass * 0.44, if lit > 0.5 { 0.15 } else { 0.8 }, lit * 0.35));
        }
        // the light itself, behind them
        let glow = if lit > 0.0 { l.glow } else { look::PITCH };
        w.b.post(&ring(r * 0.56), (mid - glass * 0.95) * T, (mid + glass * 1.0) * T, glow);
        w.b.post(&ring(r * 0.30), (mid + glass * 1.0) * T, hi, l.dark);
        w.lamp = Some(Vec3::new(0.0, mid, 0.0));
    }
    // ---- a brass foot, and a strap that goes over the backs of both
    if w.at(2) {
        let y = foot * T;
        w.b.post(&ring(0.046 * k * T), y, y + 0.9, l.trim);
        w.b.post(&ring(0.036 * k * T), y + 0.9, y + 1.7, l.metal);
        w.b.post(&ring(0.024 * k * T), y + 1.7, (wrist - 0.010 * k) * T, l.dark);
        let (x, top) = ((glass * 0.72 + thick * 2.0 + 0.016 * k + 0.036 * k) * T, (wrist + 0.176 * k) * T);
        for s in [-1.0f32, 1.0] {
            w.b.rod([s * 0.034 * k * T, y + 1.2, 0.0], [s * x, y + 3.6 * k, 0.0], 0.7, false, l.metal);
            w.b.rod([s * x, y + 3.6 * k, 0.0], [s * x, top, 0.0], 0.7, false, l.metal);
            w.b.rod([s * x, top, 0.0], [s * 0.020 * T, -0.6, 0.0], 0.7, false, l.metal);
            w.b.cube([s * x, top, 0.0], [1.2, 1.2, 1.2], l.trim);
        }
        w.b.cube([0.0, 0.0, 0.0], [0.070 * T, 1.3, 1.5], l.wood).draw(F::All, |t, _| for u in (1..t.w).step_by(3) { for v in 0..t.h { t.lift(u, v, -1) } });
    }
    // ---- eleven days, round the wrists
    if w.at(4) {
        let r = 0.036 * k + thick * 0.4;
        let y = wrist - 0.016 * k;
        beads(w, 0..11, 0.0085 * k, |i| { let a = -std::f32::consts::FRAC_PI_2 + (i as f32 - 5.0) * 0.36; Vec3::new(a.cos() * (r + thick), y, a.sin() * r * 0.92) });
    }
    if w.at(5) {
        number(w, Affine3A::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI) * Quat::from_rotation_x(-0.5), Vec3::new(0.0, foot + 0.026 * k, -0.045 * k)), 0.052 * k);
    }
    // (it hangs from the fist, and the fist goes from behind to in front)
    w.grip = Affine3A::from_mat3_translation(Mat3::from_cols(Vec3::X, Vec3::NEG_Z, Vec3::Y), Vec3::ZERO);
}

/// How thick a limb is about one of its joints, metres: between so far under it and so far over it.
fn girth(q: &Bit, joint: usize, lo: f32, hi: f32) -> f32 {
    let i = q.at[joint].inverse();
    q.s.pos.iter().map(|p| i.transform_point3((*p).into())).filter(|p| p.y > lo && p.y < hi && p.x.hypot(p.z) < 0.17).map(|p| p.x.hypot(p.z)).fold(0.0, f32::max).clamp(0.012, 0.15)
}
/// The middle of what a hand closes on, in the space of the limb.
fn palm_of(q: &Bit) -> Vec3 {
    q.at[HAND].transform_point3(Vec3::new(-q.side * (q.thick + 0.010), -q.hand * 0.40, 0.0))
}
/// A whole arm on end, its hand at the top: so bent at the elbow that from the shoulder to the palm there are no more than `most` metres. Straight as a rod between those two, and the palm side
/// of it looks to `palm`. Back come the limb, where it goes, and how long it is so.
fn upended(l: &Limb, mut bend: [i16; 4], most: f32, palm: Vec3) -> (Bit, Affine3A, f32) {
    let mut q = bit(l, bend, Share::All);
    let far = |q: &Bit| (palm_of(q) - Vec3::from(q.at[0].translation)).length();
    while far(&q) > most && bend[0] < 100 {
        bend[0] += 12;
        q = bit(l, bend, Share::All);
    }
    let (a, b) = (Vec3::from(q.at[0].translation), palm_of(&q));
    let long = (b - a).length();
    // the line from the shoulder to the palm is upright, and the inside of the forearm looks where it is to look
    let u = (b - a) / long;
    let side = { let v = q.at[FARM].transform_vector3(Vec3::X * -q.side); (v - u * v.dot(u)).normalize_or(u.any_orthonormal_vector()) };
    let own = Mat3::from_cols(side, u, side.cross(u));
    let p = { let v = palm - Vec3::Y * palm.y; v.normalize_or(Vec3::NEG_Z) };
    let want = Mat3::from_cols(p, Vec3::Y, p.cross(Vec3::Y));
    let m = want * own.transpose();
    let to = Affine3A::from_mat3_translation(m, -(m * b));
    (q, to, long)
}
/// Leather wound round a limb, from so far over its joint to so far under it.
fn grip_on(b: &mut Bench, k: &Look, r: f32, lo: f32, hi: f32) {
    b.post(&ring(r * T + 0.30), lo * T, hi * T, k.wood).draw(F::Round, |t, _| for u in 0..t.w { if u % 3 == 0 { for v in 0..t.h { t.lift(u, v, -1) } } });
    for y in [lo, hi] { b.post(&ring(r * T + 0.55), y * T - 0.35, y * T + 0.35, k.trim); }
}
/// A band round it, thin.
fn band(b: &mut Bench, m: Mat, r: f32, y: f32, high: f32) {
    b.post(&ring(r * T + 0.35), (y - high * 0.5) * T, (y + high * 0.5) * T, m);
}
/// A staple for every time it was mended.
fn staples(w: &mut Work, to: Affine3A, r: f32) {
    let k = w.k;
    for i in 0..w.d.mended.min(6) {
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
    let (q, to, long) = upended(l, p, HIGH - 0.09, Vec3::NEG_Z);
    let k = w.k;
    w.limb(&q, to);
    let r = girth(&q, 0, -0.05, 0.02);
    if w.at(1) {
        // the ball of the shoulder sits in a cup, and out of that goes as much iron as there is wanting to the ground
        let (x, z) = { let s = (to * q.at[0]).translation; (s.x, s.z) };
        let (top, foot) = (-long * T, -(HIGH - 0.018) * T);
        w.b.moved([x * T, 0.0, z * T], |b| {
            b.post(&ring(r * T * 0.92 + 0.3), top - 0.6, top + 1.6, k.trim);
            b.post(&ring(r * T * 0.62), top - 1.8, top - 0.6, k.metal);
            b.post(&ring(0.62), foot, top - 1.8, k.metal);
            b.post(&ring(0.95), foot + 1.4, foot + 2.4, k.trim);
        });
        w.b.moved([x * T, 0.0, z * T], |b| {
            b.post(&ring(1.05), foot - 0.7, foot + 0.8, look::RUBBER);
        });
    }
    if w.at(2) {
        let e = girth(&q, FARM, -0.03, 0.03);
        let at = to * q.at[FARM];
        w.iron(at, |b| band(b, k.trim, e, 0.0, 0.020));
        let r = girth(&q, HAND, 0.0, 0.03);
        w.iron(to * Affine3A { translation: q.at[HAND].translation, ..q.at[FARM] }, |b| band(b, k.trim, r, 0.018, 0.010));
        staples(w, to * q.at[FARM], e);
    }
    if w.at(3) {
        let r = girth(&q, FARM, 0.05, 0.12);
        let at = to * q.at[FARM] * Affine3A::from_translation(Vec3::new(0.0, 0.085, -r - 0.004)) * Affine3A::from_rotation_y(std::f32::consts::PI);
        number(w, at, 0.050);
    }
    // (one takes it by the hand)
    w.grip = Affine3A::from_mat3_translation(Mat3::from_cols(Vec3::X, Vec3::NEG_Z, Vec3::Y), Vec3::ZERO);
}

/// An arm, straight, with the fist shut round the iron. One holds it where it was thickest, and there is leather there.
fn helve(w: &mut Work) {
    let Some(l) = w.arms().first().copied() else { return };
    let q = bit(l, w.bend(l), Share::All);
    let k = w.k;
    // ---- on end, the palm to one side, so that what the fist holds goes from behind to in front
    let own = q.at[FARM];
    let r = girth(&q, 0, -0.16, -0.06);
    let held = Affine3A::from_translation(Vec3::ZERO);
    let to = {
        let x = laid(&q, Vec3::ZERO, Vec3::Y, Vec3::X * -q.side) * own.inverse();
        let mid = x.transform_point3(q.at[0].transform_point3(Vec3::Y * -0.11));
        Affine3A::from_translation(-mid) * x
    };
    w.limb(&q, to);
    let shoulder = to * q.at[0];
    if w.at(1) {
        w.iron(shoulder, |b| grip_on(b, &k, r, -0.17, -0.055));
        let c = girth(&q, 0, -0.03, 0.05);
        w.iron(shoulder, |b| {
            b.post(&ring(c * T * 0.86), 0.012 * T, 0.036 * T, k.trim);
            b.post(&ring(c * T * 0.5), 0.036 * T, 0.046 * T, k.metal);
        });
    }
    // ---- what the fist has hold of
    let fist = { let p = to.transform_point3(palm_of(&q)); Vec3::new(p.x, p.y, 0.0) + Vec3::Z * p.z };
    let big = (q.hand / 0.134).clamp(0.8, 1.7);
    if w.at(2) {
        w.iron(Affine3A::from_translation(fist), |b| {
            let g = 0.85 * big;
            match w_shape(k.dark, big) { (haft, s) => {
                b.cube([0.0, 0.0, 0.0], [g * 1.7, g * 1.7, 7.4 * s], haft);
                for z in [-3.9f32, 3.9] { b.cube([0.0, 0.0, z * s], [g * 2.4, g * 2.4, 0.9], k.trim); }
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
                    b.cube([0.0, 5.0 * s, 0.0], [3.6 * s, 1.0 * s, 1.3], k.trim);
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
        w.iron(to * Affine3A { translation: q.at[HAND].translation, ..q.at[FARM] }, |b| band(b, pale, r - 0.004, 0.030, 0.018));
        let e = girth(&q, FARM, -0.03, 0.03);
        w.iron(to * q.at[FARM], |b| band(b, k.trim, e, 0.0, 0.014));
        staples(w, to * q.at[FARM], e);
        let at = shoulder * Affine3A::from_translation(Vec3::new(0.0, -0.035, -girth(&q, 0, -0.055, -0.02) - 0.003)) * Affine3A::from_rotation_y(std::f32::consts::PI) * Affine3A::from_rotation_z(std::f32::consts::PI);
        number(w, at, 0.050);
    }
    w.grip = held;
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
        w.iron(to * q.end, |b| collar(b, &k, r, 0.018 * big));
        // ---- the ring one has it by
        let (c, o) = (-0.034 * big * T - 1.3, 0.030 * big * T);
        for i in 0..8 {
            let a = |i: i32| { let a = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_4; [0.0, c + a.cos() * o, a.sin() * o] };
            w.b.rod(a(i), a(i + 1), 1.05, true, k.metal);
        }
        w.b.cube([0.0, -1.5, 0.0], [1.6, 1.4, 1.6], k.trim);
    }
    if w.at(2) {
        // ---- the bits: iron plates let into the finger ends, their steps cut by the number
        let seed = w.d.no as u64;
        w.iron(to * q.at[FING], |b| {
            let (tip, wide) = (-h * 0.5 * T, h * 0.17 * T);
            for f in 0..4 {
                let z = (f as f32 - 1.5) * wide * 1.02;
                b.cube([0.0, tip - 0.1, z], [wide * 0.92, 0.9, wide * 0.92], k.trim);
                b.cube([0.0, tip - 1.6 * big, z], [0.42, 2.8 * big, wide * 0.62], k.blade);
                for s in 0..3 {
                    let n = hash01(seed, &[f, s]);
                    if n > 0.30 { b.cube([0.0, tip - (0.9 + s as f32 * 0.85) * big, z - wide * (0.36 + 0.14 * n)], [0.42, 0.62 * big, wide * 0.42 * n + 0.2], k.blade); }
                }
            }
        });
        w.iron(to * q.at[THUMB], |b| {
            let tip = -h * 0.30 * T;
            b.cube([0.0, tip, 0.0], [h * 0.17 * T, 0.8, h * 0.17 * T], k.trim);
            b.rod([0.0, tip, 0.0], [0.0, tip - 2.6 * big, 0.0], 0.42, true, k.blade);
            b.rod([0.0, tip - 2.6 * big, 0.0], [-0.7 * q.side, tip - 3.2 * big, 0.0], 0.36, true, k.blade);
        });
    }
    if w.at(3) {
        let r = girth(&q, HAND, 0.02, 0.06);
        let at = to * Affine3A { translation: q.at[HAND].translation, ..q.at[FARM] } * Affine3A::from_translation(Vec3::new(0.0, h * 0.34, -r - 0.004)) * Affine3A::from_rotation_y(std::f32::consts::PI) * Affine3A::from_rotation_z(std::f32::consts::PI);
        number(w, at, 0.046 * big);
        staples(w, to * q.end, r);
    }
    w.grip = Affine3A::from_translation(Vec3::new(0.0, 0.020, 0.0));
}

/// A hand on a foot of brass, a needle in the pinch of it, and at the wrist a reel.
fn stitch(w: &mut Work) {
    let Some(l) = w.arms().first().copied() else { return };
    let q = bit(l, w.bend(l), Share::Hand(0.42));
    let k = w.k;
    let (h, big) = (q.hand, (q.hand / 0.134).clamp(0.8, 1.8));
    let a = 38.0f32.to_radians();
    let x = laid(&q, Vec3::ZERO, Vec3::new(0.0, a.cos(), -a.sin()), Vec3::new(0.0, -a.sin(), -a.cos())) * q.at[FARM].inverse();
    let e = x.transform_point3(q.end.translation.into());
    let to = Affine3A::from_translation(Vec3::Y * 0.040 * big - e) * x;
    w.limb(&q, to);
    if w.at(1) {
        let r = q.r;
        w.iron(to * q.end, |b| collar(b, &k, r, 0.016 * big));
        // ---- the foot: a plate that stands on a table
        let s = big * T;
        w.b.post(&ring(0.044 * s), 0.0, 0.9, k.trim);
        w.b.post(&ring(0.036 * s), 0.9, 1.6, k.metal);
        w.b.cube([0.0, 0.5, -0.062 * s], [0.040 * s, 0.9, 0.060 * s], k.trim);
        w.b.rod([0.0, 1.2, 0.0], [0.0, 0.036 * s, 0.0], 1.5, true, k.metal);
    }
    let fing = to * q.at[FING];
    let thumb = to * q.at[THUMB];
    if w.at(2) {
        // ---- the needle, where fingers and thumb come together, and the thread of it
        let (a, b_) = (fing.transform_point3(Vec3::new(0.0, -h * 0.44, -h * 0.20)), thumb.transform_point3(Vec3::new(0.0, -h * 0.28, 0.0)));
        let p = (a + b_) * 0.5;
        let way = Vec3::new(0.0, -0.94, -0.34).normalize();
        let (up, down) = ((p - way * 0.022 * big) * T, (p + way * 0.052 * big) * T);
        w.b.rod(up.into(), down.into(), 0.42, true, k.blade);
        w.b.cube(up.into(), [0.62, 0.62, 0.62], k.blade);
        // a thimble
        w.iron(fing, |b| { b.post(&ring(h * 0.115 * T), -h * 0.52 * T, -h * 0.36 * T, k.trim).draw(F::Round, |t, _| for v in 0..t.h { for u in 0..t.w { if (u + v) % 2 == 0 { t.lift(u, v, -1) } } }); });
        // ---- the reel, on a pin at the wrist, and from there the thread
        let r = girth(&q, HAND, 0.01, 0.05);
        let reel = to * Affine3A { translation: q.at[HAND].translation, ..q.at[FARM] } * Affine3A::from_translation(Vec3::new(q.side * (r + 0.016 * big), 0.026 * big, 0.0));
        w.iron(reel, |b| {
            let s = big * T;
            b.post(&ring(0.011 * s), -0.013 * s, 0.013 * s, k.wrap);
            for y in [-0.015f32, 0.015] { b.post(&ring(0.015 * s), y * s - 0.35, y * s + 0.35, k.wood); }
            b.cube([-q.side * 0.012 * s, 0.0, 0.0], [0.020 * s, 0.6, 0.6], k.metal);
        });
        let from: Vec3 = reel.translation.into();
        w.b.rod((from * T).into(), up.into(), 0.24, false, k.wrap);
    }
    if w.at(3) {
        number(w, Affine3A::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI) * Quat::from_rotation_x(-1.05), Vec3::new(0.0, 0.026 * big, -0.066 * big)), 0.036 * big);
        staples(w, to * q.end, q.r);
    }
    w.grip = Affine3A::from_translation(Vec3::new(0.0, 0.05 * big, 0.0));
}

/// A hand for a handle, an iron stick, and somebody's coat, cut in eight.
fn brolly(w: &mut Work) {
    let Some(l) = w.arms().first().copied() else { return };
    let mut p = w.bend(l);
    let open = w.d.set == 2;
    if w.d.set == 1 { p[2] = 70 }
    let q = bit(l, p, Share::Hand(0.40));
    let k = w.k;
    let big = (q.hand / 0.134).clamp(0.8, 1.6);
    // ---- the forearm goes up into the stick; the hand comes out of it to behind, palm up
    let x = laid(&q, Vec3::ZERO, Vec3::NEG_Y, Vec3::Z) * q.at[FARM].inverse();
    let to = Affine3A::from_translation(-x.transform_point3(palm_of(&q))) * x;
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
            b.post(&ring(0.95), foot * T, foot * T + 1.6, k.trim);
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
                b.post(&ring(0.9), crown - 0.25 * T, crown - 0.215 * T, k.trim);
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
        let m = to * Affine3A { translation: q.at[HAND].translation, ..q.at[FARM] } * Affine3A::from_translation(Vec3::new(q.side * (r + 0.003), 0.024 * big, 0.0)) * Affine3A::from_rotation_y(q.side * std::f32::consts::FRAC_PI_2);
        number(w, m, 0.040 * big);
        staples(w, end, r);
    }
    w.grip = Affine3A::IDENTITY;
}

/// A case of brass that lies in a palm; in oil, for a needle, an eye; and round the rim, where others have the points, eleven days. `set` says which way the eye looks (0 to 7, an eighth of a
/// turn each) and how wide it is (0, 8, 16: a pin, as usual, wide).
fn lodestar(w: &mut Work) {
    let k = w.k;
    let r = 0.036 * T;
    let d = w.d.clone();
    w.b.post(&ring(r), -0.55, 0.45, k.trim);
    w.b.post(&ring(r * 0.86), -0.85, -0.55, k.metal);
    if w.at(1) {
        w.b.post(&ring(r * 0.90), 0.45, 0.60, look::PITCH);
        let (way, wide) = ((d.set % 8) as f32 * std::f32::consts::FRAC_PI_4, [0.0, 0.55, 1.0][(d.set / 8).min(2) as usize]);
        // the ball of it, up to its middle in oil
        w.b.post(&ring(r * 0.60), 0.50, 0.95, paint(0xE8E2D6, 0.6));
        w.b.post(&ring(r * 0.46), 0.95, 1.30, paint(0xE8E2D6, 0.6));
        let n = 17;
        let mut t = Tile::blank(n, n, paint(0xE8E2D6, 0.6));
        let (cx, cy) = (8.0 + way.sin() * 3.0, 8.0 - way.cos() * 3.0);
        for v in 0..n { for u in 0..n {
            let (x, y) = ((u as f32 - cx) / 5.2, (v as f32 - cy) / 5.2);
            let q = x.hypot(y);
            let a = (y.atan2(x) * 10.0 / std::f32::consts::TAU).floor() as i64;
            let pupil = 0.18 + 0.40 * wide;
            let c = if q < pupil { [10, 9, 12, 255] } else if q < 0.94 {
                let f = hash01(d.no as u64 ^ (d.iris as u64) << 20, &[a, (q * 5.0) as i64]);
                let c = tone(d.iris, if q > 0.80 { 0.55 } else { 0.86 + 0.42 * f }, 1.05);
                let c = if f > 0.82 { blend(c, 0xF0D890, 0.4) } else { c };
                [(c >> 16) as u8, (c >> 8) as u8, c as u8, if d.awake { 216 } else { 255 }]
            } else { HOLE };
            t.put(u, v, if q < 0.8 && (u as f32 - cx + 1.6).abs() < 0.9 && (v as f32 - cy + 1.6).abs() < 0.9 { [240, 244, 250, 255] } else { c });
        } }
        let q = r * 1.16 / n as f32;
        w.b.sheet_at([-r * 0.58, 1.36, -r * 0.58], [q, 0.0, 0.0], [0.0, 0.0, q], t);
    }
    if w.at(2) {
        beads(w, 0..11, 0.0052, |i| { let a = (i as f32 + 0.5) / 11.0 * std::f32::consts::TAU; Vec3::new(a.sin() * 0.0335, 0.0145, a.cos() * 0.0335) });
    }
    if w.at(3) {
        // ---- the lid, open, with the number inside
        w.b.turned([0.0, 0.5, r], [-68.0, 0.0, 0.0], |b| {
            b.moved([0.0, 0.0, 2.0 * r], |b| { b.post(&ring(r), 0.3, 0.95, k.trim); });
            b.cube([0.0, 0.45, r], [2.2, 0.8, 0.8], k.metal);
        });
        let m = Affine3A::from_translation(Vec3::new(0.0, 0.5 / T, r / T)) * Affine3A::from_rotation_x(-68.0f32.to_radians()) * Affine3A::from_translation(Vec3::new(0.0, 0.0125, r / T)) * Affine3A::from_rotation_x(-std::f32::consts::FRAC_PI_2) * Affine3A::from_translation(Vec3::ZERO);
        number(w, m, 0.044);
    }
    // (it lies in the palm, and looks up)
    w.grip = Affine3A::from_mat3_translation(Mat3::from_cols(Vec3::X, Vec3::NEG_Z, Vec3::Y), Vec3::ZERO);
}

/// One eye behind a slot of brass, on a strap; three wheels with figures; and along the strap the days.
fn valuer(w: &mut Work) {
    let k = w.k;
    let d = w.d.clone();
    let (x, z) = (0.026 * T, 0.018 * T);
    // the strap: round what would be a wrist, and buckled below
    let round = |a: f32, r: f32| [a.sin() * r * T, a.cos() * r * T - 0.030 * T, 0.0];
    for i in 0..12 {
        let a = |i: i32| 0.62 + (i as f32) / 12.0 * (std::f32::consts::TAU - 1.24);
        let (p, q) = (round(a(i), 0.036), round(a(i + 1), 0.036));
        let m = Vec3::from([(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5, 0.0]);
        let v = Vec3::from(q) - Vec3::from(p);
        w.b.cube_r(m.into(), [v.length() + 0.25, 0.45, 1.5], [0.0, 0.0, v.y.atan2(v.x).to_degrees()], k.wood);
    }
    w.b.cube([0.0, 0.30, 0.0], [2.0 * x, 1.1, 2.0 * z], k.trim);
    w.b.cube([0.0, 0.95, 0.0], [2.0 * x - 0.6, 0.5, 2.0 * z - 0.6], k.metal);
    if w.at(1) {
        let open = d.set > 0;
        w.iron(Affine3A::from_translation(Vec3::new(0.008, 0.026, 0.0)) * Affine3A::from_rotation_x(std::f32::consts::FRAC_PI_2), |b| eye(b, &d, 0.0105, 0.35, 0.3));
        // the slot it looks through, and the lid of it
        w.b.cube([0.008 * T, 1.55, -0.72], [1.3, 0.7, 0.5], k.trim);
        w.b.cube([0.008 * T, 1.55, 0.72], [1.3, 0.7, 0.5], k.trim);
        w.b.cube([0.008 * T, if open { 1.9 } else { 1.75 }, if open { 1.05 } else { 0.0 }], [1.35, 0.35, if open { 0.7 } else { 1.4 }], k.metal);
    }
    if w.at(2) {
        let v = [d.no / 100 % 10, d.no / 10 % 10, d.no % 10];
        for (i, n) in v.iter().enumerate() {
            let q = [-0.0195 + 0.0085 * i as f32, 0.0215, 0.0];
            let mut t = Tile::blank(5, 9, paint(0xE8E2D6, 0.3));
            for y in 0..9 { for u in 0..5 { t.put(u, y, if shell::written(&n.to_string(), u - 1, y - 2) { [22, 20, 22, 255] } else { [226, 218, 200, 255] }) } }
            w.b.cube([q[0] * T, 1.3, 0.0], [0.36, 0.6, 1.0], k.blade);
            w.b.sheet_at([q[0] * T - 0.17, 1.64, -0.46], [0.068, 0.0, 0.0], [0.0, 0.0, 0.104], t);
        }
        // eleven days along the strap
        beads(w, 0..11, 0.0050, |i| { let a = 0.75 + i as f32 / 10.0 * (std::f32::consts::TAU - 1.5); let p = round(a, 0.0405); Vec3::from(p) / T });
    }
    if w.at(3) {
        number(w, Affine3A::from_translation(Vec3::new(0.0, 0.006, z / T + 0.001)), 0.040);
    }
    w.grip = Affine3A::from_mat3_translation(Mat3::from_cols(Vec3::X, Vec3::NEG_Z, Vec3::Y), Vec3::NEG_Y * 0.03);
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
    w.b.post(&ring(1.15 * s), -9.4 * s, -8.6 * s, k.trim);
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
            w.b.rod(p.into(), to.into(), 0.42, false, look::COPPER);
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
