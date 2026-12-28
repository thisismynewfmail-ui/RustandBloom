//! Those who work there: which of the machines each of them minds, where they stand beside it, and what they do for their own amusement.
//!
//! They have been at it for sixty years. Nobody has to tell them what there is to be done, and a machine does what it does without them; so they stand beside it. Each of them is
//! fond of two or three of the machines, and goes from one to another during the day, and wherever there is somebody in one of them who can still answer, that is where
//! they would rather be. The books and the stage ask the same question for it (`Society::minds_which`), so that whoever comes down the stairs finds them where they are.
//!
//! Now and then one of them puts a hand on the lever and it stops. It is astonishing how quickly somebody begins to hope. Then it goes on.

use super::floor::Floor;
use super::*;
use crate::life::gloat::{self, Fill, Gloat};
use crate::life::person::PLAYER;
use crate::rng::{hash, Rng};
use crate::world::props::p;
use crate::world::rig::Touch;
use glam::Vec3;

/// Which of them is fond of which: by their names in the book, the dearest first.
fn dear_to(id: &str) -> &'static [u16] {
    match id {
        "tallow" => &[p::CRUCIBLE, p::LADLE, p::CASTER, p::QUENCH],
        "snips" => &[p::VALET, p::CROWN_LIFT, p::SPREAD, p::HOSE_CAGE],
        "forty" => &[p::HANGER, p::ASSAYER, p::CHOIR, p::STACKER],
        "rake" => &[p::PICKER, p::MAGNET, p::SEPARATOR, p::LIBRARY],
        "pestle" => &[p::HAMMER, p::BOX_PRESS, p::JAW],
        "lamprey" => &[p::TEETH, p::SUMP, p::JAW, p::QUENCH],
        "deacon" => &[p::CONSOLE, p::ASSAYER, p::WEIGH_CRADLE, p::SPREAD],
        "bodkin" => &[p::STITCHER, p::SPREAD, p::LIBRARY, p::WINDER],
        "clinker" => &[p::CRUCIBLE, p::TEETH, p::SUMP, p::JAW],
        "ditto" => &[p::CHOIR, p::WAIT_MARK, p::THROAT, p::VALET],
        _ => &[p::JAW],
    }
}
/// What they have to say to it when somebody has stopped it, and when it goes again.
pub(super) const STOPPED: Gloat = Gloat::Stopped;
pub(super) const RESTARTS: Gloat = Gloat::Restarts;
/// So long one of them stays at one machine before they go and look at another, seconds of the plant.
const SHIFT: f64 = 150.0;

/// Where one of them ought to be: before which machine, on which spot, looking where; and at whom, if there is anybody in it.
#[derive(Clone, Copy, Debug)]
pub struct Minds {
    pub stand: u8,
    pub at: Vec3,
    pub aim: Vec3,
    pub who: Option<Id>,
}

impl Society {
    /// What somebody of the crew is minding just now. Everybody who asks is told the same.
    pub fn minds_which(&self, l: Place, id: Id) -> Option<Minds> {
        let (m, f) = (self.mill(l)?, self.floor_of(l)?);
        let model = self.p(id).droid.as_ref()?.head.model().id;
        let turn = (m.t / SHIFT + hash(id as u64, &[0x51]) as f64 % 1.0) as i64;
        let mut best: Option<(f32, usize)> = None;
        for (rank, kind) in dear_to(model).iter().enumerate() {
            for k in f.all(*kind) {
                let inside = m.held(k, 0).and_then(|l| l.what.who());
                let awake = inside.is_some_and(|i| self.p(i).wakeful());
                // (whoever can still say something is worth crossing the yard for; whoever cannot is only work)
                let like = 1.0 - 0.17 * rank as f32 + if awake { 1.3 } else if inside.is_some() { 0.3 } else { 0.0 } + 0.75 * crate::rng::hash01(id as u64, &[turn, k as i64, 0x4A]);
                if best.is_none_or(|b| like > b.0) { best = Some((like, k)) }
            }
        }
        let (_, k) = best?;
        let s = &f.stands[k];
        let c = self.station_side(f, k, id);
        Some(Minds { stand: k as u8, at: c, aim: s.out(Vec3::new(0.0, 46.0, s.rig.ports.first().map_or(0.0, |p| p.at[2] * 0.6))), who: m.held(k, 0).and_then(|l| l.what.who()) })
    }
    /// Beside it, a little before it: on one side or on the other, as each of them is used to.
    fn station_side(&self, f: &Floor, k: usize, id: Id) -> Vec3 {
        let s = &f.stands[k];
        let [w, _, d] = s.q.def().size;
        // (whoever hangs there comes by right in front: one keeps to the side of that)
        let front = s.rig.ports.first().map_or(-d * 0.5, |p| p.at[2]);
        let side = if (id + k as u32) % 2 == 0 { 1.0 } else { -1.0 };
        let mut p = s.out(Vec3::new(side * (w * 0.5 + 18.0), 0.0, (front - 24.0).max(-d * 0.5 - 26.0)));
        p.y = s.at.translation.y;
        p
    }
}

impl Mill {
    /// One of them has a hand on the lever: it stops, with somebody in it, for as long as it takes. (Not every time. It would lose its point.)
    pub(super) fn is_teased(&mut self, s: &Society, k: usize, r: &mut Rng) -> bool {
        let q = &self.stations[k];
        if q.idle() || q.halt.is_some() || self.halt.is_some() || q.t < 0.4 || !self.held(k, 0).and_then(|l| l.what.who()).is_some_and(|i| s.p(i).wakeful()) {
            return false;
        }
        let by = 0;
        self.stations[k].halt = Some(Halt { by, since: s.clock.t + r.range(4.0, 9.5) as f64 * RATE, why: Why::Tease });
        true
    }
    /// And takes it off again. Says of which machines.
    pub(super) fn goes_on_after_all(&mut self, now: f64) -> Vec<usize> {
        let mut v = vec![];
        for (k, q) in self.stations.iter_mut().enumerate() {
            if q.halt.is_some_and(|h| h.why == Why::Tease && now >= h.since) {
                q.halt = None;
                v.push(k);
            }
        }
        v
    }
}

/// What there is to say, with whatever they know of whoever it is they say it to.
pub(in crate::life) fn says(s: &Society, crew: Id, g: Gloat, to: Option<Id>, r: &mut Rng) -> Option<String> {
    let model = s.p(crew).droid.as_ref()?.head.model().id;
    let q = to.map(|i| s.p(i));
    let d = q.and_then(|q| q.droid.as_deref());
    let fill = Fill {
        name: q.map(|q| q.given.clone()),
        part: d.and_then(|d| Seat::LIMBS.into_iter().find(|q| d.has(*q))).map(|q| q.kind().to_string()),
        price: d.map(|d| format!("{:.0}", d.worth().max(1.0))),
        years: d.and_then(|d| d.past.first()).map(|p| ((s.clock.t - p.when) / (crate::time::DAY * s.clock.month as f64 * 12.0)).max(0.0) as u32).filter(|y| *y > 0),
        last: None,
        n: s.mill_of(crew).map(|m| m.count[tally::SOMEBODY]),
    };
    gloat::gloats(g, model, r, &fill)
}

/// What is worth a word, of what a beat is to whoever is in it.
pub(in crate::life) fn worth_a_word(t: Touch) -> Option<Gloat> {
    Some(match t {
        Touch::Taken | Touch::Looked => Gloat::Greets,
        Touch::Judged => Gloat::Price,
        Touch::Waits => Gloat::Waits,
        Touch::Cut(_) | Touch::Slipped(_) | Touch::Opened | Touch::Stripped => Gloat::Slow,
        Touch::Shown(_) => Gloat::Shows,
        Touch::Torn(_) => Gloat::Drops,
        Touch::Pressed | Touch::Bitten | Touch::Burnt | Touch::Drawn => Gloat::Pleads,
        _ => return None,
    })
}

impl Society {
    /// The plant that somebody works in, or is in.
    pub fn mill_of(&self, id: Id) -> Option<&Mill> {
        let l = self.p(id).post.map(|w| (w.town, w.lot)).or_else(|| self.on_the_line(id).map(|q| q.0.lot))?;
        self.mill(l)
    }
    /// Is anybody of the crew at that machine, near enough to put a hand on it?
    pub(super) fn who_minds(&self, l: Place, k: usize) -> Option<Id> {
        self.crew(l).into_iter().filter(|i| *i != PLAYER && self.p(*i).droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0)).find(|i| self.minds_which(l, *i).is_some_and(|m| m.stand as usize == k))
    }
}

// ---------------------------------------------------------------------------------------- on the stage

use crate::anim::clip::Act;
use crate::life::live::{yaw_of, Focus, Live, Pace};
use crate::life::stage::{Event, Msg, Reach, Stage};

impl Stage {
    /// Somebody of the crew, at work: beside the machine that is theirs just now, with a hand on it, and an eye on whoever is in it. Nothing, for anybody else.
    pub(in crate::life) fn at_the_station(&mut self, a: &mut Live, dt: f32) -> Option<Vec3> {
        if !gloat::cruel(self.soc.p(a.id)) {
            return None;
        }
        let l = self.soc.errands[a.id as usize].as_ref().and_then(|e| e.lot)?;
        let m = self.soc.minds_which(l, a.id)?;
        let flat = Vec3::new(a.pos.x - m.at.x, 0.0, a.pos.z - m.at.z).length();
        if flat > 0.9 || (a.pos.y - m.at.y).abs() > 1.3 {
            (a.act, a.hold) = (Act::None, [0; 2]);
            match self.go(a, m.at, 0.7, Pace::Walk, dt) {
                Reach::Going(v) => return Some(v),
                Reach::There => {}
                // (somebody has put something down there. One can look on from here as well)
                Reach::Cannot if flat > 9.0 => return None,
                Reach::Cannot => {}
            }
        }
        a.halt();
        self.turn(a, yaw_of(m.aim - a.pos), dt);
        a.tgt = Some(m.aim);
        let busy = m.who.is_some_and(|i| self.soc.p(i).wakeful());
        if a.sub <= 0.0 {
            // (with somebody in it who can see that they are being watched one does a good deal less, and takes longer over it)
            (a.act, a.sub) = if busy { (*a.rng.pick(&[Act::None, Act::Operate, Act::None, Act::Push]), a.rng.range(3.0, 7.0)) } else { (*a.rng.pick(&[Act::Operate, Act::Push, Act::Hammer, Act::Operate, Act::None]), a.rng.range(2.5, 6.0)) };
        }
        a.sub -= dt;
        if let Some(s) = m.who.and_then(|w| self.shade(w).copied()) {
            a.focus = Focus { at: s.eye, who: s.id, pull: 1.3, until: self.time + 0.6 };
            if busy && a.rng.chance(dt * 0.35) {
                // they are looked at, and they notice it
                self.mail.push((s.id, Msg::Look { at: a.eye(), who: a.id, pull: 1.3 }));
            }
        }
        Some(Vec3::ZERO)
    }

    /// Whoever of the crew stands beside that machine, near enough to have their hand on it: on the stage, and with nothing else on their mind.
    pub(super) fn at_the_lever(&self, l: Place, k: usize, at: Vec3) -> Option<Id> {
        self.soc.crew(l).into_iter().filter(|i| self.get(*i).is_some_and(|a| a.react.is_none() && (a.pos - at).length() < 6.5)).find(|i| self.soc.minds_which(l, *i).is_some_and(|m| m.stand as usize == k))
    }
    /// One of them says something to whoever that is, and enjoys it.
    pub(super) fn gloats(&mut self, by: Id, g: Gloat, to: Option<Id>, loud: f32) -> bool {
        let mut r = Rng::new(hash(self.soc.seed, &[by as i64, (self.time * 10.0) as i64, g as i64, 0x6107]));
        let Some(text) = says(&self.soc, by, g, to, &mut r) else { return false };
        let Some(i) = self.at.get(&by).copied() else { return false };
        let Some(mut a) = self.live[i].take() else { return false };
        let free = a.say.is_none();
        if free {
            a.feel("joy", 0.30);
            if let Some(s) = to.and_then(|t| self.shade(t).copied()) {
                a.focus = Focus { at: s.eye, who: s.id, pull: 1.4, until: self.time + 3.0 };
            }
            self.speak(&mut a, to.unwrap_or(0), text, loud);
        }
        self.live[i] = Some(a);
        free
    }
    /// Now and then one of them puts a hand on the lever, and waits.
    pub(super) fn teases(&mut self, l: Place, k: usize, f: &Floor, dt: f32) {
        let now = self.soc.clock.t;
        for st in self.soc.works.mills[k].goes_on_after_all(now) {
            let at = f.stands[st].out(Vec3::Y * 46.0);
            self.events.push(Event::Sound { name: "hydraulic", at, loud: 0.5 });
            if let Some(by) = self.at_the_lever(l, st, at) {
                let to = self.soc.works.mills[k].held(st, 0).and_then(|l| l.what.who());
                self.gloats(by, Gloat::Restarts, to, 0.55);
            }
        }
        let mut r = Rng::new(hash(self.soc.seed, &[(self.time * 20.0) as i64, k as i64, 0x7EA5]));
        for st in 0..f.stands.len() {
            // (about once to somebody, if they are long enough in it)
            if !r.chance(dt * 0.018) || self.soc.works.mills[k].held(st, 0).is_none() {
                continue;
            }
            let at = f.stands[st].out(Vec3::Y * 46.0);
            let Some(by) = self.at_the_lever(l, st, at) else { continue };
            let mut m = std::mem::take(&mut self.soc.works.mills[k]);
            let yes = m.is_teased(&self.soc, st, &mut r);
            let to = m.held(st, 0).and_then(|l| l.what.who());
            self.soc.works.mills[k] = m;
            if yes {
                self.events.push(Event::Sound { name: "clamp", at, loud: 0.5 });
                self.gloats(by, Gloat::Waits, to, 0.5);
                if let Some(v) = to.and_then(|t| self.get_mut(t)) {
                    // it is astonishing how quickly
                    v.feel("surprise", 0.5);
                    v.feel("joy", 0.18);
                }
            }
        }
    }
}
