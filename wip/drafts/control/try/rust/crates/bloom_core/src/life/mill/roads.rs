//! The right wall of a great works: somebody at a table for two, what is made of them there, and how far it has got.
//!
//! In the clockwork whoever is to be made into something is a docket like any other (`bloom_mill::works_great`): an M, a word for what it is to be, and so many stops behind it. Who that is stands here. From the quarter turn on
//! the Knife Edge on there is a table with a head at the one end of it and what they were at the other ([`Table`]); each box of a road takes from the one what it needs for the thing that lies between them ([`TAKEN`]); and behind the
//! little doors it is a thing with a number, and has a page of its own (`life::wrought`).
//!
//! The machines are asked first: when a score says that something is taken off, or has become part of something, or that the thing is as far as its third stop, that is so at that second ([`Society::at_a_table`]). What a score has
//! forgotten to say is so when the job is over. So every road hands over the real thing, also as long as nothing but a plinth stands in its boxes.
//!
//! What has been ordered gets there in a line of states, and of none of them is anything shown, promised or said before it has been reached (`wishes.rs`, [`Come`]).

use super::wishes::{asks_at, Come};
use super::{Id, It, Load, Place, Step, Ware};
use crate::droid::{book, Class, Lump, Limb, Seat};
use crate::life::item::Stack;
use crate::life::person::PLAYER;
use crate::life::society::Society;
use crate::life::tidings::Tone;
use crate::life::works::Leave;
use crate::life::wrought::wares::{ware, Does, Goes};
use crate::life::wrought::{Asked, Making};
use crate::rng::hash;
use bloom_mill::body::Part;
use bloom_mill::flow::{Graph, Ms, St, Tok, Where};
use bloom_mill::plan_great_roads::{self as plan_roads, Made};
use bloom_mill::score::Deed;
use bloom_mill::station::{Job, Temper};
use bloom_mill::works::{once, Docket, Errand, Offer, What, ASIDE};
use bloom_mill::works_great::{stands_a_table, BY};
use serde::{Deserialize, Serialize};

/// A table for two, and all that is on it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Table {
    /// whose head is in the cup: they look on, and are asked. Nought: nobody sits there yet, or not any more
    pub who: Id,
    /// whose that was which sits on the chair; nought: nobody has written it down
    pub of: Id,
    /// what sits on the chair: a trunk, and whatever is still on it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chair: Option<Lump>,
    /// what has gone into the thing that lies on the cloth; and what lies beside it and is meant for it: an arm that somebody has brought in a bag, one out of the Store, or one that has come over the hall on the rope
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Limb>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub spare: Vec<Limb>,
    /// how far it has got: at so many stops of its road something has been done to it
    pub step: u8,
    /// for whoever draws it: the same from the first cut to the last
    pub seed: u32,
    /// who has asked them, how much afraid they were when they were asked; and whether it went dark in the making
    pub asked: Asked,
    pub fear: f32,
    pub dark: bool,
    /// how often something had been made of them before
    pub times: u8,
    /// the two colours of the coat they came in
    pub cloth: [u32; 2],
    /// which fields of the chart have been taken of them, for this and for whatever was made before it: a bit each (`wares::FIELDS`)
    pub gone: u16,
    /// it is finished, and lies there to be lifted off: what it is from now on
    #[serde(skip_serializing_if = "Option::is_none")]
    pub done: Option<Box<It>>,
}

/// What of somebody goes into a thing, and at which box of its road that is, counted from nought: by the fields of the chart. (Nought stands for an arm, whichever there is.) A test holds it against what each thing is said to take.
pub const TAKEN: &[(&str, &[(u8, &[u8])])] = &[
    ("hound", &[(0, &[7]), (3, &[2, 9, 10])]),
    ("burden", &[(0, &[7]), (3, &[2]), (4, &[9, 10])]),
    ("scout", &[(0, &[7]), (3, &[2])]),
    ("orderly", &[(0, &[7]), (3, &[2, 9, 10])]),
    ("post", &[(0, &[7]), (3, &[2])]),
    ("shellback", &[(1, &[7, 9, 10, 11])]),
    ("brolly", &[(0, &[0]), (4, &[8])]),
    ("hindsight", &[(1, &[9, 10]), (3, &[1, 3, 12])]),
    ("doorward", &[(2, &[0]), (3, &[2])]),
    ("nightwatch", &[(2, &[0]), (3, &[2])]),
    ("journeyman", &[(2, &[9, 10]), (3, &[2])]),
    ("wireless", &[(2, &[0]), (3, &[2])]),
    ("roadster", &[(1, &[9, 10]), (2, &[12]), (3, &[2])]),
    ("backbone", &[(0, &[6]), (2, &[12])]),
    ("sidearm", &[(0, &[10]), (2, &[1, 3, 12])]),
    ("longeye", &[(0, &[10]), (2, &[1, 3, 12])]),
    ("helve", &[(0, &[0])]),
    ("lantern", &[(0, &[9, 10]), (1, &[1, 3, 12])]),
    ("lodestar", &[(1, &[1, 3, 12])]),
    ("valuer", &[(1, &[1, 3, 12])]),
    ("latchkey", &[(0, &[0])]),
    ("stitch", &[(0, &[0])]),
    ("stick", &[(0, &[0])]),
];

/// For so long a road waits for whoever has said that they will ask somebody themselves.
const WAITS: Ms = 120_000;

/// So many of somebody's own arms go into it.
pub fn arms_for(kind: &str) -> u8 {
    TAKEN.iter().find(|t| t.0 == kind).map_or(0, |t| t.1.iter().flat_map(|s| s.1).filter(|f| matches!(**f, 0 | 9 | 10)).count() as u8)
}

impl Table {
    /// All the limbs that sit on the chair.
    fn on_the_chair(&self, s: Seat) -> Option<Limb> {
        let c = self.chair.as_ref()?;
        if s == Seat::Torso { return Some(c.limb); }
        s.hook().and_then(|i| c.on[i])
    }
    /// An arm is taken off what sits there, or taken up from beside it: that one, or if there is none on that side the other.
    fn takes_an_arm(&mut self, s: Seat) {
        let other = if s == Seat::ArmL { Seat::ArmR } else { Seat::ArmL };
        // (what somebody has brought for it goes before what is on them)
        if let Some(k) = self.spare.iter().position(|l| l.seat == s).or_else(|| self.spare.iter().position(|l| l.seat == other)).filter(|_| self.chair.as_ref().is_none_or(|c| [s, other].iter().all(|s| s.hook().and_then(|i| c.on[i]).is_none()))) {
            self.parts.push(self.spare.remove(k));
            return;
        }
        for s in [s, other] {
            let Some(mut l) = self.chair.as_mut().and_then(|c| s.hook().and_then(|i| c.on[i].take())) else { continue };
            l.taken_off();
            self.parts.push(l);
            return;
        }
    }
    /// One field of the chart: what is taken for it is part of the thing from now on.
    fn takes(&mut self, field: u8, plates: bool) {
        match field {
            // (of whoever is worn on somebody else's shins only the plates are taken: what was under them stays where it is, and is bare)
            9 | 10 | 11 | 7 if plates => {
                let v: &[Seat] = match field { 9 => &[Seat::ArmL], 10 => &[Seat::ArmR], 11 => &[Seat::LegL, Seat::LegR], _ => &[Seat::Torso] };
                for s in v { if let Some(l) = self.on_the_chair(*s) { self.parts.push(l); self.is_bare(*s); } }
            }
            0 | 10 => self.takes_an_arm(Seat::ArmR),
            9 => self.takes_an_arm(Seat::ArmL),
            6 | 7 => if let Some(l) = self.on_the_chair(Seat::Torso) { self.parts.push(l); self.is_bare(Seat::Torso); },
            _ => {}
        }
        self.gone |= 1 << field.min(15);
    }
    fn is_bare(&mut self, s: Seat) {
        let Some(c) = self.chair.as_mut() else { return };
        let l = match s.hook() { Some(i) => c.on[i].as_mut(), None => Some(&mut c.limb) };
        if let Some(l) = l { l.grade = l.grade.min(2); l.coat = 0; }
    }
    /// So many of its stops are behind it: whatever each of them takes has been taken.
    /// `kept`: an arm of theirs is wanted for something else as well, and stays as it is.
    fn is_as_far_as(&mut self, kind: &str, stop: u8, kept: bool) {
        let Some(t) = TAKEN.iter().find(|t| t.0 == kind) else { return };
        let plates = kind == "shellback";
        for (at, fields) in t.1 { if *at >= self.step && *at < stop { for f in *fields { if !(plates && kept && matches!(f, 9 | 10)) { self.takes(*f, plates); } } } }
        self.step = self.step.max(stop);
    }
    /// What there is on it by weight, grams: what sits there, and what has been taken of it.
    pub fn grams(&self) -> u32 {
        let kg = self.chair.as_ref().map_or(0.0, |c| c.mass()) + self.parts.iter().chain(&self.spare).map(|l| l.mass()).sum::<f32>();
        (kg * 1000.0).round() as u32
    }
    /// Which parts there are at that table: a bit each, the head being that of whoever looks on.
    pub fn has(&self) -> u8 {
        let on = self.chair.as_ref().map_or(0, |c| Part::Torso.bit() | Seat::LIMBS.into_iter().zip(&c.on).filter(|x| x.1.is_some()).fold(0, |b, (s, _)| b | super::ledger::part(s).bit()));
        let spare = self.spare.iter().fold(0, |b, l| b | super::ledger::part(l.seat).bit());
        on | spare | if self.who != 0 { Part::Head.bit() } else { 0 }
    }
    /// Whoever is in what lies there finished: on another body, that is.
    pub(super) fn inside(&self) -> Id {
        match self.done.as_deref() { Some(It::Soul(id)) => *id, _ => 0 }
    }
    /// It is lifted off the table. With everybody who still sits there, or by itself; the table is made ready for whatever comes next.
    pub(super) fn is_lifted_off(&mut self) -> It {
        let it = self.done.take().map_or_else(|| It::Load(Load::default()), |d| *d);
        (self.step, self.asked, self.fear, self.dark) = (0, Asked::Nobody, 0.0, false);
        self.parts.clear();
        it
    }
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        re(&mut self.who);
        re(&mut self.of);
        if let Some(c) = &mut self.chair { c.rename(re); }
        self.parts.iter_mut().chain(&mut self.spare).for_each(|l| l.rename(re));
        if let Some(d) = &mut self.done { d.rename(re); }
    }
}

/// So much somebody has to like whoever has come along that it is a help.
const FOND: f32 = 0.30;

impl Society {
    /// What lies on the cloth of such a table, as far as it has got: for whoever draws it. (`kind`: what it is to be.)
    pub fn drawn_on_the_cloth(&self, l: Place, w: &Table, kind: &str) -> Option<crate::droid::wrought::Drawn> {
        let k = ware(kind)?;
        let head = self.people.get(w.who as usize).filter(|_| w.who != 0).and_then(|q| q.droid.as_deref()).map(|d| d.head);
        let (hair, iris) = self.colours_of(w.who, head.as_ref());
        let page = crate::life::wrought::Wrought {
            kind: k.id.into(), of: w.of, who: if k.awake() { w.who } else { 0 }, head, parts: w.parts.iter().take(5).copied().collect(), pose: crate::life::wrought::pose_of(k.id), cloth: w.cloth, hair, iris, notes: w.seed,
            beads: if k.awake() { (1 << crate::life::wrought::BEADS) - 1 } else { 0 }, steel: self.is_the_black_house(l), set: if k.id == "brolly" { 0 } else { 2 }, grade: 4, ..Default::default()
        };
        // (shut, it lies from corner to corner; open it would be wider than the table)
        Some(page.drawn(w.step))
    }
}

/// What is made there of a docket: the row of the roads.
pub(super) fn made_of(d: &Docket) -> Option<&'static Made> {
    Made::by_id(&d.how)
}

impl Society {
    /// The table that such a docket hangs on, if there is somebody or something on it.
    pub(super) fn table(&self, l: Place, t: Tok) -> Option<&Table> {
        self.works.mills.at(l)?.works.flow.get(t).and_then(|t| if let It::Work(w) = &t.c.it { Some(&**w) } else { None })
    }
    pub(super) fn table_mut(&mut self, l: Place, t: Tok) -> Option<&mut Table> {
        let m = self.works.mills.at_mut(l).filter(|m| m.works.flow.get(t).is_some())?;
        if let It::Work(w) = &mut m.works.flow.tok_mut(t).c.it { Some(&mut **w) } else { None }
    }

    // ------------------------------------------------------------- the Knife Edge

    /// A quarter turn to the left. From that moment on there are two of them at that table, and only one of the two is anybody. It has been begun, and nobody has them back any more.
    pub(super) fn sits_opposite(&mut self, l: Place, t: Tok, hand: Id) {
        let Some((It::Soul(id), d)) = self.works.mills.at(l).and_then(|m| m.works.flow.get(t)).map(|t| (t.c.it.clone(), t.c.docket.clone())) else { return };
        let how = if self.p(id).wakeful() { Leave::Force } else { Leave::Dark };
        let chair = self.comes_off(id, hand, how, Seat::Torso);
        let wish = self.wish_of(l, d.order);
        if let (Some(m), Some(c)) = (self.works.mills.at_mut(l), &chair) { m.is_off(d.lot, c); }
        // (whoever has been made into something before is known by it)
        let times = self.times_made(id);
        let table = Table { who: id, of: id, chair, spare: wish.as_ref().map_or(vec![], |w| w.arms.clone()), seed: hash(self.seed, &[id as i64, d.lot as i64, 0x7AB1E]) as u32, times, cloth: wish.as_ref().map_or([0; 2], |w| w.cloth), ..Table::default() };
        self.is_now(l, t, It::Work(Box::new(table)));
        self.is_written(l, t, Step::Begun(d.how.clone()));
        self.has_come_as_far_as(l, d.order, &d.how, Come::Begun);
        self.is_there_now(l, t);
    }
    /// They have thought better of what they were made into, or nobody has: out of it once more, over the Edge. What they were made of goes into the fire.
    fn gets_up_again(&mut self, l: Place, t: Tok) {
        let Some(id) = self.works.mills.at(l).and_then(|m| m.works.flow.get(t)).and_then(|t| t.c.who()) else { return };
        self.comes_out_of_it(id);
        let seed = hash(self.seed, &[id as i64, t as i64, 0x7AB1F]) as u32;
        self.is_now(l, t, It::Work(Box::new(Table { who: id, of: 0, seed, times: self.times_made(id), ..Table::default() })));
        self.is_there_now(l, t);
    }
    /// Whoever has been a thing is only a head again: the page is closed, and whatever was put under them is off.
    pub(super) fn comes_out_of_it(&mut self, id: Id) {
        if let Some(no) = self.made_into(id).map(|w| w.no) { self.page_is_closed(no); }
        if let Some(d) = self.p_mut(id).droid.as_deref_mut() { (d.torso, d.limbs, d.own, d.into) = (None, [None; 4], [0.0; 5], None); }
        self.p_mut(id).refitted();
        self.noted(id);
    }

    // ------------------------------------------------------------- box by box

    /// What a score of the right wall says is done, done. False: that is done there as it is anywhere.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn at_a_table(&mut self, l: Place, g: &Graph, s: St, option: &str, d: Deed, hand: Id, t: Tok) -> bool {
        let make = g.posts[s as usize].make;
        if g.gears.is_none() || !(stands_a_table(make) || matches!(make, "graft" | "pickup" | "usher")) { return false; }
        // (the potting bench at which heads come out of cups is a potting bench)
        if make == "graft" && self.table(l, t).is_none() { return false; }
        if make == "pickup" { return self.at_the_little_doors(l, s, option, d, t); }
        let who = self.works.mills.at(l).and_then(|m| m.works.flow.get(t)).and_then(|t| t.c.who()).unwrap_or(0);
        match (make, d) {
            ("usher", Deed::Off(Part::Head, _)) if option == "again" => self.gets_up_again(l, t),
            ("usher", Deed::Off(Part::Head, _)) => self.sits_opposite(l, t, hand),
            // (a hurry costs them something)
            ("usher", Deed::Wrong(1)) => self.each_on_the_chair(l, t, |x| x.taken_off()),
            // ---- they are asked; and whoever will not do it by themselves is helped
            (_, Deed::Ask) => {
                let you = self.works.mills.at(l).and_then(|m| m.task(s)).is_some_and(|t| t.job.asked == 1);
                let fear = if who != 0 { self.p(who).mood.fear } else { 0.0 };
                if let Some(w) = self.table_mut(l, t).filter(|w| w.asked == Asked::Nobody && w.who != 0) { (w.asked, w.fear) = (if you { Asked::You } else { Asked::House }, fear); }
            }
            (_, Deed::Wrong(2)) => if let Some(w) = self.table_mut(l, t) { w.asked = Asked::Clamp; },
            // ---- the light goes out, and there is nobody at the other end
            ("crossing", Deed::Wrong(_)) => if let Some(w) = self.table_mut(l, t) { w.dark = true; },
            ("proof", Deed::Wrong(_)) => self.has_not_done_it(l, t),
            ("crossing", Deed::Serve(_)) if option == "home" => {}
            (_, Deed::Serve(_)) => self.is_as_far_as(l, g, s, t),
            // (put out, and woken: that is written down, as everywhere)
            (_, Deed::Quiet | Deed::Wake) if who != 0 => return false,
            _ => {}
        }
        true
    }
    fn each_on_the_chair(&mut self, l: Place, t: Tok, mut f: impl FnMut(&mut Limb)) {
        if let Some(c) = self.table_mut(l, t).and_then(|w| w.chair.as_mut()) { f(&mut c.limb); c.on.iter_mut().flatten().for_each(&mut f); }
    }
    /// The thing is as far as the stop at which it stands.
    fn is_as_far_as(&mut self, l: Place, g: &Graph, s: St, t: Tok) {
        let Some(d) = self.works.mills.at(l).and_then(|m| m.works.docket(t)).cloned() else { return };
        let Some(m) = made_of(&d) else { return };
        let boxes = m.stops.len() as u8;
        let stop = plan_roads::stop_of(g.posts[s as usize].id).map_or(d.at, |r| r.1) + 1;
        self.takes_up_what_lies_there(l, s, t);
        let kept = d.more.split_whitespace().any(|k| arms_for(k) > 0);
        if let Some(w) = self.table_mut(l, t) { w.is_as_far_as(m.id, stop.min(boxes), kept); w.step = w.step.max(stop); }
        self.reads_again(l, t);
        self.has_come_as_far_as(l, d.order, m.id, if stop > boxes { Come::Tried } else { Come::Making(stop) });
        self.somebody_has_come_along(l, s, d.order, self.table(l, t).map_or(0, |w| w.who));
    }
    /// Whoever has signed for them has come along, and stands at the rail before one of the boxes: they have been seen. It takes a third of the fear off whoever is fond of them; and whoever has reason to be afraid of them has a third more.
    /// (Of the people of the town one in four comes along.)
    pub(super) fn somebody_has_come_along(&mut self, l: Place, s: St, order: u32, who: Id) {
        if who == 0 || !self.p(who).wakeful() { return; }
        let Some(by) = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order && order != 0)).filter(|o| o.wish.as_ref().is_some_and(|w| !w.along)).map(|o| o.by) else { return };
        let there = if by == PLAYER { self.stands_before_it(l, s, by) } else { by != 0 && self.p(by).alive() && crate::rng::hash01(self.seed, &[by as i64, order as i64, 0xA1006]) < 0.25 };
        if !there { return; }
        if let Some(w) = self.works.mills.at_mut(l).and_then(|m| m.orders.iter_mut().find(|o| o.no == order)).and_then(|o| o.wish.as_mut()) { w.along = true; }
        let (like, now) = (self.p(who).tie(by).map_or(0.0, |t| t.like), self.clock.t);
        let k = if like >= FOND { 2.0 / 3.0 } else if like < -0.1 { 4.0 / 3.0 } else { return };
        let q = self.p_mut(who);
        q.mood.fear = (q.mood.fear * k).min(1.0);
        q.note(now, if k < 1.0 { "They have come along. I could see them the whole time, up at the rail. I held quite still, so that they should not worry.".into() } else { "They stood up at the rail and looked on. I had hoped that it would be anybody else.".to_string() }, 0.6, vec![by]);
    }
    /// It has not done what it is for. It is tried once more; and if that is no good either whoever has ordered it has their money back that minute.
    fn has_not_done_it(&mut self, l: Place, t: Tok) {
        let Some((order, kind)) = self.works.mills.at(l).and_then(|m| m.works.docket(t)).map(|d| (d.order, d.how.clone())) else { return };
        let twice = self.works.mills.at_mut(l).is_some_and(|m| m.works.is_not_good_enough(t));
        if twice && order != 0 { self.cannot_be_made(l, order, Some(&kind), "It has been tried twice, and it would not do what it is for."); }
    }

    /// What has come in at the flap behind the machine lies on the table from now on, and is not used up: a trunk that is nobody's is set on the chair, an arm off the rope lies beside whatever is made of it, and of a coat there are two colours.
    fn takes_up_what_lies_there(&mut self, l: Place, s: St, t: Tok) {
        let things: Vec<Tok> = self.works.mills.at(l).and_then(|m| m.works.flow.posts[s as usize].run.as_ref()).map_or(vec![], |r| r.things.iter().filter(|x| x.0 >= ASIDE && x.1 != 0).map(|x| x.1).collect());
        for x in things {
            let Some(m) = self.works.mills.at_mut(l).filter(|m| m.works.flow.get(x).is_some_and(|x| x.at == Where::In(s))) else { continue };
            let c = &mut m.works.flow.tok_mut(x).c;
            if !matches!(c.it, It::Part(_) | It::Ware(Ware::Goods(_))) { continue; }
            let it = std::mem::replace(&mut c.it, It::Load(Load::default()));
            let Some(w) = self.table_mut(l, t) else { continue };
            match it {
                It::Part(p) if p.limb.seat == Seat::Torso => if w.chair.is_none() { w.chair = Some(p); },
                It::Part(p) if p.limb.seat.arm() => w.spare.push(p.limb),
                It::Ware(Ware::Goods(v)) => if let Some(g) = v.iter().find_map(|s| s.wear.as_ref()) { w.cloth = [g.a, g.b].map(packed); },
                _ => {}
            }
        }
    }
    /// A job at a table is over. Whatever its score has forgotten to say has been done all the same.
    pub(super) fn is_through_at_the_table(&mut self, l: Place, g: &Graph, s: St) {
        let make = g.posts[s as usize].make;
        if !(stands_a_table(make) || matches!(make, "graft" | "pickup" | "usher")) { return; }
        let Some(m) = self.works.mills.at(l) else { return };
        let option = m.works.did_last(s).to_string();
        let Some(r) = m.works.flow.posts[s as usize].run.as_ref() else { return };
        // (it was cut short: somebody has been had out of it)
        let whole = r.t >= r.long;
        let Some(t) = r.toks.first().copied().filter(|t| m.works.flow.get(*t).is_some_and(|x| x.at == Where::In(s))) else { return };
        self.takes_up_what_lies_there(l, s, t);
        if !whole || option == BY { return; }
        match make {
            // (on the edge she has got up out of the frame, and sits opposite herself)
            "usher" if option == "again" => if self.table(l, t).is_some_and(|w| w.step != 0) { self.gets_up_again(l, t); },
            "usher" => if self.table(l, t).is_none() { self.sits_opposite(l, t, 0); },
            "pickup" => self.is_put_behind_its_door(l, t),
            "crossing" if option == "home" => {}
            _ => {
                let failed = self.works.mills.at(l).and_then(|m| m.works.docket(t)).is_some_and(|d| d.once & once::AGAIN != 0);
                if !failed { self.is_as_far_as(l, g, s, t); }
            }
        }
    }

    // ------------------------------------------------------------- how it is asked

    /// What a machine at which a table stands has to be told: who asks her, and the name of whoever has signed, for whatever writes one.
    pub(super) fn numbers_for_a_table(&self, l: Place, s: St, d: &Docket, who: Id, j: &mut Job) {
        let Some(m) = self.works.mills.at(l) else { return };
        // (nobody sits before the little doors: somebody stands there)
        let name = m.names[0].get(s as usize).map_or("", String::as_str);
        if let Some(c) = m.counter.first().filter(|_| name == "pickup" && d.what == What::Frame) { self.numbers_for_the_counter(l, c, j); }
        // (whoever is only let by stands there for as many beats as that takes)
        if j.option == 255 { j.much = bloom_mill::works_great::BYS as f32; return; }
        if d.what != What::Work { return; }
        let Some(o) = m.orders.iter().find(|o| o.no == d.order && d.order != 0) else { return };
        let here = made_of(d).is_some_and(|x| plan_roads::stop_of(name).is_some_and(|r| r.0 == x.road && r.1 == asks_at(x.road).0));
        if here && who != 0 && o.wish.as_ref().is_some_and(|w| w.myself) { j.asked = if self.stands_before_it(l, s, o.by) { 1 } else { 2 }; }
        for (a, b) in j.word.iter_mut().zip(self.people.get(o.by as usize).filter(|_| o.by != 0).map_or("", |q| q.given.as_str()).bytes().filter(|b| b.is_ascii_alphabetic() || *b == b' ')) { *a = b; }
    }
    /// Whoever has signed for them stands before the machine. (Of somebody of the town it is known that they had meant to come, and one in twenty stands there and cannot say it: then it is said for them.)
    fn stands_before_it(&self, l: Place, s: St, by: Id) -> bool {
        if by == PLAYER { return self.works.mills.watched == Some(l) && self.works.mills.eye.zip(self.room_of(l, s)).is_some_and(|(e, room)| (glam::Vec3::from(room.translation) - e).length() < 9.0); }
        by != 0 && self.p(by).alive() && crate::rng::hash01(self.seed, &[by as i64, s as i64, 0xA51]) > 0.05
    }
    /// One stroke before it is time the box on the nearest wall has rung for whoever wants to ask them themselves. The road waits for them, for two minutes; and if they do not come somebody says that they were going to. True: it does not begin yet.
    pub(super) fn waits_for_whoever_asks(&mut self, l: Place, g: &Graph, s: St, v: &[Offer]) -> bool {
        let Some((road, stop)) = plan_roads::stop_of(g.posts[s as usize].id) else { return false };
        if asks_at(road).0 != stop { return false; }
        let Some(t) = v.first().and_then(|o| o.toks.first()).copied() else { return false };
        let Some((order, some)) = self.works.mills.at(l).and_then(|m| m.works.docket(t)).map(|d| (d.order, d.some)) else { return false };
        let Some(now) = self.works.mills.at(l).map(|m| m.works.flow.now) else { return false };
        let Some(o) = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order && order != 0)).filter(|o| some && o.by == PLAYER && o.wish.as_ref().is_some_and(|w| w.myself)).cloned() else { return false };
        if self.stands_before_it(l, s, o.by) { return false; }
        let Some(w) = self.works.mills.at_mut(l).and_then(|m| m.orders.iter_mut().find(|x| x.no == order)).and_then(|o| o.wish.as_mut()) else { return false };
        if w.waits == 0 { w.waits = now; }
        if now >= w.waits + WAITS { return false; }
        // (in two seconds somebody looks round again)
        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.posts[s as usize].not_before = now + 2000; m.works.flow.nudge(s); }
        true
    }
    /// She is at the last box before the one at which she is asked, and whoever has signed wants to do that themselves: they are told now, and not before.
    pub(super) fn rings_for_whoever_asks(&mut self, l: Place, order: u32) {
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(o) = m.orders.iter().find(|o| o.no == order).filter(|o| o.by == PLAYER && o.wish.as_ref().is_some_and(|w| w.myself && !w.rung)) else { return };
        let Some(t) = o.things.iter().find(|t| (Come::Begun..Come::Tried).contains(&t.come)) else { return };
        let Some(made) = Made::by_id(&t.kind) else { return };
        let (stop, shop) = asks_at(made.road);
        let at = match t.come { Come::Making(n) => n, _ => 0 };
        // (whoever is awake in it is asked; and of all that is made of her it is the last that she becomes herself)
        if at + 1 < stop || at > stop || o.things.last().is_none_or(|x| x.kind != t.kind) { return; }
        let who = m.page(o.lot).map_or(0, |p| p.who);
        if let Some(w) = self.works.mills.at_mut(l).and_then(|m| m.orders.iter_mut().find(|x| x.no == order)).and_then(|o| o.wish.as_mut()) { w.rung = true; }
        let them = if who != 0 { super::desk::pronouns(self.p(who)) } else { ["they", "them", "their"] };
        self.works.word.push((Tone::Word, format!("They are ready for you at {shop}. {} has been told that you are coming.", crate::life::handle::capital(them[0]))));
    }

    // ------------------------------------------------------------- what the dockets say, and who hangs on them

    /// A great house moves people, tables and things about by their dockets alone. Afterwards everybody has on theirs again what belongs there: a head that has got up from a table is whoever sat at it, what has gone down the flap is
    /// what sat on the chair, and a table on which there is nothing any more is only a table.
    pub(super) fn everybody_has_their_own(&mut self, l: Place) {
        let Some(m) = self.works.mills.at(l) else { return };
        let bare: Vec<(Tok, Docket)> = m.works.flow.toks.iter().filter(|t| match (t.c.docket.what, &t.c.it) {
            (What::Frame, _) => false,
            (What::Table, it) => *it != It::Frame,
            (What::Work, it) => !matches!(it, It::Work(_)),
            (_, It::Frame) => true,
            // (they have got up, and the docket of the table says so already)
            _ => false,
        }).map(|t| (t.id, t.c.docket.clone())).collect();
        for (t, d) in bare {
            let it = match d.what {
                What::Table => It::Frame,
                // (whatever nobody has bought until four goes on to a table as it stood there)
                What::Work if d.errand != Errand::None || d.rounds > 1 => { self.is_nobodys_thing_any_more(l, t); if self.table(l, t).is_some() { continue } It::Work(Box::default()) }
                What::Work => match self.works.mills.at(l).and_then(|m| m.works.flow.get(t)).map(|t| t.c.it.clone()) {
                    Some(It::Soul(_)) => { self.sits_opposite(l, t, 0); continue }
                    _ => It::Work(Box::new(Table { seed: hash(self.seed, &[l.0 as i64, l.1 as i64, t as i64, 0x7AB20]) as u32, ..Table::default() })),
                },
                What::Head if d.some => match self.who_has_got_up(l, d.lot) { Some(id) => It::Soul(id), None => continue },
                What::Ware => match d.how.as_str() {
                    "oil" => It::Ware(Ware::Weighed(Load { of: super::Bulk::Oil, grams: d.grams, ..Load::default() })),
                    "coils" => It::Ware(Ware::Weighed(Load { of: super::Bulk::Wire, grams: d.grams, ..Load::default() })),
                    "cells" => It::Ware(Ware::Weighed(Load { of: super::Bulk::Charge, grams: d.grams, ..Load::default() })),
                    "coat" => It::Ware(Ware::Goods(self.a_coat_out_of_the_store(l).into_iter().collect())),
                    "empty" => It::Ware(Ware::Goods(self.the_empty_head(l, d.lot).into_iter().collect())),
                    _ => It::Load(Load { of: super::Bulk::Metal, grams: d.grams, lots: vec![d.lot], hot: false }),
                },
                // (what was left on a chair has gone down the flap behind the last box, and what nobody has asked for out behind the proof: so many kilos, and the number of whoever that was)
                _ => {
                    let mut grams = d.grams;
                    if d.how == "chair" {
                        if let Some(w) = self.table_of(l, d.lot).and_then(|t| self.table_mut(l, t)) {
                            grams = (w.chair.as_ref().map_or(0.0, |c| c.mass()) * 1000.0) as u32 + w.spare.iter().map(|x| (x.mass() * 1000.0) as u32).sum::<u32>();
                            (w.chair, w.spare) = (None, vec![]);
                        }
                        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c.docket.grams = grams; }
                    }
                    It::Load(Load { of: super::Bulk::Metal, grams, lots: if d.lot != 0 { vec![d.lot] } else { vec![] }, hot: false })
                }
            };
            // (what stands on the docket is what the clockwork goes by: nothing is read anew here)
            if let Some(m) = self.works.mills.at_mut(l).filter(|m| m.works.flow.get(t).is_some()) { m.works.flow.tok_mut(t).c.it = it; }
            self.is_there_now(l, t);
        }
    }
    /// The table with such a lot at it.
    fn table_of(&self, l: Place, lot: u32) -> Option<Tok> {
        self.works.mills.at(l)?.works.flow.toks.iter().find(|t| t.c.docket.lot == lot && lot != 0 && matches!(t.c.it, It::Work(_))).map(|t| t.id)
    }
    /// Somebody with that number has got up from a table, and is only a head in a cup. Who that is: whoever sat there.
    fn who_has_got_up(&mut self, l: Place, lot: u32) -> Option<Id> {
        if let Some(t) = self.table_of(l, lot) { if let Some(w) = self.table_mut(l, t).filter(|w| w.who != 0) { return Some(std::mem::take(&mut w.who)); } }
        // (the table has been cleared already: then the page knows it)
        self.works.mills.at(l).and_then(|m| m.page(lot)).map(|p| p.who).filter(|i| *i != 0 && self.p(*i).alive())
    }
    /// A coat that somebody was relieved of an hour ago, for an umbrella. If none hangs there it is one that nobody has asked for.
    fn a_coat_out_of_the_store(&mut self, l: Place) -> Option<Stack> {
        use crate::body::wardrobe::Slot;
        let coat = |s: &Stack| s.wear.as_ref().is_some_and(|g| matches!(g.slot(), Slot::Jacket | Slot::OuterTop) && g.wrought == 0);
        let m = self.works.mills.at_mut(l)?;
        let k = m.store.iter().position(|o| matches!(&o.it, It::Ware(Ware::Goods(v)) if v.len() == 1 && coat(&v[0])))?;
        if let It::Ware(Ware::Goods(v)) = m.store.remove(k).it { v.into_iter().next() } else { None }
    }
    /// The head out of which somebody has gone over: a thing like another, and one can find it again by its number.
    fn the_empty_head(&mut self, l: Place, lot: u32) -> Option<Stack> {
        let who = self.table_of(l, lot).and_then(|t| self.table(l, t)).map(|w| w.who).filter(|i| *i != 0)?;
        let head = Limb { soul: 0, ..self.p(who).droid.as_deref()?.head };
        Some(Stack::part(Lump::from(head)))
    }

    /// A table is cleared: what is left on it, and lies beside it, goes where everything goes there. Whoever sat at it has got up before that; and if she has not she is not cleared away with it.
    pub(super) fn is_cleared_away(&mut self, l: Place, w: Table, d: &Docket) {
        if w.who != 0 && self.p(w.who).alive() && self.works.mills.at(l).is_none_or(|m| m.token_of(w.who).is_none()) {
            let head = self.p(w.who).droid.as_deref().is_none_or(|d| d.torso.is_none());
            let c = super::Cargo { docket: Docket { what: if head { What::Head } else { What::Body }, lot: d.lot, ..Docket::default() }, it: It::Soul(w.who) };
            if let Some(x) = self.p_mut(w.who).droid.as_deref_mut() { x.berth = crate::droid::Berth::Free; }
            self.into_the_store(l, c);
        }
        let mut grams = 0.0;
        // (what has been bored, sawn and beaten is so many kilos of it; what nobody has touched yet is a part like any other)
        for x in &w.parts { grams += x.mass() * 1000.0; }
        for x in w.spare.into_iter().map(Lump::from).chain(w.chair) { self.kept_or_not(l, x); }
        if let Some(m) = self.works.mills.at_mut(l) { m.tank[super::Bulk::Metal as usize] += grams as u64; }
    }

    // ------------------------------------------------------------- behind the little doors

    /// The table has come to the doors. From this moment on it is a thing: there is a number on it, and a page about it; and whoever is in it is in it.
    pub(super) fn is_put_behind_its_door(&mut self, l: Place, t: Tok) {
        let Some(d) = self.works.mills.at(l).and_then(|m| m.works.docket(t)).filter(|d| d.what == What::Work).cloned() else { return };
        let Some(w) = self.table(l, t).filter(|w| w.done.is_none()).cloned() else { return };
        let Some(kind) = ware(&d.how) else { return };
        let (page, order) = (self.works.mills.at(l).and_then(|m| m.page(d.lot)).cloned().unwrap_or_default(), self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == d.order && d.order != 0)).cloned());
        let wish = order.as_ref().and_then(|o| o.wish.as_deref()).cloned().unwrap_or_default();
        let shape = order.as_ref().and_then(|o| o.things.iter().find(|x| x.kind == kind.id)).map_or_else(|| (hash(self.seed, &[t as i64, w.seed as i64, 0x5A4E]) % 4) as u8, |x| x.shape);
        let who = if kind.awake() { w.who } else { 0 };
        // (whoever has brought them has their name on the plate, if nobody has said anything else)
        let plate = if wish.bare { String::new() } else if !wish.plate.is_empty() { wish.plate.clone() } else if w.of != 0 { self.p(w.of).given.clone() } else { String::new() };
        let making = Making {
            kind: kind.id, shape, works: l, lot: d.lot, of: w.of, who, by: page.by, to: order.as_ref().map_or(0, |o| o.by), asked: if who == 0 { Asked::Nobody } else { w.asked }, off: wish.off && kind.awake() || w.dark,
            head: if who != 0 { self.p(who).droid.as_deref().map(|d| d.head) } else { None }, parts: w.parts.clone(), suits: 0.0, fear: w.fear, times: w.times, cloth: w.cloth, plate, keeps: wish.keeps, free: wish.free,
            opens: if kind.does.contains(&Does::Open) { page.doors.clone() } else { vec![] }, points: if kind.id == "lodestar" { page.by } else { 0 },
        };
        let is = match self.is_made_into(making) {
            Ok(no) => {
                self.is_written(l, t, Step::Made(no, kind.id.into()));
                match kind.goes {
                    // (on a body of its own it stands there itself, and is somebody whom one can talk to)
                    Goes::Walks(models) if who != 0 => { self.has_another_body(who, models, &w.parts); It::Soul(who) }
                    _ => It::Ware(Ware::Made { no, shape }),
                }
            }
            // (there is nothing on the table that it could be made of: somebody has had it off there on the way)
            Err(why) => {
                if d.order != 0 { self.cannot_be_made(l, d.order, Some(kind.id), why); }
                It::Load(Load { of: super::Bulk::Metal, grams: w.grams(), lots: vec![d.lot], hot: false })
            }
        };
        if let Some(w) = self.table_mut(l, t) {
            // (whoever is in it does not sit at the table any more)
            if who != 0 && !matches!(is, It::Load(_)) { w.who = 0; }
            w.done = Some(Box::new(is));
        }
    }
    /// It lies there: behind which door, or where in the window. Whoever has ordered it hears of it now, and not before.
    pub(super) fn lies_behind_a_door(&mut self, l: Place, s: St) {
        let Some(m) = self.works.mills.at(l) else { return };
        let v: Vec<(Tok, u16, u32, String, u32)> = m.works.flow.kept(s).filter(|(_, t)| t.c.docket.what == What::Ware && t.c.docket.order != 0).map(|(n, t)| (t.id, n, t.c.docket.order, t.c.docket.how.clone(), self.number_on(&t.c.it))).collect();
        for (t, door, order, kind, no) in v {
            let fresh = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order)).is_some_and(|o| o.things.iter().any(|x| x.kind == kind && x.come != Come::Ready && x.no == 0));
            if !fresh { continue; }
            self.is_written(l, t, Step::Ready(door, kind.clone()));
            self.is_ready_for_them(l, order, &kind, no, door);
        }
    }
    /// The number on something that was made there; nought: there is none.
    pub(super) fn number_on(&self, it: &It) -> u32 {
        match it { It::Ware(Ware::Made { no, .. }) => *no, It::Soul(id) => self.made_into(*id).map_or(0, |w| w.no), _ => 0 }
    }
    /// Another body under the same head: that of one of the service models, and their own arms on it, where they have been asked to keep them. (What such a one looks like, and what it can do, is another matter: `life::wrought`.)
    pub(super) fn has_another_body(&mut self, id: Id, models: &[&str], own: &[Limb]) {
        let seed = hash(self.seed, &[id as i64, 0xB0D1E5]) as u32;
        let Some(d) = self.p_mut(id).droid.as_deref_mut() else { return };
        let Some((torso, limbs)) = another_body(id, models, own, seed) else { return };
        (d.torso, d.limbs, d.own) = (Some(torso), limbs, [0.4; 5]);
        self.p_mut(id).refitted();
        self.noted(id);
    }
}
/// The trunk of one of those models, and what hangs on it: arms of their own, and its own legs, if it goes on any.
pub(super) fn another_body(id: Id, models: &[&str], own: &[Limb], seed: u32) -> Option<(Limb, [Option<Limb>; 4])> {
    let (class, model) = models.get(seed as usize % models.len().max(1)).and_then(|m| book::by_id(m))?;
    let legs = class != Class::Misc && book::model(class, model).gear.legs();
    let part = |s: Seat, k: u32| Limb { first: id, ..Limb::new(class, model, s, seed.wrapping_mul(31).wrapping_add(k)) };
    let arm = |s: Seat| own.iter().find(|l| l.seat == s).copied();
    Some((part(Seat::Torso, 1), [arm(Seat::ArmL), arm(Seat::ArmR), legs.then(|| part(Seat::LegL, 4)), legs.then(|| part(Seat::LegR, 5))]))
}
/// How somebody takes what is asked of them, as a machine is told it (`station::Job::temper`).
pub(super) fn as_a_number(t: Temper) -> u8 {
    use Temper::*;
    [Pleads, Bargains, Fights, Talks, Warns, Proud, Numb].iter().position(|x| *x == t).map_or(0, |i| i as u8 + 1)
}
fn packed(c: crate::color::Rgb) -> u32 {
    (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32
}
