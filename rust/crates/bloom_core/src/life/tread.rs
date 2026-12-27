//! What one hears of them: through the soles of one's feet, through the wall, and at three in the morning.
//!
//! A loader is as heavy as a horse and goes on two legs. Whoever is awake has turned their head before it has come round the corner,
//! once, and then it is only that one again. Whoever is asleep on the ground floor is awake. And work does not stop at night
//! for somebody who does not sleep: next door there is a hammer going.
//!
//! Nobody is told to mind that. They have been got out of bed ([`Woken`]), and are short of sleep and of temper for it; and when that has
//! happened as often as somebody like them will put up with, they have a word about it, with whoever it belongs to: at their
//! counter, over the fence, or in writing, for those who would sooner not say it to anybody's face. What comes of that goes by who the
//! other one is, and what they are to each other. Some of them tell it to put its feet down slowly after dark; and there are those who say that
//! one can always shut the window. One that is nobody's is told so itself, and has to know what it thinks of that.
//!
//! In sight they hear it (`Stage::notice`), get up, and go over. Out of sight it is reckoned at midnight ([`Society::through_the_wall`],
//! [`Society::about_the_noise`]), and it comes to the same.
//!
//! The quiet ones make no noise at all. That is worth something, and it is why they cost what they do.

use super::clockwork::{regard, voice};
use super::estate::Place;
use super::live::*;
use super::pen::{Matter, Why};
use super::person::{Id, *};
use super::post::Spot;
use super::society::Society;
use super::stage::*;
use super::talk::cap;
use super::tidings::Tone;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::droid::{Berth, Droid, Go};
use crate::rng::{hash, Rng};
use crate::time::{DAY, HOUR};
use glam::Vec3;
use serde::{Deserialize, Serialize};

type Lines = &'static [&'static str];

/// Somebody has been got out of their sleep by one of them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Woken {
    pub by: Id,
    /// how many nights of it
    pub nights: u8,
    pub last: f64,
    /// and when they last said something about it
    #[serde(default)]
    pub said: f64,
}

/// How loud it goes, as `Noise` has it: by the weight that comes down, and by what it comes down on. Nought for whoever weighs no more than
/// people do.
pub fn tread_of(d: &Droid) -> f32 {
    let heavy = (d.mass() - 130.0).max(0.0).sqrt();
    heavy * match d.go() { Go::Walk | Go::Trot => 0.62, Go::Hop => 0.70, Go::Roll => 0.36, _ => 0.0 }
}
/// How loud some work is, by what one hears of it.
fn din_of(sound: &str) -> f32 {
    match sound { "hammer" => 9.0, "pick" => 8.5, "saw" => 7.5, "chop" => 7.0, "wood" => 5.5, "dig" => 4.0, "rattle" => 3.6, "servo" => 3.0, _ => 0.0 }
}

impl Society {
    /// How careful it is after dark, against making as much noise as it likes: by itself, for the sake of whoever may be asleep; and a good deal
    /// more so, if somebody has asked it to be.
    pub fn softly(&self, id: Id) -> f32 {
        let q = self.p(id);
        if !self.clock.is_night() {
            return 1.0;
        }
        let ph = q.nature();
        let t = &ph.temper;
        let kind = (0.5 * (t.agree + t.empathy) + 0.2 * (t.consc - 0.5) - 0.40).clamp(0.0, 0.6);
        (1.0 - 0.7 * kind) * if q.gist().is_some_and(|g| g.soft > self.clock.t) { 0.34 } else { 1.0 }
    }
    /// It has been asked to be quieter at night. That is a thing to say to somebody who has to do as they are told; and to one with a loose governor
    /// it is something that it has been asked.
    pub(super) fn asked_to_go_softly(&mut self, id: Id, days: f64) -> bool {
        let q = self.p(id);
        let Some(d) = q.droid.as_ref() else { return false };
        let ph = q.nature();
        let t = &ph.temper;
        if 0.55 * d.govern + 0.45 * t.agree + 0.35 * t.empathy < 0.52 {
            return false;
        }
        let till = self.clock.t + days * DAY;
        let g = self.p_mut(id).gist_mut();
        g.soft = g.soft.max(till);
        true
    }

    /// Somebody has been woken, and it was that one.
    pub(super) fn is_woken_by(&mut self, who: Id, by: Id) {
        let now = self.clock.t;
        let q = self.p_mut(who);
        q.need.sleep = (q.need.sleep - 0.10).max(0.0);
        q.mood.anger = (q.mood.anger + 0.12).min(1.0);
        q.woken = Some(match q.woken.filter(|w| w.by == by && now - w.last < 24.0 * DAY) {
            // (twice in one night is one night)
            Some(w) => Woken { nights: if now - w.last > 0.5 * DAY { w.nights.saturating_add(1) } else { w.nights }, last: now, ..w },
            None => Woken { by, nights: 1, last: now, said: 0.0 },
        });
    }
    /// Have they had as much of it as they will put up with? Then it is time that somebody was told: which of them it is, and whose.
    pub fn has_had_enough_of_it(&self, who: Id) -> Option<(Id, Id)> {
        let q = self.p(who);
        let w = q.woken.filter(|w| self.clock.t - w.last < 6.0 * DAY && (w.said == 0.0 || self.clock.t - w.said > 4.0 * DAY))?;
        let ph = q.nature();
        let t = &ph.temper;
        let has = |k: &str| q.has_tag(k) as u8 as f32;
        // (those one is fond of one lets hammer)
        let fond = q.tie(w.by).map_or(0.0, |t| t.like.max(0.0));
        let patience = 1.0 + 2.4 * t.agree + 1.6 * t.self_control - 2.0 * t.aggro + 3.0 * fond - 0.8 * has("hot-tempered") - 0.5 * has("blunt") + 0.7 * has("gentle") + 0.6 * has("shy");
        let it = self.p(w.by);
        if (w.nights as f32) < patience.max(1.0) || !it.alive() || !it.made() || self.softly_asked(w.by) {
            return None;
        }
        Some((w.by, Some(self.holder(w.by)).filter(|b| *b != 0 && *b != who && self.p(*b).alive()).unwrap_or(w.by)))
    }
    fn softly_asked(&self, id: Id) -> bool {
        self.p(id).gist().is_some_and(|g| g.soft > self.clock.t)
    }

    /// They have had a word about it, with whoever it belongs to, or with itself. Does anything come of it? (Of the player nobody knows: they have
    /// been told.)
    pub(super) fn has_a_word_about_the_noise(&mut self, who: Id, boss: Id, it: Id, r: &mut Rng) -> bool {
        let now = self.clock.t;
        if let Some(w) = &mut self.p_mut(who).woken {
            w.said = now;
        }
        self.p_mut(who).mood.anger *= 0.6;
        if boss == PLAYER {
            let t = self.p_mut(who).tie_mut(PLAYER, now);
            (t.like, t.trust, t.known) = ((t.like - 0.03).max(-1.0), (t.trust - 0.02).max(-1.0), t.known.max(0.06));
            return false;
        }
        let gives = if boss == it {
            self.asked_to_go_softly(it, 20.0)
        } else {
            let q = self.p(boss);
            let ph = q.nature();
            let t = &ph.temper;
            let like = q.tie(who).map_or(0.0, |t| t.like);
            let odds = 0.10 + 0.55 * t.agree + 0.25 * t.empathy + 0.45 * like - 0.35 * t.aggro - 0.15 * q.has_tag("greedy") as u8 as f32 - 0.15 * q.has_tag("stubborn") as u8 as f32;
            r.chance(odds.clamp(0.05, 0.95)) && self.asked_to_go_softly(it, 30.0)
        };
        let k = if gives { 0.03 } else { -0.10 };
        let t = self.p_mut(who).tie_mut(boss, now);
        (t.like, t.trust, t.known) = ((t.like + k).clamp(-1.0, 1.0), (t.trust + k).clamp(-1.0, 1.0), t.known.max(0.08));
        let t = self.p_mut(boss).tie_mut(who, now);
        (t.like, t.known) = ((t.like - 0.02).max(-1.0), t.known.max(0.08));
        if gives {
            self.p_mut(who).woken = None;
        }
        gives
    }

    // ------------------------------------------------------------- with nobody looking

    /// One night of one of them, as those have had it who were trying to sleep in the same house, or in the one next to it.
    pub(super) fn through_the_wall(&mut self, id: Id) {
        let q = self.p(id);
        let Some(d) = q.droid.as_ref().filter(|d| d.on && d.berth == Berth::Free && d.price.is_none() && !self.live.contains(&id)) else { return };
        let at_night = !matches!(q.role, Role::None | Role::Servant) || d.owner == 0;
        let work = if at_night { by_trade(q.role) } else { 0.0 };
        let loud = tread_of(d).max(work);
        if loud < 2.5 {
            return;
        }
        let Some(l): Option<Place> = q.post.or(q.home).map(|w| (w.town, w.lot)) else { return };
        // (it is midnight, and as dark as it will be)
        let loud = loud * self.softly(id);
        let at = self.entry(l);
        let mut r = Rng::new(hash(self.seed, &[id as i64, self.clock.day(), 0x71EA]));
        let v: Vec<(Id, bool)> = self.mortals(l.0 as usize).filter_map(|i| {
            let h = self.p(i).home.map(|h| (h.town, h.lot)).filter(|_| i > PLAYER && !self.live.contains(&i))?;
            let e = self.entry(h);
            (h == l || h.1.abs_diff(l.1) < 6 && (e[0] - at[0]).hypot(e[2] - at[2]) < 17.0).then_some((i, h == l))
        }).take(24).collect();
        for (w, same) in v {
            let q = self.p(w);
            // (one sleeps through what one has got used to; and some people sleep through anything)
            let odds = 0.016 * loud * if same { 1.0 } else { 0.5 } * (0.45 + 1.1 * q.nature().temper.neuro) * (1.0 - 0.75 * q.tie(id).map_or(0.0, |t| t.known));
            if q.age(&self.clock) > 4.0 && r.chance(odds) {
                self.is_woken_by(w, id);
            }
        }
    }
    /// Somebody who has been kept awake, the next day. They go round and say so, or they put it under the door.
    pub(super) fn about_the_noise(&mut self, who: Id) {
        // (nobody who has been let sleep has anything to say about it, and nobody who has not is asked twice)
        if self.p(who).woken.is_none() || self.live.contains(&who) || !self.p(who).adult(&self.clock) || self.p(who).role == Role::Stock {
            return;
        }
        let Some((it, boss)) = self.has_had_enough_of_it(who) else { return };
        let mut r = Rng::new(hash(self.seed, &[who as i64, self.clock.day(), 0x0D0E]));
        let ph = self.p(who).nature();
        let t = &ph.temper;
        let bold = 0.30 + 0.45 * t.extra + 0.35 * t.aggro - 0.35 * self.p(who).has_tag("shy") as u8 as f32;
        if boss != PLAYER && !self.live.contains(&boss) && (boss == it || r.chance(bold)) {
            // (with dice that are nobody else's: a loader next door is not to change what becomes of the rest of the street)
            self.other_dice(it);
            self.meet(who, boss, 0.1);
            self.other_dice(it);
            self.has_a_word_about_the_noise(who, boss, it, &mut r);
            return;
        }
        let (now, town) = (self.clock.t, self.p(who).town);
        if boss == it || self.p(boss).town != town {
            return;
        }
        // ---- in writing
        let (given, [they, them, ..]) = (self.p(it).given.clone(), self.p(it).spoken_of());
        let what = [format!("It is {given}, at night. I can hear {them} through the wall"), "I do not know what it does in there at three in the morning, and I do not want to know. I want to sleep".into(), format!("Yours goes past my window at two, and at four, and at five. {} does not sleep. I do", cap(they)), "I counted it. Forty steps, and then forty back".into()][r.below(4)].clone();
        let home = self.p(boss).home.filter(|h| h.town == town);
        let m = Matter { to: boss, what, place: home.map_or("your own street".into(), |h| format!("number {}", h.lot % 40 + 1)), ..Default::default() };
        let spot = match home.filter(|_| boss > PLAYER) { Some(h) => Spot::Door(town, h.lot), None => Spot::Sent(now + 5.0 * HOUR) };
        self.take_up_pen(who, Why::Feud, m, spot, None);
        self.has_a_word_about_the_noise(who, boss, it, &mut r);
    }
}
/// What there is to be heard at night of such work, if nobody is looking.
fn by_trade(role: Role) -> f32 {
    use Role::*;
    match role { Smith => din_of("hammer"), Carpenter | Builder | Shipwright | Mason | Mechanic => 7.0, Miner | Woodcutter | Labourer => 6.0, Porter | Miller | Engineer | Brewer | Printer => 5.0, _ => 0.0 }
}

// ---------------------------------------------------------------------------------------- where it can be heard

impl Stage {
    fn dice_by_ear(&self, who: Id, by: Id, what: i64) -> Rng {
        Rng::new(hash(self.soc.seed ^ 0x74EAD, &[who as i64, by as i64, (self.time * 20.0) as i64, what]))
    }
    /// Somebody who weighs as much as four people has put another foot down.
    pub(super) fn treads(&mut self, a: &mut Live, dt: f32) {
        let speed = Vec3::new(a.vel.x, 0.0, a.vel.z).length();
        if speed < 0.3 || a.anchored || !a.touch.ground {
            return;
        }
        let Some(d) = self.soc.p(a.id).droid.as_deref() else { return };
        a.eyes.paced += speed * dt;
        if a.eyes.paced < if a.go == Go::Roll { 1.5 } else { 0.42 * a.tall } {
            return;
        }
        a.eyes.paced = 0.0;
        let loud = tread_of(d);
        if loud > 2.0 {
            let loud = loud * self.soc.softly(a.id);
            self.noises.push(Noise { at: a.pos, loud, by: a.id, dire: false, plea: Plea::Weight });
        }
    }
    /// What it is doing can be heard next door, now that there is nothing else to be heard. (By day there is.)
    pub(super) fn works_by_night(&mut self, a: &Live, sound: &str) {
        let loud = din_of(sound);
        if loud > 0.0 && self.soc.clock.is_night() && self.soc.p(a.id).made() {
            let loud = loud * self.soc.softly(a.id);
            self.noises.push(Noise { at: a.pos + Vec3::Y, loud, by: a.id, dire: false, plea: Plea::Weight });
        }
    }

    /// The tread of one of them, or its hammer, as somebody else has it. `heard`: how much of it gets as far as them.
    pub(super) fn hears_it_about(&mut self, a: &mut Live, n: &Noise, heard: f32, asleep: bool) {
        let now = self.time;
        if asleep {
            let q = self.soc.p(a.id);
            // (some sleep lightly, and nobody is woken by whoever has gone past under the window every night for a year)
            let deep = 0.9 * (1.25 - 0.5 * q.nature().temper.neuro) * (1.0 + 1.2 * q.tie(n.by).map_or(0.0, |t| t.known));
            if q.made() || heard < deep || now < a.eyes.woken {
                return;
            }
            a.eyes.woken = now + 200.0;
            self.wake(a);
            self.soc.is_woken_by(a.id, n.by);
            self.is_cross(a, n);
            return;
        }
        if heard < 0.35 {
            return;
        }
        // ---- what one has made out already is nothing new
        match a.eyes.heard.iter_mut().find(|h| h.0 == n.by) {
            Some(h) => {
                let still = now - h.1 < 40.0;
                h.1 = now;
                if still {
                    return;
                }
            }
            None => {
                if a.eyes.heard.len() > 5 {
                    a.eyes.heard.remove(0);
                }
                a.eyes.heard.push((n.by, now));
            }
        }
        if a.react.urgent() || a.chat.is_some() || a.busy_with_you || a.seen.iter().any(|s| s.id == n.by && s.sure > 0.4 && s.t < 2.0) {
            return;
        }
        // ---- the head is round before it is
        let known = self.soc.p(a.id).tie(n.by).map_or(0.0, |t| t.known);
        let pull = (0.55 + 0.5 * heard.min(1.0)) * if known > 0.2 { 0.7 } else { 1.0 };
        if pull > a.focus.pull || now > a.focus.until {
            a.focus = Focus { at: n.at + Vec3::Y * 1.6, who: n.by, pull, until: now + 1.5 };
        }
        if !self.soc.p(a.id).made() && known < 0.2 {
            let uneasy = regard(&self.soc, a.id, Some(n.by)).1;
            a.feel("surprise", 0.10 + 0.10 * heard.min(1.5));
            if uneasy > 0.25 {
                a.feel("fear", (uneasy - 0.2) * if self.soc.clock.is_night() { 0.6 } else { 0.3 });
            }
        }
    }
    /// It is the middle of the night, and there it goes. What somebody says then nobody has thought about.
    fn is_cross(&mut self, a: &mut Live, n: &Noise) {
        let mut r = self.dice_by_ear(a.id, n.by, 1);
        let q = self.soc.p(a.id);
        let ph = q.nature();
        let t = &ph.temper;
        a.feel("anger", 0.25 + 0.4 * t.aggro);
        let uneasy = regard(&self.soc, a.id, Some(n.by)).1;
        if uneasy > 0.3 {
            a.feel("fear", 0.5 * uneasy);
        }
        if a.say.is_some() || q.age(&self.soc.clock) < 5.0 {
            return;
        }
        let grown = q.adult(&self.soc.clock);
        let again = q.woken.is_some_and(|w| w.nights > 1);
        if grown && r.chance((1.4 * t.aggro - 0.35 + if again { 0.2 } else { 0.0 }).clamp(0.02, 0.9)) {
            // ---- out of the window, and the whole street has it
            let l = *r.pick(SHOUTS);
            self.speak(a, n.by, l.into(), 1.0);
            // it has ears. What it does about it is its own affair
            if self.soc.asked_to_go_softly(n.by, 0.4) {
                let class = self.soc.p(n.by).droid.as_ref().map_or(0, |d| d.class() as usize);
                let l = *r.pick(SORRY[class]);
                let l = voice(l.into(), self.soc.p(n.by), &mut r);
                self.mail.push((n.by, Msg::Look { at: a.eye(), who: a.id, pull: 1.2 }));
                let at = self.time + 2.4;
                if let Some(o) = self.get_mut(n.by) {
                    o.eyes.owes = Some((at, a.id, l));
                }
            }
        } else if r.chance(0.5) {
            let l = *r.pick(if again { AGAIN } else { MUTTERS });
            self.speak(a, 0, l.into(), 0.25);
        }
    }

    /// Once a second, for whoever has been kept awake: here is whoever it belongs to. They go over, and say so.
    pub(super) fn has_it_out(&mut self, a: &mut Live) {
        if self.soc.p(a.id).woken.is_none() || self.time < a.eyes.word || a.say.is_some() || a.chat.is_some() || a.busy_with_you || !a.react.is_none() || a.bound != Bound::Free || a.anchored || a.stance != Stance::Stand || a.plan.iter().take(2).any(|p| p.firm()) {
            return;
        }
        a.eyes.word = self.time + 4.0;
        if !self.soc.p(a.id).adult(&self.soc.clock) {
            return;
        }
        let Some((it, boss)) = self.soc.has_had_enough_of_it(a.id) else { return };
        let Some(s) = self.near(a.pos, 11.0).find(|s| s.id == boss && !s.down).copied() else { return };
        if boss != PLAYER && self.get(boss).is_none_or(|l| l.chat.is_some() || l.say.is_some() || l.react.urgent() || l.busy_with_you || matches!(l.plan.front(), Some(Step::Stay(Stay::Bed)))) || boss == PLAYER && self.you.in_talk {
            return;
        }
        if (s.pos - a.pos).length() > 2.6 {
            a.plan.push_front(Step::Near { who: boss, gap: 1.5, pace: Pace::Brisk });
            a.t = 0.0;
            a.eyes.word = self.time + 1.5;
            return;
        }
        a.eyes.word = self.time + 60.0;
        let mut r = self.dice_by_ear(a.id, it, 2);
        let o = self.soc.p(it);
        let [they, them, ..] = o.spoken_of();
        let l = r.pick(if boss == it { TO_ITSELF } else { COMPLAINS }).replace("{They}", &cap(they)).replace("{they}", they).replace("{them}", them).replace("{it}", &o.given);
        self.speak(a, boss, l, 0.6);
        a.feel("anger", 0.25);
        a.focus = Focus { at: s.eye, who: boss, pull: 1.2, until: self.time + 3.0 };
        let secs = a.say.as_ref().map_or(2.0, |l| l.secs) + 0.4;
        a.plan.push_front(Step::Do { act: Act::Point, secs: 1.6, at: None });
        a.t = 0.0;
        let gives = self.soc.has_a_word_about_the_noise(a.id, boss, it, &mut r);
        if boss == PLAYER {
            let name = cap(&self.called(a.id).0);
            self.toast(Tone::Word, format!("{name} has not slept, because of {}.", self.soc.p(it).given));
            return;
        }
        // ---- and what they get for an answer
        let l = if boss == it {
            let class = self.soc.p(it).droid.as_ref().map_or(0, |d| d.class() as usize);
            voice((*r.pick(if gives { SORRY[class] } else { NOT_SORRY })).into(), self.soc.p(it), &mut r)
        } else {
            (*r.pick(if gives { GIVES } else { WONT })).to_string()
        };
        let at = self.time + secs;
        self.mail.push((boss, Msg::Look { at: a.eye(), who: a.id, pull: 1.2 }));
        if let Some(o) = self.get_mut(boss) {
            o.eyes.owes = Some((at, a.id, l));
        }
    }
}

const SHOUTS: Lines = &["Do you know what TIME it is?", "Stop that! STOP it! There are people asleep!", "Pick your FEET up!", "Whose is that? Somebody come and switch that OFF!", "Some of us are ALIVE, and have to be up at five!"];
const MUTTERS: Lines = &["What in the.", "What's that? Is that in the house?", "Oh, it's only that thing.", "What time is it? No. Don't tell me."];
const AGAIN: Lines = &["Not again.", "There it goes. There it goes again.", "I'll say something. Tomorrow I'll say something.", "Every night. Every single night."];
const COMPLAINS: Lines = &[
    "That thing of yours was up and down all night.", "Do you know when {it} goes past my window? I do. I know it to the minute.", "I have to be up at five. {They} doesn't have to be up. {They} never goes to bed.",
    "It's like living under a stair that somebody's carrying a piano up.", "Can't {they} do that by day? What's wrong with the day?", "I lie there and I count. I got to four hundred, last night. Tell {them} to put those feet down slowly.",
];
const GIVES: Lines = &["I'm sorry. I'll have a word. It does listen.", "You can hear that? I'm so used to it. I'll see to it.", "I'll tell it to go round by the back. No, you're quite right.", "Oh, no. All night? I'll tell it tonight."];
const WONT: Lines = &["It's got to be done some time.", "Then shut your window.", "It doesn't sleep. What do you want me to do, sing to it?", "You'll get used to it. We did.", "It's cheaper at night."];
const TO_ITSELF: Lines = &["You. You were up and down all night. Some of us sleep.", "I can hear you through the wall. Every step. EVERY step.", "Do you have to do that at three in the morning?"];
/// What each class of them says to that.
const SORRY: [Lines; 5] = [
    &["I did not know that it carried. I will put my feet down one at a time. I mean more slowly.", "Noted. Quiet, from ten until six. I should have asked."],
    &["Oh, how dreadful. You look tired. I didn't mean that. I'll take my shoes off.", "I'll be so quiet that you'll wonder if I'm still there."],
    &["Oh! Oh, I'm so sorry. Did I wake you? Did I wake the little ones?", "I'll go on tiptoe. I've got very good at tiptoe."],
    &["Mm. Sorry. Heavy.", "Didn't know. I'll go round."],
    &["Sorry! Sorry. Quiet now. This is quiet.", "Quiet wheels. Quiet wheels. Sorry."],
];
const NOT_SORRY: Lines = &["I have to be somewhere at night. Where would you like me to be?", "It is when there is room to do it.", "I hear all of you all day. Nobody has ever asked me."];

#[cfg(test)]
mod tests {
    use super::super::beheld::tests::{at_hour, stand};
    use super::super::duty::tests::{of_such_a_mind, until};
    use super::super::made::tests::one;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::droid::Class;

    const AT: Vec3 = Vec3::new(5.0, 64.0, 5.0);

    fn night(st: &mut Stage) {
        at_hour(st, 2.0);
        assert!(st.soc.clock.is_night());
    }
    fn born(st: &mut Stage, n: usize) -> Vec<Id> {
        let c = st.soc.clock;
        let v: Vec<Id> = (20..9000).filter(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && !p.role.law() && p.role != Role::Stock && p.body.conscious() && p.home.is_some() }).take(n).collect();
        for id in &v {
            st.soc.p_mut(*id).tags.clear();
            of_such_a_mind(st, *id, |t| (t.agree, t.aggro, t.neuro, t.self_control, t.empathy, t.extra) = (0.5, 0.5, 0.5, 0.5, 0.5, 0.5));
        }
        v
    }
    /// Asleep, in a bed that stands there.
    fn abed(st: &mut Stage, id: Id, at: Vec3) {
        stand(st, id, at, at + Vec3::Z);
        let a = st.get_mut(id).expect("there");
        (a.plan, a.anchored, a.stance, a.seat, a.arrived, a.react) = ([Step::Stay(Stay::Bed)].into(), true, Stance::Lie, 0.5, true, React::None);
        a.sub = 500.0;
    }
    /// Up and down the street, for as long as it takes.
    fn walks(st: &mut Stage, id: Id, from: Vec3, to: Vec3) {
        stand(st, id, from, to);
        let a = st.get_mut(id).expect("there");
        a.plan.clear();
        for _ in 0..6 {
            a.plan.push_back(Step::Go { to, ok: 0.5, pace: Pace::Walk });
            a.plan.push_back(Step::Go { to: from, ok: 0.5, pace: Pace::Walk });
        }
    }

    /// A loader goes past under the window at two in the morning, and somebody is awake; a nandroid goes past, and nobody is.
    #[test]
    fn the_heavy_ones_wake_the_street() {
        let mut woke = vec![];
        for class in [Class::Labor, Class::Nandroid] {
            let mut st = Stage::new(world(5), floor());
            night(&mut st);
            let who = born(&mut st, 1)[0];
            of_such_a_mind(&mut st, who, |t| t.neuro = 0.9);
            abed(&mut st, who, AT + Vec3::X * 1.8);
            let id = one(&mut st.soc, class);
            assert_eq!(tread_of(st.soc.p(id).droid.as_ref().expect("made")) > 2.0, class == Class::Labor);
            walks(&mut st, id, AT - Vec3::Z * 9.0, AT + Vec3::Z * 9.0);
            let up = until(&mut st, 14.0, |st| st.get(who).is_some_and(|a| a.stance == Stance::Sit));
            woke.push((up, st.soc.p(who).woken.map(|w| (w.by == id, w.nights))));
        }
        assert_eq!(woke, vec![(true, Some((true, 1))), (false, None)]);
    }

    /// Awake, one turns one's head before it has come round the corner; once, and then it is only that one.
    #[test]
    fn one_hears_it_before_one_sees_it() {
        let mut st = Stage::new(world(5), floor());
        night(&mut st);
        let who = born(&mut st, 1)[0];
        let id = one(&mut st.soc, Class::Labor);
        // (looking the other way)
        stand(&mut st, who, AT, AT + Vec3::X * 5.0);
        walks(&mut st, id, AT - Vec3::X * 12.0, AT - Vec3::X * 5.0);
        let mut turns = 0;
        let mut on = false;
        until(&mut st, 20.0, |st| {
            let a = st.get(who).expect("there");
            let now = a.focus.who == id;
            assert!(!now || on || !a.seen.iter().any(|s| s.id == id && s.sure > 0.5) || turns > 0, "it was seen first");
            turns += (now && !on) as i32;
            on = now;
            false
        });
        assert!(turns >= 1, "nobody has heard it");
        assert_eq!(st.get(who).expect("there").eyes.heard.len(), 1);
    }

    /// Six weeks of it next door, and nobody looking. Somebody has been woken, and has said so to whoever it belongs to, or has put it under the door; and
    /// next door to somebody who weighs no more than people do nobody has been, and nobody has written to anybody.
    #[test]
    fn six_weeks_next_door_to_a_loader() {
        let mut came = vec![];
        for class in [Class::Labor, Class::Nandroid] {
            let mut s = world(5);
            let id = one(&mut s, class);
            let town = s.p(id).town;
            // a house with a house on either side of it, and grown people in all of them
            let c = s.clock;
            let ok = |s: &Society, i: Id| { let p = s.p(i); p.adult(&c) && p.home.is_some() && p.role != Role::Stock };
            let v: Vec<Id> = s.mortals(town as usize).filter(|i| ok(&s, *i)).collect();
            let near = |s: &Society, a: Id, b: Id| { let l = |i: Id| s.p(i).home.map(|h| (h.town, h.lot)).expect("a home"); let (p, q) = (s.entry(l(a)), s.entry(l(b))); l(a) != l(b) && l(a).1.abs_diff(l(b).1) < 6 && (p[0] - q[0]).hypot(p[2] - q[2]) < 17.0 };
            let boss = v.iter().copied().max_by_key(|a| (v.iter().filter(|b| near(&s, *a, **b)).count(), *a)).expect("somebody with neighbours");
            let next: Vec<Id> = v.iter().copied().filter(|b| near(&s, boss, *b)).collect();
            assert!(next.len() >= 2, "nobody lives next door to anybody");
            s.give_android(id, boss);
            let l = s.p(boss).home.map(|h| (h.town, h.lot)).expect("a home");
            {
                let q = s.p_mut(id);
                // (a broom makes no noise. It is only the feet)
                (q.role, q.post) = (Role::Caretaker, Some(Post { town: l.0, lot: l.1, spot: u16::MAX }));
                if let Some(d) = q.droid.as_deref_mut() {
                    (d.on, d.boot, d.charge) = (true, 0.0, 1.0);
                }
            }
            for i in &next {
                s.p_mut(*i).tags.clear();
            }
            let (mut nights, mut said) = (0, 0);
            let had = s.leaves.len();
            for _ in 0..42 {
                s.clock.t = ((s.clock.t / DAY).floor() + 1.0) * DAY;
                s.through_the_wall(id);
                nights += next.iter().filter(|i| s.p(**i).woken.is_some_and(|w| w.by == id && w.last == s.clock.t)).count();
                for i in &next {
                    let was = s.p(*i).woken;
                    s.about_the_noise(*i);
                    said += (was.is_some() && s.p(*i).woken != was) as i32;
                }
            }
            let soft = s.p(id).gist().is_some_and(|g| g.soft > 0.0);
            let letters: Vec<String> = s.leaves[had.min(s.leaves.len())..].iter().map(|l| l.page.text.clone()).collect();
            eprintln!("{class:?}: {} next door, woken {nights} times, {said} words had, asked to go softly {soft}, letters {letters:#?}", next.len());
            came.push((nights, said, letters.len()));
        }
        assert!(came[0].0 > 2 && came[0].1 > 0, "{came:?}");
        assert_eq!(came[1], (0, 0, 0));
    }

    /// Kept awake for a week, one has a word with whoever it belongs to. Somebody who is easy to talk to sees to it, and it goes softly from then
    /// on; somebody who is not says that one can always shut the window, and is thought the worse of.
    #[test]
    fn one_has_a_word_with_whoever_it_belongs_to() {
        for (agree, aggro, gives) in [(1.0, 0.0, true), (0.0, 1.0, false)] {
            let mut st = Stage::new(world(5), floor());
            at_hour(&mut st, 12.0);
            let v = born(&mut st, 2);
            let (who, boss) = (v[0], v[1]);
            of_such_a_mind(&mut st, boss, |t| (t.agree, t.aggro, t.empathy) = (agree, aggro, agree));
            let id = one(&mut st.soc, Class::Labor);
            st.soc.give_android(id, boss);
            let now = st.soc.clock.t;
            st.soc.p_mut(who).woken = Some(Woken { by: id, nights: 6, last: now - 0.4 * DAY, said: 0.0 });
            stand(&mut st, who, AT, AT + Vec3::X * 7.0);
            stand(&mut st, boss, AT + Vec3::X * 7.0, AT);
            let (mut said, mut back) = (None, None);
            until(&mut st, 14.0, |st| {
                said = said.take().or_else(|| st.get(who)?.say.as_ref().filter(|l| l.to == boss).map(|l| l.text.clone()));
                back = back.take().or_else(|| st.get(boss)?.say.as_ref().filter(|l| l.to == who).map(|l| l.text.clone()));
                back.is_some()
            });
            eprintln!("{said:?} / {back:?}");
            assert!(said.is_some() && back.is_some(), "nobody has said anything: {said:?} {back:?}");
            let g = st.soc.p(id).gist().is_some_and(|g| g.soft > st.soc.clock.t);
            assert_eq!(g, gives);
            let like = st.soc.p(who).tie(boss).map_or(0.0, |t| t.like);
            assert!(if gives { like > 0.0 && st.soc.p(who).woken.is_none() } else { like < 0.0 }, "{like}");
            if gives {
                st.soc.clock.t = (st.soc.clock.t / DAY).floor() * DAY + 26.0 * HOUR;
                assert!(st.soc.softly(id) < 0.4);
            }
        }
    }
}
