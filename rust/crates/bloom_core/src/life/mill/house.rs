//! The building of a works, for whoever walks about in it (`civ/own/mill.rs` draws it). A path from the street to the breaking deck is looked for from landing to landing, because nobody finds it by trying
//! every square of a shaft; whoever has only come in to the counter or to the shop has no key to the rest of the house; and nobody walks through a machine: what is solid of them lies on the ground as
//! boxes, like carts that stand there for ever.

use super::Place;
use crate::civ::own::kit::Rect;
use crate::civ::own::machina::{unmakes, RECLAIM_YARD};
use crate::civ::own::mill::{course, ends, landings, layout, numbers::{self, House}};
use crate::life::person::Id;
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::rng::hash;
use bloom_mill::station;
use glam::{Affine3A, Vec3};
use std::sync::OnceLock;

/// The first of the numbers under which machines lie on the ground: no cart has one like it.
const MARK: u32 = 0x6C00_0000;
/// From how far off they are put there, metres.
const NEAR: f32 = 130.0;

/// What is solid of all the machines of a house, in its own room.
pub fn solid(house: u8) -> &'static [[f32; 6]] {
    static BOTH: [OnceLock<Vec<[f32; 6]>>; 2] = [const { OnceLock::new() }; 2];
    let n = house.min(1);
    BOTH[n as usize].get_or_init(|| {
        layout(n).machines.iter().filter_map(|m| station::by_id(m.make).map(|k| (m, k.bones(&m.spec)))).flat_map(|(m, r)| r.solid.iter().map(|b| boxed(&m.at, b)).collect::<Vec<_>>()).collect()
    })
}
/// A box, carried from one room into another that is a quarter turn from it, or half a one.
fn boxed(t: &Affine3A, b: &[f32; 6]) -> [f32; 6] {
    let (p, q) = (t.transform_point3(Vec3::new(b[0], b[1], b[2])), t.transform_point3(Vec3::new(b[3], b[4], b[5])));
    let (a, c) = (p.min(q), p.max(q));
    [a.x, a.y, a.z, c.x, c.y, c.z]
}
fn within(q: Vec3, (x0, z0, x1, z1): Rect) -> bool {
    q.x > x0 as f32 && q.x < x1 as f32 + 1.0 && q.z > z0 as f32 && q.z < z1 as f32 + 1.0
}

impl Society {
    /// Which of the two houses stands on a lot, and how its room lies in the world. None: something else stands there.
    pub fn works_at(&self, l: Place) -> Option<(&'static House, Affine3A)> {
        let q = self.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?;
        unmakes(q.order.arch).then(|| (numbers::house((q.order.arch == RECLAIM_YARD) as u8), course::in_the_world(&q.stand)))
    }
    fn works_round(&self, at: Vec3) -> Option<(Place, &'static House, Affine3A)> {
        let l = self.land.lot_at(at.x.floor() as i32, at.z.floor() as i32)?;
        self.works_at(l).map(|(h, t)| (l, h, t))
    }
    /// Has somebody only come in from the street, to the counter, to the shop, into the yard, and has no business in the rest of the house? Whoever works there has, whoever owns it, the watch; and
    /// whoever has got behind those doors can open them from there: a bolt keeps people out, not in.
    pub(in crate::life) fn only_looks_in(&self, id: Id, l: Place, at: Vec3) -> bool {
        let Some((h, room)) = self.works_at(l) else { return false };
        let p = self.p(id);
        if p.role.law() || [p.home, p.post].iter().flatten().any(|q| (q.town, q.lot) == l) || self.lots.get(&l).is_some_and(|f| f.owner == id || f.staff.contains(&id)) { return false; }
        let q = room.inverse().transform_point3(at);
        let stair = h.stairs[0].0;
        q.y > -0.5 && q.y < 6.0 && (within(q, h.intake) || within(q, h.store) || q.x < h.hut.0 as f32 && !within(q, (0, 4, stair.2 + 1, 10)))
    }
    /// All that such a one can open: the doors to the street, if they have been shut in by them. (x0 z0 x1 z1, in the world.)
    pub(in crate::life) fn way_out(&self, l: Place) -> [i32; 4] {
        let Some((h, room)) = self.works_at(l) else { return [0; 4] };
        let b = boxed(&room, &[h.intake.0 as f32, 0.0, -2.0, h.store.2 as f32 + 1.0, 1.0, 3.0]);
        [b[0].floor() as i32, b[2].floor() as i32, b[3].ceil() as i32, b[5].ceil() as i32]
    }
    /// Is this one of the places that [`Society::by_the_stairs`] names?
    pub(in crate::life) fn on_a_landing(&self, at: Vec3) -> bool {
        self.works_round(at).is_some_and(|(_, h, t)| { let q = t.inverse().transform_point3(at); h.stairs.iter().any(|(r, _)| within(q, (r.0 - 1, r.1 - 1, r.2 + 1, r.3 + 1))) })
    }
    /// From one floor of a works to another: through the door of whichever stair is nearer, from landing to landing, and out by the door on the other floor. Nothing, if both are on one floor.
    pub(in crate::life) fn by_the_stairs(&self, from: Vec3, to: Vec3) -> Vec<Vec3> {
        let Some((_, h, room)) = self.works_round(to).or_else(|| self.works_round(from)) else { return vec![] };
        let back = room.inverse();
        let (a, b) = (back.transform_point3(from), back.transform_point3(to));
        let floors = h.heights();
        // (whoever is in the street is on the ground floor)
        let on = |p: Vec3| if p.x < 0.0 || p.z < 0.0 || p.x > h.w as f32 || p.z > h.d as f32 { floors.len() - 1 } else { floors.iter().rposition(|f| p.y > *f as f32 + 0.3).unwrap_or(0) };
        let (i, j) = (on(a), on(b));
        if i == j { return vec![]; }
        let flat = |p: Vec3, q: Vec3| (p.x - q.x).hypot(p.z - q.z);
        let door = |s: usize, f: usize| landings(h, s).into_iter().find(|d| d.0 == floors[f]).map(|(y, x, z)| Vec3::new(x as f32 + 0.5, y as f32 + 1.0, z[0] as f32 + 0.5));
        let s = (0..2).filter(|s| door(*s, i).is_some() && door(*s, j).is_some()).min_by(|p, q| { let far = |s: usize| flat(a, door(s, i).unwrap()) + flat(door(s, j).unwrap(), b); far(*p).total_cmp(&far(*q)) });
        let Some(s) = s else { return vec![] };
        let (lanes, side) = h.stairs[s];
        let mut v = vec![door(s, i).unwrap()];
        // (a stair turns more often than there are doors to it)
        let rests = h.rests();
        let at: Vec<Vec3> = ends(lanes, side, &rests).into_iter().map(|(y, z)| Vec3::new((lanes.0 + lanes.2 + 1) as f32 * 0.5, y as f32 + 1.0, z as f32 + 0.5)).collect();
        let [p, q] = [i, j].map(|f| rests.iter().position(|y| *y == floors[f]).unwrap_or(0));
        if p < q { v.extend(&at[p..=q]) } else { v.extend(at[q..=p].iter().rev()) }
        v.push(door(s, j).unwrap());
        v.into_iter().map(|p| room.transform_point3(p)).collect()
    }
}

impl Stage {
    /// Now and then: wherever the ground under a works has been unpacked, its machines are put on it, for feet and for paths.
    pub(in crate::life) fn set_up_the_machines(&mut self) {
        let c = self.you.pos;
        let mut near = vec![];
        for (ti, t) in self.soc.land.towns.iter().enumerate() {
            if ((t.x0 + t.n / 2) as f32 - c.x).hypot((t.z0 + t.n / 2) as f32 - c.z) > t.radius + NEAR + 60.0 { continue; }
            for (li, l) in t.lots.iter().enumerate().filter(|(_, l)| unmakes(l.order.arch)) {
                let (w, d) = l.stand.span();
                if (l.stand.x as f32 + w as f32 * 0.5 - c.x).hypot(l.stand.z as f32 + d as f32 * 0.5 - c.z) < NEAR && self.soc.land.stands((ti as u16, li as u16)) { near.push((ti as u16, li as u16)); }
            }
        }
        for l in near {
            let Some((h, room)) = self.soc.works_at(l) else { continue };
            let id = MARK | (hash(0x6C, &[l.0 as i64, l.1 as i64]) & 0xFF_FFFF) as u32;
            let (s, (w, d)) = { let q = &self.soc.land.towns[l.0 as usize].lots[l.1 as usize]; (q.stand, q.stand.span()) };
            for z in s.z >> 5..=(s.z + d) >> 5 { for x in s.x >> 5..=(s.x + w) >> 5 {
                let Some(col) = self.store.col(x, z) else { continue };
                if col.try_read().is_none_or(|c| c.guests.iter().any(|g| g.0 == id)) { continue; }
                let (x0, z0, x1, z1) = ((x << 5) as f32 - 1.3, (z << 5) as f32 - 1.3, ((x + 1) << 5) as f32 + 1.3, ((z + 1) << 5) as f32 + 1.3);
                let v: Vec<(u32, [f32; 6])> = solid(h.number()).iter().map(|b| boxed(&room, b)).filter(|b| b[0] < x1 && b[3] > x0 && b[2] < z1 && b[5] > z0).map(|b| (id, b)).collect();
                if v.is_empty() { continue; }
                let mut c = col.write();
                c.guests.extend(v);
                c.ground = c.ground.wrapping_add(1);
            } }
        }
    }
}
