//! What a station does while nobody asks anything of it, and how it knows that somebody is there.
//!
//! Idle hands are as much to write as busy ones, so they are written in the same way: an *act* is a small score of some seconds, a new one each time out of a number, one after
//! another for as long as there is power ([`acts`]). An arm goes over from an act into a job and back again by itself (`Score::pose`); a part that both of them move is said to be the
//! job's (`Score::mine`). An act begins and ends with everything at home, and is no longer than its turn.
//!
//! Whoever stands nearest is a part of the machine: its bone `you` is where they have their eyes, wherever they go ([`build`], [`knows`]), so that any hand can point there, in an act
//! or in the middle of a job (`Way::To(Spot::On(rig.bone("you"), ..))`). `you.near` is the same place, but never further out than hands may go. What a station does when somebody comes is
//! a score as well, whose clock is how long they have been there ([`notices`]).

use super::*;
use crate::kit::P3;
use glam::Quat;
use std::cell::RefCell;
use std::rc::Rc;

/// Where one thinks that somebody stands, as long as nobody does.
const NOBODY: P3 = [0.3, 1.62, -4.4];

/// Call it first in `build`: hands can only look at what was made before them.
pub fn build(k: &mut Bench) {
    k.bone("you", NOBODY);
    k.bone("you.near", NOBODY);
}
/// Call it first in the habit. `room`: how far to the left, down and forward hands may go, and how far to the right, up and back.
pub fn knows(rig: &Rig, p: &mut Pose, n: &Now, room: [P3; 2]) {
    let at = n.eyes.unwrap_or(NOBODY.into());
    p.slide(rig.bone("you"), at - Vec3::from(NOBODY));
    p.slide(rig.bone("you.near"), at.clamp(room[0].into(), room[1].into()) - Vec3::from(NOBODY));
}

thread_local! { static WRITTEN: RefCell<Vec<(u64, Rc<Score>)>> = const { RefCell::new(vec![]) }; }
/// What was written once is not written again as long as it is wanted.
fn written(key: u64, write: impl FnOnce() -> Score) -> Rc<Score> {
    WRITTEN.with(|w| {
        let mut w = w.borrow_mut();
        if let Some(s) = w.iter().find(|s| s.0 == key) { return s.1.clone(); }
        if w.len() > 60 { w.drain(..30); }
        let s = Rc::new(write());
        w.push((key, s.clone()));
        s
    })
}
/// An act that is on just now, by its number, for whoever listens to it (`Pose::says`).
pub fn act(key: u64) -> Option<Rc<Score>> {
    WRITTEN.with(|w| w.borrow().iter().find(|s| s.0 == key).map(|s| s.1.clone()))
}
fn key(id: &str, s: &Spec, more: [u64; 2]) -> u64 {
    let k = id.bytes().fold(more[0], |h, c| crate::dice::mix(h ^ c as u64));
    crate::dice::mix(k ^ more[1] << 20 ^ (s.house as u64) << 8 ^ s.variant as u64 ^ (s.long.to_bits() as u64) << 24)
}

/// One act after another, each `secs` long; `write` is told the how manieth it is. They go on under a job as well, for arms and parts the job leaves alone.
pub fn acts(rig: &Rig, s: &Spec, p: &mut Pose, n: &Now, id: &str, secs: f32, write: &dyn Fn(&mut Score, u64)) {
    // (two of a kind are not at the same thing)
    let t = n.run + (n.seed % 97) as f32 * 1.7;
    let i = (t / secs).floor().max(0.0) as u64;
    let seed = crate::dice::mix(n.seed as u64 ^ i << 17);
    let k = key(id, s, [seed, 1]);
    let act = written(k, || { let mut q = Score::new(rig, seed); write(&mut q, i); q.end(0.0); q.done() });
    act.pose(p, t - i as f32 * secs);
    p.says.push((k, t - i as f32 * secs));
}
/// What it does when somebody comes near, or looks on, laid over everything else. The clock of it is how long they have been there; once they go, it lets go of it.
pub fn notices(rig: &Rig, s: &Spec, p: &mut Pose, n: &Now, id: &str, write: &dyn Fn(&mut Score)) {
    let near = n.clocks.near.max(n.clocks.stare);
    let k = since(near, 0.45, 1.1);
    if k <= 0.0 { return; }
    let number = key(id, s, [n.seed as u64, 2]);
    let act = written(number, || { let mut q = Score::new(rig, n.seed as u64 ^ 77); write(&mut q); q.done() });
    // (whoever has been there for long is looked at in the way one has got used to: to the last second but one of it, back to the second, and so on, for if it began
    // anew every arm would jump. And whoever goes is let go of from where it has got to)
    let there = if near >= 0.0 { near } else if n.clocks.stood > 0.0 { n.clocks.stood } else { 2.0 };
    let last = (act.long - 1.0).max(3.0);
    let t = if there < last { there } else { let u = ((there - last) / (last - 2.0)).rem_euclid(2.0); if u < 1.0 { last - u * (last - 2.0) } else { 2.0 + (u - 1.0) * (last - 2.0) } };
    let mut q = rig.still();
    (q.now, q.rate) = (p.now, p.rate);
    act.pose(&mut q, t.min(act.long - 0.95));
    if near >= 0.0 { p.says.push((number, t)); }
    for i in 0..q.slide.len() {
        p.slide[i] += q.slide[i] * k;
        p.turn[i] = Quat::IDENTITY.slerp(q.turn[i], k) * p.turn[i];
        p.grow[i] *= Vec3::ONE.lerp(q.grow[i], k);
        p.heat[i] = p.heat[i].max(q.heat[i] * k);
    }
    for (l, v) in p.lamp.iter_mut().zip(&q.lamp) { *l *= 1.0 + (v - 1.0) * k; }
    for (i, r) in q.reach.iter().enumerate() {
        let Some(r) = r else { continue };
        // (an arm that was about nothing comes from where it hangs)
        let a = &rig.arms[i];
        let (on, x) = (rig.bones[a.foot as usize].on, rig.bones[a.foot as usize].rest);
        let (at, way) = (crate::rig::Spot::On(on, x.transform_point3(a.home.0)), crate::rig::Way::With(on, x.transform_vector3(a.home.1)));
        let was = p.reach[i].unwrap_or(crate::rig::Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 0.0, open: 0.4, shake: Vec3::ZERO });
        p.reach[i] = Some(*r);
        p.was[i] = (k < 1.0).then_some((was, 1.0 - k));
    }
    for (c, o) in p.cords.iter_mut().zip(&q.cords) {
        if let Some(l) = o.long { c.long = Some(c.long.map_or(l, |w| w + (l - w) * k)); }
        c.live = c.live.max(o.live * k);
        if o.wave[1] != 0.0 { c.wave = [o.wave[0], o.wave[1] * k]; }
    }
    for r in q.rides {
        // (and a part that was where it was made goes over from there)
        let was = p.rides.iter().find(|w| w.0 == r.0).map(|w| w.1).unwrap_or_else(|| { let b = &rig.bones[r.0 as usize]; let (_, turn, at) = b.rest.to_scale_rotation_translation(); let s = (crate::rig::Spot::On(b.on, at), turn); crate::rig::Rests { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, grow: 1.0 } });
        p.rides.retain(|w| w.0 != r.0);
        p.rode.retain(|w| w.0 != r.0);
        if k < 1.0 { p.rode.push((r.0, was, 1.0 - k)); }
        p.rides.push(r);
    }
}
