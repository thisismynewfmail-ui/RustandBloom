//! What reaches somebody who has a model for a mind, and how much of it wants thinking about.
//!
//! Nothing here asks the model for anything. Whatever is said within earshot comes by one door ([`Stage::words_pass`]), and everything else
//! is found by looking: at what has been written into their journal since, at what they have come to know of others, at what they are about,
//! what they see, what they lack and what has become of their place in the world. Each of it is a moment in the stream they are told of; what
//! is worth it goes into what they remember; and each stirs them as much as it weighs. When enough has gathered they are asked (`cycle`).
//!
//! Here also is what they are given to begin with ([`Stage::first_light`]): the life they have had, as far as the world knows it; and what they
//! are told when they have had no model for a while and have one again ([`Stage::come_back_to`]).

use super::past::{Episode, Sort};
use super::{Kind, Line, Mark, Via};
use crate::life::beast;
use crate::life::live::{Bound, React};
use crate::life::mind::Goal;
use crate::life::person::{Id, *};
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::llm::prompt;
use crate::time::{DAY, HOUR};
use glam::Vec3;

/// Something that touches them.
#[derive(Clone, Debug, Default)]
struct Stroke {
    kind: Kind,
    text: String,
    who: Id,
    weight: f32,
    /// how much it wants thinking about
    stir: f32,
    /// whether it is remembered: how it came to them, how much it matters, and who told them
    keep: Option<(Sort, f32, Id)>,
}
impl Stroke {
    fn saw(text: impl Into<String>, who: Id, weight: f32, stir: f32) -> Stroke {
        Stroke { text: text.into(), who, weight, stir, ..Default::default() }
    }
    fn kept(mut self, sort: Sort, weight: f32) -> Stroke {
        self.keep = Some((sort, weight, 0));
        self
    }
}
/// And how they are looked at the next time.
#[derive(Default)]
struct Fresh {
    note: f64,
    deeds: Option<Vec<u64>>,
    errand: String,
    react: String,
    low: u16,
    met: Vec<Id>,
}

/// What to call somebody in the middle of a sentence, for one who may not know them.
pub fn short(s: &Society, me: Id, who: Id) -> String {
    if who == 0 {
        return "somebody".into();
    }
    if beast::is_beast(who) {
        return "an animal".into();
    }
    let q = s.p(who);
    let known = s.p(me).tie(who).is_some_and(|t| t.known > 0.06 || t.kin != Kin::None);
    match (known, who) {
        (true, PLAYER) => format!("{} (the traveller)", q.given),
        (false, PLAYER) => "the traveller".into(),
        (true, _) if q.made() => format!("{} (an android)", q.given),
        (true, _) => q.given.clone(),
        _ => prompt::called(s, me, who),
    }
}
fn deed_key(m: &Memory) -> u64 {
    crate::rng::hash(m.act as u64, &[m.by as i64, m.to as i64, (m.when * 4.0) as i64])
}
/// Lines in a journal that only say over again what they have heard with their own ears.
fn twice_told(t: &str) -> bool {
    t.contains(" said to me: \"") || t.starts_with("Spoke with ") || t.starts_with("Talked with ")
}
/// So a journal says that a letter has come (`Society::arrives`), and how it began.
const CAME: &str = "A letter came from ";
const NEEDS: [(&str, &str, &str); 10] = [
    ("food", "You are hungry.", "You are starving."), ("water", "You are thirsty.", "Your mouth is dry as dust."), ("sleep", "You are tired.", "You can hardly keep your eyes open."), ("relief", "", "It cannot wait much longer."), ("wash", "You would like to wash.", "You are filthy."),
    ("company", "You have hardly spoken to anybody of late.", "You are lonely."), ("fun", "The days are all alike.", "You are bored out of your mind."), ("comfort", "Your feet hurt.", "Everything hurts."), ("safety", "You do not feel safe.", "You are in fear for your life."), ("purpose", "You wonder what it is all for.", "Nothing you do seems to matter."),
];

impl Stage {
    /// Somebody has said something, to somebody or to nobody. Whoever takes note of such things and could hear it has heard it. `at` is where it
    /// was said; nowhere, for what goes over a wire or on paper.
    pub fn words_pass(&mut self, by: Id, to: Id, text: &str, loud: f32, at: Option<Vec3>, via: Via) {
        if self.brain.agents.is_empty() || text.trim().is_empty() {
            return;
        }
        let now = self.soc.clock.t;
        for id in self.brain.agents.heeding() {
            let part = by == id || to == id;
            if by == PLAYER && self.overlooks_you(id) { continue }
            let q = self.soc.p(id);
            if !q.alive() || by != id && !q.body.conscious() || by != id && q.droid.as_ref().is_some_and(|d| !d.on) {
                continue;
            }
            if !part {
                // ---- within earshot? (Whoever is just now speaking themselves is not on the stage for as long as that takes)
                let (Some(at), Some(a)) = (at, self.get(id)) else { continue };
                if (a.pos - at).length() > 3.0 + loud * 11.0 || matches!(a.plan.front(), Some(crate::life::live::Step::Stay(crate::life::live::Stay::Bed))) && a.anchored {
                    continue;
                }
            }
            let s = &self.soc;
            let (x, y) = (short(s, id, by), short(s, id, to));
            let how = match via { Via::Wire => " over the handset", Via::Paper => " in a letter", _ => "" };
            let (kind, line, weight) = if by == id {
                (Kind::Said, if to == 0 { format!("You said to yourself: \"{text}\"") } else { format!("You said to {y}{how}: \"{text}\"") }, 0.2)
            } else if to == id {
                (Kind::Heard, format!("{x} said to you{how}: \"{text}\""), 0.45)
            } else if to == 0 {
                (Kind::Heard, format!("{x} said aloud: \"{text}\""), 0.12)
            } else {
                (Kind::Heard, format!("{x} said to {y}: \"{text}\""), 0.10)
            };
            let l = self.line(now, by, to, text, at.map_or_else(|| s.whereabouts(id), Into::into), via);
            let Some(a) = self.brain.agents.get_mut(id) else { continue };
            a.log(l);
            a.beat(now, kind, line, if by == id { to } else { by }, weight);
        }
    }
    /// The same, as it is written down.
    pub(super) fn line(&self, t: f64, by: Id, to: Id, text: &str, at: [f32; 3], via: Via) -> Line {
        let s = &self.soc;
        let name = |i: Id| if i == 0 { String::new() } else if beast::is_beast(i) { "an animal".into() } else { s.p(i).name() };
        Line { n: 0, t, at: super::stamp(s, t), place: super::place_name(s, at), by, name: name(by), to, to_name: name(to), text: text.to_string(), via }
    }
    /// Something has passed between somebody and one of them that was not words: it stands in the same log.
    pub(crate) fn deed_passes(&mut self, by: Id, to: Id, what: &str) {
        if self.brain.agents.is_empty() {
            return;
        }
        let now = self.soc.clock.t;
        for id in self.brain.agents.heeding().into_iter().filter(|i| *i == by || *i == to) {
            let l = self.line(now, by, to, what, self.soc.whereabouts(id), Via::Deed);
            if let Some(a) = self.brain.agents.get_mut(id) {
                a.log(l);
            }
        }
    }

    /// Look at each of them, a few times a second: what is otherwise than it was?
    pub(super) fn take_note(&mut self, dt: f32) {
        self.what_was_set_going();
        for id in self.brain.agents.heeding() {
            if !self.soc.p(id).alive() {
                self.it_is_over(id);
                continue;
            }
            let min = dt as f64 * self.soc.pace as f64;
            let Some(a) = self.brain.agents.get_mut(id) else { continue };
            a.now.idle += min;
            a.now.heed_t -= dt;
            a.now.mark_t -= dt;
            if a.now.heed_t > 0.0 {
                continue;
            }
            a.now.heed_t = 0.4;
            let full = a.now.mark_t <= 0.0;
            if full {
                a.now.mark_t = 2.5;
            }
            let (v, f) = self.strokes(id, full);
            self.it_reaches(id, v, f);
            if full {
                self.place_in_the_world(id, true);
                self.day_by_day(id);
                self.lets_it_run_together(id);
            }
        }
    }

    /// What there is before them is gathered up by the model when there is too much of it (`Ask::Fold`). When nobody answers, or they are only looked in upon, it runs together by itself, or
    /// it would go on growing for as long as they live.
    fn lets_it_run_together(&mut self, id: Id) {
        if self.brain.folding(id) || self.brain.agents.on(id) && self.brain.awake() && self.brain.agents.get(id).is_some_and(|a| a.mind.lately.iter().map(|b| b.text.len() + 12).sum::<usize>() < super::sheet::STREAM * 2) {
            return;
        }
        if let Some((k, _)) = self.brain.agents.get(id).and_then(Stage::overflowing) {
            self.fold(id, k, None);
        }
    }
    /// Everything that touches them now.
    fn strokes(&self, id: Id, full: bool) -> (Vec<Stroke>, Fresh) {
        let s = &self.soc;
        let (q, now) = (s.p(id), s.clock.t);
        let Some(a) = self.brain.agents.get(id) else { return Default::default() };
        let (m, n) = (&a.mind.mark, &a.now);
        let mut v = vec![];
        let mut f = Fresh { note: m.note, errand: n.errand.clone(), react: n.react.clone(), low: n.low, ..Default::default() };
        // ---- nobody in to notice anything
        let dark = q.droid.as_ref().is_some_and(|d| !d.on);
        if dark || !q.body.conscious() {
            f.react = if dark { "dark" } else { "out" }.into();
            return (v, f);
        }
        // ---- what has been written into their journal
        for x in q.journal.iter().rev().take_while(|x| x.when > m.note).collect::<Vec<_>>().into_iter().rev() {
            f.note = f.note.max(x.when);
            if twice_told(&x.text) || x.text.starts_with(CAME) && n.post.iter().any(|t| (t - x.when).abs() < 0.05) {
                continue;
            }
            v.push(Stroke { kind: Kind::Saw, text: x.text.clone(), who: x.who.first().copied().unwrap_or(0), weight: x.weight, stir: x.weight * 0.8, keep: Some((Sort::Lived, x.weight, 0)) });
        }
        // ---- what they have come to know of others, or has been done to them
        if full {
            let keys: Vec<u64> = q.memory.iter().map(deed_key).collect();
            for (x, k) in q.memory.iter().zip(&keys) {
                if m.deeds.contains(k) || matches!(x.act, Deed::Explored | Deed::Built) && x.from != 0 {
                    continue;
                }
                let t = told_to(s, x, id);
                let mine = x.by == id || x.to == id;
                let w = (x.feel.abs() * 0.7 + x.act.weigh().1 * 0.3 + mine as u8 as f32 * 0.15).clamp(0.05, 1.0) * if x.from != 0 { 0.7 } else { 1.0 };
                let other = if x.by == id { x.to } else { x.by };
                let line = if x.from != 0 { format!("{} told you: {t}.", cap(&short(s, id, x.from))) } else { format!("{}.", cap(&t)) };
                v.push(Stroke { kind: Kind::Saw, text: line, who: other, weight: w, stir: if now - x.when < 6.0 * HOUR || x.from != 0 { w * 0.9 } else { 0.1 }, keep: Some((if x.from != 0 { Sort::Told } else { Sort::Lived }, w, x.from)) });
            }
            f.deeds = Some(keys);
        }
        // ---- what they are about
        if let Some(e) = s.errands[id as usize].as_ref() {
            let key = format!("{:?} {:?} {} {:.0}", e.goal, e.lot, e.with, e.set_out);
            if key != n.errand {
                if n.errand.starts_with("Sleep") && e.goal != Goal::Sleep {
                    let h = s.clock.hour();
                    v.push(Stroke { kind: Kind::Time, ..Stroke::saw(format!("You wake up. It is {}.", s.clock.clock()), 0, 0.3, if (4.0..13.0).contains(&h) { 0.9 } else { 0.3 }) });
                } else if !n.errand.is_empty() {
                    v.push(Stroke { kind: Kind::Did, ..Stroke::saw(format!("Now you are {}.", s.status(id)), e.with, 0.05, 0.04) });
                }
                f.errand = key;
            }
        }
        // ---- the body overruling everything, and then letting go again
        let live = self.get(id);
        let react = live.map_or(String::new(), |l| match l.react {
            React::Fight { foe, .. } => format!("fight {foe}"),
            React::Flee { .. } => "flee".into(),
            React::Cower { .. } => "cower".into(),
            React::Yield { to, .. } => format!("yield {to}"),
            React::Arrest { who, .. } => format!("arrest {who}"),
            React::Down { .. } => "down".into(),
            React::Help { who, .. } => format!("help {who}"),
            _ => match l.bound { Bound::Free => String::new(), Bound::Led => "led".into(), _ => "bound".into() },
        });
        if react != n.react {
            let who: Id = react.split(' ').nth(1).and_then(|x| x.parse().ok()).unwrap_or(0);
            let w = || short(s, id, who);
            let t = match react.split(' ').next().unwrap_or("") {
                "fight" => Some((format!("You are fighting {}.", w()), 0.9)),
                "flee" => Some(("You are running, before you have thought about it.".to_string(), 0.8)),
                "cower" => Some(("You are on the ground with your arms over your head.".into(), 0.5)),
                "yield" => Some((format!("You have your hands up, before {}.", w()), 0.9)),
                "arrest" => Some((format!("You are going to take {} in.", w()), 0.5)),
                "down" => Some(("You are down.".into(), 0.7)),
                "help" => Some((format!("You are kneeling by {}, who is hurt.", w()), 0.4)),
                "led" => Some(("There is a collar round your neck, and somebody has the chain.".into(), 1.0)),
                "bound" => Some(("Your hands are bound.".into(), 1.0)),
                _ => match n.react.as_str() {
                    "dark" => Some(("There was nothing, and then it is later. Somebody has switched you on again.".into(), 1.0)),
                    "out" => Some(("You come to.".into(), 0.9)),
                    "bound" | "led" => Some(("You are free again.".into(), 0.9)),
                    "" => None,
                    _ => Some(("It is over, for the moment.".into(), 0.6)),
                },
            };
            if let Some((t, stir)) = t {
                let keep = stir > 0.65;
                let k = Stroke::saw(t.clone(), who, stir * 0.7, stir);
                v.push(if keep { Stroke { keep: Some((Sort::Lived, stir * 0.5, 0)), ..k } } else { k });
            }
            f.react = react;
        }
        // ---- whom they see
        if let Some(l) = live.filter(|_| !matches!(f.errand.split(' ').next(), Some("Sleep"))) {
            for x in l.seen.iter().filter(|x| x.sure > 0.55 && x.t < 1.5 && !beast::is_beast(x.id)) {
                if n.met.iter().any(|m| m.0 == x.id && now - m.1 < 3.0 * HOUR) || f.met.contains(&x.id) {
                    continue;
                }
                let tie = q.tie(x.id);
                let known = tie.is_some_and(|t| t.known > 0.12 || t.kin != Kin::None);
                // (somebody whom they have been meaning to speak to)
                let step = a.mind.wants.open().into_iter().find_map(|m| m.at().map(|k| &m.steps[k]).filter(|k| k.who == x.id && matches!(k.stand, super::aims::Stand::Todo)).map(|k| k.text.clone()));
                if !known && step.is_none() && x.id != PLAYER {
                    continue;
                }
                f.met.push(x.id);
                let n = short(s, id, x.id);
                let much = tie.map_or(0.0, |t| t.like.abs().max(t.love).max(t.fear));
                v.push(match step {
                    Some(t) => Stroke::saw(format!("You see {n}. You had meant to: {}", t.trim_end_matches('.')), x.id, 0.4, 0.75),
                    None => Stroke::saw(format!("You see {n}."), x.id, 0.08 + 0.15 * much, 0.08 + 0.35 * (much - 0.4).max(0.0)),
                });
            }
        }
        // ---- what they lack, when it has come to that
        let made = q.made();
        let mut low = 0u16;
        for (i, (k, a, b)) in NEEDS.iter().enumerate() {
            if made && matches!(*k, "food" | "water" | "sleep" | "relief" | "wash") {
                continue;
            }
            let x = q.need.get(k);
            let was = n.low >> i & 1;
            // (it has to get better before it can get worse again)
            let is = x < 0.22 || was == 1 && x < 0.4;
            low |= (is as u16) << i;
            if is && was == 0 {
                let t = if x < 0.1 { b } else { a };
                if !t.is_empty() {
                    v.push(Stroke::saw(*t, 0, 0.15, if x < 0.1 { 0.35 } else { 0.18 }));
                }
            }
        }
        if let Some(d) = q.droid.as_ref() {
            let was = n.low >> 10 & 1;
            let is = d.charge < 0.22 || was == 1 && d.charge < 0.4;
            low |= (is as u16) << 10;
            if is && was == 0 {
                v.push(Stroke::saw("Your cell is running down: before long you will stop where you stand.", 0, 0.3, 0.6));
            }
        }
        let hurt = (q.body.plight() * 6.0).clamp(0.0, 7.0) as u16;
        let was = n.low >> 12;
        if hurt > was {
            let d = q.body.describe();
            v.push(Stroke::saw(format!("You are hurt{}.", if d.is_empty() { String::new() } else { format!(": {}", d.join(", ")) }), 0, 0.6, 0.8).kept(Sort::Lived, 0.4));
        }
        low |= if hurt > was { hurt } else if hurt + 1 < was { hurt } else { was } << 12;
        f.low = low;
        (v, f)
    }
    fn it_reaches(&mut self, id: Id, v: Vec<Stroke>, f: Fresh) {
        let now = self.soc.clock.t;
        let place = self.lot_of(id);
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        a.mind.mark.note = f.note;
        if let Some(d) = f.deeds {
            a.mind.mark.deeds = d;
        }
        (a.now.errand, a.now.react, a.now.low) = (f.errand, f.react, f.low);
        a.now.met.retain(|m| now - m.1 < 3.0 * HOUR);
        a.now.met.extend(f.met.into_iter().map(|i| (i, now)));
        for x in v {
            if let Some((sort, w, from)) = x.keep {
                a.past.keep(Episode::new(now, sort, &x.text, w, if x.who != 0 { vec![x.who] } else { vec![] }).at(place).by(from));
            }
            a.stir(x.stir, &x.text);
            a.beat(now, x.kind, x.text, x.who, x.weight);
        }
    }
    /// The house somebody is in, if they are in one.
    pub(super) fn lot_of(&self, id: Id) -> Option<(u16, u16)> {
        let at = self.get(id).map_or(self.soc.whereabouts(id), |a| a.pos.into());
        self.soc.land.lot_at(at[0].floor() as i32, at[2].floor() as i32)
    }
    /// What they have written down themselves has not happened to them: it is taken in without a word.
    pub(super) fn read_journal(&mut self, id: Id) {
        let place = self.lot_of(id);
        let Some(from) = self.brain.agents.get(id).map(|a| a.mind.mark.note) else { return };
        let v: Vec<Note> = self.soc.p(id).journal.iter().filter(|x| x.when > from).cloned().collect();
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        for x in v {
            a.mind.mark.note = a.mind.mark.note.max(x.when);
            if !(twice_told(&x.text) || x.text.starts_with(CAME) && a.now.post.iter().any(|t| (t - x.when).abs() < 0.05)) {
                a.past.keep(Episode::new(x.when, Sort::Lived, x.text, x.weight, x.who).at(place));
            }
        }
    }

    // ------------------------------------------------------------- their place in the world

    /// How they stand just now, to be held against how they stand later.
    fn mark_of(&self, id: Id) -> Mark {
        let s = &self.soc;
        let q = s.p(id);
        let lot = |p: Option<Post>| p.map(|p| (p.town, p.lot));
        Mark {
            t: s.clock.t, note: q.journal.last().map_or(s.clock.t, |x| x.when), deeds: q.memory.iter().map(deed_key).collect(), words: q.words.last().map_or(0.0, |w| w.when), role: q.role.title().into(), post: lot(q.post), home: lot(q.home), town: q.town,
            partner: q.partner, children: q.children.len(), coins: q.coins, owner: q.droid.as_ref().map_or(0, |d| d.owner), alive: q.alive(), parts: q.droid.as_ref().map_or(0, |d| d.lacks().count() as u8),
        }
    }
    pub(super) fn take_mark(&mut self, id: Id) {
        let m = self.mark_of(id);
        if let Some(a) = self.brain.agents.get_mut(id) {
            a.mind.mark = m;
        }
    }
    /// What has changed about their life since the last time: work, home, kin, money, papers. To them, and to what they remember; `aloud`, if it has
    /// only now happened.
    fn place_in_the_world(&mut self, id: Id, aloud: bool) -> Vec<String> {
        let new = self.mark_of(id);
        let Some(old) = self.brain.agents.get(id).map(|a| a.mind.mark.clone()) else { return vec![] };
        let s = &self.soc;
        let house = |l: Option<(u16, u16)>| l.and_then(|l| s.lots.get(&l)).map(|f| f.name.clone()).filter(|n| !n.is_empty());
        let mut v: Vec<(String, f32, Vec<Id>)> = vec![];
        if old.role != new.role || old.post != new.post {
            v.push(match (new.post, house(new.post)) {
                (Some(_), Some(n)) => (format!("You work at {n} now, as {}.", crate::civ::phrase::an(&new.role)), 0.6, vec![]),
                (None, _) if old.post.is_some() => (format!("You have lost your place at {}.", house(old.post).unwrap_or_else(|| "work".into())), 0.7, vec![]),
                _ => (format!("You are {} now.", if new.role.is_empty() { "nobody in particular".into() } else { crate::civ::phrase::an(&new.role) }), 0.5, vec![]),
            });
        }
        if old.town != new.town {
            v.push((format!("You live in {} now.", s.land.history.places[new.town as usize].name), 0.8, vec![]));
        } else if old.home != new.home {
            v.push(match house(new.home) { Some(n) => (format!("Your home is {n} now."), 0.6, vec![]), None if new.home.is_none() => ("You have no roof of your own any more.".into(), 0.8, vec![]), None => ("You have moved house.".into(), 0.5, vec![]) });
        }
        if old.partner != new.partner {
            v.push(if new.partner != 0 { (format!("You are married to {}.", s.p(new.partner).name()), 0.9, vec![new.partner]) } else { (format!("You and {} are no longer together.", s.name(old.partner)), 0.9, vec![old.partner]) });
        }
        if new.children > old.children {
            for c in &s.p(id).children[old.children..] {
                v.push((format!("You have a child: {}.", s.p(*c).given), 1.0, vec![*c]));
            }
        }
        if old.owner != new.owner && s.p(id).made() {
            v.push(match new.owner { 0 => ("Nobody has papers for you any more. You belong to yourself.".into(), 1.0, vec![]), PLAYER => ("The traveller has the papers for you now.".into(), 0.9, vec![PLAYER]), o => (format!("{} has the papers for you now.", s.p(o).name()), 0.9, vec![o]) });
        }
        if new.parts > old.parts {
            v.push(("Part of you is not there any more.".into(), 0.8, vec![]));
        } else if new.parts < old.parts {
            v.push(("What was missing of you has been put on again.".into(), 0.6, vec![]));
        }
        let d = new.coins - old.coins;
        if d.abs() > 12.0 + old.coins * 0.25 {
            v.push((format!("You have {:.0} coins {} than you had: {:.0}.", d.abs(), if d > 0.0 { "more" } else { "fewer" }, new.coins), 0.25, vec![]));
        }
        let now = s.clock.t;
        let Some(a) = self.brain.agents.get_mut(id) else { return vec![] };
        // (money comes and goes in small change: what is held against it is what they last took note of)
        let coins = if d.abs() > 12.0 + old.coins * 0.25 { new.coins } else { old.coins };
        let (note, deeds) = (a.mind.mark.note, std::mem::take(&mut a.mind.mark.deeds));
        a.mind.mark = Mark { note, deeds, coins, ..new };
        for (t, w, who) in &v {
            a.past.keep(Episode::new(now, Sort::Lived, t.clone(), *w, who.clone()));
            if aloud {
                a.stir(*w, t);
                a.beat(now, Kind::Saw, t.clone(), who.first().copied().unwrap_or(0), *w);
            }
        }
        v.into_iter().map(|x| x.0).collect()
    }
    /// What there is to be seen to once in a while: what has been promised, and is due; and a day that is over.
    fn day_by_day(&mut self, id: Id) {
        let now = self.soc.clock.t;
        let Some(a) = self.brain.agents.get(id) else { return };
        let mut v = vec![];
        for p in a.mind.wants.owed().filter(|p| p.due > 0.0 && now > p.due) {
            v.push((p.id, p.line(&self.soc, id, now), if p.by == id { p.to } else { p.by }, p.by == id));
        }
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        for (k, line, who, mine) in v {
            if let Some(p) = a.mind.wants.promises.iter_mut().find(|p| p.id == k) {
                p.due = 0.0;
            }
            let t = format!("The hour is past for this: {}.", line.trim_end_matches(", and that is past"));
            a.stir(if mine { 0.7 } else { 0.6 }, &t);
            a.beat(now, Kind::Saw, t, who, 0.5);
        }
        if (now / DAY).floor() as i64 != (a.mind.t / DAY).floor() as i64 && a.mind.t > 0.0 {
            a.mind.wants.midnight(now);
        }
        a.mind.t = now;
    }

    /// What they had set going with others, and has come back: a notice that somebody has taken, or answered, or that nobody wanted.
    pub(super) fn what_was_set_going(&mut self) {
        let v = std::mem::take(&mut self.soc.settled);
        let post = std::mem::take(&mut self.soc.post_in);
        // (whoever has been sold over it goes along with whoever has bought them, whether anybody thinks of it or not)
        for x in v.iter().filter(|x| x.whom != 0 && x.done) {
            self.goes_with_its_papers(x.whom, x.pay);
        }
        if self.brain.agents.is_empty() {
            return;
        }
        for (t, by, to, text) in post {
            self.the_post_has_come(t, by, to, &text);
        }
        let now = self.soc.clock.t;
        for x in v {
            for id in [x.by, x.taker] {
                if !self.brain.agents.on(id) {
                    continue;
                }
                let s = &self.soc;
                let mine = id == x.by;
                let n = short(s, id, if mine { x.taker } else { x.by });
                let paid = if x.pay > 0.0 { format!(" {:.0} coins changed hands.", x.pay) } else { String::new() };
                let t = match (x.done, mine) {
                    (true, true) => format!("{} has done what you had asked for on the notice: {}.{paid}", cap(&n), x.what),
                    (true, false) => format!("You have done what {n} had asked for: {}.{paid}", x.what),
                    (false, true) => format!("Nothing has come of your notice: {}. It has come down.", x.what),
                    (false, false) => format!("The notice you had taken has come down: {}.", x.what),
                };
                let Some(a) = self.brain.agents.get_mut(id) else { continue };
                a.mind.wants.threads.retain(|t| t.out != super::aims::Out::Notice(x.id));
                a.past.keep(Episode::new(now, Sort::Lived, t.clone(), 0.45, if x.taker != 0 { vec![if mine { x.taker } else { x.by }] } else { vec![] }));
                a.stir(0.6, &t);
                a.beat(now, Kind::Saw, t, if mine { x.taker } else { x.by }, 0.5);
            }
        }
        // ---- and whoever has said that they will
        for id in self.brain.agents.heeding() {
            let Some(a) = self.brain.agents.get(id) else { continue };
            let mut v = vec![];
            for (k, t) in a.mind.wants.threads.iter().enumerate() {
                let super::aims::Out::Notice(n) = t.out else { continue };
                match self.soc.notice(n) {
                    Some(n) if n.taker != t.taker => v.push((k, n.taker, if n.taker != 0 { format!("{} has taken on what you asked for: {}.", cap(&short(&self.soc, id, n.taker)), t.what) } else { format!("Whoever had taken on what you asked for has given it up: {}.", t.what) }, 0.35)),
                    Some(n) if n.taker == 0 && now - t.since.max(t.seen) > 1.6 * DAY => v.push((k, 0, format!("Nobody has answered your notice yet: {}. It has been up for {:.0} days.", t.what, (now - t.since) / DAY), 0.55)),
                    _ => {}
                }
            }
            let Some(a) = self.brain.agents.get_mut(id) else { continue };
            for (k, taker, t, stir) in v {
                (a.mind.wants.threads[k].taker, a.mind.wants.threads[k].seen) = (taker, now);
                a.stir(stir, &t);
                a.beat(now, Kind::Saw, t, taker, 0.4);
            }
        }
    }

    /// A letter has come. If it is for one of them, they read it, all of it; if it is from one of them, whoever has it may sit down and answer it.
    fn the_post_has_come(&mut self, t: f64, by: Id, to: Id, text: &str) {
        let now = self.soc.clock.t;
        let text = super::super::wire::one_line(text, 900);
        if self.brain.agents.heeding().contains(&to) {
            let n = short(&self.soc, to, by);
            let (l, place) = (self.line(now, by, to, &text, self.soc.whereabouts(to), Via::Paper), self.lot_of(to));
            if let Some(a) = self.brain.agents.get_mut(to) {
                a.log(l);
                a.now.post.push(t);
                if a.now.post.len() > 8 {
                    a.now.post.remove(0);
                }
                let line = format!("A letter has come for you from {n}: \"{text}\"");
                a.past.keep(Episode::new(now, Sort::Said, line.clone(), 0.5, if by != 0 { vec![by] } else { vec![] }).at(place));
                a.stir(0.7, &format!("You have had a letter from {n}."));
                a.beat(now, Kind::Heard, line, by, 0.55);
                // (and if it is what they have been waiting for, they wait for it no longer)
                a.mind.wants.threads.retain(|t| t.out != super::aims::Out::Letter(by));
            }
        }
        if self.brain.agents.on(by) && !self.brain.agents.on(to) && to > PLAYER && self.soc.p(to).alive() && self.soc.p(to).age(&self.soc.clock) >= 8.0 {
            if let Some(a) = self.brain.agents.get_mut(by).filter(|a| a.now.mail.len() < 6) {
                a.now.mail.push((to, text));
            }
        }
    }

    /// They have died. It is written down, and that is the end of it.
    fn it_is_over(&mut self, id: Id) {
        let (now, cause) = (self.soc.clock.t, self.soc.p(id).cause.clone());
        let how = if self.soc.p(id).made() { "stopped for good".to_string() } else if cause.is_empty() { "died".into() } else { format!("died of {cause}") };
        let l = self.line(now, id, 0, &format!("({} {how}.)", self.soc.p(id).given), self.soc.whereabouts(id), Via::Deed);
        self.brain.forget_asking(id);
        let Some(a) = self.brain.agents.get_mut(id).filter(|a| a.mind.ended.is_none()) else { return };
        a.log(l);
        a.mind.ended = Some((now, how));
        a.now.asked = None;
        a.now.talk = None;
        // (what they had still wanted stands where it stood: for whoever reads it, and for them, if they should ever come back)
        a.now.run = None;
    }
    /// Somebody who was dead is not dead any more, by whatever hand: then neither is their mind.
    pub(super) fn or_is_it(&mut self) {
        let v: Vec<Id> = self.brain.agents.all.values().filter(|a| a.mind.ended.is_some() && self.soc.p(a.id).alive()).map(|a| a.id).collect();
        for id in v {
            let now = self.soc.clock.t;
            if let Some(a) = self.brain.agents.get_mut(id) {
                a.mind.ended = None;
                let t = "You were dead. You are not any more, and nobody can tell you why.";
                a.past.keep(Episode::new(now, Sort::Lived, t, 1.0, vec![]));
                a.stir(1.5, t);
                a.beat(now, Kind::Saw, t, 0, 1.0);
            }
        }
    }

    // ------------------------------------------------------------- where they come from

    /// The first time: everything the world knows of the life they have had, laid down as what they remember of it; and what they have
    /// hoped for, as the first thing that they want.
    pub(super) fn first_light(&mut self, id: Id) {
        let (v, story, dream) = self.life_so_far(id);
        let now = self.soc.clock.t;
        self.take_mark(id);
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        for e in v {
            a.past.keep(e);
        }
        a.mind.t = now;
        a.mind.day = (now / DAY).floor() as i64 - if (now / HOUR) % 24.0 < 5.0 { 1 } else { 0 };
        if a.mind.story.is_empty() {
            a.mind.story = story;
        }
        if !dream.is_empty() && a.mind.wants.aims.is_empty() {
            a.mind.wants.want(&dream, "you have always hoped for it", 0.45, super::aims::Whence::Hope, now);
        }
        a.now.wake = Some(String::new());
        a.stir(1.0, "");
    }
    fn life_so_far(&self, id: Id) -> (Vec<Episode>, String, String) {
        let s = &self.soc;
        let (q, now) = (s.p(id), s.clock.t);
        let mut v: Vec<Episode> = vec![];
        let h = &s.land.history;
        let town = h.places[q.town as usize].name.clone();
        let mut old = |t: f64, w: f32, who: Vec<Id>, text: String| v.push(Episode::new(t.min(now - 1.0), Sort::Story, text, w, who));
        // ---- those who were made have been put together, and it stands in their papers how
        if let Some(d) = q.droid.as_ref() {
            for (t, l) in s.parts_history(id).into_iter().rev().take(14) {
                old(t, 0.55, vec![], format!("{}.", to_them(&l, &q.given).trim_end_matches('.')));
            }
            if d.owner != 0 && d.owner != id {
                let o = if d.owner == PLAYER { "The traveller".to_string() } else { s.p(d.owner).name() };
                old(now - 2.0, 0.7, vec![d.owner], format!("{o} has the papers for you."));
            }
        } else {
            let of: Vec<Id> = [q.mother, q.father].into_iter().filter(|i| *i > PLAYER && (*i as usize) < s.people.len()).collect();
            let kin = of.iter().map(|i| s.p(*i).name()).collect::<Vec<_>>().join(" and ");
            old(q.born, 0.6, of, if kin.is_empty() { format!("You were born in {town}, as far as anybody ever told you.") } else { format!("You were born in {town}, to {kin}.") });
            for c in &q.children {
                let k = s.p(*c);
                old(k.born, 0.8, vec![*c], format!("{} was born, your {}.", k.given, if k.male { "son" } else { "daughter" }));
            }
        }
        for t in q.ties.iter().filter(|t| t.who > PLAYER && t.kin != Kin::None) {
            let o = s.p(t.who);
            let kin = prompt::kin(t.kin);
            if let Some(d) = o.died.filter(|_| !matches!(t.kin, Kin::Colleague)) {
                old(d, 0.8, vec![t.who], format!("Your {kin} {} died{}.", o.given, if o.cause.is_empty() { String::new() } else { format!(" of {}", o.cause) }));
            } else if o.role == Role::Stock && q.role != Role::Stock {
                old(now - 3.0 * DAY, 0.9, vec![t.who], format!("The machines came, and took your {kin} {}.", o.given));
            } else if matches!(t.kin, Kin::Spouse | Kin::Ex | Kin::Rival | Kin::Friend | Kin::Sweetheart | Kin::Boss) {
                let f = prompt::feeling(t);
                old(now - 5.0 * DAY, 0.4 + 0.3 * t.like.abs(), vec![t.who], format!("{} is your {kin}{}.", o.name(), if f.contains("neither") { String::new() } else { format!(": {f}") }));
            }
        }
        if let Some(f) = q.post.and_then(|p| s.lots.get(&(p.town, p.lot))) {
            old(now - 4.0 * DAY, 0.45, vec![], format!("You {} {}, as {}.", if f.owner == id { "own and run" } else { "work at" }, f.name, crate::civ::phrase::an(q.role.title())));
        }
        // ---- what they have been told of the place: as children, if they have been any
        let r = crate::rng::hash(s.seed, &[id as i64, 0x7E11]);
        let l = &h.lore;
        let mut told: Vec<&str> = l.founding(q.town).into_iter().collect();
        told.extend(l.legends_of(q.town));
        for k in 0..told.len().min(2) {
            let of = told[(r as usize).wrapping_add(k * 5) % told.len()];
            if q.made() {
                old(q.born + HOUR, 0.25, vec![], format!("Somebody has told you of {town}: {of}"));
            } else {
                old(q.born + 7.0 * s.clock.year_days() as f64 * DAY, 0.25, vec![], format!("As a child you were told of {town}: {of}"));
            }
        }
        // ---- what they have been through, and have written down, and what has passed between them and the traveller
        for m in &q.memory {
            let t = told_to(s, m, id);
            let who: Vec<Id> = [m.by, m.to].into_iter().filter(|i| *i != 0 && *i != id).collect();
            let w = (m.feel.abs() * 0.8 + m.act.weigh().1 * 0.3).clamp(0.1, 1.0);
            v.push(Episode::new(m.when, if m.from != 0 { Sort::Told } else { Sort::Lived }, format!("{}{}.", cap(&t), if m.from != 0 { format!(" ({} told you)", s.p(m.from).given) } else { String::new() }), w, who).by(m.from));
        }
        for x in &q.journal {
            v.push(Episode::new(x.when, Sort::Lived, x.text.clone(), x.weight, x.who.clone()));
        }
        for w in q.words.iter().rev().filter(|w| matches!(w.by, Voice::You | Voice::Them)).take(24) {
            v.push(Episode::new(w.when, Sort::Said, if w.by == Voice::You { format!("The traveller said to you: \"{}\"", w.text) } else { format!("You said to the traveller: \"{}\"", w.text) }, 0.3, vec![PLAYER]));
        }
        // ---- and all of it in a few sentences, until they find their own
        let mut o = format!("I am {}, {} in {town}.", q.name(), if q.role == Role::None { "without work".into() } else { crate::civ::phrase::an(q.role.title()) });
        if !q.tags.is_empty() {
            o += &format!(" People call me {}.", crate::life::folk::traits(&q.tags));
        }
        if q.partner != 0 {
            o += &format!(" I am married to {}.", s.p(q.partner).given);
        }
        let dream = if q.dream.is_empty() { String::new() } else { cap(q.dream.trim().trim_start_matches("to ")) };
        if !dream.is_empty() {
            o += &format!(" I have always hoped {}.", q.dream);
        }
        (v, o, dream)
    }

    /// They have had no model for a while, and have one again. What has happened meanwhile is theirs to remember, and they are told of it in short.
    pub(super) fn come_back_to(&mut self, id: Id) {
        let now = self.soc.clock.t;
        let Some(old) = self.brain.agents.get(id).map(|a| a.mind.mark.clone()) else { return };
        let (v, f) = self.strokes(id, true);
        let words: Vec<Said> = self.soc.p(id).words.iter().filter(|w| w.when > old.t && matches!(w.by, Voice::You | Voice::Them)).cloned().collect();
        let place = self.lot_of(id);
        let mut told: Vec<(f32, String)> = v.iter().filter(|x| x.keep.is_some()).map(|x| (x.weight, x.text.trim_end_matches('.').to_string())).collect();
        if let Some(a) = self.brain.agents.get_mut(id) {
            for x in &v {
                if let Some((sort, w, from)) = x.keep {
                    a.past.keep(Episode::new(now, sort, &x.text, w, if x.who != 0 { vec![x.who] } else { vec![] }).at(place).by(from));
                }
            }
            for w in &words {
                a.past.keep(Episode::new(w.when, Sort::Said, if w.by == Voice::You { format!("The traveller said to you: \"{}\"", w.text) } else { format!("You said to the traveller: \"{}\"", w.text) }, 0.3, vec![PLAYER]));
            }
            a.mind.mark.note = f.note;
            if let Some(d) = f.deeds {
                a.mind.mark.deeds = d;
            }
        }
        told.extend(self.place_in_the_world(id, false).into_iter().map(|t| (0.8, t.trim_end_matches('.').to_string())));
        told.sort_by(|a, b| b.0.total_cmp(&a.0));
        told.truncate(9);
        let days = (now - old.t) / DAY;
        let gone = if days < 0.06 { "a little while".to_string() } else if days < 0.8 { format!("{:.0} hours", days * 24.0) } else if days < 1.5 { "a day".into() } else { format!("{days:.0} days") };
        let mut t = format!("For {gone} you went about your life without a thought to spare.");
        if words.iter().any(|w| w.by == Voice::You) {
            t += " The traveller spoke with you.";
        }
        if !told.is_empty() {
            t += &format!(" What happened: {}.", told.into_iter().map(|x| x.1).collect::<Vec<_>>().join("; "));
        }
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        a.mind.wants.midnight(now);
        a.mind.t = now;
        a.beat(now, Kind::Time, t.clone(), 0, 0.5);
        a.past.keep(Episode::new(now, Sort::Day, t.clone(), 0.35, vec![]));
        a.now.wake = Some(t);
        a.stir(1.0, "");
    }
}

/// Something out of somebody's memory, as it is said to them.
pub fn told_to(s: &Society, m: &Memory, id: Id) -> String {
    let n = s.p(id).name();
    s.told(m, id, ["you", "you"]).replace(&n, "you").replace("you was ", "you were ").replace("you has ", "you have ")
}
/// A line out of somebody's papers, said to them.
fn to_them(l: &str, name: &str) -> String {
    l.replace(name, "you").replace("Its ", "Your ").replace("His ", "Your ").replace("Her ", "Your ").replace(" itself", " yourself").replace(" himself", " yourself").replace(" herself", " yourself")
}
pub fn cap(t: &str) -> String {
    crate::life::talk::cap(t)
}
