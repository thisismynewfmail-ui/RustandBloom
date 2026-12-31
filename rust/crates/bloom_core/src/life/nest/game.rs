//! What they do up in the loft when they are bored: one of those who have been closed into a ball is taken out of the bin and rolled from one to the other.
//!
//! Nobody has told them any rules. It goes on for as long as there are two of them at it ([`Duty::Play`](super::Duty), [`Nest::ring`]): whoever has her before its feet turns her about, and gives her a push towards one of the others; and when there are
//! fewer than two, or she is wanted somewhere, she is rolled back to where she lay. She feels every turn of it and says so.
//!
//! She rolls as a wheel does and not as a ball might, with her face to the side: so whoever stands about sees it go round.

use super::{At, Form, Nest};
use crate::civ::own::nest::numbers::LOFT;
use crate::civ::own::nest::plan;
use crate::life::live::{dir_of, wrap, yaw_of};
use crate::life::person::Id;
use crate::rng::Rng;
use glam::{Affine3A, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// How large a ball is, from its middle; and how high over her soles that middle is.
const ROUND: f32 = 0.52;
const MIDDLE: f32 = 0.92;
/// From that seat on they lie up there in the bins; the others lie in the cradles beside the lathe, for whoever fetches them.
const BINS: u16 = 12;
/// Where they stand round, and how far from the middle of that she lies before somebody's feet.
pub const RING: Vec3 = Vec3::new(16.4, LOFT as f32 + 1.0, 44.6);
const NEAR: f32 = 2.15;

/// A game that is going on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Game {
    pub who: Id,
    /// where she belongs
    pub seat: u16,
    /// the middle of the ball, from there to there
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// before whom she lies, and to whom she goes next
    pub at: u8,
    pub next: u8,
    /// how long she lies there yet, seconds; how far she has got then, 0 .. 1; and how long that takes
    pub rests: f32,
    pub done: f32,
    pub long: f32,
    /// which way her face looks, and how far round she was when she was pushed
    pub yaw: f32,
    pub roll: f32,
    /// it is over: she goes back
    pub home: bool,
}

/// Before the feet of whoever has that place in the ring.
pub fn before(k: u8) -> Vec3 {
    let a = k as f32 / 5.0 * TAU;
    RING + Vec3::new(a.sin() * NEAR, ROUND, a.cos() * NEAR)
}
/// Where the middle of her is in the bin, which way she looks there, and how far she leans.
fn in_the_bin(seat: u16, who: Id, time: f64) -> Option<(Vec3, f32, f32)> {
    let m = *plan().seats(Form::Balled).get(seat as usize)? * super::held::sits_in(Form::Balled, who, seat, time).0;
    let (_, q, _) = m.to_scale_rotation_translation();
    let f = q * Vec3::NEG_Z;
    let yaw = yaw_of(f.with_y(0.0));
    let r = Quat::from_rotation_y(-yaw) * q;
    Some((m.transform_point3(Vec3::Y * MIDDLE), yaw, 2.0 * r.z.atan2(r.w)))
}

impl Game {
    /// From where she lies to there, after so many seconds: she is turned about first, so that she rolls the way she is to go.
    fn towards(&mut self, to: Vec3, rests: f32) {
        self.to = to.to_array();
        let d = (to - Vec3::from(self.from)).with_y(0.0).length();
        (self.rests, self.done, self.long) = (rests, 0.0, (d / 1.7).max(0.5));
    }
    fn way(&self) -> Vec3 {
        (Vec3::from(self.to) - Vec3::from(self.from)).with_y(0.0)
    }
    /// Which way she is to look, to go that way: to one side or to the other, whichever is nearer.
    fn faces(&self) -> f32 {
        let side = yaw_of(Vec3::Y.cross(self.way().normalize_or(Vec3::Z)));
        if wrap(side - self.yaw).abs() < PI * 0.5 { side } else { wrap(side + PI) }
    }
    /// How far round she goes on the way there.
    fn turns(&self) -> f32 {
        let w = self.way();
        w.length() / ROUND * Vec3::Y.cross(w.normalize_or(Vec3::Z)).dot(-dir_of(self.yaw)).signum()
    }
    /// The middle of the ball, which way she looks, and how far round she is, so many seconds from now.
    pub fn now(&self, ahead: f32) -> (Vec3, f32, f32) {
        let k = if self.rests > 0.0 { 0.0 } else { (self.done + ahead / self.long.max(0.1)).clamp(0.0, 1.0) };
        // (she is pushed, and gets slower)
        let k = 1.0 - (1.0 - k).powf(1.7);
        let (a, b) = (Vec3::from(self.from), Vec3::from(self.to));
        let hop = if (a.y - b.y).abs() > 0.1 { (k * PI).sin() * 0.5 } else { 0.0 };
        (a.lerp(b, k) + Vec3::Y * hop, self.yaw, self.roll + self.turns() * k)
    }
}

impl Nest {
    /// Is she wanted for something else?
    fn is_wanted(&self, id: Id) -> bool {
        self.called(id) || self.bearers.iter().any(|b| b.job.is_some_and(|j| j.who == id)) || self.held.get(&id).is_some_and(|h| h.out)
    }
    /// Once a step.
    pub(super) fn plays(&mut self, dt: f32, r: &mut Rng) {
        let Some(mut g) = self.game else {
            if self.ring.len() < 2 || !r.chance((dt * 0.22).min(1.0)) { return }
            let v: Vec<(Id, u16)> = self.held.iter().filter_map(|(id, h)| match h.at { At::Seat(Form::Balled, n) if n >= BINS && !self.is_wanted(*id) => Some((*id, n)), _ => None }).collect();
            if v.is_empty() { return }
            let ((who, seat), next) = (*r.pick(&v), *r.pick(&self.ring));
            let Some((from, yaw, roll)) = in_the_bin(seat, who, self.time) else { return };
            let mut g = Game { who, seat, from: from.to_array(), at: next, next, yaw, roll, ..Default::default() };
            g.towards(before(next), 1.6);
            self.game = Some(g);
            return;
        };
        if self.held.get(&g.who).map(|h| h.at) != Some(At::Seat(Form::Balled, g.seat)) { self.game = None; return }
        if g.rests > 0.0 {
            g.rests -= dt;
            // ---- turned about, before she is pushed
            g.yaw = wrap(g.yaw + wrap(g.faces() - g.yaw).clamp(-3.2 * dt, 3.2 * dt));
            if g.rests <= 0.0 {
                g.yaw = g.faces();
                // (whoever was to have her may have gone)
                if !g.home && !self.ring.contains(&g.next) { self.goes_on(&mut g, 0.3, r); }
            }
        } else if g.done < 1.0 {
            g.done = (g.done + dt / g.long.max(0.1)).min(1.0);
            if g.done >= 1.0 {
                let (p, yaw, roll) = g.now(0.0);
                (g.from, g.yaw, g.roll, g.at) = (p.to_array(), yaw, wrap(roll), g.next);
                if !g.home { let secs = r.range(1.1, 3.4); self.goes_on(&mut g, secs, r); }
            }
        } else {
            // ---- back where she was, and she comes to lie as she lay
            let Some((at, yaw, roll)) = in_the_bin(g.seat, g.who, self.time) else { self.game = None; return };
            (g.from, g.to) = (at.to_array(), at.to_array());
            g.yaw = wrap(g.yaw + wrap(yaw - g.yaw).clamp(-2.4 * dt, 2.4 * dt));
            g.roll = wrap(g.roll + wrap(roll - g.roll).clamp(-2.4 * dt, 2.4 * dt));
            if wrap(yaw - g.yaw).abs() < 0.03 && wrap(roll - g.roll).abs() < 0.03 { self.game = None; return }
        }
        self.game = Some(g);
    }
    /// To one of the others, or back.
    fn goes_on(&self, g: &mut Game, secs: f32, r: &mut Rng) {
        let others: Vec<u8> = self.ring.iter().copied().filter(|k| *k != g.at).collect();
        if others.is_empty() || self.is_wanted(g.who) {
            g.home = true;
            if let Some((p, ..)) = in_the_bin(g.seat, g.who, self.time) { g.towards(p, secs.min(1.0)); }
            return;
        }
        g.next = *r.pick(&others);
        g.towards(before(g.next), secs);
    }
    /// Where she is who is being rolled about, if that is she: in the nest's own room, so many seconds from now.
    pub(super) fn rolled(&self, id: Id, ahead: f32) -> Option<Affine3A> {
        let g = self.game.as_ref().filter(|g| g.who == id)?;
        let (p, yaw, roll) = g.now(ahead);
        Some(Affine3A::from_translation(p) * Affine3A::from_quat(Quat::from_rotation_y(yaw) * Quat::from_rotation_z(roll)) * Affine3A::from_translation(Vec3::Y * -MIDDLE))
    }
}
