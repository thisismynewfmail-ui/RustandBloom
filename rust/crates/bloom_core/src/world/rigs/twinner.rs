//! NOT YET: somebody will build a machine here.

use crate::world::goods::M;
use crate::world::props::{p, Look};
use crate::world::rig::*;

pub fn frame(m: &mut M, _: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 150.0, 112.0, 90.0, "steel_dark");
}

pub static RIGS: [Rig; 1] = [Rig { kind: p::TWINNER, draw: frame, calls: "the twinner", says: "", ways: &[], pose: |_, _| {}, hold: no_hold, fx: no_fx, feels: unfelt, heard: unheard, hum: None, places: 0, ports: &[], solid: &[] }];
