//! Face to face: what a hand can do in the middle of a conversation, what is going through
//! the other head meanwhile, and the record of it all.
//!
//! Everything said between the player and one person is written down with that person
//! (`Person::words`), so that the next time they meet the page is not blank.

use super::leash::Bearing;
use super::live::*;
use super::med::Part;
use super::mind::Goal;
use super::person::{Id, *};
use super::recall::About;
use super::society::Society;
use super::stage::*;
use super::talk::{line, Parley, Topic};
use crate::anim::clip::Act;
use crate::rng::Rng;
use glam::Vec3;

/// Things done with the hands while talking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move { Hug, Arm }

/// How it was taken.
#[derive(Clone, Debug, PartialEq)]
pub struct Taken {
    pub well: bool,
    pub said: String,
    pub act: Act,
}

impl Stage {
    /// Is this something one could do to them at all? Only between grown people, and only
    /// where the other is free to step back.
    pub fn may(&self, id: Id, _m: Move) -> bool {
        let c = &self.soc.clock;
        let q = self.soc.p(id);
        q.alive() && q.body.conscious() && q.adult(c) && self.soc.p(PLAYER).adult(c) && q.at_ease_with(PLAYER) && q.role != Role::Stock && self.get(id).is_some_and(|a| a.bound == Bound::Free && !a.react.urgent())
    }

    /// An arm round somebody's shoulders, or a hand on their sleeve. Whether they are glad of
    /// it is theirs to say.
    pub fn reach_out(&mut self, id: Id, m: Move) -> Option<Taken> {
        if !self.may(id, m) {
            return None;
        }
        let now = self.soc.clock.t;
        let warm = self.soc.social(id).warm;
        let ph = self.soc.p_mut(id).pheno();
        let t = &ph.temper;
        let q = self.soc.p(id);
        let tie = q.tie(PLAYER).copied().unwrap_or(Tie::new(PLAYER, now));
        let kin = !matches!(tie.kin, Kin::None | Kin::Rival | Kin::Ex | Kin::Boss | Kin::Colleague) as u8 as f32;
        let has = |s: &str| q.has_tag(s) as u8 as f32;
        let sore = q.mood.sadness.max(q.mood.grief);
        // whoever is low wants somebody, whoever has had a houseful does not
        let glad = 1.1 * tie.like + 0.5 * tie.trust + 0.45 * tie.known + 0.4 * tie.love + 0.35 * kin + 0.5 * (warm - 0.5) + 0.35 * sore + 0.5 * (0.45 - q.need.company).max(0.0) + 0.12 * t.agree + 0.15 * has("gentle") - 0.45 * q.crowded - 0.7 * q.mood.anger - 0.2 * has("cold") - 0.12 * has("shy") - 0.5 * tie.fear;
        let mut r = self.rng.fork("touch");
        let ask = match m { Move::Hug => 0.62, Move::Arm => 0.26 };
        let well = glad + r.range(-0.12, 0.12) > ask;
        let big = match m { Move::Hug => 1.0, Move::Arm => 0.45 };
        {
            let q = self.soc.p_mut(id);
            if well {
                q.need.company = (q.need.company + 0.22 * big).min(1.0);
                q.need.comfort = (q.need.comfort + 0.12 * big).min(1.0);
                q.mood.sadness *= 1.0 - 0.45 * big;
                q.mood.grief *= 1.0 - 0.22 * big;
                q.mood.fear *= 1.0 - 0.35 * big;
                q.mood.joy = (q.mood.joy + 0.22 * big).min(1.0);
            } else {
                q.crowded = (q.crowded + 0.12 * big).min(1.0);
                q.mood.disgust = (q.mood.disgust + 0.12 * big).min(1.0);
                q.mood.anger = (q.mood.anger + 0.16 * big * (1.0 + 0.4 * t.aggro).max(0.2)).min(1.0);
            }
            // once is a misunderstanding; to go on doing it is not
            let again = q.words.iter().rev().take(8).filter(|w| w.by == Voice::Deed && now - w.when < 120.0).count() as f32;
            let k = q.tie_mut(PLAYER, now);
            let (l, tr) = if well { (0.05 * big, 0.06 * big) } else { (-0.06 * big * (1.0 + again), -0.07 * big * (1.0 + again)) };
            k.like = (k.like + l).clamp(-1.0, 1.0);
            k.trust = (k.trust + tr).clamp(-1.0, 1.0);
            k.known = (k.known + 0.02 * big).min(1.0);
            k.last = now;
        }
        if let Some(a) = self.get_mut(id) {
            a.felt.push(Felt { part: if m == Move::Hug { Part::Chest } else { Part::UpArmR }, by: PLAYER, force: 0.15, t: 0.0, kind: Feel::Pat });
            a.feel(if well { "joy" } else { "surprise" }, 0.35);
        }
        let given = self.soc.p(id).given.clone();
        let put = self.get(id).is_some_and(|a| a.put);
        let deed = match (m, well) {
            _ if self.soc.p(id).made() => super::clockwork::touched(self.soc.p(id), m == Move::Hug, well),
            (Move::Hug, true) => format!("You put your arms round {given}, and are held on to."),
            (Move::Hug, false) => format!("You go to hug {given}. They step back."),
            (Move::Arm, true) => format!("You touch {given}'s arm. They let you."),
            (Move::Arm, false) => format!("You touch {given}'s arm. They take it away."),
        };
        self.soc.p_mut(id).keep_word(now, Voice::Deed, deed);
        let said = line(&self.soc, id, PLAYER, &Topic::Touched(m == Move::Hug, well), &mut r);
        self.soc.p_mut(id).keep_word(now, Voice::Them, said.clone());
        let act = match (m, well) { _ if put => Act::None, (Move::Hug, true) => Act::Hug, (Move::Arm, true) => Act::Nod, (_, false) => Act::BackOff };
        Some(Taken { well, said, act })
    }

    /// Write down whatever has been said since the last time, where it will still be found
    /// when they next meet.
    pub fn jot(&mut self, t: &mut Parley) {
        let now = self.soc.clock.t;
        for (mine, x) in t.said.iter().skip(t.kept) {
            self.soc.p_mut(t.with).keep_word(now, if *mine { Voice::You } else { Voice::Them }, x.clone());
            let (by, to) = if *mine { (PLAYER, t.with) } else { (t.with, PLAYER) };
            self.words_pass(by, to, x, 0.5, Some(self.you.pos), if t.phone { crate::llm::agent::Via::Wire } else { crate::llm::agent::Via::Aloud });
            if !mine {
                // being talked to is what one is lonely for
                let n = &mut self.me().need;
                (n.company, n.fun) = ((n.company + 0.05).min(1.0), (n.fun + 0.015).min(1.0));
            }
        }
        // (and it is what whoever is in a thing waits for)
        if t.said.len() > t.kept { if let Some(no) = self.soc.made_into(t.with).map(|w| w.no) { self.soc.a_word_for(no) } }
        t.kept = t.said.len();
    }

    /// What is going through somebody's head at this moment, for whoever can hear it. Written
    /// down with the rest. A model behind them finds its own words, a little later.
    pub fn overhear_thought(&mut self, id: Id) -> Option<String> {
        if self.brain.up() && self.ask_thought(id) {
            return None;
        }
        Some(self.plain_thought(id))
    }
    pub(crate) fn plain_thought(&mut self, id: Id) -> String {
        let mut r = self.rng.fork("thought");
        let t = self.thought(id, &mut r);
        let now = self.soc.clock.t;
        self.soc.p_mut(id).keep_word(now, Voice::Mind, t.clone());
        t
    }

    /// What weighs on them, put into words: whatever matters most, or nearly.
    pub fn thought(&self, id: Id, r: &mut Rng) -> String {
        let s = &self.soc;
        let q = s.p(id);
        let mut v: Vec<(f32, String)> = vec![];
        if let Some(p) = &q.plight {
            let why = p.signs.iter().filter(|x| x.1 > 0.0).max_by(|a, b| a.1.total_cmp(&b.1)).map_or("I can't leave".into(), |x| x.0.text().to_string());
            if p.sure > 0.62 {
                v.push((2.2 + p.sure, format!("I'm being kept here. {}. {}", capital(&why), if p.hope > 0.5 { "There has to be a way out." } else if p.hope > 0.2 { "Somebody must be looking for me." } else { "Nobody is coming." })));
            } else if p.sure > 0.3 {
                v.push((1.6, format!("Something isn't right about this place. {}.", capital(&why))));
            }
        }
        if let Some(l) = self.leash(id) {
            let x = match l.bearing {
                Bearing::Jest => "This is ridiculous. I'll never hear the end of it.",
                Bearing::Meek => "Just do what they want. Keep your head down.",
                Bearing::Bolt => "They can't watch me the whole time.",
                Bearing::Haul | Bearing::Balk => "One good pull, when they're not braced for it.",
                Bearing::Drop => "They can't carry me. Not all day.",
                Bearing::Plead => "Maybe if I ask them properly. Maybe they'll see sense.",
                Bearing::Stiff => "Remember their face. Remember all of it.",
                Bearing::Stunned => "This isn't happening. This can't be happening.",
            };
            v.push((2.6, x.into()));
        }
        if let Some(w) = &q.word {
            v.push((1.5, format!("I have to tell somebody. {}.", capital(s.tell_as(&w.m, id).trim_end_matches('.')))));
        }
        // what is pointed at them, what they are holding, and what was done to them with one
        v.extend(self.thinks_of_arms(id, r));
        v.extend(s.broods_on_arms(id, r));
        v.extend(if q.made() { s.on_its_mind(id, r) } else { s.on_their_mind(id) });
        // (and whatever they have to do with one of those who were made: `dealings`)
        v.extend(self.thinks_of_them(id));
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.truncate(5);
        let k: Vec<f32> = v.iter().map(|x| x.0 * x.0).collect();
        if v.is_empty() { "...".into() } else { v.swap_remove(r.weighted(&k)).1 }
    }
}

impl Society {
    /// The same for somebody who is only themselves: needs, places they know, people, what
    /// they are in the middle of, what they cannot put down.
    fn on_their_mind(&self, id: Id) -> Vec<(f32, String)> {
        let q = self.p(id);
        let now = self.clock.t;
        let mut v: Vec<(f32, String)> = vec![];
        let mut add = |w: f32, t: String| if w > 0.05 { v.push((w, t)) };
        let to = |g: Goal| self.knows_for(id, g).and_then(|(_, l)| self.lots.get(&l)).map(|f| f.name.clone()).filter(|n| !n.is_empty());
        let n = &q.need;
        let want = |x: f32| ((0.45 - x) * 3.0).max(0.0);
        add(want(n.food), match to(Goal::Eat) { Some(p) => format!("I could eat a horse. {p} will have something."), None => "I'm hungry, and I don't know anywhere round here that would feed me.".into() });
        add(want(n.water) * 1.1, match to(Goal::Drink) { Some(p) => format!("My mouth's like sand. There's always something to drink at {p}."), None => "I need water. Where do they keep the water?".into() });
        add(want(n.sleep), "I can hardly keep my eyes open.".into());
        add(want(n.relief), "I really do need to go. Soon.".into());
        add(want(n.wash) * 0.6, "I must smell like a wet dog.".into());
        add(want(n.company), "When did I last have a proper talk with anybody?".into());
        add(want(n.fun) * 0.8, "Is this it? Is this all there is to do?".into());
        add(want(n.safety), "Watch the doors. Watch the corners.".into());
        add((q.crowded - 0.45) * 2.6, "Too many people. I want a door I can shut.".into());
        // whoever is standing in front of them
        let t = q.tie(PLAYER).copied().unwrap_or(Tie::new(PLAYER, now));
        add(t.fear * 1.6, "Don't let them see that you're frightened.".into());
        add((-t.like - 0.2) * 1.8, "What do they want this time? I wish they'd go away.".into());
        add((-t.trust - 0.25) * 1.5, "I don't believe a word they say.".into());
        add((t.like - 0.3) * 1.3, "I'm glad it's them.".into());
        add((t.love - 0.25) * 2.0, "Say something clever. Anything. Oh, no, they're looking.".into());
        add(if t.known < 0.06 { 0.45 } else { 0.0 }, "I've never seen this one before. What are they carrying?".into());
        // feelings
        let (m, x) = q.mood.top();
        add(x * 1.4, match m {
            "joy" => "What a day. What a good day.",
            "sadness" => "Smile. Nobody needs to know.",
            "grief" => "They'd have liked this. They'd have laughed at me.",
            "anger" => "Breathe. Count to ten. Then hit something.",
            "fear" => "What was that? Did anybody else hear that?",
            "love" => "I wonder what they're doing now.",
            "shame" => "Everybody knows. They must all know.",
            "pride" => "Not bad. Not bad at all, if I say so myself.",
            "boredom" => "If I count the bricks again I'll go mad.",
            "disgust" => "I can still smell it.",
            "pain" => "Don't move and it won't hurt. Don't move.",
            _ => "It's all right. For once it's all right.",
        }.into());
        // what will not leave them alone
        if let Some(k) = q.memory.iter().filter(|m| m.feel < -0.45).max_by(|a, b| a.vivid(now).total_cmp(&b.vivid(now))) {
            add(k.vivid(now) * 1.4, format!("I keep going over it. {}.", capital(self.tell_as(k, id).trim_end_matches('.'))));
        }
        if let Some(h) = q.haunts.iter().filter(|h| h.what == About::Dread && h.firm(now) > 0.4).max_by(|a, b| a.firm(now).total_cmp(&b.firm(now))) {
            add(0.8, format!("I'm not going near that place again. {}.", capital(&self.whereabouts_of(h, q.at))));
        }
        // the business in hand
        if let Some(e) = &self.errands[id as usize] {
            let x = match e.goal {
                Goal::Stroll => "A walk will do me good.",
                Goal::Work => "If I get this done I can stop thinking about it.",
                Goal::Eat => "Something hot. Please let there be something hot.",
                Goal::Sleep => "Five more minutes.",
                Goal::Chat | Goal::Visit => "I hope they're in.",
                Goal::Drinkup => "One. I'm only having one.",
                Goal::Court => "Is my hair all right?",
                Goal::Shop => "What was it I came out for?",
                Goal::Arm => match q.lore.lack.map(|k| k.why) {
                    Some(super::arms::Why::Fright) => "Just so that I have one. I needn't ever use it.",
                    Some(super::arms::Why::Rounds) => "Click. That's all it would say. Click.",
                    Some(super::arms::Why::Rid) => "It never did me any good, and it's worth a month's bread.",
                    Some(super::arms::Why::Trade) => "I can't stand there with my hands in my pockets.",
                    _ => "I only want to hold it. Only to see how it sits in the hand.",
                },
                Goal::Worship => "I never know whether anybody's listening.",
                Goal::Guard => "Nothing. Nothing. Nothing. What's that? Nothing.",
                Goal::Solitude => "Nobody. Lovely.",
                Goal::Read => "I've read this line four times.",
                Goal::Learn => "Is it nearly over?",
                Goal::Play => "Can't catch me.",
                Goal::Mourn => "I should have said it when I had the chance.",
                Goal::Steal => "Nobody's looking. Act as if it's yours.",
                Goal::Explore => "Nobody has ever stood here before. Nobody.",
                Goal::Build => "A finger to the left. No. Back again.",
                _ => "Right. What's next?",
            };
            add(0.55, x.into());
        }
        if !q.dream.is_empty() {
            add(0.18, format!("One day I'll {}.", q.dream.trim_start_matches("to ").trim_end_matches('.')));
        }
        v
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

impl Stage {
    /// Where somebody could be set down in front of the player: a step ahead if there is
    /// room, or as near to it as there is.
    pub fn before_you(&self) -> Vec3 {
        let y = &self.you;
        y.pos + Vec3::new(y.look.x, 0.0, y.look.z).normalize_or(Vec3::NEG_Z) * 1.4
    }
}

#[cfg(test)]
mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;

    fn two(adult: bool, f: impl Fn(&Person) -> bool) -> (Stage, Id) {
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) == adult && p.age(&c) > 9.0 && p.role != Role::Stock && f(p) }).expect("somebody");
        st.live.push(Some(Box::new(Live::new(id, Vec3::new(5.0, 64.0, 5.0), 0.0, 1.7, 3))));
        st.at.insert(id, 0);
        st.soc.live.insert(id);
        let me = &mut st.soc.people[PLAYER as usize];
        me.died = None;
        me.born = c.t - 26.0 * 48.0 * 1440.0;
        (st, id)
    }

    #[test]
    fn a_hug_is_not_for_everybody() {
        // never with a child, nor with anybody who cannot walk away
        let (mut st, kid) = two(false, |_| true);
        assert!(!st.may(kid, Move::Hug) && !st.may(kid, Move::Arm) && st.reach_out(kid, Move::Hug).is_none());
        let (mut st, id) = two(true, |_| true);
        assert!(st.may(id, Move::Hug));
        st.get_mut(id).expect("there").bound = Bound::Tied;
        assert!(!st.may(id, Move::Hug));
        st.get_mut(id).expect("there").bound = Bound::Free;
        let now = st.soc.clock.t;
        st.soc.p_mut(id).tie_mut(PLAYER, now).fear = 0.8;
        assert!(!st.may(id, Move::Arm), "nobody frightened is asked");
        // a stranger steps back and thinks less of one; somebody dear does not
        *st.soc.p_mut(id).tie_mut(PLAYER, now) = Tie::new(PLAYER, now);
        st.soc.p_mut(id).mood = Default::default();
        st.soc.p_mut(id).need.company = 0.8;
        let t = st.reach_out(id, Move::Hug).expect("allowed");
        assert!(!t.well && st.soc.p(id).tie(PLAYER).is_some_and(|t| t.like < 0.0));
        {
            let q = st.soc.p_mut(id);
            q.mood = Default::default();
            q.mood.sadness = 0.8;
            let k = q.tie_mut(PLAYER, now);
            (k.like, k.trust, k.known) = (0.8, 0.7, 0.9);
        }
        let t = st.reach_out(id, Move::Hug).expect("allowed");
        assert!(t.well && t.act == Act::Hug && st.soc.p(id).mood.sadness < 0.5);
        // and it is all on the page
        let w = &st.soc.p(id).words;
        assert!(w.len() == 4 && w[0].by == Voice::Deed && w[1].by == Voice::Them && !w[3].text.contains('{'));
    }

    /// The page is still there after the talk is over, and after more has been said.
    #[test]
    fn nothing_said_is_lost() {
        let (mut st, id) = two(true, |_| true);
        let mut r = Rng::new(3);
        for k in 0..3 {
            let mut p = Parley::open(&st.soc, id, false, &mut r);
            st.jot(&mut p);
            let c = p.choices(&st.soc).into_iter().find(|c| c.ask == super::super::talk::Ask::Town).expect("something to ask");
            p.say(&mut st.soc, &c, &mut r);
            st.jot(&mut p);
            st.jot(&mut p);
            assert_eq!(st.soc.p(id).words.len(), (k + 1) * 3, "each line once");
        }
        let v: Vec<Voice> = st.soc.p(id).words.iter().map(|w| w.by).collect();
        assert_eq!(&v[..3], &[Voice::Them, Voice::You, Voice::Them]);
        for i in 0..400 {
            st.soc.p_mut(id).keep_word(0.0, Voice::You, format!("{i}"));
        }
        assert!(st.soc.p(id).words.len() == TALK_KEPT && st.soc.p(id).words.last().is_some_and(|w| w.text == "399"));
    }

    #[test]
    fn heads_have_things_in_them() {
        let (mut st, id) = two(true, |p| p.role.shift().0 > 1.0);
        let mut r = Rng::new(9);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..60 {
            let t = st.thought(id, &mut r);
            assert!(!t.is_empty() && !t.contains('{') && !t.contains(".."), "{t}");
            seen.insert(t);
        }
        assert!(seen.len() > 1);
        eprintln!("{seen:?}");
        st.soc.p_mut(id).need.water = 0.02;
        assert!((0..20).filter(|_| { let t = st.thought(id, &mut r); t.contains("water") || t.contains("sand") }).count() > 5, "thirst is hard to think past");
        let t = st.overhear_thought(id).expect("no model to ask");
        assert!(st.soc.p(id).words.last().is_some_and(|w| w.by == Voice::Mind && w.text == t));
    }
}
