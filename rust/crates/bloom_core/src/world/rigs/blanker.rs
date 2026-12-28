//! Where it is taken out of them: all of it, or one day.
//!
//! It stands behind whoever sits there, as a hairdresser does, and has its arms round them. There is a back of bone, and two thin arms, one with a hand on it and
//! one with a looking-glass; and where the head would be there is a flower. It has eight petals with combs of light on the insides of them, and it shuts them one after
//! another round somebody's head, the last of them slowly, because they are still looking out. After that one only sees that it is bright in there. What they
//! know comes out at the back, on a thread, and is wound up. The end of it never wants to come.
//!
//! Before it begins it lets them say something, and takes that down, with the other end of the looking-glass. It goes on the bottle afterwards. There is only so much
//! room on the shelf: somebody has been poured away meanwhile.
//!
//! With nobody in it, it holds out its collar, as one holds out a coat.
//!
//! What there is to be afraid of is how glad one is, for a moment, to be looked after.

use super::shapes::{turn_to, Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, GOING};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the beats: all of it
const COME: u8 = 1;
const ASK: u8 = 2;
const WRITE: u8 = 3;
const HUSH: u8 = 4;
const FOLD: u8 = 5;
const LAST: u8 = 6;
const ROUND: u8 = 7;
const WIND: u8 = 8;
const SNAG: u8 = 9;
const TUG: u8 = 10;
const OPEN: u8 = 11;
const MIRROR: u8 = 12;
const POUR: u8 = 13;
const SHOW: u8 = 14;
const NAME: u8 = 15;
const SHELVE: u8 = 16;
// ---- one day
const TWO: u8 = 17;
const SEEK: u8 = 18;
const PICK: u8 = 19;
const SLIP: u8 = 20;
const CUT: u8 = 21;
const DROP: u8 = 22;
const LEAVE: u8 = 23;
// ---- the screw
const FETCH: u8 = 24;
const HOME: u8 = 25;
const TURN: u8 = 26;
const LISTEN: u8 = 27;
const LEAN: u8 = 28;
const MIST: u8 = 29;
const BACK: u8 = 30;
const HANG: u8 = 31;
/// And that is all.
const DONE: u8 = 32;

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
const BEND: Vec3 = Vec3::new(0.0, 102.6, 14.6);
/// The arm with the hand: where the shoulder is, the elbow and the wrist, as it is drawn, with the hand along somebody's cheek.
const SHOULDER: Vec3 = Vec3::new(13.5, 62.0, 20.0);
const ELBOW: Vec3 = Vec3::new(22.6, 39.2, 13.6);
const WRIST: Vec3 = Vec3::new(10.2, 49.4, -6.4);
/// And the other one, from the elbow.
const FELLOW: [Vec3; 2] = [Vec3::new(-29.4, 41.4, 22.0), Vec3::new(-23.1, 51.8, -0.9)];
/// How a petal hangs when it is shut: how far out, how far down from the middle of the flower, and how broad it is there. Then the same for the end of it.
const ROOT: [[f32; 3]; 4] = [[4.4, 0.2, 3.2], [8.8, -2.8, 6.6], [12.2, -8.2, 9.0], [13.6, -14.4, 9.6]];
const END: [[f32; 3]; 4] = [[13.6, -14.4, 9.6], [13.3, -19.4, 8.4], [11.6, -23.4, 5.2], [8.6, -26.4, 0.7]];
/// And so many degrees further out, at the root and at the knuckle, it is when it is open.
const WIDE: f32 = 76.0;
const CURL: f32 = 42.0;
/// The one at the back cannot, for the neck is there.
const BEHIND: usize = 4;
const LEAST: f32 = 0.24;
/// Where the reel is, and what the thread runs over on the way there; as the back of it has them.
const REELED: Vec3 = Vec3::new(27.0, 79.0, 9.0);
const PULLEY: Vec3 = Vec3::new(18.4, 50.0, 13.0);
/// The board it writes on: the middle of that, and which way is down on it.
const BOARD: Vec3 = Vec3::new(-27.0, 42.6, -5.0);
const DOWN: Vec3 = Vec3::new(0.0, -0.62, -0.785);
/// Where paper hangs over the edge of it.
const LIP: Vec3 = Vec3::new(-27.0, 38.9, -9.9);
/// Where the things are that it takes into its hand: a bottle by its neck, the others by where one takes hold of them. And what it empties the bottle into.
const BOTTLED: Vec3 = Vec3::new(25.2, 54.6, -1.0);
const HOOKED: Vec3 = Vec3::new(21.4, 42.0, 5.0);
const KEYED: Vec3 = Vec3::new(20.4, 27.0, 8.0);
const BOWL: Vec3 = Vec3::new(20.0, 0.0, -15.0);

/// What the hood is made of: the outside of it, the inside, what it is edged with; what shines in there, and what it takes out of people.
#[derive(Clone, Copy)]
struct Coat {
    shell: (&'static str, Rgb),
    lining: (&'static str, Rgb),
    trim: (&'static str, Rgb),
    comb: Rgb,
    ghost: Rgb,
    /// what that looks like when there is a good deal of it in one place
    honey: &'static str,
}
impl Coat {
    fn of(k: &Skin) -> Coat {
        let (shell, lining, trim) = match (k.tier, k.kuro) {
            (0, _) => (("rust_plate", hx(0xD8C8B8)), ("rust_heavy", W), ("rust_plate", W)),
            (1, false) => (("tin", hx(0xD0CCB8)), ("steel_dark", W), ("copper", W)),
            (2, false) => (("ceramic", hx(0xE2D8C0)), ("steel_dark", W), ("brass", OILED)),
            (3, false) => (("ceramic", hx(0xF0E8D8)), ("brass", hx(0xB0A090)), ("brass", W)),
            (_, false) => (("ceramic", W), ("brass", hx(0xD0C0B0)), ("gold", W)),
            (1, true) => (("steel_dark", W), ("steel_dark", hx(0xB08080)), ("brushed", W)),
            (2, true) => (("cladding_black", W), ("red_lacquer", hx(0xC0A0A0)), ("brushed", W)),
            (_, true) => (("cladding_black", W), ("red_lacquer", W), ("gold", W)),
        };
        Coat { shell, lining, trim, comb: if k.kuro { hx(0xA0F0FF) } else { hx(0xFFE6BC) }, ghost: if k.kuro { hx(0xC890FF) } else { hx(0xFFC070) }, honey: if k.kuro { "wax" } else { "bio_sac" } }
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
/// Faces over so many points each way, that all look away from `from`.
fn sheet(m: &mut M, rows: &[Vec<Vec3>], from: Vec3, t: &str, c: Rgb) {
    let mut v = vec![];
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for r in rows.windows(2) {
        for i in 0..r[0].len() - 1 {
            let q = [r[0][i], r[1][i], r[1][i + 1], r[0][i + 1]];
            for x in q {
                (lo, hi) = (lo.min(x), hi.max(x));
            }
            v.push((facing(q, from), 0.0));
        }
    }
    m.faces((lo + hi) * 0.5, ((hi - lo) * 0.5).max(Vec3::splat(0.2)), Quat::IDENTITY, t, c, v);
}
/// The way round that it is seen from the other side of `from`.
fn facing(q: [Vec3; 4], from: Vec3) -> [Vec3; 4] {
    let n = (q[1] - q[0]).cross(q[2] - q[1]) + (q[2] - q[1]).cross(q[3] - q[2]);
    if n.dot((q[0] + q[1] + q[2] + q[3]) * 0.25 - from) < 0.0 { [q[3], q[2], q[1], q[0]] } else { q }
}
/// A spike: four faces, and what it stands on is not drawn.
fn thorn(m: &mut M, root: Vec3, tip: Vec3, x: Vec3, z: Vec3, t: &str, c: Rgb) {
    let f = [root - x, root + z, root + x, root - z];
    m.faces((root + tip) * 0.5, ((tip - root).abs() * 0.5).max(Vec3::splat(0.3)), Quat::IDENTITY, t, c, (0..4).map(|i| (facing([tip, f[i], f[(i + 1) % 4], tip], root), 0.0)));
}
/// Something flat and round with a picture on it, the whole of it.
fn disc(m: &mut M, o: Vec3, out: Vec3, r: f32, n: usize, t: &str, c: Rgb) {
    let up = (Vec3::NEG_Z - out * -out.z).normalize_or(Vec3::Y);
    let x = up.cross(out);
    let at = |k: usize| { let (s, c) = (k as f32 / n as f32 * TAU).sin_cos(); o + (x * c + up * s) * r };
    let from = m.q.len();
    m.faces(o, Vec3::splat(r * 0.7), Quat::IDENTITY, t, c, (0..n).step_by(2).map(|k| (facing([o, at(k + 2), at(k + 1), at(k)], o - out), 0.0)));
    for q in &mut m.q[from..] {
        q.uv = q.p.map(|v| Vec2::new(0.5 - (v - o).dot(x) / r * 0.44, 0.5 - (v - o).dot(up) / r * 0.44));
    }
}
/// A row of vertebrae: a body to each, a spine at the back of it and a wing to both sides; and a cord through all of them.
#[allow(clippy::too_many_arguments)]
fn column(m: &mut M, a: Vec3, b: Vec3, n: usize, big: [f32; 2], back: Vec3, bow: f32, k: &Skin) {
    let at = |q: f32| a.lerp(b, q) + back * (q * PI).sin() * bow;
    let step = (b - a).length() / n as f32;
    for i in 0..n {
        let q = (i as f32 + 0.5) / n as f32;
        let (o, w) = (at(q), (at(q + 0.02) - at(q - 0.02)).normalize());
        let x = w.cross(back).normalize_or(Vec3::X);
        let z = x.cross(w);
        let s = big[0] + (big[1] - big[0]) * q;
        m.taper((o - w * step * 0.42).into(), (o + w * step * 0.38).into(), [s * 1.25, s * 1.05], [s * 0.92, s * 0.8], turn_to(w, x), k.bone, k.tint);
        for y in LR {
            thorn(m, o + x * y * s * 0.44, o + x * y * s * 1.34 - w * s * 0.42, z * s * 0.28, w * s * 0.34, k.bone, k.tint.scale(0.94));
        }
        thorn(m, o + z * s * 0.38, o + z * s * 1.62 - w * s * 0.66, x * s * 0.26, w * s * 0.40, k.bone, k.tint.scale(0.9));
    }
    m.horn(&[at(0.0).into(), at(0.5).into(), at(1.0).into()], &[big[0] * 0.36, big[0] * 0.34, big[1] * 0.4], 4, "rubber", RUB);
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let u = Coat::of(&k);
    // (it is lit as well while somebody has it going)
    let on = f > 0.5 || f == GOING;
    foot(m, &k, &u, on);
    m.joint(LIFT, [0.0, SEAT.y, 24.0], |m| {
        back(m, &k, &u);
        collar(m, &k, &u, on);
        flower(m, &k, &u, on);
        limb(m, &k, &u, ARM, [SHOULDER, ELBOW, WRIST], |m| fingers(m, &k));
        limb(m, &k, &u, GLASS, [Vec3::new(-SHOULDER.x, SHOULDER.y, SHOULDER.z), FELLOW[0], FELLOW[1]], |m| glass(m, &k, &u));
        reel(m, &k, &u, on);
    });
    shelf(m, &k, &u, on);
    desk(m, &k, &u, on);
    things(m, &u, on);
}

/// What it stands on: hips, and two long bones that go forward to both sides of whoever stands there. Between them there is nothing but the ground.
fn foot(m: &mut M, k: &Skin, u: &Coat, on: bool) {
    m.lathe([0.0, 0.0, 25.0], [0.0, 1.0, 0.0], &[[13.0, 0.0], [13.0, 2.4], [9.0, 4.6], [5.2, 9.0], [4.2, 14.0]], 9, k.plate, k.coat);
    column(m, Vec3::new(0.0, 9.0, 25.0), Vec3::new(0.0, 105.0, 25.0), 9, [7.6, 5.6], Vec3::Z, 2.6, k);
    for q in LR {
        m.horn(&[[q * 2.0, 13.0, 24.0], [q * 11.0, 19.6, 22.0], [q * 16.4, 15.0, 18.0], [q * 14.0, 8.6, 13.0]], &[4.8, 3.2, 2.8, 1.8], 5, k.bone, k.tint);
        m.horn(&[[q * 5.0, 6.0, 23.0], [q * 17.0, 7.6, 13.0], [q * 24.0, 6.4, -4.0], [q * 27.0, 5.0, -22.0], [q * 28.0, 4.4, -35.0]], &[4.4, 3.5, 2.4, 2.1, 3.1], 6, k.bone, k.tint.scale(0.96));
        // on castors: it is brought to people
        m.round([q * 27.8 - 1.2, 2.2, -31.0], [q * 27.8 + 1.2, 2.2, -31.0], 2.2, 2.2, 7, "rubber", RUB);
    }
    // ---- where others have stood. (It is worn, and not by one pair of shoes)
    disc(m, Vec3::Y * 0.10, Vec3::Y, 12.6, 12, "rubber", hx(0x5A5A62));
    for q in LR {
        m.mat(q * 3.4, 0.16, -1.0, 4.2, 10.4, -q * 5.0, "asphalt", hx(0x8A8480));
    }
    // ---- a bowl, for what is left in a bottle; and a little of it is always left in the bowl
    let b = BOWL;
    m.lathe(b.into(), [0.0, 1.0, 0.0], &[[2.4, 0.2], [4.9, 4.4], [4.4, 4.5], [2.0, 1.4], [0.0, 1.4]], 8, u.shell.0, u.shell.1);
    m.glow = on;
    disc(m, b + Vec3::Y * 1.8, Vec3::Y, 2.4, 8, u.honey, u.ghost.scale(0.8));
    m.glow = false;
    // (what is swept up at the end of the day)
    for (i, (x, z, c)) in [(-15.0f32, 8.0f32, 0x8A5A30u32), (-16.4, -9.0, 0xC8A060), (16.0, 2.0, 0xB04020)].into_iter().enumerate() {
        let o = Vec3::new(x, 0.3, z);
        let d = way(40.0 + 70.0 * i as f32);
        thorn(m, o, o + d * 4.4 + Vec3::Y * 0.7, d.cross(Vec3::Y) * 1.3, Vec3::Y * 0.28, "hair", hx(c));
        thorn(m, o + d * 1.2, o - d * 3.0 + d.cross(Vec3::Y) * 1.4 + Vec3::Y * 0.5, d.cross(Vec3::Y) * 1.0, Vec3::Y * 0.28, "hair", hx(c).scale(0.8));
    }
}

/// What goes up and down on the column: a saddle, two collar bones, a few ribs, and whatever holds the rest of it.
fn back(m: &mut M, k: &Skin, u: &Coat) {
    let y = SEAT.y;
    m.taper([0.0, y - 7.0, 22.0], [0.0, y + 13.0, 22.0], [10.0, 9.0], [14.0, 8.0], 0.0, k.plate, k.coat);
    m.taper([0.0, y + 11.0, 22.0], [0.0, y + 25.4, 23.0], [10.0, 6.6], [4.6, 5.0], 0.0, k.plate, k.coat);
    for q in LR {
        m.horn(&[[q * 2.0, y + 11.6, 18.6], [q * 8.0, y + 11.0, 17.6], [SHOULDER.x * q, SHOULDER.y, SHOULDER.z]], &[1.8, 1.5, 2.6], 5, k.bone, k.tint);
        // two ribs to each side, and they stop short
        for i in 0..2 {
            let h = y + 5.4 - 6.8 * i as f32;
            m.horn(&[[q * 4.0, h, 20.0], [q * 11.4, h - 0.6, 20.0], [q * 14.4, h - 2.4, 15.0], [q * 12.6, h - 4.6, 10.0]], &[1.5, 1.4, 1.1, 0.35], 4, k.bone, k.tint.scale(0.94));
        }
    }
    // what the thread runs over
    m.horn(&[[7.0, y - 5.0, 21.0], [14.0, y - 6.6, 17.0], [PULLEY.x, PULLEY.y - 1.2, PULLEY.z + 0.6]], &[1.5, 1.0, 0.8], 4, k.bone, k.tint);
    m.round([PULLEY.x, PULLEY.y - 0.4, PULLEY.z - 1.0], [PULLEY.x, PULLEY.y - 0.4, PULLEY.z + 1.0], 1.9, 1.9, 7, u.trim.0, u.trim.1);
}

/// Two hands under a chin.
fn collar(m: &mut M, k: &Skin, u: &Coat, on: bool) {
    let [x, y, z] = SEAT.to_array();
    for q in LR {
        m.horn(&[[q * 4.0, y - 3.4, 18.6], [q * 5.4, y - 2.6, 13.0], [q * 4.4, y - 1.6, 8.4]], &[1.5, 1.1, 1.3], 4, k.joint, W);
    }
    m.horn(&[[-7.4, y - 1.8, 3.4], [-5.2, y - 1.8, 7.4], [0.0, y - 1.8, 9.2], [5.2, y - 1.8, 7.4], [7.4, y - 1.8, 3.4]], &[0.8, 1.2, 1.4, 1.2, 0.8], 4, u.trim.0, u.trim.1);
    m.joint(RING, [x, y, z], |m| {
        m.round([0.0, y - 2.4, 6.6], [0.0, y + 0.4, 6.6], 1.4, 1.2, 6, u.trim.0, u.trim.1);
        if on {
            m.glow(0.0, y + 0.4, 6.6, 1.0, 0.5, 1.0, "lamp_white", k.eye);
        }
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(HALF[i], [0.0, y - 1.0, 6.4], |m| {
                let at = |a: f32, r: f32, h: f32| { let d = way(180.0 - q * a); Vec3::new(d.x * r, y + h, d.z * r) };
                let arc = |r: f32, h: f32| (0..=5).map(|n| at(4.0 + n as f32 * 34.0, r, h)).collect::<Vec<_>>();
                let mid = Vec3::new(q * 4.0, y - 1.0, 0.0);
                sheet(m, &[arc(2.3, -0.3), arc(5.7, 0.0)], mid - Vec3::Y * 9.0, "leather", hx(0xB09484));
                sheet(m, &[arc(5.7, 0.0), arc(6.2, -1.8)], mid - Vec3::Y * 1.0, u.trim.0, u.trim.1);
                sheet(m, &[arc(6.2, -1.8), arc(2.5, -1.4)], mid + Vec3::Y * 9.0, k.joint, W);
            });
        }
    });
}
/// The end of one half of it, where one would take hold of that.
fn clasp(q: f32) -> Vec3 {
    let d = way(180.0 - q * 150.0);
    SEAT + Vec3::new(d.x * 6.2, -0.8, d.z * 6.2)
}

/// A neck in two lengths, and what is on the end of that.
fn flower(m: &mut M, k: &Skin, u: &Coat, on: bool) {
    let (a, b, c) = (NAPE, BEND, CROWN);
    m.joint(NECK[0], a.into(), |m| {
        m.round([a.x - 3.4, a.y, a.z], [a.x + 3.4, a.y, a.z], 2.7, 2.7, 6, k.joint, W);
        column(m, a, b, 4, [4.8, 4.0], Vec3::new(0.0, 0.34, 0.94), 1.4, k);
        m.joint(NECK[1], b.into(), |m| {
            m.round([b.x - 2.7, b.y, b.z], [b.x + 2.7, b.y, b.z], 2.1, 2.1, 6, k.joint, W);
            column(m, b, c + Vec3::new(0.0, 5.4, 1.6), 3, [3.8, 3.0], Vec3::new(0.0, 0.76, -0.64), 0.8, k);
            m.joint(NECK[2], c.into(), |m| hood(m, u, on));
        });
    });
}
fn hood(m: &mut M, u: &Coat, on: bool) {
    let c = CROWN;
    // ---- a bud, and in the middle of it something to look with
    m.lathe(c.into(), [0.0, 1.0, 0.0], &[[4.0, -1.2], [5.4, -0.6], [6.0, 2.2], [4.6, 6.6], [2.2, 10.0], [0.3, 13.6]], 8, u.shell.0, u.shell.1);
    m.lathe(c.into(), [0.0, -1.0, 0.0], &[[4.6, -0.4], [4.4, 2.0], [3.3, 2.2], [3.0, 1.0]], 8, u.trim.0, u.trim.1);
    disc(m, c - Vec3::Y * 1.2, Vec3::NEG_Y, 3.2, 8, "lens", W);
    // ---- a ring of light that does not go all the way round, so that one sees which way it goes
    m.joint(HALO, c.into(), |m| {
        let ring = |r: f32, h: f32, a: usize, b: usize| (a..=b).map(|i| c + way(i as f32 / 15.0 * 360.0) * r + Vec3::Y * h).collect::<Vec<_>>();
        let (t, h) = lit(u, on);
        m.glow = on;
        sheet(m, &[ring(6.4, -1.6, 0, 11), ring(7.4, -2.2, 0, 11), ring(7.8, -1.2, 0, 11)], c + Vec3::Y * 4.0, t, h);
        m.glow = false;
        sheet(m, &[ring(6.4, -1.6, 11, 15), ring(7.4, -2.2, 11, 15), ring(7.8, -1.2, 11, 15)], c + Vec3::Y * 4.0, u.trim.0, u.trim.1);
        sheet(m, &[ring(7.8, -1.2, 0, 15), ring(6.4, -1.6, 0, 15)], c - Vec3::Y * 9.0, u.trim.0, u.trim.1);
    });
    for i in 0..8 {
        leaf(m, u, i, on);
    }
}
fn lit(u: &Coat, on: bool) -> (&'static str, Rgb) {
    if on { ("wax", u.comb) } else { ("glass_dark", W) }
}
/// How far open one is as it is drawn.
fn drawn(i: usize) -> f32 {
    if i == BEHIND { LEAST } else { 1.0 }
}
/// One petal: a root and an end, each with an outside, an inside, and its part of a comb.
fn leaf(m: &mut M, u: &Coat, i: usize, on: bool) {
    let (d, axis) = petal(i);
    let (hinge, knuckle) = ([ROOT[0][0], ROOT[0][1]], [END[0][0], END[0][1]]);
    // from how it hangs when it is shut to how it is drawn: the end of it about the knuckle first, and then all of it about the hinge
    let at = |p: [f32; 2], w: f32, tip: bool| { let [r, h] = swung(if tip { swung(p, knuckle, CURL * drawn(i)) } else { p }, hinge, WIDE * drawn(i)); CROWN + d * r + Vec3::Y * h + axis * w };
    let part = |m: &mut M, rows: &[[f32; 3]; 4], tip: bool| {
        // which way is out, at each of them
        let out = |n: usize| { let (a, b) = (rows[n.saturating_sub(1)], rows[(n + 1).min(3)]); let l = (b[0] - a[0]).hypot(b[1] - a[1]); [-(b[1] - a[1]) / l, (b[0] - a[0]) / l] };
        let line = |n: usize, side: f32, by: f32| { let [r, h, w] = rows[n]; let o = out(n); at([r + o[0] * by, h + o[1] * by], side * w * 0.5, tip) };
        let keel = |n: usize| 1.6 * (rows[n][2] / 9.6).min(1.0);
        let skin = |by: f32| (0..4).map(|n| vec![line(n, -1.0, 0.0), line(n, 0.0, keel(n) + by), line(n, 1.0, 0.0)]).collect::<Vec<_>>();
        let (inner, outer) = (at([3.0, -13.0], 0.0, tip), at([26.0, -13.0], 0.0, tip));
        sheet(m, &skin(0.0), inner, u.shell.0, u.shell.1);
        sheet(m, &skin(-1.3), outer, u.lining.0, u.lining.1);
        // ---- the comb: a gum of light, and the teeth in it
        let (t, c) = lit(u, on);
        m.glow = on;
        let gum = |n: usize, side: f32| line(n, side * 0.6 / (rows[n][2] * 0.5), keel(n) - 1.5);
        sheet(m, &(if tip { 0..=2 } else { 1..=3 }).map(|n| vec![gum(n, -1.0), gum(n, 1.0)]).collect::<Vec<_>>(), outer, t, c);
        for (i, q) in if tip { [0.35f32, 1.0, 1.7] } else { [1.15f32, 1.85, 2.6] }.into_iter().enumerate() {
            let n = q as usize;
            let (a, b, e, o) = (rows[n], rows[n + 1], q - q.floor(), out(n));
            let r = [a[0] + (b[0] - a[0]) * e, a[1] + (b[1] - a[1]) * e];
            let p = |along: f32, by: f32| at([r[0] + o[0] * by - o[1] * along, r[1] + o[1] * by + o[0] * along], 0.0, tip);
            // (by turns to one side and to the other)
            let side = if (i + tip as usize) % 2 == 0 { 1.9 } else { -1.9 } * (1.0 - 0.3 * tip as u8 as f32 * q);
            thorn(m, p(0.0, 0.1), p(0.0, -if tip { 3.6 - 0.9 * q } else { 3.4 }) + axis * side, p(0.8, 0.1) - p(0.0, 0.1), axis * 0.85, t, c);
        }
        m.glow = false;
    };
    m.joint(PETAL + i as u8, at(hinge, 0.0, false).into(), |m| {
        part(m, &ROOT, false);
        let n = at(knuckle, 0.0, false);
        m.joint(TIP + i as u8, n.into(), |m| {
            // (a pin through it, on the outside, so that the light goes on over it)
            let o = at([knuckle[0] + 0.75, knuckle[1]], 0.0, false);
            m.taper((o - axis * 4.7).into(), (o + axis * 4.7).into(), [1.5, 1.5], [1.5, 1.5], 45.0, u.trim.0, u.trim.1);
            part(m, &END, true);
        });
    });
}

/// An arm, long and thin: a ball in a cup, one bone, a pin, two bones, and whatever is on the end of them.
fn limb(m: &mut M, k: &Skin, u: &Coat, [i, j, n]: [u8; 3], [a, b, c]: [Vec3; 3], end: impl FnOnce(&mut M)) {
    let side = (b - a).cross(c - b).normalize_or(Vec3::X);
    let p = |v: Vec3| v.to_array();
    m.joint(i, p(a), |m| {
        m.round(p(a - side * 2.4), p(a + side * 2.4), 2.5, 2.5, 6, k.joint, W);
        let (d, l) = ((b - a).normalize(), (b - a).length());
        m.horn(&[p(a), p(a + d * 3.4), p(a + d * l * 0.5), p(b - d * 3.0), p(b)], &[1.5, 2.1, 1.15, 1.7, 1.4], 5, k.bone, k.tint);
        // what pulls it, along the inside
        let o = side.cross(d);
        m.horn(&[p(a + d * 2.0 + o * 1.8), p(a + d * l * 0.42 + o * 2.6), p(b - d * 1.0 + o * 1.4)], &[0.6, 1.1, 0.5], 4, "bio_sinew", hx(0x9A8A8A));
        m.joint(j, p(b), |m| {
            m.round(p(b - side * 2.2), p(b + side * 2.2), 1.7, 1.7, 6, u.trim.0, u.trim.1);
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
/// Which way the fingers point as they are drawn, and which way the palm looks; and so far it is from the wrist to what is between the tips of them.
const FINGER: Vec3 = Vec3::new(-0.15, 0.96, -0.22);
const PALM: Vec3 = Vec3::new(-0.86, 0.0, 0.50);
const PINCH: f32 = 8.6;
fn fingers(m: &mut M, k: &Skin) {
    let (f, n) = (FINGER.normalize(), PALM.reject_from(FINGER).normalize());
    let s = f.cross(n);
    let at = |a: f32, b: f32, c: f32| (WRIST + f * a + s * b + n * c).to_array();
    let pale = k.tint.scale(1.08);
    // the back of it: two long bones that spread, and a plate over them
    for q in LR {
        m.taper(at(0.2, q * 0.6, -0.1), at(4.8, q * 1.5, -0.5), [1.3, 1.5], [1.2, 1.3], turn_to(f, s), k.bone, pale);
    }
    m.taper(at(0.8, 0.0, -1.0), at(4.0, 0.0, -1.4), [1.6, 0.5], [2.8, 0.4], turn_to(f, s), k.plate, k.coat);
    m.joint(FINGERS, at(4.4, 0.0, -0.4), |m| {
        for q in LR {
            m.horn(&[at(4.2, q * 1.5, -0.5), at(7.2, q * 1.6, -1.3), at(9.6, q * 1.3, -0.3), at(11.4, q * 0.8, 1.3)], &[0.95, 0.74, 0.64, 0.26], 4, k.bone, pale);
        }
    });
    m.joint(THUMB, at(1.8, 0.0, 0.6), |m| m.horn(&[at(1.6, 0.0, 0.4), at(4.4, 0.3, 2.6), at(7.4, 0.2, 2.7), at(9.4, 0.0, 1.3)], &[1.05, 0.82, 0.66, 0.26], 4, k.bone, pale));
}
/// Along the handle of the other thing, from the glass to the nib, as it is drawn; which way the glass looks; and how far each of them is from the hand.
const STEM: Vec3 = Vec3::new(-0.36, -0.80, -0.47);
const SEES: Vec3 = Vec3::new(0.22, 0.10, -0.97);
const NIB: f32 = 11.0;
const PANE: f32 = 12.0;
/// It writes with one end of it, and shows them with the other.
fn glass(m: &mut M, k: &Skin, u: &Coat) {
    let d = STEM.normalize();
    let n = SEES.reject_from(d).normalize();
    let s = d.cross(n);
    let at = |a: f32, b: f32, c: f32| FELLOW[1] + d * a + s * b + n * c;
    let p = |v: Vec3| v.to_array();
    for i in 0..2 {
        // (two fingers round the stem)
        let a = -1.2 + 2.2 * i as f32;
        m.horn(&[p(at(a, -1.8, -0.9)), p(at(a, 0.0, 1.7)), p(at(a - 0.3, 1.5, -0.6))], &[0.85, 0.75, 0.45], 4, k.bone, k.tint.scale(1.06));
    }
    m.horn(&[p(at(-6.2, 0.0, 0.0)), p(at(-3.0, 0.0, 0.0)), p(at(3.0, 0.0, 0.0)), p(at(7.4, 0.0, 0.0))], &[0.6, 0.95, 0.7, 0.9], 5, u.trim.0, u.trim.1);
    thorn(m, at(7.2, 0.0, 0.0), at(NIB, 0.0, 0.0), s * 0.8, n * 0.8, "brushed", W);
    // ---- an oval, a little longer than it is broad
    let rim = |r: f32, c: f32| (0..=10).map(|i| { let (x, y) = (i as f32 / 10.0 * TAU).sin_cos(); at(-PANE - y * r * 1.24, x * r, c) }).collect::<Vec<_>>();
    let o = at(-PANE, 0.0, 0.0);
    sheet(m, &[rim(4.4, 0.6), rim(5.3, 0.5), rim(5.4, -0.6), rim(4.0, -1.0)], o, u.trim.0, u.trim.1);
    let (a, b) = (rim(4.5, 0.42), rim(4.1, -0.95));
    m.faces(o, Vec3::splat(4.0), Quat::IDENTITY, "ceramic", hx(0x6E8AA4), (0..10).step_by(2).map(|i| (facing([at(-PANE, 0.0, 0.42), a[i + 2], a[i + 1], a[i]], o - n * 9.0), 0.0)));
    m.faces(o, Vec3::splat(4.0), Quat::IDENTITY, "cast_black", hx(0xB0A8A0), (0..10).step_by(2).map(|i| (facing([at(-PANE, 0.0, -1.5), b[i], b[i + 1], b[i + 2]], o + n * 9.0), 0.0)));
    // (somebody has put a photograph in the frame, to help. It is not known of whom)
    let c = |x: f32, y: f32| p(at(-PANE + 3.0 - y * 1.9, -2.7 + x * 1.7, 0.74 + 0.1 * y));
    m.decal([c(1.0, 1.0), c(1.0, -1.0), c(-1.0, -1.0), c(-1.0, 1.0)], "art_face", W);
}

/// What it is wound on.
fn reel(m: &mut M, k: &Skin, u: &Coat, on: bool) {
    let o = REELED;
    m.horn(&[[4.0, SEAT.y + 14.0, 22.4], [14.0, SEAT.y + 20.6, 23.0], [23.0, o.y - 0.6, 18.0], [o.x, o.y, o.z + 3.0]], &[2.0, 1.5, 1.4, 1.6], 5, k.bone, k.tint);
    m.joint(REEL, o.into(), |m| {
        m.round([o.x, o.y, o.z + 3.6], [o.x, o.y, o.z - 3.2], 1.5, 1.3, 6, "brushed", W);
        m.round([o.x, o.y, o.z + 2.4], [o.x, o.y, o.z + 1.5], 8.4, 8.6, 10, u.trim.0, u.trim.1);
        m.lathe([o.x, o.y, o.z], [0.0, 0.0, -1.0], &[[7.3, 1.6], [8.6, 1.6], [8.6, 2.6], [7.3, 2.6]], 10, u.trim.0, u.trim.1);
        for i in 0..3 {
            let d = Quat::from_rotation_z(i as f32 * TAU / 3.0 + 0.4) * Vec3::Y;
            m.taper((o + d * 1.0 - Vec3::Z * 2.1).into(), (o + d * 7.9 - Vec3::Z * 2.1).into(), [1.7, 0.9], [1.0, 0.9], turn_to(d, Vec3::Z.cross(d)), u.trim.0, u.trim.1);
        }
    });
    m.joint(FLEECE, o.into(), |m| {
        m.glow = on;
        m.lathe(o.into(), [0.0, 0.0, -1.0], &[[0.0, -1.3], [7.4, -1.3], [7.4, 1.4], [0.0, 1.4]], 10, "hair", u.ghost);
        m.glow = false;
    });
}

/// Three jaws, one over another, and the teeth in them are bottles.
fn shelf(m: &mut M, k: &Skin, u: &Coat, on: bool) {
    let (x, z) = (31.0f32, 3.0f32);
    m.horn(&[[27.0, 4.0, 6.0], [31.0, 12.0, 11.0], [32.0, 28.0, 12.4], [31.4, 44.0, 11.6], [32.0, 54.0, 13.0]], &[2.6, 2.4, 1.8, 1.9, 0.6], 5, k.bone, k.tint);
    for r in 0..3 {
        let y = 16.0 + 15.0 * r as f32;
        let at = |a: f32, w: f32, h: f32| { let d = way(a); [x + d.x * w, y + h, z + d.z * w * 1.05] };
        m.horn(&[at(172.0, 8.6, 3.4), at(118.0, 8.0, 0.4), at(60.0, 7.2, -0.8), at(0.0, 7.2, -1.1), at(-60.0, 7.2, -0.8), at(-118.0, 8.0, 0.4), at(-172.0, 8.6, 3.4)], &[1.7, 1.5, 1.5, 1.7, 1.5, 1.5, 1.7], 4, k.bone, k.tint);
        for (i, a) in [-104.0f32, -52.0, 0.0, 52.0, 104.0].into_iter().enumerate() {
            if r == 2 && i == 1 {
                // (that is where the one goes that it is about)
                continue;
            }
            // half of them have something in them that still shines a little
            let d = m.s.h((40 + r * 5 + i) as i64);
            let still = if on && d < 0.5 { 0.3 + 1.4 * d } else { 0.0 };
            let h = 7.8 + 2.4 * m.s.h((70 + r * 5 + i) as i64);
            vial(m, Vec3::from(at(a, 7.0, 0.5)), h, u, still, a);
        }
    }
    // pegs
    m.bar([24.4, 45.6, 5.0], [HOOKED.x - 0.4, HOOKED.y + 3.6, HOOKED.z], 0.7, u.trim.0, u.trim.1);
    m.bar([24.0, 30.4, 8.0], [KEYED.x - 0.6, KEYED.y + 1.0, KEYED.z], 0.7, u.trim.0, u.trim.1);
}
/// One of them, with a cork in it, and a label.
fn vial(m: &mut M, o: Vec3, h: f32, u: &Coat, still: f32, a: f32) {
    let r = 1.75;
    let ring = |r: f32, y: f32, n: usize| (0..=n).map(|i| o + way(i as f32 / n as f32 * 360.0 + a) * r + Vec3::Y * y).collect::<Vec<_>>();
    m.glow = still > 0.0;
    sheet(m, &[ring(r, 0.0, 5), ring(r, h * 0.62, 5), ring(r * 0.45, h * 0.80, 5)], o + Vec3::Y * h * 0.4, "wax", if still > 0.0 { u.ghost.scale(still) } else { hx(0x4C4842) });
    m.glow = false;
    m.taper((o + Vec3::Y * h * 0.77).into(), (o + Vec3::Y * h).into(), [1.4, 1.4], [1.9, 1.9], a, "cork", W);
    let d = way(a);
    let (c, w) = (o + Vec3::Y * h * 0.34 + d * (r + 0.1), Vec3::Y.cross(d) * 1.3);
    m.decal([c - w + Vec3::Y * 1.5, c - w - Vec3::Y * 1.5, c + w - Vec3::Y * 1.5, c + w + Vec3::Y * 1.5].map(|v| v.to_array()), "paper", hx(0xE8DCC0));
}

/// Where it takes down what they say. The paper comes off a roll, over a board, and hangs down over the edge of that.
fn desk(m: &mut M, k: &Skin, u: &Coat, on: bool) {
    let (o, d) = (BOARD, DOWN.normalize());
    let up = Vec3::X.cross(d);
    let at = |x: f32, a: f32, h: f32| (o + Vec3::X * x + d * a + up * h).to_array();
    m.horn(&[[-25.4, 5.0, -12.0], [-28.6, 13.0, -5.0], [-27.4, 25.0, 0.0], [-27.0, 34.0, -2.0]], &[2.8, 1.8, 1.5, 2.2], 5, k.bone, k.tint);
    for q in LR {
        m.horn(&[[-27.0 + q * 0.8, 31.0, -1.6], [-27.0 + q * 4.6, 35.4, -4.0], at(q * 4.6, 2.0, -0.4)], &[1.5, 1.1, 1.3], 4, k.bone, k.tint);
    }
    m.taper(at(0.0, -6.2, 0.0), at(0.0, 5.8, 0.0), [10.6, 1.1], [12.4, 1.0], turn_to(d, Vec3::X), u.shell.0, u.shell.1);
    m.decal([at(3.0, -5.6, 0.68), at(3.0, 5.6, 0.68), at(-3.0, 5.6, 0.68), at(-3.0, -5.6, 0.68)], "ledger_page", W);
    m.round(at(-3.6, -7.0, 1.4), at(3.6, -7.0, 1.4), 2.0, 2.0, 7, "paper", hx(0xE8E0D0));
    for q in LR {
        m.taper(at(q * 4.4, -7.4, -1.6), at(q * 4.4, -6.8, 2.6), [0.9, 2.6], [0.9, 1.4], 0.0, u.trim.0, u.trim.1);
    }
    m.taper(at(-6.6, 6.2, 0.1), at(6.6, 6.2, 0.1), [1.6, 1.6], [1.6, 1.6], 0.0, u.trim.0, u.trim.1);
    m.joint(LABEL, LIP.into(), |m| {
        let [x, y, z] = LIP.to_array();
        m.film([[x + 3.0, y, z], [x + 3.0, y - 10.0, z], [x - 3.0, y - 10.0, z], [x - 3.0, y, z]], "ledger_page", W);
    });
    if on {
        m.glow(o.x + 4.6, o.y - 2.8, o.z - 3.4, 0.9, 0.9, 0.9, "lamp_white", k.eye);
    }
    // ---- a spike, and what those have said who were not worth a bottle
    let c = Vec3::from(at(-4.6, -3.6, 0.5));
    m.bar(c.into(), (c + Vec3::Y * 7.0).into(), 0.4, "brushed", W);
    for i in 0..4 {
        let h = m.s.h(300 + i);
        m.r(c.x + 0.8 * h - 0.4, c.y + 1.0 + 0.9 * i as f32, c.z + 0.5 * h, 4.2, 0.3, 2.6, [8.0 * h - 4.0, 60.0 * h, 5.0 - 9.0 * h], "paper", hx(0xE8DCC0).scale(0.86 + 0.14 * h));
    }
}

/// What it takes into its hand, and what runs from one thing to another.
fn things(m: &mut M, u: &Coat, on: bool) {
    // ---- the bottle that is next
    let o = BOTTLED;
    let up = |h: f32| (o + Vec3::Y * h).to_array();
    m.joint(BOTTLE, o.into(), |m| {
        m.joint(FILL, up(-7.4), |m| {
            m.glow = on;
            m.horn(&[up(-7.4), up(-2.4)], &[1.75], 6, u.honey, u.ghost);
            m.glow = false;
        });
        m.horn(&[up(-7.9), up(-2.6), up(-1.0), up(1.0)], &[2.2, 2.2, 0.95, 1.15], 6, "glass", W);
        let d = Vec3::NEG_Z * 2.3 - Vec3::Y * 5.2;
        m.decal([[1.6, 1.8], [1.6, -1.8], [-1.6, -1.8], [-1.6, 1.8]].map(|[x, y]| (o + d + Vec3::new(x, y, 0.0)).to_array()), "ledger_page", hx(0xE0D4B8));
    });
    // ---- a hook, as fine as one for lace
    let h = HOOKED;
    m.joint(HOOK, h.into(), |m| {
        let at = |a: f32, b: f32| (h + Vec3::new(0.0, a, b)).to_array();
        m.horn(&[at(3.0, 0.0), at(-3.0, 0.0), at(-9.0, 0.0), at(-10.6, -0.7), at(-9.6, -1.7)], &[0.75, 0.55, 0.28, 0.22, 0.08], 4, "brushed", IVORY);
        m.round(at(3.4, 0.0), at(1.4, 0.0), 1.0, 1.0, 5, u.trim.0, u.trim.1);
    });
    // ---- a key, like the one of a clock, with a boss to it that fits a place at the back of a neck
    let h = KEYED;
    m.joint(KEY, h.into(), |m| {
        let at = |a: f32, b: f32| (h + Vec3::new(b, a, 0.0)).to_array();
        m.lathe(at(-7.0, 0.0), [0.0, 1.0, 0.0], &[[1.0, -2.4], [3.1, -0.6], [3.3, 1.2], [1.1, 2.4]], 7, u.trim.0, u.trim.1);
        m.taper(at(-5.0, 0.0), at(1.0, 0.0), [1.5, 1.5], [1.3, 1.3], 45.0, u.trim.0, u.trim.1);
        for q in LR {
            let ear = |a: f32| { let (s, c) = a.to_radians().sin_cos(); at(0.4 + 2.5 * s, q * (4.0 - 3.4 * c)) };
            m.horn(&[ear(0.0), ear(60.0), ear(120.0), ear(180.0), ear(240.0), ear(300.0), ear(360.0)], &[0.8], 3, u.trim.0, u.trim.1);
        }
    });
    for id in THREAD {
        m.joint(id, PULLEY.into(), |m| {
            m.glow = on;
            m.taper(PULLEY.into(), (PULLEY + Vec3::Y * 10.0).into(), [0.42, 0.42], [0.42, 0.42], 0.0, "wax", u.ghost);
            m.glow = false;
        });
    }
}

// ---------------------------------------------------------------------------------------- who is in it

/// Whoever it has; or, if it has nobody, a head with nobody in it.
fn load(c: &Cue) -> Cargo {
    c.load.unwrap_or(Cargo { soul: c.seats[0].here, awake: c.seats[0].awake > 0.5, fear: c.seats[0].fear, ..Cargo::only_head() })
}
fn anybody(c: &Cue) -> bool {
    c.load.is_some() || c.seats[0].here
}
fn body(l: &Cargo) -> bool {
    l.sort == Sort::Body
}
/// How frightened, from where it begins to be worth doing something about it.
fn fright(l: &Cargo) -> f32 {
    if l.soul && l.awake { ease(((l.fear - 0.3) / 0.6).clamp(0.0, 1.0)) } else { 0.0 }
}
fn voice(c: &Cue) -> f32 {
    c.voice.max(c.seats[0].voice).clamp(0.0, 1.0)
}
/// Whoever stands there and looks on, by how near they are: nothing at all from five metres.
fn near(c: &Cue) -> f32 {
    c.eye.map_or(0.0, |e| 1.0 - ease(((e.x.hypot(e.z) - 84.0) / 76.0).clamp(0.0, 1.0)))
}
/// How high the end of the neck is. Whoever stands there stands on their own feet, as long as nothing is done to them; and whoever is too short for it is lifted.
fn high(c: &Cue) -> f32 {
    let l = load(c);
    if !anybody(c) {
        // (it holds it a little lower, and brings it up, and lowers it again)
        return SEAT.y - 1.6 + 1.2 * c.sway(0.09, 0.0);
    }
    if !body(&l) {
        return SEAT.y + 0.22 * c.sway(0.21, 0.0);
    }
    let (long, work) = (l.long(), l.long().max(40.0));
    match c.beat.what { IDLE => long, COME | FETCH => long + (work - long) * c.from(0.35, 1.0), SHELVE | LEAVE | HANG | DONE => work + (long - work) * c.from(0.3, 0.92), _ => work }
}
fn neck(c: &Cue) -> Vec3 {
    Vec3::Y * high(c)
}

// ---------------------------------------------------------------------------------------- how it stands

/// Whatever can go from one way of standing to another.
trait Goes: Copy {
    fn to(self, o: Self, k: f32) -> Self;
}
impl Goes for f32 {
    fn to(self, o: f32, k: f32) -> f32 { self + (o - self) * k }
}
/// From wherever the beat before has left it to there, between two moments of this one. So nothing needs to know what came before it.
fn go<T: Goes>(c: &Cue, part: fn(&Cue) -> T, to: T, a: f32, b: f32) -> T {
    let k = c.from(a, b);
    if k >= 1.0 { to } else { was(c, part).to(to, k) }
}
/// How that stood at the end of the beat before.
fn was<T: Goes>(c: &Cue, part: fn(&Cue) -> T) -> T {
    part(&Cue { beat: c.was, was: Beat::new(IDLE, 6.0), k: 1.0, ..*c })
}
/// And how it stands when nothing is going on: for whatever goes back to that.
fn idle<T: Goes>(c: &Cue, part: fn(&Cue) -> T) -> T {
    let rest = Beat::new(IDLE, 6.0);
    part(&Cue { beat: rest, ..*c })
}

/// The flower: where its middle is, from the end of the neck; which way it looks; how far open every petal is at the root, and at the knuckle; and how far the light
/// in it is on its way from the middle to the edge, and how large.
#[derive(Clone, Copy)]
struct Bloom {
    at: Vec3,
    to: Vec3,
    open: [f32; 8],
    curl: [f32; 8],
    halo: [f32; 2],
}
impl Goes for Bloom {
    fn to(self, o: Bloom, k: f32) -> Bloom {
        let f = |a: f32, b: f32| a + (b - a) * k;
        Bloom { at: self.at.lerp(o.at, k), to: self.to.lerp(o.to, k), open: std::array::from_fn(|i| f(self.open[i], o.open[i])), curl: std::array::from_fn(|i| f(self.curl[i], o.curl[i])), halo: [f(self.halo[0], o.halo[0]), f(self.halo[1], o.halo[1])] }
    }
}
impl Bloom {
    /// All of them the same.
    fn all(at: Vec3, to: Vec3, open: f32, curl: f32) -> Bloom {
        Bloom { at, to: to.normalize_or(Vec3::NEG_Y), open: [open; 8], curl: [curl; 8], halo: [0.0, 1.0] }
    }
    /// The same, but for a few.
    fn but(mut self, some: &[usize], open: f32, curl: f32) -> Bloom {
        for i in some {
            (self.open[*i], self.curl[*i]) = (open, curl);
        }
        self
    }
    fn halo(self, drop: f32, big: f32) -> Bloom {
        Bloom { halo: [drop, big], ..self }
    }
    fn shut(up: f32) -> Bloom {
        Bloom::all(Vec3::Y * (SHUT + up), Vec3::NEG_Y, 0.0, 0.0)
    }
}
/// It begins slowly, and stops against something; and gives once, a very little.
fn falls(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    if k < 0.74 { (k / 0.74).powf(1.7) } else { 1.0 - 0.045 * hump((k - 0.74) / 0.26) }
}
/// In what order they shut, by their places from the front: the one before the face is always the last.
const ORDER: [[f32; 8]; 5] = [[7.0, 6.0, 5.0, 4.0, 0.0, 1.0, 2.0, 3.0], [7.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0], [7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0], [7.0, 5.0, 3.4, 1.6, 0.0, 1.6, 3.4, 5.0], [7.0, 5.0, 0.0, 2.0, 6.0, 4.0, 1.0, 3.0]];
/// How far open the last one stays until it is time.
const AJAR: f32 = 0.40;
/// Which way somebody looks who has been turned by so much; and a place said from their neck as they themselves would say it.
fn theirs(c: &Cue, v: Vec3) -> Vec3 {
    neck(c) + facing_so(c) * v
}
fn bloom(c: &Cue) -> Bloom {
    let l = load(c);
    let n = neck(c);
    let wave = |i: usize, much: f32| much * c.sway(0.16, i as f32 / 8.0);
    let over = Bloom::all(Vec3::new(0.0, 33.0, 0.6), Vec3::new(0.0, -1.0, -0.10), 0.86, 0.8);
    let toward = |from: Vec3, at: Vec3, much: f32| (at - n - from).normalize_or(Vec3::NEG_Y) * much + Vec3::NEG_Y * (1.0 - much);
    match c.beat.what {
        IDLE => {
            let mut b = if !anybody(c) {
                // it hangs, and is only half open; and when somebody comes near it lifts its head, and opens, and looks at them
                let k = near(c);
                let rest = Bloom::all(Vec3::new(1.4 * c.sway(0.05, 0.0), 29.0 + 1.0 * c.sway(0.11, 0.0), -3.0), Vec3::new(0.16 * c.sway(0.041, 0.2), -1.0, -0.42), 0.60, 0.42).halo(0.0, 0.8);
                let at = Vec3::new(0.0, 36.6, -9.0);
                let look = c.eye.map_or(rest.to, |e| { let d = (e + Vec3::Y * 4.0 - n - at).normalize_or(Vec3::NEG_Z); Vec3::new(d.x.clamp(-0.5, 0.5), d.y.min(-0.22), -0.8) });
                rest.to(Bloom::all(at + Vec3::X * 3.0 * look.x, look, 0.93, 1.05), k)
            } else if !l.soul {
                // (nobody is in there. It has turned away a little)
                Bloom::all(Vec3::new(5.0, 33.0, 2.0), Vec3::new(0.45, -1.0, -0.1), 0.66, 0.5).halo(0.0, 0.6)
            } else if !l.awake {
                // a nightcap: down over them, but for the face, and hardly any light
                Bloom::all(Vec3::new(0.0, 27.4 + 0.5 * c.sway(0.12, 0.0), 1.6), Vec3::new(0.0, -1.0, 0.10), 0.15, 0.2).but(&[1, 7], 0.55, 0.5).but(&[0], 0.70, 0.8).halo(0.0, 0.45)
            } else {
                let f = fright(&l);
                let calm = Bloom::all(Vec3::new(0.7 * c.sway(0.06, 0.1), 33.6 + 0.5 * c.sway(0.13, 0.0), 1.6), Vec3::new(0.10 * c.sway(0.037, 0.0), -1.0, -0.26), 0.92, 0.9);
                // the more they are afraid the nearer it comes, and lays a petal to each side of their face
                let held = Bloom::all(Vec3::new(0.0, 29.4, 1.0), Vec3::new(0.0, -1.0, -0.16), 0.74, 0.5).but(&[2, 6], 0.13, 0.12).but(&[3, 5], 0.24, 0.2);
                let b = calm.to(held, f);
                let v = voice(c);
                // it opens a little when they speak, and it is interested in whatever they look at
                let look = c.look.map_or(Vec3::ZERO, |p| (p - n - b.at).normalize_or(Vec3::ZERO));
                Bloom { at: b.at + Vec3::Y * 0.8 * v, to: b.to + look * 0.045, open: b.open.map(|o| o + 0.05 * v), ..b }
            };
            // (one after another, like weed; and more so when it wants something)
            let much = if anybody(c) { 1.0 } else { 1.0 + 1.2 * near(c) };
            for i in 0..8 {
                b.open[i] += wave(i, 0.045 * much);
                b.curl[i] += wave(i, 0.10 * much);
            }
            b
        }
        COME => go(c, bloom, over, 0.0, 0.85),
        ASK => {
            // it lifts its hat to them. And the one in front beckons: go on
            let mut b = go(c, bloom, Bloom::all(Vec3::new(0.0, 34.4, 3.4), Vec3::new(0.0, -0.9, -0.40), 0.96, 0.9), 0.0, 0.34);
            let i = [0usize, 1, 7][(c.beat.arg % 3) as usize];
            let k = c.over(0.30, 0.42, 0.86, 1.0);
            b.open[i] += (0.62 - b.open[i]) * k;
            b.curl[i] += (0.5 + 0.55 * (c.since() * 3.4).sin() - b.curl[i]) * k;
            b
        }
        WRITE => {
            let at = Vec3::new(-3.0, 33.4, 0.4);
            go(c, bloom, Bloom::all(at, toward(at, BOARD, 0.5), 0.86, 0.8), 0.0, 0.3)
        }
        HUSH => {
            // a petal at each temple, and it does not press
            let b = go(c, bloom, Bloom::all(Vec3::new(0.0, 28.8, 0.6), Vec3::new(0.0, -1.0, -0.12), 0.74, 0.6).but(&[2, 6], 0.03, 0.08).but(&[3, 5], 0.22, 0.2), 0.0, 0.36);
            Bloom { at: b.at + Vec3::X * 1.1 * (c.since() * 1.9).sin() * c.over(0.34, 0.5, 0.9, 1.0), ..b }
        }
        FOLD => {
            let from = was(c, bloom);
            let mut b = from.to(Bloom::shut(0.0), c.from(0.0, 0.62)).halo(0.0, 1.0);
            let order = ORDER[(c.beat.arg & 7).min(4) as usize];
            for i in 0..8 {
                let a = 0.02 + order[i] * 0.10;
                let k = falls((c.k - a) / 0.26);
                let last = i == 0 && c.beat.arg & SEEN > 0;
                b.open[i] = from.open[i].to(if last { AJAR } else { 0.0 }, k);
                // (the ends of them come in after the rest)
                b.curl[i] = from.curl[i].to(if last { 0.7 } else { 0.0 }, c.from(a + 0.07, a + 0.24));
            }
            b
        }
        LAST => {
            // they look at each other. It does not go on until they have
            let mut b = Bloom::shut(0.0);
            let k = c.from(0.62, 0.92);
            // (one of two times it makes as if to, and does not yet)
            let feint = if c.die(1) < 0.5 { 0.16 * hump(c.from(0.12, 0.46)) } else { 0.0 };
            b.open[0] = (AJAR - feint) * (1.0 - k) + 0.02 * c.sway(0.5, 0.0) * (1.0 - k);
            b.curl[0] = (0.7 + 0.25 * c.sway(0.4, 0.2)) * (1.0 - c.from(0.70, 1.0));
            b
        }
        ROUND => {
            // down to the edges with it first, and then round, and up to the middle
            let (down, up) = (c.from(0.0, 0.28), c.from(0.34, 0.98));
            let mut b = go(c, bloom, Bloom::shut(0.0), 0.0, 0.2).halo(down - up, 1.0 + 0.45 * hump(((down - up) * 0.9 + 0.1).clamp(0.0, 1.0)));
            for i in 0..8 {
                b.open[i] += 0.022 * (c.since() * 7.0 - i as f32 * 0.8).sin();
            }
            b
        }
        WIND | SNAG | TUG => {
            // it draws. One sees that in all of it
            let pull = match c.beat.what { WIND => 0.35 * (c.since() * if c.beat.arg == 0 { 8.0 } else { 4.6 }).sin(), SNAG => 1.3 * tug(c), _ => 1.0 * c.from(0.1, c.beat.when) * (1.0 - c.from(c.beat.when, 1.0)) };
            let gone = if c.is(TUG) { c.from(c.beat.when - 0.02, c.beat.when + 0.10) } else { 0.0 };
            let mut b = go(c, bloom, Bloom::shut(0.0).halo(0.12, 1.1), 0.0, 0.2);
            b.at += Vec3::new(0.0, 0.5 * pull, 0.9 * pull);
            for i in 0..8 {
                b.open[i] += 0.012 * pull - if c.is(TUG) { 0.03 * c.from(0.2, c.beat.when) * (1.0 - gone) } else { 0.0 } + 0.02 * (c.since() * 9.0 + i as f32 * 2.1).sin() * (0.4 + pull.abs()) * (1.0 - gone);
            }
            // (and then there is no light in there)
            b.halo[1] *= 1.0 - 0.95 * gone;
            b
        }
        OPEN => {
            let to = over;
            let from = Bloom::shut(0.0).halo(0.12, 0.055);
            let mut b = from.to(to, c.from(0.0, 0.9));
            for i in 0..8 {
                let a = match c.beat.arg { 0 => 0.0, 1 => 0.07 * (i as f32 - 4.0).abs().max(0.0), _ => 0.05 * i as f32 };
                let a = if c.beat.arg == 1 { 0.28 - a } else { a };
                let k = c.from(a, a + 0.6);
                b.curl[i] = to.curl[i] * c.from(a, a + 0.45);
                b.open[i] = to.open[i] * k;
            }
            b
        }
        MIRROR => {
            // round to the side, where it can see both them and the glass
            let at = Vec3::new(8.0, 31.0, -5.0);
            let face = theirs(c, Vec3::new(0.0, 7.0, -5.0));
            go(c, bloom, Bloom::all(at, toward(at, face, 0.72), 0.95, 1.0).but(&[0, 7], 1.02, 1.1), 0.0, 0.5)
        }
        POUR => { let at = Vec3::new(3.0, 33.0, 0.0); go(c, bloom, Bloom::all(at, toward(at, n + Vec3::new(24.0, 10.0, -5.0), 0.34), 0.88, 0.8), 0.0, 0.4) }
        SHOW => { let at = Vec3::new(-2.0, 33.6, 1.0); go(c, bloom, Bloom::all(at, toward(at, n + Vec3::new(4.0, 7.0, -18.0), 0.6), 0.94, 1.0), 0.0, 0.4) }
        NAME => { let at = Vec3::new(-4.0, 33.0, 0.0); go(c, bloom, Bloom::all(at, toward(at, n + NAMED, 0.55), 0.86, 0.8), 0.0, 0.4) }
        TWO | SEEK | SLIP => {
            // only two of them
            let at = Vec3::new(-1.6, 28.8, 0.0);
            go(c, bloom, Bloom::all(at, toward(at, temple(c), 0.22), 0.84, 0.8).but(&[6], 0.02, 0.05).but(&[3], 0.10, 0.1).but(&[2], 0.62, 0.9), 0.0, if c.is(TWO) { 0.62 } else { 0.4 })
        }
        PICK | CUT => {
            // it bends down to it, and looks along it against the light; and one petal is enough to cut with
            let at = Vec3::new(-2.0, 30.6, -1.0);
            let mut b = go(c, bloom, Bloom::all(at, toward(at, lifted(c), 0.55), 0.86, 0.9).but(&[6], 0.02, 0.05).but(&[3], 0.10, 0.1), 0.0, 0.5);
            if c.is(CUT) {
                let k = slam(c.k / c.beat.when) * (1.0 - c.from(c.beat.when + 0.06, 0.95));
                b.open[1] = b.open[1].to(0.16, k);
                b.curl[1] = b.curl[1].to(0.0, k);
                b.open[2] = b.open[2].to(0.30, k);
                b.curl[2] = b.curl[2].to(-0.1, k);
            }
            b
        }
        DROP => { let at = Vec3::new(2.0, 32.6, 0.0); go(c, bloom, Bloom::all(at, toward(at, BOTTLED, 0.35), 0.86, 0.8), 0.0, 0.5) }
        FETCH | HOME | TURN => { let at = Vec3::new(-3.0, 33.0, -2.0); let b = go(c, bloom, Bloom::all(at, toward(at, nape(c).0, 0.30), 0.86, 0.8), 0.0, 0.6); Bloom { at: b.at + if c.is(TURN) { Vec3::Y * 0.6 * hump(c.k) } else { Vec3::ZERO }, ..b } }
        LISTEN => {
            // the two next to that ear are held like a hand behind it
            let at = Vec3::new(-2.0, 30.4, -3.0);
            go(c, bloom, Bloom::all(at, toward(at, theirs(c, Vec3::new(0.0, 6.0, -5.0)), 0.5), 0.66, 0.3).but(&[0, 1, 7], 0.5, 0.0), 0.0, 0.34)
        }
        LEAN | MIST => {
            // face to face; it puts its head on one side, and then on the other
            let d = theirs(c, Vec3::NEG_Z) - n;
            let side = d.cross(Vec3::Y);
            let q = if c.is(LEAN) { (c.k * TAU * 0.75 + if c.beat.arg == 0 { 0.0 } else { PI }).sin() } else { 0.4 };
            let at = Vec3::Y * 9.0 + d * 15.0 + side * 2.4 * q;
            let look = go(c, bloom, Bloom::all(at, -d + side * -0.16 * q + Vec3::Y * -0.10, 0.60, 0.5).halo(0.0, 0.85), 0.0, 0.46);
            if c.is(MIST) { look.to(Bloom::all(at + d * 6.0 + Vec3::Y * 5.0, -d - Vec3::Y * 0.7, 0.7, 0.6).halo(0.0, 0.85), c.from(0.0, 0.3)) } else { look }
        }
        // from now on they can say no. It has taken a step back
        BACK => go(c, bloom, Bloom::all(Vec3::new(1.0, 38.0, 6.4), Vec3::new(-0.1, -0.86, -0.5), 1.06, 1.2), 0.0, 0.5),
        _ => go(c, bloom, idle(c, bloom), 0.12, 0.94),
    }
}
/// (`FOLD`, beside the order: somebody is looking, and the last one waits for them.)
const SEEN: u8 = 8;
/// Three pulls, and it has to let go of each.
fn tug(c: &Cue) -> f32 {
    let k = (c.k * 3.0).fract();
    ease((k / 0.55).min(1.0)) * (1.0 - ease(((k - 0.66) / 0.34).clamp(0.0, 1.0)))
}

/// How far whoever sits in the collar is turned round with it, to their right: towards whoever comes, or so that one can get at the side of the head that it is about.
fn yaw(c: &Cue) -> f32 {
    let l = load(c);
    // (whoever has feet stays where those are)
    let far = if body(&l) { 0.16 } else { 1.0 };
    match c.beat.what {
        IDLE => {
            let to = c.eye.map_or(0.0, |e| e.x.atan2(-e.z).to_degrees().clamp(-32.0, 32.0));
            let k = near(c) * (0.8 + 0.2 * c.sway(0.043, 0.1));
            let roam = 6.0 * c.sway(0.031, 0.2) + 2.5 * c.sway(0.083, 0.0);
            let still = if !anybody(c) { 0.4 } else if l.soul && l.awake { 1.0 } else { 0.0 };
            far * still * (roam * (1.0 - k) - to * k)
        }
        COME | ASK | WRITE | HUSH | FOLD | LAST | ROUND | WIND | SNAG | TUG | OPEN | POUR | SHOW | NAME => go(c, yaw, 0.0, 0.0, 0.5),
        MIRROR => go(c, yaw, 5.0 * far, 0.2, 0.6),
        TWO | SEEK | PICK | SLIP | CUT | DROP => go(c, yaw, 32.0 * far, 0.0, 0.7),
        FETCH | HOME | TURN | LISTEN | LEAN | MIST | BACK => go(c, yaw, 46.0 * far, 0.1, 0.9),
        _ => go(c, yaw, idle(c, yaw), 0.3, 0.98),
    }
}
/// How far their head is tipped back, and to one side: by the collar, or by what is being drawn out of it.
fn nod(c: &Cue) -> f32 {
    let l = load(c);
    if body(&l) && anybody(c) { return 0.0 }
    match c.beat.what {
        // it holds out both its hands
        IDLE if !anybody(c) => -24.0 - 5.0 * near(c) + 2.5 * c.sway(0.09, 0.25),
        IDLE if !l.soul || !l.awake => -8.0 + 0.8 * c.sway(0.12, 0.0),
        IDLE => 1.4 * c.sway(0.071, 0.3),
        ASK => go(c, nod, 4.0, 0.1, 0.5),
        WIND => go(c, nod, 3.0, 0.0, 0.2) + 0.9 * (c.since() * if c.beat.arg == 0 { 8.0 } else { 4.6 }).sin(),
        SNAG => go(c, nod, 3.0, 0.0, 0.2) + 7.0 * tug(c),
        // (there is nothing that holds it from behind any more)
        TUG => go(c, nod, 3.0, 0.0, 0.2) + 6.0 * c.from(0.1, c.beat.when) - 15.0 * thud(((c.k - c.beat.when) / (1.0 - c.beat.when)).clamp(0.0, 1.0)),
        OPEN => go(c, nod, -6.0, 0.0, 0.5),
        MIRROR => go(c, nod, 2.0, 0.34, 0.66),
        CUT => 3.0 * c.from(0.1, c.beat.when) - 5.0 * hump(c.from(c.beat.when, 0.9)),
        PICK => go(c, nod, 2.5 * c.from(0.1, 0.8), 0.0, 0.1),
        TURN => go(c, nod, if c.way == 3 && c.beat.arg & 1 == 1 { -5.0 } else { 0.0 }, 0.5, 0.8) + 4.0 * hump(c.from(0.36, 0.7)),
        LISTEN | LEAN => go(c, nod, if c.is(LEAN) { -5.0 } else { 0.0 }, 0.0, 0.5),
        MIST => go(c, nod, 1.0, 0.0, 0.3),
        BACK => go(c, nod, 5.0, 0.1, 0.5),
        SHELVE | LEAVE | HANG | DONE => go(c, nod, idle(c, nod), 0.2, 0.95),
        _ => go(c, nod, 0.0, 0.0, 0.5),
    }
}
/// How whoever sits in it is turned, all told.
fn facing_so(c: &Cue) -> Quat {
    Quat::from_rotation_y(yaw(c).to_radians()) * Quat::from_rotation_x(nod(c).to_radians())
}
/// How far the collar is shut.
fn shut(c: &Cue) -> f32 {
    // (with nobody in it, and somebody near: it draws its hands together a little, and opens them again)
    if !anybody(c) { return if c.is(IDLE) { 0.05 + 0.05 * c.sway(0.09, 0.3) + 0.12 * near(c) * (0.5 + 0.5 * c.sway(0.23, 0.0)) } else { 1.0 } }
    1.0 + 0.012 * fright(&load(c)) - if c.is(BACK) { 0.05 * c.over(0.2, 0.5, 0.8, 1.0) } else { 0.0 }
}
/// Where the end of one half of it is, held out as it is.
fn held_out(c: &Cue, q: f32) -> Vec3 {
    let h = Vec3::new(0.0, SEAT.y - 1.0, 6.4);
    let p = h + Quat::from_rotation_y((-q * AGAPE * (1.0 - shut(c))).to_radians()) * (clasp(q) - h);
    theirs(c, p - SEAT)
}
const AGAPE: f32 = 52.0;

/// The hand: what is between the tips of its fingers, how it is turned against how it is drawn, and how far it is shut. Or the other one: the wrist, and how that is turned.
#[derive(Clone, Copy)]
struct Palm {
    at: Vec3,
    turn: Quat,
    grip: f32,
}
impl Goes for Palm {
    fn to(self, o: Palm, k: f32) -> Palm {
        Palm { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k).normalize(), grip: self.grip.to(o.grip, k) }
    }
}
impl Palm {
    /// Which way the fingers point, and which way the palm looks.
    fn of(at: Vec3, f: Vec3, p: Vec3, grip: f32) -> Palm {
        Palm { at, turn: both(FINGER, PALM, f, p), grip }
    }
    /// The same, but if that is nearly the other way up it goes by way of a hand that hangs loose, or it would not know which way to turn.
    fn round(self, o: Palm, k: f32) -> Palm {
        let straight = self.to(o, k);
        if self.turn.angle_between(o.turn).to_degrees() < 158.0 { return straight }
        let loose = both(FINGER, PALM, Vec3::new(-0.30, -0.45, -0.84), Vec3::new(-0.8, -0.2, 0.4));
        Palm { turn: self.turn.slerp(loose, k).slerp(loose.slerp(o.turn, k), k).normalize(), ..straight }
    }
    /// The same by a way that goes round something: so far out in the middle of it.
    fn by(self, o: Palm, k: f32, out: Vec3) -> Palm {
        let a = self.round(o, k);
        Palm { at: a.at + out * hump(k), ..a }
    }
    fn up(self, by: Vec3) -> Palm {
        Palm { at: self.at + by, ..self }
    }
    fn with(self, grip: f32) -> Palm {
        Palm { grip, ..self }
    }
}
/// How the hand is turned when it takes hold of each of those things where they hang: from above.
fn of_bottle() -> Quat {
    both(FINGER, PALM, Vec3::new(-0.30, -0.92, 0.25), Vec3::new(-0.85, 0.25, -0.2))
}
fn of_hook() -> Quat {
    both(FINGER, PALM, Vec3::new(-0.24, -0.93, 0.28), Vec3::new(-0.9, 0.2, -0.3))
}
fn of_key() -> Quat {
    both(FINGER, PALM, Vec3::NEG_Y, Vec3::Z)
}
/// The bottle is there, turned by so much and tipped by so much.
fn bottle(at: Vec3, yaw: f32, tip: f32) -> Palm {
    Palm { at, turn: (Quat::from_rotation_y(yaw.to_radians()) * Quat::from_rotation_x(-tip.to_radians()) * of_bottle()).normalize(), grip: 1.0 }
}
/// The hook, with the point of it there, and going in that way.
fn hooked(tip: Vec3, into: Vec3) -> Palm {
    let into = into.normalize_or(Vec3::NEG_Y);
    Palm { at: tip - into * 10.4, turn: (both(Vec3::NEG_Y, Vec3::NEG_Z, into, Vec3::NEG_Y + Vec3::Z * 0.1) * of_hook()).normalize(), grip: 1.0 }
}
/// The place at the back of a neck, and which way is out of it.
fn nape(c: &Cue) -> (Vec3, Vec3) {
    let l = load(c);
    let p = if body(&l) { Vec3::new(0.0, 1.4, 3.2) } else { Vec3::new(0.0, 2.6, l.half.z.clamp(4.0, 6.5) - 0.4) };
    (theirs(c, p), theirs(c, Vec3::Z) - neck(c))
}
/// The key, so far out of there, and turned so far.
fn keyed(c: &Cue, out: f32, turn: f32) -> Palm {
    let (p, d) = nape(c);
    let bar = Quat::from_axis_angle(d, turn.to_radians()) * d.cross(Vec3::Y);
    Palm { at: p + d * (9.0 + out), turn: (both(Vec3::NEG_Y, Vec3::X, -d, bar) * of_key()).normalize(), grip: 1.0 }
}
/// Over the ear, on the side of the hand; and how one goes in there.
fn temple(c: &Cue) -> Vec3 {
    let l = load(c);
    theirs(c, Vec3::new(l.head[1] * 0.5 + 0.2, l.head[0] * 0.60, 0.2))
}
fn into(c: &Cue) -> Vec3 {
    neck(c) - theirs(c, Vec3::new(0.76, 0.40, -0.50))
}
/// Where it holds what it has found, against the light.
fn lifted(c: &Cue) -> Vec3 {
    neck(c) + Vec3::new(10.5, 17.0, -13.0)
}
/// Where on a head it feels about, one place after another.
const FEELS: [[[f32; 2]; 3]; 4] = [[[0.0, 0.0], [1.6, -1.4], [-0.8, 1.8]], [[1.2, 1.0], [-1.0, -0.6], [0.6, -2.2]], [[-1.2, 0.8], [0.4, 2.0], [1.8, 0.2]], [[0.6, -1.8], [1.8, 0.6], [-0.6, -0.4]]];
fn feeling(c: &Cue, arg: u8, n: usize) -> Vec3 {
    let [a, b] = FEELS[(arg & 3) as usize][n.min(2)];
    temple(c) + theirs(c, Vec3::new(0.0, a, b)) - neck(c)
}

/// With nothing to do: along their cheek; or, if there is somebody under that, on their shoulder.
fn resting(c: &Cue) -> Palm {
    let l = load(c);
    // (and it pats, twice, now and then)
    let k = (c.t * 0.11).fract();
    let pat = if k < 0.16 && l.awake { (k / 0.16 * TAU).sin().abs() } else { 0.0 };
    if body(&l) {
        return Palm::of(neck(c) + Vec3::new((l.shoulder[0] * 0.86).max(l.head[1] * 0.5 + 3.6), 3.4 - l.shoulder[1] + 0.9 * pat, -1.6), Vec3::new(-0.52, -0.38, -0.765), Vec3::new(-0.20, -0.82, 0.54), 0.62);
    }
    // it is taken away a little while they speak
    let off = 0.7 * voice(c) + 0.6 * pat;
    let p = WRIST + FINGER.normalize() * PINCH - SEAT;
    Palm { at: neck(c) + p + Vec3::new((l.head[1] - 10.4).clamp(-1.6, 6.0) * 0.55 + off, -0.6 * off, 0.0), turn: Quat::IDENTITY, grip: 0.86 }
}
/// Out of the way, and ready.
fn aside(c: &Cue) -> Palm {
    Palm::of(neck(c) + Vec3::new(20.0 + 0.4 * c.sway(0.19, 0.2), 1.0 + 0.6 * c.sway(0.23, 0.0), -8.0), Vec3::new(-0.30, -0.72, -0.62), Vec3::new(-0.7, -0.3, 0.6), 0.3)
}
/// Down the side of a face with the backs of two fingers, from the brow to the jaw.
fn stroke(c: &Cue, down: f32) -> Palm {
    let l = load(c);
    let w = l.head[1] * 0.5;
    Palm::of(theirs(c, Vec3::new(w + 3.5, l.head[0] * (0.86 - 0.72 * down), -2.4 - 0.8 * hump(down))), Vec3::new(-0.42, 0.10 - 0.4 * down, -0.90), Vec3::new(-0.88, -0.2, 0.42), 0.45)
}
/// Where it goes when it is done. (Not into the middle of something that it does of its own accord every now and then.)
fn rest(c: &Cue) -> Palm {
    if anybody(c) { resting(c) } else { idle(c, hand) }
}
/// From wherever it was to there, between two moments.
fn swing(c: &Cue, to: Palm, a: f32, b: f32) -> Palm {
    let k = c.from(a, b);
    if k >= 1.0 { to } else { was(c, hand).round(to, k) }
}
fn hand(c: &Cue) -> Palm {
    let n = neck(c);
    let l = load(c);
    let shelf = bottle(BOTTLED, 0.0, 0.0);
    match c.beat.what {
        IDLE if !anybody(c) => Palm::of(held_out(c, 1.0), Vec3::new(-0.34, -0.42, -0.84), Vec3::new(-0.5, -0.6, 0.5), 0.9),
        IDLE => {
            let rest = resting(c);
            if !l.soul || !l.awake || body(&l) { return rest }
            // every now and then it puts a strand of their hair straight
            let k = (c.t / 19.0 + 0.3).fract();
            let k = |a: f32, b: f32| ease(((k - a) / (b - a)).clamp(0.0, 1.0));
            rest.round(stroke(c, k(0.66, 0.84)), k(0.56, 0.66) * (1.0 - k(0.86, 0.97)))
        }
        // (whoever is asleep does not need to be held)
        COME => swing(c, if l.soul && l.awake { resting(c) } else { aside(c) }, 0.0, 0.8),
        ASK => swing(c, resting(c), 0.0, 0.4).round(aside(c), c.from(0.55, 1.0)),
        HUSH => {
            let (first, then) = (c.over(0.26, 0.46, 0.50, 0.60), c.from(0.62, 0.92));
            swing(c, stroke(c, 0.0), 0.0, 0.26).to(stroke(c, 1.0), first.max(then))
        }
        WRITE if l.soul => {
            // meanwhile there is somebody else who is not needed any more. It is only a bottle; it is tipped out, and shaken, and held to the light
            let over = Vec3::new(BOWL.x + 0.6, 58.0, BOWL.z + 1.4);
            let light = n + Vec3::new(14.0, 15.0, -14.0);
            let tip = 128.0 * c.from(0.27, 0.42) * (1.0 - c.from(0.60, 0.70)) + 13.0 * (c.since() * (13.0 + 9.0 * c.die(3))).sin() * c.over(0.46, 0.49, 0.56, 0.60);
            let at = BOTTLED.lerp(over, c.from(0.18, 0.31)).lerp(light, c.from(0.62, 0.76)).lerp(BOTTLED, c.from(0.84, 0.955));
            let at = at + Vec3::new(0.0, 7.0, -5.0) * hump(c.from(0.84, 0.955));
            let b = bottle(at, 26.0 * c.over(0.70, 0.76, 0.80, 0.86), tip);
            swing(c, shelf.up(Vec3::Y * 4.0 * (1.0 - c.from(0.09, 0.15))).with(0.2 + 0.8 * c.from(0.14, 0.17)), 0.0, 0.13).to(b, c.from(0.165, 0.175)).with(if c.k < 0.17 { 0.2 + 0.8 * c.from(0.13, 0.17) } else { 1.0 - 0.8 * c.from(0.96, 1.0) })
        }
        WRITE => swing(c, resting(c), 0.0, 0.5),
        FOLD | LAST | ROUND | WIND | TUG | OPEN | MIRROR => swing(c, aside(c), 0.0, 0.42),
        SNAG => {
            // it comes, and plucks at it with one finger, and listens
            let (a, b) = (thread_at(c, 0.74), Vec3::new(0.0, 0.0, -1.0));
            let at = Palm::of(a + b * 0.6 + Vec3::NEG_Z * 1.2 * hump(c.from(0.30, 0.42)) + Vec3::NEG_Z * 1.2 * hump(c.from(0.62, 0.74)), Vec3::new(-0.25, -0.35, 0.90), Vec3::new(-0.7, 0.6, 0.0), 0.8);
            swing(c, at, 0.02, 0.28).round(aside(c), c.from(0.82, 1.0))
        }
        POUR => {
            let under = n + UNDER;
            let at = BOTTLED.lerp(under, c.from(0.19, 0.36)) + Vec3::new(0.0, 2.0, -5.0) * hump(c.from(0.19, 0.36));
            swing(c, shelf.up(Vec3::Y * 4.0 * (1.0 - c.from(0.10, 0.16))).with(0.2), 0.0, 0.14).to(bottle(at + Vec3::Y * 0.3 * c.sway(1.3, 0.0) * c.from(0.36, 0.44), 0.0, 5.0 * c.from(0.2, 0.36)), c.from(0.17, 0.185)).with(0.2 + 0.8 * c.from(0.14, 0.18))
        }
        SHOW => swing(c, bottle(n + Vec3::new(5.6 + 2.0 * c.die(4), 8.0 + 2.4 * c.die(5), -20.0), 34.0 * c.sway(0.27, 0.0), 0.0), 0.0, 0.40),
        NAME => {
            was(c, hand).by(named(c), c.from(0.0, 0.32), Vec3::new(0.0, 0.0, -4.0))
        }
        SHELVE => {
            let k = c.from(0.0, 0.48);
            let home = named(c).by(bottle(BOTTLED + Vec3::Y * 1.6 * (1.0 - thud(c.from(0.48, 0.58))), 0.0, 0.0), k, Vec3::new(3.0, 0.0, -5.0));
            // pushed in a little, and that is that
            let after = shelf.up(Vec3::new(0.0, 2.6 * c.from(0.60, 0.68), 0.0)).with(0.2);
            home.with(1.0 - 0.8 * c.from(0.58, 0.62)).to(after, c.from(0.58, 0.60)).round(rest(c), c.from(0.70, 1.0))
        }
        // ---- one day
        TWO => {
            let peg = Palm { at: HOOKED, turn: of_hook(), grip: 1.0 };
            let out = hooked(temple(c) - into(c) * 7.0, into(c));
            swing(c, peg.up(Vec3::new(-1.0, 4.0, -2.0) * (1.0 - c.from(0.24, 0.34))).with(0.2 + 0.8 * c.from(0.33, 0.38)), 0.0, 0.30).to(peg.up(Vec3::new(-2.0, 2.0, -9.0) * c.from(0.40, 0.55)), c.from(0.38, 0.40)).round(out, c.from(0.50, 1.0))
        }
        SEEK => {
            // it goes in without any trouble, and feels about; here; here; and there is something
            let k = ((c.k - 0.16) / 0.80 * 3.0).clamp(0.0, 2.999);
            let (i, f) = (k as usize, ease(((k.fract() - 0.72) / 0.28).clamp(0.0, 1.0)));
            let p = feeling(c, c.beat.arg, i).lerp(feeling(c, c.beat.arg, (i + 1).min(2)), f);
            let deep = 1.5 * c.from(0.10, 0.20) - 0.9 * hump(f) + 0.35 * (c.since() * 5.3).sin() * c.from(0.2, 0.3);
            swing(c, hooked(p + into(c) * deep, into(c)), 0.0, 0.14)
        }
        PICK | CUT => {
            let p = feeling(c, c.beat.arg, 2) + into(c) * 1.5;
            let d = into(c);
            let up = Vec3::new(-0.45, 0.62, -0.10);
            if c.is(CUT) {
                let k = thud(((c.k - c.beat.when) / 0.2).clamp(0.0, 1.0));
                return hooked(lifted(c) - up.normalize() * 1.6 * k, up);
            }
            hooked(p - d * 9.0 * c.from(0.04, 0.40), d).to(hooked(lifted(c) + Vec3::Y * 0.5 * c.sway(0.4, 0.0), up), c.from(0.34, 0.74))
        }
        SLIP => {
            let d = into(c);
            let p = feeling(c, c.beat.arg, 2);
            swing(c, hooked(p - d * 6.0, d), 0.05, 0.55).to(hooked(p + d * 0.6, d), c.from(0.52, 0.78)).to(hooked(temple(c) - d * 5.0, d), c.from(0.84, 1.0))
        }
        DROP => {
            let m = BOTTLED + Vec3::new(0.0, 7.6 - 5.2 * c.over(0.46, 0.68, 0.82, 1.0), 0.0);
            swing(c, hooked(m, Vec3::new(0.0, -0.8, 0.6)), 0.0, 0.42)
        }
        LEAVE => {
            let peg = Palm { at: HOOKED, turn: of_hook(), grip: 1.0 };
            swing(c, peg.up(Vec3::new(-2.0, 2.0, -7.0) * (1.0 - c.from(0.26, 0.40))), 0.0, 0.30).with(1.0 - 0.8 * c.from(0.42, 0.48)).round(rest(c), c.from(0.50, 1.0))
        }
        // ---- the screw
        FETCH => {
            let peg = Palm { at: KEYED, turn: of_key(), grip: 1.0 };
            swing(c, peg.up(Vec3::Y * 4.0 * (1.0 - c.from(0.22, 0.34))).with(0.2 + 0.8 * c.from(0.33, 0.38)), 0.0, 0.28).to(peg.up(Vec3::new(1.0, 6.0, -4.0) * c.from(0.40, 0.55)), c.from(0.38, 0.40)).by(keyed(c, 9.0, -90.0), c.from(0.46, 1.0), Vec3::new(5.0, 0.0, -3.0))
        }
        HOME => {
            // it has to find the place. One feels it go in
            // (it may be that it has to be taken out again a little, and tried a second time)
            let again = 2.6 * hump(c.from(0.40, 0.60)) * (c.beat.arg & 1) as f32;
            let out = 9.0 - 7.6 * c.from(0.04, 0.40) + again - 1.4 * thud(c.from(0.62, 0.86));
            keyed(c, out, -90.0 + (5.0 + 3.0 * c.beat.arg as f32) * (c.since() * 7.0).sin() * c.over(0.34, 0.44, 0.58, 0.66)).to(keyed(c, 0.0, -90.0), c.from(0.96, 1.0))
        }
        TURN | LISTEN => keyed(c, 0.0, -90.0 + screwed(c)),
        LEAN | MIST | BACK => {
            let from = was(c, hand);
            let hold = Palm { at: n + Vec3::new(21.0, -4.0, -6.0), turn: (Quat::from_rotation_y(0.5) * of_key()).normalize(), grip: 1.0 };
            if c.was.what == LISTEN || c.was.what == TURN { keyed(c, 9.0 * c.from(0.0, 0.26), 90.0).round(hold, c.from(0.20, 0.62)) } else { from.round(hold, c.from(0.0, 0.5)) }
        }
        HANG => {
            let peg = Palm { at: KEYED, turn: of_key(), grip: 1.0 };
            swing(c, peg.up(Vec3::new(1.0, 5.0, -5.0) * (1.0 - c.from(0.24, 0.40))), 0.0, 0.28).with(1.0 - 0.8 * c.from(0.42, 0.48)).round(rest(c), c.from(0.50, 1.0))
        }
        _ => swing(c, rest(c), 0.05, 0.95),
    }
}
/// Said from the end of the neck: under the reel, where the thread runs down into the bottle; and where that is held while it is given its name, which is before
/// them, a little under their chin.
const UNDER: Vec3 = Vec3::new(24.6, 9.0, -6.0);
const NAMED: Vec3 = Vec3::new(5.4, -4.6, -17.6);
/// The middle of the label, from the neck of the bottle.
const FACE: Vec3 = Vec3::new(0.0, -5.2, -2.5);
fn named(c: &Cue) -> Palm {
    bottle(neck(c) + NAMED, 14.0, 0.0)
}
/// How far round the screw is, and which way that is: `TURN` about 0 is the first quarter and about 1 the second, about 2 an eighth back and about 3 all that is left.
/// `LISTEN` has the number of the turn before it.
fn screwed(c: &Cue) -> f32 {
    let way = if c.way == 2 { -1.0 } else { 1.0 };
    let (a, b) = match c.beat.arg { 0 => (0.0, 90.0), 1 => (90.0, 180.0), 2 => (90.0, 45.0), _ => (45.0, 180.0) };
    // (it gives a little, and then it goes)
    way * if c.is(TURN) { a + (b - a) * (0.08 * c.from(0.0, 0.3) + 0.92 * thud(c.from(0.36, 1.0)).min(1.04)).to(1.0, c.from(0.94, 1.0)) } else { b + 0.7 * c.sway(0.8, 0.0) * hump(c.k) }
}

/// The other one, at the board: so far along a line, 0..1, so far down the page, and so high over it.
fn writing(along: f32, down: f32, lift: f32) -> Palm {
    let d = DOWN.normalize();
    let nib = BOARD + Vec3::X * (2.5 - 5.0 * along) + d * (down * 9.0 - 4.4) + Vec3::X.cross(d) * (0.8 + lift);
    let up = Vec3::new(0.36, 0.80, 0.47).normalize();
    Palm { at: nib + up * NIB, turn: both(STEM, SEES, -up, SEES), grip: 1.0 }
}
/// Lifted off it, and out of the way of the petals.
fn away(c: &Cue) -> Palm {
    let up = Vec3::new(0.06, 0.86, 0.50).normalize();
    let nib = BOARD + Vec3::new(-0.6, 4.6 + 0.5 * c.sway(0.17, 0.4), 1.0);
    Palm { at: nib + up * NIB, turn: both(STEM, SEES, -up, Vec3::new(0.3, 0.1, -0.95)), grip: 1.0 }
}
/// The glass held there, looking that way; and which way the handle goes from it.
fn shown(at: Vec3, down: Vec3, sees: Vec3) -> Palm {
    let down = down.normalize_or(Vec3::NEG_Y);
    Palm { at: at + down * PANE, turn: both(STEM, SEES, down, sees), grip: 1.0 }
}
fn other(c: &Cue) -> Palm {
    let l = load(c);
    let n = neck(c);
    // how it goes over the page by itself: along, and back again, and it touches the paper only when there is something to take down
    let line = (c.t / 5.2).fract();
    let run = ease((line / 0.8).min(1.0)) * (1.0 - ease(((line - 0.84) / 0.16).clamp(0.0, 1.0)));
    let page = 0.22 + 0.5 * (c.t / 41.0).fract();
    let ready = |v: f32| writing(run, page * (1.0 - ease((((c.t / 41.0).fract() - 0.94) / 0.06).clamp(0.0, 1.0))) + 0.22 * ease((((c.t / 41.0).fract() - 0.94) / 0.06).clamp(0.0, 1.0)), 1.0 - 0.95 * v + 0.10 * (c.t * 21.0).sin() * v);
    match c.beat.what {
        IDLE if !anybody(c) => {
            // it lets whoever comes see themselves in it
            let at = n + Vec3::new(-16.0, 7.0 + 0.6 * c.sway(0.12, 0.3), -13.0);
            let sees = c.eye.map_or(Vec3::NEG_Z, |e| (e - at).normalize_or(Vec3::NEG_Z));
            away(c).to(shown(at, Vec3::new(-0.34, -0.93, 0.12), sees), near(c))
        }
        IDLE if !l.soul || !l.awake => away(c).up(Vec3::Y * -1.4),
        IDLE => ready(voice(c)),
        COME => go(c, other, writing(0.0, 0.08, 1.4), 0.1, 0.95),
        ASK => go(c, other, writing(0.5 * run, 0.08, 1.2 - voice(c)), 0.0, 0.3),
        WRITE => {
            // three lines, and one under them
            let k = (c.k / 0.90 * 4.0).min(3.999);
            let (i, f) = (k.floor(), k.fract());
            let along = ease((f / 0.76).min(1.0)) * (1.0 - ease(((f - 0.80) / 0.20).clamp(0.0, 1.0)));
            let down = 0.10 + 0.22 * (i + ease(((f - 0.80) / 0.20).clamp(0.0, 1.0)));
            let up = ease(((f - 0.76) / 0.06).clamp(0.0, 1.0)) * (1.0 - ease(((f - 0.95) / 0.05).clamp(0.0, 1.0)));
            let hand = if i < 3.0 { 0.22 * (c.since() * 24.0).sin() } else { 0.0 };
            go(c, other, writing(along, down.min(0.86) + 0.02 * hand, 0.05 + 0.9 * up + hand.max(0.0)), 0.0, 0.06).to(away(c), c.from(0.92, 1.0))
        }
        MIRROR => {
            // a little under their face, and tilted, until they have to look
            let at = theirs(c, Vec3::new(-6.4, -1.6, -18.0));
            let face = theirs(c, Vec3::new(0.0, 7.4, -5.0));
            // (it is tilted once, or once too far)
            let nod = 5.0 * (c.from(0.55, 0.78) - (0.2 + 0.9 * c.die(2)) * c.from(0.80, 0.98));
            let to = shown(at + Vec3::Y * 0.6 * c.sway(0.3, 0.0), Vec3::new(-0.46, -0.88, -0.10), (face - at).normalize() + Vec3::Y * 0.04 * nod);
            let from = was(c, other);
            from.by(to, c.from(0.0, 0.46), Vec3::new(-4.0, -4.0, -12.0))
        }
        NAME => {
            // it takes the paper off the edge with the point, carries it over, and goes down it twice so that it sticks
            let y = (c.from(0.62, 0.90) * 4.0 * PI).cos();
            let on = named(c).at + Quat::from_rotation_y(14f32.to_radians()) * (FACE + Vec3::new(0.0, 1.5 * y, -0.4));
            let off = LIP + Vec3::new(0.0, -5.0, -0.5);
            let up = Vec3::new(0.30, 0.76, -0.56).lerp(Vec3::new(-0.80, 0.34, -0.50), c.from(0.32, 0.56)).normalize();
            let nib = off.lerp(on, c.from(0.32, 0.58)) + Vec3::new(0.0, 3.0, -4.0) * hump(c.from(0.32, 0.58));
            let to = Palm { at: nib + up * NIB, turn: both(STEM, SEES, -up, Vec3::new(-0.3, -0.5, -0.8)), grip: 1.0 };
            go(c, other, to, 0.0, 0.26)
        }
        SEEK | PICK | SLIP => go(c, other, ready(0.0), 0.0, 0.5),
        BACK => go(c, other, writing(0.0, 0.08, 1.0), 0.0, 0.6),
        MIST => {
            // it is held under their nose, as one does with somebody of whom one is not sure; and then looked at
            let at = theirs(c, Vec3::new(-1.0, 3.6, -9.6));
            let a = shown(at, Vec3::new(-0.52, -0.80, 0.0), theirs(c, Vec3::new(0.0, 0.5, 1.0)) - n);
            let b = shown(at + theirs(c, Vec3::new(-2.0, -1.0, -4.0)) - n, Vec3::new(-0.52, -0.80, 0.0), theirs(c, Vec3::new(0.0, 0.9, -0.6)) - n);
            let from = was(c, other);
            from.by(a, c.from(0.0, 0.34), Vec3::new(-6.0, -2.0, -8.0)).to(b, c.from(0.62, 0.82))
        }
        SHELVE | LEAVE | HANG | DONE => { let from = was(c, other); from.by(idle(c, other), c.from(0.1, 0.9), Vec3::new(-3.0, 0.0, -5.0)) }
        _ => go(c, other, away(c), 0.0, 0.5),
    }
}

/// How much there is on the reel, 0..1; how much in the bottle; how much paper hangs over the edge.
fn wound(c: &Cue) -> f32 {
    const CORE: f32 = 0.30;
    if !load(c).soul { return CORE }
    match c.beat.what { WIND if c.beat.arg == 0 => CORE + 0.46 * c.k, WIND => 0.76 + 0.17 * c.k, SNAG => 0.93, TUG => 0.93 + 0.07 * c.k, OPEN | MIRROR => 1.0, POUR => 1.0 - (1.0 - CORE) * c.from(0.38, 0.94), _ => CORE }
}
fn full(c: &Cue) -> f32 {
    const LEFT: f32 = 0.72;
    // (out of nobody nothing comes)
    if !load(c).soul { return LEFT }
    match c.beat.what {
        WRITE => LEFT * (1.0 - c.from(0.36, 0.52)) + 0.02,
        HUSH | FOLD | LAST | ROUND | WIND | SNAG | TUG | OPEN | MIRROR if c.way == 0 => 0.02,
        POUR => 0.02 + 0.98 * c.from(0.40, 0.95),
        SHOW | NAME | SHELVE => 1.0,
        DROP => LEFT + 0.10 * c.from(0.62, 0.78),
        LEAVE => LEFT + 0.10 * (1.0 - c.k),
        _ => LEFT,
    }
}
fn paper(c: &Cue) -> f32 {
    const BIT: f32 = 0.36;
    match c.beat.what { WRITE => BIT + (1.0 - BIT) * c.from(0.08, 0.92), HUSH | FOLD | LAST | ROUND | WIND | SNAG | TUG | OPEN | MIRROR | POUR | SHOW | NAME if c.way == 0 && load(c).soul => 1.0, _ => BIT }
}
/// How fast the reel goes round, or how far it is.
fn spun(c: &Cue) -> f32 {
    let s = c.since();
    match c.beat.what {
        WIND if c.beat.arg == 0 => -620.0 * (s - 0.5 * (1.0 - (-2.0 * s).exp())),
        WIND => -230.0 * s,
        SNAG => -16.0 * tug(c),
        TUG => { let t = c.beat.when * c.beat.secs; -18.0 * s.min(t) - 6.0 * (s * 5.0).sin() * (s < t) as u8 as f32 - if s > t { 900.0 * (1.0 - (-1.3 * (s - t)).exp()) } else { 0.0 } }
        POUR => 420.0 * c.beat.secs * c.from(0.36, 0.96),
        _ => 9.0 * c.sway(0.06, 0.0),
    }
}
/// Along the thread, from where it comes out of them to the reel: 0..1.
fn thread_at(c: &Cue, s: f32) -> Vec3 {
    let up = Vec3::Y * (high(c) - SEAT.y);
    // (each of them from another place)
    let i = if c.is(WIND) { 10 * c.beat.arg as i64 + (c.k * 3.0 / (1.0 + 0.5 * c.beat.arg as f32)) as i64 } else { 40 };
    let a = theirs(c, Vec3::new(2.4 * (c.die(100 + i) - 0.5), 3.0 + 3.0 * c.die(200 + i), if body(&load(c)) { 6.0 } else { load(c).half.z.min(7.0) + 2.2 }));
    let (b, e) = (PULLEY + up + Vec3::new(0.4, -1.9, 0.0), REELED + up - Vec3::new(7.4 * wound(c), 0.0, 1.0));
    if s < MIDWAY { a.lerp(b, s / MIDWAY) } else { b.lerp(e, (s - MIDWAY) / (1.0 - MIDWAY)) }
}
const MIDWAY: f32 = 0.42;
/// How far along it there is any, how far the end of it has gone in after the rest, and how thick it is.
fn runs(c: &Cue) -> [f32; 3] {
    if !load(c).soul { return [0.0; 3] }
    match c.beat.what {
        WIND => {
            // one after another: it gets thin, and there is another
            let k = (c.k * if c.beat.arg == 0 { 3.0 } else { 2.0 }).min(if c.beat.arg == 0 { 2.9999 } else { 1.9999 }).fract();
            [ease((k / 0.20).min(1.0)), 0.0, 1.0 - ease(((k - 0.88) / 0.11).clamp(0.0, 1.0))]
        }
        SNAG => [c.from(0.0, 0.12), 0.0, 1.0],
        TUG => [1.0, c.from(c.beat.when, c.beat.when + 0.16), 1.0 - c.from(c.beat.when + 0.13, c.beat.when + 0.17)],
        _ => [0.0; 3],
    }
}
fn span(j: &mut Joints, id: u8, a: Vec3, b: Vec3, thick: f32) {
    let l = (b - a).length();
    if l < 0.05 || thick < 0.01 {
        j.slide(id, a - PULLEY).size(id, Vec3::splat(0.001));
        return;
    }
    j.slide(id, a - PULLEY).aim(id, Vec3::Y, b, 1.0).size(id, Vec3::new(thick, l / 10.0, thick));
}
/// How far its elbow has to be out of the way, because the hand is so near to the shoulder.
fn at_the_nape(c: &Cue) -> f32 {
    match c.beat.what { FETCH => c.from(0.46, 0.9), HOME | TURN | LISTEN => 1.0, LEAN | MIST | BACK if matches!(c.was.what, LISTEN | TURN) => 1.0 - c.from(0.2, 0.62), _ => 0.0 }
}
/// Is there anything in its hand, and which.
fn holds(c: &Cue) -> Option<u8> {
    let k = c.k;
    match c.beat.what {
        WRITE if load(c).soul && k > 0.17 && k < 0.96 => Some(BOTTLE),
        POUR if k > 0.18 => Some(BOTTLE),
        SHOW | NAME => Some(BOTTLE),
        SHELVE if k < 0.58 => Some(BOTTLE),
        TWO if k > 0.39 => Some(HOOK),
        SEEK | PICK | SLIP | CUT | DROP => Some(HOOK),
        LEAVE if k < 0.42 => Some(HOOK),
        FETCH if k > 0.39 => Some(KEY),
        HOME | TURN | LISTEN | LEAN | MIST | BACK => Some(KEY),
        HANG if k < 0.42 => Some(KEY),
        _ => None,
    }
}

fn pose(c: &Cue, j: &mut Joints) {
    let n = neck(c);
    j.slide(LIFT, Vec3::Y * (n.y.max(15.0) - SEAT.y));
    j.turn(RING, Vec3::Y, yaw(c)).turn(RING, Vec3::X, nod(c));
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(HALF[i], Vec3::Y, -q * AGAPE * (1.0 - shut(c)));
    }

    // ---- the flower
    let b = bloom(c);
    let at = Vec3::Y * n.y.max(15.0) + b.at;
    j.reach(NECK, at, Vec3::new(0.0, 1.0, 0.35));
    j.face(NECK[2], Quat::from_rotation_arc(Vec3::NEG_Y, b.to.normalize_or(Vec3::NEG_Y)), 1.0);
    for i in 0..8 {
        let (_, axis) = petal(i);
        let (mut open, mut curl) = (b.open[i], b.curl[i]);
        if i == BEHIND {
            (open, curl) = (open.min(LEAST), curl.min(0.4));
        }
        j.turn(PETAL + i as u8, axis, WIDE * (open - drawn(i))).turn(TIP + i as u8, axis, CURL * (curl - drawn(i)));
    }
    let round = match c.beat.what { ROUND => -c.since() * 200.0 * c.from(0.0, 0.5), WIND | SNAG | TUG => -c.since() * 150.0, _ => -c.t * 9.0 };
    j.slide(HALO, Vec3::NEG_Y * b.halo[0] * 23.0).turn(HALO, Vec3::Y, round).size(HALO, Vec3::new(b.halo[1], 1.0, b.halo[1]));

    // ---- the reel, and what is on it
    j.turn(REEL, Vec3::Z, spun(c)).turn(FLEECE, Vec3::Z, spun(c));
    let w = wound(c);
    j.size(FLEECE, Vec3::new(w, w, 1.0));

    // ---- the two arms
    let h = hand(c);
    let elbow = Vec3::new(0.52, -0.80, 0.30).lerp(Vec3::new(1.0, -0.05, 0.55), at_the_nape(c));
    j.reach(ARM, h.at - h.turn * FINGER.normalize() * PINCH, elbow);
    j.face(ARM[2], h.turn, 1.0);
    let s = FINGER.normalize().cross(PALM.reject_from(FINGER).normalize());
    j.turn(FINGERS, s, -4.0 - 26.0 * (1.0 - h.grip)).turn(THUMB, s, 3.0 + 24.0 * (1.0 - h.grip));
    let o = other(c);
    j.reach(GLASS, o.at, Vec3::new(-0.6, -0.75, 0.45));
    j.face(GLASS[2], o.turn, 1.0);

    // ---- whatever it has in its hand goes where that goes
    if let Some(id) = holds(c) {
        let (rest, turn) = match id { BOTTLE => (BOTTLED, of_bottle()), HOOK => (HOOKED, of_hook()), _ => (KEYED, of_key()) };
        let m = j.at(ARM[2]);
        let q = Quat::from_mat3a(&m.matrix3).normalize();
        j.slide(id, m.transform_point3(WRIST + FINGER.normalize() * PINCH) - rest);
        j.face(id, (q * turn.inverse()).normalize(), 1.0);
    }
    j.size(FILL, Vec3::new(1.0, full(c).max(0.01), 1.0));

    // ---- the paper: over the edge of the board, and then on the bottle; and there it covers one that was there before
    let k = match c.beat.what { NAME => c.from(0.32, 0.58), SHELVE => 1.0 - c.from(0.62, 0.90), _ => 0.0 };
    let m = j.at(BOTTLE);
    let (small, long) = (1.0.to(0.56, k), paper(c).to(0.38, k));
    // (it is said where the top edge of it goes)
    let on = m.transform_point3(BOTTLED + FACE + Vec3::Y * 1.9);
    let gone = if c.is(SHELVE) { (1.0 - c.from(0.56, 0.61)).max(c.from(0.90, 1.0)).max(0.001) } else { 1.0 };
    j.slide(LABEL, (on - LIP) * k + Vec3::new(0.0, 3.0, -4.0) * hump(k)).size(LABEL, Vec3::new(small, long, 1.0) * gone);
    j.face(LABEL, Quat::IDENTITY.slerp(Quat::from_mat3a(&m.matrix3).normalize(), k), 1.0);

    // ---- what is drawn out of them: in two lengths, and each of them stays with the end it has. The one from their neck to the pulley, and the one from there up
    let (root, mid) = (thread_at(c, 0.0), thread_at(c, MIDWAY));
    let [far, tail, thick] = runs(c);
    let shake = Vec3::new(1.0, 0.0, 0.6) * if c.is(SNAG) { 0.7 * (c.since() * 47.0).sin() * (hump(c.from(0.36, 0.56)) + hump(c.from(0.68, 0.9))) } else { 0.12 * (c.since() * 60.0).sin() };
    let mut lines = [(thread_at(c, tail.min(MIDWAY)), thread_at(c, far.min(MIDWAY)), thick), (thread_at(c, tail.max(MIDWAY)) + shake * 0.3, thread_at(c, far.max(MIDWAY)), thick)];
    if far <= 0.0 {
        lines = [(root, root, 0.0), (mid, mid, 0.0)];
    }
    match c.beat.what {
        POUR => {
            // off the reel, and between its fingers, and down
            let from = REELED + Vec3::Y * (n.y - SEAT.y) + Vec3::new(-1.0, -7.4 * w, 0.0);
            let to = j.at(BOTTLE).transform_point3(BOTTLED - Vec3::Y);
            lines[1] = (mid.lerp(from, c.from(0.0, 0.30)), from.lerp(to, c.from(0.36, 0.42)), c.from(0.355, 0.36) * (1.0 - c.from(0.88, 0.95)));
        }
        SEEK | PICK | CUT | DROP | SLIP if load(c).soul => {
            // from where it comes out, and from the point of the hook, and they meet; it is there that it is cut
            let tip = j.at(HOOK).transform_point3(HOOKED + Vec3::new(0.0, -10.2, -1.0));
            let root = feeling(c, c.beat.arg, 2) + into(c);
            let cut = tip.lerp(root, 0.34);
            let k = if c.is(CUT) { c.from(c.beat.when, c.beat.when + 0.18) } else { 0.0 };
            let hangs = tip + Vec3::NEG_Y * 6.0 * if c.is(DROP) { 1.0 - c.from(0.62, 0.80) } else { 1.0 };
            let there = !c.is(SEEK) as u8 as f32;
            lines = [(root, cut.lerp(root, k), if c.is(DROP) { 0.0 } else { there }), (tip, if c.is(DROP) { hangs } else { cut.lerp(hangs, k) }, there)];
        }
        _ => {}
    }
    for (i, id) in THREAD.into_iter().enumerate() {
        span(j, id, lines[i].0, lines[i].1, lines[i].2);
    }
}

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    if hand != 0 {
        return None;
    }
    if c.load.is_some_and(|l| body(&l)) {
        // (they stand there on their own feet)
        return Some(Grip { at: place(neck(c), Quat::from_rotation_y(yaw(c).to_radians())), held: Held::hung() });
    }
    Some(Grip::new(j.grip(RING)))
}

// ---------------------------------------------------------------------------------------- what it does

/// Somebody with a head on them, or a head by itself. It has no use for anything else.
fn fits(l: &Cargo) -> bool {
    matches!(l.sort, Sort::Body | Sort::Head) && l.has(Seat::Head)
}
fn wipe(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !fits(l) {
        return vec![];
    }
    let order = r.below(ORDER.len()) as u8;
    if !l.soul {
        // it shuts, and winds, and there is nothing on the end of it
        return vec![Beat::new(COME, r.range(1.3, 1.7)), Beat::of(FOLD, order, r.range(2.0, 2.6)), Beat::new(ROUND, r.range(1.8, 2.3)), Beat::of(WIND, r.below(2) as u8, r.range(2.2, 3.0)), Beat::of(OPEN, r.below(3) as u8, r.range(1.5, 2.0)), Beat::new(DONE, r.range(1.8, 2.4))];
    }
    let mut v = vec![Beat::new(COME, r.range(1.5, 2.0))];
    if !l.awake {
        // nobody holds on to it. It comes as if it had been waiting to
        v.push(Beat::new(WRITE, r.range(3.2, 3.8)));
        v.push(Beat::of(FOLD, order, r.range(3.4, 4.2)));
        v.push(Beat::new(ROUND, r.range(2.0, 2.6)));
        v.push(Beat::of(WIND, 0, r.range(3.0, 4.0)));
        v.push(Beat::of(WIND, 1, r.range(2.6, 3.4)));
        v.push(Beat::new(TUG, r.range(2.2, 2.8)).does(Does::Blanks).at(0.74));
        v.push(Beat::of(OPEN, 0, r.range(2.2, 2.8)));
    } else {
        if l.fear > 0.55 && r.chance(0.8) {
            v.push(Beat::new(HUSH, r.range(2.2, 2.8)));
        }
        v.push(Beat::of(ASK, r.below(3) as u8, r.range(2.4, 3.2)));
        v.push(Beat::new(WRITE, r.range(3.6, 4.4)));
        v.push(Beat::of(FOLD, order | SEEN, r.range(3.0, 3.6)));
        v.push(Beat::new(LAST, r.range(1.4, 2.2)));
        v.push(Beat::new(ROUND, r.range(2.0, 2.4)));
        v.push(Beat::of(WIND, 0, r.range(2.8, 3.6)));
        v.push(Beat::of(WIND, 1, r.range(2.6, 3.2)));
        for _ in 0..1 + r.chance(0.2 + 0.4 * l.fear) as usize {
            v.push(Beat::new(SNAG, r.range(1.7, 2.2)));
        }
        v.push(Beat::new(TUG, r.range(2.8, 3.6)).does(Does::Blanks).at(0.80));
        v.push(Beat::of(OPEN, r.below(3) as u8, r.range(1.7, 2.2)));
        v.push(Beat::new(MIRROR, r.range(2.8, 3.6)));
    }
    v.push(Beat::new(POUR, r.range(2.6, 3.1)));
    if r.chance(if l.awake { 0.55 } else { 0.25 }) {
        v.push(Beat::new(SHOW, r.range(1.3, 1.8)));
    }
    v.push(Beat::new(NAME, r.range(2.3, 2.7)));
    v.push(Beat::new(SHELVE, r.range(2.5, 2.9)));
    v
}
fn day(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !fits(l) {
        return vec![];
    }
    let mut v = vec![Beat::new(COME, r.range(1.3, 1.7))];
    let hush = l.soul && l.awake && l.fear > 0.6 && r.chance(0.7);
    if hush {
        v.push(Beat::new(HUSH, r.range(2.2, 2.6)));
    }
    v.push(Beat::new(TWO, r.range(2.2, 2.7)));
    let mut a = r.below(FEELS.len()) as u8;
    v.push(Beat::of(SEEK, a, r.range(2.3, 3.1)));
    let other = |r: &mut Rng, a: u8| (a + 1 + r.below(FEELS.len() - 1) as u8) % FEELS.len() as u8;
    if !l.soul {
        // here; there; no
        a = other(r, a);
        v.push(Beat::of(SEEK, a, r.range(1.6, 2.2)));
        v.push(Beat::new(LEAVE, r.range(2.0, 2.4)));
        return v;
    }
    // it is not always the right one. That is put back; it is not a thief
    for _ in 0..if hush { r.below(2) } else { r.below(3) } {
        v.push(Beat::of(PICK, a, r.range(2.0, 2.5)));
        v.push(Beat::of(SLIP, a, r.range(1.5, 1.9)));
        a = other(r, a);
        v.push(Beat::of(SEEK, a, r.range(1.8, 2.3)));
    }
    v.push(Beat::of(PICK, a, r.range(2.6, 3.3)));
    v.push(Beat::of(CUT, a, r.range(1.5, 1.9)).does(Does::Own(1)).at(0.46));
    v.push(Beat::of(DROP, a, r.range(2.1, 2.6)));
    v.push(Beat::new(LEAVE, r.range(2.1, 2.6)));
    v
}
/// A quarter, and it listens, and a quarter. Now and then it is not sure, and goes back a little first.
fn screw(l: &Cargo, r: &mut Rng, tight: bool) -> Vec<Beat> {
    if !fits(l) {
        return vec![];
    }
    let there = l.soul && l.awake;
    let mut v = vec![Beat::new(FETCH, r.range(1.8, 2.2)), Beat::of(HOME, r.below(4) as u8, r.range(1.2, 1.6)), Beat::of(TURN, 0, r.range(1.0, 1.3))];
    v.push(Beat::of(LISTEN, 0, r.range(1.1, 1.8) * if there { 1.0 } else { 0.7 }));
    let unsure = l.soul && r.chance(0.35);
    if unsure {
        v.push(Beat::of(TURN, 2, r.range(0.8, 1.0)));
        v.push(Beat::of(LISTEN, 2, r.range(1.0, 1.5)));
    }
    v.push(Beat::of(TURN, if unsure { 3 } else { 1 }, r.range(1.0, 1.4)).does(Does::Governs(tight)).at(0.90));
    if there && tight {
        // were they not going to say something?
        v.push(Beat::of(LEAN, r.below(2) as u8, r.range(1.9, 2.5)));
        if !unsure && r.chance(0.65) {
            v.push(Beat::new(MIST, r.range(2.0, 2.5)));
        }
    } else if there {
        v.push(Beat::new(BACK, r.range(2.0, 2.8)));
    }
    v.push(Beat::new(HANG, r.range(1.8, 2.2)));
    v
}
fn loosen(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    screw(l, r, false)
}
fn tighten(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    screw(l, r, true)
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        COME | FETCH => Touch::Taken,
        ASK | LAST | LISTEN | OPEN => Touch::Waits,
        HUSH | TWO => Touch::Held,
        FOLD => Touch::Pressed,
        ROUND | SEEK => Touch::Read,
        WIND | SNAG | PICK => Touch::Drawn,
        TUG | CUT => Touch::Blanked,
        MIRROR | LEAN | MIST => Touch::Looked,
        HOME | TURN => Touch::Governed,
        BACK => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- what flies off it, and what one hears

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let b = bloom(c);
    let o = j.pivot(NECK[2]);
    let down = Quat::from_mat3a(&j.at(NECK[2]).matrix3) * Vec3::NEG_Y;
    if c.full <= 0.0 { return }
    let mut glow = |at: Vec3, far: f32, much: f32, hue: u32| if much > 0.02 { out.push(Fx { what: Stuff::Glow, at, way: Vec3::X * far, much, hue }) };
    // ---- the light in the flower: over their heads, and then all round them
    let shine = b.halo[1].min(1.3);
    glow(o + down * (6.0 + 17.0 * b.halo[0]), 84.0, 0.50 * shine, COMB);
    // (when it is shut it is much brighter in there than it need be, and one sees it through whatever is thinner than the rest)
    let shut = match c.beat.what { FOLD => c.from(0.5, 1.0), LAST | ROUND | WIND | SNAG => 1.0, TUG => 1.0 - c.from(c.beat.when - 0.02, c.beat.when + 0.08), _ => 0.0 };
    glow(neck(c) + Vec3::new(0.0, 9.0, 0.0), 40.0, 1.5 * shut * (0.86 + 0.14 * (c.t * 13.0).sin()), COMB);
    match c.beat.what {
        ROUND => {
            let a = -c.since() * 200.0 * c.from(0.0, 0.5);
            for i in 0..2 {
                glow(o + down * (3.0 + 20.0 * b.halo[0]) + way(a + 180.0 * i as f32) * 15.0, 40.0, 0.9, COMB);
            }
        }
        WIND | SNAG | TUG => glow(o + down * 13.0 + way(-c.since() * 150.0) * 15.0, 36.0, 0.7 * shine, COMB),
        _ => {}
    }
    // ---- and whatever has been taken out of somebody, wherever that is just now
    let ghost = 0xFFC48A;
    let bottle = j.at(BOTTLE).transform_point3(BOTTLED - Vec3::Y * 4.0);
    glow(bottle - Vec3::Z * 3.0, 34.0, 0.55 * full(c), ghost);
    let w = wound(c);
    glow(j.pivot(REEL) + Vec3::NEG_Z * 6.0, 30.0 + 40.0 * w, 0.75 * (w - 0.2), ghost);
    let [far, tail, thick] = runs(c);
    glow(thread_at(c, (far + tail) * 0.5) + Vec3::NEG_Z * 2.0, 26.0, 0.5 * thick * far, ghost);
    if matches!(c.beat.what, PICK | SLIP | CUT | DROP) && load(c).soul {
        glow(j.at(HOOK).transform_point3(HOOKED - Vec3::Y * 10.0), 30.0, 0.6, ghost);
    }
    match c.beat.what {
        // what is left of whoever that was
        WRITE if load(c).soul && c.k > 0.34 && c.k < 0.60 => {
            let from = j.at(BOTTLE).transform_point3(BOTTLED + Vec3::Y);
            out.push(Fx { what: Stuff::Drip, at: from, way: BOWL + Vec3::Y * 2.0 - from, much: 3.4 * c.over(0.34, 0.38, 0.50, 0.60), hue: ghost });
        }
        POUR if c.k > 0.4 && c.k < 0.94 => out.push(Fx { what: Stuff::Embers, at: bottle, way: Vec3::Y * 5.0, much: 0.06, hue: ghost }),
        TUG if c.done() && c.k < c.beat.when + 0.10 => {
            let (p, d) = nape(c);
            out.push(Fx { what: Stuff::Arc, at: p + d * 2.0, way: d * 7.0 + Vec3::Y * 3.0, much: 1.0 - (c.k - c.beat.when) * 10.0, hue: 0xFFE0B0 });
        }
        CUT if c.done() && c.k < c.beat.when + 0.08 => out.push(Fx { what: Stuff::Sparks, at: temple(c) - into(c) * 5.0, way: Vec3::new(8.0, 4.0, -10.0), much: 0.12, hue: 0xFFE0B0 }),
        _ => {}
    }
}
const COMB: u32 = 0xFFE0B8;

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        COME => &[Heard(0.04, "reach", 0.25), Heard(0.30, "vertebra", 0.2), Heard(0.72, "clamp", 0.22)],
        ASK => &[Heard(0.10, "vertebra", 0.2), Heard(0.34, "porcelain", 0.12), Heard(0.62, "breath", 0.2)],
        WRITE => &[Heard(0.05, "scribble", 0.3), Heard(0.16, "clink", 0.2), Heard(0.28, "scribble", 0.3), Heard(0.37, "bubbles", 0.25), Heard(0.51, "scribble", 0.3), Heard(0.74, "scribble", 0.35), Heard(0.95, "clink", 0.2)],
        HUSH => &[Heard(0.06, "porcelain", 0.12), Heard(0.24, "silk", 0.15), Heard(0.66, "silk", 0.15)],
        FOLD => &[Heard(0.02, "vertebra", 0.25), Heard(0.12, "porcelain", 0.2), Heard(0.22, "porcelain", 0.2), Heard(0.32, "porcelain", 0.2), Heard(0.42, "porcelain", 0.2), Heard(0.52, "porcelain", 0.2), Heard(0.62, "porcelain", 0.2), Heard(0.72, "porcelain", 0.2)],
        LAST => &[Heard(0.30, "breath", 0.2), Heard(0.64, "vertebra", 0.2), Heard(0.90, "porcelain", 0.3)],
        ROUND => &[Heard(0.02, "aperture", 0.2), Heard(0.10, "light_round", 0.35)],
        WIND if b.arg == 0 => &[Heard(0.03, "wire_run", 0.35), Heard(0.36, "wire_run", 0.35), Heard(0.69, "wire_run", 0.35)],
        WIND => &[Heard(0.03, "wire_run", 0.3), Heard(0.52, "wire_run", 0.25), Heard(0.90, "ratchet", 0.2)],
        SNAG => &[Heard(0.04, "wire_taut", 0.35), Heard(0.37, "one_thread", 0.4), Heard(0.69, "one_thread", 0.35)],
        TUG => &[Heard(0.05, "wire_twist", 0.3), Heard(0.30, "wire_taut", 0.35), Heard(0.80, "come_free", 0.40)],
        OPEN => &[Heard(0.06, "iris", 0.2), Heard(0.30, "old_breath", 0.15)],
        MIRROR => &[Heard(0.04, "creak_brass", 0.2), Heard(0.56, "vertebra", 0.15)],
        POUR => &[Heard(0.14, "clink", 0.2), Heard(0.36, "thread_in", 0.35), Heard(0.90, "tick", 0.2)],
        SHOW => &[Heard(0.30, "clink", 0.12)],
        NAME => &[Heard(0.30, "page", 0.3), Heard(0.54, "wipe", 0.2), Heard(0.74, "wipe", 0.2)],
        SHELVE => &[Heard(0.50, "clink", 0.3), Heard(0.60, "tick", 0.2)],
        TWO => &[Heard(0.20, "porcelain", 0.2), Heard(0.34, "clink", 0.15), Heard(0.55, "porcelain", 0.2)],
        SEEK => &[Heard(0.12, "needle", 0.2), Heard(0.40, "tick", 0.2), Heard(0.66, "tick", 0.2), Heard(0.92, "tick", 0.25)],
        PICK => &[Heard(0.08, "one_thread", 0.35), Heard(0.60, "aperture", 0.15)],
        SLIP => &[Heard(0.10, "one_thread", 0.2), Heard(0.74, "tick", 0.2)],
        CUT => &[Heard(0.20, "vertebra", 0.2), Heard(0.46, "snip", 0.40)],
        DROP => &[Heard(0.62, "thread_drop", 0.2), Heard(0.80, "clink", 0.15)],
        LEAVE | HANG => &[Heard(0.10, "reach", 0.15), Heard(0.42, "clink", 0.25)],
        FETCH => &[Heard(0.05, "reach", 0.2), Heard(0.36, "clink", 0.25), Heard(0.60, "ratchet", 0.15)],
        HOME => &[Heard(0.40, "scrape", 0.15), Heard(0.64, "clunk", 0.4)],
        TURN => &[Heard(0.04, "wire_taut", 0.15), Heard(0.36, "governor", 0.40)],
        LISTEN => &[Heard(0.10, "vertebra", 0.15), Heard(0.40, "pulse", 0.2)],
        LEAN => &[Heard(0.04, "vertebra", 0.2), Heard(0.46, "aperture", 0.2), Heard(0.78, "aperture", 0.2)],
        MIST => &[Heard(0.10, "creak_brass", 0.15), Heard(0.72, "vertebra", 0.15)],
        BACK => &[Heard(0.06, "iris", 0.2), Heard(0.20, "vertebra", 0.2)],
        DONE => &[Heard(0.06, "iris", 0.15)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::BLANKER,
    draw: frame,
    calls: "the hood",
    says: "It has its arms round whoever sits there. What it takes out of them is wound up, and put in a bottle, and the bottle is given a label.",
    ways: &[
        Way { calls: "wipe", says: "They may say something first. After that there is somebody there, and that is all. It holds up a glass to them.", plan: wipe },
        Way { calls: "take one day", says: "One thread, and it is cut. It is the one they would rather not have had, or the nearest to it.", plan: day },
        Way { calls: "loosen the screw", says: "Half a turn to the left. They can say no after that. It takes a step back.", plan: loosen },
        Way { calls: "tighten the screw", says: "Half a turn to the right. If they were going to say something, they were not.", plan: tighten },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("hum_coil", 0.2)),
    places: 1,
    ports: &[],
    solid: &[[-14.0, 0.0, 14.0, 14.0, 110.0, 38.0], [22.0, 0.0, -7.0, 40.0, 58.0, 16.0], [-36.0, 0.0, -13.0, -20.0, 62.0, 4.0], [23.0, 0.0, -36.0, 32.0, 8.0, -7.0], [-32.0, 0.0, -36.0, -23.0, 8.0, -13.0]],
}];
