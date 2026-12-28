//! NOT YET: somebody will build a machine here.

use crate::world::goods::M;
use crate::world::props::{p, Look};
use crate::world::rig::*;

pub fn frame(m: &mut M, _: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 132.0, 104.0, 84.0, "steel_dark");
}

pub static RIGS: [Rig; 1] = [Rig { kind: p::SPLICER, draw: frame, calls: "the splice", says: "", ways: &[], pose: |_, _| {}, hold: no_hold, fx: no_fx, feels: unfelt, heard: unheard, hum: None, places: 0, ports: &[], solid: &[] }];
