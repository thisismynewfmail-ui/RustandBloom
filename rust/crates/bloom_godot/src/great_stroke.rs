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
use glam::{Affine3A, Vec3};

/// So far off one sees what a brake throws, and that there is dust, metres.
const SEEN: f32 = 60.0;
/// The knock is as loud as that wherever one stands in there: it is heard from this far off at the most, for it comes through the floor.
const COMES: f32 = 9.0;

/// Without current the bells over the hall die one after another, from the street to the fires, one in every bar: so many metres a beat. And when it comes back they come up again the other way round, three times as fast.
const DARK: f32 = 2.0;
/// Where the first of them hangs, and the last, metres from the street.
const HALL: [f32; 2] = [26.0, 100.0];

#[derive(Default)]
pub struct Walls {
    /// how many beats the house had had in the last picture
    last: Option<f64>,
    /// seconds since the last knock
    since: f32,
    /// how far the dark has come down the hall, metres from the street (nought: there is none); and from the world into the room of the house
    front: f32,
    back: Affine3A,
    /// how much light its lamps have just now, against what they should have; and how much the whole house holds its breath, 0 .. 1
    breath: f32,
    held: f32,
    /// where they come home, in the world; and where they are let go of
    feet: Vec<Vec3>,
    edges: Vec<Vec3>,
}
impl Walls {
    /// How brightly the lamps burn that hang near a place where somebody has just come home, 0 .. 1; and those places.
    pub fn dark(&self, at: Vec3) -> f32 {
        let mains = self.breath() * if self.front > 0.0 {
            let q = self.back.transform_point3(at);
            // (of two that hang side by side the right one a bar later; and each stumbles once before it is out)
            let left = q.z + if q.x < 46.0 { 2.0 * DARK } else { 0.0 } - self.front;
            if left < 0.0 { 0.0 } else if left < 0.5 { 0.25 } else if left < 0.8 { 0.9 } else if left < 1.0 { 0.4 } else { 1.0 }
        } else { 1.0 };
        if self.since > 2.4 || !self.feet.iter().any(|p| p.distance_squared(at) < 90.0) { return mains; }
        // (each comes up again in a time of its own, and stumbles once)
        let own = (at.x * 0.37 + at.y * 0.61 + at.z * 0.23).fract().abs();
        let t = self.since - 0.10 - 0.55 * own;
        if t < 0.0 { return 0.03 * mains; }
        if t > 0.16 && t < 0.26 { return 0.25 * mains; }
        (t / 0.5).min(1.0) * mains
    }
    /// While they hang there the brakes have all the weight of the walls, and the lamps feel it: in those four beats they sink, all through the house, and the fires with them. When it is let go of they are bright for the
    /// two beats that it takes, brighter than they were.
    fn breathes(&mut self, u: f32, s: &Stroke, calm: bool) {
        let ease = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        self.held = if u < s.out || u >= s.falls { 0.0 } else { ease((u - s.out) / (s.falls - s.out)) };
        self.breath = match u {
            u if u < s.out => 1.0 - 0.12 * ease(u / s.out),
            u if u < s.falls => 0.88 - 0.46 * self.held,
            u if u < s.home => 1.10,
            u if u < s.home + 3.0 => 0.78 + 0.22 * ease((u - s.home) / 3.0),
            _ => 1.0,
        };
        // (whoever cannot bear flicker sees them sink a little, and nothing else)
        if calm { self.breath = 1.0 - 0.2 * self.held; }
    }
    fn breath(&self) -> f32 {
        if self.feet.is_empty() { 1.0 } else { self.breath }
    }
    /// How much of the breath of the house is being held just now.
    pub fn held(&self) -> f32 {
        self.held
    }
    /// The current has gone from the whole house, or it has come back.
    fn mains(&mut self, h: &Here, s: &Stroke, m: &mut Moment) {
        let out = h.look.power == 0;
        if !out && self.front <= 0.0 { return; }
        let was = self.front;
        if was <= 0.0 {
            (self.front, self.back) = (HALL[0], h.room.inverse());
            m.heard.push(("arm.mill.breaker_off", m.eye + Vec3::Y * 6.0, 1.0, 0.6));
        }
        let step = m.dt * DARK / s.beat;
        self.front = if out { (self.front + step).min(HALL[1]) } else { let f = self.front - 3.0 * step; if f < HALL[0] { 0.0 } else { f } };
        // (one hears each of them)
        let bar = |f: f32| (f / (2.0 * DARK)).floor();
        if bar(was) != bar(self.front) && self.front > 0.0 && self.front < HALL[1] {
            let p = h.room.transform_point3(Vec3::new(if bar(self.front) as i32 % 2 == 0 { 56.0 } else { 36.0 }, -34.0, self.front));
            let from = m.eye + (p - m.eye).clamp_length_max(16.0);
            m.heard.push((if out { "arm.mill.relay" } else { "arm.mill.breaker_on" }, from, 0.7, if out { 0.7 } else { 0.9 }));
        }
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
        self.mains(h, s, m);
        let now = beat(h);
        self.breathes((now % g.every.max(32) as f64) as f32, s, m.air.calm());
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Without current the dark comes down the hall from the street: whoever stands at the fires still has light when it has gone out over the others, and of two bells side by side the right one is the last.
    #[test]
    fn the_dark_comes_down_the_hall() {
        let lamp = |a: f32, b: f32| Vec3::new(92.0 - a, -34.0, b);
        let w = Walls { since: 9.0, front: 46.0, ..Default::default() };
        assert_eq!([31.0, 45.0, 61.0, 77.0].map(|b| w.dark(lamp(36.0, b))), [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(w.dark(lamp(56.0, 45.0)), 1.0);
        assert_eq!(Walls { since: 9.0, ..Default::default() }.dark(lamp(36.0, 31.0)), 1.0, "as long as there is current there is light");
    }
    /// Before the walls move the light goes down, slowly, for as long as they hang there; when they are let go of it is there at a stroke; and long before the next time everything is as it was.
    #[test]
    fn the_house_holds_its_breath() {
        let s = Stroke::default();
        let mut w = Walls { feet: vec![Vec3::ZERO], since: 9.0, ..Default::default() };
        let mut at = |u: f32| { w.breathes(u, &s, false); w.breath() };
        let hangs: Vec<f32> = (0..=20).map(|i| at(s.out + (s.falls - s.out - 0.01) * i as f32 / 20.0)).collect();
        assert!(hangs.windows(2).all(|p| p[1] <= p[0]) && hangs[20] < 0.45, "{hangs:?}");
        assert!(at(s.falls + 0.1) > 1.0);
        assert_eq!((at(60.0), at(120.0)), (1.0, 1.0));
    }
}
