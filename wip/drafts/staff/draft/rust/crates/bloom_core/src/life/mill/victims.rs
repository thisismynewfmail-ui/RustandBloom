//! Those it is done to.
//!
//! Most of them are awake, and there is nothing to do there but hang, and look. So they know what is coming: they have gone past it, or have been told, or have heard the
//! one behind them stop talking. What they make of that is theirs ([`Inside`]), and what they do about it is what is left to somebody who can do nothing ([`Does`]):
//! pull at the cuff, beg, offer something, talk so as not to hear, warn the next one, learn the others by heart, sing, count, make a friend, ask whoever has a coat on to tell
//! somebody; or nothing. Which of them it is goes by who they are and who hangs beside them ([`leanings`]), and none of it is written down anywhere beforehand.
//!
//! It is the same whether anybody is looking or not: a turn of it every minute or so of the works' own time, with dice that are nobody else's.
//!
//! And if they come out it stays with them ([`Marks`]): a noise, a colour, a hand at the back of the neck.

use super::{Id, Mill, Place};
use crate::droid::{Change, Class, Droid, Seat};
use crate::life::person::{Deed, Memory, Person};
use crate::life::society::Society;
use crate::rng::{hash, hash01, Rng};
use crate::time::DAY;
use bloom_mill::flow::{Kind, St, Tok, Where};
use bloom_mill::score::Voice;
use bloom_mill::station::{self, Mind, Temper};
use bloom_mill::works::CLIPS;
use serde::{Deserialize, Serialize};

/// What somebody does who can do nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Does {
    /// at the cuffs
    Pulls,
    Pleads,
    /// with something they know
    Bargains,
    /// so as not to hear
    Talks,
    /// whoever hangs behind them
    Warns,
    /// learns the others by heart
    Names,
    Sings,
    Counts,
    Befriends,
    /// asks somebody with a coat on to tell somebody
    Sends,
    Limp,
}
impl Does {
    pub const ALL: [Does; 11] = [Does::Pulls, Does::Pleads, Does::Bargains, Does::Talks, Does::Warns, Does::Names, Does::Sings, Does::Counts, Does::Befriends, Does::Sends, Does::Limp];
}

/// What goes on in somebody for as long as they are in there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Inside {
    pub who: Id,
    /// since when, in the world's minutes
    pub since: f64,
    /// what comes next, by its number in the list of clips (`works::CLIPS`), and how sure they are of that, 0 .. 1
    pub ahead: Option<u8>,
    pub sure: f32,
    /// what they have seen from near by: a bit for each of the same list
    pub seen: u64,
    /// somebody may yet come, or it may yet be the knee: 0 .. 1
    pub hope: f32,
    /// how far they have given up: 0 .. 1 there is nobody in there any more whom one could talk to
    pub gone: f32,
    /// whoever hangs next to them, and has become somebody
    pub friend: Id,
    /// whom they have learnt by heart
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<Id>,
    /// how far a cuff has given: at 1 it is open
    pub cuff: f32,
    /// how often they have begged, how often they have offered something, and how many have gone quiet near by
    pub begged: u16,
    pub offered: u8,
    pub heard: u16,
    /// whom they would like told; how far that has got; and who has said that they would do it
    pub dear: Id,
    pub word: Word,
    pub bearer: Id,
    /// the one who cannot bear it has told them something, in the noise of the water
    pub whispered: bool,
    /// the one thing that they have shut a hand on, by its kind; which moments of the row behind the Intake they have had, a bit each; and what they minded most of what went there (`row.rs`)
    #[serde(skip_serializing_if = "nought")]
    pub fist: u16,
    pub row: u8,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lost: Vec<super::row::Lost>,
    pub last: Option<Does>,
    /// the turn before this one
    pub turn: i64,
    /// how far the Notary of a great house has got with the last thing that they would like to have said: asked, read back, filed
    #[serde(skip_serializing_if = "not_asked")]
    pub word_taken: u8,
}
fn nought(v: &u16) -> bool {
    *v == 0
}
fn not_asked(v: &u8) -> bool {
    *v == 0
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Serialize, Deserialize)]
pub enum Word { #[default] Kept, Asked, Promised, Taken }
impl Default for Inside {
    fn default() -> Inside {
        Inside { who: 0, since: 0.0, ahead: None, sure: 0.0, seen: 0, hope: 0.6, gone: 0.0, friend: 0, names: vec![], cuff: 0.0, begged: 0, offered: 0, heard: 0, dear: 0, word: Word::Kept, bearer: 0, whispered: false, fist: 0, row: 0, lost: vec![], last: None, turn: 0, word_taken: 0 }
    }
}
impl Inside {
    pub(in crate::life) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        [&mut self.who, &mut self.friend, &mut self.dear, &mut self.bearer].into_iter().for_each(re);
        self.names.iter_mut().for_each(re);
    }
    pub fn has_seen(&self, make: &str) -> bool {
        clip(make).is_some_and(|i| self.seen >> i & 1 == 1)
    }
    /// They know what comes next, by the name it has there.
    pub fn next(&self) -> Option<&'static str> {
        self.ahead.filter(|_| self.sure > 0.25).and_then(called)
    }
    fn learns(&mut self, make: u8, sure: f32) {
        if self.ahead != Some(make) || sure > self.sure { (self.ahead, self.sure) = (Some(make), sure); }
    }
}
/// The number of a make in the list of clips. (`undoer.a` is an undoer.)
pub fn clip(make: &str) -> Option<u8> {
    let make = make.split('.').next().unwrap_or(make);
    CLIPS.iter().position(|c| *c == make).map(|i| i as u8)
}
/// And what people there call it.
pub fn called(i: u8) -> Option<&'static str> {
    CLIPS.get(i as usize).and_then(|c| station::by_id(c)).map(|m| m.name)
}

/// What there is about somebody just now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct About {
    /// whoever hangs before them, and whoever hangs behind
    pub near: [Id; 2],
    /// somebody with a coat on, on the gallery
    pub guest: Id,
    /// one of those who work there, within hearing
    pub hand: Id,
    /// they are over the pit; they are on the way up, where it goes twice as fast; they are in something's hands
    pub fires: bool,
    pub up: bool,
    pub held: bool,
    pub rounds: u16,
    /// nobody is about who works there
    pub alone: bool,
}

/// Has somebody been pressed: are they a cube, or a plate? They are somebody all the same.
pub(in crate::life) fn is_flat(d: &Droid) -> bool {
    d.pressed.is_some()
}
/// How much of what they need to do anything they have: hands, a body, and something in the cell.
fn strength(d: &Droid) -> f32 {
    if d.torso.is_none() || !d.on { return 0.0; }
    let a = d.able();
    a.hands.min(2) as f32 * 0.5 * (d.charge * 3.0).clamp(0.0, 1.0) * (0.35 + 0.65 * a.hit.min(2.4))
}

/// How somebody puts it who is in it, as they are just now (`Line::temper`).
pub fn manner(q: &Person, i: Option<&Inside>) -> Temper {
    let (n, m) = (q.nature(), &q.mood);
    let t = &n.temper;
    let gone = i.map_or(0.0, |i| i.gone).max(q.perch.as_ref().map_or(0.0, |p| p.mute));
    if gone > 0.74 { return Temper::Numb; }
    let tag = |v: &[&str]| v.iter().any(|w| q.has_tag(w)) as u8 as f32;
    // (what they are like is most of it, and a little of it is only them)
    let own = |k: i64| 0.22 * hash01(q.genome.dev ^ 0x7E3, &[k]);
    let v = [
        (Temper::Pleads, 0.55 * m.fear + 0.55 * t.neuro + 0.25 * (1.0 - t.self_control) + 0.2 * tag(&["timid", "anxious", "gentle"])),
        (Temper::Bargains, 0.30 * t.consc + 0.25 * t.novelty + 0.45 * tag(&["sly", "greedy", "clever", "nosy"]) + 0.15 * (1.0 - t.agree)),
        (Temper::Fights, 0.75 * t.aggro + 0.55 * m.anger + 0.2 * tag(&["brave", "proud", "gruff"]) - 0.4 * gone),
        (Temper::Talks, 0.75 * t.extra + 0.2 * t.neuro + 0.2 * tag(&["cheerful", "polite", "nosy"])),
        (Temper::Warns, 0.70 * t.empathy + 0.25 * t.bond + 0.10 * i.map_or(0, |i| i.seen.count_ones().min(6)) as f32),
        (Temper::Proud, 0.65 * t.self_control + 0.35 * tag(&["proud", "elegant", "formal", "exact"]) - 0.2 * m.fear),
        (Temper::Numb, 0.85 * gone + 0.35 * m.grief),
    ];
    v.into_iter().enumerate().map(|(k, (a, w))| (a, w + own(k as i64))).max_by(|a, b| a.1.total_cmp(&b.1)).map_or(Temper::Any, |v| v.0)
}

/// How readily each of those things would be done by somebody like that, who has that about them.
pub fn leanings(q: &Person, i: &Inside, a: &About) -> [(Does, f32); 11] {
    let (n, m) = (q.nature(), &q.mood);
    let t = &n.temper;
    let d = q.droid.as_deref();
    let class = d.map_or(Class::Basic, |d| d.class());
    let force = d.map_or(0.0, strength);
    let (up, near) = ((1.0 - i.gone).max(0.0), a.near.iter().any(|n| *n != 0));
    let is = |b: bool| b as u8 as f32;
    let tag = |w: &str| is(q.has_tag(w));
    let known = |id: Id| q.tie(id).map_or(0.0, |t| t.known);
    let stranger = a.near.iter().any(|n| *n != 0 && known(*n) < 0.6);
    let low = d.map_or(0.0, |d| (1.0 - 2.5 * d.charge).max(0.0));
    let v = [
        (Does::Pulls, if force > 0.05 { (0.20 + 1.3 * t.aggro + 0.8 * m.anger + 0.5 * i.hope + 0.4 * is(i.whispered) + if i.cuff > 0.35 { 1.1 } else { 0.0 }) * force.min(1.2) * (1.0 - 0.35 * t.self_control) } else { 0.0 }),
        (Does::Pleads, 0.25 + 1.3 * m.fear + 0.7 * t.neuro - 0.6 * t.self_control + 0.5 * is(a.hand != 0 || a.guest != 0)),
        (Does::Bargains, (0.10 + 0.5 * t.consc + 0.8 * (tag("sly") + tag("clever") + tag("greedy")).min(1.0)) * if a.hand != 0 || a.guest != 0 { 1.0 } else { 0.15 } / (1.0 + 0.7 * i.offered as f32)),
        (Does::Talks, if near { 0.25 + 1.1 * t.extra - 0.4 * m.fear } else { 0.0 }),
        // (one has to have seen something to warn anybody of it)
        (Does::Warns, if a.near[1] != 0 && i.seen != 0 { 0.10 + 1.1 * t.empathy + 0.12 * a.rounds.min(5) as f32 } else { 0.0 }),
        (Does::Names, if near && i.names.len() < 40 { 0.08 + 0.7 * t.consc + 0.4 * t.bond + 0.2 * is(i.heard > 0) } else { 0.0 }),
        (Does::Sings, 0.05 + 0.4 * t.passion * t.open + 0.35 * is(class == Class::Nandroid) - 0.3 * m.anger),
        (Does::Counts, 0.05 + 0.5 * t.consc * (1.0 - t.extra) + 0.35 * is(class == Class::Basic) + 0.25 * m.fear),
        (Does::Befriends, if stranger { 0.15 + 0.9 * t.bond + 0.5 * (0.5 - q.need.company).max(0.0) } else { 0.0 }),
        (Does::Sends, if a.guest != 0 && i.dear != 0 && i.word == Word::Kept { 1.2 + 1.2 * t.bond } else { 0.0 }),
        (Does::Limp, 0.10 + 2.0 * i.gone + 1.2 * low + 0.6 * m.grief),
    ];
    v.map(|(k, w)| {
        // (whoever has given up does all of it less, and somebody has to do it twice running before it is a habit)
        let w = if k == Does::Limp { w } else { w * (0.10 + 0.90 * up) };
        (k, w.max(0.0) * if i.last == Some(k) { 0.55 } else { 1.0 })
    })
}

/// How much whoever is in it fights, as it begins (`Job::fight`): 0 not at all .. 1.
pub fn fights(q: &Person, i: Option<&Inside>) -> f32 {
    let Some(d) = q.droid.as_deref().filter(|d| d.on) else { return 0.0 };
    let t = q.nature().temper;
    let (hope, gone) = i.map_or((0.5, 0.0), |i| (i.hope, i.gone));
    let will = 0.35 * q.mood.fear + 0.30 * t.aggro + 0.25 * q.mood.anger + 0.30 * hope - 0.55 * gone - 0.12 * t.self_control;
    (will.max(0.0) * (d.charge * 4.0).clamp(0.0, 1.0)).clamp(0.0, 1.0)
}
/// How a head feels that is in a machine, or on a trunk that is in one (`station::Mind`), off the real one.
pub fn mind_of(q: &Person, i: Option<&Inside>) -> Mind {
    let Some(d) = q.droid.as_deref() else { return Mind::default() };
    let m = &q.mood;
    Mind {
        there: true,
        on: d.on && d.boot <= 0.0,
        glad: m.valence().max(m.joy - m.fear),
        fear: m.fear,
        cross: m.anger,
        mute: i.map_or(0.0, |i| i.gone).max(q.perch.as_ref().map_or(0.0, |p| p.mute)),
        pain: m.pain,
        class: d.head.class as u8,
        ..Mind::default()
    }
}

/// What is left of it in somebody who has been in there and has come out.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Marks {
    /// when they came out, and how many hours it had been
    pub out: f64,
    pub hours: f32,
    /// what they saw there (`Inside::seen`)
    pub seen: u64,
    /// how much of it is left, 0 .. 1: of a hand at the back of the neck; of a chain, and two clicks; of that colour; of looking down; of standing before a fire
    pub neck: f32,
    pub chain: f32,
    pub amber: f32,
    pub high: f32,
    pub heat: f32,
    /// and of a pocket that is empty: a hand goes there; and what it is after
    pub pocket: f32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lost: Vec<String>,
    /// those whom they learnt by heart, for they are the only place where those are still written down
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<(Id, String)>,
    /// who signed; and who got them out, if anybody did
    pub by: Id,
    pub thanks: Id,
}
impl Marks {
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        re(&mut self.by);
        re(&mut self.thanks);
        self.names.iter_mut().for_each(|n| re(&mut n.0));
    }
    /// How much of it there is, all told.
    pub fn deep(&self) -> f32 {
        (self.neck + self.chain + self.amber + self.high + self.heat) / 5.0
    }
    /// A night goes by, and takes a little with it. Half of it is gone in two months; the last of it stays.
    pub(in crate::life) fn fades(&mut self, nerve: f32) {
        let k = 0.5f32.powf(1.0 / (40.0 + 45.0 * nerve));
        for v in [&mut self.neck, &mut self.chain, &mut self.amber, &mut self.high, &mut self.heat, &mut self.pocket] {
            let last = 0.12f32.min(*v);
            *v = last + (*v - last) * k;
        }
    }
}

// ---------------------------------------------------------------------------------------- who hangs where

impl Mill {
    /// Everybody who is somebody and travels in it, or is in something's hands: which token, and who.
    pub(in crate::life) fn souls(&self) -> impl Iterator<Item = (Tok, Id, Where)> + '_ {
        self.works.flow.toks.iter().flat_map(|t| t.c.all().map(|id| (t.id, id, t.at)))
    }
    pub(in crate::life) fn token_of(&self, who: Id) -> Option<Tok> {
        self.souls().find(|s| s.1 == who).map(|s| s.0)
    }
    pub(in crate::life) fn inside(&self, who: Id) -> Option<&Inside> {
        self.minds.iter().find(|m| m.who == who)
    }
    pub(in crate::life) fn inside_mut(&mut self, who: Id, now: f64) -> &mut Inside {
        let k = match self.minds.iter().position(|m| m.who == who) { Some(k) => k, None => { self.minds.push(Inside { who, since: now, ..Default::default() }); self.minds.len() - 1 } };
        &mut self.minds[k]
    }
    /// Whoever hangs before somebody, and whoever hangs behind: as near as one can talk to on that sort of way.
    fn beside(&self, g: &bloom_mill::flow::Graph, tok: Tok) -> [Id; 2] {
        let Some((t, at)) = self.works.flow.along(tok) else { return [0; 2] };
        let far = match g.ways[t as usize].kind { Kind::Rail => 5_200_000, _ => 2_000_000 };
        let q = &self.works.flow.lanes[t as usize].q;
        let Some(k) = q.iter().position(|x| x.0 == tok) else { return [0; 2] };
        let who = |j: usize| q.get(j).filter(|x| x.1.abs_diff(at) <= far).and_then(|x| self.works.flow.get(x.0)).and_then(|t| t.c.who()).unwrap_or(0);
        [k.checked_sub(1).map_or(0, who), who(k + 1)]
    }
}

/// How often it is somebody's turn to do something, in beats of the works' clock.
const TURN: u64 = 14;

impl Society {
    /// What there is about whoever wears that docket.
    pub(in crate::life) fn about_them(&self, l: Place, g: &bloom_mill::flow::Graph, tok: Tok) -> About {
        let Some(m) = self.works.mills.at(l) else { return About::default() };
        let Some(t) = m.works.flow.get(tok) else { return About::default() };
        let mut a = About { near: m.beside(g, tok), rounds: t.c.docket.rounds, ..Default::default() };
        let floor = match t.at {
            Where::On(w) => { let w = &g.ways[w as usize]; (a.fires, a.up) = (w.id == "fires", w.id == "up"); w.floor }
            Where::In(s) | Where::Kept(s, _) => { a.held = matches!(t.at, Where::In(_)); g.posts[s as usize].floor }
            Where::Floor => 0,
        };
        // (whoever works on that floor is within hearing. It is not large, and it is all iron)
        let there = |h: &super::Hand| h.at.is_some_and(|s| g.posts.get(s as usize).is_some_and(|p| p.floor == floor)) && self.p(h.id).wakeful();
        a.hand = m.crew.iter().find(|h| there(h)).map_or(0, |h| h.id);
        // (a great house has somebody on every storey, and it is a long one: there it is whoever is nearest, and nobody is alone only because there are stairs between them)
        if m.has_the_twelve() { a.hand = self.whoever_is_nearest(l, tok, floor); }
        a.alone = a.hand == 0;
        a.guest = m.guests.iter().find(|v| v.there && v.floor == floor).map_or(0, |v| v.who);
        a
    }

    /// Five seconds have gone by in there: for one in so many of them it is their turn to do something about it.
    pub(in crate::life) fn those_who_hang(&mut self, l: Place, g: &bloom_mill::flow::Graph) {
        let Some(m) = self.works.mills.at(l) else { return };
        let beat = m.works.flow.now / bloom_mill::flow::BEAT;
        let turn: Vec<(Tok, Id)> = m.souls().filter(|s| (s.0 as u64 * 5 + beat) % TURN == 0 && self.p(s.1).wakeful()).map(|s| (s.0, s.1)).collect();
        // (whoever has just been hung there has it all before them, and knows that much)
        let fresh: Vec<Id> = m.souls().map(|s| s.1).filter(|i| m.inside(*i).is_none()).collect();
        let now = self.clock.t;
        if let Some(m) = self.works.mills.at_mut(l) { for id in fresh { m.inside_mut(id, now); } }
        for (tok, id) in turn {
            let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, id as i64, beat as i64, 0xD0E5]));
            let a = self.about_them(l, g, tok);
            self.a_turn(l, g, id, &a, &mut r);
        }
        // (and nothing is kept of anybody who is not there any more)
        if beat % 120 == 0 {
            let Some(m) = self.works.mills.at_mut(l) else { return };
            let there: Vec<Id> = m.souls().map(|s| s.1).chain(m.built.iter().map(|b| b.2)).collect();
            m.minds.retain(|i| there.contains(&i.who));
        }
    }
    /// One of them does what they would do. Says what that was.
    pub(in crate::life) fn a_turn(&mut self, l: Place, g: &bloom_mill::flow::Graph, id: Id, a: &About, r: &mut Rng) -> Option<Does> {
        let now = self.clock.t;
        let dear = self.dearest_of(id, l);
        let m = self.works.mills.at_mut(l)?;
        let i = m.inside_mut(id, now);
        if i.dear == 0 { i.dear = dear; }
        i.turn += 1;
        let i = i.clone();
        if a.held { return None; }
        let q = self.p(id);
        // ---- one gets used to being afraid, and not to the rest; and what one hoped for grows thin with every round
        let nerve = q.nature().temper.neuro;
        let v = leanings(q, &i, a);
        let k = v[r.weighted(&v.map(|x| x.1))].0;
        {
            let q = self.p_mut(id);
            q.mood.fear *= 0.985;
            // (and it is not so bad any more after a while, but there is always something of it where something has been)
            let sore = q.droid.as_deref().map_or(0.0, |d| 0.08 * d.lacks().filter(|s| *s != Seat::Torso).count() as f32);
            q.mood.pain = (q.mood.pain * 0.93).max(q.mood.pain.min(sore));
            q.need.company = (q.need.company + if a.near[0] != 0 || a.near[1] != 0 { 0.01 } else { -0.01 }).clamp(0.0, 1.0);
        }
        let i = self.works.mills.at_mut(l)?.inside_mut(id, now);
        i.last = Some(k);
        i.hope = (i.hope - 0.004 - 0.004 * nerve).max(0.0);
        let mut about = super::talk::topic(k, a, &i.clone(), a.rounds, r);
        let (dear, turns) = (i.dear, i.turn);
        // (there is somebody up there behind the glass whom they know better than anybody; or the one beside them is no stranger)
        // (in a great house it goes round what one has to beware of)
        if about.is_some() { if let Some(t) = self.what_goes_round(l, id, r) { about = Some(t); } }
        if a.guest != 0 && a.guest == dear { about = Some("seen"); }
        else if turns < 4 && a.near.iter().any(|n| *n != 0 && self.p(id).tie(*n).is_some_and(|t| t.known > 0.4 && now - t.last > 0.2 * DAY)) { about = Some("known"); }
        self.does_that(l, g, id, k, a, r);
        if let Some(t) = about { self.may_say(l, Voice::Victim, t, id, a.hand, 0); }
        Some(k)
    }
    /// And what comes of it.
    fn does_that(&mut self, l: Place, g: &bloom_mill::flow::Graph, id: Id, k: Does, a: &About, r: &mut Rng) {
        let now = self.clock.t;
        let near: Vec<Id> = a.near.into_iter().filter(|n| *n != 0 && self.p(*n).wakeful()).collect();
        macro_rules! i { ($id:expr) => { match self.works.mills.at_mut(l) { Some(m) => m.inside_mut($id, now), None => return } } }
        match k {
            Does::Pulls => {
                let force = self.p(id).droid.as_deref().map_or(0.0, strength);
                if let Some(d) = self.p_mut(id).droid.as_deref_mut() { d.charge = (d.charge - 0.0025).max(0.01); }
                let gave = (0.004 + 0.022 * r.f32() * r.f32()) * force * if i!(id).cuff > 0.35 { 1.6 } else { 1.0 };
                let i = i!(id);
                let was = i.cuff;
                i.cuff = (i.cuff + gave).min(1.0);
                if was < 1.0 && i.cuff >= 1.0 { i.hope = (i.hope + 0.35).min(1.0); }
                self.p_mut(id).mood.add("anger", 0.02);
                // (it shakes the rail, and everybody on it)
                for n in near { self.p_mut(n).mood.add("fear", 0.012); }
                if self.works.mills.at(l).and_then(|m| m.inside(id)).is_some_and(|i| i.cuff >= 1.0) { self.might_go(l, g, id, a, r); }
            }
            Does::Pleads => {
                let i = i!(id);
                i.begged = i.begged.saturating_add(1);
                i.hope = (i.hope - 0.012).max(0.0);
                if a.hand != 0 { self.is_begged(l, a.hand, id); }
            }
            Does::Bargains => {
                i!(id).offered = i!(id).offered.saturating_add(1);
                if a.hand != 0 { self.is_offered(l, a.hand, id, r); }
            }
            Does::Talks => for n in near {
                self.knows_a_little_more(id, n, 0.03, 0.015);
                self.p_mut(n).mood.fade_one("fear", 0.985);
            },
            Does::Warns => {
                // what they have gone past they can tell the one behind, and then that one knows it too
                let (seen, ahead, sure) = { let i = i!(id); (i.seen, i.ahead, i.sure) };
                if let Some(n) = near.last().copied().filter(|n| *n == a.near[1]) {
                    let i = i!(n);
                    let new = seen & !i.seen;
                    if let Some(k) = ahead.filter(|_| sure > 0.3) { i.learns(k, sure * 0.8); }
                    // (being told is not having seen: a bit or two of it stays)
                    if new != 0 { i.seen |= 1 << new.trailing_zeros(); }
                    self.knows_a_little_more(n, id, 0.05, 0.05);
                    let t = self.p_mut(n).tie_mut(id, now);
                    t.trust = (t.trust + 0.04).min(1.0);
                }
            }
            Does::Names => for n in near {
                let i = i!(id);
                if !i.names.contains(&n) { i.names.push(n); }
                self.knows_a_little_more(id, n, 0.10, 0.02);
            },
            Does::Sings => {
                let others: Vec<Id> = near.iter().copied().chain([id]).collect();
                for n in others { let q = self.p_mut(n); q.mood.fear *= 0.95; q.mood.sadness *= 0.97; }
                let n = near.first().copied().unwrap_or(0);
                if n != 0 { self.knows_a_little_more(n, id, 0.02, 0.03); }
            }
            Does::Counts => self.p_mut(id).mood.fear *= 0.965,
            Does::Befriends => {
                let Some(n) = near.into_iter().max_by(|x, y| { let k = |i: Id| self.p(id).tie(i).map_or(0.0, |t| t.known + t.like); k(*x).total_cmp(&k(*y)) }) else { return };
                self.knows_a_little_more(id, n, 0.12, 0.08);
                self.knows_a_little_more(n, id, 0.12, 0.06);
                if self.p(id).tie(n).is_some_and(|t| t.like > 0.22) { i!(id).friend = n; }
                let q = self.p_mut(id);
                q.need.company = (q.need.company + 0.08).min(1.0);
                q.mood.fear *= 0.96;
            }
            Does::Sends => {
                let i = i!(id);
                (i.word, i.bearer) = (Word::Asked, a.guest);
            }
            Does::Limp => {
                let i = i!(id);
                i.gone = (i.gone + 0.018).min(1.0);
                self.p_mut(id).mood.fear *= 0.93;
            }
        }
    }
    /// Two of them have hung beside each other for another while.
    pub(super) fn knows_a_little_more(&mut self, who: Id, whom: Id, known: f32, like: f32) {
        let now = self.clock.t;
        let t = self.p_mut(who).tie_mut(whom, now);
        t.known = (t.known + known).min(1.0);
        if t.like > -0.3 { t.like = (t.like + like).min(0.85); }
        t.last = now;
    }
    /// Whom somebody would like told: whoever it is that they like best, and who would mind; not whoever signed.
    pub(in crate::life) fn dearest_of(&self, id: Id, l: Place) -> Id {
        let by = self.works.mills.at(l).and_then(|m| m.lots.iter().rev().find(|t| t.who == id)).map_or(0, |t| t.by);
        let q = self.p(id);
        let worth = |t: &crate::life::person::Tie| t.like + 0.4 * t.known + 0.3 * t.trust;
        q.ties.iter().filter(|t| t.who != by && t.who != 0 && t.like > 0.12 && t.known > 0.1 && (t.who as usize) < self.people.len()).filter(|t| { let o = self.p(t.who); o.alive() && o.adult(&self.clock) && !(o.made() && !o.wakeful()) }).max_by(|a, b| worth(a).total_cmp(&worth(b))).map_or(0, |t| t.who)
    }

    // ------------------------------------------------------------- what they sense

    /// They are so much more afraid; and whoever is nearly beside themselves already comes to the end of it slowly.
    pub(super) fn frightens(&mut self, id: Id, by: f32) {
        let f = &mut self.p_mut(id).mood.fear;
        *f = (*f + 1.3 * by * (1.0 - *f).max(0.0)).clamp(0.0, 1.0);
    }
    /// They have gone past a switch, and whoever hangs there has seen what is at it.
    pub(in crate::life) fn goes_past(&mut self, l: Place, g: &bloom_mill::flow::Graph, tok: Tok, node: bloom_mill::flow::Nd) {
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(id) = m.works.flow.get(tok).and_then(|t| t.c.who()) else { return };
        if !self.p(id).wakeful() { return; }
        let now = self.clock.t;
        let name = g.nodes.get(node as usize).map_or("", |s| s.as_str());
        let Some(st) = name.strip_prefix('@').and_then(|n| g.find(n)) else {
            if name == "foot" {
                // round over the pit: they have seen the bottom of it, and it was warm
                self.frightens(id, 0.06);
                let c = clip("furnace");
                if let (Some(m), Some(c)) = (self.works.mills.at_mut(l), c) { m.inside_mut(id, now).seen |= 1 << c; }
            }
            return;
        };
        let called = m.works.flow.get(tok).is_some_and(|t| t.to == Some(st));
        let make = g.posts[st as usize].make;
        let who = m.works.flow.posts[st as usize].run.as_ref().and_then(|r| r.toks.iter().find_map(|t| m.works.flow.get(*t).and_then(|t| t.c.who()))).filter(|w| *w != id);
        let Some(c) = clip(make) else { return };
        let i = m.inside(id);
        let (first, rounds) = (i.is_none_or(|i| i.seen >> c & 1 == 0), m.works.flow.get(tok).map_or(0, |t| t.c.docket.rounds));
        let nerve = self.p(id).nature().temper.neuro;
        // somebody they know is in it; or somebody; or nobody, and one sees the thing itself
        let known = who.and_then(|w| self.p(id).tie(w)).map_or(0.0, |t| (t.known * t.like).max(0.0));
        let fright = (0.03 + if who.is_some() { 0.05 } else { 0.0 } + if called { 0.10 } else { 0.0 }) * (0.5 + nerve) / (1.0 + 0.5 * rounds as f32) * if first { 1.6 } else { 1.0 };
        self.frightens(id, fright);
        if known > 0.05 { self.p_mut(id).mood.add("grief", 0.5 * known); }
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let i = m.inside_mut(id, now);
        i.seen |= 1 << c;
        if called { i.learns(c, 1.0); } else if who.is_some() && i.sure < 0.5 { i.learns(c, 0.4); }
        if let Some(w) = who.filter(|_| known > 0.05) { self.saw_it_done(id, w, make); }
        // (the switch goes over, and it is for them)
        if called { self.may_say(l, Voice::Victim, "called", id, 0, 300); }
    }
    /// They have come to the door of a station, first in the queue; and from there one looks in.
    pub(in crate::life) fn looks_in(&mut self, l: Place, g: &bloom_mill::flow::Graph, tok: Tok, st: St) {
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(id) = m.works.flow.get(tok).and_then(|t| t.c.who()).filter(|i| self.p(*i).wakeful()) else { return };
        let now = self.clock.t;
        let make = g.posts[st as usize].make;
        let before = m.works.flow.posts[st as usize].run.as_ref().and_then(|r| r.toks.iter().find_map(|t| m.works.flow.get(*t).and_then(|t| t.c.who()))).filter(|w| *w != id);
        let nerve = self.p(id).nature().temper.neuro;
        self.frightens(id, (0.05 + if before.is_some() { 0.08 } else { 0.0 }) * (0.5 + nerve));
        let Some(c) = clip(make) else { return };
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let i = m.inside_mut(id, now);
        i.learns(c, 1.0);
        i.seen |= 1 << c;
        if let Some(w) = before { self.saw_it_done(id, w, make); }
    }
    /// Somebody near has gone quiet. Whoever hangs beside the empty place has noticed.
    pub(in crate::life) fn goes_quiet(&mut self, l: Place, who: Id) {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at(l) else { return };
        let friends: Vec<Id> = m.minds.iter().filter(|i| i.who != who && (i.friend == who || i.names.contains(&who))).map(|i| i.who).collect();
        for f in friends.into_iter().filter(|f| self.p(*f).wakeful()).collect::<Vec<_>>() {
            let like = self.p(f).tie(who).map_or(0.0, |t| t.like.max(0.0));
            self.frightens(f, 0.08);
            self.p_mut(f).mood.add("grief", 0.12 + 0.4 * like);
            let Some(m) = self.works.mills.at_mut(l) else { return };
            let i = m.inside_mut(f, now);
            i.heard = i.heard.saturating_add(1);
            i.hope = (i.hope - 0.06).max(0.0);
            if i.friend == who { i.gone = (i.gone + 0.10).min(1.0); }
            self.may_say(l, Voice::Victim, "behind", f, 0, 900);
        }
    }
    /// They have looked on while it was done to somebody they know.
    fn saw_it_done(&mut self, id: Id, whom: Id, make: &str) {
        let (now, town) = (self.clock.t, self.p(id).town);
        let known = self.p(id).tie(whom).map_or(0.0, |t| t.known);
        // (one of them a day: a head is not a ledger)
        let had = self.p(id).memory.iter().any(|m| m.act == Deed::Unmade && m.to == whom || m.act == Deed::Unmade && m.from == 0 && known < 0.2 && now - m.when < DAY);
        if had || known < 0.05 { return; }
        let note = station::by_id(make).map_or(String::new(), |m| m.name.to_string());
        self.p_mut(id).remember(Memory { when: now, act: Deed::Unmade, by: 0, to: whom, place: town, feel: -0.35 - 0.5 * known, sure: 1.0, from: 0, note });
    }
    /// Something has been done to them just now: at which station, by whom, and how much whoever did it liked it.
    pub(in crate::life) fn has_it_done(&mut self, l: Place, id: Id, make: &str, by: Id, cruel: f32, hurt: f32) {
        if !self.p(id).made() || !self.p(id).alive() { return; }
        let now = self.clock.t;
        let on = self.p(id).wakeful();
        if let Some(m) = self.works.mills.at_mut(l) {
            let i = m.inside_mut(id, now);
            if let Some(c) = clip(make) { i.seen |= 1 << c; }
            if on {
                // (hope does not go all at once: there is always half of what there was)
                i.hope *= 1.0 - (0.05 + 0.16 * hurt).min(0.5);
                i.gone += (0.02 + 0.08 * hurt) * (1.0 - i.gone).max(0.0);
            }
        }
        if !on { return; }
        self.frightens(id, 0.16 * hurt);
        self.is_fed(l, by, 0.10 * hurt * (0.4 + cruel));
        let q = self.p_mut(id);
        // (it is not the thing that one remembers. It is that somebody bent down to see one's face)
        if by != 0 && by != id && cruel > 0.55 {
            q.mood.add("shame", 0.05);
            let town = q.town;
            let t = q.tie_mut(by, now);
            t.known = (t.known + 0.12).min(1.0);
            (t.like, t.trust, t.fear) = ((t.like - 0.22 * cruel).max(-1.0), (t.trust - 0.3 * cruel).max(-1.0), (t.fear + 0.3 * cruel).min(1.0));
            if !q.memory.iter().any(|m| m.act == Deed::Relished && m.by == by && now - m.when < DAY) {
                q.remember(Memory { when: now, act: Deed::Relished, by, to: id, place: town, feel: -0.45 - 0.35 * cruel, sure: 1.0, from: 0, note: station::by_id(make).map_or(String::new(), |m| m.name.to_string()) });
            }
        }
    }

    // ------------------------------------------------------------- and out again

    /// It is open. When there is nobody about, and best of all on the way up, where it goes twice as fast and comes past the stairs.
    fn might_go(&mut self, l: Place, g: &bloom_mill::flow::Graph, id: Id, a: &About, r: &mut Rng) {
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(tok) = m.token_of(id) else { return };
        let on_the_rail = m.works.flow.along(tok).is_some_and(|(t, _)| g.ways[t as usize].kind == Kind::Rail);
        let d = self.p(id).droid.as_deref();
        let walks = d.is_some_and(|d| d.gear().rolls() || d.gear().legs() && d.has(crate::droid::Seat::LegL) && d.has(crate::droid::Seat::LegR));
        // (over the floor of a gallery, that is. In the shaft there is nothing to come down on)
        let over = m.works.flow.along(tok).is_some_and(|(t, _)| ["loop", "in.", "out."].iter().any(|w| g.ways[t as usize].id.starts_with(w)));
        if !on_the_rail || !walks || a.fires { return; }
        let whispered = m.inside(id).is_some_and(|i| i.whispered);
        let nerve = self.p(id).nature().temper.neuro;
        if !r.chance((0.10 + if a.up { 0.25 } else { 0.0 } + if a.alone { 0.15 } else { 0.0 } + if whispered { 0.2 } else { 0.0 }) * (1.2 - 0.6 * nerve)) { return; }
        // ---- where somebody is looking it is seen how they get on (`loose`)
        if self.live.contains(&id) {
            if over && !self.works.mills.ear.drops.contains(&id) { self.works.mills.ear.drops.push(id); }
            return;
        }
        let speed = d.map_or(0.0, |d| d.able().speed);
        // (there are two doors at the top, and one that nobody has shut)
        let odds = (0.14 + 0.20 * speed + if a.alone { 0.15 } else { -0.05 } + if whispered { 0.30 } else { 0.0 }).clamp(0.05, 0.85);
        if r.chance(odds) {
            self.gets_out(l, id, 0);
        } else {
            self.is_brought_back(l, id, a.hand);
        }
    }
    /// Out of whatever they hang in or lie on, in the middle of whatever is being done to them, with what was on their docket. A frame stays on the rail, empty.
    pub(in crate::life) fn off_the_line(&mut self, l: Place, id: Id) -> Option<super::Cargo> {
        let g = self.works.mills.plans.get(&l)?.clone();
        let m = self.works.mills.at_mut(l)?;
        let tok = m.token_of(id)?;
        Some(m.works.taken(&g, tok))
    }
    /// Up the stairs, and out by a door that nobody has shut. They are nobody's now, and stand in the street. `thanks`: whoever has helped them.
    pub(in crate::life) fn gets_out(&mut self, l: Place, id: Id, thanks: Id) -> bool {
        if self.off_the_line(l, id).is_none() { return false; }
        let now = self.clock.t;
        self.is_marked(l, id, thanks);
        self.is_missing(l, id);
        let e = self.entry(l);
        let mut r = Rng::new(hash(self.seed, &[id as i64, (now / DAY) as i64, 0x0E5C]));
        let at = self.land.street_by(e[0] as i32 + r.int(-14, 14), e[2] as i32 + r.int(-14, 14)).unwrap_or(e);
        self.is_nobodys(l, id);
        let q = self.p_mut(id);
        q.mood.add("fear", 0.3);
        q.mood.add("joy", 0.3);
        self.by_other_dice(&[id as i64, (now / DAY) as i64, 0x0E5D], |s| s.put_android(id, crate::droid::Berth::Free, at));
        self.deed(Deed::Escaped, id, 0, l.0, None, "the Line".into());
        if let Some(m) = self.works.mills.at_mut(l) { for h in &mut m.crew { if h.relish > 0.4 && h.ways.sore_at == 0 { h.ways.sore_at = id; } } }
        self.may_say(l, Voice::Staff, "gone", id, self.works.mills.at(l).and_then(|m| m.crew.first()).map_or(0, |h| h.id), 1_500);
        true
    }
    /// As far as the stairs. They hang again now, and somebody has looked at the cuffs.
    pub(super) fn is_brought_back(&mut self, l: Place, id: Id, by: Id) {
        let now = self.clock.t;
        if let Some(m) = self.works.mills.at_mut(l) {
            let i = m.inside_mut(id, now);
            (i.cuff, i.hope) = (0.0, (i.hope - 0.35).max(0.0));
            i.gone = (i.gone + 0.12).min(1.0);
            if let Some(h) = m.crew.iter_mut().find(|h| h.id == by) { h.ways.sore_at = id; }
        }
        let q = self.p_mut(id);
        q.mood.add("fear", 0.3);
        q.mood.add("grief", 0.1);
        if by != 0 {
            let t = q.tie_mut(by, now);
            (t.fear, t.like) = ((t.fear + 0.25).min(1.0), (t.like - 0.2).max(-1.0));
        }
    }
    /// What it has left in them, when they come out of it, however they come out of it.
    pub(in crate::life) fn is_marked(&mut self, l: Place, id: Id, thanks: Id) {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let by = m.lots.iter().rev().find(|t| t.who == id).map_or(0, |t| t.by);
        // (whoever has only just been hung there has seen the inside of it all the same)
        let i = match m.minds.iter().position(|i| i.who == id) { Some(k) => m.minds.remove(k), None => Inside { who: id, since: now, ..Default::default() } };
        let hours = ((now - i.since) / 60.0).max(0.0) as f32;
        let names: Vec<(Id, String)> = i.names.iter().take(40).filter_map(|n| self.people.get(*n as usize).map(|q| (*n, q.given.clone()))).collect();
        let nerve = self.p(id).nature().temper.neuro;
        let town = self.p(id).town;
        let has = |make: &str| i.has_seen(make) as u8 as f32;
        // (an hour of it is enough for most of this, and a day for all of it)
        let deep = (0.35 + 0.35 * nerve) * (1.0 - (-hours / 7.0).exp()) + 0.15;
        let q = self.p_mut(id);
        let Some(d) = q.droid.as_deref_mut() else { return };
        let was = d.marks.take().map_or(Marks::default(), |m| *m);
        let up = |old: f32, v: f32| old.max((v * deep * 1.4).clamp(0.0, 1.0));
        let mut all = was.names.clone();
        for n in names { if !all.iter().any(|x| x.0 == n.0) { all.push(n); } }
        all.truncate(60);
        d.marks = Some(Box::new(Marks {
            out: now, hours: was.hours + hours, seen: was.seen | i.seen, by, thanks,
            neck: up(was.neck, 0.55 + 0.45 * has("header")), chain: up(was.chain, 0.8 + 0.2 * has("pull")), amber: up(was.amber, 0.5 + 0.3 * has("sorter")), high: up(was.high, 0.6), heat: up(was.heat, 0.35 + 0.65 * has("furnace")),
            pocket: if i.lost.is_empty() { was.pocket } else { up(was.pocket, 0.35 + 0.65 * i.lost[0].dear as f32 / 255.0) },
            lost: if i.lost.is_empty() { was.lost.clone() } else { i.lost.iter().map(|x| x.what.clone()).collect() },
            names: all,
        }));
        d.dread = (d.dread + 0.2 * deep).min(1.0);
        let feel = -(0.55 + 0.4 * deep).min(1.0);
        q.remember(Memory { when: now, act: Deed::Hung, by, to: id, place: town, feel, sure: 1.0, from: 0, note: spell(hours) });
        // (and that is a thing that one writes down)
        let saw: Vec<&str> = (0..CLIPS.len() as u8).filter(|c| i.seen >> c & 1 == 1).filter_map(called).take(4).collect();
        let who = if by != 0 && by != id { vec![by] } else { vec![] };
        let text = format!("I hung in the scrap works for {}. I saw {}. I am out of it. I still count the hooks.", spell(hours), if saw.is_empty() { "very little of it".into() } else { super::talk::listed(&saw) });
        q.note(now, text, 0.95, who);
    }
    /// A night after it.
    pub(in crate::life) fn a_night_after(&mut self, id: Id, r: &mut Rng) {
        let nerve = self.p(id).nature().temper.neuro;
        let (now, town) = (self.clock.t, self.p(id).town);
        let q = self.p_mut(id);
        let Some(m) = q.droid.as_deref_mut().and_then(|d| d.marks.as_deref_mut()) else { return };
        m.fades(nerve);
        let (deep, by) = (m.deep(), m.by);
        q.need.safety = q.need.safety.min(1.0 - 0.5 * deep);
        if r.chance(0.30 * deep * (0.5 + nerve)) {
            q.mood.add("fear", 0.25 * deep);
            q.remember(Memory { when: now, act: Deed::Nightmare, by: 0, to: id, place: town, feel: -0.3 - 0.4 * deep, sure: 1.0, from: 0, note: "the Line".into() });
        }
        // (whoever signed is not one whom one stands with one's back to)
        if by != 0 && deep > 0.15 {
            let t = q.tie_mut(by, now);
            t.trust = t.trust.min(0.35 - 0.6 * deep);
        }
    }
    /// Was there anybody in there who is somebody to them, and is it known what has become of that one? For whoever asks who has been there.
    pub fn whom_they_met(&self, id: Id) -> Vec<Id> {
        self.p(id).droid.as_deref().and_then(|d| d.marks.as_deref()).map_or(vec![], |m| m.names.iter().map(|n| n.0).collect())
    }
}
/// So many hours, as one says it.
pub(in crate::life) fn spell(hours: f32) -> String {
    match hours {
        h if h < 1.5 => "an hour".into(),
        h if h < 6.0 => "some hours".into(),
        h if h < 20.0 => "a night".into(),
        h if h < 36.0 => "a day and a night".into(),
        h => format!("{} days", super::talk::times((h / 24.0).round() as u32)),
    }
}
/// The last thing that was done to somebody there, as they would put it.
pub(in crate::life) fn last_done(d: &Droid) -> Option<Change> {
    d.past.last().map(|p| p.what)
}
