//! How each model goes about it: a row for every one of them.
//!
//! A class says how a head was taught to hold a body (`servo::BEARINGS`) and how it fights whatever has hold of it (`held::MANNERS`). That is five ways of doing it, and the
//! works have sold a good hundred models. What each of those does otherwise than its class stands here, in a row of its own ([`Habit`]): how fast, how large, what of all that can be done it
//! would rather do, how it hangs there and how still, what it looks at, what becomes of it when it is afraid; how it walks and stands, and what it does with nothing to do; and one thing
//! that only this one does (`own`), told in a few lines beside the row.
//!
//! The rows are with their class, in `habit/basic.rs`, `fembot.rs`, `nandroid.rs`, `labour.rs` and `service.rs`, and go by the name that never changes (`droid::Model::id`). Whatever a row does not say is as the class
//! has it, and the first model of every class says nothing but its own gesture: by that one the class can be told.
//!
//! A new model needs a row on the day it is drawn (a test sees to that): copy its neighbour's, change what is different about this one, and write what it does. Then look at it:
//! `droids out.ppm hold=rail who=<id> tries=Own frames=10 span=4`, the same with `hold=cup`, and `act=Own` for one on its feet.

mod basic;
mod fembot;
mod labour;
mod nandroid;
mod service;

use super::clip::Act;
use super::held::Effort;
use super::own::Own;
use super::servo::{Bearing, Make, BEARINGS};
use crate::droid::{book, Class};
use glam::{Affine3A, Quat, Vec3};
use std::sync::OnceLock;

/// What fear makes of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fear {
    /// what it makes of anybody of their class: all of it quicker, smaller and more often
    Usual,
    /// they do not stir, and hope that it goes by
    Freezes,
    Shakes,
    /// whatever has hold of them hears of it
    Fights,
    /// they turn to whoever is there
    Pleads,
    /// they do what they have always done, for it has always helped
    GoesOn,
    /// the worse it gets the quieter they are
    Calm,
}
/// How somebody hangs there, or lies, who does nothing: on top of how anybody does. Degrees, as clips have them.
#[derive(Clone, Copy, Debug)]
pub struct Hangs {
    pub hips: [f32; 3],
    pub back: [f32; 3],
    pub head: [f32; 3],
    /// shoulders up, left and right; and how far ahead both of them are
    pub up: [f32; 2],
    pub ahead: f32,
    /// how far each hand is shut, on top of what fear and anger do to it: -0.4 .. 0.7
    pub fist: [f32; 2],
    /// how each hand is turned: bent back, to the side of the thumb, about itself
    pub wrist: [[f32; 3]; 2],
    /// toes further down, and knees bent
    pub feet: f32,
    pub knees: f32,
}
/// What they have eyes for: how much more than others, for whoever stands there, for whoever hangs next to them, for a machine at work, for what is over them, for the floor, for
/// their own hands; and for how many seconds at a time.
#[derive(Clone, Copy, Debug)]
pub struct Eyes {
    pub you: f32,
    pub next: f32,
    pub work: f32,
    pub up: f32,
    pub down: f32,
    pub hands: f32,
    pub secs: [f32; 2],
}
/// How they stand, on top of how their class was taught to.
#[derive(Clone, Copy, Debug)]
pub struct Stands {
    pub hips: [f32; 3],
    pub back: [f32; 3],
    pub head: [f32; 3],
    pub up: f32,
    pub open: f32,
    pub toes: f32,
    /// arms with nothing to do: away from the side, ahead, bent, the wrist bent back, the fist closed (degrees)
    pub arms: [f32; 5],
    /// and how much of an ordinary fidget is in it, how much air, how far their weight goes over on to one leg: so many times what is usual
    pub fidget: f32,
    pub breath: f32,
    pub shift: f32,
    /// hands that were taught where to be when nobody wants them (one over the other, at an apron): how much of that there is in it
    pub folds: f32,
}
/// How the current leaves them: how much later than usual the knees, the waist, the arms, the neck and the eyes go, seconds; and how they are in the end, on top of what their class is.
#[derive(Clone, Copy, Debug)]
pub struct Dark {
    pub late: [f32; 5],
    /// how much longer each of them takes over it: so many times
    pub slow: f32,
    pub back: [f32; 3],
    pub head: [f32; 3],
}

/// One model.
#[derive(Clone, Copy)]
pub struct Habit {
    pub id: &'static str,
    /// how long whatever they do goes on, how long they rest from it, and how fast whatever goes to and fro does: so many times what is usual in their class
    pub pace: [f32; 3],
    /// how far they go in it: the trunk, and the limbs
    pub size: [f32; 2],
    /// what they would rather do, and what they would not: so many times as likely
    pub does: &'static [(Effort, f32)],
    pub hangs: Hangs,
    /// how still they are when they are still: 0 as anybody .. 1 not a breath
    pub still: f32,
    pub eyes: Eyes,
    pub fear: Fear,
    /// sway, bounce, stride, swing, width
    pub walk: [f32; 5],
    pub stands: Stands,
    /// what they do with nothing to do, each with how likely it is and how long it goes on; none: what their class does
    pub idles: &'static [(Act, f32, f32)],
    /// from one blink to the next, how long one takes, and how many come together: so many times what is usual
    pub blink: [f32; 3],
    pub dark: Dark,
    /// how soon the frame hangs still that they hang in, and how hard it is jolted by them
    pub frame: [f32; 2],
    /// how often they do what only they do, against how often others do that; and after how many seconds they have run down, if they are of those that do
    pub often: f32,
    pub winds: f32,
    /// something is just about to happen: do they begin with it then?
    pub sees_it_coming: bool,
    /// there is a skirt on them that is a part of their body, and does not give: whatever is under it goes no further than under one of cloth, and they kneel up in it and do not sit on their heels
    pub skirted: bool,
    pub own: fn(&mut Own),
}
impl Habit {
    /// How somebody lies who has been put down on something flat, by a throw of 0 .. 1: 0 on their back, -1 on their left side, 1 on their right. On their side are those who would like to be
    /// smaller than they are.
    pub fn lies(&self, dice: f32) -> f32 {
        if !matches!(self.fear, Fear::Shakes | Fear::Pleads) || dice > 0.7 { 0.0 } else if dice < 0.35 { -1.0 } else { 1.0 }
    }
    /// The seat of whoever lies like that, with their feet ahead (-z), on something whose top is at nought. `tall`: against somebody of the usual height.
    pub fn laid(side: f32, tall: f32) -> Affine3A {
        Affine3A::from_translation(Vec3::Y * (0.13 + 0.05 * tall * side.abs())) * Affine3A::from_quat(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_y(1.36 * side))
    }
}

/// Nothing out of the ordinary, about how they hang.
pub(super) const EASY: Hangs = Hangs { hips: [0.0; 3], back: [0.0; 3], head: [0.0; 3], up: [0.0; 2], ahead: 0.0, fist: [0.0; 2], wrist: [[0.0; 3]; 2], feet: 0.0, knees: 0.0 };
pub const SEES: Eyes = Eyes { you: 1.0, next: 1.0, work: 1.0, up: 1.0, down: 1.0, hands: 1.0, secs: [1.1, 4.6] };
pub(super) const UPRIGHT: Stands = Stands { hips: [0.0; 3], back: [0.0; 3], head: [0.0; 3], up: 0.0, open: 0.0, toes: 0.0, arms: [0.0; 5], fidget: 1.0, breath: 1.0, shift: 1.0, folds: 1.0 };
pub(super) const OUT: Dark = Dark { late: [0.0; 5], slow: 1.0, back: [0.0; 3], head: [0.0; 3] };
/// As the class has it, in everything.
pub(super) const AS: Habit = Habit {
    id: "", pace: [1.0; 3], size: [1.0; 2], does: &[], hangs: EASY, still: 0.0, eyes: SEES, fear: Fear::Usual, walk: [1.0; 5], stands: UPRIGHT, idles: &[], blink: [1.0; 3], dark: OUT, frame: [1.0; 2], often: 1.0, winds: 0.0, sees_it_coming: false, skirted: false, own: nothing,
};
fn nothing(_: &mut Own) {}

/// Every row there is, by class.
fn rows(c: Class) -> &'static [Habit] {
    match c { Class::Basic => basic::ROWS, Class::Fembot => fembot::ROWS, Class::Nandroid => nandroid::ROWS, Class::Labor => labour::ROWS, Class::Misc => service::ROWS }
}

/// What is known of each model, by class and by its place in the book: its row, and how it stands and walks because of that.
struct Known { habit: &'static Habit, bearing: Bearing }
fn known(c: Class, model: u8) -> &'static Known {
    static ALL: OnceLock<[Vec<Known>; 5]> = OnceLock::new();
    let v = &ALL.get_or_init(|| {
        Class::ALL.map(|c| {
            book::models(c).iter().map(|m| {
                let habit = rows(c).iter().find(|h| h.id == m.id).unwrap_or(&AS);
                Known { habit, bearing: borne(&BEARINGS[c as usize], habit) }
            }).collect()
        })
    })[c as usize];
    &v[model as usize % v.len()]
}
/// The row of a model.
pub fn habit(c: Class, model: u8) -> &'static Habit {
    known(c, model).habit
}
/// How somebody holds themselves: as their class was taught to, but for what this one does otherwise.
pub(super) fn bearing(m: &Make) -> &'static Bearing {
    &known(m.class, m.model).bearing
}
fn borne(b: &Bearing, h: &Habit) -> Bearing {
    let s = &h.stands;
    let add = |a: [f32; 3], b: [f32; 3]| [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
    let mut q = *b;
    for n in 0..5 { q.walk[n] *= h.walk[n]; q.arms[n] += s.arms[n]; }
    // (whoever was made to step equally has nothing there that could be more or less)
    if h.walk[0] != 1.0 { q.walk[0] = b.walk[0].max(0.22) * h.walk[0]; }
    (q.tip, q.back, q.head) = (add(b.tip, s.hips), add(b.back, s.back), add(b.head, s.head));
    (q.shrug, q.open, q.toes) = (b.shrug + s.up, b.open + s.open, (b.toes + s.toes).max(0.0));
    (q.fidget, q.breath, q.shift) = (b.fidget * s.fidget, b.breath * s.breath, b.shift * s.shift);
    q.arms[4] = q.arms[4].clamp(0.0, 88.0);
    for n in 0..3 { q.blink[n] *= h.blink[n]; }
    q
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every model that the works have drawn does something that is its own, nobody has two rows, and there is no row for anybody who does not exist.
    #[test]
    fn nobody_is_forgotten_and_nobody_is_in_it_twice() {
        let mut n = 0;
        for c in Class::ALL {
            let v = rows(c);
            for m in book::models(c) {
                assert_eq!(v.iter().filter(|h| h.id == m.id).count(), 1, "how does a {} go about it?", m.name);
                n += 1;
            }
            for h in v { assert!(book::models(c).iter().any(|m| m.id == h.id), "there is no {:?} called {}", c, h.id); }
        }
        assert!(n >= 103, "{n}");
    }
    /// By the first of every class one can tell the class: it stands and walks and fights as that does, and only what it does by itself is its own.
    #[test]
    fn the_first_of_a_class_is_as_its_class_is() {
        for c in Class::ALL {
            let h = habit(c, 0);
            assert!(h.pace == AS.pace && h.size == AS.size && h.does.is_empty() && h.walk == AS.walk && h.idles.is_empty() && h.blink == AS.blink && h.still == 0.0 && h.frame == AS.frame && h.fear == Fear::Usual, "{}", h.id);
            assert!(format!("{:?}{:?}{:?}{:?}", h.hangs, h.eyes, h.stands, h.dark) == format!("{EASY:?}{SEES:?}{UPRIGHT:?}{OUT:?}"), "{}", h.id);
        }
    }
    /// A row changes something, and nothing beyond what a body like that can do.
    #[test]
    fn rows_are_within_reason() {
        for c in Class::ALL {
            for (n, h) in rows(c).iter().enumerate() {
                let near = |v: &[f32], lo: f32, hi: f32| v.iter().all(|x| (lo..=hi).contains(x));
                assert!(near(&h.pace, 0.25, 3.0) && near(&h.size, 0.3, 1.6) && near(&h.walk, 0.0, 3.0) && near(&h.blink, 0.0, 30.0) && near(&h.frame, 0.0, 6.0) && near(&[h.still], 0.0, 1.0) && near(&[h.often], 0.2, 3.0), "{}", h.id);
                assert!(near(&h.hangs.back, -20.0, 24.0) && near(&h.hangs.head, -38.0, 38.0) && near(&h.hangs.up, -12.0, 16.0) && near(&h.hangs.fist, -0.4, 0.8), "{}", h.id);
                assert!(h.idles.iter().all(|(_, w, s)| *w > 0.0 && *s > 1.0) && (h.idles.is_empty() || h.idles[0].0 == Act::None), "{}: the first thing it does with nothing to do is nothing", h.id);
                assert!(h.eyes.secs[0] >= 0.3 && h.eyes.secs[1] > h.eyes.secs[0], "{}", h.id);
                let plain = h.pace == AS.pace && h.walk == AS.walk && h.idles.is_empty() && format!("{:?}", h.stands) == format!("{UPRIGHT:?}");
                assert!(n == 0 || !plain, "{} is as its class is", h.id);
            }
        }
    }
}
