//! Those who were made, before the law and before the neighbours: whose they are, who says so, and what it comes to.
//!
//! The law knows three kinds of them ([`Whose`]). One that belongs to somebody is theirs: what is done to it has been done to them, and
//! there is a price for that if there is anything to show for it. One whose papers have been torn up is its own, as far as whoever is
//! asked thinks that there is anybody there. And one that is nobody's is not in the book at all. That is all in one place
//! ([`Society::costs`]), and everybody who carries a memory of it goes by that: whoever saw it, whoever is told, and the watch.
//!
//! The neighbours know a good deal more. Somebody sees their own Ada go by behind a stranger, or her head in his hands, or her arm on
//! another one of them, and says so, so that the whole street hears it. Somebody was there when she was put out like a lamp, and did not
//! want to be. Somebody has one on a chain. What they make of that is what they make of those (`clockwork::regard`), and what they do about
//! it is what they are like.

use super::clockwork::regard;
use super::live::*;
use super::person::{Id, *};
use super::society::{News, Society};
use super::stage::*;
use crate::droid::{Change, Limb};

/// What one of them is before the law.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    /// somebody has the papers: that person, or whoever keeps the house that has them; 0, if it is the town's
    Theirs(Id),
    /// the papers have been torn up, and it is its own
    Own,
    /// nobody has ever had any
    Nobodys,
}

/// Is that something that is done to somebody's body, and not to what they have? To the law one of those who belong to somebody has none.
fn in_the_flesh(d: Deed) -> bool {
    matches!(d, Deed::Killed | Deed::Shot | Deed::Shocked | Deed::Hit | Deed::Seized | Deed::Menaced | Deed::Unlimbed)
}

/// What was taken, as it stands in the note of such a theft.
const OFF: &str = "off with ";

/// A theft of that sort, as somebody would tell it who has it in their head: the note says what is gone (`Society::theft_of`). Nothing,
/// for any other.
pub(super) fn gone_off(m: &Memory, x: &str, y: &str, place: &str) -> Option<String> {
    let of = if m.to == 0 { "which belongs to the town".to_string() } else { format!("who belongs to {y}") };
    let n = m.note.as_str();
    if let Some(it) = n.strip_prefix(OFF) {
        return Some(format!("{x} went off with {it}, {of}, in {place}"));
    }
    if n.starts_with("the ") && n.contains(" off ") {
        return Some(format!("{x} took {n}, {of}, in {place}"));
    }
    n.contains(" is gone, ").then(|| format!("{n}. That was in {place}"))
}

impl Society {
    /// (There are numbers that are nobody, and there are numbers that are a sheep.)
    pub(super) fn one_of_them(&self, id: Id) -> bool {
        self.people.get(id as usize).is_some_and(|p| p.made())
    }
    /// What that one is before the law.
    pub fn whose(&self, id: Id) -> Whose {
        match &self.p(id).droid {
            Some(d) if d.owned() => Whose::Theirs(self.holder(id)),
            Some(d) if d.past.iter().any(|p| p.what == Change::Freed) => Whose::Own,
            _ => Whose::Nobodys,
        }
    }
    /// Would that person know it anywhere, and have a right to ask where it is off to? Whoever has the papers, and whoever lives with them;
    /// whoever keeps the place that it belongs to, or works there beside it.
    pub fn of_its_house(&self, who: Id, id: Id) -> bool {
        let q = self.p(id);
        let Some(d) = q.droid.as_ref().filter(|_| who != 0 && who != id) else { return false };
        if self.has_the_say(who, id) || self.holder(id) == who {
            return true;
        }
        let at = |l: (u16, u16)| self.lots.get(&l).is_some_and(|f| f.owner == who || f.staff.contains(&who));
        if d.firm.is_some_and(at) || d.owned() && q.post.is_some_and(|w| at((w.town, w.lot))) {
            return true;
        }
        let roof = |i: Id| self.p(i).home.map(|h| (h.town, h.lot));
        d.owner > PLAYER && roof(who).is_some() && roof(who) == roof(d.owner)
    }
    /// The same, or somebody who has seen enough of it to know whose it is.
    pub(super) fn knows_whose(&self, who: Id, id: Id) -> bool {
        self.of_its_house(who, id) || self.p(who).tie(id).is_some_and(|t| t.known > 0.1)
    }

    /// What a deed comes to before the law, in coins, as whoever has it in their head would reckon it.
    ///
    /// What is done to a person is in the table (`law::price`). What is done to the body of one of those who were made is nothing, if it is
    /// somebody's: there is another line for that, which says what was broken or taken, and from whom. If it is nobody's there is no line. If
    /// it is its own it is somebody, as far as whoever is asked thinks so; and it has never doubted that itself.
    pub fn costs(&self, eyes: Id, m: &Memory) -> f32 {
        let n = super::law::price(m);
        if n <= 0.0 || !in_the_flesh(m.act) || !self.one_of_them(m.to) {
            return n;
        }
        match self.whose(m.to) {
            Whose::Own if eyes == m.to => n,
            Whose::Own => n * (0.5 + 1.2 * regard(self, eyes, Some(m.to)).0).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    /// Something of one of them has been broken that belongs to somebody, or there is nothing left of it: whoever has the papers is owed for
    /// it. (They hear of it from those who were there, or from itself, like anybody else.) One's own is nobody's business, and what one's
    /// husband has in the kitchen is one's own. True if there is anything in it for the law.
    pub(super) fn to_be_paid_for(&mut self, act: Deed, by: Id, who: Id, at: [f32; 3], seen: &[Id]) -> bool {
        let Whose::Theirs(owner) = self.whose(who) else { return false };
        if by == 0 || by == owner || owner != 0 && (self.p(owner).partner == by || self.p(owner).children.contains(&by)) {
            return false;
        }
        let (now, place) = (self.clock.t, self.p(who).town);
        let m = Memory { when: now, act: Deed::Broke, by, to: owner, place, feel: if act == Deed::Killed { -0.8 } else { -0.4 }, sure: 1.0, from: 0, note: String::new() };
        let there: Vec<Id> = seen.iter().copied().filter(|w| *w != by && *w != who && *w > PLAYER && self.p(*w).alive()).collect();
        for w in &there {
            if *w == owner { self.p_mut(*w).remember(m.clone()) } else { self.hear(*w, &m, by) }
        }
        self.other_dice(who);
        for w in &there {
            self.take_up(*w, &m, at, there.len());
        }
        self.other_dice(who);
        true
    }
    /// It was done to one that is its own. Whoever thinks that there is somebody there may go to the watch about it, and it may go itself.
    /// What it comes to when they get there goes by who is at the desk (`costs`). True if anybody who knows of it thinks that it comes to
    /// anything.
    pub(super) fn for_its_own_sake(&mut self, m: &Memory, at: [f32; 3], seen: &[Id]) -> bool {
        let it = m.to;
        let up = |s: &Society, w: Id| w != m.by && w > PLAYER && s.p(w).alive() && (w != it || s.p(w).wakeful());
        let there: Vec<Id> = seen.iter().copied().filter(|w| *w != it).chain([it]).filter(|w| up(self, *w)).collect();
        self.other_dice(it);
        for w in &there {
            self.take_up(*w, m, at, there.len());
        }
        self.other_dice(it);
        there.iter().any(|w| self.costs(*w, m) > super::law::MINOR)
    }

    /// Has that person got it into their head already that this one is gone, and who has it?
    pub(super) fn blames(&self, who: Id, by: Id, it: Id) -> bool {
        let (now, given) = (self.clock.t, &self.p(it).given);
        self.p(who).memory.iter().any(|m| m.act == Deed::Stole && m.by == by && now - m.when < 9.0 * crate::time::DAY && m.note.contains(given.as_str()))
    }
    /// Somebody has gone off with one of them, or with a piece of one (`part`). That is theft from whoever has the papers. Whoever did it
    /// knows it, and so does whoever was there (`seen`: only those who know whose it is). Nobody else does, and whoever has the papers is
    /// among those only if they were there themselves.
    pub(super) fn theft_of(&mut self, by: Id, it: Id, part: Option<&Limb>, at: [f32; 3], seen: &[Id]) {
        let (now, boss) = (self.clock.t, self.holder(it));
        let q = self.p(it);
        let Some(d) = q.droid.as_ref() else { return };
        let (note, feel) = match part {
            Some(l) => (format!("the {} off {}", l.seat.name(), q.given), -(0.10 + (3.0 + l.worth() * 0.5) / 34.0).min(0.7)),
            // (it is not a purse. It is not a child either)
            None => (format!("{OFF}{}", q.given), -(0.40 + d.worth().min(300.0) / 700.0)),
        };
        let town = q.town;
        let m = Memory { when: now, act: Deed::Stole, by, to: boss, place: town, feel, sure: 1.0, from: 0, note };
        let know: Vec<Id> = seen.iter().copied().filter(|w| *w != by && *w != it && *w > PLAYER && self.p(*w).alive()).collect();
        let fresh = !know.is_empty() && !know.iter().any(|w| self.blames(*w, by, it));
        if by > PLAYER && self.p(by).alive() {
            self.p_mut(by).remember(Memory { feel: feel * 0.4, ..m.clone() });
        }
        for w in &know {
            if *w == boss {
                let q = self.p_mut(*w);
                q.remember(m.clone());
                let t = q.tie_mut(by, now);
                (t.like, t.trust) = ((t.like + 0.5 * feel).max(-1.0), (t.trust + 0.6 * feel).max(-1.0));
            } else {
                self.hear(*w, &m, by);
            }
        }
        // (with the dice of those who were made: nobody's next throw is to fall otherwise for one of them)
        self.other_dice(it);
        for w in &know {
            self.take_up(*w, &m, at, know.len());
        }
        self.other_dice(it);
        if fresh {
            let n = News { t: now, town, act: m.act, by, to: boss, text: self.tell(&m) };
            let v = &mut self.towns[town as usize].news;
            v.push(n.clone());
            if v.len() > 60 {
                v.remove(0);
            }
            self.notable.push(n);
        }
    }

    /// A collar has gone round the neck of one of them, or a rope round its wrists, and there were people about. One's own is nobody's
    /// business. Somebody else's is being taken away, and that is theft. And if it is nobody's there is no line in the book for that; but
    /// there are those who have seen it, and to whom that was somebody.
    pub(super) fn made_fast(&mut self, by: Id, it: Id, at: [f32; 3], seen: &[Id]) {
        let (now, town) = (self.clock.t, self.p(it).town);
        let m = Memory { when: now, act: Deed::Seized, by, to: it, place: town, feel: -0.9, sure: 1.0, from: 0, note: String::new() };
        if self.p(it).wakeful() {
            // (whoever's it is, it was there)
            self.p_mut(it).remember(m.clone());
        }
        if matches!(self.whose(it), Whose::Theirs(_)) && !self.of_its_house(by, it) {
            let know: Vec<Id> = seen.iter().copied().filter(|w| self.knows_whose(*w, it)).collect();
            self.theft_of(by, it, None, at, &know);
        }
        for w in seen.iter().copied().filter(|w| *w != by && *w != it && *w > PLAYER && self.p(*w).alive()) {
            let warm = regard(self, w, Some(it)).0;
            if self.p(w).made() || warm > 0.12 {
                self.hear(w, &Memory { feel: -0.3 - 0.6 * warm.clamp(0.0, 1.0), ..m.clone() }, by);
            }
        }
        if self.whose(it) == Whose::Own {
            self.for_its_own_sake(&m, at, seen);
        }
    }

    /// Somebody has put one of them out like a lamp, and it did not want to be put out. It knows who that was, and so does everybody who
    /// was looking.
    pub(super) fn put_out_by(&mut self, by: Id, it: Id, at: [f32; 3], seen: &[Id]) {
        let (now, town) = (self.clock.t, self.p(it).town);
        let feel = Deed::Stilled.weigh().0;
        let m = Memory { when: now, act: Deed::Stilled, by, to: it, place: town, feel, sure: 1.0, from: 0, note: String::new() };
        self.p_mut(it).remember(Memory { feel: 1.6 * feel, ..m.clone() });
        if by > PLAYER {
            self.p_mut(by).remember(Memory { feel: 0.4 * feel, ..m });
        }
        self.wrong_iron(Deed::Stilled, by, it, false, at, seen);
    }
}

// ---------------------------------------------------------------------------------------- in sight

/// What somebody says to it who thinks of it as somebody, when one of them is led by on a chain; and somebody whom it has always made
/// uneasy; and one of those who were made.
const PITY: &[&str] = &["Has it done something?", "It's walking as well as it can. Look at it.", "You wouldn't put that on a dog.", "It's got a neck. I never thought of that, that they've got a neck.", "It looked at me. It looked at me and it said nothing."];
const RELIEF: &[&str] = &["At least that one's on a chain.", "That's how they ought to go about, all of them.", "Shorter. Keep it shorter.", "Good. One knows where it is, then."];

/// And what the street has to say when one of them has been put out: those who mind; those who do not; those who look somewhere else;
/// whoever is small; whoever has the papers and is fond of it; and whoever only has the papers.
pub(super) const PUT_OUT: [&[&str]; 6] = [
    &["Put it on again!", "It was talking! It was in the middle of saying something!", "It said no. I heard it say no.", "Did you see its face go? Put it on.", "You can't just do that. Not when it's asked you not to.", "Somebody put the light on in that poor thing."],
    &["There. Peace and quiet.", "I wish they'd put one of those on my brother.", "Ha! In the middle of a word!", "Is that all it takes?", "Best thing you can do with them."],
    &["It's only the switch.", "They don't know that they're off. They say they don't know.", "I didn't see that.", "It'll be theirs, I expect.", "It's only asleep. Come along."],
    &["Where did it go?", "Is it asleep?", "It's still got its eyes open.", "Why doesn't it blink?"],
    &["What have you done? {name}? {name}!", "Put {him} on again. Now. While I am watching you.", "Take your hand off the back of {name}'s neck!"],
    &["That's my switch that you've had your hand on.", "That's not yours to put out.", "I pay for that to be on.", "And who's going to do the rest of the shift? You?"],
];

impl Stage {
    /// Somebody who means well has come up to one that has been put out, and feels for the switch at the back of its neck. It comes on, and
    /// there is a face. True if that is all that there was to be done.
    pub(super) fn on_again(&mut self, who: Id, by: Id) -> bool {
        let Some(d) = &self.soc.p(who).droid else { return false };
        let last = d.past.iter().rev().find(|p| matches!(p.what, Change::Switched | Change::Woken));
        let out = !d.on && d.charge > 0.0 && !d.head.broken() && d.price.is_none() && last.is_some_and(|p| p.what == Change::Switched && p.by != who && p.by != by);
        if !out || self.throw_switch(by, who, true).is_err() {
            return false;
        }
        let town = self.soc.p(who).town;
        self.soc.deed(Deed::Kind, by, who, town, None, "put the light on again".into());
        let now = self.soc.clock.t;
        let t = self.soc.p_mut(who).tie_mut(by, now);
        (t.trust, t.known) = ((t.trust + 0.10).min(1.0), t.known.max(0.12));
        if let Some(a) = self.get_mut(who) {
            a.feel("surprise", 0.5);
            a.feel("fear", 0.2);
            a.focus = Focus { at: a.eye(), who: by, pull: 1.3, until: a.focus.until.max(0.0) };
        }
        true
    }
    /// Somebody has made out one of those who were made, and it is on the end of a chain. If it had been anybody else they would know what to
    /// think. False, if it is somebody who was born: then they do.
    pub(super) fn sees_the_chain(&mut self, a: &mut Live, s: &Shade) -> bool {
        if !self.soc.p(s.id).made() {
            return false;
        }
        let (warm, uneasy) = regard(&self.soc, a.id, Some(s.id));
        let q = self.soc.p(a.id);
        let (made, grown) = (q.made(), q.adult(&self.soc.clock));
        let known = q.memory.iter().any(|m| m.act == Deed::Seized && m.to == s.id);
        a.focus = Focus { at: s.eye, who: s.id, pull: 1.2, until: self.time + 2.2 };
        if known {
            return true;
        }
        if made || warm > 0.12 {
            let now = self.soc.clock.t;
            let m = Memory { when: now, act: Deed::Seized, by: PLAYER, to: s.id, place: self.soc.p(a.id).town, feel: -0.3 - 0.6 * warm.clamp(0.0, 1.0), sure: 1.0, from: 0, note: String::new() };
            self.soc.hear(a.id, &m, PLAYER);
            a.feel("surprise", 0.45);
            a.feel(if made { "fear" } else { "sadness" }, 0.25 + 0.35 * warm.max(0.0));
            if a.say.is_none() && a.rng.chance(0.3 + 0.5 * warm.max(0.0)) {
                let l = if made { "They have found a size that fits." } else { *a.rng.pick(PITY) };
                self.speak(a, 0, l.into(), 0.45);
            }
            if a.react.is_none() && !a.anchored {
                a.react = React::Gawk { at: s.pos, who: s.id, t: 2.2 };
            }
        } else if uneasy > 0.30 {
            // (one breathes out)
            a.feel("fear", -0.15);
            if grown && a.say.is_none() && a.rng.chance(0.35 * uneasy) {
                let l = a.rng.pick(RELIEF).to_string();
                self.speak(a, 0, l, 0.4);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::berth::tests::{go_on, head, somebody};
    use super::super::law::MINOR;
    use super::super::made::tests::one;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::droid::{Class, Droid};
    use glam::Vec3;

    fn street() -> Stage {
        Stage::new(world(5), floor())
    }
    fn droid(s: &mut Society, id: Id) -> &mut Droid {
        s.p_mut(id).droid.as_deref_mut().expect("made")
    }
    /// So many of the watch, who were born, and are not to be looked for: they are here.
    fn watch(s: &Society, n: usize) -> Vec<Id> {
        let c = s.clock;
        let v: Vec<Id> = (20..9000).filter(|i| { let q = s.p(*i); q.alive() && !q.made() && q.role.law() && q.adult(&c) }).take(n).collect();
        assert_eq!(v.len(), n);
        v
    }
    /// They have eyes for whoever stands there.
    fn looks_at(st: &mut Stage, who: Id, at: &[Id]) {
        st.glance_for_test();
        let v: Vec<Seen> = at.iter().filter_map(|i| st.shade(*i).map(|s| Seen { id: *i, at: s.eye, sure: 1.0, clear: 1.0, t: 0.0 })).collect();
        if let Some(a) = st.get_mut(who) {
            a.seen = v;
            a.plan.clear();
            a.plan.push_back(Step::Do { act: crate::anim::clip::Act::None, secs: 500.0, at: None });
        }
    }

    /// The same memory, and what it comes to: nothing for one that is somebody's, whoever carries it; nothing for one that is nobody's; and
    /// for one that is its own, as much as whoever is asked thinks that it is somebody. What is done to a person costs what it always did.
    #[test]
    fn what_it_comes_to_goes_by_whose_it_is() {
        let mut s = world(5);
        let id = one(&mut s, Class::Nandroid);
        let guard = watch(&s, 1)[0];
        let by = (20..9000).find(|i| { let q = s.p(*i); q.alive() && !q.made() && !q.role.law() && q.adult(&s.clock) }).expect("somebody");
        let m = |s: &Society, act: Deed, to: Id| Memory { when: s.clock.t, act, by, to, place: 0, feel: -0.6, sure: 1.0, from: 0, note: String::new() };
        for act in [Deed::Hit, Deed::Shocked, Deed::Shot, Deed::Killed, Deed::Seized, Deed::Unlimbed, Deed::Menaced] {
            (droid(&mut s, id).owner, droid(&mut s, id).firm) = (guard, None);
            assert_eq!(s.costs(guard, &m(&s, act, id)), 0.0, "{act:?}");
            droid(&mut s, id).owner = 0;
            assert_eq!(s.costs(guard, &m(&s, act, id)), 0.0, "{act:?}");
            assert!(s.costs(guard, &m(&s, act, guard)) == super::super::law::price(&m(&s, act, guard)) && s.costs(guard, &m(&s, act, guard)) > 0.0);
        }
        // what is taken off it is somebody's, whatever it is
        assert!(s.costs(guard, &m(&s, Deed::Broke, guard)) > 5.0 && s.costs(guard, &m(&s, Deed::Stole, id)) > 5.0);
        s.free_android(id, by);
        let of = |s: &mut Society, like: f32| { let now = s.clock.t; s.p_mut(guard).tie_mut(id, now).like = like; s.costs(guard, &m(s, Deed::Hit, id)) };
        let (fond, not) = (of(&mut s, 1.0), of(&mut s, -1.0));
        assert!(fond > not + 3.0 && fond <= 10.0 && s.costs(id, &m(&s, Deed::Hit, id)) == 10.0, "{fond} {not}");
    }

    /// Whoever puts a boot to the head of his own android is not wanted for it, whoever was looking. If it was somebody else's, and there is
    /// something to show for it, it has to be paid for; and it is the same whether it was a boot or a fist.
    #[test]
    fn one_law_for_a_fist_and_a_boot() {
        for own in [true, false] {
            let mut st = street();
            let id = head(&mut st, Class::Nandroid, Vec3::new(5.0, 64.0, 5.0));
            let by = somebody(&mut st, Vec3::new(4.3, 64.0, 5.0), &[]);
            let guard = watch(&st.soc, 1)[0];
            st.put_here(guard, Vec3::new(8.0, 64.0, 8.0));
            let boss = (by + 1..9000).find(|i| { let q = st.soc.p(*i); q.alive() && !q.made() && !q.role.law() && q.adult(&st.soc.clock) }).expect("somebody else");
            (droid(&mut st.soc, id).owner, droid(&mut st.soc, id).firm) = (if own { by } else { boss }, None);
            st.soc.p_mut(guard).memory.clear();
            let mut worse = false;
            for _ in 0..14 {
                looks_at(&mut st, guard, &[id, by]);
                let was = st.soc.p(id).droid.as_ref().map(|d| (d.head.grade, d.head.wear));
                if !st.soc.p(id).alive() || st.punt(by, id, Vec3::X).is_err() { break }
                worse |= st.soc.p(id).droid.as_ref().map(|d| d.head.grade) < was.map(|w| w.0);
                st.soc.clock.t += 100.0;
                if let Some(a) = st.get_mut(id) { a.pos = Vec3::new(5.0, 64.1, 5.0); if let Some(l) = &mut a.lay { l.stand_at(Vec3::new(5.0, 64.1, 5.0)) } }
                st.glance_for_test();
            }
            assert!(worse, "it has had fourteen boots, and there is not a mark on it");
            let g = st.soc.p(guard);
            let has = st.soc.holds_against(guard, by);
            assert!(g.memory.iter().any(|m| m.act == Deed::Hit && m.by == by && m.to == id), "the guard was looking");
            assert!(if own { has == 0.0 } else { has > MINOR }, "own: {own}, and the guard holds {has} against them");
            assert!(g.memory.iter().all(|m| m.act != Deed::Wrecked));
        }
    }

    /// Somebody is put out in front of people, and did not want to be. They have seen that; nobody has to pay for it; and if there is one
    /// among them who is fond of it, it is on again before long.
    #[test]
    fn put_out_like_a_lamp() {
        let mut st = street();
        let id = one(&mut st.soc, Class::Nandroid);
        st.put_here(id, Vec3::new(5.0, 64.0, 5.0));
        let by = somebody(&mut st, Vec3::new(4.2, 64.0, 5.0), &[]);
        let friend = somebody(&mut st, Vec3::new(8.0, 64.0, 7.0), &[by]);
        let cold = somebody(&mut st, Vec3::new(2.0, 64.0, 8.0), &[by, friend]);
        let now = st.soc.clock.t;
        let boss = (cold + 1..9000).find(|i| { let q = st.soc.p(*i); q.alive() && !q.made() && q.adult(&st.soc.clock) }).expect("somebody");
        (droid(&mut st.soc, id).owner, droid(&mut st.soc, id).firm) = (boss, None);
        for (w, like) in [(friend, 0.9), (cold, -0.9)] {
            let t = st.soc.p_mut(w).tie_mut(id, now);
            (t.like, t.known) = (like, 0.5);
        }
        // it is held, and says no
        if let Some(a) = st.get_mut(id) { a.bound = Bound::Tied; }
        for w in [friend, cold] { looks_at(&mut st, w, &[id, by]); }
        st.throw_switch(by, id, false).expect("there is a switch at the back of the neck");
        assert!(!st.soc.p(id).droid.as_ref().expect("made").on);
        let saw = |st: &Stage, w: Id| st.soc.p(w).memory.iter().find(|m| m.act == Deed::Stilled && m.by == by && m.to == id).map(|m| m.feel);
        assert!(saw(&st, id).is_some_and(|f| f < -0.3) && saw(&st, friend).is_some_and(|f| f < -0.2) && saw(&st, cold).is_some(), "{:?} {:?} {:?}", saw(&st, id), saw(&st, friend), saw(&st, cold));
        assert!(st.soc.p(friend).word.is_none() && st.soc.p(friend).memory.iter().all(|m| st.soc.costs(friend, m) == 0.0 || m.to != id), "there is no line in the book for that");
        assert!(st.soc.tell(&st.soc.p(friend).memory.iter().find(|m| m.act == Deed::Stilled).cloned().expect("just looked")).contains("switched"));
        // whoever it was has had enough of it, and goes
        st.dismiss(by);
        if let Some(a) = st.get_mut(id) { a.bound = Bound::Free; }
        let mut t = 0;
        while !st.soc.p(id).droid.as_ref().expect("made").on && t < 60 {
            go_on(&mut st, 0.5);
            t += 1;
        }
        assert!(st.soc.p(id).droid.as_ref().expect("made").on, "nobody has switched it on again");
        assert!(st.soc.p(id).tie(friend).is_some_and(|t| t.like > 0.1), "and it knows who that was");
    }

    /// The player's own, on a chain: that is nobody's business, whatever they think of it. Somebody else's: whoever knows whose it is has
    /// seen it being stolen. And nobody's: there is nothing to be paid, and there are those who do not forget it.
    #[test]
    fn a_collar_on_ones_own() {
        for (k, whose) in ["own", "theirs", "nobodys"].into_iter().enumerate() {
            let mut st = street();
            st.soc.people[PLAYER as usize].died = None;
            let id = one(&mut st.soc, Class::Fembot);
            st.put_here(id, Vec3::new(5.0, 64.0, 5.0));
            let boss = somebody(&mut st, Vec3::new(8.0, 64.0, 7.0), &[]);
            let soft = somebody(&mut st, Vec3::new(3.0, 64.0, 8.0), &[boss]);
            let guard = watch(&st.soc, 1)[0];
            st.put_here(guard, Vec3::new(8.0, 64.0, 3.0));
            (droid(&mut st.soc, id).owner, droid(&mut st.soc, id).firm) = ([PLAYER, boss, 0][k], None);
            let now = st.soc.clock.t;
            for w in [soft, guard] {
                let t = st.soc.p_mut(w).tie_mut(id, now);
                (t.like, t.known) = (0.8, 0.5);
            }
            st.you.here = true;
            (st.you.pos, st.you.eye) = (Vec3::new(4.2, 64.0, 5.0), Vec3::new(4.2, 65.6, 5.0));
            for w in [boss, soft, guard] { st.soc.p_mut(w).memory.clear(); looks_at(&mut st, w, &[id, PLAYER]); }
            st.me().bag.add(super::super::item::Stack::new(super::super::item::COLLAR, 1));
            st.collar(id).expect("it is grown, and there is a collar");
            let has = st.soc.holds_against(guard, PLAYER);
            let stole = |w: Id| st.soc.p(w).memory.iter().any(|m| m.act == Deed::Stole && m.by == PLAYER && m.to == boss);
            assert!(st.soc.p(soft).memory.iter().any(|m| m.act == Deed::Seized && m.to == id), "{whose}: to that one it was somebody");
            match whose {
                "theirs" => {
                    assert!(has > MINOR && stole(boss) && stole(guard), "{has}");
                    let m = st.soc.p(boss).memory.iter().find(|m| m.act == Deed::Stole).cloned().expect("just looked");
                    assert!(st.soc.tell(&m).contains(&st.soc.p(id).given), "{}", st.soc.tell(&m));
                }
                _ => assert!(has == 0.0 && !stole(boss) && st.soc.p(soft).word.is_none(), "{whose}: {has}"),
            }
        }
    }
}
