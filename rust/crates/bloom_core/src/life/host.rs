//! Looking out of somebody else's eyes.
//!
//! The gardener may leave their own body where it stands and see the world as somebody else sees it, for as long as they like: a minute, or all night with
//! nobody at the screen ([`Stage::look_out_of`]). Whoever it is does not know, and nothing about them is otherwise for it.
//!
//! Everything that is only there for whoever looks at it goes by where the player is (`You::pos`): the ground that is loaded, whoever is on the stage, the
//! animals in the fields, the lamps in the windows, the doors that are minded. So as long as it lasts, that is where *they* are ([`Stage::ride_along`]), step by
//! step, wherever they go: down the street, over the hills with a party, into the works in the grip of a machine. When nobody has a body for them just now,
//! because they are out in the diary, it is where the diary has them, and they are given one as soon as there is ground to stand on.
//!
//! The player themselves is not there meanwhile (`You::here`): nobody sees them, nothing befalls them, they neither tire nor starve, and hear no news. They stand
//! where they stood, and when they come back ([`Stage::back_to_oneself`]) that is where they are, and whoever went about with them is beside them. A world that is
//! put away meanwhile has them standing there.
//!
//! What there is to see depends on whose eyes they are and what has become of them ([`Sight`]): shut, for whoever sleeps; nothing at all, for one of those who were
//! made and has been switched off; the inside of a bag. And if they die, that is the last that is seen from there, and one stays with it until one goes.

use super::live::dir_of;
use super::mind::Goal;
use super::person::{Id, PLAYER};
use super::stage::Stage;
use glam::Vec3;

/// What those eyes are doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sight {
    #[default]
    Open,
    /// asleep, or out cold
    Shut,
    /// switched off: there is nobody in
    Dark,
    /// in a bag, or a capsule: it is dark, and one hears a little
    Bag,
    /// out in the diary, and the ground is not there yet, or they are where nobody can be put
    Away,
    Dead,
}
impl Sight {
    pub fn text(self) -> &'static str {
        ["open", "shut", "dark", "bag", "away", "dead"][self as usize]
    }
}

/// Where they are, and which way they look.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct View {
    pub who: Id,
    pub pos: Vec3,
    pub eye: Vec3,
    pub look: Vec3,
    pub yaw: f32,
    pub sight: Sight,
    /// they have a body that can be seen
    pub near: bool,
    /// how long, in real seconds, somebody has been looking out of them; and since when they have had no body
    pub since: f32,
    pub gone: f32,
}
/// Whoever is being looked out of, and what the player left behind for it.
#[derive(Clone, Debug, Default)]
pub struct Host {
    pub view: View,
    /// whoever went about with the player
    with: Vec<Id>,
}

impl Stage {
    /// Whose eyes the world is being seen with; nobody's, if it is the player's own.
    pub fn host(&self) -> Id {
        self.host.as_ref().map_or(0, |h| h.view.who)
    }
    /// Is anybody looking: the player from where they stand, or somebody else in their place?
    pub fn looked_at(&self) -> bool {
        self.you.here || self.host.is_some()
    }
    /// What is to be seen from there just now.
    pub fn host_view(&self) -> Option<View> {
        self.host.as_ref().map(|h| h.view)
    }

    /// See the world with those eyes from now on. If not, why not.
    pub fn look_out_of(&mut self, id: Id) -> Result<(), String> {
        let Some(q) = self.soc.people.get(id as usize).filter(|_| id > PLAYER && id < super::beast::BEAST0) else { return Err("There is nobody there to look out of.".into()) };
        let given = q.given.clone();
        if !q.alive() {
            return Err(format!("{given} is dead. There is nothing to be seen from there."));
        }
        if self.host.is_none() {
            // ---- can one leave oneself standing here?
            if self.trip.is_some() {
                return Err("Not on the road. Get there first.".into());
            }
            if self.herd.iter().any(|b| b.grab == PLAYER) {
                return Err("Something has hold of you.".into());
            }
            if self.ridden().is_some() || self.soc.fleet.mine.is_some() {
                return Err("Get out of what you are sitting in first.".into());
            }
            // (nobody holds on to a chain, or a rod, with nobody in)
            let hand = self.you.hand;
            for l in self.leashes.iter_mut().filter(|l| l.held) {
                (l.held, l.end) = (false, hand);
            }
            self.line = None;
            let with = self.company();
            // (where they stand is where they are, whatever else goes by it)
            if self.you.here {
                let (at, yaw) = (self.you.pos.into(), self.you.yaw);
                let me = self.soc.p_mut(PLAYER);
                (me.at, me.yaw) = (at, yaw);
            }
            self.host = Some(Box::new(Host { with, ..Default::default() }));
        }
        let h = self.host.as_mut().expect("just made");
        h.view = View { who: id, ..Default::default() };
        self.look_in_upon(id);
        self.ride_along(0.0);
        self.look_again();
        Ok(())
    }
    /// Back behind one's own eyes. Where that is, and which way one looked.
    pub fn back_to_oneself(&mut self) -> Option<(Vec3, f32)> {
        let h = self.host.take()?;
        self.look_in_upon(0);
        let me = self.soc.p(PLAYER);
        let (at, yaw) = (Vec3::from(me.at), me.yaw);
        self.you.pos = at;
        self.you.eye = at + Vec3::Y * self.you.tall * 0.925;
        self.you.vel = Vec3::ZERO;
        // (whoever had been with them has waited; or they have been about their own business, and have come back)
        let with: Vec<Id> = h.with.into_iter().filter(|i| { let q = self.soc.p(*i); q.alive() && q.follows == PLAYER && !self.kept(*i) && self.get(*i).is_none_or(|a| (a.pos - at).length() > 60.0) }).collect();
        for i in &with {
            self.dismiss(*i);
        }
        self.gather(with);
        self.look_again();
        Some((at, yaw))
    }

    /// Whoever is being looked out of has moved: and everything that goes by where the player is goes by where they are. (At the beginning of every step, and of every
    /// look round while the world stands still.)
    pub fn ride_along(&mut self, dt: f32) {
        let Some(h) = self.host.as_ref() else { return };
        let id = h.view.who;
        let q = self.soc.p(id);
        let dark = q.droid.as_ref().is_some_and(|d| !d.on || d.boot > 0.0);
        let bag = self.kept(id) || q.droid.as_ref().is_some_and(|d| matches!(d.berth, crate::droid::Berth::Bagged(_)));
        let line = q.droid.as_ref().is_some_and(|d| d.berth.line().is_some());
        let out = q.alive() && !q.body.conscious();
        let e = self.soc.errands.get(id as usize).and_then(|e| e.as_ref());
        let asleep = e.is_some_and(|e| e.goal == Goal::Sleep);
        let mut v = h.view;
        match self.get(id) {
            Some(a) => {
                (v.pos, v.eye, v.look, v.yaw, v.near) = (a.pos, a.eye(), a.look(), a.yaw + a.head, true);
                v.sight = if !q.alive() { Sight::Dead } else if dark { Sight::Dark } else if bag { Sight::Bag } else if out || asleep && a.arrived && a.anchored { Sight::Shut } else { Sight::Open };
                v.gone = 0.0;
            }
            None => {
                let at = Vec3::from(self.soc.whereabouts(id));
                // (in the country the diary goes as the crow flies, and through the hills)
                let y = if e.is_some_and(|e| self.soc.clock.t < e.arrive) && self.soc.land.lot_at(at.x as i32, at.z as i32).is_none() { self.soc.land.level(at.x, at.z).max(at.y.min(self.soc.land.level(at.x, at.z) + 3.0)) } else { at.y };
                v.pos = Vec3::new(at.x, y, at.z);
                v.eye = v.pos + Vec3::Y * 1.58;
                let on = e.map(|e| Vec3::from(e.to) - Vec3::from(e.from)).map(|d| Vec3::new(d.x, 0.0, d.z)).filter(|d| d.length() > 2.0);
                v.look = on.map_or(dir_of(q.yaw), |d| d.normalize());
                v.yaw = super::live::yaw_of(v.look);
                v.near = false;
                v.sight = if !q.alive() { Sight::Dead } else if bag { Sight::Bag } else if dark { Sight::Dark } else if line { Sight::Open } else { Sight::Away };
                v.gone += dt;
            }
        }
        v.since += dt;
        self.host.as_mut().expect("just looked").view = v;
        let y = &mut self.you;
        (y.pos, y.eye, y.look, y.yaw, y.vel) = (v.pos, v.eye, v.look.normalize_or(Vec3::NEG_Z), v.yaw, Vec3::ZERO);
        (y.here, y.in_talk, y.drawn, y.arm, y.drive, y.seat, y.crouch, y.noise) = (false, false, false, None, None, false, false, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::super::stage::You;
    use super::*;
    use crate::llm::brain::tests::staged;
    use crate::time::{DAY, HOUR};

    /// One looks out of somebody, and everything goes by where they are; nothing befalls oneself; and one is back where one was.
    #[test]
    fn there_and_back() {
        let (mut st, v) = staged(3);
        let id = v[0];
        let me = st.you.clone();
        st.soc.p_mut(PLAYER).need.food = 0.6;
        let friend = v[2];
        st.soc.p_mut(friend).follows = PLAYER;
        st.tick(0.05);
        st.look_out_of(id).expect("they are there");
        assert_eq!((st.host(), st.brain.agents.watched), (id, id));
        assert!(!st.you.here && st.shade(PLAYER).is_none() || { st.you = me.clone(); st.tick(0.05); st.shade(PLAYER).is_none() }, "nobody sees the player");
        // the thread that drives it hands over the player's own place every step, as if they were there
        for i in 0..40 {
            if let Some(a) = st.get_mut(id) { a.pos.x += 0.1; a.busy_with_you = false; }
            st.you = You { pos: me.pos, ..me.clone() };
            st.tick(0.05);
            let a = st.get(id).expect("they keep their body").pos;
            assert!((st.you.pos - a).length() < 1.0 && !st.you.here, "step {i}: {} and {a}", st.you.pos);
        }
        let w = st.host_view().expect("somebody is looked out of");
        assert!(w.near && w.sight == Sight::Open && w.since > 1.0 && (w.eye.y - w.pos.y) > 0.5);
        assert!((st.soc.p(PLAYER).need.food - 0.6).abs() < 1e-3, "the player does not starve meanwhile");
        assert_eq!(st.soc.p(PLAYER).at, <[f32; 3]>::from(me.pos));
        // what is said there stands in the log of whoever is looked out of, even if no model is their mind
        st.words_pass(v[1], id, "Mind the step.", 0.5, None, crate::llm::agent::Via::Aloud);
        assert!(st.brain.agents.get(id).is_some_and(|a| !a.kept && a.talk.iter().any(|l| l.text == "Mind the step.")));
        // ---- into somebody else, and from there back
        st.look_out_of(v[1]).expect("from one to the next");
        assert!(st.brain.agents.get(id).is_none(), "nothing is kept of whoever was only looked in upon");
        let (at, _) = st.back_to_oneself().expect("back");
        assert!((at - me.pos).length() < 1e-3 && st.host() == 0 && st.brain.agents.is_empty() && st.back_to_oneself().is_none());
        st.you = me.clone();
        st.tick(0.05);
        assert!(st.you.here && st.shade(PLAYER).is_some() && st.soc.p(friend).follows == PLAYER);
    }

    /// Wherever they go, one goes with them: off the stage and into the diary, to the other end of the country, and out of this world.
    #[test]
    fn wherever_they_go() {
        let (mut st, v) = staged(2);
        let id = v[0];
        let me = st.you.clone();
        st.look_out_of(id).expect("there");
        // ---- taken a long way off, where there is no ground yet
        st.dismiss(id);
        let t = st.soc.clock.t;
        let to = [4000.0, 70.0, -3000.0];
        st.soc.errands[id as usize] = Some(super::super::mind::Errand { goal: Goal::Explore, lot: None, spot: u16::MAX, with: 0, set_out: t, arrive: t + 40.0, until: t + 900.0, from: [3.0, 64.0, 3.0], to, why: "to see".into(), task: 0, haste: false });
        st.soc.live.remove(&id);
        st.you = me.clone();
        st.soc.clock.t += 20.0;
        st.ride_along(0.05);
        let w = st.host_view().expect("still");
        assert!(w.sight == Sight::Away && !w.near && (w.pos.x - 2000.0).abs() < 30.0 && w.look.x > 0.7, "{w:?}");
        assert!((st.you.pos.x - w.pos.x).abs() < 0.1 && !st.you.here && w.gone > 0.0);
        // ---- and if they die there, one is told, and stays
        st.soc.p_mut(id).died = Some(t);
        st.ride_along(0.05);
        assert_eq!(st.host_view().map(|v| v.sight), Some(Sight::Dead));
        assert!(st.back_to_oneself().is_some());
        // nobody looks out of the dead, nor out of themselves
        assert!(st.look_out_of(id).unwrap_err().contains("dead") && st.look_out_of(PLAYER).is_err() && st.look_out_of(super::super::beast::BEAST0 + 4).is_err());
    }

    /// Whoever sleeps has their eyes shut; whoever was made and is off sees nothing at all.
    #[test]
    fn eyes_that_are_shut() {
        use super::super::made::Draft;
        use crate::droid::Class;
        let (mut st, v) = staged(1);
        let id = v[0];
        st.soc.clock.t = (st.soc.clock.t / DAY).floor() * DAY + 23.5 * HOUR;
        let t = st.soc.clock.t;
        st.look_out_of(id).expect("there");
        st.soc.errands[id as usize] = Some(super::super::mind::Errand { goal: Goal::Sleep, lot: None, spot: u16::MAX, with: 0, set_out: t, arrive: t, until: t + 400.0, from: [3.0, 64.0, 3.0], to: [3.0, 64.0, 3.0], why: "late".into(), task: 0, haste: false });
        let a = st.get_mut(id).expect("there");
        (a.arrived, a.anchored) = (true, true);
        st.ride_along(0.05);
        assert_eq!(st.host_view().map(|v| v.sight), Some(Sight::Shut));
        let juno = st.soc.make_android(&Draft::new(Class::Nandroid, super::super::person::Role::None, 0, 2), [4.0, 64.0, 4.0]);
        st.put_here(juno, Vec3::new(4.0, 64.0, 4.0));
        st.look_out_of(juno).expect("there");
        assert_eq!(st.host_view().map(|v| v.sight), Some(Sight::Open));
        st.soc.switch_android(juno, false, id);
        st.ride_along(0.05);
        assert_eq!(st.host_view().map(|v| v.sight), Some(Sight::Dark));
    }
}
