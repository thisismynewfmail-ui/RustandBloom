//! What has hold of somebody who was born, in so many words: how high their arms are held, how far their feet are apart, how much
//! there is to give in it. What that comes to on this body in particular is worked out here off its own joints, so that one and the
//! same field, frame or collar of light fits whoever is put into it.
//!
//! The simulation says it in a handful of numbers ([`Fastened`]); [`Fastened::hold`] makes a [`Hold`] out of them for the animator
//! (`held.rs`), which does the rest: whoever is in it is not a figure in a window, but pulls at it, looks about, hangs there and
//! listens. Nothing here ever holds anybody's feet further apart than their own shoulders are wide ([`Fastened::sane`]): it is a
//! thing that keeps people, and not a thing that shows them.

use super::held::{Hold, Pin};
use super::ik::{folds, limb};
use super::Animator;
use crate::body::skeleton::B;
use bloom_mill::body::{Ask, Mask};
use glam::{Affine3A, Quat, Vec3};
use serde::{Deserialize, Serialize};

/// What of them is held: a bit each.
pub mod grips {
    pub const WRISTS: u8 = 1;
    pub const ANKLES: u8 = 2;
    pub const NECK: u8 = 4;
    pub const CHEST: u8 = 8;
    pub const ALL: u8 = WRISTS | ANKLES;
}

/// How something has hold of somebody.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fastened {
    pub grips: u8,
    /// how high the arms are held, degrees: 0 they hang down .. 90 straight out to the sides .. 165 up
    pub arms: f32,
    /// and how far ahead of them, degrees
    pub ahead: f32,
    /// how much of the length of an arm is used: 1 it is straight
    pub reach: f32,
    /// how far apart the feet are: 0 side by side .. 1 as far as the shoulders
    pub feet: f32,
    /// the whole of them leans, degrees: ahead, and back below nought
    pub lean: f32,
    /// how much play there is in a cuff, metres
    pub give: f32,
    /// how far they can draw themselves up by it, metres
    pub lifts: f32,
    /// folded up, knees to the chest, 0 .. 1; and seated, 0 .. 1
    pub fold: f32,
    pub sits: f32,
    /// how they lie in it, if they are not upright: a turn about where their soles are
    pub tilt: Quat,
    /// there is something under their feet to stand on
    pub stands: bool,
    /// how much of what is not held still does something about it: 0 hangs like washing .. 1 all they can
    pub fight: f32,
    /// something they are about just now, and it is to be seen
    #[serde(skip)]
    pub asks: Option<Ask>,
    /// whatever has hold of their face
    #[serde(skip)]
    pub mask: Mask,
}
impl Default for Fastened {
    fn default() -> Fastened {
        Fastened { grips: grips::ALL, arms: 62.0, ahead: 4.0, reach: 0.97, feet: 0.45, lean: 0.0, give: 0.05, lifts: 0.03, fold: 0.0, sits: 0.0, tilt: Quat::IDENTITY, stands: false, fight: 0.5, asks: None, mask: Mask::default() }
    }
}

impl Fastened {
    /// The same, with nothing in it that is not to be.
    pub fn sane(mut self) -> Fastened {
        self.arms = self.arms.clamp(0.0, 165.0);
        self.ahead = self.ahead.clamp(-10.0, 80.0);
        self.reach = self.reach.clamp(0.45, 1.0);
        self.feet = self.feet.clamp(0.0, 1.0);
        self.lean = self.lean.clamp(-25.0, 25.0);
        self.give = self.give.clamp(0.0, 0.30);
        self.lifts = self.lifts.clamp(0.0, 0.14);
        (self.fold, self.sits, self.fight) = (self.fold.clamp(0.0, 1.0), self.sits.clamp(0.0, 1.0), self.fight.clamp(0.0, 1.0));
        self
    }

    /// Where their wrists and their ankles are held, left and right, in their own space before they move: texels, the soles at nought.
    pub fn joints(&self, a: &Animator) -> [Option<Vec3>; 4] {
        let f = self.sane();
        let at = |b: B| a.rest.at(b);
        let mut out = [None; 4];
        for i in 0..2 {
            let side = if i == 0 { -1.0 } else { 1.0 };
            if a.has_arm(i) {
                let [_, u, fa, h, ..] = B::arm(side);
                let (l1, l2) = ((at(fa) - at(u)).length(), (at(h) - at(fa)).length());
                let (up, on) = (f.arms.to_radians(), f.ahead.to_radians());
                let way = Vec3::new(side * up.sin(), -up.cos(), 0.0);
                // (ahead of them, the further the less they are held out to the side)
                let way = Vec3::new(way.x * on.cos(), way.y, -(way.x.abs() * on.sin() + 0.25 * on.sin())).normalize_or(Vec3::NEG_Y);
                // (arms that hang keep clear of the hips)
                let clear = side * (3.2 * (1.0 - (f.arms / 26.0).min(1.0)));
                let end = limb(at(u), at(u) + way * (l1 + l2) * f.reach + Vec3::X * clear, Vec3::new(side * 0.5, -0.4, 0.7), at(fa) - at(u), at(h) - at(fa), false).end;
                out[i] = Some(end);
            }
            if a.has_leg(i) {
                let [t, sh, ft, _] = B::leg(side);
                let (l1, l2) = ((at(sh) - at(t)).length(), (at(ft) - at(sh)).length());
                let hip = at(t);
                if f.sits > 0.5 {
                    out[2 + i] = Some(hip + Vec3::new(0.0, -l2, -l1 * 0.98));
                    continue;
                }
                // side by side .. as far as the shoulders, and not a finger further
                let wide = at(B::arm(side)[1]).x.abs();
                let x = side * (at(ft).x.abs() + (wide - at(ft).x.abs()).max(0.0) * f.feet);
                let l = (l1 + l2) * 0.985;
                let dx = (x - hip.x).abs().min(l * 0.3);
                let goal = Vec3::new(hip.x + side * dx * (x - hip.x).signum() * side, hip.y - (l * l - dx * dx).sqrt(), at(ft).z);
                out[2 + i] = Some(folds(hip, goal, Vec3::new(side * 0.1, 0.0, -1.0), at(sh) - at(t), at(ft) - at(sh), true).end);
            }
        }
        out
    }

    /// From their own space, metres, the soles at nought, to the world: `at` is where their soles would be and which way they face.
    /// They lean about their middle.
    fn space(&self, a: &Animator, at: &Affine3A) -> Affine3A {
        let hips = a.rest.at(B::Pelvis) / 32.0;
        *at * Affine3A::from_quat(self.tilt) * Affine3A::from_translation(hips) * Affine3A::from_quat(Quat::from_rotation_x(-self.sane().lean.to_radians())) * Affine3A::from_translation(-hips)
    }

    /// The four places in the world at which it has them, wherever they may have got to themselves: left and right wrist, left and right ankle.
    pub fn cuffs(&self, a: &Animator, at: &Affine3A) -> [Option<Vec3>; 4] {
        let to = self.space(a, at);
        let j = self.joints(a);
        std::array::from_fn(|i| j[i].filter(|_| self.grips & if i < 2 { grips::WRISTS } else { grips::ANKLES } != 0).map(|p| to.transform_point3(p / 32.0)))
    }

    /// What the animator is told: `at` is where their soles would be, metres, y up along them; `sees` what they look at.
    pub fn hold(&self, a: &Animator, at: &Affine3A, sees: Option<Vec3>) -> Hold {
        let f = self.sane();
        let to = self.space(a, at);
        let on = [B::HandL, B::HandR, B::FootL, B::FootR];
        let mut pins: Vec<Pin> = if f.fold > 0.5 { vec![] } else { self.cuffs(a, at).into_iter().enumerate().filter_map(|(i, p)| p.map(|at| Pin { on: on[i], off: Vec3::ZERO, at, firm: 1.0 })).collect() };
        for (bit, b) in [(grips::NECK, B::Neck), (grips::CHEST, B::Chest)] {
            if f.grips & bit != 0 { pins.push(Pin { on: b, off: Vec3::ZERO, at: to.transform_point3(a.rest.at(b) / 32.0), firm: 0.85 }) }
        }
        Hold {
            seat: to * Affine3A::from_translation(a.rest.at(B::Pelvis) / 32.0),
            pins,
            fight: f.fight,
            sees,
            fold: f.fold,
            play: [f.give; 4],
            lifts: f.lifts,
            floor: f.stands.then(|| at.translation.y),
            sits: f.sits,
            asks: f.asks,
            mask: f.mask,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{Drive, Stance, Style};
    use crate::body::shape::{Condition, Shape};
    use crate::genome::{Genome, Pheno, Population, HUMAN};
    use crate::rng::Rng;

    fn flat(_: f32, _: f32, _: f32) -> (f32, Vec3) {
        (0.0, Vec3::Y)
    }
    fn somebody(n: u64, male: bool, age: f32) -> Animator {
        let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut Rng::new(n)));
        Animator::new(Shape::new(&p, &Condition::natural(&p, age)), Style::of(male, 0.5, 0.5, 0.5), true, 3)
    }

    /// It has them by the wrists and by the ankles, whoever they are and however it has been set, and they move in it all the while.
    #[test]
    fn it_fits_whoever_is_put_into_it() {
        for (n, (male, age)) in [(false, 24.0f32), (true, 31.0), (false, 63.0), (true, 74.0), (false, 38.0)].into_iter().enumerate() {
            for f in [Fastened::default(), Fastened { arms: 0.0, feet: 0.0, ..Default::default() }, Fastened { arms: 90.0, feet: 1.0, lean: 20.0, ..Default::default() }, Fastened { arms: 160.0, give: 0.12, fight: 1.0, ..Default::default() }] {
                let mut a = somebody(60 + n as u64, male, age);
                let (mut off, mut moved, mut was) = (0.0f32, 0.0f32, None::<Vec3>);
                for i in 0..300 {
                    let t = i as f32 / 60.0;
                    let at = Affine3A::from_rotation_translation(Quat::from_rotation_y(t * 0.4), Vec3::new(3.0, 1.2, -2.0));
                    a.held_by(Some(f.hold(&a, &at, Some(Vec3::new(3.0, 2.0, -8.0)))));
                    a.update(1.0 / 60.0, &Drive { stance: Stance::Held, pos: at.translation.into(), ..Drive::still(&flat) });
                    if i < 90 { continue }
                    let node = a.node().expect("held");
                    let cuffs = f.cuffs(&a, &at);
                    for (k, b) in [B::HandL, B::HandR, B::FootL, B::FootR].into_iter().enumerate() {
                        let p = node.transform_point3(a.frames.pos(b) / 32.0);
                        off = off.max((p - cuffs[k].expect("they have all four")).length() - f.give);
                    }
                    let head = node.transform_point3(a.frames.pos(B::Head) / 32.0);
                    assert!(head.is_finite() && head.y > 1.2 + 0.9, "head at {head}");
                    let own = node.inverse().transform_point3(head);
                    if let Some(w) = was { moved += (own - w).length() }
                    was = Some(own);
                }
                assert!(off < 0.045, "{n}: a cuff that is {off:.3} m from what it has hold of, arms {}, lean {}", f.arms, f.lean);
                assert!(moved > 0.01, "nobody is in there");
            }
        }
    }
    /// However it is set, by whomever: no wider than they stand by themselves with their feet under their shoulders.
    #[test]
    fn nobodys_feet_are_held_further_apart_than_their_shoulders() {
        for n in 0..12 {
            let a = somebody(n, n % 2 == 0, 20.0 + 5.0 * n as f32);
            for feet in [0.0, 0.5, 1.0, 7.0, f32::INFINITY] {
                let j = Fastened { feet, ..Default::default() }.joints(&a);
                let wide = (j[3].expect("a foot").x - j[2].expect("the other").x).abs();
                let most = 2.0 * a.rest.at(B::UArmR).x.abs();
                assert!(wide <= most + 0.8, "{wide} of {most}");
            }
        }
    }
    /// And when it lets go they are on their feet again.
    #[test]
    fn and_it_lets_go() {
        let mut a = somebody(5, false, 29.0);
        let at = Affine3A::from_translation(Vec3::new(0.0, 0.4, 0.0));
        for _ in 0..60 {
            a.held_by(Some(Fastened::default().hold(&a, &at, None)));
            a.update(1.0 / 60.0, &Drive { stance: Stance::Held, ..Drive::still(&flat) });
        }
        a.held_by(None);
        for _ in 0..120 { a.update(1.0 / 60.0, &Drive::still(&flat)) }
        assert!(!a.is_held() && a.frames.pos(B::FootL).y < 6.0 && a.frames.pos(B::HandL).y < a.frames.pos(B::Chest).y);
    }
}
