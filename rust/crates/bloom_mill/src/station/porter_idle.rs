//! What the porter and the magpie do by themselves, and how that gives way to a job.
//!
//! An act is written as a job is, and a part that it has said to be its own (`Score::mine`: a finger, a wing, the needle of the balance) comes out of it whole, with the way it is at rest
//! already in it. So one cannot lay an act over the habit as a difference while a job begins: that would be at rest twice. Here the whole machine is worked out both ways, at rest and
//! busy with its own affairs, and goes over from the one to the other.

use super::*;
use crate::rig::{Heeds, Reach, Rests, Spot, Way};

/// One thing after another (`act`), and what it does when somebody comes near (`notice`): as long as nobody asks anything of it. When there is work it lets go of that within a second, and
/// takes it up again once they have gone. Call it when the habit has said how everything is at rest, for that is what it goes back to.
#[allow(clippy::too_many_arguments)]
pub fn plays(rig: &Rig, s: &Spec, p: &mut Pose, n: &Now, id: &str, secs: f32, act: &dyn Fn(&mut Score, u64), notice: &dyn Fn(&mut Score)) {
    let k = idle(n);
    if k <= 0.0 { return; }
    let plays = |p: &mut Pose| { idle::acts(rig, s, p, n, id, secs, act); idle::notices(rig, s, p, n, id, notice); };
    if k >= 1.0 { plays(p); return; }
    // (how it would be if nobody asked anything of it, and as much of that as is left)
    let mut q = p.clone();
    plays(&mut q);
    for i in 0..q.slide.len() {
        p.slide[i] = p.slide[i].lerp(q.slide[i], k);
        p.turn[i] = p.turn[i].slerp(q.turn[i], k);
        p.grow[i] = p.grow[i].lerp(q.grow[i], k);
        p.heat[i] += (q.heat[i] - p.heat[i]) * k;
    }
    for (l, v) in p.lamp.iter_mut().zip(&q.lamp) { *l += (v - *l) * k; }
    for (i, r) in q.reach.iter().enumerate() {
        let Some(r) = r else { continue };
        // (an arm the job has no use for goes back to where it hangs)
        let a = &rig.arms[i];
        let (on, x) = (rig.bones[a.foot as usize].on, rig.bones[a.foot as usize].rest);
        let (at, way) = (Spot::On(on, x.transform_point3(a.home.0)), Way::With(on, x.transform_vector3(a.home.1)));
        let hangs = Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 0.0, open: 0.4, shake: Vec3::ZERO };
        p.was[i] = Some((p.reach[i].unwrap_or(hangs), 1.0 - k));
        p.reach[i] = Some(*r);
    }
    for (c, o) in p.cords.iter_mut().zip(&q.cords) {
        if let Some(l) = o.long { c.long = Some(c.long.map_or(l, |w| w + (l - w) * k)); }
        c.live += (o.live - c.live) * k;
        if o.wave[1] != 0.0 { c.wave = [o.wave[0], o.wave[1] * k]; }
    }
    // (what hung on nothing, or on somebody, comes home from there)
    for r in q.rides {
        let was = p.rides.iter().find(|w| w.0 == r.0).map(|w| w.1).unwrap_or_else(|| {
            let b = &rig.bones[r.0 as usize];
            let (_, turn, at) = b.rest.to_scale_rotation_translation();
            let still = (Spot::On(b.on, at), turn);
            Rests { from: still, to: still, mix: 1.0, arc: Vec3::ZERO, grow: 1.0 }
        });
        p.rides.retain(|w| w.0 != r.0);
        p.rode.push((r.0, was, 1.0 - k));
        p.rides.push(r);
    }
    let had = p.heeds.len();
    p.heeds.extend(q.heeds.into_iter().skip(had).map(|h| Heeds { much: h.much * k, ..h }));
    p.says = q.says;
}
