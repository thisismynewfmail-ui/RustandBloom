//! What there is to be noticed about somebody who is not who he says he is.
//!
//! His breath does not show when it is cold. He does not blink, unless he thinks of it. His hand is as cold as whatever it has last lain on. A dog knows at once. Near a stove the face goes soft; and the man whose face it is
//! lives somewhere, and somebody may know him. None of that is proof of anything. It adds up ([`Mask::doubts`](super::kind::Mask)), in whoever is near him, faster in those who look at people than in those who do not; and when
//! it has added up to certainty in one of them, they say so ([`Society::is_doubted`]).
//!
//! The player sees the same things, and is told about them only when they look ([`Stage::looks_closely_at`]).

use super::duty::Duty;
use super::words::Word;
use crate::anim::clip::Act;
use crate::life::live::{Focus, Live, Pace, React, Step};
use crate::life::person::{Deed, Id, Memory, PLAYER};
use crate::life::society::Society;
use crate::life::stage::{Being, Event, Noise, Plea, Shade, Stage};
use crate::life::talk::Topic;
use crate::life::tidings::Tone;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What gives one of them away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tell {
    /// it is cold, and nothing comes out of his mouth
    Breath,
    /// he has not blinked for a while
    Blink,
    Hand,
    Dog,
    /// the edge of it has come loose
    Slip,
    /// somebody knows the man, and that he is somewhere else
    Twice,
}
impl Tell {
    /// How fast that makes somebody wonder who stands before him, a minute of their own; and how it is put.
    fn much(self) -> f32 {
        match self { Tell::Breath => 0.16, Tell::Blink => 0.05, Tell::Hand => 0.30, Tell::Dog => 0.10, Tell::Slip => 0.60, Tell::Twice => 0.80 }
    }
    pub fn text(self) -> &'static str {
        match self {
            Tell::Breath => "It is cold enough to see one's breath. One cannot see his.",
            Tell::Blink => "He does not blink. Then he seems to think of it, and does it twice.",
            Tell::Hand => "His hand is as cold as a pump handle.",
            Tell::Dog => "Dogs go round him in a circle, with their bellies on the ground.",
            Tell::Slip => "There is an edge along his jaw, as if something had come loose there.",
            Tell::Twice => "There is a man of that name and with that face, and he lives somewhere else.",
        }
    }
}

impl Society {
    /// What there is to be noticed about one of them just now by somebody who stands before him.
    pub fn tells_of(&self, id: Id, by: Id) -> Vec<Tell> {
        let p = self.p(id);
        let Some(m) = p.cuckoo.as_ref().and_then(|c| c.mask.as_ref()) else { return vec![] };
        let mut v = vec![Tell::Blink];
        if self.cold > 0.45 { v.push(Tell::Breath); }
        if m.slip > 0.45 { v.push(Tell::Slip); }
        if self.clock.t - m.shied < 4.0 { v.push(Tell::Dog); }
        // (whoever has a tie to the man himself, and he is not here)
        if by != 0 && (self.p(by).tie(m.of).is_some_and(|t| t.known > 0.15 || t.like.abs() > 0.1) || self.p(m.of).town == self.p(by).town) { v.push(Tell::Twice); }
        if p.tie(by).is_some_and(|t| t.known > 0.5) { v.push(Tell::Hand); }
        v
    }
    /// Somebody has been near one of them for so many minutes. True, if that was enough.
    pub(in crate::life) fn wonders_about(&mut self, who: Id, id: Id, mins: f32, clear: f32) -> bool {
        if !self.p(id).masked() || self.p(who).hatched() || self.p(who).made() || !self.p(who).alive() { return false }
        let ph = self.p_mut(who).pheno();
        let q = self.p(who);
        let sharp = (0.55 + 0.30 * ph.temper.consc + 0.25 * ph.temper.neuro + 0.35 * q.has_tag("watchful") as u8 as f32 + 0.35 * q.role.law() as u8 as f32 + 0.6 * self.has_been_theirs(who) as u8 as f32).clamp(0.15, 2.0);
        // (whoever is fond of him has an explanation for everything)
        let fond = q.tie(id).map_or(0.0, |t| t.like.max(0.0));
        let heard = q.memory.iter().any(|m| matches!(m.act, Deed::Unmasked | Deed::Snatched | Deed::Watched)) as u8 as f32;
        let much: f32 = self.tells_of(id, who).into_iter().map(Tell::much).sum();
        let d = much * mins * clear * sharp * (1.0 - 0.55 * fond) * (0.45 + 0.9 * heard);
        let Some(m) = self.p_mut(id).cuckoo.as_mut().and_then(|c| c.mask.as_mut()) else { return false };
        let k = m.doubts.entry(who).or_insert(0.0);
        let was = *k;
        *k = (*k + d).min(1.0);
        was < 1.0 && *k >= 1.0
    }
    /// How sure somebody is that he is not who he says he is.
    pub fn doubt(&self, who: Id, id: Id) -> f32 {
        self.p(id).cuckoo.as_ref().and_then(|c| c.mask.as_ref()).and_then(|m| m.doubts.get(&who).copied()).unwrap_or(0.0)
    }
    /// One of those he lives among knows it now, and tells those who matter to them, and the watch.
    pub(in crate::life) fn is_doubted(&mut self, id: Id, by: Id) {
        let Some(nest) = self.p(id).cuckoo.as_ref().map(|c| c.nest) else { return };
        let (town, now) = (self.p(by).town, self.clock.t);
        let what = self.tells_of(id, by).into_iter().max_by(|a, b| a.much().total_cmp(&b.much())).map_or("", |t| t.text());
        let m = Memory { when: now, act: Deed::Unmasked, by: id, to: 0, place: town, feel: -0.9, sure: 0.9, from: 0, note: what.into() };
        self.p_mut(by).remember(m.clone());
        { let t = self.p_mut(by).tie_mut(id, now); (t.like, t.trust, t.fear) = (-0.8, -1.0, 0.9); }
        let mut told: Vec<Id> = self.p(by).ties.iter().filter(|t| t.who > PLAYER && t.like > 0.15).map(|t| t.who).filter(|w| self.p(*w).town == town).take(5).collect();
        told.extend(self.towns[town as usize].folk.iter().copied().filter(|i| self.p(*i).role.law()).take(3));
        told.retain(|w| *w != id && self.p(*w).alive() && !self.p(*w).hatched());
        for w in told { self.hear(w, &m, by); }
        let at = self.whereabouts(id);
        self.wrong(Deed::Posed, id, by, -0.9, at, &[by]);
        self.gets_hot(nest, town, 0.5);
        self.towns[town as usize].alarm = (self.towns[town as usize].alarm + 0.25).min(1.0);
        if !self.live.contains(&id) { self.is_seen_through(id, town); }
    }
    /// The game is up for him there: his face is worth nothing any more, and he makes for home.
    pub(in crate::life) fn is_seen_through(&mut self, id: Id, town: u16) {
        let Some(c) = self.p_mut(id).cuckoo.as_mut() else { return };
        if let Some(m) = c.mask.as_mut() { m.slip = 1.0; }
        if let Some(s) = c.out.as_deref_mut() { if !matches!(s.leg, super::sortie::Leg::Brings) { s.leg = super::sortie::Leg::Home; } s.tries = s.tries.max(1); }
        let _ = town;
        if !self.live.contains(&id) { let now = self.clock.t; if let Some(e) = &mut self.errands[id as usize] { e.until = e.until.min(now); } self.expect(id, now); }
    }
}

impl Stage {
    /// Once a second: whoever stands near one of them with a face on, and looks at him.
    pub(in crate::life) fn they_look_twice(&mut self, secs: f32) {
        self.dogs_know();
        self.somebody_comes_by();
        let them: Vec<(Id, Vec3)> = self.live.iter().flatten().filter(|a| self.soc.p(a.id).masked()).map(|a| (a.id, a.pos)).collect();
        for (id, at) in them {
            // (near a fire it goes soft)
            let warm = self.near_a_fire(at);
            if let Some(m) = self.soc.p_mut(id).cuckoo.as_mut().and_then(|c| c.mask.as_mut()) { m.slip = (m.slip + secs * if warm { 0.0022 } else { 0.00004 }).min(1.0); }
            let near: Vec<(Id, f32)> = self.live.iter().flatten().filter(|a| a.id != id && a.pos.distance(at) < 5.5 && a.react.is_none()).filter_map(|a| a.seen.iter().find(|s| s.id == id && s.sure > 0.4 && s.t < 1.5).map(|s| (a.id, s.clear))).collect();
            let mins = secs * self.soc.pace;
            for (w, clear) in near {
                if self.soc.wonders_about(w, id, mins * 0.35, clear) { self.points_at_him(w, id); }
            }
        }
    }
    /// A dog knows at once, whatever face it has on; and so do cats and horses. They do not stay.
    pub(in crate::life) fn dogs_know(&mut self) {
        use crate::life::beast::Urge;
        let them: Vec<(Id, Vec3)> = self.live.iter().flatten().filter(|a| self.soc.p(a.id).hatched()).map(|a| (a.id, a.pos)).collect();
        let now = self.soc.clock.t;
        for (id, at) in them {
            let mut heard = None;
            for c in &mut self.herd {
                if !c.alive() || !matches!(c.kind().name, "dog" | "cat" | "horse" | "donkey") || c.pos.distance(at) > 8.5 || matches!(c.urge, Urge::Flee(_)) { continue }
                (c.alarm, c.urge, c.t) = (0.9, Urge::Flee(at), 0.0);
                heard = Some((c.kind().call, c.pos));
            }
            let Some((call, from)) = heard else { continue };
            self.events.push(Event::Sound { name: call, at: from + Vec3::Y * 0.5, loud: 0.9 });
            if let Some(m) = self.soc.p_mut(id).cuckoo.as_mut().and_then(|c| c.mask.as_mut()) { m.shied = now; }
        }
    }
    /// Whoever lies in wait looks at whoever comes by. When somebody is there to see it that is settled while she is there, and not when he next thinks of it: how dark it is, how far it is to the next pair of eyes, whether she
    /// has anything with her that goes off. The better the moment the sooner he gets up; and if it never is one he stays where he is, and she never knows.
    fn somebody_comes_by(&mut self) {
        use super::sortie::Leg;
        let v: Vec<(Id, Vec3)> = self.live.iter().flatten().filter(|a| a.react.is_none() && a.fast.is_none() && self.soc.p(a.id).cuckoo.as_deref().and_then(|c| c.out.as_deref()).is_some_and(|s| s.leg == Leg::Lurks)).map(|a| (a.id, a.pos)).collect();
        for (id, at) in v {
            let eyes = |of: Id, p: Vec3| self.live.iter().flatten().filter(|q| q.id != of && q.id != id && q.fast.is_none() && !self.soc.p(q.id).hatched() && q.pos.distance(p) < 15.0).count() + (self.you.here && self.you.pos.distance(p) < 15.0 && !self.soc.lets_you_be) as usize;
            let best = self.live.iter().flatten().filter(|o| o.id != id && o.fast.is_none() && o.pos.distance(at) < 36.0 && self.soc.has_a_line(o.id)).map(|o| (self.soc.how_good_a_moment(id, o.id) * (-0.9 * eyes(o.id, o.pos) as f32).exp(), o.id)).max_by(|a, b| a.0.total_cmp(&b.0));
            let Some((k, her)) = best.filter(|q| q.0 > 0.10) else { continue };
            if !self.rng.chance((k * 0.4).min(0.5)) { continue }
            let to = self.get(her).map(|o| o.pos);
            if let Some(p) = to { self.soc.p_mut(her).at = p.into(); }
            self.soc.p_mut(id).at = at.into();
            self.soc.goes_for(id, her);
            let Some(i) = self.at.get(&id).copied() else { continue };
            if let Some(mut a) = self.live[i].take() { a.halt(); self.script(&mut a, false); self.live[i] = Some(a); }
        }
    }
    /// Has the player any reason to look at strangers more closely than one does?
    pub(in crate::life) fn has_heard_of_them(&self) -> bool {
        self.soc.p(PLAYER).memory.iter().any(|m| matches!(m.act, Deed::Snatched | Deed::Watched | Deed::Unmasked)) || self.soc.nests.iter().any(|n| self.soc.bearings.of(n.town) == crate::life::bearings::Ken::Been) || self.heard_of_nests
    }
    fn near_a_fire(&self, at: Vec3) -> bool {
        use crate::world::props::{p, DEFS};
        self.find_prop(at, 2.6, |q| q.fill > 0.4 && (q.kind == p::CAMPFIRE || matches!(DEFS[q.kind as usize].what, crate::world::props::Use::Cook(_)))).is_some()
    }
    /// Somebody has seen it, and says so, out loud. And off it comes.
    fn points_at_him(&mut self, by: Id, id: Id) {
        self.soc.is_doubted(id, by);
        if let Some(i) = self.at.get(&by).copied() {
            if let Some(mut a) = self.live[i].take() {
                a.halt();
                (a.chat, a.act, a.tgt) = (None, Act::Point, self.get(id).map(|o| o.eye()));
                a.feel("fear", 0.8);
                a.feel("surprise", 0.9);
                self.utter_at(&mut a, id, &Topic::Hatched(1), 1.0);
                a.plan.push_front(Step::Do { act: Act::Point, secs: 2.0, at: a.tgt });
                self.live[i] = Some(a);
            }
        }
        self.drops_his_face(id);
    }
    /// It comes off, and there it stands. Whoever sees that does not forget it.
    pub fn drops_his_face(&mut self, id: Id) -> bool {
        if !self.soc.p(id).masked() { return false }
        let town = self.soc.p(id).town;
        let given = self.soc.p(id).given.clone();
        self.soc.is_seen_through(id, town);
        self.soc.takes_off(id);
        let nest = self.soc.p(id).cuckoo.as_ref().map_or(0, |c| c.nest);
        let now = self.soc.clock.t;
        let Some(i) = self.at.get(&id).copied() else { return true };
        let Some(mut a) = self.live[i].take() else { return true };
        a.look_key = self.soc.p(id).look_key();
        a.level = crate::life::live::Level::default();
        (a.chat, a.act, a.tgt, a.anchored) = (None, Act::HideFace, None, false);
        a.halt();
        a.plan.clear();
        let at = a.pos;
        self.events.push(Event::Sound { name: "unmask", at: a.eye(), loud: 1.0 });
        let t = self.soc.cuckoo_says(nest, id, Word::Seen, &mut a.rng);
        self.speak(&mut a, 0, t, 0.8);
        // ---- away, and home
        self.soc.drop_errand(id);
        self.soc.next(id);
        self.script(&mut a, false);
        a.react = React::Flee { from: at + crate::life::live::dir_of(a.yaw) * 2.0, t: 6.0 };
        self.live[i] = Some(a);
        self.noises.push(Noise { at, loud: 26.0, by: id, dire: true, plea: Plea::None });
        // ---- and those who were standing there
        let saw: Vec<Id> = self.live.iter().flatten().filter(|o| o.id != id && !self.soc.p(o.id).hatched() && o.fast.is_none() && o.pos.distance(at) < 22.0).map(|o| o.id).collect();
        for w in &saw {
            self.soc.hear(*w, &Memory { when: now, act: Deed::Unmasked, by: id, to: 0, place: town, feel: -1.0, sure: 1.0, from: 0, note: "he took hold of his own jaw, and it came off".into() }, 0);
            let shade = self.shade(id).copied();
            let Some(k) = self.at.get(w).copied() else { continue };
            let Some(mut o) = self.live[k].take() else { continue };
            if let Some(s) = shade { self.sees_one_of_them(&mut o, &s); }
            self.live[k] = Some(o);
        }
        if at.distance(self.you.pos) < 30.0 { self.toast(Tone::Omen, format!("The face of {given} comes off like a glove. That was never {given}.")); }
        true
    }

    /// Somebody who was born sees one of them as it is. True, if that settles what they do now.
    pub(in crate::life) fn sees_one_of_them(&mut self, a: &mut Live, s: &Shade) -> bool {
        if s.kind != Being::Person || !self.soc.p(s.id).bare_faced() || self.soc.p(a.id).hatched() { return false }
        let ph = self.soc.p_mut(a.id).pheno();
        let q = self.soc.p(a.id);
        let grown = q.adult(&self.soc.clock);
        let t = &ph.temper;
        let armed = q.role.armed() || q.role.law();
        // (whoever has been in there knows what that is)
        let knows = self.soc.has_been_theirs(a.id);
        let brave = 0.35 * t.aggro + 0.25 * t.self_control - 0.4 * t.neuro + if armed { 0.8 } else { 0.0 } - 0.5 * knows as u8 as f32 + a.rng.range(-0.2, 0.2);
        a.feel("fear", if knows { 1.0 } else { 0.85 });
        a.feel("surprise", 0.9);
        a.chat = None;
        a.focus = Focus { at: s.eye, who: s.id, pull: 1.8, until: self.time + 3.0 };
        let near = (s.pos - a.pos).length();
        self.utter_at(a, 0, &Topic::Hatched(if knows { 3 } else { 0 }), 1.0);
        a.react = if grown && armed && brave > 0.45 { React::Fight { foe: s.id, t: 0.0 } } else if near < 9.0 && brave < -0.35 { React::Cower { t: 5.0 } } else if near > 24.0 && brave > 0.0 { React::Gawk { at: s.eye, who: s.id, t: 3.0 } } else { React::Flee { from: s.pos, t: 14.0 } };
        // it goes round, and the bell is rung
        let place = self.soc.p(a.id).town;
        let now = self.soc.clock.t;
        if !self.soc.p(a.id).memory.iter().any(|m| m.act == Deed::Watched && m.by == s.id && now - m.when < 600.0) {
            let m = Memory { when: now, act: Deed::Watched, by: s.id, to: a.id, place, feel: -0.8, sure: 1.0, from: 0, note: "horns, and too many eyes".into() };
            self.soc.p_mut(a.id).remember(m.clone());
            if grown { self.soc.cry_danger(a.id, &m, s.pos.into()); }
            let nest = self.soc.p(s.id).cuckoo.as_ref().map_or(0, |c| c.nest);
            if self.soc.land.town_at(s.pos.x as i32, s.pos.z as i32).is_some_and(|t| t.place == place) { self.soc.gets_hot(nest, place, 0.12); }
        }
        true
    }

    /// The player looks closely at somebody who stands before them: what there is to be noticed. Nothing out of the ordinary, about most people.
    pub fn looks_closely_at(&mut self, id: Id) -> Vec<&'static str> {
        let v = self.soc.tells_of(id, PLAYER);
        if v.is_empty() { return vec![] }
        if let Some(m) = self.soc.p_mut(id).cuckoo.as_mut().and_then(|c| c.mask.as_mut()) { *m.doubts.entry(PLAYER).or_insert(0.0) += 0.34; }
        v.into_iter().map(Tell::text).collect()
    }

    /// Somebody of theirs takes somebody by the hand, before whoever may be looking. True, when that is settled, one way or the other.
    pub(in crate::life) fn takes_her(&mut self, a: &mut Live, her: Id, dt: f32) -> (Vec3, bool) {
        let Some(s) = self.shade(her).copied().filter(|_| self.soc.has_a_line(her)) else { return (Vec3::ZERO, true) };
        let d = s.pos - a.pos;
        let flat = d.with_y(0.0).length();
        if flat > 1.25 || d.y.abs() > 1.4 {
            use crate::life::stage::Reach;
            if a.t > 40.0 { return (Vec3::ZERO, true) }
            let hurry = flat < 9.0 && !self.soc.p(a.id).masked();
            // (as near as the ground lets him is near enough, for he has a cord, and a cord can be thrown)
            let throws = flat < 3.4 && d.y.abs() < 2.4;
            match self.go(a, s.pos, 0.9, if hurry { Pace::Run } else { Pace::Walk }, dt) {
                Reach::Going(v) if v.length() > 0.05 || !throws => return (v, false),
                Reach::Cannot if !throws => return (Vec3::ZERO, true),
                _ if !throws => return (Vec3::ZERO, false),
                _ => {}
            }
        }
        a.halt();
        self.turn(a, crate::life::live::yaw_of(d), dt);
        // ---- not as long as somebody stands there and looks
        let near = self.live.iter().flatten().filter(|o| o.id != a.id && o.id != her && !self.soc.p(o.id).hatched() && o.fast.is_none() && o.pos.distance(s.pos) < 13.0).count() + (self.you.here && self.you.pos.distance(s.pos) < 13.0) as usize;
        if near > 0 && self.soc.p(a.id).masked() && a.t < 26.0 {
            if a.sub <= 0.0 { a.sub = 5.0; self.utter_at(a, her, &Topic::Small, 0.4); }
            a.sub -= dt;
            return (Vec3::ZERO, false);
        }
        a.act = Act::Claw;
        let trust = self.soc.p(her).tie(a.id).map_or(0.0, |t| (t.like * 0.5 + t.trust * 0.5).clamp(0.0, 1.0));
        let wild = self.soc.p(her).muscle * 0.45 + self.soc.doubt(her, a.id) * 0.5;
        if a.rng.chance((0.72 + 0.35 * trust - wild).clamp(0.15, 0.96)) {
            let (id, town) = (a.id, self.soc.p(her).town);
            self.soc.p_mut(her).at = s.pos.into();
            self.soc.has_her(id, her);
            self.takes_hold_of(her, crate::life::fast::By::Nest(self.soc.p(id).cuckoo.as_ref().map_or(0, |c| c.nest), her), id);
            self.noises.push(Noise { at: s.pos, loud: 24.0, by: her, dire: true, plea: Plea::Help });
            self.events.push(Event::Sound { name: "snare", at: s.pos + Vec3::Y * 1.3, loud: 0.9 });
            let given = self.soc.p(her).given.clone();
            if self.you.pos.distance(s.pos) < 60.0 && self.soc.p(PLAYER).tie(her).is_some_and(|t| t.known > 0.1) { self.toast(Tone::Harm, format!("Something has {given} by the neck, and leads her away.")); }
            let _ = town;
        } else {
            self.soc.she_gets_away(a.id, her);
            if let Some(o) = self.get_mut(her) { o.feel("fear", 1.0); o.react = React::Flee { from: s.pos - d.normalize_or_zero(), t: 14.0 }; }
            self.noises.push(Noise { at: s.pos, loud: 30.0, by: her, dire: true, plea: Plea::Help });
        }
        a.act = Act::None;
        (Vec3::ZERO, true)
    }
    /// The steps of one who is out there with something in mind: to her; or home with her. False, if that is not what he is about.
    pub(in crate::life) fn goes_about_that(&mut self, a: &mut Live, e: &crate::life::mind::Errand) -> bool {
        let Some(s) = self.soc.p(a.id).cuckoo.as_deref().and_then(|c| c.out.as_deref()).cloned() else { return false };
        use super::sortie::Leg;
        match s.leg {
            Leg::Takes if self.at.contains_key(&s.mark) => {
                // (the diary gives it a minute. Before one's eyes it takes as long as it takes)
                let now = self.soc.clock.t;
                if let Some(q) = &mut self.soc.errands[a.id as usize] { q.until = q.until.max(now + 45.0); }
                a.plan = [Step::Go { to: Vec3::from(e.to), ok: 7.0, pace: Pace::Walk }, Step::Take { who: s.mark }].into();
            }
            Leg::Brings => a.plan = [Step::Go { to: Vec3::from(e.to), ok: 3.0, pace: Pace::Walk }].into(),
            Leg::Home if s.tries > 0 => a.plan = [Step::Go { to: Vec3::from(e.to), ok: 3.0, pace: Pace::Run }].into(),
            Leg::Counts | Leg::Lurks => a.plan = [Step::Go { to: Vec3::from(e.to), ok: 3.0, pace: Pace::Walk }, Step::Stay(crate::life::live::Stay::Hide)].into(),
            _ => return false,
        }
        true
    }
    /// Those of theirs who are out in the country, or among people, and where: for whoever has to come on to the stage.
    pub(in crate::life) fn those_who_are_out(&self) -> Vec<Id> {
        let mut v = vec![];
        for n in &self.soc.nests {
            v.extend(n.held.iter().filter(|h| matches!(h.1.at, super::At::Walked(_))).map(|h| *h.0));
        }
        v.extend(self.soc.people.iter().filter(|p| p.alive() && p.cuckoo.as_ref().is_some_and(|c| c.out.is_some() || c.mask.is_some() || c.duty == Duty::Out)).map(|p| p.id));
        // (whoever has only set out, and is still somewhere under the ground, belongs to the house as yet)
        v.retain(|id| { let w = Vec3::from(self.soc.whereabouts(*id)); self.soc.nest_round(w).is_none_or(|(_, back)| back.transform_point3(w).y > -2.5) });
        v
    }
}
