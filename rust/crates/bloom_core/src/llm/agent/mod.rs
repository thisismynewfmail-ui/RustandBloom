//! Somebody whose whole mind is a language model's: **True LLM Mode**, for one person at a time.
//!
//! It is switched on for them by themselves ([`Stage::awaken`]), and off again, and it is off to begin with. Whoever it is on for goes on
//! living the life they had: the same needs pull at them, the same network leans on them, the same body carries them about, and when nobody
//! answers they are who they always were. That is the one half, and it never waits (*instinct*: `life::mind`). The other half is slower and
//! has words for things (*the mind*: everything in here). It is told what has happened, what they want and owe and remember and what
//! pulls at them; and it says what they do about it, and that is what they do.
//!
//! | | |
//! |---|---|
//! | `heed` | what reaches them, and how much of it wants thinking about |
//! | `past` | what they remember, and what comes back when |
//! | `aims` | what they want, the steps to it, what is owed, what has been set going |
//! | `ground` | plain words tied to people, houses and hours there really are, and what speaks against it |
//! | `sheet` | what is laid before the model: all of it, as much as there is room for, and what goes first |
//! | `cycle` | what they are asked and when, and what is done with the answer: decide, plan, do, judge, look back, wander |
//! | `errands` | carrying a plan out step by step, whether anybody is looking or not |
//! | `deeds` | what they can do beyond what anybody with a model can, and the setting right of calls that were nearly right |
//! | `speech` | talk between them and others, in turns |
//! | `keep` | their folder: `agent_npcs` |
//!
//! What they come to by thinking goes back into the person: into their journal, their ties, their habits, their plans. So it stays with them
//! when the model is taken away again, and when it comes back it finds what has become of them meanwhile ([`heed`]).

pub mod aims;
pub mod cycle;
pub mod deeds;
pub mod errands;
pub mod ground;
pub mod heed;
pub mod keep;
pub mod past;
pub mod sheet;
pub mod speech;
#[cfg(test)]
mod tests;

use crate::life::person::{Id, *};
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::time::HOUR;
use aims::Wants;
use cycle::Ask;
use past::Past;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;

/// How it is switched for one of them. It stands in their folder as `config.json`, and whoever likes may change it there while the world
/// is not open.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Conf {
    /// True LLM Mode
    pub on: bool,
    pub id: Id,
    pub name: String,
    /// which world they live in: the name of its folder, and its seed
    pub world: String,
    pub seed: u64,
    /// when it was first switched on, and every time since that it was switched
    pub since: f64,
    pub switched: Vec<(f64, bool)>,
    /// how readily they think: 1 as often as there is cause and the model keeps up, 0.5 half as readily
    pub tempo: f32,
    /// whether their thoughts wander when nothing presses
    pub muses: bool,
    /// whether they think twice about what cannot be taken back
    pub judges: bool,
    /// said to them about themselves, over and above what the world knows of them
    pub persona: String,
    /// another model than the one in Settings, if the server has more than one; and how freely it is to speak. Empty, and less than nought:
    /// as in Settings
    pub model: String,
    pub temp: f32,
}
impl Default for Conf {
    fn default() -> Self {
        Conf { on: false, id: 0, name: String::new(), world: String::new(), seed: 0, since: 0.0, switched: vec![], tempo: 1.0, muses: true, judges: true, persona: String::new(), model: String::new(), temp: -1.0 }
    }
}

/// What sort of thing it was that passed through them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// before their eyes, or with them
    #[default]
    Saw,
    /// said to them, or where they could hear it
    Heard,
    Said,
    Thought,
    /// what they did, and what came of it
    Did,
    /// second thoughts
    Judged,
    /// what the hour was, when a good deal of it has gone by
    Time,
}
/// One moment of the stream. It is written the way it is put to them: *Toma said to you: "..."*.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Beat {
    pub t: f64,
    pub kind: Kind,
    pub text: String,
    #[serde(skip_serializing_if = "nought")]
    pub who: Id,
    pub weight: f32,
}
fn nought(i: &Id) -> bool {
    *i == 0
}

/// How words went from one to the other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Via {
    #[default]
    Aloud,
    /// a handset
    Wire,
    Paper,
    /// nobody said it: it was done
    Deed,
}
/// One line of everything that was said by them, to them and round them, and of what passed between them and others otherwise. Names are
/// written out, for whoever reads the file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Line {
    /// lines are counted from one, and no number is given twice
    pub n: u64,
    pub t: f64,
    /// the same, as it stands on a clock
    pub at: String,
    pub place: String,
    pub by: Id,
    pub name: String,
    #[serde(skip_serializing_if = "nought")]
    pub to: Id,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub to_name: String,
    pub text: String,
    pub via: Via,
}

/// One thing that went through the model on their account: what it was asked for, what it thought, what it did, and what came of that.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Thought {
    pub n: u64,
    pub t: f64,
    pub at: String,
    pub what: String,
    /// what set it going
    #[serde(skip_serializing_if = "String::is_empty")]
    pub about: String,
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub did: Vec<(String, String)>,
    pub secs: f32,
    pub used: (u32, u32),
}

/// How they stood when they were last looked at: what is otherwise now has happened to them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mark {
    pub t: f64,
    /// how far their journal has been read
    pub note: f64,
    /// and which of what they know of others has been taken in
    pub deeds: Vec<u64>,
    pub words: f64,
    pub role: String,
    pub post: Option<(u16, u16)>,
    pub home: Option<(u16, u16)>,
    pub town: u16,
    pub partner: Id,
    pub children: usize,
    pub coins: f32,
    pub owner: Id,
    pub alive: bool,
    pub parts: u8,
}

/// So many of each, all told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tally {
    pub asked: u32,
    pub read: u64,
    pub written: u64,
    pub plans: u32,
    pub done: u32,
    pub failed: u32,
    /// how often they thought twice, and thought better of it
    pub twice: u32,
    pub better: u32,
    /// seconds an answer has lately taken
    pub secs: f32,
}

/// The mind itself, as it stands: `mind.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mind {
    /// as of when
    pub t: f64,
    /// who they are, as they would tell it themselves
    pub story: String,
    pub wants: Wants,
    /// what they have made up their minds about people
    pub views: BTreeMap<Id, Vec<(f64, String)>>,
    /// what there is before them now, moment by moment
    pub lately: VecDeque<Beat>,
    /// and what came before that, in short
    pub gist: String,
    /// the last day they looked back on, and the last night they dreamt in
    pub day: i64,
    pub night: i64,
    pub mark: Mark,
    pub tally: Tally,
    /// it is over, and how
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended: Option<(f64, String)>,
}

/// What is only true for as long as the world is open.
#[derive(Default)]
pub struct Now {
    /// what has gone out and not come back: what they were asked, and how many real seconds ago
    pub asked: Option<Ask>,
    pub waits: f32,
    pub since: Option<std::time::Instant>,
    /// real seconds until they may be asked something that can wait
    pub rest: f32,
    /// how much has gathered that wants thinking about, and what most of all
    pub stir: f32,
    pub why: String,
    pub loudest: f32,
    /// how long nothing has, in game minutes, since the last thought
    pub idle: f64,
    /// the step they are about
    pub run: Option<errands::Run>,
    /// whoever they are speaking with
    pub talk: Option<speech::Exchange>,
    /// what they have tried of late, and how it went
    pub tried: VecDeque<deeds::Tried>,
    /// tools they have asked for
    pub more: Vec<&'static str>,
    /// something that waits for second thoughts
    pub weighed: Vec<(u64, f64)>,
    /// whom they have already remarked on, and when
    pub met: Vec<(Id, f64)>,
    pub errand: String,
    pub react: String,
    pub low: u16,
    pub heed_t: f32,
    pub mark_t: f32,
    /// what is over, and has not been learnt from yet
    pub lessons: Vec<u32>,
    /// what came back to them for the last question, for whoever looks on
    pub recalled: Vec<String>,
    /// they have to be told who they are, for the first time or again
    pub wake: Option<String>,
    /// letters of theirs that have come to somebody who has no such mind, and have still to be answered; and when the last letters to them came, of which they have been told
    /// already, word for word
    pub mail: Vec<(Id, String)>,
    pub post: Vec<f64>,
}

/// One of them.
#[derive(Default)]
pub struct Agent {
    pub id: Id,
    pub conf: Conf,
    pub mind: Mind,
    pub past: Past,
    pub talk: Vec<Line>,
    pub thoughts: Vec<Thought>,
    pub now: Now,
    /// they have a folder, or are to have one. (Whoever is only being looked in upon has none)
    pub kept: bool,
    /// where it is, once it has been made
    pub dir: Option<std::path::PathBuf>,
    /// how many lines there have ever been in each of the two logs, and up to which they stand in the files
    pub lines: (u64, u64),
    pub filed: Arc<keep::Filed>,
}
/// So many lines of talk, and of thought, are held in the head; the files have all of it.
pub const HELD: usize = 1500;

impl Agent {
    /// How often they are to think, against as often as they could.
    pub fn tempo(&self) -> f32 {
        self.conf.tempo.clamp(0.05, 4.0)
    }
    /// Something passes through them. It is laid before them the next time they are asked anything; and it stirs them, as much as it weighs.
    pub fn beat(&mut self, t: f64, kind: Kind, text: impl Into<String>, who: Id, weight: f32) {
        let text = super::wire::one_line(&text.into(), 420);
        if text.is_empty() || self.mind.lately.iter().rev().take(6).any(|b| b.text == text && t - b.t < 20.0) {
            return;
        }
        // (when a good while has gone by since the last of it, that is said)
        if let Some(l) = self.mind.lately.back().filter(|l| t - l.t > 2.5 * HOUR && l.kind != Kind::Time) {
            let h = (t - l.t) / HOUR;
            self.mind.lately.push_back(Beat { t: t - 0.1, kind: Kind::Time, text: format!("({h:.0} hours go by.)"), who: 0, weight: 0.0 });
        }
        self.mind.lately.push_back(Beat { t, kind, text, who, weight });
    }
    /// It wants thinking about: so much, and why.
    pub fn stir(&mut self, much: f32, why: &str) {
        self.now.stir = (self.now.stir + much).min(3.0);
        if much >= self.now.loudest && !why.is_empty() {
            (self.now.loudest, self.now.why) = (much, why.to_string());
        }
    }
    pub fn calm(&mut self) {
        (self.now.stir, self.now.loudest) = (0.0, 0.0);
        self.now.why.clear();
    }
    /// How they have come to think of somebody. The newest three things are kept.
    pub fn view(&mut self, of: Id, t: f64, text: &str) {
        let text = super::wire::one_line(text, 160);
        if text.is_empty() || of == 0 || of == self.id {
            return;
        }
        let v = self.mind.views.entry(of).or_default();
        v.retain(|x| x.1 != text);
        v.push((t, text));
        if v.len() > 3 {
            v.remove(0);
        }
        if self.mind.views.len() > 160 {
            // (whoever has not been thought of for longest)
            let old = self.mind.views.iter().min_by(|a, b| a.1.last().map_or(0.0, |x| x.0).total_cmp(&b.1.last().map_or(0.0, |x| x.0))).map(|x| *x.0);
            old.map(|i| self.mind.views.remove(&i));
        }
    }
    pub(super) fn log(&mut self, mut l: Line) {
        self.lines.0 += 1;
        l.n = self.lines.0;
        self.talk.push(l);
        // (what does not stand in the file yet is held for as long as anybody could be expected to)
        if self.talk.len() > HELD + 200 && (self.talk[199].n <= self.filed.talk.load(Relaxed) || self.talk.len() > HELD * 6) {
            self.talk.drain(..200);
        }
    }
    pub(super) fn think(&mut self, mut t: Thought) {
        self.lines.1 += 1;
        t.n = self.lines.1;
        self.thoughts.push(t);
        if self.thoughts.len() > HELD + 200 && (self.thoughts[199].n <= self.filed.thoughts.load(Relaxed) || self.thoughts.len() > HELD * 6) {
            self.thoughts.drain(..200);
        }
    }
}

/// Everybody who has ever had a model for a mind, in this world; and whoever is being looked in upon.
#[derive(Default)]
pub struct Roster {
    pub all: BTreeMap<Id, Box<Agent>>,
    /// where their folders are, and which of them belong to this world: by the name of its own folder
    pub home: Option<(std::path::PathBuf, String)>,
    /// whose eyes somebody is looking out of; 0 nobody's. They come first
    pub watched: Id,
    /// until everybody is looked at again, real seconds
    pub t: f32,
}
impl Roster {
    /// Is a model to be this one's mind?
    pub fn on(&self, id: Id) -> bool {
        self.all.get(&id).is_some_and(|a| a.conf.on && a.mind.ended.is_none())
    }
    pub fn any(&self) -> bool {
        self.all.values().any(|a| a.conf.on && a.mind.ended.is_none())
    }
    pub fn get(&self, id: Id) -> Option<&Agent> {
        self.all.get(&id).map(|a| &**a)
    }
    pub fn get_mut(&mut self, id: Id) -> Option<&mut Agent> {
        self.all.get_mut(&id).map(|a| &mut **a)
    }
    /// Whoever takes note of what goes on round them.
    pub fn heeding(&self) -> Vec<Id> {
        self.all.values().filter(|a| a.mind.ended.is_none() && (a.conf.on || a.id == self.watched)).map(|a| a.id).collect()
    }
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
}

/// The name of a place, for whoever reads a file: a house, or a street, or the open country.
pub fn place_name(s: &Society, at: [f32; 3]) -> String {
    let (x, z) = (at[0].floor() as i32, at[2].floor() as i32);
    let town = s.land.town_at(x, z).map(|t| s.land.history.places[t.place as usize].name.clone());
    let lot = s.land.lot_at(x, z).and_then(|l| s.lots.get(&l)).map(|f| f.name.clone()).filter(|n| !n.is_empty());
    match (lot, town) {
        (Some(l), Some(t)) => format!("{l}, {t}"),
        (None, Some(t)) => format!("the streets of {t}"),
        _ => "the open country".into(),
    }
}
/// The hour, as it stands in their files.
pub fn stamp(s: &Society, t: f64) -> String {
    let mut c = s.clock;
    c.t = t;
    format!("{}, {}", c.date(), c.clock())
}

/// Why somebody cannot have one.
fn unfit(s: &Society, id: Id) -> Option<String> {
    let Some(q) = s.people.get(id as usize).filter(|_| id > PLAYER && id < crate::life::beast::BEAST0) else { return Some("That is nobody who could have one.".into()) };
    if !q.alive() {
        return Some(format!("{} is dead. There is nobody in there any more.", q.given));
    }
    if q.age(&s.clock) < 6.0 {
        return Some(format!("{} is too small to think in words.", q.given));
    }
    None
}

impl Stage {
    /// True LLM Mode, for this one: on or off. The first time, they get a folder, and what they can remember of their life so far; every time
    /// after that they are told what has happened to them meanwhile. What came of it, in a sentence.
    pub fn awaken(&mut self, id: Id, on: bool) -> Result<String, String> {
        if on {
            if let Some(e) = unfit(&self.soc, id) {
                return Err(e);
            }
        }
        let now = self.soc.clock.t;
        let given = self.soc.p(id).given.clone();
        if !on {
            let Some(a) = self.brain.agents.get_mut(id).filter(|a| a.conf.on) else { return Ok(format!("{given} thinks for themselves already.")) };
            a.conf.on = false;
            a.conf.switched.push((now, false));
            a.now = Now::default();
            // (whatever they had set about goes on being what they mean to do: it is written with the person)
            self.leave_it_to_them(id);
            self.take_mark(id);
            self.brain.forget_asking(id);
            self.file_one(id);
            return Ok(format!("{given} goes on by themselves. What they remember is kept."));
        }
        let first = self.brain.agents.get(id).is_none_or(|a| !a.kept || a.conf.since <= 0.0);
        if self.brain.agents.on(id) {
            return Ok(format!("{given} has a model for a mind already."));
        }
        let (name, seed) = (self.soc.p(id).name(), self.soc.seed);
        let world = self.brain.agents.home.as_ref().map_or(String::new(), |h| h.1.clone());
        let a = self.brain.agents.all.entry(id).or_insert_with(|| Box::new(Agent { id, ..Default::default() }));
        a.kept = true;
        (a.conf.on, a.conf.id, a.conf.name, a.conf.seed) = (true, id, name.clone(), seed);
        if !world.is_empty() {
            a.conf.world = world;
        }
        if a.conf.since <= 0.0 {
            a.conf.since = now;
        }
        a.conf.switched.push((now, true));
        if a.conf.switched.len() > 60 {
            a.conf.switched.remove(0);
        }
        a.mind.ended = None;
        a.now.rest = 0.0;
        if first {
            self.first_light(id);
        } else {
            self.come_back_to(id);
        }
        self.brain.rouse();
        self.file_one(id);
        Ok(if first { format!("A model is {name}'s mind from now on. {}", if self.brain.agents.home.is_some() { "There is a folder for them." } else { "They have a folder as soon as the world is saved." }) } else { format!("A model is {name}'s mind again, and remembers.") })
    }

    /// Why this one cannot have a model for a mind; nothing, if they can.
    pub fn no_mind_for(&self, id: Id) -> Option<String> {
        unfit(&self.soc, id)
    }

    /// Somebody is to be looked in upon who may never have had a model for a mind: what goes on round them is written down for as long as that
    /// lasts, and kept only if they are switched on.
    pub fn look_in_upon(&mut self, id: Id) {
        let was = std::mem::replace(&mut self.brain.agents.watched, id);
        if was != 0 && was != id && self.brain.agents.get(was).is_some_and(|a| !a.kept) {
            self.brain.agents.all.remove(&was);
        }
        if id != 0 && self.brain.agents.get(id).is_none() {
            let name = self.soc.p(id).name();
            self.brain.agents.all.insert(id, Box::new(Agent { id, conf: Conf { id, name, seed: self.soc.seed, ..Default::default() }, ..Default::default() }));
            self.take_mark(id);
        }
    }
}
