//! Shoes: an upper drawn over a last, a sole cut round it, and what holds it on.
//!
//! An upper is the same kind of thing as a foot is ([`crate::skin::Last`]): ring by ring from where one gets into it down to the toes. So everything that goes over it, a strap, laces, a cap,
//! knows where its surface is.

use super::bits::*;
use super::stuff::*;
use super::*;
use crate::bones::way;
use crate::skin::{self, Ring};

/// How high the shaft of somebody's boots is; or of whatever they have on their feet, if it has one at all.
pub fn shaft(b: &Body, p: &Piece) -> Option<f32> {
    let k = b.b.k;
    match p.how.shoe { Some(Shoe::Boot) => Some(p.leg.unwrap_or(24.0 * k).clamp(17.0 * k, b.j.knee.y - 3.0 * k)), Some(Shoe::Wraps) => Some(16.0 * k), Some(Shoe::Sneaker) => Some(11.5 * k), _ => None }
}
/// Does one see the foot in it?
fn open(s: Shoe) -> bool {
    matches!(s, Shoe::Sandal | Shoe::Geta | Shoe::Flat | Shoe::Heel | Shoe::Loafer | Shoe::Oxford | Shoe::Clog)
}

/// Feet, as far as one sees them, and socks.
pub fn feet(t: &mut Kit, o: &Outfit, lift: &mut Lift, flesh: &Flesh, nail: Hue) {
    let (b, k) = (t.b, t.k());
    let shoe = o.shoes.as_ref().and_then(|p| p.how.shoe);
    let seen = shoe.is_none_or(open);
    if let Some((c, high)) = &o.socks {
        let high = high.min(b.split - 3.0 * k);
        // (down to where a foot begins, or well into whatever that is in)
        let low = b.j.ankle.y + if seen { 4.0 } else { 2.0 } * k;
        let e = 0.20 * k;
        if high > low {
            let p = t.s.finer(46.0 * k, high - low + 0.4, 0.8);
            let d = p.dot();
            let c = *c;
            let knit = c.weave == Weave::Knit || c.weave == Weave::Plain;
            t.s.fill(&p, |x, v| { let y = high - v; let u = x / (46.0 * k); let mut q = c.at(x, v, d); if v < 2.6 * k { q = tone(q, if knit { -0.16 * (1.0 - ease(0.0, 0.4, ((x / 0.6).fract() - 0.5).abs() * 2.0)) } else { -0.14 }); q = Wash(c.trim(), stroke(v - 1.3 * k, 0.5 * k, 0.06 + d) * (c.print == Print::None) as i32 as f32 * 0.8).on(q); } close(q, b.leg_shade(u, y)) });
            for side in 0..2 {
                let mk = t.m.make(if knit { Stuff::Cloth } else { Stuff::Silk }, 0.8);
                // (held up by its own edge: the flesh gives a little over it)
                skin::leg(t.m, b, side, t.f, mk, CLOSE, &|_, y| e - 0.10 * k * bell((y - high + 0.8 * k) / (0.8 * k)), &|_| high, &|_| low, &|u, y, _| (p.uv(u * 46.0 * k, high - y), Vec3::ONE), Edge { thick: 0.14 * k, deep: 0.5 * k, on: [true, false, false, false] });
            }
            lift.lay_leg(|y| (y < high).then_some(e + 0.15 * k));
        }
        if seen { let base = c.base; let f = Flesh { base, deep: tone(base, -0.25), rose: base, line: tone(base, -0.5) }; let q = skin::foot_skin(t.s, &f, base); for side in 0..2 { skin::foot(t.m, b, side, t.f, &q, 0.0); } }
    } else if seen { let q = skin::foot_skin(t.s, flesh, nail); for side in 0..2 { skin::foot(t.m, b, side, t.f, &q, 0.0); } }
}

/// The surface of an upper: its rings, how far to the side its middle is, and how large it is.
struct Upper { r: Vec<Ring>, last: Last, x0: f32, k: f32, flat: f32 }
impl Upper {
    fn new(r: Vec<Ring>, b: &Body) -> Upper {
        Upper { last: Last::new(&r), r, x0: b.j.ankle.x, k: b.b.k * b.b.foot, flat: 0.62 }
    }
    /// A place on it: so far along from where one gets in to the toes, and so far round from above by the outside, radians; `off` off it.
    fn at(&self, side: usize, t: f32, a: f32, off: f32) -> Vec3 {
        let (up, lo) = (self.last.along(0, t, &self.r), self.last.along(1, t, &self.r));
        let (mid, half) = ((up + lo) * 0.5, (up - lo) * 0.5);
        let (sn, cs) = a.sin_cos();
        let down = ease(0.25, 0.55, t) * ease(0.1, -0.3, cs);
        let l = half.length().max(0.01);
        let q = mid + half * (spow(cs, lerp(0.94, self.flat, down)) * (1.0 + off / (self.k * l))) + Vec3::X * (spow(sn, lerp(0.94, 0.80, down)) * (self.last.wide_at(t) + off / self.k) + self.last.mid_at(t));
        v3((self.x0 + q.x * self.k) * way(side), q.y * self.k, q.z * self.k)
    }
    fn spot(&self, side: usize, t: f32, a: f32, off: f32) -> Spot {
        let (e, d) = (0.01, 0.06);
        let u = self.at(side, t, a + d, off) - self.at(side, t, a - d, off);
        let v = self.at(side, (t + e).min(1.0), a, off) - self.at(side, (t - e).max(0.0), a, off);
        let n = v.cross(u) * way(side);
        Spot::new(self.at(side, t, a, off), n, -v)
    }
}
/// What a place on a shoe follows.
fn hold(b: &Body, side: usize, p: Vec3) -> Hold {
    let (n, k) = (&b.n, b.b.k);
    let ball = b.j.ball.z;
    let kn = ease(b.j.knee.y + 5.2 * k, b.j.knee.y - 5.2 * k, p.y);
    let an = ease(b.j.ankle.y + 7.0 * k, b.j.ankle.y + 0.5 * k, p.y);
    let toe = ease(ball + 2.2 * k, ball - 2.2 * k, p.z) * ease(9.0 * k, 6.5 * k, p.y);
    Hold::many(&[(n.thigh[side], 1.0 - kn), (n.shin[side], kn * (1.0 - an)), (n.foot[side], kn * an * (1.0 - toe)), (n.toe[side], kn * an * toe)])
}

/// A sole: cut round the foot, with a heel, and hollow between the two. `low`: how thick it is before and behind; `out`: how far it stands out; `tread`: how deep what it stands on is cut.
#[allow(clippy::too_many_arguments)]
fn sole(t: &mut Kit, side: usize, z: [f32; 2], wide: &Curve, low: [f32; 2], gap: [f32; 2], out: f32, c: Hue, side_hue: Hue, tread: f32, hue2: Option<Hue>) {
    let b = t.b;
    let k = b.b.k * b.b.foot;
    let (x0, w) = (b.j.ankle.x, way(side));
    let p = t.s.finer(40.0, 4.2, 1.0);
    let d = p.dot();
    t.s.fill(&p, |x, v| {
        // (v: from the welt above down to the ground)
        let mut q = side_hue;
        if let Some(h) = hue2 { q = Wash(h, stroke(v - 1.5, 0.5, 0.06 + d)).on(q); }
        q = Wash(tone(side_hue, -0.5), 0.8 * stroke(v - 0.75, 0.10, 0.06 + d)).on(q);
        q = Wash(against(side_hue, 0.5), 0.6 * stitch(v - 0.42, x, 0.09, 0.62, 0.05 + d)).on(q);
        if tread > 0.0 && v > 2.7 { q = if (x / 1.55).fract() < 0.34 { tone(c, -0.75) } else { c }; }
        if v > 3.9 { q = tone(c, -0.3); }
        q
    });
    let mk = t.m.make(Stuff::Cloth, 0.9);
    let n = t.f.n(56, 26);
    // from the edge under the upper out over the welt, down, and in underneath
    const ROWS: [(f32, f32, f32); 7] = [(0.0, 0.0, 0.0), (0.03, 0.8, 0.25), (0.14, 1.0, 0.8), (0.55, 0.96, 2.0), (0.93, 0.92, 3.6), (1.0, 0.55, 3.95), (1.0, -6.0, 4.15)];
    t.m.grid(ROWS.len(), n + 1, mk, |i, j| {
        let f = (j % n) as f32 / n as f32 * TAU * if side == 1 { -1.0 } else { 1.0 };
        let (sf, cf) = f.sin_cos();
        let zz = lerp(z[0], z[1], 0.5 - 0.5 * cf);
        let u = ((zz - z[0]) / (z[1] - z[0])).clamp(0.0, 1.0);
        let (v, o, vv) = ROWS[i];
        let top = lerp(low[1], low[0], ease(0.18, 0.52, u));
        // (the hollow between the heel and the ball)
        let hollow = if gap[0] > 0.0 { gap[0] * ease(0.26, 0.31, u) * ease(0.56, 0.44, u) } else { 0.0 };
        let y = lerp(top + 0.25, hollow, v);
        let notch = if tread > 0.0 && v > 0.9 && (j % 2 == 0) { tread } else { 0.0 };
        let ww = (wide.at(u) + o * out - notch * 0.4).max(0.05) * if i == ROWS.len() - 1 { 0.1 } else { 1.0 };
        let zo = o.max(0.0) * out * -cf;
        let q = v3((x0 + sf.signum() * ww * sf.abs().powf(0.55) * k) * w, y * k, (zz - zo) * k);
        (q, p.uv((j as f32 / n as f32 * 39.0).min(39.9), vv), hold(b, side, q), Vec3::splat(if v >= 1.0 { 0.55 } else { 1.0 }))
    });
    let _ = gap[1];
}

pub fn shoes(t: &mut Kit, o: &Outfit, lift: &mut Lift) {
    let Some(p) = &o.shoes else { return };
    let (b, k) = (t.b, t.k());
    let Some(st) = p.how.shoe else { return };
    let (s, c) = (p.how, p.cloth);
    let fk = b.b.k * b.b.foot;
    let dark = lum(c.base) < 0.2;
    let seed = p.seed as i32;
    let trim_ = c.trim();
    let black = hex(0x1E1F24);
    let base = lift.clone();
    match st {
        Shoe::Geta => {
            for side in 0..2 {
                let uv = t.s.plain(hex(0xA9784A));
                let x = b.j.ankle.x * way(side);
                let mk = t.m.make(Stuff::Cloth, 0.8);
                let h = |p: Vec3| hold(b, side, v3(p.x, 0.0, p.z));
                t.m.block(v3(x, 2.1 * fk, -6.0 * fk), v3(9.2, 1.5, 25.5) * fk, glam::Quat::IDENTITY, 0.7 * fk, glam::Vec2::ONE, uv, &h, Vec3::ONE, mk);
                for z in [-10.5f32, 1.0] { t.m.block(v3(x, 0.75 * fk, z * fk), v3(8.8, 1.5, 2.2) * fk, glam::Quat::IDENTITY, 0.3 * fk, glam::Vec2::ONE, uv, &h, Vec3::splat(0.86), mk); }
                let hue = if (lum(c.base) - lum(c.second)).abs() > 0.18 { c.second } else { hex(0xB0282E) };
                let red = t.s.plain(hue);
                for q in [1.0f32, -1.0] { let path = [v3(x, 2.9 * fk, -13.6 * fk), v3(x + q * 1.7 * fk, 5.3 * fk, -9.4 * fk), v3(x + q * 4.1 * fk, 3.0 * fk, -3.0 * fk)]; let mk = t.m.make(Stuff::Silk, 0.8); ribbon(t.m, &path, t.f.n(12, 6), &|_| 1.3 * fk, 0.5 * fk, mk, &|_, _| red, &|q| hold(b, side, q), &|q| (q - v3(x, 0.0, q.z)).normalize_or(Vec3::Y)); }
            }
            return;
        }
        Shoe::Sandal => {
            let wide = Curve::new(&[(0.0, 0.2), (0.04, 2.0), (0.16, 3.1), (0.35, 3.1), (0.60, 3.9), (0.76, 4.1), (0.92, 3.2), (0.985, 1.5), (1.0, 0.2)]);
            for side in 0..2 {
                sole(t, side, [6.6, -18.6], &wide, [1.1, 1.5], [0.0, 0.0], 0.45, tone(c.base, -0.35), tone(c.base, -0.15), 0.0, None);
                let u = Upper::new(skin::BARE.to_vec(), b);
                let sk = t.strap_skin(c.base, 1.8 * k, false, c.worn);
                for (at, w) in [(0.80f32, 1.9f32), (0.52, 1.7), (0.18, 1.5)] {
                    let path: Vec<Vec3> = (0..=8).map(|i| u.at(side, at + 0.02 * (i as f32 / 8.0 - 0.5), lerp(-2.0, 2.0, i as f32 / 8.0), 0.25 * k)).collect();
                    let mk = t.m.make(Stuff::Leather, 0.75);
                    let mid = (path[0] + path[8]) * 0.5;
                    ribbon(t.m, &path, t.f.n(16, 8), &|_| w * k, 0.28 * k, mk, &|v, x| sk.share(x, v), &|q| hold(b, side, q), &|q| (q - mid).normalize_or(Vec3::Y));
                }
                let at = u.spot(side, 0.52, 0.7, 0.6 * k);
                let h = hold(b, side, at.p);
                t.buckle(&at.tilt(90.0), 1.6 * k, 1.9 * k, p.metal, &|_| h);
                let l = base.clone();
                for y in if p.has(Trim::Folds) { &[12.5f32, 17.0, 21.5][..] } else { &[12.0][..] } { t.strap_round(false, side, y * k, 1.5 * k, &|_, y| l.leg(y) + 0.02 * k, 0.26 * k, c.base, Stuff::Leather); }
            }
            return;
        }
        _ => {}
    }
    // ---- everything else has an upper: where one gets into it, and how it goes down to the toes
    let top = shaft(b, p);
    let boot = st == Shoe::Boot;
    let heeled = st == Shoe::Heel;
    let mut rings: Vec<Ring> = vec![];
    if let Some(y) = top.filter(|_| boot || st == Shoe::Wraps) {
        // the shaft, round the leg: as wide as what goes into it
        let n = (((y - 13.5 * k) / (3.2 * k)).ceil() as usize).max(1);
        for i in 0..n {
            let h = lerp(y, 13.5 * k, i as f32 / n as f32);
            let (w, f, r, m) = b.leg_at(h);
            let e = (base.leg(h).min(1.6 * k) + if boot { 0.55 } else { 0.15 } * k).max(if boot { 0.9 * k } else { 0.2 * k }) + if boot { 0.5 * k * ease(y - 5.0 * k, y, h) } else { 0.0 };
            rings.push([-(f + e) / fk, h / fk, (r + e) / fk, h / fk, (w + e) / fk, (m.x - b.j.ankle.x) / fk]);
        }
    }
    const BOOT: [Ring; 14] = [
        [-3.7, 12.6, 5.5, 12.2, 3.85, 0.0], [-4.1, 10.9, 5.4, 9.2, 3.90, 0.0], [-4.9, 9.7, 5.8, 6.8, 3.95, 0.0], [-5.8, 8.8, 6.7, 4.9, 3.95, 0.0], [-6.8, 8.1, 6.8, 3.5, 3.95, 0.0], [-7.8, 7.5, 4.8, 3.2, 3.95, 0.0], [-8.9, 6.95, 1.0, 2.95, 4.00, 0.0],
        [-10.2, 6.40, -3.4, 2.5, 4.16, 0.0], [-11.6, 5.95, -7.4, 2.2, 4.44, 0.0], [-13.3, 5.75, -10.6, 2.1, 4.64, 0.0], [-15.3, 5.55, -13.6, 2.15, 4.60, 0.0], [-17.1, 4.90, -16.0, 2.25, 4.10, 0.0], [-18.3, 3.85, -17.7, 2.4, 2.95, 0.0], [-18.7, 2.95, -18.6, 2.6, 1.1, 0.0],
    ];
    const LOW: [Ring; 11] = [
        [-4.6, 9.9, 5.2, 9.6, 3.30, 0.0], [-5.3, 9.2, 5.7, 6.6, 3.50, 0.0], [-6.2, 8.4, 6.6, 4.6, 3.60, 0.0], [-7.2, 7.6, 6.4, 3.2, 3.65, 0.0], [-8.4, 6.8, 2.0, 2.8, 3.75, 0.0], [-10.0, 6.0, -3.2, 2.5, 3.95, 0.0], [-11.8, 5.3, -7.6, 2.3, 4.25, 0.0],
        [-13.7, 4.9, -11.2, 2.2, 4.40, 0.0], [-15.6, 4.5, -14.2, 2.2, 4.20, 0.0], [-17.4, 3.8, -16.6, 2.3, 3.40, 0.0], [-18.3, 2.8, -18.2, 2.5, 1.2, 0.0],
    ];
    const COURT: [Ring; 9] = [
        [-9.4, 4.5, 5.5, 6.6, 3.20, 0.0], [-10.2, 4.4, 6.0, 4.9, 3.35, 0.0], [-11.2, 4.25, 6.2, 3.3, 3.40, 0.0], [-12.2, 4.05, 3.8, 2.6, 3.45, 0.0], [-13.4, 3.8, -2.0, 2.0, 3.55, 0.0], [-14.8, 3.5, -8.4, 1.2, 3.85, 0.0], [-16.3, 3.1, -13.2, 1.0, 3.60, 0.0], [-17.9, 2.4, -16.8, 1.0, 2.55, 0.0], [-18.9, 1.5, -18.8, 1.15, 0.9, 0.0],
    ];
    match st { Shoe::Boot | Shoe::Wraps => rings.extend(BOOT), Shoe::Sneaker | Shoe::Oxford | Shoe::Clog => rings.extend(LOW), _ => rings.extend(COURT) }
    if st == Shoe::Wraps { for r in &mut rings { if r[1] < 13.0 { r[1] -= 0.9; r[3] = (r[3] - 1.9).max(0.3); r[4] *= 0.90; } } }
    let up = Upper::new(rings, b);
    let (rows, cols) = (t.f.n(up.r.len() * 3, up.r.len() + 4), t.f.n(36, 18));
    // (where the shaft ends and the foot begins, and where the toes do, in shares of it)
    let n = (up.r.len() - 1) as f32;
    let foot = (up.r.len() - match st { Shoe::Boot | Shoe::Wraps => 14, Shoe::Sneaker | Shoe::Oxford | Shoe::Clog => 11, _ => 9 }) as f32 / n;
    let share = |t: f32| lerp(foot, 1.0, t);
    let long = { let mut l = 0.0; for w in up.r.windows(2) { l += (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]); } l * fk };
    let round_ = 32.0 * k;
    let mut folds = Folds::new(seed, round_);
    if boot && !s.plate && !s.fur { let y = top.unwrap_or(24.0 * k); let l = long * foot; folds.heaps.push([l * 0.35, l + 4.0 * k, 0.34 * k, 3.1 * k]); let _ = y; }
    let pt = t.s.finer(round_, long, 0.95);
    let d = pt.dot();
    let cap = match st { Shoe::Sneaker => hex(0xF0EEE8), _ => tone(c.base, if dark { 0.16 } else { -0.16 }) };
    let steel = s.plate;
    let line = against(c.base, 0.36);
    t.s.fill(&pt, |x, v| {
        let (u, w) = (x / round_, v / long);
        // (from above round by the outside: nought and one are above)
        let a = (u - (u + 0.5).floor()).abs() * round_;
        let f = ((w - foot) / (1.0 - foot)).max(0.0);
        let mut q = c.at(x, v, d);
        if c.print == Print::None && boot { q = tone(q, 0.05 * (0.5 - u.min(1.0 - u))); }
        if st == Shoe::Wraps { let r = (v + 0.34 * (x - round_ * 0.5).abs()) / (2.3 * k); return tone(Wash(tone(c.base, -0.6), 0.8 * bell((r.fract() - 0.02) / 0.10)).on(q), 0.10 * (hash(r.floor() as i32, 2, seed) - 0.5)); }
        if st == Shoe::Sneaker {
            // panels: a cap, a heel, a stripe down the side
            let heel = a > 11.0 * k && f < 0.34;
            if f > 0.80 { q = cap; } else if heel { q = trim_; }
            q = Wash(trim_, stroke((a - 8.5 * k) + (f - 0.45) * 16.0 * k, 1.1 * k, 0.06 + d) * (f > 0.2 && f < 0.7) as i32 as f32).on(q);
            q = seam(q, (f - 0.80) * 16.0 * k, d);
            q = sewn_line(q, line, a - 3.0 * k - 0.0 * f, v, d * (f < 0.66) as i32 as f32 + 9.0 * (f >= 0.66) as i32 as f32);
            return q;
        }
        // a cap over the toes, a counter behind the heel, and how it is sewn together
        let tc = (f - if heeled || st == Shoe::Flat { 2.0 } else { 0.74 }) * 15.0 * k - 1.6 * k * (1.0 - (a / (9.0 * k)).min(1.0).powi(2)) * 0.5;
        q = Wash(if steel { tone(c.base, 0.1) } else { cap }, ease(-d, d, tc)).on(q);
        q = sewn_line(q, line, tc, a, d);
        let hc = (a - 10.0 * k).min((f - 0.02) * 14.0 * k).min((0.40 - f) * 18.0 * k);
        if !heeled && st != Shoe::Flat { q = Wash(cap, 0.8 * ease(-d, d, hc)).on(q); q = sewn_line(q, line, hc, v, d); }
        if boot { q = sewn_line(q, line, v - 1.4 * k, x, d); q = seam(q, (u - 0.5) * round_, d); if f <= 0.0 { q = sewn_line(q, line, a - 3.4 * k, v, d); } }
        folded(q, folds.at(x, v).1)
    });
    let hue_sole = match st { Shoe::Sneaker => hex(0xEFEDE6), Shoe::Oxford | Shoe::Heel | Shoe::Flat | Shoe::Loafer => hex(0x2A2322), _ if dark => hex(0x17181C), _ => hex(0x2E2622) };
    for side in 0..2 {
        let mk = t.m.make(if s.fur { Stuff::Fur } else { c.weave.stuff() }, 0.9);
        t.m.cloth(rows + 1, cols + 1, mk, Edge { thick: 0.34 * k, deep: 1.6 * k, on: [true, false, false, false] }, |i, j| {
            let tt = i as f32 / rows as f32;
            let a = ((j % cols) as f32 / cols as f32 - 0.5) * TAU * if side == 1 { -1.0 } else { 1.0 };
            let u = j as f32 / cols as f32 - 0.5;
            // (the seam of it is behind, and below)
            let x = (if side == 1 { -u } else { u }).rem_euclid(1.0);
            let x = if j == 0 || j == cols { 0.5 } else { x };
            let q = up.at(side, tt, a, folds.at(x * round_, tt * long).0);
            (q, pt.uv(x * round_, tt * long), hold(b, side, q), Vec3::splat(lerp(1.0, 0.8, ease(0.3, -0.8, a.cos()) * ease(foot, foot + 0.2, tt))))
        });
        // ---- what it stands on
        let wide = match st {
            Shoe::Heel | Shoe::Flat | Shoe::Loafer => Curve::new(&[(0.0, 0.2), (0.03, 1.8), (0.12, 2.9), (0.30, 2.9), (0.48, 3.0), (0.66, 3.7), (0.78, 3.7), (0.91, 2.6), (0.98, 1.1), (1.0, 0.2)]),
            _ => Curve::new(&[(0.0, 0.3), (0.03, 2.3), (0.11, 3.6), (0.24, 3.9), (0.42, 3.9), (0.60, 4.4), (0.76, 4.65), (0.88, 4.2), (0.96, 2.9), (0.99, 1.6), (1.0, 0.3)]),
        };
        match st {
            Shoe::Boot => sole(t, side, [7.3, -19.3], &wide, [2.2, 3.4], [1.5, 0.0], 0.42, hue_sole, hue_sole, 0.5, None),
            Shoe::Sneaker => sole(t, side, [7.2, -19.0], &wide, [2.5, 3.3], [0.0, 0.0], 0.50, tone(hue_sole, -0.1), hue_sole, 0.25, Some(trim_)),
            Shoe::Oxford | Shoe::Clog => sole(t, side, [7.1, -18.9], &wide, [1.7, 2.8], [1.0, 0.0], 0.34, hue_sole, hue_sole, 0.0, None),
            Shoe::Heel => sole(t, side, [6.7, -19.3], &wide, [0.9, 2.7], [1.9, 0.0], 0.14, hue_sole, tone(c.base, -0.3), 0.0, None),
            Shoe::Wraps => sole(t, side, [6.7, -18.0], &wide, [0.5, 0.6], [0.0, 0.0], 0.05, hue_sole, hue_sole, 0.0, None),
            _ => sole(t, side, [6.7, -19.3], &wide, [1.0, 1.9], [0.7, 0.0], 0.16, hue_sole, hue_sole, 0.0, None),
        }
        // ---- what holds it on
        let strap = |t: &mut Kit, from: f32, to: f32, a: f32, wide: f32, hue: Hue, buckle: bool| {
            let sk = t.strap_skin(hue, wide * k, true, c.worn);
            let m = 12;
            let path: Vec<Vec3> = (0..=m).map(|i| { let f = i as f32 / m as f32; up.at(side, lerp(from, to, f), lerp(-a, a, f), 0.45 * k) }).collect();
            let mk = t.m.make(Stuff::Leather, 0.8);
            let near = |q: Vec3| { let mut b_ = (f32::MAX, 0usize); for (i, p) in path.iter().enumerate() { let d = (*p - q).length_squared(); if d < b_.0 { b_ = (d, i); } } let f = b_.1 as f32 / m as f32; up.spot(side, lerp(from, to, f), lerp(-a, a, f), 0.45 * k).z };
            ribbon(t.m, &path, t.f.n(26, 12), &|_| wide * k, 0.34 * k, mk, &|v, x| sk.share(x, (v * 1.6).fract()), &|q| hold(b, side, q), &near);
            if buckle {
                let f = 0.5 + 0.5 * 0.9 / a;
                let at = up.spot(side, lerp(from, to, f), 0.9, 0.80 * k);
                let h = hold(b, side, at.p);
                let m = p.metal;
                t.buckle(&at.tilt(if side == 1 { 90.0 } else { -90.0 }), wide * 1.15 * k, wide * 1.20 * k, m, &|_| h);
            }
        };
        if boot {
            let hue = tone(c.base, if dark { 0.14 } else { -0.24 });
            let fur = if s.fur { Some(hex(0xD8CCB6)) } else { p.fur };
            if let Some(f) = fur {
                let uv = t.s.finer(24.0, 6.0, 0.8);
                t.s.fill(&uv, |x, y| tone(f, (rough(x * 2.4, y * 0.9, 6) - 0.5) * 0.9));
                let mk = t.m.make(Stuff::Fur, 0.9);
                let (n, q) = (t.f.n(36, 18), 9);
                t.m.grid(q + 1, n + 1, mk, |i, j| { let a = ((j % n) as f32 / n as f32 - 0.5) * TAU * if side == 1 { -1.0 } else { 1.0 }; let e = -((i % q) as f32) / q as f32 * TAU; let s_ = up.spot(side, 0.02, a, 0.4 * k); let r = (1.5 + 0.7 * (rough((j % n) as f32 * 0.9, (i % q) as f32 * 1.3, 3) - 0.4)) * k; let pos = s_.p + s_.z * (e.cos() * r) + Vec3::Y * (e.sin() * r * 1.25); (pos, uv.share((j as f32 / n as f32 * 2.0).fract(), i as f32 / q as f32), hold(b, side, s_.p), Vec3::splat(lerp(0.78, 1.0, 0.5 + 0.5 * e.sin()))) });
            } else {
                // a padded edge
                let uv = t.s.plain(hue);
                let mk = t.m.make(c.weave.stuff(), 0.9);
                let (n, q) = (t.f.n(36, 18), 8);
                t.m.grid(q + 1, n + 1, mk, |i, j| { let a = ((j % n) as f32 / n as f32 - 0.5) * TAU * if side == 1 { -1.0 } else { 1.0 }; let e = -((i % q) as f32) / q as f32 * TAU; let s_ = up.spot(side, 0.015, a, 0.0); let pos = s_.p + s_.z * (e.cos() * 0.62 * k + 0.1 * k) + Vec3::Y * (e.sin() * 0.95 * k); (pos, uv, hold(b, side, s_.p), Vec3::ONE) });
            }
            if steel { super::trim::greave_boot(t, p, side, top.unwrap_or(24.0 * k)); } else {
                let laces = s.laced || !s.fur && !s.buttons && p.seed % 2 == 0;
                if laces {
                    // (crossed over a tongue, through eyes on either side)
                    let m = if top.unwrap_or(0.0) > 24.0 * k { 8 } else { 6 };
                    let (from, to) = (0.05, share(0.50));
                    let cord = if lum(c.base) > 0.6 { hex(0x4A4040) } else { hex(0xE2DACA) };
                    let uv = t.s.plain(cord);
                    for i in 0..m {
                        let (a0, a1) = (lerp(from, to, i as f32 / m as f32), lerp(from, to, (i as f32 + 1.0) / m as f32));
                        for q in [1.0f32, -1.0] {
                            let at = up.spot(side, a0, q * 0.40, 0.05 * k);
                            let h = hold(b, side, at.p);
                            t.button(&at, 0.46 * k, p.metal, true, &|_| h);
                            if i + 1 < m { let path: Vec<Vec3> = (0..=3).map(|e| { let f = e as f32 / 3.0; up.at(side, lerp(a0, a1, f), lerp(q * 0.40, -q * 0.40, f), (0.36 + 0.10 * (q > 0.0) as i32 as f32) * k) }).collect(); let mk = t.m.make(Stuff::Cloth, 0.6); let z = at.z; ribbon(t.m, &path, t.f.n(5, 3), &|_| 0.55 * k, 0.24 * k, mk, &|_, _| uv, &|q| hold(b, side, q), &|_| z); }
                        }
                    }
                    strap(t, share(0.10), share(0.10), 2.4, 2.3, hue, true);
                } else {
                    // straps and buckles up the shaft and over the instep
                    let y = top.unwrap_or(24.0 * k) / k;
                    let m = if y > 26.0 { 3 } else { 2 };
                    for i in 0..m { strap(t, lerp(0.10, foot, (i as f32 + 0.5) / m as f32), lerp(0.10, foot, (i as f32 + 0.5) / m as f32) + 0.02, 2.5, 2.2, hue, true); }
                    strap(t, share(0.16), share(0.24), 2.0, 2.4, hue, true);
                }
            }
            // (a loop behind to pull it on by)
            let at = up.spot(side, 0.03, PI, 0.55 * k);
            let h = hold(b, side, at.p);
            t.plate(&at.moved(0.0, 0.9 * k, 0.0), [1.5 * k, 3.6 * k, 0.5 * k], 0.2 * k, trim_, Stuff::Cloth, &|_| h);
        } else if st == Shoe::Sneaker || st == Shoe::Oxford {
            let cord = if lum(c.base) > 0.6 && st == Shoe::Oxford { hex(0x4A4040) } else if st == Shoe::Oxford { tone(c.base, -0.5) } else { hex(0xF2F0EA) };
            let uv = t.s.plain(cord);
            for i in 0..5 { let f = 0.05 + i as f32 * 0.105; let path: Vec<Vec3> = (0..=4).map(|e| up.at(side, share(f) + 0.012 * (e as f32 - 2.0), lerp(-0.52, 0.52, e as f32 / 4.0), 0.30 * k)).collect(); let z = up.spot(side, share(f), 0.0, 0.0).z; let mk = t.m.make(Stuff::Cloth, 0.6); ribbon(t.m, &path, t.f.n(6, 3), &|_| 0.75 * k, 0.26 * k, mk, &|_, _| uv, &|q| hold(b, side, q), &|_| z); }
        } else if st == Shoe::Flat || st == Shoe::Loafer || heeled {
            let hue = if st == Shoe::Loafer { tone(c.base, 0.16) } else { trim_ };
            if heeled { strap(t, share(0.06), share(0.06), 0.0001, 0.1, hue, false); let l = base.clone(); t.strap_round(false, side, 12.5 * k, 1.1 * k, &|_, y| l.leg(y) + 0.05 * k, 0.24 * k, c.base, Stuff::Leather); } else { strap(t, share(0.22), share(0.22), 1.5, 1.9, hue, false); let at = up.spot(side, share(0.22), 0.0, 0.8 * k); let h = hold(b, side, at.p); let m = p.metal; t.plate(&at, [2.4 * k, 0.8 * k, 0.4 * k], 0.15 * k, m, Stuff::Metal, &|_| h); }
        }
        if p.has(Trim::Plates) { let uv = t.s.plain(hex(0x9AA0AA)); let mk = t.m.make(Stuff::Metal, 0.7); let (r, n) = (t.f.n(8, 4), t.f.n(16, 8)); t.m.grid(r + 1, n + 1, mk, |i, j| { let q = up.at(side, share(lerp(0.74, 1.0, i as f32 / r as f32)), lerp(-2.0, 2.0, j as f32 / n as f32) * if side == 1 { -1.0 } else { 1.0 }, 0.28 * k); (q, uv, hold(b, side, q), Vec3::ONE) }); }
        if p.has(Trim::Litspine) { let uv = t.s.tinted(trim_, GLOW); let mk = t.m.make(Stuff::Glow, 0.3); for s_ in [1.0f32, -1.0] { let path: Vec<Vec3> = (0..=10).map(|i| up.at(side, share(0.05 + 0.085 * i as f32), s_ * 2.05, 0.2 * k)).collect(); ribbon(t.m, &path, t.f.n(18, 8), &|_| 0.5 * k, 0.2 * k, mk, &|_, _| uv, &|q| hold(b, side, q), &|q| v3(q.x - b.j.ankle.x * way(side), 0.0, 0.0).normalize_or(Vec3::X)); } }
    }
    let _ = black;
    if let Some(y) = top { lift.lay_leg(|q| (q < y).then(|| base.leg(q).min(1.6 * k) + 1.0 * k)); }
}
