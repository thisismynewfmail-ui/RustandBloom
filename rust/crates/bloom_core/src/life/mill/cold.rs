//! The cold room, at the foot of the stairs. There are always more of them than there are hands, so they wait, on a rail that comes back to where it began: through the hall in two rows, round by the
//! stairs, and along the well again. It is not cold. It has always been called that.
//!
//! It is what a pond is to a mill. When there is a queue before the frames whoever comes last is put by here; when the frames have nothing to do the one who has waited longest is let out again, and
//! hangs on in the queue as if nothing had been. So neither of the two ever stands still for want of the other. Nobody waits for ever: after some rounds it is everybody's turn, whatever there is to do.
//!
//! Most of them are dark. Those who are not have had time to get to know each other (`life::gloat`: `cold`), and they hang so that anybody who comes down those stairs can reach them. A rail
//! can be stopped, and a yoke gives.

use super::floor::Floor;
use super::*;
use crate::rng::{hash, Rng};
use crate::world::props::p;

/// How close they hang there, metres.
pub const CLOSE: f32 = 1.9;
/// What part of the places is never left empty, and what part of them is taken at the most: there has to be a gap for whoever comes next.
const FEW: f32 = 0.42;
const MANY: f32 = 0.66;
/// So many before the frames are a queue; and with so few there somebody can be let out.
const QUEUE: usize = 4;
const SPARE: usize = 3;
/// So long nobody waits who does not have to, seconds of the plant.
const LONG: f64 = 900.0;
/// And so long at the least: it would look careless to take somebody out who has only just been put there.
const ONCE: f64 = 90.0;

impl Mill {
    /// Everybody who hangs there, and since when, the first of them first.
    pub fn in_the_cold<'a>(&'a self, f: &Floor) -> Vec<&'a Load> {
        let Some(line) = f.cold else { return vec![] };
        let mut v: Vec<&Load> = self.loads.iter().filter(|l| matches!(l.spot, Spot::On { line: k, .. } if k == line) && l.what != What::Yoke).collect();
        v.sort_by(|a, b| a.hung.total_cmp(&b.hung).then(a.id.cmp(&b.id)));
        v
    }
    /// How many places there are on it: never fewer than so many taken, and never more.
    fn places(f: &Floor) -> (usize, usize) {
        let n = f.cold.map_or(0.0, |k| f.lines[k as usize].t.long() / CLOSE);
        ((n * FEW) as usize, (n * MANY) as usize)
    }
    /// How many hang before the frames, between that door and the last machine on the floor below that still wants somebody whole.
    fn before_the_frames(&self, f: &Floor, line: u8, from: f32) -> usize {
        let till = f.lines[line as usize].stops.iter().filter(|q| matches!(f.stands[q.stand as usize].q.kind, p::SPREAD)).map(|q| q.s).fold(from, f32::max);
        self.loads.iter().filter(|l| matches!(l.spot, Spot::On { line: k, s } if k == line && s > from && s <= till) && l.what != What::Yoke).count()
    }
    /// Is whoever comes by the door put by for later? (Whoever has been told to go somewhere in particular goes there. And nobody has a ticket on in here.)
    pub(super) fn is_put_by(&self, f: &Floor, l: &Load) -> bool {
        let body = matches!(l.what, What::Who(_) | What::Husk(_)) && l.cargo.is_none_or(|c| c.sort == crate::world::rig::Sort::Body);
        if !body || !(l.fate == Fate::Apart || l.fate.down()) {
            return false;
        }
        let Spot::On { line, s } = l.spot else { return false };
        let ((few, many), n) = (Mill::places(f), self.in_the_cold(f).len());
        n < few || n < many && self.before_the_frames(f, line, s) >= QUEUE
    }
    /// And is it their turn to go out again, as they come round to the other door? One of those who have been there longest, if there is something to be done below; and whoever has been there too long.
    pub(super) fn may_leave(&self, f: &Floor, l: &Load) -> bool {
        // (a yoke with nobody in it has nothing to wait for)
        if l.what == What::Yoke {
            return true;
        }
        let v = self.in_the_cold(f);
        let (few, _) = Mill::places(f);
        let since = self.t - l.hung;
        let first = v.iter().position(|q| q.id == l.id).unwrap_or(0);
        let Some((line, at)) = f.leaves.and_then(|k| if let super::floor::To::Track(t, s) = f.lines[k as usize].end { Some((t, s)) } else { None }) else { return false };
        // (nobody waits for ever, whatever there is to do. If there is no room outside they wait at the door)
        if first == 0 && since > LONG {
            return true;
        }
        if since < ONCE || self.before_the_frames(f, line, at) > SPARE {
            return false;
        }
        // (when there are few of them they are only changed one for another: nobody is to come down those stairs and find the hall empty)
        first < v.len().saturating_sub(few)
    }

    /// As it is on the first morning: they have been going round since the spring. One in three of them is awake.
    pub(super) fn is_hung_full(&mut self, s: &mut Society, f: &Floor) {
        let Some(line) = f.cold else { return };
        let mut r = Rng::new(hash(s.seed, &[self.lot.0 as i64, self.lot.1 as i64, 0xC01D]));
        let (few, many) = Mill::places(f);
        let n = few + (many - few) / 2;
        let long = f.lines[line as usize].t.long();
        for i in 0..n {
            let at = long * (i as f32 + r.range(-0.12, 0.12)).rem_euclid(n as f32) / n as f32;
            let what = if i % 3 == 1 { What::Who(flow::somebody(s, self.lot, r.next_u64())) } else { What::Husk(Box::new(flow::a_husk(s, self.lot, r.next_u64()))) };
            let id = self.thrown(s, what, Spot::On { line, s: at });
            self.count[tally::IN] -= 1;
            let since = self.t - r.range(60.0, 700.0) as f64;
            let Some(l) = self.load_mut(id) else { continue };
            (l.fate, l.seen_to, l.hung) = (Fate::Apart, done::STRIPPED | done::WASHED | done::JUDGED, since);
            // (it has been said of all of them what is to become of them, and it is on their breast)
            if let What::Husk(d) = &mut l.what { if let Some(t) = &mut d.torso { t.mark = 2 } }
            if let Some(i) = l.what.who() {
                let q = &mut s.people[i as usize];
                (q.mood.fear, q.mood.surprise, q.mood.sadness, q.need.safety) = (0.35, 0.0, 0.4, 0.2);
                // (what they had on them has gone where that goes: they have been past the valet)
                (q.wear, q.coins, q.hand) = (Default::default(), 0.0, None);
                q.bag.slots.iter_mut().for_each(|x| *x = None);
                q.refitted();
                if let Some(d) = q.droid.as_deref_mut() {
                    (d.charge, d.dread) = (d.charge.max(0.4), (d.dread + 0.25).min(1.0));
                    if let Some(t) = &mut d.torso { t.mark = 2 }
                }
            }
        }
    }
}
