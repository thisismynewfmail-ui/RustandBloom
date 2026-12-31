//! A face: sixty-four texels each way on the flat front of a square head, eight to a square, and quiet.
//!
//! Two eyes set low and wide: each an upright block of colour, dark at the top and light at the foot, in a paler block of blue-white; over each of them one bold black bar that is lash, lid
//! and brow at once, longer than the eye, its outer end turned down. A light in the eye, and a heart in whoever is that way inclined. No nose; and no mouth, until there is something to do
//! with one. The rest is plain soft skin in the shade of the hair. That is all it takes: the bar comes down and she blinks, its ends in and he is angry, its ends out and somebody is sad.
//!
//! What stands still is the [`Features`], out of the genes; what moves is a `FaceState` (`body::face`), and that is what somebody feels, what they say, what they look at and what has been
//! done to them. The bar and the brow stand off the face as well, on bones of their own ([`raise`]): they go where the painted ones go.
//!
//! What has been done to an eye is seen in it for good: swollen shut and dark round it, or gone, sunk, and what has run from it dried on the cheek.

use super::dye::*;
use super::measure::{between, lerp, Measure};
use crate::body::face::{FaceLook, FaceState, Glint};
use crate::color::{Canvas, Rgb};
use crate::genome::Pheno;
use glam::{Affine3A, Quat, Vec3};

/// How large the picture is, each way.
pub const FACE: i32 = 64;

/// What is where in a face, in texels from its upper left corner (that is over their right eye), and how large.
#[derive(Clone, Debug, PartialEq)]
pub struct Features {
    /// an eye: how wide, how high, and how wide the coloured block in it is
    pub w: i32,
    pub h: f32,
    pub iris: i32,
    /// from the middle of the face to where an eye begins; its foot, and its top; and how much it slants
    pub gap: f32,
    pub foot: f32,
    pub top: f32,
    pub slant: f32,
    /// the bar over it: how thick, how far it goes out past the eye, how much of a lash stands up from it
    pub bar: f32,
    pub reach: f32,
    pub wing: f32,
    /// the brow: how thick, how arched, and whether one sees it when there is nothing on their mind
    pub brow: f32,
    pub arch: f32,
    pub brows: f32,
    /// the mouth: how low, how wide, how full
    pub mouth: f32,
    pub wide: f32,
    pub full: f32,
    /// the nose: how low its step is, and how much of one there is
    pub nose: f32,
    pub step: f32,
    pub cheek: f32,
    /// a man's (0) or a woman's or a child's (1); and how much of a child there is in it
    pub soft: f32,
    pub kid: f32,
    pub fem: f32,
    pub old: f32,
}

impl Features {
    pub fn of(p: &Pheno, m: &Measure) -> Features {
        let g = |z: f32| (z * 0.62).clamp(-1.5, 1.5);
        let kid = 1.0 - m.grow;
        let fem = if p.male { 0.0 } else { between(11.0, 18.0, m.age) };
        let soft = if p.male { between(0.0, 1.0, kid * 2.2) } else { 1.0 };
        let (size, round, lash) = (g((p.eye_w + p.eye_h) * 0.5), g(p.eye_w - p.eye_h) * 0.5, g(p.lash));
        let w = (lerp(14.0, 16.0, soft) + size * 1.3 + round * 0.7).clamp(11.0, 19.0).round();
        let h = (lerp(9.4, 13.4, soft) + size * 1.5 - round * 0.6 + kid * 0.8).clamp(7.0, 17.0);
        let foot = (55.2 - (1.0 - soft) * 2.6 + g(p.more.forehead) * 0.9 - kid * 0.4).clamp(50.0, 57.0);
        let brow = g(p.brow);
        let length = g(p.nose);
        Features {
            w: w as i32, h, iris: (lerp(7.0, 8.4, soft) + size * 0.7 + round * 0.9 + kid * 1.6).clamp(5.0, 12.0).round() as i32,
            gap: (8.6 + g(p.eye_gap) * 1.3 - (w - 16.0) * 0.35).clamp(6.0, 11.5), foot, top: foot - h, slant: (g(p.eye_tilt) * 1.5).clamp(-2.2, 2.2),
            bar: lerp(2.3, 4.6, soft) + lash * 0.9 * (0.3 + 0.7 * soft) - kid, reach: (lerp(1.2, 5.0, soft) + lash * 1.3 * soft - kid * 2.0).clamp(0.0, 8.0), wing: (fem * 1.05 + lash * 0.45 * fem - 0.1 + kid * 0.2).clamp(0.0, 1.6),
            brow: (lerp(3.3, 2.0, soft) + brow * 0.8).clamp(1.3, 5.0), arch: lerp(0.4, 0.9, soft) + g(p.brow_arch) * 0.8, brows: ((1.0 - soft) * 1.2 + if brow > 0.7 { 1.0 } else { 0.0 }).clamp(0.0, 1.0),
            mouth: (59.6 - (1.0 - soft) * 0.8 + g(p.more.chin) * 0.3).clamp(57.6, 60.4), wide: 1.0 + g(p.more.mouth) * 0.18 + (1.0 - soft) * 0.25, full: (g(p.lip) * 0.6 + fem * 0.1).clamp(0.0, 1.0),
            nose: (foot - 1.4 + length * 1.1).clamp(50.0, 57.0).round(), step: (length * 0.65 + (1.0 - soft) * 0.62 - 0.35).clamp(0.0, 1.0), cheek: g(p.cheek), soft, kid, fem, old: m.old,
        }
    }
    /// The middle of an eye, squares from the middle of the chin on the front of the head; `side` 0 their left, 1 their right.
    pub fn eye(&self, side: usize) -> Vec3 {
        Vec3::new(super::rings::way(side) * (self.gap + self.w as f32 * 0.5) / 8.0, 8.0 - (self.top + self.h * 0.5) / 8.0, -4.0)
    }
    /// Where the bar over it hangs, and the brow.
    pub fn lid(&self, side: usize) -> Vec3 {
        Vec3::new(self.eye(side).x, 8.0 - (self.top - self.bar * 0.5) / 8.0, -4.0)
    }
    pub fn brow(&self, side: usize) -> Vec3 {
        Vec3::new(self.eye(side).x, 8.0 - (self.top - self.bar - 5.0) / 8.0, -4.0)
    }
}

const WARM: Tint = tint(240.0, 104.0, 112.0);

/// A state, as this face takes it.
struct Says {
    open: [f32; 2],
    low: [f32; 2],
    tilt: [f32; 2],
    arc: [bool; 2],
    screwed: [bool; 2],
    /// how high each brow, and how its inner end is turned: up in worry, down in anger
    high: [f32; 2],
    turn: [f32; 2],
    dead: bool,
    ruined: [bool; 2],
    swollen: [bool; 2],
}
impl Says {
    fn of(s: &FaceState) -> Says {
        let both = |f: &dyn Fn(usize) -> f32| [f(0), f(1)];
        let glad = s.smile > 0.55;
        Says {
            open: both(&|i| if s.lid[i] < 0.12 { 0.0 } else { s.lid[i] * 0.94 }),
            low: both(&|i| s.squint[i] * 0.45),
            // (a lid that is wide open hangs level, whatever the brow over it does)
            tilt: both(&|i| if s.furrow[i] > 0.0 { s.furrow[i] * 1.1 } else { s.furrow[i] * (1.75 - s.lid[i]).clamp(0.0, 1.0) }),
            arc: [0, 1].map(|i| glad && s.squint[i] > 0.4 && (0.05..0.55).contains(&s.lid[i])),
            screwed: [0, 1].map(|i| !glad && s.squint[i] > 0.72 && s.lid[i] < 0.42),
            high: s.brow.map(|b| b * 1.35),
            turn: s.furrow.map(|f| -f * 1.5),
            dead: s.glint == Glint::None,
            ruined: s.ruined.map(|r| r > 0.5),
            swollen: s.bruise.map(|b| b > 0.62),
        }
    }
    fn shut(&self, i: usize) -> bool {
        self.open[i] < 0.2 || self.arc[i] || self.screwed[i]
    }
}

/// Where the bar over an eye and the brow over that are to hang just now, for their bones: from how they hang when nothing is the matter, in squares of the head. `side` 0 their left, 1 their
/// right (a state counts the other way about, as one sees a face). One that is not to be seen is as good as nothing.
fn hung(f: &Features, q: &Says, side: usize) -> [Affine3A; 2] {
    let i = 1 - side;
    let to = super::rings::way(side);
    let gone = Affine3A::from_scale(Vec3::splat(1e-3));
    let at = |y: f32, base: f32, turn: f32, tall: f32| Affine3A::from_scale_rotation_translation(Vec3::new(1.0, tall, 1.0), Quat::from_rotation_z(turn), Vec3::new(0.0, (base - y) / 8.0, 0.0));
    let base = f.top - f.bar * 0.5;
    let lid = if q.ruined[i] || q.swollen[i] {
        at(f.top + f.h * 0.56, base, 0.0, 0.5)
    } else if q.arc[i] || q.screwed[i] {
        gone
    } else if q.shut(i) {
        at(f.top + f.h * 0.66, base, 0.0, (f.bar * 0.74).max(2.0) / f.bar)
    } else {
        let tilt = -q.tilt[i] * 2.3 - f.slant * 0.7;
        at(f.top + drop(f, q.open[i]) - f.bar * 0.5, base, -to * tilt / f.w as f32, 1.0)
    };
    let on = f.brows.max(says(q, i));
    let brow = if on > 0.45 {
        let (n, y0, slope) = brow_at(f, q, i);
        at(y0 - f.brow * 0.5 + 0.5 - f.arch * 0.4, f.top - f.bar - 5.0, to * slope / n as f32, 1.0)
    } else {
        gone
    };
    [lid, brow]
}
/// How far a lid has come down, texels.
fn drop(f: &Features, open: f32) -> f32 {
    (1.0 - open.min(1.0)) * f.h * 0.88 - if open > 1.02 { (open - 1.0) * 10.0 } else { 0.0 }
}
/// How much a brow has to say.
fn says(q: &Says, i: usize) -> f32 {
    ((q.turn[i].abs() + q.high[i].abs() * 0.5 + (q.high[0] - q.high[1]).abs() * 0.35) * 1.2 - 0.62).clamp(0.0, 1.0)
}
fn brow_at(f: &Features, q: &Says, i: usize) -> (i32, f32, f32) {
    let n = (f.w as f32 * if f.soft > 0.5 { 0.66 } else { 1.04 }).round() as i32;
    (n, f.top - f.bar - lerp(2.6, 4.6, f.soft) - q.high[i] * 2.8 + ((1.0 - q.open[i]) * 2.0).clamp(0.0, 2.4), q.turn[i] * 4.6)
}
/// The four bones of a face, from the frame of the head: their left bar, their right one, their left brow, their right one (`B::LidL` ..). In squares, for whoever turns it into texels.
pub fn raise(f: &Features, s: &FaceState) -> [Affine3A; 4] {
    let q = Says::of(s);
    let (l, r) = (hung(f, &q, 0), hung(f, &q, 1));
    [l[0], r[0], l[1], r[1]]
}

struct Page { c: Canvas }
impl Page {
    fn set(&mut self, x: i32, y: i32, c: Tint) {
        if (0..FACE).contains(&x) && (0..FACE).contains(&y) { self.c.put(x, y, rgb(c).a(255)); }
    }
    fn get(&self, x: i32, y: i32) -> Tint {
        let p = self.c.get(x.clamp(0, FACE - 1), y.clamp(0, FACE - 1));
        tint(p[0] as f32, p[1] as f32, p[2] as f32)
    }
    fn lay(&mut self, x: f32, y: f32, c: Tint, a: f32) {
        let (x, y) = (x.floor() as i32, y.floor() as i32);
        if a >= 1.0 { self.set(x, y, c) } else if a > 0.0 { let q = self.get(x, y); self.set(x, y, mix(q, c, a)) }
    }
    fn lit(&mut self, x: f32, y: f32, k: f32) {
        let (x, y) = (x.floor() as i32, y.floor() as i32);
        let q = self.get(x, y);
        self.set(x, y, ramp(q, k));
    }
    fn oval(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, mut f: impl FnMut(&mut Page, i32, i32, f32)) {
        for y in (cy - ry).floor() as i32..=(cy + ry).floor() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).floor() as i32 {
                let r = ((x as f32 + 0.5 - cx) / rx).hypot((y as f32 + 0.5 - cy) / ry);
                if r < 1.0 { f(self, x, y, r) }
            }
        }
    }
    fn dot(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Tint, a: f32) {
        self.oval(cx, cy, rx, ry, |p, x, y, _| p.lay(x as f32, y as f32, c, a));
    }
}

/// How a shaven or a grown beard shows on the skin itself. (What stands off it is hair: `locks`.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Shadow { #[default] None, Stubble, Moustache, Goatee, Chops, Full }

/// Whatever is painted on a face for a feast, a war or a god (`token`).
pub type Paint = fn(&mut dyn FnMut(f32, f32, Tint, f32), &Features, Tint);

/// All there is to a face that somebody was born with, besides its colours: what is where in it, where the hair begins over it, and what is painted on it.
#[derive(Clone, Debug)]
pub struct Visage {
    pub f: Features,
    pub edge: Option<super::locks::Edge>,
    pub shade: Shadow,
    pub paint: Vec<(Paint, Tint)>,
}

/// All of a face that does not move: painted once for each colour that health gives it.
fn still(look: &FaceLook, v: &Visage, st: &FaceState) -> Page {
    let f = &v.f;
    let mut p = Page { c: Canvas::new(FACE, FACE) };
    let n = (look.seed % 9973) as i32 + 7;
    let mut s = of(look.skin);
    s = mix(s, tint(220.0, 214.0, 207.0), st.pallor * 0.55);
    s = mix(s, tint(185.0, 187.0, 208.0), st.cyanosis * 0.35);
    s = mix(s, tint(224.0, 195.0, 106.0), st.jaundice * 0.35);
    let rose = mix(ramp(s, -0.24), tint(204.0, 118.0, 126.0), 0.34 * (1.0 - 0.7 * st.pallor));
    let warm = mix(s, tint(240.0, 104.0, 104.0), 0.55);
    let step = |v: f32, q: f32| (v / q).round() * q;
    // plain: a few flat tones in soft patches, greyer in the hair's shade, a little rosy low down
    for y in 0..FACE {
        for x in 0..FACE {
            let m = (x as f32 - 31.5).abs();
            let k = 0.04 - ((36 - y) as f32 / 30.0).clamp(0.0, 1.0) * 0.12 - if m > 27.0 { 0.03 } else { 0.0 } + patch(x, y, n, 4, 4) * 0.016;
            let r = ((38 - y) as f32 / 38.0).clamp(0.0, 1.0) * 0.22 + if patch(x + 9, y, n + 4, 5, 4) > 0.6 { 0.05 } else { 0.0 };
            p.set(x, y, mix(ramp(s, step(k, 0.02)), rose, step(r, 0.04)));
        }
    }
    let (w, warmth) = (f.w as f32, 1.0 - st.pallor);
    let (cx, cy, wide) = (f.gap + w * 0.72, f.foot + 1.6, 1.0 + f.cheek.clamp(-1.0, 1.5) * 0.16);
    for q in [-1.0f32, 1.0] {
        for y in 0..3 { for x in -4..4 { if y == 1 || x != -4 && x != 3 { p.lay(32.0 + q * cx + x as f32 * wide, cy + y as f32, warm, (0.12 + f.soft * 0.1 + f.kid * 0.1) * warmth); } } }
    }
    // a nose only on whoever's genes insist on one: a step of shade
    if f.step > 0.1 {
        let nw = (1.5 + f.step * 1.8).round() as i32;
        for x in -nw..nw { p.lit(32.0 + x as f32, f.nose, -0.13 * f.step - 0.05); p.lit(32.0 + x as f32, f.nose - 1.0, if x < 0 { 0.09 } else { -0.04 } * f.step); }
        for y in f.nose as i32 - 5..f.nose as i32 - 1 { p.lit((32 + nw - 1) as f32, y as f32, -0.07 * f.step); }
    }
    if f.cheek > 0.8 && f.kid < 0.3 { for q in [-1.0f32, 1.0] { for i in 0..6 { p.lit(32.0 + q * (20 + i) as f32, (60 - (i >> 1)) as f32, -0.05); } } }
    // years: about the eyes, from nose to mouth, across the brow
    let old = f.old.max((look.age - 45.0) / 60.0);
    if old > 0.05 {
        let k = 0.07 + old * 0.13;
        for q in [-1.0f32, 1.0] {
            for i in 0..5 { p.lit(32.0 + q * (6.0 + i as f32 * 0.6), f.nose + 1.0 + i as f32, -k); }
            for e in 0..2 { for i in 0..3 { p.lit(32.0 + q * (f.gap + w + 2.0 + i as f32), f.top + 6.0 + e as f32 * 4.0, -k); } }
            for i in 1..f.w - 2 { p.lit(32.0 + q * (f.gap + i as f32), f.foot + 1.6, -k * 0.9); }
        }
        if old > 0.3 { for y in [22, 26, 30] { for x in 20..44 { if noise(x >> 1, y, n) > 0.2 { p.lit(x as f32, y as f32 + (x as f32 * 0.3).sin() * 0.6, -k * 0.6); } } } }
        if old > 0.5 { for i in 0..9 { p.dot(8.0 + noise(i, 1, n) * 48.0, 14.0 + noise(i, 2, n) * 40.0, 1.6, 1.3, tint(160.0, 112.0, 82.0), 0.26); } }
    }
    // freckles: small, over the nose and under the eyes, no two alike
    if look.freckle > 0.15 {
        for i in 0..(4.0 + look.freckle * 16.0) as i32 {
            let q = if i % 2 == 1 { 1.0 } else { -1.0 };
            let x = 32.0 + q * (2.5 + noise(i, 3, n) * (f.gap + w * 0.74));
            let y = f.foot - 1.0 + noise(i, 4, n) * 5.0 - if (x - 32.0).abs() < 6.0 { 1.6 } else { 0.0 };
            p.lay(x, y, tint(176.0, 100.0, 62.0), 0.34 + noise(i, 5, n) * 0.18);
            if noise(i, 6, n) > 0.55 { p.lay(x + 1.0, y, tint(176.0, 100.0, 62.0), 0.22); }
        }
    }
    if let Some((x, y)) = look.mole {
        let (x, y) = (x as f32 * FACE as f32 / 52.0, y as f32 * FACE as f32 / 52.0);
        p.lay(x, y, tint(74.0, 44.0, 40.0), 0.9);
        p.lay(x + 1.0, y, tint(74.0, 44.0, 40.0), 0.5);
    }
    // whatever has been done to the skin, and what of that has healed
    for m in &look.marks { super::gore::on_face(&mut p.c, m); }
    // a shaven beard's shadow
    if v.shade != Shadow::None && look.stubble > 0.02 && look.age >= 16.0 {
        let hc = of(look.hair);
        for y in 46..FACE { for x in 3..61 {
            let (fy, m) = (y as f32, (x as f32 - 31.5).abs());
            let lip = (fy - f.mouth).abs() < 2.4 && m < 7.0;
            let jaw = y > 60 || m > 22.0 || y > 56 && m > 16.0;
            let over = fy >= f.nose + 1.0 && fy < f.mouth - 1.4 && m < 9.0;
            let chin = m < 8.0 && fy > f.mouth + 2.4;
            let full = (jaw || over || chin) && !lip;
            let a = match v.shade {
                Shadow::Stubble if full => (0.12 + noise(x, y, n) * 0.16) * (0.4 + look.stubble),
                Shadow::Moustache if over => 0.8, Shadow::Goatee if over && m > 2.0 || chin => 0.82, Shadow::Chops if m > 21.0 => 0.9, Shadow::Full if full => 0.88,
                _ => 0.0,
            };
            if a > 0.0 { p.lay(x as f32, fy, ramp(hc, (noise(x >> 1, y >> 1, n + 2) - 0.6) * 0.24), a); }
        } }
    }
    // the hair's own edge: behind a fringe the brow is in hair
    if let Some(e) = &v.edge {
        for x in 0..FACE {
            let (low, thin) = e.at(x / 4 * 4, n);
            for y in 0..(low + 4).min(46) {
                if y < low { p.lay(x as f32, y as f32, ramp(e.tone.at(x >> 2, (4 + (y >> 2)) as f32, 32), -0.26), if thin { 0.72 } else { 1.0 }); } else if !thin { p.lit(x as f32, y as f32, -0.06); }
            }
        }
    }
    for (paint, c) in &v.paint { paint(&mut |x, y, c, a| p.lay(x, y, c, a), f, *c); }
    // (nobody has slept: it goes under the eyes)
    if st.tired > 0.15 { for q in [-1.0f32, 1.0] { for i in 1..f.w - 1 { for k in 0..3 { p.lay(32.0 + q * (f.gap + i as f32), f.foot + 1.0 + k as f32, tint(122.0, 84.0, 116.0), st.tired * [0.42, 0.30, 0.14][k as usize]); } } } }
    p
}

/// The whole of it, as it is at this moment.
pub fn paint(look: &FaceLook, v: &Visage, st: &FaceState) -> Canvas {
    // (hearts are for people who are grown up. A child that is fond of somebody is glad, and shows it like that)
    let st = &if look.age < 18.0 && st.glint == Glint::Heart { FaceState { glint: Glint::Normal, blush: st.blush.min(0.45), ..*st } } else { *st };
    let (f, q) = (&v.f, Says::of(st));
    let mut p = still(look, v, st);
    let (w, n) = (f.w as f32, (look.seed % 9973) as i32 + 7);
    // blood in the cheeks: a feeling, the cold, drink
    let red = (st.blush * 0.72).max(if look.liner > 0.5 { 0.16 } else { 0.0 });
    if red > 0.02 {
        for s in [-1.0f32, 1.0] { for y in 0..4 { for x in -6..6 {
            let e = (y == 0 || y == 3) as i32 + (x == -6 || x == 5) as i32;
            if e < 2 { p.lay(32.0 + s * (f.gap + w * 0.72) + x as f32, f.foot + 1.0 + y as f32, WARM, red * if e > 0 { 0.34 } else { 0.56 }); }
        } } }
    }
    if st.blush > 0.75 { for s in [-1.0f32, 1.0] { for i in -1..2 { for k in 0..3 { p.lay(32.0 + s * (f.gap + w * 0.72) + (i * 4 - k + 1) as f32, f.foot + 1.6 + k as f32, tint(222.0, 70.0, 92.0), 0.42); } } } }
    for i in 0..2 { eye(&mut p, look, f, st, &q, i, n); }
    for i in 0..2 { brow(&mut p, look, f, &q, i); }
    mouth(&mut p, look, f, st, n);
    let tick = (st.clock * 8.0).floor().rem_euclid(24.0);
    if st.tears > 0.25 {
        for s in [-1.0f32, 1.0] { for (u, ph) in [(0.24, 0.0), (0.86, 9.0)] {
            let (x, at) = (32.0 + s * (f.gap + w * u), (tick + ph + if s > 0.0 { 5.0 } else { 0.0 }) % 24.0);
            let much = (st.tears * 1.4).min(1.0);
            for y in (f.foot + 1.0) as i32..63 { p.lay(x, y as f32, tint(188.0, 220.0, 250.0), 0.42 * much); p.lay(x + 1.0, y as f32, tint(206.0, 232.0, 254.0), 0.3 * much); }
            p.dot(x + 1.0, f.foot + 1.0 + at * 0.5, 1.6, 2.1, tint(226.0, 242.0, 255.0), 0.92);
            if u > 0.5 { p.dot(32.0 + s * (f.gap + w * 0.5), f.foot - 0.6, w * 0.4, 1.3, tint(224.0, 240.0, 255.0), 0.7 * much); }
        } }
    }
    if st.sweat > 0.35 && !q.dead {
        for (x, y0, ph) in [(8.0, 26.0, 0.0), (54.0, 30.0, 9.0), (46.0, 20.0, 15.0)].into_iter().take(if st.sweat > 0.75 { 3 } else { 2 }) {
            let y = y0 + ((tick + ph) % 24.0) * 0.5;
            p.dot(x, y, 1.6, 2.3, tint(208.0, 232.0, 250.0), 0.88);
            p.lay(x - 1.0, y - 1.0, Tint::splat(255.0), 0.9);
        }
    }
    blood(&mut p, f, st, n);
    if st.dirt > 0.08 {
        for y in 0..FACE { for x in 0..FACE {
            let k = noise(x >> 2, y >> 2, n + 31) * 0.6 + noise(x >> 1, y >> 1, n + 32) * 0.4;
            if k < st.dirt * 0.62 { p.lay(x as f32, y as f32, tint(78.0, 62.0, 48.0), (0.16 + 0.30 * st.dirt) * if k < st.dirt * 0.3 { 1.0 } else { 0.6 }); }
        } }
    }
    p.c
}

/// `i` 0 is their right eye, at the left of the picture. Columns are counted out from the nose.
fn eye(p: &mut Page, look: &FaceLook, f: &Features, st: &FaceState, q: &Says, i: usize, n: i32) {
    let sd = if i == 0 { -1.0f32 } else { 1.0 };
    let (wi, w, h, t) = (f.w, f.w as f32, f.h, f.top);
    let x = |c: i32| if i == 0 { (32.0 - f.gap).round() as i32 - 1 - c } else { (32.0 + f.gap).round() as i32 + c };
    if q.ruined[i] || q.swollen[i] { return swollen(p, look, f, i, q.ruined[i], n); }
    let hc = of(look.hair);
    let lash = mix(ramp(hc, -0.85), tint(26.0, 20.0, 28.0), 0.72);
    // (a fist has been there: it goes dark round the eye before it shuts it)
    if st.bruise[i] > 0.05 {
        let (cx, cy, k) = (32.0 + sd * (f.gap + w * 0.5), t + h * 0.55, st.bruise[i]);
        p.oval(cx, cy, w * 0.5 + 4.0, h * 0.5 + 4.0, |p, a, b, r| p.lay(a as f32, b as f32, if b as f32 > cy { tint(104.0, 44.0, 96.0) } else { tint(150.0, 84.0, 92.0) }, (0.25 + 0.45 * k) * k.min(1.0) * (1.25 - r).min(1.0)));
    }
    let skin = p.get(32, 24);
    let lid = ramp(skin, -0.06);
    let shade = look.shadow.map_or(lid, |s| mix(lid, of(s), 0.34));
    let (open, reach) = (q.open[i], f.reach.round() as i32);
    if q.shut(i) {
        // closed, the bar is all there is of it: down where the eye was; an arch of steps for a smile; two strokes that meet for pain
        let (arc, sq) = (q.arc[i], q.screwed[i]);
        let (y0, bar, m) = (t + h * if sq { 0.44 } else { 0.66 }, (f.bar * 0.74).max(2.0), wi + reach);
        for c in -1..m {
            if arc && c > wi { continue; }
            let u = (c as f32 + 0.5) / w;
            let up = if arc { -((1.0 - (u - 0.5).abs() * 2.0).max(0.0) * h * 0.4).round() } else if sq { (u * -4.0 + 1.0).round() } else if c < 1 { -0.4 } else { 0.0 };
            let thick = bar.ceil() as i32;
            for k in 0..thick { p.lay(x(c) as f32, y0 + up + k as f32 - bar * 0.5, lash, if (k + 1) as f32 > bar { 0.6 } else { 1.0 }); }
            if sq && (0..wi).contains(&c) { for k in 0..(bar * 0.8).ceil() as i32 { p.lay(x(c) as f32, y0 + 5.0 + (u * 4.0).round() + k as f32 - bar * 0.5, lash, 1.0); } }
            if !arc && !sq {
                if c >= m - 3 && reach > 1 { for k in 0..3 { p.lay(x(c) as f32, y0 + bar * 0.5 + k as f32, lash, if k == 2 { 0.4 } else { 1.0 }); } }
                if look.shadow.is_some() && (0..wi).contains(&c) { for y in t as i32..(y0 - bar * 0.5) as i32 { p.lay(x(c) as f32, y as f32, shade, 1.0); } }
            }
        }
        if f.wing > 0.3 && !arc && !sq { for u in [0.36, 0.72] { for k in 0..2 { let c = (w * u).round() as i32; p.lay(x(c) as f32, y0 + bar * 0.5 + k as f32, lash, 1.0); p.lay(x(c + 1) as f32, y0 + bar * 0.5 + k as f32, lash, 0.7); } } }
        return;
    }
    let tilt = -q.tilt[i] * 2.3 - f.slant * 0.7;
    let wide = if open > 1.02 { (open - 1.0) * 10.0 } else { 0.0 };
    let fall = drop(f, open);
    let top = |c: i32| (t + fall + tilt * ((c as f32 + 0.5) / w - 0.5)).round() as i32;
    let foot = (f.foot + wide * 0.3).round() as i32 - (q.low[i] * h * 0.34).round() as i32;
    // where the eye is turned: out from the nose, and down
    let (gx, gy) = (st.gaze[i][0].clamp(-1.0, 1.0) * 4.6 * sd, -st.gaze[i][1].clamp(-1.0, 1.0) * 3.2 * 0.8);
    let pu = (0.58 + st.pupil[i] * 0.9).clamp(0.4, 1.6);
    let iw = (f.iris as f32 * (0.86 + 0.14 * pu)).round() as i32;
    let i0 = (((wi - iw) as f32 * 0.56 + gx).round() as i32).clamp(0, wi - iw);
    let mut iris = of(look.iris[i]);
    if lum(iris) < 0.3 { iris = ramp(iris, 0.2); }
    let pale = lum(iris) > 0.55;
    let yellow = mix(tint(200.0, 224.0, 240.0), tint(232.0, 212.0, 128.0), st.jaundice * 0.8);
    let (white, dim) = (mix(mix(yellow, skin, 0.06), tint(228.0, 150.0, 150.0), (st.bruise[i] * 0.5).max(st.tears * 0.18)), tint(146.0, 174.0, 204.0));
    // the blocks: pale, and in it the coloured one
    for c in 0..wi {
        let (cx, y0) = (x(c), top(c));
        let y1 = foot - (c == wi - 1 || c == 0) as i32;
        let inside = c >= i0 && c < i0 + iw;
        for y in (t - 1.0).round() as i32..y0 { p.set(cx, y, shade); }
        for y in y0..y1 {
            let (d, v) = (y - y0, ((y as f32 - gy - t) / h).clamp(0.0, 1.0));
            let col = if !inside || v > 0.985 {
                mix(white, dim, if d < 1 { 0.8 } else if d < 3 { 0.45 } else if c == wi - 1 { 0.3 } else { 0.0 })
            } else {
                // dark under the bar, clearing downwards, lightest at the foot: in flat steps, and in patches
                let edge = c == i0 || c == i0 + iw - 1;
                let k = if v < 0.16 { -0.62 } else if v < 0.32 { -0.44 } else if v < 0.5 { -0.24 } else if v < 0.68 { -0.04 } else if v < 0.86 { 0.16 } else { 0.34 };
                let mut col = ramp(iris, k + patch(c, y, n, 2, 2) * 0.05 - if edge { if pale { 0.24 } else { 0.12 } } else { 0.0 });
                let pw = (iw as f32 * 0.36 * pu).round() as i32;
                let pi = i0 + ((iw - pw) as f32 * 0.5).round() as i32;
                if c >= pi && c < pi + pw && v > 0.24 && v < 0.24 + 0.34 * pu { col = mix(ramp(iris, -0.9), tint(20.0, 14.0, 22.0), 0.35); }
                if q.dead { col = mix(col, tint(150.0, 156.0, 164.0), 0.42); }
                col
            };
            p.set(cx, y, col);
        }
        p.lay(cx as f32, y1 as f32, ramp(skin, -0.2), 0.5);
    }
    // the bar: over the eye and past it, its outer end turned down, a lash standing up from it
    let bar = |p: &mut Page, c: i32, y: i32, thick: f32| for k in 0..thick.ceil() as i32 { p.lay(x(c) as f32, (y - 1 - k) as f32, lash, if (k + 1) as f32 > thick { 0.62 } else { 1.0 }); };
    let past = |c: i32| (f.slant * 0.35 * (c - wi + 1).max(0) as f32 * 0.5).round() as i32;
    for c in -1..wi + reach { bar(p, c, top(c.clamp(0, wi - 1)) - past(c), f.bar * if c < 0 { 0.7 } else { 1.0 }); }
    if reach > 2 { for c in wi + reach - 4..wi + reach { for k in 0..if c == wi + reach - 4 { 3 } else { 4 } { p.lay(x(c) as f32, (top(wi - 1) + k - past(c)) as f32, lash, if k == 3 { 0.4 } else { 1.0 }); } } }
    let a = (w * 0.3).round() as i32;
    if f.wing > 0.3 { for c in a..a + 4 { bar(p, c, top(c) - f.bar as i32, if c == a + 1 || c == a + 2 { 1.8 } else { 1.0 }); } }
    if f.wing > 1.15 { let a = (w * 0.8).round() as i32; for c in a..a + 3 { bar(p, c, top(wi - 1) - f.bar as i32, 1.4); } }
    // the light in it, high on the left of the picture in both
    if !q.dead {
        let xa = x(i0).min(x(i0 + iw - 1));
        let ya = (top(i0) + 1).max((t + h * 0.1 + gy).round() as i32);
        let dot = |p: &mut Page, a: i32, b: i32, c: Tint, k: f32| { let u = if i == 0 { x(0) - a } else { a - x(0) }; if (0..wi).contains(&u) && b >= top(u) && b < foot { p.lay(a as f32, b as f32, c, k); } };
        let light = tint(240.0, 252.0, 255.0);
        match st.glint {
            Glint::Heart => for (v, row) in [".XX.XX.", "XXXXXXX", "XXXXXXX", ".XXXXX.", "..XXX..", "...X..."].iter().enumerate() { for (u, k) in row.bytes().enumerate() { if k == b'X' { dot(p, xa - (iw < 8) as i32 + u as i32, ya + v as i32, light, 1.0); } } },
            // (somebody whose head is ringing: rings)
            Glint::Swirl => for v in 0..6i32 { for u in 0..6i32 { let r = ((u as f32 - 2.5).hypot(v as f32 - 2.5) + ((u - 2) as f32).atan2((v - 2) as f32) * 0.32).rem_euclid(2.0); if r < 0.95 { dot(p, xa + 1 + u, ya + 1 + v, light, 0.85); } } },
            _ if look.seed % 13 == 5 => for (u, v) in [(2, 0), (2, 1), (0, 2), (1, 2), (2, 2), (3, 2), (4, 2), (2, 3), (2, 4), (1, 1), (3, 1), (1, 3), (3, 3)] { dot(p, xa + u, ya + v, light, 1.0); },
            _ => for v in 0..4 { for u in 0..4 { if h > 11.0 || u < 3 && v < 3 { dot(p, xa + 1 + u, ya + v, light, 1.0); } } },
        }
        if st.glint == Glint::Normal && h > 10.0 { for v in 0..2 { for u in 0..2 { dot(p, xa + iw - 3 + u, foot - 4 + v, ramp(iris, 0.9), 0.8); } } }
    }
}

fn brow(p: &mut Page, look: &FaceLook, f: &Features, q: &Says, i: usize) {
    let on = f.brows.max(says(q, i));
    if on < 0.12 { return; }
    let hc = of(look.hair);
    let col = mix(if lum(hc) > 0.62 { ramp(hc, -0.5) } else { ramp(hc, -0.36) }, of(look.skin), if f.soft > 0.5 { 0.14 } else { 0.04 });
    let (n, y0, slope) = brow_at(f, q, i);
    let x0 = f.gap + f.w as f32 * 0.5 + 0.4 - n as f32 * 0.5;
    for c in 0..n {
        let u = (c as f32 + 0.5) / n as f32;
        let y = (y0 - (0.5 - u) * slope - if u > 0.3 && u < 0.76 { f.arch } else { 0.0 }).round();
        for k in 0..f.brow.ceil() as i32 { p.lay(if i == 0 { 31.0 - x0 - c as f32 } else { 32.0 + x0 + c as f32 }, y - k as f32, col, if (k + 1) as f32 > f.brow { 0.6 } else { 1.0 } * (on * 1.4).min(1.0)); }
    }
}

/// An eye a blow has shut: swollen over, dark, a slit; one that is gone: sunk, and what has run from it dried on the cheek.
fn swollen(p: &mut Page, look: &FaceLook, f: &Features, i: usize, gone: bool, _n: i32) {
    let sd = if i == 0 { -1.0f32 } else { 1.0 };
    let (w, h) = (f.w as f32, f.h);
    let (cx, cy) = (32.0 + sd * (f.gap + w * 0.5), f.top + h * 0.52);
    let lash = mix(ramp(of(look.hair), -0.85), tint(26.0, 20.0, 28.0), 0.72);
    for y in (cy - h) as i32..(cy + h) as i32 { for x in (cx - w) as i32..(cx + w) as i32 {
        let (u, v) = ((x as f32 + 0.5 - cx) / (w * 0.5 + 3.0), (y as f32 + 0.5 - cy) / (h * 0.5 + 3.2));
        let r = u * u + v * v;
        if r > 1.0 { continue; }
        let (c, low) = (p.get(x, y), v > 0.12);
        let col = if gone { tint(60.0, 14.0, 24.0) } else if low { tint(118.0, 40.0, 80.0) } else { tint(204.0, 98.0, 112.0) };
        p.set(x, y, mix(c, col, if gone { 0.86 } else if low { 0.72 } else { 0.58 } * if r < 0.6 { 1.0 } else { 0.62 }));
        if !gone && v < -0.22 && v > -0.6 && u.abs() < 0.5 { p.set(x, y, mix(c, tint(255.0, 206.0, 200.0), 0.55)); }
    } }
    let (ys, n) = (cy + 1.4, (w * 0.86).round() as i32);
    for c in 0..n {
        let u = (c as f32 + 0.5) / n as f32;
        let bow = 1.0 - (2.0 * u - 1.0).powi(2);
        let x = cx - n as f32 * 0.5 + c as f32;
        for k in 0..if gone { (1.0 + bow * 3.0).ceil() as i32 } else { 2 } { p.lay(x, ys + bow * 1.2 - k as f32, if gone { tint(16.0, 4.0, 8.0) } else { lash }, if !gone && k == 1 { 0.6 } else { 1.0 }); }
        if gone { p.lay(x, ys + bow * 1.2 + 1.0, tint(104.0, 8.0, 16.0), 1.0); }
    }
    if gone {
        for (x, l) in [(-4.0, 9), (0.0, 14), (3.0, 7)] { for y in 0..l {
            p.lay(cx + x + (y as f32 * 0.5).sin() * 0.6, ys + 2.0 + y as f32, if y > l - 4 { tint(92.0, 6.0, 12.0) } else { tint(142.0, 10.0, 18.0) }, 0.9);
            p.lay(cx + x + 1.0, ys + 2.0 + y as f32, tint(120.0, 8.0, 14.0), 0.6);
        } }
    } else {
        for c in 0..7 { p.lay(cx - 3.0 + c as f32, cy + h * 0.5 + 2.0, tint(92.0, 30.0, 76.0), 0.5); }
    }
}

fn blood(p: &mut Page, f: &Features, st: &FaceState, n: i32) {
    let (y, o) = (f.mouth, if n % 2 == 1 { -1.0f32 } else { 1.0 });
    let (red, dark) = (tint(150.0, 12.0, 18.0), tint(106.0, 5.0, 11.0));
    let run = |p: &mut Page, x: f32, a: f32, b: f32, wide: i32| {
        let mut q = a;
        while q < b { for k in 0..wide { p.lay(x + k as f32 + (q * 0.7).sin() * 0.5, q, if q > b - 3.0 || k == wide - 1 { dark } else { red }, 0.94); } q += 1.0; }
    };
    if st.nosebleed > 0.12 {
        let much = st.nosebleed.min(1.0);
        p.dot(32.0 + o * 1.5, f.foot + 2.0, 1.8, 1.2, dark, 1.0);
        run(p, 30.0 + o * 2.0, f.foot + 2.0, (f.foot + 3.0 + 8.0 * much).min(64.0), if much > 0.5 { 4 } else { 2 });
        if much > 0.5 { run(p, 31.0 - o * 3.0, f.foot + 2.0, y + 3.0, 3); for x in 27..37 { p.lay(x as f32, y - 1.0, red, 0.55); } }
    }
    if st.mouth_blood > 0.12 {
        for x in 25..39 { p.lay(x as f32, y, red, 0.8); p.lay(x as f32, y + 1.0, dark, 0.7); }
        run(p, 31.0 + o * 4.0, y, 64.0, if st.mouth_blood > 0.5 { 4 } else { 2 });
        if st.mouth_blood > 0.5 { run(p, 30.0 - o * 5.0, y, (y + 5.0).min(64.0), 3); }
    }
}

/// None at rest; then as small as will do: a stroke of two texels whose ends step up or down, or an open block.
fn mouth(p: &mut Page, look: &FaceLook, f: &Features, st: &FaceState, n: i32) {
    let skin = of(look.skin);
    let painted = look.lipstick.is_some();
    let lip = look.lipstick.map_or_else(|| mix(ramp(skin, -0.3), tint(200.0, 84.0, 92.0), lerp(0.3, 0.52, f.soft)), of);
    let lip = mix(lip, tint(92.0, 104.0, 160.0), st.cyanosis * 0.7);
    let line = if painted { ramp(lip, -0.3) } else { mix(ramp(skin, -0.5), tint(150.0, 50.0, 58.0), 0.4) };
    let y0 = f.mouth.round() as i32;
    let bend = 0.15 + st.smile * 1.15;
    let wide = lerp(1.6, 5.4, st.wide) * f.wide;
    let w = ((wide * 1.15).round() as i32).max(2);
    let (broken, side) = (st.jaw > 0.4, if n % 2 == 1 { 1.0f32 } else { -1.0 });
    let skew = if broken { side * 4.0 } else { (st.smirk * 1.3).round() } as i32;
    let open = if broken { st.open.max(0.55) } else { st.open };
    let bare = st.teeth;
    let cx = 32 + skew;
    // (a jaw that is broken: hanging open, out to one side, and that side of it swollen dark)
    if broken {
        p.oval(32.0 + side * 17.0, y0 as f32 + 1.0, 9.0, 6.0, |p, x, y, r| p.lay(x as f32, y as f32, if r < 0.55 { tint(122.0, 44.0, 84.0) } else { tint(184.0, 84.0, 100.0) }, if r < 0.55 { 0.6 } else { 0.42 }));
    }
    let lips = painted || f.full > 0.5;
    if open < 0.1 && bare < 0.3 {
        let quiver = st.smile < -0.55 && st.furrow[0] + st.furrow[1] < -0.5;
        let on: f32 = if lips || f.soft < 0.5 { 1.0 } else { 0.0 };
        let say = on.max(((bend - 0.3).abs() * 2.2 - 0.9).clamp(0.0, 1.0)).max(if st.smirk > 0.4 || quiver { 1.0 } else { 0.0 });
        if say < 0.15 { return; }
        let up = if bend > 0.75 { -2 } else if bend > 0.5 { -1 } else if bend < -0.75 { 2 } else if bend < -0.12 { 1 } else { 0 };
        for x in -w..w {
            let e = (x as f32 + 0.5).abs() > w as f32 - 1.6;
            let (px, y) = ((cx + x) as f32, y0 + if e { up } else { 0 } + (quiver && x & 2 != 0) as i32);
            p.lay(px, y as f32, line, say);
            p.lay(px, (y + 1) as f32, if e || !lips { line } else { lip }, if e { 0.75 } else if lips { 1.0 } else { 0.45 } * say);
            if lips && !e && (x as f32 + 0.5).abs() < w as f32 - 2.4 { p.lay(px, (y + 2) as f32, lip, 0.85); }
        }
        if lips { p.lay((cx - 1) as f32, (y0 + 1) as f32, ramp(lip, 0.6), 0.8); }
        return;
    }
    // (bared and shut: a row of them, and a line between the upper and the lower ones)
    let clenched = bare > 0.62 && open < 0.45;
    let h = ((1.6 + open.max(bare * 0.42) * 7.0).round() as i32).max(2);
    let (smile, frown) = (bend > 0.5, bend < -0.4);
    let teeth = tint(248.0, 246.0, 242.0);
    let shown = bare > 0.2 || smile && open > 0.25 || open > 0.8;
    let tongue = open > 0.3 && (smile || open > 0.7);
    let t = y0 - (h as f32 * if smile { 0.24 } else { 0.46 }).round() as i32;
    for x in -w..w {
        let e = (x as f32 + 0.5).abs();
        let k = if e > w as f32 - 1.2 { 2 } else if e > w as f32 - 2.4 { 1 } else { 0 };
        let a = t + if smile { 0 } else { k };
        let b = (t + h - if frown || clenched { k.min(1) } else { k } + if broken { (x as f32 / w as f32 * side * 1.6).round() as i32 } else { 0 }).min(63);
        let px = cx + x;
        for y in a..b {
            let d = y - a;
            let mut c = if h > 4 && d > 1 && d < h - 2 { tint(54.0, 16.0, 28.0) } else { tint(86.0, 28.0, 40.0) };
            if clenched { c = if h > 3 && d == (b - a) >> 1 { ramp(teeth, -0.42) } else if x.rem_euclid(3) == 0 { ramp(teeth, -0.14) } else { teeth }; } else if shown && d < if h > 5 { 2 } else { 1 } && k < 2 { c = teeth; }
            if tongue && !clenched && h > 4 && y >= b - 2 && k == 0 { c = tint(226.0, 106.0, 118.0); }
            p.set(px, y, c);
        }
        if lips { p.set(px, a - 1, lip); p.set(px, b, lip); } else { p.lay(px as f32, b as f32, ramp(skin, -0.2), 0.5); }
    }
}

/// A colour for a face that is painted by whoever wears it.
pub fn rouge(seed: u64) -> Rgb {
    [Rgb(190, 48, 68), Rgb(214, 84, 116), Rgb(150, 42, 74), Rgb(206, 106, 100)][(seed % 4) as usize]
}
pub fn shadow(seed: u64) -> Rgb {
    [Rgb(170, 104, 158), Rgb(104, 122, 164), Rgb(168, 112, 76), Rgb(98, 142, 128)][(seed >> 2) as usize % 4]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::build::{build, PersonLook};
    use crate::genome::{Genome, Population, HUMAN};
    use crate::rng::Rng;

    /// Whoever is grown up and in love has hearts in their eyes. No child has, whatever it feels.
    #[test]
    fn hearts_are_for_grown_ups() {
        for (age, sees) in [(4.0f32, false), (9.0, false), (15.0, false), (17.5, false), (19.0, true), (40.0, true)] {
            let mut l = PersonLook::reference(Pheno::of(&Genome::founder(&HUMAN, &Population::default(), age < 10.0, &mut Rng::new(6))));
            l.cond.age = age;
            let look = build(&l).look;
            let plain = FaceState::default();
            let differ = crate::body::face::paint(&look, &FaceState { glint: Glint::Heart, ..plain }).px != crate::body::face::paint(&look, &plain).px;
            assert_eq!(differ, sees, "at {age}");
        }
    }
}
