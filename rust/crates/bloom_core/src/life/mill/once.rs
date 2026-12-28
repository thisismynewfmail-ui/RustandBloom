//! A world from before there was anything under the yards. The first time it is opened, every yard in it is the works that stands on the same lot now, down to the bottom; whoever was in its racks is in the
//! new ones, in the same order from the door on; whoever stood where there is a wall now stands on the pavement; and nothing that lay about or was kept there is lost: it lies before the door.
//!
//! The drawings are renewed where the atlas is read (`civ/own/mill.rs`, `afresh`), the ground where the ground is ([`over`]), and people and things when everything else is there
//! (`Stage::the_yards_are_works`). It happens once (`Books::mills` in `save.rs`).
//!
//! And as long as the houses are still being drawn, a world that was saved with an older drawing gets the newest one in the same way, only more gently ([`Stage::the_works_are_drawn_anew`]).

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
use crate::world::block::{passable, stand_height, AIR};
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

/// Is there room for something so many blocks high where it is, in the house as it is drawn now, and something under it?
fn has_room(p: &Placed, at: Vec3, high: i32) -> bool {
    let (x, z) = p.stand.uncell(at.x.floor() as i32, at.z.floor() as i32);
    let y = (at.y + 0.05).floor() as i32 - p.stand.y;
    let there = |y: i32| Some(p.plan.c.get(x, y, z)).filter(|s| *s != KEEP);
    (0..high).all(|i| there(y + i).is_none_or(passable)) && (y <= 1 || (y - 2..=y).any(|y| there(y).is_some_and(|s| stand_height(s).is_some())))
}

impl Stage {
    /// The ground under every works has been drawn anew, for the house is not what it was when this world was put away. Whoever has room where they are stays there; whoever stands where there is a wall now stands before
    /// the door, and whatever lay there lies there too. A head stays in its rack if that is there still, and is in the nearest one of the same sort if it is not.
    pub fn the_works_are_drawn_anew(&mut self, left: Vec<Prop>) {
        let land = self.soc.land.clone();
        let mut moved = (0, 0, 0);
        for (l, p) in works(&land) {
            let entry = land.towns[l.0 as usize].lots[l.1 as usize].entry;
            let mut n = 0;
            let mut next = |n: &mut usize| { *n += 1; pavement(&p, entry, *n - 1) };
            for v in land.worked.write().values_mut() { v.retain(|c| !inside(&p, c.0[0] as f32 + 0.5, c.0[2] as f32 + 0.5)); }
            let there: Vec<Id> = self.soc.people.iter().skip(1).filter(|q| q.alive() && inside(&p, q.at[0], q.at[2])).map(|q| q.id).collect();
            // ---- first those in racks that are there still, and then the rest of them
            let mut places = berths::in_house(&p, l.1);
            let mut homeless = vec![];
            for id in &there {
                let q = self.soc.p(*id);
                let Some(Berth::Set(prop, place)) = q.droid.as_ref().map(|d| d.berth) else { continue };
                let kind = q.perch.as_ref().and_then(|k| k.kind);
                match places.iter().position(|k| (k.prop, k.place) == (prop, place) && kind.is_none_or(|v| v == k.kind)) {
                    Some(i) => { let k = places.swap_remove(i); if (Vec3::from(k.at) - Vec3::from(q.at)).length() > 0.05 { self.put_android(*id, Berth::Set(prop, place), Vec3::from(k.at)); } }
                    None => homeless.push((*id, kind, Vec3::from(q.at))),
                }
            }
            for (id, kind, at) in homeless {
                let far = |k: &berths::Place| (Vec3::from(k.at) - at).length_squared();
                let near = |sort: u16| (0..places.len()).filter(|i| places[*i].kind == sort).min_by(|a, b| far(&places[*a]).total_cmp(&far(&places[*b])));
                match kind.and_then(near).or_else(|| near(p::HEAD_SHELF)) {
                    Some(i) => { let k = places.swap_remove(i); self.put_android(id, Berth::Set(k.prop, k.place), Vec3::from(k.at)); self.soc.p_mut(id).perch_mut().kind = Some(k.kind); moved.0 += 1; }
                    None => { let at = next(&mut n); self.put_android(id, Berth::Free, at); moved.1 += 1; }
                }
            }
            // ---- and whoever stands about
            for id in there {
                let q = self.soc.p(id);
                if q.droid.as_ref().is_some_and(|d| !matches!(d.berth, Berth::Free)) { continue; }
                let room = has_room(&p, Vec3::from(q.at), if q.prone() { 1 } else { 2 });
                if !room {
                    let at = next(&mut n);
                    if id == PLAYER { self.you.pos = at; }
                    self.soc.p_mut(id).at = at.into();
                    moved.1 += 1;
                }
                if id != PLAYER && self.soc.errands[id as usize].as_ref().is_some_and(|e| e.lot == Some(l)) { self.soc.drop_errand(id); self.soc.next(id); }
            }
            moved.2 += self.whatever_lay_there(l, &p, &left, &mut n, true);
        }
        if moved != (0, 0, 0) { eprintln!("the works are drawn anew: {} heads in other racks, {} people before the doors, {} things", moved.0, moved.1, moved.2); }
    }
    /// What lay about in a house whose ground is new, what was in the boxes there, and the carts in its gateway. `n`: so many places before the door are taken already; `room`: whatever has room where it is stays there.
    /// Says how many things have come to lie somewhere else.
    fn whatever_lay_there(&mut self, l: Place, p: &Placed, left: &[Prop], n: &mut usize, room: bool) -> usize {
        let entry = self.soc.land.towns[l.0 as usize].lots[l.1 as usize].entry;
        let mut next = || { *n += 1; pavement(p, entry, *n - 1) + Vec3::Y * 0.1 };
        let mut moved = 0;
        // ---- work that had been begun on a bench that is gone is taken up on another
        for j in self.soc.works.jobs.iter_mut().filter(|j| j.lot == l) { (j.stand, j.hands) = (0, 0); }
        // ---- what lay about, and what was in the boxes. (There are other boxes)
        for t in self.things.iter_mut().filter(|t| inside(p, t.pos.x, t.pos.z) && !(room && has_room(p, t.pos, 1))) { (t.pos, t.vel, t.rest) = (next(), Vec3::ZERO, false); moved += 1; }
        let mut boxes: Vec<(i32, i32, i32)> = p.props().iter().filter(|q| matches!(DEFS[q.kind as usize].what, Use::Store(_)) && berths::sockets(q.kind) == 0 && berths::pegs(q.kind) == 0).map(|q| (q.pos[0].floor() as i32, q.pos[1].floor() as i32, q.pos[2].floor() as i32)).collect();
        let old: Vec<(i32, i32, i32)> = self.chests.keys().filter(|c| inside(p, c.0 as f32 + 0.5, c.2 as f32 + 0.5) && !boxes.contains(c)).copied().collect();
        boxes.retain(|c| !self.chests.contains_key(c));
        let mut loose: Vec<Stack> = vec![];
        for c in old {
            let Some(b) = self.chests.remove(&c) else { continue };
            match boxes.pop() { Some(to) => { self.chests.insert(to, b); } None => loose.extend(b.slots.into_iter().flatten()) }
            moved += 1;
        }
        loose.extend(left.iter().filter(|q| inside(p, q.pos[0], q.pos[2])).map(|q| Stack::new(goods(q.kind), 1)));
        for stack in loose {
            let pos = next();
            self.next_thing += 1;
            self.things.push(Thing { id: self.next_thing, stack, pos, vel: Vec3::ZERO, age: 0.0, rest: false, yaw: 0.0, turn: None, spin: Vec3::ZERO, still: 0.0 });
            moved += 1;
        }
        // ---- a cart in the gateway is on the street
        for v in self.soc.fleet.all.values_mut().filter(|v| inside(p, v.pos.x, v.pos.z)) { let q = p.stand.uncell(entry[0], entry[2]); let (x, z) = p.stand.point(q.0 as f32 + 0.5, -4.5); (v.pos.x, v.pos.z) = (x, z); }
        moved
    }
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
            moved.2 += self.whatever_lay_there(l, &p, &left, &mut n, false);
        }
        if moved != (0, 0, 0) { eprintln!("the yards are works now: {} heads in other racks, {} people before the doors, {} things", moved.0, moved.1, moved.2); }
    }
}
