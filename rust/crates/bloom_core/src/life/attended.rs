//! What it is to have been put somewhere.
//!
//! A head thinks, sees and speaks wherever it is, so it has been found that one may as well make use of it. Whoever is in a street
//! lamp sees to the light; whoever is in a signal says who may cross; the one in the till knows what everything costs and who was
//! in on Thursday. It is not much. It is what there is, and it is never over: they do not sleep, nobody relieves them, and they
//! know who it was that put them there.
//!
//! So this has two parts. What they do there, and what comes of it for everybody else: the lamp is lit or it is not. And what it
//! does to them: they talk to whoever passes, and to whoever is on the shelf beside them; they call out, beg, bargain, sing; and
//! in the end they go quiet. (What other people do about it is in `finders.rs`, and how they came to be there in `comedown.rs`.)
//!
//! Whether anybody is looking makes no difference to any of it. Near the player it is done by hand, and out of sight by
//! arithmetic, and it comes to the same.

use super::doing::{After, Wish};
use super::estate::Place;
use super::live::*;
use super::person::*;
use super::plaint::{self, Cue};
use super::society::Society;
use super::stage::*;
use super::talk::Topic;
use super::whose::Whose;
use crate::civ::own::machina;
use crate::droid::Berth;
use crate::rng::{hash, hash01, Rng};
use crate::time::HOUR;
use crate::world::berths::{self, Trade};
use crate::world::chunk::Reader;
use crate::world::props::{p, Prop};
use glam::{Quat, Vec3};

/// Below what height of the sun somebody in a lamp thinks it dark enough. (Not everybody thinks so at the same moment.)
const DUSK: f32 = 0.07;
/// How far off one can make out, from a shelf, who is going past.
const FAR: f32 = 26.0;

/// What somebody in a signal has decided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Signal {
    pub at: Vec3,
    /// people may cross, and whatever has wheels waits
    pub cross: bool,
    /// nothing is coming, and nobody waits: the road is anybody's
    pub rest: bool,
    pub until: f32,
}

// ---------------------------------------------------------------------------------------- what they are to a place

impl Society {
    /// What somebody does where they have been put.
    pub fn trade_there(&self, id: Id) -> Option<Trade> {
        let q = self.p(id);
        let d = q.droid.as_ref().filter(|_| q.alive())?;
        if !matches!(d.berth, Berth::Set(..)) {
            return None;
        }
        q.perch.as_ref()?.kind.and_then(berths::trade_of)
    }
    /// Those in a house who are there for such a thing, and are awake to do it.
    pub fn attendants(&self, l: Place, t: Trade) -> impl Iterator<Item = Id> + '_ {
        self.present(l).filter(move |i| self.p(*i).wakeful() && self.trade_there(*i) == Some(t))
    }
    /// Is there somebody in the till? Then one can be served, whoever has gone home.
    pub fn minds_the_till(&self, l: Place) -> bool {
        self.attendants(l, Trade::Till).next().is_some()
    }
    /// And is there somebody among the files who knows where everything is written down?
    pub(super) fn keeps_the_files(&self, l: Place) -> bool {
        self.attendants(l, Trade::Reckon).next().is_some()
    }
    /// Those in a house who have eyes, and cannot look the other way.
    pub fn always_there(&self, l: Place) -> Vec<Id> {
        self.present(l).filter(|i| self.p(*i).wakeful() && self.trade_there(*i).is_some_and(|t| t.work() || t == Trade::Show)).take(6).collect()
    }
    /// Whoever is in the nearest question post, for somebody who does not know the way.
    pub(super) fn whom_to_ask(&self, id: Id) -> Option<Id> {
        let at = self.p(id).at;
        let far = |i: Id| { let a = self.p(i).at; (a[0] - at[0]).hypot(a[2] - at[2]) };
        self.heads.seated().filter(|i| self.p(*i).wakeful() && self.trade_there(*i) == Some(Trade::Answer)).map(|i| (far(i), i)).filter(|v| v.0 < 160.0).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|v| v.1)
    }
    /// Somebody whom one would go to see, and who is nowhere that has a door to it: up in a lamp, or in a post on the corner. Where one
    /// stands to talk to them. (Whoever has got to know them knows where that is. They have not gone anywhere since.)
    pub(super) fn up_in_a_lamp(&self, id: Id, who: Id) -> Option<(Id, [f32; 3])> {
        let (q, o) = (self.p(id), self.p(who));
        let out = o.wakeful() && o.prone() && matches!(o.droid.as_ref()?.berth, Berth::Set(..)) && q.tie(who)?.known > 0.15;
        let (x, z) = (o.at[0].floor() as i32, o.at[2].floor() as i32);
        if !out || self.land.lot_at(x, z).is_some() || self.land.town_at(x, z).is_none_or(|t| t.place != q.town) {
            return None;
        }
        let f = dir_of(o.yaw) * 1.1;
        let (x, z) = (o.at[0] + f.x, o.at[2] + f.z);
        Some((who, [x, self.land.level(x, z), z]))
    }
    /// Is somebody in that lamp, awake, and is it dark enough for them? (A signal burns by day as well.)
    pub(super) fn seen_to(&self, prop: u32) -> bool {
        self.whoever_is_in(prop).into_iter().any(|(_, i)| self.p(i).wakeful() && (self.trade_there(i) == Some(Trade::Signal) || self.clock.sun_height() < DUSK))
    }
    pub(crate) fn bells_looked_into(&self) -> Vec<u32> {
        let mut v: Vec<u32> = self.heads.looked.iter().copied().collect();
        v.sort_unstable();
        v
    }
    pub(crate) fn look_into_bells(&mut self, v: Vec<u32>) {
        self.heads.looked = v.into_iter().collect();
    }

    /// One line on what it is like for somebody who has been put somewhere, for whoever asks what they are doing.
    pub(super) fn how_it_is_with(&self, id: Id) -> String {
        let q = self.p(id);
        let Some(d) = &q.droid else { return q.doing.text().into() };
        let long = q.perch.as_ref().filter(|k| k.since > 0.0).map(|k| plaint::spell((self.clock.t - k.since).max(0.0), &self.clock));
        let whole = if let Some(q) = d.block() { q.how.left() } else if d.torso.is_some() { "what is left is a head on a trunk" } else { "there is only a head left" };
        if !d.on {
            return format!("dark: {}", if d.charge <= 0.0 { "there is nothing left in the cell" } else { "somebody has found the switch" });
        }
        let quiet = q.perch.as_ref().map_or(0.0, |k| k.mute);
        let talk = if quiet > 0.7 { ", and has stopped asking" } else if quiet > 0.35 { ", and asks less often than at first" } else { "" };
        match d.berth {
            Berth::Set(..) => {
                let t = self.trade_there(id);
                let what = t.map_or("waits", |t| t.says());
                format!("{what}{}{talk}", long.map_or(String::new(), |l| format!(", and has done for {l}")))
            }
            Berth::Held(w) => format!("in the hands of {}: {whole}", if w == PLAYER { "you".into() } else { self.p(w).given.clone() }).replace("the hands of you", "your hands"),
            Berth::Bagged(w) => format!("in {} bag, where it is dark", if w == PLAYER { "your".to_string() } else { format!("{}'s", self.p(w).given) }),
            Berth::Rig(v, _) => format!("on {}: {whole}", self.fleet.get(v).map_or("something with wheels".to_string(), |v| if v.owner == PLAYER { format!("your {}", v.spec().name) } else { format!("somebody's {}", v.spec().name) })),
            Berth::Line(..) => self.where_it_hangs(id).unwrap_or_else(|| "in the scrap works".into()),
            Berth::Wrought(n) => self.how_it_is_in(n),
            Berth::Free => {
                let l = self.land.lot_at(q.at[0].floor() as i32, q.at[2].floor() as i32);
                let home = l.is_some() && l == q.home.map(|h| (h.town, h.lot));
                format!("{}: {whole}{talk}", if home { "stands where it was put down" } else if l.is_some() { "lies in somebody else's house" } else { "lies where it was dropped" })
            }
        }
    }
    /// How much further a day's work goes in a house where somebody is in the terminal who can add up: 1, and up to an eighth more.
    pub(super) fn reckoned(&self, l: Place) -> f32 {
        1.0 + self.attendants(l, Trade::Reckon).take(2).map(|i| 0.10 * self.p(i).droid.as_ref().map_or(0.0, |d| d.head.sound())).sum::<f32>().min(0.13)
    }

    /// It is kept there from now on: among the people of that place, wherever it was before.
    pub(super) fn kept_at(&mut self, id: Id, l: Place) {
        if self.land.towns.get(l.0 as usize).is_none_or(|t| l.1 as usize >= t.lots.len()) || !self.p(id).made() {
            return;
        }
        let from = self.p(id).town;
        if self.p(id).post.is_some_and(|w| (w.town, w.lot) != l) {
            self.leave_post(id);
        }
        if from != l.0 {
            self.towns[from as usize].folk.retain(|x| *x != id);
            self.towns[l.0 as usize].folk.push(id);
        }
        let p = self.p_mut(id);
        (p.town, p.home) = (l.0, Some(Post { town: l.0, lot: l.1, spot: u16::MAX }));
    }

    // ------------------------------------------------------------------------------------ hours

    /// So many hours have gone by for somebody who has not been anywhere. Who was there, what was said, and what they make of it.
    /// (Near the player all of this has been done aloud, and only what is left of it is reckoned here.)
    pub(super) fn sits_there(&mut self, id: Id) {
        let now = self.clock.t;
        let q = self.p(id);
        let Some(d) = q.droid.as_ref().filter(|_| q.prone() && q.wakeful()) else { return };
        let (berth, seen) = (d.berth, q.perch.as_ref().map_or(0.0, |k| k.seen));
        let hours = if seen > 0.0 { ((now - seen) / HOUR).clamp(0.0, 12.0) as f32 } else { 0.0 };
        let (at, trade, watched) = (q.at, self.trade_there(id), self.live.contains(&id));
        self.p_mut(id).perch_mut().seen = now;
        if hours < 0.02 {
            return;
        }
        let ph = self.p_mut(id).pheno();
        let mut r = Rng::new(hash(self.seed, &[id as i64, now as i64, 0x5175]));
        // ---- who goes past in an hour
        let hour = self.clock.hour();
        let day = (7.5..21.5).contains(&hour);
        let l = self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32);
        let folk: Vec<Id> = l.map(|l| self.present(l).filter(|i| *i != id && !self.p(*i).prone()).take(6).collect()).unwrap_or_default();
        let busy = match (berth, l) {
            (Berth::Bagged(_) | Berth::Line(..), _) => 0.0,
            (Berth::Held(_), _) => 1.0,
            (Berth::Rig(..), _) => 0.6,
            // (whoever has them about them has a word for them now and then; and in a drawer there is nobody)
            (Berth::Wrought(n), _) => if self.page(n).is_some_and(|w| w.last.1 != 0) { 0.45 } else { 0.0 },
            (_, Some(_)) => (folk.len() as f32 * 0.35).min(1.2),
            // (in the street)
            _ if self.land.town_at(at[0] as i32, at[2] as i32).is_some() => if day { 0.9 } else { 0.18 },
            _ => 0.01,
        };
        let asked = match trade { Some(t) if t.spoken_to() => 1.6, Some(Trade::Light | Trade::Signal) => 0.7, Some(Trade::Show) => 0.5, Some(_) => 0.25, None => 0.45 };
        let mute = self.p(id).perch.as_ref().map_or(0.0, |k| k.mute);
        let words = !watched && r.chance(1.0 - (-busy * asked * hours * (1.0 - 0.6 * mute)).exp());
        // ---- and whoever is on the same shelf has as little to do
        let mates: Vec<Id> = if let Berth::Set(q, _) = berth { self.whoever_is_in(q).into_iter().map(|v| v.1).filter(|i| *i != id && self.p(*i).wakeful()).collect() } else { vec![] };
        let mate = (!watched && !mates.is_empty() && r.chance((0.30 * hours * (1.0 - mute)).min(0.9))).then(|| *r.pick(&mates));
        if let Some(m) = mate {
            self.meet(id, m, hours.min(1.0) * 0.5);
        }
        if let Some(w) = folk.first().copied().filter(|w| words && !self.live.contains(w)) {
            self.meet(id, w, 0.12);
        }
        // ---- what comes of it
        let said = words || mate.is_some();
        let work = trade.is_some_and(|t| t.work());
        let fright = l.is_some_and(|l| machina::unmakes(self.drawn(l))) && trade == Some(Trade::Wait);
        let quiet = self.p(id).perch.as_ref().map_or(0.0, |k| k.quiet);
        let p = self.p_mut(id);
        let k = p.perch_mut();
        if said {
            (k.quiet, k.mute) = (0.0, (k.mute - 0.03).max(0.0));
        } else {
            k.quiet += hours;
            // a day of it one can bear; a week of it changes people. Those who need them most give up last, and altogether
            if k.quiet > 30.0 {
                k.mute = (k.mute + hours * 0.0022 * (1.0 + 0.4 * ph.temper.neuro - 0.3 * ph.temper.extra).clamp(0.3, 2.0)).min(0.96);
            }
        }
        if work {
            let n = busy * hours * if matches!(trade, Some(Trade::Till | Trade::Signal)) { 9.0 } else { 2.5 };
            k.done = k.done.saturating_add(n.floor() as u32 + r.chance(n.fract()) as u32);
        }
        if said { p.need.add("company", 0.05 + 0.10 * hours.min(2.0)) }
        if work { p.need.add("purpose", 0.05 * hours) }
        if fright {
            // (one can see the belt from there)
            p.need.safety = (p.need.safety - 0.012 * hours).max(0.15);
        } else {
            p.need.safety = (p.need.safety + 0.02 * hours).min(1.0);
        }
        if quiet > 100.0 {
            p.need.fun = (p.need.fun - 0.02 * hours).max(0.0);
        }
    }
}

// ---------------------------------------------------------------------------------------- in sight

impl Stage {
    /// Said aloud, by somebody whose turn it is just now.
    pub(super) fn cries(&mut self, a: &mut Live, c: Cue, to: Id, loud: f32) {
        if !self.soc.p(a.id).alive() || !self.soc.p(a.id).wakeful() {
            return;
        }
        let mut text = plaint::line(&self.soc, a.id, to, c, &mut a.rng);
        for _ in 0..3 {
            if a.say.as_ref().is_none_or(|l| l.text != text) { break }
            text = plaint::line(&self.soc, a.id, to, c, &mut a.rng);
        }
        self.speak(a, to, text, loud);
        if to != 0 {
            a.focus = Focus { at: a.eye(), who: to, pull: 1.0, until: self.time + 2.4 };
        }
    }
    /// The same, for whoever is not at hand.
    pub(super) fn cues(&mut self, id: Id, c: Cue, to: Id) {
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        self.cries(&mut a, c, to, match c { Cue::Kicked | Cue::Thrown | Cue::Dropped | Cue::Warns | Cue::Stolen => 0.95, Cue::Mutter | Cue::Sing => 0.25, _ => 0.5 });
        self.live[i] = Some(a);
    }

    // ------------------------------------------------------------------------------------ what is done to them

    /// Kicked, or thrown. There is somebody in there: they know who it was, and so does everybody who saw it.
    /// `worse`: there is something to show for it.
    pub(super) fn done_to(&mut self, by: Id, id: Id, c: Cue, hard: f32, worse: bool) {
        let at = self.get(id).map_or_else(|| self.stands_at(by), |a| a.pos);
        let seen = self.onlookers(&[by, id]);
        let (now, town) = (self.soc.clock.t, self.soc.p(id).town);
        let awake = self.soc.p(id).wakeful();
        if let Some(a) = self.get_mut(id) {
            a.chat = None;
            a.feel("fear", 0.45);
            a.feel("pain", (hard * 0.06).min(0.7));
            a.feel("surprise", 0.6);
        }
        if by != 0 {
            let known = self.soc.p(id).memory.iter().any(|m| m.act == Deed::Hit && m.by == by && (m.when - now).abs() < 20.0);
            if !known {
                self.soc.deed(Deed::Hit, by, id, town, None, String::new());
                // (one law for it, whether it was a boot or a fist)
                self.soc.wrong_iron(Deed::Hit, by, id, worse, at.into(), &seen);
            } else {
                if worse && self.soc.whose(id) != Whose::Own {
                    self.soc.to_be_paid_for(Deed::Hit, by, id, at.into(), &seen);
                }
                let t = self.soc.p_mut(id).tie_mut(by, now);
                (t.like, t.fear) = ((t.like - 0.12).max(-1.0), (t.fear + 0.12).min(1.0));
            }
        }
        if awake {
            self.cues(id, c, by);
            self.brain.stir(id, "Somebody has laid hands on you.");
        }
        // everybody in the street makes up their mind about it, as about anything else that is done to one of them (`spark`)
        self.bystanders(id, by, at);
        for w in seen.into_iter().take(6) {
            self.sees_it_done(w, by, id);
        }
    }
    /// And those whom nobody in the street would have thought of: whoever is on the same shelf, and whoever was busy with something else and
    /// has looked up. Some laugh, and some say something. Those who were made do not look away.
    fn sees_it_done(&mut self, w: Id, by: Id, id: Id) {
        if self.get(w).is_some_and(|a| a.spark.saw.iter().any(|s| s.0 == id && s.1 > self.time)) {
            return;
        }
        let q = self.soc.p(w);
        let ph = q.nature();
        let t = &ph.temper;
        let (made, prone) = (q.made(), q.prone());
        // (whoever is one of them need not be asked what they make of it)
        let warm = if made { 0.0 } else { super::clockwork::regard(&self.soc, w, Some(id)).0 };
        let care = 0.38 + 0.35 * warm + 0.39 * q.tie(id).map_or(0.0, |t| t.like) - 0.4 * q.tie(by).map_or(0.0, |t| t.like + t.fear) + if made { 0.5 } else { 0.0 };
        let hard = 0.62 * (t.aggro - 0.45) - 0.68 * warm;
        let grown = q.adult(&self.soc.clock);
        let secs = self.rng.range(0.4, 1.4);
        if let Some(a) = self.get_mut(w) {
            a.focus = Focus { at: a.eye(), who: id, pull: 1.2, until: a.focus.until.max(0.0) };
            a.feel(if care > 0.2 { "anger" } else { "surprise" }, 0.25 + 0.3 * care.clamp(0.0, 1.0));
            if made {
                a.feel("fear", 0.35);
            }
        }
        let topic = if prone { return } else if care > 0.35 { Topic::Shock } else if hard > 0.7 && grown && !made { Topic::Laugh } else { return };
        self.mail.push((w, Msg::Say { from: by, topic, secs }));
    }

    /// Somebody has hold of them.
    pub(super) fn taken_up(&mut self, by: Id, id: Id, from: Berth) {
        let now = self.soc.clock.t;
        let at = self.get(id).map_or_else(|| self.stands_at(by), |a| a.pos);
        let trade = self.soc.p(id).perch.as_ref().and_then(|k| k.kind).and_then(berths::trade_of);
        let holder = self.soc.holder(id);
        let owned = self.soc.p(id).droid.as_ref().is_some_and(|d| d.owned() && d.owner != by);
        let here = self.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32);
        // out of somebody's lamp, or off somebody's table: that is one thing. Out of the gutter is another
        let theirs = owned && holder != by && match from { Berth::Set(..) => true, Berth::Free => here.is_some() && here == self.soc.p(id).home.map(|h| (h.town, h.lot)), _ => false } && !self.soc.p(by).home.is_some_and(|h| Some((h.town, h.lot)) == here);
        // (whoever hangs in a shop with a number under their chin is the shop's until somebody has paid: one does not walk off with them any more than with a loaf)
        let unpaid = by == PLAYER && matches!(from, Berth::Set(..)) && self.soc.p(id).droid.as_ref().is_some_and(|d| d.owner == 0) && self.soc.asked_for_them(id).is_some() && self.soc.rank_with(by, id) < super::sayso::Rank::Work;
        let theirs = theirs || unpaid;
        if theirs {
            let worth = self.soc.p(id).droid.as_ref().map_or(0.0, |d| d.worth());
            if by == PLAYER {
                // (what one has in one's hands has a name: `wrong` says it to whoever was looking)
                self.soc.took(by, id, None);
                self.caught(holder, worth);
            } else {
                let seen = self.onlookers(&[by, id]);
                self.soc.theft_of(by, id, None, at.into(), &seen);
            }
        }
        self.soc.p_mut(id).perch_mut().kind = None;
        // (there are two of it, and both have been waiting to see)
        self.soc.first_of_the_two(by, id);
        let long = self.soc.p(id).perch.as_ref().map_or(0.0, |k| k.quiet);
        let strange = self.soc.p(id).tie(by).is_none_or(|t| t.trust < 0.2);
        let c = match from {
            Berth::Bagged(_) => Cue::OutOfBag,
            Berth::Set(q, _) => {
                self.unattended(q, at);
                if trade.is_some_and(|t| t.work()) {
                    self.soc.p_mut(id).need.add("purpose", -0.12);
                }
                // (out of a lamp nobody is taken but with a screwdriver, whoever does it)
                if theirs && strange && (by != PLAYER || trade == Some(Trade::Light) && self.soc.p(id).wakeful()) {
                    // it can do nothing about it but shout
                    self.noises.push(Noise { at, loud: 26.0, by: id, dire: false, plea: Plea::None });
                    Cue::Stolen
                } else {
                    Cue::TakenOut
                }
            }
            _ => Cue::Lifted,
        };
        let t = self.soc.p_mut(id).tie_mut(by, now);
        t.known = (t.known + 0.05).min(1.0);
        t.last = now;
        if !theirs && from == Berth::Free && long > 6.0 {
            // somebody stopped
            (t.like, t.trust) = ((t.like + 0.16).min(1.0), (t.trust + 0.12).min(1.0));
        }
        let shy = self.soc.p(id).tie(by).map_or(0.0, |t| t.fear - t.trust);
        if let Some(a) = self.get_mut(id) {
            a.feel("surprise", 0.35);
            a.feel(if shy > 0.2 { "fear" } else { "joy" }, 0.15 + 0.3 * shy.abs());
        }
        if let Berth::Set(q, i) = from {
            if let Some(q) = self.the_thing(q, at).filter(|q| berths::make_of(q.kind).is_some()) {
                // (it has hold of them still, and lets go of one thing after another. In a lamp nobody has told it to bow: whoever has come with a screwdriver
                // works from above)
                let what = if q.kind == p::HEAD_LAMP && c == Cue::Stolen { "thief" } else { "out" };
                // (a till has a hand, and may have somebody by the sleeve with it whom it does not trust)
                let w = Wish { head: id, after: vec![After::Cries(c, 0.5), After::Holds(0.2)], ..Wish::new(what, i, by) };
                // (whoever has been paid for a moment ago is punched first. Everybody but the player goes and gets them when that is over: `is_sold`)
                let sold = by == PLAYER && q.kind == p::HEAD_SHELF && self.soc.p(id).droid.as_ref().is_some_and(|d| d.owner == by && d.past.iter().rev().any(|x| x.what == crate::droid::Change::Sold && x.by == by && self.soc.clock.t - x.when < 0.2));
                if sold { self.is_punched_and_let_go(&q, w) } else { self.does_so(&q, w); }
                self.one_fewer(at, id);
                return;
            }
        }
        if self.soc.p(id).wakeful() && (from != Berth::Bagged(by) || self.rng.chance(0.4)) {
            self.cues(id, c, by);
        }
    }
    /// Put down again, gently.
    pub(super) fn set_somewhere(&mut self, by: Id, id: Id) {
        if self.soc.p(id).wakeful() && self.rng.chance(0.45) {
            self.cues(id, Cue::SetDown, by);
        }
    }
    /// It has a place now, and something to do there.
    pub(super) fn put_to_use(&mut self, by: Id, id: Id, q: &Prop) {
        let now = self.soc.clock.t;
        let t = berths::trade_of(q.kind);
        self.soc.p_mut(id).perch_mut().kind = Some(q.kind);
        let work = t.is_some_and(|t| t.work());
        let l = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32);
        if let Some(l) = l {
            self.soc.kept_at(id, l);
        }
        self.soc.p_mut(id).need.add("purpose", if work { 0.18 } else { -0.05 });
        if by != 0 {
            let willing = self.soc.p(id).tie(by).map_or(0.0, |t| t.trust) + if work { 0.2 } else { -0.25 };
            let t = self.soc.p_mut(id).tie_mut(by, now);
            t.like = (t.like + 0.10 * willing.clamp(-1.0, 1.0)).clamp(-1.0, 1.0);
        }
        if let Some(a) = self.get_mut(id) {
            a.call_t = 6.0;
            a.feel(if work { "surprise" } else { "sadness" }, 0.25);
        }
        if berths::make_of(q.kind).is_none() {
            if self.soc.p(id).wakeful() {
                self.cues(id, Cue::PutIn, by);
            }
        } else {
            let place = match self.soc.p(id).droid.as_ref().map(|d| d.berth) { Some(Berth::Set(_, i)) => i, _ => 0 };
            // (nobody is put into a heap)
            let what = if q.kind == p::HEAD_HEAP { "thrown" } else { "in" };
            self.does_so(q, Wish { after: vec![After::Cries(Cue::PutIn, 0.5)], ..Wish::new(what, place, by) });
        }
        if let Some(q) = self.the_thing(q.id, q.pos.into()) {
            self.sees_to(id, &q);
        }
    }
    /// Nobody is in it any more. A lamp that somebody has to see to goes out.
    fn unattended(&mut self, prop: u32, near: Vec3) {
        self.heads.signals.remove(&prop);
        let Some(q) = self.the_thing(prop, near) else { return };
        if self.whoever_is_in(prop).is_empty() && matches!(berths::trade_of(q.kind), Some(Trade::Light | Trade::Signal)) {
            self.lamp(&q, 0.0);
        }
    }
    pub(super) fn has_a_body(&mut self, by: Id, id: Id, l: &crate::droid::Lump) {
        let (now, town) = (self.soc.clock.t, self.soc.p(id).town);
        let legs = l.on[2].is_some() || l.on[3].is_some() || !l.limb.model().gear.legs();
        self.soc.deed(Deed::Healed, by, id, town, None, String::new());
        let t = self.soc.p_mut(id).tie_mut(by, now);
        (t.like, t.trust, t.fear) = ((t.like + 0.4).min(1.0), (t.trust + 0.4).min(1.0), t.fear * 0.4);
        self.soc.p_mut(id).mood.add("joy", if legs { 0.7 } else { 0.35 });
        if let Some(a) = self.get_mut(id) {
            a.feel("joy", 0.9);
            a.feel("surprise", 0.8);
        }
        self.cues(id, Cue::Crowned, by);
        self.brain.stir(id, "You have a body again.");
    }
    /// It lies there now, one way up or another.
    pub(super) fn comes_to_lie(&mut self, a: &mut Live, l: &super::berth::Lay) {
        if a.say.is_some() || !self.soc.p(a.id).wakeful() || l.t > 40.0 {
            return;
        }
        let deep = l.stone.float < 1.0;
        let wet = { let c = l.eye().floor().as_ivec3(); self.store.get(c.x, c.y, c.z).is_some_and(|s| crate::world::block::fast()[crate::world::block::id(s) as usize].kind == crate::world::block::Kind::Liquid) };
        let c = if wet { Cue::InWater } else if l.sees < 0.25 { Cue::FaceDown } else if l.up().y < -0.6 { Cue::UpsideDown } else { return };
        if a.rng.chance(if deep && wet { 0.3 } else { 0.7 }) {
            self.cries(a, c, 0, 0.55);
        }
    }

    // ------------------------------------------------------------------------------------ what they take in

    /// Ears, and eyes that go only so far round. The same as `notice` is for people on their feet, and a quarter of the trouble: there
    /// is a shelf of forty of them, and none of them is going anywhere.
    pub(super) fn hearkens(&mut self, a: &mut Live, noises: &[Noise], dt: f32) {
        for s in &mut a.seen {
            s.sure -= dt * 0.05;
            s.t += dt;
        }
        a.seen.retain(|s| s.sure > 0.02);
        for f in &mut a.felt {
            f.t += dt;
        }
        a.felt.retain(|f| f.t < 6.0);
        let me = a.id;
        for n in noises.iter().filter(|n| n.by != me) {
            let d = (n.at - a.pos).length_squared();
            let heard = n.loud / (1.0 + d * 0.05);
            if heard < 0.30 {
                continue;
            }
            if n.plea == Plea::Company && a.chat.is_none() && a.say.is_none() && a.react.is_none() && self.time > self.heads.hush && a.rng.chance(0.3) {
                // somebody else who is alone
                self.heads.hush = self.time + 3.0;
                self.cries(a, Cue::Mate, n.by, 0.85);
            }
            if heard > 0.35 && heard > a.focus.pull {
                a.focus = Focus { at: n.at, who: n.by, pull: heard.min(1.6), until: self.time + 1.6 };
            }
            if n.dire && a.react.is_none() {
                a.feel("surprise", 0.6);
                a.feel("fear", (0.25 + heard * 0.12).min(0.8));
                a.react = React::Startle { t: 0.6 };
            }
        }
        let tick = ((self.time * 20.0) as u32).wrapping_add(a.id);
        let busy = a.chat.is_some() || a.busy_with_you;
        if tick % if busy { 10 } else { 20 } == 0 {
            self.peers(a, if busy { 2.0 } else { 4.0 });
        }
        self.attend(a, dt, false);
        eyes_in_head(a, self.time);
        if tick % 40 == 0 {
            self.keeps_count(a, 2.0);
            // (and whoever has been carried off from somewhere has it on their mind: `duty`)
            self.itch(a, 2.0);
        }
    }
    /// Who is about: the nearest few, and not every neighbour on the shelf every time.
    fn peers(&mut self, a: &mut Live, long: f32) {
        let Some((eye, sees)) = a.lay.as_ref().map(|l| (l.eye(), l.sees * (1.0 - 0.11 * a.dizzy).max(0.25))) else { return };
        if sees < 0.05 {
            return;
        }
        let (look, store) = (a.look(), self.store.clone());
        let mut r = Reader::new(&store);
        let turn = (self.time as u32).wrapping_add(a.id);
        let mut v: Vec<(f32, Shade)> = self.near(a.pos, FAR).filter(|s| s.id != a.id && s.kind != Being::Beast && (!s.head || turn.wrapping_add(s.id) % 6 == 0)).map(|s| ((s.pos - a.pos).length_squared(), *s)).collect();
        v.sort_by(|x, y| x.0.total_cmp(&y.0));
        v.truncate(9);
        for (_, s) in v {
            let c = self.clarity(&mut r, eye, look, &s) * sees;
            if c <= 0.02 {
                continue;
            }
            let gain = c * 0.8 * long;
            let fresh = match a.seen.iter_mut().find(|q| q.id == s.id) {
                Some(q) => {
                    let was = q.sure;
                    (q.sure, q.at, q.clear, q.t) = ((q.sure + gain).min(1.0), s.eye, c, 0.0);
                    was < 0.5 && q.sure >= 0.5
                }
                None => {
                    a.seen.push(Seen { id: s.id, at: s.eye, sure: gain.min(1.0), clear: c, t: 0.0 });
                    gain >= 0.5
                }
            };
            if fresh {
                self.makes_out(a, &s);
            }
        }
    }
    /// The first moment of knowing who that is.
    fn makes_out(&mut self, a: &mut Live, s: &Shade) {
        let now = self.soc.clock.t;
        if s.kind == Being::Machine {
            // (they see them first, up there, and they cannot run)
            a.feel("fear", 0.95);
            if self.time > self.heads.hush {
                // (whoever has a lantern round them has more than a voice to say it with)
                if let (Some(Trade::Light), Some(Berth::Set(prop, i))) = (self.soc.trade_there(a.id), self.soc.p(a.id).droid.as_ref().map(|d| d.berth)) {
                    self.does_soon(prop, a.pos, Wish { at: s.pos, ..Wish::new("warn", i, 0) });
                }
                self.heads.hush = self.time + 1.2;
                self.cries(a, Cue::Warns, 0, 1.0);
                self.noises.push(Noise { at: a.pos, loud: 42.0, by: a.id, dire: true, plea: Plea::None });
            }
            return;
        }
        if s.down {
            a.feel("surprise", 0.5);
            a.feel("fear", 0.3);
            if self.time > self.heads.hush {
                self.heads.hush = self.time + 2.0;
                self.utter(a, 0, &Topic::Shock);
                self.noises.push(Noise { at: s.pos, loud: 18.0, by: a.id, dire: false, plea: Plea::None });
            }
            return;
        }
        let q = self.soc.p(a.id);
        let t = q.tie(s.id).copied().unwrap_or(Tie::new(s.id, now));
        let put = q.perch.as_ref().map_or(0, |k| k.by);
        if t.fear > 0.4 {
            a.feel("fear", t.fear * 0.6);
        } else if t.like > 0.3 {
            a.feel("joy", 0.2 * t.like + 0.1);
        }
        if a.chat.is_some() || a.busy_with_you || a.say.is_some() || !a.react.is_none() {
            return;
        }
        let d = (s.pos - a.pos).length();
        let last = a.met.get(&s.id).copied().unwrap_or(-1e9);
        if d > 9.0 || now - last < 40.0 {
            return;
        }
        let mute = q.perch.as_ref().map_or(0.0, |k| k.mute);
        let trade = self.soc.trade_there(a.id);
        let c = if put == s.id && s.id != 0 && now - last > 6.0 * HOUR { if t.like > 0.1 { Cue::Back } else { Cue::You } } else if trade.is_some_and(|t| t.spoken_to() || t == Trade::Light) && d < 5.0 || t.known > 0.15 { Cue::Greets } else { return };
        let first = matches!(c, Cue::Back | Cue::You);
        // (one after another. A shelf that all speaks at once is a shelf nobody listens to)
        if !first && (self.time < self.heads.hush || !a.rng.chance(0.7 - 0.6 * mute)) {
            return;
        }
        a.met.insert(s.id, now);
        self.heads.hush = self.time + a.rng.range(2.5, 6.0);
        self.cries(a, c, s.id, 0.5);
        if trade.is_some_and(|t| t.work()) {
            self.soc.p_mut(a.id).perch_mut().done += 1;
        }
    }

    /// Every other second or so: is there anybody? And if there is not, what does one do about that, being what one is?
    fn keeps_count(&mut self, a: &mut Live, secs: f32) {
        let hours = secs * self.soc.pace / 60.0;
        let faces: Vec<(f32, Id)> = { let mut v: Vec<(f32, Id)> = self.near(a.pos, 14.0).filter(|s| s.id != a.id && !s.head && matches!(s.kind, Being::Person | Being::You) && !s.down).map(|s| ((s.pos - a.pos).length(), s.id)).collect(); v.sort_by(|x, y| x.0.total_cmp(&y.0)); v };
        let mates: Vec<Id> = self.near(a.pos, 1.6).filter(|s| s.id != a.id && s.head).map(|s| s.id).collect();
        let talking = a.chat.is_some() || a.busy_with_you;
        {
            let warm = faces.iter().filter(|f| f.0 < 8.0).count().min(4) as f32;
            let p = self.soc.p_mut(a.id);
            p.need.company = (p.need.company + hours * (0.03 * warm + if talking { 0.6 } else { 0.0 })).min(1.0);
            let k = p.perch_mut();
            if talking { (k.quiet, k.mute) = (0.0, (k.mute - 0.02).max(0.0)) } else { k.quiet += hours }
        }
        a.alone = if faces.is_empty() { a.alone + hours } else { 0.0 };
        a.call_t -= secs;
        if a.call_t > 0.0 || talking || a.say.is_some() || !a.react.is_none() || !self.soc.p(a.id).wakeful() {
            return;
        }
        let q = self.soc.p(a.id);
        let mute = q.perch.as_ref().map_or(0.0, |k| k.mute);
        let low = ((0.55 - q.need.company) / 0.55).clamp(0.0, 1.0);
        let dread = q.droid.as_ref().map_or(0.0, |d| d.dread);
        let trade = self.soc.trade_there(a.id);
        let theirs = q.droid.as_ref().is_some_and(|d| d.berth.bearer().is_some());
        let open = 1.0 - mute;
        a.call_t = a.rng.range(12.0, 46.0) * (1.0 + 2.5 * mute);
        let passing = faces.iter().find(|f| f.0 < 7.0 && a.met.get(&f.1).is_none_or(|t| self.soc.clock.t - t > 25.0)).map(|f| f.1);
        let ghost = q.has_tag("musical") as u8 as f32 + 0.6 * q.has_tag("dreamer") as u8 as f32;
        let w = [
            (0, 0.5 + 2.4 * mute),                                                                             // nothing
            (1, if passing.is_some() && !theirs { (0.25 + 0.8 * low + 0.7 * dread + if trade.is_none_or(|t| !t.work()) { 0.5 } else { 0.0 }) * open } else { 0.0 }), // take me with you
            (2, if mates.is_empty() { 0.0 } else { (0.6 + 0.6 * low) * open }),                                // to the one next to it
            (3, if a.alone > 0.12 && mates.is_empty() { (0.2 + 1.6 * low) * open } else { 0.0 }),              // is anybody there
            (4, (0.10 + 0.5 * ghost) * (0.4 + 0.6 * open)),                                                    // sings
            (5, 0.22 + 0.3 * mute),                                                                            // to nobody
            (6, if self.bowls_along(a.id) { 2.2 * (0.4 + 0.6 * open) } else { 0.0 }),                              // of what goes by
        ];
        let k: Vec<f32> = w.iter().map(|x| x.1).collect();
        let what = w[a.rng.weighted(&k)].0;
        if what == 0 || self.time < self.heads.hush && what != 3 {
            return;
        }
        self.heads.hush = self.time + a.rng.range(3.0, 8.0);
        match what {
            1 => {
                let who = passing.expect("weighed by it");
                a.met.insert(who, self.soc.clock.t);
                self.cries(a, Cue::Beg, who, 0.6);
                if who != PLAYER {
                    self.mail.push((who, Msg::Look { at: a.eye(), who: a.id, pull: 0.95 }));
                    self.is_asked(who, a.id);
                }
            }
            2 => {
                let m = mates[a.rng.below(mates.len())];
                if self.get(m).is_some_and(|b| b.chat.is_none() && b.react.is_none()) && self.soc.p(m).wakeful() {
                    let turns = 3 + a.rng.below(5) as u8;
                    self.cries(a, Cue::Mate, m, 0.35);
                    a.chat = Some(Chat { with: m, lead: true, left: turns, next: 2.8, mine: false, last: Some(Topic::Small), secs: 0.0, told: false });
                    self.mail.push((m, Msg::Chat { from: a.id, turns }));
                }
            }
            3 => {
                self.cries(a, Cue::Alone, 0, 0.9);
                self.noises.push(Noise { at: a.pos, loud: 10.0 + 16.0 * low, by: a.id, dire: false, plea: Plea::Company });
            }
            4 => self.cries(a, Cue::Sing, 0, 0.3),
            6 => {
                // (to whoever drives, if they are to be heard from there)
                let to = faces.first().map_or(0, |f| f.1);
                self.cries(a, Cue::Along, to, 0.5);
                self.soc.p_mut(a.id).need.add("fun", 0.12);
                a.feel("joy", 0.18);
            }
            _ => self.cries(a, Cue::Mutter, 0, 0.22),
        }
    }

    // ------------------------------------------------------------------------------------ what they do there

    /// Those who are fitted into something look to what it is for, a few at a time; and if the thing is not there any more, they are on
    /// the ground.
    pub(super) fn mind_attended(&mut self, dt: f32) {
        self.heads.round -= dt;
        if self.heads.round > 0.0 {
            return;
        }
        self.heads.round = 0.25;
        self.heads.turn = self.heads.turn.wrapping_add(1);
        let turn = self.heads.turn;
        let v: Vec<(Id, u32, u8, Vec3)> = self.live.iter().flatten().enumerate().filter(|(i, a)| a.lay.is_some() && (i + turn) % 8 == 0).filter_map(|(_, a)| match self.soc.p(a.id).droid.as_ref()?.berth { Berth::Set(q, i) => Some((a.id, q, i, a.pos)), _ => None }).collect();
        for (id, prop, place, at) in v {
            match self.what_holds(id, prop, place, at) {
                Some((q, i, _)) => {
                    if (q.id, i) != (prop, place) {
                        self.put_android(id, Berth::Set(q.id, i), at);
                    }
                    if self.soc.p(id).perch.as_ref().is_none_or(|k| k.kind != Some(q.kind)) {
                        self.soc.p_mut(id).perch_mut().kind = Some(q.kind);
                    }
                    self.sees_to(id, &q);
                }
                // (is it not there, or has only nobody unpacked the ground it stands on yet?)
                None if [(-5.0, 0.0), (5.0, 0.0), (0.0, -5.0), (0.0, 5.0)].iter().all(|(x, z)| self.store.loaded((at.x + x).floor() as i32, (at.z + z).floor() as i32)) => self.falls_out(id, Vec3::Y * 0.2),
                None => {}
            }
        }
        if turn % 24 == 0 {
            self.under_glass();
        }
    }
    /// What holds somebody, in which of its places, and how they are there. A thing is known by its number; but where a house is drawn a little
    /// otherwise than when that was written down, the numbers move on. Whoever is in something is where they were: so the place goes before the
    /// number, and they have not noticed anything.
    pub(super) fn what_holds(&self, id: Id, prop: u32, place: u8, at: Vec3) -> Option<(Prop, u8, glam::Affine3A)> {
        let here = |q: &Prop, i: u8| self.seat_in(q, i, id).filter(|m| (Vec3::from(m.translation) - at).length() < 0.3);
        let numbered = self.the_thing(prop, at);
        if let Some((q, m)) = numbered.as_ref().and_then(|q| here(q, place).map(|m| (q, m))) {
            return Some((q.clone(), place, m));
        }
        let kind = self.soc.p(id).perch.as_ref().and_then(|k| k.kind);
        let other = kind.and_then(|k| {
            let v = self.about(at, 2.5, 4.0, |q| q.kind == k);
            v.into_iter().find_map(|q| (0..berths::sockets(k).max(1) as u8).find_map(|i| here(&q, i).map(|m| (i, m))).map(|(i, m)| (q, i, m)))
        });
        other.or_else(|| { let q = numbered?; let m = self.seat_in(&q, place, id)?; Some((q, place, m)) })
    }
    /// What it is for, and is it wanted now?
    fn sees_to(&mut self, id: Id, q: &Prop) {
        let awake = self.soc.p(id).wakeful();
        match berths::trade_of(q.kind) {
            Some(Trade::Light) => {
                // each has their own idea of when it is dark. Whoever is afraid of it has it lit early, and all through the fog
                let ph = self.soc.p_mut(id).pheno();
                let m = self.soc.p(id).mood;
                let murk = 0.05 * (self.soc.rain + self.soc.choke).min(1.0);
                let dusk = DUSK + murk + 0.02 * ph.temper.neuro + 0.10 * m.fear + (hash01(id as u64, &[0x1167]) - 0.5) * 0.03;
                let on = awake && (self.soc.clock.sun_height() < dusk || m.fear > 0.75);
                let what = if on { "lit" } else { super::doing::DAWN };
                if (q.fill > 0.5) == on || self.is_to(q.id, what) {
                } else if !awake {
                    // (there is nobody who would see to it: it goes out)
                    if self.is_about(q.id).is_none() { self.lamp(q, 0.0) }
                } else {
                    let place = match self.soc.p(id).droid.as_ref().map(|d| d.berth) { Some(Berth::Set(_, i)) => i, _ => 0 };
                    self.does_so(q, Wish { after: vec![After::Light(on as u8 as f32)], ..Wish::new(what, place, 0) });
                    if on {
                        self.soc.p_mut(id).perch_mut().done += 1;
                        self.soc.p_mut(id).need.add("purpose", 0.05);
                    }
                }
            }
            Some(Trade::Signal) => {
                if (q.fill > 0.5) != awake {
                    self.lamp(q, awake as u8 as f32);
                }
                if awake {
                    self.sees_across(id, q);
                } else {
                    self.heads.signals.remove(&q.id);
                }
            }
            _ => {}
        }
    }
    /// Who is waiting, and what is coming? Then it is for whoever is up there to say. They all have their favourites.
    fn sees_across(&mut self, id: Id, q: &Prop) {
        let at = Vec3::from(q.pos);
        let now = self.time;
        let was = self.heads.signals.get(&q.id).copied();
        if was.is_some_and(|s| now < s.until) {
            return;
        }
        let folk: Vec<Shade> = self.near(at, 7.0).filter(|s| !s.head && matches!(s.kind, Being::Person | Being::You) && (s.pos.y - at.y).abs() < 2.0).copied().collect();
        let waits: Vec<&Shade> = folk.iter().filter(|s| s.vel.length() < 0.5).collect();
        let coming = self.soc.fleet.near.iter().filter_map(|v| self.soc.fleet.get(*v)).filter(|v| v.placed && v.m.speed() > 1.0 && (v.pos - at).length() < 26.0).map(|v| v.pos).min_by(|a, b| (*a - at).length().total_cmp(&(*b - at).length()));
        // (somebody is on the road still, and has not got the legs for it)
        let slow = folk.iter().find(|s| was.is_some_and(|w| w.cross) && s.vel.length() > 0.15 && { let b = &self.soc.p(s.id).body; b.gait() < 0.75 || b.drunk > 0.35 }).copied();
        let ph = self.soc.p_mut(id).pheno();
        let cross = coming.is_some() && (slow.is_some() || !waits.is_empty() && (was.is_some_and(|s| !s.cross) || ph.temper.agree > 0.2));
        let secs = if slow.is_some() { 4.0 } else if cross { 5.5 } else if coming.is_some() { 4.0 } else { 1.5 };
        self.heads.signals.insert(q.id, Signal { at, cross, rest: coming.is_none() || waits.is_empty() && slow.is_none(), until: now + secs });
        let quiet = self.soc.p(id).perch.as_ref().is_some_and(|k| k.mute > 0.7);
        let place = match self.soc.p(id).droid.as_ref().map(|d| d.berth) { Some(Berth::Set(_, i)) => i, _ => 0 };
        if let (Some(s), Some(_), false) = (slow, coming, quiet) {
            self.does(q, place, "slow", s.id, 0.0, s.pos + Vec3::Y);
            return;
        }
        let Some(cart) = coming else {
            // (nothing comes, and the road is anybody's. But whoever is up there has seen somebody walk up to it, and it is what they are there for: now and then somebody is let across)
            let walks = folk.iter().find(|s| s.vel.length() > 0.5 && s.vel.dot(at - s.pos) > 0.0).map(|s| (s.id, s.pos));
            if let Some((who, to)) = walks.filter(|w| !quiet && self.is_about(q.id).is_none() && self.has_not_thought_of(id, w.0, 60.0)) {
                if hash01(self.soc.seed ^ 0xC2055, &[id as i64, who as i64, (now / 20.0) as i64]) < 0.4 {
                    self.does(q, place, "go", 0, 0.0, to + Vec3::Y);
                }
            }
            return;
        };
        if waits.is_empty() || was.is_some_and(|s| s.cross == cross && !s.rest) {
            return;
        }
        // (whatever comes on fast is met with both arms; and whoever stands there is waved over, or is not)
        let (what, to) = if !cross { ("stop", waits[0].pos) } else if (cart - at).length() < 12.0 { ("hold", cart) } else { ("go", waits[0].pos) };
        let who = waits[0].id;
        self.does(q, place, what, 0, 0.0, to + Vec3::Y);
        self.soc.p_mut(id).perch_mut().done += cross as u32;
        if self.time > self.heads.hush {
            self.heads.hush = self.time + 4.0;
            self.cues(id, if cross { Cue::Cross } else { Cue::Stop }, who);
        }
    }
    /// Does somebody up there say that one has to wait with a cart, so near before one? How far off that is.
    pub(super) fn held_up(&self, ahead: impl Iterator<Item = (f32, Vec3)> + Clone) -> Option<f32> {
        if self.heads.signals.is_empty() {
            return None;
        }
        self.heads.signals.values().filter(|s| s.cross && self.time < s.until).filter_map(|s| {
            // (whoever is on the crossing already is waved through)
            let first = ahead.clone().next().is_none_or(|(_, c)| (c.x - s.at.x).hypot(c.z - s.at.z) > 6.0);
            first.then(|| ahead.clone().find(|(_, c)| (c.x - s.at.x).hypot(c.z - s.at.z) < 6.0).map(|(d, _)| d)).flatten()
        }).min_by(f32::total_cmp)
    }
    /// And may one go on foot, there?
    pub(super) fn waved_across(&self, at: Vec3) -> bool {
        self.heads.signals.values().any(|s| s.cross && self.time < s.until && (s.at.x - at.x).hypot(s.at.z - at.z) < 8.0)
    }
}

/// The eyes go so far round, and the head goes nowhere. When it has been rolling they go on for a while after it has stopped.
fn eyes_in_head(a: &mut Live, time: f32) {
    let Some((eye, f, up)) = a.lay.as_ref().map(|l| (l.eye(), l.face(), l.up())) else { return };
    let mut d = (a.gaze - eye).normalize_or(f);
    let off = f.angle_between(d);
    const MOST: f32 = 0.72;
    if off > MOST {
        let axis = f.cross(d).normalize_or(up);
        d = Quat::from_axis_angle(axis, MOST) * f;
        // (it is no good straining after that)
        if off > 1.6 {
            a.focus.until = a.focus.until.min(time + 0.4);
        }
    }
    if a.dizzy > 0.25 {
        let k = (a.dizzy * 0.10).min(0.4);
        d = (Quat::from_axis_angle(up, (time * 9.0).sin() * k) * d).normalize_or(f);
    }
    (a.gaze, a.head) = (eye + d * 4.0, 0.0);
}

#[cfg(test)]
pub mod tests {
    use super::super::berth::tests::{go_on, head, put_prop};
    use super::super::folk;
    use super::super::handle::tests::room;
    use super::super::hands::{Aim, Verb};
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::history::Kind as Size;
    use crate::droid::{Class, Seat};
    use crate::time::DAY;
    use crate::world::props::p;
    use crate::civ::style::METRO;

    pub fn at_hour(s: &mut Society, h: f64) {
        let day = (s.clock.t / DAY).floor() * DAY;
        s.clock.t = day + h * HOUR + if day + h * HOUR < s.clock.t { DAY } else { 0.0 };
    }

    /// The house is drawn a little otherwise than when it was written down who is where: there is one thing more in it, and every later one has moved
    /// on by one. Whoever is in the till is in the till all the same, and those on the shelf are on the shelf, each in their own place.
    #[test]
    fn the_place_goes_before_the_number() {
        let mut st = room();
        let board = put_prop(&mut st, p::DOOR_BOARD, Vec3::new(5.5, 65.0, 4.6), 0.0);
        let till = put_prop(&mut st, p::HEAD_TILL, Vec3::new(4.5, 64.0, 4.5), 0.0);
        let rack = put_prop(&mut st, p::HEAD_SHELF, Vec3::new(7.0, 64.0, 4.5), 0.0);
        let put = |st: &mut Stage, q: &Prop, i: u8, said: u32| {
            let id = head(st, Class::ALL[i as usize % 5], Vec3::new(4.5, 64.0, 7.5));
            let neck: Vec3 = st.seat_in(q, i, id).expect("a place in it").translation.into();
            st.put_android(id, Berth::Set(said, i), neck);
            st.soc.p_mut(id).perch_mut().kind = Some(q.kind);
            if let Some(a) = st.get_mut(id) { a.pos = neck }
            (id, Berth::Set(q.id, i), neck)
        };
        // (each of them written down with the number before)
        let v = [put(&mut st, &till, 0, board.id), put(&mut st, &rack, 0, till.id), put(&mut st, &rack, 1, till.id)];
        go_on(&mut st, 5.0);
        for (id, is, neck) in v {
            let (d, a) = (st.soc.p(id).droid.as_ref().expect("made").berth, st.get(id).expect("there").pos);
            assert!(d == is && (a - neck).length() < 0.05, "{d:?} and not {is:?}, {a} and not {neck}");
        }
        assert_eq!(st.soc.trade_there(v[0].0), Some(Trade::Till), "nobody can pay there any more");
        assert_eq!(st.whoever_is_in(rack.id).len(), 2);
        // and where there is nothing of the kind, there is nothing that holds them
        let (lost, _, neck) = put(&mut st, &till, 0, 4242);
        let alone = neck + Vec3::new(0.0, 0.0, 9.0);
        st.put_android(lost, Berth::Set(4242, 0), alone);
        if let Some(a) = st.get_mut(lost) { a.pos = alone }
        go_on(&mut st, 4.0);
        assert_eq!(st.soc.p(lost).droid.as_ref().map(|d| d.berth), Some(Berth::Free));
    }

    /// It is dark. There is somebody in the lamp, and the street is light. By day it is out, and when they have been taken out of it, it is
    /// dark at night.
    #[test]
    fn in_a_lamp_and_the_street_is_light() {
        let mut st = room();
        let q = put_prop(&mut st, p::HEAD_LAMP, Vec3::new(6.5, 64.0, 4.5), 1.5);
        let lit = |st: &Stage| st.the_thing(q.id, q.pos.into()).expect("the lamp").fill > 0.5;
        at_hour(&mut st.soc, 23.5);
        go_on(&mut st, 3.0);
        assert!(!lit(&st), "nobody is in it, and it burns");
        let id = head(&mut st, Class::Nandroid, Vec3::new(5.5, 64.0, 4.5));
        st.lift(PLAYER, id).expect("up");
        let v = st.verbs(&Aim::Prop { prop: Box::new(q.clone()), at: Vec3::from(q.pos) + Vec3::Y * 2.4, dist: 2.0 });
        assert_eq!(v.first(), Some(&Verb::In), "{v:?}");
        st.enact(Verb::In, &Aim::Prop { prop: Box::new(q.clone()), at: Vec3::from(q.pos) + Vec3::Y * 2.4, dist: 2.0 });
        // (it has to close round her neck first, and then the arc has to be struck: it is not a switch)
        go_on(&mut st, 0.5);
        assert!(!lit(&st) && st.whoever_is_in(q.id) == [(0, id)]);
        go_on(&mut st, 14.0);
        assert!(lit(&st) && st.soc.trade_there(id) == Some(Trade::Light) && st.soc.seen_to(q.id));
        assert!(st.soc.p(id).perch.as_ref().is_some_and(|k| k.by == PLAYER && k.done >= 1));
        // one stands under it and is spoken to
        let s = *st.shade(id).expect("there");
        assert!((s.pos.y - 64.0).abs() < 0.1 && s.eye.y > 66.5 && s.kept);
        let Aim::Person { id: seen, .. } = st.aim(Vec3::new(4.5, 65.6, 4.5), s.eye - Vec3::new(4.5, 65.6, 4.5), 5.0) else { panic!("one points at whoever is in it, and not at the glass") };
        assert_eq!(seen, id);
        // ---- in the morning
        at_hour(&mut st.soc, 12.0);
        go_on(&mut st, 8.0);
        assert!(!lit(&st));
        at_hour(&mut st.soc, 23.5);
        go_on(&mut st, 9.0);
        assert!(lit(&st));
        // ---- off with its light, if somebody finds the switch
        st.throw_switch(PLAYER, id, false).expect("off");
        go_on(&mut st, 4.0);
        assert!(!lit(&st), "it is out, and the lamp is not");
        st.throw_switch(PLAYER, id, true).expect("on");
        go_on(&mut st, 18.0);
        assert!(lit(&st) || !st.soc.p(id).wakeful());
        st.lift(PLAYER, id).expect("out");
        go_on(&mut st, 2.0);
        assert!(!lit(&st) && st.whoever_is_in(q.id).is_empty());
    }

    /// Somebody who has not been spoken to for weeks asks less and less. Somebody whom people come and ask things does not.
    #[test]
    fn it_goes_quiet() {
        // (three towns, and nobody else: weeks go by in this)
        let mut s = super::super::made::tests::corner();
        let id = super::super::made::tests::one(&mut s, Class::Nandroid);
        s.p_mut(id).droid.as_mut().expect("made").take(Seat::Torso);
        s.refit(id);
        // (out in the fields, where nobody comes by)
        let far = s.land.history.living().map(|p| (p.x as f32, p.z as f32)).fold((0.0f32, 0.0f32), |a, b| if b.0 > a.0 { b } else { a });
        s.put_android(id, Berth::Free, [far.0 + 900.0, 66.0, far.1]);
        {
            // (and it is nobody's, so that nobody comes for it with a spanner)
            let d = s.p_mut(id).droid.as_deref_mut().expect("made");
            (d.owner, d.firm) = (0, None);
        }
        let mute = |s: &Society| s.p(id).perch.as_ref().map_or(0.0, |k| k.mute);
        let mut v = vec![mute(&s)];
        // (a cell lasts a head by itself three weeks)
        for _ in 0..4 {
            s.advance(s.clock.t + 4.5 * DAY);
            v.push(mute(&s));
        }
        assert!(v.windows(2).all(|w| w[1] >= w[0]) && v[4] > 0.35 && v[1] < 0.6, "{v:?}");
        assert!(s.p(id).alive() && s.status(id).contains("lies where it was dropped"), "{}", s.status(id));
        assert!(s.p(id).need.company < 0.4);
        // and picked up again, and among people, it comes back
        let t = s.p(id).town;
        let boss = s.mortals(t as usize).find(|i| *i > PLAYER && s.p(*i).adult(&s.clock) && s.p(*i).home.is_some()).expect("somebody");
        let mut r = Rng::new(1);
        s.takes_home(boss, id, &mut r);
        let was = mute(&s);
        s.wake(id, boss);
        for _ in 0..3 {
            s.advance(s.clock.t + 4.0 * DAY);
        }
        assert!(mute(&s) < was - 0.1, "{was} -> {}", mute(&s));
        assert!(s.p(id).home.map(|h| (h.town, h.lot)) == s.p(boss).home.map(|h| (h.town, h.lot)) && s.androids_of(boss).contains(&id));
    }

    /// The keeper is ill and the girl has not come in. There is somebody in the till, and so the shop is open; and whoever has a hand in it
    /// at night is seen.
    #[test]
    fn the_till_is_open() {
        let mut s = world(5);
        s.advance(s.clock.t + 6.0 * HOUR);
        let l = *s.lots.iter().filter(|(l, f)| s.land.towns[l.0 as usize].culture == METRO && f.owner > PLAYER && folk::sells(s.arch(**l)) && !super::super::hours::sleepless(s.arch(**l)) && f.open_at(s.clock.t) && !f.is_open(3.0) && !s.minds_the_till(**l) && s.land.stands(**l)).map(|x| x.0).min().expect("a shop that is open by day");
        for i in s.lots[&l].staff.clone() {
            s.p_mut(i).body.ill = 0.9;
            s.drop_errand(i);
        }
        if s.keeps_open(l, s.clock.t) {
            let f = s.lots.get_mut(&l).expect("the shop");
            f.staff.clear();
        }
        assert!(!s.keeps_open(l, s.clock.t) && !s.attended(l));
        let id = super::super::made::tests::one(&mut s, Class::Fembot);
        s.p_mut(id).droid.as_mut().expect("made").take(Seat::Torso);
        s.refit(id);
        let at = s.entry(l);
        s.put_android(id, Berth::Set(4242, 0), at);
        s.p_mut(id).perch_mut().kind = Some(p::HEAD_TILL);
        s.kept_at(id, l);
        // (the way in is before the house: whoever is in the till is inside)
        let inside = s.land.towns[l.0 as usize].lots[l.1 as usize].spots.first().map_or(at, |q| q.at);
        s.put_android(id, Berth::Set(4242, 0), inside);
        assert!(s.minds_the_till(l) && s.keeps_open(l, s.clock.t) && s.attended(l), "{:?}", s.p(id).at);
        assert_eq!(s.always_there(l), [id]);
        // and when its hours are over it is shut, with them in it, and one tries the handle in vain
        let noon = (s.clock.t / DAY).floor() * DAY + 36.0 * HOUR;
        for k in 0..5 {
            s.clock.t = noon + k as f64 * DAY + 15.0 * HOUR;
            assert!(!s.keeps_open(l, s.clock.t) && !s.attended(l) && s.barred(l) && s.minds_the_till(l), "open at {:.0}", s.clock.hour());
        }
    }

    /// Whoever does not know the way asks at the post on the corner, and is told: by whoever is in it.
    #[test]
    fn it_is_asked_the_way() {
        let mut s = world(5);
        let t = s.land.history.living().filter(|h| h.culture == METRO && h.kind != Size::Works).max_by_key(|h| s.souls(h.id as usize)).expect("a city").id;
        let who = s.mortals(t as usize).find(|i| *i > PLAYER && s.p(*i).adult(&s.clock)).expect("somebody");
        let id = super::super::made::tests::one(&mut s, Class::Basic);
        s.p_mut(id).droid.as_mut().expect("made").take(Seat::Torso);
        s.refit(id);
        s.drop_errand(who);
        // (out in the road, where nobody else is to be asked)
        let at = s.land.street_by(s.p(who).at[0] as i32, s.p(who).at[2] as i32).unwrap_or(s.p(who).at);
        s.p_mut(who).at = at;
        s.p_mut(who).haunts.clear();
        // (and nobody to ring up: whoever has a handset asks a friend first)
        s.p_mut(who).bag.slots.iter_mut().for_each(|s| *s = None);
        s.put_android(id, Berth::Set(4243, 0), [at[0] + 6.0, at[1], at[2]]);
        s.p_mut(id).perch_mut().kind = Some(p::HEAD_KIOSK);
        assert_eq!(s.whom_to_ask(who), Some(id));
        let l = s.look_for(who, super::super::mind::Goal::Eat).expect("somewhere to eat");
        let h = s.p(who).place(l).copied().expect("they know of it now");
        assert_eq!(h.from, id, "{h:?}");
        assert!(s.p(id).perch.as_ref().is_some_and(|k| k.done >= 1) && s.p(id).tie(who).is_some());
    }

    /// Somebody who has got to be fond of whoever is in the lamp on the corner goes to see them there, and not to the house that has the
    /// papers; and when they have been, there has been somebody.
    #[test]
    fn one_goes_to_see_them_where_they_are() {
        let mut s = super::super::made::tests::corner();
        let id = super::super::made::tests::one(&mut s, Class::Fembot);
        s.p_mut(id).droid.as_mut().expect("made").take(Seat::Torso);
        s.refit(id);
        let t = s.p(id).town;
        let clock = s.clock;
        let who = s.mortals(t as usize).find(|i| *i > PLAYER && s.p(*i).adult(&clock) && s.p(*i).home.is_some()).expect("somebody");
        let h = s.p(who).home.expect("just looked");
        let e = s.entry((h.town, h.lot));
        let at = s.land.street_by(e[0] as i32, e[2] as i32).expect("a street");
        s.put_android(id, Berth::Set(4244, 0), [at[0], at[1] + 2.4, at[2]]);
        s.p_mut(id).perch_mut().kind = Some(p::HEAD_LAMP);
        assert!(s.up_in_a_lamp(who, id).is_none(), "they do not know each other");
        let now = s.clock.t;
        {
            let k = s.p_mut(who).tie_mut(id, now - 3.0 * DAY);
            (k.like, k.known, k.last) = (0.7, 0.5, now - 3.0 * DAY);
        }
        let (host, to) = s.up_in_a_lamp(who, id).expect("they know where that is");
        assert!(host == id && (to[0] - at[0]).hypot(to[2] - at[2]) < 1.5 && (to[1] - at[1]).abs() < 1.5, "{to:?} {at:?}");
        s.p_mut(who).ties.retain(|t| t.who == id);
        let e2 = s.arrange(who, super::super::mind::Goal::Visit, "has not seen them in a while").expect("they set out");
        assert!(e2.with == id && e2.lot.is_none() && e2.to == to, "{e2:?}");
        // whoever is put away in a house is visited in the house, like anybody
        s.put_android(id, Berth::Free, e);
        assert!(s.up_in_a_lamp(who, id).is_none());
    }
}
