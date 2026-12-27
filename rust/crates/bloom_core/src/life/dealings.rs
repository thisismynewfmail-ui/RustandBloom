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
    /// there is nobody in it any more
    Dead,
    /// it has the bench next to theirs
    Beside,
    /// what they have done to one, and what they have done for one
    Did, Helped,
    /// what has been done to one, that they have seen or been told of; and what one of them has done, the bad of it and the good
    Seen, Harm, Good,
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
        if t.known > 0.3 && o.born < q.born + young && (d.owner != 0 && (d.owner == q.mother || d.owner == q.father) || roof && q.age(&s.clock) < 18.0) {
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
    let mut told: Vec<(What, Id)> = vec![];
    v.retain(|d| { let k = (d.what, d.it); !told.contains(&k) && { told.push(k); true } });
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
            What::Beside => format!("you work beside {n} at {}", place_of(s, self.it)),
            What::Did => format!("you {} {n}, {ago}, and it has not been spoken of", did(self.act)),
            What::Helped => format!("you {} {n}, {ago}", if self.act == Deed::Healed { "put right what was the matter with" } else { did(self.act) }),
            What::Seen => format!("{} {} {n}, {ago} ({saw})", person(self.other), did(self.act)),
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
            let head = d.is_some_and(|d| d.torso.is_none());
            if small {
                add(0.5 + 0.4 * warm.max(0.0), i, &["If I stand still for as long as {it} does, I'll win.", "I wonder whether {they} knows that I can see {them}.", "{They} hasn't blinked. I'm going to count."]);
            } else {
                add((uneasy - 0.35) * 2.6, i, if on { &["Don't look at it. It'll look back. It's looking back.", "It hasn't moved. It hasn't moved the whole time. Why hasn't it moved?", "What does it do with its face when I turn round?"] } else { &["It's off. It's only off. Things that are off don't listen.", "Somebody ought to shut its eyes."] });
                add((warm - 0.12) * 1.5, i, if on { &["Does anybody ever ask {them} anything, except to do something?", "{They} looked round when I sighed. Nobody else did.", "I ought to say something to {them}. What does one say?"] } else { &["Did they tell {them} first? One would like to think that they'd told {them} first.", "It isn't sleep. Somebody told me that, and I wish that they hadn't."] });
                add((-warm - 0.08) * 1.4, i, &["Why do they give them faces?", "That's a year's wages, standing there with its mouth shut.", "If it stopped, would anybody say 'she's stopped', or 'it's broken'? It's broken."]);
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
                What::Dead => add(0.5 * w, d.it, &["I listened for {it} on the stairs this morning. That's what comes of having one.", "They'd say it was only {it}. I'd like to hear them say 'only'."]),
                What::Replaced => add(1.3 * w, d.it, &["{it} will be wiping down my counter about now.", "It said that it was sorry to hear it. Who taught it to say that? Did somebody sit down and teach it that?", "I'd have done it for half. I'd have done it for the bread. Nobody asked what I'd have done it for."]),
                What::Did => add(1.6 * w, d.it, &["{They} said sorry to me. I did that to {them}, and {they} said sorry to ME.", "Nobody saw. {it} saw. {They} won't say anything. That's the worst of it.", "It was only... No. If it was only, why do I keep going over it?"]),
                What::Hurt => add(0.9 * w, d.it, &["They can't do that. Everybody says that they can't do that.", "I still hear the feet. It's nothing. It's somebody with heavy shoes."]),
                What::Nursed | What::Saved => add(0.6 * w, d.it, &["{it} never even said that {they}'d done it. I had to be told.", "I've never thanked {it}. I've thanked people for passing the salt."]),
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
