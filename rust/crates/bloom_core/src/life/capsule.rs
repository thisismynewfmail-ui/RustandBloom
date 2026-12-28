//! People kept in a canister, and set down again somewhere else.
//!
//! Whoever is inside is nowhere: they do nothing, need nothing and grow no older, and
//! anybody who goes looking for them finds an empty chair. When they come out no time has
//! passed for them, and the world is not where they left it.

use super::live::*;
use super::person::{Id, *};
use super::recall::About;
use super::space;
use super::stage::*;
use super::talk::Topic;
use crate::anim::clip::Act;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// How many will go in.
pub const ROOM: usize = 6;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Capsule {
    pub who: Id,
    pub when: f64,
    /// where they were taken from
    pub at: [f32; 3],
    pub follows: Id,
}

impl Stage {
    pub fn kept(&self, who: Id) -> bool {
        self.canister.iter().any(|c| c.who == who)
    }

    /// Draw somebody in. False when there is no room, or nobody there, or they are not grown: nobody keeps a child.
    pub fn draw_in(&mut self, who: Id) -> bool {
        let clock = self.soc.clock;
        if self.canister.len() >= ROOM || self.kept(who) || who < 2 || !self.soc.p(who).alive() || !self.soc.p(who).adult(&clock) {
            return false;
        }
        let Some(a) = self.get(who) else { return false };
        let at = a.pos;
        self.unbind(who, PLAYER);
        // seen or not, it is a strange thing to have happen in front of one
        for w in self.onlookers(&[who]) {
            let now = self.soc.clock.t;
            let place = self.soc.p(w).town;
            self.soc.p_mut(w).remember(Memory { when: now, act: Deed::Vanished, by: 0, to: who, place, feel: -0.7, sure: 1.0, from: 0, note: String::new() });
            if let Some(a) = self.get_mut(w) {
                a.feel("surprise", 0.9);
                a.feel("fear", 0.45);
                if a.react.is_none() {
                    a.react = React::Gawk { at, who: 0, t: 3.0 };
                }
            }
        }
        let i = self.at.remove(&who).expect("on the stage");
        if let Some(mut a) = self.live[i].take() {
            for (c, _) in a.doors.drain(..) {
                self.swing(c, false);
            }
            let q = self.soc.p_mut(who);
            q.at = a.pos.into();
            q.yaw = a.yaw;
        }
        let now = self.soc.clock.t;
        // still counted as on the stage: the diary leaves them alone
        self.soc.live.insert(who);
        // (off the rail, off the shelf, or out of whatever had hold of them: none of that has them any more)
        if let Some(d) = self.soc.p_mut(who).droid.as_deref_mut() { d.berth = crate::droid::Berth::Free }
        self.soc.noted(who);
        self.soc.drop_errand(who);
        let follows = self.soc.p(who).follows;
        self.canister.push(Capsule { who, when: now, at: at.into(), follows });
        self.events.push(Event::Sucked { who, at: at + Vec3::Y * 0.9 });
        self.events.push(Event::Sound { name: "capsule_in", at, loud: 0.9 });
        true
    }

    /// Set the `k`th down here, facing the player. Says who it was.
    pub fn let_out(&mut self, k: usize, at: Vec3, yaw: f32) -> Option<Id> {
        if k >= self.canister.len() {
            return None;
        }
        let c = self.canister.remove(k);
        let id = c.who;
        let now = self.soc.clock.t;
        self.soc.live.remove(&id);
        // the time they were in there was no time to them
        let lost = now - c.when;
        self.soc.p_mut(id).born += lost;
        {
            let q = self.soc.p_mut(id);
            q.at = at.into();
            q.yaw = yaw;
        }
        self.soc.next(id);
        self.put_here(id, at);
        let Some(i) = self.at.get(&id).copied() else { return Some(id) };
        let Some(mut a) = self.live[i].take() else { return Some(id) };
        a.anchored = false;
        a.seat = 0.0;
        a.stance = crate::anim::Stance::Stand;
        a.pos = at;
        a.was = at;
        a.vel = Vec3::ZERO;
        a.yaw = yaw;
        a.halt();
        a.scene = Default::default();
        let ph = self.soc.p_mut(id).pheno();
        let t = &ph.temper;
        let far = (Vec3::from(c.at) - at).length();
        let hours = (lost / crate::time::HOUR) as f32;
        // do they know where they are?
        let here = self.soc.land.lot_at(at.x as i32, at.z as i32);
        let known = here.is_some_and(|l| self.soc.p(id).haunts.iter().any(|h| h.what == About::Place && h.lot == Some(l) && h.firm(now) > 0.3));
        let odd = (0.35 + (far / 60.0).min(0.35) + (hours / 6.0).min(0.2) - 0.25 * known as u8 as f32 + 0.12 * t.neuro - 0.10 * t.self_control + a.rng.range(-0.15, 0.2)).clamp(0.05, 1.0);
        a.dizzy = odd * 9.0;
        a.feel("surprise", 0.5 + 0.4 * odd);
        a.feel("fear", 0.45 * odd * (1.0 + 0.3 * t.neuro).max(0.2));
        a.plan.clear();
        a.plan.push_back(Step::Do { act: Act::Dizzy, secs: 1.2 + 3.5 * odd, at: None });
        a.plan.push_back(Step::Do { act: Act::LookAround, secs: 3.4, at: None });
        a.t = 0.0;
        if odd > 0.3 {
            self.utter_at(&mut a, 0, &Topic::Adrift, 0.5);
        }
        self.live[i] = Some(a);
        self.soc.p_mut(id).follows = c.follows;
        if odd > 0.55 {
            self.taken(id, 0);
        }
        self.events.push(Event::Popped { who: id, at });
        self.events.push(Event::Sound { name: "capsule_out", at, loud: 0.9 });
        Some(id)
    }

    /// Somewhere to set somebody down, at a point or as near as can be: floor of any height,
    /// with room for a body over it, and not halfway into a wall.
    pub fn room_for(&mut self, p: Vec3) -> Option<Vec3> {
        let store = self.store.clone();
        let mut free = |x: f32, z: f32| self.space.stand(&store, Vec3::new(x, p.y, z)).filter(|s| (s.height() - p.y).abs() < 1.6 && s.clear >= 13 && s.flags & (space::HOT | space::DEEP | space::CLIMB) == 0).map(|s| s.height());
        if let Some(y) = free(p.x, p.z) {
            let near = |y: f32, h: Option<f32>| h.is_some_and(|h| (h - y).abs() < 0.6);
            let (mut x, mut z) = (p.x, p.z);
            let (fx, fz) = (p.x.floor(), p.z.floor());
            for (d, edge) in [(-1.0f32, 0.32f32), (1.0, 0.68)] {
                if (x - fx - edge) * d > 0.0 && !near(y, free(fx + 0.5 + d, p.z)) {
                    x = fx + edge;
                }
                if (z - fz - edge) * d > 0.0 && !near(y, free(p.x, fz + 0.5 + d)) {
                    z = fz + edge;
                }
            }
            return Some(Vec3::new(x, y + 0.02, z));
        }
        self.step_off(p, 2, |q| (q - p).length()).or_else(|| self.space.beside(&store, p, 2, |q| (q - p).length())).map(|q| q + Vec3::Y * 0.02)
    }
}

#[cfg(test)]
mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;

    fn some(n: usize) -> (Stage, Vec<Id>) {
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let v: Vec<Id> = (20..9000).filter(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && p.body.gait() > 0.9 && p.role != Role::Stock }).take(n).collect();
        for (k, id) in v.iter().enumerate() {
            st.live.push(Some(Box::new(Live::new(*id, Vec3::new(3.0 + k as f32 * 1.4, 64.0, 5.0), 0.0, 1.7, 3))));
            st.at.insert(*id, k);
            st.soc.live.insert(*id);
        }
        (st, v)
    }

    /// Nothing happens to them in there; and out here the world goes on.
    #[test]
    fn no_time_at_all() {
        let (mut st, v) = some(2);
        let id = v[0];
        // the other is looking
        let at = st.get(id).expect("there").pos;
        st.get_mut(v[1]).expect("there").seen.push(Seen { id, at, sure: 1.0, clear: 1.0, t: 0.0 });
        st.soc.p_mut(id).need.food = 0.6;
        let was = st.soc.p(id).clone();
        assert!(st.draw_in(id) && !st.draw_in(id), "once is enough");
        assert!(st.kept(id) && st.get(id).is_none() && st.soc.live.contains(&id));
        assert!(st.soc.p(v[1]).memory.iter().any(|m| m.act == Deed::Vanished && m.to == id), "whoever saw it does not forget it");
        let to = st.soc.clock.t + 2.0 * 1440.0;
        st.soc.advance(to);
        let q = st.soc.p(id);
        assert!(q.need.food == was.need.food && q.alive() && st.soc.errands[id as usize].is_none(), "somebody has been living their life for them");
        let c = st.soc.clock;
        let out = Vec3::new(9.5, 64.0, 9.5);
        assert_eq!(st.let_out(0, out, 1.0), Some(id));
        let a = st.get(id).expect("out again");
        assert!((a.pos - out).length() < 0.6 && a.dizzy > 0.0 && !a.plan.is_empty());
        assert!((st.soc.p(id).age(&c) - was.age(&c)).abs() < 0.2 && st.canister.is_empty() && !st.kept(id));
        assert!(st.events.iter().any(|e| matches!(e, Event::Popped { who, .. } if *who == id)));
        // and they go on from there
        for _ in 0..400 {
            st.tick(0.05);
        }
        assert!(st.soc.errands[id as usize].is_some() && st.soc.p(id).alive());
    }

    /// On paving half a block high, up against a wall, in a corner; and nowhere at all.
    #[test]
    fn there_is_nearly_always_room() {
        use crate::world::block::{shape, st as cut, OAK};
        let mut st = Stage::new(world(5), floor());
        let half = cut(OAK, shape::SLAB);
        for x in 0..16 {
            for z in 0..12 {
                space::put(&st.store, x, 64, z, half);
                if x > 6 {
                    for y in 64..68 {
                        space::put(&st.store, x, y, z, OAK);
                    }
                }
            }
        }
        let on = st.room_for(Vec3::new(3.2, 64.5, 4.7)).expect("on half a block");
        assert!((on - Vec3::new(3.2, 64.52, 4.7)).length() < 0.02, "{on}");
        let wall = st.room_for(Vec3::new(6.95, 64.5, 4.5)).expect("against a wall");
        assert!((wall.x - 6.68).abs() < 0.01 && (wall.y - 64.52).abs() < 0.01, "{wall}");
        // looking at the wall itself, a stride up it: beside it, on the floor
        let up = st.room_for(Vec3::new(7.1, 65.4, 4.5)).expect("beside the wall");
        assert!(up.x < 7.0 && (up.y - 64.52).abs() < 0.01, "{up}");
        assert!(st.room_for(Vec3::new(10.5, 65.0, 6.5)).is_none(), "inside solid oak");
    }

    #[test]
    fn room_for_so_many() {
        let (mut st, v) = some(ROOM + 1);
        assert!(!st.draw_in(PLAYER) && !st.draw_in(0));
        for id in &v[..ROOM] {
            assert!(st.draw_in(*id));
        }
        assert!(!st.draw_in(v[ROOM]), "the jar is full");
        assert!(st.let_out(ROOM, Vec3::ZERO, 0.0).is_none());
        // the third comes out, and the rest keep their places
        assert_eq!(st.let_out(2, Vec3::new(5.0, 64.0, 5.0), 0.0), Some(v[2]));
        assert_eq!(st.canister.iter().map(|c| c.who).collect::<Vec<_>>(), [&v[..2], &v[3..ROOM]].concat());
        assert!(st.draw_in(v[ROOM]));
    }
}
