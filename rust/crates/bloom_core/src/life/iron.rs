//! What harm does to somebody who was put together: it comes out of the part it lands on.
//!
//! There is nothing in an android that festers or closes again by itself. A blow goes into a part, and what it costs is
//! what that part is still worth (`Limb::wear_by`), by what it is cased in (`Skin`): a blade skates on plate and takes a
//! flake out of porcelain, a club dents sheet and shatters whatever was fired in a kiln, and what is frozen through goes
//! like glass whoever made it. A joint holds as long as it is any good. When more pulls at it than it can hold, all at
//! once or a pellet at a time, the limb comes away (`Droid::let_go`), a grade the worse for it, and lies in the road like
//! anything else that has been dropped. Whoever loses the trunk is a head on the ground, and awake.
//!
//! Current is another matter. Whatever else is done to them is done to something they have on; this is done to them.
//! What it does is in `SEIZES`, a line for each class, and what goes on afterwards is in `spark`: how long it has hold of
//! them, what is left hanging when it lets go, what runs out, what goes on burning, and how they talk.
//!
//! A blow on the head that would have been the end of somebody else is a darkness of some seconds, and then a light coming
//! on. The end of it is when there is nothing left of the head.
//!
//! `Person::suffer` is the one door for all of this, for those who are made and for those who were born. Nothing else lays
//! a hand on a `Body`: whoever forgets that has an android that bleeds.
//!
//! The `Body` of an android is only its shadow (`Droid::shadow`): which limbs are not there, which will not answer, whether
//! anybody is in. Half the world reads that off a `Body`, and may go on doing it.

use super::item::{Arm, How};
use super::med::{told, Blow, Body, Hit, Part};
use super::person::Person;
use super::spark::{Shed, Wires};
use crate::droid::code::Cast;
use crate::droid::form::Figure;
use crate::droid::{Class, Droid, Limb, Seat, Soil};
use crate::rng::Rng;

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

/// What a part is cased in. A blow finds that before it finds anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Skin {
    /// fired, and glazed. It does not dent
    Porcelain,
    /// a shell in twenty coats of lacquer. It crazes, and in a fire it blisters
    Lacquer,
    /// poured into a mould, a thousand to the day. It cracks along a line
    Casting,
    /// plate, with bolts through it
    Plate,
    /// sheet, folded and painted. It dents if one leans on it
    Sheet,
}
impl Skin {
    pub const ALL: [Skin; 5] = [Skin::Porcelain, Skin::Lacquer, Skin::Casting, Skin::Plate, Skin::Sheet];
    pub fn of(c: Class) -> Skin {
        match c { Class::Nandroid => Skin::Porcelain, Class::Fembot => Skin::Lacquer, Class::Basic => Skin::Casting, Class::Labor => Skin::Plate, Class::Misc => Skin::Sheet }
    }
    pub fn name(self) -> &'static str {
        ["porcelain", "lacquer", "casting", "plate", "sheet"][self as usize]
    }
    /// How that kind of harm gets on with it, an ordinary casting being 1.
    pub fn gives(self, how: How) -> f32 {
        use How::*;
        match self {
            Skin::Porcelain => match how { Edge | Point | Bow | Whip => 2.7, Blunt | Club | Crush | Force => 1.9, Sonic => 1.8, Cold => 1.6, Gun | Shot => 1.4, Blast => 1.3, Fire => 0.7, Acid => 0.6, _ => 1.0 },
            Skin::Lacquer => match how { Fire => 1.5, Acid => 1.3, Edge | Point | Bow | Whip | Plasma => 1.2, _ => 1.0 },
            Skin::Casting => 1.0,
            Skin::Plate => match how { Edge | Point | Bow | Whip => 0.4, Fire => 0.6, Gun | Shot => 0.65, Blunt | Club => 0.7, Cold => 0.8, Acid => 1.3, _ => 1.0 },
            Skin::Sheet => match how { Acid => 1.5, Blunt | Club | Crush | Gun | Shot => 1.2, Edge | Point | Bow => 1.1, Fire => 0.9, _ => 1.0 },
        }
    }
    /// How readily a joint of it comes apart. Porcelain is strung on a cord, like any doll; plate is bolted.
    pub fn parts(self) -> f32 {
        [1.25, 1.0, 1.05, 0.5, 1.2][self as usize]
    }
}

/// How hard each kind of harm pulls at a joint, for how deep it goes.
fn tears(how: How) -> f32 {
    match how {
        How::Blast => 1.7,
        How::Heavy => 1.35,
        How::Edge | How::Crush => 1.15,
        How::Shot => 1.1,
        How::Plasma => 1.05,
        How::Beam => 1.0,
        How::Force => 0.9,
        How::Club => 0.8,
        How::Gun | How::Acid => 0.7,
        How::Blunt | How::Cold => 0.5,
        How::Point | How::Bow => 0.35,
        How::Fire | How::Whip | How::Sonic => 0.25,
        // (these pull at something else)
        How::Shock | How::Toxin => 0.0,
    }
}
/// Does it go in, so that something can come out?
fn pierces(how: How) -> bool {
    how.lead() || matches!(how, How::Point | How::Bow | How::Beam | How::Plasma)
}
/// Is it a blow, and not a stain, a sound, or a change in the weather? What is frozen is afraid of those.
fn knocks(how: How) -> bool {
    pierces(how) || matches!(how, How::Blunt | How::Club | How::Crush | How::Force | How::Blast | How::Edge | How::Whip)
}

/// What current does to each class of them.
#[derive(Clone, Copy, Debug)]
pub struct Seizes {
    /// for how long it has hold of them, seconds: at the least, and how much more for more of it
    pub least: f32,
    pub more: f32,
    /// how much of that is a matter of will
    pub fights: f32,
    /// how much of it, all told, before the light goes out when it lets go; and for how long, at the least and for more
    pub out: f32,
    pub dark: f32,
    pub darker: f32,
    /// how dead it leaves everything it has been through
    pub slack: f32,
    /// what it does to the voice, and how many seconds it is until all of that has come back
    pub garble: f32,
    pub mends: f32,
}
pub const SEIZES: [Seizes; 5] = [
    // it stops; and then it begins again at the beginning
    Seizes { least: 1.3, more: 0.8, fights: 0.0, out: 0.45, dark: 3.2, darker: 2.6, slack: 0.0, garble: 0.55, mends: 45.0 },
    // she was made to look well whatever is done to her, and she does what she can
    Seizes { least: 1.6, more: 3.2, fights: 0.7, out: 1.15, dark: 4.0, darker: 2.5, slack: 0.35, garble: 0.6, mends: 110.0 },
    // there is nothing in there to stop it. All of it goes everywhere
    Seizes { least: 4.0, more: 8.0, fights: 0.0, out: 0.80, dark: 5.0, darker: 5.0, slack: 0.85, garble: 1.0, mends: 280.0 },
    // there is so much of this one
    Seizes { least: 0.4, more: 0.9, fights: 0.2, out: 1.6, dark: 6.0, darker: 2.0, slack: 0.0, garble: 0.2, mends: 25.0 },
    // whatever it does, all of it at once
    Seizes { least: 1.8, more: 2.4, fights: 0.0, out: 0.75, dark: 2.5, darker: 2.0, slack: 0.3, garble: 0.8, mends: 70.0 },
];
/// However often it is done to them, and with whatever: then it lets go.
pub const LONGEST: f32 = 30.0;

/// What whoever is in there brings to it.
#[derive(Clone, Copy, Debug)]
pub struct Grit {
    /// how well they have themselves in hand, 0..1
    pub will: f32,
    /// somebody has said that this one is not to die: nor may it go out like a lamp, or lose its head
    pub deathless: bool,
}

/// How fast what is on fire burns down, and what eats eats itself up, in a second.
const BURNS: f32 = 0.09;
const EATS: f32 = 0.10;

impl Person {
    /// A blow lands on them, whatever they are made of.
    pub fn suffer(&mut self, h: &Hit, r: &mut Rng) -> Blow {
        let ph = self.pheno();
        let Some(d) = &mut self.droid else { return self.body.take(h, &ph.med, r) };
        let g = Grit { will: ph.temper.self_control, deathless: self.fate.deathless };
        let b = d.struck(&mut self.body, h, &g, r);
        if b.severed {
            self.refitted();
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
        }
        if self.body.wires.as_ref().is_some_and(|w| !w.off.is_empty()) {
            // (what has been eaten through has come away)
            self.refitted();
        } else if let Some(d) = &self.droid {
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
    pub fn struck(&mut self, b: &mut Body, h: &Hit, g: &Grit, r: &mut Rng) -> Blow {
        let seat = self.found(h.part);
        let hook = seat.hook();
        let (stop, jar, dead) = told(h.how);
        let (cold, eaten) = (b.chill, b.acid);
        let l = self.limb_mut(seat).expect("it was found");
        // what is over it: something it has on, or its own shell, whichever is the thicker
        let cover = h.cover.max(l.model().can.guard * l.sound()).clamp(0.0, 1.0);
        let depth = (h.power * (1.0 - stop * cover) * r.range(0.75, 1.25) / 62.0).clamp(0.02, 1.4);
        let (skin, tough) = (Skin::of(l.class), l.class.tough());
        let mut out = Blow { depth: depth.min(1.0), ..Blow::default() };

        // ---- what it costs. What is frozen through is as brittle as glass
        let frail = if knocks(h.how) { 1.0 + 0.9 * cold } else { 1.0 };
        out.broke = l.worn(100.0 * depth * bites(h.how) * skin.gives(h.how) * frail, r) > 0;
        if g.deathless && seat == Seat::Head && l.broken() {
            (l.grade, l.wear) = (1, 0);
        }
        if h.how.lead() || matches!(h.how, How::Point | How::Bow | How::Beam) && depth > 0.25 {
            // (what was meant for something larger goes out again on the other side)
            l.holes = l.holes.saturating_add(1 + (matches!(h.how, How::Heavy | How::Beam) && depth > 0.5) as u8);
        }
        match h.how {
            How::Fire | How::Plasma | How::Blast => {
                l.get_on(Soil::Soot, 0.5 * depth);
                if l.coat != 0 && r.chance(depth) {
                    // whatever somebody has sprayed on it is the first thing to come up in blisters
                    l.coat = 0;
                }
            }
            How::Acid => l.get_on(Soil::Rust, 0.4 * depth),
            _ => {}
        }
        let (gone, sound) = (l.broken(), l.sound());

        // ---- what it does to the rest of it
        let bare = 1.0 - 0.4 * cover;
        match h.how {
            How::Fire => b.alight = (b.alight + depth * 1.3 * bare).min(1.0),
            How::Plasma => b.alight = (b.alight + depth * 0.35).min(1.0),
            How::Cold => b.chill = (b.chill + depth * 1.5).min(1.0),
            How::Acid => b.acid = (b.acid + depth * 1.3).min(1.0),
            How::Sonic => b.ring = (b.ring + 0.3 + depth).min(1.0),
            How::Blast => b.ring = (b.ring + 0.5 + depth).min(1.0),
            _ => {}
        }
        if let Some(i) = hook.filter(|_| h.how != How::Shock) {
            b.limp[i] = if gone { 1.0 } else { (b.limp[i] + (dead * depth).min(1.0) * bare).min(1.0) };
        }

        // ---- what it has opened
        let mut w = b.wires.take().unwrap_or_default();
        match h.how {
            How::Acid => w.eats = 1 + seat.i() as u8,
            // (a voice is a small thing on two springs)
            How::Sonic => w.garble = (w.garble + 0.25 + 0.5 * depth).min(1.0),
            How::Plasma | How::Beam => w.smoulder = (w.smoulder + 0.35 * depth).min(1.0),
            _ => {}
        }
        if seat == Seat::Head && !gone && !g.deathless {
            // one of the lamps in there was on
            let goes = match h.part {
                Part::EyeR | Part::EyeL if !matches!(h.how, How::Shock | How::Cold | How::Toxin | How::Sonic) => depth > 0.10,
                _ if h.how == How::Shock => r.chance(0.16 * self.head.class.conducts()),
                _ => out.broke && depth > 0.12 && r.chance(0.35),
            };
            out.blinded = goes && w.bursts(h.part, self.head.mended, r);
        }
        if seat == Seat::Torso && pierces(h.how) && depth > 0.3 && r.chance(0.55 * depth) {
            // that was the cell
            w.drain = (w.drain + r.range(0.6, 2.4) * depth).min(6.0);
        }
        if seat == Seat::Head && depth > 0.25 && knocks(h.how) {
            // what holds it to its orders sits just behind the eyes
            self.govern = (self.govern - 0.05 * depth).max(0.0);
        }

        // ---- whether it holds
        let pull = depth * tears(h.how) * skin.parts() * (1.0 + 1.3 * cold) * (1.0 + 0.9 * eaten) * r.range(0.8, 1.2);
        if pull > 0.0 {
            out.severed = self.comes_apart(&mut w, h, seat, pull, g, r);
        }

        // ---- and whether anybody is still in
        if h.how == How::Shock {
            self.jolted(b, &mut w, h, seat, depth, g, &mut out, r);
        }
        if seat == Seat::Head && self.head.broken() {
            (self.on, self.boot) = (false, 0.0);
            out.killed = true;
        } else {
            // a good shake is enough, and it is enough sooner when there is not much holding it together
            let knock = if seat == Seat::Head && h.how != How::Shock { depth * jar / tough.sqrt() } else { 0.0 };
            if knock > 0.40 + 0.55 * sound * r.f32() && !g.deathless {
                self.boot = self.boot.max(r.range(6.0, 11.0) + 9.0 * knock.min(1.5));
                w.fit = 0.0;
            }
        }
        out.numbed = hook.filter(|i| b.limp[*i] > 0.55 && self.limbs[*i].is_some());
        b.wires = Some(w);
        self.shadow(b);
        // (whoever is not to die is not to be put on the floor by it either: it hurts, and that is all it does)
        out.downed = !out.killed && !g.deathless && (b.wits < 0.18 || b.shock > 0.85 && b.wires.as_ref().is_none_or(|w| w.fit <= 0.0));
        out
    }

    /// Something pulls at a joint. A joint is as good as the part that hangs from it, and it does not forget a pull at once:
    /// eight pellets are one good tug. True if anything has come away.
    fn comes_apart(&mut self, w: &mut Wires, h: &Hit, seat: Seat, pull: f32, g: &Grit, r: &mut Rng) -> bool {
        let mut off = false;
        let all = h.how == How::Blast;
        for (i, s) in Seat::LIMBS.into_iter().enumerate() {
            let Some(l) = self.limbs[i] else { continue };
            if s == seat {
                w.strain[i] += pull;
            } else if all {
                // (it is round all of them at once)
                w.strain[i] += pull * r.range(0.15, 0.85);
            }
            if w.strain[i] > 0.50 + 0.80 * l.sound() {
                off |= self.let_go(w, s, h.how);
            }
        }
        let Some(t) = self.torso.filter(|_| !g.deathless) else { return off };
        // the neck is a joint like any other, and there is rather more hanging from it
        w.strain[4] += pull * if h.part == Part::Neck { 1.0 } else if seat == Seat::Head { 0.45 } else if all { 0.4 } else { 0.0 };
        if t.broken() && seat == Seat::Torso || w.strain[4] > 0.90 + 0.60 * t.sound().min(self.head.sound()) {
            off |= self.let_go(w, Seat::Torso, h.how);
        }
        off
    }
    /// It comes away. The end that is still on it goes on sparking for a while, and dripping.
    pub fn let_go(&mut self, w: &mut Wires, s: Seat, how: How) -> bool {
        let own = s.i().checked_sub(1).map_or(0.0, |i| self.own[i]);
        let Some(lump) = self.take(s) else { return false };
        if s == Seat::Torso {
            // (whatever was wrong with that body has gone with it)
            (w.torn, w.strain, w.drain) = ([0.0; 6], [0.0; 5], 0.0);
            w.torn[0] = 1.0;
        } else {
            w.torn[s.i()] = 1.0;
            w.strain[s.hook().expect("a limb")] = 0.0;
        }
        w.off.push(Shed { seat: s, lump, how, own, told: false });
        true
    }

    /// Current. Whatever runs on it has no way of keeping it out: it goes in at a hand, and it is everywhere.
    #[allow(clippy::too_many_arguments)]
    fn jolted(&mut self, b: &mut Body, w: &mut Wires, h: &Hit, seat: Seat, depth: f32, g: &Grit, out: &mut Blow, r: &mut Rng) {
        let class = self.class();
        let s = &SEIZES[class as usize];
        // (somebody else's arm lets as much of it through as it lets through)
        let cond = (self.limb(seat).map_or(class, |l| l.class).conducts() * class.conducts()).sqrt();
        // a limb keeps some of it to itself; through the trunk every wire there is has it
        let jolt = (0.35 + h.power * 0.022) * if seat.hook().is_some() { 0.62 } else { 1.0 } * (1.0 - 0.3 * h.cover) * cond;
        let all = b.shock + jolt;
        let secs = (s.least + s.more * jolt.min(1.6)) * (1.0 + s.fights * (0.5 - g.will));
        w.fit = (w.fit.max(secs) + 0.4 * w.fit.min(secs)).min(LONGEST);
        w.of = w.fit;
        w.grip = w.grip.max(jolt).clamp(0.12, 0.9);
        // (nobody is out while it has hold of them. That comes afterwards)
        b.shock = all.min(0.9);
        if all > s.out && !g.deathless {
            w.after = w.after.max(s.dark + s.darker * jolt.min(1.6));
        }
        w.garble = w.garble.max(s.garble * jolt.min(1.0));
        w.slack = w.slack.max(s.slack * jolt.min(1.0));
        if let Some(i) = seat.hook() {
            b.limp[i] = (b.limp[i] + (2.6 * (depth + 0.25) * cond).min(1.0)).min(1.0);
        }
        if seat == Seat::Head {
            self.govern = (self.govern - 0.04 * jolt).max(0.0);
        }
        if seat != Seat::Head && !g.deathless && r.chance(0.055 * cond * jolt.min(1.5)) {
            // (it got as far as the eyes)
            out.blinded = w.bursts(Part::Head, self.head.mended, r);
        }
        // more than it was wired for goes looking for another way out
        w.smoulder = (w.smoulder + 0.30 * (jolt - 0.5).max(0.0)).min(1.0);
        out.winded = false;
    }

    /// So many seconds of its own clock: what was shaken settles, what burns burns out, and whoever went dark comes round
    /// again. True if this was the end of it.
    pub fn run(&mut self, b: &mut Body, dt: f32, r: &mut Rng) -> bool {
        let dt = dt.max(0.0);
        let class = self.class();
        let s = &SEIZES[class as usize];
        let mut w = b.wires.take().unwrap_or_default();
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
            // and when they are out, what is inside has only just caught
            w.smoulder = w.smoulder.max(0.75 * b.alight);
        }
        let inside = Wires::burnt(w.smoulder, dt);
        if inside > 0.0 {
            let s = if self.torso.is_some() { Seat::Torso } else { Seat::Head };
            if let Some(l) = self.limb_mut(s) {
                l.worn(inside, r);
            }
        }
        let eaten = 2.2 * (b.acid.powi(2) - (b.acid - EATS * dt).max(0.0).powi(2)) / (2.0 * EATS);
        if eaten > 0.0 {
            // it goes on where it went in, and at the seams first
            let at = Seat::ALL.into_iter().find(|q| 1 + q.i() as u8 == w.eats && self.has(*q)).unwrap_or(if self.torso.is_some() { Seat::Torso } else { Seat::Head });
            if let Some(l) = self.limb_mut(at) {
                l.worn(eaten * Skin::of(l.class).gives(How::Acid), r);
                if l.broken() && at.hook().is_some() {
                    self.let_go(&mut w, at, How::Acid);
                }
            }
        }
        b.alight = (b.alight - BURNS * dt).max(0.0);
        b.acid = (b.acid - EATS * dt).max(0.0);
        if b.acid <= 0.0 {
            w.eats = 0;
        }
        b.ring = (b.ring - 0.05 * dt).max(0.0);
        b.chill = (b.chill - 0.07 * dt).max(0.0);
        // ---- the current has hold of it; and then it lets go, and whatever it was holding up comes down
        let left = (dt - w.fit).max(0.0);
        if w.fit > 0.0 {
            w.fit = (w.fit - dt).max(0.0);
            if w.fit > 0.0 {
                b.shock = b.shock.clamp(w.grip, 0.9);
            } else {
                self.boot = self.boot.max(w.after);
                for (i, l) in b.limp.iter_mut().enumerate() {
                    // (not all of them alike)
                    *l = l.max(w.slack * [1.0, 0.92, 0.80, 0.86][i]);
                }
                (w.after, w.slack, w.grip, w.of) = (0.0, 0.0, 0.0, 0.0);
            }
        }
        b.shock = (b.shock - 0.22 * left).max(0.0);
        // a dead arm is a dead arm for longer, the finer the work
        let wakes = 0.055 / (1.0 + 1.8 * s.slack);
        b.limp.iter_mut().for_each(|l| *l = (*l - wakes * left).max(0.0));
        self.boot = (self.boot - left).max(0.0);
        w.settle(dt, s.mends);
        let gone = self.head.broken();
        if gone {
            self.on = false;
        }
        b.wires = Some(w);
        self.shadow(b);
        gone
    }

    /// What whoever looks at its `Body` may believe: that there is no blood missing and no fever, which limbs are not there
    /// and which only hang there, and whether anybody is in.
    pub fn shadow(&self, b: &mut Body) {
        let lost = Seat::LIMBS.into_iter().filter(|s| self.torso.is_none() || self.lacks().any(|q| q == *s)).flat_map(chain).fold(0u32, |k, p| k | 1 << p as u32);
        let mut wires = b.wires.take();
        if let Some(w) = &mut wires {
            w.note(self);
        }
        // (an eye with nothing lit behind it is as good as none)
        let lost = wires.as_ref().map_or(lost, |w| [Part::EyeR, Part::EyeL].into_iter().zip(w.blind).fold(lost, |k, (p, out)| k | (out as u32) << p as u32));
        let plain = Body::default();
        *b = Body {
            lost,
            wits: if self.on && self.boot <= 0.0 { 1.0 } else { 0.0 },
            limp: [0, 1, 2, 3].map(|i| if self.limbs[i].is_some_and(|l| l.broken()) { 1.0 } else if self.limbs[i].is_none() { 0.0 } else { b.limp[i] }),
            scars: std::mem::take(&mut b.scars),
            shock: b.shock,
            alight: b.alight,
            acid: b.acid,
            chill: b.chill,
            ring: b.ring,
            wires: wires.filter(|w| !w.quiet()),
            ..plain
        };
    }

    /// Which part of a body a blow finds on one that was put together: by where its own joints are, and not by where those
    /// of somebody born would be. `h` is 0 at the lowest of it and 1 at the crown.
    pub fn part_at(&self, h: f32, side: f32, turn: f32, r: &mut Rng) -> Part {
        if self.torso.is_none() {
            return if h < 0.16 { Part::Neck } else { Part::Head };
        }
        let s = Figure::of(self, Cast::plain(), 1.0).shape();
        let legs = self.limbs[2].is_some() || self.limbs[3].is_some();
        let y = h.clamp(0.0, 1.0) * s.h;
        // the heights of its joints, and what those are the heights of in `bolts::part_at`
        let marks: [(f32, f32); 6] = [(if legs { 0.0 } else { s.crotch.max(0.0) }, if legs { 0.0 } else { 0.45 }), (s.knee, 0.257), (s.crotch, 0.445), (s.waist, 0.575), (s.shoulder, 0.735), (s.h, 1.0)];
        let marks: Vec<(f32, f32)> = marks.into_iter().enumerate().filter(|(i, _)| legs || *i != 1 && *i != 2).map(|q| q.1).collect();
        let to = marks.windows(2).find(|m| y <= m[1].0).map_or(0.99, |m| m[0].1 + (m[1].1 - m[0].1) * ((y - m[0].0) / (m[1].0 - m[0].0).max(0.01)).clamp(0.0, 1.0));
        super::bolts::part_at(to, side, turn, r)
    }

    /// What it has to hit with when there is nothing in its hands: the best of its arms, and all that it weighs behind it. From
    /// somebody who weighs as much as a piano that is another sort of blow.
    pub fn fists(&self, bare: Arm) -> Arm {
        let (able, kilos) = (self.able(), self.mass());
        Arm { how: if kilos > 150.0 { How::Crush } else { How::Blunt }, damage: 7.0 + 14.0 * able.hit.max(0.4 * (kilos / 90.0).min(4.0)), reach: bare.reach * (self.tall() / 1.7).clamp(0.7, 1.5), pace: bare.pace * if kilos > 150.0 { 1.7 } else { 1.0 }, ..bare }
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

#[cfg(test)]
mod tests {
    use super::super::live::*;
    use super::super::made::{android, Draft};
    use super::super::person::Role;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::super::stage::{Event, Stage};
    use super::*;
    use crate::civ::style::KURO;
    use crate::droid::Go;
    use crate::time::Clock;
    use glam::Vec3;

    fn one(c: Class, seed: u64) -> (Person, Rng) {
        let mut r = Rng::new(seed);
        (android(77, &Draft::new(c, Role::None, 0, KURO), &Clock::new(crate::civ::history::NOW, 4), &mut r), r)
    }
    fn droid(p: &Person) -> &Droid {
        p.droid.as_ref().expect("it was made")
    }
    /// One that has something in that socket to lose: a vacuum cleaner has no arms, and half the service machines have no legs.
    fn having(c: Class, s: Seat, seed: u64) -> (Person, Rng) {
        (0..200).map(|k| one(c, seed + 1000 * k)).find(|q| droid(&q.0).has(s)).unwrap_or_else(|| panic!("no {c:?} has a {}", s.name()))
    }
    fn wires(p: &Person) -> Wires {
        p.body.wires.as_deref().cloned().unwrap_or_default()
    }
    /// Every arm, leg and trunk of it, on it or beside it.
    fn parts(p: &Person) -> usize {
        let d = droid(p);
        d.torso.is_some() as usize + d.limbs.iter().flatten().count() + wires(p).off.iter().map(|s| 1 + s.lump.on.iter().flatten().count()).sum::<usize>()
    }
    /// A blow that is something to that class, and not the end of any part of it.
    fn sore(c: Class) -> f32 {
        [14.0, 12.0, 10.0, 45.0, 16.0][c as usize]
    }

    /// Every kind of harm, on every kind of them, wherever it lands: it comes out of the part that was hit, and of no other;
    /// nothing runs out of anybody that a body has in it; and there is always something there that a number can be put to.
    #[test]
    fn it_comes_out_of_the_part() {
        for c in Class::ALL {
            for how in How::ALL {
                for part in Part::ALL {
                    let (mut p, mut r) = one(c, 5);
                    let (was, had) = (droid(&p).clone(), parts(&p));
                    let b = p.suffer(&Hit { part, how, power: sore(c), cover: 0.0, place: None, touch: true }, &mut r);
                    let (d, hit) = (droid(&p), was.found(part));
                    for s in Seat::ALL {
                        let (a, z) = (was.limb(s).map(|l| l.sound()), d.limb(s).map(|l| l.sound()));
                        if s != hit || how == How::Toxin { assert_eq!(a, z, "{c:?} {how:?} at the {}, and the {}", part.name(), s.name()) } else { assert!(z < a, "{c:?} {how:?} at the {}: {a:?} {z:?}", part.name()) }
                    }
                    assert!(p.body.wounds.is_empty() && p.body.blood == 1.0 && p.body.toxin == 0.0 && p.body.scars.is_empty() && b.depth.is_finite());
                    assert!(!b.killed && !b.severed && b.depth > 0.0 && parts(&p) == had, "{c:?} {how:?} at the {}: {b:?}", part.name());
                    // and an hour later there is nothing the matter with it but that
                    assert!(!p.tick(3600.0, &mut r));
                    let (b, w) = (&p.body, wires(&p));
                    assert!(b.conscious() && b.shock == 0.0 && b.alight == 0.0 && b.acid == 0.0 && b.chill == 0.0 && b.ring == 0.0 && droid(&p).boot == 0.0, "{c:?} {how:?}: {b:?}");
                    assert!(w.fit == 0.0 && w.garble == 0.0 && w.smoulder == 0.0 && w.eats == 0 && w.torn == [0.0; 6] && w.strain == [0.0; 5], "{c:?} {how:?}: {w:?}");
                }
            }
        }
    }

    /// How many blows, on the average, until an arm is no longer any use, or is not there; and how often it is not there.
    fn arm(c: Class, how: How, power: f32, pellets: usize) -> (f32, f32) {
        let (mut n, mut off) = (0, 0);
        for seed in 0..12 {
            let (mut p, mut r) = having(c, Seat::ArmR, 100 + seed);
            let had = parts(&p);
            for _ in 0..400 {
                n += 1;
                for _ in 0..pellets {
                    p.hurt(Part::UpArmR, how, power, 0.0, &mut r);
                    if droid(&p).limb(Seat::ArmR).is_none() {
                        break;
                    }
                }
                if droid(&p).limb(Seat::ArmR).is_none_or(|l| l.broken()) {
                    break;
                }
                p.tick(2.0, &mut r);
            }
            off += droid(&p).limb(Seat::ArmR).is_none() as i32;
            assert_eq!(parts(&p), had, "{c:?} {how:?}: something has been lost altogether");
        }
        (n as f32 / 12.0, off as f32 / 12.0)
    }
    /// By class and by weapon: blades skate on plate and open porcelain, a load of shot takes a hand off, a rifle goes through,
    /// a hammer shatters, and whatever goes off beside them throws them about in pieces.
    #[test]
    fn what_each_weapon_does_to_each_of_them() {
        // what it is called, how, how hard, how many at once
        let arms: [(&str, How, f32, usize); 14] = [("knife", How::Edge, 22.0, 1), ("great blade", How::Edge, 60.0, 1), ("point", How::Point, 30.0, 1), ("arrow", How::Bow, 38.0, 1), ("club", How::Club, 26.0, 1), ("sledge", How::Crush, 55.0, 1), ("whip", How::Whip, 16.0, 1), ("pistol", How::Gun, 26.0, 1), ("rifle", How::Heavy, 60.0, 1), ("shotgun", How::Shot, 11.0, 8), ("burst", How::Blast, 90.0, 1), ("star fire", How::Plasma, 45.0, 1), ("ray", How::Beam, 40.0, 1), ("shove", How::Force, 40.0, 1)];
        let mut all = vec![];
        for (name, how, power, n) in arms {
            let v = Class::ALL.map(|c| arm(c, how, power, n));
            eprintln!("{name:>12}: {}", v.iter().zip(Class::ALL).map(|(q, c)| format!("{c:?} {:.1} ({:.0}% off)", q.0, q.1 * 100.0)).collect::<Vec<_>>().join(", "));
            all.push((name, v));
        }
        let of = |n: &str| all.iter().find(|a| a.0 == n).expect("it is in the table").1;
        let [basic, fem, nan, labor, misc] = [Class::Basic, Class::Fembot, Class::Nandroid, Class::Labor, Class::Misc].map(|c| c as usize);
        for (name, v) in &all {
            // porcelain is never better off than anybody, and plate never worse
            assert!((0..5).all(|c| v[nan].0 <= v[c].0 + 0.35) && (0..5).all(|c| v[labor].0 >= v[c].0 - 0.35), "{name}: {v:?}");
            assert!(v[labor].0 > v[nan].0 * 2.0, "{name}: {v:?}");
        }
        assert!(of("knife")[labor].0 > 30.0 && of("knife")[nan].0 < 8.0, "a knife is nothing to a loader");
        assert!(of("shotgun")[nan].0 < 1.5 && of("shotgun")[nan].1 > 0.7 && of("shotgun")[fem].0 < 2.5, "a load of shot takes a hand off");
        assert!(of("rifle")[nan].0 < 1.6 && of("rifle")[fem].0 < 2.6 && of("rifle")[basic].1 > 0.3);
        assert!(of("sledge")[nan].0 < 1.7 && of("sledge")[labor].0 > 6.0);
        assert!([nan, fem, basic, misc].iter().all(|c| of("burst")[*c].0 < 1.6 && of("burst")[*c].1 > 0.6), "and a blast takes off whatever it can reach");
        assert!(of("whip")[labor].1 == 0.0 && of("whip")[nan].1 < 0.5);
    }
    /// What is frozen through goes like glass, whoever made it.
    #[test]
    fn what_is_frozen_goes_like_glass() {
        for c in Class::ALL {
            let blows = |cold: bool| (0..10).map(|seed| {
                let (mut p, mut r) = having(c, Seat::LegL, 40 + seed);
                (1..200).find(|_| {
                    if cold { p.body.chill = 1.0; }
                    p.hurt(Part::ShinL, How::Club, 26.0, 0.0, &mut r);
                    droid(&p).limb(Seat::LegL).is_none_or(|l| l.broken())
                }).expect("in the end")
            }).sum::<usize>();
            let (warm, cold) = (blows(false), blows(true));
            assert!(cold * 3 < warm * 2, "{c:?}: {warm} warm and {cold} frozen");
        }
    }
    /// Eight pellets at once are one good tug at a joint. The same eight, one a minute, are eight small ones.
    #[test]
    fn a_joint_does_not_forget_at_once() {
        let off = |gap: f32| (0..20).filter(|seed| {
            let (mut p, mut r) = one(Class::Fembot, 300 + seed);
            for _ in 0..8 {
                p.hurt(Part::ThighR, How::Shot, 9.0, 0.0, &mut r);
                p.tick(gap, &mut r);
            }
            droid(&p).limb(Seat::LegR).is_none()
        }).count();
        let (quick, slow) = (off(0.0), off(60.0));
        assert!(quick >= 12 && slow <= 2, "{quick} and {slow} of twenty");
    }

    /// Lose a leg and it hops; lose both and it is the arms; lose the trunk and there is a head on the ground, and awake.
    #[test]
    fn what_is_left_of_it() {
        for c in [Class::Basic, Class::Fembot, Class::Nandroid] {
            let (mut p, mut r) = one(c, 9);
            assert!(droid(&p).go() == Go::Walk);
            let quick = p.gait();
            let off = |p: &mut Person, r: &mut Rng, part: Part, s: Seat| (0..60).any(|_| { p.hurt(part, How::Edge, 70.0, 0.0, r); droid(p).limb(s).is_none() });
            assert!(off(&mut p, &mut r, Part::ThighL, Seat::LegL));
            assert!(droid(&p).go() == Go::Hop && p.body.conscious() && p.gait() > 0.0 && p.gait() < quick, "{c:?}: {:?}", droid(&p).go());
            assert!(off(&mut p, &mut r, Part::ThighR, Seat::LegR));
            assert!(droid(&p).go() == Go::Drag && p.body.conscious() && p.gait() > 0.0, "{c:?}: {:?}", droid(&p).go());
            // both legs and nothing else have come away, and neither of them is anywhere twice
            assert!(wires(&p).off.iter().map(|s| s.seat).eq([Seat::LegL, Seat::LegR]) && parts(&p) == 5);
            for _ in 0..80 {
                if droid(&p).torso.is_none() {
                    break;
                }
                p.hurt(Part::Neck, How::Edge, 70.0, 0.0, &mut r);
            }
            let d = droid(&p);
            assert!(d.torso.is_none() && d.limbs == [None; 4] && parts(&p) == 5, "{c:?}: {} parts", parts(&p));
            // (if the head has had none of it. It is the neck that has gone)
            if d.head.grade > 0 {
                p.tick(60.0, &mut r);
                assert!(droid(&p).on && p.body.conscious() && p.gait() == 0.0 && p.body.arms() == [0.0; 2] && p.body.legs() == [0.0; 2], "{c:?}");
            }
        }
    }

    /// Porcelain goes sooner than plate; and one blow of a hammer costs more than one of a knife.
    #[test]
    fn porcelain_and_plate() {
        let v = [Class::Nandroid, Class::Fembot, Class::Basic, Class::Labor].map(|c| (arm(c, How::Crush, 40.0, 1).0, arm(c, How::Edge, 40.0, 1).0));
        assert!(v.windows(2).all(|w| w[0].0 <= w[1].0 + 0.2) && v[0].0 * 3.0 < v[3].0 && v.iter().all(|q| q.0 < q.1), "{v:?}");
        // one that has gone to pieces and has not come away hangs there and does nothing, and goes on hanging there
        let (mut p, mut r) = one(Class::Nandroid, 8);
        while droid(&p).limb(Seat::ArmR).is_some_and(|l| !l.broken()) {
            p.hurt(Part::HandR, How::Whip, 12.0, 0.0, &mut r);
            p.tick(5.0, &mut r);
        }
        p.tick(900.0, &mut r);
        assert!(droid(&p).limb(Seat::ArmR).is_some() && p.body.limp[1] == 1.0 && p.body.arms()[1] == 0.0 && p.body.arms()[0] == 1.0 && droid(&p).able().hands == 1);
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

    /// A blow finds what is there at that height on somebody who is three metres tall, and on somebody who is a head.
    #[test]
    fn a_blow_finds_what_is_at_that_height() {
        for c in Class::ALL {
            let (p, mut r) = one(c, 21);
            let mut d = droid(&p).clone();
            if d.go() == Go::Walk {
                let at = |d: &Droid, r: &mut Rng, h: f32, side: f32| Seat::of(d.part_at(h, side, 0.0, r));
                assert!((0..40).all(|_| at(&d, &mut r, 0.97, 0.0) == Seat::Head) && (0..40).all(|_| at(&d, &mut r, 0.62, 0.0) == Seat::Torso), "{c:?}");
                assert!((0..40).filter(|_| at(&d, &mut r, 0.10, 0.6).leg()).count() > 30, "{c:?}: nobody has shins any more");
                assert!((0..60).any(|_| at(&d, &mut r, 0.60, 0.95).arm()) && (0..60).any(|_| at(&d, &mut r, 0.60, -0.95).arm()), "{c:?}");
            }
            d.take(Seat::Torso);
            assert!((0..40).all(|i| d.found(d.part_at(i as f32 / 40.0, 0.2, 0.0, &mut r)) == Seat::Head));
        }
    }

    /// A good knock on the head puts the light out, and it comes on again. Only when there is nothing left of the head is there
    /// nobody left; unless somebody has said that this one is not to die.
    #[test]
    fn out_and_on_again() {
        let mut dark = 0;
        for seed in 0..12 {
            let (mut p, mut r) = one(Class::Fembot, 400 + seed);
            for _ in 0..200 {
                let b = p.hurt(Part::Head, How::Club, 34.0, 0.0, &mut r);
                if b.killed { break }
                if b.downed {
                    dark += 1;
                    assert!(!p.body.conscious() && droid(&p).boot > 4.0 && droid(&p).on);
                    let secs = droid(&p).boot;
                    assert!(!p.tick(secs * 0.5, &mut r) && !p.body.conscious());
                    assert!(!p.tick(secs * 0.6, &mut r) && p.body.conscious(), "it never came round");
                }
            }
            assert!(droid(&p).head.broken() && !droid(&p).on);
        }
        assert!(dark > 6, "{dark}");
        let (mut p, mut r) = one(Class::Nandroid, 4);
        p.fate.deathless = true;
        for how in How::ALL {
            for _ in 0..30 {
                let b = p.hurt(Part::Head, how, 90.0, 0.0, &mut r);
                assert!(!b.killed && !b.downed && !p.tick(1.0, &mut r) && droid(&p).on && droid(&p).head.grade > 0 && p.body.conscious() && droid(&p).torso.is_some(), "{how:?}");
            }
        }
    }

    /// The lamp behind an eye goes, and from then on it is dark on that side, for as long as nobody puts in another. A works does. Current
    /// does it as well now and then, and to the finely made more often than to anybody.
    #[test]
    fn the_lamp_behind_an_eye() {
        let (mut p, mut r) = one(Class::Nandroid, 11);
        assert_eq!(p.body.eyes(), [1.0; 2]);
        assert!(p.hurt(Part::EyeL, How::Point, 14.0, 0.0, &mut r).blinded && p.body.eyes() == [1.0, 0.0]);
        p.tick(30.0 * 86400.0, &mut r);
        assert!(p.body.eyes() == [1.0, 0.0] && !p.hurt(Part::EyeL, How::Point, 10.0, 0.0, &mut r).blinded, "it goes once");
        assert!(p.hurt(Part::EyeR, How::Point, 14.0, 0.0, &mut r).blinded && p.body.eyes() == [0.0; 2] && p.alive());
        let d = p.droid.as_mut().expect("made");
        d.head.mend(5);
        p.refitted();
        assert_eq!(p.body.eyes(), [1.0; 2], "and there is somebody looking out of it again");
        let goes = |c: Class| (0..600).filter(|k| { let (mut p, mut r) = one(c, 500 + k); p.hurt(Part::Chest, How::Shock, 13.0, 0.0, &mut r).blinded }).count();
        let (nan, basic, labor) = (goes(Class::Nandroid), goes(Class::Basic), goes(Class::Labor));
        eprintln!("one touch in the back takes a lamp: {nan} of the finest, {basic} of the plain ones and {labor} loaders, of six hundred each");
        assert!((55..135).contains(&nan) && basic < nan && labor <= basic, "{nan}, {basic} and {labor} of six hundred");
    }

    /// One touch of a baton, in the back: how long it has hold of each of them, whether the light goes out when it lets go, and
    /// how long until they talk as they did.
    #[test]
    fn what_a_prod_does() {
        let touch = |c: Class, part: Part, n: usize| {
            let (mut p, mut r) = one(c, 6);
            for _ in 0..n {
                p.hurt(part, How::Shock, 13.0, 0.0, &mut r);
            }
            // nobody is out while it has hold of them
            assert!(p.body.conscious() && wires(&p).fit > 0.0 && droid(&p).boot == 0.0, "{c:?}");
            let (mut fit, mut dark, mut voice, mut dead) = (0.0, 0.0, 0.0, 0.0);
            let mut limp = 0.0f32;
            for i in 1..=24000 {
                p.tick(0.05, &mut r);
                let (t, w) = (i as f32 * 0.05, wires(&p));
                if w.fit > 0.0 { fit = t; assert!(p.body.conscious() && p.body.shock > 0.0, "{c:?}: it let go too soon"); }
                if droid(&p).boot > 0.0 { dark = t; assert!(!p.body.conscious()); }
                if p.broken_up() > 0.05 { voice = t }
                if p.body.limp.iter().any(|l| *l > 0.05) { dead = t }
                limp = limp.max(p.body.limp.iter().sum());
            }
            assert!(p.body.conscious() && p.body.shock == 0.0 && p.body.limp == [0.0; 4]);
            (fit, dark, voice, dead, limp)
        };
        let v = Class::ALL.map(|c| touch(c, Part::Chest, 1));
        for (c, q) in Class::ALL.iter().zip(&v) {
            eprintln!("{c:?}: held {:.1} s, dark until {:.1}, talks as before after {:.0}, limbs after {:.1}", q.0, q.1, q.2, q.3);
        }
        let [basic, fem, nan, labor, misc] = [Class::Basic, Class::Fembot, Class::Nandroid, Class::Labor, Class::Misc].map(|c| v[c as usize]);
        assert!(nan.0 > 7.0 && nan.0 > 3.0 * fem.0 && nan.1 > nan.0 + 4.0 && nan.2 > 180.0 && nan.4 > 2.0, "{nan:?}");
        assert!(fem.0 > 1.5 && fem.0 < 6.0 && fem.1 == 0.0 && fem.2 > 30.0, "{fem:?}");
        assert!(basic.0 < 4.0 && basic.1 > basic.0 + 2.0 && basic.4 == 0.0, "{basic:?}");
        assert!(labor.0 < 1.2 && labor.1 == 0.0 && labor.2 < 15.0, "{labor:?}");
        assert!(misc.0 > 1.5 && misc.0 < 6.0, "{misc:?}");
        // and she has only so much will
        assert!(touch(Class::Fembot, Part::Chest, 3).1 > 0.0);
        // an arm keeps most of it to itself, and is numb
        let (mut p, mut r) = one(Class::Basic, 6);
        let b = p.hurt(Part::ForeArmR, How::Shock, 13.0, 0.0, &mut r);
        assert!(b.numbed == Some(1) && p.body.limp[1] > 0.55 && touch(Class::Basic, Part::ForeArmR, 1).0 < basic.0);
    }

    /// The things themselves, by their own numbers: the baton, the stick, the prod, and what throws it across a street.
    #[test]
    fn whatever_it_is_that_shocks() {
        use bloom_arms::{Class as Kind, Piece};
        for k in [Kind::Baton, Kind::Stick, Kind::Prod, Kind::Arc] {
            let arm = super::super::item::Stack::armed(Piece::plain(k)).arm().expect("a weapon");
            assert_eq!(arm.how, How::Shock, "{k:?}");
            let held = Class::ALL.map(|c| {
                let (mut p, mut r) = one(c, 6);
                p.hurt(Part::Chest, arm.how, arm.damage, 0.0, &mut r);
                let w = wires(&p);
                (w.fit, w.after, w.garble)
            });
            eprintln!("{k:?} ({:.0}): {}", arm.damage, Class::ALL.iter().zip(held).map(|(c, h)| format!("{c:?} {:.1} s, then dark for {:.1}, voice {:.2}", h.0, h.1, h.2)).collect::<Vec<_>>().join("; "));
            let at = |c: Class| held[c as usize];
            assert!(at(Class::Nandroid).0 > 5.0 && at(Class::Nandroid).2 > 0.5, "{k:?}: {held:?}");
            assert!(Class::ALL.iter().all(|c| at(*c).0 <= at(Class::Nandroid).0 && at(*c).0 >= at(Class::Labor).0) && at(Class::Labor).0 < 1.6 && at(Class::Labor).1 == 0.0, "{k:?}: {held:?}");
        }
    }

    /// However long it is held against them, and with whatever: it ends. And it comes to the same whether anybody is looking,
    /// twenty times a second, or somebody asks an hour later.
    #[test]
    fn the_longest_seizure_ends() {
        for c in Class::ALL {
            let (mut p, mut r) = one(c, 12);
            for i in 0..400 {
                p.hurt([Part::Chest, Part::Head, Part::HandL, Part::Neck][i % 4], How::Shock, 60.0, 0.0, &mut r);
                p.tick(0.25, &mut r);
                assert!(wires(&p).fit <= LONGEST && p.body.limp.iter().chain([&p.body.shock]).all(|v| (0.0..=1.0).contains(v)), "{c:?}");
                if !droid(&p).on { break }
            }
            if droid(&p).head.broken() {
                // (that is one way for it to end)
                continue;
            }
            let mut q = p.clone();
            let mut secs = 0.0;
            while (wires(&p).fit > 0.0 || !p.body.conscious()) && secs < 200.0 {
                assert!(!p.tick(0.05, &mut r));
                secs += 0.05;
            }
            assert!(secs < LONGEST + 20.0, "{c:?}: {secs}");
            p.tick(3600.0 - secs, &mut r);
            q.tick(3600.0, &mut r);
            for p in [&p, &q] {
                assert!(p.body.conscious() && p.body.shock == 0.0 && p.body.limp.iter().zip(droid(p).limbs).all(|(l, q)| *l == if q.is_some_and(|q| q.broken()) { 1.0 } else { 0.0 }) && p.broken_up() <= 0.10, "{c:?}");
            }
        }
    }

    /// Fire, acid, and what has caught inside: as much is gone when it is over, whether that was looked at twenty times a second
    /// or once.
    #[test]
    fn it_burns_down_as_fast_out_of_sight() {
        let left = |p: &Person| Seat::ALL.iter().filter_map(|s| droid(p).limb(*s)).map(|l| l.sound()).sum::<f32>();
        for how in [How::Fire, How::Acid, How::Plasma] {
            let burn = |dt: f32| (0..40).map(|seed| {
                let (mut p, mut r) = one(Class::Fembot, 700 + seed);
                p.hurt(Part::Belly, how, 60.0, 0.0, &mut r);
                (p.body.alight, p.body.acid) = if how == How::Acid { (0.0, 1.0) } else { (1.0, 0.0) };
                let was = left(&p);
                let mut t = 0.0;
                while t < 240.0 {
                    p.tick(dt, &mut r);
                    t += dt;
                }
                assert!(p.body.alight == 0.0 && p.body.acid == 0.0);
                was - left(&p)
            }).sum::<f32>() / 40.0;
            let (often, once) = (burn(0.05), burn(240.0));
            assert!(often > 0.02 && (often - once).abs() < 0.30 * often.max(once), "{how:?}: {often:.3} and {once:.3}");
        }
    }

    /// Nothing of it bleeds, festers, or closes again: a month later it is exactly as whole as it was when the last of it had
    /// burnt out.
    #[test]
    fn nothing_of_it_heals() {
        for c in Class::ALL {
            for how in How::ALL {
                let (mut p, mut r) = one(c, 31);
                p.hurt(Part::ThighL, how, sore(c), 0.0, &mut r);
                p.hurt(Part::Chest, how, sore(c), 0.0, &mut r);
                p.tick(3600.0, &mut r);
                let was = droid(&p).clone();
                for _ in 0..30 {
                    p.tick(86400.0, &mut r);
                    assert!(p.body.wounds.is_empty() && p.body.blood == 1.0 && p.body.toxin == 0.0 && p.body.bleeding() == 0.0 && p.body.marks().is_empty(), "{c:?} {how:?}");
                }
                assert!(Seat::ALL.iter().all(|s| was.limb(*s) == droid(&p).limb(*s)), "{c:?} {how:?}");
            }
        }
    }

    /// A shot through the trunk may find the cell, and then it is a matter of time. It runs out by the hour, and slower, and in the
    /// end there is nobody in; until somebody stops the holes and finds it another.
    #[test]
    fn a_hole_in_the_cell() {
        let mut p = (15..74).map(|n| { let (mut p, mut r) = one(Class::Basic, n); p.hurt(Part::Belly, How::Heavy, 30.0, 0.0, &mut r); p }).find(|p| wires(p).drain > 0.0).expect("nobody ever hits it");
        let (d, quick) = (droid(&p).clone(), p.gait());
        assert!(d.on && d.charge > 0.0 && d.torso.is_some_and(|t| t.holes > 0) && d.flow(&p.body) > 0.0);
        let mut hours = 0.0;
        while droid(&p).on && hours < 400.0 {
            p.seep(0.25);
            hours += 0.25;
        }
        assert!(hours > 0.5 && hours < 100.0 && !droid(&p).on && droid(&p).charge == 0.0, "{hours} hours");
        assert!(wires(&p).low > 0.1 && p.gait() < quick);
    }

    /// Five hundred quarrels that nobody saw. They are the worse for it, not one of them has bled, and nothing that has come off
    /// anybody has gone anywhere.
    #[test]
    fn out_of_sight_as_well() {
        let mut s = world(5);
        let v: Vec<super::super::person::Id> = super::super::made::tests::everyone(&s).filter(|p| !p.put()).map(|p| p.id).take(24).collect();
        let count = |s: &super::super::society::Society| v.iter().map(|i| super::super::spark::tests::parts_of(s.p(*i))).sum::<usize>();
        let had = count(&s);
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
        assert_eq!(count(&s), had, "something has been lost, or is there twice");
        assert!(v.iter().filter(|i| s.p(**i).alive()).all(|i| { let p = s.p(*i); p.body.conscious() || droid(p).boot > 0.0 || !droid(p).on }));
    }

    /// In sight: whatever they are cased in is heard and seen to be struck, and there is no blood on anybody; down when the light
    /// goes out, and up again by itself.
    #[test]
    fn struck_in_the_street() {
        let mut st = Stage::new(world(5), floor());
        let id = super::super::made::tests::one(&mut st.soc, Class::Fembot);
        st.put_here(id, Vec3::new(5.0, 64.0, 5.0));
        st.glance_for_test();
        let by = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&st.soc.clock) }).expect("somebody");
        for how in [How::Edge, How::Gun, How::Club, How::Shock] {
            let arm = Arm { how, damage: 16.0, reach: 2.0, flies: how.lead(), ..Arm::BARE };
            st.events.clear();
            st.wound_at(id, by, 0.60, 0.0, 0.0, &arm, 1.0, Vec3::NEG_X);
            // first what it is cased in, then the blow: whoever draws it has to know whom it has to do with
            let at = |f: &dyn Fn(&Event) -> bool| st.events.iter().position(f);
            let (rent, strike) = (at(&|e| matches!(e, Event::Rent { who, skin: Skin::Lacquer, off: false, .. } if *who == id)), at(&|e| matches!(e, Event::Strike { who, .. } if *who == id)));
            assert!(rent.is_some() && rent < strike && !st.events.iter().any(|e| matches!(e, Event::Blood { .. })), "{how:?}");
            assert!(st.events.iter().any(|e| matches!(e, Event::Sound { name, .. } if name.starts_with("arm."))) && !st.events.iter().any(|e| matches!(e, Event::Sound { name: "flesh" | "slash", .. })), "{how:?}");
        }
        assert!(st.soc.p(id).wear.items.iter().chain(&st.soc.p(by).wear.items).all(|g| g.blood == 0.0));
        // about the head, one after another, as somebody does it who has one stick and two hands
        let mut knocks = 0;
        while st.soc.p(id).body.conscious() && knocks < 60 {
            st.wound_at(id, 0, 0.93, 0.0, 0.0, &Arm { how: How::Club, damage: 40.0, reach: 2.0, ..Arm::BARE }, 1.0, Vec3::NEG_X);
            knocks += 1;
            if st.soc.p(id).body.conscious() {
                (0..14).for_each(|_| { st.glance_for_test(); st.sit_in_loud(0.05); });
            }
        }
        eprintln!("{knocks} knocks: {:?}, {:?}", st.get(id).map(|a| (a.react, a.put, a.tall)), droid(st.soc.p(id)).torso.is_some());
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
