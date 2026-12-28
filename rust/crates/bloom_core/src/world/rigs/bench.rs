//! What stands in the workshops where they are made and mended: a bench, a crane, a cupboard for paint.

use super::shapes::{turn_to, Skin, OILED, RUB};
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
    tube: &'static str,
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
            (_, true) => ("lacquer_black", W, "lacquer_gold", W),
        };
        Coat { k, shell, white, trim, gilt, hide: if k.kuro { hx(0x6E6880) } else { [hx(0xB89A80), hx(0xA89C90), hx(0xD89A80), hx(0xD88878), hx(0xD87C74)][s.tier.min(4) as usize] }, lamp: if k.kuro { hx(0xC8F0FF) } else { hx(0xFFEFD0) }, tube: if k.kuro { "neon_bar_cyan" } else { "lamp_tube" } }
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
/// A mug, that somebody has put down there.
fn mug(m: &mut M, o: Vec3, r: f32, h: f32, c: Rgb) {
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[r * 0.9, 0.0], [r, h], [r * 0.8, h], [0.0, h * 0.62]], 6, "ceramic", c);
    m.horn(&[[o.x - r * 0.9, o.y + h * 0.8, o.z], [o.x - r * 1.9, o.y + h * 0.5, o.z], [o.x - r * 0.9, o.y + h * 0.2, o.z]], &[r * 0.18], 3, "ceramic", c);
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
    /// The rail they go along on; where each of them is as it is drawn; and the shoulder, the elbow and the wrist, from there.
    pub(super) const RAIL: Vec3 = Vec3::new(0.0, 57.0, 9.0);
    pub(super) const HOME: [f32; 4] = [-20.0, -6.4, 6.8, 20.4];
    pub(super) const JOINT: [Vec3; 3] = [Vec3::new(0.0, -1.0, -3.6), Vec3::new(0.0, 9.0, -15.6), Vec3::new(0.0, -14.0, -17.6)];
    /// So far from the wrist to the end of what each of them has in it.
    pub(super) const LONG: [f32; 4] = [4.4, 7.4, 8.6, 8.4];
    /// Its eye, as it is drawn: where it comes out of the back of it, the joint, and where it hangs.
    pub(super) const STALK: [Vec3; 3] = [Vec3::new(0.0, 63.0, 11.6), Vec3::new(4.0, 65.4, -2.0), Vec3::new(0.0, 59.0, -13.0)];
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
        back(m, &c, on);
        hatch(m, &c, on);
        beside(m, s, &c, on);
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
                m.lathe(o.into(), [0.0, 1.0, 0.0], &[[3.6, -1.5], [2.5, -0.2], [0.3, 0.9]], 5, "gingham", if k.kuro { hx(0x8A7AA0) } else { W });
                m.lathe(o.into(), [0.0, 1.0, 0.0], &[[2.76, -0.8], [2.6, -0.2]], 5, "velvet", hx(0x9A2A30));
                for q in LR {
                    m.taper([o.x, o.y - 0.45, o.z - 2.6], [o.x + q * 1.7, o.y - 0.2, o.z - 3.3], [0.5, 0.3], [1.1, 0.4], 0.0, "velvet", hx(0xB0323A));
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
        chine(m, 6, 2.8, k.bone, k.tint, |t| Vec3::new(-28.0 + 56.0 * t, 11.0 - 0.8 * (t * PI).sin(), 0.0), |_| Vec3::NEG_Y);
        for i in 0..7 {
            let x = -26.4 + 52.8 * i as f32 / 6.0;
            let big = 1.0 - 0.10 * ((i as f32 - 3.0) / 3.0).powi(2) + 0.05 * (i as f32 * 1.7).sin();
            let tint = k.tint.scale(0.93 + 0.04 * (i % 3) as f32);
            m.horn(&[[x, 11.0, 1.4], [x * 1.02, 12.6, 10.4], [x * 1.05, 23.6, 16.0 * big], [x * 1.04, 29.0, 13.4]], &[2.0, 1.6, 1.2, 0.5], 4, k.bone, tint);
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
            m.b(-23.0, 24.0, q * 9.2, 9.0, 3.0, 1.0, c.trim);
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
        m.joint(LUNG, [2.0, 12.0, 0.0], |m| m.horn(&[[-9.0, 14.6, 0.0], [-4.0, 15.6, 0.0], [8.0, 15.6, 0.0], [13.0, 14.6, 0.0]], &[1.0, 4.2, 3.9, 0.9], 7, "bio_sac", hx(0x7A5A50)));
        m.horn(&[[13.0, 14.6, 0.0], [22.0, 12.0, 5.4], [29.0, 6.0, 13.0], [31.0, 16.0, 18.8], [30.0, 40.0, 17.8]], &[0.95], 4, k.hose, RUB);
        m.horn(&[[-9.0, 14.6, 0.0], [-20.0, 11.6, 6.0], [-28.6, 4.0, 13.0], [-31.0, 15.0, 18.8], [-29.0, 44.0, 17.6]], &[0.9], 4, "bio_conduit", W);
        // ---- a rail for the feet of whoever works there, and what has worn it
        m.round([-24.0, 4.6, -18.6], [24.0, 4.6, -18.6], 0.9, 0.9, 6, "brushed", OILED);
        for q in LR {
            m.horn(&[[q * 17.0, 1.6, -13.0], [q * 17.0, 2.4, -17.4], [q * 17.0, 4.6, -18.6]], &[1.4, 1.1, 1.3], 5, k.joint, W);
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
            m.horn(&[[x, 2.6, 15.6], [x, 7.0, 15.6], [x * 1.01, 23.0, 16.8], [x, 28.0, 16.6]], &[2.7, 1.8, 1.8, 2.7], 5, k.bone, k.tint);
            m.round([x, 28.6, 14.0], [x, 28.6, 19.2], 2.6, 2.6, 6, k.joint, W);
            m.horn(&[[x, 29.0, 16.6], [x * 1.01, 33.0, 16.4], [x * 0.99, 54.0, 15.8], [x * 0.98, 59.0, 15.4]], &[2.7, 1.7, 1.7, 2.9], 5, k.bone, k.tint);
            m.taper([x * 1.03, 32.0, 14.6], [x * 1.02, 53.0, 14.2], [4.4, 1.6], [3.0, 1.4], 0.0, c.shell, c.white);
            m.horn(&[[x * 0.99, 57.0, 15.0], [q * 29.0, 58.0, 11.4], [q * 28.6, RAIL.y, RAIL.z]], &[2.0, 1.5, 1.5], 5, k.bone, k.tint);
        }
        chine(m, 10, 2.5, k.bone, k.tint, ridge, |t| Vec3::new(0.35 * (t - 0.5), 0.9, 0.3));
        m.round([-29.4, RAIL.y, RAIL.z], [29.4, RAIL.y, RAIL.z], 0.8, 0.8, 6, "brushed", W);
        for t in [0.30f32, 0.70] {
            let a = ridge(t);
            m.horn(&[a.into(), [a.x, a.y - 3.0, a.z - 3.4], [a.x, RAIL.y + 0.6, RAIL.z]], &[1.5, 1.0, 1.2], 5, k.bone, k.tint);
        }
        // what feeds the four of them, let hang from the one to the next
        for i in 0..3 {
            let (a, b) = (ridge(0.17 + 0.22 * i as f32), ridge(0.39 + 0.22 * i as f32));
            m.horn(&M::slack([a.x, a.y - 1.0, a.z - 2.0], [b.x, b.y - 1.0, b.z - 2.0], 4.6 + i as f32, 3), &[0.75], 3, k.hose, RUB);
        }
        if on && k.kuro {
            m.glow(0.0, 55.4, 11.2, 25.0, 0.7, 0.5, c.tube, W);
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
    fn beside(m: &mut M, s: &Look, c: &Coat, on: bool) {
        let k = c.k;
        m.b(-22.4, 31.4, 15.2, 14.0, 0.9, 9.6, c.shell);
        m.b(-22.4, 32.3, 10.6, 14.0, 0.8, 0.5, c.trim);
        m.horn(&[[-22.0, 25.0, 19.4], [-22.0, 28.6, 17.6], [-22.4, 31.4, 13.0]], &[1.2, 0.9, 0.7], 5, k.bone, k.tint);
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
        m.r(-29.0, 42.0, 12.9, 3.8, 5.0, 0.2, [-4.0, 0.0, 5.0], "paper", hx(0xD8C8A8));
        m.r(-29.0, 42.3, 12.7, 2.8, 3.4, 0.2, [-4.0, 0.0, 5.0], "art_face", hx(0xC0B090));
        // ---- the glass
        let o = GLASS;
        m.horn(&[[29.0, 42.0, 16.0], [26.0, 46.0, 17.0], [o.x, o.y, 17.6], [o.x, o.y, 14.4]], &[1.4, 1.2, 1.7, 3.0], 6, k.bone, k.tint);
        m.lathe(o.into(), [0.0, 0.0, -1.0], &[[3.4, -2.4], [6.1, -0.6], [6.1, 0.7], [5.0, 0.8]], 12, c.trim, c.gilt);
        disc(m, o + Vec3::NEG_Z * 0.2, Vec3::NEG_Z, 5.1, 12, "holo", hx(0x1C4A3C), 0.32);
        m.joint(TRACE, (o + Vec3::new(0.0, 0.0, -0.8)).into(), |m| {
            let c = if on { hx(0x70FFB0) } else { hx(0x204030) };
            m.glow = on;
            m.t(o.x, o.y - 0.4, o.z - 0.8, 0.8, 0.8, 0.2, if on { "lamp_white" } else { "glass_dark" }, c);
            m.t(o.x + 1.5, o.y - 0.2, o.z - 0.75, 2.2, 0.4, 0.16, if on { "lamp_white" } else { "glass_dark" }, c.scale(0.6));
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
        m.round([o.x - 1.6, o.y, o.z], [o.x + 1.6, o.y, o.z], 1.2, 1.2, 7, "rope", W);
        m.horn(&[[o.x, o.y, o.z], [o.x, o.y + 0.6, o.z + 3.4]], &[0.5], 4, k.joint, W);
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
                    m.horn(&[(q + Vec3::X * 0.9).into(), (q + d * 9.0 - up * 1.5).into(), (r - d * 2.0 - up * 0.6).into()], &[0.4], 3, if i == HOT { "cable_red" } else { k.hose }, if i == HOT { W } else { RUB });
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
        let at = |x: f32, y: f32, z: f32| [r.x + x, r.y - y, r.z + z];
        m.round(at(0.0, -1.4, 0.0), at(0.0, 0.8, 0.0), 1.25, 1.5, 7, "cloth_rib", red.scale(0.9));
        m.taper(at(0.0, 0.6, 0.0), at(0.0, 3.6, 0.0), [2.4, 1.7], [3.6, 1.6], 0.0, "knit", red);
        m.taper(at(0.5, 1.9, 0.72), at(0.5, 3.0, 0.72), [1.2, 0.4], [1.2, 0.4], 0.0, "knit", darn);
        for (i, id) in DIGIT.into_iter().enumerate() {
            if i < 4 {
                let x = (i as f32 - 1.5) * 0.92;
                let l = [2.9, 3.4, 3.3, 2.6][i];
                m.joint(id, at(x, 3.4, 0.0), |m| m.horn(&[at(x, 3.0, 0.0), at(x * 1.08, 3.4 + l * 0.5, -0.1), at(x * 1.12, 3.4 + l, -0.45)], &[0.62, 0.58, 0.42], 4, "knit", if i == 1 { red.scale(0.92) } else { red }));
            } else {
                m.joint(id, at(-1.4, 1.4, -0.2), |m| m.horn(&[at(-1.2, 1.2, 0.0), at(-2.3, 2.6, -0.3), at(-2.7, 4.2, -0.6)], &[0.7, 0.64, 0.45], 4, "knit", red.scale(0.96)));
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
        m.round([p.x - 1.7, p.y, p.z], [p.x + 1.7, p.y, p.z], 1.7, 1.7, 7, k.joint, W);
        m.joint(LAMP[0], p.into(), |m| {
            chine(m, 3, 1.3, k.bone, k.tint, |t| p.lerp(q, t), |_| Vec3::Y);
            m.joint(LAMP[1], q.into(), |m| {
                m.round([q.x - 1.4, q.y, q.z], [q.x + 1.4, q.y, q.z], 1.3, 1.3, 7, c.trim, c.gilt);
                chine(m, 2, 1.15, k.bone, k.tint, |t| q.lerp(r, t), |_| Vec3::new(0.0, 0.4, -1.0));
                m.joint(LAMP[2], r.into(), |m| {
                    let at = |y: f32| [r.x, r.y - y, r.z];
                    m.lathe(at(0.0), [0.0, -1.0, 0.0], &[[1.2, -1.4], [2.2, 0.4], [5.5, 2.4], [5.6, 3.2]], 10, c.shell, c.white);
                    m.lathe(at(0.0), [0.0, -1.0, 0.0], &[[5.7, 2.9], [5.7, 3.6], [4.7, 3.5]], 10, c.trim, c.gilt);
                    m.glow = on;
                    m.lathe(at(0.0), [0.0, -1.0, 0.0], &[[4.8, 3.3], [2.2, 2.7]], 10, if on { "lamp_white" } else { "glass_dark" }, if on { c.lamp } else { W });
                    m.glow = false;
                    m.round(at(1.4), at(3.2), 2.4, 2.2, 8, k.joint, W);
                    disc(m, Vec3::from(at(3.26)), Vec3::NEG_Y, 2.0, 8, "lens", W, 0.42);
                    for (i, id) in BLINK.into_iter().enumerate() {
                        let z = LR[i];
                        m.joint(id, [r.x, r.y - 3.4, r.z + z * 1.6], |m| m.taper([r.x, r.y - 3.35, r.z + z * 1.7], [r.x, r.y - 3.7, r.z + z * 1.5], [4.4, 1.5], [3.8, 1.2], 0.0, k.joint, W));
                    }
                });
            });
        });
    }

    pub(super) fn pose(_: &Cue, _: &mut Joints) {}
    pub(super) fn hold(_: &Cue, _: &Joints, _: u8) -> Option<Grip> {
        Some(Grip::new(place(HOLLOW, Quat::IDENTITY)))
    }
}
pub use slab::assembly_bench;

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::ASSEMBLY_BENCH,
    draw: assembly_bench,
    calls: "the bench",
    says: "",
    ways: &[],
    pose: slab::pose,
    hold: slab::hold,
    fx: no_fx,
    feels: unfelt,
    heard: unheard,
    hum: None,
    places: 1,
    ports: &[],
    solid: &[],
}];
