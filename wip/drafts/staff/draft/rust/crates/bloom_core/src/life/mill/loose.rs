//! Somebody is loose.
//!
//! A cuff has given, or somebody has undone it. They stand on the gallery on their own feet, if they have any, and there are so many stairs. Whoever works on that floor and
//! likes it comes after them, has them by the wrists, and holds them until a frame comes by with nobody in it. Whoever does not like it has something to do just then, over there. And
//! whoever gets as far as the street is out, and nobody's.
//!
//! This is so where somebody is looking. Where nobody is, it is a throw of the dice, and comes to the same (`victims::might_go`).

use super::crew::Ways;
use super::talk::{pick, Known};
use super::taste::Bent;
use super::victims::{is_flat, manner};
use super::words::{CREW, HANGING};
use super::{key, place_of, Cargo, Id, It, Place, Step};
use crate::anim::clip::Act;
use crate::droid::Berth;
use crate::life::live::{yaw_of, Focus, Live, Pace, React, Step as Does};
use crate::life::person::{Deed, Post, Role, PLAYER};
use crate::life::society::Society;
use crate::life::stage::{Reach, Stage};
use crate::life::tidings::Tone;
use crate::rng::{hash, Rng};

use bloom_mill::flow::{Graph, Kind, Tok, Where};
use bloom_mill::score::Voice;
use bloom_mill::station;
use bloom_mill::works::{Docket, Letter};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Somebody who has been let down, or has let themselves down, and is not out yet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Loose {
    pub who: Id,
    pub of: Place,
    /// who has undone it; nought: they have
    pub by: Id,
    /// what was on them, for whoever hangs them up again
    pub docket: Docket,
    /// who has them by the wrists, and since when, stage seconds
    #[serde(skip)]
    pub held: Id,
    #[serde(skip)]
    pub since: f32,
    /// who is on the way to them already: they do not give up because it goes down one stair and up another
    #[serde(skip)]
    pub after: Id,
    // ---- in a great house (`hunt.rs`): how long they have stood still, and how long something has had them by the heel; where they are said to have gone, and for how long that is believed
    #[serde(skip)]
    pub still: f32,
    #[serde(skip)]
    pub heel: f32,
    #[serde(skip)]
    pub told: Option<Vec3>,
    #[serde(skip)]
    pub misled: f32,
}
/// So near one has to be to take hold of somebody.
const REACH: f32 = 1.25;

impl Society {
    /// They are nobody's from now on, and have no place anywhere: it is one of those in the town hall that they are written down under.
    pub(super) fn is_nobodys(&mut self, l: Place, id: Id) {
        let from = self.p(id).town;
        for t in [from, l.0] { self.towns[t as usize].folk.retain(|x| *x != id); }
        self.towns[l.0 as usize].folk.push(id);
        let home = self.keeper(l.0).filter(|k| *k != l).map(|k| Post { town: k.0, lot: k.1, spot: u16::MAX });
        let q = self.p_mut(id);
        (q.town, q.role, q.house, q.post, q.home) = (l.0, Role::None, None, None, home);
        if let Some(d) = q.droid.as_deref_mut() { (d.owner, d.firm, d.price, d.berth) = (0, None, None, Berth::Free); }
    }
    /// It is written down that a frame has come round without them, or a cup.
    pub(super) fn is_missing(&mut self, l: Place, id: Id) {
        let now = self.clock.t;
        if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.lots.iter_mut().rev().find(|t| t.who == id)) { t.steps.push((now, Step::Missing)); }
    }
    /// They hang again. Somebody has looked at the cuffs this time.
    fn hangs_again(&mut self, l: Place, tok: Tok, id: Id, mut d: Docket, by: Id) {
        let Some(m) = self.works.mills.at_mut(l).filter(|m| m.works.flow.get(tok).is_some_and(|t| matches!(t.c.it, It::Frame))) else { return };
        let now = m.works.flow.now;
        // (whoever has been loose is not asked twice)
        if matches!(d.letter, Letter::K | Letter::None) { d.letter = Letter::B; }
        (d.framed, d.begun, d.looked) = (true, false, now);
        let t = m.works.flow.tok_mut(tok);
        (t.c, t.to) = (Cargo { docket: d, it: It::Soul(id) }, None);
        if let Some(q) = self.p_mut(id).droid.as_deref_mut() { (q.owner, q.firm, q.price, q.berth) = (0, Some(l), None, Berth::Line(key(l), tok)); }
        self.p_mut(id).follows = 0;
        self.drop_errand(id);
        self.is_brought_back(l, id, by);
    }
}

impl Stage {
    /// Could somebody undo their cuffs, if they stood near enough? (Those who are only a head are carried off, and those who are half a metre each way as well.)
    pub fn could_be_let_down(&self, id: Id) -> bool {
        self.soc.p(id).droid.as_deref().is_some_and(|d| d.berth.line().is_some() && d.torso.is_some() && !is_flat(d))
    }
    /// What the key for that says: whoever hangs there has cuffs, and whoever stands on one of the round plates behind the Intake has none.
    pub fn how_one_lets_them_down(&self, id: Id) -> &'static str {
        let on = |k, tok| { let l = place_of(k); let w = if let Where::On(w) = self.soc.works.mills.at(l)?.works.flow.get(tok)?.at { w } else { return None }; Some(self.soc.works.mills.plans.get(&l)?.ways[w as usize].kind == Kind::Plate) };
        if self.soc.p(id).droid.as_deref().and_then(|d| d.berth.line()).and_then(|b| on(b.0, b.1)) == Some(true) { "Help them down" } else { "Undo the cuffs" }
    }
    /// Somebody's cuffs are undone, by whoever that is, or by themselves (nought). They come down on their feet, if they have any.
    pub fn lets_down(&mut self, id: Id, by: Id) -> Result<(), String> {
        let no = |s: &str| Err(s.to_string());
        let Some((k, tok)) = self.soc.p(id).droid.as_deref().and_then(|d| d.berth.line()) else { return no("They do not hang anywhere.") };
        let l = place_of(k);
        let (Some(g), Some(m)) = (self.soc.works.mills.plans.get(&l).cloned(), self.soc.works.mills.at(l)) else { return no("There is nobody there.") };
        let name = self.soc.p(id).given.clone();
        let mut docket = Docket::default();
        if let Some(t) = m.works.flow.get(tok) {
            docket = t.c.docket.clone();
            if let Where::In(s) = t.at {
                if m.works.flow.posts[s as usize].run.is_some() && m.works.flow.runs(&g, s as usize) {
                    let what = station::by_id(g.posts[s as usize].make).map_or("It", |m| m.name);
                    return Err(format!("{} has hold of {name}. It would have to be stopped first.", crate::life::handle::capital(what)));
                }
            }
        }
        // ---- the floor under them; and if it is the player, on the player's side of it
        let p = self.get(id).map_or(Vec3::from(self.soc.p(id).at), |a| a.pos);
        let foot = self.soc.entry(l)[1] + self.floor_there(l, p) as f32;
        let down = Vec3::new(p.x, foot, p.z);
        let near = if by == PLAYER { let d = (down - self.you.pos).with_y(0.0); self.you.pos.with_y(foot) + d.clamp_length_max(1.1) } else { down };
        let Some(at) = self.step_off(near, 4, |q| (q - near).length() + if (q.y - foot).abs() > 1.2 { 40.0 } else { 0.0 }).filter(|q| (q.y - foot).abs() < 1.2) else { return no("There is nothing under them to stand on.") };
        if self.soc.off_the_line(l, id).is_none() {
            // (they stood in the hall yet, and waited to be called)
            if let Some(m) = self.soc.works.mills.at_mut(l) { m.gate.retain(|a| a.who != id); }
        }
        self.soc.is_missing(l, id);
        self.soc.is_marked(l, id, if by == id { 0 } else { by });
        self.soc.is_nobodys(l, id);
        if by == PLAYER { self.soc.p_mut(id).follows = PLAYER; }
        self.put_android(id, Berth::Free, at);
        if by != 0 { self.soc.has_let_one_down(l, by, id); }
        let mut r = Rng::new(hash(self.soc.seed, &[id as i64, (self.time * 2.0) as i64, 0x100E]));
        self.soc.works.mills.ear.loose.retain(|x| x.who != id);
        self.soc.works.mills.ear.loose.push(Loose { who: id, of: l, by, docket, since: self.time, ..Default::default() });
        self.runs_for_it(id, l, by);
        let q = self.soc.p(id);
        if let Some(t) = pick(&[HANGING], Voice::Victim, "freed", manner(q, None), &Known::new(), &|_| false, &mut r) { self.says_there(id, if by == id { 0 } else { by }, t, 0.35); }
        // ---- and everybody who has seen that has hands as well
        let floor = self.floor_there(l, at);
        let others: Vec<Id> = self.live.iter().flatten().filter(|a| a.id != id && (a.pos - at).length() < 9.0 && self.soc.p(a.id).wakeful() && self.soc.p(a.id).droid.as_deref().is_some_and(|d| d.berth.line().is_some())).map(|a| a.id).take(4).collect();
        let now = self.soc.clock.t;
        for (k, o) in others.into_iter().enumerate() {
            if let Some(m) = self.soc.works.mills.at_mut(l) { let i = m.inside_mut(o, now); i.hope = (i.hope + 0.25).min(1.0); i.gone = (i.gone - 0.1).max(0.0); }
            if k < 2 { self.soc.may_say(l, Voice::Victim, "begs", o, 0, 1_200 + 1_700 * k as u64); }
        }
        // ---- somebody has noticed
        let hand = self.soc.works.mills.at(l).and_then(|m| m.crew.iter().filter(|h| h.relish > 0.25).map(|h| h.id).find(|h| self.get(*h).is_some_and(|a| self.floor_there(l, a.pos) == floor))).unwrap_or(0);
        if hand != 0 { self.soc.may_say(l, Voice::Staff, if by == PLAYER { "freer" } else { "gone" }, id, hand, 900); }
        Ok(())
    }
    /// Up the stairs; or after whoever has let them down.
    pub(super) fn runs_for_it(&mut self, id: Id, l: Place, by: Id) {
        let door = Vec3::from(self.soc.entry(l));
        let out = self.soc.land.street_by(door.x as i32, door.z as i32).map_or(door, Vec3::from);
        if let Some(a) = self.get_mut(id) {
            a.feel("joy", 0.3);
            a.feel("fear", 0.3);
            if by == PLAYER { a.react = React::Follow { who: PLAYER }; return; }
            a.react = React::None;
            a.halt();
            a.plan = [Does::Go { to: door, ok: 2.0, pace: Pace::Run }, Does::Go { to: out, ok: 3.0, pace: Pace::Run }, Does::Wait(4.0)].into();
        }
    }
    /// Whoever is loose there: who has them, and whether they are out.
    pub(super) fn who_is_loose(&mut self, l: Place, g: &Graph) {
        for id in std::mem::take(&mut self.soc.works.mills.ear.drops) { let _ = self.lets_down(id, 0); }
        if self.soc.works.mills.ear.loose.is_empty() { return; }
        let v = std::mem::take(&mut self.soc.works.mills.ear.loose);
        let mut stay = vec![];
        for mut x in v {
            // (off the stage altogether, or in somebody's arms, or hanging again already)
            let Some((pos, put)) = self.get(x.who).filter(|_| x.of == l).map(|a| (a.pos, a.put)) else { continue };
            if !self.soc.p(x.who).alive() || put && self.soc.p(x.who).droid.as_deref().is_none_or(|d| d.berth != Berth::Free) { continue; }
            if self.soc.land.lot_at(pos.x.floor() as i32, pos.z.floor() as i32) != Some(l) { self.is_out(&x); continue; }
            if x.held != 0 {
                // (Fetch has them by the wrist, and they are walked past everybody before they hang again)
                let led = self.soc.is_one_of_the_twelve(x.held).is_some_and(|k| k.1 == super::staff::Kind::Fetch);
                let (reach, long) = if led { (REACH + 2.6, 11.0) } else { (REACH + 0.9, 1.6) };
                let has = self.get(x.held).is_some_and(|h| (h.pos - pos).length() < reach && h.react.is_none()) && self.soc.p(x.held).wakeful();
                if !has {
                    // ---- they have let go, or somebody has made them
                    (x.held, x.since) = (0, self.time);
                    self.runs_for_it(x.who, l, x.by);
                } else if let Some(tok) = self.a_frame_with_nobody_in_it(l, g, pos).filter(|_| self.time - x.since > long) {
                    let (id, by, d) = (x.who, x.held, x.docket.clone());
                    let at = self.soc.where_on_the_line(key(l), tok).map_or(pos, |p| p.0);
                    if let Some(a) = self.get_mut(id) { a.react = React::None; }
                    self.soc.hangs_again(l, tok, id, d, by);
                    self.put_android(id, Berth::Line(key(l), tok), at);
                    self.events.push(crate::life::stage::Event::Sound { name: "chain", at, loud: 0.7 });
                    self.soc.may_say(l, Voice::Victim, "caught", id, by, 700);
                    continue;
                } else if let Some(a) = self.get_mut(x.who).filter(|_| !led) { a.react = React::Held { by: x.held }; }
            }
            stay.push(x);
        }
        stay.append(&mut self.soc.works.mills.ear.loose);
        self.soc.works.mills.ear.loose = stay;
    }
    /// One that comes by overhead just there, and is wanted by nobody.
    fn a_frame_with_nobody_in_it(&self, l: Place, g: &Graph, at: Vec3) -> Option<Tok> {
        let m = self.soc.works.mills.at(l)?;
        m.works.flow.toks.iter().filter(|t| matches!(t.c.it, It::Frame) && matches!(t.at, Where::On(w) if g.ways[w as usize].kind == Kind::Rail)).filter_map(|t| {
            let p = self.soc.where_on_the_line(key(l), t.id)?.0;
            let d = (p - at).with_y(0.0).length();
            (d < 3.4 && (-1.0..6.5).contains(&(p.y - at.y))).then_some((d, t.id))
        }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }
    /// As far as the street. One does not look round there: that is for whoever stands at the scales.
    fn is_out(&mut self, x: &Loose) {
        let (l, id) = (x.of, x.who);
        let now = self.soc.clock.t;
        self.soc.deed(Deed::Escaped, id, 0, l.0, None, "the Line".into());
        let q = self.soc.p_mut(id);
        q.mood.add("joy", 0.5);
        q.mood.fade_one("fear", 0.5);
        if x.by != 0 { let t = q.tie_mut(x.by, now); (t.like, t.trust, t.known) = ((t.like + 0.2).min(1.0), (t.trust + 0.2).min(1.0), t.known.max(0.5)); }
        let name = q.given.clone();
        if x.by == PLAYER { self.toast(Tone::Gift, format!("{name} is out of there.")); }
        if let Some(m) = self.soc.works.mills.at_mut(l) { for h in m.crew.iter_mut().filter(|h| h.relish > 0.4) { if h.ways.sore_at == 0 { h.ways.sore_at = id; } } }
    }
    /// One of them is loose, and here is somebody who works there. Nothing, if it is none of their business.
    pub(super) fn goes_after(&mut self, a: &mut Live, l: Place, ways: &Ways, relish: f32, dt: f32) -> Option<Vec3> {
        if relish < 0.25 || ways.bent == Bent::Soft { return None; }
        let me = a.id;
        let (who, held, pos, eye, on_it) = self.soc.works.mills.ear.loose.iter().filter(|x| x.of == l && (x.held == 0 || x.held == me)).filter_map(|x| self.get(x.who).map(|o| (x.who, x.held, o.pos, o.eye(), x.after == me))).filter(|x| { let d = x.2 - a.pos; let (far, high) = if x.4 { (40.0, 9.0) } else { (16.0, 5.0) }; d.length() < far && d.y.abs() < high }).min_by(|x, y| (x.2 - a.pos).length().total_cmp(&(y.2 - a.pos).length()))?;
        // (whoever does not care goes as far as it is no trouble)
        if ways.bent == Bent::Sour && held == 0 && (pos - a.pos).length() > 5.0 { return None; }
        a.focus = Focus { at: eye, who, pull: 2.0, until: self.time + 0.4 };
        // (between a lever and the other side of the shaft there may be a machine that nobody walks through: then it is once down and up again, and they are not lost sight of on the way)
        if !on_it { if let Some(x) = self.soc.works.mills.ear.loose.iter_mut().find(|x| x.who == who && x.after == 0) { x.after = me; } }
        if (pos - a.pos).length() > if held == me { REACH + 0.5 } else { REACH } {
            return match self.go(a, pos, REACH * 0.8, Pace::Run, dt) {
                Reach::Going(v) => { (a.act, a.tgt) = (Act::None, None); Some(v) }
                _ => None,
            };
        }
        a.halt();
        self.turn(a, yaw_of(pos - a.pos), dt);
        (a.act, a.tgt, a.rate) = (Act::Tug, Some(pos + Vec3::Y * 1.05), 1.0);
        if held == 0 {
            let t = self.time;
            if let Some(x) = self.soc.works.mills.ear.loose.iter_mut().find(|x| x.who == who) { (x.held, x.since) = (me, t); }
            if let Some(b) = self.get_mut(who) { b.halt(); b.react = React::Held { by: me }; b.feel("fear", 0.6); }
            let mut r = Rng::new(hash(self.soc.seed, &[me as i64, who as i64, (t * 2.0) as i64, 0x6A0]));
            let given = self.soc.p(who).given.clone();
            if let Some(t) = pick(&[CREW], Voice::Staff, "caught", ways.bent.temper(), &Known::new().with("name", given), &|t| self.soc.works.mills.ear.had(t), &mut r) {
                self.soc.works.mills.ear.keep(&t);
                self.speak(a, who, t, 0.5);
            }
        }
        Some(Vec3::ZERO)
    }
}
