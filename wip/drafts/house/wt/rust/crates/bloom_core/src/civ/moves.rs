//! A capital that was laid out before anybody had thought of a great works gets ground for one now, although it stands already and people live in every house of it. Nobody's house is touched for that, and nobody's garden: whoever looks
//! goes farther out than for anything else in town, on a larger sheet if they have to, and rather fills in some water than takes a street away from somebody. What stood on the old ground is no more: there is grass on it.
//!
//! This only says how the town looks afterwards. Who moves, and what becomes of whoever was in the old house, is `life/mill/capitals.rs`.

use super::growth;
use super::history::Settlement;
use super::own::great;
use super::town::*;
use crate::rng::{hash, Rng};
use crate::world::map::Map;

/// A sheet can be made larger so many times, by twenty-four metres on every side.
const SHEETS: usize = 5;
/// How far out one looks, in shares of the radius of the town: what is free nearest to it lies in the corners of the sheet.
const OUT: [f32; 14] = [0.52, 0.60, 0.68, 0.76, 0.84, 0.92, 1.0, 1.08, 1.16, 1.24, 1.32, 1.40, 1.46, 1.52];
/// How much of it may be water, in places three metres from one another, and how much higher one end of it may lie than the other, in halves of a metre: first ground as one would choose it, then ground that will do, and then any.
const WILL_DO: [(i32, i16); 3] = [(6, 26), (60, 44), (i32::MAX, 70)];

/// The town as it is when its scrap works, that is lot number `lot`, stands somewhere else and is a great one: the same number, so that whoever has to do with it still has. `barred`: ground that is somebody's although the town knows
/// nothing of it. None, if there is no ground for it anywhere, or if these people have no great works.
pub fn finds_ground(map: &Map, s: &Settlement, t: &Town, lot: usize, barred: &dyn Fn(i32, i32) -> bool) -> Option<Town> {
    let arch = great::of(t.culture)?;
    let old = t.lots.get(lot)?.clone();
    let mut sheets = vec![t.clone()];
    for (damp, steep) in WILL_DO {
        for k in 0..=SHEETS {
            if k == sheets.len() { let larger = growth::enlarge(map, s, &sheets[k - 1]); sheets.push(larger); }
            let mut p = Planner::again(map, s, &sheets[k], hash(t.seed, &[0x1A7E, 92, k as i64]));
            if !p.somewhere(arch, old.order.tier as f32, 72, &OUT, damp, steep, barred) { continue; }
            return Some(moved(&sheets[k], p, lot, &old));
        }
    }
    None
}
/// It has ground: the last lot of that plan is the new house. Now it takes the number of the old one, and the street round it is joined to the others.
fn moved(before: &Town, mut p: Planner, lot: usize, old: &Lot) -> Town {
    let mut lots: Vec<Lot> = p.t.lots.iter().cloned().collect();
    let new = lots.pop().expect("somewhere has put it there");
    let (at, (w, d)) = (new.stand, new.stand.span());
    lots[lot] = Lot { plot: old.plot, ..new };
    p.t.lots = lots.into();
    // ---- nothing grows and nothing stands about where it is to stand, or in the street round it
    let within = |x: f32, z: f32| x > at.x as f32 - 6.0 && z > at.z as f32 - 6.0 && x < (at.x + w) as f32 + 6.0 && z < (at.z + d) as f32 + 6.0;
    p.t.trees = p.t.trees.iter().copied().filter(|q| !within(q.0 as f32 + 0.5, q.1 as f32 + 0.5)).collect();
    p.t.kit = p.t.kit.iter().copied().filter(|q| !within(q.1, q.2)).collect();
    // ---- where the old one stood there is grass
    let (ow, od) = old.stand.span();
    for z in old.stand.z..old.stand.z + od { for x in old.stand.x..old.stand.x + ow { if let Some(i) = p.i(x, z) { if p.t.tile.at(i) == LOT { p.t.tile.set(i, GREEN); } } } }
    p.rejoin();
    p.baptise(&mut Rng::new(hash(before.seed, &[0xBA97, 92])));
    // (whatever of the streets was not there before gets its lamps)
    let fresh: Vec<Street> = p.lanes.iter().filter(|s| !before.streets.iter().any(|b| b.a == s.a && b.b == s.b)).copied().collect();
    p.furnish_lanes(&fresh);
    let built = growth::built(before, &p);
    p.feather(built);
    p.t.streets = std::mem::take(&mut p.lanes).into();
    p.t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::arch::Cat;
    use crate::civ::history::{History, Kind};
    use crate::civ::own::machina::unmakes;
    use crate::civ::town::plan_town;

    /// Every capital of the two peoples in three worlds has ground for one, and nobody loses a house over it, nor a bed: the works has gone from where it was, stands somewhere else under the same number, and one gets to it by a street.
    #[test]
    fn there_is_ground_for_a_great_works_in_every_capital_that_stands_already() {
        let mut n = 0;
        for seed in [5u64, 7, 21] {
            let map = Map::generate(seed);
            let h = History::write(&map);
            for s in h.living().filter(|s| s.kind == Kind::Capital && great::of(s.culture).is_some()) {
                // (as it was laid out before there were any)
                let s = &Settlement { great: false, ..s.clone() };
                let t = plan_town(&map, s, &[]);
                let lot = t.lots.iter().position(|l| l.plot == 0 && unmakes(l.order.arch)).unwrap_or_else(|| panic!("{} has a works", s.name));
                assert!(!great::is_great(t.lots[lot].order.arch));
                let q = finds_ground(&map, s, &t, lot, &|_, _| false).unwrap_or_else(|| panic!("{} (seed {seed}) has no ground for a great works", s.name));
                n += 1;
                let new = &q.lots[lot];
                assert!(great::is_great(new.order.arch) && new.stand.span() == (92, 92) && q.lots.len() == t.lots.len());
                for (i, (a, b)) in t.lots.iter().zip(q.lots.iter()).enumerate().filter(|(i, _)| *i != lot) {
                    assert!(a.stand.x == b.stand.x && a.stand.z == b.stand.z && a.stand.y == b.stand.y && a.order.arch == b.order.arch, "{}: lot {i} is not what it was", s.name);
                    let ((w, d), (u, v)) = (a.stand.span(), new.stand.span());
                    let apart = a.stand.x + w <= new.stand.x || new.stand.x + u <= a.stand.x || a.stand.z + d <= new.stand.z || new.stand.z + v <= a.stand.z;
                    assert!(apart, "{}: it stands on lot {i}, a {}", s.name, a.arch().name);
                }
                // ---- every street that led anywhere still does, and there is one at its door
                assert!(new.stand.y >= 61, "{}: its lowest floor is under the bottom of the world", s.name);
                let homes = |t: &Town| t.lots.iter().filter(|l| l.arch().cat == Cat::Home).count();
                assert_eq!(homes(&t), homes(&q));
                let near = (-5..=5).any(|a| (-5..=5).any(|b| matches!(q.tile_at(new.entry[0] + a, new.entry[2] + b), ROAD | WALK)));
                assert!(near, "there is no street before the great works of {}", s.name);
                assert!(joined(&q, new.entry), "{}: nobody gets from the great works to the square", s.name);
                let far = ((new.stand.x + 46 - s.x) as f32).hypot((new.stand.z + 46 - s.z) as f32);
                println!("{} (seed {seed}): {far:.0} m from the middle, on a sheet of {} metres, that was one of {}", s.name, q.n, t.n);
            }
        }
        assert!(n >= 4, "only {n} capitals");
    }
    /// And a capital that is laid out today has one from the first morning: in place of the works that every town has, on ground of its own, at a street, and no deeper than the world goes. It takes hardly anybody's home away.
    #[test]
    fn a_new_capital_has_one_from_the_first_morning() {
        for seed in [5u64, 7, 21] {
            let map = Map::generate(seed);
            let h = History::write(&map);
            for s in h.living().filter(|s| s.kind == Kind::Capital && great::of(s.culture).is_some()) {
                let [was, t] = [false, true].map(|great| plan_town(&map, &Settlement { great, ..s.clone() }, &[]));
                let v: Vec<usize> = (0..t.lots.len()).filter(|i| t.lots[*i].plot == 0 && unmakes(t.lots[*i].order.arch)).collect();
                assert!(v.len() == 1 && great::is_great(t.lots[v[0]].order.arch), "{} (seed {seed}): {:?}", s.name, v.iter().map(|i| t.lots[*i].arch().name).collect::<Vec<_>>());
                let new = &t.lots[v[0]];
                assert!(new.stand.span() == (92, 92) && new.stand.y >= 61, "{}: {:?}", s.name, new.stand);
                for (i, b) in t.lots.iter().enumerate().filter(|(i, _)| *i != v[0]) {
                    let ((w, d), (u, k)) = (b.stand.span(), new.stand.span());
                    let apart = b.stand.x + w <= new.stand.x || new.stand.x + u <= b.stand.x || b.stand.z + d <= new.stand.z || new.stand.z + k <= b.stand.z;
                    assert!(apart, "{}: it stands on lot {i}, a {}", s.name, b.arch().name);
                }
                let near = (-5..=5).any(|a| (-5..=5).any(|b| matches!(t.tile_at(new.entry[0] + a, new.entry[2] + b), ROAD | WALK)));
                assert!(near && joined(&t, new.entry), "{}: nobody gets from the great works to the square", s.name);
                let homes = |t: &Town| t.lots.iter().filter(|l| l.arch().cat == Cat::Home).count();
                println!("{} (seed {seed}): {} homes and {} houses in all; without it there were {} and {}", s.name, homes(&t), t.lots.len(), homes(&was), was.lots.len());
                assert!(homes(&t) * 10 >= homes(&was) * 9, "{}: {} homes, and there were {}", s.name, homes(&t), homes(&was));
            }
        }
    }
    /// Does one get from there to the middle of the town by its streets?
    fn joined(t: &Town, from: [i32; 3]) -> bool {
        let n = t.n;
        let mut seen = vec![false; (n * n) as usize];
        let mut todo = vec![];
        for (a, b) in (-6..=6).flat_map(|a| (-6..=6).map(move |b| (a, b))) { if let Some(i) = t.ix(from[0] + a, from[2] + b) { if matches!(t.tile.at(i), ROAD | WALK) && !seen[i] { seen[i] = true; todo.push(i); } } }
        let mid = t.x0 + n / 2;
        let mid = (mid, t.z0 + n / 2);
        while let Some(i) = todo.pop() {
            let (x, z) = (i as i32 % n, i as i32 / n);
            if (t.x0 + x - mid.0).abs() < 60 && (t.z0 + z - mid.1).abs() < 60 { return true; }
            for (dx, dz) in crate::world::block::DIR {
                let (a, b) = (x + dx, z + dz);
                if a < 0 || b < 0 || a >= n || b >= n { continue; }
                let j = (b * n + a) as usize;
                if !seen[j] && matches!(t.tile.at(j), ROAD | WALK | PLAZA_T) { seen[j] = true; todo.push(j); }
            }
        }
        false
    }
}
