//! Two wheels, and what holds the one to the other is a pair of arms.
//!
//! They run side by side from the crank up to the steering, and there both hands are shut round the collar in which it turns, one over the other, under their own chin. Everything else is plain iron:
//! what goes back from the crank to the hind wheel, the post of the saddle, the fork. Over either wheel lies one of the shoulders, bolted on as it came off, and on the front one stands the number. The
//! spokes are their own wire, thirty-six to a wheel. The head stands before the handlebar, over the front wheel, turns with it, and looks at the road.
//!
//! It is drawn in the pieces it is moved by (`Drawn::shape`): the frame, the fork with all that turns with it, a wheel, the crank, a pedal; each with its joint at nought, where `world/carts.rs` puts
//! such a piece of a bicycle. For a picture, a window or a little door it stands there whole, and with the head on it, which in the street is drawn as the head it is.
//!
//! Lengths are in the texels of whatever has wheels, 32 to the metre, from the ground under the middle, the front to -z.

use super::*;
use crate::body::face::FaceState;

pub const WHOLE_OF_IT: u8 = 0;
pub const FRAME: u8 = 1;
pub const FORK: u8 = 2;
pub const FRONT_WHEEL: u8 = 3;
pub const HIND_WHEEL: u8 = 4;
pub const CRANK: u8 = 5;
pub const PEDAL: u8 = 6;
/// The head by itself, for when there is nobody in it any more who would hold it up.
pub const HEAD: u8 = 7;

/// Where the front of it turns, and how far that leans back.
pub const STEM: ([f32; 3], f32) = ([0.0, 25.0, -12.2], 0.30);
/// The crank; how long its arms are, and how far out from the middle the pedals: there are two arms between them, side by side.
pub const HUB: [f32; 3] = [0.0, 10.0, 0.0];
pub const STEP: f32 = 6.4;
pub const TREAD: f32 = 6.0;
/// The two axles, along, and how large the wheels are.
pub const AXLES: [f32; 2] = [-18.0, 17.0];
pub const WHEEL: f32 = 11.0;
/// Where the end of the neck is, as long as the wheel is straight.
pub const NECK: [f32; 3] = [0.0, 31.2, -17.2];
const POST: [f32; 3] = [0.0, 23.0, 6.6];

/// Texels of a vehicle on the bench.
const U: f32 = T / 32.0;
fn on(p: Vec3) -> [f32; 3] {
    (p * U).into()
}
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// The way the steering stands, going up.
fn axis() -> Vec3 {
    Quat::from_rotation_x(STEM.1) * Vec3::Y
}
/// A point of the upright space of it in the leaning one of the fork.
fn leaned(p: Vec3) -> Vec3 {
    Quat::from_rotation_x(-STEM.1) * (p - Vec3::from(STEM.0))
}

pub(super) fn roadster(w: &mut Work) {
    match w.d.shape {
        FRAME => frame(w, Affine3A::IDENTITY),
        FORK => fork(w, Affine3A::IDENTITY),
        FRONT_WHEEL | HIND_WHEEL => wheel(w, Affine3A::IDENTITY, w.d.shape == HIND_WHEEL),
        CRANK => crank(w, Affine3A::IDENTITY),
        PEDAL => pedal(w, Affine3A::IDENTITY),
        HEAD => head(w, Affine3A::IDENTITY),
        _ => {
            let put = |p: [f32; 3]| Affine3A::from_translation(Vec3::from(p) / 32.0);
            frame(w, Affine3A::IDENTITY);
            fork(w, put(STEM.0) * Affine3A::from_rotation_x(STEM.1));
            if w.at(2) {
                wheel(w, put([0.0, WHEEL, AXLES[0]]) * Affine3A::from_rotation_x(0.3), false);
                wheel(w, put([0.0, WHEEL, AXLES[1]]), true);
                let turn = Affine3A::from_rotation_x(-0.9);
                crank(w, put(HUB) * turn);
                for s in [-1.0f32, 1.0] {
                    let p = Vec3::from(HUB) + turn.transform_vector3(v(0.0, s * STEP, 0.0)) + Vec3::X * s * TREAD;
                    pedal(w, put(p.into()));
                }
            }
            if w.at(4) { head(w, put(NECK)) }
            w.grip = put([0.0, 0.0, 0.0]);
        }
    }
}

// ------------------------------------------------------------------ arms

/// An arm that reaches from a cup to what its hand is shut round.
struct Reach {
    q: Bit,
    to: Affine3A,
}
/// From `s`, where the shoulder is to be, to a bar that goes through `p` along `a`, as thick as `r` from its middle to its outside, all in metres: with the elbow out towards `pole`, and as much bent as
/// that arm is too long for it. (One that is too short begins so much further on.) `off` is how much of it is cut away under the shoulder, in lengths of an upper arm.
fn reaching(l: &Limb, s: Vec3, p: Vec3, a: Vec3, pole: Vec3, r: f32, shut: [i16; 4], off: f32) -> Reach {
    let side = if l.seat == Seat::ArmL { -1.0f32 } else { 1.0 };
    let [_, ua, fa, ha, fi, th] = B::arm(side);
    let lump = Lump::from(*l);
    let shape = Figure::lump(&lump).shape();
    let rest = Rest::new(&shape);
    let (o1, o2) = ((rest.at(fa) - rest.at(ua)) / PX, (rest.at(ha) - rest.at(fa)) / PX);
    let hand = shape.arm_at(side).hand_len / PX;
    // ---- how the hand lies: along the bar with its back to the outside, its fingers forward, its thumb up
    let along = (p - s).normalize_or(Vec3::Y);
    let f = (along - a * along.dot(a)).normalize_or(Vec3::NEG_Z);
    let n = { let n = a.cross(f); n * (n.x * -side).signum() };
    let wrist = p - f * hand * 0.40 - n * (r + hand * 0.085);
    // ---- the elbow
    let whole = |t: f32| o1 + Quat::from_rotation_x(t) * o2;
    let far = (wrist - s).length();
    let (mut lo, mut hi) = (0.06f32, 2.7f32);
    for _ in 0..24 {
        let m = (lo + hi) * 0.5;
        if whole(m).length() > far { lo = m } else { hi = m }
    }
    let t = (lo + hi) * 0.5;
    let own = whole(t);
    let d = (wrist - s).normalize_or(Vec3::Y);
    let from = if far > own.length() { wrist - d * own.length() } else { s };
    let triad = |u: Vec3, v: Vec3| { let v = (v - u * v.dot(u)).normalize_or(u.any_orthonormal_vector()); Mat3::from_cols(u, v, u.cross(v)) };
    let m = triad(d, pole) * triad(own.normalize(), Vec3::Z).transpose();
    // ---- and the pose of it
    let deg = |i: usize| (shut[i] as f32).to_radians();
    let mut b = Bent::default();
    let (upper, bend) = (Quat::from_mat3(&m), Quat::from_rotation_x(t));
    b.rot[ua.i()] = upper;
    b.rot[fa.i()] = bend;
    let (x, y) = (n * -side, -f);
    b.rot[ha.i()] = (upper * bend).inverse() * Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
    b.rot[fi.i()] = Quat::from_rotation_z(-side * deg(2));
    b.rot[th.i()] = Quat::from_rotation_z(-side * deg(3)) * Quat::from_rotation_y(side * 30.0f32.to_radians() * shut[3] as f32 / 40.0);
    let q = loose_as(&lump, &b);
    let fr = Frames::solve(&rest, &b);
    let at = [ua, fa, ha, fi, th].map(|b| { let m = fr.0[b.i()]; Affine3A { translation: m.translation / PX - glam::Vec3A::from(q.mid), ..m } });
    let end = at[0] * Affine3A::from_translation(o1 * off);
    // (nothing is on it any more that was only fastened to it)
    let joint = |i: usize| Vec3::from(at[i].translation);
    let (body, mut holes) = husk::of_a_limb(&q.body, &[(ua.i() as u8, joint(0), joint(FARM)), (fa.i() as u8, joint(FARM), joint(HAND))]);
    let s = clipped(&body, &end, 0.0);
    let there = end.inverse();
    holes.retain(|g| there.transform_point3(g.at).y < -0.012);
    let r = round(&s, &end, -0.022, 0.004);
    let palm = at[HAND].inverse();
    let thick = s.pos.iter().map(|p| palm.transform_point3((*p).into())).filter(|p| p.y < -hand * 0.10 && p.y > -hand * 0.45 && p.z > -hand * 0.22).map(|p| p.x.abs()).fold(0.0, f32::max).clamp(0.006, 0.09);
    let to = Affine3A::from_translation(from - Vec3::from(at[0].translation));
    Reach { q: Bit { s, atlas: q.atlas, at, side, hand, thick, end, r, ids: [ua, fa, ha, fi, th].map(|b| b.i() as u8), holes }, to }
}

/// One of the shoulders as it came off, its hollow side down on something: so far round a wheel from the top of it, backwards, and so far out from its middle.
fn cap(w: &mut Work, l: &Limb, at: Affine3A, back: f32, out: f32) -> f32 {
    let q = bit(l, [0; 4], Share::All);
    let (lo, hi) = boxed(&q.s);
    let low = hi.y - 0.25 * (hi.y - lo.y);
    let s = halved(&q.s, Vec3::Y * low, Vec3::NEG_Y);
    if s.idx.is_empty() { return 0.0 }
    let (lo, hi) = boxed(&s);
    let o = l.seat.side();
    let mut s = halved(&s, Vec3::X * ((lo.x + hi.x) * 0.5 - o * (hi.x - lo.x) * 0.10), Vec3::X * -o);
    let (lo, hi) = boxed(&s);
    let inside = Vec3::new(if o > 0.0 { lo.x } else { hi.x }, (lo.y + hi.y) * 0.5, (lo.z + hi.z) * 0.5);
    let (up, on_) = (Vec3::Y, Vec3::NEG_Z);
    let m = Affine3A::from_mat3(Mat3::from_cols(up * o, on_, (up * o).cross(on_)));
    let to = at * Affine3A::from_rotation_x(back) * Affine3A::from_translation(Vec3::Y * out / 32.0) * m * Affine3A::from_translation(-inside);
    let mid = (lo.x + hi.x) * 0.5;
    for g in q.holes.iter().filter(|g| g.at.y > low + 0.01 && (g.at.x - mid) * o > 0.0) { w.hole(to * husk::at_a_hole(g), g.wide) }
    let (from, up_to) = (Vec3::new(mid, low, inside.z), Vec3::new(mid, hi.y, inside.z));
    let atlas = husk::marked(&mut s, &q.atlas, hash(w.d.no as u64, &[0xCA9, back.to_bits() as i64]), from, up_to, None, &[]);
    put_there(&mut s, &to);
    w.bits.push((s, atlas));
    (hi.x - lo.x) * 32.0
}

// ------------------------------------------------------------------ the pieces

/// All that does not turn: two arms, and behind them iron.
fn frame(w: &mut Work, at: Affine3A) {
    let k = w.k;
    let (hub, post) = (Vec3::from(HUB), Vec3::from(POST));
    let hind = v(0.0, WHEEL, AXLES[1]);
    let a = axis();
    let stem = Vec3::from(STEM.0);
    let arms: Vec<Limb> = w.arms().into_iter().take(2).copied().collect();
    // ---- the arms: whose are longer than the way there is stand out at the elbow, on either side of the wheel
    let mut hands: Vec<(f32, Reach)> = vec![];
    let mid = -1.6f32;
    for (i, l) in arms.iter().enumerate() {
        let s = if i == 0 && arms.len() > 1 { -1.0f32 } else { 1.0 };
        let shape = Figure::lump(&Lump::from(*l)).shape();
        let q = shape.arm_at(l.seat.side());
        let (long, fist) = (q.joint - q.wrist + 0.45 * q.hand_len, q.hand_len * 0.60);
        let heavy = ((long - 21.0) / 9.0).clamp(0.0, 1.0);
        // (the one over the other, as high as a fist is)
        let t = mid + s * fist * 0.52;
        let cup = hub + v(s * (1.9 + 1.3 * heavy), 0.8 + 4.6 * heavy, -0.6 - 4.4 * heavy);
        let pole = Vec3::new(s * (0.55 + 0.45 * heavy), -0.55 + 0.35 * heavy, -0.35 - 0.35 * heavy);
        let r = reaching(l, cup / 32.0, (stem + a * t) / 32.0, a, pole, 0.026, w.bend(l), 0.24);
        hands.push((s, r));
    }
    for (_, r) in &hands { w.limb(&r.q, at * r.to) }
    if w.at(1) {
        for (s, r) in &hands {
            // a cup that the shoulder ball sits in, two bolts through it, and iron from there to the crank
            let e = at * r.to * r.q.end;
            let (c, l) = (Vec3::from((r.to * r.q.end).translation) * 32.0, r.q.r);
            w.iron(e, |b| {
                let q = l * T;
                b.post(&ring(q + 0.25), -0.018 * T, 0.004 * T, k.trim);
                b.post(&ring(q + 0.55), 0.002 * T, 0.024 * T, k.metal);
                b.post(&ring(q * 0.72), 0.024 * T, 0.040 * T, k.metal);
                for z in [-1.0f32, 1.0] { b.cube([0.0, 0.013 * T, z * (q + 0.75)], [0.95, 0.95, 0.7], k.bare); }
            });
            w.iron(at, |b| { b.rod(on(c), on(hub + v(s * 1.7, 0.0, 0.0)), 1.7 * U, true, k.metal); });
        }
    }
    if w.at(1) {
        w.iron(at, |b| {
            let mut tube = |a: Vec3, c: Vec3, thick: f32, m: Mat| { b.rod(on(a), on(c), thick * U, true, m); };
            tube(hub, post, 1.6, k.metal);
            tube(post, v(0.0, 26.0, 7.4), 1.0, k.blade);
            for q in [-1.0f32, 1.0] {
                tube(hub + v(q * 1.5, 0.0, 0.6), hind + v(q * 1.9, 0.0, 0.0), 0.95, k.metal);
                tube(post + v(q * 0.9, -1.2, 0.2), hind + v(q * 1.9, 0.0, 0.0), 0.85, k.metal);
            }
            // the crank goes through this
            b.turned(on(hub), [0.0, 0.0, 90.0], |b| {
                let [x, y, z] = on(hub);
                b.moved([x, 0.0, z], |b| { b.post(&ring(1.55 * U), y - 2.9 * U, y + 2.9 * U, k.metal); for s in [-1.0f32, 1.0] { b.post(&ring(1.75 * U), y + s * 2.9 * U - 0.35, y + s * 2.9 * U + 0.35, k.trim); } });
            });
            // and this is what the hands are shut round
            let lean = STEM.1.to_degrees();
            b.turned(on(stem), [lean, 0.0, 0.0], |b| {
                let [x, y, z] = on(stem);
                b.moved([x, 0.0, z], |b| {
                    b.post(&ring(0.78 * U), y - 7.2 * U, y + 3.6 * U, k.blade);
                    for (at, h) in [(-7.2f32, 1.0f32), (3.4, 0.9)] { b.post(&ring(1.25 * U), y + at * U, y + (at + h) * U, k.trim); }
                });
            });
        });
        for (_, r) in &hands { pinned(w, &r.q, at * r.to) }
    }
    if w.at(2) {
        w.iron(at, |b| {
            // ---- a plain saddle
            b.cube(on(v(0.0, 26.9, 9.6)), [5.8 * U, 1.5 * U, 5.2 * U], k.wood);
            b.cube(on(v(0.0, 26.9, 5.0)), [2.5 * U, 1.3 * U, 4.8 * U], k.wood);
            b.cube(on(v(0.0, 25.8, 8.2)), [2.0 * U, 0.8 * U, 5.0 * U], k.metal);
            for x in [-1.6f32, 1.6] { b.rod(on(v(x, 25.6, 11.6)), on(v(x * 0.5, 24.6, 7.2)), 0.5, false, k.blade); }
            // the chain, and what keeps a coat out of it
            for (y, z) in [(3.0f32, 0.0f32), (-3.0, 0.0)] { b.rod(on(hub + v(3.3, y, z)), on(hind + v(2.4, y * 0.42, 0.0)), 0.42 * U, false, look::PITCH); }
            b.rod(on(hub + v(3.75, 3.7, -1.0)), on(hind + v(2.9, 2.0, 1.0)), 0.55 * U, false, k.metal);
        });
        guard(w, at * Affine3A::from_translation(hind / 32.0), [-62.0, 74.0], k.metal);
        // ---- something to put things in, or on
        rack(w, at);
        // ---- a cell, and the wire from it to whoever is up there
        let lit = w.d.awake;
        w.iron(at, |b| {
            b.cube(on(v(0.0, 15.4, 5.1)), [2.0 * U, 5.4 * U, 1.9 * U], k.metal);
            b.cube(on(v(0.0, 18.6, 5.9)), [1.2 * U, 0.7 * U, 1.1 * U], if lit { k.glow } else { look::PITCH });
            let wire = [v(0.6, 18.4, 5.4), v(1.3, 12.6, 2.6), v(2.7, 13.4, -1.6), v(2.5, 19.4, -7.4), v(1.5, 23.0, -11.0)];
            for p in wire.windows(2) { b.rod(on(p[0]), on(p[1]), 0.36, false, look::GREAT_WIRE); }
        });
    }
    if w.at(2) {
        if let Some(l) = arms.last() { cap(w, l, at * Affine3A::from_translation(hind / 32.0), 0.72, WHEEL + 1.0); }
        for (s, r) in &hands {
            let e = girth(&r.q, FARM, -0.03, 0.03);
            staples(w, at * r.to * r.q.at[FARM], e);
            // ---- what she still feels of that arm runs along the outside of it, from the collar to the crank, under two clips
            let put = |j: usize, up: f32, out: f32| -> Vec3 { let m = r.to * r.q.at[j]; let c = m.transform_point3(Vec3::Y * up); c * 32.0 + (Vec3::X * *s * 0.86 + Vec3::Y * 0.5).normalize() * (out * 32.0 + 0.25) };
            let (lower, upper) = (girth(&r.q, HAND, 0.05, 0.10), girth(&r.q, 0, -0.16, -0.10));
            let v = [Vec3::from(STEM.0) + axis() * 2.6 + Vec3::X * *s * 0.9, put(HAND, 0.02, lower * 0.9), put(HAND, 0.10, lower), put(FARM, 0.0, e), put(0, -0.13, upper), Vec3::from((r.to * r.q.end).translation) * 32.0 + Vec3::X * *s * (r.q.r * 32.0 + 0.4)];
            w.iron(at, |b| {
                for p in v.windows(2) { b.rod(on(p[0]), on(p[1]), 0.40, false, look::GREAT_WIRE); }
                for p in [v[2], v[4]] { b.cube(on(p), [0.9, 0.9, 1.1], k.trim); }
            });
        }
    }
}

/// So much of an iron band over a wheel, from one bearing to another in degrees, 0 on top and to the back counted as more; on two stays.
fn guard(w: &mut Work, hub: Affine3A, arc: [f32; 2], m: Mat) {
    let k = w.k;
    let n = ((arc[1] - arc[0]) / 17.0).round().max(2.0) as i32;
    let step = (arc[1] - arc[0]) / n as f32;
    let r = WHEEL + 0.95;
    w.iron(hub, |b| {
        for i in 0..n {
            let a = arc[0] + step * (i as f32 + 0.5);
            b.turned([0.0; 3], [a, 0.0, 0.0], |b| { b.cube([0.0, r * U, 0.0], [2.5 * U, 0.30 * U, r * step.to_radians() * 1.08 * U], m); });
        }
        for a in [arc[0] + 14.0, arc[1] - 12.0] {
            let p = Quat::from_rotation_x(a.to_radians()) * Vec3::Y * r;
            for s in [-1.0f32, 1.0] { b.rod(on(v(s * 1.7, 0.0, 0.0)), on(p + Vec3::X * s * 1.2), 0.36 * U, false, k.metal); }
        }
    });
}

/// What there is behind the saddle: wire, for a few things; for whoever was built to lift a rack that a sack goes on.
fn rack(w: &mut Work, at: Affine3A) {
    let k = w.k;
    let class = w.d.head.or(w.d.parts.first().copied()).map_or(super::super::Class::Basic, |l| l.class);
    let hind = v(0.0, WHEEL, AXLES[1]);
    let full = w.d.set.min(4) as f32 * 0.25;
    use super::super::Class::*;
    let (x, y, z0, z1, high) = match class { Labor => (7.6, 24.2, 11.4, 28.4, 1.6), Misc => (5.6, 24.0, 12.4, 25.2, 6.2), Basic => (4.8, 24.0, 12.4, 23.8, 5.2), _ => (3.9, 24.0, 12.4, 21.8, 4.2) };
    w.iron(at, |b| {
        let mut wire = |a: Vec3, c: Vec3, t: f32, m: Mat| { b.rod(on(a), on(c), t * U, false, m); };
        for s in [-1.0f32, 1.0] { wire(hind + v(s * 2.1, 0.0, 0.0), v(s * 2.1, y, hind.z + 2.6), 0.6, k.metal); wire(v(s * 0.9, 22.6, 7.0), v(s * 1.6, y, z0), 0.6, k.metal); }
        // the floor, the rim
        let n = if class == Labor { 7 } else { 4 };
        for i in 0..=n { let x0 = -x + 2.0 * x * i as f32 / n as f32; wire(v(x0, y, z0), v(x0, y, z1), if class == Labor { 0.75 } else { 0.42 }, k.metal); }
        let top = y + high;
        for (a, c) in [((-x, z0), (x, z0)), ((-x, z1), (x, z1)), ((-x, z0), (-x, z1)), ((x, z0), (x, z1))] {
            wire(v(a.0, top, a.1), v(c.0, top, c.1), 0.62, k.metal);
            wire(v(a.0, y, a.1), v(c.0, y, c.1), 0.5, k.metal);
            let steps = if class == Labor { 2 } else { 4 };
            for i in 0..steps { let q = (i as f32 + 0.5) / steps as f32; let (px, pz) = (a.0 + (c.0 - a.0) * q, a.1 + (c.1 - a.1) * q); wire(v(px, y, pz), v(px, top, pz), 0.34, k.metal); }
        }
        if class != Labor { for (a, c) in [((-x, z0), (x, z0)), ((-x, z1), (x, z1)), ((-x, z0), (-x, z1)), ((x, z0), (x, z1))] { wire(v(a.0, y + high * 0.5, a.1), v(c.0, y + high * 0.5, c.1), 0.34, k.metal); } }
        // (a parcel, and another on top of it)
        if full > 0.0 {
            let h = (high + 1.6).max(5.0) * full.max(0.45);
            b.cube(on(v(0.0, y + h * 0.5 + 0.3, (z0 + z1) * 0.5)), [x * 1.72 * U, h * U, (z1 - z0) * 0.80 * U], k.wood);
            b.cube(on(v(0.0, y + h * 0.5 + 0.3, (z0 + z1) * 0.5)), [x * 1.76 * U, h * 1.03 * U, 0.9 * U], k.wrap);
            if full > 0.6 { b.cube(on(v(x * 0.12, y + h + 1.9, (z0 + z1) * 0.5 + 0.6)), [x * 1.05 * U, 3.0 * U, (z1 - z0) * 0.52 * U], look::BONE); }
        }
    });
}

/// All that turns with the bars: they lean as the steering does.
fn fork(w: &mut Work, at: Affine3A) {
    let k = w.k;
    let l = leaned(v(0.0, WHEEL, AXLES[0]));
    let neck = leaned(NECK.into());
    let upright = Quat::from_rotation_x(-STEM.1);
    if w.at(1) {
        w.iron(at, |b| {
            let mut rod = |a: Vec3, c: Vec3, t: f32, m: Mat| { b.rod(on(a), on(c), t * U, true, m); };
            for q in [-1.0f32, 1.0] {
                rod(v(q * 1.75, -7.4, 0.0), l + v(q * 1.75, 0.0, 0.0), 1.05, k.metal);
                // the bars, leather round the ends of them, and a lever under each
                rod(v(q * 0.6, 5.6, 0.4), v(q * 8.2, 7.4, 0.6), 1.05, k.metal);
                rod(v(q * 8.2, 7.4, 0.3), v(q * 8.2, 7.4, 6.2), 1.0, k.metal);
                rod(v(q * 7.6, 6.6, 1.0), v(q * 6.5, 5.5, 4.8), 0.5, k.blade);
            }
            rod(v(0.0, -9.0, 0.0), v(0.0, 6.2, 0.0), 1.15, k.blade);
            for q in [-1.0f32, 1.0] {
                let p = v(q * 8.2, 7.4, 4.0);
                b.moved([p.x * U, p.y * U, 0.0], |b| { b.oct([0.0, 0.0], 0.92 * U, 6.4 * U, 1.8 * U, k.wood).draw(F::Round, |t, _| for u in 0..t.w { if u % 3 == 0 { for v in 0..t.h { t.lift(u, v, -1) } } }); b.oct([0.0, 0.0], 1.0 * U, 2.6 * U, 1.7 * U, k.wrap).draw(F::Round, turns); });
            }
            b.cube(on(v(0.0, -7.6, 0.0)), [5.0 * U, 1.3 * U, 1.7 * U], k.metal);
            // two pins, where the axle goes through
            for q in [-1.0f32, 1.0] { b.cube(on(l + v(q * 2.2, 0.0, 0.0)), [0.8 * U, 1.3 * U, 1.3 * U], k.bare); }
            // ---- the bracket that the neck stands on, before the bars
            b.rod(on(v(0.0, 3.2, 0.0)), on(neck + upright * v(0.0, -1.7, 0.9)), 1.35 * U, true, k.metal);
            b.rod(on(v(0.0, 5.6, 0.0)), on(neck + upright * v(0.0, -0.9, 1.6)), 0.8 * U, true, k.metal);
        });
        let r = neck_of(w.d.head.as_ref());
        w.iron(at * Affine3A::from_translation(neck / 32.0) * Affine3A::from_quat(upright), |b| {
            let q = r * T;
            b.post(&ring(q + 0.75), -1.9 * U, -0.75 * U, k.metal);
            b.post(&ring(q + 0.95), -0.85 * U, 0.15 * U, k.trim);
            b.post(&ring(q + 0.35), 0.15 * U, 0.55 * U, k.metal);
            for a in 0..6 { let a = a as f32 / 6.0 * std::f32::consts::TAU + 0.26; b.cube([a.sin() * (q + 1.05), -0.35 * U, a.cos() * (q + 1.05)], [0.7, 0.7, 0.7], k.bare); }
            // (what she knows of all this goes through here)
            for s in [-1.0f32, 1.0] { b.rod([s * (q + 0.2), -1.2 * U, q * 0.5], [s * 1.1 * U, -5.4 * U, (4.6 - 0.4 * s) * U], 0.36, false, look::GREAT_WIRE); }
        });
    }
    if w.at(2) {
        let hub = at * Affine3A::from_translation(l / 32.0) * Affine3A::from_quat(upright);
        guard(w, hub, [-34.0, 58.0], k.metal);
        let arms: Vec<Limb> = w.arms().into_iter().take(1).copied().collect();
        for a in &arms {
            let high = cap(w, a, hub, -0.16, WHEEL + 1.0);
            // ---- the number, on a plate that stands across the front of it
            if w.at(3) {
                let m = hub * Affine3A::from_rotation_x(-0.16) * Affine3A::from_translation(v(0.0, WHEEL + 1.5 + high * 0.25, -4.1) / 32.0) * Affine3A::from_rotation_x(0.16);
                number(w, m * Affine3A::from_rotation_y(std::f32::consts::PI), 0.092);
            }
        }
    }
}
/// How thick a neck is where it ends, metres.
fn neck_of(l: Option<&Limb>) -> f32 {
    let Some(l) = l else { return 0.045 };
    let q = loose_as(&Lump::from(*l), &Bent::default());
    round(&q.body, &q.root, -0.02, 0.012).clamp(0.025, 0.085)
}

/// Rubber, iron, and thirty-six spokes of somebody's own wire, each from one side of the hub to the rim and past the next one.
fn wheel(w: &mut Work, at: Affine3A, hind: bool) {
    let k = w.k;
    let tyre = Mat::new([0x1B1A1C, 0x1F1E20, 0x222124, 0x252427, 0x28272A, 0x2C2B2E]);
    w.iron(at, |b| {
        const N: i32 = 20;
        let p = |i: i32, r: f32, x: f32| { let a = i as f32 / N as f32 * std::f32::consts::TAU; [x * U, a.cos() * r * U, a.sin() * r * U] };
        for i in 0..N {
            let mut arc = |r0: f32, r1: f32, x: f32, m: Mat| { b.hull([p(i + 1, r0, -x), p(i + 1, r0, x), p(i + 1, r1, x), p(i + 1, r1, -x), p(i, r0, -x), p(i, r0, x), p(i, r1, x), p(i, r1, -x)], m); };
            // (plain, and the same all the way round)
            arc(WHEEL - 0.95, WHEEL, 0.80, tyre);
            arc(WHEEL - 1.55, WHEEL - 0.92, 0.55, k.metal);
        }
        b.turned([0.0; 3], [0.0, 0.0, 90.0], |b| {
            b.post(&ring(0.62 * U), -1.75 * U, 1.75 * U, k.blade);
            for s in [-1.0f32, 1.0] { b.post(&ring(1.05 * U), s * 1.15 * U - 0.22, s * 1.15 * U + 0.22, k.metal); }
            if hind { b.post(&ring(1.55 * U), -2.55 * U, -2.05 * U, k.blade); }
        });
        for i in 0..36 {
            // (nine to either side go forward, and nine go back)
            let s = if i % 2 == 0 { 1.0f32 } else { -1.0 };
            let rim = (i as f32 + 0.5) / 36.0 * std::f32::consts::TAU;
            let from = rim + if (i / 2) % 2 == 0 { 0.95 } else { -0.95 };
            b.rod(on(v(s * 1.1, from.cos() * 0.95, from.sin() * 0.95)), on(v(s * 0.12, rim.cos() * (WHEEL - 1.5), rim.sin() * (WHEEL - 1.5))), 0.17 * U, false, look::GREAT_WIRE);
        }
    });
}

/// A plate with teeth, and two arms.
fn crank(w: &mut Work, at: Affine3A) {
    let k = w.k;
    w.iron(at, |b| {
        b.turned([0.0; 3], [0.0, 0.0, 90.0], |b| {
            b.post(&ring(0.75 * U), -5.4 * U, 5.4 * U, k.blade);
            b.post(&ring(3.0 * U), -3.55 * U, -3.05 * U, k.metal);
            b.post(&ring(1.4 * U), -3.75 * U, -2.95 * U, k.trim);
        });
        for s in [-1.0f32, 1.0] {
            b.cube(on(v(s * 4.9, s * STEP * 0.5, 0.0)), [0.95 * U, (STEP + 1.4) * U, 1.3 * U], k.metal);
            b.cube(on(v(s * 4.9, s * STEP, 0.0)), [1.15 * U, 1.7 * U, 1.7 * U], k.metal);
        }
    });
}
fn pedal(w: &mut Work, at: Affine3A) {
    let k = w.k;
    w.iron(at, |b| {
        b.cube([0.0; 3], [3.0 * U, 0.9 * U, 3.3 * U], k.metal);
        for z in [-1.2f32, 1.2] { b.cube([0.0, 0.0, z * U], [2.7 * U, 1.25 * U, 0.75 * U], look::RUBBER); }
    });
}

/// The head, for whoever draws all of it at once. It does not smile.
fn head(w: &mut Work, neck: Affine3A) {
    let Some(l) = w.d.head else { return };
    let lump = Lump::from(l);
    let mut q = loose_as(&lump, &Bent::default());
    let to = neck * q.root.inverse();
    put_there(&mut q.body, &to);
    put_there(&mut q.face, &to);
    w.bits.push((q.body, q.atlas));
    w.face = Some((q.face, face_for_a_picture(w.d)));
}
/// The face that goes with it.
pub fn face_for_a_picture(d: &Drawn) -> Canvas {
    let Some(l) = d.head else { return Canvas::filled(1, 1, Rgb::BLACK) };
    crate::body::face::paint(&crate::droid::form::face_of(&Figure::lump(&Lump::from(l)), l.seed as u64), &grave(l.class))
}
/// How somebody looks who is part of something, as long as nobody asks them anything. (On a screen or a plate a mouth is one line, and a third of that is as much as it takes.)
pub(super) fn grave(c: super::super::Class) -> FaceState {
    use super::super::Class::*;
    let k = if matches!(c, Fembot | Nandroid) { 1.0 } else { 0.30 };
    FaceState { smile: -0.42 * k, wide: 0.12 * k, furrow: [-0.45 * k; 2], lid: [0.90; 2], brow: [0.04; 2], ..FaceState::default() }
}
