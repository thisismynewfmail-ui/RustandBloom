//! Whoever stands at home with somebody, and goes nowhere: beside the door, on a post in the garden, at the back of a bench, on a shelf.
//!
//! For the house each of them is a piece of furniture with a place for one head in it (`world/berths.rs`), and for whoever draws it a machine that runs on a head (`bloom_mill::station::fixture`). So whatever one can
//! have of any of the others one has of these as well: they are asked and they answer, they are looked after, and somebody finds the switch (`doing`). Here is only what these four do and nobody else.
//!
//! The **doorward** answers for the house, as the box beside a shop door does; and besides she draws the bolt, for whoever she has been told to let in, for whom she likes, and for whoever comes with both arms full; she knows the
//! last nine who came, and a hand that picks at her lock she holds on to. The **night watch** looks out from nine until half past four, and rings when something comes, and the next one along the street takes it up. The
//! **journeyman** is worth a grade to whoever works at her bench, and goes on with what has been left to her, one thing an hour. The **wireless** has the news at seven and at seven, and at five past nine she reads
//! out who hangs in the works.

use super::acts::UNWILLING;
use super::wares::Way;
use super::*;
use crate::life::beast::is_beast;
use crate::life::doing::{After, Wish};
use crate::life::hands::{Then, Verb, CUFFS};
use crate::life::item::{self, Skill, RECIPES};
use crate::life::live::{yaw_of, Focus, React};
use crate::life::mind::Goal;
use crate::life::stage::{Being, Noise, Plea, Stage};
use crate::life::tidings::Tone;
use crate::time::HOUR;
use crate::world::block::{full_opaque, AIR};
use crate::world::props::{p, Prop, DEFS};
use glam::Vec3;

/// The furniture they are, in the order of the four.
pub const AT_HOME: [u16; 4] = [p::DOORWARD, p::NIGHT_WATCH, p::JOURNEYMAN, p::WIRELESS];

/// Somebody who came to a door: when, who, and what they had in their hand.
pub type Came = (f64, Id, u16);

/// One of them as it stands there: its number, who is in it, which it is, the piece of furniture and where that is.
#[derive(Clone, Copy, Debug)]
pub(super) struct There {
    no: u32,
    who: Id,
    kind: &'static str,
    prop: u32,
    at: Vec3,
}

impl Society {
    /// Those who stand somewhere and are awake, of one sort or of all.
    fn who_stand_there(&self, kind: &str) -> Vec<There> {
        self.wrought.values().filter(|w| w.who != 0 && w.ware().way == Way::Fixture && (kind.is_empty() || w.kind == kind)).filter_map(|w| {
            let q = self.p(w.who);
            let Berth::Set(prop, _) = q.droid.as_deref().filter(|_| q.wakeful())?.berth else { return None };
            Some(There { no: w.no, who: w.who, kind: w.ware().id, prop, at: Vec3::from(q.at) })
        }).collect()
    }
    /// Is there somebody beside the door of that house who hears whoever comes in by night? Then nobody comes in there for the limbs of those who are asleep.
    pub(in crate::life) fn has_a_doorward(&self, l: Place) -> bool {
        !self.wrought.is_empty() && self.who_stand_there("doorward").iter().any(|d| self.p(d.who).home.is_some_and(|h| (h.town, h.lot) == l) || self.land.lot_at(d.at.x.floor() as i32, d.at.z.floor() as i32) == Some(l))
    }
    /// Is there somebody at a post within so many metres, who would have seen it coming?
    pub(in crate::life) fn is_watched_over(&self, at: [f32; 3]) -> bool {
        let k = ware("nightwatch").map_or(0.0, |w| w.main);
        !self.wrought.is_empty() && self.who_stand_there("nightwatch").iter().any(|d| (d.at - Vec3::from(at)).length() < k)
    }
    /// She has been told to let somebody in, or not to any more. Whether she does from now on.
    pub fn is_to_let_in(&mut self, no: u32, who: Id) -> bool {
        let Some(w) = self.page_mut(no).filter(|w| w.kind == "doorward") else { return false };
        if let Some(i) = w.lets.iter().position(|i| *i == who) {
            w.lets.remove(i);
            return false;
        }
        w.lets.push(who);
        let k = w.lets.len().saturating_sub(24);
        w.lets.drain(..k);
        true
    }
    /// Would she draw the bolt for them?
    fn draws_the_bolt_for(&self, no: u32, by: Id, laden: bool) -> bool {
        let Some(w) = self.page(no) else { return false };
        laden || w.lets.contains(&by) || self.p(w.who).tie(by).is_some_and(|t| t.like > w.ware().num("likes")) || self.p(by).home.is_some() && self.p(by).home.map(|h| (h.town, h.lot)) == self.p(w.who).home.map(|h| (h.town, h.lot))
    }
    /// The last who came, as she would tell it, the latest first.
    fn who_has_been(&self, no: u32) -> String {
        let Some(w) = self.page(no) else { return String::new() };
        if w.came.is_empty() { return "Nobody. I have been looking forward to somebody.".into() }
        let now = self.clock.t;
        let mut out = vec![];
        for (when, who, had) in w.came.iter().rev() {
            let name = if *who == PLAYER { "You".to_string() } else { self.p(*who).given.clone() };
            let with = if *had != 0 { format!(", with {}", crate::life::say::art(&item::def(*had).name.to_lowercase())) } else { String::new() };
            out.push(format!("{name}, {}{with}.", crate::life::say::ago((now - when) / DAY)));
        }
        out.join(" ")
    }
    /// What there is to be said at seven, or whenever somebody asks: as much of the news of the town as one can listen to at a time, and one thing less than there is.
    fn the_news(&self, town: u16) -> String {
        let v: Vec<String> = self.notable.iter().rev().filter(|n| n.town == town).take(3).map(|n| crate::life::talk::cap(n.text.trim_end_matches('.'))).collect();
        if v.is_empty() { return "There is no news. That is what I have been given to read: there is no news.".into() }
        format!("{}. That was the news. I have left out one thing. Ask me when they have gone to bed.", v.join(". "))
    }
    /// Who hangs just now in the works that one can hear of from there: the house, and who.
    fn who_hangs_there(&self, town: u16) -> Vec<(Place, Id)> {
        let mut v = vec![];
        for (l, m) in self.works.mills.all.iter().filter(|m| m.0 .0 == town) {
            let mut seen = std::collections::BTreeSet::new();
            for (_, id, _) in m.souls() { if seen.insert(id) && self.p(id).alive() { v.push((*l, id)) } }
        }
        v
    }
    /// At five past nine it is read out, wherever there is one that is on; and whoever hears a name that is theirs may get up and go. (Whoever signed for it hears another thing: `Stage::reads_the_names`.)
    pub(super) fn the_names_are_heard(&mut self) {
        for d in self.who_stand_there("wireless") {
            let Some(home) = self.p(d.who).home.map(|h| (h.town, h.lot)).or_else(|| self.land.lot_at(d.at.x.floor() as i32, d.at.z.floor() as i32)) else { continue };
            let names = self.who_hangs_there(home.0);
            if names.is_empty() { continue }
            let hear: Vec<Id> = self.towns[home.0 as usize].folk.iter().copied().filter(|i| self.p(*i).alive() && !self.p(*i).made() && self.p(*i).home.is_some_and(|h| (h.town, h.lot) == home) && !self.too_young(*i)).collect();
            for who in hear {
                for (l, whom) in &names { if self.p(who).tie(*whom).is_some_and(|t| t.like > 0.05) { self.hears_where_they_are(who, *whom, *l, d.who) } }
            }
        }
    }

    // ------------------------------------------------------------- the bench

    /// So much time has gone by for whoever works on at a bench: one thing an hour, in the order in which it was left to her. What is done lies in her keeping until somebody takes it.
    pub(super) fn they_work_on(&mut self) {
        let now = self.clock.t;
        for d in self.who_stand_there("journeyman") {
            let (per, no) = (ware("journeyman").map_or(3600.0, |w| w.num("hour")) as f64 / 3600.0 * HOUR, d.no);
            let theirs = self.holder(d.who) > PLAYER;
            let Some(w) = self.page_mut(no) else { continue };
            if theirs {
                // (townspeople leave her whatever is on the shelf: one thing an hour goes through her hands, and is the better for it)
                if w.since <= 0.0 || w.since > now { w.since = now }
                let n = (((now - w.since) / per) as usize).min(24);
                if n == 0 { continue }
                w.since = now;
                let mut r = Rng::new(hash(self.seed, &[no as i64, now as i64, 0x7E17]));
                if let Some(f) = self.land.lot_at(d.at.x.floor() as i32, d.at.z.floor() as i32).and_then(|l| self.lots.get_mut(&l)) { gone_over(&mut f.stock.slots, n, &mut r) }
                continue;
            }
            if w.bench.is_empty() { w.since = now; continue }
            if w.since <= 0.0 || w.since > now { w.since = now }
            let (deft, grade) = (w.parts.iter().map(|l| l.model().can.deft).fold(0.6f32, f32::max), w.grade);
            let mut done = vec![];
            while now - w.since >= per && !w.bench.is_empty() {
                w.since += per;
                done.push(w.bench.remove(0).0);
            }
            for r in done {
                let Some(r) = RECIPES.get(r as usize) else { continue };
                let q = (3.6 - 1.4 * deft - 0.25 * grade as f32).round().clamp(1.0, 5.0) as u8;
                let s = Stack { q: if item::def(r.make.0).stack == 1 { q } else { 3 }, ..Stack::new(r.make.0, r.make.1) };
                let left = self.p_mut(d.who).bag.add(s);
                if let Some(s) = left { self.p_mut(d.who).bag.slots.push(Some(s)) }
            }
        }
    }
    /// What there is that she has done, and nobody has taken yet.
    pub fn is_done_at_the_bench(&self, no: u32) -> usize {
        self.soul_of(no).map_or(0, |w| self.p(w).bag.iter().count())
    }
}

impl Society {
    /// It comes out of somebody's bag, or from among what lies in their house.
    fn is_unpacked(&mut self, by: Id, l: Place, no: u32) -> Option<Stack> {
        let is = |s: &Option<Stack>| s.as_ref().is_some_and(|s| s.no() == no);
        if let Some(s) = self.p_mut(by).bag.slots.iter_mut().find(|s| is(s)) { return s.take() }
        self.lots.get_mut(&l)?.stock.slots.iter_mut().find(|s| is(s))?.take()
    }
}
/// So many of the things that lie there are made a grade better, by somebody who has the time: of those that one has one at a time of, and that are not as good as they can be.
fn gone_over(v: &mut [Option<Stack>], n: usize, r: &mut Rng) {
    for _ in 0..n {
        let left: Vec<usize> = (0..v.len()).filter(|i| v[*i].as_ref().is_some_and(|s| s.no() == 0 && (1..4).contains(&s.q) && item::def(s.id).stack == 1)).collect();
        if left.is_empty() { return }
        if let Some(s) = &mut v[left[r.below(left.len())]] { s.q += 1 }
    }
}
/// The four ways there are, on the ground.
const WAYS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
/// Going in by a door, the first stretch of wall so many cells wide with nothing before it and room to stand there: where the middle of that is, and which way the wall lies. `goes`: can one walk there, `wall`: is that one,
/// `free`: does nothing stand there yet.
fn against_a_wall(from: (i32, i32), wide: i32, goes: &dyn Fn(i32, i32) -> bool, wall: &dyn Fn(i32, i32) -> bool, free: &dyn Fn(i32, i32) -> bool) -> Option<([f32; 2], (i32, i32))> {
    if !goes(from.0, from.1) { return None }
    let mut seen = vec![from];
    let mut i = 0;
    while i < seen.len() && seen.len() < 160 {
        let (x, z) = seen[i];
        i += 1;
        for d in WAYS {
            let n = (x + d.0, z + d.1);
            if !seen.contains(&n) && goes(n.0, n.1) { seen.push(n) }
        }
    }
    // (not before the door itself, where everybody comes in)
    for (x, z) in seen.iter().copied().filter(|c| (c.0 - from.0).abs() + (c.1 - from.1).abs() > 1) {
        for w in WAYS {
            let along = (-w.1, w.0);
            let all = (0..wide).all(|k| {
                let c = (x + along.0 * k, z + along.1 * k);
                seen.contains(&c) && wall(c.0 + w.0, c.1 + w.1) && free(c.0, c.1) && seen.contains(&(c.0 - w.0, c.1 - w.1))
            });
            if all {
                let m = (wide - 1) as f32 * 0.5;
                return Some(([x as f32 + 0.5 + along.0 as f32 * m, z as f32 + 0.5 + along.1 as f32 * m], w));
            }
        }
    }
    None
}

/// What she will not hold: hooks, cuffs and collars.
fn not_with_that(id: u16) -> bool {
    id == CUFFS || { let n = item::def(id).name.to_lowercase(); ["hook", "collar", "cuff", "shackle", "chain"].iter().any(|w| n.contains(w)) }
}

impl Stage {
    /// Whoever stands there, of those that are near enough to matter to anybody who could see or hear them. (Twice a second.)
    pub(super) fn they_stand_there(&mut self) {
        let here = self.you.pos;
        let v: Vec<There> = self.soc.who_stand_there("").into_iter().filter(|d| (d.at - here).length() < 150.0).collect();
        for d in &v {
            match d.kind {
                "nightwatch" => self.she_watches(d, &v),
                "wireless" => self.it_is_on(d),
                _ => {}
            }
        }
        // ---- and now and then one of them says something, to whoever is there to hear it
        if self.unsaid.hush > 0.0 || self.you.in_talk { return }
        let now = self.soc.clock.t;
        for d in v.iter().filter(|d| (d.at - here).length() < 9.0) {
            let by = self.soc.holder(d.who);
            let will = self.soc.will(d.no, by);
            if will < UNWILLING || whereis::chance(self.soc.seed, d.no, now, 0x5A1F) > 0.004 * (0.4 + will) || self.get(d.who).is_some_and(|a| a.say.is_some() || a.busy_with_you) || self.is_about(d.prop).is_some() { continue }
            let how = self.how_it_is_there(d.no, PLAYER, d.at);
            let Some(text) = self.soc.what_it_says(d.no, None, PLAYER, &how) else { continue };
            self.unsaid.hush = 16.0;
            self.speak_from(d.who, PLAYER, d.at + Vec3::Y * 1.2, text, 0.45);
            return;
        }
    }
    /// It does one of the things it can, there and then, and that is said with it.
    fn it_does(&mut self, d: &There, what: &'static str, by: Id, kind: u8, much: f32, says: Option<(String, f32)>) {
        let after = says.map(|(t, loud)| After::Says(t, loud)).into_iter().collect();
        self.does_soon(d.prop, d.at, Wish { kind, much, after, ..Wish::new(what, 0, by) });
    }

    // ------------------------------------------------------------- in other people's houses

    /// Whoever of the town has had one of the four made, and has come home with it, has it standing there from then on: as soon as that house is near enough to be there at all, and nobody stands before it to see it done.
    pub(super) fn they_are_put_up(&mut self) {
        let v: Vec<(u32, Id, Place)> = self.soc.wrought.values().filter(|w| w.who != 0 && w.last.1 > PLAYER && w.ware().way == Way::Fixture).filter_map(|w| {
            let by = self.soc.p(w.last.1);
            let carried = matches!(self.soc.p(w.who).droid.as_deref()?.berth, Berth::Wrought(_));
            by.home.filter(|_| carried && by.alive()).map(|h| (w.no, by.id, (h.town, h.lot)))
        }).collect();
        for (no, by, l) in v {
            let far = (Vec3::from(self.soc.entry(l)) - self.you.pos).length();
            if far > 90.0 || self.you.here && far < 12.0 { continue }
            let Some(kind) = self.soc.page(no).and_then(|w| w.ware().items().first().copied()).and_then(item::prop_of) else { continue };
            let Some((at, yaw)) = self.a_place_at_home(l, kind) else { continue };
            let Some(s) = self.soc.is_unpacked(by, l, no) else { continue };
            let [culture, tier, _] = s.made().unwrap_or([0, 3, no]);
            self.stand_prop(Prop { id: 0, kind, pos: at.into(), yaw, culture: culture as u8, tier: tier as u8, seed: no, fill: 1.0, owner: by });
            return;
        }
    }
    /// Where in a house one of them goes: beside the door, before it under the open sky, on a table, or against a wall; and which way it looks from there.
    fn a_place_at_home(&self, l: Place, kind: u16) -> Option<(Vec3, f32)> {
        let lot = self.soc.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize).filter(|_| self.soc.land.stands(l))?;
        let [ex, ey, ez] = lot.entry;
        if !self.store.loaded(ex, ez) { return None }
        let size = DEFS[kind as usize].size.map(|v| v / 32.0);
        // (her hand is to come out of the door: that is the side on which there is wall first)
        if kind == p::DOORWARD { return self.bare_wall(lot, 0, size, 1.32) }
        let (out, along) = { let o = WAYS[lot.stand.rot as usize % 4]; (o, (-o.1, o.0)) };
        let get = |x: i32, y: i32, z: i32| self.store.get(x, y, z);
        let goes = |x: i32, z: i32| (0..2).all(|k| get(x, ey + k, z) == Some(AIR)) && get(x, ey - 1, z).is_some_and(full_opaque);
        let wall = |x: i32, z: i32| (0..2).all(|k| get(x, ey + k, z).is_some_and(full_opaque));
        let roof = |x: i32, z: i32| (2..10).any(|k| get(x, ey + k, z).is_some_and(full_opaque));
        let mid = |x: i32, z: i32| Vec3::new(x as f32 + 0.5, ey as f32, z as f32 + 0.5);
        let free = |x: i32, z: i32| self.find_prop(mid(x, z), 0.85, |_| true).is_none();
        if kind == p::NIGHT_WATCH {
            return (1..=5).flat_map(|j| [2, -2, 3, -3, 4, -4].map(|k| (ex + out.0 * j + along.0 * k, ez + out.1 * j + along.1 * k)))
                .find(|(x, z)| self.soc.land.lot_at(*x, *z) == Some(l) && goes(*x, *z) && !roof(*x, *z) && free(*x, *z))
                .map(|(x, z)| (mid(x, z), yaw_of(Vec3::new(out.0 as f32, 0.0, out.1 as f32))));
        }
        if kind == p::WIRELESS {
            // (on a table that there is, if it has room for it)
            let high = |q: &Prop| q.def().size[1] / 32.0;
            let bare = |q: &Prop| self.find_prop(Vec3::from(q.pos) + Vec3::Y * high(q), 0.5, |o| o.id != q.id && (o.pos[1] - q.pos[1] - high(q)).abs() < 0.2).is_none();
            let table = self.find_prop(mid(ex - out.0 * 4, ez - out.1 * 4), 7.0, |q| {
                let d = q.def();
                d.tags.contains(&"top") && !d.tags.contains(&"kneel") && d.size[0] >= 26.0 && d.size[2] >= 14.0 && (18.0..36.0).contains(&d.size[1]) && self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32) == Some(l) && bare(q)
            });
            if let Some(q) = table { return Some((Vec3::from(q.pos) + Vec3::Y * high(&q), q.yaw)) }
        }
        let wide = (size[0] / 0.9).ceil() as i32;
        let (at, w) = against_a_wall((ex - out.0 * 2, ez - out.1 * 2), wide, &|x, z| goes(x, z) && roof(x, z), &wall, &free)?;
        let back = Vec3::new(w.0 as f32, 0.0, w.1 as f32);
        Some((Vec3::new(at[0], ey as f32, at[1]) + back * (0.5 - size[2] * 0.5 - 0.012), yaw_of(-back)))
    }

    // ------------------------------------------------------------- the night watch

    /// From nine in the evening until half past four: what comes, and from where. She rings, once for whatever it is; everybody within ninety metres goes in, whoever is on duty goes to where she looks, and the next one
    /// along the street takes it up.
    fn she_watches(&mut self, d: &There, all: &[There]) {
        let k = ware("nightwatch").expect("there is one");
        let h = self.soc.clock.hour();
        if h < k.num("from") && h >= k.num("until") {
            // (in the morning somebody has to tell her that it is morning)
            if (k.num("until")..k.num("until") + 1.0).contains(&h) && self.unsaid.told(d.who ^ 0xDA40_0000, self.time, 3600.0) { self.it_does(d, "dawn", 0, 0, 0.0, None) }
            return;
        }
        let will = self.soc.will(d.no, self.soc.holder(d.who));
        let far = self.soc.page(d.no).map_or(0.0, |w| w.bold()) * (0.5 + 0.5 * will);
        let what: Option<(f32, Id, Vec3, bool)> = self.near(d.at, far).filter(|s| !s.down && !s.kept).filter_map(|s| {
            let large = s.kind == Being::Machine || s.kind == Being::Beast && self.beast(s.id).is_some_and(|b| b.kind().machine || matches!(b.urge, crate::life::beast::Urge::Hunt(_)));
            // (somebody who comes for what is not theirs; and nobody whom one hears panting on the road from the works)
            let thief = s.kind == Being::Person && (self.soc.raider(s.id).is_some() || self.soc.errands[s.id as usize].as_ref().is_some_and(|e| e.goal == Goal::Steal)) && !self.soc.p(s.id).made();
            (large || thief).then(|| ((s.pos - d.at).length(), s.id, s.pos, large))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, id, at, large)) = what else { return };
        if !self.unsaid.told(d.prop ^ id.wrapping_mul(0x9E37) ^ 0x4B1D_0000, self.time, 90.0) || !self.unsaid.told(d.prop ^ 0x4B1C_0000, self.time, 12.0) { return }
        self.she_rings(d, at, large, false);
        for q in all.iter().filter(|q| q.kind == "nightwatch" && q.no != d.no && (q.at - d.at).length() < k.num("tells")) {
            if self.unsaid.told(q.prop ^ 0x4B1C_0000, self.time, 12.0) { self.she_rings(q, at, large, true) }
        }
    }
    fn she_rings(&mut self, d: &There, at: Vec3, large: bool, after: bool) {
        let k = ware("nightwatch").expect("there is one");
        let way = at - d.at;
        // (which side of her it is on, for the arm and the head; and which side of the sky, for whoever hears it)
        let yaw = self.the_thing(d.prop, d.at).map_or(0.0, |q| q.yaw);
        let (s, c) = yaw.sin_cos();
        let (x, z) = (way.x * c - way.z * s, way.x * s + way.z * c);
        let side = if z > 0.0 && z.abs() > x.abs() { 3 } else if x < 0.0 { 1 } else { 2 };
        let from = ["north", "east", "south", "west"][((way.x.atan2(-way.z) / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4) as usize];
        let text = match (large, after) {
            (_, true) => format!("From the {from}! She has it too! From the {from}!"),
            (true, _) => format!("Wake up. Please wake up. Something large, from the {from}. Wake up!"),
            _ => format!("There is somebody on the {from} side who does not live here. Wake up!"),
        };
        self.it_does(d, if after { "still" } else { "rings" }, 0, side, 0.0, Some((text, 1.0)));
        let eye = d.at + Vec3::Y * k.num("post");
        self.noises.push(Noise { at: eye, loud: k.num("loud"), by: d.who, dire: true, plea: Plea::None });
        // ---- they go in, and the bolt is drawn; and whoever is there for that goes to look
        let v: Vec<(Id, bool)> = self.live.iter().flatten().filter(|a| (a.pos - d.at).length() < k.num("tells") && !a.put && !a.react.urgent() && a.ride.is_none() && a.id != d.who).map(|a| (a.id, self.soc.p(a.id).role.law())).collect();
        let now = self.time;
        for (id, law) in v {
            if self.soc.p(id).made() { continue }
            self.soc.p_mut(id).need.safety = self.soc.p(id).need.safety.min(0.08);
            if law {
                if let Some(a) = self.get_mut(id) { a.react = React::Gawk { at, who: 0, t: 1.0 }; a.focus = Focus { at, who: 0, pull: 1.6, until: now + 4.0 } }
                continue;
            }
            let Some(i) = self.at.get(&id).copied() else { continue };
            let Some(mut a) = self.live[i].take() else { continue };
            if a.react.is_none() && a.bound == crate::life::live::Bound::Free { self.turn_page(&mut a) }
            self.live[i] = Some(a);
        }
        if (self.you.pos - d.at).length() < k.num("starts") { self.toast(Tone::Warn, format!("{} rings: from the {from}.", self.soc.p(d.who).given)) }
    }

    // ------------------------------------------------------------- the wireless

    /// At seven and at seven the news; at five past nine the names; and in between she hums. If somebody is coming who ought not to she breaks off, and says so.
    fn it_is_on(&mut self, d: &There) {
        let near = (self.you.pos - d.at).length() < 26.0 || self.near(d.at, 9.0).any(|s| s.kind == Being::Person && s.id != d.who && !s.head);
        if !near { return }
        let h = self.soc.clock.hour();
        let town = self.soc.p(d.who).town;
        let k = ware("wireless").expect("there is one");
        let danger = self.near(d.at, 34.0).any(|s| s.kind == Being::Machine || s.kind == Being::Person && !s.down && self.soc.raider(s.id).is_some());
        if danger && self.unsaid.told(d.prop ^ 0x7E10_0000, self.time, 120.0) {
            self.it_does(d, "news", 0, 0, 0.0, Some((k.says[4].to_string(), 0.8)));
            return;
        }
        let day = (self.soc.clock.t / DAY).floor() as u32;
        if ((7.0..7.4).contains(&h) || (19.0..19.4).contains(&h)) && self.once(d.prop ^ 0x7E11_0000 ^ day << 1 ^ (h > 12.0) as u32) {
            let text = self.soc.the_news(town);
            self.it_does(d, "news", 0, 0, 0.0, Some((text, 0.6)));
            return;
        }
        if (k.num("names")..k.num("names") + 0.4).contains(&h) && self.once(d.prop ^ 0x7E12_0000 ^ day) {
            self.reads_the_names(d, town);
            return;
        }
        // (a set that has been turned down goes on moving its lips)
        let on = self.soc.page(d.no).is_some_and(|w| w.set != 0);
        if on && self.unsaid.told(d.prop ^ 0x7E13_0000, self.time, 95.0) && self.is_about(d.prop).is_none() {
            self.it_does(d, "hums", 0, 0, 0.0, None);
            self.hum(d.who);
        }
    }
    /// Has that not been done yet today?
    fn once(&mut self, what: u32) -> bool {
        self.unsaid.told(what, self.time, 1.0e6)
    }
    /// The lamp goes low, and she reads out who hangs there: a name to a bar. To whoever has signed for one of them she does not read that one.
    fn reads_the_names(&mut self, d: &There, town: u16) {
        let v = self.soc.who_hangs_there(town);
        let near: Vec<Id> = self.near(d.at, 9.0).filter(|s| matches!(s.kind, Being::Person | Being::You) && !s.head && s.id != d.who).map(|s| s.id).collect();
        let signed = |s: &Stage, id: Id| s.soc.p(id).droid.as_deref().is_some_and(|q| near.contains(&q.owner)) || near.iter().any(|n| s.soc.p(*n).memory.iter().any(|m| m.to == id && m.by == *n && m.act == Deed::Hung));
        let names: Vec<String> = v.iter().take(7).map(|(_, id)| if signed(self, *id) { "And one whom you know".to_string() } else if self.soc.p(*id).made() && hash(self.soc.seed, &[*id as i64, 0x7E14]) % 9 == 0 { "One who will not say".to_string() } else { self.soc.p(*id).given.clone() }).collect();
        let text = if names.is_empty() { "It is five past nine. On the Line tonight there is nobody. I shall say that again, because I like to say it. Nobody.".to_string() } else { format!("It is five past nine. On the Line tonight: {}.", names.join(". ")) };
        self.it_does(d, "names", 0, 0, names.len() as f32, Some((text, 0.6)));
        let hear: Vec<Id> = near.into_iter().filter(|i| !self.soc.p(*i).made() && !self.soc.too_young(*i)).collect();
        for who in hear {
            for (l, whom) in &v {
                if self.soc.p(who).tie(*whom).is_none_or(|t| t.like <= 0.05) { continue }
                self.soc.hears_where_they_are(who, *whom, *l, d.who);
                if let Some(a) = self.get_mut(who) { a.feel("fear", 0.6); a.feel("sadness", 0.5) }
            }
        }
    }

    // ------------------------------------------------------------- the doorward

    /// Somebody stands before her and has been answered: she keeps in mind that they were there, and with what; and if they are to come in she draws the bolt.
    pub(in crate::life) fn has_been_at_the_door(&mut self, id: Id, by: Id, q: &Prop) {
        let Some(no) = self.soc.made_into(id).filter(|w| w.kind == "doorward").map(|w| w.no) else { return };
        if by == 0 || self.soc.too_young(by) { return }
        let had = if by == PLAYER { [self.stack_in_hand().map_or(0, |s| s.id), 0] } else { self.get(by).map_or([0; 2], |a| a.hold) };
        let (now, most) = (self.soc.clock.t, ware("doorward").map_or(9.0, |w| w.num("keeps")) as usize);
        let laden = had.iter().all(|h| *h != 0) || by == PLAYER && self.soc.p(PLAYER).bag.iter().count() >= 34;
        if let Some(w) = self.soc.page_mut(no) {
            if w.came.last().is_none_or(|c| c.1 != by || now - c.0 > 20.0) { w.came.push((now, by, had[0].max(had[1]))) }
            let k = w.came.len().saturating_sub(most);
            w.came.drain(..k);
        }
        self.soc.is_used(no, by);
        if !self.soc.draws_the_bolt_for(no, by, laden) { return }
        let at = Vec3::from(q.pos);
        let Some(c) = self.door_near(at, 3) else { return };
        self.does_soon(q.id, at, Wish::new("bolt", 0, by));
        crate::life::space::latch(&self.store, c.0, c.1, c.2, false);
        if by == PLAYER {
            let cold = self.soc.p(PLAYER).wear.get(crate::body::wardrobe::Slot::Hands).is_none() && (self.soc.clock.season() < 0.5 || self.soc.clock.season() > 3.0);
            let text = if cold { ware("doorward").map_or("", |w| w.says[3]) } else { "It is open. One turns it, and shakes it, and then one is in." };
            if self.unsaid.told(id ^ 0xD002_0000, self.time, 300.0) { self.speak_from(id, by, at + Vec3::Y * 0.5, text.to_string(), 0.45) }
        }
    }
    /// A hand is at a lock that she minds: she has it, by the wrist, for as long as she cares to, and calls. True, if that is so.
    pub(in crate::life) fn holds_on_to_the_hand(&mut self, by: Id, c: (i32, i32, i32)) -> bool {
        let at = Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5);
        let k = ware("doorward").expect("there is one");
        let Some(d) = self.soc.who_stand_there("doorward").into_iter().find(|d| (d.at - at).length() < 3.2) else { return false };
        if self.soc.holder(d.who) == by || self.soc.draws_the_bolt_for(d.no, by, false) { return false }
        let secs = k.main * self.soc.will(d.no, self.soc.holder(d.who));
        if secs < 1.0 { return false }
        self.it_does(&d, "holds", by, 0, secs, Some((["You are not expected. I have your hand.", "Somebody! There is a hand in mine, and it is nobody's that I know!", "You have cold hands. I shall let go of it when they come."][hash(self.soc.seed, &[d.no as i64, (self.time * 10.0) as i64]) as usize % 3].to_string(), 0.95)));
        self.noises.push(Noise { at: d.at + Vec3::Y, loud: 30.0, by: d.who, dire: true, plea: Plea::Help });
        if by == PLAYER { self.unsaid.held = (d.prop, d.at, self.time + secs) } else if let Some(a) = self.get_mut(by) { a.halt(); a.react = React::Held { by: d.who } }
        true
    }
    /// The player's hand is in hers, and stays there: whoever pulls is pulled.
    pub(super) fn it_is_held(&mut self) {
        let (prop, at, until) = self.unsaid.held;
        if prop == 0 { return }
        if self.time > until || !self.you.here {
            self.unsaid.held = (0, Vec3::ZERO, 0.0);
            self.toast(Tone::Word, "She lets go.");
            return;
        }
        let d = at - self.you.pos;
        let far = Vec3::new(d.x, 0.0, d.z).length();
        if far > 1.0 { self.events.push(crate::life::stage::Event::Tugged { dir: Vec3::new(d.x, 0.0, d.z).normalize_or(Vec3::NEG_Z), force: 0.35 + 0.9 * (far - 1.0) }) }
    }

    // ------------------------------------------------------------- what one does with them

    /// What there is to be done with one of the four, besides carrying it off: the likeliest first.
    pub(in crate::life) fn with_whoever_stands_there(&self, q: &Prop) -> Vec<Verb> {
        let who = self.whoever_is_in(q.id).into_iter().find(|v| self.soc.p(v.1).wakeful()).map(|v| v.1);
        let mine = who.is_some_and(|w| self.soc.holder(w) == PLAYER);
        match q.kind {
            p::DOORWARD => if mine { vec![Verb::Ring, Verb::Been] } else { vec![Verb::Ring] },
            p::NIGHT_WATCH => if who.is_some() { vec![Verb::Listen] } else { vec![] },
            p::JOURNEYMAN => {
                let done = who.and_then(|w| self.soc.made_into(w)).map_or(0, |w| self.soc.is_done_at_the_bench(w.no));
                if done > 0 && mine { vec![Verb::Collect, Verb::Craft] } else { vec![Verb::Craft] }
            }
            p::WIRELESS => if who.is_some() { vec![Verb::Listen, Verb::Dial, if self.soc.made_into(who.unwrap_or(0)).is_some_and(|w| w.set != 0) { Verb::SwitchOff } else { Verb::SwitchOn }] } else { vec![Verb::Listen] },
            _ => vec![],
        }
    }
    /// And that is done.
    pub(in crate::life) fn asks_whoever_stands_there(&mut self, v: Verb, q: &Prop) -> Option<Then> {
        if !AT_HOME.contains(&q.kind) || v == Verb::Craft { return None }
        let who = self.whoever_is_in(q.id).into_iter().find(|v| self.soc.p(v.1).wakeful()).map(|v| v.1);
        let no = who.and_then(|w| self.soc.made_into(w)).map_or(0, |w| w.no);
        let Some(who) = who else {
            if v == Verb::Ring { self.asks(PLAYER, q, "answer"); return Some(Then::Nothing) }
            return Some(Then::Say(if v == Verb::Listen && q.kind == p::WIRELESS { "It is an empty cabinet. There is a collar in the arch, and dust in the collar.".into() } else { "There is nobody in it who would know.".into() }));
        };
        let d = There { no, who, kind: self.soc.page(no).map_or("", |w| w.ware().id), prop: q.id, at: q.pos.into() };
        self.soc.a_word_for(no);
        self.soc.is_used(no, PLAYER);
        match (q.kind, v) {
            (p::DOORWARD, Verb::Ring) => { self.asks(PLAYER, q, "answer"); }
            (p::DOORWARD, Verb::Been) => { let text = self.soc.who_has_been(no); self.it_does(&d, "friend", PLAYER, 0, 0.0, Some((text, 0.45))) }
            (p::NIGHT_WATCH, _) => {
                let k = ware("nightwatch").expect("there is one");
                let h = self.soc.clock.hour();
                let text = if h >= k.num("from") || h < k.num("until") { format!("{}, and nothing. That is a good {}.", crate::life::talk::cap(&hour_in_words(h)), hour_in_words(h)) } else { k.says[1].to_string() };
                self.it_does(&d, "still", PLAYER, 0, 0.0, Some((text, 0.4)));
            }
            (p::WIRELESS, Verb::Listen) => { let text = self.soc.the_news(self.soc.p(who).town); self.it_does(&d, "news", PLAYER, 0, 0.0, Some((text, 0.6))) }
            (p::WIRELESS, Verb::Dial) => {
                let mark = self.goes_round_there(q.id, 11);
                let v = self.soc.beads(who);
                let text = v.get(mark.min(v.len().saturating_sub(1))).map_or("There is nothing on that one. There was something.".to_string(), |b| b.text.clone());
                self.it_does(&d, "day", PLAYER, mark as u8 + 1, 0.0, Some((text, 0.5)));
            }
            (p::WIRELESS, Verb::SwitchOn | Verb::SwitchOff) => {
                let on = v == Verb::SwitchOn;
                if let Some(w) = self.soc.page_mut(no) { w.set = if on { 2 } else { 0 } }
                self.it_does(&d, "knob", PLAYER, 0, if on { 1.0 } else { 0.0 }, None);
                return Some(Then::Say(if on { "Her hand comes round, and turns it up.".into() } else { "Her hand comes round, and turns it down. She goes on, and moves her lips.".into() }));
            }
            (p::JOURNEYMAN, Verb::Collect) => {
                let v = std::mem::take(&mut self.soc.p_mut(who).bag.slots);
                let n = v.iter().flatten().count();
                for s in v.into_iter().flatten() { self.give(s) }
                self.it_does(&d, "takes", PLAYER, 0, 0.0, Some((format!("{}, while you were out. {}", crate::life::talk::cap(&crate::life::say::count(n as f32)), ware("journeyman").map_or("", |w| w.says[4])), 0.45)));
            }
            _ => return None,
        }
        Some(Then::Nothing)
    }
    /// Which of so many it is that one is told this time.
    fn goes_round_there(&mut self, prop: u32, n: usize) -> usize {
        let k = self.unsaid.rounds.entry(prop).or_insert(0);
        *k += 1;
        (*k - 1) % n
    }
    /// Whoever is clamped to the bench that the player stands at: is there somebody who would go on with something?
    pub fn would_go_on_with_it(&self) -> Option<u32> {
        let c = self.at_bench?;
        let at = Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5);
        let reach = ware("journeyman").map_or(0.0, |w| w.num("reach")) + 0.6;
        self.soc.who_stand_there("journeyman").into_iter().find(|d| self.soc.holder(d.who) == PLAYER && Vec3::new(d.at.x - at.x, 0.0, d.at.z - at.z).length() < reach).map(|d| d.no)
    }
    /// Something is left to her, with all that it takes: up to five of them. Why not, if she will not.
    pub fn is_left_to_her(&mut self, recipe: usize) -> Result<String, String> {
        let no = self.would_go_on_with_it().ok_or("There is nobody at this bench who would go on with it.")?;
        let who = self.soc.soul_of(no).ok_or("There is nobody there.")?;
        let r = RECIPES.get(recipe).ok_or("Nobody has ever made that.")?;
        let name = self.soc.p(who).given.clone();
        let k = ware("journeyman").expect("there is one");
        let there = There { no, who, kind: "journeyman", prop: match self.soc.p(who).droid.as_deref().map(|d| d.berth) { Some(Berth::Set(q, _)) => q, _ => 0 }, at: self.soc.p(who).at.into() };
        if not_with_that(r.make.0) || r.take.iter().any(|t| not_with_that(t.0)) {
            self.it_does(&there, "refuses", PLAYER, 0, 0.0, Some((k.says[0].to_string(), 0.5)));
            return Err(format!("{name} pushes it back over the edge."));
        }
        if self.soc.page(no).is_some_and(|w| w.bench.len() >= k.main as usize) { return Err(format!("{name} has five already. She does one an hour.")) }
        if !r.take.iter().all(|(id, n)| self.soc.p(PLAYER).bag.enough(*id) >= *n as u32) { return Err("You have not got what it takes.".into()) }
        for (id, n) in r.take { self.me().bag.spend(*id, *n); }
        let now = self.soc.clock.t;
        if let Some(w) = self.soc.page_mut(no) {
            if w.bench.is_empty() { w.since = now }
            w.bench.push((recipe as u16, 0.0));
        }
        self.me().practise(Skill::Craft, 0.2);
        self.it_does(&there, "takes", PLAYER, 0, 0.0, None);
        Ok(format!("{name} has it. An hour, or as long as those before it take."))
    }
}
/// Two o'clock, half past two.
fn hour_in_words(h: f32) -> String {
    let n = ((h.floor() as i32 + 11) % 12 + 1) as f32;
    if h.fract() >= 0.5 { format!("half past {}", crate::life::say::count(n)) } else { format!("{} o'clock", crate::life::say::count(n)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_hour_is_said_as_people_say_it() {
        assert_eq!((hour_in_words(2.0), hour_in_words(14.6), hour_in_words(0.2)), ("two o'clock".to_string(), "half past two".to_string(), "twelve o'clock".to_string()));
    }
    /// A bench goes against the first wall that is free for as much of it as there is of the bench, with room to stand before it: not before the door, not where something stands already, and not into the room next door.
    #[test]
    fn a_bench_finds_its_wall() {
        let map = ["##########", "#...x....#", "#........#", "#........#", "####.#####", "   #.#    "];
        let at = |x: i32, z: i32| map.get(z as usize).and_then(|r| r.as_bytes().get(x as usize)).copied().unwrap_or(b' ');
        let goes = |x: i32, z: i32| x >= 0 && z >= 0 && matches!(at(x, z), b'.' | b'x');
        let wall = |x: i32, z: i32| x >= 0 && z >= 0 && at(x, z) == b'#';
        let free = |x: i32, z: i32| at(x, z) == b'.';
        for wide in 1..4 {
            let (m, w) = against_a_wall((4, 4), wide, &goes, &wall, &free).expect("there is wall enough");
            for k in 0..wide {
                let off = k as f32 - (wide - 1) as f32 * 0.5;
                let (x, z) = ((m[0] - 0.5 + (-w.1) as f32 * off).round() as i32, (m[1] - 0.5 + w.0 as f32 * off).round() as i32);
                assert!(free(x, z) && wall(x + w.0, z + w.1) && goes(x - w.0, z - w.1) && (x - 4).abs() + (z - 4).abs() > 1, "{wide} wide: {x}, {z}");
            }
        }
        assert!(against_a_wall((4, 4), 9, &goes, &wall, &free).is_none(), "there is no wall as long as that");
    }
    /// What lies on the shelf of a shop with her in it gets better by a grade, one thing at a time, and never better than very good; and what is somebody she leaves alone.
    #[test]
    fn what_lies_on_the_shelf_is_the_better_for_her() {
        let k = (item::LATCHKEY..item::LATCHKEY + 40).chain(1..400).find(|i| item::def(*i).stack == 1 && !wares::is_ware(*i)).expect("something that one has one of");
        let mut v: Vec<Option<Stack>> = (1..=5).map(|q| Some(Stack { q, ..Stack::new(k, 1) })).chain([None]).collect();
        gone_over(&mut v, 1, &mut Rng::new(5));
        assert_eq!(v.iter().flatten().map(|s| s.q as i32).sum::<i32>(), 16);
        gone_over(&mut v, 50, &mut Rng::new(6));
        assert_eq!(v.iter().flatten().map(|s| s.q).collect::<Vec<_>>(), [4, 4, 4, 4, 5]);
    }
    #[test]
    fn she_holds_no_hooks_and_no_cuffs() {
        assert!(not_with_that(CUFFS) && !not_with_that(item::WIRE));
        let v: Vec<&str> = RECIPES.iter().filter(|r| not_with_that(r.make.0)).map(|r| item::def(r.make.0).name).collect();
        assert!(v.len() < RECIPES.len() / 4, "{v:?}");
    }
    #[test]
    fn nobody_here_is_a_beast() {
        assert!(!is_beast(PLAYER) && AT_HOME.iter().all(|k| crate::world::berths::sockets(*k) == 1));
    }
}
