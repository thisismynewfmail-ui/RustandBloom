//! A weapon that is somebody's own arm.
//!
//! The short one is a forearm with a barrel in it. It lies with the elbow in front; the wrist is bent down at the back, and the hand, shut, is what one takes hold of. Where others wear a watch sits her eye,
//! and its lid is the hammer. How it goes off is a matter of whose arm it was: in most of them the ring at the elbow throws itself back, and the hand holds its own magazine; a fembot's breaks open where she used to
//! bend it, and there are six in it; a labourer's is worked with a sleeve in front of the elbow, and rests against one's shoulder.
//!
//! The long one is a whole arm. The ball of the shoulder lies against one's own, the barrel goes over the forearm and comes out over the hand, which lies open under it, and one's own lies in that. The bolt is at the elbow. Her eye is in a tube of brass, with a lid before it.
//!
//! For whoever has it in hand it is a weapon like any other: `model` gives what a gunsmith gives, with every part that moves on a bone of its own, and says where hands and eyes go. As a picture, on the bench in the works or behind a little door, it is
//! drawn from the same lines.
//!
//! Measures of iron are in texels, 48 to the metre; the middle of her fist is at nought, the muzzle looks to -z.

use super::*;
use crate::anim::wield::{Do, Grasp};
use crate::droid::Class;
use bloom_arms::kit::{Bone, Joint, Palm, Points};
use bloom_arms::model::PartMesh;

/// How long one of them is at the most, metres.
const LONG: f32 = 1.6;

/// The box that is filled by a hand and its fingers, texels.
fn hand_box(q: &Bit, to: Affine3A) -> (Vec3, Vec3) {
    let v = (0..q.s.pos.len()).filter(|v| [HAND, FING, THUMB].iter().any(|j| q.goes_with(*v, *j))).map(|v| to.transform_point3(q.s.pos[v].into()) * T);
    let (lo, hi) = v.fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
    if lo.x > hi.x { (Vec3::splat(-2.0), Vec3::splat(2.0)) } else { (lo, hi) }
}
fn ribs(t: &mut Tile, _: &mut Dice) {
    for u in (0..t.w).step_by(2) { for v in 0..t.h { t.lift(u, v, -1) } }
}
fn dark_bore() -> Mat {
    look::PITCH.toned(0.3, 0.3)
}

/// How it is put together goes by who they were.
#[derive(Clone, Copy, PartialEq)]
enum Goes { Slide, Breaks, Pumps }

pub(super) fn sidearm(w: &mut Work) {
    let Some(l) = w.arms().first().copied() else { return };
    let q = bit(l, w.bend(l), Share::Lower);
    let k = w.k;
    let d = w.d.clone();
    let big = (q.hand / 0.134).clamp(0.8, 1.6);
    let goes = match l.class { Class::Fembot => Goes::Breaks, Class::Labor => Goes::Pumps, _ => Goes::Slide };
    // ---- the elbow in front, and the inside of the forearm down, so that the hand hangs from the back of it
    let x = laid(&q, Vec3::ZERO, Vec3::Z, Vec3::NEG_Y) * q.at[FARM].inverse();
    let to = Affine3A::from_translation(-x.transform_point3(q.at[HAND].transform_point3(Vec3::new(0.0, -q.hand * 0.42, 0.0)))) * x;
    w.limb(&q, to);
    let wrist: Vec3 = (to * q.at[HAND]).translation.into();
    let (lo, hi) = hand_box(&q, to);
    // (where the barrel comes out; it lies along the arm)
    let f = Vec3::from((to * q.end).translation) * T;
    let (r, z0) = (q.r * T, f.z);
    let c = if goes == Goes::Pumps { 1.05 } else { 0.60 };
    let at = [f.x, f.y];
    let mut end = z0 - 5.6 * big;
    let china = l.class == Class::Nandroid;
    if w.at(1) {
        let b = &mut w.b;
        b.oct(at, r - 0.10, z0 + 0.5, z0 - 0.25, k.trim);
        match goes {
            Goes::Slide => {
                b.oct(at, r - 0.60, z0 - 0.25, z0 - 0.8, k.metal);
                b.oct(at, c, z0 - 0.8, end, k.dark);
                b.oct(at, c + 0.12, end + 0.6 * big, end, k.metal);
                // the ring that throws itself back
                b.on(Bone::Bolt, |b| { b.oct(at, c + 0.38, z0 - 1.95, z0 - 1.95 - 1.9 * big, k.metal).draw(F::Round, ribs); });
                b.slides(Bone::Bolt, [0.0, 0.0, 1.1]);
                b.at.bolt = Some(Vec3::new(f.x, f.y + c + 0.9, z0 - 2.9));
                b.at.eject = Some(Vec3::new(f.x + r * 0.8, f.y + 0.5, z0));
                // ---- her hand has its own cartridges in it: one sees the foot of the box under the little finger
                let z = (lo.z + hi.z) * 0.5;
                b.on(Bone::Mag, |b| {
                    b.cube([0.0, lo.y - 0.28, z], [1.7, 0.62, 2.7], k.metal);
                    b.cube([0.0, lo.y * 0.5, z], [1.0, -lo.y, 1.9], k.blade);
                });
                b.slides(Bone::Mag, [0.0, -9.0, 0.6]);
                b.at.mag = Some(Vec3::new(0.0, lo.y - 0.3, z));
                if china {
                    // a cup of china before it, that says nothing
                    let cup = paint(0xE7E1D6, 0.55);
                    b.oct(at, c + 0.95, end + 1.6 * big, end - 2.3 * big, cup);
                    b.oct(at, c + 1.12, end - 1.9 * big, end - 2.4 * big, k.trim);
                    end -= 2.4 * big;
                }
            }
            Goes::Breaks => {
                // it opens where she bent it: the hinge is underneath, the catch on top
                let (y, z) = (f.y - r + 0.5, z0 - 0.45);
                b.oct(at, r - 0.60, z0 - 0.25, z0 - 0.55, k.metal);
                for s in [-1.0f32, 1.0] { b.cube([f.x + s * 0.95, y, z], [0.5, 1.1, 1.2], k.metal); }
                b.cube([f.x, y, z], [2.7, 0.45, 0.45], k.blade);
                b.cube([f.x, f.y + r - 0.35, z0 - 0.3], [0.9, 0.7, 1.3], k.blade);
                let (big_, long) = ((r - 0.75).clamp(1.45, 2.5), 3.1 * big);
                let z1 = z0 - 0.95 - long;
                end = z1 - 5.0 * big;
                b.on(Bone::Hinge, |b| {
                    b.oct(at, r - 0.80, z0 - 0.60, z0 - 0.88, k.metal);
                    b.cube([f.x, f.y + big_ + 0.35, (z0 - 0.6 + z1 - 0.9) * 0.5], [0.8, 0.5, long + 1.2], k.metal);
                    b.cube([f.x, f.y - big_ - 0.25, (z0 - 0.6 + z1 - 0.9) * 0.5], [0.8, 0.4, long + 1.2], k.metal);
                    b.oct(at, c + 0.55, z1 - 0.1, z1 - 1.0, k.metal);
                    b.oct(at, c + 0.08, z1 - 1.0, end, k.dark);
                    b.oct(at, c + 0.22, end + 0.6, end, k.metal);
                    b.oct(at, c * 0.62, end + 0.04, end - 0.10, dark_bore());
                    b.cube([f.x, f.y + c + 0.55, end + 0.7], [0.35, 0.8, 0.9], k.blade);
                });
                b.on(Bone::Cylinder, |b| {
                    b.oct(at, big_, z0 - 0.95, z1, k.blade).draw(F::Round, ribs);
                    for i in 0..6 { let a = i as f32 / 6.0 * std::f32::consts::TAU; b.oct([f.x + a.sin() * big_ * 0.60, f.y + a.cos() * big_ * 0.60], (big_ * 0.20).max(0.3), z0 - 0.92, z1 - 0.05, dark_bore()); }
                });
                b.swings(Bone::Hinge, [f.x, y, z], [1.0, 0.0, 0.0], -46.0);
                b.swings(Bone::Cylinder, [f.x, f.y, z0], [0.0, 0.0, -1.0], 360.0);
                b.hang(Bone::Cylinder, Bone::Hinge);
                let gate = Vec3::new(f.x, f.y + big_ * 0.6, z0 - 0.9);
                (b.at.gate, b.at.eject) = (Some(gate), Some(gate));
            }
            Goes::Pumps => {
                end = z0 - 16.5;
                let low = [f.x, f.y - 2.15];
                b.oct(at, r - 0.60, z0 - 0.25, z0 - 0.8, k.metal);
                b.oct(at, c, z0 - 0.8, end, k.dark);
                b.oct(at, c + 0.16, end + 0.8, end, k.metal);
                b.oct(low, 0.85, z0 - 0.6, z0 - 13.4, k.metal);
                b.oct(low, 1.0, z0 - 13.0, z0 - 13.9, k.blade);
                b.cube([f.x, f.y - 1.1, z0 - 12.7], [0.8, 2.6, 0.9], k.metal);
                b.cube([low[0], low[1] - 0.82, z0 - 2.0], [1.05, 0.3, 2.2], look::PITCH);
                b.at.gate = Some(Vec3::new(low[0], low[1] - 1.0, z0 - 2.0));
                b.at.eject = Some(Vec3::new(f.x + r * 0.8, f.y + 0.6, z0));
                // a sleeve of leather, for the other hand
                b.on(Bone::Pump, |b| {
                    b.oct([f.x, f.y - 1.75], 2.0, z0 - 5.4, z0 - 11.4, k.wood).draw(F::Round, ribs);
                    for z in [z0 - 5.2, z0 - 11.1] { b.oct([f.x, f.y - 1.75], 2.12, z, z - 0.5, k.trim); }
                });
                b.slides(Bone::Pump, [0.0, 0.0, 3.0]);
                b.at.fore = Some((Vec3::new(f.x, f.y - 2.9, z0 - 8.4), Palm::Under));
                // and what one puts one's shoulder to
                let back = wrist * T;
                for s in [-1.0f32, 1.0] { b.rod([s * 1.3, back.y + 0.2, back.z + 1.0], [s * 0.8, back.y - 1.4, back.z + 11.0], 0.8, false, k.metal); }
                b.cube([0.0, back.y - 1.8, back.z + 11.3], [2.7, 5.4, 1.2], k.wood);
                b.at.butt = Some(Vec3::new(0.0, back.y - 1.8, back.z + 11.9));
            }
        }
        if goes != Goes::Breaks { b.oct(at, c * 0.60, end + 0.04, end - 0.12, dark_bore()); }
        // ---- a tongue of steel for one's finger, behind a bow
        let (y, z) = (f.y - r + 0.15, lo.z.min(-0.6) - 0.75);
        b.on(Bone::Trigger, |b| { b.cube([0.0, y - 0.75, z], [0.42, 1.5, 0.45], k.blade); });
        b.swings(Bone::Trigger, [0.0, y, z], [1.0, 0.0, 0.0], -20.0);
        let bow = [[0.0, y, z - 1.35], [0.0, y - 1.75, z - 1.15], [0.0, y - 1.95, z + 0.55]];
        for p in bow.windows(2) { b.rod(p[0], p[1], 0.32, false, k.metal); }
    }
    // (of what stands over some wrists like a roof the hood knows nothing)
    let up = Vec3::new(wrist.x, top_of(&q, to, wrist, 0.012 * big, 0.016 * big).min(wrist.y + 0.024 * big + 0.004), wrist.z);
    // (it looks where the barrel does, and a little up)
    let e = up + Vec3::new(0.0, 0.017 * big, 0.0);
    if w.at(2) {
        // ---- a hood over the bent wrist, no wider than that, and on it the eye
        w.b.cube([wrist.x * T, up.y * T + 0.22, wrist.z * T - 0.5 * big], [1.9 * big, 0.55, 3.2 * big], k.trim);
        for s in [-1.0f32, 1.0] { w.b.cube([wrist.x * T + s * 0.98 * big, up.y * T - 0.35 * big, wrist.z * T - 0.6 * big], [0.34, 1.2 * big, 1.5 * big], k.trim); }
        // (and a light in it that beats)
        w.b.cube([wrist.x * T + 1.16 * big, up.y * T - 0.35 * big, wrist.z * T - 0.6 * big], [0.24, 0.5, 0.5], if d.awake { k.glow } else { look::PITCH });
        let open = d.set == 2;
        w.iron(Affine3A::from_translation(e) * Affine3A::from_rotation_x(0.22), |b| eye(b, &d, 0.0125 * big, if open { 0.2 } else { 0.5 }, 0.35));
        for s in [-1.0f32, 1.0] { w.b.cube([e.x * T + s * 0.74 * big, e.y * T, e.z * T + 0.1], [0.3, 1.1 * big, 1.1 * big], k.metal); }
        let hinge = [e.x * T, e.y * T, e.z * T + 0.3];
        w.b.on(Bone::Hammer, |b| b.turned(hinge, [if open { 70.0 } else { 0.0 }, 0.0, 0.0], |b| {
            b.cube([e.x * T, e.y * T + 0.68 * big, e.z * T - 0.05], [1.7 * big, 0.3, 1.5 * big], k.metal);
            b.cube([e.x * T, e.y * T + 0.10 * big, e.z * T - 0.86 * big], [1.5 * big, 1.3 * big, 0.26], k.metal);
            b.cube([e.x * T, e.y * T + 0.88 * big, e.z * T + 0.7 * big], [0.7, 0.45, 0.6], k.blade);
        }));
        w.b.swings(Bone::Hammer, hinge, [1.0, 0.0, 0.0], 70.0);
        // a blade of steel in front to look along
        if goes != Goes::Breaks { w.b.cube([wrist.x * T, f.y + r + 0.2, f.z + 0.9], [0.4, 1.0, 0.8], k.blade); }
        w.b.at.hammer = Some(Vec3::from(hinge) + Vec3::Y * big);
        w.b.at.eye = Vec3::new(e.x * T, (e.y * T + 1.15 * big).max(f.y + r + 0.9), e.z * T + 0.9);
    }
    if w.at(3) {
        // ---- cord in the colour of the hair round the root of the hand, under the hood; and on it the days, from the one side of the hood round to the other
        let (lo, hi) = (0.002 * big, 0.021 * big);
        let (x, z) = wound_at_the_hand(w, &q, to, lo, hi);
        let m = to * q.at[HAND];
        let front = m.inverse().transform_vector3(Vec3::NEG_Z);
        let from = front.x.atan2(front.z);
        beads(w, 0..11, 0.0062 * big, |i| { let a = from + 0.55 + i as f32 / 10.0 * (std::f32::consts::TAU - 1.1); m.transform_point3(Vec3::new(a.sin() * (x + 0.0042), -(lo + hi) * 0.5, a.cos() * (z + 0.0042))) });
    }
    if w.at(4) {
        let side = girth(&q, HAND, 0.07, 0.12);
        let m = Affine3A::from_translation(Vec3::new(wrist.x + side + 0.003, wrist.y, wrist.z - 0.095 * big)) * Affine3A::from_rotation_y(std::f32::consts::FRAC_PI_2);
        number(w, m, 0.042 * big);
        staples(w, to * q.at[FARM], q.r);
    }
    w.grip = Affine3A::IDENTITY;
    let a = &mut w.b.at;
    a.muzzle = Vec3::new(f.x, f.y, end - 0.1);
    a.rake = 6.0;
    // (one takes her hand from the side and from behind, and does not go through it)
    a.palm = Vec3::new((hi.x - lo.x) * 0.5 + 0.55, -0.2, 0.9).clamp(Vec3::new(1.4, -1.0, 0.0), Vec3::new(3.4, 1.0, 2.0));
}

pub(super) fn longeye(w: &mut Work) {
    let Some(l) = w.arms().first().copied() else { return };
    let q = bit(l, w.bend(l), Share::All);
    let k = w.k;
    let d = w.d.clone();
    let big = (q.hand / 0.134).clamp(0.8, 1.7);
    // ---- the hand in front, its palm up
    let x = laid(&q, Vec3::ZERO, Vec3::NEG_Z, Vec3::Y) * q.at[FARM].inverse();
    let own: Vec3 = (x * q.at[0]).translation.into();
    let to = Affine3A::from_translation(-own + Vec3::new(0.0, 0.055, 0.22)) * x;
    w.limb(&q, to);
    let shoulder: Vec3 = (to * q.at[0]).translation.into();
    let elbow: Vec3 = (to * q.at[FARM]).translation.into();
    let hand: Vec3 = (to * q.at[HAND]).translation.into();
    let r = girth(&q, FARM, -0.05, 0.05);
    let over = elbow.y + r + 0.012;
    let end = hand.z - q.hand - 0.10 * big;
    let (x, y, z) = (elbow.x * T, over * T, elbow.z * T);
    if w.at(1) {
        let b = &mut w.b;
        // the barrel, on two rings over the forearm and out over the palm
        b.bar([x, y], 1.25, z + 0.96, end * T, k.metal);
        b.bar([x, y], 1.75, (end + 0.030) * T, end * T, k.blade).bore(1);
        for q in [elbow.z - 0.03, hand.z + 0.035] {
            b.cube([x, (over - 0.4 * (r + 0.012)) * T, q * T], [r * 2.0 * T + 1.0, (r * 2.0 + 0.02) * T * 0.72, 1.2], k.metal);
        }
        // the breech, where the elbow is: a trough of iron, and in it the bolt
        for s in [-1.0f32, 1.0] { b.cube([x + s * 1.05, y, z + 3.6], [0.5, 2.6, 7.6], k.metal); }
        b.cube([x, y - 1.05, z + 3.6], [2.0, 0.5, 7.6], k.metal);
        b.cube([x, y, z + 0.5], [2.6, 2.6, 1.4], k.metal);
        b.on(Bone::Bolt, |b| {
            b.oct([x, y + 0.15], 0.72, z + 8.2, z + 1.4, k.blade);
            b.oct([x, y + 0.15], 0.95, z + 8.6, z + 7.8, k.metal);
            b.rod([x + 0.6, y + 0.1, z + 6.6], [x + 2.9, y - 1.1, z + 6.9], 0.62, false, k.blade);
            b.cube([x + 3.1, y - 1.3, z + 6.95], [1.1, 1.1, 1.1], k.blade);
        });
        b.join(Joint { bone: Bone::Bolt, pivot: Vec3::new(x, y + 0.15, z + 4.0), axis: Vec3::Z, turn: 58.0, slide: Vec3::new(0.0, 0.0, 4.6), on: Bone::Body });
        b.at.bolt = Some(Vec3::new(x + 3.1, y - 1.3, z + 6.95));
        (b.at.gate, b.at.eject) = (Some(Vec3::new(x, y + 1.0, z + 3.4)), Some(Vec3::new(x + 1.4, y + 0.6, z + 3.4)));
        // a grip and a trigger under it
        b.cube([0.0, -0.5, 0.2], [1.5, 5.2, 2.0], k.wood).draw(F::Round, ribs);
        b.rod([0.0, 2.0, 0.2], [x, y - 1.0, z + 4.3], 1.5, false, k.metal);
        b.on(Bone::Trigger, |b| { b.cube([0.0, 1.2, -2.2], [0.45, 1.7, 0.5], k.blade); });
        b.swings(Bone::Trigger, [0.0, 2.0, -2.2], [1.0, 0.0, 0.0], -18.0);
        let bow = [[0.0, 2.2, -3.6], [0.0, 0.2, -3.5], [0.0, 0.0, -1.0]];
        for p in bow.windows(2) { b.rod(p[0], p[1], 0.32, false, k.metal); }
        // the ball of the shoulder has a leather cap, where it lies against somebody's own
        let c = girth(&q, 0, -0.04, 0.05);
        b.cube([shoulder.x * T, shoulder.y * T, (shoulder.z + c * 0.86) * T], [c * 1.7 * T, c * 1.9 * T, 1.5], k.wood);
        b.at.butt = Some(Vec3::new(shoulder.x * T, shoulder.y * T, (shoulder.z + c * 0.86) * T + 0.8));
    }
    let tube = y + 2.9;
    if w.at(2) {
        // ---- the tube, and in the front of it the eye
        let b = &mut w.b;
        b.oct([x, tube], 1.35, z + 5.76, z - 6.24, k.metal);
        b.oct([x, tube], 1.0, z + 5.9, z + 5.5, dark_bore());
        b.oct([x, tube], 1.75, z - 6.24, z - 7.92, k.metal);
        b.oct([x, tube], 1.88, z - 7.2, z - 7.78, k.trim);
        for q in [2.9f32, -3.4] { b.cube([x, y + 1.3, z + q], [0.9, 1.9, 1.3], k.metal); }
        b.cube([x + 1.5, tube, z - 5.6], [0.24, 0.5, 0.5], if d.awake { k.glow } else { look::PITCH });
        w.iron(Affine3A::from_translation(Vec3::new(elbow.x, tube / T, elbow.z - 0.158)), |b| eye(b, &d, 0.0155, 0.3, 0.3));
        let (open, hinge) = (d.set > 0, [x, tube + 1.7, z - 8.06]);
        w.b.on(Bone::Cover, |b| b.turned(hinge, [if open { -100.0 } else { 0.0 }, 0.0, 0.0], |b| { b.cube([x, tube, z - 8.26], [3.2, 3.2, 0.4], k.metal); }));
        w.b.swings(Bone::Cover, hinge, [1.0, 0.0, 0.0], -100.0);
        w.b.at.eye = Vec3::new(x, tube, z + 6.4);
    }
    if w.at(3) {
        beads(w, 0..11, 0.0080, |i| Vec3::new(elbow.x - r - 0.008, elbow.y + 0.012, elbow.z + 0.02 - 0.0165 * i as f32));
        number(w, Affine3A::from_translation(Vec3::new(elbow.x + 0.030, over, elbow.z + 0.045)) * Affine3A::from_rotation_y(std::f32::consts::FRAC_PI_2), 0.056);
        staples(w, to * q.at[FARM], r);
    }
    w.grip = Affine3A::IDENTITY;
    let a = &mut w.b.at;
    a.muzzle = Vec3::new(x, y, end * T - 0.1);
    a.rake = 4.0;
    // (one's own hand lies in hers)
    let palm = q.at[HAND].transform_point3(Vec3::new(-q.side * (q.thick + 0.012), -q.hand * 0.45, 0.0));
    a.fore = Some((to.transform_point3(palm) * T + Vec3::Y * 0.4, Palm::Under));
}

/// What a gunsmith would give: that weapon, with everything that moves on a bone of its own, lids shut and nothing drawn back. Nothing, if it is no weapon.
pub fn model(d: &Drawn) -> Option<Model> {
    let d = Drawn { set: 0, step: WHOLE, ..d.clone() };
    let mut w = Work::new(&d);
    match d.kind { "sidearm" => sidearm(&mut w), "longeye" => longeye(&mut w), _ => return None }
    let Work { b, bits, .. } = w;
    if bits.is_empty() { return None }
    let mut m = Model::of(b);
    let (s, c) = gathered(bits);
    worn_with_it(&mut m, &s, &c);
    // (somebody who was built to lift walls has an arm two metres long: what was made of it is made to be had in a hand)
    let (lo, hi) = m.bounds();
    let less = (LONG * T / (hi - lo).max_element()).min(1.0);
    if less < 1.0 { made_less(&mut m, less) }
    Some(m)
}
/// Whatever is hers goes with the body of it, and its painting under that of the iron.
fn worn_with_it(m: &mut Model, s: &Surf, c: &Canvas) {
    let (w, h) = (m.w.max(c.w), m.h + c.h);
    let mut px = vec![HOLE; (w * h) as usize];
    for y in 0..m.h { for x in 0..m.w { px[(y * w + x) as usize] = m.px[(y * m.w + x) as usize]; } }
    for y in 0..c.h {
        for x in 0..c.w {
            let p = c.get(x, y);
            // (what shines says so in another way there)
            let a = match p[3] { 0 => 0, crate::body::paint::GLOW => 150, _ => 255 };
            px[((m.h + y) * w + x) as usize] = [p[0], p[1], p[2], a];
        }
    }
    let size = Vec2::new(w as f32, h as f32);
    for p in &mut m.parts { for u in &mut p.uv { *u = *u * Vec2::new(m.w as f32, m.h as f32) / size; } }
    let part = match m.parts.iter().position(|p| p.bone == Bone::Body) {
        Some(i) => &mut m.parts[i],
        None => { m.parts.insert(0, PartMesh { bone: Bone::Body, ..Default::default() }); &mut m.parts[0] }
    };
    let base = part.pos.len() as u32;
    part.pos.extend(s.pos.iter().map(|p| Vec3::from(*p) * T));
    part.nrm.extend(s.nrm.iter().map(|n| Vec3::from(*n)));
    part.uv.extend(s.uv.iter().map(|u| (Vec2::from(*u) * Vec2::new(c.w as f32, c.h as f32) + Vec2::new(0.0, m.h as f32)) / size));
    // (they go round the other way there)
    part.idx.extend(s.idx.chunks_exact(3).flat_map(|t| [t[0] + base, t[2] + base, t[1] + base]));
    (m.w, m.h, m.px) = (w, h, px);
}
/// All of it so much smaller, and where hands and eyes go as well.
fn made_less(m: &mut Model, k: f32) {
    m.parts.iter_mut().flat_map(|p| &mut p.pos).for_each(|p| *p *= k);
    for j in &mut m.joints { j.pivot *= k; j.slide *= k; }
    let a = &mut m.at;
    for p in [&mut a.eye, &mut a.muzzle] { *p *= k }
    for p in [&mut a.butt, &mut a.eject, &mut a.mag, &mut a.bolt, &mut a.gate, &mut a.hammer].into_iter().flatten() { *p *= k }
    if let Some(f) = &mut a.fore { f.0 *= k }
    a.bores.iter_mut().for_each(|p| *p *= k);
}

// ------------------------------------------------------------------ in somebody's hand

/// What is to be seen of whoever has been made into it, as long as somebody has it in hand: how far her lid is up, and how much afraid she is, 0 .. 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hers {
    pub lid: f32,
    pub fear: f32,
}
impl Hers {
    /// So much time goes by. The lid is up as long as it is meant for somebody, unless she has shut it.
    pub fn looks(&mut self, what: Do, shut: bool, dt: f32) {
        let up = matches!(what, Do::Ready | Do::Aim | Do::Fire | Do::Warn) && !shut;
        self.lid += (up as u8 as f32 - self.lid) * (1.0 - (-dt / 0.05).exp());
    }
    /// Which part of it is that lid, and how far it is up; it winks when it goes off. Nothing, for one that has none.
    pub fn lid_of(&self, g: &Grasp) -> Option<(Bone, f32)> {
        let c = g.piece.class;
        if g.piece.wrought == 0 || !c.flies() { return None }
        let wink = if g.what == Do::Fire { (1.0 - g.t / 0.02).clamp(0.0, 1.0) + ((g.t - 0.09) / 0.10).clamp(0.0, 1.0) } else { 1.0 };
        Some((if c == bloom_arms::Class::Long { Bone::Cover } else { Bone::Hammer }, self.lid * wink.min(1.0)))
    }
}
/// Fingers round something that is itself as thick as a hand is, and the thumb over it: on that side, and so far. Which two joints that were; none, for a grip as others are.
pub fn closes_round(at: &Points, pose: &mut Bent, side: f32, k: f32) -> Vec<B> {
    if at.palm.x <= 0.0 { return vec![] }
    let [.., fi, tb] = B::arm(side);
    for (b, deg) in [(fi, 66.0f32), (tb, 24.0)] { pose.rot[b.i()] = pose.rot[b.i()].slerp(Quat::from_rotation_z((-side * deg).to_radians()), k) }
    vec![fi, tb]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(kind: &'static str, c: Class, m: u8) -> Drawn {
        Drawn { kind, parts: vec![Limb::new(c, m, Seat::ArmR, 7)], head: Some(Limb::new(c, m, Seat::Head, 7)), pose: crate::life::wrought::pose_of(kind), no: 1234, plate: "Beatrix".into(), ..Drawn::default() }
    }
    /// Out of everybody who has an arm: there is a weapon in it, no longer than anybody can carry, its barrel in front; hands find where they are sent to; and its painting is of a size that a card can take.
    #[test]
    fn there_is_a_weapon_in_every_arm() {
        for c in Class::ALL {
            for (n, m) in super::super::super::book::models(c).iter().enumerate().filter(|m| m.1.arms) {
                for kind in ["sidearm", "longeye"] {
                    let g = model(&of(kind, c, n as u8)).unwrap_or_else(|| panic!("{kind} out of {}", m.id));
                    let (lo, hi) = g.bounds();
                    assert!((hi - lo).max_element() <= LONG * T + 0.1 && g.triangles() < 9000, "{kind} out of {}: {:.0}, {} triangles", m.id, (hi - lo).max_element(), g.triangles());
                    assert!((g.at.muzzle.z - lo.z).abs() < 6.0, "{kind} out of {}: it ends at {:.1} and shoots from {:.1}", m.id, lo.z, g.at.muzzle.z);
                    assert!(g.at.eye.y > g.at.muzzle.y && g.at.eye.z > g.at.muzzle.z);
                    assert!(g.w <= 2048 && g.h <= 2048 && g.px.len() == (g.w * g.h) as usize);
                    let lid = if kind == "sidearm" { Bone::Hammer } else { Bone::Cover };
                    for b in [lid, Bone::Trigger] { assert!(g.parts.iter().any(|p| p.bone == b && !p.pos.is_empty()) && g.joints.iter().any(|j| j.bone == b), "{kind} out of {}: {b:?}", m.id); }
                    for p in g.parts.iter().flat_map(|p| &p.uv) { assert!((-0.01..=1.01).contains(&p.x) && (-0.01..=1.01).contains(&p.y)); }
                }
            }
        }
    }
}
