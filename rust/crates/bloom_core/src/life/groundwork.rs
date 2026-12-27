//! Breaking ground where somebody might be looking.
//!
//! Out of sight the land is simply made again as it is now to be. But ground that is already lying there, with
//! trees on it and people about, has to be cleared and dug and filled by hand. So the land is drawn as it was,
//! the decision is put on the map, the land is drawn again, and whatever is different is the first part of the
//! work: a list of blocks to take away and to put down, which the crew go through like any other.

use super::build::{Idea, Place, Work};
use super::council::Choice;
use super::space;
use super::stage::Stage;
use crate::civ::canvas::{rotate, KEEP};
use crate::civ::growth::Draft;
use crate::world::block::*;
use crate::civ::land::Roads;
use crate::world::chunk::{Column, Sec, CS, HEIGHT, SECTIONS};
use crate::world::gen::Generator;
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

    /// A road has been brought a little further, or there is a village where there was none, and there is somebody
    /// there to see it: the ground catches up, a column a step.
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
        let Some(c) = self.behind.pop_front() else { return };
        let Some(h) = self.store.col(c.0, c.1) else { return };
        let land = self.soc.land.clone();
        let new = Generator { map: land.map.clone(), over: Some(land.clone()) }.column(c.0, c.1);
        // only what the road or the village has any business with, and nothing the player has touched
        let ours = |x: i32, z: i32| land.roads.by(&land.map, x, z).is_some_and(|d| d < 11.0) || land.map_at(x, z).is_some_and(|t| t.ix(x, z).is_some_and(|i| t.hold.at(i) > 0));
        let mut put = vec![];
        {
            let old = h.read();
            for z in 0..CS {
                for x in 0..CS {
                    let (wx, wz) = (c.0 * CS + x, c.1 * CS + z);
                    if self.soc.is_yours(wx, wz) || !ours(wx, wz) || land.lot_at(wx, wz).is_some() {
                        continue;
                    }
                    let i = (z * CS + x) as usize;
                    let top = (old.top[i] as i32).max(new.top[i] as i32) + 2;
                    for y in (top - 26).max(1)..top.min(HEIGHT) {
                        let (a, b) = (old.get(x, y, z), new.get(x, y, z));
                        if a != b {
                            put.push(([wx, y, wz], b));
                        }
                    }
                }
            }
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
