//! What people have come to think of those who were made; and what those have come to expect of people.
//!
//! Where somebody grew up, and what they are like, says how they begin: to one of them a thing that says good morning is somebody, and
//! to another it is a thing that says good morning (`clockwork::regard`). What has happened to them since is added to that
//! (`Person::stand`). One of these held the roof up. One of them has the apron that used to be theirs. Somebody took the arms off one in
//! the street, and it begged. A neighbour will not hear a word against hers.
//!
//! Nothing decides that anybody is to think anything. It comes of what they have seen and been told ([`moved_by`]), of whoever they have
//! about the house ([`Society::sleeps_on_it`]), and of whom they talk to, for an opinion goes from one to the other as far as the one
//! listens to the other ([`Society::of_one_mind`]). What nothing has touched for a long time wears off, and they are as they were.
//!
//! It is nought for everybody who has never had to do with one, and then nothing about them is any different for it.
//!
//! And the other way about: one that has been sold twice and dropped once has its own idea of what to expect of somebody who smiles at it
//! ([`of_people`]).

use super::person::*;
use super::society::Society;
use crate::time::DAY;

/// (Whoever has never had to do with one has nothing written down about it.)
pub fn nought(v: &f32) -> bool {
    *v == 0.0
}
/// Is that one of those who were made?
fn made(s: &Society, i: Id) -> bool {
    i > PLAYER && (i as usize) < s.people.len() && s.p(i).made()
}

/// How far it moves somebody to have seen that, or to have been told of it: towards thinking of all of them as somebody, above nought, or
/// as a thing that one had better keep an eye on, below it. Nothing at all, if none of them had anything to do with it.
pub fn moved_by(s: &Society, who: Id, m: &Memory) -> f32 {
    let (by, to) = (made(s, m.by), made(s, m.to));
    if !by && !to || who <= PLAYER || made(s, who) {
        return 0.0;
    }
    let q = s.p(who);
    let ph = q.nature();
    let t = &ph.temper;
    let (feel, tell) = m.act.weigh();
    let care = q.tie(m.to).map_or(0.0, |t| t.like.max(0.0));
    let mut x = 0.0;
    if by && m.by != who {
        // what one of them has done is put down to all of them, and the bad of it sooner than the good. To themselves, or to somebody
        // whom they are fond of: that settles it
        x += 0.16 * feel * if feel < 0.0 { 1.4 } else { 1.0 } * if m.to == who { 2.0 } else { 1.0 + care };
    }
    if to && m.by != who && feel < -0.2 {
        // and what is done to one of them: there are those who hear somebody scream, and those who hear a noise
        x += 0.22 * -feel * (t.empathy + 0.4 * care - 0.42).clamp(-0.25, 0.7);
    }
    // (a plate that has been brought is not a life that has been saved; and the tenth plate is a Tuesday)
    x * m.sure * (0.4 + 0.6 * tell) * news_in(q, m)
}
/// How much there still is in it that is new: 1 the first time that has been done, by the same hands to the same one, and less every time after.
pub fn news_in(q: &Person, m: &Memory) -> f32 {
    let before = q.memory.iter().filter(|o| o.act == m.act && o.by == m.by && o.to == m.to && (90.0..12.0 * DAY).contains(&(m.when - o.when))).count();
    1.0 / (1.0 + 2.0 * before as f32)
}

/// What somebody would come to think of all of them who knew so many of them so well (`n`: all of that together), and liked them so much, if it
/// went on like that for good. (It is not nothing, only to have known one: they are not what one was told. And somebody whom one has seen
/// twice is no reason to think anything.)
pub fn in_the_long_run(n: f32, like: f32) -> f32 {
    ((1.1 * like * (1.0 - (-2.2 * n).exp())) + 0.06 * n.min(2.0)).clamp(-0.8, 0.8)
}

/// What one of those who were made has come to expect of people, going by all of those that it knows: -1 the worst .. 1 the best, and nought
/// for whoever has not been anywhere yet.
pub fn of_people(s: &Society, it: Id) -> f32 {
    let (mut sum, mut n) = (0.0, 0.0);
    for t in s.p(it).ties.iter().filter(|t| t.who > PLAYER && !made(s, t.who)) {
        sum += t.known * (0.5 * t.like + 0.5 * t.trust - 0.5 * t.fear);
        n += t.known;
    }
    if n < 0.15 { 0.0 } else { (1.6 * sum / n).clamp(-1.0, 1.0) }
}

/// What it was that has done the most to make somebody think of them as they do: the liveliest thing that they remember one of them by.
pub fn because(s: &Society, who: Id) -> Option<&Memory> {
    let now = s.clock.t;
    let up = s.p(who).stand > 0.0;
    s.p(who).memory.iter().map(|m| (moved_by(s, who, m), m)).filter(|x| x.0.abs() > 0.03 && (x.0 > 0.0) == up).max_by(|a, b| (a.0.abs() * a.1.vivid(now)).total_cmp(&(b.0.abs() * b.1.vivid(now)))).map(|x| x.1)
}

impl Society {
    /// That has come to somebody's ears, or they were there.
    pub(super) fn thinks_of_them(&mut self, who: Id, m: &Memory) {
        // (what it does to the hair on their neck is another matter: `outlook`)
        self.shaken_by(who, m);
        let x = moved_by(self, who, m);
        if x != 0.0 {
            let open = self.p(who).nature().temper.open;
            let q = self.p_mut(who);
            // (whoever is sure already is harder to move)
            q.stand = (q.stand + x * (0.6 + 0.8 * open) * (1.0 - 0.5 * q.stand.abs())).clamp(-1.0, 1.0);
        }
    }
    /// Two people have been talking, and one of them thinks more of those than the other, or less. Each comes some way towards the other: as far
    /// as they listen to them, and as far as they are given to agreeing. If neither has ever thought about it, neither does now.
    pub(super) fn of_one_mind(&mut self, a: Id, b: Id, k: f32) {
        // (and what one of them is afraid of the other one has had described to them)
        self.fear_is_catching(a, b, k);
        let (x, y) = (self.p(a).stand, self.p(b).stand);
        if (x - y).abs() < 0.02 || self.p(a).made() || self.p(b).made() {
            return;
        }
        for (i, j, to) in [(a, b, y), (b, a, x)] {
            let q = self.p(i);
            let agree = q.nature().temper.agree;
            let heeds = q.tie(j).map_or(0.15, |t| 0.3 + 0.45 * t.trust + 0.25 * t.like).clamp(0.0, 1.0);
            let q = self.p_mut(i);
            q.stand += (to - q.stand) * (k * heeds * (0.6 + 0.8 * agree)).clamp(0.0, 0.5);
        }
    }
    /// At night. Whoever has one of them about gets used to it, one way or the other, and children sooner than anybody; and an opinion that
    /// nothing has touched for a while is worth a little less with every day.
    pub(super) fn sleeps_on_it(&mut self, id: Id) {
        let q = self.p(id);
        if id <= PLAYER || q.made() || !q.alive() {
            return;
        }
        let (mut sum, mut n) = (0.0, 0.0);
        for t in q.ties.iter().filter(|t| t.known > 0.12 && made(self, t.who)) {
            sum += t.known * t.like;
            n += t.known;
        }
        if n == 0.0 && q.stand == 0.0 {
            return;
        }
        let small = q.age(&self.clock) < 14.0;
        let (to, k) = if n > 0.0 { (in_the_long_run(n, sum / n), if small { 0.08 } else { 0.04 }) } else { (0.0, 0.008) };
        let q = self.p_mut(id);
        q.stand += (to - q.stand) * k;
        if n == 0.0 && q.stand.abs() < 0.004 {
            q.stand = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::clockwork::regard;
    use super::super::coax::lean;
    use super::super::made::tests::{corner, one};
    use super::super::society::tests::world;
    use super::*;
    use crate::droid::Class;
    use crate::time::DAY;

    fn grown(s: &Society, n: usize, near: Id) -> Vec<Id> {
        let c = s.clock;
        s.people.iter().skip(20).filter(|p| p.alive() && !p.made() && p.adult(&c) && p.town == s.p(near).town && p.role != Role::Stock && p.stand == 0.0 && p.outlook.is_none()).take(n).map(|p| p.id).collect()
    }
    fn heart(s: &mut Society, id: Id, empathy: f32) {
        s.p_mut(id).pheno();
        std::sync::Arc::make_mut(s.p_mut(id).pheno.as_mut().expect("a nature")).temper.empathy = empathy;
    }
    fn seen(s: &Society, act: Deed, by: Id, to: Id) -> Memory {
        Memory { when: s.clock.t, act, by, to, place: s.p(to.max(by)).town, feel: act.weigh().0, sure: 1.0, from: 0, note: String::new() }
    }

    /// One of them has saved somebody's child: that is told, and whoever hears of it thinks better of all of them. One of them has struck
    /// somebody: that is told as well. And what is done to one of them moves whoever has it in them to be moved, and nobody else.
    #[test]
    fn what_they_see_changes_what_they_think() {
        let mut s = world(5);
        let it = one(&mut s, Class::Nandroid);
        let v = grown(&s, 6, it);
        let (a, b, c, d, soft, hard) = (v[0], v[1], v[2], v[3], v[4], v[5]);
        assert!(v.iter().all(|i| s.p(*i).stand == 0.0), "nobody has had to do with one yet");
        let warm = |s: &Society, i: Id| regard(s, i, None).0;
        let was = [warm(&s, a), warm(&s, b)];
        let m = seen(&s, Deed::Saved, it, d);
        s.hear(a, &m, d);
        let m = seen(&s, Deed::Hit, it, d);
        s.hear(b, &m, d);
        assert!(s.p(a).stand > 0.05 && warm(&s, a) > was[0] + 0.03, "{}", s.p(a).stand);
        assert!(s.p(b).stand < -0.05 && warm(&s, b) < was[1] - 0.03, "{}", s.p(b).stand);
        assert!(because(&s, a).is_some_and(|m| m.act == Deed::Saved) && because(&s, b).is_some_and(|m| m.act == Deed::Hit));
        // that somebody has struck somebody has nothing to do with it
        let m = seen(&s, Deed::Hit, c, d);
        s.hear(a, &m, d);
        let at = s.p(a).stand;
        s.hear(a, &m, d);
        assert_eq!(s.p(a).stand, at);
        // it begged, and somebody took its arms
        (heart(&mut s, soft, 0.9), heart(&mut s, hard, 0.1));
        let m = seen(&s, Deed::Unlimbed, c, it);
        (s.hear(soft, &m, c), s.hear(hard, &m, c));
        assert!(s.p(soft).stand > 0.015 && s.p(hard).stand <= 0.0, "{} {}", s.p(soft).stand, s.p(hard).stand);
    }

    /// An opinion goes from one to the other, as far as they listen to one another; and where nobody has one there is none.
    #[test]
    fn an_opinion_goes_round() {
        let mut s = world(5);
        let it = one(&mut s, Class::Basic);
        let v = grown(&s, 4, it);
        let now = s.clock.t;
        for (i, j) in [(v[0], v[1]), (v[1], v[0])] {
            let t = s.p_mut(i).tie_mut(j, now);
            (t.trust, t.like, t.known) = (0.8, 0.6, 0.8);
        }
        s.p_mut(v[0]).stand = 0.7;
        for _ in 0..12 {
            s.of_one_mind(v[0], v[1], 0.06);
            s.of_one_mind(v[2], v[3], 0.06);
        }
        let (x, y) = (s.p(v[0]).stand, s.p(v[1]).stand);
        assert!(y > 0.12 && x < 0.7 && x > y, "{x} {y}");
        assert!(s.p(v[2]).stand == 0.0 && s.p(v[3]).stand == 0.0);
        // to somebody whom one does not trust an inch one does not listen
        s.p_mut(v[2]).stand = 0.7;
        let t = s.p_mut(v[3]).tie_mut(v[2], now);
        (t.trust, t.like) = (-0.8, -0.8);
        (0..12).for_each(|_| s.of_one_mind(v[2], v[3], 0.06));
        assert!(s.p(v[3]).stand < 0.02);
        // and what nothing touches wears off
        s.p_mut(v[3]).stand = 0.5;
        s.p_mut(v[3]).ties.clear();
        for _ in 0..90 { s.sleeps_on_it(v[3]) }
        assert!((0.15..0.4).contains(&s.p(v[3]).stand), "{}", s.p(v[3]).stand);
    }

    /// Five weeks of it. Where there are none, nobody has come to think anything of them; where there are some, people differ, and whoever is
    /// fond of theirs thinks better of all of them.
    #[test]
    fn a_town_makes_up_its_mind() {
        let mut s = corner();
        let to = s.clock.t + 16.0 * DAY;
        s.advance(to);
        let has = |s: &Society, p: &Person| p.ties.iter().any(|t| t.known > 0.12 && t.who > PLAYER && s.p(t.who).made());
        let v: Vec<f32> = s.people.iter().skip(2).filter(|p| p.alive() && !p.made() && has(&s, p)).map(|p| p.stand).collect();
        let (up, down) = (v.iter().filter(|x| **x > 0.08).count(), v.iter().filter(|x| **x < -0.04).count());
        // (a new world has years of it behind it, `outlook`: whoever has one about has mostly come to think better of all of them than somebody who has only ever
        // been told of them. How much better is as different as they are; and there are those who think worse)
        let mut w = v.clone();
        w.sort_by(f32::total_cmp);
        let (low, high) = (w[w.len() / 10], w[w.len() * 9 / 10]);
        eprintln!("{} who know one: {up} think better of them for it, {down} worse; mean {:.3}, a tenth below {low:.3}, a tenth above {high:.3}", v.len(), v.iter().sum::<f32>() / v.len().max(1) as f32);
        assert!(v.len() > 60 && up > 10 && down > 0 && high > low + 0.15 && v.iter().all(|x| x.abs() <= 1.0));
        let fond = |s: &Society, p: &Person, lo: f32, hi: f32| p.ties.iter().any(|t| t.known > 0.4 && t.who > PLAYER && s.p(t.who).made() && (lo..hi).contains(&t.like));
        let mean = |lo: f32, hi: f32| { let v: Vec<f32> = s.people.iter().skip(2).filter(|p| p.alive() && !p.made() && fond(&s, p, lo, hi)).map(|p| p.stand).collect(); v.iter().sum::<f32>() / v.len().max(1) as f32 };
        assert!(mean(0.3, 1.1) > mean(-1.1, 0.0) + 0.05, "{} {}", mean(0.3, 1.1), mean(-1.1, 0.0));
    }

    /// One that has been well treated goes along with somebody whom it has never seen sooner than one that has not.
    #[test]
    fn it_expects_of_a_stranger_what_it_has_had_from_people() {
        let mut s = world(5);
        let it = one(&mut s, Class::Nandroid);
        let v = grown(&s, 5, it);
        let now = s.clock.t;
        assert_eq!(of_people(&s, it), 0.0);
        let mut at = vec![];
        for x in [0.7f32, -0.7] {
            for i in &v {
                let t = s.p_mut(it).tie_mut(*i, now);
                (t.like, t.trust, t.known) = (x, x, 0.6);
            }
            at.push((of_people(&s, it), lean(&s, it, PLAYER).expect("one of them").odds));
        }
        assert!(at[0].0 > 0.6 && at[1].0 < -0.6 && at[0].1 > at[1].1 + 0.1, "{at:?}");
    }
}
