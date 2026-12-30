//! What a score says is done, done: by the functions that do such things anywhere else.
//!
//! An arm that comes off in there is an arm like any other, a grade the worse for it, with its number; whoever it came off knows that it is gone, and whose hand that was; and what goes through
//! the jaws was so many kilograms of somebody. Nothing here is for show, and nothing is asked twice: every deed of a job is done once, at its second ([`Society::does`]).
//!
//! There is one door for whoever does not come out again ([`Society::ends`]). Those who are pressed do not go through it.

use super::ledger::seat;
use super::run::{Bones, Going};
use super::{Bulk, Cargo, Id, It, Load, Place, Step, Ware};
use crate::civ::own::mill::{layout, numbers::house};
use crate::droid::pressed::{self, How};
use crate::droid::{Change, Class, Limb, Lump, Past, Seat};
use crate::life::item::Stack;
use crate::life::person::{Memory, Note, Tie, PLAYER};
use crate::life::society::Society;
use crate::life::works::Leave;
use crate::rng::{hash, Rng};
use bloom_mill::body::Part;
use bloom_mill::flow::{Graph, St, Tok, Where};
use bloom_mill::score::Deed;
use bloom_mill::station::{self, Job};
use bloom_mill::works::{once, Did, Docket, Letter, Offer, What, ASIDE};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What has been combed out of somebody and wound on a reel: it can be put back, by whoever has the reel.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Combed {
    pub memory: Vec<Memory>,
    pub notes: Vec<Note>,
    pub ties: Vec<Tie>,
}
impl Combed {
    pub(in crate::life) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        for m in &mut self.memory { re(&mut m.by); re(&mut m.to); re(&mut m.from); }
        for n in &mut self.notes { n.who.iter_mut().for_each(re); }
        for t in &mut self.ties { re(&mut t.who); }
    }
}

/// What of somebody's comes off first, a share of it at a time: what they carry, then what is on top, then the coat, then the shoes. Nobody has more taken off them than that.
fn sheds(s: crate::body::wardrobe::Slot) -> Option<f32> {
    use crate::body::wardrobe::Slot::*;
    Some(match s { Hat | Back => 0.35, Neck | Hands => 0.5, Jacket | Waist => 0.7, FeetOuter => 0.9, _ => return None })
}
/// How much of somebody goes through them when such a thing is done, if the score says nothing about it: 0 .. 1.
fn hurts(d: Deed) -> f32 {
    match d {
        Deed::Off(Part::Head, _) => 0.8,
        Deed::Off(..) => 0.55,
        Deed::Peel(_) => 0.4,
        Deed::Drain(x) | Deed::Bleed(x) => 0.25 * x.max(0.0),
        Deed::Unwind(x) => 0.4 * x.max(0.0),
        Deed::Crush(x) | Deed::Shred(x) | Deed::Melt(x) => 0.9 * x,
        Deed::Wipe(x) => 0.15 + 0.3 * x.max(0.0),
        Deed::Strip(x) => 0.12 * x.max(0.0),
        Deed::Stamp => 0.12,
        _ => 0.0,
    }
}
/// What has gone through one of them for good, and what has not: these leave whoever is in them as they were, or nearly.
fn spares(option: &str) -> bool {
    matches!(option, "gum" | "knees" | "once" | "turn" | "tap" | "bank" | "sheet")
}

impl Society {
    /// How it is done to somebody: they are there for it, or they are not.
    fn leave_of(&self, id: Id) -> Leave {
        if self.p(id).wakeful() { Leave::Force } else { Leave::Dark }
    }
    fn tok_it(&self, l: Place, t: Tok) -> Option<(It, Docket)> {
        self.works.mills.at(l)?.works.flow.get(t).map(|t| (t.c.it.clone(), t.c.docket.clone()))
    }
    /// It is something else from now on, and its docket says so.
    pub(super) fn is_now(&mut self, l: Place, t: Tok, it: It) {
        if let Some(m) = self.works.mills.at_mut(l).filter(|m| m.works.flow.get(t).is_some()) { m.works.flow.tok_mut(t).c.it = it; }
        self.reads_again(l, t);
    }
    /// Something is made in a station, or falls out of somebody in it: the k-th thing in it from now on.
    fn makes(&mut self, l: Place, s: St, k: u8, lot: u32, it: It) -> Tok {
        let mut d = Docket { lot, ..Docket::default() };
        self.reads_the_scales(&it, &mut d);
        if let It::Ware(w) = &it { d.grams = weighs(w); }
        let Some(m) = self.works.mills.at_mut(l) else { return 0 };
        (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
        let t = m.works.made(s, k, d);
        m.works.flow.tok_mut(t).c.it = it;
        t
    }
    fn fills(&mut self, l: Place, of: Bulk, grams: f32) {
        if let Some(m) = self.works.mills.at_mut(l) { let v = &mut m.tank[of as usize]; *v = (*v as i64 + grams.round() as i64).max(0) as u64; }
    }
    /// Everybody and everything that is in a station, in the order of its score.
    fn in_it(&self, l: Place, s: St) -> (Vec<Tok>, Vec<(u8, Tok)>) {
        self.works.mills.at(l).and_then(|m| m.works.flow.posts[s as usize].run.as_ref()).map_or((vec![], vec![]), |r| (r.toks.iter().copied().filter(|t| *t != 0).collect(), r.things.iter().copied().filter(|t| t.1 != 0).collect()))
    }

    // ------------------------------------------------------------- one after the other

    /// The n-th deed of the job that goes on in a station.
    pub(super) fn does(&mut self, l: Place, g: &Graph, s: St, n: u8) {
        let Some(go) = self.works.mills.going.get(&(l, s)).cloned() else { return };
        let Some(&(at, d)) = go.deeds.get(n as usize) else { return };
        let make = g.posts[s as usize].make;
        let (hand, victim) = self.at_it(l, s);
        let Some((option, cruel)) = self.works.mills.at(l).map(|m| (m.works.did_last(s).to_string(), m.task(s).map_or(0.0, |t| t.job.cruel))) else { return };
        let first = self.works.mills.at(l).and_then(|m| m.works.flow.posts[s as usize].run.as_ref()).and_then(|r| r.toks.first().copied()).unwrap_or(0);
        // ---- what goes through them: as much as the score says since the last deed, and if it says nothing, as much as goes with such a thing
        if victim != 0 {
            let from = n.checked_sub(1).map_or(0, |k| go.deeds[k as usize].0);
            let said: f32 = go.hurts.iter().filter(|h| (h.0 > from || n == 0) && h.0 <= at).map(|h| h.1).sum();
            let much = if go.hurts.is_empty() { hurts(d) } else { said }.min(1.0);
            if much > 0.02 {
                self.has_it_done(l, victim, make, hand, cruel, much);
                if self.p(victim).wakeful() { let p = &mut self.people[victim as usize].mood.pain; *p = (*p + 0.55 * much * (1.0 - *p)).clamp(0.0, 1.0); }
            }
        }
        // (somebody may have had an arm of theirs in the meantime)
        if first != 0 { self.reads_again(l, first); }
        // (whoever goes on goes on without whatever the score has forgotten)
        if matches!(d, Deed::Pass(_)) && bloom_mill::works::ROW.contains(&g.posts[s as usize].id) { self.is_through_with_them(l, g, s, &option); }
        // (on the right wall of a great house, and at its little doors, there are two of them at a table: `roads.rs`)
        if self.at_a_table(l, g, s, &option, d, hand, first) { return; }
        let Some(m) = self.works.mills.at_mut(l) else { return };
        // (what is put down on a belt behind somebody's back goes on from where it has been put down: `run::Going`)
        let back = if let Deed::Out(k, _) = d { go.back.iter().find(|b| b.0 == k).map_or(0, |b| b.1) } else { 0 };
        match m.works.deed_at(g, s, &option, d, back) {
            Did::Off { from, part, is } => self.is_off(l, from, part, is, hand),
            Did::Through(_) => self.goes_through(l, g, s, &option, hand),
            Did::Took { from, k } => self.is_taken_off(l, g, s, from, k),
            Did::Gave { to, k } => self.is_given_back(l, s, to, k),
            Did::Put { it, out } => self.is_put_away(l, s, it, out),
            Did::Nothing => self.is_seen_to(l, g, s, &option, d, hand, first),
        }
    }
    /// A part is off, or the head is; and then what hangs there is a trunk, and they are what is in the claw.
    fn is_off(&mut self, l: Place, from: Tok, p: Part, is: Tok, hand: Id) {
        let Some((it, d)) = self.tok_it(l, from) else { return };
        // (there is always something: if somebody was quicker it is the stump)
        let no = hash(self.seed, &[is as i64, d.lot as i64]) as u32;
        let stump = move || Lump::from(Limb { grade: 0, ..Limb::new(Class::Basic, 0, seat(p), no) });
        match it {
            It::Soul(id) if p == Part::Head => {
                let x = self.comes_off(id, hand, self.leave_of(id), Seat::Torso).unwrap_or_else(stump);
                if let Some(m) = self.works.mills.at_mut(l) { m.is_off(d.lot, &x); }
                self.is_now(l, from, It::Part(x));
                self.is_now(l, is, It::Soul(id));
                self.is_there_now(l, is);
                // (in a great house it rides on the river from now on, and something may be wanted of it)
                if self.works.mills.at(l).is_some_and(|m| !m.works.flow.gangs.is_empty()) { self.is_wanted_for_something(l, is); }
            }
            It::Soul(id) => {
                let x = self.comes_off(id, hand, self.leave_of(id), seat(p)).unwrap_or_else(stump);
                if let Some(m) = self.works.mills.at_mut(l) { m.is_off(d.lot, &x); }
                self.is_now(l, is, It::Part(x));
                self.reads_again(l, from);
            }
            It::Part(mut x) => {
                let o = seat(p).hook().and_then(|i| x.on[i].take()).map_or_else(stump, |mut o| { o.taken_off(); Lump::from(o) });
                if let Some(m) = self.works.mills.at_mut(l) { m.is_off(d.lot, &o); }
                self.is_now(l, from, It::Part(x));
                self.is_now(l, is, It::Part(o));
            }
            _ => { let x = stump(); self.is_now(l, is, It::Part(x)); }
        }
        self.is_written(l, is, super::run::lost(p));
    }

    // ------------------------------------------------------------- through

    /// It has gone through, whatever it was: teeth, hooks, fire, a press.
    fn goes_through(&mut self, l: Place, g: &Graph, s: St, option: &str, hand: Id) {
        let make = g.posts[s as usize].make;
        let (toks, _) = self.in_it(l, s);
        // ---- a claw has had the head first, where somebody wants it; and nobody gets the better of some
        if matches!(make, "jaws" | "shredder" | "furnace") {
            for t in &toks {
                let Some((It::Soul(id), d)) = self.tok_it(l, *t) else { continue };
                let hard = self.p(id).fate.deathless || id == PLAYER;
                if d.what == What::Body && (hard || matches!(option, "chew" | "crack" | "spare")) {
                    if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.works.comes_off(s, *t, Part::Head, 7)) { self.is_off(l, *t, Part::Head, h, hand); }
                }
            }
        }
        let grams: u32 = toks.iter().filter_map(|t| self.tok_it(l, *t)).map(|x| x.1.grams).sum();
        if let Some(m) = self.works.mills.at_mut(l) { m.got_through(grams); }
        match make {
            "cuber" | "mangle" | "tower" => self.are_pressed(l, g, s, hand),
            "forge" => self.is_pressed_again(l, s, option, hand),
            _ => for t in toks {
                let Some((it, d)) = self.tok_it(l, t) else { continue };
                let who: Vec<Id> = Cargo { docket: Docket::default(), it }.all().collect();
                if who.iter().any(|i| self.p(*i).fate.deathless || *i == PLAYER) { continue; }
                let lots = self.works.mills.at(l).and_then(|m| m.works.flow.get(t).map(|t| m.lots_in(&t.c))).unwrap_or_default();
                if let Some(m) = self.works.mills.at_mut(l) { m.works.through(g, s, t); }
                let grams = d.grams;
                for id in who { self.ends(l, s, id, make); }
                self.is_now(l, t, It::Load(Load { of: Bulk::Metal, grams, lots, hot: false }));
            },
        }
    }
    /// The walls have shut. Whoever was between them is half a metre each way from now on, or as flat as a door, and is somebody; and what was nobody is a block.
    fn are_pressed(&mut self, l: Place, g: &Graph, s: St, hand: Id) {
        let make = g.posts[s as usize].make;
        let (toks, _) = self.in_it(l, s);
        let (mut souls, mut parts, mut lot) = (vec![], vec![], 0);
        for t in &toks {
            let Some((it, d)) = self.tok_it(l, *t) else { continue };
            if lot == 0 { lot = d.lot; }
            match it { It::Soul(id) | It::Pair(id, _) => souls.push(id), It::Part(x) => parts.push(x), It::Block(v) => parts.extend(v), _ => {} }
            if let Some(m) = self.works.mills.at_mut(l) { m.works.through(g, s, *t); }
        }
        let Some(first) = toks.first().copied() else { return };
        let go = self.works.mills.going.get(&(l, s)).cloned().unwrap_or_default();
        let job = self.works.mills.at(l).and_then(|m| m.task(s)).map_or(0, |t| t.job.seed);
        for (k, id) in souls.iter().copied().enumerate() {
            let usual = if make != "mangle" { (How::Cube, if souls.len() > 1 { Vec3::splat(0.75) } else { Vec3::ZERO }, 0.0) } else { (How::Plate, Vec3::ZERO, 0.0) };
            self.is_flattened(id, hand, ends_as(&go, k, usual), pressed::seed_of(job, id), lot);
            self.is_written(l, first, if make != "mangle" { Step::Pressed } else { Step::Flat });
        }
        let it = match souls.as_slice() {
            [] => It::Block(parts),
            [a] => { for x in parts { if !self.goes_in_with(*a, &x) { self.wires_left_over(l, &x); } } It::Soul(*a) }
            [a, b, ..] => { if let Some(m) = self.works.mills.at_mut(l) { let now = m.minute(m.works.flow.now); if let Some(n) = m.page_of(*b).map(|t| t.no) { m.writes(n, now, Step::Pressed); } } It::Pair(*a, *b) }
        };
        // (what has been pressed into the first is not anywhere else any more)
        for t in toks.iter().skip(1) { self.is_now(l, *t, It::Load(Load::default())); }
        self.is_now(l, first, it);
        self.is_there_now(l, first);
    }
    fn wires_left_over(&mut self, l: Place, x: &Lump) {
        self.fills(l, Bulk::Metal, x.mass() * 1000.0);
    }
    /// A hoop round a cube, a head for the egg: they have been that before, and are it a little more.
    fn is_pressed_again(&mut self, l: Place, s: St, option: &str, hand: Id) {
        let (toks, _) = self.in_it(l, s);
        let Some(t) = toks.first().copied() else { return };
        let Some((It::Soul(id), d)) = self.tok_it(l, t) else { return };
        if option == "egg" {
            let go = self.works.mills.going.get(&(l, s)).cloned().unwrap_or_default();
            let job = self.works.mills.at(l).and_then(|m| m.task(s)).map_or(0, |t| t.job.seed);
            self.is_flattened(id, hand, ends_as(&go, 0, (How::Slag, Vec3::ZERO, 0.45)), pressed::seed_of(job, id), d.lot);
            self.is_written(l, t, Step::Pressed);
        }
        self.reads_again(l, t);
    }
    /// Somebody is pressed into something, and is there for all of it, unless somebody has found the switch first.
    fn is_flattened(&mut self, id: Id, by: Id, (into, room, much): (How, Vec3, f32), seed: u32, lot: u32) {
        let how = self.leave_of(id);
        self.is_pressed(id, by, how, into, room, much, seed, (lot != 0).then_some(lot));
    }
    /// The one door. Nothing is left of them that could be asked: whoever was fond of them hears of it from somebody, and whoever hung beside them has noticed.
    pub(in crate::life) fn ends(&mut self, l: Place, s: St, id: Id, make: &str) {
        if !self.p(id).alive() || self.p(id).fate.deathless || id <= PLAYER { return; }
        let now = self.clock.t;
        if let Some(m) = self.works.mills.at_mut(l) { if let Some(n) = m.page_of(id).map(|t| t.no) { m.writes(n, now, Step::Ended(s)); } }
        self.goes_quiet(l, id);
        let q = &mut self.people[id as usize];
        if let Some(d) = q.droid.as_deref_mut() {
            d.remember(Past { when: now, what: Change::Scrapped, seat: None, limb: None, by: 0 });
            d.head.wear_by(1000.0 * d.head.class.tough());
            (d.on, d.price, d.berth) = (false, None, crate::droid::Berth::Free);
            (d.torso, d.limbs) = (None, [None; 4]);
        }
        q.refitted();
        self.nothing_more_for(id);
        self.noted(id);
        self.die_before(id, match make { "jaws" => "the jaws", "shredder" => "the shredder", "furnace" => "the furnace", _ => "the scrap works" }, 0, &[]);
        if let Some(m) = self.works.mills.at_mut(l) { m.minds.retain(|i| i.who != id); }
    }

    // ------------------------------------------------------------- everything else

    /// What a deed does that no docket shows by itself.
    #[allow(clippy::too_many_arguments)]
    fn is_seen_to(&mut self, l: Place, g: &Graph, s: St, option: &str, d: Deed, hand: Id, t: Tok) {
        let make = g.posts[s as usize].make;
        let Some((it, k)) = self.tok_it(l, t).or_else(|| (t == 0).then(Default::default)) else { return };
        let who = if let It::Soul(id) = it { id } else { 0 };
        match (make, d) {
            // ---- somebody is made a second time: that is a long story, and has a file to itself
            ("copyist", d) => self.at_the_copyist(l, s, d),
            // (over the top of the wheel, and they hang)
            ("hang", Deed::Pass(0)) if matches!(option, "upright" | "narrow" | "basket") => { self.is_written(l, t, Step::Hung); self.has_come_as_far_as(l, k.order, &k.how, super::wishes::Come::Hung); }
            // ---- what they had about them
            ("strip", Deed::Strip(x)) if x > 0.0 && who != 0 => self.is_stripped(l, g, s, t, who, x, hand),
            ("strip", Deed::Strip(_)) if who != 0 => self.has_it_back(l, who, k.lot),
            // ---- what is on them
            (_, Deed::Clean) => for t in self.in_it(l, s).0 { self.each_limb(l, t, |x| x.soil = [0; 4]); },
            (_, Deed::Better) => for t in self.in_it(l, s).0 { self.each_limb(l, t, |x| { x.wear = 0; x.soil = [0; 4]; if x.grade > 0 && x.grade < 3 { x.grade += 1; x.mended = x.mended.saturating_add(1); } }); },
            (_, Deed::Mend(p, n)) => { let at = seat(p); self.each_limb(l, t, |x| if x.seat.kind() == at.kind() && x.grade < n { x.mend(n.min(4)); }); }
            // (bare from now on, and it shows)
            (_, Deed::Peel(p)) => { let at = seat(p); self.each_limb(l, t, |x| if x.seat == at { x.grade = x.grade.min(2); x.coat = 0; }); }
            // ---- what is in them
            (_, Deed::Drain(x)) => {
                if let Some(d) = self.people.get_mut(who as usize).filter(|_| who != 0).and_then(|q| q.droid.as_deref_mut()) { d.charge = (d.charge - x).clamp(0.04, 1.0); }
                self.fills(l, Bulk::Charge, 1000.0 * x);
                self.is_touched(who);
            }
            (_, Deed::Bleed(x)) => {
                if who != 0 { let w = self.people[who as usize].body.wires.get_or_insert_default(); w.low = (w.low + 0.8 * x).clamp(0.0, 0.8); }
                self.fills(l, Bulk::Oil, 0.045 * k.grams as f32 * x);
                self.is_touched(who);
            }
            (_, Deed::Unwind(x)) => {
                // (hands and feet hang there from now on; the hand is a hand all the same)
                if x > 0.0 { self.each_limb(l, t, |l| if l.seat != Seat::Head { let n = (3.0 * x).round() as u8; l.grade = l.grade.saturating_sub(n).max((l.grade > 0) as u8); }); }
                else { self.each_limb(l, t, |l| if l.seat != Seat::Head && l.grade > 0 { l.grade = (l.grade + 1).min(3).max(l.grade); }); }
                self.fills(l, Bulk::Wire, 0.03 * k.grams as f32 * x);
                self.is_touched(who);
            }
            // ---- whether they are there
            (_, Deed::Quiet) if who != 0 => { self.goes_off(l, t, who, false, hand); }
            (_, Deed::Wake) if who != 0 && make != "rebuild" => { self.goes_off(l, t, who, true, hand); }
            (_, Deed::Wipe(x)) if who != 0 && x > 0.0 => {
                let (gone, lines) = self.forgets(who, x);
                self.is_written(l, t, Step::Wiped(x));
                let name = self.p(who).given.clone();
                if !lines.is_empty() || !gone.memory.is_empty() { self.goes_up_the_tube(l, k.lot, Ware::Reel { lot: k.lot, who, name, share: x, lines, gone: Box::new(gone) }); }
            }
            (_, Deed::Wipe(_)) if who != 0 => self.has_it_wound_back(l, who, k.lot),
            // ---- and what each of them is there for
            ("sorter", Deed::Serve(n)) => self.is_sorted(l, s, t, who, n == 2),
            ("sorter", Deed::Stamp) => { if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c.docket.once |= once::PLEADED; } }
            ("interview", Deed::Serve(n)) if who != 0 => self.is_written_up(l, t, who, n),
            ("drain", Deed::Serve(_)) => { if let Some(o) = self.in_it(l, s).0.get(1).copied() { if let Some((It::Soul(o), _)) = self.tok_it(l, o) { let w = self.people[o as usize].body.wires.get_or_insert_default(); w.low = (w.low - 0.4).max(0.0); self.is_touched(o); } } }
            ("exam", Deed::Serve(n)) if who != 0 => {
                self.is_written(l, t, Step::Looked);
                let p = self.p(who).droid.as_deref().map(|d| crate::life::bay::for_a_head(d, &self.clock));
                if n == 3 { if let Some(d) = self.people[who as usize].droid.as_deref_mut() { d.price = p; } }
            }
            ("header", Deed::Fit(_)) if option == "rejoin" => {
                let (toks, _) = self.in_it(l, s);
                if let [trunk, head, ..] = toks[..] { self.is_one_again(l, trunk, head, hand); }
            }
            ("rebuild", Deed::Fit(_) | Deed::Serve(0 | 1) | Deed::Wake) if option != "offer" => self.is_put_together(l, s, t, who, option, hand),
            ("rebuild", Deed::Serve(2)) if who != 0 => self.is_offered_a_place(l, t, who),
            ("graft", Deed::Fit(_)) if who != 0 => { self.is_written(l, t, Step::Grafted(self.kind_wanted(l, k.order))); }
            ("shredder", Deed::Serve(0)) if option == "knees" && who != 0 => self.is_shorter_now(l, s, k.lot, who, hand),
            ("furnace", Deed::Serve(1)) => self.is_tapped(l, s),
            ("cast", Deed::Serve(_)) => self.is_cast(l, s, t, option),
            ("book", Deed::Serve(n)) => self.is_opened_at(l, s, t, who, option, n),
            ("forge", Deed::Serve(n)) => self.is_struck(l, t, n),
            ("mangle", Deed::Serve(_)) => if let It::Ware(Ware::Blank(b)) = it { self.is_now(l, t, It::Ware(Ware::Plate(b))); },
            // (chewed a little, and let go; and it was the steel hand that held them there)
            (_, Deed::Crush(x) | Deed::Shred(x)) if who != 0 => { self.each_limb(l, t, |l| if l.seat != Seat::Head { let n = 40.0 * x * l.class.tough(); if l.grade > 1 { l.wear_by(n); } }); self.is_touched(who); }
            _ => {}
        }
    }
    /// It can be seen, if anybody is looking.
    fn is_touched(&mut self, id: Id) {
        if id == 0 { return; }
        self.people[id as usize].refitted();
        if self.live.contains(&id) { self.works.touched.push(id); }
    }
    /// Something is done to every part there is of whoever or whatever that is.
    pub(super) fn each_limb(&mut self, l: Place, t: Tok, mut f: impl FnMut(&mut Limb)) {
        let Some(m) = self.works.mills.at_mut(l).filter(|m| m.works.flow.get(t).is_some()) else { return };
        let who = match &mut m.works.flow.tok_mut(t).c.it {
            It::Soul(id) => *id,
            It::Part(x) => { f(&mut x.limb); x.on.iter_mut().flatten().for_each(&mut f); 0 }
            _ => 0,
        };
        if who != 0 {
            if let Some(d) = self.people[who as usize].droid.as_deref_mut() { for s in Seat::ALL { if let Some(x) = d.limb_mut(s) { f(x); } } }
            self.is_touched(who);
        }
        self.reads_again(l, t);
    }
    pub(super) fn goes_off(&mut self, l: Place, t: Tok, who: Id, on: bool, hand: Id) {
        self.switch_android(who, on, hand);
        self.is_written(l, t, if on { Step::Woken } else { Step::Quiet });
        self.reads_again(l, t);
        self.is_touched(who);
    }

    // ------------------------------------------------------------- pockets

    /// So much of what they have about them is somewhere else now: in a wire basket, that goes up into the light very fast.
    #[allow(clippy::too_many_arguments)]
    fn is_stripped(&mut self, l: Place, g: &Graph, s: St, t: Tok, who: Id, x: f32, hand: Id) {
        let q = &mut self.people[who as usize];
        let mut v: Vec<Stack> = q.bag.slots.iter_mut().filter_map(|s| s.take()).chain(q.hand.take()).collect();
        let coins = std::mem::take(&mut q.coins);
        let (off, on): (Vec<_>, Vec<_>) = std::mem::take(&mut q.wear.items).into_iter().partition(|w| sheds(w.slot()).is_some_and(|k| k <= x));
        q.wear.items = on;
        if x >= 0.9 { v.extend(std::mem::take(&mut q.closet).into_iter().map(Stack::garment)); }
        v.extend(off.into_iter().map(Stack::garment));
        q.dressed = q.outfit_key();
        // (whoever is somebody's ticket in there is not a thing: they go along with whoever has the bag, and that is the house)
        let (heads, mut v): (Vec<Stack>, Vec<Stack>) = v.into_iter().partition(|s| crate::life::berth::soul_of(Some(s)).is_some());
        for h in heads { if let Some(id) = crate::life::berth::soul_of(Some(&h)) { let at = self.entry(l); self.put_android(id, crate::droid::Berth::Free, at); } }
        self.into_the_till(l, coins);
        let lot = self.works.mills.at(l).and_then(|m| m.works.docket(t)).map_or(0, |d| d.lot);
        self.keeps_the_coat(l, hand, lot, &mut v);
        self.is_touched(who);
        // (whoever has been through the row has been emptied already)
        let upstairs = self.works.mills.at(l).and_then(|m| m.page(lot)).is_some_and(|q| q.steps.iter().any(|x| x.1 == Step::Emptied));
        if x > 0.8 { self.is_written(l, t, if upstairs { Step::CoatOff } else { Step::Emptied }); }
        if v.is_empty() { return; }
        let k = 20 + self.in_it(l, s).1.len().min(60) as u8;
        let w = self.makes(l, s, k, lot, It::Ware(Ware::Goods(v)));
        if let Some(m) = self.works.mills.at_mut(l) { m.works.leaves(g, s, w, Some(1)); }
    }

    // ------------------------------------------------------------- what they remember

    /// So much of it is gone, the newest first: what they have seen, what they have written down, and whom they knew only from lately. What they are it leaves them.
    pub(in crate::life) fn forgets(&mut self, id: Id, x: f32) -> (Combed, Vec<String>) {
        let now = self.clock.t;
        let q = &mut self.people[id as usize];
        let mut out = Combed::default();
        let x = x.clamp(0.0, 1.0);
        q.memory.sort_by(|a, b| a.when.total_cmp(&b.when));
        let k = q.memory.len() - (q.memory.len() as f32 * x).round() as usize;
        out.memory = q.memory.split_off(k);
        let k = q.journal.len() - (q.journal.len() as f32 * x).round() as usize;
        out.notes = q.journal.split_off(k);
        // (since when there is nothing: whoever they have only got to know since then is a stranger)
        let from = out.memory.first().map_or(now, |m| m.when).min(out.notes.first().map_or(now, |n| n.when));
        let (gone, stay): (Vec<Tie>, Vec<Tie>) = std::mem::take(&mut q.ties).into_iter().partition(|t| x > 0.95 || t.last >= from && t.known < 0.35 + 0.5 * x);
        q.ties = stay;
        out.ties = gone;
        let k = q.words.len() - (q.words.len() as f32 * x).round() as usize;
        q.words.truncate(k);
        q.haunts.truncate(((1.0 - x) * q.haunts.len() as f32).round() as usize);
        q.mood.fade(1.0 - 0.7 * x);
        if let Some(d) = q.droid.as_deref_mut() { d.dread *= 1.0 - 0.5 * x; if x > 0.95 { d.past.truncate(1); } }
        if x > 0.95 { q.dream.clear(); }
        let lines = out.notes.iter().rev().take(9).map(|n| n.text.clone()).collect();
        (out, lines)
    }
    /// The reel is still there, and is wound back; or it is not.
    fn has_it_wound_back(&mut self, l: Place, id: Id, lot: u32) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let Some(k) = m.store.iter().position(|o| o.lot == lot && lot != 0 && matches!(&o.it, It::Ware(Ware::Reel { who, .. }) if *who == id)) else { return };
        let It::Ware(Ware::Reel { gone, .. }) = m.store.remove(k).it else { return };
        self.is_told_again(id, *gone);
    }
    /// What has been on a reel is in somebody again. (It need not be the same one.)
    pub(in crate::life) fn is_told_again(&mut self, id: Id, c: Combed) {
        let q = &mut self.people[id as usize];
        q.memory.extend(c.memory);
        q.memory.sort_by(|a, b| a.when.total_cmp(&b.when));
        q.journal.extend(c.notes);
        q.journal.sort_by(|a, b| a.when.total_cmp(&b.when));
        for t in c.ties { if t.who != id && !q.ties.iter().any(|o| o.who == t.who) { q.ties.push(t); } }
    }
    /// Up a tube, and into the Store.
    pub(super) fn goes_up_the_tube(&mut self, l: Place, lot: u32, w: Ware) {
        let d = Docket { what: What::Ware, lot, grams: weighs(&w), ..Docket::default() };
        self.into_the_store(l, Cargo { docket: d, it: It::Ware(w) });
    }

    // ------------------------------------------------------------- put together again

    /// The head is on its own shoulders again, or on somebody's.
    fn is_one_again(&mut self, l: Place, trunk: Tok, head: Tok, hand: Id) {
        let (Some((It::Part(x), _)), Some((It::Soul(id), _))) = (self.tok_it(l, trunk), self.tok_it(l, head)) else { return };
        if let Err((x, _)) = self.goes_on(id, hand, self.leave_of(id), Seat::Torso, x) { self.kept_or_not(l, x); }
        // (what hung there is part of somebody now. The docket is read when it is over)
        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(trunk).c.it = It::Load(Load::default()); }
        self.is_written(l, head, Step::Rebuilt);
    }
    /// Whatever lies there for them is on them: first something to put it on, and then the rest.
    fn is_put_together(&mut self, l: Place, s: St, t: Tok, who: Id, option: &str, hand: Id) {
        if who == 0 { return; }
        let mut v: Vec<(Tok, Lump)> = self.in_it(l, s).1.into_iter().filter_map(|(_, t)| match self.tok_it(l, t)?.0 { It::Part(x) => Some((t, x)), _ => None }).collect();
        if v.is_empty() { return; }
        v.sort_by_key(|x| x.1.limb.seat != Seat::Torso);
        for (tok, x) in v {
            let how = if option == "limb" { Leave::Trust } else { self.leave_of(who) };
            let at = if x.limb.seat == Seat::Torso { Some(Seat::Torso) } else { self.p(who).droid.as_deref().and_then(|d| d.place_for(&x).ok()) };
            let left = match at { Some(at) => self.goes_on(who, hand, how, at, x).err().map(|e| e.0), None => Some(x) };
            if let Some(x) = left { self.kept_or_not(l, x); }
            // (used up: it is on somebody now)
            if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(tok).c.it = It::Load(Load::default()); m.works.flow.tok_mut(tok).c.docket.grams = 0; }
        }
        self.reads_again(l, t);
        self.is_written(l, t, Step::Rebuilt);
        if !self.p(who).wakeful() { self.switch_android(who, true, hand); }
        self.is_touched(who);
    }
    /// They are asked whether they would rather work there. Most say yes before it has been asked to the end.
    fn is_offered_a_place(&mut self, l: Place, t: Tok, who: Id) {
        let q = self.p(who);
        let n = q.nature();
        let mut r = Rng::new(hash(self.seed, &[who as i64, t as i64, 0x0FFE]));
        let free = self.has_an_opening(l);
        let yes = free && r.chance(0.55 + 0.5 * q.mood.fear + 0.3 * n.temper.neuro - 0.7 * n.temper.empathy + 0.2 * n.temper.aggro);
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let d = &mut m.works.flow.tok_mut(t).c.docket;
        if yes { d.how = "staff".into(); } else { d.letter = if r.chance(0.5) { Letter::A } else { Letter::B }; }
    }
    /// They have stood in it up to there; and what was down there is under the belt.
    fn is_shorter_now(&mut self, l: Place, s: St, lot: u32, who: Id, hand: Id) {
        let mut grams = 0.0;
        for at in [Seat::LegL, Seat::LegR] {
            if let Some(x) = self.comes_off(who, hand, self.leave_of(who), at) {
                grams += x.mass() * 1000.0;
                if let Some(m) = self.works.mills.at_mut(l) { m.is_off(lot, &x); }
            }
        }
        if grams > 0.0 { self.makes(l, s, 9, lot, It::Load(Load { of: Bulk::Metal, grams: grams as u32, lots: vec![lot], hot: false })); }
    }

    // ------------------------------------------------------------- fire

    /// All that has been let into it runs out of it: one white thing, and the numbers of all who are in it.
    fn is_tapped(&mut self, l: Place, s: St) {
        let bath: Vec<Tok> = self.in_it(l, s).1.into_iter().filter(|t| t.0 >= ASIDE).map(|t| t.1).collect();
        let mut all = Load { of: Bulk::Metal, hot: true, ..Load::default() };
        for t in bath {
            let Some(m) = self.works.mills.at_mut(l).filter(|m| m.works.flow.get(t).is_some()) else { continue };
            let c = &mut m.works.flow.tok_mut(t).c;
            all.grams += std::mem::take(&mut c.docket.grams);
            if let It::Load(b) = std::mem::replace(&mut c.it, It::Load(Load::default())) { for n in b.lots { if !all.lots.contains(&n) { all.lots.push(n); } } }
        }
        self.makes(l, s, 0, 0, It::Load(all));
    }
    /// Out of the moulds, stamped on the end.
    fn is_cast(&mut self, l: Place, s: St, t: Tok, option: &str) {
        let Some((It::Load(b), _)) = self.tok_it(l, t) else { return };
        let n = if option == "hooks" { 3 } else { 4 };
        for i in 0..n {
            let x = Load { of: b.of, grams: b.grams / n + if i == 0 { b.grams % n } else { 0 }, lots: b.lots.clone(), hot: false };
            let w = match option { "hooks" => Ware::Hook(x), "blanks" => Ware::Blank(x), "weights" => Ware::Weight(x), _ => Ware::Ingot(x) };
            self.makes(l, s, i as u8, 0, It::Ware(w));
        }
        if let Some(m) = self.works.mills.at_mut(l) { let c = &mut m.works.flow.tok_mut(t).c; (c.it, c.docket.grams) = (It::Load(Load::default()), 0); }
    }
    /// The book has been opened again: somebody's likeness is in it, in every detail; or so many railings.
    fn is_opened_at(&mut self, l: Place, s: St, t: Tok, who: Id, option: &str, n: u8) {
        if !matches!(n, 1..=4) { return; }
        let hot = |x: &Self| x.in_it(l, s).1.into_iter().find(|t| t.0 >= ASIDE).map(|t| t.1);
        if matches!(option, "likeness" | "bust") {
            let Some(h) = hot(self) else { return };
            let Some((It::Load(b), _)) = self.tok_it(l, h) else { return };
            if let Some(m) = self.works.mills.at_mut(l) { let c = &mut m.works.flow.tok_mut(h).c; (c.it, c.docket.grams) = (It::Load(Load::default()), 0); }
            let lot = self.works.mills.at(l).and_then(|m| m.works.docket(t)).map_or(0, |d| d.lot);
            let w = if who != 0 { Ware::Likeness { lot, who, name: self.p(who).given.clone(), bust: option == "bust", grams: b.grams } } else { Ware::Railing(Load { hot: false, ..b }) };
            self.makes(l, s, 1, lot, It::Ware(w));
            return;
        }
        if let Some((It::Load(b), _)) = self.tok_it(l, t) {
            let b = Load { hot: false, ..b };
            let grams = b.grams;
            self.is_now(l, t, It::Ware(if n == 4 { Ware::Blank(b) } else { Ware::Railing(b) }));
            if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c.docket.grams = grams; }
        }
    }
    /// Under the block: a hook, a plate, an arm that is straight again.
    fn is_struck(&mut self, l: Place, t: Tok, n: u8) {
        let Some((it, _)) = self.tok_it(l, t) else { return };
        match (n, it) {
            (0, It::Ware(Ware::Ingot(b) | Ware::Hook(b))) => self.is_now(l, t, It::Ware(Ware::Hook(b))),
            (2, It::Ware(Ware::Ingot(b) | Ware::Hook(b))) => self.is_now(l, t, It::Ware(Ware::Plate(b))),
            (3, It::Part(_)) => self.each_limb(l, t, |x| if x.grade > 0 && x.grade < 4 { x.grade += 1; x.wear = 0; x.mended = x.mended.saturating_add(1); }),
            _ => {}
        }
    }

    // ------------------------------------------------------------- before and after

    /// The numbers that only this or that machine knows the meaning of.
    pub(super) fn numbers_for(&self, l: Place, o: &Offer, d: &Docket, who: Id, b: &Bones, j: &mut Job) {
        match b.make.id {
            // (what they come to: how many kilograms, and how many coins)
            "weigh" => { j.much = (d.grams as f32 / 160_000.0).clamp(0.02, 1.0); }
            "sorter" => {
                let grade = |s: Seat| self.p(who).droid.as_deref().and_then(|d| d.limb(s)).map_or(0, |x| x.grade.max(1) as u32);
                if who != 0 { j.many = Seat::ALL.into_iter().enumerate().fold(0, |m, (i, s)| m | grade(s).min(5) << (3 * i)); }
                j.much = self.how_well_they_put_it(who);
            }
            "graft" => j.kind = graft_kind(self.kind_wanted(l, d.order)),
            // (which of the four it is that somebody wants)
            "undoer" if o.option == "one" => {
                let at = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|x| x.no == d.order)).and_then(|x| x.part).and_then(|p| p.0.hook());
                let i = at.filter(|i| d.has & Part::LIMBS[*i].bit() != 0).or_else(|| Part::LIMBS.iter().position(|p| d.has & p.bit() != 0)).unwrap_or(0);
                j.much = (i as f32 + 0.5) / 4.0;
            }
            // (how many go down while the gate stands open)
            "hopper" if o.option == "bolt" => j.much = (o.toks.len().clamp(1, 4) as f32 - 0.5) / 7.9,
            // (a number that is struck into what falls out of the hand: somebody's who is in it)
            "cast" => if let Some(It::Load(b)) = o.toks.first().and_then(|t| self.tok_it(l, *t)).map(|x| x.0) { if let Some(n) = b.lots.last() { j.much = (*n % 10_000).max(1) as f32; } }
            "copyist" => self.numbers_for_the_copyist(l, who, j),
            _ => {}
        }
        // (which of the four it is that somebody is after)
        if b.make.id == "sorter" && o.option == "wanted" {
            let at = self.works.mills.at(l).and_then(|m| m.orders.iter().filter_map(|x| x.part).find(|p| self.p(who).droid.as_deref().is_some_and(|d| d.limb(p.0).is_some_and(|x| x.class == p.1)))).and_then(|p| p.0.hook());
            j.much = (at.unwrap_or(0) as f32 + 0.5) / 4.0;
        }
    }
    /// Where a machine goes to with what it carries, in its own room: it has to know, for whatever that is stands somewhere else in every house. And the wall is told where whoever it is
    /// about hangs, and not where somebody stands and looks on.
    pub(super) fn where_it_goes(&self, l: Place, s: St, o: &Offer) -> Option<Vec3> {
        let m = self.works.mills.at(l)?;
        let h = layout(m.house);
        let me = h.machines.get(s as usize)?;
        let of = |id: &str, at: &str| h.machine(id).and_then(|q| q.place(at)).map(|p| p.0);
        let p = match (me.make, o.option) {
            ("ladle", "pour") => of("cast", "in")?,
            ("ladle", "likeness") => of("book", "in.1")?,
            ("ladle", "dump") => { let (x0, z0, x1, z1) = house(m.house).pit(); let y = me.at.translation.y; Vec3::new((x0 + x1) as f32 * 0.5, y, (z0 + z1) as f32 * 0.5) }
            // (past the end of the Line: where it hangs lowest)
            ("ladle", _) => { let q = &h.way("fires")?.track; let a = q.frame(q.long() * 0.5); Vec3::from(a.translation) - Vec3::Y * 1.6 }
            ("magnet", _) => if o.kind == 0 { of("furnace", "in.1")? } else { of("hopper", "in.1")? },
            ("vault", "part") => { let n = match m.works.flow.get(*o.toks.first()?)?.at { Where::Kept(_, n) => n, _ => return None }; return Some(station::vault::place(&me.spec, n).translation.into()); }
            ("vault", _) => return Some(Vec3::ZERO),
            _ => return None,
        };
        Some(me.at.inverse().transform_point3(p))
    }
    /// It has begun. Some things have to be written down before anything is done.
    pub(super) fn is_about_to(&mut self, l: Place, g: &Graph, s: St) {
        let (_, who) = self.at_it(l, s);
        // (whoever is put into something is not where they were, and the one beside them sees it)
        if who != 0 && matches!(g.posts[s as usize].id, "gills") { self.in_the_noise_of_the_water(l, who); }
    }
    /// The last second of a job. What its score has forgotten to say is done all the same: nobody comes out of the teeth as they went in.
    pub(super) fn is_done_at_last(&mut self, l: Place, g: &Graph, s: St) {
        let make = g.posts[s as usize].make;
        let Some(m) = self.works.mills.at(l) else { return };
        let option = m.works.did_last(s).to_string();
        let Some(r) = m.works.flow.posts[s as usize].run.as_ref() else { return };
        // (it was cut short: somebody has been had out of it)
        let whole = r.t >= r.long;
        let left = r.toks.iter().any(|t| m.works.docket(*t).is_some_and(|d| m.works.flow.get(*t).is_some_and(|x| x.at == Where::In(s)) && !matches!(d.what, What::Cube | What::Load | What::Ware | What::Frame)));
        let hand = m.task(s).map_or(0, |t| t.hands);
        let through = matches!(make, "jaws" | "shredder" | "cuber" | "mangle" | "furnace") && !spares(&option) || matches!((make, option.as_str()), ("tower", "brick" | "bar") | ("hat", "lid") | ("old", "slot"));
        if whole && left && through { self.goes_through(l, g, s, &option, hand); }
        if make == "copyist" { self.is_out_of_the_cradle(l, s, whole); }
        if whole && bloom_mill::works::ROW.contains(&make) { self.is_through_with_them(l, g, s, &option); }
    }
    /// One of the four behind the Intake lets go of somebody. (Whoever has been let by, or has only been listened to, or has had it back, goes on with it.)
    fn is_through_with_them(&mut self, l: Place, g: &Graph, s: St, option: &str) {
        let Some(m) = self.works.mills.at(l) else { return };
        let paid = m.works.flow.posts[s as usize].run.as_ref().and_then(|r| m.works.docket(*r.toks.first()?)).is_some_and(|d| d.errand == bloom_mill::works::Errand::Owner);
        self.is_let_go_without(l, g, s, paid || matches!(option, "back" | "nest" | "listen" | "shut"));
    }
    /// They have been put down again, or on: what the ledger says of that, and what their docket says now.
    pub(super) fn is_put_down(&mut self, l: Place, g: &Graph, s: St, option: &str, there: &[Tok]) {
        let id = g.posts[s as usize].id;
        for t in there {
            self.reads_again(l, *t);
            let Some(m) = self.works.mills.at(l) else { return };
            let Some(x) = m.works.flow.get(*t) else { continue };
            let step = match (id, option, x.at) {
                ("vault", "put", Where::Kept(_, n)) => Step::Racked(n),
                ("hang.a" | "hang.c", "upright" | "narrow" | "basket", _) => { let d = self.works.mills.at(l).and_then(|m| m.works.docket(*t)).cloned().unwrap_or_default(); self.has_come_as_far_as(l, d.order, &d.how, super::wishes::Come::Hung); continue }
                ("stacker", "wall" | "blind", Where::Kept(_, n)) => Step::Stacked(n),
                _ => continue,
            };
            self.is_written(l, *t, step);
        }
    }
}

/// Into what a press makes whoever is the k-th in it: as its score has it, and if that says nothing, as is usual there.
fn ends_as(go: &Going, k: usize, usual: (How, Vec3, f32)) -> (How, Vec3, f32) {
    // (whoever is torn into strips would be nobody; and those who go through these are somebody)
    go.ends.get(k).copied().flatten().filter(|e| e.0 != How::Strips).unwrap_or(usual)
}
/// How many grams that is, near enough.
pub(super) fn weighs(w: &Ware) -> u32 {
    match w {
        Ware::Goods(v) => 300 * v.len() as u32,
        Ware::Ingot(l) | Ware::Weight(l) | Ware::Blank(l) | Ware::Plate(l) | Ware::Hook(l) | Ware::Railing(l) => l.grams,
        Ware::Likeness { grams, .. } => *grams,
        Ware::Reel { .. } => 200,
        Ware::Voice { .. } => 400,
        Ware::Grafted { .. } => 9000,
        Ware::Made { .. } => 4000,
        Ware::Weighed(l) => l.grams,
    }
}
/// The gardener's number for a kind of furniture that has a place for a head.
fn graft_kind(kind: u16) -> u8 {
    use crate::world::props::p;
    match kind { p::HEAD_TILL => 0, p::HEAD_LAMP => 1, p::HEAD_SIGNAL => 2, p::DOOR_NICHE => 3, p::HEAD_KIOSK => 4, p::HEAD_CRADLE => 5, p::HEAD_BELL => 6, _ => 1 }
}
/// The letter as she shows it on her arch, where there are eight of them: whoever is to be sold as they are is kept, and so is whoever is to become something.
pub(super) fn as_she_shows(l: Letter) -> u8 {
    match l { Letter::W | Letter::M | Letter::None => Letter::K as u8, l => l as u8 }
}
