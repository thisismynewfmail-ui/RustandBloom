//! Breaking ground where somebody might be looking.
//!
//! Out of sight the land is simply made again as it is now to be. But ground that is already lying there, with
//! trees on it and people about, has to be cleared and dug and filled by hand. So the land is drawn as it was,
//! the decision is put on the map, the land is drawn again, and whatever is different is the first part of the
//! work: a list of blocks to take away and to put down, which the crew go through like any other.

use super::build::{Idea, Place, Work};
use super::council::Choice;
use super::digging::{alone, floor, trunk};
use super::space;
use super::stage::Stage;
use crate::civ::canvas::{rotate, KEEP};
use crate::civ::growth::Draft;
use crate::world::block::*;
use crate::civ::land::Roads;
use crate::world::chunk::{Column, Sec, CS, HEIGHT, SECTIONS};
use crate::world::gen::{Generator, LATTICE};
use crate::world::map::MAP;
use crate::world::props::Prop;

/// A piece of ground being looked at, one column of it a step.
pub struct Look {
    choice: Choice,
    cols: Vec<(i32, i32)>,
    before: Vec<Column>,
    after: Vec<Column>,
    lot: Option<(Place, Idea)>,
}

/// How far from what is built the land is reshaped to meet it.
const MARGIN: i32 = 14;

fn bounds(d: &Draft) -> (i32, i32, i32, i32) {
    let (w, h) = d.stand.span();
    let (mut x0, mut z0, mut x1, mut z1) = (d.stand.x, d.stand.z, d.stand.x + w, d.stand.z + h);
    for s in &d.lanes {
        x0 = x0.min(s.a[0].min(s.b[0]) as i32 - 4);
        x1 = x1.max(s.a[0].max(s.b[0]) as i32 + 4);
        z0 = z0.min(s.a[1].min(s.b[1]) as i32 - 4);
        z1 = z1.max(s.a[1].max(s.b[1]) as i32 + 4);
    }
    (x0 - MARGIN, z0 - MARGIN, x1 + MARGIN, z1 + MARGIN)
}

impl Stage {
    /// One more step of looking at whatever has been decided on.
    pub(super) fn survey_ground(&mut self) {
        if let Some((l, wear, idea)) = self.soc.mending.pop_front() {
            self.put_right(l, idea, wear);
        }
        let Some(mut k) = self.looking.take() else {
            let Some(choice) = self.soc.chosen.pop_front() else { return };
            // (a bench is carried through the door: there is no ground to look at)
            if matches!(&choice, Choice::Better { idea, .. } if idea.work == Work::Fit) {
                if let Some((l, idea)) = self.soc.take_ground(&choice) {
                    self.soc.begin(l, idea, vec![], vec![]);
                }
                return;
            }
            let area = match &choice {
                Choice::Ground { draft, .. } => Some(bounds(draft)),
                Choice::Better { old, .. } => {
                    let s = self.soc.land.towns[old.0 as usize].lots[old.1 as usize].stand;
                    let (w, d) = s.span();
                    Some((s.x, s.z, s.x + w, s.z + d))
                }
                // a plot was made level when it was set aside
                Choice::Plot { .. } => None,
            };
            let cols: Vec<(i32, i32)> = area.map_or(vec![], |(x0, z0, x1, z1)| (z0 >> 5..=z1 >> 5).flat_map(|z| (x0 >> 5..=x1 >> 5).map(move |x| (x, z))).filter(|c| self.store.col(c.0, c.1).is_some()).collect());
            if cols.is_empty() {
                if let Some((l, idea)) = self.soc.take_ground(&choice) {
                    self.soc.begin(l, idea, vec![], vec![]);
                }
                return;
            }
            self.looking = Some(Box::new(Look { choice, cols, before: vec![], after: vec![], lot: None }));
            return;
        };
        let gen = || Generator { map: self.soc.land.map.clone(), over: Some(self.soc.land.clone()) };
        if k.before.len() < k.cols.len() {
            let c = k.cols[k.before.len()];
            k.before.push(gen().column(c.0, c.1));
        } else if k.lot.is_none() {
            k.lot = self.soc.take_ground(&k.choice);
            if k.lot.is_none() {
                return;
            }
        } else if k.after.len() < k.cols.len() {
            let c = k.cols[k.after.len()];
            k.after.push(gen().column(c.0, c.1));
        } else {
            let (l, idea) = k.lot.take().expect("set two steps ago");
            let s = self.soc.land.towns[l.0 as usize].lots[l.1 as usize].stand;
            let (w, d) = s.span();
            let own = |x: i32, z: i32| x >= s.x && z >= s.z && x < s.x + w && z < s.z + d;
            let mut dig: Vec<([i32; 3], State)> = vec![];
            let mut kit: Vec<Prop> = vec![];
            let mut out: Vec<(u32, i32, i32)> = vec![];
            for (a, b) in k.before.iter().zip(&k.after) {
                differences(a, b, |x, y, z, was, now| {
                    if self.soc.is_yours(x, z) {
                        return;
                    }
                    // the neighbours' vegetables are the neighbours'
                    if !own(x, z) && self.store.get(x, y, z).is_some_and(|h| h != was) {
                        return;
                    }
                    dig.push(([x, y, z], now));
                });
                let had = |v: &[Prop], q: &Prop| v.iter().any(|p| p.id == q.id);
                kit.extend(b.props.iter().filter(|q| !had(&a.props, q)).cloned());
                out.extend(a.props.iter().filter(|q| !had(&b.props, q)).map(|q| (q.id, a.cx, a.cz)));
            }
            // what stands there now is carried out before anything is pulled down
            for (id, cx, cz) in out {
                self.lift_prop(id, cx, cz);
            }
            // from the top down with what goes, and from the bottom up with what comes
            dig.sort_by_key(|(at, v)| if *v == AIR || passable(*v) && !solid_ish(*v) { (0, -at[1], at[0], at[2]) } else { (1, at[1], at[0], at[2]) });
            self.soc.begin(l, idea, dig, kit);
            return;
        }
        self.looking = Some(k);
    }

    /// Something that stands is put right: worn blocks are changed for sound ones, by hand wherever anybody could
    /// see. Or it is let go, which takes no hands at all, and nobody ever sees it happen.
    pub fn put_right(&mut self, l: Place, idea: Idea, wear: u8) {
        if !self.soc.land.stands(l) {
            return;
        }
        let old = self.soc.land.raise(l.0, l.1);
        let was = self.soc.land.care.read().get(&l).copied().unwrap_or(old.plan.order.wear);
        let (w, d) = old.stand.span();
        let seen = (old.stand.z >> 5..=(old.stand.z + d) >> 5).any(|z| (old.stand.x >> 5..=(old.stand.x + w) >> 5).any(|x| self.store.col(x, z).is_some()));
        if wear > was && seen {
            return;
        }
        self.soc.land.care.write().insert(l, wear);
        self.soc.land.redraw(l);
        if !seen {
            return;
        }
        let new = self.soc.land.raise(l.0, l.1);
        let mut v = vec![];
        for y in -new.plan.c.below..new.plan.c.h {
            for z in 0..new.plan.c.d {
                for x in 0..new.plan.c.w {
                    let (a, b) = (old.plan.c.get(x, y, z), new.plan.c.get(x, y, z));
                    let (wx, wz) = new.stand.cell(x, z);
                    // (what somebody has changed since is how somebody wanted it)
                    if a != b && b != KEEP && a != KEEP && self.store.get(wx, y + new.stand.y, wz) == Some(rotate(a, new.stand.rot)) {
                        v.push(([wx, y + new.stand.y, wz], rotate(b, new.stand.rot)));
                    }
                }
            }
        }
        if !v.is_empty() {
            v.sort_by_key(|(at, _)| (at[1], at[0], at[2]));
            self.soc.begin(l, Idea { work: Work::Mend, ..idea }, v, vec![]);
        }
    }

    /// One tree that stands where there is a road or a village now goes from the foot to the last leaf, for its crown may hang over ground that
    /// neither of them has any business with. False if there is none in this column.
    fn make_room(&mut self, c: (i32, i32), by: &Generator) -> bool {
        let Some(h) = self.store.col(c.0, c.1) else { return false };
        let wild = Generator { map: by.map.clone(), over: None };
        let cells = |o: i32| (o * CS).div_euclid(LATTICE)..=(o * CS + CS - 1).div_euclid(LATTICE);
        for (gx, gz) in cells(c.1).flat_map(|z| cells(c.0).map(move |x| (x, z))) {
            let Some((x, z, ..)) = wild.tree_in(gx, gz).filter(|t| (t.0 >> 5, t.1 >> 5) == c && !self.soc.is_yours(t.0, t.1)) else { continue };
            if by.stands(gx, gz) || self.soc.land.felled.read().contains_key(&(gx, gz)) {
                continue;
            }
            // (nobody has written down how high it stood; but there it stands, or it does not)
            let foot = [x, floor(&h.read(), x & 31, z & 31) + 1, z];
            let get = |x: i32, y: i32, z: i32| self.store.get(x, y, z).unwrap_or(AIR);
            let was = id(get(foot[0], foot[1], foot[2]));
            let Some(t) = wild.tree_from(gx, gz, foot).filter(|t| t.1.iter().any(|(p, s)| *p == foot && trunk(*s) && id(*s) == was)) else { continue };
            let (lo, hi) = t.1.iter().fold(((x, z), (x, z)), |(a, b), (p, _)| ((a.0.min(p[0]), a.1.min(p[2])), (b.0.max(p[0]), b.1.max(p[2]))));
            // what belongs to one that stays, stays
            let mut trees = by.trees_about(lo, hi);
            trees.push(t);
            let mut v = alone(&trees, trees.len() - 1, &mut |x, y, z| get(x, y, z));
            v.retain(|(p, ..)| !self.soc.is_yours(p[0], p[2]));
            for (p, _, now) in &v {
                space::put(&self.store, p[0], p[1], p[2], *now);
                self.changed((p[0], p[1], p[2]));
            }
            if !v.is_empty() {
                return true;
            }
        }
        false
    }

    /// A road has been brought a little further, or there is a village where there was none, and there is somebody
    /// there to see it: the ground catches up, a tree or a column a step.
    pub(super) fn catch_up_land(&mut self) {
        for (a, b) in std::mem::take(&mut self.soc.paved) {
            for c in Roads::reach(&self.soc.land.map, a, b) {
                let q = (c as i32 % MAP, c as i32 / MAP);
                if self.store.col(q.0, q.1).is_some() && !self.behind.contains(&q) {
                    self.behind.push_back(q);
                }
            }
        }
        for t in std::mem::take(&mut self.soc.founded) {
            let t = &self.soc.land.towns[t as usize];
            for z in t.z0 >> 5..=(t.z0 + t.n) >> 5 {
                for x in t.x0 >> 5..=(t.x0 + t.n) >> 5 {
                    if self.store.col(x, z).is_some() && !self.behind.contains(&(x, z)) {
                        self.behind.push_back((x, z));
                    }
                }
            }
        }
        let Some(c) = self.behind.front().copied() else { return };
        let land = self.soc.land.clone();
        let by = Generator { map: land.map.clone(), over: Some(land.clone()) };
        // (first whatever stood in the way, and then the ground)
        if self.make_room(c, &by) {
            return;
        }
        self.behind.pop_front();
        let Some(h) = self.store.col(c.0, c.1) else { return };
        let new = by.column(c.0, c.1);
        // only what the road or the village has any business with, and nothing the player has touched
        let ours = |x: i32, z: i32| land.roads.by(&land.map, x, z).is_some_and(|d| d < 11.0) || land.map_at(x, z).is_some_and(|t| t.ix(x, z).is_some_and(|i| t.hold.at(i) > 0));
        let mut put = vec![];
        {
            let old = h.read();
            // so far down it goes, from the ground and not from the top of whatever stands on it: what is under that has nothing to do with it
            let low: Vec<i32> = (0..CS * CS).map(|i| {
                let (x, z) = (i % CS, i / CS);
                let (wx, wz) = (c.0 * CS + x, c.1 * CS + z);
                let not = self.soc.is_yours(wx, wz) || !ours(wx, wz) || land.lot_at(wx, wz).is_some();
                if not { HEIGHT } else { (floor(&old, x, z).min(floor(&new, x, z)) - 23).max(1) }
            }).collect();
            differences(&old, &new, |x, y, z, _, now| {
                if y >= low[((z & 31) * CS + (x & 31)) as usize] {
                    put.push(([x, y, z], now));
                }
            });
        }
        // (not under anybody's feet)
        let you = self.you.pos;
        put.retain(|(at, s)| passable(*s) || (at[0] as f32 + 0.5 - you.x).abs() > 1.2 || (at[2] as f32 + 0.5 - you.z).abs() > 1.2 || (at[1] as f32) > you.y + 2.2 || (at[1] as f32) + 1.0 < you.y);
        for (at, s) in put {
            space::put(&self.store, at[0], at[1], at[2], s);
            self.changed((at[0], at[1], at[2]));
        }
        for q in new.props {
            let there = h.read().props.iter().any(|p| p.id == q.id);
            if !there && ours(q.pos[0].floor() as i32, q.pos[2].floor() as i32) && land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32).is_none() {
                self.stand_prop(q);
            }
        }
        // (there are lamps along a road)
        h.write().tended = false;
    }
}

fn solid_ish(s: State) -> bool {
    matches!(fast()[id(s) as usize].kind, Kind::Mat | Kind::Glass)
}

/// Every cell in which two drawings of the same column differ: where, what was there, and what is to be.
fn differences(a: &Column, b: &Column, mut f: impl FnMut(i32, i32, i32, State, State)) {
    for i in 0..SECTIONS {
        if let (Sec::Same(p), Sec::Same(q)) = (&a.sec[i], &b.sec[i]) {
            if p == q {
                continue;
            }
        }
        let y0 = i as i32 * CS;
        for y in y0..y0 + CS {
            for z in 0..CS {
                for x in 0..CS {
                    let (p, q) = (a.get(x, y, z), b.get(x, y, z));
                    if p != q {
                        f(a.cx * CS + x, y, a.cz * CS + z, p, q);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::land::{node, unbend, Link};
    use crate::world::chunk::Store;
    use crate::world::flora::Tree;
    use crate::world::map::{mi, Biome, SEA};
    use rustc_hash::FxHashMap;

    /// A road laid through tall forest before somebody's eyes is a road: the giants that stood in its way are gone from the foot to the last leaf,
    /// and it is there under the crowns of the others.
    #[test]
    fn a_road_through_tall_forest() {
        for (biome, giant) in [(Biome::Jungle, Tree::Kapok), (Biome::Redwood, Tree::Redwood)] {
            let s = world(5);
            let land = s.land.clone();
            let map = land.map.clone();
            let by = Generator { map: map.clone(), over: Some(land.clone()) };
            // two squares of such country, level and dry, that nobody has touched, with a giant on the line between them
            let open = |x: i32, z: i32| {
                let i = mi(x, z);
                map.h[i] > SEA + 3.0 && map.lake[i] <= 0.0 && land.map_at(x * 32 + 16, z * 32 + 16).is_none() && land.roads.by(&map, x * 32 + 16, z * 32 + 16).is_none()
            };
            let on_it = |x: i32, z: i32| {
                let (p, q) = (node(map.seed, mi(x, z)), node(map.seed, mi(x + 1, z)));
                let way: Vec<(f32, f32)> = (4..=28).map(|k| k as f32 / 32.0).map(|t| unbend(map.seed, p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t)).collect();
                let near = |tx: i32, tz: i32| way.iter().any(|w| (w.0 - tx as f32 - 0.5).hypot(w.1 - tz as f32 - 0.5) < 1.4);
                (0..15 * 9).map(|k| ((x * 32).div_euclid(LATTICE) + k % 15, (z * 32).div_euclid(LATTICE) - 1 + k / 15)).filter(|(gx, gz)| by.tree_in(*gx, *gz).is_some_and(|t| t.4 == giant && near(t.0, t.1)) && by.stands(*gx, *gz)).collect::<Vec<_>>()
            };
            let (x, z, giants) = (0..MAP * MAP)
                .map(|i| (i % MAP, i / MAP))
                .filter(|(x, z)| (6..MAP - 6).contains(x) && (6..MAP - 6).contains(z) && [0, 1].iter().all(|a| map.biome[mi(x + a, *z)] == biome as u8))
                .filter(|(x, z)| (-1..=2).all(|a| (-1..=1).all(|b| open(x + a, z + b))) && (map.h[mi(*x, *z)] - map.h[mi(x + 1, *z)]).abs() < 4.0)
                .find_map(|(x, z)| { let v = on_it(x, z); (!v.is_empty()).then_some((x, z, v)) })
                .expect("a giant in the way");
            let store = std::sync::Arc::new(Store::default());
            for (a, b) in (-2..=3).flat_map(|a| (-2..=2).map(move |b| (a, b))) {
                store.insert(by.column(x + a, z + b));
            }
            // (every piece of them that is above the ground, as it stands there)
            let pieces: Vec<([i32; 3], State)> = giants.iter().flat_map(|g| {
                let (tx, tz, ..) = by.tree_in(g.0, g.1).expect("just seen");
                let y = floor(&store.col(tx >> 5, tz >> 5).expect("ground").read(), tx & 31, tz & 31) + 1;
                by.tree_from(g.0, g.1, [tx, y, tz]).expect("just seen").1.into_iter().filter(move |p| p.0[1] >= y)
            }).collect();
            let still = |st: &Stage, p: &([i32; 3], State)| st.store.get(p.0[0], p.0[1], p.0[2]).is_some_and(|b| id(b) == id(p.1));
            let mut st = Stage::new(s, store);
            assert!(pieces.iter().filter(|p| still(&st, p)).count() * 10 > pieces.len() * 7, "that is not how they stand");
            for l in land.roads.stretches(&map, &[mi(x, z), mi(x + 1, z)], 0.8, 0) {
                let l = Link { half: 0.8, ..l };
                assert!(land.pave(l));
                st.soc.paved.push((l.a, l.b));
            }
            assert!(giants.iter().all(|g| !by.stands(g.0, g.1)), "they do not stand in its way at all");
            let mut steps = 0;
            while steps == 0 || !st.behind.is_empty() {
                st.catch_up_land();
                steps += 1;
                assert!(steps < 600, "there is no end to it");
            }
            // ---- nothing of them hangs anywhere, but what is a piece of one that stays
            let stays: FxHashMap<[i32; 3], State> = by.trees_about((x * 32 - 32, z * 32 - 32), (x * 32 + 95, z * 32 + 63)).into_iter().flat_map(|t| t.1).collect();
            let left = pieces.iter().filter(|p| still(&st, p) && !stays.contains_key(&p.0)).count();
            assert_eq!(left, 0, "{giant:?}: so many of {} pieces are there yet", pieces.len());
            // ---- and the road is there, with nothing on it, whatever hangs over it
            let (mut odd, mut paved) = (0, 0);
            for (a, b) in (-1..=2).flat_map(|a| (-1..=1).map(move |b| (x + a, z + b))) {
                let new = by.column(a, b);
                for i in 0..CS * CS {
                    let (wx, wz) = (a * CS + (i & 31), b * CS + (i >> 5));
                    if land.roads.by(&map, wx, wz).is_none_or(|d| d >= 11.0) {
                        continue;
                    }
                    paved += land.high_road(wx, wz) as usize;
                    let g = floor(&new, i & 31, i >> 5);
                    odd += ((g - 3).max(1)..(g + 90).min(HEIGHT)).filter(|y| st.store.get(wx, *y, wz) != Some(new.get(i & 31, *y, i >> 5))).count();
                }
            }
            // (a wisp of moss is neither here nor there)
            assert!(paved > 60 && odd < 5, "{giant:?}: {odd} blocks along {paved} m2 of road are not as they are drawn");
            eprintln!("{giant:?}: {} pieces of {} trees out of the way of {paved} m2 of road, in {steps} steps", pieces.len(), giants.len());
        }
    }
}
