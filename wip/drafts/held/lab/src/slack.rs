
use bloom_core::{body::skeleton::*, droid::*, rng::Rng};
use glam::Quat;
/// (a copy of what will be in the core)
pub fn slack(l: &Lump) -> Pose {
    let mut pose = Pose::default();
    let mut r = Rng::new(l.limb.seed as u64 ^ 0x1005E);
    let s = l.limb.seat;
    let (q, k, shut) = (s.side(), 1.0f32, 0.0f32);
    if s.arm() {
        let [_, ua, fa, ha, fi, th] = B::arm(q);
        pose.rot[ua.i()] = Quat::from_rotation_z(q * 0.14 * k) * Quat::from_rotation_x(0.10 * k);
        pose.rot[fa.i()] = Quat::from_rotation_x((0.35 + 0.5 * r.f32()) * k + 0.10 * shut);
        pose.rot[ha.i()] = Quat::from_rotation_x((r.f32() - 0.3) * 0.7 * k + 0.32 * shut) * Quat::from_rotation_z(-q * 0.2 * k);
        pose.rot[fi.i()] = Quat::from_rotation_z(-q * (0.5 + 0.7 * r.f32() + 0.95 * shut));
        pose.rot[th.i()] = Quat::from_rotation_z(-q * (0.3 + 0.75 * shut));
    } else if s.leg() {
        let [t, s2, ft, _] = B::leg(q);
        pose.rot[t.i()] = Quat::from_rotation_z(q * 0.08 * k) * Quat::from_rotation_x((0.05 + 0.25 * r.f32()) * k);
        pose.rot[s2.i()] = Quat::from_rotation_x(-(0.15 + 0.55 * r.f32()) * k - 0.16 * shut);
        pose.rot[ft.i()] = Quat::from_rotation_x(-0.45 * r.f32() * k + 0.55 * shut);
    }
    pose
}
