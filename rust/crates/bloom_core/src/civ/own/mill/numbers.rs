//! The numbers of the two houses: how wide, how deep, where the shaft goes down, where the bays are, where every machine of the plan stands.
//!
//! All of it in the house's own room: x to the left hand of whoever comes in from the street, z away from it, y = 0 the slab of the pavement; so whoever stands on a floor `f` has their
//! feet at `f + 1`. Everything else (`mill.rs` draws the house, `course.rs` lays the ways through it) is worked out from here, and nothing is written down twice.

use crate::civ::own::great;
use crate::civ::own::kit::Rect;
use crate::world::block::{DIR, E, N, S, W};
use bloom_mill::station::Spec;
use glam::{Affine3A, Quat, Vec3};

/// How often the two houses have been drawn otherwise than before. A world that was saved with an older number has them drawn anew on its ground when it is opened (`life/mill/once.rs`): whoever moves a wall, a
/// stair or a machine adds one.
pub const DRAWN: u16 = 8;

/// A bay: its number, the middle of the machine in it (three metres from the wall behind it), and which way it looks.
#[derive(Clone, Copy, Debug)]
pub struct Bay {
    pub n: u8,
    pub mid: (f32, f32),
    pub dir: usize,
}
/// Everything that has to agree with everything else, for one of the two houses.
pub struct House {
    /// one of the two that stand in the capitals
    pub great: bool,
    pub kuro: bool,
    pub w: i32,
    pub d: i32,
    /// the shaft
    pub sh: Rect,
    /// the floors that go all round it, the street first; what hangs in the foundry (the breaking deck last); the floor of the foundry
    pub decks: &'static [i32],
    pub hung: &'static [i32],
    pub hall: i32,
    pub bays: &'static [Bay],
    /// the lanes of the two stairs, two wide, and the corners from which they set out at the bottom
    pub stairs: [(Rect, usize); 2],
    /// the wells: the goods hoist, right down; the riser for heads
    pub hoist: Rect,
    pub riser: Rect,
    /// the stack of the furnace: its middle on the upper floors, and half how wide
    pub fire: (f32, f32, f32),
    /// the lid of the shaft
    pub lid: i32,
    /// the outline of the great hall over the shaft, and how high its walls go; the Intake and the Store, wall to wall
    pub hut: Rect,
    pub eaves: i32,
    pub intake: Rect,
    pub store: Rect,
    /// the door from the street and the one for the staff, x: of the Intake (the first is two wide), and of the Store; where the stair to the office begins
    pub door: i32,
    pub back: i32,
    pub shop: (i32, i32),
    pub up: (i32, i32),
    /// the lane in the Intake: whoever is given up goes along it, and through the wall at its end; and how far back behind that the plate sinks with them
    pub lane: Rect,
    pub sinks: f32,
    /// where the turns of the Line end, one after the other, whether there is a loop or not
    pub turns: &'static [i32],
    /// the course of the loops round the galleries, and of the Line in the shaft: corners, and how round
    pub loop_: [f32; 4],
    pub line: [f32; 4],
    pub turn: f32,
    /// where the loops come back on to the Line, on its south side
    pub meet: f32,
}

pub const METRO: House = House {
    great: false,
    kuro: false,
    w: 33,
    d: 37,
    sh: (11, 13, 21, 25),
    decks: &[0, -7, -14, -21, -28],
    hung: &[-40],
    hall: -47,
    bays: &[
        Bay { n: 1, mid: (12.5, 6.0), dir: S }, Bay { n: 2, mid: (20.5, 6.0), dir: S }, Bay { n: 3, mid: (29.0, 15.5), dir: W }, Bay { n: 4, mid: (29.0, 23.0), dir: W },
        Bay { n: 5, mid: (22.0, 33.0), dir: N }, Bay { n: 6, mid: (13.5, 33.0), dir: N }, Bay { n: 7, mid: (5.25, 24.5), dir: E }, Bay { n: 8, mid: (5.25, 17.0), dir: E },
    ],
    stairs: [((1, 1, 2, 9), N), ((30, 27, 31, 35), S)],
    hoist: (28, 3, 31, 6),
    riser: (15, 1, 17, 2),
    fire: (5.25, 31.8, 3.4),
    lid: 16,
    hut: (8, 9, 32, 36),
    eaves: 17,
    intake: (9, 2, 21, 8),
    store: (21, 2, 32, 12),
    door: 17,
    back: 20,
    shop: (23, 30),
    up: (20, 10),
    lane: (11, 3, 13, 7),
    sinks: 9.35,
    turns: &[-7, -14, -21, -28, -34, -40],
    loop_: [10.0, 12.0, 24.3, 28.3],
    line: [12.5, 14.2, 20.8, 24.8],
    turn: 1.6,
    meet: 18.4,
};
pub const KURO: House = House {
    great: false,
    kuro: true,
    w: 27,
    d: 33,
    sh: (9, 12, 17, 22),
    decks: &[0, -7, -14, -21, -28],
    hung: &[-35, -41],
    hall: -47,
    bays: &[
        Bay { n: 1, mid: (12.9, 5.0), dir: S }, Bay { n: 2, mid: (23.0, 11.3), dir: W }, Bay { n: 3, mid: (23.0, 18.5), dir: W },
        Bay { n: 4, mid: (17.0, 29.0), dir: N }, Bay { n: 5, mid: (4.0, 21.7), dir: E }, Bay { n: 6, mid: (4.0, 14.5), dir: E },
    ],
    stairs: [((1, 1, 2, 9), N), ((24, 23, 25, 31), S)],
    hoist: (22, 3, 25, 5),
    riser: (6, 5, 7, 7),
    fire: (5.0, 28.7, 2.4),
    lid: 16,
    hut: (7, 9, 26, 32),
    eaves: 27,
    intake: (6, 2, 18, 8),
    store: (18, 2, 26, 12),
    door: 8,
    back: 8,
    shop: (20, 25),
    up: (17, 10),
    lane: (12, 3, 14, 7),
    sinks: 8.45,
    turns: &[-7, -14, -21, -28, -35, -41],
    loop_: [8.45, 9.6, 18.55, 24.4],
    line: [10.4, 12.9, 16.6, 22.1],
    turn: 1.6,
    meet: 13.4,
};
/// 0 and 1 are the works of the towns, 2 and 3 the great ones; the odd ones are black.
pub fn house(n: u8) -> &'static House {
    match n { 1 => &KURO, 2 => &great::numbers::METRO, 3 => &great::numbers::KURO, _ => &METRO }
}

impl House {
    pub fn number(&self) -> u8 {
        self.kuro as u8 + 2 * self.great as u8
    }
    pub fn bay(&self, n: u8) -> &Bay {
        self.bays.iter().find(|b| b.n == n).expect("a bay")
    }
    /// The breaking deck.
    pub fn breaking(&self) -> i32 {
        self.hung[self.hung.len() - 1]
    }
    /// The great gate from the yard into the hall over the shaft, behind the Intake: in the wall x, from z to z, four metres high. Whoever does not go through a door goes through that.
    pub fn gate(&self) -> (i32, i32, i32) {
        if self.kuro { (7, 9, 11) } else { (8, 10, 12) }
    }
    /// The well of the cage in which one goes up and down who hangs on nothing: two by two, toward which side one gets out of it, and at which floors it stops, from the top down. (The black house has
    /// none: whoever has any business down there comes down by the stair, or on the Line.)
    pub fn cage(&self) -> Option<(Rect, usize, &'static [i32])> {
        (!self.kuro && !self.great).then_some(((27, 31, 28, 32), W, &[0, -7, -14, -21, -28, -47]))
    }
    /// Where the cage is at such a time, seconds: how high its floor is, how fast it goes, upward more than nought, and how far its gate stands open, 0 .. 1. It goes by itself, down through all the house and up
    /// again, and at every floor it stands for as long as it takes to count to nine.
    pub fn caged(&self, t: f64) -> (f32, f32, f32) {
        const STANDS: f64 = 9.0;
        let Some((_, _, stops)) = self.cage() else { return (0.0, 0.0, 0.0) };
        let n = stops.len();
        // (down, and then up: the last of either is the first of the other)
        let round: Vec<i32> = stops.iter().copied().chain(stops[1..n - 1].iter().rev().copied()).collect();
        let long = |a: i32, b: i32| 1.6 + (a - b).abs() as f64 / 1.7;
        let whole: f64 = (0..round.len()).map(|i| STANDS + long(round[i], round[(i + 1) % round.len()])).sum();
        let mut t = t.rem_euclid(whole);
        for i in 0..round.len() {
            let (a, b) = (round[i], round[(i + 1) % round.len()]);
            let from = a as f32 + 1.0;
            if t < STANDS { return (from, 0.0, (t / 1.1).min((STANDS - t) / 1.3).clamp(0.0, 1.0) as f32); }
            t -= STANDS;
            let l = long(a, b);
            if t < l {
                let q = (t / l) as f32;
                let far = (b - a) as f32;
                return (from + far * q * q * (3.0 - 2.0 * q), far * 6.0 * q * (1.0 - q) / l as f32, 0.0);
            }
            t -= l;
        }
        (stops[0] as f32 + 1.0, 0.0, 1.0)
    }
    /// The pit with the fire in it, under the shaft.
    pub fn pit(&self) -> Rect {
        if self.great { (42, 48, 49, 59) } else if self.kuro { (11, 17, 15, 21) } else { (13, 19, 19, 24) }
    }
    /// Every height at which somebody can step off a stair, from the bottom up.
    pub fn heights(&self) -> Vec<i32> {
        let mut v = if self.great { vec![] } else { vec![self.hall] };
        v.extend(self.hung.iter().rev());
        v.extend(self.decks.iter().rev());
        v
    }
    /// Every height at which a stair turns, from the bottom up: those, and a landing without a door wherever two floors are further apart than a flight is long.
    pub fn rests(&self) -> Vec<i32> {
        let v = self.heights();
        let mut out = vec![v[0]];
        for w in v.windows(2) {
            if w[1] - w[0] > 8 { out.push((w[0] + w[1]) / 2); }
            out.push(w[1]);
        }
        out
    }
}

impl House {
    /// The corners of the ways of the row behind the Intake, between the machines they join: where the plates run on which people stand (their soles are a hand's breadth over the floor), and the belt behind them with
    /// what has been taken off them. Nothing: it is none of those, or goes straight.
    pub fn row(&self, id: &str) -> Option<&'static [[f32; 3]]> {
        // (so high are their soles; so high is the belt)
        const P: f32 = 1.14;
        const T: f32 = 1.80;
        const OVER: f32 = 4.50;
        Some(match (id, self.kuro) {
            // out of the wall, round the head of the stair to the office, and over the corner of the shaft
            ("weigh.porter", false) => &[[12.50, P, 8.60], [12.55, P, 10.90], [25.95, P, 19.98]],
            ("weigh.porter", true) => &[[13.45, P, 8.70], [12.70, P, 10.30], [13.20, P, 12.90], [21.05, P, 14.35]],
            ("porter.magpie", _) | ("rattle.locks", _) => &[],
            ("magpie.rattle", false) => &[[25.95, P, 33.00]],
            ("magpie.rattle", true) => &[[21.05, P, 25.45], [22.76, P, 27.10], [22.76, P, 29.00]],
            // and back: past the broker, up the west side (in the black house that is too narrow, and it goes over the shaft again), and down through the floor where they came out
            ("locks.receive", false) => &[[9.65, P, 33.00], [9.65, P, 11.95], [10.35, P, 10.60], [11.55, P, 10.50], [11.55, P, 9.35], [11.55, -3.90, 9.35]],
            ("locks.receive", true) => &[[10.80, P, 29.00], [10.80, P, 11.70], [11.70, P, 10.20], [12.42, P, 9.35], [12.42, P, 8.45], [12.42, -4.40, 8.45]],
            // along the back of the first two; round the cage; and along the wall. (In the black house it goes up behind the second and round the corner over everybody's head, and comes down again: there one gets to the
            // stair, and whoever is three metres tall as well)
            ("row.belt", false) => &[[28.45, T, 30.62], [29.42, T, 30.62], [29.42, T, 35.50]],
            ("row.belt", true) => &[[23.55, T, 25.30], [23.55, OVER, 28.90], [23.55, OVER, 31.50], [22.60, OVER, 31.50], [17.90, T, 31.50], [8.30, T, 31.50]],
            _ => return None,
        })
    }
}

/// The room of something that stands at (x, z) with its feet on `y` and looks toward `dir`.
pub fn stands((x, z): (f32, f32), y: f32, dir: usize) -> Affine3A {
    use std::f32::consts::FRAC_PI_2;
    let turn = match dir { N => 0.0, E => -FRAC_PI_2, S => 2.0 * FRAC_PI_2, _ => FRAC_PI_2 };
    Affine3A::from_rotation_translation(Quat::from_rotation_y(turn), Vec3::new(x, y, z))
}

/// Where a machine of the plan (`bloom_mill::plan`) stands: its middle, the block of the floor under it, which way it looks, and which of its make it is.
pub fn place(h: &House, id: &str, make: &str, floor: i32, bay: u8, long: f32) -> (Affine3A, usize, Spec) {
    let spec = Spec { variant: bloom_mill::station::variant(id), long: if long > 0.0 { long } else { 1.0 }, house: h.number() };
    let k = h.kuro;
    let f = floor as f32 + 1.0;
    let (at, y, dir) = match if make.is_empty() { id } else { make } {
        "store" => if k { ((22.5, 7.5), f, N) } else { ((27.0, 8.0), f, N) },
        "yard" => if k { ((3.0, 22.0), f, E) } else { ((3.5, 24.0), f, E) },
        "weigh" => if k { ((15.4, 5.6), f, N) } else { ((14.6, 5.6), f, N) },
        // (its wall is as long as two bays, and stands off the wall behind it, so that a chute can go down there)
        "vault" => if k { ((5.0, 18.1), f, E) } else { ((5.25, 20.75), f, E) },
        // two to a bay
        "wipe" if k => ((19.6, 28.6), f, N),
        "quiet" if k => ((15.2, 29.0), f, N),
        "furnace" => if k { ((5.5, 26.6), f, E) } else { ((5.6, 28.9), f, E) },
        "cast" => if k { ((21.6, 18.2), f, W) } else { ((18.2, 31.6), f, N) },
        "forge" => if k { ((17.6, 28.8), f, N) } else { ((28.9, 22.0), f, W) },
        // (in a trench: its wall is higher than the deck over it allows)
        "stacker" => if k { ((13.6, 4.2), f - 1.0, S) } else { ((18.0, 4.2), f - 1.0, S) },
        "magnet" => if k { ((13.5, 14.5), f, N) } else { ((16.5, 16.0), f, N) },
        "ladle" => if k { ((13.5, 24.5), f, N) } else { ((16.5, 27.5), f, N) },
        // (a step further from the wall of the stair, for the cube comes out on that side)
        "cuber" if k => ((23.0, 17.9), f, W),
        // (a hand's breadth from the wall of the stair)
        "sorter" if !k => ((29.0, 22.8), f, W),
        // ---- the row behind the Intake: round the mouth of the shaft, with their faces to it. Whoever comes out of the wall goes out over the shaft to the first of them; the first two stand on its east side, the
        // others on the south side, and in the black house, which is narrower, the broker has the west to himself
        "porter" => if k { ((21.6, 17.5), f, W) } else { ((26.5, 23.25), f, W) },
        "magpie" => if k { ((21.6, 22.6), f, W) } else { ((26.5, 28.35), f, W) },
        "rattle" => if k { ((19.55, 29.55), f, N) } else { ((22.6, 33.55), f, N) },
        "locks" => if k { ((14.75, 29.55), f, N) } else { ((17.5, 33.55), f, N) },
        "broker" => if k { ((10.25, 26.25), f, E) } else { ((12.9, 33.55), f, N) },
        _ => { let b = h.bay(bay); (b.mid, f, b.dir) }
    };
    let spec = match make { "magnet" | "ladle" => Spec { long: h.sh.2 as f32 + 1.0 - h.sh.0 as f32, ..spec }, _ => spec };
    (stands(at, y, dir), dir, spec)
}

/// The desk of a station that cannot have it where all the others have theirs (before it, on the right hand of whoever looks at it): the middle of its foot, and which way its front looks, where
/// whoever works it stands.
pub fn desk(h: &House, id: &str) -> Option<((f32, f32), usize)> {
    Some(match (id, h.kuro) {
        // beside the counter of the Intake, for the Keeper
        ("weigh", false) => ((18.45, 6.5), S),
        ("weigh", true) => ((9.45, 6.5), S),
        // (the pit is where it would have been)
        ("ladle", false) => ((21.4, 26.4), N),
        ("ladle", true) => ((17.9, 23.8), N),
        // (these have something standing there)
        ("cast", false) => ((14.7, 28.2), N),
        ("cast", true) => ((18.15, 20.9), W),
        ("furnace", false) => ((7.9, 25.4), E),
        // (past his left hand goes the slot on which they come away from him; or the edge is too near)
        ("broker", false) => ((11.2, 30.6), N),
        ("broker", true) => ((13.3, 25.4), E),
        ("porter", true) => ((19.05, 20.05), W),
        ("rattle", true) => ((18.3, 26.75), N),
        ("locks", true) => ((13.7, 26.75), N),
        _ => return None,
    })
}

/// The four ways a wall can look, as a direction in the house's own room.
pub fn way(dir: usize) -> Vec3 {
    Vec3::new(DIR[dir].0 as f32, 0.0, DIR[dir].1 as f32)
}
