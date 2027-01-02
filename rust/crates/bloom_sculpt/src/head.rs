//! A head: a skull, and a face that is hardly more than its outline.
//!
//! Seen from before it is wide at the temples and goes in to a small chin; from the side it is flat from the brow down, with a small nose; and under the jaw it turns in to the neck. All of
//! that is a few lines ([`Skull::wide`], [`Skull::fore`] ..), and lumps on them where a nose is, or the hollow an eye lies in. What is painted on it, eyes, brows, a mouth, is not painted
//! at all: whoever draws it works that out dot by dot (`person_real_face.gdshader`), and for that each corner only has to know where in the face it is. So what is in `uv` here is
//! centimetres, across from the middle of the face and up from the eyes, on a head of the usual size ([`TALL`]).

use crate::bones::*;
use crate::math::*;
use crate::mesh::*;
use crate::paint::*;
use glam::{Quat, Vec2, Vec3};

/// How high a head is from the chin to the crown, as everything here is measured; and how far under the eyes the chin is.
pub const TALL: f32 = 22.8;
pub const CHIN: f32 = 8.70;
/// How far the middle of an eye is from the middle of the face.
pub const EYE: f32 = 4.02;

/// What makes a head this one. Everything about the usual one is nought, and one is a good deal.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Skull {
    /// how broad all of it is, the cheeks, the jaw, the chin; and how far the chin stands out
    pub broad: f32,
    pub cheek: f32,
    pub jaw: f32,
    pub chin_w: f32,
    pub chin: f32,
    /// how long the nose is, and how high the brow
    pub nose: f32,
    pub brow: f32,
    /// flesh
    pub soft: f32,
    /// how far it has become a man's; how much of a child there is in it; and how old it is, each 0..1
    pub masc: f32,
    pub kid: f32,
    pub old: f32,
    /// the neck it sits on: how much it is wider than usual, to the side and behind, as it is measured here
    pub neck: [f32; 2],
}

/// The lines of a skull, worked out once.
pub struct Lines {
    wide: Curve,
    fore: Curve,
    flat: Curve,
    back: Curve,
    low: Curve,
    into: Curve,
    top: f32,
    s: Skull,
}
/// From here up it is a dome.
const DOME: f32 = 4.0;

impl Lines {
    pub fn new(s: &Skull) -> Lines {
        let k = *s;
        let (m, c) = (k.masc, k.kid);
        let b = 1.0 + k.broad * 0.025 + m * 0.012 + c * 0.01;
        let cheek = k.cheek * 0.20 + k.soft * 0.30 + c * 0.28 - k.old * 0.18;
        let jaw = k.jaw * 0.30 + m * 0.62 + k.soft * 0.35 - c * 0.05;
        let chin = k.chin_w * 0.28 + m * 0.55 + k.soft * 0.2;
        // (a child's face is short: the chin is nearer to the eyes, and so is everything between)
        let short = CHIN / 9.05 * (1.0 - 0.10 * c + 0.045 * m);
        let y = |v: f32| v * short;
        Lines {
            // (full at the cheeks, and from there in one soft curve to a small chin: nowhere a corner, and nowhere a straight line)
            wide: Curve::new(&[
                (y(-9.05), 2.05 + chin), (y(-8.84), 2.42 + chin), (y(-8.50), 3.06 + chin * 0.95), (y(-7.98), 3.92 + chin * 0.85 + jaw * 0.25), (y(-7.34), 4.72 + chin * 0.45 + jaw * 0.62), (y(-6.58), 5.33 + jaw * 0.9 + cheek * 0.25), (y(-5.68), 5.79 + jaw + cheek * 0.55), (y(-4.68), 6.15 + jaw * 0.95 + cheek * 0.85),
                (y(-3.85), 6.44 + jaw * 0.6 + cheek), (y(-2.70), 6.85 + jaw * 0.3 + cheek), (y(-1.80), 7.12 + cheek * 0.95), (y(-0.90), 7.34 + cheek * 0.7), (0.0, 7.48 + cheek * 0.4), (2.0, 7.74), (DOME, 8.02),
            ].map(|(y, w)| (y, w * b))),
            fore: Curve::new(&[
                // (from the tip of the nose it goes back in a slant: the lips a little behind it, and the chin behind them)
                (y(-9.05), 6.62 + k.chin * 0.5 + m * 0.55), (y(-8.75), 7.28 + k.chin * 0.55 + m * 0.60), (y(-8.0), 7.74 + k.chin * 0.5 + m * 0.60), (y(-6.9), 7.94 + k.chin * 0.25 + m * 0.35), (y(-5.6), 8.36 + m * 0.10), (y(-4.2), 8.56), (y(-2.6), 8.60), (-0.9, 8.50), (0.3, 8.54), (1.6, 8.92 + m * 0.24), (3.0, 9.30 + m * 0.30), (DOME, 9.44 + m * 0.12),
            ]),
            flat: Curve::new(&[(y(-9.05), 2.0), (y(-7.0), 2.08), (y(-4.5), 2.28), (-2.0, 2.52), (0.5, 2.56), (2.5, 2.40), (DOME, 2.26)]),
            back: Curve::new(&[(-7.0, 4.75 + k.neck[1]), (-5.9, 5.35 + k.neck[1]), (-4.7, 6.55 + k.neck[1] * 0.8), (-3.2, 8.1 + k.neck[1] * 0.4), (-1.4, 9.4), (0.6, 10.15), (2.2, 10.42), (DOME, 10.5)]),
            // how low it goes, all the way round from the chin: along the jaw and up to the ear, and behind it down to the nape
            low: Curve::new(&[
                (0.0, y(-9.05)), (10.0, y(-9.0)), (20.0, y(-8.84) - chin * 0.10), (30.0, y(-8.50) - chin * 0.15), (40.0, y(-7.98) - jaw * 0.30), (50.0, y(-7.34) - jaw * 0.55), (60.0, y(-6.58) - jaw * 0.80), (70.0, y(-5.68) - jaw * 0.95), (80.0, y(-4.68) - jaw * 0.9), (90.0, y(-3.85) - jaw * 0.6), (100.0, y(-3.50) - jaw * 0.3), (118.0, -3.9), (142.0, -5.2), (180.0, -6.1),
            ]),
            // and where what is under that comes to the neck
            into: Curve::new(&[(0.0, y(-8.05)), (20.0, y(-7.95)), (36.0, y(-7.55)), (52.0, y(-6.90)), (68.0, y(-6.05) - jaw * 0.5), (84.0, y(-5.25) - jaw * 0.6), (98.0, -4.9), (116.0, -5.0), (142.0, -6.1), (180.0, -7.0)]),
            top: TALL - CHIN + k.brow * 0.25 + c * 0.9,
            s: k,
        }
    }
    /// How high the crown is over the eyes.
    pub fn top(&self) -> f32 {
        self.top
    }
    /// Cut across so high over the eyes: how far it goes to the side, forward and back; and how flat it is before.
    fn cut(&self, y: f32) -> (f32, f32, f32, f32) {
        if y <= DOME { return (self.wide.at(y), self.fore.at(y), self.back.at(y), self.flat.at(y)); }
        let t = ((y - DOME) / (self.top - DOME)).clamp(0.0, 1.0);
        let (n, e) = (2.22f32, 2.32f32);
        let (r, q) = ((1.0 - t.powf(n)).max(0.0).powf(1.0 / n), (1.0 - t.powf(e)).max(0.0).powf(1.0 / e));
        (self.wide.at(DOME) * r, self.fore.at(DOME) * q, self.back.at(DOME) * r, lerp(2.26, 2.1, t))
    }
    /// The skull itself, without what is on a face: `a` how far round it is from the middle of the face, radians, their right being above nought; `y` how high over the eyes.
    pub fn bone(&self, a: f32, y: f32) -> Vec3 {
        let (w, f, b, n) = self.cut(y);
        let (s, c) = a.sin_cos();
        let n = if c >= 0.0 { n } else { 2.12 };
        let e = 2.0 / n;
        // (behind the ears it goes in to the neck, and is hardly wider than that where it ends)
        let low = ease5(3.6, -5.2, y) * ease5(0.22, -0.62, c);
        let w = lerp(w, 3.95 + self.s.neck[0], low);
        v3(w * spow(s, if c >= 0.0 { e } else { 2.0 / 2.12 }), y, -spow(c, e) * if c >= 0.0 { f } else { b })
    }
    /// How low it goes there.
    pub fn low(&self, a: f32) -> f32 {
        let d = a.to_degrees().rem_euclid(360.0);
        self.low.at(if d > 180.0 { 360.0 - d } else { d })
    }
    /// How high it is where what is under that comes to the neck.
    pub fn into(&self, a: f32) -> f32 {
        let d = a.to_degrees().rem_euclid(360.0);
        self.into.at(if d > 180.0 { 360.0 - d } else { d })
    }
    /// How far a face stands out (or is hollow) at a place in it.
    fn face(&self, x: f32, y: f32) -> f32 {
        let (k, ax) = (&self.s, x.abs());
        let (m, c) = (k.masc, k.kid);
        // the nose: hardly any of it between the eyes, a small tip, and nothing under that
        let tip = -2.92 - k.nose * 0.32 - m * 0.30 + c * 0.45;
        let high = 1.0 + m * 0.30 - c * 0.35;
        let along = if y > tip { let t = ((y - tip) / (2.4 - tip)).clamp(0.0, 1.0); (1.0 - t).powf(1.55) * (1.0 - 0.18 * t) + 0.10 * (1.0 - t) * t * (1.0 + 2.0 * m) } else { lump((tip - y) / 1.05) };
        let broad = lerp(1.28, 0.86, ((y - tip) / 2.5).clamp(0.0, 1.0)) * (1.0 + 0.12 * m);
        let nose = 1.52 * high * along * bell(ax / broad * 1.10);
        // the hollow an eye lies in, and the cheek under it
        let eye = -0.60 * bell((ax - EYE) / 2.9) * bell((y - 0.10) / 2.1) - 0.14 * bell((ax - 2.0) / 1.3) * bell((y - 0.4) / 1.8);
        let cheek = (0.40 + k.cheek * 0.07 + c * 0.12 + k.soft * 0.12 - k.old * 0.1) * bell((ax - 4.4) / 2.5) * bell((y + 2.9) / 1.9);
        // the mouth: a little forward, a line, a lip over it and one under it, and the dip before the chin
        let lips = 0.34 * bell(ax / 2.0) * bell((y + 5.18) / 0.80) + 0.28 * bell(ax / 1.4) * bell((y + 5.86) / 0.48) - 0.15 * bell(ax / 2.0) * bell((y + 6.62) / 0.52);
        let chin = (0.18 + 0.12 * k.chin.max(0.0)) * bell(ax / 1.5) * bell((y + 7.7) / 0.80);
        let brow = m * 0.24 * bell((ax - 3.4) / 2.6) * bell((y - 2.5) / 0.9);
        nose + eye + cheek + lips + chin + brow
    }
    /// The skin of it.
    pub fn skin(&self, a: f32, y: f32) -> Vec3 {
        let mut p = self.bone(a, y);
        let c = a.cos();
        if c > 0.1 { p.z -= self.face(p.x, y) * ease(0.1, 0.45, c); }
        p
    }
    /// Which way it looks there as far as the light goes: as if it were flatter than it is, before.
    pub fn looks(&self, a: f32, y: f32) -> Vec3 {
        let e = 0.03;
        let (u, v) = (self.bone(a + e, y) - self.bone(a - e, y), self.bone(a, (y + 0.25).min(self.top - 0.05)) - self.bone(a, y - 0.25));
        let n = v.cross(u).normalize_or(Vec3::Y);
        // (and behind, where it goes in to the neck, as if it went straight down to it: under a skull there is no shade with an edge of its own)
        let back = ease(0.15, -0.35, a.cos()) * ease(4.5, -1.5, y);
        let n = v3(n.x, lerp(n.y, n.y.max(-0.05) * 0.4, back), n.z).normalize_or(n);
        let front = ease(-0.12, 0.60, a.cos()) * ease(7.5, 2.5, y);
        n.lerp(v3(n.x * 0.42, 0.12, -1.0).normalize(), 0.78 * front).normalize_or(n)
    }
    /// The skin straight before a place in the face.
    pub fn before(&self, x: f32, y: f32) -> Vec3 {
        // (as far round as that is)
        let (mut lo, mut hi) = (0.0f32, PI * 0.5);
        for _ in 0..18 { let m = (lo + hi) * 0.5; if self.bone(m, y).x < x.abs() { lo = m } else { hi = m } }
        let mut p = self.skin((lo + hi) * 0.5, y);
        if x < 0.0 { p.x = -p.x; }
        p
    }
}

/// Where a head is put: the middle between its eyes, over the axis it turns on; and how large it is, one being as it is measured here.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    pub at: Vec3,
    pub k: f32,
}
impl Seat {
    pub fn put(&self, p: Vec3) -> Vec3 {
        self.at + p * self.k
    }
}

/// How finely it is made.
#[derive(Clone, Copy, Debug)]
pub struct Fine {
    /// one is as fine as it gets
    pub k: f32,
}
impl Fine {
    /// So many of something there is `most` of: at the coarsest that anybody is ever seen near by no fewer than `least`. (Whoever is far off makes do with half of that, if there is still something round left.)
    pub fn n(&self, most: usize, least: usize) -> usize {
        let least = if self.k < 0.5 { ((least as f32 * (self.k * 2.0).max(0.4)).ceil() as usize).max(3).min(least) } else { least };
        ((most as f32 * self.k).round() as usize).clamp(least, most)
    }
    /// Is it so coarse that what is smaller than a thumbnail is left out?
    pub fn far(&self) -> bool {
        self.k < 0.5
    }
}

/// The neck a head sits on: a place on it, which way it looks there and what it follows, told how far round that is and how high; and how far up the trunk's own picture of it goes.
pub struct Neck<'a> { pub at: &'a dyn Fn(f32, f32) -> (Vec3, Vec3, Hold), pub ring: f32 }

/// The head itself, from the crown to the jaw, in under it, and down the neck to where the trunk begins: all of it in the mesh that faces are drawn on, so that there is no seam where one sees it.
pub fn head(m: &mut Mesh, l: &Lines, seat: &Seat, b: &Bones, f: Fine, neck: &Neck) {
    let mk = m.make(Stuff::Skin, 0.75);
    // columns: close together where the face is
    let half: Vec<f32> = {
        let (a, c) = (f.n(18, 9), f.n(14, 8));
        (0..=a).map(|i| i as f32 / a as f32 * 62.0).chain((1..=c).map(|i| lerp(62.0, 180.0, i as f32 / c as f32))).collect()
    };
    let cols: Vec<f32> = half.iter().rev().map(|a| -a).chain(half.iter().skip(1).copied()).map(|a| a.to_radians()).collect();
    // (their left is on the right of whoever looks at them: so it goes from there)
    let rows = f.n(48, 24);
    // (in under the jaw, and then down the neck)
    const IN: [f32; 5] = [0.10, 0.30, 0.55, 0.80, 1.0];
    let down = f.n(7, 4);
    let n = cols.len();
    let top = l.top();
    let mut light: Vec<Option<Vec3>> = Vec::with_capacity((rows + IN.len() + down) * n);
    let first = m.grid(rows + IN.len() + down, n, mk, |i, j| {
        let a = -cols[j];
        let (low, c) = (l.low(a), a.cos());
        // (behind the ears it is no face any more, and what would be before it there is not to be drawn on it)
        let on = |x: f32, y: f32| if c > -0.05 { v2(x, y) } else { v2(x.signum() * 30.0, 40.0) };
        if i < rows {
            let t = i as f32 / (rows - 1) as f32;
            // (closer together on the crown, where it bends most)
            let s = lerp(t.powf(1.75), t, ease(0.0, 0.7, t));
            let y = lerp(top, low, s);
            let p = l.skin(a, y);
            light.push(Some(l.looks(a, y)));
            return (seat.put(p), on(p.x, y), Hold::one(b.head), Vec3::ONE);
        }
        let edge = seat.put(l.skin(a, low));
        let yn = seat.at.y + l.into(a) * seat.k;
        let rose = v3(0.955, 0.845, 0.820);
        if i < rows + IN.len() {
            // round the edge of the jaw, and in under it to the neck
            let t = IN[i - rows];
            let (q, w, h) = (neck.at)(a, yn);
            let front = ease(0.0, 0.8, c);
            let p = edge.lerp(q, t) - Vec3::Y * (seat.k * (0.55 * front + 0.16) * (t * PI).sin() * (1.0 - t));
            // (the light goes over from the one into the other: what looks down there is in the shade, and nothing of it has an edge)
            let under = v3(w.x * 0.9, lerp(-0.25, -0.85, front * (t * PI).sin()), w.z * 0.9).normalize();
            light.push(Some(l.looks(a, low).lerp(under, ease(0.0, 0.30, t)).lerp(w, ease(0.55, 1.0, t)).normalize_or(w)));
            let p = if t > 0.995 { q } else { p };
            return (p, on((p.x - seat.at.x) / seat.k, -12.0), Hold::one(b.head).mix(&h, t), Vec3::ONE.lerp(rose, ease(0.0, 0.5, t) * ease(-0.05, 0.45, c)));
        }
        let t = (i - rows - IN.len() + 1) as f32 / down as f32;
        let (q, w, h) = (neck.at)(a, lerp(yn, neck.ring, t));
        light.push(Some(w));
        (q, v2(30.0 * if q.x < 0.0 { -1.0 } else { 1.0 }, 40.0).lerp(v2((q.x - seat.at.x) / seat.k, -14.0), ease(-0.05, 0.05, c)), h, rose.lerp(Vec3::ONE, ease(0.0, 0.62, t)).lerp(Vec3::ONE, ease(0.45, -0.05, c)))
    });
    for (i, n) in light.into_iter().enumerate() { m.dots[first as usize + i].n = n; }
    // (there is no line behind, where it goes over into the neck, and none where the neck goes over into the trunk)
    for i in 0..IN.len() + down { for (j, c) in cols.iter().enumerate() { m.dots[first as usize + (rows + i) * n + j].line *= if i == 0 { ease(-0.2, 0.3, c.cos()) } else if i < IN.len() { 0.0 } else { 0.9 }; } }
    for (j, c) in cols.iter().enumerate() { for i in rows - 3..rows { m.dots[first as usize + i * n + j].line *= ease(-0.5, 0.1, c.cos()); } }
}

/// The edge of an ear as one sees it from the side, backwards and up, from where it grows out of the cheek over the top of it and down to the lobe.
const RIM: [[f32; 2]; 13] = [[-0.25, 0.55], [-0.05, 1.75], [0.62, 2.72], [1.62, 3.02], [2.66, 2.58], [3.14, 1.52], [2.98, 0.34], [2.44, -0.72], [1.82, -1.62], [1.16, -2.32], [0.36, -2.48], [-0.12, -1.86], [-0.22, -0.72]];

/// What an ear is painted with: how far round its edge across, and from the middle of it out to that down.
pub fn ear_skin(s: &mut Sheet, skin: Hue, rose: Hue, line: Hue) -> Patch {
    let p = s.finer(15.0, 2.6, 0.8);
    s.fill(&p, |x, y| {
        let (t, r) = (x / 15.0, y / 2.6);
        // (the lobe and the little flap before the hole have no fold in them)
        let fold = ease(0.02, 0.10, t) * (1.0 - ease(0.60, 0.72, t));
        let mut c = Wash(rose, 0.55 * (1.0 - ease(0.30, 0.72, r)) + 0.16).on(skin);
        c = Wash(line, 0.34 * (1.0 - ease(0.10, 0.42, r))).on(c);
        c = Wash(line, 0.62 * fold * stroke(r - 0.735, 0.055, 0.05)).on(c);
        c = Wash(rose, 0.40 * fold * stroke(r - 0.69, 0.14, 0.12)).on(c);
        c = Wash(line, 0.30 * ease(0.16, 0.26, t) * (1.0 - ease(0.44, 0.58, t)) * stroke(r - 0.46, 0.05, 0.07)).on(c);
        Wash(WHITE, 0.22 * fold * stroke(r - 0.88, 0.10, 0.10)).on(c)
    });
    p
}
/// An ear: a rim that turns in, the bowl inside it, and a lobe. `size`: one is usual; `point`: how far its upper end is drawn out.
#[allow(clippy::too_many_arguments)]
pub fn ears(m: &mut Mesh, l: &Lines, seat: &Seat, b: &Bones, f: Fine, skin: &Patch, size: f32, point: f32) {
    let n = f.n(30, 14);
    let edge = Path::new(&RIM.iter().chain(&RIM[..1]).map(|q| v3(q[0] + point * 0.9 * bell((q[1] - 2.7) / 0.7) * ease(0.5, 2.0, q[0]), q[1] + point * 1.5 * bell((q[0] - 2.3) / 0.9) * ease(1.0, 2.4, q[1]), 0.0)).collect::<Vec<_>>());
    let mid = v3(1.18, 0.30, 0.0);
    // from the middle out: how far, how high it stands there, and where that is on the picture of it
    const OUT: [[f32; 2]; 10] = [[0.0, -0.30], [0.30, -0.34], [0.50, -0.04], [0.62, 0.16], [0.70, 0.06], [0.78, 0.12], [0.88, 0.40], [0.96, 0.38], [1.0, 0.16], [0.93, -0.28]];
    for s in 0..2 {
        let mk = m.make(Stuff::Skin, 0.45);
        let w = way(s);
        let root = l.bone(87f32.to_radians(), -0.72);
        // (it stands away from the head behind, and leans back)
        let turn = Quat::from_rotation_x(0.16) * Quat::from_rotation_y(w * 0.50);
        let k = size * 0.88 * (1.0 + l.s.old * 0.12 + l.s.masc * 0.05);
        m.grid(OUT.len(), n + 1, mk, |i, j| {
            let t = if w > 0.0 { 1.0 - j as f32 / n as f32 } else { j as f32 / n as f32 };
            let [r, h] = OUT[i];
            let q = mid + (edge.at(t) - mid) * r;
            // (flat at the lobe, and before the hole)
            let fold = ease(0.0, 0.10, t) * (1.0 - ease(0.60, 0.74, t));
            let h = if (2..9).contains(&i) { lerp(0.14, h, fold) } else { h };
            let p = v3(root.x * w, root.y, root.z) + turn * (v3(w * (h + 0.16), q.y, q.x) * k);
            (seat.put(p), skin.share(t, r.min(1.0)), Hold::one(b.head), Vec3::splat(if i == OUT.len() - 1 { 0.8 } else { 1.0 }))
        });
    }
}

/// The lashes over an eye, as far as they stand off it: a strip that is seen from the side and against the light, on a bone of its own, so that it comes down when a lid does. `open`, `reach`:
/// how high the eye is open and how far they go out past it; `uv`: their colour.
#[allow(clippy::too_many_arguments)]
pub fn lashes(m: &mut Mesh, l: &Lines, seat: &Seat, b: &Bones, f: Fine, lid: &dyn Fn(f32) -> Vec2, reach: f32, uv: Vec2) {
    let n = f.n(14, 7);
    for s in 0..2 {
        let mk = m.make(Stuff::Gloss, 0.0);
        let w = way(s);
        m.grid(2, n + 1, mk, |i, j| {
            let t = if w > 0.0 { j as f32 / n as f32 } else { 1.0 - j as f32 / n as f32 } * 2.0 - 1.0;
            let q = lid(t);
            let p = l.before(q.x, q.y);
            // (longer towards the temple, and in points)
            let tuft = 0.72 + 0.28 * ((t * 9.0).fract() * 2.0 - 1.0).abs();
            let long = reach * lerp(0.15, 1.0, ease(-0.9, 0.8, t)) * tuft;
            let out = i as f32 * long;
            let p = v3(p.x * w + w * out * 0.55 * ease(-0.2, 1.0, t), p.y + out * 0.42, p.z - 0.05 - out * 0.85);
            (seat.put(p), uv, Hold::one(b.lid[s]), Vec3::ONE)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Whatever somebody's genes make of it: a head is as high as it is said to be, the same on both sides, broadest at the temples and narrow at the chin, and nothing in it is torn.
    #[test]
    fn a_head_is_a_head() {
        let mut d = Dice::new(4);
        for i in 0..60 {
            let mut r = |a: f32| d.s() * a;
            let s = if i == 0 { Skull::default() } else { Skull { broad: r(1.0), cheek: r(1.0), jaw: r(1.0), chin_w: r(1.0), chin: r(1.0), nose: r(1.0), brow: r(1.0), soft: r(1.0).max(0.0), masc: r(1.0).max(0.0), kid: r(1.0).max(0.0), old: r(1.0).max(0.0), neck: [0.0; 2] } };
            let l = Lines::new(&s);
            let mut m = Mesh::default();
            let round = |a: f32, y: f32| (v3(3.4 * a.sin(), y, -3.4 * a.cos()), v3(a.sin(), 0.0, -a.cos()), Hold::one(0));
            head(&mut m, &l, &Seat { at: Vec3::ZERO, k: 1.0 }, &Bones::any(), Fine { k: 0.6 }, &Neck { at: &round, ring: -11.0 });
            // (what goes with the head alone: the neck under it is in the same mesh)
            let own: Vec<&Dot> = m.dots.iter().filter(|q| q.hold == Hold::one(Bones::any().head)).collect();
            let (lo, hi) = own.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), q| (a.min(q.p), b.max(q.p)));
            assert!((hi.x + lo.x).abs() < 0.01 && hi.x > 7.6 && hi.x < 9.4, "{s:?}: {lo} {hi}");
            assert!((hi.y - lo.y - TALL).abs() < 2.4, "{}", hi.y - lo.y);
            assert!(m.dots.iter().all(|q| q.p.is_finite()));
            let at = |y: f32| l.bone(l_angle(&l, y), y).x;
            assert!(at(-7.6) < l.bone(1.5, 0.0).x * 0.75, "a chin is narrower than what is over it");
            // the nose is the foremost of it
            let tip = m.dots.iter().min_by(|a, b| a.p.z.total_cmp(&b.p.z)).unwrap();
            assert!(tip.p.x.abs() < 1.0 && (-3.6..-1.4).contains(&tip.p.y), "{}", tip.p);
        }
    }
    /// As far round as the jaw is so low.
    fn l_angle(l: &Lines, y: f32) -> f32 {
        (0..90).map(|d| (d as f32).to_radians()).find(|a| l.low(*a) > y).unwrap_or(1.5)
    }
}
