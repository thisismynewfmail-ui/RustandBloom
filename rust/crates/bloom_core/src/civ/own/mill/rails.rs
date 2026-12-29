//! The rail that frames hang from: the Line, that winds down the walls of the shaft past every floor, goes out over the fires at the bottom and winds up again between its own turns; and on
//! every floor with work for whole people a loop round the gallery, with a spur into each bay.
//!
//! Seen from above the Line goes down against the clock and the loops go with it. So whoever leaves the Line at the south-west corner has gone past every bay of the floor when they come back
//! to it a few metres further on, and no rail ever crosses another at the same height.

use super::numbers::*;
use bloom_mill::station::dock;
use bloom_mill::track::Track;
use glam::{Affine3A, Vec3};

/// How far under it a frame with somebody in it reaches; and how far up from one turn of the Line to the other, that goes the other way.
pub const HANGS: f32 = 2.9;
const APART: f32 = 3.5;

/// The rail over a floor.
pub fn height(floor: i32) -> f32 {
    floor as f32 + 1.0 + dock::RAIL
}
/// Soft at both ends, straight between.
fn ramp(t: f32) -> f32 {
    const E: f32 = 0.10;
    let t = t.clamp(0.0, 1.0);
    if t < E { t * t / (2.0 * E * (1.0 - E)) } else if t > 1.0 - E { 1.0 - (1.0 - t).powi(2) / (2.0 * E * (1.0 - E)) } else { (t - E * 0.5) / (1.0 - E) }
}
/// A closed course round four corners `[x0, z0, x1, z1]`, with the clock as one sees it from above, from the end of its south side on.
pub fn round([x0, z0, x1, z1]: [f32; 4], r: f32) -> Track {
    Track::new(&[Vec3::new(x0, 0.0, z1), Vec3::new(x0, 0.0, z0), Vec3::new(x1, 0.0, z0), Vec3::new(x1, 0.0, z1)], r, true)
}
/// Part of a circle on the flat: its middle, how large, from one angle to another (degrees; 0 east, 90 south).
fn arc(c: (f32, f32), r: f32, from: f32, to: f32) -> Vec<Vec3> {
    let n = ((to - from).abs() / 15.0).ceil() as i32;
    (0..=n).map(|i| { let a = (from + (to - from) * i as f32 / n as f32).to_radians(); Vec3::new(c.0 + a.cos() * r, 0.0, c.1 + a.sin() * r) }).collect()
}
fn at_height(v: Vec<Vec3>, y: f32) -> Vec<Vec3> {
    v.into_iter().map(|p| Vec3::new(p.x, y, p.z)).collect()
}

pub struct Rails<'a> {
    h: &'a House,
    line: Track,
    /// where on it the switch off a floor is; and how far it is from there to the switch back on
    s0: f32,
    by: f32,
    turns: Vec<i32>,
}
impl Rails<'_> {
    pub fn new(h: &House) -> Rails<'_> {
        let [x0, _, _, z1] = h.line;
        let line = round(h.line, h.turn);
        let s0 = line.near(Vec3::new(x0, 0.0, z1 - h.turn)).0;
        let j = line.near(Vec3::new(h.meet, 0.0, z1)).0;
        let by = (s0 - j).rem_euclid(line.long());
        Rails { h, line, s0, by, turns: h.turns.to_vec() }
    }
    /// The floor a switch is called after ("S14": -14; "40" is the breaking deck in both houses), and which turn ends there.
    fn turn(&self, name: &str) -> usize {
        let f: i32 = name[1..].parse().expect("a floor");
        let f = if f == 40 { self.h.breaking() } else { -f };
        self.turns.iter().position(|t| *t == f).unwrap_or_else(|| panic!("no floor for {name}"))
    }
    pub fn floor(&self, name: &str) -> i32 {
        self.turns[self.turn(name)]
    }
    /// How far down the Line a switch is.
    fn along(&self, name: &str) -> f32 {
        self.turn(name) as f32 * self.line.long() + if name.starts_with('J') { self.by } else { 0.0 }
    }
    /// The way down, so far from the switch off the topmost floor.
    fn down(&self, u: f32) -> Vec3 {
        let l = self.line.long();
        let i = ((u / l).floor().max(0.0) as usize).min(self.turns.len() - 1);
        let v = u - i as f32 * l;
        let (a, b) = (height(self.turns[i]), height(self.turns[(i + 1).min(self.turns.len() - 1)]));
        self.line.at(self.s0 - u).0.with_y(a + (b - a) * ramp((v - self.by) / (l - self.by)))
    }
    /// The same place on the way up: midway between two turns of the way down.
    fn mid(&self, u: f32) -> Vec3 {
        let (p, l) = (self.down(u), self.line.long());
        let next = u + l;
        p.with_y(if next <= (self.turns.len() - 1) as f32 * l { (p.y + self.down(next).y) * 0.5 } else { p.y - APART })
    }
    pub fn switch(&self, name: &str) -> Vec3 {
        self.down(self.along(name))
    }
    /// From one switch of the Line down to another.
    pub fn between(&self, a: &str, b: &str) -> Vec<Vec3> {
        let (a, b) = (self.along(a), self.along(b));
        let n = ((b - a).abs() / 0.6).ceil().max(1.0) as i32;
        (0..=n).map(|i| self.down(a + (b - a) * i as f32 / n as f32)).collect()
    }
    /// From the breaking deck once round over the pit and out over the fires, rising a little; and up again between the turns of the way down: the points of both, and at which of them the
    /// one becomes the other.
    pub fn home(&self) -> (Vec<Vec3>, Vec<Vec3>) {
        let [x0, z0, x1, z1] = self.h.line;
        let r = self.h.turn;
        let l = self.line.long();
        let deck = height(self.h.breaking());
        let (inner, k) = (if self.h.kuro { 1.6 } else { 1.7 }, if self.h.kuro { 1.35 } else { 1.6 });
        let [i0, j0, i1, j1] = [x0 + inner, z0 + inner, x1 - inner, z1 - inner];
        let mid = (x0 + x1) * 0.5;
        // ---- on round from the last switch to the north side, through the middle over the pit, out over the fires, and back
        let start = self.down(self.along("J40"));
        let mut v: Vec<Vec3> = vec![start.with_y(0.0), Vec3::new(x1 - r, 0.0, z1)];
        v.extend(arc((x1 - r, z1 - r), r, 90.0, 0.0));
        v.extend(arc((x1 - r, z0 + r), r, 0.0, -90.0));
        v.extend(arc((mid + k, z0 + k), k, -90.0, -180.0));
        let out = self.h.d as f32 - 3.2;
        v.extend(arc((mid - k, out - k), k, 0.0, 90.0));
        v.extend(arc((i0 + k, out - k), k, 90.0, 180.0));
        v.push(Vec3::new(i0, 0.0, z1 + 1.2));
        let t = Track::new(&v, 0.0, false);
        // (it has to be over itself by the time it comes to the south side again, and under the turn above that: three metres are all there is, and it stays there)
        let cross = (0..(t.long() * 4.0) as i32).map(|i| i as f32 * 0.25).filter(|s| *s > 14.0).min_by(|a, b| { let d = |s: f32| t.at(s).0.distance(Vec3::new(mid, 0.0, z1)); d(*a).total_cmp(&d(*b)) }).unwrap_or(14.0);
        let begin = cross - (z1 - z0) + k * 0.4;
        let rise = |s: f32| deck + 3.0 * ramp((s - begin) / (cross - 0.8 - begin));
        let m = (t.long() / 0.6).ceil() as i32;
        let fires: Vec<Vec3> = (0..=m).map(|i| { let s = t.long() * i as f32 / m as f32; t.at(s).0.with_y(rise(s)) }).collect();
        // ---- once round inside the way down, then between its turns, and at the top through the middle to the first switch
        let foot = fires[fires.len() - 1];
        let ring = round([i0, j0, i1, j1], (r - 0.1).min((i1 - i0) * 0.45));
        let enter = ring.near(Vec3::new(i0, 0.0, j1 - r)).0;
        // (up there: the turn of the way down it comes to after its round, reckoned from above)
        let goal = self.line.near(Vec3::new(x0, 0.0, z0 + r + 1.0)).0;
        let turn_of = |y: f32| (0..self.turns.len()).rev().map(|i| i as f32 * l + (self.s0 - goal).rem_euclid(l)).find(|u| self.mid(*u).y > y).unwrap_or(l);
        let u0 = turn_of(foot.y + 3.0);
        let y0 = self.mid(u0).y;
        let mut p: Vec<(Vec3, bool)> = vec![(foot, false), (Vec3::new(i0, 0.0, j1 - r), false)];
        let laps = ring.long();
        let q = (laps / 0.7) as i32;
        for i in 1..=q { p.push((ring.at(enter + (laps - 1.5) * i as f32 / q as f32).0, false)); }
        p.push((self.line.at(goal - 2.2).0.lerp(ring.at(enter + laps).0, 0.35), false));
        p.push((self.line.at(goal).0, false));
        let round = Track::new(&p.iter().map(|q| q.0.with_y(0.0)).collect::<Vec<_>>(), 0.0, false);
        let m = (round.long() / 0.6).ceil() as i32;
        let mut up: Vec<Vec3> = (0..=m).map(|i| { let s = i as f32 / m as f32; round.at(round.long() * s).0.with_y(foot.y + (y0 - foot.y) * s) }).collect();
        // (as far as the west side of the topmost turn; there is nothing over it any more)
        let n = (u0 / 0.6).ceil() as i32;
        for i in 1..=n { up.push(self.mid(u0 * (1.0 - i as f32 / n as f32))); }
        let to = height(self.turns[0]);
        let mut w: Vec<Vec3> = vec![up[up.len() - 1].with_y(0.0), Vec3::new(x0, 0.0, z0 + r)];
        w.extend(arc((x0 + r, z0 + r), r, 180.0, 270.0));
        w.extend(arc((mid + 0.3 - k, z0 + k), k, -90.0, 0.0));
        let flat = Track::new(&w, 0.0, false).long();
        w.push(Vec3::new(mid + 0.3, 0.0, z0 + k + 1.0));
        w.push(Vec3::new(x0 + 0.05, 0.0, z1 - r - 1.4));
        w.push(self.switch("S7").with_y(0.0));
        let t = Track::new(&w, 0.0, false);
        let from = up[up.len() - 1].y;
        let m = (t.long() / 0.5).ceil() as i32;
        for i in 1..=m { let s = t.long() * i as f32 / m as f32; up.push(t.at(s).0.with_y(from + (to - from) * ramp(s / (flat - 1.0)))); }
        (soft(fires), soft(up))
    }
    /// The loop of a floor, from its switch off the Line past every bay and back on to it.
    pub fn round_floor(&self, floor: i32) -> Track {
        let ([x0, _, _, z1], [a0, b0, a1, b1]) = (self.h.line, self.h.loop_);
        let r = self.h.turn;
        const Q: f32 = 1.0;
        let k = (x0 - a0 - Q).clamp(0.8, 1.4);
        let j = self.h.meet;
        let mut v = vec![Vec3::new(x0, 0.0, z1 - r)];
        // out of the shaft to the south, and westward along its edge
        v.extend(arc((x0 - k, b1 - k), k, 0.0, 90.0));
        v.extend(arc((a0 + Q, b1 - Q), Q, 90.0, 180.0));
        v.extend(arc((a0 + Q, b0 + Q), Q, 180.0, 270.0));
        v.extend(arc((a1 - Q, b0 + Q), Q, 270.0, 360.0));
        v.extend(arc((a1 - Q, b1 - Q), Q, 0.0, 90.0));
        let c = (b1 - z1) * 0.5;
        v.extend(arc((j, z1 + c), c, 90.0, 270.0));
        Track::new(&at_height(v, height(floor)), 0.0, false)
    }
    /// Where a loop comes to the switch before a bay, metres along it: whose gate that is, in the house's own room.
    pub fn before(&self, t: &Track, gate: Vec3) -> f32 {
        (t.near(gate).0 - 1.6).max(0.4)
    }
}
/// The corners taken off a row of points that are close together.
fn soft(v: Vec<Vec3>) -> Vec<Vec3> {
    let mut v = v;
    for _ in 0..3 { for i in 1..v.len() - 1 { v[i] = (v[i - 1] + v[i] * 2.0 + v[i + 1]) * 0.25; } }
    v
}
/// From a switch on a loop to the gate of a bay: which way that is, and where on the loop.
pub fn spur_in(t: &Track, s: f32, gate: Vec3, into: Vec3) -> Track {
    Track::new(&[t.at(s).0, t.at(s + 0.7).0, gate - into * 0.75, gate], 0.9, false)
}
/// From where a frame hangs in a bay out again, on to the loop, and along it as far as the next switch.
pub fn spur_out(t: &Track, at: &Affine3A, dock_: Vec3, to: f32) -> Track {
    let w = dock::way_out();
    let mut v = vec![dock_];
    let c = at.transform_point3(Vec3::from(w[1])).with_y(dock_.y);
    let e = at.transform_point3(Vec3::from(w[2])).with_y(dock_.y);
    let o = (e - c).normalize_or(Vec3::Z);
    if c.distance(dock_) > 0.3 { v.push(c); }
    v.push(e + o * 0.3);
    let s = t.near(e).0;
    let mut q = (s + 1.5).min(to - 0.05);
    while q < to { v.push(t.at(q).0); q += 0.5; }
    v.push(t.at(to).0);
    Track::new(&v, 0.9, false)
}
