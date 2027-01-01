//! What hangs on doors and walls, where one can see it.
//!
//! A card with the hours beside the door of every shop, and a note under it when whoever ought to be there is not; bills, and
//! what somebody has scratched into the plaster after dark, more of it in some quarters than in others; an inscription
//! where a quarter has something to be proud of; letters on doors, from people who have a reason (`post.rs`). They are stood
//! there when the player comes near, and gone again when nobody is about, like the washing: none of it is ground that somebody
//! has changed, and none of it is saved with the ground (`hung`). What each says is settled when it is put up, so that the letters one
//! sees from across the street are the ones one reads when one gets there.
//!
//! And in a town that fell silent there is somebody's last word on a wall, and a box that nobody came back for. (In a city that was
//! never empty, `Settlement::kept`, it is nobody's last, and the box has been put by for whoever comes in.)

use super::item::{self, *};
use super::pen::{Desk, Matter, Page, Paper, Why};
use super::person::*;
use super::post::{Leaf, Spot, LEAF};
use super::stage::*;
use super::tidings::Tone;
use crate::civ::arch::{self, *};
use crate::civ::town::Lot;
use crate::civ::ward::Quarter;
use crate::rng::{hash, hash01, Rng};
use crate::time::DAY;
use crate::world::block::{full_opaque, passable, AIR};
use crate::world::props::{self, p, Prop};
use glam::Vec3;

/// Something that has been hung up, and what it says.
#[derive(Clone, Debug)]
pub struct Up {
    pub q: Prop,
    pub page: Page,
    /// what one can read of it from across the street
    pub label: String,
    /// nobody has asked for it this time round
    stale: bool,
}

/// How far off things are put up, and taken down again.
const NEAR: f32 = 46.0;
const FAR: f32 = 88.0;
/// And from how far off one can still make out what is on them (a step more than `marks.rs` letters them).
const LEGIBLE: f32 = 31.0;

/// Is that the number of something that only hangs there for the time being? (What is drawn with a building has an odd number,
/// what people set down a very high one.)
pub fn hung(id: u32) -> bool {
    id >> 24 == 0x7A && id & 1 == 0
}
fn number(n: u32) -> u32 {
    0x7A00_0000 | (n & 0x7F_FFFF) << 1
}

/// How much of a wall in such a quarter is papered, and how much of it is scratched.
fn habits(q: Option<Quarter>) -> (f32, f32) {
    match q {
        Some(Quarter::Heart) => (0.34, 0.12),
        Some(Quarter::Market) => (0.46, 0.14),
        Some(Quarter::Night) => (0.50, 0.36),
        Some(Quarter::Slum) => (0.20, 0.50),
        Some(Quarter::Works) => (0.20, 0.34),
        Some(Quarter::Harbour) => (0.24, 0.32),
        Some(Quarter::College) => (0.34, 0.24),
        Some(Quarter::Faith) => (0.12, 0.12),
        Some(Quarter::Garrison) => (0.16, 0.08),
        Some(Quarter::Foreign) => (0.26, 0.26),
        Some(Quarter::Villas) => (0.03, 0.02),
        Some(Quarter::Edge) => (0.08, 0.10),
        Some(Quarter::Homes) => (0.13, 0.12),
        None => (0.14, 0.14),
    }
}

impl Page {
    /// What of it can be read in passing.
    pub fn glance(&self) -> String {
        let short = |s: &str, n: usize| { let t: String = s.chars().take(n).collect(); if s.chars().count() > n { format!("{}...", t.trim_end()) } else { t } };
        match self.paper {
            Paper::Scrawl => short(&self.text.replace('\n', " "), 70),
            Paper::Poster | Paper::Plaque | Paper::Orders | Paper::Prices => self.title.clone(),
            // (not the date, nor to whom)
            Paper::Note => {
                let v: Vec<&str> = self.text.split("\n\n").collect();
                let i = if v.len() > 2 { v.iter().position(|p| p.len() > 40).unwrap_or(0) } else { 0 };
                short(v[i].split(['.', ':']).next().unwrap_or(v[i]), 34)
            }
            Paper::Sign => self.text.lines().find(|l| l.starts_with("Open")).map_or("OPEN".into(), |l| short(l.split('.').next().unwrap_or(l), 60)),
            _ => String::new(),
        }
    }
}

impl Stage {
    /// Every second and a half: what ought to hang here, and what need not any more.
    pub(super) fn put_up_papers(&mut self, dt: f32) {
        self.papers_t -= dt;
        if self.papers_t > 0.0 || !self.you.here {
            return;
        }
        self.papers_t = 1.5;
        let me = self.you.pos;
        self.papers.values_mut().for_each(|u| u.stale = true);
        let mut todo = 3;
        let land = self.soc.land.clone();
        // whichever towns are within reach
        let near: Vec<u16> = land.towns.iter().filter(|t| ((t.x0 + t.n / 2) as f32 - me.x).hypot((t.z0 + t.n / 2) as f32 - me.z) < t.radius + NEAR).map(|t| t.place).collect();
        for ti in near {
            let t = land.towns[ti as usize].clone();
            let place = &land.history.places[ti as usize];
            if place.ended.is_some() {
                self.last_word(ti, &mut todo);
                continue;
            }
            if t.culture >= 9 || self.soc.towns[ti as usize].folk.is_empty() {
                continue;
            }
            // ---- on somebody's door
            let v: Vec<Leaf> = self.soc.leaves.iter().filter(|l| matches!(l.spot, Spot::Door(a, _) if a == ti)).cloned().collect();
            for l in v {
                let Spot::Door(_, li) = l.spot else { continue };
                let Some(lot) = t.lots.get(li as usize).filter(|q| close(q, me)) else { continue };
                self.hang_up(number(l.id), lot, 0, p::PINNED_NOTE, LEAF + l.id, &mut todo, |_| Some(l.page.clone()));
            }
            // ---- what the place itself has on its walls
            let week = self.soc.clock.day().div_euclid(5);
            let (now, hour) = (self.soc.clock.t, self.soc.clock.hour());
            let feast = self.soc.feast_at(ti, now).is_some();
            for (li, l) in t.lots.iter().enumerate() {
                let key = (ti, li as u16);
                if !close(l, me) || !land.stands(key) || matches!(l.arch().cat, Cat::Husk | Cat::Farm) || self.soc.is_yours(l.stand.x + 2, l.stand.z + 2) {
                    continue;
                }
                let own = |slot: i64, turn: i64| hash(t.seed, &[li as i64, slot, turn]) as u32;
                let chance = |slot: i64, turn: i64| hash01(t.seed, &[li as i64, slot, turn, 0x9A9]);
                let ward = t.ward_at(l.entry[0], l.entry[2]).map(|w| w.kind);
                let (bills, scratches) = habits(ward);
                let shop = self.soc.lots.get(&key).filter(|f| !f.name.is_empty() && f.owner > 0 && !matches!(l.arch().cat, Cat::Home | Cat::Faith | Cat::Mega) && !matches!(arch::kin(l.order.arch), MONUMENT | ARCH | CLOCK_TOWER)).map(|f| (f.open_at(now) && (!feast || super::nights::serves_feasts(self.soc.arch(key))), f.owner));
                // (`ought` is what the board says; whether anybody has come to turn the key is another matter)
                if let Some((ought, owner)) = shop {
                    let open = ought && self.soc.keeps_open(key, now);
                    let card = number(0x10_0000 + (own(1, 0) & 0xF_FFFF));
                    // (where a board hangs by the door, it says all that)
                    if self.board_of(key).is_none() {
                        self.hang_up(card, l, 0, p::HOURS_CARD, own(1, 0), &mut todo, |st| Some(st.fresh(&at_door(l, p::HOURS_CARD, own(1, 0)))));
                    }
                    if let (Some(u), Some(f)) = (self.papers.get_mut(&card), self.soc.lots.get(&key)) {
                        // (it is turned round when the shop is shut)
                        let ((a, b), (x, y)) = (f.open, f.noon);
                        let span = |a: f32, b: f32| format!("{} to {}", hour_of(a), hour_of(b));
                        u.label = format!("{}\n{}", if open { "OPEN" } else { "SHUT" }, if b - a >= 23.5 { "day and night".to_string() } else if y > x { format!("{}\n{}", span(a, x), span(y, b)) } else { span(a, b) });
                    }
                    // whoever ought to be behind the counter, and is not (on a feast day most of them need not be, wherever they work)
                    let there = self.soc.present(key).any(|i| self.soc.lots[&key].staff.contains(&i) || i == owner);
                    if ought && !there && !(feast && super::nights::spared(self.soc.p(owner).role)) && owner > PLAYER && self.soc.p(owner).alive() && self.live_near(l) == 0 {
                        let day = self.soc.clock.day();
                        let seed = own(2, day);
                        self.hang_up(number(0x20_0000 + (seed & 0xF_FFFF)), l, 1, p::PINNED_NOTE, seed, &mut todo, |st| {
                            let q = st.soc.p(owner);
                            let what = if q.body.ill > 0.05 { format!("I have {}, and you would have it too", q.body.illness) } else if q.mood.grief > 0.3 { "There has been a death. You know whose".into() } else if st.soc.is_away(owner) { "I have gone, and somebody ought to have told you".into() } else { ["I am at my sister's", "Stock-taking", "It is a private matter", "The oven has gone out"][seed as usize % 4].into() };
                            Some(Desk::of(&st.soc, owner, seed as u64).letter(owner, Why::Shut, &Matter { hour: (hour + 2.0).ceil().min(22.0), what, ..Default::default() }))
                        });
                    }
                }
                if chance(3, week) < bills {
                    self.hang_up(number(0x30_0000 + (own(3, week) & 0xF_FFFF)), l, 2, p::BILL, own(3, week), &mut todo, |st| {
                        // somebody who is missed is on every other wall
                        let lost: Vec<&Leaf> = st.soc.on_board(ti).filter(|l| l.why == Why::Missing).collect();
                        if !lost.is_empty() && own(4, week) % 2 == 0 { return Some(lost[own(5, week) as usize % lost.len()].page.clone()) }
                        Some(st.fresh(&at_door(l, p::BILL, own(3, week))))
                    });
                }
                if chance(6, week / 4) < scratches {
                    self.hang_up(number(0x40_0000 + (own(6, week / 4) & 0xF_FFFF)), l, 3, p::SCRAWL, own(6, week / 4), &mut todo, |st| Some(st.fresh(&at_door(l, p::SCRAWL, own(6, week / 4)))));
                }
            }
            // ---- and in the middle of every quarter, why it is called that
            for w in &t.wards {
                if (w.x as f32 - me.x).hypot(w.z as f32 - me.z) > NEAR + 14.0 {
                    continue;
                }
                let l = t.lots.iter().enumerate().filter(|(i, l)| land.stands((ti, *i as u16)) && !matches!(l.arch().cat, Cat::Farm | Cat::Husk)).min_by_key(|(_, l)| (l.entry[0] - w.x).pow(2) + (l.entry[2] - w.z).pow(2)).map(|x| x.1);
                let Some(l) = l.filter(|l| close(l, me)) else { continue };
                let seed = hash(t.seed, &[w.x as i64, w.z as i64, 7]) as u32;
                self.hang_up(number(0x50_0000 + (seed & 0xF_FFFF)), l, 4, p::PLAQUE, seed, &mut todo, |st| Some(st.fresh(&at_door(l, p::PLAQUE, seed))));
            }
        }
        self.take_off(me);
    }

    fn live_near(&self, l: &Lot) -> usize {
        let e = Vec3::new(l.entry[0] as f32 + 0.5, l.entry[1] as f32, l.entry[2] as f32 + 0.5);
        self.near(e, 3.0).count()
    }

    /// Have such a thing hang there, if there is wall for it. It is only made up the first time.
    #[allow(clippy::too_many_arguments)]
    fn hang_up(&mut self, id: u32, l: &Lot, nth: usize, kind: u16, seed: u32, todo: &mut i32, page: impl FnOnce(&Stage) -> Option<Page>) {
        if let Some(u) = self.papers.get_mut(&id) {
            u.stale = false;
            return;
        }
        if *todo <= 0 || self.taken.contains(&id) || !self.store.loaded(l.entry[0], l.entry[2]) {
            return;
        }
        let d = &props::DEFS[kind as usize];
        let Some((pos, yaw)) = self.bare_wall(l, nth, [d.size[0] / 32.0, d.size[1] / 32.0, d.size[2] / 32.0], if kind == p::SCRAWL { 1.25 } else { 1.52 }) else { return };
        *todo -= 1;
        let seen = self.brain.library.get((seed, kind)).filter(|_| kind != p::HOURS_CARD).cloned();
        let Some(page) = seen.or_else(|| page(self)) else { return };
        // (a bill looks like what is on it)
        let fill = if kind == p::BILL { match page.title.as_str() { "WANTED" | "Missing" => 0.9, t if super::inkwell::DECREES.iter().any(|d| d.0 == t) => 0.7, _ if ["music", "evening", "dance", "supper"].iter().any(|w| page.text.contains(w)) => 0.8, _ => 1.0 } } else if kind == p::SCRAWL && self.pale(pos, yaw) { 0.6 } else { 1.0 };
        let q = Prop { id, kind, pos: pos.into(), yaw, culture: l.order.culture, tier: l.order.tier.min(4), seed, fill, owner: 0 };
        if self.put_up(&q) {
            if !page.paper.fleeting() && self.soc.leaf_of(seed, kind).is_none() {
                self.brain.library.keep((seed, kind), page.clone());
            }
            self.papers.insert(id, Up { q, label: page.glance(), page, stale: false });
        }
    }

    /// A bit of bare wall to one side of the door or the other: so wide, so high, its middle at such a height.
    fn bare_wall(&self, l: &Lot, nth: usize, size: [f32; 3], mid: f32) -> Option<(Vec3, f32)> {
        let out = [(0, -1), (1, 0), (0, 1), (-1, 0)][l.stand.rot as usize % 4];
        let along = (-out.1, out.0);
        let [ex, ey, ez] = l.entry;
        let get = |x: i32, y: i32, z: i32| self.store.get(x, y, z);
        // (each sort of thing has its own place beside a door; where there is little wall, whatever is left)
        let mut left = nth;
        let mut last = None;
        for k in (1..=10).flat_map(|k| [k, -k]) {
            for j in -1..4 {
                let (x, z) = (ex + along.0 * k - out.0 * j, ez + along.1 * k - out.1 * j);
                let Some(here) = get(x, ey + 1, z) else { break };
                if here != AIR && !passable(here) {
                    break;
                }
                let (wx, wz) = (x - out.0, z - out.1);
                let Some(wall) = get(wx, ey + 1, wz) else { break };
                if !full_opaque(wall) {
                    continue;
                }
                // (nothing in front of it that one would have to climb over)
                let high = size[1] <= 0.9 || get(wx, ey, wz).is_some_and(full_opaque) || get(wx, ey + 2, wz).is_some_and(full_opaque);
                let off = 0.5 - size[2] * 0.5 - 0.012;
                let at = Vec3::new(x as f32 + 0.5 - out.0 as f32 * off, ey as f32 + mid - size[1] * 0.5, z as f32 + 0.5 - out.1 as f32 * off);
                let free = here == AIR && high && self.find_prop(at + Vec3::Y * 0.3, 0.62, |q| q.def().size[1] > 30.0 || q.def().tags.contains(&"onwall")).is_none();
                if free {
                    last = Some((at, l.stand.yaw(0.0)));
                    if left == 0 {
                        return last;
                    }
                    left -= 1;
                }
                break;
            }
        }
        last
    }

    /// Is that a wall on which chalk would not show?
    fn pale(&self, at: Vec3, yaw: f32) -> bool {
        let c = (at + Vec3::Y * 0.2 - Vec3::new(-yaw.sin(), 0.0, -yaw.cos()) * 0.4).floor().as_ivec3();
        let Some(s) = self.store.get(c.x, c.y, c.z) else { return false };
        let m = crate::world::tex::mean(crate::world::block::fast()[crate::world::block::id(s) as usize].layers[1]);
        m.0 as u32 * 3 + m.1 as u32 * 6 + m.2 as u32 > 1150
    }

    /// Put it there, without its being anybody's work.
    fn put_up(&mut self, q: &Prop) -> bool {
        let (cx, cz) = ((q.pos[0].floor() as i32) >> 5, (q.pos[2].floor() as i32) >> 5);
        let Some(c) = self.store.col(cx, cz) else { return false };
        {
            let mut c = c.write();
            if c.props.iter().any(|o| o.id == q.id) {
                return true;
            }
            c.props.push(q.clone());
            c.version += 1;
        }
        self.events.push(Event::Door { x: q.pos[0].floor() as i32, y: q.pos[1].floor() as i32, z: q.pos[2].floor() as i32 });
        true
    }

    /// Whatever nobody has asked for this time, or that is a long way off by now; and what somebody has torn down.
    fn take_off(&mut self, me: Vec3) {
        let mut gone = vec![];
        for (id, u) in &self.papers {
            let (cx, cz) = ((u.q.pos[0].floor() as i32) >> 5, (u.q.pos[2].floor() as i32) >> 5);
            let far = (u.q.pos[0] - me.x).hypot(u.q.pos[2] - me.z);
            let there = self.store.col(cx, cz).map(|c| c.read().props.iter().any(|q| q.id == *id));
            if there == Some(false) && far < NEAR || there.is_none() || far > FAR || u.stale && far < NEAR {
                gone.push((*id, there));
            }
        }
        for (id, there) in gone {
            let Some(u) = self.papers.remove(&id) else { continue };
            match there {
                Some(true) => {
                    let (cx, cz) = ((u.q.pos[0].floor() as i32) >> 5, (u.q.pos[2].floor() as i32) >> 5);
                    if let Some(c) = self.store.col(cx, cz) {
                        let mut c = c.write();
                        c.props.retain(|q| q.id != id);
                        c.version += 1;
                    }
                    self.events.push(Event::Door { x: u.q.pos[0].floor() as i32, y: u.q.pos[1].floor() as i32, z: u.q.pos[2].floor() as i32 });
                }
                Some(false) => {
                    // somebody has it, and it does not grow back
                    self.taken.insert(id);
                    if let Some(l) = self.soc.leaves.iter_mut().find(|l| LEAF + l.id == u.q.seed && matches!(l.spot, Spot::Door(..) | Spot::Lies(_))) {
                        l.spot = Spot::With(PLAYER);
                        l.until += 60.0 * DAY;
                    }
                }
                None => {}
            }
        }
        // what a model has said better by now: but nothing changes on a wall that somebody is looking at (whatever has been read there has been
        // settled by then, and looks as it did: `as_it_hangs`)
        let (eye, look) = (self.you.eye, self.you.look);
        for u in self.papers.values_mut().filter(|u| !u.page.told) {
            let d = Vec3::from(u.q.pos) - eye;
            if !u.label.is_empty() && d.length() < LEGIBLE && look.dot(d.normalize_or_zero()) > 0.4 && !self.brain.library.read.contains(&(u.q.seed, u.q.kind)) {
                continue;
            }
            if let Some(g) = self.brain.library.get((u.q.seed, u.q.kind)).filter(|g| g.told) {
                (u.page, u.label) = (g.clone(), g.glance());
            } else if let Some(l) = self.soc.leaves.iter().find(|l| LEAF + l.id == u.q.seed && l.page.told) {
                (u.page, u.label) = (l.page.clone(), l.page.glance());
            }
        }
        // ---- and what lies out in the country where somebody dropped it
        let v: Vec<Leaf> = self.soc.leaves.iter().filter(|l| matches!(l.spot, Spot::Lies(a) if (a[0] - me.x).hypot(a[2] - me.z) < NEAR)).cloned().collect();
        for l in v {
            let (id, Spot::Lies(a)) = (number(l.id), l.spot) else { continue };
            if self.papers.contains_key(&id) || self.taken.contains(&id) || !self.store.loaded(a[0] as i32, a[2] as i32) {
                continue;
            }
            let (h, _) = { let mut r = crate::world::chunk::Reader::new(&self.store); super::space::footing(&mut r, a[0], a[1] + 1.5, a[2]) };
            let q = Prop { id, kind: l.page.paper.prop(), pos: [a[0], h, a[2]], yaw: 0.7, culture: self.soc.p(l.page.by).culture.min(8), tier: 1, seed: LEAF + l.id, fill: 1.0, owner: 0 };
            if self.put_up(&q) {
                self.papers.insert(id, Up { q, label: String::new(), page: l.page.clone(), stale: false });
            }
        }
    }

    /// A town that fell silent: somebody's last word on a wall, and what lies where the clue says that it lies.
    fn last_word(&mut self, ti: u16, todo: &mut i32) {
        let land = self.soc.land.clone();
        let Some(k) = land.history.lore.secret_of(ti).cloned() else { return };
        let t = land.towns[ti as usize].clone();
        let all: Vec<usize> = (0..t.lots.len()).filter(|i| t.lots[*i].plot == 0).collect();
        if all.is_empty() {
            return;
        }
        let seed = hash(t.seed, &[0x5EC4E7]) as u32;
        let me = self.you.pos;
        // the first house along from the one it was that has a wall left
        for i in 0..all.len().min(6) {
            let l = &t.lots[all[(seed as usize + i) % all.len()]];
            let id = number(0x60_0000 + ti as u32 * 2);
            if let Some(u) = self.papers.get_mut(&id) {
                u.stale = false;
            } else if close(l, me) && *todo > 0 {
                self.hang_up(id, l, 0, p::PLAQUE, seed, todo, |st| Some(st.fresh(&at_door(l, p::PLAQUE, seed))));
            }
            let Some(u) = self.papers.get(&id).cloned() else { continue };
            // ---- the box
            let (at, box_) = (Vec3::from(u.q.pos), number(0x60_0001 + ti as u32 * 2));
            if let Some(b) = self.papers.get_mut(&box_) {
                b.stale = false;
                return;
            }
            if self.taken.contains(&box_) {
                return;
            }
            let out = Vec3::from(Vec3::new(-u.q.yaw.sin(), 0.0, -u.q.yaw.cos()));
            let side = Vec3::new(-out.z, 0.0, out.x);
            for d in [1.0, -1.0, 0.0, 2.0, -2.0] {
                let q = at + out * 0.42 + side * d;
                let c = (q.x.floor() as i32, u.q.pos[1].floor() as i32, q.z.floor() as i32);
                let Some(y) = (-2..=1).map(|y| c.1 + y).find(|y| self.store.get(c.0, *y, c.2).is_some_and(passable) && self.store.get(c.0, *y - 1, c.2).is_some_and(|b| !passable(b))) else { continue };
                let pos = [q.x, y as f32, q.z];
                let one = Prop { id: box_, kind: p::TRUNK, pos, yaw: u.q.yaw, culture: t.culture.min(8), tier: 1, seed, fill: 1.0, owner: PLAYER };
                if !self.put_up(&one) {
                    return;
                }
                let cell = (pos[0].floor() as i32, y, pos[2].floor() as i32);
                // (it is only ever filled once)
                if !self.soc.dug.contains(&ti) {
                    self.soc.dug.push(ti);
                    let b = self.left_in_it(ti, &k.who, seed);
                    self.chests.insert(cell, b);
                }
                self.papers.insert(box_, Up { q: one, page: Page::default(), label: String::new(), stale: false });
                return;
            }
            return;
        }
    }
    /// What nobody came back for; or, where somebody still lives, what has been put by for whoever should come in.
    fn left_in_it(&self, ti: u16, who: &str, seed: u32) -> Bag {
        let mut r = Rng::new(seed as u64 ^ 0xB0C5);
        let mut b = Bag::sized(27);
        let place = &self.soc.land.history.places[ti as usize];
        b.give(COIN, r.int(20, 90) as u16);
        for (n, odds) in [("silver ingot", 0.5), ("gold ingot", 0.25), ("ruby", 0.2), ("lantern", 0.4), ("map", 0.3), ("compass", 0.3), ("lucky coin", 0.4), ("lock of hair", 0.5), ("knife", 0.3)] {
            if let Some(i) = item::by_name(n).filter(|_| r.chance(odds)) {
                b.give(i, 1);
            }
        }
        let mut s = Stack::new(goods(p::LETTER), 1);
        s.text = Some(if place.kept() {
            // (the machines have never counted anybody there, and `who` is somebody from outside, who only wrote of the place)
            "On top, in a very even hand\n\nWhoever you are: you are late. It does not matter. This was put by for you, and has been dusted on every ninth day since. Nobody has looked what is in it; one was asked not to.\n\nTake what you can use, and shut the lid. Then come in and sit down.".to_string()
        } else {
            b.give(TAG, r.int(1, 5) as u16);
            let who = if who.is_empty() { "somebody" } else { who };
            format!("On top, in {who}'s hand\n\nWhoever you are: it is yours. We had meant to come back for it. Of {} there is not much else, and you will have read what is on the wall. Do not stay until it is dark.\n\nYou might say our names, if you know any. It is thought to help.", place.name)
        });
        let _ = b.add(s);
        b
    }

    /// The player has read a sheet: it is off their mind, and on their map.
    pub fn have_read(&mut self, seed: u32, g: &Page) {
        if let Some(l) = self.soc.leaves.iter_mut().find(|l| LEAF + l.id == seed) {
            l.read = true;
        }
        for t in self.soc.learn_from(g) {
            self.toast(Tone::Word, t);
        }
    }

    /// Take a letter off the board, or out of the box, into the bag. What it is, or nothing if it has gone.
    pub fn take_letter(&mut self, id: u32) -> Option<Page> {
        let town = self.soc.land.town_at(self.you.pos.x as i32, self.you.pos.z as i32).map(|t| t.place);
        let l = self.soc.leaf(id)?.clone();
        match l.spot {
            Spot::Waiting(t) if l.to == PLAYER && Some(t) == town => {
                let s = self.soc.leaf_item(id)?;
                self.give(s);
                self.brain.library.read.insert((LEAF + id, l.page.paper.prop()));
                let until = self.soc.clock.t + 90.0 * DAY;
                let q = self.soc.leaves.iter_mut().find(|q| q.id == id)?;
                (q.spot, q.until, q.read) = (Spot::With(PLAYER), until, true);
                // it is something, to have been written to
                let me = self.me();
                me.need.add("company", 0.12);
                for t in self.soc.learn_from(&l.page) {
                    self.toast(Tone::Word, t);
                }
                // and whoever asked one to supper is expecting one
                if l.page.by > PLAYER {
                    let (now, by) = (self.soc.clock.t, l.page.by);
                    self.soc.p_mut(by).tie_mut(PLAYER, now).known = (self.soc.p(by).tie(PLAYER).map_or(0.0, |t| t.known) + 0.02).min(1.0);
                }
                Some(l.page)
            }
            Spot::Board(t) if Some(t) == town => {
                if let Some(q) = self.soc.leaves.iter_mut().find(|q| q.id == id) {
                    q.read = true;
                }
                self.brain.library.read.insert((LEAF + id, l.page.paper.prop()));
                for t in self.soc.learn_from(&l.page) {
                    self.toast(Tone::Word, t);
                }
                Some(l.page)
            }
            _ => None,
        }
    }
}

/// 8, 18.30, 24.
fn hour_of(h: f32) -> String {
    let h = if h > 24.0 { h - 24.0 } else { h };
    if h.fract() > 0.2 && h.fract() < 0.8 { format!("{}.30", h as i32) } else { format!("{:.0}", h) }
}
fn close(l: &Lot, me: Vec3) -> bool {
    (l.entry[0] as f32 - me.x).hypot(l.entry[2] as f32 - me.z) < NEAR
}
/// As if it hung there: for whoever has to know where that is before they can say what is on it.
fn at_door(l: &Lot, kind: u16, seed: u32) -> Prop {
    let (x, z) = l.stand.cell(l.stand.w / 2, l.stand.d / 2);
    let at = if arch::kin(l.order.arch) == MONUMENT { [l.entry[0] as f32, l.entry[1] as f32, l.entry[2] as f32] } else { [x as f32 + 0.5, l.stand.y as f32 + 1.0, z as f32 + 0.5] };
    Prop { id: 0, kind, pos: at, yaw: 0.0, culture: l.order.culture, tier: l.order.tier.min(4), seed, fill: 1.0, owner: 0 }
}

#[cfg(test)]
mod tests {
    use super::super::hands::Then;
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::history::Kind as Size;
    use crate::civ::phrase::whole;
    use crate::world::chunk::Store;
    use crate::world::gen::Generator;
    use std::sync::Arc;

    fn standing_in(place: impl Fn(&crate::civ::history::History, &crate::civ::history::Settlement) -> bool) -> (Stage, u16) {
        let mut s = world(5);
        s.people[PLAYER as usize].died = None;
        let q = s.land.history.places.iter().find(|p| place(&s.land.history, p)).expect("such a place").clone();
        let (cx, cz) = (q.x >> 5, q.z >> 5);
        let store = Arc::new(Store::default());
        let gen = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
        for x in cx - 3..=cx + 3 {
            for z in cz - 3..=cz + 3 {
                store.insert(gen.column(x, z));
            }
        }
        let y = s.land.level(q.x as f32, q.z as f32);
        let mut st = Stage::new(s, store);
        st.you = You { pos: Vec3::new(q.x as f32 + 0.5, y, q.z as f32 + 0.5), eye: Vec3::new(q.x as f32 + 0.5, y + 1.6, q.z as f32 + 0.5), here: true, ..Default::default() };
        st.soc.p_mut(PLAYER).bag = Bag::sized(36);
        (st, q.id)
    }

    /// Walls have something on them, it says something, and it comes and goes without anybody's ground being changed.
    #[test]
    fn walls_have_something_to_say() {
        let (mut st, ti) = standing_in(|_, p| p.kind == Size::Capital && p.culture == 0);
        // a letter on a door, from somebody with a reason
        let c = st.soc.clock;
        let me = st.you.pos;
        let l = st.soc.land.towns[ti as usize].lots.iter().position(|l| (l.entry[0] as f32 - me.x).hypot(l.entry[2] as f32 - me.z) < 30.0 && l.plot == 0).expect("a door near here") as u16;
        let by = st.soc.towns[ti as usize].folk.iter().copied().find(|i| *i > PLAYER && !st.soc.p(*i).made() && st.soc.p(*i).adult(&c)).expect("somebody");
        let id = st.soc.take_up_pen(by, Why::Warn, Matter { news: "I saw it stand in the lane, and it was in no hurry".into(), way: "north of here".into(), ..Default::default() }, Spot::Door(ti, l), None);
        for _ in 0..40 {
            st.put_up_papers(2.0);
        }
        // and round the block, looking at the walls
        let mut all = std::collections::BTreeMap::new();
        for (dx, dz) in [(52.0, 0.0), (52.0, 52.0), (0.0, 52.0), (-52.0, 52.0), (-52.0, 0.0), (-52.0, -52.0), (0.0, -52.0), (0.0, 0.0)] {
            st.you.pos = Vec3::new(me.x + dx, me.y, me.z + dz);
            for _ in 0..25 {
                st.put_up_papers(2.0);
            }
            all.extend(st.papers.iter().map(|(k, u)| (*k, u.clone())));
        }
        let mut n = std::collections::BTreeMap::new();
        for u in st.papers.values() {
            *n.entry(props::DEFS[u.q.kind as usize].name).or_insert(0) += 1;
            assert!(hung(u.q.id) && whole(&u.page.text) && u.page.text.len() > 3, "{}: {:?}", props::DEFS[u.q.kind as usize].name, u.page.text);
            let c = st.store.col(u.q.pos[0] as i32 >> 5, u.q.pos[2] as i32 >> 5).expect("loaded");
            assert!(c.read().props.iter().any(|q| q.id == u.q.id) && !c.read().edited, "it is nobody's work");
            // on a wall, and not in it
            let out = Vec3::new(-u.q.yaw.sin(), 0.0, -u.q.yaw.cos());
            let (a, b) = (Vec3::from(u.q.pos) + Vec3::Y * 0.2 + out * 0.2, Vec3::from(u.q.pos) + Vec3::Y * 0.2 - out * 0.3);
            let at = |v: Vec3| st.store.get(v.x.floor() as i32, v.y.floor() as i32, v.z.floor() as i32).expect("loaded");
            assert!(!full_opaque(at(a)) && full_opaque(at(b)), "a {} hangs in the air or in the wall", props::DEFS[u.q.kind as usize].name);
        }
        eprintln!("on the walls round about: {n:?}");
        for u in st.papers.values().take(8) {
            eprintln!("  [{}] {}\n     {}", u.label, u.page.title, u.page.text.replace('\n', "\n     "));
        }
        let mut sorts = std::collections::BTreeMap::new();
        all.values().for_each(|u| *sorts.entry(props::DEFS[u.q.kind as usize].name).or_insert(0) += 1);
        eprintln!("and round the block: {sorts:?}");
        for u in all.values().filter(|u| matches!(u.q.kind, p::SCRAWL | p::PLAQUE)).take(9) {
            eprintln!("  [{}] {}", u.label, u.page.text.replace('\n', " / "));
        }
        assert!(sorts.len() >= 5 && all.len() > 15, "{sorts:?}");
        assert!(all.values().filter(|u| u.q.kind == p::SCRAWL).count() >= 2, "{sorts:?}");
        // ---- somebody has thought of better words while one was looking at a wall. It goes on saying what it said, and so does whatever one
        // reads there
        let better = |g: &Page| Page { title: "Quite another thing".into(), text: "What nobody has ever seen on that wall.".into(), told: true, ..g.clone() };
        let u = st.papers.values().filter(|u| matches!(u.q.kind, p::SCRAWL | p::BILL) && !u.label.is_empty() && !u.page.told).min_by_key(|u| (u.q.kind != p::SCRAWL, u.q.id)).expect("something on a wall").clone();
        let out = Vec3::new(-u.q.yaw.sin(), 0.0, -u.q.yaw.cos());
        // (from as far off as it can be read)
        (st.you.eye, st.you.look) = (Vec3::from(u.q.pos) + out * 29.0, -out);
        st.brain.library.keep((u.q.seed, u.q.kind), better(&u.page));
        st.put_up_papers(2.0);
        assert_eq!(st.papers[&u.q.id].label, u.label, "it changes while one looks at it");
        let Then::OpenBook { text, key: None, .. } = st.open_page(&u.q) else { panic!("nobody waits for what is on a wall already") };
        assert_eq!(text, u.page.text, "and on the wall it says [{}]", u.label);
        st.put_up_papers(2.0);
        assert!(st.papers[&u.q.id].label == u.label && st.written_on(&u.q).text == u.page.text, "it changes as soon as one has read it");
        // (better words that look the same from the street are welcome: of a bill one sees how it is headed)
        if let Some(u) = st.papers.values().find(|u| u.q.kind == p::BILL && !u.page.told).cloned() {
            let g = Page { title: u.page.title.clone(), ..better(&u.page) };
            st.brain.library.keep((u.q.seed, u.q.kind), g.clone());
            let Then::OpenBook { text, .. } = st.open_page(&u.q) else { panic!("it is there to be read") };
            st.put_up_papers(2.0);
            assert!(text == g.text && st.papers[&u.q.id].label == u.label, "[{}]", st.papers[&u.q.id].label);
        }
        // the letter can be read, taken, and does not grow back
        let u = st.papers.values().find(|u| u.q.seed == LEAF + id).expect("the letter is on the door").clone();
        assert!(u.page.text.contains("in no hurry") && st.written_on(&u.q).text == u.page.text);
        // (and whoever takes it has what hung there, whatever its writer would rather have written)
        st.brain.library.keep((u.q.seed, u.q.kind), better(&u.page));
        st.soc.leaves.iter_mut().find(|l| l.id == id).expect("the letter").page = better(&u.page);
        let (cx, cz) = (u.q.pos[0] as i32 >> 5, u.q.pos[2] as i32 >> 5);
        let took = st.lift_prop(u.q.id, cx, cz).expect("it comes off");
        let mut s = st.bagged(&took);
        st.bind_text(&mut s, &took);
        assert!(s.text.as_ref().is_some_and(|t| t.contains("in no hurry")));
        st.put_up_papers(2.0);
        st.put_up_papers(2.0);
        assert!(!st.papers.contains_key(&u.q.id) && st.soc.leaf(id).is_some_and(|l| l.spot == Spot::With(PLAYER)));
        // and when one goes away they are gone, and the ground is as it was
        st.you.pos.x += 400.0;
        st.put_up_papers(2.0);
        assert!(st.papers.is_empty());
        assert!(st.store.cols.read().values().all(|c| c.read().props.iter().all(|q| !hung(q.id))));
        // ---- on a day that is kept the shops are shut. But the watch is up, and so is the healer, and the card by their door says so
        use super::super::hours::{sleepless, tests::lay};
        let from = (st.soc.clock.t / DAY).floor() + 0.5;
        let day = (0..st.soc.clock.year_days()).map(|d| from + d as f64).find(|d| st.soc.feast_at(ti, d * DAY).is_some()).expect("they keep something");
        st.soc.clock.t = day * DAY;
        let t = st.soc.land.towns[ti as usize].clone();
        let mut up: Vec<(u16, u16)> = t.lots.iter().enumerate().filter(|(i, l)| {
            let k = (ti, *i as u16);
            sleepless(l.order.arch) && !arch::keeps_hours(l.order.arch) && !matches!(l.arch().cat, Cat::Home | Cat::Faith | Cat::Mega | Cat::Farm | Cat::Husk) && !matches!(arch::kin(l.order.arch), MONUMENT | ARCH | CLOCK_TOWER) && st.soc.land.stands(k) && st.soc.lots.get(&k).is_some_and(|f| !f.name.is_empty() && f.owner > 0)
        }).map(|(i, _)| (ti, i as u16)).collect();
        up.sort_by(|a, b| { let d = |k: &(u16, u16)| { let e = st.soc.entry(*k); (e[0] - me.x).hypot(e[2] - me.z) }; d(a).total_cmp(&d(b)) });
        let mut cards = 0;
        for k in up.iter().take(30) {
            let e = st.soc.entry(*k);
            lay(&st, e, 1);
            st.you.pos = e.into();
            for _ in 0..25 {
                st.put_up_papers(2.0);
            }
            let name = st.soc.lots[k].name.clone();
            for u in st.papers.values().filter(|u| u.q.kind == p::HOURS_CARD && u.page.title == name) {
                let g = st.compose(&at_door(&t.lots[k.1 as usize], p::HOURS_CARD, u.q.seed));
                assert!(u.label.starts_with("OPEN") && g.text.contains("Open day and night"), "{name}: on the card it says [{}], and close to\n{}", u.label, g.text);
                cards += 1;
            }
            if cards > 1 {
                break;
            }
        }
        assert!(cards > 0, "none of the {} houses that never shut has a card", up.len());
    }

    /// Somebody came home with a notebook. It can be bought, and read, and what was found is on one's map from then on.
    #[test]
    fn a_notebook_over_the_counter() {
        use super::super::hands::Aim;
        use super::super::society::Find;
        let mut st = Stage::new(world(5), Arc::new(Store::default()));
        st.soc.people[PLAYER as usize].died = None;
        let home = (0..st.soc.towns.len()).find(|t| st.soc.towns[*t].folk.len() > 60 && st.soc.land.towns[*t].lots.iter().enumerate().any(|(l, q)| arch::kin(q.order.arch) == BOOKSHOP && st.soc.lots.get(&(*t as u16, l as u16)).is_some_and(|f| f.owner > PLAYER))).expect("somewhere with a bookshop") as u16;
        let who = st.soc.towns[home as usize].folk.iter().copied().find(|i| *i > PLAYER && !st.soc.p(*i).made() && st.soc.p(*i).adult(&st.soc.clock)).expect("somebody");
        let q = st.soc.land.history.places[home as usize].clone();
        let now = st.soc.clock.t;
        st.soc.towns[home as usize].finds = vec![Find { cell: ((q.x >> 5) + 9, q.z >> 5), what: "a door in a hill".into(), worth: 0.8, by: who, t: now, at: [q.x + 300, 70, q.z], ..Default::default() }];
        let notes: Vec<String> = ["Going out to see what is there.", "Slept badly.", "A door in a hill, east of home.", "Nobody has asked me about the door."].map(String::from).to_vec();
        let id = st.soc.publish(who, home, &notes).expect("it is on a shelf");
        let Some(Spot::Shelf(t, l)) = st.soc.leaf(id).map(|l| l.spot) else { panic!("{:?}", st.soc.leaf(id)) };
        let keeper = st.soc.lots[&(t, l)].owner;
        (st.soc.p_mut(PLAYER).bag, st.soc.p_mut(PLAYER).coins) = (Bag::sized(36), 200.0);
        let slot = st.soc.lots[&(t, l)].stock.find(|s| s.data == LEAF + id).expect("in stock");
        let paid = st.deal(keeper, slot, 1, false).expect("they sell it");
        assert!(paid > 1.0 && st.soc.lots[&(t, l)].stock.find(|s| s.data == LEAF + id).is_none());
        let slot = st.soc.p(PLAYER).bag.find(|s| s.data == LEAF + id).expect("in the bag");
        let had = st.soc.told.len();
        let Some(Then::OpenBook { title, text, paper: Paper::Notebook, .. }) = st.by_hand(slot, &Aim::None, 0.0) else { panic!("one can read it") };
        assert!(title.contains(&st.soc.name(who)) && text.contains("Nobody has asked me about the door"), "{title}: {text}");
        assert!(st.soc.told.len() == had + 1 && st.soc.told.iter().any(|f| f.what.contains("a door in a hill")), "and it is on the map");
    }

    /// The whole of it: something in one town gives away another, and there it is.
    #[test]
    fn what_became_of_them() {
        let (mut st, ti) = standing_in(|h, p| p.kind == Size::Ruin && !p.lost() && h.lore.secret_of(p.id).is_some());
        let k = st.soc.land.history.lore.secret_of(ti).cloned().expect("it keeps something to itself");
        let l = st.soc.land.towns[ti as usize].clone();
        // walk about in it
        for lot in l.lots.iter() {
            st.you.pos = Vec3::new(lot.entry[0] as f32 + 0.5, lot.entry[1] as f32, lot.entry[2] as f32 + 0.5);
            for _ in 0..3 {
                st.put_up_papers(2.0);
            }
            if st.papers.len() >= 2 {
                break;
            }
        }
        let u = st.papers.values().find(|u| u.q.kind == p::PLAQUE).expect("somebody's last word").clone();
        assert!(u.page.text.contains(&k.truth), "{}", u.page.text);
        let g = st.written_on(&u.q);
        st.have_read(u.q.seed, &g);
        assert!(st.soc.truths.contains(&ti) && st.events.iter().any(|e| matches!(e, Event::Toast(_, t) if t.contains("what became of"))));
        let b = st.papers.values().find(|u| u.q.kind == p::TRUNK).expect("a box").q.clone();
        let Then::OpenBox(at) = st.enact(super::super::hands::Verb::Store, &super::super::hands::Aim::Prop { prop: Box::new(b.clone()), at: b.pos.into(), dist: 1.0 }) else { panic!("it opens") };
        assert!(st.open_box(at).iter().any(|s| s.id == COIN) && st.open_box(at).iter().any(|s| s.text.is_some()));
        // the clue itself, in the other town: on a book, a stone, a letter
        let q = &st.soc.land.history.places[k.at as usize];
        let kind = match k.bearer { crate::civ::telling::Bearer::Book => p::BOOK, crate::civ::telling::Bearer::Stone => p::TOMBSTONE, crate::civ::telling::Bearer::Letter => p::LETTER, crate::civ::telling::Bearer::Ledger => p::LEDGER, crate::civ::telling::Bearer::Wall => p::SCRAWL };
        let pos = [q.x as f32, 70.0, q.z as f32];
        let g = (0..60u32).map(|seed| st.compose(&Prop { id: 5, kind, pos, yaw: 0.0, culture: q.culture, tier: 2, seed, fill: 1.0, owner: 0 })).find(|g| g.gives == ti + 1).expect("it can be found there");
        assert!(g.text.contains(&st.soc.land.history.places[ti as usize].name));
        st.soc.clues.clear();
        assert!(st.soc.learn_from(&g)[0].contains("on your map") && st.soc.bearings.of(ti) >= super::super::bearings::Ken::Told);
        // ---- in a city that was never empty it is nobody's last word, and nothing has been left behind there: it has been put by
        let kept: Vec<crate::civ::history::Settlement> = st.soc.land.history.places.iter().filter(|p| p.kept()).cloned().collect();
        assert!(!kept.is_empty());
        for q in kept {
            let k = st.soc.land.history.lore.secret_of(q.id).cloned().expect("what they were told as children");
            let g = st.compose(&Prop { id: 5, kind: p::PLAQUE, pos: [q.x as f32, 70.0, q.z as f32], yaw: 0.0, culture: q.culture, tier: 2, seed: 7, fill: 1.0, owner: 0 });
            assert!(g.text.contains(&k.truth) && !g.text.contains("in a hurry") && g.gives == q.id + 1, "{}", g.text);
            let b = st.left_in_it(q.id, &k.who, 7);
            let sheet = b.iter().find_map(|s| s.text.clone()).expect("a sheet of paper");
            assert!(b.count(COIN) > 0 && b.count(TAG) == 0, "the machines have counted somebody at {}", q.name);
            assert!(whole(&sheet) && !sheet.contains("come back") && !sheet.contains(&k.who) && !sheet.contains(&q.name), "{sheet}");
        }
    }
}
