//! Pickup, in the hall by the street: what has been ordered is fetched there; what nobody has ordered stands in the window until four o'clock; and what becomes of it then.
//!
//! Whatever lies there is a thing like any other that the works have in their hands: a token that is kept at the machine with the little doors, behind which of them, or where in the window (`station::place("pickup", ..)`). There is no second
//! list. Whoever comes for something is written down as standing at the counter ([`Call`]); the machine takes them one after the other, as it takes everybody ([`Society::sees_to_whoever_has_come`]); and at the moment at which its score says
//! `Serve(8)` it is theirs ([`Society::is_handed_out`]). So it is the same for somebody of the town at three in the morning whom nobody sees, and for the player.
//!
//! There are as many speaking things about from one works as the plate on the wall allows, and no more ([`LICENCE`]): it is the bound of the books, hung up for everybody to read.

use super::bargain::Left;
use super::desk::pronouns;
use super::roads::Table;
use super::great_house::named;
use super::wishes::{a, Come};
use super::{Cargo, Id, It, Place, Step, Ware};
use crate::droid::{Berth, Change, Droid};
use crate::life::handle::capital;
use crate::life::live::yaw_of;
use crate::life::item::Stack;
use crate::life::person::{Role, PLAYER};
use crate::life::society::Society;
use crate::life::stage::{Event, Stage};
use crate::life::tidings::Tone;
use crate::life::wrought::given::Given;
use crate::life::wrought::wares::{ware, Goes};
use crate::rng::{hash, Rng};
use crate::time::DAY;
use bloom_mill::flow::{Graph, St, Tok, Where, BEAT};
use bloom_mill::plan_great::{BEHIND, DOORS, SHELVES, STANDS};
use bloom_mill::plan_great_roads::Made;
use bloom_mill::score::Deed;
use bloom_mill::station;
use bloom_mill::works::{Errand, Letter, Offer, What};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// So many articles that can speak may be about from one works. From [`SHY`] on the window sells none any more, and at [`WAITS`] the people of the town wait for theirs. (The player's own are not counted, and nobody refuses them.)
pub const LICENCE: usize = 120;
pub const SHY: usize = 100;
pub const WAITS: usize = 112;
/// What stands in the window costs so much more than to order it.
pub const WINDOW: f32 = 1.5;
/// To have somebody taken out of what they are, and to have a thing without one's half of the ticket: coins.
pub const OUT_OF_IT: f32 = 20.0;
pub const NO_HALF: f32 = 5.0;
/// From the tenth day on the lamp over the door is red, and after a fortnight it stands in the window.
const RED: f64 = 10.0 * DAY;
const FORTNIGHT: f64 = 14.0 * DAY;
/// So many go round at the most, on tables, on the river and in the window; whoever would be one more goes by the slot.
const ROUND: usize = 60;
/// Four o'clock, and for how many minutes the blind is down.
const FOUR: f32 = 16.0;

/// Somebody stands at the counter there.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Call {
    pub by: Id,
    pub asks: Asks,
    /// for which thing, by its token; under which order, if it has been ordered
    pub tok: Tok,
    pub order: u32,
    pub since: f64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Asks {
    /// with their half, and it fits
    #[default]
    Fetch,
    /// they only want to look at it; or they have the half of something else
    Look, Wrong,
    /// it is not behind its door any more
    Late,
    /// they have no half: it is held up, and asked
    Lost,
    /// somebody is to be taken out of a thing
    Back,
    /// out of the window
    Buys,
}
/// Something has been handed over, to whom, and where they are to have it: for whoever puts things into people's hands (`Stage`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Handed {
    pub no: u32,
    pub shape: u8,
    pub to: Id,
    pub lot: Place,
}
/// What is heard behind the little doors while somebody stands before them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Behind {
    /// who hums, behind which door, since when, and which of the eight notes is next
    hums: Option<(u32, u16, f32, u8)>,
    /// when it is somebody's turn again
    next: f32,
    /// whoever is meant has heard a step that they know, and has said so
    meant: bool,
}
/// One of the things that somebody has ordered, for whoever draws the page.
#[derive(Clone, Debug, PartialEq)]
pub struct Ordered {
    pub order: u32,
    pub lot: u32,
    /// whoever it is made of; and into what
    pub name: String,
    pub kind: String,
    pub come: Come,
    pub door: u16,
    pub no: u32,
    /// in about so many minutes of the clock on the wall; and since how many days it lies there
    pub minutes: f32,
    pub days: f32,
    pub fee: f32,
}
/// What there is on the wall of Pickup: one little door, or one place in the window.
#[derive(Clone, Debug, PartialEq)]
pub struct Door {
    pub n: u16,
    pub tok: Tok,
    pub kind: String,
    pub no: u32,
    pub who: Id,
    /// 0 dark, 1 amber: it is being made, 2 green: it lies there, 3 red: from the tenth day on; 4 it stands in the window, with a price
    pub lamp: u8,
    pub coins: f32,
    pub yours: bool,
}

/// How long a beat of what is hummed there is, seconds.
const HUMMED: f32 = 0.62;
/// What is said by night behind the little doors, from one to the next.
const THROUGH_THE_DOORS: [&str; 8] = [
    "They have put out the lamp in the hall. I can still see the street, a little.", "I had thought that it would be louder in here.", "Somebody has stopped outside. No. They have gone on.", "I say my number over to myself, so that I shall know it when it is called.",
    "Does yours open from the outside as well?", "It will be a coat that I know. I have thought about what I shall say.", "There is newspaper in mine. It is from last week. I have read it four times.", "Do not talk so much. They say that it uses the cell.",
];
/// What the people of the town say at the counter to whoever they have fetched there; and of what has nobody in it.
const SAID_TO_HER: [&str; 7] = [
    "There you are. It is not far.", "You will want to see where you are going to be. It is by the window.", "Nobody is going to stare at you. I have told them.", "Say something, so that I know it is you.",
    "We shall go round by the river. You always liked that.", "I did not know whether one says good evening. Good evening.", "I had cleared a shelf. Now I think that you had better be in the kitchen, with us.",
];
const SAID_OF_IT: [&str; 6] = ["So that is what is left of it.", "It is lighter than I thought.", "They said that one need not whisper.", "Well. It will be of use.", "It says her name on it. I had not thought of that.", "Is there no bag for it? Then I shall carry it like this."];

impl Society {
    /// So many that can speak are about from that works: in somebody's hand, on somebody's shelf, on their own feet. Those that lie there yet are not about, and the player's are not counted.
    pub(in crate::life) fn are_about(&self, l: Place) -> usize {
        let Some(m) = self.works.mills.at(l) else { return 0 };
        let here: Vec<u32> = m.works.flow.toks.iter().map(|t| self.number_on(&t.c.it)).filter(|n| *n != 0).collect();
        let on_order = m.orders.iter().filter(|o| o.what == Errand::Made && o.by > PLAYER).flat_map(|o| &o.things).filter(|t| t.come < Come::Fetched && ware(&t.kind).is_some_and(|w| w.awake())).count();
        self.wrought.values().filter(|w| w.works == l && w.who != 0 && w.to != PLAYER && w.last.1 != PLAYER && self.p(w.who).alive() && !here.contains(&w.no)).count() + on_order
    }
    /// How often somebody has been made into something.
    pub(in crate::life) fn times_made(&self, id: Id) -> u8 {
        self.people.get(id as usize).and_then(|q| q.droid.as_deref()).map_or(0, |d: &Droid| d.past.iter().filter(|p| p.what == Change::Wrought).count().min(200) as u8)
    }
    /// Everything that is kept there and is a thing: which token, in which place, and what it is.
    fn lies_there(&self, l: Place, s: St) -> Vec<(Tok, u16, Cargo)> {
        self.works.mills.at(l).map_or(vec![], |m| m.works.flow.kept(s).filter(|(_, t)| t.c.docket.what == What::Ware).map(|(n, t)| (t.id, n, t.c.clone())).collect())
    }
    /// Whoever is awake in something that lies there.
    pub(super) fn whoever_is_in_it(&self, it: &It) -> Id {
        match it { It::Soul(id) => *id, It::Ware(Ware::Made { no, .. }) => self.soul_of(*no).unwrap_or(0), _ => 0 }
    }

    // ------------------------------------------------------------- what the machine with the little doors says

    /// What a score of Pickup says is done, done.
    pub(super) fn at_the_little_doors(&mut self, l: Place, s: St, _option: &str, d: Deed, t: Tok) -> bool {
        let call = self.works.mills.at(l).and_then(|m| m.task(s)).and_then(|t| t.call.clone());
        match (call, d) {
            (Some(c), Deed::Serve(8)) => self.is_handed_out(l, &c),
            // ("I have never seen this person.")
            (Some(c), Deed::Wrong(4)) => if c.by == PLAYER { self.works.word.push((Tone::Word, "They have looked at one another for a long time, and it says that it has never seen you.".into())); },
            (Some(c), Deed::Serve(0)) if c.asks == Asks::Back => self.goes_in_by_the_door_without_a_number(l, &c),
            (Some(_), _) => {}
            // ---- it has come in off its table, and lies behind its door
            (None, Deed::Serve(8)) if t != 0 => self.is_put_behind_its_door(l, t),
            _ => {}
        }
        true
    }
    /// Somebody has come: with their half, or without; for something out of the window; or because of somebody who is in a thing. They are seen to before the tables are. True: it has begun.
    pub(super) fn sees_to_whoever_has_come(&mut self, l: Place, g: &Graph, s: St) -> bool {
        loop {
            let Some(m) = self.works.mills.at(l) else { return false };
            if !m.works.flow.runs(g, s as usize) { return false; }
            let Some(c) = m.counter.first().cloned() else { return false };
            let place = m.works.flow.get(c.tok).and_then(|t| if let Where::Kept(at, n) = t.at { (at == s).then_some(n) } else { None });
            let kind = m.works.docket(c.tok).and_then(|d| Made::by_id(&d.how)).map_or(0, |m| m.kind());
            // (somebody else has it, or it has gone round)
            if place.is_none() && matches!(c.asks, Asks::Fetch | Asks::Look | Asks::Lost | Asks::Buys) { if let Some(m) = self.works.mills.at_mut(l) { m.counter.remove(0); } continue; }
            let option = match c.asks { Asks::Fetch | Asks::Buys => "over", Asks::Look => "show", Asks::Wrong => "wrong", Asks::Late => "late", Asks::Lost => "lost", Asks::Back => "back" };
            let hand = self.hand_at(l, g, s);
            self.has_begun(l, g, s, Offer { option, weight: 1.0, kind, place: place.unwrap_or(0).min(250) as u8, ..Offer::default() }, hand);
            // (whoever is being seen to does not stand in the row any more: whose job it is stands beside it)
            let Some(m) = self.works.mills.at_mut(l) else { return false };
            m.counter.remove(0);
            let begun = m.works.flow.posts[s as usize].run.is_some();
            if let Some(t) = m.tasks.iter_mut().find(|t| t.0 == s).filter(|_| begun) { t.1.call = Some(c); }
            return begun;
        }
    }
    /// How a job at the counter is to look: who stands there, whether somebody is in it, and whether they came when she was asked.
    pub(super) fn numbers_for_the_counter(&self, l: Place, c: &Call, j: &mut station::Job) {
        let Some(t) = self.works.mills.at(l).and_then(|m| m.works.flow.get(c.tok)) else { return };
        let (who, no) = (self.whoever_is_in_it(&t.c.it), self.number_on(&t.c.it));
        j.awake = who != 0 && self.p(who).wakeful();
        if who != 0 { j.mind = super::victims::mind_of(self.p(who), None); j.mind.glad = self.p(who).tie(c.by).map_or(0.0, |t| t.like); }
        j.asked = match self.page(no).map(|w| w.asked) { Some(crate::life::wrought::Asked::You) => 1, _ => if self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == c.order)).and_then(|o| o.wish.as_deref()).is_some_and(|w| w.myself) { 2 } else { 0 } };
    }

    /// It is theirs. It has gone out of the house, and who has it is written down.
    fn is_handed_out(&mut self, l: Place, c: &Call) {
        if !matches!(c.asks, Asks::Fetch | Asks::Buys | Asks::Lost) { return; }
        let Some(t) = self.works.mills.at(l).and_then(|m| m.works.flow.get(c.tok)).cloned() else { return };
        // (she has been asked whether that is the one, and does not know them)
        let who = self.whoever_is_in_it(&t.c.it);
        if c.asks == Asks::Lost && self.does_not_know_them(who, c.by) { return; }
        let no = self.number_on(&t.c.it);
        let shape = if let It::Ware(Ware::Made { shape, .. }) = t.c.it { shape } else { 0 };
        let now = self.clock.t;
        let lot = t.c.docket.lot;
        if let Some(m) = self.works.mills.at_mut(l) {
            m.works.flow.gone(c.tok);
            m.writes(lot, now, if c.asks == Asks::Buys { Step::Sold(c.by, 0.0) } else { Step::Fetched(c.by) });
            if let Some(o) = m.orders.iter_mut().find(|o| o.no == c.order && c.order != 0) {
                if let Some(x) = o.things.iter_mut().find(|x| x.no == no && x.come == Come::Ready) { (x.come, x.when) = (Come::Fetched, now); }
            }
            m.orders.retain(|o| o.no != c.order || c.order == 0 || o.things.iter().any(|x| x.come < Come::Fetched));
        }
        if let Some(w) = self.page_mut(no) { (w.to, w.last.1) = (c.by, c.by); }
        if who != 0 {
            if let Some(d) = self.p_mut(who).droid.as_deref_mut() { (d.owner, d.firm, d.price) = (c.by, None, None); if d.berth.line().is_some() { d.berth = Berth::Free; } }
            self.is_marked(l, who, 0);
            let by = c.by;
            let t = self.p_mut(who).tie_mut(by, now);
            t.known = t.known.max(0.2);
            self.noted(who);
        }
        self.works.mills.handed.push(Handed { no, shape, to: c.by, lot: l });
        // (somebody of the town says something to it, before they have it in their hand or after)
        if c.by > PLAYER && self.live.contains(&c.by) {
            let v: &[&str] = if who != 0 { &SAID_TO_HER } else { &SAID_OF_IT };
            self.works.aloud.push((c.by, who, v[hash(self.seed, &[c.by as i64, no as i64, 0x5A1D7]) as usize % v.len()].to_string(), 0.5));
        }
        // (the half is worth nothing any more; and if something more has been ordered of the same person it says so)
        if c.asks != Asks::Buys { if self.works.mills.at(l).is_none_or(|m| !m.orders.iter().any(|o| o.no == c.order && c.order != 0)) { self.gives_up_the_ticket(c.by, lot); } else { self.is_printed_anew(l, c.order); } }
    }
    fn does_not_know_them(&self, who: Id, by: Id) -> bool {
        who != 0 && self.p(who).wakeful() && self.p(who).tie(by).is_some_and(|t| t.like < -0.3)
    }
    /// Somebody is to be taken out of a thing. It is laid on a tray, and a door opens that has no number: she goes round once more, for nobody but whoever has asked for it.
    fn goes_in_by_the_door_without_a_number(&mut self, l: Place, c: &Call) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        if m.works.flow.get(c.tok).is_none() { return; }
        let d = &mut m.works.flow.tok_mut(c.tok).c.docket;
        (d.errand, d.order) = (Errand::Home, c.order);
    }

    // ------------------------------------------------------------- one hears of it

    /// The half that somebody has in their bag says how things stand: it is printed anew, wherever they are.
    pub(super) fn is_printed_anew(&mut self, l: Place, order: u32) {
        use super::slips::lot_on;
        let Some((by, lot)) = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order && order != 0)).map(|o| (o.by, o.lot)) else { return };
        if by == 0 || lot == 0 { return; }
        let Some(new) = self.ticket_for(l, lot, false) else { return };
        for s in self.p_mut(by).bag.slots.iter_mut().flatten() { if s.id == new.id && lot_on(s) == Some(lot) { s.text = new.text.clone(); } }
    }
    /// It lies there: whoever has ordered it is told. The player by a line, and by whoever is in it, out of the nearest box on a wall; and somebody of the town has it in their head from now on, and goes for it.
    pub(super) fn is_told_that_it_is_ready(&mut self, l: Place, order: u32, kind: &str, door: u16, by: Id) {
        let no = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order)).and_then(|o| o.things.iter().rev().find(|t| t.kind == kind && t.come == Come::Ready)).map_or(0, |t| t.no);
        if by == PLAYER {
            let town = self.land.history.places.get(l.0 as usize).map_or(String::new(), |t| format!(" of {}", t.name));
            self.works.word.push((Tone::Gift, format!("At the scrap works{town} {} lies ready for you, {}.", a(kind), where_that_is(door))));
            self.works.mills.rings.push((l, order, no));
        } else if by != 0 { self.is_to_be_fetched(by, l); }
    }
    pub(super) fn is_told_that_nothing_comes_of_it(&mut self, by: Id, _lot: u32, what: &str) {
        let now = self.clock.t;
        if self.p(by).alive() { self.p_mut(by).note(now, format!("They have written from the works: {what} cannot be made. They have sent back the money. I had cleared a shelf."), 0.6, vec![]); }
    }
    /// Somebody of the town has something lying there, and nothing else on their mind just now.
    pub(super) fn is_to_be_fetched(&mut self, by: Id, l: Place) {
        use crate::life::owners::{Aim, Want};
        let now = self.clock.t;
        if by <= PLAYER || !self.p(by).alive() || self.p(by).town != l.0 || self.works.wants.contains_key(&by) { return; }
        self.works.wants.insert(by, Want { aim: Aim::Call, whom: 0, seat: None, much: 0.9, coins: 0.0, since: now, tried: 0 });
    }

    // ------------------------------------------------------------- the doors, the window, four o'clock

    /// Once in a while: how long something has lain there, and what time it is.
    pub(super) fn keeps_the_doors(&mut self, l: Place, g: &Graph) {
        let Some(s) = named(g, "vault") else { return };
        let (now, hour, day) = (self.clock.t, self.clock.hour(), (self.clock.t / DAY).floor() as i64);
        // ---- what has been put behind a door since; and what has gone round
        self.lies_behind_a_door(l, s);
        let Some(m) = self.works.mills.at(l) else { return };
        let ms = m.works.flow.now;
        // ---- whoever has ordered something, and has not come for it
        if ms % (12 * BEAT) == 0 {
            let v: Vec<(u32, Id, usize, f64, u8, Tok)> = m.orders.iter().filter(|o| o.what == Errand::Made).flat_map(|o| o.things.iter().enumerate().filter(|(_, t)| t.come == Come::Ready).map(|(i, t)| (o.no, o.by, i, now - t.when, t.told, m.works.flow.kept(s).find(|k| k.1.c.docket.order == o.no && k.0 == t.door).map_or(0, |k| k.1.id))).collect::<Vec<_>>()).collect();
            for (order, by, i, age, told, tok) in v {
                if by > PLAYER { self.is_to_be_fetched(by, l); }
                if age > FORTNIGHT { self.nobody_has_come(l, order, i, tok); continue; }
                // (every evening from the tenth day on the box rings once more)
                let evenings = ((age - RED) / DAY).floor() as i64 + 1;
                if age > RED && hour >= 18.0 && (told as i64) < evenings {
                    let mut no = 0;
                    if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.orders.iter_mut().find(|o| o.no == order)).and_then(|o| o.things.get_mut(i)) { t.told = evenings.clamp(0, 200) as u8; no = t.no; }
                    if by == PLAYER { self.works.mills.rings.push((l, order, no)); }
                }
            }
        }
        // ---- and at four a bell goes, the blind comes down, and whatever nobody has bought goes round
        let Some(m) = self.works.mills.at_mut(l) else { return };
        if m.four == 0 { m.four = day - (hour < FOUR) as i64; }
        if hour >= FOUR && m.four < day {
            m.four = day;
            self.it_is_four_o_clock(l, g, s);
        }
        // ---- a trunk that is nobody's, on the ring under the floor, for whoever is to be put together again
        if ms % (6 * BEAT) == 0 { self.finds_what_they_are_put_together_of(l, g); }
    }
    /// A fortnight, and nobody has come. She is told; and she stands in the window until four, like all the others. The half of the ticket is worth nothing any more.
    fn nobody_has_come(&mut self, l: Place, order: u32, i: usize, tok: Tok) {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let mut lot = 0;
        if m.works.flow.get(tok).is_some() { let d = &mut m.works.flow.tok_mut(tok).c.docket; d.order = 0; lot = d.lot; }
        let by = m.orders.iter().find(|o| o.no == order).map_or(0, |o| o.by);
        if let Some(t) = m.orders.iter_mut().find(|o| o.no == order).and_then(|o| o.things.get_mut(i)) { (t.come, t.when) = (Come::Never, now); }
        m.orders.retain(|o| o.no != order || o.things.iter().any(|x| x.come < Come::Fetched));
        let who = self.works.mills.at(l).and_then(|m| m.works.flow.get(tok)).map_or(0, |t| self.whoever_is_in_it(&t.c.it));
        if who != 0 {
            let q = self.p_mut(who);
            q.mood.add("grief", 0.3);
            q.mood.add("fear", 0.2);
            q.note(now, "They have told me that nobody has come for me. They were quite kind about it. I am to stand in the window now, until four.", 0.9, vec![by]);
        }
        if by == PLAYER { self.works.word.push((Tone::Word, format!("A fortnight is over at the scrap works, and nobody has come for what you had ordered.{}", if lot != 0 { " It stands in the window now, until four." } else { "" }))); }
    }
    /// Everything that has not been sold goes back. What there is in it goes into another; and whoever has been made into something three times, or is one too many, goes by the slot, and is over in that second.
    fn it_is_four_o_clock(&mut self, l: Place, g: &Graph, s: St) {
        for (t, _, c) in self.lies_there(l, s) {
            if c.docket.order != 0 || c.docket.errand != Errand::None { continue; }
            let who = self.whoever_is_in_it(&c.it);
            if who == 0 {
                // (there is nobody in it: it goes out by the lorry with the others of its kind, and nobody writes a page about it)
                let Some(m) = self.works.mills.at_mut(l) else { return };
                let c = m.works.flow.gone(t);
                m.tank[super::Bulk::Metal as usize] += c.docket.grams as u64;
                let no = self.number_on(&c.it);
                self.page_is_closed(no);
                continue;
            }
            let times = self.times_made(who).saturating_sub(1);
            if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c.docket.rounds = times as u16; }
        }
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let mut out = m.works.four_o_clock(g);
        // ---- there are only so many who go round
        let round: Vec<(Tok, u16)> = m.works.flow.toks.iter().filter(|t| t.c.docket.some && matches!(t.c.docket.errand, Errand::Home | Errand::Again) && t.c.docket.order == 0).map(|t| (t.id, t.c.docket.rounds)).collect();
        if round.len() > ROUND {
            let mut v = round.clone();
            v.sort_by_key(|x| std::cmp::Reverse((x.1, x.0)));
            for (t, _) in v.into_iter().take(round.len() - ROUND) { if m.works.flow.get(t).is_some_and(|x| matches!(x.at, Where::Kept(..))) { out.push(m.works.flow.gone(t)); } }
        }
        let old = named(g, "furnace").and(g.find("old")).unwrap_or(s);
        for c in out { self.goes_by_the_slot(l, old, c); }
        // (those who go round go with their page shut: they are not that any more)
        for (t, _, c) in self.lies_there(l, s) {
            if c.docket.errand != Errand::Home || c.docket.order != 0 { continue; }
            self.is_nobodys_thing_any_more(l, t);
        }
    }
    /// Down the slot, with whatever they were that week. From that second on there is an end of them in the books.
    fn goes_by_the_slot(&mut self, l: Place, s: St, c: Cargo) {
        let who = self.whoever_is_in_it(&c.it);
        let no = self.number_on(&c.it);
        self.page_is_closed(no);
        if let Some(m) = self.works.mills.at_mut(l) { m.tank[super::Bulk::Metal as usize] += c.docket.grams as u64; }
        if who == 0 { return; }
        if let Some(d) = self.p_mut(who).droid.as_deref_mut() { d.berth = Berth::Free; }
        self.ends(l, s, who, "old");
        // (nobody is quite sure to be gone for whom the world has other plans: they are on the shelf upstairs)
        if self.p(who).alive() { let d = bloom_mill::works::Docket { what: What::Head, ..Default::default() }; self.into_the_store(l, Cargo { docket: d, it: It::Soul(who) }); }
    }
    /// It is on its way back to a table: the thing is iron again, and whoever is in it is somebody on the books of the house. What she was made of goes along until it is taken off her.
    pub(super) fn is_nobodys_thing_any_more(&mut self, l: Place, t: Tok) {
        let Some(c) = self.works.mills.at(l).and_then(|m| m.works.flow.get(t)).map(|t| t.c.clone()) else { return };
        let (who, no) = (self.whoever_is_in_it(&c.it), self.number_on(&c.it));
        // (there is no page about it any more: then it is only a table, and whoever stood there sits at it)
        let Some(w) = self.page(no).cloned() else {
            if who == 0 { return; }
            let table = Table { who, step: 8, times: self.times_made(who), ..Table::default() };
            if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c.it = It::Work(Box::new(table)); }
            self.is_there_now(l, t);
            return;
        };
        // (on another body she keeps that until the usher has asked her to get up)
        let walks = matches!(w.ware().goes, Goes::Walks(_));
        if !walks { self.page_is_closed(no); }
        let table = Table { who, of: 0, parts: w.parts.clone(), step: 8, seed: w.notes, times: self.times_made(who), cloth: w.cloth, ..Table::default() };
        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c.it = It::Work(Box::new(table)); }
        if who != 0 {
            if let Some(d) = self.p_mut(who).droid.as_deref_mut() { (d.owner, d.firm, d.price) = (0, Some(l), None); }
            self.is_there_now(l, t);
        }
    }

    // ------------------------------------------------------------- the window

    /// What stands in the window, with a price on it: until four.
    pub(in crate::life) fn in_the_window(&self, l: Place) -> Vec<(Tok, u16, u32, f32)> {
        let Some(s) = self.works.mills.plans.get(&l).and_then(|g| g.find("pickup")) else { return vec![] };
        self.lies_there(l, s).into_iter().filter(|(_, _, c)| c.docket.order == 0 && c.docket.errand == Errand::None).filter_map(|(t, n, c)| { let no = self.number_on(&c.it); let w = self.page(no)?; Some((t, n, no, (self.fee_for(w.ware().id, w.grade) * WINDOW).round())) }).collect()
    }
    /// Somebody has bought something out of the window. It is paid for; the arm fetches it; and the bell goes under the roof.
    pub(in crate::life) fn buys_out_of_the_window(&mut self, l: Place, by: Id, no: u32) -> Result<f32, String> {
        if self.too_young(by) { return Err(crate::life::wrought::NOT_FOR_YOU.into()); }
        let Some((tok, _, _, coins)) = self.in_the_window(l).into_iter().find(|w| w.2 == no) else { return Err("Somebody else has had it.".into()) };
        if by != PLAYER && self.soul_of(no).is_some() && self.are_about(l) >= SHY { return Err(super::wishes::no::SILENT.into()); }
        if self.p(by).coins < coins { return Err(format!("They want \u{a4}{coins:.2} for it, and you have not got that.")); }
        let now = self.clock.t;
        self.p_mut(by).coins -= coins;
        self.into_the_till(l, coins);
        if let Some(m) = self.works.mills.at_mut(l) {
            // (it is put by for them: nobody else can have it, and four o'clock is nothing to it any more)
            m.works.flow.tok_mut(tok).c.docket.errand = Errand::Owner;
            m.counter.push(Call { by, asks: Asks::Buys, tok, order: 0, since: now });
        }
        let at = self.works.mills.plans.get(&l).and_then(|g| g.find("pickup"));
        if let (Some(s), Some(m)) = (at, self.works.mills.at_mut(l)) { m.works.flow.nudge(s); }
        Ok(coins)
    }
    /// A day at the window, for those who are not in sight. Many of them buy the first thing that somebody has put into their head.
    pub(in crate::life) fn a_day_at_the_window(&mut self, l: Place) {
        if !self.makes_things(l) { return; }
        let day = (self.clock.t / DAY).floor() as i64;
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, day, 0x3127]));
        let folk: Vec<Id> = self.mortals(l.0 as usize).filter(|i| *i > PLAYER && !self.live.contains(i) && { let q = self.p(*i); q.adult(&self.clock) && !q.made() && q.role != Role::Stock && q.coins > 20.0 }).collect();
        if folk.is_empty() { return; }
        for _ in 0..3 + r.below(3) {
            let who = folk[r.below(folk.len())];
            let v: Vec<(u32, f32)> = self.in_the_window(l).into_iter().filter(|w| w.3 <= (self.p(who).coins - 6.0) * 0.4).map(|w| (w.2, w.3)).collect();
            if v.is_empty() { continue; }
            let (no, _) = v[r.below(v.len())];
            let _ = self.buys_out_of_the_window(l, who, no);
        }
    }

    // ------------------------------------------------------------- somebody is taken out of it

    /// Of whoever is to be somebody on a body again: her head is on the river, or in a cup beside it; and a trunk that is nobody's is called off the ring for her.
    fn finds_what_they_are_put_together_of(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at(l) else { return };
        for o in m.orders.clone().into_iter().filter(|o| o.what == Errand::Rebuild) {
            let Some(m) = self.works.mills.at_mut(l) else { return };
            let who = m.page(o.lot).map_or(0, |p| p.who);
            let Some(head) = m.token_of(who).filter(|t| m.works.docket(*t).is_some_and(|d| d.what == What::Head)) else { continue };
            let d = &mut m.works.flow.tok_mut(head).c.docket;
            if d.errand != Errand::Rebuild { (d.errand, d.order, d.how) = (Errand::Rebuild, o.no, String::new()); }
            if m.works.flow.toks.iter().any(|t| t.c.docket.order == o.no && t.c.docket.what == What::Trunk) { continue; }
            let hangs = |t: &bloom_mill::flow::Token<Cargo>| t.c.docket.what == What::Trunk && t.c.docket.framed && !t.c.docket.some && !t.c.docket.big() && t.c.docket.errand == Errand::None && t.to.is_none() && matches!(t.at, Where::On(w) if g.ways[w as usize].id.starts_with("ring7"));
            let Some(t) = m.works.flow.toks.iter().filter(|t| hangs(t)).max_by_key(|t| (t.c.docket.grade, std::cmp::Reverse(t.id))).map(|t| t.id) else { continue };
            let d = &mut m.works.flow.tok_mut(t).c.docket;
            (d.errand, d.order) = (Errand::Rebuild, o.no);
        }
    }
    /// What the lamps over the doors show, how many are about who can speak, and what time it is: for the machine (`station::Now::show`).
    pub fn shows_at_pickup(&self, l: Place) -> [u32; 4] {
        let Some(m) = self.works.mills.at(l) else { return [0; 4] };
        let Some(s) = self.works.mills.plans.get(&l).and_then(|g| g.find("pickup")) else { return [0; 4] };
        let now = self.clock.t;
        let [mut amber, mut green, mut red] = [0u32; 3];
        for (n, t) in m.works.flow.kept(s).filter(|(n, t)| DOORS.contains(n) && t.c.docket.what == What::Ware) {
            let since = m.orders.iter().find(|o| o.no == t.c.docket.order && o.no != 0).and_then(|o| o.things.iter().find(|x| x.door == n && x.come == Come::Ready)).map(|x| x.when);
            match since { Some(w) if now - w > RED => red |= 1 << n, _ => green |= 1 << n }
        }
        // (as many amber ones as there are things on their way that will want a door)
        let coming = m.orders.iter().filter(|o| o.what == Errand::Made).flat_map(|o| &o.things).filter(|t| (Come::Begun..Come::Ready).contains(&t.come)).count();
        for n in (0..24u32).filter(|n| (green | red) >> n & 1 == 0).take(coming) { amber |= 1 << n; }
        [amber, green, red, self.are_about(l).min(999) as u32 | ((self.clock.hour() * 60.0) as u32) << 16]
    }
}
/// Where in the hall that is: "behind door seven", "on the second stand".
pub fn where_that_is(n: u16) -> String {
    use super::talk::times;
    match n {
        n if DOORS.contains(&n) => format!("behind door {}", times(n as u32 + 1)),
        n if STANDS.contains(&n) => format!("on the {} stand in the window", ["first", "second", "third"][(n - STANDS.start) as usize % 3]),
        n if SHELVES.contains(&n) => "on a shelf in the window".into(),
        n if BEHIND.contains(&n) => "behind the wall, for want of a door".into(),
        _ => "at Pickup".into(),
    }
}

impl Stage {
    /// What the player has ordered in that works, thing by thing, and how far each has got.
    pub fn orders_there_of_yours(&self, l: Place) -> Vec<Ordered> {
        let Some(m) = self.soc.works.mills.at(l) else { return vec![] };
        let (now, g) = (self.soc.clock.t, self.soc.works.mills.plans.get(&l));
        m.orders.iter().filter(|o| o.what == Errand::Made && o.by == PLAYER).flat_map(|o| {
            let name = m.page(o.lot).filter(|_| o.lot != 0).map_or(String::new(), |t| t.name.clone());
            let on = m.works.flow.toks.iter().find(|t| t.c.docket.order == o.no && t.c.docket.what != What::Ware).map(|t| t.id);
            let soon = on.zip(g).map_or(vec![], |(t, g)| m.works.ready_in(g, t));
            o.things.iter().map(|t| Ordered {
                order: o.no, lot: o.lot, name: name.clone(), kind: t.kind.clone(), come: t.come, door: t.door, no: t.no, fee: t.fee,
                minutes: soon.iter().find(|s| s.0 == t.kind).map_or(0.0, |s| s.1 as f32 / 60_000.0), days: ((now - t.when) / DAY).max(0.0) as f32,
            }).collect::<Vec<_>>()
        }).collect()
    }
    /// The wall of little doors, and the window.
    pub fn doors_there(&self, l: Place) -> Vec<Door> {
        let soc = &self.soc;
        let (Some(m), Some(s)) = (soc.works.mills.at(l), soc.works.mills.plans.get(&l).and_then(|g| g.find("pickup"))) else { return vec![] };
        let show = soc.shows_at_pickup(l);
        let mut v: Vec<Door> = soc.lies_there(l, s).into_iter().map(|(tok, n, c)| {
            let no = soc.number_on(&c.it);
            let o = m.orders.iter().find(|o| o.no == c.docket.order && o.no != 0);
            let lamp = if o.is_none() { 4 } else if DOORS.contains(&n) && show[2] >> n & 1 == 1 { 3 } else { 2 };
            Door { n, tok, kind: c.docket.how.clone(), no, who: soc.whoever_is_in_it(&c.it), lamp, coins: soc.page(no).filter(|_| o.is_none()).map_or(0.0, |w| (soc.fee_for(w.ware().id, w.grade) * WINDOW).round()), yours: o.is_some_and(|o| o.by == PLAYER) }
        }).collect();
        for n in DOORS { if show[0] >> n & 1 == 1 { v.push(Door { n, tok: 0, kind: String::new(), no: 0, who: 0, lamp: 1, coins: 0.0, yours: false }); } }
        v.sort_by_key(|d| d.n);
        v
    }
    /// One hands over one's half: under which order. What is said; or why nothing comes of it.
    pub fn fetches_there(&mut self, l: Place, order: u32) -> Result<String, String> {
        self.asks_at_the_doors(l, order, false)
    }
    /// One only wants to look.
    pub fn looks_there(&mut self, l: Place, order: u32) -> Result<String, String> {
        self.asks_at_the_doors(l, order, true)
    }
    fn asks_at_the_doors(&mut self, l: Place, order: u32, look: bool) -> Result<String, String> {
        use super::slips::lot_on;
        if !self.creative && !self.soc.is_in(PLAYER, l) { return Err("One would have to go there.".into()); }
        let Some(g) = self.soc.plan_at(l) else { return Err("There is no works here.".into()) };
        let Some(s) = g.find("pickup") else { return Err("There are no little doors here.".into()) };
        let now = self.soc.clock.t;
        let half = |lot: u32| self.soc.p(PLAYER).bag.iter().any(|x| lot_on(x) == Some(lot));
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        let Some(o) = m.orders.iter().find(|o| o.no == order && o.what == Errand::Made && o.by == PLAYER) else { return Err("It stands in the window, or somebody has it. That half is worth nothing any more.".into()) };
        let Some(t) = o.things.iter().find(|t| t.come == Come::Ready) else {
            // (nothing is promised of it that is not so)
            let on = m.works.flow.toks.iter().find(|t| t.c.docket.order == order).map(|t| t.id);
            let ms = on.map_or(0, |t| m.works.ready_in(&g, t).first().map_or(0, |x| x.1));
            return Err(if ms > 0 { format!("It is not here yet. In {}, or so.", super::slips::secs(ms as f32 / 1000.0)) } else { "It is not here yet.".into() });
        };
        let Some(tok) = m.works.flow.kept(s).find(|k| k.1.c.docket.order == order && k.0 == t.door).map(|k| k.1.id) else { return Err("It is not behind its door.".into()) };
        if m.counter.iter().any(|c| c.by == PLAYER) || m.task(s).is_some_and(|t| t.call.as_ref().is_some_and(|c| c.by == PLAYER)) { return Err("One thing after the other. The arm has only the one hand.".into()); }
        // ---- without one's half it costs five coins, and whoever is in it is asked
        let has = o.lot == 0 || half(o.lot);
        if !has && !look && !self.creative {
            if self.soc.p(PLAYER).coins < NO_HALF { return Err(format!("Without your half it is \u{a4}{NO_HALF:.2}, and you have not got that.")); }
            self.soc.p_mut(PLAYER).coins -= NO_HALF;
            self.soc.into_the_till(l, NO_HALF);
        }
        let asks = if look { Asks::Look } else if has || self.creative { Asks::Fetch } else { Asks::Lost };
        if let Some(m) = self.soc.works.mills.at_mut(l) {
            m.counter.push(Call { by: PLAYER, asks, tok, order, since: now });
            m.works.flow.nudge(s);
        }
        Ok(match asks { Asks::Look => "The door is opened for you, and shut again.".into(), Asks::Lost => "You have not got your half. It is held up, and asked whether you are the one.".into(), _ => "You lay your half on the counter.".to_string() })
    }
    /// One of the halves in one's bag is laid on the counter, whichever that is: one that fits; one that is worth nothing any more, because nobody has come for a fortnight; or half of something else.
    pub fn lays_a_half_down(&mut self, l: Place, lot: u32) -> Result<String, String> {
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        if let Some(o) = m.orders.iter().find(|o| o.what == Errand::Made && o.by == PLAYER && o.lot == lot && lot != 0).map(|o| o.no) { return self.fetches_there(l, o); }
        if !self.creative && !self.soc.is_in(PLAYER, l) { return Err("One would have to go there.".into()); }
        let Some(s) = self.soc.plan_at(l).and_then(|g| g.find("pickup")) else { return Err("There are no little doors here.".into()) };
        if m.counter.iter().any(|c| c.by == PLAYER) || m.task(s).is_some_and(|t| t.call.as_ref().is_some_and(|c| c.by == PLAYER)) { return Err("One thing after the other. The arm has only the one hand.".into()); }
        let been = m.page(lot).is_some_and(|t| t.by == PLAYER && t.steps.iter().any(|s| matches!(s.1, Step::Ready(..))) && !t.steps.iter().any(|s| matches!(s.1, Step::Fetched(_))));
        let still = been && m.works.flow.kept(s).any(|(_, t)| t.c.docket.lot == lot && t.c.docket.what == What::Ware && t.c.docket.errand == Errand::None);
        let now = self.soc.clock.t;
        if let Some(m) = self.soc.works.mills.at_mut(l) {
            m.counter.push(Call { by: PLAYER, asks: if been { Asks::Late } else { Asks::Wrong }, tok: 0, order: 0, since: now });
            m.works.flow.nudge(s);
        }
        Ok(match (been, still) {
            (true, true) => "You are late. It is not behind its door any more: it stands in the window, until four, for whoever would like to have it.".into(),
            (true, false) => "You are late. It is not behind its door any more, and it is not in the window either.".into(),
            _ => "The arm lays it to one half after the other, and gives it back. That is half of something else.".into(),
        })
    }
    /// Somebody is to be taken out of what they are: it lies in one's bag, or stands beside one. It is paid for, and laid on a tray. In half a day she stands there again, on a plain body.
    pub fn has_them_taken_out(&mut self, l: Place, no: u32) -> Result<Left, String> {
        if !self.creative && !self.soc.is_in(PLAYER, l) { return Err("One would have to go there.".into()); }
        if !self.soc.makes_things(l) { return Err("They cannot do that here.".into()); }
        let Some(g) = self.soc.plan_at(l) else { return Err("There is no works here.".into()) };
        let Some(s) = g.find("pickup") else { return Err("There are no little doors here.".into()) };
        let Some(w) = self.soc.page(no).cloned() else { return Err("There is no number on that.".into()) };
        let Some(who) = self.soc.soul_of(no) else { return Err("There is nobody in that. You need not whisper.".into()) };
        if self.soc.p(PLAYER).coins < OUT_OF_IT { return Err(format!("That is \u{a4}{OUT_OF_IT:.2}, and you have not got that.")); }
        let mine = |x: &Stack| x.no() == no;
        let had: Option<Stack> = { let b = &mut self.soc.p_mut(PLAYER).bag; b.slots.iter_mut().find(|x| x.as_ref().is_some_and(mine)).and_then(|x| x.take()) };
        let walks = matches!(w.ware().goes, Goes::Walks(_));
        if had.is_none() && !(walks && self.near_enough(PLAYER, who).is_ok()) { return Err("It would have to lie on the counter.".into()); }
        let now = self.soc.clock.t;
        self.soc.p_mut(PLAYER).coins -= OUT_OF_IT;
        self.soc.into_the_till(l, OUT_OF_IT);
        let lot = self.soc.opens_a_page(l, who, PLAYER, "is to be somebody again", 0.0);
        let order = self.soc.orders_there(l, super::Order { what: Errand::Rebuild, lot, by: PLAYER, paid: OUT_OF_IT, ..super::Order::default() });
        self.soc.page_is_closed(no);
        self.soc.comes_out_of_it(who);
        if let Some(d) = self.soc.p_mut(who).droid.as_deref_mut() { if let Some(h) = w.head { d.head = crate::droid::Limb { soul: who, ..h }; } (d.owner, d.firm) = (PLAYER, Some(l)); }
        let mut d = bloom_mill::works::Docket { lot, letter: Letter::M, order, how: w.ware().id.into(), errand: Errand::Home, ..Default::default() };
        let it = It::Work(Box::new(Table { who, parts: w.parts.clone(), step: 8, seed: w.notes, times: self.soc.times_made(who), cloth: w.cloth, ..Table::default() }));
        self.soc.reads_the_scales(&it, &mut d);
        (d.what, d.some, d.grams) = (What::Ware, true, 5_000);
        if let Some(m) = self.soc.works.mills.at_mut(l) {
            (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
            let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it });
            let n = BEHIND.into_iter().find(|n| !m.works.flow.kept(s).any(|k| k.0 == *n));
            m.works.keep(s, t, n);
            m.counter.push(Call { by: PLAYER, asks: Asks::Back, tok: t, order, since: now });
            m.works.flow.nudge(s);
            self.soc.is_there_now(l, t);
        }
        let name = self.soc.p(who).given.clone();
        Ok(Left { coins: -OUT_OF_IT, lot, words: format!("{name} is laid on a tray, and a door opens that has no number. {} will be somebody again by tonight.", capital(pronouns(self.soc.p(who))[0])), new: 0 })
    }

    /// Every step: what has been handed over is put into somebody's hands, and whoever has something lying there is rung up by whoever is in it.
    pub(in crate::life) fn hands_out_what_is_theirs(&mut self) {
        for h in std::mem::take(&mut self.soc.works.mills.handed) { self.is_theirs_now(&h); }
        for (l, order, no) in std::mem::take(&mut self.soc.works.mills.rings) { self.it_rings_for_you(l, order, no); }
        self.it_is_not_quiet_there();
    }
    /// Behind the doors with a green lamp somebody hums. Whoever is meant hears one's step, and says the number before one has said it; and by night they talk to one another through the doors.
    fn it_is_not_quiet_there(&mut self) {
        let Some(l) = self.soc.works.mills.watched.filter(|l| self.soc.makes_things(*l)) else { return };
        let Some(s) = self.soc.works.mills.plans.get(&l).and_then(|g| g.find("pickup")) else { return };
        let (Some(room), Some(house)) = (self.soc.room_of(l, s), self.soc.works.mills.at(l).map(|m| bloom_mill::plan::look(m.house))) else { return };
        let spec = station::Spec { house, ..station::Spec::default() };
        let door = |n: u16| room.transform_point3(station::pickup::door(&spec, n as usize));
        let (now, far) = (self.time, door(14).distance(self.you.pos));
        if far > 20.0 { self.soc.works.mills.behind = Behind::default(); return; }
        let v: Vec<(u16, u32, Id, u32)> = self.soc.lies_there(l, s).into_iter().filter(|x| DOORS.contains(&x.1)).map(|(_, n, c)| (n, self.soc.number_on(&c.it), self.soc.whoever_is_in_it(&c.it), c.docket.order)).filter(|x| x.2 != 0 && self.soc.p(x.2).wakeful()).collect();
        let mut b = std::mem::take(&mut self.soc.works.mills.behind);
        if let Some((no, n, since, k)) = b.hums {
            match self.soc.eight_notes(no).filter(|_| k < 8).map(|e| e[k as usize].0) {
                Some(beat) => if now >= since + beat * HUMMED { self.one_of_her_notes(no, door(n), 0.22); b.hums = Some((no, n, since, k + 1)); },
                None => b.hums = None,
            }
        }
        // ---- whoever is meant (and once more, if one has been out in the street in between)
        if far > 9.0 { b.meant = false; }
        let mine = if far < 5.0 && !b.meant { v.iter().find(|x| x.3 != 0 && self.soc.works.mills.at(l).is_some_and(|m| m.orders.iter().any(|o| o.no == x.3 && o.by == PLAYER))).copied() } else { None };
        let mut r = Rng::new(hash(self.soc.seed, &[l.0 as i64, l.1 as i64, (now * 10.0) as i64, 0xB3E1D]));
        if let Some((n, _, who, _)) = mine {
            (b.meant, b.hums, b.next) = (true, None, now + 14.0);
            let number = super::talk::times(n as u32 + 1);
            let text = match r.below(4) { 0 => format!("{}.", capital(&number)), 1 => format!("That is your step. I am {}, if anybody asks you.", number), 2 => format!("{}. You need not say it. I have said it.", capital(&number)), _ => format!("It is you. Behind {number}. I have not moved.") };
            self.events.push(Event::Call { whose: who, at: door(n), text, loud: 0.5 });
        } else if now > b.next && b.hums.is_none() && !v.is_empty() {
            let (n, no, who, _) = v[r.below(v.len())];
            let other = v.iter().map(|x| x.0).find(|x| *x != n);
            b.next = now + r.range(11.0, 26.0);
            if self.soc.clock.is_night() && r.chance(0.6) {
                let text = match other { Some(o) if r.chance(0.3) => format!("Are you awake, {}?", super::talk::times(o as u32 + 1)), _ => THROUGH_THE_DOORS[r.below(THROUGH_THE_DOORS.len())].to_string() };
                self.events.push(Event::Call { whose: who, at: door(n), text, loud: 0.35 });
            } else { b.hums = Some((no, n, now, 0)); }
        }
        self.soc.works.mills.behind = b;
    }
    /// It is theirs, and they have it: through the one door there is for that (`wrought::given`). What is carried goes into the bag; whoever goes about on a body stands there, and comes along; what has wheels leans by the door.
    fn is_theirs_now(&mut self, h: &Handed) {
        let Some(w) = self.soc.page(h.no).cloned() else { return };
        if h.to != PLAYER { return self.is_fetched_by_one_of_the_town(h, &w); }
        let ahead = Vec3::new(self.you.look.x, 0.0, self.you.look.z).normalize_or(Vec3::NEG_Z);
        let side = Vec3::new(-ahead.z, 0.0, ahead.x);
        let at = if matches!(w.ware().goes, Goes::Rolls(_)) { Vec3::from(self.soc.entry(h.lot)) } else { self.you.pos + ahead * 1.1 };
        let got = self.is_given(h.no, h.shape, PLAYER, at, yaw_of(side));
        self.events.push(Event::Sound { name: "coin", at: self.you.pos + Vec3::Y, loud: 0.4 });
        let name = if w.who != 0 { format!(": {}", self.soc.p(w.who).given) } else { String::new() };
        let how = match got {
            Ok(Given::Bag) => "", Ok(Given::Ground) => " It lies before the counter: there is no room for it in your bag.", Ok(Given::Beside) => " They are coming along.", Ok(Given::Leans) => " It leans by the door.",
            Err(e) => return self.toast(Tone::Word, e.to_string()),
        };
        self.toast(Tone::Gift, format!("{}{name}.{how}", capital(&a(&w.kind))));
    }
    /// The same for the people of the town. They speak of it for a week, and use it from that evening on; and what frightens them they hang in the shed, and there it gets no word for months.
    fn is_fetched_by_one_of_the_town(&mut self, h: &Handed, w: &crate::life::wrought::Wrought) {
        let (who, to, now, what) = (w.who, h.to, self.soc.clock.t, a(&w.kind));
        let shed = who != 0 && !matches!(w.ware().goes, Goes::Walks(_) | Goes::Rolls(_)) && crate::life::clockwork::regard(&self.soc, to, Some(who)).1 > 0.62;
        let text = if shed { format!("I have {what} now. It is in the shed. It said good evening to me, and I shut the door.") } else if who != 0 { format!("I have {what} now, and it is {}. We talked a little on the way home.", self.soc.p(who).given) } else { format!("I have {what} now. There is nobody in it. One forgets that.") };
        self.soc.p_mut(to).note(now, text, 0.7, if who != 0 { vec![who] } else { vec![] });
        match self.soc.p(to).home.map(|h| (h.town, h.lot)).filter(|_| shed) {
            Some(home) => for s in self.soc.goods_of(h.no, h.shape) { self.soc.shelve(home, s); },
            None => { let _ = self.soc.is_fetched_home(h.no, h.shape, to); self.soc.a_word_for(h.no); }
        }
        if matches!(w.ware().goes, Goes::Walks(_)) && who != 0 { let home = self.soc.p(to).home; self.soc.p_mut(who).home = home; }
    }
    /// After six days, or three if there is no patience in them, whoever is in something asks whoever has it to have them taken out of it: once. If nothing comes of it they do not ask again.
    pub(in crate::life) fn asks_to_be_taken_out(&mut self, no: u32, by: Id) -> Option<String> {
        let w = self.soc.page(no).filter(|w| !w.begged && w.who != 0 && by != 0 && w.last.1 == by)?;
        let (who, since) = (w.who, self.soc.clock.t - w.made);
        let q = self.soc.p(who);
        let hasty = q.has_tag("hot-tempered") || q.nature().temper.self_control < -0.2;
        if since < if hasty { 3.0 } else { 6.0 } * DAY || !q.wakeful() { return None; }
        self.soc.page_mut(no)?.begged = true;
        // (where there is no such counter in the world nobody can have heard of it)
        self.soc.works.mills.plans.iter().find(|(_, g)| g.find("pickup").is_some())?;
        let v = ["I have thought about it for some days now. Would you have me taken out of it? They do that where the little doors are. It is twenty coins. I shall only ask the once.",
            "There is something that I should like to ask, and you may say no. They can take one out of it again, where you fetched me. I should be on a plain body, and I should not mind that. That is all. I have asked.",
            "I am told that it can be undone. It costs twenty. I would not say so if I had not thought it over."];
        Some(v[hash(self.soc.seed, &[no as i64, who as i64, 0xA5C]) as usize % v.len()].into())
    }
    /// The nearest box on a wall rings, and it is whoever is in it. (Where there is nobody in it the Librarian has rung, and there is only the line about it.)
    fn it_rings_for_you(&mut self, l: Place, order: u32, no: u32) {
        let Some(who) = self.soc.soul_of(no).filter(|w| self.soc.p(*w).wakeful()) else { return };
        if self.soc.p(PLAYER).town != l.0 { return; }
        let door = self.soc.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order)).and_then(|o| o.things.iter().find(|t| t.no == no)).map_or(0, |t| t.door);
        let mut r = Rng::new(hash(self.soc.seed, &[who as i64, no as i64, (self.soc.clock.t / DAY) as i64, 0x4196]));
        let text = match r.below(3) {
            0 => format!("They say that you can come now. It is {}. I can hear the street.", where_that_is(door)),
            1 => format!("It is me. I am to say that it is finished, and that I am {}.", where_that_is(door)),
            _ => "They have let me have the wire. You can come for me. They are open until late.".to_string(),
        };
        let you = self.you.eye;
        // (whatever hangs on a wall there and can speak; and if there is none, out of the next one that one would have come by)
        self.events.push(Event::Call { whose: who, at: you + Vec3::new(1.6, 0.3, -2.2), text, loud: 0.6 });
    }
}
