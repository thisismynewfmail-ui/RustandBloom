//! The counter, the shop, and the button: whatever anybody does to a plant from outside of it.
//!
//! Somebody is handed over in a clean hall, by daylight, and money is counted out for them. If they have a body they wait in front of the scales, on a mark on the
//! floor with two soles in it, one behind another; nobody holds them. They have been told to. If they are a head, or if it is only an arm, there is a mouth in
//! the wall for that. From there on it is the plant's business.
//!
//! What the plant thinks is worth it as it is comes up again behind the counter, on a rail that goes round through the shop, with a ticket on it. When somebody buys
//! them it brings them round to the front and lets them down. When nobody has, for a week, it takes them out again by the back.
//!
//! And all of it can be stopped. There is a red button on every floor. Nobody has ever written down what happens then, because it starts again: somebody who works
//! there sees to that. As long as there is anybody who works there.

use super::floor::{Floor, To};
use super::*;
use crate::civ::track::How;
use crate::droid::Berth;
use crate::life::person::{Deed, Memory, PLAYER};
use crate::rng::hash01;
use crate::time::DAY;
use crate::world::props::p;

/// So long nobody restarts what somebody has stopped, minutes by the clock; and so much longer at the most.
const PATIENCE: [f64; 2] = [75.0, 135.0];
/// And what has got into one of them is out again a good deal sooner, for there is somebody in the next one.
const A_JAM: f64 = 0.45;
/// Whoever hangs behind the counter hangs there so many days, and goes out by the back.
const WEEK: f64 = 6.0 * DAY;

/// What of it stands, or goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    All,
    Stand(u8),
    Line(u8),
}

impl Mill {
    // ---------------------------------------------------------------- in front of the scales

    /// Whoever is next moves up: from the mark behind to the one before it, as soon as nobody stands there any more.
    pub(super) fn steps_up(&mut self, f: &Floor) {
        let mut before: Option<u8> = None;
        for m in f.all(p::WAIT_MARK) {
            let m = m as u8;
            let here = |st: u8, me: &Mill| me.loads.iter().position(|l| l.spot == Spot::Kept { st, place: 0 });
            if let (Some(b), Some(k)) = (before.filter(|b| here(*b, self).is_none()), here(m, self)) {
                self.walks_to(f, k, Spot::Kept { st: b, place: 0 });
            }
            before = Some(m);
        }
    }
    /// It is there from now on, and takes as long about it as it takes on foot.
    pub(super) fn walks_to(&mut self, f: &Floor, k: usize, to: Spot) {
        // (from where they are just now: they may not have got to the last place yet)
        let from = self.grip(f, &self.loads[k], 0.0).map(|g| g.at);
        self.loads[k].spot = to;
        let there = self.pose(f, &self.loads[k], 0.0).map(|g| g.at);
        let far = match (from, there) { (Some(a), Some(b)) => (a.translation - b.translation).length(), _ => 0.0 };
        let l = &mut self.loads[k];
        (l.was, l.fresh, l.ease) = (from, 0.0, (far / 0.85).clamp(0.35, 6.0));
    }
    /// Who is waiting to be taken in by that machine: whoever stands on the first of the marks, or lies on its lip.
    pub(super) fn at_the_counter(&self, f: &Floor, k: usize) -> Option<u32> {
        let there = |st: usize| self.loads.iter().filter(|l| matches!(l.spot, Spot::Kept { st: s, .. } if s as usize == st) && l.fresh >= l.ease).min_by_key(|l| l.id).map(|l| l.id);
        match f.stands[k].q.kind {
            p::WEIGH_CRADLE => there(f.find(p::WAIT_MARK)?),
            p::HATCH => there(k),
            _ => None,
        }
    }
    /// A place for it to wait: on a mark, whoever has a body, and everything else on the lip of the mouth in the wall.
    fn room_to_wait(&self, f: &Floor, body: bool) -> Option<Spot> {
        let free = |s: &Spot| !self.loads.iter().any(|l| l.spot == *s);
        if body {
            // (behind the last of them, and not in a gap: nobody jumps the queue)
            let marks: Vec<u8> = f.all(p::WAIT_MARK).map(|m| m as u8).collect();
            let last = marks.iter().rposition(|m| !free(&Spot::Kept { st: *m, place: 0 }));
            return marks.get(last.map_or(0, |i| i + 1)).map(|m| Spot::Kept { st: *m, place: 0 });
        }
        let h = f.find(p::HATCH)?;
        (0..f.stands[h].rig.places).map(|place| Spot::Kept { st: h as u8, place }).find(free)
    }

    // ---------------------------------------------------------------- the button

    /// Is that standing still, and who has seen to it?
    pub fn halted(&self, w: Which) -> Option<Halt> {
        match w {
            Which::All => self.halt,
            Which::Stand(k) => self.stations.get(k as usize)?.halt,
            Which::Line(k) => self.lines.get(k as usize)?.halt,
        }
    }
    fn halt_mut(&mut self, w: Which) -> Option<&mut Option<Halt>> {
        match w {
            Which::All => Some(&mut self.halt),
            Which::Stand(k) => self.stations.get_mut(k as usize).map(|s| &mut s.halt),
            Which::Line(k) => self.lines.get_mut(k as usize).map(|s| &mut s.halt),
        }
    }
    /// It stands. (It takes a while about it: there is a good deal of iron in it that would rather go on.)
    pub fn stops(&mut self, w: Which, by: Id) -> bool {
        let now = self.t;
        let Some(h) = self.halt_mut(w).filter(|h| h.is_none()) else { return false };
        *h = Some(Halt { by, since: now, why: Why::Button });
        self.say(News::Halted { st: if let Which::Stand(k) = w { Some(k) } else { None } });
        true
    }
    /// And goes again. What has jammed has to be cleared before.
    pub fn starts(&mut self, w: Which) -> bool {
        let Some(h) = self.halt_mut(w).filter(|h| h.is_some_and(|h| h.why != Why::Jam)) else { return false };
        *h = None;
        self.say(News::Started { st: if let Which::Stand(k) = w { Some(k) } else { None } });
        true
    }
    /// Somebody has reached in, and has got hold of it, whatever it was. `much`: how much of it, 0..1. True when it is out.
    pub fn clears(&mut self, k: u8, much: f32) -> bool {
        let Some(q) = self.stations.get_mut(k as usize).filter(|q| q.jam > 0.0) else { return false };
        q.jam = (q.jam - much).max(0.0);
        if q.jam > 0.0 {
            return false;
        }
        q.halt = None;
        self.say(News::Started { st: Some(k) });
        true
    }
    /// Which of its ways a machine goes the next time, whatever comes: somebody at the desk wants to see it.
    pub fn asks(&mut self, k: u8, way: u8, by: Id) -> bool {
        // (those that put things away do that by themselves, with whatever comes: there is nothing to be asked for)
        self.stations.get_mut(k as usize).is_some_and(|q| { q.asked = Some((way, by)).filter(|_| way != super::stores::PUT_AWAY || !super::stores::stores(q.kind)); true })
    }
    /// Whoever works there sees to it, after a while: what somebody has stopped goes again, and what is stuck is pulled out.
    pub(super) fn is_minded(&mut self, s: &Society, h: f32) {
        // (once in a few seconds is enough to look round)
        if (self.t % 4.0) as f32 >= h {
            return;
        }
        let now = self.t;
        let long = |q: &Halt, n: i64| (PATIENCE[0] + PATIENCE[1] * hash01(s.seed, &[q.since as i64, n, 0x51A7]) as f64) * if q.why == Why::Jam { A_JAM } else { 1.0 };
        let due = |q: &Option<Halt>, n: i64| q.is_some_and(|q| !matches!(q.why, Why::Rest | Why::Tease) && now - q.since > long(&q, n));
        let any = due(&self.halt, 0) || self.stations.iter().enumerate().any(|(k, q)| due(&q.halt, 1 + k as i64)) || self.lines.iter().enumerate().any(|(k, q)| due(&q.halt, 101 + k as i64));
        if !any || !self.somebody_works_there(s) {
            return;
        }
        if due(&self.halt, 0) { self.starts(Which::All); }
        for k in 0..self.stations.len() {
            if !due(&self.stations[k].halt, 1 + k as i64) { continue }
            if self.stations[k].jam > 0.0 { self.clears(k as u8, 1.0); } else { self.starts(Which::Stand(k as u8)); }
        }
        for k in 0..self.lines.len() {
            if due(&self.lines[k].halt, 101 + k as i64) { self.starts(Which::Line(k as u8)); }
        }
    }
    /// Is there anybody of the crew who still can?
    pub fn somebody_works_there(&self, s: &Society) -> bool {
        s.crew(self.lot).into_iter().any(|i| s.p(i).droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0 && d.moves()))
    }

    // ---------------------------------------------------------------- the shop

    /// Those who hang behind the counter, with a ticket on them, in the order they come round.
    pub fn shown(&self, f: &Floor) -> Vec<(u32, Id)> {
        let mut v: Vec<(f32, u32, Id)> = self.loads.iter().filter_map(|l| match (l.spot, l.what.who()) {
            (Spot::On { line, s }, Some(i)) if f.lines[line as usize].t.round && l.fate == Fate::Whole => Some((s, l.id, i)),
            _ => None,
        }).collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.into_iter().map(|q| (q.1, q.2)).collect()
    }
    /// Somebody has bought them: they are brought round. (`Society::is_let_down` when they are there.)
    pub fn sends_for(&mut self, id: Id, by: Id) -> bool {
        let Some(k) = self.loads.iter().position(|l| l.what == What::Who(id) && l.fate == Fate::Whole) else { return false };
        // (nobody takes them out by the back any more)
        self.loads[k].wish = Some(Fate::Whole);
        self.fetch.push((self.loads[k].id, by));
        true
    }
    /// How far along the rail behind the counter it lets go of whoever has been sold: in front, in the middle of the shop.
    pub fn lets_down_at(f: &Floor) -> Option<(usize, f32)> {
        let k = f.shop? as usize;
        let t = &f.lines[k].t;
        // (where it hangs lowest: they have sixty centimetres to go)
        let low = (0..64).map(|i| t.long() * i as f32 / 64.0).min_by(|a, b| { let h = |s: &f32| (t.at(*s).0.y * 50.0).round() as i32; h(a).cmp(&h(b)) })?;
        let flat: Vec<f32> = (0..64).map(|i| t.long() * i as f32 / 64.0).filter(|s| (t.at(*s).0.y - t.at(low).0.y).abs() < 0.03).collect();
        flat.get(flat.len() / 2).map(|s| (k, *s))
    }
    /// Those who have hung there for a week go out by the back; and whoever has been paid for is let down.
    pub(super) fn minds_the_shop(&mut self, s: &mut Society, f: &Floor, h: f32) {
        for i in (0..self.fetch.len()).rev() {
            let (n, by) = self.fetch[i];
            let (Some(k), Some((line, at))) = (self.loads.iter().position(|l| l.id == n), Mill::lets_down_at(f)) else { self.fetch.remove(i); continue };
            let Spot::On { line: l, s: x } = self.loads[k].spot else { continue };
            let v = self.loads[k].v.max(0.05) * h;
            if l as usize != line || (x - at).abs() > 0.12 + v {
                continue;
            }
            let g = self.pose(f, &self.loads[k], 0.0);
            let who = self.loads[k].what.who();
            // (the yoke goes on)
            (self.loads[k].what, self.loads[k].cargo, self.loads[k].fate, self.loads[k].wish) = (What::Yoke, None, Fate::New, None);
            self.fetch.remove(i);
            if let (Some(id), Some(g)) = (who, g) {
                let floor = f.stands.iter().find(|s| s.q.kind == p::WEIGH_CRADLE).map_or(g.at.translation.y - 1.6, |s| s.at.translation.y);
                s.is_let_down(id, [g.at.translation.x, floor, g.at.translation.z], self.lot, by);
                self.say(News::Brought { who: id, by });
            }
        }
        let now = s.clock.t;
        let paid: Vec<u32> = self.fetch.iter().map(|q| q.0).collect();
        for l in self.loads.iter_mut().filter(|l| l.fate == Fate::Whole && !paid.contains(&l.id) && l.shown > 0.0 && now - l.shown > WEEK) {
            (l.fate, l.wish, l.shown) = (Fate::Apart, None, 0.0);
            if let Some(d) = l.what.who().and_then(|i| s.people[i as usize].droid.as_deref_mut()) {
                (d.price, d.dread) = (None, (d.dread + 0.2).min(1.0));
            }
        }
        for k in 0..self.loads.len() {
            let on = matches!(self.loads[k].spot, Spot::On { line, .. } if f.shop == Some(line));
            let l = &mut self.loads[k];
            if on && l.fate == Fate::Whole && l.shown <= 0.0 { l.shown = now }
            // an empty yoke has no business there: it goes out with the next
            if on && l.what == What::Yoke && l.waits == 0 { l.fate = Fate::Apart }
        }
    }
    /// The thing itself is gone out of it: somebody has taken it off a belt, or out of the stack.
    pub fn is_taken(&mut self, n: u32) -> Option<What> {
        let k = self.loads.iter().position(|l| l.id == n && l.what.who().is_none() && !matches!(l.spot, Spot::In { .. }) && l.what != What::Yoke)?;
        Some(self.drop(k).what)
    }
    /// Where does whatever is thrown in at the back go?
    pub(super) fn the_shaft(f: &Floor) -> Option<usize> {
        f.lines.iter().position(|l| l.t.how == How::Chute && matches!(l.end, To::Stand(k) if f.stands[k as usize].q.kind == p::HANGER))
    }
}

impl Society {
    /// Whoever works in that house because they like it (`droid::book`: the first of their tags).
    pub fn crew(&self, l: Place) -> Vec<Id> {
        self.lots.get(&l).map_or(vec![], |f| f.staff.iter().copied().filter(|i| self.p(*i).alive() && super::super::gloat::cruel(self.p(*i))).collect())
    }
    /// Over the counter and into the plant. They wait before the scales until it is their turn, or on the lip of the mouth in the wall; and if there is no room there
    /// they are taken round to the back. `wish`: what whoever brought them has ticked, if they have ticked anything.
    pub(in crate::life) fn goes_in(&mut self, id: Id, by: Id, l: Place, wish: Option<Fate>) -> bool {
        self.is_handed_in(What::Who(id), by, l, wish)
    }
    pub(in crate::life) fn is_handed_in(&mut self, what: What, by: Id, l: Place, wish: Option<Fate>) -> bool {
        let Some(k) = self.mill_at(l) else { return false };
        let Some(f) = self.floor(l) else { return false };
        let body = match &what { What::Who(i) => self.p(*i).droid.as_ref().is_some_and(|d| d.torso.is_some() && d.press.is_none()), What::Husk(d) => d.press.is_none() && d.torso.is_some(), _ => false };
        // (only for whoever sees it: out of sight they are there)
        let from = match &what { What::Who(i) if self.live.contains(i) => Some((self.p(*i).at, self.p(*i).yaw)).filter(|q| { let s = &self.land.towns[l.0 as usize].lots[l.1 as usize].stand; (q.0[0] - s.x as f32 - 14.0).hypot(q.0[2] - s.z as f32 - 6.0) < 24.0 }), _ => None };
        // (one that somebody has in their hands sets out from there, and one that lies on the floor from a little over it)
        let held = matches!(&what, What::Who(i) if self.p(*i).droid.as_ref().is_some_and(|d| d.berth.bearer().is_some()));
        let mut m = std::mem::take(&mut self.works.mills[k]);
        let spot = m.room_to_wait(&f, body).or_else(|| Mill::the_shaft(&f).map(|line| Spot::On { line: line as u8, s: 0.0 })).unwrap_or(Spot::On { line: 0, s: 0.0 });
        let n = m.thrown(self, what, spot);
        if let Some(q) = m.load_mut(n) {
            (q.from, q.wish) = (by, wish);
            // (a head is not judged by the lamp: that has been done across the counter)
            if !body { q.fate = wish.unwrap_or(Fate::Apart) }
        }
        // from where they stood, on their own feet, if they are asked to wait on a mark
        if let (Some((at, yaw)), Some(i)) = (from, m.loads.iter().position(|q| q.id == n)) {
            let long = m.loads[i].cargo.map_or(1.5, |c| c.long() / 32.0);
            let there = m.pose(&f, &m.loads[i], 0.0).map_or(Vec3::from(at), |g| g.at.translation.into());
            let was = Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), Vec3::from(at) + Vec3::Y * if body { long } else if held { 0.0 } else { 1.1 });
            let l = &mut m.loads[i];
            (l.was, l.fresh, l.ease) = (Some(was), 0.0, ((there - Vec3::from(was.translation)).length() / if body { 0.95 } else { 2.0 }).clamp(0.4, 9.0));
        }
        m.news.clear();
        self.works.mills[k] = m;
        true
    }
    /// They stand on the floor of the shop, and there is nothing round their neck any more. `by`: whoever has the papers for them from now on.
    fn is_let_down(&mut self, id: Id, at: [f32; 3], _l: Place, by: Id) {
        self.put_android(id, Berth::Free, at);
        if self.live.contains(&id) { self.works.touched.push(id) }
        let q = &mut self.people[id as usize];
        q.mood.surprise = 0.7;
        q.need.safety = (q.need.safety + 0.4).min(1.0);
        if let Some(d) = q.droid.as_deref_mut() {
            d.dread = (d.dread - 0.15).max(0.0);
            d.price = None;
        }
        if by != 0 && by != PLAYER && self.p(by).alive() {
            self.goes_home_with(id, by);
        }
    }
    /// Whoever has bought them out of sight takes them along: that is where they live now.
    pub(super) fn goes_home_with(&mut self, id: Id, by: Id) {
        let (town, home) = (self.p(by).town, self.p(by).home);
        if self.p(id).town != town {
            let from = self.p(id).town;
            self.towns[from as usize].folk.retain(|x| *x != id);
            self.towns[town as usize].folk.push(id);
        }
        // (whose they are, and what they are to do there, was written down when they were paid for)
        let q = &mut self.people[id as usize];
        (q.town, q.home) = (town, home.map(|h| crate::life::person::Post { spot: u16::MAX, ..h }));
    }
}

// ---------------------------------------------------------------------------------------- with one's own hands

use crate::anim::Stance;
use crate::life::live::React;
use crate::life::stage::{Event, Msg, Stage};
use crate::life::tidings::Tone;
use glam::{Affine3A, Quat, Vec3};

/// What somebody remembers it by who has been let down there, and by which one knows them again.
pub(super) const OFF_THE_RAIL: &str = "off the rail";

/// Would a machine of that sort know what to do with somebody who is as they are? (By hand anybody can be given to anything; but what wants a whole body lets a head go by, and the last on that rail
/// lets nobody go by.)
fn has_a_use(kind: u16, d: &Droid) -> bool {
    let (body, limbs) = (d.torso.is_some() && d.press.is_none(), Seat::LIMBS.into_iter().any(|q| d.has(q)));
    match kind {
        p::VALET | p::HOSE_CAGE | p::ASSAYER | p::HANGER | p::WEIGH_CRADLE | p::WAIT_MARK => body,
        p::SPREAD => body && limbs,
        p::CROWN_LIFT => body && !limbs,
        p::CHOIR => d.torso.is_none() && d.press.is_none(),
        p::HATCH => !body,
        p::STACKER => d.press.is_some(),
        p::BOX_PRESS | p::HAMMER => d.press.is_none(),
        // (the ladle carries whatever is in it, and the wheel looks at whoever that is, and gives them back)
        p::JAW | p::TEETH | p::CRUCIBLE | p::SUMP | p::MAGNET | p::STITCHER | p::PICKER | p::LADLE | p::CASTER => true,
        // (iron, water and what has been put away: nobody goes in there)
        _ => false,
    }
}

impl Stage {
    /// What it would say if one held that out to it, whoever or whatever it is: nothing, if it would have it.
    pub(in crate::life) fn turns_down(&self, q: &crate::world::props::Prop, l: &Lump) -> Option<String> {
        let (_, k, _, f) = self.machine_there(q)?;
        let s = &f.stands[k as usize];
        let no = || Some(format!("{} has no use for that.", super::super::bay::capital(s.rig.calls)));
        if l.limb.soul != 0 {
            let who = self.soc.p(l.limb.soul);
            let d = who.droid.as_deref()?;
            return (!has_a_use(q.kind, d)).then(|| format!("{} has no use for {} as they are.", super::super::bay::capital(s.rig.calls), who.given));
        }
        if q.kind == p::HATCH {
            return None;
        }
        let by = |n: &super::floor::Line| n.t.how != How::Rail && (n.end == To::Stand(k) || n.stops.iter().any(|t| t.stand == k));
        let fits = match q.kind {
            p::LIBRARY => l.seat().arm() || l.seat().leg(),
            p::CHOIR => l.seat() == Seat::Head,
            p::STACKER | p::QUENCH | p::LADLE | p::CASTER | p::SEPARATOR => false,
            _ => true,
        };
        if fits && f.lines.iter().any(by) { None } else { no() }
    }
    /// The plant round somebody, if they are in one: which of them it is, and what stands in it.
    pub(super) fn plant_of(&mut self, l: Place) -> Result<(usize, Arc<Floor>), String> {
        let k = self.soc.mill_at(l).ok_or("There is nothing like that here.")?;
        let f = self.soc.floor(l).ok_or("There is nothing like that here.")?;
        Ok((k, f))
    }
    /// Somebody presses the red one: all of it, or one machine, or one of the rails. Or presses it again.
    pub fn stops_it(&mut self, by: Id, l: Place, w: Which) -> Result<bool, String> {
        let (k, f) = self.plant_of(l)?;
        let at = match w { Which::Stand(s) => f.stands.get(s as usize).map(|s| s.out(Vec3::Y * 44.0)), _ => None }.unwrap_or(if by == PLAYER { self.you.pos } else { self.soc.p(by).at.into() });
        let m = &mut self.soc.works.mills[k];
        let stands = m.halted(w).is_some();
        if stands && m.halted(w).is_some_and(|h| h.why == Why::Jam) {
            return Err("It is not that. Something has got into it, and that has to come out first.".into());
        }
        let done = if stands { m.starts(w) } else { m.stops(w, by) };
        if !done {
            return Err("It does not take any notice.".into());
        }
        if w == Which::All {
            let seed = self.soc.seed;
            self.soc.works.mills[k].at_the_desk(seed, &f, stands as u8);
        }
        self.events.push(Event::Sound { name: "clamp", at, loud: 0.7 });
        // (whoever lets it go again is thanked for it)
        if stands && by == PLAYER {
            if let Some(c) = self.nearest_of_them(l, at, 18.0) { self.gloats(c, crate::life::gloat::Gloat::Starts, None, 0.8); }
        }
        if !stands {
            // (it goes quiet, by and by, and everybody on it looks round)
            let who: Vec<Id> = self.soc.works.mills[k].everybody().filter(|i| self.at.contains_key(i)).collect();
            for i in who {
                self.mail.push((i, Msg::Look { at: at + Vec3::Y * 0.6, who: by, pull: 1.4 }));
                if let Some(a) = self.get_mut(i) { a.feel("surprise", 0.6) }
            }
        }
        Ok(!stands)
    }
    /// Somebody at the desk says what a machine is to do with whatever comes next.
    pub fn asks_of_it(&mut self, by: Id, l: Place, st: u8, way: u8) -> Result<(), String> {
        let (k, f) = self.plant_of(l)?;
        let s = f.stands.get(st as usize).ok_or("There is no such lever.")?;
        if way as usize >= s.rig.ways.len() {
            return Err("There is no such lever.".into());
        }
        self.soc.works.mills[k].asks(st, way, by);
        Ok(())
    }
    /// How fast all of it goes: a little more, or a little less.
    pub fn sets_the_pace(&mut self, l: Place, by: f32) -> Result<f32, String> {
        let (k, f) = self.plant_of(l)?;
        let seed = self.soc.seed;
        let m = &mut self.soc.works.mills[k];
        m.pace = (m.pace + by).clamp(0.4, 1.8);
        m.at_the_desk(seed, &f, if by > 0.0 { 2 } else { 3 });
        Ok(m.pace)
    }
    /// The lever with the seal on it. Everybody who hangs on the rail goes down, whatever had been decided about them; and it was somebody who pulled it. How many that is.
    pub fn sends_them_down(&mut self, by: Id, l: Place) -> Result<usize, String> {
        let (k, f) = self.plant_of(l)?;
        let seed = self.soc.seed;
        let mut seen = self.onlookers(&[by]);
        seen.retain(|w| *w != by);
        let m = &mut self.soc.works.mills[k];
        let mut who = vec![];
        // (whoever has been paid for is somebody's, and is let down in front as they come round)
        let paid: Vec<u32> = m.fetch.iter().map(|q| q.0).collect();
        for q in &mut m.loads {
            let hangs = matches!(q.spot, Spot::On { line, .. } if f.lines[line as usize].t.how == How::Rail) && q.waits == 0;
            if !hangs || q.fate.down() || paid.contains(&q.id) || !matches!(q.what, What::Who(_) | What::Husk(_)) {
                continue;
            }
            (q.fate, q.seen_to) = ([Fate::Box, Fate::Hammer, Fate::Jaw][(q.seed % 3) as usize], q.seen_to | done::JUDGED);
            if let What::Who(i) = q.what {
                // (whatever comes of it now, it was that hand)
                (q.hand, q.seen_by) = (by, seen.clone());
                who.push(i);
            }
        }
        m.at_the_desk(seed, &f, 4);
        if who.is_empty() {
            return Err("There is nobody on the rail whom it could make any difference to.".into());
        }
        let at = f.stands.iter().find(|s| s.q.kind == p::CONSOLE).map_or(self.you.pos, |s| s.out(Vec3::Y * 44.0));
        self.events.push(Event::Sound { name: "klaxon", at, loud: 0.9 });
        for i in &who {
            // (one hears it on every floor, and those who have been there for a while know what it means)
            if let Some(a) = self.get_mut(*i) { a.feel("fear", 0.7); a.feel("surprise", 0.5) }
            let q = &mut self.soc.people[*i as usize];
            (q.mood.fear, q.need.safety) = ((q.mood.fear + 0.25).min(1.0), (q.need.safety - 0.2).max(0.0));
            // (nobody can buy them any more, those in the shop either: they are taken out by the back as they come round)
            if let Some(d) = q.droid.as_deref_mut() { d.price = None }
        }
        Ok(who.len())
    }
    /// Up to the elbow, and pull. True when it is out.
    pub fn reaches_in(&mut self, by: Id, l: Place, st: u8) -> Result<bool, String> {
        let (k, f) = self.plant_of(l)?;
        let s = f.stands.get(st as usize).ok_or("There is nothing like that here.")?;
        let at = s.out(Vec3::Y * 40.0);
        if self.soc.works.mills[k].stations.get(st as usize).is_none_or(|q| q.jam <= 0.0) {
            return Err("There is nothing stuck in it.".into());
        }
        let out = self.soc.works.mills[k].clears(st, 0.34);
        self.events.push(Event::Sound { name: if out { "ratchet" } else { "strain" }, at, loud: 0.6 });
        if out && by == PLAYER {
            let mut r = crate::rng::Rng::new(crate::rng::hash(self.soc.seed, &[l.1 as i64, st as i64, self.soc.clock.t as i64]));
            let what = *r.pick(&["A shoe. There is a foot in it.", "Hair, a good deal of it, wound round the shaft.", "A hand. It had hold of something.", "Somebody's bag, with the strap round the second roller.", "Three teeth of its own. It does not seem to miss them."]);
            self.toast(Tone::Harm, format!("{what} It shudders, and goes on."));
        }
        Ok(out)
    }

    /// Whoever is on a line has been taken hold of by somebody else: the plant has them no longer. What lies on a belt can be had by anybody who reaches over; what something has in
    /// its hands only as long as that stands still.
    pub(in crate::life) fn gives_them_up(&mut self, id: Id) -> Result<(), String> {
        let name = self.soc.p(id).given.clone();
        let Some((lot, load, spot)) = self.soc.on_the_line(id).map(|(m, l)| (m.lot, l.id, l.spot)) else { return Ok(()) };
        let (k, f) = self.plant_of(lot)?;
        let m = &mut self.soc.works.mills[k];
        match spot {
            Spot::In { st, .. } if m.stations[st as usize].run > 0.06 => return Err(format!("It has got {name}, and it does not let go of anybody while it runs.")),
            Spot::On { line, .. } if f.lines[line as usize].t.how == How::Rail && m.lines[line as usize].run > 0.06 => return Err(format!("{name} goes by faster than anybody could get that ring open. It would have to stand still.")),
            Spot::On { line, .. } if f.lines[line as usize].t.how == How::Chute => return Err(format!("{name} is past before one has put a hand out.")),
            // (they are on the mark before the scales, or in them, or on the lip of the hatch, and whoever brought them has the money for it in their pocket)
            Spot::Kept { st, .. } | Spot::In { st, .. } if matches!(f.stands[st as usize].q.kind, p::HATCH | p::WAIT_MARK | p::WEIGH_CRADLE) && m.load(load).is_some_and(|l| l.from == PLAYER) => return Err(format!("{name} has been paid for. They would want the money back first.")),
            _ => {}
        }
        let Some(n) = m.loads.iter().position(|l| l.id == load) else { return Ok(()) };
        if matches!(spot, Spot::On { line, .. } if f.lines[line as usize].t.how == How::Rail) {
            // (the yoke goes on without them)
            (m.loads[n].what, m.loads[n].cargo) = (What::Yoke, None);
        } else {
            m.drop(n);
        }
        Ok(())
    }
    /// Off the rail, or out of a machine: whoever hangs there is let down onto their own feet, if they have any. It has to be standing still.
    pub fn takes_them_down(&mut self, by: Id, id: Id) -> Result<(), String> {
        let name = self.soc.p(id).given.clone();
        let Some(lot) = self.soc.on_the_line(id).map(|(m, _)| m.lot) else { return Err(format!("{name} is not in it.")) };
        let (_, f) = self.plant_of(lot)?;
        let at = self.get(id).map_or_else(|| Vec3::from(self.soc.whereabouts(id)), |a| a.pos);
        if !self.within_arms(by, at) {
            return Err(format!("{name} is out of reach."));
        }
        self.gives_them_up(id)?;
        // (as they hang there, straight down)
        let feet = Vec3::new(at.x, f.stands.iter().map(|s| s.at.translation.y).filter(|y| *y < at.y + 1.0).fold(at.y - 1.0, f32::max), at.z);
        // (over the well there is no floor under them. Whoever has hold of them pulls them in over the edge)
        let floor = self.standable(feet);
        let feet = if floor { feet } else { let me = self.stands_at(by); self.step_off(me, 2, |q| (q - feet).length()).unwrap_or(me) };
        self.events.push(Event::Sound { name: "clamp", at, loud: 0.5 });
        if self.soc.p(id).droid.as_ref().is_some_and(|d| d.go() == crate::droid::Go::Not) {
            self.put_android(id, Berth::Free, if floor { at - Vec3::Y * 0.1 } else { feet + Vec3::Y * 0.3 });
        } else {
            self.put_android(id, Berth::Free, feet);
        }
        if let Some(a) = self.get_mut(id) {
            (a.grip, a.anchored) = (None, false);
            if a.lay.is_none() { (a.lie, a.stance) = (None, Stance::Stand) }
            a.feel("surprise", 0.8);
            // (they do not mean to let go of that sleeve)
            a.react = if by == PLAYER && a.go != crate::droid::Go::Not { React::Follow { who: by } } else { React::None };
        }
        // ---- they are on nobody's books any more, and go where that one goes who has let them down: up the stairs, if it goes well
        let walks = self.soc.p(id).droid.as_ref().is_some_and(|d| d.go() != crate::droid::Go::Not) && self.soc.p(id).wakeful();
        let q = self.soc.p_mut(id);
        if by == PLAYER && walks { q.follows = by }
        if let Some(d) = q.droid.as_deref_mut().filter(|d| d.owner == 0) { (d.firm, d.price) = (None, None) }
        // ---- they will not forget who that was. And whoever works there has seen it
        let now = self.soc.clock.t;
        if self.soc.p(id).wakeful() {
            let t = self.soc.p_mut(id).tie_mut(by, now);
            (t.like, t.trust, t.known) = ((t.like + 0.45).min(1.0), (t.trust + 0.5).min(1.0), (t.known + 0.3).min(1.0));
            self.soc.p_mut(id).remember(Memory { when: now, act: Deed::Saved, by, to: id, place: lot.0, feel: 0.85, sure: 1.0, from: 0, note: OFF_THE_RAIL.into() });
            self.mail.push((id, Msg::Look { at: self.stands_at(by) + Vec3::Y * 1.6, who: by, pull: 2.0 }));
        }
        if let Some(c) = self.nearest_of_them(lot, at, 11.0) {
            self.gloats_about(c, crate::life::gloat::Gloat::Asks, Some(by), Some(id), None, 0.9);
        }
        Ok(())
    }
    /// And the other way: whoever somebody has in their hands, or whoever stands there and does as they are told, is given to a machine, or to the line that goes to it.
    pub fn puts_them_in(&mut self, by: Id, id: Id, l: Place, st: u8) -> Result<(), String> {
        let (k, f) = self.plant_of(l)?;
        let s = f.stands.get(st as usize).ok_or("There is nothing like that here.")?.clone();
        let q = self.soc.p(id);
        let name = q.given.clone();
        let Some(d) = q.droid.as_deref().filter(|_| q.alive()) else { return Err("It is not made for that.".into()) };
        if id == PLAYER || id == by {
            return Err("There must be some other way.".into());
        }
        let held = d.berth.bearer() == Some(by);
        let follows = q.follows == by && by != 0 || d.owner == by && by != 0 || !d.on;
        if !held && !follows {
            return Err(format!("{name} would have to be asked first, and would say no."));
        }
        let mouth = s.port(0).ok_or("It has no use for anybody.")?;
        if !self.within_arms(by, Vec3::new(mouth.x, self.stands_at(by).y, mouth.z)) {
            return Err("That is out of reach.".into());
        }
        if self.soc.works.mills[k].held(st as usize, 0).is_some() {
            return Err("It is busy with somebody.".into());
        }
        if !has_a_use(s.q.kind, d) {
            return Err(format!("{} has no use for {name} as they are.", super::super::bay::capital(s.rig.calls)));
        }
        let from = self.get(id).and_then(|a| a.lie).unwrap_or_else(|| glam::Affine3A::from_translation(self.get(id).map_or(mouth, |a| a.pos + Vec3::Y * 1.4)));
        let mut seen = self.onlookers(&[by, id]);
        seen.retain(|w| *w != by && *w != id);
        if held { self.ticket_for(by, id, false); }
        // (whoever has a body has to be hung up there first, and that is on the rail before it. Everything else is laid into its hands)
        let line = f.lines.iter().enumerate().find_map(|(n, q)| q.stops.iter().find(|t| t.stand == st).map(|t| (n, t.s)).or_else(|| (q.end == To::Stand(st)).then(|| (n, q.t.long()))));
        let mut m = std::mem::take(&mut self.soc.works.mills[k]);
        let spot = line.map_or(Spot::In { st, hand: 0 }, |(n, s)| Spot::On { line: n as u8, s });
        let n = m.thrown(&mut self.soc, What::Who(id), spot);
        if let Some(q) = m.load_mut(n) {
            (q.hand, q.seen_by, q.was, q.fresh, q.ease) = (by, seen, Some(from), 0.0, 0.9);
            q.seen_to = done::STRIPPED | done::WASHED | done::JUDGED;
            // (whatever it is that stands there wants them for what it does)
            q.fate = match s.q.kind { p::BOX_PRESS => Fate::Box, p::HAMMER => Fate::Hammer, p::JAW | p::TEETH | p::CRUCIBLE | p::SUMP => Fate::Jaw, p::STITCHER => Fate::Remade, _ => Fate::Apart };
            match s.q.kind { p::VALET => q.seen_to &= !done::STRIPPED, p::HOSE_CAGE => q.seen_to &= !done::WASHED, p::ASSAYER => q.seen_to &= !done::JUDGED, _ => {} }
        }
        if line.is_none() {
            let way = m.way_for(&self.soc, &f, st as usize, n);
            // (and if it cannot begin with them after all, nobody is left hanging in the air)
            if !m.begin(&mut self.soc, &f, st as usize, n, way) && !m.begin(&mut self.soc, &f, st as usize, n, 0) { m.comes_to_nothing(&mut self.soc, &f, st as usize, 0, n) }
        }
        self.soc.works.mills[k] = m;
        self.events.push(Event::Sound { name: "hook_on", at: mouth, loud: 0.6 });
        if let Some(a) = self.get_mut(id) {
            a.feel("fear", 0.8);
            a.feel("surprise", 0.6);
        }
        // (they are glad of any help)
        if let Some(c) = self.nearest_of_them(l, mouth, 11.0) {
            self.gloats_about(c, crate::life::gloat::Gloat::Brings, Some(by), Some(id), None, 0.8);
        }
        Ok(())
    }
    /// Something that is only a thing, into a machine: an arm, a coat. It gives it back if it has no use for it.
    pub(in crate::life) fn feeds_it(&mut self, l: Place, st: u8, s: super::super::item::Stack) -> Result<(), (super::super::item::Stack, String)> {
        let (k, f) = match self.plant_of(l) { Ok(q) => q, Err(e) => return Err((s, e)) };
        let q = &f.stands[st as usize];
        // (over the lip of the hatch, like anything else that is brought there: it is what the hatch is for)
        if let (p::HATCH, Some(x)) = (q.q.kind, s.lump.as_deref()) {
            self.soc.is_handed_in(What::Part(*x, None), PLAYER, l, None);
            return Ok(());
        }
        let hook = q.q.kind == p::LIBRARY;
        // (it is laid down where whatever comes along there waits as well, and not under its hands)
        let line = f.lines.iter().enumerate().find_map(|(n, q)| q.stops.iter().find(|t| t.stand == st).map(|t| (n, t.hold)).or_else(|| (q.end == To::Stand(st)).then(|| (n, q.t.long()))));
        let Some((n, at)) = line.filter(|(n, _)| f.lines[*n].t.how != How::Rail) else { return Err((s, format!("{} has no use for that.", super::super::bay::capital(q.rig.calls)))) };
        if !self.soc.works.mills[k].room(n, at, 0.4, &f) {
            return Err((s, "There is something in the way.".into()));
        }
        let what = match s.lump.as_deref() { Some(x) => What::Part(*x, None), None => What::Thing(s) };
        let mut m = std::mem::take(&mut self.soc.works.mills[k]);
        let id = m.thrown(&mut self.soc, what, Spot::On { line: n as u8, s: at });
        if let Some(q) = m.load_mut(id) { (q.fate, q.seen_to, q.fresh, q.ease) = (if hook { Fate::Apart } else { Fate::Jaw }, 31, 0.0, 0.5) }
        self.soc.works.mills[k] = m;
        Ok(())
    }
    /// Something that is nobody, off a belt or out of a stack, into somebody's bag.
    pub fn takes_it_off(&mut self, by: Id, l: Place, load: u32) -> Result<String, String> {
        let (k, f) = self.plant_of(l)?;
        let m = &self.soc.works.mills[k];
        let q = m.load(load).ok_or("It is gone.")?;
        let at = m.grip(&f, q, 0.0).map(|g| Vec3::from(g.at.translation)).ok_or("It is gone.")?;
        if !self.within_arms(by, at) {
            return Err("That is out of reach.".into());
        }
        let stack = match &q.what {
            What::Part(x, None) => super::super::item::Stack::part(*x),
            What::Thing(s) => s.clone(),
            What::Ingot(n) => super::super::item::Stack::new(super::super::item::SCRAP, (n / 12.0).clamp(1.0, 4.0) as u16),
            What::Part(..) => return Err("It weighs as much as whoever it was.".into()),
            What::Loose(..) => return Err("It runs out between your fingers.".into()),
            _ => return Err("That is nothing one could put in a bag.".into()),
        };
        if self.soc.p(by).bag.slots.iter().all(|s| s.is_some()) {
            return Err("There is no room left in the bag.".into());
        }
        let name = stack.name();
        self.soc.works.mills[k].is_taken(load);
        let owner = self.soc.lots.get(&l).map_or(0, |f| f.owner);
        let worth = stack.lump.as_ref().map_or(2.0, |x| x.worth());
        let _ = self.soc.p_mut(by).bag.add(super::super::item::Stack { owner, ..stack });
        self.events.push(Event::Sound { name: "cloth", at, loud: 0.3 });
        if by == PLAYER && owner != 0 {
            self.caught(owner, worth);
        }
        Ok(name)
    }
}
