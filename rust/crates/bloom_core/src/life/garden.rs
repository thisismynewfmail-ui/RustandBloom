//! The gardener's hand: everything the world can be made to do from outside it.

use super::folk;
use super::item::Stack;
use super::live::*;
use super::person::{Id, *};
use super::society::Society;
use super::stage::*;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::body::wardrobe::Slot;
use crate::civ::canvas::Stand;
use crate::civ::place::Placed;
use crate::civ::plan::{self, Order};
use crate::rng::Rng;
use crate::time::DAY;
use crate::world::block::*;
use glam::Vec3;
use std::sync::Arc;

impl Society {
    /// Make somebody an age. The young keep nothing that belongs to grown lives.
    pub fn set_age(&mut self, id: Id, years: f32) {
        if self.p(id).made() {
            // (it was grown when it was made, and has never been any other age)
            return;
        }
        let c = self.clock;
        let years = years.clamp(0.0, 110.0);
        if years < 18.0 && self.p(id).role == Role::Stock {
            // (nobody under age is ever held)
            self.free(id, 0);
        }
        let p = self.p_mut(id);
        let was = p.adult(&c);
        p.born = c.t - years as f64 * c.year_days() as f64 * DAY;
        let now = p.adult(&c);
        if was && !now {
            let mate = std::mem::take(&mut p.partner);
            p.expecting = None;
            p.plight = None;
            p.role = Role::Child;
            p.post = None;
            p.makeup = 0.0;
            p.ink.clear();
            // nor what they had drunk, what they had said they would come to, or somebody else's skin
            (p.guise, p.body.drunk, p.garb) = (None, 0.0, Default::default());
            p.plan.clear();
            p.closet.clear();
            p.trunk.clear();
            for t in &mut p.ties {
                t.love = 0.0;
                if matches!(t.kin, Kin::Spouse | Kin::Sweetheart | Kin::Ex) {
                    t.kin = Kin::Friend;
                }
            }
            if mate > 0 {
                self.p_mut(mate).partner = 0;
            }
            for q in &mut self.people {
                if let Some(t) = q.ties.iter_mut().find(|t| t.who == id) {
                    t.love = 0.0;
                    if matches!(t.kin, Kin::Spouse | Kin::Sweetheart | Kin::Ex) {
                        t.kin = Kin::Friend;
                    }
                }
            }
        } else if !was && now && self.p(id).role == Role::Child {
            self.p_mut(id).role = Role::None;
        }
        if was != now {
            // what fitted one life does not suit the other
            let mut r = self.rng.fork("dress");
            let of = self.land.towns[self.p(id).town as usize].culture;
            folk::clothe(self.p_mut(id), of, &c, 0.3, &mut r);
        }
        if was && !now && id != PLAYER {
            // and whatever they were in the middle of was no business of a child's
            self.drop_errand(id);
            if !self.live.contains(&id) {
                self.next(id);
            }
        }
    }

    /// Somebody who was not there before.
    #[allow(clippy::too_many_arguments)]
    pub fn conjure(&mut self, culture: u8, male: bool, years: f32, town: u16, role: Role, at: [f32; 3]) -> Id {
        let c = self.clock;
        let mut r = self.rng.fork("conjure");
        let g = folk::founder(culture, male, self.seed, &mut r);
        let fam = crate::civ::names::family(culture, &mut r);
        let mut p = folk::newborn(g, culture, fam, c.t - years as f64 * c.year_days() as f64 * DAY, town, &mut r);
        let id = self.people.len() as Id;
        p.id = id;
        let ph = p.pheno();
        p.tags = folk::persona(&ph.temper, &mut r);
        p.hair = crate::body::hair::HairStyle::random(male, years, &mut r);
        p.fat = 0.10 + 0.5 * ph.fat_set;
        p.muscle = 0.15 + 0.5 * ph.muscle;
        p.coins = r.range(5.0, 90.0);
        p.role = if years < 18.0 { Role::Child } else { role };
        p.skills[p.role.skill() as usize] = r.range(0.3, 0.8);
        p.at = at;
        p.fate = self.decree;
        folk::clothe(&mut p, self.land.towns[town as usize].culture, &c, 0.3, &mut r);
        super::arms::equip(&mut p, &c);
        self.people.push(p);
        self.grow();
        self.towns[town as usize].folk.push(id);
        self.next(id);
        id
    }
}

/// The switches there are to throw, by the name the gardener's page calls them.
pub const SWITCHES: [&str; 3] = ["god", "paused", "sated"];

impl Fate {
    pub fn get(&self, name: &str) -> bool {
        match name { "god" => self.deathless, "paused" => self.paused, "sated" => self.sated, _ => false }
    }
    pub fn set(&mut self, name: &str, on: bool) {
        match name { "god" => self.deathless = on, "paused" => self.paused = on, "sated" => self.sated = on, _ => {} }
    }
}

impl Stage {
    /// Throw a switch for one person, or (0) for everybody there is and will be. They are not
    /// told, and nothing in how they feel gives it away.
    pub fn ordain(&mut self, who: Id, name: &str, on: bool) {
        if who != 0 {
            self.soc.p_mut(who).fate.set(name, on);
        } else {
            self.soc.decree.set(name, on);
            for p in self.soc.people.iter_mut().skip(2) {
                p.fate.set(name, on);
            }
        }
        if on && name == "god" {
            // whoever is lying in the road gets up
            for i in 0..self.live.len() {
                let Some(id) = self.live[i].as_ref().map(|a| a.id).filter(|i| who == 0 || *i == who) else { continue };
                if !self.soc.p(id).alive() {
                    continue;
                }
                let q = self.soc.p_mut(id);
                q.droid.iter_mut().for_each(|d| d.boot = 0.0);
                let b = &mut q.body;
                b.endure(b.health(), 0.0);
                if let Some(a) = self.get_mut(id).filter(|a| matches!(a.react, React::Down { .. })) {
                    a.react = React::None;
                    a.stance = Stance::Stand;
                }
            }
        }
    }

    /// Hold somebody in the air, or put them down where they are.
    pub fn carry(&mut self, id: Id, to: Vec3) {
        if let Some(a) = self.get_mut(id) {
            a.pos = to;
            a.vel = Vec3::ZERO;
            a.anchored = false;
            a.halt();
            if !a.posed {
                a.stance = Stance::Hang;
                a.act = Act::None;
            }
        }
    }
    pub fn let_go(&mut self, id: Id) {
        // picked up and put down by nothing they could see
        if self.get(id).is_some_and(|a| !a.posed && (a.pos - a.was).length() > 3.0) {
            self.taken(id, 0);
        }
        if let Some(a) = self.get_mut(id) {
            a.scene.due = 0.0;
            if !a.posed {
                a.stance = Stance::Stand;
            }
            a.was = a.pos;
        }
    }
    /// Set somebody like a figure in a window. They stay so until woken.
    pub fn pose(&mut self, id: Id, stance: Stance, act: Act, seat: f32) {
        if let Some(a) = self.get_mut(id) {
            a.posed = true;
            a.stance = stance;
            a.act = act;
            a.seat = seat;
            a.vel = Vec3::ZERO;
            a.chat = None;
            a.halt();
        }
    }
    pub fn waken(&mut self, id: Id) {
        if let Some(a) = self.get_mut(id) {
            a.posed = false;
            a.stance = Stance::Stand;
            a.act = Act::None;
            a.anchored = false;
            a.seat = 0.0;
            a.react = React::None;
            a.plan.clear();
        }
    }

    /// Animals and machines on the stage.
    pub fn beasts(&self) -> usize {
        self.shades.iter().filter(|s| s.kind == Being::Beast).count()
    }
    pub fn machines(&self) -> usize {
        self.shades.iter().filter(|s| s.kind == Being::Machine).count()
    }

    /// Put a weapon into somebody's hands. From there on it is theirs: what they make of it, and whether they hold it
    /// the right way round, is up to them. Never into the hands of anybody under eighteen.
    pub fn press_on(&mut self, id: Id, s: Stack) -> Result<(), String> {
        if id == PLAYER {
            self.give(s);
            return Ok(());
        }
        let clock = self.soc.clock;
        let Some(p) = self.soc.people.get(id as usize).filter(|p| p.alive()) else { return Err("They are past wanting one.".into()) };
        if !p.adult(&clock) {
            return Err("Not to a child.".into());
        }
        if p.droid.as_ref().is_some_and(|d| d.able().hands == 0) {
            return Err(format!("{} has no hand to take it with.", p.given));
        }
        if p.bag.slots.iter().all(|s| s.is_some()) {
            return Err(format!("{} has no pocket free for it.", p.given));
        }
        let name = p.given.clone();
        let Some(mut a) = self.at.get(&id).copied().and_then(|i| self.live[i].take()) else { return Err(format!("{name} is not here to take it.")) };
        let free = a.bound == Bound::Free;
        if free {
            self.has_got(&mut a, Stack { owner: 0, ..s });
        }
        let i = self.at[&id];
        self.live[i] = Some(a);
        if free { Ok(()) } else { Err(format!("{name}'s hands are tied.")) }
    }

    /// From above: what lies at a place is put on somebody, and what they had on there lies there instead. Nothing goes on that would not go on them (`Society::may_wear`).
    pub fn dress_them(&mut self, id: Id, from: (super::hands::Box_, usize)) -> bool {
        let Some(g) = self.open_box(from.0).slots.get(from.1).and_then(|s| s.as_ref()).and_then(|s| s.wear.clone()) else { return false };
        // (only somebody grown is dressed from above, and what they wear under everything is not changed for something else)
        let p = self.soc.p(id);
        if !p.adult(&self.soc.clock) || g.slot().locked() || !self.soc.may_wear(id, &g) {
            return false;
        }
        let slot = g.slot();
        let old = self.soc.p_mut(id).wear.put(g);
        self.open_box(from.0).slots[from.1] = old.map(Stack::garment);
        if id == PLAYER {
            let p = self.me();
            p.dressed = p.outfit_key();
        }
        self.undress(id, slot, false)
    }

    /// From above: something they have on comes right off them and lies at a place that has room for it; or changes places with another of its kind that lies there.
    pub fn strip_worn(&mut self, id: Id, slot: Slot, to: (super::hands::Box_, usize)) -> bool {
        if slot.locked() || !self.soc.p(id).adult(&self.soc.clock) || self.soc.p(id).wear.get(slot).is_none() {
            return false;
        }
        match self.open_box(to.0).slots.get(to.1) {
            Some(Some(s)) => return s.wear.as_ref().is_some_and(|g| g.slot() == slot) && self.dress_them(id, to),
            Some(None) => {}
            None => return false,
        }
        let Some(g) = self.soc.p_mut(id).wear.take(slot) else { return false };
        self.open_box(to.0).slots[to.1] = Some(Stack::garment(g));
        self.undress(id, slot, false)
    }

    /// Take something off somebody or put it back on. Only grown people, and never the
    /// layer beneath.
    pub fn undress(&mut self, id: Id, slot: Slot, off: bool) -> bool {
        let c = self.soc.clock;
        let p = self.soc.p_mut(id);
        if !p.adult(&c) || matches!(slot, Slot::InnerTop | Slot::InnerBottom) {
            return false;
        }
        p.wear.off.retain(|s| *s != slot);
        if off {
            p.wear.off.push(slot);
        }
        // not their doing, and they will notice
        p.dressed = p.outfit_key();
        let k = p.look_key();
        if let Some(a) = self.get_mut(id) {
            a.look_key = k;
        }
        true
    }

    /// Somebody's age, set from outside. What is for grown people only stops being done to somebody who is not one any more.
    pub fn set_age(&mut self, id: Id, years: f32) {
        let was = self.soc.p(id).adult(&self.soc.clock);
        self.soc.set_age(id, years);
        if was && !self.soc.p(id).adult(&self.soc.clock) {
            self.put_down(id);
        }
    }
    /// A world from before a rope asked anybody's age: whoever is under eighteen is let out of ropes, chains and pens.
    pub fn release_the_young(&mut self) {
        use super::ropes::End;
        let clock = self.soc.clock;
        let tied = self.ropes.iter().flat_map(|r| r.ends).filter_map(|e| if let End::Body(i, _) = e { Some(i) } else { None });
        let held: Vec<Id> = tied.chain(self.leashes.iter().map(|l| l.who)).chain(self.bonds.keys().copied()).filter(|i| !self.soc.p(*i).adult(&clock)).collect();
        for id in held {
            self.unbind(id, PLAYER);
            self.bonds.remove(&id);
            self.soc.p_mut(id).plight = None;
        }
        let fast: Vec<Id> = self.soc.people.iter().filter(|p| p.fast.is_some() && !p.adult(&clock)).map(|p| p.id).collect();
        fast.into_iter().for_each(|i| self.comes_down(i));
        self.soc.release_the_young();
    }
    /// Out of whatever they were at, with empty hands, and out of every rope, collar and grip: there is nothing in it for a child.
    fn put_down(&mut self, id: Id) {
        self.get_down(id);
        self.unbind(id, PLAYER);
        // (also for whoever is not on the stage just now, and would come back bound)
        self.bonds.remove(&id);
        self.wrest(id);
        self.soc.p_mut(id).plight = None;
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        self.dismount(&mut a);
        (a.hold, a.act, a.tgt, a.chat) = ([0; 2], crate::anim::clip::Act::None, None, None);
        a.plan.clear();
        a.way.clear();
        self.live[i] = Some(a);
    }
    /// Put an imported skin on somebody grown, in place of their clothes, or take it off.
    pub fn disguise(&mut self, id: Id, g: Option<Arc<crate::body::guise::Guise>>) -> bool {
        let c = self.soc.clock;
        let p = self.soc.p_mut(id);
        // (nobody puts one on a child, nor over a shell that has a face of its own; taking one off is always allowed)
        if g.is_some() && (!p.adult(&c) || p.made()) {
            return false;
        }
        // whatever would hide it comes off, and can go back on over it
        for s in [Slot::Jacket, Slot::Hands, Slot::Neck] {
            p.wear.off.retain(|o| *o != s);
            if g.is_some() {
                p.wear.off.push(s);
            }
        }
        p.guise = g;
        p.dressed = p.outfit_key();
        let k = p.look_key();
        if let Some(a) = self.get_mut(id) {
            a.look_key = k;
        }
        true
    }

    /// Put up a whole building with its middle front at a point. Returns its corner and size.
    #[allow(clippy::too_many_arguments)]
    pub fn raise_house(&mut self, arch: u16, culture: u8, tier: u8, seed: u64, at: (i32, i32, i32), rot: u8) -> ((i32, i32, i32), (i32, i32)) {
        let p = plan::build(&Order { arch, culture, tier, seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 });
        let mut s = Stand { x: at.0, y: at.1, z: at.2, rot, w: p.c.w, d: p.c.d };
        let (w, d) = s.span();
        s.x -= w / 2;
        s.z -= d / 2;
        let placed = Placed { stand: s, plan: Arc::new(p) };
        for cx in (s.x >> 5)..=((s.x + w) >> 5) {
            for cz in (s.z >> 5)..=((s.z + d) >> 5) {
                let Some(c) = self.store.col(cx, cz) else { continue };
                let mut c = c.write();
                placed.stamp(&mut c);
                c.edited = true;
                c.version += 1;
                c.ground += 1;
                c.rebuild_top();
            }
        }
        // light and pictures follow
        for x in (s.x..=s.x + w).step_by(14) {
            for z in (s.z..=s.z + d).step_by(14) {
                for y in (at.1..at.1 + placed.plan.c.h).step_by(24) {
                    self.changed((x, y, z));
                }
            }
        }
        ((s.x, s.y, s.z), (w, d))
    }

    /// Fill a box with one thing. Air clears it.
    pub fn fill(&mut self, a: (i32, i32, i32), b: (i32, i32, i32), s: State) -> usize {
        let (lo, hi) = ((a.0.min(b.0), a.1.min(b.1).max(1), a.2.min(b.2)), (a.0.max(b.0), a.1.max(b.1).min(250), a.2.max(b.2)));
        if (hi.0 - lo.0) as i64 * (hi.1 - lo.1) as i64 * (hi.2 - lo.2) as i64 > 60_000 {
            return 0;
        }
        let mut n = 0;
        for x in lo.0..=hi.0 {
            for z in lo.2..=hi.2 {
                for y in lo.1..=hi.1 {
                    if super::space::put(&self.store, x, y, z, s).is_some() {
                        n += 1;
                    }
                }
                self.changed((x, lo.1, z));
            }
        }
        n
    }
}

/// Every stance a figure can be set in, by the name the gardener reads.
pub const STANCES: [(&str, Stance); 12] = [
    ("standing", Stance::Stand), ("crouching", Stance::Crouch), ("crawling", Stance::Crawl), ("sitting", Stance::Sit), ("on the floor", Stance::Floor), ("kneeling", Stance::Kneel), ("lying", Stance::Lie),
    ("on their side", Stance::Side), ("climbing", Stance::Climb), ("swimming", Stance::Swim), ("hanging", Stance::Hang), ("fallen", Stance::Down),
];

/// A name for the gardener's list of trades.
pub fn roles() -> Vec<(&'static str, Role)> {
    use Role::*;
    [None, Smith, Baker, Cook, Butcher, Keeper, Barkeep, Tailor, Carpenter, Medic, Scientist, Teacher, Scholar, Librarian, Clerk, Mayor, Guard, Captain, Soldier, Priest, Minstrel, Dancer, Farmer, Herder, Miner, Mason, Fisher, Engineer, Trader, Hunter, Explorer, Builder, Painter, Wanderer, Raider, Beggar]
        .into_iter()
        .map(|r| (r.title(), r))
        .collect()
}

/// A stable stream for the gardener's own choices.
pub fn dice(st: &mut Stage) -> Rng {
    st.rng.fork("garden")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::history::Kind as Size;
    use crate::life::society::tests::world;

    /// A switch is thrown for one, or for all of them and whoever comes after.
    #[test]
    fn switches() {
        let mut st = Stage::new(world(5), Default::default());
        st.ordain(40, "god", true);
        assert!(st.soc.p(40).fate.deathless && !st.soc.p(41).fate.deathless);
        st.kill(40, 0, "an act of god");
        st.soc.die(40, "old age", 0);
        assert!(st.soc.p(40).alive(), "there is no other way of being deathless");
        st.ordain(0, "sated", true);
        let new = st.soc.conjure(3, true, 40.0, 0, Role::Smith, [0.0; 3]);
        assert!(st.soc.p(41).fate.sated && st.soc.p(new).fate.sated && st.soc.p(40).fate.deathless);
        st.ordain(0, "sated", false);
        assert!(!st.soc.p(41).fate.sated && st.soc.p(40).fate.deathless);
    }

    /// God Mode is for getting hurt in: it all lands, it all shows, and it all mends, a point
    /// a second, and nobody lies down over it.
    #[test]
    fn hurt_and_not_harmed() {
        use super::super::item::{Arm, How};
        let mut st = Stage::new(world(5), super::super::ropes::tests::floor());
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && p.role != Role::Stock }).expect("somebody");
        st.live.push(Some(Box::new(Live::new(id, Vec3::new(5.0, 64.0, 5.0), 0.0, 1.7, 3))));
        st.at.insert(id, 0);
        st.soc.live.insert(id);
        st.ordain(id, "god", true);
        let arm = Arm { how: How::Edge, damage: 60.0, reach: 2.0, pace: 0.5, ..Arm::BARE };
        for k in 0..40 {
            st.wound(id, 0, 0.3 + 0.016 * k as f32, 0.1, &arm, 1.0, Vec3::Z);
            st.tick(0.05);
            let p = st.soc.p(id);
            assert!(p.alive() && p.body.conscious() && p.body.health() >= 1.0, "blow {k}: {} left", p.body.health());
            assert!(!st.get(id).is_some_and(|a| matches!(a.react, React::Down { .. }) || a.stance == Stance::Down), "blow {k}: down");
        }
        let low = st.soc.p(id).body.health();
        assert!(low < 60.0, "it did not hurt at all: {low}");
        for _ in 0..400 {
            st.tick(0.05);
        }
        let now = st.soc.p(id).body.health();
        assert!((now - low - 20.0).abs() < 1.0, "twenty seconds took it from {low} to {now}");
    }

    /// Rule 6 of docs/EXTENDING.md, for all that ties, chains and takes: whichever way one comes to it, it does not happen to anybody
    /// under eighteen, and what was being done to somebody grown stops when they are not.
    #[test]
    fn nobody_ties_a_child() {
        use super::super::{item::COLLAR, item::Stack, med::Part, ropes::End};
        let mut st = Stage::new(world(5), super::super::ropes::tests::floor());
        let c = st.soc.clock;
        let works = st.soc.land.history.places.iter().find(|p| p.kind == Size::Works && p.ended.is_none()).expect("the works").id;
        let grown: Vec<Id> = (20..9000).filter(|i| { let p = st.soc.p(*i); p.alive() && p.age(&c) > 25.0 && p.role != Role::Stock && p.expecting.is_none() }).take(3).collect();
        let child = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && (6.0..16.0).contains(&p.age(&c)) }).expect("a child");
        for (i, id) in [child, grown[0], grown[1]].into_iter().enumerate() {
            st.live.push(Some(Box::new(Live::new(id, Vec3::new(4.0 + i as f32, 64.0, 5.0), 0.0, 1.7, 3))));
            st.at.insert(id, i);
            st.soc.live.insert(id);
        }
        let knot = Vec3::new(5.0, 68.0, 5.0);
        for part in [Part::HandR, Part::Chest, Part::FootL] {
            assert_eq!((st.tie(End::At(knot), End::Body(child, part), 1.0, true), st.tie(End::Body(child, part), End::At(knot), 1.0, false)), (0, 0));
        }
        assert!(st.ropes.is_empty() && st.get(child).expect("there").bound == Bound::Free);
        assert!(!st.draw_in(child) && st.canister.is_empty() && st.get(child).is_some(), "nor keeps one in a capsule");
        // hung up as a grown man, and made a boy of
        assert!(st.tie(End::At(knot), End::Body(grown[0], Part::HandR), 1.0, false) > 0 && st.get(grown[0]).expect("there").bound == Bound::Hung);
        st.set_age(grown[0], 10.0);
        assert!(st.ropes.is_empty() && st.get(grown[0]).expect("there").bound == Bound::Free);
        // on the chain
        st.you = You { pos: Vec3::new(5.0, 64.0, 7.0), eye: Vec3::new(5.0, 65.6, 7.0), hand: Vec3::new(5.0, 65.0, 7.0), look: Vec3::NEG_Z, here: true, ..Default::default() };
        st.soc.people[PLAYER as usize].died = None;
        st.me().bag = super::super::item::Bag::sized(12);
        let _ = st.me().bag.add(Stack { data: 0, ..Stack::new(COLLAR, 1) });
        st.collar(grown[1]).expect("closed");
        st.set_age(grown[1], 10.0);
        assert!(st.leashes.is_empty() && st.get(grown[1]).expect("there").bound == Bound::Free && st.soc.p(grown[1]).plight.is_none());
        // in a world from before that was asked
        let born = st.soc.p(child).born;
        st.soc.p_mut(child).born = born - 30.0 * c.year_days() as f64 * DAY;
        assert!(st.tie(End::At(knot), End::Body(child, Part::HandR), 1.0, true) > 0);
        st.soc.p_mut(child).born = born;
        st.bonds.insert(child, Bound::Hung);
        let from = st.soc.p(child).town;
        st.soc.towns[from as usize].folk.retain(|i| *i != child);
        st.soc.towns[works as usize].folk.push(child);
        st.soc.p_mut(child).town = works;
        st.release_the_young();
        assert!(st.ropes.is_empty() && st.bonds.is_empty() && st.soc.p(child).town != works && !st.soc.towns[works as usize].folk.contains(&child));
        // in the pens
        st.soc.seize(child, works);
        assert!(st.soc.p(child).role != Role::Stock, "nobody under age is ever taken");
        st.soc.seize(grown[2], works);
        assert_eq!((st.soc.p(grown[2]).role, st.soc.p(grown[2]).town), (Role::Stock, works));
        st.set_age(grown[2], 10.0);
        let p = st.soc.p(grown[2]);
        assert!(p.role == Role::Child && p.town != works && !st.soc.towns[works as usize].folk.contains(&grown[2]) && st.soc.towns[p.town as usize].folk.contains(&grown[2]));
    }

    /// Nobody who is expecting a child is taken by the machines; and where somebody was, in a world from before that was so, the child is
    /// born to the people who miss her and not to the works.
    #[test]
    fn nobody_is_born_in_the_pens() {
        let mut s = world(5);
        let c = s.clock;
        let works = s.land.history.places.iter().find(|p| p.kind == Size::Works && p.ended.is_none()).expect("the works").id;
        let (m, f) = (20..9000).find_map(|i| { let p = s.p(i); (p.alive() && !p.male && p.age(&c) > 20.0 && p.partner > 1 && s.p(p.partner).male && s.p(p.partner).alive() && p.home.is_some()).then_some((i, p.partner)) }).expect("a couple");
        s.p_mut(m).expecting = Some((c.t, f));
        s.seize(m, works);
        assert!(s.p(m).role != Role::Stock, "taken all the same");
        s.p_mut(m).expecting = None;
        s.seize(m, works);
        assert!(s.p(m).role == Role::Stock && s.p(m).home.is_none());
        s.p_mut(m).expecting = Some((c.t, f));
        let k = s.birth(m, f);
        let q = s.p(k);
        assert!(q.town != works && !s.towns[works as usize].folk.contains(&k) && s.towns[q.town as usize].folk.contains(&k), "born in {}", s.land.history.places[q.town as usize].name);
        assert!(q.home.is_none_or(|h| h.town == q.town) && q.role == Role::Child);
        let (w, at) = (&s.land.history.places[works as usize], s.whereabouts(k));
        assert!((at[0] - w.x as f32).hypot(at[2] - w.z as f32) > s.land.towns[works as usize].radius, "and is with her in the pens");
        s.free(m, PLAYER);
        assert!(s.p(m).role != Role::Stock && s.p(m).town != works);
    }

    #[test]
    fn the_young_are_let_be() {
        let mut s = world(5);
        let id = (20..4000).find(|i| s.p(*i).partner > 1 && s.p(*i).adult(&s.clock)).expect("a married person");
        let mate = s.p(id).partner;
        // (in the middle of an evening out, with another one promised)
        s.p_mut(id).body.drunk = 0.5;
        s.p_mut(id).plan.push(Intent { goal: super::super::mind::Goal::Drinkup, lot: None, who: 0, hour: -1.0, why: "they said they would".into(), task: 0, at: None, from: 0.0 });
        s.set_age(id, 12.0);
        assert!(s.p(id).body.drunk == 0.0 && s.p(id).plan.is_empty() && s.p(id).guise.is_none());
        assert!(s.errands[id as usize].as_ref().is_none_or(|e| !matches!(e.goal, super::super::mind::Goal::Drinkup | super::super::mind::Goal::Work | super::super::mind::Goal::Court)));
        s.p_mut(id).plan.push(Intent { goal: super::super::mind::Goal::Drinkup, lot: None, who: 0, hour: -1.0, why: "somebody asked them".into(), task: 0, at: None, from: 0.0 });
        assert!(s.intend(id).is_none(), "a child keeps no such appointment");
        let p = s.p(id);
        assert!((p.age(&s.clock) - 12.0).abs() < 0.01 && !p.adult(&s.clock));
        assert_eq!((p.partner, p.role, p.expecting.is_none(), s.p(mate).partner), (0, Role::Child, true, 0));
        assert!(p.ties.iter().all(|t| t.love == 0.0 && t.kin != Kin::Spouse));
        assert!(s.p(mate).tie(id).is_none_or(|t| t.love == 0.0 && t.kin != Kin::Spouse));
        assert!(s.p(id).wear.items.iter().all(|g| g.def().for_minors()));
        let mut st = Stage::new(s, Default::default());
        assert!(!st.undress(id, Slot::OuterTop, true), "nobody undresses a child");
        assert!(st.disguise(id, None), "whatever they have on that is not theirs can always be taken off");
        // nobody hands them drink or tobacco, whoever it is and however they go about it
        let wine = (0..crate::world::props::DEFS.len() as u16).find(|k| crate::world::props::grown(*k) && matches!(crate::world::props::DEFS[*k as usize].what, crate::world::props::Use::Drink(..))).map(super::super::item::goods).expect("something strong");
        st.me().bag = super::super::item::Bag::sized(12);
        st.me().bag.give(wine, 2);
        let slot = st.me().bag.find(|s| s.id == wine).expect("in the bag");
        assert!(!st.may_have(id, wine) && st.gift(id, slot).is_none() && st.deal(id, slot, 1, true).is_err());
        assert!(!st.shift((super::super::hands::Box_::Me, slot), (super::super::hands::Box_::Person(id), 0), 1));
        assert!(st.me().bag.count(wine) == 2 && st.soc.p(id).bag.count(wine) == 0);
        let man = st.soc.conjure(3, true, 40.0, 0, Role::Smith, [0.0; 3]);
        assert!(st.soc.p(man).adult(&st.soc.clock) && st.soc.errands[man as usize].is_some());
        assert!(st.gift(man, slot).is_some() && st.soc.p(man).bag.count(wine) == 1, "a grown man may have it");
        assert!(st.undress(man, Slot::OuterTop, true) && !st.undress(man, Slot::InnerTop, true));
    }

    /// F6 moves things between somebody's bag and one's own, and dresses them out of either. It is not theft; underwear is not swapped; and a child is not dressed from above.
    #[test]
    fn dressed_and_moved_from_above() {
        use super::super::{hands::Box_, item::COAL};
        let mut s = world(5);
        let clock = s.clock;
        let man = s.conjure(3, true, 40.0, 0, Role::Smith, [0.0; 3]);
        let child = s.conjure(3, false, 9.0, 0, Role::Child, [0.0; 3]);
        assert!(s.p(man).adult(&clock) && !s.p(child).adult(&clock));
        let mut st = Stage::new(s, Default::default());
        st.me().bag = super::super::item::Bag::sized(12);
        let worn = st.soc.p(man).wear.get(Slot::OuterTop).expect("a shirt").clone();
        let under = st.soc.p(man).wear.get(Slot::InnerTop).expect("underwear").clone();
        // what they wear under everything is not changed for another
        st.me().bag.slots[0] = Some(Stack::garment(under));
        assert!(!st.dress_them(man, (Box_::Me, 0)));
        // a shirt goes on, and the one they had on goes where it came from
        st.me().bag.slots[1] = Some(Stack::garment(worn.clone()));
        assert!(st.dress_them(man, (Box_::Me, 1)));
        assert!(st.me().bag.slots[1].as_ref().is_some_and(|x| x.wear.as_ref().is_some_and(|g| g.slot() == Slot::OuterTop)));
        st.me().bag.slots[2] = Some(Stack::garment(worn));
        assert!(!st.dress_them(child, (Box_::Me, 2)));
        // and from their bag to one's own and back, with nobody the worse for it
        let memories = st.soc.p(man).memory.len();
        st.soc.p_mut(man).bag.slots[0] = Some(Stack::new(COAL, 3));
        assert!(st.arrange((Box_::Person(man), 0), (Box_::Me, 5), 3));
        assert_eq!(st.me().bag.count(COAL), 3);
        assert!(st.arrange((Box_::Me, 5), (Box_::Person(man), 0), 3));
        assert_eq!(st.soc.p(man).memory.len(), memories);
    }
}
