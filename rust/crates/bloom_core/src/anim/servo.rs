//! How somebody moves who was put together and not born.
//!
//! A person is one piece and moves like it. An android is up to six, and whoever made each of them had ideas about how a
//! joint ought to get from one place to another. So there are two things to it. The head has been taught to hold a body in a
//! certain way (`BEARINGS`): square and quiet; or with a hip out, in no hurry to leave a pose it is pleased with; or with
//! both hands at an apron. And every part does as it is told in the manner of its own works (`Motor`): a labour robot's arm
//! comes late and stops late, whoever's shoulder it hangs from. What is worn out sticks, trembles and lags, and nothing else
//! does: a bad leg under a good body limps on its own side.
//!
//! Nothing here is thrown for. Whatever odd thing a joint does is worked out from the number on the part and from how long it
//! has been seen, so that it is the same twice over, and nothing is anywhere from one picture to the next without having been
//! in between.
//!
//! `Make` is what the screen has to be told. Whoever has none was born, and not one line of this is run for them.
//! How a body gets about that has not got two legs to do it with is in `gait`.

use super::gait::{self, Way};
use super::habit::{self, bearing};
use super::*;
use crate::droid::code::Cast;
use crate::droid::{Class, Droid, Gear, Go, Limb, Seat};
use crate::rng::hash01;

// ------------------------------------------------------------------------------------------ what there is to know

/// One part, as far as moving goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fitted {
    /// whose works it came out of, and which of their models it was made for (`droid::book`)
    pub class: Class,
    pub model: u8,
    /// 5 as it left them .. 1 hardly more than the frame, 0 broken: it hangs there
    pub grade: u8,
    /// how good it still is all told, 0..1 (`Limb::sound`)
    pub sound: f32,
    pub kilos: f32,
    pub seed: u32,
}
impl From<&Limb> for Fitted {
    fn from(l: &Limb) -> Fitted {
        Fitted { class: l.class, model: l.model, grade: l.grade, sound: l.sound(), kilos: l.mass(), seed: l.seed }
    }
}
impl Fitted {
    /// 0 there is nothing the matter with it .. 1 it is a wonder that it moves.
    pub fn ill(&self) -> f32 {
        if self.grade == 0 { 1.0 } else { ((0.70 - self.sound) / 0.55).clamp(0.0, 1.0) }
    }
}

/// What the animator has to be told of a body that was put together: what there is of it, how it gets about, how its boards
/// came out, and how much is left in it. Nobody born has one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Make {
    /// whose head it is, and so how it was taught to hold itself; and which model of theirs, and so what only it does (`habit`)
    pub class: Class,
    pub model: u8,
    pub go: Go,
    pub gear: Gear,
    /// what is fitted, in the order of `Seat::ALL`: head, torso, left arm, right arm, left leg, right leg
    pub parts: [Option<Fitted>; 6],
    /// how its boards came out (`code::Cast`): above nought it goes in steps; how sure it is of itself; how quick
    pub servo: f32,
    pub poise: f32,
    pub tempo: f32,
    /// there is something in there that nobody put in
    pub ghost: bool,
    /// what is left in the cell, 1 full
    pub charge: f32,
    /// is it on? And if it is just coming round, how many seconds of that are still to go
    pub on: bool,
    pub boot: f32,
    /// what it makes of what it has been made into, 0..1
    pub dread: f32,
    /// what is written for the right hand is done with the left. (Whoever has only the left does so anyway.)
    pub left: bool,
    /// somebody, or something, has hold of it: it stands as it was put
    pub held: bool,
    /// of a head by itself: how it lies, when somebody knows better than what it has been seen to roll
    pub turn: Option<Quat>,
}

impl Make {
    /// As it stands.
    pub fn of(d: &Droid, c: &Cast) -> Make {
        Make {
            class: d.class(),
            model: d.head.model,
            go: d.go(),
            gear: d.gear(),
            parts: Seat::ALL.map(|s| d.limb(s).map(Fitted::from)),
            servo: c.servo,
            poise: c.poise,
            tempo: c.tempo,
            ghost: c.ghost,
            charge: d.charge,
            on: d.on,
            boot: d.boot,
            dread: d.dread,
            left: false,
            held: d.berth != crate::droid::Berth::Free,
            turn: None,
        }
    }
    pub fn part(&self, s: Seat) -> Option<&Fitted> {
        self.parts[s.i()].as_ref()
    }
    /// Is there an arm or a leg in that socket, whatever state it is in? In the order of `Seat::LIMBS`.
    pub fn there(&self) -> [bool; 4] {
        [2, 3, 4, 5].map(|i| self.parts[i].is_some())
    }
    /// And is it any use?
    pub fn works(&self, i: usize) -> bool {
        self.parts[2 + i].is_some_and(|p| p.grade > 0)
    }
    /// Nothing but a head.
    pub fn only_head(&self) -> bool {
        self.parts[1].is_none()
    }
    /// Is it dark, or on the way there?
    pub fn dark(&self) -> bool {
        !self.on
    }
    fn seed(&self, i: usize) -> u64 {
        self.parts[i].map_or(7 + i as u64, |p| p.seed as u64)
    }
    /// How somebody lies who has been put down on something flat, by a throw of 0 .. 1: 0 on their back, -1 on their left side, 1 on their right (`Habit::lies`). Whoever goes on four lies on a side.
    pub fn lies(&self, dice: f32) -> f32 {
        if !self.on { 0.0 } else if self.gear == Gear::Paws { if dice < 0.5 { -1.0 } else { 1.0 } } else { habit::habit(self.class, self.model).lies(dice) }
    }
    /// What it does of its own accord while there is nothing to do: each with how likely it is and how long it goes on.
    /// (Whoever has no hand for one of them is not offered it.)
    pub fn idles(&self) -> Vec<(Act, f32, f32)> {
        let hands = self.works(0) || self.works(1);
        let v: &[(Act, f32, f32)] = match self.class {
            Class::Basic => &[(Act::None, 5.0, 6.0), (Act::Scan, 2.0, 4.6), (Act::SelfTest, 0.8, 5.2), (Act::SeeHand, 0.3, 4.4)],
            Class::Fembot => &[(Act::None, 2.6, 5.0), (Act::HandOnHip, 1.6, 6.0), (Act::Preen, 0.7, 4.0), (Act::CheckNails, 0.8, 3.0), (Act::LookAround, 1.0, 3.6), (Act::SeeHand, 0.4, 4.4)],
            Class::Nandroid => &[(Act::None, 3.0, 5.0), (Act::Dust, 0.9, 5.0), (Act::Wring, 0.5, 3.4), (Act::FixHair, 0.7, 2.0), (Act::Coy, 0.4, 3.0), (Act::LookAround, 1.2, 3.6), (Act::SeeHand, 0.4, 4.4)],
            Class::Labor => &[(Act::None, 6.0, 7.0), (Act::Scan, 1.0, 4.6), (Act::SelfTest, 0.5, 5.2), (Act::WristRound, 0.6, 2.4)],
            Class::Misc => &[(Act::None, 3.0, 4.0), (Act::Scan, 2.4, 4.6), (Act::WristRound, 0.9, 2.4), (Act::SelfTest, 0.6, 5.2)],
        };
        // (and what only this one does, that before anything else)
        let h = habit::habit(self.class, self.model);
        let v = if h.idles.is_empty() { v } else { h.idles };
        let own = 0.34 * h.often * v.iter().map(|q| q.1).sum::<f32>();
        let v: Vec<(Act, f32, f32)> = v.iter().copied().chain([(Act::Own, own, 7.0)]).collect();
        v.iter().copied().filter(|(a, ..)| hands || a.clip().is_none_or(|c| c.right.is_empty() && c.left.is_empty())).collect()
    }
}

// ------------------------------------------------------------------------------------------ how a joint of theirs goes

/// How a joint of some make gets to where it is told to be.
#[derive(Clone, Copy, Debug)]
struct Motor {
    /// degrees it does not trouble itself about
    slack: f32,
    /// how long it stays where it is before it goes, seconds
    wait: f32,
    /// as fast as it will go, degrees a second
    fast: f32,
    /// how hard it pulls, in swings a second, and how soon they die down (from 1 on there are none)
    hz: f32,
    damp: f32,
}
const fn motor(slack: f32, wait: f32, fast: f32, hz: f32, damp: f32) -> Motor {
    Motor { slack, wait, fast, hz, damp }
}
/// By the class of whoever made the part: a trunk, a neck, an arm.
const MOTORS: [[Motor; 3]; 5] = [
    // at one speed, and there it stops dead
    [motor(2.0, 0.0, 95.0, 7.0, 1.0), motor(4.0, 0.0, 115.0, 8.0, 1.0), motor(2.5, 0.0, 215.0, 9.0, 1.0)],
    // in no hurry to give up a pose, and then all of a piece
    [motor(1.4, 0.10, 160.0, 2.4, 1.0), motor(3.0, 0.26, 190.0, 2.1, 1.0), motor(1.5, 0.20, 420.0, 2.7, 1.0)],
    // strung with elastic: at once, and a little too far
    [motor(0.0, 0.0, 600.0, 5.0, 0.72), motor(7.5, 0.0, 640.0, 6.6, 0.78), motor(0.0, 0.0, 950.0, 5.8, 0.62)],
    // late to start, and late to stop
    [motor(0.8, 0.05, 70.0, 1.15, 0.58), motor(4.0, 0.14, 75.0, 1.5, 0.80), motor(0.5, 0.06, 190.0, 1.55, 0.62)],
    [motor(2.5, 0.0, 110.0, 4.0, 0.80), motor(6.0, 0.0, 220.0, 7.0, 1.0), motor(3.0, 0.05, 280.0, 6.0, 0.85)],
];
impl Motor {
    /// The same after so much use (`Fitted::ill`), and with a board that makes it go in steps.
    fn worn(self, ill: f32, steps: f32) -> Motor {
        Motor { slack: self.slack + 6.0 * ill + 2.4 * steps, wait: self.wait + 0.10 * ill * ill, fast: self.fast * (1.0 - 0.45 * ill), hz: self.hz * (1.0 - 0.35 * ill), damp: self.damp * (1.0 - 0.25 * ill) }
    }
    /// The joint in it that has something in the way: it stays where it is far too long, and then comes round all at once.
    fn stuck(self, ill: f32) -> Motor {
        Motor { slack: self.slack + 13.0 * ill, hz: self.hz + 2.0 * ill, damp: self.damp * (1.0 - 0.45 * ill), ..self }
    }
}

/// A joint, and where it has got to.
#[derive(Clone, Copy, Debug)]
struct Joint {
    q: Quat,
    /// radians a second, in its own frame
    v: Vec3,
    waited: f32,
    /// since it last stood still
    still: f32,
    goes: bool,
}
impl Default for Joint {
    fn default() -> Self {
        Joint { q: Quat::IDENTITY, v: Vec3::ZERO, waited: 0.0, still: 0.0, goes: false }
    }
}
/// The turn from one way of lying to another, the short way round.
fn between(a: Quat, b: Quat) -> Vec3 {
    let q = a.inverse() * b;
    (if q.w < 0.0 { -q } else { q }).to_scaled_axis()
}
impl Joint {
    fn at(q: Quat) -> Joint {
        Joint { q, ..Default::default() }
    }
    fn to(&mut self, goal: Quat, m: &Motor, dt: f32) -> Quat {
        let far = between(self.q, goal).length().to_degrees();
        if !self.goes {
            self.still += dt;
            self.waited = if far > m.slack { self.waited + dt } else { 0.0 };
            // (what is only a little out is put right when there has been nothing else to do for a while)
            if (far <= m.slack || self.waited < m.wait) && (far < 0.8 || self.still < 0.8) {
                self.v = Vec3::ZERO;
                return self.q;
            }
            self.goes = true;
        }
        let (w, most) = (m.hz * TAU, m.fast.to_radians());
        let n = (dt * 120.0).ceil().clamp(1.0, 14.0);
        let h = dt / n;
        for _ in 0..n as i32 {
            let e = between(self.q, goal);
            // (in closed form, so that a stiff one does not fly apart over a long step)
            let c = 1.0 + 2.0 * h * m.damp * w + h * h * w * w;
            self.v = ((self.v + e * (h * w * w)) / c).clamp_length_max(most);
            self.q = (self.q * Quat::from_scaled_axis(self.v * h)).normalize();
        }
        if between(self.q, goal).length() < 0.012 && self.v.length() < 0.16 {
            (self.goes, self.waited, self.still, self.v) = (false, 0.0, 0.0, Vec3::ZERO);
        }
        self.q
    }
}

/// Which motor moves which joint: 0 the trunk, 1 the neck, 2 and 3 the left arm and the right.
const JOINTS: [(B, usize); 12] = [
    (B::Spine, 0), (B::Chest, 0), (B::ClavL, 2), (B::UArmL, 2), (B::FArmL, 2), (B::HandL, 2), (B::FingL, 2), (B::ClavR, 3), (B::UArmR, 3), (B::FArmR, 3), (B::HandR, 3), (B::FingR, 3),
];

// ------------------------------------------------------------------------------------------ how it was taught to stand

/// How a head of some class was taught to hold a body. (What one model of theirs does otherwise is in its row: `habit::bearing`.)
#[derive(Clone, Copy, Debug)]
pub(super) struct Bearing {
    /// its walk, against what goes with its temperament (`Style::of`): sway, bounce, stride, swing, width
    pub walk: [f32; 5],
    /// -1 proud .. 1 hunched, and how much of an ordinary person's fidgeting is in it
    pub slouch: f32,
    pub fidget: f32,
    /// how much of what it feels gets as far as the body
    pub shows: f32,
    /// ribs that go up and down, for the look of the thing
    pub breath: f32,
    /// how far its weight goes over onto one leg when it stands
    pub shift: f32,
    /// how far a leg is straightened at every step, of all it has
    pub straight: f32,
    /// how far the neck turns, degrees, and how much of a turn the trunk makes for it
    pub neck: f32,
    pub trunk: f32,
    /// standing about: hips, back and head as a clip has them; shoulders up and back; up on the toes
    pub tip: [f32; 3],
    pub back: [f32; 3],
    pub head: [f32; 3],
    pub shrug: f32,
    pub open: f32,
    pub toes: f32,
    /// arms with nothing to do: away from the side, ahead, bent, the wrist bent back, the fist closed (degrees)
    pub arms: [f32; 5],
    /// seconds from one blink to the next, how long one takes, and how many come together
    pub blink: [f32; 3],
}
/// In the order of `Class`.
pub(super) const BEARINGS: [Bearing; 5] = [
    // as the drawing has it: square, level, and nothing moves that need not
    Bearing { walk: [0.0, 0.22, 0.84, 0.95, 1.05], slouch: 0.0, fidget: 0.0, shows: Class::Basic.shows(), breath: 0.0, shift: 0.0, straight: 0.965, neck: 82.0, trunk: 0.10, tip: [0.0; 3], back: [-2.0, 0.0, 0.0], head: [0.0; 3], shrug: 0.0, open: 2.0, toes: 0.0, arms: [6.5, 0.0, 5.0, 0.0, 22.0], blink: [5.0, 0.10, 1.0] },
    // and it knows it is being looked at
    Bearing { walk: [1.75, 0.70, 1.06, 0.92, 0.42], slouch: -0.75, fidget: 0.15, shows: Class::Fembot.shows(), breath: 0.40, shift: 1.45, straight: 0.992, neck: 78.0, trunk: 0.32, tip: [-2.0, 0.0, 0.0], back: [-6.0, 0.0, 0.0], head: [-4.0, 4.0, 5.0], shrug: -3.0, open: 8.0, toes: 0.0, arms: [11.0, 1.0, 15.0, 22.0, 9.0], blink: [4.6, 0.30, 1.0] },
    // at attention, more or less, and wanting to be off
    Bearing { walk: [0.45, 0.85, 0.62, 0.30, 0.50], slouch: -0.20, fidget: 1.0, shows: Class::Nandroid.shows(), breath: 0.45, shift: 0.45, straight: 0.985, neck: 86.0, trunk: 0.10, tip: [1.0, 0.0, 0.0], back: [2.0, 0.0, 0.0], head: [5.0, 0.0, 4.0], shrug: 1.0, open: -1.0, toes: 0.30, arms: [8.0, 5.0, 16.0, 10.0, 12.0], blink: [2.4, 0.12, 2.0] },
    // whatever carries that much sits low on its legs, and leads with its shoulders
    Bearing { walk: [0.95, 1.30, 0.94, 0.72, 1.70], slouch: 0.30, fidget: 0.10, shows: Class::Labor.shows(), breath: 0.0, shift: 0.12, straight: 0.955, neck: 40.0, trunk: 0.72, tip: [3.0, 0.0, 0.0], back: [9.0, 0.0, 0.0], head: [-7.0, 0.0, 0.0], shrug: 4.0, open: -4.0, toes: 0.0, arms: [15.0, 6.0, 24.0, -6.0, 46.0], blink: [9.0, 0.16, 1.0] },
    Bearing { walk: [0.30, 0.80, 0.90, 0.75, 1.20], slouch: 0.10, fidget: 0.35, shows: Class::Misc.shows(), breath: 0.0, shift: 0.15, straight: 0.97, neck: 150.0, trunk: 0.06, tip: [0.0; 3], back: [2.0, 0.0, 0.0], head: [0.0, 0.0, 3.0], shrug: 0.0, open: 0.0, toes: 0.0, arms: [7.0, 8.0, 34.0, 0.0, 26.0], blink: [6.5, 0.12, 1.0] },
];

/// How a foot is put down and taken up again.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tramp {
    /// how much more of a step it spends on the ground
    pub duty: f32,
    /// how high it is lifted, against what anybody's is
    pub lift: f32,
    /// 0 from the heel over to the toes .. 1 flat, as one sets down a crate
    pub flat: f32,
    /// up on the ball of it, radians
    pub ball: f32,
    /// 1 it takes all the time there is .. more, and it is there early and waits
    pub soon: f32,
    /// it swings round the outside, for want of a knee that bends: metres
    pub round: f32,
}
impl Tramp {
    /// How far the toes point down while it bears on the ground, when somebody who goes from heel to toe would come down
    /// with `strike` and leave with `peel`.
    pub fn down(&self, strike: f32, peel: f32) -> f32 {
        let own = strike * (1.0 - 3.0 * self.ball).max(0.0) + peel;
        (own * (1.0 - self.flat)).max(self.ball)
    }
    /// On its way through the air, `u` of the way: where it is and how it is tipped. `lift` is as high as anybody lifts one,
    /// `out` the way to the outside, `pitch` how anybody would hold it.
    pub fn over(&self, u: f32, from: Vec3, land: Vec3, lift: f32, out: Vec3, pitch: f32) -> (Vec3, f32) {
        let u = (u * self.soon).min(1.0);
        // up, along, and down again; or all of it in one
        let crate_ = (((u - 0.12) / 0.70).clamp(0.0, 1.0), ease(u / 0.26).min(1.0 - ease((u - 0.70) / 0.30)));
        let foot = (ease(u), (PI * u.powf(0.72)).sin());
        let (e, h) = (foot.0 + (crate_.0 - foot.0) * self.flat, foot.1 + (crate_.1 - foot.1) * self.flat);
        let mut q = from.lerp(land, e) + out * self.round * (PI * u).sin();
        q.y = from.y + (land.y - from.y) * ease((u * 1.25).min(1.0)) + lift * self.lift * h;
        (q, (pitch * (1.0 - self.flat)).max(self.ball))
    }
}
/// By the class of whoever made the leg.
const TRAMPS: [Tramp; 5] = [
    Tramp { duty: 0.06, lift: 1.15, flat: 1.0, ball: 0.0, soon: 1.50, round: 0.0 },
    Tramp { duty: 0.02, lift: 0.85, flat: 0.0, ball: 0.10, soon: 1.0, round: 0.0 },
    Tramp { duty: 0.0, lift: 0.70, flat: 0.25, ball: 0.34, soon: 1.15, round: 0.0 },
    Tramp { duty: 0.09, lift: 1.05, flat: 0.80, ball: 0.0, soon: 1.0, round: 0.02 },
    Tramp { duty: 0.02, lift: 1.20, flat: 0.75, ball: 0.0, soon: 1.25, round: 0.0 },
];

// ------------------------------------------------------------------------------------------ going dark

/// What loses its current by itself, and gets it back by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub(super) enum Fuse {
    Knees,
    Waist,
    Arms,
    Neck,
    Eyes,
}
/// When each of them goes, in seconds from the moment the current does, and how long it takes over it: by class, in the
/// order of `Fuse`.
const GOES: [[(f32, f32); 5]; 5] = [
    // the arms drop, the knees give a little and lock; the head last, with a click
    [(0.05, 0.22), (0.34, 0.30), (0.16, 0.05), (0.70, 0.24), (1.00, 0.12)],
    // the head goes to one side as if she had thought of something; then she sinks. The eyes are the last thing
    [(0.70, 1.30), (1.45, 1.00), (0.95, 0.10), (0.10, 1.10), (2.20, 0.90)],
    // like a doll that has been let go of
    [(0.20, 0.42), (0.40, 0.42), (0.00, 0.05), (0.06, 0.42), (1.00, 0.34)],
    // the lamps first. The rest is oil, and takes its time
    [(0.90, 2.40), (0.55, 1.90), (0.80, 0.10), (0.05, 0.75), (0.22, 0.20)],
    // whatever it was holding, then the lamp; and it settles on its springs
    [(0.75, 0.80), (0.55, 0.50), (0.02, 0.05), (0.30, 0.34), (0.14, 0.16)],
];
/// And when each has it again, as shares of the time it takes to come round: from the feet up.
const COMES: [(f32, f32); 5] = [(0.16, 0.44), (0.36, 0.60), (0.50, 0.66), (0.62, 0.80), (0.78, 0.86)];
/// How long somebody takes to come round of whom nobody has said how long.
const ROUND: f32 = 1.8;

/// How they are when there is nothing in them: how far the knees give (texels of the design body), hips, back and head.
struct Slump {
    knees: f32,
    /// down on the knees and back on the heels, instead of staying on the feet
    folds: bool,
    tip: [f32; 3],
    back: [f32; 3],
    head: [f32; 3],
}
const SLUMPS: [Slump; 5] = [
    Slump { knees: 1.8, folds: false, tip: [2.0, 0.0, 0.0], back: [15.0, 0.0, 0.0], head: [40.0, 0.0, 3.0] },
    Slump { knees: 0.0, folds: true, tip: [4.0, 0.0, 6.0], back: [12.0, 10.0, 17.0], head: [18.0, 12.0, 26.0] },
    Slump { knees: 0.0, folds: true, tip: [10.0, 0.0, 0.0], back: [48.0, 4.0, 5.0], head: [38.0, 9.0, 12.0] },
    Slump { knees: 6.4, folds: false, tip: [18.0, 0.0, 3.0], back: [44.0, 0.0, 5.0], head: [30.0, 0.0, 8.0] },
    Slump { knees: 2.4, folds: false, tip: [4.0, 0.0, 2.0], back: [20.0, 0.0, 4.0], head: [34.0, 10.0, 8.0] },
];

// ------------------------------------------------------------------------------------------ what is remembered

/// What the rest of the animator has to know of a body at every turn: what it goes by, what there is of it, and which hand
/// does what is written for which.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Plan {
    pub way: Way,
    /// is there an arm, is there a leg? In the order of `Seat::LIMBS`
    pub there: [bool; 4],
    /// what is written for one hand is done with the other: now, and in whatever they did last
    pub mirror: [bool; 2],
}
impl Default for Plan {
    /// Whoever was born.
    fn default() -> Self {
        Plan { way: Way::Legs, there: [true; 4], mirror: [false; 2] }
    }
}

/// All that has to be remembered from one picture to the next of whoever was put together. (Whoever was born has none.)
#[derive(Clone, Debug)]
pub(super) struct Works {
    /// seconds since it was first seen
    pub clock: f32,
    /// seconds it has been under way, or if less than nothing standing still
    pub going: f32,
    /// how it was to stand, before anybody asked what it has to stand on
    pub asked: Stance,
    /// where the eyes want to be
    pub sees: Vec3,
    joints: [Joint; JOINTS.len()],
    neck: Joint,
    pub fresh: bool,
    /// 1 all there .. 0 dark, in the order of `Fuse`
    pub power: [f32; 5],
    /// seconds since it went dark; and how long coming round takes in all, how much of it is gone
    dark: f32,
    round: f32,
    woke: f32,
    /// what it comes to for trunk and legs, on top of whatever has struck it (`reel::Take`)
    pub take: reel::Take,
    /// how each foot is put down
    pub tramp: [Tramp; 2],
    /// a heavy foot comes down, and all of it hears; and how heavy each of them is, kilos
    thud: Wobble,
    feet: [f32; 2],
    /// it goes on when the rest of it has stopped: metres
    pub drift: Wobble,
    last: Vec3,
    /// which way the load is, texels to their right, and how much
    pub off: f32,
    /// hands with nothing else to do: at the apron, at the skirt
    fold: Follow<f32>,
    skirt: Follow<f32>,
    wring: Follow<f32>,
    /// on its way from one thing to quite another, from lying to crawling, say, or from two legs to one, for which nobody has thought of
    /// a way: how it is now, how far it has got, and how the hips lay if it has to sit up in between
    from: Option<(Box<Pose>, f32, Option<Quat>)>,
    lay: Way,
    at: [Vec3; 3],
    /// how far its neck has given under a head that lies on something (`Animator::rests`)
    nod: Vec3,
    /// how far it has had to be lifted out of the ground on the way, texels
    up: f32,
    /// what there was of it, and for how long yet something is new to it
    there: [bool; 4],
    fitted: f32,
    /// how far round each wrist has gone that goes all the way (`Act::WristRound`), radians
    twirl: [f32; 2],
    /// how far the joints have gone this picture, degrees a second all told: what one hears of them
    pub whine: f32,
    pub gait: gait::Going,
    /// something that is told (`own`), as long as it goes on; how many times there has been one; and in how many seconds the next is due, for whoever has only themselves to ask
    pub own: Option<own::Doing>,
    pub told: i64,
    pub due: f32,
    /// they have been told that something is about to happen
    pub warned: bool,
    /// for how long they have been standing about with nothing to do, seconds
    pub stood: f32,
    /// how far they have nodded off, and how far their lids have come down with that
    sleep: Follow<f32>,
    heavy: f32,
    /// the class and the model of the head on them
    pub who: Option<(Class, u8)>,
    /// what they go about on
    pub gear: Gear,
    /// a number of their own, and how many times they have gone through what they are doing (`feels`)
    dice: u64,
    pub laps: i64,
}

impl Works {
    fn new(m: &Make, phase: f32) -> Works {
        // (whoever comes into sight dark has been dark for a while; whoever is just coming round begins at the beginning)
        let up = if m.dark() || m.boot > 0.0 { 0.0 } else { 1.0 };
        Works {
            // (two of a kind that are switched on together do not do everything together)
            clock: phase * 40.0, going: -9.0, asked: Stance::Stand, sees: Vec3::NEG_Z, joints: [Joint::default(); JOINTS.len()], neck: Joint::default(), fresh: true, power: [up; 5], dark: 99.0 * (1.0 - up), round: 0.0, woke: 9.0,
            take: reel::Take::default(), tramp: [TRAMPS[0]; 2], thud: Wobble::default(), feet: [0.0; 2], drift: Wobble::default(), last: Vec3::ZERO, off: 0.0, fold: Follow::default(), skirt: Follow::default(), wring: Follow::default(), from: None, lay: Way::Legs, at: [Vec3::ZERO; 3], nod: Vec3::ZERO, up: 0.0, there: m.there(), fitted: 0.0, twirl: [0.0; 2], whine: 0.0, gait: gait::Going::default(), own: None, told: 0, due: 1.0 + 5.0 * phase, warned: false, stood: 0.0, sleep: Follow::default(), heavy: 0.0, who: Some((m.class, m.model)), gear: m.gear, dice: m.seed(0), laps: 0,
        }
    }
    pub fn live(&self, f: Fuse) -> f32 {
        ease(self.power[f as usize])
    }
    /// How far it has folded up onto its heels. (On one leg nobody stays up by themselves.)
    pub fn folded(&self, class: Class, way: Way) -> f32 {
        if SLUMPS[class as usize].folds || way == Way::Hop { 1.0 - self.live(Fuse::Knees) } else { 0.0 }
    }
    /// The current goes, joint by joint; or it comes back, from the feet up.
    fn current(&mut self, m: &Make, dt: f32) {
        let was = self.dark > 0.0;
        if m.dark() {
            self.dark += dt;
            (self.round, self.woke) = (0.0, 0.0);
            // (each of them in a way of its own)
            let h = &habit::habit(m.class, m.model).dark;
            for ((p, (from, takes)), late) in self.power.iter_mut().zip(GOES[m.class as usize]).zip(h.late) {
                *p = p.min(1.0 - ((self.dark - (from + late).max(0.0)) / (takes * h.slow)).clamp(0.0, 1.0));
            }
            return;
        }
        if was {
            // (whatever is left of it is all of it, for whoever comes to look now)
            self.round = if m.boot > 0.0 { m.boot } else { ROUND };
        }
        self.dark = 0.0;
        self.woke += dt;
        if m.boot > self.round {
            self.round = m.boot;
        }
        let b = if m.boot > 0.0 { 1.0 - m.boot / self.round.max(0.1) } else { (self.woke / self.round.max(0.1)).max(if self.round == 0.0 { 1.0 } else { 0.0 }) };
        for (p, (from, to)) in self.power.iter_mut().zip(COMES) {
            // (never faster than a joint can turn, whatever anybody has said)
            let goal = ((b - from) / (to - from)).clamp(0.0, 1.0);
            *p = p.max(goal.min(*p + dt / 0.18));
        }
    }
    /// How far it is with coming round: 0 still dark .. 1 there.
    fn awake(&self) -> f32 {
        self.power.iter().sum::<f32>() / 5.0
    }
    /// At which moment of what they are doing somebody is who goes by a row of their own, when the clock is at `t`: each gets from one moment to the next in a way of their own. One thing, a stop, the
    /// next; late to begin, and then with the whole of their weight; there at once, and waits. But where something is struck, and where it begins anew, they are in time, all of them: that is when one
    /// hears it. (The first of each class is where the clock is.)
    fn feels(&self, act: Act, t: f32) -> f32 {
        let (Some((class, model)), Some(c)) = (self.who.filter(|q| q.1 > 0), act.clip()) else { return t };
        let (a, b) = if c.beat <= 0.12 * c.len || c.beat >= 0.95 * c.len { (0.0, c.len) } else if t < c.beat { (0.0, c.beat) } else { (c.beat, c.len) };
        if t >= b || t <= a { return t; }
        let x = (t - a) / (b - a);
        // (what is over in a quarter of a second has no room for manners)
        let room = ease((b - a - 0.12) / 0.5);
        let heavy = (habit::habit(class, model).pace[0] - 1.0).clamp(-0.4, 0.9);
        // (no two strokes are the same, but with those who were made for that)
        let dice = hash01(self.dice, &[self.laps, (a > 0.0) as i64, 77]) - 0.5;
        let own = hash01(class as u64 * 64 + model as u64, &[78]) - 0.5;
        let y = match class {
            Class::Basic => x - (0.62 + 0.18 * heavy + 0.34 * own) * room * (TAU * x).sin() / TAU,
            Class::Fembot => 1.0 - (1.0 - x).powf(1.0 + (0.32 + 0.22 * heavy + 0.18 * dice) * room),
            Class::Nandroid => 1.0 - (1.0 - x).powf(1.0 + (0.62 - 0.40 * heavy + 0.40 * dice) * room),
            Class::Labor => x.powf(1.0 + (0.48 + 0.36 * heavy + 0.22 * dice) * room),
            Class::Misc => x.powf(1.0 + 0.45 * heavy * room),
        };
        a + (b - a) * y.clamp(0.0, 1.0)
    }
    /// How far it is wound up, of whoever is: they run down over so many seconds, stop, and after a while somebody has turned the key. 1 for everybody else.
    pub fn wound(&self, secs: f32) -> f32 {
        if secs <= 0.0 { 1.0 } else { (1.12 - 0.95 * (self.clock / (secs * 1.2)).fract()).clamp(0.25, 1.0) }
    }
    /// Are its arms only something that hangs there?
    pub fn slack(&self) -> bool {
        self.power[Fuse::Arms as usize] < 0.5
    }
}

/// Half as wide as a head is, texels.
const HEAD: f32 = 5.9;

/// So much of an affect, and no more: a body that shows little of what goes on in it.
fn subdued(a: affect::Affect, k: f32) -> affect::Affect {
    affect::Affect {
        curl: a.curl * k, twist: a.twist * k, list: a.list * k, nod: a.nod * k, shake: a.shake * k, tilt: a.tilt * k, shrug: a.shrug * k, open: a.open * k, sag: a.sag * k, toes: a.toes * k, hips: a.hips * k, roll: a.roll * k, out: a.out * k, elbow: a.elbow * k,
        fist: a.fist * k, guard: (a.guard * k).min(0.9), limp: (a.limp * k).min(0.85),
    }
}
/// Something slow that never quite repeats itself, -1 .. 1.
pub(super) fn drifts(t: f32, k: f32) -> f32 {
    ((t * 0.83 + k * 1.7).sin() + 0.6 * (t * 1.31 + k * 2.9).sin() + 0.35 * (t * 2.23 + k).sin()) / 1.95
}
/// A tremor in fits, about -1 .. 1.
fn trembles(t: f32, hz: f32, k: f32) -> f32 {
    let fit = ((t * 0.9 + k * 2.3).sin() + (t * 0.53 + k * 1.1).sin()) * 0.6 + 0.35;
    let w = hz * TAU;
    ((t * w + k * 1.7).sin() + 0.6 * (t * w * 1.31 + k * 2.9).sin()) * 0.62 * fit.clamp(0.12, 1.0)
}

impl Animator {
    /// Is there an arm on that side (0 left, 1 right)?
    pub fn has_arm(&self, i: usize) -> bool {
        self.plan.there[i] && self.plan.way != Way::Head
    }
    pub fn has_leg(&self, i: usize) -> bool {
        self.plan.there[2 + i] && !matches!(self.plan.way, Way::Head | Way::Roll)
    }

    /// Whoever has no `Make` was born, whatever has gone before.
    pub(super) fn born(&mut self) {
        if self.works.is_some() {
            (self.works, self.plan) = (None, Plan::default());
        }
    }
    /// The manner of whoever was put together, laid over whatever they are doing: how much of it their body will do, with
    /// what, and how far there is any current to do it with. Gives back what they are doing, as far as that goes.
    pub(super) fn made<'a>(&mut self, dt: f32, d: &Drive<'a>, m: &Make) -> Drive<'a> {
        let first = self.works.is_none();
        let mut w = self.works.take().unwrap_or_else(|| Box::new(Works::new(m, self.phase)));
        let mut e = Drive { ..*d };
        let b = bearing(m);
        w.clock += dt;
        // (whatever holds on to anything says so again every time)
        w.gait.held = [0.0; 2];
        let t = w.clock;
        let k = self.shape.s;
        let speed = Vec3::new(d.vel.x, 0.0, d.vel.z).length();
        w.current(m, dt);
        (w.who, w.gear) = (Some((m.class, m.model)), m.gear);
        let asks = match &mut self.grip { Some(g) if self.plan.way == Way::Head => g.asked_now(), _ => None };
        self.goes_on(&mut w, m, dt, d, asks);
        let up = w.awake();

        // ---- what there is to do it with
        let mut plan = Plan { there: m.there(), ..self.plan };
        for i in 0..4 {
            let ill = m.parts[2 + i].map_or(0.0, |p| p.ill());
            e.hurt[2 + i] = if i < 2 && !m.works(i) { 1.0 } else if i < 2 { e.hurt[2 + i].max(0.55 * ill) } else if m.works(i) { e.hurt[2 + i].max(0.80 * ill) } else { 0.0 };
            // (one that is broken hangs, and is not going to come back while one waits)
            if m.parts[2 + i].is_some_and(|p| p.grade == 0) && i < 2 {
                e.woe.limp[i] = !w.slack() as i32 as f32;
            } else if !plan.there[i] {
                e.woe.limp[i] = 0.0;
            }
        }
        let hands = [m.works(0), m.works(1)];
        let mirror = hands[0] && (m.left || !hands[1]);
        if mirror != plan.mirror[0] || e.act != self.act {
            plan.mirror[1] = plan.mirror[0];
            if e.act == self.act && !first {
                // the other hand takes it up from here
                self.old = Some((self.act, w.feels(self.act, self.act_t), self.act_w));
                self.act_w = 0.0;
            }
            plan.mirror[0] = mirror;
        }
        for i in 0..2 {
            if !hands[i] {
                e.hold[i] = 0;
            }
        }
        // (nobody holds a weapon in a hand that is not there)
        e.arm = e.arm.filter(|g| hands[reel::grips(g)]);

        // ---- how it gets about, and what that makes of how it was to stand
        w.going = if speed > 0.10 { w.going.max(0.0) + dt } else { w.going.min(0.0) - dt };
        let moving = speed > 0.10 || w.going > -0.55;
        w.asked = d.stance;
        let way = gait::way(m, d.stance, moving);
        plan.way = way;
        self.plan = plan;
        e.stance = gait::bears(way, d.stance);
        if first {
            // whoever is first seen on a shelf, or on the ground, has been there for a while
            w.fresh = true;
            if is_special(e.stance) {
                (self.special, self.last_special) = (Follow::at(1.0), e.stance);
            }
        }
        if w.power[Fuse::Knees as usize] < 0.5 && matches!(e.stance, Stance::Crouch | Stance::Kneel) && way == Way::Legs {
            e.stance = Stance::Stand;
        }

        if let (Some(o), false) = (&w.own, d.stance == Stance::Held) {
            let node = glam::Affine3A::from_rotation_translation(Quat::from_rotation_y(d.yaw), d.pos);
            if let Some(p) = self.sees(o.now().look, &node, d.gaze) { e.gaze = Some(p); }
        }

        // ---- quick or slow about it
        let low = ((0.14 - m.charge) / 0.14).clamp(0.0, 1.0);
        let heavy = if m.class == Class::Labor { 0.80 } else { 1.0 };
        e.rate *= (1.0 + 0.07 * m.tempo.clamp(-2.5, 2.5)) * heavy * (1.0 - 0.45 * low);
        e.signs.tired = e.signs.tired.max(0.8 * low * (up > 0.98) as i32 as f32);
        if up < 0.98 {
            // nobody is at home for any of this
            let gone = 1.0 - ease(up);
            (e.act, e.talk) = (if gone > 0.35 { Act::None } else { e.act }, e.talk * (1.0 - gone));
            e.mood.fade(1.0 - gone);
            if w.live(Fuse::Neck) < 0.6 {
                e.gaze = None;
            }
            if w.slack() {
                e.arm = e.arm.filter(|_| way == Way::Haul);
            }
        }

        // ---- how it holds itself
        let still = 1.0 - ease(speed / 0.9);
        let mut g = reel::Take::default();
        let calm = still * up * matches!(e.stance, Stance::Stand | Stance::Sit | Stance::Floor | Stance::Kneel) as i32 as f32;
        let add = |a: &mut [f32; 3], b: [f32; 3], k: f32| (0..3).for_each(|i| a[i] += b[i] * k);
        add(&mut g.tip, b.tip, calm);
        add(&mut g.back, b.back, 0.35 + 0.65 * calm);
        add(&mut g.head, b.head, calm);
        g.shrug = [b.shrug; 2];
        g.round = -b.open;
        g.toes = b.toes * up;
        // (whoever is sure of themselves stands straighter; whoever is not has a way of dipping at the knee)
        g.back[0] -= 1.6 * m.poise.clamp(-2.0, 2.0) * (m.class != Class::Basic) as i32 as f32;
        if m.class == Class::Nandroid {
            // a bob, now and then, as if somebody had come into the room
            let u = (t * 0.115 + 0.4).fract() * 8.7;
            g.drop += 1.1 * calm * if u < 0.42 { (PI * u / 0.42).sin() } else { 0.0 };
        }
        // a doll of a face, tilted at whatever it is told
        g.head[2] += b.head[2] * calm * (0.9 * (3.0 * drifts(t * 0.55, (m.seed(0) % 97) as f32)).clamp(-1.0, 1.0) - 1.0);

        // ---- heavier on one side than on the other
        w.off = load(m, &self.shape);
        let lean = (w.off / (self.shape.shoulder - self.shape.hip).max(4.0)).atan().to_degrees().clamp(-16.0, 16.0);
        if way != Way::Head && w.off.abs() > 0.15 {
            g.hips.x -= (w.off / k).clamp(-3.4, 3.4) * 0.75;
            g.back[2] -= lean * 1.05;
            g.head[2] += lean * 0.45;
            g.shrug[(w.off > 0.0) as usize] -= 0.65 * lean.abs();
            g.shrug[(w.off < 0.0) as usize] += 0.30 * lean.abs();
        }

        // ---- a heavy foot, and what is over it
        if let Some((i, v)) = self.footfall {
            if let Some(p) = m.parts[4 + i.min(1)].filter(|p| p.class == Class::Labor || p.kilos > 30.0) {
                w.thud.kick(Vec3::new(0.0, (p.kilos / 26.0).min(1.6) * (0.5 + 0.4 * v).min(1.3) * 11.0, 0.0));
            }
        }
        w.feet = [4, 5].map(|i| m.parts[i].map_or(0.0, |p| p.kilos));
        g.drop += w.thud.step(3.1, 0.34, dt).y.clamp(-1.6, 2.4);
        g.back[0] += 1.7 * w.thud.x.y.clamp(-1.5, 2.2);
        // and what weighs that much is not stopped by wishing
        let to = Quat::from_rotation_y(d.yaw).inverse();
        let mass = m.parts.iter().flatten().map(|p| p.kilos).sum::<f32>();
        if m.class == Class::Labor || mass > 150.0 {
            let dv = if first { Vec3::ZERO } else { (d.vel - w.last).clamp_length_max(2.0) };
            w.drift.kick(Vec3::new(-dv.x, 0.0, -dv.z) * 0.55);
        }
        w.last = d.vel;
        let slide = to * w.drift.step(0.85, 0.42, dt).clamp_length_max(0.13);
        let reach = 32.0 / k;
        g.hips += Vec3::new(slide.x, 0.0, slide.z) * reach * way.walks() as i32 as f32;
        g.back[0] += slide.z * 95.0;
        g.back[2] += slide.x * 60.0;

        // ---- with nothing in them
        if up < 0.999 {
            let q = &SLUMPS[m.class as usize];
            let gone = |f: Fuse| 1.0 - w.live(f);
            // (on a chair there is less far to go; and what stands on its own works does not fold)
            let sat = if matches!(e.stance, Stance::Sit | Stance::Floor) || way == Way::Stump { 0.75 } else { 1.0 };
            g.drop += q.knees * gone(Fuse::Knees) * if way == Way::Roll { 0.35 } else { 1.0 };
            add(&mut g.tip, q.tip, gone(Fuse::Waist) * sat);
            add(&mut g.back, q.back, gone(Fuse::Waist) * sat);
            add(&mut g.head, q.head, gone(Fuse::Neck));
            let h = &habit::habit(m.class, m.model).dark;
            add(&mut g.back, h.back, gone(Fuse::Waist) * sat);
            add(&mut g.head, h.head, gone(Fuse::Neck));
            g.shrug = g.shrug.map(|s| s - 8.0 * gone(Fuse::Arms));
            g.round += 9.0 * gone(Fuse::Arms);
            g.toes *= 1.0 - gone(Fuse::Knees);
            // the current comes back into a joint with a jerk
            for (n, p) in w.power.iter().enumerate().filter(|_| !m.dark()) {
                let j = (PI * *p).sin().max(0.0) * trembles(t, 9.0, n as f32);
                match n { 0 => g.drop += 0.5 * j, 1 => g.back[0] += 5.0 * j, 3 => g.head[1] += 8.0 * j, _ => {} }
            }
        }
        // ---- asleep on their feet, on the mains or on a chair: they nod towards how they would be with nothing in them, and each of them in the way they do that
        let sleeps = up > 0.99 && e.talk < 0.05 && (e.act == Act::Charge || d.gaze.is_none() && matches!(d.stance, Stance::Sit | Stance::Lie | Stance::Side));
        // (down slowly, and up again at once)
        let k = w.sleep.to(sleeps as i32 as f32, if sleeps { 1.1 } else { 0.28 }, dt);
        w.heavy = 0.0;
        if k > 0.004 {
            let h = &habit::habit(m.class, m.model).dark;
            // (and once in a while they come up a little, one sees something of their eyes, and they nod off again)
            let ups = drifts(t * 0.21, 31.0);
            // (the first of each class sleeps with open eyes, as it always has)
            if m.model > 0 { w.heavy = ease((k - 0.4) / 0.5) * (1.0 - 0.34 * ease((-ups - 0.35) / 0.4)); }
            let k = k * (0.42 + 0.10 * ups) * calm;
            add(&mut g.head, h.head, k);
            add(&mut g.back, h.back, 0.5 * k);
        }
        // ---- something in there that nobody put in
        if m.ghost && up > 0.99 {
            let (n, u) = ((t / 19.0).floor() as i64, (t / 19.0).fract() * 19.0);
            let from = 3.0 + 11.0 * hash01(m.seed(0), &[n, 1]);
            let on = ease((u - from) / 1.1) * (1.0 - ease((u - from - 2.4) / 0.35)) * calm;
            let way = if hash01(m.seed(0), &[n, 2]) < 0.5 { 1.0 } else { -1.0 };
            g.head[1] += 34.0 * way * on;
            g.head[2] += 13.0 * way * on;
        }
        // ---- feet
        for i in 0..2 {
            let p = m.parts[4 + i];
            let mut q = TRAMPS[p.map_or(m.class, |p| p.class) as usize];
            let ill = p.map_or(0.0, |p| p.ill());
            // (up on her toes is something she was taught; it takes a foot that was made for it)
            q.ball = if m.class == Class::Nandroid { q.ball.max(0.10) } else { q.ball * 0.6 };
            q.round += 0.075 * ill;
            q.lift *= 1.0 - 0.45 * ill;
            q.flat = q.flat.max(ill);
            // (there is only time to wait for the other when there is time)
            q.soon = 1.0 + (q.soon - 1.0) * (1.0 - ease((speed - 0.5) / 0.7));
            w.tramp[i] = q;
        }
        // ---- and hands with nothing to do
        let busy = e.act != Act::None || e.arm.is_some() || e.hold != [0; 2] || !way.stands() || up < 0.9 || matches!(e.stance, Stance::Floor);
        let maid = m.class == Class::Nandroid && !busy;
        let run = speed > 1.7;
        let nerves = (d.mood.fear * 1.3 + d.mood.shame * 0.9 + 0.5 * m.dread - 0.28).clamp(0.0, 1.0);
        w.fold.to((maid && !run) as i32 as f32 * habit::habit(m.class, m.model).stands.folds, 0.13, dt);
        w.skirt.to((maid && run) as i32 as f32, 0.10, dt);
        w.wring.to(nerves, 0.25, dt);
        w.take = g;
        self.works = Some(w);
        self.sits_up(d);
        e
    }

    /// What has struck them, and what they are made of, in one.
    pub(super) fn worked(&self) -> reel::Take {
        let a = self.reels.take;
        let Some(w) = &self.works else { return a };
        let b = &w.take;
        let three = |x: [f32; 3], y: [f32; 3]| [x[0] + y[0], x[1] + y[1], x[2] + y[2]];
        reel::Take {
            drop: a.drop + b.drop, hips: a.hips + b.hips, tip: three(a.tip, b.tip), back: three(a.back, b.back), head: three(a.head, b.head), shrug: [a.shrug[0] + b.shrug[0], a.shrug[1] + b.shrug[1]], round: a.round + b.round, toes: a.toes + b.toes,
            jolt: a.jolt + b.jolt, skull: a.skull + b.skull, hop: a.hop,
        }
    }
    /// How far it has thrown itself off the ground, texels.
    pub(super) fn leaps(&self) -> f32 {
        self.works.as_ref().map_or(0.0, |w| w.take.hop)
    }
    /// How straight a leg gets under them, `walk` of the way from standing still to walking: 1 as straight as it will go.
    pub(super) fn straight(m: &Make, walk: f32) -> f32 {
        let most = if m.class == Class::Labor { 0.978 } else { 0.992 };
        most + (bearing(m).straight - most) * walk
    }
    /// How long a thigh is and how long a shin, by the bones.
    pub(super) fn bones_of(&self, side: f32) -> [f32; 2] {
        let [t, s, f, _] = B::leg(side);
        [(self.rest.at(t) - self.rest.at(s)).length(), (self.rest.at(s) - self.rest.at(f)).length()]
    }
    /// Is there a leg on that side that carries anything?
    pub(super) fn bears_on(&self, i: usize, d: &Drive) -> bool {
        d.make.is_none_or(|m| m.works(2 + i))
    }
    /// Half as long as it takes to get from standing to anything else.
    pub(super) fn unhurried(&self) -> f32 {
        if matches!(self.plan.way, Way::Haul | Way::Stump) { 0.17 } else { 0.10 }
    }

    // ------------------------------------------------------------------------------------ what is done with which hand

    /// The side that does what is written for the right one: 1, for everybody who has it.
    pub(super) fn kicks(&self) -> usize {
        !self.plan.mirror[0] as usize
    }
    pub(super) fn turned(&self, old: bool) -> bool {
        self.plan.mirror[old as usize]
    }
    /// What an arm has to do in a clip. `old`: in the one that is just going out.
    pub(super) fn track(&self, c: &clip::Clip, i: usize, old: bool) -> &'static [clip::Hk] {
        if (i == 0) != self.turned(old) { c.left } else { c.right }
    }
    /// And what the back has to do, and the feet: right and left.
    /// At which moment of what they are doing they are just now (`Works::feels`).
    pub(super) fn felt(&self) -> f32 {
        self.works.as_ref().map_or(self.act_t, |w| w.feels(self.act, self.act_t))
    }
    pub(super) fn bent(&self, c: &clip::Clip, t: f32, old: bool) -> clip::Bk {
        let mut q = clip::body(c, t.min(c.len));
        // (whoever does everything large nods, bows and looks about large as well; but what has to be reached is where it is)
        if let Some((class, model)) = self.works.as_ref().and_then(|w| w.who).filter(|q| q.1 > 0) {
            if !c.right.iter().chain(c.left).any(|k| matches!(k.a, clip::A::Tgt | clip::A::Floor)) {
                let large = 1.0 + 0.6 * (habit::habit(class, model).size[0].clamp(0.5, 1.6) - 1.0);
                for v in [&mut q.spine, &mut q.head] { v.iter_mut().for_each(|a| *a *= large); }
            }
        }
        if self.turned(old) {
            for v in [&mut q.pel, &mut q.spine, &mut q.head] {
                (v[1], v[2]) = (-v[1], -v[2]);
            }
        }
        q
    }
    pub(super) fn stepped(&self, a: Act, t: f32, old: bool) -> ([f32; 4], [f32; 4]) {
        let (r, l) = clip::step(a, t);
        match self.plan.way {
            // (it takes two of them)
            Way::Legs => if self.turned(old) { (l, r) } else { (r, l) },
            _ => ([0.0; 4], [0.0; 4]),
        }
    }
    /// What nobody does without looking at it: where that is, in the world.
    pub(super) fn watched(&self, d: &Drive) -> Option<Vec3> {
        if !matches!(d.act, Act::SeeHand | Act::TryArm | Act::MissArm | Act::OffArm | Act::OnArm | Act::WristRound | Act::SelfTest | Act::PlugIn | Act::Behold | Act::TakeUp | Act::Punt | Act::Shelve | Act::Dust) || d.view.is_some() {
            return None;
        }
        let (lead, t) = (self.kicks(), if self.act == d.act { self.act_t } else { 0.0 });
        let h = self.shape.h;
        // (the eyes do most of it: a head that size hides everything when it is let down)
        let world = |p: Vec3| d.pos + Quat::from_rotation_y(d.yaw) * p.lerp(Vec3::new(p.x * 0.7, h * 0.80, p.z.min(-h * 0.30) - h * 0.32), 0.42) / 32.0;
        let bone = |i: usize, n: usize| self.frames.pos(B::arm(i as f32 * 2.0 - 1.0)[n]);
        let hand = |i: usize| world(bone(i, 3));
        // (a little out from the shoulder: that is where there is something to be seen)
        let socket = world(bone(1 - lead, 1) + Vec3::new((0.5 - lead as f32) * 7.0, -1.0, -5.0) * self.shape.s);
        let held = world((bone(0, 3) + bone(1, 3)) * 0.5 + Vec3::Y * 2.0 * self.shape.s);
        let local = |p: Vec3| Quat::from_rotation_y(-d.yaw) * (p - d.pos) * 32.0;
        let low = world(d.tgt.map_or(Vec3::new(0.0, 2.0, -20.0) * self.shape.s, local));
        match d.act {
            Act::SeeHand | Act::WristRound | Act::TryArm => Some(hand(lead)),
            Act::MissArm => (0.2..3.1).contains(&t).then_some(socket),
            Act::OffArm => Some(if t < 2.4 { socket } else { hand(lead) }),
            Act::OnArm => Some(if t < 2.6 { socket } else { hand(1 - lead) }),
            Act::SelfTest => Some(hand(if t < 2.2 { lead } else { 1 - lead })),
            Act::Behold => Some(held),
            Act::TakeUp => Some(if t < 1.2 { low } else { held }),
            Act::Punt => Some(low),
            Act::PlugIn => d.tgt.filter(|_| t < 1.0).map(|p| world(local(p))),
            _ => d.tgt.map(|p| world(local(p))),
        }
    }

    /// A head is as wide as it is, however small whoever has it between their hands: they do not go into it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn beside(&self, act: Act, a: A, p: Vec3, side: f32, fr: &Frames, d: &Drive, local: &dyn Fn(Vec3) -> Vec3) -> Vec3 {
        let mid = match a {
            A::Tgt if matches!(act, Act::Behold | Act::TakeUp) => d.tgt.map_or(0.0, |q| local(q).x),
            A::Front if matches!(act, Act::Behold | Act::TakeUp) => fr.pos(B::Chest).x,
            _ => return p,
        };
        // (and what is broader is held out farther, or they would stand in it)
        let z = if self.broad > HEAD && matches!(a, A::Front) { p.z.min(-self.broad.min(9.0) - 5.5 * self.shape.s) } else { p.z };
        Vec3::new(mid + side * ((p.x - mid) * side).max(HEAD).max(self.broad), p.y, z)
    }
    /// Where a head sits that is held between their hands (`Act::Behold`, `Act::TakeUp`), or at the side of the one there is: the
    /// end of its neck, and turned so that it has whoever holds it to look at. `tall` is how high that head is. The body's own
    /// space, texels.
    pub fn cradle(&self, tall: f32) -> glam::Affine3A {
        let k = self.shape.s;
        let hand = |i: usize| Vec3::from(self.grip(i == 1).translation);
        let mid = match [self.has_arm(0), self.has_arm(1)] {
            [true, true] => (hand(0) + hand(1)) * 0.5,
            [false, false] => self.frames.0[B::Chest.i()].transform_point3(Vec3::new(0.0, 0.0, -12.0 * k)),
            [l, _] => hand(!l as usize) + self.frames.rot(B::Chest) * Vec3::X * if l { 1.0 } else { -1.0 } * (6.2 * k).max(HEAD),
        };
        // (it is looked down at, and looks up)
        let to = self.eye_pos() - mid;
        let z = -Vec3::new(to.x, to.y * if self.broad > HEAD { 0.25 } else { 0.55 }, to.z).normalize_or(Vec3::Z);
        let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
        let q = Quat::from_mat3(&glam::Mat3::from_cols(x, z.cross(x), z));
        glam::Affine3A::from_rotation_translation(q, mid - q * Vec3::Y * tall * 0.5)
    }

    /// Laid on a bench and worked on (`Act::Serviced`). Somebody pulls at a wire, and a forearm goes up that nobody has told to;
    /// the hand on it closes, and turns; something jumps in the chest; a knee comes up. And they watch it happen.
    pub(super) fn benched(&self, q: &mut Pose) {
        let one = |a: Act, w: f32| (a == Act::Serviced).then_some(w);
        let (Some(k), Some(w)) = (one(self.act, self.act_w).or(self.old.and_then(|(a, _, w)| one(a, w))), &self.works) else { return };
        // (it goes on for longer than the clip does)
        let u = w.clock.rem_euclid(8.0);
        let on = |from: f32, to: f32, takes: f32| ease((u - from) / takes) * (1.0 - ease((u - to) / takes));
        let (i, side) = (self.kicks(), self.kicks() as f32 * 2.0 - 1.0);
        let (arm, knee) = (on(0.3, 3.1, 0.55) * k, on(4.9, 6.6, 0.34) * k);
        let [_, ua, fa, ha, fi, _] = B::arm(side);
        if self.has_arm(i) && arm > 0.001 {
            let shut = on(1.0, 1.35, 0.12).max(on(1.75, 2.35, 0.30));
            let to = |q: &mut Quat, r: Quat| *q = q.slerp(r, arm);
            to(&mut q.rot[ua.i()], rz(side * 26.0) * rx(9.0));
            to(&mut q.rot[fa.i()], rx(88.0) * ry(side * 75.0 * on(1.6, 2.5, 0.35)));
            to(&mut q.rot[ha.i()], rx(-9.0 * shut));
            to(&mut q.rot[fi.i()], rz(-side * (8.0 + 78.0 * shut)));
        }
        let [th, sh, ft, _] = B::leg(side);
        if self.has_leg(i) && knee > 0.001 {
            let to = |q: &mut Quat, r: Quat| *q = q.slerp(r, knee);
            to(&mut q.rot[th.i()], rx(47.0) * rz(side * 5.0));
            to(&mut q.rot[sh.i()], rx(-82.0));
            to(&mut q.rot[ft.i()], rx(4.0));
        }
        // the shoulders come off the bench for a moment
        let jump = ((u - 3.9) / 0.05).clamp(0.0, 1.0) * (-(u - 3.95).max(0.0) / 0.16).exp() * k * (u > 3.9) as i32 as f32;
        q.rot[B::Chest.i()] *= rx(9.0 * jump);
        let sees = on(0.5, 3.0, 0.5) * k;
        q.rot[B::Neck.i()] = q.rot[B::Neck.i()].slerp(euler([15.0, side * 13.0, 0.0]), sees.max(0.8 * knee));
        q.rot[B::Head.i()] = q.rot[B::Head.i()].slerp(euler([14.0, side * 15.0, 0.0]), sees.max(0.8 * knee));
    }

    /// How they walk, and how much of what they feel shows in it.
    pub(super) fn taught(&mut self, m: &Make) {
        let b = bearing(m);
        let up = self.works.as_ref().map_or(1.0, |w| w.awake());
        let (s, [sway, bounce, stride, swing, width]) = (self.gait, b.walk);
        // (one that is made to step equally steps equally, whoever it is; the others are somebody)
        let own = |v: f32, plain: f32| plain + (v - plain) * (0.35 + 0.65 * b.shows).min(1.0);
        let quick = 1.0 + 0.045 * m.tempo.clamp(-2.5, 2.5);
        self.gait = Style {
            sway: own(s.sway, 1.0) * sway * up, bounce: own(s.bounce, 1.0) * bounce, stride: own(s.stride, 1.0) * stride / quick, swing: own(s.swing, 1.0) * swing, slouch: b.slouch + (s.slouch * 0.5) * b.shows * (m.class != Class::Basic) as i32 as f32,
            width: own(s.width, 1.0) * width, fidget: s.fidget * b.fidget,
        };
        self.aff = subdued(self.aff, b.shows * up);
    }

    /// How far a neck goes round, degrees; how much of a turn the chest makes; and how slow it is about it.
    pub(super) fn neck_of(m: &Make) -> (f32, f32) {
        let b = bearing(m);
        (b.neck, b.trunk)
    }
    /// How much air there is in them, for the look of it; and how much of their weight goes onto one leg.
    pub(super) fn airs(m: &Make) -> (f32, f32) {
        let b = bearing(m);
        (b.breath, b.shift)
    }

    /// Arms with nothing to do, as they were taught to hold them. `ph` is how far they are with a stride.
    pub(super) fn loose_arms(&self, pose: &mut Pose, d: &Drive, m: &Make, ph: f32, walk: f32, run: f32) {
        let Some(w) = &self.works else { return };
        let (s, way) = (&self.shape, self.plan.way);
        let b = bearing(m);
        let [abd, ahead, elbow, wrist, fist] = b.arms;
        let up = w.live(Fuse::Arms);
        for i in 0..2 {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let [_, ua, fa, ha, fi, tb] = B::arm(side);
            let Some(p) = m.parts[2 + i] else { continue };
            let wave = (ph + if i == 0 { PI } else { 0.0 } + 0.15).cos();
            // what goes in steps goes to and fro at one speed, and stops at either end
            let wave = if p.class == Class::Basic { (wave.clamp(-1.0, 1.0).asin() / (PI * 0.5) * 1.55).clamp(-1.0, 1.0) } else { wave };
            let hurt = d.hurt[2 + i].clamp(0.0, 1.0);
            let amp = walk * (15.0 + 17.0 * run) * self.gait.swing * (1.0 - 0.7 * hurt);
            let (out, fwd, bent) = w.gait.arms(i, way, w.clock);
            // (wide hips and a wide back hold them off)
            let abd = abd + s.torso(17.0).hw / s.s * 0.35 + self.aff.out + out;
            let bent = elbow + (7.0 * walk + 58.0 * run) * (m.class != Class::Basic) as i32 as f32 + self.aff.elbow + bent + 6.0 * wave.max(0.0) * walk;
            let ahead = ahead * (1.0 - walk) - 1.0 + wave * amp + fwd;
            let to = |q: &mut Quat, r: Quat| *q = q.slerp(r, up);
            to(&mut pose.rot[ua.i()], rz(side * abd) * rx(ahead) * ry(side * 6.0));
            to(&mut pose.rot[fa.i()], rx(bent.clamp(0.0, 128.0)) * rz(side * -3.0));
            to(&mut pose.rot[ha.i()], rx(-wrist * 0.4) * rz(side * wrist));
            let hold = d.hold[i] > 0;
            let curl = (fist + 55.0 * self.aff.fist).min(86.0);
            pose.rot[fi.i()] = rz(-side * if hold { 78.0 } else { curl });
            pose.rot[tb.i()] = rz(-side * if hold { 38.0 } else { 6.0 }) * ry(side * if hold { 35.0 } else { 0.0 });
        }
    }

    /// Hands that have been taught where to be when nobody wants them for anything: one over the other at an apron, at the
    /// skirt when there is any hurry, and round each other when there is anything to worry about.
    pub(super) fn habits(&mut self, pose: &mut Pose, fr: &mut Frames, d: &Drive, m: &Make, local: &dyn Fn(Vec3) -> Vec3) {
        let Some(w) = &self.works else { return };
        let (fold, skirt, wring, t) = (w.fold.x.clamp(0.0, 1.0), w.skirt.x.clamp(0.0, 1.0), w.wring.x.clamp(0.0, 1.0), w.clock);
        if fold.max(skirt) < 0.02 {
            return;
        }
        let free = 1.0 - self.act_w * (self.act != Act::None) as i32 as f32;
        for i in 0..2 {
            if !m.works(i) || self.reels.taken(i) > 0.5 {
                continue;
            }
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            // (round and round, at the height of the heart, and tighter the worse it is)
            let (s, c) = (t * (5.0 + 3.0 * wring) + PI * i as f32).sin_cos();
            let up = 3.2 * wring;
            let at = if i == 0 { [-0.9 - 0.8 * wring * s, -4.2 + up + 1.0 * wring * c, 0.5 + 0.5 * wring] } else { [-0.5 - 0.6 * wring * s, -3.2 + up + 1.0 * wring * c, 1.2 + 0.4 * wring] };
            let p = self.anchor(A::Belly, at, side, fr, d, local);
            let w = fold * free;
            if w > 0.02 {
                self.reach(pose, fr, side, p, w, if i == 0 { P::Me } else { P::In }, 0.18 + 0.45 * wring, A::Belly);
            }
            let w = skirt * free;
            if w > 0.02 {
                let p = self.anchor(A::Hip, [2.0, -7.0, 1.6], side, fr, d, local);
                self.reach(pose, fr, side, p, w, P::In, 0.85, A::Tgt);
            }
        }
    }

    /// Arms with nothing going through them hang from wherever the shoulders are, and lie on the ground where that is nearer.
    pub(super) fn hang_arms(&self, pose: &mut Pose, fr: &mut Frames, d: &Drive) {
        let Some(w) = &self.works else { return };
        let k = 1.0 - w.live(Fuse::Arms);
        if k < 0.01 {
            return;
        }
        let s = self.shape.s;
        for i in 0..2 {
            if !self.plan.there[i] {
                continue;
            }
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let (sh, long) = (fr.pos(B::arm(side)[1]), self.arm_len(side));
            let floor = self.floor_at(sh + Vec3::new(side * 0.4, 0.0, -0.4) * long, d) + 0.8 * s;
            let high = (sh.y - floor).max(0.0);
            let p = if high > long * 0.97 {
                sh + Vec3::new(side * 0.05, -0.984, -0.05) * long
            } else {
                // as far out over the ground as there is any of it left
                let out = ((long * 0.94).powi(2) - high * high).max(0.0).sqrt();
                Vec3::new(sh.x + side * 0.66 * out, floor, sh.z - 0.75 * out)
            };
            self.reach(pose, fr, side, p, k, if high > long * 0.97 { P::In } else { P::Up }, 0.32, A::Back);
        }
    }
    /// No hand goes through the floor, however long the arm is that it is on: it drags its knuckles.
    fn knuckles(&self, pose: &mut Pose, d: &Drive, held: [f32; 2]) {
        if d.view.is_some() || self.arms_on() > 0.5 {
            return;
        }
        let mut fr = Frames::solve(&self.rest, pose);
        for i in 0..2 {
            // (one that has been put down flat on it is on it)
            if !self.has_arm(i) || held[i] > 0.95 {
                continue;
            }
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let [_, _, _, ha, fi, tb] = B::arm(side);
            let hand = self.hand_len(i == 1);
            for _ in 0..3 {
                let m = fr.0[ha.i()];
                let low = [0.10, 0.50, 0.95].map(|k| m.transform_point3(Vec3::new(0.0, -hand * k, 0.0))).into_iter().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap_or_default();
                let short = self.floor_at(low, d) + 0.45 * self.shape.s - low.y;
                if short <= 0.02 {
                    break;
                }
                let keep = [fi, tb].map(|b| pose.rot[b.i()]);
                let p = m.transform_point3(Vec3::new(0.0, -hand * 0.42, 0.0)) + Vec3::Y * (short + 0.05);
                self.reach(pose, &mut fr, side, p, 1.0, P::Auto, 0.0, A::Back);
                for (b, q) in [fi, tb].into_iter().zip(keep) {
                    pose.rot[b.i()] = q;
                }
                fr.update_from(&self.rest, pose, ha.i());
            }
        }
    }

    /// The whole pose, passed through the joints that have to carry it out.
    pub(super) fn geared(&mut self, pose: &mut Pose, dt: f32, d: &Drive, m: &Make) {
        let Some(mut w) = self.works.take() else { return };
        let way = self.plan.way;
        let quick = self.reels.fall.is_some() || self.reels.rise.is_some();
        let went = self.driven(pose, &mut w, dt, d, m, quick) + self.nodded(pose, &mut w, dt, d, m, quick);
        w.whine = went.to_degrees() / dt.max(1e-3);
        if d.stance == Stance::Held {
            // (and there is no ground, nor any way of getting there but this one: the rest of it is seen to in `held`)
            w.fresh = false;
            self.works = Some(w);
            return;
        }
        self.haunted(pose, &w, m);
        let between = self.passes(pose, &mut w, dt, d);
        self.knuckles(pose, d, if between { [0.0; 2] } else { w.gait.held });
        self.twirls(pose, &mut w, dt, m);
        // (a foot that weighs forty kilos is put down harder than one that weighs ten)
        if let (Some((i, v)), true) = (self.footfall, way.walks()) {
            self.footfall = Some((i, v * m.parts[4 + i.min(1)].map_or(1.0, |p| (p.kilos / 10.0).clamp(0.6, 2.4))));
        }
        w.fresh = false;
        let sees = w.sees;
        self.works = Some(w);
        if way != Way::Head {
            // (whoever lies there has not been told where to turn their head, and has eyes all the same)
            let sees = if matches!(d.stance, Stance::Lie | Stance::Side | Stance::Down | Stance::Swim) {
                let fr = Frames::solve(&self.rest, pose);
                let ahead = fr.rot(B::Head) * Vec3::NEG_Z;
                d.gaze.map_or(ahead, |p| (Quat::from_rotation_y(d.yaw).inverse() * (p - d.pos) * 32.0 - fr.pos(B::Head)).normalize_or(ahead))
            } else {
                sees
            };
            self.eyes(pose, dt, d, sees);
        }
    }
    /// How much of a hitch there is in all of it: that is how its boards came out.
    fn steps(m: &Make) -> f32 {
        0.45 * m.servo.clamp(0.0, 2.5) / 2.5
    }
    /// Trunk and arms, joint by joint, each by the works of its own part. Gives back how far they have gone, radians.
    fn driven(&self, pose: &mut Pose, w: &mut Works, dt: f32, d: &Drive, m: &Make, quick: bool) -> f32 {
        let t = w.clock;
        let armed = self.arms_on();
        // (whatever has its hands on the ground has its back held by them)
        let trunk = if self.plan.way.crawls() || quick { 0.0 } else { 1.0 - armed.max(w.gait.held[0]).max(w.gait.held[1]) };
        // (of whoever is held the arms are not worked out yet: `held`)
        let held = d.stance == Stance::Held;
        let trunk = if held { trunk * w.live(Fuse::Waist) } else { trunk };
        let mut went = 0.0f32;
        for (n, (b, of)) in JOINTS.into_iter().enumerate() {
            let q = pose.rot[b.i()];
            let part = m.parts[if of == 0 { 1 } else { of }];
            let (Some(p), false) = (part, w.fresh || d.view.is_some()) else {
                w.joints[n] = Joint::at(q);
                continue;
            };
            let ill = p.ill();
            let mut g = MOTORS[p.class as usize][of.min(2)].worn(ill, Self::steps(m));
            if of >= 2 && w.slack() {
                // a weight on a string
                g = motor(0.0, 0.0, 900.0, 1.2, 0.26);
            }
            // (one joint of an arm that is no longer much good, and always the same one)
            if of >= 2 && ill > 0.05 && [B::UArmL, B::FArmL, B::HandL][(p.seed % 3) as usize].i() + if of == 3 { B::UArmR.i() - B::UArmL.i() } else { 0 } == b.i() {
                g = g.stuck(ill);
            }
            if matches!(b, B::FingL | B::FingR) {
                g = Motor { slack: g.slack * 1.6, ..g };
            }
            // (one that is broken goes wherever it is thrown; but it is heavy, and does not get there all at once)
            let broken = of >= 2 && p.grade == 0;
            if broken {
                g = motor(0.0, 0.0, 900.0, 3.6, 1.0);
            }
            let free = match of { 0 => trunk, _ if held => 0.0, _ if broken => 1.0, i => (1.0 - armed) * (1.0 - self.reels.taken(i - 2)) * (1.0 - w.gait.held[i - 2]) };
            let was = w.joints[n].q;
            if free < 0.02 {
                w.joints[n] = Joint::at(q);
                continue;
            }
            let out = q.slerp(w.joints[n].to(q, &g, dt), free);
            if free < 0.98 {
                w.joints[n].q = out;
            }
            pose.rot[b.i()] = out;
            if broken {
                continue;
            }
            went += between(was, w.joints[n].q).length();
            // what is worn out shakes, and most at the far end
            let shake = ill * ill * match b { B::HandL | B::HandR => 5.5, B::FArmL | B::FArmR => 1.8, B::Spine | B::Chest => 0.7, _ => 0.4 };
            let k = (n as f32) * 1.9 + (p.seed % 61) as f32;
            if shake > 0.01 {
                pose.rot[b.i()] = out * rx(shake * trembles(t, 6.1, k)) * rz(shake * 0.8 * trembles(t, 6.7, k + 5.0));
            }
        }
        went
    }
    /// The neck: how the head is turned in the world, for whoever keeps it still there while the rest goes on. (A labour robot does not.)
    fn nodded(&self, pose: &mut Pose, w: &mut Works, dt: f32, d: &Drive, m: &Make, quick: bool) -> f32 {
        let (Some(p), false) = (m.parts[0], self.plan.way == Way::Head || d.view.is_some()) else { return 0.0 };
        let t = w.clock;
        let bones = [B::Neck, B::Head].map(|b| b.i());
        let chest = pose.rot[B::Pelvis.i()] * pose.rot[B::Spine.i()] * pose.rot[B::Chest.i()];
        let base = if m.class != Class::Labor && !is_special(d.stance) { Quat::from_rotation_y(d.yaw) * chest } else { Quat::IDENTITY };
        let goal = (base * pose.rot[bones[0]] * pose.rot[bones[1]]).normalize();
        let ill = p.ill();
        let g = MOTORS[p.class as usize][1].worn(ill, Self::steps(m));
        // (a head that lags: it hears of everything a moment after the rest)
        let g = Motor { hz: g.hz * (1.0 - 0.40 * ill), ..g };
        let free = if w.fresh || quick { 0.0 } else { 1.0 - 0.9 * self.arms_on() };
        let was = w.neck.q;
        let out = if free < 0.02 {
            w.neck = Joint::at(goal);
            goal
        } else {
            let q = goal.slerp(w.neck.to(goal, &g, dt), free);
            if free < 0.98 {
                w.neck.q = q;
            }
            q
        };
        let shake = 1.6 * ill * ill;
        let (most, _) = Self::neck_of(m);
        let q = clamp_rot(base.inverse() * out, (most.max(76.0) + 12.0).to_radians()) * rx(shake * trembles(t, 5.3, 3.0)) * ry(shake * trembles(t, 4.7, 8.0));
        let half = Quat::IDENTITY.slerp(q, 0.38);
        pose.rot[bones[0]] = half;
        pose.rot[bones[1]] = half.inverse() * q;
        between(was, w.neck.q).length()
    }
    /// One hand turns over, all by itself, and lies open. Nobody has told it to.
    fn haunted(&self, pose: &mut Pose, w: &Works, m: &Make) {
        if !m.ghost || w.power.iter().any(|p| *p <= 0.99) {
            return;
        }
        let (n, u) = ((w.clock / 23.0).floor() as i64, (w.clock / 23.0).fract() * 23.0);
        let from = 4.0 + 13.0 * hash01(m.seed(0), &[n, 3]);
        let on = ease((u - from) / 1.4) * (1.0 - ease((u - from - 2.8) / 0.5)) * (1.0 - self.act_w);
        let i = (hash01(m.seed(0), &[n, 4]) > 0.5) as usize;
        if on > 0.01 && m.works(i) && self.reels.taken(i) < 0.1 {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let [_, _, fa, _, fi, _] = B::arm(side);
            pose.rot[fa.i()] *= ry(-side * 95.0 * on);
            pose.rot[fi.i()] = pose.rot[fi.i()].slerp(Quat::IDENTITY, on);
        }
    }
    /// Whatever would be somewhere else from one picture to the next gets there by way of what is in between, over the ground and
    /// not through it. Gives back whether it is on such a way.
    fn passes(&self, pose: &mut Pose, w: &mut Works, dt: f32, d: &Drive) -> bool {
        let (k, way) = (self.shape.s, self.plan.way);
        let lay = std::mem::replace(&mut w.lay, way);
        let now = { let fr = Frames::solve(&self.rest, pose); [B::Pelvis, B::Chest, B::Head].map(|b| fr.pos(b)) };
        let far = now.iter().zip(std::mem::replace(&mut w.at, now)).map(|(a, b)| (*a - b).length()).fold(0.0, f32::max);
        // (a head by itself is rolled about by other people)
        if !w.fresh && d.view.is_none() && way != Way::Head && (lay != way || far > 4.6 * k * (dt * 60.0).max(1.0)) {
            // (from the back onto all fours is by way of sitting up: straight there would be as short with the head down)
            let hips = self.pose.rot[B::Pelvis.i()];
            let over = hips.angle_between(pose.rot[B::Pelvis.i()]) > 1.9;
            // (as it is seen, with whatever has been done to it since)
            (w.from, w.nod, w.up) = (Some((Box::new(self.pose.clone()), 0.0, over.then_some(hips))), Vec3::ZERO, 0.0);
        }
        if let Some((was, t, over)) = &mut w.from {
            let left = 1.0 - ease(*t);
            *t += dt / if over.is_some() { 0.60 } else { 0.34 };
            let e = 1.0 - ease(*t);
            // (each time a little of what is still missing: so it does not matter if there is another way that is as short)
            let some = 1.0 - e / left.max(1e-4);
            for (q, r) in was.rot.iter_mut().zip(&pose.rot) {
                *q = q.slerp(*r, some);
            }
            if let Some(hips) = over {
                was.rot[B::Pelvis.i()] = if e > 0.5 { Quat::IDENTITY.slerp(*hips, e * 2.0 - 1.0) } else { pose.rot[B::Pelvis.i()].slerp(Quat::IDENTITY, e * 2.0) };
            }
            was.shift = was.shift.lerp(pose.shift, some);
            *pose = (**was).clone();
        }
        let sp = self.special.x;
        let between = w.from.is_some() || sp > 0.005 && (sp < 0.995 || !is_special(d.stance));
        w.from = w.from.take().filter(|q| q.1 < 1.0);
        let lies = |s: Stance| matches!(s, Stance::Lie | Stance::Side | Stance::Down | Stance::Haul | Stance::Trot);
        let low = lies(d.stance) || sp > 0.3 && lies(self.last_special);
        w.nod = if low {
            // (nobody puts a pillow under them; what they lie on when they are laid down gives a little)
            let soft = matches!(d.stance, Stance::Lie | Stance::Side) as i32 as f32;
            self.rests(pose, self.floor_at(Vec3::ZERO, d) + (0.2 - 1.4 * soft) * k, 1.0, w.nod)
        } else {
            Vec3::ZERO
        };
        w.fitted = if std::mem::replace(&mut w.there, self.plan.there) != self.plan.there { 0.3 } else { w.fitted - dt };
        w.up = if (between || low) && d.view.is_none() && !matches!(d.stance, Stance::Hang | Stance::Swim | Stance::Climb | Stance::Fall) {
            let ground = ((d.ground)(d.pos.x, d.pos.z, d.pos.y + 0.5).0 - d.pos.y).clamp(-0.5, 0.5) * 32.0;
            let fr = Frames::solve(&self.rest, pose);
            let sunk = |head: bool| (ground - 0.2 * k - self.lowest_of(&fr, head).1).max(0.0);
            // (what has only just been fitted may be anywhere, and comes up out of it)
            let (body, slow) = (sunk(false), w.up + 2.6 * k * dt * 60.0);
            if w.fitted > 0.0 { body.min(slow) } else { body }.max(sunk(true).min(slow))
        } else {
            0.0
        };
        pose.shift.y += w.up;
        between
    }
    /// A wrist that goes all the way round, and on.
    fn twirls(&self, pose: &mut Pose, w: &mut Works, dt: f32, m: &Make) {
        for (i, at) in w.twirl.iter_mut().enumerate() {
            let turns = self.act == Act::WristRound && i == self.kicks() && m.works(i) && self.act_t < 1.6;
            // (broken off, it goes back, or on, whichever is nearer)
            let goal = if turns { TAU * ease((self.act_t - 0.55) / 1.0) } else if *at > PI { TAU } else { 0.0 };
            *at += (goal - *at).clamp(-11.0 * dt, 11.0 * dt);
            if !turns && *at > TAU - 1e-3 {
                *at = 0.0;
            }
            if *at > 0.0 {
                let side = i as f32 * 2.0 - 1.0;
                pose.rot[B::arm(side)[3].i()] *= Quat::from_rotation_y(side * *at);
            }
        }
    }

    /// How fast the joints of whoever was put together are going, all told, in degrees a second: for whoever wants to hear
    /// them. Nought for everybody else.
    pub fn whine(&self) -> f32 {
        self.works.as_ref().map_or(0.0, |w| w.whine)
    }
    /// What the leg weighs that has just come down (`footfall`), kilos: for whoever has the ground shake, or raises the dust on it.
    /// Nought for everybody else.
    pub fn stamp(&self) -> f32 {
        match (&self.works, self.footfall) { (Some(w), Some((i, _))) if self.way().walks() => w.feet[i.min(1)], _ => 0.0 }
    }
    /// How far there is any current in it: 1 on, 0 dark. (1 for whoever was born.)
    pub fn power(&self) -> f32 {
        self.works.as_ref().map_or(1.0, |w| w.awake())
    }
    /// And how brightly it burns in the eyes: asleep it goes up and down, slowly, each of them at a pace of its own, and one sees across a dark room that there is somebody.
    pub(super) fn glows(&self) -> f32 {
        let Some(w) = self.works.as_ref().filter(|w| w.heavy > 0.0) else { return self.power() };
        let pace = w.who.map_or(1.0, |(c, m)| habit::habit(c, m).pace[2]).clamp(0.6, 1.6);
        w.awake() * (1.0 - w.heavy * (0.42 + 0.30 * (w.clock * TAU * pace / 4.4).sin()))
    }

    /// What becomes of the lids when the current goes and when it comes back; and of blinking, which each class does its own
    /// way. Gives back how far open the eyes are, against how open they would be.
    pub(super) fn lids(&self) -> f32 {
        let Some(w) = &self.works else { return 1.0 };
        let p = w.power[Fuse::Eyes as usize];
        if p >= 1.0 && w.woke > w.round + 0.2 || w.dark > 0.0 && p >= 1.0 {
            // (a shutter before a lamp stays open by a crack)
            let crack = if w.who.is_some_and(|q| matches!(q.0, Class::Fembot | Class::Nandroid)) { 0.0 } else { 0.22 };
            return 1.0 - w.heavy * (1.0 - crack);
        }
        if w.dark > 0.0 {
            return ease(p);
        }
        // a flicker long before there is anybody there to see with them; and then three blinks to be sure
        let b = if w.round > 0.0 { (w.woke / w.round).min(1.2) } else { 1.2 };
        let there = |at: f32, long: f32| { let u = (b - at) / long; if (0.0..1.0).contains(&u) { (PI * u).sin() } else { 0.0 } };
        let early = 0.55 * there(0.08, 0.05) + 0.35 * there(0.30, 0.04) + 0.6 * there(0.52, 0.06);
        let blinks = [0.90, 0.97, 1.08].iter().map(|a| there(*a, 0.05)).fold(0.0, f32::max);
        early.max(ease(p)) * (1.0 - blinks)
    }
    /// Seconds to the next blink, how long one takes, and whether another comes straight after.
    pub(super) fn blinks(m: &Make, dice: f32, pair: bool) -> (f32, f32) {
        let [every, long, together] = bearing(m).blink;
        // (to the second, for whoever was made to the second)
        let next = if m.class == Class::Basic { every } else { every * (0.6 + 0.8 * dice) };
        (if together > 1.5 && pair { 0.20 } else { next }, long)
    }
}

/// Which way a body is pulled by what hangs on it: texels to their right that all of it together lies off the middle.
fn load(m: &Make, s: &Shape) -> f32 {
    let kilos = |i: usize| m.parts[i].map_or(0.0, |p| p.kilos);
    let (l, r) = (kilos(2), kilos(3));
    // (two of a pair, or none at all, pull no way)
    let all = kilos(0) + kilos(1) + l + r;
    if (l - r).abs() < 0.04 * all.max(1.0) {
        return 0.0;
    }
    ((r * s.arm_at(1.0).x - l * s.arm_at(-1.0).x) / all.max(1.0)).clamp(-9.0, 9.0)
}

#[cfg(test)]
mod tests {
    use super::super::gait::tests::{drive, hands, one, sorts, whole, FLAT};
    use super::*;
    use crate::body::shape::Condition;
    use crate::genome::{Genome, Pheno, Population, HUMAN};

    fn a(class: Class, seed: u64) -> Droid {
        Droid::new(class, 0, &mut Rng::new(seed))
    }
    fn stand(an: &mut Animator, m: &Make, secs: f32, f: &mut dyn FnMut(&mut Drive, f32), see: &mut dyn FnMut(&Animator, f32)) {
        let mut d = drive(&FLAT, m, Stance::Stand);
        for n in 0..(secs * 60.0) as i32 {
            let t = n as f32 / 60.0;
            f(&mut d, t);
            d.pos += d.vel / 60.0;
            an.update(1.0 / 60.0, &d);
            see(an, t);
        }
    }

    /// Whoever was born moves exactly as they did before there were androids. (Where joints are at certain moments of certain
    /// things, as written down on the day the first android was put together, in 64ths of a texel; the women's, every other one of
    /// them, once more when they were given longer legs, for that puts a knee somewhere else; and all of them when they came to be built
    /// in blocks, bend at the hips, and rest on the ground with what they really have there. Whoever means to
    /// change how people move has a new list printed by it.)
    #[test]
    fn nobody_born_is_any_different() {
        let mut got = vec![];
        for (n, (stance, act, speed, feel)) in [(Stance::Stand, Act::None, 1.3f32, "joy"), (Stance::Stand, Act::Gesture, 0.0, "anger"), (Stance::Crouch, Act::PickUp, 0.7, "fear"), (Stance::Sit, Act::Drink, 0.0, "love"), (Stance::Crawl, Act::None, 0.5, "pain"), (Stance::Stand, Act::Kick, 0.0, "pride"), (Stance::Stand, Act::None, 4.0, "sadness")].into_iter().enumerate() {
            let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), n % 2 == 0, &mut Rng::new(3 + n as u64)));
            let mut an = Animator::new(Shape::new(&p, &Condition::natural(&p, 27.0)), Style::of(n % 2 == 0, 0.6, 0.3, 0.6), true, n as u64);
            let m = Make::of(&a(Class::Basic, 1), &Cast::plain());
            let mut d = Drive { make: None, ..drive(&FLAT, &m, stance) };
            (d.act, d.vel, d.tgt) = (act, Vec3::new(0.0, 0.0, -speed), Some(Vec3::new(0.1, 1.0, -0.5)));
            d.mood.add(feel, 0.7);
            for f in 0..150 {
                d.pos += d.vel / 60.0;
                d.reel = (f > 90 && n % 3 == 1).then(|| reel::Reel { part: crate::life::med::Part::ForeArmL, how: bloom_arms::Harm::Shock, force: 0.7, t: (f - 90) as f32 / 60.0, dir: Vec3::Z, n: 1, at: [0.1, 0.5] });
                an.update(1.0 / 60.0, &d);
            }
            assert!(an.works.is_none());
            for b in [B::Pelvis, B::Head, B::HandL, B::HandR, B::ToeL, B::ToeR, B::Tail4] {
                got.extend(an.frames.pos(b).to_array().map(|v| (v * 64.0).round() as i32));
            }
        }
        let far: Vec<(usize, i32, i32)> = got.iter().zip(&PEOPLE).enumerate().filter(|(_, (a, b))| (**a - **b).abs() > 2).map(|(i, (a, b))| (i, *a, *b)).collect();
        assert!(got.len() == PEOPLE.len() && far.is_empty(), "somebody who was born moves otherwise than they did: {far:?}\n{got:?}");
    }
    const PEOPLE: [i32; 147] = [
        -9, 1475, 14, -3, 2517, 46, -743, 1551, 101, 678, 1607, -368, -252, 83, -758, 252, 106, 680, -73, 1965, 509,
        29, 1489, 12, -11, 2358, -90, -356, 1686, -350, 490, 1819, -214, -161, 39, -201, 136, 39, -129, 285, 2049, 404,
        4, 813, 54, -23, 1555, -660, -638, 911, -146, 639, 1046, -42, -184, 100, 231, 184, 81, -524, -61, 1054, -185,
        -4, 1143, 75, -13, 2040, 153, -583, 1141, 22, 209, 1724, -447, -162, 197, -804, 162, 197, -837, -100, 1510, 542,
        -12, 603, 330, -139, 747, -677, -670, 192, -564, 342, 164, -376, -183, 430, 2114, 186, 173, 2014, 133, 237, -266,
        -68, 1670, 13, -89, 2563, 62, -710, 1708, -147, 513, 1688, -131, -172, 40, -205, 147, 40, -133, -91, 1998, 458,
        3, 1748, 13, 7, 2750, -217, -434, 1884, -210, 606, 2115, -217, -133, 171, -619, 234, 576, 327, -416, 2336, 151,
    ];

    /// The current goes: each class in its own order, down to where it stays; and nobody ends up in the floor.
    #[test]
    fn they_go_dark() {
        let mut ends = vec![];
        for class in Class::ALL {
            let d = a(class, 5);
            let (mut an, mut m) = one(&d, &Cast::plain(), 4);
            stand(&mut an, &m, 1.0, &mut |_, _| {}, &mut |_, _| {});
            let (high, eye) = (an.frames.pos(B::Pelvis).y, an.frames.pos(B::Head).y);
            m.on = false;
            let mut gone = [9.0f32; 5];
            stand(&mut an, &m, 6.0, &mut |d, _| d.act = Act::Wave, &mut |an, t| {
                for (g, p) in gone.iter_mut().zip(an.works.as_ref().unwrap().power) {
                    if p < 0.5 { *g = g.min(t) }
                }
                assert!(whole(an) && hands(an) > -1.4, "{class:?} at {t:.2}: hands {}", hands(an));
                if class != Class::Misc { assert!(an.lowest(&an.frames) > -1.6, "{class:?} at {t:.2}: {}", an.lowest(&an.frames)) }
            });
            assert!(an.power() == 0.0 && an.face.lid == [0.0; 2] && an.act_w < 0.02, "{class:?}: {:?}", an.face.lid);
            assert!(an.frames.pos(B::Head).y < eye - 1.0, "{class:?}: its head is as high as it was");
            // (and there it stays)
            let was = an.frames.clone();
            stand(&mut an, &m, 2.0, &mut |_, _| {}, &mut |_, _| {});
            // (a hand may slip a little where it has come to lie, and nothing else)
            let hand = |b: usize| [B::FArmL, B::FArmR].iter().any(|r| crate::body::build::descends(B::from_index(b), *r));
            for (b, x) in (0..B::Tail1.i()).map(|b| (b, (Vec3::from(was.0[b].translation) - Vec3::from(an.frames.0[b].translation)).length())) {
                assert!(x < if hand(b) { 2.2 } else { 0.6 }, "{class:?} is dark, and moves: {:?} {x}", B::from_index(b));
            }
            let kneels = an.frames.pos(B::Pelvis).y < high * 0.55;
            assert_eq!(kneels, matches!(class, Class::Fembot | Class::Nandroid), "{class:?}: {} of {high}", an.frames.pos(B::Pelvis).y);
            let mut order: Vec<usize> = (0..5).collect();
            order.sort_by(|x, y| gone[*x].total_cmp(&gone[*y]));
            ends.push(order);
        }
        for i in 0..5 {
            for j in 0..i {
                assert!(ends[i] != ends[j], "{:?} and {:?} go out alike", Class::ALL[i], Class::ALL[j]);
            }
        }
    }

    /// Whatever there is left of them, and whatever they were doing: dark, they are on the ground and not in it.
    #[test]
    fn nobody_sinks_into_the_floor() {
        let mut bad = vec![];
        for (n, (what, mut an, mut m)) in sorts().into_iter().enumerate() {
            let stance = [Stance::Stand, Stance::Sit, Stance::Stand, Stance::Floor][n % 4];
            let go = if stance == Stance::Stand && n % 3 == 0 && m.go != Go::Not { 0.3 } else { 0.0 };
            let run = |an: &mut Animator, m: &Make, secs: f32, bad: &mut Vec<String>| {
                let mut d = drive(&FLAT, m, stance);
                for f in 0..(secs * 30.0) as i32 {
                    d.vel = Vec3::new(0.0, 0.0, if m.on && f < 20 { -go } else { 0.0 });
                    d.pos += d.vel / 30.0;
                    an.update(1.0 / 30.0, &d);
                    let ((b, low), hand) = (an.lowest_of(&an.frames, true), hands(an));
                    if !whole(an) || low < -1.6 || hand < -1.4 {
                        bad.push(format!("{what}, {stance:?}, {:.1} s after it went dark: {b:?} {low:.1}, hands {hand:.1}", f as f32 / 30.0));
                    }
                }
            };
            run(&mut an, &m, 1.0, &mut bad);
            m.on = false;
            run(&mut an, &m, 4.5, &mut bad);
        }
        let some: Vec<String> = bad.iter().step_by((bad.len() / 40).max(1)).cloned().collect();
        assert!(bad.is_empty(), "{} times, in texels:\n  {}", bad.len(), some.join("\n  "));
    }

    /// And come round again from the feet up, blinking, to stand as they stood; whatever they are, and however little of it.
    #[test]
    fn they_come_round_again() {
        for (what, mut an, mut m) in sorts() {
            stand(&mut an, &m, 4.0, &mut |_, _| {}, &mut |_, _| {});
            let was = [B::Pelvis, B::Head].map(|b| an.frames.pos(b));
            m.on = false;
            stand(&mut an, &m, 6.0, &mut |_, _| {}, &mut |an, _| assert!(whole(an), "{what}"));
            m.on = true;
            let mut back = [9.0f32; 5];
            let mut blinks = 0;
            let mut shut = true;
            for n in 0..(60 * 7) {
                let t = n as f32 / 60.0;
                let now = Make { boot: (3.0 - t).max(0.0), ..m };
                an.update(1.0 / 60.0, &drive(&FLAT, &now, Stance::Stand));
                for (g, p) in back.iter_mut().zip(an.works.as_ref().unwrap().power) {
                    if p > 0.5 { *g = g.min(t) }
                }
                let s = an.face.lid[0] < 0.2;
                blinks += (s && !shut) as i32;
                shut = s;
                assert!(whole(&an), "{what}");
            }
            assert!(back.windows(2).all(|w| w[0] < w[1]) && back[4] < 3.1, "{what}: from the feet up: {back:?}");
            assert!(blinks >= 3, "{what}: {blinks} blinks");
            assert!(an.power() == 1.0, "{what}");
            for (b, p) in [B::Pelvis, B::Head].into_iter().zip(was) {
                // (some of them let their weight go over onto one leg, and then onto the other)
                let far = (an.frames.pos(b) - p) / an.shape.s;
                assert!(far.y.abs() < 1.4 && far.length() < 8.0, "{what}: {b:?} is {far:.1} texels from where it was");
            }
        }
    }

    /// Whoever comes into sight dark is dark already, and does not sink to the ground for the look of it.
    #[test]
    fn dark_when_first_seen() {
        for (what, mut an, mut m) in sorts() {
            m.on = false;
            let d = drive(&FLAT, &m, Stance::Stand);
            an.update(1.0 / 60.0, &d);
            let was = an.frames.pos(B::Pelvis).y;
            for _ in 0..90 {
                an.update(1.0 / 60.0, &d);
            }
            assert!((an.frames.pos(B::Pelvis).y - was).abs() < 1.6 * an.shape.s, "{what}: from {was:.1} to {:.1}", an.frames.pos(B::Pelvis).y);
            assert_eq!(an.face.lid, [0.0; 2], "{what}");
        }
    }

    /// What is worn out shows where it is worn out, and nowhere else.
    #[test]
    fn a_bad_part_is_bad_by_itself() {
        // how much a hand goes to and fro while there is nothing going on
        let shakes = |grade: u8, i: usize| {
            let mut d = a(Class::Basic, 9);
            d.limbs[0].as_mut().unwrap().grade = grade;
            let (mut an, m) = one(&d, &Cast::plain(), 2);
            let (mut way, mut last) = (0.0f32, None::<Vec3>);
            stand(&mut an, &m, 8.0, &mut |_, _| {}, &mut |an, t| {
                let p = an.frames.pos(B::arm(i as f32 * 2.0 - 1.0)[4]);
                if let Some(q) = last.filter(|_| t > 2.0) { way += (p - q).length() }
                last = Some(p);
            });
            way
        };
        let (sound, bad, other) = (shakes(5, 0), shakes(1, 0), shakes(1, 1));
        assert!(bad > 12.0 && bad > 4.0 * sound.max(1.0), "a bad hand shakes: {bad:.1}, a good one {sound:.1}");
        assert!(other < 0.35 * bad, "and the other does not: {other:.1}");
        // and how long each foot is on the ground
        let stands = |leg: Option<usize>| {
            let mut d = a(Class::Basic, 9);
            if let Some(l) = leg { d.limbs[2 + l].as_mut().unwrap().grade = 1; }
            let (mut an, m) = one(&d, &Cast::plain(), 2);
            let mut down = [0.0f32; 2];
            stand(&mut an, &m, 14.0, &mut |d, _| d.vel = Vec3::new(0.0, 0.0, -0.9), &mut |an, t| if t > 2.0 { for i in 0..2 { down[i] += !an.feet[i].swing as i32 as f32 } });
            down[0] / down[1]
        };
        let (l, none, r) = (stands(Some(0)), stands(None), stands(Some(1)));
        assert!((none - 1.0).abs() < 0.05 && l < 0.90 && r > 1.10, "off the bad one as soon as may be: {l:.2} {none:.2} {r:.2}");
    }

    /// A head that is held is between the hands that hold it, and it and they can look at one another. People hold heads too.
    #[test]
    fn a_head_in_both_hands() {
        for (what, mut an, m) in sorts().into_iter().step_by(3) {
            if !m.works(0) || !m.works(1) || !matches!(m.go, Go::Walk | Go::Roll) {
                continue;
            }
            stand(&mut an, &m, 2.2, &mut |d, t| d.act = if t > 0.4 { Act::Behold } else { Act::None }, &mut |_, _| {});
            let c = an.cradle(14.0);
            let mid = c.transform_point3(Vec3::Y * 7.0);
            let wide = (Vec3::from(an.grip(true).translation) - Vec3::from(an.grip(false).translation)).length();
            assert!((10.0..19.0 * an.shape.s.max(1.0)).contains(&wide), "{what}: the hands are {wide:.1} texels apart");
            let sees = c.transform_vector3(Vec3::NEG_Z).normalize().dot((an.eye_pos() - mid).normalize());
            let seen = (an.frames.rot(B::Head) * Vec3::NEG_Z).dot((mid - an.eye_pos()).normalize());
            assert!(sees > 0.85 && seen > 0.60 && mid.y > an.shape.waist, "{what}: {sees:.2} {seen:.2}");
        }
    }

    /// With one arm there is, it does what is written for the other.
    #[test]
    fn the_hand_that_is_there_does_it() {
        for (gone, i) in [(Seat::ArmR, 0usize), (Seat::ArmL, 1)] {
            let mut d = a(Class::Fembot, 3);
            d.take(gone);
            let (mut an, m) = one(&d, &Cast::plain(), 2);
            let mut high = 0.0f32;
            stand(&mut an, &m, 3.0, &mut |d, t| d.act = if t > 1.0 { Act::SeeHand } else { Act::None }, &mut |an, _| high = high.max(an.grip(i == 1).translation.y));
            assert!(high > an.shape.shoulder * 0.86, "the {} is not there, and the other hand goes no higher than {high:.1}", gone.name());
            // (written for the right, about the left: the other way round, when asked)
            let whole = Make { left: true, ..Make::of(&a(Class::Fembot, 3), &Cast::plain()) };
            let (mut an, _) = one(&a(Class::Fembot, 3), &Cast::plain(), 2);
            stand(&mut an, &whole, 2.0, &mut |d, t| d.act = if t > 0.5 { Act::SeeHand } else { Act::None }, &mut |_, _| {});
            assert!(an.grip(false).translation.y > an.grip(true).translation.y + 6.0);
        }
    }

    /// A large arm on a small body pulls it over, and it stands so as not to go.
    #[test]
    fn leaning_away_from_the_load() {
        let mut d = a(Class::Nandroid, 3);
        let mut big = a(Class::Labor, 4);
        d.take(Seat::ArmR);
        d.fit(big.take(Seat::ArmR).unwrap(), Seat::ArmR).unwrap();
        let (mut an, m) = one(&d, &Cast::plain(), 2);
        stand(&mut an, &m, 2.5, &mut |_, _| {}, &mut |_, _| {});
        let (hips, neck) = (an.frames.pos(B::Pelvis).x, an.frames.pos(B::Neck).x);
        assert!(load(&m, &an.shape) > 0.5 && neck < -0.8 && hips < 0.0, "{:.2}: hips at {hips:.1}, neck at {neck:.1}; {:?}", load(&m, &an.shape), m.parts.map(|p| p.map(|p| p.kilos)));
        assert!(hands(&an) > -0.6);
    }

    /// Each class has its own way of doing the same thing.
    #[test]
    fn they_do_not_move_alike() {
        let of = |class: Class| {
            let (mut an, m) = one(&a(class, 3), &Cast::plain(), 2);
            let mut v: Vec<[f32; 5]> = vec![];
            stand(&mut an, &m, 9.0, &mut |d, _| d.vel = Vec3::new(0.0, 0.0, -1.1), &mut |an, t| if t > 3.0 {
                let s = an.shape.s;
                v.push([an.frames.pos(B::Pelvis).x / s, an.frames.pos(B::Pelvis).y / s, (an.frames.pos(B::HandL).z - an.frames.pos(B::HandR).z) / s, an.frames.pos(B::HandL).y / s - an.frames.pos(B::Pelvis).y / s, (an.frames.rot(B::Chest) * Vec3::X).z * 20.0]);
            });
            let n = v.len() as f32;
            let mean = [0, 1, 2, 3, 4].map(|i| v.iter().map(|q| q[i]).sum::<f32>() / n);
            let sd = [0, 1, 2, 3, 4].map(|i| (v.iter().map(|q| (q[i] - mean[i]).powi(2)).sum::<f32>() / n).sqrt());
            [sd[0], sd[1], sd[2], mean[3], sd[4]]
        };
        let all = Class::ALL.map(of);
        let [basic, fem, nan, labor, _] = all;
        assert!(fem[0] > 1.6 * nan[0] && basic[0] < 0.25, "hips: {all:.2?}");
        assert!(nan[2] < 0.5 * fem[2], "hers are folded: {all:.2?}");
        assert!(labor[4] > basic[4], "and the whole of a labour robot turns: {all:.2?}");
        for i in 0..4 {
            for j in 0..i {
                let far = (0..5).map(|k| (all[i][k] - all[j][k]).powi(2)).sum::<f32>().sqrt();
                assert!(far > 0.5, "{:?} and {:?}: {all:.2?}", Class::ALL[i], Class::ALL[j]);
            }
        }
    }

    /// At work each has a way of getting from one stroke to the next, and no two strokes are quite alike; but the stroke falls when the clock says so, for it is heard then, and so does the first of the next.
    /// The first of each class goes by the clock alone.
    #[test]
    fn they_strike_together_and_each_in_its_own_way() {
        for act in [Act::Hammer, Act::Scrub, Act::Sweep, Act::Write] {
            let c = act.clip().expect("one works at that");
            let mut ways = vec![];
            for (class, model) in Class::ALL.into_iter().flat_map(|c| [0, 1, 3].map(|m| (c, m))) {
                let (mut an, m) = one(&Droid::new(class, model, &mut Rng::new(5)), &Cast::plain(), 4);
                let (mut was, mut lap, mut off, mut path) = (0.0f32, 0.0f32, 0.0f32, vec![]);
                stand(&mut an, &m, 6.0, &mut |d, _| d.act = act, &mut |an, t| {
                    let (now, felt) = (an.act_t, an.felt());
                    assert!((0.0..=c.len).contains(&felt), "{class:?} {model} {act:?}: {felt}");
                    // (it goes on, and never back, until it begins anew)
                    if now > lap { assert!(felt >= was - 1e-4, "{class:?} {model} {act:?} goes back at {now}: {was} {felt}"); }
                    if c.beat > 0.0 && an.beat { assert!((felt - c.beat).abs() < 0.06, "{class:?} {model} {act:?} strikes at {felt} and not at {}", c.beat); }
                    (was, lap, off) = (felt, now, off.max((felt - now).abs()));
                    if t > 3.0 { path.push(felt - now); }
                });
                assert_eq!(off == 0.0, model == 0, "{class:?} {model} {act:?} is {off} s from the clock");
                if model != 0 && class != Class::Misc { ways.push((class, model, path)); }
            }
            for (i, a) in ways.iter().enumerate() {
                for b in &ways[..i] {
                    let far = a.2.iter().zip(&b.2).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max);
                    assert!(far > if a.0 == b.0 { 0.0005 } else { 0.004 }, "{act:?}: {:?} {} and {:?} {} go through it alike, {far}", a.0, a.1, b.0, b.1);
                }
            }
        }
    }

    /// On the mains they sleep on their feet: their head goes to where it would lie if there were nothing in them, their lids come down after it, and what burns behind them goes up and down. Whoever is
    /// spoken to is there again within a second or so; and the first of each class sleeps with open eyes, as it always has.
    #[test]
    fn asleep_on_their_feet() {
        for (class, model) in Class::ALL.into_iter().flat_map(|c| [0, 2, 4].map(|m| (c, m))) {
            let (mut an, m) = one(&Droid::new(class, model, &mut Rng::new(7)), &Cast::plain(), 4);
            stand(&mut an, &m, 1.0, &mut |_, _| {}, &mut |_, _| {});
            let (mut shut, mut n, mut low, mut high) = (0, 0, 1.0f32, 0.0f32);
            stand(&mut an, &m, 14.0, &mut |d, _| d.act = Act::Charge, &mut |an, t| {
                if t < 4.0 { return; }
                (n, shut) = (n + 1, shut + (an.face.lid[0] < 0.42) as usize);
                (low, high) = (low.min(an.face.power), high.max(an.face.power));
            });
            if model == 0 {
                assert!(low > 0.99, "{class:?} {model}: {low}");
                continue;
            }
            assert!(shut * 10 > n * 7, "{class:?} {model}: its eyes are shut {shut} of {n} pictures");
            assert!((0.2..0.7).contains(&low) && high > low + 0.25, "{class:?} {model}: {low} .. {high}");
            stand(&mut an, &m, 2.5, &mut |d, _| d.talk = 0.6, &mut |_, _| {});
            assert!(an.face.power > 0.99, "{class:?} {model}: spoken to, and {}", an.face.power);
        }
    }

    /// There is something for each of them to do while there is nothing to do, and nothing that takes a hand they have not got.
    #[test]
    fn nobody_is_quite_idle() {
        for (what, _, m) in sorts() {
            let v = m.idles();
            assert!(v.len() > 1 && v[0].0 == Act::None && v.iter().all(|(_, w, s)| *w > 0.0 && *s > 1.0), "{what}");
            if !m.works(0) && !m.works(1) {
                assert!(v.iter().all(|(a, ..)| a.clip().is_none_or(|c| c.right.is_empty())), "{what}");
            }
        }
    }
}
