//! The Intake: what is agreed on over the scales.
//!
//! Somebody comes in out of the street with somebody beside them who may or may not know what for, and goes out again without. What is given for them, what may be ticked on
//! the slip and what that costs (mercy is on the price list, between the straps and the string), and what the ledger says afterwards when somebody asks, is the same for the
//! player and for everybody else, and is all here. Who comes, and why, is in `owners.rs`; what becomes of whoever was brought is not decided at this counter.
//!
//! Nobody who is not grown gets past the door (`Society::is_let_in`).

use super::victims::{called, clip, Inside, Word};
use super::{Id, It, Mill, Order, Place, Step, Ticket};
use crate::civ::arch::RECYCLER;
use crate::droid::{Berth, Droid, Seat};
use super::talk::{over_the_counter, pick, Known};
use super::words::{BROUGHT, OWNERS};
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::life::live::{yaw_of, Bound, Focus, Live, React, Step as Does};
use crate::life::mind::Goal;
use crate::life::owners::{Aim, Dealt, Want};
use crate::life::person::{Deed, Memory, Person, PLAYER};
use crate::life::society::Society;
use crate::life::stage::{Msg, Stage};
use bloom_mill::score::Voice;
use bloom_mill::station::Temper;
use glam::Vec3;
use crate::rng::{hash, Rng};
use crate::time::{DAY, HOUR};
use bloom_mill::flow::{Kind, Where};
use bloom_mill::works::{Errand, Letter};
use serde::{Deserialize, Serialize};

/// What somebody has ticked on the slip, when they gave somebody up. All of it is on the board by the door, and costs extra.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ticks {
    /// off, before the fire
    pub off: bool,
    /// the days here cut out, before they are anybody's again
    pub days: bool,
    /// nobody is shown them
    pub unseen: bool,
    /// to be sold as they are, and not in parts
    pub whole: bool,
    /// kept back for so many days
    pub keep: u8,
}
/// What is on the board, and what it costs: coins.
pub const BOARD: [(&str, &str, f32); 5] = [
    ("off", "Off, before the fire", 2.0),
    ("days", "The days here cut out", 5.0),
    ("unseen", "No showing", 1.0),
    ("whole", "Whole, and not in parts", 3.0),
    ("keep", "Kept back, a day", 1.0),
];
/// Nothing is kept for longer than that, whatever is paid.
pub const FORTNIGHT: f64 = 14.0 * DAY;
impl Ticks {
    pub fn costs(&self) -> f32 {
        let n = [self.off as u8, self.days as u8, self.unseen as u8, self.whole as u8, self.keep.min(14)];
        BOARD.iter().zip(n).map(|(b, n)| b.2 * n as f32).sum()
    }
}

/// What came of giving somebody up: what was paid for them, less what was ticked; and whether whoever did it looked round.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Given {
    pub coins: f32,
    pub turned: bool,
}
/// Why somebody gives one of theirs away. It is what they would say if anybody asked, and it is so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Why {
    /// there is no particular reason. That is the commonest
    #[default]
    None,
    Worn,
    Rent,
    /// it makes the hair stand up on their neck
    Afraid,
    /// there is a newer one
    New,
    /// it was somebody's who is dead
    Mother,
    /// it has said no to them
    Cross,
}
impl Why {
    pub const ALL: [Why; 7] = [Why::None, Why::Worn, Why::Rent, Why::Afraid, Why::New, Why::Mother, Why::Cross];
    /// What is said about it over the counter (`words::OWNERS`).
    pub fn topic(self) -> &'static str {
        match self { Why::None => "why.none", Why::Worn => "why.worn", Why::Rent => "why.rent", Why::Afraid => "why.afraid", Why::New => "why.new", Why::Mother => "why.mother", Why::Cross => "why.cross" }
    }
    /// And what the clerk writes down.
    pub fn text(self) -> &'static str {
        match self { Why::None => "no reason given", Why::Worn => "worn out", Why::Rent => "in need of the money", Why::Afraid => "does not like it in the house", Why::New => "has a new one", Why::Mother => "was their mother's", Why::Cross => "said no" }
    }
}

/// What has become of a lot, for whoever asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Still {
    /// on the Line, or in something's hands
    Hangs,
    /// put away: on the wall, on the pegs, on the bench
    Kept,
    /// pressed, and in a stack
    Pressed,
    /// it is part of the house now
    Built,
    /// they have been made into something: it lies at Pickup, or somebody has it
    Made,
    /// somebody has bought them, or has had them back
    Went,
    /// there is nobody left to ask after
    Ended,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub lot: u32,
    pub who: Id,
    pub name: String,
    pub still: Still,
    /// "one arm, no legs, awake; in the stack"
    pub state: String,
    /// when that was last so, for whoever is too late
    pub when: f64,
    /// what it would cost to have them back, coins; nothing, and it is not to be had
    pub costs: Option<f32>,
}

/// What there is left of somebody, as a clerk puts it.
pub fn what_is_left(d: &Droid) -> String {
    let n = |a: Seat, b: Seat| d.has(a) as u8 + d.has(b) as u8;
    let (arms, legs) = (n(Seat::ArmL, Seat::ArmR), n(Seat::LegL, Seat::LegR));
    let say = |n: u8, one: &str, all: &str| match n { 0 => format!("no {all}"), 1 => format!("one {one}"), _ => format!("both {all}") };
    let body = if d.torso.is_none() { "only the head".to_string() } else if arms == 2 && legs == 2 { "whole".into() } else { format!("{}, {}", say(arms, "arm", "arms"), say(legs, "leg", "legs")) };
    format!("{body}, {}", if d.head.broken() { "nobody in" } else if d.on { "awake" } else { "off" })
}

impl Society {
    /// May somebody come in there at all? Whoever is not grown may not: not to look, not to fetch anybody, not with a note.
    pub(in crate::life) fn is_let_in(&self, id: Id, l: Place) -> bool {
        self.arch(l) != RECYCLER || id == PLAYER || self.p(id).adult(&self.clock)
    }
    /// Why somebody would give that one of theirs away, as things stand between them.
    pub(in crate::life) fn why_give_up(&self, owner: Id, whom: Id) -> Why {
        let (o, q) = (self.p(owner), self.p(whom));
        let Some(d) = q.droid.as_deref() else { return Why::None };
        let now = self.clock.t;
        let (_, eerie) = crate::life::clockwork::regard(self, owner, Some(whom));
        let balked = o.memory.iter().any(|m| m.act == Deed::Balked && m.by == whom && now - m.when < 12.0 * DAY);
        // (whoever had the papers before them is dead, and was their mother, or their father)
        let left = q.ties.iter().any(|t| t.who != owner && (t.who == o.mother || t.who == o.father) && t.who != 0 && t.like > 0.1 && !self.p(t.who).alive());
        let v = [
            (Why::Worn, 1.6 * (0.55 - d.health()).max(0.0)),
            (Why::Rent, if o.coins < 14.0 { 0.5 } else { 0.0 }),
            (Why::Afraid, 0.9 * (eerie - 0.35).max(0.0)),
            (Why::New, if o.class() >= 3 { 0.28 + 0.2 * (0.8 - d.health()).max(0.0) } else { 0.0 }),
            (Why::Mother, if left { 0.55 } else { 0.0 }),
            (Why::Cross, if balked { 0.6 } else { 0.0 }),
            (Why::None, 0.16),
        ];
        v.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(Why::None, |v| v.0)
    }
    /// What somebody like that ticks. Most of those who are sorry about it tick the first: it is two coins, and it lets one sleep.
    pub(in crate::life) fn what_they_tick(&self, owner: Id, whom: Id, why: Why, r: &mut Rng) -> Ticks {
        let o = self.p(owner);
        let (like, t) = (o.tie(whom).map_or(0.0, |t| t.like), o.nature().temper);
        let soft = (0.10 + 0.55 * like.max(0.0) + 0.45 * (t.empathy - 0.4)).clamp(0.0, 0.9) * if why == Why::Cross { 0.3 } else { 1.0 };
        let spare = (o.coins - 6.0) * 0.3;
        let mut k = Ticks { off: r.chance(soft), days: r.chance(0.35 * soft), unseen: r.chance(0.4 * soft), whole: r.chance(0.25 * soft), keep: if r.chance(0.30 * soft) { 7 } else { 0 } };
        // (for as much as they have about them)
        while k.costs() > spare.max(0.0) {
            if k.keep > 0 { k.keep = 0 } else if k.days { k.days = false } else if k.whole { k.whole = false } else if k.unseen { k.unseen = false } else { k.off = false; break; }
        }
        k
    }

    // ------------------------------------------------------------- in

    /// Somebody is given up over the scales: by whoever has the papers, or nobody has them. None: that is not theirs to give.
    pub(in crate::life) fn gives_up(&mut self, whom: Id, by: Id, l: Place, ticks: Ticks, why: Why) -> Option<Given> {
        let q = self.p(whom);
        let owner = q.droid.as_deref().filter(|_| q.alive()).map(|d| d.owner)?;
        if self.arch(l) != RECYCLER || by != 0 && owner != by && owner != 0 || by > PLAYER && !self.p(by).adult(&self.clock) { return None; }
        let knew = self.knows_what_it_is_for(whom);
        let (now, name) = (self.clock.t, q.given.clone());
        let pays = self.sent_to_the_yard(whom, by, l);
        let costs = ticks.costs().min(if by != 0 { self.p(by).coins.max(0.0) } else { 0.0 });
        if by != 0 && costs > 0.0 {
            self.p_mut(by).coins -= costs;
            self.into_the_till(l, costs);
        }
        if let Some(m) = self.works.mills.at_mut(l) {
            if let Some(a) = m.gate.iter_mut().rev().find(|a| a.who == whom) {
                a.calm |= ticks.off;
                if ticks.keep > 0 { a.letter = Letter::K; } else if ticks.whole { a.letter = Letter::W; }
            }
            if let Some(t) = m.lots.iter_mut().rev().find(|t| t.who == whom) {
                (t.why, t.ticks) = (why.text().into(), ticks);
                if ticks.keep > 0 { t.kept = now + ticks.keep as f64 * DAY; }
            }
            let i = m.inside_mut(whom, now);
            i.hope = if knew { 0.35 } else { 0.7 };
        }
        // ---- what is left of it in whoever has brought them
        self.deed(Deed::Hung, by, whom, l.0, Some(l), why.text().into());
        let mut turned = false;
        if by > PLAYER {
            // (their half of the ticket goes into a pocket, and there it is found by whoever goes through it: `slips.rs`)
            self.is_handed_a_ticket(by, l, whom);
            let mut r = Rng::new(hash(self.seed, &[by as i64, whom as i64, (now / DAY) as i64, 0x100C]));
            let like = self.p(by).tie(whom).map_or(0.0, |t| t.like).max(0.0);
            let t = self.p(by).nature().temper;
            let he = if self.p(by).male { "He" } else { "She" };
            turned = r.chance((0.18 + 0.7 * like + 0.5 * (t.empathy - 0.4)).clamp(0.03, 0.95));
            let b = self.p_mut(by);
            b.mood.add("sadness", 0.5 * like);
            b.mood.add("shame", 0.30 * like + 0.12 * t.empathy);
            b.note(now, format!("I took {name} there today: {}. {}", why.text(), if turned { "I looked round, and I ought not to have" } else { "I did not look round" }) + ".", 0.35 + 0.5 * like, vec![whom]);
            let q = self.p_mut(whom);
            q.note(now, if turned { format!("{he} looked round once. It was not the knee.") } else { "Nobody looked round. It was not the knee.".into() }, 0.9, vec![by]);
        }
        Some(Given { coins: pays - costs, turned })
    }
    /// Does one of them know what that house is? Everybody has heard of it, and not everybody says so. Whoever does not find out finds out on the scales.
    pub(in crate::life) fn knows_what_it_is_for(&self, id: Id) -> bool {
        let q = self.p(id);
        let Some(d) = q.droid.as_deref() else { return true };
        if d.marks.is_some() || q.memory.iter().any(|m| matches!(m.act, Deed::Hung | Deed::Unmade)) { return true; }
        let t = q.nature().temper;
        let years = ((self.clock.t - q.born) / (DAY * self.clock.year_days() as f64)) as f32;
        let told = 0.18 + 0.30 * t.learn + 0.25 * t.neuro + 0.05 * years.min(8.0) - 0.25 * t.agree * (1.0 - t.neuro);
        crate::rng::hash01(self.seed ^ 0x7E11, &[id as i64]) < told.clamp(0.08, 0.95)
    }

    /// The old one for a new one: they stand beside each other for as long as it takes to write it down. The difference is paid.
    pub(in crate::life) fn trades(&mut self, id: Id, w: Want, l: Place) -> Option<Dealt> {
        let old = w.whom;
        let q = self.p(old);
        q.droid.as_deref().filter(|d| q.alive() && d.owner == id)?;
        let name = q.given.clone();
        let there = |s: &Society, i: Id| i != 0 && s.p(i).alive() && !s.live.contains(&i) && s.p(i).droid.as_deref().is_some_and(|d| d.price.is_some() && d.firm.is_some_and(|f| f.0 == l.0));
        let had = self.works.mills.promised.iter().find(|p| p.0 == id).map_or(0, |p| p.1);
        let new = if there(self, had) { had } else { self.new_for(id, old)?.0 };
        let price = self.p(new).droid.as_deref()?.price?;
        let house = self.p(new).droid.as_deref()?.firm?;
        // (what is given for the old one counts, if there is that much in the till)
        let gives: f32 = self.p(old).droid.as_deref()?.all().map(|(_, x)| self.gives_for(l, &crate::droid::Lump::from(*x))).sum::<f32>().min(self.till(l));
        if self.p(id).coins + gives < price + 2.0 { return None; }
        let why = self.why_give_up(id, old);
        let why = if why == Why::None { Why::New } else { why };
        let mut r = Rng::new(hash(self.seed, &[id as i64, old as i64, 0x71CC]));
        let ticks = self.what_they_tick(id, old, why, &mut r);
        let got = self.gives_up(old, id, l, ticks, why)?;
        if !self.bought(new, id, house, price) {
            // (then they go home by themselves, and it is very quiet there)
            return Some(Dealt { what: format!("something for {name}"), bill: -got.coins, looks: got.turned, ..Dealt::default() });
        }
        self.works.mills.promised.retain(|p| p.0 != id);
        // (they stand on the scales one after the other, and look at each other)
        if let Some(a) = self.works.mills.at_mut(l).and_then(|m| m.gate.iter_mut().rev().find(|a| a.who == old)) { a.new = new; }
        self.hands_over_the_house(old, new, id, l);
        let at = self.entry(l);
        if self.live.contains(&id) {
            if let Some(d) = self.people[new as usize].droid.as_deref_mut() { d.berth = crate::droid::Berth::Free; }
            self.people[new as usize].at = self.p(id).at;
        }
        if !self.live.contains(&new) { self.put_android(new, crate::droid::Berth::Free, at); }
        let given = self.p(new).given.clone();
        Some(Dealt { what: format!("{name} against {given}"), bill: price - got.coins, with: new, looks: got.turned, ..Dealt::default() })
    }
    /// The one who goes tells the one who comes about the third stair; and the one who comes has seen where the one who goes went.
    pub(super) fn hands_over_the_house(&mut self, old: Id, new: Id, owner: Id, l: Place) {
        let now = self.clock.t;
        let (a, b) = (self.p(old).wakeful(), self.p(new).wakeful());
        let (was, will) = (self.p(old).given.clone(), self.p(new).given.clone());
        if a && b {
            self.meet(old, new, 0.2);
            let kind = self.p(old).nature().temper.agree;
            let t = self.p_mut(new).tie_mut(old, now);
            t.like = (t.like + 0.15 + 0.2 * kind).min(1.0);
        }
        if b {
            let q = self.p_mut(new);
            q.remember(Memory { when: now, act: Deed::Hung, by: owner, to: old, place: l.0, feel: -0.4, sure: 1.0, from: 0, note: String::new() });
            q.note(now, format!("There was one before me. It is called {was}. It told me which stair. I went out by the door, and {was} did not."), 0.85, vec![old, owner]);
            let t = q.tie_mut(owner, now);
            t.trust = (t.trust - 0.15).max(-1.0);
            if let Some(d) = q.droid.as_deref_mut() { d.dread = (d.dread + 0.10).min(1.0); }
        }
        if a { self.p_mut(old).note(now, format!("{will} has my place. I told it about the window."), 0.7, vec![new]); }
    }
    /// Which new one somebody would have in the place of an old one, out of the window of the works that makes them; and what is asked for it.
    pub(in crate::life) fn new_for(&self, id: Id, old: Id) -> Option<(Id, f32)> {
        let house = self.house_in(self.p(id).town, true)?;
        let o = self.p(old);
        let (role, class) = (o.role, o.droid.as_deref()?.class());
        let bespoke = |i: Id| self.works.mills.promised.iter().any(|p| p.0 != id && p.1 == i);
        let v = self.on_offer(house).into_iter().filter(|i| !self.live.contains(i) && !bespoke(*i)).filter_map(|i| {
            let d = self.p(i).droid.as_deref()?;
            let price = d.price.filter(|p| *p <= self.p(id).coins * 0.8 + 20.0)?;
            // (something for the same work, and that looks a little like what they are used to, or as unlike it as can be)
            let v = d.health() + 0.5 * d.model().jobs.contains(&role) as u8 as f32 + 0.3 * (d.class() == class) as u8 as f32 - 0.4 * price / self.p(id).coins.max(1.0) + 0.3 * crate::rng::hash01(self.seed, &[id as i64, i as i64, 0xFA4C]);
            Some((v, i, price))
        });
        v.max_by(|a, b| a.0.total_cmp(&b.0)).map(|v| (v.1, v.2))
    }

    /// Would they have a new one for an old one? There has to be a scrap works in the town, a new one in the window that they can pay for, and nobody else who has set their heart on
    /// it. (Whoever has made up their mind has seen it already, and it knows.)
    pub(in crate::life) fn would_trade(&mut self, owner: Id, id: Id, odds: f32) -> bool {
        let town = self.p(owner).town;
        if self.house_in(town, false).is_none_or(|l| self.works.mills.at(l).is_none()) { return false; }
        if !crate::life::works::daily(self, 0x7ADE, id as i64).chance(odds) { return false; }
        let Some((new, _)) = self.new_for(owner, id) else { return false };
        self.works.mills.promised.retain(|p| p.0 != owner);
        self.works.mills.promised.push((owner, new));
        true
    }
    /// One gets tired of a face. It is not the face's fault; and it is commoner where there is money.
    pub(in crate::life) fn is_tired_of_its_face(&self, owner: Id, id: Id) -> bool {
        let (o, q) = (self.p(owner), self.p(id));
        if o.class() < 2 || self.live.contains(&owner) || !o.adult(&self.clock) || o.town != q.town { return false; }
        let like = o.tie(id).map_or(0.0, |t| t.like);
        let t = o.nature().temper;
        let years = ((self.clock.t - q.born) / (DAY * self.clock.year_days() as f64)) as f32;
        let p = (0.0012 * (o.class() as f32 - 1.0) + 0.0008 * years.min(10.0)) * (0.6 + 0.8 * t.novelty) * (1.0 - 1.3 * like).max(0.0);
        crate::life::works::daily(self, 0xFACE, id as i64).chance(p)
    }

    // ------------------------------------------------------------- where are they?

    /// The ledger, about somebody: by who they are. The last lot that they were.
    pub(in crate::life) fn asks_after(&self, l: Place, who: Id) -> Option<Found> {
        let m = self.works.mills.at(l)?;
        let t = m.lots.iter().rev().find(|t| t.who == who)?;
        Some(self.stands_so(l, m, t))
    }
    /// Where one of them is who is in a works, and what there is left of them, for whoever asks after their own.
    pub fn where_it_hangs(&self, id: Id) -> Option<String> {
        let l = self.works.mills.all.iter().find(|m| m.1.token_of(id).is_some() || m.1.built.iter().any(|b| b.2 == id))?.0;
        Some(self.asks_after(l, id).map_or("in the scrap works".to_string(), |f| format!("in the scrap works, lot {}: {}", f.lot, f.state)))
    }
    /// By a number, or by a name, or by the beginning of one: whoever is written down there. Those who are still there first.
    pub fn who_is_there(&self, l: Place, q: &str) -> Vec<Found> {
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        let q = q.trim().to_lowercase();
        let no: Option<u32> = q.trim_start_matches("lot").trim().parse().ok();
        let mut v: Vec<Found> = m.lots.iter().rev().filter(|t| t.who != 0 && (no == Some(t.no) || !q.is_empty() && no.is_none() && t.name.to_lowercase().contains(&q))).map(|t| self.stands_so(l, m, t)).collect();
        let mut had = vec![];
        v.retain(|f| { let new = !had.contains(&f.who); had.push(f.who); new });
        v.sort_by_key(|f| (matches!(f.still, Still::Ended | Still::Went), std::cmp::Reverse(f.lot)));
        v.truncate(24);
        v
    }
    pub(super) fn stands_so(&self, l: Place, m: &Mill, t: &Ticket) -> Found {
        let q = self.p(t.who);
        let last = t.steps.last();
        let when = last.map_or(t.when, |s| s.0);
        let found = |still: Still, state: String, costs: Option<f32>| Found { lot: t.no, who: t.who, name: t.name.clone(), still, state, when, costs };
        if t.who == 0 { return found(Still::Ended, last.map_or(String::new(), |s| super::slips::step_text(&s.1)), None); }
        if !q.alive() { return found(Still::Ended, q.cause.clone(), None); }
        let Some(d) = q.droid.as_deref() else { return found(Still::Ended, String::new(), None) };
        let left = what_is_left(d);
        // (what was paid for them, and a little over, and a coin a day; and what is not all there costs less)
        let days = ((self.clock.t - t.when) / DAY).max(0.0) as f32;
        let costs = Some(((t.paid * 1.35).max(4.0) * (0.45 + 0.55 * d.health()) + days.min(30.0)).round());
        if m.built.iter().any(|b| b.2 == t.who) { return found(Still::Built, format!("{left}; it runs something now"), None); }
        if m.gate.iter().any(|a| a.who == t.who) { return found(Still::Hangs, format!("{left}; in the hall, before the scales"), costs); }
        // (whoever has been made into something is that, wherever it is)
        if let Some(w) = self.made_into(t.who) {
            let here = m.works.flow.toks.iter().find(|k| self.number_on(&k.c.it) == w.no);
            let is = format!("is {} now", super::wishes::a(&w.kind));
            return found(Still::Made, match here.map(|k| k.at) { Some(Where::Kept(_, n)) => format!("{is}; it lies at Pickup, {}", super::pickup::where_that_is(n)), Some(_) => format!("{is}; it is on its way to Pickup"), None => format!("{is}, and is not here any more") }, None);
        }
        let Some(tok) = m.token_of(t.who) else {
            // (on the shelves, where anybody can see them; or gone out by the door)
            return if self.on_the_shelves(l).contains(&t.who) || d.firm == Some(l) && d.price.is_some() { found(Still::Kept, format!("{left}; in the Store"), self.head_price(l, t.who).or(d.price)) } else { found(Still::Went, match last { Some((_, Step::Sold(..))) => "sold".into(), Some((_, Step::Fetched(_))) => "had back".into(), Some((_, Step::Sent(to))) => format!("on a lorry, to the scrap works of {}", self.land.history.places.get(to.0 as usize).map_or("another town", |p| p.name.as_str())), _ => "gone".into() }, None) };
        };
        let g = self.works.mills.plans.get(&l);
        // (something has been begun of which they are a part, and nobody has them back any more; and until then it is two coins less than was paid)
        if let Some(o) = m.orders.iter().find(|o| o.no == t.order && t.order != 0) {
            let of = o.things.last().map_or(String::new(), |x| super::wishes::a(&x.kind));
            return if o.things.iter().any(|x| x.come >= super::wishes::Come::Begun) { found(Still::Hangs, format!("it has been begun: is to be {of}"), None) } else { found(Still::Hangs, format!("{left}; is to be {of}, and it has not been begun"), Some(0.0)) };
        }
        let table = m.works.flow.get(tok).is_some_and(|k| k.c.docket.what == bloom_mill::works::What::Work);
        if table { return found(Still::Hangs, "at a table for two; it has been begun".into(), None); }
        let at = m.works.flow.get(tok).map(|t| t.at);
        let pressed = m.works.flow.get(tok).is_some_and(|t| t.c.docket.what == bloom_mill::works::What::Cube);
        let place = match (at, g) {
            (Some(Where::On(w)), Some(g)) => { let w = &g.ways[w as usize]; match w.kind { Kind::Rail => format!("on the Line, at {}", bloom_mill::plan::floor_name(w.floor)), Kind::Cups => "in a cup, going round".into(), _ => format!("on the way, at {}", bloom_mill::plan::floor_name(w.floor)) } }
            (Some(Where::In(s)), Some(g)) => format!("in {}, just now", clip(g.posts[s as usize].make).and_then(called).unwrap_or("something")),
            (Some(Where::Kept(s, n)), Some(g)) => match g.posts[s as usize].id { "vault" => format!("on the wall, place {}", n + 1), "stacker" => "in the stack".into(), "yard" => "in the yard, where one sees it from the street".into(), p => format!("put away: {p}") },
            _ => "somewhere in the house".into(),
        };
        found(if pressed { Still::Pressed } else if matches!(at, Some(Where::Kept(..))) { Still::Kept } else { Still::Hangs }, format!("{left}{}; {place}", if pressed { ", pressed" } else { "" }), costs)
    }

    // ------------------------------------------------------------- and back

    /// Somebody has come for somebody, with the slip or without. It is paid for, and they are called up; they come out over the scales when the Line has brought them round.
    /// Err: what the ledger says.
    pub(in crate::life) fn fetches_back(&mut self, by: Id, l: Place, who: Id) -> Result<f32, Found> {
        let gone = Found { lot: 0, who, name: self.p(who).given.clone(), still: Still::Went, state: "nobody of that name".into(), when: self.clock.t, costs: None };
        let f = self.asks_after(l, who).ok_or(gone)?;
        let Some(price) = f.costs.filter(|_| !matches!(f.still, Still::Ended | Still::Went | Still::Built | Still::Made)) else { return Err(f) };
        // (somebody has ordered something that is to be made of them, and thinks better of it: `wishes.rs`)
        if self.works.mills.at(l).is_some_and(|m| m.orders.iter().any(|o| o.what == Errand::Made && o.lot == f.lot)) { return self.thinks_better_before_the_cut(by, l, who).map(|back| -back).map_err(|_| f); }
        // (they stand in the hall yet, and have not been called: they have only to turn round)
        if let Some(k) = self.works.mills.at(l).and_then(|m| m.gate.iter().position(|a| a.who == who)) {
            if self.p(by).coins < price { return Err(f); }
            self.p_mut(by).coins -= price;
            self.into_the_till(l, price);
            if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(k); }
            if let Some(d) = self.p_mut(who).droid.as_deref_mut() { (d.berth, d.firm) = (crate::droid::Berth::Free, None); }
            self.give_android(who, by);
            self.is_had_back(by, l, who);
            return Ok(price);
        }
        // (a wing of the shop: whoever stands on the shelves is bought like anybody)
        if self.works.mills.at(l).is_none_or(|m| m.token_of(who).is_none()) {
            return if self.p(by).coins >= price && self.bought(who, by, l, price) { self.is_had_back(by, l, who); Ok(price) } else { Err(f) };
        }
        if self.p(by).coins < price { return Err(f); }
        self.p_mut(by).coins -= price;
        self.into_the_till(l, price);
        let now = self.clock.t;
        self.works.mills.next_order += 1;
        let no = self.works.mills.next_order;
        let Some(m) = self.works.mills.at_mut(l) else { return Err(f) };
        let Some(tok) = m.token_of(who) else { return Err(f) };
        m.orders.push(Order { no, what: Errand::Owner, lot: f.lot, by, paid: price, since: now, ..Default::default() });
        let d = &mut m.works.flow.tok_mut(tok).c.docket;
        (d.letter, d.errand, d.order, d.begun) = (Letter::K, Errand::Owner, no, false);
        if let Some(t) = m.lots.iter_mut().rev().find(|t| t.who == who) { t.kept = now + FORTNIGHT; }
        let i = m.inside_mut(who, now);
        (i.hope, i.gone) = (1.0, (i.gone - 0.25).max(0.0));
        self.may_say(l, Voice::Victim, "fetched", who, 0, 1_500);
        // (their half is kept by the clerk, and put on a nail)
        self.gives_up_the_ticket(by, f.lot);
        Ok(price)
    }
    /// They stand on the scales again, or are lifted off a shelf, and somebody has their hand out. What each of them makes of that.
    pub(in crate::life) fn is_had_back(&mut self, by: Id, l: Place, who: Id) {
        let now = self.clock.t;
        // (what was cut out of their pockets is upstairs already, with their number on it: as much of it as nobody has bought is theirs again)
        if let Some(lot) = self.works.mills.at(l).and_then(|m| m.page_of(who)).map(|t| t.no) { self.has_it_back(l, who, lot); }
        self.is_marked(l, who, by);
        let signed = self.p(who).droid.as_deref().and_then(|d| d.marks.as_deref()).map_or(0, |m| m.by);
        if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.lots.iter_mut().rev().find(|t| t.who == who)) { t.steps.push((now, Step::Fetched(by))); }
        self.deed(Deed::Fetched, by, who, l.0, None, String::new());
        let q = self.p_mut(who);
        q.mood.add("joy", 0.5);
        q.mood.fade_one("fear", 0.4);
        let t = q.tie_mut(by, now);
        // (it was they who signed. One is glad, and one does not forget it)
        if signed == by { (t.like, t.trust) = ((t.like + 0.15).min(1.0), t.trust.min(0.0)); } else { (t.like, t.trust, t.known) = ((t.like + 0.6).min(1.0), (t.trust + 0.5).min(1.0), t.known.max(0.4)); }
        if by > PLAYER {
            let b = self.p_mut(by);
            b.mood.add("joy", 0.35);
            b.mood.fade_one("shame", 0.4);
        }
    }
    /// And whoever has come too late.
    pub(in crate::life) fn is_too_late(&mut self, by: Id, l: Place, f: &Found) {
        if by <= PLAYER { return; }
        let now = self.clock.t;
        let like = self.p(by).tie(f.who).map_or(0.0, |t| t.like).max(0.1);
        let signed = self.works.mills.at(l).and_then(|m| m.lots.iter().rev().find(|t| t.who == f.who)).is_some_and(|t| t.by == by);
        let b = self.p_mut(by);
        b.mood.add("grief", 0.25 + 0.6 * like);
        if signed { b.mood.add("shame", 0.4); }
        b.note(now, format!("I went for {}. It was too late. They were very civil about it.", f.name), 0.9, vec![f.who]);
    }

    /// An objection, in triplicate. They are heard by wire from where they hang; and now and then a letter on a docket is another one afterwards.
    pub(in crate::life) fn appeals(&mut self, by: Id, l: Place, who: Id) -> bool {
        self.appeals_on(by, l, who, 0.0)
    }
    /// The same, where there is something to be said for it (`wall.rs`): so much the oftener it is granted.
    pub(super) fn appeals_on(&mut self, by: Id, l: Place, who: Id, lean: f32) -> bool {
        let now = self.clock.t;
        let word = self.p(by);
        let known = word.tie(who).map_or(0.0, |t| t.known).max(if by == PLAYER { 0.3 } else { 0.0 });
        let rank = if matches!(word.role, crate::life::person::Role::Mayor | crate::life::person::Role::Ruler | crate::life::person::Role::Judge | crate::life::person::Role::Captain) { 0.4 } else { 0.0 };
        let mut r = Rng::new(hash(self.seed, &[by as i64, who as i64, (now / DAY) as i64, 0xF09]));
        let odds = 0.10 + 0.22 * known + rank + lean;
        let Some(m) = self.works.mills.at_mut(l) else { return false };
        let Some(tok) = m.token_of(who) else { return false };
        let heard = r.chance(odds);
        let i = m.inside_mut(who, now);
        i.hope = if heard { 1.0 } else { i.hope * 0.6 };
        if heard {
            let d = &mut m.works.flow.tok_mut(tok).c.docket;
            if !d.begun { d.letter = Letter::K; }
            if let Some(t) = m.lots.iter_mut().rev().find(|t| t.who == who) { t.kept = now + 3.0 * DAY; }
        }
        heard
    }
    /// Something over the counter for whoever sees to it, so that they are off before it begins. Mostly it is done.
    pub(in crate::life) fn tips(&mut self, by: Id, l: Place, who: Id, coins: f32) -> bool {
        if coins < 1.0 || self.p(by).coins < coins { return false; }
        let now = self.clock.t;
        self.p_mut(by).coins -= coins;
        self.into_the_till(l, coins);
        let mut r = Rng::new(hash(self.seed, &[by as i64, who as i64, (now / HOUR) as i64, 0x71B5]));
        let done = r.chance((0.45 + 0.06 * coins).min(0.95));
        if let Some(t) = self.works.mills.at_mut(l).filter(|_| done).and_then(|m| m.lots.iter_mut().rev().find(|t| t.who == who)) { t.ticks.off = true; }
        if done { if let Some(a) = self.works.mills.at_mut(l).and_then(|m| m.gate.iter_mut().find(|a| a.who == who)) { a.calm = true; } }
        done
    }

    // ------------------------------------------------------------- by night, in the kitchen

    /// Some of those who signed think better of it. The fortnight is for them, and most of them do not come.
    pub(in crate::life) fn thinks_better_of_it(&mut self, l: Place) {
        let now = self.clock.t;
        let day = (now / DAY).floor() as i64;
        let Some(m) = self.works.mills.at(l) else { return };
        let v: Vec<(Id, Id)> = m.lots.iter().filter(|t| t.by > PLAYER && t.who != 0 && now - t.when < FORTNIGHT + 4.0 * DAY && now - t.when > 0.4 * DAY && !t.steps.iter().any(|s| matches!(s.1, Step::Fetched(_) | Step::Sold(..)))).map(|t| (t.by, t.who)).collect();
        for (by, who) in v {
            let b = self.p(by);
            if !b.alive() || b.town != l.0 || self.live.contains(&by) || self.is_away(by) || self.works.wants.contains_key(&by) || !b.adult(&self.clock) { continue; }
            let mut r = Rng::new(hash(self.seed, &[by as i64, who as i64, day, 0xBE77]));
            let (like, soft) = (b.tie(who).map_or(0.0, |t| t.like), b.nature().temper.empathy);
            let p = (0.004 + 0.085 * like.max(0.0) + 0.05 * (b.mood.shame + b.mood.grief) * soft).clamp(0.0, 0.3);
            if !r.chance(p) || b.coins < 8.0 { continue; }
            let much = (0.7 + 0.4 * like).min(1.0);
            self.works.wants.insert(by, Want { aim: Aim::Fetch, whom: who, seat: None, much, coins: 0.0, since: now, tried: 0 });
        }
    }
    /// Somebody of the town has thought about it for long enough. As long as the house is fed as it eats it pays over the odds, and that goes round: they put on their hat, tell theirs to put on theirs,
    /// and are on the way, the two of them, on foot (`now`); and at other times it is written down in their head, and they go when they have a free day. Who, and whom.
    pub(super) fn the_town_gives_one_up(&mut self, l: Place, at_once: bool, r: &mut Rng) -> Option<(Id, Id)> {
        let now = self.clock.t;
        let v: Vec<(Id, Id, f32)> = self.towns.get(l.0 as usize)?.folk.iter().filter_map(|id| {
            let q = self.p(*id);
            let d = q.droid.as_deref().filter(|d| q.alive() && d.owner > PLAYER && d.torso.is_some() && d.berth == Berth::Free && d.price.is_none() && d.moves())?;
            let o = self.p(d.owner);
            let busy = |i: Id| self.live.contains(&i) || self.is_away(i) || self.works.wants.contains_key(&i) || self.p(i).plight.is_some();
            if !o.alive() || o.made() || !o.adult(&self.clock) || o.town != l.0 || busy(*id) || busy(d.owner) || q.follows == PLAYER || self.being_seen_to(*id, None) { return None; }
            let like = o.tie(*id).map_or(0.0, |t| t.like);
            let poor = (1.0 - o.coins / 50.0).clamp(0.0, 1.0);
            // (nobody gives up whom they cannot do without; and whoever is soft thinks about it once more)
            let w = (0.10 + 0.9 * (1.0 - d.health()) + 0.5 * poor + 0.6 * (-like).max(0.0)) * (1.05 - like).clamp(0.05, 1.2) * (1.3 - o.nature().temper.empathy).max(0.15);
            Some((d.owner, *id, w))
        }).collect();
        // (where there are only a few of them left in the town people hold on to them)
        if v.is_empty() || !r.chance(v.len() as f32 / (v.len() as f32 + 5.0)) { return None; }
        let w: Vec<f32> = v.iter().map(|x| x.2).collect();
        let (owner, it, _) = v[r.weighted(&w)];
        let aim = if self.would_trade(owner, it, 0.65) { Aim::Trade } else { Aim::Sell };
        self.works.wants.insert(owner, Want { aim, whom: it, seat: None, much: 1.0, coins: 0.0, since: now, tried: 0 });
        if at_once {
            if let Some(e) = self.arrange(owner, crate::life::mind::Goal::Refit, "it has been decided") {
                let from = self.whereabouts(owner);
                self.drop_errand(owner);
                self.p_mut(owner).at = from;
                self.set(owner, e);
            }
        }
        Some((owner, it))
    }
    /// Somebody stands at the counter and has come for somebody. True: it is settled, one way or the other, and what came of it.
    pub(in crate::life) fn comes_for_somebody(&mut self, id: Id, w: Want, l: Place) -> Option<Dealt> {
        let name = self.p(w.whom).given.clone();
        match self.fetches_back(id, l, w.whom) {
            Ok(n) => Some(Dealt { what: name, bill: n, ..Dealt::default() }),
            Err(f) if f.costs.is_some_and(|c| c > self.p(id).coins) && !matches!(f.still, Still::Ended | Still::Went | Still::Built) => None,
            Err(f) => { self.is_too_late(id, l, &f); Some(Dealt { what: name, late: Some(f), ..Dealt::default() }) }
        }
    }

    /// One of theirs has been told that there is such a place. It does as it is told, for a while; and it has something to lie awake with.
    pub(in crate::life) fn is_threatened_with_it(&mut self, owner: Id, id: Id) {
        let now = self.clock.t;
        let nerve = self.p(id).nature().temper.neuro;
        let q = self.p_mut(id);
        q.mood.add("fear", 0.12 + 0.25 * nerve);
        q.need.safety = (q.need.safety - 0.15).max(0.0);
        let t = q.tie_mut(owner, now);
        (t.like, t.trust, t.fear) = ((t.like - 0.08).max(-1.0), (t.trust - 0.15).max(-1.0), (t.fear + 0.12 + 0.1 * nerve).min(1.0));
        if let Some(d) = q.droid.as_deref_mut() { d.dread = (d.dread + 0.02 + 0.04 * nerve).min(1.0); }
        let name = self.p(owner).given.clone();
        if !self.p(id).journal.iter().any(|n| now - n.when < 5.0 * DAY && n.who.contains(&owner) && n.text.contains("such a place")) {
            self.p_mut(id).note(now, format!("{name} says that there is such a place, and that nobody asks one why. I have done the floor twice."), 0.7, vec![owner]);
        }
    }

    /// The player, or somebody, has promised to take a word to somebody; and here they are, and it is said.
    pub(in crate::life) fn word_has_come(&mut self, bearer: Id, dear: Id, from: Id) -> bool {
        let Some(l) = self.works.mills.all.iter().find(|m| m.1.minds.iter().any(|i| i.who == from)).map(|m| m.0) else { return false };
        let now = self.clock.t;
        let Some(i) = self.works.mills.at_mut(l).map(|m| m.inside_mut(from, now)) else { return false };
        if i.word == Word::Taken || i.dear != dear { return false; }
        i.word = Word::Taken;
        i.hope = (i.hope + 0.1).min(1.0);
        self.hears_where_they_are(dear, from, l, bearer);
        let t = self.p_mut(dear).tie_mut(bearer, now);
        t.trust = (t.trust + 0.15).min(1.0);
        true
    }
    /// Those whom somebody has promised to tell somebody about, and has not yet: whom, and about whom.
    pub fn words_to_take(&self, bearer: Id) -> Vec<(Id, Id)> {
        self.works.mills.all.iter().flat_map(|m| m.1.minds.iter()).filter(|i| i.bearer == bearer && i.word == Word::Promised).map(|i| (i.dear, i.who)).collect()
    }
    /// What goes on in whoever hangs somewhere, for whoever asks from outside.
    pub fn how_it_is_in_there(&self, who: Id) -> Option<(Place, &Inside)> {
        self.works.mills.all.iter().find_map(|m| m.1.inside(who).filter(|_| m.1.token_of(who).is_some()).map(|i| (m.0, i)))
    }
}
/// Is that somebody who is at a works to be weighed, by what they are? (For whoever draws up lists.)
pub fn is_somebody(it: &It) -> bool {
    matches!(it, It::Soul(_) | It::Pair(..))
}
/// He, him, his.
pub fn pronouns(q: &Person) -> [&'static str; 3] {
    match q.droid.as_deref() {
        Some(d) => { let p = crate::droid::names::pronoun(d.model().voice); [p[0], p[1], p[2]] }
        None if q.male => ["he", "him", "his"],
        None => ["she", "her", "her"],
    }
}

// ---------------------------------------------------------------------------------------- the same in sight

/// How somebody is behind a counter who was born, and does it from nine to six.
pub(in crate::life) fn behind_a_counter(q: &Person) -> Temper {
    let n = q.nature();
    let t = &n.temper;
    let v = [(Temper::Exact, 0.7 * t.consc), (Temper::Fond, 0.5 * t.agree + 0.25 * t.extra), (Temper::Sour, 0.55 * (1.0 - t.agree) + 0.2 * (1.0 - t.extra)), (Temper::Soft, 0.75 * t.empathy * t.neuro + 0.1), (Temper::Keen, 0.45 * t.extra + 0.25 * t.novelty)];
    v.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(Temper::Exact, |v| v.0)
}
fn takes(t: &str) -> f32 {
    1.2 + t.chars().count() as f32 * 0.052
}

impl Stage {
    /// It has been agreed on; and while it is written down somebody says why, and somebody says that it is on the board, and whoever it is about says what there is still to be said.
    /// So many seconds of it; nothing, if that is not the house for it.
    pub(in crate::life) fn words_at_the_scales(&mut self, a: &mut Live, l: Place, w: &Want, b: &Dealt) -> Option<f32> {
        if self.soc.arch(l) != RECYCLER || a.id <= PLAYER { return None; }
        let kind = match w.aim { Aim::Sell | Aim::Trade => 0, Aim::Fetch => 1, Aim::Fill if w.whom != a.id => 2, Aim::Buy => 3, _ => return None };
        let mut r = Rng::new(hash(self.soc.seed, &[a.id as i64, w.whom as i64, (self.soc.clock.t / HOUR) as i64, 0x5CA1]));
        let clock = self.soc.clock;
        let q = self.soc.p(if w.whom != 0 { w.whom } else { a.id });
        let [they, them, their] = pronouns(q);
        let mut k = Known::new().with("they", they).with("them", them).with("their", their).with("name", q.given.clone()).with("today", crate::time::DAYS[clock.weekday()]).with("day", if clock.hour() < 12.0 { "morning" } else { "afternoon" });
        let slip = self.soc.asks_after(l, w.whom);
        if let Some(f) = &slip { k.set("no", f.lot.to_string()); }
        let f = b.late.as_ref().or(slip.as_ref());
        if let Some(f) = f {
            k.set("state", f.state.clone());
            k.set("when", ago((clock.t - f.when) / DAY, clock.hour()));
        }
        let bent = if b.keeper != 0 { behind_a_counter(self.soc.p(b.keeper)) } else { Temper::Exact };
        let owner = |s: &str, r: &mut Rng, k: &Known| pick(&[OWNERS], Voice::Watcher, s, Temper::Any, k, &|_| false, r);
        let why = self.soc.works.mills.at(l).and_then(|m| m.lots.iter().rev().find(|t| t.who == w.whom)).and_then(|t| Why::ALL.into_iter().find(|y| y.text() == t.why)).unwrap_or(Why::None);
        // ---- who says something, to whom, and what, one after the other
        let mut v: Vec<(Id, Id, Option<String>)> = vec![];
        let (me, him, it) = (a.id, b.keeper, w.whom);
        match kind {
            0 => {
                let first = if w.aim == Aim::Trade && r.chance(0.4) { "trade" } else { why.topic() };
                v.push((me, him, owner(first, &mut r, &k)));
                v.push((him, me, over_the_counter(if r.chance(0.35) { "list" } else { "intake" }, &k, bent, &mut r)));
                let m = super::victims::manner(self.soc.p(it), self.soc.works.mills.at(l).and_then(|m| m.inside(it)));
                let left = |s: &str, r: &mut Rng, k: &Known| pick(&[BROUGHT], Voice::Victim, s, m, k, &|_| false, r);
                if b.with != 0 && r.chance(0.7) {
                    v.push((it, b.with, left("handover", &mut r, &k)));
                    v.push((b.with, it, pick(&[BROUGHT], Voice::Victim, "handover.new", Temper::Any, &k, &|_| false, &mut r)));
                } else { v.push((it, me, left("left", &mut r, &k))); }
                v.push((me, him, owner(if r.chance(0.4) { "sign" } else { "paid" }, &mut r, &k)));
                v.push((me, it, owner(if b.looks { "looks" } else { "looks.not" }, &mut r, &k)));
            }
            1 => {
                v.push((me, him, owner("fetch", &mut r, &k)));
                v.push((him, me, over_the_counter(if b.late.is_some() { "too late" } else { "found" }, &k, bent, &mut r)));
                if b.late.is_some() { v.push((me, him, owner("late", &mut r, &k))); }
            }
            2 => { v.push((me, him, owner("arm", &mut r, &k))); v.push((him, me, over_the_counter("store", &k, bent, &mut r))); }
            _ => { v.push((me, 0, owner("window", &mut r, &k))); v.push((him, me, over_the_counter("store", &k, bent, &mut r))); }
        }
        let mut at = 0.0f32;
        for (who, to, t) in v {
            let Some(t) = t.filter(|_| who != 0 && (who == me || self.at.contains_key(&who) && self.soc.p(who).alive() && (!self.soc.p(who).made() || self.soc.p(who).wakeful()))) else { continue };
            let secs = takes(&t);
            if at == 0.0 && who == me { self.speak(a, to, t, 0.45); } else { self.mail.push((who, Msg::Later { from: to, text: t, secs: at.max(0.05) })); }
            at += secs + 0.5;
        }
        if kind == 0 {
            if let Some(b) = self.get_mut(it) { if b.react == (React::Follow { who: me }) { b.react = React::None; } }
            // (they stop once at the door, or they do not)
            let (door, scales) = (Vec3::from(self.soc.entry(l)), self.get(it).map_or(a.pos, |x| x.eye()));
            if b.looks {
                a.plan.insert(1.min(a.plan.len()), Does::Do { act: Act::None, secs: 2.6, at: Some(scales) });
                a.plan.insert(1.min(a.plan.len()), Does::Face(scales));
            }
            a.plan.insert(1.min(a.plan.len()), Does::Go { to: door, ok: 2.2, pace: if b.looks { crate::life::live::Pace::Walk } else { crate::life::live::Pace::Brisk } });
        }
        Some(at)
    }

    /// On the way there, one beside the other. One of them has said that it is only the knee, or has not; and the other knows better, or does not.
    pub(in crate::life) fn on_the_way_there(&mut self) {
        let v: Vec<(Id, Id, Place)> = self.live.iter().flatten().filter_map(|a| {
            let e = self.soc.errands[a.id as usize].as_ref()?;
            let l = e.lot.filter(|l| e.goal == Goal::Refit && self.soc.arch(*l) == RECYCLER)?;
            let w = self.soc.works.wants.get(&a.id).filter(|w| matches!(w.aim, Aim::Sell | Aim::Trade) && w.whom != 0)?;
            Some((a.id, w.whom, l))
        }).collect();
        for (owner, it, l) in v {
            let (Some(a), Some(b)) = (self.get(owner), self.get(it)) else { continue };
            // ---- they go there together: it has been told to come along, and it keeps a step behind
            let far = (a.pos - b.pos).length();
            let there = self.soc.land.lot_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32) == Some(l);
            if !there && far < 18.0 && b.react.is_none() && b.chat.is_none() && !b.put && !b.busy_with_you && b.bound == Bound::Free && b.stance == Stance::Stand {
                if let Some(b) = self.get_mut(it) { b.react = React::Follow { who: owner }; }
                continue;
            }
            if (a.pos - b.pos).length() > 6.0 || (a.pos - self.you.pos).length() > 24.0 || a.vel.length() < 0.3 || a.say.is_some() || b.say.is_some() || !a.react.is_none() { continue; }
            let slot = (self.time / 11.0) as i64;
            let mut r = Rng::new(hash(self.soc.seed, &[owner as i64, it as i64, slot, 0x3A7]));
            // (one thing in eleven seconds or so, and not on the stroke)
            if (self.time / 11.0).fract() > 0.05 || !r.chance(0.75) || self.soc.works.mills.ear.way.iter().any(|w| *w == (owner, slot)) { continue; }
            self.soc.works.mills.ear.way.retain(|w| w.1 >= slot - 1);
            self.soc.works.mills.ear.way.push((owner, slot));
            let t = self.soc.p(owner).nature().temper;
            let honest = 0.35 * t.consc + 0.35 * t.empathy + 0.3 * t.self_control > 0.30 + 0.45 * crate::rng::hash01(self.soc.seed, &[owner as i64, it as i64, 0x11E]);
            let knows = honest || self.soc.knows_what_it_is_for(it);
            let turn = r.chance(0.5);
            let q = self.soc.p(it);
            let [they, them, their] = pronouns(q);
            let k = Known::new().with("they", they).with("them", them).with("their", their).with("name", q.given.clone()).with("day", if self.soc.clock.hour() < 12.0 { "morning" } else { "afternoon" });
            let (who, to, text) = if turn { (owner, it, pick(&[OWNERS], Voice::Watcher, if honest { "way.truth" } else { "way.lie" }, Temper::Any, &k, &|t| self.soc.works.mills.ear.had(t), &mut r)) } else {
                (it, owner, pick(&[BROUGHT], Voice::Victim, if knows { "way.knows" } else { "way.not" }, super::victims::manner(q, None), &k, &|t| self.soc.works.mills.ear.had(t), &mut r))
            };
            let Some(text) = text else { continue };
            self.soc.works.mills.ear.keep(&text);
            self.says_there(who, to, text, 0.4);
            if knows && who == it { if let Some(b) = self.get_mut(it) { b.feel("fear", 0.12); } }
        }
    }
}
/// How long ago that was, as somebody says it who has it before them in writing.
pub(in crate::life) fn ago(days: f64, hour: f32) -> String {
    match days {
        d if d < 0.02 => "a minute ago".into(),
        d if d < 0.12 => "within the hour".into(),
        d if d * 24.0 < hour as f64 => "this morning".into(),
        d if d < 1.6 => "yesterday".into(),
        d if d < 12.0 => format!("{} days ago", super::talk::times(d.round() as u32)),
        d if d < 45.0 => "last month".into(),
        _ => "some time ago".into(),
    }
}
/// What the keeper turns to, when somebody has come in who is being looked at. (For whoever draws up the stage.)
pub(in crate::life) fn eyes_on(a: &mut Live, at: Vec3, who: Id, until: f32) {
    a.focus = Focus { at, who, pull: 1.0, until };
    let _ = yaw_of(at - a.pos);
}
