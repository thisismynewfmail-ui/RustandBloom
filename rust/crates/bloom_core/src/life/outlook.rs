//! What it does to people to have those who were made about them.
//!
//! `clockwork::regard` is the one door: whoever has to know what somebody makes of one of them, or of them all, asks there, and has no
//! sum of their own. What it answers is two figures, and they do not go together. How far one of them is somebody to a person is
//! learnt in `regard.rs` (`Person::stand`); how far it makes the hair stand up on their neck is learnt here ([`Outlook::uneasy`]): one can
//! think the world of one's own and still lie awake when it stands in the passage with its eyes on.
//!
//! And here is what comes of the years, for whoever has one about the house or beside them at work, and not only for the one who has the
//! papers. They get to know it, and it them, a little every day, by how each of them is with it. Whatever it feels gets as far as the
//! people round it as its make lets it show ([`shown`]). Whoever is small when it is there has grown up with it, and is used to such as
//! that for good. What is said of them at table is what the children think. And when it is not there any more, whoever has gone, sold it or
//! had it taken to pieces, it is missed: nobody is told to miss anything, they notice that it is not there ([`Society::among_them`]).
//!
//! Of those who have never had anything to do with one there is nothing written down here, and nothing is any different for them.

use super::clockwork::regard;
use super::duty::Manner;
use super::person::{Id, *};
use super::regard::news_in;
use super::society::Society;
use crate::droid::{Change, Droid};
use crate::rng::{hash, Rng};
use crate::time::{Clock, DAY};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

/// Nothing that anybody lives through makes them more uneasy than this, or less, than they would have been without it.
const MOST: f32 = 0.6;
/// More people than this nobody can keep in mind, and none of them is to be forgotten for the sake of something that opens a door.
const KNOWS: usize = 80;

/// What somebody who was born has had to do with those who were made, as far as it has left anything behind.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Outlook {
    /// how much more they make the hair stand up on their neck than they would have; below nought, how much less
    pub uneasy: f32,
    /// those whom they have about them every day, at home or at work, and know by now
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub with: Vec<Id>,
    /// the one that was about the house when they were small
    #[serde(skip_serializing_if = "nobody")]
    pub reared: Id,
}
fn nobody(i: &Id) -> bool {
    *i == 0
}
impl Outlook {
    fn is_nothing(&self) -> bool {
        self.uneasy.abs() < 0.004 && self.with.is_empty() && self.reared == 0
    }
    /// So much more, or less; and the further they have gone already, the less of it.
    fn shift(&mut self, x: f32) {
        self.uneasy = (self.uneasy + x * (1.0 - (self.uneasy * x.signum()).max(0.0) / MOST)).clamp(-MOST, MOST);
    }
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        self.with.iter_mut().for_each(re);
        re(&mut self.reared);
    }
}

fn made(s: &Society, i: Id) -> bool {
    i > PLAYER && (i as usize) < s.people.len() && s.p(i).made()
}

/// How much of what is going on in one of them somebody notices who knows it so well (0 a face .. 1 by heart). A nandroid's grief fills
/// a kitchen. What a loader is afraid of is known to the man who has worked beside it for nine years.
pub fn shown(d: &Droid, known: f32) -> f32 {
    let s = d.class().shows();
    s + (1.0 - s).max(0.0) * known.clamp(0.0, 1.0)
}

/// How much more it makes the hair stand up on somebody's neck, of all of them, to have lived through that or to have been told of it;
/// below nought, how much less. Nothing at all, if none of them had anything to do with it.
pub fn startled_by(s: &Society, who: Id, m: &Memory) -> f32 {
    let (by, to) = (made(s, m.by), made(s, m.to));
    if !by && !to || who <= PLAYER || made(s, who) {
        return 0.0;
    }
    let q = s.p(who);
    let nerve = 0.5 + q.nature().temper.neuro;
    let (feel, _) = m.act.weigh();
    let mut x = 0.0;
    if by && m.by != who {
        // (one that steals is no worse than anybody else who steals, and nobody lies awake for it)
        let raw = matches!(m.act, Deed::Killed | Deed::Shot | Deed::Shocked | Deed::Hit | Deed::Menaced | Deed::Seized | Deed::Unlimbed);
        let near = if m.to == who { 2.0 } else { 1.0 + q.tie(m.to).map_or(0.0, |t| t.like.max(0.0)) };
        x += near * if feel < 0.0 { 0.15 * -feel * nerve * if raw { 1.0 } else { 0.2 } } else { -0.07 * feel };
    }
    if to && m.by != who && feel < -0.35 {
        // an arm comes off, and the fingers go on moving
        x += 0.05 * -feel * nerve;
    }
    if to && m.by == who && feel > 0.0 {
        // whoever has had hold of one, and seen to it, has had hold of one
        x -= 0.06 * feel;
    }
    if to && m.act == Deed::Copied && m.by != who {
        // there are two of it. It might be any of them that one has been talking to
        x += 0.07 * nerve;
    }
    x * m.sure * news_in(q, m)
}

impl Society {
    /// Whatever has been written down about somebody and those who were made; it begins with the first of it.
    fn outlook_of(&mut self, who: Id) -> &mut Outlook {
        self.p_mut(who).outlook.get_or_insert_with(Default::default)
    }
    /// So much more it makes the hair stand up on their neck, or so much less.
    pub(super) fn uneasy_about(&mut self, who: Id, x: f32) {
        if who > PLAYER && !made(self, who) {
            self.outlook_of(who).shift(x);
        }
    }
    /// They were there, or it has come to their ears: what is left of the fright, or of the relief.
    pub(super) fn shaken_by(&mut self, who: Id, m: &Memory) {
        let x = startled_by(self, who, m);
        if x.abs() > 0.002 {
            self.outlook_of(who).shift(x);
        }
    }
    /// How much of what is done to one of them is done to somebody, for whoever sees it or is told of it: all of it, or hardly a quarter.
    /// To one of its own kind it always is all of it; and so is whatever is done to anybody who was born.
    pub fn minds_for(&self, who: Id, it: Id) -> f32 {
        if !made(self, it) || self.p(who).made() {
            return 1.0;
        }
        (0.25 + 1.5 * (regard(self, who, Some(it)).0 + 0.10)).clamp(0.25, 1.0)
    }
    /// How much of the state that somebody is in gets through to somebody else who is with them. Whoever was born has a face, and that is that. Of
    /// one of those who were made it is as much as its make lets out, or as they know it well enough to see; and as much of that as they
    /// take it for anybody.
    pub(super) fn gets_through(&self, from: Id, to: Id) -> f32 {
        match &self.p(from).droid {
            Some(d) if !self.p(to).made() => shown(d, self.p(to).tie(from).map_or(0.0, |t| t.known)) * self.minds_for(to, from),
            _ => 1.0,
        }
    }
    /// How an hour with one of them is taken by somebody who was born: how much of what is pleasant about it counts with them, how much of what is not,
    /// and how much they would give to have it over. With anybody who was born all of it counts, and there is nothing of the last.
    /// (Whoever says good morning to one every day for a year does not love it for that, and nobody comes to hate a coat stand for its standing there.
    /// Everybody comes to think of one what they can think of any such, being who they are, and stays there or thereabouts. What it does for them, or to them,
    /// counts in full: that is a deed)
    pub(super) fn takes_kindly(&self, who: Id, with: Id) -> (f32, f32, f32) {
        if !made(self, with) || self.p(who).made() {
            return (1.0, 1.0, 0.0);
        }
        let (warm, uneasy) = regard(self, who, Some(with));
        let like = self.p(who).tie(with).map_or(0.0, |t| t.like);
        let good = (warm - 2.0 * like).clamp(0.0, 1.0);
        (good, 1.0 - good, 0.012 * uneasy)
    }
    /// One of them has come round a corner, and somebody has jumped. That is nothing; and it is one more time.
    pub(super) fn has_had_a_start(&mut self, who: Id, eerie: f32) {
        if who > PLAYER && !self.p(who).made() {
            self.outlook_of(who).shift(0.02 * eerie.clamp(0.0, 1.0));
        }
    }
    /// Two people have been talking of them, and one of the two has reason to be more afraid of them than the other, or less. The other one comes some
    /// way after, as far as they listen, and as far as their nerves go. Of those who have nothing to tell nobody hears anything.
    pub(super) fn fear_is_catching(&mut self, a: Id, b: Id, k: f32) {
        if self.p(a).made() || self.p(b).made() {
            return;
        }
        let of = |s: &Society, i: Id| s.p(i).outlook.as_ref().map_or(0.0, |o| o.uneasy);
        let (x, y) = (of(self, a), of(self, b));
        if (x - y).abs() < 0.04 {
            return;
        }
        for (i, j, far) in [(a, b, y - x), (b, a, x - y)] {
            let q = self.p(i);
            let heeds = q.tie(j).map_or(0.15, |t| 0.3 + 0.45 * t.trust + 0.25 * t.like).clamp(0.0, 1.0);
            let step = far * (k * heeds * (0.5 + q.nature().temper.neuro)).clamp(0.0, 0.5);
            if i > PLAYER && step.abs() > 0.001 {
                self.outlook_of(i).uneasy += step;
            }
        }
    }
    /// They had work, and it has gone to somebody who does not want paying.
    pub(super) fn loses_a_post_to(&mut self, who: Id, it: Id) {
        if who <= PLAYER || self.p(who).made() || !made(self, it) {
            return;
        }
        let t = self.p(who).nature().temper;
        let q = self.p_mut(who);
        q.stand = (q.stand - 0.24 * (0.6 + 0.8 * t.aggro) * (1.0 - 0.5 * q.stand.abs())).clamp(-1.0, 1.0);
        self.outlook_of(who).shift(0.07 * (0.5 + t.neuro));
    }
    /// What it does to somebody to have done that to one of them with their own hands. There are those who are sorry, and it is somebody to
    /// them from then on; and there are those who would sooner not have hit anybody, and so it was nobody. And whoever has sat up with one
    /// has sat up with somebody.
    pub(super) fn has_done_that(&mut self, m: &Memory) {
        let who = m.by;
        if who <= PLAYER || !made(self, m.to) || self.p(who).made() {
            return;
        }
        let (feel, _) = m.act.weigh();
        let heart = self.p(who).nature().temper.empathy;
        let x = if feel < -0.2 { 0.20 * -feel * (heart - 0.58).clamp(-0.35, 0.3) } else { 0.08 * feel.max(0.0) } * news_in(self.p(who), m);
        let q = self.p_mut(who);
        q.stand = (q.stand + x * (1.0 - 0.5 * q.stand.abs())).clamp(-1.0, 1.0);
        self.shaken_by(who, m);
    }

    /// Something with one of them in it that somebody will remember who had a hand in it: they did it, or it was done to them. It is written
    /// down with them, and it leaves something behind. (With none of them in it, it is only written down.)
    pub fn lives_through(&mut self, who: Id, m: Memory) {
        if m.by == who { self.has_done_that(&m) } else { self.thinks_of_them(who, &m) }
        self.p_mut(who).remember(m);
    }

    /// What somebody makes of them all, as a neighbour would tell it, and what there is behind it. Nothing, for whoever has never had to do with one. (It
    /// stands with whatever else there is to tell of them: `folk::story`.)
    pub fn makes_of_them(&self, who: Id) -> String {
        let q = self.p(who);
        if q.made() || q.stand.abs() < 0.05 && q.outlook.is_none() {
            return String::new();
        }
        let (warm, uneasy) = regard(self, who, None);
        let what = match () {
            _ if warm > 0.35 => "An android is somebody to them",
            _ if warm > 0.08 => "An android is more to them than they would say",
            _ if warm > -0.15 => "They have never asked themselves whether there is anybody in an android",
            _ => "To them an android is a thing that talks",
        };
        let hair = match () {
            _ if uneasy > 0.50 => ", and it makes the hair stand up on their neck",
            _ if uneasy > 0.25 => ", and they would sooner not have one behind them",
            _ => "",
        };
        let before = match q.stand {
            x if x > 0.2 => " They did not always think so well of them.",
            x if x < -0.2 => " They thought better of them once.",
            _ => "",
        };
        let mut o = format!("{what}{hair}.{before}");
        if let Some(l) = &q.outlook {
            let mut v: Vec<&str> = l.with.iter().take(3).map(|i| self.p(*i).given.as_str()).collect();
            if let Some(last) = v.pop() {
                o += &if v.is_empty() { format!(" {last} is about them every day.") } else { format!(" {} and {last} are about them every day.", v.join(", ")) };
            }
            if l.reared != 0 {
                o += &format!(" {} was about the house when they were small.", self.p(l.reared).given);
            }
        }
        o
    }

    // ------------------------------------------------------------- the years

    /// One more day of it, for everybody in a place who has one of them behind the same door, or works where one works; and for whoever had
    /// one until yesterday. Nobody who has nothing to do with any is so much as looked at twice.
    pub(super) fn among_them(&mut self, ti: usize) {
        let land = self.land.clone();
        let Some(t) = land.towns.get(ti) else { return };
        // which door it is, in a house that has a good many
        let door = |h: Option<Post>| h.filter(|h| h.town as usize == ti && (h.lot as usize) < t.lots.len()).map(|h| (h.lot, t.lots[h.lot as usize].spots.get(h.spot as usize).map_or(0, |s| if s.unit >= 64 { s.unit } else { 0 })));
        let (mut home, mut work): (FxHashMap<(u16, u16), Vec<Id>>, FxHashMap<u16, Vec<Id>>) = Default::default();
        for id in self.towns[ti].folk.iter().copied() {
            let q = self.p(id);
            let Some(d) = q.droid.as_ref().filter(|d| d.price.is_none() && !d.head.broken()) else { continue };
            let kept = q.home.map(|h| (h.town, h.lot));
            let at = if d.owner > PLAYER { door(self.p(d.owner).home).filter(|k| kept == Some((ti as u16, k.0))) } else { None };
            if let Some(k) = at {
                home.entry(k).or_default().push(id);
            }
            if let Some(w) = q.post.filter(|w| w.town as usize == ti && at.is_none_or(|k| k.0 != w.lot)) {
                work.entry(w.lot).or_default().push(id);
            }
        }
        let folk: Vec<Id> = self.mortals(ti).filter(|i| *i > PLAYER && self.p(*i).alive() && self.p(*i).role != Role::Stock).collect();
        for id in folk.iter().copied() {
            let q = self.p(id);
            let here = door(q.home).and_then(|k| home.get(&k)).into_iter().flatten().map(|i| (*i, true));
            let there = q.post.filter(|w| w.town as usize == ti).and_then(|w| work.get(&w.lot)).into_iter().flatten().map(|i| (*i, false));
            let about: Vec<(Id, bool)> = here.chain(there).take(9).collect();
            for (it, roof) in &about {
                self.one_more_day(id, *it, *roof);
            }
            self.at_table(id);
            let had = self.p(id).outlook.as_ref().map_or(vec![], |o| o.with.clone());
            let has: Vec<Id> = about.iter().map(|x| x.0).filter(|i| self.p(id).tie(*i).is_some_and(|t| t.known > 0.2)).collect();
            if had != has {
                for it in had.iter().filter(|i| !about.iter().any(|a| a.0 == **i)) {
                    self.misses(id, *it);
                }
                self.outlook_of(id).with = has;
            }
            self.gets_used_to_it(id);
        }
        // ---- and what is in the air. Nobody has said anything in particular; but the neighbours do not turn round for them any more, or they have
        // begun to again. (That is for whoever has had to do with them. Nobody else has noticed that there is any such air)
        if !home.is_empty() || !work.is_empty() {
            let some: Vec<Id> = folk.iter().copied().filter(|i| self.p(*i).adult(&self.clock)).step_by((folk.len() / 160).max(1)).collect();
            let air = some.iter().map(|i| regard(self, *i, None).1).sum::<f32>() / some.len().max(1) as f32;
            for id in folk {
                if self.p(id).outlook.is_some() {
                    let x = ((air - regard(self, id, None).1) * 0.01).clamp(-0.003, 0.003);
                    if x.abs() > 0.0005 {
                        self.outlook_of(id).shift(x);
                    }
                }
            }
        }
    }
    /// Somebody, and one of them, a day under the same roof (or at the same work). What each of them comes to think of the other goes by how
    /// the one treats the other.
    fn one_more_day(&mut self, id: Id, it: Id, roof: bool) {
        let now = self.clock.t;
        let on = self.p(it).droid.as_ref().is_some_and(|d| d.on);
        let owner = self.p(it).droid.as_ref().map_or(0, |d| d.owner);
        if !on || self.p(id).ties.len() >= KNOWS && self.p(id).tie(it).is_none() {
            return;
        }
        let small = self.p(id).age(&self.clock) < 13.0;
        let much = if roof { 1.0 } else { 0.5 };
        let i = Manner::of(self, id, Some(it)) as usize;
        // (what it is to whoever has the papers is in `lives_with`)
        let (warm, close) = (much * [0.003, 0.0012, 0.0004, -0.0015][i] + if small { 0.003 } else { 0.0 }, 0.008 * much);
        let empathy = self.p(id).nature().temper.empathy;
        let mood = self.p(it).mood;
        let seen = self.gets_through(it, id);
        let p = self.p_mut(id);
        let t = p.tie_mut(it, now);
        if owner != id {
            t.like = (t.like + warm).clamp(-0.8, 0.85);
        }
        (t.known, t.last) = ((t.known + close).min(1.0), now);
        let grew_up = small && roof && t.known > 0.3;
        if roof {
            // whoever is in the house is in the house with whatever is the matter with it
            let (low, glad) = (mood.sadness.max(mood.grief) * seen, mood.joy * seen);
            p.mood.sadness += (low - p.mood.sadness).max(0.0) * 0.12 * (0.6 + 0.8 * empathy);
            p.mood.joy += (glad - p.mood.joy).max(0.0) * 0.08;
            p.mood.fear += (mood.fear * seen - p.mood.fear).max(0.0) * 0.06;
            p.mood.clamp();
        }
        if grew_up && self.p(id).outlook.as_ref().is_none_or(|o| o.reared == 0) {
            self.outlook_of(id).reared = it;
        }
        // ---- and it them
        if self.p(it).ties.len() < KNOWS || self.p(it).tie(id).is_some() {
            let t = self.p_mut(it).tie_mut(id, now);
            (t.known, t.last) = ((t.known + close).min(1.0), now);
            if owner != id {
                t.like = (t.like + much * [0.002, 0.0007, 0.0, -0.003][i] + if small { 0.003 } else { 0.0 }).clamp(-0.85, 0.85);
                t.trust = (t.trust + much * [0.002, 0.0007, 0.0, -0.003][i]).clamp(-0.85, 0.85);
                t.fear = (t.fear + much * [-0.003, -0.002, 0.0, 0.004][i]).clamp(0.0, 0.8);
            }
        }
    }
    /// Whoever is not grown yet has it from home, as they have everything from home: what their mother and father make of them, if those have
    /// ever had to do with one.
    fn at_table(&mut self, id: Id) {
        let q = self.p(id);
        if q.age(&self.clock) >= 18.0 {
            return;
        }
        let home = q.home.map(|h| (h.town, h.lot));
        let v: Vec<Id> = [q.mother, q.father].into_iter().filter(|i| *i > PLAYER && { let o = self.p(*i); o.alive() && (o.stand.abs() > 0.05 || o.outlook.is_some()) && o.home.map(|h| (h.town, h.lot)) == home }).collect();
        if v.is_empty() {
            return;
        }
        let of = v.iter().map(|i| regard(self, *i, None)).fold((0.0, 0.0), |a, b| (a.0 + b.0 / v.len() as f32, a.1 + b.1 / v.len() as f32));
        let own = regard(self, id, None);
        let (up, more) = (((of.0 - own.0) * 0.05).clamp(-0.02, 0.02), ((of.1 - own.1) * 0.03).clamp(-0.012, 0.012));
        let q = self.p_mut(id);
        q.stand = (q.stand + up).clamp(-1.0, 1.0);
        if more.abs() > 0.001 {
            self.outlook_of(id).shift(more);
        }
    }
    /// What the hair on somebody's neck makes of another day: whoever knows one of them, and has not been given any reason to be afraid of it,
    /// is so much the less afraid of the next. Children get used to anything. What nothing touches wears off, slowly.
    fn gets_used_to_it(&mut self, id: Id) {
        let q = self.p(id);
        let (mut n, mut fear) = (0.0f32, 0.0f32);
        for t in q.ties.iter().filter(|t| t.known > 0.12 && made(self, t.who)) {
            (n, fear) = (n + t.known, fear + t.known * t.fear);
        }
        if n == 0.0 && q.outlook.is_none() {
            return;
        }
        let small = q.age(&self.clock) < 14.0;
        let reared = q.outlook.as_ref().is_some_and(|o| o.reared != 0);
        let to = at_home_with_them(n, if n > 0.0 { fear / n } else { 0.0 }, reared);
        let k = match () { _ if n > 0.0 && small => 0.05, _ if n > 0.0 => 0.02, _ => 0.008 };
        if q.outlook.is_none() && to.abs() < 0.02 {
            return;
        }
        let o = self.outlook_of(id);
        o.uneasy += (to - o.uneasy) * k;
        if o.is_nothing() {
            self.p_mut(id).outlook = None;
        }
    }
    /// It is not there any more, and nobody has said anything. Whoever has been told that it is dead has been told that, and has their grief
    /// already (`all_who_knew`); anybody else goes on listening for it.
    fn misses(&mut self, id: Id, it: Id) {
        let Some(t) = self.p(id).tie(it).copied() else { return };
        let now = self.clock.t;
        if !self.p(it).alive() && self.p(id).memory.iter().any(|m| m.to == it && matches!(m.act, Deed::Died | Deed::Killed | Deed::Unmade)) {
            return;
        }
        let small = self.p(id).age(&self.clock) < 13.0;
        let (name, town, him) = (self.p(it).given.clone(), self.p(id).town, self.p(it).spoken_of()[1]);
        if t.like < 0.08 {
            if t.like < -0.2 || t.fear > 0.3 {
                self.p_mut(id).mood.add("joy", 0.08);
            }
            return;
        }
        let k = t.like * if small { 1.4 } else { 1.0 };
        // whose doing it was is no secret in a house: it knows itself, and said so on the way out (`owners`)
        let by = self.p(it).memory.iter().rev().find(|m| m.act == Deed::Parted && m.to == it).map_or(0, |m| m.by);
        let house = self.p(id).home.map(|h| (h.town, h.lot));
        let q = self.p_mut(id);
        q.mood.grief = (q.mood.grief + 0.6 * k).min(1.0);
        q.mood.sadness = (q.mood.sadness + 0.25 * k).min(1.0);
        q.remember(Memory { when: now, act: Deed::Parted, by: id, to: it, place: town, feel: -(0.1 + 0.65 * k).min(0.8), sure: 1.0, from: 0, note: String::new() });
        if k > 0.25 {
            let line = if small { format!("{name} is not there any more. I have looked everywhere. Nobody says where.") } else { format!("{name} is gone. I went to say something to {him} in the evening, and there was only the lead, hanging out of the wall.") };
            q.note(now, line, 0.35 + 0.4 * k.min(1.0), vec![it]);
        }
        if by > PLAYER && by != id && self.p(by).alive() && self.p(by).home.map(|h| (h.town, h.lot)) == house {
            let t = self.p_mut(id).tie_mut(by, now);
            (t.like, t.trust) = ((t.like - 0.12 * k).max(-1.0), (t.trust - 0.10 * k).max(-1.0));
        }
    }
}

/// How much less uneasy somebody is of all of them who knows so many of them so well, and is so much afraid of those; and whoever had one
/// about the house before they could walk.
fn at_home_with_them(n: f32, fear: f32, reared: bool) -> f32 {
    let used = 1.0 - (-1.1 * n).exp();
    let fear = fear.clamp(0.0, 1.0);
    used * (0.5 * fear - 0.30 * (1.0 - fear)) - if reared { 0.14 } else { 0.0 }
}

// ---------------------------------------------------------------------------------------- those who had one before we came

/// A new world is not new to those who live in it. Whoever has one about has had it for years, and whoever was small when their mother had
/// one has grown up with it, wherever they live now. (With dice that nobody else throws; and it touches nobody who has nothing to do with
/// any of them.)
pub fn years_of_it(all: &mut [Person], first: usize, clock: &Clock, seed: u64) {
    let year = clock.year_days() as f64 * DAY;
    for k in first..all.len() {
        let it = all[k].id;
        let Some(d) = all[k].droid.as_ref().filter(|d| d.owner > PLAYER) else { continue };
        let since = d.past.iter().rev().find(|p| p.what == Change::Sold).or(d.past.first()).map_or(clock.t, |p| p.when);
        let (owner, years) = (d.owner, ((clock.t - since) / year) as f32);
        let small = [0.0, 0.06, 0.14, -0.05, -0.04][d.class() as usize];
        let mut v: Vec<Id> = all[owner as usize].children.clone();
        if let Some(o) = all.get(all[owner as usize].partner as usize).filter(|o| o.id > PLAYER) {
            v.extend(o.children.iter().filter(|c| !all[owner as usize].children.contains(c)));
        }
        for c in v {
            let q = &all[c as usize];
            // (so many years of their childhood it was there)
            let age = q.age(clock);
            let shared = age.min(13.0) - (age - years).max(0.0);
            if !q.alive() || q.made() || c <= PLAYER || shared < 1.0 || q.ties.len() >= KNOWS && q.tie(it).is_none() {
                continue;
            }
            let mut r = Rng::new(hash(seed, &[it as i64, c as i64, 0x0A7EA]));
            let heart = q.nature().temper.empathy;
            let like = (0.16 + small + 0.5 * (heart - 0.45) + 0.02 * shared + r.normal(0.0, 0.16)).clamp(-0.6, 0.9);
            let known = (0.30 + 0.06 * shared).min(0.92);
            let last = clock.t - r.range(0.2, 9.0) as f64 * DAY;
            let new = q.tie(it).is_none();
            for (a, b) in [(c, it), (it, c)] {
                let t = all[a as usize].tie_mut(b, last);
                if new {
                    (t.like, t.trust) = (like, (0.6 * like + 0.15).clamp(-0.4, 0.8));
                }
                t.known = t.known.max(known);
            }
            let o = all[c as usize].outlook.get_or_insert_with(Default::default);
            if o.reared == 0 {
                o.reared = it;
            }
        }
    }
    // ---- and what all of it has come to by now
    let made: Vec<bool> = all.iter().map(|p| p.made()).collect();
    for p in all.iter_mut().skip(2).filter(|p| p.alive() && !p.made()) {
        let (mut n, mut like, mut fear) = (0.0f32, 0.0f32, 0.0f32);
        for t in p.ties.iter().filter(|t| t.known > 0.12 && made.get(t.who as usize).copied().unwrap_or(false)) {
            (n, like, fear) = (n + t.known, like + t.known * t.like, fear + t.known * t.fear);
        }
        if n == 0.0 {
            continue;
        }
        p.stand = super::regard::in_the_long_run(n, like / n);
        let to = at_home_with_them(n, fear / n, p.outlook.as_ref().is_some_and(|o| o.reared != 0));
        if to.abs() > 0.02 || p.outlook.is_some() {
            p.outlook.get_or_insert_with(Default::default).uneasy = to;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::live::{Live, Seen, Step};
    use super::super::made::tests::{corner, everyone, one};
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::super::stage::Stage;
    use super::*;
    use crate::anim::clip::Act;
    use crate::civ::history::NOW;
    use crate::civ::style::*;
    use crate::droid::Class;
    use crate::genome::Temper;
    use glam::Vec3;

    /// Somebody whom nobody would call anything in particular; and then whatever they are to be.
    fn of_such_a_mind(s: &mut Society, id: Id, f: impl Fn(&mut Temper)) {
        s.p_mut(id).pheno();
        s.p_mut(id).tags.clear();
        let t = &mut std::sync::Arc::make_mut(s.p_mut(id).pheno.as_mut().expect("a nature")).temper;
        *t = Temper { open: 0.5, consc: 0.5, extra: 0.5, agree: 0.5, neuro: 0.5, novelty: 0.5, aggro: 0.5, empathy: 0.5, self_control: 0.5, bond: 0.5, chrono: 0.5, learn: 0.5, passion: 0.5 };
        f(t);
    }
    /// A mother, a father and somebody small behind one door, who have never had to do with any of them; of the people of that name.
    fn family(s: &Society, culture: u8) -> [Id; 3] {
        let c = s.clock;
        let new = |i: Id| { let p = s.p(i); p.alive() && p.stand == 0.0 && p.outlook.is_none() };
        let at = |i: Id| s.p(i).home.map(|h| (h.town, h.lot));
        s.people.iter().skip(2).filter(|p| !p.made() && p.culture == culture && p.home.is_some() && (4.0..8.0).contains(&p.age(&c)) && p.mother > PLAYER && p.father > PLAYER).find(|p| [p.id, p.mother, p.father].into_iter().all(|i| new(i) && at(i) == at(p.id))).map(|p| [p.mother, p.father, p.id]).expect("a family")
    }
    /// So many nights go by in one place, and nothing else happens.
    fn nights(s: &mut Society, ti: usize, n: usize) {
        for _ in 0..n {
            s.clock.t += DAY;
            for i in s.towns[ti].folk.clone() {
                s.sleeps_on_it(i);
            }
            s.among_them(ti);
        }
    }
    fn grown(s: &Society, ti: usize, n: usize) -> Vec<Id> {
        let c = s.clock;
        s.mortals(ti).filter(|i| *i > PLAYER && { let p = s.p(*i); p.alive() && p.adult(&c) && p.role != Role::Stock && !p.role.law() && p.stand == 0.0 && p.outlook.is_none() }).take(n).collect()
    }
    fn seen(s: &Society, act: Deed, by: Id, to: Id) -> Memory {
        Memory { when: s.clock.t, act, by, to, place: s.p(if to != 0 { to } else { by }).town, feel: act.weigh().0, sure: 1.0, from: 0, note: String::new() }
    }

    /// She belongs to the mother. After a winter the father and the child know her as well, and she them; the neighbours do not. And the child is
    /// not afraid of the next one that it meets, then or twelve years later.
    #[test]
    fn the_whole_house_gets_to_know_her() {
        let mut s = world(5);
        let [mother, father, child] = family(&s, HEARTH);
        let ti = s.p(mother).town as usize;
        let her = one(&mut s, Class::Nandroid);
        s.give_android(her, mother);
        let next: Vec<Id> = grown(&s, ti, 60).into_iter().filter(|i| s.p(*i).home.map(|h| h.lot) != s.p(mother).home.map(|h| h.lot)).collect();
        let was: Vec<(f32, f32)> = [child, next[0]].iter().map(|i| regard(&s, *i, None)).collect();
        nights(&mut s, ti, 60);
        let known = |s: &Society, a: Id, b: Id| s.p(a).tie(b).map_or(0.0, |t| t.known);
        for i in [father, child] {
            assert!(known(&s, i, her) > 0.4 && known(&s, her, i) > 0.4, "{} and {}", known(&s, i, her), known(&s, her, i));
            assert_eq!(s.p(i).outlook.as_ref().map(|o| o.with.clone()), Some(vec![her]));
        }
        // (there may be another one in the place, at somebody's work; whoever has nothing to do with that one either is who they were)
        let others: Vec<Id> = next.iter().copied().filter(|i| !s.p(*i).ties.iter().any(|t| made(&s, t.who))).collect();
        assert!(next.iter().all(|i| s.p(*i).tie(her).is_none()) && others.len() > 10 && others.iter().all(|i| s.p(*i).outlook.is_none() && s.p(*i).stand == 0.0), "one of the neighbours has had it from somewhere");
        let now = regard(&s, child, None);
        eprintln!("a child of the hearth, of all of them: {:?} and after one winter {now:?}", was[0]);
        assert!(was[0].1 > 0.35 && now.1 < was[0].1 - 0.12);
        // twelve years on, and the house is a long way off
        s.p_mut(child).born -= 12.0 * s.clock.year_days() as f64 * DAY;
        s.p_mut(child).ties.retain(|t| t.who != her);
        s.p_mut(child).outlook.as_deref_mut().expect("it has one").with.clear();
        assert!(s.p(child).outlook.as_ref().is_some_and(|o| o.reared == her));
        for _ in 0..200 {
            s.sleeps_on_it(child);
            s.gets_used_to_it(child);
        }
        assert!(regard(&s, child, None).1 < was[0].1 - 0.08, "{:?}", regard(&s, child, None));
    }

    /// The mother has sold her. Nobody tells the others anything: they notice. Whoever was fond of her grieves, and has it against the mother;
    /// whoever could not stand her sleeps better; and it is once and not every night.
    #[test]
    fn she_is_not_there_any_more() {
        let mut s = world(5);
        let [mother, father, child] = family(&s, HEARTH);
        let ti = s.p(mother).town as usize;
        let her = one(&mut s, Class::Nandroid);
        s.give_android(her, mother);
        nights(&mut s, ti, 40);
        let now = s.clock.t;
        s.p_mut(child).tie_mut(her, now).like = 0.6;
        s.p_mut(father).tie_mut(her, now).like = -0.4;
        for i in [father, child] { s.p_mut(i).mood = Default::default() }
        let mum = |s: &Society| s.p(child).tie(mother).map_or(0.0, |t| t.like);
        let was = mum(&s);
        // (as `owners` has it, when somebody is had off to the counter)
        let m = Memory { act: Deed::Parted, ..seen(&s, Deed::Parted, mother, her) };
        s.p_mut(her).remember(m);
        let other = grown(&s, ti, 200).into_iter().find(|i| s.p(*i).home.is_some_and(|h| h.lot != s.p(mother).home.expect("a home").lot)).expect("somebody else");
        s.give_android(her, other);
        nights(&mut s, ti, 1);
        let q = s.p(child);
        eprintln!("{}: grief {:.2}, and in the diary: {:?}; {:.2} and then {:.2} for the mother", q.name(), q.mood.grief, q.journal.last().map(|n| &n.text), was, mum(&s));
        assert!(q.mood.grief > 0.35 && q.journal.last().is_some_and(|n| n.who == [her]) && q.memory.iter().any(|m| m.act == Deed::Parted && m.to == her && m.feel < -0.3));
        assert!(mum(&s) < was - 0.05);
        assert!(s.p(father).mood.grief == 0.0 && s.p(father).mood.joy > 0.0);
        let g = s.p(child).mood.grief;
        nights(&mut s, ti, 1);
        assert!(s.p(child).mood.grief <= g && s.p(child).outlook.as_ref().is_some_and(|o| !o.with.contains(&her)));
        // ---- and one that is taken to pieces is mourned when they are told of it, and not again at midnight
        let his = one(&mut s, Class::Labor);
        s.give_android(his, father);
        nights(&mut s, ti, 40);
        let now = s.clock.t;
        s.p_mut(child).tie_mut(his, now).like = 0.6;
        s.p_mut(child).mood = Default::default();
        s.scrap_android(his, other);
        let g = s.p(child).mood.grief;
        assert!(g > 0.2, "nobody has said a word to the child: {g}");
        nights(&mut s, ti, 1);
        assert_eq!(s.p(child).mood.grief, g);
    }

    /// Two of them have lost the same thing on the same day. One evening beside the nandroid and one is as low as she is; of the loader one has
    /// noticed nothing, unless one has known it for years. And between people nothing has changed hands but what always did.
    #[test]
    fn a_grief_that_fills_a_kitchen() {
        let mut s = world(5);
        let [a, b, _] = family(&s, METRO);
        for i in [a, b] { of_such_a_mind(&mut s, i, |_| {}) }
        let (her, him) = (one(&mut s, Class::Nandroid), one(&mut s, Class::Labor));
        let mut evening = |it: Id, known: f32| {
            let now = s.clock.t;
            let p = s.p_mut(it);
            p.mood = crate::mood::Mood { grief: 0.9, fear: 0.8, ..Default::default() };
            s.p_mut(a).mood = Default::default();
            let t = s.p_mut(a).tie_mut(it, now);
            (t.like, t.known) = (0.2, known);
            s.meet(a, it, 2.0);
            (s.p(a).mood.sadness, s.p(a).mood.fear)
        };
        let (kitchen, yard, years) = (evening(her, 0.0), evening(him, 0.0), evening(him, 0.95));
        eprintln!("beside her {kitchen:?}, beside a loader {yard:?}, and beside one that one has worked with for years {years:?}");
        assert!(kitchen.0 > 2.5 * yard.0 && kitchen.0 > 0.03 && years.1 > 2.5 * yard.1 && years.0 > 2.5 * yard.0);
        assert!(s.gets_through(b, a) == 1.0 && s.gets_through(a, her) == 1.0);
        // it is nobody to somebody to whom it is a thing, however it looks
        of_such_a_mind(&mut s, a, |t| t.empathy = 0.05);
        s.p_mut(a).ties.retain(|t| t.who != her);
        assert!(s.gets_through(her, a) < 0.35);
    }

    /// The same civil hour, every day for a month. To somebody with a heart it comes to something; somebody who has never thought that there was anybody
    /// there still does not; and up in the hills they are glad when it has gone. What an hour among people comes to is what it was.
    #[test]
    fn a_civil_hour_every_day() {
        let mut s = world(5);
        let it = one(&mut s, Class::Basic);
        let v = grown(&s, s.p(it).town as usize, 4);
        of_such_a_mind(&mut s, v[0], |t| t.empathy = 0.8);
        of_such_a_mind(&mut s, v[1], |t| t.empathy = 0.1);
        of_such_a_mind(&mut s, v[2], |t| t.neuro = 0.9);
        s.p_mut(v[2]).culture = GRAU;
        assert_eq!(s.takes_kindly(v[0], v[3]), (1.0, 1.0, 0.0));
        assert_eq!(s.takes_kindly(it, v[0]), (1.0, 1.0, 0.0));
        let like: Vec<f32> = v[..3].iter().map(|w| {
            // (what is thrown for falls one way and the other: ten of the same month)
            (0..10).map(|_| {
                s.p_mut(*w).ties.retain(|t| t.who != it);
                s.p_mut(it).ties.clear();
                for _ in 0..30 {
                    // (there has been a night in between, and everybody has slept on it)
                    for i in [*w, it] { s.p_mut(i).mood = Default::default() }
                    s.meet(*w, it, 1.0);
                }
                s.p(*w).tie(it).map_or(0.0, |t| t.like)
            }).sum::<f32>() / 10.0
        }).collect();
        eprintln!("with a heart {:.2}, without {:.2}, and up in the hills {:.2}", like[0], like[1], like[2]);
        assert!(like[0] > like[1] + 0.08 && like[0] > like[2] + 0.08 && like[0] > 0.05);
        // (and nobody comes to hate it for that)
        assert!(like.iter().all(|x| x.abs() < 0.45));
    }

    /// Somebody has struck one of them, and that is told to two people. To one of them it was done to somebody. That somebody has struck a
    /// neighbour is the same to both of them, and what it always was.
    #[test]
    fn it_was_done_to_somebody_or_to_something() {
        let mut s = world(5);
        let it = one(&mut s, Class::Basic);
        let v = grown(&s, s.p(it).town as usize, 5);
        let (soft, hard, by, neighbour, from) = (v[0], v[1], v[2], v[3], v[4]);
        of_such_a_mind(&mut s, soft, |t| (t.empathy, t.agree) = (0.9, 0.8));
        of_such_a_mind(&mut s, hard, |t| (t.empathy, t.agree) = (0.15, 0.3));
        let mut told = |to: Id| {
            let m = Memory { sure: 0.84, from, ..seen(&s, Deed::Hit, by, to) };
            [soft, hard].map(|w| {
                s.p_mut(w).ties.retain(|t| ![by, to, from].contains(&t.who));
                s.hear(w, &m, from);
                (s.p(w).tie(by).expect("they think something of them now").like, s.p(w).memory.iter().find(|x| x.to == to && x.act == Deed::Hit).expect("they have been told").feel, s.p(w).stand, s.p(w).outlook.is_some())
            })
        };
        let ([x, y], [p, q]) = (told(it), told(neighbour));
        eprintln!("struck an android: {x:?} {y:?}; struck a neighbour: {p:?} {q:?}");
        assert!(x.0 < 3.0 * y.0 && y.0 < 0.0 && x.1 < y.1 - 0.2 && x.2 > 0.0 && y.2 <= 0.0);
        let plain = -0.5f32 * 0.84 * 0.3 * 0.16;
        assert!((p.0 - plain).abs() < 1e-6 && p.0 == q.0 && p.1 == q.1 && p.1 == -0.5, "{} {}", p.0, plain);
        assert!((p.2, p.3) == (x.2, x.3) && (q.2, q.3) == (y.2, y.3), "that somebody has struck a neighbour has nothing to do with them");
    }

    /// Up in the hills nobody has one, and a man there is given one all the same. By the spring he does not turn round for it any more. If he has been
    /// given reason to be afraid of it, he does.
    #[test]
    fn one_gets_used_to_it() {
        let mut s = world(5);
        let [a, b, _] = family(&s, GRAU);
        for i in [a, b] { of_such_a_mind(&mut s, i, |_| {}) }
        let was = regard(&s, a, None).1;
        assert!(was > 0.5, "{was}");
        let it = one(&mut s, Class::Basic);
        s.give_android(it, a);
        let ti = s.p(a).town as usize;
        let now = s.clock.t;
        for i in [a, b] { s.p_mut(i).tie_mut(it, now).known = 0.5 }
        s.p_mut(b).tie_mut(it, now).fear = 0.9;
        nights(&mut s, ti, 70);
        let (x, y) = (regard(&s, a, None).1, regard(&s, b, None).1);
        eprintln!("{was:.2}; a winter later {x:.2}, and with something to be afraid of {y:.2}");
        assert!(x < was - 0.08 && y > x + 0.1);
        assert!(regard(&s, a, Some(it)).1 < x - 0.2, "and this one least of all");
        assert!(regard(&s, b, Some(it)).1 > regard(&s, a, Some(it)).1 + 0.3);
    }

    /// One of them has struck somebody. Whoever saw that lies awake, and whoever is told of it does too, a little less. One that has stolen a
    /// loaf is a thief, and nobody lies awake for a thief; and one that has got somebody out of the canal is no better sleep, but it is some.
    #[test]
    fn whoever_saw_that_lies_awake() {
        let mut s = world(5);
        let it = one(&mut s, Class::Labor);
        let v = grown(&s, s.p(it).town as usize, 7);
        for i in &v { of_such_a_mind(&mut s, *i, |_| {}) }
        let mut after = |k: usize, act: Deed, sure: f32| {
            let m = Memory { sure, from: if sure < 1.0 { v[6] } else { 0 }, ..seen(&s, act, it, v[6]) };
            s.hear(v[k], &m, v[6]);
            s.p(v[k]).outlook.as_ref().map_or(0.0, |o| o.uneasy)
        };
        let (saw, told, thief, saved) = (after(0, Deed::Hit, 1.0), after(1, Deed::Hit, 0.6), after(2, Deed::Stole, 1.0), after(3, Deed::Saved, 1.0));
        eprintln!("saw it {saw:.3}, was told {told:.3}; a thief {thief:.3}; saved somebody {saved:.3}");
        assert!(saw > 0.05 && told > 0.03 && told < saw && thief < 0.3 * saw && saved < -0.03);
        // and it is not all the same to whoever has done it
        for (heart, up) in [(0.9, true), (0.2, false)] {
            let w = v[if up { 4 } else { 5 }];
            of_such_a_mind(&mut s, w, |t| t.empathy = heart);
            s.deed(Deed::Hit, w, it, s.p(it).town, None, String::new());
            assert!((s.p(w).stand > 0.01) == up && (s.p(w).stand < -0.01) != up, "{}", s.p(w).stand);
        }
    }

    /// The work is gone, and there is one of them that has it. That is not forgotten when the next one says good morning.
    #[test]
    fn it_has_the_work_they_had() {
        let mut s = world(5);
        let it = one(&mut s, Class::Basic);
        let v = grown(&s, s.p(it).town as usize, 2);
        let was = v.iter().map(|i| regard(&s, *i, None)).collect::<Vec<_>>();
        s.loses_a_post_to(v[0], it);
        let is = v.iter().map(|i| regard(&s, *i, None)).collect::<Vec<_>>();
        assert!(is[0].0 < was[0].0 - 0.06 && is[0].1 >= was[0].1 && is[1] == was[1], "{was:?} {is:?}");
    }

    /// What is said of them at table is what the children think, who have never seen one; and nobody who is grown thinks so because their mother does.
    #[test]
    fn what_is_said_at_table() {
        let mut s = world(5);
        let [mother, _, child] = family(&s, METRO);
        let ti = s.p(mother).town as usize;
        for i in [mother, child] { of_such_a_mind(&mut s, i, |_| {}) }
        s.p_mut(child).ties.retain(|t| t.kin != Kin::None);
        s.p_mut(mother).stand = -0.8;
        s.outlook_of(mother).uneasy = 0.5;
        let was = regard(&s, child, None);
        for _ in 0..40 {
            // (she is as sure of it every evening)
            s.p_mut(mother).stand = -0.8;
            s.outlook_of(mother).uneasy = 0.5;
            nights(&mut s, ti, 1);
        }
        let is = regard(&s, child, None);
        eprintln!("the child: {was:?} and then {is:?}; the mother {:?}", regard(&s, mother, None));
        assert!(is.0 < was.0 - 0.1 && is.1 > was.1 + 0.1);
        s.p_mut(child).born -= 14.0 * s.clock.year_days() as f64 * DAY;
        let at = (s.p(child).stand, s.p(child).outlook.clone());
        s.at_table(child);
        assert_eq!((s.p(child).stand, s.p(child).outlook.clone()), at);
    }

    /// Two of the same mind, out of the same hills, who had one about the house when they were small. One of them has gone home; the other one lives where nobody
    /// turns round for one. After a winter they are not of the same mind.
    #[test]
    fn what_is_in_the_air() {
        let mut s = world(5);
        let new = one(&mut s, Class::Basic);
        let down = s.p(new).town as usize;
        let [up, ..] = family(&s, GRAU);
        let ti = s.p(up).town as usize;
        // (somebody up there has one as well, or there would be nothing to be said about them)
        let coal = one(&mut s, Class::Labor);
        let host = grown(&s, ti, 40).into_iter().find(|i| *i != up).expect("somebody");
        s.give_android(coal, host);
        let there = grown(&s, down, 1)[0];
        for i in [up, there] {
            of_such_a_mind(&mut s, i, |_| {});
            let p = s.p_mut(i);
            p.culture = GRAU;
            (p.post, p.partner, p.children) = (None, 0, vec![]);
            p.ties.clear();
            s.outlook_of(i).reared = coal;
        }
        let was = regard(&s, up, None).1;
        for t in [ti, down] { nights(&mut s, t, 60) }
        let (x, y) = (regard(&s, up, None).1, regard(&s, there, None).1);
        eprintln!("{was:.2}; at home in the hills {x:.2}, among those who build them {y:.2}");
        assert!(y < x - 0.06 && x <= was);
    }

    /// How somebody is with theirs goes by what they make of it, and not only by what they are like: the same man, to one that he is fond of,
    /// and to one that he cannot stand.
    #[test]
    fn how_they_are_with_theirs() {
        let mut s = world(5);
        let (dear, sore) = (one(&mut s, Class::Fembot), one(&mut s, Class::Fembot));
        let who = grown(&s, s.p(dear).town as usize, 1)[0];
        of_such_a_mind(&mut s, who, |t| t.aggro = 0.66);
        let now = s.clock.t;
        for (it, like) in [(dear, 0.6), (sore, -0.8)] {
            let t = s.p_mut(who).tie_mut(it, now);
            (t.like, t.known) = (like, 0.6);
        }
        assert_eq!((Manner::of(&s, who, Some(dear)), Manner::of(&s, who, Some(sore)), Manner::of(&s, who, None)), (Manner::Kind, Manner::Cruel, Manner::Fair));
        // and the player's is what it has had from them
        assert_eq!(Manner::of(&s, PLAYER, Some(dear)), Manner::Fair);
        let t = s.p_mut(dear).tie_mut(PLAYER, now);
        (t.like, t.fear) = (-0.5, 0.7);
        assert_eq!(Manner::of(&s, PLAYER, Some(dear)), Manner::Cruel);
    }

    /// The same people in the same street, and the same thing is done to her. But in the one town it is a week since one of them killed a man there; and in the
    /// other it is a week since one of them got a child out of the canal. In the one they laugh, and in the other they shout.
    #[test]
    fn the_same_street_on_another_day() {
        let day = |stand: f32, uneasy: f32| {
            let mut st = Stage::new(world(5), floor());
            let (her, at) = (one(&mut st.soc, Class::Nandroid), Vec3::new(5.0, 64.0, 5.0));
            st.put_here(her, at);
            let v = grown(&st.soc, st.soc.p(her).town as usize, 41);
            let (by, all) = (v[0], &v[1..]);
            st.put_here(by, at - Vec3::X);
            for (i, w) in all.iter().enumerate() {
                st.soc.p_mut(*w).stand = stand;
                st.soc.outlook_of(*w).uneasy = uneasy;
                let t = i as f32 / all.len() as f32 * std::f32::consts::TAU;
                st.put_here(*w, at + Vec3::new(7.0 * t.cos(), 0.0, 7.0 * t.sin()));
                let a = st.get_mut(*w).expect("there");
                a.plan = [Step::Do { act: Act::None, secs: 500.0, at: None }].into();
                a.seen = vec![Seen { id: her, at, sure: 1.0, clear: 1.0, t: 0.0 }];
            }
            st.glance_for_test();
            st.bystanders(her, by, at);
            let n = |f: &dyn Fn(&Live) -> bool| all.iter().filter_map(|w| st.get(*w)).filter(|a| f(a)).count();
            (n(&|a| a.spark.help.is_some_and(|h| h.0 == her)), n(&|a| matches!(a.plan.front(), Some(Step::Do { act: Act::Laugh, .. }))), all.len())
        };
        let (soured, mended) = (day(-0.8, 0.5), day(0.8, -0.3));
        eprintln!("mean to do something, and laugh, of so many: {soured:?} where they have reason to be afraid, {mended:?} where they have reason not to");
        assert!(soured.2 > 20 && mended.0 > soured.0 + 4 && soured.1 > mended.1 + 2);
    }

    /// A new world has all of it behind it. Whoever knows one has got used to it or has not; here and there is somebody grown who had one about when they
    /// were small, and lives on the other side of the town now; and of whoever has never had to do with one there is nothing written down.
    #[test]
    fn a_new_world_has_it_behind_it() {
        let s = world(5);
        let c = Clock::new(NOW, 4);
        let ties = |p: &Person| p.ties.iter().filter(|t| made(&s, t.who)).count();
        let (mut used, mut reared, mut away) = (0, 0, 0);
        for p in s.people.iter().skip(2).filter(|p| p.alive() && !p.made()) {
            if ties(p) == 0 {
                assert!(p.stand == 0.0 && p.outlook.is_none() && s.makes_of_them(p.id).is_empty(), "{} has never seen one", p.name());
            }
            let Some(o) = &p.outlook else { continue };
            let told = s.makes_of_them(p.id);
            assert!(told.ends_with('.') && !told.contains("  ") && !told.contains(" ,") && !told.contains(".."), "{told}");
            used += (o.uneasy < -0.05) as usize;
            if o.reared != 0 {
                reared += 1;
                assert!(p.tie(o.reared).is_some_and(|t| t.known > 0.3) && s.p(o.reared).tie(p.id).is_some(), "{} and whoever it was do not know one another", p.name());
                away += (p.age(&c) > 18.0 && p.home.map(|h| (h.town, h.lot)) != s.p(o.reared).home.map(|h| (h.town, h.lot))) as usize;
            }
        }
        eprintln!("{used} have got used to them; {reared} grew up with one, {away} of them grown and gone");
        // (hardly anybody has had one for as long as it takes a child to grow up and go; but there are some)
        assert!(used > 100 && reared > 20 && away > 0);
        assert!(everyone(&s).all(|p| p.stand == 0.0 && p.outlook.is_none()), "what one of them makes of the others is not written down here");
    }

    /// Where there are none, a night is what it was, to the letter: of the people of a place that has never had one every line in the books is the
    /// same afterwards. And what somebody has of it is still there in the morning, out of a file.
    #[test]
    fn nobody_else_is_any_different() {
        let mut s = world(5);
        let none = |s: &Society, ti: usize| s.mortals(ti).count() > 40 && s.towns[ti].folk.iter().all(|i| !s.p(*i).made() && s.p(*i).outlook.is_none() && s.p(*i).stand == 0.0 && !s.p(*i).ties.iter().any(|t| made(s, t.who)));
        let ti = (0..s.towns.len()).find(|t| none(&s, *t)).expect("a place without any");
        let book = |s: &Society| s.towns[ti].folk.iter().map(|i| serde_json::to_string(s.p(*i)).expect("json")).collect::<Vec<_>>();
        let dice = s.rng.clone().next_u64();
        let was = book(&s);
        for i in s.towns[ti].folk.clone() { s.sleeps_on_it(i) }
        s.among_them(ti);
        assert!(book(&s) == was && s.rng.clone().next_u64() == dice);
        assert!(!was[0].contains("outlook") && !was[0].contains("stand"));
        // two of them talk about somebody who has struck somebody
        let v = grown(&s, ti, 4);
        let m = seen(&s, Deed::Hit, v[2], v[3]);
        s.hear(v[0], &m, v[2]);
        s.meet(v[0], v[1], 1.0);
        assert!(v.iter().all(|i| s.p(*i).outlook.is_none() && s.p(*i).stand == 0.0));
        // ---- and what there is of it is kept
        let p = s.people.iter().find(|p| p.outlook.as_ref().is_some_and(|o| o.reared != 0)).expect("somebody who grew up with one");
        let back: Person = serde_json::from_str(&serde_json::to_string(p).expect("json")).expect("and back");
        assert!(back.outlook == p.outlook && back.stand == p.stand);
        let mut o = Outlook { uneasy: 0.1, with: vec![7, 9], reared: 9 };
        o.rename(|x| if *x == 9 { *x = 1 });
        assert_eq!(o, Outlook { uneasy: 0.1, with: vec![7, 1], reared: 1 });
    }

    /// Nobody's idea of what is right: only to be read. What three towns make of them, week by week, when nothing in particular happens, or as much of it as
    /// `DAYS` says. `cargo test -p bloom_core -- --ignored --nocapture what_becomes_of_an_opinion`
    #[test]
    #[ignore = "to be read, and not to be passed"]
    fn what_becomes_of_an_opinion() {
        let days: usize = std::env::var("DAYS").ok().and_then(|d| d.parse().ok()).unwrap_or(56);
        let mut s = corner();
        let c = s.clock;
        for d in 0..=days {
            if d % 7 == 0 {
                let of = |f: &dyn Fn(&Person) -> bool| {
                    let v: Vec<&Person> = s.people.iter().skip(2).filter(|p| p.alive() && !p.made() && f(p)).collect();
                    let n = v.len().max(1) as f32;
                    let (stand, more) = (v.iter().map(|p| p.stand).sum::<f32>() / n, v.iter().filter_map(|p| p.outlook.as_ref()).map(|o| o.uneasy).sum::<f32>() / n);
                    let r = v.iter().map(|p| regard(&s, p.id, None)).fold((0.0, 0.0), |a, b| (a.0 + b.0 / n, a.1 + b.1 / n));
                    format!("{} of them, stand {stand:+.3}, uneasy {more:+.3}; in all {:+.3} {:.3}", v.len(), r.0, r.1)
                };
                let about = |p: &Person| p.outlook.as_ref().is_some_and(|o| !o.with.is_empty());
                eprintln!("day {d:3}: has one about: {}\n         has not:       {}\n         children:      {}", of(&|p| about(p)), of(&|p| !about(p)), of(&|p| p.age(&c) < 13.0));
                let mut n: std::collections::BTreeMap<&str, usize> = Default::default();
                for p in s.people.iter().skip(2).filter(|p| p.alive() && p.droid.as_ref().is_some_and(|d| d.owner > PLAYER && d.on)) {
                    *n.entry(match Manner::of(&s, p.droid.as_ref().expect("made").owner, Some(p.id)) { Manner::Kind => "kind", Manner::Fair => "fair", Manner::Careless => "careless", Manner::Cruel => "cruel" }).or_default() += 1;
                }
                let missed = s.people.iter().skip(2).flat_map(|p| p.memory.iter().filter(|m| m.act == Deed::Parted && m.by == p.id && made(&s, m.to) && s.clock.t - m.when < 7.0 * DAY)).count();
                eprintln!("         how theirs are treated: {n:?}; missed by somebody this week: {missed}");
            }
            let to = s.clock.t + DAY;
            let at = std::time::Instant::now();
            s.advance(to);
            if d % 14 == 0 { eprintln!("         (a day in {:.1} s)", at.elapsed().as_secs_f32()) }
        }
    }

    /// One of them has killed a man outside a shop, and four people saw it. That is all that happens. In a week the town has turned against all of
    /// them, by the doors that all news goes through: whoever thinks worse of them has been told by somebody. In another town it was somebody
    /// whom one of them got out of the canal.
    #[test]
    fn one_bad_night_goes_round_a_town() {
        let week = |what: Option<Deed>| {
            let mut s = corner();
            let new = one(&mut s, Class::Basic);
            let t = s.p(new).town as usize;
            let c = s.clock;
            let it = s.towns[t].folk.iter().copied().find(|i| s.p(*i).tireless() && !s.p(*i).put() && s.p(*i).droid.as_ref().is_some_and(|d| d.owned())).expect("one of them");
            let v: Vec<Id> = s.mortals(t).filter(|i| *i > PLAYER && s.p(*i).adult(&c) && s.p(*i).role != Role::Stock && !s.p(*i).role.law()).take(400).collect();
            let (man, saw) = (v[0], &v[1..5]);
            match what {
                Some(Deed::Killed) => s.die_before(man, "a blow to the head", it, saw),
                Some(d) => {
                    s.deed(d, it, man, t as u16, None, String::new());
                    let m = seen(&s, d, it, man);
                    saw.iter().for_each(|w| s.hear(*w, &m, it));
                }
                None => {}
            }
            let to = s.clock.t + 7.0 * DAY;
            s.advance(to);
            let about = |m: &Memory| m.by == it && m.to == man && Some(m.act) == what;
            let told: Vec<Id> = v[5..].iter().copied().filter(|i| s.p(*i).alive() && s.p(*i).memory.iter().any(|m| about(m) && m.from != 0)).collect();
            let all: Vec<Id> = v[5..].iter().copied().filter(|i| s.p(*i).alive()).collect();
            let mean = |w: &[Id]| w.iter().map(|i| regard(&s, *i, None)).fold((0.0, 0.0), |a, b| (a.0 + b.0 / w.len().max(1) as f32, a.1 + b.1 / w.len().max(1) as f32));
            (told.len(), all.len(), mean(&told), mean(&all))
        };
        let (plain, bad, good) = (week(None), week(Some(Deed::Killed)), week(Some(Deed::Saved)));
        eprintln!("an ordinary week {plain:?}\nafter the one night {bad:?}\nafter the canal {good:?}");
        assert!(plain.0 == 0 && bad.0 > 40 && good.0 > 20);
        assert!(bad.3.0 < plain.3.0 - 0.02 && bad.3.1 > plain.3.1 + 0.02, "the town as a whole");
        assert!(good.3.0 > plain.3.0 + 0.005);
    }
}
