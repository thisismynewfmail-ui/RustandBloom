//! (stands in for the real one, only here)
use super::Spec;
use glam::Vec3;
pub fn racks(s: &Spec) -> Vec<Vec3> {
    let n = ((s.long.max(2.3) / 2.3).round() as usize).clamp(1, 8);
    (0..2).flat_map(|t| (0..n).map(move |c| Vec3::new((c as f32 - (n as f32 - 1.0) * 0.5) * 2.3, t as f32 * 2.15, 0.0))).collect()
}
