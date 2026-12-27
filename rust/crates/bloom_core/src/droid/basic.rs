//! Basic humanoids: a placeholder.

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
    pub wig: Option<&'static super::wig::Wig>,
    pub hair: u32,
}

pub static MODELS: [Model; 1] = [Model {
    id: "stub_basic", name: "Stub basic", maker: "Nobody", blurb: "A placeholder that is about to be replaced by something that is worth looking at.",
    build: HIM, paint: Paint { shell: 0xE8B820, second: 0x3A3E46, trim: 0xB83028, joint: 0x9AA0A8, rubber: 0x1E1F24, glow: 0x9AFFE0, livery: Livery::Plain, badge: Badge::None },
    can: CAN, mind: MIND, tags: &["plain"], jobs: &[Role::Labourer], homes: &[], price: 400.0, common: 1.0, gear: Gear::Legs, arms: true, voice: Voice::It,
    art: super::book::Art::Basic({ static A: Art = Art { wig: None, hair: 0 }; &A }),
}];

pub fn part(k: &mut Kit) {
    match k.seat {
        Seat::Head => {
            let h = W::one(B::Head);
            let c = k.head(0.0, 6.5, 0.0);
            let hk = k.hk();
            k.block(c, Vec3::new(12.6, 12.6, 12.6) * hk, Quat::IDENTITY, 0.8 * hk, Dab::Shell, h);
            let c = k.head(0.0, 6.5, -6.6);
            k.bulge(c, glam::Vec2::new(11.0, 10.0) * hk, 0.6 * hk, 6);
        }
        Seat::Torso => { k.shell(Part::Torso, 0.0, 20.0, &|_| 0.0); k.lid(Part::Torso, 0.0, 0.0, true, Dab::ShellLight); k.lid(Part::Torso, 20.0, 0.0, false, Dab::ShellDark); }
        Seat::ArmL | Seat::ArmR => { let p = Part::Arm(k.side() as i8); k.shell(p, 0.0, 9.0, &|_| 0.0); k.shell(p, 10.0, 20.0, &|_| 0.0); let a = k.arm(); let u = k.k; super::nan::hand(k, a.wrist, a.hand, u, Dab::Shell, Dab::ShellDark); }
        Seat::LegL | Seat::LegR => { let p = Part::Leg(k.side() as i8); k.shell(p, 0.0, 12.0, &|_| 0.0); k.shell(p, 13.0, 25.0, &|_| 0.0); let s = k.side(); super::nan::foot(k, s, 1.0); }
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
