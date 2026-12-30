//! How the player's own body is kept: what the air is to its skin, what rests it and what
//! frightens it, what it catches, what its work earns, and the hours it sleeps through.
//!
//! Everybody else is looked after where they live (`stage.rs` in sight, `society.rs` out of
//! it): they have an errand, and an errand says what it does for them. The player has none, so
//! it has to be read off what they are doing.

use super::beast::Urge;
use super::live::{Bound, React};
use super::mind::{Errand, Goal};
use super::person::{Id, *};
use super::stage::*;
use super::tidings::Tone;
use crate::world::props::{self, Use};
use glam::Vec3;

/// Whoever is this near is keeping the player company.
const TOGETHER: f32 = 48.0;

/// What is known about the player from one look round to the next.
#[derive(Clone, Debug, Default)]
pub struct Kept {
    /// until the next look round, in seconds
    look_t: f32,
    /// what the air is to their skin, in degrees, and how much there is to be afraid of
    pub feels: f32,
    pub threat: f32,
    /// until chance has its next say about illness, in hours, and hours worked since the last
    /// was paid
    chill_t: f32,
    worked: f32,
    /// how long they have hung still in something's grip, and which way they looked
    pub(super) still: f32,
    gaze: Vec3,
    /// how long yet the machines have no use for them
    pub(super) spared: f32,
}

/// Degrees out of doors.
pub(super) fn outdoors(cold: f32) -> f32 {
    17.0 - 22.0 * (cold - 0.3)
}
/// What air comes to under so much clothing. (A shirt, trousers and shoes are about 1.2, with a
/// good coat 2.2, dressed for the ice 3.5.)
fn bundled(t: f32, warm: f32) -> f32 {
    if t < 20.0 { t + (20.0 - t) * (1.0 - (-warm * 0.45).exp()) } else { t + warm * 1.2 * ((t - 22.0) / 10.0).clamp(0.0, 1.0) }
}
/// How many degrees that will in the end take a body from its own warmth.
fn drift(feels: f32) -> f32 {
    if feels < 10.0 { -0.9 * ((10.0 - feels) / 10.0).powf(1.25) } else if feels > 27.0 { (0.8 * ((feels - 27.0) / 10.0).powf(1.2)).min(4.0) } else { 0.0 }
}
/// The same as `med::Body::live` asks for it, which takes a fourteenth of a degree for each one
/// that the air is off seventeen.
pub(super) fn ambient(feels: f32) -> f32 {
    17.0 + drift(feels) / 0.07
}

impl Stage {
    /// The player's own body and needs, once a step.
    pub fn keep_you(&mut self, dt: f32) {
        let charmed = self.god || self.creative;
        if charmed {
            let m = self.me();
            m.need = Needs { food: 1.0, water: 1.0, sleep: 1.0, relief: 1.0, wash: 1.0, company: 1.0, fun: 1.0, comfort: 1.0, safety: 1.0, purpose: 1.0 };
            m.body = super::med::Body { scars: std::mem::take(&mut m.body.scars), ..Default::default() };
        }
        if !self.you.here || !self.soc.p(PLAYER).alive() {
            return;
        }
        let hours = dt * self.soc.pace / 60.0;
        self.keep.look_t -= dt;
        if self.keep.look_t <= 0.0 {
            self.keep.look_t = 0.5;
            (self.keep.feels, self.keep.threat) = (self.air(), self.threat());
        }
        self.hang(dt);
        let (still, seat, wet) = (self.you.vel.length() < 0.2, self.you.seat, self.you.wet);
        let ph = self.me().pheno();
        super::mind::spend(self.me(), &ph, if still || seat { Goal::Rest } else { Goal::Guard }, hours);
        self.settle_in(hours);
        if !charmed && !self.me().fate.paused {
            let (feels, threat) = (self.keep.feels, self.keep.threat);
            let m = self.me();
            if still && !seat {
                // standing about is not rest
                m.need.comfort = (m.need.comfort - 0.6 * hours).max(0.0);
            }
            // nor is it a comfort to freeze, or to swelter
            m.need.comfort = (m.need.comfort - 0.025 * (8.0 - feels).max(feels - 31.0).max(0.0) * hours).max(0.0);
            if wet > 0.3 {
                // a river does for a bath
                m.need.wash = m.need.wash.max((m.need.wash + 2.2 * hours).min(0.9));
                m.wear.items.iter_mut().for_each(|g| g.blood *= (-2.0 * hours).exp());
            }
            // fear comes at once and goes slowly
            let safe = 1.0 - threat;
            m.need.safety = if safe < m.need.safety { m.need.safety + (safe - m.need.safety) * (dt * 0.5).min(1.0) } else { (m.need.safety + 0.6 * hours).min(safe) };
            // an empty belly eats the rest of you
            if m.need.food <= 0.0 {
                m.body.blood = (m.body.blood - 0.012 * hours).max(0.3);
                m.muscle = (m.muscle - 0.004 * hours).max(0.02);
            }
            if m.need.water <= 0.0 {
                m.body.blood = (m.body.blood - 0.05 * hours).max(0.3);
            }
            if m.need.sleep <= 0.02 {
                m.body.drowsy = m.body.drowsy.max(0.42);
            }
            if m.need.relief <= 0.0 {
                m.need.relief = 1.0;
                m.need.wash = 0.0;
                m.mood.shame = 1.0;
                self.toast(Tone::Warn, "Oh no.");
            }
            self.ail(hours);
        }
        self.earn(hours);
        let (at, yaw) = (self.you.pos.into(), self.you.yaw);
        let m = self.me();
        (m.at, m.yaw) = (at, yaw);
    }

    /// What the air is to the player's skin where they stand: the weather, as far as it gets in
    /// there; rain, or a river; a fire close by; and what they have on.
    pub fn air(&self) -> f32 {
        let at = self.you.pos + Vec3::Y;
        let open = (self.store.light(at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32) >> 12) as f32 / 15.0;
        // a house is never quite as cold as the street, nor quite as hot
        let t = 18.0 + (outdoors(self.soc.cold) - 18.0) * (0.35 + 0.65 * open);
        // (under somebody's coat, cut in eight, it does not rain)
        let rain = if self.under_a_brolly() { 0.0 } else { self.soc.rain };
        let wet = self.you.wet.max(rain * open).min(1.0);
        let wear = &self.soc.p(PLAYER).wear;
        let warm: f32 = wear.items.iter().filter(|g| !wear.off.contains(&g.slot())).map(|g| g.def().warm).sum();
        // what is soaked is only half a coat
        bundled(t - 9.0 * wet + 17.0 * self.fire(), warm * (1.0 - 0.5 * wet))
    }
    /// How much there is of the nearest fire that is lit: 1 with one's hands in it, 0 six metres
    /// away.
    fn fire(&self) -> f32 {
        let c = self.you.pos;
        let what = |q: &props::Prop| props::DEFS[q.kind as usize].what;
        self.find_prop(c, 6.0, |q| q.fill > 0.0 && matches!(what(q), Use::Warm(_))).map_or(0.0, |q| {
            let k = if let Use::Warm(k) = what(&q) { k } else { 0.0 };
            k * (1.0 - (q.pos[0] - c.x).hypot(q.pos[2] - c.z) / 6.0)
        })
    }

    /// How much there is to be afraid of.
    fn threat(&self) -> f32 {
        let c = self.you.pos;
        if self.herd.iter().any(|b| b.grab == PLAYER) {
            return 1.0;
        }
        let town = self.soc.land.town_at(c.x as i32, c.z as i32).is_some();
        let mut t = 0.0f32;
        if self.live.iter().flatten().any(|a| matches!(a.react, React::Fight { foe: PLAYER, .. } | React::Arrest { who: PLAYER, .. })) {
            t += 0.75;
        }
        if self.herd.iter().any(|b| b.alive() && b.urge == Urge::Hunt(PLAYER)) {
            t += 0.75;
        }
        // a weapon held on one, whoever it is and whatever they mean by it
        if self.shades.iter().any(|s| s.id != PLAYER && s.arm.is_some_and(|g| (g.piece.class.flies() || (s.pos - c).length() < 4.0) && (g.at(s.eye, self.you.eye) || g.at(s.eye, c + Vec3::Y)))) {
            t += 0.6;
        }
        // alone, in the dark
        let friend = |a: &super::live::Live| (a.pos - c).length() < 14.0 && self.soc.p(a.id).tie(PLAYER).is_some_and(|t| t.like > 0.15);
        if self.soc.clock.is_night() && self.you.lit < 0.25 && !self.live.iter().flatten().any(|a| friend(a)) {
            t += if town { 0.3 } else { 0.5 } * self.not_alone_in_the_dark(town);
        }
        if town && self.bounty() > 0.5 {
            t += 0.2;
        }
        if self.soc.p(PLAYER).body.health() < 45.0 {
            t += 0.2;
        }
        t.min(1.0)
    }

    /// In something's grip: how still they are. And afterwards, how long it lasts.
    fn hang(&mut self, dt: f32) {
        let look = self.you.look;
        let turned = self.keep.gaze.angle_between(look);
        self.keep.gaze = look;
        let held = self.herd.iter().any(|b| b.grab == PLAYER);
        self.keep.still = if held && turned < 0.9 * dt { self.keep.still + dt } else { 0.0 };
        // whoever runs is somebody again
        self.keep.spared = if self.you.vel.length() > 4.2 { 0.0 } else { (self.keep.spared - dt).max(0.0) };
    }

    /// Once an hour chance has its say: what is going round, a chill, and how somebody who has
    /// something gets on with it.
    fn ail(&mut self, hours: f32) {
        self.keep.chill_t -= hours;
        if self.keep.chill_t > 0.0 {
            return;
        }
        self.keep.chill_t = 1.0;
        let c = self.you.pos;
        let near = self.live.iter().flatten().filter(|a| (a.pos - c).length() < 2.6).map(|a| &self.soc.p(a.id).body).find(|b| b.ill > 0.12 && b.illness != "blood poisoning").map(|b| b.illness.clone());
        let mut r = self.rng.fork("ail");
        let im = self.me().pheno().med.immune;
        let m = self.me();
        if m.body.ill <= 0.0 {
            let p = if near.is_some() { 0.06 } else { 0.0 } + ((35.9 - m.body.heat).max(0.0) * 0.05).min(0.15);
            if r.chance(p * (1.6 - im).clamp(0.2, 1.4)) {
                let name = near.unwrap_or_else(|| "winter fever".into());
                (m.body.ill, m.body.illness) = (r.range(0.14, 0.30), name.clone());
                self.toast(Tone::Warn, format!("You are coming down with something. It will be {name}."));
            }
        } else if m.body.illness != "blood poisoning" {
            m.body.ill = (m.body.ill + course(m, im, 1.0) + r.normal(0.0, 0.006)).clamp(0.0, 1.0);
            self.recovered();
        }
    }
    fn recovered(&mut self) {
        let m = self.me();
        if m.body.ill <= 0.01 && !m.body.illness.is_empty() {
            m.body.ill = 0.0;
            let name = std::mem::take(&mut m.body.illness);
            self.toast(Tone::Word, format!("You are over the {}.", name.trim_start_matches("the ")));
        }
    }

    /// Hours at the post somebody gave them. Each is paid for as everybody's there is, out of
    /// the till, or by the town.
    fn earn(&mut self, hours: f32) {
        let Some(p) = self.me().post else { return };
        let c = self.you.pos;
        if self.soc.land.lot_at(c.x.floor() as i32, c.z.floor() as i32) != Some((p.town, p.lot)) || !(6.0..21.0).contains(&self.soc.clock.hour()) {
            return;
        }
        self.me().need.purpose = (self.me().need.purpose + 0.09 * hours).min(1.0);
        self.keep.worked += hours;
        if self.keep.worked < 1.0 {
            return;
        }
        self.keep.worked -= 1.0;
        let had = self.me().coins;
        let now = self.soc.clock.t;
        let e = Errand { goal: Goal::Work, lot: Some((p.town, p.lot)), spot: p.spot, with: 0, set_out: now, arrive: now, until: now, from: c.into(), to: c.into(), why: String::new(), task: 0, haste: false };
        self.soc.toil(PLAYER, &e, 1.0);
        let got = self.me().coins - had;
        self.toast(if got < 0.05 { Tone::Warn } else { Tone::Gift }, if got < 0.05 { "An hour's work, and nothing in the till to pay you with.".to_string() } else { format!("An hour's work: {got:.2} coins.") });
    }

    /// Close one's eyes and let the hours go by. Whoever goes about with the player is there
    /// when they wake. Returns how many hours it came to: blood wakes one before morning.
    pub fn sleep(&mut self, hours: f32) -> f32 {
        // (whoever has a pair of eyes at the back of their head, or somebody across their door, does not go to sleep before whoever means them harm)
        if self.somebody_stays_awake() && self.live.iter().flatten().any(|a| matches!(a.react, super::live::React::Fight { foe: PLAYER, .. }) && (a.pos - self.you.pos).length() < 40.0) {
            self.toast(Tone::Warn, "You are told to stay awake. There is somebody.");
            return 0.0;
        }
        let with = self.company();
        // under a blanket
        let feels = bundled(self.air(), 1.6);
        // (with somebody across the door it goes by an hour at a time: she listens, and wakes one for a strange step)
        let (guarded, mut slept, mut strange) = (self.soc.is_minded_at_night(PLAYER), 0.0, None);
        while slept < hours - 0.01 && strange.is_none() {
            let part = if guarded { (hours - slept).min(1.0) } else { hours - slept };
            let got = self.body_through(part, 0.0, feels);
            self.let_pass(self.soc.clock.t + got as f64 * 60.0);
            slept += got;
            if got < part - 0.01 { break }
            strange = self.a_strange_step().filter(|_| guarded && slept < hours - 0.1);
        }
        let ph = self.me().pheno();
        super::mind::spend(self.me(), &ph, Goal::Sleep, slept);
        self.sleep_off(slept);
        // a good bed is worth an hour or two; a heap of rags costs them
        if let Some(Use::Sleep(v)) = self.nook.map(|n| props::DEFS[n.0 as usize].what) {
            let n = &mut self.me().need;
            n.add("sleep", (v - 0.55) * 0.02 * slept);
            n.add("comfort", (v - 0.35) * 0.08 * slept);
        }
        if slept < hours - 0.1 && strange.is_none() {
            self.toast(Tone::Harm, "Something wet wakes you. It is blood, and it is yours.");
        }
        self.gather(with);
        self.muster();
        if let Some((her, who)) = strange { self.is_woken_by_her(her, who) }
        slept
    }

    /// The body lives through so many hours, unless it bleeds too much for them. Returns how
    /// many it was.
    pub(super) fn body_through(&mut self, hours: f32, effort: f32, feels: f32) -> f32 {
        if self.god || self.creative {
            return hours;
        }
        // flesh knits by the calendar; it bleeds by the clock
        const STEP: f32 = 5.0;
        let per = 60.0 / self.soc.pace.max(0.05);
        let ph = self.me().pheno();
        let mut r = self.rng.fork("asleep");
        let b = &mut self.me().body;
        let mut t = 0.0;
        while t < hours * per && !(b.bleeding() > 0.02 && b.blood < 0.62) {
            b.live(STEP, effort, ambient(feels), &ph.med, &mut r);
            t += STEP;
        }
        let gone = (t / per).min(hours);
        b.knit((gone - t / 3600.0).max(0.0), &ph.med);
        gone
    }
    /// What a night does for one besides: drink and poison wear off, blood comes back, and a
    /// fever takes a turn.
    fn sleep_off(&mut self, hours: f32) {
        let ph = self.me().pheno();
        let m = self.me();
        let b = &mut m.body;
        b.drunk = (b.drunk - 0.14 * hours).max(0.0);
        b.toxin = (b.toxin - 0.04 * hours * ph.med.toxin.max(0.2)).max(0.0);
        (b.drowsy, b.nausea, b.wind) = (0.0, 0.0, 1.0);
        if m.need.food > 0.1 && m.need.water > 0.1 {
            m.body.blood = (m.body.blood + 0.02 * hours).min(1.0);
        }
        if m.body.ill > 0.0 && m.body.illness != "blood poisoning" {
            m.body.ill = (m.body.ill + course(m, ph.med.immune, hours) - 0.006 * hours).clamp(0.0, 1.0);
            self.recovered();
        }
        self.keep.chill_t = 1.0;
    }

    /// Whoever goes about with the player and is by them now.
    pub fn company(&self) -> Vec<Id> {
        let c = self.you.pos;
        let along = |p: &&Person| {
            p.follows == PLAYER && p.alive() && !self.kept(p.id) && match self.get(p.id) {
                Some(a) => a.bound == Bound::Free && (a.pos - c).length() < TOGETHER,
                None => (Vec3::from(self.soc.whereabouts(p.id)) - c).length() < TOGETHER,
            }
        };
        self.soc.people.iter().skip(2).filter(along).map(|p| p.id).collect()
    }

    /// Whoever goes about with the player, a step behind them wherever they are now.
    pub(super) fn gather(&mut self, with: Vec<Id>) {
        let at = self.you.pos;
        for (i, id) in with.into_iter().enumerate().filter(|(_, id)| self.soc.p(*id).alive()).collect::<Vec<_>>() {
            let k = i as f32 * 2.4;
            self.soc.p_mut(id).at = (at + Vec3::new(k.sin(), 0.0, k.cos()) * 1.6).into();
            self.soc.errands[id as usize] = None;
        }
    }

    /// Behind bars for so long, on bread and water, and let out at the door again. Returns
    /// where that is.
    pub fn serve(&mut self, hours: f32) -> Vec3 {
        let with = self.company();
        let c = self.you.pos;
        let town = self.soc.land.town_at(c.x as i32, c.z as i32).map_or(self.soc.p(PLAYER).town, |t| t.place);
        let lots = &self.soc.land.towns[town as usize].lots;
        let door = lots.iter().find(|l| l.spots.iter().any(|s| matches!(s.room, "cell" | "cells"))).map(|l| Vec3::new(l.entry[0] as f32 + 0.5, l.entry[1] as f32, l.entry[2] as f32 + 0.5));
        self.body_through(hours, 0.0, 14.0);
        self.let_pass(self.soc.clock.t + hours as f64 * 60.0);
        let ph = self.me().pheno();
        super::mind::spend(self.me(), &ph, Goal::Captive, hours);
        self.sleep_off(hours * 0.4);
        let n = &mut self.me().need;
        for (v, least) in [(&mut n.food, 0.4), (&mut n.water, 0.5), (&mut n.relief, 0.6), (&mut n.sleep, 0.6)] {
            *v = v.max(least);
        }
        let at = door.unwrap_or(c);
        self.you.pos = at;
        self.me().at = at.into();
        self.gather(with);
        self.muster();
        at
    }
}

/// How a fever goes in so many hours: down, if whoever has it eats and drinks and sleeps and
/// keeps warm; otherwise it hangs about.
fn course(m: &Person, immune: f32, hours: f32) -> f32 {
    let kept = m.need.sleep > 0.25 && m.need.food > 0.25 && m.need.water > 0.25 && m.body.heat > 35.9;
    hours * if kept { -0.014 * (0.5 + 0.5 * immune).clamp(0.4, 1.4) } else { 0.004 }
}

#[cfg(test)]
mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::body::wardrobe::{Garment, DEFS};
    use crate::life::item::How;
    use crate::life::med::Part;
    use crate::rng::Rng;

    fn stage() -> Stage {
        let mut st = Stage::new(world(5), floor());
        let t = &st.soc.land.towns[st.soc.p(PLAYER).town as usize];
        st.you.pos = Vec3::new(t.lots[0].entry[0] as f32 + 0.5, 70.0, t.lots[0].entry[2] as f32 + 0.5);
        st.you.here = true;
        st.me().died = None;
        st.me().body = Default::default();
        st
    }
    fn dressed(st: &mut Stage, names: &[&str]) {
        let mut r = Rng::new(3);
        st.me().wear.off.clear();
        st.me().wear.items = names.iter().map(|n| Garment::make(DEFS.iter().position(|d| d.name == *n).expect(n) as u16, 1, &mut r)).collect();
    }

    #[test]
    fn clothes_fires_and_roofs() {
        let (thin, coat) = (1.2, 3.4);
        // a mild day is nothing to anybody, whatever they have on
        for w in [0.0, thin, coat] {
            assert_eq!(drift(bundled(17.0, w)), 0.0);
        }
        // a frost is, without a coat
        assert!(drift(bundled(-12.0, 0.0)) < -2.0 && drift(bundled(-12.0, thin)) < -0.4 && drift(bundled(-12.0, coat)) > -0.15);
        // and a coat is no help in August
        assert!(drift(bundled(36.0, coat)) > drift(bundled(36.0, 0.3)) + 0.2);
        let mut st = stage();
        st.soc.cold = 0.3 + (17.0 + 10.0) / 22.0;
        dressed(&mut st, &["button shirt", "work trousers", "work boots"]);
        let cold = st.air();
        dressed(&mut st, &["button shirt", "work trousers", "work boots", "fur parka", "beanie", "scarf"]);
        let warm = st.air();
        assert!(warm > cold + 8.0, "{cold} then {warm}");
        st.you.wet = 1.0;
        assert!(st.air() < cold + 1.0, "in the river, with everything on: {}", st.air());
        st.you.wet = 0.0;
        // a fire is worth a coat, and only while it burns
        st.you.pos = Vec3::new(5.0, 64.0, 5.0);
        let before = st.air();
        for (id, fill) in [(1, 0.0), (2, 1.0)] {
            st.store.col(0, 0).expect("the floor").write().props.push(props::Prop { id, kind: props::p::CAMPFIRE, pos: [6.0, 64.0, 5.0], yaw: 0.0, seed: 1, fill, culture: 0, tier: 0, owner: 0 });
            assert_eq!(st.air() > before + 2.0, fill > 0.0);
        }
        st.store.col(0, 0).expect("the floor").write().props.clear();
        // the body follows, slowly
        dressed(&mut st, &["boxers"]);
        st.keep.feels = st.air();
        for _ in 0..40 {
            st.body_through(1.0, 0.0, st.keep.feels);
        }
        assert!(st.me().body.heat < 35.6, "{}", st.me().body.heat);
    }

    #[test]
    fn a_night_mends() {
        let mut st = stage();
        let ph = st.me().pheno();
        let mut r = Rng::new(9);
        st.me().body.strike(Part::Chest, How::Blunt, 12.0, 0.0, &ph.med, &mut r);
        (st.me().body.drunk, st.me().body.blood) = (0.7, 0.8);
        let (deep, health) = (st.me().body.wounds.iter().map(|w| w.depth).sum::<f32>(), st.me().body.health());
        assert_eq!(st.sleep(9.0), 9.0);
        let b = &st.me().body;
        assert!(b.wounds.iter().map(|w| w.depth).sum::<f32>() < deep - 0.1 && b.health() > health + 5.0 && b.drunk == 0.0);
        // nobody sleeps through this
        let mut st = stage();
        let ph = st.me().pheno();
        for _ in 0..4 {
            st.me().body.strike(Part::ThighL, How::Edge, 60.0, 0.0, &ph.med, &mut r);
        }
        assert!(st.me().body.bleeding() > 0.05);
        let slept = st.sleep(9.0);
        assert!(slept < 8.9 && st.me().body.blood > 0.5 && st.me().alive(), "{slept}");
        assert!(st.events.iter().any(|e| matches!(e, Event::Toast(Tone::Harm, _))));
    }

    /// What weapons do to one and then goes on for a while, fire, acid, cold, a dead arm, bells in the ears, is over in
    /// the morning, and has done no more harm in one's sleep than it would have done awake. The marks are still there.
    #[test]
    fn the_night_after_a_fight() {
        use crate::body::build::MarkKind;
        use crate::life::med::{Hit, Hurt};
        let hurt = |st: &mut Stage| {
            let ph = st.me().pheno();
            let mut r = Rng::new(4);
            for (how, part, power) in [(How::Acid, Part::Chest, 30.0), (How::Cold, Part::HandL, 26.0), (How::Fire, Part::Belly, 24.0), (How::Shock, Part::ForeArmR, 20.0), (How::Sonic, Part::Head, 12.0), (How::Plasma, Part::ThighL, 16.0), (How::Whip, Part::ThighR, 16.0)] {
                st.me().body.take(&Hit { part, how, power, cover: 0.0, place: None, touch: true }, &ph.med, &mut r);
            }
            let b = &st.me().body;
            assert!(b.alight > 0.2 && b.acid > 0.2 && b.chill > 0.2 && b.ring > 0.2 && b.limp.iter().any(|l| *l > 0.5), "{b:?}");
        };
        let worst = |b: &crate::life::med::Body, k: Hurt| b.wounds.iter().filter(|w| w.kind == k).map(|w| w.depth).fold(0.0, f32::max);
        // a minute of it awake
        let mut up = stage();
        hurt(&mut up);
        let ph = up.me().pheno();
        let mut r = Rng::new(5);
        for _ in 0..1200 {
            up.me().body.live(0.05, 0.0, 17.0, &ph.med, &mut r);
        }
        // and the night
        let mut st = stage();
        hurt(&mut st);
        let slept = st.sleep(8.0);
        let (b, u) = (&st.soc.p(PLAYER).body, &up.soc.p(PLAYER).body);
        eprintln!("slept {slept}, acid {:.2} awake, {:.2} asleep; {} burns awake, {} asleep; health {:.0} awake, {:.0} asleep", worst(u, Hurt::Acid), worst(b, Hurt::Acid), u.wounds.iter().filter(|w| w.kind == Hurt::Burn).count(), b.wounds.iter().filter(|w| w.kind == Hurt::Burn).count(), u.health(), b.health());
        assert_eq!(slept, 8.0);
        assert_eq!((b.alight, b.acid, b.chill, b.ring, b.limp), (0.0, 0.0, 0.0, 0.0, [0.0; 4]));
        assert!(st.soc.p(PLAYER).alive() && b.conscious() && b.arms()[1] > 0.5);
        // (a night's mending is five hundredths of it)
        let more = worst(b, Hurt::Acid) - worst(u, Hurt::Acid);
        assert!((-0.10..0.01).contains(&more), "it went on eating all night: {} and {}", worst(b, Hurt::Acid), worst(u, Hurt::Acid));
        let burns = |b: &crate::life::med::Body| b.wounds.iter().filter(|w| w.kind == Hurt::Burn).count() as i32;
        assert!((burns(b) - burns(u)).abs() < 5, "{} burns, and awake it would have been {}", burns(b), burns(u));
        // out of sight a body lives through two minutes at a time, and it is the same acid
        let mut far = crate::life::med::Body::default();
        let mut r = Rng::new(4);
        far.take(&Hit { part: Part::Chest, how: How::Acid, power: 30.0, cover: 0.0, place: None, touch: true }, &ph.med, &mut r);
        let was = worst(&far, Hurt::Acid);
        far.live(120.0, 0.2, 17.0, &ph.med, &mut r);
        assert!(far.acid == 0.0 && worst(&far, Hurt::Acid) < was + 0.2, "from {was} to {}", worst(&far, Hurt::Acid));
        let seen: Vec<MarkKind> = b.marks().iter().map(|m| m.kind).collect();
        for k in [MarkKind::Acid, MarkKind::Frost, MarkKind::Burn, MarkKind::Prongs, MarkKind::Scorch, MarkKind::Welt] {
            assert!(seen.contains(&k), "no {k:?} among {seen:?}");
        }
        // and once they have closed, they are scars of the same kinds
        let b = &mut st.me().body;
        for _ in 0..60 {
            b.wounds.iter_mut().for_each(|w| (w.clean, w.fester) = (true, 0.0));
            b.knit(12.0, &ph.med);
        }
        assert!(b.wounds.is_empty(), "{:?}", b.describe());
        for k in [MarkKind::Acid, MarkKind::Frost, MarkKind::Burn, MarkKind::Prongs, MarkKind::Scorch, MarkKind::Welt] {
            assert!(b.scars.iter().any(|m| m.kind == k), "no scar of {k:?}");
        }
    }

    /// Whoever goes about with the player is there in the morning, with what they had: the rifle, what was in it, what
    /// they had to put in it. In the bag, and not at somebody's head.
    #[test]
    fn they_are_still_armed_in_the_morning() {
        use crate::anim::wield::Do;
        use crate::life::item::{feed, Class, Piece, Stack};
        use crate::life::live::Live;
        let mut st = stage();
        let c = st.soc.clock;
        let town = st.soc.p(PLAYER).town;
        let friends: Vec<Id> = st.soc.towns[town as usize].folk.iter().copied().filter(|i| { let p = st.soc.p(*i); *i > PLAYER && p.alive() && !p.made() && p.adult(&c) && p.role != Role::Stock && !p.role.law() }).take(3).collect();
        let kinds = [Class::Rifle, Class::Sword, Class::Ray];
        let e = st.soc.land.street_by(st.you.pos.x as i32, st.you.pos.z as i32).expect("a street");
        st.you.pos = Vec3::from(e);
        for (k, (id, class)) in friends.iter().zip(kinds).enumerate() {
            let p = Piece::plain(class);
            let q = st.soc.p_mut(*id);
            (q.follows, q.bag) = (PLAYER, super::super::item::Bag::sized(24));
            q.bag.add(Stack { data: 2, ..Stack::armed(p) });
            if feed(class) != 0 {
                q.bag.give(feed(class), 7);
            }
            let at = st.you.pos + Vec3::new(1.0 + k as f32, 0.0, 0.0);
            let mut a = Live::new(*id, at, 0.0, 1.7, 3);
            a.react = React::Follow { who: PLAYER };
            a.wield.take(p, 2, 9.0);
            a.wield.begin(Do::Aim, 0.0);
            st.live.push(Some(Box::new(a)));
            st.at.insert(*id, k);
            st.soc.live.insert(*id);
            st.soc.p_mut(*id).at = at.into();
        }
        assert_eq!(st.company().len(), 3);
        assert_eq!(st.sleep(8.0), 8.0);
        for (id, class) in friends.iter().zip(kinds) {
            let q = st.soc.p(*id);
            assert!(q.alive() && q.follows == PLAYER, "{class:?}");
            let far = (Vec3::from(st.soc.whereabouts(*id)) - st.you.pos).length();
            assert!(far < 4.0, "{class:?}: {far} m away");
            let s = q.bag.iter().find(|s| s.piece == Some(Piece::plain(class))).unwrap_or_else(|| panic!("{class:?}: it is gone"));
            assert!(s.data == 2 || !class.flies(), "{class:?}: {} in it", s.data);
            if feed(class) != 0 {
                assert_eq!(q.bag.count(feed(class)), 7, "{class:?}");
            }
            if let Some(a) = st.get(*id) {
                assert!(a.react == React::Follow { who: PLAYER } && !a.wield.what.raised(), "{class:?}: {:?}", a.wield.what);
            }
        }
    }

    #[test]
    fn a_chair_a_river_and_the_dark() {
        let mut st = stage();
        let run = |st: &mut Stage, secs: f32| (0..(secs / 0.05) as i32).for_each(|_| st.keep_you(0.05));
        st.me().need.comfort = 0.4;
        run(&mut st, 60.0);
        let stood = st.me().need.comfort;
        st.me().need.comfort = 0.4;
        st.you.seat = true;
        run(&mut st, 60.0);
        assert!(st.me().need.comfort > 0.6 && stood < 0.45, "stood {stood}, sat {}", st.me().need.comfort);
        st.you.seat = false;
        (st.me().need.wash, st.you.wet) = (0.2, 0.8);
        run(&mut st, 40.0);
        assert!(st.me().need.wash > 0.8);
        st.you.wet = 0.0;
        // by day nothing is the matter; alone at night without a light, something is
        st.soc.clock.t = (st.soc.clock.t / crate::time::DAY).floor() * crate::time::DAY + 12.0 * 60.0;
        run(&mut st, 200.0);
        assert!(st.me().need.safety > 0.9);
        st.soc.clock.t += 12.0 * 60.0;
        (st.you.lit, st.you.pos) = (0.02, Vec3::new(40.0, 70.0, 40.0));
        st.soc.p_mut(PLAYER).wanted = 0.0;
        run(&mut st, 12.0);
        assert!(st.me().need.safety < 0.55, "{}", st.me().need.safety);
    }

    /// Somebody with a pistol: as long as it points at the floor that is their business.
    #[test]
    fn a_weapon_held_on_one() {
        use crate::anim::wield::Do;
        use crate::life::item::{Class, Piece};
        use crate::life::live::Live;
        let mut st = stage();
        st.soc.clock.t = (st.soc.clock.t / crate::time::DAY).floor() * crate::time::DAY + 12.0 * 60.0;
        st.soc.p_mut(PLAYER).wanted = 0.0;
        st.you.eye = st.you.pos + Vec3::Y * 1.6;
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && p.role != Role::Stock }).expect("somebody");
        let mut a = Live::new(id, st.you.pos + Vec3::X * 7.0, 0.0, 1.7, 3);
        a.wield.take(Piece::plain(Class::Pistol), 9, 9.0);
        st.live.push(Some(Box::new(a)));
        st.at.insert(id, 0);
        let eye = st.you.eye;
        let mut threat = |what: Do, at: Vec3| {
            let a = st.get_mut(id).expect("there");
            (a.wield.what, a.wield.at) = (what, Some(at));
            st.glance_for_test();
            st.threat()
        };
        assert_eq!(threat(Do::Ready, eye), 0.0);
        assert!(threat(Do::Aim, eye) > 0.5);
        assert_eq!(threat(Do::Aim, eye + Vec3::new(0.0, 0.0, 9.0)), 0.0, "past them, at something else");
    }

    #[test]
    fn work_is_paid_for() {
        let mut st = stage();
        let town = st.soc.p(PLAYER).town;
        let (lot, at) = st.soc.land.towns[town as usize].lots.iter().enumerate().filter(|(i, _)| st.soc.lots.get(&(town, *i as u16)).is_some_and(|f| !f.staff.is_empty())).map(|(i, l)| (i as u16, l.entry)).find(|(i, e)| st.soc.land.lot_at(e[0], e[2]) == Some((town, *i))).expect("somewhere to work, with its door on its own ground");
        st.you.pos = Vec3::new(at[0] as f32 + 0.5, 70.0, at[2] as f32 + 0.5);
        st.soc.lots.get_mut(&(town, lot)).expect("a firm").coins = 500.0;
        st.soc.towns[town as usize].treasury = 500.0;
        (st.me().post, st.me().role, st.me().coins) = (Some(Post { town, lot, spot: u16::MAX }), Role::Keeper, 0.0);
        st.soc.clock.t = (st.soc.clock.t / crate::time::DAY).floor() * crate::time::DAY + 9.0 * 60.0;
        let secs = 60.0 / st.soc.pace;
        for _ in 0..(secs * 2.05 / 0.05) as i32 {
            st.keep_you(0.05);
        }
        let got = st.me().coins;
        assert!(got > 0.5 && got < 60.0, "{got}");
        assert_eq!(st.events.iter().filter(|e| matches!(e, Event::Toast(Tone::Gift, _))).count(), 2, "once an hour");
    }

    #[test]
    fn behind_bars() {
        let mut st = stage();
        (st.me().need.food, st.me().need.water) = (0.1, 0.1);
        let t = st.soc.clock.t;
        let at = st.serve(12.0);
        assert!((st.soc.clock.t - t - 720.0).abs() < 1.0 && st.you.pos == at);
        let n = st.me().need;
        assert!(n.food >= 0.4 && n.water >= 0.5 && st.me().alive());
    }

    #[test]
    fn fevers_come_and_go() {
        let mut st = stage();
        let mut caught = 0;
        for k in 0..60 {
            st.rng = Rng::new(k);
            (st.me().body.ill, st.me().body.heat) = (0.0, 34.4);
            for _ in 0..8 {
                st.keep.chill_t = 0.0;
                st.ail(0.0);
            }
            caught += (st.me().body.ill > 0.0) as i32;
        }
        assert!((8..55).contains(&caught), "{caught} of 60 nights in the snow");
        (st.me().body.ill, st.me().body.heat, st.me().body.illness) = (0.25, 36.8, "winter fever".into());
        let mut hours = 0;
        while st.me().body.ill > 0.0 && hours < 200 {
            st.me().need = Needs { food: 0.8, water: 0.8, sleep: 0.8, ..st.me().need };
            st.keep.chill_t = 0.0;
            st.ail(0.0);
            hours += 1;
        }
        assert!((10..40).contains(&hours) && st.me().body.illness.is_empty(), "{hours} hours");
    }
}
