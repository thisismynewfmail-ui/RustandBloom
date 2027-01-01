//! Ropes, chains, and whoever is on the end of them.

use super::live::*;
use super::med::Part;
use super::person::Id;
use super::stage::*;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::world::chunk::Reader;
use crate::world::block::passable;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What a rope is made fast to.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum End { At(Vec3), Body(Id, Part) }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rope {
    pub id: u32,
    pub ends: [End; 2],
    pub len: f32,
    pub chain: bool,
    pub pts: Vec<Vec3>,
    #[serde(skip)]
    was: Vec<Vec3>,
    /// how hard it is pulled, 0 slack .. 1 a body's weight and more
    #[serde(skip)]
    pub strain: f32,
}

/// Where on a body a rope holds, up from the soles.
fn hold_on(a: &Live, p: Part) -> Vec3 {
    let up = a.bound == Bound::Hung && a.stance == Stance::Hang;
    let k = match p {
        Part::HandL | Part::HandR | Part::ForeArmL | Part::ForeArmR => if up { 1.20 } else { 0.48 },
        Part::FootL | Part::FootR | Part::ShinL | Part::ShinR => 0.08,
        Part::Chest | Part::UpArmL | Part::UpArmR => 0.72,
        _ => 0.56,
    };
    a.pos + Vec3::Y * a.tall * k
}

impl Rope {
    /// The two tails from its end to the wrists of whoever hangs from it.
    pub fn tails(&self, st: &Stage) -> Vec<[Vec3; 2]> {
        let mut v = vec![];
        for e in &self.ends {
            let End::Body(id, p) = e else { continue };
            let Some(a) = st.get(*id).filter(|a| a.bound == Bound::Hung && a.stance == Stance::Hang) else { continue };
            let (from, turn) = (hold_on(a, *p), glam::Quat::from_rotation_y(a.yaw));
            for side in [-1.0f32, 1.0] {
                v.push([from, a.pos + turn * (Vec3::from(crate::anim::WRISTS_UP) * Vec3::new(side, 1.0, 1.0)) * a.tall]);
            }
        }
        v
    }
}

impl Stage {
    /// A rope or a chain from one to the other: its number, or 0 where it would go round somebody who is not grown. Nobody ties a child.
    pub fn tie(&mut self, a: End, b: End, len: f32, chain: bool) -> u32 {
        let clock = self.soc.clock;
        if [a, b].iter().any(|e| matches!(e, End::Body(i, _) if !self.soc.p(*i).adult(&clock))) {
            return 0;
        }
        self.next_thing += 1;
        let id = self.next_thing;
        let (p, q) = (self.end_at(a).unwrap_or_default(), self.end_at(b).unwrap_or_default());
        let len = len.max(0.3);
        let n = ((len / 0.22) as usize).clamp(4, 44);
        let pts: Vec<Vec3> = (0..=n).map(|i| p.lerp(q, i as f32 / n as f32)).collect();
        self.ropes.push(Rope { id, ends: [a, b], len, chain, was: pts.clone(), pts, strain: 0.0 });
        for e in [a, b] {
            if let End::Body(who, part) = e {
                let arms = matches!(part, Part::HandL | Part::HandR | Part::ForeArmL | Part::ForeArmR);
                if let Some(l) = self.get_mut(who) {
                    l.bound = if arms { Bound::Hung } else { Bound::Tied };
                    l.halt();
                }
            }
        }
        id
    }
    pub fn untie(&mut self, id: u32) {
        let Some(i) = self.ropes.iter().position(|r| r.id == id) else { return };
        let r = self.ropes.remove(i);
        for e in r.ends {
            if let End::Body(who, _) = e {
                let still = self.ropes.iter().any(|r| r.ends.iter().any(|e| matches!(e, End::Body(w, _) if *w == who)));
                if let Some(l) = self.get_mut(who).filter(|_| !still) {
                    l.bound = Bound::Free;
                    if l.stance == Stance::Hang {
                        l.stance = Stance::Stand;
                    }
                }
            }
        }
    }
    /// Whoever is on the other end of a rope that the player holds.
    pub(super) fn roped_to_you(&self) -> Vec<Id> {
        let me = super::person::PLAYER;
        self.ropes.iter().filter(|r| r.ends.iter().any(|e| matches!(e, End::Body(i, _) if *i == me))).flat_map(|r| r.ends.iter().filter_map(|e| match e { End::Body(i, _) if *i != me => Some(*i), _ => None })).collect()
    }
    /// They have all been set down somewhere else: every rope hangs between its ends again.
    pub(super) fn haul_in(&mut self) {
        let mut ropes = std::mem::take(&mut self.ropes);
        for r in &mut ropes {
            let (Some(a), Some(b)) = (self.end_at(r.ends[0]), self.end_at(r.ends[1])) else { continue };
            let n = (r.pts.len().max(2) - 1) as f32;
            r.pts.iter_mut().enumerate().for_each(|(i, p)| *p = a.lerp(b, i as f32 / n));
            r.was = r.pts.clone();
        }
        self.ropes = ropes;
    }

    fn end_at(&self, e: End) -> Option<Vec3> {
        match e {
            End::At(p) => Some(p),
            End::Body(id, _) if id == super::person::PLAYER => Some(self.you.pos + Vec3::Y * self.you.tall * 0.56),
            End::Body(id, p) => self.get(id).map(|a| hold_on(a, p)),
        }
    }

    /// One step for every rope: they swing, they go taut, and what they hold is held.
    pub fn swing_ropes(&mut self, dt: f32) {
        if self.ropes.is_empty() {
            return;
        }
        let mut ropes = std::mem::take(&mut self.ropes);
        let store = self.store.clone();
        let mut rd = Reader::new(&store);
        // a rope whose end has walked off the stage goes with them
        // (but one that was saved waits for its body to be back on it)
        ropes.retain(|r| r.ends.iter().all(|e| self.end_at(*e).is_some() || matches!(e, End::Body(id, _) if self.bonds.contains_key(id))));
        for r in &mut ropes {
            let (Some(a), Some(b)) = (self.end_at(r.ends[0]), self.end_at(r.ends[1])) else { continue };
            if r.was.len() != r.pts.len() {
                r.was = r.pts.clone();
            }
            // the bodies on it first: nothing goes further than the rope is long
            let over = (b - a).length() - r.len;
            r.strain = (r.strain * 0.8 + (over * 4.0).clamp(0.0, 1.0) * 0.2).clamp(0.0, 1.0);
            if over > 0.0 {
                let to = (a - b).normalize_or_zero();
                for (k, e) in r.ends.iter().enumerate() {
                    let End::Body(id, _) = *e else { continue };
                    let dir = if k == 1 { to } else { -to };
                    let both = r.ends.iter().all(|e| matches!(e, End::Body(..)));
                    let pull = over * if both { 0.5 } else { 1.0 };
                    if let Some(l) = self.get_mut(id) {
                        // give up whatever speed led away from the knot
                        let out = l.vel.dot(-dir);
                        if out > 0.0 {
                            l.vel += dir * out * 1.05;
                        }
                        let step = (dir * pull).clamp_length_max(0.5);
                        let to = l.pos + step;
                        let c = (to + Vec3::Y * l.tall * 0.5).floor().as_ivec3();
                        if passable(rd.get(c.x, c.y, c.z)) {
                            l.pos = to;
                        }
                    }
                }
            }
            let (a, b) = (self.end_at(r.ends[0]).unwrap_or(a), self.end_at(r.ends[1]).unwrap_or(b));
            let n = r.pts.len();
            let seg = r.len / (n - 1) as f32;
            let h = dt / 3.0;
            for _ in 0..3 {
                for i in 1..n - 1 {
                    let v = (r.pts[i] - r.was[i]) * 0.985;
                    r.was[i] = r.pts[i];
                    r.pts[i] += v + Vec3::NEG_Y * 9.8 * h * h;
                    let c = r.pts[i].floor().as_ivec3();
                    if !passable(rd.get(c.x, c.y, c.z)) {
                        // lies on whatever it has met
                        r.pts[i].y = (c.y + 1) as f32 + 0.02;
                        r.was[i] = r.was[i].lerp(r.pts[i], 0.6);
                    }
                }
                (r.pts[0], r.pts[n - 1]) = (a, b);
                for _ in 0..10 {
                    for i in 0..n - 1 {
                        let d = r.pts[i + 1] - r.pts[i];
                        let l = d.length().max(1e-4);
                        if l <= seg {
                            continue;
                        }
                        let c = d * ((l - seg) / l);
                        let (p, q) = (i == 0, i + 1 == n - 1);
                        match (p, q) {
                            (true, true) => {}
                            (true, _) => r.pts[i + 1] -= c,
                            (_, true) => r.pts[i] += c,
                            _ => {
                                r.pts[i] += c * 0.5;
                                r.pts[i + 1] -= c * 0.5;
                            }
                        }
                    }
                }
            }
        }
        // somebody clear of the ground hangs; somebody on it only strains
        for r in &ropes {
            for e in r.ends {
                let End::Body(id, part) = e else { continue };
                let Some(l) = self.get_mut(id) else { continue };
                if l.bound == Bound::Hung || !matches!(part, Part::HandL | Part::HandR) {
                    let off = !l.touch.ground && r.strain > 0.05;
                    if off && l.stance != Stance::Hang && l.bound == Bound::Hung {
                        l.stance = Stance::Hang;
                        l.act = Act::None;
                    } else if l.touch.ground && l.stance == Stance::Hang {
                        l.stance = Stance::Stand;
                    }
                }
                if r.strain > 0.05 {
                    l.feel("fear", 0.02);
                    l.feel("pain", 0.01 * r.strain);
                }
            }
        }
        self.ropes = ropes;
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::life::society::tests::world;
    use crate::world::block::*;
    use crate::world::chunk::{Column, Store};
    use std::sync::Arc;

    /// A level stone floor three columns square, under open sky.
    pub fn floor() -> Arc<Store> {
        let s = Store::default();
        for z in -2..=2 {
            for x in -2..=2 {
                let mut c = Column::empty(x, z);
                for i in 0..1024 {
                    c.set(i & 31, 63, i >> 5, STONE);
                }
                c.rebuild_top();
                s.insert(c);
            }
        }
        Arc::new(s)
    }

    #[test]
    fn a_rope_holds_what_it_is_tied_to() {
        let mut st = Stage::new(world(5), floor());
        let id = (20..4000).find(|i| st.soc.p(*i).adult(&st.soc.clock) && st.soc.p(*i).alive() && !st.soc.p(*i).made()).expect("somebody");
        st.live.push(Some(Box::new(Live::new(id, Vec3::new(5.0, 64.0, 5.0), 0.0, 1.7, 3))));
        st.at.insert(id, 0);
        let knot = Vec3::new(5.0, 68.4, 5.0);
        let rope = st.tie(End::At(knot), End::Body(id, Part::HandR), 3.6, false);
        for _ in 0..80 {
            st.swing_ropes(0.05);
        }
        assert!((st.get(id).expect("there").pos.y - 64.0).abs() < 0.2, "a slack rope lifts nobody");
        // wind it in and up they go
        for i in 0..60 {
            st.ropes[0].len = 3.6 - 0.03 * i as f32;
            if let Some(l) = st.get_mut(id) {
                l.touch.ground = l.pos.y < 64.05;
            }
            st.swing_ropes(0.05);
        }
        let a = st.get(id).expect("there");
        assert!(a.pos.y > 64.3 && a.stance == Stance::Hang, "{:?} at {}", a.stance, a.pos.y);
        let r = &st.ropes[0];
        let long: f32 = r.pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        assert!(long < r.len * 1.12, "stretched to {long} from {}", r.len);
        assert!(r.pts.iter().all(|p| p.is_finite()));
        st.untie(rope);
        assert_eq!(st.get(id).expect("there").bound, Bound::Free);
    }
}
