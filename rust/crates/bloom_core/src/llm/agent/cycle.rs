//! What somebody with a model for a mind is asked, and when; and what is done with what they say.
//!
//! Nobody is asked what they do every so many seconds. They are asked when there is cause ([`Stage::next_ask`]): somebody has spoken to them; they
//! stand where a step of their plan has brought them; enough has happened that wants thinking about; something they want has no way to it yet; a thing is
//! over, and there is something to be learnt from it; the day is. And when there is no cause at all, their thoughts wander, as thoughts do.
//!
//! Each of these is a question by itself ([`Ask`]), about one thing, with what bears on it laid before them (`sheet`) and the tools for it in their hands
//! (`deeds`). It is not for us to say when somebody makes a plan: they are asked what they do, and one of the things they can say to that is that this
//! wants a plan. They judge themselves three times over: before a thing that cannot be taken back is done, by a second question to nobody but themselves
//! ([`Ask::Judge`]); while it is under way, by what comes back from every step; and afterwards, by what they make of how it came out ([`Ask::Lesson`],
//! [`Ask::Review`]).
//!
//! An answer may be half an answer. Words without a deed are taken for what they say, if they say *I will*. A tool that does not exist is answered with
//! those that do. Somebody who has found something out is asked again, once or twice, now that they know it. And if nobody answers at all, the other
//! half of them has gone on living meanwhile, and they are asked another time.

use super::aims::{Stand, State, Whence};
use super::errands::Run;
use super::heed::{cap, short};
use super::past::{Episode, Sort};
use super::speech;
use super::{ground, Agent, Beat, Kind, Thought};
use crate::life::live::React;
use crate::life::person::{Id, *};
use crate::life::stage::Stage;
use crate::life::talk::Parley;
use crate::llm::brain::{clean, Aim, How, Job};
use crate::llm::prompt;
use crate::llm::wire::{Call, Dial, Reply, Tool, Turn, Who};
use crate::time::{DAY, HOUR};
use std::time::Instant;

/// What somebody is asked.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// who they are: when a model becomes their mind, for the first time or again
    Wake,
    /// what they do about what has happened, or about nothing in particular
    Decide,
    /// how to go about something they want
    Plan(u32),
    /// they stand where a step of it has brought them
    Step(u32, usize),
    /// somebody has spoken to them
    Answer(Id),
    /// would they really
    Judge(Box<Held>),
    /// what the day has come to
    Review,
    /// nothing presses
    Muse,
    Dream,
    /// what something that is over has taught them
    Lesson(u32),
    /// what is about to be forgotten, in a few sentences: so many moments of it
    Fold(usize),
    /// what somebody says back to them who has no such mind
    Voice(Id),
    /// what somebody writes back to them who has had a letter from them: who, and what stood in it
    Reply(Id, String),
    /// how they would put what they are about to say anyway: to whom, and the sense of it
    Words(Id, String),
}
impl Ask {
    pub fn name(&self) -> &'static str {
        match self { Ask::Wake => "wakes", Ask::Decide => "decides", Ask::Plan(_) => "plans", Ask::Step(..) => "does", Ask::Answer(_) => "answers", Ask::Judge(_) => "thinks twice", Ask::Review => "looks back", Ask::Muse => "wanders", Ask::Dream => "dreams", Ask::Lesson(_) => "learns", Ask::Fold(_) => "gathers up", Ask::Voice(_) => "is answered", Ask::Reply(..) => "is written to", Ask::Words(..) => "finds the words" }
    }
    /// Is it what goes on in their head, of which there is one thing at a time? Whatever is said by others, or is only a way of putting things, is not.
    fn mind(&self) -> bool {
        !matches!(self, Ask::Voice(_) | Ask::Reply(..) | Ask::Words(..) | Ask::Fold(_))
    }
}
/// Something they are about to do, and are to think about once more.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub call: Call,
    /// what speaks against it
    pub against: Vec<String>,
    /// what else they had meant to do in the same breath; and what they had been asked
    pub rest: Vec<Call>,
    pub ask: Ask,
}
/// So often may one question go back and forth.
const ROUNDS: u8 = 3;
/// And so many real seconds may an answer be under way, however slow the server is, and however many others it has to see to first.
const LOST: f32 = 600.0;

/// How to say that a thing is done by doing it: at the end of what they are told, before the question.
const HANDS: &str = "You act by calling tools. Saying that you do a thing does not do it. Do nothing for show, and nothing twice.";

impl Stage {
    /// Every step of the world: what has reached them, what they are about, and whose turn it is to think.
    pub(crate) fn think_along(&mut self, dt: f32) {
        if self.brain.agents.is_empty() {
            self.what_was_set_going();
            return;
        }
        self.take_note(dt);
        let mut lost = vec![];
        self.brain.agents.all.values_mut().for_each(|a| {
            a.now.rest = (a.now.rest - dt).max(0.0);
            // (by the clock on the wall, however fast the world goes)
            if a.now.asked.is_none() { a.now.since = None }
            a.now.waits = if a.now.asked.is_some() { a.now.since.get_or_insert_with(Instant::now).elapsed().as_secs_f32() } else { 0.0 };
            // (nobody waits for ever: whatever has become of that answer, it is not coming)
            if a.now.waits > LOST {
                lost.push(a.id);
            }
        });
        for id in lost {
            self.brain.forget_asking(id);
            if let Some(a) = self.brain.agents.get_mut(id) {
                (a.now.waits, a.now.since, a.now.rest) = (0.0, None, 10.0);
            }
        }
        self.talk_goes_on(dt);
        self.brain.agents.t -= dt;
        if self.brain.agents.t > 0.0 {
            return;
        }
        self.brain.agents.t = 0.25;
        self.or_is_it();
        self.go_about_it();
        if !self.brain.awake() {
            return;
        }
        // (the player is not kept waiting behind anybody's thoughts; and one thread is left for whoever else has something to ask)
        let mut not = vec![];
        while self.brain.room_for_thought() {
            let Some((id, ask)) = self.whose_turn(&not) else { break };
            if !self.ask_them(id, ask) {
                // (there was nothing to put to them after all: then it is somebody else's turn)
                not.push(id);
            }
        }
    }
    /// Whoever has the most pressing thing to think about, and what that is.
    fn whose_turn(&self, not: &[Id]) -> Option<(Id, Ask)> {
        let watched = self.brain.agents.watched;
        let mut best: Option<(f32, Id, Ask)> = None;
        for a in self.brain.agents.all.values().filter(|a| a.conf.on && a.mind.ended.is_none() && !not.contains(&a.id)) {
            let Some((k, ask)) = self.next_ask(a) else { continue };
            let k = k + if a.id == watched { 0.75 } else { 0.0 };
            if best.as_ref().is_none_or(|b| k > b.0) {
                best = Some((k, a.id, ask));
            }
        }
        best.map(|b| (b.1, b.2))
    }
    /// What there is for somebody to think about just now, and how much it presses. Nothing, if there is no cause.
    pub(super) fn next_ask(&self, a: &Agent) -> Option<(f32, Ask)> {
        let id = a.id;
        let s = &self.soc;
        let (q, now) = (s.p(id), s.clock.t);
        // ---- somebody has to say something back to them: that does not wait for their own thoughts
        if let Some(t) = a.now.talk.as_ref().filter(|t| t.theirs && !t.over && !self.brain.voicing(t.with) && !self.brain.agents.on(t.with)) {
            return Some((10.5, Ask::Voice(t.with)));
        }
        if let Some((k, _)) = Stage::overflowing(a).filter(|_| !self.brain.folding(id)) {
            return Some((4.5, Ask::Fold(k)));
        }
        // (somebody to whom they have written sits down to answer. That is no thought of theirs, and does not wait for any)
        if let Some((of, text)) = a.now.mail.first() {
            return Some((4.4, Ask::Reply(*of, text.clone())));
        }
        if a.now.asked.is_some() || q.droid.as_ref().is_some_and(|d| !d.on || d.boot > 0.0) || !q.body.conscious() {
            return None;
        }
        let live = self.get(id);
        if live.is_some_and(|l| l.busy_with_you) {
            return None;
        }
        if a.now.wake.is_some() {
            return Some((9.0, Ask::Wake));
        }
        if let Some(t) = a.now.talk.as_ref().filter(|t| !t.theirs && !t.over) {
            return Some((10.0, Ask::Answer(t.with)));
        }
        let asleep = self.asleep(id);
        let urgent = live.is_some_and(|l| l.react.urgent());
        // (while somebody has still to answer them they wait for that, and think of nothing else)
        if a.now.talk.is_some() {
            return None;
        }
        if let Some(r) = a.now.run.as_ref().filter(|r| r.there && r.asked < super::errands::ASKED && !urgent && a.now.rest <= 6.0) {
            if a.mind.wants.aim(r.aim).and_then(|x| x.steps.get(r.step)).is_some_and(|s| s.stand == Stand::There) {
                return Some((8.0, Ask::Step(r.aim, r.step)));
            }
        }
        let tempo = a.tempo();
        if a.now.stir >= 0.6 / tempo && (!asleep || a.now.stir > 1.2) && (a.now.rest <= 0.0 || a.now.stir > 0.9 && a.now.rest <= 5.0) {
            return Some((6.0 + a.now.stir, Ask::Decide));
        }
        if a.now.rest > 0.0 {
            return None;
        }
        if asleep {
            // ---- the day is over: what has it come to? And then whatever comes in the night
            let day = (now / DAY).floor() as i64 - if s.clock.hour() < 12.0 { 1 } else { 0 };
            if a.mind.day < day {
                return Some((5.0, Ask::Review));
            }
            if a.conf.muses && a.mind.night < day && !q.made() && (1.0..5.0).contains(&s.clock.hour()) {
                return Some((1.0, Ask::Dream));
            }
            return None;
        }
        // (whoever was made does not sleep: they look back at midnight, or when they are on the lead)
        if q.tireless() && a.mind.day < (now / DAY).floor() as i64 - 1 {
            return Some((4.8, Ask::Review));
        }
        if let Some(k) = a.now.lessons.last() {
            return Some((4.0, Ask::Lesson(*k)));
        }
        if super::sheet::clarity(q) > 0.35 {
            if let Some(x) = a.mind.wants.open().into_iter().find(|x| x.steps.is_empty() && x.weight >= 0.25 && now - x.seen > 1.5 * HOUR) {
                return Some((3.0 + x.weight, Ask::Plan(x.id)));
            }
            // (every step of it is behind them, and it has not been said that it is over)
            if let Some(x) = a.mind.wants.open().into_iter().find(|x| !x.steps.is_empty() && x.at().is_none() && (x.asked == 0 || now - x.seen > 0.5 * HOUR)) {
                return Some((3.0, Ask::Plan(x.id)));
            }
        }
        if a.now.idle > 40.0 / tempo as f64 && a.conf.muses {
            return Some((1.5, Ask::Muse));
        }
        // (and whoever never lets their thoughts wander looks up now and then all the same)
        (a.now.idle > 150.0 / tempo as f64).then_some((1.4, Ask::Decide))
    }

    // ------------------------------------------------------------- the question

    /// How freely, and at what length, they are to answer that; and which model is asked, if not the usual one.
    fn how(&self, id: Id, ask: &Ask, d: &Dial) -> How {
        let a = self.brain.agents.get(id);
        let own = a.map(|a| &a.conf).filter(|c| c.temp >= 0.0).map_or(d.temp, |c| c.temp);
        let haze = 1.0 - super::sheet::clarity(self.soc.p(id));
        let (k, most) = match ask {
            Ask::Wake | Ask::Review => (0.9, d.most.max(560)),
            Ask::Decide | Ask::Step(..) => (0.85, d.most.max(320)),
            Ask::Plan(_) => (0.8, d.most.max(480)),
            Ask::Answer(_) | Ask::Words(..) => (1.0, d.most.clamp(160, 420)),
            Ask::Judge(_) => (0.5, 140),
            Ask::Muse => (1.1, 180),
            Ask::Dream => (1.25, 160),
            Ask::Lesson(_) => (0.8, 140),
            Ask::Fold(_) => (0.45, 420),
            Ask::Voice(_) => (1.0, 220),
            Ask::Reply(..) => (1.0, 360),
        };
        // (a head that is not clear says what comes)
        How { most: most.min(d.context / 3), temp: (own * k + if ask.mind() { haze * 0.35 } else { 0.0 }).clamp(0.05, 1.6), model: a.map(|a| a.conf.model.clone()).unwrap_or_default() }
    }

    /// Put it to them. False, if there was nothing to put after all.
    fn ask_them(&mut self, id: Id, ask: Ask) -> bool {
        let Some(d) = self.brain.dial() else { return false };
        let how = self.how(id, &ask, &d);
        let d = Dial { most: how.most, ..d };
        // (the tools may take a third of what there is room for)
        let room = d.context.saturating_sub(d.most) as usize * 7 / 6;
        let kit = match &ask { Ask::Decide | Ask::Plan(_) | Ask::Step(..) => self.hand_them(id, false, &ask, room), Ask::Answer(_) => self.hand_them(id, true, &ask, room.min(6500)).into_iter().filter(|t| t.name != "say").collect(), _ => vec![] };
        let size: usize = kit.iter().map(|t| t.size()).sum();
        let turns = match &ask {
            Ask::Voice(of) => { let l = self.brain.agents.get(id).and_then(|a| a.now.talk.as_ref()).map(|t| (t.lines.clone(), t.wire)); let Some((l, wire)) = l else { return false }; self.voice_of(*of, id, &l, wire, &d) }
            Ask::Reply(of, text) => self.letter_to(*of, id, text, &d),
            Ask::Answer(with) => self.answer_turns(id, *with, &d, size),
            Ask::Fold(_) => { let Some(q) = self.fold_turns(id) else { return false }; q }
            a => {
                let (about, words, q) = self.question(id, a);
                if q.is_empty() {
                    // (what it was about is not there any more)
                    if let (Ask::Lesson(k), Some(a)) = (a, self.brain.agents.get_mut(id)) { a.now.lessons.retain(|x| x != k); }
                    return false;
                }
                let sheet = self.sheet(id, a, &about, &words, &d, size, q.len() + 260);
                let sys = if kit.is_empty() { sheet } else { format!("{sheet} {HANDS}") };
                vec![Turn::new(Who::System, sys), Turn::new(Who::User, q)]
            }
        };
        if turns.len() < 2 {
            return false;
        }
        let Some(a) = self.brain.agents.get_mut(id) else { return false };
        a.mind.tally.asked += 1;
        if ask.mind() {
            a.now.asked = Some(ask.clone());
            (a.now.waits, a.now.since) = (0.0, Some(Instant::now()));
        }
        if let (Ask::Step(..), Some(r)) = (&ask, &mut a.now.run) {
            r.asked += 1;
        }
        if let Ask::Reply(of, t) = &ask {
            a.now.mail.retain(|m| m.0 != *of || m.1 != *t);
        }
        self.brain.send_as(Aim::Agent(ask), id, turns, kit, 0, Instant::now(), Some(how));
        true
    }

    /// The question itself: whom it concerns, by what words they are to be reminded of things, and how it is put.
    fn question(&self, id: Id, ask: &Ask) -> (Vec<Id>, String, String) {
        let s = &self.soc;
        let now = s.clock.t;
        let q = s.p(id);
        let Some(a) = self.brain.agents.get(id) else { return Default::default() };
        let hour = format!("It is {} on {}.", s.clock.clock(), s.clock.date());
        let doing = if q.put() { String::new() } else { format!(" You are {}.", s.status(id)) };
        let clear = super::sheet::clarity(q) > 0.35;
        match ask {
            Ask::Wake => {
                let told = a.now.wake.clone().unwrap_or_default();
                let first = told.is_empty();
                let o = if first {
                    format!("{hour} Take stock of yourself for once: of what you are, where you have come from, what has been done to you and by whom, what you have never told anybody, and what you want out of it all.\n\nWrite, each on a line of its own:\nME: who you are, in your own voice, four to six sentences, true to everything above\nAIM: something you want, and because of what (one to three such lines; at least one that you could begin with today)\nNOW: what is on your mind at this moment, in one sentence")
                } else {
                    format!("{hour} {told}\n\nWhat do you make of it? Write, each on a line of its own, and only what applies:\nME: who you are now, four to six sentences, if that has changed\nAIM: something new that you want, and because of what\nDROP: the number of something above that is over or no longer matters, and why\nNOW: what is on your mind at this moment, in one sentence")
                };
                (vec![], told, o)
            }
            Ask::Decide => {
                let v: Vec<String> = a.mind.lately.iter().rev().filter(|b| b.weight >= 0.3 && !matches!(b.kind, Kind::Thought | Kind::Said | Kind::Judged)).take(3).map(|b| b.text.clone()).collect::<Vec<_>>().into_iter().rev().collect();
                let why = if a.now.why.is_empty() { String::new() } else { a.now.why.clone() };
                let what = match (why.is_empty(), v.is_empty()) { (false, _) => format!("\n\nWhat matters just now: {why}"), (true, false) => format!("\n\nWhat matters just now: {}", v.join(" ")), _ => String::new() };
                let plan = if clear { "\n- if what you want takes several steps, or other people, or another day, lay it out with make_plan;" } else { "" };
                let o = format!("{hour}{doing}{what}\n\nWhat do you do? You are {}, and nobody else: go by what you are like, by what you want and owe, and by what you remember.\n- go on as you are, if that is what you would do: call nothing;\n- do one thing about it now, with the tool for it;{plan}\n- if you cannot or will not do it yourself, find somebody who will: ask them, hire them, put it on the board{}.\nSay in one or two plain sentences what goes through your head, in the first person.", q.given, if s.on_the_net(id) { ", or on the net" } else { "" });
                (vec![], why, o)
            }
            Ask::Plan(k) => {
                let Some(x) = a.mind.wants.aim(*k) else { return Default::default() };
                let done: Vec<String> = x.steps.iter().filter(|t| t.stand.over()).map(|t| format!("{} ({})", t.text.trim_end_matches('.'), if t.stand == Stand::Done { if t.came.is_empty() { "done".to_string() } else { format!("done: {}", t.came) } } else { format!("it did not come off: {}", t.came) })).collect();
                let whom: Vec<Id> = x.steps.iter().map(|t| t.who).filter(|w| *w != 0).collect();
                let o = if done.is_empty() {
                    format!("{hour} You want this: {}{}.\n\nHow do you go about it? Think of what you have and what you lack, of who could help and what they would want for it, of what it costs, and what could go wrong. What you cannot do yourself somebody else can: ask them, hire them, buy it, put it on the board. Then call make_plan with two to six steps, each one line that says who, where and when. If on second thoughts you do not want it that much, call change_plan and let it go. If it can be done here and now, do it.", x.what.trim_end_matches('.'), if x.why.is_empty() { String::new() } else { format!(", because {}", x.why.trim_start_matches("because ").trim_end_matches('.')) })
                } else {
                    format!("{hour} You wanted this: {}. What has been done about it: {}.\n\nIs it done? Then call change_plan with \"done\". Is there more to be done? Then call change_plan with the new steps. Or let it go.", x.what.trim_end_matches('.'), done.join("; "))
                };
                (whom, format!("{} {}", x.what, x.why), o)
            }
            Ask::Step(k, i) => {
                let Some((x, t)) = a.mind.wants.aim(*k).and_then(|x| Some((x, x.steps.get(*i)?))) else { return Default::default() };
                let before = x.steps[..*i].iter().rev().find(|p| !p.came.is_empty()).map(|p| format!(" Before that, {}: {}", p.text.trim_end_matches('.'), p.came)).unwrap_or_default();
                let next = x.steps.get(i + 1).map(|n| format!(" After this comes: {}.", n.text.trim_end_matches('.'))).unwrap_or_default();
                let with = if t.who != 0 { format!(" {} is {}.", cap(&short(s, id, t.who)), if self.together(id, t.who, 11.0) { "here with you" } else { "not here" }) } else { String::new() };
                let heard = a.now.run.as_ref().filter(|r| r.aim == *k && r.step == *i).map(|r| r.heard.as_str()).unwrap_or("");
                let how = if heard.is_empty() {
                    "Do it now, with the tools: if it is a matter of asking or telling, say it to them. When you see how it has come out, call step_done and say what came of it. If it cannot be done, or not like this, call step_done with false and say why.".to_string()
                } else {
                    format!("You have talked about it just now. {heard}\n\nHas it come out, one way or the other? Then call step_done and say in one sentence what came of it; with false, if it came to nothing. Only if something is still to be done about it here, do that. Do not say the same thing twice.")
                };
                let o = format!("{hour} You are where you meant to be for this: \"{}\". It is step {} of {} toward what you want: {}.{before}{next}{with}\n\n{how}", t.text.trim_end_matches('.'), i + 1, x.steps.len(), x.what.trim_end_matches('.'));
                (if t.who != 0 { vec![t.who] } else { vec![] }, format!("{} {}", t.text, x.what), o)
            }
            Ask::Judge(h) => {
                let c = &h.call;
                let args = c.args.as_object().map_or(String::new(), |m| m.iter().map(|(k, v)| format!("{}: {}", k.replace('_', " "), v.as_str().map_or(v.to_string(), str::to_string))).collect::<Vec<_>>().join(", "));
                let who: Vec<Id> = crate::llm::tools::person(self, id, crate::llm::tools::text(c, "person"), false).into_iter().collect();
                let o = format!("{hour} You are about to do this: {} ({args}).\n\nBefore you do, think of it once more. {}\n\nWould you, {}, being who you are and wanting what you want, really do it, here and now? Answer with YES or NO first, and then say why in one sentence.", c.name.replace('_', " "), h.against.join(" "), q.given);
                (who, args, o)
            }
            Ask::Review => {
                let day = (now / DAY).floor() as i64 - if s.clock.hour() < 12.0 { 1 } else { 0 };
                let of: Vec<String> = a.past.all.iter().rev().take_while(|e| (e.t / DAY).floor() as i64 >= day).filter(|e| e.weight >= 0.2).take(12).map(|e| e.text.clone()).collect::<Vec<_>>().into_iter().rev().collect();
                let lies = if q.made() { "The house is quiet." } else { "You lie awake for a while." };
                let o = format!("{hour} {lies} The day goes by you once more{}\n\nWhat has it come to? Write, each on a line of its own, and only what applies:\nME: who you are, four to six sentences, if this day has changed anything about it\nLEARNT: something worth keeping, in your own words\nABOUT somebody's name: what you think of them now\nAIM: something new that you want, and because of what\nDROP: the number of something you no longer want, and why\nTOMORROW: what you mean to do tomorrow: two to five things, with who, where and at what hour, separated by semicolons", if of.is_empty() { ".".to_string() } else { format!(": {}", of.join(" ")) });
                (vec![], of.join(" "), o)
            }
            Ask::Muse => {
                let r = crate::rng::hash(s.seed ^ id as u64, &[(now * 2.0) as i64, 0x3057]);
                let mut seed = vec![];
                if let Some(e) = a.past.stray(now, r) {
                    seed.push(format!("something comes back to you, {}: {}", super::sheet::ago(s, e.t), e.text));
                }
                if let Some(l) = s.land.history.lore.peoples.iter().find(|l| l.culture == q.culture && !l.sayings.is_empty()) {
                    if r % 3 == 0 { seed.push(format!("people say: {}", l.sayings[(r / 7) as usize % l.sayings.len()])); }
                }
                if let Some(l) = self.get(id) {
                    if let Some(x) = l.spotted.as_ref().map(|x| x.what.clone()).filter(|n| !n.is_empty()) { seed.push(format!("your eyes rest on {x}")); }
                }
                let k = ["What would you do if nobody could see it?", "What do you not understand about somebody you know?", "What would you like to be different by next year?", "What are you putting off, and why?", "What would you ask the traveller, if you asked them anything?", "What is this all for?", "What could you make, or begin, that nobody here has?", "Who owes you something, and whom do you owe?", "What do you believe that others would laugh at?", "What have you noticed lately that nobody speaks of?"][(r / 11) as usize % 10];
                let o = format!("{hour}{doing} Nothing presses, and your thoughts wander{}. {k}\n\nLet them. Say what goes through your head: one to four sentences, in the first person, as it comes; an idea, a doubt, a memory, something you have half understood, a whim. Do not sum anything up. If it makes you want something, add a line: WANT: what, and because of what.", if seed.is_empty() { String::new() } else { format!(": {}", seed.join("; ")) });
                (vec![], seed.join(" "), o)
            }
            Ask::Dream => (vec![], String::new(), format!("{hour} You are asleep. What do you dream? Two or three sentences, in the first person, present tense, the way dreams go: people and places out of your life in the wrong order, nothing explained. Then a line: FEELS: one word for how it leaves you.")),
            Ask::Lesson(k) => {
                let Some(x) = a.mind.wants.aims.iter().find(|x| x.id == *k) else { return Default::default() };
                let how: Vec<String> = x.log.iter().rev().take(6).map(|l| l.1.trim_end_matches('.').to_string()).collect::<Vec<_>>().into_iter().rev().collect();
                let o = format!("{hour} You were after this: {}. It is {} now. How it went: {}.\n\nWhat do you take away from it, for another time? One plain sentence, in the first person. If there is nothing, say so.", x.what.trim_end_matches('.'), if x.state == State::Done { "done" } else { "given up" }, how.join("; "));
                (x.steps.iter().map(|t| t.who).filter(|w| *w != 0).collect(), x.what.clone(), o)
            }
            Ask::Words(to, sense) => {
                let n = if *to == 0 { "aloud, to nobody in particular".to_string() } else { format!("to {}", prompt::called(s, id, *to)) };
                (vec![*to], sense.clone(), format!("{hour}{doing} You are about to say something {n}. The sense of it is: \"{sense}\" Say it in your own way, in one or two short sentences, and nothing that goes against it. Only the words."))
            }
            Ask::Answer(_) | Ask::Fold(_) | Ask::Voice(_) | Ask::Reply(..) => Default::default(),
        }
    }
    /// What is about to be forgotten, and what is wanted instead.
    fn fold_turns(&self, id: Id) -> Option<Vec<Turn>> {
        let a = self.brain.agents.get(id)?;
        let (_, text) = Stage::overflowing(a)?;
        let name = self.soc.p(id).name();
        let was = if a.mind.gist.is_empty() { String::new() } else { format!("What had been before that, in short:\n{}\n\n", a.mind.gist) };
        Some(vec![
            Turn::new(Who::System, format!("You keep the memory of {name}. You are given what has gone on, line by line, told to {name} as \"you\", and write it down in short, so that the lines themselves can be let go. Keep names, numbers, hours, what was promised and by whom, what was agreed, what was found out, and what is still open. Leave out greetings, and whatever is only there. No headings, no list: at most 150 words, in the past tense, and still to \"you\".")),
            Turn::new(Who::User, format!("{was}What went on after that:\n{text}\n\nAll of it, in short:")),
        ])
    }

    // ------------------------------------------------------------- the answer

    /// Nobody has answered. They will be asked again when somebody does.
    pub(crate) fn no_answer(&mut self, id: Id, ask: &Ask) {
        match ask {
            Ask::Voice(of) => { self.says_back(*of, id, None); return; }
            Ask::Fold(k) => { self.fold(id, *k, None); return; }
            Ask::Words(to, sense) => { self.says_plainly(id, *to, sense); return; }
            // (nobody has found the time to write back)
            Ask::Reply(..) => return,
            _ => {}
        }
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        a.now.asked = None;
        a.now.rest = a.now.rest.max(4.0);
        if let Ask::Step(..) = ask {
            if let Some(r) = &mut a.now.run { r.asked = r.asked.saturating_sub(1); }
        }
        if let Ask::Lesson(k) = ask {
            a.now.lessons.retain(|x| x != k);
        }
    }

    /// Somebody has. What they thought is written down, and what they decided is done.
    pub(crate) fn answered(&mut self, mut j: Job, r: Reply, ask: Ask) {
        let id = j.who;
        if !self.brain.agents.on(id) && !matches!(ask, Ask::Voice(_) | Ask::Reply(..)) {
            return;
        }
        let secs = j.since.elapsed().as_secs_f32();
        if let Some(a) = self.brain.agents.get_mut(id) {
            let t = &mut a.mind.tally;
            t.read += r.used.0 as u64;
            t.written += r.used.1 as u64;
            if j.round == 0 {
                t.secs = if t.secs <= 0.0 { secs } else { t.secs * 0.8 + secs * 0.2 };
            }
        }
        let name = self.soc.p(id).given.clone();
        match &ask {
            Ask::Voice(of) => {
                let n = self.soc.p(*of).given.clone();
                self.says_back(*of, id, Some(speech::back(&r.text, &n)));
                return;
            }
            Ask::Reply(of, _) => {
                let n = self.soc.p(*of).given.clone();
                self.writes_back(*of, id, speech::back(&r.text, &n));
                return;
            }
            Ask::Fold(k) => {
                let t = clean_long(&r.text);
                self.fold(id, *k, (t.len() > 40).then_some(t.as_str()));
                return;
            }
            Ask::Words(to, sense) => {
                let t = clean(&r.text, &name);
                self.says_plainly(id, *to, if t.is_empty() { sense } else { &t });
                return;
            }
            _ => {}
        }
        // (they may have died of it meanwhile, or somebody has put a hand to the switch)
        if !self.soc.p(id).alive() || !self.soc.p(id).body.conscious() {
            if let Some(a) = self.brain.agents.get_mut(id) { a.now.asked = None; }
            return;
        }
        match ask.clone() {
            Ask::Decide | Ask::Plan(_) | Ask::Step(..) | Ask::Answer(_) => {
                if self.acts(&mut j, &r, &ask) {
                    return;
                }
                if let Ask::Plan(k) = ask { self.has_turned_it_over(id, k); }
            }
            Ask::Judge(h) => {
                self.second_thoughts(id, *h, &r, secs);
                return;
            }
            Ask::Wake | Ask::Review => self.takes_stock(id, &ask, &r, secs),
            Ask::Muse => self.has_wandered(id, &r, secs),
            Ask::Dream => self.has_dreamt(id, &r, secs),
            Ask::Lesson(k) => {
                let t = clean(&r.text, &name);
                let none = t.is_empty() || t.to_lowercase().starts_with("nothing") || t.to_lowercase().starts_with("there is nothing");
                if let Some(a) = self.brain.agents.get_mut(id) { a.now.lessons.retain(|x| *x != k); }
                if !none {
                    self.learns(id, &t, 0.55);
                }
                self.write_down(id, &ask, &t, vec![], &r, secs);
            }
            _ => {}
        }
        self.has_thought(id, secs);
    }
    /// They have been asked how to go about something, and have answered. If nothing has come of that, once and again, there is nothing to come of it now: what has no way to it
    /// waits for another day; and what is all behind them is over, as well as it went.
    fn has_turned_it_over(&mut self, id: Id, k: u32) {
        let now = self.soc.clock.t;
        let Some(x) = self.brain.agents.get_mut(id).and_then(|a| a.mind.wants.aim_mut(k)).filter(|x| x.open()) else { return };
        x.seen = now;
        if x.at().is_some() {
            x.asked = 0;
            return;
        }
        x.asked += 1;
        match x.steps.last() {
            None if x.asked >= 3 => {
                (x.state, x.asked) = (State::Resting, 0);
                x.note(now, "put off: no way to it has come to mind");
            }
            Some(l) if x.asked >= 2 => {
                let (how, came) = (if l.stand == Stand::Done { State::Done } else { State::Dropped }, l.came.clone());
                self.it_came_out(id, k, how, &came);
            }
            _ => {}
        }
    }
    /// It is over with that question. Another may be asked, but not at once.
    fn has_thought(&mut self, id: Id, _secs: f32) {
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        let ask = a.now.asked.take();
        a.now.idle = 0.0;
        a.now.wake = None;
        // (as fast as the answers come, and no faster; a quicker head thinks oftener)
        a.now.rest = (2.5 + 1.1 * a.mind.tally.secs) / a.tempo();
        if matches!(ask, Some(Ask::Decide | Ask::Step(..) | Ask::Plan(_) | Ask::Answer(_))) {
            a.calm();
        }
        a.now.more.clear();
        self.brain.agents.t = 0.0;
    }

    /// Carry out what was called for, one thing after another. True, if the question goes on: they have found something out, or have to think twice about something.
    fn acts(&mut self, j: &mut Job, r: &Reply, ask: &Ask) -> bool {
        let id = j.who;
        let name = self.soc.p(id).given.clone();
        let words = clean(&r.text, &name);
        let secs = j.since.elapsed().as_secs_f32();
        let calls: Vec<Call> = r.calls.iter().take(6).cloned().collect();
        let mut t = Turn::new(Who::Assistant, r.text.clone());
        t.calls = calls.clone();
        j.turns.push(t);
        // ---- somebody has spoken to them: the words are what they say to that
        if let Ask::Answer(with) = ask {
            if !words.is_empty() {
                self.says_it(id, *with, &words);
            }
        }
        let mut did: Vec<(String, String)> = vec![];
        let (mut more, mut any) = (false, false);
        for (n, c) in calls.iter().enumerate() {
            let mut c = c.clone();
            super::deeds::mend(&mut c, &j.kit);
            // ---- something one thinks twice about
            if let Some(against) = self.weighty(id, &c).filter(|_| self.wants_a_second_look(id, &c)) {
                self.write_down(id, ask, &words, did, r, secs);
                let h = Held { call: c, against, rest: calls[n + 1..].to_vec(), ask: ask.clone() };
                let ask = Ask::Judge(Box::new(h));
                if let Some(a) = self.brain.agents.get_mut(id) { a.now.asked = None; }
                if !self.ask_them(id, ask) { self.has_thought(id, secs); }
                return true;
            }
            let (out, ok, tells) = self.does_it(id, &mut c, &j.kit, &mut None, ask);
            any = true;
            more |= tells && !matches!(c.name.as_str(), "step_done" | "end_talk");
            did.push((called(&c), out.clone()));
            if !matches!(c.name.as_str(), "say" | "look" | "about" | "recall" | "more_tools" | "read_board" | "read_net" | "think_over") {
                let now = self.soc.clock.t;
                if let Some(a) = self.brain.agents.get_mut(id) { a.beat(now, Kind::Did, format!("{} {out}", if ok { "" } else { "You tried." }).trim().to_string(), 0, 0.3); }
            }
            if c.name == "say" && ok && !out.starts_with(super::deeds::AGAIN) {
                let to = crate::llm::tools::person(self, id, crate::llm::tools::text(&c, "person"), false);
                let w = crate::llm::tools::text(&c, "text").trim_matches('"').to_string();
                if let Some(to) = to { self.has_said_to(id, to, &w); }
            }
            if c.name == "end_talk" {
                if let Some(t) = self.brain.agents.get_mut(id).and_then(|a| a.now.talk.as_mut()) { t.over = true; }
            }
            let mut a = Turn::new(Who::Tool, out);
            a.reply_to = c.id.clone();
            j.turns.push(a);
        }
        self.write_down(id, ask, if matches!(ask, Ask::Answer(_)) { "" } else { &words }, did, r, secs);
        // ---- words without a deed
        if !any && !matches!(ask, Ask::Answer(_)) {
            if let Ask::Step(k, i) = ask {
                if j.round == 0 {
                    // (thinking of it is not doing it)
                    j.turns.push(Turn::new(Who::User, "(You have thought about it, and nothing has happened yet. Do it, with the tool for it; or call step_done and say what came of it.)"));
                    return self.goes_on(j, ask, &r.text);
                }
                let no = ["cannot", "can't", "not here", "nobody", "impossible", "did not", "refuse"].iter().any(|w| words.to_lowercase().contains(w));
                self.step_over(id, *k, *i, if no { Stand::Failed } else { Stand::Done }, &words);
            } else if let Some(t) = ground::resolved_in(&words) {
                // (small models like to say what they will do, and leave it at that: then that is what they do)
                self.means_it(id, &t);
            } else if let Ask::Plan(k) = ask {
                let v = ground::lines(&r.text);
                if v.len() >= 2 && r.text.lines().filter(|l| l.trim_start().starts_with(|c: char| c.is_ascii_digit() || c == '-')).count() >= 2 {
                    // (the steps are there, only not where they were asked for)
                    let what = self.brain.agents.get(id).and_then(|a| a.mind.wants.aim(*k)).map(|x| (x.what.clone(), x.weight)).unwrap_or_default();
                    self.lays_out(id, &what.0, "", what.1, Whence::Own, &v, Some(*k));
                }
            }
        }
        // ---- somebody waits for a word, and none has come
        if let Ask::Answer(_) = ask {
            let ends = self.brain.agents.get(id).and_then(|a| a.now.talk.as_ref()).is_none_or(|t| t.over);
            if words.is_empty() && !ends {
                if j.round + 1 < ROUNDS {
                    j.turns.push(Turn::new(Who::User, "(They look at you, and wait for you to say something.)"));
                    return self.goes_on(j, ask, &r.text);
                }
                self.talk_is_over(id);
            }
            return false;
        }
        if more && j.round + 1 < ROUNDS {
            return self.goes_on(j, ask, &r.text);
        }
        // ---- they are at a step, and have done something about it, and have not said how it came out
        if let Ask::Step(k, i) = ask {
            let open = self.brain.agents.get(id).is_some_and(|a| a.now.run.as_ref().is_some_and(|r| r.aim == *k && r.step == *i) && a.mind.wants.aim(*k).and_then(|x| x.steps.get(*i)).is_some_and(|s| s.stand == Stand::There));
            let talks = self.brain.agents.get(id).is_some_and(|a| a.now.talk.is_some());
            if open && any && !talks {
                // (no talk has come of it that would have to be waited for)
                let went = self.brain.agents.get(id).and_then(|a| a.now.tried.back().map(|t| (t.ok, t.came.clone()))).unwrap_or((true, String::new()));
                self.step_over(id, *k, *i, if went.0 { Stand::Done } else { Stand::Failed }, if words.is_empty() { &went.1 } else { &words });
            }
            // (if they are talking, they will be asked again when that is over: they stand there still)
        }
        false
    }
    /// The same question once more, with what has come of it so far.
    fn goes_on(&mut self, j: &mut Job, ask: &Ask, _text: &str) -> bool {
        let id = j.who;
        // (they have asked for other tools, or have found out that they want them)
        let mut kit = j.kit.clone();
        if let Some(d) = self.brain.dial() {
            let more = self.brain.agents.get(id).map(|a| a.now.more.clone()).unwrap_or_default();
            if !more.is_empty() {
                let new = self.hand_them(id, matches!(ask, Ask::Answer(_)), ask, d.context.saturating_sub(d.most) as usize * 7 / 6);
                for t in new.into_iter().filter(|t| more.contains(&t.name)) {
                    if !kit.iter().any(|k| k.name == t.name) { kit.push(t); }
                }
            }
        }
        let turns = std::mem::take(&mut j.turns);
        self.brain.send_as(Aim::Agent(ask.clone()), id, turns, kit, j.round + 1, j.since, j.how.clone());
        true
    }
    fn wants_a_second_look(&mut self, id: Id, c: &Call) -> bool {
        let now = self.soc.clock.t;
        let key = crate::rng::hash_str(0x7D, &format!("{} {}", c.name, c.args));
        let Some(a) = self.brain.agents.get_mut(id).filter(|a| a.conf.judges) else { return false };
        a.now.weighed.retain(|w| now - w.1 < 2.0 * HOUR);
        !a.now.weighed.iter().any(|w| w.0 == key)
    }
    /// They have thought of it once more: they do it, or they do not.
    fn second_thoughts(&mut self, id: Id, h: Held, r: &Reply, secs: f32) {
        let now = self.soc.clock.t;
        let t = clean(&r.text, &self.soc.p(id).given.clone());
        let low = t.to_lowercase();
        let first = low.split(|c: char| !c.is_alphabetic()).find(|w| !w.is_empty()).unwrap_or("");
        // (no answer to that is no: what cannot be taken back is not done by mistake)
        let yes = first == "yes" || first != "no" && low.contains("yes") && !low.contains("no,") && !low.contains("would not");
        let why = { let t = t.trim_start_matches(|c: char| !c.is_alphabetic()); let n = if first == "yes" { 3 } else if first == "no" { 2 } else { 0 }; t.get(n..).unwrap_or(t).trim_start_matches(['.', ',', ':', ';', ' ', '-', '!', '*']).to_string() };
        let what = h.call.name.replace('_', " ");
        let line = format!("{} ({what}). {}", if yes { "I will do it" } else { "No, not that" }, cap(&why));
        if let Some(a) = self.brain.agents.get_mut(id) {
            a.mind.tally.twice += 1;
            a.mind.tally.better += !yes as u32;
            a.beat(now, Kind::Judged, line.clone(), 0, 0.4);
            let key = crate::rng::hash_str(0x7D, &format!("{} {}", h.call.name, h.call.args));
            a.now.weighed.push((key, now));
        }
        let mut did = vec![];
        if yes {
            for c in std::iter::once(h.call.clone()).chain(h.rest.iter().cloned()).take(4) {
                let mut c = c;
                let (out, ok, _) = self.does_it(id, &mut c, &[], &mut None, &h.ask);
                did.push((called(&c), out.clone()));
                if let Some(a) = self.brain.agents.get_mut(id) { a.beat(now, Kind::Did, format!("{}{out}", if ok { "" } else { "You tried. " }), 0, 0.4); }
            }
        } else if let Some(a) = self.brain.agents.get_mut(id) {
            a.past.keep(Episode::new(now, Sort::Thought, format!("You were about to {what}, and thought better of it: {why}"), 0.35, vec![]));
        }
        self.write_down(id, &Ask::Judge(Box::new(h.clone())), &line, did, r, secs);
        if let Ask::Step(k, i) = h.ask {
            let open = self.brain.agents.get(id).is_some_and(|a| a.now.run.as_ref().is_some_and(|r| r.aim == k && r.step == i));
            if open {
                self.step_over(id, k, i, if yes { Stand::Done } else { Stand::Failed }, if yes { "" } else { &why });
            }
        }
        if let Ask::Plan(k) = h.ask { self.has_turned_it_over(id, k); }
        self.has_thought(id, secs);
    }

    /// What they have said they will do, without doing it: then it is what they do. A thing for the body is set about at once; anything else is the
    /// only step of something they want.
    fn means_it(&mut self, id: Id, t: &str) {
        let now = self.soc.clock.t;
        let s = ground::step(self, id, t);
        if s.goal.is_none() && s.who == 0 && s.lot.is_none() {
            return;
        }
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        let k = a.mind.wants.want(&cap(t), "", 0.35, Whence::Day, now);
        if let Some(x) = a.mind.wants.aim_mut(k).filter(|x| x.steps.iter().all(|s| s.stand.over())) {
            x.steps.push(s);
            a.beat(now, Kind::Did, format!("You make up your mind to it: {t}."), 0, 0.2);
        }
    }

    // ------------------------------------------------------------- what comes of thinking about oneself

    /// Who they are, what they want, what they have learnt, what they think of whom, what they will do tomorrow: line by line.
    fn takes_stock(&mut self, id: Id, ask: &Ask, r: &Reply, secs: f32) {
        let now = self.soc.clock.t;
        let mut did = vec![];
        let v = labelled(&r.text);
        let mut mind = String::new();
        for (head, rest) in &v {
            let rest = rest.trim();
            if matches!(rest.to_lowercase().trim_end_matches('.'), "" | "nothing" | "none" | "no change" | "n/a" | "-" | "unchanged") {
                continue;
            }
            match head.as_str() {
                "me" => {
                    let t = super::super::wire::one_line(rest, 1100);
                    if t.split_whitespace().count() > 6 {
                        if let Some(a) = self.brain.agents.get_mut(id) { a.mind.story = t; }
                        did.push(("who I am".into(), "it is written anew".into()));
                    }
                }
                "aim" | "want" => {
                    let (what, why) = because(rest);
                    if let Some(a) = self.brain.agents.get_mut(id) {
                        let k = a.mind.wants.want(&what, &why, 0.5, Whence::Own, now);
                        did.push(("want".into(), format!("#{k} {what}")));
                    }
                }
                "drop" | "done" => {
                    let k = self.brain.agents.get(id).and_then(|a| a.mind.wants.meant(rest));
                    if let Some(k) = k {
                        self.it_came_out(id, k, if head == "done" { State::Done } else { State::Dropped }, rest.trim_start_matches(|c: char| !c.is_alphabetic()));
                        did.push((head.clone(), rest.to_string()));
                    }
                }
                "learnt" | "learned" | "lesson" => { self.learns(id, rest, 0.6); did.push(("learnt".into(), rest.to_string())); }
                "tomorrow" | "today" | "plan" => {
                    let steps = ground::lines(rest);
                    if !steps.is_empty() {
                        let from = if head == "tomorrow" { (now / DAY).floor() * DAY + if self.soc.clock.hour() < 12.0 { 0.0 } else { DAY } } else { 0.0 };
                        let out = self.lays_out(id, "what I mean to do that day", "", 0.42, Whence::Day, &steps, None);
                        if let Some(x) = self.brain.agents.get_mut(id).and_then(|a| a.mind.wants.aims.iter_mut().rev().find(|x| x.from == Whence::Day && x.open())) {
                            for s in x.steps.iter_mut().filter(|s| s.stand == Stand::Todo && s.from < from) { s.from = from + 5.0 * HOUR; }
                            x.till = from.max(now) + DAY + 3.0 * HOUR;
                        }
                        did.push((head.clone(), out));
                    }
                }
                "now" | "mind" => mind = clean(rest, ""),
                h if h.starts_with("about ") => {
                    let n = h.trim_start_matches("about ").trim();
                    if let Some(w) = ground::whom(self, id, &capital(n)).or_else(|| crate::llm::tools::person(self, id, n, false)).filter(|w| *w != id) {
                        if let Some(a) = self.brain.agents.get_mut(id) { a.view(w, now, rest); }
                        let who = short(&self.soc, id, w);
                        self.soc.p_mut(id).note(now, format!("What I think of {who} now: {rest}"), 0.4, vec![w]);
                        did.push((format!("about {who}"), rest.to_string()));
                    }
                }
                _ => {}
            }
        }
        // (a model that has not kept to the lines has told us who they are all the same)
        if v.is_empty() && *ask == Ask::Wake {
            let t = super::super::wire::one_line(&r.text, 1100);
            if t.split_whitespace().count() > 12 {
                if let Some(a) = self.brain.agents.get_mut(id) { a.mind.story = t; }
            }
        }
        if *ask == Ask::Review {
            let day = (now / DAY).floor() as i64 - if self.soc.clock.hour() < 12.0 { 1 } else { 0 };
            let clock = self.soc.clock;
            if let Some(a) = self.brain.agents.get_mut(id) {
                a.mind.day = day;
                a.past.gather(now, |t| { let mut c = clock; c.t = t; format!("{}, all in all", c.date()) });
                a.past.forget(now, super::past::KEPT);
            }
        }
        if !mind.is_empty() {
            if let Some(a) = self.brain.agents.get_mut(id) { a.beat(now, Kind::Thought, mind.clone(), 0, 0.3); }
        }
        self.read_journal(id);
        self.write_down(id, ask, &mind, did, r, secs);
    }
    fn learns(&mut self, id: Id, t: &str, weight: f32) {
        let now = self.soc.clock.t;
        let t = clean(t, "");
        if t.split_whitespace().count() < 3 {
            return;
        }
        self.soc.p_mut(id).note(now, t.clone(), weight, vec![]);
        if let Some(a) = self.brain.agents.get_mut(id) {
            a.mind.mark.note = now;
            a.past.keep(Episode::new(now, Sort::Learnt, t, weight, vec![]));
        }
    }
    /// Their thoughts have wandered, and may have come upon something.
    fn has_wandered(&mut self, id: Id, r: &Reply, secs: f32) {
        let now = self.soc.clock.t;
        let mut did = vec![];
        let mut text = r.text.clone();
        if let Some(i) = text.to_lowercase().find("want:") {
            let w = text[i + 5..].lines().next().unwrap_or("").trim().trim_matches('*').trim().to_string();
            text.truncate(i);
            let (what, why) = because(&w);
            if what.split_whitespace().count() > 1 && !what.to_lowercase().starts_with("nothing") {
                if let Some(a) = self.brain.agents.get_mut(id) {
                    let k = a.mind.wants.want(&what, &why, 0.3, Whence::Own, now);
                    did.push(("want".to_string(), format!("#{k} {what}")));
                }
            }
        }
        let t = clean(text.trim().trim_end_matches('*'), &self.soc.p(id).given.clone());
        if !t.is_empty() {
            let place = self.lot_of(id);
            if let Some(a) = self.brain.agents.get_mut(id) {
                a.beat(now, Kind::Thought, t.clone(), 0, 0.2);
                a.past.keep(Episode::new(now, Sort::Thought, format!("You thought: {t}"), 0.22, vec![]).at(place));
                a.now.rest += 8.0 / a.tempo();
            }
            self.soc.p_mut(id).need.add("fun", 0.03);
        }
        self.write_down(id, &Ask::Muse, &t, did, r, secs);
    }
    fn has_dreamt(&mut self, id: Id, r: &Reply, secs: f32) {
        let now = self.soc.clock.t;
        let (mut text, mut feels) = (r.text.clone(), String::new());
        if let Some(i) = text.to_lowercase().find("feels:") {
            feels = text[i + 6..].split(|c: char| !c.is_alphabetic()).find(|w| !w.is_empty()).unwrap_or("").to_lowercase();
            text.truncate(i);
        }
        let t = clean(text.trim().trim_end_matches('*'), "");
        let m = match feels.as_str() { "happy" | "warm" | "joy" | "light" | "calm" | "peace" | "peaceful" | "glad" | "hopeful" => "joy", "sad" | "empty" | "lonely" | "sorrow" | "longing" | "heavy" => "sadness", "angry" | "bitter" | "anger" => "anger", "ashamed" | "shame" | "guilty" => "shame", "" => "surprise", _ => "fear" };
        self.soc.p_mut(id).mood.add(m, 0.14);
        let night = (now / DAY).floor() as i64 - if self.soc.clock.hour() < 12.0 { 1 } else { 0 };
        if let Some(a) = self.brain.agents.get_mut(id) {
            a.mind.night = night;
            if !t.is_empty() {
                a.past.keep(Episode::new(now, Sort::Dream, format!("You dreamt: {t}"), 0.18, vec![]));
                a.beat(now, Kind::Thought, format!("(dreaming) {t}"), 0, 0.15);
            }
        }
        self.write_down(id, &Ask::Dream, &t, vec![], r, secs);
    }

    /// What has gone through their head stands in their thoughts, for them and for whoever looks on.
    fn write_down(&mut self, id: Id, ask: &Ask, text: &str, did: Vec<(String, String)>, r: &Reply, secs: f32) {
        if text.is_empty() && did.is_empty() {
            return;
        }
        let now = self.soc.clock.t;
        let at = super::stamp(&self.soc, now);
        if matches!(ask, Ask::Decide | Ask::Plan(_) | Ask::Step(..)) && !text.is_empty() {
            self.soc.p_mut(id).note(now, text.to_string(), 0.18, vec![]);
        }
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        a.mind.mark.note = a.mind.mark.note.max(now);
        if matches!(ask, Ask::Decide | Ask::Plan(_) | Ask::Step(..)) && !text.is_empty() {
            a.beat(now, Kind::Thought, text, 0, 0.25);
            a.past.keep(Episode::new(now, Sort::Thought, format!("You thought: {text}"), 0.2, vec![]));
        }
        let about = match ask { Ask::Decide => a.now.why.clone(), Ask::Plan(k) | Ask::Lesson(k) => a.mind.wants.aims.iter().find(|x| x.id == *k).map(|x| x.what.clone()).unwrap_or_default(), Ask::Step(k, i) => a.mind.wants.aim(*k).and_then(|x| x.steps.get(*i)).map(|s| s.text.clone()).unwrap_or_default(), Ask::Judge(h) => called(&h.call), _ => String::new() };
        a.think(Thought { n: 0, t: now, at, what: ask.name().into(), about, text: text.to_string(), did, secs, used: r.used });
    }

    // ------------------------------------------------------------- the player speaks with them, and what they would have said anyway

    /// Carry out what one of them has called for while they speak with the player.
    pub(crate) fn acts_in_talk(&mut self, id: Id, r: &Reply, kit: &[&'static Tool], turns: &mut Vec<Turn>, talk: &mut Parley) -> bool {
        if r.calls.is_empty() {
            return false;
        }
        let mut t = Turn::new(Who::Assistant, r.text.clone());
        t.calls = r.calls.iter().take(8).cloned().collect();
        turns.push(t);
        let mut did = vec![];
        for c in r.calls.iter().take(8) {
            let mut c = c.clone();
            super::deeds::mend(&mut c, kit);
            // (whoever stands before somebody has them to think twice for: what they are about to do is said to them, and may be answered)
            let (out, _, _) = self.does_it(id, &mut c, kit, &mut Some(&mut *talk), &Ask::Answer(PLAYER));
            did.push((called(&c), out.clone()));
            let mut a = Turn::new(Who::Tool, out);
            a.reply_to = c.id.clone();
            turns.push(a);
        }
        self.write_down(id, &Ask::Answer(PLAYER), "", did, r, 0.0);
        true
    }
    /// They have spoken with the player, and it is over: that is something to think about.
    pub(crate) fn has_spoken_with_you(&mut self, t: &Parley) -> bool {
        let id = t.with;
        if !self.brain.agents.on(id) || !t.said.iter().any(|x| x.0) {
            return false;
        }
        let now = self.soc.clock.t;
        let n = short(&self.soc, id, PLAYER);
        let place = self.lot_of(id);
        let all = t.said.iter().rev().take(14).rev().map(|(m, x)| format!("{}: \"{}\"", if *m { n.as_str() } else { "you" }, super::super::wire::one_line(x, 120))).collect::<Vec<_>>().join(" ");
        let text = format!("You talked with {n}{}. {all}", if t.phone { " over the handset" } else { "" });
        self.soc.p_mut(id).note(now, super::super::wire::one_line(&format!("Spoke with {n}. {all}"), 400), 0.4, vec![PLAYER]);
        let Some(a) = self.brain.agents.get_mut(id) else { return false };
        a.past.keep(Episode::new(now, Sort::Said, text, 0.42, vec![PLAYER]).at(place));
        a.now.rest = 0.0;
        a.stir(1.0, &format!("You have just finished speaking with {n}. If you have promised something, or have been asked for something, or mean to do something about it, see to it now."));
        true
    }
    /// Somebody whose mind is a model's is about to say something that the world has put in their mouth. True, if they are looking for words of their own for it.
    pub(crate) fn finds_the_words(&mut self, id: Id, to: Id, sense: &str) -> bool {
        if !self.brain.agents.on(id) || !self.brain.awake() || self.brain.wording(id) || !self.brain.room_for_thought() || self.brain.agents.get(id).is_some_and(|a| a.now.talk.is_some()) {
            return false;
        }
        self.ask_them(id, Ask::Words(to, sense.to_string()))
    }
    fn says_plainly(&mut self, id: Id, to: Id, words: &str) {
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut l) = self.live[i].take() else { return };
        if self.soc.p(id).alive() && self.soc.p(id).body.conscious() && !matches!(l.react, React::Down { .. }) {
            self.speak(&mut l, to, words.to_string(), 0.5);
        }
        self.live[i] = Some(l);
    }
    /// What goes through them, in words, for whoever can hear it (`Aim::Muse`): what they last thought, if that was only now.
    pub(crate) fn last_thought(&self, id: Id) -> Option<String> {
        let a = self.brain.agents.get(id).filter(|a| a.conf.on)?;
        a.mind.lately.iter().rev().find(|b: &&Beat| b.kind == Kind::Thought && self.soc.clock.t - b.t < 40.0).map(|b| b.text.clone())
    }
    /// For a test, or for whoever cannot wait: something that wants thinking about, now.
    pub fn set_thinking(&mut self, id: Id, why: &str) {
        if let Some(a) = self.brain.agents.get_mut(id) {
            a.now.rest = 0.0;
            a.stir(1.2, why);
        }
    }
    /// What they are about, for whoever looks on.
    pub fn run_of(&self, id: Id) -> Option<&Run> {
        self.brain.agents.get(id)?.now.run.as_ref()
    }
}

/// A call, as it would be written.
pub fn called(c: &Call) -> String {
    let args = c.args.as_object().map_or(String::new(), |m| m.iter().filter(|(_, v)| !v.is_null() && v.as_str() != Some("")).map(|(k, v)| format!("{k}: {}", v.as_str().map_or_else(|| if let Some(l) = v.as_array() { l.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" / ") } else { v.to_string() }, str::to_string))).collect::<Vec<_>>().join(", "));
    super::super::wire::one_line(&format!("{}({args})", c.name), 260)
}
/// "a new roof, because it drips": what, and why.
fn because(t: &str) -> (String, String) {
    let t = t.trim().trim_matches('"').trim_end_matches('.');
    for m in [", because of ", ", because ", " because of ", " because ", " | ", "; ", " - "] {
        if let Some((a, b)) = t.split_once(m) {
            if a.split_whitespace().count() > 1 {
                return (a.trim().trim_start_matches("I want to ").trim_start_matches("to ").to_string(), b.trim().to_string());
            }
        }
    }
    (t.trim_start_matches("I want to ").trim_start_matches("to ").to_string(), String::new())
}
fn capital(t: &str) -> String {
    t.split(' ').map(cap).collect::<Vec<_>>().join(" ")
}
/// Lines that begin with a word and a colon: the word, and what follows, over as many lines as it takes.
pub fn labelled(t: &str) -> Vec<(String, String)> {
    const HEADS: &[&str] = &["me", "aim", "want", "drop", "done", "learnt", "learned", "lesson", "tomorrow", "today", "plan", "now", "mind"];
    let mut v: Vec<(String, String)> = vec![];
    for l in t.lines() {
        let l = l.trim().trim_start_matches(['*', '-', '#', '•', ' ']).trim();
        if l.is_empty() {
            continue;
        }
        let head = l.split_once(':').map(|(h, r)| (h.trim().trim_matches(['*', ' ', '_']).to_lowercase(), r.trim().trim_start_matches(['*', ' ']).to_string()));
        match head {
            Some((h, r)) if HEADS.contains(&h.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ')) => v.push((h.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ').to_string(), r)),
            Some((h, r)) if h.starts_with("about ") && h.len() < 60 => v.push((h, r)),
            _ => if let Some(x) = v.last_mut() { if !x.1.is_empty() { x.1.push(' '); } x.1.push_str(l.trim_matches('*')); },
        }
    }
    v
}
/// Several sentences, without what a model puts round them.
fn clean_long(t: &str) -> String {
    let t = t.trim().trim_matches('"').replace("**", "");
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_with_a_word_before_them() {
        let v = labelled("**ME:** I bake. I have always baked,\nand I will not stop.\nAIM: a second oven, because the first one is cracked\nAIM 2: speak to my brother again\nABOUT Toma Harl: he talks too much\nTOMORROW: ask Toma at 9 about the oven; bake until noon\n\nDROP: #4, it is over");
        assert_eq!(v.len(), 6, "{v:?}");
        assert_eq!(v[0], ("me".into(), "I bake. I have always baked, and I will not stop.".into()));
        assert_eq!((v[2].0.as_str(), v[3].0.as_str()), ("aim", "about toma harl"));
        assert_eq!(because(&v[1].1), ("a second oven".into(), "the first one is cracked".into()));
        assert!(labelled("I am tired and want to go home.").is_empty());
    }
}
