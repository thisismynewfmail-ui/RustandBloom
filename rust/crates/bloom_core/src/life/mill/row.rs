//! Those who stand in the row behind the Intake, each on a round plate, one behind the other.
//!
//! For another minute everything they have is theirs, and they see what is done to the one before them. So each of them does something about it, once, while they are out over the shaft ([`Society::those_in_the_row`]):
//! begs for the one thing, shuts a hand on it, gives it to whoever stands next to them, throws it down the hole rather than let anybody have it, says whose it was; or not a word. That is who they are,
//! and none of it is only said: what has been given to somebody is in that one's bag, and what has been thrown lies where it has fallen. From one machine to the next they learn how it goes,
//! and hold out what they would have hidden, or hide what they would have held out. And behind the last of them they have two hands, and nothing in them.
//!
//! What went is remembered ([`Inside::lost`]), and if they come out it is in their hands for years: they go to a pocket, and it is empty ([`Marks`](super::victims::Marks)).

use super::belongings::{all_they_have, the, Has, Nook};
use super::victims::About;
use super::{Id, It, Place, Ware};
use crate::anim::clip::Act;
use crate::droid::Seat;
use crate::life::item::{Stack, COIN};
use crate::life::person::{Deed as Did, Memory, PLAYER};
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::rng::{hash, Rng};
use bloom_mill::flow::{Graph, Kind, Ms, St, Tok, Where};
use bloom_mill::score::{Deed, Voice};
use bloom_mill::station::sort;
use bloom_mill::works::ROW;
use glam::Vec3;
use rustc_hash::FxHashSet;
use serde::{Deserialize, Serialize};

/// What somebody does who is about to lose everything they have with them, and knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Parting {
    /// for the one thing
    Begs,
    /// shuts a hand on it
    Fist,
    /// to whoever stands behind them, or before them
    Gives,
    /// down the hole: then nobody has it
    Throws,
    /// says who gave it to them, or whose it is
    Whose,
    Silent,
}
impl Parting {
    pub const ALL: [Parting; 6] = [Parting::Begs, Parting::Fist, Parting::Gives, Parting::Throws, Parting::Whose, Parting::Silent];
}

/// Something that has gone, and how much they minded: 0 .. 255.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lost { pub what: String, pub dear: u8 }

impl Society {
    /// Every five seconds: whoever stands on a plate just now, and has not done anything yet about what comes next.
    pub(in crate::life) fn those_in_the_row(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at(l) else { return };
        let v: Vec<(Tok, Id, u8, f32)> = m.works.flow.toks.iter().filter_map(|t| {
            let Where::On(w) = t.at else { return None };
            let q = &g.ways[w as usize];
            if q.kind != Kind::Plate { return None; }
            let at = m.works.flow.along(t.id)?.1 as f32 / q.um.max(1) as f32;
            let k = match q.to { bloom_mill::flow::End::At(s) => ROW.iter().position(|r| *r == g.posts[s as usize].id).unwrap_or(ROW.len()), _ => return None };
            Some((t.id, t.c.who()?, k as u8, at))
        }).collect();
        let now = self.clock.t;
        for (tok, id, k, at) in v {
            // (out over the shaft, and not at the door yet)
            if k == 0 && at < 0.40 || !self.p(id).wakeful() { continue; }
            let Some(i) = self.works.mills.at_mut(l).map(|m| m.inside_mut(id, now)) else { return };
            if i.row >> k & 1 == 1 { continue; }
            i.row |= 1 << k;
            let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, id as i64, k as i64, 0x40E0]));
            let a = self.about_them(l, g, tok);
            match k {
                0 => { self.parts_with_it(l, id, &a, &mut r); }
                1..=3 => self.has_seen_how_it_goes(l, id, k as usize, &a, &mut r),
                _ => self.has_two_hands(l, id, &a, &mut r),
            }
        }
    }
    /// And whoever is through, and has something in their hand again that they had given up: somebody has had it off the belt, or has bought it upstairs, and has brought it to them.
    pub(in crate::life) fn those_who_have_it_again(&mut self, l: Place) {
        let v: Vec<(Id, String)> = self.works.mills.at(l).map_or(vec![], |m| m.minds.iter().filter(|i| i.row >> ROW.len() & 1 == 1 && !i.lost.is_empty()).filter_map(|i| {
            let q = self.p(i.who);
            if q.hand.is_none() && q.bag.is_empty() { return None; }
            Some((i.who, i.lost.iter().find(|x| Society::has_again(q, &x.what))?.what.clone()))
        }).collect());
        let now = self.clock.t;
        for (id, what) in v {
            let Some(m) = self.works.mills.at_mut(l) else { return };
            let i = m.inside_mut(id, now);
            i.lost.retain(|x| x.what != what);
            i.hope = (i.hope + 0.25).min(1.0);
            self.people[id as usize].mood.add("joy", 0.3);
            self.has_been_brought(id, &what);
            self.may_say_of(l, Voice::Victim, "again", id, 0, 300, Some(what));
        }
    }
    /// If it was given to them, and they know by whom, that is something that they will not forget.
    pub(super) fn has_been_brought(&mut self, id: Id, what: &str) {
        let now = self.clock.t;
        let bare = what.trim_start_matches("the ");
        let q = &mut self.people[id as usize];
        let Some(by) = q.memory.iter().rev().find(|m| m.act == Did::Gift && m.to == id && m.by != id && now - m.when < crate::time::DAY && m.note.contains(bare)).map(|m| m.by) else { return };
        let t = q.tie_mut(by, now);
        (t.like, t.trust) = ((t.like + 0.25).min(1.0), (t.trust + 0.30).min(1.0));
        let who = self.p(by).given.clone();
        self.people[id as usize].note(now, format!("{who} has brought me {what} back. I had stopped thinking that anybody would."), 0.85, vec![by]);
    }
    /// The one thing somebody minds most of all that they still have, if they mind any.
    pub(super) fn dearest_thing(&self, l: Place, id: Id) -> Option<(Has, f32)> {
        let q = self.p(id);
        let fist = self.works.mills.at(l).and_then(|m| m.inside(id)).map_or(0, |i| i.fist);
        all_they_have(q, fist).into_iter().map(|h| { let d = self.holds_dear(q, &h.it); (h, d) }).max_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// How readily each of them would be done by somebody like that.
    fn partings(&self, id: Id, h: &Has, dear: f32, a: &About) -> [(Parting, f32); 6] {
        let q = self.p(id);
        let (t, m) = (&q.nature().temper, &q.mood);
        let tag = |w: &str| q.has_tag(w) as u8 as f32;
        let hand = q.droid.as_deref().is_some_and(|d| d.has(Seat::ArmL) || d.has(Seat::ArmR));
        let near = a.near.into_iter().filter(|n| *n != 0 && self.p(*n).wakeful()).map(|n| q.tie(n).map_or(0.0, |t| t.like.max(0.0))).fold(-1.0, f32::max);
        let light = super::belongings::in_a_fist(&h.it);
        let somebody = super::belongings::sort_of(&h.it) == sort::SOMEBODY;
        let by = self.whose_that_was(id, &h.it);
        [
            (Parting::Begs, 0.10 + 1.0 * m.fear * dear + 0.6 * t.neuro * dear - 0.3 * t.self_control),
            (Parting::Fist, if hand && light && !somebody && h.nook != Nook::Hidden { (0.10 + 0.7 * t.neuro + 0.4 * tag("sly") + 0.3 * tag("greedy")) * (0.4 + dear) } else { 0.0 }),
            (Parting::Gives, if near >= 0.0 && !somebody && h.it.id != COIN { (0.05 + 0.8 * t.bond * t.empathy + 0.8 * near) * dear } else { 0.0 }),
            (Parting::Throws, if hand && light && !somebody { (0.75 * t.aggro + 0.35 * m.anger + 0.3 * tag("proud")) * (0.3 + 0.5 * dear) } else { 0.0 }),
            (Parting::Whose, if by != 0 { 0.10 + 0.5 * t.extra + 0.5 * t.bond } else { 0.0 }),
            (Parting::Silent, 0.20 + 0.6 * t.self_control + 0.5 * m.grief + 0.6 * (1.0 - dear)),
        ].map(|(k, w)| (k, w.max(0.0)))
    }
    /// Whose it is, or who gave it to them: somebody whom they know by name.
    pub(super) fn whose_that_was(&self, id: Id, s: &Stack) -> Id {
        let q = self.p(id);
        let by = if s.owner != 0 && s.owner != id { s.owner } else { self.whose_gift(q, s) };
        if by != 0 && (by as usize) < self.people.len() && q.tie(by).is_some_and(|t| t.known > 0.1) { by } else { 0 }
    }
    /// It is the first of them that is next, and one more minute. Says what they did.
    pub(super) fn parts_with_it(&mut self, l: Place, id: Id, a: &About, r: &mut Rng) -> Option<Parting> {
        let Some((h, dear)) = self.dearest_thing(l, id) else {
            // (whoever has nothing is no better off: they are not believed)
            if r.chance(0.5) { self.may_say_of(l, Voice::Victim, "poor", id, a.hand, 200, None); }
            return None;
        };
        let v = self.partings(id, &h, dear, a);
        let k = v[r.weighted(&v.map(|x| x.1))].0;
        self.does_part_with_it(l, id, k, &h, dear, a);
        Some(k)
    }
    pub(super) fn does_part_with_it(&mut self, l: Place, id: Id, k: Parting, h: &Has, dear: f32, a: &About) {
        let now = self.clock.t;
        let name = Some(the(&h.it));
        match k {
            Parting::Begs => {
                self.may_say_of(l, Voice::Victim, "mine", id, a.hand, 200, name);
                let Some(m) = self.works.mills.at_mut(l) else { return };
                let i = m.inside_mut(id, now);
                (i.begged, i.hope) = (i.begged.saturating_add(1), (i.hope - 0.02).max(0.0));
            }
            Parting::Fist => {
                let Some(m) = self.works.mills.at_mut(l) else { return };
                m.inside_mut(id, now).fist = h.it.id;
                self.may_say_of(l, Voice::Victim, "fist", id, a.hand, 200, name);
            }
            Parting::Gives => {
                // (to the one behind rather than to the one before: there it is safe for a minute longer)
                let Some(to) = [a.near[1], a.near[0]].into_iter().find(|n| *n != 0 && self.p(*n).wakeful()) else { return };
                let Some(s) = self.comes_out_of(id, h) else { return };
                let it = s.clone();
                if let Some(s) = self.people[to as usize].bag.add(s) { let _ = self.people[id as usize].bag.add(s); return; }
                self.is_said_of_it(l, id, &it, super::belongings::PASSED);
                self.may_say_of(l, Voice::Victim, "passed", id, a.hand, 200, name);
                self.knows_a_little_more(to, id, 0.10, 0.10);
                self.knows_a_little_more(id, to, 0.05, 0.05);
                let t = self.people[to as usize].tie_mut(id, now);
                t.trust = (t.trust + 0.08).min(1.0);
                for q in [id, to] { if self.live.contains(&q) { self.works.touched.push(q); } }
            }
            Parting::Throws => {
                let Some(s) = self.comes_out_of(id, h) else { return };
                self.may_say_of(l, Voice::Victim, "thrown", id, a.hand, 900, name);
                self.people[id as usize].mood.add("anger", 0.05);
                self.loses(l, id, &s, dear);
                self.is_said_of_it(l, id, &s, super::belongings::THROWN);
                // (whoever looks on sees it fall. Where nobody is it is so many grams at the bottom)
                if self.live.contains(&id) { self.works.mills.ear.thrown.push((id, s)); self.works.touched.push(id); } else { self.is_scrap(l, &s); }
            }
            Parting::Whose => self.may_say_of(l, Voice::Victim, "hers", id, a.hand, 200, name),
            Parting::Silent => self.frightens(id, 0.03),
        }
    }
    /// Nobody has taken it off them; and on their page it says what has become of it all the same.
    fn is_said_of_it(&mut self, l: Place, id: Id, s: &Stack, to: u8) {
        if let Some(lot) = self.works.mills.at(l).and_then(|m| m.page_of(id)).map(|t| t.no) { self.is_listed(l, lot, s, to); }
    }
    fn comes_out_of(&mut self, id: Id, h: &Has) -> Option<Stack> {
        self.comes_out(id, &super::belongings::Held { n: 0, at: h.at, id: h.it.id })
    }
    /// They have been past one of them, or have seen what was done to whoever stands before them, and draw a conclusion: some hold out what is left, so that nobody has to look for it; some shut a hand.
    fn has_seen_how_it_goes(&mut self, l: Place, id: Id, k: usize, a: &About, r: &mut Rng) {
        let now = self.clock.t;
        let Some((h, dear)) = self.dearest_thing(l, id) else {
            if r.chance(0.3) { self.may_say_of(l, Voice::Victim, "poor", id, a.hand, 100, None); }
            return;
        };
        let name = Some(the(&h.it));
        let q = self.p(id);
        let t = &q.nature().temper;
        let (holds_out, shuts) = ((0.15 + 0.5 * t.agree + 0.3 * t.neuro) * (1.0 - 0.6 * dear), (0.10 + 0.6 * t.neuro + 0.3 * (1.0 - t.agree)) * dear);
        let (small, free) = (super::belongings::in_a_fist(&h.it), q.hand.is_none() && q.droid.as_deref().is_some_and(|d| d.has(Seat::ArmL) || d.has(Seat::ArmR)));
        let hidden = self.works.mills.at(l).and_then(|m| m.inside(id)).is_some_and(|i| i.fist != 0);
        let x = r.f32();
        if free && small && h.it.id != COIN && x < 0.35 * holds_out {
            // (then it is had out of their hand by whoever is next)
            if let Some(s) = self.comes_out_of(id, &h) { self.people[id as usize].hand = Some(s); if self.live.contains(&id) { self.works.touched.push(id); } }
            self.may_say_of(l, Voice::Victim, "handed", id, a.hand, 100, name);
        } else if free && small && !hidden && h.it.id != COIN && x > 1.0 - 0.45 * shuts {
            if let Some(m) = self.works.mills.at_mut(l) { m.inside_mut(id, now).fist = h.it.id; }
            self.may_say_of(l, Voice::Victim, "fist", id, a.hand, 100, name);
        } else if k == 3 && r.chance(0.4 + 0.3 * dear) {
            self.may_say_of(l, Voice::Victim, "mine", id, a.hand, 100, name);
        } else if a.near[0] != 0 && r.chance(0.35) { self.may_say_of(l, Voice::Victim, "watches", id, a.hand, 100, name); }
        self.frightens(id, 0.03);
    }
    /// They are through, and go past whoever has it all before him now.
    fn has_two_hands(&mut self, l: Place, id: Id, a: &About, r: &mut Rng) {
        let now = self.clock.t;
        let lost = self.works.mills.at(l).and_then(|m| m.inside(id)).and_then(|i| i.lost.iter().max_by_key(|x| x.dear)).cloned();
        let q = &mut self.people[id as usize];
        q.need.safety = (q.need.safety - 0.10).max(0.0);
        if let Some(x) = &lost {
            q.mood.add("grief", 0.10 * x.dear as f32 / 255.0);
            if x.dear > 120 { q.note(now, format!("They have taken {}, and everything else that I had with me, and there was a receipt. I saw it lie on the belt with my number on it.", x.what), 0.55, vec![]); }
        }
        if r.chance(0.65) { self.may_say_of(l, Voice::Victim, "bare", id, a.hand, 400, lost.map(|x| x.what)); }
    }

    // ------------------------------------------------------------- it goes

    /// So many of their things have been taken off them just now: what that is to them, and who had the lever.
    pub(super) fn minds_that_it_went(&mut self, l: Place, s: St, who: Id, v: &[Stack]) {
        let now = self.clock.t;
        let (by, town) = (self.at_it(l, s).0, self.p(who).town);
        let awake = self.p(who).wakeful();
        let all: Vec<(String, f32, Id)> = { let q = self.p(who); v.iter().map(|x| (the(x), self.holds_dear(q, x), self.whose_that_was(who, x))).collect() };
        for (k, x) in v.iter().enumerate() { let d = all[k].1; self.loses(l, who, x, d); }
        if !awake { return; }
        let Some((what, dear, from)) = all.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)) else { return };
        self.frightens(who, 0.04 + 0.06 * dear);
        if let Some(m) = self.works.mills.at_mut(l) { let i = m.inside_mut(who, now); i.hope = (i.hope - 0.03 - 0.05 * dear).max(0.0); if i.fist != 0 && v.iter().any(|x| x.id == i.fist) { i.fist = 0; } }
        if dear < 0.45 { return; }
        let told = if from != 0 { format!("{what}. It was {} who gave it to me", self.p(from).given) } else { what.clone() };
        let q = &mut self.people[who as usize];
        q.mood.add("grief", 0.12 * dear);
        q.mood.add("anger", 0.05 * dear);
        // (one of them a day: a head is not a ledger)
        if !q.memory.iter().any(|m| m.act == Did::Robbed && m.to == who && now - m.when < crate::time::DAY) {
            q.remember(Memory { when: now, act: Did::Robbed, by, to: who, place: town, feel: -0.35 - 0.4 * dear, sure: 1.0, from: 0, note: what });
        }
        if dear > 0.7 { q.note(now, format!("They took {told}. They asked my pardon for it."), 0.6, if from != 0 { vec![from] } else { vec![] }); }
    }
    /// It is written down in them that it is gone: the few of all of them that they minded most.
    pub(super) fn loses(&mut self, l: Place, who: Id, s: &Stack, dear: f32) {
        let now = self.clock.t;
        if s.id == COIN || dear < 0.12 { return; }
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let v = &mut m.inside_mut(who, now).lost;
        v.push(Lost { what: the(s), dear: (dear * 255.0) as u8 });
        v.sort_by_key(|x| std::cmp::Reverse(x.dear));
        v.truncate(5);
    }

    // ------------------------------------------------------------- who says something

    /// Whoever works one of the two that somebody works, for the one beside it that nobody does; nobody: they are somewhere else just now.
    pub(super) fn stands_next_door(&self, l: Place, id: &str) -> Id {
        let post = match id { "magpie" => "porter", "rattle" => "locks", _ => return 0 };
        self.works.mills.at(l).and_then(|m| m.crew.iter().find(|h| h.post == post)).map_or(0, |h| h.id)
    }
    /// "Whose is this?" Whoever it was taken from, if they stand in the row still and are awake; or somebody else who does, and has never seen it.
    pub(super) fn whoever_has_to_say(&self, l: Place, g: &Graph, whose: Id, up: &dyn Fn(Id) -> bool) -> Option<Id> {
        let m = self.works.mills.at(l)?;
        let there = |t: &Where| match *t { Where::On(w) => g.ways[w as usize].kind == Kind::Plate, Where::In(s) => ROW.contains(&g.posts[s as usize].id), _ => false };
        let v: Vec<Id> = m.works.flow.toks.iter().filter(|t| there(&t.at)).filter_map(|t| t.c.who()).filter(|i| up(*i)).collect();
        v.iter().copied().find(|i| *i == whose).or(v.first().copied())
    }

    // ------------------------------------------------------------- what it is called

    /// The thing a machine of the row has in its hand at such a moment of its score, or is about to have.
    pub(super) fn what_it_is_at(&self, l: Place, s: St, t: Ms) -> Option<String> {
        let m = self.works.mills.at(l)?;
        let run = m.works.flow.posts.get(s as usize)?.run.as_ref()?;
        let go = self.works.mills.going.get(&(l, s))?;
        let task = m.task(s)?;
        // ---- what is in it already, by its number; or what is still theirs
        let there = |n: u8| -> Option<String> {
            let on = run.things.iter().find(|x| x.0 == n).and_then(|x| m.works.flow.get(x.1)).and_then(|t| match &t.c.it { It::Ware(Ware::Goods(v)) => v.first().map(the), It::Soul(id) => Some(self.p(*id).given.clone()), _ => None });
            on.or_else(|| { let h = task.goods.iter().find(|h| h.n == n)?; let q = self.p(run.toks.first().and_then(|t| m.works.flow.get(*t))?.c.who()?); all_they_have(q, 0).into_iter().find(|x| x.at == h.at && x.it.id == h.id).map(|x| the(&x.it)) })
        };
        let n = |d: &(Ms, Deed)| match d.1 { Deed::Take(n) | Deed::Out(n, _) | Deed::Fit(n) if n < 8 => Some((d.0, n)), _ => None };
        let last = go.deeds.iter().filter(|d| d.0 <= t).filter_map(n).last().filter(|d| t - d.0 < 7_000);
        let next = go.deeds.iter().filter(|d| d.0 > t).find_map(n);
        last.and_then(|d| there(d.1)).or_else(|| next.and_then(|d| there(d.1))).or_else(|| there(task.job.place))
    }
}

// ---------------------------------------------------------------------------------------- where it can be seen

impl Stage {
    /// What somebody has thrown over the edge rather than let anybody have it: it falls as far as things fall there.
    pub(in crate::life) fn what_is_thrown_down(&mut self, l: Place) {
        for (id, s) in std::mem::take(&mut self.soc.works.mills.ear.thrown) {
            let Some((at, ahead)) = self.get(id).map(|a| (a.eye() - Vec3::Y * 0.45, crate::life::live::dir_of(a.yaw))) else { self.soc.is_scrap(l, &s); continue };
            // (to the side on which there is more of the hole)
            let mid = self.soc.the_house_there(l).zip(self.soc.works.mills.at(l)).map(|(h, m)| { let q = crate::civ::own::mill::numbers::house(m.house).sh; h.transform_point3(Vec3::new((q.0 + q.2 + 1) as f32 * 0.5, 1.0, (q.1 + q.3 + 1) as f32 * 0.5)) }).unwrap_or(at + ahead);
            let to = (mid - at).with_y(0.0).normalize_or(ahead);
            if let Some(a) = self.get_mut(id) { a.play(Act::Throw, 0.9); }
            self.drop_at(s, at + to * 0.35, to * 2.6 + Vec3::Y * 1.2);
        }
    }
    /// Whoever has brought somebody, and still stands at the counter, hears it through the wall.
    pub(in crate::life) fn who_hears_it(&mut self, l: Place) {
        let slot = (self.time / 7.0) as i64;
        if (self.time / 7.0).fract() > 0.05 { return; }
        let Some(m) = self.soc.works.mills.at(l) else { return };
        let Some(g) = self.soc.works.mills.plans.get(&l) else { return };
        let in_the_row: FxHashSet<Id> = m.works.flow.toks.iter().filter(|t| match t.at { Where::On(w) => g.ways[w as usize].kind == Kind::Plate, Where::In(s) => ROW.contains(&g.posts[s as usize].id), _ => false }).filter_map(|t| t.c.who()).collect();
        let by: Vec<(Id, Id)> = in_the_row.iter().filter_map(|id| Some((m.page_of(*id)?.by, *id))).filter(|x| x.0 > PLAYER && x.0 != x.1).collect();
        let mut r = Rng::new(hash(self.soc.seed, &[l.0 as i64, l.1 as i64, slot, 0x4EA5]));
        let street = self.soc.entry(l)[1];
        for (who, id) in by {
            let near = self.get(who).is_some_and(|a| (a.pos.y - street).abs() < 3.0 && a.say.is_none() && a.chat.is_none() && (a.pos - self.you.pos).length() < 16.0) && self.soc.land.lot_at(self.get(who).map_or(0, |a| a.pos.x.floor() as i32), self.get(who).map_or(0, |a| a.pos.z.floor() as i32)) == Some(l);
            if !near || !r.chance(0.35) || self.soc.p(who).made() || !self.soc.p(who).adult(&self.soc.clock) { continue; }
            let k = super::talk::Known::new().with("name", self.soc.p(id).given.clone());
            let Some(t) = super::talk::pick(&[super::words::OWNERS], Voice::Watcher, "wall", bloom_mill::station::Temper::Any, &k, &|t| self.soc.works.mills.ear.had(t), &mut r) else { continue };
            self.soc.works.mills.ear.keep(&t);
            self.says_there(who, 0, t, 0.3);
            return;
        }
    }
}
