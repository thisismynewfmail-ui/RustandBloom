//! What comes out of a nest (`life/fast.rs`, `civ/own/nest.rs`): metal that has been grown and not cast, and light where there ought to be a joint.
//! Some of it is only the foot of something: what stands over it is a machine (`bloom_mill`), and is drawn by whoever draws those.

use super::*;

/// How many marks there are round the dial of a plate.
const MARKS: usize = 12;

/// A plate, a hand high, that somebody can be kept over in the air (`life/stand.rs`): four studs that the field comes out of, and a ring one turns.
pub fn display_stand(m: &mut M, s: &Look, _: f32) {
    let lit = hx(0x5CF0C8);
    m.drum(0.0, 0.0, 0.0, 21.0, 1.8, "steel_dark", "steel_dark", W);
    m.drum(0.0, 1.8, 0.0, 18.6, 1.5, "obsidian", "steel_dark", W);
    // the ring that turns, and what is written on it
    for i in 0..MARKS {
        let a = i as f32 / MARKS as f32 * std::f32::consts::TAU;
        let long = if i % 3 == 0 { 3.0 } else { 1.7 };
        m.r(a.cos() * 16.2, 3.55, a.sin() * 16.2, long, 0.5, 0.9, [0.0, -a.to_degrees(), 0.0], "steel", W);
        m.glow(a.cos() * 19.6, 1.9, a.sin() * 19.6, 0.9, 0.35, 0.9, "crystal", if i % 3 == 0 { lit } else { hx(0x2A7A68) });
    }
    // where it comes from
    m.drum(0.0, 3.3, 0.0, 9.0, 0.7, "gold", "steel_dark", W);
    m.drum(0.0, 4.0, 0.0, 6.4, 0.4, "obsidian", "gold", W);
    m.glow(0.0, 4.4, 0.0, 5.0, 0.25, 5.0, "crystal", lit);
    // four studs, like the feet of something that has been turned over
    for i in 0..4 {
        let a = (45.0 + 90.0 * i as f32).to_radians();
        let (x, z) = (a.cos() * 13.0, a.sin() * 13.0);
        m.r(x, 3.9, z, 4.4, 1.3, 2.6, [0.0, -a.to_degrees(), 0.0], "bio_bone", W);
        m.r(x * 1.16, 3.2, z * 1.16, 3.0, 1.8, 1.6, [0.0, -a.to_degrees(), 0.0], "bio_bone", W);
    }
    // the little window on the side that has the number of it
    m.b(0.0, 0.5, -20.6, 7.0, 1.0, 1.0, "steel");
    let _ = s;
}
