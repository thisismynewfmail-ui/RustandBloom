//! A world from before there was anything under the yards. The first time it is opened, every yard in it is the works that stands on the same lot now, down to the bottom; whoever was in its racks is in the
//! new ones, in the same order from the door on; whoever stood where there is a wall now stands on the pavement; and nothing that lay about or was kept there is lost: it lies before the door.
//!
//! The drawings are renewed where the atlas is read (`civ/own/mill.rs`, `afresh`), the ground where the ground is ([`over`]), and people and things when everything else is there
//! (`Stage::the_yards_are_works`). It happens once (`Books::mills` in `save.rs`).

use super::Place;
use crate::civ::canvas::KEEP;
use crate::civ::land::Land;
use crate::civ::own::machina::unmakes;
use crate::civ::place::Placed;
use crate::droid::Berth;
use crate::life::hands::Thing;
use crate::life::item::{goods, Stack};
use crate::life::person::{Id, PLAYER};
use crate::life::stage::Stage;
use crate::rng::hash;
use crate::world::berths;
use crate::world::block::AIR;
use crate::world::chunk::{Column, CS};
use crate::world::props::{p, Prop, Use, DEFS};
use glam::Vec3;
use rustc_hash::FxHashSet;
use std::sync::Arc;

/// So many pieces of furniture there never were in a yard.
const MANY: i64 = 700;

/// Every works of a land, where it stands.
fn works(land: &Land) -> Vec<(Place, Arc<Placed>)> {
    let v: Vec<Place> = land.towns.iter().enumerate().flat_map(|(t, w)| w.lots.iter().enumerate().filter(|(_, l)| unmakes(l.order.arch)).map(move |(i, _)| (t as u16, i as u16))).filter(|l| land.stands(*l)).collect();
    v.into_iter().map(|l| (l, land.raise(l.0, l.1))).collect()
}
fn inside(p: &Placed, x: f32, z: f32) -> bool {
    let (w, d) = p.stand.span();
    x >= p.stand.x as f32 && z >= p.stand.z as f32 && x < (p.stand.x + w) as f32 && z < (p.stand.z + d) as f32
}

/// The saved ground of a world, column by column: where there was a yard there is a works. Says what furniture stood there that did not belong to the house: somebody has bought that.
pub struct Over { v: Vec<(Place, Arc<Placed>)> }
impl Over {
    pub fn new(land: &Land) -> Over {
        Over { v: works(land) }
    }
    pub fn over(&self, c: &mut Column) -> Vec<Prop> {
        let (mut out, cx, cz) = (vec![], c.cx, c.cz);
        for (_, p) in self.v.iter().filter(|q| q.1.touches(cx, cz)) {
            let s = &p.stand;
            let (w, d) = s.span();
            let (ox, oz) = (c.cx * CS, c.cz * CS);
            for wz in s.z.max(oz)..(s.z + d).min(oz + CS) { for wx in s.x.max(ox)..(s.x + w).min(ox + CS) {
                let (x, z) = s.uncell(wx, wz);
                for y in 1..72 { if p.plan.c.get(x, y, z) == KEEP && c.get(wx - ox, s.y + y, wz - oz) != AIR { c.set(wx - ox, s.y + y, wz - oz, AIR); } }
            } }
            let theirs: FxHashSet<u32> = (0..MANY).map(|i| (hash(0x9A0B, &[s.x as i64, s.z as i64, i]) & 0x7FFF_FFFF) as u32 | 1).collect();
            let (there, rest): (Vec<Prop>, Vec<Prop>) = std::mem::take(&mut c.props).into_iter().partition(|q| inside(p, q.pos[0], q.pos[2]));
            c.props = rest;
            out.extend(there.into_iter().filter(|q| !theirs.contains(&q.id)));
            p.stamp(c);
        }
        c.rebuild_top();
        out
    }
}

/// Places on the pavement before a door, one after the other: never where the door opens.
fn pavement(p: &Placed, entry: [i32; 3], n: usize) -> Vec3 {
    let (x, z) = (n as i32 % 9, n as i32 / 9);
    let mid = p.stand.uncell(entry[0], entry[2]);
    let (a, b) = p.stand.point(mid.0 as f32 + 2.2 + x as f32 * 0.55, -0.6 - z as f32 * 0.55);
    Vec3::new(a, entry[1] as f32, b)
}

impl Stage {
    /// Everybody and everything that was in the yards goes over into the works. `left`: furniture that was somebody's own.
    pub fn the_yards_are_works(&mut self, left: Vec<Prop>) {
        let land = self.soc.land.clone();
        let mut moved = (0, 0, 0);
        for (l, p) in works(&land) {
            let entry = land.towns[l.0 as usize].lots[l.1 as usize].entry;
            let mut n = 0;
            let mut next = |n: &mut usize| { *n += 1; pavement(&p, entry, *n - 1) };
            // ---- what somebody has hidden in the wall is not in the wall any more
            for v in land.worked.write().values_mut() { v.retain(|c| !inside(&p, c.0[0] as f32 + 0.5, c.0[2] as f32 + 0.5)); }
            land.made_do.write().remove(&l);
            // ---- heads and bodies: into the racks, from the door on; whatever was only a trunk or too many, before the door
            let door = Vec3::from(entry.map(|v| v as f32));
            let mut free: Vec<berths::Place> = berths::in_house(&p, l.1).into_iter().filter(|q| q.kind == p::HEAD_SHELF).collect();
            let far = |q: &berths::Place| (Vec3::from(q.at) - door).length();
            free.sort_by(|a, b| far(a).total_cmp(&far(b)).then(a.prop.cmp(&b.prop)).then(a.place.cmp(&b.place)));
            free.reverse();
            let there: Vec<Id> = self.soc.people.iter().skip(1).filter(|q| q.alive() && inside(&p, q.at[0], q.at[2])).map(|q| q.id).collect();
            for id in there {
                let q = self.soc.p(id);
                let berth = q.droid.as_ref().map(|d| d.berth);
                match berth {
                    Some(Berth::Line(..) | Berth::Held(_) | Berth::Bagged(_)) => {}
                    Some(Berth::Set(..)) if q.droid.as_ref().is_some_and(|d| d.torso.is_none()) => match free.pop() {
                        Some(k) => { self.put_android(id, Berth::Set(k.prop, k.place), Vec3::from(k.at)); self.soc.p_mut(id).perch_mut().kind = Some(k.kind); moved.0 += 1; }
                        None => { let at = next(&mut n); self.put_android(id, Berth::Free, at); moved.1 += 1; }
                    },
                    Some(Berth::Set(..)) => { let at = next(&mut n); self.put_android(id, Berth::Free, at); moved.1 += 1; }
                    _ if id == PLAYER => { let at = next(&mut n); self.you.pos = at; self.soc.p_mut(id).at = at.into(); moved.1 += 1; }
                    _ => {
                        // (whoever works there finds their bench again by themselves: what they were about they begin anew)
                        let at = next(&mut n);
                        self.soc.p_mut(id).at = at.into();
                        if self.soc.errands[id as usize].as_ref().is_some_and(|e| e.lot == Some(l)) { self.soc.drop_errand(id); self.soc.next(id); }
                        moved.1 += 1;
                    }
                }
            }
            // ---- work that had been begun on a bench that is gone is taken up on another
            for j in self.soc.works.jobs.iter_mut().filter(|j| j.lot == l) { (j.stand, j.hands) = (0, 0); }
            // ---- what lay about, and what was in the boxes. (There are other boxes)
            for t in self.things.iter_mut().filter(|t| inside(&p, t.pos.x, t.pos.z)) { (t.pos, t.vel, t.rest) = (next(&mut n) + Vec3::Y * 0.1, Vec3::ZERO, false); moved.2 += 1; }
            let mut boxes: Vec<(i32, i32, i32)> = p.props().iter().filter(|q| matches!(DEFS[q.kind as usize].what, Use::Store(_)) && berths::sockets(q.kind) == 0 && berths::pegs(q.kind) == 0).map(|q| (q.pos[0].floor() as i32, q.pos[1].floor() as i32, q.pos[2].floor() as i32)).collect();
            boxes.retain(|c| !self.chests.contains_key(c));
            let old: Vec<(i32, i32, i32)> = self.chests.keys().filter(|c| inside(&p, c.0 as f32 + 0.5, c.2 as f32 + 0.5) && !boxes.contains(c)).copied().collect();
            let mut loose: Vec<Stack> = vec![];
            for c in old {
                let Some(b) = self.chests.remove(&c) else { continue };
                match boxes.pop() { Some(to) => { self.chests.insert(to, b); } None => loose.extend(b.slots.into_iter().flatten()) }
                moved.2 += 1;
            }
            loose.extend(left.iter().filter(|q| inside(&p, q.pos[0], q.pos[2])).map(|q| Stack::new(goods(q.kind), 1)));
            for stack in loose {
                let pos = next(&mut n) + Vec3::Y * 0.1;
                self.next_thing += 1;
                self.things.push(Thing { id: self.next_thing, stack, pos, vel: Vec3::ZERO, age: 0.0, rest: false, yaw: 0.0, turn: None, spin: Vec3::ZERO, still: 0.0 });
                moved.2 += 1;
            }
            // ---- a cart in the gateway is on the street
            for v in self.soc.fleet.all.values_mut().filter(|v| inside(&p, v.pos.x, v.pos.z)) { let q = p.stand.uncell(entry[0], entry[2]); let (x, z) = p.stand.point(q.0 as f32 + 0.5, -4.5); (v.pos.x, v.pos.z) = (x, z); }
        }
        if moved != (0, 0, 0) { eprintln!("the yards are works now: {} heads in other racks, {} people before the doors, {} things", moved.0, moved.1, moved.2); }
    }
}
