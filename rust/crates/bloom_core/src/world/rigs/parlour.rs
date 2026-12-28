//! What stands indoors with somebody in it: an ornament, a till, a box beside a door, and one that tells fortunes.
//!
//! The ornament is the oldest of them. A glass bell keeps the dust off, and there had been clocks under them, and birds, before somebody thought of this. Three fingers of brass hold the glass. They lift it when there
//! are guests, and then one of them goes and puts a hair straight, or lifts a chin, as one does with a child that is to be looked at. It has to be wound. There is a ring in there too, on the velvet, and nobody has ever
//! said whose.
//!
//! The till has a hand, for the change. It drums its fingers when nobody buys anything. Whoever is in it only has to know what things cost, and says that it goes right through them each time the drawer comes out. The
//! drawer has got teeth, against fingers; and a coin that does not sound as it should is put between them, and then one looks at the coin. When something is weighed one ought to keep an eye on the thumb.
//!
//! The box beside the door was a letterbox. There are lids to it, and lashes, against the draught; and when one rings they go up, and one is looked at, from the shoes to the hat. A bell rings somewhere further in. It
//! can be shut from outside. The bolt is on the inside.
//!
//! And the one with the curtains takes a coin on its tongue, as it was taught to. One hears it go down, rib after rib. Then there are two small hands and three cards; and the hands know very well which is which, for
//! they have had the same cards for eleven years. That is why they stop, now and then, before they turn one over.
//!
//! One gets used to them. It takes about a week. That is what there is to be afraid of.

use super::shapes::{Skin, IVORY, OILED};
use crate::color::Rgb;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, GOING};
use crate::world::rig::*;
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

pub use self::bell::head_bell;
pub use self::fortune::fortune_box;
pub use self::niche::door_niche;
pub use self::till::head_till;

// ---------------------------------------------------------------------------------------- what all four of them are made with

/// A picture, and what colour it is painted.
type Paint = (&'static str, Rgb);

/// The other side of what is on the right of it.
fn side(v: Vec3, q: f32) -> Vec3 {
    Vec3::new(v.x * q, v.y, v.z)
}
/// The elbow of an arm of two equal lengths that goes from there to there and is bent that way.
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
/// A small wheel with teeth, about an axis: one sees both sides of it and its edge.
fn wheel(m: &mut M, o: Vec3, axis: Vec3, r: f32, wide: f32, teeth: usize, (t, c): Paint) {
    let w = axis.normalize_or(Vec3::Z);
    let (x, n) = (w.any_orthonormal_vector(), teeth * 2);
    let z = x.cross(w);
    let at = |k: usize, h: f32| { let (s, c) = (k as f32 / n as f32 * TAU).sin_cos(); o + w * h + (x * c + z * s) * r * if k % 2 == 0 { 1.0 } else { 0.82 } };
    let mut v = vec![];
    for k in 0..n {
        v.push(out([at(k, wide * 0.5), at(k, -wide * 0.5), at(k + 1, -wide * 0.5), at(k + 1, wide * 0.5)], o));
        if k % 2 == 1 {
            for h in LR {
                v.push(out([o + w * h * wide * 0.5, at(k, h * wide * 0.5), at(k + 1, h * wide * 0.5), at(k + 2, h * wide * 0.5)], o));
            }
        }
    }
    m.faces(o, Vec3::new(r, r, wide * 0.5), Quat::from_rotation_arc(Vec3::Z, w), t, c, v);
}

/// The same, with an inside and an outside: a finger, a palm. `n` is where the inside looks; `end`: whether one sees the end of it.
#[allow(clippy::too_many_arguments)]
fn shell(m: &mut M, a: Vec3, b: Vec3, wa: [f32; 2], wb: [f32; 2], n: Vec3, back: Paint, palm: Paint, end: bool) {
    let w = (b - a).normalize_or(Vec3::Y);
    let n = (n - w * n.dot(w)).normalize_or(w.any_orthonormal_vector());
    let x = w.cross(n);
    let at = |o: Vec3, s: [f32; 2], i: usize| o + x * s[0] * [-0.5, 0.5, 0.33, -0.33][i] + n * s[1] * [0.45, 0.45, -0.55, -0.55][i];
    let mid = (a + b) * 0.5;
    let q = |i: usize, j: usize| out([at(b, wb, j), at(a, wa, j), at(a, wa, i), at(b, wb, i)], mid);
    let (h, turn) = (Vec3::new(wa[0].max(wb[0]), (b - a).length(), wa[1].max(wb[1])) * 0.5, Quat::from_mat3(&glam::Mat3::from_cols(x, w, -n)).normalize());
    let tip = end.then(|| out([0, 1, 2, 3].map(|i| at(b, wb, i)), mid));
    m.faces(mid, h, turn, back.0, back.1, [q(1, 2), q(2, 3), q(3, 0)].into_iter().chain(tip));
    m.faces(mid, h, turn, palm.0, palm.1, [q(0, 1)]);
}
/// A band that goes along through so many points and stands upright: so high, and so thick towards the back. Its ends are in something.
fn band(m: &mut M, pts: &[Vec3], high: f32, thick: f32, (t, c): Paint) {
    for w in pts.windows(2) {
        let (a, b, mid) = (w[0], w[1], (w[0] + w[1]) * 0.5 + Vec3::new(0.0, high * 0.5, thick * 0.5));
        let (u, d) = (Vec3::Y * high, Vec3::Z * thick);
        let v = [[a + u, a, b, b + u], [a + u + d, a + u, b + u, b + u + d], [a, a + d, b + d, b], [b + u + d, b + d, a + d, a + u + d]].map(|q| out(q, mid));
        m.faces(mid, Vec3::new((b.x - a.x).abs(), high, thick) * 0.5, Quat::IDENTITY, t, c, v);
    }
}
/// The line of an arch: up on one side, over, and down on the other, round `x`, so wide, from there and with its shoulders there; and so much larger all round.
fn arch(x: f32, r: f32, y: [f32; 2], more: f32, z: f32) -> Vec<Vec3> {
    let r = r + more;
    let mut v = vec![Vec3::new(x - r, y[0], z)];
    v.extend((0..=6).map(|i| { let (s, c) = (i as f32 * TAU / 12.0).sin_cos(); Vec3::new(x - c * r, y[1] + s * r, z) }));
    v.push(Vec3::new(x + r, y[0], z));
    v
}
/// What is inside such a line, seen from in front, or from behind.
fn filled(m: &mut M, v: &[Vec3], front: bool, (t, c): Paint) {
    let n = v.len();
    let mid = v.iter().sum::<Vec3>() / n as f32;
    let from = mid + if front { Vec3::Z } else { Vec3::NEG_Z };
    let h = v.iter().map(|p| (*p - mid).abs()).fold(Vec3::splat(0.1), Vec3::max);
    m.faces(mid, h, Quat::IDENTITY, t, c, (0..n / 2 - 1 + n % 2).map(|i| out([v[i], v[i + 1], v[n - 2 - i], v[n - 1 - i]], from)));
}
/// What is between two such lines, one behind the other: seen from inside the arch, or from outside.
fn vault(m: &mut M, a: &[Vec3], b: &[Vec3], inside: bool, (t, c): Paint) {
    let mid = a.iter().chain(b).sum::<Vec3>() / (a.len() + b.len()) as f32;
    let h = a.iter().map(|p| (*p - mid).abs()).fold(Vec3::splat(0.1), Vec3::max);
    let v = (0..a.len() - 1).map(|i| { let q = [a[i], b[i], b[i + 1], a[i + 1]]; let (q, u) = out(q, mid); (if inside { [q[3], q[2], q[1], q[0]] } else { q }, u) });
    m.faces(mid, h, Quat::IDENTITY, t, c, v);
}

/// What a house of that people and that purse puts on a counter, or into the wall beside its door.
#[derive(Clone, Copy)]
struct House {
    /// what it is made of, and what that stands on; what is polished on it; what it is lined with, where there is somebody in it
    wood: Paint,
    foot: Paint,
    metal: Paint,
    lining: Paint,
    bone: Paint,
    /// the coat of its servants, and its light
    cloth: Rgb,
    light: Rgb,
    kuro: bool,
}
impl House {
    fn of(s: &Look) -> House {
        let k = Skin::of(s);
        let (wood, metal, lining) = match (k.kuro, s.culture, s.tier) {
            (false, 2, 0) => (("crate", hx(0xC8B8A0)), ("rust_plate", hx(0xE0C0A0)), ("ceramic", hx(0xA89878))),
            (false, 2, 1) => (("oak_planks", hx(0xC8B0A0)), ("steel", W), ("ceramic", hx(0xB8C4B0))),
            (false, 2, 2) => (("panel_oak", W), ("brass", OILED), ("ceramic", hx(0x5E8A74))),
            (false, 2, 3) => (("panel_oak", hx(0xD8B8A0)), ("brass", W), ("ceramic", hx(0x3E6A58))),
            (false, 2, _) => (("panel_dark", W), ("gold", W), ("velvet", hx(0x2A4468))),
            (true, _, 0) => (("rust_plate", hx(0xB0A8B8)), ("steel_dark", W), ("red_lacquer", hx(0x907070))),
            (true, _, 1) => (("steel_dark", W), ("steel", hx(0xB0B0C0)), ("red_lacquer", hx(0xC0A0A0))),
            (true, _, 2) => (("cladding_black", W), ("brushed", OILED), ("red_lacquer", hx(0xE0C0C0))),
            (true, _, 3) => (("cladding_black", W), ("brushed", W), ("red_lacquer", W)),
            (true, _, _) => (("lacquer_black", W), ("gold", W), ("red_lacquer", W)),
            _ => ((s.panel, W), (s.metal, W), ("velvet", s.cloth)),
        };
        House {
            wood,
            foot: (k.plate, k.coat),
            metal,
            lining,
            bone: (k.bone, k.tint),
            cloth: if k.kuro { hx(0x3A3A46) } else { hx(0x34383E) },
            light: if k.kuro { s.one(701, &[hx(0x40E8FF), hx(0xFF5AA8), hx(0xA070FF)]) } else { hx(0xFFE4B0) },
            kuro: k.kuro,
        }
    }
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
    /// One that lies there, with the fingers that way and the palm towards that: a left or a right one, as one has them.
    fn new(first: u8, o: Vec3, f: Vec3, n: Vec3, right: bool, big: f32) -> Palm {
        let f = f.normalize_or(Vec3::NEG_Z);
        let n = (n - f * n.dot(f)).normalize_or(f.any_orthonormal_vector());
        Palm { first, o, f, n, thumb: f.cross(n) * if right { 1.0 } else { -1.0 }, big }
    }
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
    /// It is put there on the arm of those three joints, and the fingers are bent; `stir` is what each does besides (the thumb is the fifth).
    fn put(&self, j: &mut Joints, arm: [u8; 3], h: Hand, stir: impl Fn(usize) -> f32) {
        j.reach(arm, h.at, h.elbow);
        j.face(arm[2], h.turn, 1.0);
        let bend = self.f.cross(self.n);
        let fan = |i: f32| (i - 1.5) * h.fan * self.n.cross(self.f).dot(self.thumb).signum();
        for i in 0..4 {
            // (the last of them is the one that one points with)
            let (id, k, curl) = (self.first + i as u8 * 2, stir(i), if i == 3 { h.curl * (1.0 - h.point) } else { h.curl + (74.0 - h.curl) * h.point });
            j.turn(id, self.n, fan(i as f32)).turn(id, bend, curl + k);
            j.turn(id + 1, bend, curl * 1.15 + k * 0.6);
        }
        let over = (self.f * 0.6 + self.thumb * 0.8).cross(self.n);
        let k = h.thumb + stir(4);
        j.turn(self.first + 8, self.n, fan(6.0)).turn(self.first + 8, over, k).turn(self.first + 9, over, k * 0.8);
    }
    /// Laid there, with the fingers that way and the palm towards that.
    fn laid(&self, at: Vec3, f: Vec3, n: Vec3, curl: f32) -> Hand {
        Hand { at, turn: both(self.f, self.n, f, n), curl, fan: 3.0, thumb: 4.0, point: 0.0, elbow: Vec3::Y }
    }
    /// The same, so that what is between its finger and its thumb is there, and not its wrist.
    fn takes(&self, what: Vec3, f: Vec3, n: Vec3, curl: f32) -> Hand {
        let h = self.laid(what, f, n, curl);
        Hand { at: what - h.turn * self.pinch(), ..h }
    }
    /// What is between its finger and its thumb, from its wrist.
    fn pinch(&self) -> Vec3 {
        (self.f * 10.2 + self.n * 4.4 + self.thumb * 3.2) * self.big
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
    /// From one to the other by way of a third.
    fn via(self, mid: Hand, o: Hand, k: f32) -> Hand {
        self.to(mid, k).to(mid.to(o, k), k)
    }
    /// The same, so much higher, or further along.
    fn by(self, d: Vec3) -> Hand {
        Hand { at: self.at + d, ..self }
    }
    fn bent(self, elbow: Vec3) -> Hand {
        Hand { elbow, ..self }
    }
    /// With its thumb bent so far.
    fn thumbed(self, thumb: f32) -> Hand {
        Hand { thumb, ..self }
    }
    fn points(self) -> Hand {
        Hand { point: 1.0, ..self }
    }
}
/// Over a long way against a stop.
fn flung(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    if k < 0.7 { (k / 0.7).powi(2) } else { 1.0 - 0.05 * hump((k - 0.7) / 0.15) + 0.02 * hump(((k - 0.85) / 0.15).max(0.0)) }
}
/// Which way a head has to turn to look at something: degrees to the left, and up.
fn toward(from: Vec3, at: Vec3) -> [f32; 2] {
    let d = at - from;
    [(-d.x).atan2(-d.z).to_degrees(), d.y.atan2((d.x * d.x + d.z * d.z).sqrt()).to_degrees()]
}

/// What has been made of glass since `from` is clean: of the picture there is only what is inside the frame of the pane, and on one side of it a light that falls in from somewhere.
fn polished(m: &mut M, from: usize) {
    for q in &mut m.q[from..] {
        let lit = q.n.x < -0.25 && q.n.x > -0.8 && q.n.z < -0.2 && q.n.y < 0.6;
        let (a, b) = if lit { (4.0, 27.0) } else { (16.0, 29.0) };
        q.uv = [[a, a], [a, b], [b, b], [b, a]].map(|v| glam::Vec2::from(v) / 32.0);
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

// ---------------------------------------------------------------------------------------- the glass bell

mod bell {
    use super::*;

    // ---- the beats: one looks closely
    const RAISE: u8 = 1;
    const ROUND: u8 = 2;
    const GAZE: u8 = 3;
    const WIPE: u8 = 4;
    const LOWER: u8 = 5;
    const TAP: u8 = 17;
    // ---- the glass is lifted
    const GRIP: u8 = 6;
    const LIFT: u8 = 7;
    const AIR: u8 = 8;
    const TOUCH: u8 = 9;
    const DROP: u8 = 10;
    const SEAL: u8 = 11;
    // ---- it is wound up
    const LEAVE: u8 = 12;
    const WIND: u8 = 13;
    const OVER: u8 = 14;
    const RUNS: u8 = 15;
    const BACK: u8 = 16;

    // ---- the joints
    const COLLAR: u8 = 1;
    const GLASS: u8 = 2;
    const FOG: u8 = 3;
    const KEY: u8 = 4;
    const WHEEL: [u8; 3] = [5, 6, 7];
    const BALANCE: u8 = 8;
    const LUNG: u8 = 9;
    /// The rod that each of them stands on, two lengths, and the tip.
    const FINGER: [[u8; 4]; 3] = [[10, 11, 12, 13], [14, 15, 16, 17], [18, 19, 20, 21]];
    const LENS: [u8; 3] = [22, 23, 24];

    const SEAT: Vec3 = Vec3::new(0.0, 33.4, 0.0);
    /// Two of them in front, one to each side, and the thumb behind: degrees from the front.
    const ROOT: [f32; 3] = [-50.0, 50.0, 180.0];
    /// How high the glass goes, that whoever is under it has their face free.
    const HIGH: f32 = 25.0;
    /// Where their mouth is.
    const BREATH: f32 = 36.4;
    const LONG: f32 = 7.6;
    const KEY_AT: Vec3 = Vec3::new(10.9, 22.4, 0.6);
    const STALK: Vec3 = Vec3::new(0.0, 26.6, -10.9);
    const REST: Vec3 = Vec3::new(0.4, 14.2, -11.2);
    const ARM: f32 = 8.4;

    /// So many degrees from the front, so far out, so high.
    fn spot(a: f32, r: f32, y: f32) -> Vec3 {
        let (s, c) = a.to_radians().sin_cos();
        Vec3::new(s * r, y, -c * r)
    }
    fn root(i: usize) -> Vec3 {
        spot(ROOT[i], 10.7, 28.4)
    }
    /// Where a finger lies against the glass.
    fn tip(i: usize) -> Vec3 {
        spot(ROOT[i], 11.0, 42.0)
    }
    /// Which way its knuckle goes: out, and the one of the thumb to one side.
    fn bent(i: usize) -> Vec3 {
        if i == 2 { Vec3::NEG_X } else { spot(ROOT[i], 1.0, 0.0) }
    }

    pub fn head_bell(m: &mut M, s: &Look, _: f32) {
        // (every people has it in its own wood, and in its own metal)
        let (wood, metal) = ((s.wood, W), (s.metal, W));
        // (and the works in another, so that one can see them)
        let works = if matches!(s.metal, "brass" | "gold") { ("copper", W) } else { ("brass", W) };
        let bone = ("bio_bone", IVORY.scale(if s.tier >= 4 { 1.05 } else { 0.92 }));
        // ---- it stands on three knuckles. Then the foot, and three pillars; they are hollow
        for a in [0.0, 125.0, -125.0] {
            thorn(m, spot(a, 6.4, 2.2), spot(a, 11.0, 0.7), [3.6, 2.2], [2.2, 1.3], spot(a + 90.0, 1.0, 0.0), bone);
        }
        m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[9.0, 0.8], [10.8, 1.6], [10.6, 2.8], [9.4, 3.4], [9.2, 4.4], [0.0, 4.4]], 10, wood.0, wood.1);
        for a in ROOT {
            pipe(m, &[(4.0f32, 8.6f32), (6.6, 8.2), (15.0, 8.4), (23.4, 8.2), (26.0, 8.6)].map(|(y, r)| spot(a, r, y)), &[1.9, 1.1, 0.9, 1.1, 1.9], 5, bone);
        }
        m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[8.8, 25.4], [11.3, 26.3], [11.3, 27.6], [10.9, 28.3], [0.0, 28.3]], 10, wood.0, wood.1);
        m.mat(0.0, 28.4, 0.0, 13.6, 13.6, 0.0, "velvet", s.cloth);
        // (somebody has put it in with them. It has never been on a hand of theirs that anybody still has)
        let o = spot(12.0, 8.5, 28.8);
        pipe(m, &(0..=6).map(|k| { let (s, c) = (k as f32 * TAU / 6.0).sin_cos(); o + Vec3::new(s, 0.0, c) * 1.1 }).collect::<Vec<_>>(), &[0.34], 3, ("gold", W));
        // ---- the works: a spring in a drum, three wheels and a balance. It does not tell the time
        let shaft = |m: &mut M, o: Vec3, a: f32, b: f32| pipe(m, &[o + Vec3::Z * a, o + Vec3::Z * b], &[0.5], 4, ("steel_dark", W));
        let at = [Vec3::new(-2.7, 11.2, -3.6), Vec3::new(4.4, 14.4, -3.6), Vec3::new(1.4, 19.8, -3.6)];
        m.horn(&[[-2.7, 11.2, -2.6], [-2.7, 11.2, 3.4]], &[4.2], 8, "steel_dark", W);
        for (i, (r, n)) in [(5.3f32, 13usize), (3.6, 9), (3.2, 7)].into_iter().enumerate() {
            m.joint(WHEEL[i], at[i].into(), |m| wheel(m, at[i], Vec3::Z, r, 0.8, n, if i == 1 { ("steel_dark", hx(0xF0E8DC)) } else { works }));
            shaft(m, at[i], -1.4, 6.0);
        }
        thorn(m, Vec3::new(0.0, 4.4, 3.6), Vec3::new(0.0, 25.6, 3.6), [13.0, 1.0], [13.0, 1.0], Vec3::X, (works.0, works.1.scale(0.55)));
        let o = Vec3::new(1.4, 21.0, -6.6);
        m.joint(BALANCE, o.into(), |m| {
            let ring: Vec<Vec3> = (0..=8).map(|k| { let (s, c) = (k as f32 * TAU / 8.0).sin_cos(); o + Vec3::new(s, c, 0.0) * 3.4 }).collect();
            pipe(m, &ring, &[0.5], 3, works);
            thorn(m, o - Vec3::Y * 3.4, o + Vec3::Y * 3.4, [0.7, 0.5], [0.7, 0.5], Vec3::X, works);
        });
        shaft(m, o, -0.6, 9.0);
        // ---- and what gives them the air to speak with
        m.joint(LUNG, [-5.0, 25.6, -1.0], |m| {
            let fold = |i: usize| [if i % 2 == 0 { 2.0 } else { 3.3 }, 25.6 - i as f32 * 1.35];
            m.lathe([-5.0, 0.0, -1.0], [0.0, 1.0, 0.0], &(0..7).rev().map(fold).collect::<Vec<_>>(), 4, "leather", hx(0xB89080));
            m.t(-5.0, 16.6, -1.0, 4.0, 1.0, 4.0, wood.0, wood.1);
        });
        m.joint(KEY, KEY_AT.into(), |m| {
            pipe(m, &[KEY_AT - Vec3::X * 10.6, KEY_AT + Vec3::X * 0.4], &[0.6], 5, ("steel_dark", W));
            for q in LR {
                thorn(m, KEY_AT + Vec3::Z * q * 0.2, KEY_AT + Vec3::new(0.2, 0.0, q * 3.2), [1.4, 0.7], [2.8, 0.5], Vec3::Y, metal);
            }
        });
        // ---- a table that turns, and the collar on it
        m.joint(COLLAR, [0.0, 28.4, 0.0], |m| {
            m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[6.6, 28.4], [6.4, 29.4], [4.0, 30.4], [3.7, 32.2], [3.3, 33.1], [0.0, 33.1]], 9, metal.0, metal.1);
            pipe(m, &[Vec3::new(0.0, 28.4, 0.0), Vec3::new(0.0, 4.4, 0.0)], &[0.9], 4, ("steel_dark", W));
        });
        // ---- the glass, with a knob on it that nobody uses, and what is on the inside of it when they have been speaking
        m.joint(GLASS, [0.0, 28.4, 0.0], |m| {
            let from = m.q.len();
            m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[10.3, 28.4], [10.8, 36.0], [10.5, 43.0], [8.4, 49.0], [4.4, 52.8], [0.6, 54.4]], 10, "glass", W);
            polished(m, from);
            m.horn(&[[0.0, 54.0, 0.0], [0.0, 55.8, 0.0], [0.0, 57.4, 0.0]], &[0.8, 1.6, 0.6], 6, metal.0, metal.1);
            m.joint(FOG, [0.0, BREATH, -10.0], |m| {
                let at = |i: f32, y: f32| spot(i * 16.0, 9.7, BREATH + y);
                let v: Vec<_> = (0..4).map(|i| { let a = i as f32 - 2.0; let h = |a: f32| 3.4 - 0.75 * a * a; out([at(a, h(a)), at(a, -h(a)), at(a + 1.0, -h(a + 1.0)), at(a + 1.0, h(a + 1.0))], Vec3::Y * BREATH) }).collect();
                m.faces(Vec3::new(0.0, BREATH, -9.6), Vec3::new(5.0, 3.0, 1.0), Quat::IDENTITY, "steam", W, v);
            });
        });
        // ---- the three that hold it
        for (i, [rod, a, b, c]) in FINGER.into_iter().enumerate() {
            let (o, e) = (root(i), tip(i));
            let k = elbow(o, e, bent(i), LONG);
            let big = if i == 2 { 1.08 } else { 1.0 };
            let on = (e - k).normalize();
            m.joint(rod, o.into(), |m| {
                let r = spot(ROOT[i], 8.6, 0.0);
                pipe(m, &[r + Vec3::Y * 2.6, r + Vec3::Y * 28.0], &[0.7], 4, metal);
                thorn(m, r + Vec3::Y * 28.2, o, [2.2, 1.8], [1.7, 1.7], spot(ROOT[i] + 90.0, 1.0, 0.0), metal);
                m.joint(a, o.into(), |m| {
                    pipe(m, &[o - (k - o) * 0.10, o + (k - o) * 0.10, o + (k - o) * 0.5, k], &[0.6, 1.2, 0.7, 1.0].map(|r| r * big), 5, metal);
                    m.joint(b, k.into(), |m| {
                        pipe(m, &[k - (e - k) * 0.10, k + (e - k) * 0.08, k + (e - k) * 0.5, e], &[0.5, 1.1, 0.6, 0.8].map(|r| r * big), 5, metal);
                        // (a pad of leather on the end of it, so that it does not scratch anybody)
                        m.joint(c, e.into(), |m| thorn(m, e - on * 0.4, e + on * 1.9 - spot(ROOT[i], 0.5, 0.0), [1.7, 1.4], [1.0, 0.7], spot(ROOT[i] + 90.0, 1.0, 0.0), ("leather", hx(0xA08070))));
                    });
                });
            });
        }
        // ---- and what one looks closely with
        let k = elbow(STALK, REST, Vec3::NEG_X, ARM);
        thorn(m, STALK + Vec3::Z * 2.0, STALK - Vec3::Z * 0.7, [2.2, 1.7], [1.8, 1.4], Vec3::X, metal);
        m.joint(LENS[0], STALK.into(), |m| {
            pipe(m, &[STALK, k], &[0.6, 0.5], 4, metal);
            m.joint(LENS[1], k.into(), |m| {
                m.horn(&[(k - Vec3::Z * 0.8).into(), (k + Vec3::Z * 0.8).into()], &[0.9], 6, metal.0, metal.1);
                pipe(m, &[k, REST.lerp(k, 0.36)], &[0.5, 0.45], 4, metal);
                m.joint(LENS[2], REST.into(), |m| {
                    let ring = |r: f32, z: f32, k: usize| { let (s, c) = (k as f32 * TAU / 8.0).sin_cos(); REST + Vec3::new(s * r, c * r, z) };
                    pipe(m, &(0..=8).map(|k| ring(3.1, 0.0, k)).collect::<Vec<_>>(), &[0.55], 4, metal);
                    let from = m.q.len();
                    m.faces(REST, Vec3::new(2.8, 2.8, 0.2), Quat::IDENTITY, "glass", W, (0..8).step_by(2).map(|k| out([REST, ring(2.9, 0.0, k), ring(2.9, 0.0, k + 1), ring(2.9, 0.0, k + 2)], REST + Vec3::Z)));
                    polished(m, from);
                });
            });
        });
    }

    // ------------------------------------------------------------- what it does

    fn closely(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = vec![];
        if load.soul && !load.awake {
            // (as one does to see whether there is still something in there that moves)
            v.push(Beat::of(TAP, r.below(2) as u8 | (2 + r.below(2) as u8) << 1, r.range(1.3, 1.9)));
        }
        v.push(Beat::of(RAISE, r.below(3) as u8, r.range(1.3, 1.8)));
        v.push(Beat::of(ROUND, (3 + r.below(3) as u8) | (r.below(2) as u8) << 3, r.range(5.0, 7.5)));
        if load.fear > 0.5 || r.chance(0.45) {
            v.push(Beat::of(WIPE, r.below(2) as u8, r.range(1.7, 2.4)));
        }
        if load.soul {
            v.push(Beat::of(GAZE, r.below(3) as u8, r.range(1.6, 2.8)));
        }
        v.push(Beat::new(LOWER, r.range(1.4, 1.9)));
        v
    }
    fn lifted(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let hand = r.below(2) as u8;
        let mut v = vec![Beat::of(GRIP, r.below(3) as u8, r.range(0.8, 1.2)), Beat::new(LIFT, r.range(2.0, 2.8)), Beat::of(AIR, r.below(3) as u8, r.range(1.4, 2.8))];
        if load.soul {
            // (which of the things that one does to somebody one is fond of: their eyes, their cheek, a hair out of their face)
            v.push(Beat::of(TOUCH, hand | (if load.awake { 1 + r.below(2) as u8 } else { 0 }) << 1, r.range(2.2, 3.4)));
            if load.awake && r.chance(0.35) {
                v.push(Beat::of(TOUCH, hand | (1 + r.below(2) as u8) << 1, r.range(1.8, 2.6)));
            }
        }
        v.push(Beat::new(DROP, r.range(1.9, 2.6)));
        v.push(Beat::of(SEAL, r.below(2) as u8, r.range(0.8, 1.1)));
        v
    }
    fn wound(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = vec![Beat::new(LEAVE, r.range(0.9, 1.2))];
        let n = 3 + r.below(4) as u8;
        for i in 0..n {
            v.push(Beat::of(WIND, i, r.range(0.75, 1.0) + 0.06 * i as f32));
        }
        if r.chance(0.5) {
            // one more than there ought to be
            v.push(Beat::of(OVER, n, r.range(1.3, 2.0)));
        }
        v.push(Beat::of(RUNS, n << 1 | r.below(2) as u8, r.range(2.4, 3.4)));
        v.push(Beat::new(BACK, r.range(1.1, 1.5)));
        if load.fear > 0.5 {
            // there. It is only a spring
            v.push(Beat::of(WIPE, 2 | r.below(2) as u8, r.range(1.8, 2.4)));
        }
        v
    }
    fn feels(b: &Beat) -> Touch {
        match b.what {
            ROUND | GAZE => Touch::Looked,
            LIFT => Touch::Waits,
            TOUCH => Touch::Held,
            DROP => Touch::LetGo,
            WIND | OVER | RUNS => Touch::Charged,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------- how it stands

    /// How far up the glass is, 0..1.
    fn up(c: &Cue) -> f32 {
        match c.beat.what {
            LIFT => c.from(0.05, 1.0),
            AIR | TOUCH => 1.0,
            DROP => 1.0 - c.from(0.0, 0.96),
            IDLE if !c.seats[0].here => 0.86 + 0.01 * c.sway(0.3, 0.0),
            _ => 0.0,
        }
    }
    /// How far it has turned to show them from all sides, degrees; and how far on the way from one side to the next that is, 0..1.
    fn shown(c: &Cue) -> (f32, f32) {
        if !c.is(ROUND) {
            return (0.0, 0.0);
        }
        let n = (c.beat.arg & 7).max(1) as f32;
        let k = c.k * n;
        let go = ease(((k.fract() - 0.42) / 0.58).clamp(0.0, 1.0));
        ((if c.beat.arg & 8 == 0 { 360.0 } else { -360.0 }) * (k.floor() + go) / n, hump(go))
    }

    fn pose(c: &Cue, j: &mut Joints) {
        let (b, s) = (c.beat, c.seats[0]);
        let busy = !c.is(IDLE);
        let awake = if s.here { s.awake } else { 0.0 };
        let breath = c.sway(0.5, 0.0);
        let [yaw, pitch] = heeds(c, SEAT + Vec3::Y * 6.0);
        // ---- how tightly the spring is wound, and what it does with that
        let turns = if c.is(WIND) { b.arg as f32 + c.from(0.08, 0.72) } else { 0.0 };
        let taut = match b.what { WIND => (turns * 0.16).min(1.0), OVER => 1.0 + 0.4 * c.over(0.1, 0.4, 0.8, 1.0), RUNS => 1.0 - c.from(0.2, 1.0), _ => 0.0 };
        let shiver = match b.what { OVER => c.over(0.2, 0.5, 0.9, 1.0), RUNS => 0.7 * (1.0 - c.k), _ => 0.0 } * (c.now * 47.0).sin();
        // (whole turns, so that they end as they began)
        let loose = if c.is(RUNS) { c.from(0.0, 0.94) } else { 0.0 };
        let fast = 360.0 * loose;
        let beat = c.t * 3.0;
        j.turn(WHEEL[0], Vec3::Z, c.t * 3.0 + fast).turn(WHEEL[1], Vec3::Z, -c.t * 5.0 - fast * 2.0);
        j.turn(WHEEL[2], Vec3::Z, (beat.floor() + ease((beat.fract() * 5.0).min(1.0))) * TAU.to_degrees() / 14.0 + fast * 3.0);
        j.turn(BALANCE, Vec3::Z, (110.0 - 60.0 * taut.min(1.0)) * (beat * TAU * 0.5).sin() * if s.here { 0.4 + 0.6 * awake } else { 0.25 });

        let pump = if s.here { awake * (0.13 * breath + 0.12 * s.voice.min(1.0) * (c.now * 10.0).sin() + 0.05 * s.fear * (c.now * 17.0).sin()) + 0.86 - 0.26 * (1.0 - awake) * (1.0 - 0.3 * breath) } else { 0.42 };
        j.size(LUNG, Vec3::new(1.0 + 0.12 * (0.9 - pump), pump, 1.0 + 0.12 * (0.9 - pump)));

        // ---- the table. It turns them to whoever is there, all the way if it has to
        let (round, _) = shown(c);
        let own = (yaw * 0.7).clamp(-58.0, 58.0) * awake * match b.what { ROUND | WIPE | GAZE => 0.0, RAISE => 1.0 - c.from(0.2, 1.0), LOWER => c.from(0.3, 1.0), LIFT | GRIP => 1.0 - 0.8 * c.from(0.0, 0.6) * if c.is(LIFT) { 1.0 } else { 0.0 }, AIR | TOUCH => 0.2, DROP => 0.2 + 0.8 * c.from(0.5, 1.0), _ => 1.0 };
        let spun = if c.is(RUNS) { (if b.arg & 1 == 0 { 360.0 } else { -360.0 }) * ease(c.from(0.12, 0.9)) } else { 0.0 };
        let nod = if s.here { (pitch * 0.35).clamp(-9.0, 5.0) * awake - 6.0 * (1.0 - awake) } else { 0.0 } * if busy { 0.4 } else { 1.0 };
        let nod = nod + if c.is(TAP) { 5.0 * c.over(0.32, 0.6, 0.9, 1.0) } else { 0.0 };
        // (wound up, they stand higher, and look higher)
        let nod = nod + 4.0 * taut + if c.is(TOUCH) && b.arg >> 1 == 1 { 11.0 * c.from(0.40, 0.66) * (1.0 - c.from(0.80, 1.0)) } else { 0.0 } + if c.is(WIND) { 2.4 * c.over(0.10, 0.62, 0.66, 0.8) } else { 0.0 };
        let rise = 1.9 * taut + if s.here { 0.12 * breath } else { 1.4 };
        j.slide(COLLAR, Vec3::Y * rise + Vec3::X * 0.12 * shiver).turn(COLLAR, Vec3::Y, own + round + spun + 1.4 * shiver).turn(COLLAR, Vec3::X, nod);
        // ---- the key: half a turn at a time, and a tooth back
        let wind = if c.is(WIND) { (b.arg as f32 + c.from(0.12, 0.66) - 0.035 * c.over(0.66, 0.74, 0.76, 0.9)) * 180.0 } else if c.is(OVER) { (b.arg as f32 + 0.35 * c.from(0.0, 0.4) - 0.35 * c.from(0.75, 0.9)) * 180.0 } else if c.is(RUNS) { (b.arg >> 1) as f32 * 180.0 * (1.0 - loose) } else { 0.0 };
        j.turn(KEY, Vec3::X, wind);

        // ---- the glass; and it is only breath
        let lift = up(c) * HIGH;
        let ring = if c.is(SEAL) { 0.35 * (c.since() * 38.0).sin() * (1.0 - c.k) } else { 0.10 * (c.now * 33.0).sin() * s.fear * awake } + 0.25 * shiver;
        j.slide(GLASS, Vec3::new(0.0, lift, 0.0)).turn(GLASS, Vec3::Z, ring);
        let fog = awake * (0.34 + 0.10 * breath + 0.45 * s.voice.min(1.0) + 0.2 * s.fear) * (1.0 - (up(c) * 4.0).min(1.0));
        let there = own + round + spun;
        j.slide(FOG, spot(-there, 10.0, 0.0) - spot(0.0, 10.0, 0.0)).turn(FOG, Vec3::Y, there).size(FOG, Vec3::new(fog.max(0.02), fog.max(0.02), 1.0));

        // ---- the fingers
        let head = j.at(COLLAR);
        for (i, [rod, a, k, e]) in FINGER.into_iter().enumerate() {
            let (away, along) = (spot(ROOT[i], 1.0, 0.0), spot(ROOT[i] + 90.0, 1.0, 0.0));
            let mine = i as u8 == b.arg & 1;
            // (whichever is wanted down there lets go of the glass, and its rod goes down again with it)
            let gone = if c.is(TOUCH) && mine { c.over(0.0, 0.36, 0.78, 1.0) } else { 0.0 };
            let low = lift - if b.arg >> 1 == 1 { 11.0 } else { 9.0 } * gone;
            j.slide(rod, Vec3::Y * low);
            // they press a little harder, one after another, if somebody is afraid in there; and now and then, for no reason, they drum
            let press = 0.5 * (c.sway(0.7, 0.33 * i as f32)).max(0.0) * s.fear * awake;
            let drum = if busy { 0.0 } else { let k = (c.t * 0.11).fract() * 16.0 - i as f32 * 0.55; 1.5 * hump(k.clamp(0.0, 1.0)) + 1.1 * hump((k - 1.7).clamp(0.0, 1.0)) };
            let on = tip(i) + Vec3::Y * lift + away * (drum - press);
            // from the glass to something else it goes round itself, and never through
            let past = |a: Vec3, b: Vec3, side: f32, k: f32| {
                let mid = root(i) + Vec3::Y * low + along * side + away * 0.6;
                a * (1.0 - k) * (1.0 - k) + (mid * 2.0 - (a + b) * 0.5) * 2.0 * k * (1.0 - k) + b * k * k
            };
            let mut knuckle = bent(i) + Vec3::Y * 0.2;
            let to = match b.what {
                GRIP => { let n = 0.12 * ((i as u8 + b.arg) % 3) as f32; on + away * 1.8 * hump(c.from(0.05 + n, 0.5 + n)) }
                // on the glass, where a hand has been
                WIPE if mine => {
                    let (x, y, n) = (9.0 * (c.since() * 8.0).sin(), 1.5 * (c.since() * 5.3).cos(), c.over(0.0, 0.24, 0.8, 1.0));
                    on.lerp(spot(ROOT[i] * 0.60 + x, 11.4, 41.0 + y), n) + away * 2.2 * hump(n)
                }
                TAP if mine => {
                    let (n, by) = (c.over(0.0, 0.26, 0.82, 1.0), hump((((c.k - 0.28) / 0.52).clamp(0.0, 0.999) * (b.arg >> 1) as f32).fract()));
                    on.lerp(spot(ROOT[i] * 0.56, 11.0 + 1.7 * by, 41.4), n) + away * 2.6 * hump(n)
                }
                TOUCH if mine => {
                    let q = LR[i];
                    // over both lids, as one shuts them; under the chin, and up; or a hair out of their face
                    let k = c.from(0.38, 0.76);
                    let at = match b.arg >> 1 { 0 => Vec3::new(q * (3.6 - 6.2 * k), 6.9 - 0.8 * hump(k), -8.4), 1 => Vec3::new(q * 0.9, 0.9 + 0.5 * k, -7.9), _ => Vec3::new(q * (0.4 + 6.4 * k), 10.8 - 0.8 * k, -8.2 + 2.2 * k) };
                    knuckle = if b.arg >> 1 == 1 { away + Vec3::Y * 0.4 } else { knuckle.lerp(Vec3::Y, gone) };
                    past(on, head.transform_point3(SEAT + at), -LR[i] * 5.0, gone)
                }
                LEAVE | WIND | OVER | RUNS | BACK if i == 1 => {
                    // round with the wing of the key, and back for the next one
                    let turn = |deg: f32| { let (s, c) = deg.to_radians().sin_cos(); KEY_AT + Vec3::new(1.4, c * 2.7, s * 2.7) };
                    let first = turn(-60.0);
                    match b.what {
                        LEAVE => past(on, first, 5.0, c.from(0.0, 0.9)),
                        WIND => if c.k < 0.68 { turn(-60.0 + 180.0 * c.from(0.12, 0.66)) } else { let k = c.from(0.68, 1.0); turn(120.0).lerp(first, k) + Vec3::X * 2.4 * hump(k) },
                        OVER => turn(-60.0 + 63.0 * (c.from(0.0, 0.4) - c.from(0.75, 0.9))),
                        // (and out of the way of it, when it goes back)
                        RUNS => first + Vec3::new(3.0, 3.4, -3.0) * c.from(0.0, 0.12),
                        _ => past(first + Vec3::new(3.0, 3.4, -3.0), on, 5.0, c.from(0.1, 1.0)),
                    }
                }
                _ => on,
            };
            let stir = away * if busy { 0.0 } else { 0.25 * c.sway(0.23, 0.31 * i as f32) };
            j.reach([a, k, e], to + stir, knuckle);
            if gone > 0.0 {
                // (its cushion goes against them, and not its end)
                let drawn = (tip(i) - elbow(root(i), tip(i), bent(i), LONG)).normalize_or(Vec3::Y);
                j.face(e, Quat::from_rotation_arc(drawn, head.transform_vector3(Vec3::new(-LR[i] * 0.6, -0.3, 0.7)).normalize_or(Vec3::Z)), gone);
            }
        }

        // ---- and the lens. As long as nobody looks at anybody it looks at the wheels
        let eyes = Vec3::new(0.0, 40.4, -14.6);
        let (_, go) = shown(c);
        let rest = REST + Vec3::new(1.6 * c.sway(0.05, 0.0), 1.2 * c.sway(0.037, 0.3), 0.0);
        // (it goes from one thing to another on whatever side of them it is shown)
        let n = if c.is(ROUND) { (c.k * (b.arg & 7).max(1) as f32).floor() } else { 0.0 };
        let look = |n: f32| Vec3::new(3.6 * (n * 2.3 + c.die(5) * 6.0).sin(), 2.6 * (n * 1.7 + c.die(6) * 6.0).cos(), 0.0);
        let at = match b.what {
            RAISE => rest.lerp(eyes, c.from(0.0, 0.95)) - Vec3::Z * 5.0 * hump(c.from(0.0, 0.95)),
            ROUND => eyes + look(n).lerp(look(n + 1.0), if go > 0.0 { ease(((c.k * (b.arg & 7).max(1) as f32).fract() - 0.42) / 0.58) } else { 0.0 }) * (hump(c.k) * 4.0).min(1.0) - Vec3::Z * 1.2 * go,
            WIPE if b.arg & 2 == 0 => eyes + Vec3::new(-LR[(b.arg & 1) as usize] * 3.0, -4.4, -0.6) * c.over(0.0, 0.2, 0.8, 1.0),
            // right up to it: to one of the eyes, to the other
            GAZE => eyes + Vec3::new(2.4 * (if b.arg & 1 == 0 { 1.0 } else { -1.0 }) * (1.0 - 2.0 * c.from(0.45, 0.62)) * c.over(0.0, 0.2, 0.85, 1.0), -0.2, 1.6 * c.over(0.0, 0.3, 0.8, 1.0)),
            LOWER => eyes.lerp(rest, c.from(0.0, 0.95)) - Vec3::Z * 5.0 * hump(c.from(0.0, 0.95)),
            _ => rest,
        };
        j.reach(LENS, at, Vec3::new(-1.0, 0.0, -0.1));
        j.face(LENS[2], Quat::from_rotation_z(0.05 * c.sway(0.2, 0.0)), 1.0);
    }

    fn hold(_: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
        (hand == 0).then(|| { let m = j.at(COLLAR); Grip::new(place(m.transform_point3(SEAT), Quat::from_mat3a(&m.matrix3).normalize())) })
    }

    fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            RAISE | LOWER => &[Heard(0.05, "creak_brass", 0.2)],
            ROUND => &[Heard(0.10, "clink", 0.12), Heard(0.40, "clink", 0.12), Heard(0.70, "clink", 0.12)],
            WIPE => &[Heard(0.26, "wipe", 0.2), Heard(0.50, "wipe", 0.2)],
            TAP => &[Heard(0.30, "clink", 0.25), Heard(0.52, "clink", 0.25)],
            GRIP => &[Heard(0.50, "clink", 0.2)],
            LIFT => &[Heard(0.05, "glass_flip", 0.2), Heard(0.10, "creak_brass", 0.15)],
            AIR => &[Heard(0.05, "breath", 0.15)],
            TOUCH => &[Heard(0.36, "silk", 0.2)],
            DROP => &[Heard(0.94, "clink", 0.3)],
            SEAL => &[Heard(0.05, "glass_flip", 0.25), Heard(0.30, "tick", 0.2)],
            WIND => &[Heard(0.12, "ratchet", 0.3), Heard(0.70, "click", 0.25)],
            OVER => &[Heard(0.10, "wire_taut", 0.25), Heard(0.78, "click", 0.3)],
            RUNS => &[Heard(0.05, "ratchet", 0.25), Heard(0.90, "ding", 0.2)],
            _ => &[],
        }
    }

    pub const RIG: Rig = Rig {
        kind: p::HEAD_BELL,
        draw: head_bell,
        calls: "the bell",
        says: "Under the glass there is no dust, and hardly any sound. It has to be wound.",
        ways: &[
            Way { calls: "look closely", says: "It turns, so that one sees them from all sides, and holds a lens up.", plan: closely },
            Way { calls: "lift the glass", says: "Then one can hear them.", plan: lifted },
            Way { calls: "wind it up", says: "A few turns. Not one more.", plan: wound },
        ],
        pose,
        hold,
        fx: no_fx,
        feels,
        heard,
        hum: Some(("clockwork", 0.05)),
        places: 1,
        ports: &[],
        solid: &[],
    };
}

// ---------------------------------------------------------------------------------------- the till

mod till {
    use super::*;

    // ---- the beats: it is rung up
    const HALT: u8 = 1;
    const PLAY: u8 = 2;
    const SUM: u8 = 3;
    const GAPE: u8 = 4;
    const CHANGE: u8 = 5;
    const KEEP: u8 = 6;
    const CLAP: u8 = 7;
    // ---- something is weighed
    const HOLD: u8 = 8;
    const SINK: u8 = 9;
    const FEEL: u8 = 10;
    const THUMB: u8 = 11;
    const SAY: u8 = 12;
    const GIVE: u8 = 13;
    // ---- it is counted
    const SPILL: u8 = 14;
    const COUNT: u8 = 15;
    const BITE: u8 = 16;
    const SHORT: u8 = 17;
    const SWEEP: u8 = 18;
    const HOME: u8 = 19;
    // ---- and whoever is in it is woken for that, or told that it is nothing
    const RAP: u8 = 20;
    const SOOTHE: u8 = 21;

    // ---- the joints
    const COLLAR: u8 = 1;
    const DRAWER: u8 = 2;
    const BAG: u8 = 3;
    const BELL: u8 = 4;
    const NEEDLE: u8 = 5;
    const CRANK: u8 = 6;
    const FLAG: u8 = 7;
    const KEY: u8 = 11;
    const ARM: [u8; 3] = [19, 20, 21];
    const FINGERS: u8 = 22;
    const COIN: u8 = 32;
    const HEAP: u8 = 33;
    const STACK: u8 = 34;

    const SEAT: Vec3 = Vec3::new(-5.4, 32.6, 2.6);
    /// How many times it goes to and fro for one stack.
    const EACH: f32 = 4.0;
    /// How far the drawer comes out.
    const FAR: f32 = 10.5;
    const SHOULDER: Vec3 = Vec3::new(15.3, 38.4, 1.6);
    const LONG: f32 = 11.8;
    /// What is on the counter: where the change is laid down, the heap, and the first of the stacks.
    const DOWN: Vec3 = Vec3::new(-1.6, 29.9, -11.0);
    const PILE: Vec3 = Vec3::new(-8.8, 29.6, -10.2);
    const BAG_X: f32 = -5.2;
    const CRANK_AT: Vec3 = Vec3::new(14.4, 35.6, 7.0);
    const BELL_AT: Vec3 = Vec3::new(4.4, 49.6, 6.0);

    /// How far in front the lips of it are, there.
    fn lip(x: f32) -> f32 {
        -13.7 + 1.8 * (x / 13.0) * (x / 13.0)
    }
    fn stack(i: usize) -> Vec3 {
        Vec3::new(-3.2 + 3.4 * i as f32, 29.6, -11.4)
    }
    /// The middle of a key, on the slope that they are on, and which way that looks.
    fn key(i: usize) -> Vec3 {
        let k = [0.27, 0.72][i / 4];
        Vec3::new(6.3 + 2.2 * (i % 4) as f32, 31.0 + 5.2 * k, -6.4 + 6.8 * k)
    }
    const UP: Vec3 = Vec3::new(0.0, 0.794, -0.607);
    /// Its hand, as it lies there: across the counter, before whoever is in it.
    fn palm() -> Palm {
        Palm::new(FINGERS, Vec3::new(4.6, 31.5, -10.3), Vec3::new(-0.975, 0.0, -0.22), Vec3::NEG_Y, true, 0.74)
    }

    pub fn head_till(m: &mut M, s: &Look, f: f32) {
        let h = House::of(s);
        let ivory = ("bio_bone", IVORY.scale(if s.tier == 0 { 0.8 } else { 1.05 }));
        let gum = ("leather", hx(if h.kuro { 0x5A3A48 } else { 0xA0584A }));
        // ---- the counter. It is open in front, as far as the ribs let one see
        m.t(0.0, 0.0, 0.8, 28.6, 2.2, 23.4, h.foot.0, h.foot.1);
        for q in LR {
            m.t(q * 14.6, 2.2, 1.7, 1.6, 26.0, 21.8, h.wood.0, h.wood.1);
            pipe(m, &[(14.3f32, 1.4f32, -10.4f32), (13.5, 6.6, -11.4), (13.4, 15.0, -11.5), (14.5, 28.6, -11.0)].map(|(x, y, z)| Vec3::new(x * q, y, z)), &[2.3, 1.3, 1.3, 2.2], 5, h.bone);
            for i in 0..4 {
                let y = 17.6 - 4.1 * i as f32;
                pipe(m, &[(13.4f32, 0.4f32, -11.0f32), (9.4, 0.5, -13.3), (4.4, -0.6, -13.5), (1.0, -1.8, -12.5)].map(|(x, d, z)| Vec3::new(x * q, y + d, z)), &[0.8, 1.05, 0.8, 0.6], 4, h.bone);
            }
        }
        thorn(m, Vec3::new(0.0, 18.4, -12.6), Vec3::new(0.0, 2.0, -12.0), [2.4, 1.3], [1.7, 1.0], Vec3::X, h.bone);
        m.t(0.0, 2.2, 12.9, 27.6, 26.0, 1.0, h.wood.0, h.wood.1);
        m.t(0.0, 2.2, -1.8, 27.6, 17.4, 0.8, "cast_black", hx(0x908888));
        m.t(0.0, 19.4, -1.0, 27.6, 0.9, 20.0, h.foot.0, h.foot.1);
        // (what goes in there goes into this)
        m.joint(BAG, [BAG_X, 19.4, -7.0], |m| {
            m.lathe([BAG_X, 0.0, -7.0], [0.0, 1.0, 0.0], &[[0.0, 5.4], [3.8, 6.8], [4.4, 11.0], [1.1, 16.8], [1.5, 19.4]], 6, "leather", hx(0xB89A80));
        });
        // ---- the drawer. When it is shut they meet
        let lips = |y: f32, d: f32| [-13.0f32, -7.2, 0.0, 7.2, 13.0].map(|x| Vec3::new(x, y, lip(x) + d));
        band(m, &lips(27.2, 0.4), 1.2, 1.4, gum);
        for i in 0..9 {
            let x = -12.8 + 3.2 * i as f32;
            thorn(m, Vec3::new(x, 27.8, lip(x) + 1.3), Vec3::new(x, 24.6, lip(x) + 1.6), [2.3, 1.5], [0.9, 0.6], Vec3::X, (ivory.0, ivory.1.scale(0.82)));
        }
        m.joint(DRAWER, [0.0, 24.0, -2.0], |m| {
            band(m, &lips(20.7, 0.0), 2.5, 1.8, h.metal);
            band(m, &lips(23.1, 0.3), 0.9, 1.2, gum);
            for i in 0..8 {
                let x = -11.2 + 3.2 * i as f32;
                thorn(m, Vec3::new(x, 23.4, lip(x) + 1.1), Vec3::new(x, 26.7, lip(x) + 0.5), [2.3, 1.6], [0.9, 0.7], Vec3::X, ivory);
            }
            m.t(0.0, 20.8, -2.4, 24.4, 0.7, 19.8, h.foot.0, h.foot.1);
            for (x, w) in [(-12.2f32, 4.6f32), (-0.1, 3.0), (12.2, 4.6)] {
                m.t(x, 21.4, -2.4, 0.6, w, 19.4, h.wood.0, h.wood.1);
            }
            for (x, d, t) in [(-9.1f32, 1.5f32, "coin"), (-3.0, 2.4, "coin"), (3.0, 1.0, "coin"), (9.1, 1.6, "bill_text")] {
                m.t(x, 21.4, -7.4, 5.0, d, 8.6, t, W);
            }
        });
        m.t(0.0, 28.2, -0.3, 31.4, 1.4, 27.4, h.wood.0, h.wood.1.scale(1.1));
        // ---- what it comes to: a case, with keys that nobody has to press
        let (a, b) = (4.8f32, 14.4f32);
        let line = [[29.6f32, -6.4f32], [31.0, -6.4], [36.2, 0.4], [42.2, 0.4], [42.2, 9.6], [29.6, 9.6]];
        let at = |x: f32, i: usize| Vec3::new(x, line[i][0], line[i][1]);
        let mid = Vec3::new(9.6, 35.0, 4.0);
        let mut v: Vec<_> = (0..5).map(|i| out([at(a, i), at(a, i + 1), at(b, i + 1), at(b, i)], mid)).collect();
        for x in [a, b] {
            let c = Vec3::new(x, 31.0, 0.4);
            v.extend([[at(x, 0), at(x, 1), c, Vec3::new(x, 29.6, 0.4)], [at(x, 1), at(x, 2), c, c], [Vec3::new(x, 29.6, 0.4), at(x, 3), at(x, 4), at(x, 5)]].map(|q| out(q, mid)));
        }
        m.faces(mid, Vec3::new(4.8, 6.3, 8.0), Quat::IDENTITY, h.metal.0, h.metal.1.scale(0.9), v);
        for x in [a + 0.1, b - 0.1] {
            thorn(m, at(x, 0) + Vec3::Y * 0.6, at(x, 2) + Vec3::new(0.0, 0.9, 0.2), [1.0, 2.2], [1.0, 1.6], Vec3::X, h.bone);
        }
        for i in 0..8 {
            let o = key(i);
            m.joint(KEY + i as u8, o.into(), |m| thorn(m, o - UP * 1.4, o + UP * 1.5, [1.5, 1.4], [1.9, 1.8], Vec3::X, ivory));
        }
        m.gauge([9.6, 39.3, 0.6], [0.0, 0.0, -1.0], 2.6, NEEDLE);
        let crown = |m: &mut M, x: f32, r: f32, y: [f32; 2], z: [f32; 2], big: f32, t: Paint| {
            let (a, b) = (arch(x, r, y, 0.0, z[0]), arch(x, r, y, 0.0, z[1]));
            vault(m, &a, &b, true, t);
            filled(m, &b, true, t);
            let (a, b) = (arch(x, r, y, 0.7, z[0]), arch(x, r, y, 0.7, z[1] + 0.6));
            vault(m, &a, &b, false, h.metal);
            filled(m, &b, false, h.wood);
            pipe(m, &arch(x, r, y, 0.35, z[0]), &[big], 3, h.bone);
        };
        crown(m, 9.6, 4.7, [42.2, 45.2], [4.8, 7.6], 0.8, ("cast_black", W));
        for i in 0..4 {
            // (a tooth, flat, with a figure cut into each side of it)
            let o = Vec3::new(6.3 + 2.2 * i as f32, 42.0, 2.8);
            m.joint(FLAG + i as u8, o.into(), |m| {
                let ring = |y: f32, w: f32, d: f32| [(-w, -d), (w, -d), (w, d), (-w, d)].map(|(x, z)| o + Vec3::new(x, y, z));
                let (lo, on, hi) = (ring(-5.6, 0.66, 0.6), ring(-1.7, 1.0, 0.5), ring(1.0, 1.04, 0.3));
                let half = Vec3::new(1.0, 3.3, 0.6);
                m.faces(o, half, Quat::IDENTITY, ivory.0, ivory.1, [[lo[1], lo[0], on[0], on[1]], [lo[3], lo[2], on[2], on[3]], [lo[0], lo[3], hi[3], hi[0]], [lo[2], lo[1], hi[1], hi[2]], hi].map(|q| out(q, o - Vec3::Y * 2.0)));
                for (k, [a, b]) in [[0usize, 1usize], [2, 3]].into_iter().enumerate() {
                    let from = m.q.len();
                    m.glow = h.kuro;
                    m.faces(o, half, Quat::IDENTITY, if h.kuro { ["glyph_cyan", "glyph_red"][k] } else { "sandstone_glyph" }, if h.kuro { W } else { ivory.1 }, [out([hi[a], on[a], on[b], hi[b]], o)]);
                    m.glow = false;
                    let (u, w) = if h.kuro { ([0.0, 0.0], 1.0) } else { ([[0.0, 0.25, 0.5, 0.75][(i * 3 + k) % 4], [0.0, 0.5, 0.25, 0.75][(i + k * 2) % 4]], 0.25) };
                    if let Some(q) = m.q.get_mut(from) {
                        for (uv, p) in q.uv.iter_mut().zip(q.p) {
                            let x = if (p - hi[a]).dot(hi[b] - hi[a]) > 2.0 { 0.96 } else { 0.04 };
                            *uv = glam::Vec2::new(u[0] + w * x, u[1] + w * if p.y > o.y { 0.04 } else { 0.96 });
                        }
                    }
                }
            });
        }
        m.joint(CRANK, CRANK_AT.into(), |m| {
            let o = CRANK_AT;
            thorn(m, o - Vec3::X * 0.4, o + Vec3::X * 1.2, [1.6, 1.6], [1.2, 1.2], Vec3::Y, h.metal);
            thorn(m, o + Vec3::new(1.0, 0.6, 0.0), o + Vec3::new(1.0, -3.8, 0.0), [1.3, 0.7], [1.0, 0.6], Vec3::Z, h.metal);
            thorn(m, o + Vec3::new(0.8, -3.4, 0.0), o + Vec3::new(3.2, -3.4, 0.0), [0.9, 0.9], [1.3, 1.3], Vec3::Y, ivory);
        });
        // ---- and where whoever knows it is
        crown(m, -6.0, 10.2, [29.6, 41.6], [5.0, 12.8], 0.95, h.lining);
        for a in [8.0f32, 49.0, 90.0, 131.0, 172.0] {
            let (sn, cs) = a.to_radians().sin_cos();
            let d = Vec3::new(-cs, sn, 0.0);
            thorn(m, Vec3::new(-6.0, 39.6, 12.2) + d * 4.6, Vec3::new(-6.0, 41.2, 10.8) + d * 10.2, [2.6, 1.0], [1.3, 1.6], Vec3::new(sn, cs, 0.0), h.bone);
        }
        if f > 0.5 || f == GOING {
            m.glow(-6.0, 50.7, 8.2, 7.0, 0.7, 3.4, "lamp_warm", h.light);
        } else {
            m.t(-6.0, 50.7, 8.2, 7.0, 0.7, 3.4, "glass_dark", W);
        }
        m.joint(COLLAR, [SEAT.x, 29.6, SEAT.z], |m| {
            m.lathe([SEAT.x, 0.0, SEAT.z], [0.0, 1.0, 0.0], &[[5.8, 29.6], [5.4, 30.5], [3.8, 31.2], [3.4, 32.3], [0.0, 32.3]], 9, h.metal.0, h.metal.1);
        });
        m.joint(BELL, BELL_AT.into(), |m| {
            let o = BELL_AT;
            pipe(m, &[o - Vec3::Y * 1.0, o + Vec3::new(0.0, 1.4, -0.6), o + Vec3::new(0.0, 2.2, -2.0)], &[0.35], 3, h.metal);
            m.lathe([o.x, 0.0, o.z - 2.0], [0.0, 1.0, 0.0], &[[1.9, o.y + 0.2], [1.5, o.y + 1.5], [0.5, o.y + 2.4]], 7, h.metal.0, h.metal.1.scale(1.1));
        });
        // ---- the arm that it has. There are two of them on other things
        let hand = palm();
        let (o, w) = (SHOULDER, hand.o);
        let e = elbow(o, w, rest(&Cue::default()).elbow, LONG);
        m.horn(&[[14.0, o.y, o.z], [15.9, o.y, o.z]], &[2.3, 1.7], 6, h.metal.0, h.metal.1);
        m.joint(ARM[0], o.into(), |m| {
            pipe(m, &[o + Vec3::X * 0.2, o.lerp(e, 0.34), o.lerp(e, 0.72), e], &[1.4, 1.5, 1.3, 1.5], 5, ("cloth", hx(0xD8D0C0)));
            pipe(m, &[o.lerp(e, 0.44), o.lerp(e, 0.56)], &[1.75], 5, h.metal);
            m.joint(ARM[1], e.into(), |m| {
                pipe(m, &[-0.13f32, 0.02, 0.45, 0.82].map(|k| e.lerp(w, k)), &[1.2, 1.9, 1.75, 1.5], 6, ("cloth_rib", h.cloth));
                pipe(m, &[0.80f32, 0.96].map(|k| e.lerp(w, k)), &[1.75, 1.9], 6, ("cloth", hx(0xE4DCCC)));
                m.joint(ARM[2], w.into(), |m| hand.draw(m, ("cast_bone", hx(0xF0E4D0)), ("leather", hx(0xC09A80))));
            });
        });
        // ---- money
        let disc = |m: &mut M, p: Vec3, r: f32, h: f32| m.lathe([p.x, p.y, p.z], [0.0, 1.0, 0.0], &[[r, 0.0], [r, h], [0.0, h]], 7, "gold", W);
        m.joint(COIN, DOWN.into(), |m| m.horn(&[[DOWN.x, DOWN.y - 0.2, DOWN.z], [DOWN.x, DOWN.y + 0.2, DOWN.z]], &[1.15], 7, "gold", W));
        m.joint(HEAP, PILE.into(), |m| m.lathe([PILE.x, PILE.y, PILE.z], [0.0, 1.0, 0.0], &[[3.4, 0.0], [2.6, 1.3], [1.2, 2.2], [0.0, 2.4]], 7, "coin", W));
        for i in 0..3 {
            m.joint(STACK + i as u8, stack(i).into(), |m| disc(m, stack(i), 1.2, 3.6));
        }
        // (one that was no good. It has been nailed down where everybody can see it)
        disc(m, Vec3::new(-13.4, 29.6, -11.2), 1.2, 0.3);
        thorn(m, Vec3::new(-13.4, 29.7, -11.2), Vec3::new(-13.2, 30.6, -11.3), [0.5, 0.5], [0.9, 0.9], Vec3::X, ("steel_dark", W));
        // (and somebody small has drawn it. There are four of them in front of the house, and one of those has no legs)
        m.decal([[-15.45, 22.0, -1.0], [-15.45, 14.0, -1.4], [-15.45, 13.6, 6.6], [-15.45, 21.6, 7.0]], if s.seed & 1 == 0 { "crayon_home" } else { "crayon_tall" }, W);
    }

    // ------------------------------------------------------------- what it does

    /// Before any of it: are they awake?
    fn woken(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.soul && !load.awake { vec![Beat::of(RAP, 2 + r.below(2) as u8, r.range(1.4, 2.0))] } else { vec![] }
    }
    fn rung(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = woken(load, r);
        v.extend([Beat::of(HALT, r.below(2) as u8, r.range(0.8, 1.4)), Beat::of(PLAY, 4 + r.below(5) as u8, r.range(1.5, 2.4))]);
        if r.chance(0.3) {
            // that cannot be right. It is right
            v.extend([Beat::of(HALT, 1, r.range(0.7, 1.0)), Beat::of(PLAY, 2 + r.below(2) as u8, r.range(0.7, 1.0))]);
        }
        v.push(Beat::of(SUM, 1 + r.below(3) as u8, r.range(1.2, 1.7)));
        v.push(Beat::of(GAPE, 0, r.range(0.8, 1.2)));
        if load.fear > 0.5 || load.awake && r.chance(0.12) {
            v.push(Beat::new(SOOTHE, r.range(1.6, 2.3)));
        }
        for _ in 0..1 + r.chance(0.3) as usize {
            v.push(Beat::new(CHANGE, r.range(1.8, 2.5)));
            v.push(Beat::of(KEEP, r.below(3) as u8, r.range(1.3, 2.2)));
        }
        v.extend([Beat::new(CLAP, r.range(0.8, 1.1)), Beat::new(HOME, r.range(0.9, 1.2))]);
        v
    }
    fn weighed(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = woken(load, r);
        v.extend([Beat::new(HOLD, r.range(1.2, 1.7)), Beat::new(SINK, r.range(0.7, 1.0)), Beat::of(FEEL, 2 + r.below(3) as u8, r.range(2.0, 3.0))]);
        // (not if whoever is in it would say so)
        if load.fear < 0.6 && r.chance(0.5) {
            v.push(Beat::of(THUMB, r.below(2) as u8, r.range(1.5, 2.3)));
        }
        if r.chance(0.35) {
            v.push(Beat::of(FEEL, 1 + r.below(2) as u8, r.range(1.1, 1.6)));
        }
        let n = 1 + r.below(4) as u8;
        v.extend([Beat::of(SAY, n, r.range(1.2, 1.9)), Beat::of(GIVE, n, r.range(1.2, 1.7)), Beat::new(HOME, r.range(1.1, 1.5))]);
        v
    }
    /// So many stacks have been made already, of so many.
    fn of(done: usize, all: usize) -> u8 {
        (done | all << 4) as u8
    }
    fn counted(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let all = 2 + r.below(2) as usize;
        let mut v = woken(load, r);
        if load.fear > 0.5 {
            v.push(Beat::new(SOOTHE, r.range(1.5, 2.1)));
        }
        v.push(Beat::of(SPILL, of(0, all), r.range(2.2, 2.8)));
        let bad = if r.chance(0.6) { r.below(all) } else { 9 };
        for i in 0..all {
            v.push(Beat::of(COUNT, of(i, all), r.range(1.7, 2.3)));
            if i == bad {
                v.push(Beat::of(BITE, of(i + 1, all), r.range(3.0, 3.8)));
            }
        }
        if r.chance(0.5) {
            v.push(Beat::of(SHORT, of(all, all), r.range(2.4, 3.2)));
        }
        v.extend([Beat::of(SWEEP, of(all, all), r.range(1.2, 1.6)), Beat::of(CLAP, of(all, all), r.range(0.8, 1.1)), Beat::new(HOME, r.range(0.9, 1.2))]);
        v
    }
    fn feels(b: &Beat) -> Touch {
        match b.what {
            // (every time the drawer opens it goes right through them)
            GAPE | SPILL => Touch::Charged,
            HOLD | KEEP => Touch::Waits,
            SOOTHE => Touch::Held,
            FEEL | SAY => Touch::Judged,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------- how it stands

    /// How its hand lies there when there is nothing to be done: ready, asleep, or open, and waiting to be given something.
    fn rest(c: &Cue) -> Hand {
        let (p, s) = (palm(), c.seats[0]);
        let ready = Hand { at: p.o, turn: Quat::IDENTITY, curl: 17.0, fan: 4.0, thumb: 6.0, point: 0.0, elbow: Vec3::new(0.80, -0.52, -0.3) };
        if !s.here && c.beat.what == IDLE {
            let up = p.laid(p.o + Vec3::new(0.0, -0.3, -0.6), Vec3::new(-0.93, 0.06, -0.36), Vec3::new(0.05, 1.0, 0.1), 16.0).bent(ready.elbow);
            return up;
        }
        let fist = s.fear * s.awake;
        Hand { at: ready.at - Vec3::Y * 0.5 * (1.0 - s.awake), curl: ready.curl - 8.0 * (1.0 - s.awake) + 46.0 * fist, thumb: ready.thumb + 24.0 * fist, ..ready }
    }
    /// Held out, and open.
    fn open() -> Hand {
        Hand { curl: 9.0, fan: 5.0, thumb: -6.0, elbow: Vec3::new(0.7, -0.5, 0.2), ..palm().laid(Vec3::new(7.4, 33.6, -13.6), Vec3::new(-0.60, 0.04, -0.80), Vec3::new(0.05, 1.0, 0.05), 9.0) }
    }
    /// On edge, on the way from the one to the other.
    fn edge() -> Hand {
        Hand { fan: 4.0, elbow: Vec3::new(0.8, -0.4, 0.0), ..palm().laid(Vec3::new(6.6, 34.0, -11.8), Vec3::new(-0.84, 0.08, -0.5), Vec3::new(-0.45, -0.1, 0.85), 12.0) }
    }
    /// Its finger and its thumb at something that is there.
    fn takes(at: Vec3, curl: f32) -> Hand {
        palm().takes(at, Vec3::new(-0.72, -0.62, 0.20), Vec3::new(-0.45, -0.70, 0.55), curl).bent(Vec3::new(0.8, 0.6, -0.2))
    }
    /// Down in the drawer, that is out.
    fn dips() -> Hand {
        palm().takes(Vec3::new(3.0, 22.6, -17.6), Vec3::new(-0.40, -0.90, 0.05), Vec3::new(-0.55, -0.1, 0.84), 26.0).bent(Vec3::new(0.8, 0.6, -0.2))
    }
    /// A coin, held up before them; and between its own teeth; and one finger, held up for whoever is there.
    fn held() -> Hand {
        palm().takes(Vec3::new(-4.2, 40.4, -13.4), Vec3::new(-0.88, 0.46, 0.08), Vec3::new(0.2, 0.2, 0.96), 34.0).bent(Vec3::new(0.7, -0.7, -0.2)).thumbed(26.0)
    }
    fn bitten() -> Hand {
        palm().takes(Vec3::new(9.6, 25.2, -14.6), Vec3::new(-0.30, -0.80, 0.52), Vec3::new(-0.5, -0.1, 0.86), 34.0).bent(Vec3::new(0.9, 0.4, -0.2)).thumbed(26.0)
    }
    fn one() -> Hand {
        Hand { thumb: 30.0, ..palm().laid(Vec3::new(5.6, 33.4, -13.4), Vec3::new(-0.16, 0.98, -0.06), Vec3::new(0.0, 0.0, -1.0), 58.0) }.bent(Vec3::new(0.8, -0.6, 0.0)).points()
    }
    /// Behind the money, with the back of it to the front.
    fn behind() -> Hand {
        Hand { fan: 0.0, thumb: -4.0, ..palm().laid(Vec3::new(8.6, 32.2, -7.8), Vec3::new(-0.99, -0.06, 0.08), Vec3::new(0.0, 0.1, 1.0), 6.0) }.bent(Vec3::new(0.8, 0.5, -0.2))
    }

    /// Where the hand is when it has done with something.
    fn left(b: &Beat, c: &Cue) -> Hand {
        match b.what {
            HOLD | FEEL | THUMB | SAY => open().by(Vec3::Y * -1.6),
            SINK => open().by(Vec3::Y * -1.6),
            GIVE => open().by(Vec3::new(-0.6, 1.2, -2.6)),
            CHANGE => takes(DOWN, 26.0),
            SPILL => takes(PILE + Vec3::Y * 2.0, 8.0),
            COUNT => takes(stack(((b.arg & 15) as usize).min(2)) + Vec3::Y * 4.0, 24.0),
            BITE => takes(stack(((b.arg & 15) as usize).clamp(1, 3) - 1) + Vec3::Y * 4.4, 24.0),
            SHORT => one(),
            SWEEP => behind().by(Vec3::new(0.0, -0.6, -5.4)),
            _ => rest(c),
        }
    }

    fn pose(c: &Cue, j: &mut Joints) {
        let (b, s, p) = (c.beat, c.seats[0], palm());
        let busy = !c.is(IDLE);
        let awake = if s.here { s.awake } else { 0.0 };
        let breath = c.sway(0.5, 0.0);
        let [yaw, pitch] = heeds(c, SEAT + Vec3::Y * 6.0);
        // ---- the drawer. `fill` says whether somebody has left it open; while something is being paid the beats say it
        let ajar = 1.0 - ease(((c.full - 0.1) / 0.2).clamp(0.0, 1.0));
        let come = match b.what {
            GAPE => ajar.max(flung(c.over(0.05, 0.42, 9.0, 10.0).max(((c.k - 0.05) / 0.37).clamp(0.0, 1.0)))),
            SPILL => ajar.max(flung((c.k - 0.02) / 0.16)),
            CHANGE | KEEP | COUNT | SHORT | SWEEP => 1.0,
            // (nearly shut, and quite, and out again)
            BITE => 1.0 - 0.84 * c.over(0.36, 0.48, 0.74, 0.86),
            CLAP => 1.0 - (1.0 - ajar) * slam(c.k / 0.45),
            // (it has just come out, or it has not yet)
            SOOTHE if c.way == 0 => 1.0,
            _ => ajar,
        };
        // it moves with what they say, as if it said it
        let talk = awake * s.voice.min(1.0) * (0.5 + 0.5 * (c.now * 13.0).sin()) * (0.65 + 0.35 * (c.now * 4.3).sin());
        let slack = if s.here { 0.8 * (1.0 - awake) } else { 1.8 };
        let bite = if c.is(BITE) { 2.6 * c.over(0.36, 0.46, 0.76, 0.9) - 1.2 * c.over(0.52, 0.56, 0.60, 0.66) } else { 0.0 };
        let shut = if c.is(CLAP) { 0.5 * hump(c.over(0.45, 0.47, 0.50, 0.60)) } else { 0.0 };
        let drop = slack + talk * 1.3 + bite + 0.12 * (1.0 + breath) * awake - shut * 0.3;
        j.slide(DRAWER, Vec3::new(0.0, -drop, -FAR * come));
        // ---- and what it swallows
        let jolt = match b.what { GAPE => c.from(0.16, 0.3) * (1.0 - c.k), SPILL => c.from(0.06, 0.12) * (1.0 - c.from(0.12, 0.5)), CLAP => c.from(0.42, 0.5) * (1.0 - c.from(0.5, 1.0)), SWEEP => 0.7 * c.from(0.4, 0.7) * (1.0 - c.from(0.7, 1.0)), _ => 0.0 };
        let full = if c.is(SWEEP) { 0.10 * c.from(0.45, 0.9) } else if c.is(CLAP) && b.arg > 0 { 0.10 * (1.0 - c.k) } else { 0.0 };
        j.turn(BAG, Vec3::X, 5.0 * jolt * (c.now * 11.0).sin()).turn(BAG, Vec3::Z, 1.2 * c.sway(0.21, 0.2) + 3.0 * jolt * (c.now * 9.0).cos());
        let lung = (0.035 * breath + 0.05 * talk) * awake + full - if s.here { 0.0 } else { 0.12 };
        j.size(BAG, Vec3::new(1.0 + lung, 1.0 - lung * 0.3, 1.0 + lung));

        // ---- the head. It is turned to whatever its hand is at, and then to whoever that is for
        let eyes = SEAT + Vec3::Y * 6.0;
        let who = [yaw * 0.8, pitch * 0.5 - 3.0];
        let see = |at: Vec3| toward(eyes, at);
        let mix = |a: [f32; 2], b: [f32; 2], k: f32| [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
        let dial = [-46.0, 2.0];
        let coin = see(DOWN);
        let [y, x] = match b.what {
            HALT => mix(mix(who, see(Vec3::new(-2.0, 28.0, -16.0)), c.over(0.0, 0.3, 0.5, 0.8)), dial, if b.arg == 1 { c.over(0.5, 0.7, 0.9, 1.0) } else { 0.0 }),
            PLAY => mix(who, dial, 0.35 * c.over(0.1, 0.4, 0.6, 0.95)),
            SUM => mix(who, [-40.0, 6.0], c.over(0.2, 0.5, 0.8, 1.0)),
            GAPE => who,
            CHANGE => mix(who, see(Vec3::new(1.0, 26.0, -16.0)), c.over(0.0, 0.3, 0.6, 0.9)),
            KEEP => mix(coin, who, c.from(0.2, 0.5)),
            FEEL => mix(who, dial, c.over(0.2, 0.42, 0.7, 0.95)),
            // (it does not look at the needle now. It looks at whoever is there)
            THUMB => who,
            COUNT => mix(see(PILE), see(stack((b.arg & 15) as usize)), 0.5 + 0.4 * c.sway(0.8, 0.0)),
            SPILL => mix(who, see(PILE), c.from(0.4, 0.8)),
            BITE => { let up = c.over(0.12, 0.28, 0.36, 0.46); let to = mix(see(stack(1)), [6.0, 4.0], up); mix(mix(to, [-26.0, -22.0], c.over(0.40, 0.50, 0.62, 0.74)), who, c.from(0.84, 1.0)) }
            SHORT => mix(see(stack(1)), who, c.from(0.55, 0.75)),
            SWEEP => mix(who, see(stack(1)), c.over(0.0, 0.2, 0.6, 1.0)),
            _ => who,
        };
        let sad = if s.here { -10.0 * (1.0 - awake) + 0.6 * breath } else { 0.0 } + if c.is(RAP) { 8.0 * c.over(0.3, 0.6, 0.9, 1.0) } else { 0.0 };
        let (y, x) = ((y * awake).clamp(-52.0, 52.0), (x * awake).clamp(-17.0, 7.0) + sad);
        let up = if s.here { 0.0 } else { 1.1 } + 0.5 * jolt * (c.now * 31.0).sin();
        j.slide(COLLAR, Vec3::Y * up).turn(COLLAR, Vec3::Y, y).turn(COLLAR, Vec3::X, x - 6.0 * jolt).turn(COLLAR, Vec3::Z, match b.what { THUMB => 4.0 * hump(c.k), SOOTHE => -5.0 * c.over(0.2, 0.45, 0.7, 1.0), _ => 0.0 });

        // ---- the figures come up out of it. Each has two, and one does not see it choose
        for i in 0..4 {
            let n = i as f32;
            let k = match b.what {
                SUM => flung((c.k - 0.22 - 0.12 * n) / 0.24),
                GAPE | CHANGE | KEEP => 1.0,
                SOOTHE => if c.way == 0 { 1.0 } else { 0.0 },
                // (in between they have to go down, before they can come up again)
                CLAP => if b.arg > 0 { if i < (b.arg & 15) as usize { 1.0 - ease(((c.k - 0.1 * n) / 0.5).clamp(0.0, 1.0)) } else { 0.0 } } else { 1.0 },
                SAY => if i < (b.arg & 7) as usize { flung((c.k - 0.12 - 0.13 * n) / 0.28) } else { 0.0 },
                GIVE => if i < (b.arg & 7) as usize { 1.0 } else { 0.0 },
                COUNT => if i < (b.arg & 15) as usize { 1.0 } else if i == (b.arg & 15) as usize { flung((c.k - 0.76) / 0.2) } else { 0.0 },
                BITE | SHORT | SWEEP => if i < (b.arg & 15) as usize { 1.0 } else { 0.0 },
                _ => 0.0,
            };
            j.turn(FLAG + i as u8, Vec3::Y, if c.die(40 + i as i64) < 0.5 { 180.0 } else { 0.0 }).slide(FLAG + i as u8, Vec3::Y * (5.4 * k + if busy { 0.0 } else { 0.35 * c.sway(0.16, 0.2 * n) * awake }));
        }
        // ---- the keys. The fingers tap on the wood, and over there they go down
        let n = (b.arg & 15).max(1) as f32;
        let at = if c.is(PLAY) { c.k * n } else { 0.0 };
        let which = (c.die(10 + at as i64) * 8.0) as usize % 8;
        let tap = if c.is(PLAY) { hump((at.fract() - 0.15) / 0.6) } else { 0.0 };
        for i in 0..8 {
            j.slide(KEY + i as u8, -UP * 1.5 * if i == which { tap } else { 0.0 });
        }
        j.turn(CRANK, Vec3::X, if c.is(SUM) { 360.0 * ease((c.k / 0.6).clamp(0.0, 1.0)) } else { 0.0 });
        let rings = match b.what { SUM => c.from(0.84, 0.86) * (1.0 - c.k * 0.4), GAPE => 1.0 - c.k, SAY => c.from(0.6, 0.62) * (1.0 - c.k), _ => 0.0 };
        j.turn(BELL, Vec3::X, 13.0 * rings * (c.now * 52.0).sin());
        // ---- the needle
        let heavy = -60.0 + 150.0 * c.die(3);
        let swing = |at: f32, k: f32| at + 46.0 * (-4.2 * k).exp() * (k * 21.0).sin();
        let shows = match b.what {
            SINK => -132.0 + (heavy + 150.0) * flung(c.from(0.1, 0.9)),
            FEEL => swing(heavy, c.k) + 4.0 * (1.0 - c.k) * (c.since() * 5.0).sin(),
            THUMB => heavy + 21.0 * c.over(0.22, 0.6, 0.9, 1.0) + 1.4 * (c.now * 9.0).sin() * c.from(0.2, 0.5),
            SAY => heavy,
            GIVE => heavy + (-132.0 - heavy) * ease((c.k / 0.4).clamp(0.0, 1.0)),
            _ => -132.0 + 1.6 * breath * awake + 26.0 * jolt * (c.now * 23.0).sin(),
        };
        j.turn(NEEDLE, Vec3::Z, shows);

        // ---- the hand
        let was = left(&c.was, c);
        let still = rest(c);
        let hand = match b.what {
            HALT => still.by(Vec3::Y * 1.8 * c.over(0.0, 0.25, 0.7, 1.0)),
            HOLD => was.via(edge(), open(), c.from(0.0, 0.9)),
            SINK => open().by(Vec3::Y * -1.6 * flung(c.from(0.05, 0.8))).to(Hand { curl: 24.0, ..open().by(Vec3::Y * -1.6) }, 0.8 * c.from(0.3, 1.0)),
            FEEL => { let n = b.arg.max(1) as f32; let lift = hump(c.k) * 1.9 * (c.k * n * TAU).sin(); let o = open().by(Vec3::Y * (lift - 1.6)); Hand { curl: 24.0 - 6.0 * lift, turn: Quat::from_rotation_z(lift * 0.03) * o.turn, ..o } }
            THUMB => Hand { curl: 20.0, thumb: -6.0 + 62.0 * c.over(0.1, 0.4, 0.9, 1.0), ..open().by(Vec3::Y * (-1.6 - 0.8 * c.over(0.25, 0.6, 0.9, 1.0))) },
            SAY => Hand { curl: 24.0 - 10.0 * c.k, ..open().by(Vec3::Y * -1.6) },
            GIVE => Hand { curl: 14.0 - 12.0 * c.from(0.1, 0.5), turn: Quat::from_rotation_x(-0.22 * c.from(0.2, 0.6)) * open().turn, ..open().by(Vec3::Y * -1.6).to(open().by(Vec3::new(-0.6, 1.2, -2.6)), c.from(0.0, 0.6)) },
            CHANGE => {
                let over = dips().by(Vec3::Y * 9.0);
                if c.k < 0.36 { was.via(over, dips(), c.from(0.0, 0.34)) } else { let h = dips().via(over, takes(DOWN, 30.0), c.from(0.38, 0.80)); Hand { curl: 26.0 + 4.0 * c.over(0.36, 0.44, 0.86, 1.0), thumb: 4.0 + 20.0 * c.over(0.36, 0.42, 0.86, 1.0), ..h } }
            }
            KEEP => {
                // over it lies the hand; and then it lets go of it after all
                let cover = Hand { curl: 14.0, ..p.laid(DOWN + Vec3::new(6.4, 1.6, 0.5), Vec3::new(-0.98, -0.05, -0.08), Vec3::NEG_Y, 14.0) }.bent(still.elbow);
                let n = if b.arg == 0 { 0.0 } else { c.from(0.0, 0.3) };
                was.to(cover, n).by(Vec3::Z * -2.6 * c.from(0.5, 0.72)).to(still, c.from(0.78, 1.0)).by(Vec3::Y * 2.4 * hump(c.from(0.74, 1.0)))
            }
            SPILL => {
                let over = dips().by(Vec3::Y * 9.0);
                if c.k < 0.42 { was.via(over, dips(), c.from(0.10, 0.40)) } else { let h = dips().via(over, takes(PILE + Vec3::Y * 2.6, 40.0), c.from(0.44, 0.80)); Hand { curl: 26.0 + 20.0 * c.from(0.42, 0.52) - 40.0 * c.from(0.80, 0.94), ..h } }
            }
            COUNT => {
                let (i, m) = (((b.arg & 15) as usize).min(2), EACH);
                let (from, to) = (takes(PILE + Vec3::Y * 1.4, 26.0), takes(stack(i) + Vec3::Y * (1.2 + 3.0 * c.k), 26.0));
                // to and fro, and each time it is one more
                let k = (c.k * m).fract();
                let go = ease((k / 0.5).clamp(0.0, 1.0)) - ease(((k - 0.5) / 0.5).clamp(0.0, 1.0));
                let h = from.to(to, if c.k * m >= m - 0.5 { 1.0 } else { go }).by(Vec3::Y * 1.6 * hump(go));
                was.to(h, c.from(0.0, 0.10))
            }
            BITE => {
                let up = held();
                let a = was.to(up, c.from(0.0, 0.22));
                let a = Hand { turn: Quat::from_rotation_y(0.5 * (c.over(0.22, 0.28, 0.30, 0.36) - 0.5 * c.over(0.28, 0.32, 0.34, 0.38))) * a.turn, ..a };
                let a = a.to(bitten(), c.from(0.36, 0.52)).by(Vec3::new(1.0, 0.0, -3.0) * hump(c.from(0.36, 0.52)));
                a.via(up.by(Vec3::new(4.0, -5.0, -3.0)), left(&b, c), c.from(0.72, 0.96))
            }
            SHORT => {
                // one, two, three; and it stays over that
                let n = (b.arg & 15).max(1) as usize;
                let k = (c.k / 0.5).min(0.999) * n as f32;
                let tap = |i: usize| p.takes(stack(i.min(2)) + Vec3::new(0.0, 4.6, -0.4), Vec3::new(-0.62, -0.75, 0.18), Vec3::new(-0.3, -0.6, 0.7), 30.0).bent(Vec3::new(0.8, 0.6, -0.2)).points();
                let i = k as usize;
                let on = tap(i).to(tap((i + 1).min(n - 1)), ease(((k.fract() - 0.6) / 0.4).clamp(0.0, 1.0))).by(Vec3::Y * -1.2 * hump(k.fract() / 0.6));
                let o = one();
                let o = Hand { at: o.at + Vec3::X * 0.8 * (c.since() * 6.0).sin() * c.over(0.72, 0.8, 0.95, 1.0), ..o };
                was.to(on, c.from(0.0, 0.08)).to(o, c.from(0.52, 0.72))
            }
            SWEEP => was.via(behind().by(Vec3::new(0.0, 5.0, 0.0)), behind(), c.from(0.0, 0.42)).by(Vec3::new(0.0, -0.6, -5.4) * c.from(0.46, 0.76)),
            // with its knuckles, on the wood, before them
            RAP => {
                let fist = Hand { curl: 80.0, fan: -1.0, thumb: 44.0, ..p.laid(Vec3::new(3.2, 33.0, -9.6), Vec3::new(-0.90, -0.24, -0.36), Vec3::new(-0.30, -0.90, 0.30), 80.0) }.bent(still.elbow);
                let lift = 2.3 * hump((((c.k - 0.24) / 0.54).clamp(0.0, 0.999) * b.arg.max(1) as f32).fract());
                was.to(fist.by(Vec3::Y * lift), c.from(0.0, 0.22)).to(still, c.from(0.82, 1.0))
            }
            // down one cheek, with the inside of it
            SOOTHE => {
                let cheek = p.laid(Vec3::new(6.8, 36.6, -7.0), Vec3::new(-0.94, 0.30, 0.10), Vec3::new(0.05, 0.0, 1.0), 13.0).bent(Vec3::new(0.8, -0.5, -0.3));
                was.to(cheek, c.from(0.0, 0.34)).by(Vec3::Z * -2.0 * hump(c.from(0.0, 0.34)) - Vec3::Y * 3.0 * c.from(0.36, 0.72)).to(still, c.from(0.74, 1.0))
            }
            CLAP => was.to(still, c.from(0.0, 0.7)).by(Vec3::new(0.0, 2.2, 0.0) * if b.arg > 0 { hump(c.from(0.0, 0.7)) } else { 0.0 }),
            HOME => if matches!(c.was.what, GIVE | FEEL | SAY) { was.via(edge(), still, c.from(0.0, 0.92)) } else { still },
            _ => still,
        };
        // drumming, if there is somebody to be seen, and they do not buy anything
        let near = c.eye.map_or(0.0, |e| 1.0 - ease((((e - SHOULDER).length() - 110.0) / 50.0).clamp(0.0, 1.0)));
        let roll = (c.t * 0.9).fract() * 5.0;
        let more = awake * near * (1.0 - s.fear) * (0.5 + 0.5 * (c.t * 0.37).sin()).powi(2);
        let stir = |i: usize| match b.what {
            IDLE | HALT if s.here || busy => {
                let lift = if busy { 0.0 } else { -17.0 * hump((roll - (if i == 4 { 4.2 } else { i as f32 * 0.7 })) / 1.1) * more };
                lift + 1.2 * c.sway(0.13, 0.17 * i as f32)
            }
            PLAY => if i == which % 4 { 15.0 * tap - 8.0 * (1.0 - tap) } else { -3.0 },
            IDLE => 5.0 * c.sway(0.11, 0.13 * i as f32) + if i == 4 { -8.0 } else { 0.0 },
            _ => 0.8 * c.sway(0.4, 0.2 * i as f32),
        };
        p.put(j, ARM, hand, stir);

        // ---- the money. What is in its fingers is where they are
        let pinch = hand.at + hand.turn * p.pinch();
        let (coin, big) = match b.what {
            CHANGE => (if c.k < 0.84 { pinch } else { DOWN }, c.from(0.30, 0.36)),
            KEEP => (DOWN + Vec3::Z * -2.6 * c.from(0.5, 0.72), 1.0),
            // (and then somebody has taken it)
            CLAP if b.arg == 0 => (DOWN - Vec3::Z * 2.6, 1.0),
            HOME => (DOWN - Vec3::Z * 2.6, 0.0),
            BITE => (pinch, 1.0 - c.from(0.96, 1.0)),
            _ => (DOWN, 0.0),
        };
        let flat = match b.what { CHANGE => 1.0 - c.over(0.34, 0.44, 0.74, 0.84), BITE => 0.0, _ => 1.0 };
        j.slide(COIN, coin - DOWN - Vec3::Y * if big > 0.01 { 0.0 } else { 1.2 }).size(COIN, Vec3::splat(big.max(0.001)));
        j.face(COIN, Quat::from_rotation_x((1.0 - flat) * 1.35), 1.0);
        let (done, all) = ((b.arg & 15) as f32, (b.arg >> 4).max(1) as f32);
        let heap = match b.what { SPILL => c.from(0.34, 0.42) * 0.55 + 0.45 * c.from(0.80, 0.92), COUNT => 1.0 - (done + (c.k * EACH + 0.5).floor() / EACH) / all, BITE => 1.0 - done / all, _ => 0.0 };
        let lies = if c.is(SPILL) { (pinch + Vec3::new(0.0, -1.4, 0.0)).lerp(PILE, if c.k < 0.42 { 0.0 } else { c.from(0.78, 0.86) }) } else { PILE };
        let gone = if c.is(SWEEP) { c.from(0.50, 0.86) } else { 0.0 };
        // (what is not there is under the wood)
        let under = |k: f32| if k > 0.01 { 0.0 } else { -1.2 };
        j.slide(HEAP, lies - PILE + Vec3::Y * under(heap)).size(HEAP, Vec3::splat(heap.max(0.001).sqrt()));
        for i in 0..3 {
            let n = i as f32;
            let k = match b.what { COUNT => if n < done { 1.0 } else if n == done { (c.k * EACH + 0.5).floor() / EACH } else { 0.0 }, BITE | SHORT => (n < done) as u8 as f32, SWEEP => if n < done { 1.0 - c.from(0.80, 0.86) } else { 0.0 }, _ => 0.0 };
            // over the edge, and down between the teeth
            let fall = Vec3::new(0.0, -7.0 * slam((gone - 0.3) / 0.7) + under(k), -5.6 * gone);
            j.slide(STACK + i as u8, fall).turn(STACK + i as u8, Vec3::X, -80.0 * ease(((gone - 0.35) / 0.65).clamp(0.0, 1.0))).size(STACK + i as u8, Vec3::new(if k > 0.0 { 1.0 } else { 0.001 }, k.max(0.001), if k > 0.0 { 1.0 } else { 0.001 }));
        }
    }

    fn hold(_: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
        (hand == 0).then(|| { let m = j.at(COLLAR); Grip::new(place(m.transform_point3(SEAT), Quat::from_mat3a(&m.matrix3).normalize())) })
    }

    fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            PLAY => &[Heard(0.05, "click", 0.2), Heard(0.24, "click", 0.2), Heard(0.43, "click", 0.2), Heard(0.62, "click", 0.2), Heard(0.81, "click", 0.2)],
            SUM => &[Heard(0.04, "ratchet", 0.3), Heard(0.26, "clunk", 0.2), Heard(0.40, "clunk", 0.2), Heard(0.54, "clunk", 0.2), Heard(0.68, "clunk", 0.2), Heard(0.84, "ding", 0.35)],
            GAPE => &[Heard(0.05, "drawer", 0.4), Heard(0.16, "rattle", 0.25)],
            CHANGE => &[Heard(0.33, "rattle", 0.15), Heard(0.84, "coin", 0.3)],
            KEEP => &[Heard(0.52, "scrape", 0.12)],
            CLAP => &[Heard(0.30, "drawer", 0.3), Heard(0.45, "clash", 0.2)],
            RAP => &[Heard(0.24, "knock", 0.35), Heard(0.48, "knock", 0.35)],
            SOOTHE => &[Heard(0.40, "silk", 0.15)],
            SINK => &[Heard(0.10, "creak_brass", 0.15)],
            THUMB => &[Heard(0.45, "tick", 0.12)],
            SAY => &[Heard(0.20, "clunk", 0.2), Heard(0.36, "clunk", 0.2), Heard(0.60, "ding", 0.25)],
            SPILL => &[Heard(0.03, "drawer", 0.35), Heard(0.40, "rattle", 0.25), Heard(0.84, "coin", 0.4)],
            COUNT => &[Heard(0.12, "coin", 0.2), Heard(0.37, "coin", 0.2), Heard(0.62, "coin", 0.2), Heard(0.87, "coin", 0.2), Heard(0.92, "clunk", 0.2)],
            BITE => &[Heard(0.44, "drawer", 0.2), Heard(0.55, "crunch", 0.2)],
            SHORT => &[Heard(0.08, "tick", 0.2), Heard(0.24, "tick", 0.2), Heard(0.40, "tick", 0.2)],
            SWEEP => &[Heard(0.50, "scrape", 0.2), Heard(0.80, "coin", 0.45)],
            _ => &[],
        }
    }

    pub const RIG: Rig = Rig {
        kind: p::HEAD_TILL,
        draw: head_till,
        calls: "the till",
        says: "It knows what everything costs. The hand is only for the change.",
        ways: &[
            Way { calls: "ring it up", says: "The fingers tap, and over there the keys go down. Then it opens.", plan: rung },
            Way { calls: "weigh it", says: "It holds out its hand, and knows. The thumb is not always where it ought to be.", plan: weighed },
            Way { calls: "count it", says: "All that is in the drawer, coin by coin. One that sounds wrong is bitten.", plan: counted },
        ],
        pose,
        hold,
        fx: no_fx,
        feels,
        heard,
        hum: None,
        places: 1,
        ports: &[],
        solid: &[],
    };
}

// ---------------------------------------------------------------------------------------- the box beside the door

mod niche {
    use super::*;

    // ---- the beats: somebody rings
    const DIN: u8 = 1;
    const ROUSE: u8 = 2;
    const CRACK: u8 = 3;
    const WIDE: u8 = 4;
    const SCAN: u8 = 5;
    const CALL: u8 = 6;
    const EASE: u8 = 7;
    // ---- it is shut
    const FROWN: u8 = 8;
    const SHUT: u8 = 9;
    const BOLT: u8 = 10;
    const DARK: u8 = 11;
    const PEEP: u8 = 12;
    const OPEN: u8 = 13;

    // ---- the joints
    const COLLAR: u8 = 1;
    const LID: u8 = 2;
    const FOLD: u8 = 3;
    const UNDER: u8 = 4;
    const BROW: u8 = 5;
    const BELL: [u8; 2] = [6, 7];
    const PIN: u8 = 8;
    const BUTTON: u8 = 9;
    const LEVER: u8 = 10;
    const UNDER2: u8 = 11;
    const LASH: u8 = 12;
    const BELOW: u8 = 21;
    /// How many it has, over and under.
    const LASHES: [usize; 2] = [9, 6];

    const SEAT: Vec3 = Vec3::new(0.0, 4.0, 0.0);
    /// The middle of the eye that it is, how large that is, and how much wider than high.
    const MID: f32 = 13.2;
    const R: f32 = 10.4;
    const WIDER: f32 = 1.09;
    /// Where the edges of its lids are when nothing goes on, degrees over and under the middle.
    const HALF: [f32; 2] = [38.0, -47.0];
    const BELL_AT: Vec3 = Vec3::new(6.6, 24.6, -1.6);
    const LEVER_AT: Vec3 = Vec3::new(-8.8, 25.0, -1.0);

    /// On the outside of it: so far to one side, so far up, degrees both; and so much further out.
    fn on(u: f32, a: f32, more: f32) -> Vec3 {
        let ((su, cu), (sa, ca)) = (u.to_radians().sin_cos(), a.to_radians().sin_cos());
        let r = R + more;
        Vec3::new(r * WIDER * su, MID + r * cu * sa, -r * cu * ca)
    }
    /// The bone round it.
    fn ring(k: usize, wide: f32, high: f32, z: f32) -> Vec3 {
        let (s, c) = (k as f32 * TAU / 12.0).sin_cos();
        Vec3::new(s * wide, MID + c * high, z)
    }

    /// A lid, or a piece of one, of so many leaves: from there to there, with an edge that one could take hold of it by, if one were outside, and lined.
    fn lid(m: &mut M, a: [f32; 2], leaves: usize, more: f32, (t, c): Paint, edge: Paint, inside: Paint) {
        let mid = Vec3::new(0.0, MID, 0.0);
        let u = |i: usize| -75.0 + 25.0 * i as f32;
        let h = |n: usize| a[0] + (a[1] - a[0]) * n as f32 / leaves as f32;
        let sheet = |d: f32| (0..6 * leaves).map(move |k| { let (i, n) = (k % 6, k / 6); [on(u(i), h(n), d), on(u(i), h(n + 1), d), on(u(i + 1), h(n + 1), d), on(u(i + 1), h(n), d)] });
        let half = Vec3::new(R, R * 0.4, R * 0.4);
        let at = on(0.0, (a[0] + a[1]) * 0.5, more);
        m.faces(at, half, Quat::IDENTITY, t, c, sheet(more).map(|q| out(q, mid)));
        m.faces(at, half, Quat::IDENTITY, inside.0, inside.1, sheet(more - 0.4).map(|q| { let (q, u) = out(q, mid); ([q[3], q[2], q[1], q[0]], u) }));
        m.faces(at, half, Quat::IDENTITY, edge.0, edge.1, (0..6).map(|i| out([on(u(i), a[0], more + 0.25), on(u(i), a[0], more - 0.4), on(u(i + 1), a[0], more - 0.4), on(u(i + 1), a[0], more + 0.25)], on(u(i) + 12.5, (a[0] + a[1]) * 0.5, more))));
        // (it is turned over there, so that nobody cuts themselves)
        let back = a[0] + 2.6 * (a[1] - a[0]).signum();
        m.faces(at, half, Quat::IDENTITY, edge.0, edge.1.scale(0.9), (0..6).map(|i| out([on(u(i), a[0], more + 0.25), on(u(i), back, more + 0.25), on(u(i + 1), back, more + 0.25), on(u(i + 1), a[0], more + 0.25)], mid)));
    }

    pub fn door_niche(m: &mut M, s: &Look, f: f32) {
        let h = House::of(s);
        let wet = |k: f32| ("bio_sinew", hx(if h.kuro { 0x9A8AA8 } else { 0xA89088 }).scale(k));
        let mid = Vec3::new(0.0, MID, 0.0);
        // (painted, like every other front in the street; and polished where it is taken hold of)
        let skin = match (h.kuro, s.tier) {
            (_, 0) => ("rust_plate", hx(0xD8D0D0)),
            (true, 1) => ("steel_dark", W),
            (true, 2 | 3) => ("cladding_black", W),
            (true, _) => ("ceramic", hx(0x2C2A36)),
            (_, n) => ("ceramic", hx([0x5E7464, 0x3E6A54, 0x28503F, 0x223452][(n as usize - 1).min(3)])),
        };
        // ---- what it is let into the wall with
        m.t(0.0, 0.0, 8.4, 23.0, 26.6, 1.2, h.wood.0, h.wood.1);
        let turns = |m: &mut M, a: [f32; 3], b: [f32; 3], inside: bool, (t, c): Paint| {
            let v = (0..12).map(|k| { let (q, u) = out([ring(k, a[0], a[1], a[2]), ring(k, b[0], b[1], b[2]), ring(k + 1, b[0], b[1], b[2]), ring(k + 1, a[0], a[1], a[2])], mid + Vec3::Z * (a[2] + b[2]) * 0.5); (if inside { [q[3], q[2], q[1], q[0]] } else { q }, u) });
            m.faces(mid + Vec3::Z * 2.0, Vec3::new(11.0, 11.5, 5.0), Quat::IDENTITY, t, c, v.collect::<Vec<_>>());
        };
        turns(m, [11.6, 11.6, -3.4], [11.3, 12.8, 7.8], false, h.wood);
        turns(m, [11.6, 11.6, -3.4], [11.2, 11.6, 7.6], true, wet(0.8));
        pipe(m, &(0..=12).map(|k| ring(k, 11.7, 11.7, -3.4 - 1.2 * (k as f32 * TAU / 12.0).cos().abs())).collect::<Vec<_>>(), &[1.05], 4, h.bone);
        // ---- the back of it: what an eye has round the hole in the middle of it
        let iris = |k: usize, r: f32, z: f32| ring(k, r, r, z);
        m.faces(mid + Vec3::Z * 7.0, Vec3::new(11.0, 11.0, 0.6), Quat::IDENTITY, "bio_sinew", if h.kuro { hx(0xB0C0F0) } else { hx(0xC8D8C0) }, (0..12).map(|k| out([iris(k, 11.4, 7.6), iris(k, 4.6, 6.9), iris(k + 1, 4.6, 6.9), iris(k + 1, 11.4, 7.6)], mid + Vec3::Z * 20.0)));
        m.t(0.0, MID - 4.4, 7.6, 8.8, 8.8, 0.4, "cast_black", hx(0x504850));
        if f > 0.5 || f == GOING {
            // (a light round that, so that one sees who it is)
            m.glow = true;
            m.faces(mid + Vec3::Z * 6.0, Vec3::new(5.0, 5.0, 0.4), Quat::IDENTITY, if h.kuro { "neon_bar_white" } else { "lamp_warm" }, h.light, (0..12).map(|k| out([iris(k, 5.6, 6.8), iris(k, 4.8, 6.7), iris(k + 1, 4.8, 6.7), iris(k + 1, 5.6, 6.8)], mid + Vec3::Z * 20.0)));
            m.glow = false;
        }
        // ---- the floor, and the collar on it. It can come forward
        m.t(0.0, 1.2, 1.4, 14.0, 0.8, 11.0, h.foot.0, h.foot.1);
        m.joint(COLLAR, [0.0, 2.0, 1.0], |m| {
            m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[4.3, 1.8], [4.0, 2.5], [3.3, 2.9], [3.1, 3.7], [0.0, 3.7]], 9, h.metal.0, h.metal.1);
        });
        // ---- the lids: an outer one, that goes half as far, and an inner; and the one below
        m.joint(FOLD, mid.into(), |m| lid(m, [66.0, 122.0], 2, 0.45, (skin.0, skin.1.scale(0.8)), h.metal, wet(0.6)));
        m.joint(LID, mid.into(), |m| {
            lid(m, [HALF[0], HALF[0] + 52.0], 2, 0.0, skin, h.metal, wet(0.7));
            for i in 0..LASHES[0] {
                let u = -60.0 + 15.0 * i as f32;
                let o = on(u, HALF[0] + 0.6, -0.25);
                let d = (on(u * 1.22, HALF[0] + 5.0, 3.6) - o).normalize_or(Vec3::NEG_Z);
                m.joint(LASH + i as u8, o.into(), |m| thorn(m, o, o + d * (3.3 - 0.018 * u.abs()), [0.5, 0.42], [0.14, 0.14], Vec3::X, ("cast_black", W)));
            }
        });
        lid(m, [HALF[1] + 1.0, HALF[1] - 21.0], 1, 0.5, (skin.0, skin.1.scale(0.7)), h.metal, wet(0.6));
        m.joint(UNDER2, mid.into(), |m| lid(m, [HALF[1] + 1.0, HALF[1] - 22.0], 1, 0.1, (skin.0, skin.1.scale(0.85)), h.metal, wet(0.6)));
        m.joint(UNDER, mid.into(), |m| {
            lid(m, [HALF[1], HALF[1] - 23.0], 1, -0.3, skin, h.metal, wet(0.7));
            for i in 0..LASHES[1] {
                let u = -52.5 + 21.0 * i as f32;
                let o = on(u, HALF[1] - 0.6, -0.55);
                let d = (on(u * 1.2, HALF[1] - 4.0, 3.0) - o).normalize_or(Vec3::NEG_Z);
                m.joint(BELOW + i as u8, o.into(), |m| thorn(m, o, o + d * 2.0, [0.45, 0.4], [0.14, 0.14], Vec3::X, ("cast_black", W)));
            }
        });
        // (and what they turn on, at both ends of them)
        for q in LR {
            m.horn(&[[q * 10.6, MID, -1.0], [q * 11.9, MID, -1.0]], &[2.2, 1.9], 7, h.metal.0, h.metal.1);
            m.horn(&[[q * 11.2, MID - 0.6, -3.6], [q * 10.2, MID - 0.8, -5.2]], &[1.2, 0.5], 5, "bio_flesh", hx(0xA87870));
        }
        // ---- a brow
        m.joint(BROW, [0.0, 22.6, -4.0], |m| {
            let v = [(-10.4f32, 20.4f32, -5.4f32), (-6.4, 23.7, -7.4), (0.0, 25.0, -8.3), (6.4, 23.7, -7.4), (10.4, 20.4, -5.4)].map(|(x, y, z)| Vec3::new(x, y, z));
            pipe(m, &v, &[0.6, 1.3, 1.5, 1.3, 0.6], 5, h.bone);
        });
        // ---- the bell, on a spring that goes on long after
        m.joint(BELL[0], BELL_AT.into(), |m| {
            let o = BELL_AT;
            pipe(m, &[(-0.6f32, -2.6f32, 0.0f32), (1.6, 2.0, 0.0), (0.4, 3.6, -0.2), (-1.4, 3.4, -0.6), (-1.5, 2.2, -0.9)].map(|(x, y, z)| o + Vec3::new(x, y, z)), &[0.36, 0.34, 0.3, 0.3, 0.26], 3, ("steel_dark", W));
            let b = o + Vec3::new(-1.5, 2.3, -0.9);
            m.joint(BELL[1], b.into(), |m| {
                m.lathe(b.into(), [0.0, 1.0, 0.0], &[[1.9, -2.6], [1.3, -1.4], [1.1, -0.4], [0.3, 0.3]], 7, h.metal.0, h.metal.1.scale(1.1));
                m.b(b.x, b.y - 3.1, b.z, 0.6, 0.8, 0.6, "steel_dark");
            });
        });
        // ---- a lever with a wire on each end of it. One comes from the button, and the other goes into the house
        m.joint(LEVER, LEVER_AT.into(), |m| {
            let o = LEVER_AT;
            thorn(m, o + Vec3::Z * 9.0, o - Vec3::Z * 1.2, [1.6, 1.6], [1.2, 1.2], Vec3::X, h.metal);
            for d in [Vec3::new(-3.2, -0.3, -0.4), Vec3::new(0.3, 3.2, -0.4)] {
                thorn(m, o - Vec3::Z * 0.4, o + d, [1.3, 0.6], [0.8, 0.5], Vec3::Z.cross(d), h.metal);
            }
        });
        for (a, b) in [(Vec3::new(-11.9, 24.6, -1.4), Vec3::new(-11.7, 3.4, -1.2)), (Vec3::new(-8.5, 28.0, -1.4), Vec3::new(-8.4, 26.2, 8.0))] {
            pipe(m, &[a, b], &[0.18], 3, ("steel_dark", W));
        }
        m.joint(BUTTON, [-11.0, 3.0, -2.6], |m| m.horn(&[[-11.0, 3.0, -1.6], [-11.0, 3.0, -3.8]], &[1.2, 1.0], 7, "wax", hx(0xF4E8D0)));
        m.horn(&[[-11.0, 3.0, 7.8], [-11.0, 3.0, -2.6]], &[1.5, 1.7], 7, h.metal.0, h.metal.1);
        // ---- what it is shut with
        m.joint(PIN, [10.8, MID, -4.6], |m| {
            m.horn(&[[11.4, MID, -4.9], [8.6, MID, -5.9]], &[0.8, 0.7], 5, h.metal.0, h.metal.1.scale(1.1));
            m.horn(&[[11.2, MID, -5.4], [11.5, MID + 0.3, -7.0]], &[0.4, 0.7], 5, h.metal.0, h.metal.1);
        });
        // (two letters. They are for somebody who does not live here any more, and it has said so)
        m.r(9.2, 3.2, 2.8, 5.4, 3.4, 0.3, [0.0, 0.0, 24.0], "paper", hx(0xF0E8D8));
        m.r(8.6, 3.0, 3.4, 5.6, 3.6, 0.3, [0.0, 6.0, 38.0], "label", hx(0xE8DCC4));
    }

    // ------------------------------------------------------------- what it does

    fn rings(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = vec![Beat::of(DIN, 1 + r.below(3) as u8, r.range(0.55, 0.9))];
        if load.soul && !load.awake {
            // it takes more than one, if somebody has been asleep
            v.push(Beat::of(ROUSE, 1 + r.below(2) as u8, r.range(1.0, 1.5)));
            v.push(Beat::of(DIN, 1, r.range(0.4, 0.6)));
        } else if load.fear > 0.55 || r.chance(0.18) {
            v.push(Beat::of(CRACK, r.below(2) as u8, r.range(0.8, 1.3)));
        }
        v.push(Beat::new(WIDE, r.range(0.5, 0.7)));
        let look = Beat::of(SCAN, r.below(4) as u8, r.range(0.9, 1.4));
        let call = Beat::of(CALL, 1 + r.below(3) as u8, r.range(0.8, 1.2));
        if r.chance(0.7) { v.extend([look, call]) } else { v.extend([call, look]) }
        v.push(Beat::new(EASE, r.range(0.5, 0.7)));
        v
    }
    fn shuts(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        // asleep, it is only shut, softly; and afraid, all at once, and then one has to know whether they are still there
        let (soft, quick) = (load.soul && !load.awake, load.fear > 0.5);
        let mut v = if soft { vec![Beat::of(SHUT, 1, r.range(1.5, 2.3))] } else { vec![Beat::of(FROWN, r.below(2) as u8, if quick { 0.4 } else { r.range(0.5, 0.9) }), Beat::new(SHUT, r.range(0.45, 0.7))] };
        v.extend([Beat::new(BOLT, r.range(0.5, 0.7)), Beat::of(DARK, r.below(3) as u8, r.range(1.2, 2.6))]);
        for _ in 0..if soft { 0 } else if quick { 2 } else { r.chance(0.65) as u8 } {
            v.push(Beat::of(PEEP, r.below(4) as u8, r.range(1.2, 2.0)));
            if r.chance(0.4) {
                v.push(Beat::of(DARK, r.below(3) as u8, r.range(0.7, 1.2)));
            }
        }
        v.push(Beat::new(OPEN, r.range(0.9, 1.3)));
        v
    }
    fn feels(b: &Beat) -> Touch {
        match b.what {
            SCAN | CRACK => Touch::Looked,
            SHUT => Touch::Pressed,
            DARK => Touch::Waits,
            OPEN | EASE => Touch::LetGo,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------- how it stands

    /// Where its lids are: how far over the middle the edge of the one is, and of the other.
    fn lids(c: &Cue) -> [f32; 2] {
        let s = c.seats[0];
        let awake = if s.here { s.awake } else { 0.0 };
        let [lo, hi] = [HALF[1], HALF[0]];
        // idle: it looks as tired as they are. Afraid, it is nearly shut; and with nobody in it it hangs
        let fear = s.fear * awake;
        let twitch = { let k = (c.t * 0.19).fract() * 9.0; hump(k.clamp(0.0, 1.0)) + 0.7 * hump(((k - 1.3) / 0.8).clamp(0.0, 1.0)) };
        let half = if s.here {
            [hi - 19.0 * (1.0 - awake) - 11.0 * fear + 9.0 * awake * s.voice.min(1.0) - 21.0 * twitch * awake * (1.0 - 0.6 * fear) + 1.6 * c.sway(0.3, 0.0), lo + 8.0 * (1.0 - awake) + 9.0 * fear - 3.0 * awake * s.voice.min(1.0) + 0.8 * c.sway(0.3, 0.4)]
        } else {
            [7.0 + 1.6 * c.sway(0.12, 0.0), -50.0]
        };
        let (wide, shut) = ([84.0, -51.0], [-5.0, -3.0]);
        let mix = |a: [f32; 2], b: [f32; 2], k: f32| [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
        let b = c.beat;
        match b.what {
            DIN => { let j = (c.since() * 31.0).sin() * hump(c.k); [half[0] + 9.0 * j, half[1] - 5.0 * j] }
            // up, and down again. And up
            ROUSE => { let n = b.arg.max(1) as f32; let k = hump((c.k * n).fract()) * (0.5 + 0.5 * c.k); mix(half, [half[0] + 26.0, half[1] - 3.0], k) }
            CRACK => mix(half, [9.0 + 2.0 * (c.since() * 9.0).sin(), -7.0], c.over(0.0, 0.25, 0.86, 1.0)),
            WIDE => mix(half, wide, flung(c.k / 0.6)),
            SCAN => mix(wide, [60.0, -50.0], c.from(0.2, 0.7)),
            CALL => [66.0 - 5.0 * c.k, -51.0 + 2.0 * c.k],
            EASE => mix([61.0, -49.0], half, c.from(0.0, 0.9)),
            FROWN => mix(half, [22.0, -24.0], c.from(0.1, 0.7)),
            SHUT if b.arg == 0 => mix([22.0, -24.0], shut, slam(c.k / 0.5)),
            // (and once it has to be done again)
            SHUT => mix(half, shut, c.over(0.0, 0.42, 9.0, 10.0) * 0.7 - 0.16 * c.over(0.40, 0.52, 0.52, 0.64) + 0.3 * c.from(0.5, 0.96)),
            BOLT => shut,
            // something moves behind them
            DARK => { let j = 1.6 * (c.since() * 5.0).sin() * c.over(0.2, 0.4, 0.7, 0.9); [shut[0] + j, shut[1] + j] }
            PEEP => { let k = c.over(0.06, 0.24, 0.82, 0.96); if b.arg & 1 == 0 { mix(shut, [13.0, -4.0], k) } else { mix(shut, [-2.0, -17.0], k) } }
            OPEN => mix(shut, half, c.from(0.24, 0.96)),
            _ => half,
        }
    }

    fn pose(c: &Cue, j: &mut Joints) {
        let (b, s) = (c.beat, c.seats[0]);
        let awake = if s.here { s.awake } else { 0.0 };
        let breath = c.sway(0.5, 0.0);
        let [yaw, pitch] = heeds(c, SEAT + Vec3::Y * 6.0);
        // ---- the lids
        let [hi, lo] = lids(c);
        j.turn(LID, Vec3::X, hi - HALF[0]).turn(FOLD, Vec3::X, (hi - HALF[0]) * 0.55).turn(UNDER, Vec3::X, lo - HALF[1]).turn(UNDER2, Vec3::X, (lo - HALF[1]) * 0.5);
        // (whatever they do, the lashes are a little behind)
        let late = 7.0 * c.sway(0.9, 0.1) * if matches!(b.what, DIN | WIDE | SHUT) { 1.0 } else { 0.25 };
        for i in 0..LASHES[0] {
            // shut, they go in between those of the other side
            let mesh = 26.0 * (1.0 - ((hi - lo) / 24.0).clamp(0.0, 1.0));
            j.turn(LASH + i as u8, Vec3::X, late + 3.0 * c.sway(0.21, 0.14 * i as f32) - mesh);
        }
        for i in 0..LASHES[1] {
            j.turn(BELOW + i as u8, Vec3::X, -late * 0.6 + 2.0 * c.sway(0.19, 0.2 * i as f32));
        }
        // ---- the brow says what it thinks of it
        let (up, tilt) = match b.what {
            DIN => (0.7 * hump(c.k), 0.0),
            WIDE => (1.9 * flung(c.k / 0.6), 0.0),
            SCAN => (1.9 - 1.0 * c.from(0.2, 0.6), 5.0 * c.from(0.2, 0.6) * if b.arg & 1 == 0 { 1.0 } else { -1.0 }),
            CALL => (0.9, 0.0),
            EASE => (0.9 * (1.0 - c.k), 0.0),
            FROWN => (-1.7 * c.from(0.0, 0.6), 0.0),
            SHUT if b.arg > 0 => (-1.7 * c.from(0.3, 1.0), 0.0),
            SHUT | BOLT | DARK => (-1.7, 0.0),
            PEEP => (-1.7 + 1.3 * c.over(0.06, 0.24, 0.82, 0.96), 4.0 * hump(c.k)),
            OPEN => (-1.7 * (1.0 - c.from(0.2, 0.9)), 0.0),
            _ => (0.35 * awake * s.voice.min(1.0) - 0.7 * s.fear * awake + 0.12 * breath - if s.here { 0.5 * (1.0 - awake) } else { 0.9 }, 2.0 * awake * c.sway(0.07, 0.3)),
        };
        j.slide(BROW, Vec3::Y * up).turn(BROW, Vec3::Z, tilt);

        // ---- whoever is in it. It carries them to the front when somebody comes, and back again
        let who = [(yaw * 0.85).clamp(-34.0, 34.0) * awake, (pitch * 0.5).clamp(-9.0, 7.0) * awake];
        let side = if b.arg & 2 == 0 { 1.0 } else { -1.0 };
        let mix = |a: f32, b: f32, k: f32| a + (b - a) * k;
        let (fore, y, x) = match b.what {
            DIN => (0.4 * hump(c.k), who[0], who[1] + 3.0 * hump(c.k)),
            ROUSE => (0.0, who[0], who[1] - 5.0 + 4.0 * hump(c.k * 2.0)),
            CRACK => (-0.9 * c.over(0.0, 0.3, 0.8, 1.0), who[0], who[1]),
            WIDE => (2.8 * c.from(0.2, 1.0), who[0], who[1]),
            // from the shoes to the hat, or the other way round
            SCAN => { let k = c.from(0.14, 0.8); (2.8, who[0], if b.arg & 1 == 0 { mix(who[1], -10.0, c.from(0.0, 0.2)) + 18.0 * k * (1.0 - 0.35 * c.from(0.85, 1.0)) } else { mix(who[1], 8.0, c.from(0.0, 0.2)) - 17.0 * k }) }
            // into the house, over the shoulder that they do not have
            CALL => (1.6, mix(who[0], side * 44.0, c.over(0.0, 0.3, 0.75, 1.0)), who[1] + 3.0 * hump(c.k)),
            EASE => (1.6 * (1.0 - c.from(0.0, 0.8)), who[0], who[1]),
            FROWN => (-1.3 * c.k, who[0] * (1.0 - 0.6 * c.k), who[1]),
            SHUT if b.arg > 0 => (-1.3 * c.from(0.0, 0.6), who[0] * (1.0 - 0.6 * c.k), (who[1] - 9.0 * (1.0 - awake)) * (1.0 - c.from(0.0, 0.5))),
            SHUT | BOLT => (-1.3, who[0] * 0.4, 0.0),
            DARK => (-1.3, who[0] * 0.4 + 7.0 * c.sway(0.4, 0.0), -1.0),
            // to one side, to the other
            PEEP => (-1.3 + 0.9 * c.over(0.0, 0.2, 0.85, 1.0), 17.0 * side * c.over(0.2, 0.36, 0.44, 0.56) - 17.0 * side * c.over(0.5, 0.64, 0.74, 0.88), 0.0),
            OPEN => (-1.3 * (1.0 - c.k), who[0] * (0.4 + 0.6 * c.k), who[1] * c.k),
            // (and with nobody on it it is held out)
            _ => if s.here { (0.5 * awake * s.voice.min(1.0) - 0.8 * s.fear * awake, who[0], who[1] - 9.0 * (1.0 - awake)) } else { (3.0, 0.0, 0.0) },
        };
        let shy = 0.5 * (c.now * 29.0).sin() * s.fear * awake;
        // (it goes uphill, so that they come out over the lower one)
        j.slide(COLLAR, Vec3::new(0.0, 0.10 * breath * awake + 0.9 * fore.max(0.0), -fore)).turn(COLLAR, Vec3::Y, y + shy).turn(COLLAR, Vec3::X, x);

        // ---- the bell; and the wire to another, further in
        let ring = match b.what { DIN => 1.0, ROUSE => 0.6 * (1.0 - c.k), CRACK | WIDE => 0.35 * (1.0 - c.k), _ => 0.0 };
        let shake = ring * (c.since() * 26.0).sin();
        j.turn(BELL[0], Vec3::Z, 11.0 * shake + 0.8 * c.sway(0.13, 0.0)).turn(BELL[1], Vec3::Z, -24.0 * ring * (c.since() * 26.0 - 0.9).sin());
        let n = b.arg.max(1) as f32;
        let pull = if c.is(CALL) { hump(((c.k * n).fract() * 1.7).min(1.0)) } else if c.is(DIN) { 0.5 * hump(((c.k * n).fract() * 1.7).min(1.0)) } else { 0.0 };
        j.turn(LEVER, Vec3::Z, -19.0 * pull);
        let press = if c.is(DIN) { hump(((c.k * n).fract() * 1.7).min(1.0)) } else { 0.0 };
        j.slide(BUTTON, Vec3::Z * 1.3 * press);
        // ---- and the bolt. It is on the inside
        let home = match b.what { BOLT => flung((c.k - 0.15) / 0.5), DARK => 1.0, PEEP => 1.0 - c.over(0.0, 0.08, 0.92, 1.0), OPEN => 1.0 - c.from(0.0, 0.2), _ => 0.0 };
        j.slide(PIN, Vec3::new(-2.8, 0.0, -2.6) * home).turn(PIN, Vec3::X, 60.0 * home);
    }

    fn hold(_: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
        (hand == 0).then(|| { let m = j.at(COLLAR); Grip::new(place(m.transform_point3(SEAT), Quat::from_mat3a(&m.matrix3).normalize())) })
    }

    fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            DIN => &[Heard(0.02, "bell", 0.4)],
            ROUSE => &[Heard(0.30, "creak_brass", 0.12)],
            CRACK => &[Heard(0.10, "creak_brass", 0.12)],
            WIDE => &[Heard(0.05, "hatch", 0.2)],
            // (that is two rooms away)
            CALL => &[Heard(0.05, "wire_run", 0.15), Heard(0.35, "bikebell", 0.08), Heard(0.70, "bikebell", 0.05)],
            SHUT => &[Heard(0.46, "clunk", 0.3)],
            BOLT => &[Heard(0.20, "scrape", 0.15), Heard(0.60, "click", 0.3)],
            DARK => &[Heard(0.40, "breath", 0.1)],
            PEEP => &[Heard(0.04, "click", 0.15), Heard(0.12, "creak_brass", 0.1)],
            OPEN => &[Heard(0.05, "click", 0.25), Heard(0.30, "creak_brass", 0.15)],
            _ => &[],
        }
    }

    pub const RIG: Rig = Rig {
        kind: p::DOOR_NICHE,
        draw: door_niche,
        calls: "the eye",
        says: "Letters go in between the lids. Somebody in there sees who has brought them.",
        ways: &[
            Way { calls: "ring", says: "It opens. There is another bell, further in.", plan: rings },
            Way { calls: "shut", says: "One can shut it from outside. It is bolted from inside.", plan: shuts },
        ],
        pose,
        hold,
        fx: no_fx,
        feels,
        heard,
        hum: None,
        places: 1,
        ports: &[],
        solid: &[],
    };
}

// ---------------------------------------------------------------------------------------- the one that tells fortunes

mod fortune {
    use super::*;

    // ---- the beats: somebody has paid
    const TAKE: u8 = 1;
    const GULP: u8 = 2;
    const FALL: u8 = 3;
    const WAKE: u8 = 4;
    const DEAL: u8 = 5;
    const CHOOSE: u8 = 6;
    const TURN: u8 = 7;
    const DREAD: u8 = 8;
    const BACK: u8 = 9;
    const SLIP: u8 = 10;
    const GATHER: u8 = 11;
    // ---- it is not a good one
    const SPREAD: u8 = 12;
    const COVER: u8 = 13;
    const HUSH: u8 = 14;
    const STICK: u8 = 15;
    const MOUTH: u8 = 16;
    const AWAY: u8 = 17;
    // ---- and it bows
    const ARMS: u8 = 18;
    const BOW: u8 = 19;
    const HEART: u8 = 20;
    const HOME: u8 = 21;
    // ---- and first they are woken; or it has to hold its own hand for a moment
    const NUDGE: u8 = 22;
    const WRING: u8 = 23;

    // ---- the joints
    const COLLAR: u8 = 1;
    const ARM: [[u8; 3]; 2] = [[2, 3, 4], [5, 6, 7]];
    const FINGERS: [u8; 2] = [8, 18];
    const CARD: u8 = 28;
    const COIN: u8 = 31;
    const PAPER: u8 = 32;
    const CURTAIN: [u8; 2] = [33, 34];
    const JAW: u8 = 35;
    const RIB: u8 = 36;
    const BULB: u8 = 40;
    const BELL: u8 = 45;

    const SEAT: Vec3 = Vec3::new(0.0, 33.0, 0.6);
    const SHOULDER: Vec3 = Vec3::new(6.8, 31.5, -0.6);
    const LONG: f32 = 4.7;
    /// The pack, under the fingers of its left hand.
    const PACK: Vec3 = Vec3::new(-7.4, 30.8, -9.6);
    /// The face over all of it.
    const MOON: Vec3 = Vec3::new(0.0, 62.6, -8.4);
    const MOUTH_AT: Vec3 = Vec3::new(0.0, 60.0, -11.0);
    const SLOT: Vec3 = Vec3::new(5.0, 27.4, -12.4);
    const BELL_AT: Vec3 = Vec3::new(-7.6, 12.2, -7.2);
    const COIN_AT: Vec3 = Vec3::new(-5.0, 5.4, -7.0);

    /// Where the three of them are laid.
    fn spot(i: usize) -> Vec3 {
        Vec3::new(-3.2 + 3.4 * i as f32, 30.4, -9.0)
    }
    /// Its ribs, one under the other, and each goes down to the other side: both ends of what rolls on it.
    fn ramp(k: usize) -> [Vec3; 2] {
        let (q, y) = (if k % 2 == 0 { -1.0 } else { 1.0 }, 22.0 - 4.3 * k as f32);
        [Vec3::new(8.2 * q, y, -7.2), Vec3::new(-6.2 * q, y - 2.1, -7.2)]
    }
    /// What the coin goes through: how far through it, and where it is then.
    const PIPE: [Vec3; 5] = [Vec3::new(-1.0, 56.2, -12.7), Vec3::new(-10.4, 56.2, -12.7), Vec3::new(-12.5, 54.0, -11.6), Vec3::new(-12.5, 30.0, -11.2), Vec3::new(-10.2, 26.6, -8.4)];

    /// Its hands, as they lie there: on the cloth, before it, and the one on the pack.
    fn palm(i: usize) -> Palm {
        let q = LR[i];
        Palm::new(FINGERS[i], Vec3::new(q * 8.0, if i == 0 { 32.1 } else { 31.4 }, -5.8), Vec3::new(-q * 0.30, -0.06, -0.95), Vec3::NEG_Y, i == 1, 0.42)
    }
    /// Cloth that hangs in folds between two lines: so many, so deep.
    fn folds(m: &mut M, at: impl Fn(f32) -> Vec3, high: impl Fn(usize) -> f32, n: usize, deep: Vec3, both_sides: bool, (t, c): Paint) {
        for i in 0..n {
            let (a, b) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
            let d = |i: usize| deep * if i % 2 == 0 { 0.5 } else { -0.5 };
            let v = [a + d(i), a + d(i) - Vec3::Y * high(i), b + d(i + 1) - Vec3::Y * high(i + 1), b + d(i + 1)];
            let mid = (v[0] + v[2]) * 0.5;
            let from = mid + deep.normalize_or(Vec3::Z) * -20.0;
            let front = out(v, from);
            m.faces(mid, (v[2] - v[0]).abs() * 0.5, Quat::IDENTITY, t, c.scale(if i % 2 == 0 { 1.0 } else { 0.84 }), [front]);
            if both_sides {
                let q = front.0;
                m.faces(mid, (v[2] - v[0]).abs() * 0.5, Quat::IDENTITY, t, c.scale(0.7), [([q[3], q[2], q[1], q[0]].map(|p| p - deep.normalize_or(Vec3::Z) * 0.05), 0.0)]);
            }
        }
    }

    pub fn fortune_box(m: &mut M, s: &Look, f: f32) {
        let h = House::of(s);
        let on = f > 0.5 || f == GOING;
        let dye = s.one(702, &[hx(0x7A2438), hx(0x2C3C78), hx(0x4A2E6A)]);
        let (velvet, wood) = (("velvet", dye.mix(W, 0.10)), if h.kuro { h.wood } else { ("red_lacquer", dye.mix(W, 0.30)) });
        let ivory = ("bio_bone", IVORY);
        let glass = |m: &mut M, f: &dyn Fn(&mut M)| { let from = m.q.len(); f(m); polished(m, from); };
        // ---- what it stands on, and a chest with a window in it
        m.t(0.0, 1.0, 0.4, 26.6, 2.2, 23.4, h.foot.0, h.foot.1);
        for (x, z) in [(-11.4f32, -10.0f32), (11.4, -10.0), (-11.4, 10.0), (11.4, 10.0)] {
            thorn(m, Vec3::new(x, 2.6, z), Vec3::new(x * 1.12, 0.7, z * 1.16), [3.4, 3.4], [2.0, 2.0], Vec3::X, h.bone);
        }
        for q in LR {
            m.t(q * 12.7, 3.2, 0.8, 1.4, 26.0, 22.4, wood.0, wood.1);
            m.t(q * 11.3, 3.2, -11.2, 4.0, 25.8, 2.0, wood.0, wood.1);
            pipe(m, &[(3.0f32, -12.0f32), (8.0, -12.6), (20.0, -12.6), (28.8, -12.0)].map(|(y, z)| Vec3::new(q * 11.5, y, z)), &[1.8, 0.9, 0.9, 1.7], 5, h.bone);
        }
        for (y, d) in [(3.2f32, 3.4f32), (25.8, 3.2)] {
            m.t(0.0, y, -11.2, 19.0, d, 2.0, wood.0, wood.1);
        }
        m.t(0.0, 3.2, 11.8, 24.0, 52.0, 0.8, wood.0, wood.1);
        m.t(0.0, 3.2, -2.4, 24.0, 25.8, 0.6, "cast_black", hx(0xA098A8));
        for y in [15.6f32, 5.4] {
            m.decal([[3.0, y + 10.2, -2.9], [3.0, y, -2.9], [-3.0, y, -2.9], [-3.0, y + 10.2, -2.9]], "bio_spine", hx(0xD0C8C0));
        }
        for k in 0..4 {
            let [a, b] = ramp(k);
            let mid = (a + b) * 0.5;
            m.joint(RIB + k as u8, mid.into(), |m| pipe(m, &[a + Vec3::new(a.x * 0.08, 0.5, 4.8), a, a.lerp(b, 0.34) - Vec3::Z * 0.6, a.lerp(b, 0.7) - Vec3::Z * 0.6, b, b + Vec3::new(b.x * 0.30, -0.6, 4.8)], &[0.7, 0.75, 0.85, 0.8, 0.7, 0.55], 4, ivory));
        }
        m.joint(BELL, BELL_AT.into(), |m| {
            let o = BELL_AT;
            pipe(m, &[o + Vec3::new(0.2, 0.6, 4.2), o + Vec3::Y * 0.8, o - Vec3::Y * 0.4], &[0.3], 3, h.metal);
            m.lathe(o.into(), [0.0, 1.0, 0.0], &[[1.9, -3.0], [1.3, -1.6], [1.0, -0.8], [0.0, -0.3]], 7, h.metal.0, h.metal.1.scale(1.1));
        });
        // (what has been asked of it so far)
        let oval = |m: &mut M, rows: &[[f32; 3]], o: Vec3, n: usize, (t, c): Paint| {
            let ring = |k: usize, [x, y, z]: [f32; 3]| { let (s, c) = (k as f32 * TAU / n as f32).sin_cos(); o + Vec3::new(s * x, y, c * z) };
            let below = o + Vec3::Y * (rows[0][1] - 4.0);
            let v: Vec<_> = rows.windows(2).flat_map(|w| (0..n).map(move |k| (w[0], w[1], k))).map(|(a, b, k)| out([ring(k, b), ring(k, a), ring(k + 1, a), ring(k + 1, b)], below)).collect();
            let (low, high) = (rows[0][1], rows[rows.len() - 1][1]);
            m.faces(o + Vec3::Y * (low + high) * 0.5, Vec3::new(rows[0][0], (high - low) * 0.5, rows[0][2]), Quat::IDENTITY, t, c, v);
        };
        oval(m, &[[8.9, 6.2, 3.4], [6.0, 7.7, 2.7], [0.0, 8.5, 0.0]], Vec3::new(0.0, 0.0, -6.7), 8, ("coin", W));
        // (what it says of itself, on the sides of it)
        for (q, t) in LR.into_iter().zip(if h.kuro { ["ad_eye", "ad_lotus"] } else { ["bill_show", "playbill"] }) {
            let x = q * 13.45;
            let v = [[x, 23.0, -6.0 * q], [x, 9.4, -6.0 * q], [x, 9.4, 5.6 * q], [x, 23.0, 5.6 * q]];
            m.decal(if q < 0.0 { [v[3], v[2], v[1], v[0]].map(|[x, y, z]| [x, y, -z]) } else { [v[0], v[1], v[2], v[3]] }, t, hx(0xE8E0D8));
        }
        // (a question. Somebody has written it down, and folded it up, and gone home)
        m.r(9.0, 8.2, -12.4, 2.6, 3.4, 0.3, [0.0, 0.0, 14.0], "paper", hx(0xF4ECD8));
        // ---- the stage: a cloth, a pack of cards, curtains
        m.t(0.0, 29.0, -7.4, 23.8, 1.2, 10.6, velvet.0, velvet.1);
        m.t(0.0, 29.0, 4.6, 24.0, 1.0, 13.6, wood.0, wood.1.scale(0.7));
        m.b(0.0, 28.7, -12.9, 26.6, 0.8, 0.8, h.metal.0);
        m.t(PACK.x, 30.2, PACK.z, 2.8, 0.7, 4.0, "ceramic", hx(0xE8DCC4));
        m.decal([[1.4f32, 2.0f32], [1.4, -2.0], [-1.4, -2.0], [-1.4, 2.0]].map(|[x, z]| [PACK.x + x, 30.93, PACK.z + z]), "medallion", W);
        folds(m, |k| Vec3::new(11.6 - 23.2 * k, 55.2, 10.4), |_| 25.0, 9, Vec3::NEG_Z * 1.2, false, velvet);
        for q in LR {
            folds(m, |k| Vec3::new(q * 11.8, 55.2, 10.6 - 15.6 * k), |_| 25.0, 6, Vec3::X * -q * 1.0, false, (velvet.0, velvet.1.scale(0.86)));
        }
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(CURTAIN[i], [q * 11.6, 42.0, -11.8], |m| folds(m, |k| Vec3::new(q * (11.6 - 2.2 * k), 55.0, -11.8), |i| 24.6 - 0.4 * (i % 2) as f32, 5, Vec3::NEG_Z * 0.7, true, velvet));
        }
        let hem = [2.4f32, 3.4, 2.2, 3.0, 2.0, 2.0, 3.0, 2.2, 3.4];
        folds(m, |k| Vec3::new(11.6 - 23.2 * k, 55.6, -11.5), |i| hem[i.min(8)] + 0.4, 8, Vec3::NEG_Z * 0.6, true, (velvet.0, velvet.1.scale(1.2)));
        // ---- one post is what one would think, and the other is its throat
        pipe(m, &[(28.8f32, 1.7f32), (31.0, 1.0), (36.0, 1.3), (43.0, 0.8), (49.0, 1.3), (53.0, 1.0), (55.6, 1.8)].map(|(y, _)| Vec3::new(12.5, y, -11.2)), &[1.7, 1.0, 1.3, 0.8, 1.3, 1.0, 1.8], 5, h.bone);
        glass(m, &|m| pipe(m, &[&[Vec3::new(-0.2, 56.2, -10.8)], &PIPE[..]].concat(), &[1.35], 5, ("glass", W)));
        for (a, d) in [(Vec3::new(-2.6, 56.2, -12.7), Vec3::X), (PIPE[1], Vec3::X), (Vec3::new(-12.5, 52.4, -11.6), Vec3::Y), (Vec3::new(-12.5, 41.6, -11.4), Vec3::Y), (Vec3::new(-12.5, 30.6, -11.2), Vec3::Y)] {
            pipe(m, &[a - d * 0.5, a + d * 0.5], &[1.6], 5, h.metal);
        }
        // ---- the roof, and lamps along the front of it
        m.t(0.0, 55.2, 0.4, 27.2, 1.9, 23.6, wood.0, wood.1);
        thorn(m, Vec3::new(0.0, 57.0, 0.8), Vec3::new(0.0, 61.6, 1.6), [24.6, 20.6], [13.0, 11.0], Vec3::X, (wood.0, wood.1.scale(0.9)));
        if on { m.glow(0.0, 54.7, -8.4, 12.0, 0.6, 2.0, "lamp_warm", h.light) } else { m.t(0.0, 54.7, -8.4, 12.0, 0.6, 2.0, "glass_dark", W) }
        for i in 0..5 {
            // (the middle one is over the brow of it)
            let o = [Vec3::new(-10.8, 57.9, -10.4), Vec3::new(-7.0, 57.9, -10.4), Vec3::new(0.0, 71.0, -7.0), Vec3::new(7.0, 57.9, -10.4), Vec3::new(10.8, 57.9, -10.4)][i];
            m.t(o.x, o.y - 0.9, o.z, 1.5, 0.6, 1.5, h.metal.0, h.metal.1);
            m.t(o.x, o.y - 0.5, o.z, 1.0, 1.3, 1.0, "glass_dark", W);
            m.joint(BULB + i as u8, o.into(), |m| {
                m.glow = on;
                thorn(m, o - Vec3::Y * 0.5, o + Vec3::Y * 1.4, [1.1, 1.1], [1.7, 1.7], Vec3::X, if on { ("lamp_warm", if h.kuro { h.light } else { hx(0xFFE0A0) }) } else { ("glass_dark", W) });
                m.glow = false;
            });
        }
        // ---- the moon. It has its eyes shut, and is not anybody
        let pale = if s.tier >= 3 { ("porcelain", hx(0xF4ECE0)) } else { ("ceramic", hx(0xD8CCB4)) };
        m.lathe([0.0, MOON.y, -6.4], [0.0, 0.0, -1.0], &[[5.9, 0.0], [5.5, 1.0], [0.0, 1.0]], 10, h.metal.0, h.metal.1.scale(0.8));
        for i in 0..9 {
            let (sn, cs) = (-22.0 + 28.0 * i as f32).to_radians().sin_cos();
            let d = Vec3::new(cs, sn, 0.0);
            let o = Vec3::new(0.0, MOON.y, -6.8);
            thorn(m, o + d * 5.0, o + d * if i % 2 == 0 { 8.6 } else { 7.4 }, [1.9, 0.8], [0.25, 0.25], Vec3::new(-sn, cs, 0.0), h.metal);
        }
        let at = |q: f32, x: f32, y: f32, z: f32| MOON + Vec3::new(q * x, y, z) * 1.22;
        let relief = |m: &mut M, rows: &[[[f32; 3]; 3]], mid: Vec3, c: Paint| {
            for q in LR {
                let v: Vec<_> = rows.windows(2).flat_map(|w| (0..2).map(move |i| [w[0][i], w[1][i], w[1][i + 1], w[0][i + 1]])).map(|p| out(p.map(|[x, y, z]| at(q, x, y, z)), mid)).collect();
                m.faces(mid - Vec3::Z * 4.0, Vec3::new(4.6, 5.4, 2.8), Quat::IDENTITY, c.0, c.1.scale(if q > 0.0 { 1.0 } else { 0.95 }), v);
            }
        };
        relief(m, &[[[0.0, 4.6, -0.6], [1.7, 4.2, -0.5], [2.8, 3.2, 0.6]], [[0.0, 2.0, -1.9], [1.9, 2.0, -1.8], [3.8, 1.6, 0.0]], [[0.0, 1.2, -1.7], [1.8, 1.3, -1.2], [3.9, 0.7, 0.1]], [[0.0, -0.5, -3.0], [1.1, 0.4, -1.7], [3.7, -0.6, 0.0]], [[0.0, -1.1, -2.1], [1.4, -1.3, -1.7], [3.1, -1.7, 0.0]], [[0.0, -1.8, -2.1], [1.2, -1.8, -1.6], [2.9, -1.9, 0.0]]], MOON + Vec3::Z * 3.0, pale);
        for q in LR {
            // (lids)
            m.film([at(q, 0.9, 0.92, -1.62), at(q, 1.7, 0.42, -1.66), at(q, 1.8, 0.30, -1.60), at(q, 0.9, 0.80, -1.60)].map(|p| p.into()), "cast_black", hx(0x504048));
            m.film([at(q, 1.7, 0.42, -1.66), at(q, 2.7, 0.62, -1.02), at(q, 2.7, 0.50, -1.00), at(q, 1.8, 0.30, -1.60)].map(|p| p.into()), "cast_black", hx(0x504048));
        }
        m.film([at(1.0, 2.6, -1.4, 0.0), at(1.0, 1.7, -4.0, 0.0), at(-1.0, 1.7, -4.0, 0.0), at(-1.0, 2.6, -1.4, 0.0)].map(|p| p.into()), "cast_black", hx(0x606060));
        m.joint(JAW, at(1.0, 0.0, -1.0, 0.6).into(), |m| {
            relief(m, &[[[0.0, -1.8, -1.9], [1.1, -1.8, -1.5], [2.7, -1.9, 0.0]], [[0.0, -2.4, -2.2], [1.2, -2.4, -1.7], [2.7, -2.7, -0.1]], [[0.0, -3.9, -2.0], [1.1, -3.7, -1.4], [2.1, -3.5, 0.0]], [[0.0, -4.4, 0.0], [1.0, -4.2, 0.2], [1.8, -3.8, 0.4]]], MOON + Vec3::Z * 3.0, pale);
            let o = at(1.0, 0.0, -2.35, 0.0);
            thorn(m, o + Vec3::Z * 0.8, o - Vec3::Z * 1.7, [2.0, 0.6], [1.5, 0.4], Vec3::X, ("bio_flesh", hx(0xB07878)));
        });
        // ---- whoever knows it, in a mantle; and the collar
        oval(m, &[[9.6, 30.1, 5.4], [8.7, 31.8, 4.6], [4.6, 32.7, 3.6]], Vec3::Z, 10, ("velvet", dye.scale(0.72)));
        m.joint(COLLAR, [0.0, 30.6, 1.0], |m| m.lathe([0.0, 0.0, SEAT.z], [0.0, 1.0, 0.0], &[[4.9, 31.9], [4.7, 32.3], [3.4, 32.4], [3.3, 32.7], [0.0, 32.7]], 9, h.metal.0, h.metal.1));
        for (i, q) in LR.into_iter().enumerate() {
            let (p, o) = (palm(i), side(SHOULDER, q));
            let (w, e) = (p.o, elbow(o, p.o, side(OUT, q), LONG));
            m.joint(ARM[i][0], o.into(), |m| {
                pipe(m, &[o - (e - o) * 0.1, o.lerp(e, 0.4), e], &[1.3, 1.5, 1.4], 5, (velvet.0, velvet.1.scale(0.8)));
                m.joint(ARM[i][1], e.into(), |m| {
                    pipe(m, &[-0.2f32, 0.1, 0.5, 0.86].map(|k| e.lerp(w, k)), &[0.9, 1.4, 1.5, 2.0], 5, (velvet.0, velvet.1.scale(0.9)));
                    pipe(m, &[e.lerp(w, 0.7), e.lerp(w, 1.06)], &[1.3, 1.75], 6, ("cloth", hx(0xF0E8DC)));
                    m.joint(ARM[i][2], w.into(), |m| p.draw(m, pale, (pale.0, pale.1.scale(0.86))));
                });
            });
        }
        // ---- three cards, a coin, a slip of paper
        for (i, t) in ["art_sea", "spider_lily", "sunflower"].into_iter().enumerate() {
            let o = spot(i);
            let up = |y: f32| [[-1.3f32, 1.95f32], [-1.3, -1.95], [1.3, -1.95], [1.3, 1.95]].map(|[x, z]| [o.x + x, o.y + y, o.z + z]);
            m.joint(CARD + i as u8, o.into(), |m| {
                // (laid with their backs up. From here they are the right way round when they have been turned)
                let [a, b, c, d] = up(0.06);
                m.decal([a, b, c, d], "medallion", W);
                let [a, b, c, d] = up(-0.03);
                m.decal([d, c, b, a], "ceramic", hx(0xF4ECD8));
                let [a, b, c, d] = up(-0.08);
                m.decal([b, a, d, c], t, W);
            });
        }
        m.joint(COIN, COIN_AT.into(), |m| m.horn(&[(COIN_AT - Vec3::Z * 0.2).into(), (COIN_AT + Vec3::Z * 0.2).into()], &[1.05], 7, "gold", W));
        m.t(SLOT.x, SLOT.y - 0.6, SLOT.z - 0.1, 4.6, 1.2, 0.7, h.metal.0, h.metal.1);
        m.joint(PAPER, SLOT.into(), |m| {
            let p = |x: f32, z: f32| [SLOT.x + x, SLOT.y, SLOT.z + z];
            m.decal([p(1.6, 6.8), p(1.6, 0.6), p(-1.6, 0.6), p(-1.6, 6.8)], "bill_order", W);
            m.decal([p(-1.6, 6.8), p(-1.6, 0.6), p(1.6, 0.6), p(1.6, 6.8)], "ceramic", hx(0xE8DCC4));
        });
    }
    /// Which way its elbows are, on the right of it.
    const OUT: Vec3 = Vec3::new(0.95, -0.25, 0.2);

    // ------------------------------------------------------------- what it does

    fn play(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = vec![Beat::new(TAKE, r.range(1.3, 1.7)), Beat::new(GULP, r.range(1.0, 1.3)), Beat::new(FALL, r.range(2.2, 2.8)), Beat::of(WAKE, r.below(2) as u8, r.range(0.9, 1.2))];
        if load.soul && !load.awake {
            v.push(Beat::of(NUDGE, 2 + r.below(2) as u8, r.range(1.3, 1.8)));
        }
        v.extend((0..3).map(|i| Beat::of(DEAL, i, 0.8)));
        let good = if r.chance(0.5) { 0 } else { 2 };
        // (with nobody in there they are only cards)
        if load.soul {
            v.push(Beat::of(CHOOSE, 1, r.range(1.1, 1.6)));
            if load.fear > 0.5 || r.chance(0.72) {
                // that one. No. It is laid back as if nobody had seen it
                v.extend([Beat::of(TURN, 1, 0.8), Beat::of(DREAD, 1, r.range(1.1, 1.8)), Beat::of(BACK, 1, 0.8)]);
                if load.fear > 0.5 {
                    v.push(Beat::of(WRING, 3, r.range(1.0, 1.5)));
                }
            }
        }
        v.extend([Beat::of(TURN, good, 0.8), Beat::of(SLIP, good, r.range(1.6, 2.1)), Beat::of(GATHER, good, r.range(1.3, 1.6))]);
        v
    }
    fn bad(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = if load.soul && !load.awake { vec![Beat::of(NUDGE, 2 + r.below(2) as u8, r.range(1.2, 1.7))] } else { vec![] };
        v.extend([Beat::new(SPREAD, r.range(1.0, 1.4)), Beat::of(CHOOSE, 1, r.range(1.0, 1.4)), Beat::of(TURN, 1, 0.9), Beat::of(COVER, 1, 0.6), Beat::of(HUSH, 1 | (r.below(2) as u8) << 2, r.range(1.6, 2.4))]);
        let (a, b) = (Beat::of(STICK, 1, r.range(1.5, 2.0)), Beat::of(MOUTH, 1, r.range(1.6, 2.2)));
        match r.below(3) { 0 => v.extend([a, b]), 1 => v.extend([b, a]), _ => v.push(b) }
        v.push(Beat::of(AWAY, 1, r.range(1.5, 2.0)));
        v.push(Beat::new(HOME, r.range(0.8, 1.1)));
        v
    }
    fn bows(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if load.sort != Sort::Head {
            return vec![];
        }
        let mut v = vec![Beat::new(ARMS, r.range(0.9, 1.2)), Beat::of(BOW, r.below(3) as u8, r.range(1.7, 2.3))];
        if r.chance(0.4) {
            v.push(Beat::of(BOW, r.below(3) as u8, r.range(1.4, 1.9)));
        }
        v.extend([Beat::of(HEART, r.below(2) as u8, r.range(1.1, 1.7)), Beat::new(HOME, r.range(0.8, 1.1))]);
        v
    }
    fn feels(b: &Beat) -> Touch {
        match b.what {
            WAKE => Touch::Carried,
            DREAD | HUSH => Touch::Waits,
            MOUTH | NUDGE => Touch::Held,
            HOME | GATHER => Touch::LetGo,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------- how it stands

    fn rest(c: &Cue, i: usize) -> Hand {
        let (p, s, q) = (palm(i), c.seats[0], LR[i]);
        let still = Hand { at: p.o, turn: Quat::IDENTITY, curl: 16.0, fan: 4.0, thumb: 6.0, point: 0.0, elbow: side(OUT, q) };
        if c.beat.what != IDLE {
            return still;
        }
        if !s.here {
            // open, and there is nothing in them
            return Hand { curl: 20.0, ..p.laid(p.o - Vec3::Y * 0.4, Vec3::new(-q * 0.34, 0.10, -0.93), Vec3::new(-q * 0.1, 1.0, 0.1), 20.0) }.bent(still.elbow);
        }
        let fear = ease(((s.fear * s.awake - 0.35) / 0.35).clamp(0.0, 1.0));
        Hand { curl: still.curl - 6.0 * (1.0 - s.awake), ..still }.to(wrung(i), fear)
    }
    /// Frightened, the one holds the other.
    fn wrung(i: usize) -> Hand {
        let p = palm(i);
        if i == 0 { p.laid(Vec3::new(-4.2, 31.6, -7.4), Vec3::new(0.94, 0.04, -0.34), Vec3::new(0.0, -1.0, -0.2), 46.0) } else { p.laid(Vec3::new(3.8, 32.6, -8.2), Vec3::new(-0.97, -0.10, -0.2), Vec3::new(0.1, -1.0, 0.0), 50.0) }.bent(side(OUT, LR[i]))
    }
    /// Its finger and its thumb at something on the cloth.
    fn takes(i: usize, at: Vec3, curl: f32) -> Hand {
        let q = LR[i];
        // (the further it is on the other side, the more it comes from its own)
        let over = ((-q * at.x + 2.0) / 8.0).clamp(0.0, 1.0);
        palm(i).takes(at + Vec3::Y * 0.3, Vec3::new(-q * (0.36 + 0.50 * over), -0.42, -0.80 + 0.40 * over), Vec3::new(-q * 0.1, -0.80, 0.5), curl).bent(side(OUT, q)).thumbed(12.0)
    }
    /// The palm of it over something, so high.
    fn over(i: usize, at: Vec3, high: f32) -> Hand {
        let (q, f) = (LR[i], Vec3::new(-LR[i] * 0.72, -0.05, -0.68));
        Hand { fan: 7.0, ..palm(i).laid(at + Vec3::Y * (high + 0.8) - f.normalize() * 3.2, f, Vec3::NEG_Y, 8.0) }.bent(side(OUT, q))
    }
    /// Held up on both sides, and open; and on the breast; and before the mouth of whoever it is.
    fn aside(i: usize, k: f32) -> Hand {
        let q = LR[i];
        Hand { fan: 8.0, thumb: -8.0, ..palm(i).laid(Vec3::new(q * (7.6 + 1.4 * k), 33.2 + 1.8 * k, -7.2), Vec3::new(q * 0.46, 0.66, -0.60), Vec3::new(-q * 0.30, 0.50, -0.80), 8.0) }.bent(Vec3::new(q * 0.8, -0.6, 0.2))
    }
    fn breast(i: usize) -> Hand {
        let q = LR[i];
        palm(i).laid(Vec3::new(q * 4.6, 31.2 + if i == 0 { 0.0 } else { 0.9 }, -5.6 - if i == 0 { 0.0 } else { 0.7 }), Vec3::new(-q * 0.96, 0.24, 0.05), Vec3::new(0.0, 0.1, 1.0), 14.0).bent(Vec3::new(q * 0.9, -0.4, -0.1))
    }
    fn hushed(c: &Cue, i: usize) -> Hand {
        let q = LR[i];
        let shake = 0.10 * (c.now * 21.0).sin();
        palm(i).laid(Vec3::new(q * 4.4 + shake, 35.0, -8.0), Vec3::new(-q * 0.96, 0.24, -0.02), Vec3::new(0.0, 0.0, 1.0), 10.0).bent(Vec3::new(q * 0.9, -0.5, 0.0))
    }
    /// How a card is turned: by its edge, over, and down on the other side. How far over, how high, and where whatever holds that edge is.
    fn turned(k: f32, q: f32) -> (f32, f32, Vec3) {
        let (a, up) = (ease(k) * std::f32::consts::PI, 1.4 * hump(ease(k)));
        (a, up, Vec3::new(q * 1.3 * a.cos(), up * 0.5 + 0.8 * a.sin(), -0.4 * a.sin()))
    }
    /// Which hand turns that one.
    fn hand_of(x: usize) -> usize {
        (x > 0) as usize
    }
    /// Where its hands are when it has done with something.
    fn left(b: &Beat, c: &Cue, i: usize) -> Hand {
        let x = (b.arg & 3).min(2) as usize;
        match b.what {
            DEAL if i == 0 => takes(0, spot(x), 14.0),
            CHOOSE if i == 1 => over(1, spot(x), 1.6),
            TURN if i == hand_of(x) => takes(i, spot(x) - Vec3::X * LR[i] * 1.3, 18.0),
            DREAD if i == 1 => over(1, spot(x), 3.6),
            DREAD => over(0, spot(0) - Vec3::X, 2.6),
            BACK if i == 1 => over(1, spot(x), 0.3),
            COVER | HUSH | STICK => over(i, spot(1), if i == 0 { 0.3 } else { 1.1 }),
            MOUTH if i == 0 => over(0, spot(1), 0.3),
            MOUTH => hushed(c, 1),
            SPREAD if i == 0 => over(0, PACK, 0.8),
            ARMS | BOW => aside(i, 1.0),
            HEART => breast(i),
            WRING => wrung(i),
            _ => rest(&Cue { beat: Beat::new(HOME, 1.0), ..*c }, i),
        }
    }

    /// Where the coin is: in the pipe, and on the ribs, and off them. And which of them it is on.
    fn rolls(c: &Cue) -> (Vec3, f32, f32, usize) {
        if c.is(GULP) {
            // along the front of the roof, round the corner, and then it falls
            let k = ((c.k - 0.12) / 0.88).clamp(0.0, 1.0);
            let p = if k < 0.40 { PIPE[0].lerp(PIPE[1], ease(k / 0.40)) } else if k < 0.52 { PIPE[1].lerp(PIPE[2], (k - 0.40) / 0.12) } else { PIPE[2].lerp(PIPE[3], ((k - 0.52) / 0.48).powi(2)) };
            return (p, 520.0 * k, (c.k > 0.08) as u8 as f32, 9);
        }
        if !c.is(FALL) {
            return (COIN_AT - Vec3::Y * 1.6, 0.0, 0.0, 9);
        }
        let top = Vec3::Y * 1.85;
        let first = 0.10;
        if c.k < first {
            return (PIPE[3].lerp(ramp(0)[0] + top, ease(c.k / first)), 0.0, 1.0, 9);
        }
        let each = 0.205;
        let n = (((c.k - first) / each) as usize).min(4);
        let k = (c.k - first - each * n as f32) / each;
        if n == 4 {
            // against the bell, and in among the others
            let k = (k / 0.4).min(1.0);
            let p = (ramp(3)[1] + top).lerp(COIN_AT, k) + Vec3::Y * 1.4 * hump(k) - Vec3::Y * 1.6 * ease(((k - 0.7) / 0.3).clamp(0.0, 1.0));
            return (p, 260.0 * k, 1.0, 9);
        }
        let ([a, b], roll) = (ramp(n), 0.80);
        let way = if n % 2 == 0 { -1.0 } else { 1.0 };
        if k < roll {
            let k = (k / roll).powf(1.5);
            (a.lerp(b, k) + top + Vec3::Y * 0.5 * hump((k * 5.0).min(1.0)), way * 700.0 * k, 1.0, n)
        } else {
            let k = (k - roll) / (1.0 - roll);
            let to = if n < 3 { ramp(n + 1)[0] } else { ramp(3)[1] - Vec3::X * 0.6 };
            ((b + top).lerp(to + top, k), way * (700.0 + 60.0 * k), 1.0, 9)
        }
    }

    fn pose(c: &Cue, j: &mut Joints) {
        let (b, s) = (c.beat, c.seats[0]);
        let busy = !c.is(IDLE);
        let awake = if s.here { s.awake } else { 0.0 };
        let breath = c.sway(0.5, 0.0);
        let [yaw, pitch] = heeds(c, SEAT + Vec3::Y * 6.0);
        let x = (b.arg & 3).min(2) as usize;
        // ---- the coin, and what it goes through
        let tongue = if c.is(TAKE) { c.over(0.05, 0.26, 0.62, 0.80) } else { 0.0 };
        let gape = tongue + if s.here || busy { 0.0 } else { 0.5 };
        j.slide(JAW, Vec3::new(0.0, -2.5 * gape, -1.9 * tongue)).turn(JAW, Vec3::X, -9.0 * gape);
        let (at, roll, big, on) = rolls(c);
        if c.is(TAKE) {
            let lies = MOUTH_AT + Vec3::new(0.0, -2.1, -1.4);
            let in_ = c.from(0.56, 0.74);
            j.slide(COIN, lies + Vec3::new(0.0, 0.5 * (1.0 - c.from(0.26, 0.40)) + 1.2 * in_, 4.6 * in_) - COIN_AT).turn(COIN, Vec3::X, 90.0 - 8.0 * gape).size(COIN, Vec3::splat(c.from(0.26, 0.36).max(0.001)));
        } else {
            j.slide(COIN, at - COIN_AT).turn(COIN, Vec3::Z, roll).size(COIN, Vec3::splat(big.max(0.001)));
        }
        for k in 0..4 {
            // each of them gives a little, and sounds a little lower
            let hit = if c.is(FALL) { let t = (c.k - 0.10 - 0.205 * k as f32) * b.secs; if t > 0.0 { (-5.0 * t).exp() * (t * 34.0).sin() } else { 0.0 } } else { 0.0 };
            j.turn(RIB + k as u8, Vec3::Z, 3.2 * hit * if k % 2 == 0 { 1.0 } else { -1.0 }).slide(RIB + k as u8, Vec3::Y * (0.12 * breath * awake - 0.25 * (on == k) as u8 as f32));
        }
        let rung = if c.is(FALL) { let t = (c.k - 0.95) * b.secs; if t > 0.0 { (-2.0 * t).exp() * (t * 40.0).sin() } else { 0.0 } } else if c.is(WAKE) { (-2.6 * c.since()).exp() * (c.since() * 40.0).sin() } else { 0.0 };
        j.turn(BELL, Vec3::Z, 17.0 * rung + 0.6 * c.sway(0.15, 0.0));

        // ---- the curtains. They are only shut while it is being swallowed
        let drawn = match b.what { TAKE => 0.10 * c.k, GULP => 0.10 + 0.90 * c.from(0.15, 0.9), FALL => 1.0, WAKE => 1.0 - ease((c.k / 0.62).min(1.0)), BOW => 0.16 * hump(c.k), _ => 0.03 * c.sway(0.05, 0.0) };
        for (i, q) in LR.into_iter().enumerate() {
            j.size(CURTAIN[i], Vec3::new(1.0 + 4.3 * drawn, 1.0, 1.0 + 0.6 * drawn)).turn(CURTAIN[i], Vec3::X, 0.5 * c.sway(0.11, 0.3 * q));
        }
        // ---- the lamps: one after another; and out, when it is not a good one
        for i in 0..5 {
            let n = i as f32;
            let runs = |speed: f32| if (c.now * speed - n * 0.2).rem_euclid(1.0) < 0.62 { 1.0 } else { 0.0 };
            let lit: f32 = match b.what {
                TAKE => if i == 2 { 1.0 } else { runs(0.4) * (1.0 - c.from(0.1, 0.3)) },
                // (over the coin, as long as it goes along under them)
                GULP => if c.k < 0.6 && (n - 2.0 + 2.0 * ((c.k - 0.1) / 0.4).clamp(0.0, 1.0)).abs() < 0.5 { 1.0 } else { 0.0 },
                FALL => if on < 4 && i == on { 1.0 } else { 0.0 },
                WAKE => if c.k < 0.25 { 1.0 } else { runs(2.4) },
                DEAL | CHOOSE | SPREAD => runs(1.1),
                TURN => 1.0,
                DREAD | COVER => if (c.now * 9.0 + n * 1.7).sin() > 0.2 { 1.0 } else { 0.0 },
                HUSH => if c.k * 5.6 < 5.0 - n { 1.0 } else { 0.0 },
                STICK | MOUTH => 0.0,
                AWAY => if c.k > 0.5 + 0.1 * n { 1.0 } else { 0.0 },
                BOW => if (c.k - 0.5).abs() * 9.0 > n { 1.0 } else { 0.0 },
                _ => if awake > 0.5 { runs(0.4) } else if i == 2 { runs(0.15) } else { 0.0 },
            };
            j.size(BULB + i as u8, Vec3::splat(0.25 + 0.85 * lit));
        }

        // ---- whoever is in it
        let eyes = SEAT + Vec3::Y * 6.0;
        let near = c.eye.map_or(0.0, |e| 1.0 - ease((((e - SEAT).length() - 120.0) / 50.0).clamp(0.0, 1.0)));
        // (with nobody there it looks at its cards)
        let who = [yaw * 0.8, pitch * 0.5 - 9.0 * (1.0 - near)];
        let mix = |a: [f32; 2], b: [f32; 2], k: f32| [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
        let card = toward(eyes, spot(x));
        let down = [card[0], card[1].max(-13.0)];
        let ([y, p], lean) = match b.what {
            TAKE => (mix(who, [0.0, 6.0], c.over(0.1, 0.4, 0.7, 1.0)), 0.0),
            GULP | FALL => ([0.0, -15.0], 0.0),
            WAKE => (mix([0.0, -15.0], who, c.from(0.3, 1.0)), 0.8 * hump(c.k)),
            DEAL => (mix(down, who, 0.3), 0.0),
            CHOOSE => (mix([12.0 * (c.k * 9.0).sin() * (1.0 - c.k), -13.0], down, c.from(0.5, 1.0)), 0.0),
            TURN => (down, 0.0),
            // it reads it; and then it looks at whoever it is about
            DREAD => (mix(down, who, c.from(0.52, 0.74)), 0.3),
            BACK => (mix(who, down, c.over(0.0, 0.2, 0.8, 1.0)), 0.0),
            SLIP => (mix(who, [-18.0, -15.0], c.over(0.1, 0.3, 0.5, 0.7)), 0.0),
            COVER => (mix(down, who, c.from(0.5, 1.0)), 0.0),
            HUSH | STICK => ([who[0] + if c.is(HUSH) && b.arg & 4 != 0 { 5.0 * (c.since() * 4.2).sin() * hump(c.k) } else { 0.0 }, who[1]], 0.0),
            MOUTH => ([who[0] * 0.3, 1.0], 0.0),
            AWAY => (mix(who, [16.0, -15.0], c.over(0.0, 0.25, 0.7, 1.0)), 0.0),
            BOW => { let side = [0.0, 24.0, -24.0][(b.arg % 3) as usize]; (mix(who, [side, -21.0], c.over(0.0, 0.40, 0.62, 1.0)), 0.0) }
            HEART => (mix(who, [who[0], -8.0], hump(c.k)), 0.0),
            _ => (who, 0.0),
        };
        let nods = if s.here { -8.0 * (1.0 - awake) + 0.5 * breath } else { 0.0 } + if c.is(NUDGE) { 9.0 * c.over(0.3, 0.6, 0.92, 1.0) } else { 0.0 };
        // (it draws back where there have to be hands under its chin)
        let room = match b.what { DEAL => c.from(0.0, 0.4), SPREAD => c.from(0.0, 0.2), CHOOSE | TURN | DREAD | BACK | COVER | HUSH | STICK => 1.0, SLIP => 1.0 - c.k, MOUTH => 0.4, HEART => 0.7 * hump(c.k), _ => 0.0 };
        j.slide(COLLAR, Vec3::new(0.0, lean + 0.7 * room + if s.here { 0.0 } else { 0.9 }, 1.5 * room)).turn(COLLAR, Vec3::Y, (y * awake).clamp(-46.0, 46.0)).turn(COLLAR, Vec3::X, (p * awake).clamp(-22.0, 8.0) + nods);

        // ---- the cards
        let laid = |i: usize| -> f32 {
            match b.what {
                DEAL => if i < x { 1.0 } else if i == x { c.from(0.34, 0.80) } else { 0.0 },
                // the hand goes over the cloth from right to left, and behind it they are there
                SPREAD => c.over(0.30 + 0.14 * (2 - i) as f32, 0.50 + 0.14 * (2 - i) as f32, 9.0, 10.0),
                CHOOSE | TURN | DREAD | BACK | SLIP | COVER | HUSH | STICK | MOUTH | WRING => 1.0,
                GATHER => 1.0 - c.from(0.10 + 0.14 * i as f32, 0.46 + 0.14 * i as f32),
                AWAY => if i == 1 { 1.0 - c.from(0.14, 0.52) } else { 1.0 - c.from(0.50 + 0.10 * i as f32, 0.72 + 0.10 * i as f32) },
                _ => 0.0,
            }
        };
        let turner = LR[hand_of(x)];
        let (mut held, mut tip) = (None, 0.0);
        for i in 0..3 {
            let k = laid(i);
            let from = PACK + Vec3::Y * 0.05;
            let mut p = from.lerp(spot(i), k) + Vec3::Y * if matches!(b.what, DEAL) { 1.5 } else { 0.35 } * hump(k);
            let mut over = 0.0;
            if i == x {
                let (a, up, edge) = match b.what { TURN => turned(((c.k - 0.32) / 0.50).clamp(0.0, 1.0), turner), BACK => turned(1.0 - ((c.k - 0.26) / 0.46).clamp(0.0, 1.0), turner), DREAD | SLIP | COVER | HUSH | STICK | MOUTH => (std::f32::consts::PI, 0.0, Vec3::ZERO), GATHER | AWAY => (std::f32::consts::PI * ease(k), 1.6 * hump(k), Vec3::ZERO), _ => (0.0, 0.0, Vec3::ZERO) };
                over = a * turner;
                p.y += up;
                if matches!(b.what, TURN | BACK) { held = Some(spot(i) + edge) }
                if b.what == DREAD { tip = 0.25 * (c.now * 19.0).sin() * c.over(0.1, 0.3, 0.7, 0.9) }
            }
            // (those that are in the pack are in the pack)
            let hide = if k < 0.004 { -0.35 } else { 0.0 };
            j.slide(CARD + i as u8, p - spot(i) + Vec3::Y * hide).turn(CARD + i as u8, Vec3::Z, over.to_degrees());
        }

        // ---- the hands
        let beckon = if busy { 0.0 } else { let k = (c.t * 0.10).fract() * 5.0; hump(k.min(1.0)).min(0.7) / 0.7 * near * awake * (1.0 - s.fear) };
        let speaks = if busy { 0.0 } else { awake * s.voice.min(1.0) * (1.0 - ease(((s.fear - 0.35) / 0.35).clamp(0.0, 1.0))) };
        for i in 0..2 {
            let (q, p) = (LR[i], palm(i));
            let was = left(&c.was, c, i);
            let still = rest(c, i);
            let mine = i == hand_of(x);
            let h = match b.what {
                TAKE | GULP | FALL | WAKE => still.by(Vec3::Z * 0.8 * if c.is(WAKE) { 1.0 - c.k } else { 1.0 }),
                DEAL if i == 0 => {
                    let h = was.to(takes(0, PACK, 20.0), c.from(0.0, 0.28)).by(Vec3::Y * 0.9 * hump(c.from(0.0, 0.28)));
                    let k = c.from(0.34, 0.80);
                    let at = PACK.lerp(spot(x), k) + Vec3::Y * 1.5 * hump(k);
                    if c.k < 0.34 { h } else { takes(0, at, 20.0 - 6.0 * c.from(0.82, 1.0)) }
                }
                // (and the other sees to it that they lie straight)
                DEAL => was.to(takes(1, spot(x) + Vec3::new(1.4, 0.0, 0.6), 26.0), c.from(0.62, 0.84)).to(still, if x == 2 { c.from(0.88, 1.0) } else { 0.0 }),
                CHOOSE if i == 1 => {
                    // over one, over another, and over that one
                    let order = [2usize, 0, x];
                    let t = (c.k * 3.0).min(2.999);
                    let n = t as usize;
                    let a = over(1, spot(order[n.min(2)]), 1.6);
                    let from = if n == 0 { was } else { over(1, spot(order[n - 1]), 1.6) };
                    from.to(a, ease((t.fract() / 0.6).min(1.0))).by(Vec3::Y * 0.7 * hump(t.fract() / 0.6))
                }
                TURN | BACK if mine => {
                    let edge = held.unwrap_or(spot(x));
                    let on = takes(i, edge, 30.0);
                    let h = was.to(on, c.from(0.0, 0.26));
                    if c.is(BACK) { h.to(over(i, spot(x), 0.3), c.from(0.76, 0.92)) } else { h }
                }
                DREAD => { let a = left(&b, c, i); let t = 0.16 * (c.now * (17.0 + 3.0 * q)).sin(); was.to(a, c.from(0.0, 0.30)).by(Vec3::new(t, 0.0, 0.0)) }
                SLIP if i == 1 => { let point = Hand { thumb: 20.0, ..p.laid(Vec3::new(6.6, 32.4, -8.6), Vec3::new(-0.20, -0.62, -0.76), Vec3::new(-0.2, -0.76, 0.6), 30.0) }.bent(side(OUT, q)).points(); was.to(point.by(Vec3::Z * -0.5 * hump(c.k * 3.0)), c.from(0.10, 0.36)).to(still, c.from(0.78, 1.0)) }
                SPREAD if i == 0 => {
                    let at = |x: f32| over(0, Vec3::new(x, 30.8, PACK.z), 0.8);
                    was.to(at(PACK.x), c.from(0.0, 0.10)).to(at(1.0), c.from(0.10, 0.38)).to(at(PACK.x), c.from(0.40, 0.92))
                }
                COVER => was.to(over(i, spot(1), 3.4), c.from(0.0, 0.3)).to(over(i, spot(1), if i == 0 { 0.3 } else { 1.1 }), slam((c.k - 0.3) / 0.3)),
                HUSH | STICK => left(&b, c, i).by(Vec3::new(0.06 * (c.now * 23.0).sin(), 0.0, 0.0)),
                MOUTH if i == 1 => was.to(hushed(c, 1), c.from(0.0, 0.34)).by(Vec3::Z * -1.6 * hump(c.from(0.0, 0.34))),
                MOUTH => left(&b, c, 0),
                AWAY if i == 0 => {
                    // with the card under it, back to the pack; and then the others
                    let at = |p: Vec3| over(0, p, 0.35);
                    was.to(at(spot(1)), c.from(0.0, 0.1)).to(at(PACK), c.from(0.14, 0.52)).to(at(PACK + Vec3::Y * 0.4), c.from(0.52, 0.6)).to(still, c.from(0.9, 1.0))
                }
                AWAY => was.to(still, c.from(0.0, 0.3)).by(Vec3::Z * -1.4 * hump(c.from(0.0, 0.3))),
                GATHER if i == 1 => was.to(takes(1, spot(2) + Vec3::X * 1.6, 24.0), c.from(0.0, 0.2)).to(takes(1, spot(0) + Vec3::X * 1.6, 24.0), c.from(0.24, 0.66)).to(still, c.from(0.7, 1.0)),
                GATHER => was.to(over(0, PACK, 1.3), c.from(0.0, 0.16)).to(over(0, PACK, 0.8), c.from(0.72, 0.84)).to(still, c.from(0.86, 1.0)),
                ARMS => was.to(aside(i, 1.0), c.from(0.0, 0.7)),
                BOW => aside(i, 1.0 - 0.5 * hump(c.k)).by(Vec3::new(0.0, -0.8 * hump(c.k), 0.0)),
                HEART => was.to(breast(i), c.from(if i == 0 { 0.0 } else { 0.12 }, 0.6)),
                HOME => was.to(still, c.from(0.0, 0.9)),
                // with two fingers, on one cheek: come
                NUDGE if i == 1 => {
                    let by = hump((((c.k - 0.28) / 0.52).clamp(0.0, 0.999) * b.arg.max(1) as f32).fract());
                    let cheek = p.laid(Vec3::new(8.3 + 0.9 * by, 34.6, -6.2), Vec3::new(-0.30, 0.80, 0.50), Vec3::new(-0.95, -0.30, 0.05), 10.0).bent(Vec3::new(0.9, -0.6, 0.1));
                    was.to(cheek, c.from(0.0, 0.26)).to(still, c.from(0.82, 1.0))
                }
                WRING => was.to(wrung(i), c.from(0.0, 0.4)).by(Vec3::new(0.10 * (c.now * (15.0 + 4.0 * q)).sin(), 0.0, 0.0)),
                IDLE => {
                    // one of them says: come here. And both of them say what is being said
                    let up = Hand { thumb: -4.0, ..p.laid(p.o + Vec3::new(q * 0.2, 1.3, -1.4), Vec3::new(-q * 0.22, 0.42, -0.88), Vec3::new(-q * 0.1, 0.88, 0.42), 14.0) }.bent(still.elbow);
                    let k = ease(if i == 1 { beckon.max(speaks * 0.8) } else { speaks * 0.8 });
                    let roll = Quat::from_axis_angle((still.turn * p.f).normalize_or(Vec3::NEG_Z), k * -q * 2.7);
                    let half = Hand { at: still.at.lerp(up.at, k), turn: (roll * still.turn).normalize(), ..still };
                    half.to(up, k * k).by(Vec3::Y * 0.35 * speaks * (c.now * (2.6 + 0.3 * q)).sin())
                }
                _ => was.to(still, c.from(0.0, 0.5)),
            };
            let stir = |f: usize| match b.what {
                IDLE => 34.0 * beckon * (i == 1 && f < 4) as u8 as f32 * (0.5 - 0.5 * (c.t * 9.0 - f as f32 * 0.35).cos()) + 7.0 * speaks * (c.now * 5.0 + f as f32 * 0.7).sin() + 1.6 * c.sway(0.13, 0.17 * f as f32 + 0.4 * i as f32) + if i == 0 { 5.0 * hump(((c.t * 0.21).fract() * 7.0 - f as f32 * 0.5).clamp(0.0, 1.0)) * awake } else { 0.0 },
                CHOOSE => 5.0 * (c.since() * 7.0 - f as f32 * 0.8).sin(),
                DREAD | HUSH | MOUTH => 2.0 * (c.now * 19.0 + f as f32).sin(),
                _ => 1.0 * c.sway(0.4, 0.2 * f as f32),
            };
            p.put(j, ARM[i], h, stir);
        }

        // ---- and the slip. It comes out like a tongue, and lies at somebody's feet
        let (o, bend, fall, turn) = match b.what {
            SLIP => (c.from(0.22, 0.62), 34.0 * c.from(0.4, 0.8) + 2.0 * (c.since() * 6.0).sin() * c.from(0.5, 0.8), 0.0, 0.0),
            GATHER => { let k = ((c.k - 0.2) / 0.5).clamp(0.0, 1.0); (1.0, 34.0 * (1.0 - k), k * k, k) }
            STICK => (0.62 * c.over(0.05, 0.36, 0.56, 0.72), 14.0 * c.over(0.2, 0.4, 0.5, 0.7) + 1.5 * (c.now * 31.0).sin() * c.over(0.3, 0.36, 0.5, 0.56), 0.0, 0.0),
            _ => (0.0, 0.0, 0.0, 0.0),
        };
        // (somebody has taken it with them)
        let gone = match b.what { SLIP | STICK => 1.0, GATHER => 1.0 - c.from(0.92, 1.0), _ => 0.0 };
        j.slide(PAPER, Vec3::new(1.6 * (turn * 5.0).sin() * fall, -26.6 * fall, -6.9 * o - 2.4 * turn)).turn(PAPER, Vec3::X, -bend + 40.0 * (turn * 9.0).sin() * turn * (1.0 - turn)).turn(PAPER, Vec3::Y, 50.0 * turn).size(PAPER, Vec3::splat(gone.max(0.001)));
        if tip != 0.0 { j.turn(CARD + x as u8, Vec3::Y, tip * 4.0); }
    }

    fn hold(_: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
        (hand == 0).then(|| { let m = j.at(COLLAR); Grip::new(place(m.transform_point3(SEAT), Quat::from_mat3a(&m.matrix3).normalize())) })
    }
    fn fx(c: &Cue, _: &Joints, out: &mut Vec<Fx>) {
        // (there is always some smoke in it)
        if c.is(WAKE) && c.k < 0.5 {
            out.push(Fx { what: Stuff::Smoke, at: Vec3::new(0.0, 31.0, -9.0), way: Vec3::new(0.0, 12.0, -8.0), much: 0.5, hue: 0xC8B8C8 });
        }
    }

    fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            TAKE => &[Heard(0.05, "creak_brass", 0.15), Heard(0.34, "coin", 0.25), Heard(0.72, "porcelain", 0.2)],
            GULP => &[Heard(0.14, "scrape", 0.12), Heard(0.20, "cloth", 0.2), Heard(0.58, "clink", 0.2)],
            FALL => &[Heard(0.11, "clink", 0.3), Heard(0.31, "clink", 0.28), Heard(0.52, "clink", 0.26), Heard(0.72, "clink", 0.24), Heard(0.95, "bell", 0.35)],
            WAKE => &[Heard(0.02, "cloth", 0.25), Heard(0.30, "breath", 0.12)],
            DEAL => &[Heard(0.34, "page", 0.25), Heard(0.80, "tick", 0.12)],
            NUDGE => &[Heard(0.30, "porcelain", 0.12), Heard(0.54, "porcelain", 0.12)],
            WRING => &[Heard(0.10, "silk", 0.12)],
            TURN | BACK => &[Heard(0.34, "page", 0.25)],
            SLIP => &[Heard(0.22, "tape", 0.25)],
            GATHER | AWAY => &[Heard(0.20, "page", 0.2), Heard(0.60, "page", 0.2)],
            SPREAD => &[Heard(0.40, "page", 0.25), Heard(0.60, "page", 0.2)],
            COVER => &[Heard(0.56, "thud", 0.2)],
            STICK => &[Heard(0.06, "tape", 0.2), Heard(0.56, "tape", 0.2)],
            MOUTH => &[Heard(0.34, "gasp", 0.1)],
            BOW => &[Heard(0.20, "cloth", 0.15)],
            _ => &[],
        }
    }

    pub const RIG: Rig = Rig {
        kind: p::FORTUNE_BOX,
        draw: fortune_box,
        calls: "the moon",
        says: "A coin, and it tells you something. It has been right twice this week.",
        ways: &[
            Way { calls: "play", says: "One sees the coin all the way down. Then three cards.", plan: play },
            Way { calls: "tell a bad one", says: "It does not want to have turned that one.", plan: bad },
            Way { calls: "bow", says: "With both hands, as if there were more of it.", plan: bows },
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

pub static RIGS: [Rig; 4] = [bell::RIG, till::RIG, niche::RIG, fortune::RIG];
