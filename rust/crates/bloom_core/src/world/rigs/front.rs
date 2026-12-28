//! What there is in the hall besides the scales: the marks they wait on, and the mouth in the wall.
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::M;
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec3};

pub fn mark(m: &mut M, _: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 24.0, 1.0, 30.0, "cast_iron");
}
pub fn hatch(m: &mut M, _: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 60.0, 72.0, 34.0, "cast_iron");
}
/// Upright, with the soles in the two that are cast into it.
fn stands(c: &Cue, _: &Joints, _: u8) -> Option<Grip> {
    let high = c.load.map_or(52.0, |l| l.drop());
    Some(Grip::new(place(Vec3::new(0.0, high + 1.0, 0.0), Quat::IDENTITY)))
}
fn swallow(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    vec![Beat::new(1, r.range(2.0, 4.0)), Beat::new(2, 1.5).does(Does::Gives(0, 1))]
}
const PORTS: &[Port] = &[Port { at: [0.0, 40.0, -20.0], way: [0.0, 0.0, 1.0] }, Port { at: [0.0, 30.0, 4.0], way: [0.0, -1.0, 0.0] }];
fn lies(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    let at = if hand == 0 && c.beat.what != IDLE { Vec3::from(PORTS[0].at).lerp(Vec3::from(PORTS[1].at), if c.beat.what == 2 { ease(c.k) } else { 0.0 }) } else { Vec3::new(hand as f32 * 12.0 - 18.0, 38.0, -17.0) };
    Some(Grip::new(place(at, Quat::IDENTITY)))
}

pub static RIGS: [Rig; 2] = [
    Rig { kind: p::WAIT_MARK, draw: mark, calls: "the mark", says: "Two soles, cast into the floor. One stands in them until it is one's turn.", ways: &[], pose: |_, _| {}, hold: stands, fx: no_fx, feels: unfelt, heard: unheard, hum: None, places: 1, ports: &[], solid: &[] },
    Rig { kind: p::HATCH, draw: hatch, calls: "the hatch", says: "Heads, arms, legs. One at a time.", ways: &[Way { calls: "swallow", says: "It takes them off the lip, and shuts.", plan: swallow }], pose: |_, _| {}, hold: lies, fx: no_fx, feels: |b| if b.what == 2 { Touch::Carried } else { Touch::Looked }, heard: unheard, hum: None, places: 4, ports: PORTS, solid: &[] },
];
#[allow(unused)]
fn unused(_: Seat) {}
