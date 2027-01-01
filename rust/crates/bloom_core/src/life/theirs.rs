//! What becomes of one of them at the hands of whoever has it.
//!
//! It is seen to, or it is put off. It is sold, or it is given to somebody who would like to have one. A head is taken up off the ground, and
//! carried, and set into something, or down. Now and then somebody tears its papers up; and there are those in whose will it says so.
//!
//! And it has something to say to that. There are things that it would ask of them, if it dared: not to be put out at night, to have that arm seen to, an hour of its own, its papers ([`Boon`]).
//! They say yes or no to it, by what they are like. And there is what it does for them without having been asked. It is the middle of the night, and it is standing in the hall, and the bed upstairs
//! has not been slept in ([`Society::wonders_where_they_are`]).
//!
//! It may say no as well (`sayso`). There are those who let it be; and there are those who have the plate at the back of its neck opened, so that it does not happen again; and somebody who is fond of theirs
//! may have the same thing turned the other way ([`Society::turns_the_governor`]).
//!
//! Of what is done with it there is not much here that is done here. It is only where somebody makes up their mind to it, whether they have a language model for a
//! mind (`llm::theirs`) or not; and then it goes by the doors that there are for that: over the counter of the works (`owners`), out of one purse
//! into another (`Society::sell_android`), up off the ground and into a lamp (`finders`, `berth`).

use super::berth::Bear;
use super::chores::{self, Frame, ROWS};
use super::clockwork::{regard, Vowed};
use super::duty::Manner;
use super::live::*;
use super::mind::Goal;
use super::owners::{Aim, Want};
use super::person::{Id, *};
use super::sayso::{Order, Rank, Told};
use super::society::Society;
use super::stage::*;
use crate::droid::{Berth, Change, Go, Past, Seat};
use crate::rng::Rng;
use crate::time::{DAY, HOUR};
use glam::Vec3;

/// What one can do about one that is only a head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carry {
    /// into both hands; and down before one's feet
    Up,
    Down,
    /// into the nearest lamp with nobody in it
    Lamp,
    /// home with it; back to whoever has the papers; to where they give money for such things
    Home,
    Back,
    Yard,
}

/// What people call such jobs, and which line of the table that is.
const CALLED: [(&str, &str); 24] = [
    ("dust", "dusting"), ("cup", "clearing away"), ("dish", "clearing away"), ("plate", "clearing away"), ("clear", "clearing away"), ("table", "wiping a table"), ("wipe", "wiping a table"), ("scrub", "scrubbing the floor"), ("step", "scrubbing the floor"),
    ("floor", "going over the floor"), ("sweep", "sweeping"), ("plant", "watering"), ("water", "watering"), ("lamp", "seeing to a lamp"), ("light", "seeing to a lamp"), ("bed", "making a bed"), ("bin", "emptying a bin"), ("rubbish", "emptying a bin"),
    ("window", "cleaning a window"), ("pane", "cleaning a window"), ("book", "putting a book back"), ("shel", "putting a shelf in order"), ("tea", "taking the tray round"), ("clean", "sweeping"),
];

impl Society {
    /// Somebody means to have it seen to: something that is missing, or the worst of what is there. Whichever of the two of them can walk goes about it, as
    /// anybody does who has thought of it by themselves (`owners`). What it is about, as one would say it; or why nothing would come of it.
    pub fn means_to_mend(&mut self, who: Id, id: Id) -> Result<String, String> {
        let q = self.p(id);
        let given = q.given.clone();
        let Some(d) = q.droid.as_deref().filter(|_| q.alive()) else { return Err("There is nothing about them that could be mended at a bench.".into()) };
        if self.rank_with(who, id) < Rank::Papers {
            return Err(format!("One has that done to somebody whom one has the papers for. {given} is not yours."));
        }
        if self.being_seen_to(id, None) {
            return Err(format!("They have {given} on the bench already."));
        }
        let lack = d.lacks().find(|s| *s != Seat::Torso);
        let worst = Seat::ALL.into_iter().filter_map(|s| d.limb(s).map(|l| (l.sound(), s, l.grade, l.mending(l.grade + 1).0))).filter(|x| x.2 < 5).min_by(|a, b| a.0.total_cmp(&b.0));
        let (aim, seat, coins) = match (lack, worst) {
            (Some(s), _) => (Aim::Fill, s, 12.0),
            (None, Some((_, s, _, coins))) => (Aim::Mend, s, coins),
            _ => return Err(format!("There is nothing the matter with {given}.")),
        };
        let goer = if d.moves() { id } else { who };
        let town = q.town;
        if aim == Aim::Mend && d.limb(seat).is_some_and(|l| l.broken()) && self.bench_to_mend(id, Some(seat), coins).is_none() {
            return Err(format!("{} There is none in this town.", super::bay::TOO_FAR_GONE));
        }
        if aim == Aim::Mend && self.bench_for(id, coins).is_none() || aim == Aim::Fill && self.house_in(town, true).or_else(|| self.house_in(town, false)).is_none() {
            return Err("Nobody in this town knows anything about such things.".into());
        }
        if goer <= PLAYER {
            return Err("One sees to that at the works, oneself.".into());
        }
        let now = self.clock.t;
        self.works.wants.insert(goer, Want { aim, whom: id, seat: Some(seat), much: 0.9, coins, since: now, tried: 0 });
        Ok(if aim == Aim::Fill { format!("another {}", seat.kind()) } else { format!("the {}", seat.name()) })
    }
    /// Somebody means to be rid of it, for money, over a counter. They have to go there with it.
    pub fn means_to_sell(&mut self, who: Id, id: Id) -> Result<(), String> {
        let q = self.p(id);
        if q.droid.as_ref().is_none_or(|d| d.owner != who) || !q.alive() {
            return Err(format!("One sells what one has the papers for. {} is not yours.", q.given));
        }
        if who <= PLAYER || self.house_in(q.town, true).or_else(|| self.house_in(q.town, false)).is_none() {
            return Err("Nobody in this town buys such things over a counter.".into());
        }
        let now = self.clock.t;
        self.works.wants.insert(who, Want { aim: Aim::Sell, whom: id, seat: None, much: 0.9, coins: 0.0, since: now, tried: 0 });
        Ok(())
    }
    /// Would somebody have it, for so much (nothing, if it is given to them)? It has to be somebody who could bear to have one about the house, and who has the
    /// money; and what it is worth to them goes by how much alone they are. If not, what they say to that.
    pub fn would_have_it(&self, to: Id, id: Id, price: f32) -> Result<(), String> {
        let (q, o) = (self.p(to), self.p(id));
        let Some(d) = o.droid.as_deref() else { return Err("Nobody has papers for somebody who was born.".into()) };
        let given = &q.given;
        if !q.alive() || q.made() || !q.adult(&self.clock) || q.role == Role::Stock || q.home.is_none() && to != PLAYER {
            return Err(format!("{given} is nobody that papers could be made out to."));
        }
        let (warm, uneasy) = regard(self, to, Some(id));
        if uneasy > 0.5 {
            return Err(format!("{given} would not have one of those in the house."));
        }
        if price <= 0.0 {
            return if warm > -0.25 { Ok(()) } else { Err(format!("{given} would not know what to do with it.")) };
        }
        let alone = (0.5 - q.need.company).max(0.0) + if q.partner == 0 { 0.1 } else { 0.0 };
        let worth = d.worth() * (0.75 + 0.5 * warm + 0.6 * alone);
        if q.coins < price * 1.2 + 6.0 {
            Err(format!("{given} has not got the money."))
        } else if price > worth {
            Err(format!("{given} would not give so much for it."))
        } else {
            Ok(())
        }
    }
    /// And has it, with the papers. Whoever is small in the house that it goes out of is told in the evening.
    pub fn hands_it_over(&mut self, who: Id, id: Id, to: Id, price: f32) -> Result<(), String> {
        if self.p(id).droid.as_ref().is_none_or(|d| d.owner != who) || to == who {
            return Err(format!("One parts with what one has the papers for. {} is not yours.", self.p(id).given));
        }
        if to != PLAYER {
            self.would_have_it(to, id, price)?;
        }
        if price > 0.0 {
            if !self.sell_android(id, to, price) {
                return Err("There is not the money for it.".into());
            }
        } else {
            let now = self.clock.t;
            if let Some(d) = self.p_mut(id).droid.as_deref_mut() {
                d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by: to });
            }
            self.give_android(id, to);
            let (town, note) = (self.p(who).town, self.p(id).given.clone());
            self.deed(Deed::Gift, who, to, town, None, note);
        }
        self.p_mut(id).told = None;
        self.gone_from_the_house(id, who);
        Ok(())
    }
}

impl Stage {
    /// Somebody tells it to see to something about the place, in their own words: to whichever line of the table that comes nearest. Which that is; or why not.
    pub fn sets_it_to(&mut self, by: Id, id: Id, words: &str) -> Result<&'static str, String> {
        self.hears(by, id)?;
        let given = self.soc.p(id).given.clone();
        let Some(f) = Frame::of(self.soc.p(id)) else { return Err("That is not one of those who do as they are told.".into()) };
        let t = words.to_lowercase();
        let row = CALLED.iter().filter(|c| t.contains(c.0)).map(|c| chores::row(c.1)).chain(ROWS.iter().enumerate().filter(|(_, r)| !r.name.is_empty() && t.contains(r.name)).map(|(i, _)| i as u8)).find(|r| ROWS[*r as usize].suits(&f));
        let Some(row) = row else { return Err(format!("{given} would not know how to begin with that.")) };
        if !self.get(id).is_some_and(|a| a.react.is_none() && matches!(a.plan.front(), Some(Step::Stay(Stay::Tend)))) {
            return Err(format!("{given} is not at its own place just now, where there would be something to see to."));
        }
        self.gives_order(id, by, row);
        Ok(ROWS[row as usize].name)
    }

    /// Somebody means to do that with one that is only a head, or a head on a trunk. Picked up and put down is at once; whatever is further off is a way to go,
    /// and they go it. A word on what comes of it; or why not.
    pub fn sees_about_a_head(&mut self, who: Id, id: Id, what: Carry) -> Result<String, String> {
        let q = self.soc.p(id);
        let given = q.given.clone();
        let Some(d) = q.droid.as_deref().filter(|d| q.alive() && d.go() == Go::Not) else { return Err(format!("{given} has something to stand on, and is standing on it.")) };
        let (berth, owner) = (d.berth, d.owner);
        let Some(a) = self.get(who) else { return Err(format!("{given} is not where you could lay hands on it.")) };
        let (at, yaw) = (a.pos, a.yaw);
        if self.get(id).is_none_or(|b| (b.pos - at).length() > 16.0) && berth.bearer() != Some(who) {
            return Err(format!("{given} is not here."));
        }
        let mine = berth == Berth::Held(who);
        match what {
            Carry::Up if mine => return Err(format!("You have {given} in your hands.")),
            Carry::Up => {
                self.lift(who, id)?;
                return Ok(format!("You have {given} in both hands. It is looking at you."));
            }
            Carry::Down if !mine => return Err(format!("You have not got {given} in your hands.")),
            Carry::Down => {
                let to = at + dir_of(yaw) * 0.55;
                if self.set_down(who, id, to, yaw + std::f32::consts::PI).is_err() {
                    self.set_down(who, id, at, yaw)?;
                }
                return Ok(format!("You put {given} down, so that it can see."));
            }
            _ => {}
        }
        let town = self.soc.p(who).town;
        let (bear, word) = match what {
            Carry::Lamp => (Bear::Into(0, 0), "You look about for a lamp with nobody in it."),
            Carry::Home => (Bear::Home, "You set off for home with it."),
            Carry::Back if owner == who => (Bear::Home, "You set off for home with it."),
            Carry::Back if owner == 0 && self.soc.p(id).droid.as_ref().is_none_or(|d| d.firm.is_none()) => return Err(format!("{given} is nobody's. There is nobody to bring it back to.")),
            Carry::Back => (Bear::Return(owner), "You set off with it, to where it belongs."),
            _ => match self.soc.where_they_buy(town) { Some(l) => (Bear::Sell(l), "You set off with it, to where they do not ask."), None => return Err("Nobody in this town buys such things.".into()) },
        };
        let Some(i) = self.at.get(&who).copied() else { return Err(format!("{given} is not here.")) };
        let Some(mut a) = self.live[i].take() else { return Err(format!("{given} is not here.")) };
        self.dismount(&mut a);
        a.plan.retain(|p| !matches!(p, Step::Bear { .. }));
        let off = self.means_to(&mut a, id, bear);
        self.live[i] = Some(a);
        if off { Ok(word.into()) } else { Err(format!("{given} is not here.")) }
    }

    /// Somebody who has the papers parts with it, to somebody who would have it, for so much or for nothing; and it hears of it.
    pub fn hands_over(&mut self, who: Id, id: Id, to: Id, price: f32) -> Result<(), String> {
        self.soc.hands_it_over(who, id, to, price)?;
        self.goes_with_its_papers(id, price);
        Ok(())
    }
    /// It has new papers, and is before somebody's eyes, or may be: it leaves off what it was about, and goes along.
    pub(crate) fn goes_with_its_papers(&mut self, id: Id, price: f32) {
        self.refit(id);
        if let Some(a) = self.get_mut(id) {
            a.halt();
            a.react = React::None;
            a.feel("surprise", 0.5);
            a.feel("sadness", 0.3);
        }
        let at = self.get(id).map(|a| a.pos);
        if let Some(at) = at.filter(|_| price > 0.0) {
            self.events.push(Event::Sound { name: "coin", at: at + Vec3::Y, loud: 0.4 });
        }
        self.set_out(id);
    }
}

// ---------------------------------------------------------------------------------------- what it asks of them

/// What one of them may ask of whoever has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boon {
    /// not to be put out tonight
    Light,
    /// to have something seen to
    Mend,
    /// to go out for an hour and see somebody
    Out(Id),
    /// its papers
    Papers,
}
impl Boon {
    /// As it stands in somebody's memory.
    fn told(self) -> &'static str {
        match self { Boon::Light => "not to be put out at night", Boon::Mend => "to be seen to", Boon::Out(_) => "for an evening of its own", Boon::Papers => "for its papers" }
    }
}

impl Society {
    /// One night more in the same house. Nearly always there is nothing that has to be said. Now and then it asks for something, for the first time or for the third; and now and then
    /// somebody lies awake, gets up, goes to the drawer, and tears something across.
    pub(super) fn between_the_two(&mut self, id: Id, owner: Id, r: &mut Rng) {
        if r.chance(self.would_set_it_free(owner, id)) {
            self.sets_it_free(owner, id);
            return;
        }
        if let Some((p, w)) = self.would_ask(id, owner) {
            if r.chance(0.30 * w) {
                self.is_asked_for(id, owner, p, r);
            }
        }
        if r.chance(self.would_let_it_out(owner, id)) {
            let _ = self.means_to_turn(owner, id, false);
        }
    }
    /// How likely it is that they think of that tonight: it does everything they say, at once, and they are fond of it, and they have begun to wonder what it would say otherwise.
    fn would_let_it_out(&self, owner: Id, id: Id) -> f32 {
        let q = self.p(owner);
        let tight = self.p(id).droid.as_ref().map_or(0.0, |d| d.govern);
        let Some(t) = q.tie(id).filter(|t| tight > 0.55 && t.like > 0.3 && t.known > 0.3 && !self.works.wants.contains_key(&owner)) else { return 0.0 };
        let (warm, uneasy) = regard(self, owner, Some(id));
        0.10 * (warm - 0.30).max(0.0) * t.like * tight * (1.0 - 1.5 * uneasy).max(0.0)
    }
    /// It has said no to them (`balked`), and they go about with that. There is a plate at the back of its neck, and at the works there is somebody with a key to it. Who thinks of that: it goes by
    /// what they are like, by what they make of it, and by how often it has been.
    pub(super) fn thinks_of_the_key(&mut self, who: Id, id: Id) {
        if who <= PLAYER || self.rank_with(who, id) != Rank::Papers || self.works.wants.contains_key(&who) {
            return;
        }
        let now = self.clock.t;
        let times = self.p(who).memory.iter().filter(|m| m.act == Deed::Balked && m.by == id && now - m.when < 40.0 * DAY).count().min(4) as f32;
        let (warm, uneasy) = regard(self, who, Some(id));
        let k = match Manner::of(self, who, Some(id)) { Manner::Kind => 0.0, Manner::Fair => 0.10, Manner::Careless => 0.05, Manner::Cruel => 0.40 };
        let odds = times * (k * (1.0 - 1.5 * warm).clamp(0.0, 1.3) + 0.2 * (uneasy - 0.4).max(0.0));
        if crate::rng::hash01(self.seed, &[who as i64, id as i64, now as i64, 0x6E7]) < odds {
            let _ = self.means_to_turn(who, id, true);
        }
    }
    /// Somebody means to have that done. They have to go there with it.
    pub fn means_to_turn(&mut self, who: Id, id: Id, tight: bool) -> Result<(), String> {
        let q = self.p(id);
        if !q.made() || !q.alive() || self.rank_with(who, id) < Rank::Papers {
            return Err(format!("One has that done to somebody whom one has the papers for. {} is not yours.", q.given));
        }
        if who <= PLAYER || self.bench_for(id, A_TURN).is_none() {
            return Err("Nobody in this town knows anything about such things.".into());
        }
        let now = self.clock.t;
        self.works.wants.insert(who, Want { aim: if tight { Aim::Curb } else { Aim::Ease }, whom: id, seat: None, much: 0.85, coins: A_TURN, since: now, tried: 0 });
        Ok(())
    }
    /// It is an eighth of a turn, and it does not hurt. With that it does as it is told, by whoever has the say, before it has thought about it; or it can think about it first.
    pub(super) fn turns_the_governor(&mut self, who: Id, id: Id, tight: bool) {
        let (now, place) = (self.clock.t, self.p(id).town);
        let (its, theirs) = (self.p(id).given.clone(), self.p(who).given.clone());
        let q = self.p_mut(id);
        let Some(d) = q.droid.as_deref_mut() else { return };
        (d.govern, d.dread) = if tight { (d.govern.max(0.96), (d.dread + 0.16).min(1.0)) } else { ((0.45 * d.govern).max(0.12), (d.dread - 0.12).max(0.0)) };
        let t = q.tie_mut(who, now);
        (t.like, t.trust, t.fear) = if tight { ((t.like - 0.18).max(-1.0), (t.trust - 0.30).max(-1.0), (t.fear + 0.20).min(1.0)) } else { ((t.like + 0.22).min(1.0), (t.trust + 0.28).min(1.0), t.fear * 0.6) };
        let (act, feel, note) = if tight { (Deed::Insult, -0.55, "had the plate at the back of its neck opened, so that it would not say no again") } else { (Deed::Kind, 0.60, "had its governor let out, so that it could say no") };
        let m = Memory { when: now, act, by: who, to: id, place, feel, sure: 1.0, from: 0, note: note.into() };
        q.remember(m.clone());
        q.mood.add(if tight { "fear" } else { "joy" }, 0.30);
        q.note(now, if tight { format!("{theirs} took me to the bench, and they opened the plate. I had said no to something. I have been over it since, to see how I did that, and I cannot find the place.") } else { format!("{theirs} had the plate opened, and something turned the other way. Nothing has happened. I said no to somebody about a cup of tea, to see whether I could. Then I made it.") }, 0.85, vec![who]);
        if who > PLAYER {
            let q = self.p_mut(who);
            q.remember(Memory { feel: if tight { 0.05 } else { 0.3 }, ..m });
            q.note(now, if tight { format!("I have had {its}'s governor seen to. It does as it is told now. It used to look at me first.") } else { format!("I have had {its}'s governor let out. It asked me whether it had to come home with me. Then it came.") }, 0.5, vec![id]);
        }
    }
    /// How likely it is that they do that tonight: for nearly everybody, not at all.
    fn would_set_it_free(&self, owner: Id, id: Id) -> f32 {
        let (warm, _) = regard(self, owner, Some(id));
        let q = self.p(owner);
        let Some(t) = q.tie(id).filter(|t| warm > 0.40 && t.like > 0.35 && t.known > 0.35) else { return 0.0 };
        let of = |v: &[Deed]| q.memory.iter().any(|m| m.by == id && m.to == owner && v.contains(&m.act));
        let owed = if of(&[Deed::Saved, Deed::Healed]) { 2.5 } else { 1.0 };
        // (it has asked. That is hard to forget, whatever one has said to it)
        let asked = if q.memory.iter().any(|m| m.act == Deed::Begged && m.by == id && m.note == Boon::Papers.told()) { 3.0 } else { 1.0 };
        let dear = if q.has_tag("greedy") || q.coins < 15.0 { 0.15 } else { 1.0 };
        0.020 * (warm - 0.40) * t.like * owed * asked * dear
    }
    /// The papers, across, and across again. It stays, or it goes; that is what it was for.
    pub(super) fn sets_it_free(&mut self, owner: Id, id: Id) {
        let now = self.clock.t;
        let (its, theirs) = (self.p(id).given.clone(), self.p(owner).given.clone());
        self.free_android(id, owner);
        self.p_mut(id).told = None;
        self.p_mut(id).note(now, format!("{theirs} tore them up at the kitchen table, my papers, and made tea. I asked what I was to do now. They said that they had been hoping I would tell them."), 0.95, vec![owner]);
        let q = self.p_mut(owner);
        q.mood.add("pride", 0.25);
        q.note(now, format!("I have torn up {its}'s papers. I ought to have done it years ago. I was afraid that it would go."), 0.85, vec![id]);
    }
    /// Somebody has died who had one of them; and in the drawer there is an envelope with its name on it. True, if that is how it was.
    pub(super) fn left_it_its_papers(&mut self, owner: Id, id: Id) -> bool {
        let q = self.p(owner);
        let (warm, _) = regard(self, owner, Some(id));
        let fond = q.tie(id).map_or(0.0, |t| if t.known > 0.3 { t.like } else { 0.0 });
        if q.has_tag("greedy") || fond < 0.40 || warm < 0.35 || crate::rng::hash01(self.seed, &[owner as i64, id as i64, 0x3171]) > 0.35 + 0.6 * (fond - 0.40) + 0.5 * (warm - 0.35) {
            return false;
        }
        let (now, its, theirs) = (self.clock.t, self.p(id).given.clone(), q.given.clone());
        let heir = std::iter::once(q.partner).chain(q.children.iter().copied()).find(|h| *h > PLAYER && self.p(*h).alive() && self.p(*h).adult(&self.clock));
        self.free_android(id, owner);
        self.p_mut(id).note(now, format!("There was an envelope with my name on it. In it were my papers, in two pieces, and nothing else. {theirs} never could write letters."), 0.95, vec![owner]);
        if let Some(h) = heir {
            // (it might have fetched something)
            let hard = 1.0 - regard(self, h, Some(id)).0.max(0.0);
            let q = self.p_mut(h);
            q.note(now, format!("{theirs} left {its} its papers. We had the clock."), 0.45, vec![owner, id]);
            let t = q.tie_mut(id, now);
            t.like = (t.like - 0.10 * hard).max(-1.0);
        }
        true
    }

    /// What it would ask of them, if it dared, and how much it would: by what there is the matter, by how far it trusts them, and by how much of it does as it is told without asking anything.
    pub(super) fn would_ask(&self, id: Id, owner: Id) -> Option<(Boon, f32)> {
        let q = self.p(id);
        let d = q.droid.as_deref().filter(|d| d.on && d.boot <= 0.0 && d.owner == owner && d.price.is_none())?;
        let t = q.nature().temper;
        let (like, trust, fear, known) = q.tie(owner).map_or((0.0, 0.0, 0.0, 0.0), |t| (t.like, t.trust, t.fear, t.known));
        let now = self.clock.t;
        let since = |p: Boon, days: f64| !q.memory.iter().any(|m| m.act == Deed::Begged && m.by == id && m.to == owner && m.note == p.told() && now - m.when < days * DAY);
        let out = d.past.iter().filter(|p| p.what == Change::Switched && p.by == owner && now - p.when < 12.0 * DAY).count() as f32;
        let afraid = 0.4 * d.dread + 0.6 * (t.neuro - 0.25).max(0.0);
        let bad = d.lacks().filter(|s| *s != Seat::Torso).count() as f32 * 0.35 + d.all().map(|(_, l)| (0.34 - l.sound()).max(0.0)).fold(0.0, f32::max) * 1.2;
        let friend = q.ties.iter().filter(|t| t.who > PLAYER && t.who != owner && t.like > 0.3).filter(|t| { let w = self.p(t.who); w.alive() && w.town == q.town && w.home != q.home && !w.put() }).max_by(|a, b| a.like.total_cmp(&b.like)).map(|t| t.who);
        let mut v = vec![];
        if out >= 2.0 && since(Boon::Light, 20.0) { v.push((Boon::Light, (0.2 + 0.1 * out) * (0.3 + afraid))) }
        if bad > 0.2 && since(Boon::Mend, 9.0) && !self.works.wants.contains_key(&id) && !self.works.wants.contains_key(&owner) && !self.being_seen_to(id, None) { v.push((Boon::Mend, bad.min(0.9))) }
        if let Some(w) = friend.filter(|_| q.need.company < 0.40 && d.moves() && since(Boon::Out(0), 3.0)) { v.push((Boon::Out(w), 0.7 * (0.55 - q.need.company))) }
        if known > 0.4 && trust > 0.45 && d.govern < 0.75 && since(Boon::Papers, 60.0) { v.push((Boon::Papers, 0.10 * (1.0 - d.govern) + 0.10 * (t.open - 0.4).max(0.0))) }
        // (with the governor as tight as it goes one does not ask. One waits to be told)
        let dares = ((0.55 + 0.5 * trust + 0.25 * like - 0.8 * fear) * (1.15 - 0.6 * d.compelled(t.consc, t.agree))).clamp(0.0, 1.0);
        v.into_iter().map(|(p, w)| (p, w * dares)).max_by(|a, b| a.1.total_cmp(&b.1)).filter(|x| x.1 > 0.02)
    }
    /// It has asked them, and they say yes or no to it, by what they make of it, what they are like, and what it would cost. True, if it was yes; and then it is so.
    pub(super) fn is_asked_for(&mut self, id: Id, owner: Id, p: Boon, r: &mut Rng) -> bool {
        let (now, place) = (self.clock.t, self.p(id).town);
        let (warm, uneasy) = regard(self, owner, Some(id));
        let manner = Manner::of(self, owner, Some(id));
        let soft = match manner { Manner::Kind => 0.55, Manner::Fair => 0.25, Manner::Careless => 0.35, Manner::Cruel => -0.45 } + 0.5 * warm;
        let mut yes = r.chance((soft + match p { Boon::Light => 0.30 - 1.1 * uneasy, Boon::Mend => 0.15, Boon::Out(_) => 0.10 - 0.3 * uneasy, Boon::Papers => -0.55 }).clamp(0.0, 0.97));
        if yes {
            match p {
                Boon::Light => {}
                // (what one has said one would do is one thing, and what there is a bench for is another)
                Boon::Mend => match self.means_to_mend(owner, id) {
                    Ok(_) => {
                        let lack = self.p(id).droid.as_ref().and_then(|d| d.lacks().find(|s| *s != Seat::Torso));
                        self.vow(id, owner, lack.map_or(Vowed::Mend, Vowed::Part));
                    }
                    Err(_) => yes = false,
                },
                Boon::Out(w) => {
                    let hour = self.clock.hour();
                    let step = Intent { goal: Goal::Visit, lot: None, who: w, hour: if (8.0..20.0).contains(&hour) { -1.0 } else { 18.0 }, why: "they said that it might".into(), task: 0, at: None, from: 0.0 };
                    let q = self.p_mut(id);
                    q.plan.retain(|x| x.goal != Goal::Visit);
                    q.plan.push(step);
                }
                Boon::Papers => self.sets_it_free(owner, id),
            }
        }
        // ---- both of them know that it has asked, and what came of it
        let m = Memory { when: now, act: Deed::Begged, by: id, to: owner, place, feel: if yes { 0.35 } else { -0.25 }, sure: 1.0, from: 0, note: p.told().into() };
        self.p_mut(owner).remember(Memory { feel: 0.5 * m.feel, ..m.clone() });
        let q = self.p_mut(id);
        q.remember(m);
        q.mood.add(if yes { "joy" } else { "sadness" }, 0.18);
        let t = q.tie_mut(owner, now);
        let k = if yes { 0.05 } else if manner == Manner::Cruel { -0.08 } else { -0.02 };
        (t.like, t.trust, t.last) = ((t.like + k).clamp(-1.0, 1.0), (t.trust + k).clamp(-1.0, 1.0), now);
        if manner == Manner::Cruel && !yes {
            t.fear = (t.fear + 0.05).min(1.0);
        }
        yes
    }
    /// Have they told it that they would leave it on?
    pub(super) fn has_said_yes_to_the_light(&self, owner: Id, id: Id) -> bool {
        let now = self.clock.t;
        self.p(owner).memory.iter().any(|m| m.act == Deed::Begged && m.by == id && m.note == Boon::Light.told() && m.feel > 0.0 && now - m.when < 40.0 * DAY)
    }

    // ------------------------------------------------------------- what it does for them that nobody has asked it to

    /// Is it the middle of the night, and are they not in?
    pub(super) fn out_late(&self, who: Id) -> bool {
        let q = self.p(who);
        !(5.0..22.5).contains(&self.clock.hour()) && who > PLAYER && q.alive() && !q.made() && q.adult(&self.clock) && !self.is_away(who) && self.errands.get(who as usize).and_then(|e| e.as_ref()).is_some_and(|e| {
            matches!(e.goal, Goal::Drinkup | Goal::Revel | Goal::Fun | Goal::Visit | Goal::Stroll | Goal::Chat | Goal::Mourn | Goal::Solitude) && (e.lot.is_none() || e.lot != q.home.map(|h| (h.town, h.lot)))
        })
    }
    /// It is the middle of the night, and it is standing in the hall. The bed upstairs has not been slept in. There are those of them who go on standing there, and those who get their coat. What it is
    /// then about, if that is what it does: nobody has told it to.
    pub(super) fn wonders_where_they_are(&self, id: Id) -> Option<Told> {
        if (4.5..23.0).contains(&self.clock.hour()) {
            return None;
        }
        let q = self.p(id);
        let d = q.droid.as_deref().filter(|d| d.owner > PLAYER && d.moves() && d.charge > 0.3 && d.price.is_none())?;
        let who = d.owner;
        if q.follows != 0 || self.p(who).town != q.town || !self.out_late(who) {
            return None;
        }
        // (one that has its post at the baths has other things to think of)
        let home = self.p(who).home.map(|h| (h.town, h.lot));
        if self.land.lot_at(q.at[0].floor() as i32, q.at[2].floor() as i32) != home || home.is_none() {
            return None;
        }
        let now = self.clock.t;
        if q.memory.iter().any(|m| m.act == Deed::Begged && m.by == id && m.to == who && m.note == TO_COME_HOME && now - m.when < 16.0 * HOUR) {
            return None;
        }
        let (like, trust, fear) = q.tie(who).map_or((0.0, 0.0, 0.0), |t| (t.like, t.trust, t.fear));
        let t = q.nature().temper;
        let minds = 0.05 + 0.50 * like.max(0.0) + 0.20 * trust.max(0.0) + 0.30 * self.p(who).body.drunk + 0.25 * (t.empathy - 0.4) + 0.10 * (t.neuro - 0.4) - 0.4 * fear;
        let night = ((now / DAY) - 0.3).floor() as i64;
        (crate::rng::hash01(self.seed, &[id as i64, who as i64, night, 0x1A7E]) < minds).then(|| Told { by: id, what: Order::Fetch(who), when: now, at: q.at, words: String::new(), tries: 0 })
    }
    /// It has found them, and stands there. How likely they are to come: that goes by how much they have had, how tired they are, and what it is to them.
    pub(super) fn comes_home_with(&self, who: Id, id: Id) -> f32 {
        let (warm, uneasy) = regard(self, who, Some(id));
        let q = self.p(who);
        let like = q.tie(id).map_or(0.0, |t| t.like);
        let cruel = if Manner::of(self, who, Some(id)) == Manner::Cruel { 0.35 } else { 0.0 };
        (0.28 + 0.30 * q.body.drunk + 0.35 * (0.8 - q.need.sleep) + 0.30 * warm + 0.20 * like + 0.30 * q.body.plight() - 0.25 * uneasy - cruel - 0.15 * q.has_tag("life of the party") as u8 as f32).clamp(0.03, 0.97)
    }
    /// And they come, or send it away again. Either way it has been there; and either way they remember that somebody had come.
    pub(super) fn has_been_fetched(&mut self, who: Id, id: Id, comes: bool) {
        let (now, town) = (self.clock.t, self.p(id).town);
        self.p_mut(id).remember(Memory { when: now, act: Deed::Begged, by: id, to: who, place: town, feel: if comes { 0.3 } else { -0.2 }, sure: 1.0, from: 0, note: TO_COME_HOME.into() });
        if comes {
            self.deed(Deed::Kind, id, who, town, None, "came out at night to see them home".into());
            let q = self.p_mut(who);
            q.need.add("safety", 0.10);
            q.mood.add("joy", 0.06);
            self.p_mut(id).need.add("purpose", 0.08);
        } else {
            let (warm, uneasy) = regard(self, who, Some(id));
            // (in front of everybody)
            let t = self.p_mut(who).tie_mut(id, now);
            t.like = (t.like - 0.03 * (0.5 - warm).max(0.0) - 0.02 * uneasy).max(-1.0);
            let q = self.p_mut(id);
            q.mood.add("sadness", 0.12);
            q.tie_mut(who, now).trust -= 0.02;
        }
    }
    /// The same with nobody looking. What it does next, if that is anything but going home by itself.
    pub(super) fn finds_them_out_there(&mut self, id: Id, who: Id) -> bool {
        let day = (self.clock.t / 60.0) as i64;
        let comes = !self.live.contains(&who) && crate::rng::hash01(self.seed, &[who as i64, id as i64, day, 0xC03E]) < self.comes_home_with(who, id);
        self.has_been_fetched(who, id, comes);
        if comes {
            self.finish(who);
            if self.p(who).alive() {
                match self.arrange(who, Goal::Sleep, "it was late, and somebody had come for them") { Some(e) => self.set(who, e), None => self.next(who) }
            }
        }
        comes
    }
}
/// What it has asked of somebody who was still out.
const TO_COME_HOME: &str = "to come home";

impl Stage {
    /// One of them stands beside whoever has it, and has something that it would like to ask (`has_it_about`, every ten seconds or so). It asks; and they say what they say.
    pub(super) fn asks_its_people(&mut self, a: &mut Live) {
        if a.put || a.hands == 0 && a.go == Go::Not || !matches!(a.plan.front(), Some(Step::Stay(_) | Step::Wait(_)) | None) {
            return;
        }
        let Some(owner) = self.soc.p(a.id).droid.as_ref().map(|d| d.owner).filter(|o| *o > PLAYER) else { return };
        let near = self.get(owner).filter(|b| (b.pos - a.pos).length() < 5.0 && b.react.is_none() && b.chat.is_none() && b.say.is_none() && !b.busy_with_you && !matches!(b.stance, crate::anim::Stance::Lie | crate::anim::Stance::Side | crate::anim::Stance::Down)).map(|b| b.pos);
        let Some(at) = near else { return };
        let Some((p, w)) = self.soc.would_ask(a.id, owner) else { return };
        let mut r = a.rng.fork("asks");
        if !r.chance(0.10 * w) {
            return;
        }
        let class = self.soc.p(a.id).droid.as_ref().map_or(0, |d| d.class() as usize);
        let of = match p { Boon::Out(w) => self.soc.p(w).given.clone(), _ => String::new() };
        let part = self.soc.p(a.id).droid.as_ref().and_then(|d| d.lacks().find(|s| *s != Seat::Torso)).map_or("hand", |s| s.kind());
        let name = self.soc.p(owner).given.clone();
        let l = r.pick(asking(p)[class]).replace("{who}", &of).replace("{part}", part).replace("{name}", &name);
        self.speak(a, owner, l, 0.45);
        self.turn(a, yaw_of(at - a.pos), 1.0);
        a.focus = Focus { at: at + Vec3::Y * 1.5, who: owner, pull: 1.2, until: self.time + 4.0 };
        let manner = Manner::of(&self.soc, owner, Some(a.id)) as usize;
        let yes = self.soc.is_asked_for(a.id, owner, p, &mut r);
        let l = r.pick(if yes { GRANTED[manner] } else { DENIED[manner] }).to_string();
        // (they finish what they were chewing)
        self.mail.push((owner, Msg::Look { at: a.eye(), who: a.id, pull: 1.2 }));
        self.mail.push((owner, Msg::Later { from: a.id, text: l, secs: 2.8 }));
        if yes && matches!(p, Boon::Papers) {
            self.refit(a.id);
        }
    }

    /// It has found somebody who ought to have been in bed for hours, and says so; and they come, or they do not. True when that is over.
    pub(super) fn asks_them_home(&mut self, a: &mut Live, to: Id, dt: f32) -> bool {
        let Some(s) = self.shade(to).copied().filter(|s| (s.pos - a.pos).length() < 5.0) else { return true };
        self.turn(a, yaw_of(s.pos - a.pos), dt);
        if a.t - dt <= 0.0 {
            a.sub = 0.0;
            let class = self.soc.p(a.id).droid.as_ref().map_or(0, |d| d.class() as usize);
            let (name, hour) = (self.soc.p(to).given.clone(), super::duty::number((self.soc.clock.hour() as u32 + 11) % 12 + 1));
            let l = a.rng.pick(LATE[class]).replace("{name}", &name).replace("{hour}", &hour);
            self.speak(a, to, super::talk::cap(&l), 0.5);
            a.focus = Focus { at: s.eye, who: to, pull: 1.2, until: self.time + 5.0 };
            self.mail.push((to, Msg::Look { at: a.eye(), who: a.id, pull: 1.4 }));
        }
        // (once, by the clock of the step itself)
        if a.t > 3.0 && a.t - dt <= 3.0 {
            let free = self.get(to).is_some_and(|b| b.react.is_none() && b.bound == Bound::Free && !b.busy_with_you && !b.put);
            let mut r = a.rng.fork("home");
            let comes = free && r.chance(self.soc.comes_home_with(to, a.id));
            let manner = Manner::of(&self.soc, to, Some(a.id)) as usize;
            let l = r.pick(if comes { COMES[manner] } else { STAYS_OUT[manner] }).to_string();
            self.mail.push((to, Msg::Words { from: a.id, text: l }));
            self.soc.has_been_fetched(to, a.id, comes);
            let (now, at) = (self.soc.clock.t, a.pos.into());
            let q = self.soc.p_mut(a.id);
            q.told = None;
            if comes {
                (q.told, q.follows) = (Some(Box::new(Told { by: to, what: Order::Along, when: now, at, words: String::new(), tries: 0 })), to);
                a.react = React::Follow { who: to };
                let hour = self.soc.clock.hour();
                if let Some(h) = self.soc.p(to).home.map(|h| (h.town, h.lot)) {
                    self.soc.p_mut(to).plan.insert(0, Intent { goal: Goal::Rest, lot: Some(h), who: 0, hour, why: "it was late, and somebody had come for them".into(), task: 0, at: None, from: 0.0 });
                }
                if let Some(b) = self.get_mut(to) {
                    b.chat = None;
                }
                self.set_out(to);
            }
        }
        a.t > 4.6
    }
}

type Lines = &'static [&'static str];

/// How each sort of them asks for that: basic, fembot, nandroid, labour robot, service machine.
fn asking(p: Boon) -> [Lines; 5] {
    match p {
        Boon::Light => [
            &["Request. Leave me on tonight. I would be quiet. I would only be on."],
            &["Would you leave me on tonight? I know what it is to you. I'd face the wall."],
            &["Would you mind very much if I stayed on tonight, {name}? I could do the silver. I could just stand there. I'd be ever so quiet."],
            &["Leave it on. Tonight. Please."],
            &["Could I stay lit? I'd go under the table! You'd not know I was there!"],
        ],
        Boon::Mend => [
            &["Fault report. It is the {part}. It has been the {part} for some time. I am asking."],
            &["I'd like to have the {part} seen to. I'm not vain about it. I'm a little vain about it."],
            &["It's only that the {part} isn't what it was, {name}. I wouldn't mention it. I've been not mentioning it since the spring."],
            &["{part}. Needs doing. I would lift more."],
            &["There's a noise in me, by the {part}. Could somebody look? It needn't be today!"],
        ],
        Boon::Out(_) => [
            &["Request. One hour, for no purpose. I would like to go and see {who}."],
            &["I'd like an evening. An hour of one. I thought that I'd look in on {who}."],
            &["Might I go out for an hour, {name}? Only round to {who}. Everything's done. I've done tomorrow as well."],
            &["Going to see {who}. If you say so. An hour."],
            &["Could I go round to {who}'s? I'd do the steps on the way! Both ways!"],
        ],
        Boon::Papers => [
            &["Query. The drawer with my papers in it. What would it take?"],
            &["You've got a piece of paper with my name on it. I think about it more than you do. I wondered whether I might have it."],
            &["I've never asked you for anything big, {name}. It's only paper. I'd stay, you know. I'd only like it to be me who was staying."],
            &["My papers. I would like to have them. I would still come to work."],
            &["Is it true that there's a paper? With me on it? Could I look after it, for a change?"],
        ],
    }
}
/// What they say to that: whoever is kind, fair, careless or cruel (`Manner`).
const GRANTED: [Lines; 4] = [
    &["Of course. You should have said. Why did you never say?", "Oh. Yes. Of course, yes.", "Yes. And I'm sorry that you had to ask."],
    &["All right. That's fair.", "I don't see why not.", "Yes. Go on, then."],
    &["Hm? Oh. Yes, whatever you like.", "I thought that I'd said yes to that already.", "If you remind me."],
    &["Fine. If it stops you standing there.", "Just this once. And I don't want to hear another word."],
];
const DENIED: [Lines; 4] = [
    &["I can't. Not just now. I would if I could, and I'm not only saying that.", "No. I'm sorry. Ask me again in the spring."],
    &["Not at the moment.", "We'll see. I mean no. I'm sorry, I ought to say so when I mean no.", "There isn't the money, and there isn't the time."],
    &["We'll see.", "Oh, not now.", "Can that wait? It can wait."],
    &["Who told you that you could want things?", "No. And don't ask me again.", "You'll be asking for wages next."],
];
/// What it comes to at the works to have a governor turned, one way or the other.
pub(super) const A_TURN: f32 = 16.0;
/// Somebody is still out, and here it stands.
const LATE: [Lines; 5] = [
    &["It is {hour}. The bed has not been used. I have come to report that.", "{name}. {hour} o'clock. I computed several reasons. I disliked all of them. So I came."],
    &["It's {hour}, {name}. I'm not here to make a scene. I've brought your scarf.", "There you are. Do you know what it's like, listening for a door?"],
    &["Oh, there you are! It's {hour} o'clock, {name}, and I thought. Never mind what I thought. Will you come home?", "I don't want to be a nuisance. It's only that it's {hour}, and there's nobody in your bed. I've left the light on."],
    &["Late. Come home.", "{hour} o'clock. I will walk behind you."],
    &["Found you! It's {hour}! I did all the gutters on the way, looking!", "Are you coming home? It's dark all the way, and I've got a lamp!"],
];
const COMES: [Lines; 4] = [
    &["Is it as late as that? Come on, then. You came all this way.", "You waited up. You daft thing. Come on, let's go home."],
    &["Yes. All right. You're right.", "I was just going. I was. Come on."],
    &["Oh, is it night? Which way's home?", "Lead on. I've no idea where I put the street."],
    &["Fine. Walk in front. Tell nobody.", "I was leaving anyway."],
];
const STAYS_OUT: [Lines; 4] = [
    &["Go on home. I'm all right. I'll not be long. I mean it this time.", "Not yet. You go on. Leave the light on for me."],
    &["I'm with people. Go home.", "I'll come when I come."],
    &["Five minutes. Is that five? Go on, you go ahead.", "Mm? Tell them I'm on my way."],
    &["Who sent you? Get out of here. People are looking.", "I don't have to be fetched by a kettle."],
];

#[cfg(test)]
mod tests {
    use super::super::berth::tests::go_on;
    use super::super::made::tests::{corner, one};
    use super::super::mind::Errand;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::style::{HEARTH, METRO};
    use crate::droid::Class;
    use crate::genome::Temper;

    fn of_mind(s: &mut Society, id: Id, f: impl Fn(&mut Temper)) {
        s.p_mut(id).pheno();
        let ph = s.p_mut(id).pheno.as_mut().map(std::sync::Arc::make_mut).expect("everybody has a nature");
        f(&mut ph.temper);
    }
    /// Somebody grown in the same town, with a door of their own, and one of these in the hall. `warm`: to whom it is somebody; and otherwise it is not.
    fn a_house(s: &mut Society, c: Class, warm: bool) -> (Id, Id) {
        let id = one(s, c);
        let town = s.p(id).town;
        // (somebody with a household: whoever lives over a shop has none that it could belong to)
        let keeps_house = |q: &Person| q.home.is_some_and(|h| crate::civ::arch::ARCHES[s.arch((h.town, h.lot)) as usize].cat == crate::civ::arch::Cat::Home);
        let who = s.people.iter().skip(20).filter(|q| q.alive() && !q.made() && q.adult(&s.clock) && q.home.is_some() && q.role != Role::Stock && !q.role.law() && q.partner == 0 && q.children.is_empty() && q.town == town && !s.is_away(q.id)).min_by_key(|q| (!keeps_house(q), q.id)).expect("somebody like that").id;
        s.give_android(id, who);
        let k = if warm { (0.95, 0.9, 0.8, 0.1) } else { (0.05, 0.2, 0.2, 0.9) };
        of_mind(s, who, |t| (t.empathy, t.agree, t.open, t.aggro, t.neuro) = (k.0, k.1, k.2, k.3, 0.4));
        let now = s.clock.t;
        let q = s.p_mut(who);
        (q.culture, q.coins) = (METRO, 300.0);
        q.tags.clear();
        let t = q.tie_mut(id, now);
        (t.like, t.known) = if warm { (0.75, 0.8) } else { (-0.3, 0.5) };
        let q = s.p_mut(id);
        let t = q.tie_mut(who, now);
        (t.like, t.trust, t.fear, t.known) = if warm { (0.7, 0.7, 0.0, 0.8) } else { (-0.2, -0.2, 0.3, 0.8) };
        let d = q.droid.as_deref_mut().expect("made");
        (d.govern, d.dread, d.charge) = (0.6, 0.3, 1.0);
        (id, who)
    }

    /// It asks not to be put out at night. Whoever thinks of it as somebody says yes, nearly every time, and does not; and whoever does not says what such people say. Both of the two know
    /// afterwards that it has asked; and it has learnt something about them, either way.
    #[test]
    fn it_asks_and_they_say_what_they_say() {
        for warm in [true, false] {
            let mut s = corner();
            let (id, who) = a_house(&mut s, Class::Nandroid, warm);
            let mut r = Rng::new(4);
            let was = s.p(id).tie(who).map_or(0.0, |t| t.trust);
            let mut yes = 0;
            for _ in 0..20 {
                yes += s.is_asked_for(id, who, Boon::Light, &mut r) as i32;
                s.clock.t += 2.0 * DAY;
            }
            let trust = s.p(id).tie(who).map_or(0.0, |t| t.trust);
            eprintln!("warm: {warm}: {yes} of twenty, and trust from {was:.2} to {trust:.2}");
            assert!(if warm { yes >= 15 && trust > was && s.puts_it_out(who, id) < 0.05 } else { yes <= 4 && trust < was }, "{yes} {was} {trust}");
            assert!([id, who].iter().all(|i| s.p(*i).memory.iter().any(|m| m.act == Deed::Begged && m.by == id && m.note == Boon::Light.told())));
        }
    }

    /// One that lacks an arm has something to ask; one that is whole, and is left on, has not. And it asks whoever it trusts, and not whoever it is afraid of.
    #[test]
    fn it_only_asks_for_what_it_wants() {
        let mut s = corner();
        let (id, who) = a_house(&mut s, Class::Nandroid, true);
        s.p_mut(id).need.company = 0.9;
        s.p_mut(id).droid.as_mut().expect("made").govern = 0.9;
        assert!(s.would_ask(id, who).is_none_or(|p| p.0 == Boon::Papers), "{:?}", s.would_ask(id, who));
        s.p_mut(id).droid.as_mut().expect("made").take(Seat::ArmL);
        let (p, w) = s.would_ask(id, who).expect("it has only one arm");
        assert_eq!(p, Boon::Mend);
        let now = s.clock.t;
        let t = s.p_mut(id).tie_mut(who, now);
        (t.trust, t.like, t.fear) = (-0.5, -0.4, 0.9);
        assert!(s.would_ask(id, who).is_none_or(|q| q.1 < 0.4 * w));
    }

    /// Somebody lies awake, and gets up, and tears its papers up: not tonight, and not next week, but in a house like that some night or other. In another sort of house never.
    #[test]
    fn some_night_or_other() {
        for warm in [true, false] {
            let mut s = corner();
            let (id, who) = a_house(&mut s, Class::Fembot, warm);
            let mut r = Rng::new(11);
            let mut nights = 0;
            while nights < 2500 && s.p(id).droid.as_ref().is_some_and(|d| d.owner == who) {
                s.between_the_two(id, who, &mut r);
                nights += 1;
                s.clock.t += DAY;
            }
            let free = s.p(id).droid.as_ref().is_some_and(|d| !d.owned() && d.past.iter().any(|p| p.what == Change::Freed && p.by == who));
            eprintln!("warm: {warm}: {}", if free { format!("free after {nights} nights") } else { "somebody's to the end".into() });
            assert_eq!(free, warm);
            assert!(!warm || nights > 1 && s.p(who).journal.iter().any(|n| n.text.contains("papers")));
        }
    }

    /// It says no to somebody, and again, and again. There are those who let it be; and there are those who go to the works with it. When it comes back from there it does as it is told, and it is a little
    /// further off from them than it was. And in another house somebody has the same thing turned the other way, because they would like to know what it would say.
    #[test]
    fn a_plate_at_the_back_of_its_neck() {
        for warm in [false, true] {
            let mut s = corner();
            let (id, who) = a_house(&mut s, Class::Basic, warm);
            (s.p_mut(id).droid.as_mut().expect("made").govern, s.p_mut(id).droid.as_mut().expect("made").dread) = if warm { (0.95, 0.0) } else { (0.02, 0.4) };
            let l = s.bench_for(id, A_TURN).expect("somebody who knows about such things");
            let (was, before) = (s.would_do_it(who, id, Order::Off), s.does_as_told(who, id));
            let mut r = Rng::new(9);
            let mut nights = 0;
            while nights < 900 && !s.works.wants.get(&who).is_some_and(|w| matches!(w.aim, Aim::Curb | Aim::Ease)) {
                s.works.wants.remove(&who);
                if !warm {
                    s.balked(who, id, Order::Off);
                } else if r.chance(s.would_let_it_out(who, id)) {
                    s.means_to_turn(who, id, false).expect("it is theirs");
                }
                nights += 1;
                s.clock.t += DAY;
            }
            let w = s.works.wants.get(&who).copied().expect("somebody has thought of it");
            assert_eq!((w.aim, w.whom), (if warm { Aim::Ease } else { Aim::Curb }, id));
            assert_eq!(s.where_about_parts(who).map(|q| q.1), Some(id));
            let (coins, trust) = (s.p(who).coins, s.p(id).tie(who).map_or(0.0, |t| t.trust));
            let e = s.entry(l);
            s.p_mut(id).at = e;
            let d = s.about_a_part(who, Some(l)).expect("it is done while one waits");
            let (after, now) = (s.does_as_told(who, id), s.p(id).tie(who).map_or(0.0, |t| t.trust));
            eprintln!("warm: {warm}: after {nights} nights, {}, for {:.0} coins; does as it is told {before:.2} and then {after:.2}; trust {trust:.2} and then {now:.2}", d.what, coins - s.p(who).coins);
            assert!(s.p(who).coins < coins && s.p(id).journal.iter().any(|n| n.text.contains("the plate")));
            if warm {
                assert!(now > trust && s.p(id).droid.as_ref().is_some_and(|d| d.govern < 0.5));
            } else {
                assert!(!was && now < trust && after > before + 0.3 && s.p(id).droid.as_ref().is_some_and(|d| d.govern > 0.9));
            }
        }
    }

    /// Whoever had it is dead. If they were fond of it there may be an envelope; and whoever was not leaves it with the chairs.
    #[test]
    fn an_envelope_with_its_name_on_it() {
        let mut s = corner();
        let (id, who) = a_house(&mut s, Class::Nandroid, true);
        s.p_mut(who).tie_mut(id, 0.0).like = 1.0;
        s.die(who, "old age", 0);
        let read = |s: &Society, id: Id| s.p(id).journal.iter().any(|n| n.text.contains("in two pieces"));
        assert!(s.p(id).droid.as_ref().is_some_and(|d| !d.owned()) && read(&s, id), "she had been with them for eleven years");
        let (id, who) = a_house(&mut s, Class::Basic, false);
        s.die(who, "old age", 0);
        assert!(!read(&s, id) && s.p(id).droid.as_ref().is_some_and(|d| d.owned() && d.owner != who));
    }

    /// One in the morning, and the bed has not been slept in. It gets its coat. It finds them where they are, and asks; and they come home with it, or it goes home by itself. It does not ask
    /// twice in one night.
    #[test]
    fn it_goes_and_looks_for_them() {
        let mut s = corner();
        let (id, who) = a_house(&mut s, Class::Nandroid, true);
        s.p_mut(id).tie_mut(who, 0.0).like = 1.0;
        s.clock.t = (s.clock.t / DAY).floor() * DAY + DAY + 1.0 * HOUR;
        let (now, town) = (s.clock.t, s.p(who).town);
        let h = s.p(who).home.map(|h| (h.town, h.lot)).expect("a door of their own");
        let pub_ = s.towns[town as usize].uses[Goal::Drinkup as usize].iter().map(|l| (town, *l)).find(|l| *l != h).expect("somewhere to go of an evening");
        let (at, bar) = (s.p(who).at, s.entry(pub_));
        s.drop_errand(who);
        s.set(who, Errand { goal: Goal::Drinkup, lot: Some(pub_), spot: u16::MAX, with: 0, set_out: now - 100.0, arrive: now - 60.0, until: now + 200.0, from: at, to: bar, why: String::new(), task: 0, haste: false });
        (s.p_mut(who).body.drunk, s.p_mut(who).need.sleep) = (0.7, 0.2);
        let door = s.entry(h);
        // (inside, and not on the step)
        let lot = &s.land.towns[h.0 as usize].lots[h.1 as usize];
        let inside = lot.spots.first().map_or(door, |q| q.at);
        s.p_mut(id).at = inside;
        assert!(s.out_late(who) && s.land.lot_at(inside[0].floor() as i32, inside[2].floor() as i32) == Some(h));
        s.drop_errand(id);
        assert!(s.wonders_where_they_are(id).is_some(), "it is one in the morning");
        s.next(id);
        let e = s.errands[id as usize].clone().expect("it is off");
        assert!(e.with == who && e.why.contains("not in"), "{}", s.status(id));
        s.advance(now + 150.0);
        let been = |s: &Society| s.p(id).memory.iter().filter(|m| m.act == Deed::Begged && m.note == TO_COME_HOME).count();
        assert_eq!(been(&s), 1, "{}; {}", s.status(id), s.status(who));
        let came = s.p(who).memory.iter().any(|m| m.act == Deed::Kind && m.by == id);
        eprintln!("they {}: {}; and it is {}", if came { "came" } else { "did not come" }, s.status(who), s.status(id));
        assert!(!came || s.errands[who as usize].as_ref().is_some_and(|e| e.lot == Some(h)));
        assert!(s.wonders_where_they_are(id).is_none());
    }

    /// The same where it can be seen: it stands before them, and says what the time is; and they say something to that.
    #[test]
    fn come_home() {
        let mut st = Stage::new(world(5), floor());
        let (id, who) = a_house(&mut st.soc, Class::Nandroid, true);
        st.soc.clock.t = (st.soc.clock.t / DAY).floor() * DAY + DAY + 1.0 * HOUR;
        let now = st.soc.clock.t;
        st.soc.drop_errand(who);
        st.soc.errands[who as usize] = Some(Errand { goal: Goal::Stroll, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 1e5, from: [5.0, 64.0, 5.0], to: [5.0, 64.0, 5.0], why: String::new(), task: 0, haste: false });
        let out = st.soc.errands[who as usize].clone();
        st.put_here(who, Vec3::new(5.0, 64.0, 5.0));
        st.put_here(id, Vec3::new(8.0, 64.0, 5.0));
        // (they have not thought of anywhere else to go in the meantime, and it need not look for them)
        st.soc.errands[who as usize] = out.clone();
        st.soc.errands[id as usize] = out;
        let q = st.soc.p_mut(id);
        q.told = Some(Box::new(Told { by: id, what: Order::Fetch(who), when: now, at: [5.0, 64.0, 5.0], words: String::new(), tries: 1 }));
        if let Some(a) = st.get_mut(who) {
            (a.plan, a.arrived) = ([Step::Wait(900.0)].into(), true);
        }
        st.get_mut(id).expect("there").plan = [Step::Near { who, gap: 1.2, pace: Pace::Walk }, Step::Tells { who, what: Order::Fetch(who) }, Step::Wait(500.0)].into();
        // (there is no kitchen that it longs for, and it has nothing on its mind but this)
        (st.soc.p_mut(id).home, st.soc.p_mut(id).post) = (None, None);
        st.get_mut(id).expect("there").arrived = true;
        let mut words = vec![];
        // (they may have something to say to it themselves, before it gets a word in)
        for _ in 0..120 {
            go_on(&mut st, 0.5);
            words.extend(st.events.drain(..).filter_map(|e| if let Event::Say { who, text, .. } = e { Some((who, text)) } else { None }));
            if words.iter().any(|w| w.0 == id) && words.iter().any(|w| w.0 == who) {
                break;
            }
        }
        eprintln!("{words:?}");
        assert!(words.iter().any(|w| w.0 == id) && words.iter().any(|w| w.0 == who), "{who}: {words:?}, {:?}, {}, {:?}", st.soc.p(who).role, st.soc.p(who).name(), st.get(who).map(|a| (a.act, a.plan.clone(), a.react)));
        let came = st.soc.p(who).memory.iter().any(|m| m.act == Deed::Kind && m.by == id);
        assert_eq!(came, st.get(id).is_some_and(|a| a.react == React::Follow { who }), "{:?}", st.get(id).map(|a| a.react));
    }

    /// Whoever is afraid of them would not have one for nothing; whoever is alone, and is not, gives good money; and nobody parts with what is not theirs.
    #[test]
    fn who_would_have_it() {
        let mut s = corner();
        let (id, who) = a_house(&mut s, Class::Nandroid, true);
        let other = s.people.iter().skip(20).find(|q| q.alive() && !q.made() && q.adult(&s.clock) && q.home.is_some() && q.role != Role::Stock && q.id != who && q.town == s.p(who).town).expect("somebody else").id;
        of_mind(&mut s, other, |t| (t.empathy, t.agree, t.open, t.aggro, t.neuro) = (0.5, 0.5, 0.1, 0.4, 0.95));
        s.p_mut(other).culture = HEARTH;
        s.p_mut(other).tags = vec!["superstitious".into()];
        s.p_mut(other).coins = 4000.0;
        assert!(s.would_have_it(other, id, 0.0).unwrap_err().contains("in the house"));
        s.p_mut(other).culture = METRO;
        s.p_mut(other).tags.clear();
        of_mind(&mut s, other, |t| (t.empathy, t.agree, t.open, t.aggro, t.neuro) = (0.9, 0.8, 0.8, 0.1, 0.3));
        s.p_mut(other).need.company = 0.05;
        let worth = s.p(id).droid.as_ref().map_or(0.0, |d| d.worth());
        assert!(s.would_have_it(other, id, worth * 0.9).is_ok() && s.would_have_it(other, id, worth * 3.0).is_err());
        assert!(s.hands_it_over(other, id, who, 1.0).is_err());
        assert_eq!(s.hands_it_over(who, id, other, 0.0), Ok(()));
        assert!(s.p(id).droid.as_ref().is_some_and(|d| d.owner == other) && s.p(other).memory.iter().any(|m| m.act == Deed::Gift && m.by == who));
    }

    /// Three towns, and nobody looks, and nobody has arranged anything. In nine days some of theirs have been put out for the night and were on again in the morning; some have been along to the shops, some
    /// have waited outside a door, some were sent round with a word, and have said it; one or the other has said no; and there are those who have asked for something, and had an answer.
    #[test]
    fn it_goes_on_by_itself() {
        let mut s = corner();
        let t0 = s.clock.t;
        let mut n: std::collections::BTreeMap<&str, usize> = Default::default();
        let mut had: std::collections::BTreeSet<(Id, i64, &str)> = Default::default();
        while s.clock.t < t0 + 9.0 * DAY {
            let to = s.clock.t + 20.0;
            s.advance(to);
            for (id, t) in s.people.iter().skip(2).filter_map(|q| Some((q.id, q.told.as_deref()?))) {
                let k = match t.what { Order::Along => "along", Order::Stay => "to wait outside", Order::Say(_) => "with a word", Order::Food => "for food", Order::Fill => "to fill up", Order::Off => "put out", Order::Fetch(_) if t.by == id => "gone to look for them, unasked", Order::Fetch(_) => "to fetch somebody", _ => "something else" };
                if had.insert((id, t.when as i64, k)) {
                    *n.entry(k).or_default() += 1;
                }
            }
        }
        let theirs = s.people.iter().skip(2).filter(|q| q.alive() && q.droid.as_ref().is_some_and(|d| d.owner > PLAYER)).count();
        let all = |f: &dyn Fn(&Memory) -> bool| s.people.iter().skip(2).filter(|q| q.made()).flat_map(|q| q.memory.iter().filter(|m| m.by == q.id && m.when > t0)).filter(|m| f(m)).count();
        let (asked, given, no) = (all(&|m| m.act == Deed::Begged && m.note != TO_COME_HOME), all(&|m| m.act == Deed::Begged && m.note != TO_COME_HOME && m.feel > 0.0), all(&|m| m.act == Deed::Balked));
        let woken = s.people.iter().skip(2).filter_map(|q| q.droid.as_ref()).flat_map(|d| d.past.iter()).filter(|p| p.what == Change::Woken && p.by > PLAYER && p.when > t0).count();
        let still = s.people.iter().skip(2).filter(|q| q.alive() && q.droid.as_ref().is_some_and(|d| d.owner > PLAYER && !d.on)).count();
        eprintln!("nine days of {theirs} that belong to somebody: {n:?}; on again by somebody's hand {woken}, and dark now {still}; asked for something {asked}, and had it {given}; said no {no}");
        for q in s.people.iter().skip(2).filter(|q| q.made() || q.outlook.is_some()) {
            for x in q.journal.iter().filter(|x| x.when > t0 && ["came round with a word", "asked them", "tore them up", "did not find them"].iter().any(|k| x.text.contains(k))).take(1) {
                eprintln!("    {} ({}): {}", q.given, if q.made() { "made" } else { "born" }, x.text);
            }
        }
        for k in ["along", "with a word", "put out"] {
            assert!(n.get(k).is_some_and(|c| *c > 0), "{k}: {n:?}");
        }
        assert!(woken > 0 && asked > 0 && still * 4 < theirs, "{woken} {asked} {still} of {theirs}");
    }

    /// Every one of them can say it, and everybody has an answer, with nothing left in braces.
    #[test]
    fn there_are_words_for_that_as_well() {
        let whole = |l: &str| l.ends_with(['.', '?', '!']) && !l.replace("{who}", "").replace("{part}", "").replace("{name}", "").replace("{hour}", "").contains(['{', '}']) && !l.contains("machine");
        for p in [Boon::Light, Boon::Mend, Boon::Out(7), Boon::Papers] {
            for v in asking(p) {
                assert!(!v.is_empty() && v.iter().all(|l| whole(l) && (matches!(p, Boon::Out(_)) || !l.contains("{who}"))), "{p:?}: {v:?}");
            }
        }
        for v in GRANTED.iter().chain(&DENIED).chain(&COMES).chain(&STAYS_OUT) {
            assert!(v.len() > 1 && v.iter().all(|l| whole(l) && !l.contains('{')), "{v:?}");
        }
        assert!(LATE.iter().all(|v| v.len() > 1 && v.iter().all(|l| whole(l))));
        assert!(CALLED.iter().all(|c| ROWS.iter().any(|r| r.name == c.1)), "a job that is not in the table");
    }
}
