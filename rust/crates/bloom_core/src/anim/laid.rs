//! Where somebody is drawn who is only a head, or a head on a trunk.
//!
//! Everybody else is drawn from the ground up: the screen is told where their feet are, and the rest of them follows from that.
//! A head has no feet. What is known of it is how it lies (`Live::lie`: the end of its neck, and which way that points), in the
//! gutter, on a cheek, in the collar of a lamp, between somebody's hands; and the rest of the doll has to be wherever that puts it.
//!
//! What it does by itself goes on all the while. It leans to whom it is looking at, it nods, and when it is beside itself it
//! rocks. So it is not the head as it is this moment that is held to its place, but the head as it would be if it kept still:
//! on the end of its neck it turns about that, as far as its jaw lets it, and on its cheek it rocks on whatever edge is under it.
//!
//! The space of a head has the end of its neck at nought and the crown above it, metres; it looks to -z (`world::berths::seat_at`
//! gives the places there are for one in the same way).

use super::gait::{lowest, middle};
use super::servo::Make;
use super::*;
use glam::Affine3A;

/// Upright enough to stand on the end of its neck. (`gait` draws the same line.)
const STANDS: f32 = 0.96;

/// Where the end of the neck is of somebody who has a trunk under it, over their own feet when they stand straight: texels.
fn neck(s: &Shape) -> Vec3 {
    Vec3::Y * (s.chin - 0.55 * s.head_h / 12.6)
}
fn turn_of(m: &Affine3A) -> Quat {
    Quat::from_mat3a(&m.matrix3).normalize()
}
/// From texels to metres, for whatever only turns and moves.
fn metres(m: Affine3A) -> Affine3A {
    Affine3A { translation: m.translation / 32.0, ..m }
}

/// Somebody who has been through a press has no chin to tell the ground by: the box they are is said from the middle of its underside (`form::Figure::shape`).
/// Whoever that is: how their own space lies in that of the box. In front of a cube there is a face, and on a slab it looks up.
fn boxed(a: &Animator) -> Option<Quat> {
    let s = &a.shape;
    (s.chin <= 0.0 && !a.has_trunk()).then(|| if s.head_h < 0.4 * s.head_d { Quat::from_rotation_x(std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY })
}

/// From somebody's own space (where their feet are, or would be) to the world, metres, so that their head lies as `lie` has it.
/// `yaw` is which way the animator has been told that they face.
pub fn node(a: &Animator, lie: &Affine3A, yaw: f32) -> Affine3A {
    let (s, q) = (&a.shape, Quat::from_rotation_y(yaw));
    if a.gripped {
        return *lie * metres(a.by_the_neck()).inverse();
    }
    if a.has_trunk() {
        // the trunk lies as it was put, and the head on it goes on turning: so it is the hips that are held to their place
        let hips = a.frames.0[B::Pelvis.i()] * Affine3A::from_translation(neck(s) - a.rest.at(B::Pelvis));
        return *lie * metres(hips).inverse();
    }
    if let Some(face) = boxed(a) {
        // (whatever the head in it would do, it is the box that lies there: it does not lean to anybody, or nod. All that is left are the eyes)
        let held = a.frames.0[B::Head.i()] * Affine3A::from_translation(-a.rest.at(B::Head));
        return *lie * Affine3A::from_quat(face) * metres(held).inverse();
    }
    let turn = turn_of(lie);
    if (turn * Vec3::Y).y > STANDS {
        let end = a.frames.0[B::Head.i()].transform_point3(-a.rest.at(B::Head));
        // (and where that would take a corner of its jaw through whatever it stands on, it comes up on that corner)
        let (r, w, d, jaw) = (q * a.frames.rot(B::Head), s.head_w * 0.5, s.head_d * 0.5, 0.55 * s.head_h / 12.6);
        let low = [(-w, -d), (w, -d), (-w, d), (w, d)].into_iter().map(|(x, z)| (r * Vec3::new(x, jaw, z)).y).fold(0.0, f32::min);
        return Affine3A::from_rotation_translation(q, Vec3::from(lie.translation) - q * end / 32.0 - Vec3::Y * low / 32.0);
    }
    let mid = middle(s);
    let low = lowest(s, q.inverse() * turn);
    Affine3A::from_rotation_translation(q, lie.transform_point3(mid / 32.0) - q * Vec3::new(0.0, -low, mid.z) / 32.0)
}

/// What the animator has to be told of a body that lies like that: how the head by itself is turned. A head on a trunk is
/// turned with the trunk (`node`), and the animator need not know.
pub fn told(m: &Make, lie: &Affine3A) -> Make {
    if let Some(h) = m.grip {
        // (whoever hangs in a machine hangs by the world's down, whichever way it has turned them)
        return Make { grip: Some(crate::world::rig::Held { down: turn_of(lie).inverse() * Vec3::NEG_Y, ..h }), ..*m };
    }
    if m.only_head() { Make { held: false, turn: Some(turn_of(lie)), ..*m } } else { *m }
}

/// Between one moment and the next, `k` of the way.
pub fn between(a: &Affine3A, b: &Affine3A, k: f32) -> Affine3A {
    let at = Vec3::from(a.translation).lerp(b.translation.into(), k);
    Affine3A::from_rotation_translation(turn_of(a).slerp(turn_of(b), k.clamp(0.0, 1.0)), at)
}

/// Whoever lies askew is upright as far as the animator knows. What they look at, and what pulls at their hair, belong to the
/// world and not to them: so the one is moved to where it is from where they think they are, and the difference between their
/// down and the world's is handed over as a wind. Gives back both, for somebody who is told that they stand at `pos` and face `yaw`.
pub fn askew(node: &Affine3A, pos: Vec3, yaw: f32, gaze: Vec3, wind: Vec3) -> (Vec3, Vec3) {
    const PULL: Vec3 = Vec3::new(0.0, -9.8, 0.0);
    // (what a metre a second of wind is worth to a lock of hair: `chain`)
    const BLOWS: f32 = 2.2;
    let q = Quat::from_rotation_y(yaw);
    let round = q * turn_of(node).inverse();
    (pos + q * node.inverse().transform_point3(gaze), (round * (PULL + wind * BLOWS) - PULL) / BLOWS)
}

/// The eight corners of somebody's head, the way it lies: metres.
pub fn corners(size: Vec3, lie: &Affine3A) -> [Vec3; 8] {
    std::array::from_fn(|i| lie.transform_point3(Vec3::new(if i & 1 == 0 { -0.5 } else { 0.5 }, if i & 2 == 0 { 0.0 } else { 1.0 }, if i & 4 == 0 { -0.5 } else { 0.5 }) * size))
}
/// Across, from the end of the neck to the crown, and from front to back, metres.
pub fn size(s: &Shape) -> Vec3 {
    Vec3::new(s.head_w, s.head_h + 0.55 * s.head_h / 12.6, s.head_d) / 32.0
}

#[cfg(test)]
mod tests {
    use super::super::gait::tests::{drive, sorts, whole, FLAT};
    use super::*;
    use crate::droid::Seat;

    /// Every way there is for a head to have come to lie: on its neck, on either cheek, on its face, on its crown and on the back
    /// of it, and thrown in a corner.
    fn ways() -> Vec<Affine3A> {
        let e = |x: f32, y: f32, z: f32| Quat::from_euler(glam::EulerRot::YXZ, y.to_radians(), x.to_radians(), z.to_radians());
        [e(0.0, 0.0, 0.0), e(0.0, 130.0, 0.0), e(0.0, 20.0, 88.0), e(0.0, -70.0, -90.0), e(-90.0, 10.0, 0.0), e(90.0, 0.0, 0.0), e(180.0, 40.0, 0.0), e(-14.0, 12.0, 60.0), e(35.0, 200.0, 25.0)]
            .into_iter()
            .map(|q| Affine3A::from_rotation_translation(q, Vec3::new(12.0, 65.3, -7.0)))
            .collect()
    }
    /// How somebody's head lies in the world, as it is drawn.
    fn drawn(a: &Animator, node: &Affine3A) -> Affine3A {
        let end = if a.has_trunk() { neck(&a.shape) } else { Vec3::ZERO };
        *node * metres(a.frames.0[B::Head.i()] * Affine3A::from_translation(end - a.rest.at(B::Head)))
    }

    /// However it lies, that is how it is drawn: to the finger's breadth, whichever way it is said to face, whatever head it is.
    #[test]
    fn a_head_is_where_it_was_put() {
        let mut n = 0;
        for (what, mut a, m) in sorts() {
            if !m.only_head() {
                continue;
            }
            for (k, lie) in ways().iter().enumerate() {
                for yaw in [0.0f32, 2.1, -1.2] {
                    let m = told(&m, lie);
                    let mut d = drive(&FLAT, &m, Stance::Stand);
                    (d.pos, d.yaw) = (Vec3::new(12.0, 65.0, -7.0), yaw);
                    // (it looks straight ahead, so that there is nothing to lean to)
                    d.gaze = Some(d.pos + Vec3::Y * 0.2 + turn_of(lie) * Vec3::NEG_Z * 4.0);
                    for _ in 0..40 {
                        a.update(1.0 / 60.0, &d);
                    }
                    let at = drawn(&a, &node(&a, lie, yaw));
                    let (off, round) = ((at.translation - lie.translation).length(), turn_of(&at).angle_between(turn_of(lie)).to_degrees());
                    assert!(off < 0.03 && round < 9.0, "{what}, way {k}, facing {yaw}: {:.1} cm off, turned {round:.1}", off * 100.0);
                    assert!(whole(&a));
                    n += 1;
                }
            }
        }
        assert!(n > 80, "{n}");
    }

    /// It is beside itself, and rocks: on the end of its neck, which goes nowhere but up a little when a corner of the jaw comes down, and on
    /// its cheek without going into the ground.
    #[test]
    fn it_rocks_and_stays_where_it_is() {
        for (what, mut a, m) in sorts() {
            if !m.only_head() {
                continue;
            }
            for (k, lie) in ways().iter().enumerate() {
                let m = told(&m, lie);
                let low = |a: &Animator, at: &Affine3A| { let s = size(&a.shape); corners(s, at).iter().map(|p| p.y).fold(f32::MAX, f32::min) };
                let mut d = drive(&FLAT, &m, Stance::Stand);
                (d.pos, d.mood.fear, d.mood.sadness) = (lie.translation.into(), 1.0, 0.6);
                let (mut far, mut aside, mut sunk, mut most) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                for f in 0..180 {
                    d.gaze = Some(d.pos + Vec3::new(1.5, 1.0, -0.5));
                    a.update(1.0 / 60.0, &d);
                    if f < 20 {
                        continue;
                    }
                    let at = drawn(&a, &node(&a, lie, 0.0));
                    let gone = Vec3::from(at.translation - lie.translation);
                    (far, aside) = (far.max(gone.length()), aside.max(gone.x.hypot(gone.z)).max(-gone.y));
                    sunk = sunk.max(low(&a, lie) - low(&a, &at));
                    most = most.max(turn_of(&at).angle_between(turn_of(lie)).to_degrees());
                }
                let stands = (turn_of(lie) * Vec3::Y).y > STANDS;
                assert!(most > 4.0, "{what}, way {k}: it takes it very quietly: {most}");
                assert!(if stands { aside < 0.002 && far < 0.07 } else { far < 0.09 }, "{what}, way {k}: the end of its neck went {:.1} cm, and {:.1} of that aside", far * 100.0, aside * 100.0);
                // (as if it were a box from the end of its neck up: there is a finger's breadth of neck before there is any jaw, and that is as far
                // as a corner of such a box goes down that comes up on its jaw)
                assert!(sunk < if stands { 0.035 } else { 0.05 }, "{what}, way {k}: {:.1} cm into the ground", sunk * 100.0);
            }
        }
    }

    /// A head on a trunk that leans in a corner leans in the corner, and it is the head that looks round and not the corner.
    #[test]
    fn a_trunk_stays_and_the_head_on_it_turns() {
        let mut n = 0;
        for (what, mut a, m) in sorts() {
            let limbs = [Seat::ArmL, Seat::ArmR, Seat::LegL, Seat::LegR].iter().any(|s| m.part(*s).is_some());
            if m.only_head() || limbs || m.go != crate::droid::Go::Not {
                continue;
            }
            n += 1;
            let lie = Affine3A::from_rotation_translation(Quat::from_rotation_z(0.5), Vec3::new(3.0, 65.0, 2.0));
            let mut d = drive(&FLAT, &m, Stance::Stand);
            let mut hips: Option<Vec3> = None;
            for f in 0..240 {
                let at = node(&a, &lie, 0.0);
                let (gaze, wind) = askew(&at, d.pos, 0.0, if f < 120 { Vec3::new(-4.0, 65.0, 0.0) } else { Vec3::new(10.0, 65.0, 0.0) }, Vec3::ZERO);
                (d.gaze, d.wind) = (Some(gaze), wind);
                a.update(1.0 / 60.0, &d);
                if f > 30 {
                    let p = node(&a, &lie, 0.0).transform_point3(a.frames.pos(B::Pelvis) / 32.0);
                    let was = *hips.get_or_insert(p);
                    assert!((p - was).length() < 0.01, "{what}: the trunk swings about");
                }
            }
        }
        assert!(n > 0, "nobody was only a head on a trunk");
    }

    /// Somebody who has been through a press lies as a box does, whichever way up: whatever goes on in there, none of it nods, leans or rocks. All that goes is
    /// the eyes, and they are on whoever stands there: before a cube, and over a slab, for that is where the face of one is.
    #[test]
    fn a_box_does_not_nod() {
        use super::super::gait::tests::one;
        use crate::droid::press::{How, Press, Pressed};
        use crate::droid::{code::Cast, Class, Droid};
        let mut n = 0;
        for (i, c) in Class::ALL.into_iter().enumerate() {
            for how in [How::Cube, How::Slab, How::Crumple] {
                let mut d = Droid::new(c, 0, &mut Rng::new(i as u64));
                let press = Press::of(how, d.mass(), 5);
                let with = d.take(Seat::Torso);
                d.press = Some(Box::new(Pressed { press, with, out: false }));
                let (mut a, m) = one(&d, &Cast::plain(), 5);
                assert!((size(&a.shape) - press.half() * 2.0).with_y(0.0).length() < 1e-4 && a.shape.chin == 0.0);
                // from their own space to that of the box
                let face = if how == How::Slab { Quat::from_rotation_x(std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY };
                for (k, lie) in ways().iter().enumerate() {
                    let look = Vec3::new(0.30, 0.18, -1.0).normalize();
                    let there = lie.transform_point3(face * (look * 3.0));
                    let mut at = Affine3A::IDENTITY;
                    for f in 0..150 {
                        let m = told(&m, lie);
                        let mut q = drive(&FLAT, &m, Stance::Stand);
                        (q.pos, q.yaw) = (Vec3::new(12.0, 65.0, -7.0), 0.4);
                        (q.mood.fear, q.mood.sadness) = (0.9, 0.5);
                        let (gaze, wind) = askew(&at, q.pos, q.yaw, there, Vec3::ZERO);
                        (q.gaze, q.wind) = (Some(gaze), wind);
                        a.update(1.0 / 60.0, &q);
                        at = node(&a, lie, q.yaw);
                        if f < 2 {
                            continue;
                        }
                        let drawn = at * metres(a.frames.skin(&a.rest, B::Head.i()));
                        for p in [Vec3::ZERO, Vec3::new(0.3, 0.4, -0.2), Vec3::new(-0.2, 0.1, 0.3)] {
                            let off = (drawn.transform_point3(p) - lie.transform_point3(face * p)).length();
                            assert!(off < 1e-3, "{c:?} {how:?}, way {k}: {:.2} cm from where it was put", off * 100.0);
                        }
                    }
                    for g in a.face.gaze {
                        assert!((g[0] + look.x / 0.46).abs() < 0.22 && (g[1] - look.y / 0.42).abs() < 0.22, "{c:?} {how:?}, way {k}: whoever stands there is not who they are looking at: {g:?}");
                    }
                    n += 1;
                }
            }
        }
        assert!(n > 100);
    }

    /// What hangs from somebody on their side hangs down, and what they look at is where it is.
    #[test]
    fn down_is_down() {
        for lie in ways() {
            let (gaze, wind) = askew(&lie, Vec3::new(1.0, 2.0, 3.0), 0.7, Vec3::new(5.0, 60.0, 5.0), Vec3::ZERO);
            // (what the animator makes of it, taken back to the world by the node it is drawn with)
            let back = |v: Vec3| turn_of(&lie) * (Quat::from_rotation_y(0.7).inverse() * v);
            let pull = back(Vec3::new(0.0, -9.8, 0.0) + wind * 2.2);
            assert!((pull - Vec3::new(0.0, -9.8, 0.0)).length() < 1e-2, "{pull}");
            let seen = lie.transform_point3(Quat::from_rotation_y(0.7).inverse() * (gaze - Vec3::new(1.0, 2.0, 3.0)));
            assert!((seen - Vec3::new(5.0, 60.0, 5.0)).length() < 1e-2, "{seen}");
        }
    }
}
