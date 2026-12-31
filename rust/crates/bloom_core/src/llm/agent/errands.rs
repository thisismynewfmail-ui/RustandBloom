//! Carrying out what has been planned.
//!
//! The mind lays a plan, and goes on to other things; the body carries it out, step by step, whether anybody is looking or not. A step is put
//! among what they mean to do (`Person::plan`), where it is taken up like any other errand, by the same rules: the body comes first, nobody pays
//! calls in the middle of the night, and a shop that is shut is shut. What the body can do by itself is done when it is done. For everything else
//! the feet go first, and the mind is only asked when they stand before whoever it is about ([`Stand::There`]): *first go there, then think*. So a
//! day with six things in it costs six questions, and not one for every corner of the street; and each is asked where it can be answered, with
//! the person before them and the thing in their hand.
//!
//! Whatever comes of a step is told to them; and when it came to nothing, why, as far as anybody can see. What came of the whole of it goes into
//! what they remember, into the way they feel, into what they do more readily another time (`Person::habit`), and into what others think of their
//! word.

use super::aims::{Kind, Stand, State, Step, Whence};
use super::ground;
use super::heed::short;
use super::past::{Episode, Sort};
use super::{Beat, Kind as Felt};
use crate::life::live::{Bound, Live, Pace, Step as Move};
use crate::life::mind::Goal;
use crate::life::person::{Id, *};
use crate::life::stage::Stage;
use crate::time::{DAY, HOUR};
use glam::Vec3;

/// What they are about, of all they have planned.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub aim: u32,
    pub step: usize,
    /// by these words the errand is known for the one that belongs to it
    pub mark: String,
    pub since: f64,
    /// it has been set out on; they have got there; and how often the mind has been asked about it since
    pub got: bool,
    pub there: bool,
    pub asked: u8,
    pub moved: u8,
    /// what has been said about it there, if it was a matter of talking to somebody
    pub heard: String,
}

/// So often the mind is asked about one step.
pub(super) const ASKED: u8 = 3;

/// Errands one leaves off for something one has planned.
fn idle(g: Goal) -> bool {
    matches!(g, Goal::Stroll | Goal::Rest | Goal::Chat | Goal::Fun | Goal::Read | Goal::Shop | Goal::Visit | Goal::Drinkup | Goal::Solitude | Goal::Play | Goal::Busk | Goal::Revel | Goal::Worship | Goal::Beg | Goal::Forage | Goal::Drink)
}

impl Stage {
    /// See to what each of them is about.
    pub(super) fn go_about_it(&mut self) {
        let v: Vec<Id> = self.brain.agents.all.values().filter(|a| a.conf.on && a.mind.ended.is_none()).map(|a| a.id).collect();
        for id in v {
            self.lean_on_them(id);
            if self.brain.agents.get(id).is_some_and(|a| a.now.run.is_some()) {
                self.follow_it(id);
            } else {
                self.take_up_a_step(id);
            }
        }
    }
    /// Can they do anything at all just now but put up with it?
    pub(super) fn at_liberty(&self, id: Id) -> bool {
        let q = self.soc.p(id);
        q.alive() && q.body.conscious() && q.droid.as_ref().is_none_or(|d| d.on && d.boot <= 0.0) && q.plight.as_ref().is_none_or(|p| p.sure < 0.35) && self.get(id).is_none_or(|a| !a.react.urgent() && a.bound == Bound::Free && !a.busy_with_you && !a.posed)
    }
    pub(super) fn asleep(&self, id: Id) -> bool {
        self.soc.errands[id as usize].as_ref().is_some_and(|e| e.goal == Goal::Sleep && match self.get(id) { Some(a) => a.arrived, None => self.soc.clock.t >= e.arrive })
    }
    /// Do those two stand near one another? In sight, as anybody can see; out of it, if they are in the same house, or as good as.
    pub(super) fn together(&self, a: Id, b: Id, r: f32) -> bool {
        let at = |i: Id| if i == PLAYER { self.you.here.then_some(self.you.pos) } else { self.get(i).map(|l| l.pos) };
        match (at(a), at(b)) {
            (Some(x), Some(y)) => (x - y).length() < r,
            (None, None) if a != PLAYER && b != PLAYER => {
                let s = &self.soc;
                let there = |i: Id| s.errands[i as usize].as_ref().filter(|e| e.arrive <= s.clock.t).and_then(|e| e.lot);
                there(a).is_some() && there(a) == there(b) || { let (x, y) = (s.whereabouts(a), s.whereabouts(b)); (x[0] - y[0]).hypot(x[2] - y[2]) < r }
            }
            _ => false,
        }
    }

    // ------------------------------------------------------------- which one next

    fn take_up_a_step(&mut self, id: Id) {
        if !self.at_liberty(id) || self.brain.agents.get(id).is_none_or(|a| a.now.talk.is_some()) {
            return;
        }
        let now = self.soc.clock.t;
        let hour = self.soc.clock.hour();
        let bed = self.asleep(id);
        let e = self.soc.errands[id as usize].clone();
        let shift = e.as_ref().is_some_and(|e| matches!(e.goal, Goal::Work | Goal::Guard | Goal::Learn) && now < e.until);
        let post = self.soc.p(id).post.map(|p| (p.town, p.lot));
        let Some(a) = self.brain.agents.get(id) else { return };
        // ---- the most wanted first; and what has an hour, when that has come, before what has none
        let mut v: Vec<(bool, f32, u32, usize, Step)> = a.mind.wants.open().into_iter().filter_map(|x| { let k = x.at()?; let s = &x.steps[k]; s.due(now).then(|| (s.hour < 0.0, -x.weight, x.id, k, s.clone())) }).collect();
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        for (_, w, aim, k, s) in v {
            let timed = s.hour >= 0.0;
            if bed && !timed {
                continue;
            }
            if s.kind == Kind::Wait {
                self.lets_it_go_by(id, aim, k, &s);
                continue;
            }
            // (whoever it is about is not anywhere just now)
            if s.who == PLAYER && !self.you.here || s.who != 0 && s.who != PLAYER && !self.soc.p(s.who).alive() && s.kind == Kind::Mind && !s.text.to_lowercase().contains("grave") {
                if s.who != PLAYER {
                    let n = short(&self.soc, id, s.who);
                    self.step_over(id, aim, k, Stand::Failed, &format!("{n} is dead."));
                }
                continue;
            }
            let near = s.who != 0 && self.together(id, s.who, 6.0);
            let here = s.lot.is_some() && s.who == 0 && self.lot_of(id) == s.lot;
            // ---- it can be done where they are
            if s.kind == Kind::Mind && (near || here || s.who == 0 && s.lot.is_none() && s.goal.is_none()) {
                self.sets_about(id, Run { aim, step: k, mark: mark(&s.text), since: now, got: true, there: true, ..Default::default() }, Stand::There);
                return;
            }
            // ---- or they have to go there
            if !timed && !(6.5..21.8).contains(&hour) {
                continue;
            }
            if shift && !timed && s.lot != post && -w < 0.8 {
                continue;
            }
            let goal = s.goal.filter(|_| s.kind == Kind::Body).unwrap_or_else(|| ground::way_there(&self.soc, &s));
            let m = mark(&s.text);
            self.soc.p_mut(id).plan.retain(|p| p.why != m);
            self.soc.p_mut(id).plan.insert(0, Intent { goal, lot: s.lot, who: s.who, hour: if timed { s.hour } else { -1.0 }, why: m.clone(), task: 0, at: None, from: 0.0 });
            self.sets_about(id, Run { aim, step: k, mark: m, since: now, ..Default::default() }, Stand::Todo);
            // (one gets up for it, unless one is about something that is not left off for that)
            let free = e.as_ref().is_none_or(|e| idle(e.goal) || now >= e.until) || timed || -w >= 0.8;
            if free && self.get(id).is_none_or(|l| l.react.is_none() && l.chat.is_none()) {
                self.set_out(id);
            }
            return;
        }
    }
    fn sets_about(&mut self, id: Id, r: Run, how: Stand) {
        let now = self.soc.clock.t;
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        if let Some(s) = a.mind.wants.aim_mut(r.aim).and_then(|x| x.steps.get_mut(r.step)) {
            s.stand = how;
            s.since = now;
        }
        a.now.run = Some(r);
    }
    /// They have meant to let time go by. Is it over?
    fn lets_it_go_by(&mut self, id: Id, aim: u32, k: usize, s: &Step) {
        let now = self.soc.clock.t;
        if s.since <= 0.0 || s.since > now {
            if let Some(s) = self.brain.agents.get_mut(id).and_then(|a| a.mind.wants.aim_mut(aim)).and_then(|x| x.steps.get_mut(k)) {
                s.since = now;
                s.stand = Stand::Todo;
            }
            return;
        }
        let word = self.brain.agents.get(id).and_then(|a| a.mind.lately.iter().rev().find(|b| b.kind == Felt::Heard && b.t > s.since && s.who != 0 && b.who == s.who).map(|b: &Beat| b.text.clone()));
        if let Some(w) = word {
            self.step_over(id, aim, k, Stand::Done, &w);
        } else if now >= s.till {
            self.step_over(id, aim, k, Stand::Done, if s.who != 0 { "You have waited, and heard nothing." } else { "You have waited long enough." });
        }
    }

    // ------------------------------------------------------------- how it goes

    fn follow_it(&mut self, id: Id) {
        let now = self.soc.clock.t;
        let Some((mut r, s)) = self.brain.agents.get(id).and_then(|a| { let r = a.now.run.clone()?; let s = a.mind.wants.aim(r.aim).filter(|x| x.open()).and_then(|x| x.steps.get(r.step)).cloned(); Some((r, s)) }) else { return };
        let Some(s) = s.filter(|s| !s.stand.over()) else {
            self.withdraw(id, &r.mark);
            if let Some(a) = self.brain.agents.get_mut(id) { a.now.run = None; }
            return;
        };
        if s.stand == Stand::There {
            // (it is with the mind now. But nobody stands before a door for ever; and what has been said three times has been said)
            let idle = self.brain.agents.get(id).is_some_and(|a| a.now.asked.is_none() && a.now.talk.is_none());
            if r.asked >= ASKED && idle {
                let said = !r.heard.is_empty();
                self.step_over(id, r.aim, r.step, if said { Stand::Done } else { Stand::Failed }, if said { "You have talked it over." } else { "Nothing came of it." });
            } else if now - r.since > 5.0 * HOUR {
                self.step_over(id, r.aim, r.step, Stand::Failed, "Nothing came of it.");
            }
            return;
        }
        let e = self.soc.errands[id as usize].clone();
        let mine = e.as_ref().is_some_and(|e| e.why == r.mark);
        let waiting = self.soc.p(id).plan.iter().any(|p| p.why == r.mark);
        if mine && !r.got {
            r.got = true;
            r.since = now;
            if let Some(s) = self.brain.agents.get_mut(id).and_then(|a| a.mind.wants.aim_mut(r.aim)).and_then(|x| x.steps.get_mut(r.step)) { s.stand = Stand::Going; }
        }
        if r.got && mine {
            let e = e.expect("it is theirs");
            let there = match self.get(id) { Some(a) => a.arrived || s.who != 0 && self.together(id, s.who, 3.2) || !a.plan.iter().any(|p| matches!(p, Move::Go { .. } | Move::Near { .. })), None => now >= e.arrive };
            if there && !r.there {
                if s.kind == Kind::Body {
                    r.there = true;
                } else if s.who != 0 && !self.together(id, s.who, 6.5) {
                    // ---- they have gone there, and whoever it is has gone somewhere else
                    r.moved += 1;
                    if r.moved > 2 {
                        let n = short(&self.soc, id, s.who);
                        self.put_run(id, r.clone());
                        self.step_over(id, r.aim, r.step, Stand::Failed, &format!("You went, and {n} was not there."));
                        return;
                    }
                    self.goes_looking_for(id, s.who, &r.mark);
                } else {
                    r.there = true;
                    if let Some(x) = self.brain.agents.get_mut(id).and_then(|a| a.mind.wants.aim_mut(r.aim)).and_then(|x| x.steps.get_mut(r.step)) { (x.stand, x.since) = (Stand::There, now); }
                    r.since = now;
                }
            }
            self.put_run(id, r);
            return;
        }
        if r.got {
            // ---- it is over, one way or the other
            if r.there && s.kind == Kind::Body {
                self.put_run(id, r.clone());
                self.step_over(id, r.aim, r.step, Stand::Done, "");
                return;
            }
            let tries = self.brain.agents.get_mut(id).and_then(|a| a.mind.wants.aim_mut(r.aim)).and_then(|x| x.steps.get_mut(r.step)).map_or(9, |s| { s.tries += 1; s.stand = Stand::Todo; s.tries });
            if tries > 2 {
                self.put_run(id, r.clone());
                self.step_over(id, r.aim, r.step, Stand::Failed, "Something came between, every time.");
            } else if let Some(a) = self.brain.agents.get_mut(id) {
                a.now.run = None;
            }
            return;
        }
        if !waiting {
            // ---- it was looked at, and there was no way to do it
            let why = self.what_stood_in_the_way(id, &s);
            self.put_run(id, r.clone());
            self.step_over(id, r.aim, r.step, Stand::Failed, &why);
            return;
        }
        // (the body came first, or the night did)
        if now - r.since > 9.0 * HOUR {
            self.put_run(id, r.clone());
            self.step_over(id, r.aim, r.step, Stand::Failed, "You never got round to it.");
            return;
        }
        self.put_run(id, r);
    }
    fn put_run(&mut self, id: Id, r: Run) {
        if let Some(a) = self.brain.agents.get_mut(id) {
            a.now.run = Some(r);
        }
    }
    /// Whoever they wanted has moved on: after them, if one can see where; or to where they are said to be.
    fn goes_looking_for(&mut self, id: Id, who: Id, why: &str) {
        let seen = self.shade(who).map(|s| s.pos);
        let at = seen.unwrap_or_else(|| if who == PLAYER { self.you.pos } else { self.soc.whereabouts(who).into() });
        if let (Some(_), Some(l)) = (seen, self.get_mut(id)) {
            if (l.pos - at).length() < 60.0 {
                l.plan.clear();
                l.plan.push_back(Move::Near { who, gap: 1.3, pace: Pace::Brisk });
                l.plan.push_back(Move::Wait(35.0));
                l.t = 0.0;
                l.arrived = false;
                return;
            }
        }
        self.soc.p_mut(id).plan.insert(0, Intent { goal: Goal::Chat, lot: None, who, hour: -1.0, why: why.to_string(), task: 0, at: None, from: 0.0 });
        self.set_out(id);
    }
    /// Why nothing could be done about a step at all.
    fn what_stood_in_the_way(&self, id: Id, s: &Step) -> String {
        if let Some(d) = ground::doubts(self, id, s).into_iter().next() {
            return d;
        }
        let q = self.soc.p(id);
        match s.goal {
            Some(Goal::Work) => "There was no work for you at that hour.".into(),
            Some(Goal::Sleep) if q.home.is_none() => "You have no bed to go to.".into(),
            Some(g) => format!("There was nowhere to {}.", g.text()),
            None => "There was no way to get to it.".into(),
        }
    }

    // ------------------------------------------------------------- what came of it

    /// A step is over. `came` is what came of it, in a sentence; nothing, for what went as it was meant to.
    pub(super) fn step_over(&mut self, id: Id, aim: u32, k: usize, how: Stand, came: &str) {
        let now = self.soc.clock.t;
        let mark = self.brain.agents.get(id).and_then(|a| a.now.run.as_ref()).filter(|r| r.aim == aim && r.step == k).map(|r| r.mark.clone());
        if let Some(m) = mark {
            self.withdraw(id, &m);
        }
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        if a.now.run.as_ref().is_some_and(|r| r.aim == aim && r.step == k) {
            a.now.run = None;
        }
        let Some(x) = a.mind.wants.aim_mut(aim) else { return };
        let Some(s) = x.steps.get_mut(k).filter(|s| !s.stand.over()) else { return };
        let came = super::super::wire::one_line(came, 200);
        (s.stand, s.came, s.since) = (how, came.clone(), now);
        let text = s.text.trim_end_matches('.').to_string();
        let ok = how == Stand::Done;
        x.note(now, format!("{}: {text}{}", if ok { "done" } else { "not done" }, if came.is_empty() { String::new() } else { format!(". {came}") }));
        x.seen = now;
        if ok {
            // (it goes forward: whatever had to be thought out anew for it weighs less)
            (x.anew, x.asked) = (x.anew.saturating_sub(1), 0);
        }
        let (over, what, day) = (x.at().is_none(), x.what.clone(), x.from == Whence::Day);
        if ok { a.mind.tally.done += 1 } else { a.mind.tally.failed += 1 }
        let line = if ok { format!("That is done: {text}.{}", if came.is_empty() { String::new() } else { format!(" {came}") }) } else { format!("It did not come off: {text}. {came}") };
        a.beat(now, Felt::Did, line.clone(), 0, if ok { 0.25 } else { 0.4 });
        if !ok {
            a.stir(0.85, &if day { line } else { format!("{line} You were after this: {what}.") });
        } else if !over {
            a.stir(0.1, "");
        }
        // (a list for the day is done with when the day has been through it, whatever came of it)
        if over && (ok || day) {
            self.it_came_out(id, aim, if ok { State::Done } else { State::Dropped }, &came);
        }
    }
    /// Something they were after is over: it came off, or they have let it go.
    pub(super) fn it_came_out(&mut self, id: Id, aim: u32, how: State, came: &str) {
        self.lets_go_of_it(id, aim);
        let now = self.soc.clock.t;
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        let Some(x) = a.mind.wants.close(aim, how, came, now) else { return };
        let ok = how == State::Done;
        let who: Vec<Id> = { let mut v: Vec<Id> = x.steps.iter().map(|s| s.who).filter(|w| *w != 0).collect(); v.dedup(); v.truncate(4); v };
        let days = (now - x.since) / DAY;
        let long = if days > 1.5 { format!(" It took {days:.0} days.") } else { String::new() };
        let line = format!("{}: {}.{}{long}", if ok { "You wanted this, and it is done" } else { "You wanted this, and have let it go" }, x.what.trim_end_matches('.'), if came.trim().is_empty() { String::new() } else { format!(" {}", came.trim()) });
        if x.from != Whence::Day {
            a.past.keep(Episode::new(now, Sort::Aim, line.clone(), 0.25 + 0.5 * x.weight, who.clone()));
            a.beat(now, Felt::Did, line, 0, 0.4);
            if x.weight > 0.42 {
                a.now.lessons.push(aim);
            }
            a.stir(0.4, &format!("{}: {}.", if ok { "It is done" } else { "You have let it go" }, x.what));
        }
        if x.from == Whence::Day {
            return;
        }
        // ---- it does something to them: how they feel, and what they do more readily another time
        let q = self.soc.p_mut(id);
        let w = 0.3 + 0.7 * x.weight;
        if ok {
            q.mood.add("joy", 0.22 * w);
            q.mood.add("pride", 0.25 * w);
            q.need.add("purpose", 0.18 * w);
        } else {
            q.mood.add("sadness", 0.12 * w);
        }
        for g in x.steps.iter().filter(|s| s.stand == Stand::Done).filter_map(|s| s.goal) {
            if let Some(h) = q.habit.get_mut(g as usize) {
                *h = (*h + if ok { 0.05 } else { -0.03 } * w).clamp(-1.0, 1.0);
            }
        }
        q.note(now, format!("{}: {}{}", if ok { "I have done what I set out to do" } else { "I have given this up" }, x.what, if came.trim().is_empty() { String::new() } else { format!(". {}", came.trim()) }), 0.25 + 0.45 * x.weight, who);
        // ---- and their word was kept, or it was not
        if let Whence::Word(to) = x.from {
            if let Some(p) = self.brain.agents.get_mut(id).and_then(|a| a.mind.wants.promises.iter_mut().find(|p| p.kept.is_none() && p.by == id && p.to == to && (p.what == x.what || p.what.contains(&x.what) || x.what.contains(&p.what)))) {
                p.kept = Some(ok);
            }
            if to != 0 && self.soc.p(to).alive() {
                let t = self.soc.p_mut(to).tie_mut(id, now);
                (t.trust, t.like) = ((t.trust + if ok { 0.12 } else { -0.16 }).clamp(-1.0, 1.0), (t.like + if ok { 0.05 } else { -0.06 }).clamp(-1.0, 1.0));
                if to != PLAYER {
                    let n = crate::llm::prompt::called(&self.soc, to, id);
                    self.soc.p_mut(to).note(now, format!("{n} {} their word: {}.", if ok { "kept" } else { "did not keep" }, x.what), 0.4, vec![id]);
                }
            }
        }
        self.read_journal(id);
    }
    /// Take back whatever stands among what they mean to do on that account.
    pub(super) fn lets_go_of_it(&mut self, id: Id, aim: u32) {
        let m = self.brain.agents.get(id).and_then(|a| a.now.run.as_ref()).filter(|r| r.aim == aim).map(|r| r.mark.clone());
        if let Some(m) = m {
            self.withdraw(id, &m);
            if let Some(a) = self.brain.agents.get_mut(id) {
                a.now.run = None;
            }
        }
    }
    fn withdraw(&mut self, id: Id, m: &str) {
        self.soc.p_mut(id).plan.retain(|p| p.why != m);
        // (and whoever stood waiting for it to be thought about goes on with their day)
        let now = self.soc.clock.t;
        if let Some(e) = self.soc.errands[id as usize].as_mut().filter(|e| e.why == m) {
            e.until = e.until.min(now + 6.0);
            let at = e.until;
            self.soc.expect(id, at);
        }
        if let Some(l) = self.get_mut(id) {
            if matches!(l.plan.front(), Some(Move::Wait(_))) {
                l.plan.pop_front();
                l.t = 0.0;
            }
        }
    }
    /// The model is taken away, and they go on by themselves: what they were about to do stays with them, as what they mean to do.
    pub(super) fn leave_it_to_them(&mut self, id: Id) {
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        a.now.run = None;
        let mut v: Vec<Intent> = vec![];
        for x in &mut a.mind.wants.aims {
            for s in &mut x.steps {
                if matches!(s.stand, Stand::Going | Stand::There) {
                    s.stand = Stand::Todo;
                }
            }
            if x.open() && v.len() < 3 {
                if let Some(s) = x.at().map(|k| &x.steps[k]).filter(|s| s.kind == Kind::Body || s.kind == Kind::Mind && s.who > PLAYER) {
                    v.push(Intent { goal: s.goal.filter(|_| s.kind == Kind::Body).unwrap_or(Goal::Chat), lot: s.lot, who: s.who, hour: s.hour, why: mark(&s.text), task: 0, at: None, from: s.from });
                }
            }
        }
        let q = self.soc.p_mut(id);
        for i in v {
            if !q.plan.iter().any(|p| p.why == i.why) && q.plan.len() < 6 {
                q.plan.push(i);
            }
        }
        self.soc.ear.bent.remove(&id);
    }

    /// They have a new page before them, in sight, and it is one of their own: up to whoever it is about, and then it is for the mind to say
    /// something, and not for a line out of a table. (Called when somebody has made up their mind what to do next: `Stage::turn_page`.)
    pub(crate) fn on_their_own_way(&mut self, a: &mut Live) {
        if self.brain.agents.is_empty() || !self.brain.agents.on(a.id) {
            return;
        }
        let Some(e) = self.soc.errands[a.id as usize].as_ref() else { return };
        let Some(g) = self.brain.agents.get(a.id) else { return };
        let Some(r) = g.now.run.as_ref().filter(|r| r.mark == e.why) else { return };
        let Some(s) = g.mind.wants.aim(r.aim).and_then(|x| x.steps.get(r.step)) else { return };
        if s.kind != Kind::Mind {
            return;
        }
        let who = s.who;
        a.plan.retain(|p| !matches!(p, Move::Talk { .. } | Move::Mingle { .. } | Move::Order { .. } | Move::Haggle { .. } | Move::Pay { .. } | Move::Ask { .. } | Move::Do { .. }));
        let k = a.plan.iter().rposition(|p| matches!(p, Move::Go { .. } | Move::Face(_))).map_or(a.plan.len(), |i| i + 1);
        a.plan.insert(k, Move::Wait(40.0));
        if who != 0 && self.shade(who).is_some_and(|s| (s.pos - a.pos).length() < 70.0) {
            a.plan.insert(k, Move::Near { who, gap: 1.35, pace: Pace::Walk });
        }
    }
    /// Where they mean to go next, for whoever looks on: the way there if they are on it, and the end of it.
    pub fn way_before(&self, id: Id) -> Vec<Vec3> {
        let Some(a) = self.get(id) else { return vec![] };
        let mut v = vec![a.pos];
        v.extend(a.way.iter().skip(a.wi).map(|w| w.at));
        v.extend(a.far.iter().copied());
        if let Some(g) = a.goal {
            if v.last().is_none_or(|l| (*l - g).length() > 0.5) {
                v.push(g);
            }
        }
        v
    }
}
/// By what words an errand is known.
pub(super) fn mark(t: &str) -> String {
    let t = super::super::wire::one_line(t.trim_end_matches('.'), 110);
    let mut c = t.chars();
    match c.next() { Some(f) if !t.starts_with("I ") && c.clone().next().is_some_and(char::is_lowercase) => f.to_lowercase().collect::<String>() + c.as_str(), _ => t }
}
