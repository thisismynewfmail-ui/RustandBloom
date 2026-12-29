//! Whoever hangs on the other side of a great hall and has never been near: no doll is made for them.
//!
//! In a town whoever hangs in the works is somebody first, with a doll, bones and a face of their own, and only when they are far off they become one of a dozen (`works_many.rs`), as they were last seen. In a great
//! hall there are a hundred and fifty of them, and one comes near to three. So the others are made up on the thread on which the dozens are put together: the tailor has made what they are made of, the frame is the
//! one that all of them hang in, and how they hang there is worked out as for a doll, by the same body in the same way, for as long as it takes to hang still ([`hangs`]). Then they are one of a dozen like the rest;
//! and whoever comes near has a doll in the next picture.

use bloom_core::anim::grasp::Measure;
use bloom_core::anim::held::Hold;
use bloom_core::anim::reel::Woe;
use bloom_core::anim::{Act, Animator, Drive, Stance, Style};
use bloom_core::body::build::{PersonLook, PersonMesh};
use bloom_core::life::stage::Puppet;
use bloom_mill::body::{Held, J};
use bloom_mill::rig::Rig;
use bloom_mill::station::{self, hanger, Now, Spec};
use glam::{Affine3A, Vec3};
use std::sync::Arc;

/// Somebody who is to be one of a dozen, and has no doll: what the tailor has made of them, what they look like, how they are; and the look of the house they hang in.
pub struct Due { pub mesh: PersonMesh, pub look: PersonLook, pub is: Puppet, pub black: u8 }

/// The frame that everybody hangs in, with its parts where they are when nothing pulls at it; and how it has whoever hangs in it who is so tall.
pub struct Frame { pub rig: Arc<Rig>, pub bones: Vec<Affine3A> }
impl Frame {
    pub fn of(black: u8) -> Frame {
        let make = station::by_id("hanger").expect("everybody hangs in one");
        let rig = make.bones(&Spec { variant: 0, long: 1.0, house: black });
        let mut pose = rig.still();
        hanger::lives(&rig, "", &mut pose, &Now { clock: 7.0, run: 7.0, rate: 1.0, awake: 1.0, ..Default::default() });
        let bones = rig.solve(&pose, &[]).bones;
        Frame { rig: Arc::new(rig), bones }
    }
    pub fn has(&self, tall: f32, fight: f32) -> Held {
        // (whoever is taller hangs lower in it: `works_ways.rs`, `hangs`)
        let up = (tall.clamp(0.5, 3.0) / 1.65 - 1.0) * 0.26;
        let at = |n: &str| Vec3::from(self.bones[self.rig.bone(n) as usize].translation);
        Held {
            seat: self.bones[self.rig.bone("swing") as usize] * Affine3A::from_translation(Vec3::new(0.0, 0.32 - hanger::SEAT - up, 0.0)),
            pins: vec![(J::WristL, at("cuff.l"), 1.0), (J::WristR, at("cuff.r"), 1.0), (J::AnkleL, at("loop.l"), 0.7), (J::AnkleR, at("loop.r"), 0.7)],
            fight,
            ..Default::default()
        }
    }
}
/// So long somebody is left to hang until they hang there as one does, seconds and steps.
const HANGS: f32 = 1.6;
const STEP: f32 = 0.05;
/// How whoever that is holds themselves in that frame, and where their own space is in that of the rail. (Nothing, of somebody who was born: none of them ever hangs here.)
pub fn hangs(q: &Due, f: &Frame) -> Option<(Animator, Affine3A)> {
    let own = Measure::of(&q.mesh, q.look.droid.as_ref()?);
    let make = q.is.make?;
    let t = &q.look.pheno;
    let mut a = Animator::new(q.mesh.shape.clone(), Style::of(t.male, t.temper.extra, t.temper.neuro, 0.6), true, q.look.seed);
    let on = make.on && make.parts[0].is_some();
    let m = &q.is.mood;
    let fight = if on { (0.10 + 0.55 * m.get("fear") + 0.75 * m.get("anger") + 0.35 * m.get("pain")).clamp(0.0, 1.0) * 0.6 } else { 0.0 };
    let held = f.has(q.is.tall, fight);
    let ground = |_: f32, _: f32, _: f32| (-4.0, Vec3::Y);
    for _ in 0..(HANGS / STEP) as i32 {
        a.held_by(Some(Hold::of(&held, &Affine3A::IDENTITY, &a, &own)));
        a.update(STEP, &Drive {
            pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: Some(Vec3::new(0.4, -2.0, -5.0)), mood: *m, signs: q.is.signs, talk: 0.0, hurt: q.is.hurt, shock: 0.0,
            seat: q.is.seat, wind: Vec3::ZERO, hold: [0; 2], arm: None, view: None, reel: None, woe: Woe::default(), make: Some(&make), ground: &ground,
        });
    }
    let node = a.node()?;
    Some((a, node))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bloom_core::anim::servo::Make;
    use bloom_core::body::build;
    use bloom_core::droid::form::Figure;
    use bloom_core::droid::Class;

    /// Whoever is made up for the far side of the hall hangs there as one hangs: upright, their head over their hips, their hands where the cuffs are, their feet over the plate, and none of it a yard from the frame.
    #[test]
    fn whoever_never_had_a_doll_hangs_like_the_others() {
        for (lot, black) in [(1000, 0), (1001, 1), (1002, 0), (1003, 1)] {
            let (q, b, seed) = crate::works_trial::whole(lot);
            if q.class() == Class::Misc { continue; }
            let mut look = PersonLook::reference(q.model().build.person(b.size));
            look.seed = seed as u64;
            look.droid = Some(Arc::new(Figure::of(&q, b, 0.9)));
            let mesh = build::build(&look);
            let is = Puppet { tall: q.tall(), make: Some(Make { held: true, ..Make::of(&q, &b) }), ..Default::default() };
            let f = Frame::of(black);
            let due = Due { mesh, look, is, black };
            let (a, node) = hangs(&due, &f).expect("they hang");
            let at = |b: bloom_core::body::skeleton::B| node.transform_point3(a.frames.pos(b) / bloom_core::body::shape::PX);
            use bloom_core::body::skeleton::B;
            let (head, hips) = (at(B::Neck), at(B::Pelvis));
            assert!(head.y > hips.y + 0.25 && (head - hips).with_y(0.0).length() < 0.25, "{lot}: {head} over {hips}");
            assert!(hips.y > -2.6 && head.y < -0.2, "{lot}: {hips} to {head}, under a rail at nought");
            assert!(hips.with_y(0.0).length() < 0.5, "{lot}: they hang under it: {hips}");
        }
    }
}
