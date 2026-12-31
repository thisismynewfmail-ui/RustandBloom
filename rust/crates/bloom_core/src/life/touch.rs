//! What a touch means to whoever was born: where on them it was, whose hand, how often, and who is looking on.
//!
//! People have their skin all over them. A bump in a doorway is forgotten before the door has shut; a hand on the sleeve is a hand on the sleeve; and there are places where nobody has any
//! business with theirs. How much somebody minds ([`minds`]) goes by how near one has to be to them to have a hand there ([`near`]), by how near whoever it is does stand to them, by what sort
//! of person they are, by whether it is the first time, and by whether there are people about. What comes of it is theirs to say: they step aside; they say so out loud; they go somewhere
//! else, and tell somebody, and whoever it was is thought of accordingly.
//!
//! On somebody who is not grown up a hand lands on the arm, whoever's hand it is and wherever it was going. There is nowhere else for it to land. They mind that as much as anybody, and
//! what they do about it is run home and fetch a grown-up.
//!
//! None of this is about those who were made. They have thought about hands for longer than most of us (`mindful`), and they do not leave.

use super::live::*;
use super::med::Part;
use super::person::{Deed, Id, Kin, Tie, PLAYER};
use super::society::Society;
use super::stage::*;
use super::talk::Topic;
use crate::anim::clip::Act;
use glam::Vec3;

/// How near somebody has to be to one to have a hand there and not be told off for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Near { Anybody, Known, Dear, Nobody }

pub fn near(p: Part) -> Near {
    match p {
        Part::UpArmR | Part::ForeArmR | Part::HandR | Part::UpArmL | Part::ForeArmL | Part::HandL => Near::Anybody,
        Part::Head | Part::EyeR | Part::EyeL | Part::Neck | Part::ShinR | Part::FootR | Part::ShinL | Part::FootL => Near::Known,
        Part::Belly | Part::ThighR | Part::ThighL => Near::Dear,
        Part::Chest | Part::Hips => Near::Nobody,
    }
}
/// Where a touch lands that was going there. (On a child it is the arm. It is always the arm.)
pub fn lands(p: Part, grown: bool) -> Part {
    if grown || near(p) == Near::Anybody { p } else if matches!(p, Part::EyeL | Part::ThighL | Part::ShinL | Part::FootL) { Part::UpArmL } else { Part::UpArmR }
}

/// What somebody makes of one touch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Minded {
    /// 0 not at all .. 1 as much as there is
    pub much: f32,
    /// how many there are who can see it, and how often it has been that hand before, just now
    pub seen: usize,
    pub times: usize,
}

/// How long somebody may stand pressed up against them before it is more than a doorway, seconds; and how long until it is felt again.
const LONG: f32 = 1.3;
const AGAIN: f32 = 1.9;
/// Closer than that, metres from the middle of one to the middle of the other, and they are up against each other.
const AGAINST: f32 = 0.50;

pub fn minds(s: &Society, a: &Live, f: &Felt) -> Minded {
    let q = s.p(a.id);
    let how = match f.kind { Feel::Rub => 1.0, Feel::Grab => 0.9, Feel::Pat => 0.6, Feel::Bump => 0.10, Feel::Blow | Feel::Current | Feel::Heat | Feel::Crawl => 0.0 };
    if q.made() || how == 0.0 || f.by == a.id { return Minded { much: 0.0, seen: 0, times: 0 }; }
    let grown = q.adult(&s.clock);
    let t = q.tie(f.by).copied().unwrap_or(Tie::new(f.by, s.clock.t));
    let kin = matches!(t.kin, Kin::Parent | Kin::Child | Kin::Sibling | Kin::Spouse | Kin::Sweetheart) as u8 as f32;
    let warm = 0.50 * t.like + 0.20 * t.trust + 0.10 * t.known + 0.25 * kin + if grown { 0.35 * t.love } else { 0.0 };
    let ask = match near(f.part) { Near::Anybody => 0.16, Near::Known => 0.34, Near::Dear => 0.66, Near::Nobody => 1.25 };
    let m = q.nature().temper.clone();
    let sort = (1.0 + 0.22 * m.neuro - 0.16 * m.agree - 0.12 * m.extra + 0.35 * q.crowded).clamp(0.5, 1.7);
    let times = a.felt.iter().filter(|o| o.by == f.by && o.t < 20.0 && matches!(o.kind, Feel::Rub | Feel::Grab | Feel::Pat)).count();
    let seen = a.seen.iter().filter(|w| w.id != f.by && w.sure > 0.4 && w.t < 2.5 && !super::beast::is_beast(w.id)).count();
    let more = (1.0 + 0.45 * times as f32) * if seen > 0 && near(f.part) >= Near::Dear { 1.15 } else { 1.0 };
    Minded { much: ((ask - warm).max(0.0) * how * sort * more).min(1.0), seen, times }
}

impl Stage {
    /// Is this somebody they would have that near them, as things are?
    fn may_lean(&self, a: &Live, s: &Shade) -> bool {
        let q = self.soc.p(a.id);
        let t = q.tie(s.id);
        let close = t.is_some_and(|t| t.like > 0.55 || t.love > 0.35 || matches!(t.kin, Kin::Parent | Kin::Child | Kin::Sibling | Kin::Spouse | Kin::Sweetheart));
        // (nor does anybody ask it of whoever has them on a chain, holds them down, is seeing to them, or is running for the same door)
        close || a.anchored || a.put || a.busy_with_you || a.bound != Bound::Free || a.react.urgent() || matches!(a.react, React::Held { .. } | React::Follow { .. } | React::Help { .. })
            || a.chat.as_ref().is_some_and(|c| c.with == s.id) || matches!(a.act, Act::Hug | Act::HoldHands | Act::Dance) || self.soc.storming || s.id == PLAYER && (self.you.seat || self.you.in_talk || self.you.drive.is_some())
    }
    /// Somebody who stays pressed up against them. (In passing it is a bump, and there is an end of it.)
    pub(super) fn leaned_on(&mut self, a: &mut Live, secs: f32) {
        if self.soc.p(a.id).made() || matches!(a.stance, crate::anim::Stance::Down | crate::anim::Stance::Lie | crate::anim::Stance::Side) { return; }
        let s = self.near(a.pos, AGAINST).find(|s| s.id != a.id && matches!(s.kind, Being::Person | Being::You) && s.made.is_none() && !s.kept && !s.down && (s.pos.y - a.pos.y).abs() < 0.9 && (s.vel - a.vel).length() < 0.9).copied();
        let Some(s) = s.filter(|s| !self.may_lean(a, s)) else {
            a.against.1 = (a.against.1 - secs * 0.6).max(0.0);
            return;
        };
        a.against = (s.id, if a.against.0 == s.id { a.against.1 + secs } else { secs });
        if a.against.1 < LONG { return; }
        a.against.1 = LONG - AGAIN;
        let grown = self.soc.p(a.id).adult(&self.soc.clock);
        self.touched(a, Felt { part: lands(side_of(a, &s), grown), by: s.id, force: 0.4, t: 0.0, kind: Feel::Rub });
    }

    /// What they do about a touch that they mind.
    pub(super) fn minds_it(&mut self, a: &mut Live, f: &Felt) {
        let m = minds(&self.soc, a, f);
        if m.much < 0.10 { return; }
        let k = m.much;
        let now = self.soc.clock.t;
        let q = self.soc.p(a.id);
        let (grown, town, t) = (q.adult(&self.soc.clock), q.town, q.nature().temper.clone());
        let at = self.shade(f.by).map_or(a.pos + dir_of(a.yaw) * 0.4, |s| s.pos);
        // ---- what it does to them, and whose doing it is
        let hot = (0.5 + 0.35 * t.aggro - 0.30 * t.neuro).clamp(0.0, 1.0) * grown as u8 as f32;
        a.feel("disgust", 0.85 * k);
        a.feel("surprise", 0.30 * k);
        a.feel("anger", 0.70 * k * hot);
        a.feel("fear", 0.70 * k * (1.0 - hot));
        if m.seen > 0 { a.feel("shame", 0.35 * k); }
        {
            let p = self.soc.p_mut(a.id);
            p.crowded = (p.crowded + 0.15 * k).min(1.0);
            p.need.comfort = (p.need.comfort - 0.20 * k).max(0.0);
            p.mood.disgust = (p.mood.disgust + 0.25 * k).min(1.0);
            let o = p.tie_mut(f.by, now);
            (o.like, o.trust, o.fear) = ((o.like - 0.14 * k).max(-1.0), (o.trust - 0.22 * k).max(-1.0), (o.fear + 0.16 * k * (1.0 - hot)).min(1.0));
        }
        a.focus = Focus { at: at + Vec3::Y * 1.3, who: f.by, pull: 1.3, until: self.time + 1.6 + k };
        // ---- it is told of, if it was more than a crowd on a market day
        if k > 0.42 && !self.soc.p(a.id).memory.iter().any(|x| x.act == Deed::Crowded && x.by == f.by && (now - x.when).abs() < 60.0) {
            self.soc.deed(Deed::Crowded, f.by, a.id, town, None, String::new());
            let seen = self.onlookers(&[f.by, a.id]);
            self.soc.wrong(Deed::Crowded, f.by, a.id, Deed::Crowded.weigh().0 * (0.5 + k), a.pos.into(), &seen);
        }
        // ---- and what they do
        if a.react.urgent() || a.bound != Bound::Free { return; }
        a.chat = None;
        if a.say.is_none() && (k > 0.3 || a.rng.chance(0.6)) {
            let l = if k > 0.62 { 2 } else if k > 0.30 { 1 } else { 0 };
            self.utter_at(a, f.by, &Topic::Room(l), 0.45 + 0.4 * k);
        }
        if k < 0.30 || a.anchored && k < 0.5 {
            // a step or two puts it right
            a.elbow = Some(at);
            self.give_room(a);
            return;
        }
        if !grown || k > 0.75 && hot < 0.35 {
            a.react = React::Flee { from: at, t: 4.0 + 5.0 * k };
            return;
        }
        // they go somewhere else: not running, and not looking round
        if a.anchored { self.dismount(a); }
        let away = Vec3::new(a.pos.x - at.x, 0.0, a.pos.z - at.z).normalize_or(-dir_of(a.yaw));
        let to = a.pos + away * (6.0 + 6.0 * k);
        let others: Vec<Vec3> = self.near(a.pos, 16.0).filter(|s| s.id != a.id && s.id != f.by && matches!(s.kind, Being::Person)).map(|s| s.pos).collect();
        // (sooner to where there are people than round a corner)
        let spot = self.step_off(to, 4, |q| (q - to).length() * 0.5 + others.iter().map(|p| (*p - q).length()).fold(9.0, f32::min) * 0.35 - (q - at).length() * 0.8);
        if let Some(q) = spot {
            a.plan.push_front(Step::Wait(1.0 + 2.0 * k));
            a.plan.push_front(Step::Go { to: q, ok: 0.8, pace: if k > 0.55 { Pace::Brisk } else { Pace::Walk } });
        }
        a.plan.push_front(Step::Do { act: Act::BackOff, secs: 0.9, at: None });
        a.t = 0.0;
    }
}

/// What of somebody that is, against which another stands: by which side of them they are on.
fn side_of(a: &Live, s: &Shade) -> Part {
    let d = s.pos - a.pos;
    let (ahead, right) = (d.dot(dir_of(a.yaw)), d.dot(Vec3::new(a.yaw.cos(), 0.0, -a.yaw.sin())));
    if right.abs() > ahead.abs() { if right > 0.0 { Part::UpArmR } else { Part::UpArmL } } else if ahead > 0.0 { Part::Belly } else { Part::Hips }
}
/// Whose doing it was, for whoever asks.
pub fn told(s: &Society, a: &Live, f: &Felt) -> (f32, String) {
    let m = minds(s, a, f);
    let who = |i: Id| if i == PLAYER { "you".to_string() } else if i as usize >= s.people.len() || i == 0 { "nobody".to_string() } else { s.p(i).given.clone() };
    (m.much, format!("{} on the {}, {}{}", format!("{:?}", f.kind).to_lowercase(), f.part.name(), who(f.by), if m.seen > 0 { format!(", {} looking on", m.seen) } else { String::new() }))
}

#[cfg(test)]
mod tests {
    use super::super::beheld::tests::{at_hour, stand};
    use super::super::duty::tests::until;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;

    fn felt(part: Part, by: Id, kind: Feel) -> Felt {
        Felt { part, by, force: 0.4, t: 0.0, kind }
    }
    fn somebody(s: &Society, grown: bool) -> Id {
        (20..9000).find(|i| s.p(*i).alive() && !s.p(*i).made() && s.p(*i).adult(&s.clock) == grown && s.p(*i).age(&s.clock) > 6.0 && s.p(*i).tie(PLAYER).is_none()).expect("somebody")
    }

    /// The same hand is one thing on the sleeve and another at the hips; and from a stranger more than from somebody they are fond of.
    #[test]
    fn it_goes_by_where_and_by_whom() {
        let mut s = world(5);
        let id = somebody(&s, true);
        let a = Live::new(id, Vec3::ZERO, 0.0, 1.7, 1);
        let of = |s: &Society, p: Part, k: Feel| minds(s, &a, &felt(p, PLAYER, k)).much;
        assert!(of(&s, Part::UpArmR, Feel::Pat) < 0.12, "a hand on the arm: {}", of(&s, Part::UpArmR, Feel::Pat));
        assert!(of(&s, Part::UpArmR, Feel::Bump) < 0.05 && of(&s, Part::Hips, Feel::Bump) < 0.25, "in a doorway");
        let (arm, belly, hips) = (of(&s, Part::UpArmR, Feel::Rub), of(&s, Part::Belly, Feel::Rub), of(&s, Part::Hips, Feel::Rub));
        assert!(arm < belly && belly < hips && hips > 0.6, "{arm} {belly} {hips}");
        let now = s.clock.t;
        let t = s.p_mut(id).tie_mut(PLAYER, now);
        (t.like, t.trust, t.known) = (0.9, 0.8, 1.0);
        assert!(of(&s, Part::Belly, Feel::Rub) < 0.1 && of(&s, Part::Hips, Feel::Rub) > 0.2, "nobody is that good a friend");
    }
    /// There is nowhere on a child for a hand to land but the arm.
    #[test]
    fn on_a_child_it_is_the_arm() {
        for p in Part::ALL {
            assert_eq!(near(lands(p, false)), Near::Anybody, "{p:?}");
            assert_eq!(lands(p, true), p);
        }
    }
    /// Again and again is worse than once, and there is an end to how bad it gets.
    #[test]
    fn again_is_worse() {
        let s = world(5);
        let mut a = Live::new(somebody(&s, true), Vec3::ZERO, 0.0, 1.7, 1);
        let f = felt(Part::UpArmL, PLAYER, Feel::Rub);
        let mut was = minds(&s, &a, &f).much;
        for n in 1..6 {
            a.felt.push(f);
            let m = minds(&s, &a, &f);
            assert!(m.times == n && m.much >= was && m.much <= 1.0, "{n}: {} after {was}", m.much);
            was = m.much;
        }
    }

    /// Somebody comes and stands up against them, and stays there. Whoever it is steps away of their own accord, and says so; and does not forget whose doing it was. A child goes too, and has
    /// been touched on the arm. Somebody whom they are fond of may stand there as long as they like.
    #[test]
    fn nobody_stands_for_it() {
        const AT: Vec3 = Vec3::new(5.0, 64.0, 5.0);
        for (what, grown, dear, behind) in [("a stranger behind them", true, false, true), ("a stranger in front of them", true, false, false), ("a stranger, and a child", false, false, true), ("somebody they love", true, true, true)] {
            let mut st = Stage::new(world(5), floor());
            at_hour(&mut st, 12.0);
            let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && !p.role.law() && p.role != super::super::person::Role::Stock && p.body.conscious() && p.adult(&st.soc.clock) == grown && p.age(&st.soc.clock) > 7.0 }).expect("somebody");
            let by = (20..9000).rev().find(|i| { let p = st.soc.p(*i); *i != id && p.alive() && !p.made() && !p.role.law() && p.adult(&st.soc.clock) && p.body.conscious() && p.tie(id).is_none() && st.soc.p(id).tie(*i).is_none() }).expect("a stranger");
            let now = st.soc.clock.t;
            if dear {
                let t = st.soc.p_mut(id).tie_mut(by, now);
                (t.like, t.trust, t.love, t.known) = (0.9, 0.9, 0.8, 1.0);
            }
            stand(&mut st, id, AT, AT - Vec3::Z * 3.0);
            // (up against them, and not letting them get away for as long as it takes to be noticed)
            let gap = if behind { Vec3::Z * 0.36 } else { Vec3::Z * -0.36 };
            stand(&mut st, by, AT + gap, AT);
            let (mut felt, mut gone) = (vec![], false);
            for _ in 0..90 {
                let to = st.get(id).map_or(AT, |a| a.pos);
                if felt.is_empty() { if let Some(q) = st.get_mut(by) { (q.pos, q.vel) = (to + gap, Vec3::ZERO); } }
                until(&mut st, 0.1, |_| false);
                if let Some(a) = st.get(id) { felt.extend(a.felt.iter().filter(|f| f.by == by && f.kind == Feel::Rub).map(|f| f.part)); }
                gone = !felt.is_empty() && st.get(id).zip(st.get(by)).is_some_and(|(a, b)| (a.pos - b.pos).length() > 0.9);
                if gone { break; }
            }
            if dear {
                assert!(felt.is_empty() && !gone, "{what}: {felt:?}");
                continue;
            }
            assert!(!felt.is_empty() && gone, "{what}: felt {felt:?}, and gone: {gone}");
            assert!(felt.iter().all(|p| *p == if !grown { Part::UpArmR } else if behind { Part::Hips } else { Part::Belly }), "{what}: {felt:?}");
            let t = st.soc.p(id).tie(by).copied().expect("they know who it was");
            assert!(t.like < 0.0 && t.trust < 0.0, "{what}: {t:?}");
            if grown && behind { assert!(st.soc.p(id).memory.iter().any(|m| m.act == Deed::Crowded && m.by == by), "{what}: it is not forgotten"); }
        }
    }
}
