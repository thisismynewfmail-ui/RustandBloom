//! Talk, in turns.
//!
//! When somebody with a model for a mind says something to somebody who has none, the other has to say something back, and it has to be *them*
//! who says it: what they are like, what they are about, what they remember, what they think of whoever is asking ([`Stage::voice_of`]). The same
//! model finds the words, but it is told only of them, and nothing of what the first one has in mind. What they agree to is not only said: it is
//! read for what it is (`ground`), and they go and do it, and it is a promise that both of them know of.
//!
//! An exchange ([`Exchange`]) has an end. Somebody says goodbye, or has nothing more to say, or goes; and nobody talks for longer than people do.
//! For as long as it lasts the two of them stand and look at one another (`Live::listens`). Where the two are out of sight, or it goes over a
//! wire, nobody has to stand anywhere, and it goes the same way.

use super::aims::Kind as Step_;
use super::cycle::Ask;
use super::heed::{cap, short};
use super::past::Cue;
use super::{ground, Via};
use crate::life::beast;
use crate::life::live::{Focus, Step as Move};
use crate::life::mind::Goal;
use crate::life::pen::{Page, Paper, Why};
use crate::life::person::{Id, *};
use crate::life::post::Spot;
use crate::life::stage::Stage;
use crate::life::talk;
use crate::llm::prompt::{self, Brief};
use crate::llm::wire::{Turn, Who};
use crate::llm::{clockwork, wire};
use crate::time::{DAY, HOUR};

/// Two people talking to one another, as the one of them has it who has a model for a mind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Exchange {
    pub with: Id,
    /// what was said: by them, or by the other
    pub lines: Vec<(bool, String)>,
    pub since: f64,
    /// real seconds since the last word of it
    pub quiet: f32,
    /// it is the other who has to say something; or it is for them to
    pub theirs: bool,
    /// over a wire
    pub wire: bool,
    /// how it has warmed or cooled between the two
    pub warm: f32,
    /// the last word has been said
    pub over: bool,
}
/// Is that the same thing over again, or as good as?
fn alike(a: &str, b: &str) -> bool {
    let (x, y) = (super::past::roots(a), super::past::roots(b));
    if x.len().min(y.len()) < 3 {
        return a.trim().eq_ignore_ascii_case(b.trim());
    }
    let both = x.iter().filter(|w| y.contains(w)).count();
    both * 10 >= x.len().max(y.len()) * 9
}
/// So many lines, and people have to be getting on.
const MOST: usize = 16;

/// What somebody has said back, taken apart.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Back {
    pub words: String,
    pub warm: f32,
    /// what they have said they will do
    pub will: String,
    pub bye: bool,
}
/// Out of the lines of an answer: the words, and what stands under them.
pub fn back(t: &str, name: &str) -> Back {
    let mut b = Back::default();
    let mut said = vec![];
    for l in t.lines() {
        let l = l.trim().trim_matches('*').trim();
        if l.is_empty() {
            continue;
        }
        let head = l.split([':', '.']).next().unwrap_or("").trim().trim_matches('*').to_lowercase();
        let rest = l.split_once(':').map_or("", |x| x.1).trim().trim_matches('*').trim();
        match head.as_str() {
            "after" => {
                let w = rest.to_lowercase();
                b.warm = if w.contains("warm") || w.contains("closer") || w.contains("better") { 0.05 } else if w.contains("cool") || w.contains("worse") || w.contains("angr") || w.contains("cold") { -0.06 } else { 0.0 };
            }
            "will" | "i will" | "agreed" | "promise" if l.contains(':') => {
                if !matches!(rest.to_lowercase().trim_end_matches('.'), "" | "nothing" | "no" | "none" | "n/a" | "-") {
                    b.will = wire::one_line(rest, 160);
                }
            }
            "bye" | "end" | "goodbye" if rest.is_empty() && l.len() < 12 => b.bye = true,
            _ => said.push(l.to_string()),
        }
    }
    b.words = super::super::brain::clean(&said.join(" "), name);
    b
}

impl Stage {
    /// Somebody who has a model for a mind has said something to somebody. Now the other has the word.
    pub(super) fn has_said_to(&mut self, id: Id, to: Id, words: &str) {
        let now = self.soc.clock.t;
        if to == PLAYER || beast::is_beast(to) || !self.soc.p(to).alive() {
            return;
        }
        let wire = !self.together(id, to, 11.0);
        let other = self.brain.agents.on(to);
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        if a.now.talk.as_ref().is_none_or(|t| t.with != to) {
            a.now.talk = Some(Exchange { with: to, since: now, wire, ..Default::default() });
        }
        let t = a.now.talk.as_mut().expect("just made");
        t.lines.push((true, words.to_string()));
        (t.theirs, t.quiet, t.wire) = (true, 0.0, wire);
        if t.lines.len() >= MOST {
            t.over = true;
        }
        self.stand_and_listen(id, to);
        if other {
            // ---- they have a mind of their own, and it is their turn
            let me = self.brain.agents.get_mut(to).expect("they are on");
            if me.now.talk.as_ref().is_none_or(|t| t.with != id) {
                me.now.talk = Some(Exchange { with: id, since: now, wire, ..Default::default() });
            }
            let t = me.now.talk.as_mut().expect("just made");
            t.lines.push((false, words.to_string()));
            (t.theirs, t.quiet, t.wire) = (false, 0.0, wire);
        }
    }
    /// The two of them turn to one another, and stay for as long as it takes to find the next word.
    fn stand_and_listen(&mut self, a: Id, b: Id) {
        let till = self.time + 26.0;
        for (i, o) in [(a, b), (b, a)] {
            let eye = self.shade(o).map(|s| s.eye);
            let Some(l) = self.get_mut(i).filter(|l| !l.react.urgent()) else { continue };
            l.listens = Some((o, till));
            l.chat = None;
            if !l.anchored {
                l.halt();
            }
            if let Some(at) = eye {
                l.focus = Focus { at, who: o, pull: 1.2, until: till };
            }
        }
    }
    /// Real time goes by. An exchange in which nobody has said anything for long enough is over; and so is one of which half has gone.
    pub(super) fn talk_goes_on(&mut self, dt: f32) {
        for id in self.brain.agents.heeding() {
            let Some(a) = self.brain.agents.get_mut(id) else { continue };
            let Some(t) = &mut a.now.talk else { continue };
            t.quiet += dt;
            let (with, quiet, over, wire, theirs) = (t.with, t.quiet, t.over, t.wire, t.theirs);
            let gone = !self.soc.p(with).alive() || !self.soc.p(with).body.conscious() || !wire && !self.together(id, with, 13.0);
            // (whoever has a slow head to ask waits for it; and whoever has none to ask has said what they had to say)
            let long = if self.brain.awake() { 75.0 } else { 12.0 };
            if gone || over && quiet > 4.0 && !self.brain.voicing(with) || quiet > long {
                self.talk_is_over(id);
            } else if !wire && (!theirs || quiet < 20.0) && self.get(id).is_some_and(|l| l.listens.is_none()) {
                self.stand_and_listen(id, with);
            }
        }
    }
    /// What there is to say about it when it is over: to both of them, and to what they are to one another.
    pub(super) fn talk_is_over(&mut self, id: Id) {
        let Some(t) = self.brain.agents.get_mut(id).and_then(|a| a.now.talk.take()) else { return };
        for i in [id, t.with] {
            if let Some(l) = self.get_mut(i) {
                l.listens = None;
            }
        }
        if let Some(a) = self.brain.agents.get_mut(t.with).filter(|a| a.now.talk.as_ref().is_some_and(|x| x.with == id)) {
            a.now.talk = None;
        }
        let mine = t.lines.iter().filter(|l| l.0).count();
        if t.lines.len() < 2 || mine == 0 || mine == t.lines.len() {
            return;
        }
        let now = self.soc.clock.t;
        for (i, o) in [(id, t.with), (t.with, id)] {
            let k = self.soc.p_mut(i).tie_mut(o, now);
            k.like = (k.like + t.warm).clamp(-1.0, 1.0);
            k.known = (k.known + 0.05).min(1.0);
            k.last = now;
            let q = self.soc.p_mut(i);
            q.need.add("company", 0.08);
        }
        self.soc.talked_with(id, t.with, t.warm);
        // ---- whoever has no such memory of their own keeps the gist of it as anybody does
        if !self.brain.agents.on(t.with) {
            let n = prompt::called(&self.soc, t.with, id);
            let theirs = t.lines.iter().rev().find(|l| l.0).map_or(String::new(), |l| l.1.clone());
            let own = t.lines.iter().rev().find(|l| !l.0).map_or(String::new(), |l| l.1.clone());
            self.soc.p_mut(t.with).note(now, format!("Talked with {n}. They said: \"{}\" I said: \"{}\"", wire::one_line(&theirs, 120), wire::one_line(&own, 120)), 0.3, vec![id]);
        }
        let n = short(&self.soc, id, t.with);
        let place = self.lot_of(id);
        if let Some(a) = self.brain.agents.get_mut(id) {
            let all = t.lines.iter().map(|(me, x)| format!("{}: \"{}\"", if *me { "you" } else { n.as_str() }, wire::one_line(x, 110))).collect::<Vec<_>>();
            // (it may have been what they had come for)
            if let Some(r) = a.now.run.as_mut().filter(|r| r.there) {
                r.heard = cap(&all[all.len().saturating_sub(6)..].join(" "));
            }
            let all = all.join(" ");
            a.past.keep(super::past::Episode::new(now, super::past::Sort::Said, format!("You talked with {n}. {all}"), 0.3 + 0.03 * t.lines.len() as f32, vec![t.with]).at(place));
            // (and then they have something to think about)
            a.stir(0.5, &format!("You have finished talking with {n}."));
        }
    }

    // ------------------------------------------------------------- somebody who has none

    /// What is put to the model so that somebody who has no mind of that sort says something back: them, and nothing but them.
    pub(super) fn voice_of(&mut self, of: Id, to: Id, lines: &[(bool, String)], wire: bool, d: &crate::llm::wire::Dial) -> Vec<Turn> {
        let s = &self.soc;
        let q = s.p(of);
        let last = lines.last().map_or("", |l| l.1.as_str());
        let mut o = self.as_they_are(of, to, last, if wire { "is speaking to you, over the handset" } else { "is speaking to you" });
        let kin = q.adult(&s.clock) && s.p(to).adult(&s.clock);
        let given = short(s, of, to);
        o.say(0, format!("\n\nAnswer {given} as {} would: one or two sentences, only the words that are said aloud. You owe nobody a yes. Then, under it, each on a line of its own, and only if it is so:\nAFTER: warmer, or cooler (how you feel about them now)\nWILL: what you have agreed to do for them, where and when, in one plain line\nBYE (if you have nothing more to say to them){}", q.given, if kin { "" } else { "\nOne of you is a child: nothing unsuitable." }));
        let talk: usize = lines.iter().map(|l| l.1.len() + 24).sum();
        let room = ((d.context.saturating_sub(d.most + 160) as usize) * 7 / 2).min(11_000).saturating_sub(talk).max(1400);
        let mut v = vec![Turn::new(Who::System, o.fit(room))];
        for (theirs, x) in lines.iter().rev().take(10).rev() {
            // (`lines` is theirs who speak to them: what the first one says is what the other hears)
            let role = if *theirs { Who::User } else { Who::Assistant };
            match v.last_mut().filter(|l| l.role == role) { Some(l) => { l.content += "\n"; l.content += x; } None => v.push(Turn::new(role, x.clone())) }
        }
        if v.last().is_some_and(|l| l.role != Who::User) || v.len() < 2 {
            v.push(Turn::new(Who::User, "(They wait for you to say something.)"));
        }
        v
    }
    /// Somebody who has no mind of that sort, as they are: who, where, with what on their mind, and what they are to whoever has turned to them.
    fn as_they_are(&self, of: Id, to: Id, last: &str, how: &str) -> Brief {
        let s = &self.soc;
        let q = s.p(of);
        let mut o = Brief::default();
        prompt::who(s, of, &mut o);
        prompt::here(self, of, &mut o);
        let v = prompt::recall(s, of, &[to], last, 5);
        if !v.is_empty() {
            o.say(3, format!("\n\nWhat you remember:\n- {}", v.join("\n- ")));
        }
        let n = prompt::called(s, of, to);
        o.say(0, format!("\n\n{n} {how}. "));
        o.say(1, match q.tie(to) { Some(t) => format!("To you they are this: {}, {}.", prompt::kin(t.kin), prompt::feeling(t)), None => "You have never seen them before.".into() });
        o.say(1, clockwork::makes_of(s, of, to));
        if let Some(l) = s.leanings(of).first() {
            o.say(2, format!(" What you would really like just now is to {} ({}).", l.0.text(), l.2));
        }
        // (somebody may have asked something of them already, on paper)
        if let Some(x) = s.notices.iter().find(|x| x.by == to && x.taker == of) {
            o.say(1, format!(" You have said that you would do this for them: {}, for {:.0} coins.", x.terms(s), x.pay));
        }
        o.say(0, format!("\n\n{}", prompt::rules(s, of)));
        o
    }
    /// What is put to the model so that somebody who has had a letter from one of them writes back; or does not.
    pub(super) fn letter_to(&mut self, of: Id, to: Id, text: &str, d: &crate::llm::wire::Dial) -> Vec<Turn> {
        let s = &self.soc;
        let q = s.p(of);
        if !q.alive() || !q.body.conscious() || q.role == Role::Stock {
            return vec![];
        }
        let mut o = self.as_they_are(of, to, text, "has written you a letter");
        let kin = q.adult(&s.clock) && s.p(to).adult(&s.clock);
        o.say(0, format!("\n\nWrite back as {} would: two to six sentences, only what stands in the letter, without a heading. You owe nobody a yes. If you would not write back at all, write nothing but NOTHING. Then, under it, each on a line of its own, and only if it is so:\nAFTER: warmer, or cooler (how you feel about them now)\nWILL: what you have agreed to do for them, where and when, in one plain line{}", q.given, if kin { "" } else { "\nOne of you is a child: nothing unsuitable." }));
        let room = ((d.context.saturating_sub(d.most + 160) as usize) * 7 / 2).min(11_000).saturating_sub(text.len() + 60).max(1400);
        vec![Turn::new(Who::System, o.fit(room)), Turn::new(Who::User, format!("(The letter from {}:)\n\n{text}", short(s, of, to)))]
    }
    /// They have written back, or have thought better of it. A letter takes as long as letters take; and what they have agreed to in it they will do.
    pub(super) fn writes_back(&mut self, of: Id, to: Id, b: Back) {
        let now = self.soc.clock.t;
        if !self.soc.p(of).alive() || !self.soc.p(to).alive() {
            return;
        }
        let k = self.soc.p_mut(of).tie_mut(to, now);
        k.like = (k.like + b.warm).clamp(-1.0, 1.0);
        let hand = self.soc.p(of).name();
        let given = self.soc.p(of).given.clone();
        // (their name goes under it by itself)
        let words = b.words.trim().trim_end_matches(hand.as_str()).trim_end_matches(given.as_str()).trim_end_matches([' ', ',', '-', '\u{2014}']).to_string();
        if words.split_whitespace().count() < 3 || words.trim_end_matches('.').eq_ignore_ascii_case("nothing") {
            return;
        }
        if !b.will.is_empty() {
            self.agrees_to(of, to, &b.will);
        }
        let far = if self.soc.p(of).town == self.soc.p(to).town { 0.0 } else { DAY };
        let page = Page { paper: Paper::Letter, title: format!("From {hand}"), text: format!("{words}\n\n{hand}"), by: of, hand, when: now, told: true, ..Default::default() };
        self.soc.leave(Why::Chat, to, page, Spot::Sent(now + 5.0 * HOUR + far), 25.0);
    }
    /// They have found their words, or nobody has found any for them; then they say what anybody would. It is said, it is heard, and what they have agreed to
    /// they will do.
    pub(super) fn says_back(&mut self, of: Id, to: Id, b: Option<Back>) {
        let now = self.soc.clock.t;
        let Some(t) = self.brain.agents.get(to).and_then(|a| a.now.talk.as_ref()).filter(|t| t.with == of).cloned() else { return };
        let b = b.filter(|b| !b.words.is_empty()).unwrap_or_else(|| {
            let mut r = self.rng.fork("answers");
            let topic = talk::reply(&self.soc, of, to, &talk::Topic::Small, &mut r);
            Back { words: talk::line(&self.soc, of, to, &topic, &mut r), bye: t.lines.len() > 3, ..Default::default() }
        });
        if !t.wire && !self.together(of, to, 13.0) {
            self.talk_is_over(to);
            return;
        }
        let at = self.get(of).map(|l| l.pos);
        if let (Some(i), false) = (self.at.get(&of).copied(), t.wire) {
            if let Some(mut l) = self.live[i].take() {
                self.speak(&mut l, to, b.words.clone(), 0.5);
                l.act = *l.rng.pick(&[crate::anim::clip::Act::Gesture, crate::anim::clip::Act::Explain, crate::anim::clip::Act::None]);
                l.t = 0.0;
                self.live[i] = Some(l);
            }
        } else {
            self.words_pass(of, to, &b.words, 0.4, at, if t.wire { Via::Wire } else { Via::Aloud });
        }
        let will = if b.will.is_empty() { None } else { self.agrees_to(of, to, &b.will) };
        let n = short(&self.soc, to, of);
        self.stand_and_listen(to, of);
        let Some(a) = self.brain.agents.get_mut(to) else { return };
        if let Some(t) = &mut a.now.talk {
            t.lines.push((false, b.words.clone()));
            (t.theirs, t.quiet) = (false, 0.0);
            t.warm = (t.warm + b.warm).clamp(-0.2, 0.2);
            let again = t.lines[..t.lines.len() - 1].iter().any(|l| !l.0 && alike(&l.1, &b.words));
            t.over |= b.bye && t.lines.len() > 2 || again || t.lines.len() >= MOST;
        }
        if let Some((what, due)) = will {
            a.mind.wants.promise(of, to, &what, due, now);
            let l = format!("{} has said they will: {what}.", cap(&n));
            a.beat(now, super::Kind::Heard, l.clone(), of, 0.5);
            a.past.keep(super::past::Episode::new(now, super::past::Sort::Told, l, 0.5, vec![of]));
        }
    }
    /// What they have agreed to, as something they will really do: if there is anything in it that a body can do, it is among what they mean to do from
    /// now on. What it is, and by when.
    fn agrees_to(&mut self, of: Id, to: Id, will: &str) -> Option<(String, f64)> {
        let now = self.soc.clock.t;
        let s = ground::step(self, of, will);
        let q = self.soc.p(of);
        let free = q.plight.is_none() && q.role != Role::Stock && !(q.made() && q.droid.as_ref().is_some_and(|d| d.owner != 0 && d.owner != to && d.compelled(q.nature().temper.consc, q.nature().temper.agree) > 0.5));
        if !free || s.kind == Step_::Wait {
            return Some((s.text, 0.0));
        }
        // (what is to be done with somebody, and nobody is named, is to be done with whoever has asked)
        let who = if s.who == 0 && s.lot.is_none() && s.kind == Step_::Mind { to } else { s.who };
        let goal = s.goal.filter(|_| s.kind == Step_::Body).unwrap_or(if who != 0 { Goal::Visit } else { ground::way_there(&self.soc, &s) });
        if who == 0 && s.lot.is_none() && s.goal.is_none() || self.soc.p(of).plan.len() >= 5 {
            return Some((s.text, 0.0));
        }
        let from = if s.from > now { s.from } else { 0.0 };
        let why = super::errands::mark(&format!("as they told {}: {}", self.soc.p(to).given, s.text));
        self.soc.p_mut(of).plan.push(Intent { goal, lot: s.lot, who, hour: s.hour, why, task: 0, at: None, from });
        let n = prompt::called(&self.soc, of, to);
        self.soc.p_mut(of).note(now, format!("I told {n} that I would: {}", s.text), 0.5, vec![to]);
        let due = if s.hour >= 0.0 { let d = (from.max(now) / DAY).floor() * DAY + s.hour as f64 * HOUR; (if d < now { d + DAY } else { d }) + 3.0 * HOUR } else if from > 0.0 { from + DAY } else { now + 1.5 * DAY };
        Some((s.text, due))
    }

    // ------------------------------------------------------------- an answer of their own

    /// What is put to them when somebody has spoken to them, or while they are speaking with somebody.
    pub(super) fn answer_turns(&mut self, id: Id, with: Id, d: &crate::llm::wire::Dial, kit: usize) -> Vec<Turn> {
        let Some(t) = self.brain.agents.get(id).and_then(|a| a.now.talk.clone()) else { return vec![] };
        let last = t.lines.iter().rev().take(2).map(|l| l.1.clone()).collect::<Vec<_>>().join(" ");
        let talk: usize = t.lines.iter().map(|l| l.1.len() + 24).sum::<usize>() + 700;
        let sheet = self.sheet(id, &Ask::Answer(with), &[with], &last, d, kit, talk);
        let n = prompt::called(&self.soc, id, with);
        let tie = self.soc.p(id).tie(with).map_or("somebody you do not know".into(), |k| format!("{}, {}", prompt::kin(k.kin), prompt::feeling(k)));
        let made = clockwork::makes_of(&self.soc, id, with);
        let near = if t.lines.len() + 3 >= MOST { " It is time to bring this to an end." } else { "" };
        let sys = format!("{sheet}\n\nYou are speaking with {n}{} ({tie}).{made} Answer with only the words you say aloud, one to three sentences: what you would really say, to them, about this.{near} If something comes of it, call the tool for it as well: saying that you do a thing does not do it. If there is no more to say, say goodbye and call end_talk.", if t.wire { ", over the handset" } else { "" });
        let mut v = vec![Turn::new(Who::System, sys)];
        for (mine, x) in t.lines.iter().rev().take(12).rev() {
            let role = if *mine { Who::Assistant } else { Who::User };
            match v.last_mut().filter(|l| l.role == role) { Some(l) => { l.content += "\n"; l.content += x; } None => v.push(Turn::new(role, x.clone())) }
        }
        if v.len() > 1 && v[1].role == Who::Assistant {
            v.insert(1, Turn::new(Who::User, format!("({n} is there.)")));
        }
        if v.last().is_some_and(|l| l.role != Who::User) {
            v.push(Turn::new(Who::User, "(They look at you, and wait.)"));
        }
        v
    }
    /// What they have come to say, said.
    pub(super) fn says_it(&mut self, id: Id, to: Id, words: &str) {
        let Some(t) = self.brain.agents.get(id).and_then(|a| a.now.talk.as_ref()).filter(|t| t.with == to).cloned() else { return };
        if t.lines.iter().any(|l| l.0 && alike(&l.1, words)) {
            // (they have said that already. Whoever has nothing else to say has nothing more to say)
            if let Some(t) = self.brain.agents.get_mut(id).and_then(|a| a.now.talk.as_mut()) {
                (t.over, t.quiet) = (true, 0.0);
            }
            return;
        }
        let at = self.get(id).map(|l| l.pos);
        if t.wire && to != PLAYER {
            self.words_pass(id, to, words, 0.4, at, Via::Wire);
        } else if self.tell(id, to, words).is_err() {
            self.talk_is_over(id);
            return;
        }
        self.has_said_to(id, to, words);
    }

    /// Somebody stands and listens, or looks for a word: turned to whoever it is, with nothing else in their hands. True, while that lasts.
    pub(crate) fn hears_them_out(&mut self, a: &mut crate::life::live::Live, dt: f32) -> bool {
        let Some((who, till)) = a.listens else { return false };
        let Some(s) = self.shade(who).copied().filter(|s| self.time < till && (s.pos - a.pos).length() < 13.0 && !s.down) else {
            a.listens = None;
            return false;
        };
        if (s.pos - a.pos).length() > 2.6 && !a.anchored && self.brain.agents.on(a.id) && !matches!(a.plan.front(), Some(Move::Near { .. })) {
            // (within speaking distance, if one has legs)
            a.plan.push_front(Move::Near { who, gap: 1.35, pace: crate::life::live::Pace::Walk });
            a.t = 0.0;
            return false;
        }
        if matches!(a.plan.front(), Some(Move::Near { .. })) {
            return false;
        }
        self.face(a, crate::life::live::yaw_of(s.pos - a.pos), dt);
        a.focus = Focus { at: s.eye, who, pull: 1.1, until: self.time + 0.3 };
        a.t += dt;
        if a.say.is_none() && a.act != crate::anim::clip::Act::None && a.t > 2.2 {
            a.act = crate::anim::clip::Act::None;
        }
        true
    }
    /// Everything that a script for the two of them ought to know of one of them who has a model for a mind.
    pub(crate) fn more_of(&mut self, i: Id, o: Id) -> String {
        if !self.brain.agents.on(i) {
            return String::new();
        }
        let now = self.soc.clock.t;
        let place = self.lot_of(i);
        let given = self.soc.p(i).given.clone();
        let them = short(&self.soc, i, o);
        let Some(a) = self.brain.agents.get_mut(i) else { return String::new() };
        let v = a.past.recall(&Cue { now, about: &[o], words: "", place, n: 5, most: 700 });
        let mut t = String::new();
        if !a.mind.story.is_empty() {
            t += &format!(" {given} says of themselves: {}", wire::one_line(&a.mind.story, 360));
        }
        if let Some(x) = a.mind.views.get(&o).and_then(|x| x.last()) {
            t += &format!(" What {given} has come to think of {them}: {}.", x.1);
        }
        if !v.is_empty() {
            t += &format!(" What {given} has in mind (\"you\" is {given}): {}", v.iter().map(|e| e.text.clone()).collect::<Vec<_>>().join(" "));
        }
        let s = &self.soc;
        let a = self.brain.agents.get(i).expect("just seen");
        let after: Vec<String> = a.mind.wants.open().iter().take(3).map(|x| x.what.clone()).collect();
        if !after.is_empty() {
            t += &format!(" {given} is after this, and may or may not speak of it: {}.", after.join("; "));
        }
        let owed: Vec<String> = a.mind.wants.owed().filter(|p| p.by == o || p.to == o).map(|p| p.line(s, 0, now)).collect();
        if !owed.is_empty() {
            t += &format!(" Between the two: {}.", owed.join("; "));
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_said_and_what_stands_under_it() {
        let b = back("Toma: I could look at it tomorrow. Not for nothing, mind.\nAFTER: warmer\nWILL: come by tomorrow at 9 and look at the roof", "Toma");
        assert_eq!(b, Back { words: "I could look at it tomorrow. Not for nothing, mind.".into(), warm: 0.05, will: "come by tomorrow at 9 and look at the roof".into(), bye: false });
        let b = back("\"No. Ask somebody else.\"\nAFTER: cooler\nWILL: nothing\nBYE", "Toma");
        assert!(b.words == "No. Ask somebody else." && b.warm < 0.0 && b.will.is_empty() && b.bye);
        let b = back("*shrugs* I will: that is all I can say.", "Toma");
        assert!(!b.words.is_empty());
        assert!(back("", "Toma").words.is_empty());
    }
}
