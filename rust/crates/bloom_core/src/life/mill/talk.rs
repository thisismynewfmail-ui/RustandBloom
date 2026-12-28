//! What is said down there when nothing in particular is being done to anybody. What is said to a machine, and by whoever stands beside it, is said at the moment at which it does something (`seen`,
//! `what_is_said`). This is the rest of the day: two of those who work there pass each other and are tired of each other; one of them has nobody to see to; one looks round and there you are.
//! In the dark, on the drum, somebody asks whether it is still going round. And whoever has been through the press has had time to think of something to say.
//!
//! One at a time, and never while anybody else is speaking: there are fifty people in there, and what makes it hard to bear is that one understands every word. Only what somebody who
//! stands there could hear is thought of at all, and whoever answers waits until the other has finished. The words are in `life/gloat.rs`.

use super::floor::Floor;
use super::hands::Minds;
use super::*;
use crate::droid::{Berth, Change};
use crate::life::gloat::{self, Gloat};
use crate::life::person::{Deed, PLAYER};
use crate::life::stage::{Msg, Stage};
use crate::rng::{hash, Rng};
use crate::time::DAY;
use crate::world::props::p;
use glam::Vec3;

/// Something that might be said just now.
enum Said {
    /// by one of the crew: to whom, and about whom
    Crew(Id, Gloat, Option<Id>),
    /// by one of them to another
    Between(Id, Id),
    /// by one of those on the drum, to nobody; and somebody answers
    Choir(Id, Id),
    /// by whoever has been through a press; and to whoever has been put next to them
    Pressed(Id, Option<Id>),
    /// by one of those who go round in the cold room: to nobody; to whoever hangs before them; and to whoever has come down there, with one of those who work there behind that somebody or not
    Cold(Id),
    Pair(Id, Id),
    To(Id, bool, bool),
}

/// Nobody of them speaks to the same face again for so long, seconds.
const AGAIN: f32 = 70.0;

/// So long it takes to say that, seconds, and to have understood it.
fn takes(text: &str) -> f32 {
    1.5 + 0.052 * text.len() as f32
}

impl Stage {
    /// Has somebody let them down from there already, not so long ago?
    pub(super) fn has_got_away(&self, id: Id) -> bool {
        let now = self.soc.clock.t;
        self.soc.p(id).memory.iter().any(|m| m.act == Deed::Saved && m.note == super::desk::OFF_THE_RAIL && m.to == id && now - m.when < 40.0 * DAY)
    }
    /// Whoever of the crew is nearest to that, and has nothing else on their mind.
    pub(super) fn nearest_of_them(&self, l: Place, at: Vec3, far: f32) -> Option<Id> {
        self.soc.crew(l).into_iter().filter_map(|i| { let a = self.get(i)?; a.react.is_none().then(|| (i, (a.pos - at).length())) }).filter(|q| q.1 < far).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0)
    }
    /// One word more, when nobody else has said anything for a while.
    pub(super) fn they_talk(&mut self, l: Place, k: usize, f: &Floor, dt: f32) {
        if self.plants.spoke > 0.0 || !self.you.here {
            return;
        }
        let mut r = Rng::new(hash(self.soc.seed, &[(self.time * 20.0) as i64, k as i64, 0x7A1C]));
        if !r.chance(dt * 0.30) {
            return;
        }
        let Some(said) = self.what_might_be_said(l, k, f, &mut r) else { return };
        let long = match said {
            Said::Crew(by, g, about) => {
                if g == Gloat::You { self.plants.met.insert(by, self.time); }
                let to = if g == Gloat::You { Some(PLAYER) } else { about };
                if self.gloats_about(by, g, to, about, None, 0.6) { 3.6 } else { 0.4 }
            }
            Said::Between(a, b) => {
                let id = |s: &Stage, i: Id| s.soc.p(i).droid.as_ref().map_or("", |d| d.head.model().id);
                let (x, y) = (id(self, a), id(self, b));
                // (some of them never begin)
                let Some((a, b, (one, two))) = gloat::between(x, y, &mut r).map(|t| (a, b, t)).or_else(|| gloat::between(y, x, &mut r).map(|t| (b, a, t))) else { return };
                let (first, then) = (takes(&one), takes(&two));
                self.says_aloud(a, b, one, 0.7);
                self.mail.push((b, Msg::Later { from: a, text: two, secs: first }));
                first + then
            }
            Said::Cold(a) => {
                let Some(t) = self.something_new(|s| gloat::cold(s, a, &mut r)) else { return };
                let long = takes(&t);
                self.says_aloud(a, 0, t, 0.42);
                long
            }
            Said::Pair(a, b) => {
                let Some((one, two)) = gloat::cold_pair(&self.soc, a, b, &mut r).filter(|t| !self.plants.echoes(&t.0, self.time)) else { return };
                self.plants.is_said(&one, self.time);
                let (first, then) = (takes(&one), takes(&two));
                self.says_aloud(a, b, one, 0.45);
                self.mail.push((b, Msg::Later { from: a, text: two, secs: first }));
                first + then
            }
            Said::To(a, behind, still) => {
                self.plants.met.insert(a, self.time);
                let Some(t) = self.something_new(|s| gloat::cold_you(s, a, PLAYER, behind, still, &mut r)) else { return };
                let long = takes(&t);
                // (they look at whoever it is, as long as that is to be seen)
                self.mail.push((a, Msg::Look { at: self.you.eye, who: PLAYER, pull: 2.0 }));
                self.says_aloud(a, PLAYER, t, 0.55);
                long
            }
            Said::Choir(a, b) => {
                let (Some(one), two) = (self.something_new(|s| gloat::choir(s, a, &mut r)), gloat::choir(&self.soc, b, &mut r)) else { return };
                let first = takes(&one) + 0.7;
                self.says_aloud(a, 0, one.clone(), 0.42);
                match two.filter(|t| *t != one) {
                    Some(t) => { let then = takes(&t); self.mail.push((b, Msg::Later { from: a, text: t, secs: first })); first + then }
                    None => first,
                }
            }
            Said::Pressed(a, b) => {
                let Some(t) = self.something_new(|s| b.and_then(|b| gloat::next_to(s, a, b, &mut r)).or_else(|| gloat::cubed(s, a, &mut r))) else { return };
                let long = takes(&t);
                self.says_aloud(a, b.unwrap_or(0), t, 0.45);
                long + 1.0
            }
        };
        self.plants.spoke = self.plants.spoke.max(long);
    }
    /// What comes to mind first that nobody has said here in the last minutes.
    fn something_new(&mut self, mut one: impl FnMut(&Society) -> Option<String>) -> Option<String> {
        for _ in 0..6 {
            let t = one(&self.soc)?;
            if !self.plants.echoes(&t, self.time) {
                self.plants.is_said(&t, self.time);
                return Some(t);
            }
        }
        None
    }
    /// Upstairs, in the light: whoever stands behind the counter there has something to say too, to somebody who is `bringing` one of them or to somebody who has come to buy. (An ordinary
    /// person, and not one of those from below: nobody lets them up.)
    pub(in crate::life) fn the_clerk_says(&mut self, l: Place, to: Id, bringing: bool, about: Option<Id>, secs: f32) {
        let Some(at) = self.get(to).map(|a| a.pos).or((to == PLAYER).then_some(self.you.pos)) else { return };
        let staff = self.soc.lots.get(&l).map_or(vec![], |f| f.staff.clone());
        let who = staff.into_iter().filter(|i| *i != to && !self.soc.p(*i).made()).filter_map(|i| { let a = self.get(i)?; (a.react.is_none() && a.say.is_none()).then(|| (i, (a.pos - at).length())) }).filter(|q| q.1 < 9.0).min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((who, _)) = who else { return };
        let mut r = Rng::new(hash(self.soc.seed, &[who as i64, (self.time * 4.0) as i64, 0xC1E2]));
        let name = about.map(|i| self.soc.p(i).given.clone());
        let text = gloat::counter(&mut r, bringing, name.as_deref());
        self.mail.push((who, Msg::Later { from: to, text, secs }));
    }
    fn what_might_be_said(&self, l: Place, k: usize, f: &Floor, r: &mut Rng) -> Option<Said> {
        let c = self.you.pos;
        let m = &self.soc.works.mills[k];
        let heard = |p: Vec3, far: f32| (p - c).length() < far && (p.y - c.y).abs() < 4.6;
        let mut v: Vec<(f32, Said)> = vec![];
        // ---- those who work there
        let crew: Vec<(Id, Vec3, Option<Minds>)> = self.soc.crew(l).into_iter().filter_map(|i| { let a = self.get(i)?; (a.react.is_none() && a.say.is_none() && heard(a.pos, 17.0)).then(|| (i, a.pos, self.soc.minds_which(l, i))) }).collect();
        for (i, at, minds) in &crew {
            let (i, at) = (*i, *at);
            let there = minds.is_some_and(|m| (m.at - at).length() < 1.8);
            match minds.and_then(|m| m.who).filter(|w| there && self.soc.p(*w).wakeful()) {
                // (somebody is in there, and nothing is being done to them just now)
                Some(w) => {
                    v.push((0.5, Said::Crew(i, Gloat::Names, Some(w))));
                    v.push((0.35, Said::Crew(i, Gloat::Wish, Some(w))));
                    if self.get(w).is_some_and(|a| a.say.is_none()) { v.push((0.5, Said::Crew(i, Gloat::Silent, Some(w)))) }
                }
                None => {
                    let alone = !self.near(at, 9.0).any(|s| s.id != i && s.id != PLAYER);
                    v.push(if alone { (0.55, Said::Crew(i, Gloat::Alone, None)) } else { (0.3, Said::Crew(i, Gloat::Bored, None)) });
                }
            }
            // (once, and then not again for a while: they are not ill-mannered)
            if heard(at, 6.5) && self.soc.p(PLAYER).alive() && self.plants.met.get(&i).is_none_or(|t| self.time - t > 80.0) {
                v.push((1.8, Said::Crew(i, Gloat::You, None)));
            }
            if f.all(p::SUMP).any(|s| (Vec3::from(f.stands[s].at.translation) - at).length() < 9.0) {
                v.push((0.5, Said::Crew(i, Gloat::OldOne, None)));
            }
            if self.soc.p(i).droid.as_ref().is_some_and(|d| d.all().any(|(_, l)| l.grade <= 1)) {
                v.push((0.2, Said::Crew(i, Gloat::Mend, None)));
            }
            // ---- whoever goes by them
            for s in self.near(at, 7.5).filter(|s| s.id != PLAYER && s.id != i) {
                let q = self.soc.p(s.id);
                let Some(d) = q.droid.as_deref().filter(|_| q.wakeful() && !gloat::cruel(q)) else { continue };
                let line = matches!(d.berth, Berth::Line(_));
                if d.press.is_some() {
                    v.push((0.7, Said::Crew(i, Gloat::Square, Some(s.id))));
                } else if line && d.torso.is_none() {
                    v.push((0.8, Said::Crew(i, Gloat::Head, Some(s.id))));
                } else if d.berth == Berth::Free && d.firm == Some(l) && d.past.last().is_some_and(|q| q.what == Change::Fitted && self.soc.clock.t - q.when < 10.0) {
                    v.push((1.2, Said::Crew(i, Gloat::Each, Some(s.id))));
                }
            }
            for (j, b, _) in crew.iter().filter(|q| q.0 != i && (q.1 - at).length() < 9.5) {
                let _ = b;
                v.push((0.45, Said::Between(i, *j)));
            }
        }
        // ---- the drum. (Behind a lid nobody hears them)
        if let Some(s) = f.find(p::CHOIR).filter(|s| heard(f.stands[*s].out(Vec3::Y * 40.0), 15.0) && !m.hushed(*s)) {
            let who: Vec<Id> = self.soc.whoever_is_in(f.stands[s].q.id).into_iter().map(|q| q.1).filter(|i| self.at.contains_key(i) && self.soc.p(*i).wakeful()).collect();
            if who.len() > 1 {
                let a = r.below(who.len());
                let b = (a + 1 + r.below(who.len() - 1)) % who.len();
                v.push((1.5, Said::Choir(who[a], who[b])));
            }
        }
        // ---- the cold room: whoever goes by just now, and whoever hangs before them
        if let Some(line) = f.cold {
            let long = f.lines[line as usize].t.long();
            let still = m.halt.is_some() || m.lines[line as usize].run < 0.05;
            let there: Vec<(f32, Id)> = m.in_the_cold(f).into_iter().filter_map(|l| { let Spot::On { s, .. } = l.spot else { return None }; Some((s, l.what.who()?)) }).collect();
            let near = |i: Id, far: f32| self.get(i).filter(|a| a.say.is_none() && self.soc.p(i).wakeful() && heard(a.pos, far)).map(|a| (a.pos - c).length());
            let behind = crew.iter().any(|q| { let d = q.1 - c; d.length() < 5.5 && d.dot(self.you.look) < 0.0 });
            for (s, i) in &there {
                if near(*i, 11.0).is_none() { continue }
                v.push((0.25, Said::Cold(*i)));
                // (somebody else before them, and not one of the dark ones: that has been tried)
                let next = there.iter().filter(|q| q.1 != *i).map(|q| ((q.0 - s).rem_euclid(long), q.1)).filter(|q| q.0 < 5.2).min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, b)) = next.filter(|q| near(q.1, 13.0).is_some()) { v.push((0.8, Said::Pair(*i, b))) }
                if let Some(d) = near(*i, 4.6).filter(|_| self.soc.p(PLAYER).alive() && self.plants.met.get(i).is_none_or(|t| self.time - t > AGAIN)) {
                    v.push((3.0 - 0.4 * d, Said::To(*i, behind, still)));
                }
            }
        }
        // ---- and whoever is a cube, or a plate
        let pressed: Vec<(Id, Vec3)> = self.near(c, 9.0).filter(|s| heard(s.pos, 9.0) && self.soc.p(s.id).wakeful() && self.soc.p(s.id).droid.as_ref().is_some_and(|d| d.press.is_some())).map(|s| (s.id, s.pos)).collect();
        for (a, at) in &pressed {
            v.push((0.5, Said::Pressed(*a, None)));
            if let Some((b, _)) = pressed.iter().filter(|q| q.0 != *a && (q.1 - *at).length() < 1.4).min_by(|x, y| (x.1 - *at).length().total_cmp(&(y.1 - *at).length())) {
                v.push((0.5, Said::Pressed(*a, Some(*b))));
            }
        }
        if v.is_empty() {
            return None;
        }
        let w: Vec<f32> = v.iter().map(|q| q.0).collect();
        Some(v.swap_remove(r.weighted(&w)).1)
    }
}
