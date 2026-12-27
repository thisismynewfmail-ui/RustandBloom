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
    x * m.sure
}

impl Society {
    /// Whatever has been written down about somebody and those who were made; it begins with the first of it.
    fn outlook_of(&mut self, who: Id) -> &mut Outlook {
        self.p_mut(who).outlook.get_or_insert_with(Default::default)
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
        let x = if feel < -0.2 { 0.20 * -feel * (heart - 0.58).clamp(-0.35, 0.3) } else { 0.08 * feel.max(0.0) };
        let q = self.p_mut(who);
        q.stand = (q.stand + x * (1.0 - 0.5 * q.stand.abs())).clamp(-1.0, 1.0);
        self.shaken_by(who, m);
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
        for id in folk {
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
        let v: Vec<Id> = [q.mother, q.father].into_iter().filter(|i| *i > PLAYER && { let o = self.p(*i); o.alive() && (o.stand != 0.0 || o.outlook.is_some()) && o.home.map(|h| (h.town, h.lot)) == home }).collect();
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
