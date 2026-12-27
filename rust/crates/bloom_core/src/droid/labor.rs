//! Labour robots: a placeholder.

use super::book::*;
use super::kit::*;
use super::shell::{Coat, Ink, Stuff};
use super::visage::{self, Mask};
use super::Seat;
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::W;
use crate::body::paint::Part;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::life::person::Role;
use glam::{Quat, Vec3};

#[derive(Debug)]
pub struct Art {
    /// what is stencilled on it, wherever there is room
    pub word: &'static str,
}

/// What every labouring android is drawn over: a chest like a wardrobe on a stalk of black rubber, hips to hang legs from,
/// and limbs in two boxes each with a drum between them.
pub static BRUTE: Mould = Mould {
    torso: &[
        [0.0, 5.40, 3.30, 3.10], [0.5, 6.70, 4.10, 3.70], [2.0, 7.00, 4.50, 3.90], [5.0, 7.00, 4.70, 3.90], [8.0, 6.70, 4.40, 3.80], [9.6, 6.10, 3.90, 3.50], [10.2, 5.60, 3.50, 3.20],
        [10.4, 2.90, 2.50, 2.50], [13.2, 2.90, 2.50, 2.50], [13.4, 5.40, 3.10, 3.10], [15.0, 5.30, 3.20, 3.20], [17.0, 4.70, 3.00, 3.10], [18.4, 3.90, 2.60, 2.80], [20.0, 3.00, 2.20, 2.40],
    ],
    arm: &[[0.0, 2.10, 2.30], [3.0, 2.15, 2.35], [8.0, 2.05, 2.25], [9.5, 1.60, 1.70], [11.0, 2.20, 2.40], [14.0, 2.30, 2.50], [18.0, 1.90, 2.05], [20.0, 1.30, 1.40]],
    leg: &[
        [0.0, 2.20, 2.40, 2.40, 3.00], [2.0, 2.35, 2.60, 2.70, 3.00], [6.0, 2.45, 2.70, 2.70, 3.00], [10.5, 2.25, 2.45, 2.40, 3.00], [12.5, 1.90, 1.90, 1.90, 3.00],
        [14.0, 2.20, 2.20, 2.30, 3.00], [16.0, 2.45, 2.40, 2.70, 3.00], [20.0, 2.40, 2.35, 2.50, 3.00], [23.0, 2.10, 2.10, 2.20, 3.00], [24.5, 1.20, 1.20, 1.20, 3.00], [26.0, 1.20, 1.20, 1.20, 3.00],
    ],
    head: [9.6, 9.6, 10.4], shoulder: 41.0, hip: 23.0, crotch: 21.0, knee: 12.0, ankle: 2.9, joint: 2.10, elbow: 10.6, wrist: 18.2, hand: 4.7, reach: 9.60, foot: [7.6, 4.6], neck: 1.90,
};

pub static MODELS: [Model; 1] = [Model {
    id: "yellowback", name: "Yellowback", maker: "Yellowback Works", blurb: "Lifts what four men lift, and does not go home at five. They were painted yellow so that nobody would walk into one, and they are the ones who are walked into.",
    build: Build { tall: 196.0, mould: Some(&BRUTE), neck: 0.4, kilos: 240.0, ..HIM }, paint: Paint { shell: 0xD8A818, second: 0x5A6068, trim: 0x24262C, joint: 0x9AA2AC, rubber: 0x26282F, glow: 0xFFB040, livery: Livery::Plain, badge: Badge::None },
    can: CAN, mind: MIND, tags: &["dutiful"], jobs: &[Role::Labourer], homes: &[], price: 1900.0, common: 6.0, gear: Gear::Legs, arms: true, voice: Voice::It,
    art: super::book::Art::Labor({ static A: Art = Art { word: "HR-2" }; &A }),
}];
fn art(l: &super::Limb) -> &'static Art {
    match l.model().art { super::book::Art::Labor(a) => a, _ => &Art { word: "" } }
}

pub fn part(k: &mut Kit) {
    let a = art(&k.l);
    let (u, side) = (k.k, k.side());
    let open = super::shell::open(&k.l);
    match k.seat {
        Seat::Head => {
            let h = W::one(B::Head);
            let c = k.head(0.0, 6.5, 0.0);
            let hk = k.hk();
            k.block(c, Vec3::new(12.6, 11.6, 12.6) * hk, Quat::IDENTITY, 1.4 * hk, Dab::Shell, h);
            let c = k.head(0.0, 7.0, -6.2);
            k.block(c, Vec3::new(11.4, 7.6, 1.2) * hk, Quat::IDENTITY, 0.5 * hk, Dab::Black, h);
            let c = k.head(0.0, 7.0, -6.9);
            k.bulge(c, glam::Vec2::new(10.4, 6.6) * hk, 0.5 * hk, 6);
        }
        Seat::Torso => {
            if open {
                k.torso_frame(Works::Hydraulic);
            }
            let sq = |q: crate::body::shape::Sec, _: f32| Kit::cast(q, 0.30, 0.0);
            k.shell_of(Part::Torso, 0.0, 10.2, &|_| 0.0, &sq);
            k.lid_of(&sq(k.s.torso(0.0), 0.0), 0.0, true, Dab::ShellLight, W::one(B::Chest));
            k.lid_of(&sq(k.s.torso(10.2), 0.0), 0.0, false, Dab::ShellDark, W::one(B::Chest));
            let (y0, y1) = (k.s.torso(9.8).y, k.s.torso(14.2).y);
            let (pe, sp) = (k.rest.at(B::Pelvis).y, k.rest.at(B::Chest).y);
            k.bellows(Vec3::new(0.0, y0, 0.0), Vec3::new(0.0, y1, 0.0), 2.9 * u, 0.42 * u, 5, &move |t| W::mix(B::Pelvis, B::Chest, ((y0 + (y1 - y0) * t - pe) / (sp - pe)).clamp(0.0, 1.0)));
            k.shell_of(Part::Torso, 13.4, 19.0, &|_| 0.0, &sq);
            k.lid_of(&sq(k.s.torso(13.4), 0.0), 0.0, true, Dab::ShellLight, W::one(B::Pelvis));
            k.lid_of(&sq(k.s.torso(19.0), 0.0), 0.0, false, Dab::ShellDark, W::one(B::Pelvis));
            // two boxes on the chest, with its name on one of them
            let q = k.s.torso(3.6);
            for s in [-1.0f32, 1.0] {
                k.block(Vec3::new(s * 2.9 * u, q.y, -q.hf - 0.30 * u), Vec3::new(5.0, 4.0, 1.0) * u, Quat::IDENTITY, 0.30 * u, Dab::Shell, W::one(B::Chest));
            }
            let z = -q.hf - 0.82 * u;
            k.stencil(a.word, Vec3::new(-2.9 * u, q.y + 0.4 * u, z), Vec3::NEG_X, Vec3::Y, 1.3 * u, Dab::Black, W::one(B::Chest));
            k.emblem(Badge::Star, Vec3::new(2.9 * u, q.y + 0.1 * u, z), Vec3::NEG_X, Vec3::Y, 1.9 * u, Dab::Black, Dab::Black, W::one(B::Chest));
            let q = k.s.torso(7.6);
            k.slots(Vec3::new(0.0, q.y, -q.hf - 0.02 * u), Vec3::NEG_X, Vec3::Y, 4.4 * u, 2.2 * u, 4, Dab::Black, W::one(B::Chest));
        }
        Seat::ArmL | Seat::ArmR => {
            let p = Part::Arm(side as i8);
            let l = k.arm();
            let [_, up, fo, ha, ..] = l.upper;
            if open {
                k.arm_frame(Works::Hydraulic);
            }
            // a pad over the shoulder, a box, a drum, a box, a ring
            k.knuckle(l.shoulder, Vec3::X, 1.7 * u, 3.6 * u, W::one(up));
            k.hull(l.shoulder + Vec3::new(side * 0.25, 0.9, 0.0) * u, Quat::IDENTITY, &[[1.5 * u, 1.9 * u, 2.1 * u, 0.0, 0.0], [0.9 * u, 2.7 * u, 2.9 * u, 0.0, 0.0], [-1.7 * u, 2.8 * u, 3.0 * u, 0.0, 0.0], [-2.1 * u, 2.4 * u, 2.7 * u, 0.0, 0.0]], 0.40, Dab::Shell, &|_| W::one(up));
            let sq = |q: crate::body::shape::Sec, _: f32| Kit::cast(q, 0.30, 0.0);
            k.shell_of(p, 3.6, 8.2, &|_| 0.0, &sq);
            for (r, top) in [(3.6f32, true), (8.2, false)] {
                k.lid_of(&sq(k.s.arm(side, r), 0.0), 0.0, top, if top { Dab::ShellLight } else { Dab::ShellDark }, W::one(up));
            }
            k.knuckle(l.elbow, Vec3::X, 1.45 * u, 4.6 * u, W::one(fo));
            k.shell_of(p, 11.2, 18.4, &|_| 0.0, &sq);
            for (r, top) in [(11.2f32, true), (18.4, false)] {
                k.lid_of(&sq(k.s.arm(side, r), 0.0), 0.0, top, if top { Dab::ShellLight } else { Dab::ShellDark }, W::one(fo));
            }
            let q = k.s.arm(side, 6.2);
            k.slots(Vec3::new(q.cx - side * 0.2 * u, q.y, -q.hf - 0.02 * u), Vec3::NEG_X, Vec3::Y, 1.5 * u, 2.6 * u, 6, Dab::Black, W::one(up));
            k.stencil(&k.serial(3), Vec3::new(q.cx + side * q.hw, q.y - 1.0 * u, 0.0), Vec3::new(0.0, 0.0, -side), Vec3::Y, 0.9 * u, Dab::Black, W::one(up));
            k.stencil(a.word, l.shoulder + Vec3::new(side * 3.07, 0.6, 0.0) * u, Vec3::new(0.0, 0.0, -side), Vec3::Y, 1.2 * u, Dab::ShellLight, W::one(up));
            let q = k.s.arm(side, 14.4);
            k.block(Vec3::new(q.cx + side * (q.hw + 0.3 * u), q.y, 0.0), Vec3::new(0.9 * u, 4.4 * u, 3.4 * u), Quat::IDENTITY, 0.3 * u, Dab::Second, W::one(fo));
            k.hub(l.wrist + Vec3::Y * 0.5 * u, Vec3::Y, 1.5 * u, 0.8 * u, 10, Dab::Rubber, Dab::Black, W::one(fo));
            k.hub(l.wrist, Vec3::Y, 0.9 * u, 0.9 * u, 8, Dab::Joint, Dab::Joint, W::one(ha));
            k.grip(l.wrist - Vec3::Y * 0.3 * u, l.hand, Dab::Rubber, None);
        }
        Seat::LegL | Seat::LegR => {
            let p = Part::Leg(side as i8);
            let l = k.leg();
            let [th, sh, ..] = l.bones;
            if open {
                k.leg_frame(Works::Hydraulic);
            }
            let sq = |q: crate::body::shape::Sec, _: f32| Kit::cast(q, 0.30, 0.0);
            let x = k.s.leg(side, 2.0).cx;
            k.knuckle(Vec3::new(x, k.s.leg(side, 0.0).y, 0.0), Vec3::X, 1.7 * u, 4.4 * u, W::one(th));
            for (r0, r1, w) in [(1.6f32, 10.6f32, th), (14.4, 23.2, sh)] {
                k.shell_of(p, r0, r1, &|_| 0.0, &sq);
                k.lid_of(&sq(k.s.leg(side, r0), 0.0), 0.0, true, Dab::ShellLight, W::one(w));
                k.lid_of(&sq(k.s.leg(side, r1), 0.0), 0.0, false, Dab::ShellDark, W::one(w));
            }
            k.knuckle(Vec3::new(x, l.knee.y, 0.0), Vec3::X, 1.6 * u, 4.4 * u, W::one(sh));
            let q = k.s.leg(side, 5.6);
            k.slots(Vec3::new(q.cx + side * 0.9 * u, q.y, -q.hf - 0.02 * u), Vec3::NEG_X, Vec3::Y, 1.1 * u, 5.0 * u, 8, Dab::Black, W::one(th));
            k.sole(l.foot * 1.0, l.wide, 2.4 * u, Dab::Shell);
        }
    }
}
pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let i = |_: &crate::body::paint::Tx| Ink::new(q.t.shell, Stuff::Enamel);
    let sd = seat.side() as i8;
    match seat {
        Seat::Head => q.part(c, Part::Head, &i),
        Seat::Torso => { q.part(c, Part::Torso, &i); q.part(c, Part::Neck, &i) }
        Seat::ArmL | Seat::ArmR => { q.part(c, Part::Arm(sd), &i); q.part(c, Part::Hand(sd), &i) }
        _ => { q.part(c, Part::Leg(sd), &i); q.part(c, Part::Foot(sd), &i) }
    }
    q.dabs(c, seat, Stuff::Enamel, q.t.trim);
}
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    visage::ground(&mut c, m, Rgb::hex(0x20242A), 0.03);
    let (lid, _, g) = visage::mien(st);
    for side in [-1i32, 1] {
        let h = (6.0 * lid) as i32 + 1;
        c.rect(26 + side * 10 - 4 + (g[0] * 4.0) as i32, 24 - h / 2, 8, h, if m.on { m.tints().glow } else { Rgb::hex(0x30343A) });
    }
    let n = (st.smile * 4.0) as i32;
    c.rect(18, 40 - n / 2, 16, 1 + (st.open * 6.0) as i32, m.tints().glow);
    visage::wear(&mut c, m, st, false);
    c
}
