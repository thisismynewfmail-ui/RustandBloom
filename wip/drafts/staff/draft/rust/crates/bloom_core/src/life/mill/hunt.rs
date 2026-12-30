//! Somebody is loose in a great house. That is a feast for all of it.
//!
//! In the works of a town whoever works on that floor and likes it runs after them (`loose.rs`), and that is all. Here everybody has something to do. Fetch lies on the top step and lets them come: they are to have seen the daylight. It says
//! nothing but how many metres it is. Whoever hangs there is asked which way they went; and one tells, one lies, and one has had their eyes shut. What goes about under the floor taps where they are, and has them by the heel when they stand
//! still. And they are walked back, by the wrist, past everybody.
//!
//! And whoever has let them down, and is seen there, is taken by the collar and put out into the street: nobody is hurt by that, and they may come back tomorrow.

use super::loose::Loose;
use super::staff::Kind;
use super::staff_words::metres;
use super::{Id, Place};
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::droid::Berth;
use crate::life::live::{dir_of, yaw_of, Focus, Live, Pace, React};
use crate::life::person::PLAYER;
use crate::life::society::Society;
use crate::life::stage::{Event, Reach, Stage};
use crate::life::tidings::Tone;
use crate::rng::{hash, Rng};
use crate::time::DAY;
use bloom_mill::flow::Graph;
use bloom_mill::plan;
use bloom_mill::score::Voice;
use bloom_mill::station::Temper;
use glam::Vec3;

/// So near a clamp that has been made to measure for one wrist has to be to close on it.
const CLAMP: f32 = 1.3;
/// So long it lies there and lets them come, at the most, seconds; and so near they get to the door.
const LETS: f32 = 80.0;
const DAYLIGHT: f32 = 11.0;
/// Whoever stands still for so long over the plates is had by the heel, and for so long at the most.
const STILL: f32 = 2.2;
const HEEL: f32 = 13.0;

/// Somebody is being taken out by the collar: by whom, for how long they have been at it, and whether they have begun yet, or are only on their way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Carry {
    pub by: Id,
    pub t: f32,
    pub has: bool,
}
/// What those who hang there say who are asked where somebody went: the truth, something else, or nothing; by how they are.
pub fn what_they_say(t: Temper, friend: bool, d: &mut Rng) -> &'static str {
    use Temper::*;
    let [tells, lies, silent] = match t {
        Pleads => [1.0, 0.25, 0.5], Bargains => [1.4, 0.3, 0.2], Fights => [0.05, 1.6, 0.5], Talks => [0.8, 0.5, 0.2], Warns => [0.05, 1.8, 0.4], Proud => [0.05, 0.5, 1.6], Numb => [0.2, 0.05, 1.8], _ => [0.4, 0.4, 0.6],
    };
    // (nobody tells it of a friend. Hardly anybody)
    ["asked.tells", "asked.lies", "asked.silent"][d.weighted(&[tells * if friend { 0.15 } else { 1.0 }, lies * if friend { 2.0 } else { 1.0 }, silent])]
}
/// How often somebody has let one down there, or has carried something off, that has not been answered yet.
pub fn owes(freed: u16, took: u16, paid: u16) -> bool {
    freed + took > paid
}

impl Society {
    /// Where somebody is hung up again who has been brought back: before the wheel on that storey that is nearest, and that is as a rule not the nearest way.
    fn where_they_are_hung_again(&self, l: Place, from: Vec3) -> Option<Vec3> {
        let house = self.works.mills.at(l)?.house;
        let street = self.entry(l)[1];
        ["hang.c", "hang.a", "hang"].iter().filter_map(|id| self.lever_of(l, id).filter(|_| crate::civ::own::mill::layout(house).machine(id).is_some())).map(|x| x.0).min_by(|a, b| {
            let far = |p: &Vec3| (p.y - from.y).abs() * 3.0 + (*p - from).with_y(0.0).length() + if p.y > street - 1.0 { 30.0 } else { 0.0 };
            far(a).total_cmp(&far(b))
        })
    }
    /// It has been a while, or it is happening now: when somebody ran there last.
    fn somebody_runs(&mut self, l: Place) {
        let now = self.clock.t;
        if let Some(m) = self.works.mills.at_mut(l) { m.ran = now; }
    }
}

impl Stage {
    /// What goes on in a great house as long as somebody is loose in it, at every step, whoever is after them.
    pub(super) fn the_hunt(&mut self, l: Place, g: &Graph, dt: f32) {
        if !self.soc.works.mills.at(l).is_some_and(|m| m.has_the_twelve()) { return; }
        // ---- a world that has been written down in the middle of it goes on with it
        if self.soc.works.mills.ear.loose.is_empty() {
            let had = self.soc.works.mills.at(l).map_or(vec![], |m| m.loose.clone());
            if had.is_empty() { return; }
            let t = self.time;
            let on = |s: &Self, x: &Loose| s.get(x.who).is_some() && s.soc.p(x.who).alive() && s.soc.p(x.who).droid.as_deref().is_some_and(|d| d.berth == Berth::Free);
            let v: Vec<Loose> = had.into_iter().filter(|x| on(self, x)).map(|x| Loose { since: t, held: 0, after: 0, ..x }).collect();
            if v.is_empty() { if let Some(m) = self.soc.works.mills.at_mut(l) { m.loose.clear(); } return; }
            self.soc.works.mills.ear.loose = v;
        }
        let mut v = std::mem::take(&mut self.soc.works.mills.ear.loose);
        for x in v.iter_mut().filter(|x| x.of == l) { self.somebody_is_loose(l, g, x, dt); }
        v.append(&mut self.soc.works.mills.ear.loose);
        // (what of it is written down has only changed when somebody has been added, or is out of it)
        let same = self.soc.works.mills.at(l).is_some_and(|m| m.loose.len() == v.len() && m.loose.iter().zip(&v).all(|(a, b)| a.who == b.who && a.by == b.by));
        if !same { let w = v.clone(); if let Some(m) = self.soc.works.mills.at_mut(l) { m.loose = w; } }
        self.soc.works.mills.ear.loose = v;
    }
    fn somebody_is_loose(&mut self, l: Place, _: &Graph, x: &mut Loose, dt: f32) {
        let Some((pos, vel, eye)) = self.get(x.who).map(|a| (a.pos, a.vel, a.eye())) else { return };
        let t = self.time - x.since;
        x.misled = (x.misled - dt).max(0.0);
        if t < dt * 1.5 && x.held == 0 { self.soc.somebody_runs(l); }
        let floor = self.floor_there(l, pos);
        let mut d = Rng::new(hash(self.soc.seed, &[x.who as i64, (self.time * 4.0) as i64, 0x4B17]));
        // ---- the whole house hears of it: one after the other says so who has a voice in it
        let beat = (t / 5.5) as i64;
        if ((t - dt) / 5.5) as i64 != beat && beat < 8 && x.held == 0 {
            let who = self.somebody_with_a_voice(l, pos, &mut d);
            if let Some((voice, id)) = who { self.soc.may_say(l, voice, "hunt", x.who, id, 0); }
        }
        if x.held != 0 {
            // ---- they are walked past everybody: and everybody sees it
            if ((t - dt) / 4.0) as i64 != (t / 4.0) as i64 {
                let v = self.whoever_hangs_near(pos, 9.0);
                for (k, o) in v.iter().enumerate() {
                    self.soc.frightens(*o, 0.05);
                    let now = self.soc.clock.t;
                    if let Some(m) = self.soc.works.mills.at_mut(l) { let i = m.inside_mut(*o, now); i.hope = (i.hope - 0.02).max(0.0); }
                    if k == 0 { self.soc.may_say(l, Voice::Victim, "led.by", *o, 0, 200); }
                }
                self.soc.is_fed(l, x.held, 0.02 + 0.01 * v.len() as f32);
                if d.chance(0.4) { if let Some((voice, id)) = self.somebody_with_a_voice(l, pos, &mut d) { self.soc.may_say(l, voice, "back", x.who, id, 1_600); } }
            }
            return;
        }
        // ---- whoever hangs there sees them run
        if ((t - dt) / 6.0) as i64 != (t / 6.0) as i64 { if let Some(o) = self.whoever_hangs_near(pos, 8.0).first() { self.soc.may_say(l, Voice::Victim, "runs.by", *o, 0, 100); } }
        // ---- what goes about under the plates: whoever stands still has somebody by the heel
        let under = floor < 0 && vel.with_y(0.0).length() < 0.25;
        x.still = if under { x.still + dt } else { (x.still - 2.0 * dt).max(0.0) };
        if x.heel > 0.0 {
            x.heel -= dt;
            if let Some(a) = self.get_mut(x.who) { a.halt(); a.vel = Vec3::ZERO; a.react = React::Held { by: 0 }; }
            if x.heel <= 0.0 { x.still = -20.0; if let Some(a) = self.get_mut(x.who) { a.react = React::None; } self.goes_on_running(x.who, l, x.by); }
        } else if x.still > STILL {
            (x.heel, x.still) = (HEEL, 0.0);
            if let Some(a) = self.get_mut(x.who) { a.feel("fear", 0.5); a.play(Act::Recoil, 0.9); }
            self.events.push(Event::Sound { name: "arm.latch", at: pos, loud: 0.5 });
            self.soc.frightens(x.who, 0.2);
        }
        // ---- and they are asked, all who hang there: which way?
        if ((t - dt) / 11.0) as i64 != (t / 11.0) as i64 && t > 8.0 { self.is_asked_which_way(l, x, pos, &mut d); }
        let _ = eye;
    }
    /// Those who hang near a place, or stand there, and are awake; whoever is nearest comes first.
    fn whoever_hangs_near(&self, at: Vec3, far: f32) -> Vec<Id> {
        let hangs = |id: Id| self.soc.p(id).wakeful() && self.soc.p(id).droid.as_deref().is_some_and(|d| d.berth.line().is_some());
        let mut v: Vec<(f32, Id)> = self.live.iter().flatten().filter(|a| hangs(a.id)).map(|a| ((a.pos - at).length(), a.id)).filter(|x| x.0 < far).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        v.truncate(8);
        v.into_iter().map(|x| x.1).collect()
    }
    /// Somebody who works there and talks, as near as there is one, and not always the same.
    fn somebody_with_a_voice(&self, l: Place, at: Vec3, d: &mut Rng) -> Option<(Voice, Id)> {
        let m = self.soc.works.mills.at(l)?;
        let feet = m.crew.iter().filter(|h| matches!(Kind::of(self.soc.p(h.id)), Some(Kind::Barrow | Kind::Notary))).map(|h| (Voice::Staff, h.id));
        let rails = m.riders.iter().filter(|r| r.who != 0).map(|r| (Voice::Head, r.who));
        let v: Vec<(f32, Voice, Id)> = feet.chain(rails).filter(|x| self.soc.p(x.1).wakeful()).filter_map(|x| Some((1.0 / (3.0 + (self.get(x.1)?.pos - at).length()), x.0, x.1))).collect();
        if v.is_empty() { return None; }
        let k = d.weighted(&v.iter().map(|x| x.0).collect::<Vec<_>>());
        Some((v[k].1, v[k].2))
    }
    /// Somebody who hangs there is asked. What is told is where the hunt goes, whether it is so or not; and whoever has told it has to go on hanging there with that.
    fn is_asked_which_way(&mut self, l: Place, x: &mut Loose, pos: Vec3, d: &mut Rng) {
        let Some((voice, hand)) = self.somebody_with_a_voice(l, pos, d) else { return };
        let Some(at) = self.get(hand).map(|a| a.pos) else { return };
        let near = self.whoever_hangs_near(at, 12.0);
        let Some(who) = near.first().copied() else { return };
        let friend = self.soc.works.mills.at(l).and_then(|m| m.inside(who)).is_some_and(|i| i.friend == x.who || i.names.contains(&x.who)) || self.soc.p(who).tie(x.who).is_some_and(|t| t.like > 0.2);
        let temper = super::victims::manner(self.soc.p(who), self.soc.works.mills.at(l).and_then(|m| m.inside(who)));
        let says = what_they_say(temper, friend, d);
        self.soc.may_say(l, voice, "asks", x.who, hand, 300);
        self.soc.may_say(l, Voice::Victim, says, who, hand, 3_300);
        match says {
            "asked.tells" => { x.told = Some(pos); self.soc.p_mut(who).mood.add("shame", 0.25); let now = self.soc.clock.t; let t = self.soc.p_mut(x.who).tie_mut(who, now); (t.like, t.trust) = ((t.like - 0.3).max(-1.0), (t.trust - 0.4).max(-1.0)); }
            // (the other end of the hall, and two storeys lower)
            "asked.lies" => {
                let door = Vec3::from(self.soc.entry(l));
                x.told = Some(Vec3::new(2.0 * at.x - pos.x, (pos.y - 14.0).max(door.y - 48.0), 2.0 * at.z - pos.z));
                x.misled = 16.0;
                let now = self.soc.clock.t;
                if let Some(m) = self.soc.works.mills.at_mut(l) { let i = m.inside_mut(who, now); i.hope = (i.hope + 0.1).min(1.0); }
            }
            _ => {}
        }
    }
    fn goes_on_running(&mut self, id: Id, l: Place, by: Id) {
        self.runs_for_it(id, l, by);
    }
    /// Somebody is loose, and here is one of those who work in a great house. Nothing, if it is none of their business just now.
    pub(super) fn hunts(&mut self, a: &mut Live, l: Place, kind: Kind, dt: f32) -> Option<Vec3> {
        let me = a.id;
        let v: Vec<(f32, Loose, Vec3, Vec3)> = self.soc.works.mills.ear.loose.iter().filter(|x| x.of == l).filter_map(|x| self.get(x.who).map(|o| ((o.pos - a.pos).length(), x.clone(), o.pos, o.eye()))).collect();
        let (d, x, pos, eye) = v.into_iter().min_by(|a, b| (a.1.held != me).cmp(&(b.1.held != me)).then(a.0.total_cmp(&b.0)))?;
        match kind {
            Kind::Fetch => self.it_fetches(a, l, &x, d, pos, eye, dt),
            Kind::Glassman => {
                if x.held != 0 && x.held != me { return None; }
                let h = self.soc.works.mills.at(l)?.hand(me)?.clone();
                if d > 18.0 { return None; }
                self.goes_after(a, l, &h.ways, h.relish.max(0.3), dt)
            }
            // (he stands in the middle of the gangway, and is very sorry)
            Kind::Barrow => {
                if d > 14.0 || (pos.y - a.pos.y).abs() > 2.0 { return None; }
                a.halt();
                self.turn(a, yaw_of(pos - a.pos), dt);
                a.focus = Focus { at: eye, who: x.who, pull: 2.0, until: self.time + 0.4 };
                if a.sub <= 0.0 { (a.act, a.tgt, a.sub, a.rate) = (Act::Own, None, 5.0, 1.2); }
                Some(Vec3::ZERO)
            }
            Kind::Notary => None,
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn it_fetches(&mut self, a: &mut Live, l: Place, x: &Loose, d: f32, pos: Vec3, eye: Vec3, dt: f32) -> Option<Vec3> {
        let me = a.id;
        let who = x.who;
        a.focus = Focus { at: eye, who, pull: 2.0, until: self.time + 0.4 };
        if x.held == me {
            // ---- by the wrist, at a walk, and by the way on which most of them hang
            a.stance = Stance::Stand;
            if let Some(b) = self.get_mut(who) { b.react = React::Follow { who: me }; }
            let to = self.soc.where_they_are_hung_again(l, a.pos)?;
            let far = (to - a.pos).length();
            self.says_how_far(a, who, far);
            return match self.go(a, to, 1.4, Pace::Walk, dt) { Reach::Going(v) => { (a.act, a.tgt) = (Act::None, None); Some(v) } _ => { a.halt(); Some(Vec3::ZERO) } };
        }
        if x.held != 0 { return None; }
        let door = Vec3::from(self.soc.entry(l));
        let left = (pos - door).length();
        let stair = self.soc.works.mills.at(l)?.hand(me)?.post == "fetch.stair";
        // ---- it lies where it lies, and says how far they have to the door. They are to have seen the daylight
        let (t, own) = (self.time - x.since, self.soc.stands_there(l, me).map(|p| p.0));
        if left > DAYLIGHT && t < LETS && d > 5.0 && x.heel <= 0.0 {
            // (the other one is in the lane, and stays there)
            if !stair && d > 30.0 { return None; }
            if let Some(v) = own.and_then(|o| self.walks_to(a, o, 0.6, dt)) { a.stance = Stance::Stand; return Some(v); }
            a.stance = if left < 26.0 { Stance::Stand } else { Stance::Floor };
            self.turn(a, yaw_of(pos - a.pos), dt * 0.7);
            self.says_how_far(a, who, left);
            return Some(Vec3::ZERO);
        }
        // ---- now. It is one and a half times as fast as anybody
        a.stance = Stance::Stand;
        self.says_how_far(a, who, d);
        // (whoever has been told something else goes there first)
        let to = x.told.filter(|_| x.misled > 0.0 && d > 9.0).unwrap_or(pos);
        if d > CLAMP {
            return match self.go(a, to, CLAMP * 0.75, Pace::Run, dt) { Reach::Going(v) => { (a.act, a.tgt) = (Act::None, None); Some(v) } _ => Some(Vec3::ZERO) };
        }
        a.halt();
        self.turn(a, yaw_of(pos - a.pos), dt);
        let t = self.time;
        if let Some(y) = self.soc.works.mills.ear.loose.iter_mut().find(|y| y.who == who) { (y.held, y.since, y.heel) = (me, t, 0.0); }
        if let Some(b) = self.get_mut(who) { b.halt(); b.plan.clear(); b.react = React::Follow { who: me }; b.feel("fear", 0.7); }
        self.events.push(Event::Sound { name: "arm.latch", at: pos + Vec3::Y, loud: 0.9 });
        self.soc.frightens(who, 0.4);
        self.soc.is_fed(l, me, 0.5);
        self.soc.may_say(l, Voice::Victim, "caught", who, me, 900);
        Some(Vec3::ZERO)
    }
    /// How far it is, in metres; each number once.
    fn says_how_far(&mut self, a: &mut Live, to: Id, far: f32) {
        let said = metres(far);
        let t = self.time;
        let near = (self.you.eye - a.pos).length() < 34.0;
        let v = &mut self.soc.works.mills.ear.at_it;
        let k = match v.iter().position(|x| x.who == a.id) { Some(k) => k, None => { v.push(super::staff_seen::AtIt { who: a.id, ..Default::default() }); v.len() - 1 } };
        let x = &mut v[k];
        if x.said == said || t - x.spoke < 1.1 { return; }
        (x.said, x.spoke) = (said, t);
        if near { self.speak(a, to, said.into(), 0.42); }
    }

    // ------------------------------------------------------------- and whoever has let them down

    /// Does somebody of them take the player by the collar just now, or mean to? Whoever has let one down there, or has carried something off, and is seen; or whoever comes back on the day on which they were put out.
    pub(super) fn carries_somebody_out(&mut self, a: &mut Live, l: Place, dt: f32) -> Option<Vec3> {
        let c = self.soc.works.mills.ear.carries;
        if let Some(c) = c.filter(|c| c.by == a.id) { return self.is_on_the_way_out(a, l, c, dt); }
        if c.is_some() || !self.you.here || self.creative || self.god || self.you.drive.is_some() { return None; }
        if Kind::of(self.soc.p(a.id)) != Some(Kind::Glassman) { return None; }
        let d = self.you.pos - a.pos;
        // (as far as one sees somebody who ought not to be there)
        if d.with_y(0.0).length() > 7.5 || d.y.abs() > 1.6 || dir_of(a.yaw).dot(d.with_y(0.0).normalize_or_zero()) < 0.1 { return None; }
        let m = self.soc.works.mills.at(l)?;
        let g = m.guest(PLAYER)?;
        let relish = m.hand(a.id)?.relish;
        let day = |t: f64| (t / DAY).floor() as i64;
        let today = g.out > 0.0 && day(g.out) == day(self.soc.clock.t);
        if g.floor >= 0 || relish < 0.25 || !(today || owes(g.freed, g.took, g.paid)) { return None; }
        // (it is not the first thing that they do. One has a moment)
        let mut r = Rng::new(hash(self.soc.seed, &[a.id as i64, (self.time * 3.0) as i64, 0xC0A8]));
        if !r.chance(dt * 0.35) { return None; }
        self.soc.works.mills.ear.carries = Some(Carry { by: a.id, t: 0.0, has: false });
        None
    }
    fn is_on_the_way_out(&mut self, a: &mut Live, l: Place, mut c: Carry, dt: f32) -> Option<Vec3> {
        c.t += dt;
        let you = self.you.pos;
        let street = Vec3::from(self.soc.entry(l));
        let lets_go = |s: &mut Self| { s.soc.works.mills.ear.carries = None; };
        if !a.react.is_none() || !self.you.here || self.creative || self.god { lets_go(self); return None; }
        a.focus = Focus { at: self.you.eye, who: PLAYER, pull: 1.8, until: self.time + 0.4 };
        if !c.has {
            // ---- first they have to have one
            if c.t > 14.0 || (you - a.pos).length() > 16.0 { lets_go(self); return None; }
            self.soc.works.mills.ear.carries = Some(c);
            if (you - a.pos).length() > 1.25 {
                return match self.go(a, you, 0.95, Pace::Run, dt) { Reach::Going(v) => { (a.act, a.tgt) = (Act::None, None); Some(v) } _ => Some(Vec3::ZERO) };
            }
            (c.has, c.t) = (true, 0.0);
            self.events.push(Event::Sound { name: "arm.latch", at: self.you.eye, loud: 0.6 });
            let voice = self.somebody_near_with_words(l, a.pos);
            if let Some((v, id)) = voice { self.soc.may_say(l, v, "out", PLAYER, id, 600); }
        }
        // ---- by the collar, at the length of an arm, and past everybody. Nobody is hurt by that
        let out = self.soc.land.street_by(street.x as i32, street.z as i32).map_or(street, Vec3::from);
        self.soc.works.mills.ear.carries = Some(c);
        let ahead = dir_of(a.yaw);
        self.events.push(Event::Carried { at: a.pos + ahead * 0.85 + Vec3::Y * 0.42 });
        (a.act, a.tgt) = (Act::Carry, None);
        let done = (a.pos - out).with_y(0.0).length() < 2.2 && (a.pos.y - out.y).abs() < 1.6;
        if done || c.t > 150.0 {
            lets_go(self);
            let now = self.soc.clock.t;
            if let Some(m) = self.soc.works.mills.at_mut(l) { let g = m.guest_mut(PLAYER); g.out = now; g.paid = g.freed + g.took; }
            let name = self.soc.p(a.id).given.clone();
            self.toast(Tone::Warn, format!("{name} has shown you out. Not before tomorrow."));
            return Some(Vec3::ZERO);
        }
        match self.go(a, out, 1.6, Pace::Walk, dt) { Reach::Going(v) => Some(v), _ => { lets_go(self); Some(Vec3::ZERO) } }
    }
    fn somebody_near_with_words(&self, l: Place, at: Vec3) -> Option<(Voice, Id)> {
        let m = self.soc.works.mills.at(l)?;
        let v = m.crew.iter().filter(|h| matches!(Kind::of(self.soc.p(h.id)), Some(Kind::Barrow | Kind::Notary))).map(|h| (Voice::Staff, h.id)).chain(m.riders.iter().filter(|r| r.who != 0).map(|r| (Voice::Head, r.who)));
        v.filter(|x| self.soc.p(x.1).wakeful()).filter_map(|x| Some(((self.get(x.1)?.pos - at).length(), x))).filter(|x| x.0 < 24.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }
}
/// The storey on which somebody was seen last, for whoever dims the lamps there.
pub fn storey_of(house: u8, floor: i8) -> Option<usize> {
    plan::floors(house).iter().position(|f| *f == floor)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever fights lies, whoever offers something tells it, and whoever has given up says nothing; and nobody says it of a friend, or hardly anybody.
    #[test]
    fn one_tells_and_one_lies_and_one_has_had_their_eyes_shut() {
        let most = |t: Temper, friend: bool| {
            let mut n = [0; 3];
            let mut d = Rng::new(7);
            for _ in 0..600 { n[["asked.tells", "asked.lies", "asked.silent"].iter().position(|w| *w == what_they_say(t, friend, &mut d)).unwrap()] += 1; }
            n
        };
        assert!(most(Temper::Bargains, false)[0] > 350);
        assert!(most(Temper::Fights, false)[1] > 350 && most(Temper::Warns, false)[1] > 350);
        assert!(most(Temper::Numb, false)[2] > 400);
        let friend = most(Temper::Bargains, true);
        assert!(friend[0] < 220 && friend[1] > friend[0], "{friend:?}");
        for (t, w) in [(Temper::Pleads, "asked.tells"), (Temper::Fights, "asked.lies"), (Temper::Numb, "asked.silent")] { let _ = t; assert!(super::super::staff_words::OF_THEM.iter().any(|l| l.about == w)); }
    }
    /// One is put out once for what one has done, and not every day anew.
    #[test]
    fn what_has_been_answered_has_been_answered() {
        assert!(owes(1, 0, 0) && owes(0, 2, 1) && !owes(1, 1, 2) && !owes(0, 0, 0));
    }
}
