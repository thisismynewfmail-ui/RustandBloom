//! Weapons in people's hands, from one moment to the next: drawn, raised, fired, worked, loaded, swung, stuck,
//! put away, dropped.
//!
//! [`Wield`] is the same for the player and for everybody else. It knows nothing about who is holding it, only
//! what is being done and for how long; what the hands look like meanwhile is `anim/wield.rs`, and what comes out
//! of the other end is `life/bolts.rs`.

use super::item::*;
use super::live::*;
use super::person::{Id, *};
use super::stage::*;
use crate::anim::wield::{draw_secs, Do, Grasp, LANDS};
use crate::droid::wrought::weapon::Hers;
use crate::rng::Rng;
use bloom_arms::mech::{Cue, Swing, Works};
use bloom_arms::Weapon;
use glam::Vec3;
use std::sync::Arc;

/// A weapon somebody has in hand.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wield {
    /// which one; nothing: the hands are free
    pub piece: Option<Piece>,
    pub what: Do,
    /// seconds into it, and how long it takes (0: until further notice)
    pub t: f32,
    pub of: f32,
    /// what it is pointed at
    pub at: Option<Vec3>,
    pub load: u16,
    pub need: u8,
    pub charge: f32,
    pub heat: f32,
    /// seconds since it last had reason to get any warmer
    rest: f32,
    /// a bundle of barrels has to be up to speed first
    pub spin: f32,
    pub shots: u32,
    pub jammed: bool,
    /// how steady the hands are
    pub sure: f32,
    pub blood: f32,
    pub left: bool,
    pub manner: u8,
    /// how many blows in a row
    pub combo: u8,
    /// how far along loading was when it was last asked what it sounds like
    heard: f32,
    /// how many of `need` are in
    put: u8,
    /// whoever has been made into it will not, just now (`wrought::trigger`); she has shut her eye; and what is to be seen of her
    pub wont: bool,
    pub shut: bool,
    pub hers: Hers,
}

/// What came of a moment with a weapon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Did {
    Heard(Cue),
    /// so many more are in it
    In(u8),
    /// a blow arrives where it was going
    Lands(Swing),
    /// that is that
    Done(Do),
}

/// What came of pulling the trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pull {
    Bang,
    /// there is nothing in it
    Click,
    Jam,
    /// in the middle of something else, or not up to speed yet
    Not,
    /// there is somebody in it who has to agree, and does not
    Wont,
}

/// How many shots one of whatever it is fed with is good for.
pub fn worth(c: Class, load: u8) -> u16 {
    match feed(c) {
        CELL | FUEL => load.max(1) as u16,
        STAR_JAR if c == Class::Ray => load.max(1) as u16,
        _ => 1,
    }
}

impl Wield {
    pub fn facts(&self) -> Option<Arc<Weapon>> {
        self.piece.map(|p| p.facts())
    }
    pub fn class(&self) -> Option<Class> {
        self.piece.map(|p| p.class)
    }
    /// The same hands with nothing in them: what was there is somebody else's now.
    pub fn bare(&self) -> Wield {
        Wield { manner: self.manner, ..Default::default() }
    }
    /// In hand and free to be used for something.
    pub fn ready(&self) -> bool {
        self.piece.is_some() && matches!(self.what, Do::Carry | Do::Ready | Do::Aim | Do::Warn | Do::Charge | Do::Block | Do::Admire | Do::Puzzle | Do::Offer)
    }
    pub fn busy(&self) -> bool {
        self.piece.is_some() && !self.ready()
    }
    pub fn begin(&mut self, what: Do, of: f32) {
        (self.what, self.t, self.of, self.heard, self.put) = (what, 0.0, of, -1.0, 0);
    }
    /// Change what is done with it, unless that is what is being done.
    pub fn go_on(&mut self, what: Do) {
        if self.what != what {
            self.begin(what, 0.0);
        }
    }
    /// Take it in hand, from wherever it hangs.
    pub fn take(&mut self, p: Piece, load: u16, haste: f32) {
        let f = p.facts();
        *self = Wield { piece: Some(p), load: load.min(f.load as u16), sure: 0.7, manner: self.manner, left: self.left, ..Default::default() };
        self.begin(Do::Draw, draw_secs(p.class) * (1.0 + (f.weight - 1.0).max(0.0) * 0.03) / haste.clamp(0.5, 2.0));
    }
    pub fn stow(&mut self) {
        if let Some(c) = self.class().filter(|_| self.what != Do::Stow) {
            self.begin(Do::Stow, draw_secs(c) * 1.15);
        }
    }

    /// A moment goes by.
    pub fn step(&mut self, dt: f32) -> Vec<Did> {
        let mut out = vec![];
        let Some(f) = self.facts() else { return out };
        self.hers.looks(self.what, self.shut, dt);
        let was = self.t;
        self.t += dt;
        // (as long as there is no pause in it, it gives nothing back)
        self.rest += dt;
        if self.rest > 0.4 {
            self.heat = (self.heat - dt * 0.16).max(0.0);
        }
        if !matches!(self.what, Do::Fire | Do::Charge) {
            self.spin = (self.spin - dt * 0.8).max(0.0);
        }
        if self.what != Do::Charge && !matches!(self.what, Do::Swing(_) | Do::Fire) {
            self.charge = (self.charge - dt * 1.4).max(0.0);
        }
        match self.what {
            Do::Load => {
                let r = Works::of(&f).loading(self.need);
                // (whoever knows how is quicker about it than the book)
                let k = if self.of > 0.0 { r.secs() / self.of } else { 1.0 };
                let (a, b) = (self.heard, self.t * k);
                out.extend(r.cues(a, b).map(Did::Heard));
                self.heard = b;
                let n = r.loaded(b).min(self.need);
                if n > self.put {
                    out.push(Did::In(n - self.put));
                    self.put = n;
                }
            }
            Do::Clear => {
                for (at, c) in [(0.20, Cue::Slap), (0.46, Cue::BoltBack), (0.53, Cue::BoltHome), (0.78, Cue::BoltBack), (0.85, Cue::BoltHome)] {
                    if was < at * self.of && self.t >= at * self.of {
                        out.push(Did::Heard(c));
                    }
                }
            }
            Do::Swing(n) => {
                let s = f.piece.class.swings();
                if was < LANDS * self.of && self.t >= LANDS * self.of {
                    out.push(Did::Lands(s[n as usize % s.len()]));
                }
            }
            Do::Fire => {
                let a = f.action;
                let by_hand: &[(f32, Cue)] = match a {
                    Action::Bolt => &[(0.40, Cue::BoltBack), (0.62, Cue::BoltHome)],
                    Action::Pump => &[(0.42, Cue::PumpBack), (0.66, Cue::PumpHome)],
                    Action::Lever => &[(0.42, Cue::BoltBack), (0.68, Cue::BoltHome)],
                    _ => &[],
                };
                for (at, c) in by_hand {
                    if self.load > 0 && was < at * self.of && self.t >= at * self.of {
                        out.push(Did::Heard(*c));
                    }
                }
            }
            _ => {}
        }
        if self.of > 0.0 && self.t >= self.of {
            let done = self.what;
            out.push(Did::Done(done));
            let next = match done {
                Do::Fire | Do::Charge => Do::Aim,
                Do::Clear => { self.jammed = false; Do::Ready }
                Do::Stow => { *self = Wield { manner: self.manner, left: self.left, ..Default::default() }; return out }
                Do::Admire | Do::Puzzle | Do::Offer => Do::Carry,
                Do::Swing(_) => { self.charge = 0.0; Do::Ready }
                _ => Do::Ready,
            };
            self.begin(next, 0.0);
        }
        out
    }

    /// The trigger is pulled. `rest` more seconds before the next one than the weapon needs itself.
    pub fn pull(&mut self, r: &mut Rng, rest: f32) -> Pull {
        let Some(f) = self.facts() else { return Pull::Not };
        if self.busy() || self.what == Do::Draw {
            return Pull::Not;
        }
        if f.action == Action::Spin && self.spin < 1.0 {
            return Pull::Not;
        }
        if self.wont {
            return Pull::Wont;
        }
        if self.load == 0 {
            return Pull::Click;
        }
        if self.jammed || r.chance(f.jam * (1.0 + self.heat)) {
            self.jammed = true;
            return Pull::Jam;
        }
        self.load -= 1;
        self.shots += 1;
        // four or five seconds without letting go, and it glows. What is worked by hand cools again between two shots
        let by = f.pace.min(0.2) * 0.2 + f.kick * 0.02;
        self.warm(if self.piece.is_some_and(|p| p.has(Trick::Heat)) { by * 1.7 } else { by });
        self.begin(Do::Fire, f.pace + rest);
        Pull::Bang
    }
    /// It has got warmer by so much.
    pub fn warm(&mut self, by: f32) {
        (self.heat, self.rest) = ((self.heat + by).min(1.0), 0.0);
    }
    /// Swing it, or whatever it is good for at arm's length.
    pub fn swing(&mut self, quick: f32) -> bool {
        let Some(f) = self.facts() else { return false };
        if self.busy() {
            return false;
        }
        let n = self.combo;
        self.combo = self.combo.wrapping_add(1);
        let pace = if f.piece.class.flies() { 0.85 } else { f.pace };
        self.begin(Do::Swing(n), pace.max(0.38) * 1.15 / quick.clamp(0.5, 1.6));
        true
    }
    /// Load it: so many are to hand. `deft` 0 thumbs .. 1 in their sleep.
    pub fn reload(&mut self, have: u16, deft: f32) -> bool {
        let Some(f) = self.facts() else { return false };
        if self.busy() || f.load == 0 {
            return false;
        }
        let per = worth(f.piece.class, f.load);
        let room = (f.load as u16).saturating_sub(self.load);
        let need = if per > 1 { room } else { room.min(have) };
        if have == 0 || need == 0 {
            return false;
        }
        self.need = need.min(255) as u8;
        let secs = Works::of(&f).loading(self.need).secs();
        self.begin(Do::Load, secs * (1.55 - 0.65 * deft.clamp(0.0, 1.0)));
        true
    }
    pub fn unjam(&mut self, deft: f32) -> bool {
        if !self.jammed || self.busy() {
            return false;
        }
        self.begin(Do::Clear, 2.6 - 1.2 * deft.clamp(0.0, 1.0));
        true
    }

    /// What it amounts to for whoever has to draw it.
    pub fn grasp(&self) -> Option<Grasp> {
        Some(Grasp { piece: self.piece?, what: self.what, t: self.t, of: self.of, at: self.at, load: self.load, need: self.need, charge: self.charge, heat: self.heat, sure: self.sure, shots: self.shots, blood: self.blood, left: self.left, manner: self.manner, hers: self.hers })
    }
}

impl Stage {
    /// Everybody's weapon, one step further. Called for whoever is on their feet, whatever they are about.
    pub(super) fn handle_arms(&mut self, a: &mut Live, dt: f32) {
        if a.wield.piece.is_none() {
            return;
        }
        for d in a.wield.step(dt) {
            match d {
                Did::Heard(c) => self.events.push(Event::Worked { by: a.id, cue: c, at: a.eye() - Vec3::Y * 0.35 }),
                Did::In(n) => self.feed_in(a.id, &mut a.wield, n),
                Did::Lands(s) => self.swung(a, s),
                Did::Done(Do::Stow) => a.hold[1] = 0,
                Did::Done(_) => {}
            }
        }
        a.drawn = a.wield.what.raised() || a.wield.what == Do::Ready || a.wield.what == Do::Load;
        self.tell_bag(a);
    }
    /// So many rounds go out of the bag and into the weapon.
    pub fn feed_in(&mut self, who: Id, w: &mut Wield, n: u8) {
        let Some(f) = w.facts() else { return };
        let per = worth(f.piece.class, f.load);
        let id = feed(f.piece.class);
        // (what the player is given for nothing, nobody counts)
        let got = if who == PLAYER && self.creative { n as u16 } else if per > 1 { self.soc.p_mut(who).bag.take(id, 1) * n as u16 } else { self.soc.p_mut(who).bag.take(id, n as u16) };
        w.load = (w.load + got).min(f.load as u16);
        // what is left of the last one is good for something yet
        if got > 0 && matches!(id, CELL) {
            self.soc.p_mut(who).bag.add(Stack::new(SPENT_CELL, 1));
        }
        // (and so is the brass, for whoever stoops for it: about every second one is found again)
        let left = match id { ROUND | HEAVY_ROUND => BRASS_CASE, SHELL => HULL, _ => 0 };
        if who == PLAYER && left != 0 {
            let n = (0..got).filter(|_| self.rng.chance(0.55)).count() as u16;
            if n > 0 {
                self.soc.p_mut(who).bag.add(Stack::new(left, n));
            }
        }
    }
    /// What is in the weapon is written on the weapon, so that it is still in it when it changes hands.
    pub(super) fn tell_bag(&mut self, a: &Live) {
        let Some(p) = a.wield.piece else { return };
        if let Some(s) = self.soc.p_mut(a.id).bag.slots.iter_mut().flatten().find(|s| s.arms() == Some(p)) {
            s.data = a.wield.load as u32;
        }
    }

    /// Have the weapon in this place in the bag in hand, putting away whatever is there.
    pub(crate) fn draw(&mut self, a: &mut Live, slot: usize) {
        let Some(s) = self.soc.p(a.id).bag.slots.get(slot).cloned().flatten() else { return };
        let Some(p) = s.arms() else { return };
        if a.wield.piece == Some(p) {
            if a.wield.what == Do::Stow {
                a.wield.begin(Do::Ready, 0.0);
            }
            return;
        }
        if a.wield.piece.is_some() && a.wield.what != Do::Stow && !a.wield.busy() {
            a.wield.stow();
            return;
        }
        if a.wield.piece.is_some() {
            return;
        }
        let hot = self.soc.p(a.id).know(&p.facts());
        a.wield.manner = (a.id.wrapping_mul(0x9E37_79B9) >> 24) as u8;
        a.wield.left = self.soc.p(a.id).body.arms()[1] < 0.35 && !p.class.two();
        a.wield.take(p, s.data as u16, 0.7 + 0.6 * hot);
        // (a hand that likes whoever draws it is there by itself)
        if self.soc.is_quick_with_it(&p, a.id) {
            a.wield.of *= 0.5;
        }
        a.hold = [0, s.id];
        self.events.push(Event::Sound { name: if p.class.flies() { "arm.draw" } else if p.class.base().harm == How::Edge { "arm.unsheathe" } else { "cloth" }, at: a.pos + Vec3::Y, loud: 0.5 });
    }
    /// Let go of it, by choice or not. It lies there for whoever wants it.
    pub fn drop_arm(&mut self, a: &mut Live, vel: Vec3) -> bool {
        let Some(p) = a.wield.piece else { return false };
        let bag = &mut self.soc.p_mut(a.id).bag;
        let Some(i) = bag.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.arms() == Some(p))) else {
            a.wield = Wield { manner: a.wield.manner, ..Default::default() };
            a.hold = [0; 2];
            return false;
        };
        let mut s = bag.slots[i].take().expect("found it there");
        s.data = a.wield.load as u32;
        // (whose it is remains known, for as long as they are there to say so)
        s.owner = if s.owner == 0 { a.id } else { s.owner };
        s.piece.get_or_insert(p);
        a.wield = Wield { manner: a.wield.manner, ..Default::default() };
        a.hold = [0; 2];
        a.drawn = false;
        self.drop_at(s, a.pos + Vec3::Y * 0.95 + dir_of(a.yaw) * 0.3, vel);
        self.events.push(Event::Sound { name: "arm.drop", at: a.pos, loud: 0.8 });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(c: Class) -> Wield {
        let mut w = Wield::default();
        let p = Piece::plain(c);
        w.take(p, p.facts().load as u16, 1.0);
        for _ in 0..60 {
            w.step(0.05);
        }
        assert_eq!(w.what, Do::Ready, "{c:?}");
        w
    }

    /// Whatever fires without a pause gets hot by it, at any number of frames a second; a rifle that is worked by hand does
    /// not; and all of them are cold again after a while.
    #[test]
    fn iron_gets_hot_and_cold() {
        let mut said = vec![];
        for dt in [0.05, 1.0 / 60.0, 1.0 / 144.0] {
            for c in Class::ALL.iter().copied().filter(|c| c.flies()) {
                let mut w = one(c);
                let f = w.facts().expect("in hand");
                let mut r = Rng::new(9);
                let (mut t, mut glows) = (0.0, None);
                while t < 7.0 {
                    (w.load, w.jammed, w.spin) = (9, false, 1.0);
                    if w.what == Do::Clear {
                        w.begin(Do::Ready, 0.0);
                    }
                    w.pull(&mut r, 0.0);
                    w.step(dt);
                    t += dt;
                    glows = glows.or((w.heat >= 1.0).then_some(t));
                }
                said.push(format!("{c:?} at {:.0}: {:.2}{}", 1.0 / dt, w.heat, glows.map_or(String::new(), |t| format!(" after {t:.1} s"))));
                if f.pace < 0.13 {
                    assert!(glows.is_some_and(|t| t > 1.5), "{c:?} fires {:.0} a second and is at {}", 1.0 / f.pace, w.heat);
                } else if f.pace > 0.7 {
                    assert!(w.heat < 0.45, "{c:?} has time to cool, and is at {}", w.heat);
                }
                (0..(8.0 / dt) as i32).for_each(|_| { w.step(dt); });
                assert_eq!(w.heat, 0.0, "{c:?}");
            }
        }
        eprintln!("{}", said.join("; "));
    }

    /// Every kind can be drawn, used up, loaded again and put away, and nothing is lost on the way.
    #[test]
    fn from_the_holster_and_back() {
        let mut r = Rng::new(3);
        for c in Class::ALL {
            let mut w = one(*c);
            let f = w.facts().expect("in hand");
            if c.flies() {
                let mut shots = 0;
                for _ in 0..20_000 {
                    if f.action == Action::Spin {
                        w.spin = 1.0;
                    }
                    match w.pull(&mut r, 0.0) {
                        Pull::Bang => shots += 1,
                        Pull::Click => break,
                        Pull::Jam => assert!(w.unjam(0.5)),
                        Pull::Not => {}
                    }
                    w.step(0.05);
                }
                assert_eq!(shots, f.load as i32, "{c:?}");
                while w.busy() {
                    w.step(0.05);
                }
                assert!(w.reload(500, 0.8), "{c:?}");
                let (mut put, mut loud) = (0, 0);
                for _ in 0..400 {
                    for d in w.step(0.05) {
                        match d { Did::In(n) => put += n as i32, Did::Heard(_) => loud += 1, _ => {} }
                    }
                }
                assert_eq!((put, w.what), (f.load as i32, Do::Ready), "{c:?}");
                assert!(loud > 0, "{c:?} is loaded in silence");
            } else {
                assert!(w.swing(1.0));
                let mut hit = 0;
                for _ in 0..80 {
                    hit += w.step(0.05).iter().filter(|d| matches!(d, Did::Lands(_))).count();
                }
                assert_eq!((hit, w.what), (1, Do::Ready), "{c:?}");
            }
            w.stow();
            for _ in 0..60 {
                w.step(0.05);
            }
            assert_eq!(w.piece, None, "{c:?}");
        }
    }
}
