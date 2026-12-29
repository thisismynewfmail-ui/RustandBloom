//! The moment in which the walls of a great house move.
//!
//! Once in [`gear::STROKE`] beats everybody in the boxes of a wall goes on by one, all in the same instant: out to the edge along the slab, and there they hang; down, a whole storey; and in. What happens
//! when is written here, in beats of the house ([`crate::pulse`]) counted from the beginning of the stroke, and nowhere else: the clockwork moves people by it, the picture draws them by it, and whoever makes the
//! noise of it asks here when the knock comes.
//!
//! The one thing that must never happen is that one of them comes home a hair later than the next. So nobody asks how fast somebody falls: one asks where they are ([`Leg::along`]), and the answer is the same for all.

use crate::flow::{Flow, Graph, Tr};
use crate::gears;
use crate::pulse::{gear, LONG};
use crate::track::Track;

/// A bell; the gates shut behind whoever is on the stroke. (So many beats before it begins.)
pub const BELL: f32 = -4.0;
/// Until then they are drawn out to the edge, along the slab.
pub const OUT: f32 = 8.0;
/// Until then they hang there, over nothing, and nothing is done.
pub const FALLS: f32 = 12.0;
/// Home: one knock. (It is the first beat of a bar.)
pub const HOME: f32 = 14.0;
/// Drawn in, to where they are worked on.
pub const IN: f32 = 22.0;
/// And from here on it is still in the wall, and there is work until the next.
pub const WORK: f32 = 24.0;
/// How far down it goes, metres: from one floor to the next.
pub const STOREY: f32 = 7.0;
/// So long the brake has hold of them at the end of it, seconds: a metre, at six metres a second.
pub const BRAKE: f32 = 0.33;

/// The times of a stroke, in beats: as they are written above, or as somebody tries them out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub out: f32,
    pub falls: f32,
    pub home: f32,
    pub within: f32,
    /// the length of a beat, seconds
    pub beat: f32,
}
impl Default for Stroke {
    fn default() -> Stroke {
        Stroke { out: OUT, falls: FALLS, home: HOME, within: IN, beat: LONG as f32 / 1000.0 }
    }
}
fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
impl Stroke {
    /// The same for a road on which tables rise, in beats of its own: it sets out four beats after the rows; hangs, goes up and is there in the same beats as they; and has less far to go.
    pub const ROAD: Stroke = Stroke { out: 4.0, falls: 8.0, home: 10.0, within: 12.0, beat: LONG as f32 / 1000.0 };
    /// How much of the way out to the edge is behind them, 0 .. 1: `u` beats into the stroke.
    pub fn out(&self, u: f32) -> f32 {
        ease(u / self.out.max(0.01))
    }
    /// How much of the way in.
    pub fn within(&self, u: f32) -> f32 {
        ease((u - self.home) / (self.within - self.home).max(0.01))
    }
    /// Seconds since they were let go of; below nought, until they are.
    pub fn since(&self, u: f32) -> f32 {
        (u - self.falls) * self.beat
    }
    /// How long they fall, seconds.
    pub fn long(&self) -> f32 {
        (self.home - self.falls) * self.beat
    }
    /// How much of the fall is behind them, 0 .. 1, and how fast that changes, to the second: they are let go of, and go faster all the way; and in the last third of a second the brake has them.
    pub fn down(&self, u: f32) -> (f32, f32) {
        let (t, all) = (self.since(u), self.long().max(0.05));
        let brake = BRAKE.min(all * 0.5);
        if t <= 0.0 { return (0.0, 0.0); }
        if t >= all { return (1.0, 0.0); }
        let a = 2.0 / (all * (all - brake));
        let free = all - brake;
        if t < free { return (0.5 * a * t * t, a * t); }
        let (v, b, s) = (a * free, a * free / brake, t - free);
        (0.5 * a * free * free + v * s - 0.5 * b * s * s, v - b * s)
    }
    /// What the rope gives when it has them, metres down: they come home, are let through by two fingers, and come up again. Nought before that, and soon nought after it.
    pub fn gives(&self, u: f32) -> f32 {
        let t = (u - self.home) * self.beat;
        if !(0.0..1.6).contains(&t) { return 0.0; }
        0.045 * (-t * 5.5).exp() * (t * 21.0).sin()
    }
    /// How far apart two strokes are, and how many beats there are to work in, of a stroke that is so many beats long.
    pub fn work(&self, all: u32) -> f32 {
        all as f32 - (self.within + (WORK - IN))
    }
}
/// How many beats into a stroke of plain length a house is that has beaten so often; and which stroke that is.
pub fn into(beat: f64) -> (u64, f32) {
    let b = beat.max(0.0);
    ((b / gear::STROKE as f64) as u64, (b % gear::STROKE as f64) as f32)
}

/// A way that is gone along on the stroke: so far to the edge, so far plumb down, so far in; and how long it is, metres.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Leg { pub edge: f32, pub foot: f32, pub long: f32 }
impl Leg {
    /// Of a way as it has been laid. One that does not go down is only gone out along: to a door, or home.
    pub fn of(t: &Track) -> Leg {
        let long = t.long();
        let (mut edge, mut foot) = (f32::MAX, 0.0f32);
        let mut s = 0.0;
        for w in t.points().windows(2) {
            let l = w[0].distance(w[1]);
            if (w[0].x - w[1].x).hypot(w[0].z - w[1].z) < 0.2 * l && w[0].y > w[1].y { (edge, foot) = (edge.min(s), s + l); }
            s += l;
        }
        if edge > foot { Leg { edge: long, foot: long, long } } else { Leg { edge, foot, long } }
    }
    /// How many metres along it somebody is, `u` beats into the stroke: the same instant for everybody who falls.
    pub fn along(&self, s: &Stroke, u: f32) -> f32 {
        if u < s.falls { return self.edge * s.out(u); }
        if u < s.home { return self.edge + (self.foot - self.edge) * s.down(u).0; }
        self.foot + (self.long - self.foot) * s.within(u)
    }
    /// How fast they go there, metres a second.
    pub fn speed(&self, s: &Stroke, u: f32) -> f32 {
        let d = 0.02 / s.beat;
        (self.along(s, u + d) - self.along(s, u - d)) / 0.04
    }
}

/// A wall of a great house as its clockwork has it, a row that falls or a road on which tables rise, for whoever draws it: they all go on in the same moment, and one has to know which moment that was.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wall {
    /// the ways that go with it
    pub ways: Vec<Tr>,
    /// with which beat of the house its last stroke has begun (long ago, if it has never gone yet), and with which it is due again
    pub since: f64,
    pub next: f64,
}
/// All of them. In a town there are none.
pub fn walls<C>(g: &Graph, f: &Flow<C>) -> Vec<Wall> {
    g.gears.iter().flat_map(|q| q.gangs.iter().zip(&f.gangs)).map(|(a, m)| Wall { ways: a.ways.clone(), since: if m.moving || m.gone > 0 { m.since as f64 } else { -1e9 }, next: m.next as f64 }).collect()
}
/// How fast it goes just now on a way that goes with one of them, metres a second. (Nothing: it does not go with any.)
pub fn with_a_wall<C>(g: &Graph, f: &Flow<C>, t: usize) -> Option<f32> {
    let q = g.gears.as_ref()?;
    let k = q.goes_with(t as Tr)?;
    let m = f.gangs.get(k)?;
    let u = f.pulse.at(f.now) - m.since as f64;
    let at = |u: f64| gears::along(&g.ways[t], u, q.gangs[k].road) as f32 / 1e6;
    Some(if m.moving { (at(u + 0.02) - at(u - 0.02)) / (0.04 * LONG as f32 / 1000.0) } else { 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan;
    use glam::Vec3;

    /// The clockwork moves people by its own hand (`gears.rs`), the picture hears the bell and the knock from here: at every tenth of a beat both have them in the same place, on the rows and on the roads.
    #[test]
    fn the_clockwork_and_the_picture_agree_about_the_fall() {
        for n in [2, 3] {
            let g = plan::graph(n, &|_| None);
            let q = g.gears.as_ref().expect("a great house has walls");
            assert_eq!(q.gangs.len(), 11, "four rows and seven roads");
            for a in &q.gangs { for t in &a.ways {
                let w = &g.ways[*t as usize];
                if w.fall[1] == 0 { continue; }
                let [edge, far, long] = [w.fall[0], w.fall[1], w.um].map(|m| m as f32 / 1e6);
                let (leg, s) = (Leg { edge, foot: edge + far, long }, if a.road { Stroke::ROAD } else { Stroke::default() });
                for i in 0..=260 {
                    let u = i as f32 * 0.1;
                    let (here, there) = (leg.along(&s, u), gears::along(w, u as f64, a.road) as f32 / 1e6);
                    assert!((here - there).abs() < 0.06, "house {n}, {}: {here} and {there} on beat {u}", w.id);
                }
            } }
        }
    }

    fn way(a: f32, b: f32) -> Leg {
        // (out of a box, down a storey, into the next one)
        Leg::of(&Track::new(&[Vec3::ZERO, Vec3::X * a, Vec3::new(a, -STOREY, 0.0), Vec3::new(a - b, -STOREY, 0.0)], 0.0, false))
    }

    /// Seven metres in two beats, faster all the way until the brake has them, and never back.
    #[test]
    fn they_fall_a_storey_in_two_beats_and_never_go_back() {
        let (s, w) = (Stroke::default(), way(6.4, 6.4));
        assert!((w.edge - 6.4).abs() < 1e-3 && (w.foot - 13.4).abs() < 1e-3 && (w.long - 19.8).abs() < 1e-3, "{w:?}");
        let mut last = 0.0;
        for i in 0..=2400 {
            let at = w.along(&s, i as f32 * 0.01);
            assert!(at >= last - 1e-4, "back by {} at beat {}", last - at, i as f32 * 0.01);
            last = at;
        }
        assert!((last - w.long).abs() < 1e-3);
        assert!((w.along(&s, OUT) - w.edge).abs() < 1e-3 && (w.along(&s, FALLS) - w.edge).abs() < 1e-3, "for four beats nothing is done");
        assert!((w.along(&s, HOME) - w.foot).abs() < 1e-3);
        // (as the drawing has it: three metres a second faster in every second, six at the end of it, and a metre for the brake)
        let six = s.falls + (s.long() - BRAKE) / s.beat;
        assert!((w.along(&s, six) - w.edge - 6.0).abs() < 0.02 && (w.speed(&s, six - 0.03) - 6.0).abs() < 0.15, "{} m, {} m/s", w.along(&s, six) - w.edge, w.speed(&s, six - 0.03));
    }
    /// Whatever way somebody is on, short or long: they are let go of in the same instant and come home in the same instant.
    #[test]
    fn all_of_them_come_home_at_once() {
        let s = Stroke::default();
        let all = [way(6.4, 6.4), way(0.0, 0.0), way(0.0, 6.5), way(7.4, 5.4)];
        for i in 0..=100 {
            let u = FALLS + (HOME - FALLS) * i as f32 / 100.0;
            let low: Vec<f32> = all.iter().map(|w| w.along(&s, u) - w.edge).collect();
            assert!(low.iter().all(|d| (d - low[0]).abs() < 1e-3), "at beat {u}: {low:?}");
        }
    }
    /// Somebody may want it longer, or in one glide: it is a storey all the same, and it stands still at both ends.
    #[test]
    fn it_may_be_tried_with_other_times() {
        for (falls, home) in [(12.0, 14.0), (12.0, 13.0), (12.0, 16.0), (8.0, 22.0)] {
            let s = Stroke { falls, home, within: 24.0f32.max(home + 0.1), ..Stroke::default() };
            assert_eq!((s.down(falls).0, s.down(home).0), (0.0, 1.0));
            let mid = s.down((falls + home) * 0.5).0;
            assert!(mid > 0.15 && mid < 0.5, "half way in time it is {mid}");
            assert!(s.gives(home - 0.1) == 0.0 && s.gives(home + 0.06) > 0.0 && s.gives(home + 3.0) == 0.0);
        }
    }
    /// A clock that has beaten so often is in that stroke, so far.
    #[test]
    fn a_stroke_is_a_hundred_and_twenty_eight_beats() {
        assert_eq!(into(0.0), (0, 0.0));
        assert_eq!(into(128.0 * 3.0 + 13.5), (3, 13.5));
        assert_eq!(Stroke::default().work(gear::STROKE), 104.0);
    }
}
