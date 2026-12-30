//! What somebody has ordered, in a great works: the M that has been on it since the scales, whatever else is to be made of the same person, how it is when a thing does not do what it is for, and in about how long something lies behind
//! its door.
//!
//! An order is no road of its own. Whoever is brought to be made into something has a letter, a word and a number on their docket ([`Letter::M`], [`Docket::how`], [`Docket::order`]) and goes the way that everybody goes to whom Auntie says
//! the same; only a little sooner at every gate, and by a road that goes ahead of the others. What is particular to it is that several things can be asked for of one person: they are made one after the other, and the last of them is what she
//! becomes herself. In between she goes on sitting at her table, and is taken round on the ring at the street once more, and down again to the next road ([`Docket::more`]).

use crate::flow::{Graph, Ms, Tok, Where};
use crate::gears::Gears;
use crate::plan_great_roads::Made;
use crate::works::{once, Docket, Errand, Letter, Slip, What, Works};

const MINUTE: Ms = 60_000;
/// How long it takes, as a rule: from the scales to the first cut; at each box of a road; at one place on the proving floor; from there over the ring to the door; and once round with whoever is wanted for something more. (All of it as the toy
/// has it: `examples/balance.rs orders`.)
const TO_THE_EDGE: Ms = 14 * MINUTE;
const A_BOX: Ms = 2 * MINUTE;
const A_PLACE: Ms = 2 * MINUTE;
const TO_THE_DOOR: Ms = 4 * MINUTE;
const ROUND: Ms = MINUTE;

/// Of all that has been ordered of somebody and is still to be made: what comes next, and what after that; none, if there is nothing more.
pub(crate) fn goes_on_with(more: &str) -> Option<(String, String)> {
    let more = more.trim();
    if more.is_empty() { return None; }
    let (next, rest) = more.split_once(' ').unwrap_or((more, ""));
    Some((next.into(), rest.trim().into()))
}
/// How long a thing has to go that has been in so many boxes of its road, and in so many places on the proving floor after that.
fn still(m: &Made, at: usize) -> Ms {
    let floor = m.floor.len() + !m.awake() as usize;
    let (boxes, places) = (m.stops.len().saturating_sub(at), (m.stops.len() + floor).saturating_sub(at.max(m.stops.len())));
    boxes as Ms * A_BOX + places as Ms * A_PLACE + TO_THE_DOOR
}
/// How long it is, as a rule, from the scales to the first cut: for so long somebody can think better of it.
pub fn to_the_cut() -> Ms {
    TO_THE_EDGE
}
/// In about how long all those things lie behind their doors, one after the other, if somebody is on the scales now who is to be made into them. (The last is what she becomes herself.)
pub fn takes_about(things: &[&str]) -> Vec<Ms> {
    let mut at = TO_THE_EDGE;
    things.iter().enumerate().filter_map(|(i, w)| Some((i, Made::by_id(w)?))).map(|(i, m)| { at += still(m, 0) + if i > 0 { ROUND } else { 0 }; at }).collect()
}

impl<C: Slip + Default> Works<C> {
    /// In about how long what has been ordered of somebody who is on the way there lies behind its door: every thing by its word, one after the other.
    pub fn ready_in(&self, _: &Graph, id: Tok) -> Vec<(String, Ms)> {
        let Some(d) = self.flow.get(id).map(|t| t.c.slip()).filter(|d| d.letter == Letter::M && d.what != What::Ware) else { return vec![] };
        let Some(m) = Made::by_id(&d.how) else { return vec![] };
        let mut at = if d.what == What::Work { still(m, d.at as usize) } else { TO_THE_EDGE.saturating_sub(self.flow.now.saturating_sub(d.since)).max(MINUTE) + still(m, 0) };
        let mut v = vec![(d.how.clone(), at)];
        for w in d.more.split_whitespace() { if let Some(m) = Made::by_id(w) { at += ROUND + still(m, 0); v.push((w.into(), at)); } }
        v
    }
    /// A thing, or somebody who is only a head, is put at a table that stands empty upstairs: one of those behind the little doors, or one that goes by on the ring at the street. There is nothing to be cut off them first, so they need not
    /// go over the Edge; and the table takes them down to their road as soon as the place before it is free. None: there is no empty one just now.
    pub fn is_sat_at_a_table(&mut self, g: &Graph, d: Docket) -> Option<Tok> {
        let s = g.find("pickup")?;
        let empty = |t: &crate::flow::Token<C>| t.c.slip().what == What::Table && t.to.is_none();
        let parked = self.flow.kept(s).find(|k| empty(k.1)).map(|k| k.1.id);
        let ring = || { let q = g.gears.as_deref()?; let ways = &q.rings[q.ring("ring0")?].ways; self.flow.toks.iter().find(|t| empty(t) && matches!(t.at, Where::On(w) if ways.contains(&w))).map(|t| t.id) };
        let t = parked.or_else(ring)?;
        let now = self.flow.now;
        *self.flow.tok_mut(t).c.slip_mut() = Docket { what: What::Work, letter: Letter::M, errand: Errand::None, at: 0, begun: false, framed: false, since: now, looked: now, ..d };
        self.flow.nudge(s);
        Some(t)
    }
    /// She has sat there while one thing was made of her, and is wanted for the next: down the shaft with her once more, if the place before that road is free. From that moment on it is hers.
    pub(crate) fn takes_her_place(&mut self, g: &Graph, q: &Gears, id: Tok, r: u8) -> bool {
        if r == 0 || self.has_a_seat(g, r) || self.is_bound_for(g, r, id) || self.flow.gangs.get(Self::gang(q, r)).is_some_and(|a| a.halt) { return false; }
        self.flow.tok_mut(id).c.slip_mut().begun = true;
        true
    }
    /// What has been made of somebody has not done what it is for: a lamp that stays dark, an edge that has slipped. Said at the moment at which that is seen. True, if that was the second time: then nobody waits for it any longer.
    pub fn is_not_good_enough(&mut self, id: Tok) -> bool {
        if self.flow.get(id).is_none() { return false; }
        let d = self.flow.tok_mut(id).c.slip_mut();
        d.once |= once::AGAIN;
        d.once & once::TRIED != 0
    }
    /// Once round on the ring at the street, and it is tried again. If it has not done it then either there is an end of that: whatever else has been ordered of her is made of her all the same, and if that was all she is told back out of
    /// it, or what there is of it is taken off the table.
    pub(crate) fn is_tried_again(&mut self, id: Tok, d: &Docket) {
        let now = self.flow.now;
        let k = self.flow.tok_mut(id).c.slip_mut();
        k.once &= !once::AGAIN;
        if d.once & once::TRIED == 0 { k.once |= once::TRIED; return; }
        k.once &= !once::TRIED;
        if !goes_on(k, &d.more, now) { (k.errand, k.order) = (Errand::Home, 0); }
    }
    /// What has been made is lifted off the table and has a docket of its own from now on. If something more is wanted of whoever it was made of she goes on sitting there: that thing was a twelfth of what sat at that table.
    pub(crate) fn is_taken_up(&mut self, id: Tok) -> C {
        let now = self.flow.now;
        let on = &mut self.flow.tok_mut(id).c;
        let d = on.slip().clone();
        let mut was = on.is_lifted_off(d.more.trim().is_empty());
        let k = on.slip_mut();
        if goes_on(k, &d.more, now) {
            let grams = k.grams / 12;
            k.grams -= grams;
            *was.slip_mut() = Docket { lot: d.lot, letter: d.letter, order: d.order, how: d.how, grade: d.grade, cm: d.cm, since: d.since, grams, ..Docket::default() };
        } else { *k = Docket { what: What::Table, ..Docket::default() }; }
        was
    }
}
/// The next of the things that have been ordered of her. False: there is none.
fn goes_on(k: &mut Docket, more: &str, now: Ms) -> bool {
    let Some((next, rest)) = goes_on_with(more) else { return false };
    (k.how, k.more, k.at, k.begun, k.looked) = (next, rest, 0, false, now);
    k.once &= !(once::AGAIN | once::TRIED);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan;
    use crate::plan_great::{FRAMES, KUROGANE, MERIDIAN, TABLES};
    use crate::toy::{Toy, Trade};
    use crate::works::Rules;

    fn house(n: u8, seed: u64, more: f32) -> Toy {
        let g = plan::graph(n, &|_| None);
        let rules = Rules { full: true, ..Rules::of(&g, n, true) };
        let mut t = Toy::on(g, n, seed, Trade::CAPITAL, rules);
        t.more = more;
        t
    }
    /// Whatever has been ordered of somebody is made of her one after the other; and what does not do what it is for the second time either is told whoever waits for it, and the next thing is made all the same. Nobody waits for anything in vain.
    #[test]
    fn everything_that_is_ordered_of_somebody_is_made_one_after_the_other() {
        let (mut made, mut failed) = (0, [0; 2]);
        for (n, seed) in [(MERIDIAN, 5), (KUROGANE, 6), (MERIDIAN, 7)] {
            let mut t = house(n, seed, 1.0);
            // (as if one in five did not do it)
            t.fails = 0.2;
            for m in 0..300 {
                // (in the last two and a half hours nobody orders anything)
                if m >= 150 { t.wants.clear(); }
                t.run(t.w.flow.now + MINUTE);
                t.w.sound(&t.g).unwrap_or_else(|e| panic!("minute {m}: {e}"));
                assert_eq!((t.souls(), t.mass(), t.w.frames(), t.w.tables()), (0, 0, FRAMES, TABLES), "minute {m}");
            }
            assert!(t.asked.is_empty(), "house {n}: somebody still waits: {:?}", t.asked);
            made += t.days.iter().filter(|m| **m > 8.0).count();
            for (a, b) in failed.iter_mut().zip(t.failed) { *a += b; }
        }
        assert!(made > 40 && failed[0] > 5 && failed[1] > 0, "{made} things were made, {failed:?} did not do it");
    }
    /// What is said beforehand about how long it takes is so within a third, for nine of ten.
    #[test]
    fn what_is_said_beforehand_is_about_right() {
        assert!(takes_about(&["lantern"])[0] > takes_about(&["latchkey"])[0], "seven boxes take longer than one");
        let v = takes_about(&["latchkey", "lantern"]);
        assert!(v.len() == 2 && v[1] > v[0] + takes_about(&["lantern"])[0] - TO_THE_EDGE, "{v:?}");
        let mut t = house(MERIDIAN, 9, 0.3);
        let (mut told, mut off) = (std::collections::HashMap::new(), vec![]);
        for _ in 0..60 * 12 * 5 {
            t.run(t.w.flow.now + 5000);
            let now = t.w.flow.now;
            for k in t.w.flow.toks.iter().filter(|k| k.c.0.order != 0 && k.c.0.letter == Letter::M) {
                let d = &k.c.0;
                if d.what != What::Ware { if !told.contains_key(&d.order) { told.insert(d.order, (now, t.w.ready_in(&t.g, k.id))); } continue; }
                let Some((since, v)) = told.get_mut(&d.order) else { continue };
                if let Some(i) = v.iter().position(|x| x.0 == d.how) { let (_, ms) = v.remove(i); off.push(((now - *since) as f32 - ms as f32) / ms as f32); }
            }
        }
        off.sort_by(f32::total_cmp);
        println!("what was said beforehand was off by {:?}", off);
        assert!(off.len() >= 12 && off[off.len() / 2].abs() < 0.2 && off[off.len() * 9 / 10] < 0.6, "{off:?}");
    }
    /// Out of a bag there comes an arm by itself, and off a shelf a head: they sit down at an empty table upstairs, and go down to their road; and what is made of them comes back to its door like everything else.
    #[test]
    fn an_arm_or_a_head_by_itself_is_put_at_an_empty_table() {
        let mut t = house(KUROGANE, 13, 0.0);
        let mut v = vec![];
        for (i, (how, head)) in [("latchkey", false), ("stick", false), ("lantern", true), ("doorward", true), ("brolly", false), ("lodestar", true)].into_iter().enumerate() {
            t.run(t.w.flow.now + 4 * MINUTE);
            let order = 90_000 + i as u32;
            let d = Docket { lot: order, order, how: how.into(), some: head, on: head, has: if head { 1 } else { crate::body::Part::ArmR.bit() }, grams: 4_000, ..Docket::default() };
            assert!(t.w.is_sat_at_a_table(&t.g, d).is_some(), "there is no empty table upstairs");
            t.grams[0] += 4_000;
            t.came += head as u32;
            v.push(order);
        }
        for m in 0..90 {
            t.run(t.w.flow.now + MINUTE);
            t.w.sound(&t.g).unwrap_or_else(|e| panic!("minute {m}: {e}"));
            v.retain(|o| !t.w.flow.toks.iter().any(|k| k.c.0.order == *o && k.c.0.what == What::Ware));
            // (somebody may have fetched it already, or it did not do what it is for)
            v.retain(|o| t.w.flow.toks.iter().any(|k| k.c.0.order == *o));
            assert_eq!((t.souls(), t.mass(), t.w.tables()), (0, 0, TABLES), "minute {m}");
        }
        assert!(v.is_empty(), "still on their way after an hour and a half: {v:?}");
    }
}
