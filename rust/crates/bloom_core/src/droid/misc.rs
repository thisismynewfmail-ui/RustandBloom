//! Service machines: whatever is neither a man nor a woman and has a job. A vacuum cleaner, a street sweeper, a mule, a
//! kettle that comes when it is called. Each of them has a head, and somebody in it.
//!
//! No two of them have anything in common but their sockets, so each brings whatever draws it (`Art`). The first ten are
//! here, the other ten in `droid/trade.rs`.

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

/// What draws one: its parts, what is painted on them, and its face.
#[derive(Debug)]
pub struct Art {
    pub part: fn(&mut Kit),
    pub paint: fn(&mut Canvas, &Coat, Seat),
    pub face: fn(&Mask, &FaceState) -> Canvas,
}
fn art(l: &super::Limb) -> &'static Art {
    match l.model().art { super::book::Art::Misc(a) => a, _ => match MODELS[0].art { super::book::Art::Misc(a) => a, _ => unreachable!("it is one of these") } }
}
pub fn draw(k: &mut Kit) {
    (art(&k.l).part)(k)
}
pub fn colour(c: &mut Canvas, q: &Coat, seat: Seat) {
    (art(q.l).paint)(c, q, seat)
}
pub fn mien(m: &Mask, st: &FaceState) -> Canvas {
    (art(&m.head).face)(m, st)
}

const fn both<const N: usize>(a: &[Model], b: &[Model]) -> [Model; N] {
    let mut all = [a[0]; N];
    let mut i = 0;
    while i < N {
        all[i] = if i < a.len() { a[i] } else { b[i - a.len()] };
        i += 1;
    }
    all
}
pub static MODELS: [Model; FIRST.len() + super::trade::SECOND.len()] = both(&FIRST, &super::trade::SECOND);

pub const FIRST: [Model; 1] = [Model {
    id: "stub_misc", name: "Stub misc", maker: "Nobody", blurb: "A placeholder that is about to be replaced by something that is worth looking at.",
    build: Build { tall: 110.0, ..HIM }, paint: Paint { shell: 0xE8B820, second: 0x3A3E46, trim: 0xB83028, joint: 0x9AA0A8, rubber: 0x1E1F24, glow: 0x9AFFE0, livery: Livery::Plain, badge: Badge::None },
    can: CAN, mind: MIND, tags: &["plain"], jobs: &[Role::Labourer], homes: &[], price: 400.0, common: 1.0, gear: Gear::Tracks, arms: true, voice: Voice::It,
    art: super::book::Art::Misc(&Art { part, paint, face }),
}];

fn part(k: &mut Kit) {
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
fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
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
fn face(m: &Mask, st: &FaceState) -> Canvas {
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
