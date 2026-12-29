//! A head that goes along on something with wheels, or in a boat.
//!
//! It has no way of getting anywhere, and whatever has wheels is going somewhere. So one is set on the seat beside one, where it can
//! see the road come, or in the back with the turnips, where it can see where one has been. It has not been out of the one street
//! for years, very likely, and has something to say about either.
//!
//! Where there is room for one is in one table here (`nooks`), and who is in which of them is read out of the people themselves
//! and written down nowhere else, as it is with furniture (`berth.rs`): `Berth::Rig`, which cart and which place on it. From then on
//! they are where that is: round corners, uphill, out of sight, and in the ditch, if that is where it ends.

use super::berth::{measured, Lay};
use super::drive::{Make, Vehicle, Vid};
use super::person::*;
use super::plaint::Cue;
use super::society::Society;
use super::stage::*;
use super::tumble::{collar, Fall};
use crate::droid::Berth;
use crate::world::carts::{heaped, STEM};
use glam::{Affine3A, Quat, Vec3};

/// Room for one head: where the end of its neck goes, in the texels of the vehicle, whether it looks back the way one has come, and
/// which of the seats for people that is, if it is one of them.
struct Nook {
    at: [f32; 3],
    back: bool,
    seat: usize,
}
const fn nook(x: f32, y: f32, z: f32, back: bool, seat: usize) -> Nook {
    Nook { at: [x, y, z], back, seat }
}
/// The seat beside whoever drives comes first, if there is one. (As high as the boards and cushions in `world/carts.rs`.)
fn nooks(m: Make) -> &'static [Nook] {
    const BICYCLE: [Nook; 1] = [nook(0.0, 24.2, 17.0, false, 1)];
    // (her own neck, before the handlebar, and nobody else's: she turns with the wheel. As in `droid/wrought/roadster.rs`)
    const ROADSTER: [Nook; 1] = [nook(0.0, 31.2, -17.2, false, 0)];
    const HANDCART: [Nook; 6] = [nook(-6.4, 13.9, 20.0, true, 0), nook(6.4, 13.9, 20.0, true, 0), nook(-6.4, 13.9, 7.0, true, 0), nook(6.4, 13.9, 7.0, true, 0), nook(-6.4, 13.9, -5.0, true, 0), nook(6.4, 13.9, -5.0, true, 0)];
    const WAIN: [Nook; 6] = [nook(9.0, 36.1, -31.0, false, 1), nook(-12.0, 24.1, 42.0, true, 0), nook(0.0, 24.1, 42.0, true, 0), nook(12.0, 24.1, 42.0, true, 0), nook(-12.0, 24.1, 28.0, true, 0), nook(12.0, 24.1, 28.0, true, 3)];
    const COACH: [Nook; 5] = [nook(9.0, 52.6, -43.0, false, 1), nook(-10.0, 34.6, 21.0, false, 2), nook(10.0, 34.6, 21.0, false, 3), nook(-10.0, 34.6, -13.0, true, 4), nook(10.0, 34.6, -13.0, true, 5)];
    const ROWBOAT: [Nook; 2] = [nook(0.0, 15.2, 30.0, false, 1), nook(0.0, 15.2, -26.0, true, 2)];
    match m {
        Make::Bicycle => &BICYCLE,
        Make::Roadster => &ROADSTER,
        Make::HandCart => &HANDCART,
        Make::Wain => &WAIN,
        Make::Coach => &COACH,
        Make::Rowboat => &ROWBOAT,
    }
}

impl Vehicle {
    /// Where the end of the neck of whoever is in that place of it is just now, and which way they look.
    fn nook(&self, i: u8) -> Option<Affine3A> {
        let k = nooks(self.make).get(i as usize)?;
        let q = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.m.pitch) * Quat::from_rotation_z(self.m.roll);
        let q = if k.back { q * Quat::from_rotation_y(std::f32::consts::PI) } else { q };
        if self.is_somebody() {
            let (stem, turn) = (Vec3::from(STEM.0), Quat::from_rotation_x(STEM.1) * Quat::from_rotation_y(self.m.steer) * Quat::from_rotation_x(-STEM.1));
            return Some(Affine3A::from_rotation_translation(q * turn, self.point((stem + turn * (Vec3::from(k.at) - stem)).into())));
        }
        // (on top of the crates, if there are any where it stands)
        let [x, up, z] = heaped(&self.dress(), [k.at[0], k.at[2]]);
        Some(Affine3A::from_rotation_translation(q, self.point([x, k.at[1] + up, z])))
    }
    /// Does somebody with legs sit there?
    fn sat_on(&self, i: u8) -> bool {
        // (and where somebody is part of the thing there is no room for anybody else's head)
        self.is_somebody() || nooks(self.make).get(i as usize).is_none_or(|k| k.seat != 0 && self.crew.get(k.seat).is_some_and(|c| *c != 0))
    }
}

impl Society {
    /// Whoever goes about on something: where that is. Nothing, if it is not in the books any more.
    pub(super) fn rides_along(&self, v: Vid, i: u8) -> Option<Vec3> {
        let q = self.fleet.get(v)?;
        // (somebody is out with it, and nobody sees them: then it is on the road)
        if let Some(t) = self.fleet.trips.values().find(|t| t.id == v && t.gone).filter(|_| !q.placed) {
            return Some(t.whereabouts(self.clock.t).into());
        }
        q.nook(i).map(|m| m.translation.into())
    }
    /// Is it on something that is not to be seen just now, though it may be near?
    pub(super) fn out_with_the_cart(&self, id: Id) -> bool {
        matches!(self.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Rig(v, _)) if self.fleet.get(v).is_some_and(|v| !v.placed))
    }
}

impl Stage {
    /// The heads there are on something with wheels, by the place they are in.
    pub fn whoever_is_aboard(&self, v: Vid) -> Vec<(u8, Id)> {
        self.soc.on_wheels(v)
    }
    /// The same place, for somebody in particular: whoever has a trunk to their head sits that much higher.
    pub(super) fn rides_at(&self, v: &Vehicle, i: u8, id: Id) -> Option<Affine3A> {
        let d = self.soc.p(id).droid.as_ref()?;
        let up = if d.torso.is_some() { collar(&measured(d)) } else { 0.0 };
        v.nook(i).map(|m| m * Affine3A::from_translation(Vec3::Y * up))
    }
    /// A place on it with nobody in it, neither a head nor anybody else: the nearest to where one points.
    pub(super) fn room_aboard(&self, v: Vid, at: Vec3) -> Option<u8> {
        let v = self.soc.fleet.get(v)?;
        let there = self.whoever_is_aboard(v.id);
        let far = |i: &u8| v.nook(*i).map_or(f32::MAX, |m| (Vec3::from(m.translation) + Vec3::Y * 0.18 - at).length());
        (0..nooks(v.make).len() as u8).filter(|i| !v.sat_on(*i) && there.iter().all(|(j, _)| i != j)).min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Something comes down onto the boards of a cart, between the sides of it: which, and where there is room on it. (At the side of it it
    /// only bounces off, and of a coach there is only the roof to be had from up there, and one rolls off that.)
    pub(super) fn lands_on_a_cart(&self, at: Vec3, vel: Vec3) -> Option<(Vid, u8)> {
        if vel.y > -0.6 {
            return None;
        }
        let v = self.soc.fleet.near.iter().filter_map(|i| self.soc.fleet.get(*i)).filter(|v| v.placed && !v.down && !matches!(v.make, Make::Coach | Make::Bicycle | Make::Roadster) && (v.pos - at).length_squared() < 9.0).find(|v| {
            let q = Quat::from_rotation_y(v.yaw) * Quat::from_rotation_x(v.m.pitch) * Quat::from_rotation_z(v.m.roll);
            let p = q.inverse() * (at - v.pos) * 32.0;
            v.spec().hull.iter().any(|h| p.x > h[0] + 2.0 && p.x < h[3] - 2.0 && p.z > h[2] + 2.0 && p.z < h[5] - 2.0 && p.y > h[1] + 4.0 && p.y < h[4] + 8.0)
        })?;
        self.room_aboard(v.id, at).map(|i| (v.id, i))
    }

    /// Out of the hands and onto a cart, or into a boat.
    pub fn put_aboard(&mut self, by: Id, id: Id, v: Vid, want: Option<u8>) -> Result<(), String> {
        self.carried_by(by, id)?;
        let name = self.soc.p(id).given.clone();
        let Some(q) = self.soc.fleet.get(v).filter(|q| q.placed) else { return Err("It is not there any more.".into()) };
        if q.down {
            return Err("It is lying on its side.".into());
        }
        if !self.within_arms(by, q.pos) {
            return Err("That is out of reach.".into());
        }
        let there = self.whoever_is_aboard(v);
        let free = |i: &u8| !q.sat_on(*i) && there.iter().all(|(j, _)| i != j);
        let Some(i) = want.filter(free).or_else(|| (0..nooks(q.make).len() as u8).find(free)) else { return Err(format!("There is no room left for {name} on it.")) };
        let Some(m) = self.rides_at(q, i, id) else { return Err(format!("{name} would not stay on that.")) };
        let ((_, turn, at), foot) = (m.to_scale_rotation_translation(), q.pos.y);
        if by != 0 {
            self.ticket_for(by, id, false);
        }
        let now = self.soc.clock.t;
        let k = self.soc.p_mut(id).perch_mut();
        (k.turn, k.by, k.since, k.kind) = (turn.to_array(), by, now, None);
        self.put_android(id, Berth::Rig(v, i), at);
        self.on_stage(id);
        self.sits_on(id, m, Vec3::ZERO, foot);
        self.events.push(Event::Sound { name: "knock", at, loud: 0.3 });
        if self.soc.p(id).wakeful() {
            self.cues(id, Cue::Aboard, by);
        }
        Ok(())
    }
    /// It is there now, to a hair, and goes as fast as that goes.
    fn sits_on(&mut self, id: Id, m: Affine3A, vel: Vec3, foot: f32) {
        let Some(a) = self.get_mut(id) else { return };
        let (_, turn, at) = m.to_scale_rotation_translation();
        (a.lie, a.anchored, a.vel) = (Some(m), true, vel);
        if let Some(l) = &mut a.lay {
            l.kept_at(Fall { vel: Vec3::ZERO, ..Fall::new(at, turn) }, vel, foot);
            (a.pos, a.yaw) = (l.pos(), l.yaw());
        }
    }

    /// The cart has moved, and has taken along whoever stands on it. (Called when everybody else on it has been told.)
    pub(super) fn carries_heads(&mut self, v: &Vehicle) {
        for (i, id) in self.whoever_is_aboard(v.id) {
            if let Some(m) = self.rides_at(v, i, id) {
                self.sits_on(id, m, v.m.vel, v.pos.y);
            }
        }
    }
    /// It has run into something. Nobody up there has anything to hold on with.
    pub(super) fn jolts_heads(&mut self, v: &Vehicle, speed: f32) {
        // (whoever is part of it goes nowhere: what it does to her is another matter, `it_goes_through_her`)
        if v.is_somebody() {
            return;
        }
        // (inside of a coach they roll about among the cushions, and that is all)
        let least = if matches!(v.make, Make::Coach) { 9.0 } else if v.spec().leans() { 3.0 } else { 4.6 };
        if speed < least && !v.down {
            return;
        }
        for (_, id) in self.whoever_is_aboard(v.id) {
            let mut r = self.rng.fork("off the cart");
            self.falls_out(id, v.m.vel * 0.7 + Vec3::new(r.range(-0.8, 0.8), 1.4 + speed * 0.14, r.range(-0.8, 0.8)));
        }
    }
    /// Now and then: is the cart still there, and on its wheels? And whoever sits down where a head is has to put it somewhere.
    pub(super) fn mind_riders(&mut self) {
        let v: Vec<(Id, Vid, u8)> = self.live.iter().flatten().filter(|a| a.lay.is_some()).filter_map(|a| match self.soc.p(a.id).droid.as_ref()?.berth { Berth::Rig(v, i) => Some((a.id, v, i)), _ => None }).collect();
        for (id, v, i) in v {
            if self.soc.out_with_the_cart(id) {
                // somebody has driven off with it, and it is out of sight
                self.dismiss(id);
                continue;
            }
            let own = self.soc.fleet.get(v).is_some_and(|q| q.is_somebody());
            let (gone, sat, by) = self.soc.fleet.get(v).map_or((true, false, 0), |q| (q.down && !own, q.sat_on(i) && !own, q.crew.iter().copied().find(|c| *c != 0).unwrap_or(0)));
            if gone {
                self.falls_out(id, Vec3::new(0.4, 0.6, -0.3));
                continue;
            }
            if sat {
                // into the back with it; and if there is no more room there, into the road
                let at = self.get(id).map_or(Vec3::ZERO, |a| a.pos);
                match self.room_aboard(v, at) {
                    Some(to) => {
                        self.put_android(id, Berth::Rig(v, to), at);
                        self.soc.p_mut(id).perch_mut().by = by;
                        if let Some((m, foot)) = self.soc.fleet.get(v).and_then(|q| Some((self.rides_at(q, to, id)?, q.pos.y))) {
                            self.sits_on(id, m, Vec3::ZERO, foot);
                        }
                        self.cues(id, Cue::SetDown, by);
                    }
                    None => self.falls_out(id, Vec3::Y * 0.4),
                }
                continue;
            }
            // (for the books, which know nothing of carts that go by)
            if let Some(at) = self.get(id).map(|a| a.pos) {
                self.soc.p_mut(id).at = at.into();
            }
        }
    }
    /// Is what somebody is on going anywhere, just now?
    pub(super) fn bowls_along(&self, id: Id) -> bool {
        match self.soc.p(id).droid.as_ref().map(|d| d.berth) {
            Some(Berth::Rig(v, _)) => self.soc.fleet.get(v).is_some_and(|v| v.m.speed() > 1.2),
            _ => false,
        }
    }
}

impl Lay {
    /// Where it is kept, and that it lies still there.
    fn kept_at(&mut self, f: Fall, vel: Vec3, foot: f32) {
        (self.fall, self.rest, self.foot) = (f, true, foot);
        self.tell(vel);
    }
}

#[cfg(test)]
mod tests {
    use super::super::berth::tests::{go_on, head};
    use super::super::handle::tests::room;
    use super::super::hands::{Aim, Verb};
    use super::*;
    use crate::droid::Class;

    fn cart(st: &mut Stage, m: Make, at: Vec3, yaw: f32) -> Vid {
        let mut v = Vehicle::new(0x51AB, m, 2, 2, 7, at, yaw);
        (v.placed, v.owner) = (true, PLAYER);
        st.soc.fleet.all.insert(v.id, Box::new(v));
        st.soc.fleet.near.push(0x51AB);
        0x51AB
    }

    /// Set on a cart it stands on the boards of it and not in them, sees where one is going or where one has been, and is where the cart
    /// is, however that has turned.
    #[test]
    fn it_goes_along() {
        for m in Make::ALL.iter().filter(|m| **m != Make::Roadster) {
            let mut st = room();
            let id = head(&mut st, Class::Nandroid, Vec3::new(5.5, 64.0, 4.5));
            let v = cart(&mut st, *m, Vec3::new(6.5, 64.0, 4.5), 0.7);
            st.lift(PLAYER, id).expect("up");
            let a = Aim::Wheels { id: v, side: super::super::drive::Side::Back, at: Vec3::new(6.0, 65.0, 4.5), dist: 1.6 };
            assert_eq!(st.verbs(&a).first(), Some(&Verb::In), "{m:?}: {:?}", st.verbs(&a));
            st.enact(Verb::In, &a);
            assert!(st.in_hand(PLAYER).is_none() && matches!(st.soc.p(id).droid.as_ref().expect("made").berth, Berth::Rig(q, _) if q == v), "{m:?}");
            assert_eq!(st.whoever_is_aboard(v).len(), 1);
            go_on(&mut st, 0.5);
            let at = |st: &Stage| Vec3::from(st.get(id).expect("there").lie.expect("lies").translation);
            let was = at(&st) - st.soc.fleet.get(v).expect("it").pos;
            assert!(was.y > 0.3 && was.length() < 2.4, "{m:?}: {was}");
            // ---- on, and round a corner
            let mut q = st.soc.fleet.all.remove(&v).expect("it");
            (q.pos, q.yaw, q.m.vel) = (Vec3::new(9.5, 64.4, 2.5), 0.7 + std::f32::consts::FRAC_PI_2, Vec3::new(3.0, 0.0, 0.0));
            st.carries_heads(&q);
            st.soc.fleet.all.insert(v, q);
            let is = at(&st) - Vec3::new(9.5, 64.4, 2.5);
            assert!((is - Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * was).length() < 0.01, "{m:?}: {was} -> {is}");
            assert!((Vec3::from(st.soc.whereabouts(id)) - at(&st)).length() < 0.05, "the books have it somewhere else");
            // ---- and into the ditch
            let mut q = st.soc.fleet.all.remove(&v).expect("it");
            q.down = true;
            st.jolts_heads(&q, 6.0);
            st.soc.fleet.all.insert(v, q);
            go_on(&mut st, 6.0);
            let a = st.get(id).expect("it is somewhere");
            assert!(st.whoever_is_aboard(v).is_empty() && (a.pos.y - 64.0).abs() < 0.05 && st.soc.p(id).droid.as_ref().is_some_and(|d| d.berth == Berth::Free), "{m:?}: {}", a.pos);
        }
    }

    /// Thrown into the back of a cart from where one stands it is on the cart, and in a place of its own there.
    #[test]
    fn what_is_thrown_into_the_back_is_on_the_cart() {
        let mut st = room();
        let v = cart(&mut st, Make::Wain, Vec3::new(7.0, 64.0, 5.5), 0.0);
        let id = head(&mut st, Class::Basic, Vec3::new(5.5, 64.0, 4.5));
        st.lift(PLAYER, id).expect("up");
        let (eye, to, t) = (st.you.eye - Vec3::Y * 0.22, Vec3::new(7.0, 64.95, 6.3), 0.6);
        // (it leaves the hands at arm's length, whichever way one throws)
        let (mut from, mut vel) = (eye, Vec3::ZERO);
        for _ in 0..4 {
            vel = (to - from) / t + Vec3::Y * 0.5 * 9.81 * t;
            from = eye + vel.normalize() * 0.55;
        }
        st.hurl(PLAYER, id, vel).expect("over the side");
        go_on(&mut st, 2.0);
        assert!(matches!(st.soc.p(id).droid.as_ref().expect("made").berth, Berth::Rig(q, _) if q == v), "it is at {}", st.get(id).expect("there").pos);
        assert_eq!(st.whoever_is_aboard(v).len(), 1);
    }

    /// There is only so much room on a cart. Whoever sits down where a head is puts it in the back; and when the cart is gone, whoever
    /// was on it is in the road.
    #[test]
    fn there_is_so_much_room() {
        let mut st = room();
        let v = cart(&mut st, Make::Wain, Vec3::new(7.0, 64.0, 5.5), 0.0);
        let mut ids = vec![];
        for k in 0..nooks(Make::Wain).len() {
            let id = head(&mut st, Class::ALL[k % 5], Vec3::new(6.5, 64.0, 4.5));
            st.lift(PLAYER, id).expect("up");
            st.put_aboard(PLAYER, id, v, None).expect("room for one more");
            ids.push(id);
        }
        let one = head(&mut st, Class::Basic, Vec3::new(6.5, 64.0, 4.5));
        st.lift(PLAYER, one).expect("up");
        assert!(st.put_aboard(PLAYER, one, v, None).is_err() && st.in_hand(PLAYER) == Some(one));
        // no two of them in one place
        let v2: std::collections::HashSet<u8> = st.whoever_is_aboard(v).iter().map(|x| x.0).collect();
        assert_eq!(v2.len(), ids.len());
        // out again, and somebody sits down beside the reins
        let back = st.whoever_is_aboard(v).iter().find(|x| x.0 == 2).expect("in the back").1;
        st.lift(PLAYER, one).expect("still there");
        st.stow(PLAYER, one).expect("away");
        st.lift(PLAYER, back).expect("off");
        st.stow(PLAYER, back).expect("away");
        st.soc.fleet.get_mut(v).expect("it").crew[1] = PLAYER;
        let first = st.whoever_is_aboard(v).iter().find(|x| x.0 == 0).expect("beside the reins").1;
        st.mind_riders();
        assert_eq!(st.whoever_is_aboard(v).iter().find(|x| x.1 == first).map(|x| x.0), Some(2));
        st.soc.fleet.all.remove(&v);
        st.mind_riders();
        go_on(&mut st, 6.0);
        for id in ids.iter().filter(|i| **i != back) {
            let q = st.soc.p(*id);
            assert!(q.alive() && q.droid.as_ref().is_some_and(|d| d.berth == Berth::Free), "{:?}", q.droid.as_ref().map(|d| d.berth));
        }
    }
}
