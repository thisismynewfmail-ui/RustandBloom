//! What stands on the tube of the master desk (`control.rs`): the whole of a great works on one glass, folded out like a box that somebody has opened from the street.
//!
//! It is folded out for whoever stands at the desk, and they look at the street: the right wall is on their left hand and the left wall on their right, as on the two boards beside it and as outside the windows, storey under
//! storey, with column A by the middle. In the middle the two wheels, looked at from above, and under them what hangs in the hall; at the top the rooms by the street, and at the bottom the floor, with the fires at the
//! lowest edge of it. Everybody who is in the house is a point there, where they are ([`spot`]). [`Drawing`] is what never moves, once for each of the two houses, and [`Board`] what does: one walk over everybody, and nothing else.

use super::control::{address, in_the_wall, wheel_at, Typed};
use super::wall::{Lamp, Sort};
use super::{Id, It, Place};
use crate::civ::own::great::numbers::great;
use crate::civ::own::mill::layout;
use crate::life::society::Society;
use crate::life::stage::Stage;
use bloom_mill::flow::{circuit, End, Graph, St, Tok, Where};
use bloom_mill::gears::Waits;
use bloom_mill::plan;
use bloom_mill::plan_great::FLOORS;
use bloom_mill::station::{self, control};
use bloom_mill::works::What;
use glam::Vec3;
use std::sync::OnceLock;

/// So many points wide and high it is.
pub const TUBE: [f32; 2] = [700.0, 760.0];
/// The middle of the two wheels on it, and how wide each is, from the middle to the hooks.
pub const HUB: [f32; 2] = [350.0, 216.0];
pub const RIM: [f32; 2] = [84.0, 62.0];
/// How wide a column is on the glass, and how high a storey; where the first of either begins.
const COLUMN: f32 = 31.0;
const STOREY: f32 = 49.0;
const TOP: f32 = 122.0;
/// Where column A begins, by the middle: that of the left wall, and that of the right one, which goes the other way.
const INNER: [f32; 2] = [443.0, 257.0];
/// Between those two lies the floor.
const FLOOR: [f32; 2] = [540.0, 748.0];

/// The parts of the drawing. A line that goes from one into another is not drawn between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sheet { Street, Left, Right, Wheels, Nave, Floor }

/// How far a storey is drawn in towards the middle, by how high something is that belongs to it.
fn drawn_in(house: u8, y: f32) -> f32 {
    great(house).inset((((y / 7.0).floor() * 7.0) as i32).clamp(-49, 0))
}
/// Where something is on the glass that is there in the house, in the house's own room; `wheel`: which of the two it hangs on.
pub fn spot(house: u8, p: Vec3, wheel: Option<usize>) -> (Sheet, [f32; 2]) {
    // (as the house counts: from the left wall, from the street)
    let (a, b, y) = (92.0 - p.x, p.z, p.y);
    if let Some(k) = wheel {
        let v = glam::Vec2::new(p.x - 46.0, b - 54.0).normalize_or(glam::Vec2::NEG_Y) * RIM[k.min(1)];
        return (Sheet::Wheels, [HUB[0] + v.x, HUB[1] + v.y]);
    }
    if b < 26.0 && y > -20.0 { return (Sheet::Street, [30.0 + p.x / 92.0 * 640.0, 14.0 + b.max(0.0) / 26.0 * 92.0 - y.clamp(-7.0, 14.0) * 0.9]); }
    if y < -42.6 && (26.0..=66.0).contains(&a) { return (Sheet::Floor, [60.0 + (p.x - 20.0) / 52.0 * 580.0, FLOOR[0] + (b - 26.0) / 64.0 * (FLOOR[1] - FLOOR[0]) - (y + 49.0)]); }
    let i = drawn_in(house, y);
    let row = TOP - (y - 6.05) / 7.0 * STOREY;
    let along = (b - 26.0) / 8.0 * COLUMN;
    let edge = (36.0..57.0).contains(&a) && b > 70.0;
    // (whoever lies further out is lower on the glass: so the way there and the way back are two lines)
    if a - i < 34.0 && !edge { return (Sheet::Left, [INNER[0] + along, row + (a - i - 18.0) * 1.35]); }
    if p.x - i < 34.0 && !edge { return (Sheet::Right, [INNER[1] - along, row + (p.x - i - 18.0) * 1.35]); }
    (Sheet::Nave, [HUB[0] + (p.x - 46.0) * 7.2, 322.0 + (16.0 - y.min(16.0)) / 65.0 * 204.0 + (b - 54.0) * 0.35])
}
/// The box of a storey and a column on the glass: its corner, and how wide and high it is.
pub fn hole_on_the_glass(wall: usize, storey: usize, column: usize) -> [f32; 4] {
    let x = if wall == 0 { INNER[0] + column as f32 * COLUMN } else { INNER[1] - (column + 1) as f32 * COLUMN };
    [x + 2.0, TOP + storey as f32 * STOREY + 3.0, COLUMN - 5.0, 21.0]
}

/// A station, as it is drawn there.
#[derive(Clone, Debug, PartialEq)]
pub struct Box_ {
    pub id: &'static str,
    pub name: &'static str,
    /// "C21 right", or on which storey
    pub address: String,
    pub floor: i8,
    /// its corner, and how wide and high it is
    pub at: [f32; 4],
    /// 0 .. 111 in the walls (`control::hole`), and nothing for what stands anywhere else
    pub hole: Option<u8>,
    /// is there a machine, or only a place
    pub works: bool,
    pub circuit: u8,
    /// which row or road it stands in (`control::GANGS`)
    pub gang: Option<u8>,
}
/// A way, as it is drawn there: where it goes over from one part of the drawing into another it is in pieces.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub id: String,
    pub kind: String,
    /// which ring it belongs to (`Gears::rings`)
    pub ring: Option<u8>,
    pub bits: Vec<Vec<[f32; 2]>>,
}
/// All that never moves.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    pub boxes: Vec<Box_>,
    pub lines: Vec<Line>,
    /// what is written beside the storeys, and how high up
    pub storeys: Vec<(i8, &'static str, f32)>,
}
/// One of the two great houses, once for all.
pub fn drawing(house: u8) -> &'static Drawing {
    static ALL: [OnceLock<Drawing>; 2] = [const { OnceLock::new() }; 2];
    ALL[(house & 1) as usize].get_or_init(|| {
        let n = 2 | house & 1;
        let g = plan::graph(n, &|_| None);
        let h = layout(n);
        let boxes = h.machines.iter().enumerate().map(|(s, m)| {
            let post = &g.posts[s];
            let hole = in_the_wall(m.id);
            let at = match hole {
                Some((w, r, c)) => hole_on_the_glass(w, r, c),
                None => { let p = spot(n, m.spot([0.0, 1.0, 0.0]), None).1; let [x, y] = apart(m.id, p); [x - 13.0, y - 7.0, 26.0, 14.0] }
            };
            Box_ {
                id: m.id, name: station::by_id(m.make).map_or(match m.id { "store" => "the Store", "lane" => "the back lane", "lorry" => "the lorry", "tank" => "the tank", "lock" => "the lock of the river", x => x }, |k| k.name), address: address(&g, m.id), floor: m.floor, at,
                hole: hole.map(|(w, r, c)| control::hole(w, r, c)), works: !m.make.is_empty(), circuit: post.circuit, gang: of_which_gang(&g, s as St),
            }
        }).collect();
        let q = g.gears.as_deref();
        let lines = h.ways.iter().enumerate().map(|(w, c)| {
            let wheel = q.and_then(|q| q.is_on_a_wheel(w as _));
            let long = c.track.long();
            let k = (long / 0.7).ceil().clamp(1.0, 600.0) as i32;
            let mut bits: Vec<Vec<[f32; 2]>> = vec![];
            let mut was: Option<(Sheet, [f32; 2])> = None;
            for i in 0..=k {
                let p = spot(n, c.track.at(long * i as f32 / k as f32).0, wheel);
                match was { Some(o) if o.0 == p.0 && (o.1[0] - p.1[0]).hypot(o.1[1] - p.1[1]) < 40.0 => if let Some(b) = bits.last_mut() { b.push(p.1); }, _ => bits.push(vec![p.1]) }
                was = Some(p);
            }
            bits.iter_mut().for_each(thinned);
            bits.retain(|b| b.len() > 1);
            Line { id: c.id.clone(), kind: format!("{:?}", c.kind).to_lowercase(), ring: q.and_then(|q| q.rings.iter().position(|r| r.ways.contains(&(w as _)))).map(|k| k as u8), bits }
        }).collect();
        Drawing { boxes, lines, storeys: FLOORS.iter().enumerate().map(|(r, f)| (*f, plan::floor_name(*f), TOP + r as f32 * STOREY + 13.0)).collect() }
    })
}
/// Four things hang one over the other in the middle of the hall, and on the glass they would lie on each other: they are drawn a little further apart than they are.
fn apart(id: &str, p: [f32; 2]) -> [f32; 2] {
    match id {
        "hat" => [HUB[0], 318.0], "points" => HUB, "regulator" => [HUB[0] - 58.0, 318.0], "tuner" => [HUB[0] + 58.0, 318.0],
        "ladle.b" => [p[0] + 34.0, p[1]], "ladle.a" => [p[0] - 34.0, p[1]], "magnet" => [p[0], p[1] - 6.0],
        "matron.a" => [TUBE[0] - 18.0, p[1] + 8.0], "matron.b" => [TUBE[0] - 18.0, p[1] + 14.0], "tailor" => [18.0, p[1] + 8.0],
        "weigh.b" => [TUBE[0] - 18.0, 100.0], "lane" => [TUBE[0] - 18.0, 66.0], "lorry" => [18.0, 66.0], "lock" => [438.0, 546.0], "hopper.a" => [TUBE[0] - 18.0, 440.0], "hopper.b" => [TUBE[0] - 18.0, 466.0], "tank" => [630.0, 508.0],
        "press.w" => [630.0, 536.0], "press.e" => [70.0, 536.0],
        _ => p,
    }
}
/// What lies on a straight line between its neighbours is left out.
fn thinned(v: &mut Vec<[f32; 2]>) {
    let mut out: Vec<[f32; 2]> = Vec::with_capacity(v.len());
    for p in v.iter() {
        while out.len() > 1 {
            let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
            let (d, e) = ([b[0] - a[0], b[1] - a[1]], [p[0] - b[0], p[1] - b[1]]);
            if (d[0] * e[1] - d[1] * e[0]).abs() < 0.12 * (d[0].hypot(d[1]) + e[0].hypot(e[1])).max(1.0) && d[0] * e[0] + d[1] * e[1] >= 0.0 { out.pop(); } else { break; }
        }
        out.push(*p);
    }
    *v = out;
}
/// Which row or road a station stands in, as the desk counts them.
pub fn of_which_gang(g: &Graph, s: St) -> Option<u8> {
    let q = g.gears.as_deref()?;
    let k = q.stands_in(s)?;
    control::GANGS.iter().position(|n| q.gang(n) == Some(k)).map(|k| k as u8)
}

/// Somebody, or something, on the glass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub tok: Tok,
    pub at: [f32; 2],
    pub sort: Sort,
    pub lot: u32,
}
/// How a station stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub lamp: Lamp,
    /// who is in it, under which docket, and whether they are awake
    pub within: Tok,
    pub on: bool,
    /// what is being done, by its place among the options, and how many seconds longer
    pub option: Option<u8>,
    pub left: f32,
    /// how many are on the way to it, or are kept there
    pub waits: u16,
    pub kept: u16,
}
/// How a row stands, or a road.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Goes {
    pub held: bool,
    /// it goes by, just now; in so many seconds it goes the next time
    pub moves: bool,
    pub next: f32,
    /// it is late, and why: whose hand (4), which station (1), which way (2 is full, 3 is not free)
    pub late: f32,
    pub why: u8,
    pub what: u16,
}
/// All that moves.
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    pub points: Vec<Point>,
    pub stands: Vec<Stands>,
    pub goes: Vec<Goes>,
    /// the two wheels: is it held, and who hangs on which of its hooks (nought: nobody)
    pub wheels: Vec<(bool, Vec<Tok>)>,
    /// the rings, by their names, and whether each stands
    pub rings: Vec<(&'static str, bool)>,
    /// ways that somebody holds
    pub held: Vec<u16>,
    pub brake: bool,
    pub dark: bool,
    pub power: u8,
    pub still: Vec<i8>,
    /// how long a beat is, thousandths of a second, where the wheel stands, and how far into the beat it is
    pub beat: u32,
    pub wheel: f32,
    pub into: f32,
    /// kilograms that are due in this shift, and that are done; the Pointsman's two dials
    pub due: [f32; 2],
    pub dial: u8,
    pub anew: u8,
    /// whoever hangs over the desk, and whoever sits in it and types
    pub him: Id,
    pub her: Id,
    /// how many lines she has typed since the house was built, and the last of them; what she has read out last
    pub typed: u32,
    pub lines: Vec<Typed>,
    pub read: Vec<String>,
    pub done: Vec<(super::control::Does, u32)>,
}

impl Society {
    /// The glass, as it is now: from where `seen` lines have been read already. None: there is no such desk in that house.
    pub fn on_the_glass(&self, l: Place, seen: u32) -> Option<Board> {
        let m = self.works.mills.at(l)?;
        let g = self.works.mills.plans.get(&l)?;
        let desk = g.find("control")?;
        let q = g.gears.as_deref()?;
        let f = &m.works.flow;
        let n = f.posts.len();
        let (mut waits, mut kept) = (vec![0u16; n], vec![0u16; n]);
        let mut points = Vec::with_capacity(f.toks.len());
        for t in &f.toks {
            let d = &t.c.docket;
            match t.at {
                Where::On(w) if d.what != What::Frame => if let Some(s) = t.to.or(match g.ways[w as usize].to { End::At(s) => Some(s), _ => None }) { waits[s as usize] += 1; },
                Where::Kept(s, _) => { kept[s as usize] += 1; continue; }
                _ => {}
            }
            let Some((p, _)) = self.is_where(m, g, t) else { continue };
            let wheel = if let Where::On(w) = t.at { q.is_on_a_wheel(w) } else { None };
            let sort = match d.what { What::Frame | What::Table => Sort::Empty, What::Cube => Sort::Cube, What::Load | What::Ware => Sort::Metal, _ if !d.some => Sort::Part, _ if d.on => Sort::Awake, _ => Sort::Off };
            points.push(Point { tok: t.id, at: spot(m.house, p, wheel).1, sort, lot: d.lot });
        }
        let stands = g.posts.iter().zip(&f.posts).enumerate().map(|(s, (p, k))| {
            let dark = p.circuit != circuit::CHUTES && f.power >> p.circuit & 1 == 0;
            let lamp = if k.stuck { Lamp::Stuck } else if dark { Lamp::Dark } else if k.halt || f.still.contains(&p.floor) { Lamp::Held } else if k.run.is_some() { Lamp::Works } else { Lamp::Idle };
            let within = k.run.as_ref().and_then(|r| r.toks.iter().copied().find(|t| *t != 0)).unwrap_or(0);
            let task = m.task(s as St).filter(|_| k.run.is_some());
            Stands {
                lamp, within, on: m.works.docket(within).is_some_and(|d| d.some && d.on), option: task.map(|t| t.job.option as u8), left: k.run.as_ref().map_or(0.0, |r| r.long.saturating_sub(r.t) as f32 / 1000.0), waits: waits[s], kept: kept[s],
            }
        }).collect();
        // ---- (a row that is due and has not set out waits for something, and says for what)
        let (beats, ago) = f.pulse.last(f.now);
        let secs = f.pulse.beat() as f32 / 1000.0;
        let goes = control::GANGS.iter().map(|id| {
            let Some((k, a)) = q.gang(id).and_then(|k| Some((k, f.gangs.get(k)?))) else { return Goes::default() };
            let due = (a.next as f64 - beats as f64) as f32 * secs - ago as f32 / 1000.0;
            let waits = !a.moving && (due < -secs || a.halt || f.brake);
            let (why, what) = match f.waits_for(g, q, k, f.now).next().filter(|_| waits) { None => (0, 0), Some(Waits::Box(s)) => (1, s), Some(Waits::Way(w)) => (2, w), Some(Waits::Room(w)) => (3, w), Some(Waits::Hand) => (4, 0) };
            Goes { held: a.halt, moves: a.moving, next: due.max(0.0), late: if waits { (-due).max(0.0) } else { 0.0 }, why, what }
        }).collect();
        let who = |place: u8| m.built.iter().find(|b| b.0 == desk && b.1 == place).map_or(0, |b| b.2);
        let p = m.desk.as_deref();
        let new = p.map_or(0, |p| (p.typed.saturating_sub(seen) as usize).min(p.lines.len()));
        let b = m.works.board.as_deref().cloned().unwrap_or_default();
        Some(Board {
            points, stands, goes,
            wheels: ["great", "small"].iter().filter_map(|n| q.wheel(n)).filter_map(|k| f.wheels.get(k)).map(|w| (w.halt, w.hook.clone())).collect(),
            rings: q.rings.iter().map(|r| (r.id, r.ways.iter().all(|w| f.lanes[*w as usize].halt))).collect(),
            held: f.lanes.iter().enumerate().filter(|(_, l)| l.halt).map(|(w, _)| w as u16).collect(),
            brake: f.brake, dark: p.is_some_and(|p| p.dark), power: f.power, still: f.still.clone(),
            beat: f.pulse.beat(), wheel: wheel_at(f.pulse.beat()), into: (ago as f32 / f.pulse.beat().max(1) as f32).clamp(0.0, 1.0),
            due: [m.quota() as f32 / 1000.0, m.shift.1 as f32 / 1000.0], dial: b.dial, anew: b.anew, him: who(0), her: who(1),
            typed: p.map_or(0, |p| p.typed), lines: p.map_or(vec![], |p| p.lines[p.lines.len() - new..].to_vec()), read: p.map_or(vec![], |p| p.read.clone()), done: p.map_or(vec![], |p| p.count.clone()),
        })
    }
}
impl Society {
    /// Everybody in the house who is somebody: their docket, their lot, their name, whether they are awake, and in two words where they are. Whoever is awake stands first, and then it goes by their lot.
    pub fn everybody_there(&self, l: Place) -> Vec<(Tok, u32, String, bool, &'static str)> {
        let (Some(m), Some(g)) = (self.works.mills.at(l), self.works.mills.plans.get(&l)) else { return vec![] };
        let q = g.gears.as_deref();
        let mut v: Vec<_> = m.works.flow.toks.iter().filter_map(|t| {
            let who = t.c.who()?;
            let where_ = match t.at {
                Where::In(s) => station::by_id(g.posts[s as usize].make).map_or("in something", |k| k.name),
                Where::Kept(..) => "is kept",
                Where::Floor => "lies there",
                Where::On(w) => match (q.and_then(|q| q.is_on_a_wheel(w)), t.to) {
                    (Some(_), Some(_)) => "has been called", (Some(_), None) => "on the wheels",
                    _ if q.is_some_and(|q| q.goes_with(w).is_some()) => "in the wall",
                    _ => plan::floor_name(g.ways[w as usize].floor),
                },
            };
            Some((t.id, t.c.docket.lot, self.p(who).given.clone(), self.p(who).wakeful(), where_))
        }).collect();
        v.sort_by(|a, b| b.3.cmp(&a.3).then(a.1.cmp(&b.1)));
        v
    }
}
impl Stage {
    /// Somebody on the glass, by the docket: who they are, what they are saying now, and where the eye would have to stand to look them in the face.
    pub fn who_is_that_point(&self, l: Place, tok: Tok) -> Option<Shown> {
        let m = self.soc.works.mills.at(l)?;
        let g = self.soc.works.mills.plans.get(&l)?;
        let t = m.works.flow.get(tok)?;
        let c = self.soc.as_on_a_desk(m, t, 0.0);
        let q = g.gears.as_deref();
        let at = match t.at {
            Where::In(s) => (g.posts[s as usize].id, format!("in {}", station::by_id(g.posts[s as usize].make).map_or(g.posts[s as usize].id, |k| k.name))),
            Where::Kept(s, _) => (g.posts[s as usize].id, format!("kept at {}", station::by_id(g.posts[s as usize].make).map_or(g.posts[s as usize].id, |k| k.name))),
            Where::On(w) => ("", match q.and_then(|q| q.is_on_a_wheel(w)) { Some(k) => format!("on {}", super::control::ring_name(q.map_or("", |q| q.wheels[k].id))), None => match q.and_then(|q| q.goes_with(w)) { Some(_) => "in the wall, between two boxes".into(), None => {
                match &t.to { Some(s) => format!("on the way to {}", station::by_id(g.posts[*s as usize].make).map_or(g.posts[*s as usize].id, |k| k.name)), None => format!("under way, {}", plan::floor_name(g.ways[w as usize].floor)) }
            } } }),
            Where::Floor => ("", "lying where they were put down".into()),
        };
        let (whole, name) = (matches!(t.c.it, It::Soul(_) | It::Pair(..)) || matches!(&t.c.it, It::Work(w) if w.who != 0), c.name.clone());
        let place = self.soc.is_where(m, g, t).zip(self.soc.the_house_there(l)).map(|((p, _), r)| r.transform_point3(p));
        Some(Shown { caller: c, somebody: whole, name, at: at.0, words: at.1, place, called: t.to.map_or("", |s| g.posts[s as usize].id) })
    }
}
/// Somebody whom one has picked out on the glass.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub caller: super::own_hands::Caller,
    pub somebody: bool,
    pub name: String,
    /// at which station, if at one; and where, in words
    pub at: &'static str,
    pub words: String,
    /// where that is in the world
    pub place: Option<Vec3>,
    /// the station that they have been called to
    pub called: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::bay::tests::visit;

    /// Every station of either house has a box on the glass, no box lies on another, and all of them lie on it; and whatever stands in a wall lies on that wall, in its storey and its column.
    #[test]
    fn every_station_has_a_box_of_its_own() {
        for house in [plan::MERIDIAN, plan::KUROGANE] {
            let d = drawing(house);
            assert!(d.boxes.len() > 120);
            for (i, a) in d.boxes.iter().enumerate() {
                assert!(a.at[0] >= 0.0 && a.at[1] >= 0.0 && a.at[0] + a.at[2] <= TUBE[0] && a.at[1] + a.at[3] <= TUBE[1], "{} hangs over the edge: {:?}", a.id, a.at);
                for b in d.boxes[..i].iter().filter(|b| b.works && a.works) {
                    let over = |k: usize| (a.at[k] + a.at[k + 2]).min(b.at[k] + b.at[k + 2]) - a.at[k].max(b.at[k]);
                    assert!(over(0) < 2.0 || over(1) < 2.0, "house {house}: {} lies on {}", a.id, b.id);
                }
            }
        }
    }
    /// Wherever somebody is in the house they lie on the glass; and whoever is in a box of a wall lies in the box that is drawn for it.
    #[test]
    fn everybody_lies_on_it_where_they_are() {
        for house in [plan::MERIDIAN, plan::KUROGANE] {
            let h = layout(house);
            for (w, c) in h.ways.iter().enumerate() {
                let long = c.track.long();
                for i in 0..=12 {
                    let (s, p) = spot(house, c.track.at(long * i as f32 / 12.0).0, None);
                    assert!((-12.0..=TUBE[0] + 12.0).contains(&p[0]) && (-14.0..=TUBE[1] + 14.0).contains(&p[1]), "house {house}, way {w} ({}) goes off the glass at {p:?} ({s:?})", c.id);
                }
            }
            for m in &h.machines {
                let Some((w, r, c)) = in_the_wall(m.id) else { continue };
                let (s, p) = spot(house, m.spot([0.0, 1.4, 0.0]), None);
                let b = hole_on_the_glass(w, r, c);
                assert_eq!(s, if w == 0 { Sheet::Left } else { Sheet::Right }, "{}", m.id);
                // (some are wider than one box)
                assert!(p[0] > b[0] - 34.0 && p[0] < b[0] + b[2] + 34.0 && p[1] > b[1] - 6.0 && p[1] < b[1] + 50.0, "house {house}: {} is at {p:?}, and its box at {b:?}", m.id);
            }
        }
    }
    /// What the page is told is what is so: whoever is in a station is in it there, as many hang on the wheels as hang on them, and only what has been typed since is handed on.
    #[test]
    fn what_is_on_the_glass_is_so() {
        let (mut st, _, l) = visit();
        st.soc.works.mills.watched = Some(l);
        st.soc.is_a_great_one(l, plan::MERIDIAN);
        for _ in 0..90 { st.soc.clock.t += st.soc.pace as f64; st.soc.runs_on(l, st.soc.clock.t); }
        let b = st.soc.on_the_glass(l, 0).expect("a great house has such a desk");
        let m = st.soc.works.mills.at(l).expect("a works");
        let g = &st.soc.works.mills.plans[&l];
        assert_eq!(b.stands.len(), g.posts.len());
        for (s, q) in b.stands.iter().enumerate() {
            let run = m.works.flow.posts[s].run.as_ref();
            assert_eq!(q.lamp == Lamp::Works, run.is_some() && !m.works.flow.posts[s].halt && !m.works.flow.posts[s].stuck, "{}", g.posts[s].id);
            if q.within != 0 { assert!(run.is_some_and(|r| r.toks.contains(&q.within))); }
        }
        let kept = m.works.flow.toks.iter().filter(|t| matches!(t.at, Where::Kept(..) | Where::Floor)).count();
        assert_eq!(b.points.len() + kept, m.works.flow.toks.len(), "somebody is missing");
        assert_eq!(b.wheels.iter().map(|w| w.1.iter().filter(|t| **t != 0).count()).sum::<usize>(), m.works.flow.wheels.iter().map(|w| w.hook.iter().filter(|t| **t != 0).count()).sum::<usize>());
        assert_eq!(st.soc.on_the_glass(l, b.typed).expect("again").lines.len(), 0);
        // ---- and everybody on it can be asked after
        let all = st.soc.everybody_there(l);
        assert!(all.len() > 20 && all.windows(2).all(|w| w[0].3 >= w[1].3), "whoever is awake stands first");
        for q in all.iter().take(12) { let w = st.who_is_that_point(l, q.0).expect("they are there"); assert!(w.somebody && !w.words.is_empty() && w.place.is_some(), "{w:?}"); }
        // (a works of a town has none)
        assert!(crate::civ::own::great::numbers::place(2, "control").is_some());
    }
}
