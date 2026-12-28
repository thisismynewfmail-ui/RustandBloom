//! The plant goes, by the second.
//!
//! There is one way it goes, and it is this one: a twentieth of a second at a time while somebody stands beside it, and a second at a time when nobody does. What is
//! on a track goes on until something is in its way, or until it comes to a machine that wants it; a machine that has nothing in its hands takes what has
//! stopped before it, and goes through its beats, and at the moment of each it does what that says (`flow.rs`). When there is no room for what it is to
//! hand on it stands there with it and waits; and so whoever stops one thing stops, after a while, everything behind it.

use super::floor::{Floor, To};
use super::*;
use crate::civ::track::How;
use crate::rng::{hash, Rng};
use crate::world::props::p;
use crate::world::rig::{Does, Touch};
use glam::Vec3;

/// How far apart they hang on the rail, and lie on a belt, metres.
pub const GAP: f32 = 2.5;
pub const BELT_GAP: f32 = 0.85;
/// Longer than this it has not been looked at: minutes. (While somebody is near, the stage sees to it twenty times a second.)
const AWAY: f64 = 1.6;
/// And longer than this nobody goes through it second by second any more.
const LONG: f64 = 2.0 * crate::time::DAY;

impl Society {
    /// Every plant that nobody is standing in goes on by the clock.
    pub(in crate::life) fn the_mills(&mut self) {
        let now = self.clock.t;
        for l in self.yards() {
            let Some(k) = self.mill_at(l) else { continue };
            let m = &mut self.works.mills[k];
            if now - m.seen > LONG || m.seen > now {
                m.seen = now - 60.0;
            }
            // (each of them at another moment, or all of them at once)
            let gap = now - m.seen;
            if gap < AWAY + 0.02 * (l.1 % 20) as f64 {
                continue;
            }
            self.run_mill(k, (gap / RATE) as f32, 1.0);
            // (nobody has been there to hear any of it)
            self.works.mills[k].news.clear();
            self.works.mills[k].seen = now;
        }
    }
    /// The houses that have one, in order.
    pub fn yards(&self) -> Vec<Place> {
        let mut v: Vec<Place> = self.lots.iter().filter(|(l, f)| f.trade == crate::civ::arch::RECYCLER && self.land.stands(**l)).map(|q| *q.0).collect();
        v.sort_unstable();
        v
    }
    /// Which of the plants is in that house. If nobody has asked for it yet, it is there from now on.
    pub fn mill_at(&mut self, l: Place) -> Option<usize> {
        let f = self.floor(l)?;
        if f.stands.is_empty() {
            return None;
        }
        let k = match self.works.mills.iter().position(|m| m.lot == l) {
            Some(k) => k,
            None => {
                self.works.mills.push(Mill { lot: l, seen: self.clock.t, pace: 1.0, cart: 20.0, alive: 200.0, ..Mill::default() });
                self.works.mills.len() - 1
            }
        };
        if !self.works.mills[k].suits(&f) {
            self.works.mills[k].refit(&f);
        }
        for (i, q) in self.works.mills[k].stations.iter_mut().enumerate() { q.seed = i as u32 * 0x9E37 + 77 }
        // (a world has been opened: what each of them is like is not written down, for it can be seen by looking)
        let bare: Vec<u32> = self.works.mills[k].loads.iter().filter(|l| l.cargo.is_none() && l.what != What::Yoke).map(|l| l.id).collect();
        if !bare.is_empty() {
            let mut m = std::mem::take(&mut self.works.mills[k]);
            for id in bare { m.measured(self, id); }
            self.works.mills[k] = m;
        }
        if !self.works.mills[k].begun {
            self.works.mills[k].begun = true;
            self.first_morning(k, &f);
        }
        Some(k)
    }
    /// So many seconds of one of them, so many at a time.
    pub fn run_mill(&mut self, k: usize, secs: f32, step: f32) {
        let l = self.works.mills[k].lot;
        let Some(f) = self.floor(l) else { return };
        // (it is out of the books meanwhile, for what it does to people goes through all of them)
        let mut m = std::mem::take(&mut self.works.mills[k]);
        let n = (secs / step).ceil().clamp(1.0, 6000.0) as usize;
        let h = secs / n as f32;
        for _ in 0..n {
            m.tick(self, &f, h);
        }
        self.works.mills[k] = m;
    }
}

impl Mill {
    /// Is it what stands in the house?
    fn suits(&self, f: &Floor) -> bool {
        self.stations.len() == f.stands.len() && self.lines.len() == f.lines.len() && self.stations.iter().zip(&f.stands).all(|(a, b)| a.kind == b.q.kind)
    }
    /// The house has been drawn, or drawn anew: every machine begins from the beginning, and whoever was on their way is at the beginning of the rail again.
    fn refit(&mut self, f: &Floor) {
        let was = std::mem::take(&mut self.stations);
        self.stations = f.stands.iter().map(|s| Station { kind: s.q.kind, full: was.iter().find(|o| o.kind == s.q.kind).map_or(0.0, |o| o.full), ..Station::default() }).collect();
        self.lines = vec![Going::default(); f.lines.len()];
        self.loads.retain(|l| l.what.who().is_some());
        let rail = f.lines.iter().position(|l| l.t.how == How::Rail && !l.t.round).unwrap_or(0) as u8;
        let belt = f.lines.iter().position(|l| l.t.how == How::Belt).unwrap_or(0) as u8;
        for (n, l) in self.loads.iter_mut().enumerate() {
            l.spot = Spot::On { line: if l.cargo.is_some_and(|c| c.sort != crate::world::rig::Sort::Body) { belt } else { rail }, s: GAP * n as f32 };
            (l.was, l.waits) = (None, 0);
        }
    }

    /// A little of it.
    pub(super) fn tick(&mut self, s: &mut Society, f: &Floor, h: f32) {
        self.t += h as f64;
        // (with nobody there to see it whoever has a hand on a lever takes it off again all the same. On the stage there is a word to it: `teases`)
        if h > 0.11 { self.goes_on_after_all(); }
        self.whoever_is_gone(s, f);
        for k in 0..self.stations.len() {
            self.turn(s, f, k, h);
        }
        for k in 0..self.lines.len() {
            self.along(s, f, k, h);
        }
        for l in &mut self.loads {
            l.fresh += h;
        }
        self.steps_up(f);
        self.throws_the_points(s, f);
        self.minds_the_shop(s, f, h);
        self.is_minded(s, h);
        self.comes_in(s, f, h);
    }
    pub(super) fn say(&mut self, n: News) {
        // (nobody listens to all of them)
        if self.news.len() < 64 {
            self.news.push(n);
        }
    }

    /// Whoever has been taken off it, or got away, or is not alive any more, is not on it.
    fn whoever_is_gone(&mut self, s: &mut Society, f: &Floor) {
        for k in (0..self.loads.len()).rev() {
            let Some(id) = self.loads[k].what.who() else { continue };
            let there = s.p(id).alive() && s.p(id).droid.as_ref().is_some_and(|d| d.berth == crate::droid::Berth::Line(self.loads[k].id));
            if there {
                continue;
            }
            match self.loads[k].spot {
                // the yoke they hung in goes on without them. (On a belt there is none, and in the shaft it would lie in everybody's way)
                Spot::On { line, .. } if f.lines[line as usize].t.how == How::Rail && self.loads[k].waits == 0 => {
                    (self.loads[k].what, self.loads[k].cargo) = (What::Yoke, None);
                }
                _ => { self.drop(k); }
            }
        }
    }
    /// It is not in the plant any more. Whatever machine had it stands there with nothing.
    pub(super) fn drop(&mut self, k: usize) -> Load {
        let l = self.loads.remove(k);
        if let Spot::In { st, hand } = l.spot {
            let q = &mut self.stations[st as usize];
            if q.hands[hand as usize] == l.id {
                q.hands[hand as usize] = 0;
                if hand == 0 && !q.idle() {
                    q.breaks_off();
                }
            }
        }
        for y in self.loads.iter_mut().filter(|y| y.waits == l.id) {
            y.waits = 0;
        }
        l
    }

    // ---------------------------------------------------------------- one machine

    fn turn(&mut self, s: &mut Society, f: &Floor, k: usize, h: f32) {
        let on = self.halt.is_none();
        let pace = self.pace.clamp(0.3, 2.0);
        let q = &mut self.stations[k];
        // (the button itself, the desk and the points go by hand)
        let lever = matches!(q.kind, p::STOP_POST | p::CONSOLE | p::RAIL_FORK);
        let goes = (on || lever) && q.halt.is_none();
        // it takes a while to get going, and longer to stop
        let want = if !goes { 0.0 } else if q.idle() { 0.4 } else { 1.0 };
        q.run = if want > q.run { (q.run + h / 1.4).min(want) } else { (q.run - h / 2.6).max(want) };
        q.own += h * q.run * pace;
        self.cools(k, h);
        if self.stations[k].idle() {
            self.stations[k].rest += h;
            if goes {
                // (whoever it was working on has been taken from it, and here is their arm)
                if self.stations[k].hands.iter().any(|h| *h != 0) { self.finished(s, f, k); }
                self.looks_for_work(s, f, k);
            }
            return;
        }
        if let Some(c) = self.held(k, 0).and_then(|l| l.cargo) { self.stations[k].had = Some(c) }
        let mut left = h * self.stations[k].run * pace;
        // (whatever has gone wrong, it does not go round here for ever)
        for _ in 0..64 {
            let q = &mut self.stations[k];
            let b = q.beat();
            let due = b.secs * b.when;
            if !q.did {
                if q.t + left < due {
                    q.t += left;
                    return;
                }
                left -= (due - q.t).max(0.0);
                q.t = q.t.max(due);
                // (whoever it was: they may be nobody any more when it has been done)
                let who = self.whoever_is_in(k).unwrap_or(0);
                if !self.does(s, f, k, b) {
                    // there is nobody to take it: it stands there with it
                    let q = &mut self.stations[k];
                    q.t = (due - 0.02).max(0.0);
                    return;
                }
                let q = &mut self.stations[k];
                if q.idle() {
                    return;
                }
                q.did = true;
                if b.does != Does::Nothing {
                    self.say(News::Did { st: k as u8, who });
                }
            }
            let q = &mut self.stations[k];
            if q.t + left < b.secs {
                q.t += left;
                return;
            }
            left -= b.secs - q.t;
            if !q.goes_over() {
                self.finished(s, f, k);
                return;
            }
            self.begins_beat(s, f, k);
        }
    }
    /// The next thing it does begins: whoever is in it notices.
    fn begins_beat(&mut self, s: &mut Society, f: &Floor, k: usize) {
        let (b, i) = (self.stations[k].beat(), self.stations[k].i);
        self.say(News::Beat { st: k as u8, i });
        let touch = (f.stands[k].rig.feels)(&b);
        if touch != Touch::Nothing {
            self.is_felt(s, f, k, touch);
        }
        // (now and then something gets into it that does not belong there)
        if self.stations[k].count > 3 && Rng::new(hash(self.stations[k].dice as u64, &[i as i64, 0x7A3])).chance(0.0011) {
            self.stations[k].jam = 1.0;
            self.stations[k].halt = Some(Halt { by: 0, since: self.t, why: Why::Jam });
            self.say(News::Halted { st: Some(k as u8) });
        }
    }

    /// It has nothing in its hands: is there anything before it that it wants?
    fn looks_for_work(&mut self, s: &mut Society, f: &Floor, k: usize) {
        // (first whoever is right before it: they lie where it would put the next one down)
        let stepping = self.is_stepping_up(s, f, k);
        if !stepping && self.on_request(s, f, k) {
            return;
        }
        let mut next: Option<u32> = self.at_the_counter(f, k);
        let mut over = None;
        for l in self.loads.iter().filter(|_| next.is_none()) {
            let Spot::On { line, s: at } = l.spot else { continue };
            if l.what == What::Yoke {
                continue;
            }
            let t = &f.lines[line as usize];
            let last = t.end == To::Stand(k as u8) && at >= t.t.long() - 0.03;
            // (whoever is only going by, because the next one that does the same has nothing to do, is let go by)
            if !last && !t.stops.iter().any(|q| q.stand == k as u8 && (q.s - at).abs() < 0.03 && !self.further_on(f, line as usize, q.stand, q.s)) {
                continue;
            }
            if self.wanted(s, f, k, l.id) {
                next = Some(l.id);
                break;
            }
            // (what it does not want may go by. But there is nothing after the end of a line, and more is coming)
            if last { over = Some(l.id) }
        }
        if let Some(id) = next {
            let way = self.way_for(s, f, k, id);
            if !self.begin(s, f, k, id, way) && !self.begin(s, f, k, id, 0) {
                self.is_passed_over(s, f, k, id);
            }
            return;
        }
        if let Some(id) = over {
            return self.is_passed_over(s, f, k, id);
        }
        if stepping {
            return;
        }
        self.sees_to_its_own(s, f, k);
    }
    /// It can do nothing with that, whatever it is: nothing is to be held up for it. If it is only going by it goes on; and at the end of a line it is taken off.
    fn is_passed_over(&mut self, s: &mut Society, f: &Floor, k: usize, id: u32) {
        let Some(l) = self.load_mut(id) else { return };
        l.passed |= 1 << (k as u64 % 64);
        let ends = matches!(l.spot, Spot::On { line, .. } if f.lines[line as usize].end == To::Stand(k as u8));
        if ends || !matches!(l.spot, Spot::On { .. }) {
            self.comes_to_nothing(s, f, k, 0, id);
        }
    }
    /// It takes something into its hands, and will not stop before it is through with it.
    pub(super) fn begin(&mut self, s: &mut Society, f: &Floor, k: usize, id: u32, way: u8) -> bool {
        let dice = hash(s.seed, &[self.lot.0 as i64, self.lot.1 as i64, k as i64, self.stations[k].count as i64, id as i64, 0x5EED]) as u32;
        let c = self.measured(s, id);
        let c = Cargo { to: self.where_to(s, f, k, id), ..c };
        let plan = f.stands[k].rig.planned(way, &c, dice);
        let Some(n) = self.loads.iter().position(|l| l.id == id) else { return false };
        if plan.is_empty() {
            return false;
        }
        // (from where they are just now: somebody may still be lifting them up to it)
        let from = self.grip(f, &self.loads[n], 0.0).map(|g| g.at);
        // whoever hung on the rail leaves their yoke there
        if let Spot::On { line, s: at } = self.loads[n].spot {
            if f.lines[line as usize].t.how == How::Rail {
                s.works.next += 1;
                let mut y = Load::new(s.works.next, What::Yoke, Spot::On { line, s: at }, self.loads[n].seed);
                y.waits = id;
                self.loads.push(y);
            }
        }
        // (whoever has been standing in the queue steps up by themselves)
        let walks = matches!(self.loads[n].spot, Spot::Kept { st, .. } if f.stands[st as usize].q.kind == p::WAIT_MARK);
        let l = &mut self.loads[n];
        (l.spot, l.was, l.fresh, l.to, l.cargo) = (Spot::In { st: k as u8, hand: 0 }, from, 0.0, c.to, Some(c));
        l.ease = if walks { 1.3 } else { super::view::EASE };
        let q = &mut self.stations[k];
        q.sets_out(way, plan, dice, Some(c));
        q.hands = [0; 8];
        q.hands[0] = id;
        self.begins_beat(s, f, k);
        true
    }
    /// The same for what has nobody in it and never will: the points, the desk, the button. It only goes through its motions, and stays as it was put.
    pub(super) fn goes_through(&mut self, seed: u64, f: &Floor, k: usize, way: u8) -> bool {
        if !self.stations[k].idle() || f.stands[k].rig.ways.len() <= way as usize {
            return false;
        }
        let dice = hash(seed, &[k as i64, self.stations[k].count as i64, way as i64, 0x90E5]) as u32;
        let plan = f.stands[k].rig.planned(way, &Cargo::only_head(), dice);
        let q = &mut self.stations[k];
        q.sets_out(way, plan, dice, None);
        q.hands = [0; 8];
        self.say(News::Beat { st: k as u8, i: 0 });
        true
    }
    /// Something has been done about all of it, up there or anywhere else in the house: the levers of the desk go with it. (`world::rigs::desk` has them in this order.)
    pub(in crate::life) fn at_the_desk(&mut self, seed: u64, f: &Floor, way: u8) {
        for k in (0..f.stands.len()).filter(|k| f.stands[*k].q.kind == p::CONSOLE) {
            self.goes_through(seed, f, k, way);
        }
    }
    /// The points are thrown before whoever is next gets there, and the buttons go in and out with what they are for.
    pub(super) fn throws_the_points(&mut self, s: &Society, f: &Floor) {
        for k in 0..f.stands.len() {
            let st = &f.stands[k];
            let way = match st.q.kind {
                p::RAIL_FORK => {
                    let here = Vec3::from(st.at.translation);
                    // which line it is over, where another goes off it, and whoever comes to that next
                    let next = f.lines.iter().enumerate().filter(|l| l.1.t.how == How::Rail).find_map(|(n, l)| {
                        let q = l.forks.iter().find(|q| (l.t.at(q.0).0 - here).length() < 3.0)?;
                        let who = self.loads.iter().filter_map(|x| match x.spot { Spot::On { line, s: at } if line as usize == n && at <= q.0 && q.0 - at < 4.5 => Some((q.0 - at, x.id)), _ => None }).min_by(|a, b| a.0.total_cmp(&b.0))?;
                        Some(self.turns_off(s, f, q.1, who.1) as u8)
                    });
                    match next { Some(w) => w, None => continue }
                }
                p::STOP_POST => (self.halt.is_none()) as u8,
                _ => continue,
            };
            if self.stations[k].way != way { self.goes_through(s.seed, f, k, way); }
        }
    }
    /// It is through with it. Whatever it still has in its hands stays where it is, if it is a place where things stay.
    fn finished(&mut self, s: &mut Society, f: &Floor, k: usize) {
        let hands = std::mem::take(&mut self.stations[k].hands);
        for (h, id) in hands.into_iter().enumerate().filter(|h| h.1 != 0) {
            self.left_with(s, f, k, h as u8, id);
        }
    }

    // ---------------------------------------------------------------- one track

    fn along(&mut self, s: &mut Society, f: &Floor, k: usize, h: f32) {
        let line = &f.lines[k];
        let on = self.halt.is_none() && self.lines[k].halt.is_none();
        let pace = self.pace.clamp(0.3, 2.0);
        let q = &mut self.lines[k];
        q.run = if on { (q.run + h / 1.4).min(1.0) } else { (q.run - h / 2.2).max(0.0) };
        // (what falls falls, whatever has been switched off)
        let v = line.t.speed * if line.t.how == How::Chute { 1.0 } else { q.run * pace };
        q.far += (v * h) as f64;
        let long = line.t.long();
        let gap = if f.cold == Some(k as u8) { super::cold::CLOSE } else if line.t.how == How::Rail { GAP } else if line.t.how == How::Chute { 0.3 } else { BELT_GAP };
        let mut order: Vec<(f32, u32)> = self.loads.iter().filter_map(|l| match l.spot { Spot::On { line, s } if line as usize == k => Some((s, l.id)), _ => None }).collect();
        if order.is_empty() {
            return;
        }
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        let puts: Vec<f32> = if line.t.how == How::Belt { self.wants_to_put_down(f, k) } else { vec![] };
        // (whoever comes last on one that goes round has the first before them)
        let mut ahead = if line.t.round && order.len() > 1 { order[order.len() - 1].0 + long } else { f32::MAX };
        for (at, id) in order {
            let mut to = (at + v * h).min((ahead - gap).max(at));
            // ---- somebody has come for whoever hangs there: a yoke that waits does not go anywhere
            let Some(l) = self.load(id) else { continue };
            // (and no longer than that has them: whoever has come out of it as something else, or by another door, is not going to need it any more)
            let waits = l.waits != 0 && self.load(l.waits).is_some_and(|o| matches!(o.spot, Spot::In { .. }));
            let (yoke, stale) = (l.what == What::Yoke, l.waits != 0 && !waits);
            if waits {
                to = at;
            }
            if stale { if let Some(l) = self.load_mut(id) { l.waits = 0 } }
            if !yoke {
                for q in line.stops.iter().filter(|q| q.s >= at - 1e-3 && q.hold <= to) {
                    if !self.wanted(s, f, q.stand as usize, id) || self.further_on(f, k, q.stand, q.s) {
                        continue;
                    }
                    // (whoever is on that step already, and finds that it has got its hands full after all, goes by. It wants to put that down just there)
                    if q.hold < q.s && at > q.hold + 0.02 && !self.stations[q.stand as usize].idle() {
                        continue;
                    }
                    // (it takes the last step when there is nobody on it and somebody has their hands free)
                    if q.hold < q.s && at <= q.hold + 0.02 && !self.may_step_up(k, q, id) {
                        to = q.hold.max(at);
                        break;
                    }
                    if q.s <= to {
                        to = q.s;
                        break;
                    }
                }
            }
            // ---- somebody beside the belt has something to put down, and no gap to put it into: whoever is not past that yet lets them
            if line.t.how == How::Belt {
                for put in &puts {
                    if at < put - 0.55 && to > put - 0.55 { to = (put - 0.55).max(at) }
                }
            }
            let (mut gone, till) = (false, to);
            for (fs, other) in line.forks.iter().filter(|q| q.0 > at && q.0 <= till) {
                if self.turns_off(s, f, *other, id) {
                    if self.room(*other as usize, 0.0, gap, f) {
                        self.moves_to(id, *other, to - fs);
                        gone = true;
                    } else {
                        // (there is somebody there. They wait, and do not go wherever the others go)
                        to = (fs - 1e-3).max(at);
                    }
                    break;
                }
            }
            if gone {
                continue;
            }
            // (an empty yoke goes where the rail goes, and no further: there is a hook for them on the wall)
            if yoke && !waits && !line.t.round && to >= long && !matches!(line.end, To::Track(t, _) if f.lines[t as usize].t.how == How::Rail) {
                if let Some(n) = self.loads.iter().position(|q| q.id == id) { self.drop(n); }
                continue;
            }
            if !line.t.round && to >= long {
                match line.end {
                    // (a chain has trays, and one has to wait for the next, there where one is)
                    To::Track(t, up) if f.lines[t as usize].t.how == How::Lift => {
                        if let Some(d) = self.tray(t as usize, up, f.lines[t as usize].t.speed * h).filter(|d| self.room(t as usize, up + *d, gap, f)) {
                            self.moves_to(id, t, up + d);
                            continue;
                        }
                        to = long;
                    }
                    // (it falls fast, and lies still at once: how far it is carried on goes by what carries it from there)
                    To::Track(t, at) if self.room(t as usize, at + (to - long) * (f.lines[t as usize].t.speed / line.t.speed.max(0.01)).min(1.0), if f.cold == Some(t) { super::cold::CLOSE } else { gap }, f) => {
                        self.moves_to(id, t, at + (to - long) * (f.lines[t as usize].t.speed / line.t.speed.max(0.01)).min(1.0));
                        if f.cold == Some(t) { let now = self.t; if let Some(l) = self.load_mut(id) { l.hung = now } }
                        continue;
                    }
                    To::Nowhere => {
                        self.comes_to_the_end(s, f, k, id);
                        continue;
                    }
                    _ => to = long,
                }
            }
            if line.t.round && to >= long {
                to -= long;
            }
            ahead = if line.t.round && to < at { to + long } else { to };
            let Some(l) = self.load_mut(id) else { continue };
            l.spot = Spot::On { line: k as u8, s: to };
            let now = if to < at { v } else { (to - at) / h.max(1e-4) };
            l.swings(now, h);
        }
    }
    /// Where along that belt somebody stands just now with something in their hand that is to go on it, and it is time.
    fn wants_to_put_down(&self, f: &Floor, line: usize) -> Vec<f32> {
        self.stations.iter().enumerate().filter_map(|(st, q)| {
            let b = q.beat();
            let Does::Gives(h, port) = b.does else { return None };
            if q.did || q.idle() || q.hands[h.min(7) as usize] == 0 || q.t + 0.05 < b.secs * b.when {
                return None;
            }
            match f.stands[st].outs.get(port as usize) { Some(To::Track(k, put)) if *k as usize == line => Some(*put), _ => None }
        }).collect()
    }
    /// Has one of the trays of that chain just come by, `up` metres along it, where something is waiting to be put on it? Then how far on it is by now, metres. (`world::rigs::points` draws the chain
    /// by the same count: two metres from one to the next, and the first of them where the chain began.)
    fn tray(&self, line: usize, up: f32, step: f32) -> Option<f32> {
        let past = (self.lines[line].far - 0.75 - up as f64).rem_euclid(2.0) as f32;
        (past <= step + 0.02).then_some(past)
    }
    fn moves_to(&mut self, id: u32, line: u8, s: f32) {
        if let Some(l) = self.load_mut(id) {
            l.spot = Spot::On { line, s: s.max(0.0) };
        }
    }
    /// Is there a place for it there, between the others?
    pub(super) fn room(&self, line: usize, s: f32, gap: f32, f: &Floor) -> bool {
        let long = f.lines[line].t.long();
        !self.loads.iter().any(|l| match l.spot {
            Spot::On { line: k, s: at } if k as usize == line => { let d = (at - s).abs(); d < gap * 0.9 || f.lines[line].t.round && long - d < gap * 0.9 }
            _ => false,
        })
    }
    /// Before a machine that takes things off a belt: may the next of them come up to it?
    fn may_step_up(&self, line: usize, q: &super::floor::Stop, id: u32) -> bool {
        let m = &self.stations[q.stand as usize];
        m.idle() && m.halt.is_none() && m.asked.is_none() && !self.loads.iter().any(|l| l.id != id && matches!(l.spot, Spot::On { line: k, s } if k as usize == line && s > q.hold + 0.02 && s < q.s + 0.6))
    }
    /// Is somebody on that step now, whom it wants?
    fn is_stepping_up(&self, s: &Society, f: &Floor, k: usize) -> bool {
        self.loads.iter().any(|l| match l.spot {
            Spot::On { line, s: at } if l.what != What::Yoke => f.lines[line as usize].stops.iter().any(|q| q.stand == k as u8 && q.hold < q.s && at > q.hold + 0.02 && at < q.s + 0.03) && self.wanted(s, f, k, l.id),
            _ => false,
        })
    }
    /// There are two of them beside that rail, and the one after this has nothing to do: they may go on to that one.
    fn further_on(&self, f: &Floor, line: usize, stand: u8, s: f32) -> bool {
        let kind = f.stands[stand as usize].q.kind;
        f.lines[line].stops.iter().filter(|q| q.s > s + 0.1 && f.stands[q.stand as usize].q.kind == kind).any(|q| {
            self.stations[q.stand as usize].idle() && self.stations[q.stand as usize].halt.is_none() && !self.loads.iter().any(|l| matches!(l.spot, Spot::On { line: k, s: at } if k as usize == line && at > s + 0.05 && at < q.s + 0.3))
        })
    }
    /// How much it swells or cools by itself.
    fn cools(&mut self, k: usize, h: f32) {
        let q = &mut self.stations[k];
        let busy = !q.idle();
        let to = match q.kind { p::CRUCIBLE => 0.55 + 0.45 * busy as u8 as f32, p::JAW | p::TEETH | p::HAMMER => 0.7 * busy as u8 as f32, _ => 0.0 };
        q.heat += (to - q.heat) * (h * 0.02).min(1.0);
    }
}

impl Load {
    pub fn new(id: u32, what: What, spot: Spot, seed: u32) -> Load {
        Load { id, what, spot, fate: Fate::New, seen_to: 0, from: 0, since: 0.0, wish: None, hand: 0, seen_by: vec![], shown: 0.0, seed, waits: 0, turn: still(), off: [0.0; 3], was: None, fresh: 9.0, ease: super::view::EASE, swing: [0.0; 4], v: 0.0, cargo: None, to: 0, passed: 0, hung: 0.0 }
    }
    /// Whoever hangs lags behind when it starts, and goes on when it stops.
    fn swings(&mut self, v: f32, h: f32) {
        if h > 0.11 {
            (self.swing, self.v) = ([0.0; 4], v);
            return;
        }
        let a = ((v - self.v) / h.max(1e-3)).clamp(-3.0, 3.0);
        self.v = v;
        let [x, z, vx, vz] = &mut self.swing;
        // (a body on a yoke is a pendulum of a metre and a half)
        *vx += (-6.5 * *x - 0.55 * *vx - a * 38.0) * h;
        *vz += (-6.5 * *z - 0.55 * *vz) * h;
        (*x, *z) = ((*x + *vx * h).clamp(-32.0, 32.0), (*z + *vz * h).clamp(-24.0, 24.0));
    }
}
