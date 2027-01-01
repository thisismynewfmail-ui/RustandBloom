//! What has to hold for a great house, in both of them: everything is open that goes by there, everything stands on something, and one gets everywhere on foot.

use super::numbers::WIDE;
use super::walk::route;
use super::{GREAT_WORKS, GREAT_YARD};
use crate::civ::canvas::{Canvas, KEEP};
use crate::civ::own::mill::{course::solid, layout};
use crate::civ::plan::{build, Order};
use crate::civ::style::{KURO, METRO};
use crate::world::block::*;
use crate::world::props::{p as thing, DEFS};
use bloom_mill::flow::{Car, Kind as Way, Stretch};
use bloom_mill::{lay::girth, plan, station};
use glam::Vec3;
use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// One of them as it stands there, and what is where in it (a block and what it is; round the drawing there is ground).
struct Stands { n: u8, c: Canvas }
impl Stands {
    fn both() -> [Stands; 2] {
        [(2, GREAT_WORKS, METRO), (3, GREAT_YARD, KURO)].map(|(n, arch, culture)| Stands { n, c: build(&Order { arch, culture, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 }).c })
    }
    fn get(&self, x: i32, y: i32, z: i32) -> State {
        let s = if self.c.inside(x, y, z) { self.c.get(x, y, z) } else { KEEP };
        if s != KEEP { s } else if y <= 0 { STONE } else { AIR }
    }
}
/// As one says where something is: metres from the left wall, from the street, over the pavement.
fn said(p: Vec3) -> String {
    format!("{:.1} from the left, {:.1} from the street, {:.1} high", WIDE - p.x, p.z, p.y)
}
type Bar = (Vec3, Vec3);
fn meet(a: &Bar, b: &Bar) -> bool {
    a.0.cmplt(b.1).all() && b.0.cmplt(a.1).all()
}
/// Everything that is wrong, at once: one learns more from the list than from the first of it.
fn held(what: &str, bad: Vec<String>) {
    assert!(bad.is_empty(), "{what}: {} things are wrong\n  {}", bad.len(), bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n  "));
}

/// Nobody who hangs from a rail or stands on a plate goes through a wall, and nothing on a belt either.
#[test]
fn everything_is_open_that_goes_by() {
    for h in Stands::both() {
        let mut bad = vec![];
        for w in &layout(h.n).ways {
            let (g, long) = (girth(w.kind), w.track.long());
            let m = (long / 0.3).ceil().max(1.0) as i32;
            let hit = (0..=m).find_map(|i| {
                let p = w.track.at(long * i as f32 / m as f32).0;
                let (a, b) = ((p - Vec3::new(g.side, g.down, g.side) * 0.8).floor().as_ivec3(), (p + Vec3::new(g.side, g.up, g.side) * 0.8).floor().as_ivec3());
                (a.y..=b.y).flat_map(|y| (a.z..=b.z).flat_map(move |z| (a.x..=b.x).map(move |x| (x, y, z)))).find(|c| full_opaque(h.get(c.0, c.1, c.2))).map(|c| (p, block(h.get(c.0, c.1, c.2)).name))
            });
            if let Some((p, what)) = hit { bad.push(format!("{} goes into {what}, {}", w.id, said(p))); }
        }
        held(&format!("house {}", h.n), bad);
    }
}
/// There is a floor under everything, and nothing stands in a wall. (Some hang; the cabin, the magnet and the ladles are what they are fastened to.)
#[test]
fn every_machine_stands_on_a_floor_and_in_no_wall() {
    const HANG: [&str; 8] = ["hat", "regulator", "tailor", "matron", "tuner", "control", "magnet", "ladle"];
    for h in Stands::both() {
        let mut bad = vec![];
        for m in layout(h.n).machines.iter().filter(|m| !m.make.is_empty() && !HANG.contains(&m.make)) {
            let Some(k) = station::by_id(m.make) else { bad.push(format!("nobody knows a {}", m.make)); continue };
            let [w, d, up] = k.room;
            let (mut full, mut hollow) = (FxHashMap::<&str, u32>::default(), 0);
            for i in 0..=(w * 2.0) as i32 { for j in 0..=(d * 2.0) as i32 { for q in 0..=(up * 1.88) as i32 {
                let e = m.at.transform_point3(Vec3::new((i as f32 * 0.5 - w * 0.5) * 0.92, q as f32 * 0.5 + 0.1, (j as f32 * 0.5 - d * 0.5) * 0.92)).floor().as_ivec3();
                let s = h.get(e.x, e.y, e.z);
                if full_opaque(s) { *full.entry(block(s).name).or_default() += 1; }
                if q == 0 && h.get(e.x, e.y - 1, e.z) == AIR { hollow += 1; }
            } } }
            if !full.is_empty() || hollow > 3 { bad.push(format!("{}, {}: in it {full:?}, nothing under it in {hollow} places", m.id, said(m.at.translation.into()))); }
        }
        held(&format!("house {}", h.n), bad);
    }
}
/// How much room something needs that goes along a way: half as wide, up, down.
fn needs(w: &Stretch) -> [f32; 3] {
    match (w.car, w.kind) {
        (Car::Frame, _) => [0.80, 0.55, 3.10],
        (Car::Table | Car::Both, _) => [0.90, 0.55, 3.10],
        (Car::Cup, _) => [0.38, 0.95, 0.30],
        (_, Way::Plate) => [0.48, 2.35, 0.10],
        (_, Way::Line) => [0.33, 0.30, 1.15],
        (_, Way::Lift) => [0.70, 1.30, 0.35],
        (_, Way::Wire) => [0.35, 0.35, 0.75],
        _ => [0.45, 0.65, 0.45],
    }
}
/// A desk, a rack, a bench stands on a floor, in no wall, in no other one, and nobody who goes by there has to look out for it.
#[test]
fn whatever_stands_about_is_in_nobodys_way() {
    for h in Stands::both() {
        let l = layout(h.n);
        let rides: Vec<(&str, Bar)> = l.ways.iter().zip(&plan::graph(h.n, &|_| None).ways).flat_map(|(w, q)| {
            let ([side, up, down], long) = (needs(q).map(|v| v * 0.9), w.track.long());
            let m = (long / 0.3).ceil().max(1.0) as i32;
            (0..=m).map(move |i| { let p = w.track.at(long * i as f32 / m as f32).0; (w.id.as_str(), (p - Vec3::new(side, down, side), p + Vec3::new(side, up, side))) })
        }).collect();
        let rooms: Vec<(&str, Bar)> = l.machines.iter().filter_map(|m| { let [w, d, up] = station::by_id(m.make)?.room; let (a, b) = (m.spot([-w * 0.46, 0.05, -d * 0.46]), m.spot([w * 0.46, up * 0.95, d * 0.46])); Some((m.id, (a.min(b), a.max(b)))) }).collect();
        let mut all: Vec<(u16, Bar)> = h.c.props.iter().map(|q| {
            let ([w, up, d], p) = (DEFS[q.kind as usize].size.map(|v| v / 32.0), Vec3::from(q.pos));
            let (w, d) = if ((q.yaw / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(2) == 1 { (d, w) } else { (w, d) };
            (q.kind, (p - Vec3::new(w * 0.5 - 0.03, -0.03, d * 0.5 - 0.03), p + Vec3::new(w * 0.5 - 0.03, up - 0.03, d * 0.5 - 0.03)))
        }).collect();
        // (and what is a block of its own: counters, benches, tills)
        for z in 0..92 { for y in 1..12 { for x in 0..92 { if fast()[id(h.get(x, y, z)) as usize].kind == Kind::Model { let p = Vec3::new(x as f32, y as f32, z as f32); all.push((u16::MAX, (p + 0.03, p + 0.97))); } } } }
        let mut bad = vec![];
        for (i, (kind, b)) in all.iter().enumerate() {
            let name = if *kind == u16::MAX { "a counter" } else { DEFS[*kind as usize].name };
            let mid = (b.0 + b.1) * 0.5;
            let mut says = |why: String| bad.push(format!("{name}, {}: {why}", said(mid)));
            let (lo, hi) = (b.0.floor().as_ivec3(), b.1.floor().as_ivec3());
            if *kind != u16::MAX && (lo.y..=hi.y).any(|y| (lo.z..=hi.z).any(|z| (lo.x..=hi.x).any(|x| full_opaque(h.get(x, y, z))))) { says("in a wall".into()); }
            // (what hangs on a wall hangs there, and a rack may stand on another)
            let hangs = matches!(*kind, thing::PRICE_LIST | thing::CLOCK | thing::FACE_BOARD | thing::HAND_BOARD) || all[..i].iter().any(|o| (o.1 .1.y - b.0.y).abs() < 0.1 && meet(&(o.1 .0, o.1 .1 + Vec3::Y * 0.2), b));
            if !hangs && stand_height(h.get(mid.x.floor() as i32, (b.0.y - 0.1).floor() as i32, mid.z.floor() as i32)).is_none() { says("there is nothing under it".into()); }
            let mut by: Vec<&str> = rides.iter().filter(|r| meet(&r.1, b)).map(|r| r.0).collect();
            by.dedup();
            if *kind != thing::WORKS_DESK { by.extend(rooms.iter().filter(|r| meet(&r.1, b)).map(|r| r.0)); }
            if !by.is_empty() { says(format!("in the way of {}", by.join(", "))); }
            if all[..i].iter().any(|o| meet(&o.1, b)) { says("in something else".into()); }
        }
        held(&format!("house {}, {} pieces", h.n, all.len()), bad);
    }
}

/// Where one can stand in it, on foot: a cell, and how high one's feet are in it, in halves of a metre.
type Place = (i32, i32, i32);
struct Feet<'a> { h: &'a Stands, shut: FxHashSet<Place> }
impl Feet<'_> {
    /// (what is solid of the machines is in one's way as well, from the knee to the brow)
    fn of(h: &Stands) -> Feet<'_> {
        let mut shut = FxHashSet::default();
        for b in solid(h.n) {
            let (lo, hi) = (Vec3::new(b[0] - 0.14, b[1], b[2] - 0.14), Vec3::new(b[3] + 0.14, b[4], b[5] + 0.14));
            for z in lo.z.floor() as i32..=hi.z.floor() as i32 { for x in lo.x.floor() as i32..=hi.x.floor() as i32 {
                let (u, v) = (x as f32 + 0.5, z as f32 + 0.5);
                if u < lo.x || u > hi.x || v < lo.z || v > hi.z { continue; }
                for q in ((lo.y - 1.6) * 2.0).ceil() as i32..=((hi.y - 0.45) * 2.0).floor() as i32 { shut.insert((x, q, z)); }
            } }
        }
        Feet { h, shut }
    }
    fn stands(&self, (x, q, z): Place) -> bool {
        let y = q.div_euclid(2);
        let half = q.rem_euclid(2) == 1;
        let on = stand_height(self.h.get(x, if half { y } else { y - 1 }, z));
        let foot = on.is_some_and(|v| ((if half { y } else { y - 1 }) as f32 + v - q as f32 * 0.5).abs() < 0.26);
        foot && !self.shut.contains(&(x, q, z)) && (half as i32..2 + half as i32).all(|i| passable(self.h.get(x, y + i, z)))
    }
    /// Whoever sets out from there and looks for a way as people do (`life/space.rs`), the nearest to it first: how many places they have tried when they are there. Without an aim: everywhere one can get to.
    fn walks(&self, from: Vec3, to: Option<(Vec3, f32)>, seen: &mut FxHashMap<Place, u32>) -> Option<usize> {
        let p = |c: Place| Vec3::new(c.0 as f32 + 0.5, c.1 as f32 * 0.5, c.2 as f32 + 0.5);
        let near = (-2..=2).flat_map(|a| (-2..=2).flat_map(move |b| (-1..=1).map(move |q| (a, q, b)))).map(|(a, q, b)| (from.x.floor() as i32 + a, (from.y * 2.0).round() as i32 + q, from.z.floor() as i32 + b));
        let start = near.filter(|c| self.stands(*c)).min_by(|a, b| p(*a).distance(from).total_cmp(&p(*b).distance(from)))?;
        let left = |c: Place| to.map_or(0.0, |(t, _)| { let d = (p(c) - t).abs(); d.x.max(d.z) + 0.41 * d.x.min(d.z) + d.y * 1.2 });
        seen.clear();
        seen.insert(start, 0);
        let mut todo = BinaryHeap::from([Reverse((0u32, start))]);
        let mut tried = 0;
        while let Some(Reverse((_, c))) = todo.pop() {
            let far = seen[&c];
            tried += 1;
            if to.is_some_and(|(t, by)| (p(c).x - t.x).hypot(p(c).z - t.z) < by && (p(c).y - t.y).abs() < 1.1) { return Some(tried); }
            let (x, q, z) = c;
            let mut go = |at: Place| if !seen.contains_key(&at) { seen.insert(at, far + 1); todo.push(Reverse((((far + 1) as f32 * 64.0 + left(at) * 64.0) as u32, at))); };
            let ladder = |x: i32, y: i32, z: i32| id(self.h.get(x, y, z)) == LADDER;
            let y = q.div_euclid(2);
            if ladder(x, y, z) || ladder(x, y - 1, z) {
                for up in [q + 2, q - 2] { let y = up.div_euclid(2); if ladder(x, y, z) || ladder(x, y - 1, z) { go((x, up, z)); } }
            }
            for (dx, dz) in DIR {
                let (a, b) = (x + dx, z + dz);
                if !(0..92).contains(&a) || !(-3..92).contains(&b) { continue; }
                let steps = (q - 2..=q + 2).filter(|v| {
                    let on = self.h.get(a, if v.rem_euclid(2) == 1 { v.div_euclid(2) } else { v.div_euclid(2) - 1 }, b);
                    let stair = (shape::STAIR..shape::STAIR + 4).contains(&(meta(on) & 31));
                    self.stands((a, *v, b)) && v - q <= if stair { 2 } else { 1 }
                });
                // (on to a ladder, and on to one that goes down from here)
                let climbs = (ladder(a, y, b) || ladder(a, y - 1, b)).then_some(q);
                for v in steps.chain(climbs) { go((a, v, b)); }
            }
        }
        None
    }
}
/// From the street to every desk at which somebody works, and to the bridges, the floor, the cabin and the terraces; and it is not far from any landing on the way to the next, for whoever goes there looks for a way only so far.
#[test]
fn one_gets_to_every_desk_on_foot_and_knows_the_way() {
    // (they hang, or ride on a rail: nobody has to get to those)
    const RIDE: [&str; 5] = ["hat", "regulator", "tuner", "matron.a", "matron.b"];
    for h in Stands::both() {
        let feet = Feet::of(&h);
        let mut seen = FxHashMap::default();
        let street = Vec3::new(46.0, 1.0, 4.0);
        let near = |to: Vec3, p: Vec3| (p.x - to.x).hypot(p.z - to.z) < 1.4 && (p.y - to.y).abs() < 1.1;
        // ---- everywhere one can get to
        feet.walks(street, None, &mut seen);
        let all: Vec<Vec3> = seen.keys().map(|c| Vec3::new(c.0 as f32 + 0.5, c.1 as f32 * 0.5, c.2 as f32 + 0.5)).collect();
        let mut bad = vec![];
        let desks: Vec<(&str, Vec3)> = layout(h.n).machines.iter().filter(|m| !m.make.is_empty() && !RIDE.contains(&m.id)).map(|m| (m.id, m.hand())).collect();
        let there = |a: f32, b: f32, y: f32| Vec3::new(WIDE - a, y, b);
        let mut to = desks;
        to.extend([("an alley on the left", there(12.0, 50.0, -20.0)), ("the floor", there(46.0, 40.0, -48.0)), ("the bridge at the cabin", there(46.0, 62.0, -27.0)), ("the bridge over that", there(46.0, 46.0, -13.0)), ("the Knife Edge", there(46.0, 72.0, -6.0)), ("under the square", there(40.0, 6.0, -6.0))]);
        to.retain(|(id, p)| { let ok = all.iter().any(|q| near(*p, *q)); if !ok { bad.push(format!("nobody gets to {id}, {}", said(*p))); } ok });
        // ---- and how one gets there
        let (mut most, mut last) = ((0, String::new()), street);
        for (id, p) in &to {
            // (from the street to the first of them, and from there to the next: so all floors and both sides come after one another)
            for from in [street, last] {
                let way = route(from, *p);
                let mut at = from;
                for (i, w) in way.iter().chain([p]).enumerate() {
                    match feet.walks(at, Some((*w, if i < way.len() { 1.0 } else { 1.4 })), &mut seen) {
                        Some(n) => if n > most.0 { most = (n, format!("from {} to {}, on the way to {id}", said(at), said(*w))); },
                        None => { bad.push(format!("on the way to {id} one does not get from {} to {}", said(at), said(*w))); break; }
                    }
                    at = *w;
                }
            }
            last = *p;
        }
        println!("house {}: {} places to stand on, {} to go to; at the most {} places are tried between two landings, {}", h.n, all.len(), to.len(), most.0, most.1);
        held(&format!("house {}", h.n), bad);
    }
}
/// Not a test: the plan of a floor, for whoever wants to see where one can stand on it (`FLOOR=-49`, seen from over it, the street at the top).
#[test]
#[ignore]
fn a_plan_of_a_floor() {
    let f: i32 = std::env::var("FLOOR").ok().and_then(|v| v.parse().ok()).unwrap_or(-49);
    for h in Stands::both() {
        let feet = Feet::of(&h);
        let mut seen = FxHashMap::default();
        feet.walks(Vec3::new(46.0, 1.0, 4.0), None, &mut seen);
        println!("house {}, floor {f}: how one gets about there", h.n);
        for b in 0..92 {
            let line: String = (0..92).map(|a| { let (x, q) = (91 - a, (f + 1) * 2); let near = |v: i32| (q - 1..=q + 1).any(|k| seen.contains_key(&(v, k, b))); if near(x) { '.' } else if feet.shut.contains(&(x, q, b)) { 'm' } else if passable(h.get(x, f + 1, b)) { ' ' } else { '#' } }).collect();
            println!("{b:3} {line}");
        }
    }
}
