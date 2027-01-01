//! Where everything is in a nest, in metres: the rooms, the stairs, the rail that goes round through all of it, what stands in which bay, and every place where somebody can be kept.
//!
//! All of it in the nest's own room: x to the right on the plan, z away from the gate, y = 0 the ground of the yard. Whoever stands on a floor `f` has their feet at `f + 1`. The house is drawn from here
//! (`civ/own/nest.rs`), whoever lives in it finds their way by it (`walk.rs`), and what goes on in it goes on at these places (`life/nest`); nothing is written down twice.

use crate::civ::own::kit::Rect;
use bloom_mill::nest::score;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::PI;
use std::sync::OnceLock;

/// How large the ground is that it takes, and how deep it goes.
pub const WIDE: i32 = 96;
pub const DEEP: i32 = 112;
pub const BOTTOM: i32 = -58;
/// The floors: the yard, where one is received, the lofts over the bays, the nave with its bays, and what lies under that.
pub const YARD: i32 = 0;
pub const SILL: i32 = -14;
pub const LOFT: i32 = -26;
pub const NAVE: i32 = -38;
pub const LOW: i32 = -54;
pub const FLOORS: [i32; 5] = [LOW, NAVE, LOFT, SILL, YARD];

/// The great hall, from the thing in the roof to the foot of the stair; how high it is inside.
pub const HALL: Rect = (34, 8, 61, 82);
pub const HALL_TOP: i32 = -19;
/// The bays, from the far end to the stair: where each begins and ends along the hall.
pub const BAY_Z: [(i32, i32); 5] = [(8, 21), (23, 36), (38, 51), (53, 66), (68, 81)];
pub const BAY_X: [(i32, i32); 2] = [(6, 31), (64, 89)];
pub const BAY_TOP: i32 = -28;
pub const LOFT_TOP: i32 = -20;
/// What stands out into the hall before the lofts.
pub const BALCONY: [Rect; 2] = [(32, 8, 36, 81), (59, 8, 63, 81)];
/// From the middle of the great stair, where it is as high as the lofts, a bridge to either side: from and to along the hall.
pub const BRIDGE_Z: (i32, i32) = (64, 67);
/// Where one gets from the stoke to the combs.
pub const GAPS: [i32; 3] = [20, 48, 76];
pub const RECEIVING: Rect = (26, 79, 69, 106);
pub const RECEIVING_TOP: i32 = -8;
/// The great stair from there down into the hall, and the one from the yard down the throat: x from and to, where the lowest step is, how many.
pub const GREAT_STAIR: (i32, i32, i32, i32) = (44, 51, 55, 24);
pub const THROAT: (i32, i32, i32, i32) = (44, 51, 84, 14);
/// Under the hall: where the fire would be if they had one, and where whoever is not wanted just now is kept.
pub const STOKE: Rect = (6, 44, 89, 82);
pub const COMBS: Rect = (6, 8, 89, 40);
pub const LOW_TOP: i32 = -42;
/// The small stairs in the outer walls: the lane it begins in, where it begins, how many steps to a flight, from which floor to which. They all set out away from the gate and come back to where they began.
pub const STAIRS: [(i32, i32, i32, i32, i32); 4] = [(3, 44, 8, LOW, NAVE), (93, 44, 8, LOW, NAVE), (3, 56, 6, NAVE, LOFT), (93, 56, 6, NAVE, LOFT)];
/// The hole in the roof of the hall that something comes out of, and the pool under it: the middle, and how wide.
pub const STEM: (f32, f32, f32) = (48.0, 26.0, 6.6);
pub const POOL: f32 = 5.4;
/// In the yard: where the craft comes down, the way out, the mouth.
pub const PAD: (f32, f32, f32) = (48.0, 36.0, 12.0);
pub const GATE: (f32, f32) = (48.0, 4.0);
pub const MOUTH: (f32, f32) = (48.0, 69.0);
/// The belt that the stones drop on: which x it goes along, from which z, and how long it is.
pub const BELT: (f32, f32, f32) = (85.5, 53.2, 9.2);
/// The two rows of tables in the hall.
pub const TABLES: [f32; 2] = [43.4, 52.6];
/// And where along the hall each table of a row stands: there is a way through between the third and the fourth.
pub const TABLE_Z: [f32; 5] = [35.2, 38.4, 41.6, 48.4, 51.6];
/// Four huts, each a middle and how wide.
pub const PODS: [(f32, f32, f32); 4] = [(21.0, 20.0, 6.5), (75.0, 20.0, 6.5), (19.0, 92.0, 6.0), (77.0, 92.0, 6.0)];

pub use bloom_mill::nest::forms::{Form, Works};

/// A machine where it stands: the middle of its foot, and which way it looks (radians; nought is towards the gate, and that is -z).
#[derive(Clone, Copy, Debug)]
pub struct Stands {
    pub what: Works,
    pub at: Vec3,
    pub yaw: f32,
    /// where whoever works it stands
    pub hand: Vec3,
    /// where whoever is done lies until they are fetched, and those that are brought are put down
    pub cradle: Vec3,
    /// how far round the rail it is that it takes them off it, if it does
    pub hook: Option<f32>,
}
impl Stands {
    /// From the machine's own room into that of the nest.
    pub fn room(&self) -> Affine3A {
        Affine3A::from_rotation_translation(Quat::from_rotation_y(self.yaw), self.at)
    }
}
/// All there is to a nest that has a place.
pub struct Plan {
    pub works: Vec<Stands>,
    /// where everybody is who has been made into something, one place after another: their soles if they stood up, turned as they are turned; with up along y
    pub seats: Vec<(Form, Vec<Affine3A>)>,
    /// the rail that goes round, as points a hand's breadth apart, and how long it is
    pub round: Vec<Vec3>,
    pub long: f32,
    /// two more, a row of bays each and back through the lofts over it: what hangs there is no people, but what the machines need (`LOAD` metres apart)
    pub loops: [(Vec<Vec3>, f32); 2],
    /// the boxes that whatever has been taken off people is put in, and those that stones run into
    pub store: Vec<Vec3>,
    pub gems: Vec<Vec3>,
    /// where one of them sleeps, stands on guard, sits, plays
    pub niches: Vec<Vec3>,
    pub posts: Vec<(Vec3, f32)>,
    pub idols: Vec<(Vec3, f32)>,
}
impl Plan {
    pub fn seats(&self, f: Form) -> &[Affine3A] {
        self.seats.iter().find(|s| s.0 == f).map_or(&[], |s| &s.1)
    }
    pub fn stand(&self, w: Works) -> Option<&Stands> {
        self.works.iter().find(|s| s.what == w)
    }
    /// How many people there is room for in all.
    pub fn room(&self) -> usize {
        self.seats.iter().map(|s| s.1.len()).sum::<usize>() + self.racks()
    }
    pub fn racks(&self) -> usize {
        (self.long / PITCH) as usize
    }
    /// A place on the rail, so many metres round, and which way it goes there.
    pub fn along(&self, s: f32) -> (Vec3, Vec3) {
        let n = self.round.len();
        let k = s.rem_euclid(self.long) / self.long * n as f32;
        let i = k as usize % n;
        let (a, b) = (self.round[i], self.round[(i + 1) % n]);
        let way = self.round[(i + 3) % n] - self.round[(i + n - 2) % n];
        (a.lerp(b, k.fract()), way.normalize_or(Vec3::Z))
    }
    /// The same on one of the two that parts go round on.
    pub fn along_the_loop(&self, k: usize, s: f32) -> (Vec3, Vec3) {
        let (v, long) = &self.loops[k % 2];
        let n = v.len();
        let q = s.rem_euclid(*long) / long * n as f32;
        let i = q as usize % n;
        (v[i].lerp(v[(i + 1) % n], q.fract()), (v[(i + 3) % n] - v[(i + n - 2) % n]).normalize_or(Vec3::Z))
    }
    /// The place on the rail that is nearest to somewhere: how far round it is.
    pub fn nearest(&self, p: Vec3) -> f32 {
        let i = self.round.iter().enumerate().min_by(|a, b| a.1.distance_squared(p).total_cmp(&b.1.distance_squared(p))).map_or(0, |q| q.0);
        i as f32 / self.round.len() as f32 * self.long
    }
}
/// From one rack on the rail to the next, metres; and how far under the rail the soles are of whoever stands in one.
pub const PITCH: f32 = 3.9;
/// And from one load to the next on the loops.
pub const LOAD: f32 = 2.7;
pub const HANGS: f32 = 3.05;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn at(p: Vec3, yaw: f32) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), p)
}
/// On their back: their head towards `yaw`.
fn lying(p: Vec3, yaw: f32) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw + PI) * Quat::from_rotation_x(PI * 0.5), p)
}
/// (which way one looks who looks out of a bay into the hall: 0 the left row, 1 the right one)
pub fn out_of(side: usize) -> f32 {
    if side == 0 { -PI * 0.5 } else { PI * 0.5 }
}
/// The middle of a bay on the floor of the hall, and how far from there `x` is towards the hall.
pub fn bay(side: usize, n: usize) -> (f32, f32) {
    let (x, z) = (BAY_X[side], BAY_Z[n]);
    ((x.0 + x.1 + 1) as f32 * 0.5, (z.0 + z.1 + 1) as f32 * 0.5)
}

/// The course of the rail: up one row of bays, over the hall, down the other, and back under the stair. Corners, and it is drawn softly through them.
const COURSE: [[f32; 3]; 32] = [
    [28.6, -28.6, 76.6], [28.6, -28.6, 70.0], [28.6, -28.6, 58.0], [28.6, -28.6, 32.0], [28.6, -28.6, 20.0], [28.6, -28.6, 13.4], [30.4, -28.6, 10.3], [35.0, -28.1, 10.2], [38.0, -25.6, 16.0], [38.4, -21.2, 27.0], [38.4, -20.6, 34.0], [38.4, -20.6, 52.0], [40.6, -20.6, 57.6], [44.6, -20.6, 59.0],
    [51.4, -20.6, 59.0], [55.4, -20.6, 57.6], [57.6, -20.6, 52.0], [57.6, -20.6, 34.0], [57.6, -21.2, 27.0], [58.0, -25.6, 16.0], [61.0, -28.1, 10.2], [65.6, -28.6, 10.3], [67.4, -28.6, 13.4], [67.4, -28.6, 20.0], [67.4, -28.6, 32.0], [67.4, -28.6, 58.0], [67.4, -28.6, 70.0], [67.4, -28.6, 76.6], [64.6, -28.6, 79.6], [58.0, -28.6, 79.8], [38.0, -28.6, 79.8], [31.4, -28.6, 79.6],
];
/// The two loops that parts go round on: along the back of the bays, up through the floor at the end, back through the lofts over them, and down again.
const LOOPS: [[[f32; 3]; 14]; 2] = [
    [[11.5, -28.6, 75.0], [11.5, -28.6, 58.0], [11.5, -28.6, 32.0], [11.5, -28.6, 13.6], [11.7, -28.0, 11.4], [12.2, -24.6, 10.2], [12.6, -21.2, 11.6], [12.6, -20.6, 14.4], [12.6, -20.6, 32.0], [12.6, -20.6, 58.0], [12.6, -20.6, 74.6], [12.4, -21.2, 77.4], [12.0, -24.6, 78.8], [11.7, -28.0, 77.6]],
    [[85.6, -28.6, 75.0], [85.6, -28.6, 58.0], [85.6, -28.6, 32.0], [85.6, -28.6, 13.6], [85.2, -28.0, 11.4], [83.0, -24.6, 10.2], [80.5, -21.2, 11.6], [80.0, -20.6, 14.4], [80.0, -20.6, 32.0], [80.0, -20.6, 58.0], [80.0, -20.6, 74.6], [80.5, -21.2, 77.4], [83.0, -24.6, 78.8], [85.2, -28.0, 77.6]],
];
fn course(way: &[[f32; 3]]) -> (Vec<Vec3>, f32) {
    let p: Vec<Vec3> = way.iter().map(|q| Vec3::from(*q)).collect();
    let n = p.len();
    let mut fine = vec![];
    for i in 0..n {
        let (a, b, c, d) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n], p[(i + 2) % n]);
        for k in 0..40 {
            let t = k as f32 / 40.0;
            // (centripetal, so that it does not overshoot where a short stretch follows a long one)
            let (t1, t2, t3) = { let f = |u: Vec3, w: Vec3| (w - u).length().sqrt().max(1e-3); let t1 = f(a, b); let t2 = t1 + f(b, c); (t1, t2, t2 + f(c, d)) };
            let t = t1 + (t2 - t1) * t;
            let l = |u: Vec3, w: Vec3, x: f32, y: f32| u * ((y - t) / (y - x)) + w * ((t - x) / (y - x));
            let (a1, a2, a3) = (l(a, b, 0.0, t1), l(b, c, t1, t2), l(c, d, t2, t3));
            let (b1, b2) = (l(a1, a2, 0.0, t2), l(a2, a3, t1, t3));
            fine.push(l(b1, b2, t1, t2));
        }
    }
    // even steps
    let m = fine.len();
    let long: f32 = (0..m).map(|i| fine[i].distance(fine[(i + 1) % m])).sum();
    let steps = (long / 0.25).round() as usize;
    let (mut out, mut i, mut done) = (Vec::with_capacity(steps), 0, 0.0f32);
    for k in 0..steps {
        let want = long * k as f32 / steps as f32;
        loop { let l = fine[i].distance(fine[(i + 1) % m]); if done + l > want || i + 1 >= m { out.push(fine[i].lerp(fine[(i + 1) % m], ((want - done) / l.max(1e-5)).clamp(0.0, 1.0))); break } done += l; i += 1; }
    }
    (out, long)
}

/// What stands in which bay. (Which side, which bay, how far from the middle of it towards the hall.)
const IN_BAY: [(Works, usize, usize, f32); 10] = [
    (Works::Turn, 0, 4, 1.0), (Works::Roll, 0, 3, 1.0), (Works::Set, 0, 2, 1.0), (Works::Glass, 0, 1, 1.0), (Works::Crown, 0, 0, 1.0),
    (Works::Undo, 1, 4, 1.0), (Works::Tap, 1, 3, 1.0), (Works::Fit, 1, 2, 1.0), (Works::Thread, 1, 1, 1.0), (Works::Helm, 1, 0, 1.0),
];

fn stands(v: &mut Vec<Stands>, what: Works, at: Vec3, yaw: f32) {
    let q = Quat::from_rotation_y(yaw);
    // (the two under the stair have theirs before them)
    let cradle = if matches!(what, Works::Hang | Works::Let) { Vec3::new(0.0, 0.0, -3.1) } else { score::CRADLE };
    v.push(Stands { what, at, yaw, hand: at + q * score::HAND, cradle: at + q * cradle, hook: None });
}
fn put_down() -> Plan {
    let feet = |f: i32| f as f32 + 1.0;
    let mut works = vec![];
    for (w, side, n, out) in IN_BAY {
        let (x, z) = bay(side, n);
        let s = if side == 0 { 1.0 } else { -1.0 };
        stands(&mut works, w, v(x + s * out, feet(NAVE), z), out_of(side));
    }
    stands(&mut works, Works::Count, v(33.0, feet(SILL), 93.0), -PI * 0.5);
    stands(&mut works, Works::Table, v(61.5, feet(SILL), 93.0), PI * 0.5);
    stands(&mut works, Works::Square, v(20.0, feet(LOW), 52.4), PI);
    stands(&mut works, Works::Comb, v(48.0, feet(LOW), 36.4), 0.0);
    stands(&mut works, Works::Vat, v(77.0, feet(LOFT), 59.5), PI * 0.5);
    stands(&mut works, Works::Hang, v(39.6, feet(NAVE), 77.4), 0.0);
    stands(&mut works, Works::Let, v(56.4, feet(NAVE), 77.4), 0.0);

    let mut seats: Vec<(Form, Vec<Affine3A>)> = vec![];
    // ---- the yard: two rows of cages, two to a cage
    let mut w = vec![];
    for side in 0..2 { for n in 0..6 { for k in 0..2 {
        let (x, z) = (if side == 0 { 13.0 } else { 83.0 }, 34.0 + n as f32 * 7.4);
        w.push(at(v(x + (k as f32 - 0.5) * 0.9, feet(YARD), z + (k as f32 - 0.5) * 0.6), out_of(side)));
    } } }
    seats.push((Form::Caged, w));
    // ---- the combs: four walls of cells, five high, twelve long. One lies in it with one's head to the pane
    let mut w = vec![];
    for (b, z) in [15.0f32, 25.0].into_iter().enumerate() { for face in 0..2 { for c in 0..15 { for r in 0..5 {
        let s = if face == 0 { -1.0 } else { 1.0 };
        let _ = b;
        // (their soles are at the far end of it, and they look up)
        w.push(lying(v(16.5 + c as f32 * 4.5 - if c >= 7 { 0.0 } else { 0.0 }, feet(LOW) + 0.72 + r as f32 * 1.62, z + s * 0.42), if face == 0 { 0.0 } else { PI }));
    } } } }
    seats.push((Form::Celled, w));
    // ---- the walls of the stoke: bricks, eight along and four high on either side of the great cone
    let mut w = vec![];
    for side in 0..2 { for c in 0..8 { for r in 0..3 {
        let (x, z, yaw) = (30.0 + c as f32 * 3.1 + if side == 1 { 1.55 } else { 0.0 }, if side == 0 { 44.10 } else { 82.90 }, if side == 0 { PI } else { 0.0 });
        w.push(at(v(x, feet(LOW) + 0.55 + r as f32 * 1.5, z), yaw));
    } } }
    seats.push((Form::Cubed, w));
    // ---- balls: in the cradles beside the lathe, and in the bins of the room where they play with them
    let mut w = vec![];
    for i in 0..12 { w.push(at(v(9.0 + (i % 4) as f32 * 1.35, feet(NAVE) + 0.62 + (i / 4) as f32 * 1.30, 80.2), 0.0)); }
    for i in 0..12 { w.push(at(v(8.2 + (i % 3) as f32 * 1.30, feet(LOFT) + 0.62 + (i / 6) as f32 * 1.25, 40.2 + (i / 3 % 2) as f32 * 1.35), PI * 0.25 * (i % 5) as f32)); }
    seats.push((Form::Balled, w));
    // ---- doors: one to every loft, and some to the bays behind the stair
    let mut w = vec![];
    for side in 0..2 { for n in 0..5 { let (_, z) = bay(side, n); w.push(at(v(if side == 0 { 31.5 } else { 64.5 }, feet(LOFT), z), out_of(side))); } }
    seats.push((Form::Leaved, w));
    // ---- pillars: at both jambs of every arch
    let mut w = vec![];
    for side in 0..2 { for (a, b) in BAY_Z { for z in [a as f32 + 1.35, b as f32 - 0.35] { w.push(at(v(if side == 0 { 34.55 } else { 61.45 }, feet(NAVE) + 0.55, z), out_of(side))); } } }
    seats.push((Form::Posted, w));
    // ---- lamps: over the tables, over the balconies
    let mut w = vec![];
    for i in 0..10 { w.push(at(v(if i % 2 == 0 { TABLES[0] } else { TABLES[1] }, -31.8, 36.5 + (i / 2) as f32 * 4.6), if i % 2 == 0 { -PI * 0.5 } else { PI * 0.5 })); }
    for side in 0..2 { for n in 0..5 { let (_, z) = bay(side, n); w.push(at(v(if side == 0 { 33.6 } else { 62.4 }, -23.3, z + 4.6), out_of(side))); } }
    seats.push((Form::Lamped, w));
    // ---- the choir: two rows of seven, on steps, looking at the thing in the hall
    let mut w = vec![];
    for r in 0..2 { for i in 0..7 { w.push(at(v(12.6 - r as f32 * 2.7, feet(NAVE) + 0.55 + r as f32 * 1.35, 9.9 + i as f32 * 1.72 + r as f32 * 0.4), -PI * 0.5)); } }
    seats.push((Form::Voiced, w));
    // ---- the line that is drawn from: six on either side of the belt
    let mut w = vec![];
    // (and on the side of the stairs as few as leave room to get to them)
    for i in 0..10 { let (s, z) = if i < 4 { (1.0, [53.9f32, 58.7, 60.4, 62.1][i]) } else { (-1.0, 54.0 + (i - 4) as f32 * 1.62) }; w.push(at(v(BELT.0 + s * 2.6, feet(NAVE) + 0.45, z), s * PI * 0.5)); }
    seats.push((Form::Tapped, w));
    // ---- whoever breathes for the bellows: along the great duct
    let mut w = vec![];
    for i in 0..12 { w.push(at(v(18.0 + (i / 2) as f32 * 7.6, feet(LOW) + 6.0, 63.5 + if i % 2 == 0 { -3.4 } else { 3.4 }), if i % 2 == 0 { 0.0 } else { PI })); }
    seats.push((Form::Reeded, w));
    let mut w = vec![];
    for i in 0..6 { w.push(at(v(83.8, feet(NAVE) + 0.40, 24.6 + i as f32 * 2.1), PI * 0.5)); }
    seats.push((Form::Spun, w));
    // ---- where whoever goes about under a helmet stands when there is nothing to be done
    let mut w = vec![];
    for i in 0..10 { w.push(at(v(87.8 - (i / 5) as f32 * 1.6, feet(NAVE), 10.2 + (i % 5) as f32 * 2.3), PI * 0.5)); }
    seats.push((Form::Helmed, w));
    seats.push((Form::Hearted, vec![at(v(48.0, feet(NAVE) + 2.35, 12.2), PI)]));
    let mut w = vec![];
    for i in 0..8 { w.push(at(v(10.5 + (i % 4) as f32 * 5.0, feet(LOFT), 11.6 + (i / 4) as f32 * 6.4), if i < 4 { PI } else { 0.0 })); }
    seats.push((Form::Shown, w));
    let mut w = vec![];
    for i in 0..8 { w.push(at(v(82.0 + (i % 4) as f32 * 1.75, feet(LOFT) + 0.35, if i < 4 { 55.4 } else { 64.4 }), if i < 4 { PI } else { 0.0 })); }
    seats.push((Form::Jarred, w));

    let (round, long) = course(&COURSE);
    let loops = [course(&LOOPS[0]), course(&LOOPS[1])];
    // ---- where on the rail each of them takes people off it
    for s in works.iter_mut().filter(|s| score::railed(s.what)) {
        let p = s.room().transform_point3(score::hook(s.what)) + Vec3::Y * HANGS;
        let i = round.iter().enumerate().min_by(|a, b| a.1.distance_squared(p).total_cmp(&b.1.distance_squared(p))).map_or(0, |q| q.0);
        s.hook = Some(i as f32 / round.len() as f32 * long);
    }
    let store = (0..12).map(|i| v(72.5 + (i % 4) as f32 * 3.6, feet(LOFT), 40.4 + (i / 4) as f32 * 4.6)).collect();
    let gems = (0..3).map(|i| v(BELT.0 + (i as f32 - 1.0) * 1.75, feet(NAVE), 65.4)).collect();
    let mut niches = vec![];
    for n in 0..24 { niches.push(v(8.0 + (n % 8) as f32 * 2.7, feet(LOFT), [55.0, 59.6, 64.0][n / 8])); }
    let mut posts = vec![(v(43.0, feet(YARD), 8.0), 0.0), (v(53.0, feet(YARD), 8.0), 0.0), (v(38.5, feet(YARD), 62.0), 0.0), (v(57.5, feet(YARD), 62.0), 0.0), (v(41.0, feet(SILL), 87.0), PI), (v(55.0, feet(SILL), 87.0), PI)];
    posts.extend([(v(42.0, feet(NAVE), 55.0), 0.0), (v(54.0, feet(NAVE), 55.0), 0.0), (v(39.4, feet(NAVE), 15.4), PI), (v(56.6, feet(NAVE), 15.4), PI)]);
    // ---- the carved ones along the walls: one on every pier, and two at the foot of the stair
    let mut idols = vec![];
    for side in 0..2 { for z in [22.5f32, 37.5, 52.5] { idols.push((v(if side == 0 { 35.3 } else { 60.7 }, feet(NAVE), z), out_of(side))); } }
    for x in [41.2f32, 54.8] { idols.push((v(x, feet(NAVE), 57.0), 0.0)); }
    for x in [40.0f32, 56.0] { idols.push((v(x, feet(NAVE), 10.0), PI)); }
    Plan { works, seats, round, long, loops, store, gems, niches, posts, idols }
}
/// Where the bowed lamps stand: in every bay, in the hall between the carved ones, along the great duct, at the ends of the banks of cells.
/// The middle of the ring up in the loft in which they play, on the floor.
pub const PLAYS: Vec3 = Vec3::new(16.4, LOFT as f32 + 1.0, 44.6);
pub fn lamps() -> Vec<Vec3> {
    let [up, low] = [NAVE, LOW].map(|f| f as f32 + 1.0);
    let mut v = vec![];
    for side in 0..2 {
        let out = if side == 0 { -1.0f32 } else { 1.0 };
        for (n, (a, _)) in BAY_Z.into_iter().enumerate() { v.push(Vec3::new(bay(side, n).0 - out * 6.4, up, a as f32 + 3.4)); }
        for z in [26.4f32, 41.4, 56.4] { v.push(Vec3::new(if side == 0 { 36.9 } else { 59.1 }, up, z)); }
    }
    for x in [14.5f32, 30.5, 40.5, 55.5] { for z in [56.0f32, 71.2] { v.push(Vec3::new(x, low, z)); } }
    for z in [12.6f32, 20.0, 28.0] { for x in [8.2f32, 88.6] { v.push(Vec3::new(x, low, z)); } }
    // (and up in the lofts: round the ring in which they play, and by the table with the country on it)
    for (x, z) in [(22.6f32, 48.9f32), (10.2, 48.9), (20.8, 39.2), (9.0, 78.4), (28.0, 71.2)] { v.push(Vec3::new(x, PLAYS.y, z)); }
    v
}
/// In which bays there is a rack of parts that is never empty: which side, which bay.
pub const RACKS: [(usize, usize); 4] = [(0, 1), (0, 3), (1, 0), (1, 4)];
/// Where somebody stands who takes something out of one of them, and which way they look.
pub fn rack(i: usize) -> (Vec3, f32) {
    let (side, n) = RACKS[i % RACKS.len()];
    let out = if side == 0 { -1.0 } else { 1.0 };
    (Vec3::new(bay(side, n).0 - out * 8.4, NAVE as f32 + 1.0, BAY_Z[n].0 as f32 + 2.2), 0.0)
}
/// Where somebody stands who brings a machine something to put on people: before it, between the desk and the cradle.
pub fn feeds(w: Works) -> (Vec3, f32) {
    let Some(s) = plan().stand(w) else { return (Vec3::new(48.0, NAVE as f32 + 1.0, 45.0), 0.0) };
    (s.room().transform_point3(Vec3::new(0.9, 0.0, -2.3)), s.yaw + PI)
}
/// And before the fire at the end of the great duct.
pub const FIRE: (Vec3, f32) = (Vec3::new(65.4, LOW as f32 + 1.0, 54.6), PI);

/// All of that, once for every nest there is.
pub fn plan() -> &'static Plan {
    static P: OnceLock<Plan> = OnceLock::new();
    P.get_or_init(put_down)
}
