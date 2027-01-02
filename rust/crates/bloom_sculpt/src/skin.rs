//! Skin: what is laid over a body, and what is painted on it.
//!
//! It is painted sparingly. One tone, and where blood is near the surface some red in it: elbows, knees, knuckles, the tips of fingers and toes; and where a bone or a fold lies close under it a
//! short thin stroke. Shade is a matter of the light.

use crate::body::*;
use crate::bones::*;
use crate::head::Fine;
use crate::math::*;
use crate::mesh::*;
use crate::paint::*;
use glam::{Vec2, Vec3};

/// The colours of somebody's skin: as it is, its shade, where blood is near, and what is drawn on it.
#[derive(Clone, Copy, Debug)]
pub struct Flesh {
    pub base: Hue,
    pub deep: Hue,
    pub rose: Hue,
    pub line: Hue,
}
impl Flesh {
    /// As it is so deep in the shade, 0..1: redder first, and then deeper.
    pub fn shaded(&self, d: f32) -> Hue {
        if d < 0.005 { return self.base; }
        Wash(self.deep, 0.62 * d).on(Wash(self.rose, 0.50 * d * (1.0 - 0.5 * d)).on(self.base))
    }
    pub fn of(base: Hue) -> Flesh {
        let q = lab(base);
        Flesh {
            base,
            deep: unlab(v3(q.x * 0.84, q.y + 0.035, q.z + 0.012)),
            rose: unlab(v3(q.x * 0.88, q.y + 0.085, q.z + 0.028)),
            line: unlab(v3((q.x * 0.54).min(0.50), 0.070, 0.042)),
        }
    }
}

/// How wide a limb or the trunk is unrolled, centimetres.
const ARM: f32 = 23.0;
const LEG: f32 = 46.0;
const TRUNK: f32 = 84.0;

/// Which parts of a body are to be seen at all: what is under something that is closed is not made.
#[derive(Clone, Copy, Debug)]
pub struct Bare {
    /// the trunk from one height down to another
    pub trunk: Option<(f32, f32)>,
    /// arms from so far along to the wrist, centimetres from the joint; nought is all of it
    pub arms: [Option<f32>; 2],
    /// and legs from one height down to another
    pub legs: [Option<(f32, f32)>; 2],
}

/// All of it but the head, the hands and the feet.
pub fn skin(m: &mut Mesh, s: &mut Sheet, b: &Body, c: &Flesh, f: Fine, bare: &Bare) {
    let k = b.b.k;
    let mk = m.make(Stuff::Skin, 0.85);
    if let Some((hi, lo)) = bare.trunk {
        // (it ends a little above where the head's own begins, and is the same there)
        let (top, low) = (b.ring() + 0.6 * k, lo.max(b.split - 1.0) - 0.5);
        let p = s.patch(TRUNK, top - low);
        paint_trunk(s, &p, b, c, top);
        let (r, n) = (f.n(64, 26), f.n(56, 28));
        let (hi, lo) = (hi.min(top), lo.max(b.split));
        let ys = spaced(hi, lo, r, &|y| even(b, y));
        let round = |j: usize| PI - j as f32 / n as f32 * TAU;
        let first = m.grid(ys.len(), n + 1, mk, |i, j| {
            // (seam behind; from their left to their right as one looks at them is from the right of the picture to the left)
            let a = round(j);
            let y = ys[i];
            let q = b.trunk(a, y, SKIN);
            let q = q - b.trunk_way(a, y, SKIN) * (b.sunk(q, y, a) * k);
            (q, p.uv((PI - a) / TAU * TRUNK, top - y), b.trunk_hold(q), Vec3::ONE)
        });
        // (and no line of its own where an arm covers it)
        for q in &mut m.dots[first as usize..] { if q.p.x.abs() > b.b.shoulder * 0.45 { q.line *= ease(0.15, 0.70, b.hole_at(q.p, q.p.y, 0.0)); } }
        // (where an arm begins the light goes on as if nothing had been taken in there)
        m.looks(first, ys.len(), n + 1, |i, j, _| Some(b.trunk_way(round(j), ys[i], SKIN)));
        // (closed below: one may look up there from under a hem)
        if lo <= b.split + 0.01 { floor(m, b, mk, s.plain(c.base), SKIN, 0.0, n); }
    }
    // (both sides are painted once, if there is as much to be seen of the one as of the other)
    let mut last: Option<(f32, f32, Patch)> = None;
    for side in 0..2 {
        let Some(from) = bare.arms[side] else { continue };
        let (w, _) = b.reach();
        let p = match last { Some((f, _, p)) if f == from && !s.apart => p, _ => { let p = s.patch(ARM, w + 2.0 - from); paint_arm(s, &p, b, c, from); p } };
        last = Some((from, 0.0, p));
        let first = arm(m, b, side, f, mk, SKIN, &|_, _| 0.0, &|_| from, &|_| w + 0.6 * k, &|u, s, _| (p.uv(u.min(1.0) * ARM, s - from), Vec3::ONE), RAW) as usize;
        // (no line where it grows out of the trunk)
        let n = f.n(28, 12) + 1;
        for (i, q) in m.dots[first..].iter_mut().enumerate().take(n * 7) { q.line *= ease(1.5, 6.0, (i / n) as f32); }
    }
    let mut last: Option<(f32, f32, Patch)> = None;
    for side in 0..2 {
        let Some((hi, lo)) = bare.legs[side] else { continue };
        let (top, low) = (hi.min(b.split), lo.max(b.j.ankle.y + 4.0 * k));
        if top <= low + 0.5 { continue; }
        let p = match last { Some((t, l, p)) if t == top && l == low && !s.apart => p, _ => { let p = s.patch(LEG, top - low); paint_leg(s, &p, b, c, top); p } };
        last = Some((top, low, p));
        leg(m, b, side, f, mk, SKIN, &|_, _| 0.0, &|_| hi.min(top), &|_| lo.max(low), &|u, y, _| (p.uv(u * LEG, top - y), Vec3::splat(1.0 - 0.10 * ease(b.split - 9.0 * k, b.split, y) * ease(SHARE - 0.02, 1.0, u))), RAW);
    }
}
/// Rows from a height down to another: closer together where `dense` says so.
pub fn spaced(hi: f32, lo: f32, n: usize, dense: &dyn Fn(f32) -> f32) -> Vec<f32> {
    const FINE: usize = 240;
    let at = |i: usize| lerp(hi, lo, i as f32 / FINE as f32);
    let mut sum = vec![0.0f32];
    for i in 0..FINE { let v = sum[i] + dense((at(i) + at(i + 1)) * 0.5).max(0.05); sum.push(v); }
    let all = sum[FINE];
    (0..n).map(|k| { let w = all * k as f32 / (n - 1) as f32; let i = sum.partition_point(|x| *x <= w).clamp(1, FINE) - 1; lerp(at(i), at(i + 1), ((w - sum[i]) / (sum[i + 1] - sum[i]).max(1e-6)).clamp(0.0, 1.0)) }).collect()
}
/// How close together rows are to be at a height of the trunk: as close on a slope as on a wall.
pub fn even(b: &Body, y: f32) -> f32 {
    let d = 0.4 * b.b.k;
    1.0f32.hypot((b.wide_at(y + d) - b.wide_at(y - d)) / (2.0 * d)) + 0.5 * bell((y - b.bust_y) / (7.0 * b.b.k))
}
/// The floor of a trunk, where the legs go out of it.
pub fn floor(m: &mut Mesh, b: &Body, mk: Make, uv: Vec2, f: Fit, off: f32, n: usize) {
    let mk = Make { smooth: m.fresh(), ..mk };
    let y = b.split;
    let mid = (b.trunk(0.0, y, f).z + b.trunk(PI, y, f).z) * 0.5;
    m.grid(3, n + 1, mk, |i, j| {
        let a = PI - j as f32 / n as f32 * TAU;
        let q = b.trunk_off(a, y, f, off);
        let t = i as f32 / 2.0;
        let p = v3(q.x * (1.0 - t), y - 1.2 * b.b.k * t, lerp(q.z, mid, t));
        (p, uv, b.trunk_hold(p), Vec3::splat(0.7))
    });
}

/// An arm, or a sleeve over one: `off` how far out it lies (told how far round and how far along), from one place on it to another, which may go wherever they like on their way round;
/// `at`: where on its picture that is, and its shade.
#[allow(clippy::too_many_arguments)]
pub fn arm(m: &mut Mesh, b: &Body, side: usize, f: Fine, mk: Make, fit: Fit, off: &dyn Fn(f32, f32) -> f32, from: &dyn Fn(f32) -> f32, to: &dyn Fn(f32) -> f32, at: &dyn Fn(f32, f32, Vec3) -> (Vec2, Vec3), e: Edge) -> u32 {
    let (w, el) = b.reach();
    let k = b.b.k;
    let n = f.n(28, 12);
    let (mut s0, mut s1) = (f32::MAX, f32::MIN);
    for i in 0..12 { let a = i as f32 / 12.0 * TAU; s0 = s0.min(from(a)); s1 = s1.max(to(a)); }
    let r = (((s1 - s0) / (w + 4.0) * f.n(56, 20) as f32).ceil() as usize).max(4);
    let share: Vec<f32> = spaced(s0, s1, r, &|s| 1.0 + 1.0 * bell((s - el) / (4.5 * k)) + 0.9 * bell((s - 3.0 * k) / (5.0 * k))).iter().map(|s| (s - s0) / (s1 - s0).max(1e-4)).collect();
    let round = |j: usize| (j % n) as f32 / n as f32 * TAU * if side == 1 { 1.0 } else { -1.0 } + PI;
    let first = m.cloth(r, n + 1, mk, e, |i, j| {
        // (from above: one sees them from outside, so it goes round the other way on the other side)
        let a = round(j);
        let s = lerp(from(a), to(a), share[i]);
        let t = b.arm_t(s);
        let p = b.arm(side, a, t, fit, off(a, s));
        // (the last column is the first once more, and lies at the other end of the picture)
        let turn = (a / TAU).rem_euclid(1.0);
        let turn = if j == n { if side == 1 { turn + 1.0 } else { turn } } else if j == 0 && side == 0 { turn + 1.0 } else { turn };
        let (uv, c) = at(turn, s, p);
        (p, uv, b.arm_hold(side, a, t, p), c)
    });
    // (and has the light of what it grows out of where it does)
    m.looks(first, r, n + 1, |i, j, _| {
        let a = round(j);
        let t = b.arm_t(lerp(from(a), to(a), share[i]));
        (t < 0.5).then(|| b.root_way(side, a, fit).lerp(b.arm_way(side, a, t.max(0.04), fit, off(a, t * b.arm_from())), ease(0.0, 0.5, t)))
    });
    first
}

/// A leg, or what is worn on one. The same, by heights; how far round is told 0..1, as `Body::leg` has it.
#[allow(clippy::too_many_arguments)]
pub fn leg(m: &mut Mesh, b: &Body, side: usize, f: Fine, mk: Make, fit: Fit, off: &dyn Fn(f32, f32) -> f32, hi: &dyn Fn(f32) -> f32, lo: &dyn Fn(f32) -> f32, at: &dyn Fn(f32, f32, Vec3) -> (Vec2, Vec3), e: Edge) -> u32 {
    let n = f.n(36, 16);
    let k = b.b.k;
    let all = b.split - b.j.ankle.y;
    let (mut y0, mut y1) = (f32::MIN, f32::MAX);
    for i in 0..12 { let u = i as f32 / 12.0; y0 = y0.max(hi(u)); y1 = y1.min(lo(u)); }
    let r = (((y0 - y1) / all * f.n(64, 22) as f32).ceil() as usize).max(4);
    let share: Vec<f32> = spaced(y0, y1, r, &|y| 1.0 + 0.9 * bell((y - b.j.knee.y) / (6.0 * k)) + 0.9 * bell((y - b.split) / (6.0 * k))).iter().map(|y| (y0 - y) / (y0 - y1).max(1e-4)).collect();
    m.cloth(r, n + 1, mk, e, |i, j| {
        let t = j as f32 / n as f32;
        let u = if side == 1 { 1.0 - t } else { t };
        let y = lerp(hi(u), lo(u), share[i]);
        let p = b.leg(side, u, y, fit, off(u, y));
        let (uv, c) = at(u, y, p);
        (p, uv, b.leg_hold(side, p), c)
    })
}

// -------------------------------------------------------------------------------------------------- what is painted on it
fn paint_trunk(s: &mut Sheet, p: &Patch, b: &Body, c: &Flesh, top: f32) {
    let k = b.b.k;
    let soft = p.dot();
    // (where an arm begins it has gone over into the arm's own colour, which is all one there)
    let dim = crate::cloth::Slow::new(b, top, top - p.high, |a, y| b.shade(a, y) * ease(0.02, 0.60, b.hole_at(b.trunk(a, y, SKIN), y, 0.0)));
    let arm = crate::cloth::Slow::new(b, top, top - p.high, |a, y| ease(0.02, 0.45, b.hole_at(b.trunk(a, y, SKIN), y, 0.0)));
    s.fill(p, |x, y| {
        let a = PI - x / TRUNK * TAU;
        let h = top - y;
        let (sx, front) = (b.wide_at(h) * spow(a.sin(), 0.88), a.cos());
        let ax = sx.abs();
        let mut q = c.shaded(dim.at(a, h));
        if h > b.ring() - 0.3 * k { return c.base; }
        // blood: at the throat, over the collarbones, where an arm begins
        q = Wash(c.rose, 0.14 * bell((h - b.b.top + 1.6 * k) / (2.4 * k)) * ease(-0.1, 0.5, front) * ease(b.ring(), b.ring() - 3.0 * k, h)).on(q);
        let own = arm.at(a, h);
        q = Wash(c.rose, 0.16 * own * bell((ax - b.b.chest) / (2.0 * k)) * bell((h - b.pit + 2.0 * k) / (3.0 * k))).on(q);
        if front > 0.0 {
            // the collarbones, and the hollow between them; and the two cords that run up from there to behind the ears
            let (t, bone) = b.bone_at(ax);
            let ends = ease(0.0, 0.14, t) * ease(0.92, 0.62, t) * b.b.grow * own;
            q = Wash(c.line, 0.40 * ends * stroke(h - bone + 0.10 * k, (0.07 + 0.16 * (t * PI).sin()) * k, 0.12 + soft)).on(q);
            q = Wash(c.rose, 0.10 * ends * bell((h - bone - 0.8 * k) / (1.1 * k))).on(q);
            q = Wash(WHITE, 0.30 * ends * stroke(h - bone - 0.42 * k, 0.26 * k, 0.4)).on(q);
            q = Wash(c.deep, 0.30 * bell(ax / (1.0 * k)) * bell((h - b.b.top + 2.0 * k) / (0.9 * k))).on(q);
            let up = (h - b.b.top + 2.4 * k) / (b.b.chin - b.b.top + 3.0 * k);
            let cord = lerp(0.9 * k, b.b.neck * 0.98, up.clamp(0.0, 1.0).powf(0.8));
            q = Wash(c.line, 0.22 * b.b.grow * stroke(ax - cord, 0.09 * k, 0.12 + soft) * ease(0.02, 0.20, up) * ease(0.62, 0.34, up)).on(q);
            // the navel
            let n = lerp(b.hip_y, b.b.waist_y, 0.62);
            q = Wash(c.line, 0.55 * bell(ax / (0.18 * k + soft * 0.4)) * bell((h - n) / (0.75 * k))).on(q);
            q = Wash(c.deep, 0.30 * bell(ax / (0.7 * k)) * bell((h - n + 0.3) / (1.1 * k))).on(q);
            // and the line down the middle of somebody who works
            q = Wash(c.deep, (0.10 + 0.30 * b.b.strong) * b.b.grow * stroke(ax, 0.30 * k, 0.9 * k) * ease(n + 2.0 * k, n + 7.0 * k, h) * ease(b.bust_y - 4.0 * k, b.bust_y - 9.0 * k, h)).on(q);
        } else {
            q = Wash(c.deep, 0.34 * b.b.grow * stroke(ax, 0.35 * k, 1.1 * k) * ease(b.hip_y + 8.0 * k, b.b.waist_y, h) * ease(b.b.top - 2.0 * k, b.pit - 2.0 * k, h)).on(q);
        }
        q
    });
}
fn paint_arm(s: &mut Sheet, p: &Patch, b: &Body, c: &Flesh, from: f32) {
    let (w, e) = b.reach();
    let k = b.b.k;
    let soft = p.dot();
    s.fill(p, |x, y| {
        // round from the outside by way of the front
        let y = y + from;
        let a = x / ARM * TAU;
        let (sn, cs) = a.sin_cos();
        let mut q = c.base;
        q = Wash(c.rose, 0.14 * bell((y - 7.0 * k) / (3.0 * k)) * ease(-0.2, 0.9, cs)).on(q);
        q = Wash(c.rose, 0.44 * bell((y - e - 0.4 * k) / (2.6 * k)) * ease(0.1, -0.8, sn)).on(q);
        q = Wash(c.rose, 0.10 * ease(w - 9.0 * k, w - 1.0 * k, y)).on(q);
        // the fold inside an elbow, and the point of it
        q = Wash(c.line, 0.20 * ease(0.80, 0.99, sn) * stroke(y - e + 0.25 * k * cs, 0.08, 0.10 + soft)).on(q);
        Wash(c.line, 0.22 * bell((a - 1.5 * PI - 0.35) / 0.22) * stroke(y - e - 0.9 * k, 0.12, 0.14 + soft)).on(q)
    });
}
fn paint_leg(s: &mut Sheet, p: &Patch, b: &Body, c: &Flesh, top: f32) {
    let k = b.b.k;
    let soft = p.dot();
    s.fill(p, |x, y| {
        let (u, h) = (x / LEG, top - y);
        // how far round it is from straight before, as a leg goes (`Body::leg`)
        let a = Body::leg_turn(u);
        let (front, v) = (a.cos(), h - b.j.knee.y);
        let side = a.sin() * 5.4 * k;
        let mut q = c.shaded(b.leg_shade(u, h));
        q = Wash(c.rose, 0.30 * bell(v / (4.0 * k)) * ease(0.1, 0.9, front)).on(q);
        q = Wash(c.rose, 0.24 * bell((v - 1.0 * k) / (3.4 * k)) * ease(-0.3, -0.9, front)).on(q);
        q = Wash(c.rose, 0.16 * ease(b.split - 14.0 * k, b.split, h) + 0.08 * ease(b.j.ankle.y + 12.0 * k, b.j.ankle.y + 5.0 * k, h)).on(q);
        // the kneecap: two short strokes under it and one over
        if front > 0.2 {
            let bow = |w: f32, y0: f32, r: f32| stroke(v - y0 + side * side * r, 0.11, 0.12 + soft) * ease(w, w * 0.55, side.abs());
            q = Wash(c.line, 0.34 * b.b.grow * bow(2.5 * k, -3.0 * k, -0.11 / k)).on(q);
            q = Wash(c.line, 0.20 * b.b.grow * bow(2.1 * k, 3.1 * k, 0.07 / k)).on(q);
            q = Wash(WHITE, 0.16 * bell(side / (1.7 * k)) * bell((v - 0.6 * k) / (1.6 * k))).on(q);
            // and the edge of the shin
            q = Wash(WHITE, 0.10 * bell(side / (0.9 * k)) * ease(-6.0 * k, -12.0 * k, v) * ease(-34.0 * k, -26.0 * k, v)).on(q);
        } else if front < -0.3 {
            q = Wash(c.line, 0.22 * b.b.grow * stroke(v - 0.9 * k + side * 0.05, 0.11, 0.12 + soft) * ease(3.2 * k, 1.4 * k, side.abs())).on(q);
            q = Wash(c.deep, 0.16 * bell(side / (0.9 * k)) * bell((v + 14.0 * k) / (6.0 * k)) * (0.4 + b.b.strong)).on(q);
        }
        q
    });
}

// -------------------------------------------------------------------------------------------------- fingers, and toes
/// A finger or a toe along its way: round at the end of it, a little thicker where its joints are. `wide`: how thick it is so far along, 0..1; `flat`: how deep it is for that; `face`: which
/// way its nail looks. What `at` is told: how far round it is from there, 0..1 by the thumb's side, and how far along.
#[allow(clippy::too_many_arguments)]
pub fn digit(m: &mut Mesh, path: &Path, mk: Make, f: Fine, wide: &dyn Fn(f32) -> f32, flat: f32, face: Vec3, flip: bool, end: f32, put: &dyn Fn(Vec3) -> Vec3, at: &dyn Fn(f32, f32) -> (Vec2, Hold, Vec3)) {
    let (n, c, cap) = (f.n(11, 6), f.n(14, 7), f.n(6, 3));
    // (so much of it is the round of its tip; or none at all, if it is cut off before that)
    let tip = if end < 1.0 { 0.0 } else { (1.45 * wide(1.0) / path.long).min(0.45) };
    let rows = n + if tip > 0.0 { cap } else { 0 };
    let fr = frames(path, 48, face);
    let mk = Make { smooth: m.fresh(), ..mk };
    m.grid(rows + 1, c + 1, mk, |i, j| {
        let (t, r) = if i <= n { let t = (1.0 - tip) * i as f32 / n as f32 * end; (t, wide(t)) } else {
            let q = (i - n) as f32 / cap as f32 * PI * 0.5;
            (1.0 - tip + tip * q.sin(), wide(1.0 - tip + tip * q.sin()) * q.cos().max(0.004))
        };
        let (x, z, _) = fr[((t * 47.0).round() as usize).min(47)];
        let a = ((j % c) as f32 / c as f32 - 0.5) * TAU * if flip { -1.0 } else { 1.0 };
        let u = j as f32 / c as f32;
        let (uv, h, tone) = at(if flip { 1.0 - u } else { u }, t);
        (put(path.at(t) + x * (a.sin() * r) + z * (a.cos() * r * flat)), uv, h, tone)
    });
}

// -------------------------------------------------------------------------------------------------- hands
/// A finger: where its knuckle is (towards the thumb, down the hand, out from the back of it), how long, how thick, and how far it is bent at each of its joints when nobody thinks of it,
/// degrees; and how far it stands off towards the thumb.
struct Finger { at: [f32; 3], long: f32, thick: f32, bend: [f32; 3], fan: f32 }
const FINGERS: [Finger; 4] = [
    Finger { at: [2.42, 8.05, 0.10], long: 7.0, thick: 0.83, bend: [9.0, 17.0, 11.0], fan: 2.6 },
    Finger { at: [0.86, 8.45, 0.22], long: 7.8, thick: 0.85, bend: [13.0, 23.0, 14.0], fan: 0.4 },
    Finger { at: [-0.72, 8.20, 0.16], long: 7.2, thick: 0.81, bend: [17.0, 26.0, 16.0], fan: -1.4 },
    Finger { at: [-2.18, 7.50, -0.02], long: 5.7, thick: 0.72, bend: [20.0, 28.0, 17.0], fan: -3.6 },
];
/// A hand without them, from the wrist down: how far down, half as wide and half as thick as it is there, and where the middle of that is.
const PALM: [[f32; 5]; 10] = [
    [-1.2, 1.96, 1.48, 0.0, 0.02], [0.3, 2.04, 1.42, 0.02, 0.02], [1.6, 2.32, 1.44, 0.08, -0.03], [3.0, 2.76, 1.48, 0.16, -0.10], [4.6, 3.08, 1.42, 0.20, -0.14], [6.2, 3.20, 1.26, 0.18, -0.13], [7.6, 3.18, 1.10, 0.14, -0.09], [8.7, 3.06, 0.98, 0.12, -0.10], [9.5, 2.74, 0.72, 0.10, -0.16], [9.85, 1.9, 0.24, 0.08, -0.22],
];

/// What covers a hand: how far out it lies, and its colours on a picture as `hand_skin` lays it out.
pub struct Glove<'a> {
    pub off: f32,
    pub skin: &'a Patch,
    pub stuff: Stuff,
    /// fingers that end half way
    pub short: bool,
}
/// The picture of a hand: the fingers one beside the other, round each of them across and along it down; and under them the palm.
pub fn hand_skin(s: &mut Sheet, c: &Flesh, nail: Hue) -> Patch {
    let p = s.finer(20.0, 18.0, 1.0);
    let soft = p.dot();
    s.fill(&p, |x, y| {
        let mut q = c.base;
        if y < 8.0 {
            let (u, v) = ((x / 4.0).fract(), y / 8.0);
            // (the back of it is in the middle)
            let back = (u - 0.5).abs() * 2.0;
            q = Wash(c.rose, 0.10 + 0.28 * ease(0.55, 1.0, v)).on(q);
            for j in [0.45f32, 0.75] { q = Wash(c.rose, 0.26 * bell((v - j) / 0.06) * ease(0.8, 0.1, back)).on(q); q = Wash(c.line, 0.20 * stroke((v - j) * 7.0, 0.06, 0.08 + soft) * ease(0.34, 0.06, back)).on(q); }
            // a nail, and the light on it
            let d = ((back * 1.75).powi(2) + ((v - 0.905) / 0.072).powi(2)).sqrt();
            q = Wash(c.line, 0.38 * stroke((d - 1.0) * 0.5, 0.06, 0.07 + soft)).on(q);
            q = Wash(nail, 0.9 * (1.0 - ease(0.86, 1.04, d))).on(q);
            q = Wash(WHITE, 0.55 * bell((u - 0.44) / 0.06) * bell((v - 0.90) / 0.030)).on(q);
        } else {
            let (u, v) = (x / 20.0, (y - 8.0) / 10.0);
            q = Wash(c.rose, 0.10).on(q);
            // knuckles on the back (the middle), and two lines in the palm (at both ends)
            let back = (u - 0.5).abs() * 2.0;
            for j in 0..4 { q = Wash(c.rose, 0.22 * bell((u - 0.38 - j as f32 * 0.08) / 0.026) * bell((v - 0.80) / 0.05)).on(q); }
            if back > 0.55 { q = Wash(c.line, 0.24 * (stroke((v - 0.60 - 0.20 * (u * 7.0).sin()) * 8.0, 0.08, 0.10 + soft) + stroke((v - 0.78 + 0.06 * (u * 9.0).cos()) * 8.0, 0.07, 0.10 + soft))).on(q); }
        }
        q
    });
    p
}
/// Where a hand is: how large a centimetre of it is, and the place of something on it, towards the thumb, down it, and out from its back.
pub fn hand_at(b: &Body, side: usize) -> (f32, impl Fn(Vec3) -> Vec3) {
    let k = b.b.k * b.b.hand;
    let (d, out) = b.arm_axes(side);
    let (w, _) = b.reach();
    let root = b.joint(side) + d * w + v3(0.0, 0.0, -0.40 * b.b.k);
    (k, move |p: Vec3| root + (v3(0.0, 0.0, -p.x) + d * p.y + out * p.z) * k)
}
/// A hand as it hangs: the palm towards the thigh, the thumb before.
pub fn hand(m: &mut Mesh, b: &Body, side: usize, f: Fine, g: &Glove) {
    let (k, put) = hand_at(b, side);
    let n = &b.n;
    let mk = m.make(g.stuff, 0.62);
    let off = g.off / k.max(0.2);
    let flip = side == 0;
    // ---- the palm
    let c = f.n(26, 12);
    m.grid(PALM.len(), c + 1, mk, |i, j| {
        let u = j as f32 / c as f32;
        let a = ((j % c) as f32 / c as f32 - 0.5) * TAU * if flip { -1.0 } else { 1.0 };
        let q = PALM[i];
        let (sn, cs) = a.sin_cos();
        // (the heel of it is thicker on the thumb's side, and its end goes round with the knuckles)
        let heel = 0.46 * bell((q[0] - 2.9) / 2.2) * ease(0.1, -0.9, cs) * ease(-0.4, 0.8, sn);
        let x = q[3] + spow(sn, 0.84) * (q[1] + off);
        let y = q[0] - 0.055 * (x - 0.9).powi(2) * ease(4.5, 8.3, q[0]);
        let z = q[4] + spow(cs, 0.88) * (q[2] + off + if cs < 0.0 { heel } else { 0.0 });
        let h = Hold::many(&[(n.farm[side], ease(0.8, -1.8, q[0])), (n.hand[side], ease(-1.8, 0.8, q[0]) * (1.0 - 0.40 * ease(6.6, 9.0, q[0]))), (n.fing[side], 0.40 * ease(6.6, 9.0, q[0]))]);
        (put(v3(x, y, z)), g.skin.uv(if flip { 1.0 - u } else { u } * 20.0, 8.05 + ((q[0] + 1.2) / 11.1).clamp(0.0, 1.0) * 9.9), h, Vec3::ONE)
    });
    // ---- the fingers, and the thumb
    for i in 0..5 {
        let (path, r) = if i < 4 {
            let q = &FINGERS[i];
            // each piece of it turned further in towards the palm than the one before; and it begins inside the hand
            let fan = q.fan.to_radians();
            let mut p = v3(q.at[0], q.at[1], q.at[2]);
            let mut v = vec![p - v3(fan.sin() * 1.5, 1.5, 0.02), p];
            let mut turned = 0.0f32;
            for (l, a) in [(0.47, q.bend[0]), (0.29, q.bend[1]), (0.24, q.bend[2])] {
                turned += a.to_radians();
                p += v3(fan.sin() * turned.cos(), turned.cos() * fan.cos(), -turned.sin()) * (l * q.long);
                v.push(p);
            }
            (Path::new(&v), q.thick)
        } else {
            (Path::new(&[v3(0.95, 1.1, -0.35), v3(2.25, 2.9, -0.78), v3(3.30, 4.9, -1.12), v3(3.92, 7.0, -1.30), v3(4.16, 8.9, -1.18)]), 0.90)
        };
        let end = if g.short { if i < 4 { 0.60 } else { 0.70 } } else { 1.0 };
        let wide = |t: f32| {
            let joints = 0.050 * (bell((t - 0.50) / 0.06) + bell((t - 0.77) / 0.05));
            let base = if i < 4 { lerp(1.02, 0.70, t.powf(1.25)) } else { lerp(1.34, 0.98, ease(0.0, 0.48, t)) * lerp(1.0, 0.72, ease(0.72, 1.0, t)) };
            r * (base + joints) + off
        };
        // (a thumb's nail looks away from the fingers)
        let face = if i < 4 { Vec3::Z } else { v3(0.62, -0.10, 0.78).normalize() };
        digit(m, &path, mk, f, &wide, 0.94, face, flip, end, &put, &|u, t| {
            let h = if i < 4 { Hold::two(n.hand[side], n.fing[side], ease(0.06, 0.36, t)) } else { Hold::two(n.hand[side], n.thumb[side], ease(0.10, 0.48, t)) };
            (g.skin.uv((i as f32 + 0.03 + u * 0.94) * 4.0, t * 7.95), h, Vec3::ONE)
        });
    }
}

// -------------------------------------------------------------------------------------------------- feet
/// Something between two lines, a top one and a bottom one: a foot, and every shoe. Ring by ring from the shin to the toes: where it is above and where below (backwards, up), half as wide
/// as it is there, and how far its middle is to the outside.
pub type Ring = [f32; 6];
pub const BARE: [Ring; 13] = [
    [-2.36, 12.0, 4.14, 12.0, 2.84, 0.0], [-2.66, 10.0, 4.26, 8.7, 2.94, 0.0], [-3.20, 8.65, 4.78, 5.8, 3.00, 0.0], [-3.95, 7.70, 5.62, 3.5, 2.96, 0.0], [-4.80, 6.95, 5.60, 1.3, 2.94, 0.0], [-5.70, 6.30, 4.10, 0.10, 2.96, 0.0], [-6.80, 5.65, 0.90, 0.02, 3.04, 0.0],
    [-8.20, 4.85, -3.0, 0.36, 3.22, 0.0], [-9.80, 4.00, -6.8, 0.36, 3.56, 0.0], [-11.4, 3.25, -10.0, 0.05, 3.86, 0.0], [-13.0, 2.60, -12.5, 0.02, 3.84, 0.0], [-14.3, 2.15, -14.2, 0.10, 3.50, 0.0], [-15.0, 1.55, -14.9, 0.55, 2.8, 0.0],
];
/// Where a place on such a thing is: `t` how far along the rings, 0..1, and `a` how far round from above, by the outside.
pub struct Last {
    rail: [Path; 2],
    wide: Curve,
    mid: Curve,
}
impl Last {
    pub fn new(r: &[Ring]) -> Last {
        let n = (r.len() - 1) as f32;
        let p = |i: usize| Path::new(&r.iter().map(|q| v3(0.0, q[i + 1], q[i])).collect::<Vec<_>>());
        let c = |i: usize| Curve::new(&r.iter().enumerate().map(|(j, q)| (j as f32 / n, q[i])).collect::<Vec<_>>());
        Last { rail: [p(0), p(2)], wide: c(4), mid: c(5) }
    }
    pub fn wide_at(&self, t: f32) -> f32 {
        self.wide.at(t)
    }
    pub fn mid_at(&self, t: f32) -> f32 {
        self.mid.at(t)
    }
    /// (`rows`: the same as they were written down, for the lines are walked by how long they are and not by their rings)
    pub fn along(&self, i: usize, t: f32, r: &[Ring]) -> Vec3 {
        // as far along the line as the ring is
        let n = r.len() - 1;
        let q = (t.clamp(0.0, 1.0) * n as f32).min(n as f32 - 1e-4);
        let (j, f) = (q as usize, q.fract());
        let len = |j: usize| { let mut l = 0.0; for w in r[..=j].windows(2) { l += (w[1][i * 2] - w[0][i * 2]).hypot(w[1][i * 2 + 1] - w[0][i * 2 + 1]); } l };
        let all = len(n).max(1e-4);
        self.rail[i].at(lerp(len(j), len(j + 1), f) / all)
    }
}
/// What a foot is painted with, and its toes.
pub fn foot_skin(s: &mut Sheet, c: &Flesh, nail: Hue) -> [Patch; 2] {
    let p = s.finer(26.0, 20.0, 0.8);
    let soft = p.dot();
    s.fill(&p, |x, y| {
        // along it across, and round it from the sole by the outside over the top and back down
        let (t, u) = (x / 26.0, y / 20.0);
        let top = 1.0 - (u - 0.5).abs() * 2.0;
        let mut q = c.base;
        q = Wash(c.rose, 0.08 + 0.28 * bell((t - 0.32) / 0.09) * ease(0.5, 0.1, top) + 0.16 * ease(0.74, 0.95, t)).on(q);
        // the bones of an ankle
        for (v, h) in [(0.30f32, 0.125f32), (0.70, 0.095)] { let d = ((u - v) * 20.0).hypot((t - h) * 30.0); q = Wash(c.rose, 0.26 * bell(d / 1.5)).on(q); q = Wash(c.line, 0.14 * stroke(d - 1.1, 0.10, 0.16 + soft) * ease(-0.2, 0.9, (t - h) * 30.0)).on(q); }
        q
    });
    let pt = s.finer(20.0, 4.0, 1.1);
    s.fill(&pt, |x, y| {
        let (u, v) = ((x / 4.0).fract(), y / 4.0);
        let back = (u - 0.5).abs() * 2.0;
        let mut q = Wash(c.rose, 0.22 + 0.16 * ease(0.5, 1.0, v)).on(c.base);
        let d = ((back * 1.55).powi(2) + ((v - 0.80) / 0.13).powi(2)).sqrt();
        q = Wash(c.line, 0.36 * stroke((d - 1.0) * 0.5, 0.06, 0.08 + soft)).on(q);
        q = Wash(nail, 0.9 * (1.0 - ease(0.86, 1.04, d))).on(q);
        Wash(WHITE, 0.45 * bell((u - 0.45) / 0.06) * bell((v - 0.79) / 0.05)).on(q)
    });
    [p, pt]
}
/// A bare foot, with its toes.
pub fn foot(m: &mut Mesh, b: &Body, side: usize, f: Fine, look: &[Patch; 2], lift: f32) {
    let k = b.b.k * b.b.foot;
    let (n, w) = (&b.n, way(side));
    let x0 = b.j.ankle.x;
    let mk = m.make(Stuff::Skin, 0.75);
    let [p, pt] = look;
    let ball = b.j.ball.z;
    let hold = |p: Vec3| {
        let h = (p.y - lift) / k;
        let an = ease(b.j.ankle.y + 4.0 * b.b.k, b.j.ankle.y - 1.5 * b.b.k, p.y - lift);
        let toe = ease(ball + 2.0 * k, ball - 2.0 * k, p.z) * ease(6.0, 4.0, h);
        Hold::many(&[(n.shin[side], 1.0 - an), (n.foot[side], an * (1.0 - toe)), (n.toe[side], an * toe)])
    };
    let put = |p: Vec3| v3((x0 + p.x * k) * w, p.y.max(0.0) * k + lift, p.z * k);
    let last = Last::new(&BARE);
    let (rows, cols) = (f.n(30, 14), f.n(28, 14));
    // (the first ring is the leg's own, so that one goes over into the other)
    let ring0 = |a: f32| { let (lw, lf, lb, lm) = b.leg_at(b.j.ankle.y + 4.0 * b.b.k); v3((lm.x - x0) / k + a.sin() * lw / k, 12.0, (lb - lf) * 0.5 / k - a.cos() * (lb + lf) * 0.5 / k) };
    m.grid(rows + 1, cols + 1, mk, |i, j| {
        let t = (i as f32 / rows as f32).powf(0.92);
        let u = j as f32 / cols as f32;
        let a = ((j % cols) as f32 / cols as f32 - 0.5) * TAU * if side == 1 { -1.0 } else { 1.0 };
        let (up, lo) = (last.along(0, t, &BARE), last.along(1, t, &BARE));
        let (mid, half) = ((up + lo) * 0.5, (up - lo) * 0.5);
        let (sn, cs) = a.sin_cos();
        // (flat underneath, where it stands)
        let flat = ease(0.30, 0.55, t) * ease(0.0, -0.3, cs);
        let q = mid + half * spow(cs, lerp(0.96, 0.62, flat)) + Vec3::X * (spow(sn, lerp(0.96, 0.80, flat)) * last.wide.at(t) * lerp(1.0, 0.93, flat) + last.mid.at(t));
        let q = ring0(a).lerp(q, ease(0.0, 0.12, t));
        let z = put(q);
        (z, p.share(t, if side == 1 { u } else { 1.0 - u }), hold(z), Vec3::ONE)
    });
    // toes: how far out, where the tip is, how thick, and how long they are
    const TOES: [[f32; 4]; 5] = [[-2.38, -17.5, 1.14, 4.6], [-0.70, -17.3, 0.80, 4.2], [0.60, -16.5, 0.74, 3.8], [1.78, -15.5, 0.69, 3.4], [2.80, -14.3, 0.64, 3.0]];
    for (i, t) in TOES.iter().enumerate() {
        let (r, z1) = (t[2], t[1] + t[3]);
        let path = Path::new(&[v3(t[0] * 0.94, 1.30 + r * 0.25, z1), v3(t[0], 1.20 + r * 0.24, t[1] + t[3] * 0.55), v3(t[0], 0.30 + r * 0.86, t[1] + t[3] * 0.18), v3(t[0], 0.06 + r * 0.74, t[1])]);
        digit(m, &path, mk, f, &|v| r * lerp(1.0, 0.86, v) * (1.0 - 0.10 * bell((v - 0.45) / 0.14)), 0.92, Vec3::Y, side == 1, 1.0, &put, &|u, v| (pt.uv((i as f32 + 0.03 + u * 0.94) * 4.0, v * 3.98), Hold::two(n.foot[side], n.toe[side], ease(0.0, 0.4, v)), Vec3::splat(lerp(0.9, 1.0, ease(0.1, 0.5, v)))));
    }
}
