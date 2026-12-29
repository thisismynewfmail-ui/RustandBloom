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
pub(super) fn neck(s: &Shape) -> Vec3 {
    Vec3::Y * (s.chin - s.stub())
}
fn turn_of(m: &Affine3A) -> Quat {
    Quat::from_mat3a(&m.matrix3).normalize()
}
/// From texels to metres, for whatever only turns and moves.
fn metres(m: Affine3A) -> Affine3A {
    Affine3A { translation: m.translation / 32.0, ..m }
}

/// From somebody's own space (where their feet are, or would be) to the world, metres, so that their head lies as `lie` has it.
/// `yaw` is which way the animator has been told that they face.
pub fn node(a: &Animator, lie: &Affine3A, yaw: f32) -> Affine3A {
    let (s, q) = (&a.shape, Quat::from_rotation_y(yaw));
    if a.has_trunk() {
        // the trunk lies as it was put, and the head on it goes on turning: so it is the hips that are held to their place
        let hips = a.frames.0[B::Pelvis.i()] * Affine3A::from_translation(neck(s) - a.rest.at(B::Pelvis));
        return *lie * metres(hips).inverse();
    }
    let turn = turn_of(lie);
    if (turn * Vec3::Y).y > STANDS {
        let end = a.frames.0[B::Head.i()].transform_point3(-a.rest.at(B::Head));
        // (and where that would take a corner of its jaw through whatever it stands on, it comes up on that corner)
        let (r, w, d, jaw) = (q * a.frames.rot(B::Head), s.head_w * 0.5, s.head_d * 0.5, s.stub());
        let low = [(-w, -d), (w, -d), (-w, d), (w, d)].into_iter().map(|(x, z)| (r * Vec3::new(x, jaw, z)).y).fold(0.0, f32::min);
        return Affine3A::from_rotation_translation(q, Vec3::from(lie.translation) - q * end / 32.0 - Vec3::Y * low / 32.0);
    }
    let mid = middle(s);
    let low = lowest(s, q.inverse() * turn);
    Affine3A::from_rotation_translation(q, lie.transform_point3(mid / 32.0) - q * Vec3::new(0.0, -low, mid.z) / 32.0)
}

/// The same for a head that something has hold of by the neck, and moves about: it goes as its neck goes, however that is turned, and what it does on it by itself it does there. (The
/// animator is told that it is held, and not that it lies askew.) Somebody with a trunk under them lies as they do anywhere.
pub fn in_collar(a: &Animator, lie: &Affine3A, yaw: f32) -> Affine3A {
    if a.has_trunk() {
        return node(a, lie, yaw);
    }
    let end = a.frames.0[B::Head.i()].transform_point3(-a.rest.at(B::Head)) / 32.0;
    let q = turn_of(lie);
    Affine3A::from_rotation_translation(q, Vec3::from(lie.translation) - q * end)
}
/// And where the end of the neck of such a head is that is drawn there.
pub fn end_of(a: &Animator, node: &Affine3A) -> Affine3A {
    *node * Affine3A::from_translation(a.frames.0[B::Head.i()].transform_point3(-a.rest.at(B::Head)) / 32.0)
}

/// What the animator has to be told of a body that lies like that: how the head by itself is turned. A head on a trunk is
/// turned with the trunk (`node`), and the animator need not know.
pub fn told(m: &Make, lie: &Affine3A) -> Make {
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
    Vec3::new(s.head_w, if s.block.is_some() { s.h } else { s.head_h + s.stub() }, s.head_d) / 32.0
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

    /// Something has it by the neck, and tips it forward, or lifts its chin: the end of its neck is where that has it, to the hair, whatever it is doing on it meanwhile; and it is
    /// known afterwards where that was.
    #[test]
    fn a_collar_has_it_by_the_neck() {
        let mut n = 0;
        for (what, mut a, m) in sorts() {
            if !m.only_head() {
                continue;
            }
            for deg in [0.0f32, 12.0, -25.0, 40.0] {
                let lie = Affine3A::from_rotation_translation(Quat::from_euler(glam::EulerRot::YXZ, 0.7, deg.to_radians(), 0.1), Vec3::new(12.0, 65.3, -7.0));
                let m = Make { held: true, turn: None, ..m };
                let mut d = drive(&FLAT, &m, Stance::Stand);
                (d.pos, d.yaw) = (Vec3::new(12.0, 65.0, -7.0), 0.7);
                d.gaze = Some(d.pos + Vec3::new(1.5, 0.6, -3.0));
                for _ in 0..40 {
                    a.update(0.05, &d);
                }
                let node = in_collar(&a, &lie, 0.7);
                let end = end_of(&a, &node);
                assert!((Vec3::from(end.translation) - Vec3::from(lie.translation)).length() < 1e-3, "{what}: {} and not {}", end.translation, lie.translation);
                assert!((turn_of(&node) * Vec3::Y).dot(turn_of(&lie) * Vec3::Y) > 0.9999);
                n += 1;
            }
        }
        assert!(n >= 8, "{n}");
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
                    // (it looks straight ahead, so that there is nothing to lean to; and has nothing of its own to do)
                    d.gaze = Some(d.pos + Vec3::Y * 0.2 + turn_of(lie) * Vec3::NEG_Z * 4.0);
                    for _ in 0..40 {
                        a.leaves_it(9.0);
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

    /// Whoever has been pressed lies as they were put: they do not lean to what they look at, and when they are beside themselves there is no more to be seen
    /// of it than a shiver. (`droid::pressed`)
    #[test]
    fn a_block_does_not_lean() {
        use crate::droid::{code::Cast, form::Figure, pressed::How, Class, Droid};
        for (c, how) in [(Class::Basic, How::Cube), (Class::Labor, How::Cube), (Class::Fembot, How::Plate), (Class::Nandroid, How::Slag)] {
            let mut r = crate::rng::Rng::new(7);
            let mut d = Droid::new(c, 0, &mut r);
            assert!(d.press(how, Vec3::ZERO, 0.4, 9, 1.0, 0) && !d.press(how, Vec3::ZERO, 0.4, 9, 1.0, 0));
            let size = glam::Vec3::from(d.pressed.as_ref().expect("just now").size);
            let mut a = Animator::new(Figure::of(&d, Cast::plain(), 1.0).shape(), Style::of(false, 0.5, 0.4, 0.6), true, 3);
            let m = Make::of(&d, &Cast::plain());
            assert!((super::size(&a.shape) - size).abs().max_element() < 1e-3);
            for lie in ways() {
                let m = told(&m, &lie);
                let mut d = drive(&FLAT, &m, Stance::Stand);
                (d.pos, d.mood.fear, d.mood.sadness) = (lie.translation.into(), 1.0, 0.6);
                let mut most = 0.0f32;
                for f in 0..120 {
                    d.gaze = Some(d.pos + Vec3::new(1.5, 1.0, -0.5));
                    a.update(1.0 / 60.0, &d);
                    if f < 20 { continue; }
                    let at = drawn(&a, &node(&a, &lie, 0.0));
                    most = most.max(turn_of(&at).angle_between(turn_of(&lie)).to_degrees());
                    assert!((at.translation - lie.translation).length() < 0.02, "{c:?}: {} cm off", (at.translation - lie.translation).length() * 100.0);
                }
                assert!((0.04..1.2).contains(&most), "{c:?}: {most}");
            }
            // (and it looks out in front, somewhere between the ground and its upper edge)
            let eye = a.eye_pos() / 32.0;
            assert!(a.rest.at(B::Head).y > 0.0 && eye.is_finite());
        }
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
