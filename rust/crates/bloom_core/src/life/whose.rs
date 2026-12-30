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

use super::berth::Bear;
use super::board::Task;
use super::clockwork::regard;
use super::duty::Says;
use super::live::*;
use super::mind::Goal;
use super::person::{Id, *};
use super::sayso::{Order, Rank};
use super::society::{News, Society};
use super::stage::*;
use super::talk::{cap, Topic};
use super::tidings::Tone;
use crate::anim::clip::Act;
use crate::droid::{Berth, Change, Limb, Seat};
use crate::rng::{hash, Rng};
use glam::Vec3;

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

/// How well one has to know one of them to tell it from another with the same face. (Only seeing it go by every day does not come to as much:
/// `beheld`.)
const KNOWN: f32 = 0.13;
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
    /// Would that one know it anywhere, and have a right to ask where it is off to? Whoever has any say in it (`sayso`); whoever keeps the place
    /// that has the papers; whoever lives under that roof; and whoever stands beside it all day, and was made themselves. Those have no say in
    /// it. They know it all the same.
    pub fn of_its_house(&self, who: Id, id: Id) -> bool {
        let q = self.p(id);
        let Some(d) = q.droid.as_ref().filter(|_| who != 0 && who != id) else { return false };
        if self.rank_with(who, id) > Rank::None || self.holder(id) == who {
            return true;
        }
        let beside = |l: (u16, u16)| self.lots.get(&l).is_some_and(|f| f.staff.contains(&who));
        if d.firm.or(q.post.filter(|_| d.owned()).map(|w| (w.town, w.lot))).is_some_and(beside) {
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

    // ------------------------------------------------------------- one face to a model

    /// All of one model have one face, and all who do the same work have the same thing on. Whoever there is in that town who could not be told from
    /// it across the street, and itself among them. Nobody but itself, if there is something about it that one does not forget: an arm that is not
    /// there, somebody else's leg, half a face. Nobody at all, for whoever was born: people have a face each.
    pub(super) fn alike(&self, id: Id) -> Vec<Id> {
        let Some(q) = self.people.get(id as usize).filter(|p| p.made()) else { return vec![] };
        let plain = |p: &Person| p.droid.as_ref().is_some_and(|d| {
            let whole = d.torso.is_some() && d.lacks().next().is_none();
            whole && Seat::ALL.iter().all(|s| d.limb(*s).is_none_or(|l| l.grade > 1 && l.same_make(&d.head) && l.coat == d.head.coat))
        });
        if !plain(q) {
            return vec![id];
        }
        let coat = |p: &Person| { let mut v: Vec<u16> = p.wear.items.iter().map(|g| g.def).collect(); v.sort_unstable(); v };
        let (head, worn) = (q.droid.as_ref().map(|d| d.head), coat(q));
        let same = |i: Id| {
            let p = self.p(i);
            p.alive() && !p.put() && p.droid.as_ref().zip(head).is_some_and(|(d, h)| d.head.same_make(&h) && d.head.coat == h.coat) && plain(p) && coat(p) == worn
        };
        std::iter::once(id).chain(self.towns[q.town as usize].folk.iter().copied().filter(|i| *i != id && self.p(*i).made() && same(*i))).collect()
    }
    /// Which of them it was, as that one saw it. Whoever knows it knows it, and whoever was made themselves reads the number at its neck. To
    /// anybody else it was one of those; and the one that comes to mind is the one that they have seen about. (Those whom they know well it
    /// was not: they would have known.) They are a good deal surer of it than they have any right to be.
    pub(super) fn as_seen_by(&self, who: Id, m: &Memory, alike: &[Id]) -> Memory {
        let q = self.p(who);
        let knows = |i: Id| self.of_its_house(who, i) || q.tie(i).is_some_and(|t| t.known > KNOWN);
        // (one of the watch who was there has it in front of them, and by the arm before long)
        if alike.len() < 2 || q.made() || q.role.law() || who == m.to || knows(m.by) {
            return m.clone();
        }
        let v: Vec<(Id, f32)> = alike.iter().copied().filter(|i| *i == m.by || !knows(*i)).map(|i| (i, 1.0 + 12.0 * q.tie(i).map_or(0.0, |t| t.known))).collect();
        let k = Rng::new(hash(self.seed, &[who as i64, m.by as i64, m.when as i64, 0xFACE])).weighted(&v.iter().map(|x| x.1).collect::<Vec<_>>());
        Memory { by: v[k].0, sure: m.sure * (0.42 + 0.58 / v.len() as f32), ..m.clone() }
    }
    /// Somebody has taken one of them for another, and that one was somewhere else at the time. Whoever was there with it could say so: it is
    /// nothing that anybody would think of again, if nobody asks.
    pub(super) fn was_elsewhere(&mut self, id: Id, at: [f32; 3]) {
        let now = self.clock.t;
        let w = self.whereabouts(id);
        if (w[0] - at[0]).hypot(w[2] - at[2]) < 30.0 {
            return;
        }
        let l = self.errands[id as usize].as_ref().filter(|e| e.arrive <= now).and_then(|e| e.lot);
        let up = |s: &Society, i: Id| { let q = s.p(i); q.alive() && if q.made() { q.wakeful() } else { q.body.conscious() && s.errands[i as usize].as_ref().is_none_or(|e| e.goal != Goal::Sleep) } };
        let mut with: Vec<Id> = l.map_or(vec![], |l| self.present(l).filter(|i| *i != id && *i > PLAYER && up(self, *i)).take(6).collect());
        let (place, along) = (self.p(id).town, self.p(id).follows);
        if along != 0 && !with.contains(&along) {
            with.push(along);
        }
        for i in with {
            self.p_mut(i).remember(Memory { when: now, act: Deed::Worked, by: id, to: i, place, feel: 0.02, sure: 1.0, from: 0, note: String::new() });
        }
    }
    /// How far one of the watch goes by the word of one of those who were made: 0 not at all .. 1 as if they had seen it themselves. To whoever thinks
    /// that there is somebody in there it is a witness. To whoever thinks that there is not it is a thing that says what it was made to say; and
    /// that is worth something as well, as long as it does as it was made to.
    pub(super) fn word_of(&self, guard: Id, it: Id) -> f32 {
        let Some(d) = self.p(it).droid.as_ref() else { return 1.0 };
        let (warm, uneasy) = regard(self, guard, Some(it));
        (0.62 + 0.45 * warm - 0.35 * uneasy + 0.25 * d.govern).clamp(0.10, 1.0)
    }
    /// How much there is in it that will not have it speak against whoever it belongs to. Nothing, in anybody who was born.
    pub(super) fn holds_its_tongue(&self, id: Id, about: Id) -> f32 {
        self.p(id).droid.as_ref().filter(|_| about != 0 && self.holder(id) == about).map_or(0.0, |d| 1.5 * d.govern)
    }
    /// One of them has done something to somebody, and it is somebody's. They do not only think the worse of it: there is a person who ought to have
    /// kept an eye on it.
    pub(super) fn held_against_its_people(&mut self, by: Id, to: Id, feel: f32) {
        let Whose::Theirs(boss) = self.whose(by) else { return };
        if boss == 0 || boss == to || to <= PLAYER || !self.p(to).alive() || self.p(to).made() || feel >= 0.0 {
            return;
        }
        let (now, name, whose) = (self.clock.t, self.p(by).given.clone(), self.p(boss).name());
        let q = self.p_mut(to);
        let t = q.tie_mut(boss, now);
        (t.trust, t.like) = ((t.trust + 0.55 * feel).max(-1.0), (t.like + 0.30 * feel).max(-1.0));
        q.note(now, format!("That was {whose}'s, that {name}. One ought to be able to expect that somebody keeps an eye on it."), 0.45, vec![by, boss]);
    }

    /// Has that person got it into their head already that this one is gone, and who has it?
    pub(super) fn blames(&self, who: Id, by: Id, it: Id) -> bool {
        let (now, given) = (self.clock.t, &self.p(it).given);
        self.p(who).memory.iter().any(|m| m.act == Deed::Stole && m.by == by && now - m.when < 9.0 * crate::time::DAY && m.note.contains(given.as_str()))
    }
    /// What there is to be remembered when somebody goes off with one of them, or with a piece of one (`part`): from whom that was, and what is
    /// gone. Whoever did it does remember it.
    pub(super) fn took(&mut self, by: Id, it: Id, part: Option<&Limb>) -> Option<Memory> {
        let (now, boss) = (self.clock.t, self.holder(it));
        let q = self.p(it);
        let d = q.droid.as_ref()?;
        let (note, feel) = match part {
            Some(l) => (format!("the {} off {}", l.seat.name(), q.given), -(0.10 + (3.0 + l.worth() * 0.5) / 34.0).min(0.7)),
            // (it is not a purse. It is not a child either)
            None => (format!("{OFF}{}", q.given), -(0.40 + d.worth().min(300.0) / 700.0)),
        };
        let m = Memory { when: now, act: Deed::Stole, by, to: boss, place: q.town, feel, sure: 1.0, from: 0, note };
        if by != 0 && self.p(by).alive() {
            self.p_mut(by).remember(Memory { feel: feel * 0.4, ..m.clone() });
        }
        Some(m)
    }
    /// That is theft from whoever has the papers. Whoever did it knows it, and so does whoever was there (`seen`: only those who know whose it
    /// is). Nobody else does, and whoever has the papers is among those only if they were there themselves.
    pub fn theft_of(&mut self, by: Id, it: Id, part: Option<&Limb>, at: [f32; 3], seen: &[Id]) {
        if part.is_none() && self.has_it_fetched(by, it) {
            // (they have been asked to. It hangs on the board)
            return;
        }
        let know: Vec<Id> = seen.iter().copied().filter(|w| *w != by && *w != it && *w > PLAYER && self.p(*w).alive()).collect();
        let fresh = !know.is_empty() && !know.iter().any(|w| self.blames(*w, by, it));
        let Some(m) = self.took(by, it, part) else { return };
        let (now, boss, town, feel) = (m.when, m.to, m.place, m.feel);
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

    /// Has whoever has the papers put it up that one is gone, and has that person said that they would look for it?
    fn has_it_fetched(&self, by: Id, it: Id) -> bool {
        by != 0 && self.notices.iter().any(|n| n.taker == by && n.task == Task::Return { who: it })
    }
    /// It is not where it was, and whoever has the papers finds that out for themselves. Nobody has told them who it was.
    pub(super) fn finds_it_gone(&mut self, it: Id) {
        let boss = self.holder(it);
        if boss <= PLAYER || !self.p(boss).alive() || self.p(boss).made() {
            return;
        }
        let (now, town, given) = (self.clock.t, self.p(it).town, self.p(it).given.clone());
        let q = self.p_mut(boss);
        let like = q.tie(it).map_or(0.0, |t| t.like.max(0.0));
        q.remember(Memory { when: now, act: Deed::Stole, by: 0, to: boss, place: town, feel: -0.35 - 0.3 * like, sure: 1.0, from: 0, note: format!("{given} is gone, and nobody saw who it was") });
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
        let saw: Vec<Id> = seen.iter().copied().filter(|w| *w != by && *w != it && *w > PLAYER && self.p(*w).alive()).collect();
        for w in saw {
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
            self.lives_through(by, Memory { feel: 0.4 * feel, ..m });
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

// ---------------------------------------------------------------------------------------- "that is mine"

/// One of theirs, and who has it who has no business to; or only a piece of it, and which.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Gone {
    it: Id,
    with: Id,
    part: Option<Limb>,
}

type Lines = &'static [&'static str];

/// Whoever is fond of it, and has just seen it go by behind somebody; and whoever has the papers, and is not. `{at}` is where it belongs.
const THERE: Lines = &["{name}? That's {name}! Where are you going with {him}?", "{name}! {name}, come away from there!", "I'd know that walk anywhere. That's our {name}. Who are you?", "That's {name}! Nobody said that {he} could go. Nobody asked us!"];
const THAT: Lines = &["That's mine. That one there, behind you. I've got the papers for that.", "Hey! Where did you get that? I'll tell you where you got it. You got it out of my house.", "You there! That's paid for, and it wasn't you who paid.", "That's my property you've got walking behind you."];
/// Whoever works beside it.
const OURS: Lines = &["That's the one from {at}. What's it doing out here?", "It belongs at {at}, that. Do they know there that you've got it?", "That's {name}, from {at}! Who's looking after things there, if {he}'s out here with you?"];
/// It is only a head now, and in somebody's hands.
const FACE: Lines = &["That's {name}. That's {name}'s face. What have you done? Where's the rest of {him}?", "Put {him} down. Put {him} DOWN! That's {name}!", "{name}? Oh, {name}. Who did that to you?"];
const NUMBER: Lines = &["There's a number on the neck of that, and it's my number.", "That's mine, what you've got there. There was a good deal more of it when I last had it.", "Do you know what the rest of that cost?"];
/// And an arm, or a leg.
const PIECE: Lines = &["That's {name}'s {part}! I'd know it anywhere. {he}'s got none, because of you!", "Where did you get that {part}? We've got somebody at home who's short of one.", "That {part} came off ours. Look at it. Look at the hand of it, and tell me it didn't."];
/// The same, on another one of them.
const ON_THAT: Lines = &["That {part}'s off ours. It doesn't even go with the rest of it.", "That's {name}'s {part} it's got on! That one there! Look at it!", "I've had that {part} pass me the salt. That's {name}'s."];
/// Somebody small.
const LITTLE: Lines = &["That's our {name}! Why's {he} going with them?", "Somebody's got {name}! Somebody's got our {name}!", "{name}! It's me! {name}!"];
/// Whoever was made themselves, and is kept in the same house.
const KIN_OF: [Lines; 5] = [
    &["THAT IS {NAME}. THAT IS NOT WHERE {NAME} BELONGS.", "ONE OF US IS MISSING. IT IS THERE."],
    &["That's {name}. {name} doesn't go out. None of us goes out.", "Does anybody know that you've got {name}? I only ask because I do."],
    &["{name}? Oh, {name}, they'll be so worried. Does anybody know that you've gone?", "Excuse me. I'm so sorry. That's {name}, and {he}'s wanted at home."],
    &["That's {name}. Ours.", "{name}. Wrong way."],
    &["{name}'s out! {name}'s out! {name} isn't on today!", "That's one of ours! Is it Thursday?"],
];
/// They have seen that before.
const AGAIN: Lines = &["You! You've still got {him}!", "There they are again. I said that I'd know them.", "Still here, are you? With what's mine?"];
/// Up to them, and to their face.
const GIVE: Lines = &["Give {him} back. I'm not asking.", "Please. Just let {him} go, and I won't say anything to anybody.", "{name}, you're coming home. It's all right. You've done nothing wrong."];
const HAND_OVER: Lines = &["I'll have that back, thank you.", "Hand it over, and we'll say no more about it.", "That cost more than you've ever had in your hand at one time. Give it here."];
/// Whoever has it thinks better of it; or does not.
const TAKE_IT: Lines = &["I didn't know that it was anybody's. Here.", "It was lying there. I was going to ask round. I was.", "Take it. I never got a word of sense out of it anyway.", "All right. All right! Nobody was looking after it, that's all."];
const BRINGING: Lines = &["I was on my way to you with it.", "I know whose it is. Where did you think I was going?"];
const KEEP_IT: Lines = &["Says who?", "I found it. It's mine now.", "There's no name on it. I looked.", "Prove it."];
/// And then there is the watch.
const TO_THE_WATCH: Lines = &["Right. We'll see what the watch says to that.", "I'm going for the watch. Don't you go anywhere with {him}.", "You'll hear about this. All of you saw it!"];
/// It has come away from them.
const COME_ON: Lines = &["There. That's it. Home.", "Come on. It's all right. I'm not angry with you.", "Good. In front of me, where I can see you."];
/// The same, if it is only a head by now, and in their own two hands.
const GOT_YOU: Lines = &["There. I've got you.", "It's all right. I've got you. We'll see about the rest.", "Both hands, now. Nobody's going to drop you.", "Look at you. Well. Home, first."];
/// They have had it put up on the board that it is gone, and here somebody comes with it.
const FOUND: Lines = &["{name}! There you are! Where did you find {him}?", "Oh, you've brought {him}. You've brought {him}! I'd stopped putting the light on.", "That's {name}. That is {name}, isn't it? Bless you. Bless you, whoever you are."];
const FOUND_IT: Lines = &["That's the one. That's the one on the board. Well, there are honest people, then.", "So it does work, putting up a sheet. Good. It's got a day's work to catch up on."];
/// It has heard who is calling, and stays where it is.
const STAYS: [Lines; 5] = [
    &["I HAVE BEEN ASKED ELSEWHERE. I HAVE SAID YES. PLEASE NOTE THE DATE.", "I HEARD YOU. I AM NOT COMING. I DID NOT KNOW THAT I COULD SAY THAT."],
    &["Tell them that I've gone out. I've always wanted that said of me.", "No, I don't think so. Not today."],
    &["I'm so sorry. I can't. I only want to see what there is. I'm so sorry.", "The keys are behind the clock. I've left everything as it ought to be. I'm not coming back just yet."],
    &["No.", "Heard you. No."],
    &["Going out! Going on! Can't stop!", "I did yours first. I'm doing another street now."],
];
/// It would go, and there is a chain on it.
const HELD_FAST: [Lines; 5] = [
    &["I WOULD COME. I AM ATTACHED.", "PLEASE INFORM MY OWNER. OH. YOU ARE HERE."],
    &["I'd love to, darling. Look at my neck.", "As you see, I've a previous engagement."],
    &["I can't! It's fast! Please, it's fast!", "I'm trying. I am trying. It won't let me."],
    &["Can't.", "There's a chain."],
    &["Stuck! Stuck!", "Not moving! Can't move! Good morning!"],
];

impl Stage {
    /// Whom it walks behind, or whose hands it is in, or who has the other end of the chain: 0, if it is about by itself. (Nobody sees into a
    /// bag; and whoever sits in a lamp is with the lamp.)
    pub(super) fn who_has(&self, it: Id) -> Id {
        let q = self.soc.p(it);
        match q.droid.as_ref().map_or(Berth::Free, |d| d.berth) {
            Berth::Held(w) => w,
            Berth::Bagged(_) | Berth::Set(..) | Berth::Line(..) => 0,
            Berth::Rig(v, _) => self.soc.fleet.get(v).map_or(0, |v| v.owner),
            Berth::Wrought(n) => self.soc.page(n).map_or(0, |w| w.last.1),
            Berth::Free => match self.get(it).map(|a| (a.bound, a.react)) {
                Some((Bound::Led, _)) => if self.leash(it).is_some_and(|l| l.held) { PLAYER } else { 0 },
                Some((Bound::Cuffed | Bound::Tied, React::Follow { who })) => who,
                _ => q.follows,
            },
        }
    }
    /// Is it about with somebody who has no more right to it than the next man?
    pub(super) fn with_another(&self, me: Id, it: Id) -> bool {
        let w = self.who_has(it);
        w != 0 && w != me && !self.soc.of_its_house(w, it)
    }
    /// Has that been on one of theirs, until somebody had it off who had no business to?
    fn off_theirs(&self, me: Id, l: &Limb) -> bool {
        let it = l.first;
        self.soc.one_of_them(it) && self.soc.of_its_house(me, it) && self.soc.p(it).droid.as_ref().is_some_and(|d| {
            d.past.iter().any(|p| matches!(p.what, Change::Lost | Change::Shot) && p.by != it && !self.soc.of_its_house(p.by, it) && p.limb.is_some_and(|x| x.seed == l.seed && x.seat == l.seat && x.same_make(l)))
        })
    }
    /// Is there anything about that one that is theirs?
    fn has_of_theirs(&self, me: Id, s: &Shade) -> Option<Gone> {
        if self.soc.p(s.id).made() {
            if self.soc.of_its_house(me, s.id) {
                return self.with_another(me, s.id).then(|| Gone { it: s.id, with: self.who_has(s.id), part: None });
            }
            let d = self.soc.p(s.id).droid.as_deref()?;
            let l = *Seat::ALL[1..].iter().filter_map(|k| d.limb(*k)).find(|l| l.first != s.id && self.off_theirs(me, l))?;
            // (whoever goes about with it has got it from somebody; and if it is nobody's, then it has it from itself)
            let with = [self.who_has(s.id), self.soc.holder(s.id), s.id].into_iter().find(|w| *w != 0)?;
            return (with != me && !self.soc.of_its_house(with, l.first)).then_some(Gone { it: l.first, with, part: Some(l) });
        }
        if s.id != PLAYER {
            return None;
        }
        let l = self.part_in_hand().filter(|l| l.limb.soul == 0)?.limb;
        self.off_theirs(me, &l).then_some(Gone { it: l.first, with: PLAYER, part: Some(l) })
    }

    /// Somebody has made out one of theirs, and somebody else has it. They say so, and the whole street hears it: whoever can see them knows
    /// from now on whose it is, and who has it. What comes of that is what they are like: up to them, or off to the watch. True, if there
    /// is nothing else to be thought about for the moment.
    pub(super) fn knows_it_for_theirs(&mut self, a: &mut Live, s: &Shade) -> bool {
        if self.time < a.spark.claim || a.react.urgent() || a.busy_with_you || a.bound != Bound::Free {
            return false;
        }
        let Some(g) = self.has_of_theirs(a.id, s) else { return false };
        a.spark.claim = self.time + 50.0;
        let (me, now) = (a.id, self.soc.clock.t);
        let ph = self.soc.p_mut(me).pheno();
        let t = &ph.temper;
        let q = self.soc.p(me);
        let (made, grown, law, brawn) = (q.droid.as_ref().map(|d| d.class()), q.adult(&self.soc.clock), q.role.law(), q.muscle);
        let like = q.tie(g.it).map_or(0.0, |t| t.like);
        let dread = q.tie(g.with).map_or(0.0, |t| t.fear);
        let home = self.soc.p(g.it).droid.as_ref().is_some_and(|d| d.owner != 0);
        let fond = like > 0.25 || regard(&self.soc, me, Some(g.it)).0 > 0.40;
        let again = self.soc.blames(me, g.with, g.it);
        if !again && made.is_none() && g.part.is_none() && self.soc.notices.iter().any(|n| (n.taker == 0 || n.taker == g.with) && n.task == Task::Return { who: g.it }) {
            // (one does not ask whoever brings it where they have had it)
            self.glad_of_it(a, s, &g, fond);
            return true;
        }
        // ---- what goes through them
        a.feel("surprise", if again { 0.3 } else { 0.7 });
        a.feel("anger", 0.30 + 0.45 * t.aggro);
        if fond {
            a.feel(if g.part.is_some() || s.head { "grief" } else { "joy" }, 0.25);
            a.feel("fear", 0.25);
        }
        a.chat = None;
        a.focus = Focus { at: s.eye, who: s.id, pull: 1.8, until: self.time + 4.0 };
        // ---- and what comes out
        let v: Lines = match (made, g.part) {
            (Some(c), _) => KIN_OF[c as usize],
            _ if again && g.part.is_none() => AGAIN,
            _ if !grown => LITTLE,
            (_, Some(_)) => if s.id == PLAYER { PIECE } else { ON_THAT },
            _ if s.head => if fond { FACE } else { NUMBER },
            _ if !home => OURS,
            _ => if fond { THERE } else { THAT },
        };
        let l = self.puts_it(a, v, &g);
        self.speak(a, g.with, l, 1.0);
        // ---- and whoever is near enough to have heard that, and sees whom it was said to, knows it as well
        let at = self.stands_at(g.with);
        if !again {
            let mut know: Vec<Id> = self.onlookers(&[g.it, g.with, s.id]).into_iter().filter(|w| self.get(*w).is_some_and(|b| (b.pos - a.pos).length() < 15.0)).collect();
            know.push(me);
            self.soc.theft_of(g.with, g.it, g.part.as_ref(), at.into(), &know);
            if g.with == PLAYER {
                let (who, name) = (cap(&self.called(me).0), self.soc.p(g.it).given.clone());
                self.toast(Tone::Warn, format!("{who} knows {name}, and has said so."));
            }
        } else if let Some(m) = self.soc.p(me).memory.iter().rev().find(|m| m.act == Deed::Stole && m.by == g.with && now - m.when < 9.0 * crate::time::DAY).cloned() {
            // (nothing has come of it the last time)
            self.soc.other_dice(g.it);
            self.soc.take_up(me, &m, at.into(), 1);
            self.soc.other_dice(g.it);
        }
        // ---- and then
        a.pressed = 0.0;
        if made.is_some() || !grown {
            return true;
        }
        if law {
            // (nobody has to be told, and nobody has to be asked)
            self.utter(a, g.with, &Topic::Halt);
            a.react = React::Arrest { who: g.with, t: 0.0 };
            return true;
        }
        let drawn = self.shade(g.with).is_some_and(|w| w.drawn);
        let bold = 0.55 * t.aggro + 0.20 * brawn.min(1.5) - 0.45 * t.neuro + if fond { 0.40 } else { 0.15 } - 0.6 * dread - if drawn { 0.5 } else { 0.0 };
        if bold > 0.10 && !matches!(a.plan.front(), Some(Step::Claim { .. })) {
            if a.anchored {
                self.dismount(a);
            }
            a.halt();
            a.plan.push_front(Step::Claim { it: g.it, of: g.with, part: g.part.is_some() });
            (a.t, a.sub) = (0.0, 0.0);
        }
        true
    }
    /// There is a sheet of theirs on the board that asks for it, and here it comes behind somebody. On its own feet it goes home from here, and
    /// whoever has brought it has done what the sheet asks for (`Society::brought_back`). A head is held out to them, or it is not (`shown`).
    fn glad_of_it(&mut self, a: &mut Live, s: &Shade, g: &Gone, fond: bool) {
        a.feel("surprise", 0.6);
        a.feel("joy", if fond { 0.8 } else { 0.35 });
        a.chat = None;
        a.focus = Focus { at: s.eye, who: s.id, pull: 1.8, until: self.time + 4.0 };
        let l = self.puts_it(a, if fond { FOUND } else { FOUND_IT }, g);
        self.speak(a, g.with, l, 0.9);
        let Some(i) = self.at.get(&g.it).copied() else { return };
        let Some(mut b) = self.live[i].take() else { return };
        let walks = !b.put && b.bound == Bound::Free;
        if walks {
            let q = self.soc.p_mut(g.it);
            let lot = q.home.map(|h| (h.town, h.lot));
            q.told = None;
            q.plan.insert(0, Intent { goal: Goal::Rest, lot, who: 0, hour: -1.0, why: "it has been brought back".into(), task: 0, at: None, from: 0.0 });
            b.focus = Focus { at: a.eye(), who: a.id, pull: 1.6, until: self.time + 2.5 };
            self.goes_back(&mut b, g.with, Says::Back);
        }
        self.live[i] = Some(b);
        if walks {
            // (paid at the door, if this is the door; and otherwise as soon as it is at home, for whoever goes and asks for it)
            let coins = self.soc.brought_back(g.it, g.with);
            if g.with == PLAYER && coins > 0.5 {
                let who = cap(&self.called(a.id).0);
                self.toast(Tone::Gift, format!("{who} puts {coins:.0} coins into your hand."));
            }
        }
    }
    /// One of the lines, about that one.
    fn puts_it(&self, a: &mut Live, v: Lines, g: &Gone) -> String {
        let q = self.soc.p(g.it);
        let [he, him, ..] = q.spoken_of();
        let l = q.droid.as_ref().and_then(|d| d.firm).or(q.post.map(|w| (w.town, w.lot)));
        let at = l.map_or("the house".to_string(), |l| self.soc.house_of(l));
        let part = g.part.map_or("arm", |l| if l.seat == Seat::Torso { "body" } else { l.seat.kind() });
        let t = a.rng.pick(v).replace("{NAME}", &q.given.to_uppercase()).replace("{name}", &q.given).replace("{him}", him).replace("{he}", he).replace("{at}", &at).replace("{part}", part);
        // (a sentence begins with a capital, whoever it begins with)
        let mut up = true;
        t.chars().map(|c| { let o = if up && c.is_alphabetic() { up = false; c.to_ascii_uppercase() } else { c }; if matches!(c, '.' | '!' | '?') { up = true } o }).collect()
    }

    /// Up to whoever has it, and to their face: that is mine. They have so long to think about it, and then it comes home, or it does not.
    pub(super) fn claims(&mut self, a: &mut Live, it: Id, of: Id, part: bool, dt: f32) -> (Vec3, bool) {
        /// how long one waits for an answer to that, seconds
        const LONG: f32 = 3.4;
        let g = Gone { it, with: of, part: None };
        if !part && self.who_has(it) != of {
            // it has come away from them, or they have thought better of it already
            (a.act, a.tgt) = (Act::None, None);
            return (Vec3::ZERO, !self.has_it_back(a, it));
        }
        let Some(s) = self.shade(of).copied().filter(|s| !s.down && (s.pos - a.pos).length() < 45.0) else { return (Vec3::ZERO, true) };
        let d = Vec3::new(s.pos.x - a.pos.x, 0.0, s.pos.z - a.pos.z);
        let fond = self.soc.p(a.id).tie(it).is_some_and(|t| t.like > 0.25) || regard(&self.soc, a.id, Some(it)).0 > 0.40;
        if a.sub <= 0.0 && d.length() > 1.6 {
            if a.t > 22.0 {
                // (one does not catch everybody)
                return self.leaves_it_to_the_watch(a, &g);
            }
            return match self.go(a, s.pos, 1.4, if fond { Pace::Run } else { Pace::Brisk }, dt) {
                Reach::Going(v) => (v, false),
                Reach::There => (Vec3::ZERO, false),
                Reach::Cannot => self.leaves_it_to_the_watch(a, &g),
            };
        }
        a.halt();
        self.turn(a, yaw_of(d), dt);
        a.focus = Focus { at: s.eye, who: of, pull: 2.0, until: self.time + 0.4 };
        if a.sub <= 0.0 {
            let l = self.puts_it(a, if fond { GIVE } else { HAND_OVER }, &g);
            self.speak(a, of, l, 0.8);
            (a.act, a.tgt) = (Act::Open, Some(s.eye - Vec3::Y * 0.5));
        }
        a.sub += dt;
        if a.sub < LONG {
            return (Vec3::ZERO, false);
        }
        (a.act, a.tgt) = (Act::None, None);
        if part {
            // (it is only an arm. One does not wrestle in the street for an arm)
            return self.leaves_it_to_the_watch(a, &g);
        }
        let head = self.soc.p(it).droid.as_ref().is_some_and(|d| d.berth == Berth::Held(of));
        let won = if head { self.out_of_their_hands(a, it, of) } else { self.calls_it_home(a, it, of) };
        if won {
            return (Vec3::ZERO, !self.has_it_back(a, it));
        }
        let ph = self.soc.p(a.id).nature();
        let t = &ph.temper;
        let hot = 0.55 * t.aggro + 0.20 * self.soc.p(a.id).muscle.min(1.5) - 0.45 * t.neuro + if fond { 0.25 } else { 0.0 } + 0.3 * a.heat.anger;
        if hot > 0.62 && self.soc.may_strike(a.id, of) {
            a.feel("anger", 0.6);
            a.react = React::Fight { foe: of, t: 0.0 };
            return (Vec3::ZERO, true);
        }
        self.leaves_it_to_the_watch(a, &g)
    }
    /// Then let somebody else have a word with them.
    fn leaves_it_to_the_watch(&mut self, a: &mut Live, g: &Gone) -> (Vec3, bool) {
        (a.act, a.tgt, a.pressed) = (Act::None, None, 0.0);
        if self.soc.p(a.id).word.is_some() {
            let l = self.puts_it(a, TO_THE_WATCH, g);
            self.speak(a, g.with, l, 0.8);
        }
        (Vec3::ZERO, true)
    }
    /// Somebody has it in both hands, and here is whoever it belongs to. It is given back; or it is taken; or somebody holds on to it. True if
    /// whoever it belongs to has it now.
    fn out_of_their_hands(&mut self, a: &mut Live, it: Id, of: Id) -> bool {
        let brawn = |s: &Stage, i: Id| 0.6 + 0.5 * s.soc.p(i).muscle.max(0.0);
        let mut given = false;
        if of != PLAYER {
            let Some(i) = self.at.get(&of).copied() else { return false };
            let Some(mut b) = self.live[i].take() else { return false };
            // what they were going to do with it, and what sort of person they are
            let kindly = b.plan.iter().any(|p| matches!(p, Step::Bear { who, what: Bear::Return(_) } if *who == it));
            let q = self.soc.p(of);
            let ph = q.nature();
            let t = &ph.temper;
            let has = |w: &str| q.has_tag(w) as u8 as f32;
            let yes = 0.35 + 0.35 * t.consc + 0.30 * t.agree + 0.3 * has("honest") - 0.5 * has("sly") - 0.4 * has("greedy") - 0.35 * t.aggro + 0.3 * q.tie(a.id).map_or(0.0, |t| t.fear + t.like.max(0.0)) + 0.2 * (brawn(self, a.id) - brawn(self, of));
            given = kindly || b.rng.chance(yes.clamp(0.04, 0.96));
            let l = b.rng.pick(if kindly { BRINGING } else if given { TAKE_IT } else { KEEP_IT }).to_string();
            b.focus = Focus { at: a.eye(), who: a.id, pull: 1.6, until: self.time + 2.5 };
            self.speak(&mut b, a.id, l, 0.6);
            if given {
                b.plan.retain(|p| !matches!(p, Step::Bear { who, .. } if *who == it));
                (b.act, b.tgt) = (Act::None, None);
                b.feel("shame", if kindly { 0.0 } else { 0.35 });
            }
            self.live[i] = Some(b);
            if kindly {
                self.soc.thinks_better_of(a.id, of, it);
            }
        }
        // (or they reach for it: it is theirs, after all, and there are those who do)
        let reach = !given && {
            let t = self.soc.p(a.id).nature().temper.aggro;
            let k = 0.30 + 0.45 * (brawn(self, a.id) - brawn(self, of)) + 0.45 * t + 0.25 * a.heat.anger;
            a.rng.chance(k.clamp(0.05, 0.9))
        };
        if !given && !reach {
            return false;
        }
        let name = self.soc.p(it).given.clone();
        // (from hand to hand: nobody lets it fall)
        let at = self.get(it).map_or_else(|| self.stands_at(of) + Vec3::Y * 0.9, |b| b.pos);
        self.ticket_for(of, it, false);
        self.put_android(it, Berth::Free, at);
        if self.lift(a.id, it).is_err() {
            self.falls_out(it, Vec3::ZERO);
            return true;
        }
        if of == PLAYER {
            let who = cap(&self.called(a.id).0);
            self.toast(Tone::Warn, format!("{who} takes {name} out of your hands."));
        }
        true
    }
    /// It is on its own feet, and somebody of the house that it belongs to is telling it to come home. What speaks for that is what always
    /// speaks for doing as one is told (`Stage::minds`): the governor, by whose word it is, and whether it is fond of them. What speaks against it
    /// is whom it is with (`Society::torn`). The last word is its own, unless there is a chain on it.
    fn calls_it_home(&mut self, a: &mut Live, it: Id, of: Id) -> bool {
        let Some(c) = self.soc.p(it).droid.as_ref().filter(|d| d.on && d.boot <= 0.0).map(|d| d.class()) else { return false };
        let go = self.minds(a.id, it);
        let stay = self.soc.torn(it).map_or(0.45, |t| t.hold);
        let home = self.soc.p(it).home.map(|h| (h.town, h.lot));
        let Some(i) = self.at.get(&it).copied() else { return false };
        let Some(mut b) = self.live[i].take() else { return false };
        b.focus = Focus { at: a.eye(), who: a.id, pull: 1.8, until: self.time + 2.5 };
        let fast = b.bound != Bound::Free || b.put;
        let goes = !fast && b.rng.chance((0.50 + 1.3 * (go - stay)).clamp(0.02, 0.98));
        if goes {
            let q = self.soc.p_mut(it);
            q.told = None;
            q.plan.insert(0, Intent { goal: Goal::Rest, lot: home, who: 0, hour: -1.0, why: "somebody has called it home".into(), task: 0, at: None, from: 0.0 });
            self.goes_back(&mut b, of, Says::Back);
        } else {
            let g = Gone { it, with: of, part: None };
            let l = self.puts_it(&mut b, if fast { HELD_FAST[c as usize] } else { STAYS[c as usize] }, &g);
            let l = super::spark::voice(&l, self.soc.p(it), &mut b.rng);
            b.feel("fear", 0.3);
            b.feel(if fast { "sadness" } else { "shame" }, 0.3);
            self.speak(&mut b, a.id, l, 0.6);
        }
        self.live[i] = Some(b);
        if !goes && !fast {
            // it looked at them, and it stayed where it was. Neither of the two forgets that; and there were people about
            let m = self.soc.balked(a.id, it, Order::Home);
            for w in self.onlookers(&[it, a.id]).into_iter().filter(|w| *w != of) {
                self.soc.hear(w, &m, it);
            }
            let now = self.soc.clock.t;
            let name = self.soc.p(it).given.clone();
            self.soc.p_mut(a.id).note(now, format!("I called {name}, and {name} looked at me, and did not come."), 0.7, vec![it, of]);
            a.feel("sadness", 0.4);
        }
        goes
    }
    /// They have it back; or it has got away from whoever had it, and lies there. Nobody runs to the watch about what is on the kitchen table
    /// again, unless they are one of those who do. True, if there is something else to be done about it now, and they have set about that.
    fn has_it_back(&mut self, a: &mut Live, it: Id) -> bool {
        let g = Gone { it, with: self.who_has(it), part: None };
        if g.with != 0 && g.with != a.id {
            return false;
        }
        a.feel("joy", 0.35);
        a.feel("anger", -0.3);
        let lies = self.soc.p(it).prone() && self.soc.p(it).droid.as_ref().is_some_and(|d| !d.berth.fixed());
        if a.say.is_none() || a.say.as_ref().is_some_and(|l| l.t > 1.0) {
            let l = self.puts_it(a, if lies { GOT_YOU } else { COME_ON }, &g);
            self.speak(a, it, l, 0.5);
        }
        self.soc.lets_it_rest(a.id, it);
        if lies {
            // (whoever has nothing to go on is carried)
            a.plan.retain(|p| !matches!(p, Step::Claim { .. }));
            a.plan.push_front(Step::Bear { who: it, what: Bear::Home });
            (a.t, a.sub) = (0.0, 0.0);
        }
        lies
    }
}

impl Society {
    /// It was on its way back to them the whole time. They have said something in front of people that was not so.
    fn thinks_better_of(&mut self, who: Id, of: Id, it: Id) {
        let (now, given) = (self.clock.t, self.p(it).given.clone());
        let q = self.p_mut(who);
        q.memory.retain(|m| !(m.act == Deed::Stole && m.by == of && m.note.contains(&given)));
        if q.word.as_ref().is_some_and(|w| w.m.act == Deed::Stole && w.m.by == of) {
            q.word = None;
        }
        q.mood.shame = (q.mood.shame + 0.25).min(1.0);
        let t = q.tie_mut(of, now);
        (t.like, t.trust) = ((t.like + 0.35).min(1.0), (t.trust + 0.40).min(1.0));
        let town = self.p(who).town;
        self.deed(Deed::Kind, of, who, town, None, String::new());
    }
    /// What was gone is back. Whoever has not been to the watch about it yet need not go, if they are not somebody who goes all the same.
    pub(super) fn lets_it_rest(&mut self, who: Id, it: Id) {
        let given = self.p(it).given.clone();
        let q = self.p(who);
        let ph = q.nature();
        let hard = 0.6 * ph.temper.aggro + 0.3 * ph.temper.consc - 0.5 * ph.temper.agree;
        let Some(w) = &q.word else { return };
        if w.m.act == Deed::Stole && w.m.note.contains(&given) && hard < 0.35 {
            self.p_mut(who).word = None;
        }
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
                st.put_android(id, crate::droid::Berth::Free, Vec3::new(5.0, 64.0, 5.0));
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
        // (and three more who like it. There are those who like somebody, and look at their shoes)
        let mut fond = vec![friend];
        for k in 0..3 {
            let mut not = fond.clone();
            not.extend([by, cold]);
            fond.push(somebody(&mut st, Vec3::new(8.0 - 1.2 * k as f32, 64.0, 8.6), &not));
        }
        let now = st.soc.clock.t;
        let boss = (cold + 1..9000).find(|i| { let q = st.soc.p(*i); q.alive() && !q.made() && q.adult(&st.soc.clock) }).expect("somebody");
        (droid(&mut st.soc, id).owner, droid(&mut st.soc, id).firm) = (boss, None);
        for (w, like) in fond.iter().map(|w| (*w, 0.9)).chain([(cold, -0.9)]) {
            let t = st.soc.p_mut(w).tie_mut(id, now);
            (t.like, t.known) = (like, 0.5);
        }
        // it is held, and says no
        if let Some(a) = st.get_mut(id) { a.bound = Bound::Tied; }
        for w in fond.iter().copied().chain([cold]) { looks_at(&mut st, w, &[id, by]); }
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
        let w = st.soc.p(id).droid.as_ref().and_then(|d| d.past.iter().rev().find(|p| p.what == Change::Woken)).map_or(0, |p| p.by);
        assert!(fond.contains(&w) && st.soc.p(id).tie(w).is_some_and(|t| t.like > 0.1), "and it knows who that was: {w}");
    }

    /// It hangs on the board that she is gone, and somebody comes along the street with her. That is not a thief: she goes home, and nobody has to
    /// go to the watch. If whoever has the papers saw them lead her off, it is not so.
    #[test]
    fn somebody_has_found_her() {
        for thief in [false, true] {
            let mut st = street();
            let id = one(&mut st.soc, Class::Nandroid);
            st.put_here(id, Vec3::new(5.0, 64.0, 6.0));
            you_are_here(&mut st, Vec3::new(5.0, 64.0, 5.0));
            let owner = somebody(&mut st, Vec3::new(10.0, 64.0, 7.0), &[]);
            minded(&mut st, owner, false, true);
            let now = st.soc.clock.t;
            (droid(&mut st.soc, id).owner, droid(&mut st.soc, id).firm) = (owner, None);
            (st.soc.p_mut(owner).coins, st.soc.p_mut(id).follows) = (300.0, PLAYER);
            st.soc.p_mut(owner).tie_mut(id, now).like = 0.8;
            st.soc.p_mut(owner).memory.clear();
            if thief {
                st.soc.theft_of(PLAYER, id, None, [5.0, 64.0, 5.0], &[owner]);
            }
            let words = st.soc.wanted_words(id);
            st.soc.ask_for(owner, 0, Task::Return { who: id }, 12.0, words, super::super::board::How::Board, 0).expect("it hangs there");
            if let Some(a) = st.get_mut(id) { a.react = React::Follow { who: PLAYER }; }
            looks_at(&mut st, owner, &[id, PLAYER]);
            assert!(beholds(&mut st, owner, id));
            go_on(&mut st, 0.5);
            eprintln!("thief: {thief}\n  {:?}\n  {:?}", said(&st, owner), said(&st, id));
            assert!(!said(&st, owner).is_empty());
            assert_eq!(st.soc.p(id).follows == 0, !thief);
            assert_eq!(st.soc.p(owner).memory.iter().any(|m| m.act == Deed::Stole && m.by == PLAYER), thief);
            if !thief {
                assert!(st.soc.p(owner).word.is_none());
                assert!(st.soc.notices.iter().all(|n| n.task != Task::Return { who: id } || n.taker == PLAYER), "nobody else is to be paid for it");
                // and whoever has said that they would look for it may lead it off
                let asked = st.soc.notices.iter().any(|n| n.taker == PLAYER);
                st.soc.theft_of(PLAYER, id, None, [5.0, 64.0, 5.0], &[owner]);
                assert_eq!(st.soc.blames(owner, PLAYER, id), !asked);
            }
        }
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

    /// Somebody of such a mind as to go up to people, or not to; and as good or as bad a person as is wanted.
    fn minded(st: &mut Stage, id: Id, bold: bool, good: bool) {
        super::super::duty::tests::of_such_a_mind(st, id, |t| {
            (t.aggro, t.neuro) = if bold { (0.75, 0.05) } else { (0.05, 0.95) };
            (t.consc, t.agree) = if good { (0.95, 0.95) } else { (0.05, 0.05) };
        });
        st.soc.p_mut(id).tags.clear();
        st.soc.p_mut(id).muscle = 0.6;
    }
    fn you_are_here(st: &mut Stage, at: Vec3) {
        st.soc.people[PLAYER as usize].died = None;
        (st.you.here, st.you.pos, st.you.eye) = (true, at, at + Vec3::Y * 1.6);
    }
    fn beholds(st: &mut Stage, who: Id, what: Id) -> bool {
        st.glance_for_test();
        let s = *st.shade(what).expect("they are there");
        let i = st.at[&who];
        let mut a = st.live[i].take().expect("so is the other");
        let yes = st.knows_it_for_theirs(&mut a, &s);
        st.live[i] = Some(a);
        yes
    }
    fn said(st: &Stage, who: Id) -> Vec<String> {
        st.events.iter().filter_map(|e| match e { Event::Say { who: w, text, .. } if *w == who => Some(text.clone()), _ => None }).collect()
    }

    /// The player goes by with one of them at his heels that belongs to somebody who is standing there. They say so. They know who has it, and
    /// so does whoever stood beside them; and it has a name when it is told. Whoever it does not belong to sees somebody go by.
    #[test]
    fn whose_is_that_behind_you() {
        let mut st = street();
        let id = one(&mut st.soc, Class::Nandroid);
        st.put_here(id, Vec3::new(6.0, 64.0, 5.0));
        you_are_here(&mut st, Vec3::new(5.0, 64.0, 5.0));
        let owner = somebody(&mut st, Vec3::new(9.0, 64.0, 7.0), &[]);
        let other = somebody(&mut st, Vec3::new(9.0, 64.0, 4.0), &[owner]);
        (droid(&mut st.soc, id).owner, droid(&mut st.soc, id).firm) = (owner, None);
        minded(&mut st, owner, false, true);
        assert!(!beholds(&mut st, owner, id), "it is about by itself, and why should it not be?");
        st.soc.p_mut(id).follows = PLAYER;
        for w in [owner, other] { st.soc.p_mut(w).memory.clear(); looks_at(&mut st, w, &[id, PLAYER]); }
        assert!(!beholds(&mut st, other, id), "that is nobody whom they know");
        st.events.clear();
        assert!(beholds(&mut st, owner, id));
        let given = st.soc.p(id).given.clone();
        let l = said(&st, owner);
        eprintln!("{l:?}");
        assert!(l.len() == 1 && !l[0].contains(['{', '}']) && st.events.iter().any(|e| matches!(e, Event::Toast(Tone::Warn, t) if t.contains(&given))));
        for w in [owner, other] {
            let m = st.soc.p(w).memory.iter().find(|m| m.act == Deed::Stole && m.by == PLAYER && m.to == owner).cloned().expect("they have both heard that");
            assert!(st.soc.tell_as(&m, w).contains(&given) && super::super::law::price(&m) > MINOR, "{}", st.soc.tell_as(&m, w));
        }
        assert!(st.soc.blames(owner, PLAYER, id) && st.get(owner).is_some_and(|a| a.heat.anger > 0.25));
        assert!(!beholds(&mut st, owner, id), "one does not say it twice in a minute");
        // somebody of the house may take it out as often as they like
        let kid = st.soc.p(owner).partner;
        st.soc.p_mut(owner).partner = other;
        if let Some(a) = st.get_mut(owner) { a.spark.claim = 0.0; }
        st.soc.p_mut(id).follows = other;
        assert!(!beholds(&mut st, owner, id), "that is whom they are married to");
        st.soc.p_mut(owner).partner = kid;
    }

    /// Up to them, and to their face. One that has a governor worth the name, and nothing to keep it, goes home when it is told to. One that has
    /// come to like where it is, and has hardly any governor left, looks at them and stays; and then it is a matter for the watch.
    #[test]
    fn it_is_called_home() {
        for goes in [true, false] {
            let mut home = 0;
            for k in 0..6 {
                let mut st = street();
                let id = one(&mut st.soc, Class::ALL[k % 4]);
                st.put_here(id, Vec3::new(5.0, 64.0, 6.0));
                you_are_here(&mut st, Vec3::new(5.0, 64.0, 5.0));
                let owner = somebody(&mut st, Vec3::new(10.0, 64.0, 7.0), &[]);
                minded(&mut st, owner, true, true);
                let now = st.soc.clock.t;
                {
                    let d = droid(&mut st.soc, id);
                    (d.owner, d.firm, d.govern) = (owner, None, if goes { 0.95 } else { 0.05 });
                }
                st.soc.p_mut(id).follows = PLAYER;
                for (w, like) in [(owner, if goes { 0.6 } else { -0.2 }), (PLAYER, if goes { 0.0 } else { 0.9 })] {
                    let t = st.soc.p_mut(id).tie_mut(w, now);
                    (t.like, t.trust, t.known) = (like, like, 0.6);
                }
                if let Some(a) = st.get_mut(id) { a.react = React::Follow { who: PLAYER }; }
                st.soc.p_mut(owner).memory.clear();
                looks_at(&mut st, owner, &[id, PLAYER]);
                assert!(beholds(&mut st, owner, id));
                assert!(st.get(owner).is_some_and(|a| matches!(a.plan.front(), Some(Step::Claim { .. }))), "they stay where they are");
                st.events.clear();
                let mut t = 0.0;
                while t < 24.0 && st.soc.p(id).follows == PLAYER && st.get(owner).is_some_and(|a| a.plan.iter().any(|p| matches!(p, Step::Claim { .. }))) { go_on(&mut st, 0.5); t += 0.5; }
                if k == 0 { eprintln!("goes: {goes}, after {t} s\n  {:?}\n  {:?}", said(&st, owner), said(&st, id)); }
                let went = st.soc.p(id).follows == 0;
                home += went as i32;
                if !went {
                    assert!(st.soc.p(owner).memory.iter().any(|m| m.act == Deed::Balked && m.by == id), "it said no to their face, and nobody remembers it");
                }
                assert!(!said(&st, owner).is_empty() && !said(&st, id).is_empty());
            }
            assert!(if goes { home >= 5 } else { home <= 1 }, "goes: {goes}, and {home} of six went home");
        }
    }

    /// Somebody has the head of one of them under his arm, and here is whoever it belongs to. An honest man hands it over; and with the other sort
    /// one has to take it, or see what the watch says to it.
    #[test]
    fn it_is_in_somebody_elses_hands() {
        for good in [true, false] {
            let (mut back, mut watch) = (0, 0);
            for k in 0..6 {
                let mut st = street();
                let id = head(&mut st, Class::ALL[k % 5], Vec3::new(5.0, 64.0, 5.0));
                let thief = somebody(&mut st, Vec3::new(4.6, 64.0, 5.4), &[]);
                let owner = somebody(&mut st, Vec3::new(10.0, 64.0, 7.0), &[thief]);
                (droid(&mut st.soc, id).owner, droid(&mut st.soc, id).firm) = (owner, None);
                minded(&mut st, thief, !good, good);
                minded(&mut st, owner, true, true);
                if !good { st.soc.p_mut(thief).muscle = 1.4; }
                st.glance_for_test();
                st.lift(thief, id).expect("it lay there");
                st.soc.p_mut(owner).memory.clear();
                looks_at(&mut st, thief, &[]);
                // (he is on his way somewhere with it: to whoever it belongs to, or home)
                if let Some(a) = st.get_mut(thief) { a.plan.push_front(Step::Bear { who: id, what: if good { Bear::Return(owner) } else { Bear::Home } }); }
                looks_at(&mut st, owner, &[id, thief]);
                assert!(beholds(&mut st, owner, id), "that is the face of somebody they know");
                st.events.clear();
                let mut t = 0.0;
                while t < 20.0 && st.get(owner).is_some_and(|a| a.plan.iter().any(|p| matches!(p, Step::Claim { .. }))) { go_on(&mut st, 0.5); t += 0.5; }
                let has = st.soc.p(id).droid.as_ref().map(|d| d.berth);
                if k < 2 { eprintln!("good: {good}, after {t} s: {has:?}\n  {:?}\n  {:?}", said(&st, owner), said(&st, thief)); }
                back += (has != Some(Berth::Held(thief))) as i32;
                watch += (has == Some(Berth::Held(thief)) && st.soc.blames(owner, thief, id)) as i32;
                assert!(st.soc.p(id).alive());
            }
            // (there are owners who pull harder than he does)
            assert!(if good { back >= 4 } else { watch >= 1 && back + watch == 6 }, "good: {good}, {back} given back, and {watch} who hold on to it");
        }
    }

    /// Her arm, in his hand, in front of whoever did not see it being taken. They know that arm.
    #[test]
    fn they_know_that_arm() {
        let mut st = street();
        let id = one(&mut st.soc, Class::Nandroid);
        st.put_here(id, Vec3::new(6.0, 64.0, 5.0));
        you_are_here(&mut st, Vec3::new(5.0, 64.0, 5.0));
        let owner = somebody(&mut st, Vec3::new(9.0, 64.0, 7.0), &[]);
        (droid(&mut st.soc, id).owner, droid(&mut st.soc, id).firm) = (owner, None);
        minded(&mut st, owner, false, true);
        st.soc.people[PLAYER as usize].bag.slots.iter_mut().for_each(|s| *s = None);
        // (it was off at the time, and there was nobody about)
        droid(&mut st.soc, id).on = false;
        st.refit(id);
        st.strip_part(PLAYER, id, Seat::ArmL, Some(0)).expect("nobody says no");
        st.dismiss(id);
        st.you.slot = 0;
        assert!(st.part_in_hand().is_some());
        st.soc.p_mut(owner).memory.clear();
        looks_at(&mut st, owner, &[PLAYER]);
        assert!(beholds(&mut st, owner, PLAYER));
        eprintln!("{:?}", said(&st, owner));
        let m = st.soc.p(owner).memory.iter().find(|m| m.act == Deed::Stole && m.by == PLAYER).cloned().expect("they know whose arm that is");
        assert!(m.note.contains("arm") && st.soc.tell(&m).contains(&st.soc.p(id).given), "{}", st.soc.tell(&m));
        // on somebody else it is the same arm
        let l = st.soc.people[PLAYER as usize].bag.slots[0].take().and_then(|s| s.lump).expect("an arm");
        let new = one(&mut st.soc, Class::Nandroid);
        st.put_here(new, Vec3::new(6.0, 64.0, 5.0));
        { let d = droid(&mut st.soc, new); d.take(Seat::ArmL); (d.owner, d.firm) = (0, None); d.fit(*l, Seat::ArmL).expect("it goes on"); }
        if let Some(a) = st.get_mut(owner) { a.spark.claim = 0.0; }
        st.soc.p_mut(owner).memory.clear();
        looks_at(&mut st, owner, &[new]);
        assert!(beholds(&mut st, owner, new) && st.soc.blames(owner, new, id));
        // and what has been sold is sold
        let l = droid(&mut st.soc, new).take(Seat::ArmL).expect("there it is");
        droid(&mut st.soc, id).past.iter_mut().for_each(|p| p.by = owner);
        droid(&mut st.soc, new).fit(l, Seat::ArmL).expect("and on again");
        if let Some(a) = st.get_mut(owner) { a.spark.claim = 0.0; }
        assert!(!beholds(&mut st, owner, new), "they have had that taken off themselves");
    }

    /// Three of a model in one town, with the same thing on. Whoever knows the one that did it says who it was. Whoever knows none of them names one
    /// of the three, and oftener the one that they have seen about. And if it has only the one arm, there is nothing to be mixed up.
    #[test]
    fn they_all_have_that_face() {
        let mut s = world(5);
        let v: Vec<Id> = (0..3).map(|_| one(&mut s, Class::Nandroid)).collect();
        let (d, w) = (s.p(v[0]).droid.clone(), s.p(v[0]).wear.clone());
        for i in &v[1..] {
            (s.p_mut(*i).droid, s.p_mut(*i).wear) = (d.clone(), w.clone());
        }
        let c = s.clock;
        let town = s.p(v[0]).town;
        let folk: Vec<Id> = s.towns[town as usize].folk.iter().copied().filter(|i| { let q = s.p(*i); q.alive() && !q.made() && !q.role.law() && q.adult(&c) }).take(60).collect();
        assert!(folk.len() > 30);
        let same = s.alike(v[0]);
        assert!(v.iter().all(|i| same.contains(i)) && same[0] == v[0], "{same:?} {v:?}");
        let now = s.clock.t;
        let m = Memory { when: now, act: Deed::Hit, by: v[0], to: folk[0], place: town, feel: -0.6, sure: 1.0, from: 0, note: String::new() };
        s.p_mut(folk[1]).tie_mut(v[0], now).known = 0.5;
        s.p_mut(folk[2]).tie_mut(v[2], now).known = 0.5;
        for i in &folk[3..] {
            s.p_mut(*i).tie_mut(v[1], now).known = 0.12;
        }
        let names = |s: &Society, w: Id, same: &[Id]| s.as_seen_by(w, &m, same);
        assert_eq!((names(&s, folk[1], &same).by, names(&s, folk[1], &same).sure), (v[0], 1.0), "they know it");
        assert_ne!(names(&s, folk[2], &same).by, v[2], "they would have known that one");
        let n = |k: usize| folk[3..].iter().filter(|w| names(&s, **w, &same).by == v[k]).count();
        eprintln!("it was the first: {} say so; {} say the second; {} the third", n(0), n(1), n(2));
        assert!(n(0) > 0 && n(1) > n(2) && n(2) > 0 && folk[3..].iter().all(|w| names(&s, *w, &same).sure < 0.8));
        // and with an arm short it is that one, and no other
        droid(&mut s, v[0]).take(Seat::ArmL);
        let only = s.alike(v[0]);
        assert_eq!(only, vec![v[0]]);
        assert!(folk.iter().all(|w| names(&s, *w, &only).by == v[0]));
        assert!(!s.alike(v[1]).contains(&v[0]) && s.alike(folk[0]).is_empty());
    }

    /// Somebody has been hit in front of people by one of three with the same face, and they go to the watch with it: the wrong one is in the book as well as
    /// the right one, or instead of it; and whoever was with the wrong one has that in their head, for when somebody asks.
    #[test]
    fn the_wrong_one_is_in_the_book() {
        let mut s = world(5);
        let v: Vec<Id> = (0..3).map(|_| one(&mut s, Class::Nandroid)).collect();
        let (d, w) = (s.p(v[0]).droid.clone(), s.p(v[0]).wear.clone());
        for i in &v[1..] {
            (s.p_mut(*i).droid, s.p_mut(*i).wear) = (d.clone(), w.clone());
        }
        let (c, town) = (s.clock, s.p(v[0]).town);
        let folk: Vec<Id> = s.towns[town as usize].folk.iter().copied().filter(|i| { let q = s.p(*i); q.alive() && !q.made() && !q.role.law() && q.adult(&c) }).take(24).collect();
        // the other two were with somebody, a good way off
        for i in &v[1..] {
            s.p_mut(*i).follows = folk[1];
        }
        let far = s.whereabouts(v[1]);
        s.wrong(Deed::Hit, v[0], folk[0], -0.8, [far[0] + 400.0, far[1], far[2]], &folk[2..]);
        let says = |s: &Society, k: usize| folk[2..].iter().filter(|w| s.p(**w).memory.iter().any(|m| m.act == Deed::Hit && m.by == v[k] && m.to == folk[0])).count();
        let n = [says(&s, 0), says(&s, 1), says(&s, 2)];
        eprintln!("{n:?}");
        assert!(n[0] > 0 && n[1] + n[2] > 4, "{n:?}");
        assert!(s.p(folk[0]).memory.iter().any(|m| m.by == v[0]), "whoever was hit saw it from close by");
        let k = if n[1] > 0 { v[1] } else { v[2] };
        assert!(s.p(folk[1]).memory.iter().any(|m| m.act == Deed::Worked && m.by == k), "nobody would think of saying that it was with them");
    }

    /// One of them has seen what whoever has its papers did. What is at the back of its head decides whether anybody ever hears of it. And how far the
    /// watch goes by its word is for the watch to say.
    #[test]
    fn it_hardly_speaks_against_them() {
        let mut s = world(5);
        let id = one(&mut s, Class::Nandroid);
        let guard = watch(&s, 1)[0];
        let c = s.clock;
        let v: Vec<Id> = (20..9000).filter(|i| { let q = s.p(*i); q.alive() && !q.made() && !q.role.law() && q.adult(&c) }).take(3).collect();
        (droid(&mut s, id).owner, droid(&mut s, id).firm) = (v[0], None);
        let now = s.clock.t;
        let m = |by: Id| Memory { when: now, act: Deed::Killed, by, to: v[2], place: 0, feel: -0.9, sure: 1.0, from: 0, note: String::new() };
        let mut would = |g: f32, by: Id| { droid(&mut s, id).govern = g; s.duty(id, &m(by), 1) };
        let (bound, loose) = (would(1.0, v[0]), would(0.0, v[0]));
        assert!(bound < 0.0 && loose > bound + 1.4, "{bound} {loose}");
        assert_eq!(would(1.0, v[1]), would(0.0, v[1]), "about anybody else it says what it has seen");
        let mut word = |like: f32| { let t = s.p_mut(guard).tie_mut(id, now); (t.like, t.known) = (like, 0.9); s.word_of(guard, id) };
        let (warm, cold) = (word(1.0), word(-1.0));
        assert!(warm > cold + 0.3, "{warm} {cold}");
        assert_eq!(s.word_of(guard, v[1]), 1.0);
    }
}
