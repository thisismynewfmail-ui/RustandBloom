//! The numbers of the two great houses.
//!
//! One counts from three edges: `a` metres from the wall on the left hand of whoever stands in the hall and looks at the fires, `b` metres from the street, `y` over the slab of the pavement. The left wall is that down which people go.
//! In the house's own room, in which everything else is given, that is x = 92 - a and z = b (x to the left hand of whoever comes in from the street, z away from it); so whoever stands on a floor `f` has their feet at `f + 1`.
//!
//! ```text
//!     a   0        15   21  26            46             66  71   77        92
//!         | towers | boxes | |  the hall: wheels, deck, fires  | | boxes | hoist |        columns A to G lie one behind the other, b 26 to 82; seen from the street the roads slant up to it on the right,
//!         | and    | gal-  | |                                | | gal-  | and   |        and the rows go down away from it on the left
//!         | slide  | lery  | |                                | | lery  | lane  |
//! ```

use crate::civ::own::mill::numbers::House;
use crate::world::block::{E, N, S, W};
use bloom_mill::plan;
use bloom_mill::plan_great::{FLOORS, LEFT, RIGHT};
use bloom_mill::station::{self, Spec};
use glam::Vec3;

/// The lot: as wide as deep.
pub const WIDE: f32 = 92.0;
/// Whatever is so many metres over a floor hangs from its rail.
const RAIL: f32 = 6.05;

/// What is not the same in both houses.
#[derive(Clone, Copy, Debug)]
pub struct Great {
    pub kuro: bool,
    /// the line of the ring of -7 through the middle of the hall, and that of the loop under the square on either side of it: how far from the left wall
    pub loop_: f32,
    /// the well of the express
    pub express: f32,
    /// the three who sit on the Knife Edge
    pub edge: [f32; 3],
    /// so high over the street stands the hat; so high in the window the Tongue has its pivot; so far from the left wall hangs the lantern
    pub hat: f32,
    pub tongue: f32,
    pub lantern: f32,
    /// how high the two flues go
    pub flue: f32,
    /// the two counters by the street, the hooks between them, the office
    pub scales: f32,
    pub let_down: f32,
    pub doors: f32,
    pub tally: [f32; 3],
}
const MERIDIAN: Great = Great { kuro: false, loop_: 32.0, express: 50.2, edge: [38.9, 46.2, 53.4], hat: 62.0, tongue: 20.5, lantern: 38.0, flue: 80.0, scales: 30.8, let_down: 45.0, doors: 58.6, tally: [62.0, 20.5, 7.0] };
const KUROGANE: Great = Great { kuro: true, loop_: 40.0, express: 55.0, edge: [40.7, 47.6, 54.3], hat: 44.0, tongue: 28.5, lantern: 54.0, flue: 7.0, scales: 41.6, let_down: 49.6, doors: 67.4, tally: [29.0, 20.0, 0.0] };
/// House 2 or 3.
pub fn great(n: u8) -> &'static Great {
    if plan::look(n) == plan::KURO { &KUROGANE } else { &MERIDIAN }
}
impl Great {
    /// By so much a storey is drawn in towards the middle on either side: in the black house the upper ones hang out over the lower.
    pub fn inset(&self, floor: i32) -> f32 {
        if !self.kuro { return 0.0; }
        match floor { -56 | -49 | -42 => 0.0, -35 => 2.0, -28 => 4.0, -21 => 6.0, _ => 8.0 }
    }
    /// The edge of a storey before which they fall, on the left; and the one before which they rise, on the right.
    pub fn edges(&self, floor: i32) -> [f32; 2] {
        [27.2 + self.inset(floor), 64.8 - self.inset(floor)]
    }
}
/// The middle of a column, A to G as 0 to 6; and the pier before it, of which there is one more.
pub fn column(k: usize) -> f32 {
    30.0 + 8.0 * k as f32
}
pub fn pier(k: usize) -> f32 {
    if k == 0 { 26.9 } else { 26.0 + 8.0 * k as f32 }
}
/// How high the rail is on a floor.
pub fn rail(floor: i32) -> f32 {
    floor as f32 + RAIL
}
/// Metres from the left wall, from the street and over it, in the house's own room.
pub fn at(a: f32, b: f32, y: f32) -> Vec3 {
    Vec3::new(WIDE - a, y, b)
}

/// Where a machine stands: metres from the left wall and from the street, the block of the floor under it, and which way it looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub a: f32,
    pub b: f32,
    pub y: f32,
    pub dir: usize,
}
/// Where a station stands. (Those of the left wall look at the hall, and so do those of the right; whatever stands in the hall mostly looks at the street.)
pub fn place(n: u8, id: &str) -> Option<Place> {
    let g = great(n);
    let p = |a: f32, b: f32, y: f32, dir: usize| Some(Place { a, b, y, dir });
    // ---- in the walls: a box of eight metres to each, and some that need more, or stand between two piers
    for (wall, side) in [(LEFT, 0), (RIGHT, 1)] { for (floor, row) in wall {
        let Some(k) = row.iter().position(|s| *s == id) else { continue };
        let i = g.inset(*floor as i32);
        let b = match id { "copyist" => 74.0, "fitting" => 54.5, "crossing.b" => 62.3, "proof.a" => 66.0, _ => column(k) };
        let a = if id == "copyist" { 17.8 + i } else if side == 0 { 18.0 + i } else { 74.0 - i };
        return p(a, b, *floor as f32 + 1.0, if side == 0 { W } else { E });
    } }
    // ---- and everything else
    match id {
        "press.w" => p(19.5, 34.0, -48.0, W),
        "press.e" => p(72.5, 34.0, -48.0, E),
        "furnace.a" => p(36.6, 83.6, -48.0, N),
        "furnace.b" => p(55.4, 83.6, -48.0, N),
        "old" => p(46.0, 84.7, -48.0, N),
        "cast.a" => p(37.0, 70.5, -48.0, N),
        "cast.b" => p(55.0, 70.5, -48.0, N),
        "forge.a" => p(36.4, 52.6, -48.0, W),
        "forge.b" => p(55.6, 50.0, -48.0, E),
        "book" => p(36.3, 41.0, -48.0, E),
        "two" => p(30.0, 88.0, -48.0, N),
        // (they go along on beams of their own, over the moulds and over the heap)
        "ladle.a" => p(46.0, 70.6, -48.0, N),
        "ladle.b" => p(46.0, 75.2, -48.0, N),
        "magnet" => p(46.0, 67.6, -48.0, N),
        "control" => p(46.0, 54.0, -27.0, N),
        "usher.a" => p(g.edge[0], 77.0, -6.0, N),
        "usher.b" => p(g.edge[1], 77.0, -6.0, N),
        "usher.c" => p(g.edge[2], 77.0, -6.0, N),
        "hopper.a" => p(5.0, 54.0, -41.0, W),
        "hopper.b" => p(5.0, 62.0, -41.0, W),
        "gills" => p(56.0, 13.2, -6.0, N),
        // ---- over the roof, and under it
        "hat" => p(46.0, 82.4, g.hat + 1.0, N),
        "points" => p(46.0, 54.0, 15.0, N),
        "regulator" => p(46.0, 27.9, g.tongue - 5.5, N),
        "tuner" => p(46.0, 54.0, 10.6, N),
        // ---- in the street
        "weigh.a" => p(g.scales, 20.5, 1.0, N),
        "weigh.b" => p(7.4, 33.6, 1.0, E),
        "hang.b" => p(g.let_down, 21.4, 1.0, N),
        "pickup" => p(g.doors, 20.9, 1.0, N),
        "tally" => p(g.tally[0], g.tally[1], g.tally[2] + 1.0, N),
        "store" => if g.kuro { p(22.6, 18.6, 1.0, N) } else { p(70.2, 17.0, 1.0, N) },
        "lane" => p(5.0, 72.0, 1.0, N),
        "lorry" => p(87.0, 33.0, 1.0, N),
        "tank" => p(9.0, 38.0, -48.0, N),
        "lock" => p(4.4, 79.4, -55.0, N),
        // ---- those who ride on rails of their own begin there
        "matron.a" => p(22.8 + g.inset(0), 27.6, 1.0, N),
        "matron.b" => p(if g.kuro { 37.6 } else { 29.2 }, 40.6, -6.0, N),
        "tailor" => p(66.5 - g.inset(0), 27.0, 1.0, N),
        _ => None,
    }
}
/// Which of its make a machine is: its build, how long it is, and in which house it stands (as it looks: 0 pale, 1 black).
pub fn spec(n: u8, id: &str, long: f32) -> Spec {
    let long = match id { "press.w" => 1.0, "press.e" => 2.0, _ => match id.strip_prefix("stand.").and_then(|k| k.parse().ok()) { Some(k) => k, None => if long > 0.0 { long } else { 1.0 } } };
    Spec { variant: station::variant(id), long, house: plan::look(n) }
}

/// Where the desk of a machine stands, in the machine's own room: beside it, before the pier, as everywhere; and in five places a little further on, because there is a wall, or somebody comes by there.
pub fn desk(n: u8, id: &str) -> [f32; 2] {
    match (great(n).kuro, id) { (_, "graft.a") => [-3.25, -2.7], (_, "hopper.a" | "hopper.b") | (false, "tally") => [-2.4, -2.7], (true, "tally") => [-3.1, -1.6], _ => [-2.7, -2.7] }
}

/// The two great works, as far as they can be asked the same questions as the others: where their front rooms are, how far down they go. Where everything else is in them stands further down, and where one walks in
/// `walk.rs`.
pub const METRO: House = House {
    great: true,
    kuro: false,
    w: 92,
    d: 92,
    sh: (26, 26, 65, 89),
    decks: &[0, -7, -14, -21, -28, -35, -42, -49],
    hung: &[],
    hall: -49,
    bays: &[],
    stairs: [((73, 19, 76, 24), S), ((15, 19, 18, 24), S)],
    hoist: (82, 2, 85, 5),
    riser: (6, 2, 7, 3),
    fire: (46.0, 84.7, 4.7),
    lid: 22,
    hut: (26, 26, 65, 89),
    eaves: 22,
    intake: (51, 13, 80, 24),
    store: (10, 13, 24, 24),
    door: 70,
    back: 70,
    shop: (18, 18),
    up: (73, 19),
    lane: (83, 0, 90, 90),
    sinks: 25.0,
    turns: &[],
    loop_: [0.0; 4],
    line: [0.0; 4],
    turn: 1.6,
    meet: 0.0,
};
pub const KURO: House = House { kuro: true, intake: (44, 13, 58, 24), store: (63, 13, 71, 24), door: 61, back: 61, shop: (30, 30), lid: 56, eaves: 56, ..METRO };

/// Something that stands and carries, or that nothing may go through: its two corners in the house's own room.
#[derive(Clone, Debug, PartialEq)]
pub struct Solid {
    pub id: String,
    pub lo: Vec3,
    pub hi: Vec3,
    /// whatever goes on a belt, in a chute or on a rope makes its hole in it
    pub soft: bool,
}
/// All of it, but for the machines. Whoever draws the house asks here where everything goes, and the test of the ways asks whether anything goes through it.
pub fn solids(n: u8) -> Vec<Solid> {
    let g = great(n);
    let k = g.kuro;
    let mut v: Vec<Solid> = vec![];
    // (from one distance to another from the left wall, from the street, and over it)
    let mut add = |id: String, a: [f32; 2], b: [f32; 2], y: [f32; 2], soft: bool| v.push(Solid { id, lo: at(a[0].max(a[1]), b[0].min(b[1]), y[0]), hi: at(a[0].min(a[1]), b[0].max(b[1]), y[1]), soft });
    // on the right everything is as on the left, looked at in a mirror
    let side = |l: bool, a: f32| if l { a } else { WIDE - a };
    for f in FLOORS.map(|f| f as i32) {
        let (i, y) = (g.inset(f), f as f32);
        for (l, s) in [(true, 'L'), (false, 'R')] {
            let x = |a: f32, b: f32| [side(l, a), side(l, b)];
            // (at -35 and -42 the first two boxes are the shaft of the great press)
            let press = matches!(f, -35 | -42);
            if f != -49 {
                let from = if press { 42.0 } else { 26.0 };
                add(format!("{s}{f} boxes"), x(15.0 + i, 21.0 + i), [from, if l && f == -14 { 66.0 } else { 82.0 }], [y, y + 1.0], true);
                add(format!("{s}{f} gallery"), x(21.0 + i, 26.0 + i), [from, 82.0], [y, y + 1.0], true);
                if press { add(format!("{s}{f} catwalk"), x(24.0, 25.2), [26.0, 42.0], [y, y + 1.0], true); }
                add(format!("{s}{f} alley"), x(10.0, 14.0 + i), [26.0, 82.0], [y, y + 1.0], true);
                add(format!("{s}{f} corridor"), x(2.0, 26.0 + i), [82.0, 84.0], [y, y + 1.0], true);
            }
            let low = press || f == -49;
            add(format!("{s}{f} back wall"), x(14.0 + i, 15.0 + i), [if low { 42.0 } else { 26.0 }, 82.0], [y + 1.0, y + 7.0], true);
            for j in 0..8 {
                let b = 26.0 + 8.0 * j as f32;
                // (where something needs more than eight metres there is no pier: the fitting room with the sights beside it, the lane, the plain bodies, the stage of the copyist)
                let none = low && j < 2 || !l && matches!((f, j), (-21, 4) | (0, 5) | (-7, 6)) || l && matches!((f, j), (-14, 6) | (-21, 6));
                if none { continue; }
                // (through the piers of the rolls goes a slot)
                let slot = !l && f == -49 && (2..=6).contains(&j);
                add(format!("{s}{f} pier {j}"), x(15.0 + i, 20.0 + i), [b - 0.5, b + 0.5], [y + 1.0, y + 7.0], slot);
            }
        }
    }
    // ---- the long stairs before both walls, with a man's height and a half of air over every step
    for (l, s) in [(true, 'L'), (false, 'R')] { for q in 0..7 {
        let f = -7 * q;
        let (m, i, y) = (30.0 + 8.0 * q as f32, g.inset(f), f as f32);
        let x = |a: f32, b: f32| [side(l, a), side(l, b)];
        add(format!("stair {s} landing {f}"), x(26.0 + i, 30.5 + if q > 0 { g.inset(f + 7) } else { i }), [m - 0.6, m + 0.6], [y + 0.2, y + 2.9], false);
        for z in 0..7 {
            let lo = if q < 6 { m + 0.6 + z as f32 * 0.971 } else { m - 0.6 - (z + 1) as f32 * 0.971 };
            add(format!("stair {s} step {f}.{z}"), x(28.5 + i, 30.5 + i), [lo, lo + 0.971], [y - z as f32 - 0.8, y - z as f32 + 2.6], false);
        }
    } }
    // ---- in the hall
    let mut one = |id: &str, a: [f32; 2], b: [f32; 2], y: [f32; 2]| add(id.into(), a, b, y, false);
    one("the old lady, over the fires", [41.2, 50.8], [79.9, 89.5], [-20.0, g.hat]);
    for (i, (a, b)) in [(41.5, 49.5), (50.5, 49.5), (41.5, 58.5), (50.5, 58.5)].into_iter().enumerate() { one(&format!("leg {i}"), [a - 0.7, a + 0.7], [b - 0.7, b + 0.7], [-49.0, -28.0]); }
    one("cabin", [40.0, 52.0], [48.0, 60.0], [-28.5, -20.8]);
    one("bridge -28", [30.5 + g.inset(-28), 61.5 - g.inset(-28)], [61.4, 62.6], [-28.0, -24.4]);
    one("bridge -14", [30.5 + g.inset(-14), 61.5 - g.inset(-14)], [45.3, 46.7], [-14.0, -10.4]);
    one("Knife Edge, walk", [26.0 + g.inset(-7), 66.0 - g.inset(-7)], [70.6, 72.6], [-7.2, -6.0]);
    one("Knife Edge, deck", [g.edge[0] - 3.6, g.edge[2] + 3.3], [72.6, 79.8], [-7.2, -6.0]);
    one("balcony", [41.0, 51.0], [26.0, 29.0], [6.5, 10.5]);
    one("walk to the mast", [45.2, 46.8], [29.0, 53.0], [6.6, 10.4]);
    one("mast", [45.3, 46.7], [53.3, 54.7], [-20.8, 15.0]);
    one("cab of the points", [44.0, 48.0], [52.0, 56.0], [15.0, 19.6]);
    one("walk between the wheels", [45.3, 46.7], [if k { 39.4 } else { 38.6 }, 52.0], [16.4, 19.6]);
    one("the tongue", [44.4, 47.6], [27.1, 28.7], [g.tongue - 3.3, g.tongue + 0.3]);
    one("lantern", [g.lantern - 1.5, g.lantern + 1.5], [76.8, 79.4], [17.0, 20.0]);
    one("flue a", [35.0, 38.2], [87.9, 90.0], [-35.0, g.flue]);
    one("flue b", [53.8, 57.0], [87.9, 90.0], [-35.0, g.flue]);
    one("runway of ladle a", [31.0, 61.0], [70.0, 71.2], [-33.6, -32.4]);
    one("runway of ladle b", [31.0, 61.0], [74.6, 75.8], [-33.6, -32.4]);
    one("runway of the magnet", [33.0, 59.0], [67.0, 68.2], [-36.6, -35.4]);
    one("ladle a goes here", [34.0, 58.0], [69.0, 72.2], [-44.4, -33.6]);
    one("ladle b goes here", [34.0, 58.0], [73.6, 76.8], [-44.4, -33.6]);
    one("the magnet goes here", [34.0, 58.0], [66.4, 68.8], [-44.4, -36.6]);
    for a in [36.0, 56.0] { for b in [31.0, 45.0, 59.0, 73.0] { one(&format!("hood {a} {b}"), [a - 0.6, a + 0.6], [b - 0.6, b + 0.6], [-35.6, -34.4]); } }
    // ---- wells and shafts
    one("the Step, left", [10.0, 14.0], [21.5, 25.5], [-56.0, 10.0]);
    one("the Step, right", [78.0, 82.0], [21.5, 25.5], [-56.0, 10.0]);
    one("stair SW", [15.0, 19.0], [14.5, 25.5], [-56.0, 12.0]);
    one("stair SE", [73.0, 77.0], [14.5, 25.5], [-56.0, 12.0]);
    one("stair NW", [2.0, 14.0], [84.0, 90.0], [-56.0, 7.0]);
    one("cage NW", [14.5, 17.5], [85.0, 88.0], [-56.0, 7.0]);
    one("stair NE", [85.5, 90.0], [84.0, 90.0], [-56.0, 7.0]);
    one("cage NE", [82.0, 85.0], [84.5, 87.5], [-56.0, 7.0]);
    one("engine room", [44.0, 56.0], [13.0, 21.0], [-28.0, -12.0]);
    // ---- the walls of the lot
    one("north wall", [0.0, WIDE], [90.4, 92.0], [-60.0, 80.0]);
    one("west wall", [0.0, 1.0], [0.0, WIDE], [-60.0, 7.0]);
    one("east wall", [91.0, WIDE], [0.0, WIDE], [-60.0, 7.0]);
    // ---- the bare wall between the hall and the street, and what goes through it
    let gaps = openings(n);
    let mut ys: Vec<f32> = [-60.0, 7.0].into_iter().chain(gaps.iter().flat_map(|o| o.y)).collect();
    ys.sort_by(f32::total_cmp);
    ys.dedup();
    for y in ys.windows(2) {
        let open: Vec<&Opening> = gaps.iter().filter(|o| o.y[0] <= y[0] && o.y[1] >= y[1]).collect();
        let mut xs: Vec<f32> = [0.0, WIDE].into_iter().chain(open.iter().flat_map(|o| o.a)).collect();
        xs.sort_by(f32::total_cmp);
        xs.dedup();
        for a in xs.windows(2) { if !open.iter().any(|o| o.a[0] <= a[0] && o.a[1] >= a[1]) { add(format!("the bare wall {:.1}-{:.1}", a[0], a[1]), [a[0], a[1]], [25.0, 26.0], [y[0], y[1]], true); } }
    }
    // ---- and what stands over the street: a nave with walls that let the light in, or a slab of iron
    let mut one = |id: &str, a: [f32; 2], b: [f32; 2], y: [f32; 2]| add(id.into(), a, b, y, false);
    if k {
        one("slab wall left", [32.0, 34.0], [26.0, 90.0], [7.0, 56.0]);
        one("slab wall right", [58.0, 60.0], [26.0, 90.0], [7.0, 56.0]);
        one("slab wall north", [32.0, 60.0], [90.4, 92.0], [7.0, 56.0]);
    } else {
        one("nave wall left", [24.6, 26.0], [26.0, 90.0], [7.0, 22.0]);
        one("nave wall right", [66.0, 67.4], [26.0, 90.0], [7.0, 22.0]);
    }
    v
}
/// A hole in the bare wall, for whatever goes from the hall into the street and back.
#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub name: &'static str,
    pub a: [f32; 2],
    pub y: [f32; 2],
}
pub fn openings(n: u8) -> [Opening; 7] {
    let g = great(n);
    let i = g.inset(0);
    let (back, out, ex) = (g.loop_ + 1.4, g.loop_ + 4.4, g.express);
    [
        Opening { name: "the loop comes back", a: [back - 1.0, back + 1.0], y: [-4.2, -0.2] },
        Opening { name: "the loop goes out", a: [out - 1.0, out + 1.0], y: [-4.2, -0.2] },
        Opening { name: "express", a: [ex - 1.0, ex + 1.0], y: [-46.2, -42.2] },
        Opening { name: "ring 0", a: [63.6 - i, 69.4 - i], y: [2.9, 6.8] },
        Opening { name: "river, out", a: [65.9 - i, 66.9 - i], y: [1.6, 3.0] },
        Opening { name: "river, in", a: [25.1 + i, 26.1 + i], y: [3.4, 5.0] },
        Opening { name: "the slot, with a curtain of rubber", a: [20.4 + i, 23.0 + i], y: [1.0, 3.7] },
    ]
}
/// Those who ride on rails of their own: which way they go, half how wide they are, and how far up and down they reach as they travel.
pub struct Rider {
    pub id: &'static str,
    pub points: Vec<Vec3>,
    pub wide: f32,
    pub up: f32,
    pub down: f32,
}
pub fn riders(n: u8) -> Vec<Rider> {
    let g = great(n);
    let i = g.inset(0);
    let b = if g.kuro { 37.6 } else { 29.2 };
    let r = if g.kuro { 3.6 } else { 5.0 };
    vec![
        Rider { id: "matron.a", points: vec![at(22.8 + i, 27.6, 6.75), at(22.8 + i, 72.0, 6.75)], wide: 0.85, up: 0.2, down: 1.65 },
        Rider { id: "matron.b", points: vec![at(b, 40.6, -0.3), at(b, if g.kuro { 64.0 } else { 79.0 }, -0.3)], wide: 0.9, up: 0.2, down: 3.6 },
        Rider { id: "tailor", points: vec![at(66.5 - i, 27.0, 6.75), at(66.5 - i, 73.0, 6.75)], wide: 0.72, up: 0.2, down: 1.6 },
        Rider { id: "tuner", points: (0..=24).map(|k| (k as f32 * 15.0).to_radians()).map(|t| at(46.0 + r * t.cos(), 54.0 + r * t.sin(), 12.1)).collect(), wide: 0.7, up: 0.3, down: 1.65 },
    ]
}
/// The dirs of the compass, as they are used here, so that nobody has to think it over: the street lies to the north of the house's own room.
pub const TO_THE_STREET: usize = N;
pub const TO_THE_FIRES: usize = S;
