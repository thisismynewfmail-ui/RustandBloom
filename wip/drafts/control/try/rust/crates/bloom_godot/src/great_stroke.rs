//! The moment in which the walls of a great house move, as it is heard and felt. (When what happens is written in `bloom_mill/src/fall.rs`; whoever falls is drawn by `works_ways.rs`, like anybody else.)
//!
//! A bell, and the slabs begin to run. Then they hang there, and the whole house holds its breath: every machine, every belt, whatever goes on sinks to a third of itself (`arm.mill.still`). Then one hears that
//! something has been let go of, and wind; and then one knock, for all of them the same one, and it goes through the floor. The lamps over the boxes go out with it and come up again one after another; there is dust in
//! the air where they have come home, and a brake has thrown sparks. After it there is nothing for a beat.

use crate::great::Great;
use crate::works::{Here, Moment, WAY};
use crate::great_shade::beat;
use bloom_mill::fall::{self, Stroke, Wall};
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

/// One of the walls: a row that falls, or a road on which tables rise. All of it goes in the same moment, and each of them in a time of its own.
struct One {
    /// whoever goes with it falls; tables rise, and nobody hears more of that than a winch
    down: bool,
    s: Stroke,
    /// where they come home, in the world; and where they are let go of
    feet: Vec<Vec3>,
    edges: Vec<Vec3>,
    /// how many beats into its stroke it is
    u: f32,
    /// seconds since its last knock
    since: f32,
}
impl One {
    fn of(h: &Here, g: &Great, w: &Wall) -> One {
        // (where they are let go of, and where they come home: the longest piece of a way that goes straight up or down. One that goes level has neither)
        let v: Vec<(Vec3, Vec3)> = w.ways.iter().filter_map(|t| {
            let p = g.net.ways.get(*t as usize)?.track.points();
            let far = |i: usize| (p[i + 1].y - p[i].y).abs();
            let i = (0..p.len().saturating_sub(1)).max_by(|a, b| far(*a).total_cmp(&far(*b)))?;
            (far(i) > 3.0).then(|| (p[i], p[i + 1]))
        }).collect();
        let down = v.iter().map(|(a, b)| a.y - b.y).sum::<f32>() >= 0.0;
        // (whoever comes in has not just heard it)
        One { down, s: if down { g.stroke } else { Stroke::ROAD }, edges: v.iter().map(|q| h.room.transform_point3(q.0)).collect(), feet: v.iter().map(|q| h.room.transform_point3(q.1)).collect(), u: f32::MAX, since: 9.0 }
    }
    /// How much the whole house holds its breath for it, 0 .. 1; and how much light its lamps have, against what they should have.
    fn breath(&self) -> (f32, f32) {
        let (u, s) = (self.u, &self.s);
        let ease = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        let held = if u < s.out || u >= s.falls { 0.0 } else { ease((u - s.out) / (s.falls - s.out)) };
        let light = match u {
            u if u < 0.0 => 1.0,
            u if u < s.out => 1.0 - 0.12 * ease(u / s.out),
            u if u < s.falls => 0.88 - 0.46 * held,
            u if u < s.home => 1.10,
            u if u < s.home + 3.0 => 0.78 + 0.22 * ease((u - s.home) / 3.0),
            _ => 1.0,
        };
        // (a road by itself is a small thing beside a row of people)
        if self.down { (held, light) } else { (0.3 * held, 1.0 + 0.25 * (light - 1.0)) }
    }
}
fn near(v: &[Vec3], eye: Vec3) -> Vec3 {
    v.iter().copied().min_by(|p, q| p.distance_squared(eye).total_cmp(&q.distance_squared(eye))).unwrap_or(eye)
}

#[derive(Default)]
pub struct Walls {
    /// how many beats the house had had in the last picture
    last: Option<f64>,
    of: Vec<One>,
    /// how far the dark has come down the hall, metres from the street (nought: there is none); and from the world into the room of the house
    front: f32,
    back: Affine3A,
    /// how much light the lamps have just now, against what they should have; and how much the whole house holds its breath, 0 .. 1
    breath: Option<f32>,
    held: f32,
}
impl Walls {
    /// How brightly the lamps burn that hang near a place where somebody has just come home, 0 .. 1; and those places.
    pub fn dark(&self, at: Vec3) -> f32 {
        let mains = self.breath.unwrap_or(1.0) * if self.front > 0.0 {
            let q = self.back.transform_point3(at);
            // (of two that hang side by side the right one a bar later; and each stumbles once before it is out)
            let left = q.z + if q.x < 46.0 { 2.0 * DARK } else { 0.0 } - self.front;
            if left < 0.0 { 0.0 } else if left < 0.5 { 0.25 } else if left < 0.8 { 0.9 } else if left < 1.0 { 0.4 } else { 1.0 }
        } else { 1.0 };
        let Some(w) = self.of.iter().filter(|w| w.down && w.since <= 2.4).find(|w| w.feet.iter().any(|p| p.distance_squared(at) < 90.0)) else { return mains };
        // (each comes up again in a time of its own, and stumbles once)
        let own = (at.x * 0.37 + at.y * 0.61 + at.z * 0.23).fract().abs();
        let t = w.since - 0.10 - 0.55 * own;
        if t < 0.0 { return 0.03 * mains; }
        if t > 0.16 && t < 0.26 { return 0.25 * mains; }
        (t / 0.5).min(1.0) * mains
    }
    /// While they hang there the brakes have all the weight of the walls, and the lamps feel it: in those four beats they sink, all through the house, and the fires with them. When it is let go of they are bright for the
    /// two beats that it takes, brighter than they were. If more than one of the walls is on its way the one has the say that weighs the most.
    fn breathes(&mut self, calm: bool) {
        let v: Vec<_> = self.of.iter().map(One::breath).collect();
        self.held = v.iter().fold(0.0, |k, b| b.0.max(k));
        let light = v.iter().map(|b| b.1).max_by(|a, b| (a - 1.0).abs().total_cmp(&(b - 1.0).abs())).unwrap_or(1.0);
        // (whoever cannot bear flicker sees them sink a little, and nothing else)
        self.breath = Some(if calm { 1.0 - 0.2 * self.held } else { light });
    }
    /// How much of the breath of the house is being held just now.
    pub fn held(&self) -> f32 {
        self.held
    }
    /// The current has gone from the whole house, or it has come back.
    fn mains(&mut self, h: &Here, m: &mut Moment) {
        // (or somebody at the master desk has thrown the seven levers of the lamps: then everything goes on, and it is dark)
        let out = h.look.power == 0 || h.look.desk.as_ref().is_some_and(|d| d.dark);
        if !out && self.front <= 0.0 { return; }
        let was = self.front;
        if was <= 0.0 {
            (self.front, self.back) = (HALL[0], h.room.inverse());
            m.heard.push(("arm.mill.breaker_off", m.eye + Vec3::Y * 6.0, 1.0, 0.6));
        }
        let step = m.dt * DARK / Stroke::default().beat;
        self.front = if out { (self.front + step).min(HALL[1]) } else { let f = self.front - 3.0 * step; if f < HALL[0] { 0.0 } else { f } };
        // (one hears each of them)
        let bar = |f: f32| (f / (2.0 * DARK)).floor();
        if bar(was) != bar(self.front) && self.front > 0.0 && self.front < HALL[1] {
            let p = h.room.transform_point3(Vec3::new(if bar(self.front) as i32 % 2 == 0 { 56.0 } else { 36.0 }, -34.0, self.front));
            let from = m.eye + (p - m.eye).clamp_length_max(16.0);
            m.heard.push((if out { "arm.mill.relay" } else { "arm.mill.breaker_on" }, from, 0.7, if out { 0.7 } else { 0.9 }));
        }
    }
    pub fn show(&mut self, h: &Here, g: &Great, m: &mut Moment) {
        if self.of.len() != h.look.walls.len() { self.of = h.look.walls.iter().map(|w| One::of(h, g, w)).collect(); }
        self.mains(h, m);
        let now = beat(h);
        let last = self.last.replace(now).unwrap_or(now);
        // (whoever has been away for longer than a bar has missed it)
        let went = now > last && now - last < 4.0;
        let comes = |p: Vec3, far: f32| m.eye + (p - m.eye).clamp_length_max(far);
        let bell = comes(h.room.transform_point3(Vec3::new(46.0, 14.0, 54.0)), 14.0);
        let mut rung = false;
        let (mut heard, mut hums, mut knocks) = (vec![], vec![], vec![]);
        for (k, (o, w)) in self.of.iter_mut().zip(&h.look.walls).enumerate() {
            o.since += m.dt;
            o.u = (now - w.since) as f32;
            if o.feet.is_empty() || !went { continue; }
            let (a, u, s) = ((last - w.since) as f32, o.u, o.s);
            let past = |x: f32| a < x && x <= u;
            let (edge, foot) = (near(&o.edges, m.eye), near(&o.feet, m.eye));
            // (one bell for all of them that are due with the same beat)
            let due = w.next + fall::BELL as f64;
            if last < due && due <= now && o.down && !rung { rung = true; heard.push(("arm.mill.bell_line", bell, 0.8, 0.84)); }
            let loud = if o.down { 1.0 } else { 0.4 };
            if past(0.0) { heard.push(("arm.mill.drag", comes(edge, 12.0), 0.8 * loud, 0.8)); }
            if past(s.out) {
                heard.push(("arm.mill.carrier_stop", comes(edge, 12.0), 0.5 * loud, 0.8));
                if o.down { heard.push(("arm.mill.still", m.eye, 1.0, (s.falls - s.out) * s.beat / 4.5)); }
            }
            if past(s.falls) { heard.push(("arm.mill.unhook", comes(edge, 10.0), 0.9 * loud, 0.7)); }
            if past(s.home) {
                o.since = 0.0;
                heard.push(("arm.mill.press_home", comes(foot, COMES), loud, if o.down { 0.78 } else { 1.1 }));
                if o.down {
                    heard.push(("arm.mill.still", m.eye, 1.0, 0.30));
                    knocks.extend(o.feet.iter().copied());
                }
            }
            // ---- the slabs run, and whoever falls has wind about them
            let runs = |on: f32, off: f32| u > on && u < off;
            let key = WAY | h.no << 32 | 0x3000_0001 + 2 * k as u64;
            if runs(0.0, s.out) || runs(s.home, s.within) { hums.push((key, "arm.on.mill.crane", comes(if u < s.out { edge } else { foot }, 12.0), 0.42 * loud, 0.72)); }
            if runs(s.falls, s.home) {
                let v = s.down(u).1 * fall::STOREY;
                hums.push((key + 1, "arm.on.mill.chainrun", comes(edge.lerp(foot, s.down(u).0), 8.0), (0.15 + 0.15 * v).min(1.0) * loud, 0.7 + 0.11 * v));
            }
        }
        self.breathes(m.air.calm());
        m.heard.append(&mut heard);
        m.hums.append(&mut hums);
        if knocks.is_empty() { return; }
        for p in &knocks {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(u: f32) -> One {
        One { down: true, s: Stroke::default(), feet: vec![Vec3::ZERO], edges: vec![Vec3::Y * 7.0], u, since: 9.0 }
    }

    /// Without current the dark comes down the hall from the street: whoever stands at the fires still has light when it has gone out over the others, and of two bells side by side the right one is the last.
    #[test]
    fn the_dark_comes_down_the_hall() {
        let lamp = |a: f32, b: f32| Vec3::new(92.0 - a, -34.0, b);
        let w = Walls { front: 46.0, ..Default::default() };
        assert_eq!([31.0, 45.0, 61.0, 77.0].map(|b| w.dark(lamp(36.0, b))), [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(w.dark(lamp(56.0, 45.0)), 1.0);
        assert_eq!(Walls::default().dark(lamp(36.0, 31.0)), 1.0, "as long as there is current there is light");
    }
    /// Before the walls move the light goes down, slowly, for as long as they hang there; when they are let go of it is there at a stroke; and long before the next time everything is as it was.
    #[test]
    fn the_house_holds_its_breath() {
        let s = Stroke::default();
        let at = |u: f32| { let mut w = Walls { of: vec![row(u)], ..Default::default() }; w.breathes(false); w.dark(Vec3::ONE * 50.0) };
        let hangs: Vec<f32> = (0..=20).map(|i| at(s.out + (s.falls - s.out - 0.01) * i as f32 / 20.0)).collect();
        assert!(hangs.windows(2).all(|p| p[1] <= p[0]) && hangs[20] < 0.45, "{hangs:?}");
        assert!(at(s.falls + 0.1) > 1.0);
        assert_eq!((at(60.0), at(120.0), at(f32::MAX)), (1.0, 1.0, 1.0));
    }
    /// A row and a road hang in the same beats, though the road has set out four beats later; and when a road goes by itself nobody but those beside it holds their breath.
    #[test]
    fn a_road_by_itself_is_a_small_thing() {
        let road = |u: f32| One { down: false, s: Stroke::ROAD, u, ..row(0.0) };
        let held = |v: Vec<One>| { let mut w = Walls { of: v, ..Default::default() }; w.breathes(false); w.held() };
        assert_eq!(held(vec![row(11.0), road(7.0)]), held(vec![row(11.0)]));
        assert!(held(vec![row(200.0), road(7.0)]) < 0.35);
        assert_eq!((row(0.0).s.falls, row(0.0).s.home), (Stroke::ROAD.falls + 4.0, Stroke::ROAD.home + 4.0));
    }
}
