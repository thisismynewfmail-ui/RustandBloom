//! What harm does to somebody who was put together: it comes out of the part it lands on.
//!
//! There is nothing in an android that runs out, festers or closes again by itself. A blow goes into a part, and what it
//! costs is what that part is still worth (`Limb::wear_by`): porcelain has little to give and plate has a good deal. What
//! goes on afterwards is of the moment. The current shakes it, a limb hangs dead until something in it has been round
//! again, what has caught fire burns out; and a blow on the head that would have been the end of somebody else is a
//! darkness of some seconds, and then a light coming on. The end of it is when there is nothing left of the head.
//!
//! `Person::suffer` is the one door for all of this, for those who are made and for those who were born. Nothing else lays
//! a hand on a `Body`: whoever forgets that has an android that bleeds.
//!
//! The `Body` of an android is only its shadow (`Droid::shadow`): which limbs are not there, which will not answer, whether
//! anybody is in. Half the world reads that off a `Body`, and may go on doing it.

use super::item::How;
use super::live::React;
use super::med::{told, Blow, Body, Hit, Part};
use super::person::Person;
use super::stage::{Event, Stage};
use crate::droid::{Droid, Limb, Seat, Soil};
use crate::rng::Rng;
use glam::Vec3;

/// What each kind of harm is worth to iron, against what it is worth to flesh: teeth and knives do little to plate; weight
/// and lead do more, and heat does most.
pub fn bites(how: How) -> f32 {
    match how {
        How::Edge | How::Point | How::Bow | How::Whip => 0.35,
        How::Gun | How::Shot | How::Club | How::Fire => 0.6,
        How::Toxin => 0.0,
        How::Shock => 1.8,
        How::Plasma | How::Acid | How::Blast | How::Heavy => 1.25,
        _ => 1.0,
    }
}

/// How fast what is on fire burns down, and what eats eats itself up, in a second.
const BURNS: f32 = 0.09;
const EATS: f32 = 0.10;

impl Person {
    /// A blow lands on them, whatever they are made of.
    pub fn suffer(&mut self, h: &Hit, r: &mut Rng) -> Blow {
        let ph = self.pheno();
        let Some(d) = &mut self.droid else { return self.body.take(h, &ph.med, r) };
        let head = d.head;
        let mut b = d.struck(&mut self.body, h, r);
        if self.fate.deathless {
            // (whoever may not die may not go out like a lamp either)
            if b.killed {
                (d.head, d.on) = (head, true);
            }
            (b.killed, b.downed, d.boot) = (false, false, 0.0);
            d.shadow(&mut self.body);
        }
        b
    }
    /// The same, for whoever only knows where and how hard.
    pub fn hurt(&mut self, part: Part, how: How, power: f32, cover: f32, r: &mut Rng) -> Blow {
        self.suffer(&Hit { part, how, power, cover, place: None, touch: how == How::Shock }, r)
    }
    /// So many seconds of an android's own clock (`Droid::run`), for whoever has one. True if this was the end of it.
    pub fn tick(&mut self, dt: f32, r: &mut Rng) -> bool {
        let Some(d) = &mut self.droid else { return false };
        let head = d.head;
        let gone = d.run(&mut self.body, dt, r);
        if gone && self.fate.deathless {
            (d.head, d.on) = (head, true);
            d.shadow(&mut self.body);
        }
        gone && !self.fate.deathless
    }
    /// The whole of them as one number, a hundred for somebody with nothing wrong and nought for somebody who is finished.
    pub fn health(&self) -> f32 {
        self.droid.as_ref().map_or_else(|| self.body.health(), |d| d.health() * 100.0)
    }
}

impl Limb {
    /// Use and small harm, a little at a time. Less than a hundredth would be nothing at all however often it happened, so
    /// now and then it is a whole one. Says how many grades it cost.
    pub fn worn(&mut self, n: f32, r: &mut Rng) -> u8 {
        let n = n.max(0.0) / self.class.tough();
        let k = n.floor() + r.chance(n.fract()) as u8 as f32;
        // (a hair more, or rounding takes it off again)
        if k > 0.0 { self.wear_by((k + 0.02) * self.class.tough()) } else { 0 }
    }
}

impl Droid {
    /// What a blow at that part of a body finds. Where there is no arm it goes into what is behind it, and where there is no
    /// body, into the head.
    pub fn found(&self, p: Part) -> Seat {
        let s = Seat::of(p);
        if self.has(s) { s } else if s != Seat::Torso && self.torso.is_some() { Seat::Torso } else { Seat::Head }
    }

    /// A blow lands. `b` is only told of it.
    pub fn struck(&mut self, b: &mut Body, h: &Hit, r: &mut Rng) -> Blow {
        let seat = self.found(h.part);
        let hook = seat.hook();
        let (stop, jar, dead) = told(h.how);
        let volts = h.how == How::Shock;
        let l = self.limb_mut(seat).expect("it was found");
        // what is over it: something it has on, or its own shell, whichever is the thicker
        let cover = h.cover.max(l.model().can.guard * l.sound()).clamp(0.0, 1.0);
        let depth = (h.power * (1.0 - stop * cover) * r.range(0.75, 1.25) / 62.0).clamp(0.02, 1.4);
        let (cond, tough) = (l.class.conducts(), l.class.tough());
        let mut out = Blow { depth: depth.min(1.0), ..Blow::default() };

        // ---- what it costs
        out.broke = l.worn(100.0 * depth * bites(h.how), r) > 0;
        if h.how.lead() || matches!(h.how, How::Point | How::Bow | How::Beam) && depth > 0.25 {
            l.holes = l.holes.saturating_add(1);
        }
        match h.how {
            How::Fire | How::Plasma | How::Blast => l.get_on(Soil::Soot, 0.5 * depth),
            How::Acid => l.get_on(Soil::Rust, 0.4 * depth),
            _ => {}
        }
        let (gone, sound) = (l.broken(), l.sound());

        // ---- what it does to the rest of it
        let bare = 1.0 - 0.4 * cover;
        match h.how {
            // (a limb keeps most of it to itself; through the trunk every wire there is has it)
            How::Shock => b.shock = (b.shock + (0.35 + h.power * 0.022) * if hook.is_some() { 0.62 } else { 1.0 } * (1.0 - 0.3 * h.cover) * cond).min(1.0),
            How::Fire => b.alight = (b.alight + depth * 1.3 * bare).min(1.0),
            How::Plasma => b.alight = (b.alight + depth * 0.35).min(1.0),
            How::Cold => b.chill = (b.chill + depth * 1.5).min(1.0),
            How::Acid => b.acid = (b.acid + depth * 1.3).min(1.0),
            How::Sonic => b.ring = (b.ring + 0.3 + depth).min(1.0),
            How::Blast => b.ring = (b.ring + 0.5 + depth).min(1.0),
            _ => {}
        }
        if let Some(i) = hook {
            let n = dead * if volts { (depth + 0.25) * cond } else { depth };
            b.limp[i] = if gone { 1.0 } else { (b.limp[i] + n.min(1.0) * bare).min(1.0) };
            out.numbed = (b.limp[i] > 0.55).then_some(i);
        }

        // ---- and whether anybody is still in
        if seat == Seat::Head && gone {
            (self.on, self.boot) = (false, 0.0);
            out.killed = true;
        } else {
            // a good shake is enough, and it is enough sooner when there is not much holding it together
            let knock = if seat == Seat::Head { depth * jar / tough.sqrt() } else { 0.0 };
            if knock > 0.40 + 0.55 * sound * r.f32() || b.shock >= 0.92 {
                self.boot = self.boot.max(r.range(6.0, 11.0) + 9.0 * knock.min(1.5) + if volts { 5.0 * cond } else { 0.0 });
            }
        }
        self.shadow(b);
        out.downed = b.wits < 0.18 || b.shock > 0.85;
        out
    }

    /// So many seconds of its own clock: what was shaken settles, what burns burns out, and whoever went dark comes round
    /// again. True if this was the end of it.
    pub fn run(&mut self, b: &mut Body, dt: f32, r: &mut Rng) -> bool {
        let dt = dt.max(0.0);
        // as much as the flames get through before they are out, whether that is looked at twenty times a second or once an hour
        let gone_through = |a: f32| a * a * (0.025 + 0.033 * a);
        let fire = 84.0 * (gone_through(b.alight) - gone_through((b.alight - BURNS * dt).max(0.0))) / BURNS;
        if fire > 0.0 {
            let has: Vec<Seat> = self.all().map(|q| q.0).collect();
            // (it is the clothes that burn, and there are none on a head)
            let s = if has.len() > 1 { has[1 + r.below(has.len() - 1)] } else { Seat::Head };
            if let Some(l) = self.limb_mut(s) {
                l.worn(fire, r);
                l.get_on(Soil::Soot, if r.chance((fire * 0.04).min(1.0)) { 0.07 } else { 0.0 });
            }
        }
        let eaten = 2.2 * (b.acid.powi(2) - (b.acid - EATS * dt).max(0.0).powi(2)) / (2.0 * EATS);
        if eaten > 0.0 {
            let s = if self.torso.is_some() { Seat::Torso } else { Seat::Head };
            if let Some(l) = self.limb_mut(s) {
                l.worn(eaten, r);
            }
        }
        b.alight = (b.alight - BURNS * dt).max(0.0);
        b.acid = (b.acid - EATS * dt).max(0.0);
        b.shock = (b.shock - 0.22 * dt).max(0.0);
        b.ring = (b.ring - 0.05 * dt).max(0.0);
        b.chill = (b.chill - 0.07 * dt).max(0.0);
        b.limp.iter_mut().for_each(|l| *l = (*l - 0.055 * dt).max(0.0));
        self.boot = (self.boot - dt).max(0.0);
        let gone = self.head.broken();
        if gone {
            self.on = false;
        }
        self.shadow(b);
        gone
    }

    /// What whoever looks at its `Body` may believe: that there is no blood missing and no fever, which limbs are not there
    /// and which only hang there, and whether anybody is in.
    pub fn shadow(&self, b: &mut Body) {
        let lost = Seat::LIMBS.into_iter().filter(|s| self.torso.is_none() || self.lacks().any(|q| q == *s)).flat_map(chain).fold(0u32, |k, p| k | 1 << p as u32);
        let plain = Body::default();
        *b = Body {
            lost,
            wits: if self.on && self.boot <= 0.0 { 1.0 } else { 0.0 },
            limp: [0, 1, 2, 3].map(|i| if self.limbs[i].is_some_and(|l| l.broken()) { 1.0 } else { b.limp[i] }),
            scars: std::mem::take(&mut b.scars),
            shock: b.shock,
            alight: b.alight,
            acid: b.acid,
            chill: b.chill,
            ring: b.ring,
            ..plain
        };
    }
}

/// What of a body goes with an arm or a leg.
fn chain(s: Seat) -> [Part; 3] {
    match s {
        Seat::ArmL => [Part::UpArmL, Part::ForeArmL, Part::HandL],
        Seat::ArmR => [Part::UpArmR, Part::ForeArmR, Part::HandR],
        Seat::LegL => [Part::ThighL, Part::ShinL, Part::FootL],
        _ => [Part::ThighR, Part::ShinR, Part::FootR],
    }
}

impl Stage {
    /// What `bodies` is for those who have no blood: one tick of whoever is `i`th on the stage.
    pub(super) fn ticks_over(&mut self, i: usize, dt: f32) {
        let Some(a) = &self.live[i] else { return };
        // (whoever has nothing to stand on does not fall down)
        let (id, down, head) = (a.id, a.put || matches!(a.react, React::Down { .. }), a.eye());
        let mut r = self.rng.fork("iron");
        let q = self.soc.p_mut(id);
        let dark = |q: &Person| q.droid.as_ref().is_some_and(|d| d.boot > 0.0);
        let was = dark(q);
        let gone = q.tick(dt, &mut r);
        let (on, back) = (q.droid.as_ref().is_some_and(|d| d.on), was && !dark(q));
        let key = q.look_key();
        if let Some(a) = &mut self.live[i] {
            a.look_key = key;
        }
        if gone {
            self.kill(id, 0, "burnt out");
        } else if on && !self.soc.p(id).body.conscious() && !down {
            if let Some(a) = self.get_mut(id) {
                a.react = React::Down { t: 4.0 };
            }
        } else if back {
            // the lamps come on
            self.events.push(Event::Sound { name: "servo", at: head - Vec3::Y * 0.1, loud: 0.5 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::item::Arm;
    use super::super::made::{android, Draft};
    use super::super::person::Role;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::style::KURO;
    use crate::droid::{Class, Go};
    use crate::time::Clock;

    fn one(c: Class, seed: u64) -> (Person, Rng) {
        let mut r = Rng::new(seed);
        (android(77, &Draft::new(c, Role::None, 0, KURO), &Clock::new(crate::civ::history::NOW, 4), &mut r), r)
    }
    fn droid(p: &Person) -> &Droid {
        p.droid.as_ref().expect("it was made")
    }

    /// Every kind of harm, on every kind of them, wherever it lands: it comes out of the part that was hit, and of no other;
    /// nothing runs out of anybody; and there is always something there that a number can be put to.
    #[test]
    fn it_comes_out_of_the_part() {
        for c in Class::ALL {
            for how in How::ALL {
                for part in Part::ALL {
                    let (mut p, mut r) = one(c, 5);
                    let was = droid(&p).clone();
                    let b = p.suffer(&Hit { part, how, power: 45.0, cover: 0.0, place: None, touch: true }, &mut r);
                    let (d, hit) = (droid(&p), was.found(part));
                    for s in Seat::ALL {
                        let (a, z) = (was.limb(s).map(|l| l.sound()), d.limb(s).map(|l| l.sound()));
                        if s != hit || how == How::Toxin { assert_eq!(a, z, "{c:?} {how:?} at the {}, and the {}", part.name(), s.name()) } else { assert!(z < a, "{c:?} {how:?} at the {}: {a:?} {z:?}", part.name()) }
                    }
                    assert!(p.body.wounds.is_empty() && p.body.blood == 1.0 && p.body.toxin == 0.0 && p.body.scars.is_empty() && b.depth.is_finite());
                    assert!(!b.killed && !b.severed && b.depth > 0.0);
                    // and an hour later there is nothing the matter with it but that
                    assert!(!p.tick(3600.0, &mut r));
                    let b = &p.body;
                    assert!(b.conscious() && b.shock == 0.0 && b.alight == 0.0 && b.acid == 0.0 && b.chill == 0.0 && b.ring == 0.0 && droid(&p).boot == 0.0, "{c:?} {how:?}: {b:?}");
                }
            }
        }
    }

    /// Porcelain goes sooner than plate; and one blow of a hammer costs more than one of a knife.
    #[test]
    fn porcelain_and_plate() {
        let blows = |c: Class, how: How| {
            let (mut p, mut r) = one(c, 8);
            (1..).find(|_| { p.hurt(Part::UpArmR, how, 40.0, 0.0, &mut r); droid(&p).limb(Seat::ArmR).is_none_or(|l| l.broken()) }).expect("in the end")
        };
        let v = [Class::Nandroid, Class::Fembot, Class::Basic, Class::Labor].map(|c| (blows(c, How::Crush), blows(c, How::Edge)));
        assert!(v.windows(2).all(|w| w[0].0 <= w[1].0) && v[0].0 * 3 < v[3].0 && v.iter().all(|q| q.0 < q.1), "{v:?}");
        // it hangs there and does nothing, and goes on hanging there
        let (mut p, mut r) = one(Class::Nandroid, 8);
        while droid(&p).limb(Seat::ArmR).is_some_and(|l| !l.broken()) {
            p.hurt(Part::HandR, How::Crush, 40.0, 0.0, &mut r);
        }
        p.tick(900.0, &mut r);
        assert!(p.body.limp[1] == 1.0 && p.body.arms()[1] == 0.0 && p.body.arms()[0] == 1.0 && droid(&p).able().hands == 1);
        assert_eq!(p.body.look_key(), Body::default().look_key(), "and nobody has to paint a wound on it");
    }

    /// What is not there cannot be hit: an arm that is gone lets it through to the body, and where there is no body it is the
    /// head that has it.
    #[test]
    fn what_is_not_there() {
        let (mut p, mut r) = one(Class::Basic, 3);
        let d = p.droid.as_mut().expect("made");
        d.take(Seat::ArmL);
        assert_eq!([Part::HandL, Part::HandR, Part::Head, Part::ShinL].map(|q| d.found(q)), [Seat::Torso, Seat::ArmR, Seat::Head, Seat::LegL]);
        p.refitted();
        assert!(p.body.arms()[0] == 0.0 && p.body.arms()[1] == 1.0 && !p.body.has(Part::ForeArmL));
        p.droid.as_mut().expect("made").take(Seat::Torso);
        p.refitted();
        assert_eq!((p.body.arms(), p.body.legs()), ([0.0; 2], [0.0; 2]));
        assert!(Part::ALL.iter().all(|q| droid(&p).found(*q) == Seat::Head));
        p.hurt(Part::Belly, How::Blunt, 30.0, 0.0, &mut r);
        assert!(droid(&p).head.sound() < 1.0 && p.gait() == 0.0);
    }

    /// A good knock on the head puts the light out, and it comes on again. Only when there is nothing left of the head is there
    /// nobody left; unless somebody has said that this one is not to die.
    #[test]
    fn out_and_on_again() {
        let (mut p, mut r) = one(Class::Fembot, 4);
        let mut dark = 0;
        for _ in 0..40 {
            let b = p.hurt(Part::Head, How::Gun, 30.0, 0.0, &mut r);
            if b.killed { break }
            if b.downed {
                dark += 1;
                assert!(!p.body.conscious() && droid(&p).boot > 4.0 && droid(&p).on);
                let secs = droid(&p).boot;
                assert!(!p.tick(secs * 0.5, &mut r) && !p.body.conscious());
                assert!(!p.tick(secs * 0.6, &mut r) && p.body.conscious(), "it never came round");
            }
        }
        assert!(dark > 1 && droid(&p).head.broken() && !droid(&p).on, "{dark}");
        let (mut p, mut r) = one(Class::Nandroid, 4);
        p.fate.deathless = true;
        for _ in 0..200 {
            let b = p.hurt(Part::Head, How::Heavy, 90.0, 0.0, &mut r);
            assert!(!b.killed && !b.downed && !p.tick(1.0, &mut r) && droid(&p).on && droid(&p).head.grade > 0 && p.body.conscious());
        }
    }

    /// The current goes through fine work like water; a loader hardly blinks.
    #[test]
    fn what_a_prod_does() {
        let touch = |c: Class| { let (mut p, mut r) = one(c, 6); let b = p.hurt(Part::Chest, How::Shock, 13.0, 0.0, &mut r); (p.body.shock, b.downed, droid(&p).boot) };
        let v = Class::ALL.map(touch);
        assert!(v[Class::Nandroid as usize].1 && v[Class::Nandroid as usize].2 > 5.0, "{v:?}");
        assert!(!v[Class::Labor as usize].1 && v[Class::Labor as usize].0 < 0.4 && v[Class::Basic as usize].2 == 0.0, "{v:?}");
        // an arm keeps most of it to itself, and is numb
        let (mut p, mut r) = one(Class::Basic, 6);
        let b = p.hurt(Part::ForeArmR, How::Shock, 13.0, 0.0, &mut r);
        assert!(b.numbed == Some(1) && p.body.limp[1] > 0.55 && p.body.shock < v[Class::Basic as usize].0);
        p.tick(30.0, &mut r);
        assert!(p.body.limp[1] == 0.0);
    }

    /// Five hundred quarrels that nobody saw. They are the worse for it, and not one of them has bled.
    #[test]
    fn out_of_sight_as_well() {
        let mut s = world(5);
        let v: Vec<super::super::person::Id> = super::super::made::tests::everyone(&s).filter(|p| !p.put()).map(|p| p.id).take(24).collect();
        let mut dead = 0;
        for k in 0..500 {
            let (a, b) = (v[k % v.len()], v[(k * 7 + 3) % v.len()]);
            if a == b || !s.p(a).alive() || !s.p(b).alive() {
                continue;
            }
            s.quarrel_for_test(a, b);
            let p = s.p(b);
            assert!(p.body.blood == 1.0 && p.body.wounds.is_empty() && p.alive() != droid(p).head.broken(), "{}: {}", p.name(), p.cause);
            dead += !p.alive() as usize;
        }
        let hurt = v.iter().map(|i| s.p(*i).health()).sum::<f32>() / v.len() as f32;
        eprintln!("{dead} of {} did not get up; {hurt:.0} left in the rest", v.len());
        assert!(v.iter().filter(|i| s.p(**i).alive()).all(|i| { let p = s.p(*i); p.body.conscious() || droid(p).boot > 0.0 || !droid(p).on }));
    }

    /// In sight: sparks, and no blood on anybody; down when the light goes out, and up again by itself.
    #[test]
    fn struck_in_the_street() {
        let mut st = Stage::new(world(5), floor());
        let id = super::super::made::tests::one(&mut st.soc, Class::Fembot);
        st.put_here(id, Vec3::new(5.0, 64.0, 5.0));
        st.glance_for_test();
        let by = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&st.soc.clock) }).expect("somebody");
        for how in [How::Edge, How::Gun, How::Club, How::Shock] {
            let arm = Arm { how, damage: 24.0, reach: 2.0, flies: how.lead(), ..Arm::BARE };
            st.events.clear();
            st.wound_at(id, by, 0.68, 0.0, 0.0, &arm, 1.0, Vec3::NEG_X);
            assert!(st.events.iter().any(|e| matches!(e, Event::Spark { .. })) && !st.events.iter().any(|e| matches!(e, Event::Blood { .. })), "{how:?}");
        }
        assert!(st.soc.p(id).wear.items.iter().chain(&st.soc.p(by).wear.items).all(|g| g.blood == 0.0));
        let mut knocks = 0;
        while st.soc.p(id).body.conscious() && knocks < 30 {
            st.wound_at(id, 0, 0.93, 0.0, 0.0, &Arm { how: How::Club, damage: 40.0, reach: 2.0, ..Arm::BARE }, 1.0, Vec3::NEG_X);
            knocks += 1;
        }
        assert!(st.soc.p(id).alive() && !st.soc.p(id).body.conscious());
        st.glance_for_test();
        st.sit_in_loud(0.05);
        assert!(st.get(id).is_some_and(|a| matches!(a.react, React::Down { .. })));
        st.events.clear();
        for _ in 0..900 {
            st.glance_for_test();
            st.sit_in_loud(0.05);
        }
        assert!(st.soc.p(id).body.conscious() && st.get(id).is_some_and(|a| !matches!(a.react, React::Down { .. })), "it is still lying there");
        assert!(st.events.iter().all(|e| !matches!(e, Event::Blood { .. })) && st.soc.p(id).droid.as_ref().is_some_and(|d| d.go() == Go::Walk));
    }
}
