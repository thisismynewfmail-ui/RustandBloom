//! What runs on the lines over the streets.
//!
//! A line is there because a town was laid out with it (`town::run`), and a train goes along it from the day on which somebody first looks: round and round, if it
//! comes back to where it began, and otherwise to the end of it and back again. It stops wherever there is a platform, for as long as it takes to get in.
//! Nobody drives it. In Meridian three cars with the windows lit, in Kurogane something white that makes no sound, and in the Deepworks what has come up, on its way
//! to be melted.
//!
//! Each car is a part that moves like any other (`civ::mover`): one can stand in it, and is carried along. It is not a building, and nothing of it is saved: where
//! it is comes of what time it is, and of the line.

use super::canvas::{Canvas, Stand};
use super::mover::{Motion, Mover};
use super::place::Placed;
use super::plan::{Order, Plan};
use super::style::*;
use super::town::{run, Town};
use crate::world::block::*;
use crate::world::props::{p, Prop};
use glam::{Quat, Vec3};
use parking_lot::RwLock;
use std::sync::Arc;

/// Metres a second, on the whole; how long it stands at a platform, and at the end of the line; and how far it is from one car to the next.
const FAST: f32 = 9.5;
const WAITS: f32 = 11.0;

/// A line as a train goes along it.
pub struct Course {
    /// so many metres from the beginning, and where that is
    at: Vec<(f32, Vec3)>,
    long: f32,
    /// does it come back to where it began?
    round: bool,
    /// from when to when it goes from which metre to which
    legs: Vec<[f32; 4]>,
    /// how long all of it takes
    every: f32,
    /// from where the cars are measured: the middle of a block by its beginning
    from: Vec3,
}
impl Course {
    /// Where so many metres along it is.
    fn spot(&self, s: f32) -> Vec3 {
        let s = if self.round { s.rem_euclid(self.long) } else { s.clamp(0.0, self.long) };
        let k = self.at.partition_point(|p| p.0 <= s).clamp(1, self.at.len() - 1);
        let (a, b) = (self.at[k - 1], self.at[k]);
        a.1.lerp(b.1, ((s - a.0) / (b.0 - a.0).max(1e-3)).clamp(0.0, 1.0))
    }
    /// How far along it the front of a train is at some moment.
    fn metre(&self, t: f32) -> f32 {
        let t = t.rem_euclid(self.every);
        let k = self.legs.partition_point(|l| l[0] <= t).max(1) - 1;
        let [t0, t1, s0, s1] = self.legs[k];
        let u = ((t - t0) / (t1 - t0).max(0.01)).clamp(0.0, 1.0);
        s0 + (s1 - s0) * u * u * (3.0 - 2.0 * u)
    }
    /// Where a car is that is so far behind the front of it, and which way it looks. It rests on two places, and not on one.
    pub fn car(&self, t: f32, behind: f32) -> (Vec3, Quat) {
        let s = self.metre(t) - behind;
        let (a, b) = (self.spot(s - 3.2), self.spot(s + 3.2));
        let d = b - a;
        ((a + b) * 0.5 - self.from, Quat::from_rotation_y(d.x.atan2(d.z)))
    }
    /// How far any of it is from where it begins.
    pub fn reach(&self) -> f32 {
        self.at.iter().map(|p| p.1.distance(self.from)).fold(0.0, f32::max)
    }
}

static COURSES: RwLock<Vec<Arc<Course>>> = RwLock::new(vec![]);
fn remember(c: Course) -> u32 {
    let mut v = COURSES.write();
    v.push(Arc::new(c));
    v.len() as u32 - 1
}
/// The line a car goes by (`Motion::Track`).
pub fn course(i: u32) -> Option<Arc<Course>> {
    COURSES.read().get(i as usize).cloned()
}

/// A timetable for a line: where its platforms are, and how long the train is.
fn course_of(line: &[Vec3], stops: &[Vec3], train: f32) -> Option<Course> {
    // a place every other metre, with the corners off: nothing that weighs forty tons turns on its heel
    let round = line.len() > 3 && line[0].distance(*line.last()?) < 14.0;
    let mut v: Vec<Vec3> = vec![];
    for q in line.windows(2) { let n = (q[0].distance(q[1]) / 2.0).ceil().max(1.0) as i32; for k in 0..n { v.push(q[0].lerp(q[1], k as f32 / n as f32)); } }
    if !round { v.push(*line.last()?); }
    let n = v.len();
    if n < 20 { return None }
    for _ in 0..2 {
        let was = v.clone();
        for i in 0..n {
            if !round && (i < 4 || i + 4 >= n) { continue }
            v[i] = (-2i32..=2).map(|k| was[(i as i32 + k).rem_euclid(n as i32) as usize]).sum::<Vec3>() / 5.0;
        }
    }
    if round { v.push(v[0]); }
    let mut at = vec![(0.0, v[0])];
    for q in v.windows(2) { let s = at[at.len() - 1].0 + q[0].distance(q[1]); at.push((s, q[1])); }
    let long = at[at.len() - 1].0;
    // ---- from one platform to the next. (A train stands with the middle of it at the middle of that)
    let half = train * 0.5;
    let along = |p: &Vec3| at.iter().map(|q| (Vec3::new(q.1.x - p.x, 0.0, q.1.z - p.z).length(), q.0)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|q| q.0 < 4.0).map(|q| q.1);
    let mut s: Vec<f32> = stops.iter().filter_map(along).map(|s| s + half).filter(|s| round || *s > train + 4.0 && *s < long - 4.0).collect();
    s.sort_by(f32::total_cmp);
    s.dedup_by(|a, b| (*a - *b).abs() < 40.0);
    let mut way: Vec<f32> = vec![];
    if round {
        if s.is_empty() { s.push(half); }
        way.extend(&s);
        way.push(s[0] + long);
    } else {
        if long < train + 60.0 { return None }
        way.push(train + 1.0);
        way.extend(s.iter().filter(|q| **q > train + 30.0 && **q < long - 30.0));
        way.push(long - 1.0);
        let back: Vec<f32> = way.iter().rev().skip(1).copied().collect();
        way.extend(back);
    }
    let (mut legs, mut t) = (vec![], 0.0);
    for q in way.windows(2) {
        let far = (q[1] - q[0]).abs();
        let long = far / FAST + 3.0;
        legs.push([t, t + long, q[0], q[1]]);
        t += long + WAITS;
    }
    let from = at[0].1.floor() + Vec3::new(0.5, 0.0, 0.5);
    Some(Course { at, long, round, legs, every: t, from })
}

type Blocks = Vec<([i16; 3], State)>;

/// A car, eleven metres long: what it is made of, whether it is the first and whether it is the last; and where one sits in it: along the walls, between the doors.
fn car(c: u8, n: i32, first: bool, last: bool) -> (Blocks, Vec<Prop>) {
    let (mut b, mut sits): (Blocks, Vec<Prop>) = (vec![], vec![]);
    if c == DEEP {
        // open, and full of what came up; and in front something that pulls
        if first {
            for z in -2..=2i16 { for x in -1..=1i16 { b.push(([x, 0, z], RUST_HEAVY)); if z > 0 { b.push(([x, 1, z], if x == 0 { RUST_PLATE } else { RIVETED })); } else if z == -2 || x != 0 { b.push(([x, 1, z], RUST_PLATE)); b.push(([x, 2, z], if z == -2 || z == 0 { st(RUST_PLATE, shape::POST) } else { st(GRATE, shape::PANE) })); } } }
            for x in -1..=1i16 { for z in -2..=0i16 { b.push(([x, 3, z], st(RUST_HEAVY, shape::SLAB))); } }
            for y in 2..=3i16 { b.push(([0, y, 1], st(STEEL_DARK, shape::WALL))); }
            b.push(([0, 2, 2], LAMP_WARM));
            return (b, sits);
        }
        let load = [ORE_COPPER, CINDER, ORE_COAL, ORE_IRON][n as usize % 4];
        for z in -2..=2i16 { for x in -1..=1i16 {
            b.push(([x, 0, z], STEEL_DARK));
            let rim = x != 0 || z.abs() == 2;
            b.push(([x, 1, z], if rim { RUST_PLATE } else { load }));
            if !rim { b.push(([x, 2, z], st(load, shape::SLAB))); }
        } }
        return (b, sits);
    }
    let broad: i16 = if c == KURO { 2 } else { 1 };
    let (wall, line, glass, roof) = if c == KURO { (CLAD_WHITE, LED_BLUE, GLASS_DARK, CONCRETE_WHITE) } else { ([CLAD_WHITE, STEEL, CLAD_WHITE][n as usize % 3], CLAD_BLUE, GLASS, STEEL_DARK) };
    let plate = |s: usize| shape::PLATE + s as u16;
    for z in -5..=5i16 {
        let end = z.abs() == 5;
        let (head, tail) = (first && z == 5, last && z == -5);
        let door = matches!(z.abs(), 2 | 3);
        for x in -broad..=broad {
            b.push(([x, 0, z], if c == KURO { CONCRETE_DARK } else { STEEL_DARK }));
            b.push(([x, 4, z], st(roof, if x.abs() == broad || end && c == KURO { shape::SLAB } else { shape::CUBE })));
            let side = x.abs() == broad;
            if side && !door {
                // (thin walls, or there would be no room between them)
                for (y, m) in [(1, wall), (2, glass), (3, line)] { b.push(([x, y, z], st(m, plate(if x < 0 { W } else { E })))); }
            } else if side {
                b.push(([x, 3, z], st(line, shape::SLAB_TOP)));
            }
            // (one can go through from one car to the next, and not out at the front of it)
            if (head || tail) && !side { for (y, m) in [(1, wall), (2, glass), (3, line)] { b.push(([x, y, z], st(m, plate(if head { S } else { N })))); } }
            if (head || tail) && side { b.retain(|q| q.0 != [x, 1, z]); b.push(([x, 1, z], if head { LAMP_WARM } else { NEON_RED })); }
        }
        if z % 3 == 0 && !end { b.push(([0, 3, z], st(LAMP_TUBE, shape::CEIL))); }
    }
    // (a bench is four feet and a half long, and stands with its back to the wall)
    for side in [-1.0f32, 1.0] {
        let x = side * (broad as f32 + 0.5 - 0.125 - 0.27);
        for z in [-0.74f32, 0.74, 4.5, -4.5] {
            if z.abs() > 2.0 && (first && z > 0.0 || last && z < 0.0) { continue }
            sits.push(Prop { id: 0, kind: p::BENCH, pos: [x, 1.0, z], yaw: side * std::f32::consts::FRAC_PI_2, culture: c, tier: 2, seed: n as u32, fill: 1.0, owner: 0 });
        }
    }
    // what holds it on the beam
    if c == KURO { for z in [-4i16, -3, 3, 4] { b.push(([0, -1, z], STEEL_DARK)); for (x, s) in [(-2i16, W), (2, E)] { b.push(([x, -1, z], st(CLAD_BLACK, shape::PANEL + s as u16))); } } }
    b.sort_by_key(|q| q.0);
    b.dedup_by_key(|q| q.0);
    (b, sits)
}

/// Every train of a town. (`town`, and from 60,000 on, is what each goes by among the buildings that have something in them that moves.)
pub fn of(t: &Town) -> Vec<Placed> {
    let c = t.culture;
    let runs: Vec<_> = t.runs.iter().copied().collect();
    let mut out = vec![];
    let mut k = 0;
    while k < runs.len() {
        let sort = runs[k].sort;
        if !matches!(sort, run::IRON | run::BEAM) { k += 1; continue }
        let from = k;
        while k + 1 < runs.len() && runs[k + 1].sort == sort && runs[k + 1].a == runs[k].b { k += 1; }
        // (the wheels are on the rails, and those are on the deck)
        let lift = if sort == run::BEAM { 1.12 } else { 1.14 };
        // (where the deck goes up it does so by whole steps, and the wheels are not to be under it)
        let over = |y: f32| if y.fract().abs() < 0.01 { y.round() } else { y + 0.35 };
        let line: Vec<Vec3> = runs[from..=k].iter().map(|r| Vec3::new(r.a[0], over(r.y[0]) + lift, r.a[1])).chain([Vec3::new(runs[k].b[0], over(runs[k].y[1]) + lift, runs[k].b[1])]).collect();
        k += 1;
        let stops: Vec<Vec3> = runs.iter().filter(|r| r.sort == run::STOP).map(|r| Vec3::new((r.a[0] + r.b[0]) * 0.5, r.y[0], (r.a[1] + r.b[1]) * 0.5)).collect();
        let (cars, step) = if c == DEEP { (8, 6.0) } else { (3, 11.6) };
        let train = cars as f32 * step;
        let Some(way) = course_of(&line, &stops, train) else { continue };
        // one train to every half a mile of it, if it goes round; and one alone on a line that ends
        let many = if way.round { ((way.long / 700.0).round() as i32).clamp(1, 4) } else { 1 };
        let (every, still) = (way.every, way.from);
        let path = remember(way);
        let corner = still.floor();
        let stand = Stand { x: corner.x as i32, y: corner.y as i32, z: corner.z as i32, rot: 0, w: 1, d: 1 };
        for n in 0..many {
            let mut canvas = Canvas::new(1, 1, 1, 0);
            for i in 0..cars {
                let (b, props) = car(c, i, i == 0, i == cars - 1);
                canvas.movers.push(Mover { at: [0.5, 0.0, 0.5], motion: Motion::Track { path, back: step * (i as f32 + 0.5), late: every * n as f32 / many as f32 }, b, props, works: false });
            }
            let order = Order { arch: super::arch::STATION, culture: c, tier: 2, seed: n as u64, attached: [false; 4], w: 1, d: 1, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 };
            out.push(Placed { stand, plan: Arc::new(Plan::new(order, canvas, vec![], 1)) });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A round of four streets with two platforms: it comes round, stands at both, and never leaves the line.
    #[test]
    fn it_stops_where_one_can_get_in() {
        let p = [(0.0, 0.0), (200.0, 0.0), (200.0, 300.0), (0.0, 300.0), (0.0, 0.0)].map(|(x, z)| Vec3::new(x, 12.0, z));
        let c = course_of(&p, &[Vec3::new(100.0, 12.0, 0.0), Vec3::new(100.0, 12.0, 300.0)], 34.8).expect("a line");
        assert!(c.round && (c.long - 1000.0).abs() < 20.0);
        let mut stood = vec![];
        let mut was = c.metre(0.0);
        for k in 1..(c.every * 10.0) as i32 {
            let now = c.metre(k as f32 * 0.1);
            assert!(now >= was - 0.01 && now - was < 1.8, "{was} to {now}");
            if (now - was).abs() < 1e-4 && stood.last().is_none_or(|s: &f32| (s - now).abs() > 5.0) { stood.push(now); }
            was = now;
            let (at, _) = c.car(k as f32 * 0.1, 5.8);
            let q = at + c.from;
            let on = p.windows(2).map(|w| { let d = w[1] - w[0]; let u = ((q - w[0]).dot(d) / d.length_squared()).clamp(0.0, 1.0); (w[0] + d * u).distance(q) }).fold(f32::MAX, f32::min);
            assert!(on < 3.2, "{on} beside the line");
        }
        // (the middle of the train at the middle of the platform)
        let mids: Vec<Vec3> = stood.iter().map(|s| c.spot(s - 17.4)).collect();
        assert!(mids.len() == 2 && mids.iter().all(|q| (q.x - 100.0).abs() < 1.5), "{stood:?} {mids:?}");
        // and one that ends goes back the way it came
        let c = course_of(&p[..2], &[], 34.8).expect("a line");
        assert!(!c.round && c.legs.len() == 2 && c.metre(0.0) < 40.0 && c.metre(c.legs[0][1]) > 198.0 && c.metre(c.legs[1][1]) < 40.0);
    }

    /// Wherever it goes there is nothing in its way, and it has the deck of the line under it: in every town that has one.
    #[test]
    fn nothing_stands_on_the_line() {
        let s = crate::life::society::tests::world(5);
        let land = s.land.clone();
        let g = crate::world::gen::Generator { map: land.map.clone(), over: Some(land.clone()) };
        let (mut lines, mut bad) = (0, vec![]);
        for t in land.towns.iter().filter(|t| !t.runs.is_empty()) {
            let (trains, name) = (land.trains(t.place), land.history.places[t.place as usize].name.clone());
            let mut cols = rustc_hash::FxHashMap::default();
            for p in trains.iter().filter(|p| p.plan.order.seed == 0) {
                lines += 1;
                let m = &p.plan.c.movers[0];
                let Motion::Track { path, .. } = m.motion else { panic!("a car that goes nowhere") };
                let way = course(path).expect("its line");
                let broad = if t.culture == KURO { 2 } else { 1 };
                let (mut k, mut under, mut all) = (0.0, 0, 0);
                while k < way.long {
                    let (q, next) = (way.spot(k), way.spot(k + 1.0));
                    let d = (next - q).normalize_or(Vec3::X);
                    for a in -broad..=broad {
                        let (x, z) = ((q.x - d.z * a as f32).floor() as i32, (q.z + d.x * a as f32).floor() as i32);
                        let c = cols.entry((x >> 5, z >> 5)).or_insert_with(|| g.column(x >> 5, z >> 5));
                        for y in 1..=4 {
                            let v = c.get(x & 31, q.y.floor() as i32 + y, z & 31);
                            if !passable(v) { bad.push(format!("{} {}: {} at {x} {} {z}", t.place, name, BLOCKS[id(v) as usize].name, q.y.floor() as i32 + y)); }
                        }
                        all += 1;
                        under += [1, 2].iter().any(|d| !passable(c.get(x & 31, q.y.floor() as i32 - d, z & 31))) as i32;
                    }
                    k += 3.0;
                }
                assert!(under * 10 > all * if t.culture == KURO { 3 } else { 9 }, "{}: {under} of {all} have the line under them", name);
                eprintln!("{} {}: {:.0} m, {} trains, {} stops, round {}: {:.0} s for all of it", t.place, name, way.long, trains.len(), way.legs.len(), way.round, way.every);
            }
        }
        bad.sort();
        bad.dedup();
        assert!(lines > 3 && bad.is_empty(), "{lines} lines; {} things in the way: {:#?}", bad.len(), bad.iter().take(40).collect::<Vec<_>>());
    }

    #[test]
    fn a_car_has_a_floor_and_doors() {
        for c in [METRO, KURO, DEEP] {
            for (first, last) in [(true, false), (false, false), (false, true)] {
                let (b, sits) = car(c, 1, first, last);
                let has: std::collections::HashMap<[i16; 3], State> = b.iter().copied().collect();
                assert_eq!(has.len(), b.len(), "no block twice");
                if c == DEEP { continue }
                let broad = if c == KURO { 2 } else { 1 };
                assert!(!sits.is_empty() && sits.iter().all(|q| q.pos[0].abs() < broad as f32 + 0.3));
                for z in -5..=5i16 { assert!(has.contains_key(&[0, 0, z]) && has.contains_key(&[0, 4, z])); }
                for z in [2i16, 3, -2, -3] { for x in [-broad, broad] { for y in 1..=2i16 { assert!(!has.contains_key(&[x, y, z]), "a door is open"); } } }
            }
        }
    }
}
