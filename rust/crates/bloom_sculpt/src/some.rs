//! Somebody of the usual sort, for whoever wants to look at a body without asking anybody's genes.

use crate::body::*;
use crate::bones::*;
use glam::Vec3;

/// A grown woman, or a man, so tall.
pub fn somebody(male: bool, tall: f32) -> Body {
    let k = tall / if male { 178.0 } else { 165.0 };
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * k;
    let b = Build {
        tall, k, fem: !male as i32 as f32, masc: male as i32 as f32, grow: 1.0, old: 0.0, soft: 0.1, strong: if male { 0.5 } else { 0.2 },
        chin: if male { 155.0 } else { 142.2 } * k, top: if male { 147.8 } else { 136.6 } * k, neck: if male { 5.0 } else { 3.30 } * k,
        shoulder: if male { 21.8 } else { 16.4 } * k, chest: if male { 15.8 } else { 12.0 } * k, chest_d: if male { 10.6 } else { 8.2 } * k, waist: if male { 12.8 } else { 8.7 } * k, waist_d: if male { 8.6 } else { 6.9 } * k, waist_y: if male { 113.0 } else { 107.0 } * k,
        hip: if male { 15.0 } else { 16.1 } * k, hip_d: if male { 9.0 } else { 8.3 } * k, bust: if male { 0.0 } else { 4.2 } * k, pec: if male { 1.5 } else { 0.0 } * k, belly: 0.0, seat: if male { 1.5 } else { 3.1 } * k,
        arm: 1.0, fore: 1.0, thigh: 1.0, knee: 1.0, calf: 1.0, ankle: 1.0, hand: if male { 1.10 } else { 1.0 }, foot: if male { 1.10 } else { 1.0 },
    };
    let j = if male {
        Joints { pelvis: v(0.0, 97.5, 0.0), spine: v(0.0, 109.0, 0.0), chest: v(0.0, 122.0, 0.0), neck: v(0.0, 146.0, 1.2), head: v(0.0, 158.5, 0.6), clav: v(3.0, 144.5, 0.0), shoulder: v(17.0, 143.2, 0.0), elbow: v(17.0, 113.4, 0.0), wrist: v(17.0, 88.0, 0.0), knuckle: v(17.0, 79.0, 0.0), thumb: v(17.0, 85.4, -2.5), hip: v(8.3, 93.5, 0.0), knee: v(7.4, 55.4, 0.0), ankle: v(7.2, 8.6, 0.0), ball: v(7.2, 1.5, -12.4) }
    } else {
        Joints { pelvis: v(0.0, 92.0, 0.0), spine: v(0.0, 103.0, 0.0), chest: v(0.0, 114.0, 0.0), neck: v(0.0, 134.6, 1.0), head: v(0.0, 145.6, 0.5), clav: v(2.6, 133.2, 0.0), shoulder: v(12.7, 132.0, 0.0), elbow: v(12.7, 106.0, 0.0), wrist: v(12.7, 83.6, 0.0), knuckle: v(12.7, 75.6, 0.0), thumb: v(12.7, 81.0, -2.2), hip: v(8.0, 88.4, 0.0), knee: v(6.5, 51.6, 0.0), ankle: v(6.1, 8.0, 0.0), ball: v(6.1, 1.5, -10.8) }
    };
    Body::new(b, j, Bones::any())
}
