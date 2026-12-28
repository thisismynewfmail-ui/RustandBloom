//! (Only in this copy: what the dolls ask of the copying station, so that all of it need not be compiled.)
use glam::Vec3;
pub fn eye_seat(kind: u8, size: Vec3, q: f32) -> Vec3 {
    let h = size * 0.5;
    match kind {
        0 => Vec3::new(q * 0.001, size.y * 0.02, -h.z + 0.13),
        1 => Vec3::new(q * size.x * 0.20, size.y * 0.10, -h.z + 0.080),
        3 => Vec3::new(q * size.x * 0.20, size.y * 0.02, -h.z + 0.115),
        4 => Vec3::new(q * size.x * 0.24, size.y * 0.02, -h.z + 0.080),
        _ => Vec3::new(q * size.x * 0.20, size.y * 0.03, -h.z + 0.078),
    }
}
pub fn root(i: usize, size: Vec3) -> Vec3 {
    const R: [[f32; 3]; 14] = [
        [0.0, 0.80, 1.0], [-0.72, 0.80, 0.95], [0.72, 0.80, 0.95], [-1.0, 0.78, 0.55], [1.0, 0.78, 0.55], [-1.0, 0.78, 0.05], [1.0, 0.78, 0.05],
        [-1.0, 0.78, -0.40], [1.0, 0.78, -0.40], [-1.0, 0.78, -0.85], [1.0, 0.78, -0.85], [0.62, 1.0, -0.75], [-0.62, 1.0, -0.75], [0.0, 1.05, -0.95],
    ];
    Vec3::from(R[i % 14]) * size * 0.5
}
pub const COATS: usize = crate::doll::PIECES;
