//! What stands in the street with somebody in it: a lamp, a signal, and a post that one asks the way of.

use super::shapes::{Skin, OILED, RUB};
use crate::color::Rgb;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::TAU;

pub use self::lamp::head_lamp;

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
            (_, true) => (("blued", W), ("red_lacquer", W), ("gold", W)),
        };
        Town { k, coat, lining, trim, light: if k.kuro { hx(0xC8F0FF) } else { hx(0xFFE4B0) } }
    }
    fn bone(&self) -> Paint {
        (self.k.bone, self.k.tint)
    }
    fn iron(&self) -> Paint {
        (self.k.plate, self.k.coat)
    }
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
        m.faces(mid, Vec3::new(r, l * 0.5, r), Quat::from_rotation_arc(Vec3::Y, way(i)), t, c, (0..n).map(|k| { let j = (k + 1) % n; (out([b[k], a[k], a[j], b[j]], mid).0, from) }));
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
        shell(m, at(3.0, 0.2, 0.1), at(6.8, 0.0, 0.0), [8.6 * big, 3.0 * big], [9.6 * big, 2.0 * big], n, back, palm, true);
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
    fn put(&self, j: &mut Joints, arm: [u8; 3], h: Hand, elbow: Vec3, stir: impl Fn(usize) -> f32) {
        j.reach(arm, h.at, elbow);
        j.face(arm[2], h.turn, 1.0);
        let bend = self.f.cross(self.n);
        for i in 0..4 {
            // (the last of them is the one that one points with)
            let (id, k, curl) = (self.first + i as u8 * 2, stir(i), if i == 3 { h.curl * (1.0 - h.point) } else { h.curl + (74.0 - h.curl) * h.point });
            j.turn(id, self.n, self.fan(i, h.fan)).turn(id, bend, curl + k);
            j.turn(id + 1, bend, curl * 1.15 + k * 0.6);
        }
        let over = (self.f * 0.6 + self.thumb * 0.8).cross(self.n);
        j.turn(self.first + 8, over, h.thumb).turn(self.first + 9, over, h.thumb * 0.8);
    }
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
}
impl Hand {
    fn to(self, o: Hand, k: f32) -> Hand {
        let l = |a: f32, b: f32| a + (b - a) * k;
        Hand { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k), curl: l(self.curl, o.curl), fan: l(self.fan, o.fan), thumb: l(self.thumb, o.thumb), point: l(self.point, o.point) }
    }
    /// The same, on something that has moved.
    fn on(self, m: &Affine3A) -> Hand {
        Hand { at: m.transform_point3(self.at), turn: (Quat::from_mat3a(&m.matrix3).normalize() * self.turn).normalize(), ..self }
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
    const SHOULDER: Vec3 = Vec3::new(6.4, 84.0, 6.4);
    const ELBOW: Vec3 = Vec3::new(12.0, 95.4, 10.2);
    const WRIST: Vec3 = Vec3::new(11.4, 108.6, 2.4);
    /// How far what burns is drawn in when it does not.
    const DEEP: f32 = 1.5;
    const CRANK_AT: Vec3 = Vec3::new(1.3, 7.2, -5.4);
    /// Two ends of the one tendon it has.
    const TENDON: [Vec3; 2] = [Vec3::new(-2.2, 39.0, 7.0), Vec3::new(-2.0, 74.0, 11.6)];

    fn side(v: Vec3, q: f32) -> Vec3 {
        Vec3::new(v.x * q, v.y, v.z)
    }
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
                length(m, 54.6, 85.5, &[(58.8, 5.9, 9.0), (67.6, 5.5, 8.6), (76.0, 5.2, 8.2)]);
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
                        pipe(m, &pts, &[1.2, 1.1, 1.0, 0.7], 3, ("glass", W));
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
        let (a, b, c) = (side(SHOULDER, q), side(ELBOW, q), side(WRIST, q));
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
        let mut v = vec![Beat::of(PRICK, r.below(3) as u8, r.range(0.9, 1.5)), Beat::of(STOOP, hand, r.range(2.4, 3.2))];
        for _ in 0..1 + r.below(2) {
            v.push(Beat::of(SEEK, hand | (r.below(2) as u8) << 1, r.range(2.0, 3.4)));
        }
        v.push(Beat::of(FIND, hand, r.range(1.8, 3.8)));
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
        c.eye.filter(|e| e.z < 10.0).map_or(nobody, |e| nobody.lerp(e, 1.0 - ease(((Vec3::new(e.x, 0.0, e.z).length() - 110.0) / 60.0).clamp(0.0, 1.0))))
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
        let (mut turn, mut tilt) = (yaw * 0.55, (pitch * 0.55).clamp(-24.0, 9.0));
        match b.what {
            PRICK => { let k = c.over(0.0, 0.3, 0.8, 1.0); turn += (if b.arg & 1 == 0 { 26.0 } else { -26.0 }) * k; tilt += 5.0 * k; }
            CHAFE | WIND | MISS => tilt += 6.0,
            CUP | SHUT | PEEP | EYES => (turn, tilt) = (turn * 0.3, tilt * 0.4),
            _ => {}
        }
        if s.here && awake < 1.0 && !busy {
            (turn, tilt) = (turn * awake, tilt * awake - 13.0 * (1.0 - awake));
        }
        j.turn(COLLAR, Vec3::Y, turn).turn(COLLAR, Vec3::X, tilt + 0.5 * breath);
        let seek = match b.what { SEEK => { let way = if b.arg & 2 == 0 { 1.0 } else { -1.0 }; way * 15.0 * (c.k * TAU).sin() } _ => 0.0 };
        let aim = at + Vec3::X * seek;
        j.aim(COLLAR, Vec3::NEG_Z, aim, high.min(1.0) * 0.92);
        for (i, q) in LR.into_iter().enumerate() {
            let open = if s.here { 3.0 * s.voice.min(1.0) - 3.5 * s.fear * awake + 0.8 * breath } else { 27.0 + 1.5 * breath };
            j.turn(RIBS[i], Vec3::Y, -q * open);
        }

        // ---- the hands
        let head = j.at(COLLAR);
        let back = j.at(BACK[1]);
        for (i, q) in LR.into_iter().enumerate() {
            let p = palm(i);
            let hand = |at: [f32; 3], f: [f32; 3], n: [f32; 3], curl: f32| Hand { at: side(at.into(), q), turn: p.turned(side(f.into(), q), side(n.into(), q)), curl, fan: 0.0, thumb: 0.0, point: 0.0 };
            // over the crown, and the light runs down off them
            let roof = Hand { at: p.o + Vec3::Y * (0.5 * breath - 0.8 * s.fear * awake), turn: Quat::IDENTITY, curl: 3.0 + 1.5 * breath + 5.0 * s.fear * awake - 7.0 * s.voice.min(1.0), fan: 1.5, thumb: 4.0, point: 0.0 }.on(&head);
            // held out, with nobody in them: it is waiting to be given somebody
            let bowl = Hand { fan: -1.0, thumb: 10.0, ..hand([7.4, 86.4, -8.6], [-0.80, 0.10, -0.58], [0.10, 0.99, -0.05], 24.0 + 2.0 * breath) }.on(&back);
            // palm on palm, before the brow
            let pray = |gap: f32, y: f32, slide: f32| hand([1.5 + gap, y, -11.4], [-0.02 - gap * 0.05, 0.96, 0.24], [-1.0, 0.0, 0.0], 0.0).slid(&p, slide);
            // and one of them over the brow, as one does who looks at something far away
            let visor = Hand { fan: 1.0, ..hand([10.2, 103.4, -7.4], [-0.97, 0.06, -0.24], [-0.05, -0.96, 0.26], 6.0) }.on(&head);
            let mine = i as u8 == b.arg & 1;
            let rest = if !s.here { bowl } else if awake < 0.5 && i == 1 { visor } else { roof };
            let h = match b.what {
                WIND => rest.to(pray(1.0, 102.0, 0.0).on(&head), c.from(0.45, 1.0)),
                CHAFE => {
                    // to and fro, faster and faster
                    let k = c.since();
                    pray(0.0, 102.0, 2.1 * q * (k * (13.0 + 5.0 * k)).sin() * c.over(0.0, 0.1, 0.9, 1.0)).on(&head)
                }
                MISS => { let k = c.over(0.05, 0.35, 0.65, 1.0); let h = pray(0.3 * k, 102.0, 0.0).on(&head); h.opened(&p, 26.0 * k * q) }
                TAKE => {
                    let open = pray(1.2, 102.0, 0.0).on(&head).opened(&p, 62.0 * q);
                    pray(0.0, 102.0, 0.0).on(&head).to(open, thud(c.from(0.0, 0.26)).min(1.0)).to(roof, c.from(if mine { 0.40 } else { 0.52 }, 1.0))
                }
                SHADE if mine => roof.to(visor, c.over(0.02, 0.26, 0.72, 1.0)),
                CUP => rest.to(pray(5.4, 91.0, 0.0).on(&head).opened(&p, 24.0 * q), c.from(if mine { 0.0 } else { 0.12 }, 0.72)),
                SHUT => pray(5.4 * (1.0 - c.from(0.1, 0.62)), 91.0, 0.0).on(&head).opened(&p, 24.0 * q * (1.0 - c.from(0.1, 0.62))),
                PEEP => pray(0.0, 91.0, 0.0).on(&head).opened(&p, 17.0 * q * c.over(0.10, 0.32, 0.6, 0.86)),
                EYES => {
                    let over = Hand { curl: 5.0 + 2.0 * c.sway(0.9, 0.1 * i as f32), ..hand([11.0, 95.6, -11.4 - 0.5 * q], [-1.0, 0.06, -0.02], [0.02, 0.0, 1.0], 5.0) }.on(&head);
                    let away = pray(0.0, 91.0, 0.0).on(&head);
                    // (and a little down, at the end, as one does it)
                    let down = Hand { at: over.at + head.transform_vector3(Vec3::NEG_Y * 2.6 * c.from(0.62, 0.92)), ..over };
                    away.to(down, c.from(if mine { 0.0 } else { 0.10 }, 0.42))
                }
                HOME => {
                    let from = if c.was.what == EYES { hand([11.0, 93.0, -11.4 - 0.5 * q], [-1.0, 0.06, -0.02], [0.02, 0.0, 1.0], 5.0).on(&head) } else { pray(0.0, 91.0, 0.0).on(&head) };
                    let out = Hand { at: from.at + Vec3::new(q * 3.0, 4.0, -3.0), ..from };
                    from.to(out, c.from(0.0, 0.35)).to(rest, c.from(0.15, 1.0))
                }
                STOOP | SEEK | FIND | RISE => {
                    let k = match b.what { STOOP => c.from(0.1, 0.8), RISE => 1.0 - c.from(0.25, 0.95), _ => 1.0 };
                    let to = if mine {
                        // the light goes before
                        let eyes = head.transform_point3(SEAT + Vec3::new(0.0, 6.0, -6.0));
                        let way = (aim - eyes).normalize_or(Vec3::NEG_Z);
                        let near = if c.is(FIND) { 5.0 * c.over(0.1, 0.5, 0.8, 1.0) } else { 0.0 };
                        let o = eyes + way * (9.0 + near) + Vec3::Y * 9.0 + Vec3::X * (q * 5.0 + seek * 0.35);
                        let palm = (aim - o).normalize_or(Vec3::NEG_Y);
                        let f = (Vec3::new(-q * 0.7, 0.25, -0.5) - palm * Vec3::new(-q * 0.7, 0.25, -0.5).dot(palm)).normalize_or(Vec3::NEG_Z);
                        Hand { at: o, turn: p.turned(f, palm), curl: 4.0 + 2.0 * breath, fan: 3.0, thumb: 0.0, point: 0.0 }
                    } else if c.is(FIND) {
                        // and the other says: there
                        let eyes = head.transform_point3(SEAT + Vec3::new(q * 9.0, 2.0, -7.0));
                        let way = (at - eyes).normalize_or(Vec3::NEG_Z);
                        let n = (Vec3::new(-q * 0.8, -0.6, 0.0) - way * Vec3::new(-q * 0.8, -0.6, 0.0).dot(way)).normalize_or(Vec3::NEG_Y);
                        let there = Hand { at: eyes, turn: p.turned(way, n), curl: 6.0, fan: 0.0, thumb: 30.0, point: 1.0 };
                        visor.to(there, c.over(0.12, 0.45, 0.8, 1.0))
                    } else {
                        visor
                    };
                    rest.to(to, k)
                }
                _ => rest,
            };
            let stir = |n: usize| if busy { 0.0 } else { 2.2 * c.sway(0.31, 0.17 * n as f32 + 0.5 * i as f32) * (1.0 + s.fear) };
            p.put(j, ARM[i], h, Vec3::new(q, -0.35, 0.55), stir);
            // what burns is drawn in when it does not
            let l = lit(c);
            let out = if c.full > 0.5 { l.min(1.0) - 1.0 } else { l.min(1.0) };
            j.slide(BULB[i], p.n * DEEP * out).size(BULB[i], Vec3::splat(0.55 + 0.45 * l.clamp(0.0, 1.15)));
        }

        // ---- the crank goes round by itself, tooth by tooth; and what it sends up goes up
        let wound = if c.is(WIND) { let n = c.k * (9.0 + 3.0 * b.arg as f32); (n.floor() + thud(n.fract()).min(1.0)) * 60.0 } else { 6.0 * breath };
        j.turn(CRANK, Vec3::Z, -wound);
        let up = match b.what { WIND => c.from(0.1, 1.0), IDLE if c.full > 0.5 => (c.t * 0.11).fract(), _ => 0.0 };
        let y = 16.0 + 67.0 * up;
        let (low, high) = (j.at(BACK[0]), j.at(BACK[1]));
        let p = wind(y);
        let (k0, k1) = (((y - 30.0) / 10.0).clamp(0.0, 1.0), ((y - 49.6) / 10.0).clamp(0.0, 1.0));
        let p = p.lerp(low.transform_point3(p), k0).lerp(high.transform_point3(p), k1);
        j.slide(GULP, p - wind(16.0)).size(GULP, Vec3::splat(0.4 + 0.6 * ease((hump(up) * 5.0).min(1.0))));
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

pub static RIGS: [Rig; 1] = [lamp::RIG];
