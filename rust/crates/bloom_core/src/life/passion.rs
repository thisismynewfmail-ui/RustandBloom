//! Feelings too big to keep in, and what the whole of somebody does about them.
//!
//! Everybody feels everything; the face and the way they stand say so all the time (`anim::
//! affect`). Now and then one of the feelings is stronger than whoever is having it, and
//! then it gets out: a leap, a stamp, both hands over the face, down on hands and knees in
//! the road. How strong that has to be is a matter of character, of who is looking, and of
//! the ways of one's own people.

use super::live::*;
use super::person::*;
use super::stage::*;
use super::talk::{Say, Topic};
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::mood::Mood;

/// One way a feeling can get out.
pub struct Show {
    /// which of `Mood::NAMES`
    pub feel: &'static str,
    /// how strongly it must be felt by somebody neither reserved nor given to display
    pub least: f32,
    pub act: Act,
    pub stance: Stance,
    /// seconds, least and most
    pub secs: (f32, f32),
    /// 0 done alone .. 1 done for an audience; a half, either
    pub seen: f32,
    /// what is said along with it, if anything, and how loudly
    pub say: f32,
    /// could be done sitting down, or with something in hand
    pub small: bool,
}
const fn w(feel: &'static str, least: f32, act: Act, stance: Stance, secs: (f32, f32), seen: f32, say: f32, small: bool) -> Show {
    Show { feel, least, act, stance, secs, seen, say, small }
}
use Stance::{Crawl, Crouch, Floor, Kneel, Side, Stand};

/// The whole repertoire, from a tapping foot to the end of the world. To give people a new
/// way of showing something, add a line (and a clip in `anim::clip`, if it wants one).
pub const SHOWS: &[Show] = &[
    // ---- glad
    w("joy", 0.42, Act::Bounce, Stand, (1.6, 3.4), 0.6, 0.3, false),
    w("joy", 0.50, Act::Clap, Stand, (1.4, 2.8), 0.8, 0.4, true),
    w("joy", 0.52, Act::Laugh, Stand, (1.8, 3.6), 0.8, 0.5, true),
    w("joy", 0.58, Act::FistPump, Stand, (1.0, 1.0), 0.5, 0.5, false),
    w("joy", 0.66, Act::Twirl, Stand, (1.5, 3.0), 0.4, 0.4, false),
    w("joy", 0.70, Act::Cheer, Stand, (2.0, 4.0), 0.8, 0.9, false),
    w("joy", 0.78, Act::Leap, Stand, (2.3, 4.7), 0.6, 1.0, false),
    // ---- in love
    w("love", 0.45, Act::Coy, Stand, (3.0, 6.0), 0.9, 0.0, false),
    w("love", 0.50, Act::FixHair, Stand, (2.0, 2.0), 0.9, 0.0, true),
    w("love", 0.62, Act::Swoon, Stand, (3.4, 7.0), 0.3, 0.3, true),
    w("love", 0.82, Act::Twirl, Stand, (1.5, 3.0), 0.2, 0.3, false),
    // ---- proud
    w("pride", 0.46, Act::Preen, Stand, (4.0, 8.0), 0.8, 0.3, false),
    w("pride", 0.74, Act::FistPump, Stand, (1.0, 1.0), 0.5, 0.6, false),
    // ---- sad
    w("sadness", 0.38, Act::Sigh, Stand, (2.8, 2.8), 0.4, 0.0, true),
    w("sadness", 0.46, Act::Droop, Stand, (5.0, 12.0), 0.4, 0.0, false),
    w("sadness", 0.52, Act::HugSelf, Floor, (8.0, 18.0), 0.2, 0.0, false),
    w("sadness", 0.56, Act::WipeTears, Stand, (2.4, 2.4), 0.4, 0.0, true),
    w("sadness", 0.66, Act::Cry, Stand, (4.0, 9.0), 0.3, 0.4, true),
    w("sadness", 0.76, Act::HoldHead, Floor, (6.0, 12.0), 0.2, 0.2, false),
    w("sadness", 0.88, Act::Despair, Crawl, (7.0, 13.0), 0.3, 0.7, false),
    w("sadness", 0.92, Act::HugSelf, Side, (9.0, 18.0), 0.1, 0.0, false),
    // ---- bereaved
    w("grief", 0.40, Act::Droop, Stand, (5.0, 11.0), 0.4, 0.0, false),
    w("grief", 0.52, Act::Cry, Kneel, (6.0, 12.0), 0.4, 0.5, false),
    w("grief", 0.66, Act::Wail, Kneel, (5.0, 10.0), 0.5, 1.0, false),
    w("grief", 0.74, Act::Despair, Crawl, (8.0, 16.0), 0.4, 0.9, false),
    // ---- angry
    w("anger", 0.36, Act::Tap, Stand, (2.4, 5.0), 0.7, 0.3, false),
    w("anger", 0.44, Act::Fume, Stand, (2.0, 4.0), 0.6, 0.3, true),
    w("anger", 0.52, Act::KickDirt, Stand, (1.3, 1.3), 0.4, 0.4, false),
    w("anger", 0.64, Act::Stomp, Stand, (2.0, 4.0), 0.6, 0.8, false),
    w("anger", 0.76, Act::Rage, Stand, (2.2, 5.0), 0.7, 1.0, false),
    w("anger", 0.84, Act::TearHair, Stand, (2.0, 4.0), 0.4, 1.0, false),
    // ---- afraid
    w("fear", 0.34, Act::BiteNails, Stand, (3.0, 6.0), 0.5, 0.0, true),
    w("fear", 0.44, Act::HugSelf, Stand, (4.0, 8.0), 0.5, 0.2, true),
    w("fear", 0.58, Act::Tremble, Stand, (3.0, 7.0), 0.5, 0.3, true),
    w("fear", 0.68, Act::BackOff, Stand, (2.0, 4.0), 0.9, 0.7, false),
    w("fear", 0.76, Act::Cower, Crouch, (4.0, 8.0), 0.5, 0.7, false),
    w("fear", 0.88, Act::Rock, Floor, (8.0, 16.0), 0.3, 0.4, false),
    // ---- revolted
    w("disgust", 0.36, Act::WaveOff, Stand, (1.8, 2.7), 0.7, 0.5, true),
    w("disgust", 0.66, Act::Retch, Stand, (2.4, 4.0), 0.4, 0.2, false),
    // ---- taken by surprise
    w("surprise", 0.64, Act::Gasp, Stand, (1.6, 1.6), 0.6, 0.4, true),
    // ---- ashamed
    w("shame", 0.36, Act::Fidget, Stand, (3.0, 6.0), 0.8, 0.0, true),
    w("shame", 0.58, Act::HideFace, Stand, (3.4, 7.0), 0.9, 0.3, true),
    w("shame", 0.84, Act::HideFace, Kneel, (5.0, 9.0), 0.7, 0.4, false),
    // ---- hurt
    w("pain", 0.62, Act::HoldHead, Kneel, (3.0, 6.0), 0.5, 0.7, false),
    // ---- bored
    w("boredom", 0.34, Act::Slouch, Stand, (6.0, 14.0), 0.5, 0.0, false),
    w("boredom", 0.42, Act::Tap, Stand, (2.4, 6.0), 0.5, 0.0, false),
    w("boredom", 0.46, Act::Sigh, Stand, (2.8, 2.8), 0.4, 0.3, true),
    w("boredom", 0.56, Act::Yawn, Stand, (2.8, 2.8), 0.4, 0.0, true),
    w("boredom", 0.70, Act::HugSelf, Floor, (8.0, 20.0), 0.3, 0.0, false),
];

/// How much peoples let show in the street, 0 nothing .. 1 all of it.
pub fn manners(culture: u8) -> f32 {
    match culture { 0 => 0.60, 1 => 0.34, 2 => 0.58, 3 => 0.40, 4 => 0.38, 5 => 0.24, 6 => 0.55, 7 => 0.72, 8 => 0.66, _ => 0.45 }
}

/// What is felt at this instant, over what is felt in general.
pub fn felt(p: &Person, heat: &Mood) -> Mood {
    let mut m = p.mood;
    for n in Mood::NAMES {
        let (v, h) = (p.mood.get(n) * 0.72, heat.get(n));
        m.add(n, v + h * (1.0 - v * 0.5) - m.get(n));
    }
    m
}

impl Stage {
    /// Does something get the better of them? Then the next few seconds belong to it.
    pub(super) fn overflow(&mut self, a: &mut Live, secs: f32) {
        a.show_t -= secs;
        if a.show_t > 0.0 || !a.react.is_none() || a.chat.is_some() || a.busy_with_you || a.posed || matches!(a.stance, Stance::Swim | Stance::Climb | Stance::Fall | Stance::Hang | Stance::Held | Stance::Down | Stance::Lie | Stance::Side) || !a.touch.ground && !a.anchored {
            return;
        }
        let ph = self.soc.p_mut(a.id).pheno();
        let t = &ph.temper;
        let p = self.soc.p(a.id);
        let m = felt(p, &a.heat);
        let has = |s: &str| p.has_tag(s) as u8 as f32;
        let age = p.age(&self.soc.clock);
        // how near the surface they keep it
        let open = (0.5 + 0.12 * t.extra + 0.10 * t.neuro - 0.16 * t.self_control + 0.08 * t.passion + (manners(p.culture) - 0.5) * 0.45 + 0.12 * has("impulsive") + 0.10 * has("romantic") + 0.12 * has("life of the party") - 0.12 * has("disciplined") - 0.14 * has("reserved") - 0.08 * has("shy") + if age < 12.0 { 0.35 } else if age < 19.0 { 0.10 } else { 0.0 }).clamp(0.05, 1.15);
        let seen = a.alone <= 0.0;
        let (sat, busy) = (a.anchored, !matches!(a.plan.front(), Some(Step::Stay(Stay::Mill | Stay::Still | Stay::Watch | Stay::Mourn | Stay::Alone | Stay::Outside | Stay::Hide | Stay::Seat | Stay::Dance | Stay::Play) | Step::Wait(_) | Step::Go { .. }) | None));
        let walking = a.vel.length() > 0.5;
        let mut v: Vec<(usize, f32)> = vec![];
        for (i, s) in SHOWS.iter().enumerate() {
            let x = m.get(s.feel);
            let least = s.least + (0.5 - open) * 0.34 + if walking { 0.10 } else { 0.0 } + if busy { 0.14 } else { 0.0 };
            if x < least || (sat || busy) && !s.small || self.soc.cold > 0.9 && s.stance == Side {
                continue;
            }
            // the bigger the better, once it has gone far enough for it
            let fits = 1.0 - (s.seen - if seen { 0.75 } else { 0.2 }).abs() * 0.9;
            v.push((i, (0.4 + s.least * 2.0 + (x - least) * 2.0) * fits.max(0.1)));
        }
        if v.is_empty() {
            a.show_t = a.rng.range(1.5, 4.0);
            return;
        }
        let k: Vec<f32> = v.iter().map(|x| x.1).collect();
        let (i, _) = v[a.rng.weighted(&k)];
        let s = &SHOWS[i];
        let x = m.get(s.feel);
        let secs = a.rng.range(s.secs.0, s.secs.1);
        // a while before the next. Less, the worse it is
        a.show_t = secs + a.rng.range(9.0, 34.0) * (1.55 - x) * (1.4 - 0.6 * open);
        a.halt();
        a.act = Act::None;
        a.plan.push_front(if sat || busy { Step::Do { act: s.act, secs, at: None } } else { Step::Show { act: s.act, stance: s.stance, secs } });
        a.t = 0.0;
        if a.say.is_none() && s.say > 0.0 && a.rng.chance(0.35 + 0.4 * s.say) {
            self.utter_at(a, 0, &Topic::Burst(s.feel, x > 0.7), 0.25 + 0.85 * s.say * (0.5 + 0.6 * open));
        }
        // and what comes out before there are any words for it
        let at = a.eye();
        let loud = 0.25 + 0.5 * open * x;
        match s.act {
            Act::Cry | Act::Wail | Act::Despair => self.events.push(Event::Sound { name: "sob", at, loud }),
            Act::Laugh => self.events.push(Event::Sound { name: "laugh", at, loud }),
            Act::Gasp => self.events.push(Event::Sound { name: "gasp", at, loud }),
            _ => {}
        }
        if s.feel == "grief" && s.say > 0.8 || s.act == Act::Despair {
            // it is heard, and people look round
            self.noises.push(Noise { at: a.pos, loud: 7.0, by: a.id, dire: false, plea: Plea::None });
        }
        // it helps a little, to have let it out
        a.heat.add(s.feel, -0.10);
    }

    /// What anybody nearby makes of somebody in that state: a hand on the shoulder from
    /// those who care, and a wide berth from those who do not.
    pub(super) fn moved_by(&mut self, a: &mut Live) {
        if a.chat.is_some() || !a.react.is_none() || a.anchored || matches!(a.plan.front(), Some(Step::Near { .. } | Step::Do { .. } | Step::Show { .. })) {
            return;
        }
        let me = a.pos;
        let v: Vec<Id> = self.near(me, 7.0).filter(|s| s.id != a.id && s.kind == Being::Person && !s.down).map(|s| s.id).filter(|i| a.seen.iter().any(|q| q.id == *i && q.sure > 0.5 && q.t < 1.0)).collect();
        for w in v {
            let Some(l) = self.get(w) else { continue };
            let act = l.act;
            let sad = matches!(act, Act::Despair | Act::Wail | Act::Cry | Act::HoldHead) || matches!(act, Act::Tremble | Act::Rock | Act::Cower | Act::HugSelf) && l.react.is_none();
            if !sad || a.met.get(&w).is_some_and(|t| self.soc.clock.t - t < 30.0) {
                continue;
            }
            let ph = self.soc.p_mut(a.id).pheno();
            let like = self.soc.p(a.id).tie(w).map_or(0.0, |t| t.like + t.love);
            // (of whoever was made it gets as far as their face lets it, and as far as anybody takes them for somebody: `outlook`)
            let out = self.soc.gets_through(w, a.id);
            let will = (0.10 + 0.20 * ph.temper.empathy + 0.75 * like + 0.18 * self.soc.p(a.id).has_tag("caring") as u8 as f32) * out - 0.4 * self.soc.p(a.id).crowded;
            let now = self.soc.clock.t;
            a.met.insert(w, now);
            a.feel("sadness", 0.12 * (1.0 + ph.temper.empathy).max(0.2) * out);
            if a.rng.f32() < will {
                let at = self.shade(w).map(|s| s.pos + shoulder());
                a.plan.push_front(Step::Do { act: Act::HoldHands, secs: 4.5, at });
                a.plan.push_front(Step::Near { who: w, gap: 0.85, pace: Pace::Walk });
                a.t = 0.0;
                // (whoever knows them knows what it is about, when it is about that)
                let sore = super::after::worst(self.soc.p(w), now).is_some_and(|d| d.0 > 0.12) && self.soc.p(a.id).tie(w).is_some_and(|t| t.known > 0.2) && self.soc.p(a.id).adult(&self.soc.clock);
                self.utter_at(a, w, &if sore { Topic::Arms(Say::Console, String::new()) } else { Topic::Comfort }, 0.45);
                if !sore {
                    self.soc.solace(w, a.id, 0.03);
                }
                let q = self.soc.p_mut(w);
                q.mood.sadness *= 0.85;
                q.mood.grief *= 0.93;
                q.need.company = (q.need.company + 0.12).min(1.0);
                let t = q.tie_mut(a.id, now);
                t.like = (t.like + 0.05).min(1.0);
            }
            return;
        }
    }
}

/// Where a hand goes on somebody who is down on the ground.
fn shoulder() -> glam::Vec3 {
    glam::Vec3::Y * 0.75
}

#[cfg(test)]
mod tests {
    use super::*;

    /// There is something for every feeling, mild and strong, and all of it can be done.
    #[test]
    fn a_way_out_for_every_feeling() {
        for n in Mood::NAMES {
            let v: Vec<&Show> = SHOWS.iter().filter(|s| s.feel == *n).collect();
            assert!(!v.is_empty(), "nobody ever shows {n}");
        }
        for s in SHOWS {
            assert!(Mood::NAMES.contains(&s.feel), "there is no such feeling as {}", s.feel);
            assert!(s.act.clip().is_some() && s.secs.0 <= s.secs.1 && (0.0..1.0).contains(&s.least), "{:?}", s.act);
        }
        for n in ["joy", "sadness", "anger", "fear"] {
            let v: Vec<f32> = SHOWS.iter().filter(|s| s.feel == n).map(|s| s.least).collect();
            assert!(v.len() >= 5 && v.iter().copied().fold(1.0, f32::min) < 0.45 && v.iter().copied().fold(0.0, f32::max) > 0.72, "{n}: {v:?}");
        }
        assert!(SHOWS.iter().any(|s| s.act == Act::Despair && s.stance == Stance::Crawl) && SHOWS.iter().any(|s| s.act == Act::Leap));
    }
}
