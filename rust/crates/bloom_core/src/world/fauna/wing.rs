//! Birds, and what else has wings large enough to be looked at. They are built as they fly, level and
//! with everything spread; whoever stands about folds them away and tips the body up.

use super::shop::*;
use super::{Body, Form, Leg};
use glam::{Quat, Vec3};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bill {
    /// for seed, or for anything
    Cone,
    Crow,
    /// for fish
    Dagger,
    Hook,
    Flat,
    /// bent in the middle, and used upside down
    Bent,
    /// a lance
    Lance,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tip { Round, Point, Fingers, Skin }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Crest { None, Comb, Plume, Tufts, Ruff }

#[derive(Clone, Copy, Debug)]
pub struct Bird {
    pub fine: f32,
    /// width, height, length of the trunk
    pub body: [f32; 3],
    /// how far it tips up when it stands, degrees
    pub stand: f32,
    /// length, thickness at the body and at the head, angle above level
    pub neck: [f32; 4],
    pub skull: [f32; 3],
    /// length, height, width
    pub beak: [f32; 3],
    pub bill: Bill,
    /// length from belly to ground, thickness, length of a toe
    pub leg: [f32; 3],
    pub web: bool,
    /// one side, shoulder to tip; and how deep
    pub wing: [f32; 2],
    pub tip: Tip,
    /// length, width
    pub tail: [f32; 2],
    pub crest: (Crest, f32),
    pub eye: f32,
    /// both eyes ahead, in a face
    pub owl: bool,
}
pub const BIRD: Bird = Bird {
    fine: 3.0, body: [7.0, 7.4, 13.0], stand: 24.0, neck: [4.0, 5.4, 4.0, 48.0], skull: [4.2, 4.2, 5.0], beak: [3.4, 1.5, 1.5], bill: Bill::Crow, leg: [6.0, 0.9, 3.4], web: false,
    wing: [18.0, 8.0], tip: Tip::Round, tail: [8.0, 6.0], crest: (Crest::None, 0.0), eye: 1.0, owl: false,
};

#[derive(Clone, Debug, Default)]
pub struct BirdForm {
    pub body: u8,
    pub neck: [u8; 2],
    pub head: u8,
    pub beak: u8,
    pub lids: u8,
    pub tail: u8,
    /// left and right: arm, forearm, hand
    pub wings: [[u8; 3]; 2],
    pub folds: [u8; 2],
    pub legs: [Leg; 2],
    pub stand: f32,
    pub neck_up: f32,
    pub half: f32,
    pub leg: f32,
    pub muzzle: Vec3,
    pub skin: bool,
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn build(q: &Bird) -> Body {
    let mut s = Shop::new(q.fine);
    let [w, h, l] = q.body;
    let y = q.leg[0] + h * 0.46;
    let mut f = BirdForm { stand: q.stand.to_radians(), neck_up: q.neck[3].to_radians(), half: h * 0.5, leg: q.leg[0], skin: q.tip == Tip::Skin, ..Default::default() };
    let c = v(0.0, y, 0.0);
    f.body = s.bone(0, c);
    let b = f.body;
    let r = |t: f32, k: f32, u: f32, d: f32| Ring::new(c + v(0.0, 0.0, l * (0.5 - t)), w * k, h * u, h * d, 0.27, b);
    s.tube(Reg::Down, Vec3::Y, &[r(0.0, 0.16, 0.20, 0.10), r(0.14, 0.30, 0.34, 0.26), r(0.38, 0.45, 0.48, 0.44), r(0.64, 0.50, 0.50, 0.52), r(0.84, 0.42, 0.45, 0.46), r(1.0, 0.22, 0.27, 0.24)], [Some(Reg::Down), Some(Reg::Down)]);
    // ---- neck and head
    let a = f.neck_up;
    let dir = v(0.0, a.sin(), -a.cos());
    let n0 = c + v(0.0, h * 0.16, -l * 0.36);
    let nl = q.neck[0] + l * 0.12;
    f.neck[0] = s.bone(b, n0);
    f.neck[1] = s.bone(f.neck[0], n0 + dir * nl * 0.5);
    let h0 = n0 + dir * nl;
    f.head = s.bone(f.neck[1], h0);
    let (n1, n2, hd) = (f.neck[0], f.neck[1], f.head);
    let nr = |t: f32, x: u8, y: u8, m: f32| { let r = lerp(q.neck[1], q.neck[2], t.clamp(0.0, 1.0).powf(0.7)) * 0.5; Ring::new(n0 + dir * nl * t, r * 0.94, r, r, 0.26, x).on(x, y, m) };
    let bare = matches!(q.crest.0, Crest::Ruff);
    s.tube(if bare { Reg::Skin } else { Reg::Neck }, Vec3::Y, &[nr(-0.12, b, b, 0.0), nr(0.12, b, n1, 0.6), nr(0.34, n1, n1, 0.0), nr(0.52, n1, n2, 0.5), nr(0.76, n2, n2, 0.0), nr(1.02, n2, hd, 0.6)], [None, None]);
    let hp = |x: f32, y: f32, z: f32| h0 + v(x, y, -z);
    let [sw, sh, sl] = q.skull;
    let hr = |y: f32, z: f32, w: f32, u: f32, d: f32| Ring::new(hp(0.0, y, z), w, u, d, 0.27, hd);
    let face = if q.owl { 0.50 } else { 0.30 };
    s.tube(if bare { Reg::Skin } else { Reg::Head }, Vec3::Y, &[hr(0.0, -sl * 0.42, sw * 0.32, sh * 0.32, sh * 0.32), hr(0.0, -sl * 0.18, sw * 0.47, sh * 0.48, sh * 0.44), hr(0.0, sl * 0.16, sw * 0.50, sh * 0.50, sh * 0.46), hr(-sh * 0.03, sl * 0.40, sw * lerp(face, 0.5, 0.45), sh * 0.42, sh * 0.40), hr(-sh * 0.06, sl * 0.54, sw * face, sh * face, sh * (face + 0.02))], [Some(Reg::Head), Some(Reg::Head)]);
    let [bl, bh, bw] = q.beak;
    let z0 = sl * 0.46;
    f.beak = s.bone(hd, hp(0.0, -sh * 0.12, z0 * 0.8));
    let br = |y: f32, z: f32, w: f32, u: f32, d: f32, k: u8| Ring::new(hp(0.0, y, z), w, u, d, 0.2, k);
    let (y0, bk) = (-sh * 0.08, f.beak);
    match q.bill {
        Bill::Hook => {
            s.tube(Reg::Beak, Vec3::Y, &[br(y0, z0, bw * 0.5, bh * 0.55, bh * 0.10, hd), br(y0, z0 + bl * 0.55, bw * 0.42, bh * 0.50, bh * 0.12, hd), br(y0 - bh * 0.20, z0 + bl * 0.90, bw * 0.24, bh * 0.36, bh * 0.36, hd), br(y0 - bh * 0.55, z0 + bl, bw * 0.10, bh * 0.10, bh * 0.22, hd)], [None, None]);
            s.tube(Reg::Beak, Vec3::Y, &[br(y0 - bh * 0.16, z0, bw * 0.42, bh * 0.06, bh * 0.26, bk), br(y0 - bh * 0.16, z0 + bl * 0.78, bw * 0.26, bh * 0.05, bh * 0.16, bk)], [None, Some(Reg::Beak)]);
        }
        Bill::Bent => {
            s.tube(Reg::Beak, Vec3::Y, &[br(y0, z0, bw * 0.5, bh * 0.5, bh * 0.10, hd), br(y0 - bh * 0.04, z0 + bl * 0.42, bw * 0.46, bh * 0.50, bh * 0.10, hd), br(y0 - bh * 0.75, z0 + bl * 0.78, bw * 0.36, bh * 0.34, bh * 0.20, hd), br(y0 - bh * 1.75, z0 + bl * 0.92, bw * 0.18, bh * 0.16, bh * 0.16, hd)], [None, Some(Reg::Beak)]);
            s.tube(Reg::Beak, Vec3::Y, &[br(y0 - bh * 0.16, z0, bw * 0.42, bh * 0.08, bh * 0.44, bk), br(y0 - bh * 0.24, z0 + bl * 0.40, bw * 0.42, bh * 0.08, bh * 0.60, bk), br(y0 - bh * 1.05, z0 + bl * 0.66, bw * 0.26, bh * 0.20, bh * 0.36, bk)], [None, Some(Reg::Beak)]);
        }
        Bill::Flat => {
            s.tube(Reg::Beak, Vec3::Y, &[br(y0, z0, bw * 0.42, bh * 0.50, bh * 0.06, hd), br(y0 - bh * 0.10, z0 + bl * 0.55, bw * 0.46, bh * 0.22, bh * 0.08, hd), br(y0 - bh * 0.10, z0 + bl, bw * 0.40, bh * 0.10, bh * 0.10, hd)], [None, Some(Reg::Beak)]);
            s.tube(Reg::Beak, Vec3::Y, &[br(y0 - bh * 0.14, z0, bw * 0.38, 0.05, bh * 0.20, bk), br(y0 - bh * 0.22, z0 + bl * 0.92, bw * 0.38, 0.05, bh * 0.10, bk)], [None, Some(Reg::Beak)]);
        }
        _ => {
            let (m, t) = match q.bill { Bill::Cone => (0.40, 0.08), Bill::Dagger => (0.62, 0.10), Bill::Lance => (0.74, 0.12), _ => (0.80, 0.18) };
            let drop = if q.bill == Bill::Crow { bh * 0.16 } else { 0.0 };
            s.tube(Reg::Beak, Vec3::Y, &[br(y0, z0, bw * 0.5, bh * 0.52, bh * 0.05, hd), br(y0, z0 + bl * 0.5, bw * 0.5 * m, bh * 0.52 * m, bh * 0.05, hd), br(y0 - drop, z0 + bl, bw * t, bh * t, bh * t, hd)], [None, None]);
            s.tube(Reg::Beak, Vec3::Y, &[br(y0 - bh * 0.06, z0, bw * 0.44, bh * 0.03, bh * 0.38, bk), br(y0 - bh * 0.05, z0 + bl * 0.5, bw * 0.44 * m, bh * 0.03, bh * 0.36 * m, bk), br(y0 - bh * 0.04, z0 + bl * 0.94, bw * t, bh * 0.04, bh * t, bk)], [None, None]);
        }
    }
    f.muzzle = hp(0.0, y0, z0 + bl);
    f.lids = s.bone(hd, hp(0.0, sh * 0.08, sl * 0.2));
    let e = q.eye;
    for x in [-1.0f32, 1.0] {
        let (c, z, r) = if q.owl { (hp(x * sw * 0.25, sh * 0.06, sl * 0.53), v(e, e, 0.6), Quat::IDENTITY) } else { (hp(x * sw * 0.47, sh * 0.10, sl * 0.20), v(0.5, e, e), Quat::IDENTITY) };
        s.block(Reg::Eye, c, z, r, [1.0, 1.0], hd);
        s.block(Reg::Head, c, z + Vec3::splat(0.24), r, [1.0, 1.0], f.lids);
    }
    match q.crest {
        (Crest::Comb, k) => {
            s.leaf(Reg::Comb, [hp(0.0, sh * 0.44, sl * 0.44), hp(0.0, sh * 0.44, -sl * 0.30), hp(0.0, sh * 0.44 + k * 0.8, -sl * 0.40), hp(0.0, sh * 0.44 + k, sl * 0.30)], hd, 1.2);
            for x in [-1.0f32, 1.0] {
                s.leaf(Reg::Comb, [hp(x * sw * 0.18, y0 - bh * 0.4, z0 + 0.2), hp(x * sw * 0.18, y0 - bh * 0.4, z0 - 1.0), hp(x * sw * 0.22, y0 - bh * 0.4 - k * 0.9, z0 - 0.8), hp(x * sw * 0.22, y0 - bh * 0.4 - k * 0.8, z0 + 0.1)], hd, 0.0);
            }
        }
        (Crest::Plume, k) => {
            let p = hp(0.0, sh * 0.34, -sl * 0.18);
            for (x, d) in [(0.0f32, 0.0f32), (0.4, 0.8)] {
                s.leaf(Reg::Tuft, [p + v(x, 0.0, 0.0), p + v(x, -0.9, 0.3), p + v(x, -k * 0.34 - d, k), p + v(x, -k * 0.22 - d, k)], hd, 0.0);
            }
        }
        (Crest::Tufts, k) => {
            for x in [-1.0f32, 1.0] {
                let p = hp(x * sw * 0.36, sh * 0.42, sl * 0.16);
                s.leaf(Reg::Tuft, [p + v(-0.7, 0.0, 0.0), p + v(0.7, 0.0, 0.0), p + v(x * 0.9 + 0.2, k, 0.5), p + v(x * 0.9 - 0.2, k, 0.5)], hd, 0.0);
            }
        }
        (Crest::Ruff, k) => {
            for i in 0..9 {
                let at = |i: f32| i / 9.0 * std::f32::consts::TAU;
                let (a, d) = (at(i as f32 - 0.6), at(i as f32 + 0.6));
                let u = Vec3::X.cross(dir).normalize();
                let u = if u.y < 0.0 { -u } else { u };
                let e = |a: f32, r: f32, t: f32| n0 + dir * nl * t + (v(a.sin(), 0.0, 0.0) + u * a.cos()) * r;
                let r0 = q.neck[1] * 0.42;
                s.leaf(Reg::Down, [e(a, r0, 0.18), e(d, r0, 0.18), e(d, r0 + k, 0.10), e(a, r0 + k, 0.10)], n1, 1.4);
            }
        }
        _ => {}
    }
    // ---- wings, spread and put away
    let [span, chord] = q.wing;
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        let root = c + v(x * w * 0.36, h * 0.30, -l * 0.20);
        let el = root + v(x * span * 0.27, 0.0, span * 0.02);
        let wr = root + v(x * span * 0.58, 0.0, -span * 0.03);
        let tip = root + v(x * span, 0.0, match q.tip { Tip::Point => span * 0.16, Tip::Skin => span * 0.10, _ => span * 0.03 });
        let ba = s.bone(b, root);
        let bb = s.bone(ba, el);
        let bc = s.bone(bb, wr);
        f.wings[i] = [ba, bb, bc];
        let k = |p: Vec3, z: f32| p + v(0.0, 0.0, z * chord);
        let (at_wr, at_tip) = match q.tip { Tip::Round => (0.98, 0.52), Tip::Point => (0.80, 0.08), Tip::Fingers => (0.94, 0.62), Tip::Skin => (0.92, 0.10) };
        let (jab, jbc) = ((ba, bb, 0.5), (bb, bc, 0.5));
        let (fr, reg, und) = if q.tip == Tip::Skin { (1.0, Reg::Silk, Reg::Silk) } else { (1.7, Reg::Wing, Reg::Under) };
        for (dy, reg) in [(0.12f32, reg), (-0.16, und)] {
            let o = v(0.0, dy, 0.0);
            let lead = 0.24;
            s.sheet(reg, [k(root, -lead) + o, k(el, -lead) + o, k(el, 0.72) + o, k(root, 0.66) + o], [(b, ba, 0.6), jab, jab, (b, ba, 0.6)], fr);
            s.sheet(reg, [k(el, -lead) + o, k(wr, -lead * 0.9) + o, k(wr, at_wr - lead) + o, k(el, 0.72) + o], [jab, jbc, jbc, jab], fr);
            if q.tip == Tip::Fingers {
                let m = wr.lerp(tip, 0.45);
                s.sheet(reg, [k(wr, -lead * 0.9) + o, k(m, -lead * 0.7) + o, k(m, at_wr * 0.80 - lead) + o, k(wr, at_wr - lead) + o], [jbc, (bc, bc, 0.0), (bc, bc, 0.0), jbc], fr);
                for j in 0..5 {
                    let t = j as f32 / 4.0;
                    let z = lerp(-lead * 0.62, at_wr * 0.66 - lead, t);
                    let e = m + v(x * span * lerp(0.26, 0.10, t * t), 0.0, chord * (z + 0.06 + 0.42 * t * t)) + o;
                    let g = v(0.0, 0.0, chord * 0.085);
                    s.leaf(reg, [k(m, z) + o - g, k(m, z) + o + g, e + g * 0.7, e - g * 0.7], bc, 0.0);
                }
            } else {
                s.sheet(reg, [k(wr, -lead * 0.9) + o, k(tip, -lead * 0.5) + o, k(tip, at_tip - lead * 0.5) + o, k(wr, at_wr - lead) + o], [jbc, (bc, bc, 0.0), (bc, bc, 0.0), jbc], fr);
            }
        }
        // the arm itself
        let t = chord * 0.10;
        let ar = |p: Vec3, k: f32, a: u8, b: u8, m: f32| Ring::new(p + v(0.0, 0.0, -chord * 0.16), t * k * 1.2, t * k * 0.7, t * k * 0.7, 0.25, a).on(a, b, m);
        s.tube(if q.tip == Tip::Skin { Reg::Skin } else { Reg::Wing }, Vec3::Y, &[ar(root, 1.5, b, ba, 0.6), ar(el, 1.1, ba, bb, 0.5), ar(wr, 0.8, bb, bc, 0.5), ar(wr.lerp(tip, 0.8), 0.25, bc, bc, 0.0)], [None, None]);
        let fo = s.bone(b, root);
        f.folds[i] = fo;
        let fr2 = |z: f32, y: f32, th: f32, u: f32, d: f32| Ring::new(c + v(x * (w * 0.47 + 0.2), h * y, l * z), th, h * u, h * d, 0.22, fo);
        let far = if q.tip == Tip::Point { 0.86 } else { 0.66 };
        s.tube(Reg::Fold, Vec3::Y, &[fr2(-0.36, 0.14, 0.4, 0.12, 0.14), fr2(-0.22, 0.12, 0.8, 0.26, 0.32), fr2(0.10, 0.10, 0.75, 0.30, 0.36), fr2(0.40, 0.12, 0.5, 0.20, 0.24), fr2(far, 0.16, 0.25, 0.05, 0.06)], [Some(Reg::Fold), None]);
    }
    // ---- tail
    let t0 = c + v(0.0, h * 0.10, l * 0.46);
    f.tail = s.bone(b, t0);
    let [tl, tw] = q.tail;
    if tl > 0.0 {
        let k = |x: f32, y: f32, z: f32| t0 + v(x * tw * 0.5, y, z * tl);
        s.leaf(Reg::Fan, [k(-0.30, 0.35, -0.2), k(0.30, 0.35, -0.2), k(0.52, 0.0, 0.94), k(-0.52, 0.0, 0.94)], f.tail, 1.5);
        for x in [-1.0f32, 1.0] {
            s.leaf(Reg::Fan, [k(x * 0.16, 0.10, -0.2), k(x * 0.34, 0.05, -0.2), k(x * 1.0, -0.35, 0.84), k(x * 0.46, -0.20, 0.96)], f.tail, 1.5);
        }
        if q.crest.0 == Crest::Comb {
            // a cock's: over and down
            for (i, x) in [0.0f32, -0.9, 0.9].into_iter().enumerate() {
                let g = tl * (0.9 - 0.12 * i as f32);
                let p = [t0 + v(x, 0.0, 0.0), t0 + v(x * 1.2, g * 0.72, g * 0.30), t0 + v(x * 1.5, g * 0.80, g * 0.78), t0 + v(x * 1.7, g * 0.30, g * 1.14)];
                for j in 0..3 {
                    let o = v(0.0, 0.9 - 0.2 * j as f32, 0.9 - 0.3 * j as f32);
                    s.leaf(Reg::Tuft, [p[j] + o, p[j] - o, p[j + 1] - o * 0.8, p[j + 1] + o * 0.8], f.tail, 0.0);
                }
            }
        }
    }
    // ---- legs. What looks like a knee turned the wrong way is its heel
    let [ll, th, toe] = q.leg;
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        let hip = c + v(x * w * 0.24, -h * 0.16, l * 0.04);
        let knee = v(x * w * 0.24, ll * 0.52, l * 0.04 + ll * 0.10);
        let ankle = v(x * w * 0.24, th * 0.5, l * 0.04);
        let a = s.bone(b, hip);
        let k = s.bone(a, knee);
        let e = s.bone(k, ankle);
        let r = |p: Vec3, w: f32, a: u8, b: u8, m: f32| Ring::new(p, w, w, w, 0.24, a).on(a, b, m);
        s.tube(Reg::Leg, Vec3::NEG_Z, &[r(hip, w * 0.17, a, a, 0.0), r(hip.lerp(knee, 0.45), (w * 0.13).max(th * 0.7), a, a, 0.0), r(hip.lerp(knee, 0.92), th * 0.62, a, a, 0.0)], [None, None]);
        s.tube(Reg::Shank, Vec3::NEG_Z, &[r(hip.lerp(knee, 0.86), th * 0.52, a, a, 0.0), r(knee, th * 0.62, a, k, 0.5), r(knee.lerp(ankle, 0.5), th * 0.44, k, k, 0.0), r(ankle, th * 0.5, k, e, 0.5)], [None, None]);
        for (j, (t, lk)) in [(-0.42f32, 0.92f32), (0.0, 1.0), (0.42, 0.92), (std::f32::consts::PI, 0.55)].into_iter().enumerate() {
            let q2 = Quat::from_rotation_y(-t);
            let d = q2 * v(0.0, 0.0, -1.0);
            let c2 = ankle + d * toe * lk * 0.5 - v(0.0, th * 0.22, 0.0);
            s.block(Reg::Shank, c2, v(th * 0.62, th * 0.56, toe * lk), q2, [0.7, 0.8], e);
            if q.bill == Bill::Hook && j < 4 {
                s.block(Reg::Claw, ankle + d * toe * lk * 1.06 - v(0.0, th * 0.24, 0.0), v(th * 0.36, th * 0.5, th * 1.2), q2 * Quat::from_rotation_x(0.5), [0.3, 0.7], e);
            }
        }
        if q.web {
            let d = |t: f32| ankle + Quat::from_rotation_y(-t) * v(0.0, 0.0, -toe * 0.9) - v(0.0, th * 0.26, 0.0);
            let g = v(0.0, th * -0.26, 0.0);
            s.leaf(Reg::Shank, [ankle + g, ankle + g + v(0.02, 0.0, 0.0), d(0.0), d(-0.42)], e, 0.0);
            s.leaf(Reg::Shank, [ankle + g, ankle + g + v(0.02, 0.0, 0.0), d(0.42), d(0.0)], e, 0.0);
        }
        f.legs[i] = Leg { up: a, low: k, foot: e, root: b, hip, knee, ankle, front: true, side: x, bend: Vec3::Z };
    }
    s.into_body(Form::Bird(f))
}
