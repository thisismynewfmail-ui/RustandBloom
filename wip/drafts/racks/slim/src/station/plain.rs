//! What a station does that has not been given a way of its own yet: a plinth with its name on it; whoever comes, comes; what is owed to them is done, one thing
//! after another; and they go. So the works runs from the first day, whichever of its machines are finished.

use super::*;
use crate::body::{Part, J};
use crate::kit::F;
use crate::rig::Spot;
use crate::score::{Deed, Dof, Ease, Voice};
use crate::stuff as S;
use glam::Quat;

/// How they come in and go out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door { Dock, Robin, Own }

/// Something that is owed, at such a share of the time it takes.
#[derive(Clone, Copy, Debug)]
pub enum Owed {
    Do(f32, Deed),
    /// all the limbs there are come off, and leave by the first way out for things
    Limbs(f32),
    /// the head comes off, and leaves by such a way
    Head(f32, u8),
}

pub fn build(k: &mut Bench, s: &Spec, name: &str, room: [f32; 3], door: Door) {
    let (w, d) = ((room[0] * 0.7).min(4.4), (room[2 - 1] * 0.45).min(2.4));
    k.stand([0.0, 0.0, 0.9], [w, 0.30, d], S::PLATE_DARK).band(F::Sides, 0.05, 0.10, S::HAZARD);
    k.stand([0.0, 0.30, 0.9 + d * 0.35], [w * 0.8, 1.6, 0.3], S::PLATE_RUST).panel(F::Front, 0.08).sign(F::Front, &name.to_uppercase(), 2, 0xC9A227);
    k.block([0.0, 0.0, 0.9], [w, 1.9, d]);
    for i in 1..4 { k.socket(&format!("out.{i}"), [-1.2 + 0.8 * i as f32, 0.6, 0.9 + d * 0.5], [0.0, 0.0, 1.0]); }
    match door {
        Door::Dock => dock::build(k, s),
        Door::Robin => robin::build(k, s, [0.0, 0.95, 0.30]),
        Door::Own => {
            k.socket("in", [2.4, 0.10, -0.4], [-1.0, 0.0, 0.0]);
            k.socket("out.0", [-2.4, 0.10, -0.4], [-1.0, 0.0, 0.0]);
        }
    }
}
pub fn habit(rig: &Rig, p: &mut Pose, n: &Now, door: Door) {
    match door { Door::Dock => dock::habit(rig, p, n), Door::Robin => robin::habit(rig, p, n), Door::Own => {} }
}
pub fn score(rig: &Rig, j: &Job, door: Door, secs: f32, owed: &[Owed]) -> Score {
    let mut s = Score::new(rig, j.seed);
    let somebody = j.has != 0;
    // ---- in they come
    let t = match door {
        _ if !somebody => 0.5,
        Door::Dock => { let d = dock::Dock::of(rig); let t = d.comes(&mut s, rig, j); d.lowers(&mut s, t + 0.2, 2.2, dock::DROP) }
        Door::Robin => robin::Robin::of(rig).comes(&mut s, rig, j),
        Door::Own => {
            let high = if j.has & Part::Torso.bit() != 0 { j.tall * 0.47 } else { 0.4 };
            let at = |n: &str| rig.at(n).off([0.0, high, 0.0]);
            s.seat(0, 0.0, 0.0, at("in"), Quat::IDENTITY, Ease::Line);
            s.fight(0, 0.0, 0.1, j.fight);
            s.seat(0, 0.0, 1.5, Spot::at([0.0, high + 0.1, -0.8]), Quat::IDENTITY, Ease::Soft)
        }
    };
    if j.awake && somebody { s.say(t, Voice::Victim, "here"); }
    // ---- and what is owed to them
    let mut end = t + secs;
    for o in owed {
        match *o {
            Owed::Do(k, d) => s.deed(t + secs * k, d),
            Owed::Limbs(k) => for (i, p) in Part::LIMBS.into_iter().filter(|p| j.has & p.bit() != 0).enumerate() {
                let g = s.thing(Spot::Limb(p.root(), Vec3::ZERO), Quat::IDENTITY);
                let at = t + secs * k + i as f32 * 0.8;
                s.deed(at, Deed::Off(p, g));
                let q = s.lay(g, at, 0.9, rig.at("out.1"), Quat::IDENTITY, Ease::Drop, [0.0, 0.2, 0.0]);
                s.deed(q, Deed::Out(g, 1));
                end = f32::max(end, q + 0.2);
            },
            Owed::Head(k, way) => if j.has & Part::Head.bit() != 0 && j.has & Part::Torso.bit() != 0 {
                let g = s.thing(Spot::Limb(J::Neck, Vec3::ZERO), Quat::IDENTITY);
                let at = t + secs * k;
                s.deed(at, Deed::Off(Part::Head, g));
                let q = s.lay(g, at, 1.2, rig.at(["out.1", "out.1", "out.2"][way.min(2) as usize]), Quat::IDENTITY, Ease::Soft, [0.0, 0.5, 0.0]);
                s.deed(q, Deed::Out(g, way));
                end = f32::max(end, q + 0.2);
            },
        }
    }
    let kept = s.cues.iter().any(|c| c.what == What::Deed(Deed::Keep));
    let through = s.cues.iter().any(|c| matches!(c.what, What::Deed(Deed::Pass(_) | Deed::Crush(1.0) | Deed::Shred(1.0) | Deed::Melt(1.0))));
    // ---- out they go
    match door {
        _ if !somebody || kept => s.end(end),
        Door::Dock if through => { dock::Dock::of(rig).sends_off(&mut s, end); if !s.cues.iter().any(|c| matches!(c.what, What::Deed(Deed::Pass(_)))) { s.deed(end + 1.0, Deed::Pass(1)); } s.end(end + 2.5) }
        Door::Dock => { dock::Dock::of(rig).goes(&mut s, end); }
        Door::Robin => { robin::Robin::of(rig).goes(&mut s, end); }
        Door::Own if through => s.end(end),
        Door::Own => { let high = if j.has & Part::Torso.bit() != 0 { j.tall * 0.47 } else { 0.4 }; let q = s.seat(0, end, 1.5, rig.at("out.0").off([0.0, high, 0.0]), Quat::IDENTITY, Ease::Soft); s.deed(q, Deed::Pass(j.kind)); s.end(q + 0.05) }
    }
    let _ = Dof::X;
    s.done()
}
use crate::score::What;

