//! What has come off somebody who was born, and lies about: an arm, a hand, a leg.
//!
//! It is a thing with corners from then on. It goes the way of the blow that took it, turns over, comes down, rolls off a step and stays where it lies (`tumble`), and it bleeds where it lands.
//! Whoever is near enough to see it come off has seen it. Nobody picks it up and nobody has a use for it: what can be put on again belongs to those who were made (`berth`). It is not written
//! down in any save; by the time somebody comes back to the place it has been seen to. Nothing of a child's lies about.
//!
//! How it looks is what that arm looked like, sleeve and all (`body::folk::piece`).

use super::person::Id;
use super::stage::*;
use super::tumble::{tumble, Block, Fall, Round, Stone};
use crate::body::build::PersonLook;
use crate::body::folk;
use crate::body::shape::{Shape, PX};
use crate::body::skeleton::B;
use crate::world::block::{fast, id as block_id, Kind};
use crate::world::chunk::Reader;
use glam::{Quat, Vec3};
use std::sync::Arc;

/// The most of them there are at once, and how long one lies there at the longest, seconds.
const MOST: usize = 24;
const LIES: f32 = 900.0;

#[derive(Clone, Debug)]
pub struct Bit {
    pub id: u32,
    /// whose it was, and at which bone it was cut
    pub who: Id,
    pub cut: B,
    /// how they looked who still had it
    pub look: Arc<PersonLook>,
    pub fall: Fall,
    pub t: f32,
    pub rest: bool,
    stone: Stone,
}

impl Stage {
    /// Whatever hung on `cut` has come off somebody just now, and goes the way of the blow.
    pub(super) fn comes_off(&mut self, who: Id, cut: B, had: Vec<B>, dir: Vec3, force: f32) {
        let clock = self.soc.clock;
        // (as nothing that a child has on ever has a hole in it: `holed`)
        if !self.soc.p(who).adult(&clock) { return; }
        let look = PersonLook { severed: had, ..self.soc.p_mut(who).look(&clock) };
        let shape = Shape::new(&look.pheno, &look.cond);
        let Some((boxes, share)) = folk::limb(&shape, cut) else { return };
        let mid = folk::middle(&boxes);
        let blocks: Vec<Block> = boxes.iter().map(|b| { let half = ((b[1] - b[0]) * 0.5 / PX).max(Vec3::splat(0.02)); Block { mid: ((b[0] + b[1]) * 0.5 - mid) / PX, half, round: half.min_element() * 0.7 } }).collect();
        let (mid, mass) = (mid / PX, (shape.mass() * share).max(0.2));
        let (at, yaw) = self.shade(who).map_or((Vec3::from(self.soc.p(who).at), 0.0), |s| (s.pos, s.yaw));
        let turn = Quat::from_rotation_y(yaw);
        let mut r = self.rng.fork("bits");
        let out = turn * Vec3::new(mid.x.signum(), 0.0, 0.0);
        let mut fall = Fall::new(at + turn * mid, turn);
        fall.vel = dir * (1.4 + 1.8 * force.min(1.2)) + out * 0.9 + Vec3::Y * r.range(1.2, 2.4);
        fall.spin = Vec3::new(r.range(-5.0, 5.0), r.range(-3.0, 3.0), r.range(-5.0, 5.0));
        self.next_bit += 1;
        self.bits.push(Bit { id: self.next_bit, who, cut, look: Arc::new(look), fall, t: 0.0, rest: false, stone: Stone::new(&blocks, Vec3::ZERO, mass, 0.08, 0.98) });
        if self.bits.len() > MOST { self.bits.remove(0); }
        // whoever is looking has seen that
        for i in 0..self.live.len() {
            let Some(mut a) = self.live[i].take() else { continue };
            if a.id != who && (a.pos - at).length() < 12.0 && a.seen.iter().any(|w| w.id == who && w.sure > 0.3 && w.t < 2.0) && !self.soc.p(a.id).made() {
                a.feel("disgust", 0.6);
                a.feel("fear", 0.35);
            }
            self.live[i] = Some(a);
        }
    }
    /// They fall, roll and lie there; and in the end somebody has seen to it.
    pub(super) fn bits_fall(&mut self, dt: f32) {
        if self.bits.is_empty() { return; }
        let (store, you) = (self.store.clone(), self.you.pos);
        self.bits.retain(|b| (b.t < LIES || (b.fall.at - you).length_squared() < 100.0) && b.t < LIES * 2.0 && store.loaded(b.fall.at.x as i32, b.fall.at.z as i32));
        let mut r = Reader::new(&store);
        for i in 0..self.bits.len() {
            let mut b = self.bits[i].clone();
            b.t += dt;
            if !b.rest {
                let far = b.stone.reach() + b.fall.vel.length() * dt + 0.2;
                let boxes = self.hard(&mut r, b.fall.at, far);
                let mut water = |p: Vec3| fast()[block_id(r.get(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32)) as usize].kind == Kind::Liquid;
                let mut knocks = vec![];
                b.rest = tumble(&b.stone, &mut b.fall, &mut Round { boxes: &boxes, posts: &[], wet: &mut water }, dt, &mut knocks);
                if let Some(k) = knocks.iter().max_by(|a, b| a.speed.total_cmp(&b.speed)).filter(|k| k.speed > 0.8) {
                    self.events.push(Event::Sound { name: "thud", at: k.at, loud: (k.speed * 0.12).min(0.6) });
                    self.events.push(Event::Blood { at: k.at + k.from * 0.04, dir: -k.from, amount: (k.speed * 0.10).min(0.4) });
                }
            }
            self.bits[i] = b;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;

    /// Whatever happens to a child, nothing of it lies about.
    #[test]
    fn nothing_of_a_child_lies_about() {
        let mut st = Stage::new(world(5), floor());
        let clock = st.soc.clock;
        for old in [5.0, 11.0, 17.0] {
            let who = (20..20000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && (old..old + 0.99).contains(&p.age(&clock)) }).expect("somebody of that age");
            st.comes_off(who, B::FArmL, vec![], Vec3::X, 1.0);
            assert!(st.bits.is_empty(), "of somebody of {old}");
        }
    }

    /// An arm that has been taken off goes the way of the blow, comes down on the floor and lies there on its side; and so does a leg, foot and all.
    #[test]
    fn it_lies_where_it_falls() {
        let mut st = Stage::new(world(5), floor());
        let clock = st.soc.clock;
        let who = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&clock) }).expect("somebody");
        st.soc.p_mut(who).at = [4.5, 64.0, 4.5];
        for cut in [B::UArmR, B::FArmL, B::HandR, B::ThighL, B::ShinR, B::FootL] {
            st.bits.clear();
            st.comes_off(who, cut, vec![], Vec3::X, 1.0);
            let from = st.bits[0].fall.at;
            let mut low = 9.0f32;
            for _ in 0..200 {
                st.bits_fall(0.05);
                let b = &st.bits[0];
                low = low.min(b.fall.at.y + b.stone.low(b.fall.turn) - 64.0);
            }
            let b = &st.bits[0];
            assert!(b.rest, "{cut:?} is still going: {:?}", b.fall);
            assert!(low > -0.03, "{cut:?} was {low} m in the floor");
            let under = b.fall.at.y + b.stone.low(b.fall.turn) - 64.0;
            assert!(under.abs() < 0.03 && b.fall.at.x > from.x + 0.2, "{cut:?} lies {under} m over it, {} from there", b.fall.at - from);
            // (nobody's arm stands on end)
            let long = b.stone.high(b.fall.turn) - b.stone.low(b.fall.turn);
            assert!(long < 0.45, "{cut:?} stands {long} m high");
            // and what one sees there is that limb, and no more of them than that: as large as it falls, and about the middle of it
            let m = folk::piece(&b.look, cut).expect("there is something to be seen");
            let (lo, hi) = m.body.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(Vec3::from(*p)), h.max(Vec3::from(*p))));
            let far = b.stone.reach();
            assert!(m.body.idx.len() > 60 && lo.length().max(hi.length()) < far + 0.14, "{cut:?}: from {lo} to {hi}, and {far} m from the middle to the end of it");
        }
    }
}
