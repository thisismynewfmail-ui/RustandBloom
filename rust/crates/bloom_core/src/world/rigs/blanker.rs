//! Where it is taken out of them: all of it, or one day.
//!
//! It stands behind whoever sits there, as a hairdresser does, and has its arms round them. There is a back of bone, and two thin arms, one with a hand on it and
//! one with a looking-glass; and where the head would be there is a flower. It has eight petals with combs of light on the insides of them, and it shuts them one after
//! another round somebody's head, the last of them slowly, because they are still looking out. After that one only sees that it is bright in there. What they
//! know comes out at the back, on a thread, and is wound up. The end of it never wants to come.
//!
//! Before it begins it lets them say something, and takes that down. It goes on the bottle afterwards. There is only so much room on the shelf.
//!
//! What there is to be afraid of is how glad one is, for a moment, to be looked after.

use super::shapes::{turn_to, Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

// ---- the joints
const LIFT: u8 = 1;
const RING: u8 = 2;
const HALF: [u8; 2] = [3, 4];
const NECK: [u8; 3] = [5, 6, 7];
const PETAL: u8 = 10;
const TIP: u8 = 20;
const HALO: u8 = 30;
const REEL: u8 = 31;
const FLEECE: u8 = 32;
const THREAD: [u8; 2] = [33, 34];
const ARM: [u8; 3] = [35, 36, 37];
const FINGERS: u8 = 38;
const THUMB: u8 = 39;
const GLASS: [u8; 3] = [40, 41, 42];
const BOTTLE: u8 = 43;
const FILL: u8 = 44;
const LABEL: u8 = 45;
const HOOK: u8 = 46;
const KEY: u8 = 47;

/// Where the end of a neck is, if it is only a head.
const SEAT: Vec3 = Vec3::new(0.0, 54.0, 0.0);
/// The middle of the flower as it is drawn, and how far over a neck it is when it is shut.
const CROWN: Vec3 = Vec3::new(0.0, 88.0, 0.0);
const SHUT: f32 = 25.0;
/// Its neck: from the shoulder, up, and down to the flower.
const NAPE: Vec3 = Vec3::new(0.0, 80.0, 23.0);
const BEND: Vec3 = Vec3::new(0.0, 101.0, 14.0);
/// The arm with the hand; the other one is the same, the other way round. Where the shoulder is, the elbow and the wrist, as it is drawn: with the hand on
/// somebody's shoulder.
const SHOULDER: Vec3 = Vec3::new(13.5, 62.0, 20.0);
const ELBOW: Vec3 = Vec3::new(31.0, 45.0, 17.0);
const WRIST: Vec3 = Vec3::new(13.6, 56.2, 4.8);
const FELLOW: [Vec3; 2] = [Vec3::new(-28.0, 43.0, 6.0), Vec3::new(-25.3, 53.8, -15.1)];
/// How a petal hangs when it is shut: how far out, how far down from the middle of the flower, and how broad it is there. Then the same for the end of it.
const ROOT: [[f32; 3]; 4] = [[4.4, 0.2, 3.2], [8.6, -2.6, 6.4], [12.0, -8.0, 8.8], [13.4, -14.0, 9.4]];
const END: [[f32; 3]; 4] = [[13.4, -14.0, 9.4], [13.2, -18.6, 8.6], [11.6, -22.4, 5.6], [8.8, -25.2, 0.9]];
/// And so many degrees further out it is drawn, at the root and at the knuckle.
const WIDE: f32 = 76.0;
const CURL: f32 = 40.0;
/// Where the reel is.
const REELED: Vec3 = Vec3::new(27.0, 79.0, 9.0);

/// What the hood is made of: the outside of it, the inside, what it is edged with; what shines in there, and what it takes out of people.
#[derive(Clone, Copy)]
struct Stuff {
    shell: (&'static str, Rgb),
    lining: (&'static str, Rgb),
    trim: (&'static str, Rgb),
    comb: Rgb,
    ghost: Rgb,
}
impl Stuff {
    fn of(k: &Skin) -> Stuff {
        let (shell, lining, trim) = match (k.tier, k.kuro) {
            (0, _) => (("rust_plate", hx(0xC8B8A8)), ("rust_heavy", W), ("rust_plate", W)),
            (1, false) => (("tin", hx(0xD0CCB8)), ("steel_dark", W), ("copper", W)),
            (2, false) => (("ceramic", hx(0xE2D8C0)), ("steel_dark", W), ("brass", OILED)),
            (3, false) => (("ceramic", hx(0xF0E8D8)), ("brass", hx(0xC0B0A0)), ("brass", W)),
            (_, false) => (("ceramic", W), ("brass", W), ("gold", W)),
            (1, true) => (("steel_dark", W), ("steel_dark", hx(0xB08080)), ("brushed", W)),
            (2, true) => (("cladding_black", W), ("red_lacquer", hx(0xC0A0A0)), ("brushed", W)),
            (_, true) => (("cladding_black", W), ("red_lacquer", W), ("gold", W)),
        };
        Stuff { shell, lining, trim, comb: if k.kuro { hx(0xA0F0FF) } else { hx(0xFFE6BC) }, ghost: if k.kuro { hx(0xC890FF) } else { hx(0xFFC070) } }
    }
}

/// So many degrees to the right of the front, seen from above.
fn way(a: f32) -> Vec3 {
    let (s, c) = a.to_radians().sin_cos();
    Vec3::new(s, 0.0, -c)
}
/// Which way a petal looks, and what it turns about when it opens.
fn petal(i: usize) -> (Vec3, Vec3) {
    let d = way(i as f32 * 45.0);
    (d, d.cross(Vec3::Y))
}
/// So far out and so high, turned about another such place: from hanging down to held out.
fn swung([r, h]: [f32; 2], [a, b]: [f32; 2], deg: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    let (u, v) = (r - a, h - b);
    [a + u * c - v * s, b + u * s + v * c]
}
/// A row of four-cornered faces over so many points each way, that look away from `from`.
fn sheet(m: &mut M, rows: &[Vec<Vec3>], from: Vec3, t: &str, c: Rgb) {
    let mut v = vec![];
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for r in rows.windows(2) {
        for i in 0..r[0].len() - 1 {
            let q = [r[0][i], r[1][i], r[1][i + 1], r[0][i + 1]];
            for x in q {
                (lo, hi) = (lo.min(x), hi.max(x));
            }
            let n = (q[1] - q[0]).cross(q[2] - q[1]) + (q[2] - q[1]).cross(q[3] - q[2]);
            let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
            v.push((if n.dot(mid - from) < 0.0 { [q[3], q[2], q[1], q[0]] } else { q }, 0.0));
        }
    }
    m.faces((lo + hi) * 0.5, ((hi - lo) * 0.5).max(Vec3::splat(0.2)), Quat::IDENTITY, t, c, v);
}
/// Something flat and round with a picture on it, the whole of it.
fn disc(m: &mut M, o: Vec3, out: Vec3, r: f32, n: usize, t: &str, c: Rgb) {
    let up = (if out.y.abs() > 0.9 { Vec3::NEG_Z } else { Vec3::Y } - out * if out.y.abs() > 0.9 { -out.z } else { out.y }).normalize();
    let x = up.cross(out);
    let at = |k: usize| { let (s, c) = (k as f32 / n as f32 * TAU).sin_cos(); (x * c + up * s) * r };
    let from = m.q.len();
    m.faces(o, Vec3::splat(r * 0.7), Quat::IDENTITY, t, c, (0..n).step_by(2).map(|k| ([o, o + at(k + 2), o + at(k + 1), o + at(k)], 0.0)));
    for q in &mut m.q[from..] {
        if q.n.dot(out) < 0.0 {
            (q.p, q.n) = ([q.p[3], q.p[2], q.p[1], q.p[0]], -q.n);
        }
        q.uv = q.p.map(|v| Vec2::new(0.5 - (v - o).dot(x) / r * 0.44, 0.5 - (v - o).dot(up) / r * 0.44));
    }
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let u = Stuff::of(&k);
    let on = f > 0.5;
    foot(m, &k, &u);
    m.joint(LIFT, [0.0, SEAT.y, 24.0], |m| {
        back(m, &k, &u);
        collar(m, &k, &u, on);
        flower(m, &k, &u, on);
        arms(m, &k, &u);
        reel(m, &k, &u, on);
    });
    shelf(m, s, &k, &u, on);
    desk(m, &k, &u, on);
    things(m, &k, &u, on);
}

/// What it stands on: a hip, and two long bones that go forward to both sides of whoever stands there. Between them there is nothing.
fn foot(m: &mut M, k: &Skin, u: &Stuff) {
    m.lathe([0.0, 0.0, 25.0], [0.0, 1.0, 0.0], &[[13.0, 0.0], [13.0, 2.4], [9.4, 4.4], [5.6, 9.0], [4.4, 13.0]], 10, k.plate, k.coat);
    m.spine([0.0, 9.0, 25.0], [0.0, 104.0, 25.0], 10, 7.2, [0.0, 0.0, 1.0], 2.4, k.bone, k.tint);
    for q in LR {
        m.horn(&[[q * 2.0, 13.0, 24.0], [q * 11.0, 19.0, 22.0], [q * 16.0, 15.0, 18.0], [q * 14.0, 9.0, 13.0]], &[4.6, 3.4, 2.8, 2.2], 5, k.bone, k.tint);
        m.horn(&[[q * 6.0, 6.0, 23.0], [q * 17.0, 7.4, 13.0], [q * 24.0, 6.4, -4.0], [q * 27.0, 5.0, -22.0], [q * 28.0, 4.4, -34.0]], &[4.4, 3.6, 2.5, 2.2, 3.0], 6, k.bone, k.tint.scale(0.96));
        // on castors: it is brought to people
        for z in [-31.0f32, 14.0] {
            let x = q * if z < 0.0 { 27.8 } else { 17.0 };
            m.round([x - 1.2, 2.2, z], [x + 1.2, 2.2, z], 2.2, 2.2, 8, "rubber", RUB);
            m.round([x, 2.0, z], [x, 5.0, z], 1.5, 1.2, 5, u.trim.0, u.trim.1);
        }
    }
}

/// What goes up and down the column: a saddle, two collar bones, and what holds the rest of it.
fn back(m: &mut M, k: &Skin, u: &Stuff) {
    let y = SEAT.y;
    m.taper([0.0, y - 7.0, 22.5], [0.0, y + 13.0, 22.0], [11.0, 9.6], [15.0, 8.4], 0.0, k.plate, k.coat);
    m.taper([0.0, y + 11.0, 21.6], [0.0, y + 25.0, 23.0], [11.0, 7.0], [5.0, 5.4], 0.0, k.plate, k.coat);
    for q in LR {
        m.horn(&[[q * 2.0, y + 11.6, 18.6], [q * 8.0, y + 11.0, 18.0], [SHOULDER.x * q, SHOULDER.y, SHOULDER.z]], &[1.8, 1.5, 2.6], 5, k.bone, k.tint);
        // two ribs to each side, and they stop short
        for i in 0..2 {
            let h = y + 5.0 - 6.6 * i as f32;
            m.horn(&[[q * 4.0, h, 20.0], [q * 11.0, h - 0.6, 20.0], [q * 14.0, h - 2.2, 15.0], [q * 12.4, h - 4.2, 10.6]], &[1.5, 1.4, 1.1, 0.4], 4, k.bone, k.tint.scale(0.94));
        }
        m.round([q * 7.0, y - 4.0, 27.0], [q * 4.6, y - 4.0, 27.0], 2.4, 2.4, 7, u.trim.0, u.trim.1);
    }
}

/// Two hands under a chin.
fn collar(m: &mut M, k: &Skin, u: &Stuff, on: bool) {
    let [x, y, z] = SEAT.to_array();
    for q in LR {
        m.horn(&[[q * 4.0, y - 3.4, 18.6], [q * 5.4, y - 2.4, 13.0], [q * 4.4, y - 1.4, 8.4]], &[1.5, 1.2, 1.4], 5, k.joint, W);
    }
    m.horn(&[[-7.4, y - 1.6, 3.4], [-5.2, y - 1.6, 7.4], [0.0, y - 1.6, 9.2], [5.2, y - 1.6, 7.4], [7.4, y - 1.6, 3.4]], &[0.9, 1.3, 1.5, 1.3, 0.9], 5, u.trim.0, u.trim.1);
    m.joint(RING, [x, y, z], |m| {
        m.round([0.0, y - 2.4, 6.6], [0.0, y + 0.4, 6.6], 1.5, 1.3, 6, u.trim.0, u.trim.1);
        if on {
            m.glow(0.0, y + 0.4, 6.6, 1.0, 0.5, 1.0, "lamp_white", k.eye);
        }
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(HALF[i], [0.0, y - 1.0, 6.4], |m| {
                let at = |a: f32, r: f32, h: f32| { let d = way(180.0 - q * a); Vec3::new(d.x * r, y + h, d.z * r) };
                let arc = |r: f32, h: f32| (0..=5).map(|n| at(4.0 + n as f32 * 34.0, r, h)).collect::<Vec<_>>();
                let mid = Vec3::new(q * 4.0, y - 1.0, 0.0);
                sheet(m, &[arc(2.3, -0.2), arc(5.7, 0.1)], mid - Vec3::Y * 9.0, "leather", hx(0xA08474));
                sheet(m, &[arc(5.7, 0.1), arc(6.1, -1.7)], mid - Vec3::Y * 1.0, u.trim.0, u.trim.1);
                sheet(m, &[arc(6.1, -1.7), arc(2.5, -1.3)], mid + Vec3::Y * 9.0, k.joint, W);
            });
        }
    });
}

/// A neck in two lengths, and what is on the end of that.
fn flower(m: &mut M, k: &Skin, u: &Stuff, on: bool) {
    let (a, b, c) = (NAPE, BEND, CROWN);
    m.joint(NECK[0], a.into(), |m| {
        m.round([a.x - 3.4, a.y, a.z], [a.x + 3.4, a.y, a.z], 2.7, 2.7, 7, k.joint, W);
        m.spine(a.into(), b.into(), 4, 4.4, [0.0, 0.5, 1.0], 1.4, k.bone, k.tint);
        m.joint(NECK[1], b.into(), |m| {
            m.round([b.x - 2.8, b.y, b.z], [b.x + 2.8, b.y, b.z], 2.2, 2.2, 7, k.joint, W);
            m.spine(b.into(), (c + Vec3::new(0.0, 6.0, 1.4)).into(), 3, 3.6, [0.0, 1.0, 0.4], 1.0, k.bone, k.tint);
            m.joint(NECK[2], c.into(), |m| hood(m, k, u, on));
        });
    });
}
fn hood(m: &mut M, k: &Skin, u: &Stuff, on: bool) {
    let c = CROWN;
    // ---- a bud, and in the middle of it something to look with
    m.lathe(c.into(), [0.0, 1.0, 0.0], &[[4.0, -1.2], [5.4, -0.6], [6.0, 2.2], [4.8, 6.4], [2.4, 10.0], [0.3, 14.6]], 8, u.shell.0, u.shell.1);
    m.lathe(c.into(), [0.0, -1.0, 0.0], &[[4.6, -0.4], [4.4, 2.0], [3.4, 2.2], [3.0, 1.0]], 8, u.trim.0, u.trim.1);
    disc(m, c - Vec3::Y * 1.2, Vec3::NEG_Y, 3.2, 8, "lens", W);
    m.joint(HALO, c.into(), |m| {
        let ring = |r: f32, h: f32| (0..=14).map(|i| c + way(i as f32 / 14.0 * 360.0) * r + Vec3::Y * h).collect::<Vec<_>>();
        m.glow = on;
        let (t, h) = if on { ("wax", u.comb) } else { ("glass_dark", W) };
        sheet(m, &[ring(6.4, -1.6), ring(7.4, -2.2), ring(7.8, -1.2)], c + Vec3::Y * 4.0, t, h);
        m.glow = false;
        sheet(m, &[ring(7.8, -1.2), ring(6.4, -1.6)], c - Vec3::Y * 9.0, u.trim.0, u.trim.1);
    });
    for i in 0..8 {
        leaf(m, k, u, i, on);
    }
}
/// One petal: a root and an end, each with an outside, an inside, and its part of a comb.
fn leaf(m: &mut M, k: &Skin, u: &Stuff, i: usize, on: bool) {
    let (d, axis) = petal(i);
    let hinge = [ROOT[0][0], ROOT[0][1]];
    let knuckle = [END[0][0], END[0][1]];
    // from how it hangs when it is shut to how it is drawn: about the hinge, and, for the end of it, about the knuckle first
    let place = |p: [f32; 2], tip: bool| swung(if tip { swung(p, knuckle, CURL) } else { p }, hinge, WIDE);
    let at = |p: [f32; 2], w: f32, tip: bool| { let [r, h] = place(p, tip); CROWN + d * r + Vec3::Y * h + axis * w };
    let part = |m: &mut M, rows: &[[f32; 3]; 4], tip: bool| {
        // which way is out, at each of them
        let out = |n: usize| { let (a, b) = (rows[n.saturating_sub(1)], rows[(n + 1).min(3)]); let l = (b[0] - a[0]).hypot(b[1] - a[1]); [-(b[1] - a[1]) / l, (b[0] - a[0]) / l] };
        let line = |n: usize, side: f32, by: f32| { let [r, h, w] = rows[n]; let o = out(n); at([r + o[0] * by, h + o[1] * by], side * w * 0.5, tip) };
        let keel = |n: usize| 1.5 * (rows[n][2] / 9.4).min(1.0);
        let skin = |by: f32| (0..4).map(|n| vec![line(n, -1.0, 0.0), line(n, 0.0, keel(n) + by), line(n, 1.0, 0.0)]).collect::<Vec<_>>();
        let mid = at([4.0, -13.0], 0.0, tip);
        sheet(m, &skin(0.0), mid, u.shell.0, u.shell.1);
        sheet(m, &skin(-1.3), at([24.0, -13.0], 0.0, tip), u.lining.0, u.lining.1);
        // ---- the comb: a gum of light, and the teeth in it
        m.glow = on;
        let (t, c) = if on { ("wax", u.comb) } else { ("glass_dark", W) };
        let gum = |n: usize, side: f32| line(n, side * 0.7 / (rows[n][2] * 0.5), keel(n) - 1.5);
        let from = if tip { 0 } else { 1 };
        let to = if tip { 2 } else { 3 };
        sheet(m, &(from..=to).map(|n| vec![gum(n, -1.0), gum(n, 1.0)]).collect::<Vec<_>>(), at([24.0, -13.0], 0.0, tip), t, c);
        for q in if tip { &[0.4f32, 1.1, 1.8][..] } else { &[1.2f32, 1.9, 2.6][..] } {
            let n = *q as usize;
            let (a, b, e) = (rows[n], rows[n + 1], q - n as f32);
            let r = [a[0] + (b[0] - a[0]) * e, a[1] + (b[1] - a[1]) * e];
            let o = out(n);
            let long = 3.4 - if tip { 0.8 * q } else { 0.0 };
            let p = |along: f32, w: f32, by: f32| at([r[0] + o[0] * by - o[1] * along, r[1] + o[1] * by + o[0] * along], w, tip);
            let (tooth, foot) = (p(0.0, 0.0, -long), [p(0.0, -0.9, 0.1), p(0.7, 0.0, 0.1), p(0.0, 0.9, 0.1), p(-0.7, 0.0, 0.1)]);
            let mid = p(0.0, 0.0, 0.0);
            let v: Vec<([Vec3; 4], f32)> = (0..4).map(|n| {
                let (x, y) = (foot[n], foot[(n + 1) % 4]);
                let q = [tooth, x, y, tooth];
                (if (q[1] - q[0]).cross(q[2] - q[1]).dot((x + y) * 0.5 - mid) < 0.0 { [tooth, y, x, tooth] } else { q }, 0.0)
            }).collect();
            m.faces(mid, Vec3::splat(1.0), Quat::IDENTITY, t, if on { c.scale(1.1) } else { c }, v);
        }
        m.glow = false;
    };
    let h = at(hinge, 0.0, false);
    m.joint(PETAL + i as u8, h.into(), |m| {
        part(m, &ROOT, false);
        let n = at(knuckle, 0.0, false);
        m.joint(TIP + i as u8, n.into(), |m| {
            m.taper((n - axis * 4.4).into(), (n + axis * 4.4).into(), [1.7, 1.7], [1.7, 1.7], 0.0, u.trim.0, u.trim.1);
            part(m, &END, true);
        });
    });
    let _ = k;
}

/// The one with the hand, and the one with the looking-glass.
fn arms(m: &mut M, k: &Skin, u: &Stuff) {
    limb(m, k, u, ARM, [SHOULDER, ELBOW, WRIST], |m| hand(m, k, u));
    limb(m, k, u, GLASS, [Vec3::new(-SHOULDER.x, SHOULDER.y, SHOULDER.z), FELLOW[0], FELLOW[1]], |m| glass(m, k, u));
}
/// Long and thin: a ball in a cup, one bone, a pin, two bones, and what is on the end of them.
fn limb(m: &mut M, k: &Skin, u: &Stuff, [i, j, n]: [u8; 3], [a, b, c]: [Vec3; 3], end: impl FnOnce(&mut M)) {
    let side = (b - a).cross(c - b).normalize_or(Vec3::X);
    let p = |v: Vec3| v.to_array();
    m.joint(i, p(a), |m| {
        m.round(p(a - side * 2.4), p(a + side * 2.4), 2.5, 2.5, 7, k.joint, W);
        let (d, l) = ((b - a).normalize(), (b - a).length());
        m.horn(&[p(a), p(a + d * 3.4), p(a + d * l * 0.5), p(b - d * 3.0), p(b)], &[1.5, 2.1, 1.15, 1.7, 1.4], 5, k.bone, k.tint);
        // what pulls it: along the inside of it, and over the elbow
        let o = side.cross(d);
        m.horn(&[p(a + d * 2.0 + o * 1.8), p(a + d * l * 0.42 + o * 2.6), p(b - d * 1.0 + o * 1.4)], &[0.6, 1.1, 0.5], 4, "bio_sinew", hx(0x9A8A8A));
        m.joint(j, p(b), |m| {
            m.round(p(b - side * 2.2), p(b + side * 2.2), 1.7, 1.7, 7, u.trim.0, u.trim.1);
            let (d, l) = ((c - b).normalize(), (c - b).length());
            for q in LR {
                m.horn(&[p(b + side * q * 1.0), p(b + d * l * 0.5 + side * q * 1.3), p(c + side * q * 0.5)], &[1.2, 0.7, 0.9], 4, k.bone, k.tint.scale(1.04));
            }
            m.joint(n, p(c), |m| {
                m.round(p(c - d * 1.4), p(c + d * 1.0), 1.5, 1.3, 6, u.trim.0, u.trim.1);
                end(m);
            });
        });
    });
}
/// Which way the fingers point as they are drawn, and which way the palm looks.
const FINGER: Vec3 = Vec3::new(-0.52, -0.38, -0.765);
const PALM: Vec3 = Vec3::new(-0.20, -0.82, 0.54);
/// So far from the wrist to what is between the tips of the fingers.
const PINCH: f32 = 8.6;
fn hand(m: &mut M, k: &Skin, u: &Stuff) {
    let (f, n) = (FINGER.normalize(), (PALM - FINGER * PALM.dot(FINGER) / FINGER.length_squared()).normalize());
    let s = f.cross(n);
    let at = |a: f32, b: f32, c: f32| (WRIST + f * a + s * b + n * c).to_array();
    m.taper(at(0.4, 0.0, -0.2), at(4.4, 0.0, 0.0), [2.2, 1.7], [3.8, 1.5], turn_to(f, s), k.plate, k.coat);
    m.joint(FINGERS, at(4.0, 0.0, -0.3), |m| {
        for q in [-1.0f32, 1.0] {
            m.horn(&[at(3.8, q * 1.2, -0.4), at(6.4, q * 1.35, -1.0), at(8.6, q * 1.15, -0.2), at(10.2, q * 0.9, 1.1)], &[0.8, 0.62, 0.55, 0.3], 4, k.bone, k.tint);
        }
        m.taper(at(5.2, 0.0, -1.5), at(7.6, 0.0, -1.5), [3.0, 0.4], [2.6, 0.4], turn_to(f, s), u.trim.0, u.trim.1);
    });
    m.joint(THUMB, at(2.4, 0.0, 0.8), |m| m.horn(&[at(2.2, 0.0, 0.6), at(4.6, 0.2, 2.4), at(7.2, 0.1, 2.5), at(8.8, 0.0, 1.5)], &[0.95, 0.7, 0.55, 0.3], 4, k.bone, k.tint));
}
/// Along its handle, from the glass to the nib, and which way the glass looks.
const STEM: Vec3 = Vec3::new(-0.15, -0.62, 0.77);
const SEES: Vec3 = Vec3::new(0.82, 0.30, 0.40);
/// So far from the hand to the point of it, and to the middle of the glass.
const NIB: f32 = 11.0;
const PANE: f32 = 12.0;
/// It writes with one end of it, and shows them with the other.
fn glass(m: &mut M, k: &Skin, u: &Stuff) {
    let d = STEM.normalize();
    let n = (SEES - d * SEES.dot(d)).normalize();
    let s = d.cross(n);
    let at = |a: f32, b: f32, c: f32| FELLOW[1] + d * a + s * b + n * c;
    let p = |v: Vec3| v.to_array();
    // three fingers round the stem
    for i in 0..3 {
        let a = -1.6 + 1.6 * i as f32;
        m.horn(&[p(at(a, -1.8, -0.6)), p(at(a, -0.2, 1.5)), p(at(a, 1.6, 0.4)), p(at(a, 0.6, -1.2))], &[0.7, 0.7, 0.6, 0.4], 4, k.bone, k.tint);
    }
    m.horn(&[p(at(-6.2, 0.0, 0.0)), p(at(-3.0, 0.0, 0.0)), p(at(3.0, 0.0, 0.0)), p(at(7.4, 0.0, 0.0))], &[0.6, 0.95, 0.7, 0.9], 5, u.trim.0, u.trim.1);
    m.horn(&[p(at(7.2, 0.0, 0.0)), p(at(8.4, 0.0, 0.0)), p(at(NIB, 0.0, 0.0))], &[0.9, 0.7, 0.08], 4, "brushed", W);
    // ---- an oval, a little longer than it is broad
    let rim = |r: f32, c: f32| (0..=10).map(|i| { let (x, y) = (i as f32 / 10.0 * TAU).sin_cos(); at(-PANE - y * (r + 1.2), x * r, c) }).collect::<Vec<_>>();
    let o = at(-PANE, 0.0, 0.0);
    sheet(m, &[rim(4.4, 0.6), rim(5.4, 0.5), rim(5.6, -0.5), rim(4.0, -1.0)], o, u.trim.0, u.trim.1);
    let (a, b) = (rim(4.5, 0.42), rim(4.1, -0.95));
    m.faces(o, Vec3::splat(4.0), Quat::IDENTITY, "glass_blue", hx(0xC8D8E0), (0..10).step_by(2).map(|i| ([at(-PANE, 0.0, 0.42), a[i + 2], a[i + 1], a[i]], 0.0)));
    m.faces(o, Vec3::splat(4.0), Quat::IDENTITY, u.shell.0, u.shell.1, (0..10).step_by(2).map(|i| ([at(-PANE, 0.0, -1.0), b[i], b[i + 1], b[i + 2]], 0.0)));
}

/// What it is wound on.
fn reel(m: &mut M, k: &Skin, u: &Stuff, on: bool) {
    let o = REELED;
    m.horn(&[[6.0, SEAT.y + 15.0, 22.0], [14.0, SEAT.y + 21.0, 22.0], [23.0, o.y, 18.0], [o.x, o.y, o.z + 3.0]], &[2.0, 1.5, 1.4, 1.6], 5, k.bone, k.tint);
    m.joint(REEL, o.into(), |m| {
        m.round([o.x, o.y, o.z + 3.6], [o.x, o.y, o.z - 3.0], 1.5, 1.3, 6, "brushed", W);
        m.lathe([o.x, o.y, o.z], [0.0, 0.0, 1.0], &[[8.4, 1.5], [8.6, 2.4], [1.4, 2.4], [1.4, 1.5], [8.4, 1.5]], 10, u.trim.0, u.trim.1);
        m.lathe([o.x, o.y, o.z], [0.0, 0.0, -1.0], &[[7.4, 1.6], [8.6, 1.6], [8.6, 2.5], [7.4, 2.5], [7.4, 1.6]], 10, u.trim.0, u.trim.1);
        for i in 0..3 {
            let d = Quat::from_rotation_z(i as f32 * TAU / 3.0 + 0.4) * Vec3::Y;
            m.taper((o + d * 1.0 - Vec3::Z * 2.1).into(), (o + d * 7.9 - Vec3::Z * 2.1).into(), [1.6, 0.8], [1.0, 0.8], turn_to(d, Vec3::Z.cross(d)), u.trim.0, u.trim.1);
        }
    });
    m.joint(FLEECE, o.into(), |m| {
        m.glow = on;
        m.lathe(o.into(), [0.0, 0.0, -1.0], &[[0.0, -1.3], [7.4, -1.3], [7.4, 1.3], [0.0, 1.3]], 10, "hair", u.ghost);
        m.glow = false;
    });
}

/// Three jaws, one over another, and the teeth in them are bottles.
fn shelf(m: &mut M, s: &Look, k: &Skin, u: &Stuff, on: bool) {
    let (x, z) = (31.0f32, 3.0f32);
    m.horn(&[[27.0, 4.0, 6.0], [31.0, 12.0, 11.0], [32.0, 28.0, 12.4], [31.4, 44.0, 11.6], [32.0, 53.0, 12.6]], &[2.6, 2.4, 1.8, 1.9, 1.0], 6, k.bone, k.tint);
    for r in 0..3 {
        let y = 16.0 + 15.0 * r as f32;
        let at = |a: f32, w: f32, h: f32| { let d = way(a); [x + d.x * w, y + h, z + d.z * w * 1.05] };
        m.horn(&[at(172.0, 8.4, 3.0), at(120.0, 8.0, 0.4), at(62.0, 7.2, -0.8), at(0.0, 7.2, -1.0), at(-62.0, 7.2, -0.8), at(-120.0, 8.0, 0.4), at(-172.0, 8.4, 3.0)], &[1.7, 1.5, 1.5, 1.6, 1.5, 1.5, 1.7], 5, k.bone, k.tint);
        for i in 0..5 {
            let a = [-104.0f32, -52.0, 0.0, 52.0, 104.0][i];
            if r == 2 && i == 1 {
                // (that is where the one goes that it is about)
                continue;
            }
            let d = m.s.h((40 + r * 5 + i) as i64);
            let lit = on && d < 0.55;
            let [bx, by, bz] = at(a, 7.0, 0.6);
            vial(m, [bx, by, bz], 7.6 + 2.4 * s.h((70 + r * 5 + i) as i64), u, if lit { 0.35 + 0.65 * d / 0.55 } else { 0.0 }, a);
        }
    }
}
/// One of them, with what is left in it.
fn vial(m: &mut M, [x, y, z]: [f32; 3], h: f32, u: &Stuff, lit: f32, a: f32) {
    let r = 1.75;
    m.glow = lit > 0.0;
    let c = if lit > 0.0 { u.ghost.scale(0.25 + 0.75 * lit) } else { hx(0x4A4640) };
    m.horn(&[[x, y, z], [x, y + h * 0.62, z], [x, y + h * 0.78, z]], &[r, r, r * 0.45], 5, "wax", c);
    m.glow = false;
    m.horn(&[[x, y + h * 0.76, z], [x, y + h, z]], &[r * 0.5, r * 0.62], 4, "cork", W);
    let d = way(a);
    let (o, w) = (Vec3::new(x, y + h * 0.34, z) + d * (r + 0.12), d.cross(Vec3::Y));
    m.decal([o - w * 1.3 + Vec3::Y * 1.5, o - w * 1.3 - Vec3::Y * 1.5, o + w * 1.3 - Vec3::Y * 1.5, o + w * 1.3 + Vec3::Y * 1.5].map(|v| v.to_array()), "paper", hx(0xE8DCC0));
}

/// Where it takes down what they say: paper comes up out of it, a line at a time.
const SLOT: Vec3 = Vec3::new(-27.0, 42.0, -6.0);
fn desk(m: &mut M, k: &Skin, u: &Stuff, on: bool) {
    let [x, y, z] = SLOT.to_array();
    m.horn(&[[-26.6, 5.0, -10.0], [-28.6, 14.0, -5.0], [-28.0, 24.0, -2.0], [x, y - 10.0, z + 1.0]], &[2.8, 1.9, 1.7, 2.6], 6, k.bone, k.tint);
    m.taper([x, y - 13.0, z + 1.0], [x, y - 2.0, z + 1.0], [8.0, 6.0], [13.0, 9.0], 0.0, u.shell.0, u.shell.1);
    m.taper([x, y - 2.0, z + 1.0], [x, y, z + 1.2], [14.0, 10.0], [12.6, 8.4], 0.0, u.trim.0, u.trim.1);
    m.b(x, y - 0.1, z + 0.2, 10.4, 0.3, 1.0, "cast_black");
    m.joint(LABEL, [x, y, z], |m| m.film([[x + 4.4, y, z], [x + 4.4, y - 11.0, z], [x - 4.4, y - 11.0, z], [x - 4.4, y, z]], "paper", W));
    if on {
        m.glow(x + 5.0, y - 5.0, z - 3.9, 1.0, 1.0, 0.6, "lamp_white", k.eye);
    }
}

/// What it takes into its hand.
fn things(m: &mut M, k: &Skin, u: &Stuff, on: bool) {
    // ---- the bottle that is next
    let o = BOTTLED;
    m.joint(BOTTLE, o.into(), |m| {
        m.joint(FILL, (o - Vec3::Y * 7.4).into(), |m| {
            m.glow = on;
            m.horn(&[(o - Vec3::Y * 7.4).into(), (o - Vec3::Y * 2.6).into()], &[1.75], 5, "wax", u.ghost);
            m.glow = false;
        });
        m.horn(&[(o - Vec3::Y * 7.8).into(), (o - Vec3::Y * 2.6).into(), (o - Vec3::Y * 1.0).into(), (o + Vec3::Y * 1.0).into()], &[2.2, 2.2, 0.95, 1.1], 6, "glass", W);
        let d = Vec3::NEG_Z * 2.34 - Vec3::Y * 5.2;
        m.decal([[1.6, 1.7], [1.6, -1.7], [-1.6, -1.7], [-1.6, 1.7]].map(|[x, y]| (o + d + Vec3::new(x, y, 0.0)).to_array()), "paper", hx(0xE8DCC0));
    });
    // ---- a hook, as fine as one for lace; and a key with a boss to it
    let h = HOOKED;
    m.joint(HOOK, h.into(), |m| {
        let at = |a: f32, b: f32| (h + Vec3::new(0.0, a, b)).to_array();
        m.horn(&[at(3.0, 0.0), at(-3.0, 0.0), at(-9.0, 0.0), at(-10.6, -0.7), at(-10.0, -1.8), at(-9.0, -1.6)], &[0.7, 0.5, 0.24, 0.2, 0.16, 0.06], 4, "brushed", IVORY);
        m.round(at(3.4, 0.0), at(1.6, 0.0), 0.95, 0.95, 5, u.trim.0, u.trim.1);
    });
    let h = KEYED;
    m.joint(KEY, h.into(), |m| {
        let at = |a: f32, b: f32| (h + Vec3::new(b, a, 0.0)).to_array();
        m.lathe(at(-3.4, 0.0), [0.0, 1.0, 0.0], &[[0.8, -1.6], [2.9, 0.0], [3.1, 1.4], [1.4, 2.4], [0.9, 4.0]], 8, u.trim.0, u.trim.1);
        m.round(at(-5.0, 0.0), at(-3.0, 0.0), 0.9, 0.9, 5, "brushed", W);
        m.horn(&[at(0.4, 6.6), at(0.0, 3.0), at(0.0, -3.0), at(0.4, -6.6)], &[1.5, 0.7, 0.7, 1.5], 5, u.trim.0, u.trim.1);
    });
    for id in THREAD {
        m.joint(id, (SEAT + Vec3::new(18.0, -3.0, 13.0)).into(), |m| {
            let o = SEAT + Vec3::new(18.0, -3.0, 13.0);
            m.glow = on;
            m.taper(o.into(), (o + Vec3::Y * 10.0).into(), [0.42, 0.42], [0.42, 0.42], 0.0, "wax", u.ghost);
            m.glow = false;
        });
    }
    let _ = k;
}
/// Where those are when it has nothing in its hand: a bottle by its neck, the others by where one takes hold of them.
const BOTTLED: Vec3 = Vec3::new(25.4, 54.0, -1.4);
const HOOKED: Vec3 = Vec3::new(21.8, 40.0, 4.0);
const KEYED: Vec3 = Vec3::new(20.6, 24.0, 6.0);

fn pose(c: &Cue, j: &mut Joints) {
    for i in 0..8 {
        let (_, axis) = petal(i);
        j.turn(PETAL + i as u8, axis, 2.0 * c.sway(0.16, i as f32 / 8.0));
    }
    for t in THREAD { j.size(t, Vec3::splat(0.001)); }
}
fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load.unwrap_or(Cargo::only_head());
    (hand == 0).then(|| if l.sort == Sort::Body { Grip { at: place(Vec3::Y * l.long(), Quat::IDENTITY), held: Held::hung() } } else { Grip::new(j.grip(RING)) })
}

pub static RIGS: [Rig; 1] = [Rig { kind: p::BLANKER, draw: frame, calls: "the hood", says: "", ways: &[], pose, hold, fx: no_fx, feels: unfelt, heard: unheard, hum: None, places: 1, ports: &[], solid: &[] }];
