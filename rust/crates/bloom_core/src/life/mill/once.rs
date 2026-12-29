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
pub(super) fn inside(p: &Placed, x: f32, z: f32) -> bool {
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
                for y in 1..p.plan.c.h.max(72) { if p.plan.c.get(x, y, z) == KEEP && c.get(wx - ox, s.y + y, wz - oz) != AIR { c.set(wx - ox, s.y + y, wz - oz, AIR); } }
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
pub(super) fn pavement(p: &Placed, entry: [i32; 3], n: usize) -> Vec3 {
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
            // (upstairs, in the shop: the wall of faces further down has books of its own)
            places.retain(|k| k.kind != p::HEAD_SHELF || k.at[1] > entry[1] as f32 - 9.0);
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
            moved.2 += self.whatever_lay_there(l, &p, &p, &left, &mut n, true);
        }
        if moved != (0, 0, 0) { eprintln!("the works are drawn anew: {} heads in other racks, {} people before the doors, {} things", moved.0, moved.1, moved.2); }
    }
    /// What lay about in a house whose ground is new, what was in the boxes there, and the carts in its gateway. `was`: where that house stood, if it stands somewhere else now; `n`: so many places before the door are taken
    /// already; `room`: whatever has room where it is stays there. Says how many things have come to lie somewhere else.
    pub(super) fn whatever_lay_there(&mut self, l: Place, was: &Placed, p: &Placed, left: &[Prop], n: &mut usize, room: bool) -> usize {
        let entry = self.soc.land.towns[l.0 as usize].lots[l.1 as usize].entry;
        let mut next = || { *n += 1; pavement(p, entry, *n - 1) + Vec3::Y * 0.1 };
        let mut moved = 0;
        // ---- work that had been begun on a bench that is gone is taken up on another
        for j in self.soc.works.jobs.iter_mut().filter(|j| j.lot == l) { (j.stand, j.hands) = (0, 0); }
        // ---- what lay about, and what was in the boxes. (There are other boxes)
        for t in self.things.iter_mut().filter(|t| inside(was, t.pos.x, t.pos.z) && !(room && has_room(p, t.pos, 1))) { (t.pos, t.vel, t.rest) = (next(), Vec3::ZERO, false); moved += 1; }
        let mut boxes: Vec<(i32, i32, i32)> = p.props().iter().filter(|q| matches!(DEFS[q.kind as usize].what, Use::Store(_)) && berths::sockets(q.kind) == 0 && berths::pegs(q.kind) == 0).map(|q| (q.pos[0].floor() as i32, q.pos[1].floor() as i32, q.pos[2].floor() as i32)).collect();
        let old: Vec<(i32, i32, i32)> = self.chests.keys().filter(|c| inside(was, c.0 as f32 + 0.5, c.2 as f32 + 0.5) && !boxes.contains(c)).copied().collect();
        boxes.retain(|c| !self.chests.contains_key(c));
        let mut loose: Vec<Stack> = vec![];
        for c in old {
            let Some(b) = self.chests.remove(&c) else { continue };
            match boxes.pop() { Some(to) => { self.chests.insert(to, b); } None => loose.extend(b.slots.into_iter().flatten()) }
            moved += 1;
        }
        loose.extend(left.iter().filter(|q| inside(was, q.pos[0], q.pos[2])).map(|q| Stack::new(goods(q.kind), 1)));
        for stack in loose {
            let pos = next();
            self.next_thing += 1;
            self.things.push(Thing { id: self.next_thing, stack, pos, vel: Vec3::ZERO, age: 0.0, rest: false, yaw: 0.0, turn: None, spin: Vec3::ZERO, still: 0.0 });
            moved += 1;
        }
        // ---- a cart in the gateway is on the street
        for v in self.soc.fleet.all.values_mut().filter(|v| inside(was, v.pos.x, v.pos.z)) { let q = p.stand.uncell(entry[0], entry[2]); let (x, z) = p.stand.point(q.0 as f32 + 0.5, -4.5); (v.pos.x, v.pos.z) = (x, z); }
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
            // (upstairs, in the shop: the wall of faces further down has books of its own)
            let mut free: Vec<berths::Place> = berths::in_house(&p, l.1).into_iter().filter(|q| q.kind == p::HEAD_SHELF && q.at[1] > door.y - 9.0).collect();
            let far = |q: &berths::Place| (Vec3::from(q.at) - door).length();
            free.sort_by(|a, b| far(a).total_cmp(&far(b)).then(a.prop.cmp(&b.prop)).then(a.place.cmp(&b.place)));
            free.reverse();
            let there: Vec<Id> = self.soc.people.iter().skip(1).filter(|q| q.alive() && inside(&p, q.at[0], q.at[2])).map(|q| q.id).collect();
            for id in there {
                let q = self.soc.p(id);
                let berth = q.droid.as_ref().map(|d| d.berth);
                match berth {
                    Some(Berth::Line(..) | Berth::Held(_) | Berth::Bagged(_) | Berth::Wrought(_)) => {}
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
            moved.2 += self.whatever_lay_there(l, &p, &p, &left, &mut n, false);
        }
        if moved != (0, 0, 0) { eprintln!("the yards are works now: {} heads in other racks, {} people before the doors, {} things", moved.0, moved.1, moved.2); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::droid::{Class, Seat};
    use crate::life::bay::tests::{both, visit};
    use crate::life::made::tests::in_order;
    use crate::life::made::Draft;
    use crate::life::person::Role;
    use crate::world::block::STONE;

    fn at(p: &Placed, (x, y, z): (i32, i32, i32)) -> Vec3 {
        let (a, b) = p.stand.point(x as f32 + 0.5, z as f32 + 0.5);
        Vec3::new(a, (p.stand.y + y) as f32, b)
    }
    /// Somewhere in the house on the first floor down: with room for somebody, or in the middle of a wall.
    fn somewhere(p: &Placed, room: bool) -> Vec3 {
        let (w, d) = (p.stand.w, p.stand.d);
        (3..d - 3).flat_map(|z| (3..w - 3).map(move |x| (x, -6, z))).map(|c| at(p, c)).find(|v| has_room(p, *v, 2) == room && has_room(p, *v, 1) == room).expect("there is such a place")
    }
    fn a_head(st: &mut Stage, l: Place) -> Id {
        let culture = st.soc.land.towns[l.0 as usize].culture;
        let id = st.soc.make_android(&Draft::new(Class::Basic, Role::Servant, l.0, culture), [0.0, 70.0, 0.0]);
        let who = st.soc.mortals(l.0 as usize).find(|i| { let q = st.soc.p(*i); *i > PLAYER && q.adult(&st.soc.clock) && q.home.is_some() && q.role != Role::Stock }).expect("somebody with a door of their own");
        st.soc.give_android(id, who);
        for q in Seat::LIMBS.into_iter().chain([Seat::Torso]) { st.soc.p_mut(id).droid.as_mut().expect("made").take(q); }
        st.refit(id);
        id
    }
    /// The house has been drawn otherwise since this world was put away. Whoever has room where they are stays there; whoever stands where there is a wall now stands before the door; a head stays in its rack, or is
    /// in another of the same sort if that one is gone; and whatever lay in the wall lies on the pavement.
    #[test]
    fn when_a_works_is_drawn_anew_nobody_is_in_a_wall_and_nothing_is_lost() {
        let (mut st, _, l) = visit();
        let p = st.soc.land.raise(l.0, l.1);
        let (free, wall) = (somewhere(&p, true), somewhere(&p, false));
        let two: Vec<Id> = st.soc.people.iter().skip(2).filter(|q| q.alive() && q.droid.is_none() && q.town == l.0).map(|q| q.id).take(2).collect();
        for (i, v) in [(two[0], free), (two[1], wall)] { st.soc.p_mut(i).at = v.into(); }
        // ---- two heads: one in a rack that is there, one in a rack that nobody knows any more
        let heads = [a_head(&mut st, l), a_head(&mut st, l)];
        let racks: Vec<berths::Place> = berths::in_house(&p, l.1).into_iter().filter(|k| k.kind == p::HEAD_SHELF).collect();
        let taken: FxHashSet<(u32, u8)> = st.soc.people.iter().skip(1).filter_map(|q| match q.droid.as_ref()?.berth { Berth::Set(a, b) => Some((a, b)), _ => None }).collect();
        let mine = racks.iter().find(|k| !taken.contains(&(k.prop, k.place))).map(|k| (k.prop, k.place, Vec3::from(k.at))).expect("a rack with a place in it");
        for (i, k) in [(heads[0], (mine.0, mine.1)), (heads[1], (3, 0))] {
            st.put_android(i, Berth::Set(k.0, k.1), mine.2);
            st.soc.p_mut(i).perch_mut().kind = Some(p::HEAD_SHELF);
        }
        // ---- two things: one on the floor, one in the wall
        let n = st.things.len();
        for (i, v) in [(1, free), (2, wall)] { st.things.push(Thing { id: 900_000 + i, stack: Stack::new(goods(p::CHAIR), 1), pos: v, vel: Vec3::ZERO, age: 0.0, rest: false, yaw: 0.0, turn: None, spin: Vec3::ZERO, still: 0.0 }); }
        st.the_works_are_drawn_anew(vec![]);
        let before = |v: Vec3| !inside(&p, v.x, v.z) && { let (_, z) = p.stand.uncell(v.x.floor() as i32, v.z.floor() as i32); (-8..0).contains(&z) };
        assert_eq!(Vec3::from(st.soc.p(two[0]).at), free, "whoever has room stays");
        assert!(before(Vec3::from(st.soc.p(two[1]).at)), "whoever was in the wall is before the door: {:?}", st.soc.p(two[1]).at);
        assert_eq!(st.things.len(), n + 2);
        let thing = |i: u32| st.things.iter().find(|t| t.id == 900_000 + i).expect("it is there").pos;
        assert!(thing(1) == free && before(thing(2)), "{:?} {:?}", thing(1), thing(2));
        let berth = |i: Id| st.soc.p(i).droid.as_ref().unwrap().berth;
        assert_eq!(berth(heads[0]), Berth::Set(mine.0, mine.1));
        let Berth::Set(a, b) = berth(heads[1]) else { panic!("the other head is in no rack: {:?}", berth(heads[1])) };
        assert!(racks.iter().any(|k| (k.prop, k.place) == (a, b)) && (a, b) != (mine.0, mine.1), "it is in another rack of the same sort");
        in_order(&st.soc);
    }
    /// The first time: heads go into the racks from the door on, whoever was in the yard is before it, and whatever was there is there still.
    #[test]
    fn when_a_yard_becomes_a_works_everybody_is_somewhere() {
        let (mut st, _, l) = visit();
        let p = st.soc.land.raise(l.0, l.1);
        let mid = at(&p, (p.stand.w / 2, 1, p.stand.d / 2));
        let who = st.soc.people.iter().skip(2).find(|q| q.alive() && q.droid.is_none() && q.town == l.0).expect("somebody").id;
        st.soc.p_mut(who).at = mid.into();
        let head = a_head(&mut st, l);
        st.put_android(head, Berth::Set(3, 0), mid);
        let (n, folk) = (st.things.len(), st.soc.people.iter().filter(|q| q.alive()).count());
        st.things.push(Thing { id: 900_001, stack: Stack::new(goods(p::CHAIR), 1), pos: mid, vel: Vec3::ZERO, age: 0.0, rest: false, yaw: 0.0, turn: None, spin: Vec3::ZERO, still: 0.0 });
        let bought = Prop { id: 77, kind: p::CHAIR, pos: mid.into(), yaw: 0.0, culture: 2, tier: 2, seed: 1, fill: 1.0, owner: 5 };
        st.the_yards_are_works(vec![bought]);
        assert!(!inside(&p, st.soc.p(who).at[0], st.soc.p(who).at[2]));
        assert_eq!((st.things.len(), st.soc.people.iter().filter(|q| q.alive()).count()), (n + 2, folk));
        assert!(st.things.iter().skip(n).all(|t| !inside(&p, t.pos.x, t.pos.z)));
        let racks = berths::in_house(&p, l.1);
        let Some(Berth::Set(a, b)) = st.soc.p(head).droid.as_ref().map(|d| d.berth) else { panic!("the head is in no rack") };
        assert!(racks.iter().any(|k| (k.prop, k.place, k.kind) == (a, b, p::HEAD_SHELF)));
        in_order(&st.soc);
    }
    /// A world out of a folder, as somebody has it at home (`OLD=/a/copy/of/it`, for it is written to). It opens; nobody in a works stands in a wall; every head in a rack is in one that is there, and no two of them in the
    /// same place of it; every works is sound, goes on for half an hour, and is sound still. Then it is put away; and when it is opened once more everybody and everything is where it was.
    #[test]
    #[ignore = "wants a world: OLD=/a/copy/of/its/folder"]
    fn a_world_out_of_a_folder() {
        use crate::save::{copy, Keeper};
        use crate::world::{chunk::Store, map::Map};
        let Ok(dir) = std::env::var("OLD") else { return };
        let open = || {
            let mut k = Keeper::new(&dir);
            let card = k.card().expect("its label");
            let land = Arc::new(k.land(Arc::new(Map::of(card.seed, card.version)), &|_, _| {}).expect("its land"));
            let st = k.open(land, Arc::<Store>::default()).expect("it opens");
            (k, st, card)
        };
        // (whoever is alive and where, by their number; and what lies about)
        let all = |st: &Stage| -> (Vec<(Id, Option<Berth>, [i32; 3])>, Vec<(u32, u16, u16, [i32; 3])>, usize) {
            let round = |v: [f32; 3]| v.map(|v| (v * 10.0).round() as i32);
            (st.soc.people.iter().skip(1).filter(|q| q.alive()).map(|q| (q.id, q.droid.as_ref().map(|d| d.berth), round(q.at))).collect(), st.things.iter().map(|t| (t.id, t.stack.id, t.stack.n, round(t.pos.into()))).collect(), st.chests.len())
        };
        let looked_at = |st: &mut Stage, when: &str| {
            let mut bad = vec![];
            let mut seen = FxHashSet::default();
            for (l, p) in works(&st.soc.land.clone()) {
                let places = berths::in_house(&p, l.1);
                let benches: Vec<Vec3> = st.soc.land.towns[l.0 as usize].lots[l.1 as usize].spots.iter().map(|b| Vec3::from(b.at)).collect();
                let (mut racks, mut line, mut free) = (0, 0, 0);
                for q in st.soc.people.iter().skip(1).filter(|q| q.alive() && inside(&p, q.at[0], q.at[2])) {
                    match q.droid.as_ref().map(|d| d.berth) {
                        Some(Berth::Set(a, b)) => { racks += 1; if !places.iter().any(|k| (k.prop, k.place) == (a, b)) { bad.push(format!("{} is in no rack that is there", q.name())); } if !seen.insert((a, b)) { bad.push(format!("{} is where somebody else is", q.name())); } }
                        Some(Berth::Line(..)) => line += 1,
                        // (while nobody looks on, whoever is at a bench is written down as being where the bench is, and whoever is on the way as being somewhere on the straight line there)
                        Some(Berth::Free) | None => { free += 1; let goes = st.soc.errands[q.id as usize].as_ref().is_some_and(|e| st.soc.clock.t <= e.arrive); if !goes && !has_room(&p, Vec3::from(q.at), 1) && !benches.iter().any(|b| b.distance(Vec3::from(q.at)) < 0.8) { bad.push(format!("{} stands in a wall, at {:?}", q.name(), q.at)); } }
                        _ => {}
                    }
                }
                for t in st.things.iter().filter(|t| inside(&p, t.pos.x, t.pos.z)) { if !has_room(&p, t.pos, 1) { bad.push(format!("a thing lies in a wall, at {:?}", t.pos)); } }
                if let Some(g) = st.soc.plan_at(l) { if let Some(m) = st.soc.works.mills.at(l) { if let Err(e) = m.sound(&g) { bad.push(format!("the works of {l:?}: {e}")); } } }
                println!("{when}: the works of {:?}: {racks} in racks, {line} on the Line, {free} on their feet", st.soc.land.history.places[l.0 as usize].name);
            }
            assert!(bad.is_empty(), "{when}, {} things are wrong:\n  {}", bad.len(), bad.into_iter().take(40).collect::<Vec<_>>().join("\n  "));
        };
        let (mut k, mut st, card) = open();
        let first = all(&st);
        println!("{}: {} alive, {} things, {} boxes", card.name, first.0.len(), first.1.len(), first.2);
        looked_at(&mut st, "opened");
        let t = st.soc.clock.t;
        st.soc.advance(t + 30.0);
        looked_at(&mut st, "half an hour later");
        k.write(&copy(&st, &card.name, card.lore)).expect("it is put away");
        let (a, mills) = (all(&st), st.soc.works.mills.clone());
        drop(st);
        let (_, mut again, _) = open();
        let b = all(&again);
        let other: Vec<_> = a.0.iter().zip(&b.0).filter(|(a, b)| a.0 != b.0 || a.1 != b.1).take(5).collect();
        assert!(a.0.len() == b.0.len() && other.is_empty(), "{} and {}: {other:?}", a.0.len(), b.0.len());
        assert_eq!((a.1, a.2), (b.1, b.2));
        assert!(mills == again.soc.works.mills, "every works is where it was in its work");
        looked_at(&mut again, "opened once more");
    }
    /// The ground itself: a stone in the middle of the shaft is not there any more, the house's own furniture is that of today, and whatever somebody else had put there is handed back.
    #[test]
    fn the_ground_under_a_works_is_as_it_is_drawn_today() {
        let (s, _, l) = both();
        let p = s.land.raise(l.0, l.1);
        let g = at(&p, (p.stand.w / 2, -10, p.stand.d / 2));
        let (x, y, z) = (g.x.floor() as i32, g.y as i32, g.z.floor() as i32);
        let fresh = || { let (cx, cz) = (x >> 5, z >> 5); let mut c = Column::empty(cx, cz); works(&s.land).iter().filter(|q| q.1.touches(cx, cz)).for_each(|q| q.1.stamp(&mut c)); c };
        let (was, mut c) = (fresh(), fresh());
        let own = c.props.len();
        c.set(x & 31, y, z & 31, STONE);
        c.props.push(Prop { id: 77, kind: p::CHAIR, pos: [g.x, g.y, g.z], yaw: 0.0, culture: 2, tier: 2, seed: 1, fill: 1.0, owner: 5 });
        let back = Over::new(&s.land).over(&mut c);
        assert_eq!((back.len(), back[0].id, c.props.len()), (1, 77, own));
        for y in 0..crate::world::chunk::HEIGHT { for z in 0..32 { for x in 0..32 { assert_eq!(c.get(x, y, z), was.get(x, y, z), "at {x} {y} {z}"); } } }
    }
}
