//! Where somebody is whom a nest has, how that has them, and how it is to bear. The figures of it are in the nest's own room; [`Society::nest_seat`] says them in the world, as `life/fast.rs` asks for them, and the
//! picture asks at the same place, for a moment a little further on ([`Nest::holds`] and its `ahead`), so that nothing jerks that goes evenly.

use super::clock::{self, before};
use super::{At, Form, Nest, Then, Works, CRANE};
use crate::anim::fasten::{grips, Fastened};
use crate::anim::Stance;
use crate::civ::own::nest::numbers::HANGS;
use crate::civ::own::nest::{plan, site, walk};
use crate::life::fast::{Ache, Seat};
use crate::life::person::Id;
use crate::life::society::Society;
use crate::rng::hash01;
use bloom_mill::nest::score::{self, Pose};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// How somebody is held.
#[derive(Clone, Copy, Debug)]
pub struct Holds {
    /// their soles if they stood up straight, y up along them, and they look along -z: in the nest's own room
    pub at: Affine3A,
    pub how: Fastened,
    pub stance: Stance,
    pub strain: f32,
    pub ache: Ache,
    pub hushed: bool,
    pub damps: f32,
}

fn held(p: &Pose) -> Fastened {
    Fastened { grips: if p.fold > 0.5 { 0 } else { grips::ALL | grips::CHEST }, arms: p.arms, ahead: p.ahead, reach: p.reach, feet: p.feet, lean: p.lean, fold: p.fold, sits: p.sits, give: 0.05, lifts: 0.03, fight: p.fight, ..Default::default() }
}
/// Which way whoever hangs on the rail looks: to the right of the way it goes. (So they look out into the hall where it goes by the bays, and up the great stair where it goes across.)
fn right_of(way: Vec3) -> f32 {
    let r = way.cross(Vec3::Y).normalize_or(Vec3::X);
    (-r.x).atan2(-r.z)
}

/// What it is to be in one of the forms: how much of it is hard to bear, what hurts, whether one can be heard, and how much of what one does comes to nothing.
pub fn bears(f: Form) -> (f32, Ache, bool, f32) {
    match f {
        Form::Caged => (0.20, Ache::None, false, 0.0),
        Form::Celled => (0.30, Ache::Tight, true, 0.6),
        Form::Cubed => (0.62, Ache::Tight, false, 0.85),
        Form::Balled => (0.52, Ache::Giddy, false, 0.85),
        Form::Leaved => (0.58, Ache::Tight, false, 0.7),
        Form::Posted => (0.50, Ache::Tight, false, 0.8),
        Form::Lamped => (0.48, Ache::Lean, false, 0.4),
        Form::Voiced => (0.45, Ache::Tight, false, 0.5),
        Form::Tapped => (0.50, Ache::Arms, false, 0.4),
        Form::Reeded => (0.60, Ache::Tight, true, 0.5),
        Form::Spun => (0.55, Ache::Arms, false, 0.3),
        Form::Helmed => (0.55, Ache::Tight, false, 0.9),
        Form::Hearted => (0.42, Ache::High, false, 0.6),
        Form::Shown => (0.35, Ache::Arms, false, 0.1),
        Form::Jarred => (0.10, Ache::None, true, 0.7),
    }
}

/// How a form has somebody, in its own place: a shift in the seat's own room, and the hold.
pub fn sits_in(f: Form, id: Id, n: u16, t: f64) -> (Affine3A, Fastened, Stance) {
    let roll = |k: i64| hash01(id as u64 ^ 0x5EA7, &[k, f as i64]);
    let still = Affine3A::IDENTITY;
    let base = Fastened { grips: grips::ALL, give: 0.05, lifts: 0.02, ..Default::default() };
    let s = |x: f64| (x.rem_euclid(1.0) as f32 * TAU).sin();
    match f {
        // (nothing has hold of them there but the bars: one stands, one sits down, one gets up again)
        Form::Caged => { let k = hash01(id as u64, &[(t / 38.0 + roll(1) as f64) as i64, 7]); (still, base, if k < 0.42 { Stance::Floor } else if k < 0.58 { Stance::Kneel } else { Stance::Stand }) }
        Form::Celled => (still, Fastened { grips: grips::ALL | grips::CHEST, arms: 12.0, ahead: 8.0, feet: 0.2, give: 0.07, fight: 0.3, ..base }, Stance::Held),
        Form::Cubed => (still, Fastened { grips: 0, arms: 10.0, ahead: 40.0, fold: 1.0, fight: 0.2, ..base }, Stance::Held),
        Form::Balled => {
            // (a ball does not lie still for ever)
            let a = s(t / (17.0 + 9.0 * roll(2) as f64)) * 0.16 + (roll(3) - 0.5) * 0.5;
            let mid = Vec3::Y * 0.92;
            (Affine3A::from_translation(mid) * Affine3A::from_quat(Quat::from_rotation_z(a)) * Affine3A::from_translation(-mid), Fastened { grips: 0, arms: 10.0, ahead: 40.0, fold: 1.0, fight: 0.2, ..base }, Stance::Held)
        }
        Form::Leaved => (still, Fastened { grips: grips::ALL | grips::CHEST | grips::NECK, arms: 58.0 + 20.0 * roll(4), ahead: 0.0, reach: 0.90, feet: 0.5, give: 0.02, fight: 0.25, ..base }, Stance::Held),
        Form::Posted => (still, Fastened { grips: grips::ALL | grips::CHEST, arms: 8.0, ahead: 3.0, feet: 0.12, give: 0.02, fight: 0.2, ..base }, Stance::Held),
        Form::Lamped => (Affine3A::from_quat(Quat::from_rotation_z(0.03 * s(t / 6.1 + roll(5) as f64)) * Quat::from_rotation_y(0.10 * s(t / 9.3 + roll(6) as f64))), Fastened { arms: 28.0, ahead: -8.0, reach: 0.94, feet: 0.14, lean: 9.0, give: 0.06, fight: 0.4, ..base }, Stance::Held),
        Form::Voiced => (still, Fastened { grips: grips::ALL | grips::CHEST, arms: 16.0, ahead: 26.0, reach: 0.90, sits: 1.0, feet: 0.2, give: 0.03, fight: 0.25, ..base }, Stance::Held),
        Form::Tapped => (still, Fastened { arms: 46.0, ahead: 18.0, reach: 0.94, feet: 0.3, lean: -14.0, give: 0.03, fight: 0.3, ..base }, Stance::Held),
        Form::Reeded => (still, Fastened { grips: grips::ALL | grips::CHEST, arms: 20.0, ahead: 12.0, feet: 0.25, lean: -4.0 + 3.0 * s(t / 3.4 + roll(7) as f64), give: 0.04, fight: 0.3, ..base }, Stance::Held),
        // (their hands go round with the wheel, and there is nothing they can do about it)
        Form::Spun => { let a = (t / 2.6 + n as f64 * 0.17).rem_euclid(1.0) as f32 * TAU; (still, Fastened { arms: 44.0 + 13.0 * a.sin(), ahead: 66.0 + 12.0 * a.cos(), reach: 0.80, sits: 1.0, feet: 0.2, give: 0.02, fight: 0.2, ..base }, Stance::Held) }
        Form::Helmed => (still, Fastened { grips: 0, arms: 8.0, stands: true, fight: 0.05, ..base }, Stance::Stand),
        Form::Hearted => (Affine3A::from_translation(Vec3::Y * 0.05 * s(t / 5.0)), Fastened { grips: grips::ALL | grips::CHEST, arms: 72.0, ahead: 6.0, reach: 0.95, feet: 0.1, lean: 5.0, give: 0.05, fight: 0.25, ..base }, Stance::Held),
        // (each of those has been set otherwise)
        Form::Shown => {
            let turn = [0.0f64, 9.0, -14.0, 0.0, 6.0][(roll(8) * 5.0) as usize % 5];
            (Affine3A::from_translation(Vec3::Y * (0.40 + 0.35 * roll(9))) * Affine3A::from_quat(Quat::from_rotation_y((t * turn / 360.0).rem_euclid(1.0) as f32 * TAU)), Fastened { arms: 20.0 + 100.0 * roll(10), ahead: 5.0, reach: 0.93, feet: 0.6 * roll(11), lean: -8.0 + 16.0 * roll(12), give: 0.08, fight: 0.5, ..base }, Stance::Held)
        }
        Form::Jarred => (Affine3A::from_translation(Vec3::Y * (0.06 * s(t / 7.0 + roll(13) as f64))) * Affine3A::from_quat(Quat::from_rotation_y(0.35 * s(t / 23.0 + roll(14) as f64))), Fastened { grips: grips::CHEST, arms: 36.0, ahead: 26.0, reach: 0.84, feet: 0.4, give: 0.25, fight: 0.12, ..base }, Stance::Held),
    }
}

impl Nest {
    /// Where somebody is and how that has them, so many seconds from now. Nothing, if nothing has them.
    pub fn holds(&self, id: Id, ahead: f32) -> Option<Holds> {
        let h = self.held.get(&id)?;
        let at = self.sits(id, h, ahead)?;
        // (whoever is just being picked up is between there and the bed)
        let Some(i) = self.bearers.iter().position(|b| b.job.is_some_and(|j| j.who == id && j.leg == 1)) else { return Some(at) };
        let (m, k) = self.bearer(i, ahead);
        let (own, pose) = if i == CRANE { (score::lying(Vec3::ZERO, 0.0), Pose::LIES) } else { score::carried(h.form.and_then(Works::of)) };
        let k = score::ease(k);
        Some(Holds { at: mixed(at.at, m * own, k), how: if k > 0.5 { held(&pose) } else { at.how }, ..at })
    }
    fn sits(&self, id: Id, h: &super::Held, ahead: f32) -> Option<Holds> {
        let l = plan();
        let t = self.time + ahead as f64;
        let out = |at: Affine3A, how: Fastened, (strain, ache, hushed, damps): (f32, Ache, bool, f32)| Some(Holds { at, how, stance: Stance::Held, strain, ache, hushed, damps });
        match h.at {
            At::Seat(Form::Helmed, _) if self.toil.contains_key(&id) => {
                // (they walk, and only where they are is given; and where there is something to stoop for they stand and look at it)
                let q = &self.toil[&id];
                let (strain, ache, hushed, damps) = bears(Form::Helmed);
                let on = if matches!(q.leg, 1 | 3) { Holds { at: Affine3A::from_rotation_translation(Quat::from_rotation_y(q.yaw), Vec3::from(q.to)), ..led(Vec3::from(q.to), Vec3::from(q.to), 1.0, 0.0) } } else { led(Vec3::from(q.from), Vec3::from(q.to), q.done / q.long.max(0.1), ahead * self.marches(q.leg == 2)) };
                Some(Holds { strain: (strain + 0.3 * h.wear).clamp(0.0, 1.0), ache, hushed, damps, ..on })
            }
            At::Seat(Form::Shown, n) => self.over(n, h.wear, ahead),
            At::Seat(f, n) => {
                // (whoever is being rolled about is wherever they have rolled her)
                if let Some(at) = self.rolled(id, ahead) { let (_, how, stance) = sits_in(f, id, n, t); return Some(Holds { at, how, stance, strain: 0.85, ache: Ache::Giddy, hushed: false, damps: 0.8 }) }
                let s = l.seats(f).get(n as usize)?;
                let (own, how, stance) = sits_in(f, id, n, t);
                // (a leaf goes with its hinge, and whoever is in it goes with the leaf)
                let own = if f == Form::Leaved { super::ground::swung(self.leaves.get(n as usize).copied().unwrap_or(0.0)) * own } else { own };
                let (strain, ache, hushed, damps) = bears(f);
                Some(Holds { at: *s * own, how, stance, strain: (strain * (1.25 - 0.5 * self.desk.care) + 0.3 * h.wear).clamp(0.0, 1.0), ache, hushed, damps })
            }
            At::Rack(n) => {
                let (p, way) = l.along(self.rack_at(n, ahead));
                let sway = self.rail_goes().min(1.0) * 0.05 * ((t / 2.9 + n as f64 * 0.37).rem_euclid(1.0) as f32 * TAU).sin();
                let roll = hash01(id as u64, &[3]);
                let at = Affine3A::from_translation(p) * Affine3A::from_quat(Quat::from_rotation_y(right_of(way)) * Quat::from_rotation_z(sway)) * Affine3A::from_translation(Vec3::Y * -HANGS);
                out(at, Fastened { grips: grips::ALL | grips::CHEST, arms: if roll < 0.7 { 24.0 } else { 74.0 }, ahead: 8.0, feet: 0.30, fight: 0.7, give: 0.05, ..Default::default() }, (0.45, Ache::High, false, 0.2))
            }
            At::In(w) => {
                let b = &self.benches[w as usize];
                let k = b.t + if b.on { ahead * self.quick() * b.pace / score::lasts(w) * if b.back { -1.0 } else { 1.0 } } else { 0.0 };
                let m = score::moment(w, k);
                let shut = if m.shut > 0.6 { 0.8 } else { 0.2 };
                // (whoever comes back in something is in it until that has come off)
                let pose = if b.back && w == Works::Undo { h.form.map_or(m.pose, |f| { let (_, how, _) = sits_in(f, id, 0, t); let k = score::span(k, 0.45, 0.86); m.pose.to(Pose { arms: how.arms, ahead: how.ahead, reach: how.reach, feet: how.feet, lean: how.lean, fold: how.fold, sits: how.sits, fight: 0.2 }, k) }) } else { m.pose };
                out(l.stand(w)?.room() * m.at, held(&pose), (0.35 + 0.35 * m.work * (1.0 - m.work) * 4.0, Ache::Tight, false, shut))
            }
            At::On(i) => {
                let (at, pose) = self.on_bearer(i as usize, h.form, ahead);
                out(at, Fastened { give: 0.03, ..held(&pose) }, (0.40, Ache::Lean, false, 0.5))
            }
            At::Led(w, k) => {
                // (they walk: only where they are is given)
                if k < 0.0 && w == Works::Count { return self.sits(id, &super::Held { at: At::Seat(Form::Caged, h.cage), ..h.clone() }, ahead) }
                let (a, b) = self.led_from_to(id, w);
                let on = self.led.contains(&id) && k < 1.0;
                Some(led(a, b, k.max(0.0), if on { ahead } else { 0.0 }))
            }
            At::Lifted(k) => {
                // (as if there were water under them, and a drain above)
                let (a, b) = (Vec3::from(self.craft.from), Vec3::from(self.craft.at) - Vec3::Y * 2.6);
                let k = (k + ahead / super::craft::LIFTS).clamp(0.0, 1.0);
                let at = a.lerp(b, k * k * (3.0 - 2.0 * k));
                let turn = Quat::from_rotation_y((t * 0.13).rem_euclid(1.0) as f32 * TAU + id as f32) * Quat::from_rotation_z(0.10 * ((t * 0.21).rem_euclid(1.0) as f32 * TAU).sin());
                out(Affine3A::from_rotation_translation(turn, at), Fastened { arms: 62.0, ahead: 12.0, reach: 0.86, feet: 0.5, lean: -14.0, give: 0.30, lifts: 0.10, fight: 0.8, ..Default::default() }, (0.5, Ache::High, false, 0.75))
            }
            At::Aboard(i) => {
                // (round its middle, on their backs, their heads inwards)
                let a = i as f32 / super::craft::SEATS as f32 * TAU + self.craft.yaw;
                let c = Vec3::from(self.craft.at);
                out(Affine3A::from_translation(c) * Affine3A::from_quat(Quat::from_rotation_y(a)) * score::lying(Vec3::new(0.0, 0.35, -1.7), PI), Fastened { grips: grips::ALL | grips::CHEST, arms: 14.0, ahead: 6.0, feet: 0.2, fight: 0.4, ..Default::default() }, (0.45, Ache::Lean, true, 0.5))
            }
            At::Fetched(_, k) if k < 0.0 && h.start.is_none() => self.sits(id, &super::Held { at: At::Aboard(0), ..h.clone() }, ahead),
            At::Fetched(c, k) => { let (a, b) = self.fetched_from_to(id, c); let on = self.led.contains(&id); Some(led(a, b, k.max(0.0), if on { ahead } else { 0.0 })) }
            At::Loose | At::Walked(_) => None,
        }
    }
    /// Where one of the bearers is and which way it looks; and how far its hands have got with whoever it fetches or puts down: 0 it has nobody .. 1 they lie on it.
    pub fn bearer(&self, i: usize, ahead: f32) -> (Affine3A, f32) {
        let b = &self.bearers[i];
        let turn = Quat::from_rotation_y(b.yaw);
        let Some(j) = b.job else { return (Affine3A::from_rotation_translation(turn, Vec3::from(b.at)), 0.0) };
        let (from, to) = (Vec3::from(j.from), Vec3::from(j.to));
        let along = |d: f32| { let t = d / j.long.max(1e-3); if i == CRANE { clock::crane_way(from, to, t) } else { walk::on_the_way(from, to, t) } };
        match j.leg {
            0 | 2 => {
                let v = if j.leg == 0 { 2.3 } else { 1.5 } * (0.4 + 0.6 * self.quick().min(1.4));
                let d = (j.done + v * ahead).min(j.long);
                let p = along(d);
                (Affine3A::from_rotation_translation(turn, p), (j.leg == 2) as u8 as f32)
            }
            _ => {
                let p = if j.leg == 1 { to } else { Vec3::from(b.at) };
                let k = ((j.done + ahead) / clock::LIFT).clamp(0.0, 1.0);
                (Affine3A::from_rotation_translation(turn, p), if j.leg == 1 { k } else { 1.0 - k })
            }
        }
    }
    /// Whoever lies on one of the bearers, or is being lifted on to it or off it.
    fn on_bearer(&self, i: usize, form: Option<Form>, ahead: f32) -> (Affine3A, Pose) {
        let (m, k) = self.bearer(i, ahead);
        let (own, pose) = if i == CRANE { (score::lying(Vec3::ZERO, 0.0), Pose::LIES) } else { score::carried(form.and_then(Works::of)) };
        let on = m * own;
        let Some(j) = self.bearers[i].job.filter(|j| j.leg == 3) else { return (on, pose) };
        // ---- being put down: from here to there
        let l = plan();
        let to = match j.then {
            Then::Seat(f, n) => l.seats(f).get(n as usize).map(|s| *s * sits_in(f, j.who, n, self.time).0),
            Then::Bench(w) => { let t = if form.is_some() && w != Works::Hang { 1.0 } else { 0.0 }; l.stand(w).map(|s| s.room() * score::moment(w, t).at) }
        };
        let k = score::ease(1.0 - k);
        (to.map_or(on, |to| mixed(on, to, k)), pose)
    }
}
/// Somebody on a lead, so far on their way from one place to another.
fn led(a: Vec3, b: Vec3, k: f32, ahead: f32) -> Holds {
    let long = walk::far(a, b).max(1.0);
    let k = k + if k < 1.0 { ahead / long } else { 0.0 };
    let (p, q) = (walk::on_the_way(a, b, k), walk::on_the_way(a, b, (k + 0.4 / long).min(1.0)));
    let way = Vec3::new(q.x - p.x, 0.0, q.z - p.z).normalize_or(Vec3::Z);
    Holds { at: Affine3A::from_rotation_translation(Quat::from_rotation_y((-way.x).atan2(-way.z)), p), how: Fastened { grips: 0, stands: true, ..Default::default() }, stance: Stance::Stand, strain: 0.3, ache: Ache::None, hushed: false, damps: 0.0 }
}
fn mixed(a: Affine3A, b: Affine3A, k: f32) -> Affine3A {
    let mid = Vec3::Y * 0.92;
    let (_, ra, _) = a.to_scale_rotation_translation();
    let (_, rb, _) = b.to_scale_rotation_translation();
    let r = ra.slerp(rb, k);
    Affine3A::from_rotation_translation(r, a.transform_point3(mid).lerp(b.transform_point3(mid), k) - r * mid)
}

impl Society {
    /// How the house of a nest lies in the world.
    pub fn nest_room(&self, nest: u16) -> Option<Affine3A> {
        self.land.towns.get(nest as usize)?.lots.first().map(|l| site::in_the_world(&l.stand))
    }
    /// Which nest's ground a place in the world is on, and the way back from there into its own room.
    pub(in crate::life) fn nest_round(&self, at: Vec3) -> Option<(u16, Affine3A)> {
        let (t, _) = self.land.lot_at(at.x.floor() as i32, at.z.floor() as i32)?;
        self.nest(t)?;
        Some((t, self.nest_room(t)?.inverse()))
    }
    /// Where whoever a nest has is in the world, and how that has them.
    pub fn nest_seat(&self, nest: u16, id: Id, ahead: f32) -> Option<Seat> {
        if let Some(At::Walked(by)) = self.nest(nest)?.held.get(&id).map(|h| h.at) {
            let (at, way) = self.walked_behind(by)?;
            return Some(Seat { at, yaw: (-way.x).atan2(-way.z), how: Fastened { grips: 0, stands: true, ..Default::default() }, stance: Stance::Stand, strain: 0.35, ache: Ache::None, hushed: false, damps: 0.0 });
        }
        let h = self.nest(nest)?.holds(id, ahead)?;
        let m = self.nest_room(nest)? * h.at;
        let (_, q, p) = m.to_scale_rotation_translation();
        let f = q * Vec3::NEG_Z;
        // (whoever lies on their back looks up: which way they lie says then which way they face)
        let f = if f.y.abs() > 0.9 { let u = q * Vec3::Y; Vec3::new(u.x, 0.0, u.z) } else { Vec3::new(f.x, 0.0, f.z) };
        let yaw = (-f.x).atan2(-f.z);
        let tilt = Quat::from_rotation_y(-yaw) * q;
        Some(Seat { at: p, yaw, how: Fastened { tilt: tilt.normalize(), ..h.how }, stance: h.stance, strain: h.strain, ache: h.ache, hushed: h.hushed, damps: h.damps })
    }
    /// Where somebody who carries them, or fetches them, stops before that.
    pub fn nest_door(&self, nest: u16, f: Form, n: u16) -> Option<Vec3> {
        Some(self.nest_room(nest)?.transform_point3(before(f, n)))
    }
}

impl crate::life::stage::Stage {
    /// Somebody looks into one of the boxes of a nest: what has been put into it since anybody last did is there now.
    pub(in crate::life) fn what_the_nest_put_by(&mut self, c: (i32, i32, i32)) {
        let Some((t, i)) = self.soc.nest_box_at(c) else { return };
        let Some(b) = self.soc.nest_mut(t).and_then(|n| n.coffers.get_mut(i)) else { return };
        let v: Vec<_> = b.slots.iter_mut().filter_map(|s| s.take()).collect();
        let Some(there) = self.chests.get_mut(&c) else { return };
        let over: Vec<_> = v.into_iter().filter_map(|s| there.add(s)).collect();
        if let Some(b) = self.soc.nest_mut(t).and_then(|n| n.coffers.get_mut(i)) { for s in over { let _ = b.add(s); } }
    }
}
