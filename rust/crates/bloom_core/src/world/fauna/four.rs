//! Whatever goes on four legs, out of some thirty numbers: how high the belly hangs, how deep the
//! chest is, where the neck comes out and at what angle, what is on the head and what trails behind.
//!
//! A hare, a mammoth and a crocodile are the same animal with different numbers, which is how their
//! bones really are.

use super::shop::*;
use super::{Body, Form, Leg};
use glam::{Quat, Vec3};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Foot { Cloven, Solid, Paw, Bear, Pad, Lizard, Web, Flipper }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tail {
    /// short and flat, up when there is something to run from
    Flag,
    Stub,
    /// thin, with a tuft
    Tuft,
    Whip,
    /// thick with hair all along
    Brush,
    /// long hair from the root
    Hair,
    /// the body going on
    Taper,
    /// and with a crest of scutes on it
    Croc,
    Paddle,
    None,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Horn {
    None,
    /// so many tines on a beam that sweeps back
    Antler(u8),
    /// a palm with fingers
    Palm,
    /// long beam bent forward, and both sexes have it
    Rein,
    Scimitar,
    Hook,
    Lyre,
    Spear,
    Bull,
    Sweep,
    Curl,
    Knob,
    Goat,
    /// teeth, not horn: up from below
    Boar,
    /// ivory: straight out, or round and back again
    Tusk(bool),
    /// long upper teeth
    Sabre,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mane { None, Crest, Hang, Lion, Ruff, Beard, Bell, Shag, Skirt, Throat, Quill }

/// The numbers. Lengths in texels, angles in degrees, the rest shares.
#[derive(Clone, Copy, Debug)]
pub struct Four {
    pub fine: f32,
    /// ground to breastbone, depth and width of the chest, breast to rump
    pub leg: f32,
    pub deep: f32,
    pub wide: f32,
    pub long: f32,
    /// depth of the loin and the hips, as shares of the chest's
    pub loin: f32,
    pub rump: f32,
    /// how much higher the withers are than the back, and how far the back falls to the croup
    pub hump: f32,
    pub slope: f32,
    pub round: f32,
    /// length, angle up, depth where it leaves the chest and where it meets the head
    pub neck: [f32; 4],
    /// how wide it is for its depth, and how much it bows
    pub slim: f32,
    pub bow: f32,
    pub skull: [f32; 3],
    /// width, height, length, and how far it drops
    pub snout: [f32; 4],
    pub droop: f32,
    /// thickness: front leg above and below the knee, hind leg above and below the hock
    pub limb: [f32; 4],
    pub knee: [f32; 2],
    /// 0 straight under the body .. 1 out to the sides
    pub splay: f32,
    pub foot: Foot,
    /// width, height, and how far they lean out
    pub ear: [f32; 3],
    pub tail: (Tail, f32, f32),
    pub horn: (Horn, f32),
    pub mane: (Mane, f32),
    /// how large the eye is, and whether it looks ahead
    pub eye: f32,
    pub hunts: bool,
    /// a camel's
    pub fat: f32,
    pub shell: f32,
    /// a nose to pick things up with
    pub trunk: f32,
    /// how far the back bends when it runs
    pub flex: f32,
}

pub const HOOFED: Four = Four {
    fine: 2.0, leg: 19.0, deep: 14.0, wide: 10.5, long: 32.0, loin: 0.78, rump: 0.88, hump: 0.0, slope: 0.0, round: 0.22,
    neck: [13.0, 52.0, 11.5, 6.6], slim: 0.62, bow: 0.0, skull: [6.4, 6.6, 8.0], snout: [3.8, 3.9, 6.0, 0.5], droop: 24.0,
    limb: [6.6, 2.9, 10.0, 3.1], knee: [0.50, 0.56], splay: 0.0, foot: Foot::Cloven, ear: [3.4, 6.4, 50.0], tail: (Tail::Flag, 5.0, 3.0), horn: (Horn::None, 0.0), mane: (Mane::None, 0.0),
    eye: 1.5, hunts: false, fat: 0.0, shell: 0.0, trunk: 0.0, flex: 0.35,
};
pub const PAWED: Four = Four {
    fine: 2.0, leg: 14.5, deep: 11.5, wide: 8.6, long: 29.0, loin: 0.64, rump: 0.76, hump: 0.0, slope: 0.0, round: 0.24,
    neck: [9.0, 30.0, 11.0, 8.6], slim: 0.80, bow: 0.0, skull: [8.0, 7.2, 8.2], snout: [3.8, 3.7, 6.4, 0.5], droop: 8.0,
    limb: [5.2, 3.1, 8.4, 3.1], knee: [0.46, 0.42], splay: 0.0, foot: Foot::Paw, ear: [3.0, 4.6, 10.0], tail: (Tail::Brush, 15.0, 4.0), horn: (Horn::None, 0.0), mane: (Mane::None, 0.0),
    eye: 1.3, hunts: true, fat: 0.0, shell: 0.0, trunk: 0.0, flex: 0.8,
};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Bones in the order they are made, for the animator.
#[derive(Clone, Debug, Default)]
pub struct FourForm {
    pub chest: u8,
    pub hips: u8,
    pub neck: [u8; 2],
    pub head: u8,
    pub jaw: u8,
    pub ears: [u8; 2],
    pub horn: u8,
    pub mane: u8,
    pub lids: u8,
    pub tail: [u8; 3],
    /// along an elephant's nose
    pub trunk: Vec<u8>,
    pub legs: [Leg; 4],
    /// height of the back, of the breastbone, and half the girth
    pub back: f32,
    pub belly: f32,
    pub girth: f32,
    pub long: f32,
    /// the tip of the nose on the standing animal
    pub muzzle: Vec3,
    pub flex: f32,
    pub splay: f32,
    pub droop: f32,
    pub shell: bool,
    /// neck angle and dip of the shoulders that bring the mouth to the ground
    pub graze: [f32; 2],
}

pub fn build(q: &Four) -> Body {
    let mut s = Shop::new(q.fine);
    let half = q.long * 0.5;
    let top = q.leg + q.deep + q.hump;
    let croup = q.leg + q.deep - q.slope;
    let spine = q.leg + q.deep * 0.62;
    let mut f = FourForm { back: q.leg + q.deep, belly: q.leg, girth: q.wide * 0.5, long: q.long, flex: q.flex, splay: q.splay, droop: q.droop, shell: q.shell > 0.0, ..Default::default() };
    // ---- bones of the trunk. The first carries everything
    let root = s.bone(0, v(0.0, spine, 0.0));
    f.chest = s.bone(root, v(0.0, spine, -half * 0.10));
    f.hips = s.bone(root, v(0.0, spine, half * 0.22));
    let (ch, hi) = (f.chest, f.hips);
    // ---- the trunk, from the rump forward
    let at = |t: f32| half - q.long * t;
    let ring = |t: f32, up: f32, low: f32, w: f32| {
        let z = at(t);
        let c = v(0.0, spine, z);
        let r = Ring::new(c, w, (up - spine).max(0.4), (spine - low).max(0.4), q.round, hi);
        // the back bends between the ribs and the hips
        let k = ((t - 0.30) / 0.34).clamp(0.0, 1.0);
        if k <= 0.0 { r } else if k >= 1.0 { r.on(ch, ch, 0.0) } else { r.on(hi, ch, k) }
    };
    let w = q.wide * 0.5;
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let hip_w = w * (0.55 + 0.45 * q.rump);
    let loin_low = |t: f32, k: f32| lerp(croup, top - q.hump * 0.6, t) - q.deep * k;
    s.tube(
        Reg::Coat,
        Vec3::Y,
        &[
            ring(0.0, croup - q.deep * 0.20, croup - q.deep * 0.20 - q.deep * q.rump * 0.42, hip_w * 0.62),
            ring(0.05, croup - q.deep * 0.05, croup - q.deep * q.rump * 0.82, hip_w * 0.88),
            ring(0.17, croup, croup - q.deep * q.rump, hip_w),
            ring(0.33, lerp(croup, top - q.hump, 0.34), loin_low(0.34, q.loin * 0.98), w * (0.60 + 0.38 * q.loin)),
            ring(0.52, lerp(croup, top - q.hump * 0.6, 0.62), loin_low(0.62, (q.loin + 1.0) * 0.52), w * 0.97),
            ring(0.68, top - q.hump * 0.22, q.leg + q.deep * 0.01, w),
            ring(0.80, top, q.leg, w * 0.98),
            ring(0.91, top - q.deep * 0.08 - q.hump * 0.35, q.leg + q.deep * 0.06, w * 0.86),
            ring(1.0, top - q.deep * 0.30 - q.hump * 0.5, q.leg + q.deep * 0.30, w * 0.52),
        ],
        [Some(Reg::Coat), Some(Reg::Coat)],
    );
    if q.fat > 0.0 {
        let c = v(0.0, q.leg + q.deep - 1.0, half * 0.05);
        let r = |z: f32, w: f32, u: f32| Ring::new(c + v(0.0, 0.0, z), w, u, 2.0, 0.3, hi).on(hi, ch, 0.5);
        s.tube(Reg::Coat, Vec3::Y, &[r(q.fat, w * 0.4, 0.8), r(q.fat * 0.5, w * 0.62, q.fat * 0.7), r(0.0, w * 0.6, q.fat), r(-q.fat * 0.55, w * 0.56, q.fat * 0.66), r(-q.fat, w * 0.36, 0.8)], [None, None]);
    }
    if q.shell > 0.0 {
        shell(&mut s, q, root);
    }
    // ---- neck
    let a = q.neck[1].to_radians();
    let dir = v(0.0, a.sin(), -a.cos());
    let n0 = v(0.0, top - q.hump * 0.5 - q.neck[2] * (0.42 + 0.10 * a.sin()), at(0.86));
    let nl = q.neck[0] + q.long * 0.10;
    let sag = |t: f32| v(0.0, -q.bow * (t * std::f32::consts::PI).sin(), 0.0);
    f.neck[0] = s.bone(ch, n0 + dir * nl * 0.12);
    f.neck[1] = s.bone(f.neck[0], n0 + dir * nl * 0.55 + sag(0.55));
    let h0 = n0 + dir * nl;
    f.head = s.bone(f.neck[1], h0);
    let (n1, n2, hd) = (f.neck[0], f.neck[1], f.head);
    let depth = |t: f32| lerp(q.neck[2], q.neck[3], t.max(0.0).powf(0.8)) * 0.5;
    let nr = |t: f32, b: (u8, u8, f32)| Ring::new(n0 + dir * nl * t + sag(t), depth(t) * q.slim, depth(t), depth(t), q.round.max(0.2), b.0).on(b.0, b.1, b.2);
    // (it begins inside the chest, where nobody sees the end of it)
    let deep = { let r = nr(-0.04, (ch, ch, 0.0)); Ring { c: r.c - v(0.0, q.neck[2] * 0.26, -q.long * 0.02), w: r.w * 0.7, u: r.u * 0.34, d: r.d * 0.5, ..r } };
    s.tube(Reg::Neck, Vec3::Y, &[deep, nr(0.14, (ch, n1, 0.5)), nr(0.36, (n1, n1, 0.0)), nr(0.56, (n1, n2, 0.5)), nr(0.78, (n2, n2, 0.0)), nr(1.02, (n2, hd, 0.6))], [Some(Reg::Neck), None]);
    // ---- head: its own axes, for it hangs at an angle of its own
    let dr = q.droop.to_radians();
    let tilt = Quat::from_rotation_x(-dr);
    let hp = |x: f32, y: f32, z: f32| h0 + tilt * v(x, y, -z);
    let [sw, sh, sl] = q.skull;
    let [mw, mh, ml, drop] = q.snout;
    let hup = tilt * Vec3::Y;
    let front = sl * 0.66;
    let hr = |y: f32, z: f32, w: f32, u: f32, d: f32| Ring::new(hp(0.0, y, z), w, u, d, q.round.max(0.18), hd);
    let blunt = if q.hunts { 0.42 } else { 0.40 };
    s.tube(
        Reg::Head,
        hup,
        &[
            hr(0.0, -sl * 0.34, sw * 0.34, sh * 0.34, sh * 0.34),
            hr(0.0, -sl * 0.12, sw * 0.47, sh * 0.48, sh * 0.44),
            hr(0.0, sl * 0.22, sw * 0.50, sh * 0.52, sh * 0.40),
            hr(-sh * 0.02, sl * 0.50, sw * 0.44, sh * 0.44, sh * 0.34),
            hr(-sh * 0.10, front, lerp(sw * 0.40, mw * 0.56, 0.7), lerp(sh * 0.34, mh * 0.62, 0.6), mh * 0.44),
            hr(-sh * 0.12 - drop * 0.5, front + ml * 0.55, mw * 0.50, mh * 0.56, mh * blunt),
            hr(-sh * 0.12 - drop, front + ml, mw * 0.44, mh * 0.46, mh * 0.38),
        ],
        [Some(Reg::Head), Some(Reg::Nose)],
    );
    f.muzzle = hp(0.0, -sh * 0.12 - drop - mh * 0.5, front + ml);
    f.jaw = s.bone(hd, hp(0.0, -sh * 0.30, sl * 0.02));
    let jr = |y: f32, z: f32, w: f32, u: f32, d: f32| Ring::new(hp(0.0, y, z), w, u, d, 0.2, f.jaw);
    s.tube(
        Reg::Head,
        hup,
        &[
            jr(-sh * 0.30, sl * 0.02, sw * 0.36, sh * 0.12, sh * 0.22),
            jr(-sh * 0.34, sl * 0.42, sw * 0.36, sh * 0.10, sh * 0.20),
            jr(-sh * 0.12 - drop * 0.6 - mh * 0.52, front + ml * 0.35, mw * 0.42, mh * 0.14, mh * 0.22),
            jr(-sh * 0.12 - drop - mh * 0.50, front + ml * 0.92, mw * 0.34, mh * 0.12, mh * 0.14),
        ],
        [None, Some(Reg::Mouth)],
    );
    // ---- eyes, and lids that are nothing until they close
    f.lids = s.bone(hd, hp(0.0, sh * 0.06, sl * 0.4));
    let e = q.eye;
    for x in [-1.0f32, 1.0] {
        let flat = q.snout[2] < sl * 0.55;
        let (c, size) = if q.hunts && q.splay == 0.0 {
            // on the slope between brow and muzzle; a cat's look straight ahead, a dog's a little aside
            (hp(x * sw * if flat { 0.27 } else { 0.31 }, sh * 0.13, sl * if flat { 0.60 } else { 0.57 }), v(e * 1.2, e * 1.05, 1.3))
        } else {
            (hp(x * (sw * 0.47), sh * if q.splay > 0.0 { 0.34 } else { 0.08 }, sl * 0.34), v(0.9, e, e * 1.15))
        };
        let r = tilt * if q.hunts && q.splay == 0.0 { Quat::from_rotation_y(-x * if flat { 0.32 } else { 0.62 }) * Quat::from_rotation_x(0.12) } else { Quat::from_rotation_y(-x * 0.16) };
        s.block(Reg::Eye, c, size, r, [1.0, 1.0], hd);
        s.block(Reg::Head, c, size + Vec3::splat(0.36), r, [1.0, 1.0], f.lids);
    }
    if q.hunts && q.snout[2] > 1.5 && q.splay == 0.0 {
        // what it is for
        for x in [-1.0f32, 1.0] {
            s.block(Reg::Tooth, hp(x * mw * 0.32, -sh * 0.12 - drop - mh * 0.46, front + ml * 0.82), v(mw * 0.13, mh * 0.30, mw * 0.13), tilt, [1.0, 1.0], hd);
        }
    }
    // ---- ears
    let [ew, eh, lean] = q.ear;
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        let big = q.trunk > 0.0;
        let root = if big { hp(x * sw * 0.46, sh * 0.20, sl * 0.02) } else { hp(x * sw * 0.34, sh * 0.42, -sl * 0.04) };
        f.ears[i] = s.bone(hd, root);
        if ew <= 0.0 {
            continue;
        }
        if big {
            // a sail
            let b = f.ears[i];
            let k = |z: f32, y: f32, o: f32| root + v(x * (1.0 + o * ew * 0.80), y * eh, z * ew * 0.72);
            s.sheet(Reg::Ear, [k(0.0, 0.34, 0.0), k(0.0, -0.36, 0.0), k(0.55, -0.62, 0.5), k(0.62, 0.42, 0.5)], [(b, b, 0.0); 4], 0.0);
            s.sheet(Reg::Ear, [k(0.62, 0.42, 0.5), k(0.55, -0.62, 0.5), k(0.95, -0.30, 1.0), k(1.0, 0.18, 1.0)], [(b, b, 0.0); 4], 1.0);
            continue;
        }
        let t = Quat::from_rotation_z(-x * lean.to_radians()) * Quat::from_rotation_x(if q.hunts { 0.05 } else { 0.18 });
        let r = |k: f32, w: f32, b: f32| Ring::new(root + tilt * (t * v(0.0, eh * k, 0.0)), ew * w, 0.35 * b + 0.12, 0.35 * b + 0.12, 0.2, f.ears[i]);
        let (mid, tip) = if q.hunts && eh < ew * 1.25 { (0.56, 0.36) } else { (0.52, 0.12) };
        s.tube(Reg::Ear, tilt * Vec3::NEG_Z, &[r(-0.10, 0.30, 1.6), r(0.30, mid, 1.3), r(0.66, mid * 0.86, 1.0), r(1.0, tip, 0.6)], [None, Some(Reg::Ear)]);
        if q.mane.0 == Mane::Ruff && q.tail.0 == Tail::Stub {
            // a lynx has more to its ears than ears
            let p = root + tilt * (t * v(0.0, eh, 0.0));
            s.leaf(Reg::Tuft, [p + v(-0.5, -0.4, 0.0), p + v(0.5, -0.4, 0.0), p + tilt * (t * v(0.2, 2.6, 0.0)), p + tilt * (t * v(-0.2, 2.6, 0.0))], f.ears[i], 1.0);
        }
    }
    if q.trunk > 0.0 {
        let (r0, r1) = (mw * 0.52, mw * 0.24);
        let base = hp(0.0, -sh * 0.10, front + ml * 0.3);
        let mut up = hd;
        let n = 5;
        let link = q.trunk / n as f32;
        let mut rings = vec![Ring::new(base + v(0.0, link * 0.5, 2.0), r0 * 1.15, r0 * 1.2, r0 * 1.2, 0.3, hd)];
        for i in 0..n {
            let p = base - v(0.0, link * i as f32, 0.0);
            let b = s.bone(up, p);
            let r = lerp(r0, r1, i as f32 / n as f32);
            rings.push(Ring::new(p, r, r, r, 0.3, b).on(up, b, 0.5));
            f.trunk.push(b);
            up = b;
        }
        rings.push(Ring::new(base - v(0.0, q.trunk, 0.0), r1, r1, r1, 0.3, up));
        s.tube(Reg::Skin, Vec3::NEG_Z, &rings, [None, Some(Reg::Nose)]);
        f.muzzle = base - v(0.0, q.trunk, 0.0);
    }
    f.horn = s.bone(hd, hp(0.0, sh * 0.44, sl * 0.05));
    super::horn::grow(&mut s, q, f.horn, &hp, tilt);
    f.mane = s.bone(n1, n0 + dir * nl * 0.45);
    // ---- legs
    for i in 0..4 {
        let (front, x) = (i < 2, if i % 2 == 0 { -1.0f32 } else { 1.0 });
        f.legs[i] = leg(&mut s, q, front, x, if front { ch } else { hi }, if front { top } else { croup });
    }
    // (trousers hang on the legs, so those come first)
    super::horn::mane(&mut s, q, &f, (n0, dir, nl), &hp, tilt);
    tail(&mut s, q, &mut f, croup, half);
    // ---- how far it has to bend to eat off the ground
    f.graze = reach(q, n0, nl, &f);
    s.into_body(Form::Four(f))
}

/// The neck angle that brings the mouth to the ground, and how far the shoulders must come down as well.
fn reach(q: &Four, n0: Vec3, nl: f32, f: &FourForm) -> [f32; 2] {
    if q.trunk > 0.0 {
        return [0.0, 0.0];
    }
    let head = (f.muzzle - (n0 + v(0.0, q.neck[1].to_radians().sin(), -q.neck[1].to_radians().cos()) * nl)).length();
    let most = if q.hunts { 62.0f32 } else { 74.0 };
    // with the neck down so far and the face hanging straight
    let low = |a: f32| n0.y - a.to_radians().sin() * nl - head * (a + 18.0).min(84.0).to_radians().sin();
    let mut a = -q.neck[1];
    while a < most && low(a) > 0.6 {
        a += 1.0;
    }
    [(a + q.neck[1]).to_radians(), low(a).max(0.0)]
}

/// One leg: two bones and a foot.
fn leg(s: &mut Shop, q: &Four, front: bool, x: f32, up: u8, top: f32) -> Leg {
    let half = q.long * 0.5;
    let (tu, tl) = if front { (q.limb[0], q.limb[1]) } else { (q.limb[2], q.limb[3]) };
    // (hoofed legs are bone and sinew below the knee)
    let tl = if matches!(q.foot, Foot::Cloven | Foot::Solid) { tl * 0.80 } else { tl };
    let kn = q.knee[!front as usize];
    let paw = matches!(q.foot, Foot::Paw | Foot::Bear | Foot::Web | Foot::Lizard);
    let ankle = match q.foot { Foot::Cloven | Foot::Solid => (tl * 1.25).min(q.leg * 0.14), Foot::Pad => tl * 0.35, _ => (tl * 0.62).min(q.leg * 0.2) };
    let w = q.wide * 0.5 * if front { 1.0 } else { 0.55 + 0.45 * q.rump };
    let z0 = if front { -half + q.long * 0.21 } else { half - q.long * 0.17 };
    let back = if front { 0.0 } else { q.leg * if paw { 0.20 } else { 0.13 } };
    let (hip, knee, foot);
    if q.splay > 0.0 {
        let out = q.leg * 0.9 + tu * 0.5;
        let y = q.leg + q.deep * 0.26;
        hip = v(x * w * 0.72, y, z0);
        knee = v(x * (w + out * q.splay), y * 0.94, z0 + if front { 1.2 } else { -1.6 });
        foot = v(x * (w + out * q.splay * 1.05), ankle, z0 + if front { -1.4 } else { 0.8 });
    } else {
        let xi = (w - tu * 0.34).max(tu * 0.30);
        let xo = (w - tl * 0.62).max(tl * 0.6).min(xi + tu * 0.2);
        hip = v(x * xi, if front { top.min(q.leg + q.deep) - q.deep * 0.50 } else { top - q.deep * q.rump * 0.46 }, z0);
        knee = v(x * xo, q.leg * kn, z0 + if front { -q.leg * 0.015 } else { back });
        foot = v(x * xo, ankle, z0 + if front { q.leg * 0.01 } else { back * 0.72 });
    }
    let a = s.bone(up, hip);
    let b = s.bone(a, knee);
    let c = s.bone(b, foot);
    let lerp3 = |t: f32| hip.lerp(knee, t);
    let r = |p: Vec3, w: f32, f: f32, d: f32, a: u8, b: u8, t: f32| Ring::new(p, w, f, d, 0.24, a).on(a, b, t);
    let to = if q.splay > 0.0 { Vec3::Y } else { Vec3::NEG_Z };
    if q.splay > 0.0 {
        s.tube(Reg::Leg, to, &[r(hip, tu * 0.42, tu * 0.5, tu * 0.5, a, a, 0.0), r(lerp3(0.5), tu * 0.40, tu * 0.46, tu * 0.46, a, a, 0.0), r(lerp3(0.98), tl * 0.52, tl * 0.56, tl * 0.56, a, b, 0.5)], [Some(Reg::Leg), Some(Reg::Leg)]);
        s.tube(Reg::Leg, Vec3::NEG_Z, &[r(knee + v(0.0, tl * 0.4, 0.0), tl * 0.50, tl * 0.54, tl * 0.54, b, b, 0.0), r(knee.lerp(foot, 0.5), tl * 0.46, tl * 0.48, tl * 0.48, b, b, 0.0), r(foot, tl * 0.44, tl * 0.44, tl * 0.44, b, c, 0.5)], [Some(Reg::Leg), None]);
    } else if front {
        s.tube(
            Reg::Leg,
            to,
            &[
                r(lerp3(-0.12), tu * 0.40, tu * 0.62, tu * 0.62, a, a, 0.0),
                r(lerp3(0.20), tu * 0.46, tu * 0.70, tu * 0.72, a, a, 0.0),
                r(lerp3(0.52), tu * 0.38, tu * 0.50, tu * 0.54, a, a, 0.0),
                r(lerp3(0.84), tl * 0.52, tl * 0.60, tl * 0.60, a, a, 0.0),
                r(knee, tl * 0.56, tl * 0.64, tl * 0.60, a, b, 0.5),
                r(knee.lerp(foot, 0.25), tl * 0.46, tl * 0.48, tl * 0.52, b, b, 0.0),
                r(knee.lerp(foot, 0.80), tl * 0.43, tl * 0.45, tl * 0.50, b, b, 0.0),
                r(foot, tl * 0.52, tl * 0.54, tl * 0.60, b, c, 0.5),
            ],
            [None, None],
        );
    } else {
        // the haunch hides the stifle, and the point of the hock stands out behind
        s.tube(
            Reg::Leg,
            to,
            &[
                r(lerp3(-0.22) + v(0.0, 0.0, -back * 0.2), tu * 0.36, tu * 0.58, tu * 0.58, a, a, 0.0),
                r(lerp3(0.14) + v(0.0, 0.0, -back * 0.4), tu * 0.44, tu * 0.82, tu * 0.70, a, a, 0.0),
                r(lerp3(0.44) + v(0.0, 0.0, -back * 0.55), tu * 0.38, tu * 0.66, tu * 0.58, a, a, 0.0),
                r(lerp3(0.76) + v(0.0, 0.0, -back * 0.18), tl * 0.62, tl * 0.84, tl * 0.76, a, a, 0.0),
                r(knee, tl * 0.54, tl * 0.60, tl * 0.92, a, b, 0.5),
                r(knee.lerp(foot, 0.26), tl * 0.46, tl * 0.52, tl * 0.56, b, b, 0.0),
                r(knee.lerp(foot, 0.80), tl * 0.43, tl * 0.47, tl * 0.51, b, b, 0.0),
                r(foot, tl * 0.52, tl * 0.54, tl * 0.60, b, c, 0.5),
            ],
            [None, None],
        );
    }
    // ---- what it stands on
    let y = foot.y;
    match q.foot {
        Foot::Cloven => {
            for t in [-1.0f32, 1.0] {
                s.block(Reg::Hoof, v(foot.x + t * tl * 0.31, y * 0.5, foot.z - tl * 0.28), v(tl * 0.54, y, tl * 1.35), Quat::IDENTITY, [0.72, 0.82], c);
            }
        }
        Foot::Solid => s.block(Reg::Hoof, v(foot.x, y * 0.5, foot.z - tl * 0.20), v(tl * 1.22, y, tl * 1.42), Quat::IDENTITY, [0.94, 0.80], c),
        Foot::Pad => s.block(Reg::Paw, v(foot.x, y * 0.5, foot.z - tl * 0.04), v(tl * 1.14, y, tl * 1.18), Quat::IDENTITY, [0.96, 0.92], c),
        Foot::Paw | Foot::Web => s.block(Reg::Paw, v(foot.x, y * 0.5, foot.z - tl * 0.38), v(tl * if q.foot == Foot::Web { 1.7 } else { 1.30 }, y, tl * 1.62), Quat::IDENTITY, [0.90, 0.80], c),
        Foot::Bear | Foot::Lizard => {
            s.block(Reg::Paw, v(foot.x, y * 0.5, foot.z - tl * 0.44), v(tl * 1.30, y, tl * 1.9), Quat::IDENTITY, [0.96, 0.78], c);
            for t in [-1.5f32, -0.5, 0.5, 1.5] {
                s.block(Reg::Claw, v(foot.x + t * tl * 0.27, y * 0.34, foot.z - tl * 1.56), v(tl * 0.13, y * 0.40, tl * 0.50), Quat::from_rotation_x(0.35), [0.4, 0.8], c);
            }
        }
        Foot::Flipper => s.leaf(Reg::Fin, [foot + v(-tl * 0.5, 0.3, 0.0), foot + v(tl * 0.5, 0.3, 0.0), foot + v(tl * 0.9, 0.2, -tl * 2.4), foot + v(-tl * 0.9, 0.2, -tl * 2.4)], c, 0.6),
    }
    Leg { up: a, low: b, foot: c, root: up, hip, knee, ankle: foot, front, side: x, bend: if q.splay > 0.0 { v(x * 0.7, 1.0, 0.0) } else if front { Vec3::NEG_Z } else { Vec3::Z } }
}

fn tail(s: &mut Shop, q: &Four, f: &mut FourForm, croup: f32, half: f32) {
    let (kind, len, th) = q.tail;
    let rump = q.deep * q.rump;
    let root = match kind { Tail::Taper | Tail::Croc => v(0.0, croup - rump * 0.40, half - 1.0), Tail::Paddle => v(0.0, croup - rump * 0.62, half - 1.0), _ => v(0.0, croup - q.deep * 0.16, half - 0.8) };
    // how it hangs when nothing is the matter
    let dir = match kind {
        Tail::Flag | Tail::Stub => v(0.0, -0.80, 0.60),
        Tail::Tuft | Tail::Hair | Tail::Whip => v(0.0, -0.96, 0.26),
        Tail::Brush => v(0.0, -0.62, 0.78),
        Tail::Taper | Tail::Croc => v(0.0, -(root.y - th * 0.4).max(0.0) / len.max(1.0), 1.0),
        Tail::Paddle => v(0.0, -0.22, 0.97),
        Tail::None => v(0.0, -1.0, 0.0),
    }
    .normalize();
    // (a long one on short legs lies along the ground behind)
    let most = ((root.y - th * 0.4 - 0.3) / len.max(1.0)).clamp(0.0, 1.0);
    let dir = if -dir.y > most { v(0.0, -most, (1.0 - most * most).sqrt()) } else { dir };
    let mut up = f.hips;
    for i in 0..3 {
        f.tail[i] = s.bone(up, root + dir * len * [0.0, 0.34, 0.68][i]);
        up = f.tail[i];
    }
    let t = f.tail;
    let side = if dir.y.abs() > 0.9 { Vec3::Z } else { Vec3::Y };
    let r = |k: f32, w: f32, h: f32| {
        let p = root + dir * len * k;
        let (a, b, m) = if k < 0.04 { (f.hips, t[0], 0.6) } else if k < 0.27 { (t[0], t[0], 0.0) } else if k < 0.41 { (t[0], t[1], 0.5) } else if k < 0.61 { (t[1], t[1], 0.0) } else if k < 0.75 { (t[1], t[2], 0.5) } else { (t[2], t[2], 0.0) };
        Ring::new(p, w * th * 0.5, h * th * 0.5, h * th * 0.5, 0.26, a).on(a, b, m)
    };
    match kind {
        Tail::None => {}
        Tail::Flag => s.tube(Reg::Tail, side, &[r(0.0, 0.7, 0.6), r(0.45, 1.0, 0.55), r(1.0, 0.45, 0.3)], [None, Some(Reg::Tail)]),
        Tail::Stub => s.tube(Reg::Tail, side, &[r(0.0, 0.9, 0.9), r(0.5, 0.95, 0.9), r(1.0, 0.6, 0.6)], [None, Some(Reg::Tail)]),
        Tail::Whip => s.tube(Reg::Tail, side, &[r(0.0, 1.0, 1.0), r(0.34, 0.8, 0.8), r(0.68, 0.6, 0.6), r(1.0, 0.36, 0.36)], [None, Some(Reg::Tail)]),
        Tail::Tuft => {
            s.tube(Reg::Tail, side, &[r(0.0, 1.0, 1.0), r(0.34, 0.8, 0.8), r(0.76, 0.6, 0.6)], [None, None]);
            s.tube(Reg::Tuft, side, &[r(0.72, 0.8, 0.8), r(0.86, 1.7, 1.7), r(1.0, 0.7, 0.7)], [None, Some(Reg::Tuft)]);
        }
        Tail::Brush => s.tube(Reg::Tail, side, &[r(0.0, 0.55, 0.55), r(0.22, 0.86, 0.86), r(0.50, 1.06, 1.06), r(0.78, 0.98, 0.98), r(1.0, 0.34, 0.34)], [None, Some(Reg::Tail)]),
        Tail::Hair => {
            s.tube(Reg::Tuft, side, &[r(0.0, 0.7, 0.8), r(0.20, 1.05, 1.0), r(0.55, 1.2, 0.9), r(0.92, 0.9, 0.6)], [None, None]);
            let e = root + dir * len * 0.80;
            for (k, a) in [(0.0f32, 0.0f32), (0.6, 1.2)] {
                let o = Quat::from_rotation_y(a) * v(th * 0.58, 0.0, 0.0);
                s.leaf(Reg::Tuft, [e - o + v(0.0, 0.0, k), e + o + v(0.0, 0.0, k), e + o * 0.7 + dir * len * 0.34, e - o * 0.7 + dir * len * 0.34], t[2], 3.0);
            }
        }
        Tail::Taper | Tail::Croc => {
            let k = if kind == Tail::Croc { 0.8 } else { 1.0 };
            s.tube(Reg::Scale, Vec3::Y, &[r(-0.04, 1.5, 1.35), r(0.20, 1.05 * k, 1.1), r(0.45, 0.72 * k, 0.9), r(0.72, 0.42 * k, 0.62), r(1.0, 0.12, 0.2)], [None, None]);
            if kind == Tail::Croc {
                for i in 0..9 {
                    let k = 0.02 + i as f32 * 0.105;
                    let g = r(k, 1.0, lerp1(1.2, 0.3, k));
                    let h = lerp1(2.6, 1.6, k);
                    for x in if i < 5 { &[-1.0f32, 1.0][..] } else { &[0.0][..] } {
                        let c = g.c + v(x * g.w * 0.42, g.u - 0.2, 0.0);
                        s.leaf(Reg::Plate, [c + v(0.0, 0.0, 1.5), c + v(0.0, 0.0, -1.5), c + v(x * 0.3, h * 0.6, -0.2), c + v(x * 0.3, h, 1.4)], g.b[0], 0.0);
                    }
                }
            }
        }
        Tail::Paddle => {
            let p = |k: f32| root + dir * len * k;
            s.tube(Reg::Tail, Vec3::Y, &[r(-0.04, 0.6, 0.5), r(0.24, 0.5, 0.34)], [None, None]);
            s.tube(Reg::Scale, Vec3::Y, &[Ring::new(p(0.20), th * 0.24, 0.8, 0.8, 0.3, t[0]), Ring::new(p(0.42), th * 0.48, 0.7, 0.7, 0.3, t[1]), Ring::new(p(0.78), th * 0.5, 0.6, 0.6, 0.3, t[1]).on(t[1], t[2], 0.6), Ring::new(p(1.0), th * 0.28, 0.5, 0.5, 0.3, t[2])], [None, Some(Reg::Scale)]);
        }
    }
}
fn lerp1(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// A house on its back.
fn shell(s: &mut Shop, q: &Four, b: u8) {
    let (l, w, y) = (q.long * 0.5 + 1.0, q.wide * 0.5 + 1.4, q.leg + q.deep * 0.34);
    let r = |t: f32, k: f32, h: f32| Ring::new(v(0.0, y, -l * t), w * k, q.shell * h, 1.2, 0.34, b);
    s.tube(Reg::Shell, Vec3::Y, &[r(-1.0, 0.44, 0.22), r(-0.80, 0.82, 0.62), r(-0.35, 1.0, 0.95), r(0.10, 1.0, 1.0), r(0.55, 0.92, 0.84), r(0.86, 0.72, 0.52), r(1.0, 0.44, 0.20)], [Some(Reg::Shell), Some(Reg::Shell)]);
    let e = |t: f32, k: f32| Ring::new(v(0.0, y - 0.5, -l * t), w * k * 1.06, 0.8, 0.8, 0.2, b);
    s.tube(Reg::Plate, Vec3::Y, &[e(-1.05, 0.46), e(-0.82, 0.86), e(-0.35, 1.02), e(0.10, 1.02), e(0.55, 0.95), e(0.88, 0.76), e(1.04, 0.46)], [Some(Reg::Plate), Some(Reg::Plate)]);
}
