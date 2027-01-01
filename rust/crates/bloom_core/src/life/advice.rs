//! A word in the ear of whoever has to decide.
//!
//! What a council builds, whether a people one has found is called upon or fallen upon, whether an explorer goes on or turns
//! back, what somebody does who has been shamed: all of it is weighed by networks, and they know their business. But when
//! somebody is listening (`llm/counsel.rs`: a language model), the question is put to them first, with everything that speaks for each
//! way out of it, and what they say comes back as weights. The weights are clamped, laid on the scale with the rest
//! (`MOST`), and the scale decides. Nobody waits long: a council sleeps on it for an hour at most, and an explorer has the night. If
//! no answer comes, or there is nobody to ask, it is decided as it would have been.
//!
//! What was asked, what was said, how far that moved the scale and what came of it is kept for a while (`Verdict`), and stands on F7.

use super::mind::Goal;
use super::person::{Id, *};
use super::society::Society;
use crate::time::HOUR;
use std::collections::VecDeque;

/// What is to be decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Matter {
    /// which of the things it could do with a place builds next
    Build(u16),
    /// what a place does about what has been found, and about whom
    Venture(u16),
    /// go on or turn back: which party
    Road(u32),
    /// what somebody does who has been insulted, or is ashamed
    Slight(Id),
    /// what a village is to be called that is not there yet: by who leads them
    Name(Id),
}

/// One way out of it: what it is called here, how it reads, and how it stands on the scale without any advice.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub key: i64,
    pub text: String,
    pub own: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub matter: Matter,
    /// who is asked: whose head it goes on in
    pub who: Id,
    /// in a few words, for the list on F7
    pub about: String,
    /// everything they know that bears on it
    pub facts: Vec<String>,
    pub ways: Vec<Way>,
    pub asked: f64,
    pub until: f64,
    /// it has gone out
    pub sent: bool,
}

/// What came back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Advice {
    /// for which way, and how strongly: -1 on no account .. 1 by all means
    pub lean: Vec<(i64, f32)>,
    /// in their own words
    pub said: String,
    /// a name, where one was asked for
    pub name: String,
}

/// How it came out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Verdict {
    pub t: f64,
    pub about: String,
    pub who: Id,
    pub said: String,
    /// each way, how it stood, and how far it was moved
    pub ways: Vec<(String, f32, f32)>,
    /// and what was done in the end, once it has been
    pub done: String,
}

/// How far a word in the ear can move the scale. A council's wants run from 0 to 1.6, a venture from 0 to 1.
pub const MOST: f32 = 0.35;
/// So many questions may be out at once.
const OUT: usize = 5;

/// Everything about being advised, for a whole world.
#[derive(Default)]
pub struct Ear {
    /// somebody is listening
    pub open: bool,
    pub asked: Vec<Question>,
    given: Vec<(Matter, Advice, f64)>,
    pub verdicts: VecDeque<Verdict>,
    /// how many more may be asked just now, and when that was last looked at
    left: f32,
    t: f64,
    /// how somebody is bent for a while: until when, and toward what
    pub bent: rustc_hash::FxHashMap<Id, (f64, Vec<(Goal, f32)>)>,
}

impl Ear {
    /// Has somebody said something to this that has not been heard yet?
    pub fn answered(&self, m: Matter) -> bool {
        self.given.iter().any(|g| g.0 == m)
    }
}

impl Society {
    /// Near enough to the player, or enough their affair, for it to be worth anybody's breath?
    pub fn worth_asking(&self, town: u16) -> bool {
        let me = self.p(PLAYER);
        let q = &self.land.history.places[town as usize];
        me.town == town || (q.x as f32 - me.at[0]).hypot(q.z as f32 - me.at[2]) < 4200.0
    }

    /// Put a question, if there is anybody to put it to. `None`: decide now, as always. `Some(None)`: wait, it has gone out.
    /// `Some(Some(advice))`: this is what they said; it is only said once.
    pub fn advised(&mut self, m: Matter, hours: f32, q: impl FnOnce(&Society) -> Option<Question>) -> Option<Option<Advice>> {
        if let Some(i) = self.ear.given.iter().position(|g| g.0 == m) {
            return Some(Some(self.ear.given.swap_remove(i).1));
        }
        if self.ear.asked.iter().any(|q| q.matter == m) {
            return Some(None);
        }
        // (hours that are only being got through are not waited for)
        if !self.ear.open || self.brisk {
            return None;
        }
        let now = self.clock.t;
        self.ear.left = (self.ear.left + ((now - self.ear.t) / 14.0) as f32).min(6.0);
        self.ear.t = now;
        if self.ear.left < 1.0 || self.ear.asked.len() >= OUT {
            return None;
        }
        let mut q = q(self)?;
        self.ear.left -= 1.0;
        (q.asked, q.until, q.sent) = (now, now + hours as f64 * HOUR, false);
        self.ear.asked.push(q);
        Some(None)
    }

    /// Somebody has answered. Whoever was waiting goes on from there.
    pub fn advise(&mut self, m: Matter, a: Advice) {
        let Some(i) = self.ear.asked.iter().position(|q| q.matter == m) else { return };
        let q = self.ear.asked.remove(i);
        let ways = q.ways.iter().map(|w| (w.text.clone(), w.own, a.toward(w.key))).collect();
        if !a.said.is_empty() || !a.lean.is_empty() || !a.name.is_empty() {
            self.ear.verdicts.push_front(Verdict { t: self.clock.t, about: q.about.clone(), who: q.who, said: a.said.clone(), ways, done: String::new() });
            self.ear.verdicts.truncate(24);
        }
        self.go_on(m, a);
    }
    /// Nobody has answered in time. Then without.
    pub(super) fn wait_no_longer(&mut self) {
        let now = self.clock.t;
        let (late, brisk) = (self.ear.asked.iter().filter(|q| now > q.until || !self.ear.open).map(|q| q.matter).collect::<Vec<_>>(), self.brisk);
        let late = if brisk { self.ear.asked.iter().map(|q| q.matter).collect() } else { late };
        for m in late {
            self.ear.asked.retain(|q| q.matter != m);
            self.go_on(m, Advice::default());
        }
        self.ear.given.retain(|g| now - g.2 < 20.0 * HOUR);
        self.ear.bent.retain(|_, b| b.0 > now);
    }
    fn go_on(&mut self, m: Matter, a: Advice) {
        let now = self.clock.t;
        match m {
            Matter::Build(ti) => {
                self.ear.given.push((m, a, now));
                self.sit_again(ti);
            }
            Matter::Venture(ti) => {
                self.ear.given.push((m, a, now));
                self.ventures(ti as usize);
            }
            Matter::Road(_) => self.ear.given.push((m, a, now)),
            Matter::Name(who) => self.christen(who, &a.name, &a.said),
            Matter::Slight(who) => self.after_a_slight(who, &a),
        }
    }
    /// What was done in the end, for the list.
    pub(super) fn verdict(&mut self, about: &str, done: impl Into<String>) {
        if let Some(v) = self.ear.verdicts.iter_mut().find(|v| v.about == about && v.done.is_empty()) {
            v.done = done.into();
        }
    }

    // ------------------------------------------------------------- pride

    /// Somebody has been insulted, or something has come out that they are ashamed of. They think about it, if anybody will
    /// think with them; if not, their feelings do it for them, as ever.
    pub fn slighted(&mut self, who: Id, by: Id, what: &str) {
        let q = self.p(who);
        if who <= PLAYER || !q.alive() || q.role == Role::Stock || !self.worth_asking(q.town) || self.ear.bent.contains_key(&who) {
            return;
        }
        let what = what.to_string();
        self.advised(Matter::Slight(who), 0.8, |s| {
            let q = s.p(who);
            let grown = q.adult(&s.clock);
            let them = if by == PLAYER { "the traveller".to_string() } else if by > PLAYER { s.name(by) } else { "whoever it was".into() };
            let ph = q.nature();
            let t = &ph.temper;
            let m = &q.mood;
            let mut ways = vec![
                Way { key: GOING, text: "hold their head up, and go on as before".into(), own: 0.3 + 0.2 * t.self_control },
                Way { key: Goal::Solitude as i64, text: "go somewhere where nobody can see them".into(), own: 0.4 * m.shame + 0.2 * t.neuro },
                Way { key: Goal::Visit as i64, text: "go and tell a friend about it".into(), own: 0.2 + 0.2 * t.extra },
                Way { key: Goal::Stroll as i64, text: "walk until it wears off".into(), own: 0.2 },
                Way { key: Goal::Work as i64, text: "work, and not look up".into(), own: 0.2 + 0.2 * t.consc },
                Way { key: Goal::Worship as i64, text: "pray about it".into(), own: 0.1 + 0.3 * q.has_tag("devout") as u8 as f32 },
            ];
            if grown {
                ways.push(Way { key: Goal::Drinkup as i64, text: "drink it down".into(), own: 0.15 + 0.1 * t.extra });
                ways.push(Way { key: WRITING, text: if by > 0 { format!("write to {them}") } else { "write it down, and leave it on somebody's door".into() }, own: 0.1 });
            }
            if by > PLAYER && s.p(by).alive() {
                ways.push(Way { key: FACING, text: format!("go to {them} and have it out"), own: 0.15 + 0.25 * m.anger + 0.15 * t.aggro });
            }
            Some(Question { matter: Matter::Slight(who), who, about: format!("{}, who {what}", q.given), facts: vec![format!("{} {what}.", q.name()), format!("It was {them}."), format!("Shame {:.1}, anger {:.1}, sadness {:.1}, of 1.", m.shame, m.anger, m.sadness)], ways, asked: 0.0, until: 0.0, sent: false })
        });
    }
    /// What comes of thinking about it: a leaning toward some things for the rest of the day.
    fn after_a_slight(&mut self, who: Id, a: &Advice) {
        if a.lean.is_empty() || !self.p(who).alive() {
            return;
        }
        let now = self.clock.t;
        let all: Vec<(Goal, f32)> = Goal::ALL.iter().filter_map(|g| { let v = a.toward(*g as i64); (v.abs() > 0.01).then_some((*g, v * 1.4)) }).collect();
        self.ear.bent.insert(who, (now + 9.0 * HOUR, all));
        if !a.said.is_empty() {
            self.p_mut(who).note(now, a.said.clone(), 0.45, vec![]);
        }
        let by = self.p(who).memory.iter().rev().find(|m| m.to == who && m.by > 0 && m.act.weigh().0 < 0.0 && now - m.when < 6.0 * HOUR).map_or(0, |m| m.by);
        let best = a.lean.iter().filter(|l| l.1 > 0.25).max_by(|x, y| x.1.total_cmp(&y.1)).map(|l| l.0);
        let done = match best {
            Some(WRITING) if self.p(who).adult(&self.clock) => {
                self.write_about_it(who, by);
                "wrote it down".to_string()
            }
            Some(FACING) if by > PLAYER => {
                let step = Intent { goal: Goal::Visit, lot: None, who: by, hour: -1.0, why: "there is something to be said to their face".into(), task: 0, at: None, from: 0.0 };
                self.p_mut(who).plan.insert(0, step);
                format!("is going to see {}", self.p(by).given)
            }
            Some(GOING) => {
                // it helps to have decided
                let m = &mut self.p_mut(who).mood;
                m.shame *= 0.7;
                m.anger *= 0.8;
                "went on as before".into()
            }
            Some(k) if (0..Goal::ALL.len() as i64).contains(&k) => format!("would sooner {}", Goal::ALL[k as usize].text()),
            _ => String::new(),
        };
        let about = self.ear.verdicts.iter().find(|v| v.who == who && v.done.is_empty()).map(|v| v.about.clone());
        if let Some(q) = about.filter(|_| !done.is_empty()) {
            self.verdict(&q, done);
        }
    }
    /// How much somebody leans toward something just now, over and above what they would.
    pub fn bend(&self, who: Id, g: Goal) -> f32 {
        self.ear.bent.get(&who).filter(|b| b.0 > self.clock.t).and_then(|b| b.1.iter().find(|x| x.0 == g)).map_or(0.0, |x| x.1)
    }
}

/// Things one can do about a slight that are not anything one does for an hour.
const GOING: i64 = 1000;
const WRITING: i64 = 1001;
const FACING: i64 = 1002;

impl Advice {
    /// How far this moves the scale for one way: never further than `MOST`.
    pub fn toward(&self, key: i64) -> f32 {
        self.lean.iter().filter(|l| l.0 == key).map(|l| if l.1.is_finite() { l.1 } else { 0.0 }).sum::<f32>().clamp(-1.0, 1.0) * MOST
    }
}

/// Will that do for the name of a place? Letters, of a length one could paint on a board.
pub fn a_name(n: &str) -> Option<String> {
    let n = n.trim().trim_matches(['"', '\'', '.', ',', '*']).trim();
    let ok = (3..=22).contains(&n.chars().count()) && n.split_whitespace().count() <= 3 && n.chars().all(|c| c.is_alphabetic() || matches!(c, ' ' | '-' | '\'' | '\u{2019}')) && n.chars().next().is_some_and(|c| c.is_alphabetic());
    let bad = ["new village", "village", "settlement", "unknown", "name", "town", "hamlet", "none"];
    (ok && !bad.contains(&n.to_lowercase().as_str())).then(|| crate::civ::names::cap(n))
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;

    #[test]
    fn a_word_moves_the_scale_and_no_further() {
        let a = Advice { lean: vec![(3, 0.5), (4, 9.0), (5, -7.0), (6, f32::NAN)], ..Default::default() };
        assert_eq!((a.toward(3), a.toward(4), a.toward(5), a.toward(6), a.toward(7)), (MOST * 0.5, MOST, -MOST, 0.0, 0.0));
        for (n, ok) in [("Low Ember", true), ("\"Saint-Ys\"", true), ("the village of the people who came", false), ("X", false), ("Oak7", false), ("Village", false), ("O'Dell", true)] {
            assert_eq!(a_name(n).is_some(), ok, "{n}");
        }
    }

    #[test]
    fn nobody_waits_for_ever() {
        let mut s = world(5);
        s.brisk = false;
        let ti = s.p(PLAYER).town;
        let ask = |s: &mut Society| s.advised(Matter::Build(ti), 1.0, |s| Some(Question { matter: Matter::Build(ti), who: s.head_of(ti as usize), about: "what to build".into(), facts: vec![], ways: vec![Way { key: 1, text: "a bakery".into(), own: 0.6 }], asked: 0.0, until: 0.0, sent: false }));
        assert_eq!(ask(&mut s), None, "nobody is listening, so it is decided at once");
        s.ear.open = true;
        assert_eq!(ask(&mut s), Some(None), "it has gone out");
        assert_eq!(ask(&mut s), Some(None), "and does not go out twice");
        assert_eq!(s.ear.asked.len(), 1);
        // an hour later somebody gives up waiting
        s.clock.t += 61.0;
        s.wait_no_longer();
        assert!(s.ear.asked.is_empty() && s.ear.verdicts.is_empty());
        assert_eq!(ask(&mut s), Some(Some(Advice::default())), "and goes on without");
        // and the next time there is an answer
        assert_eq!(ask(&mut s), Some(None));
        s.advise(Matter::Build(ti), Advice { lean: vec![(1, 1.0)], said: "Bread first.".into(), ..Default::default() });
        assert!(ask(&mut s).flatten().is_some_and(|a| a.toward(1) == MOST && a.said == "Bread first."));
        assert_eq!((s.ear.verdicts[0].ways[0].1, s.ear.verdicts[0].ways[0].2), (0.6, MOST));
        // hours that are slept through ask nobody anything
        s.brisk = true;
        assert_eq!(ask(&mut s), None);
    }

    // ------------------------------------------------------------- with somebody to ask

    use crate::life::stage::Stage;
    use crate::llm::brain::tests::{said, staged, until};
    use crate::llm::wire::{tests::serve, Dial};
    use serde_json::{json, Value};

    /// The last thing that was asked, line by line: `3. a bakery (because)`.
    fn ways_of(b: &Value) -> Vec<String> {
        let t = b["messages"].as_array().and_then(|m| m.last()).and_then(|m| m["content"].as_str()).unwrap_or("").to_string();
        t.lines().filter(|l| l.chars().next().is_some_and(|c| c.is_ascii_digit()) && l.contains(". ")).map(|l| l.split_once(". ").map_or("", |x| x.1).to_string()).collect()
    }
    /// A server that is all for one way, and against the others.
    fn all_for(which: impl Fn(&[String]) -> usize + Send + Sync + 'static, why: &'static str) -> String {
        serve(move |_, b| {
            let v = ways_of(b);
            if v.is_empty() || !b["tools"].to_string().contains("\"weigh\"") {
                return said("I have nothing on my mind.", vec![]);
            }
            let k = which(&v);
            let w: Vec<String> = (0..v.len()).map(|i| format!("{}: {}", i + 1, if i == k { 1 } else { -1 })).collect();
            said("", vec![("weigh", json!({ "weights": w, "why": why }))])
        }).0
    }
    fn listening(st: &mut Stage, url: String) {
        st.soc.brisk = false;
        st.brain.set(true, true, Dial { url, ..Default::default() });
        st.ponder(0.01);
        assert!(st.soc.ear.open, "somebody is there to be asked");
    }
    /// Somewhere that wants several things, and could begin on one.
    fn a_council(st: &mut Stage) -> usize {
        let s = &st.soc;
        let ti = (0..s.towns.len()).filter(|t| s.land.towns[*t].culture < 9 && s.towns[*t].folk.len() > 40 && s.towns[*t].sites.is_empty()).find(|t| s.wants(*t).len() >= 3 && s.towns[*t].folk.iter().any(|i| s.p(*i).role == Role::Builder)).expect("a council");
        (st.soc.towns[ti].zeal, st.soc.towns[ti].treasury) = (1.2, 900.0);
        st.soc.p_mut(PLAYER).town = ti as u16;
        ti
    }

    #[test]
    fn a_council_hears_somebody_out() {
        let (mut st, _) = staged(1);
        let ti = a_council(&mut st);
        let wants = st.soc.wants(ti);
        listening(&mut st, all_for(|_| 2, "The children have nowhere to be when it rains."));
        st.soc.deliberate(ti);
        assert!(st.soc.ear.asked.len() == 1 && st.soc.ear.verdicts.is_empty(), "it goes home and sleeps on it");
        assert!(until(&mut st, |st| !st.soc.ear.verdicts.is_empty()), "an answer came");
        st.soc.deliberate(ti);
        let v = &st.soc.ear.verdicts[0];
        eprintln!("{}: \"{}\" {:?}: {}", v.about, v.said, v.ways, v.done);
        assert!(v.said.starts_with("The children") && v.ways[2].2 == MOST && v.ways[0].2 == -MOST);
        let third = wants[2].arch;
        assert!(wants[0].score - wants[2].score > 0.5 || v.done == crate::civ::arch::some(crate::civ::arch::title(third, st.soc.land.towns[ti].culture)), "{} instead of the third", v.done);
        assert!((v.ways[0].1 - wants[0].score).abs() < 0.2, "the scale as it stood is shown as well");
        assert!(!v.done.is_empty() && st.soc.ear.asked.is_empty());
    }

    #[test]
    fn a_council_does_without() {
        let (mut st, _) = staged(1);
        let ti = a_council(&mut st);
        // whoever is asked refuses, and it is as if nobody had been asked
        listening(&mut st, serve(|_, _| (503, json!({ "error": { "message": "busy" } }))).0);
        st.soc.deliberate(ti);
        assert_eq!(st.soc.ear.asked.len(), 1);
        assert!(until(&mut st, |st| st.soc.ear.asked.is_empty()), "nobody waits for that");
        assert!(st.soc.ear.verdicts.is_empty() && !st.brain.up());
        let had = st.soc.chosen.len();
        st.soc.brisk = true;
        st.soc.deliberate(ti);
        assert!(st.soc.ear.asked.is_empty());
        eprintln!("chosen without: {}", st.soc.chosen.len() - had);
    }

    #[test]
    fn a_new_place_gets_its_name() {
        let (mut st, ids) = staged(3);
        let from = st.soc.p(ids[0]).town;
        let now = st.soc.clock.t;
        let taken = st.soc.land.history.places[7].name.clone();
        let party = |lead: Id, who: Vec<Id>| super::super::settle::Party { lead, who, from, at: (9000, 9000), arrive: now + 9999.0, name: "Elsewhere".into(), coins: 0.0, yard: Default::default(), why: "there is water there".into(), called: String::new() };
        st.soc.parties = vec![party(ids[0], vec![ids[0], ids[2]]), party(ids[1], vec![ids[1]])];
        st.soc.p_mut(PLAYER).town = from;
        let first = st.soc.p(ids[0]).name();
        let t = taken.clone();
        let (url, _) = serve(move |_, b| {
            let one = b["messages"].to_string().contains(&format!("You are {first}"));
            said("", vec![("name_it", json!({ "name": if one { "\"Low Ember\"".to_string() } else { t.clone() }, "why": "Because the fire was nearly out when we got here." }))])
        });
        listening(&mut st, url);
        for i in [ids[0], ids[1]] {
            st.soc.think_of_a_name(i);
        }
        assert!(until(&mut st, |st| st.soc.ear.asked.is_empty() && st.soc.ear.verdicts.len() == 2));
        assert_eq!((st.soc.parties[0].name.as_str(), st.soc.parties[0].called.as_str()), ("Low Ember", "Because the fire was nearly out when we got here"));
        assert_eq!(st.soc.parties[1].name, "Elsewhere", "{taken} is somebody else's");
        assert!(st.soc.ear.verdicts.iter().any(|v| v.done == "Low Ember"));
    }

    #[test]
    fn whom_to_call_on() {
        use super::super::society::Find;
        use super::super::trek::Sort;
        let (mut st, _) = staged(1);
        let h = st.soc.land.history.clone();
        let ti = (0..st.soc.towns.len()).find(|t| h.places[*t].kind == crate::civ::history::Kind::Town && h.places[*t].ended.is_none() && st.soc.towns[*t].folk.len() > 40).expect("a town");
        let me = &h.places[ti];
        let o = h.living().filter(|p| p.id as usize != ti && p.culture < 9 && st.soc.towns[p.id as usize].folk.len() > 10).min_by_key(|p| ((p.x - me.x) as i64).pow(2) + ((p.z - me.z) as i64).pow(2)).expect("a neighbour");
        st.soc.p_mut(PLAYER).town = ti as u16;
        let now = st.soc.clock.t;
        st.soc.towns[ti].finds = vec![Find { cell: (o.x >> 5, o.z >> 5), what: format!("the people of {}", o.name), worth: 0.9, t: now, id: 77, sort: Sort::People, at: [o.x, 70, o.z], place: o.id + 1, ..Default::default() }];
        listening(&mut st, all_for(|v| v.iter().position(|w| w.starts_with("call on")).unwrap_or(0), "One says good day before one says anything else."));
        let mut sent = String::new();
        for _ in 0..12 {
            st.soc.ventures(ti);
            until(&mut st, |st| st.soc.ear.asked.is_empty());
            if let Some(v) = st.soc.ear.verdicts.iter().find(|v| v.done.starts_with("sent people")) {
                sent = v.done.clone();
                assert!(v.ways.iter().any(|w| w.0.starts_with("leave well alone")) && v.ways.iter().any(|w| w.0.starts_with("call on") && w.2 == MOST), "{:?}", v.ways);
                break;
            }
            // another evening
            st.soc.clock.t += 60.0;
        }
        eprintln!("{sent}; {} parties are out", st.soc.treks.len());
        assert!(sent.contains(&o.name) && sent.contains("good day"), "{sent:?}: {:?}", st.soc.ear.verdicts.front());
    }

    #[test]
    fn a_night_by_the_fire() {
        use super::super::trek::{Aim, Leg};
        for back in [true, false] {
            let (mut st, _) = staged(1);
            let ti = (0..st.soc.towns.len()).find(|t| st.soc.towns[*t].folk.iter().filter(|i| st.soc.p(**i).role == Role::Explorer).count() > 0).expect("somewhere with an explorer");
            st.soc.p_mut(PLAYER).town = ti as u16;
            let q = st.soc.land.history.places[ti].clone();
            let sent = [(14, 0), (-14, 0), (0, 14), (0, -14), (10, 10), (-10, 10)].iter().any(|d| st.soc.send(ti, Aim::See, ((q.x >> 5) + d.0, (q.z >> 5) + d.1)));
            assert!(sent && !st.soc.treks.is_empty(), "nobody goes");
            let k = st.soc.treks.len() - 1;
            (st.soc.treks[k].leg, st.soc.treks[k].nights, st.soc.treks[k].food) = (Leg::Camp, 1, 6.0);
            listening(&mut st, all_for(move |_| back as usize, "It has been a long way, and it is not getting shorter."));
            st.soc.sleep_on_it(k);
            assert_eq!(st.soc.ear.asked.len(), 1);
            assert!(until(&mut st, |st| !st.soc.ear.verdicts.is_empty()));
            st.soc.onward(k);
            let t = &st.soc.treks[k];
            assert!(t.back == back && t.notes.iter().any(|n| n.contains("not getting shorter")), "{:?}", t.notes);
            assert_eq!(st.soc.ear.verdicts[0].done, if back { "turned back" } else { "went on" });
        }
    }

    #[test]
    fn what_one_does_about_an_insult() {
        for (way, done) in [("have it out", "is going to see"), ("write to", "wrote it down"), ("hold their head up", "went on as before"), ("walk until", "would sooner")] {
            let (mut st, ids) = staged(2);
            let (who, by) = (ids[0], ids[1]);
            st.soc.p_mut(PLAYER).town = st.soc.p(who).town;
            st.soc.p_mut(who).mood.shame = 0.8;
            let now = st.soc.clock.t;
            let town = st.soc.p(who).town;
            st.soc.p_mut(who).remember(Memory { when: now, act: Deed::Insult, by, to: who, place: town, feel: -0.4, sure: 1.0, from: 0, note: String::new() });
            listening(&mut st, all_for(move |v| v.iter().position(|w| w.contains(way)).expect("that way"), "I am not going to be looked at like that."));
            st.soc.slighted(who, by, "has been called a liar at the well");
            assert_eq!(st.soc.ear.asked.len(), 1);
            assert!(until(&mut st, |st| !st.soc.ear.verdicts.is_empty()));
            let v = st.soc.ear.verdicts[0].clone();
            assert!(v.done.starts_with(done), "{way}: {}", v.done);
            assert!(st.soc.p(who).journal.iter().any(|n| n.text.contains("looked at like that")), "it is on their mind");
            match done {
                "is going to see" => assert!(st.soc.p(who).plan.first().is_some_and(|p| p.who == by && p.goal == Goal::Visit)),
                "wrote it down" => assert!(st.soc.leaves.iter().any(|l| l.page.by == who && l.to == by)),
                "went on as before" => assert!(st.soc.p(who).mood.shame < 0.65),
                _ => assert!(st.soc.bend(who, Goal::Stroll) > 0.4 && st.soc.bend(who, Goal::Work) < 0.0),
            }
            // and it is over by tomorrow
            st.soc.clock.t += 12.0 * HOUR;
            st.soc.wait_no_longer();
            assert_eq!(st.soc.bend(who, Goal::Stroll), 0.0);
        }
    }
}
