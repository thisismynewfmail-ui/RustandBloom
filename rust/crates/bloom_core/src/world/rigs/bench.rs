//! What stands in the workshops, where they are made and mended: a bench, a crane, and a cupboard for paint.
//!
//! Nobody is taken to pieces here who is not going to be put together again. The **bench** is warm, and it has been built round somebody who lies on
//! their back. There are four arms over it, and only three of them have a tool. The fourth has a glove on. It is red, somebody has knitted it, and it has
//! been darned; and what it is for is to hold hands. It presses a little when the others come to something that hurts. If there is nobody on the bench it
//! lies there open on the leather, and when somebody comes near it turns over and pats the place beside it.
//!
//! The **crane** could simply lift them. It has five strings instead, one for each wrist, one for each knee and one for the back of the neck, and whoever
//! is wanted at the other end of the hall walks there. It has them bow when they have arrived. It has them wave. It does it well, and it has had to
//! practise: at night it goes up and down under its beam with nobody on the hooks, and one can see quite clearly who is walking there.
//!
//! In the **booth** there is a mask, so that nothing gets into their eyes. It is the same one for all of them. So it has had every colour that anybody
//! has ever been given, one on top of the other; and it hangs where a face would be, before a wall on which everything is painted but the place where
//! they stood, all of them, with their hands up.
//!
//! None of the three has ever hurt anybody on purpose. They have been thought about, by somebody who had a great deal of time, and who wanted it to be
//! pleasant. That is the thing to be afraid of. One lies down.

use super::shapes::{turn_to, Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// What a workshop has its machines done in. The bones are the same everywhere; this is what has been put over them, so that they can be wiped.
#[derive(Clone, Copy)]
struct Coat {
    k: Skin,
    shell: &'static str,
    white: Rgb,
    trim: &'static str,
    gilt: Rgb,
    /// what one lies on, and is strapped with
    hide: Rgb,
    lamp: Rgb,
    neon: Rgb,
}
impl Coat {
    fn of(s: &Look) -> Coat {
        let k = Skin::of(s);
        let (shell, white, trim, gilt) = match (s.tier, k.kuro) {
            (0, _) => ("rust_plate", W, "rust_heavy", W),
            (1, false) => ("plastic", s.one(710, &[hx(0x8E9C88), hx(0xAAA28A), hx(0x8797A2)]), "steel_dark", W),
            (2, false) => ("ceramic", s.one(710, &[hx(0xBFD0BE), hx(0xDAD2B8), hx(0xB4C4CE)]), "brass", OILED),
            (3, false) => ("ceramic", hx(0xF2EEE2), "brass", hx(0xE8DCC8)),
            (_, false) => ("ceramic", W, "gold", hx(0xE8DCC8)),
            (1, true) => ("steel_dark", W, "brushed", OILED),
            (2, true) => ("cladding_black", hx(0xE0E0F0), "brushed", W),
            (3, true) => ("cladding_black", W, "brushed", W),
            (_, true) => ("cladding_black", W, "gold", hx(0xE0D0B8)),
        };
        Coat { k, shell, white, trim, gilt, hide: if k.kuro { hx(0x6E6880) } else { [hx(0xB89A80), hx(0xA89C90), hx(0xD89A80), hx(0xD88878), hx(0xD87C74)][s.tier.min(4) as usize] }, lamp: if k.kuro { hx(0xC8F0FF) } else { hx(0xFFEFD0) }, neon: s.one(711, &[hx(0x40F0F8), hx(0xA878FF), hx(0xFF5CA8)]) }
    }
}
/// Something flat and round, that looks `out`, with the middle of a picture in the middle of it.
fn disc(m: &mut M, o: Vec3, out: Vec3, r: f32, n: usize, t: &str, c: Rgb, big: f32) {
    let w = out.normalize_or(Vec3::NEG_Z);
    let up = (Vec3::Y - w * w.y).normalize_or(Vec3::NEG_Z);
    let x = up.cross(w);
    let at = |k: usize| { let (s, c) = ((k % n) as f32 / n as f32 * TAU).sin_cos(); o + (x * c + up * s) * r };
    let from = m.q.len();
    m.faces(o, Vec3::splat(r * 0.7), Quat::IDENTITY, t, c, (0..n).step_by(2).map(|k| ([o, at(k), at(k + 1), at(k + 2)], 0.0)));
    for q in &mut m.q[from..] {
        if q.n.dot(w) < 0.0 {
            q.p.reverse();
            q.n = -q.n;
        }
        q.uv = q.p.map(|v| Vec2::new(0.5 - (v - o).dot(x) / r * big, 0.5 - (v - o).dot(up) / r * big));
    }
}
/// A tube with light in it, of one colour from end to end.
fn neon(m: &mut M, a: [f32; 3], b: [f32; 3], w: f32, c: Rgb) {
    let from = m.q.len();
    m.glow = true;
    m.bar(a, b, w, "lamp_white", c);
    m.glow = false;
    for q in &mut m.q[from..] {
        q.uv = [Vec2::splat(0.5); 4];
    }
}
/// A row of bones along whatever line `f` says, 0..1: thick where the one sits on the next, thin in the middle, and there a spike to each that looks `out`.
fn chine(m: &mut M, n: usize, big: f32, t: &str, c: Rgb, f: impl Fn(f32) -> Vec3, out: impl Fn(f32) -> Vec3) {
    let pts: Vec<[f32; 3]> = (0..=2 * n).map(|i| f(i as f32 / (2 * n) as f32).into()).collect();
    let r: Vec<f32> = (0..=2 * n).map(|i| big * if i % 2 == 0 { 1.12 } else { 0.72 }).collect();
    m.horn(&pts, &r, 4, t, c);
    for i in 0..n {
        let k = (i as f32 + 0.5) / n as f32;
        let (o, w, d) = (f(k), out(k).normalize_or(Vec3::Y), (f(k + 0.01) - f(k - 0.01)).normalize_or(Vec3::X));
        let s = big * (0.92 + 0.12 * (i as f32 * 2.4).sin());
        m.taper((o + w * s * 0.5).into(), (o + w * s * 2.0 + d * s * 0.4).into(), [s * 0.8, s * 1.0], [s * 0.3, s * 0.34], 0.0, t, c.scale(0.9));
    }
}
/// Its hand goes there; and an arm that is too short for that comes to the end of itself gently, or the elbow would snap straight.
fn stretch(j: &mut Joints, arm: [u8; 3], drawn: [Vec3; 3], to: Vec3, elbow: Vec3) {
    const SOFT: f32 = 1.6;
    let (from, long) = (j.pivot(arm[0]), (drawn[1] - drawn[0]).length() + (drawn[2] - drawn[1]).length() - 0.05);
    let d = to - from;
    let over = d.length() - long + SOFT;
    let to = if over > 0.0 { from + d.normalize_or(Vec3::NEG_Y) * (long - SOFT * (-over / SOFT).exp()) } else { to };
    j.reach(arm, to, elbow);
}
/// A mug, that somebody has put down there.
fn mug(m: &mut M, o: Vec3, r: f32, h: f32, c: Rgb) {
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[r * 0.9, 0.0], [r, h], [r * 0.8, h], [0.05, h * 0.62]], 5, "ceramic", c);
    m.b(o.x - r * 1.3, o.y + h * 0.2, o.z, r * 0.9, h * 0.6, r * 0.3, "ceramic");
}

// ================================================================================================ the bench

/// The bench. (What it is, and what there is to be afraid of, stands at the head of the file.)
mod slab {
    use super::*;

    // ---- the joints. The four of them, from the head end to the foot end: what it slides along on, the shoulder, the elbow, the wrist
    pub(super) const CAR: [u8; 4] = [1, 2, 3, 4];
    pub(super) const ARM: [[u8; 3]; 4] = [[5, 6, 7], [8, 9, 10], [11, 12, 13], [14, 15, 16]];
    /// which of them is which
    pub(super) const GLOVE: usize = 0;
    pub(super) const HOLDS: usize = 1;
    pub(super) const TURNS: usize = 2;
    pub(super) const HOT: usize = 3;
    pub(super) const DIGIT: [u8; 5] = [20, 21, 22, 23, 24];
    pub(super) const PINCH: [u8; 2] = [25, 26];
    pub(super) const BIT: u8 = 27;
    pub(super) const LAMP: [u8; 3] = [30, 31, 32];
    pub(super) const BLINK: [u8; 2] = [33, 34];
    pub(super) const PEG: u8 = 35;
    pub(super) const PETAL: [u8; 2] = [36, 37];
    pub(super) const CUFF: [u8; 3] = [38, 39, 40];
    pub(super) const SHUTTER: u8 = 41;
    pub(super) const LUNG: u8 = 42;
    pub(super) const TRACE: u8 = 43;
    pub(super) const GUN: u8 = 44;
    pub(super) const HATCH: u8 = 45;
    pub(super) const PLATE: u8 = 46;
    pub(super) const SCREW: u8 = 47;
    pub(super) const TAG: u8 = 48;
    pub(super) const CAP: [u8; 4] = [50, 51, 52, 53];

    /// Where a head stands, and what one lies on.
    pub(super) const HOLLOW: Vec3 = Vec3::new(-25.4, 28.4, 0.0);
    pub(super) const TOP: f32 = 26.8;
    /// The rail they go along on; where each of them is as it is drawn; and the shoulder, the elbow and the wrist, from there. (Both lengths of an arm are the same:
    /// one that is not turns over when its hand comes too near to its shoulder.)
    pub(super) const RAIL: Vec3 = Vec3::new(0.0, 57.0, 9.0);
    pub(super) const HOME: [f32; 4] = [-20.0, -6.4, 6.8, 20.4];
    pub(super) const JOINT: [Vec3; 3] = [Vec3::new(0.0, -1.0, -3.6), Vec3::new(0.0, 12.6, -17.2), Vec3::new(0.0, -6.496, -19.5)];
    /// So far from the wrist to the end of what each of them has in it.
    pub(super) const LONG: [f32; 4] = [5.2, 7.4, 8.6, 8.4];
    /// Its eye, as it is drawn: where it comes out of the back of it, the joint, and where it hangs.
    pub(super) const STALK: [Vec3; 3] = [Vec3::new(0.0, 63.0, 11.6), Vec3::new(4.0, 65.4, -2.0), Vec3::new(0.0, 58.6, -14.02)];
    /// The hatch in the back: where a part hangs that has been sent up; and the edge its shutter is rolled up on.
    pub(super) const NICHE: Vec3 = Vec3::new(0.0, 43.0, 16.4);
    pub(super) const ROLL: Vec3 = Vec3::new(0.0, 57.4, 12.2);
    /// Where the gun hangs; the hatch and its plate, the screw, the labels and the caps are kept.
    pub(super) const HOOK: Vec3 = Vec3::new(23.0, 38.0, 12.0);
    pub(super) const KEPT: Vec3 = Vec3::new(0.0, 40.0, 16.4);
    pub(super) const DISH: Vec3 = Vec3::new(-22.0, 33.4, 15.0);
    pub(super) const JAR: Vec3 = Vec3::new(-27.0, 33.0, 13.4);
    pub(super) const SPOOL: Vec3 = Vec3::new(29.6, 47.0, 11.6);
    pub(super) const PILE: Vec3 = Vec3::new(-19.0, 33.6, 17.6);
    pub(super) const GLASS: Vec3 = Vec3::new(22.6, 48.6, 13.0);

    /// How the back of it goes over: from one post to the other.
    fn ridge(k: f32) -> Vec3 {
        Vec3::new(-30.0 + 60.0 * k, 58.0 + 7.0 * (k * PI).sin(), 15.6 - 2.6 * (k * PI).sin())
    }

    pub fn assembly_bench(m: &mut M, s: &Look, f: f32) {
        let c = Coat::of(s);
        let k = c.k;
        let on = f > 0.2;
        crib(m, s, &c);
        if on && k.kuro {
            for q in LR {
                neon(m, [-30.6, 23.0, q * 13.3], [30.6, 23.0, q * 13.3], 0.7, c.neon);
            }
        }
        back(m, &c, on);
        hatch(m, &c, on);
        shelf(m, s, &c, on);
        for i in 0..4 {
            arm(m, &c, i, on);
        }
        eye(m, &c, on);
        // ---- what is only there when it is wanted: a hole in somebody, with a rim to it; the lid of that; a screw; a label with a string; and four caps
        let o = KEPT;
        m.joint(HATCH, o.into(), |m| {
            m.lathe([o.x, o.y - 0.6, o.z], [0.0, 1.0, 0.0], &[[3.3, 0.0], [3.1, 1.1], [2.5, 1.1], [2.4, 0.3]], 6, "brushed", W);
            disc(m, o - Vec3::Y * 0.3, Vec3::Y, 2.5, 6, "nest", W, 0.4);
            m.horn(&[[o.x - 1.4, o.y - 0.2, o.z + 0.6], [o.x - 0.6, o.y + 1.5, o.z], [o.x + 0.8, o.y + 1.2, o.z - 0.4], [o.x + 1.6, o.y - 0.2, o.z - 0.8]], &[0.24], 3, "cable_red", W);
        });
        m.joint(PLATE, o.into(), |m| {
            m.round([o.x, o.y - 0.4, o.z], [o.x, o.y + 0.3, o.z], 3.2, 2.8, 6, c.shell, c.white);
            for x in LR {
                m.b(o.x + x * 1.9, o.y + 0.2, o.z, 0.7, 0.4, 0.7, "steel_dark");
            }
        });
        let o = DISH;
        m.joint(SCREW, o.into(), |m| {
            m.round((o + Vec3::Y * 0.5).into(), (o - Vec3::Y * 0.9).into(), 0.28, 0.16, 4, "brushed", W);
            m.round((o + Vec3::Y * 0.9).into(), (o + Vec3::Y * 0.4).into(), 0.66, 0.6, 5, "brushed", OILED);
        });
        let o = SPOOL;
        m.joint(TAG, o.into(), |m| {
            m.horn(&[o.into(), (o + Vec3::new(0.3, -1.2, -0.2)).into(), (o - Vec3::Y * 2.2).into()], &[0.16], 3, "rope", W);
            m.decal([[o.x + 1.4, o.y - 2.0, o.z - 0.1], [o.x + 1.4, o.y - 6.2, o.z - 0.1], [o.x - 1.4, o.y - 6.2, o.z - 0.1], [o.x - 1.4, o.y - 2.0, o.z - 0.1]], "bio_tag", W);
            m.decal([[o.x - 1.4, o.y - 2.0, o.z], [o.x - 1.4, o.y - 6.2, o.z], [o.x + 1.4, o.y - 6.2, o.z], [o.x + 1.4, o.y - 2.0, o.z]], "paper", W);
        });
        for (i, id) in CAP.into_iter().enumerate() {
            // (gingham, and tied with a bow, as one does it with jam)
            let o = PILE + Vec3::Y * 0.7 * i as f32;
            m.joint(id, o.into(), |m| {
                let from = m.q.len();
                m.lathe(o.into(), [0.0, 1.0, 0.0], &[[0.05, -1.4], [3.6, -1.5], [2.5, -0.2], [0.05, 0.9]], 5, "gingham", if k.kuro { hx(0x8A7AA0) } else { W });
                for q in &mut m.q[from..] {
                    q.uv = q.uv.map(|v| v * 3.4);
                }
                m.lathe(o.into(), [0.0, 1.0, 0.0], &[[2.76, -0.8], [2.6, -0.2]], 5, "velvet", hx(0x9A2A30));
                for q in LR {
                    let at = |x: f32, y: f32, z: f32| [o.x + q * x, o.y + y, o.z - z];
                    m.film([at(0.0, 0.1, 2.5), at(0.0, -0.7, 2.7), at(2.2, -0.9, 3.5), at(2.0, 0.5, 3.4)], "velvet", hx(0xB0323A));
                }
            });
        }
    }

    /// What they lie in: a rib cage on its back, open, with a mattress in it.
    fn crib(m: &mut M, s: &Look, c: &Coat) {
        let k = c.k;
        for q in LR {
            let x = q * 17.0;
            m.taper([x, 0.0, 0.0], [x, 2.6, 0.0], [17.0, 35.0], [13.0, 28.0], 0.0, k.joint, W);
            m.taper([x, 2.5, 0.0], [x, 3.6, 0.0], [11.0, 25.0], [8.0, 15.0], 0.0, c.shell, c.white);
            m.horn(&[[x, 3.0, 0.0], [x, 6.6, 0.0], [x, 11.0, 0.0]], &[4.4, 2.7, 4.0], 6, c.shell, c.white);
            // two rams to each, that are let down when somebody cannot get up on it by themselves
            for z in LR {
                m.bar([x, 2.8, z * 10.0], [x - q * 1.4, 9.4, z * 6.4], 2.2, k.joint, W);
                m.bar([x - q * 1.2, 8.4, z * 6.8], [x - q * 2.4, 14.4, z * 4.0], 1.1, "brushed", W);
            }
        }
        chine(m, 4, 3.0, k.bone, k.tint, |t| Vec3::new(-28.0 + 56.0 * t, 11.0 - 0.8 * (t * PI).sin(), 0.0), |_| Vec3::NEG_Y);
        for i in 0..7 {
            let x = -26.4 + 52.8 * i as f32 / 6.0;
            let big = 1.0 - 0.10 * ((i as f32 - 3.0) / 3.0).powi(2) + 0.05 * (i as f32 * 1.7).sin();
            let tint = k.tint.scale(0.93 + 0.04 * (i % 3) as f32);
            m.horn(&[[x, 11.0, 1.4], [x * 1.04, 16.0, 13.8], [x * 1.04, 29.0, 14.0]], &[2.0, 1.6, 0.6], 4, k.bone, tint);
            // (one of them has been mended with a length of pipe)
            let (t, tint, r) = if i == 4 { ("brushed", OILED, [1.1; 5]) } else { (k.bone, tint, [2.0, 1.6, 1.45, 1.1, 0.42]) };
            m.horn(&[[x, 11.0, -1.8], [x * 1.01, 11.8, -9.6], [x * 1.04, 17.6, -15.2 * big], [x * 1.05, 25.0, -15.8 * big], [x * 1.04, 29.4, -13.2 * big]], &r, 4, t, tint);
        }
        // ---- the bed of it, a rim round that, and what one lies on: eight rolls, worn hollow where everybody has their back
        m.b(0.0, 21.4, 0.0, 61.0, 2.2, 23.0, k.joint);
        for q in LR {
            m.b(0.0, 22.4, q * 12.2, 63.0, 3.0, 1.6, c.shell);
            m.b(0.0, 25.4, q * 12.2, 63.4, 0.8, 1.9, c.trim);
            m.b(q * 31.6, 22.4, 0.0, 1.8, 3.0, 23.0, c.shell);
        }
        for i in 0..7 {
            let x = -8.6 + 6.05 * i as f32;
            let worn = i < 3;
            m.taper([x, 23.4, 0.0], [x, TOP, 0.0], [6.4, 22.8], [4.9, 20.4], 0.0, "leather", if worn { c.hide.shift(0.03, 0.9, 0.0) } else { c.hide });
        }
        // the hollow for the head, a roll for the neck, and a horseshoe of leather round it
        m.b(-21.4, 23.4, 0.0, 19.6, 1.2, 21.4, k.joint);
        m.b(-21.4, 24.6, 0.0, 17.0, 0.5, 12.4, "leather");
        m.horn(&[[-12.4, 26.4, -8.6], [-12.2, 26.9, 0.0], [-12.4, 26.4, 8.6]], &[1.3, 1.5, 1.3], 5, "leather", c.hide);
        for q in LR {
            m.horn(&[[-14.4, 26.4, q * 9.0], [-19.0, 27.6, q * 8.6], [-27.6, 28.0, q * 8.0], [-31.0, 26.6, q * 5.8]], &[1.1, 2.0, 2.0, 1.2], 5, "leather", c.hide.scale(0.92));
        }
        // ---- the collar for whoever is only a head
        let o = HOLLOW;
        m.joint(PEG, o.into(), |m| {
            m.round([o.x, o.y - 6.4, o.z], [o.x, o.y - 1.4, o.z], 1.8, 2.2, 6, "brushed", W);
            m.round([o.x, o.y - 1.7, o.z], [o.x, o.y - 0.4, o.z], 3.4, 3.8, 8, k.joint, W);
            m.mat(o.x, o.y - 0.32, o.z, 5.0, 5.0, 0.0, "copper", W);
            for (i, id) in PETAL.into_iter().enumerate() {
                let q = LR[i];
                m.joint(id, [o.x + q * 3.4, o.y - 1.0, o.z], |m| {
                    let at = |a: f32, r: f32, y: f32| { let (s, c) = a.to_radians().sin_cos(); [o.x + q * c * r, o.y + y, o.z + s * r] };
                    m.horn(&[at(-74.0, 4.0, 0.4), at(-26.0, 4.3, 0.8), at(26.0, 4.3, 0.8), at(74.0, 4.0, 0.4)], &[0.5, 0.8, 0.8, 0.5], 4, c.trim, c.gilt);
                });
            }
        });
        // ---- straps: one for a wrist, two for the ankles. (There has never been one for the other wrist)
        for (i, (x, z)) in [(3.0f32, 9.8f32), (26.0, -4.0), (26.0, 4.0)].into_iter().enumerate() {
            let out = if z > 0.0 { 1.0 } else { -1.0 };
            m.joint(CUFF[i], [x, TOP + 0.3, z + out * 3.0], |m| {
                let at = |a: f32| { let (s, c) = a.to_radians().sin_cos(); [x, TOP + 0.4 + s * 4.6, z + out * c * 3.0] };
                m.horn(&[at(0.0), at(60.0), at(120.0), at(176.0)], &[1.0, 0.95, 0.95, 1.1], 4, "leather", c.hide.scale(0.7));
            });
        }
        // ---- what breathes under it, with them: a bag that was never made for a bench
        m.joint(LUNG, [2.0, 12.0, 0.0], |m| m.horn(&[[-9.0, 14.6, 0.0], [-4.0, 15.6, 0.0], [8.0, 15.6, 0.0], [13.0, 14.6, 0.0]], &[1.0, 4.2, 3.9, 0.9], 6, "bio_sac", hx(0x7A5A50)));
        m.horn(&[[13.0, 14.6, 0.0], [22.0, 12.0, 5.4], [29.0, 6.0, 13.0], [31.0, 16.0, 18.8], [30.0, 40.0, 17.8]], &[0.95], 4, k.hose, RUB);
        m.horn(&[[-9.0, 14.6, 0.0], [-20.0, 11.6, 6.0], [-28.6, 4.0, 13.0], [-31.0, 15.0, 18.8], [-29.0, 44.0, 17.6]], &[0.9], 4, "bio_conduit", W);
        // ---- a rail for the feet of whoever works there, and what has worn it
        m.round([-24.0, 4.6, -18.6], [24.0, 4.6, -18.6], 0.9, 0.9, 6, "brushed", OILED);
        for q in LR {
            m.bar([q * 17.0, 1.8, -14.0], [q * 17.0, 5.0, -19.0], 1.8, k.joint, W);
        }
        // a tin tray under it, for it drips; and a mug, that has nothing to do with that
        m.t(-1.0, 0.0, 1.0, 17.0, 1.2, 15.0, "tin", OILED);
        m.t(-1.0, 1.0, 1.0, 15.0, 0.4, 13.0, "asphalt", hx(0x4A4440));
        mug(m, Vec3::new(-25.0, 2.6, -11.0), 1.8, 3.8, hx(0xC8D0D0));
        if s.tier <= 1 {
            m.r(9.0, TOP + 0.1, 2.0, 7.6, 0.4, 6.0, [0.0, 14.0, 0.0], "patchwork", hx(0x9A8C78));
        }
        m.pic(-4.0, 22.7, -13.1, 9.0, 2.4, [0.0; 3], "label", hx(0xE8DCC0));
    }

    /// The posts, the back that goes from the one to the other, and the rail under that.
    fn back(m: &mut M, c: &Coat, on: bool) {
        let k = c.k;
        for q in LR {
            let x = q * 30.6;
            m.taper([x, 0.0, 15.4], [x, 3.4, 15.4], [8.0, 10.0], [4.4, 5.0], 0.0, c.shell, c.white);
            m.horn(&[[x, 2.6, 15.6], [x * 1.01, 15.0, 16.4], [x, 28.0, 16.6]], &[2.7, 1.7, 2.7], 5, k.bone, k.tint);
            m.round([x, 28.6, 14.0], [x, 28.6, 19.2], 2.6, 2.6, 5, k.joint, W);
            m.horn(&[[x, 29.0, 16.6], [x * 1.01, 33.0, 16.4], [x * 0.99, 54.0, 15.8], [x * 0.98, 59.0, 15.4]], &[2.7, 1.7, 1.7, 2.9], 5, k.bone, k.tint);
            m.taper([x * 1.03, 32.0, 14.6], [x * 1.02, 53.0, 14.2], [4.4, 1.6], [3.0, 1.4], 0.0, c.shell, c.white);
            m.horn(&[[x * 0.99, 57.0, 15.0], [q * 29.0, 58.0, 11.4], [q * 28.6, RAIL.y, RAIL.z]], &[2.0, 1.5, 1.5], 4, k.bone, k.tint);
        }
        chine(m, 7, 2.8, k.bone, k.tint, ridge, |t| Vec3::new(0.35 * (t - 0.5), 0.9, 0.3));
        m.round([-29.4, RAIL.y, RAIL.z], [29.4, RAIL.y, RAIL.z], 0.8, 0.8, 6, "brushed", W);
        for t in [0.30f32, 0.70] {
            let a = ridge(t);
            m.horn(&[a.into(), [a.x, a.y - 3.0, a.z - 3.4], [a.x, RAIL.y + 0.6, RAIL.z]], &[1.6, 1.1, 1.3], 4, k.bone, k.tint);
        }
        // what feeds the four of them, let hang from the one to the next
        for i in 0..3 {
            let (a, b) = (ridge(0.17 + 0.22 * i as f32), ridge(0.39 + 0.22 * i as f32));
            m.horn(&M::slack([a.x, a.y - 1.0, a.z - 2.0], [b.x, b.y - 1.0, b.z - 2.0], 4.6 + i as f32, 3), &[0.75], 3, k.hose, RUB);
        }
        if on && k.kuro {
            neon(m, [-13.0, 55.8, 11.2], [13.0, 55.8, 11.2], 0.7, c.neon);
        }
    }

    /// The hatch. Something is sent up in it from below; a bell rings, and the shutter goes up.
    fn hatch(m: &mut M, c: &Coat, on: bool) {
        let k = c.k;
        m.b(0.0, 24.0, 20.2, 30.0, 35.6, 1.4, k.joint);
        m.b(0.0, 27.4, 19.2, 26.0, 29.6, 0.6, "cast_black");
        m.b(0.0, 24.0, 15.8, 30.0, 3.6, 8.0, c.shell);
        m.b(0.0, 27.6, 15.9, 26.0, 0.5, 7.6, "rubber");
        for q in LR {
            m.b(q * 14.0, 27.6, 15.8, 2.0, 30.0, 8.0, c.shell);
            // shafts, that it goes up and down between
            m.b(q * 12.6, 27.8, 17.4, 0.7, 29.0, 0.9, "brushed");
            m.taper([q * 14.2, 24.0, 11.2], [q * 14.2, 57.0, 11.2], [2.0, 1.2], [2.0, 1.2], 0.0, c.trim, c.gilt);
            m.taper([q * 14.6, 55.0, 11.4], [q * 7.0, 59.4, 11.4], [3.0, 1.0], [2.0, 1.0], 0.0, c.trim, c.gilt);
        }
        m.b(0.0, 57.4, 15.4, 30.0, 2.4, 7.4, c.shell);
        m.b(0.0, 57.0, 11.4, 14.0, 2.6, 1.0, c.trim);
        // a hook, for whatever has a ring to it
        m.horn(&[[0.0, 57.4, 16.4], [0.0, 55.4, 16.4], [0.9, 54.4, 16.4], [0.0, 53.6, 16.4], [-0.9, 54.2, 16.4]], &[0.5, 0.45, 0.4, 0.4, 0.2], 4, "brushed", W);
        if on {
            m.glow(0.0, 56.6, 14.0, 20.0, 0.6, 1.4, "lamp_tube", c.lamp);
        }
        // a round thing over it that tells which floor it is on
        m.joint(SHUTTER, ROLL.into(), |m| {
            m.t(0.0, 28.2, ROLL.z, 25.8, 29.2, 0.6, if k.tier == 0 { "corrugated_rust" } else { "tin" }, if k.kuro { hx(0x5A5A68) } else { hx(0xA8AEA8) });
            for i in 0..5 {
                let y = 33.4 + 4.8 * i as f32;
                m.film([[12.9, y + 0.5, ROLL.z - 0.42], [12.9, y, ROLL.z - 0.42], [-12.9, y, ROLL.z - 0.42], [-12.9, y + 0.5, ROLL.z - 0.42]], "steel_dark", hx(0x808088));
            }
            m.b(0.0, 28.2, ROLL.z - 0.6, 25.8, 1.2, 0.8, c.trim);
            m.b(0.0, 28.6, ROLL.z - 1.2, 7.0, 0.7, 0.8, "brushed");
        });
    }

    /// To the left of that a shelf with what they work with; to the right a glass, with a line on it.
    fn shelf(m: &mut M, s: &Look, c: &Coat, on: bool) {
        let k = c.k;
        m.b(-22.4, 31.4, 15.2, 14.0, 0.9, 9.6, c.shell);
        m.b(-22.4, 32.3, 10.6, 14.0, 0.8, 0.5, c.trim);
        m.horn(&[[-22.0, 25.0, 19.4], [-22.0, 28.6, 17.6], [-22.4, 31.4, 13.0]], &[1.3, 1.0, 0.8], 4, k.bone, k.tint);
        m.t(-22.0, 32.2, 13.6, 7.0, 0.9, 4.4, "tin", W);
        for i in 0..3 {
            m.r(-24.4 + 2.2 * i as f32, 33.4, 13.4, 0.6, 0.5, 4.4 - (i % 2) as f32 * 1.2, [0.0, s.h(40 + i) * 26.0 - 13.0, 0.0], ["brushed", "fruit_red", "brushed", "brass"][i as usize], W);
        }
        // a jar with the ones that were left over. It has been going on for a long time
        let o = JAR;
        m.t(o.x, o.y - 0.7, o.z, 2.8, 3.0, 2.8, "crushed", OILED);
        m.b(o.x, o.y - 0.8, o.z, 3.6, 5.0, 3.6, "glass");
        m.b(o.x, o.y + 0.6, o.z - 1.95, 2.6, 1.6, 0.2, "paper");
        // somebody has stuck a picture there, of somebody
        m.r(-30.6, 42.0, 13.5, 3.8, 5.0, 0.3, [-2.0, 0.0, 5.0], "paper", hx(0xD8C8A8));
        m.pic(-30.6, 40.6, 13.3, 2.8, 3.4, [-2.0, 0.0, 5.0], "art_face", hx(0xC0B090));
        // ---- the glass
        let o = GLASS;
        m.horn(&[[29.0, 42.0, 16.0], [26.0, 46.0, 17.0], [o.x, o.y, 17.6], [o.x, o.y, 14.4]], &[1.4, 1.2, 1.7, 3.0], 5, k.bone, k.tint);
        m.lathe(o.into(), [0.0, 0.0, -1.0], &[[3.4, -2.4], [6.2, -0.6], [6.2, 0.7], [5.0, 0.8]], 10, c.trim, c.gilt);
        disc(m, o + Vec3::NEG_Z * 0.5, Vec3::NEG_Z, 5.9, 6, "cast_black", hx(0x404848), 0.4);
        disc(m, o + Vec3::NEG_Z * 0.66, Vec3::NEG_Z, 5.2, 10, "holo", hx(0x1C4A3C), 0.32);
        m.joint(TRACE, (o + Vec3::new(0.0, 0.0, -0.8)).into(), |m| {
            let c = if on { hx(0x70FFB0) } else { hx(0x204030) };
            m.glow = on;
            m.t(o.x, o.y - 0.4, o.z - 0.9, 0.8, 0.8, 0.2, if on { "lamp_white" } else { "glass_dark" }, c);
            m.t(o.x + 1.5, o.y - 0.2, o.z - 0.86, 2.2, 0.4, 0.16, if on { "lamp_white" } else { "glass_dark" }, c.scale(0.6));
            m.glow = false;
        });
        // a peg for the gun, with the tube that goes to it
        let o = HOOK;
        m.b(o.x, o.y - 1.0, o.z + 4.6, 5.0, 6.0, 1.4, k.joint);
        m.horn(&[[o.x, o.y + 1.6, o.z + 4.0], [o.x, o.y + 1.2, o.z + 1.4], [o.x, o.y + 2.6, o.z + 0.6]], &[0.6, 0.5, 0.4], 4, "brushed", W);
        m.horn(&[[o.x + 1.0, o.y - 1.0, o.z + 4.0], [30.0, 40.0, 17.4]], &[1.6, 1.2], 5, k.bone, k.tint);
        m.joint(GUN, o.into(), |m| {
            // (it points down as it hangs: a barrel, a cup on top of it, a handle)
            m.round((o + Vec3::Y * 1.8).into(), (o - Vec3::Y * 3.2).into(), 0.95, 0.75, 6, "brushed", W);
            m.round((o - Vec3::Y * 3.1).into(), (o - Vec3::Y * 4.2).into(), 0.8, 0.35, 6, "brass", W);
            m.horn(&[[o.x, o.y - 0.4, o.z - 0.6], [o.x, o.y - 0.2, o.z - 2.0], [o.x, o.y, o.z - 4.0]], &[0.5, 1.5, 1.6], 5, "tin", W);
            m.taper([o.x, o.y + 1.0, o.z + 0.6], [o.x, o.y + 1.8, o.z + 3.4], [0.9, 1.5], [0.8, 1.3], 0.0, "rubber", RUB);
        });
        // labels on a string, and a pencil that is tied to something
        let o = SPOOL;
        m.round([o.x - 1.6, o.y, o.z], [o.x + 1.6, o.y, o.z], 1.2, 1.2, 6, "rope", W);
        m.bar([o.x, o.y, o.z], [o.x, o.y + 0.6, o.z + 3.4], 0.8, k.joint, W);
    }

    /// One of the four: what it slides along on, a short bone up and a long one down, and what it has in it.
    fn arm(m: &mut M, c: &Coat, i: usize, on: bool) {
        let k = c.k;
        let o = RAIL + Vec3::X * HOME[i];
        let [p, q, r] = JOINT.map(|v| o + v);
        let [a, b, w] = ARM[i];
        m.joint(CAR[i], o.into(), |m| {
            m.taper([o.x, o.y + 2.0, o.z + 0.2], [o.x, o.y - 2.4, o.z - 0.4], [4.6, 3.6], [3.6, 3.0], 0.0, c.shell, c.white);
            m.b(o.x, o.y + 0.9, o.z, 5.4, 1.4, 1.6, c.trim);
            m.round([p.x - 1.9, p.y, p.z], [p.x + 1.9, p.y, p.z], 1.7, 1.7, 6, k.joint, W);
            m.joint(a, p.into(), |m| {
                let d = (q - p).normalize();
                let up = Vec3::X.cross(d);
                m.horn(&[p.into(), (p + d * 3.0).into(), (q - d * 3.0).into(), q.into()], &[1.55, 1.3, 1.0, 1.55], 4, k.bone, k.tint);
                m.taper((p + d * 2.0 + up * 0.9).into(), (q - d * 3.0 + up * 0.8).into(), [2.2, 0.8], [1.4, 0.6], turn_to(d, Vec3::X), c.shell, c.white);
                m.horn(&[(p + Vec3::X * 1.2).into(), (p + d * 8.0 - up * 1.8 + Vec3::X * 0.8).into(), (q + Vec3::X * 0.9).into()], &[0.46], 3, k.hose, RUB);
                m.joint(b, q.into(), |m| {
                    let d = (r - q).normalize();
                    let up = Vec3::X.cross(d);
                    m.round([q.x - 1.5, q.y, q.z], [q.x + 1.5, q.y, q.z], 1.4, 1.4, 6, c.trim, c.gilt);
                    m.horn(&[(q - d * 1.6).into(), (q + d * 2.0).into(), (r - d * 4.0).into(), r.into()], &[0.8, 1.25, 0.72, 1.1], 4, k.bone, k.tint);
                    m.taper((q + d * 2.4 + up * 0.7).into(), (q + d * 15.0 + up * 0.45).into(), [1.8, 0.6], [0.9, 0.5], turn_to(d, Vec3::X), c.shell, c.white);
                    if i == HOT {
                        m.horn(&[(q + Vec3::X * 0.9).into(), (q + d * 9.0 - up * 1.5).into(), (r - d * 2.0 - up * 0.6).into()], &[0.45], 3, "cable_red", W);
                    }
                    m.joint(w, r.into(), |m| match i {
                        GLOVE => glove(m, r),
                        HOLDS => holds(m, c, r),
                        TURNS => turns(m, c, r),
                        _ => hot(m, c, r, on),
                    });
                });
            });
        });
    }
    /// Somebody has noticed that the hand was cold, and has knitted it a glove. It has been darned twice. (The fingers point down as it is drawn, and the palm looks to the front.)
    fn glove(m: &mut M, r: Vec3) {
        let (red, darn) = (hx(0xC8443C), hx(0x8AA0B8));
        let at = |x: f32, y: f32, z: f32| [r.x + x * 1.24, r.y - y * 1.24, r.z + z * 1.24];
        m.round(at(0.0, -1.4, 0.0), at(0.0, 0.8, 0.0), 1.55, 1.85, 7, "cloth_rib", red.scale(0.9));
        m.taper(at(0.0, 0.6, 0.0), at(0.0, 3.6, 0.0), [3.0, 2.1], [4.5, 2.0], 0.0, "knit", red);
        m.taper(at(0.5, 1.9, 0.72), at(0.5, 3.0, 0.72), [1.5, 0.5], [1.5, 0.5], 0.0, "knit", darn);
        for (i, id) in DIGIT.into_iter().enumerate() {
            if i < 4 {
                let x = (i as f32 - 1.5) * 0.92;
                let l = [2.9, 3.4, 3.3, 2.6][i];
                m.joint(id, at(x, 3.4, 0.0), |m| m.horn(&[at(x, 3.0, 0.0), at(x * 1.08, 3.4 + l * 0.5, -0.1), at(x * 1.12, 3.4 + l, -0.45)], &[0.76, 0.72, 0.52], 4, "knit", if i == 1 { red.scale(0.92) } else { red }));
            } else {
                m.joint(id, at(-1.4, 1.4, -0.2), |m| m.horn(&[at(-1.2, 1.2, 0.0), at(-2.3, 2.6, -0.3), at(-2.7, 4.2, -0.6)], &[0.86, 0.8, 0.56], 4, "knit", red.scale(0.96)));
            }
        }
    }
    /// Three fingers of steel, that shut on a thing.
    fn holds(m: &mut M, c: &Coat, r: Vec3) {
        let at = |x: f32, y: f32, z: f32| [r.x + x, r.y - y, r.z + z];
        m.round(at(0.0, -0.6, 0.0), at(0.0, 2.0, 0.0), 1.2, 1.7, 7, c.trim, c.gilt);
        m.horn(&[at(0.0, 1.6, 1.2), at(0.0, 3.6, 2.2), at(0.0, 5.8, 1.7), at(0.0, 7.4, 0.3)], &[0.55, 0.6, 0.45, 0.2], 4, "brushed", W);
        for (i, id) in PINCH.into_iter().enumerate() {
            let q = LR[i];
            m.joint(id, at(q * 1.1, 1.7, -0.6), |m| m.horn(&[at(q * 1.0, 1.5, -0.6), at(q * 2.2, 3.6, -1.1), at(q * 1.8, 5.8, -0.8), at(q * 0.3, 7.4, -0.1)], &[0.55, 0.6, 0.45, 0.2], 4, "brushed", W));
        }
    }
    /// A small motor, and whatever has been put in the chuck of it.
    fn turns(m: &mut M, c: &Coat, r: Vec3) {
        let at = |y: f32| [r.x, r.y - y, r.z];
        m.round(at(-0.8), at(0.6), 1.1, 1.9, 6, c.trim, c.gilt);
        m.round(at(0.6), at(3.6), 1.9, 1.7, 6, "greeble_dark", W);
        m.b(r.x, r.y - 2.6, r.z - 2.0, 1.4, 1.6, 0.6, "hazard");
        m.joint(BIT, at(3.6), |m| {
            m.round(at(3.4), at(5.0), 1.25, 0.8, 6, "steel_dark", W);
            m.round(at(5.0), at(7.8), 0.4, 0.34, 4, "brushed", W);
            m.b(r.x, r.y - 8.6, r.z, 1.1, 0.9, 0.36, "brushed");
        });
    }
    /// And something that is hot at one end.
    fn hot(m: &mut M, c: &Coat, r: Vec3, on: bool) {
        let at = |x: f32, y: f32, z: f32| [r.x + x, r.y - y, r.z + z];
        m.round(at(0.0, -0.8, 0.0), at(0.0, 0.8, 0.0), 1.0, 1.4, 6, c.trim, c.gilt);
        m.horn(&[at(0.0, 0.6, 0.0), at(0.0, 2.0, 0.0), at(0.0, 4.0, 0.0)], &[1.0, 1.35, 0.9], 6, "cork", W);
        m.round(at(0.0, 3.9, 0.0), at(0.0, 6.6, 0.0), 0.62, 0.5, 5, "copper", W);
        m.horn(&[at(0.0, 6.5, 0.0), at(0.0, 8.4, 0.0)], &[0.5, 0.1], 5, if on { "red_hot" } else { "steel_dark" }, W);
        // a reel with what it melts, that hangs beside it
        m.round(at(1.5, 1.0, -0.7), at(1.5, 1.0, 0.7), 1.3, 1.3, 6, "tin", W);
        m.bar(at(1.5, 2.2, 0.0), at(0.7, 7.0, -0.2), 0.26, "tin", W);
    }

    /// What it sees with. It is a lamp as well: a shallow bell on a stalk, with a ring of light in it and a glass in the middle.
    fn eye(m: &mut M, c: &Coat, on: bool) {
        let k = c.k;
        let [p, q, r] = STALK;
        m.round([p.x - 1.7, p.y, p.z], [p.x + 1.7, p.y, p.z], 1.7, 1.7, 6, k.joint, W);
        m.joint(LAMP[0], p.into(), |m| {
            chine(m, 3, 1.3, k.bone, k.tint, |t| p.lerp(q, t), |_| Vec3::Y);
            m.joint(LAMP[1], q.into(), |m| {
                m.round([q.x - 1.4, q.y, q.z], [q.x + 1.4, q.y, q.z], 1.3, 1.3, 6, c.trim, c.gilt);
                chine(m, 2, 1.15, k.bone, k.tint, |t| q.lerp(r, t), |_| Vec3::new(0.0, 0.4, -1.0));
                m.joint(LAMP[2], r.into(), |m| {
                    let at = |y: f32| [r.x, r.y - y, r.z];
                    m.lathe(at(0.0), [0.0, -1.0, 0.0], &[[0.05, -1.4], [2.2, 0.4], [5.5, 2.4], [5.6, 3.2]], 10, c.shell, c.white);
                    m.lathe(at(0.0), [0.0, -1.0, 0.0], &[[5.7, 2.9], [5.7, 3.6], [4.7, 3.5]], 10, c.trim, c.gilt);
                    m.glow = on;
                    m.lathe(at(0.0), [0.0, -1.0, 0.0], &[[4.8, 3.3], [2.2, 2.7]], 10, if on { "lamp_white" } else { "glass_dark" }, if on { c.lamp } else { W });
                    m.glow = false;
                    m.round(at(1.4), at(3.2), 2.4, 2.2, 8, k.joint, W);
                    disc(m, Vec3::from(at(3.26)), Vec3::NEG_Y, 2.0, 8, "lens", W, 0.42);
                    for (i, id) in BLINK.into_iter().enumerate() {
                        let z = LR[i];
                        m.joint(id, [r.x, r.y - 3.4, r.z + z * 2.2], |m| m.taper([r.x, r.y - 3.35, r.z + z * 2.2], [r.x, r.y - 3.7, r.z + z * 2.1], [4.2, 1.5], [3.6, 1.2], 0.0, k.joint, W));
                    }
                });
            });
        });
    }

    // ------------------------------------------------------------------------------------ what it does

    // ---- something is put right
    const SEE: u8 = 1;
    const FEEL: u8 = 2;
    const UNDO: u8 = 3;
    const SOLDER: u8 = 4;
    const DROP: u8 = 5;
    const SHUT: u8 = 6;
    const TRY: u8 = 7;
    const SPARE: u8 = 8;
    const DONE: u8 = 9;
    // ---- one is taken off, and another comes up in the hatch
    const LOOSE: u8 = 10;
    const OFF: u8 = 11;
    const AWAY: u8 = 12;
    const COME: u8 = 13;
    const NEXT: u8 = 14;
    const INTO: u8 = 15;
    const TIGHT: u8 = 16;
    const GREET: u8 = 17;
    // ---- somebody is made
    const TURN: u8 = 18;
    const LAY: u8 = 19;
    const NUDGE: u8 = 20;
    const SHOW: u8 = 21;
    const LIFT: u8 = 22;
    const JOIN: u8 = 23;
    const HOME_IT: u8 = 24;
    const COUNT: u8 = 25;
    // ---- and what is taken off is not lost
    const LAST: u8 = 26;
    const LABEL: u8 = 27;
    const COVER: u8 = 28;
    // ---- another colour
    const SHADE: u8 = 29;
    const ARMS: u8 = 30;
    const SPRAY: u8 = 31;
    const DRY: u8 = 32;
    const SPOT: u8 = 33;
    const UNVEIL: u8 = 34;

    /// `Beat::arg`: which part it is about (`Seat`, three bits); and two things it has to remember of the beats before it: that their left arm lies beside them, and not on
    /// them as it does otherwise; and that a head has been given something to be the head of.
    const BESIDE: u8 = 8;
    const MADE: u8 = 16;
    fn seat(b: &Beat) -> Seat {
        Seat::ALL[((b.arg & 7) as usize).min(5)]
    }

    /// Is it anything that can be worked on here at all: somebody, or a head, or an arm that nobody has on?
    fn of_use(l: &Cargo) -> bool {
        matches!(l.sort, Sort::Body | Sort::Head | Sort::Limb)
    }
    /// Which part it is to be. A head has only the one; and of a part by itself there is only that.
    fn wanted(l: &Cargo) -> Seat {
        let s = Seat::ALL[(l.to as usize).min(5)];
        if l.has(s) { s } else if l.has(Seat::Torso) { Seat::Torso } else { Seat::Head }
    }
    fn mend(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let (s, on) = (wanted(l).i() as u8, l.soul && l.awake);
        let slow = if l.soul { 1.0 } else { 0.7 };
        let mut v = vec![Beat::of(SEE, s, r.range(2.2, 3.0) * slow)];
        for _ in 0..if l.soul { 1 + r.below(2) } else { r.below(2) } {
            v.push(Beat::of(FEEL, s, r.range(2.0, 2.8)));
        }
        v.push(Beat::of(UNDO, s, r.range(3.0, 3.8) * slow));
        let n = 1 + r.below(3);
        let lost = r.chance(0.45).then(|| r.below(n));
        for i in 0..n {
            v.push(Beat::of(SOLDER, s, r.range(2.6, 4.2) * slow));
            if lost == Some(i) {
                v.push(Beat::of(DROP, s, r.range(3.4, 4.4)));
            }
        }
        v.push(Beat::of(SHUT, s, r.range(3.2, 4.0) * slow).does(Does::Mends(wanted(l))).at(0.90));
        if l.soul && (on || r.chance(0.4)) {
            v.push(Beat::of(TRY, s, r.range(3.0, 4.2)));
        }
        if l.soul && r.chance(0.7) {
            v.push(Beat::of(SPARE, s, r.range(3.2, 4.2)));
        }
        v.push(Beat::of(DONE, s, r.range(2.2, 2.8)));
        v
    }
    /// One comes off, if it is on, and another goes on. For a head it is a body that is sent up.
    fn fit(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !matches!(l.sort, Sort::Body | Sort::Head) {
            return vec![];
        }
        let slow = if l.soul { 1.0 } else { 0.72 };
        if !l.has(Seat::Torso) {
            return a_body(l, r);
        }
        // (whoever gets a new trunk gets a new everything; and that is another matter)
        let s = Seat::ALL[(l.to as usize).min(5)];
        let s = if s.arm() || s.leg() { s } else { Seat::LIMBS.into_iter().find(|s| !l.has(*s)).unwrap_or(Seat::LIMBS[r.below(4)]) };
        let (a, w) = (s.i() as u8, s.i() as u8 | if s == Seat::ArmL { BESIDE } else { 0 });
        let mut v = vec![Beat::of(SEE, a, r.range(2.2, 2.8) * slow)];
        if l.has(s) {
            if r.chance(if l.soul { 0.5 } else { 0.25 }) {
                v.push(Beat::of(FEEL, a, r.range(1.8, 2.4)));
            }
            v.push(Beat::of(LOOSE, a, r.range(2.8, 3.6) * slow));
            v.push(Beat::of(OFF, a, r.range(2.2, 2.8) * slow).does(Does::Takes(s, 1)).at(0.44));
            v.push(Beat::of(AWAY, a, r.range(3.4, 4.0) * slow.max(0.85)).does(Does::Gives(1, 1)).at(0.90));
        }
        v.push(Beat::of(COME, a, r.range(3.8, 4.6) * slow.max(0.85)).does(Does::Fetches(s, 2)).at(0.05));
        if r.chance(if l.soul { 0.65 } else { 0.3 }) {
            v.push(Beat::of(NEXT, a, r.range(2.4, 3.2)));
        }
        v.push(Beat::of(INTO, w, r.range(2.4, 3.0) * slow).does(Does::Fits(s, 2)).at(0.62));
        for _ in 0..1 + r.below(2) {
            v.push(Beat::of(TIGHT, w, r.range(2.4, 3.2) * slow));
        }
        if l.soul {
            v.push(Beat::of(GREET, w, r.range(3.2, 4.4)));
        }
        v.push(Beat::of(DONE, w, r.range(2.2, 2.8)));
        v
    }
    /// Only a head, and it gets a body: that, and no more.
    fn a_body(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        let slow = if l.soul { 1.0 } else { 0.75 };
        let t = Seat::Torso.i() as u8;
        let mut v = vec![Beat::of(TURN, t, r.range(3.0, 3.8) * slow)];
        v.push(Beat::of(LAY, t, r.range(4.6, 5.4) * slow.max(0.85)).does(Does::Fetches(Seat::Torso, 1)).at(0.05));
        if l.soul && r.chance(0.6) {
            v.push(Beat::of(NUDGE, t, r.range(2.0, 2.8)));
        }
        if l.soul && l.awake && r.chance(0.8) {
            v.push(Beat::of(SHOW, t, r.range(3.0, 4.0)));
        }
        v.push(Beat::of(LIFT, t, r.range(3.8, 4.6) * slow));
        v.push(Beat::of(JOIN, t | MADE, r.range(3.0, 3.6) * slow).does(Does::Fits(Seat::Torso, 1)).at(0.55));
        for _ in 0..1 + r.below(2) {
            v.push(Beat::of(TIGHT, t | MADE, r.range(2.4, 3.0) * slow));
        }
        v.push(Beat::of(DONE, t | MADE, r.range(2.2, 2.8)));
        v
    }
    /// A head stands in the collar and looks on. What it is going to be is sent up piece by piece, and laid out before it, each where it goes, like knives and forks; and only
    /// when all of it lies there straight is it put together.
    fn make(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !matches!(l.sort, Sort::Body | Sort::Head) || !l.has(Seat::Head) {
            return vec![];
        }
        let slow = if l.soul { 1.0 } else { 0.8 };
        let mut left: Vec<Seat> = Seat::LIMBS.into_iter().filter(|s| !l.has(*s)).collect();
        // (left and right by turns, or arms before legs, or whatever comes up first)
        match r.below(3) {
            0 => left.sort_by_key(|s| (s.side() > 0.0, s.leg())),
            1 => left.reverse(),
            _ => for i in (1..left.len()).rev() { left.swap(i, r.below(i + 1)) },
        }
        let mut v = vec![];
        if l.has(Seat::Torso) {
            // it has been begun. Whatever is still missing, one after another; and when nothing is, everything is gone over once more
            v.push(Beat::of(SEE, left.first().map_or(1, |s| s.i() as u8), r.range(2.2, 2.8)));
            let mut by = 0;
            for s in &left {
                by |= if *s == Seat::ArmL { BESIDE } else { 0 };
                let a = s.i() as u8 | by;
                v.push(Beat::of(COME, a, r.range(3.6, 4.2)).does(Does::Fetches(*s, 2)).at(0.05));
                v.push(Beat::of(INTO, a, r.range(2.2, 2.8)).does(Does::Fits(*s, 2)).at(0.62));
                v.push(Beat::of(TIGHT, a, r.range(2.2, 2.8)));
            }
            if left.is_empty() {
                for s in l.limbs().collect::<Vec<_>>() {
                    if r.chance(0.6) {
                        v.push(Beat::of(FEEL, s.i() as u8, r.range(1.8, 2.4)));
                    }
                }
            }
            v.push(Beat::of(COUNT, by | r.below(4) as u8 + 2, r.range(3.6, 4.6)));
            v.push(Beat::of(DONE, 1, r.range(2.2, 2.8)));
            return v;
        }
        let t = Seat::Torso.i() as u8;
        v.push(Beat::of(TURN, t, r.range(3.0, 3.8) * slow));
        // (the trunk first, or the trunk last, when there is a hole for it in the middle of everything else)
        let first = r.chance(0.6);
        let order: Vec<Seat> = if first { [Seat::Torso].into_iter().chain(left.iter().copied()).collect() } else { left.iter().copied().chain([Seat::Torso]).collect() };
        for s in &order {
            v.push(Beat::of(LAY, s.i() as u8, r.range(3.6, 4.4) * slow.max(0.9)).does(Does::Fetches(*s, s.i() as u8)).at(0.05));
        }
        for _ in 0..1 + r.below(2) {
            v.push(Beat::of(NUDGE, order[r.below(order.len())].i() as u8, r.range(2.0, 2.8)));
        }
        if l.soul && l.awake {
            v.push(Beat::of(SHOW, t, r.range(4.0, 5.4)));
        }
        v.push(Beat::of(LIFT, t, r.range(3.8, 4.8) * slow));
        v.push(Beat::of(JOIN, t | MADE, r.range(3.0, 3.6) * slow).does(Does::Fits(Seat::Torso, 1)).at(0.55));
        for s in &left {
            v.push(Beat::of(HOME_IT, s.i() as u8 | MADE | BESIDE, r.range(2.1, 2.7) * slow).does(Does::Fits(*s, s.i() as u8)).at(0.50));
        }
        if l.soul {
            v.push(Beat::of(COUNT, MADE | BESIDE | r.below(4) as u8 + 2, r.range(3.6, 4.6)));
        }
        v.push(Beat::of(DONE, t | MADE, r.range(2.2, 2.8)));
        v
    }
    /// The one that is asked for; or, if nobody says which, all of them. Every one of them gets a label, so that it can be put back; and over what is left goes a lid of
    /// cloth, with a bow.
    fn take_off(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if l.sort != Sort::Body || !l.has(Seat::Torso) || l.limbs().next().is_none() {
            return vec![];
        }
        let slow = if l.soul { 1.0 } else { 0.7 };
        let one = Seat::ALL[(l.to as usize).min(5)];
        let mut which: Vec<Seat> = if (one.arm() || one.leg()) && l.has(one) { vec![one] } else { l.limbs().collect() };
        for i in (1..which.len()).rev() {
            which.swap(i, r.below(i + 1));
        }
        let mut v = vec![Beat::of(SEE, which[0].i() as u8, r.range(2.2, 2.8) * slow)];
        for s in &which {
            let a = s.i() as u8;
            if l.soul && l.awake && r.chance(0.8) {
                v.push(Beat::of(LAST, a, r.range(2.6, 4.0)));
            }
            v.push(Beat::of(LOOSE, a, r.range(2.6, 3.4) * slow));
            v.push(Beat::of(OFF, a, r.range(2.2, 2.8) * slow).does(Does::Takes(*s, 1)).at(0.44));
            if l.soul || r.chance(0.3) {
                v.push(Beat::of(LABEL, a, r.range(3.0, 3.8)));
            }
            v.push(Beat::of(AWAY, a, r.range(3.2, 3.8) * slow.max(0.85)).does(Does::Gives(1, 1)).at(0.90));
            v.push(Beat::of(COVER, a, r.range(3.0, 3.8) * slow.max(0.85)));
        }
        v.push(Beat::of(DONE, 1, r.range(2.2, 2.8)));
        v
    }
    /// By hand, for that is how one gets into the corners. One of them holds the gun. One of them holds its hand over their eyes.
    fn spray(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let (s, slow) = (wanted(l).i() as u8, if l.soul { 1.0 } else { 0.75 });
        let mut v = vec![Beat::of(SEE, s, r.range(2.0, 2.6) * slow)];
        if l.soul {
            v.push(Beat::of(SHADE, s, r.range(1.8, 2.4)));
        }
        v.push(Beat::of(ARMS, s, r.range(2.4, 3.2)));
        let n = 2 + r.below(2);
        for i in 0..n {
            let b = Beat::of(SPRAY, s, r.range(2.8, 3.8) * slow);
            v.push(if i + 1 == n { b.does(Does::Paints).at(0.80) } else { b });
            if i + 1 < n && r.chance(0.5) {
                v.push(Beat::of(DRY, s, r.range(1.8, 2.6)));
            }
        }
        v.push(Beat::of(DRY, s, r.range(2.4, 3.4) * slow));
        if l.soul && r.chance(0.7) {
            v.push(Beat::of(SPOT, s, r.range(2.6, 3.4)));
        }
        if l.soul {
            v.push(Beat::of(UNVEIL, s, r.range(1.8, 2.4)));
        }
        v.push(Beat::of(DONE, s, r.range(2.2, 2.8)));
        v
    }
    pub(super) const WAYS: &[Way] = &[
        Way { calls: "mend", says: "It taps until it hears it, opens them there, and puts it right. There is a screw left over nearly every time.", plan: mend },
        Way { calls: "fit", says: "The old one down, the new one up. It shakes hands with it when it is on.", plan: fit },
        Way { calls: "make", says: "Out of a head, and what is sent up for it. Everything is laid out first, so that the head can see what it is going to be.", plan: make },
        Way { calls: "take off", says: "One of them, or all. Each gets a label with a string, and the place where it was gets a cover.", plan: take_off },
        Way { calls: "spray by hand", says: "Another colour, for one part of them. It holds its hand over their eyes meanwhile.", plan: spray },
    ];
    pub(super) fn feels(b: &Beat) -> Touch {
        let s = seat(b);
        match b.what {
            SEE => Touch::Taken,
            FEEL | SPARE | NUDGE => Touch::Looked,
            UNDO => Touch::Opened,
            SOLDER => Touch::Burnt,
            DROP | ARMS | COME => Touch::Waits,
            SHUT | TIGHT => Touch::Mended,
            TRY | LAST | COUNT | SHADE => Touch::Held,
            LOOSE => Touch::Cut(s),
            OFF => Touch::Torn(s),
            LABEL | NEXT | LAY | SHOW => Touch::Shown(s),
            INTO | JOIN | HOME_IT | GREET => Touch::Fitted(s),
            LIFT => Touch::Carried,
            SPRAY | SPOT => Touch::Painted,
            DONE | UNVEIL => Touch::LetGo,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------------------------------ whoever is on it

    /// What it goes by. Nobody can say of a head how long its arms are going to be, so it takes them as they mostly are.
    fn usual(l: &Cargo) -> Cargo {
        if l.hip[1] > 8.0 && l.arm > 3.0 { *l } else { Cargo { half: Vec3::new(9.0, 21.0, 4.8), shoulder: [6.7, 3.2], hip: [2.9, 17.6], arm: 15.6, leg: 21.6, ..*l } }
    }
    /// Whoever has a trunk lies, with the crown to the left of whoever stands before it, the way everybody lies on a bench.
    fn lies(l: &Cargo) -> bool {
        l.has(Seat::Torso)
    }
    fn neck(l: &Cargo) -> Vec3 {
        Vec3::new(4.4 - 0.945 * l.hip[1], 29.4 + 0.35 * l.half.z, 0.0)
    }
    fn laid() -> Quat {
        both(Vec3::Y, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y)
    }
    /// From how they have it themselves to how it lies here.
    fn on(l: &Cargo, v: Vec3) -> Vec3 {
        neck(l) + laid() * v
    }
    /// Where a wrist or an ankle of theirs is when nobody has it, as they have it themselves. The left hand they have on their stomach, or beside them.
    fn wrist(l: &Cargo, s: Seat, beside: f32) -> Vec3 {
        let q = s.side();
        if s.leg() {
            return Vec3::new(q * (l.hip[0] + 1.3), -(l.hip[1] + l.leg) + 0.4, 0.2);
        }
        let by = Vec3::new(q * (l.shoulder[0] + 2.0), -(l.shoulder[1] + 0.90 * l.arm), 1.4);
        if s == Seat::ArmL { Vec3::new(-1.6, -0.52 * l.hip[1], -0.86 * l.half.z).lerp(by, beside) } else { by }
    }
    /// The middle of a part when it is where it belongs, and how it is turned.
    fn placed(l: &Cargo, s: Seat) -> (Vec3, Quat) {
        if s == Seat::Torso {
            return (on(l, Vec3::NEG_Y * 10.4), laid());
        }
        let way = (wrist(l, s, 1.0) - l.socket(s)).normalize_or(Vec3::NEG_Y);
        let long = if s.arm() { l.arm * 0.50 } else { l.leg * 0.5 + 0.8 };
        (on(l, l.socket(s) + way * long), laid() * Quat::from_rotation_arc(Vec3::NEG_Y, way))
    }
    /// Where there is something to be done about it: on the outside of it, which way out is there, and which way the part goes on.
    fn site(l: &Cargo, s: Seat) -> [Vec3; 3] {
        let q = s.side();
        if l.sort == Sort::Limb {
            return [Vec3::new(1.0, TOP + 2.0 * l.half.x + 0.2, 0.0), Vec3::Y, Vec3::X];
        }
        if !lies(l) {
            // the temple that is turned to the work
            let [h, w] = l.head;
            return [HOLLOW + Vec3::new(w * 0.5 + 0.2, h * 0.62, 0.6), Vec3::new(0.92, 0.36, -0.10).normalize(), Vec3::new(-0.1, 0.0, -1.0)];
        }
        let turn = laid();
        let (at, out, way) = match s {
            Seat::Head => (Vec3::new(-0.40 * l.head[1], 0.66 * l.head[0], -0.40 * l.head[1]), Vec3::new(-0.55, 0.15, -0.8), Vec3::NEG_Y),
            Seat::Torso => (Vec3::new(1.6, -0.36 * l.hip[1], -l.half.z + 0.3), Vec3::NEG_Z, Vec3::NEG_Y),
            _ => {
                let (a, b) = (l.socket(s), wrist(l, s, if s == Seat::ArmL { 0.0 } else { 1.0 }));
                let r = if s.arm() { 1.9 } else { 2.6 };
                (a.lerp(b, if s.arm() { 0.30 } else { 0.40 }) + Vec3::NEG_Z * r + Vec3::X * q * 0.3, Vec3::new(q * 0.25, 0.0, -1.0), (b - a).normalize_or(Vec3::NEG_Y))
            }
        };
        [on(l, at), (turn * out).normalize(), turn * way]
    }
    /// Where a part begins: the joint of it, and which way it goes from there when it lies beside them.
    fn root(l: &Cargo, s: Seat) -> (Vec3, Vec3) {
        (on(l, l.socket(s)), (placed(l, s).1 * Vec3::NEG_Y).normalize_or(Vec3::X))
    }

    // ------------------------------------------------------------------------------------ what they do with their hands

    /// One of the four: where the end of what it has in it is, how it is turned (as it is drawn it points down, and its palm is to the front), and how far it is shut.
    #[derive(Clone, Copy)]
    struct Tip {
        at: Vec3,
        turn: Quat,
        shut: f32,
    }
    impl Tip {
        fn of(at: Vec3, way: Vec3, palm: Vec3, shut: f32) -> Tip {
            Tip { at, turn: both(Vec3::NEG_Y, Vec3::NEG_Z, way, palm), shut }
        }
        /// Straight down on it, or as straight as it says.
        fn onto(at: Vec3, way: Vec3, shut: f32) -> Tip {
            Tip::of(at, way, Vec3::new(0.0, -0.2, -1.0), shut)
        }
        fn to(self, o: Tip, k: f32) -> Tip {
            Tip { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k).normalize(), shut: self.shut + (o.shut - self.shut) * k }
        }
        /// The same by a way that is not straight: so far aside in the middle of it.
        fn by(self, o: Tip, k: f32, out: Vec3) -> Tip {
            let a = self.to(o, k);
            Tip { at: a.at + out * hump(k), ..a }
        }
        fn up(self, by: Vec3) -> Tip {
            Tip { at: self.at + by, ..self }
        }
        fn shut(self, shut: f32) -> Tip {
            Tip { shut, ..self }
        }
    }
    /// How near whoever looks on has come: 0 is far away .. 1 at the edge of it.
    fn near(c: &Cue) -> f32 {
        c.eye.map_or(0.0, |e| 1.0 - ease(((Vec3::new(e.x, 0.0, e.z).length() - 62.0) / 60.0).clamp(0.0, 1.0)))
    }
    /// Is there somebody in there who would notice?
    fn cares(l: &Cargo) -> bool {
        l.soul && l.awake
    }

    /// Its own clock goes at less than half its pace when it has nothing to do. That is no pace to breathe at.
    fn lively(c: &Cue) -> Cue {
        Cue { t: c.t * if c.is(IDLE) { 2.3 } else { 1.0 }, ..*c }
    }

    /// Where they are when nothing is going on.
    fn rest(c: &Cue, l: Option<&Cargo>, i: usize) -> Tip {
        let sway = |hz: f32, late: f32| c.sway(hz, late + 0.21 * i as f32);
        // (over whoever lies there, and not on them)
        let high = if l.is_some_and(lies) { 2.4 } else { -3.0 };
        let drawn = RAIL + Vec3::X * HOME[i] + JOINT[2] - Vec3::Y * LONG[i];
        let free = Tip::onto(drawn + Vec3::new(1.4 * sway(0.11, 0.0), high + 1.2 * sway(0.17, 0.3), 1.0 + 0.9 * sway(0.09, 0.6)), Vec3::new(0.06 * sway(0.13, 0.0), -1.0, 0.05 * sway(0.10, 0.4)), 0.35 + 0.2 * sway(0.2, 0.5));
        match (i, l) {
            (GLOVE, None) => {
                // it lies there open. If somebody comes near it turns over, and pats the leather, and opens again
                let at = Vec3::new(-3.4, TOP + 1.0, -3.0);
                let open = Tip::of(at, Vec3::new(-0.26, 0.06, -1.0), Vec3::new(0.1, 1.0, 0.1), 0.24 + 0.08 * c.sway(0.13, 0.0));
                let u = (c.t / 5.6).fract();
                let on = |a: f32, b: f32, p: f32, q: f32| ease(((u - a) / (b - a)).clamp(0.0, 1.0)) * (1.0 - ease(((u - p) / (q - p)).clamp(0.0, 1.0)));
                let over = on(0.06, 0.20, 0.56, 0.70) * near(c);
                let pat = (0..3).map(|n| hump((u - 0.22 - 0.115 * n as f32) / 0.105)).sum::<f32>() * near(c);
                let down = Tip::of(at + Vec3::Y * (0.5 + 3.6 * pat), Vec3::new(-0.3, -0.10, -1.0), Vec3::new(0.0, -1.0, 0.1), 0.06);
                let call = 0.7 * (hump((u - 0.74) / 0.10) + hump((u - 0.86) / 0.10)) * near(c);
                open.shut(open.shut + call).by(down, over, Vec3::Y * 4.6)
            }
            (GLOVE, Some(l)) => comfort(c, l),
            // the one with three fingers sees whether everything is there, and puts it straight
            (HOLDS, None) => {
                let u = (c.t / 7.0).fract();
                let on = |a: f32, b: f32, p: f32, q: f32| ease(((u - a) / (b - a)).clamp(0.0, 1.0)) * (1.0 - ease(((u - p) / (q - p)).clamp(0.0, 1.0)));
                let dish = Tip::onto(DISH + Vec3::Y * (0.6 + 4.0 * hump((u - 0.42) / 0.36)), Vec3::new(-0.35, -1.0, 0.45), on(0.36, 0.40, 0.78, 0.82).max(0.15));
                free.by(dish, on(0.10, 0.34, 0.86, 1.0), Vec3::new(0.0, 6.0, -5.0))
            }
            _ => free,
        }
    }
    /// What the one with the glove is for. Whoever lies there and is awake has their hand held, and it is stroked with the thumb; a head has nothing one could hold, and
    /// is touched on the cheek with the backs of the fingers. Beside a head that is asleep it lies open, for when they wake; whoever lies
    /// there asleep has it on their brow. And if there is nobody in there it does nothing.
    fn comfort(c: &Cue, l: &Cargo) -> Tip {
        let tight = 0.5 * l.fear + 0.4 * c.voice.min(1.0);
        if !l.soul || l.sort == Sort::Limb {
            return Tip::onto(RAIL + Vec3::X * HOME[GLOVE] + JOINT[2] + Vec3::new(0.0, -1.0 + 0.6 * c.sway(0.14, 0.0), 1.0), Vec3::NEG_Y, 0.3);
        }
        if !lies(l) {
            if turned_round(c) > 0.0 && !c.is(TURN) {
                return beside_head(c, l);
            }
            let [h, w] = l.head;
            let slow = c.sway(0.16, 0.0);
            // (beside the jaw, clear of the face; and when they are frightened it strokes)
            let at = HOLLOW + Vec3::new(w * 0.5 + 1.7, h * (0.34 + 0.14 * slow * (0.2 + l.fear)), -0.6);
            return if l.awake { Tip::of(at, Vec3::new(-0.26, -0.72, -0.62), Vec3::new(1.0, -0.1, -0.2), 0.42 + 0.1 * slow) } else { Tip::of(HOLLOW + Vec3::new(w * 0.5 + 4.6, 0.6 + 0.2 * slow, -3.0), Vec3::new(-1.0, 0.06, -0.1), Vec3::new(-0.05, 1.0, 0.1), 0.30) };
        }
        if !l.awake {
            let [h, w] = l.head;
            return Tip::of(on(l, Vec3::new(0.3, h * 0.80, -w * 0.5 - 2.8 - 0.2 * c.sway(0.15, 0.0))), Vec3::new(0.2, -0.06, -1.0), Vec3::new(0.0, -1.0, 0.06), 0.14);
        }
        // (when there is no hand there, or it is that which is being seen to, it lies on their shoulder)
        let (at, _) = root(l, Seat::ArmL);
        let there = Tip::of(at + Vec3::new(1.0, 4.0, 2.2), Vec3::new(0.1, -0.5, -0.9), Vec3::new(0.0, -0.9, -0.4), 0.3 + 0.06 * c.sway(0.4, 0.0));
        there.by(clasped(on(l, wrist(l, Seat::ArmL, 0.0)), 0.55 + 0.35 * tight, c.sway(0.4, 0.0)), has_their_hand(c, l), Vec3::Y * 4.0)
    }
    /// Has it?
    fn has_their_hand(c: &Cue, l: &Cargo) -> f32 {
        let left = seat(&c.beat) == Seat::ArmL;
        match c.beat.what {
            _ if !l.has(Seat::ArmL) => 0.0,
            LOOSE if left => 1.0 - c.from(0.0, 0.2),
            OFF | LABEL | AWAY | COVER | COME | NEXT | INTO | TIGHT if left => 0.0,
            GREET if left => c.from(0.80, 1.0),
            JOIN | HOME_IT => 0.0,
            TIGHT if c.beat.arg & MADE > 0 => 0.0,
            COUNT => c.from(0.80, 1.0),
            _ => 1.0,
        }
    }
    /// Over a hand of theirs, from the back, the fingers round it.
    fn clasped(wrist: Vec3, shut: f32, thumb: f32) -> Tip {
        Tip::of(wrist + Vec3::new(1.4 + 0.3 * thumb, 3.3, 2.0), Vec3::new(0.16, -0.36, -0.9), Vec3::new(0.0, -0.9, -0.36), 0.8 * shut)
    }
    /// Over the place where there is work, each in its own corner, waiting until the others have done.
    fn waits(c: &Cue, l: &Cargo, s: Seat, i: usize) -> Tip {
        let [at, out, along] = site(l, s);
        let up = (out + Vec3::Y).normalize();
        let n = [0.0, -1.0, 0.0, 1.0][i];
        // (as high as the highest of them, for there is another side to everybody)
        let at = if lies(l) { at.with_y(at.y.max(neck(l).y + l.half.z - 1.4)) } else { at };
        let at = at + up * (6.6 + 1.2 * (n + 1.0)) + along * n * 7.5 + Vec3::new(0.0, 0.7 * c.sway(0.31, 0.2 * i as f32), -3.0);
        // (and none of them over a face, unless it is that which is being seen to)
        let at = if lies(l) && s != Seat::Head { at.with_x(at.x.max(neck(l).x + 4.0 + 3.4 * i as f32)) } else { at };
        // (and in front of the rail they hang from, or they would have to fold up to get past their own shoulders)
        Tip::onto(at.with_z(at.z.min(-3.0)), -up + along * n * -0.25, 0.4)
    }

    /// The middle of whatever one of them carries, and how that is turned. From where it comes up to where it goes.
    #[derive(Clone, Copy)]
    struct Part {
        mid: Vec3,
        turn: Quat,
    }
    impl Part {
        fn to(self, o: Part, k: f32) -> Part {
            Part { mid: self.mid.lerp(o.mid, k), turn: self.turn.slerp(o.turn, k).normalize() }
        }
        fn by(self, o: Part, k: f32, out: Vec3) -> Part {
            let a = self.to(o, k);
            Part { mid: a.mid + out * hump(k), ..a }
        }
        /// How it is taken hold of: at the back of it, that is the side that is up when it lies the wrong way round, or behind when it hangs; and so far from the middle of it.
        fn held(&self, s: Seat, shut: f32) -> Tip {
            let r = if s == Seat::Torso { 4.2 } else if s.leg() { 2.6 } else { 1.8 };
            let up = self.turn * Vec3::NEG_Z;
            let from = (up * 0.8 + Vec3::Y * 0.6).normalize_or(Vec3::Y);
            Tip::of(self.mid + from * r, -from, self.turn * Vec3::NEG_Y, shut)
        }
    }
    /// Hanging in the hatch; where it is when it is where it belongs; so far from there, laid out; over them, for everybody to see; and next to the other one.
    fn hangs(s: Seat) -> Part {
        Part { mid: NICHE - Vec3::Y * if s == Seat::Torso { 1.0 } else if s.leg() { 0.6 } else { 0.0 }, turn: Quat::IDENTITY }
    }
    fn belongs(l: &Cargo, s: Seat) -> Part {
        let (mid, turn) = placed(l, s);
        Part { mid, turn }
    }
    fn laid_out(l: &Cargo, s: Seat) -> Part {
        let p = belongs(l, s);
        let by = match s { Seat::Torso => Vec3::X * 4.4, s if s.arm() => Vec3::new(5.4, 0.0, s.side() * 1.8), _ => Vec3::new(8.4, 0.0, s.side() * 1.2) };
        Part { mid: p.mid + by, ..p }
    }
    fn shown(l: &Cargo, s: Seat) -> Part {
        let p = belongs(l, s);
        Part { mid: Vec3::new(p.mid.x * 0.5 + 3.0, 47.0, -9.0 + 2.0 * s.side()), turn: p.turn }
    }
    /// What is in the hand of the one with the three fingers, or in the hatch, or lies there; for each part that has come off them, or is to go on.
    fn part(c: &Cue, l: &Cargo, s: Seat) -> Part {
        let home = belongs(l, s);
        let (out, along) = (Vec3::new(0.0, 0.5, s.side()).normalize(), root(l, s).1);
        let off = Part { mid: home.mid + along * 7.0 + out * 2.0 + Vec3::Y * 6.0, ..home };
        let seen = shown(l, s);
        let mine = seat(&c.beat) == s;
        match c.beat.what {
            OFF if mine => { let k = ease(((c.k - c.beat.when) / 0.5).clamp(0.0, 1.0)); home.to(Part { mid: home.mid + along * 7.0, ..home }, ease((k * 2.0).min(1.0))).to(off, ease((k * 2.0 - 1.0).clamp(0.0, 1.0))) }
            LABEL if mine => { let k = c.from(0.0, 0.22); off.to(seen, k) }
            AWAY if mine => {
                let from = if c.was.what == LABEL || c.was.what == AWAY && c.k > 0.2 { seen } else { off };
                from.by(hangs(s), c.from(0.10, 0.56), Vec3::new(0.0, 6.0, -5.0))
            }
            COME if mine => hangs(s).by(seen, c.from(0.44, 0.96), Vec3::new(0.0, 2.0, -6.0)),
            NEXT if mine => {
                // beside the other one, if they have it: is it as long?
                let q = match s { Seat::ArmL => Seat::ArmR, Seat::ArmR => Seat::ArmL, Seat::LegL => Seat::LegR, _ => Seat::LegL };
                let o = belongs(l, q);
                let by = Part { mid: o.mid + Vec3::new(0.6 * (c.k * 9.0).sin(), 7.4, 0.0), ..o };
                seen.to(by, c.over(0.06, 0.34, 0.70, 0.96))
            }
            INTO if mine => {
                let near = Part { mid: home.mid + along * 6.0 + Vec3::Y * 2.0, ..home };
                seen.by(near, c.from(0.0, 0.40), out * 5.0 + Vec3::Y * 3.0).to(home, slam(c.from(0.42, c.beat.when)))
            }
            LAY if mine => {
                let there = laid_out(l, s);
                let high = Part { mid: there.mid + Vec3::Y * 9.0, ..there };
                hangs(s).by(high, c.from(0.36, 0.72), Vec3::new(0.0, 4.0, -7.0)).to(there, thud(c.from(0.72, 0.84)))
            }
            NUDGE if mine => { let p = laid_out(l, s); let k = c.over(0.34, 0.44, 0.60, 0.70); Part { mid: p.mid + Vec3::new(0.0, 0.0, 0.9 * k), turn: Quat::from_rotation_y(0.07 * k) * p.turn } }
            JOIN if mine => laid_out(l, s).to(home, slam(c.from(0.24, c.beat.when))),
            HOME_IT if mine => laid_out(l, s).to(home, slam(c.from(0.20, c.beat.when))),
            _ if matches!(c.beat.what, LAY | NUDGE | SHOW | LIFT | JOIN | HOME_IT) => laid_out(l, s),
            _ => home,
        }
    }

    /// What each of the four does, and where the eye is, and what it looks at.
    struct Doing {
        tip: [Tip; 4],
        from: Vec3,
        onto: Vec3,
    }
    fn doing(c: &Cue, l: &Cargo) -> Doing {
        let s = seat(&c.beat);
        let [at, out, along] = site(l, s);
        let away = |i: usize| rest(c, Some(l), i);
        let wait = |i: usize| waits(c, l, s, i);
        let calm = comfort(c, l);
        let face = if lies(l) { on(l, Vec3::new(0.0, l.head[0] * 0.5, -l.head[1] * 0.5)) } else { HOLLOW + Vec3::new(0.0, l.head[0] * 0.5, -l.head[1] * 0.5) };
        let (idle_from, idle_onto) = looks(c, Some(l));
        // (over the work, from the front, as high as it needs to be for the others to get at it)
        let close = |p: Vec3| Vec3::new((p.x * 0.72).clamp(-15.0, 15.0), 58.0 + 0.8 * c.sway(0.1, 0.0), -12.0);
        let mut d = Doing { tip: [calm, wait(HOLDS), wait(TURNS), wait(HOT)], from: close(at), onto: at };
        let up = (out + Vec3::Y * 0.5).normalize();
        let p = part(c, l, s);
        let (joint, way) = root(l, s);
        // (every now and then, in the middle of it, up at the face)
        let glance = |d: &mut Doing, k: f32| d.onto = d.onto.lerp(face, k);
        match c.beat.what {
            SEE => {
                for i in 0..4 {
                    let k = c.from(0.06 + 0.12 * ((i * 3 + 1) % 4) as f32, 0.60 + 0.12 * ((i * 3 + 1) % 4) as f32);
                    d.tip[i] = away(i).by(d.tip[i], k, Vec3::Y);
                }
                let k = c.from(0.0, 0.5);
                (d.from, d.onto) = (idle_from.lerp(d.from, k), idle_onto.lerp(face, c.from(0.0, 0.3)).lerp(at, c.from(0.5, 0.8)));
            }
            FEEL => {
                // along it, tap by tap, and it listens; and there it is
                let n = (c.k * 6.0).min(4.99);
                let (i, k) = (n.floor(), n.fract());
                let to = |i: f32| at + along * [-7.0, -3.4, 3.6, 6.8, 0.0][(i as usize).min(4)] * if lies(l) { 1.0 } else { 0.4 };
                let q = to(i).lerp(to((i + 1.0).min(4.0)), ease(((k - 0.5) / 0.5).clamp(0.0, 1.0)));
                let tap = |k: f32| 3.0 - 2.9 * hump((k / 0.42).min(1.0));
                let t = Tip::onto(q + up * tap(k), -up, 1.0);
                d.tip[HOLDS] = wait(HOLDS).to(t, c.from(0.0, 0.10)).to(wait(HOLDS), c.from(0.88, 1.0));
                d.onto = q;
            }
            UNDO | SHUT => {
                let undo = c.is(UNDO);
                // the screws first, and then the lid; or the other way round
                let k = if undo { c.k } else { 1.0 - c.k };
                let u = Cue { k, ..*c };
                let side = u.from(0.36, 0.44);
                let bite = u.over(0.06, 0.16, 0.30, 0.36) + u.over(0.42, 0.48, 0.60, 0.66);
                let spot = at + along * (-1.9 + 3.8 * side) + up * (6.0 - 5.6 * bite.min(1.0));
                d.tip[TURNS] = wait(TURNS).to(Tip::onto(spot, -up, 0.0), u.over(0.0, 0.10, 0.68, 0.84));
                let lid = lifted(l, s, u.from(0.70, 1.0));
                let grab = Tip::onto(lid.0 + up * 0.9, -up, 0.85);
                d.tip[HOLDS] = wait(HOLDS).to(grab, u.from(0.52, 0.66));
                glance(&mut d, c.over(0.30, 0.36, 0.42, 0.48) * cares(l) as u8 as f32);
            }
            SOLDER => {
                let dab = dabs(c);
                let q = at + along * 1.2 * (c.since() * 0.9 + c.die(3) * 5.0).sin() + Vec3::Z * 0.5 * (c.since() * 1.3).cos();
                d.tip[HOT] = wait(HOT).to(Tip::onto(q + up * (3.6 - 3.7 * dab), (-up + along * -0.45).normalize(), 0.0), c.over(0.0, 0.14, 0.88, 1.0));
                let lid = lifted(l, s, 1.0);
                d.tip[HOLDS] = Tip::onto(lid.0 + up * 0.9, -up, 0.85);
                d.from += Vec3::new(0.0, -3.5, 1.0) * c.over(0.0, 0.2, 0.8, 1.0);
                glance(&mut d, c.over(0.46, 0.52, 0.60, 0.66) * c.die(5).round() * cares(l) as u8 as f32);
            }
            DROP => {
                let q = dropped(c, l);
                let lid = lifted(l, s, 1.0);
                d.tip[HOLDS] = Tip::onto(lid.0 + up * 0.9, -up, 0.85);
                // everything stops
                let get = Tip::onto(q + Vec3::Y * 1.2, Vec3::new(0.0, -1.0, 0.1), 0.0);
                d.tip[TURNS] = wait(TURNS).to(get.up(Vec3::Y * 7.0), c.from(0.52, 0.66)).to(get, c.from(0.66, 0.72)).to(wait(TURNS), c.from(0.80, 1.0));
                d.onto = if c.k < 0.5 { at.lerp(q, c.from(0.10, 0.16)) + Vec3::new(7.0 * (c.from(0.2, 0.34) - 1.6 * c.from(0.36, 0.48)), 0.0, 3.0) * (1.0 - c.from(0.46, 0.50)) } else { q };
                glance(&mut d, c.over(0.74, 0.80, 0.90, 0.98) * cares(l) as u8 as f32);
            }
            TRY | GREET if s.arm() => {
                // it takes the hand of that arm, and shakes it, and lets each finger go by itself
                let h = tried(c, l, s);
                d.tip[GLOVE] = calm.by(clasped(h, 0.8, 0.0), c.over(0.0, 0.20, 0.84, 1.0), Vec3::new(0.0, 5.0, -3.0));
                (d.from, d.onto) = (close(h), h.lerp(face, c.over(0.36, 0.5, 0.7, 0.8)));
            }
            TRY | GREET if s.leg() => {
                // a tap below the knee, and one sees whether anything happens
                let knee = on(l, l.socket(s).lerp(wrist(l, s, 0.0), 0.52)) + Vec3::Y * 2.8;
                let hit = |k: f32| hump((c.k - k) / 0.08 + 0.5);
                let t = Tip::onto(knee + Vec3::Y * (4.6 - 4.4 * (hit(0.30) + hit(0.56))), Vec3::NEG_Y, 1.0);
                d.tip[HOLDS] = wait(HOLDS).to(t, c.over(0.0, 0.2, 0.74, 0.96));
                (d.from, d.onto) = (close(knee), tried(c, l, s).lerp(knee, 0.5));
            }
            TRY | GREET => {
                // to a head, or to whoever has only that to look with: a finger, and does it follow
                let q = face + if lies(l) { Vec3::new(4.0 * (c.k * TAU).sin(), 9.0, 0.0) } else { Vec3::new(5.0 * (c.k * TAU).sin(), 1.0, -8.0) };
                let t = Tip::of(q, if lies(l) { Vec3::new(-0.3, -0.4, -0.8) } else { Vec3::new(-0.6, 0.5, -0.4) }, if lies(l) { Vec3::NEG_Y } else { Vec3::Z }, 0.6);
                d.tip[GLOVE] = calm.by(t, c.over(0.0, 0.2, 0.82, 1.0), Vec3::new(3.0, 3.0, -4.0));
                (d.from, d.onto) = (close(face), face);
            }
            SPARE => {
                // there is one left. They all look at it; and it goes into the jar, with the others
                let up_there = Vec3::new(-4.0, 43.0, -8.0);
                let show = Tip::onto(up_there, Vec3::new(-0.3, -0.9, -0.3), 1.0);
                let jar = Tip::onto(JAR + Vec3::Y * 7.0, Vec3::new(-0.2, -1.0, 0.3), 1.0 - c.from(0.80, 0.84));
                d.tip[HOLDS] = wait(HOLDS).to(show, c.from(0.0, 0.18)).by(jar, c.from(0.54, 0.76), Vec3::Y * 2.0).to(away(HOLDS), c.from(0.88, 1.0));
                d.tip[TURNS] = wait(TURNS).to(Tip::onto(up_there + Vec3::new(5.0, 0.6, 0.0), Vec3::new(-0.45, -0.9, 0.0), 0.0), c.over(0.10, 0.30, 0.5, 0.7)).to(away(TURNS), c.from(0.7, 1.0));
                d.tip[HOT] = wait(HOT).to(Tip::onto(up_there + Vec3::new(10.0, 1.0, -1.0), Vec3::new(-0.6, -0.8, 0.1), 0.0), c.over(0.16, 0.36, 0.5, 0.7)).to(away(HOT), c.from(0.7, 1.0));
                (d.from, d.onto) = (Vec3::new(-6.0, 58.0, -14.0), up_there.lerp(JAR, c.from(0.56, 0.76)));
            }
            DONE => {
                for i in 1..4 {
                    d.tip[i] = wait(i).by(away(i), c.from(0.04 * i as f32, 0.7 + 0.08 * i as f32), Vec3::Y * 2.0);
                }
                // (twice, lightly)
                let pat = (0..2).map(|n| hump((c.k - 0.34 - 0.13 * n as f32) / 0.12)).sum::<f32>() * l.soul as u8 as f32;
                d.tip[GLOVE] = calm.up(Vec3::Y * 2.6 * pat);
                let k = c.from(0.3, 1.0);
                (d.from, d.onto) = (d.from.lerp(idle_from, k), at.lerp(face, c.from(0.0, 0.25)).lerp(idle_onto, c.from(0.7, 1.0)));
            }
            LOOSE | TIGHT => {
                // round the joint of it, first the one and then the other
                let q = joint + way * 1.4;
                let turn = |k: f32| { let (s, o) = (k * PI).sin_cos(); (Vec3::Y * (0.4 + 0.6 * s) + Vec3::X * 0.5 * o + Vec3::NEG_Z * 0.25).normalize() };
                let r = if s.leg() || s == Seat::Torso { 3.4 } else { 2.7 };
                let n = turn(0.24 + 0.5 * c.from(0.44, 0.60));
                let bite = c.over(0.12, 0.20, 0.40, 0.46) + c.over(0.60, 0.66, 0.86, 0.92);
                d.tip[TURNS] = wait(TURNS).to(Tip::onto(q + n * (r + 4.4 - 4.0 * bite.min(1.0)), -n, 0.0), c.over(0.0, 0.12, 0.90, 1.0));
                let m = turn(0.80 - 0.42 * c.from(0.34, 0.60));
                let dab = dabs(c);
                d.tip[HOT] = wait(HOT).to(Tip::onto(q + m * (r + 3.4 - 3.2 * dab), (-m + Vec3::X * 0.3).normalize(), 0.0), c.over(0.04, 0.18, 0.90, 1.0));
                d.tip[HOLDS] = if c.is(LOOSE) { wait(HOLDS).to(belongs(l, s).held(s, 0.3), c.from(0.5, 0.95)) } else { wait(HOLDS) };
                d.onto = q;
                glance(&mut d, c.over(0.46, 0.50, 0.58, 0.62) * cares(l) as u8 as f32);
            }
            OFF => {
                let h = if c.done() { p } else { belongs(l, s) };
                d.tip[HOLDS] = h.held(s, 0.3 + 0.7 * c.from(0.04, 0.20)).up(way * 0.5 * (c.since() * 17.0).sin().max(0.0) * c.over(0.18, 0.3, 0.38, c.beat.when));
                d.onto = joint.lerp(p.mid, c.from(0.44, 0.8));
            }
            LABEL => {
                d.tip[HOLDS] = p.held(s, 1.0);
                // one ties it on, and one writes
                let tag = tagged(&p, s);
                d.tip[HOT] = wait(HOT).by(Tip::onto(tag + Vec3::new(0.5 * (c.since() * 7.0).sin(), 0.4 * (c.since() * 11.0).cos() - 3.4, -0.9), Vec3::new(-0.3, -0.5, 0.8), 0.0), c.over(0.36, 0.54, 0.84, 1.0), Vec3::new(3.0, 0.0, -7.0));
                let tie = Tip::of(tag + Vec3::new(-1.0, 0.6, 1.4), Vec3::new(0.5, -0.5, -0.6), Vec3::new(0.2, -0.8, -0.5), 0.8);
                let spool = Tip::of(SPOOL + Vec3::new(-1.0, 0.0, -2.0), Vec3::new(0.7, -0.3, 0.6), Vec3::NEG_Y, 0.4);
                d.tip[TURNS] = wait(TURNS).by(spool, c.from(0.0, 0.16), Vec3::Y * 4.0).by(tie, c.from(0.18, 0.36), Vec3::new(0.0, 3.0, -4.0)).to(wait(TURNS), c.from(0.44, 0.6));
                (d.from, d.onto) = (Vec3::new(tag.x * 0.6, 60.0, -13.0), tag);
                glance(&mut d, c.over(0.70, 0.76, 0.90, 0.96) * cares(l) as u8 as f32);
            }
            AWAY => {
                let h = p.held(s, 1.0 - c.from(0.58, 0.64));
                d.tip[HOLDS] = h.by(wait(HOLDS), c.from(0.66, 1.0), Vec3::new(0.0, 4.0, -7.0));
                (d.from, d.onto) = (d.from.lerp(Vec3::new(-14.0, 58.0, -9.0), c.over(0.0, 0.2, 0.74, 1.0)), p.mid.lerp(at, c.from(0.7, 1.0)));
            }
            COME | LAY => {
                // it goes there as the shutter goes up, and waits until there is room
                let t0 = if c.is(COME) { 0.44 } else { 0.36 };
                let front = hangs(s).held(s, 0.0).up(Vec3::NEG_Z * 7.0);
                let take = p.held(s, c.from(t0 - 0.05, t0));
                let mut h = wait(HOLDS).by(front, c.from(0.0, t0 - 0.16), Vec3::Y * 4.0).to(take, c.from(t0 - 0.14, t0 - 0.04));
                if c.is(LAY) {
                    h = h.shut(h.shut * (1.0 - c.from(0.86, 0.90))).to(wait(HOLDS), c.from(0.90, 1.0));
                }
                d.tip[HOLDS] = h;
                // (the lamp goes to one side, so that they can see what has come up)
                (d.from, d.onto) = (d.from.lerp(Vec3::new(-14.0, 58.0, -9.0), c.over(0.0, 0.14, 0.60, 0.90)), p.mid);
                glance(&mut d, c.over(0.80, 0.88, 0.94, 1.0) * cares(l) as u8 as f32);
            }
            NEXT => {
                d.tip[HOLDS] = p.held(s, 1.0);
                // (from the one to the other, and back, and back)
                d.onto = p.mid + Vec3::Y * (-7.4 + 7.4 * ease((0.5 + 0.8 * (c.k * 3.0 * TAU).sin()).clamp(0.0, 1.0)));
            }
            INTO => {
                d.tip[HOLDS] = p.held(s, 1.0 - c.from(0.72, 0.80)).to(wait(HOLDS), c.from(0.82, 1.0));
                d.onto = joint;
            }
            TURN => {
                // it is turned round by the chin, to where there is something to see
                let [h, w] = l.head;
                let a = -ASIDE.to_radians() * turned_round(c);
                let chin = HOLLOW + Quat::from_rotation_y(a) * Vec3::new(w * 0.5 + 2.4, h * 0.24, -w * 0.2);
                let t = Tip::of(chin, Quat::from_rotation_y(a) * Vec3::new(-0.3, -0.5, -0.8), Quat::from_rotation_y(a) * Vec3::new(-1.0, 0.1, 0.1), 0.35);
                d.tip[GLOVE] = away(GLOVE).by(t, c.from(0.0, 0.24), Vec3::X * 2.0).by(beside_head(c, l), c.from(0.76, 1.0), Vec3::new(5.0, 8.0, 3.0));
                for i in 1..4 {
                    d.tip[i] = away(i).to(wait(i), c.from(0.3 + 0.08 * i as f32, 0.7 + 0.08 * i as f32));
                }
                (d.from, d.onto) = (idle_from.lerp(Vec3::new(-6.0, 59.0, -13.0), c.from(0.0, 0.5)), face.lerp(Vec3::new(4.0, TOP, 0.0), c.from(0.56, 0.9)));
            }
            NUDGE => {
                // a little to the left; and it was right before
                let q = p.mid + Vec3::new(0.0, 0.8, -3.4);
                let push = c.over(0.30, 0.42, 0.60, 0.72);
                d.tip[TURNS] = wait(TURNS).to(Tip::onto(q + Vec3::new(0.0, 2.6 - 2.4 * c.over(0.18, 0.30, 0.70, 0.80), -1.6 + 1.4 * push), Vec3::new(0.0, -0.7, 0.7), 0.0), c.over(0.0, 0.2, 0.8, 1.0));
                d.onto = p.mid;
                d.from.x = (p.mid.x * 0.6).clamp(-14.0, 14.0);
            }
            SHOW => {
                // from what is going to be their neck down to what is going to be their feet, and slowly up to the face
                let k = c.from(0.06, 0.66);
                let q = Vec3::new(-8.0 + 38.0 * k, TOP + 3.0, 0.0);
                (d.from, d.onto) = (Vec3::new(-6.0 + 18.0 * k, 53.0, -10.0), q.lerp(face, c.from(0.72, 0.86)));
                d.from.x -= 14.0 * c.from(0.70, 0.90);
                for i in 1..4 {
                    d.tip[i] = wait(i).up(Vec3::new(0.0, 6.0, 5.0) * c.over(0.0, 0.2, 0.8, 1.0));
                }
            }
            LIFT | JOIN => {
                // from both sides, under the ears. It is a matter of not letting go
                let (n, q) = whom(c, l);
                if c.is(LIFT) {
                    let then = with_a_body(l);
                    for i in 2..4 {
                        d.tip[i] = wait(i).to(waits(c, &then, s, i), c.from(0.2, 0.9));
                    }
                }
                let [h, w] = l.head;
                let side = |z: f32, shut: f32| Tip::of(n + q * Vec3::new(z * (w * 0.5 + 1.2), h * 0.42, 0.4), q * Vec3::new(-z * 0.2, -0.9, -0.5), q * Vec3::new(-z, 0.0, -0.1), shut);
                let has = if c.is(LIFT) { c.from(0.0, 0.20) } else { 1.0 - c.from(0.70, 0.92) };
                let mine = beside_head(c, l);
                // (each on the side it comes from)
                d.tip[GLOVE] = if c.is(LIFT) { mine.to(side(1.0, 0.2), has) } else { calm.by(side(1.0, 0.2), has, Vec3::Y * 7.0) };
                let free = if c.is(LIFT) { wait(HOLDS) } else { waits(c, l, s, HOLDS) };
                d.tip[HOLDS] = free.by(side(-1.0, 0.0).up(q * Vec3::NEG_X * 0.8), has, Vec3::new(0.0, 6.0, -3.0));
                if c.is(JOIN) {
                    let push = Tip::onto(p.mid + Vec3::new(9.6, 5.0, 0.0), Vec3::new(-0.75, -0.65, 0.0), 0.0);
                    d.tip[TURNS] = wait(TURNS).to(push, c.over(0.0, 0.20, 0.62, 0.84));
                }
                (d.from, d.onto) = (close(n), n + q * Vec3::Y * 5.0);
            }
            HOME_IT => {
                let h = p.held(s, c.from(0.06, 0.16) * (1.0 - c.from(0.58, 0.66)));
                d.tip[HOLDS] = wait(HOLDS).to(h, c.over(0.0, 0.14, 0.66, 0.92));
                let n = (Vec3::Y + Vec3::NEG_Z * 0.3).normalize();
                d.tip[TURNS] = wait(TURNS).to(Tip::onto(joint + n * (6.4 - 3.4 * c.over(0.54, 0.62, 0.82, 0.90)), -n, 0.0), c.over(0.40, 0.56, 0.86, 1.0));
                d.onto = joint;
            }
            COUNT => {
                // one, two, three, four: and what they have on their stomach is their own hand
                let h = tried(c, l, Seat::ArmL);
                d.tip[GLOVE] = calm.by(clasped(h, 0.75, 0.0), c.over(0.0, 0.2, 0.86, 1.0), Vec3::new(0.0, 4.0, -2.0));
                let n = ((c.k - 0.22) * 7.0).clamp(0.0, 3.99);
                let (i, k) = (n as usize, ease(((n.fract() - 0.55) / 0.45).clamp(0.0, 1.0)));
                let of = |i: usize| belongs(l, Seat::LIMBS[i.min(3)]).mid + Vec3::Y * 3.4;
                let q = of(i).lerp(of(i + 1), if i < 3 { k } else { 0.0 }) + Vec3::Y * (2.6 * hump(k) + 1.6 * (1.0 - hump(n.fract() / 0.55)));
                d.tip[TURNS] = wait(TURNS).to(Tip::onto(q, Vec3::NEG_Y, 0.0), c.over(0.10, 0.24, 0.80, 1.0));
                (d.from, d.onto) = (close(q), q.lerp(face, c.from(0.80, 0.9)));
            }
            LAST => {
                // it holds that one, too, and longer than it has to
                let h = tried(c, l, s);
                d.tip[GLOVE] = calm.by(clasped(h, 0.7 + 0.2 * hump(c.k), 0.0), c.over(0.0, 0.2, 0.88, 1.0), Vec3::new(0.0, 5.0, -3.0));
                for i in 1..4 {
                    d.tip[i] = wait(i).up(Vec3::new(0.0, 0.6, 2.6) * c.over(0.0, 0.2, 0.8, 1.0));
                }
                (d.from, d.onto) = (close(h), h.lerp(face, c.over(0.3, 0.44, 0.8, 0.9)));
            }
            COVER => {
                // from the pile, over it, and patted down
                let q = cap_at(c, l, s);
                let k = c.from(0.25, 0.46);
                let pat = hump((c.k - 0.64) / 0.08) + hump((c.k - 0.72) / 0.08);
                let n = socket_looks(s);
                let on = |out: f32| Tip::of(q.0 + n * out + Vec3::Y * 2.2 * (1.0 - k), Vec3::new(0.1, -0.7, 0.4).lerp(Vec3::new(0.35, -0.5, -0.5), k), Vec3::new(0.0, -0.8, -0.6).lerp(-n, k), 0.3);
                d.tip[GLOVE] = calm.by(on(1.8 * k + 2.4 * pat), c.over(0.0, 0.24, 0.80, 1.0), Vec3::new(0.0, if s.side() > 0.0 { l.half.z + 5.0 } else if l.has(Seat::Head) { 4.0 } else { -1.0 }, -3.0));
                // (the other one ties the bow)
                let tie = Tip::onto(q.0 + Vec3::new(0.8 * (c.since() * 6.0).sin(), 3.0, -2.0 + 0.6 * (c.since() * 5.0).cos()), Vec3::new(0.0, -0.8, 0.5), 0.6 + 0.4 * (c.since() * 6.0).sin());
                d.tip[HOLDS] = wait(HOLDS).to(tie, c.over(0.42, 0.55, 0.70, 0.86));
                d.onto = q.0;
                glance(&mut d, c.from(0.84, 0.92) * cares(l) as u8 as f32);
            }
            SHADE | ARMS | SPRAY | DRY | SPOT | UNVEIL => {
                // ---- over their eyes: that is what a hand is for
                let over = if !l.soul || l.sort == Sort::Limb { calm } else { veil(c, l) };
                d.tip[GLOVE] = match c.beat.what { SHADE => calm.by(over, c.from(0.10, 0.76), if lies(l) { Vec3::Y * 6.0 } else { Vec3::new(4.0, 2.0, -5.0) }), UNVEIL => over.by(calm, c.from(0.30, 0.94), if lies(l) { Vec3::Y * 6.0 } else { Vec3::new(4.0, 2.0, -5.0) }), _ => over };
                let hook = Tip::of(HOOK + Vec3::new(0.0, 2.4, 0.2), Vec3::new(0.4, -0.6, 0.8), Vec3::new(0.0, -0.6, -0.8), 0.0);
                let ready = armed(c, l, s);
                d.tip[HOLDS] = match c.beat.what {
                    SHADE => wait(HOLDS),
                    ARMS => wait(HOLDS).by(hook, c.from(0.0, 0.34), Vec3::new(0.0, 0.0, -6.0)).shut(c.from(0.34, 0.42)).by(ready, c.from(0.44, 0.74), Vec3::new(-2.0, 0.0, -6.0)).up(Vec3::new(1.4, 1.0, 0.0) * (c.since() * 24.0).sin() * c.over(0.72, 0.76, 0.92, 0.98)),
                    SPRAY => strokes(c, l, s),
                    DRY | SPOT => ready,
                    _ => ready.by(hook.shut(1.0), c.from(0.10, 0.52), Vec3::new(0.0, 0.0, -6.0)).shut(1.0 - c.from(0.54, 0.62)).by(wait(HOLDS), c.from(0.64, 1.0), Vec3::new(0.0, 0.0, -5.0)),
                };
                match c.beat.what {
                    // the hot one goes along behind it, for it is warm there
                    DRY => { let q = at + along * 5.0 * (c.since() * 1.4).sin() + up * 4.4; d.tip[HOT] = wait(HOT).to(Tip::onto(q, -up, 0.0), c.over(0.0, 0.2, 0.84, 1.0)); }
                    SPOT => {
                        // there is a place that has been missed; and there is another
                        let q = at + along * (3.4 - 7.0 * c.from(0.46, 0.60)) + Vec3::Z * 0.8;
                        let dot = c.over(0.24, 0.30, 0.42, 0.46) + c.over(0.62, 0.68, 0.80, 0.84);
                        d.tip[TURNS] = wait(TURNS).to(Tip::onto(q + up * (4.0 - 3.6 * dot), (-up + along * 0.3).normalize(), 0.0), c.over(0.0, 0.2, 0.86, 1.0));
                        d.from += Vec3::new(0.0, -4.0, 1.0) * c.over(0.0, 0.2, 0.8, 1.0);
                        d.onto = q;
                    }
                    SPRAY => d.onto = d.tip[HOLDS].at,
                    ARMS => d.onto = HOOK.lerp(at, c.from(0.44, 0.7)),
                    UNVEIL => d.onto = at.lerp(face, c.from(0.1, 0.4)),
                    _ => d.onto = face,
                }
            }
            _ => {
                for i in 0..4 {
                    d.tip[i] = away(i);
                }
                (d.from, d.onto) = (idle_from, idle_onto);
            }
        }
        // whoever says something is looked at. Whatever it has in hand it goes on with
        d.onto = d.onto.lerp(face, 0.7 * ease(c.voice.clamp(0.0, 1.0)) * cares(l) as u8 as f32);
        d
    }
    /// The eye, when nothing is going on: where it hangs, and what it looks at.
    fn looks(c: &Cue, l: Option<&Cargo>) -> (Vec3, Vec3) {
        let from = STALK[2] + Vec3::new(5.0 * c.sway(0.043, 0.0), 1.6 * c.sway(0.09, 0.3), 1.4 * c.sway(0.07, 0.6));
        let about = Vec3::new(34.0 * c.sway(0.037, 0.2), 30.0 + 14.0 * c.sway(0.051, 0.5), -44.0);
        let you = c.eye.map_or(about, |e| about.lerp(e, near(c).max(0.5)));
        match l {
            // (now and then up at whoever has come, and then back at whoever is there)
            Some(l) => {
                let at = if lies(l) { on(l, Vec3::new(0.0, l.head[0] * 0.4, -5.0)) } else { HOLLOW + Vec3::new(0.0, 5.0, -4.0) };
                let up = ease(((c.t * 0.19).sin() * 2.6 - 1.4).clamp(0.0, 1.0)) * near(c);
                (from + Vec3::new((at.x * 0.45).clamp(-10.0, 10.0), 1.0, 0.0), at.lerp(you, up))
            }
            None => (from, you),
        }
    }
    /// In, and there it stays a moment, and out: so many times. 0 is out of it.
    fn dabs(c: &Cue) -> f32 {
        let hz = 0.75 + 0.3 * c.die(4);
        let k = (c.since() * hz + 0.5 * c.die(6)).fract();
        ease((k / 0.16).clamp(0.0, 1.0)) * (1.0 - ease(((k - 0.62) / 0.16).clamp(0.0, 1.0))) * c.over(0.12, 0.18, 0.84, 0.90)
    }
    /// The lid of that place: where it is, and how it is turned. Lifted off it, and held to one side.
    fn lifted(l: &Cargo, s: Seat, k: f32) -> (Vec3, Quat) {
        let [at, out, along] = site(l, s);
        let up = (out + Vec3::Y * 0.5).normalize();
        let flat = both(Vec3::Y, Vec3::X, out, along);
        (at + up * (0.3 + 7.5 * ease((k * 1.6).min(1.0))) - along * 7.0 * ease(((k - 0.3) / 0.7).clamp(0.0, 1.0)), flat.slerp(Quat::from_rotation_z(0.5) * flat, k))
    }
    /// A screw that has been let fall: it bounces, and rolls to the edge, and there it lies.
    fn dropped(c: &Cue, l: &Cargo) -> Vec3 {
        let [at, ..] = site(l, seat(&c.beat));
        let floor = Vec3::new((at.x + 6.0).clamp(-10.0, 26.0), TOP + 0.6, -8.6);
        let k = ((c.k - 0.08) / 0.10).clamp(0.0, 1.0);
        let bounce = hump((c.k - 0.18) / 0.06) * 2.6 + hump((c.k - 0.24) / 0.04) * 0.9;
        let from = at + Vec3::new(1.0, 9.0, -1.0);
        from.lerp(floor, k).with_y(from.y + (floor.y - from.y) * k * k) + Vec3::Y * bounce + Vec3::new(4.0, 0.0, -2.4) * c.from(0.20, 0.44)
    }
    /// The wrist or the ankle of theirs that it is seeing about: up, and down again, and a little in between.
    fn tried(c: &Cue, l: &Cargo, s: Seat) -> Vec3 {
        let b = beside(c);
        let home = on(l, wrist(l, s, b));
        if s.leg() {
            let kick = |k: f32| { let u = ((c.k - k - 0.02) / 0.16).max(0.0); if u >= 1.0 { 0.0 } else { hump(u.powf(0.6)) } };
            return home + Vec3::new(-0.8, 5.4, 0.0) * (kick(0.30) + 0.8 * kick(0.56)) * matches!(c.beat.what, TRY | GREET) as u8 as f32;
        }
        let up = c.over(0.18, 0.36, 0.72, 0.86);
        let shake = if c.is(GREET) { 1.7 * (c.since() * 7.5).sin() * c.over(0.36, 0.40, 0.58, 0.66) } else { 0.5 * (c.since() * 2.6).sin() * up };
        home + Vec3::new(-0.10 * l.arm, 0.40 * l.arm, 0.0) * up + Vec3::Y * shake
    }
    /// How far their left arm lies beside them, and not on them.
    fn beside(c: &Cue) -> f32 {
        let left = seat(&c.beat) == Seat::ArmL;
        match c.beat.what {
            LOOSE if left => c.from(0.04, 0.34),
            OFF if left => 1.0,
            LAST if left => 0.0,
            COUNT if c.beat.arg & BESIDE > 0 => 1.0 - c.from(0.20, 0.80),
            DONE if c.beat.arg & BESIDE > 0 && left => 1.0 - c.from(0.0, 0.6),
            _ => (c.beat.arg & BESIDE > 0) as u8 as f32,
        }
    }
    /// How far round the collar can be turned, degrees: to where the rest of them is going to lie, and one can still see the face.
    const ASIDE: f32 = 64.0;
    fn turned_round(c: &Cue) -> f32 {
        match c.beat.what { TURN => c.from(0.26, 0.74), LAY | NUDGE | SHOW | LIFT => 1.0, _ => 0.0 }
    }
    /// While they look on: next to them, as one stands next to somebody.
    fn beside_head(c: &Cue, l: &Cargo) -> Tip {
        let [h, w] = l.head;
        Tip::of(HOLLOW + Vec3::new(-0.6, h * 0.30 + 0.3 * c.sway(0.2, 0.0), w * 0.5 + 3.2), Vec3::new(0.45, -0.75, -0.3), Vec3::new(0.2, 0.0, -1.0), 0.3)
    }
    /// Over both eyes, as one shades them from the sun: it does not press. (They lift their heads. Everybody does.)
    fn veil(c: &Cue, l: &Cargo) -> Tip {
        let [h, w] = l.head;
        let soft = 0.2 * c.sway(0.2, 0.0);
        if lies(l) { Tip::of(on(l, Vec3::new(-2.0, h * 0.60, -w * 0.5 - 4.6 - soft)), Vec3::new(0.1, -0.24, -1.0), Vec3::new(0.0, -1.0, 0.2), 0.20) } else { Tip::of(HOLLOW + Vec3::new(1.6, h * 0.56, -w * 0.5 - 2.6 - soft), Vec3::new(-1.0, -0.05, 0.12), Vec3::new(0.0, 0.0, 1.0), 0.14) }
    }
    /// With the gun in it: over the work, and not yet.
    fn armed(c: &Cue, l: &Cargo, s: Seat) -> Tip {
        let [at, out, along] = site(l, s);
        let up = (out + Vec3::Y * 0.5).normalize();
        Tip::onto(at + up * 12.4 - along * 8.0 + Vec3::Y * 0.6 * c.sway(0.3, 0.0), (-up + along * 0.2).normalize(), 1.0)
    }
    /// To and fro over it, and each time a little further on.
    fn strokes(c: &Cue, l: &Cargo, s: Seat) -> Tip {
        let [at, out, along] = site(l, s);
        let up = (out + Vec3::Y * 0.5).normalize();
        let far = if lies(l) || l.sort == Sort::Limb { 8.0 } else { 3.0 };
        let u = c.from(0.10, 0.90) * 3.0;
        let x = (u * PI).cos() * -1.0;
        let t = Tip::onto(at + up * 10.0 + along * far * x + Vec3::Z * (u - 1.5) * 1.6, (-up + along * -0.16 * x).normalize(), 1.0);
        armed(c, l, s).to(t, c.over(0.0, 0.10, 0.90, 1.0))
    }
    /// Where the label hangs on a part that has come off: at the wrist of it, or the ankle.
    fn tagged(p: &Part, s: Seat) -> Vec3 {
        p.mid + p.turn * Vec3::new(0.0, if s.arm() { -6.0 } else { -9.0 }, 0.0)
    }
    /// Which way the place looks where one was: an arm comes out of the side of somebody, and a leg out of the end.
    fn socket_looks(s: Seat) -> Vec3 {
        if s.arm() { Vec3::new(0.42, 0.34, 0.86 * s.side()) } else { Vec3::new(1.0, 0.20, 0.12 * s.side()) }.normalize()
    }
    /// Where the lid of cloth is: from the pile to the place it goes over. And which way it looks.
    fn cap_at(c: &Cue, l: &Cargo, s: Seat) -> (Vec3, Quat) {
        let (joint, out) = (root(l, s).0, socket_looks(s));
        let pile = PILE + Vec3::Y * 0.7 * s.i().saturating_sub(2) as f32;
        let now = c.is(COVER) && seat(&c.beat) == s;
        let k = if now { c.from(0.25, 0.46) } else { 1.0 };
        // (over it first, and then down)
        let off = if now { 3.0 * (1.0 - c.from(0.46, 0.53)) * k } else { 0.0 };
        (pile.lerp(joint + out * (1.7 + 0.5 * s.leg() as u8 as f32 + off), k) + Vec3::new(0.0, 7.0, -5.0) * hump(k), Quat::from_rotation_arc(Vec3::Y, Vec3::Y.lerp(out, k).normalize()))
    }

    /// The end of the neck of whoever is there, and how they are turned.
    fn whom(c: &Cue, l: &Cargo) -> (Vec3, Quat) {
        if l.sort == Sort::Limb {
            return (Vec3::new(0.0, TOP + l.half.x + 0.1, 0.0), laid());
        }
        let round = Quat::from_rotation_y(-ASIDE.to_radians() * turned_round(c));
        let there = (neck(l), laid());
        match c.beat.what {
            LIFT => {
                // up out of the collar, over on its back, and down to where its neck is going to be
                let k = c.from(0.24, 0.92);
                let up = c.over(0.22, 0.40, 0.70, 0.94);
                (HOLLOW.lerp(there.0, k) + Vec3::Y * 9.0 * up, round.slerp(there.1, c.from(0.36, 0.84)))
            }
            _ if lies(l) || c.beat.arg & MADE > 0 => there,
            _ => (HOLLOW, round),
        }
    }

    // ------------------------------------------------------------------------------------ how it stands

    fn load(c: &Cue) -> Option<Cargo> {
        c.load.or(c.seats[0].here.then(|| Cargo { fear: c.seats[0].fear, awake: c.seats[0].awake > 0.5, ..Cargo::only_head() })).map(|l| usual(&l)).map(|l| if c.beat.arg & MADE > 0 { with_a_body(&l) } else { l })
    }
    fn with_a_body(l: &Cargo) -> Cargo {
        Cargo { has: l.has | 1 << Seat::Torso.i(), ..*l }
    }
    /// Which of the four has anything in its hand that it must not let go of, or stands where another wants to go: they make room for each other. As far apart as this.
    const APART: f32 = 6.4;

    pub(super) fn pose(c: &Cue, j: &mut Joints) {
        let c = &lively(c);
        let l = load(c);
        let there = l.is_some();
        let d = match &l {
            Some(l) => doing(c, l),
            None => { let (from, onto) = looks(c, None); Doing { tip: [0, 1, 2, 3].map(|i| rest(c, None, i)), from, onto } }
        };
        let who = l.unwrap_or(Cargo { soul: false, awake: false, fear: 0.0, ..usual(&Cargo::only_head()) });

        // ---- along the rail: each to where it has to be, and none past another
        let mut x = [0, 1, 2, 3].map(|i| 0.86 * d.tip[i].at.x + 0.14 * HOME[i]);
        for _ in 0..6 {
            for i in 0..3 {
                let over = (APART - (x[i + 1] - x[i])).max(0.0) * 0.5;
                x[i] -= over;
                x[i + 1] += over;
            }
            for (i, x) in x.iter_mut().enumerate() {
                *x = x.clamp(-26.6 + APART * i as f32, 26.6 - APART * (3 - i) as f32);
            }
        }
        for (i, t) in d.tip.iter().enumerate() {
            j.slide(CAR[i], Vec3::X * (x[i] - HOME[i]));
            let way = t.turn * Vec3::NEG_Y;
            // (no hand is ever level with the shoulder it hangs from, or the elbow would not know which way to go)
            let mut hand = t.at - way * LONG[i];
            hand.y = if hand.y > 50.5 { 50.5 + (hand.y - 50.5) * 0.2 } else { hand.y };
            // (the elbow goes out over them, square to the arm, and up, if there is any up to be had; and a little away from the others)
            let lean = ((t.at.x - x[i]) / 16.0).clamp(-1.0, 1.0);
            let bent = Vec3::X.cross((hand - j.pivot(ARM[i][0])).normalize_or(Vec3::NEG_Y)).normalize_or(Vec3::NEG_Z) + Vec3::X * (0.30 * lean + [-0.22, -0.07, 0.07, 0.22][i]);
            // (behind a head there is no room for it in front)
            let behind = if i == GLOVE && !c.is(COVER) { ease(((t.at.z - 1.0) / 6.0).clamp(0.0, 1.0)) * ease(((-15.0 - t.at.x) / 5.0).clamp(0.0, 1.0)) } else { 0.0 };
            stretch(j, ARM[i], JOINT, hand, bent.lerp(Vec3::new(-1.0, 0.35, -0.25), behind));
            j.face(ARM[i][2], t.turn, 1.0);
        }
        // ---- what they have in them
        let g = d.tip[GLOVE].shut;
        for (i, id) in DIGIT.into_iter().enumerate() {
            let one = g + 0.05 * c.sway(0.5, 0.17 * i as f32);
            if i < 4 { j.turn(id, Vec3::X, 84.0 * one - 8.0); } else { j.turn(id, Vec3::new(0.3, -0.7, 0.6), 46.0 * one - 8.0); }
        }
        for (i, q) in LR.into_iter().enumerate() {
            j.turn(PINCH[i], Vec3::Z, q * 26.0 * (1.0 - d.tip[HOLDS].shut));
        }
        let s = seat(&c.beat);
        // (it tries its own motor, now and then, for a turn or two)
        let spin = match c.beat.what { UNDO => -c.since() * 760.0, SHUT | TIGHT | HOME_IT => c.since() * 760.0, LOOSE => -c.since() * 700.0, _ => 200.0 * ease((((c.t * 0.21).fract() - 0.8) * 5.0).clamp(0.0, 1.0)) };
        j.turn(BIT, Vec3::Y, spin);

        // ---- the eye
        stretch(j, LAMP, STALK, d.from, Vec3::new(0.35, 1.0, 0.1));
        let look = (d.onto - j.pivot(LAMP[2])).normalize_or(Vec3::NEG_Y);
        j.face(LAMP[2], Quat::from_rotation_arc(Vec3::NEG_Y, look), 1.0);
        let blink = (c.now * 0.27 + 0.3).fract();
        let lid = if blink > 0.97 { 1.0 } else if matches!(c.beat.what, SOLDER | DROP | LABEL | SPARE | SPOT) { 0.0 } else { 0.30 };
        for (i, q) in LR.into_iter().enumerate() {
            j.slide(BLINK[i], Vec3::Z * -q * 1.5 * lid);
        }

        // ---- the collar holds whoever is in it, as hard as they need it; and is held out if there is nobody; and is out of the way if somebody lies there
        let (sunk, open) = match &l {
            Some(l) if lies(l) || l.sort == Sort::Limb => (1.0, 1.0),
            Some(l) => (0.0, match c.beat.what { LIFT => c.from(0.10, 0.22), JOIN | TIGHT | DONE if c.beat.arg & MADE > 0 => 1.0, _ => 0.10 * (1.0 - l.fear) }),
            None => (0.0, 1.0),
        };
        let sunk = if c.is(LIFT) { c.from(0.7, 1.0) } else if c.beat.arg & MADE > 0 { 1.0 } else { sunk };
        j.slide(PEG, Vec3::Y * (-7.4 * sunk + if there { 0.0 } else { 0.5 * c.sway(0.12, 0.0) }));
        j.turn(PEG, Vec3::Y, -ASIDE * turned_round(c) + if there { 0.0 } else { 24.0 * c.sway(0.031, 0.2) });
        for (i, q) in LR.into_iter().enumerate() {
            j.turn(PETAL[i], Vec3::Z, -q * (46.0 + 6.0 * c.sway(0.17, 0.4 * i as f32)) * open);
        }
        // ---- the straps, to where a wrist and the ankles are, and tighter if they are afraid
        let hold = if l.as_ref().is_some_and(|l| lies(l) && l.sort == Sort::Body) { (0.25 + 0.95 * who.fear).min(1.0) } else { 0.0 };
        for (i, q) in [Seat::ArmR, Seat::LegL, Seat::LegR].into_iter().enumerate() {
            let w = on(&who, wrist(&who, q, 1.0));
            // (it is not held on to while somebody is seeing to it)
            let busy = s == q && matches!(c.beat.what, LOOSE | OFF | LABEL | AWAY | COVER | COME | NEXT | INTO | TIGHT | TRY | GREET | LAST) || c.is(COUNT);
            let on = if who.has(q) && !busy { hold } else { 0.0 };
            let from = [Vec3::new(3.0, 0.0, 9.8), Vec3::new(26.0, 0.0, -4.0), Vec3::new(26.0, 0.0, 4.0)][i];
            if hold > 0.0 {
                j.slide(CUFF[i], Vec3::new((w.x - 1.0).clamp(-8.0, 29.0) - from.x, 0.0, w.z.clamp(-9.0, 9.4) - from.z));
            }
            let out = if i == 1 { -1.0 } else { 1.0 };
            j.turn(CUFF[i], Vec3::X, out * 74.0 * (1.0 - on));
        }

        // ---- the shutter: a bell, and up it goes
        let up = match c.beat.what { AWAY => c.over(0.12, 0.30, 0.72, 0.88), COME => c.over(0.07, 0.26, 0.72, 0.92), LAY => c.over(0.07, 0.24, 0.60, 0.80), _ => 0.03 * ease((((c.t * 0.043).fract() - 0.9) * 20.0).clamp(0.0, 1.0)) };
        j.size(SHUTTER, Vec3::new(1.0, 1.0 - 0.93 * up, 1.0));
        // ---- it breathes, and it is not the bench that sets the time
        let pant = c.sway(if there { 0.20 + 0.34 * who.fear } else { 0.07 }, 0.0);
        j.size(LUNG, Vec3::new(1.0, 1.0 + (if there { 0.10 } else { 0.04 }) * pant, 1.0 + (if there { 0.12 } else { 0.05 }) * pant));
        // ---- the line on the glass
        let run = (c.t * 0.42).fract();
        // (and quickly back to where it began, when nobody can see it)
        let back = ease(((run - 0.92) / 0.08).clamp(0.0, 1.0));
        let beat = if who.soul { (hump((run - 0.32) / 0.07) * 2.4 - hump((run - 0.39) / 0.06) * 1.4 + hump((run - 0.70) / 0.08) * (0.6 + 1.6 * who.fear)) * if who.awake { 1.0 } else { 0.34 } } else { 0.0 };
        j.slide(TRACE, Vec3::new(3.4 - 7.0 * run + 7.0 * back, beat, 0.0)).size(TRACE, Vec3::splat(1.0 - 0.9 * hump((run - 0.88) / 0.12)));

        // ---- the hole in them, the lid of it, and the screw
        let [at, out, along] = site(&who, s);
        let flat = both(Vec3::Y, Vec3::X, out, along);
        // (what is as small as that is not there)
        let none = Vec3::splat(0.001);
        let show = match c.beat.what { FEEL => c.from(0.86, 0.92), UNDO | SOLDER | DROP => 1.0, SHUT => 1.0 - c.from(0.93, 1.0), _ => 0.0 };
        let deep = match c.beat.what { UNDO => c.from(0.68, 0.76), SOLDER | DROP => 1.0, SHUT => 1.0 - c.from(0.26, 0.34), _ => 0.0 };
        let lid = lifted(&who, s, match c.beat.what { UNDO => c.from(0.70, 1.0), SOLDER | DROP => 1.0, SHUT => 1.0 - c.from(0.0, 0.30), _ => 0.0 });
        if matches!(c.beat.what, FEEL | UNDO | SOLDER | DROP | SHUT) {
            j.slide(HATCH, at + out * 0.2 - KEPT).face(HATCH, flat, 1.0).slide(PLATE, lid.0 - KEPT).face(PLATE, lid.1, 1.0);
        }
        j.size(HATCH, none.max(Vec3::splat(deep))).size(PLATE, none.max(Vec3::splat(show)));
        match c.beat.what {
            DROP => {
                let q = if c.k < 0.72 { dropped(c, &who) } else { j.point(BIT, (RAIL + Vec3::X * HOME[TURNS] + JOINT[2] - Vec3::Y * (LONG[TURNS] + 0.8)).into()) };
                j.slide(SCREW, q - DISH).turn(SCREW, Vec3::new(0.3, 0.2, 1.0), 90.0 * c.over(0.06, 0.16, 0.72, 0.8) + 700.0 * c.from(0.16, 0.44));
            }
            SPARE => {
                let hand = d.tip[HOLDS].at - Vec3::Y * 0.4;
                let fall = slam(((c.k - 0.82) / 0.06).clamp(0.0, 1.0));
                j.slide(SCREW, hand.lerp(JAR + Vec3::Y * 1.0, fall) - DISH).size(SCREW, Vec3::splat((1.0 - c.from(0.90, 0.94)).max(0.001)));
            }
            IDLE if !there => {
                // (up to the light, and back into the dish)
                let u = (c.t / 7.0).fract();
                j.slide(SCREW, Vec3::Y * 4.0 * hump((u - 0.42) / 0.36));
            }
            _ => {}
        }
        // ---- the gun: on its peg, or in the hand that has it
        let has = match c.beat.what { ARMS => c.from(0.34, 0.44), SPRAY | DRY | SPOT => 1.0, UNVEIL => 1.0 - c.from(0.52, 0.62), _ => 0.0 };
        if has > 0.0 {
            let m = j.at(ARM[HOLDS][2]);
            let w = RAIL + Vec3::X * HOME[HOLDS] + JOINT[2];
            // (by the handle, and the barrel goes on where the fingers point)
            let q = m.transform_point3(w - Vec3::Y * (LONG[HOLDS] + 0.6));
            j.slide(GUN, (q - HOOK) * has).face(GUN, Quat::IDENTITY.slerp(Quat::from_mat3a(&m.matrix3).normalize(), has), 1.0);
        }
        // ---- the label: on its string, or tied to what has come off
        if matches!(c.beat.what, LABEL | AWAY) && there {
            let p = part(c, &who, s);
            let at = tagged(&p, s);
            let from = j.point(ARM[TURNS][2], (RAIL + Vec3::X * HOME[TURNS] + JOINT[2] - Vec3::Y * LONG[TURNS]).into());
            let q = match c.beat.what { LABEL if c.k < 0.16 => SPOOL, LABEL => from.lerp(at, c.from(0.34, 0.38)), _ => at };
            let on = if c.is(AWAY) { (c.was.what == LABEL || c.was.what == AWAY) as u8 as f32 * (1.0 - c.from(0.88, 0.92)) } else { 1.0 };
            j.slide(TAG, q - SPOOL).size(TAG, Vec3::splat(on.max(0.001)));
            j.turn(TAG, Vec3::Z, 9.0 * c.sway(0.7, 0.0));
        }
        // ---- and the covers: on whatever is missing; the others lie where they lie
        for (i, q) in Seat::LIMBS.into_iter().enumerate() {
            let bare = l.as_ref().is_some_and(|l| l.sort == Sort::Body && lies(l) && !l.has(q));
            let mine = s == q;
            // (it is off again before anything goes on there)
            let k = match c.beat.what { COVER if mine => 1.0, OFF | LABEL | AWAY if mine => 0.0, COME if mine => 1.0 - c.from(0.0, 0.10), NEXT | INTO if mine => 0.0, _ if bare => 1.0, _ => 0.0 };
            if k > 0.0 {
                let (p, t) = cap_at(c, &who, q);
                let there = PILE + Vec3::Y * 0.7 * i as f32;
                j.slide(CAP[i], (p - there) * k).face(CAP[i], Quat::IDENTITY.slerp(t, k), 1.0);
                j.size(CAP[i], Vec3::ONE.lerp(Vec3::splat(if q.leg() { 1.34 } else { 1.16 }), k));
            }
        }
    }

    pub(super) fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
        let l = usual(&c.load.unwrap_or(Cargo::only_head()));
        if hand == 0 {
            let (at, turn) = whom(c, &l);
            // (whoever stands in the collar goes with the collar)
            if !lies(&l) && l.sort != Sort::Limb && c.beat.arg & MADE == 0 && !c.is(LIFT) {
                let g = j.grip(PEG);
                return Some(Grip::new(g));
            }
            let mut h = Held::lying();
            if lies(&l) {
                for (i, s) in Seat::LIMBS.into_iter().enumerate().filter(|x| l.has(x.1)) {
                    let mine = seat(&c.beat) == s;
                    let p = if mine && matches!(c.beat.what, TRY | GREET | LAST) || s == Seat::ArmL && c.is(COUNT) { on(&l, Vec3::ZERO) + (tried(c, &l, s) - on(&l, Vec3::ZERO)) } else { on(&l, wrist(&l, s, if s == Seat::ArmL { beside(c) } else { 1.0 })) };
                    let (p, from) = (laid().inverse() * (p - neck(&l)), l.socket(s));
                    let long = if s.arm() { l.arm } else { l.leg };
                    h.at[i] = Some(from + (p - from).clamp_length_max(long * 0.99));
                }
                // (under a hand one lies still)
                h.slack = match c.beat.what { SHADE => c.from(0.4, 0.9), ARMS | SPRAY | DRY | SPOT => 1.0, UNVEIL => 1.0 - c.from(0.2, 0.7), _ => 0.0 };
                h.shake = match c.beat.what { SOLDER => 0.22 * dabs(c), LOOSE | TIGHT => 0.12, OFF => 0.5 * c.over(0.24, 0.36, 0.46, 0.60), INTO => 0.5 * c.over(0.58, 0.62, 0.64, 0.74), JOIN | HOME_IT => 0.4 * c.over(0.46, 0.52, 0.56, 0.68), _ => 0.0 };
            }
            return Some(Grip { at: place(at, turn), held: h });
        }
        // ---- whatever has come off, or up. When somebody is made each part of them has a hand of its own
        if !c.has(hand) || hand > 5 {
            return None;
        }
        let s = if c.way == 2 && !l.has(Seat::Torso) || hand > 2 || c.beat.arg & MADE > 0 { Seat::ALL[hand as usize] } else { seat(&c.beat) };
        let p = part(c, &l, s);
        Some(Grip::new(place(p.mid, p.turn)))
    }

    pub(super) fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
        let c = &lively(c);
        if c.full < 0.2 {
            return;
        }
        let e = j.pivot(LAMP[2]);
        let look = Quat::from_mat3a(&j.at(LAMP[2]).matrix3) * Vec3::NEG_Y;
        out.push(Fx { what: Stuff::Glow, at: e + look * 9.0, way: Vec3::X * 74.0, much: 0.62, hue: 0xFFF0D8 });
        let Some(l) = load(c) else { return };
        let s = seat(&c.beat);
        let tip = |i: usize, far: f32| j.point(ARM[i][2], (RAIL + Vec3::X * HOME[i] + JOINT[2] - Vec3::Y * far).into());
        let hot = tip(HOT, LONG[HOT]);
        match c.beat.what {
            SOLDER | LOOSE | TIGHT => {
                let k = dabs(c);
                if k > 0.9 {
                    let bite = 0.6 + 0.4 * (c.t * 13.0).sin();
                    out.push(Fx { what: Stuff::Sparks, at: hot, way: Vec3::new(5.0 * (c.t * 3.0).sin(), 11.0, -14.0), much: 0.30 * bite, hue: 0xFFD090 });
                    out.push(Fx { what: Stuff::Glow, at: hot + Vec3::Y * 2.0, way: Vec3::X * 44.0, much: 0.9 * bite, hue: 0xA8D8FF });
                }
                if k > 0.3 {
                    out.push(Fx { what: Stuff::Smoke, at: hot, way: Vec3::new(1.0, 14.0, 1.0), much: 0.35 * k, hue: 0xA0A0A8 });
                }
            }
            OFF if c.done() && c.k < c.beat.when + 0.16 => {
                let k = 1.0 - (c.k - c.beat.when) / 0.16;
                let (p, way) = root(&l, s);
                out.push(Fx { what: Stuff::Arc, at: p, way: way * 8.0 + Vec3::Y * 2.0, much: k, hue: 0x9AD0FF });
                out.push(Fx { what: Stuff::Glow, at: p + Vec3::Y * 3.0, way: Vec3::X * 60.0, much: 0.9 * k, hue: 0xA8D8FF });
            }
            INTO | JOIN | HOME_IT if c.done() && c.k < c.beat.when + 0.14 => {
                let k = 1.0 - (c.k - c.beat.when) / 0.14;
                let p = if s == Seat::Torso { neck(&l) } else { root(&l, s).0 };
                out.push(Fx { what: Stuff::Arc, at: p + Vec3::Y * 2.0, way: Vec3::new(2.0, 4.0, -3.0), much: k, hue: 0xB0E0FF });
                out.push(Fx { what: Stuff::Glow, at: p + Vec3::Y * 4.0, way: Vec3::X * 70.0, much: k, hue: 0xB0E0FF });
            }
            SPRAY => {
                let k = c.over(0.10, 0.14, 0.86, 0.90);
                if k > 0.1 {
                    let way = (site(&l, s)[0] - tip(HOLDS, LONG[HOLDS] + 4.4)).normalize_or(Vec3::NEG_Y);
                    out.push(Fx { what: Stuff::Dust, at: tip(HOLDS, LONG[HOLDS] + 4.8), way: way * 9.0, much: 1.4 * k, hue: dye(c) });
                }
            }
            DRY => out.push(Fx { what: Stuff::Steam, at: hot, way: Vec3::NEG_Y * 5.0, much: 0.3 * c.over(0.1, 0.3, 0.8, 1.0), hue: 0xE0D8D0 }),
            _ => {}
        }
        // (there is always a thread of smoke from it)
        out.push(Fx { what: Stuff::Smoke, at: hot, way: Vec3::new(0.0, 9.0, 0.6), much: 0.08, hue: 0x9A9AA2 });
    }
    /// Which colour it is today.
    fn dye(c: &Cue) -> u32 {
        [0xE86A50, 0x5AA0D0, 0xF0C850, 0x70C090, 0xF0ECE4, 0xB07AD0, 0xF09AB0][(c.die(11) * 7.0) as usize % 7]
    }

    pub(super) fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            SEE => &[Heard(0.05, "trolley", 0.22), Heard(0.40, "servo", 0.2), Heard(0.62, "aperture", 0.2)],
            FEEL => &[Heard(0.03, "tock", 0.3), Heard(0.20, "tock", 0.3), Heard(0.37, "tock", 0.3), Heard(0.53, "tock", 0.3), Heard(0.70, "tock", 0.45), Heard(0.88, "click", 0.3)],
            UNDO => &[Heard(0.14, "unscrew", 0.35), Heard(0.46, "unscrew", 0.35), Heard(0.72, "creak_lid", 0.2)],
            SOLDER => &[Heard(0.18, "crackle", 0.35), Heard(0.52, "crackle", 0.3), Heard(0.86, "crackle", 0.25)],
            DROP => &[Heard(0.18, "clink", 0.4), Heard(0.24, "clink", 0.25), Heard(0.30, "scrape", 0.12), Heard(0.72, "tick", 0.3)],
            SHUT => &[Heard(0.28, "click", 0.35), Heard(0.44, "driver", 0.3), Heard(0.74, "driver", 0.3)],
            TRY => &[Heard(0.16, "cloth", 0.2), Heard(0.32, "tock", 0.25), Heard(0.58, "tock", 0.25)],
            SPARE => &[Heard(0.05, "servo", 0.15), Heard(0.60, "trolley", 0.2), Heard(0.88, "clink", 0.45)],
            DONE => &[Heard(0.40, "cloth", 0.2), Heard(0.53, "cloth", 0.2), Heard(0.70, "trolley", 0.2)],
            LOOSE => &[Heard(0.16, "unscrew", 0.4), Heard(0.36, "crackle", 0.3), Heard(0.64, "unscrew", 0.4)],
            OFF => &[Heard(0.20, "strain", 0.3), Heard(0.44, "pop", 0.5), Heard(0.46, "arc_snap", 0.3), Heard(0.60, "wire_twist", 0.2)],
            AWAY => &[Heard(0.12, "shutter", 0.3), Heard(0.56, "hook_on", 0.3), Heard(0.74, "shutter", 0.3), Heard(0.94, "hoist", 0.25)],
            COME | LAY => &[Heard(0.01, "ding", 0.3), Heard(0.08, "shutter", 0.3), Heard(0.40, "clamp", 0.2), Heard(0.76, "shutter", 0.25), Heard(0.84, "tock", 0.3)],
            NEXT => &[Heard(0.10, "servo", 0.2), Heard(0.50, "aperture", 0.2)],
            INTO | JOIN | HOME_IT => &[Heard(0.05, "servo", 0.2), Heard(0.54, "clunk", 0.45), Heard(0.58, "click", 0.4), Heard(0.66, "driver", 0.25)],
            TIGHT => &[Heard(0.16, "driver", 0.35), Heard(0.44, "crackle", 0.3), Heard(0.64, "driver", 0.35)],
            GREET => &[Heard(0.14, "cloth", 0.25), Heard(0.40, "cloth", 0.2), Heard(0.50, "cloth", 0.2)],
            TURN => &[Heard(0.10, "cloth", 0.2), Heard(0.28, "ratchet", 0.3), Heard(0.60, "aperture", 0.2)],
            NUDGE => &[Heard(0.36, "scrape", 0.15), Heard(0.62, "scrape", 0.12)],
            SHOW => &[Heard(0.05, "servo", 0.15), Heard(0.72, "aperture", 0.25)],
            LIFT => &[Heard(0.18, "iris", 0.3), Heard(0.24, "pop", 0.3), Heard(0.40, "servo", 0.2)],
            COUNT => &[Heard(0.28, "tock", 0.3), Heard(0.42, "tock", 0.3), Heard(0.56, "tock", 0.3), Heard(0.70, "tock", 0.35)],
            LAST => &[Heard(0.16, "cloth", 0.2), Heard(0.70, "breath", 0.15)],
            LABEL => &[Heard(0.16, "rope_pull", 0.2), Heard(0.36, "laces", 0.3), Heard(0.54, "scribble", 0.35), Heard(0.72, "scribble", 0.3)],
            COVER => &[Heard(0.22, "cloth", 0.3), Heard(0.50, "cloth", 0.25), Heard(0.60, "laces", 0.35), Heard(0.74, "cloth", 0.2)],
            SHADE | UNVEIL => &[Heard(0.30, "cloth", 0.2)],
            ARMS => &[Heard(0.40, "click", 0.3), Heard(0.74, "rattle", 0.35), Heard(0.84, "rattle", 0.3)],
            SPRAY => &[Heard(0.10, "steam", 0.3), Heard(0.38, "steam", 0.25), Heard(0.64, "steam", 0.25)],
            DRY => &[Heard(0.15, "breath", 0.3), Heard(0.55, "breath", 0.3)],
            SPOT => &[Heard(0.28, "brush_stroke", 0.25), Heard(0.66, "brush_stroke", 0.25)],
            _ => &[],
        }
    }
}
pub use slab::assembly_bench;

// ================================================================================================ the crane

/// The crane. It has five hooks, on five strings, and a hand to hold those.
mod crane {
    use super::*;

    // ---- the joints: what goes along the beam; the neck of it, bone by bone; the hand; five fingers, five strings and five hooks, in the order of `Seat::LIMBS`, and last the one for the neck
    pub(super) const CAR: u8 = 1;
    pub(super) const DRUM: u8 = 2;
    pub(super) const NECK: u8 = 3;
    pub(super) const HAND: u8 = 10;
    pub(super) const FINGER: u8 = 11;
    pub(super) const STRING: u8 = 16;
    pub(super) const HOOK: u8 = 21;
    pub(super) const EYE: u8 = 26;
    pub(super) const PENDANT: u8 = 27;
    pub(super) const DOLL: u8 = 28;
    const BONES: u8 = 6;

    /// Under the beam, where the neck begins; the hand as it is drawn; and where the fingers of it begin and end, from there: two for the wrists, two for the knees,
    /// and one at the back.
    pub(super) const UNDER: Vec3 = Vec3::new(0.0, 101.0, 0.0);
    pub(super) const PALM: Vec3 = Vec3::new(0.0, 72.0, 0.0);
    const ROOTS: [[f32; 3]; 5] = [[-4.4, -0.6, -2.0], [4.4, -0.6, -2.0], [-2.4, -0.6, -4.4], [2.4, -0.6, -4.4], [0.0, -0.6, 4.4]];
    const TIPS: [[f32; 3]; 5] = [[-14.4, -1.6, -3.4], [14.4, -1.6, -3.4], [-7.4, -1.6, -11.4], [7.4, -1.6, -11.4], [0.0, -1.6, 10.4]];
    /// So long is a string as it is drawn, and so far from the end of it to the crook of the hook.
    const LONG: f32 = 10.0;
    const CROOK: f32 = 3.0;
    /// The highest and the lowest the hand goes.
    const HIGH: f32 = 93.0;
    const LOW: f32 = 34.0;

    fn root(i: usize) -> Vec3 {
        PALM + Vec3::from(ROOTS[i])
    }
    fn tip(i: usize) -> Vec3 {
        PALM + Vec3::from(TIPS[i])
    }

    pub fn gantry(m: &mut M, s: &Look, f: f32) {
        let c = Coat::of(s);
        let k = c.k;
        let on = f > 0.2;
        for q in LR {
            trestle(m, &c, q);
        }
        // ---- the back it goes along under, and short ribs to both sides of that
        chine(m, 13, 4.0, k.bone, k.tint, |t| Vec3::new(-71.0 + 142.0 * t, 112.6 + 1.6 * (t * PI).sin(), 0.0), |_| Vec3::Y);
        // (they come down round whatever goes along in there, the longest in the middle)
        for i in 0..9 {
            let x = -56.0 + 14.0 * i as f32;
            let down = 19.0 - 9.0 * (x / 60.0).powi(2) + 1.4 * (i as f32 * 2.7).sin();
            for z in LR {
                m.horn(&[[x, 113.4, z * 1.6], [x * 1.01, 112.6, z * 9.4], [x * 1.02, 113.0 - down * 0.55, z * 12.6], [x * 1.02, 112.6 - down, z * 9.8]], &[2.2, 1.9, 1.4, 0.4], 4, k.bone, k.tint.scale(0.92 + 0.05 * (i % 2) as f32));
            }
        }
        for z in LR {
            m.b(0.0, 105.8, z * 4.4, 138.0, 1.8, 1.8, "brushed");
            m.b(0.0, 107.4, z * 4.4, 139.0, 1.6, 1.0, k.joint);
        }
        for q in LR {
            m.b(q * 64.0, 105.0, 0.0, 2.0, 5.0, 13.0, "hazard");
        }
        // a plate, that says how much it is allowed to lift. Nobody has asked it to lift that
        m.t(21.0, 104.2, -12.6, 12.0, 6.6, 0.8, c.shell, c.white);
        m.pic(21.0, 104.8, -13.1, 10.4, 5.4, [0.0; 3], "label", hx(0xE8DCC0));
        if on && k.kuro {
            neon(m, [-60.0, 105.4, -5.8], [60.0, 105.4, -5.8], 0.8, c.neon);
        }
        // the wire that feeds it, let hang along the beam in loops
        for i in 0..5 {
            let (a, b) = (-58.0 + 14.0 * i as f32, -44.0 + 14.0 * i as f32);
            m.horn(&M::slack([a, 106.0, 8.2], [b, 106.0, 8.2], 7.0 + 2.0 * (i % 2) as f32, 3), &[0.6], 3, k.hose, RUB);
        }
        carriage(m, &c, on);
        what_hangs_there(m, s, &c, on);
    }

    /// It stands on four long legs, two and two, and they are the legs of something that wades.
    fn trestle(m: &mut M, c: &Coat, q: f32) {
        let k = c.k;
        for z in LR {
            let (hip, knee, foot) = (Vec3::new(q * 66.0, 109.0, z * 2.6), Vec3::new(q * 68.6, 55.0, z * 10.4), Vec3::new(q * 69.4, 3.2, z * 14.0));
            // a hoof, with a wheel in it
            m.taper([foot.x, 0.0, foot.z], [foot.x, 3.6, foot.z], [7.4, 5.6], [4.0, 3.4], 0.0, k.joint, W);
            m.taper([foot.x, 3.4, foot.z], [foot.x, 8.0, foot.z - z * 0.4], [5.0, 4.2], [3.0, 2.8], 0.0, "hazard", W);
            m.horn(&[foot.into(), foot.lerp(knee, 0.16).into(), foot.lerp(knee, 0.86).into(), knee.into()], &[1.6, 1.5, 1.7, 2.7], 5, k.bone, k.tint);
            m.round([knee.x - 2.9, knee.y, knee.z], [knee.x + 2.9, knee.y, knee.z], 2.6, 2.6, 7, c.trim, c.gilt);
            m.horn(&[knee.into(), knee.lerp(hip, 0.14).into(), knee.lerp(hip, 0.86).into(), hip.into()], &[2.7, 1.9, 2.0, 3.4], 5, k.bone, k.tint);
            // a plate over the shin and one over the thigh, and a tendon behind
            m.taper((foot.lerp(knee, 0.24) + Vec3::X * q * 1.4).into(), (foot.lerp(knee, 0.80) + Vec3::X * q * 1.6).into(), [1.4, 3.0], [1.6, 4.2], 0.0, c.shell, c.white);
            m.taper((knee.lerp(hip, 0.18) + Vec3::X * q * 1.7).into(), (knee.lerp(hip, 0.72) + Vec3::X * q * 1.7).into(), [1.6, 4.4], [1.4, 3.0], 0.0, c.shell, c.white);
            m.horn(&[(foot + Vec3::new(0.0, 6.0, z * 2.0)).into(), (knee + Vec3::Z * z * 3.4).into(), (hip + Vec3::new(0.0, -10.0, z * 2.4)).into()], &[0.7], 3, "cable_black", W);
        }
        // hips: a wing of bone to either side, as broad as the beam is, and a pin through both of them
        for z in LR {
            m.taper([q * 66.4, 116.0, z * 9.6], [q * 66.6, 103.0, z * 3.0], [4.6, 7.0], [3.0, 3.4], 0.0, k.bone, k.tint);
            m.horn(&[[q * 58.0, 113.4, z * 6.0], [q * 64.6, 117.4, z * 11.0], [q * 70.6, 114.6, z * 10.0], [q * 71.6, 107.0, z * 5.6]], &[1.0, 2.0, 2.2, 1.0], 5, k.bone, k.tint.scale(1.04));
        }
        m.round([q * 66.0, 109.4, -7.6], [q * 66.0, 109.4, 7.6], 2.1, 2.1, 7, c.trim, c.gilt);
        // and a sinew from there up to the middle of the back, as thick as an arm
        m.horn(&[[q * 64.0, 116.6, 0.0], [q * 40.0, 117.6, 0.0], [q * 12.0, 116.4, 0.0]], &[1.5, 0.9, 0.5], 4, "bio_sinew", W);
        // what keeps the two apart: a rib upside down, a rod, and a chain that has been let out too far
        m.horn(&[[q * 68.8, 40.0, -11.6], [q * 68.8, 32.0, -6.0], [q * 68.8, 30.4, 0.0], [q * 68.8, 32.0, 6.0], [q * 68.8, 40.0, 11.6]], &[1.1, 1.5, 1.6, 1.5, 1.1], 4, k.bone, k.tint.scale(0.94));
        m.round([q * 67.6, 80.0, -7.0], [q * 67.6, 80.0, 7.0], 1.2, 1.2, 6, "brushed", OILED);
        m.horn(&[[q * 66.0, 98.0, -4.0], [q * 66.0, 95.0, 0.0], [q * 66.0, 98.0, 4.0]], &[2.0, 2.4, 2.0], 5, k.joint, W);
        m.horn(&M::slack([q * 68.4, 53.0, -9.0], [q * 68.4, 53.0, 9.0], 9.0, 4), &[0.45], 3, "brushed", OILED);
    }

    /// What goes along under it: a shell on four wheels, a drum, a neck; and the hand.
    fn carriage(m: &mut M, c: &Coat, on: bool) {
        let k = c.k;
        m.joint(CAR, [0.0, 105.0, 0.0], |m| {
            for (x, z) in [(-6.0f32, -1.0f32), (6.0, -1.0), (-6.0, 1.0), (6.0, 1.0)] {
                m.round([x, 108.6, z * 3.6], [x, 108.6, z * 5.8], 1.6, 1.6, 6, c.trim, c.gilt);
            }
            m.taper([0.0, 99.4, 0.0], [0.0, 105.0, 0.0], [12.0, 9.0], [19.0, 13.6], 0.0, k.joint, W);
            for z in LR {
                // two halves of a wing case
                m.taper([-1.0, 104.8, z * 3.4], [-2.4, 100.0, z * 7.6], [19.0, 6.4], [13.0, 1.6], 90.0, c.shell, c.white);
            }
            m.joint(DRUM, [9.6, 102.4, 0.0], |m| {
                m.round([7.0, 102.4, 0.0], [12.2, 102.4, 0.0], 3.0, 3.0, 8, "rope", W);
                for x in [6.8f32, 12.0] {
                    m.round([x, 102.4, 0.0], [x + 0.6, 102.4, 0.0], 3.9, 3.9, 8, c.trim, c.gilt);
                }
            });
            m.round([-7.6, 101.8, 0.0], [-12.4, 101.8, 0.0], 2.9, 2.5, 7, "greeble_dark", W);
            // ---- the neck: they come out of one another like cups
            for i in 0..BONES {
                let y = UNDER.y - (UNDER.y - PALM.y - 1.0) * (i as f32 + 0.5) / BONES as f32;
                m.joint(NECK + i, [0.0, y, 0.0], |m| {
                    m.horn(&[[0.0, y + 2.9, 0.0], [0.0, y + 1.2, 0.0], [0.0, y - 2.6, 0.0]], &[1.7, 3.1, 2.0], 5, k.bone, k.tint.scale(0.93 + 0.05 * (i % 2) as f32));
                    m.taper([0.0, y + 0.6, 1.8], [0.0, y - 1.6, 5.4], [1.6, 1.7], [0.5, 0.6], 0.0, k.bone, k.tint.scale(0.88));
                    m.bar([0.0, y + 5.0, 0.0], [0.0, y - 5.4, 0.0], 1.8, "cable_black", W);
                });
            }
            m.joint(HAND, PALM.into(), |m| hand(m, c, on));
        });
        for i in 0..5 {
            let o = tip(i) - Vec3::Y * 1.0;
            m.joint(STRING + i as u8, o.into(), |m| m.bar(o.into(), (o - Vec3::Y * LONG).into(), 0.36, "rope", hx(0xE8DCC0)));
            let h = o - Vec3::Y * LONG;
            m.joint(HOOK + i as u8, h.into(), |m| {
                let at = |x: f32, y: f32| [h.x, h.y - y, h.z + x];
                m.round(at(0.0, -0.5), at(0.0, 0.7), 0.5, 0.9, 5, c.trim, c.gilt);
                // (the crook of it is bound with leather, for whoever is in it)
                m.horn(&[at(0.0, 0.5), at(1.5, 1.6), at(1.7, 3.0), at(0.4, 4.2), at(-1.3, 3.8), at(-1.8, 2.4)], &[0.5, 0.6, 0.85, 0.9, 0.7, 0.2], 4, if i == 4 { "brushed" } else { "leather" }, if i == 4 { W } else { c.hide });
            });
        }
    }
    /// Palm down, over whoever it has: five fingers, a pulley at the end of each, and an eye in the middle of it.
    fn hand(m: &mut M, c: &Coat, on: bool) {
        let k = c.k;
        let o = PALM;
        m.taper([o.x, o.y + 3.4, o.z], [o.x, o.y + 0.4, o.z - 0.4], [4.4, 4.0], [10.6, 9.6], 0.0, c.shell, c.white);
        m.taper([o.x, o.y + 0.6, o.z - 0.4], [o.x, o.y - 1.6, o.z - 0.4], [11.0, 10.0], [8.0, 7.4], 0.0, k.joint, W);
        m.round([o.x, o.y + 5.0, o.z], [o.x, o.y + 2.6, o.z], 2.4, 2.9, 7, c.trim, c.gilt);
        m.joint(EYE, [o.x, o.y - 1.8, o.z], |m| {
            m.lathe([o.x, o.y - 1.0, o.z], [0.0, -1.0, 0.0], &[[2.2, 0.0], [3.2, 1.2], [2.9, 2.2], [2.2, 2.0]], 8, c.trim, c.gilt);
            disc(m, Vec3::new(o.x, o.y - 3.0, o.z), Vec3::NEG_Y, 2.4, 8, "lens", W, 0.42);
            m.glow = on;
            for q in LR {
                m.r(o.x + q * 3.4, o.y - 2.2, o.z, 1.3, 1.3, 1.6, [0.0; 3], if on { "lamp_white" } else { "glass_dark" }, if on { c.lamp } else { W });
            }
            m.glow = false;
        });
        for i in 0..5 {
            let (a, b) = (root(i), tip(i));
            m.joint(FINGER + i as u8, a.into(), |m| {
                let up = Vec3::Y;
                let mid = a.lerp(b, 0.48) + up * 2.6;
                m.horn(&[a.into(), mid.into(), b.into()], &[1.5, 1.05, 0.8], 5, k.bone, k.tint);
                m.taper((a.lerp(mid, 0.2) + up * 0.9).into(), (mid + up * 0.7).into(), [2.0, 0.7], [1.5, 0.5], turn_to((mid - a).normalize(), Vec3::Y.cross(mid - a).normalize()), c.shell, c.white);
                let side = Vec3::Y.cross(b - a).normalize_or(Vec3::X);
                m.round((b - side * 0.7 - up * 0.3).into(), (b + side * 0.7 - up * 0.3).into(), 1.3, 1.3, 6, c.trim, c.gilt);
            });
        }
    }

    /// A box with two buttons on a wire. Somebody's coat. And a puppet that somebody has made for it, and that it has taken an interest in.
    fn what_hangs_there(m: &mut M, s: &Look, c: &Coat, on: bool) {
        let k = c.k;
        m.joint(PENDANT, [-61.0, 104.0, -8.0], |m| {
            m.bar([-61.0, 104.0, -8.0], [-61.0, 48.0, -8.6], 0.7, "rubber", RUB);
            m.taper([-61.0, 48.4, -8.6], [-61.0, 38.6, -8.6], [3.4, 2.8], [3.0, 2.6], 0.0, "plastic", hx(0xE0A838));
            for (y, t) in [(45.4, "fruit_green"), (41.6, "fruit_red")] {
                m.b(-61.0, y - 0.8, -10.2, 1.6, 1.6, 0.8, t);
            }
        });
        // the coat, on the rod
        let cloth = s.cloth.lerp(hx(0x50504C), 0.5);
        m.r(67.6, 71.4, -0.6, 2.8, 17.0, 9.0, [0.0, 0.0, 3.0], "cloth_twill", cloth);
        m.r(67.4, 80.2, -0.4, 3.6, 2.2, 8.0, [0.0, 0.0, 3.0], "cloth_twill", cloth.scale(0.86));
        m.r(66.4, 70.0, -5.6, 2.2, 14.0, 2.4, [3.0, 0.0, 2.0], "cloth_twill", cloth.scale(0.92));
        // ---- the puppet: two sticks crossed, five threads, and a body of odds and ends. The strings have been mended by something that ties very small knots
        let o = Vec3::new(-66.4, 76.0, -13.2);
        m.joint(DOLL, (o + Vec3::Y * 3.0).into(), |m| {
            m.b(o.x, o.y + 2.0, o.z, 7.0, 0.8, 0.9, "oak_planks");
            m.b(o.x, o.y + 2.7, o.z, 0.9, 0.7, 5.4, "oak_planks");
            let p = |x: f32, y: f32, z: f32| [o.x + x, o.y - y, o.z + z];
            for (a, b) in [([-3.2, -2.0, 0.0], [-2.6, 12.8, -1.0]), ([3.2, -2.0, 0.0], [2.8, 9.4, -1.4]), ([-0.4, -2.4, -2.4], [-0.9, 17.0, -1.0]), ([0.4, -2.4, -2.4], [0.9, 18.0, -0.9]), ([0.0, -2.4, 0.6], [0.0, 6.0, 0.4])] {
                m.bar(p(a[0], a[1], a[2]), p(b[0], b[1], b[2]), 0.18, "rope", IVORY);
            }
            m.taper(p(0.0, 9.0, 0.0), p(0.0, 5.8, 0.0), [1.8, 1.8], [2.6, 2.4], 0.0, "cork", W);
            m.taper(p(0.0, 13.6, 0.0), p(0.0, 9.4, 0.0), [2.2, 1.6], [3.0, 1.8], 0.0, "velvet", hx(0x8A3A3A));
            for q in LR {
                m.bar(p(q * 1.6, 10.0, 0.0), p(q * 2.7, if q > 0.0 { 9.6 } else { 13.0 }, -1.0), 0.7, "oak_planks", W);
                m.bar(p(q * 0.8, 13.4, 0.0), p(q * 0.9, 17.4, -0.8), 0.9, "oak_planks", W);
                m.bar(p(q * 0.9, 17.2, -0.8), p(q * 0.9, 21.0, 0.2), 0.8, "oak_planks", W);
            }
        });
        m.horn(&[[o.x, o.y + 3.0, o.z], [o.x, o.y + 5.4, o.z + 0.4], [-67.4, 82.4, -6.6]], &[0.45], 3, "brushed", W);
        if on {
            m.caged([61.0, 98.6, -9.6], 2.6, c.lamp, true);
        } else {
            m.caged([61.0, 98.6, -9.6], 2.6, W, false);
        }
        m.horn(&[[61.0, 102.0, -9.6], [61.0, 105.0, -8.0], [62.4, 107.0, -4.0]], &[0.8, 0.9, 1.0], 4, k.bone, k.tint);
    }
// ------------------------------------------------------------------------------------ what it does

    // ---- it goes and fetches them, and they come on their own feet, or what looks like it
    const HOIST: u8 = 1;
    const SET: u8 = 2;
    const WALK: u8 = 3;
    const STUMBLE: u8 = 4;
    const FACE: u8 = 5;
    const BOW: u8 = 6;
    const WAVE: u8 = 7;
    // ---- it takes them away
    const LEAVE: u8 = 8;
    const GATHER: u8 = 9;
    const DARK: u8 = 10;
    const RELENT: u8 = 11;
    // ---- and it sees what they are like from behind
    const LAY: u8 = 12;
    const OVER: u8 = 13;
    const BACKS: u8 = 14;
    const JOG: u8 = 15;
    const STAND: u8 = 16;

    /// `Beat::arg`: of the way they have to walk this is so many parts of eight on; and which of the two ways it is. (Of the others it is the dice, or whether it is the second half.)
    const OFF: u8 = 64;
    /// How far out to the side they are fetched from, and taken.
    const FAR: f32 = 45.0;
    /// What they have under their feet, there. (It stands over a belt, as a rule, and they are to be put on to that. Where there is none they climb all the same. For the largest
    /// of them there is no room to be lifted so high: they are left standing where they are.)
    fn floor(l: &Cargo, x: f32) -> f32 {
        (HIGH - 12.0 - l.head[0] - stands(l)).clamp(0.0, 22.0) * ease(((33.0 - x.abs()) / 17.0).clamp(0.0, 1.0))
    }

    fn of_use(l: &Cargo) -> bool {
        matches!(l.sort, Sort::Body | Sort::Head | Sort::Limb)
    }
    /// In how many pieces the way is walked; and somewhere on it they may go down.
    fn walk(v: &mut Vec<Beat>, l: &Cargo, r: &mut Rng, off: u8) {
        let cuts: &[u8] = [&[8u8][..], &[4, 8], &[3, 8], &[5, 8], &[3, 6, 8]][r.below(5)];
        let mut from = 0;
        for c in cuts {
            let part = (c - from) as f32 / 8.0;
            v.push(Beat::of(WALK, from | (c << 3) & 0x38 | off | if *c == 8 { 128 } else { 0 }, r.range(5.2, 6.6) * part * if l.soul { 1.0 } else { 0.8 }));
            if *c < 8 {
                v.push(if r.chance(0.6) { Beat::of(STUMBLE, *c | off, r.range(2.6, 3.4)) } else { Beat::of(WAVE, *c | off, r.range(2.4, 3.2)) });
            }
            from = *c;
        }
    }
    fn bring(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let slow = if l.soul { 1.0 } else { 0.8 };
        let mut v = vec![Beat::of(HOIST, r.below(4) as u8, r.range(3.2, 4.0) * slow), Beat::of(SET, r.below(4) as u8, r.range(2.0, 2.6) * slow)];
        walk(&mut v, l, r, 0);
        v.push(Beat::of(FACE, 0, r.range(1.8, 2.4)));
        if l.soul || r.chance(0.3) {
            v.push(Beat::of(BOW, r.below(2) as u8, r.range(3.0, 4.0)));
        }
        if l.soul && r.chance(0.6) {
            v.push(Beat::of(WAVE, 8, r.range(2.6, 3.4)));
        }
        v.push(Beat::of(STAND, 0, r.range(1.8, 2.4)));
        v
    }
    fn take_away(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let slow = if l.soul { 1.0 } else { 0.8 };
        let mut v = vec![];
        if l.soul && r.chance(0.8) {
            v.push(Beat::of(WAVE, OFF, r.range(2.8, 3.6)));
        }
        v.push(Beat::of(LEAVE, OFF, r.range(2.2, 2.8) * slow));
        walk(&mut v, l, r, OFF);
        v.push(Beat::of(GATHER, OFF, r.range(3.0, 3.8) * slow));
        for i in 0..1 + r.below(3) as u8 {
            v.push(Beat::of(DARK, OFF | i, r.range(2.6, 4.6)));
        }
        v.push(Beat::of(RELENT, OFF, r.range(3.8, 4.8)));
        v.push(Beat::of(STAND, 0, r.range(1.8, 2.4)));
        v
    }
    fn turn_over(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let slow = if l.soul { 1.0 } else { 0.8 };
        let mut v = vec![Beat::of(LAY, 0, r.range(3.0, 3.8) * slow), Beat::of(OVER, 0, r.range(2.8, 3.6) * slow)];
        for i in 0..1 + r.below(2) as u8 {
            v.push(Beat::of(BACKS, i, r.range(2.6, 4.0)));
            if r.chance(0.6) {
                v.push(Beat::of(JOG, 0, r.range(2.2, 2.8)));
            }
        }
        // (on round, or back the way they came)
        v.push(Beat::of(OVER, 1 + r.below(2) as u8, r.range(2.8, 3.6) * slow));
        v.push(Beat::of(STAND, 1, r.range(3.0, 3.8)));
        v
    }
    pub(super) const WAYS: &[Way] = &[
        Way { calls: "bring it", says: "It fetches them from the far end. It does not carry them. It has them walk, and when they are there it has them bow.", plan: bring },
        Way { calls: "take it away", says: "They wave, and walk off, and are folded up under the end of the beam. As a rule it thinks better of it.", plan: take_away },
        Way { calls: "turn it over", says: "Up, on to their back, and round, so that one gets at the other side.", plan: turn_over },
    ];
    pub(super) fn feels(b: &Beat) -> Touch {
        match b.what {
            HOIST | SET | WALK | LAY | OVER => Touch::Carried,
            STUMBLE => Touch::Slipped(Seat::LegL),
            FACE | BOW | WAVE | LEAVE => Touch::Held,
            GATHER => Touch::Pressed,
            DARK => Touch::Waits,
            BACKS => Touch::Looked,
            JOG => Touch::Stripped,
            STAND | RELENT => Touch::LetGo,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------------------------------ whoever is on the strings

    /// Whoever it is, or is not: it makes no difference to it. The end of their neck, how they are turned, their wrists and their ankles, all of it in the space of the crane.
    #[derive(Clone, Copy)]
    struct Puppet {
        at: Vec3,
        turn: Quat,
        limb: [Vec3; 4],
        curl: f32,
        /// how the hand over them is turned, degrees; and how much higher or lower it is than it need be
        yaw: f32,
        high: f32,
        /// how large they are, if there is nobody
        size: f32,
    }
    impl Puppet {
        fn to(self, o: Puppet, k: f32) -> Puppet {
            let f = |a: f32, b: f32| a + (b - a) * k;
            Puppet { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k).normalize(), limb: std::array::from_fn(|i| self.limb[i].lerp(o.limb[i], k)), curl: f(self.curl, o.curl), yaw: f(self.yaw, o.yaw), high: f(self.high, o.high), size: f(self.size, o.size) }
        }
        /// All of it, so far to one side, or up.
        fn by(self, d: Vec3) -> Puppet {
            Puppet { at: self.at + d, limb: self.limb.map(|p| p + d), ..self }
        }
    }
    /// What it goes by. Of a head, or an arm, it takes it that the rest is there. It has always been like that before.
    fn usual(l: &Cargo) -> Cargo {
        if l.sort == Sort::Body && l.hip[1] > 8.0 && l.arm > 3.0 { *l } else { Cargo { half: Vec3::new(9.0, 21.0, 4.8), shoulder: [6.7, 3.2], hip: [2.9, 17.6], arm: 15.6, leg: 21.6, ..*l } }
    }
    fn load(c: &Cue) -> Option<Cargo> {
        c.load.or(c.seats[0].here.then(|| Cargo { fear: c.seats[0].fear, awake: c.seats[0].awake > 0.5, ..Cargo::only_head() })).map(|l| usual(&l))
    }
    /// So high is the end of their neck when their soles are on the ground.
    fn stands(l: &Cargo) -> f32 {
        l.long() - 0.05 * l.leg + 0.4
    }
    /// With their hips there, facing that way, leaning forward by so much; everything else hangs.
    fn hung(l: &Cargo, neck: Vec3, yaw: f32, lean: f32) -> Puppet {
        let turn = Quat::from_rotation_y(yaw.to_radians()) * Quat::from_rotation_x(-lean.to_radians());
        // (it is the hips that stay where they are when somebody bows)
        let hips = neck - Vec3::Y * l.hip[1];
        let at = hips + turn * Vec3::Y * l.hip[1];
        let round = Quat::from_rotation_y(yaw.to_radians());
        let limb = std::array::from_fn(|i| {
            let s = Seat::LIMBS[i];
            let root = at + turn * l.socket(s);
            root + round * Vec3::new(s.side() * if s.arm() { 0.13 } else { 0.03 }, -1.0, if s.arm() { -0.10 } else { 0.0 }).normalize() * if s.arm() { l.arm * 0.96 } else { l.leg * 0.95 }
        });
        Puppet { at, turn, limb, curl: 0.0, yaw, high: 0.0, size: 1.0 }
    }
    /// Their elbows out, so much: for hands on the way to their lap.
    fn wide(l: &Cargo, p: Puppet, much: f32) -> Puppet {
        let mut q = p;
        for (i, x) in LR.into_iter().enumerate() {
            q.limb[i] += (p.turn * Vec3::new(x * 0.8 * l.half.x, 0.0, -0.7 * l.half.z)) * much;
        }
        q
    }
    fn sized(l: &Cargo, k: f32) -> Cargo {
        Cargo { half: l.half * k, shoulder: l.shoulder.map(|v| v * k), hip: l.hip.map(|v| v * k), arm: l.arm * k, leg: l.leg * k, head: l.head.map(|v| v * k), ..*l }
    }
    /// How it walks who does not walk: one knee is drawn up, and let down again further on, and the other hand goes with it. `n`: so many steps. `far`: how long one is.
    fn steps(l: &Cargo, p: Puppet, n: f32, much: f32, climbs: bool) -> Puppet {
        let round = Quat::from_rotation_y(p.yaw.to_radians());
        let far = 0.42 * l.leg;
        let mut q = p;
        for (i, s) in Seat::LIMBS.into_iter().enumerate() {
            let odd = if s.side() > 0.0 { 0.0 } else { 1.0 };
            if s.leg() {
                // half of the time it stands, and the ground goes by under it; the other half it is in the air
                let u = ((n + odd) * 0.5).rem_euclid(1.0) * 2.0;
                let (z, y) = if u < 1.0 { (0.5 - u, 0.0) } else { (ease(u - 1.0) - 0.5, hump(u - 1.0)) };
                let on = round * Vec3::NEG_Z * z * far;
                let step = if climbs { floor(l, p.at.x + on.x) - floor(l, p.at.x) } else { 0.0 };
                q.limb[i] += (on + Vec3::Y * (y * 0.34 * l.leg + step)) * much;
            } else {
                let u = ((n + 1.0 - odd) * PI * 0.5 * 2.0).sin();
                let up = u.max(0.0);
                q.limb[i] += (round * Vec3::new(-s.side() * 0.10, 0.10 + 0.42 * up, -0.16 - 0.44 * up) * l.arm) * much;
            }
        }
        // (up a little on every step, and over the foot that has the weight, if it has any)
        let bob = (n * PI).sin().abs();
        Puppet { at: q.at + (Vec3::Y * (1.1 * bob - 0.6) + round * Vec3::X * 0.8 * (n * PI).sin()) * much, turn: Quat::from_axis_angle(round * Vec3::NEG_Z, 0.06 * (n * PI).sin() * much) * q.turn, ..q }
    }
    /// One hand up beside the head, and it is moved to and fro.
    fn waves(c: &Cue, l: &Cargo, p: Puppet, left: bool, much: f32) -> Puppet {
        let (i, q) = if left { (0, -1.0) } else { (1, 1.0) };
        // (its own clock goes slowly when it has nothing to do)
        let w = (c.t * if c.is(IDLE) { 11.0 } else { 5.2 }).sin();
        let mut o = p;
        let up = p.at + p.turn * (l.socket(Seat::LIMBS[i]) + Vec3::new(q * 0.42 + 0.20 * w, 0.72, -0.34).normalize() * l.arm * 0.90);
        o.limb[i] = p.limb[i].lerp(up, much);
        o
    }
    fn near(c: &Cue) -> f32 {
        c.eye.map_or(0.0, |e| 1.0 - ease(((Vec3::new(e.x, 0.0, e.z).length() - 70.0) / 70.0).clamp(0.0, 1.0)))
    }
    /// How far it has let the hooks down to whoever has come: not while they are under it, or they would have them in their hair.
    fn comes_down(c: &Cue) -> f32 {
        c.eye.map_or(0.0, |e| near(c) * ease(((e.z.abs() - 26.0) / 14.0).max((e.x.abs() - 40.0) / 14.0).clamp(0.0, 1.0)))
    }
    /// Where it rests with them: their feet a hand's breadth over the belt. It rocks them. If there is nobody it practises: five hooks, and they walk up and down.
    /// And whoever comes near is waved to.
    fn rests(c: &Cue, l: &Cargo, there: bool) -> Puppet {
        let e = near(c);
        // (every now and then, and not all day)
        let u = (c.t / 4.4).fract();
        let wave = ease((u / 0.12).clamp(0.0, 1.0)) * (1.0 - ease(((u - 0.44) / 0.12).clamp(0.0, 1.0)));
        let you = c.eye.map_or(0.0, |v| (-v.x).atan2(-v.z).to_degrees().clamp(-50.0, 50.0));
        if there {
            let slow = c.sway(0.27, 0.0);
            let p = hung(l, Vec3::new(3.0 * slow, stands(l) + floor(l, 0.0) + 1.6 + 0.8 * slow * slow, 0.0), you * 0.7 * e + 4.0 * c.sway(0.11, 0.2), 0.0);
            let rock = Quat::from_rotation_z((2.6 * slow).to_radians());
            let mut p = Puppet { turn: rock * p.turn, ..p };
            for (i, late) in [0.1f32, 0.4, 0.3, 0.6].into_iter().enumerate() {
                p.limb[i] += Vec3::new(1.6 * c.sway(0.27, late * 0.3), 0.7 * (1.0 + c.sway(0.41, late)), 0.0);
            }
            // (now with the one, now with the other)
            return waves(c, l, p, ((c.t / 4.4).floor() * 0.618).fract() < 0.5, wave * e);
        }
        // small, and high up: along to the puppet that hangs there, a look at that, and a wave; and back, and a bow to nobody
        let (u, w) = ((c.t / 15.0).fract(), sized(l, 0.56));
        let go = |a: f32, b: f32| ease(((u - a) / (b - a)).clamp(0.0, 1.0));
        let x = 28.0 - 70.0 * go(0.04, 0.38) + 70.0 * go(0.54, 0.86);
        let yaw = 90.0 - 180.0 * go(0.46, 0.54) + 180.0 * go(0.94, 1.0);
        let gone = 70.0 * (go(0.04, 0.38) + go(0.54, 0.86)) / (0.42 * w.leg);
        let moving = ease((3.0 * hump(((u - 0.03) / 0.36).clamp(0.0, 1.0)).max(hump(((u - 0.53) / 0.34).clamp(0.0, 1.0)))).min(1.0));
        let bow = go(0.87, 0.90) * (1.0 - go(0.91, 0.94));
        let p = Puppet { size: 0.56, ..hung(&w, Vec3::new(x, 79.0, 0.0), yaw, 3.0 + 40.0 * bow) };
        let walks = waves(c, &w, steps(&w, p, gone, moving, false), true, go(0.39, 0.41) * (1.0 - go(0.44, 0.46)));
        // as large as whoever has come: it waves; and then it holds them out, one for each wrist and each knee, and one for the back of the neck, and waits
        let g = hung(l, Vec3::new(0.0, stands(l) + floor(l, 0.0) + 1.0 + 0.6 * c.sway(0.3, 0.0), 0.0), you, 0.0);
        let mut out = g;
        for (i, s) in Seat::LIMBS.into_iter().enumerate() {
            let way = if s.arm() { Vec3::new(s.side() * 0.80, -0.52, -0.30) } else { Vec3::new(s.side() * 0.22, -0.96, -0.10) };
            out.limb[i] = out.at + out.turn * (l.socket(s) + way.normalize() * if s.arm() { l.arm } else { l.leg } * (0.95 + 0.02 * c.sway(0.5, 0.23 * i as f32)));
        }
        walks.to(waves(c, l, out, true, wave), comes_down(c))
    }

    /// How far on the way they are when a beat begins and when it is over, in parts of all of it; and where that is.
    fn along(c: &Cue) -> (f32, f32) {
        let a = c.beat.arg;
        match c.beat.what {
            WALK => ((a & 7) as f32 / 8.0, if a & 128 > 0 { 1.0 } else { ((a >> 3) & 7) as f32 / 8.0 }),
            _ => { let k = (a & 15) as f32 / 8.0; (k, k) }
        }
    }
    /// Where they are. (Whatever is asked of an arm or a leg, it is no longer than it is; and the hook goes where the hand goes.)
    fn whom(c: &Cue, l: &Cargo, there: bool) -> Puppet {
        let mut p = asked(c, l, there);
        let l = &sized(l, p.size);
        for (i, s) in Seat::LIMBS.into_iter().enumerate() {
            let root = p.at + p.turn * l.socket(s);
            // (a knee is never quite straight on a string)
            p.limb[i] = root + (p.limb[i] - root).clamp_length_max(if s.arm() { l.arm * 0.985 } else { l.leg * 0.955 });
        }
        p
    }
    fn asked(c: &Cue, l: &Cargo, there: bool) -> Puppet {
        let (b, high) = (c.beat, stands(l));
        let off = b.arg & OFF > 0;
        // from the left to the middle, or from the middle to the right; and they look where they are going
        let way = |k: f32| if off { FAR * k } else { -FAR * (1.0 - k) };
        let rest = rests(c, l, true);
        let front = |x: f32, up: f32| hung(l, Vec3::new(x, high + floor(l, x) + up, 0.0), 0.0, 0.0);
        let going = |x: f32, up: f32| hung(l, Vec3::new(x, high + floor(l, x) + up, 0.0), -90.0, 2.0);
        // (as high as there is room)
        let top = (90.0 - l.head[0] - 9.0 - high).max(3.0);
        // folded up small, up there, like something that is put away
        let folded = |x: f32| {
            let p = hung(l, Vec3::new(x, high + top, 0.0), -90.0, 12.0);
            let round = Quat::from_rotation_y(-PI * 0.5);
            let mut p = Puppet { curl: 0.85, high: -1.0, ..p };
            for (i, s) in Seat::LIMBS.into_iter().enumerate() {
                p.limb[i] = p.at + round * if s.leg() { Vec3::new(s.side() * 2.6, -l.hip[1] - 0.30 * l.leg, -0.34 * l.leg) } else { Vec3::new(s.side() * 2.0, -l.hip[1] * 0.72, -0.62 * l.arm) };
            }
            p
        };
        // on their back in the air, and turned about themselves by so much
        let lying = |roll: f32, k: f32| {
            let turn = Quat::from_axis_angle(Vec3::X, roll.to_radians()) * both(Vec3::Y, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y);
            let at = Vec3::new(-0.5 * l.hip[1] - 0.12 * l.leg, high * 0.5 + 16.0 + 0.6 * c.sway(0.2, 0.0), 0.0);
            let limb = std::array::from_fn(|i| {
                let s = Seat::LIMBS[i];
                // (whatever is not lifted hangs down, and more of it on one's face than on one's back)
                let out = if s.leg() { Vec3::new(s.side() * 0.12, -0.99, 0.0) } else { Vec3::new(s.side() * 0.80, -0.55, 0.0) };
                let p = at + turn * (l.socket(s) + out.normalize() * if s.arm() { l.arm * 0.92 } else { l.leg * 0.97 });
                p - Vec3::Y * if s.arm() { 3.0 } else { 1.5 } * k
            });
            Puppet { at, turn, limb, curl: 0.0, yaw: -90.0, high: 5.0, size: 1.0 }
        };
        match b.what {
            HOIST => {
                // straight up, and off with them to the far end. There is no walking on the way there
                let up = Puppet { ..folded(0.0) };
                let k = c.from(0.0, 0.42);
                let p = rest.to(Puppet { curl: 0.5, ..hung(l, Vec3::new(0.0, high + top * 0.8, 0.0), 0.0, 0.0) }, k).to(up, c.from(0.24, 0.60));
                let x = -FAR * c.from(0.30, 1.0);
                wide(l, p, hump(c.from(0.05, 0.62))).by(Vec3::X * x)
            }
            SET => {
                // (the feet come first, and find that there is a floor; the knees give a little, and are straightened)
                let give = 2.4 * c.over(0.62, 0.70, 0.76, 0.92);
                let p = folded(-FAR).to(going(-FAR, 0.0), c.from(0.0, 0.66));
                Puppet { at: p.at - Vec3::Y * give, ..wide(l, p, hump(c.from(0.0, 0.66))) }
            }
            WALK => {
                let (a, z) = along(c);
                let k = c.k * c.k * (3.0 - 2.0 * c.k) * 0.5 + c.k * 0.5;
                let on = a + (z - a) * k;
                let n = (FAR * on / (0.42 * l.leg)).max(0.0);
                let much = ease((c.k * b.secs / 0.5).min(1.0)) * ease(((1.0 - c.k) * b.secs / 0.5).min(1.0));
                steps(l, going(way(on), 0.0), n, much, true)
            }
            STUMBLE => {
                // one string goes slack. They are on one knee before it has noticed; and it is all put right, and the skirt too
                let x = way(along(c).0);
                let p = going(x, 0.0);
                let down = c.over(0.04, 0.22, 0.48, 0.74);
                let round = Quat::from_rotation_y(-PI * 0.5);
                let mut q = hung(l, Vec3::new(x + 3.0 * down, high + floor(l, x) - 0.40 * l.leg * down, 0.0), -90.0, 2.0 + 20.0 * down);
                let under = |i: usize, z: f32| p.limb[i] + (round * Vec3::Z * z + Vec3::Y * (floor(l, x - z) - floor(l, x)).clamp(-4.0, 3.0)) * down;
                q.limb[2] = under(2, 0.44 * l.leg);
                q.limb[3] = under(3, -0.30 * l.leg);
                q.limb[0] = q.limb[0].lerp(Vec3::new(x, 4.0 + floor(l, x + 0.7 * l.arm), 0.0) + round * Vec3::new(-6.0, 0.0, -0.8 * l.arm), down);
                // up, and shaken out
                let shake = c.over(0.78, 0.82, 0.92, 1.0) * (c.since() * 21.0).sin();
                q.by(Vec3::Y * 0.7 * shake)
            }
            FACE => {
                let u = c.from(0.05, 0.85);
                let p = hung(l, Vec3::new(0.0, high + floor(l, 0.0), 0.0), -90.0 * (1.0 - u), 2.0 * (1.0 - u));
                steps(l, p, 3.0 * u, c.over(0.05, 0.2, 0.7, 0.85) * 0.6, false)
            }
            BOW => {
                let k = c.over(0.06, 0.34, 0.60, 0.92);
                let mut p = hung(l, Vec3::new(0.0, high + floor(l, 0.0), 2.4 * k), 0.0, 46.0 * (5.0 / l.half.z.max(5.0)) * k);
                // one hand to the middle, the other out to the side, as somebody has shown it; and a foot put back
                let (a, o) = if b.arg == 0 { (0, 1) } else { (1, 0) };
                let side = if a == 0 { -1.0 } else { 1.0 };
                p.limb[a] = p.limb[a].lerp(p.at + p.turn * Vec3::new(side * 0.6, -0.62 * l.hip[1], -l.half.z - 2.4), k);
                p.limb[o] = p.limb[o].lerp(p.at + p.turn * (l.socket(Seat::LIMBS[o]) + Vec3::new(-side * 0.86, 0.30, -0.30).normalize() * l.arm * 0.94), k);
                p.limb[2 + o] += Vec3::new(side * 1.0, 0.4, 5.4) * k;
                p
            }
            WAVE => {
                let x = way(along(c).0);
                let on = off && along(c).0 > 0.0 || !off && along(c).0 < 1.0;
                let p = if on { hung(l, Vec3::new(x, high + floor(l, x), 0.0), -90.0 + 64.0 * c.over(0.0, 0.2, 0.78, 1.0), 2.0) } else if off { rest.to(front(0.0, 1.0), c.from(0.0, 0.25)) } else { front(0.0, 0.0) };
                waves(c, l, p, c.die(3) < 0.5, c.over(0.08, 0.28, 0.72, 0.94))
            }
            LEAVE => {
                let u = c.from(0.10, 0.90);
                let p = hung(l, Vec3::new(0.0, high + floor(l, 0.0) + 1.0 * (1.0 - u), 0.0), -90.0 * u, 2.0 * u);
                let from = if c.was.what == WAVE { front(0.0, 1.0) } else { rest };
                from.to(steps(l, p, 3.0 * u, c.over(0.1, 0.25, 0.75, 0.9) * 0.6, false), c.from(0.0, 0.2))
            }
            GATHER => {
                // up; and then the knees, and the hands, and it is all pushed together a little more
                let p = going(FAR, 0.0).to(Puppet { limb: going(FAR, top).limb, ..folded(FAR) }, c.from(0.0, 0.62)).to(folded(FAR), c.from(0.34, 0.80));
                Puppet { high: p.high - 2.0 * hump(c.from(0.78, 1.0)), ..wide(l, p, hump(c.from(0.34, 0.80))) }
            }
            DARK => {
                // it swings a little, up there. A foot has slipped out, and is put back
                let mut p = folded(FAR);
                let slip = c.over(0.24, 0.32, 0.62, 0.86);
                p.limb[2 + (b.arg & 1) as usize] += Vec3::new(2.0, -0.44 * l.leg, 0.0) * slip;
                let w = 1.6 * c.sway(0.21, 0.0);
                Puppet { turn: Quat::from_rotation_x((2.0 * w).to_radians()) * p.turn, ..p.by(Vec3::Z * 0.6 * w) }
            }
            RELENT => {
                let x = FAR * (1.0 - c.from(0.06, 0.80));
                wide(l, folded(0.0).to(front(0.0, 1.4), c.from(0.40, 1.0)), hump(c.from(0.40, 1.0))).by(Vec3::X * x)
            }
            LAY => {
                // (first the feet leave the ground, and then the ground is where their backs are)
                let k = c.from(0.04, 0.92);
                let p = rest.to(lying(0.0, 1.0), k).by(Vec3::Y * 6.0 * hump(k));
                Puppet { high: p.high + 16.0 * hump(c.from(0.10, 0.96)), ..p }
            }
            OVER => {
                let (a, z) = match b.arg { 0 => (0.0, 180.0), 1 => (180.0, 360.0), _ => (180.0, 0.0) };
                // (a third of the way, and stop; and then the rest)
                let k = 0.30 * c.from(0.04, 0.34) + 0.70 * c.from(0.44, 0.94);
                lying(a + (z - a) * k, 1.0)
            }
            BACKS => {
                // it picks one of them up by the wrist, or by the knee, has a look under it, and lets it drop
                let mut p = lying(180.0, 1.0);
                let i = (c.die(20 + b.arg as i64) * 4.0) as usize % 4;
                let up = c.over(0.12, 0.40, 0.62, 0.76);
                let (root, leg) = (p.at + p.turn * l.socket(Seat::LIMBS[i]), i > 1);
                let out = p.turn * Vec3::new(Seat::LIMBS[i].side() * if leg { 0.34 } else { 0.72 }, if leg { -0.86 } else { -0.30 }, 0.0) + Vec3::Y * if leg { 0.46 } else { 0.62 };
                p.limb[i] = p.limb[i].lerp(root + out.normalize() * if leg { l.leg } else { l.arm } * 0.97, up);
                // (and it goes on swinging for a while)
                let after = ((c.k - 0.76) * b.secs).max(0.0);
                p.limb[i] += Vec3::X * 2.4 * (after * 7.0).sin() * (-2.4 * after).exp() * ease((after * 5.0).min(1.0));
                p
            }
            JOG => {
                let k = c.over(0.10, 0.16, 0.62, 0.74);
                let j = (c.since() * 15.0).sin();
                let p = lying(180.0, 1.0).by(Vec3::Y * 1.4 * j * k);
                let mut p = p;
                for i in 0..4 {
                    p.limb[i] += Vec3::new(0.0, -2.0 * (c.since() * 15.0 - 0.9).sin(), 0.0) * k;
                }
                p
            }
            STAND => {
                let from = if b.arg == 0 { front(0.0, if c.was.what == RELENT { 1.4 } else { 0.0 }) } else { lying(0.0, 1.0) };
                let p = from.to(rest, c.from(0.04, 0.96));
                Puppet { high: p.high + if b.arg == 0 { 0.0 } else { 16.0 * hump(c.from(0.0, 0.92)) }, ..p }
            }
            _ => if there { rest } else { rests(c, l, false) },
        }
    }
    /// The knee of a leg between there and there, that bends to the front.
    fn knee(l: &Cargo, p: &Puppet, i: usize) -> Vec3 {
        let (hip, foot) = (p.at + p.turn * l.socket(Seat::LIMBS[i]), p.limb[i]);
        let d = (foot - hip).length();
        let out = ((l.leg * 0.5).powi(2) - (d * 0.5).powi(2)).max(0.0).sqrt();
        // (to the front, and up, when the foot is on a step)
        let ahead = p.turn * Vec3::new(0.0, 0.55, -1.0).normalize();
        let w = (foot - hip).normalize_or(Vec3::NEG_Y);
        hip.lerp(foot, 0.5) + (ahead - w * ahead.dot(w)).normalize_or(ahead) * (out + 1.6)
    }

    // ------------------------------------------------------------------------------------ how it stands

    pub(super) fn pose(c: &Cue, j: &mut Joints) {
        let l = load(c);
        let who = l.unwrap_or(usual(&Cargo { soul: false, awake: false, ..Cargo::only_head() }));
        let p = whom(c, &who, l.is_some());
        let who = sized(&who, p.size);
        let round = Quat::from_rotation_y(p.yaw.to_radians());
        // ---- the hand is over them, as high as the strings want it; and the carriage over that. It pulls a little, for it is it that does the walking
        let mid = p.at.lerp(p.at + p.turn * Vec3::NEG_Y * who.hip[1], 0.6 * ease(((p.high - 0.5) / 4.0).clamp(0.0, 1.0)));
        let crown = p.at.y.max(p.at.y + (p.turn * Vec3::Y).y * who.head[0]);
        // (over their heads, and over their hands too, when one of those goes up)
        let (a, b) = (crown + 11.0 + p.high, p.limb[0].y.max(p.limb[1].y) + 9.0);
        let palm = Vec3::new(mid.x, (0.5 * (a + b + ((a - b).powi(2) + 6.0).sqrt())).clamp(LOW, HIGH - 1.0), mid.z * 0.5);
        let x = (palm.x + 0.9 * c.sway(0.23, 0.0)).clamp(-56.0, 56.0);
        j.slide(CAR, Vec3::X * x);
        j.turn(DRUM, Vec3::X, palm.y * 14.0);
        let car = Vec3::X * x;
        for i in 0..BONES {
            let y = UNDER.y - (UNDER.y - PALM.y - 1.0) * (i as f32 + 0.5) / BONES as f32;
            let k = (i as f32 + 0.5) / BONES as f32;
            // (it hangs as a neck does that is bent over something: straight at both ends)
            let at = (UNDER + car).lerp(palm + Vec3::Y * 4.4, k) + (palm + Vec3::Y * 4.4 - UNDER - car).with_y(0.0) * (ease(k) - k) + Vec3::Z * hump(k) * (0.10 * (30.0 - (UNDER.y - palm.y)).max(0.0) + 0.6 * c.sway(0.17, 0.1 * i as f32));
            j.slide(NECK + i, at - car - Vec3::Y * y);
            j.turn(NECK + i, Vec3::Y, p.yaw * k * 0.8);
        }
        let nod = Quat::from_rotation_z((2.5 * c.sway(0.31, 0.0)).to_radians());
        let hand = round * nod;
        j.slide(HAND, palm - car - PALM).face(HAND, hand, 1.0);

        // ---- each finger goes up with what hangs on it, and the string is as long as it has to be
        let hung = |i: usize| -> (Vec3, f32) {
            match i {
                0 | 1 => { let s = Seat::LIMBS[i]; (p.limb[i], ((p.limb[i].y - (p.at + p.turn * who.socket(s)).y + who.arm * 0.95) / who.arm).clamp(0.0, 1.6)) }
                2 | 3 => (knee(&who, &p, i), ((p.limb[i].y - (p.at.y - who.long())) / who.leg).clamp(0.0, 1.0) * 1.4),
                // (whoever lies has it at the back of the neck as well, and the string goes past the ear)
                _ => (p.at + p.turn * Vec3::new(0.0, -1.8, who.half.z.min(8.0) + 0.5), 0.2),
            }
        };
        for i in 0..5usize {
            let (to, up) = hung(i);
            let axis = Vec3::Y.cross(tip(i) - root(i)).normalize_or(Vec3::X);
            j.turn(FINGER + i as u8, axis, -20.0 * up - 3.0 * c.sway(0.4, 0.17 * i as f32) + 6.0);
            let from = j.point(FINGER + i as u8, (tip(i) - Vec3::Y * 1.0).into());
            let way = (from - to).normalize_or(Vec3::Y);
            let hook = to + way * CROOK;
            let o = tip(i) - Vec3::Y * 1.0;
            j.slide(STRING + i as u8, from - o).aim(STRING + i as u8, Vec3::NEG_Y, hook, 1.0).size(STRING + i as u8, Vec3::new(1.0, ((from - hook).length() / LONG).max(0.05), 1.0));
            let h = o - Vec3::Y * LONG;
            j.slide(HOOK + i as u8, hook - h).face(HOOK + i as u8, both(Vec3::Y, Vec3::Z, way, round * if i == 4 { Vec3::NEG_Z } else { Vec3::Z }), 1.0);
        }
        // ---- what it looks at: their face, if one can see it from there; or along their back; or whoever has come
        let face = p.at + p.turn * Vec3::new(0.0, who.head[0] * 0.6, -4.0);
        let look = match c.beat.what {
            IDLE => face.lerp(c.eye.unwrap_or(face), near(c) * if l.is_some() { ease(((c.t * 0.21).sin() * 2.0 - 0.6).clamp(0.0, 1.0)) } else { 1.0 }),
            BACKS => p.at.lerp(p.at + p.turn * Vec3::NEG_Y * who.long(), 0.5 - 0.5 * (c.k * TAU).cos()),
            DARK => c.eye.unwrap_or(face),
            BOW => face.lerp(c.eye.unwrap_or(Vec3::new(0.0, 50.0, -90.0)), c.over(0.3, 0.45, 0.6, 0.8)),
            _ => face,
        };
        let from = j.pivot(EYE);
        j.face(EYE, Quat::from_rotation_arc(Vec3::NEG_Y, (look - from).normalize_or(Vec3::NEG_Y).with_y(-0.25).normalize().lerp((look - from).normalize_or(Vec3::NEG_Y), 0.7).normalize_or(Vec3::NEG_Y)), 0.8);
        // ---- and what hangs there
        j.turn(PENDANT, Vec3::X, 1.6 * c.sway(0.19, 0.0)).turn(PENDANT, Vec3::Z, 1.2 * c.sway(0.15, 0.4));
        // (it hangs in a draught, no doubt)
        let turned = ease(((-20.0 - x) / 20.0).clamp(0.0, 1.0));
        j.turn(DOLL, Vec3::Y, 7.0 * c.sway(0.053, 0.0) - 62.0 * turned).turn(DOLL, Vec3::X, 1.6 * c.sway(0.23, 0.3));
    }

    pub(super) fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
        if hand != 0 {
            return None;
        }
        let was = c.load.unwrap_or(Cargo::only_head());
        let l = usual(&was);
        let p = whom(c, &l, true);
        if was.sort == Sort::Limb {
            // (it hangs by the one end, and does what it can)
            let up = p.turn * Vec3::NEG_Y;
            return Some(Grip::new(place(p.at + up * (was.half.y - 1.0), p.turn)));
        }
        let mut h = Held::hung();
        let back = place(p.at, p.turn).inverse();
        h.curl = p.curl * 0.6;
        for (i, s) in Seat::LIMBS.into_iter().enumerate().filter(|x| was.has(x.1)) {
            let from = l.socket(s);
            let q = back.transform_point3(p.limb[i]) - from;
            h.at[i] = Some(from + q.clamp_length_max(if s.arm() { l.arm } else { l.leg } * 0.99));
        }
        h.sway = match c.beat.what { WALK => [3.0 * (c.since() * 4.0).sin(), 0.0], _ => [0.0; 2] };
        h.shake = match c.beat.what { JOG => 0.5 * c.over(0.10, 0.16, 0.62, 0.74), STUMBLE => 0.25 * c.over(0.78, 0.82, 0.92, 1.0), _ => 0.0 };
        Some(Grip { at: place(p.at, p.turn), held: h })
    }

    pub(super) fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
        if c.full < 0.2 {
            return;
        }
        let e = j.pivot(EYE);
        out.push(Fx { what: Stuff::Glow, at: e - Vec3::Y * 6.0, way: Vec3::X * 64.0, much: if c.is(DARK) { 0.25 } else { 0.55 }, hue: 0xFFE8C8 });
        out.push(Fx { what: Stuff::Glow, at: Vec3::new(61.0, 97.0, -12.0), way: Vec3::X * 70.0, much: 0.35, hue: 0xFFC080 });
        if c.is(JOG) && c.k > 0.14 && c.k < 0.66 {
            // (there is always something loose)
            let l = load(c).unwrap_or(usual(&Cargo::only_head()));
            let p = whom(c, &l, true);
            out.push(Fx { what: Stuff::Shards, at: p.at + p.turn * Vec3::new(0.0, -0.5 * l.hip[1], -5.0), way: Vec3::new(4.0 * (c.t * 7.0).sin(), -34.0, 0.0), much: 0.5, hue: 0xC8B890 });
        }
        if c.is(STUMBLE) && c.k > 0.18 && c.k < 0.34 {
            let x = whom(c, &load(c).unwrap_or(usual(&Cargo::only_head())), true).at.x;
            out.push(Fx { what: Stuff::Dust, at: Vec3::new(x, 1.0, 0.0), way: Vec3::new(10.0, 3.0, 0.0), much: 0.6, hue: 0x9A8E80 });
        }
    }
    pub(super) fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            HOIST => &[Heard(0.03, "hoist", 0.4), Heard(0.34, "trolley", 0.45), Heard(0.92, "wire_taut", 0.3)],
            SET => &[Heard(0.05, "wire_run", 0.35), Heard(0.70, "tock", 0.3)],
            WALK => &[Heard(0.08, "tock", 0.35), Heard(0.24, "tock", 0.35), Heard(0.38, "tock", 0.35), Heard(0.52, "tock", 0.35), Heard(0.66, "tock", 0.35), Heard(0.80, "tock", 0.35), Heard(0.93, "tock", 0.35)],
            STUMBLE => &[Heard(0.05, "wire_run", 0.3), Heard(0.18, "thud", 0.5), Heard(0.54, "hoist", 0.3), Heard(0.80, "cloth", 0.3)],
            FACE | LEAVE => &[Heard(0.10, "rope_pull", 0.25), Heard(0.40, "tock", 0.3), Heard(0.72, "tock", 0.3)],
            BOW => &[Heard(0.10, "rope_pull", 0.3), Heard(0.64, "rope_pull", 0.25)],
            WAVE => &[Heard(0.12, "rope_pull", 0.25), Heard(0.40, "tick", 0.2), Heard(0.56, "tick", 0.2)],
            GATHER => &[Heard(0.03, "hoist", 0.4), Heard(0.40, "rope_pull", 0.3), Heard(0.84, "cloth", 0.3)],
            DARK => &[Heard(0.28, "wire_run", 0.2), Heard(0.70, "rope_pull", 0.25)],
            RELENT => &[Heard(0.06, "trolley", 0.45), Heard(0.44, "wire_run", 0.35)],
            LAY => &[Heard(0.04, "hoist", 0.35), Heard(0.50, "rope_pull", 0.3)],
            OVER => &[Heard(0.06, "rope_pull", 0.3), Heard(0.46, "wire_taut", 0.3), Heard(0.90, "cloth", 0.25)],
            BACKS => &[Heard(0.10, "aperture", 0.25)],
            JOG => &[Heard(0.12, "rattle", 0.4), Heard(0.34, "rattle", 0.4), Heard(0.60, "clink", 0.3)],
            STAND => &[Heard(0.06, "wire_run", 0.3)],
            _ => &[],
        }
    }
}
pub use crane::gantry;

// ================================================================================================ the booth

/// The booth. Whoever stood in it has left the wall behind them clean, in their shape, and that is the only clean thing in there.
mod booth {
    use super::*;

    // ---- the joints: what they stand on, and what comes up out of that for whoever cannot; the ring under the ceiling, its two rods and the rib that goes up and down
    // on them, with three nozzles; what goes round with them: two straps with a loop to each, and the arm that has the mask; the other arm, with a plate and a brush
    pub(super) const PLATE: u8 = 1;
    pub(super) const PEG: u8 = 2;
    pub(super) const CUP: u8 = 3;
    pub(super) const RING: u8 = 4;
    pub(super) const ROD: [u8; 2] = [5, 6];
    pub(super) const RIB: u8 = 7;
    pub(super) const JET: [u8; 3] = [8, 9, 10];
    pub(super) const DISC: u8 = 11;
    pub(super) const STRAP: [u8; 2] = [12, 13];
    pub(super) const LOOP: [u8; 2] = [14, 15];
    pub(super) const ARM: [u8; 3] = [16, 17, 18];
    pub(super) const HAND: [u8; 3] = [19, 20, 21];
    // ---- what it breathes with: two lungs on the roof, three gills in its brow, and the strips in the door
    pub(super) const LUNG: [u8; 2] = [22, 23];
    pub(super) const GILL: [u8; 3] = [24, 25, 26];
    pub(super) const STRIPS: [u8; 2] = [27, 28];
    pub(super) const DIGIT: [u8; 3] = [29, 30, 31];
    pub(super) const WHEEL: u8 = 32;
    pub(super) const NUMBER: u8 = 33;

    /// Where one stands; how high it is in there; where the rib is when it has nothing to do, and how far out it and its rods are.
    pub(super) const FEET: Vec3 = Vec3::new(0.0, 4.7, -2.0);
    pub(super) const CEIL: f32 = 76.0;
    pub(super) const HALO: f32 = 67.0;
    pub(super) const ROUND: f32 = 16.6;
    const RODS: f32 = 18.6;
    /// The arm of the mask, folded as it is drawn: the shoulder, the elbow, and the pin the mask hangs on. (Both lengths are the same, or it would turn over.)
    pub(super) const MASK: [Vec3; 3] = [Vec3::new(0.0, 74.6, -15.0), Vec3::new(8.8, 67.7, -12.0), Vec3::new(0.0, 60.8, -9.0)];
    /// And the other one, that hangs beside the door.
    pub(super) const PLATED: [Vec3; 3] = [Vec3::new(22.6, 75.0, -19.6), Vec3::new(24.6, 54.6314, -19.9), Vec3::new(23.4, 34.2, -20.2)];
    /// The straps, as they are drawn: where they come out of the ceiling, and so long.
    pub(super) const HUNG: [Vec3; 2] = [Vec3::new(-9.6, 74.6, 0.0), Vec3::new(9.6, 74.6, 0.0)];
    pub(super) const LONG: f32 = 12.0;

    /// What they have been done in. (Not everybody has asked for it.)
    pub(super) const DYES: [u32; 7] = [0xC8503C, 0x3E7AA0, 0xE0B030, 0x5E9A70, 0xE8E4DC, 0x8A5AA0, 0xE08098];

    pub fn paint_booth(m: &mut M, s: &Look, f: f32) {
        let c = Coat::of(s);
        let on = f > 0.2;
        cabinet(m, s, &c, on);
        wall(m, s, &c);
        hood(m, s, &c, on);
        inside(m, s, &c);
        left_there(m, s, &c);
    }
    fn dye(s: &Look, i: i64) -> Rgb {
        hx(DYES[(s.h(7200 + i) * 7.0) as usize % 7])
    }

    /// Ribs, from a spine at the back round to the two posts in front, and enamel over them, plate over plate.
    fn cabinet(m: &mut M, s: &Look, c: &Coat, on: bool) {
        let k = c.k;
        // ---- what it stands on: a tray, with a sill that everybody has dripped on
        m.taper([0.0, 0.0, 0.0], [0.0, 3.2, 0.0], [68.0, 46.0], [62.0, 43.0], 0.0, k.joint, W);
        m.b(0.0, 3.2, -1.0, 56.0, 0.3, 40.0, "grate");
        m.b(0.0, 1.0, -22.6, 60.0, 2.4, 1.4, c.trim);
        // ---- the spine, outside, and what comes in over it
        chine(m, 8, 1.9, k.bone, k.tint, |t| Vec3::new(0.0, 5.0 + 72.0 * t, 20.8 + 0.6 * (t * PI).sin()), |_| Vec3::Z);
        for (i, y) in [15.0f32, 27.0, 39.5, 52.0, 64.0].into_iter().enumerate() {
            let wide = 1.0 + 0.035 * (i as f32 * 0.8).sin();
            for q in LR {
                m.horn(&[[q * 18.0, y + 1.0, 19.4], [q * 26.6 * wide, y - 0.4, 11.0], [q * 28.8 * wide, y - 2.6, -5.0], [q * 27.6, y - 4.6, -18.0]], &[1.5, 1.7, 1.4, 0.8], 4, k.bone, k.tint.scale(0.90 + 0.04 * (i % 2) as f32));
            }
        }
        // ---- the posts: thigh and shin, and a knee between them
        for q in LR {
            m.horn(&[[q * 31.0, 2.0, -19.4], [q * 30.0, 8.0, -19.6], [q * 30.6, 30.0, -20.0], [q * 30.0, 38.0, -20.2], [q * 30.8, 46.0, -20.0], [q * 30.4, 70.0, -19.4], [q * 28.6, 79.0, -18.6]], &[3.6, 2.3, 1.8, 2.8, 1.9, 1.9, 3.2], 5, k.bone, k.tint);
            m.round([q * 30.2, 38.0, -23.0], [q * 30.2, 38.0, -17.4], 1.6, 1.6, 6, c.trim, c.gilt);
            // the enamel. It laps, as a beetle's does
            for i in 0..4 {
                let y = 3.6 + 18.0 * i as f32;
                m.taper([q * 33.4, y, 1.6], [q * 31.0, y + 20.0, 1.6], [3.2, 39.0], [1.0, 37.0], 0.0, c.shell, c.white.scale(0.97 + 0.02 * (i % 2) as f32));
            }
            for i in 0..3 {
                let y = 3.6 + 24.0 * i as f32;
                m.taper([q * 17.4, y, 21.4], [q * 17.0, y + 25.6, 19.8], [31.0, 2.2], [29.0, 0.7], 0.0, c.shell, c.white.scale(0.94));
            }
            // and ribs over that again, from the spine right round to the posts, for it is them that hold it together
            for (i, y) in [21.6f32, 39.6, 57.6].into_iter().enumerate() {
                m.horn(&[[q * 1.6, y + 3.4, 22.6], [q * 22.0, y + 2.6, 23.2], [q * 34.2, y + 1.0, 14.0], [q * 34.8, y - 0.6, -6.0], [q * 31.4, y - 2.4, -18.6]], &[1.5, 1.4, 1.5, 1.2, 0.7], 4, k.bone, k.tint.scale(0.95 + 0.03 * i as f32));
                // (what it cannot swallow comes out at the side)
                let (x, z) = (q * 34.0, 3.0 + 1.5 * (i as f32 * 2.0).sin());
                m.taper([x - q * 0.4, y + 9.8, z], [x + q * 0.9, y + 7.4, z], [0.8, 19.0], [2.0, 19.0], 0.0, c.shell, c.white.scale(0.9));
                m.decal([[x + q * 0.12, y + 7.6, z + q * 9.0], [x + q * 0.12, y + 5.4, z + q * 9.0], [x + q * 0.12, y + 5.4, z - q * 9.0], [x + q * 0.12, y + 7.6, z - q * 9.0]], "cast_black", hx(0x50484A));
                for n in 0..3i64 {
                    let h = |v: i64| s.h(8200 + i as i64 * 31 + n * 7 + v + if q > 0.0 { 400 } else { 0 });
                    let (z, w, l) = (z - 7.0 + 6.0 * n as f32 + 2.0 * h(0), 0.5 + 1.0 * h(1), 1.4 + 3.6 * h(2));
                    let x = x + q * 0.36;
                    m.decal([[x, y + 6.0, z + q * w], [x + q * 0.4, y + 6.0 - l, z + q * w * 0.4], [x + q * 0.4, y + 6.0 - l, z - q * w * 0.4], [x, y + 6.0, z - q * w]], "plastic", dye(s, 200 + i as i64 * 5 + n));
                }
            }
        }
        for i in 0..14i64 {
            let h = |n: i64| s.h(8000 + i * 7 + n);
            let (q, z, y) = (LR[i as usize % 2], 14.0 - 26.0 * h(0), 14.0 + 50.0 * h(1));
            let (w, l) = (3.0 + 4.0 * h(2), 4.0 + 6.0 * h(3));
            let x = q * (31.2 - 0.02 * i as f32 - 0.03 * (y - 40.0).max(0.0));
            let p = [[x, y + l, z - w * q], [x, y - l * 0.8, z - w * 0.8 * q], [x, y - l, z + w * q], [x, y + l * 0.7, z + w * 0.9 * q]];
            m.decal(p, "plastic", dye(s, 140 + i).lerp(hx(0x98948E), 0.2 + 0.4 * h(4)));
        }
        for i in 0..11i64 {
            let h = |n: i64| s.h(8100 + i * 5 + n);
            let (x, w, l) = (-25.0 + 5.0 * i as f32 + 2.0 * h(0), 0.4 + 0.9 * h(1), 0.8 + 1.6 * h(2));
            let d = dye(s, 160 + i);
            m.decal([[x + w, 3.46, -23.36], [x + w * 0.4, 3.4 - l, -23.36], [x - w * 0.5, 3.4 - l, -23.36], [x - w, 3.46, -23.36]], "plastic", d);
            m.decal([[x + w * 1.6, 3.52, -21.9], [x + w, 3.46, -23.36], [x - w, 3.46, -23.36], [x - w * 1.3, 3.52, -21.6]], "plastic", d);
        }
        // ---- a light down the inside of each post, for whoever is in there to be seen by
        for q in LR {
            if k.kuro && on {
                neon(m, [q * 26.6, 12.0, -20.4], [q * 26.6, 68.0, -20.4], 0.9, c.neon);
            } else {
                m.glow = on;
                m.bar([q * 26.6, 12.0, -20.4], [q * 26.6, 68.0, -20.4], 1.1, if on { "lamp_tube" } else { "glass_dark" }, W);
                m.glow = false;
            }
            for y in [11.0f32, 68.0] {
                m.b(q * 26.8, y, -20.4, 2.0, 1.6, 2.0, c.trim);
            }
        }
        // ---- the plate they are turned on; and in the middle of it something for whoever has no feet
        let o = FEET;
        m.round([o.x, 3.2, o.z], [o.x, 3.8, o.z], 14.0, 13.4, 14, k.joint, W);
        m.joint(PLATE, [o.x, 3.8, o.z], |m| {
            m.round([o.x, 3.8, o.z], [o.x, o.y, o.z], 12.4, 12.0, 14, "tread_plate", c.white.lerp(hx(0x90908C), 0.5));
            // (where the feet go. It has been painted over so often that one can feel it)
            for q in LR {
                m.t(o.x + q * 3.2, o.y, o.z - 0.6, 2.8, 0.14, 6.6, "plastic", dye(s, 3 + q as i64));
            }
            m.joint(PEG, [o.x, o.y - 0.4, o.z], |m| m.round([o.x, o.y - 0.4, o.z], [o.x, o.y + 0.5, o.z], 1.5, 1.5, 6, "brushed", OILED));
            m.joint(CUP, [o.x, o.y, o.z], |m| m.lathe([o.x, o.y - 0.3, o.z], [0.0, 1.0, 0.0], &[[1.6, 0.0], [3.0, 0.5], [2.6, 0.8], [0.0, 0.4]], 8, c.trim, c.gilt));
        });
    }

    /// The wall behind them. It has had some of everybody; only where somebody stood it has had nothing.
    fn wall(m: &mut M, s: &Look, c: &Coat) {
        const Z: f32 = 18.9;
        m.t(0.0, 3.4, Z + 0.7, 54.0, 72.0, 1.0, c.shell, c.white.scale(0.86));
        // (whoever stands before it has the left of it to their right: x goes the other way for them.
        // And each lies on the one before: if they were any closer they would be taken for one, and moved)
        let mut coats = 0;
        let mut flat = |[a, b, d, e]: [[f32; 2]; 4], t: &str, c: Rgb| {
            coats += 1;
            let z = Z + 0.06 - 0.017 * coats as f32;
            m.decal([e, d, b, a].map(|[x, y]| [x, y, z]), t, c);
        };
        // clouds of it, one over the other: the thickest where the shoulders were, and thin towards the floor and the corners. (Pale outside, strong inside: it has no edges, where it comes from)
        let base = c.white.scale(0.86);
        for (x, y, w, l) in [(-9.0f32, 47.0f32, 12.0f32, 21.0f32), (9.5, 44.0, 12.5, 22.0), (0.0, 26.0, 15.0, 19.0)] {
            let at = |n: usize| { let a = n as f32 / 6.0 * TAU; [x + a.sin() * w, y + a.cos() * l] };
            for v in [[1, 0, 5, 4], [1, 4, 3, 2]] {
                flat(v.map(at), "plastic", base.lerp(hx(0x5E5450), 0.55));
            }
        }
        for i in 0..22i64 {
            let h = |n: i64| s.h(7300 + i * 9 + n);
            let (x, y) = ((h(0) + h(6) - 1.0) * 24.0, 10.0 + 56.0 * (0.5 * h(1) + 0.5 * h(7)).powf(0.8));
            let (w, l) = (4.0 + 5.4 * h(2), 5.0 + 7.4 * h(3));
            let hue = dye(s, 40 + i).lerp(hx(0x98948E), 0.10 + 0.24 * h(5));
            for (k, much) in [(1.20f32, 0.60f32), (0.86, 1.0)] {
                let at = |n: usize| { let a = (n as f32 + 0.3 * h(8)) / 6.0 * TAU; let r = k * (0.86 + 0.28 * s.h(7950 + i * 7 + n as i64)); [(x + a.sin() * w * r).clamp(-26.4, 26.4), (y + a.cos() * l * r).clamp(4.0, 74.8)] };
                for v in [[1, 0, 5, 4], [1, 4, 3, 2]] {
                    flat(v.map(at), "plastic", base.lerp(hue, much));
                }
            }
        }
        // what has run down it
        for i in 0..13i64 {
            let h = |n: i64| s.h(7800 + i * 5 + n);
            let (x, y, l) = (-20.4 + 3.4 * i as f32 + h(2), 24.0 + 36.0 * h(0), 7.0 + 17.0 * h(1));
            flat([[x - 0.45, y], [x - 0.2, (y - l).max(4.0)], [x + 0.25, (y - l).max(4.0)], [x + 0.5, y]], "plastic", dye(s, 90 + i).scale(0.94));
        }
        // and somebody, with their hands up. Nobody has stood quite like the one before, so that they have no edge to speak of but the inmost
        let clean = hx(0xEDEAE0);
        let mut both = |p: [[f32; 2]; 4]| {
            flat(p, "ceramic", clean);
            flat([p[3], p[2], p[1], p[0]].map(|[x, y]| [-x, y]), "ceramic", clean);
        };
        both([[0.0, 60.2], [0.0, 48.0], [3.6, 48.0], [5.6, 51.6]]);
        both([[0.0, 60.2], [5.6, 51.6], [5.7, 56.4], [3.6, 60.0]]);
        both([[0.0, 48.0], [0.0, 43.0], [2.4, 43.0], [2.2, 48.0]]);
        both([[0.0, 45.0], [0.0, 30.0], [4.8, 30.0], [6.8, 43.4]]);
        both([[0.0, 30.0], [0.0, 24.0], [6.2, 23.0], [4.8, 30.0]]);
        both([[0.7, 25.0], [1.3, 6.4], [3.9, 6.4], [6.2, 23.0]]);
        both([[1.3, 6.4], [1.4, 4.0], [5.0, 4.0], [3.9, 6.4]]);
        both([[8.6, 46.2], [6.0, 40.6], [12.0, 45.4], [10.4, 47.6]]);
        both([[8.6, 59.0], [8.8, 46.8], [12.0, 45.4], [10.8, 59.4]]);
        both([[8.4, 63.6], [8.4, 58.6], [11.0, 58.6], [11.4, 63.0]]);
    }

    /// What it breathes through, and with.
    fn hood(m: &mut M, s: &Look, c: &Coat, on: bool) {
        let k = c.k;
        m.taper([0.0, CEIL, 0.6], [0.0, 80.6, 0.6], [64.0, 44.0], [58.0, 40.0], 0.0, k.joint, W);
        // ---- the brow: it hangs over the door, and there are three gills in it
        m.taper([0.0, 77.0, -19.4], [0.0, 85.6, -17.0], [66.0, 8.6], [56.0, 5.0], 0.0, c.shell, c.white);
        m.horn(&[[-32.0, 76.4, -21.0], [-20.0, 78.6, -23.0], [0.0, 79.4, -23.4], [20.0, 78.6, -23.0], [32.0, 76.4, -21.0]], &[2.4, 1.4, 1.2, 1.4, 2.4], 5, k.bone, k.tint);
        for (i, id) in GILL.into_iter().enumerate() {
            let y = 80.6 + 1.9 * i as f32;
            let w = 23.0 - 1.4 * i as f32;
            for q in LR {
                let (x, z) = (q * (7.4 + w * 0.5), -23.0 + 0.55 * i as f32);
                m.decal([[x - w * 0.5, y + 1.0, z], [x - w * 0.5, y - 0.8, z], [x + w * 0.5, y - 0.8, z], [x + w * 0.5, y + 1.0, z]], "cast_black", hx(0x504448));
            }
            m.joint(id, [0.0, y + 0.9, -22.6 + 0.55 * i as f32], |m| {
                for q in LR {
                    let (x, z) = (q * (7.4 + w * 0.5), -22.8 + 0.55 * i as f32);
                    m.taper([x, y + 1.0, z], [x, y - 1.0, z - 0.5], [w, 0.7], [w * 0.97, 0.4], 0.0, c.shell, c.white.scale(0.92));
                }
            });
        }
        // ---- how many there have been
        for y in [80.0f32, 84.6] {
            m.t(0.0, y, -23.0, 13.6, 1.4, 2.4, c.trim, c.gilt);
        }
        for q in LR {
            m.t(q * 6.2, 80.0, -23.0, 1.2, 6.0, 2.4, c.trim, c.gilt);
        }
        for (i, id) in DIGIT.into_iter().enumerate() {
            let o = Vec3::new(3.7 - 3.7 * i as f32, 82.9, -21.6);
            m.joint(id, o.into(), |m| {
                let turned = |m: &mut M, from: usize, by: f32| {
                    let q = Quat::from_rotation_x(by.to_radians());
                    for f in &mut m.q[from..] {
                        f.p = f.p.map(|v| o + q * (v - o));
                        f.n = q * f.n;
                    }
                };
                let from = m.q.len();
                m.round([o.x - 1.5, o.y, o.z], [o.x + 1.5, o.y, o.z], 2.42, 2.42, 8, "steel_dark", hx(0x606060));
                turned(m, from, 22.5);
                for n in 0..8 {
                    let from = m.q.len();
                    figure(m, Vec3::new(o.x, o.y, o.z - 2.27), Vec3::NEG_Z, 0.40, hx(0xF0E8D0), (["417", "528", "630", "741", "852", "963", "074", "185"][n].as_bytes()[i] - b'0') as usize);
                    turned(m, from, 45.0 * n as f32);
                }
            });
        }
        // ---- two lungs, that lie on the roof as they would on a table, and the ribs that have been put over them
        for (id, q) in LUNG.into_iter().zip(LR) {
            let o = Vec3::new(q * 14.6, 81.6, 2.0);
            m.joint(id, o.into(), |m| {
                m.horn(&[[o.x - q * 2.0, o.y + 1.4, o.z - 14.0], [o.x - q * 1.0, o.y + 1.8, o.z - 9.0], [o.x + q * 0.6, o.y + 2.0, o.z + 1.0], [o.x, o.y + 1.6, o.z + 11.0], [o.x - q * 3.0, o.y + 1.2, o.z + 15.0]], &[1.2, 4.4, 5.2, 4.2, 1.0], 7, "bio_membrane", if k.kuro { hx(0x8A8494) } else { hx(0xC8B0A4) });
            });
            for i in 0..3 {
                let z = -7.0 + 9.0 * i as f32;
                m.horn(&[[o.x - q * 7.6, 80.4, z], [o.x - q * 5.0, 86.6, z + 0.6], [o.x + q * 1.0, 88.2, z + 1.0], [o.x + q * 7.0, 85.8, z + 0.6], [o.x + q * 9.0, 80.4, z]], &[1.1, 1.0, 1.0, 0.9, 0.7], 4, k.bone, k.tint);
            }
        }
        // the windpipe between them, that goes out at the back
        m.horn(&[[0.0, 80.0, -8.0], [0.0, 85.4, -5.0], [0.0, 86.0, 6.0], [0.0, 84.6, 16.0], [0.0, 78.0, 22.0]], &[3.0, 2.8, 2.5, 2.5, 2.2], 7, "windpipe", if k.kuro { hx(0x7A7884) } else { hx(0xB8AC9C) });
        for q in LR {
            m.horn(&[[q * 2.0, 85.4, -3.0], [q * 7.0, 85.0, -7.0], [q * 11.0, 83.4, -10.0]], &[1.5, 1.2, 1.4], 4, "windpipe", if k.kuro { hx(0x7A7884) } else { hx(0xB8AC9C) });
        }
        // ---- strips in the door, three to a side, that one goes through with one's eyes shut
        for (id, q) in STRIPS.into_iter().zip(LR) {
            m.joint(id, [q * 24.0, 77.0, -21.6], |m| {
                for i in 0..3 {
                    let x = q * (27.0 - 3.1 * i as f32);
                    let (l, z) = (45.0 - 11.0 * i as f32 + 3.0 * s.h(7100 + i as i64), -21.6 - 0.5 * (i % 2) as f32);
                    // (each of them has the colour of whoever went through it last)
                    let d = hx(0x8E8A7E).lerp(dye(s, 20 + i as i64 + (q > 0.0) as i64 * 3), 0.62);
                    m.film([[x - 1.6, 77.0, z], [x - 1.55, 77.0 - l * 0.56, z], [x + 1.55, 77.0 - l * 0.48, z], [x + 1.6, 77.0, z]], "plastic", hx(0x8E8A7E));
                    m.film([[x - 1.55, 77.0 - l * 0.56, z], [x - 1.4, 77.0 - l, z], [x + 1.4, 77.0 - l + 0.9, z], [x + 1.55, 77.0 - l * 0.48, z]], "plastic", d);
                }
            });
        }
        let _ = on;
    }

    /// What goes round them, and what goes round with them.
    fn inside(m: &mut M, s: &Look, c: &Coat) {
        let k = c.k;
        let o = Vec3::new(FEET.x, 0.0, FEET.z);
        let at = |a: f32, r: f32, y: f32| { let (n, e) = a.to_radians().sin_cos(); [o.x + n * r, y, o.z + e * r] };
        // ---- a ring under the ceiling, and the wheel that turns it
        m.joint(WHEEL, [20.6, 74.6, 8.0], |m| {
            m.round([20.6, 73.6, 8.0], [20.6, 75.6, 8.0], 3.2, 3.2, 8, "rubber", RUB);
            m.round([20.6, 73.0, 8.0], [20.6, 76.0, 8.0], 1.2, 1.2, 5, c.trim, c.gilt);
        });
        m.joint(RING, [o.x, 74.6, o.z], |m| {
            m.lathe([o.x, 73.8, o.z], [0.0, 1.0, 0.0], &[[17.2, 1.8], [17.2, 0.0], [20.0, 0.0], [20.0, 1.8]], 14, "brushed", OILED);
            for (id, a) in ROD.into_iter().zip([-46.0f32, 46.0]) {
                let p = at(a, RODS, 0.0);
                m.joint(id, [p[0], 74.0, p[2]], |m| {
                    m.bar([p[0], 74.4, p[2]], [p[0], 7.0, p[2]], 1.1, "brushed", W);
                    m.round([p[0], 7.4, p[2]], [p[0], 5.8, p[2]], 1.0, 0.6, 5, c.trim, c.gilt);
                });
            }
            m.joint(RIB, [o.x, HALO, o.z], |m| {
                let pts: Vec<[f32; 3]> = (0..=10).map(|i| at(-125.0 + 25.0 * i as f32, ROUND + 0.9 * (i as f32 * 1.7).sin(), HALO)).collect();
                m.horn(&pts, &[0.5, 0.9, 1.3, 1.5, 1.4, 1.7, 1.4, 1.5, 1.3, 0.9, 0.5], 4, k.bone, k.tint);
                for a in [-46.0f32, 46.0] {
                    let p = at(a, RODS, HALO);
                    m.round([p[0], HALO - 1.8, p[2]], [p[0], HALO + 1.8, p[2]], 1.7, 1.7, 6, c.trim, c.gilt);
                }
                for (i, (id, a)) in JET.into_iter().zip([-94.0f32, 0.0, 94.0]).enumerate() {
                    let (p, q) = (at(a, ROUND, HALO), at(a, ROUND - 5.0, HALO));
                    let e = at(a, ROUND - 6.4, HALO);
                    m.joint(id, p, |m| {
                        m.horn(&[at(a, ROUND + 1.6, HALO), p, q, e], &[1.1, 1.5, 1.0, 0.42], 5, c.trim, c.gilt);
                        // a jar with what they are to be, under each of them
                        m.round(at(a, ROUND - 1.4, HALO - 1.0), at(a, ROUND - 1.4, HALO - 4.6), 1.0, 1.4, 5, "plastic", dye(s, 60 + i as i64));
                    });
                }
                let hose: Vec<[f32; 3]> = (0..=6).map(|i| at(-94.0 + 23.5 * i as f32, ROUND + 2.0, HALO + 1.2 - 1.6 * (i as f32 * PI / 3.0).sin().abs())).collect();
                m.horn(&hose, &[0.42], 3, "cable_red", W);
            });
        });
        // ---- what hangs from the middle of the ceiling and is turned with whoever stands under it
        m.joint(DISC, [o.x, 75.4, o.z], |m| {
            m.lathe([o.x, 74.6, o.z], [0.0, 1.0, 0.0], &[[0.0, 0.2], [15.4, 0.0], [15.4, 1.4]], 12, k.joint, W);
            for i in 0..2 {
                let h = HUNG[i];
                m.joint(STRAP[i], h.into(), |m| {
                    m.t(h.x, h.y - LONG, h.z, 1.7, LONG, 0.4, "leather", c.hide);
                });
                let l = h - Vec3::Y * LONG;
                m.joint(LOOP[i], l.into(), |m| {
                    // as in a tram; and it can be drawn tight
                    let p = |x: f32, y: f32| [l.x + x, l.y - y, l.z];
                    m.b(l.x, l.y - 0.7, l.z, 2.3, 1.3, 0.8, "brass");
                    m.horn(&[p(0.0, 0.6), p(2.0, 1.4), p(2.6, 3.8), p(1.2, 5.6), p(-1.2, 5.6), p(-2.6, 3.8), p(-2.0, 1.4), p(0.0, 0.6)], &[0.55, 0.6, 0.6, 0.75, 0.75, 0.6, 0.6, 0.55], 4, "plastic", hx(0x5A2A20));
                });
            }
            let [a, b, w] = MASK;
            m.round([a.x, a.y - 1.0, a.z], [a.x, a.y + 0.6, a.z], 1.5, 2.2, 6, c.trim, c.gilt);
            m.joint(ARM[0], a.into(), |m| {
                m.horn(&[a.into(), a.lerp(b, 0.5).into(), b.into()], &[1.2, 0.7, 1.0], 5, k.bone, k.tint);
                m.joint(ARM[1], b.into(), |m| {
                    let side = (b - a).cross(w - b).normalize_or(Vec3::Z) * 1.1;
                    m.round((b - side).into(), (b + side).into(), 1.1, 1.1, 6, c.trim, c.gilt);
                    m.horn(&[b.into(), b.lerp(w, 0.5).into(), w.into()], &[0.9, 0.6, 0.8], 5, k.bone, k.tint);
                    m.joint(ARM[2], w.into(), |m| the_mask(m, s, c, w));
                });
            });
        });
        // ---- the other arm: a plate with a number cut out of it, and a brush
        let [a, b, w] = PLATED;
        m.round([a.x, a.y, a.z - 1.6], [a.x, a.y, a.z + 1.6], 1.9, 1.9, 7, c.trim, c.gilt);
        m.joint(HAND[0], a.into(), |m| {
            m.horn(&[a.into(), a.lerp(b, 0.5).into(), b.into()], &[1.4, 0.8, 1.1], 5, k.bone, k.tint);
            m.taper((a.lerp(b, 0.2) - Vec3::Z * 0.9).into(), (a.lerp(b, 0.8) - Vec3::Z * 0.8).into(), [1.6, 0.6], [1.1, 0.5], 0.0, c.shell, c.white);
            m.joint(HAND[1], b.into(), |m| {
                m.round([b.x, b.y, b.z - 1.4], [b.x, b.y, b.z + 1.4], 1.3, 1.3, 6, c.trim, c.gilt);
                for q in LR {
                    m.bar([b.x, b.y, b.z + q * 0.6], [w.x, w.y, w.z + q * 0.45], 0.7, k.bone, k.tint);
                }
                m.joint(HAND[2], w.into(), |m| {
                    m.round([w.x - 1.0, w.y, w.z], [w.x + 1.0, w.y, w.z], 1.1, 1.1, 6, c.trim, c.gilt);
                    // the plate hangs from it. (What has gone past it, for years, has made it thick)
                    m.b(w.x, w.y - 2.2, w.z, 1.0, 2.0, 0.6, "brushed");
                    m.b(w.x, w.y - 7.2, w.z, 9.6, 5.2, 0.36, "brass");
                    for (z, out) in [(-0.22f32, -1.0f32), (0.22, 1.0)] {
                        let i = z > 0.0;
                        m.film([[w.x - 4.4, w.y - 2.3, w.z + z], [w.x - 4.6, w.y - 7.0, w.z + z], [w.x + 4.2, w.y - 7.1, w.z + z], [w.x + 4.6, w.y - 2.4, w.z + z]], "plastic", dye(s, 70 + i as i64).lerp(hx(0x8C7A50), 0.45));
                        number(m, Vec3::new(w.x, w.y - 4.6, w.z + z + out * 0.06), Vec3::Z * out, 1.0, hx(0x181412));
                    }
                    // and a brush. The hair is very fine
                    m.bar([w.x, w.y, w.z + 0.6], [w.x, w.y, w.z + 3.4], 0.7, "oak_planks", W);
                    m.taper([w.x, w.y, w.z + 3.2], [w.x, w.y, w.z + 4.2], [0.9, 0.9], [1.1, 0.8], 0.0, "brass", W);
                    m.taper([w.x, w.y, w.z + 4.2], [w.x, w.y - 0.2, w.z + 6.4], [1.1, 0.7], [0.5, 0.3], 0.0, "hair", [hx(0x6A3A20), hx(0x2A2422), hx(0xD8B060)][(s.h(7150) * 3.0) as usize % 3]);
                });
            });
        });
        // ---- what it writes on them. It is somewhere under the floor until then
        let p = FEET - Vec3::Y * 2.0;
        m.joint(NUMBER, p.into(), |m| number(m, p, Vec3::NEG_Z, 0.05, hx(0x181412)));
    }

    /// Three figures, as one cuts them out of a plate, on something flat that looks `out`.
    fn number(m: &mut M, o: Vec3, out: Vec3, big: f32, c: Rgb) {
        let x = Vec3::Y.cross(out);
        // (it stands for whichever number it is)
        for (i, n) in [4, 1, 7].into_iter().enumerate() {
            figure(m, o + x * (i as f32 - 1.0) * 2.7 * big, out, big, c, n);
        }
    }
    /// One of them, in strokes with gaps between.
    fn figure(m: &mut M, o: Vec3, out: Vec3, big: f32, c: Rgb, n: usize) {
        let x = Vec3::Y.cross(out);
        let on = [0b111_0111u8, 0b010_0100, 0b101_1101, 0b110_1101, 0b010_1110, 0b110_1011, 0b111_1011, 0b010_0101, 0b111_1111, 0b110_1111][n % 10];
        // the top, the two above, the bar, the two below, the bottom
        for (i, (a, b, w, h)) in [(0.0f32, 1.8f32, 1.3f32, 0.4f32), (-0.8, 0.9, 0.4, 1.2), (0.8, 0.9, 0.4, 1.2), (0.0, 0.0, 1.3, 0.4), (-0.8, -0.9, 0.4, 1.2), (0.8, -0.9, 0.4, 1.2), (0.0, -1.8, 1.3, 0.4)].into_iter().enumerate() {
            if on >> i & 1 == 1 {
                let p = o + (x * a * 1.05 + Vec3::Y * b) * big;
                let (u, v) = (x * w * 0.55 * big, Vec3::Y * h * 0.62 * big);
                m.decal([(p - u + v).into(), (p - u - v).into(), (p + u - v).into(), (p + u + v).into()], "plastic", c);
            }
        }
    }

    /// A face, asleep, that everybody has had. It hangs on a pin by the forehead and looks to the front; and behind that it is hollow, and lined.
    fn the_mask(m: &mut M, s: &Look, c: &Coat, w: Vec3) {
        const U: [f32; 9] = [-1.0, -0.80, -0.52, -0.20, 0.0, 0.20, 0.52, 0.80, 1.0];
        const V: [f32; 10] = [0.0, 0.09, 0.17, 0.235, 0.31, 0.42, 0.52, 0.63, 0.80, 1.0];
        // so broad it is there, and so far it stands out
        let wide = |v: f32| 5.95 * (1.0 - 0.56 * (1.0 - v / 0.46).max(0.0).powf(1.7) - 0.24 * ((v - 0.62) / 0.38).max(0.0).powi(2));
        let near = |a: f32, b: f32, d: f32| (-((a - b) / d).powi(2)).exp();
        let relief = |u: f32, v: f32| {
            1.9 * near(u, 0.0, 0.15) * near(v, 0.33, 0.075) + 1.1 * near(u, 0.0, 0.13) * near(v, 0.46, 0.10) - 1.3 * near(u.abs(), 0.46, 0.22) * near(v, 0.52, 0.065) + 0.55 * near(v, 0.65, 0.05) * near(u.abs(), 0.36, 0.34)
                + 0.45 * near(u.abs(), 0.62, 0.2) * near(v, 0.40, 0.07) + 0.75 * near(u, 0.0, 0.30) * near(v, 0.20, 0.045) - 0.5 * near(u, 0.0, 0.3) * near(v, 0.125, 0.03) + 0.7 * near(u, 0.0, 0.26) * near(v, 0.05, 0.05)
        };
        let deep = |u: f32, v: f32| 3.2 * (1.0 - 0.86 * u.abs().powf(2.4)) * (1.0 - 0.34 * ((v - 0.5) * 2.0).abs().powi(3)) + relief(u, v);
        let inner = |i: usize, j: usize| { let (u, v) = (U[i], V[j]); Vec3::new(w.x + u * wide(v), w.y - 14.2 + 13.6 * v, w.z + 1.5 - (deep(u, v) - 0.6 * relief(u, v) - 0.9).max(0.0)) };
        let p = |i: usize, j: usize, out: f32| { let (u, v) = (U[i], V[j]); Vec3::new(w.x + u * (wide(v) + out), w.y - 14.2 + 13.6 * v, w.z + 1.5 - deep(u, v) - out) };
        // whoever was the first; one that has been poured over the brow of it, and has run down as far as it would; and one from the side
        let [first, brow, side, last] = [dye(s, 80), dye(s, 81), dye(s, 82), dye(s, 83)];
        for j in 0..9 {
            for i in 0..8 {
                let (u, v) = ((U[i] + U[i + 1]) * 0.5, (V[j] + V[j + 1]) * 0.5);
                let h = s.h(7500 + i as i64 * 11 + j as i64 * 3);
                let run = 0.86 - 0.62 * s.h(7600 + (i as i64 * 3) % 8);
                let col = if v > run { brow } else if u + 0.5 * v - 0.5 * h > 0.36 { side } else if v < 0.10 + 0.12 * h { last } else { first };
                // (a little lighter where it stands out, for that is where hands and rags get to it, and dark where nobody has got to)
                let lit = 0.92 + 0.20 * relief(u, v).clamp(-1.4, 1.2) + 0.07 * (h - 0.5) - 0.10 * u.abs().powi(3);
                let q = [p(i, j + 1, 0.35), p(i, j, 0.35), p(i + 1, j, 0.35), p(i + 1, j + 1, 0.35)];
                m.decal([q[3], q[2], q[1], q[0]].map(|v| v.to_array()), "plastic", col.lerp(hx(0xC8BCA8), 0.10 + 0.16 * h).scale(lit));
                // (inside there is the same face the other way about, and it is darkest where the tip of the nose goes)
                if j % 2 == 0 {
                    let e = (j + 2).min(9);
                    let q = [inner(i, e), inner(i, j), inner(i + 1, j), inner(i + 1, e)];
                    let v = (V[j] + V[e]) * 0.5;
                    let dark = 1.02 - 0.34 * (1.0 - u * u) - 0.30 * near(u, 0.0, 0.16) * near(v, 0.38, 0.16) + 0.22 * near(u.abs(), 0.40, 0.20) * near(v, 0.56, 0.10) - 0.16 * near(u, 0.0, 0.3) * near(v, 0.18, 0.06);
                    m.decal(q.map(|v| v.to_array()), "velvet", hx(0xF4E2D2).scale(dark));
                }
            }
        }
        // the lids are down, and there is a line where the lips meet
        let line = |m: &mut M, a: [f32; 2], b: [f32; 2], t: f32, col: Rgb| {
            let q = |u: f32, v: f32| Vec3::new(w.x + u * wide(v), w.y - 14.2 + 13.6 * v, w.z + 0.98 - deep(u, v));
            let (x, y) = (q(a[0], a[1]), q(b[0], b[1]));
            m.decal([(x + Vec3::Y * t).into(), (x - Vec3::Y * t).into(), (y - Vec3::Y * t).into(), (y + Vec3::Y * t).into()], "plastic", col);
        };
        for q in LR {
            let (a, b, d) = ([q * 0.24, 0.500], [q * 0.46, 0.478], [q * 0.70, 0.506]);
            for (x, y) in [(a, b), (b, d)] {
                let (x, y) = if x[0] > y[0] { (x, y) } else { (y, x) };
                line(m, x, y, 0.20, hx(0x2A201E));
            }
        }
        line(m, [0.30, 0.206], [0.0, 0.200], 0.15, hx(0x3A201E));
        line(m, [0.0, 0.200], [-0.30, 0.206], 0.15, hx(0x3A201E));
        // a rim, that has been worn smooth on the inside; the pin; and what hangs from the chin of it and has never got as far as the floor
        for q in LR {
            m.horn(&[[w.x + q * 1.4, w.y - 0.7, w.z + 1.4], [w.x + q * 5.2, w.y - 3.2, w.z + 1.6], [w.x + q * 6.0, w.y - 7.6, w.z + 1.6], [w.x + q * 4.6, w.y - 11.8, w.z + 1.5], [w.x + q * 1.0, w.y - 14.2, w.z + 1.1]], &[0.42], 4, "leather", c.hide);
        }
        m.round([w.x, w.y + 0.9, w.z], [w.x, w.y - 1.0, w.z], 1.1, 0.9, 6, c.trim, c.gilt);
        for i in 0..6i64 {
            let u = -0.75 + 0.3 * i as f32;
            let x = w.x + u * 3.4;
            let top = Vec3::new(x, w.y - 13.9 + 1.7 * u * u, w.z - 1.0 + 1.8 * u.abs());
            let l = 1.0 + 3.4 * s.h(7900 + i).powi(2);
            m.taper(top.into(), (top - Vec3::Y * l).into(), [0.55, 0.5], [0.34, 0.3], 0.0, "plastic", dye(s, 110 + i));
        }
    }

    /// Jars, and what somebody has them stirred with. A pair of shoes, side by side: one does not go in there with them on. And a hand, on the enamel, that was not dry yet.
    fn left_there(m: &mut M, s: &Look, c: &Coat) {
        for i in 0..3i64 {
            let (x, z) = (-34.0 + 0.6 * s.h(7000 + i), -9.0 + 7.4 * i as f32);
            let r = 1.9;
            m.round([x, 24.6, z], [x, 29.4, z], r, r, 7, "tin", W);
            m.round([x, 29.4, z], [x, 29.8, z], r * 0.86, r * 0.86, 7, "plastic", dye(s, 60 + i));
            m.t(x - 1.7, 24.8, z + 0.4, 0.5, 2.0 + 2.0 * s.h(7010 + i), 1.4, "plastic", dye(s, 60 + i));
        }
        m.b(-34.4, 23.8, -1.6, 3.2, 0.8, 21.0, c.trim);
        m.bar([-34.2, 26.0, -8.8], [-33.6, 34.0, -7.2], 0.5, "oak_planks", W);
        for q in LR {
            let (x, z) = (-21.6 + q * 1.9, -19.4 + 0.4 * q);
            m.taper([x, 3.3, z + 1.6], [x, 5.2, z + 1.9], [2.3, 3.0], [1.9, 2.4], 0.0, "leather", hx(0x5A3830));
            m.taper([x, 4.0, z + 0.8], [x + q * 0.2, 3.8, z - 3.0], [2.2, 1.4], [1.5, 0.9], 0.0, "leather", hx(0x5A3830));
        }
        // the hand: on the brow, where one holds on
        let (o, d) = (Vec3::new(-21.0, 78.6, -23.86), dye(s, 77));
        let _ = (o, d);
    }
// ------------------------------------------------------------------------------------ what it does

    // ---- a colour
    const HELLO: u8 = 1;
    const STRAPS: u8 = 2;
    const ON: u8 = 3;
    const DRAW: u8 = 4;
    const COAT: u8 = 5;
    const CLOG: u8 = 6;
    const AIR: u8 = 7;
    const WARM: u8 = 8;
    const OFF: u8 = 9;
    const EDGE: u8 = 10;
    const DANCE: u8 = 11;
    const GO: u8 = 12;
    // ---- a number
    const ABOUT: u8 = 13;
    const PRESS: u8 = 14;
    const SLIP: u8 = 15;
    const PUFF: u8 = 16;
    const PEEL: u8 = 17;
    const READ: u8 = 18;
    const FRONT: u8 = 19;

    /// `Beat::arg` of whatever has to do with the rib: is it down when that begins? Which way round it goes, and which of the nozzles it is about.
    const LOW: u8 = 1;
    const BACK: u8 = 2;

    fn of_use(l: &Cargo) -> bool {
        matches!(l.sort, Sort::Body | Sort::Head | Sort::Limb)
    }
    fn arms(l: &Cargo) -> bool {
        l.sort == Sort::Body && (l.has(Seat::ArmL) || l.has(Seat::ArmR))
    }
    fn spray(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        // (for whoever is not there any more it does not bother with the mask, nor with a line along the jaw)
        let (who, slow) = (l.soul && l.sort != Sort::Limb, if l.soul { 1.0 } else { 0.72 });
        let mut v = vec![];
        if who {
            v.push(Beat::of(HELLO, r.below(2) as u8, r.range(1.8, 2.4) + 0.6 * l.fear));
        }
        if arms(l) {
            v.push(Beat::of(STRAPS, 0, r.range(1.8, 2.3) * slow));
        }
        if who {
            v.push(Beat::of(ON, 0, r.range(1.9, 2.4)));
        }
        v.push(Beat::of(DRAW, 0, r.range(1.3, 1.8) * slow));
        let n = 2 + r.chance(0.3) as u8;
        let mut low = 0;
        for i in 0..n {
            let b = Beat::of(COAT, low | r.below(2) as u8 * BACK, r.range(2.6, 3.4) * slow);
            v.push(if i + 1 == n { b.does(Does::Paints).at(0.92) } else { b });
            low ^= LOW;
            if i + 1 < n {
                if r.chance(0.5) {
                    v.push(Beat::of(CLOG, low | (r.below(3) as u8) << 2, r.range(1.5, 2.0)));
                } else if who && r.chance(0.6) {
                    v.push(Beat::of(AIR, low, r.range(1.8, 2.4)));
                }
            }
        }
        v.push(Beat::of(WARM, low, r.range(2.2, 2.8) * slow));
        if who {
            v.push(Beat::of(OFF, 0, r.range(2.0, 2.5)));
            if r.chance(0.75) {
                v.push(Beat::of(EDGE, 0, r.range(2.4, 3.0)));
            }
            v.push(Beat::of(DANCE, r.below(2) as u8, r.range(3.4, 4.2)));
        }
        v.push(Beat::of(GO, 0, r.range(1.7, 2.2) * slow));
        v
    }
    fn stencil(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        if !of_use(l) {
            return vec![];
        }
        let slow = if l.soul { 1.0 } else { 0.8 };
        let mut v = vec![Beat::of(ABOUT, 0, r.range(1.6, 2.2) * slow), Beat::of(PRESS, 0, r.range(1.7, 2.2) * slow)];
        if r.chance(0.35) {
            v.push(Beat::of(SLIP, 0, r.range(1.1, 1.5)));
        }
        for _ in 0..1 + r.chance(0.3) as u8 {
            v.push(Beat::of(PUFF, 0, r.range(1.5, 1.9) * slow).does(Does::Books).at(0.6));
        }
        v.push(Beat::of(PEEL, 0, r.range(1.5, 1.9) * slow));
        if r.chance(if l.soul { 0.75 } else { 0.4 }) {
            v.push(Beat::of(READ, 0, r.range(1.7, 2.3)));
        }
        v.push(Beat::of(FRONT, 0, r.range(1.7, 2.3) * slow));
        v
    }
    pub(super) const WAYS: &[Way] = &[
        Way { calls: "spray", says: "Another colour, all over, twice. The mask is so that nothing gets into their eyes. They all get the same one.", plan: spray },
        Way { calls: "stencil the number", says: "Face to the wall. It takes ten seconds, and one cannot reach it oneself to rub at it.", plan: stencil },
    ];
    pub(super) fn feels(b: &Beat) -> Touch {
        match b.what {
            HELLO | OFF | PEEL => Touch::Looked,
            STRAPS | PRESS | SLIP => Touch::Held,
            ON => Touch::Fitted(Seat::Head),
            DRAW | CLOG | AIR => Touch::Waits,
            COAT | WARM | EDGE | PUFF => Touch::Painted,
            DANCE | ABOUT => Touch::Carried,
            READ => Touch::Judged,
            GO | FRONT => Touch::LetGo,
            _ => Touch::Nothing,
        }
    }

    // ------------------------------------------------------------------------------------ how everything stands

    /// All there is to say of a moment. Everything is said as if nobody were turned; what is turned with them is turned afterwards.
    #[derive(Clone, Copy)]
    struct Stand {
        /// the end of their neck, their hands, and how far the loops have those; and how far round they are, degrees
        neck: Vec3,
        wrist: [Vec3; 2],
        had: f32,
        yaw: f32,
        /// the pin of the mask; which way the face of it looks, degrees: nought is out to the room, half a turn is at them; how far it nods, and has its head on one side
        pin: Vec3,
        face: f32,
        nod: [f32; 2],
        /// how high the rib is, and how far round
        rib: f32,
        round: f32,
        /// the other hand: where, how far round, how far it tips forward, and to the side
        hand: Vec3,
        way: [f32; 3],
        /// what is in its lungs, and which way it goes: in, or out
        air: f32,
        draw: f32,
    }
    impl Stand {
        fn to(self, o: Stand, k: f32) -> Stand {
            let f = |a: f32, b: f32| a + (b - a) * k;
            Stand {
                neck: self.neck.lerp(o.neck, k), wrist: [self.wrist[0].lerp(o.wrist[0], k), self.wrist[1].lerp(o.wrist[1], k)], had: f(self.had, o.had), yaw: f(self.yaw, o.yaw), pin: self.pin.lerp(o.pin, k), face: f(self.face, o.face),
                nod: [f(self.nod[0], o.nod[0]), f(self.nod[1], o.nod[1])], rib: f(self.rib, o.rib), round: f(self.round, o.round), hand: self.hand.lerp(o.hand, k), way: std::array::from_fn(|i| f(self.way[i], o.way[i])), air: f(self.air, o.air), draw: f(self.draw, o.draw),
            }
        }
    }
    fn usual(l: &Cargo) -> Cargo {
        if l.sort == Sort::Body && l.hip[1] > 8.0 && l.arm > 3.0 { *l } else { Cargo { half: if l.sort == Sort::Limb { l.half } else { Vec3::new(9.0, 21.0, 4.8) }, shoulder: [6.7, 3.2], hip: [2.9, 17.6], arm: 15.6, leg: 21.6, ..*l } }
    }
    fn load(c: &Cue) -> Option<Cargo> {
        c.load.or(c.seats[0].here.then(|| Cargo { fear: c.seats[0].fear, awake: c.seats[0].awake > 0.5, ..Cargo::only_head() })).map(|l| usual(&l))
    }
    fn stands(l: &Cargo) -> bool {
        l.sort == Sort::Body && (l.has(Seat::LegL) || l.has(Seat::LegR))
    }
    /// The end of their neck. (It has been made for people of the usual size. The large ones have to bend their knees; and whoever has no feet is put on the peg.)
    fn neck(l: &Cargo) -> Vec3 {
        let y = match l.sort {
            Sort::Body if stands(l) => (FEET.y + l.long()).min(64.4 - l.head[0]),
            Sort::Body => 46.0,
            _ => 44.0,
        };
        FEET.with_y(y)
    }
    /// How high the peg is, for whoever it is there for.
    fn peg(l: &Cargo) -> f32 {
        match l.sort {
            Sort::Head => 44.0 - FEET.y - 0.6,
            Sort::Body if !stands(l) => 46.0 - l.hip[1] - 4.0 - FEET.y,
            _ => 0.0,
        }
    }
    /// From how high to how low there is anything to be painted.
    fn reaches(l: &Cargo) -> [f32; 2] {
        let n = neck(l).y;
        match l.sort {
            Sort::Head => [n + 0.9 * l.head[0], n - 1.0],
            Sort::Limb => [n + l.half.y, n - l.half.y],
            _ if stands(l) => [n + 0.7 * l.head[0], 10.0],
            _ => [n + 0.7 * l.head[0], n - l.hip[1] - 3.0],
        }
    }
    /// Where a hand is that hangs; and where it is when it has been put up.
    fn low(l: &Cargo, i: usize) -> Vec3 {
        let s = Seat::LIMBS[i];
        neck(l) + l.socket(s) + Vec3::new(s.side() * 0.13, -1.0, -0.10).normalize() * l.arm * 0.96
    }
    fn up(l: &Cargo, i: usize) -> Vec3 {
        let s = Seat::LIMBS[i];
        let p = neck(l) + l.socket(s) + Vec3::new(s.side() * 0.36, 0.92, -0.14).normalize() * l.arm * 0.86;
        Vec3::new(p.x.clamp(-13.0, 13.0), p.y.min(66.0), p.z)
    }
    /// The mask: out of the way, beside them; before them; and on.
    fn beside(l: &Cargo) -> Vec3 {
        let n = neck(l);
        Vec3::new(13.8, (n.y + l.head[0] + 1.6 - 3.0 * l.fear).clamp(56.0, 66.0), -13.4)
    }
    fn before(l: &Cargo) -> Vec3 {
        // (it does not tower over whoever is afraid)
        neck(l) + Vec3::new(0.0, l.head[0] + 1.2 - 2.6 * l.fear, -l.head[1] * 0.5 - 8.4)
    }
    fn on(l: &Cargo) -> Vec3 {
        neck(l) + Vec3::new(0.0, l.head[0] + 0.7, -l.head[1] * 0.5 - 1.3)
    }
    /// Between their shoulders, or at the back of the head of whoever has none: when they are face to the wall that is in front.
    fn spot(l: &Cargo) -> Vec3 {
        let n = neck(l);
        match l.sort {
            Sort::Body => n + Vec3::new(0.0, -0.44 * l.hip[1], -l.half.z - 0.2),
            Sort::Head => n + Vec3::new(0.0, 0.30 * l.head[0], -0.5 * l.head[1] - 0.9),
            _ => n + Vec3::new(0.0, 1.0, -l.half.z - 0.2),
        }
    }
    fn near(c: &Cue) -> f32 {
        c.eye.map_or(0.0, |e| 1.0 - ease(((Vec3::new(e.x, 0.0, e.z).length() - 80.0) / 70.0).clamp(0.0, 1.0)))
    }
    /// It breathes, whether there is anybody in it or not.
    fn breath(c: &Cue) -> (f32, f32) {
        let a = c.t * 0.40 * TAU;
        (0.5 - 0.5 * a.cos(), 0.5 * a.sin())
    }
    /// The arm that waits beside the door. It turns its wrist now and then.
    fn hangs(c: &Cue) -> (Vec3, [f32; 3]) {
        (PLATED[2] + Vec3::new(0.7 * c.sway(0.23, 0.1), 0.2 * c.sway(0.4, 0.3), 0.8 * c.sway(0.19, 0.0)), [16.0 * c.sway(0.11, 0.0), 2.0 * c.sway(0.19, 0.0), 1.5 * c.sway(0.23, 0.1)])
    }
    /// With somebody in it, and nothing to be done to them. The mask keeps them company.
    fn rests(c: &Cue, l: &Cargo) -> Stand {
        let s = &c.seats[0];
        let voice = s.voice.max(c.voice);
        let n = neck(l);
        let (hand, way) = hangs(c);
        let (air, draw) = breath(c);
        let pin = beside(l) + Vec3::new(0.0, 0.5 * c.sway(0.27, 0.0), 0.0);
        let at = |p: Vec3| (-(p.x - pin.x)).atan2(-(p.z - pin.z)).to_degrees();
        // it looks at them; and now and then at whoever has come, and at them again
        let you = c.eye.map_or(0.0, |e| at(e).clamp(-40.0, 40.0));
        let glance = near(c) * ease((2.6 * c.sway(0.075, 0.0) - 1.0).clamp(0.0, 1.0));
        let them = at(n + Vec3::NEG_Z * 5.0);
        let asleep = if l.awake { 0.0 } else { 1.0 };
        let shift = Vec3::new(0.3 * c.sway(0.21, 0.0), 0.0, 0.2 * c.sway(0.16, 0.2));
        let wrist = if l.sort == Sort::Limb { [Vec3::X * -0.7, Vec3::X * 0.7].map(|x| n + Vec3::Y * (l.half.y - 1.0) + x) } else { [low(l, 0), low(l, 1)] };
        Stand {
            neck: n + shift, wrist, had: if l.sort == Sort::Limb { 1.0 } else { 0.0 }, yaw: 0.0, pin, face: them + (you - them) * glance, nod: [4.0 + 9.0 * asleep + 8.0 * voice + 2.0 * c.sway(0.27, 0.1), 10.0 * voice],
            rib: HALO + 0.4 * c.sway(0.25, 0.0), round: 0.0, hand, way, air, draw,
        }
    }
    /// With nobody in it. The mask hangs where a face would be, and has a look round. Whoever comes near is shown the inside of it.
    fn empty(c: &Cue) -> Stand {
        let e = near(c);
        let (hand, way) = hangs(c);
        let (air, draw) = breath(c);
        // (every now and then it turns round again, to see what is keeping you)
        let u = (c.t / 13.0).fract();
        let peeps = ease(((u - 0.70) / 0.08).clamp(0.0, 1.0)) * (1.0 - ease(((u - 0.90) / 0.08).clamp(0.0, 1.0)));
        let held_out = e * (1.0 - peeps);
        let pin = MASK[2] + Vec3::new(0.6 * c.sway(0.13, 0.0), -1.2 * e + 0.4 * c.sway(0.27, 0.0), -6.5 * e);
        let you = c.eye.map_or(0.0, |v| (-(v.x - pin.x)).atan2(-(v.z - pin.z)).to_degrees().clamp(-40.0, 40.0));
        let about = 30.0 * c.sway(0.045, 0.0);
        let q = [-1.0f32, 1.0];
        Stand {
            neck: FEET.with_y(47.0),
            // the loops come down to where one's hands are
            wrist: std::array::from_fn(|i| Vec3::new(q[i] * 10.4 + 0.5 * c.sway(0.31, 0.2 * i as f32), HUNG[i].y - LONG - 3.4 + 0.5 * c.sway(0.2, 0.4) - 15.0 * e, -0.6 - 9.0 * e + 0.8 * c.sway(0.27, 0.1 + 0.05 * i as f32))),
            had: 1.0, yaw: 3.0 * c.sway(0.07, 0.3), pin, face: about + (you - about) * e + 180.0 * held_out, nod: [3.0 - 9.0 * held_out + 2.0 * c.sway(0.27, 0.1), 7.0 * e * peeps],
            rib: HALO + 0.4 * c.sway(0.25, 0.0), round: 0.0, hand, way, air, draw,
        }
    }

    fn doing(c: &Cue, l: Option<&Cargo>) -> Stand {
        let Some(l) = l else { return empty(c) };
        let (b, rest) = (c.beat, rests(c, l));
        let who = l.soul && l.sort != Sort::Limb;
        let n = neck(l);
        let [top, bottom] = reaches(l);
        // ---- how it stands between one thing and the next
        let facing = Stand { pin: before(l), face: 180.0, nod: [6.0, 0.0], ..rest };
        let hands_up = |s: Stand| if arms(l) { Stand { neck: n, wrist: [up(l, 0), up(l, 1)], had: 1.0, ..s } } else { Stand { neck: n, ..s } };
        let (seen, shut) = (hands_up(if who { facing } else { rest }), hands_up(if who { Stand { pin: on(l), face: 0.0, nod: [0.0; 2], ..rest } } else { rest }));
        let at = |low: bool| if low { bottom } else { top };
        let low = b.arg & LOW > 0;
        // (while they are at it, it lets them speak: it takes it off their mouth for as long as that)
        let speaks = |s: Stand| { let v = c.voice.max(c.seats[0].voice); Stand { pin: s.pin + Vec3::new(0.0, 0.8, -2.4) * v, nod: [s.nod[0] - 10.0 * v, s.nod[1]], ..s } };
        // ---- with their backs to the room, and with a plate on those
        let wall = Stand { yaw: 180.0, ..rest };
        let p = spot(l);
        let (plate, turned) = (p + Vec3::new(0.0, 4.6, -0.34), [180.0f32, 0.0, 0.0]);
        let pressed = Stand { hand: plate, way: turned, ..wall };
        match b.what {
            HELLO => {
                // it comes before them, and has a look, with its head on one side
                let d = rest.to(facing, c.from(0.04, 0.60));
                let look = c.over(0.58, 0.72, 0.84, 0.98);
                Stand { pin: d.pin + Vec3::Z * 2.6 * look, nod: [d.nod[0] + 3.0 * look, d.nod[1] + if b.arg == 0 { 13.0 } else { -13.0 } * look], ..d }
            }
            STRAPS => {
                let from = if who { facing } else { rest };
                let has = Stand { had: 1.0, ..from };
                from.to(has, c.from(0.02, 0.36)).to(seen, c.from(0.44, 0.94))
            }
            ON => {
                // it turns round. That is what it is like inside
                let round = Stand { face: 0.0, pin: before(l) + Vec3::Z * 0.6, nod: [-7.0, 0.0], ..seen };
                let d = seen.to(round, c.from(0.02, 0.46)).to(shut, c.from(0.48, 0.80));
                Stand { pin: d.pin + Vec3::Z * 0.5 * c.over(0.82, 0.87, 0.90, 0.97), ..d }
            }
            DRAW => Stand { rib: HALO + (top - HALO) * c.from(0.25, 1.0), air: rest.air + (1.0 - rest.air) * c.from(0.04, 0.80), draw: c.over(0.02, 0.22, 0.72, 0.96) + rest.draw * (1.0 - c.from(0.0, 0.1)), ..shut },
            COAT => {
                let k = 0.45 * c.from(0.0, 1.0) + 0.55 * c.k;
                let round = 360.0 * c.from(0.0, 1.0) * if b.arg & BACK > 0 { -1.0 } else { 1.0 };
                speaks(Stand { neck: n + Vec3::new(0.5 * (c.since() * 2.1).sin(), 0.0, 0.3 * (c.since() * 2.9).sin()) * hump(c.k), rib: at(low) + (at(!low) - at(low)) * k, round, air: 0.94 + 0.06 * (c.since() * 9.0).sin() * hump(c.k), draw: 0.6 * c.over(0.0, 0.1, 0.9, 1.0), ..shut })
            }
            CLOG => Stand { rib: at(low), air: 0.94, ..shut },
            AIR => {
                // it lets them have some. They do not need any. It has never been told
                let off = c.over(0.04, 0.34, 0.66, 0.94);
                let d = Stand { rib: at(low), air: 0.94, ..shut };
                Stand { pin: d.pin + Vec3::new(0.0, 1.4, -5.0) * off, nod: [-14.0 * off, 0.0], ..d }
            }
            WARM => Stand { rib: at(low) + (HALO - at(low)) * c.from(0.10, 0.96), round: -360.0 * c.from(0.02, 0.98), air: 0.94 - 0.94 * c.from(0.04, 0.90), draw: -c.over(0.02, 0.20, 0.70, 0.98), ..shut },
            OFF => {
                let away = Stand { pin: before(l) + Vec3::Z * 0.8, nod: [-5.0, 0.0], ..shut };
                let d = shut.to(away, c.from(0.04, 0.38)).to(seen, c.from(0.36, 0.80));
                // (so that they see what it has on of theirs)
                Stand { nod: [d.nod[0], d.nod[1] + 9.0 * c.over(0.78, 0.88, 0.92, 1.0)], ..d }
            }
            EDGE => {
                // along the jaw, from the one ear to the other, where it has left a line
                let a = (-1.0 + 2.0 * c.from(0.32, 0.84)) * 112.0f32.to_radians();
                let [h, w] = l.head;
                let tip = n + Vec3::new(a.sin() * w * 0.51, h * (0.44 - 0.42 * a.cos()) + 0.3, -w * 0.5 + 0.1 + 2.0 * a.sin().powi(2) - 0.4 * (c.since() * 11.0).sin().abs() * c.over(0.32, 0.36, 0.80, 0.84));
                let (hand, way) = (tip - Vec3::new(0.0, -0.2, 6.4), [0.0, -6.0, 16.0 * a.sin()]);
                let d = seen.to(Stand { pin: rest.pin, face: rest.face, nod: rest.nod, ..seen }, c.from(0.0, 0.26));
                let k = c.over(0.02, 0.32, 0.84, 1.0);
                Stand { hand: rest.hand.lerp(hand, k) + Vec3::NEG_Z * 5.0 * hump(k), way: std::array::from_fn(|i| rest.way[i] + (way[i] - rest.way[i]) * k), ..d }
            }
            DANCE => {
                // once round, face to face, as if there were music
                let from = if c.was.what == EDGE { Stand { pin: rest.pin, face: rest.face, nod: rest.nod, ..seen } } else { seen };
                let hold = |i: usize| { let s = Seat::LIMBS[i]; n + l.socket(s) + Vec3::new(s.side() * 0.40, 0.36, -0.66).normalize() * l.arm.min(17.0) * 0.86 };
                let d = from.to(Stand { wrist: if arms(l) { [hold(0), hold(1)] } else { seen.wrist }, ..seen }, c.from(0.0, 0.22));
                let beat = (c.since() * 2.1 * PI).sin().abs() * c.over(0.10, 0.2, 0.84, 0.95);
                let step = Vec3::new(0.7 * (c.since() * 2.1 * PI / 3.0).sin(), 0.0, 0.0) * c.over(0.10, 0.2, 0.84, 0.95);
                let way = if b.arg == 0 { 360.0 } else { -360.0 };
                Stand { yaw: way * c.from(0.06, 0.96), neck: d.neck + step, pin: d.pin + step + Vec3::Y * 0.5 * beat, nod: [d.nod[0], d.nod[1] + 6.0 * (c.since() * 2.1 * PI / 3.0).sin() * c.over(0.10, 0.2, 0.84, 0.95)], ..d }
            }
            GO => {
                let hold = |i: usize| { let s = Seat::LIMBS[i]; n + l.socket(s) + Vec3::new(s.side() * 0.40, 0.36, -0.66).normalize() * l.arm.min(17.0) * 0.86 };
                let from = if who && arms(l) { Stand { wrist: [hold(0), hold(1)], ..seen } } else { seen };
                // the hands are put down for them, and only then let go of
                from.to(Stand { had: from.had, pin: from.pin, face: from.face, ..rest }, c.from(0.0, 0.44)).to(rest, c.from(0.46, 1.0))
            }
            ABOUT => Stand { yaw: 180.0 * c.from(0.05, 0.94), ..rest },
            PRESS => {
                let k = c.from(0.30, 0.62);
                let to = Stand { hand: plate + Vec3::new(1.4, 0.8, -4.6), way: [180.0, 0.0, 7.0], ..wall };
                let d = wall.to(to, c.from(0.02, 0.40)).to(Stand { hand: plate + Vec3::new(0.7, 0.3, 0.0), way: [180.0, 0.0, 6.0], ..wall }, k);
                // it is not straight. It is never straight the first time
                let d = Stand { way: [d.way[0], d.way[1], d.way[2] - 9.0 * c.over(0.66, 0.74, 0.80, 0.90)], ..d };
                d.to(pressed, c.from(0.82, 0.96))
            }
            SLIP => {
                let (down, back) = (c.over(0.06, 0.20, 0.44, 0.72), c.over(0.72, 0.80, 0.84, 0.92));
                Stand { hand: plate + Vec3::new(-0.8 * down, -3.4 * down + 0.5 * back, -0.3 * down), way: [180.0, 0.0, -11.0 * down + 2.0 * back], ..wall }
            }
            PUFF => {
                let k = c.over(0.0, 0.36, 0.72, 1.0);
                Stand { rib: HALO + (p.y - HALO) * k, round: -46.0 * k, draw: 0.5 * c.over(0.36, 0.46, 0.60, 0.80), hand: plate + Vec3::Z * 0.14 * c.over(0.30, 0.38, 0.66, 0.76), ..pressed }
            }
            PEEL => {
                // from above, and slowly; and then all at once
                let off = Stand { hand: plate + Vec3::new(0.6, 1.0, -3.4), way: [180.0, 26.0, 0.0], ..wall };
                pressed.to(off, c.from(0.04, 0.40)).to(Stand { hand: plate + Vec3::new(5.0, 3.0, -9.0), way: [150.0, 8.0, 6.0], ..wall }, c.from(0.36, 0.60)).to(wall, c.from(0.58, 1.0))
            }
            READ => {
                // one, and another, and another. It moves its brush along under them as a child does
                let k = 0.5 + (c.from(0.34, 0.46) + c.from(0.54, 0.66)) * 1.0 - 0.5;
                let at = p + Vec3::new(2.8 * (1.0 - k), -3.0, -0.9 - 0.8 * (1.0 - c.over(0.24, 0.27, 0.32, 0.36) - c.over(0.46, 0.49, 0.52, 0.56) - c.over(0.66, 0.69, 0.74, 0.78)));
                let k = c.over(0.0, 0.24, 0.80, 1.0);
                Stand { hand: rest.hand.lerp(at - Vec3::Z * 6.4, k) + Vec3::NEG_Z * 4.0 * hump(k), way: std::array::from_fn(|i| rest.way[i] * (1.0 - k)), ..wall }
            }
            FRONT => Stand { yaw: 180.0 + 180.0 * c.from(0.05, 0.94), ..rest },
            _ => rest,
        }
    }

    pub(super) fn pose(c: &Cue, j: &mut Joints) {
        let l = load(c);
        let d = doing(c, l.as_ref());
        let turned = Quat::from_rotation_y(d.yaw.to_radians());
        let mid = FEET.with_y(0.0);
        let about = |p: Vec3| mid + turned * (p - mid);
        // ---- what they stand on
        j.turn(PLATE, Vec3::Y, d.yaw);
        let peg = l.as_ref().map_or(0.0, peg);
        j.size(PEG, Vec3::new(1.0, (peg + 0.8) / 0.9, 1.0)).slide(CUP, Vec3::Y * peg);
        // ---- the ring, and what rides on it. (For the broad ones the rib is let out a little)
        j.turn(RING, Vec3::Y, d.round).turn(WHEEL, Vec3::Y, d.round * -6.0);
        let wide = l.as_ref().map_or(1.0, |l| ((l.shoulder[0] + 8.6) / ROUND).clamp(1.0, 1.10));
        for (id, a) in ROD.into_iter().zip([-46.0f32, 46.0]) {
            j.slide(id, Vec3::new(a.to_radians().sin(), 0.0, a.to_radians().cos()) * RODS * (wide - 1.0));
        }
        j.slide(RIB, Vec3::Y * (d.rib - HALO)).size(RIB, Vec3::new(wide, 1.0, wide));
        for (i, (id, a)) in JET.into_iter().zip([-94.0f32, 0.0, 94.0]).enumerate() {
            let side = Vec3::new(a.to_radians().cos(), 0.0, -a.to_radians().sin());
            let mut tip = 4.0 * c.sway(0.17, 0.33 * i as f32);
            match c.beat.what {
                // each of them has a look up and down first
                DRAW => tip += 26.0 * (c.from(0.20 + 0.14 * i as f32, 0.36 + 0.14 * i as f32) * TAU).sin(),
                COAT => tip += 15.0 * (c.since() * 3.4 + 2.1 * i as f32).sin() * c.over(0.0, 0.12, 0.88, 1.0),
                CLOG if (c.beat.arg >> 2) as usize % 3 == i => {
                    // it shakes itself; and knocks; and again
                    let k = c.over(0.10, 0.16, 0.24, 0.30) + c.over(0.34, 0.40, 0.46, 0.52);
                    tip += 34.0 * k + 6.0 * (c.since() * 40.0).sin() * c.over(0.54, 0.60, 0.66, 0.74);
                }
                WARM => tip += 10.0 * (c.since() * 1.6 + 2.1 * i as f32).sin() * c.over(0.0, 0.2, 0.8, 1.0),
                PUFF if i == 0 => tip *= 1.0 - c.over(0.0, 0.3, 0.8, 1.0),
                _ => {}
            }
            j.turn(id, side, tip);
        }
        // ---- what is turned with them: the straps, as tight as they have to be, and the mask
        j.turn(DISC, Vec3::Y, d.yaw);
        for i in 0..2 {
            let x = [-1.0f32, 1.0][i];
            let up = l.as_ref().map_or(HUNG[i].y - LONG, |l| (neck(l).y + 9.0).clamp(HUNG[i].y - LONG, 69.0));
            let loose = Vec3::new(x * 9.6 + 0.4 * c.sway(0.31, 0.2 * i as f32), up, 0.7 * c.sway(0.27, 0.1 + 0.05 * i as f32));
            let (from, to) = (about(HUNG[i]), about(loose.lerp(d.wrist[i] + Vec3::Y * 3.4, d.had)));
            j.aim(STRAP[i], Vec3::NEG_Y, to, 1.0).size(STRAP[i], Vec3::new(1.0, ((to - from).length() / LONG).max(0.1), 1.0));
            // (they hang straight, whatever the strap does; and they are drawn tight round whatever is in them)
            let way = (from - to).normalize_or(Vec3::Y);
            let tight = if l.is_some() { 1.0 - 0.26 * d.had } else { 1.0 };
            j.slide(LOOP[i], turned.inverse() * (to - from) + Vec3::Y * LONG).face(LOOP[i], Quat::IDENTITY.slerp(Quat::from_rotation_arc(Vec3::Y, way), 0.5) * turned, 1.0).size(LOOP[i], Vec3::new(tight, 1.0, tight));
        }
        stretch(j, ARM, MASK, about(d.pin), turned * Vec3::new(1.0, 0.30, -0.25));
        let looks = Quat::from_rotation_y((d.yaw + d.face).to_radians()) * Quat::from_rotation_x((-d.nod[0]).to_radians()) * Quat::from_rotation_z(d.nod[1].to_radians());
        let big = l.as_ref().map_or(Vec3::ONE, |l| Vec3::new(l.head[1] / 11.0, l.head[0] / 12.6, l.head[1] / 11.0).clamp(Vec3::splat(0.8), Vec3::splat(1.3)));
        j.face(ARM[2], looks, 1.0).size(ARM[2], big);
        // ---- the other hand
        stretch(j, HAND, PLATED, d.hand, Vec3::new(0.30, 0.5, -1.0));
        j.face(HAND[2], Quat::from_rotation_y(d.way[0].to_radians()) * Quat::from_rotation_x(d.way[1].to_radians()) * Quat::from_rotation_z(d.way[2].to_radians()), 1.0);
        // ---- what it breathes with
        for (i, id) in LUNG.into_iter().enumerate() {
            j.size(id, Vec3::splat(0.90 + 0.17 * d.air + 0.01 * c.sway(0.8, 0.5 * i as f32)));
        }
        for (i, id) in GILL.into_iter().enumerate() {
            j.turn(id, Vec3::X, 7.0 + 34.0 * d.draw.max(0.0) + 14.0 * (-d.draw).max(0.0) + 1.5 * c.sway(0.4, 0.3 * i as f32));
        }
        for (i, id) in STRIPS.into_iter().enumerate() {
            j.turn(id, Vec3::X, -11.0 * d.draw + 1.2 * c.sway(0.24, 0.3 * i as f32)).turn(id, Vec3::Z, 0.8 * c.sway(0.18, 0.4 * i as f32));
        }
        // ---- the counter runs, and stops, the last figure first; and nods to each of them when it is read back
        for (i, id) in DIGIT.into_iter().enumerate() {
            let to = 0.90 - 0.12 * i as f32;
            let run = if c.is(PEEL) { 360.0 * [1.0, 1.0, 2.0][i] * c.from(0.26, to) } else { 0.0 };
            let nod = if c.is(READ) { let a = 0.28 + 0.21 * i as f32; 9.0 * c.over(a, a + 0.03, a + 0.04, a + 0.09) } else { 0.0 };
            j.turn(id, Vec3::X, run + nod);
        }
        // ---- and what it has written
        if let Some(l) = l.as_ref().filter(|_| matches!(c.beat.what, PRESS | SLIP | PUFF | PEEL | READ | FRONT)) {
            // (it has been under the plate for some time, as small as a grain, before there is anything of it to be seen; and is gone when nobody can see it any more)
            let there = match c.beat.what { PRESS => c.from(0.2, 1.0), FRONT => 1.0 - c.from(0.80, 1.0), _ => 1.0 };
            let much = match c.beat.what { PRESS | SLIP => 0.0, PUFF if c.was.what != PUFF => c.from(0.42, 0.66), FRONT => 1.0 - c.from(0.62, 0.78), _ => 1.0 };
            let home = FEET - Vec3::Y * 2.0;
            // `spot` is where it is when they have their back to the room: half a turn from how they stand
            let p = mid + Quat::from_rotation_y((d.yaw - 180.0).to_radians()) * (spot(l) - Vec3::Z * 0.12 - mid);
            let scale = if l.sort == Sort::Body { 1.0 } else { 0.7 };
            j.slide(NUMBER, (p - home) * there).face(NUMBER, Quat::from_rotation_y((d.yaw - 180.0).to_radians()), 1.0).size(NUMBER, Vec3::splat(1.0 + (20.0 * scale - 1.0) * much));
        }
    }

    pub(super) fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
        if hand != 0 {
            return None;
        }
        let was = c.load.unwrap_or(Cargo::only_head());
        let l = usual(&was);
        let d = doing(c, Some(&l));
        let turn = Quat::from_rotation_y(d.yaw.to_radians());
        let mid = FEET.with_y(0.0);
        let mut h = Held::hung();
        for (i, s) in Seat::LIMBS.into_iter().enumerate().filter(|x| was.has(x.1)) {
            // (the feet stay where they have been put)
            let p = if s.arm() { d.wrist[i] } else { Vec3::new(s.side() * (l.hip[0] + 0.4), FEET.y + 3.0, FEET.z) } - d.neck;
            let from = l.socket(s);
            h.at[i] = Some(from + (p - from).clamp_length_max(if s.arm() { l.arm } else { l.leg } * 0.99));
        }
        if was.sort != Sort::Body {
            h = Held::hung();
        }
        h.shake = match c.beat.what { HELLO | ON => 0.12 * l.fear, DRAW | COAT | CLOG => 0.16 * l.fear, _ => 0.0 };
        Some(Grip { at: place(mid + turn * (d.neck - mid), turn), held: h })
    }

    /// The colour of the day.
    fn hue(c: &Cue) -> u32 {
        DYES[(c.die(40) * 7.0) as usize % 7]
    }
    pub(super) fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
        if c.full < 0.2 {
            return;
        }
        out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, 44.0, -21.0), way: Vec3::X * 74.0, much: 0.5, hue: 0xFFF2DC });
        let tip = |i: usize| {
            let a = [-94.0f32, 0.0, 94.0][i].to_radians();
            let at = |r: f32| Vec3::new(FEET.x + a.sin() * r, HALO, FEET.z + a.cos() * r);
            let (p, q) = (j.point(JET[i], at(ROUND - 6.4).into()), j.point(JET[i], at(ROUND).into()));
            (p, (p - q).normalize_or(Vec3::NEG_Y))
        };
        // (nobody is sprayed while they speak)
        let quiet = 1.0 - (c.voice.max(c.seats[0].voice) * 1.6).min(1.0);
        match c.beat.what {
            DRAW => for i in 0..3 {
                let k = (c.k - 0.42 - 0.14 * i as f32) / 0.10;
                if (0.0..1.0).contains(&k) {
                    let (p, w) = tip(i);
                    out.push(Fx { what: Stuff::Steam, at: p, way: w * 26.0, much: 0.4, hue: hue(c) });
                }
            },
            COAT if c.k > 0.05 && c.k < 0.96 && quiet > 0.3 => {
                for i in 0..3 {
                    let (p, w) = tip(i);
                    out.push(Fx { what: Stuff::Steam, at: p, way: w * 34.0, much: 0.85 * quiet, hue: hue(c) });
                }
                // what misses them is drawn up
                out.push(Fx { what: Stuff::Steam, at: Vec3::new(0.0, j.pivot(RIB).y + 4.0, FEET.z), way: Vec3::Y * 30.0, much: 0.4, hue: hue(c) });
            }
            CLOG => {
                let (p, w) = tip((c.beat.arg >> 2) as usize % 3);
                if c.k > 0.10 && c.k < 0.6 {
                    out.push(Fx { what: Stuff::Drip, at: p, way: Vec3::NEG_Y * 10.0, much: 0.5, hue: hue(c) });
                } else if c.k > 0.74 && c.k < 0.9 {
                    out.push(Fx { what: Stuff::Steam, at: p, way: w * 40.0, much: 0.7, hue: hue(c) });
                }
            }
            WARM if c.k > 0.1 && c.k < 0.9 => for i in 0..3 {
                let (p, w) = tip(i);
                out.push(Fx { what: Stuff::Steam, at: p, way: w * 20.0, much: 0.25, hue: 0xF4EEE4 });
            },
            OFF if c.k > 0.4 => out.push(Fx { what: Stuff::Drip, at: j.point(ARM[2], [MASK[2].x, MASK[2].y - 14.0, MASK[2].z - 1.0]), way: Vec3::NEG_Y * 8.0, much: 0.35, hue: hue(c) }),
            PUFF if c.k > 0.42 && c.k < 0.68 => {
                let (p, w) = tip(0);
                out.push(Fx { what: Stuff::Steam, at: p, way: w * 30.0, much: 0.7, hue: 0x2A2624 });
            }
            // it has never quite dried, that thing
            IDLE if load(c).is_none() && (c.t / 5.2).fract() < 0.05 => out.push(Fx { what: Stuff::Drip, at: j.point(ARM[2], [MASK[2].x + 0.6, MASK[2].y - 15.0, MASK[2].z - 1.0]), way: Vec3::NEG_Y * 6.0, much: 0.3, hue: 0x3E7AA0 }),
            _ => {}
        }
    }
    pub(super) fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            HELLO => &[Heard(0.05, "reach", 0.2), Heard(0.60, "creak_brass", 0.12)],
            STRAPS => &[Heard(0.04, "rope_pull", 0.25), Heard(0.36, "ratchet", 0.3), Heard(0.60, "rope_pull", 0.25)],
            ON => &[Heard(0.04, "creak_brass", 0.15), Heard(0.80, "mask_on", 0.35)],
            DRAW => &[Heard(0.03, "old_breath", 0.4), Heard(0.44, "tick", 0.2), Heard(0.58, "tick", 0.2), Heard(0.72, "tick", 0.2)],
            COAT => &[Heard(0.04, "spray", 0.4), Heard(0.36, "spray", 0.35), Heard(0.68, "spray", 0.4)],
            CLOG => &[Heard(0.14, "clink", 0.3), Heard(0.38, "clink", 0.35), Heard(0.74, "spray", 0.35)],
            AIR => &[Heard(0.05, "creak_brass", 0.15), Heard(0.90, "mask_on", 0.25)],
            WARM => &[Heard(0.03, "old_breath", 0.35)],
            OFF => &[Heard(0.06, "wet_pull", 0.2), Heard(0.42, "creak_brass", 0.12)],
            EDGE => &[Heard(0.34, "brush_stroke", 0.3), Heard(0.60, "brush_stroke", 0.3)],
            // one two three, one two three
            DANCE => &[Heard(0.10, "tock", 0.2), Heard(0.20, "tick", 0.12), Heard(0.30, "tick", 0.12), Heard(0.40, "tock", 0.2), Heard(0.50, "tick", 0.12), Heard(0.60, "tick", 0.12), Heard(0.70, "tock", 0.2), Heard(0.80, "tick", 0.12), Heard(0.90, "tick", 0.12)],
            GO => &[Heard(0.44, "ratchet", 0.2), Heard(0.52, "rope_pull", 0.2)],
            ABOUT | FRONT => &[Heard(0.04, "creak_brass", 0.25), Heard(0.90, "clunk", 0.2)],
            PRESS => &[Heard(0.04, "reach", 0.25), Heard(0.60, "clink", 0.25), Heard(0.80, "scrape", 0.12)],
            SLIP => &[Heard(0.08, "scrape", 0.25), Heard(0.70, "clink", 0.25)],
            PUFF => &[Heard(0.03, "trolley", 0.2), Heard(0.42, "spray", 0.45)],
            PEEL => &[Heard(0.06, "wet_pull", 0.2), Heard(0.32, "ratchet", 0.3), Heard(0.66, "tock", 0.25), Heard(0.78, "tock", 0.25), Heard(0.90, "tock", 0.3)],
            READ => &[Heard(0.26, "tock", 0.25), Heard(0.48, "tock", 0.25), Heard(0.68, "tock", 0.25)],
            _ => &[],
        }
    }
}
pub use booth::paint_booth;

pub static RIGS: [Rig; 3] = [Rig {
    kind: p::ASSEMBLY_BENCH,
    draw: assembly_bench,
    calls: "the bench",
    says: "One lies down on it to be put right. There are four arms over it, and only three of them have a tool.",
    ways: slab::WAYS,
    pose: slab::pose,
    hold: slab::hold,
    fx: slab::fx,
    feels: slab::feels,
    heard: slab::heard,
    hum: Some(("hum_coil", 0.12)),
    places: 1,
    ports: &[Port { at: [-25.4, 28.4, 0.0], way: [0.0, 1.0, 0.0] }, Port { at: [0.0, 43.0, 16.4], way: [0.0, -1.0, 0.0] }],
    solid: &[[-33.0, 0.0, -16.0, 33.0, 30.0, 20.0], [-33.0, 30.0, 11.0, 33.0, 66.0, 21.0]],
}, Rig {
    kind: p::GANTRY,
    draw: gantry,
    calls: "the crane",
    says: "Five hooks on five strings, and a hand that holds those. It could simply lift them.",
    ways: crane::WAYS,
    pose: crane::pose,
    hold: crane::hold,
    fx: crane::fx,
    feels: crane::feels,
    heard: crane::heard,
    hum: Some(("winch", 0.10)),
    places: 1,
    ports: &[],
    solid: &[[-74.0, 0.0, -17.0, -65.0, 60.0, -7.0], [-74.0, 0.0, 7.0, -65.0, 60.0, 17.0], [65.0, 0.0, -17.0, 74.0, 60.0, -7.0], [65.0, 0.0, 7.0, 74.0, 60.0, 17.0]],
}, Rig {
    kind: p::PAINT_BOOTH,
    draw: paint_booth,
    calls: "the booth",
    says: "The mask is for their eyes. Everybody has had it on; and on the wall behind is where they stood.",
    ways: booth::WAYS,
    pose: booth::pose,
    hold: booth::hold,
    fx: booth::fx,
    feels: booth::feels,
    heard: booth::heard,
    hum: Some(("engine_breath", 0.12)),
    places: 1,
    ports: &[],
    solid: &[[-36.0, 0.0, -21.0, -28.0, 86.0, 24.0], [28.0, 0.0, -21.0, 36.0, 86.0, 24.0], [-28.0, 0.0, 17.5, 28.0, 86.0, 24.0]],
}];
