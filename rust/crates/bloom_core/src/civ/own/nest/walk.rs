//! How one gets about in a nest on foot. Nobody finds the way from the yard to a cell on the lowest floor by trying every square metre: whoever lives there knows the stairs, and whoever is led there is led; so there is a net of
//! places, each in sight of the next, and [`route`] looks for the shortest way through it.

use super::numbers::*;
use glam::Vec3;
use std::sync::OnceLock;

/// A place one goes by, and which others one gets to from there without having to think.
pub struct Net {
    pub at: Vec<Vec3>,
    pub to: Vec<Vec<(u16, f32)>>,
}

fn feet(f: i32) -> f32 {
    f as f32 + 1.0
}

struct Weaver { names: Vec<String>, net: Net }
impl Weaver {
    fn at(&mut self, n: &str, x: f32, f: i32, z: f32) -> usize {
        self.names.push(n.into());
        self.net.at.push(Vec3::new(x, feet(f), z));
        self.net.to.push(vec![]);
        self.net.at.len() - 1
    }
    fn i(&self, n: &str) -> usize {
        self.names.iter().position(|q| q == n).unwrap_or_else(|| panic!("no place in a nest is called {n:?}"))
    }
    /// One after the other, there and back.
    fn tie(&mut self, v: &[&str]) {
        for w in v.windows(2) {
            let (a, b) = (self.i(w[0]), self.i(w[1]));
            let d = self.net.at[a].distance(self.net.at[b]) + (self.net.at[a].y - self.net.at[b].y).abs() * 0.8;
            self.net.to[a].push((b as u16, d));
            self.net.to[b].push((a as u16, d));
        }
    }
}

fn weave() -> Net {
    let mut w = Weaver { names: vec![], net: Net { at: vec![], to: vec![] } };
    // ---- the yard
    for (n, x, z) in [("out", 48.0, -4.0), ("gate", 48.0, 6.5), ("yard", 48.0, 21.0), ("yard w", 32.0, 36.0), ("yard e", 64.0, 36.0), ("yard s", 48.0, 52.0), ("cages w", 20.0, 52.0), ("cages e", 76.0, 52.0), ("mouth", 48.0, 66.0), ("pad", 48.0, 36.0), ("back w", 24.0, 82.0), ("back e", 72.0, 82.0)] { w.at(n, x, YARD, z); }
    w.tie(&["out", "gate", "yard", "yard w", "yard s", "mouth"]);
    w.tie(&["yard", "yard e", "yard s"]);
    w.tie(&["yard", "pad", "yard s"]);
    w.tie(&["yard w", "cages w", "yard s", "cages e", "yard e"]);
    w.tie(&["cages w", "back w"]);
    w.tie(&["cages e", "back e"]);
    // ---- down the throat, and where one is received
    for (n, x, z) in [("sill", 48.0, 86.6), ("sill w", 41.8, 87.0), ("sill e", 54.2, 87.0), ("edge w", 41.8, 80.6), ("edge e", 54.2, 80.6), ("edge", 48.0, 80.0), ("scales", 36.5, 93.0), ("tellers", 57.0, 93.0), ("sill back", 48.0, 102.0)] { w.at(n, x, SILL, z); }
    w.tie(&["mouth", "sill"]);
    w.tie(&["sill", "sill w", "edge w", "edge"]);
    w.tie(&["sill", "sill e", "edge e", "edge"]);
    w.tie(&["sill w", "scales", "sill back", "tellers", "sill e"]);
    // ---- the great stair, and the bridges half way down
    let half = (BRIDGE_Z.0 + BRIDGE_Z.1 + 1) as f32 * 0.5;
    for (n, x) in [("bridge", 48.0), ("bridge w", 40.0), ("bridge e", 56.0), ("balcony w", 34.8), ("balcony e", 61.2)] { w.at(n, x, LOFT, half); }
    w.at("foot", 48.0, NAVE, 53.6);
    w.tie(&["edge", "bridge", "foot"]);
    w.tie(&["balcony w", "bridge w", "bridge", "bridge e", "balcony e"]);
    // ---- the hall
    for (n, x, z) in [("hall 3", 48.0, 45.0), ("hall 2", 48.0, 33.6), ("pool w", 38.3, 26.0), ("pool e", 57.7, 26.0), ("by the pool w", 40.4, 33.6), ("by the pool e", 55.6, 33.6), ("far side w", 40.4, 18.2), ("far side e", 55.6, 18.2), ("hall 0", 48.0, 17.6), ("altar", 48.0, 16.4), ("under", 48.0, 75.0)] { w.at(n, x, NAVE, z); }
    w.tie(&["foot", "hall 3", "hall 2", "by the pool w", "pool w", "far side w", "hall 0", "altar"]);
    w.tie(&["hall 2", "by the pool e", "pool e", "far side e", "hall 0"]);
    for (side, s) in ["w", "e"].into_iter().enumerate() {
        let out = if side == 0 { -1.0 } else { 1.0 };
        for n in 0..5 {
            let (x, z) = bay(side, n);
            let gate = if side == 0 { 33.0 } else { 63.0 };
            w.at(&format!("wall {s}{n}"), 48.0 + out * 8.9, NAVE, z);
            w.at(&format!("arch {s}{n}"), gate, NAVE, z);
            w.at(&format!("bay {s}{n}"), x - out * 8.2, NAVE, z);
            w.at(&format!("back {s}{n}"), x + out * 10.6, NAVE, z + 5.0);
            w.at(&format!("by {s}{n}"), x - out * 8.2, NAVE, z + 5.4);
            w.tie(&[&format!("wall {s}{n}"), &format!("arch {s}{n}"), &format!("bay {s}{n}"), &format!("by {s}{n}"), &format!("back {s}{n}")]);
            // ---- and over that the loft
            w.at(&format!("rail {s}{n}"), if side == 0 { 34.4 } else { 61.6 }, LOFT, z);
            w.at(&format!("door {s}{n}"), if side == 0 { 30.2 } else { 65.8 }, LOFT, z);
            w.at(&format!("loft {s}{n}"), x, LOFT, z);
            w.tie(&[&format!("rail {s}{n}"), &format!("door {s}{n}"), &format!("loft {s}{n}")]);
            if n > 0 {
                w.tie(&[&format!("wall {s}{}", n - 1), &format!("wall {s}{n}")]);
                w.tie(&[&format!("rail {s}{}", n - 1), &format!("rail {s}{n}")]);
            }
        }
        w.tie(&[&format!("far side {s}"), &format!("wall {s}0")]);
        w.tie(&[&format!("by the pool {s}"), &format!("wall {s}1")]);
        w.tie(&["hall 3", &format!("wall {s}2")]);
        w.tie(&["foot", &format!("wall {s}2")]);
        w.tie(&["under", &format!("wall {s}4")]);
        w.tie(&[&format!("pool {s}"), &format!("wall {s}1")]);
        w.tie(&[&format!("rail {s}3"), &format!("balcony {s}"), &format!("rail {s}4")]);
    }
    // ---- the small stairs: out of a bay, round once, and out on the other floor
    for (i, (x, z, run, low, high)) in STAIRS.into_iter().enumerate() {
        let (s, side) = if x < 48 { ("w", 0) } else { ("e", 1) };
        let (inn, z0, z1) = (if side == 0 { 8.4 } else { 87.6 }, z as f32 + 0.5, (z + run + 1) as f32 + 0.5);
        for (n, f) in [("low", low), ("high", high)] {
            w.at(&format!("stair {i} {n}"), inn, f, z0);
            w.at(&format!("stair {i} {n} on"), x as f32 + if n == "low" { 0.5 } else { -0.5 }, f, z0);
        }
        w.at(&format!("stair {i} turn"), x as f32, low + run, z1);
        w.tie(&[&format!("stair {i} low"), &format!("stair {i} low on"), &format!("stair {i} turn"), &format!("stair {i} high on"), &format!("stair {i} high")]);
        if low == LOW { w.tie(&[&format!("stair {i} high"), &format!("back {s}2")]); } else { w.tie(&[&format!("stair {i} low"), &format!("back {s}3")]); w.tie(&[&format!("stair {i} high"), &format!("loft {s}3")]); }
    }
    // ---- and at the bottom of it all
    for (n, x, z) in [("stoke w", 11.0, 47.0), ("stoke 1", 31.0, 54.0), ("stoke 2", 48.0, 53.0), ("stoke 3", 65.4, 53.0), ("stoke e", 85.0, 47.0), ("stoke 4", 65.4, 74.0), ("stoke 5", 30.0, 74.0), ("stoke 6", 12.6, 74.0), ("stoke 7", 12.6, 63.0)] { w.at(n, x, LOW, z); }
    w.tie(&["stair 0 low", "stoke w", "stoke 1", "stoke 2", "stoke 3", "stoke e", "stair 1 low"]);
    w.tie(&["stoke 3", "stoke 4", "stoke 5", "stoke 6", "stoke 7", "stoke w"]);
    // (and up on the catwalks along the great duct: the steps to them are at the cone)
    for (s, z) in [("n", 58.5), ("s", 68.5)] {
        w.at(&format!("cat {s} foot"), 64.2, LOW, z);
        w.at(&format!("cat {s} top"), 55.6, LOW + 5, z);
        w.at(&format!("cat {s} mid"), 36.0, LOW + 5, z);
        w.at(&format!("cat {s} end"), 9.0, LOW + 5, z);
        w.tie(&[&format!("cat {s} foot"), &format!("cat {s} top"), &format!("cat {s} mid"), &format!("cat {s} end")]);
    }
    w.tie(&["stoke 3", "cat n foot"]);
    w.tie(&["stoke 4", "cat s foot"]);
    for (i, x) in GAPS.into_iter().enumerate() {
        w.at(&format!("gap {i}"), x as f32 + 0.5, LOW, 42.0);
        w.at(&format!("to gap {i}"), x as f32 + 0.5, LOW, 47.0);
        w.at(&format!("floor {i}"), x as f32 + 0.5, LOW, if i == 1 { 30.4 } else { 34.0 });
    }
    w.tie(&["stoke 1", "to gap 0", "gap 0", "floor 0", "floor 1"]);
    w.tie(&["stoke 2", "to gap 1", "gap 1", "floor 1", "floor 2"]);
    w.tie(&["stoke 3", "to gap 2", "gap 2", "floor 2"]);
    w.tie(&["stoke w", "to gap 0"]);
    w.tie(&["stoke e", "to gap 2"]);
    for (i, z) in [10.4f32, 20.0, 30.0].into_iter().enumerate() {
        w.at(&format!("row {i} w"), 11.0, LOW, z);
        w.at(&format!("row {i} m"), 48.0, LOW, z);
        w.at(&format!("row {i} e"), 86.0, LOW, z);
        w.tie(&[&format!("row {i} w"), &format!("row {i} m"), &format!("row {i} e")]);
        if i > 0 { for q in ["w", "e"] { w.tie(&[&format!("row {} {q}", i - 1), &format!("row {i} {q}")]); } }
    }
    w.tie(&["floor 0", "row 2 w"]);
    w.tie(&["floor 1", "row 2 m"]);
    w.tie(&["floor 2", "row 2 e"]);
    w.net
}
pub fn net() -> &'static Net {
    static N: OnceLock<Net> = OnceLock::new();
    N.get_or_init(weave)
}

/// The floor under one's feet: which of them it is.
pub fn floor(y: f32) -> usize {
    FLOORS.iter().rposition(|f| y > *f as f32 + 0.3).unwrap_or(0)
}
/// Is that on one of the stairs, or on the way on to one?
pub fn on_a_stair(p: Vec3) -> bool {
    let within = |x0: i32, x1: i32, z0: i32, z1: i32| p.x > x0 as f32 - 1.0 && p.x < x1 as f32 + 2.0 && p.z > z0 as f32 - 1.0 && p.z < z1 as f32 + 2.0;
    let (g, t) = (GREAT_STAIR, THROAT);
    p.y < 0.6 && (within(g.0, g.1, g.2, g.2 + g.3 - 1) || within(t.0, t.1, t.2 - t.3 + 1, t.2)) || STAIRS.iter().any(|(x, z, run, low, high)| within(x - 1, *x, *z, z + run + 1) && p.y > *low as f32 && p.y < *high as f32 + 3.0)
}
/// Which wall one is behind: two places with the same number are in one room, or one sees from the one to the other.
fn room(p: Vec3) -> (usize, u8) {
    let f = floor(p.y);
    let (x, z) = (p.x, p.z);
    let r = match FLOORS[f] {
        NAVE | LOFT => {
            let side = if x < 32.0 { 1 } else if x > 64.0 { 2 } else { 0 };
            if side == 0 { 0 } else { side * 8 + BAY_Z.iter().position(|b| z < b.1 as f32 + 1.5).unwrap_or(4) as u8 }
        }
        LOW => if z < 41.5 { 1 } else { 2 },
        _ => 0,
    };
    (f, r)
}

/// The way from one place in it to another, in the nest's own room, from place to place; nothing, if one simply walks there.
pub fn route(from: Vec3, to: Vec3) -> Vec<Vec3> {
    let n = net();
    let (a, b) = (room(from), room(to));
    let flat = |p: Vec3, q: Vec3| (p.x - q.x).hypot(p.z - q.z);
    if a == b && (from.y - to.y).abs() < 2.0 && (flat(from, to) < 16.0 || FLOORS[a.0] != LOW && a.1 != 0) { return vec![]; }
    // (whoever is on a stair goes to its nearer end first; everybody else to whatever they see)
    let near = |p: Vec3, r: (usize, u8)| -> Vec<(usize, f32)> {
        let on = on_a_stair(p);
        let mut v: Vec<(usize, f32)> = n.at.iter().enumerate().filter(|(_, q)| on || room(**q) == r).map(|(i, q)| (i, flat(p, *q) + (p.y - q.y).abs() * 2.0)).collect();
        v.sort_by(|a, b| a.1.total_cmp(&b.1));
        v.truncate(if on { 2 } else { 4 });
        v
    };
    let (s, e) = (near(from, a), near(to, b));
    if s.is_empty() || e.is_empty() { return vec![]; }
    let mut d = vec![f32::MAX; n.at.len()];
    let mut by = vec![usize::MAX; n.at.len()];
    let mut open: Vec<usize> = vec![];
    for (i, k) in &s { d[*i] = *k; open.push(*i); }
    while let Some(k) = (0..open.len()).min_by(|a, b| d[open[*a]].total_cmp(&d[open[*b]])) {
        let i = open.swap_remove(k);
        for (j, l) in &n.to[i] {
            let j = *j as usize;
            if d[i] + l < d[j] { d[j] = d[i] + l; by[j] = i; if !open.contains(&j) { open.push(j) } }
        }
    }
    let Some((end, _)) = e.iter().filter(|q| d[q.0] < f32::MAX).min_by(|a, b| (d[a.0] + a.1).total_cmp(&(d[b.0] + b.1))) else { return vec![] };
    let mut v = vec![n.at[*end]];
    let mut i = *end;
    while by[i] != usize::MAX { i = by[i]; v.push(n.at[i]); }
    v.reverse();
    // (nobody goes back to a place that lies behind them)
    if v.len() > 1 && a == room(v[1]) && !on_a_stair(from) && flat(from, v[1]) < flat(v[0], v[1]) { v.remove(0); }
    v
}
/// The same, for somebody who may be outside the wall: there is one way in, and that is the gate.
pub fn way(from: Vec3, to: Vec3) -> Vec<Vec3> {
    let outside = |p: Vec3| p.y > -2.0 && super::yard::out(p.x, p.z) > 1.0 && !(p.z < 9.0 && (p.x - 48.0).abs() < 5.0 && p.z > -5.0);
    let (a, b) = (outside(from), outside(to));
    let gate = [Vec3::new(48.0, 1.0, -4.0), Vec3::new(48.0, 1.0, 6.5)];
    match (a, b) {
        (true, true) => vec![],
        (true, false) => { let mut v = gate.to_vec(); v.extend(route(gate[1], to)); v }
        (false, true) => { let mut v = route(from, gate[1]); v.extend([gate[1], gate[0]]); v }
        _ => route(from, to),
    }
}
/// How far that is, in metres.
pub fn far(from: Vec3, to: Vec3) -> f32 {
    let v = route(from, to);
    let mut p = from;
    let mut s = 0.0;
    for q in v.iter().chain([&to]) { s += p.distance(*q); p = *q; }
    s
}
/// Where somebody is who set out from the one place for the other, so much of the way there.
pub fn on_the_way(from: Vec3, to: Vec3, t: f32) -> Vec3 {
    let mut p = vec![from];
    p.extend(route(from, to));
    p.push(to);
    let all: f32 = p.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = all * t.clamp(0.0, 1.0);
    for w in p.windows(2) {
        let l = w[0].distance(w[1]);
        if left <= l { return w[0].lerp(w[1], left / l.max(1e-4)) }
        left -= l;
    }
    to
}
