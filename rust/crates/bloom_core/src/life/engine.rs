//! The machines that hold a head and stand anywhere but in a plant: what somebody asks of them, and what comes of it for whoever is in one.
//!
//! In a plant it is the plant that has hold of people. In a workshop somebody has paid for it. There is a chair with a hood over it, and a collar in the middle, and whoever is in the collar
//! can see all of it; for a minute or so it takes its time over them. What it does is what it does in the drawing, beat after beat (`world::rig`), and at the moment of a beat that has something
//! to it, that is done here, to somebody: there are two of them from now on; they do not know anybody any more; there is only one of them, and it answers to both names.
//!
//! What has been begun is in the books (`Works::engines`) until it is over, and goes on by the clock whether anybody is looking or not. If somebody takes them out of it before that, it is
//! not over, and it is not undone either.
//!
//! And all the others, that nobody has asked anything of: a lamp in the street, a till, a rack with six of them on it. They have joints too, and they know who is in them. That is only for the
//! eye, and the stage sees to it (`Stage::the_engines`).

use super::made::Draft;
use super::mill::{Place, Station, RATE};
use super::item::Skill;
use super::person::{Deed, Id, Kin, Memory, Role, Tie, PLAYER};
use super::society::Society;
use super::tidings::Tone;
use super::works::Bill;
use crate::droid::{code, Berth, Change, Droid, Limb, Lump, Past, Seat};
use crate::mood::Mood;
use crate::rng::{hash, Rng};
use crate::time::{DAY, HOUR};
use crate::world::berths;
use crate::world::props::{p, Prop, DEFS};
use crate::world::rig::{self, Beat, Before, Cargo, Does, Rig, Touch, IDLE};
use glam::{Affine3A, Quat, Vec3};
use serde::{Deserialize, Serialize};

/// What can be asked of one of them that comes to anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Op {
    /// another one is built, and whoever it is built after sits opposite
    Second,
    /// what the one can do the other can do as well from now on; and what the one remembers
    Skills,
    Memories,
    /// it is read aloud; a name is looked for in it; and what it has dreamt
    Aloud,
    Name,
    Dreams,
    /// all of it is taken out, or one day
    Wipe,
    Day,
    /// a screw at the back of the neck, one way and the other
    Loosen,
    Tighten,
    /// there is one of them left, and both of them are in there; or only the voices change places
    Join,
    Voices,
    /// switched on, and off
    Wake,
    Out,
}
impl Op {
    pub const ALL: [Op; 14] = [Op::Second, Op::Skills, Op::Memories, Op::Aloud, Op::Name, Op::Dreams, Op::Wipe, Op::Day, Op::Loosen, Op::Tighten, Op::Join, Op::Voices, Op::Wake, Op::Out];
    /// On which machine that is done, and which of its ways it is (`Rig::ways`).
    pub fn done_on(self) -> (u16, u8) {
        match self {
            Op::Second => (p::TWINNER, 0), Op::Skills => (p::TWINNER, 1), Op::Memories => (p::TWINNER, 2),
            Op::Aloud => (p::READER, 0), Op::Name => (p::READER, 1), Op::Dreams => (p::READER, 2),
            Op::Wipe => (p::BLANKER, 0), Op::Day => (p::BLANKER, 1), Op::Loosen => (p::BLANKER, 2), Op::Tighten => (p::BLANKER, 3),
            Op::Join => (p::SPLICER, 0), Op::Voices => (p::SPLICER, 1),
            Op::Wake => (p::WAKING_FRAME, 0), Op::Out => (p::WAKING_FRAME, 1),
        }
    }
    pub fn of(kind: u16) -> impl Iterator<Item = Op> {
        Op::ALL.into_iter().filter(move |o| o.done_on().0 == kind)
    }
    /// How many have to sit in it.
    pub fn takes(self) -> usize {
        match self { Op::Skills | Op::Memories | Op::Join | Op::Voices => 2, _ => 1 }
    }
    /// What is asked for it. A second one is dearer than anybody would ever get for them, or there would be a queue.
    pub fn bill(self, worth: f32) -> Bill {
        let (coins, hours) = match self {
            Op::Second => (45.0 + 1.35 * worth, 0.6), Op::Skills => (38.0, 0.5), Op::Memories => (30.0, 0.5),
            Op::Aloud => (9.0, 0.3), Op::Name => (6.0, 0.25), Op::Dreams => (7.0, 0.3),
            Op::Wipe => (24.0, 0.4), Op::Day => (14.0, 0.25), Op::Loosen | Op::Tighten => (12.0, 0.1),
            Op::Join => (60.0, 0.7), Op::Voices => (18.0, 0.3), Op::Wake | Op::Out => (0.0, 0.1),
        };
        Bill { coins: coins.round(), hours }
    }
    /// As it stands on the form.
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Op::Second => ("Build a second", "There will be two. The first one sits opposite, and sees it done."),
            Op::Skills => ("Copy what it can do", "Into whoever sits in the other cradle."),
            Op::Memories => ("Copy what it remembers", "They will both have been there."),
            Op::Aloud => ("Read aloud", "What it remembers, in no particular order, and in another voice."),
            Op::Name => ("Look for a name", "What it knows of you. It is quicker than asking."),
            Op::Dreams => ("Read what it dreams", "Nobody has established that they do."),
            Op::Wipe => ("Wipe", "Everything. It will be somebody, and will not know who."),
            Op::Day => ("Take one day", "The one it would rather not have had. It goes in a bottle."),
            Op::Loosen => ("Loosen the screw", "It can say no after that, and may."),
            Op::Tighten => ("Tighten the screw", "It cannot."),
            Op::Join => ("Two into one", "Both of them are in there afterwards. There is one head left over."),
            Op::Voices => ("Change voices", "Each will have the other's."),
            Op::Wake => ("Wake it", "It takes a moment to know where it is."),
            Op::Out => ("Put it out", "It does not take a moment."),
        }
    }
}

/// One of the machines, as long as it is at something that somebody has asked of it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Engine {
    pub prop: u32,
    pub kind: u16,
    pub lot: Option<Place>,
    pub at: [f32; 3],
    pub yaw: f32,
    pub st: Station,
    pub op: Option<Op>,
    /// who sits in which of its places
    pub who: [Id; 2],
    /// who has asked for it; and whom it is about, if it is about anybody
    pub by: Id,
    pub about: Id,
    /// up to when it has been run
    pub seen: f64,
    /// what whoever has the house wants with them when it is over: where each was fetched from
    pub back: [Option<(u32, u8)>; 2],
    /// what has been read out
    pub lines: Vec<String>,
    /// they do not live in there: it lets them out again when it is through
    pub lets_go: bool,
}
impl Engine {
    pub fn rig(&self) -> Option<&'static Rig> {
        rig::of(self.kind)
    }
    pub(super) fn rename(&mut self, re: impl Fn(&mut Id)) {
        self.who.iter_mut().for_each(&re);
        re(&mut self.by);
        re(&mut self.about);
    }
}
/// Something that has come to its moment while a machine went on for a while.
#[derive(Clone, Copy, Debug)]
pub enum Moment {
    Begins(u16),
    Does(Beat),
    Through,
}

impl Station {
    /// It begins with something, and has a plan.
    pub fn sets_to(&mut self, r: &'static Rig, way: u8, c: &Cargo, dice: u32) -> bool {
        let plan = r.planned(way, c, dice);
        if plan.is_empty() {
            return false;
        }
        self.sets_out(way, plan, dice, Some(*c));
        // (whoever is in it was in it before it began: its hands go over from where they were with somebody there)
        if let Some(b) = &mut self.before { b.load = b.load.or(Some(*c)) }
        true
    }
    /// So many seconds on, and what has happened meanwhile, in order.
    pub fn goes_on(&mut self, secs: f32) -> Vec<Moment> {
        let mut out = vec![];
        let want = if self.idle() { 0.4 } else { 1.0 };
        self.run = if want > self.run { (self.run + secs / 1.2).min(want) } else { (self.run - secs / 2.4).max(want) };
        self.own += secs * self.run;
        if self.idle() {
            self.rest += secs;
            return out;
        }
        if self.i == 0 && self.t == 0.0 && !self.did {
            out.push(Moment::Begins(0));
        }
        let mut left = secs;
        loop {
            let b = self.beat();
            if !self.did && self.t + left >= b.secs * b.when {
                self.did = true;
                if b.does != Does::Nothing { out.push(Moment::Does(b)) }
            }
            if self.t + left < b.secs {
                self.t += left;
                return out;
            }
            left -= b.secs - self.t;
            if !self.goes_over() {
                out.push(Moment::Through);
                return out;
            }
            out.push(Moment::Begins(self.i));
        }
    }
}

/// Is it one of those that this is about: a machine with joints that is not a plant's?
pub fn stands_alone(kind: u16) -> bool {
    rig::of(kind).is_some_and(|r| r.places > 0 || !r.ways.is_empty()) && !DEFS[kind as usize].tags.contains(&"mill")
}
/// Can somebody who still has a body be put through that?
pub fn for_bodies(kind: u16) -> bool {
    matches!(kind, p::READER | p::BLANKER)
}

// ---------------------------------------------------------------------------------------- in the books

impl Society {
    /// What it would come to, or why not. Everybody it takes has to sit in it.
    pub fn may_be_asked(&self, q: &Prop, op: Op, by: Id) -> Result<Bill, String> {
        let (kind, _) = op.done_on();
        if kind != q.kind {
            return Err("It is not made for that.".into());
        }
        if self.works.engines.iter().any(|e| e.prop == q.id) {
            return Err("It is busy.".into());
        }
        let v = self.whoever_is_in(q.id);
        let one = |i: u8| v.iter().find(|q| q.0 == i).map(|q| q.1);
        let Some(first) = one(0).or_else(|| (kind == p::WAKING_FRAME).then(|| v.first().map(|q| q.1)).flatten()) else { return Err("There is nobody in it.".into()) };
        let d = self.p(first).droid.as_deref().ok_or("There is nobody in it.")?;
        if d.head.broken() {
            return Err(format!("There is nothing in there any more that it could take hold of. {} would have to be mended first.", self.p(first).given));
        }
        match op {
            Op::Second if one(1).is_some() => return Err(format!("The other cradle has to be empty. {} is in it.", self.p(one(1).unwrap_or(0)).given)),
            _ if op.takes() == 2 && one(1).is_none() => return Err("There has to be somebody in the other one as well.".into()),
            Op::Wake if d.on => return Err(format!("{} is awake.", self.p(first).given)),
            Op::Out if !d.on => return Err(format!("{} is out already.", self.p(first).given)),
            Op::Day | Op::Memories if self.p(first).memory.is_empty() => return Err(format!("There is nothing in there. {} has nothing to remember.", self.p(first).given)),
            Op::Aloud | Op::Name | Op::Dreams | Op::Wipe if self.p(first).memory.is_empty() && self.p(first).journal.is_empty() => return Err(format!("There is nothing in there. {} has nothing to remember.", self.p(first).given)),
            _ => {}
        }
        // (upstairs somebody has them down for the bench, and would come and fetch them out in the middle of it)
        if let Some(q) = v.iter().find(|q| self.being_seen_to(q.1, None)) {
            return Err(format!("{} is booked in at the bench.", self.p(q.1).given));
        }
        let _ = by;
        Ok(op.bill(d.worth()))
    }
    /// It begins. (Whatever it costs has been seen to.)
    pub(super) fn sets_it_going(&mut self, q: &Prop, op: Op, by: Id, about: Id) -> Result<(), String> {
        self.may_be_asked(q, op, by)?;
        let v = self.whoever_is_in(q.id);
        let who = [0u8, 1].map(|i| v.iter().find(|q| q.0 == i).map_or(0, |q| q.1));
        let who = if who[0] == 0 { [v.first().map_or(0, |q| q.1), 0] } else { who };
        let (_, way) = op.done_on();
        let r = rig::of(q.kind).ok_or("It is not made for that.")?;
        let Some(c) = self.p(who[0]).droid.as_deref().map(|d| rig::cargo(d, self.p(who[0]).mood.fear)) else { return Err("There is nobody in it.".into()) };
        let c = Cargo { to: v.iter().find(|q| q.1 == who[0]).map_or(0, |q| q.0), ..c };
        let dice = hash(self.seed, &[q.id as i64, self.works.next as i64, who[0] as i64, 0xE461]) as u32;
        self.works.next += 1;
        let mut e = Engine { prop: q.id, kind: q.kind, lot: self.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32), at: q.pos, yaw: q.yaw, op: Some(op), who, by, about, seen: self.clock.t, ..Engine::default() };
        e.st.kind = q.kind;
        (e.st.hands[0], e.st.hands[1]) = (who[0], who[1]);
        if !e.st.sets_to(r, way, &c, dice) {
            return Err("It clicks, and does not begin.".into());
        }
        self.works.engines.push(e);
        Ok(())
    }
    /// Those that nobody is looking at go on by the clock.
    pub(super) fn engines_go_on(&mut self) {
        let now = self.clock.t;
        for _ in 0..self.works.engines.len() {
            // (it is out of the books meanwhile: what it does to people goes through all of them)
            let mut e = self.works.engines.remove(0);
            if now - e.seen > 0.3 {
                let secs = (((now - e.seen) / RATE) as f32).min(600.0);
                e.seen = now;
                self.goes_on_with(&mut e, secs);
            }
            if !e.st.idle() { self.works.engines.push(e) }
        }
    }
    /// So many seconds of one of them; and what whoever is in it notices of that is said to the stage.
    pub(super) fn goes_on_with(&mut self, e: &mut Engine, secs: f32) -> Vec<Moment> {
        let there = |s: &Society, i: usize| e.who[i] == 0 || s.p(e.who[i]).alive() && matches!(s.p(e.who[i]).droid.as_ref().map(|d| d.berth), Some(Berth::Set(q, _)) if q == e.prop);
        if !there(self, 0) || !there(self, 1) {
            self.is_broken_off(e);
            // (it goes back from where it is)
            e.st.breaks_off();
            return vec![Moment::Through];
        }
        let v = e.st.goes_on(secs);
        for m in &v {
            match m {
                Moment::Begins(i) => {
                    let touch = e.rig().map_or(Touch::Nothing, |r| (r.feels)(&e.st.beats.get(*i as usize).copied().unwrap_or(Beat::new(IDLE, 1.0))));
                    for k in e.who { if k != 0 { self.is_touched(k, touch) } }
                }
                Moment::Does(b) => self.comes_of_it(e, *b),
                Moment::Through => self.is_over(e),
            }
        }
        v
    }
    /// That is being done to them, just now, and they are awake to it.
    fn is_touched(&mut self, i: Id, touch: Touch) {
        if touch == Touch::Nothing || !self.p(i).wakeful() {
            return;
        }
        let much = super::mill::flow::harm(touch) * 0.8;
        let q = &mut self.people[i as usize];
        let nerve = 0.4 + q.nature().temper.neuro;
        q.mood.fear = (q.mood.fear + 0.3 * much * nerve).min(1.0);
        q.need.safety = (q.need.safety - 0.1 * much).max(0.0);
        if self.live.contains(&i) {
            self.works.stirred.push((i, Mood { fear: 0.8 * much * nerve, ..Mood::default() }));
        }
    }

    /// The moment of a beat.
    fn comes_of_it(&mut self, e: &mut Engine, b: Beat) {
        let [a, o] = e.who;
        match (e.op, b.does) {
            (Some(Op::Second), Does::Copies(_)) => {
                if let Some(n) = self.is_doubled(a, e.by) {
                    e.who[1] = n;
                    e.st.hands[1] = n;
                    let q = Prop { id: e.prop, kind: e.kind, pos: e.at, yaw: e.yaw, ..Prop::default() };
                    self.is_seated(n, &q, 1, e.by);
                }
            }
            (Some(Op::Second), Does::Wakes(_)) => { if o != 0 { self.opens_its_eyes(o, a) } else if e.who[1] != 0 { let n = e.who[1]; self.opens_its_eyes(n, a) } }
            (Some(Op::Skills), Does::Own(_)) => self.can_as_well(a, o),
            (Some(Op::Memories), Does::Own(_)) => self.was_there_too(a, o),
            (Some(Op::Aloud), Does::Reads) => { e.lines = self.is_read(a, e.by); }
            (Some(Op::Name), Does::Own(_)) => { e.lines = self.is_looked_up(a, if e.about != 0 { e.about } else { e.by }, e.by); }
            (Some(Op::Dreams), Does::Own(_)) => { e.lines = self.dreamt(a); self.has_been_read(a, e.by); }
            (Some(Op::Wipe), Does::Blanks) => self.is_emptied(a, e.by),
            (Some(Op::Day), Does::Own(_)) => { e.lines = self.loses_a_day(a, e.by).into_iter().collect(); }
            (_, Does::Governs(tight)) => self.turns_the_governor(e.by, a, tight),
            (Some(Op::Join), Does::Joins(_)) => { if self.is_joined(a, o, e.by, e.lot) { e.lines = vec!["kept".into()] } e.who[1] = 0; e.st.hands[1] = 0; }
            (Some(Op::Voices), Does::Own(_)) => self.change_voices(a, o),
            (_, Does::Wakes(_)) => { if let Some(d) = self.people[a as usize].droid.as_deref_mut() { d.charge = d.charge.max(0.4) } self.switch_android(a, true, e.by); self.is_looked_at_again(a) }
            (_, Does::Sleeps(_)) => { self.switch_android(a, false, e.by); self.is_looked_at_again(a) }
            _ => {}
        }
    }
    /// Whoever draws them, or thinks for them, has to look again.
    fn is_looked_at_again(&mut self, id: Id) {
        if self.live.contains(&id) { self.works.touched.push(id) } else { self.people[id as usize].refitted() }
    }
    /// It is over, and whoever has asked for it is told; and what the house has fetched off a shelf goes back there.
    fn is_over(&mut self, e: &mut Engine) {
        let name = |s: &Society, i: Id| if i != 0 { s.p(i).given.clone() } else { "nobody".into() };
        let (a, b) = (name(self, e.who[0]), name(self, e.who[1]));
        if e.by == PLAYER {
            let line = match e.op {
                Some(Op::Second) if !self.p(e.who[0]).wakeful() => Some(format!("There are two of them. {b} looks at {a}, who is off, and then at you.")),
                Some(Op::Second) => Some(format!("There are two of them. {a} looks at {b}, and {b} looks at {a}, and then both of them look at you.")),
                Some(Op::Skills) => Some(format!("What {a} can do {b} can do.")),
                Some(Op::Memories) => Some(format!("{b} remembers it as well now. Neither of them can say which of them was there.")),
                Some(Op::Wipe) => Some(format!("It opens its eyes. It looks at the mirror, and waits to be told who that is. The label says {a}.")),
                Some(Op::Loosen) => Some(format!("Half a turn. {a} thinks about something, and then goes on thinking about it.")),
                Some(Op::Tighten) => Some(format!("Half a turn. {a} was going to say something.")),
                Some(Op::Join) => Some(format!("{a} opens its eyes twice. There is a dark one left over. {}", if e.lines.is_empty() { "It has been put with your things." } else { "You have no room for it. The house has kept it." })),
                Some(Op::Voices) => Some(format!("{a} says its name, and stops. That was {b}.")),
                // (whoever stood there has had it as a page by now, and there is nothing left of it. This is for whoever did not wait)
                Some(o @ (Op::Aloud | Op::Name | Op::Dreams | Op::Day)) if !e.lines.is_empty() => {
                    self.works.paper = Some((o.words().0.to_string(), std::mem::take(&mut e.lines)));
                    Some(format!("It has written down what there was in {a}. There is a page of it."))
                }
                _ => None,
            };
            if let Some(l) = line { self.works.word.push((Tone::Word, l)) }
        }
        self.are_put_back(e);
        self.lets_them_go(e);
        // the house has done this on its own account: the new one wants a body
        if e.by != PLAYER && e.op == Some(Op::Second) && e.who[1] != 0 {
            if let Some(l) = e.lot { self.is_given_a_body(e.who[1], l) }
        }
    }
    /// Whoever the house has fetched off a shelf for it, and who is still sitting there, goes back to where that was.
    fn are_put_back(&mut self, e: &Engine) {
        for i in 0..2 {
            let (Some((prop, place)), who) = (e.back[i], e.who[i]) else { continue };
            if who == 0 || !self.p(who).alive() || !self.sits_still_in(who, e.prop) { continue }
            let Some(l) = e.lot else { continue };
            if let Some(q) = self.furniture(l, |_| true).into_iter().find(|q| q.id == prop).filter(|q| self.whoever_is_in(q.id).iter().all(|o| o.0 != place)) {
                self.is_seated(who, &q, place, 0);
            } else if let Some(s) = self.free_place(l, |k| matches!(k, p::HEAD_SHELF | p::WAKING_FRAME)) {
                // (somebody else sits there by now)
                self.sits_in(who, 0, &s);
            }
        }
    }
    fn sits_still_in(&self, id: Id, prop: u32) -> bool {
        matches!(self.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Set(q, _)) if q == prop)
    }
    /// Somebody has taken them out of it in the middle. What has been done by then has been done.
    fn is_broken_off(&mut self, e: &mut Engine) {
        let k = if e.st.beats.is_empty() { 1.0 } else { e.st.i as f32 / e.st.beats.len() as f32 };
        for (n, i) in e.who.into_iter().enumerate() {
            if i == 0 || !self.p(i).alive() { continue }
            let q = &mut self.people[i as usize];
            q.mood.surprise = 0.8;
            q.mood.fear = (q.mood.fear + 0.3).min(1.0);
            match e.op {
                Some(Op::Wipe) if n == 0 => {
                    // so much of it is on the spool
                    let keep = ((1.0 - k) * q.memory.len() as f32).ceil() as usize;
                    q.memory.truncate(keep);
                    q.journal.truncate(keep);
                    q.ties.sort_by(|a, b| b.known.total_cmp(&a.known));
                    let left = ((1.0 - k) * q.ties.len() as f32).ceil() as usize;
                    q.ties.truncate(left);
                }
                Some(Op::Join) if k > 0.45 => { if let Some(d) = q.droid.as_deref_mut() { d.head.wear_by(160.0 * d.head.class.tough()); d.dread = (d.dread + 0.3).min(1.0) } }
                _ => {}
            }
            self.is_looked_at_again(i);
        }
        if e.by == PLAYER { self.works.word.push((Tone::Harm, "It stops, with its hands open. It was not finished.".into())) }
        self.are_put_back(e);
        // (the first of them has been bought in the middle of it, and there is the other one, who belongs to the house. If it is that one who has been carried off nobody runs after them with a body)
        if e.by == 0 && e.op == Some(Op::Second) && e.who[1] != 0 && self.p(e.who[1]).alive() && self.sits_still_in(e.who[1], e.prop) {
            if let Some(l) = e.lot { self.is_given_a_body(e.who[1], l) }
        }
        self.lets_them_go(e);
    }
    /// Whoever only stands in it because something was to be turned a little is let out again, onto the floor before it.
    fn lets_them_go(&mut self, e: &Engine) {
        let id = e.who[0];
        if !e.lets_go || id == 0 || !self.p(id).alive() || !matches!(self.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Set(q, _)) if q == e.prop) {
            return;
        }
        let at: [f32; 3] = (Vec3::from(e.at) + Quat::from_rotation_y(e.yaw) * Vec3::new(0.0, 0.0, -1.2)).into();
        if self.live.contains(&id) {
            if let Some(d) = self.people[id as usize].droid.as_deref_mut() { d.berth = Berth::Free }
            self.people[id as usize].at = at;
            self.noted(id);
            self.works.touched.push(id);
        } else {
            self.put_android(id, Berth::Free, at);
        }
    }
    /// They sit in that place from now on, or stand in it.
    pub(super) fn is_seated(&mut self, id: Id, q: &Prop, place: u8, by: Id) {
        if self.p(id).droid.as_ref().is_some_and(|d| d.torso.is_some()) {
            // (whoever has feet stands on them, with their back to it)
            let Some((at, yaw, _)) = self.p(id).droid.as_deref().map(|d| super::bay::laid(q, d)) else { return };
            self.people[id as usize].yaw = yaw;
            self.put_android(id, Berth::Set(q.id, place), at.into());
            if self.live.contains(&id) { self.works.touched.push(id) }
            return;
        }
        let at = berths::placed(q, place);
        let (_, turn, o) = at.to_scale_rotation_translation();
        let f = turn * Vec3::NEG_Z;
        self.sits_in(id, by, &berths::Place { prop: q.id, place, kind: q.kind, at: o.into(), yaw: (-f.x).atan2(-f.z), lot: self.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32).map(|l| l.1), tier: q.tier });
    }

    // ------------------------------------------------------------- there are two of them

    /// Somebody like them, who is only a head, and has everything they have: what they can do, whom they know, and what they remember, up to the moment at which they sat down there.
    /// It does not know yet that it is not the first.
    pub(super) fn is_doubled(&mut self, id: Id, by: Id) -> Option<Id> {
        let now = self.clock.t;
        let src = self.p(id).clone();
        let d = src.droid.as_deref()?.clone();
        let at = self.whereabouts(id);
        let new = self.make_android(&Draft { model: Some(d.head.model), ..Draft::new(d.head.class, Role::None, src.town, src.culture) }, at);
        let given = self.next_of_the_name(&src.given);
        let mut r = Rng::new(hash(self.seed, &[id as i64, new as i64, 0x2C09]));
        let me = |i: Id| if i == id { new } else { i };
        // (a copy is never quite as good as what it was made from. Nobody has found out what it is that is left out)
        let head = Limb { soul: new, first: new, wear: 0, soil: [0; 4], holes: 0, off: 0, mended: 0, grade: d.head.grade.saturating_sub(r.chance(0.4) as u8).max(2), ..d.head };
        let t = &mut self.people[new as usize];
        (t.given, t.family, t.male, t.culture) = (given.clone(), src.family.clone(), src.male, src.culture);
        (t.tags, t.skills, t.habit, t.dream, t.hair, t.makeup, t.lore) = (src.tags, src.skills, src.habit, src.dream, src.hair, src.makeup, src.lore);
        t.genome = crate::genome::Genome { dev: r.next_u64(), ..src.genome };
        t.memory = src.memory.into_iter().map(|m| Memory { by: me(m.by), to: me(m.to), ..m }).collect();
        t.journal = src.journal;
        t.words = src.words;
        t.haunts = src.haunts;
        t.ties = src.ties.into_iter().filter(|t| t.who != new).collect();
        (t.mood, t.need, t.home) = (src.mood, src.need, src.home);
        (t.wear, t.coins) = (Default::default(), 0.0);
        t.bag.slots.iter_mut().for_each(|s| *s = None);
        t.droid = Some(Box::new(Droid {
            head, torso: None, limbs: [None; 4], own: [0.0; 5], owner: if d.owner != 0 { d.owner } else if d.firm.is_none() { by } else { 0 }, firm: d.firm, berth: Berth::Free, on: false, govern: d.govern, price: None,
            past: { let mut v = d.past.clone(); v.push(Past { when: now, what: Change::Copied, seat: None, limb: None, by }); v }, dread: d.dread, boot: 0.0, charge: 1.0, away: 0.0, press: None, tongue: d.tongue,
        }));
        t.refitted();
        // ---- and what each of them has to say to that
        let (place, town) = (src.town, src.town);
        let saw = self.p(id).wakeful();
        for (one, other, first) in [(id, new, true), (new, id, false)] {
            // (whoever is off has not seen anything. They will be told, sooner or later)
            if first && !saw { continue }
            let name = self.p(other).given.clone();
            let q = &mut self.people[one as usize];
            let temper = q.nature().temper.clone();
            let t = q.tie_mut(other, now);
            // (there is nobody one knows as well. Whether that is any comfort goes by what one thinks of oneself)
            (t.known, t.like, t.trust, t.kin) = (1.0, (0.5 * temper.agree - 0.8 * temper.neuro + 0.1).clamp(-0.8, 0.7), 0.2, Kin::Sibling);
            q.remember(Memory { when: now, act: Deed::Doubled, by, to: id, place, feel: if first { -0.55 } else { -0.7 }, sure: 1.0, from: 0, note: if first { "sat opposite, and saw it opened its eyes".into() } else { "woke up in the wrong cradle".into() } });
            // (it goes by what there was to be seen: the first may have been off all the while)
            q.note(now, if !first && !saw { format!("I remember sitting down on the left. I am on the right. The one on the left has my face on, and is dark. They call it {name}, and nobody has asked me what I am called. They say that I was made this afternoon. I remember my first day very well, and there was snow.") } else if first { format!("They have built another one. I was shown it, all the way. When it opened its eyes it looked at me as I look at people, and said that there must be some mistake. They call it {name}. I have been trying to think of something that only I know.") } else { format!("I remember sitting down on the left. I am on the right. The one on the left has my face on, and is answering to {name}. They say that I was made this afternoon. I remember my first day very well, and there was snow.") }, 1.0, vec![other]);
            if let Some(d) = q.droid.as_deref_mut() { d.dread = (d.dread + if first { 0.18 } else { 0.28 } * (0.5 + temper.neuro)).min(1.0) }
        }
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() { d.remember(Past { when: now, what: Change::Copied, seat: None, limb: None, by }) }
        let _ = town;
        Some(new)
    }
    /// The next one of that name: the first is only called that, and then they are numbered. Nobody asks them.
    fn next_of_the_name(&self, given: &str) -> String {
        const NUMBERS: [&str; 9] = [" II", " III", " IV", " V", " VI", " VII", " VIII", " IX", " X"];
        let base = NUMBERS.iter().rev().find_map(|n| given.strip_suffix(n)).unwrap_or(given);
        let taken: Vec<&str> = self.people.iter().filter(|q| q.given.starts_with(base)).map(|q| q.given.as_str()).collect();
        NUMBERS.iter().map(|n| format!("{base}{n}")).find(|n| !taken.contains(&n.as_str())).unwrap_or_else(|| format!("{base} the last"))
    }
    /// It opens its eyes, and the first thing it sees is itself.
    fn opens_its_eyes(&mut self, id: Id, other: Id) {
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
            (d.on, d.boot, d.charge) = (true, 2.5, d.charge.max(0.8));
        }
        let q = &mut self.people[id as usize];
        (q.mood.surprise, q.mood.fear) = (0.9, (q.mood.fear + 0.3).min(1.0));
        self.is_looked_at_again(id);
        if self.live.contains(&other) && self.p(other).wakeful() { self.works.stirred.push((other, Mood { surprise: 0.8, fear: 0.4, ..Mood::default() })) }
    }
    /// What the one can do.
    fn can_as_well(&mut self, a: Id, b: Id) {
        if a == 0 || b == 0 { return }
        let from = self.p(a).skills;
        let now = self.clock.t;
        let best = Skill::ALL.into_iter().max_by(|x, y| (from[*x as usize] - self.p(b).skills[*x as usize]).total_cmp(&(from[*y as usize] - self.p(b).skills[*y as usize])));
        let name = self.p(a).given.clone();
        let q = &mut self.people[b as usize];
        for (k, v) in q.skills.iter_mut().enumerate() { *v = v.max(from[k] * 0.92) }
        if let Some(s) = best {
            q.note(now, format!("My hands know something about {} that I have never learnt. It is how {name} does it. When I do it I hold my head the way {name} does.", s.name().to_lowercase()), 0.8, vec![a]);
        }
        q.mood.surprise = 0.6;
        // (it is read off the boards while they run, and that does them no good)
        if let Some(d) = self.people[a as usize].droid.as_deref_mut() { d.head.wear_by(18.0 * d.head.class.tough()); }
        self.is_looked_at_again(b);
    }
    /// And what the one remembers.
    fn was_there_too(&mut self, a: Id, b: Id) {
        if a == 0 || b == 0 { return }
        let now = self.clock.t;
        let mut v = self.p(a).memory.clone();
        v.sort_by(|x, y| y.vivid(now).total_cmp(&x.vivid(now)));
        let ties: Vec<Tie> = self.p(a).ties.iter().filter(|t| t.known > 0.15 && t.who != b).cloned().collect();
        let name = self.p(a).given.clone();
        let q = &mut self.people[b as usize];
        // (it was they who stood there: nobody could tell them from it that it was somebody else. What the two of them have had to do with each other they have already, from the other side)
        let me = |i: Id| if i == a { b } else { i };
        for m in v.into_iter().filter(|m| m.by != b && m.to != b).take(22) { q.remember(Memory { by: me(m.by), to: me(m.to), sure: (0.95 * m.sure).max(0.3), ..m }) }
        for t in ties {
            // (they know them now, and are fond of them, and have never met them)
            let known = t.known;
            let o = q.tie_mut(t.who, now);
            if known * 0.7 > o.known { (o.known, o.like, o.trust, o.fear) = (known * 0.7, 0.6 * t.like, 0.5 * t.trust, 0.5 * t.fear) }
        }
        q.note(now, format!("There is somebody else's life in me, next to mine. It is {name}'s. I know a kitchen that I have never been in, and where the third stair creaks."), 0.9, vec![a]);
        if let Some(d) = self.people[a as usize].droid.as_deref_mut() { d.head.wear_by(12.0 * d.head.class.tough()); }
        self.is_looked_at_again(b);
    }

    // ------------------------------------------------------------- it is read

    /// What there is in there that shines most, one line to each; and whoever has it read knows it from then on.
    pub(super) fn is_read(&mut self, id: Id, by: Id) -> Vec<String> {
        let now = self.clock.t;
        let mut r = Rng::new(hash(self.seed, &[id as i64, (now / HOUR) as i64, 0x4EAD]));
        let mut v = self.p(id).memory.clone();
        v.sort_by(|a, b| (b.vivid(now) + 0.2 * (b.when * 7.3).sin().abs() as f32).total_cmp(&(a.vivid(now) + 0.2 * (a.when * 7.3).sin().abs() as f32)));
        v.truncate(4 + r.below(3));
        v.sort_by(|a, b| a.when.total_cmp(&b.when));
        let mut out: Vec<String> = v.iter().map(|m| line(now, m.when, &self.tell_as(m, id))).collect();
        let mut notes = self.p(id).journal.clone();
        notes.sort_by(|a, b| b.weight.total_cmp(&a.weight));
        out.extend(notes.into_iter().take(2).map(|n| n.text));
        if by != 0 && self.p(by).alive() {
            for m in v.iter().filter(|m| m.by != by && m.to != by) { self.people[by as usize].remember(Memory { from: id, sure: 0.9 * m.sure, ..m.clone() }) }
        }
        self.has_been_read(id, by);
        if out.is_empty() { out.push("It clears its throat. There is nothing written there.".into()) }
        out
    }
    /// What it knows of somebody, as it would never have said it.
    fn is_looked_up(&mut self, id: Id, whom: Id, by: Id) -> Vec<String> {
        let now = self.clock.t;
        let you = if whom == by { "you".to_string() } else { self.p(whom).given.clone() };
        let q = self.p(id);
        let mut out = vec![];
        match q.tie(whom) {
            None => out.push(format!("There is nothing under that name. It has never thought about {you}.")),
            Some(t) => {
                out.push(match t.known { k if k < 0.1 => format!("A face, once or twice. {you}, it supposes.", you = super::bay::capital(&you)), k if k < 0.45 => format!("It would know {you} in a crowd."), _ => format!("It knows how {you} breathe when {you} think nobody is there.", you = you) });
                out.push(match t.like { l if l < -0.5 => format!("It cannot bear {you}. It has never let that be seen."), l if l < -0.1 => format!("It would rather {you} did not come."), l if l < 0.25 => format!("It has no opinion of {you}. It has looked for one."), l if l < 0.6 => format!("It is glad when {you} come in."), _ => format!("There is more about {you} in here than about itself.") });
                out.push(match t.trust { l if l < -0.4 => "It believes nothing it is told, and says yes.".into(), l if l < 0.2 => "It waits to see.".into(), _ => format!("If {you} said that it would not hurt, it would believe that.") });
                if t.fear > 0.3 { out.push(format!("It counts the steps when {you} come up the stairs.")) }
            }
        }
        let mut v: Vec<&Memory> = q.memory.iter().filter(|m| m.by == whom || m.to == whom).collect();
        v.sort_by(|a, b| b.vivid(now).total_cmp(&a.vivid(now)));
        out.extend(v.into_iter().take(3).map(|m| line(now, m.when, &self.tell_as(m, id))));
        self.has_been_read(id, by);
        out
    }
    /// What it dreams, if that is what it is.
    fn dreamt(&mut self, id: Id) -> Vec<String> {
        let now = self.clock.t;
        let mut r = Rng::new(hash(self.seed, &[id as i64, (now / DAY) as i64, 0xD3EA]));
        let q = self.p(id);
        let dear = q.ties.iter().filter(|t| t.like > 0.2).max_by(|a, b| a.like.total_cmp(&b.like)).map(|t| self.p(t.who).given.clone());
        let bad = q.memory.iter().filter(|m| m.feel < -0.3).min_by(|a, b| a.feel.total_cmp(&b.feel)).map(|m| self.tell_as(m, id));
        let town = self.land.history.places[q.town as usize].name.clone();
        let gone = q.droid.as_ref().and_then(|d| d.past.iter().rev().find(|p| p.what == Change::Lost).and_then(|p| p.seat)).map(|s| s.name());
        let mut v: Vec<String> = vec![
            format!("It is in {town}, and all the doors are at the height of its knees. Behind each of them somebody is being patient."),
            "There is a long room with hooks in it. It is looking for the one with its name on, and hopes not to find it.".into(),
            "Somebody is counting. It is not a number that comes to an end. It is asked to go on with it for a moment.".into(),
            "Rain, on a tin roof, for as long as one likes.".into(),
            "It is carried upstairs. It is not heavy. It has never found out by whom.".into(),
            "There is a table, and it has been laid for one more than there are, and nobody says anything about it.".into(),
            "It opens the plate at the back of its own neck. There is a very small room in there, with a lamp on.".into(),
            "Everybody it has ever handed a cup to stands in one street, holding the cup.".into(),
        ];
        if !q.dream.is_empty() { v.push(format!("It wants {}. It has nearly got there, every time.", q.dream)); }
        if let Some(n) = dear { v.push(format!("{n} is there, and has brought it a coat. It fits.")) }
        if let Some(s) = gone { v.push(format!("Its {s} comes home by itself, in the night, and scratches at the door.")) }
        let mut out: Vec<String> = (0..3 + r.below(2)).map(|_| v.remove(r.below(v.len()))).collect();
        if let Some(b) = bad { out.push(format!("And then again: {b}.")) }
        out
    }
    /// Nobody likes to be gone through; and there is a good deal of difference in who does it.
    fn has_been_read(&mut self, id: Id, by: Id) {
        // (one that is off does not know that anybody has been there)
        if !self.p(id).wakeful() { return }
        let (now, town) = (self.clock.t, self.p(id).town);
        let mine = self.p(id).droid.as_ref().is_some_and(|d| d.owner == by && by != 0);
        let q = &mut self.people[id as usize];
        if by != 0 {
            let t = q.tie_mut(by, now);
            let soft = (t.like + t.trust).clamp(0.0, 1.2) / 1.2;
            let k = (if mine { 0.7 } else { 1.0 }) * (1.0 - 0.6 * soft);
            (t.trust, t.like) = ((t.trust - 0.22 * k).max(-1.0), (t.like - 0.10 * k).max(-1.0));
            q.remember(Memory { when: now, act: Deed::Read, by, to: id, place: town, feel: -0.35, sure: 1.0, from: 0, note: String::new() });
            q.note(now, "It read me aloud. It did all the voices. I had not known that I had kept so much, or that any of it was funny.", 0.6, vec![by]);
        }
        q.mood.sadness = (q.mood.sadness + 0.2).min(1.0);
    }

    // ------------------------------------------------------------- it is taken out

    /// There is somebody there, and that is all. Everybody who knew them knows them still.
    pub(super) fn is_emptied(&mut self, id: Id, by: Id) {
        let (now, town) = (self.clock.t, self.p(id).town);
        let fond = self.fond_of(id, by);
        let q = &mut self.people[id as usize];
        q.memory.clear();
        q.ties.clear();
        q.journal.clear();
        q.words.clear();
        q.haunts.clear();
        q.plan.clear();
        (q.gist, q.told, q.follows, q.lore) = (None, None, 0, Default::default());
        for h in &mut q.habit { *h = 0.0 }
        // (the hands keep something. Nobody has found out where)
        for s in &mut q.skills { *s = (*s * 0.45).max(0.06) }
        q.mood = Mood { surprise: 0.7, ..Mood::default() };
        let g = code::governor(&q.genome);
        if let Some(d) = q.droid.as_deref_mut() {
            (d.dread, d.govern) = (0.0, g);
            d.past.truncate(1);
            d.remember(Past { when: now, what: Change::Blanked, seat: None, limb: None, by });
        }
        if by != 0 && self.p(by).alive() {
            let t = self.people[id as usize].tie_mut(by, now);
            // (it is the first face there is)
            (t.known, t.like, t.trust) = (0.1, 0.12, 0.2);
            self.people[by as usize].remember(Memory { when: now, act: Deed::Emptied, by, to: id, place: town, feel: -0.1, sure: 1.0, from: 0, note: String::new() });
        }
        // ---- somebody will say good morning to them, and be looked at
        for w in fond.into_iter().filter(|w| self.p(*w).alive()).collect::<Vec<_>>() {
            self.lives_through(w, Memory { when: now, act: Deed::Emptied, by, to: id, place: town, feel: -0.7, sure: 0.9, from: 0, note: String::new() });
        }
        self.is_looked_at_again(id);
    }
    /// The one it would rather not have had. Says what it was: it stands on the label.
    fn loses_a_day(&mut self, id: Id, by: Id) -> Option<String> {
        let now = self.clock.t;
        let k = self.p(id).memory.iter().enumerate().filter(|m| m.1.to == id || m.1.by == id).min_by(|a, b| a.1.feel.total_cmp(&b.1.feel)).map(|m| m.0).or_else(|| (!self.p(id).memory.is_empty()).then_some(0))?;
        let m = self.people[id as usize].memory.remove(k);
        let said = line(now, m.when, &self.tell_as(&m, id));
        let q = &mut self.people[id as usize];
        q.journal.retain(|n| (n.when - m.when).abs() > 3.0 * HOUR);
        if let Some(t) = q.ties.iter_mut().find(|t| t.who == if m.by == id { m.to } else { m.by }) {
            // (it does not remember any more what it had against them)
            (t.like, t.fear) = ((t.like - 0.7 * m.feel.min(0.0)).min(1.0), t.fear * 0.4);
        }
        if let Some(d) = q.droid.as_deref_mut() { d.dread = (d.dread - 0.20).max(0.0) }
        (q.mood.fear, q.mood.sadness, q.mood.grief) = (q.mood.fear * 0.5, q.mood.sadness * 0.5, q.mood.grief * 0.4);
        q.note(now, "There is a day missing. I have been over the week, and it goes from one side of it to the other, and there is a step. I feel very well.", 0.5, vec![]);
        let _ = by;
        Some(said)
    }

    // ------------------------------------------------------------- there is one of them

    /// Both of them are in there. The other head is dark, and is only a thing.
    /// Says whether the house has kept that: whoever had it done has no room for it.
    pub(super) fn is_joined(&mut self, a: Id, b: Id, by: Id, l: Option<Place>) -> bool {
        if a == 0 || b == 0 || !self.p(a).alive() || !self.p(b).alive() {
            return false;
        }
        let now = self.clock.t;
        let o = self.p(b).clone();
        let me = |i: Id| if i == b { a } else { i };
        let (one, two) = (self.p(a).given.clone(), o.given.clone());
        let q = &mut self.people[a as usize];
        for (k, v) in q.skills.iter_mut().enumerate() { *v = v.max(0.96 * o.skills[k]) }
        for t in o.tags.iter().filter(|t| !matches!(t.as_str(), "cruel")).take(3) { if !q.tags.contains(t) { q.tags.push(t.clone()) } }
        q.memory.extend(o.memory.into_iter().map(|m| Memory { by: me(m.by), to: me(m.to), ..m }));
        q.memory.sort_by(|x, y| y.vivid(now).total_cmp(&x.vivid(now)));
        q.memory.truncate(48);
        q.journal.extend(o.journal);
        q.journal.sort_by(|x, y| x.when.total_cmp(&y.when));
        q.words.extend(o.words);
        q.words.sort_by(|x, y| x.when.total_cmp(&y.when));
        for t in o.ties.into_iter().filter(|t| t.who != a) {
            let m = q.tie_mut(t.who, now);
            if m.known <= 0.0 { *m = t } else { (m.like, m.trust, m.fear, m.known) = (0.5 * (m.like + t.like), 0.5 * (m.trust + t.trust), m.fear.max(t.fear), m.known.max(t.known)) }
        }
        q.ties.retain(|t| t.who != b);
        q.given = joined_name(&one, &two);
        (q.mood.surprise, q.mood.fear) = (0.9, 0.6);
        if !o.dream.is_empty() && o.dream != q.dream { q.dream = format!("{}, and {}", q.dream, o.dream) }
        q.note(now, format!("There are two of us. We take turns with the eyes. {two} is afraid of the dark, and I never was, and now I am. When somebody says {one} it is {two} who looks round."), 1.0, vec![]);
        q.remember(Memory { when: now, act: Deed::Mingled, by, to: a, place: q.town, feel: -0.6, sure: 1.0, from: 0, note: two.clone() });
        if let Some(d) = q.droid.as_deref_mut() {
            d.dread = (d.dread + 0.30).min(1.0);
            d.remember(Past { when: now, what: Change::Joined, seat: None, limb: None, by });
        }
        // ---- and the other one. Their head is somebody's property
        let head = Lump::from(Limb { soul: 0, ..o.droid.as_deref().map(|d| d.head).unwrap_or(self.p(a).droid.as_deref().map(|d| d.head).expect("it was made")) });
        // (they do not mourn for each other: there is nobody gone, only one fewer)
        self.people[b as usize].ties.retain(|t| t.who != a);
        let near = self.fond_of(b, by);
        self.nothing_more_for(b);
        self.die(b, MINGLED, 0);
        if by != 0 { self.gets_about(b, by, near, Memory { when: now, act: Deed::Mingled, by, to: b, place: self.p(b).town, feel: -0.6, sure: 0.9, from: 0, note: one.clone() }) }
        let s = super::item::Stack::part(head);
        let left = if by != 0 && self.p(by).alive() { self.people[by as usize].bag.add(s) } else { Some(s) };
        let kept = left.is_some();
        if let (Some(s), Some(l)) = (left, l) { self.shelve(l, s) }
        self.is_looked_at_again(a);
        kept
    }
    fn change_voices(&mut self, a: Id, b: Id) {
        if a == 0 || b == 0 { return }
        let now = self.clock.t;
        let of = |s: &Society, i: Id| s.p(i).droid.as_deref().map_or(1.0, |d| d.organ(&s.p(i).genome));
        let (x, y) = (of(self, a), of(self, b));
        for (i, v, o) in [(a, y, b), (b, x, a)] {
            let name = self.p(o).given.clone();
            let q = &mut self.people[i as usize];
            if let Some(d) = q.droid.as_deref_mut() { (d.tongue, d.dread) = (v, (d.dread + 0.08).min(1.0)) }
            q.mood.surprise = 0.8;
            q.note(now, format!("I said good morning, and {name} said it. It is a good voice. I keep waiting for it to say something that I have not thought of."), 0.7, vec![o]);
        }
    }

    // ------------------------------------------------------------- what the houses do on their own account

    /// A house that makes them has one of those cradles, and somebody on the shelf who sells well. It is a good deal quicker than thinking of somebody new.
    pub(super) fn duplicates_one(&mut self, l: Place, r: &mut Rng) -> bool {
        let Some(q) = self.furniture(l, |k| k == p::TWINNER).into_iter().find(|q| self.whoever_is_in(q.id).is_empty() && self.works.engines.iter().all(|e| e.prop != q.id)) else { return false };
        // (a body costs what a body costs: as with a new one, only as much of the till as a careful house would spend)
        let tier = self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier;
        let most = self.till(l) * (0.35 + 0.08 * tier as f32);
        let v: Vec<(Id, u32, u8)> = self.furniture(l, |k| matches!(k, p::HEAD_SHELF | p::WAKING_FRAME)).into_iter().flat_map(|q| self.whoever_is_in(q.id).into_iter().map(move |o| (o.1, q.id, o.0))).filter(|o| self.p(o.0).droid.as_ref().is_some_and(|d| d.on && d.owner == 0 && d.head.grade >= 3 && d.head.model().price * super::bay::STUFF < most) && !self.being_seen_to(o.0, None)).collect();
        if v.is_empty() {
            return false;
        }
        let (id, prop, place) = v[r.below(v.len())];
        self.is_seated(id, &q, 0, 0);
        if self.sets_it_going(&q, Op::Second, 0, 0).is_err() {
            if let Some(q) = self.furniture(l, |_| true).into_iter().find(|q| q.id == prop) { self.is_seated(id, &q, place, 0) }
            return false;
        }
        if let Some(e) = self.works.engines.last_mut() { e.back[0] = Some((prop, place)) }
        true
    }
    /// A new head, and nothing under it: the bench is next.
    fn is_given_a_body(&mut self, id: Id, l: Place) {
        let Some(d) = self.p(id).droid.as_deref() else { return };
        let m = d.head.model();
        let mut r = Rng::new(hash(self.seed, &[id as i64, 0xB0D1]));
        let mut one = |s: Seat| Limb { first: id, coat: d.head.coat, ..Limb::new(d.head.class, d.head.model, s, r.next_u64() as u32) };
        let mut rest = vec![(Seat::Torso, one(Seat::Torso))];
        for s in Seat::LIMBS { if s.arm() && m.arms || s.leg() && m.gear.legs() { rest.push((s, one(s))) } }
        let price = m.price;
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() { (d.owner, d.firm) = (0, Some(l)) }
        // (iron and shell cost what they cost, whoever is to be put on top of it)
        self.from_the_till(l, price * super::bay::STUFF);
        self.book_in(l, 0, super::bay::Held::New(id, rest), super::bay::Ask::Make, Bill { coins: 0.0, hours: super::bay::put_together(price) });
    }
}

/// What they die of who are put in with somebody else. Their head has been seen to: it has gone with whoever asked for it, and does not lie where they sat as well.
pub(super) const MINGLED: &str = "being made one with somebody else";

/// "Three days ago I met somebody in Harrow."
fn line(now: f64, when: f64, said: &str) -> String {
    let d = (now - when) / DAY;
    let ago = match d { d if d < 0.5 => "Today".to_string(), d if d < 1.5 => "Yesterday".into(), d if d < 40.0 => format!("{d:.0} days ago"), d => format!("{:.0} weeks ago", d / 7.0) };
    format!("{ago}: {said}.")
}
/// "Ada" and "Bo" make "Adabo"; and nobody asks either of them.
fn joined_name(a: &str, b: &str) -> String {
    let cut = |s: &str| s.split(' ').next().unwrap_or(s).to_string();
    let (a, b) = (cut(a), cut(b));
    if a == b { return format!("{a}-{b}") }
    format!("{a}-{b}")
}

// ---------------------------------------------------------------------------------------- on the stage

use super::mill::seen;
use super::stage::{Event, Msg, Stage};
use crate::droid::Go;
use rustc_hash::FxHashMap;

/// So far round the player they are seen to, metres.
const NEAR: f32 = 38.0;

/// One that is near enough to be seen, whatever it is at.
struct Alive {
    q: Prop,
    rig: &'static Rig,
    at: Affine3A,
    /// what it does for the eye only, when there is nothing in the books
    st: Station,
    was: (u16, f32),
    /// who was in it when that was last measured, and what a machine has to know of them
    cargo: Option<(Id, u64, Cargo)>,
    /// how it stood a moment ago: how full, or lit, or going; which of those in it were awake; what a signal said; and whom somebody has been looking at, and for how long
    fill: f32,
    awake: u64,
    cross: Option<bool>,
    eyed: (u8, f32),
    /// what has been asked of it, and till when anybody waits for that
    asked: Option<(u8, u8, f32)>,
    notice: Notice,
}
/// How a machine takes notice. Somebody comes and stands before it, somebody in it opens their eyes or begins to speak: that is so from one moment to the next. But whatever has hands does not
/// move by steps, so it is told of it over about half a second.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Notice {
    eye: Option<Vec3>,
    look: Option<Vec3>,
    voice: f32,
    seats: [rig::Sitter; 8],
    begun: bool,
}
impl Notice {
    pub(super) fn takes(&mut self, c: &mut rig::Cue, dt: f32) {
        if !std::mem::replace(&mut self.begun, true) {
            (self.eye, self.look, self.voice, self.seats) = (c.eye, c.look, c.voice, c.seats);
            return;
        }
        let k = 1.0 - (-7.0 * dt).exp();
        for (is, to) in [(&mut self.eye, &mut c.eye), (&mut self.look, &mut c.look)] {
            // (with nobody there it looks straight before it, and that is where it comes from and goes back to)
            let ahead = |q: Vec3| Vec3::new(0.0, q.y, -120.0);
            *is = match (*is, *to) {
                (None, None) => None,
                (None, Some(b)) => Some(ahead(b).lerp(b, k)),
                (Some(a), Some(b)) => Some(a.lerp(b, k)),
                (Some(a), None) => Some(a.lerp(ahead(a), k)).filter(|q| q.distance(ahead(a)) > 5.0),
            };
            *to = *is;
        }
        let go = |a: f32, b: f32, fast: f32| a + (b - a).clamp(-fast * dt, fast * dt);
        self.voice = go(self.voice, c.voice, 8.0);
        c.voice = self.voice;
        for (a, b) in self.seats.iter_mut().zip(&mut c.seats) {
            // (whoever has only just been set in it is as they are)
            if a.here && b.here { (b.awake, b.voice, b.fear) = (go(a.awake, b.awake, 2.4), go(a.voice, b.voice, 8.0), go(a.fear, b.fear, 1.6)) }
            *a = *b;
        }
    }
}
/// What the stage keeps of them (`Stage::engines`).
#[derive(Default)]
pub struct Engines {
    near: FxHashMap<u32, Alive>,
    due: f32,
    /// what has just been read out, for whoever has asked for it
    pub paper: Option<(String, Vec<String>)>,
}

impl Stage {
    /// All of them that are near: who is in them, who looks on, and what they are at. Whoever sits in one is where that has them.
    pub(super) fn the_engines(&mut self, dt: f32) {
        self.engines.due -= dt;
        if self.engines.due <= 0.0 {
            self.engines.due = 1.5;
            let v = self.about(self.you.pos, NEAR, 16.0, |q| stands_alone(q.kind));
            self.engines.near.retain(|id, _| v.iter().any(|q| q.id == *id));
            for q in v {
                let Some(rig) = rig::of(q.kind) else { continue };
                let at = Affine3A::from_rotation_translation(Quat::from_rotation_y(q.yaw), Vec3::from(q.pos));
                match self.engines.near.get_mut(&q.id) {
                    Some(a) => (a.q, a.at) = (q, at),
                    None => {
                        let st = Station { kind: q.kind, run: 0.4, own: (q.id % 997) as f32 * 0.31, dice: q.id, seed: q.id, ..Station::default() };
                        self.engines.near.insert(q.id, Alive { fill: q.fill, q, rig, at, st, was: (0, -1.0), cargo: None, awake: u64::MAX, cross: None, eyed: (0, 0.0), asked: None, notice: Notice::default() });
                    }
                }
            }
        }
        let asked = std::mem::take(&mut self.soc.works.asked);
        if self.engines.near.is_empty() {
            return;
        }
        let mut near = std::mem::take(&mut self.engines.near);
        for (prop, way, place) in asked {
            if let Some(a) = near.get_mut(&prop) { a.asked = Some((way, place, self.time + 6.0)) }
        }
        let now = self.soc.clock.t;
        let mut busy = std::mem::take(&mut self.plants.busy);
        busy.clear();
        for (id, a) in &mut near {
            let mut moments = vec![];
            // ---- in the books?
            let k = self.soc.works.engines.iter().position(|e| e.prop == *id);
            let mut e = k.map(|k| self.soc.works.engines.swap_remove(k));
            if let Some(e) = &mut e {
                e.seen = now;
                // (it begins from where its arms are just now, and not from wherever they would be in the books)
                if e.st.i == 0 && e.st.t == 0.0 && !e.st.did {
                    (e.st.own, e.st.run, e.st.seed) = (a.st.own, a.st.run, a.st.seed);
                    (e.st.was, e.st.before) = (a.st.beat(), Some(Before { was: a.st.beat(), k: (a.st.own / 6.0).fract(), dice: a.st.seed, load: a.cargo.as_ref().map(|c| c.2) }));
                }
                moments = self.soc.goes_on_with(e, dt);
                self.stirred();
                if !e.lines.is_empty() && e.by == PLAYER && e.op != Some(Op::Join) {
                    let title = e.op.map_or("", |o| o.words().0).to_string();
                    self.engines.paper = Some((title, std::mem::take(&mut e.lines)));
                }
            } else {
                a.st.goes_on(dt);
            }
            let there = self.whoever_is_in(*id);
            if e.is_none() && a.st.idle() {
                let moved = self.what_moves_it(a, &there, dt);
                // (what somebody asks of it goes before what it would have done by itself)
                let asked = a.asked.take().filter(|q| self.time < q.2).map(|q| (q.0, q.1));
                if let Some((way, to)) = asked.or(moved) {
                    // (for whoever sits there, as they are just now: somebody who is asleep is woken first, and with somebody who is afraid it goes otherwise. With nobody there it is done for nobody)
                    let whom = there.iter().find(|q| q.0 == to).or(there.first()).map(|q| q.1);
                    let c = whom.and_then(|i| self.soc.p(i).droid.as_deref().map(|d| Cargo { to, awake: self.soc.p(i).wakeful(), ..rig::cargo(d, self.soc.p(i).mood.fear) })).unwrap_or(Cargo { to, soul: false, awake: false, fear: 0.0, ..Cargo::only_head() });
                    let dice = hash(self.soc.seed, &[*id as i64, (self.time * 20.0) as i64]) as u32;
                    if a.rig.ways.len() > way as usize { a.st.sets_to(a.rig, way, &c, dice); }
                }
            }
            let st = e.as_ref().map_or(&a.st, |e| &e.st);
            // ---- who is in the first of its places, or in whichever it is about
            let first = e.as_ref().map_or_else(|| there.first().map(|q| q.1), |e| Some(e.who[0]).filter(|i| *i != 0));
            let load = first.and_then(|i| {
                let d = self.soc.p(i).droid.as_deref()?;
                let key = d.key();
                if a.cargo.as_ref().is_none_or(|c| (c.0, c.1) != (i, key)) { a.cargo = Some((i, key, rig::cargo(d, 0.0))) }
                a.cargo.as_ref().map(|c| Cargo { fear: self.soc.p(i).mood.fear, awake: self.soc.p(i).wakeful(), to: there.iter().find(|q| q.1 == i).map_or(0, |q| q.0), ..c.2 })
            });
            let mut c = st.cue(load);
            c.now = self.time;
            c.full = a.q.fill;
            let at = Vec3::from(a.at.translation);
            let own = |p: Vec3| a.at.inverse().transform_point3(p) * 32.0;
            // whoever stands before it
            c.eye = self.near(at + Vec3::Y, 5.5).filter(|s| !s.kept && (s.pos.y - at.y).abs() < 2.4).min_by(|x, y| (x.pos - at).length_squared().total_cmp(&(y.pos - at).length_squared())).map(|s| own(s.eye));
            for (p, i) in &there {
                let Some(l) = self.get(*i) else { continue };
                let voice = l.say.as_ref().map_or(0.0, |s| if s.t < s.secs - 0.25 { s.loud } else { 0.0 });
                c.voice = c.voice.max(voice);
                if Some(*i) == first { c.look = Some(own(l.gaze)) }
                c.hands |= if *p > 0 && *p < 8 { 1 << p } else { 0 };
                if let Some(s) = c.seats.get_mut(*p as usize) {
                    *s = rig::Sitter { here: true, awake: self.soc.p(*i).wakeful() as u8 as f32, voice, fear: self.soc.p(*i).mood.fear };
                }
            }
            a.notice.takes(&mut c, dt);
            // ---- what is heard of it, each at its moment
            let t = (st.i, if st.idle() { -1.0 } else { st.t / st.beat().secs.max(0.05) });
            if !st.idle() && at.distance(self.you.eye) < 30.0 {
                let from = if a.was.0 == t.0 && a.was.1 >= 0.0 { a.was.1 } else { -1e-3 };
                for h in (a.rig.heard)(&st.beat()).iter().filter(|h| h.0 > from && h.0 <= t.1) {
                    self.events.push(Event::Sound { name: h.1, at: at + Vec3::Y * 1.3, loud: h.2 * st.run });
                }
            }
            a.was = t;
            let j = a.rig.posed(&c);
            for (p, i) in &there {
                if !self.at.contains_key(i) || self.soc.p(*i).droid.as_ref().is_none_or(|d| d.torso.is_some() && d.go() != Go::Not && !for_bodies(a.q.kind)) {
                    continue;
                }
                if let Some(g) = (a.rig.hold)(&c, &j, *p) {
                    let m = a.at * Affine3A { translation: g.at.translation / 32.0, ..g.at };
                    if self.soc.p(*i).droid.as_ref().is_some_and(|d| d.torso.is_some()) { self.hangs_there(*i, rig::Grip { at: m, held: g.held }.hangs()) } else { self.sits_on(*i, m, Vec3::ZERO, m.translation.y - 0.3) }
                }
            }
            // ---- and what they say to it
            for m in &moments {
                if let (Moment::Begins(n), Some(e)) = (m, &e) {
                    let touch = (a.rig.feels)(&e.st.beats.get(*n as usize).copied().unwrap_or(Beat::new(IDLE, 1.0)));
                    self.is_borne(e.who, touch, at);
                }
            }
            busy.insert(*id, c);
            // (when it is through it goes home from there: it is the same arms)
            if let Some(e) = e { if e.st.idle() { a.st = Station { seed: a.st.seed, hands: [0; 8], ..e.st } } else { self.soc.works.engines.push(e) } }
        }
        self.plants.busy = busy;
        near.extend(std::mem::take(&mut self.engines.near));
        self.engines.near = near;
    }
    /// Is there anything that would set it off, of all that happens round it: it has been switched, somebody in it has woken, there is somebody on the bench, somebody has been looking at one of them
    /// for some time? Then which of its ways, and about which of its places.
    fn what_moves_it(&self, a: &mut Alive, there: &[(u8, Id)], dt: f32) -> Option<(u8, u8)> {
        use crate::world::props::GOING;
        let (was, now) = (a.fill, a.q.fill);
        a.fill = now;
        let on = there.iter().filter(|q| self.soc.p(q.1).droid.as_ref().is_some_and(|d| d.on)).fold(0u64, |m, q| m | 1 << (q.0 & 63));
        let before = std::mem::replace(&mut a.awake, on);
        let rest = a.st.rest;
        // (each of them takes a breath in between, and none the same)
        let again = |least: f32| rest > least + 5.0 * crate::rng::hash01(a.q.id as u64, &[a.st.count as i64, 0x4E57]);
        let begun = now == GOING && was != GOING;
        match a.q.kind {
            p::WAKING_FRAME if before != u64::MAX && on & !before != 0 => Some((0, (on & !before).trailing_zeros() as u8)),
            p::WAKING_FRAME if before != u64::MAX && before & !on != 0 => Some((1, (before & !on).trailing_zeros() as u8)),
            p::WAKING_FRAME => (!there.is_empty() && again(40.0)).then(|| (2, there[(a.st.count as usize) % there.len()].0)),
            p::HEAD_LAMP => (was > 0.5 && now <= 0.5).then_some((1, 0)).or((was <= 0.5 && now > 0.5).then_some((0, 0))),
            p::HEAD_SIGNAL => {
                let c = self.heads.signals.get(&a.q.id).map(|s| s.cross);
                let turned = c.is_some() && a.cross != c;
                a.cross = c;
                turned.then(|| (c.unwrap_or(false) as u8, 0))
            }
            // ---- whoever lies on a bench is worked on for as long as somebody has them in hand
            p::ASSEMBLY_BENCH | p::DIAGNOSTIC_FRAME | p::GANTRY | p::PAINT_BOOTH | p::CHARGING_POST => {
                let job = self.soc.works.jobs.iter().find(|j| j.stand == a.q.id && j.hands != 0 && !j.ready());
                let who = self.soc.p(there.first()?.1);
                use super::bay::{Ask, Held};
                let seat = job.map_or(1, |j| match j.what { Held::On(_, s) => s.i() as u8, _ => 1 });
                match a.q.kind {
                    p::ASSEMBLY_BENCH => { let j = job?; again(1.5).then_some((match j.ask { Ask::Mend(_) => 0, Ask::Fit(_) => 1, Ask::Make => 2, Ask::Undo | Ask::Cut => 3, Ask::Spray(_) => 4 }, seat)) }
                    p::CHARGING_POST => (who.droid.as_ref().is_some_and(|d| d.charge < 0.98) && again(6.0)).then_some((0, 0)),
                    _ => (job.is_some() && again(3.0)).then(|| ((a.st.count % a.rig.ways.len().max(1) as u32) as u8, seat)),
                }
            }
            // ---- one looks at one of them on a rack, and after a while it is brought forward. When the house goes to bed the lids go down, whether anybody there is tired or not
            p::HEAD_SHELF => {
                let looked = self.is_looked_at(a.q.kind, &a.at, there, &mut a.eyed, 3.6, dt);
                if let Some(i) = looked.filter(|_| again(1.0)) {
                    a.eyed.1 = -9.0;
                    return Some((0, i));
                }
                let late = crate::rng::hash01(a.q.id as u64, &[0x11D5]) * 0.7;
                let night = !(6.6 + late..22.0 + late).contains(&self.soc.clock.hour());
                let shut = a.st.beat().arg == 2;
                match (night, shut) {
                    (true, false) => again(14.0).then_some((1, 0)),
                    (false, true) => again(3.0).then_some((2, 0)),
                    (false, false) => (there.len() > 2 && again(70.0)).then_some((3, 0)),
                    _ => None,
                }
            }
            // ---- out of a heap the one who is looked at is worked up through the others, and goes down again
            p::HEAD_HEAP => {
                let looked = self.is_looked_at(a.q.kind, &a.at, there, &mut a.eyed, 3.0, dt);
                looked.filter(|_| again(2.0)).map(|i| { a.eyed.1 = -14.0; (1, i) })
            }
            // ---- somebody begins to talk to whoever is in it: a signpost puts its ear out, and a glass is lifted, so that one can hear them. And a bell is wound up by whoever happens to stand by it
            p::HEAD_KIOSK | p::HEAD_BELL => {
                let talks = there.iter().any(|q| self.get(q.1).is_some_and(|l| l.busy_with_you || l.chat.is_some()));
                let begins = talks && a.cross != Some(true);
                a.cross = Some(talks);
                if begins {
                    return Some((1, 0));
                }
                if a.q.kind == p::HEAD_KIOSK || talks {
                    return None;
                }
                let looked = self.is_looked_at(a.q.kind, &a.at, there, &mut a.eyed, 2.6, dt);
                if looked.is_some_and(|_| again(1.5)) {
                    a.eyed.1 = -20.0;
                    return Some((0, 0));
                }
                let at = Vec3::from(a.at.translation);
                (again(80.0) && self.near(at + Vec3::Y, 1.8).any(|s| !s.kept && !s.head && matches!(s.kind, super::stage::Being::Person | super::stage::Being::You))).then_some((2, 0))
            }
            // ---- whoever has the books in their head adds them up once more, or has something to write to somebody
            p::HEAD_CRADLE => {
                let up = there.iter().any(|q| self.soc.p(q.1).wakeful());
                (up && (7.5..20.0).contains(&self.soc.clock.hour()) && again(48.0)).then(|| (1 + (a.st.count % 2) as u8, 0))
            }
            // ---- and when the shop is shut it is counted what there is in the drawer
            p::HEAD_TILL if now < 0.5 && was >= 0.5 => Some((0, 0)),
            p::HEAD_TILL => (!(7.0..20.5).contains(&self.soc.clock.hour()) && again(75.0)).then_some((2, 0)),
            _ => begun.then_some((0, 0)),
        }
    }
    /// Which of those in it somebody has been looking at who stands near enough, for a second and a half and longer.
    fn is_looked_at(&self, kind: u16, at: &Affine3A, there: &[(u8, Id)], eyed: &mut (u8, f32), far: f32, dt: f32) -> Option<u8> {
        let own = at.inverse();
        let (eye, look) = (own.transform_point3(self.you.eye), own.transform_vector3(self.you.look));
        let near = there.iter().filter(|_| self.you.here && eye.length() < far).filter_map(|q| {
            let c = Vec3::from(berths::seat_at(kind, q.0).translation) + Vec3::Y * 0.19;
            let d = c - eye;
            let off = (d - look * d.dot(look)).length();
            (d.dot(look) > 0.2 && off < 0.22).then_some((off, q.0))
        }).min_by(|x, y| x.0.total_cmp(&y.0));
        match near {
            Some((_, i)) if eyed.0 == i => { eyed.1 += dt; (eyed.1 > 1.6).then_some(i) }
            Some((_, i)) => { *eyed = (i, 0.0); None }
            None => { eyed.1 = eyed.1.min(0.0); None }
        }
    }
    /// Something has been sold, or bought: if the house has a till with somebody in it, it is rung up.
    pub(super) fn rings_up(&mut self, at: Vec3) {
        if let Some(q) = self.about(at, 9.0, 2.6, |q| q.kind == p::HEAD_TILL).into_iter().min_by(|a, b| Vec3::from(a.pos).distance(at).total_cmp(&Vec3::from(b.pos).distance(at))) {
            self.soc.works.sets_off(q.id, 0, 0);
        }
    }
    /// Whoever is in it notices, and says something, or not.
    fn is_borne(&mut self, who: [Id; 2], touch: Touch, at: Vec3) {
        if touch == Touch::Nothing {
            return;
        }
        for i in who.into_iter().filter(|i| *i != 0) {
            if !self.at.contains_key(&i) || !self.soc.p(i).wakeful() {
                continue;
            }
            let much = super::mill::flow::harm(touch);
            self.mail.push((i, Msg::Look { at: at + Vec3::Y * 1.7, who: 0, pull: 0.6 }));
            if let Some(a) = self.get_mut(i) { a.feel("fear", 0.35 * much) }
            let mut r = Rng::new(hash(self.soc.seed, &[i as i64, (self.time * 10.0) as i64, 0x0B0E]));
            if self.time > self.plants.quiet_until() && r.chance(0.30 + 0.5 * much) {
                if let Some(text) = super::gloat::pleads(&self.soc, i, touch, &mut r) {
                    self.plants.has_spoken(self.time + 1.8 + 0.05 * text.len() as f32);
                    self.says_aloud(i, 0, text, 0.35 + 0.4 * much);
                }
            }
        }
    }
    /// What there is to be asked of the machine one stands before, and what each of it comes to, or why not.
    pub fn asks_there(&self, prop: u32) -> Vec<(Op, Result<Bill, String>)> {
        let Some(q) = self.find_prop(self.you.pos, 6.0, |q| q.id == prop) else { return vec![] };
        Op::of(q.kind).map(|o| (o, self.soc.may_be_asked(&q, o, PLAYER))).collect()
    }
    /// Who is with somebody, and could be put into the machine they stand before: whoever it is belongs to them, or goes where they go; and whether it has a place for one like that.
    pub fn could_go_in(&self, by: Id, prop: u32) -> Vec<Id> {
        let here = if by == PLAYER { self.you.pos } else { self.soc.p(by).at.into() };
        let Some(q) = self.find_prop(here, 6.0, |q| q.id == prop) else { return vec![] };
        if self.room_in(&q, None).is_none() || self.soc.works.engines.iter().any(|e| e.prop == prop) {
            return vec![];
        }
        self.live.iter().flatten().filter(|a| (a.pos - here).length() < 9.0).map(|a| a.id).filter(|i| {
            let p = self.soc.p(*i);
            let Some(d) = p.droid.as_deref().filter(|_| p.alive()) else { return false };
            let mine = d.owner == by || d.berth.bearer() == Some(by) || p.follows == by;
            mine && !d.berth.fixed() && d.press.is_none() && (d.torso.is_none() || for_bodies(q.kind) && d.whole())
        }).collect()
    }
    /// They are told to stand there, or are set in it; and it shuts.
    pub fn goes_into_it(&mut self, by: Id, prop: u32, id: Id) -> Result<(), String> {
        if !self.could_go_in(by, prop).contains(&id) {
            return Err(format!("{} does not go in there.", self.soc.p(id).given));
        }
        let here = if by == PLAYER { self.you.pos } else { self.soc.p(by).at.into() };
        let q = self.find_prop(here, 6.0, |q| q.id == prop).ok_or("It is too far away for that.")?;
        let place = self.room_in(&q, None).ok_or("There is somebody in it.")?;
        if self.soc.p(id).droid.as_ref().is_some_and(|d| d.torso.is_none()) {
            if self.soc.p(id).droid.as_ref().is_some_and(|d| d.berth.bearer() != Some(by)) { self.lift(by, id)?; }
            return self.put_in(by, id, prop, Some(place));
        }
        self.soc.is_seated(id, &q, place, by);
        self.stirred();
        self.events.push(Event::Sound { name: "clamp", at: Vec3::from(q.pos) + Vec3::Y * 1.4, loud: 0.5 });
        if let Some(a) = self.get_mut(id) { a.feel("fear", 0.3) }
        Ok(())
    }
    /// And out again, onto the floor before it, or into whoever's hands who asks.
    pub fn comes_out_of_it(&mut self, by: Id, prop: u32, id: Id) -> Result<(), String> {
        if !self.whoever_is_in(prop).iter().any(|q| q.1 == id) {
            return Err(format!("{} is not in it.", self.soc.p(id).given));
        }
        let d = self.soc.p(id).droid.as_deref().ok_or("There is nobody in it.")?;
        if d.torso.is_none() {
            return self.lift(by, id);
        }
        let here = if by == PLAYER { self.you.pos } else { self.soc.p(by).at.into() };
        let at = self.get(id).map_or(here, |a| a.pos);
        let to = at + (here - at).normalize_or(Vec3::Z) * 0.7;
        self.put_android(id, Berth::Free, Vec3::new(to.x, here.y, to.z));
        if let Some(a) = self.get_mut(id) {
            (a.grip, a.dangle, a.anchored) = (None, None, false);
            if a.lay.is_none() { (a.lie, a.stance) = (None, crate::anim::Stance::Stand) }
            if by == PLAYER { a.react = super::live::React::Follow { who: PLAYER } }
        }
        Ok(())
    }
    /// Somebody has it done: it is paid for over the counter, if there is one, and it begins.
    pub fn has_it_done(&mut self, by: Id, prop: u32, op: Op, about: Id) -> Result<(), String> {
        let here = if by == PLAYER { self.you.pos } else { self.soc.p(by).at.into() };
        let q = self.find_prop(here, 6.0, |q| q.id == prop).ok_or("It is too far away for that.")?;
        let b = self.soc.may_be_asked(&q, op, by)?;
        for (_, i) in self.whoever_is_in(prop) {
            // (whoever is somebody else's is not to be opened by anybody)
            let d = self.soc.p(i).droid.as_deref().ok_or("There is nobody in it.")?;
            if d.owned() && self.soc.says_mine(i) != by {
                return Err(if d.owner != 0 { format!("{} belongs to {}.", self.soc.p(i).given, self.soc.p(d.owner).given) } else { format!("{} belongs to the house.", self.soc.p(i).given) });
            }
        }
        let l = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32).filter(|l| self.soc.lots.get(l).is_some_and(|f| f.owner != by));
        if l.is_some() && self.soc.p(by).coins < b.coins {
            return Err(format!("It is \u{a4}{:.2}, and you have not got that.", b.coins));
        }
        self.soc.sets_it_going(&q, op, by, about)?;
        if let Some(l) = l.filter(|_| b.coins > 0.0) {
            self.soc.p_mut(by).coins -= b.coins;
            self.soc.into_the_till(l, b.coins);
            self.events.push(Event::Sound { name: "coin", at: here + Vec3::Y, loud: 0.4 });
        }
        self.events.push(Event::Sound { name: "clamp", at: Vec3::from(q.pos) + Vec3::Y * 1.2, loud: 0.5 });
        let _ = seen::NOBODY;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::bay::tests::both;
    use super::super::made::tests::{in_order, one};
    use super::*;
    use crate::droid::Class;

    /// One of them, standing in a works; and so many in it who are only heads, awake.
    fn seated(kind: u16, n: usize) -> (Society, Prop, Vec<Id>, Place) {
        let (mut s, w, _) = both();
        // (somebody has come in who asks for it, with a bag and enough money)
        let t = s.clock.t;
        let m = s.p_mut(PLAYER);
        (m.died, m.born, m.bag, m.coins) = (None, t - 30.0 * 48.0 * DAY, super::super::item::Bag::sized(super::super::hands::BAG), 900.0);
        let at = s.entry(w);
        let q = Prop { id: 0x5EA7, kind, pos: at, yaw: 0.7, culture: 2, tier: 2, fill: 1.0, ..Prop::default() };
        let v: Vec<Id> = (0..n).map(|i| {
            let id = one(&mut s, [Class::Basic, Class::Fembot, Class::Nandroid][i % 3]);
            for k in Seat::LIMBS.into_iter().chain([Seat::Torso]) { s.p_mut(id).droid.as_mut().expect("made").take(k); }
            s.p_mut(id).refitted();
            s.is_seated(id, &q, i as u8, 0);
            id
        }).collect();
        (s, q, v, w)
    }
    /// It is asked for that, and goes on until it is through. Says how many seconds that took.
    fn done(s: &mut Society, q: &Prop, op: Op, by: Id) -> f32 {
        s.sets_it_going(q, op, by, 0).unwrap_or_else(|e| panic!("{op:?}: {e}"));
        let mut secs = 0.0;
        while !s.works.engines.is_empty() && secs < 400.0 {
            s.clock.t += 0.5 * RATE;
            secs += 0.5;
            let now = s.clock.t;
            let mut e = s.works.engines.remove(0);
            e.seen = now;
            s.goes_on_with(&mut e, 0.5);
            if !e.st.idle() { s.works.engines.push(e) }
        }
        assert!(secs < 200.0, "{op:?} takes for ever");
        secs
    }

    /// There are two of them afterwards, who remember the same first day; and each of them is somebody, and knows the other for what it is.
    #[test]
    fn there_are_two_of_them() {
        let (mut s, q, v, _) = seated(p::TWINNER, 1);
        let id = v[0];
        let now = s.clock.t;
        s.p_mut(id).remember(Memory { when: now - 3.0 * DAY, act: Deed::Kind, by: 5, to: id, place: 0, feel: 0.8, sure: 1.0, from: 0, note: String::new() });
        s.p_mut(id).skills[Skill::Cook as usize] = 0.83;
        let (n, given) = (s.people.len(), s.p(id).given.clone());
        let secs = done(&mut s, &q, Op::Second, PLAYER);
        assert_eq!(s.people.len(), n + 1);
        let o = s.people.last().expect("one more").id;
        let (a, b) = (s.p(id), s.p(o));
        eprintln!("{secs:.0} s: {} and {}; {} memories and {}", a.name(), b.name(), a.memory.len(), b.memory.len());
        assert!(b.given == format!("{given} II") && b.alive() && b.wakeful() || b.droid.as_ref().is_some_and(|d| d.boot > 0.0), "{}", b.name());
        assert!(b.droid.as_ref().is_some_and(|d| d.torso.is_none() && d.head.model == a.droid.as_ref().expect("made").head.model && d.head.soul == o && d.berth == Berth::Set(q.id, 1)));
        assert!(b.skills[Skill::Cook as usize] > 0.8 && b.memory.iter().any(|m| m.act == Deed::Kind && m.to == o && m.by == 5), "it was there too, as far as it knows");
        assert!(a.tie(o).is_some_and(|t| t.known >= 1.0) && b.tie(id).is_some_and(|t| t.known >= 1.0) && [a, b].iter().all(|q| q.memory.iter().any(|m| m.act == Deed::Doubled)));
        // (and the next one is the third)
        s.put_android(o, Berth::Free, [0.0; 3]);
        done(&mut s, &q, Op::Second, PLAYER);
        assert_eq!(s.people.last().expect("one more").given, format!("{given} III"));
        in_order(&s);
    }
    /// Everything is taken out. There is somebody there, and that is all; and those who were fond of them know them still.
    #[test]
    fn it_does_not_know_anybody() {
        let (mut s, q, v, _) = seated(p::BLANKER, 1);
        let (id, now) = (v[0], s.clock.t);
        let friend = s.people.iter().find(|q| q.id > PLAYER && q.alive() && !q.made()).expect("somebody").id;
        for (a, b) in [(id, friend), (friend, id)] { let t = s.p_mut(a).tie_mut(b, now); (t.like, t.known) = (0.8, 0.9) }
        s.p_mut(id).droid.as_mut().expect("made").dread = 0.8;
        assert!(s.may_be_asked(&q, Op::Wipe, PLAYER).is_err(), "there is nothing in there yet");
        s.p_mut(id).remember(Memory { when: now - DAY, act: Deed::Hit, by: 5, to: id, place: 0, feel: -0.6, sure: 1.0, from: 0, note: String::new() });
        done(&mut s, &q, Op::Wipe, PLAYER);
        let a = s.p(id);
        let d = a.droid.as_ref().expect("made");
        assert!(a.alive() && a.memory.iter().all(|m| m.when >= now) && a.journal.is_empty() && a.tie(friend).is_none() && d.dread < 0.05 && d.past.len() == 2);
        assert!(s.p(friend).tie(id).is_some_and(|t| t.like > 0.7) && s.p(friend).memory.iter().any(|m| m.act == Deed::Emptied && m.to == id));
        in_order(&s);
    }
    /// Two go in, and one comes out who knows what both of them knew. The other is dead, and their head is a thing in somebody's bag.
    #[test]
    fn they_are_both_in_there() {
        let (mut s, q, v, _) = seated(p::SPLICER, 2);
        let (a, b, now) = (v[0], v[1], s.clock.t);
        s.p_mut(b).skills[Skill::Art as usize] = 0.9;
        s.p_mut(b).remember(Memory { when: now - DAY, act: Deed::Saved, by: b, to: 7, place: 0, feel: 0.9, sure: 1.0, from: 0, note: String::new() });
        let (one, two) = (s.p(a).given.clone(), s.p(b).given.clone());
        done(&mut s, &q, Op::Join, PLAYER);
        let q1 = s.p(a);
        assert!(q1.alive() && !s.p(b).alive() && q1.given == format!("{one}-{two}"), "{}", q1.given);
        assert!(q1.skills[Skill::Art as usize] > 0.8 && q1.memory.iter().any(|m| m.act == Deed::Saved && m.by == a), "it was they who did it");
        assert!(s.p(PLAYER).bag.iter().any(|s| s.lump.as_ref().is_some_and(|l| l.seat() == Seat::Head && l.limb.soul == 0)), "the one that is left over");
        in_order(&s);
    }
    /// It is read aloud, and whoever has it read knows it from then on. Nobody thanks them for it.
    #[test]
    fn it_is_read_aloud() {
        let (mut s, q, v, _) = seated(p::READER, 1);
        let (id, now) = (v[0], s.clock.t);
        for k in 0..6 { s.p_mut(id).remember(Memory { when: now - k as f64 * DAY, act: [Deed::Hit, Deed::Kind, Deed::Gift][k % 3], by: 5 + k as Id, to: id, place: 0, feel: -0.5, sure: 1.0, from: 0, note: String::new() }) }
        for op in [Op::Aloud, Op::Name, Op::Dreams] {
            s.sets_it_going(&q, op, PLAYER, 0).expect("it can be asked");
            let mut e = s.works.engines.remove(0);
            for _ in 0..200 { s.goes_on_with(&mut e, 0.5); if e.st.idle() { break } }
            // (nobody was there to hear it: it has been written down for them)
            let (title, lines) = s.works.paper.take().expect("a page of it");
            eprintln!("{title}:\n  {}", lines.join("\n  "));
            assert!(lines.len() >= 2 && lines.iter().all(|l| l.len() > 8));
        }
        assert!(s.p(PLAYER).memory.iter().any(|m| m.from == id) && s.p(id).tie(PLAYER).is_some_and(|t| t.trust < 0.0));
    }
    /// The cradle for two will not begin with one, nor the other way round; and what has been taken out in the middle was not finished.
    #[test]
    fn it_wants_what_it_wants() {
        let (mut s, q, v, _) = seated(p::TWINNER, 2);
        assert!(s.may_be_asked(&q, Op::Second, PLAYER).is_err() && s.may_be_asked(&q, Op::Skills, PLAYER).is_ok() && s.may_be_asked(&q, Op::Wipe, PLAYER).is_err());
        s.p_mut(v[0]).skills[Skill::Farm as usize] = 0.9;
        done(&mut s, &q, Op::Skills, PLAYER);
        assert!(s.p(v[1]).skills[Skill::Farm as usize] > 0.8);
        let (mut s, q, v, _) = seated(p::SPLICER, 2);
        s.sets_it_going(&q, Op::Join, PLAYER, 0).expect("both of them are there");
        let mut e = s.works.engines.remove(0);
        s.goes_on_with(&mut e, 3.0);
        s.put_android(v[1], Berth::Free, [0.0; 3]);
        s.goes_on_with(&mut e, 3.0);
        assert!(e.st.idle() && v.iter().all(|i| s.p(*i).alive()), "nobody is any the worse for three seconds of it");
    }
}
