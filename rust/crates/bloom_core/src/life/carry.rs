//! The hand that has somebody in it, or a piece of somebody.
//!
//! What can be done with a cup or a loaf that one is holding is said in `handle`, and with a weapon in `wield`. This is the
//! same for whatever comes off an android, and for whoever is nothing but a head. All that is decided here is *where* it goes
//! when it is let go of just here: down on what one is looking at, into a thing that has a place for it, or onto a body that
//! lacks it. What becomes of it then, whose it is and who minds is said where it belongs (`berth`, `works`).
//!
//! One has somebody between one's hands for as long as that place on the belt is chosen in which their ticket lies
//! (`Stack::locked`). Whoever takes anything else in the hand has put them in the bag, where it is dark.

use super::hands::{Aim, Box_, BELT};
use super::handle::rest_on;
use super::person::{Id, PLAYER};
use super::space;
use super::stage::{Event, Stage};
use crate::droid::{Berth, Change, Droid, Lump, Past, Seat, Wont};
use crate::world::berths;
use crate::world::chunk::Reader;
use crate::world::props::Prop;
use glam::Vec3;

/// As far as one reaches with something in both hands, metres; and with a boot.
const REACH: f32 = 3.4;
const BOOT: f32 = 2.4;

/// Where something goes that is let go of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Onto {
    /// down, there
    Down(Vec3),
    /// into a piece of furniture, in such a place of it
    In(u32, u8),
    /// onto somebody, at such a socket
    Fit(Id, Seat),
    /// a head, onto a body that lies there and has none: the number of the thing (`Thing::id`)
    Crown(u32),
    /// onto a rack, in a house of one's own or where one works: it is with the goods there, town and lot
    Hang(u16, u16),
}
impl Onto {
    /// What the key for it says.
    pub fn text(self) -> &'static str {
        match self {
            Onto::Down(_) => "Put it down",
            Onto::In(..) => "Put it in",
            Onto::Fit(_, Seat::Torso) => "Put it under the head",
            Onto::Fit(..) => "Fit it on",
            Onto::Crown(_) => "Put it on that body",
            Onto::Hang(..) => "Hang it up",
        }
    }
}

/// Which socket is meant: the one that is pointed at, if it is free and the pointing is plain; or else wherever it goes.
fn meant(d: &Droid, l: &Lump, side: f32) -> Result<Seat, Wont> {
    let near = match (l.seat().arm(), l.seat().leg(), side < 0.0) { (true, _, true) => Some(Seat::ArmL), (true, _, _) => Some(Seat::ArmR), (_, true, true) => Some(Seat::LegL), (_, true, _) => Some(Seat::LegR), _ => None };
    near.filter(|s| side.abs() > 0.35 && d.would(l, *s).is_ok()).map_or_else(|| d.place_for(l), Ok)
}

impl Stage {
    /// The piece of somebody that is in the player's hand, if there is one. (A head with somebody in it is one as well.)
    pub fn part_in_hand(&self) -> Option<&Lump> {
        self.stack_in_hand()?.lump.as_deref()
    }

    /// Something flat to put it on, just where one is looking: the ground, a table, the lid of whatever is there, or the foot
    /// of a wall.
    fn flat(&self, a: &Aim, l: &Lump) -> Option<Vec3> {
        let (lo, hi) = l.bulk();
        let r = (hi.x - lo.x).min(hi.z - lo.z) * 0.5;
        match a {
            Aim::Prop { prop, at, dist } if *dist < REACH => {
                let top = space::prop_box(prop)[4];
                rest_on(prop, *at, r).or((at.y > top - 0.04).then_some(Vec3::new(at.x, top, at.z)))
            }
            Aim::Block { at, normal, dist, .. } if normal.y > 0.5 && *dist < REACH + 0.8 => Some(*at),
            Aim::Block { at, normal, dist, .. } if normal.y > -0.5 && *dist < REACH => {
                let p = *at + *normal * (r + 0.10);
                let store = self.store.clone();
                let (h, _) = space::footing(&mut Reader::new(&store), p.x, p.y, p.z);
                (p.y - h < 2.4 && h <= p.y + 0.1).then_some(Vec3::new(p.x, h, p.z))
            }
            _ => None,
        }
    }

    /// Whose goods it would be with, hung up on that: in a house of one's own, or where one works. (On anybody else's rack one hangs
    /// nothing up without a word: that is a sale, or a present, and there are pages for those.)
    fn rack_for(&self, prop: &Prop, l: &Lump) -> Option<(u16, u16)> {
        let at = self.soc.land.lot_at(prop.pos[0].floor() as i32, prop.pos[2].floor() as i32)?;
        let me = self.soc.p(PLAYER);
        let mine = self.soc.lots.get(&at).is_some_and(|f| f.owner == PLAYER) || me.home.is_some_and(|h| (h.town, h.lot) == at) || me.post.is_some_and(|h| (h.town, h.lot) == at);
        (mine && l.limb.soul == 0 && berths::hangs(prop.kind).is_some_and(|s| s.kind() == l.seat().kind())).then_some(at)
    }

    /// Where that would go which is in the hand, let go of just here. Nothing, if there is nowhere, or it is no piece of
    /// anybody; and in words why not, if it is plain what is meant and it will not go.
    pub fn onto(&self, a: &Aim) -> Option<Result<Onto, String>> {
        let l = self.part_in_hand()?;
        let who = l.limb.soul;
        match a {
            Aim::Prop { prop, at, dist } if who != 0 && *dist < REACH && berths::sockets(prop.kind) > 0 => {
                let there = self.whoever_is_in(prop.id);
                let far = |i: &u8| (Vec3::from(berths::placed(prop, *i).translation) + Vec3::Y * berths::HEAD.y * 0.5 - *at).length();
                let free = (0..berths::sockets(prop.kind) as u8).filter(|i| there.iter().all(|(j, _)| i != j)).min_by(|a, b| far(a).total_cmp(&far(b)));
                return Some(free.map(|i| Onto::In(prop.id, i)).ok_or_else(|| "There is somebody in it already.".into()));
            }
            Aim::Prop { prop, dist, .. } if *dist < REACH && self.rack_for(prop, l).is_some() => return self.rack_for(prop, l).map(|(t, l)| Ok(Onto::Hang(t, l))),
            Aim::Thing { id, dist } if who != 0 && *dist < REACH => {
                let body = self.things.iter().find(|t| t.id == *id)?.stack.lump.as_deref()?;
                if body.seat() == Seat::Torso {
                    let d = self.soc.p(who).droid.as_ref()?;
                    return Some(d.would(body, Seat::Torso).map(|_| Onto::Crown(*id)).map_err(|w| w.text().into()));
                }
            }
            Aim::Person { id, dist, side, .. } if who == 0 && *dist < REACH => {
                let d = self.soc.p(*id).droid.as_ref()?;
                return Some(meant(d, l, *side).map(|s| Onto::Fit(*id, s)).map_err(|w| w.text().into()));
            }
            _ => {}
        }
        self.flat(a, l).map(|at| Ok(Onto::Down(at)))
    }

    /// It is let go of there. `turn` is which way whoever does it is facing: whatever has a face is set down looking at them.
    /// Says where it went; or in a whole sentence why it did not; or nothing at all, when there was nothing to be done.
    pub fn hand_on(&mut self, a: &Aim, turn: f32) -> Option<Result<Onto, String>> {
        let what = match self.onto(a)? { Ok(o) => o, no => return Some(no) };
        let (slot, who) = (self.you.slot, self.part_in_hand()?.limb.soul);
        let done = match what {
            Onto::Down(at) if who != 0 => self.set_down(PLAYER, who, at, turn + std::f32::consts::PI),
            Onto::Down(at) => {
                let s = self.me().bag.slots.get_mut(slot).and_then(|s| s.take())?;
                self.drop_at(s, at + Vec3::Y * 0.02, Vec3::ZERO);
                if let Some(t) = self.things.last_mut() {
                    t.yaw = turn;
                }
                Ok(())
            }
            Onto::In(prop, i) => self.put_in(PLAYER, who, prop, Some(i)),
            Onto::Fit(id, s) => self.fit_part(PLAYER, id, s, slot),
            Onto::Crown(t) => self.crown(who, t),
            Onto::Hang(t, l) => {
                let s = self.me().bag.slots.get_mut(slot).and_then(|s| s.take())?;
                match self.open_box(Box_::Lot(t, l)).add(s) {
                    None => Ok(()),
                    back => {
                        self.me().bag.slots[slot] = back;
                        Err("There is no room left for it here.".into())
                    }
                }
            }
        };
        if let Err(why) = done {
            return Some(Err(why));
        }
        let at = match what { Onto::Down(at) => at, _ => self.you.hand };
        self.events.push(Event::Sound { name: if matches!(what, Onto::Down(_)) { "tick" } else { "servo" }, at, loud: 0.45 });
        Some(Ok(what))
    }
    /// A head goes on a body that has been lying there without one. What is fitted to that comes with it; and whoever it is gets
    /// up, if there is anything to get up on.
    fn crown(&mut self, who: Id, thing: u32) -> Result<(), String> {
        self.may_touch(PLAYER, who)?;
        let gone = || "It is not there any more.".to_string();
        let t = self.things.iter().find(|t| t.id == thing).ok_or_else(gone)?;
        let (l, at, yaw) = (t.stack.lump.as_deref().copied().ok_or_else(gone)?, t.pos, t.yaw);
        self.soc.p(who).droid.as_ref().ok_or_else(gone)?.would(&l, Seat::Torso).map_err(|w| w.text().to_string())?;
        self.set_down(PLAYER, who, at, yaw)?;
        let when = self.soc.clock.t;
        if let Some(d) = self.soc.p_mut(who).droid.as_deref_mut() {
            d.fit(l, Seat::Torso).map_err(|w| w.text().to_string())?;
            d.remember(Past { when, what: Change::Fitted, seat: Some(Seat::Torso), limb: Some(l.limb), by: PLAYER });
        }
        self.things.retain(|t| t.id != thing);
        self.refit(who);
        Ok(())
    }

    /// Whom one would take up who points there: somebody who is only a head, or a head on a trunk, and lies about, or is in
    /// something that has a place for one.
    pub fn takes_up(&self, a: &Aim) -> Option<Id> {
        let id = match a {
            Aim::Person { id, dist, .. } if *dist < REACH => *id,
            Aim::Prop { prop, at, dist } if *dist < REACH && berths::sockets(prop.kind) > 0 => {
                let far = |i: u8| (Vec3::from(berths::placed(prop, i).translation) + Vec3::Y * berths::HEAD.y * 0.5 - *at).length();
                self.whoever_is_in(prop.id).into_iter().map(|(i, id)| (far(i), id)).min_by(|a, b| a.0.total_cmp(&b.0))?.1
            }
            _ => return None,
        };
        let p = self.soc.p(id);
        let d = p.droid.as_ref()?;
        (p.alive() && d.portable() && d.berth.bearer().is_none()).then_some(id)
    }

    /// Does something lie there that one could put one's boot to: a head with nothing under it, or a piece of somebody?
    pub fn bootable(&self, a: &Aim) -> bool {
        match a {
            Aim::Person { id, dist, .. } if *dist < BOOT => { let p = self.soc.p(*id); p.alive() && p.droid.as_ref().is_some_and(|d| d.torso.is_none() && d.berth == Berth::Free) }
            Aim::Thing { id, dist } if *dist < BOOT => self.things.iter().any(|t| t.id == *id && t.stack.lump.is_some()),
            _ => false,
        }
    }
    /// And there it goes.
    pub fn boot(&mut self, a: &Aim, dir: Vec3) -> Option<Result<(), String>> {
        if !self.bootable(a) {
            return None;
        }
        // (along the ground, whichever way one was looking down at it)
        let dir = Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::NEG_Z);
        match a {
            Aim::Person { id, .. } => Some(self.punt(PLAYER, *id, dir)),
            Aim::Thing { id, .. } => { let i = self.things.iter().position(|t| t.id == *id)?; Some(self.punt_thing(PLAYER, i, dir)) }
            _ => None,
        }
    }

    /// Where on somebody's person the ticket for one whom they carry is.
    fn ticket_of(&self, id: Id) -> Option<usize> {
        self.soc.p(PLAYER).bag.slots.iter().position(|s| s.as_ref().and_then(|s| s.lump.as_ref()).is_some_and(|l| l.limb.soul == id))
    }
    /// Whoever's ticket lies in the place on the belt that is chosen is between one's hands, and whomever else one carries is in the
    /// bag. `had` is who was there a moment ago: somebody who has only just been taken up is not put away again because something
    /// else happened to be chosen; it is the belt that is turned to them. Says whom one has, and which place is chosen now.
    pub fn mind_the_hand(&mut self, slot: usize, had: Option<Id>) -> (Option<Id>, usize) {
        let have = self.in_hand(PLAYER);
        if let Some(h) = have.filter(|h| Some(*h) != had) {
            let Some(i) = self.ticket_of(h) else { return (Some(h), slot) };
            if i < BELT {
                return (Some(h), i);
            }
            let v = &mut self.me().bag.slots;
            let to = if v.get(slot).is_some_and(|s| s.is_none()) { slot } else { (0..BELT.min(v.len())).find(|k| v[*k].is_none()).unwrap_or(slot) };
            if to >= v.len() {
                return (Some(h), slot);
            }
            v.swap(i, to);
            return (Some(h), to);
        }
        let want = self.soc.p(PLAYER).bag.slots.get(slot).and_then(|s| s.as_ref()).and_then(|s| s.lump.as_ref()).map(|l| l.limb.soul).filter(|id| *id != 0);
        if want == have {
            return (have, slot);
        }
        if want.is_some() && want == had && have.is_none() {
            // they have been put in the bag from some page or other: then it is the belt that turns away, or they would be out again
            // before the bag was shut
            let v = &self.soc.p(PLAYER).bag.slots;
            let n = BELT.min(v.len()).max(1);
            let nobody = |k: &usize| v.get(*k).is_none_or(|s| s.as_ref().and_then(|s| s.lump.as_ref()).is_none_or(|l| l.limb.soul == 0));
            let round = || (1..n).map(|i| (slot + i) % n);
            let to = round().find(|k| v.get(*k).is_some_and(|s| s.is_none())).or_else(|| round().find(nobody));
            return (None, to.unwrap_or(slot));
        }
        if let Some(h) = have {
            let _ = self.stow(PLAYER, h);
        }
        (want.filter(|w| self.lift(PLAYER, *w).is_ok()), slot)
    }
}

#[cfg(test)]
mod tests {
    use super::super::item::{Bag, Stack, COAL};
    use super::super::made::tests::one;
    use super::super::person::Person;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::droid::{Class, Go};
    use crate::world::props::{p, Prop};

    /// A stage with a floor and the player on it, and somebody whole a step away who is theirs.
    fn stage(c: Class) -> (Stage, Id) {
        let mut st = Stage::new(world(5), floor());
        st.soc.people[PLAYER as usize].died = None;
        (st.you.here, st.you.pos, st.you.slot) = (true, Vec3::new(4.0, 64.0, 4.0), 0);
        st.me().bag = Bag::sized(36);
        let id = one(&mut st.soc, c);
        st.put_here(id, Vec3::new(5.4, 64.0, 4.0));
        st.soc.give_android(id, PLAYER);
        (st, id)
    }
    fn person(id: Id, side: f32) -> Aim {
        Aim::Person { id, at: Vec3::new(5.2, 65.0, 4.0), dist: 1.3, h: 0.7, side }
    }
    fn ground(x: f32, z: f32) -> Aim {
        Aim::Block { cell: (x as i32, 63, z as i32), next: (x as i32, 64, z as i32), state: crate::world::block::STONE, at: Vec3::new(x, 64.0, z), normal: Vec3::Y, dist: 1.8 }
    }
    /// How many limbs, bodies and heads there are, wherever they have got to.
    fn count(st: &Stage, id: Id) -> usize {
        let bag = |p: &Person| p.bag.iter().filter_map(|s| s.lump.as_ref()).map(|l| l.all().filter(|l| l.soul == 0).count()).sum::<usize>();
        st.soc.p(id).droid.as_ref().map_or(0, |d| d.all().count()) + bag(st.soc.p(PLAYER)) + st.things.iter().filter_map(|t| t.stack.lump.as_ref()).map(|l| l.all().count()).sum::<usize>()
    }

    /// An arm in the hand goes in at the shoulder that is pointed at; and down on the ground, where there is no shoulder. There are as
    /// many limbs in the world afterwards as before.
    #[test]
    fn an_arm_goes_where_one_points() {
        let (mut st, id) = stage(Class::Fembot);
        let all = count(&st, id);
        st.strip_part(PLAYER, id, Seat::ArmL, Some(0)).expect("off");
        st.strip_part(PLAYER, id, Seat::ArmR, Some(1)).expect("off");
        assert_eq!((count(&st, id), st.part_in_hand().map(|l| l.seat())), (all, Some(Seat::ArmL)));
        // (it is a left arm, and pointed at the right shoulder)
        assert_eq!(st.onto(&person(id, 0.9)), Some(Ok(Onto::Fit(id, Seat::ArmR))));
        assert_eq!(st.onto(&person(id, 0.1)), Some(Ok(Onto::Fit(id, Seat::ArmL))));
        assert_eq!(st.hand_on(&person(id, 0.1), 0.0), Some(Ok(Onto::Fit(id, Seat::ArmL))));
        assert!(st.part_in_hand().is_none() && st.soc.p(id).droid.as_ref().is_some_and(|d| d.has(Seat::ArmL)) && count(&st, id) == all);
        assert_eq!(st.onto(&person(id, 0.1)), None, "with nothing in the hand there is nothing to do");
        st.you.slot = 1;
        let Some(Ok(Onto::Down(at))) = st.hand_on(&ground(4.6, 4.4), 1.0) else { panic!("it stayed in the hand") };
        assert!((at - Vec3::new(4.6, 64.0, 4.4)).length() < 1e-4 && st.things.len() == 1 && count(&st, id) == all);
        // no socket closes on a broken one, and one is told so
        let mut l = st.things[0].stack.lump.as_deref().copied().expect("the arm");
        l.limb.grade = 0;
        st.me().bag.slots[1] = Some(Stack::part(l));
        assert!(matches!(st.hand_on(&person(id, 0.9), 0.0), Some(Err(why)) if why.contains("broken")) && st.part_in_hand().is_some());
        // and nobody who was born has a socket at all
        let born = (20..9000).find(|i| st.soc.p(*i).alive() && !st.soc.p(*i).made()).expect("somebody");
        assert_eq!(st.onto(&person(born, 0.9)), None);
    }

    /// A head is set down where one looks, and looks back; it goes into a shelf, in the place that is pointed at, and not where
    /// somebody is already; and onto a body that has none, which gets up.
    #[test]
    fn a_head_goes_down_and_in_and_on() {
        let (mut st, id) = stage(Class::Nandroid);
        let all = count(&st, id);
        st.strip_part(PLAYER, id, Seat::Torso, Some(4)).expect("off");
        st.lift(PLAYER, id).expect("up");
        let (who, slot) = st.mind_the_hand(0, None);
        st.you.slot = slot;
        assert_eq!((who, st.part_in_hand().map(|l| l.limb.soul)), (Some(id), Some(id)));
        let shelf = Prop { id: 77, kind: p::HEAD_SHELF, pos: [6.0, 64.0, 4.0], yaw: 0.0, culture: 2, tier: 2, seed: 1, fill: 1.0, owner: 0 };
        assert!(st.stand_prop(shelf.clone()));
        let at = Vec3::from(berths::placed(&shelf, 4).translation) + Vec3::Y * 0.2;
        let aim = Aim::Prop { prop: Box::new(shelf.clone()), at, dist: 1.5 };
        assert_eq!(st.hand_on(&aim, 0.0), Some(Ok(Onto::In(77, 4))));
        assert_eq!((st.whoever_is_in(77), st.in_hand(PLAYER), st.takes_up(&aim)), (vec![(4, id)], None, Some(id)));
        assert!(st.part_in_hand().is_none(), "the ticket goes with whoever it is for");
        // out of it again, and onto the ground
        st.lift(PLAYER, id).expect("out");
        let (_, slot) = st.mind_the_hand(0, None);
        st.you.slot = slot;
        assert!(matches!(st.hand_on(&ground(4.8, 4.6), 0.0), Some(Ok(Onto::Down(_)))));
        assert!(st.soc.p(id).droid.as_ref().is_some_and(|d| d.berth == Berth::Free && d.go() == Go::Not) && st.bootable(&person(id, 0.0)));
        // its body lies there; and then it has one again
        st.you.slot = 4;
        assert!(matches!(st.hand_on(&ground(5.6, 4.6), 0.0), Some(Ok(Onto::Down(_)))));
        let body = Aim::Thing { id: st.things[0].id, dist: 1.2 };
        st.lift(PLAYER, id).expect("up");
        let (_, slot) = st.mind_the_hand(4, None);
        st.you.slot = slot;
        assert!(matches!(st.hand_on(&body, 0.0), Some(Ok(Onto::Crown(_)))));
        assert!(st.things.is_empty() && st.in_hand(PLAYER).is_none() && count(&st, id) == all);
        assert!(st.soc.p(id).droid.as_ref().is_some_and(|d| d.whole() && d.go() == Go::Walk && d.berth == Berth::Free) && !st.bootable(&person(id, 0.0)) && st.takes_up(&person(id, 0.0)).is_none());
    }

    /// In a house of one's own an arm goes on a rack for arms, and is with the goods there; a leg does not go on it, and on somebody else's
    /// rack nothing is hung up without a word.
    #[test]
    fn an_arm_is_hung_up_where_one_is_at_home() {
        let (mut st, id) = stage(Class::Basic);
        let all = count(&st, id);
        let q = st.soc.land.towns.iter().enumerate().find_map(|(t, q)| q.lots.first().map(|l| (t as u16, l.x + l.w / 2, l.z + l.d / 2))).expect("a house");
        let at = st.soc.land.lot_at(q.1, q.2).expect("somebody's");
        let rack = Prop { id: 78, kind: p::ARM_RACK, pos: [q.1 as f32 + 0.5, 64.0, q.2 as f32 + 0.5], yaw: 0.0, culture: 2, tier: 2, seed: 1, fill: 1.0, owner: 0 };
        let aim = Aim::Prop { prop: Box::new(rack.clone()), at: Vec3::from(rack.pos) + Vec3::Y, dist: 1.4 };
        st.strip_part(PLAYER, id, Seat::ArmL, Some(0)).expect("off");
        st.strip_part(PLAYER, id, Seat::LegL, Some(1)).expect("off");
        assert!(!matches!(st.onto(&aim), Some(Ok(Onto::Hang(..)))), "it is not one's own");
        st.open_box(Box_::Lot(at.0, at.1));
        st.soc.lots.get_mut(&at).expect("opened").owner = PLAYER;
        let had = st.open_box(Box_::Lot(at.0, at.1)).iter().filter(|s| s.lump.is_some()).count();
        assert_eq!(st.hand_on(&aim, 0.0), Some(Ok(Onto::Hang(at.0, at.1))));
        assert_eq!((st.open_box(Box_::Lot(at.0, at.1)).iter().filter(|s| s.lump.is_some()).count(), st.part_in_hand().is_none(), count(&st, id)), (had + 1, true, all - 1));
        st.you.slot = 1;
        assert!(!matches!(st.onto(&aim), Some(Ok(Onto::Hang(..)))), "a leg on a rack for arms");
    }

    /// The belt turns to whoever has just been taken up; choosing something else puts them in the bag, and choosing them brings
    /// them out again. There is one ticket all the while, and one of them.
    #[test]
    fn whoever_is_chosen_is_in_the_hand() {
        let (mut st, id) = stage(Class::Basic);
        st.strip_part(PLAYER, id, Seat::Torso, Some(30)).expect("off");
        for i in 0..BELT {
            st.me().bag.slots[i] = Some(Stack::new(COAL, 1 + i as u16));
        }
        assert_eq!(st.takes_up(&person(id, 0.0)), Some(id));
        st.lift(PLAYER, id).expect("up");
        // (there is no room on the belt, so what was in the hand goes into the bag)
        let (who, slot) = st.mind_the_hand(3, None);
        assert_eq!((who, slot, st.ticket_of(id)), (Some(id), 3, Some(3)));
        assert_eq!(st.soc.p(PLAYER).bag.count(COAL), (1..=BELT as u32).sum::<u32>());
        assert_eq!(st.mind_the_hand(3, who), (Some(id), 3));
        assert_eq!(st.mind_the_hand(5, who), (None, 5));
        assert!(st.soc.p(id).droid.as_ref().is_some_and(|d| d.berth == Berth::Bagged(PLAYER)) && st.get(id).is_none());
        assert_eq!(st.mind_the_hand(3, None), (Some(id), 3));
        assert!(st.soc.p(id).droid.as_ref().is_some_and(|d| d.berth == Berth::Held(PLAYER)) && st.live.iter().flatten().filter(|a| a.id == id).count() == 1);
        assert_eq!(st.soc.p(PLAYER).bag.iter().filter(|s| s.locked()).count(), 1);
        // put away from a page while their place is chosen, they stay away: it is the belt that turns
        st.stow(PLAYER, id).expect("away");
        assert_eq!(st.mind_the_hand(3, Some(id)), (None, 4));
        assert_eq!((st.mind_the_hand(4, None), st.in_hand(PLAYER)), ((None, 4), None));
    }

    /// One can kick a head that lies there, and an arm; and nobody who has legs, or is in a lamp.
    #[test]
    fn what_can_be_kicked() {
        let (mut st, id) = stage(Class::Labor);
        assert!(!st.bootable(&person(id, 0.0)) && st.boot(&person(id, 0.0), Vec3::X).is_none());
        st.strip_part(PLAYER, id, Seat::ArmL, Some(0)).expect("off");
        assert!(matches!(st.hand_on(&ground(4.6, 4.4), 1.0), Some(Ok(Onto::Down(_)))));
        for _ in 0..40 {
            st.loose(0.05);
        }
        let arm = Aim::Thing { id: st.things[0].id, dist: 1.0 };
        let was = st.things[0].pos;
        assert!(st.boot(&arm, Vec3::new(1.0, -3.0, 0.0)) == Some(Ok(())));
        for _ in 0..40 {
            st.loose(0.05);
        }
        assert!(st.things[0].pos.x > was.x + 0.3 && st.things[0].pos.y > 63.9, "{was} to {}", st.things[0].pos);
        assert!(!st.bootable(&Aim::Thing { id: st.things[0].id, dist: 5.0 }), "not from across the street");
    }
}
