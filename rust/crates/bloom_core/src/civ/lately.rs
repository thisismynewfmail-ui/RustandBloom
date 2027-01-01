//! What came into the houses and the streets later, when everything was already standing where it stands.
//!
//! The plans of a house and the recipes for its rooms (`arch::ROOMS`) are as old as the house. What androids have
//! brought with them has not been there so long: a head on a stand in the reading room, a post in the hall for somebody
//! to stand at overnight, a till that knows what everything costs, arms in a bin behind the garage. All of it is set down
//! last, where there happens to be room, with dice of its own. Nothing that was there before moves for it, and nothing
//! gets another number: what somebody has done with their own table stays done, in a world that is saved, too.
//!
//! The same goes for the street: some of its lamps have been given to somebody, and here and there is a post to ask, an
//! arm to be stopped by, or a cloth on the pavement with hands laid out on it. All of that is worked out from where it
//! stands, so that doing it over again changes nothing.
//!
//! And the two houses a modern town is not to be without (`own/machina.rs`) are seen to from here.

use super::arch::*;
use super::canvas::*;
use super::own::{great, machina};
use super::plan::Order;
use super::style::*;
use super::town::{Front, Planner, Town};
use super::ward::Quarter;
use super::ways::Walk;
use crate::civ::history::Kind as Size;
use crate::life::space::prop_box;
use crate::rng::{hash, hash01, Rng};
use crate::world::block::*;
use crate::world::props::{p, DEFS};

/// Where in a room a thing of the sort is put.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum At {
    /// its back to a wall
    Wall,
    /// on a wall, at the height of one's eyes
    Hung,
    /// free on every side
    Open,
    /// on a table, a desk, a chest: whatever has a top
    Top,
    /// hung from the ceiling, high enough to walk under with a hat on
    Up,
}
/// So much of a thing for so much of a room. How likely it is, out of a hundred, for the poorest to the richest.
struct Line {
    rooms: &'static [&'static str],
    what: u16,
    at: At,
    odds: [u8; 5],
    most: u8,
}
const fn line(rooms: &'static [&'static str], what: u16, at: At, odds: [u8; 5], most: u8) -> Line {
    Line { rooms, what, at, odds, most }
}

/// What is where in the houses of Meridian and Kurogane. New lines go to the end, or the ones after them would be
/// numbered otherwise.
const HERE: &[Line] = &[
    // whoever has a head for figures has a place among the files
    line(&["library"], p::HEAD_CRADLE, At::Wall, [55, 70, 80, 88, 90], 2),
    line(&["office", "offices", "bankhall", "post", "control", "signal", "ticket", "police", "press"], p::HEAD_CRADLE, At::Wall, [40, 50, 58, 62, 58], 1),
    line(&["reception", "lab", "lobby", "council", "guild", "newsroom", "observatory"], p::HEAD_CRADLE, At::Wall, [20, 36, 48, 54, 56], 1),
    line(&["study"], p::HEAD_CRADLE, At::Wall, [0, 0, 6, 16, 26], 1),
    // it is cheaper to have somebody at the till who cannot reach into it
    line(&["general", "grocer", "mart", "electronics", "pawn", "department", "books", "tools", "apothecary", "toys", "butcher", "florist"], p::HEAD_TILL, At::Wall, [70, 62, 48, 34, 24], 1),
    line(&["cafe", "noodle", "tavern", "restaurant", "arcade", "club", "casino", "foodcourt"], p::HEAD_TILL, At::Wall, [48, 42, 32, 22, 14], 1),
    // and upstairs, among people who can afford it, one is had to be looked at
    line(&["living", "lounge", "study", "dining", "hall"], p::HEAD_BELL, At::Wall, [0, 0, 0, 8, 20], 1),
    line(&["museum", "gallery", "casino", "club", "throne"], p::HEAD_BELL, At::Open, [0, 0, 0, 40, 60], 2),
    // kept by the shelf: found and not fetched, taken in evidence, or for sale
    line(&["police", "armoury"], p::HEAD_SHELF, At::Wall, [34, 34, 30, 24, 20], 1),
    line(&["pawn"], p::HEAD_SHELF, At::Wall, [45, 40, 30, 20, 10], 1),
    line(&["lab", "library", "lecture"], p::HEAD_SHELF, At::Wall, [10, 18, 26, 34, 40], 1),
    line(&["warehouse", "store", "strongroom"], p::HEAD_SHELF, At::Wall, [3, 3, 3, 4, 4], 1),
    line(&["lab"], p::WAKING_FRAME, At::Wall, [0, 10, 24, 36, 46], 1),
    line(&["arcade"], p::FORTUNE_BOX, At::Wall, [60, 60, 55, 50, 40], 1),
    line(&["tavern", "casino", "foodcourt", "lounge"], p::FORTUNE_BOX, At::Wall, [14, 14, 12, 10, 8], 1),
    // somebody who stands all night has to stand at something
    line(&["hall", "kitchen", "living"], p::CHARGING_POST, At::Wall, [2, 5, 10, 18, 26], 1),
    line(&["flat"], p::CHARGING_POST, At::Wall, [2, 4, 7, 12, 18], 1),
    line(&["lobby", "reception", "ward", "enginebay", "dorm", "barracks", "messhall", "scullery", "servants"], p::CHARGING_POST, At::Wall, [16, 24, 32, 44, 52], 2),
    line(&["factory", "warehouse", "foundry", "garage"], p::CHARGING_POST, At::Wall, [30, 36, 40, 44, 44], 2),
    line(&["electronics", "garage", "boiler", "factory"], p::CELL_RACK, At::Wall, [20, 28, 34, 36, 36], 1),
    // where things are mended there is always something of somebody's
    line(&["garage", "workshop"], p::ASSEMBLY_BENCH, At::Wall, [22, 30, 36, 40, 40], 1),
    line(&["garage", "workshop", "pawn", "boiler"], p::PART_BIN, At::Wall, [48, 40, 28, 16, 8], 1),
    line(&["garage", "electronics"], p::TOOL_TROLLEY, At::Wall, [16, 24, 30, 30, 30], 1),
    line(&["garage", "workshop", "coldroom"], p::HUNG_LIMBS, At::Up, [26, 22, 14, 8, 4], 1),
    line(&["garage", "workshop"], p::HUNG_TRUNK, At::Up, [34, 30, 24, 16, 12], 1),
    line(&["garage", "factory"], p::OIL_PUMP, At::Wall, [26, 24, 22, 20, 20], 1),
    line(&["electronics", "department"], p::PLINTH, At::Open, [0, 14, 26, 38, 46], 1),
    line(&["electronics", "pawn", "gallery"], p::LIMB_STAND, At::Wall, [12, 20, 26, 30, 30], 1),
    line(&["surgery", "lab"], p::DIAGNOSTIC_FRAME, At::Wall, [0, 8, 18, 28, 36], 1),
    line(&["warehouse", "department"], p::PACKING_CASE, At::Wall, [20, 26, 30, 30, 30], 2),
    line(&["store", "cellar"], p::PACKING_CASE, At::Wall, [2, 3, 5, 7, 8], 1),
    line(&["police"], p::STRAPPED_RIG, At::Wall, [30, 30, 26, 22, 18], 1),
    // and on the table
    line(&["workshop", "garage", "garret", "flat", "lab"], p::OPEN_HAND, At::Top, [9, 9, 8, 7, 7], 1),
    line(&["lab", "surgery", "jeweller", "workshop", "pawn", "electronics", "apothecary", "garage"], p::EYE_TRAY, At::Top, [34, 36, 38, 40, 40], 1),
    line(&["workshop", "garage", "lab"], p::SOLDER_IRON, At::Top, [30, 34, 36, 36, 36], 1),
    // and on the wall
    line(&["garage", "workshop", "lab", "classroom", "surgery", "electronics"], p::WALL_CHART, At::Hung, [18, 22, 26, 28, 28], 1),
    line(&["pawn", "electronics", "department"], p::HAND_BOARD, At::Hung, [16, 18, 18, 14, 12], 1),
    line(&["department", "barber", "perfumer", "electronics"], p::FACE_BOARD, At::Hung, [6, 10, 14, 18, 20], 1),
];
/// And what has found its way to everybody else: a thing under glass that was a present, a box at the fair. (In towns
/// where people have money for such things, and one of them is quite enough.)
const ELSEWHERE: &[Line] = &[
    line(&["museum", "gallery", "throne", "council"], p::HEAD_BELL, At::Open, [0, 0, 0, 16, 26], 1),
    line(&["lounge", "study", "living"], p::HEAD_BELL, At::Wall, [0, 0, 0, 1, 4], 1),
    line(&["casino", "arcade", "club", "tavern"], p::FORTUNE_BOX, At::Wall, [0, 3, 5, 7, 7], 1),
];
/// Behind the house, against the fence.
const YARD: &[(&[u16], u16, [u8; 5])] = &[
    (&[GARAGE, PAWN, WAREHOUSE, FACTORY, ELECTRONICS], p::PART_HEAP, [55, 36, 16, 4, 0]),
    (&[TENEMENT, ROW_HOUSE, SHACK, LODGING, CAPSULE], p::PART_HEAP, [10, 5, 1, 0, 0]),
    (&[GARAGE, PAWN, WAREHOUSE], p::SCRAP_BALE, [40, 26, 12, 0, 0]),
    (&[TENEMENT, ROW_HOUSE, LODGING, APARTMENTS], p::PART_BIN, [12, 7, 2, 0, 0]),
    (&[PAWN, GARAGE], p::HEAD_HEAP, [16, 8, 2, 0, 0]),
];
/// Who has somebody beside the front door who asks who is there.
const ANSWERED: &[(&[u16], [u8; 5])] = &[
    (&[TENEMENT, APARTMENTS, LODGING, CAPSULE, SKYSCRAPER], [16, 20, 24, 26, 26]),
    (&[VILLA, MANSION, TOWNHOUSE], [10, 12, 18, 30, 42]),
    (&[TOWN_HALL, BANK, EMBASSY, CLUB, WATCH_HOUSE, PRISON, PAWN], [40, 40, 40, 40, 40]),
    (&[ROW_HOUSE, COTTAGE], [2, 3, 5, 8, 12]),
];

// ---------------------------------------------------------------- in the houses

/// A rectangle on the floor, metres: x0 z0 x1 z1.
type Print = [f32; 4];
fn over(a: &Print, b: &Print) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}
fn grown(a: &Print, by: f32) -> Print {
    [a[0] - by, a[1] - by, a[2] + by, a[3] + by]
}
fn size(kind: u16, dir: usize) -> [f32; 3] {
    let [w, h, d] = DEFS[kind as usize].size.map(|v| v / 32.0);
    if dir % 2 == 1 { [d, h, w] } else { [w, h, d] }
}
fn print(kind: u16, (x, z): (f32, f32), dir: usize) -> Print {
    let [w, _, d] = size(kind, dir);
    [x - w * 0.5, z - d * 0.5, x + w * 0.5, z + d * 0.5]
}
fn air(c: &Canvas, x: i32, y: i32, z: i32) -> bool {
    c.inside(x, y, z) && matches!(c.get(x, y, z), AIR | KEEP)
}
/// Do people here have such things at all?
fn theirs(kind: u16, o: &Order) -> bool {
    let d = &DEFS[kind as usize];
    d.who >> o.culture & 1 == 1 && (d.tier.0..=d.tier.1).contains(&o.tier)
}

struct House<'a> {
    c: &'a mut Canvas,
    o: &'a Order,
}
impl House<'_> {
    /// Is the floor free under a print, and as far up as the thing goes, and is there nobody's furniture in it?
    fn room_for(&self, q: &Print, y: i32, high: f32) -> bool {
        let up = (y as f32 + high - 0.02).floor() as i32;
        let (x0, z0, x1, z1) = ((q[0] + 0.02).floor() as i32, (q[1] + 0.02).floor() as i32, (q[2] - 0.02).floor() as i32, (q[3] - 0.02).floor() as i32);
        for z in z0..=z1 {
            for x in x0..=x1 {
                if !(y..=up.max(y + 1)).all(|h| air(self.c, x, h, z)) || !(full_opaque(self.c.get(x, y - 1, z)) || y == 1 && self.c.get(x, 0, z) == KEEP) {
                    return false;
                }
            }
        }
        self.unused(q, y as f32, high)
    }
    fn unused(&self, q: &Print, y: f32, high: f32) -> bool {
        self.c.props.iter().all(|k| {
            let b = prop_box(k);
            // (one can stand a thing on a rug)
            b[4] - b[1] < 0.12 && b[1] < y + 0.05 || b[4] <= y + 0.02 || b[1] >= y + high || !over(q, &[b[0], b[2], b[3], b[5]])
        })
    }
    /// The floor before doors, ladders, stairs and benches, and before what people sit on, that nothing may stand on.
    fn ways(&self, (x0, z0, x1, z1): (i32, i32, i32, i32), y: i32) -> Vec<Print> {
        let mut v = vec![];
        for z in z0 - 1..=z1 + 1 {
            for x in x0 - 1..=x1 + 1 {
                for h in [y, y - 1] {
                    let s = self.c.get(x, h, z);
                    if s == KEEP || s == AIR {
                        continue;
                    }
                    let kind = fast()[id(s) as usize].kind;
                    let step = kind == Kind::Mat && matches!(meta(s) & 31, shape::STAIR..=6);
                    if h == y && matches!(kind, Kind::Door | Kind::Ladder) || step {
                        for (a, b) in DIR {
                            v.push([(x + a) as f32, (z + b) as f32, (x + a) as f32 + 1.0, (z + b) as f32 + 1.0]);
                        }
                    } else if h == y && kind == Kind::Model {
                        let (a, b) = DIR[(meta(s) & 3) as usize];
                        v.push([(x + a) as f32, (z + b) as f32, (x + a) as f32 + 1.0, (z + b) as f32 + 1.0]);
                    }
                }
            }
        }
        // gaps in a wall that somebody walks through although there is no door in them
        for z in z0..=z1 {
            for x in [x0, x1] {
                let out = if x == x0 { x - 1 } else { x + 1 };
                if air(self.c, out, y, z) && air(self.c, out, y + 1, z) {
                    v.push([x as f32, z as f32, x as f32 + 1.0, z as f32 + 1.0]);
                }
            }
        }
        for x in x0..=x1 {
            for z in [z0, z1] {
                let out = if z == z0 { z - 1 } else { z + 1 };
                if air(self.c, x, y, out) && air(self.c, x, y + 1, out) {
                    v.push([x as f32, z as f32, x as f32 + 1.0, z as f32 + 1.0]);
                }
            }
        }
        v
    }
    /// Somewhere in a room for one of them: where its middle goes, how high, and which way it faces.
    fn find(&self, kind: u16, at: At, r: &Room, dice: &mut Rng) -> Option<(f32, f32, f32, usize)> {
        let (x0, z0, x1, z1, y) = (r.x0, r.z0, r.x1, r.z1, r.y);
        let ways = self.ways((x0, z0, x1, z1), y);
        let clear = |q: &Print| ways.iter().all(|w| !over(q, w));
        let mut found: Vec<(f32, f32, f32, usize)> = vec![];
        match at {
            At::Wall | At::Hung => {
                let hung = at == At::Hung;
                let lift = if hung { 1.62 - DEFS[kind as usize].size[1] / 64.0 } else { 0.0 };
                for dir in 0..4usize {
                    let [w, h, d] = size(kind, dir);
                    let back = (dir + 2) % 4;
                    let (a0, a1, from, to) = if dir % 2 == 0 { (x0, x1, z0, z1) } else { (z0, z1, x0, x1) };
                    let wide = if dir % 2 == 0 { w } else { d };
                    let deep = if dir % 2 == 0 { d } else { w };
                    // any row of the floor will do that has a wall behind it, not only the last one
                    for row in from..=to {
                        let edge = if matches!(back, S | E) { row as f32 + 1.0 - deep * 0.5 - 0.03 } else { row as f32 + deep * 0.5 + 0.03 };
                        let mut u = a0 as f32 + wide * 0.5 + 0.04;
                        while u + wide * 0.5 <= a1 as f32 + 0.97 {
                            let (x, z) = if dir % 2 == 0 { (u, edge) } else { (edge, u) };
                            let q = print(kind, (x, z), dir);
                            let cells = (u - wide * 0.5 + 0.02).floor() as i32..=(u + wide * 0.5 - 0.02).floor() as i32;
                            let wall = cells.clone().all(|k| {
                                let (bx, bz) = if dir % 2 == 0 { (k, row + DIR[back].1) } else { (row + DIR[back].0, k) };
                                (lift.max(0.0) as i32..=(lift + h - 0.3).max(0.0) as i32).all(|e| full_opaque(self.c.get(bx, y + e, bz)))
                            });
                            if hung {
                                // (over a desk is as good a place as any, but not over a door)
                                let open = cells.clone().all(|k| { let (cx, cz) = if dir % 2 == 0 { (k, row) } else { (row, k) }; (0..=2).all(|e| air(self.c, cx, y + e, cz)) });
                                if wall && open && self.unused(&grown(&q, 0.05), y as f32 + lift - 0.1, h + 0.2) {
                                    found.push((x, y as f32 + lift, z, dir));
                                }
                            } else if wall && clear(&q) && self.room_for(&q, y, h) {
                                // somebody has to be able to stand before it
                                let (fx, fz) = DIR[dir];
                                let (mx, mz) = (x + fx as f32 * (deep * 0.5 + 0.5), z + fz as f32 * (deep * 0.5 + 0.5));
                                if self.room_for(&[mx - 0.42, mz - 0.42, mx + 0.42, mz + 0.42], y, 1.7) {
                                    found.push((x, y as f32, z, dir));
                                }
                            }
                            u += 0.5;
                        }
                    }
                }
            }
            At::Open => {
                for z in z0..=z1 {
                    for x in x0..=x1 {
                        let (x, z) = (x as f32 + 0.5, z as f32 + 0.5);
                        let q = print(kind, (x, z), 0);
                        if clear(&grown(&q, 0.2)) && self.room_for(&grown(&q, 0.85), y, size(kind, 0)[1]) {
                            found.push((x, y as f32, z, dice.below(4)));
                        }
                    }
                }
            }
            At::Up => {
                let h = size(kind, 0)[1];
                for z in z0..=z1 {
                    for x in x0..=x1 {
                        let Some(top) = (y + 1..y + 12).find(|e| !air(self.c, x, *e, z)) else { continue };
                        let foot = top as f32 - h;
                        if foot < y as f32 + 1.9 || !full_opaque(self.c.get(x, top, z)) {
                            continue;
                        }
                        let dir = dice.below(4);
                        let q = print(kind, (x as f32 + 0.5, z as f32 + 0.5), dir);
                        let cells = (q[0].floor() as i32..=q[2].floor() as i32).flat_map(|a| (q[1].floor() as i32..=q[3].floor() as i32).map(move |b| (a, b)));
                        if cells.clone().all(|(a, b)| (foot.floor() as i32..top).all(|e| air(self.c, a, e, b)) && full_opaque(self.c.get(a, top, b))) && self.unused(&q, foot, h) {
                            found.push((x as f32 + 0.5, foot, z as f32 + 0.5, dir));
                        }
                    }
                }
            }
            At::Top => {
                let [w, h, d] = size(kind, 0);
                for t in self.c.props.iter().filter(|t| DEFS[t.kind as usize].tags.contains(&"top") && (t.pos[1] - y as f32).abs() < 0.1) {
                    let b = prop_box(t);
                    if b[0] < x0 as f32 || b[2] < z0 as f32 || b[3] > x1 as f32 + 1.0 || b[5] > z1 as f32 + 1.0 {
                        continue;
                    }
                    for i in 0..9 {
                        let (x, z) = (b[0] + (b[3] - b[0]) * (0.2 + 0.3 * (i % 3) as f32), b[2] + (b[5] - b[2]) * (0.3 + 0.2 * (i / 3) as f32));
                        let q = [x - w * 0.5, z - d * 0.5, x + w * 0.5, z + d * 0.5];
                        if q[0] >= b[0] && q[1] >= b[2] && q[2] <= b[3] && q[3] <= b[5] && self.unused(&q, b[4] + 0.03, h) {
                            found.push((x, b[4], z, dice.below(2) * 2));
                        }
                    }
                }
            }
        }
        (!found.is_empty()).then(|| found[dice.below(found.len())])
    }
    fn put(&mut self, kind: u16, (x, y, z, dir): (f32, f32, f32, usize), dice: &mut Rng) {
        self.c.prop(kind, x, y, z, dir as f32, self.o.culture, self.o.tier, dice.next_u64() as u32);
    }
    /// Beside the front door, at the height of a face, where the wall is a wall.
    fn answer(&mut self, dice: &mut Rng) {
        let Some(e) = self.c.marks.iter().find(|m| m.kind == MarkKind::Entry).map(|m| m.at) else { return };
        // the door is the first one straight ahead
        let Some(z) = (e.2.max(0)..(e.2.max(0) + 14).min(self.c.d)).find(|z| { let s = self.c.get(e.0, 1, *z); s != KEEP && fast()[id(s) as usize].kind == Kind::Door }) else { return };
        let near = |c: &Canvas, x: i32| (1..=2).all(|y| full_opaque(c.get(x, y, z))) && (1..=3).all(|y| air(c, x, y, z - 1)) && c.get(x, 3, z) != AIR;
        let sides: Vec<i32> = [1, -1, 2, -2].into_iter().map(|q| e.0 + q).filter(|x| near(self.c, *x)).collect();
        let Some(x) = sides.first() else { return };
        let [_, h, d] = size(p::DOOR_NICHE, 0);
        let at = (*x as f32 + 0.5, 2.0, z as f32 - d * 0.5 - 0.02, N);
        if self.unused(&print(p::DOOR_NICHE, (at.0, at.2), N), at.1, h) {
            self.put(p::DOOR_NICHE, at, dice);
        }
    }
    /// Behind the house, on the bare ground.
    fn behind(&mut self, kind: u16, dice: &mut Rng) {
        let [_, h, _] = size(kind, 0);
        let front = self.c.rooms.iter().filter(|r| r.y == 1).map(|r| r.z1).max().unwrap_or(self.c.d);
        let mut found = vec![];
        for z in front..self.c.d {
            for x in 0..self.c.w {
                let dir = [S, E, W][dice.below(3)];
                let q = print(kind, (x as f32 + 0.5, z as f32 + 0.5), dir);
                if q[0] < 0.1 || q[1] < front as f32 + 1.2 || q[2] > self.c.w as f32 - 0.1 || q[3] > self.c.d as f32 - 0.1 {
                    continue;
                }
                // on the ground itself, and under the sky
                let (a, b) = (q[0].floor() as i32..=q[2].floor() as i32, q[1].floor() as i32..=q[3].floor() as i32);
                let bare = b.clone().all(|b| a.clone().all(|a| (1..6).all(|y| self.c.get(a, y, b) == KEEP) && self.c.get(a, 0, b) != AIR && self.c.get(a, 0, b) != WATER));
                if bare && self.unused(&grown(&q, 0.1), 1.0, h) {
                    found.push((x as f32 + 0.5, 1.0, z as f32 + 0.5, dir));
                }
            }
        }
        // as far from the door as it will go
        if let Some(at) = found.into_iter().max_by(|a, b| (a.2 + a.0 * 0.01).total_cmp(&(b.2 + b.0 * 0.01))) {
            self.put(kind, at, dice);
        }
    }
}

/// So many of these, in a room somebody has drawn by hand, wherever there is space between what is there already. What
/// would be in the way is carried out again.
pub(super) fn among(c: &mut Canvas, o: &Order, r: &Room, what: &[(u16, At, u8)], dice: &mut Rng) {
    let had = c.props.len();
    let mut h = House { c, o };
    for (kind, at, n) in what.iter().filter(|w| theirs(w.0, o)) {
        for _ in 0..*n {
            match h.find(*kind, *at, r, dice) {
                Some(q) => h.put(*kind, q, dice),
                None => break,
            }
        }
    }
    clear_out(c, had);
}

/// Take out again, the last first, whatever has been set down since there were so many things in the house and keeps
/// somebody from their bed.
fn clear_out(c: &mut Canvas, had: usize) {
    if !c.props[had..].iter().any(|q| DEFS[q.kind as usize].solid) {
        return;
    }
    let new = c.props.split_off(had);
    let before = lost(c);
    c.props.extend(new);
    while c.props.len() > had && lost(c) > before {
        let Some(i) = (had..c.props.len()).rev().find(|i| DEFS[c.props[*i].kind as usize].solid) else { break };
        c.props.remove(i);
    }
}

/// Seats, beds and benches that nobody can get to.
fn lost(c: &Canvas) -> usize {
    use crate::world::props::Use;
    let k = Walk::of(c);
    let mut n = c.props.iter().filter(|q| matches!(DEFS[q.kind as usize].what, Use::Sleep(_) | Use::Sit(_)) && !k.near(q.pos[0].floor() as i32, q.pos[1].round() as i32, q.pos[2].floor() as i32)).count();
    for y in -c.below..c.h {
        for z in 0..c.d {
            for x in 0..c.w {
                let s = c.get(x, y, z);
                n += (s != KEEP && fast()[id(s) as usize].kind == Kind::Model && !k.near(x, y, z)) as usize;
            }
        }
    }
    n
}

/// Is there to be a box beside its front door in which somebody asks who is there? (They are the dice of `arrive`: so one knows it without having to draw the house.)
pub(crate) fn is_answered(o: &Order) -> bool {
    let (a, tier) = (kin(o.arch), o.tier.min(4) as usize);
    let mut dice = Rng::new(hash(o.seed, &[0x1A7E, 1000]));
    let yes = ANSWERED.iter().fold(false, |yes, (who, odds)| dice.chance(odds[tier] as f32 / 100.0) && who.contains(&a) || yes);
    yes && matches!(o.culture, METRO | KURO) && o.wear <= 45
}
/// Set down in a finished house whatever has come into it since. Nothing in it is moved, and nothing is in anybody's way.
pub(super) fn arrive(c: &mut Canvas, o: &Order) {
    let modern = matches!(o.culture, METRO | KURO);
    if o.culture == HUSK || o.wear > 45 || machina::makes(o.arch) || machina::unmakes(o.arch) {
        return;
    }
    let had = c.props.len();
    let tier = o.tier.min(4) as usize;
    let rooms = c.rooms.clone();
    let mut h = House { c, o };
    let lines = if modern { HERE } else { ELSEWHERE };
    for (i, l) in lines.iter().enumerate() {
        if l.odds[tier] == 0 || !theirs(l.what, o) {
            continue;
        }
        let mut left = l.most;
        for (k, r) in rooms.iter().enumerate().filter(|r| l.rooms.contains(&r.1.kind)) {
            let mut dice = Rng::new(hash(o.seed, &[0x1A7E, i as i64, k as i64]));
            if left == 0 || !dice.chance(l.odds[tier] as f32 / 100.0) {
                continue;
            }
            // (what is not too large can stand by itself, if there is no wall left for it)
            let small = l.at == At::Wall && size(l.what, 0)[0] < 1.2;
            if let Some(at) = h.find(l.what, l.at, r, &mut dice).or_else(|| small.then(|| h.find(l.what, At::Open, r, &mut dice)).flatten()) {
                h.put(l.what, at, &mut dice);
                left -= 1;
            }
        }
    }
    if modern {
        let a = kin(o.arch);
        let mut dice = Rng::new(hash(o.seed, &[0x1A7E, 1000]));
        for (who, odds) in ANSWERED {
            let yes = dice.chance(odds[tier] as f32 / 100.0);
            if yes && who.contains(&a) {
                h.answer(&mut dice);
            }
        }
        for (i, (who, what, odds)) in YARD.iter().enumerate() {
            let mut dice = Rng::new(hash(o.seed, &[0x1A7E, 2000 + i as i64]));
            if dice.chance(odds[tier] as f32 / 100.0) && who.contains(&a) {
                h.behind(*what, &mut dice);
            }
        }
    }
    clear_out(c, had);
}

// ---------------------------------------------------------------- in the streets

/// Is this one of the two that every town and capital of theirs is to have? (Then it is not left to chance: `owed`.)
pub(super) fn due(who: u8, a: u16) -> bool {
    matches!(who, METRO | KURO) && machina::both(who).contains(&a) || great::is_great(a)
}
impl Planner<'_> {
    /// The capital of a modern people has the great works in place of the one that every town has. It takes as much ground as fifteen houses, and so it chooses before anybody else does; if there is no good ground for it, it is
    /// built on water that has been filled in. With dice of its own.
    pub(super) fn great_yard(&mut self) {
        let Some(a) = great::of(self.s.culture).filter(|_| self.s.kind == Size::Capital && great::stand()) else { return };
        let theirs = std::mem::replace(&mut self.r, Rng::new(hash(self.s.seed, &[0x1A7E, 92])));
        let tier = (self.s.wealth - 0.5).clamp(0.0, 4.0);
        if !self.apart_somehow(a, tier) { self.somewhere(a, tier, 96, &[0.44, 0.52, 0.60, 0.68, 0.76, 0.84, 0.92, 1.0], i32::MAX, i16::MAX); }
        self.r = theirs;
    }
    /// See to it that both are there: along a street, as any other trade would be, or, if there was no room on one, on
    /// ground of its own with a road round it. With dice of its own, so that nobody else is given another address for it.
    /// Says whether any streets had to go.
    pub(super) fn owed(&mut self, fronts: &[Front]) -> bool {
        let who = self.s.culture;
        if !matches!(who, METRO | KURO) || !matches!(self.s.kind, Size::Town | Size::Capital) {
            return false;
        }
        let theirs = std::mem::replace(&mut self.r, Rng::new(hash(self.s.seed, &[0x1A7E, 2])));
        let mut any = false;
        for a in machina::both(who) {
            // (a capital has the great one by now: `great_yard`)
            if machina::unmakes(a) && self.t.lots.iter().any(|l| great::is_great(l.order.arch)) { continue; }
            self.deal(&[(a, if machina::makes(a) { 2 } else { 3 })], fronts);
            if !self.t.lots.iter().any(|l| l.order.arch == a) {
                // (the ones who make them are shown the better ground)
                let tier = if machina::makes(a) { self.s.wealth + 0.5 } else { self.s.wealth - 0.5 };
                any |= self.apart_somehow(a, tier.clamp(0.0, 4.0));
            }
        }
        self.r = theirs;
        any
    }
}

/// So many of a hundred lamps have somebody in them.
fn attended(t: &Town, x: f32, z: f32) -> f32 {
    let base = match t.culture { METRO => 0.15, KURO => 0.24, _ => return 0.0 };
    let q = t.ward_at(x as i32, z as i32).map(|w| w.kind);
    base * match q {
        Some(Quarter::Heart | Quarter::Night | Quarter::Market) => 1.35,
        Some(Quarter::Villas) => 0.35,
        Some(Quarter::Slum | Quarter::Works | Quarter::Garrison) => 1.6,
        _ => 0.9,
    }
}
/// Give some of its lamps to somebody: those from number `from` on, or only the last, if there are not so many.
pub(super) fn relight(t: &mut Town, from: usize) {
    if t.kit.is_empty() || !matches!(t.culture, METRO | KURO) {
        return;
    }
    for i in from.min(t.kit.len() - 1)..t.kit.len() {
        let (kind, x, z, _) = t.kit[i];
        if kind == p::STREET_LAMP && hash01(0x1A7E, &[(x * 8.0) as i64, (z * 8.0) as i64]) < attended(t, x, z) {
            t.kit[i].0 = p::HEAD_LAMP;
        }
    }
}

/// What there is only here: a thing to ask the way of, an arm across the road, hands laid out on a cloth.
const NEW: [u16; 7] = [p::HEAD_KIOSK, p::HEAD_SIGNAL, p::FORTUNE_BOX, p::PART_BLANKET, p::PART_HEAP, p::HEAD_HEAP, p::PART_BIN];

/// Furnish the streets of a town with them, if nobody has yet. It can be asked again as often as one likes.
pub(super) fn streets(t: &mut Town) {
    // (where there are no quarters any more there is nobody to sit in a lamp either)
    if t.wards.is_empty() || t.culture == HUSK {
        return;
    }
    let modern = matches!(t.culture, METRO | KURO);
    relight(t, 0);
    let large = matches!(t.kind, Size::Town | Size::Capital);
    if !large && !modern || t.kit.iter().any(|k| NEW.contains(&k.0)) {
        return;
    }
    let capital = t.kind == Size::Capital;
    let (cx, cz) = ((t.x0 + t.n / 2) as f32, (t.z0 + t.n / 2) as f32);
    let mut dice = Rng::new(hash(t.seed, &[0x1A7E]));
    let mut put: Vec<(u16, f32, f32, f32)> = vec![];
    let tile = |t: &Town, x: f32, z: f32| t.tile_at(x.floor() as i32, z.floor() as i32);
    let clear = |t: &Town, put: &[(u16, f32, f32, f32)], x: f32, z: f32, d: f32| t.kit.iter().chain(put).all(|k| (k.1 - x).abs() + (k.2 - z).abs() > d) && t.trees.iter().all(|q| (q.0 as f32 + 0.5 - x).abs() + (q.1 as f32 + 0.5 - z).abs() > d);
    let lanes: Vec<_> = t.streets.iter().cloned().collect();
    let along = |s: &super::town::Street| { let (dx, dz) = (s.b[0] - s.a[0], s.b[1] - s.a[1]); let l = dx.hypot(dz).max(0.01); (dx / l, dz / l, l) };
    if modern {
        // ---- where two streets cross there is somebody who sees people over
        let mut cross: Vec<(f32, f32, f32, f32)> = vec![];
        for (i, a) in lanes.iter().enumerate().filter(|s| s.1.half >= 2.4) {
            let (ax, az, la) = along(a);
            for b in lanes[i + 1..].iter().filter(|s| s.half >= 2.4) {
                let (bx, bz, lb) = along(b);
                let turn = ax * bz - az * bx;
                if turn.abs() < 0.6 {
                    continue;
                }
                let (px, pz) = (b.a[0] - a.a[0], b.a[1] - a.a[1]);
                let (u, v) = ((px * bz - pz * bx) / turn, (px * az - pz * ax) / turn);
                if u < -4.0 || v < -4.0 || u > la + 4.0 || v > lb + 4.0 {
                    continue;
                }
                let at = (a.a[0] + ax * u, a.a[1] + az * u);
                for (p1, p2) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                    let (e, f) = ((b.half + 1.1) * p1, (a.half + 1.1) * p2);
                    let (x, z) = (at.0 + ax * e + bx * f, at.1 + az * e + bz * f);
                    if tile(t, x, z) == super::town::WALK && clear(t, &[], x, z, 1.8) {
                        // (it stands with its face to the crossing)
                        let face = if ax.abs() > 0.5 { if p2 > 0.0 { 0.0 } else { 2.0 } } else if p2 > 0.0 { 3.0 } else { 1.0 };
                        cross.push(((x - cx).hypot(z - cz), x, z, face));
                        break;
                    }
                }
            }
        }
        cross.sort_by(|a, b| a.0.total_cmp(&b.0));
        let most = match t.kind { Size::Capital => 9, Size::Town => 5, Size::Village => 1, _ => 0 };
        for (_, x, z, face) in cross {
            if put.len() < most && put.iter().all(|q| (q.1 - x).hypot(q.2 - z) > 34.0) {
                put.push((p::HEAD_SIGNAL, x, z, face));
            }
        }
    }
    // ---- along the pavements, a stretch at a time, whatever a quarter has of the sort
    let mut at: Vec<(f32, f32, f32)> = vec![];
    for s in &lanes {
        let (ux, uz, l) = along(s);
        let edge = s.half + if s.walk >= 1.0 { s.walk - 0.7 } else { 1.0 };
        let mut q = 5.0;
        while q < l - 3.0 {
            for side in [-1.0f32, 1.0] {
                let (x, z) = (s.a[0] + ux * q - uz * edge * side, s.a[1] + uz * q + ux * edge * side);
                let face = if ux.abs() > uz.abs() { if side > 0.0 { 0.0 } else { 2.0 } } else if side > 0.0 { 1.0 } else { 3.0 };
                at.push((x, z, face));
            }
            q += 3.5;
        }
    }
    dice.shuffle(&mut at);
    let quarter = |t: &Town, x: f32, z: f32| t.ward_at(x as i32, z as i32).map(|w| w.kind);
    let wants: &[(u16, usize, fn(Option<Quarter>, f32) -> bool, f32)] = if modern {
        &[
            (p::HEAD_KIOSK, 5, |q, _| matches!(q, Some(Quarter::Heart | Quarter::Market | Quarter::Night | Quarter::College | Quarter::Harbour) | None), 40.0),
            (p::FORTUNE_BOX, 2, |q, _| matches!(q, Some(Quarter::Night | Quarter::Market | Quarter::Foreign)), 60.0),
            (p::PART_BLANKET, 5, |q, tier| tier < 1.6 && matches!(q, Some(Quarter::Slum | Quarter::Market | Quarter::Works | Quarter::Foreign | Quarter::Homes)), 24.0),
            (p::PART_BIN, 4, |q, tier| tier < 1.5 && matches!(q, Some(Quarter::Slum | Quarter::Works)), 26.0),
        ]
    } else {
        // (it came with the fair, and the fair went on without it)
        &[(p::FORTUNE_BOX, 1, |q, _| matches!(q, Some(Quarter::Market | Quarter::Night | Quarter::Heart)), 99.0)]
    };
    for (kind, most, ok, apart) in wants {
        let most = if capital { *most } else { (*most + 1) / 2 };
        let mut n = 0;
        for (x, z, face) in &at {
            if n == most {
                break;
            }
            let walk = tile(t, *x, *z) == super::town::WALK || tile(t, *x, *z) == super::town::PLAZA_T;
            if walk && ok(quarter(t, *x, *z), t.tier_of(*x as i32, *z as i32)) && clear(t, &put, *x, *z, 2.6) && put.iter().all(|q| q.0 != *kind || (q.1 - x).hypot(q.2 - z) > *apart) {
                put.push((*kind, *x, *z, *face));
                n += 1;
            }
        }
    }
    // ---- and on ground that is nobody's, a few steps from the road, what nobody has come for
    // (and where no tree stands: nobody has felled any where the town has not levelled the ground)
    let laid = t.laid();
    if modern {
        let mut n = 0;
        for (x, z, _) in at.iter().step_by(2) {
            let most = if capital { 7 } else if large { 4 } else { 1 };
            if n == most {
                break;
            }
            let (a, b) = (dice.range(3.0, 9.0) * if dice.chance(0.5) { 1.0 } else { -1.0 }, dice.range(3.0, 9.0) * if dice.chance(0.5) { 1.0 } else { -1.0 });
            let (x, z) = (x + a, z + b);
            let waste = (-2..=2).all(|p| (-2..=2).all(|q| { let (px, pz) = (x + p as f32, z + q as f32); matches!(tile(t, px, pz), super::town::WILD | super::town::GREEN) && t.ix(px.floor() as i32, pz.floor() as i32).is_some_and(|i| !t.wet.at(i) && (!laid || t.hold.at(i) > 180)) }));
            // (it lies on the level, or half of it would hang in the air)
            let h = |p: i32, q: i32| t.ix(x.floor() as i32 + p, z.floor() as i32 + q).map_or(0, |i| t.h2.at(i));
            let level = [(-1, -1), (1, -1), (-1, 1), (1, 1), (0, 0)].iter().map(|(p, q)| h(*p, *q)).collect::<Vec<_>>();
            let poor = t.tier_of(x as i32, z as i32) < 1.5 || matches!(quarter(t, x, z), Some(Quarter::Slum | Quarter::Works | Quarter::Edge));
            if waste && poor && level.iter().max() == level.iter().min() && clear(t, &put, x, z, 3.0) {
                put.push((if n % 3 == 2 { p::HEAD_HEAP } else { p::PART_HEAP }, x, z, dice.below(4) as f32));
                n += 1;
            }
        }
    }
    put.into_iter().for_each(|k| { t.kit.push(k); });
}

#[cfg(test)]
mod tests {
    use super::super::own::kuro::LANTERN_ALLEY;
    use super::super::plan::build;
    use super::*;
    use crate::world::berths;

    fn order(arch: u16, culture: u8, tier: u8, seed: u64) -> Order {
        Order { arch, culture, tier, seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 }
    }
    fn anybody(c: &Canvas) -> usize {
        c.props.iter().map(|q| berths::sockets(q.kind)).sum()
    }

    /// Every line of the tables names rooms there are and things those people have, and comes up somewhere.
    #[test]
    fn everything_in_the_tables_turns_up() {
        for l in HERE.iter().chain(ELSEWHERE) {
            for r in l.rooms {
                assert!(ROOMS.iter().any(|q| q.0 == *r) || *r == "newsroom" || *r == "throne", "there is no room called {r}");
            }
        }
        let mut seen = std::collections::BTreeMap::<u16, usize>::new();
        for a in 0..ARCHES.len() as u16 {
            for c in [METRO, KURO].into_iter().filter(|c| builds(*c, a) && ARCHES[a as usize].cat != Cat::Mega) {
                let t = ARCHES[a as usize].tier;
                for tier in t.0..=t.1 {
                    for seed in 0..2 {
                        build(&order(a, c, tier, 4100 + tier as u64 * 7 + seed)).c.props.iter().for_each(|q| *seen.entry(q.kind).or_default() += 1);
                    }
                }
            }
        }
        let short: Vec<&str> = HERE.iter().map(|l| l.what).chain(YARD.iter().map(|y| y.1)).filter(|k| !seen.contains_key(k)).map(|k| DEFS[k as usize].name).collect();
        eprintln!("{}", seen.iter().filter(|q| new_here(*q.0)).map(|(k, n)| format!("{} {n}", DEFS[*k as usize].name)).collect::<Vec<_>>().join(", "));
        assert!(short.is_empty(), "nobody has any of these: {}", short.join(", "));
        assert!(seen.get(&p::DOOR_NICHE).is_some_and(|n| *n >= 3), "nobody answers a door");
    }

    /// Houses that stood before there was any of this are the same houses, block for block, and the first of their
    /// furniture is the furniture they had: how much of it there was, and what it comes to, was written down before.
    /// (`examples/fingerprint.rs` does this for every drawing there is.)
    #[test]
    fn an_old_house_is_the_house_it_was() {
        use crate::rng::splitmix;
        const WAS: &[(u16, u8, u8, (i32, i32), u64, usize, u64)] = &[
            (LANTERN_ALLEY, KURO, 0, (19, 25), 0x9390abf990851015, 83, 0x9ae00140076db9a4),
            (LIBRARY, METRO, 2, (22, 26), 0x94fe7e2fdbda3784, 187, 0x39dcf61caa8432c8),
            (LIBRARY, KURO, 3, (23, 27), 0x45678ddf02ff000d, 95, 0x13696d1c5ed74763),
            (POST_OFFICE, METRO, 2, (17, 19), 0x02d50b8ab64ff73a, 71, 0x28a9ead232a010f4),
            (WATCH_HOUSE, KURO, 3, (21, 25), 0x74d19e1318ec6c87, 94, 0x71b37c974d6762d8),
            (PAWN, METRO, 0, (13, 16), 0x88cc8a6046cc8ecf, 26, 0xd1a847baba3e4c76),
            (TENEMENT, KURO, 1, (19, 20), 0x570e5c9616eea642, 136, 0x3056a8c1755e077e),
            (MUSEUM, CROWN, 3, (30, 29), 0x225f2428ae81fa97, 248, 0x6b47ac2933090c4a),
        ];
        for (a, c, tier, size, blocks, n, things) in WAS {
            let p = build(&Order { arch: *a, culture: *c, tier: *tier, seed: 5000 + *c as u64, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 });
            let b = p.c.b.iter().fold(7u64, |h, s| splitmix(h ^ *s as u64));
            let b = p.c.marks.iter().fold(b, |h, m| splitmix(h ^ (m.at.0 as u64) << 40 ^ (m.at.1 as u64) << 20 ^ m.at.2 as u64 ^ (m.dir as u64) << 56));
            let f = p.c.props[..*n].iter().fold(9u64, |h, q| splitmix(h ^ (q.kind as u64) << 32 ^ q.seed as u64 ^ (q.pos[0].to_bits() as u64) << 16 ^ (q.pos[1].to_bits() as u64) << 8 ^ q.pos[2].to_bits() as u64 ^ (q.yaw.to_bits() as u64) << 24));
            assert_eq!((p.c.w, p.c.d), *size, "{} has another plan", ARCHES[*a as usize].name);
            assert!(b == *blocks && f == *things, "the {} of {} is not the one it was: somebody who has a saved world will find their things in somebody else's house", ARCHES[*a as usize].name, PEOPLES[*c as usize]);
        }
    }

    /// The old things of a house are the first things of it still, in the same places: only the end of the list is new.
    #[test]
    fn nothing_old_is_moved_for_it() {
        let mut late = 0;
        for (a, c) in [(LIBRARY, METRO), (WATCH_HOUSE, KURO), (GARAGE, METRO), (PAWN, KURO), (ELECTRONICS, METRO), (MUSEUM, CROWN), (HOSPITAL, METRO)] {
            for seed in 0..6u64 {
                let p = build(&order(a, c, ARCHES[a as usize].tier.1.min(3), 900 + seed));
                let n = p.c.props.iter().rposition(|q| !new_here(q.kind)).map_or(0, |i| i + 1);
                assert!(p.c.props[..n].iter().all(|q| !new_here(q.kind)), "something new stands among the old things of {}", ARCHES[a as usize].name);
                late += p.c.props.len() - n;
            }
        }
        assert!(late > 20, "{late}");
    }
    fn new_here(k: u16) -> bool {
        k >= p::HEAD_SHELF
    }

    /// Two towns out of the same seed are lit by the same people, and to furnish one again changes nothing.
    #[test]
    fn a_street_is_furnished_once() {
        let map = crate::world::map::Map::generate(3);
        let h = super::super::history::History::write(&map);
        let mut n = 0;
        for s in h.living().filter(|s| matches!(s.culture, METRO | KURO) && s.kind == Size::Town).take(2) {
            let t = super::super::town::plan_town(&map, s, &[]);
            let mut again = t.clone();
            streets(&mut again);
            assert!(again.kit == t.kit, "{} is not the same the second time", s.name);
            let count = |k: u16| t.kit.iter().filter(|q| q.0 == k).count();
            assert!(count(p::HEAD_LAMP) >= 3 && count(p::STREET_LAMP) > count(p::HEAD_LAMP), "{} has {} lamps with somebody in them and {} without", s.name, count(p::HEAD_LAMP), count(p::STREET_LAMP));
            assert!(count(p::HEAD_KIOSK) + count(p::HEAD_SIGNAL) >= 2, "{}", s.name);
            n += 1;
        }
        assert!(n > 0);
    }

    /// The modern peoples have somebody's head in a great many houses, and the others in hardly any.
    #[test]
    fn there_is_a_place_for_a_head_all_over_a_modern_city() {
        let share = |c: u8, of: &[u16], tier: u8| {
            let (mut n, mut k) = (0, 0);
            for a in of.iter().filter(|a| builds(c, **a)) {
                for s in 0..8 {
                    n += 1;
                    let q = ARCHES[*a as usize].tier;
                    k += (anybody(&build(&order(*a, c, tier.clamp(q.0, q.1), 300 + s)).c) > 0) as i32;
                }
            }
            k as f32 / n as f32
        };
        let public = [LIBRARY, WATCH_HOUSE, BANK, POST_OFFICE, PAWN, ELECTRONICS, GENERAL];
        for c in [METRO, KURO] {
            assert!(share(c, &public, 1) > 0.4 && share(c, &public, 3) > 0.4, "{c}: {} {}", share(c, &public, 1), share(c, &public, 3));
            assert!(share(c, &[TENEMENT, APARTMENTS, ROW_HOUSE], 1) < 0.6);
        }
        assert!(share(HEARTH, &public, 3) < 0.05 && share(OSSU, &public, 1) < 0.02);
    }
}
