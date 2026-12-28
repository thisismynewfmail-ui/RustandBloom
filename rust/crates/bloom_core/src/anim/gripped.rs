//! Somebody a machine has hold of.
//!
//! Nobody else decides how such a body stands. What has it says where the end of the neck goes (`Puppet::lie`, as with a head on a
//! shelf), where whichever wrists and ankles it has go (`rig::Held::at`), how far it is folded up, and which way is down for it now; and
//! what is not held hangs from what is. That is how a dead weight is drawn, and it is how somebody who is switched off is drawn.
//!
//! Whoever is on has something to say to that. They pull at what is held, a while, and then they hang there and look about, and then they
//! pull again; how hard goes by how frightened they are, and it comes to an end with what is left in the cell. They look at whatever
//! they are looking at with what is left free to look with. Nothing comes of it: the clamps are where they were.
//!
//! It is the chest that is held to its place (`laid::node`). Everything here is said against that.

use super::*;
use crate::world::rig::Held;

/// Up slowly, down slowly, and long enough at nought: how somebody struggles who has been at it for an hour. 0..1.
fn bouts(t: f32, late: f32) -> f32 {
    let a = (t * 0.21 + late).sin() + 0.7 * (t * 0.47 + late * 2.3).sin();
    ease(((a - 0.15) / 0.9).clamp(0.0, 1.0))
}

impl Animator {
    /// Where the end of the neck is, on whatever holds it to its place: from the space of the neck to that of the body, texels.
    pub(super) fn by_the_neck(&self) -> Affine3A {
        let s = &self.shape;
        let end = Vec3::Y * (s.chin - 0.55 * s.head_h / 12.6);
        self.frames.0[B::Chest.i()] * Affine3A::from_translation(end - self.rest.at(B::Chest))
    }

    /// The whole body, as it is held.
    pub(super) fn gripped(&mut self, q: &mut Pose, dt: f32, d: &Drive, h: &Held) {
        let s = self.shape.clone();
        let k = s.s;
        let m = d.make.expect("only whoever was put together is held like that");
        let late = self.style.fidget * 9.0 + s.h;
        let t = self.clock;
        // ---- how much of it is anybody's doing
        let awake = if m.on && m.boot <= 0.0 && !d.signs.dead { 1.0 - h.slack } else { 0.0 };
        let fear = d.mood.fear.max(0.7 * d.mood.anger);
        let fight = awake * bouts(t, late) * (0.10 + 0.90 * fear) * (0.35 + 0.65 * m.charge.min(1.0));
        let tug = |n: f32, hz: f32| (t * hz + n * 1.7 + late).sin() * fight;
        // (a chain is never quite still)
        let idle = |n: f32| 0.5 * (t * 0.9 + n).sin() + 0.5 * (t * 0.53 + n * 2.1).sin();
        let shake = |n: f32| h.shake * ((t * 97.0 + n * 13.0).sin() + 0.6 * (t * 151.0 + n * 7.0).sin());

        // ---- the back. The chest is where it is, so what is said of the spine is seen of the hips
        let [fwd, side] = h.sway;
        let c = h.curl.clamp(0.0, 1.0);
        let free = 1.0 - h.laid;
        q.rot[B::Spine.i()] = euler([34.0 * c + free * (fwd * 0.55 + 1.6 * idle(0.0)) + 9.0 * tug(1.0, 5.1) + 2.0 * shake(1.0), 7.0 * tug(2.0, 3.3) + free * 1.2 * idle(3.0), free * (side * 0.5 + 1.0 * idle(5.0)) + 6.0 * tug(3.0, 4.0) + 1.5 * shake(2.0)]);
        q.rot[B::Chest.i()] = euler([22.0 * c + 4.0 * tug(4.0, 5.1) + 1.4 * shake(3.0), 3.0 * tug(5.0, 3.3), 2.4 * tug(6.0, 4.0)]);
        let mut fr = Frames::solve(&self.rest, q);
        // from the neck, as whoever holds it says it, to the body
        let end = Vec3::Y * (s.chin - 0.55 * s.head_h / 12.6);
        let from = |fr: &Frames| fr.0[B::Chest.i()] * Affine3A::from_translation(end - self.rest.at(B::Chest));
        let neck = from(&fr);
        let down = neck.transform_vector3(h.down).normalize_or(Vec3::NEG_Y);
        let ahead = neck.transform_vector3(Vec3::NEG_Z);

        // ---- the legs
        for i in 0..2 {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let [th, sh, ft, _] = B::leg(side);
            let hip = fr.pos(th);
            let (ru, rl) = (self.rest.at(sh) - self.rest.at(th), self.rest.at(ft) - self.rest.at(sh));
            let long = ru.length() + rl.length();
            let n = 11.0 + i as f32 * 5.0;
            let (to, knee) = match h.at[2 + i] {
                Some(p) => (neck.transform_point3(p) + Vec3::splat(0.4) * shake(n), ahead + Vec3::X * side * 0.5),
                None => {
                    // they hang as a weight does; and they kick, one after the other
                    let kick = (tug(n, 6.2) * 0.5 + 0.5 * fight).max(0.0);
                    let out = side * (0.05 + 0.05 * (idle(n) + 1.0) * 0.5);
                    let lag = Vec3::X * (-h.sway[1] * 0.010) + ahead * (-h.sway[0] * 0.010 + 0.03 * idle(n + 2.0));
                    let hang = (down + Vec3::X * out + lag + ahead * (0.42 * kick)).normalize_or(down);
                    let hang = hip + hang * long * (0.985 - 0.30 * kick);
                    // (and on their back they lie as they fell)
                    let lie = hip + neck.transform_vector3(Vec3::new(side * (0.10 + 0.06 * i as f32), -1.0, 0.04)).normalize_or(down) * long * (0.99 - 0.02 * i as f32);
                    let straight = hang.lerp(lie, h.laid);
                    // drawn up to the chin
                    let up = hip + (ahead * 0.20 + down * 0.16 + Vec3::X * side * 0.05) * long;
                    (straight.lerp(up, c), ahead + down * 0.2 + Vec3::X * side * 0.15)
                }
            };
            let l = limb(hip, to, knee, ru, rl, true);
            let hips = fr.rot(B::Pelvis);
            q.rot[th.i()] = hips.inverse() * l.upper;
            q.rot[sh.i()] = l.upper.inverse() * l.lower;
            q.rot[ft.i()] = rx(-30.0 + 22.0 * c + 16.0 * tug(n + 1.0, 7.0)) * rz(side * 4.0);
        }
        fr = Frames::solve(&self.rest, q);

        // ---- the arms
        for i in 0..2 {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            if !self.has_arm(i) {
                continue;
            }
            let a = s.arm_at(side);
            let ua = B::arm(side)[1];
            let sh = fr.pos(ua);
            let long = a.joint - a.wrist + a.hand_len * 0.42;
            let n = 31.0 + i as f32 * 5.0;
            match h.at[i] {
                Some(p) => {
                    // the wrist is where it is; the hand is still their own
                    let p = neck.transform_point3(p) + Vec3::splat(0.4) * shake(n);
                    let to = (p - sh).normalize_or(Vec3::NEG_Y);
                    let open = 0.5 + 0.5 * (t * 2.1 + n).sin();
                    self.reach(q, &mut fr, side, p + to * a.hand_len * 0.42, 1.0, P::Auto, (0.25 + fight * (0.2 + 0.6 * open)).min(1.0), A::Tgt);
                    if let Some(w) = &mut self.works {
                        w.gait.held[i] = 1.0;
                    }
                }
                None => {
                    let lift = fight * (0.5 + 0.5 * (t * 3.7 + n).sin()).max(0.0);
                    let lag = Vec3::X * (-h.sway[1] * 0.012) + ahead * (-h.sway[0] * 0.012);
                    let hang = (down + Vec3::X * side * (0.16 + 0.03 * idle(n)) + lag + ahead * (0.10 + 0.9 * lift)).normalize_or(down);
                    let hang = sh + hang * long * (0.97 - 0.25 * lift);
                    let lie = sh + neck.transform_vector3(Vec3::new(side * (0.62 - 0.22 * i as f32), -0.75, 0.10)).normalize_or(down) * long * 0.97;
                    // round their own knees
                    let hug = fr.pos(B::leg(side)[1]) + (ahead * 1.6 + Vec3::X * -side * 1.2) * k;
                    let to = hang.lerp(lie, h.laid).lerp(hug, c);
                    self.reach(q, &mut fr, side, to, 1.0, if c > 0.5 { P::Me } else { P::In }, 0.18 + 0.5 * lift + 0.3 * c, A::Tgt);
                }
            }
        }

        // ---- the head: it looks, or it hangs
        fr = Frames::solve(&self.rest, q);
        if awake > 0.05 {
            let jerk = 9.0 * tug(50.0, 8.3);
            self.look(q, &fr, dt, d, [16.0 * c + 3.0 * shake(9.0), jerk, 0.5 * jerk], Vec3::ZERO);
        } else {
            // towards whatever is down: on the chest, or over on one cheek
            let lean = Vec3::new(0.10 * if late as i32 % 2 == 0 { 1.0 } else { -1.0 }, 0.0, -0.22);
            let local = fr.rot(B::Chest).inverse() * down + lean;
            let (f, r) = ((-local.z).atan2(0.55).to_degrees().clamp(-34.0, 44.0), local.x.atan2(0.60).to_degrees().clamp(-40.0, 40.0));
            let f = if local.z.abs() < 0.9 { f } else { f * 0.4 };
            let bob = 1.5 * idle(9.0) + 2.0 * shake(9.0) - h.sway[0] * 0.5;
            q.rot[B::Neck.i()] = euler([0.45 * (f + bob), 0.0, -0.45 * r]);
            q.rot[B::Head.i()] = euler([0.55 * (f + bob), 14.0 * h.laid * lean.x.signum(), -0.55 * r]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::gait::tests::{drive, whole, FLAT};
    use super::super::servo::Make;
    use super::*;
    use crate::droid::code::Cast;
    use crate::droid::form::Figure;
    use crate::droid::{book, Class, Droid, Seat};
    use crate::world::rig;

    /// Whatever is clamped is where the clamp is, whoever it is and whatever they do about it; and the end of the neck is where it is held.
    #[test]
    fn a_clamp_holds() {
        let mut r = Rng::new(4);
        let (mut n, mut worst) = (0, 0.0f32);
        for c in Class::ALL {
            for i in (0..book::models(c).len() as u8).step_by(3) {
                let d = Droid::new(c, i, &mut r);
                if !d.has(Seat::ArmL) || !d.has(Seat::LegL) {
                    continue;
                }
                let s = Figure::of(&d, Cast::plain(), 1.0).shape();
                let load = rig::cargo(&d, 0.9);
                let mut a = Animator::new(s, Style::of(false, 0.4, 0.8, 0.3), true, 7);
                let mut at = [None; 4];
                for (k, q) in Seat::LIMBS.into_iter().enumerate() {
                    let far = if q.arm() { load.arm } else { load.leg } * 0.95;
                    at[k] = Some(load.socket(q) + Vec3::new(q.side() * 0.7, if q.arm() { 0.5 } else { -0.8 }, 0.0).normalize() * far);
                }
                let m = Make { grip: Some(Held { at, ..Held::default() }), ..Make::of(&d, &Cast::plain()) };
                let mut q = drive(&FLAT, &m, Stance::Hang);
                q.mood.fear = 1.0;
                for t in 0..240 {
                    a.update(1.0 / 60.0, &q);
                    assert!(whole(&a));
                    if t < 90 {
                        continue;
                    }
                    let neck = a.by_the_neck();
                    for (k, q) in Seat::LIMBS.into_iter().enumerate() {
                        let b = if q.arm() { B::arm(q.side())[3] } else { B::leg(q.side())[2] };
                        let off = (neck.inverse().transform_point3(a.frames.pos(b)) - at[k].expect("clamped")).length();
                        worst = worst.max(off);
                        assert!(off < 2.6, "{c:?} {i}: the {} is {off:.1} texels from the clamp", q.name());
                    }
                }
                n += 1;
            }
        }
        eprintln!("{n} of them, and none further from a clamp than {worst:.2} texels");
        assert!(n > 14);
    }

    /// Whoever is off hangs there; whoever is on and afraid does not.
    #[test]
    fn whoever_is_on_fights_it() {
        let mut r = Rng::new(9);
        let mut d = Droid::new(Class::Basic, 1, &mut r);
        let mut went = |d: &Droid, fear: f32| {
            let mut a = Animator::new(Figure::of(d, Cast::plain(), 1.0).shape(), Style::of(false, 0.4, 0.5, 0.5), true, 3);
            let m = Make { grip: Some(Held::hung()), ..Make::of(d, &Cast::plain()) };
            let mut q = drive(&FLAT, &m, Stance::Hang);
            q.mood.fear = fear;
            let (mut far, mut was) = (0.0, None);
            for t in 0..1800 {
                a.update(1.0 / 60.0, &q);
                let p = a.by_the_neck().inverse().transform_point3(a.frames.pos(B::FootL));
                if let (Some(w), true) = (was, t > 60) {
                    far += (p - w as Vec3).length();
                }
                was = Some(p);
            }
            far
        };
        let (calm, wild) = (went(&d, 0.0), went(&d, 1.0));
        d.on = false;
        let off = went(&d, 1.0);
        eprintln!("a foot goes {off:.0} texels in half a minute when nobody is in, {calm:.0} when they are calm, {wild:.0} when they are not");
        assert!(wild > calm * 1.8 && calm > off * 1.02 && off > 5.0);
    }
}
