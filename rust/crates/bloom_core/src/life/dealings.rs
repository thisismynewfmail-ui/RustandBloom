//! What somebody who was born has been through with those who were made.
//!
//! `clockwork::regard` says how warm somebody is towards them, and how uneasy. This is why, for whoever has to put it into words. She was
//! nursed by one when she had the fever. There is one at the counter where he used to stand. There has been one in the kitchen for as long as
//! the child can remember. He struck his, when nobody was looking, and has told nobody.
//!
//! Nothing of it is kept here. It is all written down already, in what people remember, whom they know, what work they had and who has the
//! papers, and is only read together ([`with`]). What people say to them and about them (`cogs::because`, `cogs::to_it`), what goes through
//! their heads ([`Stage::thinks_of_them`]), what a language model is told that they know (`llm::clockwork`), and what they put on paper
//! (`petition`) all ask here, so that it is the same story wherever it comes out. Whoever has never had to do with one has nothing here,
//! and says, thinks and writes what they would have.

use super::clockwork::{regard, Cog};
use super::duty::alike;
use super::person::{Id, *};
use super::society::Society;
use super::stage::*;
use crate::civ::phrase::an;
use crate::droid::{Change, Seat};
use crate::rng::hash;
use crate::time::DAY;

/// What it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    /// it tended them; it got them out of something; it was good to them, and need not have been
    Nursed, Saved, Kind,
    /// it hurt them, or held something on them
    Hurt,
    /// it stands where they stood
    Replaced,
    /// it was about the house when they were small
    Raised,
    /// they have the papers for it; or somebody has whose roof they are under
    Own, Roof,
    /// it is theirs, and it is not where it ought to be
    Gone,
    /// there is nobody in it any more; and it was about them every day, and is not, and nobody has said why (`outlook`)
    Dead, Missed,
    /// it has the bench next to theirs
    Beside,
    /// what they have done to one, and what they have done for one
    Did, Helped,
    /// what has been done to one, that they have seen or been told of, and what has been done for one; and what one of them has done, the bad of
    /// it and the good
    Seen, Cared, Harm, Good,
    /// one that they have got to know, and are fond of, or cannot stand
    Fond, Sour,
}

/// One thing that stands between somebody and one of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dealing {
    pub what: What,
    /// which of them
    pub it: Id,
    /// whoever else is in it: who let them go, who did that to it, whom it did it to; 0, if there is nobody
    pub other: Id,
    pub act: Deed,
    pub when: f64,
    /// how much it weighs with them, and which way: above nought it speaks for all of them, below it against
    pub weight: f32,
    /// 1 they were there .. 0 it is only a story
    pub sure: f32,
}

/// Is that one of those who were made?
fn made(s: &Society, i: Id) -> bool {
    i != 0 && (i as usize) < s.people.len() && s.p(i).made()
}

/// Since when it has been whoever's it is now.
pub fn had_since(s: &Society, it: Id) -> f64 {
    let o = s.p(it);
    let Some(d) = &o.droid else { return s.clock.t };
    let sold = d.past.iter().rev().find(|p| matches!(p.what, Change::Sold)).map(|p| p.when);
    // (nobody has had one for longer than they have been there themselves)
    let owner = if d.owner != 0 { s.p(d.owner).born } else { f64::MIN };
    sold.unwrap_or(o.born).max(owner)
}
/// With whom it is, if that is not anybody whose it is: it is going along behind them, or they have it in their hands or in their bag.
pub fn gone_with(s: &Society, it: Id) -> Option<Id> {
    let o = s.p(it);
    let d = o.droid.as_ref()?;
    let w = d.berth.bearer().or((o.follows != 0).then_some(o.follows))?;
    let theirs = |w: Id| d.owner != 0 && (w == d.owner || s.p(d.owner).partner == w || s.p(d.owner).children.contains(&w));
    (d.owned() && w != d.owner && !theirs(w)).then_some(w)
}
/// Does whoever has the papers know that it is gone? They have seen who has it, or have looked for it and not found it.
fn missed(s: &Society, who: Id, it: Id) -> bool {
    let n = &s.p(it).given;
    let (a, b) = (s.whereabouts(who), s.whereabouts(it));
    (a[0] - b[0]).hypot(a[2] - b[2]) < 24.0 || s.p(who).memory.iter().any(|m| m.act == Deed::Stole && m.to == who && m.note.contains(n.as_str()))
}
/// Which of them has the place that was theirs. (Whoever is let go for one writes down who let them go, and for whom.)
fn has_the_place(s: &Society, who: Id, m: &Memory) -> Id {
    s.p(who).journal.iter().rev().find(|n| (n.when - m.when).abs() < 2.0 && n.who.len() == 2 && n.who[0] == m.by && made(s, n.who[1])).map_or(0, |n| n.who[1])
}

/// Everything that stands between somebody and one of them, or all of them: what weighs most comes first.
pub fn with(s: &Society, who: Id, it: Option<Id>) -> Vec<Dealing> {
    let q = s.p(who);
    let mut v: Vec<Dealing> = vec![];
    let about = |i: Id| made(s, i) && it.is_none_or(|x| x == i);
    // (hardly anybody has anything to do with any, in most places, and then that is soon found out)
    if who == 0 || q.made() || !q.ties.iter().any(|t| about(t.who)) && !q.memory.iter().any(|m| about(m.by) || about(m.to) || m.act == Deed::Fired) {
        return v;
    }
    let now = s.clock.t;
    let heart = q.nature().temper.empathy;
    let like = |i: Id| q.tie(i).map_or(0.0, |t| t.like);
    for m in &q.memory {
        let (x, feel) = (m.vivid(now), m.act.weigh().0);
        let mut put = |what: What, it: Id, other: Id, weight: f32| v.push(Dealing { what, it, other, act: m.act, when: m.when, weight, sure: m.sure });
        if m.act == Deed::Fired && m.to == who {
            let tin = has_the_place(s, who, m);
            if about(tin) {
                // as long as they have found nothing else it is as if it had been this morning
                put(What::Replaced, tin, m.by, -(x + if q.role == Role::None { 0.45 } else { 0.05 }));
            }
        } else if m.to == who && about(m.by) {
            match m.act {
                Deed::Healed => put(What::Nursed, m.by, 0, 0.15 + x),
                Deed::Saved => put(What::Saved, m.by, 0, 0.35 + x),
                Deed::Kind | Deed::Gift | Deed::Praised => put(What::Kind, m.by, 0, x),
                _ if feel < -0.3 => put(What::Hurt, m.by, 0, -(0.15 + 1.3 * x)),
                _ => {}
            }
        } else if m.by == who && about(m.to) {
            match m.act {
                Deed::Healed | Deed::Saved | Deed::Kind | Deed::Gift => put(What::Helped, m.to, 0, 0.6 * x),
                // (unless it is back)
                Deed::Parted if !q.outlook.as_ref().is_some_and(|o| o.with.contains(&m.to)) => put(What::Missed, m.to, 0, 0.25 + x),
                // whoever has no heart for it has forgotten it by the evening
                _ if feel < -0.1 => put(What::Did, m.to, 0, (0.10 + x) * (heart - 0.25).clamp(0.05, 1.0)),
                _ => {}
            }
        } else if about(m.to) {
            let fond = like(m.to);
            if matches!(m.act, Deed::Died | Deed::Killed | Deed::Unmade | Deed::Machine | Deed::Vanished) && !s.p(m.to).alive() && fond > 0.12 {
                put(What::Dead, m.to, m.by, 0.4 + 0.6 * fond);
            } else if feel < -0.2 {
                put(What::Seen, m.to, m.by, 1.4 * x * (heart + 0.4 * fond - 0.38).clamp(-0.3, 0.8));
            } else if feel > 0.2 && m.by != 0 {
                // (whoever has no heart for it has noticed all the same; one does not see it every day)
                put(What::Cared, m.to, m.by, 0.8 * x * (0.3 + 0.7 * heart + 0.3 * fond).clamp(0.3, 1.0));
            }
        } else if about(m.by) && m.to != 0 {
            if feel < -0.3 { put(What::Harm, m.by, m.to, -x) } else if feel > 0.3 { put(What::Good, m.by, m.to, x) }
        }
    }
    let home = q.home.map(|h| (h.town, h.lot));
    let young = 10.0 * s.clock.year_days() as f64 * DAY;
    for t in q.ties.iter().filter(|t| about(t.who)) {
        let o = s.p(t.who);
        let Some(d) = o.droid.as_ref().filter(|_| o.alive()) else { continue };
        let mut put = |what: What, other: Id, when: f64, weight: f32| v.push(Dealing { what, it: t.who, other, act: Deed::Met, when, weight, sure: 1.0 });
        let kin = |w: Id| w != 0 && (w == q.partner || w == q.mother || w == q.father || q.children.contains(&w));
        let roof = home.is_some() && home == o.home.map(|h| (h.town, h.lot)) && (d.owner != 0 || o.role == Role::Servant);
        if d.owner == who {
            put(What::Own, 0, had_since(s, t.who), 0.18 + 0.5 * t.like);
            if let Some(w) = gone_with(s, t.who).filter(|w| *w != who && missed(s, who, t.who)) {
                put(What::Gone, w, now, 0.8 + 0.6 * t.like.max(0.0));
            }
        } else if kin(d.owner) || roof {
            put(What::Roof, d.owner, had_since(s, t.who), 0.12 + 0.5 * t.like);
        }
        let small = q.outlook.as_ref().is_some_and(|x| x.reared == t.who);
        if small || t.known > 0.3 && o.born < q.born + young && (d.owner != 0 && (d.owner == q.mother || d.owner == q.father) || roof && q.age(&s.clock) < 18.0) {
            put(What::Raised, d.owner, o.born.max(q.born), 0.22 + 0.5 * t.like);
        }
        let bench = q.post.map(|p| (p.town, p.lot)).filter(|l| Some(*l) == o.post.map(|p| (p.town, p.lot)) && Some(*l) != home);
        if bench.is_some() && t.known > 0.15 {
            put(What::Beside, 0, now, 0.06 + 0.5 * t.like * t.known);
        } else if t.known > 0.12 && t.like.abs() > 0.22 && d.owner != who {
            put(if t.like > 0.0 { What::Fond } else { What::Sour }, 0, t.last, t.like * (0.3 + 0.7 * t.known));
        }
    }
    v.sort_by(|a, b| b.weight.abs().total_cmp(&a.weight.abs()));
    // (the same thing is not told twice; but who it was that did it is not the same thing)
    let mut told: Vec<(What, Id, Id)> = vec![];
    v.retain(|d| { let k = (d.what, d.it, if matches!(d.what, What::Seen | What::Cared | What::Harm | What::Good) { d.other } else { 0 }); !told.contains(&k) && { told.push(k); true } });
    v.truncate(14);
    v
}

/// How sore somebody is that one of them has work: it has theirs; or there it stands, at what they used to do, and they have nothing. Nought
/// for whoever has work, and for whoever never did anything of the kind.
pub fn sore(s: &Society, who: Id, it: Option<Id>) -> f32 {
    let q = s.p(who);
    if q.made() || !q.adult(&s.clock) || q.role == Role::Stock {
        return 0.0;
    }
    if with(s, who, it).iter().any(|d| d.what == What::Replaced) {
        return 1.0;
    }
    let Some(was) = q.suited.filter(|r| q.role == Role::None && !matches!(r, Role::None | Role::Child | Role::Beggar | Role::Wanderer)) else { return 0.0 };
    let has = |i: Id| made(s, i) && s.p(i).alive() && s.p(i).post.is_some() && alike(was, s.p(i).role);
    match it {
        Some(i) => if has(i) { 0.6 } else { 0.0 },
        None => if q.ties.iter().any(|t| t.known > 0.05 && has(t.who)) { 0.35 } else { 0.0 },
    }
}

/// What somebody calls one of them, who may have to ask what it is called.
pub fn named(s: &Society, who: Id, it: Id) -> String {
    let o = s.p(it);
    if o.droid.as_ref().is_some_and(|d| d.owner == who) || s.p(who).tie(it).is_some_and(|t| t.known > 0.06) { o.given.clone() } else { format!("some {}", o.sort()) }
}
/// The place that it has work in, as one says it.
pub fn place_of(s: &Society, it: Id) -> String {
    s.p(it).post.map_or("the place".into(), |p| s.house_of((p.town, p.lot)))
}
/// What they did there, before it did.
pub fn trade_of(s: &Society, who: Id, it: Id) -> &'static str {
    let q = s.p(who);
    q.suited.filter(|r| !matches!(r, Role::None | Role::Child)).unwrap_or(s.p(it).role).title()
}
/// What was done, as one says it of whoever did it: "struck", "took a limb off".
pub fn did(act: Deed) -> &'static str {
    match act { Deed::Unmade => "had the last of", Deed::Killed => "made an end of", Deed::Broke => "broke", Deed::Unlimbed => "took a limb off", a => a.verb() }
}

impl Dealing {
    /// The same, told to whoever it has happened to, as a clause without its stop: "Pim tended you, three days ago".
    pub fn put(&self, s: &Society, who: Id) -> String {
        let n = named(s, who, self.it);
        let o = s.p(self.it);
        let [they, them, ..] = o.spoken_of();
        let ago = super::say::ago(((s.clock.t - self.when) / DAY).max(0.0));
        let long = super::clockwork::span(&s.clock, (s.clock.t - self.when).max(DAY));
        let person = |i: Id| match i { 0 => "somebody".to_string(), PLAYER => "the traveller".into(), i if i == who => "you".into(), i => if s.p(who).tie(i).is_some_and(|t| t.known > 0.06 || t.kin != Kin::None) { s.p(i).given.clone() } else { an(s.p(i).stranger(&s.clock)) } };
        let saw = if self.sure > 0.85 { "you saw it" } else { "you have been told" };
        match self.what {
            What::Nursed => format!("{n} tended you, {ago}, when you could not do it yourself"),
            What::Saved => format!("{n} got you out of it, {ago}; you would not be here"),
            What::Kind => format!("{n} was good to you, {ago}, and nobody had told {them} to be"),
            What::Hurt => format!("{n} {} you, {ago}, and you have not forgotten it", did(self.act)),
            What::Replaced => format!("{} let you go, {ago}: you were a {} at {}, and now {n} is there, by day and by night, and is not paid for it", capital(&person(self.other)), trade_of(s, who, self.it), place_of(s, self.it)),
            What::Raised => format!("{n} has been about the house for as long as you can remember"),
            What::Own => format!("{n} is yours: you have the papers, and have had {them} for {long}"),
            What::Roof => if self.other != 0 { format!("{n} belongs to {}, and lives where you live", person(self.other)) } else { format!("{n} lives where you live, and belongs to the house") },
            What::Gone => format!("{n} is yours and is not where {they} ought to be: {they} is with {}, and nobody has asked you", person(self.other)),
            What::Dead => format!("{n}, whom you knew, is gone{}", if o.cause.is_empty() { String::new() } else { format!(": {}", o.cause) }),
            What::Missed => format!("{n}, whom you had about you every day, is not there any more, {ago}, and you miss {them}"),
            What::Beside => format!("you work beside {n} at {}", place_of(s, self.it)),
            What::Did => format!("you {} {n}, {ago}, and it has not been spoken of", did(self.act)),
            What::Helped => format!("you {} {n}, {ago}", if self.act == Deed::Healed { "put right what was the matter with" } else { did(self.act) }),
            What::Seen => format!("{} {} {n}, {ago} ({saw})", person(self.other), did(self.act)),
            What::Cared => format!("{} {} {n}, {ago} ({saw})", person(self.other), if self.act == Deed::Healed { "put right what was the matter with" } else { did(self.act) }),
            What::Harm | What::Good => format!("{n} {} {}, {ago} ({saw})", did(self.act), person(self.other)),
            What::Fond => format!("you have got fond of {n}"),
            What::Sour => format!("you cannot stand {n}"),
        }
    }
}
fn capital(t: &str) -> String {
    super::talk::cap(t)
}

/// Has it been said already: that they are grateful to it for that, or sorry? One does not say so every morning.
pub fn has_said(q: &Person, it: Id, d: &Dealing) -> bool {
    q.journal.iter().rev().take(60).any(|n| n.when > d.when && n.who.first() == Some(&it) && n.text.starts_with(SAID))
}
/// How a note begins that is about having said so.
const SAID: &str = "I have told ";

/// Is there something that somebody would say to that one, and has not said yet: thank you, or that they are sorry? How much it presses,
/// and which of the two. (`been`: what there is between them, `with`)
pub fn has_to_say(s: &Society, who: Id, it: Id, been: &[Dealing]) -> Option<(f32, Cog)> {
    let q = s.p(who);
    let left = |d: &&Dealing| d.it == it && !has_said(q, it, d);
    let owes = been.iter().filter(left).filter(|d| matches!(d.what, What::Nursed | What::Saved | What::Kind)).map(|d| (0.4 + 3.0 * d.weight, Cog::Owing));
    // (whoever has no heart for it does not come to it)
    let sorry = been.iter().filter(left).filter(|d| d.what == What::Did && d.weight > 0.14).map(|d| (0.3 + 4.0 * d.weight, Cog::Amends));
    owes.chain(sorry).max_by(|a, b| a.0.total_cmp(&b.0))
}

impl Society {
    /// Somebody has thanked one of them for something that it did, or told it that they are sorry for something that they did. That is not
    /// nothing, on either side; and it is only said once.
    pub(super) fn has_been_said(&mut self, who: Id, it: Id, sorry: bool) {
        let (now, place) = (self.clock.t, self.p(it).town);
        let n = named(self, who, it);
        let [_, them, ..] = self.p(it).spoken_of();
        let line = if sorry { format!("{SAID}{n} that I am sorry. I do not know what one of them does with that.") } else { format!("{SAID}{n} that I have not forgotten it. Somebody ought to have told {them}.") };
        let q = self.p_mut(who);
        q.note(now, line, 0.35, vec![it]);
        if sorry {
            q.mood.shame *= 0.6;
        }
        let q = self.p_mut(it);
        q.mood.add("joy", if sorry { 0.12 } else { 0.25 });
        let t = q.tie_mut(who, now);
        // (it had not been waiting for that. It had given up waiting for that)
        (t.like, t.trust, t.fear) = ((t.like + 0.08).min(1.0), (t.trust + if sorry { 0.06 } else { 0.08 }).min(1.0), t.fear * if sorry { 0.75 } else { 0.9 });
        q.remember(Memory { when: now, act: Deed::Kind, by: who, to: it, place, feel: 0.45, sure: 1.0, from: 0, note: if sorry { "said that they were sorry" } else { "said thank you, and what for" }.into() });
    }
}

impl Stage {
    /// What goes through somebody's head about those who were made: about the one before them, their own, the one that has their place, and
    /// what they did when nobody was looking. Nothing, for whoever has none before them and none on their mind.
    pub(super) fn thinks_of_them(&self, id: Id) -> Vec<(f32, String)> {
        let s = &self.soc;
        let q = s.p(id);
        let mut v: Vec<(f32, String)> = vec![];
        if q.made() || q.age(&s.clock) < 5.0 {
            return v;
        }
        let at = self.get(id).map(|a| a.pos);
        let near: Option<Id> = at.and_then(|p| self.near(p, 8.0).filter(|x| x.id != id && matches!(x.kind, Being::Person | Being::You) && s.p(x.id).made()).min_by(|a, b| (a.pos - p).length().total_cmp(&(b.pos - p).length())).map(|x| x.id));
        let all = with(s, id, None);
        if near.is_none() && all.is_empty() {
            return v;
        }
        // (the same thing goes through a head in the same words, as long as it is the same day)
        let turn = |k: usize, i: Id| hash(s.seed, &[id as i64, i as i64, s.clock.day(), k as i64]) as usize;
        let mut add = |w: f32, i: Id, l: &[&str]| {
            if w > 0.05 && !l.is_empty() {
                let o = s.p(i);
                let [they, them, their, _] = o.spoken_of();
                let t = l[turn(l.len(), i) % l.len()].replace("{it}", &named(s, id, i)).replace("{they}", they).replace("{them}", them).replace("{their}", their).replace("{They}", &capital(they)).replace("{part}", o.droid.as_ref().and_then(|d| d.lacks().next()).map_or("arm", |p| super::clockwork::word(p))).replace("{place}", &place_of(s, i));
                v.push((w, capital(&t)));
            }
        };
        let small = q.age(&s.clock) < 13.0;
        if let Some(i) = near {
            let (warm, uneasy) = regard(s, id, Some(i));
            let o = s.p(i);
            let d = o.droid.as_ref();
            let on = d.is_some_and(|d| d.on);
            let head = d.is_some_and(|d| d.torso.is_none() && d.pressed.is_none());
            let block = d.is_some_and(|d| d.pressed.is_some());
            if small {
                add(0.5 + 0.4 * warm.max(0.0), i, &["If I stand still for as long as {it} does, I'll win.", "I wonder whether {they} knows that I can see {them}.", "{They} hasn't blinked. I'm going to count."]);
            } else {
                add((uneasy - 0.35) * 2.6, i, if on { &["Don't look at it. It'll look back. It's looking back.", "It hasn't moved. It hasn't moved the whole time. Why hasn't it moved?", "What does it do with its face when I turn round?"] } else { &["It's off. It's only off. Things that are off don't listen.", "Somebody ought to shut its eyes."] });
                add((warm - 0.12) * 1.5, i, if on { &["Does anybody ever ask {them} anything, except to do something?", "{They} looked round when I sighed. Nobody else did.", "I ought to say something to {them}. What does one say?"] } else { &["Did they tell {them} first? One would like to think that they'd told {them} first.", "It isn't sleep. Somebody told me that, and I wish that they hadn't."] });
                add((-warm - 0.08) * 1.4, i, &["Why do they give them faces?", "That's a year's wages, standing there with its mouth shut.", "If it stopped, would anybody say 'she's stopped', or 'it's broken'? It's broken."]);
                add(if block { 1.2 + 0.8 * uneasy + 0.8 * warm.max(0.0) } else { 0.0 }, i, &["There's a face in the side of it, and it blinks.", "Somebody folded {them}. Somebody stood there, and folded {them}, and then went home.", "It said good morning. It's as high as my knee, and it's got a sleeve sticking out of it, and it said good morning.", "If I stood on that, I'd be standing on {them}."]);
                add(if head { 0.7 + 0.8 * uneasy + 0.6 * warm.max(0.0) } else { 0.0 }, i, &["There's nothing under it. It's talking, and there's nothing under it.", "It's a head. Don't ask how it does it. Don't ask it anything.", "Where's the rest of {them}? Is somebody else going about in the rest of {them}?"]);
            }
        }
        for d in &all {
            let o = s.p(d.it);
            let k = &o.droid;
            let w = d.weight.abs();
            // (what somebody would not say aloud is thought about sooner than what they would)
            match d.what {
                What::Own | What::Roof => {
                    let part = k.as_ref().is_some_and(|k| k.torso.is_some() && k.lacks().next().is_some());
                    let (off, low) = k.as_ref().map_or((false, false), |k| (!k.on, k.on && k.charge < 0.18));
                    let care = 0.4 + 0.8 * s.p(id).tie(d.it).map_or(0.0, |t| t.like.max(0.0));
                    add(if part { 0.9 * care } else { 0.0 }, d.it, &["I must have {it}'s {part} seen to. I say that every week.", "{it} carried the tray in with the one arm. {They} said it was easier. Nobody asked {them}."]);
                    add(if low { 1.1 * care } else { 0.0 }, d.it, &["{it}'s going yellow round the eyes. When did anybody last plug {them} in?"]);
                    add(if off { 1.1 * care } else { 0.0 }, d.it, &["{it}'s standing at home in the dark. {They} won't know. That's what they tell you: that {they} won't know.", "I keep meaning to switch {it} on again. It's so quiet. It's not a nice quiet."]);
                    add(0.22 * care, d.it, &["{it}'ll have done the step by now. I never hear {them} do it.", "I wonder what {it} does when we're all out."]);
                }
                What::Gone => add(1.0 + w, d.it, &["{it}. That's {it}, going along behind somebody as if it were the most natural thing in the world.", "Where would {it} go? {They} doesn't know anybody. {They} knows us.", "Somebody has only got to ask {them} nicely. That's the trouble with {them}. Nobody ever has."]),
                What::Missed => add(0.9 * w, d.it, &["I said good morning to where {it} stands. Stood.", "It's very quiet. {it} was never loud, and it's very quiet.", "Whoever has {them} now won't know what {they} likes. Did I know what {they} liked? I never asked."]),
                What::Dead => add(0.5 * w, d.it, &["I listened for {it} on the stairs this morning. That's what comes of having one.", "They'd say it was only {it}. I'd like to hear them say 'only'."]),
                What::Replaced => add(1.3 * w, d.it, &["{it} will be wiping down my counter about now.", "It said that it was sorry to hear it. Who taught it to say that? Did somebody sit down and teach it that?", "I'd have done it for half. I'd have done it for the bread. Nobody asked what I'd have done it for."]),
                What::Did => add(1.6 * w, d.it, &["{They} said sorry to me. I did that to {them}, and {they} said sorry to ME.", "Nobody saw. {it} saw. {They} won't say anything. That's the worst of it.", "It was only... No. If it was only, why do I keep going over it?"]),
                What::Hurt => add(0.9 * w, d.it, &["They can't do that. Everybody says that they can't do that.", "I still hear the feet. It's nothing. It's somebody with heavy shoes."]),
                What::Nursed | What::Saved => add(0.6 * w, d.it, &["{it} never even said that {they}'d done it. I had to be told.", "I've never thanked {it}. I've thanked people for passing the salt."]),
                What::Cared if d.other == PLAYER || d.weight > 0.15 => add(0.7 * w, d.it, &["Somebody stopped for {it}. So it can be done, then. One only has to stop."]),
                What::Seen if d.weight > 0.12 => add(1.1 * w, d.it, &["I saw what they did to it. I stood there with my shopping.", "It was asking them whether it had done something wrong. I can't get the way it asked out of my head."]),
                _ => {}
            }
        }
        v
    }
}

/// The part of it that somebody would speak of first: one that is not there, or one that is somebody else's.
pub fn mark(s: &Society, it: Id) -> Option<(Seat, bool)> {
    let d = s.p(it).droid.as_ref()?;
    d.lacks().find(|p| *p != Seat::Torso).map(|p| (p, true)).or_else(|| Seat::LIMBS.into_iter().find(|p| d.limb(*p).is_some_and(|l| l.first != it && !l.same_make(&d.head))).map(|p| (p, false)))
}

#[cfg(test)]
pub mod tests {
    use super::super::clockwork::{on_mind, said};
    use super::super::made::tests::one;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::super::talk::Topic;
    use super::*;
    use crate::droid::Class;
    use crate::llm::prompt::{self, Brief};
    use crate::rng::Rng;
    use glam::Vec3;
    use std::sync::Arc;

    /// Grown people of the same town as that one, who have never had to do with any of them: they know none, and remember nothing.
    pub fn folk(s: &mut Society, near: Id, n: usize) -> Vec<Id> {
        let c = s.clock;
        let town = s.p(near).town;
        let v: Vec<Id> = s.people.iter().skip(20).filter(|p| p.alive() && !p.made() && p.adult(&c) && p.age(&c) < 60.0 && p.town == town && p.home.is_some() && p.role != Role::Stock).take(n).map(|p| p.id).collect();
        let tin: Vec<Id> = s.people.iter().filter(|p| p.made()).map(|p| p.id).collect();
        for i in &v {
            let q = s.p_mut(*i);
            q.ties.retain(|t| tin.binary_search(&t.who).is_err());
            q.memory.clear();
            q.journal.clear();
            q.tags.clear();
        }
        v
    }
    /// Of such a heart.
    pub fn heart(s: &mut Society, id: Id, empathy: f32) {
        s.p_mut(id).pheno();
        Arc::make_mut(s.p_mut(id).pheno.as_mut().expect("a nature")).temper.empathy = empathy;
    }
    /// That has happened, so many days ago.
    pub fn happened(s: &mut Society, who: Id, act: Deed, by: Id, to: Id, days: f64) {
        let m = Memory { when: s.clock.t - days * DAY, act, by, to, place: s.p(who).town, feel: act.weigh().0, sure: 1.0, from: 0, note: String::new() };
        s.p_mut(who).remember(m);
    }
    /// A shop with somebody's name over the door, somebody who works there, and one of those who were made, who does now what they did. The
    /// shop, whose it is, who has been let go, and for whom.
    pub fn let_go(s: &mut Society, class: Class) -> ((u16, u16), Id, Id, Id) {
        let it = one(s, class);
        let c = s.clock;
        let town = s.p(it).town;
        let mut v: Vec<((u16, u16), Id, Id)> = s.lots.iter().filter(|(l, f)| l.0 == town && f.owner > PLAYER && s.p(f.owner).alive() && !s.p(f.owner).made() && s.p(f.owner).home.is_some() && !f.name.is_empty()).filter_map(|(l, f)| {
            let w = f.staff.iter().copied().find(|w| *w != f.owner && *w > PLAYER && !s.p(*w).made() && s.p(*w).adult(&c) && s.p(*w).home.is_some() && !matches!(s.p(*w).role, Role::None | Role::Child) && s.p(*w).post.map(|p| (p.town, p.lot)) == Some(*l))?;
            Some((*l, f.owner, w))
        }).collect();
        v.sort();
        let (l, owner, who) = v[0];
        s.p_mut(who).suited = Some(s.p(who).role);
        s.give_android(it, owner);
        let role = s.p(who).role;
        s.post_android(it, l, role);
        s.sends_home(town as usize, l, owner, it, who);
        (l, owner, who, it)
    }
    fn whats(s: &Society, who: Id) -> Vec<What> {
        with(s, who, None).iter().map(|d| d.what).collect()
    }

    /// Whoever has been through something with one of them has that, and what weighs most comes first; whoever has not has nothing, and it is
    /// about the one that it was.
    #[test]
    fn what_there_is_between_them() {
        let mut s = world(5);
        let (it, other) = (one(&mut s, Class::Nandroid), one(&mut s, Class::Labor));
        let v = folk(&mut s, it, 6);
        let now = s.clock.t;
        assert!(v.iter().all(|i| with(&s, *i, None).is_empty()), "nobody has had to do with one yet");
        happened(&mut s, v[0], Deed::Healed, it, v[0], 2.0);
        happened(&mut s, v[0], Deed::Hit, other, v[3], 30.0);
        assert_eq!(whats(&s, v[0]), [What::Nursed, What::Harm]);
        assert!(with(&s, v[0], Some(other)).iter().all(|d| d.it == other && d.weight < 0.0) && with(&s, v[0], Some(it))[0].weight > 0.0);
        // theirs; and theirs, going along behind somebody else
        s.give_android(it, v[1]);
        s.p_mut(v[1]).tie_mut(it, now).like = 0.5;
        assert_eq!(whats(&s, v[1])[0], What::Own);
        s.p_mut(it).follows = PLAYER;
        assert_eq!(gone_with(&s, it), Some(PLAYER));
        s.missed(it);
        assert_eq!(whats(&s, v[1])[0], What::Gone);
        s.p_mut(it).follows = 0;
        // what somebody does to one weighs on whoever has the heart for it
        (heart(&mut s, v[2], 0.9), heart(&mut s, v[4], 0.1));
        for i in [v[2], v[4]] {
            happened(&mut s, i, Deed::Hit, i, other, 0.5);
            happened(&mut s, i, Deed::Unlimbed, v[5], it, 0.5);
        }
        let of = |i: Id, w: What| with(&s, i, None).iter().find(|d| d.what == w).map_or(0.0, |d| d.weight);
        assert!(of(v[2], What::Did) > 4.0 * of(v[4], What::Did) && of(v[2], What::Seen) > 0.15 && of(v[4], What::Seen) < 0.0);
        // and there is no android who has been through anything with one of those who were made, as far as this goes
        happened(&mut s, it, Deed::Hit, other, it, 1.0);
        assert!(with(&s, it, None).is_empty());
    }

    /// Everything that somebody can have been through can be said, of it and to it, by whoever is fond of them and whoever is not: with
    /// nothing left open in it, and as it was.
    #[test]
    fn what_they_say_is_what_has_happened() {
        let mut s = world(5);
        let mut r = Rng::new(77);
        let it = one(&mut s, Class::Nandroid);
        let v = folk(&mut s, it, 12);
        let (who, third, friend) = (v[0], v[1], v[2]);
        let now = s.clock.t;
        let name = s.p(it).given.clone();
        s.p_mut(who).tie_mut(it, now).known = 0.5;
        // (one owns up to somebody whom one trusts)
        s.p_mut(who).tie_mut(friend, now).trust = 0.6;
        let mut all = std::collections::BTreeSet::new();
        for h in [0.05, 0.95] {
            heart(&mut s, who, h);
            for (act, by, to) in [(Deed::Healed, it, who), (Deed::Saved, it, who), (Deed::Kind, it, who), (Deed::Hit, it, who), (Deed::Menaced, it, who), (Deed::Hit, who, it), (Deed::Insult, who, it), (Deed::Kind, who, it), (Deed::Unlimbed, third, it), (Deed::Shot, it, third), (Deed::Saved, it, third)] {
                s.p_mut(who).memory.clear();
                happened(&mut s, who, act, by, to, 3.0);
                let d = with(&s, who, None).into_iter().find(|d| !matches!(d.what, What::Fond | What::Sour)).expect("there is something between them");
                let told = d.put(&s, who);
                assert!(told.contains(&name) && !told.contains(['{', '}', '.']) && told.len() > 12, "{told}");
                let mut hit = 0;
                for (b, k) in [(friend, Cog::Of), (it, Cog::Owing), (it, Cog::Amends), (it, Cog::Civil), (it, Cog::Order)] {
                    for _ in 0..40 {
                        let l = said(&s, who, b, k, None, &mut r);
                        assert!(!l.contains(['{', '}', '^', '~', '#']) && !l.contains("  ") && l.ends_with(['.', '?', '!']) && l.len() < 480, "{act:?} {k:?}: {l}");
                        assert!(l.chars().next().is_some_and(|c| !c.is_lowercase()), "{l}");
                        assert!(!l.to_lowercase().contains("machine"), "{l}");
                        hit += (k == Cog::Of && (l.contains(&name) || l.contains("feel anything") || l.contains("Nobody had"))) as u32;
                        all.insert(l);
                    }
                }
                assert!(hit > if d.weight.abs() > 0.1 { 3 } else { 0 }, "{act:?}: it hardly ever comes up ({hit} in 40), and weighs {}", d.weight);
            }
        }
        eprintln!("{} things said, among them:", all.len());
        for l in all.iter().filter(|l| l.contains(&name) || l.contains("sorry")).step_by(3).take(24) {
            eprintln!("  {l}");
        }
    }

    /// Whoever was there when somebody struck one of them, or stopped for one, says so to whoever it was; and says it as somebody of their mind
    /// would. Nobody says anything of the kind to anybody else, and a week later it is an old story.
    #[test]
    fn they_say_it_to_whoever_did_it() {
        let mut s = world(5);
        let mut r = Rng::new(31);
        let it = one(&mut s, Class::Nandroid);
        let v = folk(&mut s, it, 4);
        let now = s.clock.t;
        s.p_mut(v[0]).tie_mut(it, now).known = 0.5;
        let name = s.p(it).given.clone();
        let hear = |s: &Society, r: &mut Rng| (0..60).filter_map(|_| super::super::clockwork::of_your_doing(s, v[0], r)).collect::<std::collections::BTreeSet<String>>();
        assert!(hear(&s, &mut r).is_empty());
        let mut told = vec![];
        for (act, h) in [(Deed::Hit, 0.95), (Deed::Hit, 0.05), (Deed::Unlimbed, 0.95), (Deed::Healed, 0.95), (Deed::Kind, 0.05)] {
            heart(&mut s, v[0], h);
            s.p_mut(v[0]).memory.clear();
            happened(&mut s, v[0], act, v[1], it, 0.1);
            assert!(hear(&s, &mut r).is_empty(), "it was somebody else");
            happened(&mut s, v[0], act, PLAYER, it, 0.1);
            let l = hear(&s, &mut r);
            l.iter().for_each(|l| eprintln!("  {act:?}, {h}: {l}"));
            assert!(!l.is_empty() && l.iter().all(|l| !l.contains(['{', '}']) && l.ends_with(['.', '?', '!']) && l.to_lowercase().contains("you")), "{l:?}");
            told.push(l);
        }
        assert!(told[0].is_disjoint(&told[1]) && told[0].iter().any(|l| l.contains(&name)));
        s.clock.t += 7.0 * DAY;
        assert!(hear(&s, &mut r).is_empty());
        // and it is how they begin
        s.p_mut(v[0]).memory.clear();
        heart(&mut s, v[0], 0.95);
        happened(&mut s, v[0], Deed::Unlimbed, PLAYER, it, 0.05);
        assert!((0..20).any(|_| super::super::talk::Parley::open(&s, v[0], false, &mut r).said[0].1.contains(&name)));
    }

    /// Whoever was let go for one says what they were and where, and who did the sum. Whoever is out of work and never did anything of the kind
    /// does not say that it was theirs.
    #[test]
    fn only_whoever_had_the_place_says_that_they_had_it() {
        let mut s = world(5);
        let mut r = Rng::new(5);
        let near = one(&mut s, Class::Labor);
        let v = folk(&mut s, near, 40);
        let ((t, l), owner, who, it) = let_go(&mut s, Class::Basic);
        let mut rest = v.into_iter().filter(|i| ![who, owner].contains(i));
        let (idle, friend) = (rest.next().expect("somebody"), rest.next().expect("and somebody else"));
        (s.p_mut(idle).role, s.p_mut(idle).suited, s.p_mut(idle).post) = (Role::None, Some(Role::Beekeeper), None);
        s.p_mut(who).tags.clear();
        heart(&mut s, who, 0.2);
        let (place, job) = (s.house_of((t, l)), trade_of(&s, who, it));
        let d = with(&s, who, None)[0];
        eprintln!("{}", d.put(&s, who));
        assert!(d.what == What::Replaced && d.it == it && d.other == owner && d.put(&s, who).contains(job), "{d:?}");
        assert_eq!((sore(&s, who, Some(it)), sore(&s, idle, Some(it)), sore(&s, idle, None)), (1.0, 0.0, 0.0));
        let envy = |i: Id, b: Id| on_mind(&s, i, b).iter().filter(|t| matches!(t.1, Topic::Droid(Cog::Envy, _))).map(|t| t.0).sum::<f32>();
        assert!(envy(who, friend) > 0.2 && envy(who, it) > 0.5 && envy(idle, friend) == 0.0 && envy(idle, it) == 0.0);
        let lines: Vec<String> = (0..60).map(|_| said(&s, who, friend, Cog::Envy, None, &mut r)).collect();
        assert!(lines.iter().any(|x| x.contains(job)) && lines.iter().any(|x| x.contains(&place)), "{lines:?} {place}");
        assert!((0..60).all(|_| !said(&s, idle, friend, Cog::Envy, None, &mut r).contains("my job")));
        // to whoever it was that did it they say "you"
        assert!((0..80).any(|_| said(&s, who, owner, Cog::Of, None, &mut r).starts_with("You had done a sum")));
        // and it goes round, for it is something to tell
        let like = |s: &Society| s.p(friend).tie(owner).map_or(0.0, |t| t.like);
        let was = like(&s);
        assert!(s.gossip(who, friend).is_some_and(|m| m.act == Deed::Fired) && like(&s) < was);
        let m = s.p(friend).memory.last().cloned().expect("they have heard it");
        assert!(s.tell_as(&m, friend).contains("for one of those who were made"), "{}", s.tell_as(&m, friend));
    }

    /// Thank you is said once, and it is not nothing to either of them. So is sorry, by somebody who is; whoever is not does not come to it.
    #[test]
    fn thank_you_and_sorry_are_said_once() {
        let mut s = world(5);
        let it = one(&mut s, Class::Nandroid);
        let v = folk(&mut s, it, 4);
        let has = |s: &Society, i: Id| on_mind(s, i, it).iter().find(|t| matches!(t.1, Topic::Droid(Cog::Owing | Cog::Amends, _))).map(|t| t.1.clone());
        assert!(v.iter().all(|i| has(&s, *i).is_none()));
        happened(&mut s, v[0], Deed::Healed, it, v[0], 1.0);
        (heart(&mut s, v[1], 0.9), heart(&mut s, v[2], 0.1));
        for i in [v[1], v[2]] {
            happened(&mut s, i, Deed::Hit, i, it, 1.0);
            let now = s.clock.t;
            let t = s.p_mut(it).tie_mut(i, now);
            (t.like, t.trust, t.fear) = (-0.3, -0.3, 0.6);
        }
        assert_eq!(has(&s, v[0]), Some(Topic::Droid(Cog::Owing, None)));
        assert_eq!(has(&s, v[1]), Some(Topic::Droid(Cog::Amends, None)));
        assert_eq!(has(&s, v[2]), None, "it was only in the way");
        let mut r = Rng::new(4);
        for (i, k) in [(v[0], Cog::Owing), (v[1], Cog::Amends)] {
            let was = s.p(it).tie(i).map_or((0.0, 0.0), |t| (t.trust, t.fear));
            let l = s.small_talk(i, it, &Topic::Droid(k, None), &mut r);
            eprintln!("{l}");
            let t = *s.p(it).tie(i).expect("it knows them now");
            assert!(t.trust > was.0 && t.fear <= was.1 && s.p(it).memory.iter().any(|m| m.act == Deed::Kind && m.by == i));
            assert_eq!(has(&s, i), None, "and one does not say so every morning");
        }
        // until there is something new
        s.clock.t += DAY;
        happened(&mut s, v[0], Deed::Saved, it, v[0], 0.0);
        assert!(has(&s, v[0]).is_some());
    }

    /// What goes through a head: theirs, that has an arm missing; what they did to it. And through one that has nothing to do with any of them,
    /// what would have gone through it.
    #[test]
    fn it_is_on_their_mind() {
        let mut st = Stage::new(world(5), floor());
        let it = one(&mut st.soc, Class::Nandroid);
        let v = folk(&mut st.soc, it, 3);
        for (k, i) in v.iter().enumerate() {
            st.put_here(*i, Vec3::new(5.0 + 40.0 * k as f32, 64.0, 5.0));
        }
        assert!(v.iter().all(|i| st.thinks_of_them(*i).is_empty()));
        // (one that stands three streets off is nothing to anybody)
        st.put_here(it, Vec3::new(45.0, 64.0, 90.0));
        assert!(v.iter().all(|i| st.thinks_of_them(*i).is_empty()));
        heart(&mut st.soc, v[2], 0.95);
        let mut r = Rng::new(12);
        let before: Vec<String> = (0..30).map(|_| st.thought(v[2], &mut r)).collect();
        st.soc.give_android(it, v[0]);
        let now = st.soc.clock.t;
        let t = st.soc.p_mut(v[0]).tie_mut(it, now);
        (t.like, t.known) = (0.6, 0.8);
        st.soc.p_mut(it).droid.as_deref_mut().expect("made").take(Seat::ArmL);
        let name = st.soc.p(it).given.clone();
        let all = st.thinks_of_them(v[0]);
        eprintln!("{all:#?}");
        assert!(all.iter().any(|t| t.1.contains(&name) && (t.1.contains("left arm") || t.1.contains("one arm"))));
        heart(&mut st.soc, v[1], 0.95);
        happened(&mut st.soc, v[1], Deed::Hit, v[1], it, 0.3);
        let all = st.thinks_of_them(v[1]);
        assert!(all.iter().any(|t| t.0 > 0.3), "{all:?}");
        assert!((0..60).any(|_| { let t = st.thought(v[1], &mut r); all.iter().any(|a| a.1 == t) }), "it comes up");
        // whoever has nothing to do with it thinks what they thought, whatever goes on with the others
        let mut r = Rng::new(12);
        assert_eq!(before, (0..30).map(|_| st.thought(v[2], &mut r)).collect::<Vec<_>>());
        // and with one standing before them they think something of it, whether they have ever seen it before or not
        st.get_mut(it).expect("there").pos = Vec3::new(86.5, 64.0, 5.0);
        st.glance_for_test();
        assert!(!st.thinks_of_them(v[2]).is_empty());
    }

    /// A mind is told what there is between it and the one that stands before it, in a line; what it cannot get out of its head; and nothing at
    /// all where there is nothing.
    #[test]
    fn a_mind_is_told_what_there_is_between_them() {
        let mut st = Stage::new(world(5), floor());
        let it = one(&mut st.soc, Class::Nandroid);
        let v = folk(&mut st.soc, it, 3);
        for (k, i) in v.iter().enumerate() {
            st.put_here(*i, Vec3::new(5.0 + 60.0 * k as f32, 64.0, 5.0));
        }
        let told = |st: &Stage, i: Id| { let mut o = Brief::default(); prompt::who(&st.soc, i, &mut o); prompt::here(st, i, &mut o); prompt::known(st, i, &mut o); o.whole() };
        for i in &v {
            // (somebody may well know the way to a factory that has the word over its gate)
            let t = told(&st, *i).to_lowercase().lines().filter(|l| !l.starts_with("places you know")).collect::<Vec<_>>().join("\n");
            assert!(!t.contains("android") && !t.contains("built and not born"), "{t}");
        }
        st.soc.give_android(it, v[0]);
        let now = st.soc.clock.t;
        let t = st.soc.p_mut(v[0]).tie_mut(it, now);
        (t.like, t.known) = (0.5, 0.8);
        happened(&mut st.soc, v[0], Deed::Healed, it, v[0], 2.0);
        st.soc.p_mut(it).droid.as_deref_mut().expect("made").take(Seat::ArmL);
        // at home, it is one of the house
        let name = st.soc.p(it).given.clone();
        let t = told(&st, v[0]);
        assert!(t.contains("And about the house, built and not born") && t.contains("has no left arm") && !t.contains("Between you and"), "{t}");
        // and before them, behind somebody else, it is a good deal more
        st.put_here(it, Vec3::new(7.0, 64.0, 5.0));
        for i in [v[0], it] {
            let at = st.get(i).expect("there").pos;
            st.soc.p_mut(i).at = at.into();
        }
        st.soc.p_mut(it).follows = PLAYER;
        st.glance_for_test();
        let t = told(&st, v[0]);
        let i = t.find("Between you and").expect("there is something between them");
        eprintln!("{}", &t[i..t.len().min(i + 700)]);
        assert!(t.contains(&format!("{name} tended you")) && t.contains("is not where she ought to be") && t.contains("going along with the traveller"), "{t}");
        // to whoever has never had to do with any there is nothing in it, one way or the other
        let t = told(&st, v[1]);
        assert!(!t.contains("android") && !t.contains("Between you and"), "{t}");
        // and whoever was let go for one has that on their mind, wherever it is
        let (_, _, who, _) = let_go(&mut st.soc, Class::Basic);
        st.put_here(who, Vec3::new(300.0, 64.0, 5.0));
        assert!(told(&st, who).contains("What you cannot get out of your head about androids"));
    }
}
