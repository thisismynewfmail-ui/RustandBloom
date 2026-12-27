//! From one town to the next without walking every step of it.
//!
//! The player can set out for any town they have once been to. It takes as long as it would on
//! foot; the world goes on meanwhile, whoever goes with them arrives with them, and they arrive
//! as tired and as hungry as one is after such a day, though nobody starves between two towns.
//! With creative mode on, every town on the chart will do, and it takes no time.

use super::live::{Bound, React};
use super::mind::Goal;
use super::person::{Id, *};
use super::stage::*;
use super::tidings::Tone;
use crate::civ::history::Kind;
use glam::Vec3;

/// Metres of country behind one after an hour of the world.
const PACE: f32 = 520.0;
/// How much of each need there is still left in somebody who has just come in from the road,
/// unless they had less when they left.
const LEFT: f32 = 0.30;
/// Whoever is this near is coming along.
const TOGETHER: f32 = 48.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Trip {
    pub place: u16,
    pub name: String,
    pub metres: f32,
    pub hours: f32,
}

impl Stage {
    pub fn been_to(&self, place: u16) -> bool {
        self.soc.been.contains(&place)
    }

    /// Notice where one is. A town one sets foot in can be found again.
    pub(super) fn set_foot(&mut self) {
        let c = self.you.pos;
        let Some(place) = self.soc.land.town_at(c.x as i32, c.z as i32).map(|t| t.place) else { return };
        if self.been_to(place) {
            return;
        }
        let s = &self.soc.land.history.places[place as usize];
        let (name, dead) = (s.name.clone(), s.ended.is_some() || s.kind == Kind::Works);
        let first = self.soc.been.is_empty();
        self.soc.been.push(place);
        if !first && !dead {
            self.toast(Tone::Word, format!("{name} is on your map now. You can travel back here from anywhere."));
        }
    }

    /// What it would take to get there, or why it cannot be done.
    pub fn trip(&self, place: u16) -> Result<Trip, String> {
        let free = self.creative || self.god;
        let s = self.soc.land.history.places.get(place as usize).ok_or("There is no such place.")?;
        let me = self.soc.p(PLAYER);
        let c = self.you.pos;
        let here = self.soc.land.town_at(c.x as i32, c.z as i32).is_some_and(|t| t.place == place);
        if here {
            return Err("You are there already.".into());
        }
        if !free && !self.been_to(place) {
            return Err("You have never been there. The first time, one has to walk.".into());
        }
        if !free && (s.ended.is_some() || s.kind == Kind::Works) {
            return Err("Nobody goes there twice.".into());
        }
        if !me.alive() || !me.body.conscious() || !self.you.here {
            return Err("Not now.".into());
        }
        if self.live.iter().flatten().any(|a| matches!(a.react, React::Fight { foe: PLAYER, .. } | React::Arrest { who: PLAYER, .. })) || self.herd.iter().any(|b| b.grab == PLAYER) {
            return Err("Not with somebody after you.".into());
        }
        if self.leashes.iter().any(|l| l.held) {
            return Err("Not with somebody on a chain. Let go of it first.".into());
        }
        let metres = (s.x as f32 - c.x).hypot(s.z as f32 - c.z);
        Ok(Trip { place, name: s.name.clone(), metres, hours: if free { 0.0 } else { (metres / PACE).clamp(0.25, 18.0) } })
    }

    /// Whoever would come along.
    pub fn company(&self) -> Vec<Id> {
        let c = self.you.pos;
        let along = |p: &&Person| {
            p.follows == PLAYER && p.alive() && !self.kept(p.id) && match self.get(p.id) {
                Some(a) => a.bound == Bound::Free && (a.pos - c).length() < TOGETHER,
                None => (Vec3::from(self.soc.whereabouts(p.id)) - c).length() < TOGETHER,
            }
        };
        self.soc.people.iter().skip(2).filter(along).map(|p| p.id).collect()
    }

    /// Go there. Returns where one arrives.
    pub fn set_out_for(&mut self, place: u16) -> Result<(Trip, Vec3), String> {
        let t = self.trip(place)?;
        let s = &self.soc.land.history.places[place as usize];
        let (x, z) = (s.x, s.z);
        let at = self.soc.land.street_by(x, z).map_or_else(|| Vec3::new(x as f32 + 0.5, self.soc.land.level(x as f32, z as f32), z as f32 + 0.5), Vec3::from);
        let with = self.company();
        if t.hours > 0.0 {
            // nobody bleeds to death on the way either, but they do bleed
            let feels = self.air();
            self.body_through(t.hours, 0.2, feels);
        }
        self.hours_go_by(t.hours);
        if t.hours > 0.0 {
            let was = self.me().need;
            let ph = self.me().pheno();
            super::mind::spend(self.me(), &ph, Goal::Stroll, t.hours);
            // there are wells on the way, and orchards, and hedges
            let m = self.me();
            let floor = |now: f32, was: f32| now.max(was.min(LEFT));
            let (n, w) = (&mut m.need, was);
            for (n, w) in [(&mut n.food, w.food), (&mut n.water, w.water), (&mut n.sleep, w.sleep), (&mut n.relief, w.relief), (&mut n.wash, w.wash), (&mut n.company, w.company), (&mut n.fun, w.fun), (&mut n.comfort, w.comfort), (&mut n.safety, w.safety), (&mut n.purpose, w.purpose)] {
                *n = floor(*n, w);
            }
        }
        self.me().at = at.into();
        self.you.pos = at;
        self.gather(with);
        self.set_foot();
        Ok((t, at))
    }
}

#[cfg(test)]
mod tests {
    use super::super::live::Live;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;

    fn stage() -> (Stage, u16, u16) {
        let mut st = Stage::new(world(5), floor());
        let v: Vec<u16> = st.soc.land.history.places.iter().filter(|p| p.ended.is_none() && matches!(p.kind, Kind::Town | Kind::Village | Kind::Capital)).map(|p| p.id).collect();
        let s = st.soc.land.history.places[v[0] as usize].clone();
        st.you.pos = Vec3::new(s.x as f32, 70.0, s.z as f32);
        st.you.here = true;
        st.me().died = None;
        (st, v[0], v[1])
    }

    #[test]
    fn one_goes_back_to_where_one_has_been() {
        let (mut st, here, there) = stage();
        st.set_foot();
        assert!(st.been_to(here) && !st.been_to(there));
        assert!(!st.events.iter().any(|e| matches!(e, Event::Toast(..))), "nobody has to be told where they began");
        assert!(st.trip(here).is_err() && st.trip(there).is_err() && st.trip(u16::MAX).is_err());
        st.soc.been.push(there);
        let t = st.trip(there).expect("known");
        assert!(t.metres > 100.0 && t.hours > 0.2, "{t:?}");
        // hungry already, and not made much hungrier than that
        st.me().need.food = 0.2;
        st.me().need.water = 0.9;
        let was = st.soc.clock.t;
        let (_, at) = st.set_out_for(there).expect("nothing in the way");
        assert!((st.soc.clock.t - was - t.hours as f64 * 60.0).abs() < 1.0, "it takes as long as it takes");
        assert_eq!(st.soc.land.map_at(at.x as i32, at.z as i32).map(|t| t.place), Some(there));
        assert_eq!(st.soc.p(PLAYER).at, <[f32; 3]>::from(at));
        let n = st.soc.p(PLAYER).need;
        assert!((n.food - 0.2).abs() < 1e-3 && (0.29..0.9).contains(&n.water), "{n:?}");
    }

    #[test]
    fn not_with_somebody_after_one() {
        let (mut st, _, there) = stage();
        st.soc.been.push(there);
        let at = st.you.pos;
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && p.adult(&c) && p.role != Role::Stock }).expect("somebody");
        st.live.push(Some(Box::new(Live::new(id, at + Vec3::X * 5.0, 0.0, 1.7, 3))));
        st.at.insert(id, 0);
        st.soc.live.insert(id);
        assert!(st.trip(there).is_ok());
        st.get_mut(id).expect("there").react = React::Fight { foe: PLAYER, t: 0.5 };
        assert!(st.trip(there).is_err());
        // as somebody one has asked along they come too, and stay with one
        st.get_mut(id).expect("there").react = React::Follow { who: PLAYER };
        st.soc.p_mut(id).follows = PLAYER;
        assert_eq!(st.company(), [id]);
        let (_, to) = st.set_out_for(there).expect("nobody minds");
        assert!((Vec3::from(st.soc.whereabouts(id)) - to).length() < 3.0, "left behind");
        st.put_here(id, to);
        assert_eq!(st.get(id).expect("with one").react, React::Follow { who: PLAYER }, "and wandered off");
    }

    /// In creative mode the whole chart is open, and no time goes by.
    #[test]
    fn anywhere_at_once() {
        let (mut st, _, there) = stage();
        st.creative = true;
        let was = st.soc.clock.t;
        let (t, _) = st.set_out_for(there).expect("anywhere");
        assert!(t.hours == 0.0 && st.soc.clock.t == was);
    }
}
