//! How one gets about in it on foot. Nobody finds the way from the street to a box on the lowest storey by trying every square metre of eight floors: whoever works there knows the four stairs, two to a wall, and on which floors one
//! gets across from the one wall to the other; and so do those who only look for a way there ([`route`], which `life/mill/house.rs` asks).

use super::numbers::{at, WIDE};
use super::STOREYS;
use glam::Vec3;

/// A stair as it stands on the left; on the right it is as in a mirror. Four metres wide and six long, and one gets on and off at the same end on every storey.
pub struct Stair {
    /// between which metres from the wall
    pub a: [i32; 2],
    /// how far from the street that end is, and which way the stair goes from there: 1 towards the fires, -1 towards the street
    pub b: i32,
    pub on: i32,
    /// the highest floor it goes to
    pub top: i32,
}
/// The one at the back, and the one by the street.
pub const STAIRS: [Stair; 2] = [Stair { a: [2, 6], b: 84, on: 1, top: 0 }, Stair { a: [15, 19], b: 24, on: -1, top: 7 }];
/// The floor on which all of them begin.
pub const LOW: i32 = -56;
/// The floors on which one gets across: through the front rooms; round under the square, or over the Knife Edge; over two bridges; and over the floor before the fires.
const ACROSS: [i32; 5] = [0, -7, -14, -28, -49];

impl Stair {
    fn on_the(&self, left: bool, b: f32, y: f32) -> Vec3 {
        let a = (self.a[0] + self.a[1]) as f32 * 0.5;
        at(if left { a } else { WIDE - a }, b, y)
    }
    /// Where one gets on and off on a floor.
    pub fn landing(&self, left: bool, f: i32) -> Vec3 {
        self.on_the(left, self.b as f32 + 0.5, f as f32 + 1.0)
    }
    /// Where it turns, between that floor and the next one up. (Four steps and three, and on the next storey three and four.)
    fn turn(&self, left: bool, f: i32) -> Vec3 {
        let steps = if (f - LOW) / 7 % 2 == 0 { 4 } else { 3 };
        self.on_the(left, (self.b + self.on * 5) as f32 + 0.5, (f + steps + 1) as f32)
    }
    /// From the one floor to the other, landing by landing.
    fn walk(&self, left: bool, from: i32, to: i32) -> Vec<Vec3> {
        let (low, high) = (from.min(to), from.max(to));
        let mut v = vec![self.landing(left, low)];
        for f in (low..high).step_by(7) { v.extend([self.turn(left, f), self.landing(left, f + 7)]); }
        if from > to { v.reverse(); }
        v
    }
}
/// Which storey one is on with one's feet so high.
pub fn floor(y: f32) -> i32 {
    if y > 7.5 { return 7; }
    STOREYS.into_iter().find(|f| y > *f as f32 + 0.3).unwrap_or(LOW)
}
/// Is that on one of the stairs, or before its door?
pub fn on_a_stair(p: Vec3) -> bool {
    let a = if p.x > WIDE * 0.5 { WIDE - p.x } else { p.x };
    STAIRS.iter().any(|s| { let (b0, b1) = (s.b.min(s.b + 5 * s.on) as f32, s.b.max(s.b + 5 * s.on) as f32 + 1.0); a > s.a[0] as f32 - 1.0 && a < s.a[1] as f32 + 1.0 && p.z > b0 - 1.0 && p.z < b1 + 1.0 })
}
/// The way from one place in the house to another, in the house's own room, from landing to landing: nothing, if one walks there over one and the same floor. Whoever is in the street is on the floor of the street.
pub fn route(from: Vec3, to: Vec3) -> Vec<Vec3> {
    let out = |p: Vec3| p.x < 0.0 || p.z < 0.0 || p.x > WIDE || p.z > WIDE;
    let on = |p: Vec3| if out(p) { 0 } else { floor(p.y) };
    let (i, j) = (on(from), on(to));
    let left = |p: Vec3| p.x > WIDE * 0.5;
    let (l, r) = (left(from), left(to));
    if i == j && (l == r || ACROSS.contains(&i)) { return vec![]; }
    let flat = |p: Vec3, q: Vec3| (p.x - q.x).hypot(p.z - q.z);
    // (a storey on a stair is as far as sixteen metres on the flat)
    let high = |a: i32, b: i32| (a - b).abs() as f32 * 2.3;
    let mut best: Option<(f32, Vec<Vec3>)> = None;
    let mut take = |far: f32, v: Vec<Vec3>| if best.as_ref().is_none_or(|b| far < b.0) { best = Some((far, v)); };
    // ---- by one stair
    for side in [true, false] {
        // (whoever begins on the other side has to be able to get to it, and so has whoever ends there)
        if side != l && !ACROSS.contains(&i) || side != r && !ACROSS.contains(&j) { continue; }
        for s in STAIRS.iter().filter(|s| i <= s.top && j <= s.top) { take(flat(from, s.landing(side, i)) + high(i, j) + flat(s.landing(side, j), to), s.walk(side, i, j)); }
    }
    // ---- by two, and over a floor between them
    if l != r {
        for c in ACROSS.into_iter().filter(|c| *c != i && *c != j) {
            for s in STAIRS.iter().filter(|s| i <= s.top) { for t in STAIRS.iter().filter(|t| j <= t.top) {
                let (a, b) = (s.landing(l, c), t.landing(r, c));
                let far = flat(from, s.landing(l, i)) + high(i, c) + flat(a, b) + high(c, j) + flat(t.landing(r, j), to);
                take(far, s.walk(l, i, c).into_iter().chain(t.walk(r, c, j)).collect());
            } }
        }
    }
    best.map_or(vec![], |b| b.1)
}
