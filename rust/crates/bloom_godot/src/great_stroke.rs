//! The moment in which the walls of a great house move, as it is heard and felt. (When what happens is written in `bloom_mill/src/fall.rs`; whoever falls is drawn by `works_ways.rs`, like anybody else.)
//!
//! A bell, and the slabs begin to run. Then they hang there, and the whole house holds its breath: every machine, every belt, whatever goes on sinks to a third of itself (`arm.mill.still`). Then one hears that
//! something has been let go of, and wind; and then one knock, for all of them the same one, and it goes through the floor. The lamps over the boxes go out with it and come up again one after another; there is dust in
//! the air where they have come home, and a brake has thrown sparks. After it there is nothing for a beat.

use crate::great::Great;
use crate::works::{Here, Moment, WAY};
use crate::great_shade::beat;
use bloom_mill::fall::{self, Stroke};
use bloom_mill::score::Fx;
use glam::Vec3;

/// So far off one sees what a brake throws, and that there is dust, metres.
const SEEN: f32 = 60.0;
/// The knock is as loud as that wherever one stands in there: it is heard from this far off at the most, for it comes through the floor.
const COMES: f32 = 9.0;

#[derive(Default)]
pub struct Walls {
    /// how many beats the house had had in the last picture
    last: Option<f64>,
    /// seconds since the last knock
    since: f32,
    /// where they come home, in the world; and where they are let go of
    feet: Vec<Vec3>,
    edges: Vec<Vec3>,
}
impl Walls {
    /// How brightly the lamps burn that hang near a place where somebody has just come home, 0 .. 1; and those places.
    pub fn dark(&self, at: Vec3) -> f32 {
        if self.since > 2.4 || !self.feet.iter().any(|p| p.distance_squared(at) < 90.0) { return 1.0; }
        // (each comes up again in a time of its own, and stumbles once)
        let own = (at.x * 0.37 + at.y * 0.61 + at.z * 0.23).fract().abs();
        let t = self.since - 0.10 - 0.55 * own;
        if t < 0.0 { return 0.03; }
        if t > 0.16 && t < 0.26 { return 0.25; }
        (t / 0.5).min(1.0)
    }
    pub fn show(&mut self, h: &Here, s: &Stroke, g: &Great, m: &mut Moment) {
        if self.feet.is_empty() {
            for w in g.net.ways.iter().filter(|w| w.id.starts_with("drop.")) {
                self.edges.push(h.room.transform_point3(w.at(0.0).0));
                self.feet.push(h.room.transform_point3(w.at(w.long()).0));
            }
            // (whoever comes in has not just heard it)
            self.since = 9.0;
        }
        self.since += m.dt;
        let now = beat(h);
        let last = self.last.replace(now).unwrap_or(now);
        if now <= last || now - last > 4.0 || self.feet.is_empty() { return; }
        // (beats into the stroke; the bell is before it, and belongs to the end of the one before)
        let every = g.every.max(32) as f64;
        let (a, b) = ((last % every) as f32, (now % every) as f32);
        let past = |u: f32| { let u = if u < 0.0 { u + every as f32 } else { u }; if a <= b { a < u && u <= b } else { u > a || u <= b } };
        let near = |v: &[Vec3]| v.iter().copied().min_by(|p, q| p.distance_squared(m.eye).total_cmp(&q.distance_squared(m.eye))).unwrap_or(m.eye);
        let comes = |p: Vec3, far: f32| m.eye + (p - m.eye).clamp_length_max(far);
        let (edge, foot) = (near(&self.edges), near(&self.feet));
        let bell = h.room.transform_point3(Vec3::new(46.0, 14.0, 54.0));
        if past(fall::BELL) { m.heard.push(("arm.mill.bell_line", comes(bell, 14.0), 0.8, 0.84)); }
        if past(0.0) { m.heard.push(("arm.mill.drag", comes(edge, 12.0), 0.8, 0.8)); }
        if past(s.out) {
            m.heard.push(("arm.mill.carrier_stop", comes(edge, 12.0), 0.5, 0.8));
            m.heard.push(("arm.mill.still", m.eye, 1.0, (s.falls - s.out) * s.beat / 4.5));
        }
        if past(s.falls) { m.heard.push(("arm.mill.unhook", comes(edge, 10.0), 0.9, 0.7)); }
        if past(s.home) {
            self.since = 0.0;
            m.heard.push(("arm.mill.press_home", comes(foot, COMES), 1.0, 0.78));
            m.heard.push(("arm.mill.still", m.eye, 1.0, 0.30));
            for p in &self.feet {
                // (what shakes shakes there; one feels it all over the house)
                m.jolts.push((*p - Vec3::Y * 2.4, 0.9));
                m.cast.jolted(*p - Vec3::Y * 2.4, 0.9);
                if p.distance(m.eye) > SEEN { continue; }
                m.air.lets_go(*p + Vec3::Y * 0.15, Vec3::Y, Fx::Sparks, 1.6, 0.35);
                m.air.lets_go(*p - Vec3::Y * 0.1, Vec3::NEG_Y, Fx::Dust, 1.8, 0.5);
            }
            m.jolts.push((m.eye - Vec3::Y * 1.6, 0.30));
            m.air.blow(0.45);
        }
        // ---- the slabs run, and whoever falls has wind about them
        let u = b;
        let runs = |on: f32, off: f32| u > on && u < off;
        if runs(0.0, s.out) || runs(s.home, s.within) {
            m.hums.push((WAY | h.no << 32 | 0x3000_0001, "arm.on.mill.crane", comes(if u < s.out { edge } else { foot }, 12.0), 0.42, 0.72));
        }
        if runs(s.falls, s.home) {
            let v = s.down(u).1 * fall::STOREY;
            m.hums.push((WAY | h.no << 32 | 0x3000_0002, "arm.on.mill.chainrun", comes(edge.lerp(foot, s.down(u).0), 8.0), (0.15 + 0.15 * v).min(1.0), 0.7 + 0.11 * v));
        }
    }
}
