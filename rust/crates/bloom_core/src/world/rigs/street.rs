//! What stands in the street with somebody in it: a light, a signal, and a post that one asks the way of.
//!
//! It began with the lamps. Somebody had to go round with a ladder, every evening and every morning; and then it was found that whoever is put into one lights it by themselves as soon as it gets dark, because they are
//! afraid of that. So a lamp has a back now, one bone on another, and a small door at the foot of it with a crank behind, and for a shade it has two hands. The light is in the palms. When they look down all of it
//! stoops, and somebody who only wanted to go home stands in a light that was meant for the road, and cannot see who it is that is looking at them.
//!
//! The signal has arms because everybody understands a hand. It holds up the one, and they stop, and holds out the other, and they go. With whichever has nothing to do it takes the face of whoever is up there and turns
//! it to where there is something to be seen. At first they did not always want to look. It has been given a coat, for the winter.
//!
//! And the post has all of the town in its belly, on a roll, and one long finger. One asks; the roll runs; the finger looks for it, and finds it, and taps. It has a trumpet as well that it holds out to people, for most
//! of them say very quietly where it is that they want to go. It has never sent anybody the wrong way, and it knows where all of them went.
//!
//! None of them has ever left where they stand. What there is to be afraid of is how glad they are to be of use.

use super::shapes::{Skin, OILED, RUB};
use crate::color::Rgb;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

pub use self::lamp::head_lamp;
pub use self::post::head_kiosk;
pub use self::signal::head_signal;

// ---------------------------------------------------------------------------------------- what all three of them are made with

/// A picture, and what colour it is painted.
type Paint = (&'static str, Rgb);

/// What a town of that people and that purse puts into its streets.
#[derive(Clone, Copy)]
struct Town {
    k: Skin,
    /// what is painted, and what it is lined with; what shines on it, and what colour its light is
    coat: Paint,
    lining: Paint,
    trim: Paint,
    light: Rgb,
    /// and of whatever it says with it; and of the coats of its servants
    sign: Rgb,
    cloth: Rgb,
}
impl Town {
    fn of(s: &Look) -> Town {
        let k = Skin::of(s);
        let (coat, lining, trim) = match (s.tier, k.kuro) {
            (0, false) => (("rust_plate", W), ("ceramic", hx(0xB0A080)), ("rust_plate", hx(0xE0C0A0))),
            (1, false) => (("ceramic", hx(0x5E7464)), ("ceramic", hx(0xD0C8B0)), ("steel", W)),
            (2, false) => (("ceramic", hx(0x3E6A54)), ("ceramic", hx(0xF0EADA)), ("brass", OILED)),
            (3, false) => (("ceramic", hx(0x28503F)), ("ceramic", hx(0xFFF8E8)), ("brass", W)),
            (_, false) => (("ceramic", hx(0x223452)), ("ceramic", W), ("gold", W)),
            (0, true) => (("rust_plate", hx(0xB0A8B8)), ("red_lacquer", hx(0x907070)), ("steel_dark", W)),
            (1, true) => (("steel_dark", W), ("red_lacquer", hx(0xC0A0A0)), ("steel_dark", W)),
            (2, true) => (("cladding_black", W), ("red_lacquer", hx(0xE0C0C0)), ("brushed", OILED)),
            (3, true) => (("cladding_black", W), ("red_lacquer", W), ("brushed", W)),
            (_, true) => (("ceramic", hx(0x2C2A36)), ("red_lacquer", W), ("gold", W)),
        };
        let sign = if k.kuro { s.one(701, &[hx(0x40E8FF), hx(0xFF5AA8), hx(0xA070FF)]) } else { hx(0x70A8FF) };
        let cloth = hx(match (s.tier, k.kuro) { (0, _) => 0x8A8874, (1, false) => 0x6A7E6E, (2, false) => 0x46745E, (3, false) => 0x2E5A48, (_, false) => 0x2A3E60, (1, true) => 0x4A4A52, _ => 0x34343E });
        Town { k, coat, lining, trim, cloth, light: if k.kuro { hx(0xC8F0FF) } else { hx(0xFFE4B0) }, sign }
    }
    fn bone(&self) -> Paint {
        (self.k.bone, self.k.tint)
    }
    fn iron(&self) -> Paint {
        (self.k.plate, self.k.coat)
    }
}

/// The other side of what is on the right of it.
fn side(v: Vec3, q: f32) -> Vec3 {
    Vec3::new(v.x * q, v.y, v.z)
}
/// The elbow of an arm that goes from there to there and is bent that way. Both lengths of it are the same: one that is not made like that turns over when it is folded up.
fn elbow(a: Vec3, b: Vec3, out: Vec3, long: f32) -> Vec3 {
    let d = b - a;
    let o = (out - d * out.dot(d) / d.length_squared()).normalize_or(Vec3::Z);
    (a + b) * 0.5 + o * (long * long - d.length_squared() * 0.25).max(0.0).sqrt()
}
/// The way round that it is seen from outside.
fn out(p: [Vec3; 4], mid: Vec3) -> ([Vec3; 4], f32) {
    let n = (p[1] - p[0]).cross(p[2] - p[1]) + (p[2] - p[1]).cross(p[3] - p[2]);
    (if n.dot((p[0] + p[1] + p[2] + p[3]) * 0.25 - mid) < 0.0 { [p[3], p[2], p[1], p[0]] } else { p }, 0.0)
}
/// A pipe through so many points whose ends are both in something else: `M::horn` without its caps.
fn pipe(m: &mut M, pts: &[Vec3], r: &[f32], n: usize, (t, c): Paint) {
    let way = |i: usize| (pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::Y);
    let mut x = way(0).any_orthonormal_vector();
    let rings: Vec<Vec<Vec3>> = pts.iter().enumerate().map(|(i, at)| {
        let w = way(i);
        x = (x - w * x.dot(w)).normalize_or(w.any_orthonormal_vector());
        let (z, r) = (x.cross(w), r[i.min(r.len() - 1)]);
        (0..n).map(|k| { let (s, c) = (k as f32 / n as f32 * TAU).sin_cos(); *at + (x * c + z * s) * r }).collect()
    }).collect();
    let mut from = 0.0;
    for i in 0..pts.len() - 1 {
        let (a, b, mid) = (&rings[i], &rings[i + 1], (pts[i] + pts[i + 1]) * 0.5);
        let l = (pts[i + 1] - pts[i]).length();
        let r = r[i.min(r.len() - 1)];
        m.faces(mid, Vec3::new(r, l * 0.5, r), Quat::from_rotation_arc(Vec3::Y, (pts[i + 1] - pts[i]).normalize_or(Vec3::Y)), t, c, (0..n).map(|k| { let j = (k + 1) % n; (out([b[k], a[k], a[j], b[j]], mid).0, from) }));
        from += l;
    }
}
/// A length of something square that gets narrower: so wide along `side` and so deep across it at each end. Where it begins it is in something else, and open; and so it is at the other
/// end, if there is next to nothing left of it there.
fn thorn(m: &mut M, a: Vec3, b: Vec3, wa: [f32; 2], wb: [f32; 2], side: Vec3, (t, c): Paint) {
    let w = (b - a).normalize_or(Vec3::Y);
    let x = (side - w * side.dot(w)).normalize_or(w.any_orthonormal_vector());
    let z = w.cross(x);
    let at = |o: Vec3, s: [f32; 2], i: usize| o + x * s[0] * [-0.5, 0.5, 0.5, -0.5][i] + z * s[1] * [-0.5, -0.5, 0.5, 0.5][i];
    let mid = (a + b) * 0.5;
    let mut v: Vec<_> = (0..4).map(|i| { let j = (i + 1) % 4; out([at(b, wb, j), at(a, wa, j), at(a, wa, i), at(b, wb, i)], mid) }).collect();
    if wb[0].min(wb[1]) > 0.3 {
        v.push(out([0, 1, 2, 3].map(|i| at(b, wb, i)), mid));
    }
    m.faces(mid, Vec3::new(wa[0].max(wb[0]), (b - a).length(), wa[1].max(wb[1])) * 0.5, Quat::from_mat3(&glam::Mat3::from_cols(x, w, -z)).normalize(), t, c, v);
}
/// The same, with an inside and an outside: a finger, a palm. `n` is where the inside looks; `end`: whether one sees the end of it.
#[allow(clippy::too_many_arguments)]
fn shell(m: &mut M, a: Vec3, b: Vec3, wa: [f32; 2], wb: [f32; 2], n: Vec3, back: Paint, palm: Paint, end: bool) {
    let w = (b - a).normalize_or(Vec3::Y);
    let n = (n - w * n.dot(w)).normalize_or(w.any_orthonormal_vector());
    let x = w.cross(n);
    // (inside to the left and to the right, and outside, where it is narrower)
    let at = |o: Vec3, s: [f32; 2], i: usize| o + x * s[0] * [-0.5, 0.5, 0.33, -0.33][i] + n * s[1] * [0.45, 0.45, -0.55, -0.55][i];
    let mid = (a + b) * 0.5;
    let q = |i: usize, j: usize| out([at(b, wb, j), at(a, wa, j), at(a, wa, i), at(b, wb, i)], mid);
    let (h, turn) = (Vec3::new(wa[0].max(wb[0]), (b - a).length(), wa[1].max(wb[1])) * 0.5, Quat::from_mat3(&glam::Mat3::from_cols(x, w, -n)).normalize());
    let tip = end.then(|| out([0, 1, 2, 3].map(|i| at(b, wb, i)), mid));
    m.faces(mid, h, turn, back.0, back.1, [q(1, 2), q(2, 3), q(3, 0)].into_iter().chain(tip));
    m.faces(mid, h, turn, palm.0, palm.1, [q(0, 1)]);
}
/// One bone of a back: a body with a waist, a wing to each side, and a spike. What it sits on closes it above and below.
fn vertebra(m: &mut M, at: Vec3, up: Vec3, big: f32, high: f32, (t, c): Paint) {
    let back = (Vec3::Z - up * up.z).normalize_or(Vec3::Z);
    let side = up.cross(back);
    let ring = |h: f32, k: f32| [(-0.62f32, 0.30f32), (0.0, 0.52), (0.62, 0.30), (0.46, -0.46), (-0.46, -0.46)].map(|(x, z)| at + up * high * h + (side * x + back * z) * big * k);
    let rings = [ring(-0.43, 1.0), ring(0.02, 0.78), ring(0.43, 0.94)];
    let v = rings.windows(2).flat_map(|w| (0..5).map(|i| { let j = (i + 1) % 5; out([w[1][i], w[0][i], w[0][j], w[1][j]], at) }).collect::<Vec<_>>());
    m.faces(at, Vec3::new(big * 0.6, high * 0.42, big * 0.5), Quat::IDENTITY, t, c, v);
    for q in LR {
        thorn(m, at + side * q * big * 0.42 + back * big * 0.2, at + side * q * big * 1.12 + back * big * 0.45 - up * high * 0.16, [high * 0.42, big * 0.34], [high * 0.10, 0.2], up, (t, c.scale(0.93)));
    }
    thorn(m, at + back * big * 0.35, at + back * big * 1.2 - up * high * 0.42, [big * 0.30, high * 0.46], [0.2, high * 0.14], side, (t, c.scale(0.88)));
}

/// A hand, as it is drawn: where its wrist is, which way the fingers go, which way the palm looks and on which side of it the thumb is; how large it is, and what it is made of outside
/// and in. Its joints begin at `first`: two to each finger, from the little one on, and then two for the thumb.
#[derive(Clone, Copy)]
struct Palm {
    first: u8,
    o: Vec3,
    f: Vec3,
    n: Vec3,
    thumb: Vec3,
    big: f32,
}
/// How long a finger is, how far along the palm it begins, and how far to the side of the thumb.
const DIGIT: [(f32, f32, f32); 4] = [(5.4, 6.0, -3.5), (6.6, 6.7, -1.2), (7.0, 6.9, 1.2), (6.2, 6.5, 3.5)];
impl Palm {
    fn draw(&self, m: &mut M, back: Paint, palm: Paint) {
        let Palm { first, o, f, n, thumb, big } = *self;
        let at = |along: f32, side: f32, deep: f32| o + (f * along + thumb * side + n * deep) * big;
        shell(m, at(0.2, 0.0, 0.0), at(3.0, 0.2, 0.1), [4.4 * big, 2.6 * big], [8.6 * big, 3.0 * big], n, back, palm, false);
        shell(m, at(2.6, 0.2, 0.1), at(6.8, 0.0, 0.0), [8.4 * big, 3.1 * big], [9.6 * big, 2.0 * big], n, back, palm, true);
        for (i, (l, y, x)) in DIGIT.into_iter().enumerate() {
            let id = first + i as u8 * 2;
            let (a, b) = (at(y, x, 0.0), at(y + l * 0.54, x * 1.06, 0.1));
            let c = b + (f * 0.95 + n * 0.31) * l * 0.5 * big;
            m.joint(id, a.into(), |m| {
                shell(m, a - f * 0.5 * big, b, [2.1 * big, 2.1 * big], [1.7 * big, 1.6 * big], n, back, palm, false);
                m.joint(id + 1, b.into(), |m| shell(m, b - f * 0.3 * big, c, [1.8 * big, 1.7 * big], [0.9 * big, 0.9 * big], n, back, palm, true));
            });
        }
        let (a, b) = (at(1.4, 3.0, 0.2), at(4.0, 6.2, 1.0));
        let c = b + (f * 0.80 + thumb * 0.45 + n * 0.4).normalize() * 3.6 * big;
        m.joint(first + 8, a.into(), |m| {
            shell(m, a - thumb * 0.8 * big, b, [3.0 * big, 2.4 * big], [2.1 * big, 1.8 * big], n, back, palm, false);
            m.joint(first + 9, b.into(), |m| shell(m, b - (b - a) * 0.08, c, [2.2 * big, 1.8 * big], [1.2 * big, 1.0 * big], n, back, palm, true));
        });
    }
    /// Turned so that the fingers go that way and the palm looks there.
    fn turned(&self, f: Vec3, n: Vec3) -> Quat {
        both(self.f, self.n, f, n)
    }
    /// It is put there on the arm of those three joints, and the fingers are bent; `stir` is what each does besides.
    fn put(&self, j: &mut Joints, arm: [u8; 3], h: Hand, stir: impl Fn(usize) -> f32) {
        j.reach(arm, h.at, h.elbow);
        j.face(arm[2], h.turn, 1.0);
        let bend = self.f.cross(self.n);
        for i in 0..4 {
            // (the last of them is the one that one points with)
            let (id, k, curl) = (self.first + i as u8 * 2, stir(i), if i == 3 { h.curl * (1.0 - h.point) } else { h.curl + (74.0 - h.curl) * h.point });
            j.turn(id, self.n, self.fan(i, h.fan)).turn(id, bend, curl + k);
            j.turn(id + 1, bend, curl * 1.15 + k * 0.6);
        }
        let over = (self.f * 0.6 + self.thumb * 0.8).cross(self.n);
        j.turn(self.first + 8, self.n, self.fan(6, h.fan)).turn(self.first + 8, over, h.thumb).turn(self.first + 9, over, h.thumb * 0.8);
    }
    /// How far a finger is out of the way of the others: away from the little one if they are spread, and up against them if they are shut.
    fn fan(&self, i: usize, by: f32) -> f32 {
        (i as f32 - 1.5) * by * self.n.cross(self.f).dot(self.thumb).signum()
    }
}
/// How one is held: where the wrist is and how the whole of it is turned against how it is drawn; how far the fingers are bent, and spread, and the thumb, degrees; and whether it points.
#[derive(Clone, Copy)]
struct Hand {
    at: Vec3,
    turn: Quat,
    curl: f32,
    fan: f32,
    thumb: f32,
    point: f32,
    /// which way the elbow is out
    elbow: Vec3,
}
impl Hand {
    fn to(self, o: Hand, k: f32) -> Hand {
        let l = |a: f32, b: f32| a + (b - a) * k;
        Hand { at: self.at.lerp(o.at, k), elbow: self.elbow.lerp(o.elbow, k), turn: self.turn.slerp(o.turn, k), curl: l(self.curl, o.curl), fan: l(self.fan, o.fan), thumb: l(self.thumb, o.thumb), point: l(self.point, o.point) }
    }
    /// From one to the other round somebody's head, and not through it: `mid` is the middle of that.
    fn round(self, o: Hand, k: f32, mid: Vec3) -> Hand {
        let (a, b) = (self.at - mid, o.at - mid);
        let way = Quat::IDENTITY.slerp(Quat::from_rotation_arc(a.normalize_or(Vec3::Y), b.normalize_or(Vec3::Y)), k);
        Hand { at: mid + way * a.normalize_or(Vec3::Y) * (a.length() + (b.length() - a.length()) * k), ..self.to(o, k) }
    }
    /// The same, on something that has moved.
    fn on(self, m: &Affine3A) -> Hand {
        Hand { at: m.transform_point3(self.at), elbow: m.transform_vector3(self.elbow), turn: (Quat::from_mat3a(&m.matrix3).normalize() * self.turn).normalize(), ..self }
    }
    /// So much further along the way its own fingers go.
    fn slid(self, p: &Palm, by: f32) -> Hand {
        Hand { at: self.at + self.turn * p.f * by, ..self }
    }
    /// Turned about the edge where the little finger is, so many degrees, as one opens a book.
    fn opened(self, p: &Palm, by: f32) -> Hand {
        let (axis, edge) = (self.turn * p.f, self.at - self.turn * p.thumb * 4.0 * p.big);
        let q = Quat::from_axis_angle(axis.normalize_or(Vec3::Y), by.to_radians());
        Hand { at: edge + q * (self.at - edge), turn: (q * self.turn).normalize(), ..self }
    }
}

/// Which way whoever is in it looks, or where whoever has come nearest is: degrees to the left and up, seen from `from`; and how much of that there is.
fn heeds(c: &Cue, from: Vec3) -> [f32; 2] {
    let Some(at) = c.look.filter(|_| c.seats[0].here && c.seats[0].awake > 0.5).or(c.eye) else { return [0.0; 2] };
    let d = at - from;
    let far = (d.x * d.x + d.z * d.z).sqrt();
    let near = 1.0 - ease(((far - 130.0) / 40.0).clamp(0.0, 1.0));
    let yaw = (-d.x).atan2(-d.z).to_degrees();
    // (what is behind it is behind it)
    let round = 1.0 - ease(((yaw.abs() - 80.0) / 80.0).clamp(0.0, 1.0));
    [yaw * near * round, d.y.atan2(far).to_degrees() * near * round]
}

// ---------------------------------------------------------------------------------------- the lamp

mod lamp {
    use super::*;

    // ---- the beats: it is lit
    const WIND: u8 = 1;
    const CHAFE: u8 = 2;
    const MISS: u8 = 3;
    const TAKE: u8 = 4;
    const SHADE: u8 = 5;
    // ---- it is put out
    const CUP: u8 = 6;
    const SHUT: u8 = 7;
    const PEEP: u8 = 8;
    const EYES: u8 = 9;
    const HOME: u8 = 10;
    // ---- and it has heard something down there
    const PRICK: u8 = 11;
    const STOOP: u8 = 12;
    const SEEK: u8 = 13;
    const FIND: u8 = 14;
    const RISE: u8 = 15;

    // ---- the joints
    const BACK: [u8; 2] = [1, 2];
    const COLLAR: u8 = 3;
    const RIBS: [u8; 2] = [4, 5];
    const ARM: [[u8; 3]; 2] = [[6, 7, 8], [9, 10, 11]];
    const FINGERS: [u8; 2] = [12, 22];
    const BULB: [u8; 2] = [32, 33];
    const CRANK: u8 = 34;
    const GULP: u8 = 35;
    const RAM: [u8; 2] = [36, 37];

    /// The end of the neck of whoever is up there; and where the back of it bends.
    const SEAT: Vec3 = Vec3::new(0.0, 90.0, 0.0);
    const BENDS: [Vec3; 2] = [Vec3::new(0.0, 35.0, -1.4), Vec3::new(0.0, 54.6, 1.9)];
    const SHOULDER: Vec3 = Vec3::new(7.0, 84.0, 6.6);
    const WRIST: Vec3 = Vec3::new(11.4, 108.6, 2.4);
    /// How far what burns is drawn in when it does not.
    const DEEP: f32 = 1.5;
    const CRANK_AT: Vec3 = Vec3::new(1.3, 7.2, -5.4);
    /// Two ends of the one tendon it has.
    const TENDON: [Vec3; 2] = [Vec3::new(-2.2, 39.0, 7.0), Vec3::new(-2.0, 74.0, 11.6)];

    /// The left of its hands, and the right, as they are drawn: over the crown, like a roof, and a little open towards the front.
    fn palm(i: usize) -> Palm {
        let q = LR[i];
        let tip = Quat::from_rotation_x(17f32.to_radians());
        Palm { first: FINGERS[i], o: side(WRIST, q), f: tip * Vec3::new(-q * 0.848, 0.53, 0.0), n: tip * Vec3::new(-q * 0.53, -0.848, 0.0), thumb: tip * Vec3::Z, big: 0.92 }
    }
    /// How far back the back is at that height: it stoops.
    fn bow(y: f32) -> f32 {
        let line = [(10.0f32, 0.0f32), (24.0, -1.4), (36.0, -1.4), (48.0, 0.6), (60.0, 3.0), (72.0, 5.0), (84.0, 4.4), (90.0, 3.0)];
        line.windows(2).find(|w| y <= w[1].0).map_or(3.0, |w| { let k = ease(((y - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0)); w[0].1 + (w[1].1 - w[0].1) * k })
    }
    /// The middle of its back at that height; and the pipe that runs up in front of it.
    fn spine(y: f32) -> Vec3 {
        Vec3::new(0.0, y, bow(y))
    }
    fn wind(y: f32) -> Vec3 {
        Vec3::new(1.1 * (y * 0.13).sin(), y, bow(y) - 4.4 + 0.012 * y)
    }

    pub fn head_lamp(m: &mut M, s: &Look, f: f32) {
        let t = Town::of(s);
        // ---- the foot of it: a box with a door, on four toes
        m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[5.8, 0.0], [5.6, 1.8], [4.7, 2.8], [4.5, 11.6], [2.8, 14.6]], 8, t.coat.0, t.coat.1);
        for i in 0..4 {
            let (a, c) = (i as f32 * 90.0 + 45.0).to_radians().sin_cos();
            let d = Vec3::new(a, 0.0, c);
            pipe(m, &[d * 3.6 + Vec3::Y * 11.0, d * 6.8 + Vec3::Y * 6.6, d * 7.8 + Vec3::Y * 2.0, d * 11.0], &[1.1, 1.8, 1.7, 0.5], 4, t.bone());
        }
        // (somebody comes round on Mondays and winds it. It winds itself, but nobody has told them)
        m.t(0.0, 3.0, -4.8, 5.2, 8.0, 0.8, t.lining.0, t.lining.1);
        m.t(0.0, 3.6, -5.2, 4.0, 6.8, 0.6, t.coat.0, t.coat.1.scale(0.8));
        m.joint(CRANK, CRANK_AT.into(), |m| {
            let o = CRANK_AT;
            thorn(m, o + Vec3::Z * 0.8, o - Vec3::Z * 1.6, [1.2, 1.2], [1.0, 1.0], Vec3::X, t.trim);
            thorn(m, o + Vec3::new(0.0, 0.5, -1.2), o + Vec3::new(0.0, -3.4, -1.2), [1.2, 0.6], [0.9, 0.6], Vec3::X, t.trim);
            thorn(m, o + Vec3::new(0.0, -3.0, -1.2), o + Vec3::new(0.0, -3.0, -3.6), [0.9, 0.9], [1.1, 1.1], Vec3::X, t.iron());
        });
        // ---- the back, in three lengths
        let length = |m: &mut M, from: f32, to: f32, bones: &[(f32, f32, f32)]| {
            for (y, big, high) in bones {
                vertebra(m, spine(*y), (spine(y + 2.0) - spine(y - 2.0)).normalize(), *big, *high, t.bone());
            }
            let mid = (from + to) * 0.5;
            pipe(m, &[from, mid, to].map(spine), &[2.1], 4, ("rubber", RUB));
            pipe(m, &[from - 0.5, mid, to + 0.5].map(wind), &[1.2], 4, (t.k.hose, hx(0x8A8890)));
        };
        length(m, 13.0, 35.0, &[(19.6, 7.2, 10.2), (29.8, 6.9, 9.9)]);
        // whose it is, and which of them
        let o = spine(47.0) - Vec3::Z * 5.4;
        m.joint(BACK[0], BENDS[0].into(), |m| {
            length(m, 35.0, 54.6, &[(39.8, 6.5, 9.7), (49.4, 6.2, 9.3)]);
            thorn(m, spine(47.0), o, [3.0, 3.0], [3.0, 3.0], Vec3::X, t.trim);
            m.t(o.x, o.y - 4.4, o.z - 0.3, 6.8, 8.8, 0.7, t.lining.0, t.lining.1);
            m.pic(o.x, o.y - 3.4, o.z - 0.68, 5.6, 4.0, [0.0; 3], "label", hx(0xE8E4D8));
            m.t(o.x, o.y + 1.4, o.z - 0.45, 5.6, 1.9, 0.7, t.coat.0, t.coat.1);
            // what one says it into, down here, and it comes out up there
            let e = Vec3::new(-6.6, 44.0, bow(44.0) - 3.6);
            pipe(m, &[spine(50.0) - Vec3::X * 2.0, e + Vec3::new(1.2, 3.8, 1.0), e, e - Vec3::Z * 2.0], &[0.9, 0.9, 1.0, 2.5], 5, t.trim);
            m.joint(BACK[1], BENDS[1].into(), |m| {
                length(m, 54.6, 85.5, &[(59.0, 5.9, 9.4), (68.4, 5.5, 9.0), (77.6, 5.2, 8.9)]);
                top(m, &t, f > 0.5);
            });
        });
        // ---- what pulls it up again when it has stooped, and what goes up in the pipe
        let [a, b] = TENDON;
        m.joint(RAM[0], a.into(), |m| pipe(m, &[a, a.lerp(b, 0.04), a.lerp(b, 0.62)], &[0.6, 1.2, 1.2], 5, t.iron()));
        m.joint(RAM[1], b.into(), |m| pipe(m, &[a.lerp(b, 0.12), a.lerp(b, 0.97), b], &[0.55, 0.55, 1.1], 4, ("brushed", W)));
        let o = wind(16.0);
        m.joint(GULP, o.into(), |m| pipe(m, &[o - Vec3::Y * 2.4, o, o + Vec3::Y * 2.4], &[1.1, 2.0, 1.1], 5, (t.k.hose, hx(0xB0A8A8))));
        // it has not rained for days
        let o = side(WRIST, 1.0) + Vec3::new(0.6, -1.6, 0.0);
        m.quick(Motion::Fall { by: 72.0, every: 5.3, at: 0.0 }, o.into(), |m| thorn(m, o + Vec3::Y * 0.6, o - Vec3::Y * 0.4, [0.2, 0.2], [0.5, 0.5], Vec3::X, ("ice", W)));
    }
    /// The shoulders of it, the collar, the ribs round that, and the hands over it.
    fn top(m: &mut M, t: &Town, on: bool) {
        for q in LR {
            pipe(m, &[Vec3::new(0.0, 83.0, 4.6), Vec3::new(q * 3.8, 85.4, 5.4), side(SHOULDER, q)], &[1.7, 1.2, 1.8], 5, t.bone());
        }
        m.joint(COLLAR, [0.0, 87.0, 0.6], |m| {
            m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[1.8, 83.0], [6.6, 88.2], [6.2, 89.0], [3.6, 89.0], [3.3, 89.7], [0.0, 89.7]], 8, t.trim.0, t.trim.1);
            // what goes up behind the head, and the ribs that come round from there: they are glass
            pipe(m, &[Vec3::new(0.0, 85.6, 4.6), Vec3::new(0.0, 90.0, 9.4), Vec3::new(0.0, 98.0, 11.0), Vec3::new(0.0, 106.0, 10.0), Vec3::new(0.0, 109.4, 8.4)], &[1.5, 1.7, 1.4, 1.2, 0.3], 5, t.bone());
            for (i, q) in LR.into_iter().enumerate() {
                m.joint(RIBS[i], [0.0, 98.0, 10.4], |m| {
                    for (n, y) in [92.0f32, 96.6, 101.2, 105.6].into_iter().enumerate() {
                        let wide = [9.6, 11.0, 11.2, 9.8][n];
                        let pts: Vec<Vec3> = [0.02f32, 0.24, 0.48, 0.74].iter().map(|k| { let (s, c) = (k * std::f32::consts::PI).sin_cos(); Vec3::new(q * s * wide, y - 1.8 * k * k, 0.4 + c * (wide - 0.6)) }).collect();
                        // (in Kurogane there is something in the glass)
                        m.glow = on && t.k.kuro;
                        pipe(m, &pts, &if m.glow { [0.7, 0.6, 0.6, 0.5] } else { [1.2, 1.1, 1.0, 0.7] }, 3, if m.glow { ("ceramic", t.sign) } else { ("glass", W) });
                        m.glow = false;
                    }
                });
            }
        });
        for i in 0..2 {
            arm(m, t, i, on);
        }
    }
    fn arm(m: &mut M, t: &Town, i: usize, on: bool) {
        let q = LR[i];
        let (a, c) = (side(SHOULDER, q), side(WRIST, q));
        let b = elbow(a, c, Vec3::new(q * 0.3, 0.0, 0.95), 14.6);
        let [s, e, w] = ARM[i];
        m.joint(s, a.into(), |m| {
            pipe(m, &[a - (b - a) * 0.12, a + (b - a) * 0.12, a + (b - a) * 0.5, b], &[0.6, 1.9, 1.0, 1.5], 5, t.bone());
            m.joint(e, b.into(), |m| {
                m.horn(&[(b - Vec3::X * 1.6).into(), (b + Vec3::X * 1.6).into()], &[1.6], 6, t.trim.0, t.trim.1);
                for k in LR {
                    pipe(m, &[b + Vec3::X * k * 0.8, c + Vec3::Z * k * 0.9], &[0.9, 0.7], 4, t.bone());
                }
                m.joint(w, c.into(), |m| {
                    let h = palm(i);
                    pipe(m, &[c - h.f * 1.6, c + h.f * 0.8], &[1.6, 1.9], 6, t.trim);
                    h.draw(m, t.coat, t.lining);
                    // what burns, in the middle of the palm: it is in there, and looks out when it is lit
                    let o = c + h.f * 3.9 + h.n * 1.4;
                    m.joint(BULB[i], o.into(), |m| {
                        let o = if on { o } else { o - h.n * DEEP };
                        let l = ("lamp_white", t.light);
                        m.glow = true;
                        shell(m, o - h.f * 2.3, o + h.f * 2.3, [5.0, 1.1], [5.0, 1.1], h.n, l, l, true);
                        m.glow = false;
                    });
                });
            });
        });
    }

    // ------------------------------------------------------------- what it does

    fn light(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = vec![Beat::of(WIND, r.below(3) as u8, r.range(1.7, 2.4))];
        let tries = 1 + r.below(3) as u8;
        for i in 0..tries {
            v.push(Beat::of(CHAFE, i, r.range(1.1, 1.9)));
            if i + 1 < tries {
                v.push(Beat::of(MISS, r.below(2) as u8, r.range(0.7, 1.2)));
            }
        }
        v.push(Beat::of(TAKE, r.below(2) as u8, r.range(1.7, 2.3)));
        // (it is a good deal of light, all at once, for whoever has it in their eyes)
        if load.awake && r.chance(0.8) || load.soul && !load.awake {
            v.push(Beat::of(SHADE, r.below(2) as u8, r.range(2.2, 3.6)));
        }
        v
    }
    fn dark(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = vec![Beat::of(CUP, r.below(2) as u8, r.range(1.9, 2.7)), Beat::of(SHUT, r.below(3) as u8, r.range(1.0, 1.4))];
        for _ in 0..r.below(3) {
            v.push(Beat::of(PEEP, r.below(2) as u8, r.range(0.9, 1.5)));
        }
        if load.awake || r.chance(0.3) {
            v.push(Beat::of(EYES, r.below(2) as u8, r.range(2.4, 3.6) + 1.2 * load.fear));
        }
        v.push(Beat::new(HOME, r.range(1.7, 2.3)));
        v
    }
    fn look(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let hand = r.below(2) as u8;
        let mut v = vec![Beat::of(PRICK, r.below(3) as u8, r.range(0.9, 1.5))];
        if load.soul && !load.awake {
            // (it has to hear that twice)
            v.push(Beat::of(PRICK, r.below(3) as u8, r.range(0.8, 1.2)));
        }
        v.push(Beat::of(STOOP, hand, r.range(2.4, 3.2)));
        for _ in 0..1 + if load.fear > 0.6 { 0 } else { r.below(2) } {
            v.push(Beat::of(SEEK, hand | (r.below(2) as u8) << 1, r.range(2.0, 3.4)));
        }
        // (nor does it look for long, if whoever is up there would rather not)
        v.push(Beat::of(FIND, hand, (r.range(1.8, 3.8) * (1.0 - 0.4 * load.fear)).max(1.7)));
        v.push(Beat::of(RISE, hand, r.range(2.8, 3.6)));
        v
    }
    fn feels(b: &Beat) -> Touch {
        match b.what {
            WIND | MISS | PRICK => Touch::Waits,
            TAKE => Touch::Charged,
            SHADE | EYES => Touch::Held,
            CUP => Touch::Looked,
            STOOP | RISE => Touch::Carried,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------- how it stands

    /// How brightly it burns.
    fn lit(c: &Cue) -> f32 {
        let on = if c.full > 0.5 { 1.0 } else { 0.0 };
        let k = c.k;
        match c.beat.what {
            WIND | MISS => 0.0,
            // it glimmers between the fingers, and goes out again if it was not the last time
            CHAFE => (0.10 + 0.24 * k) * (c.since() * 9.0).sin().abs() * c.over(0.12, 0.6, 0.94, 1.0),
            TAKE => c.from(0.0, 0.12) * 0.6 + 0.4 * c.from(0.2, 0.9) + 0.25 * hump(c.from(0.0, 0.3)),
            SHUT => 1.0 - 0.86 * c.from(0.45, 0.72) - 0.14 * c.from(0.8, 1.0),
            PEEP => 0.18 * c.over(0.15, 0.35, 0.6, 0.85),
            CUP | SHADE => 1.0,
            EYES | HOME => 0.0,
            _ => on * (1.0 - 0.04 * c.sway(1.7, 0.0) * c.sway(0.23, 0.1)),
        }
    }
    /// What it has heard, down there: whoever has come near, or nobody.
    fn spot(c: &Cue) -> Vec3 {
        let nobody = Vec3::new(12.0 - 24.0 * c.die(3), 8.0, -52.0);
        let Some(e) = c.eye else { return nobody };
        // (it does not turn its back to the street for anybody)
        let (far, round) = (e.x.hypot(e.z), e.x.atan2(-e.z).clamp(-0.85, 0.85));
        nobody.lerp(Vec3::new(round.sin() * far, e.y, -round.cos() * far), 1.0 - ease(((far - 110.0) / 60.0).clamp(0.0, 1.0)))
    }
    /// How far down it is, at the hips and at the shoulders: when it gets up it does so from below.
    fn stoops(c: &Cue) -> [f32; 2] {
        match c.beat.what {
            STOOP => [c.from(0.08, 1.0), c.from(0.0, 0.86)],
            SEEK => [1.0; 2],
            FIND => [1.0, 1.0 + 0.16 * c.over(0.0, 0.4, 0.8, 1.0)],
            RISE => [1.0 - c.from(0.0, 0.66), 1.0 - c.from(0.3, 1.0)],
            _ => [0.0; 2],
        }
    }

    fn pose(c: &Cue, j: &mut Joints) {
        let (b, s) = (c.beat, c.seats[0]);
        let busy = !c.is(IDLE);
        let awake = if s.here { s.awake } else { 0.0 };
        let there = Vec3::new(0.0, 96.0, 0.0);
        let at = spot(c);
        let [yaw, pitch] = heeds(c, there);
        let breath = c.sway(0.55, 0.0);
        // ---- the back
        let [low, high] = stoops(c);
        let round = (-at.x).atan2(-at.z).to_degrees().clamp(-50.0, 50.0);
        // (it leans a little towards whoever stands under it, whatever it is at)
        let lean = 0.05 * (1.0 - (yaw.abs() / 90.0).min(1.0)) * (-pitch / 30.0).clamp(0.0, 1.0);
        j.turn(BACK[0], Vec3::Y, round * 0.4 * low).turn(BACK[0], Vec3::X, -25.0 * (low + lean) + 0.35 * breath);
        j.turn(BACK[1], Vec3::Y, round * 0.4 * high).turn(BACK[1], Vec3::X, -35.0 * (high + lean) - 0.35 * breath);
        // ---- the collar: their face to whoever is there. Asleep it is let sink, and with nobody in it it is held out
        let (mut turn, mut tilt) = ((yaw * 0.55).clamp(-34.0, 34.0), (pitch * 0.55).clamp(-24.0, 9.0));
        match b.what {
            PRICK => { let k = c.over(0.0, 0.3, 0.8, 1.0); turn += (if b.arg & 1 == 0 { 26.0 } else { -26.0 }) * k; tilt += 5.0 * k; }
            // (what is done before their face is done straight before it)
            WIND => { let k = c.from(0.1, 0.7); (turn, tilt) = (turn * (1.0 - 0.8 * k), tilt * (1.0 - 0.5 * k) + 4.0 * k) }
            CHAFE | MISS => (turn, tilt) = (turn * 0.2, tilt * 0.5 + 4.0),
            TAKE => { let k = 1.0 - c.from(0.5, 1.0); (turn, tilt) = (turn * (1.0 - 0.8 * k), tilt * (1.0 - 0.5 * k) + 4.0 * k) }
            CUP | HOME => { let k = if b.what == CUP { c.from(0.0, 0.5) } else { 1.0 - c.from(0.4, 1.0) }; (turn, tilt) = (turn * (1.0 - 0.8 * k), tilt * (1.0 - 0.6 * k)) }
            SHUT | PEEP | EYES => (turn, tilt) = (turn * 0.2, tilt * 0.4),
            _ => {}
        }
        if s.here && awake < 1.0 && !busy {
            (turn, tilt) = (turn * awake, tilt * awake - 13.0 * (1.0 - awake));
        }
        j.turn(COLLAR, Vec3::Y, turn).turn(COLLAR, Vec3::X, tilt + 0.5 * breath);
        let seek = match b.what { SEEK => { let way = if b.arg & 2 == 0 { 1.0 } else { -1.0 }; way * 15.0 * (c.k * TAU).sin() } _ => 0.0 };
        let aim = at + Vec3::X * seek;
        // (and it puts its neck out; and draws it in, to have room for its hands)
        let room = match b.what { WIND => c.from(0.4, 0.9), CHAFE | MISS | SHUT | PEEP | EYES => 1.0, TAKE => 1.0 - c.from(0.5, 1.0), CUP => c.from(0.0, 0.5), HOME => 1.0 - c.from(0.3, 1.0), _ => 0.0 };
        j.slide(COLLAR, Vec3::new(0.0, 1.4, -4.6) * high + Vec3::new(0.0, -0.8, 2.4) * room);
        j.aim(COLLAR, Vec3::NEG_Z, aim, high.min(1.0) * 0.86);
        for (i, q) in LR.into_iter().enumerate() {
            let open = if s.here { 3.0 * s.voice.min(1.0) - 3.5 * s.fear * awake + 0.8 * breath } else { 27.0 + 1.5 * breath };
            j.turn(RIBS[i], Vec3::Y, -q * open);
        }

        // ---- the hands
        let head = j.at(COLLAR);
        let back = j.at(BACK[1]);
        let mid = head.transform_point3(SEAT + Vec3::Y * 7.0);
        for (i, q) in LR.into_iter().enumerate() {
            let p = palm(i);
            let hand = |at: [f32; 3], f: [f32; 3], n: [f32; 3], curl: f32| Hand { at: side(at.into(), q), turn: p.turned(side(f.into(), q), side(n.into(), q)), curl, fan: 0.0, thumb: 0.0, point: 0.0, elbow: Vec3::new(q, -0.6, -0.5) };
            // over the crown, and the light runs down off them
            let roof = Hand { at: p.o + Vec3::Y * (0.5 * breath - 0.8 * s.fear * awake), turn: Quat::IDENTITY, curl: 3.0 + 1.5 * breath + 5.0 * s.fear * awake - 7.0 * s.voice.min(1.0), fan: 3.0, thumb: 4.0, point: 0.0, elbow: Vec3::new(q, -0.35, 0.55) }.on(&head);
            // held out, with nobody in them: it is waiting to be given somebody
            let bowl = Hand { fan: -1.0, thumb: 10.0, elbow: Vec3::new(q * 0.8, -0.9, 0.3), ..hand([8.0, 87.4, -8.0], [-0.84, -0.12, -0.52], [-0.42, 0.88, 0.2], 16.0 + 2.0 * breath) }.on(&back);
            // palm on palm, before the brow
            let pray = |gap: f32, y: f32, slide: f32| Hand { fan: -3.0, ..hand([1.5 + gap, y, if y < 95.0 { -18.4 } else { -14.6 }], [-0.02 - gap * 0.05, 0.98, if y < 95.0 { 0.06 } else { 0.24 }], [-1.0, 0.0, 0.0], 0.0) }.slid(&p, slide).on(&head);
            // and one of them over the brow, as one does who looks at something far away
            let visor = Hand { fan: 1.0, thumb: -14.0, elbow: Vec3::new(q, -0.4, 0.2), ..hand([10.6, 105.6, -9.2], [-0.97, 0.06, -0.24], [-0.05, -0.96, 0.26], 6.0) }.on(&head);
            // or over the eyes
            let shut = |low: f32| hand([11.4, 95.6 - low, -11.6 - 0.5 * q], [-1.0, 0.06, -0.02], [0.02, 0.0, 1.0], 5.0 + 2.0 * c.sway(0.9, 0.1 * i as f32)).on(&head);
            // (there is no short way from holding out to holding over)
            let go = |to: Hand, k: f32| if s.here { roof.round(to, k, mid) } else { bowl.round(roof, ease((k * 2.0).min(1.0)), mid).round(to, ease((k * 2.0 - 1.0).max(0.0)), mid) };
            let mine = i as u8 == b.arg & 1;
            let rest = if !s.here { bowl } else if awake < 0.5 && i == 1 { visor } else { roof };
            let h = match b.what {
                WIND => if awake < 0.5 && s.here { rest.round(pray(1.0, 99.6, 0.0), c.from(0.45, 1.0), mid) } else { go(pray(1.0, 99.6, 0.0), c.from(0.45, 1.0)) },
                // to and fro, faster and faster
                CHAFE => pray(0.25, 99.6, 2.1 * q * (c.since() * (13.0 + 5.0 * c.since())).sin() * c.over(0.0, 0.1, 0.9, 1.0)),
                MISS => { let k = c.over(0.05, 0.35, 0.65, 1.0); pray(0.3 * k, 99.6, 0.0).opened(&p, 26.0 * k * q) }
                TAKE => pray(0.0, 99.6, 0.0).to(pray(1.2, 99.6, 0.0).opened(&p, 62.0 * q), thud(c.from(0.0, 0.26)).min(1.0))
                    .round(if s.here { rest } else { roof }, c.from(if mine { 0.40 } else { 0.52 }, 1.0), mid),
                SHADE => { let h = if s.here { rest } else { roof }; if mine { h.round(visor, c.over(0.02, 0.26, 0.72, 1.0), mid) } else { h } }
                CUP => go(pray(5.4, 91.0, 0.0).opened(&p, 24.0 * q), c.from(if mine { 0.0 } else { 0.12 }, 0.72)),
                SHUT => { let k = 1.0 - c.from(0.1, 0.62); pray(5.4 * k, 91.0, 0.0).opened(&p, 24.0 * q * k) }
                PEEP => pray(0.0, 91.0, 0.0).opened(&p, 17.0 * q * c.over(0.10, 0.32, 0.6, 0.86)),
                // (and a little down, at the end, as one does it)
                EYES => { let k = c.from(if mine { 0.0 } else { 0.10 }, 0.42); let h = pray(0.0, 91.0, 0.0).to(shut(2.6 * c.from(0.62, 0.92)), k); Hand { at: h.at + head.transform_vector3(Vec3::new(q * 4.0, 0.0, -3.0)) * hump(k), ..h } }
                HOME => if c.was.what == EYES { shut(2.6) } else { pray(0.0, 91.0, 0.0) }.round(rest, c.from(if mine { 0.0 } else { 0.12 }, 1.0), mid),
                STOOP | SEEK | FIND | RISE => {
                    let k = match b.what { STOOP => c.from(0.1, 0.8), RISE => 1.0 - c.from(0.25, 0.95), _ => 1.0 };
                    let near = if c.is(FIND) { c.over(0.1, 0.5, 0.8, 1.0) } else { 0.0 };
                    let to = if mine {
                        // the light goes before
                        Hand { fan: 3.0, ..hand([8.4, 99.0, -15.0 - 5.0 * near], [-0.34, 0.92, -0.18], [-0.1, -0.2, -0.97], 4.0 + 2.0 * breath) }.on(&head)
                    } else {
                        // and the other says: there
                        visor.to(Hand { thumb: 30.0, point: 1.0, ..hand([8.6, 93.0, -11.0], [-0.12, -0.05, -0.99], [-0.6, -0.8, 0.1], 5.0) }.on(&head), near)
                    };
                    go(to, k)
                }
                _ => rest,
            };
            let stir = |n: usize| if busy { 0.0 } else { 2.2 * c.sway(0.31, 0.17 * n as f32 + 0.5 * i as f32) * (1.0 + s.fear) };
            p.put(j, ARM[i], h, stir);
            // what burns is drawn in when it does not
            let l = lit(c);
            let out = if c.full > 0.5 { l.min(1.0) - 1.0 } else { l.min(1.0) };
            j.slide(BULB[i], p.n * DEEP * out).size(BULB[i], Vec3::splat(0.55 + 0.45 * l.clamp(0.0, 1.15)));
        }

        // ---- the crank goes round by itself, tooth by tooth; and what it sends up goes up
        let wound = if c.is(WIND) { let n = c.k * 6.0 * (1.0 + b.arg as f32); (n.floor() + ease((n.fract() * 1.8).min(1.0))) * 60.0 } else { 6.0 * breath };
        j.turn(CRANK, Vec3::Z, -wound);
        // (and comes down again where nobody sees it)
        let n = (c.t * 0.11).fract();
        let up = match b.what { WIND => c.from(0.1, 1.0), CHAFE | MISS => 1.0, IDLE if c.full > 0.5 => if n < 0.75 { n / 0.75 } else { 1.0 - ease((n - 0.75) * 4.0) }, _ => 0.0 };
        let y = 16.0 + 67.0 * up;
        let (low, high) = (j.at(BACK[0]), j.at(BACK[1]));
        let p = wind(y);
        let (k0, k1) = (((y - 30.0) / 10.0).clamp(0.0, 1.0), ((y - 49.6) / 10.0).clamp(0.0, 1.0));
        let p = p.lerp(low.transform_point3(p), k0).lerp(high.transform_point3(p), k1);
        let seen = if c.is(IDLE) && n > 0.75 { 0.0 } else { ease((hump(up) * 5.0).min(1.0)) };
        j.slide(GULP, p - wind(16.0)).size(GULP, Vec3::splat(0.4 + 0.6 * seen));
        let [a, b] = TENDON;
        let (a, b) = (low.transform_point3(a), high.transform_point3(b));
        j.ram(RAM[0], RAM[1], (TENDON[1] - TENDON[0]).normalize(), a, b);
    }

    fn hold(_: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
        (hand == 0).then(|| { let m = j.at(COLLAR); Grip::new(place(m.transform_point3(SEAT), Quat::from_mat3a(&m.matrix3).normalize())) })
    }

    fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
        let l = lit(c);
        let o = (j.pivot(BULB[0]) + j.pivot(BULB[1])) * 0.5;
        if l > 0.02 {
            // (what they hold it out with is brighter than what they shade it with)
            let o = if matches!(c.beat.what, STOOP | SEEK | FIND | RISE) { o.lerp(j.pivot(BULB[(c.beat.arg & 1) as usize]), stoops(c)[1].min(1.0)) } else { o };
            out.push(Fx { what: Stuff::Glow, at: o - Vec3::Y * 2.0, way: Vec3::X * 170.0, much: 0.9 * l, hue: 0xFFE0A8 });
        }
        match c.beat.what {
            CHAFE if c.k > 0.3 => out.push(Fx { what: Stuff::Sparks, at: o, way: Vec3::new(0.0, 10.0, -12.0), much: 0.22 * c.k, hue: 0xFFC060 }),
            SHUT if c.k > 0.8 => out.push(Fx { what: Stuff::Smoke, at: o, way: Vec3::Y * 16.0, much: 0.5, hue: 0xB0A8A0 }),
            PEEP if c.k < 0.4 => out.push(Fx { what: Stuff::Smoke, at: o, way: Vec3::Y * 16.0, much: 0.4, hue: 0xB0A8A0 }),
            _ => {}
        }
    }

    fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            WIND => &[Heard(0.02, "ratchet", 0.35), Heard(0.40, "ratchet", 0.3), Heard(0.55, "servo", 0.15)],
            CHAFE => &[Heard(0.02, "wipe", 0.3), Heard(0.34, "wipe", 0.35), Heard(0.66, "wipe", 0.4)],
            MISS => &[Heard(0.30, "creak_brass", 0.15)],
            TAKE => &[Heard(0.01, "flare", 0.3), Heard(0.45, "servo", 0.2)],
            SHADE => &[Heard(0.02, "servo", 0.15)],
            CUP => &[Heard(0.02, "servo", 0.2)],
            SHUT => &[Heard(0.60, "porcelain", 0.3), Heard(0.80, "breath", 0.15)],
            PEEP => &[Heard(0.84, "porcelain", 0.2)],
            EYES => &[Heard(0.40, "porcelain", 0.15), Heard(0.66, "silk", 0.2)],
            HOME => &[Heard(0.10, "servo", 0.2)],
            PRICK => &[Heard(0.02, "tick", 0.3)],
            STOOP => &[Heard(0.02, "vertebra", 0.3), Heard(0.24, "vertebra", 0.3), Heard(0.40, "groan", 0.2), Heard(0.62, "vertebra", 0.25)],
            FIND => &[Heard(0.20, "servo", 0.15), Heard(0.44, "drum_fingers", 0.15)],
            RISE => &[Heard(0.05, "groan", 0.2), Heard(0.30, "vertebra", 0.3), Heard(0.52, "vertebra", 0.3), Heard(0.74, "vertebra", 0.3)],
            _ => &[],
        }
    }

    pub const RIG: Rig = Rig {
        kind: p::HEAD_LAMP,
        draw: head_lamp,
        calls: "the lamp",
        says: "Somebody is up there who sees to the light. It holds its hands over them, because of the rain.",
        ways: &[
            Way { calls: "light it", says: "It rubs its hands until they burn.", plan: light },
            Way { calls: "put it out", says: "Palm on palm; and then over the eyes, for a moment, so that whoever it is knows that it is night.", plan: dark },
            Way { calls: "look down there", says: "It has heard something. It bends down with the light, to see who that is.", plan: look },
        ],
        pose,
        hold,
        fx,
        feels,
        heard,
        hum: Some(("hum_coil", 0.06)),
        places: 1,
        ports: &[],
        solid: &[],
    };
}


// ---------------------------------------------------------------------------------------- the signal

mod signal {
    use super::*;

    // ---- the beats: they are stopped
    const FIST: u8 = 1;
    const HALT: u8 = 2;
    const WAG: u8 = 3;
    const STAND: u8 = 4;
    // ---- they may go
    const HOLD: u8 = 5;
    const TURN: u8 = 6;
    const SHOW: u8 = 7;
    // ---- one of them may
    const FIND: u8 = 8;
    const YOU: u8 = 9;
    const COME: u8 = 10;
    const SWEEP: u8 = 11;
    const PAT: u8 = 12;

    // ---- the joints
    const COLLAR: u8 = 1;
    const CHEST: u8 = 2;
    const DRUM: u8 = 3;
    const ARM: [[u8; 3]; 2] = [[4, 5, 6], [7, 8, 9]];
    const FINGERS: [u8; 2] = [10, 20];
    /// Green in its left hand, and red in its right.
    const BULB: [u8; 2] = [30, 31];
    const CABLE: [u8; 2] = [32, 33];
    const PULLEY: [u8; 2] = [34, 35];

    const SEAT: Vec3 = Vec3::new(0.0, 80.0, 0.0);
    const SHOULDER: Vec3 = Vec3::new(8.8, 71.0, 0.6);
    const WRIST: Vec3 = Vec3::new(26.6, 75.6, -1.6);
    /// (its elbows are down, and a little back)
    const BENT: Vec3 = Vec3::new(0.0, -1.0, 0.14);
    const WHEEL: Vec3 = Vec3::new(16.4, 76.6, 3.6);
    const DEEP: f32 = 1.3;
    /// How long the cables are drawn, that are only let hang.
    const LONG: f32 = 10.0;

    /// Both of them up, as they are drawn, and empty: nobody has said yet what it is to be.
    fn palm(i: usize) -> Palm {
        let q = LR[i];
        let f = Vec3::new(q * 0.12, 0.99, -0.08).normalize();
        Palm { first: FINGERS[i], o: side(WRIST, q), f, n: (Vec3::NEG_Z - f * f.dot(Vec3::NEG_Z)).normalize(), thumb: f.cross(Vec3::NEG_Z).normalize() * q, big: 0.76 }
    }

    pub fn head_signal(m: &mut M, s: &Look, f: f32) {
        let t = Town::of(s);
        let on = f > 0.5;
        // ---- it stands at attention. The boots are bolted down
        let black = ("leather", hx(0x5A5862));
        m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[7.8, 0.0], [7.6, 1.6], [6.6, 2.4], [0.0, 2.4]], 10, t.k.plate, t.k.coat);
        for q in LR {
            let v = |x: f32, y: f32, z: f32| Vec3::new(q * x, y, z);
            thorn(m, v(2.9, 3.5, 2.8), v(3.5, 3.2, -6.0), [3.6, 2.4], [2.8, 1.8], Vec3::X, black);
            m.horn(&[v(2.9, 2.4, 0.9), v(2.8, 9.0, 1.0), v(2.6, 17.0, 0.4)].map(|v| v.to_array()), &[2.0, 1.7, 2.6], 5, black.0, black.1);
            pipe(m, &[v(2.6, 15.0, 0.4), v(2.7, 25.0, -0.8), v(2.9, 29.0, 0.0), v(3.2, 53.0, 0.8)], &[1.1, 2.0, 1.2, 1.4], 4, t.bone());
        }
        pipe(m, &[Vec3::new(0.4, 2.4, 2.4), Vec3::new(-0.7, 22.0, 2.6), Vec3::new(0.6, 40.0, 2.0), Vec3::new(0.0, 60.0, 0.6)], &[1.2], 4, (t.k.hose, hx(0x8A8890)));
        // the coat it was given. It is open down the back, as they are that somebody else puts on one
        let coat = |m: &mut M, a: Vec3, b: Vec3, wa: f32, wb: f32, side: Vec3, k: f32| thorn(m, a, b, [wa, 0.9], [wb, 0.8], side, ("cloth_rib", t.cloth.scale(k)));
        for n in 0..6 {
            let a = [44.0f32, 101.0, 158.0][n / 2] * LR[n % 2];
            let (s, c) = a.to_radians().sin_cos();
            let (d, j) = (Vec3::new(s, 0.0, -c), m.s.h(20 + n as i64));
            coat(m, d * 4.8 + Vec3::Y * 53.6, d * (6.8 + 0.4 * j) + Vec3::Y * (11.0 + 3.0 * j), 5.2, 7.2, Vec3::new(c, 0.0, s), 0.84 + 0.16 * j);
        }
        m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[6.0, 50.8], [6.1, 53.6]], 8, "ceramic", hx(0xF0ECE0));
        vertebra(m, Vec3::new(0.0, 55.6, 1.2), Vec3::Y, 5.0, 7.6, t.bone());
        vertebra(m, Vec3::new(0.0, 63.4, 1.6), Vec3::Y, 5.0, 7.8, t.bone());
        // what one presses, down here; it says that one has
        m.t(-3.0, 30.0, -4.0, 5.4, 7.0, 7.0, t.coat.0, t.coat.1);
        m.t(-3.0, 30.7, -7.6, 4.2, 5.6, 0.6, t.lining.0, t.lining.1);
        if on { m.glow(-3.0, 32.4, -8.0, 1.9, 1.9, 0.5, "lamp_white", hx(0xFF5040)) } else { m.t(-3.0, 32.4, -8.0, 1.9, 1.9, 0.5, "glass_dark", hx(0xC07070)) }
        // ---- the chest, with the drum in it that all of it hangs on
        m.joint(CHEST, [0.0, 62.0, 2.0], |m| {
            for (n, y) in [57.4f32, 62.2, 67.0].into_iter().enumerate() {
                let wide = [6.6, 8.0, 7.8][n];
                for q in LR {
                    let pts: Vec<Vec3> = [0.04f32, 0.30, 0.58, 0.88].iter().map(|k| { let (s, c) = (k * std::f32::consts::PI).sin_cos(); Vec3::new(q * s * wide, y - 3.0 * k * k, -1.2 + c * 5.0) }).collect();
                    pipe(m, &pts, &[1.0, 1.2, 1.0, 0.7], 4, t.bone());
                }
            }
            thorn(m, Vec3::new(0.0, 68.4, -6.0), Vec3::new(0.0, 55.0, -6.6), [3.6, 1.0], [1.6, 0.8], Vec3::X, t.iron());
            for q in LR {
                coat(m, Vec3::new(q * 7.4, 73.0, -3.2), Vec3::new(q * 6.4, 53.0, -6.0), 6.2, 5.0, Vec3::new(1.0, 0.0, q * 0.5), 0.95);
            }
            // a white belt over that, from the shoulder to the hip, and the number of it
            thorn(m, Vec3::new(8.4, 72.0, -4.4), Vec3::new(-6.2, 54.0, -8.0), [2.2, 0.5], [2.2, 0.5], Vec3::new(0.7, -0.7, 0.0), ("ceramic", hx(0xF0ECE0)));
            m.t(1.0, 61.2, -6.9, 3.8, 3.8, 0.7, t.trim.0, t.trim.1);
        });
        m.joint(DRUM, [0.0, 61.0, -1.6], |m| {
            m.horn(&[[-3.6, 61.0, -1.6], [3.6, 61.0, -1.6]], &[2.7], 7, "rope", hx(0xC8B8A0));
        });
        // ---- the shoulders: a yoke, with a wheel at each end, and what the arms are pulled up by
        for (i, q) in LR.into_iter().enumerate() {
            pipe(m, &[Vec3::new(0.0, 70.0, 3.4), Vec3::new(q * 5.0, 72.4, 2.6), side(SHOULDER, q)], &[1.8, 1.2, 1.9], 5, t.bone());
            let w = side(WHEEL, q);
            thorn(m, Vec3::new(q * 1.0, 73.6, 3.6), w, [2.6, 1.2], [1.6, 1.0], Vec3::Y, t.trim);
            m.joint(PULLEY[i], w.into(), |m| m.horn(&[(w - Vec3::Z * 1.7).into(), (w + Vec3::Z * 0.6).into()], &[1.9], 7, "steel_dark", W));
            m.joint(CABLE[i], (w - Vec3::Z * 1.2).into(), |m| pipe(m, &[w - Vec3::Z * 1.2, w - Vec3::new(0.0, LONG, 1.2)], &[0.34], 3, ("cable_black", W)));
        }
        m.joint(COLLAR, [0.0, 76.0, 0.6], |m| {
            m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[2.0, 70.6], [2.4, 75.0], [4.8, 77.0], [6.2, 79.4], [5.6, 79.6], [3.5, 78.6], [3.3, 79.7], [0.0, 79.7]], 8, "cloth_rib", t.cloth.scale(0.85));
            for q in LR {
                m.b(q * 2.6, 76.6, -5.6, 2.2, 2.4, 0.5, t.trim.0);
            }
        });
        for i in 0..2 {
            arm(m, &t, i, on);
        }
    }
    fn arm(m: &mut M, t: &Town, i: usize, on: bool) {
        let q = LR[i];
        let (a, c) = (side(SHOULDER, q), side(WRIST, q));
        let b = elbow(a, c, BENT, 18.2);
        let [s, e, w] = ARM[i];
        let glove = ("cloth", if t.k.tier == 0 { hx(0xC0B8A8) } else { hx(0xFAF8F2) });
        m.joint(s, a.into(), |m| {
            pipe(m, &[a + (b - a) * 0.4, b], &[1.2, 1.7], 5, t.bone());
            // (its sleeves have been cut off above the elbow, so that they do not get into the wheels)
            pipe(m, &[a - (b - a) * 0.16, a + (b - a) * 0.02, a + (b - a) * 0.62], &[0.7, 3.0, 2.6], 6, ("cloth_rib", t.cloth));
            m.joint(e, b.into(), |m| {
                m.horn(&[(b - Vec3::Z * 1.8).into(), (b + Vec3::Z * 1.8).into()], &[1.8], 6, t.trim.0, t.trim.1);
                for k in LR {
                    pipe(m, &[b + Vec3::Z * k * 0.9, c + Vec3::X * k * 0.8], &[1.0, 0.8], 4, t.bone());
                }
                m.joint(w, c.into(), |m| {
                    let h = palm(i);
                    pipe(m, &[c - h.f * 4.4, c + h.f * 0.9], &[2.7, 1.7], 6, (glove.0, glove.1.scale(0.94)));
                    h.draw(m, glove, (glove.0, glove.1.scale(0.96)));
                    let o = c + (h.f * 3.9 + h.n * 1.4) * h.big;
                    m.joint(BULB[i], o.into(), |m| {
                        // (as it is drawn it is the red one that burns)
                        let o = if on && i == 1 { o } else { o - h.n * DEEP };
                        let l = ("lamp_white", [hx(0x50FF90), hx(0xFF4030)][i]);
                        m.glow = true;
                        shell(m, o - h.f * 1.9, o + h.f * 1.9, [4.2, 1.0], [4.2, 1.0], h.n, l, l, true);
                        m.glow = false;
                    });
                });
            });
        });
    }

    // ------------------------------------------------------------- what it does

    fn stop(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = vec![Beat::of(FIST, r.below(3) as u8, r.range(0.52, 0.66)), Beat::of(HALT, r.below(3) as u8, r.range(1.0, 1.2))];
        if r.chance(0.35) {
            // (there is always one who is still going)
            v.push(Beat::of(WAG, r.below(2) as u8, r.range(1.0, 1.4)));
        }
        v.push(Beat::of(STAND, r.below(2) as u8, r.range(1.5, 1.8)));
        v
    }
    fn cross(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let first = r.below(2) as u8;
        let mut v = vec![Beat::of(HOLD, r.below(3) as u8, r.range(0.66, 0.80)), Beat::of(TURN, first, r.range(1.3, 1.8))];
        if r.chance(0.25) {
            // once more to the first side, as one is taught
            v.push(Beat::of(TURN, first | 2, r.range(0.6, 0.8)));
        }
        v.push(Beat::of(SHOW, r.below(3) as u8, r.range(1.1, 1.3)));
        v
    }
    fn wave(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = vec![Beat::of(FIND, r.below(3) as u8, r.range(1.0, 1.5)), Beat::of(YOU, r.below(2) as u8, r.range(0.9, 1.5)), Beat::of(COME, 1 + r.below(3) as u8, r.range(1.3, 2.1)), Beat::of(SWEEP, r.below(2) as u8, r.range(1.9, 2.8))];
        // (they are told that it was well done; and if they are frightened, that it is over)
        for _ in 0..if load.awake { r.below(3).max((load.fear > 0.5) as usize) } else { 0 } {
            v.push(Beat::of(PAT, r.below(2) as u8, r.range(0.7, 1.0)));
        }
        v.push(Beat::of(HALT, r.below(3) as u8, r.range(1.0, 1.2)));
        v.push(Beat::of(STAND, r.below(2) as u8, r.range(0.8, 1.1)));
        v
    }
    fn feels(b: &Beat) -> Touch {
        match b.what {
            HOLD => Touch::Taken,
            TURN | FIND => Touch::Held,
            SHOW | STAND => Touch::LetGo,
            YOU => Touch::Waits,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------- how it stands

    /// May one go, as it was put last? (Whoever runs it says so in the beat, one more than the way. When it has let one of them over by themselves its hand is up again.)
    fn goes(c: &Cue) -> bool {
        (if c.is(IDLE) && c.beat.arg > 0 { c.beat.arg - 1 } else { c.way }) == 1
    }
    /// How brightly they burn: green, and red. (What is laid on the breast is not quite out.)
    fn lit(c: &Cue) -> [f32; 2] {
        let on = if c.full > 0.5 { 1.0 } else { 0.0 };
        let dim = 0.16 * hump((c.t * 0.9).fract() * 2.5) * c.seats[0].fear;
        let [g, r] = match c.beat.what {
            IDLE => if goes(c) { [1.0, dim] } else { [0.0, 1.0] },
            FIST => [1.0 - c.from(0.0, 0.5), 0.0],
            HALT => [0.0, c.from(0.25, 0.4) + 0.2 * c.over(0.3, 0.42, 0.5, 0.8)],
            WAG | STAND => [0.0, 1.0],
            HOLD => [0.0, 1.0 - c.from(0.0, 0.5)],
            TURN => [0.0, 0.0],
            SHOW => [c.from(0.4, 0.7), 0.0],
            FIND => [0.0, 0.0],
            _ => [1.0, 0.0],
        };
        [g * on, r * on]
    }

    /// Faster and faster, and there it stops all at once, and shakes a little.
    fn flung(k: f32) -> f32 {
        if k < 0.7 { (k / 0.7).powi(2) } else { 1.0 - 0.05 * hump((k - 0.7) / 0.15) + 0.02 * hump(((k - 0.85) / 0.15).max(0.0)) }
    }

    fn pose(c: &Cue, j: &mut Joints) {
        let (b, s) = (c.beat, c.seats[0]);
        let busy = !c.is(IDLE);
        let awake = if s.here { s.awake } else { 0.0 };
        let breath = c.sway(0.5, 0.0);
        let [yaw, pitch] = heeds(c, SEAT + Vec3::Y * 6.0);
        let go = goes(c);
        // ---- the head. It is turned by its own hands when there is something to be looked at
        let way = if b.arg & 1 == 0 { 1.0 } else { -1.0 };
        let look = match b.what {
            TURN if b.arg & 2 != 0 => way * 38.0 * c.over(0.0, 0.4, 0.7, 1.0),
            TURN => way * 44.0 * (c.over(0.02, 0.24, 0.40, 0.56) - c.over(0.42, 0.72, 0.86, 1.0)),
            FIND => (yaw * 0.8).clamp(-46.0, 46.0) * c.from(0.35, 0.85),
            YOU | COME => (yaw * 0.8).clamp(-46.0, 46.0),
            // (they are to see whoever it is go)
            SWEEP => { let a = (yaw * 0.8).clamp(-46.0, 46.0); a + (40.0 - a) * c.from(0.1, 0.9) }
            PAT => 40.0,
            HALT if c.way == 2 => 40.0 * (1.0 - c.from(0.0, 0.5)),
            IDLE => (yaw * 0.45).clamp(-28.0, 28.0) * awake,
            _ => 0.0,
        };
        let nod = if busy { 0.0 } else if s.here { (pitch * 0.4).clamp(-14.0, 6.0) * awake - 12.0 * (1.0 - awake) } else { 3.0 };
        j.turn(COLLAR, Vec3::Y, look).turn(COLLAR, Vec3::X, nod + 0.5 * breath);
        j.size(CHEST, Vec3::new(1.0 + 0.012 * breath, 1.0, 1.0 + 0.03 * breath));

        // ---- the hands
        let head = j.at(COLLAR);
        let mid = SEAT + Vec3::Y * 7.0;
        for (i, q) in LR.into_iter().enumerate() {
            let p = palm(i);
            let hand = |at: [f32; 3], f: [f32; 3], n: [f32; 3], curl: f32| Hand { at: side(at.into(), q), turn: p.turned(side(f.into(), q), side(n.into(), q)), curl, fan: 0.0, thumb: 0.0, point: 0.0, elbow: Vec3::new(q, -0.5, 0.1) };
            let red = i == 1;
            // it gets heavy; and then the wheel takes it up again, tooth by tooth
            let tired = { let k = (c.t * 0.13).fract(); if k < 0.86 { k / 0.86 } else { 1.0 - ease((k - 0.86) / 0.14) } } * (1.0 + s.fear);
            // up over everybody, with the inside of it to the street
            let up = Hand { fan: 6.0, elbow: Vec3::new(q, -0.2, -0.4), ..hand([12.6 + 1.2 * tired, 103.0 - 2.6 * tired, -4.0 - 1.6 * tired], [0.06, 0.99, -0.06], [0.04, -0.06, -1.0], -2.0 + 3.0 * tired) };
            // on the breast, as long as it is not wanted
            let heart = Hand { fan: -1.0, thumb: -8.0, elbow: Vec3::new(q, -0.7, 0.5), ..hand([8.6, 57.6, -9.8 - 0.2 * breath], [-0.86, 0.50, 0.06], [0.06, 0.0, 1.0], 9.0 - 8.0 * s.voice.min(1.0)) };
            // out over the crossing, and it bids one come
            let bid = if busy { 0.0 } else { hump((c.t * 0.62).fract() * 1.5) };
            let out = Hand { fan: 2.0, elbow: Vec3::new(q * 0.2, -1.0, 0.3), ..hand([35.0 - 9.0 * bid, 70.0 + 5.0 * bid, -6.0 - 5.0 * bid], [0.98 - 0.5 * bid, 0.16 + 0.3 * bid, -0.10 - 0.3 * bid], [0.0, 0.1, -1.0], 3.0 + 14.0 * bid) };
            // one to each cheek
            let hold = Hand { fan: 1.0, thumb: -10.0, elbow: Vec3::new(q, -0.35, 0.15), ..hand([7.9, 77.8, -1.0], [-0.02, 0.96, -0.26], [-1.0, 0.02, 0.05], 7.0) }.on(&head);
            // under the chin, or, if they sleep, under a cheek
            let chin = Hand { fan: 1.0, elbow: Vec3::new(q, -0.8, 0.0), ..hand([7.4, 74.0, -8.4], [-0.80, 0.46, 0.08], [-0.34, 0.56, 0.75], 10.0) }.on(&head);
            let doze = Hand { fan: 1.0, thumb: -10.0, elbow: Vec3::new(q, -0.8, -0.2), ..hand([8.2, 77.0, -2.6], [-0.05, 0.98, 0.10], [-1.0, 0.04, 0.05], 10.0) }.on(&head);
            // and let hang, when there is nobody to do it for
            let limp = Hand { fan: 1.0, thumb: 10.0, elbow: Vec3::new(q * 0.6, 0.0, 0.8), ..hand([12.6 + 0.6 * c.sway(0.17, 0.2 * q), 36.4, -1.0 + 0.8 * c.sway(0.13, 0.3)], [0.03, -0.99, -0.10], [-1.0, -0.03, -0.2], 16.0) };
            let free = if awake < 0.5 { doze } else { heart };
            let stood = |go: bool| if !s.here { limp } else if go != red { if red { up } else { out } } else { free };
            let was = stood(!go);
            let at = c.eye.unwrap_or(Vec3::new(-20.0, 50.0, -90.0));
            let from = Vec3::new(q * 22.0, 72.0, -14.0);
            let there = (at - from).normalize_or(Vec3::NEG_Z);
            let across = |f: Vec3| (Vec3::new(-q * 0.5, -0.85, 0.0) - f * f.dot(Vec3::new(-q * 0.5, -0.85, 0.0))).normalize_or(Vec3::NEG_Y);
            let you = Hand { at: from, turn: p.turned(there, across(there)), curl: 4.0, fan: 0.0, thumb: 34.0, point: 1.0, elbow: Vec3::new(q, -0.7, 0.2) };
            // (and with the inside of it up)
            let rolled = |k: f32| Hand { turn: (Quat::from_axis_angle(there, q * 2.9 * k) * you.turn).normalize(), ..you };
            let on_way = |k: f32| Hand { fan: 1.0, elbow: Vec3::new(q * 0.6, -1.0, 0.2), ..hand([22.0 + 12.0 * k, 72.0 - 1.0 * k, -14.0 + 8.0 * k], [0.55 + 0.4 * k, 0.14, -0.8 + 0.7 * k], [0.35 - 0.3 * k, 0.35, -0.8], 4.0) };
            let fist = Hand { thumb: 40.0, ..hand([18.0, 68.0, -11.0], [0.2, 0.9, -0.4], [0.0, -0.4, -0.9], 78.0) };
            // (whatever goes from the breast to the face, or over it, goes round by the front)
            let front = |h: Hand, k: f32, by: f32| Hand { at: h.at + Vec3::new(q * 0.5, 0.0, -1.0) * by * hump(k), ..h };
            let h = match b.what {
                FIST => was.to(if red { heart } else { fist }, c.from(0.0, 0.9)),
                HALT => {
                    // from the breast, straight up, and it stops there all at once
                    let up = Hand { fan: 11.0 - 5.0 * c.from(0.5, 1.0), curl: -6.0 + 5.0 * c.from(0.5, 1.0), ..up };
                    let first = match (c.way == 2, red) { (false, true) => heart, (false, false) => fist, (true, true) => chin, (true, false) => on_way(1.0) };
                    if red { first.round(up, flung((c.k / 0.75).min(1.0)), mid - Vec3::Z * 4.0) } else { first.to(heart, c.from(0.2, 1.0)) }
                }
                WAG if red => up,
                // a finger, to and fro
                WAG => {
                    let k = c.over(0.0, 0.25, 0.8, 1.0);
                    let to = Hand { thumb: 34.0, point: 1.0, ..hand([15.0, 73.0, -13.0], [0.10 + 0.30 * (c.since() * 12.0).sin() * c.over(0.2, 0.3, 0.75, 0.85), 0.98, -0.10], [-0.72, -0.1, -0.68], 4.0) };
                    heart.to(to, k)
                }
                STAND => if red { up } else { let k = c.from(0.1, 0.8); front(heart.to(free, k), k, if awake < 0.5 { 6.0 } else { 0.0 }) },
                HOLD => { let k = c.from(if red { 0.0 } else { 0.10 }, 0.9); let h = was.round(hold, k, mid); Hand { at: h.at + Vec3::new(q * 6.0, 0.0, -4.0) * hump(k), ..h } }
                TURN => hold,
                SHOW => { let k = c.from(if red { 0.15 } else { 0.0 }, 0.85); front(hold.to(if red { free } else { out }, k), k, 7.0) }
                // one hand has them by the chin, for as long as it takes; the other one does the talking
                FIND => { let k = c.from(0.0, 0.5); let first = stood(false); if red { front(first.round(chin, k, mid - Vec3::Z * 3.0), k, 8.0) } else { first.to(on_way(0.0), c.from(0.3, 1.0)) } }
                YOU if !red => on_way(0.0).to(you, thud(c.from(0.05, 0.5)).min(1.02)),
                COME if !red => {
                    let n = c.k * b.arg.max(1) as f32;
                    let bend = hump(n.fract());
                    Hand { curl: 4.0 + 60.0 * bend, point: 1.0 - 0.4 * bend, at: you.at - there * 3.0 * bend, ..rolled(c.from(0.0, 0.25)) }
                }
                SWEEP if !red => rolled(1.0 - 0.4 * c.from(0.0, 0.3)).to(on_way(c.from(0.2, 0.9)), c.from(0.05, 0.4)),
                PAT if !red => { let k = hump(c.k); let h = on_way(1.0); Hand { at: h.at + Vec3::new(q * 5.0, -1.0, 0.0) * k, curl: h.curl + 16.0 * k, ..h } }
                YOU | COME | SWEEP | PAT => chin,
                _ => stood(go),
            };
            let stir = |n: usize| if busy { 0.0 } else { 1.8 * c.sway(0.29, 0.15 * n as f32 + 0.4 * i as f32) * (1.0 + 1.5 * s.fear) };
            // (whoever is afraid shakes, and the arm with them)
            let h = Hand { at: h.at + Vec3::new((c.now * 31.0).sin(), (c.now * 27.0).cos(), 0.0) * 0.12 * s.fear * awake, ..h };
            p.put(j, ARM[i], h, stir);
            let l = lit(c)[i];
            let drawn = if red && c.full > 0.5 { 1.0 } else { 0.0 };
            j.slide(BULB[i], p.n * DEEP * (l.min(1.0) - drawn)).size(BULB[i], Vec3::splat(0.6 + 0.4 * l.clamp(0.0, 1.2)));
            // ---- what it is pulled up by: over the wheel, to the wrist
            let (a, w) = (side(WHEEL, q) - Vec3::Z * 1.2, side(WRIST, q));
            let e = elbow(side(SHOULDER, q), w, BENT, 18.2).lerp(w, 0.74);
            let e = j.at(ARM[i][1]).transform_point3(e);
            let long = (e - a).length();
            j.aim(CABLE[i], Vec3::NEG_Y, e, 1.0).size(CABLE[i], Vec3::new(1.0, long / LONG, 1.0));
            j.turn(PULLEY[i], Vec3::Z, q * long * 5.0);
            if red {
                j.turn(DRUM, Vec3::X, long * 5.0);
            }
        }
    }

    fn hold(_: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
        (hand == 0).then(|| { let m = j.at(COLLAR); Grip::new(place(m.transform_point3(SEAT), Quat::from_mat3a(&m.matrix3).normalize())) })
    }

    fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
        for (i, l) in lit(c).into_iter().enumerate().filter(|l| l.1 > 0.05) {
            let n = Quat::from_mat3a(&j.at(BULB[i]).matrix3) * palm(i).n;
            out.push(Fx { what: Stuff::Glow, at: j.pivot(BULB[i]) + n.normalize_or_zero() * 3.0, way: Vec3::X * 74.0, much: 0.5 * l, hue: [0x50FF90, 0xFF4030][i] });
        }
    }

    fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            FIST => &[Heard(0.05, "cloth", 0.2)],
            HALT => &[Heard(0.02, "wire_run", 0.3), Heard(0.30, "clunk", 0.4), Heard(0.32, "wire_taut", 0.3)],
            WAG => &[Heard(0.20, "servo", 0.15), Heard(0.60, "servo", 0.12)],
            STAND => &[Heard(0.70, "cloth", 0.2), Heard(0.80, "tick", 0.25)],
            HOLD => &[Heard(0.02, "wire_run", 0.25), Heard(0.80, "cloth", 0.25)],
            TURN => &[Heard(0.04, "ratchet", 0.2), Heard(0.46, "ratchet", 0.2)],
            SHOW => &[Heard(0.05, "wire_run", 0.25), Heard(0.55, "click", 0.3)],
            FIND => &[Heard(0.30, "cloth", 0.2), Heard(0.40, "ratchet", 0.2)],
            YOU => &[Heard(0.10, "servo", 0.2)],
            COME => &[Heard(0.10, "cloth", 0.15), Heard(0.50, "cloth", 0.15)],
            SWEEP => &[Heard(0.05, "wire_run", 0.2)],
            PAT => &[Heard(0.30, "cloth", 0.2)],
            _ => &[],
        }
    }

    pub const RIG: Rig = Rig {
        kind: p::HEAD_SIGNAL,
        draw: head_signal,
        calls: "the signal",
        says: "It has been given a white glove for each hand, because people do as they are told by that. It looks both ways first. Somebody has to be turned for it.",
        ways: &[
            Way { calls: "stop them", says: "One hand goes up.", plan: stop },
            Way { calls: "let them cross", says: "To the left, to the right; and then they may.", plan: cross },
            Way { calls: "wave somebody on", says: "Not everybody. You.", plan: wave },
        ],
        pose,
        hold,
        fx,
        feels,
        heard,
        hum: None,
        places: 1,
        ports: &[],
        solid: &[],
    };
}

// ---------------------------------------------------------------------------------------- the post one asks the way of

mod post {
    use super::*;

    // ---- the beats: it answers
    const RUN: u8 = 1;
    const BACK: u8 = 2;
    const SEEK: u8 = 3;
    const THINK: u8 = 4;
    const TAP: u8 = 5;
    const POINT: u8 = 6;
    const REST: u8 = 7;
    // ---- it listens
    const LEAN: u8 = 8;
    const HEAR: u8 = 9;
    const HUSH: u8 = 10;
    const AGAIN: u8 = 11;
    const NOD: u8 = 12;
    /// and before that: is there anybody in?
    const KNOCK: u8 = 13;

    // ---- the joints
    const COLLAR: u8 = 1;
    const COWL: [u8; 2] = [2, 3];
    const DRUM: u8 = 4;
    const FINGER: [u8; 3] = [5, 6, 7];
    const TRUMPET: [u8; 3] = [8, 9, 10];
    const LIP: [u8; 2] = [11, 12];
    const SWALLOW: u8 = 13;

    const SEAT: Vec3 = Vec3::new(0.0, 42.4, 0.4);
    /// What the two halves of the hood turn about; and what the map is rolled on.
    const HINGE: Vec3 = Vec3::new(0.0, 52.0, 11.6);
    const ROLL: Vec3 = Vec3::new(0.0, 22.6, -0.6);
    const ROUND: f32 = 8.8;
    /// Where the finger is fixed, and where its last length begins when it has nothing to say; and the same for what it hears with.
    const KNUCKLE: Vec3 = Vec3::new(11.8, 36.2, -4.6);
    const LAID: Vec3 = Vec3::new(9.8, 18.4, -11.2);
    const LONG: f32 = 10.6;
    const EAR: Vec3 = Vec3::new(-13.0, 45.0, 0.6);
    const BELL: Vec3 = Vec3::new(-11.4, 42.6, -7.4);
    const TUBE: f32 = 9.0;

    /// On one half of the hood: so far round from the back of it, 0..1, and so far up. It is open in front, like an arch, and what goes up on both sides of that meets over the brow.
    fn cowl(q: f32, round: f32, up: f32) -> Vec3 {
        let line = [(0.0f32, 11.8f32, 104.0f32), (0.30, 13.2, 116.0), (0.62, 12.2, 128.0), (0.86, 7.8, 150.0), (1.0, 1.8, 172.0)];
        let w = line.windows(2).find(|w| up <= w[1].0).map_or([line[3], line[4]], |w| [w[0], w[1]]);
        let k = ((up - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0);
        let (r, far) = (w[0].1 + (w[1].1 - w[0].1) * k, w[0].2 + (w[1].2 - w[0].2) * k);
        let (s, c) = (3.0 + (far - 3.0) * round).to_radians().sin_cos();
        Vec3::new(q * s * r, 38.6 + 32.6 * up, c * r * 0.94 - 1.6 * up * up)
    }
    fn half(m: &mut M, q: f32, t: &Town) {
        const HIGH: [f32; 5] = [0.0, 0.30, 0.62, 0.86, 1.0];
        let mid = Vec3::new(0.0, 48.0, 0.0);
        for (big, p, inside) in [(1.0, t.coat, false), (0.94, t.lining, true)] {
            let v: Vec<_> = (0..4).flat_map(|n| (0..3).map(move |i| {
                let at = |i: usize, n: usize| mid + (cowl(q, i as f32 / 3.0, HIGH[n]) - mid) * big;
                let (v, _) = out([at(i, n + 1), at(i, n), at(i + 1, n), at(i + 1, n + 1)], mid);
                (if inside { [v[3], v[2], v[1], v[0]] } else { v }, 0.0)
            })).collect();
            m.faces(cowl(q, 0.6, 0.4), Vec3::new(5.0, 14.0, 10.0), Quat::IDENTITY, p.0, p.1, v);
        }
        pipe(m, &HIGH.map(|n| cowl(q, 1.0, n)), &[1.4, 1.2, 1.1, 1.0, 0.6], 4, t.bone());
        for n in [0.16f32, 0.46] {
            pipe(m, &[0.0f32, 0.33, 0.67, 1.0].map(|i| cowl(q, i, n)), &[0.9, 1.0, 1.0, 0.8], 4, t.bone());
        }
    }
    /// The finger as it is drawn: where it is fixed, its two long bones, and the last one.
    fn finger() -> [Vec3; 4] {
        let b = elbow(KNUCKLE, LAID, Vec3::new(0.7, 0.0, -0.9), LONG);
        [KNUCKLE, b, LAID, LAID + Vec3::new(-1.6, -6.4, 0.2)]
    }
    fn trumpet() -> [Vec3; 3] {
        [EAR, elbow(EAR, BELL, Vec3::new(-0.1, 1.0, 0.0), TUBE), BELL]
    }

    pub fn head_kiosk(m: &mut M, s: &Look, f: f32) {
        let t = Town::of(s);
        let on = f > 0.5;
        // ---- what it stands on: it has been stood on by a good many people who did not know where they were
        m.b(0.0, 0.0, 0.4, 27.0, 1.8, 23.4, t.k.plate);
        m.t(0.0, 1.8, 0.4, 23.0, 1.0, 19.6, t.lining.0, t.lining.1.scale(0.8));
        // (a skirt, in folds, and it is iron)
        let fold = |k: usize, r: f32, y: f32| { let (s, c) = (k as f32 * TAU / 18.0).sin_cos(); let r = r * if k % 2 == 0 { 1.0 } else { 0.80 }; Vec3::new(s * r * 1.12, y, 0.4 + c * r * 0.94) };
        for (a, b, k) in [([10.4f32, 2.8f32], [8.2f32, 9.4f32], 1.0f32), ([8.2, 9.4], [6.2, 15.6], 0.92)] {
            let mid = Vec3::new(0.0, (a[1] + b[1]) * 0.5, 0.4);
            m.faces(mid, Vec3::new(a[0], (b[1] - a[1]) * 0.5, a[0]), Quat::IDENTITY, t.k.plate, t.k.coat.scale(k), (0..18).map(|k| out([fold(k + 1, b[0], b[1]), fold(k + 1, a[0], a[1]), fold(k, a[0], a[1]), fold(k, b[0], b[1])], mid)));
        }
        // ---- the ribs of it, and what they hold: a roll with all of the streets on it
        for (n, y) in [15.4f32, 20.8, 26.2, 31.4].into_iter().enumerate() {
            let wide = [10.8, 11.8, 12.0, 11.4][n];
            for q in LR {
                let pts: Vec<Vec3> = [0.04f32, 0.28, 0.54, 0.80].iter().map(|k| { let (s, c) = (k * std::f32::consts::PI).sin_cos(); Vec3::new(q * s * wide, y - 2.6 * k * k, -0.6 + c * (if c > 0.0 { 9.4 } else { 13.0 })) }).collect();
                pipe(m, &pts, &[1.4, 1.5, 1.3, 0.8], 4, t.bone());
            }
        }
        thorn(m, Vec3::new(0.0, 36.0, 9.6), Vec3::new(0.0, 4.0, 9.8), [15.0, 2.4], [11.0, 2.4], Vec3::X, t.iron());
        m.joint(DRUM, ROLL.into(), |m| {
            const N: usize = 12;
            let at = |k: usize, x: f32| { let (s, c) = (k as f32 / N as f32 * TAU).sin_cos(); ROLL + Vec3::new(x, s * ROUND, -c * ROUND) };
            let lit = on && t.k.kuro;
            let from = m.q.len();
            m.glow = lit;
            m.faces(ROLL, Vec3::splat(ROUND), Quat::IDENTITY, if t.k.kuro { "circuit" } else if s.tier < 2 { "sketch_map" } else { "map" }, if lit { t.sign.lerp(W, 0.4) } else { hx(0xC4B498) }, (0..N).map(|k| out([at(k + 1, 8.6), at(k, 8.6), at(k, -8.6), at(k + 1, -8.6)], ROLL)));
            m.glow = false;
            // (all of it three times round)
            for q in &mut m.q[from..] {
                let (a, b) = (q.p[1], q.p[0]);
                let turn = |p: Vec3| ((p.y - ROLL.y).atan2(-(p.z - ROLL.z)) / TAU).rem_euclid(1.0) * 3.0;
                let (lo, hi) = (turn(a).min(turn(b)), turn(a).max(turn(b)));
                let (lo, hi) = if hi - lo > 1.5 { (hi, lo + 3.0) } else { (lo, hi) };
                q.uv = q.p.map(|p| { let v = turn(p); Vec2::new(0.5 - p.x / 17.2, if (v - lo).abs() < 0.01 || (v - lo + 3.0).abs() < 0.01 { hi } else { lo }) });
            }
            for q in LR {
                m.horn(&[(ROLL + Vec3::X * q * 8.5).into(), (ROLL + Vec3::X * q * 9.5).into()], &[ROUND + 0.6], 9, t.trim.0, t.trim.1);
            }
        });
        // ---- its shoulders, the mouth in the middle of them, and the collar
        let shoulders = [Vec3::new(-13.4, 34.6, 1.6), Vec3::new(-9.4, 37.0, 1.2), Vec3::new(0.0, 37.4, 0.8), Vec3::new(9.4, 37.0, 1.2), Vec3::new(13.4, 34.6, 1.6)];
        m.horn(&shoulders.map(|v| v.to_array()), &[2.0, 3.6, 4.4, 3.6, 2.0], 7, t.coat.0, t.coat.1);
        for (i, q) in LR.into_iter().enumerate() {
            let o = Vec3::new(0.0, 36.4, -4.2);
            m.joint(LIP[i], o.into(), |m| {
                let pts: Vec<Vec3> = (0..5).map(|k| { let x = k as f32 * 0.5 - 1.0; o + Vec3::new(x * 4.8, q * (0.3 + 0.8 * (1.0 - x * x)) + 0.5 * x * x, -0.2 - 1.2 * (1.0 - x * x)) }).collect();
                pipe(m, &pts, &[0.3, 0.9, 1.2, 0.9, 0.3], 4, t.trim);
            });
        }
        m.pic(0.0, 34.9, -4.1, 8.0, 3.2, [0.0; 3], "cast_black", hx(0x282028));
        m.joint(COLLAR, [SEAT.x, 40.0, SEAT.z], |m| {
            m.lathe([0.0, 0.0, SEAT.z], [0.0, 1.0, 0.0], &[[3.4, 38.0], [6.0, 40.4], [5.8, 41.4], [3.6, 41.4], [3.3, 42.1], [0.0, 42.1]], 8, t.trim.0, t.trim.1);
        });
        // ---- behind the head, and over it: a back, and a hood in two halves that hang on that like doors
        for (y, big) in [(42.0f32, 3.7f32), (50.2, 3.6), (58.0, 3.5)] {
            vertebra(m, Vec3::new(0.0, y, 8.7), Vec3::Y, big, 7.8, t.bone());
        }
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(COWL[i], HINGE.into(), |m| half(m, q, &t));
        }
        // what it all hangs from goes up behind and over it; and there it is the letter that means that one may ask. It is a finger, with a light on the end of it
        pipe(m, &[Vec3::new(0.0, 60.0, 9.4), Vec3::new(0.0, 68.6, 8.4), Vec3::new(0.0, 72.4, 3.4), Vec3::new(0.0, 75.4, -0.6), Vec3::new(0.0, 80.0, -1.4)], &[2.0, 1.5, 1.7, 1.9, 1.2], 5, t.bone());
        m.glow = on;
        m.horn(&[[0.0, 79.8, -1.4], [0.0, 82.0, -1.4], [0.0, 84.2, -1.4]], &[1.2, 2.3, 1.0], 6, if on { "lamp_white" } else { "glass_dark" }, if on { t.sign } else { W });
        thorn(m, Vec3::new(0.0, 67.0, -1.0), Vec3::new(0.0, 64.6, -1.0), [7.0, 5.0], [5.4, 3.8], Vec3::X, if on { ("lamp_white", t.light) } else { ("glass_dark", W) });
        m.glow = false;
        pipe(m, &[Vec3::new(0.0, 73.4, 2.2), Vec3::new(0.0, 66.8, -1.0)], &[0.45], 3, ("cable_black", W));
        // ---- the one that it points with
        let [a, b, c, e] = finger();
        m.horn(&[(a + Vec3::new(-0.4, 0.4, 2.0)).into(), (a - Vec3::Z * 1.4).into()], &[2.4, 2.0], 6, t.trim.0, t.trim.1);
        m.joint(FINGER[0], a.into(), |m| {
            pipe(m, &[a - Vec3::Z * 0.6, a.lerp(b, 0.12), a.lerp(b, 0.5), b], &[0.6, 1.7, 1.0, 1.4], 5, t.bone());
            m.joint(FINGER[1], b.into(), |m| {
                pipe(m, &[b + (b - c) * 0.10, b.lerp(c, 0.06), b.lerp(c, 0.5), c], &[0.5, 1.6, 0.9, 1.2], 5, t.bone());
                m.joint(FINGER[2], c.into(), |m| {
                    pipe(m, &[c + (c - e) * 0.16, c.lerp(e, 0.10), c.lerp(e, 0.72)], &[0.4, 1.3, 0.8], 5, t.bone());
                    // (it was worn down to nothing, and was given a thimble)
                    m.horn(&[c.lerp(e, 0.60).into(), c.lerp(e, 0.92).into(), e.into()], &[1.1, 0.9, 0.4], 5, t.trim.0, t.trim.1);
                });
            });
        });
        // ---- and the one that it hears with
        let [a, b, c] = trumpet();
        m.horn(&[(a + Vec3::X * 0.8).into(), (a - Vec3::X * 1.2).into()], &[1.9], 6, t.trim.0, t.trim.1);
        pipe(m, &[a, Vec3::new(-10.4, 41.4, 3.6), Vec3::new(-5.0, 39.4, 3.4)], &[0.9], 4, (t.k.hose, RUB));
        m.joint(TRUMPET[0], a.into(), |m| {
            pipe(m, &[a, a.lerp(b, 0.5), b], &[1.3, 0.9, 1.2], 5, t.trim);
            m.joint(TRUMPET[1], b.into(), |m| {
                pipe(m, &[b + (b - c) * 0.10, b, b.lerp(c, 0.5), c], &[0.4, 1.3, 0.9, 1.1], 5, t.trim);
                m.joint(TRUMPET[2], c.into(), |m| {
                    // (it was cast from somebody's, larger)
                    m.lathe(c.into(), [0.0, 0.12, -1.0], &[[0.8, -0.6], [1.3, 1.2], [2.2, 2.6], [3.9, 3.8], [3.5, 4.0], [1.6, 2.4], [0.0, 1.6]], 8, t.trim.0, t.trim.1);
                });
            });
        });
        let o = a.lerp(b, 0.5);
        m.joint(SWALLOW, o.into(), |m| pipe(m, &[o - Vec3::Y * 1.4, o, o + Vec3::Y * 1.4], &[0.8, 1.6, 0.8], 5, t.trim));
        // ---- what people have stuck on it
        m.pic(-3.2, 17.0, 11.2, 5.4, 7.0, [0.0, 180.0, 4.0], "playbill", W);
        m.pic(3.4, 22.0, 11.24, 4.6, 5.6, [0.0, 180.0, -7.0], "paper", W);
    }

    // ------------------------------------------------------------- what it does

    /// Before any of it: is there anybody in?
    fn knocks(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.soul && !load.awake { vec![Beat::of(KNOCK, 2 + r.below(2) as u8, r.range(1.6, 2.2))] } else { vec![] }
    }
    fn answer(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = knocks(load, r);
        v.push(Beat::of(RUN, r.below(2) as u8, r.range(1.6, 2.3)));
        if r.chance(0.45) {
            v.push(Beat::of(BACK, r.below(3) as u8, r.range(0.8, 1.1)));
        }
        v.push(Beat::of(SEEK, r.below(3) as u8, r.range(1.3, 1.9)));
        if load.soul && r.chance(0.55) {
            // (it asks them, as one asks oneself)
            v.push(Beat::of(THINK, r.below(2) as u8, r.range(1.5, 2.2)));
            v.push(Beat::of(SEEK, r.below(3) as u8, r.range(0.8, 1.2)));
        }
        v.push(Beat::of(TAP, 2 + r.below(2) as u8, r.range(0.8, 1.1)));
        v.push(Beat::of(POINT, r.below(2) as u8, r.range(1.5, 2.2)));
        v.push(Beat::new(REST, r.range(1.0, 1.4)));
        v
    }
    fn listen(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = knocks(load, r);
        v.push(Beat::of(LEAN, r.below(3) as u8, r.range(1.3, 1.9)));
        if load.awake && (load.fear > 0.5 || r.chance(0.5)) {
            v.push(Beat::of(HUSH, r.below(2) as u8, r.range(1.4, 2.0)));
        }
        v.push(Beat::of(HEAR, r.below(4) as u8, r.range(1.9, 3.4)));
        if r.chance(0.4) {
            v.push(Beat::of(AGAIN, r.below(2) as u8, r.range(1.1, 1.6)));
            v.push(Beat::of(HEAR, r.below(4) as u8, r.range(1.4, 2.2)));
        }
        v.push(Beat::of(NOD, 1 + r.below(3) as u8, r.range(0.9, 1.4)));
        v.push(Beat::new(REST, r.range(1.2, 1.6)));
        v
    }
    fn feels(b: &Beat) -> Touch {
        match b.what {
            RUN | SEEK => Touch::Read,
            THINK => Touch::Waits,
            HUSH | KNOCK => Touch::Held,
            HEAR => Touch::Looked,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------- how it stands

    /// Where on the map it is, that they have asked for: a place on the front of the roll, from the middle of it.
    fn found(c: &Cue) -> [f32; 2] {
        [-5.4 + 10.8 * c.die(4), -2.6 + 5.6 * c.die(5)]
    }
    /// And that, or any other place on it, as it is there.
    fn on_map([x, y]: [f32; 2], over: f32) -> Vec3 {
        ROLL + Vec3::new(x, y, -((ROUND * ROUND - y * y).max(1.0).sqrt() + over))
    }
    /// How far it has been rolled on, degrees.
    fn rolled(c: &Cue) -> f32 {
        let way = if c.die(1) < 0.5 { 1.0 } else { -1.0 };
        let more = 38.0 + 30.0 * c.die(3);
        let back = c.is(BACK) || c.die(6) < 0.5;
        // (it comes to rest where it began, or it would have to be turned back when nobody asks any more)
        match c.beat.what {
            IDLE | LEAN | HEAR | HUSH | AGAIN | NOD => 5.0 * c.sway(0.031, 0.0) + 1.5 * c.sway(0.13, 0.4),
            RUN => way * (720.0 + if back { more } else { 0.0 }) * ease(c.k.powf(0.8)),
            BACK => way * (720.0 + more * (1.0 - thud(c.from(0.1, 0.9)).min(1.0))),
            _ => 0.0,
        }
    }

    fn pose(c: &Cue, j: &mut Joints) {
        let (b, s) = (c.beat, c.seats[0]);
        let busy = !c.is(IDLE);
        let awake = if s.here { s.awake } else { 0.0 };
        let breath = c.sway(0.5, 0.0);
        let face = SEAT + Vec3::Y * 6.0;
        let [yaw, pitch] = heeds(c, face);
        let you = c.eye.filter(|e| e.z < -20.0).unwrap_or(Vec3::new(0.0, 52.0, -70.0));
        let listening = match b.what { LEAN => c.from(0.1, 0.9), HEAR | HUSH | AGAIN | NOD => 1.0, REST if c.way == 1 => 1.0 - c.from(0.0, 0.8), _ => 0.0 };
        let reading = match b.what { RUN => c.from(0.1, 0.6), BACK | SEEK | TAP => 1.0, THINK => 1.0 - 0.8 * c.over(0.0, 0.3, 0.8, 1.0), POINT => 1.0 - c.from(0.0, 0.3), _ => 0.0 };
        let way = if b.arg & 1 == 0 { 1.0 } else { -1.0 };

        // ---- the face: to whoever asks; down at the map; and where the finger says
        let [x, _] = found(c);
        let (mut turn, mut tilt, mut roll) = ((yaw * 0.5).clamp(-30.0, 30.0) * awake, (pitch * 0.5).clamp(-12.0, 8.0) * awake - if s.here { 9.0 * (1.0 - awake) } else { 0.0 }, 0.0);
        (turn, tilt) = (turn + (-x * 1.6 - turn) * reading, tilt + (-17.0 - tilt) * reading);
        if c.is(POINT) {
            turn += (way * 34.0 - turn) * c.over(0.15, 0.45, 0.62, 0.9);
        }
        if c.is(KNOCK) {
            tilt += 9.0 * c.over(0.32, 0.6, 0.92, 1.0);
        }
        if c.is(NOD) {
            tilt -= 9.0 * hump((c.k * b.arg.max(1) as f32).fract());
        }
        // (it is the ear on that side)
        roll += 9.0 * listening + if c.is(AGAIN) { 5.0 * c.over(0.1, 0.4, 0.7, 1.0) } else { 0.0 };
        j.turn(COLLAR, Vec3::Y, turn).turn(COLLAR, Vec3::X, tilt + 0.4 * breath).turn(COLLAR, Vec3::Z, roll);
        j.turn(DRUM, Vec3::X, rolled(c));
        // ---- the hood: it shuts a little if they are afraid, or asleep, or if it is nobody else's business; and stands open for whoever comes next
        let shut = (listening + 0.45 * s.fear * awake + if s.here { 0.5 * (1.0 - awake) } else { -1.3 }).clamp(-1.3, 1.0) + 0.04 * breath;
        for (i, q) in LR.into_iter().enumerate() {
            j.turn(COWL[i], Vec3::Y, q * (16.0 * shut - 7.0));
        }
        // ---- when they speak it is this that speaks
        let said = s.voice.min(1.0) * (0.5 + 0.5 * (c.now * 17.0).sin().abs());
        for (i, q) in LR.into_iter().enumerate() {
            j.slide(LIP[i], Vec3::Y * q * (0.9 * said + if s.here { 0.0 } else { 0.35 })).turn(LIP[i], Vec3::X, -q * 14.0 * said);
        }

        // ---- the finger
        let [_, _, laid, tip] = finger();
        let along = (tip - laid).normalize_or(Vec3::NEG_Y);
        let long = (tip - laid).length();
        // (it is put where its tip is to be, and which way it points)
        let at = |tip: Vec3, way: Vec3| (tip - way.normalize_or(along) * long, way.normalize_or(along));
        // it taps, when it has to wait; one hears that it does not like it
        let drums = { let k = (c.t * 0.21).fract(); if k < 0.30 { hump((k / 0.10).fract()) } else { 0.0 } };
        let rest = if s.here { at(tip + Vec3::new(0.0, 0.3 * breath, -2.2 * drums * awake), along + Vec3::new(0.0, 0.0, -0.3 * drums * awake)) } else { at(Vec3::new(12.6 + 0.5 * c.sway(0.13, 0.0), 11.0, -8.4), Vec3::new(0.05, -1.0, 0.1)) };
        let press = Vec3::new(0.35, -0.35, 1.0);
        let wait = at(Vec3::new(7.0, 33.0, -16.0), Vec3::new(-0.75, -0.4, 0.5));
        let go = |a: (Vec3, Vec3), b: (Vec3, Vec3), k: f32| (a.0.lerp(b.0, k), a.1.lerp(b.1, k).normalize_or(along));
        let out = |a: (Vec3, Vec3), by: f32| (a.0 - Vec3::Z * by, a.1);
        // from where it hangs to where it is held up, by way of straight ahead
        let over = |low: (Vec3, Vec3), k: f32| { let ahead = at(Vec3::new(10.4, 31.0, -19.0), Vec3::new(-0.1, 0.05, -1.0)); go(go(low, ahead, k), go(ahead, at(Vec3::new(9.6, 40.0, -14.0), Vec3::new(-0.1, 1.0, -0.2)), k), k) };
        let f = found(c);
        let goal = at(on_map(f, 0.2), press);
        // along the lips; or along the jaw, as one does who has to think
        let head = j.at(COLLAR);
        let lips = { let a = at(SEAT + Vec3::new(-2.0, 3.6, -7.6), Vec3::new(-0.95, 0.10, 0.10)); (head.transform_point3(a.0), head.transform_vector3(a.1)) };
        let chin = { let a = at(SEAT + Vec3::new(3.4, 1.4, -8.0), Vec3::new(-0.75, 0.62, 0.18)); (head.transform_point3(a.0), head.transform_vector3(a.1)) };
        let (hand, points) = match b.what {
            RUN => go(rest, wait, c.from(0.0, 0.5)),
            BACK => wait,
            SEEK => {
                // it goes along the streets, and not straight there
                let from = [f[0] * -0.7 + 1.5 * way, if b.arg > 1 { -4.0 } else { 4.4 }];
                let turn = [f[0] * 0.8, from[1] * 0.6];
                let k = c.from(0.28, 0.95);
                let p = if k < 0.5 { [from[0] + (turn[0] - from[0]) * k * 2.0, from[1] + (turn[1] - from[1]) * k * 2.0] } else { [turn[0] + (f[0] - turn[0]) * (k * 2.0 - 1.0), turn[1] + (f[1] - turn[1]) * (k * 2.0 - 1.0)] };
                go(if c.was.what == THINK { chin } else { wait }, at(on_map(p, 0.6), press), c.from(0.0, 0.3))
            }
            THINK => { let k = c.over(0.0, 0.34, 0.82, 1.0); let h = go(goal, chin, k); let h = out(h, 5.0 * hump(k)); (h.0 + Vec3::Y * 0.5 * (c.since() * 7.0).sin() * c.over(0.36, 0.42, 0.72, 0.78), h.1) }
            TAP => { let n = c.from(0.0, 1.0) * b.arg.max(1) as f32; out(goal, 3.2 * hump(n.fract())) }
            POINT => {
                let there = at(Vec3::new(8.0 - way * 9.0, 35.0, -22.0), Vec3::new(-way * 0.8, 0.06, -0.6));
                go(out(goal, 4.0 * c.from(0.0, 0.2)), there, thud(c.from(0.08, 0.42)).min(1.03))
            }
            REST => if c.way == 0 { go(at(Vec3::new(8.0, 35.0, -22.0), Vec3::new(0.0, 0.06, -1.0)), rest, c.from(0.0, 0.9)) } else { over(rest, 1.0 - c.from(0.0, 0.9)) },
            // on the brow, as on a door
            KNOCK => {
                let a = at(SEAT + Vec3::new(1.4, 9.8, -8.0), Vec3::new(-0.42, 0.16, 0.90));
                let n = (((c.k - 0.30) / 0.46).clamp(0.0, 0.999) * b.arg.max(1) as f32).fract();
                let to = out((head.transform_point3(a.0), head.transform_vector3(a.1)), 2.4 * hump(n));
                let k = c.over(0.0, 0.28, 0.80, 1.0);
                out(go(rest, to, k), 4.0 * hump(k))
            }
            // one moment, it says
            LEAN => over(rest, c.from(0.1, 0.7)),
            HUSH => { let k = c.over(0.0, 0.32, 0.76, 1.0); out(go(at(Vec3::new(9.6, 40.0, -14.0), Vec3::new(-0.1, 1.0, -0.2)), lips, k), 5.0 * hump(k)) }
            HEAR | AGAIN | NOD => at(Vec3::new(9.6, 40.0 + 0.6 * breath, -14.0), Vec3::new(-0.1, 1.0, -0.2)),
            _ => rest,
        };
        j.reach(FINGER, hand, Vec3::new(1.0, -0.1, -0.6));
        j.face(FINGER[2], Quat::from_rotation_arc(along, points), 1.0);

        // ---- what it hears with. It turns that to whoever is there even if they have not said anything
        let near = (yaw / 60.0).clamp(-1.0, 1.0);
        let idly = BELL + Vec3::new(-0.6 * near, 0.5 * c.sway(0.11, 0.0), -0.5 + 0.5 * c.sway(0.07, 0.3));
        // to within a hand's breadth of their mouth, but no farther than it goes
        let mouth = you - Vec3::Y * 4.0;
        let from = EAR + Vec3::new(1.0, 0.0, -2.0);
        let d = mouth - from;
        let close = from + d.normalize_or(Vec3::NEG_Z) * (d.length() - 12.0).clamp(8.0, 16.6);
        let nearer = if c.is(AGAIN) { c.over(0.05, 0.35, 0.7, 1.0) } else { 0.0 };
        let limp = EAR + Vec3::new(0.6 + 0.4 * c.sway(0.1, 0.0), -15.0, -5.0);
        let bell = (if s.here { idly } else { limp }).lerp(close + d.normalize_or(Vec3::NEG_Z) * 1.4 * nearer + Vec3::Y * 0.3 * breath, listening);
        let bell = bell + Vec3::new(-3.0, 1.5, -2.0) * hump(listening);
        j.reach(TRUMPET, bell, Vec3::new(-0.35, 1.0, 0.0));
        let look = if s.here || busy { (mouth - bell).normalize_or(Vec3::NEG_Z) } else { Vec3::new(0.1, -0.9, -0.4).normalize() };
        // (it cocks it, once to each side)
        let cock = Quat::from_axis_angle(look, (0.35 * c.sway(0.17, 0.2) + 0.5 * nearer) * if c.is(HEAR) { 1.6 } else { 1.0 });
        let own = Vec3::new(0.0, 0.12, -1.0).normalize();
        let k = if s.here { 0.35 + 0.65 * listening } else { 1.0 };
        j.face(TRUMPET[2], (cock * Quat::from_rotation_arc(own, own.lerp(look, k).normalize_or(own))).normalize(), 1.0);
        // what has been said goes down it, word by word
        let [a, b0, c0] = trumpet();
        let n = if matches!(b.what, HEAR | AGAIN) { (c.since() * 1.1).fract() } else { 0.0 };
        // (and where it is back again before the next one nobody sees it)
        let (n, big) = if n < 0.72 { (n / 0.72, ease((hump(n / 0.72) * 3.0).min(1.0))) } else { (1.0 - ease((n - 0.72) / 0.28), 0.0) };
        let p = if n < 0.5 { j.at(TRUMPET[1]).transform_point3(c0.lerp(b0, n * 2.0)) } else { j.at(TRUMPET[0]).transform_point3(b0.lerp(a, n * 2.0 - 1.0)) };
        let to = if n < 0.5 { j.pivot(TRUMPET[1]) - j.pivot(TRUMPET[2]) } else { j.pivot(TRUMPET[0]) - j.pivot(TRUMPET[1]) };
        j.slide(SWALLOW, p - a.lerp(b0, 0.5));
        j.face(SWALLOW, Quat::from_rotation_arc(Vec3::Y, to.normalize_or(Vec3::Y)), 1.0);
        j.size(SWALLOW, Vec3::splat(0.45 + 0.65 * big));
    }

    fn hold(_: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
        (hand == 0).then(|| { let m = j.at(COLLAR); Grip::new(place(m.transform_point3(SEAT), Quat::from_mat3a(&m.matrix3).normalize())) })
    }

    fn fx(c: &Cue, _: &Joints, out: &mut Vec<Fx>) {
        if c.full > 0.5 {
            out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, 60.0, -5.0), way: Vec3::X * 74.0, much: 0.5, hue: 0xFFEFD0 });
        }
    }

    fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            RUN => &[Heard(0.02, "ratchet", 0.3), Heard(0.12, "page", 0.25), Heard(0.45, "page", 0.2), Heard(0.80, "clunk", 0.2)],
            BACK => &[Heard(0.05, "ratchet", 0.25), Heard(0.60, "clunk", 0.2)],
            SEEK => &[Heard(0.30, "scribble", 0.12)],
            THINK => &[Heard(0.40, "drum_fingers", 0.15)],
            TAP => &[Heard(0.02, "tick", 0.35), Heard(0.34, "tick", 0.35), Heard(0.67, "tick", 0.4)],
            POINT => &[Heard(0.10, "servo", 0.2)],
            KNOCK => &[Heard(0.30, "knock", 0.25), Heard(0.53, "knock", 0.25)],
            LEAN => &[Heard(0.05, "creak_brass", 0.25), Heard(0.30, "hatch", 0.15)],
            HUSH => &[Heard(0.30, "servo", 0.12)],
            AGAIN => &[Heard(0.10, "creak_brass", 0.2)],
            NOD => &[Heard(0.05, "tick", 0.2)],
            REST => &[Heard(0.10, "servo", 0.15), Heard(0.90, "clunk", 0.15)],
            _ => &[],
        }
    }

    pub const RIG: Rig = Rig {
        kind: p::HEAD_KIOSK,
        draw: head_kiosk,
        calls: "the post",
        says: "One asks it the way. It has a map, an ear and a finger; and somebody who has been everywhere, or says so.",
        ways: &[
            Way { calls: "answer", says: "The map runs, the finger finds it, and taps.", plan: answer },
            Way { calls: "listen", says: "It puts its ear out, and the hood comes down, so that nobody else need hear where one is going.", plan: listen },
        ],
        pose,
        hold,
        fx,
        feels,
        heard,
        hum: None,
        places: 1,
        ports: &[],
        solid: &[],
    };
}

pub static RIGS: [Rig; 3] = [lamp::RIG, signal::RIG, post::RIG];
