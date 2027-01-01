//! What somebody can do in a nest with their own two hands: lift the catch of a cage, undo what somebody hangs in, lay hold of the desk of a machine, ask whoever is a leaf to open.
//!
//! What has only been strapped on can be undone where it is. What has been closed round somebody cannot: that has to go back the way it came, through the one machine that does it all backwards; and whoever wants somebody out
//! of a wall sees to it that she is carried there ([`Stage::is_to_be_undone`]), and is there when she comes out of it. Whoever hangs on the rail hangs too high for anybody's hands: the rail has a desk as well, under the stair.
//!
//! None of it is quiet. A strap that is undone is missed ([`Stage::it_has_a_sign`]), a machine that stops is missed sooner.

use super::ground;
use super::{At, Form, Nest, Then as Goes, Works};
use crate::civ::own::mill::course::boxed;
use crate::civ::own::nest::plan;
use crate::life::hands::{Then, Verb};
use crate::life::live::{Bound, React};
use crate::life::person::{Deed, Id, PLAYER};
use crate::life::society::Society;
use crate::life::space;
use crate::life::stage::{Event, Stage};
use crate::life::talk::Topic;
use crate::life::tidings::Tone;
use bloom_mill::nest::score;
use glam::Vec3;

/// Something in a nest that a hand can be laid on, and that is nobody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    /// where whoever works a machine stands
    Desk(Works),
    Cage(u16),
    Leaf(u16),
}

/// How somebody a nest has could be got out of whatever she is in.
#[derive(Clone, Debug, PartialEq)]
pub enum Way {
    /// with one's hands, and at once
    Now,
    /// she has to be undone first
    Undo,
    /// it cannot be done from here, and why not
    No(&'static str),
}

impl Nest {
    pub fn way_out_for(&self, id: Id) -> Way {
        let Some(h) = self.held.get(&id) else { return Way::No("Nothing has hold of her.") };
        match h.at {
            At::Seat(Form::Caged, _) => Way::No("The catch is on the outside, at the front."),
            At::Seat(Form::Lamped, _) => Way::No("She hangs too high. She would have to be taken down, and undone."),
            At::Seat(Form::Cubed | Form::Balled | Form::Leaved | Form::Posted, _) => Way::Undo,
            At::Seat(..) => Way::Now,
            At::Rack(_) => Way::No("She hangs too high, and the rail does not stop. There is a desk for it under the stair."),
            At::In(w) => { let b = &self.benches[w as usize]; if b.on { Way::No("As long as it runs it does not let go of her. It has a desk.") } else if h.form.is_some_and(shut_round) { Way::Undo } else { Way::Now } }
            At::On(_) => if h.form.is_some_and(shut_round) { Way::Undo } else { Way::Now },
            At::Led(..) | At::Fetched(..) | At::Walked(_) => Way::Now,
            At::Lifted(_) | At::Aboard(_) => Way::No("She is out of anybody's reach."),
            At::Loose => Way::No("Nothing has hold of her."),
        }
    }
}
/// Is that something that has closed round somebody?
pub fn shut_round(f: Form) -> bool {
    matches!(f, Form::Cubed | Form::Balled | Form::Leaved | Form::Posted | Form::Lamped)
}

impl Stage {
    /// What there is before one's eyes in a nest that a hand can be laid on: what, where the look falls on it, how far off, and how much room it takes up, in the world.
    pub(in crate::life) fn aim_nest(&self, eye: Vec3, dir: Vec3, far: f32) -> Option<(Handle, Vec3, f32, Vec3, Vec3)> {
        let nest = self.soc.nest_seen?;
        let room = self.soc.nest_room(nest)?;
        let n = self.soc.nest(nest)?;
        let mine = room.inverse().transform_point3(eye);
        let inv = dir.map(|v| if v.abs() < 1e-6 { 1e6 } else { 1.0 / v });
        let mut v: Vec<(Handle, [f32; 6])> = vec![];
        for s in &plan().works { if s.hand.distance(mine) < 7.0 { v.push((Handle::Desk(s.what), ground::desk(&s.room()))); } }
        for c in 0..ground::cages() {
            let m = ground::cage(c);
            if Vec3::from(m.translation).distance(mine) > 7.0 || !n.is_shut(c) { continue }
            v.push((Handle::Cage(c), boxed(&m, &[-0.52, 0.0, -1.62, 0.52, 2.2, -1.30])));
        }
        for k in 0..plan().seats(Form::Leaved).len() as u16 { if let Some(b) = ground::leaf(k).filter(|b| n.leaf_is_shut(k) && Vec3::new(b[0], b[1], b[2]).distance(mine) < 8.0) { v.push((Handle::Leaf(k), b)); } }
        let mut best = None;
        let mut far = far;
        for (h, b) in v {
            let b = boxed(&room, &b);
            let (lo, hi) = (Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5]));
            // (whoever sits in a cage and looks at its door has it before them too)
            let Some(d) = space::ray_box(eye, inv, lo, hi).map(|q| q.0).filter(|d| *d < far) else { continue };
            far = d;
            best = Some((h, eye + dir * d, d, lo, hi));
        }
        best
    }
    pub(in crate::life) fn nest_verbs(&self, h: Handle) -> Vec<Verb> {
        let Some(n) = self.soc.nest_seen.and_then(|t| self.soc.nest(t)) else { return vec![] };
        match h {
            Handle::Desk(w) => vec![Verb::Adjust, if n.benches[w as usize].on { Verb::Stop } else { Verb::Start }],
            Handle::Cage(c) => vec![if n.yours == Some(c) && self.is_in_the_cage(c) { Verb::Reach } else { Verb::Catch }],
            Handle::Leaf(k) => if n.in_leaf(k).is_some() { vec![Verb::Ask, Verb::Force] } else { vec![] },
        }
    }
    pub(in crate::life) fn nest_label(&self, h: Handle) -> (String, String) {
        let Some(n) = self.soc.nest_seen.and_then(|t| self.soc.nest(t)) else { return Default::default() };
        match h {
            Handle::Desk(w) => {
                let b = &n.benches[w as usize];
                let who = b.who.map(|id| self.soc.p(id).given.clone());
                (format!("{}", w.name()), match (b.on, who) { (false, _) => "stands still".into(), (true, Some(g)) => if b.back { format!("is taking off {g} what it put on her") } else { format!("is at work on {g}, {:.0} of a hundred", b.t * 100.0) }, (true, None) => "waits for somebody".into() })
            }
            Handle::Cage(c) => {
                let who: Vec<String> = n.in_cage(c).into_iter().flatten().map(|i| self.soc.p(i).given.clone()).collect();
                ("cage of bone".into(), if n.yours == Some(c) { "with you in it".into() } else { crate::life::folk::list(&who) })
            }
            Handle::Leaf(k) => ("a door".into(), n.in_leaf(k).map_or(String::new(), |i| format!("that is somebody: {}", self.soc.p(i).given))),
        }
    }
    pub(in crate::life) fn is_in_the_cage(&self, c: u16) -> bool {
        let Some(room) = self.soc.nest_seen.and_then(|t| self.soc.nest_room(t)) else { return false };
        let p = room.inverse().transform_point3(self.you.pos);
        let m = super::hunt::cage_middle(c);
        (p.x - m.x).hypot(p.z - m.z) < 1.5 && (p.y - m.y).abs() < 2.0
    }
    pub(in crate::life) fn with_nest(&mut self, v: Verb, h: Handle) -> Then {
        let Some(nest) = self.soc.nest_seen else { return Then::Nothing };
        let Some(room) = self.soc.nest_room(nest) else { return Then::Nothing };
        let own = room.inverse().transform_point3(self.you.pos);
        match (h, v) {
            (Handle::Desk(w), Verb::Adjust) => Then::OpenNest { nest, at: w },
            (Handle::Desk(w), _) => { let on = v == Verb::Start; self.nest_switch(nest, w, on); Then::Nothing }
            (Handle::Cage(c), Verb::Reach) => {
                // ---- an arm between the bars, and round, and up. It is not where one would have put it
                let seen = self.live.iter().flatten().any(|a| self.soc.p(a.id).bare_faced() && a.pos.distance(self.you.pos) < 9.0 && a.seen.iter().any(|s| s.id == PLAYER && s.sure > 0.4 && s.t < 2.0));
                let Some(n) = self.soc.nest_mut(nest) else { return Then::Nothing };
                if seen { n.catch = 0.0; return Then::Say("It is looking this way. Not now.".into()) }
                n.catch += 0.17;
                self.events.push(Event::Sound { name: "nest.click", at: self.you.eye - Vec3::Y * 0.4, loud: 0.5 });
                if n.catch < 1.0 { return Then::Say(["You get two fingers on it.", "It gives a little, and falls back.", "A bit higher. There.", "Nearly.", "It is stiff. It has grown a rim.", "Once more."][((n.catch / 0.17) as usize).min(6) - 1].into()) }
                self.opens_the_cage(nest, c);
                Then::Say("The catch lifts, and the door swings away from you.".into())
            }
            (Handle::Cage(c), _) => { self.opens_the_cage(nest, c); self.it_has_a_sign(nest, PLAYER, own, 0.10); Then::Nothing }
            (Handle::Leaf(k), Verb::Ask) => {
                let Some(id) = self.soc.nest(nest).and_then(|n| n.in_leaf(k)) else { return Then::Nothing };
                let q = self.soc.p(id);
                let (like, trust) = q.tie(PLAYER).map_or((0.0, 0.0), |t| (t.like, t.trust));
                let hope = q.plight.as_ref().map_or(0.5, |p| p.hope);
                let given = q.given.clone();
                // (it is the one thing that is still left to her: whom she lets through)
                let k_ = (0.45 + 0.5 * like + 0.4 * trust + 0.35 * hope - 0.25 * q.mood.fear).clamp(0.08, 0.98);
                if self.soc.rng.chance(k_) {
                    if let Some(n) = self.soc.nest_mut(nest) { if let Some(t) = n.asked.get_mut(k as usize) { *t = 6.0; } }
                    self.says_so(id, "Quick. Before it feels that.");
                    Then::Say(format!("{given} shuts her eyes, and opens."))
                } else {
                    self.says_so(id, "I can't. They'd know. They always know when it's me.");
                    Then::Say(format!("{given} stays shut."))
                }
            }
            (Handle::Leaf(k), _) => {
                let Some(id) = self.soc.nest(nest).and_then(|n| n.in_leaf(k)) else { return Then::Nothing };
                if let Some(n) = self.soc.nest_mut(nest) { if let Some(t) = n.asked.get_mut(k as usize) { *t = 5.0; } }
                self.says_so(id, "Don't PUSH! Now it KNOWS!");
                self.it_has_a_sign(nest, PLAYER, own, 0.34);
                Then::Nothing
            }
        }
    }
    fn says_so(&mut self, id: Id, t: &str) {
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        self.speak(&mut a, PLAYER, t.to_string(), 0.5);
        self.live[i] = Some(a);
    }
    /// One of the machines is stopped, or let go again.
    pub fn nest_switch(&mut self, nest: u16, w: Works, on: bool) {
        let Some(n) = self.soc.nest_mut(nest) else { return };
        let b = &mut n.benches[w as usize];
        if b.on == on { return }
        b.on = on;
        let busy = b.who.is_some();
        let Some(room) = self.soc.nest_room(nest) else { return };
        let Some(s) = plan().stand(w) else { return };
        self.events.push(Event::Sound { name: if on { "nest.goes" } else { "nest.stops" }, at: room.transform_point3(s.at + Vec3::Y * 1.5), loud: 0.9 });
        // (somebody notices sooner or later that something has gone quiet)
        let here = room.inverse().transform_point3(self.you.pos);
        if !on { self.it_has_a_sign(nest, PLAYER, here, if busy { 0.16 } else { 0.05 }); }
    }
    /// The catch of a cage: whoever is in there is out.
    fn opens_the_cage(&mut self, nest: u16, c: u16) {
        let who: Vec<Id> = self.soc.nest(nest).map_or(vec![], |n| n.in_cage(c).into_iter().flatten().collect());
        if let Some(n) = self.soc.nest_mut(nest) { if n.yours == Some(c) { (n.yours, n.catch) = (None, 0.0); } }
        let at = self.soc.nest_room(nest).map_or(self.you.pos, |r| r.transform_point3(super::hunt::cage_middle(c)));
        self.events.push(Event::Sound { name: "nest.catch", at: at + Vec3::Y * 1.2, loud: 0.8 });
        self.stands_in_the_nest();
        for id in who { self.is_got_out(id, PLAYER); }
    }

    /// Somebody wants somebody out of whatever she is in, with their own hands.
    pub(in crate::life) fn gets_her_out(&mut self, id: Id) -> Then {
        let Some((nest, way)) = self.soc.nest_of(id).map(|n| (n.town, n.way_out_for(id))) else { return Then::Nothing };
        match way {
            Way::No(s) => Then::Say(s.into()),
            Way::Undo => { self.is_to_be_undone(nest, id); let given = self.soc.p(id).given.clone(); Then::Say(format!("It has closed round her, and no hand opens it. You see to it that {given} is carried to the one with the leaves. Be there when she comes out of it.")) }
            Way::Now => {
                let given = self.soc.p(id).given.clone();
                let out = self.soc.nest(nest).and_then(|n| n.held.get(&id)).is_some_and(|h| matches!(h.at, At::Walked(_)));
                self.is_got_out(id, PLAYER);
                if !out { if let Some(r) = self.soc.nest_room(nest) { let p = r.inverse().transform_point3(self.you.pos); self.it_has_a_sign(nest, PLAYER, p, 0.20); } }
                Then::Say(if out { format!("You tear it off her neck. {given} is free of it.") } else { format!("You undo what holds her. {given} is out of it, and can hardly stand.") })
            }
        }
    }
    /// She is to go back the way she came: to be fetched from where she is, and undone, and not hung up again.
    pub fn is_to_be_undone(&mut self, nest: u16, id: Id) -> bool {
        let Some(n) = self.soc.nest_mut(nest) else { return false };
        let Some(h) = n.held.get_mut(&id) else { return false };
        h.out = true;
        let now = n.time;
        n.calls.retain(|c| c.who != id);
        if !n.called(id) && !matches!(n.held[&id].at, At::In(Works::Undo)) { n.calls.insert(0, super::Call { who: id, then: Goes::Bench(Works::Undo), since: now }); }
        true
    }
    /// Nothing has hold of her any more. She knows who it was that did that, and stays close to them, if there is anybody; and otherwise she looks for the way out by herself.
    pub(in crate::life) fn is_got_out(&mut self, id: Id, by: Id) {
        let walked = self.soc.nest_of(id).and_then(|n| n.held.get(&id)).is_some_and(|h| matches!(h.at, At::Walked(_)));
        let led = self.soc.nest_of(id).filter(|n| n.held.get(&id).is_some_and(|h| matches!(h.at, At::Led(..) | At::Fetched(..)))).map(|n| n.town).and_then(|t| Some((t, self.soc.towns[t as usize].folk.iter().copied().find(|i| self.soc.p(*i).cuckoo.as_ref().is_some_and(|c| c.duty == super::Duty::Lead(id)))?)));
        if walked {
            if by != 0 { self.soc.is_out_of_there(id, by); } else { self.soc.is_out_of_there(id, 0); }
        } else if self.soc.is_loose(id).is_none() { return }
        if by == PLAYER { if let Some((nest, who)) = led { self.has_an_empty_cord(nest, who, id); } }
        let now = self.soc.clock.t;
        let given = self.soc.p(id).given.clone();
        self.events.push(Event::Sound { name: "nest.catch", at: self.get(id).map_or(self.you.pos, |a| a.pos) + Vec3::Y * 1.2, loud: 0.6 });
        if by == PLAYER {
            let t = self.soc.p_mut(id).tie_mut(PLAYER, now);
            (t.like, t.trust, t.known) = ((t.like + 0.55).min(1.0), (t.trust + 0.55).min(1.0), (t.known + 0.3).min(1.0));
            self.soc.p_mut(id).keep_word(now, crate::life::person::Voice::Deed, format!("You got {given} out of what held her."));
        }
        self.comes_down(id);
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        a.bound = Bound::Free;
        (a.heat.fear, a.dizzy) = (a.heat.fear.min(0.5), a.dizzy.max(3.0));
        a.feel("joy", 0.8);
        a.feel("surprise", 0.6);
        if by == PLAYER {
            self.utter_at(&mut a, PLAYER, &Topic::Freed, 0.6);
            if !walked { self.soc.p_mut(id).follows = PLAYER; a.react = React::Follow { who: PLAYER }; }
        }
        self.live[i] = Some(a);
    }
    /// Whoever led her has nothing on the end of the cord in its hand. It looks at the hand first; and then for whoever did that.
    fn has_an_empty_cord(&mut self, nest: u16, who: Id, her: Id) {
        let Some(i) = self.at.get(&who).copied() else { return };
        let (Some(mut a), Some(back)) = (self.live[i].take(), self.soc.nest_room(nest).map(|r| r.inverse())) else { return };
        a.feel("surprise", 1.0);
        a.feel("anger", 0.7);
        a.halt();
        let t = self.soc.cuckoo_says(nest, who, super::words::Word::Torn, &mut a.rng);
        self.speak(&mut a, PLAYER, t, 0.9);
        let near = a.pos.distance(self.you.pos) < 9.0 && !self.soc.lets_you_be;
        self.live[i] = Some(a);
        let (after, at) = if near { (PLAYER, self.you.pos) } else { (her, self.get(her).map_or(self.you.pos, |q| q.pos)) };
        self.it_has_a_sign(nest, after, back.transform_point3(at), 0.75);
        self.soc.is_bidden(who, super::Duty::Hunt(after));
    }
    /// Those that have come out of the undoing on somebody's word, since the last step: they lie on the cradle, and get up.
    pub(in crate::life) fn some_are_undone(&mut self) {
        for (nest, id) in std::mem::take(&mut self.soc.undone) {
            if self.soc.nest_of(id).is_none_or(|n| n.town != nest) { continue }
            self.is_got_out(id, PLAYER);
            // (out from between the arms of it, on to the floor)
            if let Some(p) = self.get(id).map(|a| a.pos) { if let Some(q) = self.step_off(p, 5, |q| (q - p).length()) { if let Some(a) = self.get_mut(id) { a.pos = q; } } }
            let given = self.soc.p(id).given.clone();
            self.toast(Tone::Gift, format!("It has let {given} go. She has knees again, and elbows."));
        }
    }
}
impl Society {
    /// Everything a nest has done to somebody that they remember, for whoever asks (`llm/prompt.rs`).
    pub fn was_in_a_nest(&self, id: Id) -> Option<f64> {
        self.p(id).memory.iter().filter(|m| m.act == Deed::Snatched && m.to == id).map(|m| m.when).fold(None, |a: Option<f64>, b| Some(a.map_or(b, |a| a.max(b))))
    }
}
/// (how far a machine has to be before what it does can no longer be stopped)
pub const CLOSED: f32 = score::WORK.0;
