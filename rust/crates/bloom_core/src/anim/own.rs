//! What only one of them does.
//!
//! Every model that a works has ever sold has one gesture that is nobody else's (`habit`). A clerk goes over its sum, a crane weighs what hangs to the
//! left of it against what hangs to the right, and somebody who has milked all her life goes on milking, whoever has hold of her wrists. It says who that
//! was before they hung there; and in a shop three of one class are three different ones by it.
//!
//! It is told, and not drawn. A few lines say what is done one after another ([`Own`]), as one would tell it to somebody, and it is told anew every time, with dice
//! that come out of the number on the part and of how many times it has been done before: how many coins are counted, at which name she sticks, which hand it is. So nobody
//! does it quite the same way twice, and whoever looks at the same moment twice sees the same to the last bit. What has been told is a [`Gesture`]: so many moves of so many
//! joints, and where each of them has got to at a moment is a [`Now`].
//!
//! It says what is wanted. How a joint gets there is a matter of the works it came out of, as everywhere (`servo`, and [`Goes`] for whatever has no motor of its own there): one at
//! one speed and with a dead stop, one too far and back again, one late and with all its weight. And it asks what there is to do it with ([`Own::free`]): a hand that is
//! in a cuff has fingers and a wrist all the same.

use super::clip::{self, Hk, A, P};
use super::common;
use super::gait::Way;
use super::habit::{self, Fear};
use super::servo::{Fuse, Make, Works};
use super::*;
use crate::droid::{Class, Seat};
use crate::rng::hash;
use bloom_mill::body::Ask;
use bloom_mill::dice::Dice;
use glam::Affine3A;

/// Their left and their right.
pub const L: usize = 0;
pub const R: usize = 1;

/// Where they are while they do it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Place {
    /// on their own feet, or on whatever they go about on
    #[default]
    Stands,
    /// something has them by the hips, and they have nothing under them
    Hangs,
    /// on their back, on a belt
    Lies,
    /// on a shelf, a tray, a chair
    Sits,
    /// nothing but a head
    Head,
}
/// What they look at while they are about it.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Look {
    /// whatever they would have looked at anyhow
    #[default]
    Own,
    /// whoever stands there and looks on
    You,
    /// whoever hangs before them on the rail, and whoever comes after them
    Before,
    After,
    /// whatever is being done to somebody near by
    Work,
    Hand(usize),
    Chest,
    Feet,
    /// where it is warm
    Fire,
    /// so many degrees to their right, and so many up, from the way their hips look
    To(f32, f32),
}

/// What goes on about somebody, as far as whoever holds them, or whoever draws them, knows of it. All places in the world, metres.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct About {
    /// somebody stands there and looks at them: where their eyes are
    pub you: Option<Vec3>,
    /// in so many seconds something comes, a stop, a gate, a blow; and where from
    pub soon: Option<(f32, Vec3)>,
    /// the faces of whoever hangs before them and after them
    pub next: [Option<Vec3>; 2],
    /// where something is being done to somebody
    pub work: Option<Vec3>,
    /// where it is warm, and how warm it is there, 0 .. 1
    pub warm: Option<(Vec3, f32)>,
    /// somebody has just said something, or cried out: where
    pub voice: Option<Vec3>,
}

// ------------------------------------------------------------------------------------------ what can be moved

/// What can be moved, a number for each. Degrees, as clips have them (forward, right shoulder back, right side down), unless it says otherwise.
mod ch {
    pub const HIPS: usize = 0;
    pub const BACK: usize = 3;
    pub const HEAD: usize = 6;
    /// left up, right up, left ahead, right ahead
    pub const SHOULDER: usize = 9;
    /// for each hand: bent back or forward, to the side, about itself
    pub const WRIST: usize = 13;
    /// for each arm, and for each leg: out from the side, ahead, turned in, bent
    pub const ARM: usize = 19;
    pub const LEG: usize = 27;
    pub const TOES: usize = 35;
    /// for each foot of whoever stands on them: out, up and ahead, texels; and how far its toes point down, radians
    pub const FOOT: usize = 37;
    /// how far down they are in the knees, and ahead, texels; up on the toes
    pub const DROP: usize = 45;
    pub const AHEAD: usize = 46;
    pub const TIPTOE: usize = 47;
    /// how they throw their weight about, ahead and to their right, metres a second squared; how far they turn themselves round, frame and all; how hard they pull at what has their wrists, 0 .. 1
    pub const WEIGHT: usize = 48;
    pub const TURN: usize = 50;
    pub const PULL: usize = 51;
    /// (up to here everything goes back to nought by itself, and is thrown on top of whatever else there is; the rest is as it is said to be, for as long as it is said)
    pub const SAID: usize = 53;
    /// how far the fingers and the thumb of each hand are shut, 0 .. 1
    pub const FIST: usize = 53;
    pub const THUMB: usize = 55;
    /// lids 0 .. 1.2 and brows -1 .. 1, theirs left and right; the corners of the mouth; how far it is open, how wide; the lamp behind it; breath, 0 held .. 1 as always
    pub const LID: usize = 57;
    pub const BROW: usize = 59;
    pub const SMILE: usize = 61;
    pub const OPEN: usize = 62;
    pub const WIDE: usize = 63;
    pub const LAMP: usize = 64;
    pub const BREATH: usize = 65;
    pub const ALL: usize = 66;
}

/// How something of theirs gets from one place to another that has no motor of its own: by the class of whoever does it.
#[derive(Clone, Copy, Debug)]
struct Goes {
    /// in one speed and with a dead stop, 1; or softly at either end, 0
    square: f32,
    /// how far it draws back before it goes, as a share of the way
    back: f32,
    /// how hard it pulls, swings a second, and how soon they die down
    hz: f32,
    damp: f32,
    /// how long it takes over what is written down as a second
    long: f32,
}
/// In the order of `Class`.
const GOES: [Goes; 5] = [
    Goes { square: 1.0, back: 0.0, hz: 7.0, damp: 1.0, long: 1.0 },
    Goes { square: 0.0, back: 0.05, hz: 2.6, damp: 0.86, long: 1.12 },
    Goes { square: 0.15, back: 0.10, hz: 4.6, damp: 0.52, long: 0.88 },
    Goes { square: 0.0, back: 0.12, hz: 1.9, damp: 0.60, long: 1.25 },
    Goes { square: 0.5, back: 0.04, hz: 4.0, damp: 0.70, long: 0.95 },
];

/// One move: what, from when on, how long it takes, from where and to where.
#[derive(Clone, Copy, Debug)]
struct Move { c: u8, t: f32, long: f32, from: f32, to: f32 }

// ------------------------------------------------------------------------------------------ telling it

/// Somebody who tells what this one does. Every move begins now, and takes as long as it says; `wait` is what lets time go by.
pub struct Own<'a> {
    pub place: Place,
    /// which hands and which feet are theirs to do something with: left hand, right hand, left foot, right foot; and which of them there are at all
    pub free: [bool; 4],
    pub has: [bool; 4],
    pub about: &'a About,
    pub dice: Dice,
    /// how afraid they are, and how sad, as far as it shows
    pub fear: f32,
    pub sad: f32,
    /// which way it is this time, -1 to their left, 1 to their right, for what has a side
    pub way: f32,
    class: Class,
    quick: f32,
    t: f32,
    moves: Vec<Move>,
    /// where each has been sent last
    last: [f32; ch::ALL],
    used: u128,
    hands: [Vec<Hk>; 2],
    looks: Vec<(f32, Look)>,
}
impl<'a> Own<'a> {
    /// `quick`: how much faster than it is written down.
    pub fn new(class: Class, place: Place, free: [bool; 4], has: [bool; 4], about: &'a About, seed: u64, quick: f32) -> Own<'a> {
        Own { place, free, has, about, dice: Dice::new(seed), fear: 0.0, sad: 0.0, way: 1.0, class, quick: quick.clamp(0.2, 5.0) / GOES[class as usize].long, t: 0.0, moves: Vec::with_capacity(64), last: rests(), used: 0, hands: [vec![], vec![]], looks: vec![] }
    }

    // ---- what there is
    pub fn head(&self) -> bool {
        self.place == Place::Head
    }
    /// Is there a hand on that side that nobody has hold of?
    pub fn loose(&self, side: usize) -> bool {
        self.free[side]
    }
    pub fn stands(&self) -> bool {
        self.place == Place::Stands
    }
    /// Which hand it is this time: one that is free if there is one, and else one that is there.
    pub fn hand(&mut self) -> usize {
        let n = self.dice.below(2);
        if self.free[n] || !self.free[1 - n] && self.has[n] { n } else { 1 - n }
    }
    /// -1 on their left, 1 on their right.
    pub fn sign(side: usize) -> f32 {
        if side == L { -1.0 } else { 1.0 }
    }
    /// So many times, from `a` to `b`.
    pub fn many(&mut self, a: i32, b: i32) -> usize {
        self.dice.int(a, b).max(0) as usize
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.dice.chance(p)
    }
    /// About as much as that.
    pub fn about(&mut self, v: f32) -> f32 {
        v * self.dice.near(1.0, 0.22).clamp(0.7, 1.3)
    }

    // ---- time
    /// Nothing new for so many seconds.
    pub fn wait(&mut self, secs: f32) -> &mut Self {
        self.t += self.dice.near(1.0, 0.16).clamp(0.75, 1.3) * secs / self.quick;
        self
    }
    /// The same to the hundredth, for whoever keeps time.
    pub fn beat(&mut self, secs: f32) -> &mut Self {
        self.t += secs / self.quick;
        self
    }
    pub fn now(&self) -> f32 {
        self.t
    }

    // ---- moves
    fn go(&mut self, c: usize, to: f32, secs: f32) {
        let (g, was) = (GOES[self.class as usize], self.last[c]);
        // (no two times are quite alike)
        let to = if c < ch::SAID { to + (to - was) * self.dice.near(0.0, 0.10) } else { to };
        let mut long = (secs / self.quick).max(0.02);
        let mut t = self.t;
        // (whoever is heavy draws back first; and so do they for whom everything goes too far)
        if c < ch::SHOULDER && (to - was).abs() > 9.0 && g.back > 0.0 && long > 0.15 {
            let back = long * 0.28;
            self.moves.push(Move { c: c as u8, t, long: back, from: was, to: was - (to - was) * g.back });
            (t, long) = (t + back, long * 0.86);
        }
        self.moves.push(Move { c: c as u8, t, long, from: was, to });
        self.last[c] = to;
        self.used |= 1 << c;
    }
    fn go3(&mut self, c: usize, to: [f32; 3], secs: f32) -> &mut Self {
        for n in 0..3 { if to[n] != self.last[c + n] || self.used & 1 << (c + n) != 0 { self.go(c + n, to[n], secs); } }
        self
    }
    pub fn hips(&mut self, to: [f32; 3], secs: f32) -> &mut Self {
        self.go3(ch::HIPS, to, secs)
    }
    pub fn back(&mut self, to: [f32; 3], secs: f32) -> &mut Self {
        self.go3(ch::BACK, to, secs)
    }
    /// Forward, round to their right, down on their right.
    pub fn face(&mut self, to: [f32; 3], secs: f32) -> &mut Self {
        self.go3(ch::HEAD, to, secs)
    }
    /// Only one of the three.
    pub fn nods(&mut self, to: f32, secs: f32) -> &mut Self {
        self.go(ch::HEAD, to, secs);
        self
    }
    pub fn turns(&mut self, to: f32, secs: f32) -> &mut Self {
        self.go(ch::HEAD + 1, to, secs);
        self
    }
    pub fn tilts(&mut self, to: f32, secs: f32) -> &mut Self {
        self.go(ch::HEAD + 2, to, secs);
        self
    }
    /// Down and up again, and time goes by.
    pub fn nod(&mut self, deg: f32, secs: f32) -> &mut Self {
        let was = self.last[ch::HEAD];
        self.nods(was + deg, secs * 0.42).beat(secs * 0.42).nods(was, secs * 0.5).beat(secs * 0.58)
    }
    /// So many times to and fro.
    pub fn shake(&mut self, deg: f32, n: usize, secs: f32) -> &mut Self {
        let was = self.last[ch::HEAD + 1];
        for i in 0..n { self.turns(was + if i % 2 == 0 { deg } else { -deg } * (1.0 - 0.12 * i as f32).max(0.3), secs).beat(secs); }
        self.turns(was, secs)
    }
    /// A shoulder up, and ahead: degrees.
    pub fn shoulder(&mut self, side: usize, up: f32, ahead: f32, secs: f32) -> &mut Self {
        self.go(ch::SHOULDER + side, up, secs);
        self.go(ch::SHOULDER + 2 + side, ahead, secs);
        self
    }
    pub fn shrugs(&mut self, up: f32, secs: f32) -> &mut Self {
        for i in [L, R] { self.go(ch::SHOULDER + i, up, secs); }
        self
    }
    /// The fingers, and the thumb with them: 0 open .. 1 a fist.
    pub fn fist(&mut self, side: usize, shut: f32, secs: f32) -> &mut Self {
        self.go(ch::FIST + side, shut, secs);
        self.go(ch::THUMB + side, shut, secs);
        self
    }
    pub fn fists(&mut self, shut: f32, secs: f32) -> &mut Self {
        self.fist(L, shut, secs).fist(R, shut, secs)
    }
    pub fn fingers(&mut self, side: usize, shut: f32, secs: f32) -> &mut Self {
        self.go(ch::FIST + side, shut, secs);
        self
    }
    pub fn thumb(&mut self, side: usize, shut: f32, secs: f32) -> &mut Self {
        self.go(ch::THUMB + side, shut, secs);
        self
    }
    /// The fingers down on something and up again, and time goes by.
    pub fn taps(&mut self, side: usize, secs: f32) -> &mut Self {
        let was = self.last[ch::FIST + side];
        self.fingers(side, (was + 0.42).min(1.0), secs * 0.4).beat(secs * 0.45).fingers(side, was, secs * 0.4).beat(secs * 0.55)
    }
    /// A hand: bent back (below nought to the palm), to the side of the thumb, and turned about itself, the palm away from them (below nought: to their own face). Degrees.
    pub fn wrist(&mut self, side: usize, to: [f32; 3], secs: f32) -> &mut Self {
        self.go3(ch::WRIST + side * 3, to, secs)
    }
    pub fn wrists(&mut self, to: [f32; 3], secs: f32) -> &mut Self {
        self.wrist(L, to, secs).wrist(R, to, secs)
    }
    /// An arm that nobody has hold of: out from the side, ahead, turned in, bent; on top of how it hangs.
    pub fn arm(&mut self, side: usize, to: [f32; 4], secs: f32) -> &mut Self {
        if self.free[side] { for n in 0..4 { self.go(ch::ARM + side * 4 + n, to[n], secs); } }
        self
    }
    /// And a leg of whoever does not stand on it.
    pub fn leg(&mut self, side: usize, to: [f32; 4], secs: f32) -> &mut Self {
        if !self.stands() { for n in 0..4 { self.go(ch::LEG + side * 4 + n, to[n], secs); } }
        self
    }
    pub fn legs(&mut self, to: [f32; 4], secs: f32) -> &mut Self {
        self.leg(L, to, secs).leg(R, to, secs)
    }
    /// How far the toes point down, degrees, against how a foot hangs.
    pub fn toes(&mut self, side: usize, to: f32, secs: f32) -> &mut Self {
        self.go(ch::TOES + side, to, secs);
        self
    }
    /// A foot of whoever stands: out, up and ahead, texels; toes down, radians.
    pub fn foot(&mut self, side: usize, to: [f32; 4], secs: f32) -> &mut Self {
        if self.stands() { for n in 0..4 { self.go(ch::FOOT + side * 4 + n, to[n], secs); } }
        self
    }
    /// Down in the knees and ahead, texels.
    pub fn sinks(&mut self, down: f32, ahead: f32, secs: f32) -> &mut Self {
        self.go(ch::DROP, down, secs);
        self.go(ch::AHEAD, ahead, secs);
        self
    }
    pub fn tiptoe(&mut self, up: f32, secs: f32) -> &mut Self {
        self.go(ch::TIPTOE, up, secs);
        self
    }
    /// A hand that is free goes there: `a` and how far from it (texels: outward, up, ahead), the palm that way, so far shut. It stays until it is sent elsewhere.
    #[allow(clippy::too_many_arguments)]
    pub fn puts(&mut self, side: usize, a: A, o: [f32; 3], p: P, grip: f32, secs: f32) -> &mut Self {
        if self.free[side] {
            let v = &mut self.hands[side];
            let was = v.last().copied().unwrap_or(Hk { t: 0.0, a: A::Free, o: [0.0; 3], p: P::Auto, grip: 0.2 });
            if was.t < self.t || v.is_empty() { v.push(Hk { t: self.t, ..was }); }
            v.push(Hk { t: self.t + secs.max(0.05) / self.quick, a, o, p, grip });
        }
        self
    }
    /// And back to where it hangs.
    pub fn drops(&mut self, side: usize, secs: f32) -> &mut Self {
        self.puts(side, A::Free, [0.0; 3], P::Auto, 0.2, secs)
    }

    // ---- faces
    pub fn lid(&mut self, side: usize, open: f32, secs: f32) -> &mut Self {
        self.go(ch::LID + side, open, secs);
        self
    }
    pub fn lids(&mut self, open: f32, secs: f32) -> &mut Self {
        self.lid(L, open, secs).lid(R, open, secs)
    }
    /// Shut and open again, and no time goes by.
    pub fn blinks(&mut self, secs: f32) -> &mut Self {
        let (t, was) = (self.t, self.last[ch::LID]);
        self.lids(0.0, secs * 0.35).beat(secs * 0.55).lids(was, secs * 0.45);
        self.t = t;
        self
    }
    pub fn brow(&mut self, side: usize, up: f32, secs: f32) -> &mut Self {
        self.go(ch::BROW + side, up, secs);
        self
    }
    pub fn brows(&mut self, up: f32, secs: f32) -> &mut Self {
        self.brow(L, up, secs).brow(R, up, secs)
    }
    pub fn smiles(&mut self, much: f32, secs: f32) -> &mut Self {
        self.go(ch::SMILE, much, secs);
        self
    }
    pub fn opens(&mut self, much: f32, wide: f32, secs: f32) -> &mut Self {
        self.go(ch::OPEN, much, secs);
        self.go(ch::WIDE, wide, secs);
        self
    }
    /// The lips go, for so many seconds, and nothing is to be heard; no time goes by.
    pub fn lips(&mut self, much: f32, secs: f32) -> &mut Self {
        let (from, to) = (self.t, self.t + secs / self.quick);
        while self.t < to {
            let (open, wide) = (much * self.dice.range(0.15, 1.0), self.dice.range(0.15, 0.7));
            self.go(ch::OPEN, open, 0.07);
            self.go(ch::WIDE, wide, 0.09);
            let long = self.dice.range(0.08, 0.17);
            self.t += long;
        }
        self.go(ch::OPEN, 0.0, 0.10);
        self.t = from;
        self
    }
    /// The lamp behind the eyes, or in place of them: 1 as always, 0 out, 1.6 very bright.
    pub fn lamp(&mut self, to: f32, secs: f32) -> &mut Self {
        self.go(ch::LAMP, to, secs);
        self
    }
    /// 0 held .. 1 as always, 2 deep.
    pub fn breath(&mut self, to: f32, secs: f32) -> &mut Self {
        self.go(ch::BREATH, to, secs);
        self
    }
    pub fn looks(&mut self, at: Look) -> &mut Self {
        self.looks.push((self.t, at));
        self
    }

    // ---- and what hangs, and swings
    /// Their weight, ahead and to their right, against whatever they hang in: metres a second squared. A frame swings once in two seconds and a third.
    pub fn throws(&mut self, ahead: f32, right: f32, secs: f32) -> &mut Self {
        self.go(ch::WEIGHT, ahead, secs);
        self.go(ch::WEIGHT + 1, right, secs);
        self
    }
    /// All of them round to their right, frame and all, degrees.
    pub fn round(&mut self, to: f32, secs: f32) -> &mut Self {
        self.go(ch::TURN, to, secs);
        self
    }
    /// At what has their wrist, 0 .. 1.
    pub fn pulls(&mut self, side: usize, hard: f32, secs: f32) -> &mut Self {
        self.go(ch::PULL + side, hard, secs);
        self
    }
    /// Everything back to how it was, and nothing more to say about the face.
    pub fn eases(&mut self, secs: f32) -> &mut Self {
        for c in 0..ch::SAID { if self.used & 1 << c != 0 && self.last[c] != 0.0 { self.go(c, 0.0, secs); } }
        for i in [L, R] { if !self.hands[i].is_empty() { self.drops(i, secs); } }
        self
    }

    /// That was all: it comes to rest.
    pub fn done(mut self) -> Gesture {
        let g = GOES[self.class as usize];
        let end = self.t.max(self.moves.iter().map(|m| m.t + m.long).fold(0.0, f32::max));
        self.t = end;
        let rest = 0.55 * g.long / self.quick.max(0.6);
        for c in 0..ch::SAID { if self.used & 1 << c != 0 && self.last[c] != 0.0 { let l = self.last[c]; self.moves.push(Move { c: c as u8, t: end, long: rest, from: l, to: 0.0 }); } }
        for v in &mut self.hands {
            if let Some(l) = v.last().copied().filter(|l| l.a != A::Free) { v.push(Hk { t: end.max(l.t), ..l }); v.push(Hk { t: end.max(l.t) + rest, a: A::Free, ..l }); }
        }
        self.moves.sort_by(|a, b| a.c.cmp(&b.c).then(a.t.total_cmp(&b.t)));
        // (whatever is sent elsewhere before it has got there goes on from where it is)
        for i in 1..self.moves.len() {
            let (was, m) = (self.moves[i - 1], self.moves[i]);
            if was.c == m.c && was.t + was.long > m.t { self.moves[i].from = was.at(m.t, g.square); }
        }
        let mut from = [0u16; ch::ALL + 1];
        for c in 0..ch::ALL { from[c + 1] = from[c] + self.moves[from[c] as usize..].iter().take_while(|m| m.c as usize == c).count() as u16; }
        Gesture { moves: self.moves, from, hands: self.hands, looks: self.looks, end, long: end + rest, square: g.square }
    }
}
/// Where everything is when nobody says anything of it.
fn rests() -> [f32; ch::ALL] {
    let mut v = [0.0; ch::ALL];
    for (c, to) in [(ch::FIST, 0.25), (ch::FIST + 1, 0.25), (ch::THUMB, 0.2), (ch::THUMB + 1, 0.2), (ch::LID, 1.0), (ch::LID + 1, 1.0), (ch::SMILE, 0.05), (ch::WIDE, 0.3), (ch::LAMP, 1.0), (ch::BREATH, 1.0)] { v[c] = to; }
    v
}

// ------------------------------------------------------------------------------------------ and what has been told

impl Move {
    fn at(&self, t: f32, square: f32) -> f32 {
        let u = ((t - self.t) / self.long).clamp(0.0, 1.0);
        let soft = u * u * (3.0 - 2.0 * u);
        self.from + (self.to - self.from) * (soft + (u - soft) * square)
    }
}

/// So many moves, one after another and at the same time.
#[derive(Clone, Debug)]
pub struct Gesture {
    moves: Vec<Move>,
    /// which of them are whose
    from: [u16; ch::ALL + 1],
    pub hands: [Vec<Hk>; 2],
    looks: Vec<(f32, Look)>,
    /// when the last of it has been done, and when all of it is at rest again, seconds
    end: f32,
    pub long: f32,
    square: f32,
}

/// What it comes to at a moment. What there is a share beside is as it is said to be, that far; all the rest is thrown on top of whatever else they do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    v: [f32; ch::ALL],
    /// how much of each of those that are said is so, from `ch::SAID` on
    w: [f32; ch::ALL - ch::SAID],
    pub look: Look,
}
impl Default for Now {
    fn default() -> Now {
        Now { v: rests(), w: [0.0; ch::ALL - ch::SAID], look: Look::Own }
    }
}
impl Gesture {
    pub fn at(&self, t: f32) -> Now {
        let mut n = Now::default();
        let gone = (t - self.end) / (self.long - self.end).max(0.05);
        for c in 0..ch::ALL {
            let v = &self.moves[self.from[c] as usize..self.from[c + 1] as usize];
            let Some(m) = v.iter().rev().find(|m| m.t <= t) else { continue };
            n.v[c] = m.at(t, self.square);
            if c >= ch::SAID {
                // (it is theirs from the first move on, and as they please again after the last)
                let first = v[0];
                let k = ((t - first.t) / first.long.clamp(0.04, 0.35)).clamp(0.0, 1.0) * (1.0 - gone.clamp(0.0, 1.0));
                n.w[c - ch::SAID] = k * k * (3.0 - 2.0 * k);
            }
        }
        n.look = self.looks.iter().rev().find(|l| l.0 <= t && t < self.end).map_or(Look::Own, |l| l.1);
        n
    }
}
impl Now {
    fn three(&self, c: usize) -> [f32; 3] {
        [self.v[c], self.v[c + 1], self.v[c + 2]]
    }
    fn four(&self, c: usize) -> [f32; 4] {
        [self.v[c], self.v[c + 1], self.v[c + 2], self.v[c + 3]]
    }
    fn said(&self, c: usize) -> (f32, f32) {
        (self.v[c], self.w[c - ch::SAID])
    }
    pub fn hips(&self) -> [f32; 3] { self.three(ch::HIPS) }
    pub fn back(&self) -> [f32; 3] { self.three(ch::BACK) }
    pub fn head(&self) -> [f32; 3] { self.three(ch::HEAD) }
    /// Up, and ahead.
    pub fn shoulder(&self, i: usize) -> (f32, f32) { (self.v[ch::SHOULDER + i], self.v[ch::SHOULDER + 2 + i]) }
    pub fn wrist(&self, i: usize) -> [f32; 3] { self.three(ch::WRIST + 3 * i) }
    pub fn arm(&self, i: usize) -> [f32; 4] { self.four(ch::ARM + 4 * i) }
    pub fn leg(&self, i: usize) -> [f32; 4] { self.four(ch::LEG + 4 * i) }
    pub fn toes(&self, i: usize) -> f32 { self.v[ch::TOES + i] }
    pub fn foot(&self, i: usize) -> [f32; 4] { self.four(ch::FOOT + 4 * i) }
    pub fn drop(&self) -> f32 { self.v[ch::DROP] }
    pub fn ahead(&self) -> f32 { self.v[ch::AHEAD] }
    pub fn tiptoe(&self) -> f32 { self.v[ch::TIPTOE] }
    pub fn weight(&self) -> [f32; 2] { [self.v[ch::WEIGHT], self.v[ch::WEIGHT + 1]] }
    pub fn turn(&self) -> f32 { self.v[ch::TURN] }
    pub fn pull(&self, i: usize) -> f32 { self.v[ch::PULL + i] }
    pub fn fist(&self, i: usize) -> (f32, f32) { self.said(ch::FIST + i) }
    pub fn thumb(&self, i: usize) -> (f32, f32) { self.said(ch::THUMB + i) }
    pub fn lid(&self, i: usize) -> (f32, f32) { self.said(ch::LID + i) }
    pub fn brow(&self, i: usize) -> (f32, f32) { self.said(ch::BROW + i) }
    pub fn smile(&self) -> (f32, f32) { self.said(ch::SMILE) }
    pub fn open(&self) -> (f32, f32) { self.said(ch::OPEN) }
    pub fn wide(&self) -> (f32, f32) { self.said(ch::WIDE) }
    pub fn lamp(&self) -> (f32, f32) { self.said(ch::LAMP) }
    pub fn breath(&self) -> (f32, f32) { self.said(ch::BREATH) }
    /// How much of their breath there is left meanwhile: 1 as always.
    pub fn airs(&self) -> f32 {
        let (v, w) = self.breath();
        1.0 + (v - 1.0) * w
    }
}

/// Somebody in the middle of it.
#[derive(Clone, Debug)]
pub(super) struct Doing {
    g: Gesture,
    /// how far into it they are, and how much of it there is
    t: f32,
    size: f32,
    /// a part of them that is no good any more sticks here, for so long, and has to begin again there: seconds
    sticks: Option<(f32, f32, f32)>,
    stuck: f32,
    broken: bool,
    /// where everything has got to, and how fast it goes, for whatever has no motor of its own
    now: Now,
    v: [f32; ch::SAID],
    class: Class,
}
impl Doing {
    pub fn new(g: Gesture, class: Class, size: f32) -> Doing {
        Doing { g, t: 0.0, size, sticks: None, stuck: 0.0, broken: false, now: Now::default(), v: [0.0; ch::SAID], class }
    }
    /// At so much of it, it sticks for so many seconds, and goes back that far.
    pub fn stuck_at(mut self, at: f32, long: f32, back: f32) -> Doing {
        self.sticks = Some((self.g.end * at, long, back));
        self
    }
    pub fn long(&self) -> f32 {
        self.g.long + self.sticks.map_or(0.0, |s| s.1 + s.2)
    }
    pub fn over(&self) -> bool {
        // (and whatever has gone too far has come back)
        self.t > self.g.long + 0.4 && self.now.v[..ch::SAID].iter().all(|v| v.abs() < 0.3) || self.t > self.g.long + 1.6
    }
    /// They want to stop now: whatever they are in the middle of comes to rest.
    pub fn breaks_off(&mut self) {
        if self.t >= self.g.end || self.broken { return; }
        (self.g.end, self.g.long, self.broken) = (self.t, self.t + 0.4, true);
        for m in &mut self.g.moves { if m.t >= self.t { m.t = f32::MAX; } }
    }
    /// So much later.
    pub fn step(&mut self, dt: f32) {
        match self.sticks {
            Some((at, long, back)) if self.t >= at => {
                self.stuck += dt;
                if self.stuck > long { (self.t, self.sticks) = ((at - back).max(0.0), None); }
            }
            _ => self.t += dt,
        }
        let to = self.g.at(self.t);
        let g = GOES[self.class as usize];
        let w = g.hz * std::f32::consts::TAU;
        let gone = 1.0 - ((self.t - self.g.end) / (self.g.long - self.g.end).max(0.05)).clamp(0.0, 1.0);
        let n = (dt * 90.0).ceil().clamp(1.0, 10.0);
        let h = dt / n;
        for c in 0..ch::SAID {
            let goal = to.v[c] * self.size * if self.broken { gone } else { 1.0 };
            if goal == 0.0 && self.now.v[c] == 0.0 && self.v[c] == 0.0 { continue; }
            for _ in 0..n as i32 {
                let k = 1.0 + 2.0 * h * g.damp * w + h * h * w * w;
                self.v[c] = (self.v[c] + (goal - self.now.v[c]) * h * w * w) / k;
                self.now.v[c] += self.v[c] * h;
            }
            if self.over() { (self.now.v[c], self.v[c]) = (0.0, 0.0); }
        }
        self.now.v[ch::SAID..].copy_from_slice(&to.v[ch::SAID..]);
        self.now.w = to.w;
        self.now.look = to.look;
    }
    pub fn now(&self) -> &Now {
        &self.now
    }
    /// The hands that have been sent somewhere, and where this is on their way: seconds.
    pub fn hands(&self, i: usize) -> (&[Hk], f32) {
        (&self.g.hands[i], self.t)
    }
}

// ------------------------------------------------------------------------------------------ whoever does it

/// One of the things that anybody does, or what only this one does.
pub(super) type Told = fn(&mut Own);
/// How long one of them goes on at the most, seconds.
const LONGEST: f32 = 11.5;

impl Animator {
    /// What goes on about them: whoever draws somebody says so again whenever it has changed.
    pub fn hears(&mut self, a: About) {
        self.about = a;
    }
    /// They leave it alone for so many seconds, whatever they are in the habit of: for whoever has them stand there to be measured.
    #[cfg(test)]
    pub(super) fn leaves_it(&mut self, secs: f32) {
        if let Some(w) = &mut self.works { (w.own, w.due) = (None, secs); }
    }
    /// Are they in the middle of something that is told? How much longer, seconds.
    pub fn telling(&self) -> Option<f32> {
        self.works.as_ref().and_then(|w| w.own.as_ref()).map(|o| (o.long() - o.t).max(0.0))
    }
    /// What it comes to at this moment.
    pub(super) fn own_now(&self) -> Option<Now> {
        self.works.as_ref().and_then(|w| w.own.as_ref()).map(|o| *o.now())
    }
    /// They begin with it. `f`: what (nothing: what only this one does); `side`: which way, if it is a thing that has a side. Gives back how long it takes, seconds.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tells(&self, w: &mut Works, m: &Make, f: Option<Told>, d: &Drive, place: Place, free: [bool; 4], side: f32) -> f32 {
        let h = habit::habit(m.class, m.model);
        w.told += 1;
        let seed = hash(m.parts[0].map_or(7, |p| p.seed as u64), &[w.told, w.clock as i64, 5]);
        // (whoever is afraid does it quicker, and smaller, unless it is one of those who do not)
        let fear = d.mood.fear.clamp(0.0, 1.0) * habit::bearing(m).shows.min(1.0);
        let (quick, size) = match h.fear { Fear::GoesOn | Fear::Pleads => (1.0 + 0.15 * fear, 1.0), Fear::Calm => (1.0 - 0.25 * fear, 1.0), Fear::Freezes => (1.0, 1.0 - 0.5 * fear), _ => (1.0 + 0.8 * fear, 1.0 - 0.33 * fear) };
        let low = ((0.14 - m.charge) / 0.14).clamp(0.0, 1.0);
        let quick = quick / h.pace[0] * (1.0 - 0.4 * low) * (1.0 + 0.045 * m.tempo.clamp(-2.5, 2.5)) * w.wound(h.winds);
        let there = [self.has_arm(0), self.has_arm(1), self.has_leg(0), self.has_leg(1)];
        let tell = |quick: f32| {
            let mut o = Own::new(m.class, place, free, there, &self.about, seed, quick);
            (o.fear, o.sad, o.way) = (fear, d.mood.sadness.max(d.mood.grief).clamp(0.0, 1.0) * habit::bearing(m).shows.min(1.0), side);
            (f.unwrap_or(h.own))(&mut o);
            o.done()
        };
        // (however slow somebody is: nobody stands before them for longer than that)
        let g = tell(quick);
        let g = if g.long > LONGEST { tell(quick * g.long / LONGEST) } else { g };
        let mut q = Doing::new(g, m.class, size * h.size[0].clamp(0.6, 1.25));
        // (and where one of the parts that do it is no good any more it sticks half way, and has to go back and begin again there)
        let ill = [Seat::Head, Seat::Torso, Seat::ArmL, Seat::ArmR].into_iter().filter_map(|s| m.part(s)).map(|p| p.ill()).fold(0.0, f32::max);
        if ill > 0.5 {
            let r = |k: i64| crate::rng::hash01(seed, &[k, 9]);
            q = q.stuck_at(0.45 + 0.3 * r(0), 0.4 + 0.8 * r(1) * ill, 0.25 + 0.35 * r(2));
        }
        let long = q.long();
        w.own = Some(q);
        long
    }
    /// An arm that comes off them just now, and has not heard of it: what its hand is in the habit of doing goes on for a while. Nothing, if it has no such habit.
    pub(super) fn hand_goes_on(&self, seat: Seat) -> Option<Doing> {
        let w = self.works.as_ref().filter(|_| seat.arm())?;
        let (class, model) = w.who?;
        let i = (seat == Seat::ArmR) as usize;
        let about = About::default();
        let mut o = Own::new(class, Place::Hangs, [false; 4], [i == 0, i == 1, false, false], &about, hash(w.told as u64, &[i as i64, w.clock as i64]), 1.0);
        (o.way, o.t) = (Own::sign(i), 0.5);
        (habit::habit(class, model).own)(&mut o);
        let g = o.done();
        // (a hand that only opens once or shuts once is not at anything)
        let much = g.moves.iter().filter(|m| [ch::FIST + i, ch::WRIST + 3 * i, ch::WRIST + 3 * i + 1, ch::WRIST + 3 * i + 2].contains(&(m.c as usize)) && (m.to - m.from).abs() > if m.c as usize >= ch::SAID { 0.1 } else { 5.0 }).count();
        (much >= 5).then(|| Doing::new(g, class, 1.0))
    }
    /// So much later: whatever they are in the middle of goes on, and whoever has nobody else to tell them when begins with it by themselves.
    /// `asks`: what has just been asked of a head.
    pub(super) fn goes_on(&self, w: &mut Works, m: &Make, dt: f32, d: &Drive, asks: Option<Ask>) {
        // (when the current goes it runs down like a clock: once more, slower and slower)
        let rate = if m.dark() { (0.25 + 0.5 * w.live(Fuse::Waist)).min(1.0) } else { 1.0 };
        if let Some(o) = &mut w.own {
            o.step(dt * rate);
            if o.over() || m.dark() && w.power.iter().all(|p| *p <= 0.0) || d.view.is_some() { w.own = None; }
        }
        let awake = !m.dark() && w.power.iter().all(|p| *p > 0.98) && !d.signs.dead && d.signs.current < 0.5 && d.view.is_none();
        let busy = d.talk > 0.02 && self.plan.way == Way::Head;
        let hands = [m.works(0), m.works(1), self.has_leg(0), self.has_leg(1)];
        if d.stance == Stance::Held && self.plan.way != Way::Head {
            // (what whoever is held does is a matter of `held`)
            return;
        }
        if self.plan.way == Way::Head {
            // ---- only a head: now and then, for there is little else that it can do
            let h = habit::habit(m.class, m.model);
            // (what they are asked for they do at once, and so does whoever sees it coming)
            let soon = self.about.soon.is_some_and(|s| s.0 < 1.7);
            let sees = soon && !std::mem::replace(&mut w.warned, soon) && h.sees_it_coming;
            if !soon { w.warned = false; }
            if awake && (asks.is_some() || sees) { (w.own, w.due) = (None, 0.0); }
            w.due -= dt;
            if w.due < 0.0 {
                let r = crate::rng::hash01(m.parts[0].map_or(7, |p| p.seed as u64), &[w.told, w.clock as i64, 3]);
                let side = asks.map(common::side_of).filter(|s| *s != 0.0).unwrap_or(if r < 0.5 { -1.0 } else { 1.0 });
                let long = if awake && !busy && w.own.is_none() { self.tells(w, m, asks.and_then(common::asked), d, Place::Head, [false; 4], side) } else { 0.0 };
                w.due = long + (3.5 + 9.0 * r) * h.pace[1] / (h.often * (1.0 + 0.8 * d.mood.fear));
            }
            return;
        }
        // ---- on their own feet: when they have been told to (`Act::Own`), and as long as that goes on
        let told = d.act == Act::Own && awake;
        // (and whoever stands about somewhere and has been given nothing to do does it now and then, wherever that is: behind a counter, at a kerb, in somebody's kitchen)
        let idle = awake && d.act == Act::None && d.tgt.is_none() && d.hold == [0; 2] && d.arm.is_none() && d.talk < 0.02 && d.mood.fear < 0.6 && d.vel.x.hypot(d.vel.z) < 0.05 && matches!(d.stance, Stance::Stand | Stance::Sit);
        w.stood = if idle { w.stood + dt } else { 0.0 };
        let r = crate::rng::hash01(m.parts[0].map_or(7, |p| p.seed as u64), &[w.told, 4]);
        let had_enough = { let h = habit::habit(m.class, m.model); idle && w.stood > (12.0 + 28.0 * r) * h.pace[1] / h.often };
        if had_enough { (w.stood, w.due) = (0.0, w.due.min(-0.1)); }
        if (told || had_enough) && w.own.is_none() && w.due < 0.0 {
            let place = match d.stance { Stance::Sit | Stance::Floor => Place::Sits, Stance::Lie | Stance::Side | Stance::Down => Place::Lies, _ => Place::Stands };
            self.tells(w, m, None, d, place, hands, if r < 0.5 { -1.0 } else { 1.0 });
            // (and once is enough for a while)
            w.due = 3.0 + 2.5 * r;
        }
        if w.own.is_none() { w.due -= dt; }
        if !told {
            w.due = w.due.min(0.0);
            if let Some(o) = w.own.as_mut().filter(|_| !idle) { o.breaks_off(); }
        }
    }
    /// Is whoever is held on their back?
    pub(super) fn lies_flat(&self) -> bool {
        self.node().is_some_and(|n| n.transform_vector3(Vec3::Y).y.abs() < 0.5)
    }
    /// Where that is, in the world. `node`: from their own space to there, metres.
    pub(super) fn sees(&self, l: Look, node: &Affine3A, other: Option<Vec3>) -> Option<Vec3> {
        let head = self.frames.pos(B::Head) / 32.0;
        let way = |yaw: f32, up: f32, far: f32| {
            let ((s, c), (u, v)) = (yaw.to_radians().sin_cos(), up.to_radians().sin_cos());
            node.transform_point3(head + Vec3::new(s * v, u, -c * v) * far)
        };
        let a = &self.about;
        Some(match l {
            Look::Own => return None,
            Look::You => a.you.or(other).unwrap_or_else(|| way(0.0, -5.0, 3.0)),
            Look::Before => a.next[0].unwrap_or_else(|| way(9.0, -2.0, 2.6)),
            // (on their own feet it is not whoever hangs behind them, but whoever stands beside them)
            Look::After => a.next[1].unwrap_or_else(|| way(if self.grip.is_some() { 118.0 } else { 56.0 }, -4.0, 2.6)),
            Look::Work => a.work.or(other).unwrap_or_else(|| way(34.0, -8.0, 4.0)),
            Look::Hand(i) => node.transform_point3(self.frames.pos(if i == L { B::HandL } else { B::HandR }) / 32.0),
            Look::Chest => way(0.0, -56.0, 0.4),
            Look::Feet => way(0.0, -72.0, 1.0),
            Look::Fire => a.warm.map_or_else(|| way(44.0, -16.0, 4.0), |w| w.0),
            Look::To(yaw, up) => way(yaw, up, 4.0),
        })
    }
    /// What their eyes are on because of what they are doing just now.
    pub(super) fn own_look(&self, node: &Affine3A, other: Option<Vec3>) -> Option<Vec3> {
        self.own_now().and_then(|n| self.sees(n.look, node, other))
    }

    /// The arms of somebody upright, on top of how they hang there.
    pub(super) fn own_arms(&self, pose: &mut Pose, n: &Now) {
        for i in [L, R] {
            if !self.has_arm(i) { continue; }
            let side = Own::sign(i);
            let [_, ua, fa, ha, fi, tb] = B::arm(side);
            let a = n.arm(i);
            if a != [0.0; 4] {
                pose.rot[ua.i()] = rz(side * a[0]) * rx(a[1]) * pose.rot[ua.i()] * ry(-side * a[2]);
                pose.rot[fa.i()] = rx(a[3]) * pose.rot[fa.i()];
            }
            pose.rot[ha.i()] *= wrist_of(n.wrist(i), side);
            let ((f, k), (t, l)) = (n.fist(i), n.thumb(i));
            pose.rot[fi.i()] = pose.rot[fi.i()].slerp(rz(-side * (8.0 + 78.0 * f)), k);
            pose.rot[tb.i()] = pose.rot[tb.i()].slerp(rz(-side * (8.0 + 78.0 * t) * 0.45) * ry(side * 30.0 * t), l);
        }
    }
    /// A hand of theirs that has been sent somewhere: where that is (their own space, texels), how much of it is so, the palm, how far shut, and the place it goes by.
    pub(super) fn own_hand(&self, i: usize, fr: &Frames, d: &Drive, local: &dyn Fn(Vec3) -> Vec3) -> Option<(Vec3, f32, P, f32, A)> {
        let o = self.works.as_ref()?.own.as_ref()?;
        let (keys, t) = o.hands(i);
        let (first, last) = (keys.first()?, keys.last()?);
        if t < first.t { return None; }
        let (x, y, f) = clip::span(keys, |k| k.t, t.min(last.t), last.t, false);
        let (ka, kb, f) = (&keys[x], &keys[y], ease(f));
        let side = Own::sign(i);
        let (wa, wb) = ((ka.a != A::Free) as i32 as f32, (kb.a != A::Free) as i32 as f32);
        if wa + wb == 0.0 { return None; }
        let at = |k: &Hk| self.anchor(k.a, k.o, side, fr, d, local);
        let p = if wa == 0.0 { at(kb) } else if wb == 0.0 { at(ka) } else { at(ka).lerp(at(kb), f) };
        let (near, k) = (if wa == 0.0 { kb } else if wb == 0.0 || f < 0.5 { ka } else { kb }, wa + (wb - wa) * f);
        // (whatever the fingers do by themselves they do there as well)
        let (own, much) = o.now().fist(i);
        let grip = ka.grip + (kb.grip - ka.grip) * f;
        Some((p, k, near.p, grip + (own - grip) * much, near.a))
    }
    /// And their face, over all that they feel.
    pub(super) fn own_face(&mut self) {
        let Some(n) = self.own_now() else { return };
        let up = self.works.as_ref().map_or(1.0, |w| w.live(Fuse::Eyes));
        let f = &mut self.face;
        let to = |a: &mut f32, (b, k): (f32, f32)| *a += (b - *a) * k * up;
        for theirs in [L, R] {
            let i = 1 - theirs;
            let (v, k) = n.lid(theirs);
            f.lid[i] = (f.lid[i] * (1.0 + (v - 1.0) * k)).clamp(0.0, 1.3);
            to(&mut f.brow[i], n.brow(theirs));
        }
        to(&mut f.smile, n.smile());
        to(&mut f.wide, n.wide());
        let (v, k) = n.open();
        f.open = f.open.max(v * k * up);
        let (v, k) = n.lamp();
        f.power = (f.power * (1.0 + (v - 1.0) * k)).clamp(0.0, 2.0);
    }
}
/// How a hand is turned: bent back, to the side of the thumb, and about itself, the palm away from them; against its forearm.
pub(super) fn wrist_of(w: [f32; 3], side: f32) -> Quat {
    if w == [0.0; 3] { return Quat::IDENTITY; }
    ry(side * w[2]) * rx(w[0]) * rz(side * w[1])
}

#[cfg(test)]
mod tests {
    use super::super::gait::tests::{drive, one, FLAT};
    use super::super::held::tests::{at, everybody, go, somewhere, DT};
    use super::super::held::{Hold, Pin};
    use super::*;
    use crate::droid::code::Cast;
    use crate::droid::Droid;

    /// As one hangs on the rail: two cuffs that do not give, two loops at the ankles that do. (`bloom_godot::works_ways`)
    fn in_a_frame(a: &Animator, seat: Affine3A) -> Hold {
        let up = (a.shape.h / 32.0 / 1.65 - 1.0) * 0.26;
        let p = |on: B, x: f32, y: f32, z: f32, firm: f32| Pin { on, off: Vec3::ZERO, at: seat.transform_point3(Vec3::new(x, y + up, z)), firm };
        let mut pins = vec![];
        // (somebody whose arms are too short for it, or grow out of them somewhere else, hangs by the seat alone)
        let hips = a.rest.at(B::Pelvis);
        let reaches = |i: usize| { let [_, ua, fa, ha, ..] = B::arm(Own::sign(i)); let to = hips + Vec3::new(0.38 * Own::sign(i), 0.74 + up, -0.06) * 32.0; (a.rest.at(ua) - to).length() < 0.94 * ((a.rest.at(ua) - a.rest.at(fa)).length() + (a.rest.at(fa) - a.rest.at(ha)).length()) };
        if a.has_arm(0) && reaches(0) { pins.push(p(B::HandL, -0.38, 0.74, -0.06, 1.0)); }
        if a.has_arm(1) && reaches(1) { pins.push(p(B::HandR, 0.38, 0.74, -0.06, 1.0)); }
        if a.has_leg(0) { pins.push(p(B::FootL, -0.064, -0.58, 0.10, 0.7)); }
        if a.has_leg(1) { pins.push(p(B::FootR, 0.064, -0.58, 0.10, 0.7)); }
        Hold { seat, pins, fight: 0.45, lifts: 0.08, ..Default::default() }
    }
    /// What can be seen of somebody from three metres, at one moment: where the head looks and which way up it is, the chest, the hips, the hands and the fists, the lids, the mouth, the lamp;
    /// each so that one is a good deal.
    fn seen(a: &Animator) -> Vec<f32> {
        let mut v = vec![];
        for (b, k) in [(B::Head, 2.0), (B::Chest, 3.0), (B::Pelvis, 3.0)] {
            let r = a.frames.rot(b);
            for w in [r * Vec3::NEG_Z, r * Vec3::Y] { v.extend((w * k).to_array()); }
        }
        for i in 0..2 {
            let [_, ua, _, ha, fi, _] = B::arm(Own::sign(i));
            v.extend(((a.frames.pos(ha) - a.frames.pos(ua)) / 20.0 / a.shape.s).to_array());
            v.extend((a.frames.rot(ha) * Vec3::NEG_Z).to_array());
            v.push(a.pose.rot[fi.i()].to_axis_angle().1 / 1.2);
        }
        let f = &a.face;
        v.extend([f.lid[0], f.lid[1], f.open * 1.5, f.smile, f.power * 1.5, f.brow[0] * 0.5, f.brow[1] * 0.5]);
        v
    }
    fn far(a: &[f32], b: &[f32]) -> f32 {
        a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt()
    }
    /// What only this one does, from beginning to end, seven times a second; and how long it took.
    fn does(d: &Droid, seed: u64, n: usize, feel: &dyn Fn(&mut Drive), see: &mut dyn FnMut(&Animator, f32)) -> (Vec<Vec<f32>>, f32) {
        let (mut a, m) = one(d, &Cast::plain(), seed);
        let seat = somewhere(n);
        let hold = if a.has_trunk() { in_a_frame(&a, seat) } else { Hold { seat, neck: true, fight: 0.45, ..Default::default() } };
        go(&mut a, &m, 0.8, &mut |_| hold.clone(), feel, &mut |_, _| {});
        a.tries("Own", 1.0, 9.0);
        let (mut v, mut long, mut first) = (vec![], 0.0f32, None);
        go(&mut a, &m, 16.0, &mut |_| hold.clone(), feel, &mut |a, t| {
            // (it is over when there is nothing more of it, or when it is something else already)
            let told = a.works.as_ref().map_or(0, |w| w.told);
            if t > 0.05 && first.is_none() { first = Some(told); }
            if t > 0.1 && long == 0.0 {
                if a.telling().is_none() || first != Some(told) { long = t; } else if (t / DT).round() as i32 % 9 == 0 { v.push(seen(a)); }
                see(a, t);
            }
        });
        (v, long)
    }

    /// There is something that only this one does, of every one of them, and one sees that it is being done: from beginning to end it is over in a quarter of a minute, the cuffs have the hands all
    /// the while, and nothing is anywhere from one picture to the next.
    #[test]
    fn what_only_this_one_does_is_seen() {
        let mut bad = vec![];
        for (n, (what, d)) in everybody().into_iter().enumerate() {
            let id = d.model().id;
            let mut was: Option<Vec<Vec3>> = None;
            let (mut most, mut off) = ((0.0f32, B::Root, 0.0f32), 0.0f32);
            let hold = { let (a, _) = one(&d, &Cast::plain(), 3); in_a_frame(&a, somewhere(n)) };
            let (v, long) = does(&d, 3, n, &|d| d.mood.fear = 0.2, &mut |a, t| {
                // (what has no hands is not held by them)
                for p in hold.pins.iter().filter(|p| p.firm > 0.9 && d.able().hands > 0) { off = off.max((at(a, p.on) - p.at).length()); }
                let now: Vec<Vec3> = (0..B::Tail1.i()).map(|b| Vec3::from(a.frames.0[b].translation)).collect();
                if let Some(w) = &was {
                    for b in 1..B::Tail1.i() {
                        let far = (now[b] - w[b]).length() / a.shape.s.max(0.8);
                        if far > most.0 { most = (far, B::from_index(b), t); }
                    }
                }
                was = Some(now);
            });
            if !(1.5..15.0).contains(&long) { bad.push(format!("{what} {id}: it takes {long:.1} s")); }
            if off > 0.02 { bad.push(format!("{what} {id}: a cuff is {:.1} cm off", off * 100.0)); }
            if most.0 > 13.0 { bad.push(format!("{what} {id}: {:?} goes {:.1} texels in a picture, {:.2} s in", most.1, most.0, most.2)); }
            let much = v.iter().map(|q| far(q, &v[0])).fold(0.0, f32::max);
            // (that nothing whatever is done is what there is to be seen of one of them)
            if much < if id == "meridian" { 0.15 } else { 0.9 } { bad.push(format!("{what} {id}: hardly anything of it is to be seen: {much:.2}")); }
        }
        assert!(bad.is_empty(), "{} of them:\n  {}", bad.len(), bad.join("\n  "));
    }

    /// Three metres off and in three seconds one knows who that is: no two of a class do the same, whichever way round.
    #[test]
    fn no_two_of_a_class_do_the_same() {
        let mut all: Vec<(Class, &'static str, Vec<Vec<f32>>)> = vec![];
        for d in everybody().into_iter().map(|q| q.1) {
            // (all of them in the same place, and out of the same body, as far as that goes: what is different is what they do)
            let v = does(&d, 3, 0, &|d| d.mood.fear = 0.2, &mut |_, _| {}).0;
            all.push((d.class(), d.model().id, v));
        }
        let mut alike = vec![];
        for (n, a) in all.iter().enumerate() {
            for b in all[..n].iter().filter(|b| b.0 == a.0) {
                // (from where they begin; three seconds of it, or as long as both go on)
                let long = a.2.len().min(b.2.len()).min(21);
                let apart = (0..long).map(|k| { let of = |v: &[Vec<f32>]| v[k].iter().zip(&v[0]).map(|(x, y)| x - y).collect::<Vec<_>>(); far(&of(&a.2), &of(&b.2)) }).fold(0.0, f32::max);
                if apart < 0.8 { alike.push(format!("{} and {}: {apart:.2}", a.1, b.1)); }
            }
        }
        assert!(alike.is_empty(), "{} pairs:\n  {}", alike.len(), alike.join("\n  "));
    }

    /// The same one in the same place does the same, to the bit; another of the same model does it a little otherwise; and nobody does it twice alike.
    #[test]
    fn the_same_twice_and_never_the_same() {
        let of = |seed: u64| Droid::new(Class::Fembot, 0, &mut Rng::new(seed));
        let all = |v: (Vec<Vec<f32>>, f32)| v.0.concat().iter().map(|f| f.to_bits()).collect::<Vec<_>>();
        let (a, b, c) = (all(does(&of(8), 3, 0, &|_| {}, &mut |_, _| {})), all(does(&of(8), 3, 0, &|_| {}, &mut |_, _| {})), all(does(&of(9), 3, 0, &|_| {}, &mut |_, _| {})));
        assert_eq!(a, b);
        assert_ne!(a, c);
        // (once more, and it is not what it was)
        let d = of(8);
        let (mut q, m) = one(&d, &Cast::plain(), 3);
        let hold = in_a_frame(&q, somewhere(0));
        let mut longs = vec![];
        for _ in 0..3 {
            q.tries("Own", 1.0, 9.0);
            let mut long = 0.0;
            go(&mut q, &m, 12.0, &mut |_| hold.clone(), &|_| {}, &mut |a, t| if t > 0.1 && long == 0.0 && a.telling().is_none() { long = t; });
            longs.push((long / DT).round() as i32);
        }
        assert!(longs[0] != longs[1] || longs[1] != longs[2], "{longs:?}");
    }

    /// Whoever is nothing but a head does it too, with as much as that has: the end of the neck stays where it is held, and one sees something of it.
    #[test]
    fn a_head_does_what_it_can_of_it() {
        let mut bad = vec![];
        for (n, (what, mut d)) in everybody().into_iter().enumerate() {
            let id = d.model().id;
            d.take(Seat::Torso);
            let seat = somewhere(n);
            let mut off = 0.0f32;
            let (v, long) = does(&d, 3, n, &|d| d.mood.fear = 0.2, &mut |a, _| off = off.max((a.node().unwrap().transform_point3(Vec3::from(a.neck_now().translation) / 32.0) - Vec3::from(seat.translation)).length()));
            assert!(off < 0.002, "{what} {id}: the end of its neck goes {:.1} cm", off * 100.0);
            if !(1.5..15.0).contains(&long) { bad.push(format!("{what} {id}: it takes {long:.1} s")); continue; }
            let much = v.iter().map(|q| far(q, &v[0])).fold(0.0, f32::max);
            if much < if id == "meridian" { 0.1 } else { 0.35 } { bad.push(format!("{what} {id}: hardly anything of it is to be seen: {much:.2}")); }
        }
        assert!(bad.is_empty(), "{} of them:\n  {}", bad.len(), bad.join("\n  "));
    }

    /// Whatever somebody is asked for is done, soon, and once; and then not again until it has been asked for anew.
    #[test]
    fn what_they_are_asked_for_they_do() {
        let d = Droid::new(Class::Nandroid, 0, &mut Rng::new(8));
        for ask in [Ask::Own, Ask::Pull(1), Ask::Plead, Ask::Bargain, Ask::Talk, Ask::Warn, Ask::Names, Ask::Sing, Ask::Count, Ask::Friend(0), Ask::Word, Ask::GiveUp, Ask::Reach(1), Ask::Behind, Ask::Hush, Ask::Slack, Ask::Hark, Ask::Brace, Ask::Crane, Ask::Nod, Ask::No, Ask::Raise(0), Ask::Wink(1)] {
            for head in [false, true] {
                let mut d = d.clone();
                if head { d.take(Seat::Torso); }
                let (mut a, m) = one(&d, &Cast::plain(), 3);
                let hold = Hold { neck: head, pins: if head { vec![] } else { in_a_frame(&a, somewhere(0)).pins }, ..in_a_frame(&a, somewhere(0)) };
                go(&mut a, &m, 1.0, &mut |_| hold.clone(), &|_| {}, &mut |_, _| {});
                let told = a.works.as_ref().unwrap().told;
                let mut began = None;
                go(&mut a, &m, 1.0, &mut |_| Hold { asks: Some(ask), ..hold.clone() }, &|_| {}, &mut |a, t| if began.is_none() && (a.telling().is_some() && a.works.as_ref().unwrap().told > told || !head && matches!(ask, Ask::Pull(_)) && a.tug().cuff[1] > 0.2) { began = Some(t); });
                assert!(began.is_some_and(|t| t < 0.7), "{ask:?}, {}: {began:?}", if head { "a head" } else { "in a frame" });
            }
        }
    }

    /// As they hang along the rail, neither very afraid nor very cross: whoever stands before one of them for forty seconds has seen what only that one does, of nineteen in twenty; and it is a good third
    /// of all that they do, and no more than a half.
    #[test]
    fn whoever_waits_has_seen_it() {
        let (mut seen, mut own, mut all, mut n) = (0, 0, 0, 0);
        for (k, (_, d)) in everybody().into_iter().enumerate() {
            let (mut a, m) = one(&d, &Cast::plain(), 11 + k as u64);
            let hold = Hold { fight: 0.28, ..in_a_frame(&a, somewhere(0)) };
            let (mut had, mut last) = (false, 0);
            // (a tenth of a second at a time: nothing is measured here but what they have in mind)
            for f in 0..1200 {
                a.held_by(Some(hold.clone()));
                a.update(0.1, &Drive { mood: crate::mood::Mood { fear: 0.35, ..Default::default() }, ..drive(&FLAT, &m, Stance::Stand) });
                let (what, no) = a.bout();
                if no != last { last = no; if what != "Listen" { all += 1; own += (what == "Own") as i32; } }
                if f == 400 { had = true; }
                if !had && what == "Own" { had = true; seen += 1; }
            }
            n += 1;
        }
        assert!(seen * 100 >= n * 92, "{seen} of {n}");
        assert!((0.27..0.52).contains(&(own as f32 / all as f32)), "{own} of {all}");
    }

    /// Whoever stands about somewhere and has nothing to do does it within the minute, without anybody's having told them, wherever that is; and leaves it as soon as there is something to do, or somebody
    /// to talk to. Nobody who was born does anything of the kind.
    #[test]
    fn whoever_stands_about_does_it_too() {
        for class in Class::ALL {
            let d = Droid::new(class, 1, &mut Rng::new(8));
            let (mut a, m) = one(&d, &Cast::plain(), 3);
            let mut e = drive(&FLAT, &m, Stance::Stand);
            let mut n = 0;
            for f in 0..60 * 120 {
                a.update(DT, &e);
                n += (a.telling().is_some() && f > 0) as i32;
            }
            assert!((60..60 * 60).contains(&n), "{class:?} is at it for {:.0} s of a hundred and twenty", n as f32 * DT);
            // (somebody speaks to them)
            for _ in 0..60 * 60 { a.update(DT, &e); if a.telling().is_some_and(|t| t > 1.5) { break; } }
            assert!(a.telling().is_some());
            e.talk = 1.0;
            for _ in 0..150 { a.update(DT, &e); }
            assert!(a.telling().is_none(), "{class:?}: {:?}", a.telling());
        }
    }

    /// Cordelia hums with her eyes shut, and opens them before it happens: as long before as whoever holds her says that something is coming.
    #[test]
    fn some_of_them_see_it_coming() {
        let n = crate::droid::book::models(Class::Nandroid).iter().position(|m| m.id == "cordelia").unwrap() as u8;
        let d = Droid::new(Class::Nandroid, n, &mut Rng::new(8));
        for head in [false, true] {
            let mut d = d.clone();
            if head { d.take(Seat::Torso); }
            let (mut a, m) = one(&d, &Cast::plain(), 3);
            let hold = Hold { neck: head, pins: if head { vec![] } else { in_a_frame(&a, somewhere(0)).pins }, ..in_a_frame(&a, somewhere(0)) };
            go(&mut a, &m, 1.0, &mut |_| hold.clone(), &|_| {}, &mut |_, _| {});
            let told = a.works.as_ref().unwrap().told;
            a.hears(About { soon: Some((1.5, Vec3::new(12.0, 66.0, -11.0))), ..Default::default() });
            go(&mut a, &m, 0.4, &mut |_| hold.clone(), &|_| {}, &mut |_, _| {});
            assert_eq!(a.works.as_ref().unwrap().told, told + 1, "a head: {head}");
        }
    }

    /// A cuff on a chain lets a hand go as far as the chain does, and no further; and there it does something with it. One that is bolted on does not.
    #[test]
    fn a_cuff_with_play_gives_as_far_as_it_goes() {
        let d = Droid::new(Class::Basic, 0, &mut Rng::new(8));
        for play in [0.0f32, 0.12, 0.30] {
            let (mut a, m) = one(&d, &Cast::plain(), 3);
            let hold = Hold { play: [play, play, 0.0, 0.0], fight: 0.9, ..in_a_frame(&a, somewhere(0)) };
            let mut far = 0.0f32;
            go(&mut a, &m, 30.0, &mut |_| hold.clone(), &|d| d.mood.fear = 0.5, &mut |a, t| if t > 0.3 { for p in &hold.pins[..2] { far = far.max((at(a, p.on) - p.at).length()); } });
            assert!(far < play + 0.02 && far >= play * 0.5, "{:.0} cm of play, and a hand goes {:.0}", play * 100.0, far * 100.0);
        }
    }
}
