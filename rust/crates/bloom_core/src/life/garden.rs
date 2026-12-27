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
        let p = self.p_mut(id);
        let was = p.adult(&c);
        p.born = c.t - years as f64 * c.year_days() as f64 * DAY;
        let now = p.adult(&c);
        if was && !now {
            let mate = std::mem::take(&mut p.partner);
            p.expecting = None;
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

    /// Out of whatever they were at, with empty hands: there is nothing in it for a child.
    pub fn put_down(&mut self, id: Id) {
        self.get_down(id);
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
        let p = plan::build(&Order { arch, culture, tier, seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0 });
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
        // (once a second they also mend a little by themselves, as anybody does)
        assert!((19.0..24.0).contains(&(now - low)), "twenty seconds took it from {low} to {now}");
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
}
