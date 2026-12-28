//! The same business in sight: a hand on the thing at the counter, what stands in the racks, a lid lifted where
//! nobody has been for a long time, and somebody with a stick behind a cow that would rather not.

use super::arms::Why;
use super::armoury::{christen, christen_all, Lies};
use super::beast::{self, Urge};
use super::hands::{Box_, Then};
use super::item::*;
use super::live::*;
use super::person::{Id, *};
use super::stage::*;
use super::talk::{Say, Topic};
use crate::anim::clip::Act;
use crate::anim::wield::Do;
use crate::rng::{hash, hash01};
use crate::world::props::{p, Prop};
use crate::world::wonders::Sight;
use glam::{Affine3A, Mat3, Quat, Vec3};

type Cell = (i32, i32, i32);

/// How many weapons can be seen in or on such a piece of furniture.
pub fn room_for(kind: u16) -> usize {
    match kind {
        p::WEAPON_RACK | p::GOAD_RAIL => 5,
        p::DISPLAY_CASE => 2,
        p::STAR_NEST | p::BIER => 1,
        _ => 0,
    }
}
/// Is it short enough to lie under glass?
fn under_glass(c: Class) -> bool {
    use Class::*;
    matches!(c, Pistol | Revolver | Ray | Knife | Cleaver | Scalpel | Hatchet | Baton | Stick | Whip | Curved | Smg | Cudgel)
}

/// Which weapon has which place on which of these pieces of furniture, those nearest the door first. Each has a place
/// it would rather have, so that when one is sold its pegs are bare and the others stay where they are.
fn places(on: &[u16], v: &[Piece]) -> Vec<Vec<(u8, Piece)>> {
    let mut free: Vec<(usize, u8)> = on.iter().enumerate().flat_map(|(k, kind)| (0..room_for(*kind) as u8).map(move |n| (k, n))).collect();
    let mut out = vec![vec![]; on.len()];
    let mut v = v.to_vec();
    v.sort_by_key(|q| hash(q.seed as u64, &[q.class as i64]));
    for q in v {
        let likes = |(k, n): &(usize, u8)| {
            let glass = on[*k] == p::DISPLAY_CASE;
            let eye = if *n < 3 { 0.7 } else { 0.0 } + if glass { 0.4 } else { 0.0 } - *k as f32 * 0.09;
            (!glass || under_glass(q.class)).then(|| eye + hash01(q.seed as u64, &[*k as i64, *n as i64]) * 0.8)
        };
        let Some((i, _)) = free.iter().enumerate().filter_map(|(i, f)| Some((i, likes(f)?))).max_by(|a, b| a.1.total_cmp(&b.1)) else { continue };
        let (k, n) = free.remove(i);
        out[k].push((n, q));
    }
    out.iter_mut().for_each(|v: &mut Vec<(u8, Piece)>| v.sort_by_key(|q| q.0));
    out
}

/// How weapons lie, hang or lean on a piece of furniture that shows them, by the place each has on it: from texels of
/// the weapon to metres of the piece, which stands on y = 0 about its own middle with the wall behind it at +z. What
/// has no room there has none. (The numbers are the furniture's: `props!`, and `goods::found`.)
pub fn laid_out(kind: u16, v: &[(u8, Piece)]) -> Vec<Option<Affine3A>> {
    const M: f32 = 1.0 / 48.0;
    const T: f32 = 1.0 / 32.0;
    v.iter()
        .map(|(n, q)| {
            let n = *n as usize;
            let f = q.frame();
            let (lo, hi) = (f.lo * M, f.hi * M);
            let size = hi - lo;
            if !(size.min_element() >= 0.0 && size.max_element() < 9.0) {
                // (nothing to be seen of it, so nothing to hang up)
                return None;
            }
            // a bow is as long as it is tall; everything else that is fired is as long as it points
            let tall = !q.class.flies() || size.y > size.z;
            let long = if tall { size.y } else { size.z };
            // which way its own axes go, and then by where its box ends up it is put where it belongs
            let turned = |x: Vec3, y: Vec3, z: Vec3| Affine3A::from_mat3(Mat3::from_cols(x, y, z));
            let boxed = |a: &Affine3A| (0..8).fold((Vec3::splat(9.0), Vec3::splat(-9.0)), |b, i| { let c = a.transform_point3(Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z })); (b.0.min(c), b.1.max(c)) });
            let set = |a: Affine3A, to: &dyn Fn(Vec3, Vec3) -> Vec3| { let (l, h) = boxed(&a); Affine3A::from_translation(to(l, h)) * a * Affine3A::from_scale(Vec3::splat(M)) };
            // seen from the front its nose is on the right: flat against the wall, and flat on a table
            let on_wall = || if tall { turned(Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y) } else { turned(Vec3::NEG_Z, Vec3::Y, Vec3::X) };
            let flat = |deg: f32| Affine3A::from_rotation_y(deg.to_radians()) * if tall { turned(Vec3::Y, Vec3::NEG_X, Vec3::Z) } else { turned(Vec3::Y, Vec3::Z, Vec3::X) };
            let askew = (q.seed % 17) as f32 - 8.0;
            match kind {
                // the tall ones and the wide ones lean at the ends of it, on the floor
                p::WEAPON_RACK if long > 1.42 || size.x > 0.34 || tall && q.class.flies() => {
                    let x = [-13.0, 13.0, -9.5, 9.5, 0.0][n % 5] * T;
                    let up = if tall { turned(Vec3::NEG_Z, Vec3::Y, Vec3::X) } else { turned(Vec3::NEG_X, Vec3::NEG_Z, Vec3::NEG_Y) };
                    let lean = Affine3A::from_rotation_x((3.0 / long.max(0.6)).to_radians() * 1.6);
                    Some(set(lean * up, &|l, h| Vec3::new(x - (l.x + h.x) * 0.5, 0.004 - l.y, -4.6 * T - h.z)))
                }
                p::WEAPON_RACK => {
                    // on the pegs, five rows of two, the ones at eye level first
                    const PEGS: [f32; 5] = [31.1, 16.1, 38.6, 23.6, 8.6];
                    let side = if n % 2 == 0 { -7.0 } else { 7.0 };
                    let (x, y) = (if long < 0.62 { side * T } else { 0.0 }, PEGS[n % 5] * T);
                    let a = on_wall();
                    // what rests on the peg is the barrel, or the back of the blade, and not the end of the magazine
                    let under = if tall { None } else { Some(f.at.muzzle.y * M - 0.018) };
                    Some(set(a, &|l, h| Vec3::new(x - (l.x + h.x) * 0.5, (y - under.unwrap_or(l.y)).max(0.012 - l.y), -1.9 * T - h.z)))
                }
                p::DISPLAY_CASE if long < 0.89 && size.x < 0.18 && if tall { size.z } else { size.y } < 0.44 => {
                    let (y, z, turn) = if n == 0 { (18.75, -4.2, askew * 0.4) } else { (25.55, 1.0, askew * 0.25) };
                    Some(set(flat(turn), &|l, h| Vec3::new(-(l.x + h.x) * 0.5, y * T - l.y, z * T - (l.z + h.z) * 0.5)))
                }
                p::STAR_NEST => {
                    let a = Affine3A::from_rotation_z((4.0 + askew * 0.3).to_radians()) * flat(askew * 2.2);
                    Some(set(a, &|l, h| Vec3::new(-(l.x + h.x) * 0.5, 2.2 * T - l.y, -(l.z + h.z) * 0.5)))
                }
                p::BIER => Some(set(flat(0.0), &|l, h| Vec3::new(-(l.x + h.x) * 0.5, 21.12 * T - l.y, -0.8 * T - (l.z + h.z) * 0.5))),
                p::GOAD_RAIL => {
                    // by the butt, nose down, one to a hook
                    let x = (-14.0 + 7.0 * n as f32) * T;
                    let a = if tall { turned(Vec3::Z, Vec3::NEG_Y, Vec3::X) } else { turned(Vec3::Z, Vec3::X, Vec3::Y) };
                    Some(set(a, &|l, h| Vec3::new(x - (l.x + h.x) * 0.5, (36.0 * T).max(h.y - l.y + 0.03) - h.y, -0.4 * T - h.z)))
                }
                _ => None,
            }
        })
        .collect()
}
/// Things out in the country that were there before anybody, and can be opened.
fn found_there(kind: u16) -> bool {
    matches!(kind, p::STAR_NEST | p::STAR_POD | p::STRONGBOX)
}

impl Stage {
    // ------------------------------------------------------------- at the counter

    /// Somebody is at the counter about a weapon. The bargain is the one they would have struck out of sight
    /// (`Society::deal_in_arms`), and is struck at once; what one sees is what comes of it: the old one held out, the
    /// new one turned over and put away. True when there is no more to it.
    pub(super) fn haggle(&mut self, a: &mut Live, l: (u16, u16), dt: f32) -> bool {
        if a.t - dt > 0.0 {
            if a.t > 1.8 {
                a.act = Act::None;
            }
            return a.t > 1.8;
        }
        if self.goal_of(a.id) == Some(super::mind::Goal::Refit) {
            return self.over_a_part(a, l, dt);
        }
        if a.wield.piece.is_some() {
            // nobody lays a hand on what is in the window with a rifle under their arm
            a.wield.stow();
            a.t = 0.0;
            return false;
        }
        let want = self.soc.p(a.id).lore.lack.map(|k| k.why);
        let Some(b) = self.soc.deal_in_arms(a.id, l) else {
            // nothing here for them, or nothing they could pay for
            a.act = if a.rng.chance(0.5) { Act::Shrug } else { Act::ScratchHead };
            return false;
        };
        let served = b.keeper != 0 && self.shade(b.keeper).is_some_and(|s| (s.pos - a.pos).length() < 5.0);
        if let Some(s) = self.shade(b.keeper).copied().filter(|_| served) {
            a.yaw = yaw_of(s.pos - a.pos);
            a.focus = Focus { at: s.eye, who: b.keeper, pull: 1.2, until: self.time + 3.0 };
        }
        let mut next = vec![];
        if let Some((s, q)) = b.sold.as_ref().and_then(|s| Some((s, s.piece?))) {
            if want == Some(Why::Rid) {
                self.utter(a, b.keeper, &Topic::Arms(Say::Offer, s.name()));
            }
            next.push(Step::Try { piece: q, load: s.data as u16, theirs: false });
        }
        if let Some((s, q)) = b.bought.as_ref().and_then(|s| Some((s, s.piece?))) {
            self.utter(a, b.keeper, &Topic::Arms(Say::Want, s.name()));
            if served {
                self.mail.push((b.keeper, Msg::Say { from: a.id, topic: Topic::Price(s.name(), b.bill.max(0.0)), secs: 2.4 }));
            }
            next.push(Step::Try { piece: q, load: s.data as u16, theirs: true });
        } else if let Some(s) = b.rounds.as_ref().filter(|_| a.say.is_none()) {
            self.utter(a, b.keeper, &Topic::Order(some(s.n, s.def().name)));
            next.push(Step::Do { act: Act::PickUp, secs: 1.2, at: None });
        }
        // (this step comes off the front when it is done: the others wait behind it)
        for s in next.into_iter().rev() {
            a.plan.insert(1.min(a.plan.len()), s);
        }
        a.act = Act::Point;
        true
    }

    /// Hold a weapon out to whoever is behind the counter, for the last time; or take in both hands the one that is
    /// theirs now, and look at it from every side. True when it has been handed over, or put away.
    pub(super) fn change_hands(&mut self, a: &mut Live, q: Piece, load: u16, theirs: bool, dt: f32) -> bool {
        if a.t - dt <= 0.0 {
            a.act = Act::None;
            a.sub = 0.0;
            a.wield.manner = (a.id.wrapping_mul(0x9E37_79B9) >> 24) as u8;
            a.wield.take(q, load, 1.4);
            a.hold = [0, id_of(q.class)];
            self.events.push(Event::Sound { name: "arm.draw", at: a.pos + Vec3::Y, loud: 0.4 });
            return false;
        }
        a.calm = 0.0;
        if a.wield.piece != Some(q) || a.t > 14.0 {
            return true;
        }
        if a.sub == 0.0 {
            if a.wield.what == Do::Ready {
                a.sub = 1.0;
                a.t = dt * 2.0;
                let f = q.facts();
                let puzzled = theirs && self.soc.p(a.id).know(&f) < 0.25;
                a.wield.begin(if !theirs { Do::Offer } else if puzzled { Do::Puzzle } else { Do::Admire }, 0.0);
            }
            return false;
        }
        if !theirs {
            if a.t < 1.6 {
                return false;
            }
            // (it is on the other side of the counter now)
            let manner = std::mem::take(&mut a.wield).manner;
            a.wield.manner = manner;
            a.hold = [0; 2];
            self.events.push(Event::Sound { name: "coin", at: a.pos + Vec3::Y, loud: 0.4 });
            self.rings_up(a.pos);
            return true;
        }
        let f = q.facts();
        let now = self.soc.clock.t;
        let long = 3.0 + 3.2 * self.soc.p_mut(a.id).fancy(&f, now).max(0.0);
        if a.t < long {
            return self.turn_over(a, f32::MAX, dt);
        }
        if a.say.is_none() {
            self.utter(a, 0, &Topic::Arms(Say::Mine, f.name.clone()));
        }
        a.feel("joy", 0.2);
        self.events.push(Event::Sound { name: "coin", at: a.pos + Vec3::Y, loud: 0.4 });
        self.rings_up(a.pos);
        a.wield.stow();
        true
    }

    // ------------------------------------------------------------- what there is to be seen, and to be opened

    /// Whatever holds weapons for everybody to see, within so far of a point, and which of them are in it: the ones that
    /// are really there, in the order of the shelves, and none of them in two places at once.
    pub fn on_show(&self, near: Vec3, r: f32) -> Vec<(Prop, Vec<(u8, Piece)>)> {
        let mut out: Vec<(Prop, Vec<(u8, Piece)>)> = vec![];
        let mut done: Vec<(u16, u16)> = vec![];
        for q in self.about(near, r, 12.0, |q| room_for(q.kind) > 0) {
            let Some(l) = self.soc.land.lot_at(q.pos[0] as i32, q.pos[2] as i32) else {
                let c = cell(&q);
                let v: Vec<Piece> = self.in_box(Box_::Chest(c.0, c.1, c.2)).iter().filter_map(|s| s.piece).collect();
                let v = places(&[q.kind], &v).pop().unwrap_or_default();
                out.push((q, v));
                continue;
            };
            if done.contains(&l) {
                continue;
            }
            done.push(l);
            // every rack in the house, in the same order whoever is looking and from wherever
            let s = &self.soc.land.towns[l.0 as usize].lots[l.1 as usize].stand;
            let (w, d) = s.span();
            let mid = Vec3::new(s.x as f32 + w as f32 * 0.5, near.y, s.z as f32 + d as f32 * 0.5);
            let mut racks = self.about(mid, (w as f32).hypot(d as f32) * 0.5 + 1.0, 40.0, |q| room_for(q.kind) > 0 && self.soc.land.lot_at(q.pos[0] as i32, q.pos[2] as i32) == Some(l));
            let door = Vec3::from(self.soc.entry(l));
            racks.sort_by_key(|q| ((Vec3::from(q.pos) - door).length() as i32 / 3, q.id));
            let v: Vec<Piece> = self.in_box(Box_::Lot(l.0, l.1)).iter().filter_map(|s| s.piece).collect();
            let on = places(&racks.iter().map(|q| q.kind).collect::<Vec<_>>(), &v);
            out.extend(racks.into_iter().zip(on).filter(|(q, _)| (Vec3::from(q.pos) - near).length() < r));
        }
        out
    }
    /// Which of the weapons on a piece of furniture somebody means who points there.
    pub fn pointed_at(&self, q: &Prop, at: Vec3) -> Option<Piece> {
        if room_for(q.kind) == 0 {
            return None;
        }
        let v = self.on_show(q.pos.into(), 0.4).into_iter().find(|x| x.0.id == q.id)?.1;
        let to = Quat::from_rotation_y(-q.yaw) * (at - Vec3::from(q.pos));
        let near = |m: Affine3A, w: &Piece| {
            let (f, own) = (w.frame(), m.inverse().transform_point3(to));
            (own - own.clamp(f.lo, f.hi)).length() / 48.0
        };
        laid_out(q.kind, &v).into_iter().zip(&v).filter_map(|(m, (_, w))| Some((near(m?, w), *w))).filter(|d| d.0 < 0.35).min_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.1)
    }
    /// Off the pegs with it, and into the bag. If it is somebody's, that is what it looks like.
    pub(super) fn off_the_wall(&mut self, q: &Prop, w: &Piece) -> Then {
        let b = match self.soc.land.lot_at(q.pos[0] as i32, q.pos[2] as i32) {
            Some((t, l)) => Box_::Lot(t, l),
            None => { let c = cell(q); Box_::Chest(c.0, c.1, c.2) }
        };
        let Some(from) = self.open_box(b).slots.iter().position(|s| s.as_ref().is_some_and(|s| s.piece == Some(*w))) else { return Then::Nothing };
        let Some(to) = self.me().bag.slots.iter().position(|s| s.is_none()) else { return Then::Say("There is no room for it.".into()) };
        self.shift((b, from), (Box_::Me, to), 1);
        self.events.push(Event::Sound { name: "arm.draw", at: q.pos.into(), loud: 0.5 });
        Then::Nothing
    }
    /// Would it be theft?
    pub(super) fn kept_by(&self, q: &Prop) -> Id {
        self.soc.land.lot_at(q.pos[0] as i32, q.pos[2] as i32).map_or(0, |(t, l)| self.belongs(Box_::Lot(t, l)))
    }
    /// What is in a box, for whoever only looks: nothing is opened by it.
    pub fn in_box(&self, b: Box_) -> Vec<Stack> {
        match b {
            Box_::Lot(t, l) => match self.soc.lots.get(&(t, l)) {
                Some(f) => f.stock.iter().cloned().collect(),
                None => self.soc.left_behind((t, l)),
            },
            Box_::Chest(x, y, z) => match self.chests.get(&(x, y, z)) {
                Some(b) => b.iter().cloned().collect(),
                None => self.unopened((x, y, z)).0,
            },
            _ => vec![],
        }
    }
    /// What there is in something that stands out in the country, before anybody has lifted the lid; and at which of the
    /// sights that is, if it is the first thing one comes to there.
    pub(super) fn unopened(&self, c: Cell) -> (Vec<Stack>, Option<u32>) {
        let there = self.store.col(c.0 >> 5, c.2 >> 5).and_then(|col| col.read().props.iter().find(|q| found_there(q.kind) && q.id >> 31 == 0 && cell(q) == c).cloned());
        let Some(q) = there else { return (vec![], None) };
        let m = &self.soc.land.map;
        match m.sight_no(c.0, c.2, 6).filter(|i| matches!(m.wonders[*i].kind, Sight::Crater | Sight::Carcass)) {
            Some(w) => {
                let k = m.wonders[w].holders(m.seed as u32).iter().position(|h| (h.x, h.z) == (c.0, c.2)).unwrap_or(9);
                (self.soc.out_there(w, k), (k == 0).then_some(w as u32))
            }
            None if q.kind == p::STRONGBOX => (self.soc.in_a_wreck(c), None),
            None => (vec![], None),
        }
    }
    /// The lid is lifted: from now on what is in there is what is in there.
    pub(super) fn first_look(&mut self, c: Cell) {
        if self.chests.contains_key(&c) {
            return;
        }
        let (v, sight) = self.unopened(c);
        if let Some(w) = sight {
            self.soc.tales.iter_mut().filter(|t| t.at == Lies::Sight(w)).for_each(|t| t.at = Lies::Abroad);
        }
        let mut b = Bag::sized(27);
        for s in v {
            let _ = b.add(s);
        }
        self.chests.insert(c, b);
    }

    // ------------------------------------------------------------- worlds from before

    /// Every weapon in a world that was put away before weapons were anything in particular, wherever it is.
    pub fn name_the_arms(&mut self) {
        self.soc.name_the_arms();
        let seed = self.soc.seed;
        // (a chest is by whoever lives there; what lies in the road might be anybody's)
        let whose = |s: &super::society::Society, x: f32, z: f32| s.land.map_at(x as i32, z as i32).map_or(0, |t| t.culture);
        let mut cells: Vec<Cell> = self.chests.keys().copied().collect();
        cells.sort_unstable();
        for c in cells {
            let culture = whose(&self.soc, c.0 as f32, c.2 as f32);
            christen_all(self.chests.get_mut(&c).expect("one of the keys"), culture, 1, hash(seed, &[c.0 as i64, c.1 as i64, c.2 as i64]));
        }
        for k in 0..self.things.len() {
            let (at, id) = (self.things[k].pos, self.things[k].id);
            let culture = whose(&self.soc, at.x, at.z);
            christen(&mut self.things[k].stack, culture, 1, hash(seed, &[id as i64, 0x7417]));
        }
        let mut carts: Vec<Id> = self.soc.fleet.all.keys().copied().collect();
        carts.sort_unstable();
        for id in carts {
            let Some(v) = self.soc.fleet.get_mut(id) else { continue };
            christen_all(&mut v.cargo, v.culture, 1, hash(seed, &[id as i64, 0xCA27]));
        }
    }
    /// Settle where the famous ones are. Whatever lies in a box that has been opened already is put into it now.
    pub fn spread_tales(&mut self) {
        self.soc.spread_tales();
        let m = self.soc.land.map.clone();
        for k in 0..self.soc.tales.len() {
            let Lies::Sight(w) = self.soc.tales[k].at else { continue };
            let Some(h) = m.wonders.get(w as usize).and_then(|w| w.holders(m.seed as u32).first().copied()) else { continue };
            if let (Some(b), Some(s)) = (self.chests.get_mut(&(h.x, h.y, h.z)), self.soc.famous(self.soc.tales[k].story)) {
                let _ = b.add(s);
                self.soc.tales[k].at = Lies::Abroad;
            }
        }
    }

    // ------------------------------------------------------------- behind cattle

    /// Somebody at work among animals, with a stick of some sort: now and then one of the animals is somewhere it ought
    /// not to be. True if they have thought of something to do about it.
    pub(super) fn mind_the_herd(&mut self, a: &mut Live) -> bool {
        if a.sub > 0.0 || !a.rng.chance(0.35) || a.wield.busy() {
            return false;
        }
        let q = self.soc.p(a.id);
        if !matches!(q.role, Role::Farmer | Role::Herder) || !q.adult(&self.soc.clock) {
            return false;
        }
        let Some(l) = self.soc.errands[a.id as usize].as_ref().and_then(|e| e.lot) else { return false };
        let Some(slot) = q.bag.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.piece.is_some_and(|q| matches!(q.class, Class::Stick | Class::Prod | Class::Whip | Class::Cudgel)))) else { return false };
        let Some(pen) = self.pens.get(&l) else { return false };
        // the one that has strayed farthest, or whichever is chewing where it stands
        let v: Vec<(f32, Id)> = self.herd.iter().filter(|c| pen.contains(&c.id) && c.alive() && c.hitch == 0 && matches!(c.kind, beast::COW | beast::SHEEP | beast::GOAT | beast::PIG) && (c.pos - a.pos).length() < 30.0).map(|c| ((c.pos - c.home).length() / c.pen.max(1.0) + a.rng.f32() * 0.5, c.id)).collect();
        let Some((_, id)) = v.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)) else { return false };
        a.act = Act::None;
        a.tgt = None;
        a.sub = 0.0;
        a.t = 0.0;
        a.plan.push_front(Step::Goad { id, slot });
        true
    }
    /// Round behind it, and on. One that has got right out is touched with the stick, if there is current in that
    /// (`goad`); otherwise it is shown the stick, and that will do. True when it is on its way.
    pub(super) fn urge_on(&mut self, a: &mut Live, id: Id, slot: usize, dt: f32) -> (Vec3, bool) {
        let Some((pos, home, big, pen)) = self.beast(id).filter(|c| c.alive() && c.hitch == 0).map(|c| (c.pos, c.home, c.kind().size[2], c.pen)) else { return (Vec3::ZERO, true) };
        if a.t > 24.0 {
            a.wield.stow();
            return (Vec3::ZERO, true);
        }
        // (they are at it for as long as this takes: nobody puts the stick away on the way there)
        a.calm = 0.0;
        let way = Vec3::new(home.x - pos.x, 0.0, home.z - pos.z).normalize_or(dir_of(a.yaw));
        // (from behind, which is the end that is not looking where it is to go)
        let to = pos - way * (big * 0.5 + 1.0);
        let d = pos - a.pos;
        if a.wield.what == Do::Warn {
            self.turn(a, yaw_of(d), dt * 2.0);
            a.wield.at = Some(pos + Vec3::Y * 0.8);
            if a.wield.t < 0.5 || a.sub > 0.5 {
                return (Vec3::ZERO, a.sub > 0.5 && a.wield.t > 0.8);
            }
            a.sub = 1.0;
            let muscle = self.soc.p(a.id).muscle;
            let arm = self.arm_in_hand(a, muscle);
            let live = arm.how == How::Shock && a.wield.load > 0 && (pos - home).length() > pen;
            if live && self.goad(id, a.id, &arm, way) {
                a.wield.load -= 1;
                a.wield.shots += 1;
                self.tell_bag(a);
                self.events.push(Event::Sound { name: "arm.touch", at: pos + Vec3::Y, loud: 0.7 });
            } else {
                self.set_going(id);
                self.events.push(Event::Sound { name: if arm.how == How::Whip { "arm.lash" } else { "swish" }, at: pos + Vec3::Y, loud: 0.6 });
            }
            self.soc.p_mut(a.id).practise(Skill::Animals, 0.2);
            return (Vec3::ZERO, false);
        }
        if a.wield.piece.is_none() && d.length() < 7.0 {
            self.draw(a, slot);
        }
        if (to - a.pos).length() > 0.9 && d.length() > big * 0.5 + 0.7 || a.wield.piece.is_none() {
            return match self.go(a, to, 0.7, if d.length() > 9.0 { Pace::Brisk } else { Pace::Walk }, dt) {
                Reach::Going(v) => (v, false),
                Reach::There => (Vec3::ZERO, false),
                Reach::Cannot => (Vec3::ZERO, true),
            };
        }
        if a.wield.ready() {
            a.halt();
            a.sub = 0.0;
            a.wield.charge = 0.5;
            a.wield.begin(Do::Warn, 1.0);
            a.act = Act::None;
        }
        (Vec3::ZERO, false)
    }
    /// It has seen the stick. It knows what a stick is, and goes the way it is meant to, and the next one after it.
    fn set_going(&mut self, id: Id) {
        let Some((pos, kind)) = self.beast(id).map(|c| (c.pos, c.kind)) else { return };
        for c in self.herd.iter_mut().filter(|c| c.kind == kind && c.alive() && c.hitch == 0 && (c.pos - pos).length() < 5.0) {
            // (back to where they belong, and not all of them onto the same spot)
            let to = c.home + (c.pos - c.home) * 0.25 + dir_of(c.id as f32 * 2.4) * 1.5;
            (c.urge, c.t, c.goal) = (Urge::Roam, 0.0, Some(to));
            // (and it does not ask itself on the way whether it would not rather graze, `Stage::animal`)
            if c.pen > 0.0 {
                c.seek = 14.0;
            }
        }
    }
}

/// The square something stands on.
fn cell(q: &Prop) -> Cell {
    (q.pos[0].floor() as i32, q.pos[1].floor() as i32, q.pos[2].floor() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever stands in a rack stands on something, and whatever lies under glass is under the glass.
    #[test]
    fn everything_has_its_place() {
        let mut seen = 0;
        let mut d = bloom_arms::dice::Dice::new(5);
        for kind in [p::WEAPON_RACK, p::DISPLAY_CASE, p::STAR_NEST, p::BIER, p::GOAD_RAIL] {
            for round in 0..60 {
                let v: Vec<(u8, Piece)> = (0..room_for(kind)).filter(|n| (n + round) % 3 != 0 || room_for(kind) < 3).map(|n| {
                    let m = *d.pick(&Maker::ALL);
                    let m = match kind { p::STAR_NEST => Maker::Visitor, p::BIER => Maker::Elder, p::GOAD_RAIL => Maker::Husbandry, _ => m };
                    let c = d.pick(m.makes()).0;
                    let c = if kind == p::DISPLAY_CASE && !under_glass(c) { Class::Knife } else { c };
                    (n as u8, Piece::of_number(c, m, (n % 4) as u8, round as u64 * 10 + n as u64))
                }).collect();
                let at = laid_out(kind, &v);
                assert_eq!(at.len(), v.len());
                for ((_, q), at) in v.iter().zip(at) {
                    let f = q.frame();
                    let Some(at) = at else {
                        assert!(kind == p::DISPLAY_CASE || !(f.lo.x < f.hi.x), "a {} has no place on a {}", q.class.name(), crate::world::props::DEFS[kind as usize].name);
                        continue;
                    };
                    seen += 1;
                    let c: Vec<Vec3> = (0..8).map(|i| at.transform_point3(Vec3::new(if i & 1 == 0 { f.lo.x } else { f.hi.x }, if i & 2 == 0 { f.lo.y } else { f.hi.y }, if i & 4 == 0 { f.lo.z } else { f.hi.z }))).collect();
                    let (lo, hi) = c.iter().fold((Vec3::splat(9.0), Vec3::splat(-9.0)), |b, c| (b.0.min(*c), b.1.max(*c)));
                    assert!((at.matrix3.determinant() - 1.0 / 48f32.powi(3)).abs() < 1e-7, "turned inside out");
                    assert!(((hi - lo).max_element() - f.long()).abs() < f.long() * 0.35);
                    let name = format!("a {} by {:?} on a {}: {lo:.2} to {hi:.2}", q.class.name(), q.maker, crate::world::props::DEFS[kind as usize].name);
                    match kind {
                        p::WEAPON_RACK => assert!(lo.y > -0.02 && hi.z < -0.03 && lo.x > -1.3 && hi.x < 1.3, "{name}"),
                        p::DISPLAY_CASE => assert!(lo.x > -0.48 && hi.x < 0.48 && lo.y > 0.57 && hi.y < 1.0 && lo.z > -0.40 && hi.z < 0.32, "{name}"),
                        p::BIER => assert!(lo.y > 0.65 && lo.y < 0.68, "{name}"),
                        p::STAR_NEST => assert!(lo.y > 0.06 && lo.y < 0.08, "{name}"),
                        _ => assert!(lo.y > 0.0 && hi.y < 2.6 && hi.z < 0.0, "{name}"),
                    }
                }
            }
        }
        assert!(seen > 20, "{seen}");
    }

    /// One is sold, and hardly any of the others change places; and there is never one in two of them.
    #[test]
    fn the_others_stay_where_they_are() {
        let on = [p::WEAPON_RACK, p::DISPLAY_CASE, p::WEAPON_RACK, p::WEAPON_RACK];
        let all: Vec<Piece> = (0..13).map(|n| Piece::of_number([Class::Rifle, Class::Pistol, Class::Sword, Class::Knife][n % 4], Maker::Union, 1, n as u64)).collect();
        let flat = |v: &[Piece]| places(&on, v).into_iter().enumerate().flat_map(|(k, v)| v.into_iter().map(move |(n, q)| ((k, n), q.seed))).collect::<Vec<_>>();
        let was = flat(&all);
        assert_eq!(was.len(), all.len());
        assert!(places(&on, &all)[1].iter().all(|q| under_glass(q.1.class)));
        let mut moved = 0;
        for i in 0..all.len() {
            let mut v = all.clone();
            let gone = v.remove(i);
            let now = flat(&v);
            let mut spots: Vec<_> = now.iter().map(|q| q.0).collect();
            spots.sort_unstable();
            spots.dedup();
            assert!(spots.len() == v.len() && !now.iter().any(|q| q.1 == gone.seed));
            moved += now.iter().filter(|q| !was.contains(q)).count();
        }
        assert!(moved <= all.len() * 2, "{moved} of them moved when one was sold");
        // more than there is room for: some of them are in the back
        let many: Vec<Piece> = (0..60).map(|n| Piece::of_number(Class::Rifle, Maker::Union, 1, 100 + n)).collect();
        assert_eq!(flat(&many).len(), 15);
    }

    #[test]
    fn in_sight() {
        let mut st = super::super::handle::tests::room();
        off_the_pegs(&mut st);
        one_can_watch_them_do_it(&mut st);
        behind_a_cow(&mut st);
        and_all_the_way(&mut st);
    }

    /// Whoever points at one of three on a rack is told which it is, and has it in the bag a moment later. The others
    /// are still there.
    fn off_the_pegs(st: &mut Stage) {
        use super::super::handle::tests::{clear, stand};
        use super::super::hands::{Aim, Verb};
        let at = Vec3::new(4.5, 64.0, 3.0);
        let q = stand(st, p::WEAPON_RACK, at, 1.0);
        let c = cell(&q);
        let mut b = Bag::sized(27);
        let v: Vec<Piece> = [Class::Rifle, Class::Shotgun, Class::Carbine].iter().enumerate().map(|(i, c)| Piece::of_number(*c, Maker::Union, 2, 5 + i as u64)).collect();
        v.iter().for_each(|w| { let _ = b.add(Stack::armed(*w)); });
        st.chests.insert(c, b);
        let shown = st.on_show(at, 2.0).pop().expect("the rack").1;
        assert_eq!(shown.len(), 3);
        let m = laid_out(q.kind, &shown);
        for (k, (_, w)) in shown.iter().enumerate() {
            let f = w.frame();
            let mid = Vec3::from(q.pos) + Quat::from_rotation_y(q.yaw) * m[k].expect("a place").transform_point3((f.lo + f.hi) * 0.5);
            assert_eq!(st.pointed_at(&q, mid), Some(*w));
            let a = Aim::Prop { at: mid, prop: Box::new(q.clone()), dist: 1.0 };
            assert_eq!((st.verbs(&a)[0], st.label(&a).1), (Verb::Take, w.facts().name.clone()));
            st.enact(Verb::Take, &a);
            assert!(st.me().bag.iter().any(|s| s.piece == Some(*w)) && st.on_show(at, 2.0).pop().expect("the rack").1.len() == 2 - k);
        }
        assert_eq!(st.pointed_at(&q, at + Vec3::Y), None);
        clear(st);
        st.chests.clear();
    }

    /// Whoever comes in about a weapon while one is standing there looks at what there is, pays, has it in both hands
    /// and turns it over, and puts it away; and it is theirs.
    fn one_can_watch_them_do_it(st: &mut Stage) {
        use super::super::mind::{Errand, Goal};
        let l = { let mut v: Vec<_> = st.soc.lots.iter().filter(|(_, f)| f.trade == crate::civ::arch::ARMS && !f.staff.is_empty()).map(|x| *x.0).collect(); v.sort_unstable(); v[0] };
        let keeper = st.soc.lots[&l].staff[0];
        let clock = st.soc.clock;
        let id = st.soc.people.iter().skip(2).find(|p| p.alive() && !p.made() && p.adult(&clock) && p.id != keeper && p.role == Role::Farmer && !p.bag.iter().any(|s| s.piece.is_some()) && p.body.gait() > 0.9).expect("a farmer").id;
        let (new, old) = (Piece::of_number(Class::Shotgun, Maker::Hob, 2, 7), Piece { worn: 90, ..Piece::of_number(Class::Scatter, Maker::Hob, 0, 8) });
        let f = st.soc.lots.get_mut(&l).expect("the shop");
        f.stock.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.piece.is_some())).for_each(|s| *s = None);
        let _ = f.stock.add(Stack::armed(new));
        f.coins += 200.0;
        {
            let p = st.soc.p_mut(id);
            p.coins = 900.0;
            let _ = p.bag.add(Stack::armed(old));
            p.lore.lack = Some(super::super::arms::Lack { why: Why::Trade, want: 0.9, tried: 0 });
        }
        for (k, (who, at)) in [(keeper, Vec3::new(8.5, 64.0, 8.5)), (id, Vec3::new(8.5, 64.0, 10.4))].into_iter().enumerate() {
            st.soc.drop_errand(who);
            let now = clock.t;
            st.soc.errands[who as usize] = Some(Errand { goal: if k == 0 { Goal::Work } else { Goal::Arm }, lot: Some(l), spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 1e6, from: at.into(), to: at.into(), why: "a trial".into(), task: 0, haste: false });
            let mut a = Live::new(who, at, 0.0, 1.6, 3);
            a.arrived = true;
            a.plan = if k == 0 { std::iter::once(Step::Stay(Stay::Mill)).collect() } else { [Step::Haggle { lot: l }, Step::Stay(Stay::Mill)].into_iter().collect() };
            st.soc.live.insert(who);
            st.live.push(Some(Box::new(a)));
            st.at.insert(who, k);
        }
        let mut seen: Vec<(Do, Option<Class>)> = vec![];
        let mut said = 0;
        for i in 0..(20 * 45) {
            st.time += 0.05;
            st.sit_in(0.05);
            let a = st.get(id).expect("still there");
            let now = (a.wield.what, a.wield.piece.map(|q| q.class));
            if seen.last() != Some(&now) {
                seen.push(now);
            }
            said += (a.say.as_ref().is_some_and(|s| s.t < 0.06)) as i32;
            if i > 60 && !a.plan.iter().any(|s| matches!(s, Step::Haggle { .. } | Step::Try { .. })) && a.wield.piece.is_none() {
                break;
            }
        }
        eprintln!("{seen:?}, {said} things said");
        assert!(seen.contains(&(Do::Offer, Some(Class::Scatter))), "the old one goes over the counter: {seen:?}");
        assert!(seen.iter().any(|s| matches!(s.0, Do::Admire | Do::Puzzle) && s.1 == Some(Class::Shotgun)), "nobody buys what they have not had in their hands: {seen:?}");
        let a = st.get(id).expect("still there");
        assert!(a.wield.piece.is_none() && a.hold == [0; 2] && said > 0);
        let p = st.soc.p(id);
        let v: Vec<Class> = p.bag.iter().filter_map(|s| s.piece).map(|q| q.class).collect();
        assert!(v == [Class::Shotgun] && p.bag.count(SHELL) > 0 && p.lore.lack.is_none() && p.coins < 900.0, "{v:?}");
        assert!(st.soc.lots[&l].stock.iter().any(|s| s.piece.is_some_and(|q| q.class == Class::Scatter)));
    }

    /// One of the herd has got out as far as it can. Somebody goes round behind it with a stick, and it goes back; with
    /// current in the stick it goes faster.
    fn behind_a_cow(st: &mut Stage) {
        for class in [Class::Cudgel, Class::Stick] {
            (st.live, st.at, st.herd) = (vec![], Default::default(), vec![]);
            let clock = st.soc.clock;
            let id = st.soc.people.iter().skip(2).find(|p| p.alive() && !p.made() && p.adult(&clock) && p.role == Role::Farmer && !p.bag.iter().any(|s| s.piece.is_some()) && p.body.gait() > 0.9).expect("a farmer").id;
            let cow = st.spawn(beast::COW, Vec3::new(14.5, 64.0, 8.5), 7);
            {
                let c = st.beast_mut(cow).expect("a cow");
                (c.home, c.pen, c.owner) = (Vec3::new(4.5, 64.0, 8.5), 6.0, id);
            }
            let q = Piece::of_number(class, if class == Class::Stick { Maker::Cinderlock } else { Maker::Hob }, 1, 5);
            let _ = st.soc.p_mut(id).bag.add(Stack::armed(q));
            let slot = st.soc.p(id).bag.find(|s| s.piece.is_some()).expect("the stick");
            let mut a = Live::new(id, Vec3::new(8.5, 64.0, 4.5), 0.0, 1.6, 3);
            a.plan = [Step::Goad { id: cow, slot }, Step::Stay(Stay::Mill)].into_iter().collect();
            st.soc.live.insert(id);
            st.live.push(Some(Box::new(a)));
            st.at.insert(id, 0);
            let far = |st: &Stage| { let c = st.beast(cow).expect("the cow"); (c.pos - Vec3::new(4.5, 64.0, 8.5)).length() };
            let (was, mut best, mut shown) = (far(st), 99.0f32, false);
            for i in 0..(20 * 40) {
                st.time += 0.05;
                st.sit_in(0.05);
                let a = st.get(id).expect("the farmer");
                shown |= a.wield.what == Do::Warn;
                if std::env::var("COW").is_ok() && i % 10 == 0 {
                    let c = st.beast(cow).expect("the cow");
                    eprintln!("{:.1}: farmer {:.1?} t {:.2} sub {:.1} {:?} {:.2} load {}, plan {:?}, react {:?} | cow {:.1?} {:?} t {:.2} stun {:.2}, {:.2} from home", i as f32 * 0.05, a.pos, a.t, a.sub, a.wield.what, a.wield.t, a.wield.load, a.plan.front(), a.react, c.pos, c.urge, c.t, c.stun, far(st));
                }
                best = best.min(far(st));
            }
            assert!(shown && best < was * 0.6, "{class:?}: from {was} to {best}, shown {shown}");
            assert!(st.beast(cow).is_some_and(|c| c.alive()));
        }
    }

    /// Whatever it was just about to do, one that has seen the stick does not stop until it is back where it belongs.
    fn and_all_the_way(st: &mut Stage) {
        let home = Vec3::new(4.5, 64.0, 8.5);
        for left in [0.05, 0.5, 1.0, 2.0] {
            (st.live, st.at, st.herd) = (vec![], Default::default(), vec![]);
            let cow = st.spawn(beast::COW, home + Vec3::X * 10.0, 7);
            let c = st.beast_mut(cow).expect("a cow");
            (c.home, c.pen, c.owner, c.seek) = (home, 6.0, 20, left);
            st.set_going(cow);
            let mut best = 99.0f32;
            for _ in 0..(20 * 14) {
                st.time += 0.05;
                st.sit_in(0.05);
                best = best.min((st.beast(cow).expect("the cow").pos - home).length());
            }
            assert!(best < 6.5, "it was going to think again in {left} s, and got no nearer than {best} m");
        }
    }
}
