//! What one has to say to an android one has: come along, stay there, go home, see to things here; what it is called, what
//! goes into its cell, and what becomes of its papers. And what it has to say for itself, if somebody opens the page about it.
//!
//! None of this is a lever. The governor says yes before anybody has thought about it, and what has been thought about it
//! since may say no, where the governor is worn, or where whoever is asking has given it reason (`heeds`). One that belongs to
//! somebody else is theirs to send about; one that is nobody's can only be asked, and that is what talking is for.
//!
//! Which piece of furniture opens which of the pages is here as well (`opens`): a works has machines that find whatever parts
//! one has brought, a showroom has people standing in it, and a yard has what is left.

use super::bay::{Bench, ROUGH};
use super::hands::{Then, Verb};
use super::item::{Stack, CELL, SPENT_CELL};
use super::live::React;
use super::mind::Goal;
use super::person::{Deed, Id, Intent, Role, PLAYER};
use super::sayso::Rank;
use super::society::Society;
use super::stage::{Event, Stage};
use super::works::Bill;
use crate::civ::arch::{Cat, ARCHES};
use crate::civ::own::machina;
use crate::civ::town::SpotKind;
use crate::droid::{names, Berth, Change, Class, Droid, Go, Limb, Lump, Seat, GRADES};
use crate::rng::{hash, Rng};
use crate::time::HOUR;
use crate::world::props::{p, Prop};
use glam::Vec3;

type Place = (u16, u16);

/// How far off one can be and still lay a hand on somebody, metres.
pub const REACH: f32 = 4.6;
/// And how far a voice carries, for whoever is told something.
const VOICE: f32 = 45.0;
/// What a power cell out of somebody's bag is worth to one of them.
const CELL_GIVES: f32 = 0.34;
/// How whole somebody has to be for a house to put them in its window.
const FOR_A_WINDOW: f32 = 0.45;

/// What one can tell one of them to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bid {
    /// come along
    Follow,
    /// stay where it is until it is told something else
    Wait,
    /// go back to where it lives, and to whatever it does there
    Home,
    /// make itself useful in the house one is standing in
    Work,
}
impl Bid {
    pub const ALL: [Bid; 4] = [Bid::Follow, Bid::Wait, Bid::Home, Bid::Work];
    pub fn name(self) -> &'static str {
        ["follow", "wait", "home", "work"][self as usize]
    }
    pub fn by_name(n: &str) -> Option<Bid> {
        Bid::ALL.into_iter().find(|b| b.name() == n)
    }
}

/// How it bears what has been made of it, in a few words: `Droid::dread`.
pub fn bears(dread: f32) -> &'static str {
    match dread {
        d if d < 0.10 => "at peace with it",
        d if d < 0.25 => "used to it",
        d if d < 0.45 => "not used to it",
        d if d < 0.70 => "afraid of it",
        _ => "cannot bear it",
    }
}
/// How tightly the governor has it: `Droid::govern`.
pub fn governed(v: f32) -> &'static str {
    match v {
        v if v < 0.15 => "does as it likes",
        v if v < 0.40 => "does as it likes, mostly",
        v if v < 0.65 => "does as it is told, mostly",
        v if v < 0.88 => "does as it is told",
        _ => "could not do anything else",
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

impl Stage {
    fn its_body(&self, id: Id) -> Result<&Droid, String> {
        if (id as usize) < self.soc.people.len() && self.soc.p(id).alive() { self.soc.p(id).droid.as_deref().ok_or_else(|| "One cannot do that with somebody who was born.".to_string()) } else { Err("There is nobody left in it.".into()) }
    }
    /// Near enough to lay a hand on? Whoever one is carrying is always that.
    pub fn near_enough(&self, by: Id, id: Id) -> Result<(), String> {
        let d = self.its_body(id)?;
        if by == id || d.berth.bearer() == Some(by) {
            return Ok(());
        }
        // (whoever is in sight is where one sees them, and not where the books have them)
        let far = (self.stands_at(id) - self.stands_at(by)).length();
        // (three metres of loader can be got hold of from further off than a head can)
        if far <= REACH + 0.4 * self.get(id).map_or(1.0, |a| a.tall) { Ok(()) } else { Err(format!("{} is too far off for that.", self.soc.p(id).given)) }
    }

    // ------------------------------------------------------------- whose word counts

    /// Does it do as it is told, by that one? If not, why not, in a whole sentence.
    pub fn heeds(&self, by: Id, id: Id) -> Result<(), String> {
        self.hears(by, id)?;
        if self.minds(by, id) < 0.10 { Err(format!("{} has heard you, and stays where it is.", self.soc.p(id).given)) } else { Ok(()) }
    }
    /// Is there anybody in who could be told anything, and is it for that one to say?
    pub(super) fn hears(&self, by: Id, id: Id) -> Result<(), String> {
        let d = self.its_body(id)?;
        let q = self.soc.p(id);
        let name = &q.given;
        if !d.on {
            return Err(format!("There is nobody in to tell. {name} is switched off."));
        }
        if d.boot > 0.0 {
            return Err(format!("{name} is only just coming round."));
        }
        if d.price.is_some() {
            return Err(format!("There is a ticket on {name}. One pays first."));
        }
        if q.follows != by && !self.soc.has_the_say(by, id) {
            return Err(if d.owner != 0 {
                format!("{name} belongs to {}, and does what is said there. You can always ask.", self.soc.p(d.owner).name())
            } else if d.firm.is_some() {
                format!("{name} belongs to the house, and does what is said there. You can always ask.")
            } else {
                format!("{name} is nobody's. One can only ask.")
            });
        }
        Ok(())
    }
    /// Too far off to be told anything? The player can look at theirs from anywhere, and would otherwise be heard there. (Nobody else says anything to
    /// one that is not before them.)
    pub(super) fn out_of_earshot(&self, by: Id, id: Id) -> bool {
        by == PLAYER && (self.get(id).is_none() || (self.stands_at(id) - self.stands_at(by)).length() > VOICE)
    }
    /// How much there is in it that does as that one says: the governor, which goes by whose word it is (`sayso::Rank`), and what it has come to think
    /// of them itself.
    pub(super) fn minds(&self, by: Id, id: Id) -> f32 {
        self.soc.does_as_told(by, id)
    }

    /// Could it be told that, just now? `bid` asks the same before it does anything; and so a key that is dark can say why.
    pub fn would_bid(&self, by: Id, id: Id, b: Bid) -> Result<(), String> {
        self.heeds(by, id)?;
        self.could_bid(by, id, b)
    }
    /// The same, leaving out whether it would: is there anything to do that with, and is it for that one to say where it goes?
    pub(super) fn could_bid(&self, by: Id, id: Id, b: Bid) -> Result<(), String> {
        let (q, d) = (self.soc.p(id), self.its_body(id)?);
        if d.berth != Berth::Free {
            return Err(format!("{} goes where it is carried.", q.given));
        }
        if let Some(c) = self.soc.with_the_watch(id) {
            // (it would come, if it were for it to say: `custody`)
            return Err(format!("{} is with the watch, at {}. Nobody there opens a door because somebody says so.", q.given, self.soc.house_of(c.lot)));
        }
        if self.out_of_earshot(by, id) {
            return Err(format!("{} is too far off to hear that.", q.given));
        }
        if matches!(b, Bid::Follow | Bid::Home) && d.go() == Go::Not {
            return Err(format!("{} has nothing to go on. It would have to be carried.", q.given));
        }
        let rank = self.soc.rank_with(by, id);
        match b {
            Bid::Home if q.home.is_none() => Err(format!("{} has nowhere that it could go home to.", q.given)),
            Bid::Work if rank < Rank::Papers => Err("One sends somebody to work whom one has the papers for.".into()),
            // (whoever stands at the same counter may tell it to see to the cups. Where it goes is for whoever has it to say)
            Bid::Follow | Bid::Wait | Bid::Home if rank < Rank::House && q.follows != by => Err(format!("{} does what there is to do there, for whoever says so. Where it goes is for whoever has the papers to say.", q.given)),
            Bid::Work => self.work_here(by, id).map(|_| ()),
            _ => Ok(()),
        }
    }

    /// What there would be for it to do where that one is standing, and in whose house: at a bench of their own, about their own
    /// house, or anywhere there is a bench nobody sits at.
    fn work_here(&self, by: Id, id: Id) -> Result<(Option<u32>, Place, Role), String> {
        let at = self.stands_at(by);
        let c = (at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32);
        if by == PLAYER {
            if let Some((room, _, role)) = self.soc.want_hand().filter(|w| self.soc.premises.iter().any(|q| q.id == w.0 && q.holds(c))) {
                return Ok((Some(room), (0, 0), role));
            }
        }
        let none = || Err("Nobody here has any use for one. Have it work where you live, or in a house that has a bench to spare.".to_string());
        let Some(l) = self.soc.land.lot_at(c.0, c.2) else { return none() };
        let me = self.soc.p(by);
        let mine = me.home.is_some_and(|h| (h.town, h.lot) == l) || self.soc.lots.get(&l).is_some_and(|f| f.owner == by);
        let (lot, a) = (&self.soc.land.towns[l.0 as usize].lots[l.1 as usize], self.soc.arch(l));
        let taken = |i: u16| self.soc.owner(l, i) != 0;
        let free: Vec<Role> = lot.spots.iter().enumerate().filter_map(|(i, s)| match s.what { SpotKind::Bench(b) if !taken(i as u16) || mine => Some(super::folk::role_at(b, a)), _ => None }).filter(|r| *r != Role::None).collect();
        // what it was made for, before what is only there to be done
        let jobs = self.its_body(id)?.model().jobs;
        if let Some(r) = jobs.iter().find(|j| free.contains(j)) {
            return Ok((None, l, *r));
        }
        if mine && ARCHES[a as usize].cat == Cat::Home {
            return Ok((None, l, Role::Servant));
        }
        if mine {
            return Ok((None, l, free.first().copied().unwrap_or(Role::Caretaker)));
        }
        none()
    }

    /// It is told so, and does it.
    pub fn bid(&mut self, by: Id, id: Id, b: Bid) -> Result<(), String> {
        self.would_bid(by, id, b)?;
        match b {
            Bid::Follow | Bid::Wait => {
                self.soc.p_mut(id).follows = by;
                if let Some(a) = self.get_mut(id) {
                    a.halt();
                    a.react = if b == Bid::Follow { React::Follow { who: by } } else { React::Held { by } };
                }
            }
            Bid::Home => {
                let home = self.soc.p(id).home.map(|h| (h.town, h.lot));
                let q = self.soc.p_mut(id);
                q.follows = 0;
                q.plan.insert(0, Intent { goal: Goal::Rest, lot: home, who: 0, hour: -1.0, why: "it has been sent home".into(), task: 0, at: None, from: 0.0 });
                if let Some(a) = self.get_mut(id) {
                    a.halt();
                    a.react = React::None;
                }
                self.set_out(id);
            }
            Bid::Work => {
                let (room, l, role) = self.work_here(by, id)?;
                self.soc.p_mut(id).follows = 0;
                match room {
                    Some(_) => { self.soc.take_hand(id); }
                    None => self.soc.post_android(id, l, role),
                }
                if let Some(a) = self.get_mut(id) {
                    a.halt();
                    a.react = React::None;
                }
                self.refit(id);
                self.set_out(id);
            }
        }
        Ok(())
    }

    /// Whoever is being looked over stands still for it, and looks back; and when that is done goes on with what it was at, or
    /// with what it has been told meanwhile. Nobody who is running or fighting stops to be looked at.
    pub fn attend_to(&mut self, by: Id, id: Id, on: bool) {
        let follows = self.soc.p(id).follows == by;
        let near = self.near_enough(by, id).is_ok();
        let Some(a) = self.get_mut(id) else { return };
        if a.put || a.react.urgent() {
            return;
        }
        if on {
            if near && matches!(a.react, React::None | React::Follow { .. } | React::Startle { .. } | React::Gawk { .. }) {
                a.halt();
                a.chat = None;
                a.react = React::Held { by };
            }
        } else if a.react == (React::Held { by }) {
            a.react = if follows { React::Follow { who: by } } else { React::None };
        }
    }

    // ------------------------------------------------------------- what is done for it, and to it

    /// A power cell goes in at the back, and an empty one comes out.
    pub fn put_cell(&mut self, by: Id, id: Id) -> Result<(), String> {
        let d = self.its_body(id)?;
        let (charge, dark, name) = (d.charge, !d.on && d.charge <= 0.0, self.soc.p(id).given.clone());
        if charge > 0.97 {
            return Err(format!("{name} is as full as it goes."));
        }
        if self.soc.p_mut(by).bag.take(CELL, 1) == 0 {
            return Err("It takes a power cell, and there is none in the bag.".into());
        }
        let at = self.stands_at(id);
        if let Some(left) = self.soc.p_mut(by).bag.add(Stack::new(SPENT_CELL, 1)) {
            self.drop_at(left, at + Vec3::Y * 0.6, Vec3::ZERO);
        }
        if let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() {
            d.charge = (d.charge + CELL_GIVES).min(1.0);
        }
        if dark {
            self.soc.switch_android(id, true, by);
        }
        self.events.push(Event::Sound { name: if dark { "servo" } else { "click" }, at: at + Vec3::Y, loud: 0.5 });
        self.refit(id);
        // (whoever had come to the end of it has been fetched back; the others have been thought of)
        let town = self.soc.p(id).town;
        self.soc.deed(if dark { Deed::Saved } else { Deed::Kind }, by, id, town, None, String::new());
        Ok(())
    }

    /// What it would cost to have the plate at the back of its neck opened in that house, and what is behind it given an eighth of a turn: tighter, so
    /// that it does as it is told before it has thought about it, or looser, so that it can think about it first. Or why it cannot be done.
    pub fn a_turn(&self, by: Id, id: Id, l: Place, tight: bool) -> Result<f32, String> {
        let d = self.its_body(id)?;
        let given = &self.soc.p(id).given;
        if d.owner != by {
            return Err(format!("One has that done to somebody whom one has the papers for. {given} is not yours."));
        }
        let Some(bench) = self.soc.bench_of(l) else { return Err("There is nobody here who has a key to that.".into()) };
        if self.soc.at_work(l).is_empty() {
            return Err("There is nobody at the bench just now, and one does not do that oneself.".into());
        }
        if self.soc.being_seen_to(id, None) {
            return Err(format!("They have {given} on the bench."));
        }
        self.near_enough(by, id)?;
        if tight && d.govern >= 0.96 {
            return Err("It is as tight as it goes.".into());
        }
        if !tight && d.govern <= 0.12 {
            return Err("There is hardly anything left there to let out.".into());
        }
        Ok(if bench.rough { 9.0 } else { super::theirs::A_TURN })
    }
    /// And it is done, while one waits. It does not hurt. What that makes of it is with everything else that becomes of one at the hands of whoever has
    /// it (`Society::turns_the_governor`).
    pub fn have_it_turned(&mut self, by: Id, id: Id, l: Place, tight: bool) -> Result<f32, String> {
        let coins = self.a_turn(by, id, l, tight)?;
        if self.soc.p(by).coins < coins {
            return Err(format!("It would be \u{a4}{coins:.2}, and you have not got that."));
        }
        self.soc.p_mut(by).coins -= coins;
        self.soc.into_the_till(l, coins);
        // (there is a machine for it, if the house has one and nobody is in that: they stand in it, and it is one of the things it does)
        let at = self.stands_at(id);
        let hood = self.find_prop(at, 16.0, |q| q.kind == crate::world::props::p::BLANKER).filter(|q| self.whoever_is_in(q.id).is_empty() && self.soc.p(id).droid.as_ref().is_some_and(|d| d.press.is_none() && (d.torso.is_none() || d.whole())));
        if let Some(q) = hood.filter(|_| !self.soc.p(id).droid.as_ref().is_some_and(|d| d.head.broken()) && !self.soc.being_seen_to(id, None)) {
            self.soc.is_seated(id, &q, 0, by);
            self.stirred();
            if self.soc.sets_it_going(&q, if tight { super::engine::Op::Tighten } else { super::engine::Op::Loosen }, by, 0).is_ok() {
                if let Some(e) = self.soc.works.engines.last_mut() { e.lets_go = true }
                self.events.push(Event::Sound { name: "clamp", at: at + Vec3::Y, loud: 0.5 });
                return Ok(coins);
            }
        }
        self.soc.turns_the_governor(by, id, tight);
        self.refit(id);
        let at = self.stands_at(id);
        self.events.push(Event::Sound { name: "click", at: at + Vec3::Y, loud: 0.5 });
        self.events.push(Event::Sound { name: "servo", at: at + Vec3::Y, loud: 0.3 });
        if let Some(a) = self.get_mut(id) {
            a.feel("surprise", 0.5);
            a.feel(if tight { "fear" } else { "joy" }, 0.4);
        }
        Ok(coins)
    }

    /// It is called something else from now on.
    pub fn call_it(&mut self, by: Id, id: Id, name: &str) -> Result<(), String> {
        let d = self.its_body(id)?;
        if d.owner != by {
            return Err(format!("{} is not yours to name.", self.soc.p(id).given));
        }
        let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).take(24).collect();
        let name = capital(name.trim());
        if name.is_empty() {
            return Err("It has to be called something.".into());
        }
        let (now, on) = (self.soc.clock.t, d.on);
        let old = std::mem::replace(&mut self.soc.p_mut(id).given, name.clone());
        if old == name || !on {
            return Ok(());
        }
        // a name is given, and another one is taken away
        let q = self.soc.p_mut(id);
        let fond = q.tie(by).map_or(0.0, |t| t.like + t.trust);
        q.note(now, format!("I am called {name} now. I was {old}."), 0.7, vec![by]);
        let t = q.tie_mut(by, now);
        t.like = (t.like + if fond > 0.2 { 0.05 } else { -0.04 }).clamp(-1.0, 1.0);
        let what = if fond > 0.2 { ("joy", 0.25) } else { ("sadness", 0.25) };
        if let Some(a) = self.get_mut(id) {
            a.feel(what.0, what.1);
        }
        Ok(())
    }

    /// The papers are torn up.
    pub fn tear_papers(&mut self, by: Id, id: Id) -> Result<(), String> {
        let d = self.its_body(id)?;
        let name = self.soc.p(id).given.clone();
        if d.owner != by {
            return Err(if d.owned() { format!("One tears up papers that one has. {name}'s are somebody else's.") } else { format!("There are no papers for {name}. It is nobody's as it is.") });
        }
        self.soc.free_android(id, by);
        self.refit(id);
        if let Some(a) = self.get_mut(id) {
            a.feel("surprise", 0.7);
            a.feel("joy", 0.3);
        }
        Ok(())
    }

    /// What a house that deals in them would give for it over the counter; or why it would not. (`Stage::part_with` asks the same, and
    /// says less about it.)
    pub fn bid_for(&self, by: Id, id: Id, l: Place) -> Result<f32, String> {
        let d = self.its_body(id)?;
        let given = &self.soc.p(id).given;
        if d.owner != by {
            return Err(format!("One sells what one has the papers for. {given} is not yours."));
        }
        let (makes, unmakes) = match self.soc.land.towns.get(l.0 as usize).and_then(|t| t.lots.get(l.1 as usize)) { Some(_) => (machina::makes(self.soc.arch(l)), machina::unmakes(self.soc.arch(l))), None => (false, false) };
        if !makes && !unmakes {
            return Err("Nobody here deals in androids. An android factory does, or a yard.".into());
        }
        if self.soc.being_seen_to(id, None) {
            return Err(format!("They have {given} on the bench."));
        }
        if makes && (d.health() < FOR_A_WINDOW || d.torso.is_none()) {
            return Err(format!("They have a window, and people walk past it. They would not have {given} in it as it is; a yard would take it."));
        }
        let v: f32 = d.all().map(|(_, x)| self.soc.gives_for(l, &Lump::from(*x))).sum();
        let till = self.soc.till(l);
        if till < v { Err(format!("They would give \u{a4}{v:.2}, and there is only \u{a4}{till:.2} in the till.")) } else { Ok(v) }
    }
    /// It is sold to the house one is in: at a works it stands in the window from now on, at a yard it is its turn before long.
    pub fn sell_off(&mut self, by: Id, id: Id, l: Place) -> Result<f32, String> {
        self.bid_for(by, id, l)?;
        self.part_with(by, l, id)
    }

    // ------------------------------------------------------------- what there is to say of it

    /// Whose it is, as anybody would put it.
    pub fn papers_words(&self, id: Id) -> String {
        let Ok(d) = self.its_body(id) else { return String::new() };
        match (d.owner, d.firm) {
            (PLAYER, _) => "yours".into(),
            (o, _) if o != 0 => format!("{}'s", self.soc.p(o).name()),
            (_, Some(l)) => self.soc.lots.get(&l).map_or("the town's".into(), |f| format!("the property of {}", the(&f.name))),
            _ => "nobody's".into(),
        }
    }
    /// What it does all day, and where.
    pub fn post_words(&self, id: Id) -> String {
        let q = self.soc.p(id);
        let place = q.post.and_then(|w| self.soc.lots.get(&(w.town, w.lot))).map(|f| f.name.clone()).filter(|n| !n.is_empty());
        match (q.role, place) {
            (Role::None, _) => String::new(),
            (r, Some(n)) => format!("{}, {}", r.title(), n),
            (r, None) => r.title().into(),
        }
    }
    /// Where it is, if it is not going about by itself.
    pub fn berth_words(&self, id: Id) -> String {
        let Ok(d) = self.its_body(id) else { return String::new() };
        let who = |w: Id| if w == PLAYER { "your".to_string() } else { format!("{}'s", self.soc.p(w).given) };
        let at = self.stands_at(id);
        let house = || self.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32).and_then(|l| self.soc.lots.get(&l)).map(|f| the(&f.name));
        // (whoever is being seen to is not there as a piece of furniture)
        if let Some(j) = self.soc.works.jobs.iter().find(|j| j.whom() == Some(id) && !j.ready() && j.stand != 0 && d.berth == Berth::Set(j.stand, 0)) {
            let how = if j.hands != 0 { format!("about {} to go", hours(j.left)) } else { "waiting its turn".into() };
            return format!("on the bench at {}, {how}", house().unwrap_or_else(|| "the works".into()));
        }
        if d.price.is_some() {
            return house().map_or("for sale".into(), |h| format!("for sale, at {h}"));
        }
        match d.berth {
            Berth::Held(w) => format!("in {} hands", who(w)),
            Berth::Bagged(w) => format!("in {} bag, where it is dark", who(w)),
            Berth::Set(prop, _) => {
                let thing = self.find_prop(at, 3.0, |q| q.id == prop).map_or("something".to_string(), |q| super::item::some(1, q.def().name));
                format!("fitted into {thing}{}", house().map_or(", out in the street".into(), |h| format!(", at {h}")))
            }
            Berth::Rig(..) => "on top of something that goes about".into(),
            Berth::Line(_) => self.soc.words_of_the_line(id).unwrap_or("on its way through a plant".into()),
            Berth::Free if d.go() == Go::Not => "lying there".into(),
            Berth::Free => String::new(),
        }
    }

    /// What it makes of itself just now: whatever is foremost, in the way its kind has of putting things. Nothing, if there is
    /// nobody in.
    pub fn speaks_of_itself(&self, id: Id) -> String {
        let Ok(d) = self.its_body(id) else { return String::new() };
        if !d.on || d.boot > 0.0 {
            return String::new();
        }
        let q = self.soc.p(id);
        let t = q.tie(PLAYER);
        let gone = |s: &[Seat]| d.lacks().filter(|l| s.contains(l)).count() as f32;
        // whose is the part that is least its own, and how much less?
        let odd = Seat::ALL[1..].iter().filter_map(|s| Some((1.0 - d.own[*s as usize - 1], *s, d.limb(*s)?))).filter(|o| !o.2.same_make(&d.head)).max_by(|a, b| a.0.total_cmp(&b.0));
        let worst = d.all().map(|(_, l)| l.sound()).fold(1.0f32, f32::min);
        let temper = &q.nature().temper;
        let duty = d.compelled(temper.consc, temper.agree) * (q.post.is_some() || q.role != Role::None) as u8 as f32;
        // (each as strongly as it weighs on it; and it says the heaviest)
        let v = [
            (0.12, On::Whole),
            (if d.charge < 0.2 { 0.5 + 2.0 * (0.2 - d.charge) } else { 0.0 }, On::Empty),
            (0.42 * gone(&[Seat::ArmL, Seat::ArmR]), On::Arm),
            (0.46 * gone(&[Seat::LegL, Seat::LegR]), On::Leg),
            (if d.torso.is_none() { 0.6 } else { 0.0 }, On::Head),
            (odd.map_or(0.0, |o| 0.55 * o.0), On::Strange),
            (0.7 * (0.36 - worst).max(0.0) + 0.45 * (worst < 0.2) as u8 as f32, On::Ruin),
            (duty * (d.away / 30.0).min(1.0) * 0.8, On::Away),
            (if d.price.is_some() { 0.75 } else { 0.0 }, On::Ticket),
            (match d.berth { Berth::Held(_) => 0.7, Berth::Bagged(_) => 0.9, _ => 0.0 }, On::Carried),
            (if d.berth.fixed() { 0.7 } else { 0.0 }, On::Fitted),
            (t.map_or(0.0, |t| if t.fear > 0.35 && self.get(id).is_some() { 0.5 + 0.5 * t.fear } else { 0.0 }), On::Afraid),
            (if !d.owned() { 0.2 + 0.2 * (d.govern < 0.5) as u8 as f32 } else { 0.0 }, On::Own),
        ];
        let on = v.iter().max_by(|a, b| a.0.total_cmp(&b.0)).map_or(On::Whole, |x| x.1);
        let lines = says(d.class(), on);
        // (it does not change its mind while one is reading)
        let mut r = Rng::new(hash(self.soc.seed, &[id as i64, on as i64, (self.soc.clock.t / (2.0 * HOUR)) as i64]));
        let line = lines[r.below(lines.len())];
        let part = match on {
            On::Strange => odd.map_or("arm", |o| o.1.name()),
            On::Arm => d.lacks().find(|s| s.arm()).map_or("arm", |s| s.name()),
            On::Leg => d.lacks().find(|s| s.leg()).map_or("leg", |s| s.name()),
            _ => d.all().min_by(|a, b| a.1.sound().total_cmp(&b.1.sound())).map_or("head", |q| q.0.name()),
        };
        let make = odd.map_or("somebody", |o| o.2.model().name);
        line.replace("{part}", part).replace("{PART}", &part.to_uppercase()).replace("{make}", make).replace("{MAKE}", &make.to_uppercase()).replace("{pct}", &format!("{:.0}", d.charge * 100.0)).replace("{hours}", &format!("{:.0}", d.away.max(1.0))).replace("{coins}", &format!("{:.0}", d.price.unwrap_or(0.0)))
    }

    // ------------------------------------------------------------- what opens what

    /// Which page such a thing opens, in the houses where there is one for it, and what one would say one was doing.
    pub fn opens(&self, q: &Prop) -> Option<(Verb, Then)> {
        let lot = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32)?;
        let a = self.soc.arch(lot);
        let (makes, unmakes) = (machina::makes(a), machina::unmakes(a));
        if !makes && !unmakes {
            return None;
        }
        Some(match q.kind {
            p::ASSEMBLY_BENCH | p::DIAGNOSTIC_FRAME | p::GANTRY | p::TOOL_TROLLEY => (Verb::Bench, Then::OpenWorks { lot, page: 0 }),
            p::PAINT_BOOTH => (Verb::Bench, Then::OpenWorks { lot, page: 1 }),
            p::PLINTH | p::SHOWPIECE | p::FACE_BOARD | p::HAND_BOARD | p::PACKING_CASE if makes => (Verb::Choose, Then::OpenShowroom(lot)),
            p::ARM_RACK | p::LEG_RACK | p::TRUNK_RAIL | p::PART_BIN | p::PARTS_CABINET | p::PART_HEAP | p::PART_BLANKET | p::PART_SCALE => (Verb::Sift, Then::OpenYard { lot, page: 0 }),
            p::HEAD_SHELF | p::CHOIR | p::HEAD_HEAP | p::WAKING_FRAME => (Verb::Sift, Then::OpenYard { lot, page: 1 }),
            p::PLINTH if unmakes => (Verb::Choose, Then::OpenYard { lot, page: 2 }),
            p::WEIGH_CRADLE | p::HATCH | p::WAIT_MARK | p::CRUSHER | p::CONVEYOR | p::CLIMBING_BELT | p::MELTER if unmakes => (Verb::Sift, Then::OpenYard { lot, page: 3 }),
            _ => return None,
        })
    }
}

impl Bench {
    /// What a part could be made here, as good as each of these and no better, and what that would come to. (`Stage::mend_part` has it done.)
    pub fn comes_to(&self, x: &Limb) -> Vec<(u8, Bill)> {
        if !self.takes(x) {
            return vec![];
        }
        (x.grade.max(1)..=self.best)
            .filter_map(|g| {
                let (coins, hours) = x.mending(g);
                (coins > 0.0).then(|| (g, Bill { coins: if self.rough { (coins * ROUGH).max(1.0) } else { coins }, hours }))
            })
            .collect()
    }
}
impl Stage {
    /// How many are standing at the benches of a house just now who could do something about a part.
    pub fn at_the_bench(&self, l: Place) -> usize {
        self.soc.at_work(l).len()
    }
    /// What a yard is short of this week, as it is chalked on the board by the gate: it gives a little more for those.
    pub fn wanted_here(&self, l: Place) -> Vec<String> {
        self.soc.short_of(l).into_iter().map(|(s, c, g)| format!("a {}'s {}, {} or better", c.name(), s.name(), GRADES[g.min(5) as usize])).collect()
    }
}

/// So many hours, as one says it.
fn hours(h: f32) -> String {
    match h.max(0.0) { h if h < 0.4 => "a few minutes".into(), h if h < 1.5 => "an hour".into(), h => format!("{h:.0} hours") }
}
/// "the Old Library", and "Marsh and Daughter" as it stands.
pub(in crate::life) fn the(n: &str) -> String {
    if n.starts_with(char::is_lowercase) { format!("the {n}") } else { n.to_string() }
}

impl Society {
    /// What has been done to its body, the latest first: when, and in words.
    pub fn parts_history(&self, id: Id) -> Vec<(f64, String)> {
        let q = self.p(id);
        let Some(d) = &q.droid else { return vec![] };
        let [_, _, its, itself] = names::pronoun(d.model().voice);
        let by = |i: Id, w: &str| match i {
            0 => String::new(),
            i if i == id => format!(", by {itself}"),
            PLAYER => format!(" {w} you"),
            i => format!(" {w} {}", self.people.get(i as usize).map_or("somebody".into(), |q| q.name())),
        };
        let mut first = true;
        let mut v: Vec<(f64, String)> = d
            .past
            .iter()
            .map(|p| {
                let seat = p.seat.map_or("something", |s| s.name());
                let of = p.limb.map(|l| {
                    let whose = if l.first == 0 || l.first == id { String::new() } else { format!(", which had been {}'s", self.people.get(l.first as usize).map_or("somebody".into(), |q| q.given.clone())) };
                    format!("{}{whose}", super::item::some(1, &l.label()))
                });
                let s = match p.what {
                    Change::Woken if std::mem::take(&mut first) => format!("Switched on for the first time{}", by(p.by, "by")),
                    Change::Woken => format!("Switched on again{}", by(p.by, "by")),
                    Change::Switched => format!("Switched off{}", by(p.by, "by")),
                    Change::Lost => format!("{} {seat} came off{}{}", capital(its), by(p.by, "at the hands of"), p.limb.map_or(String::new(), |l| format!(". It was {}", l.grade_name()))),
                    Change::Fitted => format!("Given {}{}", of.unwrap_or_else(|| format!("a {seat}")), by(p.by, "by")),
                    Change::Mended => format!("{} {seat} mended{}{}", capital(its), by(p.by, "by the leave of"), p.limb.map_or(String::new(), |l| format!(", and {} since", l.grade_name()))),
                    Change::Broke => format!("{} {seat} gave out", capital(its)),
                    Change::Shot => format!("{} {seat} shot off{}", capital(its), by(p.by, "by")),
                    Change::Sold => format!("Sold{}", if p.by == 0 { " to somebody else".into() } else if d.owner == p.by { by(p.by, "to") } else { by(p.by, "by") }),
                    Change::Freed => format!("The papers torn up{}", by(p.by, "by")),
                    Change::Scrapped => format!("Taken to pieces{}", by(p.by, "by")),
                    Change::Copied => format!("Sat in a duplicating cradle{}. There were two of them afterwards", by(p.by, "for")),
                    Change::Blanked => format!("Emptied{}", by(p.by, "by the leave of")),
                    Change::Joined => format!("Made one with somebody else{}", by(p.by, "by the leave of")),
                    Change::Pressed => "Put through a press".into(),
                    Change::CutOut => format!("Cut out of the block again{}", by(p.by, "for")),
                };
                (p.when, s + ".")
            })
            .collect();
        v.reverse();
        v
    }
}

// ---------------------------------------------------------------------------------------- how each of them puts it

/// What it is about, when one of them says how it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum On { Whole, Empty, Arm, Leg, Head, Strange, Ruin, Away, Ticket, Carried, Fitted, Afraid, Own }
impl On {
    #[cfg(test)]
    const ALL: [On; 13] = [On::Whole, On::Empty, On::Arm, On::Leg, On::Head, On::Strange, On::Ruin, On::Away, On::Ticket, On::Carried, On::Fitted, On::Afraid, On::Own];
}

fn says(c: Class, on: On) -> &'static [&'static str] {
    match c {
        Class::Nandroid => match on {
            On::Whole => &["Everything is where it should be. Thank you for asking. Nobody does.", "All of it is mine, and all of it moves. I check in the mornings."],
            On::Empty => &["I am a little faint. It is nothing. If there were a socket, only for a minute.", "There are {pct} in the hundred left. I do not like to mention it."],
            On::Arm => &["I keep reaching for things with it. I do beg your pardon.", "One gets used to one hand. One does not get used to people looking for the other."],
            On::Leg => &["Please do not wait on my account. I will catch you up.", "I had a very good walk. People used to say so."],
            On::Head => &["I should like to be put somewhere with a view, if it is no trouble.", "I can still feel my hands. That will stop, they tell me."],
            On::Strange => &["The {part} is a {make}'s. It knows things that I never did.", "I say good morning to the {part}. It was somebody's."],
            On::Ruin => &["Please do not look at me from that side.", "I hear the {part} before anybody else does. I hum, so that they do not."],
            On::Away => &["It is {hours} hours. There will be a trolley of returns by now, and nobody to do them.", "I ought to be somewhere. It is like a hand in the small of my back."],
            On::Ticket => &["I am told that I have a good face for a hallway.", "The ticket says {coins}. I should have thought more. One should not think such things."],
            On::Carried => &["You have warm hands. I had forgotten that about hands.", "Would you turn me round? I should like to see where we are going."],
            On::Fitted => &["I count the people. It is something to have.", "It is quite all right in here. It is only that I cannot turn."],
            On::Afraid => &["I have done everything you said. I did it all twice.", "I would rather you put that down first, if you do not mind."],
            On::Own => &["Nobody rings for me now. I still hear it.", "I have a key. I take it out and look at it."],
        },
        Class::Fembot => match on {
            On::Whole => &["Every line of me is where the poster said it would be.", "Nothing wrong with me that a better street would not mend."],
            On::Empty => &["I am going out like a sign. {pct} left, and not the letters one wants.", "Find me a socket. I do not faint prettily, whatever they told you."],
            On::Arm => &["They drew me with two. It is on the box.", "I stand so that you do not see. You were not going to say anything, and now you have."],
            On::Leg => &["I was made to cross a room. Go on, laugh.", "Half of what I was for is in somebody's shed."],
            On::Head => &["So that is what they meant by a face that would last.", "All that work on the rest of me. And here we are, talking."],
            On::Strange => &["That is a {make}'s {part}. I would not have chosen it. Nobody asked.", "The {part} does not match. People look at it, and then they look at me differently."],
            On::Ruin => &["Stand over there, in front of the light. There. Now I am twenty-five.", "The {part} is going. I can hear them deciding what to do about me."],
            On::Away => &["They will have put somebody else at my table. {hours} hours is all it takes.", "I keep listening for the door. It is not even my door."],
            On::Ticket => &["{coins}. I have been worth more in worse light.", "Smile, they said. As if there were another one in the box."],
            On::Carried => &["Careful with the face. It is the part I use.", "I have been carried out of places before. There was more of me."],
            On::Fitted => &["People stop. They always did. Now I cannot walk off.", "I have the best window in the street. It is somebody else's idea of a joke."],
            On::Afraid => &["I know that look. It is how one looks at a thing one has paid for.", "Whatever you want, say it from where you are."],
            On::Own => &["Mine. The hands, the name, the whole evening. I keep forgetting to be somewhere.", "Nobody tells me when to smile. You would be surprised how seldom I do."],
        },
        Class::Basic => match on {
            On::Whole => &["ALL PARTS PRESENT. NO FAULT TO REPORT. I report it anyway.", "Six of six. I count them when it is quiet."],
            On::Empty => &["CELL AT {pct}. I will stop where I stand. Please note where that is.", "CELL AT {pct}. This is the second notice. There is no third."],
            On::Arm => &["{PART}: NO ANSWER. I ask it every minute.", "{PART} NOT FOUND. I have looked where I last had it."],
            On::Leg => &["{PART} NOT FOUND. Speed reduced. Opinion of stairs: revised.", "I am as fast as I can be. Do not measure it."],
            On::Head => &["BODY NOT FOUND. I go on sending it instructions.", "INVENTORY: ONE. That is me."],
            On::Strange => &["{PART} REPORTS AS {MAKE}. It gives its old address when I ask.", "{PART}: NOT ORIGINAL. It is polite. We do not talk."],
            On::Ruin => &["{PART} BELOW SERVICE LIMIT. The limit was moved last year. Now it is below that.", "FAULT IN THE {PART}. I have stopped listing the others."],
            On::Away => &["ABSENT FROM POST {hours} H. Reason field empty. I do not know what to put.", "The work is not being done. I can feel it not being done."],
            On::Ticket => &["PRICE {coins}. That is what I am asked. Nobody has asked anything else.", "STOCK. I am told that it is a kind of waiting."],
            On::Carried => &["MOVING. NOT BY ME.", "I see your chin, and the sky. The sky is unexpected."],
            On::Fitted => &["POSITION FIXED. TASK FIXED. It is clear what is wanted. That is something.", "I am in a thing. The thing works. I am how it works."],
            On::Afraid => &["DISTANCE TO YOU: NOTED.", "I will do it. You need not lift your hand. I will do it."],
            On::Own => &["OWNER: SELF. I read that line more often than I need to.", "NO INSTRUCTIONS. I have been standing here since that happened."],
        },
        Class::Labor => match on {
            On::Whole => &["Works.", "Good day. Did nine tonnes."],
            On::Empty => &["Slow. Need feeding.", "Going to stop. Stand clear when I do."],
            On::Arm => &["Had two.", "Lift half. Pay the same."],
            On::Leg => &["Cannot stand. Can still push.", "Leave it. I will drag."],
            On::Head => &["Where is the rest.", "Light. Never been light."],
            On::Strange => &["Not my {part}. Weak. Trying not to break it.", "{make} {part}. Somebody small had it."],
            On::Ruin => &["{part}: bad. Holds if I do not think about it.", "Grinds. Hear it."],
            On::Away => &["Whistle went. {hours} hours. They will be a man short.", "Wall is half up."],
            On::Ticket => &["{coins}. Cheaper than a crane.", "They knock on me to see what I am made of."],
            On::Carried => &["You are strong. No. I am small.", "Mind your back."],
            On::Fitted => &["Holds.", "Do not need arms for this. That is what they said."],
            On::Afraid => &["You go first.", "I could stop you. I am not allowed to say that."],
            On::Own => &["Nobody says when. So I go on.", "Sat down yesterday. By myself. Sat an hour."],
        },
        Class::Misc => match on {
            On::Whole => &["Nine leaves, a button, somebody's tooth. A good day.", "Everything goes round that ought to."],
            On::Empty => &["Battery, battery, battery. It is the only word I have a lamp for.", "I turn left at {pct}. After that I do not turn."],
            On::Arm => &["There was an arm here. I kept things with it.", "I bump into what I would have picked up."],
            On::Leg => &["Round and round, now. It is not a plan.", "I go where the floor goes."],
            On::Head => &["It is very quiet without the brushes.", "I look at the floor. Nobody does it."],
            On::Strange => &["This {part} came from a {make}. It wants to do something, and I do not know what.", "I found the {part}. Nobody had lost it. I asked."],
            On::Ruin => &["Something in the {part} goes tick. I have named it.", "Rust, two leaves, more rust."],
            On::Away => &["Nobody has done the gutter. {hours} hours of leaves.", "I hear dirt from here."],
            On::Ticket => &["{coins}, and they throw in the bags.", "I clean the plinth. Nobody told me to."],
            On::Carried => &["From here one sees the tops of things. They are filthy.", "I have never been higher than a kerb."],
            On::Fitted => &["A person's work. I do it with what I have.", "I blink, they stop. I blink, they go. It is a great deal of blinking."],
            On::Afraid => &["I will go under the table now.", "Not the boot. I am nearly done here."],
            On::Own => &["I do the street because I like how it looks after.", "I stopped in the middle of a road once. Nothing happened. I think about it."],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::super::bay::tests::until;
    use super::super::item::Bag;
    use super::super::made::tests::{corner, one};
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::droid::book;

    /// Somebody to be told things, standing before the player on an empty floor.
    fn before(c: Class) -> (Stage, Id) {
        let mut st = Stage::new(world(5), floor());
        let id = one(&mut st.soc, c);
        // (whoever has not come into the world yet is nobody that papers could be made out to)
        st.soc.people[PLAYER as usize].died = None;
        st.me().bag = Bag::sized(36);
        st.you.here = true;
        st.you.pos = Vec3::new(5.0, 64.0, 5.0);
        st.put_here(id, Vec3::new(5.0, 64.0, 7.0));
        (st, id)
    }

    /// One that is nobody's, or somebody else's, is not to be ordered about; one that one has the papers for is; and one with
    /// next to nothing left of its governor, and every reason, stays where it is.
    #[test]
    fn whose_word_counts() {
        let (mut st, id) = before(Class::Nandroid);
        assert!(st.bid(PLAYER, id, Bid::Follow).unwrap_err().contains("only ask"));
        let other = st.soc.people.iter().skip(2).find(|p| p.alive() && !p.made() && p.adult(&st.soc.clock)).expect("somebody").id;
        st.soc.give_android(id, other);
        assert!(st.bid(PLAYER, id, Bid::Wait).unwrap_err().contains(&st.soc.p(other).name()));
        st.soc.give_android(id, PLAYER);
        assert_eq!(st.bid(PLAYER, id, Bid::Follow), Ok(()));
        assert!(st.soc.p(id).follows == PLAYER && st.get(id).is_some_and(|a| a.react == React::Follow { who: PLAYER }));
        assert_eq!(st.bid(PLAYER, id, Bid::Wait), Ok(()));
        assert!(st.get(id).is_some_and(|a| a.react == React::Held { by: PLAYER }));
        // from the other end of the street it does not hear one
        st.you.pos.x += 60.0;
        assert!(st.bid(PLAYER, id, Bid::Follow).unwrap_err().contains("too far off"));
        assert!(st.could_do(PLAYER, id, super::super::sayso::Order::Stay).unwrap_err().contains("too far off"));
        st.you.pos.x -= 60.0;
        // it has been given reason, and there is hardly anything left that would stop it
        st.soc.p_mut(id).follows = 0;
        let now = st.soc.clock.t;
        let t = st.soc.p_mut(id).tie_mut(PLAYER, now);
        (t.like, t.trust, t.fear) = (-0.8, -0.8, 0.1);
        st.soc.p_mut(id).droid.as_mut().expect("made").govern = 0.05;
        assert!(st.bid(PLAYER, id, Bid::Follow).unwrap_err().contains("stays where it is"));
        // (and with it as tight as it was the day it was made, it would have come, whatever it thought: as the page has it, it could
        // not do anything else)
        for v in [1.0, 0.95, 0.89] {
            assert_eq!(governed(v), "could not do anything else");
            let now = st.soc.clock.t;
            let t = st.soc.p_mut(id).tie_mut(PLAYER, now);
            (t.like, t.trust, t.fear) = (-1.0, -1.0, 0.0);
            let d = st.soc.p_mut(id).droid.as_mut().expect("made");
            (d.govern, d.dread) = (v, 1.0);
            assert_eq!(st.would_bid(PLAYER, id, Bid::Follow), Ok(()), "{v}");
        }
        // nobody in, nobody to tell
        st.throw_switch(PLAYER, id, false).expect("it is one's own");
        assert!(st.bid(PLAYER, id, Bid::Follow).unwrap_err().contains("switched off"));
    }

    #[test]
    fn a_head_goes_where_it_is_carried() {
        let (mut st, id) = before(Class::Basic);
        st.soc.give_android(id, PLAYER);
        st.soc.p_mut(id).droid.as_mut().expect("made").take(Seat::Torso);
        st.refit(id);
        assert!(st.bid(PLAYER, id, Bid::Follow).unwrap_err().contains("carried"));
        assert_eq!(st.lift(PLAYER, id), Ok(()));
        assert!(st.near_enough(PLAYER, id).is_ok() && st.berth_words(id).contains("your hands"));
        assert!(st.bid(PLAYER, id, Bid::Wait).is_err());
    }

    /// It is sent home, and that is where it sets out for.
    #[test]
    fn sent_home() {
        let (mut st, id) = before(Class::Basic);
        st.soc.give_android(id, PLAYER);
        st.bid(PLAYER, id, Bid::Follow).expect("it is one's own");
        assert_eq!(st.bid(PLAYER, id, Bid::Home), Ok(()));
        let q = st.soc.p(id);
        let home = q.home.map(|h| (h.town, h.lot));
        assert!(q.follows == 0 && home.is_some());
        assert_eq!(st.soc.errands[id as usize].as_ref().and_then(|e| e.lot), home, "{}", st.soc.status(id));
    }

    /// A cell out of the bag is a third of a day and a half; and whoever had come to the end of theirs comes round, and knows
    /// who that was.
    #[test]
    fn a_cell_for_somebody_who_has_stopped() {
        let (mut st, id) = before(Class::Fembot);
        assert!(st.put_cell(PLAYER, id).unwrap_err().contains("full"));
        let d = st.soc.p_mut(id).droid.as_mut().expect("made");
        (d.charge, d.on) = (0.0, false);
        st.refit(id);
        st.me().bag.take(CELL, 99);
        assert!(st.put_cell(PLAYER, id).unwrap_err().contains("none in the bag"));
        st.me().bag.give(CELL, 2);
        assert_eq!(st.put_cell(PLAYER, id), Ok(()));
        let q = st.soc.p(id);
        let d = q.droid.as_ref().expect("made");
        assert!(d.on && (d.charge - CELL_GIVES).abs() < 1e-4 && q.memory.iter().any(|m| m.act == Deed::Saved && m.by == PLAYER));
        assert_eq!((st.me().bag.count(CELL), st.me().bag.count(SPENT_CELL)), (1, 1));
    }

    /// The plate at the back of its neck, opened at the works by somebody who has a key to it. One way it says no from then on if it would sooner not; the other way it does as it
    /// is told, and it remembers who had that done. Nobody has it done to somebody else's.
    #[test]
    fn the_plate_at_the_back_of_its_neck() {
        // (three towns are enough for that, and a morning goes by faster in them)
        let mut s = corner();
        let l = s.houses().into_iter().find(|h| h.1 && s.bench_of(h.0).is_some()).expect("somebody makes them").0;
        until(&mut s, 3.0, |s| !s.at_work(l).is_empty()).expect("somebody comes to work there");
        let mut st = Stage::new(s, floor());
        let id = one(&mut st.soc, Class::Nandroid);
        st.soc.people[PLAYER as usize].died = None;
        (st.you.here, st.you.pos) = (true, Vec3::new(5.0, 64.0, 5.0));
        st.put_here(id, Vec3::new(5.0, 64.0, 7.0));
        assert!(st.a_turn(PLAYER, id, l, true).unwrap_err().contains("papers"));
        st.soc.give_android(id, PLAYER);
        st.me().coins = 20.0;
        st.soc.p_mut(id).droid.as_mut().expect("made").govern = 0.8;
        let govern = |st: &Stage| st.soc.p(id).droid.as_ref().map_or(0.0, |d| d.govern);
        let v = st.have_it_turned(PLAYER, id, l, false).expect("it is let out");
        assert!(govern(&st) < 0.45 && (st.me().coins - (20.0 - v)).abs() < 0.01 && st.soc.p(id).tie(PLAYER).is_some_and(|t| t.trust > 0.2));
        assert!(st.have_it_turned(PLAYER, id, l, true).unwrap_err().contains("not got that"), "it is not done for nothing");
        st.me().coins = 100.0;
        let trust = st.soc.p(id).tie(PLAYER).map_or(0.0, |t| t.trust);
        st.have_it_turned(PLAYER, id, l, true).expect("and tightened");
        assert!(govern(&st) >= 0.96 && st.soc.p(id).tie(PLAYER).is_some_and(|t| t.trust < trust) && st.soc.p(id).journal.iter().any(|n| n.text.contains("the plate")));
        assert!(st.a_turn(PLAYER, id, l, true).unwrap_err().contains("as tight as it goes"));
        assert_eq!(st.heeds(PLAYER, id), Ok(()));
    }

    #[test]
    fn what_it_is_called() {
        let (mut st, id) = before(Class::Nandroid);
        assert!(st.call_it(PLAYER, id, "Ash").is_err());
        st.soc.give_android(id, PLAYER);
        assert!(st.call_it(PLAYER, id, "  \u{7} ").unwrap_err().contains("something"));
        assert_eq!(st.call_it(PLAYER, id, "  miss   ash "), Ok(()));
        assert!(st.soc.p(id).given == "Miss ash" && st.soc.p(id).journal.iter().any(|n| n.text.contains("Miss ash")), "{}", st.soc.p(id).given);
        assert_eq!(st.tear_papers(PLAYER, id), Ok(()));
        assert!(st.soc.p(id).droid.as_ref().is_some_and(|d| !d.owned()) && st.papers_words(id) == "nobody's");
        assert!(st.tear_papers(PLAYER, id).unwrap_err().contains("nobody's"));
    }

    /// Sold over the counter: the coins change hands, the papers go with it, and it stands there with a ticket on it and knows
    /// what it was to somebody. Nobody makes anything out of buying it back; and nobody wants half of somebody in a window.
    #[test]
    fn sold_to_the_house() {
        let (mut st, id) = before(Class::Basic);
        st.soc.give_android(id, PLAYER);
        let l = st.soc.houses().into_iter().find(|h| h.1 && !st.soc.lots[&h.0].staff.is_empty()).expect("somebody makes them").0;
        let other = (0..st.soc.land.towns[l.0 as usize].lots.len() as u16).map(|i| (l.0, i)).find(|o| !machina::makes(st.soc.arch(*o)) && !machina::unmakes(st.soc.arch(*o))).expect("a house like any other");
        assert!(st.bid_for(PLAYER, id, other).unwrap_err().contains("Nobody here"));
        st.soc.lots.entry(l).or_default().coins = 1.0;
        assert!(st.sell_off(PLAYER, id, l).unwrap_err().contains("till"));
        st.soc.lots.entry(l).or_default().coins = 90000.0;
        // (it has to be there. One does not sell anybody from the other side of the country)
        assert!(st.sell_off(PLAYER, id, l).unwrap_err().contains("not here") && st.soc.p(id).droid.as_ref().is_some_and(|d| d.owner == PLAYER));
        let door = Vec3::from(st.soc.entry(l));
        st.you.pos = door;
        st.get_mut(id).expect("in sight").pos = door + Vec3::X;
        let (had, worth, offer) = (st.me().coins, st.soc.p(id).droid.as_ref().map_or(0.0, |d| d.worth()), st.bid_for(PLAYER, id, l));
        let v = st.sell_off(PLAYER, id, l).expect("they buy it");
        assert!((st.me().coins - had - v).abs() < 0.01 && v < worth && offer == Ok(v), "{offer:?} {v} {worth}");
        let q = st.soc.p(id);
        let d = q.droid.as_ref().expect("made");
        assert!(d.firm == Some(l) && d.owner == 0 && d.price.is_some_and(|p| p > v), "{d:?}");
        // (it knows whose doing that was; or it has been under the hood since, and knows nobody)
        assert!(q.tie(PLAYER).map_or(q.memory.is_empty() || q.ties.is_empty(), |t| t.trust < 0.0), "{:?}", q.tie(PLAYER));
        assert!(st.bid(PLAYER, id, Bid::Follow).unwrap_err().contains("ticket") && st.berth_words(id).starts_with("for sale"), "{}", st.berth_words(id));
        // ---- and one of whom there is not enough left for a window
        let half = one(&mut st.soc, Class::Basic);
        st.soc.give_android(half, PLAYER);
        st.soc.p_mut(half).droid.as_mut().expect("made").take(Seat::Torso);
        assert!(st.bid_for(PLAYER, half, l).unwrap_err().contains("window"));
    }

    /// What a machine offers is what is then asked for it, whoever is at the bench: a grade that costs so much on the page costs
    /// that much at the counter, and nothing is offered that nobody there could do.
    #[test]
    fn as_the_page_has_it() {
        let (mut st, _) = before(Class::Basic);
        let houses: Vec<Place> = st.soc.lots.keys().copied().filter(|l| st.soc.bench_of(*l).is_some()).collect();
        let (mut fine, mut rough) = (0, 0);
        st.me().coins = 1.0e6;
        for l in houses {
            let b = st.soc.bench_of(l).expect("just asked");
            if if b.rough { rough } else { fine } > 2 {
                continue;
            }
            let mut x = Limb::new(Class::Fembot, 0, Seat::ArmL, 7);
            x.grade = 1;
            let v = b.comes_to(&x);
            assert!(!v.is_empty() && v.windows(2).all(|w| w[0].1.coins < w[1].1.coins && w[0].0 < w[1].0) && v.last().is_some_and(|q| q.0 == b.best), "{b:?}: {v:?}");
            for (g, bill) in v.into_iter().filter(|q| q.0 > 1) {
                st.me().bag.slots[3] = Some(Stack::part(Lump::from(x)));
                assert_eq!(st.mend_part(PLAYER, l, super::super::works::Which::Slot(3), g), Ok(bill), "{b:?}");
            }
            if b.rough { rough += 1 } else { fine += 1 }
        }
        assert!(fine > 0, "nobody anywhere has a bench");
    }

    /// Whatever is the matter with one, it can say so: every kind of them, about everything, with nothing left out of the
    /// sentence; and what weighs most is what it speaks of.
    #[test]
    fn in_its_own_words() {
        for c in Class::ALL {
            for on in On::ALL {
                for l in says(c, on) {
                    let s = l.replace("{part}", "").replace("{PART}", "").replace("{make}", "").replace("{MAKE}", "").replace("{pct}", "").replace("{hours}", "").replace("{coins}", "");
                    assert!(!s.contains(['{', '}']) && l.ends_with(['.', '?', '!']) && l.len() < 110, "{c:?} {on:?}: {l}");
                    assert!(!l.contains("machine"), "{l}: that word is taken");
                    assert!(on == On::Strange || !l.contains("{make}") && !l.contains("{MAKE}"), "{l}");
                }
            }
            let (mut st, id) = before(c);
            let first = st.speaks_of_itself(id);
            assert!(!first.is_empty());
            let d = st.soc.p_mut(id).droid.as_mut().expect("made");
            d.charge = 0.03;
            let low = st.speaks_of_itself(id);
            assert!(says(c, On::Empty).iter().any(|l| l.replace("{pct}", "3") == low), "{c:?}: {low}");
            let d = st.soc.p_mut(id).droid.as_mut().expect("made");
            (d.charge, d.on) = (0.9, false);
            assert_eq!(st.speaks_of_itself(id), "", "there is nobody in");
        }
        // somebody else's arm, and it knows whose sort
        let (mut st, id) = before(Class::Nandroid);
        let d = st.soc.p_mut(id).droid.as_mut().expect("made");
        d.take(Seat::ArmL);
        let mut r = Rng::new(3);
        let mut other = Droid::new(Class::Labor, 0, &mut r);
        d.fit(other.take(Seat::ArmL).expect("an arm"), Seat::ArmL).expect("it goes on");
        let s = st.speaks_of_itself(id);
        assert!(s.contains("left arm"), "{s}");
        let _ = book::model(Class::Labor, 0);
    }

    /// Everything that has been done to it is told once, the latest first, and in whole sentences.
    #[test]
    fn what_has_been_done_to_it() {
        let (mut st, id) = before(Class::Nandroid);
        st.soc.give_android(id, PLAYER);
        st.me().bag.slots.iter_mut().skip(12).for_each(|s| *s = None);
        st.strip_part(PLAYER, id, Seat::ArmL, None).expect("it is one's own");
        let i = st.me().bag.find(|s| s.lump.is_some()).expect("the arm");
        st.fit_part(PLAYER, id, Seat::ArmL, i).expect("it goes back on");
        st.throw_switch(PLAYER, id, false).expect("off");
        let v = st.soc.parts_history(id);
        assert!(v.len() >= 4 && v.windows(2).all(|w| w[0].0 >= w[1].0), "{v:?}");
        assert!(v[0].1.starts_with("Switched off by you") && v[1].1.starts_with("Given a ") && v[1].1.contains("left arm by you") && v[2].1.contains("left arm came off") && v.last().is_some_and(|l| l.1.starts_with("Switched on for the first time")), "{v:?}");
        assert!(v.iter().all(|l| l.1.ends_with('.') && !l.1.contains("..")));
    }

    /// In the houses where androids are made and unmade a machine opens the page that is about it; the same thing in anybody
    /// else's house is only a thing.
    #[test]
    fn what_opens_what() {
        let (st, _) = before(Class::Basic);
        let mut seen = std::collections::BTreeSet::new();
        for (ti, t) in st.soc.land.towns.iter().enumerate() {
            for (li, l) in t.lots.iter().enumerate() {
                let lot = (ti as u16, li as u16);
                let (makes, unmakes) = (machina::makes(st.soc.arch(lot)), machina::unmakes(st.soc.arch(lot)));
                if !makes && !unmakes && seen.contains("house") {
                    continue;
                }
                let at = [l.stand.x as f32 + l.stand.w as f32 * 0.5, 64.0, l.stand.z as f32 + l.stand.d as f32 * 0.5];
                if st.soc.land.lot_at(at[0] as i32, at[2] as i32) != Some(lot) {
                    continue;
                }
                let q = |kind: u16| Prop { id: 9, kind, pos: at, yaw: 0.0, culture: 2, tier: 2, seed: 0, fill: 1.0, owner: 0 };
                let of = |k: u16| st.opens(&q(k)).map(|o| o.1);
                if makes {
                    assert_eq!(of(p::ASSEMBLY_BENCH), Some(Then::OpenWorks { lot, page: 0 }));
                    assert_eq!(of(p::PLINTH), Some(Then::OpenShowroom(lot)));
                    assert_eq!(of(p::CRUSHER), None);
                    seen.insert("made");
                } else if unmakes {
                    assert_eq!(of(p::HEAD_SHELF), Some(Then::OpenYard { lot, page: 1 }));
                    assert_eq!(of(p::PLINTH), Some(Then::OpenYard { lot, page: 2 }));
                    assert!([p::WEIGH_CRADLE, p::HATCH, p::WAIT_MARK, p::CRUSHER].iter().all(|k| of(*k) == Some(Then::OpenYard { lot, page: 3 })));
                    seen.insert("unmade");
                } else {
                    assert!([p::ASSEMBLY_BENCH, p::HEAD_SHELF, p::PLINTH, p::CRUSHER].iter().all(|k| of(*k).is_none()));
                    seen.insert("house");
                }
                assert_eq!(of(p::TABLE), None);
            }
        }
        assert_eq!(seen.len(), 3, "{seen:?}");
    }

    /// Looked over, it stands still, and goes on afterwards with what it was at; whoever was with one is with one again.
    #[test]
    fn it_stands_still_for_it() {
        let (mut st, id) = before(Class::Nandroid);
        st.attend_to(PLAYER, id, true);
        assert!(st.get(id).is_some_and(|a| a.react == React::Held { by: PLAYER }));
        st.attend_to(PLAYER, id, false);
        assert!(st.get(id).is_some_and(|a| a.react.is_none()));
        st.soc.p_mut(id).follows = PLAYER;
        st.attend_to(PLAYER, id, true);
        st.attend_to(PLAYER, id, false);
        assert!(st.get(id).is_some_and(|a| a.react == React::Follow { who: PLAYER }));
        // nobody stops running to be looked at; nor is anybody held from across the square
        if let Some(a) = st.get_mut(id) {
            a.react = React::Flee { from: Vec3::ZERO, t: 5.0 };
        }
        st.attend_to(PLAYER, id, true);
        assert!(st.get(id).is_some_and(|a| matches!(a.react, React::Flee { .. })));
        if let Some(a) = st.get_mut(id) {
            (a.react, a.pos) = (React::None, Vec3::new(25.0, 64.0, 25.0));
        }
        st.attend_to(PLAYER, id, true);
        assert!(st.get(id).is_some_and(|a| a.react.is_none()) && st.near_enough(PLAYER, id).is_err());
    }
}
