//! How much of other people somebody can take, and how little.
//!
//! Two meters pull against each other. `need.company` runs down alone and is filled by
//! being with people; `crowded` fills with every face in view and runs down alone. How fast
//! each goes is a matter of character: somebody who lives for a crowd takes all day to tire
//! of one, and is calling down the street by evening if there is nobody about; somebody
//! gloomy of sixteen has had enough of you before you have sat down. Both feed boredom, and
//! boredom is what gets people out of a room.

use super::live::*;
use super::mind::Goal;
use super::person::{Id, *};
use super::society::Society;
use super::space;
use super::stage::*;
use super::talk::Topic;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::genome::Pheno;
use crate::world::chunk::Reader;
use glam::Vec3;

/// What company does to one particular person.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Social {
    /// 0 a hermit .. 1 never better than in a crowd
    pub warm: f32,
    /// how much of all they can take an hour of company uses up
    pub fill: f32,
    /// and how much of it an hour alone gives back
    pub ease: f32,
    /// how fast being alone tells on them; 1 is anybody
    pub pine: f32,
    /// how loudly they would say so, 0 not a word .. 1 out of the window
    pub loud: f32,
    /// metres they like to have between them and somebody they do not know
    pub room: f32,
}

/// What a word people use of somebody says about them in company, and how loud they are.
/// To give a new persona a social life of its own, add a line here.
const WORDS: [(&str, f32, f32); 27] = [
    ("life of the party", 0.26, 0.30), ("outgoing", 0.14, 0.20), ("gossip", 0.10, 0.08), ("joker", 0.06, 0.12), ("kind", 0.04, 0.0), ("caring", 0.04, 0.0), ("restless", 0.05, 0.08), ("romantic", 0.04, 0.05), ("musical", 0.02, 0.06),
    ("loner", -0.30, -0.15), ("goth", -0.16, -0.08), ("gloomy", -0.18, -0.06), ("shy", -0.14, -0.38), ("cold", -0.14, -0.10), ("reserved", -0.09, -0.24), ("homebody", -0.06, -0.05), ("bookish", -0.06, -0.12), ("blunt", -0.04, 0.10), ("daydreamer", -0.03, -0.05), ("dreamy", -0.03, -0.05),
    ("hot-tempered", 0.0, 0.24), ("impulsive", 0.03, 0.16), ("anxious", -0.02, 0.06), ("gentle", 0.0, -0.12), ("disciplined", 0.0, -0.18), ("stubborn", 0.0, 0.06),
    // (they like company. It is only a question of what for)
    ("cruel", 0.10, 0.06),
];

impl Social {
    pub fn of(p: &Person, ph: &Pheno, age: f32) -> Social {
        let t = &ph.temper;
        let (mut warm, mut loud) = (0.5 + 0.15 * t.extra + 0.05 * t.bond + 0.04 * t.agree - 0.04 * t.neuro, 0.34 + 0.16 * t.extra - 0.12 * t.self_control + 0.08 * t.passion);
        for (w, a, b) in WORDS {
            if p.has_tag(w) {
                warm += a;
                loud += b;
            }
        }
        // sixteen is sixteen
        if (13.0..20.0).contains(&age) && ["gloomy", "goth", "loner", "shy"].iter().any(|w| p.has_tag(w)) {
            warm -= 0.09;
        }
        if age < 10.0 {
            // the small want somebody by, and say so
            warm = warm.max(0.45) + 0.1;
            loud += 0.35;
        }
        let warm = warm.clamp(0.02, 0.98);
        Social { warm, fill: 0.10 / (warm + 0.06), ease: 0.28 + warm, pine: 0.30 + 1.4 * warm, loud: loud.clamp(0.0, 1.0), room: 0.75 + 1.5 * (1.0 - warm) }
    }
    /// How much a roomful of so many weighs, 0 nobody .. 1 as much as people can be.
    pub fn weight(heads: f32) -> f32 {
        1.0 - (-heads / 3.0).exp()
    }
}

/// How much one more face weighs on them: strangers most, those they love hardly at all.
fn bearing(t: Option<&Tie>) -> f32 {
    t.map_or(1.0, |t| (1.0 - 0.55 * t.like.max(0.0) - 0.75 * t.love - 0.15 * t.known + 0.6 * (-t.like).max(0.0) + 0.5 * t.fear).clamp(0.08, 1.8))
}

impl Society {
    pub fn social(&mut self, id: Id) -> Social {
        let clock = self.clock;
        let p = self.p_mut(id);
        let ph = p.pheno();
        Social::of(p, &ph, p.age(&clock))
    }

    /// So many hours somewhere, out of sight, among whoever was there.
    pub(super) fn mixed(&mut self, id: Id, goal: Goal, lot: Option<(u16, u16)>, hours: f32) {
        // (it takes flesh and blood to have had enough of people)
        if hours <= 0.0 || self.p(id).made() {
            return;
        }
        let s = self.social(id);
        let home = self.p(id).home.map(|h| (h.town, h.lot));
        let v: Vec<Id> = lot.map(|l| self.present(l).filter(|x| *x != id && !self.p(*x).made()).take(16).collect()).unwrap_or_default();
        // (and those who were made, for whoever does not like to have them about: `beheld`)
        let heads = v.iter().map(|w| bearing(self.p(id).tie(*w))).sum::<f32>() + self.tin_weighs(id, lot);
        self.has_seen_them_there(id, lot);
        // at home there is a door to shut, and at work something else to look at
        let k = if goal == Goal::Sleep { 0.0 } else if lot == home { 0.35 } else if matches!(goal, Goal::Work | Goal::Learn | Goal::Guard) { 0.55 } else { 1.0 };
        let load = Social::weight(heads) * k;
        let p = self.p_mut(id);
        if p.fate.paused {
            return;
        }
        p.crowded = if load > 0.04 { p.crowded + s.fill * load * hours } else { p.crowded - s.ease * hours * if goal == Goal::Sleep { 0.6 } else { 1.0 } }.clamp(0.0, 1.0);
    }
}

impl Stage {
    /// What being among these people, or among nobody, has done to somebody since last
    /// asked. `secs` of real time.
    pub(super) fn mix(&mut self, a: &mut Live, secs: f32) {
        let hours = secs * self.soc.pace / 60.0;
        let s = self.soc.social(a.id);
        let me = a.pos;
        // (nobody minds one more of those about the place; they are company to one another, and never tire of anybody)
        let made = self.soc.p(a.id).made();
        let mut load = 0.0;
        let mut heads = 0;
        let mut close: Option<(f32, Vec3)> = None;
        for q in self.near(me, 22.0).filter(|q| q.id != a.id && matches!(q.kind, Being::Person | Being::You) && !q.down && (made || !self.soc.p(q.id).made())) {
            let d = (q.pos - me).length();
            // in view, or near enough to be felt without looking
            let sees = a.seen.iter().any(|w| w.id == q.id && w.t < 2.5 && w.sure > 0.3);
            if !sees && d > 3.2 {
                continue;
            }
            let k = bearing(self.soc.p(a.id).tie(q.id));
            load += k * if q.id == PLAYER { 0.8 } else { 1.0 } / (1.0 + (d / 4.5) * (d / 4.5));
            heads += 1;
            if k > 0.55 && close.is_none_or(|c| d < c.0) {
                close = Some((d, q.pos));
            }
        }
        // ---- those who were made, to somebody who was not: company, or somebody too near, or a coat stand (`beheld`)
        let tin = if made { super::beheld::Beside::default() } else { self.beside(a, s.room) };
        load += tin.weight;
        a.elbow = close.filter(|c| c.0 < s.room).map(|c| c.1).or(tin.elbow);
        let p = self.soc.p_mut(a.id);
        let runs = if p.fate.paused { 0.0 } else { hours };
        if heads > 0 {
            a.alone = 0.0;
            let w = Social::weight(load * 1.4);
            p.crowded = (p.crowded + s.fill * w * runs).min(1.0);
            // simply not being alone is worth something, to those who like it
            p.need.company = (p.need.company + 0.09 * runs * w * (0.4 + s.warm)).min(1.0);
        } else if tin != super::beheld::Beside::default() {
            // there is nobody here but one of those. That is an evening with somebody, or it is an evening with a clock in the room
            a.alone = if tin.company > 0.45 { 0.0 } else { a.alone + hours * (1.0 - tin.company) };
            p.need.company = (p.need.company + 0.09 * runs * Social::weight(tin.company * 1.4) * (0.4 + s.warm)).min(1.0);
            p.crowded = if tin.weight > 0.05 { p.crowded + s.fill * Social::weight(load * 1.4) * runs } else { p.crowded - s.ease * runs }.clamp(0.0, 1.0);
        } else {
            a.alone += hours;
            p.crowded = (p.crowded - s.ease * runs).max(0.0);
        }
        if made {
            p.crowded = 0.0;
        }
        if p.crowded > 0.72 {
            let p = (p.crowded - 0.72) * secs;
            a.feel("boredom", 0.10 * p);
            a.feel("anger", 0.05 * p * (1.2 - s.warm));
        }
        if a.alone > 0.25 {
            self.lonesome(a, &s, secs);
        }
    }

    /// Nobody about, for too long. The quiet talk to themselves; the rest make sure that if
    /// there is anybody out there they will hear.
    fn lonesome(&mut self, a: &mut Live, s: &Social, secs: f32) {
        a.call_t -= secs;
        let q = self.soc.p(a.id);
        let low = ((0.30 - q.need.company) / 0.30).clamp(0.0, 1.0);
        if a.call_t > 0.0 || low <= 0.0 || !a.react.is_none() || a.chat.is_some() || a.say.is_some() || matches!(a.plan.front(), Some(Step::Stay(Stay::Bed))) || a.stance == Stance::Down {
            return;
        }
        a.call_t = a.rng.range(9.0, 34.0) * (1.4 - low * 0.8);
        a.feel("sadness", 0.12 * low);
        a.feel("boredom", 0.10 * low);
        let shout = s.loud * (0.45 + 0.75 * low) + a.rng.range(-0.15, 0.15);
        if shout > 0.34 {
            let loud = (0.55 + shout * 0.75).min(1.3);
            self.utter_at(a, 0, &Topic::Lonely, loud);
            self.noises.push(Noise { at: a.pos + Vec3::Y * a.tall * 0.9, loud: 7.0 + 26.0 * shout, by: a.id, dire: false, plea: Plea::Company });
            a.play(if shout > 0.6 { Act::CallHelp } else { Act::LookAround }, 2.2);
            // and go where there were people last
            let last = self.soc.p(a.id).haunts.iter().filter(|h| h.heads > 1.5 && h.worth > -0.2).max_by(|x, y| (x.heads * x.firm(self.soc.clock.t)).total_cmp(&(y.heads * y.firm(self.soc.clock.t)))).map(|h| Vec3::from(h.at));
            if let Some(p) = last.filter(|p| (*p - a.pos).length() > 8.0 && !a.anchored && self.soc.p(a.id).plight.is_none()) {
                a.gaze = p;
            }
        } else {
            self.utter_at(a, 0, &Topic::Mutter, 0.18);
            let act = *a.rng.pick(&[Act::HugSelf, Act::Think, Act::ScratchHead, Act::LookAround]);
            a.play(act, 3.0);
        }
    }

    /// Somebody called out for company, and this one heard. Do they go?
    pub(super) fn heed(&mut self, a: &mut Live, n: &Noise) {
        let s = self.soc.social(a.id);
        let q = self.soc.p(a.id);
        let t = q.tie(n.by).copied().unwrap_or(Tie::new(n.by, 0.0));
        let e = q.pheno.as_ref().map_or(0.0, |p| p.temper.empathy);
        let busy = matches!(a.plan.front(), Some(Step::Stay(Stay::Bench | Stay::Serve | Stay::Bed | Stay::Teach | Stay::Study | Stay::Tend))) || a.plan.iter().take(2).any(|s| s.firm());
        let will = 0.12 + 0.35 * s.warm + 0.5 * (0.6 - q.need.company).max(0.0) + 0.4 * t.like + 0.10 * e - 0.8 * q.crowded - if busy { 0.5 } else { 0.0 } - 0.3 * t.fear;
        a.focus = Focus { at: n.at, who: n.by, pull: 0.9, until: self.time + 2.4 };
        let k = a.rng.f32();
        if k < will {
            self.utter_at(a, n.by, &Topic::Answer, 0.8);
            if !a.anchored {
                if self.soc.p(n.by).prone() {
                    // (it is only a head. One cannot very well say good night to it and go)
                    self.stops_for(a, n.by);
                }
                a.plan.push_front(Step::Talk { who: n.by, turns: 6 });
                a.plan.push_front(Step::Near { who: n.by, gap: 1.6, pace: Pace::Walk });
                a.t = 0.0;
            }
        } else if q.crowded > 0.5 && k < 0.5 {
            self.utter_at(a, n.by, &Topic::Hush, 0.7);
        }
    }

    /// The spot near here where one would be least looked at.
    pub(super) fn hideaway(&mut self, a: &Live, from: Vec3) -> Option<Vec3> {
        let store = self.store.clone();
        let eyes: Vec<Vec3> = self.near(from, 46.0).filter(|q| q.id != a.id && matches!(q.kind, Being::Person | Being::You)).map(|q| q.eye).collect();
        let mut best: Option<(f32, Vec3)> = None;
        for k in 0..18 {
            let w = (k as f32 + self.rng.f32()) * 0.349 * 2.0;
            let r = 7.0 + (k % 6) as f32 * 6.5;
            let to = from + Vec3::new(w.cos(), 0.0, w.sin()) * r;
            let y = space::footing(&mut Reader::new(&store), to.x, from.y + 2.5, to.z).0;
            let Some(p) = self.space.beside(&store, Vec3::new(to.x, y, to.z), 1, |q| (q - to).length()) else { continue };
            let mut rd = Reader::new(&store);
            let seen = eyes.iter().filter(|e| (**e - p).length() < 30.0).map(|e| space::sight(&mut rd, *e, p + Vec3::Y * 1.2) * (1.0 - (*e - p).length() / 34.0)).sum::<f32>();
            // back to a wall, or among trees
            let cover = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().filter(|d| space::sight(&mut rd, p + Vec3::Y, p + Vec3::Y + Vec3::new(d.0, 0.0, d.1) * 2.0) < 0.5).count() as f32;
            let v = -seen * 2.0 + cover.min(2.0) * 0.4 - r * 0.012 + self.rng.f32() * 0.3;
            if best.is_none_or(|b| v > b.0) {
                best = Some((v, p));
            }
        }
        best.map(|b| b.1).filter(|q| self.handy(a, *q, 6000))
    }

    /// Somebody is standing too near. A step or two puts it right, and is not remarked on.
    pub(super) fn give_room(&mut self, a: &mut Live) -> bool {
        let Some(o) = a.elbow.take() else { return false };
        if a.anchored || a.chat.is_some() || !a.react.is_none() {
            return false;
        }
        let me = a.pos;
        let away = Vec3::new(me.x - o.x, 0.0, me.z - o.z).normalize_or(dir_of(a.yaw));
        let others: Vec<Vec3> = self.near(me, 6.0).filter(|s| s.id != a.id && !s.kept).map(|s| s.pos).collect();
        let to = me + away * a.rng.range(1.1, 2.2);
        let q = self.step_off(to, 2, |q| (q - to).length() * 0.6 - others.iter().map(|p| (*p - q).length().min(3.0)).fold(3.0, f32::min));
        let store = self.store.clone();
        let Some(q) = q.filter(|q| others.iter().all(|p| (*p - *q).length() > (*p - me).length().min(1.2)) && !space::parted(&mut Reader::new(&store), me, *q)) else { return false };
        a.act = Act::None;
        a.plan.push_front(Step::Go { to: q, ok: 0.3, pace: Pace::Stroll });
        a.t = 0.0;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;

    fn like(s: &mut Society, id: Id, tags: &[&str], extra: f32) {
        let p = s.p_mut(id);
        p.tags = tags.iter().map(|t| t.to_string()).collect();
        let mut ph = (*p.pheno()).clone();
        ph.temper.extra = extra;
        (ph.temper.bond, ph.temper.agree, ph.temper.neuro, ph.temper.self_control, ph.temper.passion) = (0.0, 0.0, 0.0, 0.0, 0.0);
        p.pheno = Some(std::sync::Arc::new(ph));
    }

    #[test]
    fn some_tire_of_people_sooner_than_others() {
        let mut s = world(5);
        let teen = (20..9000).find(|i| s.p(*i).alive() && (14.0..18.0).contains(&s.p(*i).age(&s.clock))).expect("somebody of fifteen");
        let man = (20..9000).find(|i| s.p(*i).alive() && !s.p(*i).made() && (30.0..50.0).contains(&s.p(*i).age(&s.clock))).expect("somebody grown");
        like(&mut s, teen, &["goth", "gloomy"], -1.0);
        like(&mut s, man, &["life of the party", "outgoing"], 1.0);
        let (a, b) = (s.social(teen), s.social(man));
        assert!(a.fill > b.fill * 5.0, "{} against {}", a.fill, b.fill);
        assert!(b.pine > a.pine * 3.0 && b.loud > 0.5 && a.loud < 0.4 && a.room > b.room);
        // an hour among strangers
        for (id, gone) in [(teen, true), (man, false)] {
            s.p_mut(id).crowded = 0.0;
            let l = s.lots.keys().copied().find(|l| s.present(*l).filter(|x| !s.p(*x).made() && s.p(id).tie(*x).is_none()).count() > 4);
            let Some(l) = l else { continue };
            s.mixed(id, Goal::Drinkup, Some(l), 1.5);
            assert_eq!(s.p(id).crowded > 0.6, gone, "{}", s.p(id).crowded);
            s.mixed(id, Goal::Rest, None, 3.0);
            assert!(s.p(id).crowded < 0.35, "and a while alone puts it right: {}", s.p(id).crowded);
        }
    }

    /// A day with nobody in it. One of them is heard in the next street; the other has never
    /// felt better.
    #[test]
    fn a_day_alone() {
        let mut heard = vec![];
        for (tags, extra) in [(&["life of the party", "outgoing", "impulsive"][..], 1.2), (&["loner", "goth", "gloomy", "reserved"][..], -1.2)] {
            let mut st = Stage::new(world(5), super::super::ropes::tests::floor());
            let c = st.soc.clock;
            let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && p.body.gait() > 0.9 && !p.role.law() && p.role != Role::Stock }).expect("somebody");
            like(&mut st.soc, id, tags, extra);
            let mut a = Live::new(id, Vec3::new(5.5, 64.0, 5.5), 0.0, 1.65, 7);
            a.alone = 24.0;
            st.live.push(Some(Box::new(a)));
            st.at.insert(id, 0);
            st.soc.live.insert(id);
            st.soc.p_mut(id).need = Needs { food: 0.9, water: 0.9, company: 0.9, ..Default::default() };
            st.you.pos = Vec3::new(5.0, 64.0, 60.0);
            // the day itself goes by out of sight
            let pine = st.soc.social(id).pine;
            let mut k = [1.0; 10];
            k[5] = pine;
            st.soc.p_mut(id).need.drain(24.0, &k);
            let left = st.soc.p(id).need.company;
            st.soc.p_mut(id).need = Needs { food: 0.9, water: 0.9, company: left, ..Default::default() };
            let mut loud = 0;
            // (all along: whatever news comes in at the end of it is another matter)
            let mut low = 0.0;
            for _ in 0..2400 {
                st.tick(0.05);
                low += (st.get(id).map_or(0.0, |a| a.heat.sadness) + st.soc.p(id).mood.sadness) / 2400.0;
                loud += st.events.drain(..).filter(|e| matches!(e, Event::Say { who, loud, .. } if *who == id && *loud > 0.85)).count();
            }
            heard.push((left, loud, low));
        }
        assert!(heard[0].0 < 0.05 && heard[1].0 > heard[0].0 + 0.2, "a day alone costs the one more than the other: {heard:?}");
        assert!(heard[0].1 >= 3 && heard[1].1 == 0, "who calls out? {heard:?}");
        assert!(heard[0].2 > heard[1].2 * 1.5, "and who minds? {heard:?}");
    }
}
