//! A machine and somebody who is in it, and what they have to know of each other: twice in every picture.
//!
//! The machine (`bloom_mill`) says how it holds them ([`Held`]): where their seat is, which of their joints it has and where, how much life is left in the
//! rest. [`Hold::of`] puts that into the words of the animator, in the world. And when they have moved as far as that lets them, the machine asks where
//! their joints have got to, because the tool that is after a shoulder has to go where the shoulder is: [`Animator::body`].
//!
//! Both are measured alike. A joint of a machine (`J`) is a joint of theirs; only the head and the face are places on a head. If somebody is nothing but a
//! head, the rest of them is where it would be if they had it.

use super::gait::Way;
use super::held::{Hold, Pin};
use super::Animator;
use crate::body::build::PersonMesh;
use crate::body::skeleton::B;
use crate::droid::form::Figure;
use bloom_mill::body::{Body, Build, Held, Mask, J, NJ};
use glam::{Affine3A, Quat, Vec3};

/// How high over the joint it turns on the middle of a head is, of all its height. (`bloom_mill::doll` has the same.)
const MIDDLE: f32 = 0.48;

/// What has to be known of somebody besides how they move: how tall they stand when they are whole, metres; and how far before the joint of the head the skin
/// between their eyes is, texels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    pub tall: f32,
    pub front: f32,
}
impl Measure {
    /// Of somebody who has been built out of that.
    pub fn of(p: &PersonMesh, f: &Figure) -> Measure {
        let whole = f.head.is_some() && f.torso.is_some() && (f.limbs[2].is_some() || f.limbs[3].is_some());
        let tall = if whole { p.shape.h } else { f.torso.or(f.head).map_or(p.shape.h, |l| l.shape().h) };
        let head = p.rest.at(B::Head);
        Measure { tall: tall / 32.0, front: head.z - p.face.pos.iter().map(|q| q[2] * 32.0).fold(head.z - 0.12 * 32.0, f32::min) }
    }
}

/// Which bone a place goes with, and how far from its joint that is, in the bone's own directions: texels.
fn place(a: &Animator, j: J, m: &Measure) -> (B, Vec3) {
    let up = Vec3::Y * a.shape.head_h * MIDDLE;
    // (the knuckles go with the wrist: a hand that shuts does not take them anywhere)
    let hand = |w: B, f: B| (w, a.rest.at(f) - a.rest.at(w));
    let on = |b: B| (b, Vec3::ZERO);
    match j {
        J::Seat => on(B::Pelvis),
        J::Chest => on(B::Chest),
        J::Neck => on(B::Neck),
        J::Head => (B::Head, up),
        J::Face => (B::Head, up - Vec3::Z * m.front),
        J::ShoulderL => on(B::UArmL),
        J::ElbowL => on(B::FArmL),
        J::WristL => on(B::HandL),
        J::HandL => hand(B::HandL, B::FingL),
        J::ShoulderR => on(B::UArmR),
        J::ElbowR => on(B::FArmR),
        J::WristR => on(B::HandR),
        J::HandR => hand(B::HandR, B::FingR),
        J::HipL => on(B::ThighL),
        J::KneeL => on(B::ShinL),
        J::AnkleL => on(B::FootL),
        J::HipR => on(B::ThighR),
        J::KneeR => on(B::ShinR),
        J::AnkleR => on(B::FootR),
    }
}

impl Hold {
    /// What a machine says of how it holds somebody, for them. `room`: from where the machine stands to the world, metres.
    pub fn of(h: &Held, room: &Affine3A, a: &Animator, m: &Measure) -> Hold {
        let k = m.tall / 1.65;
        let only_head = !a.has_trunk();
        let world = |p: Vec3| room.transform_point3(p);
        // (a machine that has their seat has a head where it would be if there were something under it)
        let mut up = if only_head && !h.neck { 0.436 * k } else { 0.0 };
        // whoever stands there stands on their own soles, whatever their legs are like
        let own = |b: B| a.rest.at(b).y / 32.0;
        // (but not whoever sits on that floor with their knees drawn up)
        let high = h.floor.is_some_and(|y| h.seat.translation.y - y > 0.45 * k);
        let stands = h.pins.iter().filter(|p| high && matches!(p.0, J::AnkleL | J::AnkleR)).map(|p| p.2).fold(0.0, f32::max);
        let sole = own(B::FootL).max(own(B::FootR)) - 0.081 * k;
        if stands > 0.0 && !only_head {
            up += (own(B::Pelvis) - 0.772 * k) * stands;
        }
        let pins = h.pins.iter().map(|(j, p, w)| {
            let (on, off) = match j { J::HandL => (B::FingL, Vec3::ZERO), J::HandR => (B::FingR, Vec3::ZERO), _ => place(a, *j, m) };
            let p = if h.floor.is_some() && matches!(j, J::AnkleL | J::AnkleR) { *p + Vec3::Y * sole } else { *p };
            Pin { on, off, at: world(p), firm: *w }
        });
        let mut seat = *room * h.seat * Affine3A::from_translation(Vec3::Y * up);
        // whoever goes about on wheels, on brushes or in the air is not laid on their back: they stand where they have been put, and face the way their feet would have gone
        if let Some(y) = h.floor.filter(|_| !only_head && a.way() == Way::Roll) {
            let along = seat.transform_vector3(Vec3::NEG_Y);
            if along.y.abs() < 0.5 {
                let at = Vec3::from(seat.translation).with_y(world(Vec3::Y * y).y + own(B::Pelvis) - a.floats());
                seat = Affine3A::from_rotation_translation(Quat::from_rotation_y((-along.x).atan2(-along.z)), at);
            }
        }
        Hold {
            seat,
            neck: h.neck || only_head,
            pins: pins.collect(),
            fight: h.fight,
            sees: h.sees.map(world),
            fold: h.fold,
            floor: h.floor.map(|y| world(Vec3::Y * y).y),
            fist: h.fist,
            numb: h.numb,
            mask: Mask { gaze: h.mask.gaze.map(world), ..h.mask },
            play: h.play,
            lifts: h.lifts,
            asks: h.asks,
            bent: h.bent,
            palm: h.palm.map(|p| p.map(|(way, much)| (room.transform_vector3(way), much))),
            sits: h.sits,
            elbows: h.elbows,
        }
    }
}

impl Animator {
    /// Where their joints are, as a machine sees them. `node`: from their own space to the world, metres (`Animator::node`, of whoever is held); `has`: what is
    /// still on them (`bloom_mill::body::Part::bit`).
    pub fn body(&self, node: &Affine3A, room: &Affine3A, m: &Measure, has: u8) -> Body {
        let to = room.inverse() * *node;
        let of = |j: J| {
            let (b, off) = place(self, j, m);
            let f = self.frames.0[b.i()] * Affine3A::from_translation(off);
            to * Affine3A { translation: f.translation / 32.0, ..f }
        };
        let mut at = [Affine3A::IDENTITY; NJ];
        if self.has_trunk() {
            for j in J::ALL {
                at[*j as usize] = of(*j);
            }
        } else {
            let f = self.neck_now();
            let neck = to * Affine3A { translation: f.translation / 32.0, ..f };
            let b = Build::of(m.tall);
            for j in J::ALL {
                at[*j as usize] = if matches!(j, J::Head | J::Face) { of(*j) } else { neck * Affine3A::from_translation(b.from(J::Neck, *j)) };
            }
        }
        Body { at, has, tall: m.tall }
    }
}

#[cfg(test)]
mod tests {
    use super::super::gait::tests::{drive, FLAT};
    use super::super::{Stance, Style};
    use super::*;
    use crate::anim::servo::Make;
    use crate::droid::code::Cast;
    use crate::droid::form;
    use crate::droid::{Class, Droid, Seat};
    use crate::rng::Rng;
    use bloom_mill::body::Part;

    fn somebody(class: Class, model: u8, but: &[Seat]) -> (Animator, Make, Measure, PersonMesh) {
        let mut d = Droid::new(class, model, &mut Rng::new(5));
        for s in but { d.take(*s); }
        let f = Figure::of(&d, Cast::plain(), 1.0);
        let p = form::build(&crate::body::build::PersonLook::reference(d.model().build.person(0.0)), &f);
        let m = Measure::of(&p, &f);
        (Animator::new(p.shape.clone(), Style::default(), true, 1), Make::of(&d, &Cast::plain()), m, p)
    }
    fn hang(a: &mut Animator, make: &Make, m: &Measure, h: &Held, room: &Affine3A, secs: f32) -> Body {
        let mut d = drive(&FLAT, make, Stance::Stand);
        d.mood.fear = 0.6;
        for _ in 0..(secs * 60.0) as i32 {
            let q = Hold::of(h, room, a, m);
            a.held_by(Some(q));
            a.update(1.0 / 60.0, &d);
        }
        a.body(&a.node().unwrap(), room, m, 63)
    }

    /// Whoever goes about on wheels, tracks or brushes, or on nothing, stands on a belt on those, and faces the way the feet of anybody else would point; and whoever sits on a tray sits on it, however long
    /// their legs are.
    #[test]
    fn whoever_rolls_stands_on_a_belt() {
        let room = Affine3A::from_rotation_translation(Quat::from_rotation_y(0.8), Vec3::new(20.0, 4.0, 9.0));
        let mut had = 0;
        for model in 0..crate::droid::book::models(Class::Misc).len() as u8 {
            let (mut a, make, m, _) = somebody(Class::Misc, model, &[]);
            if !make.gear.rolls() { continue; }
            had += 1;
            let h = Held { seat: crate::anim::habit::Habit::laid(make.lies(0.2), m.tall / 1.65), floor: Some(0.0), fight: 0.5, ..Default::default() };
            hang(&mut a, &make, &m, &h, &room, 1.5);
            let node = room.inverse() * a.node().unwrap();
            let (up, ahead) = (node.transform_vector3(Vec3::Y), node.transform_vector3(Vec3::NEG_Z));
            assert!(up.y > 0.98 && ahead.z < -0.98, "{}: up {up:.2}, ahead {ahead:.2}", make.model);
            let high = node.translation.y + a.floats();
            assert!(high.abs() < 0.03, "{}: what it stands on is {high:.2} m over the belt", make.model);
        }
        assert!(had > 6, "{had}");
    }

    /// What a machine has hold of is where the machine has it, in the machine's own room, whichever way that stands in the world.
    #[test]
    fn a_machine_and_whoever_is_in_it_mean_the_same() {
        let room = Affine3A::from_rotation_translation(glam::Quat::from_rotation_y(2.1), Vec3::new(140.0, 31.0, -77.0));
        for class in [Class::Nandroid, Class::Fembot, Class::Basic] {
            let (mut a, make, m, _) = somebody(class, 0, &[]);
            let k = m.tall / 1.65;
            let seat = Affine3A::from_rotation_translation(glam::Quat::from_rotation_y(0.4), Vec3::new(0.1, 1.3, -0.2));
            let at = |x: f32, y: f32, z: f32| seat.transform_point3(Vec3::new(x, y, z) * k);
            let pins = vec![(J::WristL, at(-0.30, 0.66, -0.05), 1.0), (J::HandR, at(0.36, 0.56, -0.15), 1.0), (J::AnkleL, at(-0.14, -0.58, 0.02), 1.0), (J::KneeR, at(0.12, -0.17, -0.32), 1.0)];
            let b = hang(&mut a, &make, &m, &Held { seat, pins: pins.clone(), fight: 0.8, ..Default::default() }, &room, 2.0);
            for (j, p, _) in pins {
                assert!((b.pos(j) - p).length() < 0.03, "{class:?}: {j:?} is {:.1} cm off", (b.pos(j) - p).length() * 100.0);
            }
            let gone = (b.pos(J::Seat) - Vec3::from(seat.translation)).length();
            assert!(gone < 0.06, "{class:?}: the seat has given {:.1} cm", gone * 100.0);
            // x to their right, y up along them, z behind them; the face before the head
            let (x, ahead) = (b.at(J::Seat).transform_vector3(Vec3::X), b.pos(J::Face) - b.pos(J::Head));
            assert!(x.dot(seat.transform_vector3(Vec3::X)) > 0.9 && (0.08..0.30).contains(&ahead.length()), "{x} {ahead}");
            assert!(b.pos(J::ShoulderL).distance(b.pos(J::ShoulderR)) > 0.2 && b.has(Part::LegL));
        }
    }

    /// The end of a neck is in the cup, and the machine finds a face in front of it.
    #[test]
    fn of_a_head_the_rest_is_where_it_would_be() {
        let room = Affine3A::from_translation(Vec3::new(3.0, 60.0, 1.0));
        let (mut a, make, m, _) = somebody(Class::Nandroid, 0, &[Seat::Torso]);
        let cup = Affine3A::from_translation(Vec3::new(0.0, 1.1, 0.3));
        let b = hang(&mut a, &make, &m, &Held { seat: cup, neck: true, fight: 0.3, ..Default::default() }, &room, 1.0);
        assert!((b.pos(J::Neck) - Vec3::new(0.0, 1.1, 0.3)).length() < 0.002, "{}", b.pos(J::Neck));
        assert!(b.pos(J::Head).y > 1.2 && b.pos(J::Face).z < 0.2 && b.pos(J::Seat).y < 0.8);
        // by the seat, as if there were something under it
        let b = hang(&mut a, &make, &m, &Held { seat: cup, fight: 0.3, ..Default::default() }, &room, 1.0);
        assert!((b.pos(J::Neck).y - 1.1 - 0.436 * m.tall / 1.65).abs() < 0.01, "{}", b.pos(J::Neck));
    }

    /// Folded up they take no more room than the machine that folds them has reckoned with, and look the same way out of it: whatever presses them goes by that.
    #[test]
    fn folded_no_larger_than_the_press_takes_them_for() {
        let room = Affine3A::from_translation(Vec3::new(3.0, 60.0, 1.0));
        for class in [Class::Nandroid, Class::Fembot, Class::Basic] {
            let (mut a, make, m, _) = somebody(class, 0, &[]);
            let mut b = Build::of(m.tall);
            for j in J::ALL {
                let (on, off) = place(&a, *j, &m);
                b.at[*j as usize] = (a.rest.at(on) + off) / 32.0;
            }
            let seat = Affine3A::from_translation(Vec3::new(0.3, 0.9, 0.1));
            let is = hang(&mut a, &make, &m, &Held { seat, fight: 0.6, fold: 1.0, ..Default::default() }, &room, 1.0);
            let want = bloom_mill::squash::folded(&b, 63, seat);
            let size = |b: &Body| J::ALL.iter().fold((Vec3::MAX, Vec3::MIN), |v, j| (v.0.min(b.pos(*j)), v.1.max(b.pos(*j))));
            let ((lo, hi), (least, most)) = (size(&is), size(&want));
            assert!((lo - least).min_element() > -0.07 && (hi - most).max_element() < 0.07, "{class:?}: {lo:.2} .. {hi:.2} and not {least:.2} .. {most:.2}");
            for j in J::ALL {
                assert!((is.pos(*j) - want.pos(*j)).length() < 0.16, "{class:?}: {j:?} is at {:.2} and not at {:.2}", is.pos(*j), want.pos(*j));
            }
            let looks = |b: &Body| (b.pos(J::Face) - b.pos(J::Head)).normalize();
            assert!(looks(&is).dot(looks(&want)) > 0.97, "{class:?}");
        }
    }

    /// Whoever is stood on a floor stands on it with flat soles, whatever their legs are like.
    #[test]
    fn whoever_stands_stands_on_their_soles() {
        let room = Affine3A::from_translation(Vec3::new(3.0, 60.0, 1.0));
        for (class, model) in [(Class::Nandroid, 0), (Class::Nandroid, 5), (Class::Fembot, 2), (Class::Basic, 0), (Class::Basic, 7), (Class::Labor, 0)] {
            let (mut a, make, m, p) = somebody(class, model, &[]);
            let k = m.tall / 1.65;
            let floor = 0.4;
            let feet = [(J::AnkleL, -0.106), (J::AnkleR, 0.106)].map(|(j, x)| (j, Vec3::new(x * k, floor + 0.081 * k, 0.0), 1.0));
            let h = Held { seat: Affine3A::from_translation(Vec3::Y * (floor + 0.766 * k)), pins: feet.to_vec(), fight: 0.3, floor: Some(floor), ..Default::default() };
            hang(&mut a, &make, &m, &h, &room, 1.5);
            let node = room.inverse() * a.node().unwrap();
            let low = |f: B| {
                let x = a.frames.skin(&a.rest, f.i());
                let x = node * Affine3A { translation: x.translation / 32.0, ..x };
                let v: Vec<f32> = (0..p.body.pos.len()).filter(|i| p.body.bone[*i][0] as usize == f.i() && p.body.wgt[*i][0] > 0.99).map(|i| x.transform_point3(p.body.pos[i].into()).y).collect();
                v.into_iter().fold(f32::MAX, f32::min)
            };
            for f in [B::FootL, B::FootR] {
                let y = low(f);
                assert!((y - floor).abs() < 0.035 * k, "{class:?} {model}: the sole of {f:?} is {:.1} cm over the floor", (y - floor) * 100.0);
                let up = node.transform_vector3(a.frames.rot(f) * Vec3::Y);
                assert!(up.y > 0.985, "{class:?} {model}: {f:?} is askew: {up}");
            }
        }
    }
}
