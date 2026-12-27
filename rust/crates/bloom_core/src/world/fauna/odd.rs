//! Everything that is neither on four legs nor a bird: fish, snakes, what has six legs or eight, what
//! has none, and whatever only counts by the dozen.

use super::horn::beam;
use super::shop::*;
use super::{Body, Form, Leg};
use glam::{Quat, Vec3};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

// ------------------------------------------------------------- fish

#[derive(Clone, Copy, Debug)]
pub struct Fish {
    pub fine: f32,
    pub long: f32,
    pub deep: f32,
    pub wide: f32,
    /// where it is thickest, 0 the nose .. 1 the tail
    pub thick_at: f32,
    /// height and length of the tail fin, and how deeply it is cut
    pub tail: [f32; 3],
    /// back fin: where, how long, how high
    pub back: [f32; 3],
    /// breast fins
    pub breast: f32,
    /// length of the jaws
    pub jaw: f32,
    pub shark: bool,
}

#[derive(Clone, Debug, Default)]
pub struct FishForm {
    /// nose to tail
    pub spine: Vec<u8>,
    pub fins: [u8; 2],
    pub jaw: u8,
    pub long: f32,
    pub half: f32,
}

pub fn fish(q: &Fish) -> Body {
    let mut s = Shop::new(q.fine);
    let y = q.deep * 0.5;
    let l = q.long;
    let z = |t: f32| l * (t - 0.42);
    let mut f = FishForm { long: l, half: y, ..Default::default() };
    let mut up = 0;
    for t in [0.18f32, 0.42, 0.66, 0.86] {
        up = s.bone(up, v(0.0, y, z(t)));
        f.spine.push(up);
    }
    let b = f.spine.clone();
    let bone = |t: f32| if t < 0.24 { (b[0], b[0], 0.0) } else if t < 0.40 { (b[0], b[1], 0.5) } else if t < 0.52 { (b[1], b[1], 0.0) } else if t < 0.66 { (b[1], b[2], 0.5) } else if t < 0.78 { (b[2], b[2], 0.0) } else if t < 0.90 { (b[2], b[3], 0.5) } else { (b[3], b[3], 0.0) };
    let r = |t: f32, w: f32, d: f32| { let k = bone(t); Ring::new(v(0.0, y, z(t)), q.wide * 0.5 * w, q.deep * 0.5 * d, q.deep * 0.5 * d, 0.30, k.0).on(k.0, k.1, k.2) };
    let m = q.thick_at;
    s.tube(Reg::Scale, Vec3::Y, &[r(0.92, 0.18, 0.22), r(0.80, 0.34, 0.34), r(lerp(m, 1.0, 0.45), 0.70, 0.72), r(m, 1.0, 1.0), r(m * 0.55, 0.94, 0.86), r(m * 0.22, 0.72, 0.60), r(0.0, 0.34, 0.26)], [None, Some(Reg::Scale)]);
    f.jaw = s.bone(b[0], v(0.0, y - q.deep * 0.12, z(q.jaw * 0.9)));
    let j = f.jaw;
    s.tube(Reg::Scale, Vec3::Y, &[Ring::new(v(0.0, y - q.deep * 0.18, z(q.jaw)), q.wide * 0.34, q.deep * 0.05, q.deep * 0.16, 0.25, j), Ring::new(v(0.0, y - q.deep * 0.13, z(0.01)), q.wide * 0.16, q.deep * 0.03, q.deep * 0.08, 0.25, j)], [None, Some(Reg::Mouth)]);
    let e = (q.deep * 0.13).clamp(0.6, 1.6);
    for x in [-1.0f32, 1.0] {
        let t = m * 0.30;
        s.block(Reg::Eye, v(x * q.wide * 0.38, y + q.deep * 0.14, z(t)), v(0.5, e, e), Quat::IDENTITY, [1.0, 1.0], b[0]);
    }
    let [th, tl, cut] = q.tail;
    let (a, t) = (z(0.90), b[3]);
    for k in [-1.0f32, 1.0] {
        let big = if q.shark && k > 0.0 { 1.3 } else if q.shark { 0.7 } else { 1.0 };
        s.leaf(Reg::Fin, [v(0.0, y, a), v(0.0, y + k * q.deep * 0.10, a), v(0.0, y + k * th * 0.5 * big, a + tl * lerp(1.0, 1.12, cut) * big), v(0.0, y + k * th * 0.06, a + tl * (1.0 - cut * 0.6))], t, 1.0);
    }
    let [ba, bl, bh] = q.back;
    if bh > 0.0 {
        let k = bone(ba + bl * 0.5);
        let on = |t: f32| y + q.deep * 0.5 * if t < m { 0.92 } else { lerp(1.0, 0.34, ((t - m) / (0.86 - m)).clamp(0.0, 1.0)) } - 0.3;
        s.leaf(Reg::Fin, [v(0.0, on(ba), z(ba)), v(0.0, on(ba + bl), z(ba + bl)), v(0.0, on(ba + bl) + bh * if q.shark { 0.2 } else { 0.5 }, z(ba + bl) + bh * 0.4), v(0.0, on(ba) + bh, z(ba) + bl * l * if q.shark { 0.75 } else { 0.35 })], k.0, 0.8);
        let u = |t: f32| 2.0 * y - on(t);
        s.leaf(Reg::Fin, [v(0.0, u(0.66), z(0.66)), v(0.0, u(0.76), z(0.76)), v(0.0, u(0.76) - bh * 0.4, z(0.80)), v(0.0, u(0.66) - bh * 0.7, z(0.72))], b[2], 0.8);
    }
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        let p = v(x * q.wide * 0.40, y - q.deep * 0.20, z(m * 0.72));
        f.fins[i] = s.bone(b[0], p);
        let k = q.breast;
        s.leaf(Reg::Fin, [p, p + v(0.0, 0.0, k * 0.4), p + v(x * k * 0.9, -k * 0.30, k * 1.0), p + v(x * k, -k * 0.34, k * 0.5)], f.fins[i], 0.8);
        s.leaf(Reg::Fin, [v(x * q.wide * 0.2, y - q.deep * 0.46, z(0.56)), v(x * q.wide * 0.2, y - q.deep * 0.44, z(0.62)), v(x * q.wide * 0.4, y - q.deep * 0.46 - k * 0.4, z(0.66)), v(x * q.wide * 0.4, y - q.deep * 0.48 - k * 0.4, z(0.61))], b[1], 0.8);
    }
    s.into_body(Form::Fish(f))
}

// ------------------------------------------------------------- snakes and eels

#[derive(Clone, Copy, Debug)]
pub struct Snake {
    pub fine: f32,
    pub long: f32,
    pub thick: f32,
    pub head: [f32; 3],
    /// a fin along back and belly
    pub fin: f32,
    /// a ring of teeth in place of jaws
    pub maw: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SnakeForm {
    pub links: Vec<u8>,
    pub jaw: u8,
    pub link: f32,
    pub half: f32,
}
pub const LINKS: usize = 11;

pub fn snake(q: &Snake) -> Body {
    let mut s = Shop::new(q.fine);
    let y = q.thick * 0.5;
    let link = q.long / LINKS as f32;
    let mut f = SnakeForm { link, half: y, ..Default::default() };
    // the head is the first link, and each one after hangs on the one before
    let mut up = 0;
    for i in 0..LINKS {
        up = s.bone(up, v(0.0, y, link * i as f32));
        f.links.push(up);
    }
    let b = f.links.clone();
    let mut rings = vec![];
    for i in 0..=LINKS * 2 {
        let t = i as f32 / (LINKS * 2) as f32;
        let k = (i / 2).min(LINKS - 1);
        let w = if t < 0.12 { lerp(0.62, 0.86, t / 0.12) } else if t < 0.55 { lerp(0.86, 1.0, ((t - 0.12) / 0.2).min(1.0)) } else { lerp(1.0, 0.16, ((t - 0.55) / 0.45).powf(1.2)) } * y;
        let r = Ring::new(v(0.0, y, link * i as f32 * 0.5), w, w * 0.95, w * 0.92, 0.28, b[k]);
        rings.push(if i % 2 == 0 && i > 0 && i < LINKS * 2 { r.on(b[k - 1], b[k], 0.5) } else { r });
    }
    s.tube(Reg::Scale, Vec3::Y, &rings, [None, None]);
    let [hw, hh, hl] = q.head;
    let h = b[0];
    f.jaw = s.bone(h, v(0.0, y - hh * 0.12, -hl * 0.05));
    if q.maw {
        // no jaw at all: a pit with rows of rasps
        s.tube(Reg::Skin, Vec3::Y, &[Ring::new(v(0.0, y, 0.6), hw * 0.42, hh * 0.44, hh * 0.44, 0.3, h), Ring::new(v(0.0, y, -hl * 0.6), hw * 0.5, hh * 0.5, hh * 0.5, 0.3, h), Ring::new(v(0.0, y, -hl), hw * 0.46, hh * 0.46, hh * 0.46, 0.3, f.jaw)], [None, Some(Reg::Mouth)]);
        for i in 0..8 {
            let a = i as f32 / 8.0 * std::f32::consts::TAU;
            let c = v(a.sin() * hw * 0.36, y + a.cos() * hh * 0.36, -hl);
            s.block(Reg::Tooth, c, v(0.5, 0.5, 1.1), Quat::from_rotation_z(-a) * Quat::from_rotation_x(0.6), [0.3, 1.0], f.jaw);
            let d = v(a.sin() * hw * 0.56, y + a.cos() * hh * 0.56, -hl + 0.3);
            s.leaf(Reg::Skin, [d, d + v(0.2, 0.0, 0.3), d + v(a.sin() * 1.6, a.cos() * 1.6, -1.8), d + v(a.sin() * 1.6 - 0.2, a.cos() * 1.6, -1.9)], f.jaw, 0.0);
        }
    } else {
        let r = |z: f32, w: f32, u: f32, d: f32| Ring::new(v(0.0, y, z), hw * w, hh * u, hh * d, 0.26, h);
        s.tube(Reg::Scale, Vec3::Y, &[r(link * 0.3, 0.34, 0.34, 0.30), r(-hl * 0.12, 0.50, 0.50, 0.12), r(-hl * 0.55, 0.42, 0.42, 0.10), r(-hl, 0.22, 0.18, 0.08)], [None, Some(Reg::Scale)]);
        s.tube(Reg::Scale, Vec3::Y, &[Ring::new(v(0.0, y - hh * 0.16, 0.0), hw * 0.42, 0.05, hh * 0.24, 0.26, f.jaw), Ring::new(v(0.0, y - hh * 0.14, -hl * 0.94), hw * 0.20, 0.04, hh * 0.12, 0.26, f.jaw)], [None, Some(Reg::Mouth)]);
        for x in [-1.0f32, 1.0] {
            s.block(Reg::Eye, v(x * hw * 0.41, y + hh * 0.20, -hl * 0.42), v(0.4, hh * 0.22, hh * 0.24), Quat::IDENTITY, [1.0, 1.0], h);
            if q.fin == 0.0 {
                s.block(Reg::Tooth, v(x * hw * 0.14, y - hh * 0.24, -hl * 0.84), v(0.16, hh * 0.34, 0.16), Quat::from_rotation_x(-0.3), [1.0, 1.0], h);
                s.leaf(Reg::Mouth, [v(x * 0.03, y - hh * 0.10, -hl), v(x * 0.16, y - hh * 0.10, -hl), v(x * 0.42, y - hh * 0.10, -hl - 1.9), v(x * 0.30, y - hh * 0.10, -hl - 1.9)], f.jaw, 0.0);
            }
        }
    }
    if q.fin > 0.0 {
        for i in 3..LINKS {
            let (a, z0, z1) = (b[i], link * i as f32, link * (i + 1) as f32);
            let k = q.fin * if i == LINKS - 1 { 0.6 } else { 1.0 };
            let w = |t: f32| lerp(1.0, 0.16, ((t - 0.55) / 0.45).clamp(0.0, 1.0).powf(1.2)) * y;
            let (w0, w1) = (w(i as f32 / LINKS as f32), w((i + 1) as f32 / LINKS as f32));
            for d in [1.0f32, -1.0] {
                s.leaf(Reg::Fin, [v(0.0, y + d * w0 * 0.8, z0), v(0.0, y + d * w1 * 0.8, z1), v(0.0, y + d * (w1 + k), z1), v(0.0, y + d * (w0 + k), z0)], a, 0.0);
            }
        }
    }
    s.into_body(Form::Snake(f))
}

// ------------------------------------------------------------- six legs, eight legs

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Jaws {
    None,
    /// crab: on arms of their own
    Pincers,
    /// tick: a barbed snout
    Snout,
    /// beetle, ant lion: from the sides
    Sickles,
    /// wind scorpion: two beaks side by side
    Shears,
}
#[derive(Clone, Copy, Debug)]
pub struct Bug {
    pub fine: f32,
    /// the part the legs are on, and what trails behind it
    pub body: [f32; 3],
    pub tail: [f32; 3],
    pub head: [f32; 3],
    pub pairs: u8,
    /// upper, lower, thickness
    pub leg: [f32; 3],
    /// how high it carries itself
    pub ride: f32,
    pub jaws: (Jaws, f32),
    /// stalks for the eyes
    pub stalk: f32,
    pub feelers: f32,
    /// goes sideways
    pub crab: bool,
    /// hair on it
    pub hair: f32,
    /// wing cases over the tail
    pub cased: bool,
}
#[derive(Clone, Debug, Default)]
pub struct BugForm {
    pub body: u8,
    pub tail: u8,
    pub head: u8,
    /// left and right
    pub jaws: [u8; 2],
    pub arms: [[u8; 2]; 2],
    pub feel: [u8; 2],
    pub legs: Vec<Leg>,
    pub ride: f32,
    pub crab: bool,
    pub snout: bool,
}

pub fn bug(q: &Bug) -> Body {
    let mut s = Shop::new(q.fine);
    let [w, h, l] = q.body;
    let y = q.ride + h * 0.5;
    let c = v(0.0, y, 0.0);
    let mut f = BugForm { ride: q.ride, crab: q.crab, snout: q.jaws.0 == Jaws::Snout, ..Default::default() };
    f.body = s.bone(0, c);
    let b = f.body;
    let r = |z: f32, k: f32, u: f32, d: f32| Ring::new(c + v(0.0, 0.0, l * z), w * 0.5 * k, h * u, h * d, 0.28, b);
    s.tube(Reg::Shell, Vec3::Y, &[r(0.50, 0.60, 0.28, 0.24), r(0.30, 0.94, 0.46, 0.42), r(0.0, 1.0, 0.52, 0.48), r(-0.30, 0.90, 0.44, 0.40), r(-0.50, 0.56, 0.24, 0.22)], [Some(Reg::Shell), Some(Reg::Shell)]);
    let t0 = c + v(0.0, 0.0, l * 0.44);
    f.tail = s.bone(b, t0);
    let [tw, th, tl] = q.tail;
    if tl > 0.0 {
        let r = |z: f32, k: f32, u: f32, d: f32| Ring::new(t0 + v(0.0, th * 0.06, tl * z), tw * 0.5 * k, th * u, th * d, 0.30, f.tail);
        s.tube(if q.cased { Reg::Plate } else { Reg::Skin }, Vec3::Y, &[r(-0.06, 0.40, 0.24, 0.22), r(0.12, 0.80, 0.42, 0.38), r(0.40, 1.0, 0.52, 0.50), r(0.70, 0.90, 0.46, 0.46), r(0.92, 0.54, 0.26, 0.28), r(1.0, 0.24, 0.10, 0.12)], [Some(Reg::Skin), Some(Reg::Skin)]);
    }
    let [hw, hh, hl] = q.head;
    let h0 = c + v(0.0, -h * 0.04, -l * 0.44);
    f.head = s.bone(b, h0);
    let hd = f.head;
    let z = |k: f32| h0 + v(0.0, 0.0, -hl * k);
    if hl > 0.0 {
        s.tube(Reg::Shell, Vec3::Y, &[Ring::new(z(-0.1), hw * 0.34, hh * 0.34, hh * 0.34, 0.26, hd), Ring::new(z(0.35), hw * 0.5, hh * 0.5, hh * 0.5, 0.26, hd), Ring::new(z(1.0), hw * 0.34, hh * 0.32, hh * 0.32, 0.26, hd)], [None, Some(Reg::Mouth)]);
    }
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        // eyes
        let e = (hh * 0.24).max(0.5);
        if q.stalk > 0.0 {
            let p = z(0.3) + v(x * hw * 0.30, hh * 0.3, 0.0);
            beam(&mut s, Reg::Limb, hd, &[p, p + v(x * 0.2, q.stalk, -0.3)], e * 0.4, e * 0.34);
            s.block(Reg::Eye, p + v(x * 0.2, q.stalk + e * 0.4, -0.3), Vec3::splat(e), Quat::IDENTITY, [1.0, 1.0], hd);
        } else {
            for k in 0..if q.pairs == 4 { 2 } else { 1 } {
                s.block(Reg::Eye, z(0.62 - 0.26 * k as f32) + v(x * hw * (0.20 + 0.16 * k as f32), hh * (0.42 - 0.06 * k as f32), 0.0), Vec3::splat(e * (1.0 - 0.3 * k as f32)), Quat::IDENTITY, [1.0, 1.0], hd);
            }
        }
        // jaws
        let (kind, k) = q.jaws;
        let root = z(0.9) + v(x * hw * 0.26, -hh * 0.10, 0.0);
        match kind {
            Jaws::Pincers => {
                let a = c + v(x * w * 0.40, -h * 0.06, -l * 0.36);
                let el = a + v(x * k * 0.62, h * 0.10, -k * 0.30);
                f.arms[i][0] = s.bone(b, a);
                f.arms[i][1] = s.bone(f.arms[i][0], el);
                let (up, fo) = (f.arms[i][0], f.arms[i][1]);
                beam(&mut s, Reg::Limb, up, &[a, el], k * 0.15, k * 0.17);
                let hand = el + v(-x * k * 0.16, 0.0, -k * 0.34);
                s.tube(Reg::Limb, Vec3::Y, &[Ring::new(el, k * 0.13, k * 0.13, k * 0.13, 0.25, fo), Ring::new(hand, k * 0.24, k * 0.28, k * 0.26, 0.25, fo), Ring::new(hand + v(-x * k * 0.06, 0.02, -k * 0.30), k * 0.16, k * 0.22, k * 0.20, 0.25, fo)], [Some(Reg::Limb), Some(Reg::Limb)]);
                let tip = hand + v(-x * k * 0.06, 0.0, -k * 0.28);
                beam(&mut s, Reg::Claw, fo, &[tip + v(x * k * 0.08, -k * 0.08, 0.0), tip + v(x * k * 0.10, -k * 0.10, -k * 0.28), tip + v(-x * k * 0.04, -k * 0.02, -k * 0.52)], k * 0.10, k * 0.03);
                f.jaws[i] = s.bone(fo, tip + v(0.0, k * 0.12, 0.0));
                beam(&mut s, Reg::Claw, f.jaws[i], &[tip + v(0.0, k * 0.12, 0.0), tip + v(x * k * 0.02, k * 0.20, -k * 0.26), tip + v(-x * k * 0.06, k * 0.06, -k * 0.50)], k * 0.09, k * 0.03);
                if q.hair > 0.0 {
                    for j in 0..5 {
                        let p = hand + v(x * k * 0.2, k * (-0.2 + 0.1 * j as f32), k * (0.12 - 0.1 * j as f32));
                        s.leaf(Reg::Silk, [p + v(0.0, 0.5, 0.0), p + v(0.0, -0.5, 0.0), p + v(x * q.hair, -0.9, 0.5), p + v(x * q.hair, 0.4, 0.5)], fo, 2.0);
                    }
                }
            }
            Jaws::Snout => {
                f.jaws[i] = s.bone(hd, root);
                if i == 0 {
                    beam(&mut s, Reg::Mouth, hd, &[z(0.9), z(1.0) + v(0.0, -k * 0.1, -k)], hw * 0.13, hw * 0.05);
                }
                beam(&mut s, Reg::Limb, f.jaws[i], &[root + v(x * hw * 0.10, 0.0, 0.0), root + v(x * hw * 0.20, hh * 0.05, -k * 0.55), root + v(x * hw * 0.10, -hh * 0.05, -k * 0.95)], hw * 0.11, hw * 0.08);
            }
            Jaws::Sickles => {
                f.jaws[i] = s.bone(hd, root);
                beam(&mut s, Reg::Claw, f.jaws[i], &[root, root + v(x * k * 0.34, 0.0, -k * 0.30), root + v(x * k * 0.30, 0.0, -k * 0.74), root + v(-x * k * 0.06, 0.0, -k)], k * 0.10, k * 0.025);
                for t in [0.44f32, 0.62] {
                    let p = root + v(x * k * 0.30, 0.0, -k * t);
                    beam(&mut s, Reg::Claw, f.jaws[i], &[p, p + v(-x * k * 0.15, 0.0, -k * 0.05)], k * 0.035, k * 0.012);
                }
            }
            Jaws::Shears => {
                f.jaws[i] = s.bone(hd, root);
                let r = |t: f32, w: f32, u: f32, d: f32| Ring::new(root + v(0.0, 0.0, -k * t), w, u, d, 0.25, f.jaws[i]);
                s.tube(Reg::Limb, Vec3::Y, &[r(-0.1, hw * 0.20, hh * 0.36, hh * 0.30), r(0.35, hw * 0.24, hh * 0.44, hh * 0.40), r(0.62, hw * 0.12, hh * 0.22, hh * 0.24)], [None, None]);
                for d in [1.0f32, -1.0] {
                    beam(&mut s, Reg::Claw, f.jaws[i], &[root + v(0.0, d * hh * 0.20, -k * 0.58), root + v(0.0, d * hh * 0.24, -k * 0.84), root + v(0.0, d * hh * 0.03, -k * 1.06)], hh * 0.10, hh * 0.03);
                }
            }
            Jaws::None => f.jaws[i] = s.bone(hd, root),
        }
        f.feel[i] = s.bone(hd, z(0.7) + v(x * hw * 0.22, hh * 0.3, 0.0));
        if q.feelers > 0.0 {
            let p = z(0.7) + v(x * hw * 0.22, hh * 0.3, 0.0);
            let k = q.feelers;
            let shears = kind == Jaws::Shears;
            beam(&mut s, Reg::Limb, f.feel[i], &[p, p + v(x * k * 0.30, k * if shears { 0.02 } else { 0.30 }, -k * 0.40), p + v(x * k * 0.42, k * if shears { -0.14 } else { 0.24 }, -k * 0.95)], if shears { q.leg[2] * 0.5 } else { 0.28 }, if shears { q.leg[2] * 0.42 } else { 0.34 });
        }
    }
    if q.hair > 0.0 && q.jaws.0 != Jaws::Pincers {
        for i in 0..14 {
            let t = i as f32 / 13.0;
            let x = if i % 2 == 0 { -1.0 } else { 1.0 };
            let p = t0 + v(x * tw * 0.40, th * 0.2, tl * t * 0.9);
            s.leaf(Reg::Silk, [p + v(0.0, 0.0, -0.8), p + v(0.0, 0.0, 0.8), p + v(x * q.hair, q.hair * 0.5, 1.4), p + v(x * q.hair, q.hair * 0.5, 0.6)], f.tail, 2.0);
        }
    }
    // ---- legs
    let [up, lo, th] = q.leg;
    let n = q.pairs as usize;
    for i in 0..n * 2 {
        let (pair, x) = (i / 2, if i % 2 == 0 { -1.0f32 } else { 1.0 });
        let t = if n > 1 { pair as f32 / (n - 1) as f32 } else { 0.5 };
        // the first reach forward, the last back
        let a = lerp(-0.72, 0.86, t);
        let d = v(x * a.cos(), 0.0, a.sin());
        let hip = c + v(x * w * 0.40, -h * 0.10, l * lerp(-0.30, 0.34, t));
        let rise = (up * 0.62).min(up);
        let flat = (up * up - rise * rise).max(0.0).sqrt();
        let knee = hip + d * flat + Vec3::Y * rise;
        let drop = knee.y - th * 0.2;
        let out = (lo * lo - drop * drop).max(lo * lo * 0.05).sqrt();
        let foot = v(knee.x + d.x * out, th * 0.2, knee.z + d.z * out);
        let u = s.bone(b, hip);
        let k = s.bone(u, knee);
        let e = s.bone(k, foot);
        beam(&mut s, Reg::Limb, u, &[hip, hip.lerp(knee, 0.5) + Vec3::Y * up * 0.05, knee], th * 0.62, th * 0.46);
        beam(&mut s, Reg::Limb, k, &[knee, knee.lerp(foot, 0.4), foot], th * 0.44, th * 0.16);
        f.legs.push(Leg { up: u, low: k, foot: e, root: b, hip, knee, ankle: foot, front: true, side: x, bend: Vec3::Y + d * 0.4 });
    }
    s.into_body(Form::Bug(f))
}

// ------------------------------------------------------------- by the dozen

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mite { Bird, Bat, Butterfly, Moth, Bee, Spark, Fry }
#[derive(Clone, Copy, Debug)]
pub struct Swarm {
    pub fine: f32,
    pub kind: Mite,
    pub n: u8,
    /// length of one of them
    pub size: f32,
}
#[derive(Clone, Debug, Default)]
pub struct SwarmForm {
    /// body, and wings or tail
    pub each: Vec<[u8; 3]>,
    pub kind: Option<Mite>,
    pub size: f32,
}

pub fn swarm(q: &Swarm) -> Body {
    let mut s = Shop::new(q.fine);
    let k = q.size;
    let mut f = SwarmForm { kind: Some(q.kind), size: k, ..Default::default() };
    for i in 0..q.n {
        // (they lie side by side until somebody sends them up)
        let c = v(i as f32 * k * 3.0 - q.n as f32 * k * 1.5, k * 0.5, 0.0);
        let b = s.bone(0, c);
        let a = s.bone(b, c + v(-k * 0.10, k * 0.06, 0.0));
        let d = s.bone(b, c + v(k * 0.10, k * 0.06, 0.0));
        let r = |z: f32, w: f32, h: f32| Ring::new(c + v(0.0, 0.0, z * k), w * k, h * k, h * k, 0.24, b);
        let wings = |s: &mut Shop, reg: Reg, p: &[[f32; 2]; 4], fray: f32| {
            for (x, bone) in [(-1.0f32, a), (1.0, d)] {
                let g = |i: usize| c + v(x * (0.10 + p[i][0]) * k, k * 0.06, p[i][1] * k);
                s.leaf(reg, [g(0), g(1), g(2), g(3)], bone, fray);
            }
        };
        match q.kind {
            Mite::Bird => {
                s.tube(Reg::Down, Vec3::Y, &[r(0.36, 0.07, 0.05), r(0.10, 0.14, 0.13), r(-0.18, 0.13, 0.13), r(-0.34, 0.10, 0.11), r(-0.44, 0.03, 0.03)], [Some(Reg::Down), Some(Reg::Beak)]);
                s.leaf(Reg::Fan, [c + v(-0.05 * k, 0.0, 0.30 * k), c + v(0.05 * k, 0.0, 0.30 * k), c + v(0.12 * k, 0.0, 0.62 * k), c + v(-0.12 * k, 0.0, 0.62 * k)], b, 0.8);
                wings(&mut s, Reg::Wing, &[[0.0, -0.20], [0.0, 0.12], [0.78, 0.16], [0.70, -0.10]], 0.8);
            }
            Mite::Bat => {
                s.tube(Reg::Coat, Vec3::Y, &[r(0.24, 0.06, 0.06), r(0.0, 0.14, 0.13), r(-0.22, 0.11, 0.11), r(-0.36, 0.05, 0.05)], [Some(Reg::Coat), Some(Reg::Nose)]);
                for x in [-1.0f32, 1.0] {
                    s.leaf(Reg::Ear, [c + v(x * 0.03 * k, 0.08 * k, -0.26 * k), c + v(x * 0.11 * k, 0.06 * k, -0.26 * k), c + v(x * 0.13 * k, 0.26 * k, -0.24 * k), c + v(x * 0.08 * k, 0.26 * k, -0.24 * k)], b, 0.0);
                }
                wings(&mut s, Reg::Silk, &[[0.0, -0.20], [0.0, 0.26], [0.62, 0.34], [0.66, -0.26]], 1.6);
                wings(&mut s, Reg::Silk, &[[0.66, -0.26], [0.62, 0.34], [1.24, 0.30], [1.20, 0.04]], 1.6);
            }
            Mite::Butterfly | Mite::Moth => {
                let fat = if q.kind == Mite::Moth { 1.7 } else { 1.0 };
                s.tube(Reg::Coat, Vec3::Y, &[r(0.40, 0.02 * fat, 0.02 * fat), r(0.05, 0.05 * fat, 0.05 * fat), r(-0.24, 0.045 * fat, 0.045 * fat), r(-0.36, 0.03, 0.03)], [Some(Reg::Coat), Some(Reg::Coat)]);
                wings(&mut s, Reg::Wing, &[[-0.06, -0.20], [-0.06, 0.06], [0.74, 0.02], [0.82, -0.46]], 0.0);
                wings(&mut s, Reg::Under, &[[-0.06, 0.02], [-0.06, 0.24], [0.46, 0.56], [0.62, 0.10]], 0.8);
                for x in [-1.0f32, 1.0] {
                    s.leaf(if fat > 1.0 { Reg::Silk } else { Reg::Limb }, [c + v(x * 0.01 * k, 0.03 * k, -0.34 * k), c + v(x * 0.03 * k, 0.03 * k, -0.34 * k), c + v(x * 0.20 * k, 0.10 * k, -0.62 * k), c + v(x * 0.14 * k, 0.12 * k, -0.64 * k)], b, 0.0);
                }
            }
            Mite::Bee => {
                s.tube(Reg::Coat, Vec3::Y, &[r(0.40, 0.08, 0.08), r(0.10, 0.22, 0.20), r(-0.12, 0.18, 0.18), r(-0.40, 0.12, 0.12)], [Some(Reg::Coat), Some(Reg::Eye)]);
                wings(&mut s, Reg::Silk, &[[0.0, -0.16], [0.0, 0.04], [0.46, 0.22], [0.52, -0.02]], 0.0);
            }
            Mite::Spark => {
                s.block(Reg::Limb, c + v(0.0, 0.0, -k * 0.15), v(k * 0.32, k * 0.26, k * 0.6), Quat::IDENTITY, [0.8, 0.8], b);
                s.block(Reg::Silk, c + v(0.0, 0.0, k * 0.32), v(k * 0.40, k * 0.36, k * 0.44), Quat::IDENTITY, [1.0, 1.0], b);
            }
            Mite::Fry => {
                s.bones[a as usize].at = c + v(0.0, 0.0, k * 0.10);
                let r2 = |z: f32, w: f32, h: f32, t: f32| Ring::new(c + v(0.0, 0.0, z * k), w * k, h * k, h * k, 0.28, b).on(b, a, t);
                s.tube(Reg::Scale, Vec3::Y, &[r2(0.42, 0.03, 0.04, 1.0), r2(0.12, 0.08, 0.11, 0.4), r2(-0.18, 0.10, 0.14, 0.0), r2(-0.40, 0.07, 0.09, 0.0), r2(-0.50, 0.03, 0.04, 0.0)], [None, Some(Reg::Scale)]);
                for y in [-1.0f32, 1.0] {
                    s.leaf(Reg::Fin, [c + v(0.0, 0.0, 0.38 * k), c + v(0.0, y * 0.04 * k, 0.38 * k), c + v(0.0, y * 0.16 * k, 0.66 * k), c + v(0.0, y * 0.02 * k, 0.56 * k)], a, 0.0);
                }
                for x in [-1.0f32, 1.0] {
                    s.block(Reg::Eye, c + v(x * 0.08 * k, 0.03 * k, -0.36 * k), v(0.03, 0.05, 0.05) * k, Quat::IDENTITY, [1.0, 1.0], b);
                }
            }
        }
        f.each.push([b, a, d]);
    }
    s.into_body(Form::Swarm(f))
}

// ------------------------------------------------------------- jellyfish

#[derive(Clone, Debug, Default)]
pub struct JellyForm {
    pub bell: u8,
    pub rim: u8,
    pub arms: Vec<[u8; 3]>,
    pub half: f32,
}
pub fn jelly(fine: f32, wide: f32, long: f32) -> Body {
    let mut s = Shop::new(fine);
    let y = long + wide * 0.3;
    let c = v(0.0, y, 0.0);
    let bell = s.bone(0, c);
    let rim = s.bone(bell, c - v(0.0, wide * 0.10, 0.0));
    let mut f = JellyForm { bell, rim, arms: vec![], half: y };
    let r = |k: f32, w: f32, a: u8, b: u8, t: f32| Ring::new(c + v(0.0, wide * k, 0.0), wide * w, wide * w, wide * w, 0.29, a).on(a, b, t);
    s.tube(Reg::Silk, Vec3::NEG_Z, &[r(0.34, 0.12, bell, bell, 0.0), r(0.28, 0.32, bell, bell, 0.0), r(0.12, 0.46, bell, rim, 0.3), r(-0.06, 0.50, bell, rim, 0.8), r(-0.16, 0.44, rim, rim, 0.0)], [Some(Reg::Silk), Some(Reg::Under)]);
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        let thick = i % 2 == 0;
        let d = v(a.sin(), 0.0, a.cos());
        let p = c + d * wide * if thick { 0.16 } else { 0.42 } - v(0.0, wide * 0.10, 0.0);
        let l = long * if thick { 0.7 } else { 1.0 };
        let mut up = rim;
        let mut arm = [0; 3];
        for (j, b) in arm.iter_mut().enumerate() {
            *b = s.bone(up, p - v(0.0, l * j as f32 / 3.0, 0.0));
            up = *b;
        }
        let side = v(d.z, 0.0, -d.x) * if thick { wide * 0.09 } else { 0.22 };
        for j in 0..3 {
            let (t, b) = (p - v(0.0, l * j as f32 / 3.0, 0.0), p - v(0.0, l * (j + 1) as f32 / 3.0, 0.0));
            let next = if j < 2 { (arm[j], arm[j + 1], 0.5) } else { (arm[2], arm[2], 0.0) };
            let prev = if j > 0 { (arm[j - 1], arm[j], 0.5) } else { (rim, arm[0], 0.5) };
            s.sheet(if thick { Reg::Skin } else { Reg::Fin }, [t - side, t + side, b + side * 0.8, b - side * 0.8], [prev, prev, next, next], if j == 2 { 1.5 } else { 0.0 });
        }
        f.arms.push(arm);
    }
    s.into_body(Form::Jelly(f))
}

// ------------------------------------------------------------- a snail in iron

#[derive(Clone, Debug, Default)]
pub struct SnailForm {
    pub foot: [u8; 3],
    pub shell: u8,
    pub horns: [u8; 2],
    pub half: f32,
}
pub fn snail(fine: f32, long: f32, wide: f32, shell: f32) -> Body {
    let mut s = Shop::new(fine);
    let y = wide * 0.22;
    let mut f = SnailForm { half: y, ..Default::default() };
    f.foot[1] = s.bone(0, v(0.0, y, 0.0));
    f.foot[0] = s.bone(f.foot[1], v(0.0, y, -long * 0.18));
    f.foot[2] = s.bone(f.foot[1], v(0.0, y, long * 0.18));
    let [a, b, c] = f.foot;
    let r = |z: f32, w: f32, u: f32, k: (u8, u8, f32)| Ring::new(v(0.0, y, z * long), wide * w, u, y - 0.1, 0.24, k.0).on(k.0, k.1, k.2);
    s.tube(Reg::Skin, Vec3::Y, &[r(0.52, 0.14, y * 0.3, (c, c, 0.0)), r(0.34, 0.34, y * 0.6, (c, c, 0.0)), r(0.12, 0.46, y * 1.0, (b, c, 0.5)), r(-0.12, 0.48, y * 1.2, (b, a, 0.4)), r(-0.36, 0.40, y * 1.5, (a, a, 0.0)), r(-0.50, 0.26, y * 1.3, (a, a, 0.0))], [Some(Reg::Skin), Some(Reg::Mouth)]);
    // scales down both sides of the foot, as slates lie on a roof
    for row in 0..3 {
        for i in 0..11 {
            let t = (i as f32 + 0.5 * (row % 2) as f32) / 11.0;
            let z = long * (-0.40 + 0.84 * t);
            let k = if t < 0.3 { a } else if t < 0.65 { b } else { c };
            let w = wide * (0.49 - 0.24 * ((t - 0.35).abs() * 1.5).powi(2));
            for x in [-1.0f32, 1.0] {
                let h = y * (1.55 - 0.55 * row as f32);
                let p = v(x * (w - 0.6 + 0.7 * row as f32), h, z);
                let l = long * 0.052;
                s.leaf(Reg::Plate, [p + v(0.0, 0.0, -l), p + v(0.0, 0.0, l), p + v(x * 1.0, -y * 0.72, l * 0.7), p + v(x * 1.0, -y * 0.72, -l * 0.7)], k, 0.0);
            }
        }
    }
    let h0 = v(0.0, y * 1.8, long * 0.02);
    f.shell = s.bone(b, h0);
    let sh = f.shell;
    // the coil: a tube that winds up and out to one side
    let turns = 2.4f32;
    let n = 22;
    let mut rings = vec![];
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let a = -0.7 + t * turns * std::f32::consts::TAU;
        let k = (1.0 - t).powf(1.15);
        let r = shell * (0.10 + 0.50 * k);
        let g = shell * (0.05 + 0.34 * k);
        rings.push(Ring::new(h0 + v(shell * (0.62 * t - 0.12), shell * 0.62 + r * a.sin(), -r * a.cos() + long * 0.06), g, g, g, 0.26, sh));
    }
    s.tube(Reg::Shell, Vec3::X, &rings, [Some(Reg::Mouth), Some(Reg::Shell)]);
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        let p = v(x * wide * 0.16, y * 2.2, -long * 0.46);
        f.horns[i] = s.bone(a, p);
        beam(&mut s, Reg::Skin, f.horns[i], &[p, p + v(x * wide * 0.12, wide * 0.5, -wide * 0.24)], 0.7, 0.45);
        s.block(Reg::Eye, p + v(x * wide * 0.12, wide * 0.53, -wide * 0.25), Vec3::splat(1.2), Quat::IDENTITY, [1.0, 1.0], f.horns[i]);
    }
    s.into_body(Form::Snail(f))
}
