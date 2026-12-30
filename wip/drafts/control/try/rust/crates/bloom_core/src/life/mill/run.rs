//! The one hand on all of it: the same for the works one stands in and for those three countries away ([`Society::the_mills`]).
//!
//! The clockwork (`bloom_mill::flow`) says what has happened, one thing after the other, and here it is answered: somebody has gone past a switch, a station has nothing to do, a deed
//! is due, a job is over. The works one stands in is run at every step, the others when two of the world's minutes have gathered; what comes of it is the same, for nothing in it asks how
//! long the step was: everything has its thousandth of a second, everything in the books is dated by that ([`Mill::minute`]), and the dice are thrown anew for every single thing.
//!
//! Nobody else's dice are touched: while a works runs, the world's own are laid aside.

use super::deeds::as_she_shows;
use super::great_house::named;
use super::ledger::seat;
use super::victims::{fights, mind_of};
use super::{built_in, key, place_of, Id, Lever, Mill, Place, Step, Task, BUILT, GATE};
use crate::civ::own::mill::{in_the_world, layout};
use crate::droid::pressed::{what_comes_out, How};
use crate::droid::Berth;
use crate::life::live::yaw_of;
use crate::life::society::Society;
use crate::rng::{hash, Rng};
use crate::time::DAY;
use bloom_mill::body::Part;
use bloom_mill::flow::{circuit, Graph, Hap, Kind, Ms, Runs, St, Tok, Tr, Um, Where, BEAT};
use bloom_mill::plan;
use bloom_mill::rig::Rig;
use bloom_mill::score::{Deed, Voice, What as Cue};
use bloom_mill::station::{self, dock, rattle_plate, Job, Make, Mind, Spec};
use bloom_mill::works::{suits, Errand, Letter, Offer, What, ASIDE, ROW};
use glam::{Affine3A, Vec3};
use std::sync::{Arc, OnceLock};

/// Those that nobody is in are looked at when so many of the world's minutes have gathered, one after the other; and what is longer ago than that has not been seen by anybody.
const GATHERS: f64 = 2.0;
const LONGEST: f64 = 2.0 * DAY;
/// So far from the middle of each of the four behind the Intake the belt leaves it, metres.
const ENDS: f32 = 2.3;
/// With nobody at the lever everything takes so much longer: it goes by the relay.
const ALONE: f32 = 1.6;

/// A machine without skin and paint: what its scores are written on.
pub struct Bones {
    pub make: &'static Make,
    pub spec: Spec,
    pub rig: Rig,
}
/// Those of a house, each put together when somebody first asks for it.
pub fn bones(house: u8, s: St) -> Option<&'static Bones> {
    static ALL: [OnceLock<Vec<OnceLock<Option<Bones>>>>; plan::HOUSES as usize] = [const { OnceLock::new() }; plan::HOUSES as usize];
    let h = house.min(plan::HOUSES - 1);
    let v = ALL[h as usize].get_or_init(|| layout(h).machines.iter().map(|_| OnceLock::new()).collect());
    v.get(s as usize)?.get_or_init(|| {
        let m = layout(h).machines.get(s as usize)?;
        let make = station::by_id(m.make)?;
        Some(Bones { make, spec: m.spec, rig: make.bones(&m.spec) })
    }).as_ref()
}
/// The plan of a house, with every way as long as the house has laid it.
pub fn plan_of(house: u8) -> &'static Arc<Graph> {
    static ALL: [OnceLock<Arc<Graph>>; plan::HOUSES as usize] = [const { OnceLock::new() }; plan::HOUSES as usize];
    let h = house.min(plan::HOUSES - 1);
    ALL[h as usize].get_or_init(|| Arc::new(plan::graph(h, &|id| layout(h).long(id))))
}

/// What is being played at a station: when what is done, what hurts, and what may be said.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Going {
    pub long: Ms,
    pub deeds: Vec<(Ms, Deed)>,
    pub hurts: Vec<(Ms, f32)>,
    pub says: Vec<(Ms, Voice, &'static str)>,
    /// what a press will have made of each who is in it: into what, how large, and how far up they will have run
    pub ends: Vec<Option<(How, Vec3, f32)>>,
    /// when a head comes off, if one does: in a great house that falls on a beat of the wall (`Works::slow`)
    pub hinge: Option<Ms>,
    /// of a thing that is put down on the belt behind the row: which, and how far that is before the end of the machine, micrometres (`Works::leaves_at`)
    pub back: Vec<(u8, Um)>,
}
impl Going {
    /// Written out of a task, the same every time.
    pub fn of(b: &Bones, t: &Task) -> Going {
        let slow = t.slow.clamp(0.2, 5.0) as f64;
        let ms = |x: f32| (x.max(0.0) as f64 * slow * 1000.0).round() as Ms;
        // (a machine that cannot say what it would do does nothing to anybody, and is done after ten seconds)
        let Ok(s) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (b.make.score)(&b.rig, &b.spec, &t.job))) else { return Going { long: ms(10.0), ..Going::default() } };
        let mut g = Going { long: ms(s.long).max(500), ..Going::default() };
        for c in &s.cues {
            match c.what {
                Cue::Deed(d) => g.deeds.push((ms(c.t).min(g.long), d)),
                Cue::Hurt(x) => g.hurts.push((ms(c.t), x)),
                Cue::Say(who, about) => g.says.push((ms(c.t), who, about)),
                _ => {}
            }
        }
        g.deeds.sort_by_key(|d| d.0);
        g.deeds.truncate(250);
        g.hinge = g.deeds.iter().find(|d| matches!(d.1, Deed::Off(Part::Head, _))).map(|d| d.0);
        g.ends = (0..3).map(|k| s.in_the_end(k).map(|c| what_comes_out(&c))).collect();
        if ROW.contains(&b.make.id) {
            for c in &s.cues {
                let Cue::Deed(Deed::Out(k, 1)) = c.what else { continue };
                let mut p = b.rig.still();
                s.pose(&mut p, c.t);
                let Some(at) = b.rig.solve(&p, &[]).things.get(k as usize).map(|a| a.translation.x) else { continue };
                g.back.push((k, ((at + ENDS).clamp(0.0, 2.0 * ENDS - 0.2) * 1e6) as Um));
            }
        }
        g
    }
}

impl Mill {
    /// What the world's clock says when this one says that.
    pub fn minute(&self, at: Ms) -> f64 {
        self.zero.0 + (at as f64 - self.zero.1 as f64) * self.zero.2 as f64 / 1000.0
    }
    /// Whose head runs a station: the first of those who are built into it, if they are awake.
    pub(in crate::life) fn runs_it(&self, s: St) -> Id {
        self.built.iter().filter(|b| b.0 == s).min_by_key(|b| b.1).map_or(0, |b| b.2)
    }
    /// Nobody has been near it yet, and nobody has been counted who works there: that there are some goes without saying.
    pub(super) fn unseen(&self) -> bool {
        !self.full && self.crew.is_empty() && self.built.is_empty()
    }
    pub(in crate::life) fn task(&self, s: St) -> Option<&Task> {
        self.tasks.iter().find(|t| t.0 == s).map(|t| &t.1)
    }
    /// Nowhere any more: whatever hangs goes back on to the Line where there is room, a head is put on the wall, and everything else lies in the yard.
    fn stands_again(&mut self, g: &Graph, t: Tok) {
        let f = &self.works.flow;
        let Some(x) = f.get(t).filter(|x| x.at == Where::Floor) else { return };
        let (hung, what) = (x.c.docket.framed || x.c.docket.what == What::Frame, x.c.docket.what);
        let way = hung.then(|| (0..g.ways.len() as Tr).find(|w| { let q = &g.ways[*w as usize]; q.main && q.kind == Kind::Rail && f.room(g, *w) && f.clear(g, *w) })).flatten();
        if let Some(w) = way { self.works.flow.put(t, w); return; }
        if let Some(s) = named(g, match what { What::Frame => "hang", What::Head | What::Table | What::Work | What::Ware => "vault", _ => "yard" }) { self.works.keep(s, t, None); }
    }
    /// Is everybody where they are written down to be, once?
    pub fn sound(&self, g: &Graph) -> Result<(), String> {
        self.works.sound(g)?;
        let mut v: Vec<Id> = self.souls().map(|s| s.1).collect();
        v.sort_unstable();
        if let Some(w) = v.windows(2).find(|w| w[0] == w[1]) { return Err(format!("{} is in two places", w[0])); }
        for (s, p) in self.works.flow.posts.iter().enumerate() {
            if p.run.is_some() != self.task(s as St).is_some() { return Err(format!("{}: a job without a task, or a task without a job", g.posts[s].id)); }
        }
        Ok(())
    }
}

impl Society {
    /// The plan that a works goes by.
    pub(in crate::life) fn plan_at(&mut self, l: Place) -> Option<Arc<Graph>> {
        if let Some(g) = self.works.mills.plans.get(&l) { return Some(g.clone()); }
        let g = plan_of(self.works.mills.at(l)?.house).clone();
        self.works.mills.plans.insert(l, g.clone());
        self.wakes_up(l, &g);
        self.has_as_many_frames_as_the_others(l, &g);
        Some(g)
    }
    /// A works out of a world in which there were half as many. (Whoever hangs there already hangs where they hung; the others come of themselves, as soon as somebody stands there.)
    fn has_as_many_frames_as_the_others(&mut self, l: Place, g: &Graph) {
        let big = self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier >= 2;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let (has, all) = (m.works.frames(), bloom_mill::plan::frames(m.house) + 5);
        if has >= all { return; }
        m.works.more_frames(g, all - has);
        if m.full { m.works.rules.keep = bloom_mill::works::Rules::crowded(m.house, big); }
    }
    /// A works that has been written down and is opened again. Stations and ways may have other numbers by now, and the machines other scores: whoever was in the middle of something is in
    /// the middle of it still, and between the same two deeds.
    fn wakes_up(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let now: [Vec<String>; 2] = [g.posts.iter().map(|p| p.id.to_string()).collect(), g.ways.iter().map(|w| w.id.clone()).collect()];
        if m.names != now {
            if !m.names[0].is_empty() {
                let old = std::mem::take(&mut m.names);
                let st = |s: St| old[0].get(s as usize).and_then(|n| g.find(n));
                m.tasks = std::mem::take(&mut m.tasks).into_iter().filter_map(|(s, t)| Some((st(s)?, t))).collect();
                m.built = std::mem::take(&mut m.built).into_iter().filter_map(|(s, k, i)| Some((st(s)?, k, i))).collect();
                m.works.last = std::mem::take(&mut m.works.last).into_iter().filter_map(|(s, w)| Some((st(s)?, w))).collect();
                for h in &mut m.crew { h.at = None; }
                m.stopped = std::mem::take(&mut m.stopped).into_iter().filter_map(|(w, by, at)| Some((match w {
                    Lever::Station(s) => Lever::Station(st(s)?),
                    Lever::Way(w) => Lever::Way(old[1].get(w as usize).and_then(|n| g.find_way(n))?),
                    w => w,
                }, by, at))).collect();
                for t in &mut m.lots { for (_, x) in &mut t.steps { if let Step::Ended(s) = x { *s = st(*s).unwrap_or(*s); } } }
                let lost = m.works.flow.renumber(&old, g);
                // (a way that is not there any more: whoever was on it begins again at the wheel, and whatever it was lies in the yard)
                for t in lost { m.stands_again(g, t); }
            }
            m.names = now;
        }
        // (and some ways are shorter than they were, for the house has been drawn anew: nobody stands where there is no way any more)
        for t in m.works.flow.shortened(g) { m.stands_again(g, t); }
        let house = m.house;
        // (whoever is built into one of them has its number in their berth)
        for (s, k, id) in m.built.clone() { if let Some(d) = self.people.get_mut(id as usize).and_then(|q| q.droid.as_deref_mut()) { if d.berth.line().is_some_and(|b| b.1 >= BUILT) { d.berth = Berth::Line(key(l), built_in(s, k)); } } }
        for s in 0..g.posts.len() as St {
            let Some(m) = self.works.mills.at_mut(l) else { return };
            if m.works.flow.posts[s as usize].run.is_none() { m.tasks.retain(|t| t.0 != s); continue; }
            let Some(p) = bones(house, s).and_then(|b| m.task(s).map(|t| Going::of(b, t))) else { m.works.flow.cut_short(s); continue };
            if let Some(r) = &mut m.works.flow.posts[s as usize].run {
                let due: Vec<Ms> = p.deeds.iter().map(|d| d.0).collect();
                if r.due != due || r.long != p.long {
                    r.done = r.done.min(due.len() as u8);
                    let from = r.done.checked_sub(1).map_or(0, |k| due[k as usize]);
                    let to = due.get(r.done as usize).copied().unwrap_or(p.long);
                    (r.t, r.due, r.long) = (r.t.clamp(from, to.max(from)).min(p.long), due, p.long);
                }
            }
            self.works.mills.going.insert((l, s), Arc::new(p));
        }
        self.has_a_row_from_now_on(l, g);
    }

    // ------------------------------------------------------------- the hours

    /// All of them, as far as the clock has got.
    pub(in crate::life) fn the_mills(&mut self) {
        if !self.works.mills.fitted { self.fits_out_the_mills(); }
        let now = self.clock.t;
        for k in 0..self.works.mills.all.len() {
            let (l, m) = &self.works.mills.all[k];
            let (l, gone) = (*l, now - m.seen);
            let due = if self.works.mills.watched == Some(l) { 0.0 } else { GATHERS };
            if (0.0..due).contains(&gone) { continue; }
            self.runs_on(l, now);
        }
    }
    /// One of them, up to such a minute.
    pub(in crate::life) fn runs_on(&mut self, l: Place, to: f64) {
        let Some(g) = self.plan_at(l) else { return };
        let pace = self.pace.max(1e-4);
        let Some(m) = self.works.mills.at_mut(l) else { return };
        if to - m.seen > LONGEST { (m.seen, m.zero.2) = (to - LONGEST, 0.0); } else if to < m.seen { (m.seen, m.zero.2) = (to, 0.0); }
        // (as long as the hours are as long as they were it goes by the same beginning, and no step of it rounds anything off)
        if m.zero.2 != pace { m.zero = (m.seen, m.works.flow.now, pace); }
        let until = m.zero.1 + ((to - m.zero.0).max(0.0) * 1000.0 / pace as f64) as Ms;
        let (clock, dice, oil) = (self.clock.t, self.rng.clone(), self.oil.clone());
        let d = hash(self.seed, &[l.0 as i64, l.1 as i64, m.works.flow.now as i64, 0x60E]);
        (self.rng, self.oil) = (Rng::new(d), Rng::new(d ^ 0x011));
        self.who_is_missing(l, &g);
        loop {
            let Some(m) = self.works.mills.at_mut(l) else { break };
            let Some(h) = m.works.next(&g, until) else { break };
            let now = m.works.flow.now;
            // (as this clock says, to the last figure, however long the step is: whatever is dated is dated by that)
            self.clock.t = m.minute(now);
            let what = match h { Hap::Beat => [0, 0, 0], Hap::Past(t, n) => [1, t as i64, n as i64], Hap::Door(t, s) => [2, t as i64, s as i64], Hap::Idle(s) => [3, s as i64, 0], Hap::Deed(s, n) => [4, s as i64, n as i64], Hap::Jammed(s) => [5, s as i64, 0], Hap::Over(s) => [6, s as i64, 0] };
            let d = hash(self.seed, &[l.0 as i64, l.1 as i64, now as i64, what[0], what[1], what[2], 0x3111]);
            (self.rng, self.oil) = (Rng::new(d), Rng::new(d ^ 0x011));
            self.it_happens(l, &g, h);
        }
        (self.clock.t, self.rng, self.oil) = (clock, dice, oil);
        if let Some(m) = self.works.mills.at_mut(l) { m.seen = to; }
        if self.works.mills.watched == Some(l) { self.what_may_be_said(l); }
    }
    fn it_happens(&mut self, l: Place, g: &Graph, h: Hap) {
        match h {
            Hap::Beat => self.five_seconds(l, g),
            Hap::Past(t, n) => {
                if g.nodes.get(n as usize).is_some_and(|n| n == "foot") {
                    if let Some(m) = self.works.mills.at_mut(l) { let d = &mut m.works.flow.tok_mut(t).c.docket; d.rounds = d.rounds.saturating_add(1); }
                }
                self.goes_past(l, g, t, n);
            }
            Hap::Door(t, s) => {
                self.settles_there(l, g, s);
                if self.works.mills.at(l).is_some_and(|m| m.works.flow.get(t).is_some_and(|t| matches!(t.at, Where::On(_)))) { self.looks_in(l, g, t, s); }
            }
            Hap::Idle(s) => self.takes_in_hand(l, g, s),
            Hap::Deed(s, n) => self.does(l, g, s, n),
            Hap::Jammed(s) => self.sticks(l, s),
            Hap::Over(s) => if !self.turns_them_round(l, g, s) && !self.wait_to_be_chosen(l, g, s) { self.lets_go(l, g, s) },
        }
    }
    fn five_seconds(&mut self, l: Place, g: &Graph) {
        let Some(now) = self.works.mills.at(l).map(|m| m.works.flow.now) else { return };
        let full = self.works.mills.at_full_stretch(l, self.clock.t);
        if let Some(m) = self.works.mills.at_mut(l) { m.works.rules.full = full; }
        if g.gears.is_some() { self.comes_into_a_great_one(l, g); self.the_desk_goes_on(l, g); }
        self.comes_in(l, g);
        self.is_called_for(l, g);
        let Some(m) = self.works.mills.at_mut(l) else { return };
        m.works.keeps_house(g);
        m.works.calls(g);
        self.pulls_it_out(l, g);
        self.those_who_hang(l, g);
        self.those_who_work(l, g);
        if full { self.keeps_itself_busy(l, g); }
        if self.works.mills.racks.contains_key(&l) { self.who_is_new_on_the_wall(l, g); }
        self.those_in_the_row(l, g);
        self.those_who_have_it_again(l);
        if now % (12 * BEAT) == 0 { self.whose_time_is_up(l); self.clears_the_crate(l, g); }
        // ---- every other minute: what is in their cells
        if now % (24 * BEAT) == 0 { self.is_kept_awake(l, g, 24 * BEAT); }
    }

    // ------------------------------------------------------------- who is there

    /// Where somebody is by the books who wears such a docket: on the wall it is a rack like any other, and everywhere else it is the Line.
    fn berth_there(&self, l: Place, tok: Tok) -> Option<Berth> {
        let m = self.works.mills.at(l)?;
        let t = m.works.flow.get(tok)?;
        if let Where::Kept(s, n) = t.at {
            if self.works.mills.plans.get(&l).is_some_and(|g| g.posts[s as usize].id == "vault") {
                if let Some(q) = self.works.mills.racks.get(&l).and_then(|v| v.get(n as usize)).copied().flatten() { return Some(Berth::Set(q.prop, q.place)); }
            }
        }
        Some(Berth::Line(key(l), tok))
    }
    /// As long as nobody has gone and counted the racks, whoever is on the wall is in one of them, whichever it is.
    fn is_in_a_rack(&self, l: Place, g: &Graph, t: Tok, is: Option<Berth>) -> bool {
        !self.works.mills.racks.contains_key(&l) && matches!(is, Some(Berth::Set(..))) && self.works.mills.at(l).and_then(|m| m.works.flow.get(t)).is_some_and(|t| matches!(t.at, Where::Kept(s, _) if g.posts[s as usize].id == "vault"))
    }
    /// Whoever wears it is written down as being where it is.
    pub(in crate::life) fn is_there_now(&mut self, l: Place, tok: Tok) {
        let Some(b) = self.berth_there(l, tok) else { return };
        let v: Vec<Id> = self.works.mills.at(l).and_then(|m| m.works.flow.get(tok)).map_or(vec![], |t| t.c.all().collect());
        for id in v {
            let Some(d) = self.people[id as usize].droid.as_deref_mut() else { continue };
            if d.berth == b { continue; }
            d.berth = b;
            if let Some((at, yaw)) = self.where_on_the_line(key(l), tok) { (self.people[id as usize].at, self.people[id as usize].yaw) = (at.into(), yaw); }
            if let Berth::Set(q, k) = b {
                if let Some(r) = self.works.mills.racks.get(&l).and_then(|v| v.iter().flatten().find(|r| r.prop == q && r.place == k)).copied() {
                    let now = self.clock.t;
                    self.people[id as usize].yaw = r.yaw;
                    let p = self.people[id as usize].perch_mut();
                    // (whoever has hung there for weeks has hung there for weeks)
                    if p.kind != Some(r.kind) { (p.by, p.since) = (0, now); }
                    p.kind = Some(r.kind);
                }
            }
            self.people[id as usize].refitted();
            self.noted(id);
            if self.live.contains(&id) { self.works.touched.push(id); }
        }
    }
    /// Whoever is not there any more: somebody has them under their arm, or they are dead by some other hand than the house's.
    fn who_is_missing(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at(l) else { return };
        let gone: Vec<(Tok, Id, bool)> = m.works.flow.toks.iter().flat_map(|t| t.c.all().map(move |i| (t.id, i))).filter_map(|(t, i)| {
            let q = self.p(i);
            if !q.alive() { return Some((t, i, false)); }
            let (is, to) = (q.droid.as_deref().map(|d| d.berth), self.berth_there(l, t));
            (is != to && !self.is_in_a_rack(l, g, t, is)).then_some((t, i, true))
        }).collect();
        for (t, id, alive) in gone {
            if self.works.mills.at(l).is_none_or(|m| m.works.flow.get(t).is_none()) { continue; }
            if alive { self.is_had_out(l, g, t, id); self.is_one_short(l, g, id); } else { self.is_only_a_thing(l, t, id); }
        }
    }
    /// Somebody has put a head into one of the racks down there: it is one of those who are on the wall.
    fn who_is_new_on_the_wall(&mut self, l: Place, g: &Graph) {
        for (n, q) in self.works.mills.racks.get(&l).cloned().unwrap_or_default().iter().enumerate() {
            let Some(q) = q else { continue };
            for (k, id) in self.whoever_is_in(q.prop) { if k == q.place && self.works.mills.at(l).is_some_and(|m| m.token_of(id).is_none()) { self.is_on_the_wall(l, g, n as u16, id); } }
        }
    }
    /// There is current in the hooks, in the cups and in the racks: as much as keeps somebody awake, and no more. Where that is off they go out, one after the other.
    fn is_kept_awake(&mut self, l: Place, g: &Graph, long: Ms) {
        let Some(m) = self.works.mills.at(l) else { return };
        let hours = (m.minute(m.works.flow.now) - m.minute(m.works.flow.now.saturating_sub(long))) as f32 / 60.0;
        let fed = m.works.flow.power >> circuit::FEED & 1 == 1;
        let v: Vec<Id> = m.souls().filter(|s| !matches!(s.2, Where::Kept(s, _) if g.posts[s as usize].id == "vault")).map(|s| s.1).chain(m.built.iter().map(|b| b.2)).collect();
        for id in v {
            let Some(d) = self.people[id as usize].droid.as_deref_mut().filter(|d| d.on) else { continue };
            if fed { d.charge = d.charge.max((d.charge + 0.02 * hours).min(0.09)); continue; }
            d.charge = (d.charge - 0.05 * hours).max(0.0);
            if d.charge <= 0.0 { d.on = false; self.people[id as usize].refitted(); if self.live.contains(&id) { self.works.touched.push(id); } }
        }
    }

    // ------------------------------------------------------------- a job

    /// What needs nobody's hand there: and what has left the works by that.
    pub(super) fn settles_there(&mut self, l: Place, g: &Graph, s: St) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let v = m.works.settles(g, s);
        for x in v { self.leaves_there(l, x); }
    }
    /// Who has the lever of a station, or runs it; nobody, if there is nobody.
    pub(in crate::life) fn hand_at(&self, l: Place, g: &Graph, s: St) -> Id {
        match g.posts[s as usize].runs {
            Runs::Nobody => 0,
            Runs::Heads(_) => self.works.mills.at(l).map(|m| m.runs_it(s)).filter(|i| *i != 0 && self.p(*i).wakeful()).unwrap_or(0),
            Runs::Staff => self.has_the_lever(l, s, g),
        }
    }
    /// A station has nothing to do. Of all that it could do now whoever has the lever takes one; and that is a matter of who they are, of the hour, and of who is in it.
    fn takes_in_hand(&mut self, l: Place, g: &Graph, s: St) {
        self.settles_there(l, g, s);
        let Some(m) = self.works.mills.at(l) else { return };
        if m.works.flow.posts[s as usize].run.is_some() { return; }
        let post = &g.posts[s as usize];
        if post.make == "weigh" && self.weighs_somebody(l, g, s) { return; }
        if post.make == "tally" { self.somebody_asks(l, g, s); return; }
        if post.make == "control" { self.the_desk_shows(l, g, s); return; }
        if post.make == "pickup" && self.sees_to_whoever_has_come(l, g, s) { return; }
        // (whoever stands at the gate may have lost an arm since the docket was written)
        let door: Vec<Tok> = self.works.mills.at(l).map_or(vec![], |m| m.works.flow.at_door(g, s).into_iter().map(|d| d.1).collect());
        for t in door { self.reads_again(l, t); }
        let Some(m) = self.works.mills.at(l) else { return };
        let mut v = m.works.offers(g, s);
        // (somebody has said that they will ask her themselves, and is on their way)
        if g.gears.is_some() && self.waits_for_whoever_asks(l, g, s, &v) { return; }
        let Some(m) = self.works.mills.at(l) else { return };
        self.what_there_is_to_be_said(l, g, s, &mut v);
        m.works.varies(g, s, &mut v);
        if v.is_empty() { return; }
        // (the copyist runs by itself. But whoever has nothing to do on that floor comes over for it: `copies`)
        let hand = if post.id == "copyist" { self.who_minds_it(l, s) } else { self.hand_at(l, g, s) };
        let Some(m) = self.works.mills.at(l) else { return };
        let (last, rules) = (m.works.did_last(s).to_string(), m.works.rules);
        let who = |o: &Offer| o.toks.first().and_then(|t| m.works.flow.get(*t)).and_then(|t| t.c.who()).unwrap_or(0);
        let named: Vec<(f32, &str, Id)> = v.iter().map(|o| (o.weight * suits(post.make, o.option, 0.35, 0.0, rules.mercy), o.option, who(o))).collect();
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, s as i64, m.works.jobs as i64, 0xC405E]));
        let Some(k) = self.picks_among(l, post.make, &last, &named, hand, &mut r) else { return };
        let mut o = v.swap_remove(k);
        // (somebody who is to be made a second time is read off before anything else; and it may turn out that it is to be something else after all)
        if post.id == "copyist" {
            let id = o.toks.first().copied().and_then(|t| self.is_in_the_cradle(l, t, o.option, hand)).unwrap_or(o.option);
            if id != o.option {
                let (on, down) = (g.tr("out.copyist"), g.tr("copyist.mouth"));
                (o.option, o.owes) = (id, if id == "moved" { vec![on, down] } else { vec![on, on] });
            }
        }
        self.has_begun(l, g, s, o, hand);
    }
    /// It begins: with that, in it.
    pub(super) fn has_begun(&mut self, l: Place, g: &Graph, s: St, o: Offer, hand: Id) {
        let post = &g.posts[s as usize];
        let Some((house, unseen)) = self.works.mills.at(l).map(|m| (m.house, m.unseen())) else { return };
        let Some(b) = bones(house, s) else { return };
        // (let by, on the beat of the house, and nothing is done to them: in a great one that is a job like any other)
        let by = g.gears.is_some() && o.option == bloom_mill::works_great::BY;
        let Some(n) = b.make.option(o.option).or(by.then_some(255)) else { return };
        for t in o.toks.iter().chain(o.things.iter().map(|t| &t.1)) { self.reads_again(l, *t); }
        let mut job = self.job_of(l, s, &o, n, hand, b);
        let goods = self.what_it_is_about(l, g, s, &o, &mut job);
        // (what she will say is settled before she has looked: it is written on the drums behind her)
        let mut letter = Letter::None;
        if post.make == "sorter" && !by {
            if let Some((d, who)) = self.works.mills.at(l).and_then(|m| m.works.flow.get(*o.toks.first()?)).map(|t| (t.c.docket.clone(), t.c.who().unwrap_or(0))) {
                // (in a great house one in five of them is to become something, and she says into what: an M)
                let what = if g.gears.is_some() && d.letter == Letter::None { self.is_to_become(l, &d) } else { None };
                if let (Some(w), Some(t)) = (what, o.toks.first()) { if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(*t).c.docket.how = w.into(); } }
                letter = if what.is_some() { Letter::M } else if d.letter == Letter::None { self.which_letter(l, &d, who, o.option) } else { d.letter };
                if o.option == "plead" && letter != Letter::M { letter = self.after_all(l, &d, who, letter); }
                job.kind = as_she_shows(letter);
            }
        }
        let order = self.works.mills.at(l).and_then(|m| m.works.docket(*o.toks.first()?)).map_or(0, |d| d.order);
        let slow = if matches!(post.runs, Runs::Nobody) || hand != 0 || unseen { 1.0 } else { ALONE };
        // (whoever has come in from the street has all the time in the world)
        let slow = if hand == crate::life::person::PLAYER { slow } else { slow * self.works.mills.at(l).map_or(1.0, |m| m.works.quicker(g, s)) };
        let mut near: Vec<(u16, Tok)> = if post.make != "hopper" { vec![] } else { self.works.mills.at(l).map_or(vec![], |m| m.works.flow.kept(s).filter(|k| k.1.c.docket.some && !o.toks.contains(&k.1.id)).map(|k| (k.0, k.1.id)).collect()) };
        near.sort_unstable();
        let mut t = Task { option: o.option.into(), job, hands: hand, slow, order, letter, near: near.into_iter().map(|n| n.1).collect(), goods: goods.clone(), call: None };
        let p = Arc::new(if g.gears.is_some() { self.on_the_beat(l, g, s, b, &mut t, &o) } else { Going::of(b, &t) });
        let Some(m) = self.works.mills.at_mut(l) else { return };
        // (one job in some hundreds sticks: more of them when everything has to be quick)
        let odds = if g.gears.is_some() { m.works.sticks(g, s) } else { 0.0015 + 0.004 * m.works.rules.haste };
        let jam = (!by && m.works.dice(m.works.jobs, 0x7A3) < odds && !matches!(post.make, "weigh" | "tally" | "vault" | "pickup" | "control")).then_some(p.long / 2);
        m.works.begin(g, s, &o, p.long, p.deeds.iter().map(|d| d.0).collect(), jam);
        m.tasks.retain(|t| t.0 != s);
        m.tasks.push((s, t));
        self.works.mills.going.insert((l, s), p);
        if matches!(o.option, "back" | "nest") && ROW.contains(&post.id) {
            let lot = self.works.mills.at(l).and_then(|m| m.works.docket(*o.toks.first()?)).map_or(0, |d| d.lot);
            self.lies_there_for_them(l, s, lot, &goods);
        }
        for t in o.toks.iter().chain(o.things.iter().map(|t| &t.1)) { self.is_there_now(l, *t); }
        self.is_about_to(l, g, s);
    }
    /// In a great house everything falls on the beat: a job there is as much longer as its row, or its road, has time for it (`Works::slow`), and whoever is only let by stands there for eight beats.
    fn on_the_beat(&mut self, l: Place, g: &Graph, s: St, b: &Bones, t: &mut Task, o: &Offer) -> Going {
        use bloom_mill::works_great::{BY, BYS};
        let Some(m) = self.works.mills.at(l) else { return Going::default() };
        let beat = m.works.flow.pulse.beat() as Ms;
        if o.option == BY { return Going { long: beat * BYS, ..Going::default() }; }
        t.slow = 1.0;
        let plain = Going::of(b, t);
        let alone = if matches!(g.posts[s as usize].runs, Runs::Nobody) || t.hands != 0 || m.unseen() { 1.0 } else { 1.15 };
        t.slow = m.works.slow(g, s, plain.long as f32 / 1000.0, plain.hinge.map(|h| h as f32 / 1000.0)) * alone;
        if (t.slow - 1.0).abs() < 1e-3 { plain } else { Going::of(b, t) }
    }
    /// Of those behind the Intake: the things that it is about, one by one, so that the score knows how large they are; and which of somebody's real things each of them is.
    fn what_it_is_about(&mut self, l: Place, g: &Graph, s: St, o: &Offer, j: &mut Job) -> Vec<super::belongings::Held> {
        let id = g.posts[s as usize].id;
        if id == "broker" { self.things_before_him(l, g, s, o.option == "back", &o.things, j); return vec![]; }
        let Some(i) = ROW.iter().position(|r| *r == id) else { return vec![] };
        let Some((who, paid)) = self.works.mills.at(l).and_then(|m| m.works.flow.get(*o.toks.first()?)).and_then(|t| Some((t.c.who()?, t.c.docket.errand == Errand::Owner))) else { return vec![] };
        if i == 0 { j.kind = super::belongings::which_bag(who); }
        match o.option {
            "back" => self.things_to_give(l, who, false, j),
            "nest" => self.things_to_give(l, who, true, j),
            _ if paid => vec![],
            _ => self.things_for(l, who, i, j),
        }
    }
    /// All that a score is written from, off the real one who is in it.
    fn job_of(&self, l: Place, s: St, o: &Offer, n: u8, hand: Id, b: &Bones) -> Job {
        let Some(m) = self.works.mills.at(l) else { return Job::default() };
        let first = o.toks.first().and_then(|t| m.works.flow.get(*t));
        let d = first.map(|t| t.c.docket.clone()).unwrap_or_default();
        let who = first.and_then(|t| t.c.who()).unwrap_or(0);
        let q = self.p(who);
        let seed = hash(self.seed, &[l.0 as i64, l.1 as i64, s as i64, m.works.jobs as i64, 0x3112]);
        let mut r = Rng::new(seed);
        let (has, tall) = match d.what {
            What::Body | What::Trunk | What::Head | What::Limb => (d.has, (d.cm as f32 / 100.0).clamp(0.4, 3.2)),
            // (half a metre each way; whoever is in it has their face on the front)
            What::Cube => (Part::Torso.bit() | if d.some { Part::Head.bit() } else { 0 }, 1.0),
            // (at a table there are two of them, and what is asked is asked of both)
            What::Work => (d.has, (d.cm as f32 / 100.0).clamp(0.4, 3.2)),
            _ => (0, 1.0),
        };
        let humour = self.humour_of(l, hand, who);
        let mut j = Job {
            option: n, seed, has, tall, grade: d.grade.max(1), awake: d.on && who != 0, cruel: humour.cruel(),
            fight: if who != 0 && d.on { fights(q, m.inside(who)) } else { 0.0 }, much: r.f32(), many: o.many, place: o.place, kind: o.kind,
            mind: if who != 0 { mind_of(q, m.inside(who)) } else { Mind::default() }, at: Vec3::ZERO,
            ..Default::default()
        };
        // ---- where somebody stands who is looking on
        if self.works.mills.watched == Some(l) {
            if let Some((eye, room)) = self.works.mills.eye.and_then(|e| Some((e, self.room_of(l, s)?))) {
                let p: Vec3 = room.inverse().transform_point3(eye);
                if p.length() < 9.0 { j.at = p; }
            }
        }
        if let Some(p) = self.where_it_goes(l, s, o) { j.at = p; }
        self.numbers_for(l, o, &d, who, b, &mut j);
        if m.works.flow.gangs.is_empty() { return j; }
        // ---- in a great house: on which beat it begins, how she takes such things, and who asks her
        (j.beat, j.temper) = (m.works.flow.pulse.last(m.works.flow.now).0 as u32, if who != 0 { super::roads::as_a_number(super::victims::manner(q, m.inside(who))) } else { 0 });
        if let Some(v) = o.much { j.much = v; }
        self.numbers_for_a_table(l, s, &d, who, &mut j);
        j
    }
    /// Something has got between the teeth. It stands, with whoever is in it.
    fn sticks(&mut self, l: Place, s: St) {
        let (hand, who) = self.at_it(l, s);
        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.posts[s as usize].stuck = true; }
        self.may_say(l, Voice::Staff, "stuck", who, hand, 800);
    }
    /// Whoever works there comes with an iron bar, when they come to it; and where nobody is awake to do that it stands until the shift.
    fn pulls_it_out(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at(l) else { return };
        let beat = m.works.flow.now / BEAT;
        let v: Vec<St> = (0..m.works.flow.posts.len() as St).filter(|s| m.works.flow.posts[*s as usize].stuck).collect();
        for s in v {
            let hand = self.hand_at(l, g, s);
            let Some(m) = self.works.mills.at_mut(l) else { return };
            if m.works.dice(beat << 8 | s as u64, 0x7A4) < if hand != 0 || m.unseen() { 0.09 } else { 0.03 } { m.works.flow.posts[s as usize].stuck = false; }
        }
    }
    /// It is over. Everybody goes on, or stays there, or is gone.
    fn lets_go(&mut self, l: Place, g: &Graph, s: St) {
        self.is_done_at_last(l, g, s);
        let great = g.gears.is_some();
        if great { self.is_through_at_the_table(l, g, s); }
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(run) = m.works.flow.posts[s as usize].run.clone() else { return };
        let option = m.works.did_last(s).to_string();
        let there: Vec<Tok> = run.toks.iter().copied().chain(run.things.iter().filter(|t| t.0 < ASIDE).map(|t| t.1)).filter(|t| *t != 0).collect();
        let (hand, victim) = self.at_it(l, s);
        let awake = victim != 0 && self.p(victim).wakeful();
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let left = m.works.over(g, s);
        m.tasks.retain(|t| t.0 != s);
        self.works.mills.going.remove(&(l, s));
        if self.works.mills.watched == Some(l) { if let Some(now) = self.works.mills.at(l).map(|m| m.works.flow.now) { self.works.mills.over.insert((l, s), now); } }
        if great { self.everybody_has_their_own(l); }
        for x in left { self.leaves_there(l, x); }
        for t in &there { self.is_there_now(l, *t); }
        self.is_put_down(l, g, s, &option, &there);
        if hand != 0 {
            let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, s as i64, victim as i64, hand as i64, 0xD07E]));
            self.has_done(l, hand, victim, g.posts[s as usize].make, &option, awake, &mut r);
        }
        self.settles_there(l, g, s);
    }
    /// Who has the lever of the job that goes on in a station, and who is in it.
    pub(super) fn at_it(&self, l: Place, s: St) -> (Id, Id) {
        let Some(m) = self.works.mills.at(l) else { return (0, 0) };
        let who = m.works.flow.posts[s as usize].run.as_ref().and_then(|r| r.toks.first().copied()).and_then(|t| m.works.flow.get(t)).and_then(|t| t.c.who()).unwrap_or(0);
        (m.task(s).map_or(0, |t| t.hands), who)
    }

    // ------------------------------------------------------------- where that is

    /// From a station's own room into the world.
    pub(in crate::life) fn room_of(&self, l: Place, s: St) -> Option<Affine3A> {
        let q = layout(self.works.mills.at(l)?.house).machines.get(s as usize)?;
        Some(self.the_house_there(l)? * q.at)
    }
    /// And from the house's.
    pub(super) fn the_house_there(&self, l: Place) -> Option<Affine3A> {
        Some(in_the_world(&self.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?.stand))
    }
    /// Where somebody is who wears such a docket, and which way they look: where the end of the neck is of whoever is only a head, and the soles of everybody else.
    pub(in crate::life) fn where_on_the_line(&self, at: u32, tok: Tok) -> Option<(Vec3, f32)> {
        let l = place_of(at);
        let m = self.works.mills.at(l)?;
        let g = self.works.mills.plans.get(&l)?;
        let h = layout(m.house);
        let world = self.the_house_there(l)?;
        let look = |a: Affine3A| yaw_of(a.transform_vector3(Vec3::NEG_Z));
        if tok >= BUILT {
            // (built into one of them: where its neck is)
            let (s, k) = ((tok & 0xFF) as St, tok >> 8 & 0xFF);
            let q = h.machines.get(s as usize)?;
            let p = q.place(&format!("neck.{k}")).map_or(q.spot([0.0, 1.6, -1.0]), |p| p.0);
            return Some((world.transform_point3(p), look(world * q.at)));
        }
        // (in the hall, on the left hand of the scales)
        if tok == GATE { return Some((self.entry(l).into(), 0.0)); }
        let t = m.works.flow.get(tok)?;
        let head = t.c.docket.what == What::Head;
        let table = matches!(t.c.docket.what, What::Work | What::Ware);
        let hung = |rail: Vec3| if head { rail } else if table { rail - Vec3::Y * 1.6 } else { rail - Vec3::Y * (station::hanger::SEAT + 0.50 * (t.c.docket.cm as f32 / 100.0).clamp(0.6, 2.6)) };
        Some(match t.at {
            Where::On(w) => {
                let (_, um) = m.works.flow.along(tok)?;
                let c = h.ways.get(w as usize)?;
                let k = c.track.long() / (g.ways[w as usize].um as f32 / 1e6).max(1e-3);
                let a = world * c.track.frame(um as f32 / 1e6 * k);
                let p: Vec3 = a.translation.into();
                (match c.kind { Kind::Rail => hung(p), Kind::Cups => p + Vec3::Y * station::cup::NECK * 0.3, _ => p }, look(a))
            }
            Where::In(s) | Where::Kept(s, _) => {
                let q = h.machines.get(s as usize)?;
                let a = world * q.at;
                let own = if let Where::Kept(_, n) = t.at { if g.posts[s as usize].id == "vault" { Some(station::vault::place(&q.spec, n)) } else { station::place(q.make, &q.spec, n) } } else { None };
                match own {
                    Some(p) => (Vec3::from((a * p).translation), look(a * p)),
                    None if head => (a.transform_point3(Vec3::new(0.0, 1.45, -1.0)), look(a)),
                    // (her head is in the cup at the end of the table; and at Pickup, whatever it is, it lies behind its door)
                    None if matches!(t.c.docket.what, What::Work | What::Ware) => (a.transform_point3(Vec3::new(-0.75, 1.35, 0.0)), look(a)),
                    None if t.c.docket.what == What::Cube => (a.transform_point3(Vec3::new(0.0, 0.8, -0.8)), look(a)),
                    // (on their own feet, on the plate)
                    None if ROW.contains(&q.make) => (a.transform_point3(Vec3::new(0.0, rattle_plate::HIGH, rattle_plate::SLOT)), look(a)),
                    None => (a.transform_point3(Vec3::from(dock::HUNG) - Vec3::Y * 0.8), look(a)),
                }
            }
            Where::Floor => (self.entry(l).into(), 0.0),
        })
    }

    // ------------------------------------------------------------- for whoever is there

    /// Scores have come to places where something may be said.
    fn what_may_be_said(&mut self, l: Place) {
        let mut out = vec![];
        let mut told = std::mem::take(&mut self.works.mills.told);
        let Some(m) = self.works.mills.at(l) else { return };
        // (whoever has come from one house into the other has the numbers of the first with them yet, and it has one station more)
        told.retain(|t| m.works.flow.posts.get(t.0 as usize).is_some_and(|p| p.run.is_some()));
        for (s, p) in m.works.flow.posts.iter().enumerate() {
            let Some(r) = &p.run else { continue };
            let s = s as St;
            let Some(go) = self.works.mills.going.get(&(l, s)) else { continue };
            let n = m.task(s).map_or(0, |t| t.job.seed);
            let k = match told.iter().position(|t| t.0 == s) { Some(k) => k, None => { told.push((s, n, r.t)); told.len() - 1 } };
            if told[k].1 != n { told[k] = (s, n, 0); }
            let from = std::mem::replace(&mut told[k].2, r.t);
            let who = r.toks.first().and_then(|t| m.works.flow.get(*t)).and_then(|t| t.c.who()).unwrap_or(0);
            let hands = m.task(s).map_or(0, |t| t.hands);
            // (before the broker lies nobody: it is about whoever that was)
            let row = matches!(p_make(m.house, s), "porter" | "magpie" | "rattle" | "locks" | "broker");
            let who = if row && who == 0 { r.things.first().and_then(|t| m.works.docket(t.1)).and_then(|d| m.page(d.lot)).map_or(0, |t| t.who) } else { who };
            // (eight are on the roundabout at once, and every word there is that of whoever stands at a certain place)
            let round = bones(m.house, s).filter(|b| b.make.id == "headline").and_then(|_| m.task(s)).map_or(0, |t| t.job.many);
            for (_, voice, about) in go.says.iter().filter(|x| x.0 > from && x.0 <= r.t) {
                let at = station::headline::whom(&Cue::Say(*voice, about)).filter(|n| round >> n & 1 == 1).map(|n| (round & ((1 << n) - 1)).count_ones() as usize);
                let who = at.and_then(|k| r.toks.get(k)).and_then(|t| m.works.flow.get(*t)).and_then(|t| t.c.who()).unwrap_or(who);
                let thing = if row { self.what_it_is_at(l, s, r.t) } else { None };
                out.push(super::Said { lot: l, st: s, who: *voice, about, victim: who, hands, when: m.works.flow.now, thing });
            }
        }
        self.works.mills.told = told;
        if self.works.mills.said.len() < 80 { self.works.mills.said.extend(out); }
    }
}

/// Which machine it is.
fn p_make(house: u8, s: St) -> &'static str {
    layout(house).machines.get(s as usize).map_or("", |m| m.make)
}
/// What has been written down about somebody, for whoever wants it put into a step.
pub(super) fn lost(p: Part) -> Step {
    if p == Part::Head { Step::HeadOff } else { Step::Lost(seat(p)) }
}
