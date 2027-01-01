//! Ground for what is large.
//!
//! A hospital is not put up where there happens to be a gap between two houses. Before anybody has drawn the lesser streets, whoever plans the town goes through
//! everything in it that will need a block to itself, the largest first, and looks for the place where it belongs: the town hall on the street everybody comes in
//! by, the station where there is room behind it for the trains, the slaughterhouse a long way from the villas. It gets a forecourt on that street, a street down both sides
//! and round the back, and a strip of something green or something useful between. The rest of the town is laid out round it, and that is how one can
//! tell that it was there first.

use super::pen::*;
use super::*;
use crate::civ::arch::*;
use crate::civ::canvas::Stand;
use crate::civ::guild::marks;
use crate::civ::own::{great, machina, sober};
use crate::civ::plan;
use crate::civ::ward::likes;
use crate::world::block::{DIR, E, N, S, W};
use std::f32::consts::{PI, TAU};

/// From how many blocks across on something has a place of its own.
pub const LARGE: i32 = 34;

/// How much of some sort of ground there is between two corners: a sum for every cell, from the first corner of the map to there.
struct Sums {
    n: i32,
    v: Vec<u32>,
}
impl Sums {
    fn of(n: i32, f: impl Fn(usize) -> bool) -> Sums {
        let m = (n + 1) as usize;
        let mut v = vec![0u32; m * m];
        for b in 0..n as usize {
            let mut row = 0;
            for a in 0..n as usize {
                row += f(b * n as usize + a) as u32;
                v[(b + 1) * m + a + 1] = v[b * m + a + 1] + row;
            }
        }
        Sums { n, v }
    }
    /// How many of them in a rectangle, both corners included; what lies outside the map counts as well.
    fn within(&self, x0: i32, z0: i32, x1: i32, z1: i32) -> i32 {
        if x0 < 0 || z0 < 0 || x1 >= self.n || z1 >= self.n { return i32::MAX / 2 }
        let m = self.n + 1;
        let at = |x: i32, z: i32| self.v[(z * m + x) as usize] as i32;
        at(x1 + 1, z1 + 1) - at(x0, z1 + 1) - at(x1 + 1, z0) + at(x0, z0)
    }
}

/// A place where something could stand: the middle of its front, which way it looks, how good that is.
#[derive(Clone, Copy)]
struct Spot {
    v: f32,
    x: i32,
    z: i32,
    f: usize,
    /// how far it is from the street to its door
    fore: i32,
}

impl Draft<'_, '_> {
    /// What there is to be of what is large, the largest first.
    fn large(&mut self) -> Vec<u16> {
        let (c, people, kind) = (self.culture(), self.p.s.people, self.kind());
        let calls = self.p.s.calling.wants();
        let ground = std::f32::consts::PI * self.rad * self.rad;
        // (a village is not to be all one house)
        let mut left = ground * match kind { Kind::Capital => 0.34, Kind::Town => 0.24, Kind::Village => 0.16, _ => 0.07 } * (0.4 + self.set.marvels * 0.6).clamp(0.4, 1.4);
        let mut v: Vec<(f32, u16)> = vec![];
        for a in PLAIN as u16..COUNT as u16 {
            let q = &ARCHES[a as usize];
            let Some(o) = q.own.filter(|_| builds(c, a) && !matches!(q.cat, Cat::Mega | Cat::Husk) && sober(a) && !great::is_great(a) && !(matches!(c, METRO | KURO) && machina::both(c).contains(&a))) else { continue };
            // (what everybody has: a fort where there is a town round it, and the rest only where somebody has put it on purpose: `camp`)
            if a >= marks::common::FORT && !(a == marks::common::FORT && kind == Kind::Capital || a == marks::common::STOCKADE && kind == Kind::Town) { continue }
            if q.w.1.max(q.d.1) < LARGE || self.p.t.lots.iter().any(|l| l.order.arch == a) { continue }
            let mut dice = Rng::new(self.p.s.seed).fork(q.name);
            let (from, per) = o.want;
            // what the place lives by it has, and sooner than others
            let calling = calls.contains(&o.like) || calls.contains(&kin(a));
            let from = if calling { from * 3 / 5 } else { from };
            if people < from { continue }
            let sure = kind == Kind::Capital || calling || q.cat == Cat::Civic;
            if !sure && !dice.chance(0.66) { continue }
            let n = (1 + (people - from) / per.max(1)).min(3);
            for k in 0..n {
                let want = match q.cat { Cat::Civic => 3.0, Cat::Works | Cat::Shop => 2.4, Cat::Faith | Cat::Table | Cat::Play => 2.0, Cat::Home => 1.4, _ => 1.8 } + if calling { 2.0 } else { 0.0 } - k as f32 * 1.3 + dice.f32() * 0.8;
                v.push((want, a));
            }
        }
        // by what would be missed most, for as long as there is ground; then the largest first
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut out = vec![];
        for (_, a) in v {
            let q = &ARCHES[a as usize];
            let needs = ((q.w.1 + 24) * (q.d.1 + 24)) as f32;
            if needs > left { continue }
            left -= needs;
            out.push(a);
        }
        out.sort_by_key(|a| { let q = &ARCHES[*a as usize]; std::cmp::Reverse(q.w.1 * q.d.1) });
        out
    }

    /// A capital has somebody in it whom everybody has to ask, and they sit somewhere. If there has been no ground for what was meant for them, it is the next smaller thing, and in
    /// the end a palace like anybody's.
    fn who_rules(&mut self) {
        let rules = |a: u16| ARCHES[a as usize].staff.split(',').any(|q| q.trim() == "ruler");
        if !self.capital() || self.p.t.lots.iter().any(|l| rules(l.order.arch)) { return }
        let c = self.culture();
        let mut v: Vec<u16> = (0..COUNT as u16).filter(|a| rules(*a) && builds(c, *a) && sober(*a) && !great::is_great(*a) && ARCHES[*a as usize].own.is_none_or(|o| !matches!(o.site, Site::Quay | Site::Shore))).collect();
        // (one of their own before one that anybody has)
        v.sort_by_key(|a| { let q = &ARCHES[*a as usize]; (std::cmp::Reverse(marks::is_mark(*a)), std::cmp::Reverse(q.w.1 * q.d.1)) });
        for a in v { if self.on_street(a, 0.06, 0.55) || self.on_street(a, 0.06, 0.95) { return } }
    }

    /// Find a place for each of them, and lay the streets round it.
    pub fn estates(&mut self) {
        self.who_rules();
        for a in self.large() {
            let site = ARCHES[a as usize].own.map_or(Site::Middle, |o| o.site);
            match site {
                Site::Quay | Site::Shore => { if self.p.by_water(a, site == Site::Quay, false) { self.sync(); continue } }
                Site::Height => { if self.p.on_a_height(a) { self.sync(); continue } }
                _ => {}
            }
            let (from, to) = match site { Site::Centre => (0.06, 0.34), Site::Inner => (0.14, 0.52), Site::Middle => (0.30, 0.74), Site::Crown => (0.1, 0.5), _ => (0.52, 0.95) };
            if !self.on_street(a, from, to) && !self.on_street(a, 0.1, 0.97) { self.estate(a, 0.2, 0.9); }
        }
    }

    /// On one of the streets that were there first, between so far out and so far.
    fn on_street(&mut self, a: u16, from: f32, to: f32) -> bool {
        let q = &ARCHES[a as usize];
        let o = self.order_of(a, self.p.s.wealth + 0.6, self.m);
        let (w, d) = plan::footprint(&o);
        let public = matches!(q.cat, Cat::Civic | Cat::Faith | Cat::Play | Cat::Shop) || matches!(kin(a), STATION | HOTEL);
        let fore = if public { (w / 9).clamp(5, 14) } else if q.cat == Cat::Home { 6 } else { 3 };
        // (a strip between its walls and the street round it)
        let (strip, back) = (3, self.way(3).wide().ceil() as i32 * 2);
        let n = self.p.t.n;
        let (x0, z0) = (self.p.t.x0, self.p.t.z0);
        let taken = Sums::of(n, |i| self.held[i] || !matches!(self.p.t.tile.at(i), WILD | WALK | ROAD) || self.rank[i] > 0 && self.rank[i] <= 2);
        let wet = Sums::of(n, |i| self.p.t.wet.at(i));
        let same: Vec<P> = self.p.t.lots.iter().filter(|l| kin(l.order.arch) == kin(a)).map(|l| (l.stand.x as f32, l.stand.z as f32)).collect();
        let mut best: Option<Spot> = None;
        let lanes: Vec<Street> = self.p.lanes.iter().filter(|s| s.rank <= 2 && s.sort != sort::BOARDS).copied().collect();
        for s in &lanes {
            let (p0, p1) = ((s.a[0], s.a[1]), (s.b[0], s.b[1]));
            let len = apart(p0, p1);
            if len < 3.0 { continue }
            let (ux, uz) = ((p1.0 - p0.0) / len, (p1.1 - p0.1) / len);
            // (a street that goes at a slant has a front on it all the same, and a wedge before that)
            let slant = ux.abs().min(uz.abs());
            if slant > 0.50 { continue }
            let mut t = if len < 14.0 { len * 0.5 } else { 7.0 };
            while t < len {
                let p = (p0.0 + ux * t, p0.1 + uz * t);
                t += 9.0;
                let far = apart(p, self.m) / self.rad;
                if far < from * 0.8 || far > to + 0.06 { continue }
                for side in [-1.0f32, 1.0] {
                    // away from the street, in one of the four ways walls stand
                    let (nx, nz) = (-uz * side, ux * side);
                    let f = if nx.abs() > nz.abs() { if nx > 0.0 { W } else { E } } else if nz > 0.0 { N } else { S };
                    let (fx, fz) = DIR[f];
                    let off = s.half + s.walk + fore as f32 + slant * w as f32 * 0.5;
                    let at = (p.0 - fx as f32 * off, p.1 - fz as f32 * off);
                    let (sw, sd) = if f % 2 == 0 { (w, d) } else { (d, w) };
                    // the corner of its ground, and of the ground with the street round it
                    let cx = at.0 as i32 - fx * sw / 2;
                    let cz = at.1 as i32 - fz * sd / 2;
                    let (gx, gz) = (cx - sw / 2, cz - sd / 2);
                    let pad = strip + back;
                    // (not before its front: that is where the street is)
                    let (l, r, u, b) = (if f == W { 1 } else { pad }, if f == E { 1 } else { pad }, if f == N { 1 } else { pad }, if f == S { 1 } else { pad });
                    if taken.within(gx - x0 - l, gz - z0 - u, gx - x0 + sw - 1 + r, gz - z0 + sd - 1 + b) > 0 { continue }
                    let w_ = wet.within(gx - x0, gz - z0, gx - x0 + sw - 1, gz - z0 + sd - 1);
                    if w_ * 40 > sw * sd { continue }
                    let mid = ((gx + sw / 2) as f32, (gz + sd / 2) as f32);
                    if !self.inside(mid.0 as i32, mid.1 as i32) { continue }
                    let steep = self.steep(mid, (sw.max(sd) / 2) as f32);
                    if steep > 24.0 { continue }
                    let out_ = apart(mid, self.m) / self.rad;
                    let like = self.p.t.ward_at(mid.0 as i32, mid.1 as i32).map_or(0.2, |w| likes(w.kind, a));
                    let near = same.iter().map(|q| apart(*q, mid)).fold(f32::MAX, f32::min);
                    let v = like * 1.3 - (out_ - (from + to) * 0.5).abs() * 2.2 - steep * 0.09 - slant * 1.2 + if s.rank == 1 { 0.5 } else { 0.0 } - (1.0 - near / (self.rad * 0.7)).max(0.0) * 1.8 - w_ as f32 * 0.004 + self.r.f32() * 0.25;
                    if best.is_none_or(|b| v > b.v) { best = Some(Spot { v, x: gx, z: gz, f, fore: (off - s.half - s.walk).ceil() as i32 }); }
                }
            }
        }
        let Some(s) = best else { return false };
        self.found_estate(&o, s, (w, d), public, strip);
        true
    }

    /// Put it there: the house, what lies before it, what lies round it, and the street round that.
    fn found_estate(&mut self, o: &plan::Order, s: Spot, (w, d): (i32, i32), public: bool, strip: i32) {
        let (sw, sd) = if s.f % 2 == 0 { (w, d) } else { (d, w) };
        for b in 0..sd { for a in 0..sw { if let Some(i) = self.p.i(s.x + a, s.z + b) { self.p.t.wet.set(i, false); } } }
        let (fx, fz) = DIR[s.f];
        // level with the street before its door
        let door = (s.x + sw / 2 + fx * (sw / 2 + s.fore + 2), s.z + sd / 2 + fz * (sd / 2 + s.fore + 2));
        let y = self.p.i(door.0, door.1).map_or(0, |i| self.p.t.h2.at(i) as i32).div_euclid(2);
        self.take(o, Stand { x: s.x, y, z: s.z, rot: s.f as u8, w, d }, true);
        let q = &ARCHES[o.arch as usize];
        // ---- the forecourt
        let (x0, z0, x1, z1) = match s.f { 0 => (s.x - 1, s.z - s.fore - 1, s.x + sw, s.z - 1), 2 => (s.x - 1, s.z + sd, s.x + sw, s.z + sd + s.fore), 1 => (s.x + sw, s.z - 1, s.x + sw + s.fore, s.z + sd), _ => (s.x - s.fore - 1, s.z - 1, s.x - 1, s.z + sd) };
        let green = q.cat == Cat::Home || matches!(kin(o.arch), HOSPITAL | SCHOOL | ACADEMY | MONASTERY);
        for z in z0..=z1 {
            for x in x0..=x1 {
                let Some(i) = self.p.i(x, z) else { continue };
                if self.p.t.tile.at(i) != WILD || self.p.t.wet.at(i) { continue }
                let along = if s.f % 2 == 0 { x - s.x - sw / 2 } else { z - s.z - sd / 2 };
                let t = if green { if along.abs() <= 3 { PLAZA_T } else if (along.abs() - 4) % 9 == 0 { HEDGE_T } else if along.abs() % 5 == 1 { BED } else { LAWN } } else if public { PLAZA_T } else { YARD };
                self.p.t.tile.set(i, t);
                if t == PLAZA_T { self.rank[i] = self.rank[i].max(1); } else { self.held[i] = true; }
            }
        }
        if public && s.fore >= 7 {
            let m = ((x0 + x1) / 2, (z0 + z1) / 2);
            self.p.squares.push((m.0, m.1, s.fore / 2 + 2));
            // trees before it in a row, at even distances from the door
            let reach = if s.f % 2 == 0 { sw } else { sd } / 2 - 4;
            for k in (7..reach.max(8)).step_by(8) { for e in [-1, 1] { let (x, z) = if s.f % 2 == 0 { (m.0 + k * e, m.1) } else { (m.0, m.1 + k * e) }; if self.p.i(x, z).is_some_and(|i| self.p.t.tile.at(i) == PLAZA_T) { self.p.t.trees.push((x, z)); } } }
        }
        // ---- a strip all round, and the street behind and to both sides
        let c = ((s.x + sw / 2) as f32, (s.z + sd / 2) as f32);
        let v = self.over(c, (sw.max(sd) / 2 + strip + 1) as f32, |a, b| a.abs() <= (sw / 2 + strip) as f32 && b.abs() <= (sd / 2 + strip) as f32);
        self.keep(&v, if green || q.cat == Cat::Faith { LAWN } else { YARD });
        let w3 = self.way(3);
        let e = strip as f32 + w3.wide() + 1.0;
        let (a0, b0, a1, b1) = (s.x as f32 - e, s.z as f32 - e, (s.x + sw) as f32 + e, (s.z + sd) as f32 + e);
        // (the two at the sides come out on to the street in front)
        let f = s.fore as f32 + 6.0;
        self.nameless();
        let line: [P; 4] = match s.f {
            0 => [(a0, s.z as f32 - f), (a0, b1), (a1, b1), (a1, s.z as f32 - f)],
            2 => [(a0, (s.z + sd) as f32 + f), (a0, b0), (a1, b0), (a1, (s.z + sd) as f32 + f)],
            1 => [((s.x + sw) as f32 + f, b0), (a0, b0), (a0, b1), ((s.x + sw) as f32 + f, b1)],
            _ => [(s.x as f32 - f, b0), (a1, b0), (a1, b1), (s.x as f32 - f, b1)],
        };
        self.run(&line, w3);
    }
}

impl Draft<'_, '_> {
    /// A road round all of it, where it ends: whoever lives out there has a street before the door as well.
    pub fn belt(&mut self) {
        if !self.big() { return }
        let w = self.way(if self.capital() { 2 } else { 3 });
        self.call(false);
        let edge = self.edge.clone();
        let far = move |a: f32| { let t = a.rem_euclid(TAU) / TAU * pen::ROUND as f32; let (i, k) = (t as usize % pen::ROUND, t.fract()); (edge[i] * (1.0 - k) + edge[(i + 1) % pen::ROUND] * k) * 0.935 };
        self.ring(self.m, far, w);
    }

    /// Every part of a large town has a middle of its own: a place where its streets meet, with a fountain on it, or a tree, or people who sell things.
    pub fn hearts(&mut self) {
        let most = match self.kind() { Kind::Capital => if self.rad > 400.0 { 13 } else { 7 }, Kind::Town => 4, _ => return };
        let c = self.culture();
        let wards: Vec<(Quarter, P)> = self.p.t.wards.iter().skip(1).map(|w| (w.kind, (w.x as f32, w.z as f32))).collect();
        let rank = |q: Quarter| match q { Quarter::Market => 0, Quarter::Faith | Quarter::Night => 1, Quarter::College | Quarter::Harbour => 2, Quarter::Villas | Quarter::Foreign => 3, Quarter::Homes | Quarter::Slum => 4, _ => 5 };
        let mut list: Vec<(i32, usize)> = wards.iter().enumerate().map(|(i, w)| (rank(w.0) * 100 + i as i32, i)).collect();
        list.sort_unstable();
        let mut had: Vec<P> = vec![self.m];
        for (_, i) in list {
            if had.len() > most { break }
            let (q, at) = wards[i];
            if q == Quarter::Works { continue }
            let Some((p, far)) = self.nearest(at, 2) else { continue };
            if far > 70.0 || had.iter().any(|h| apart(*h, p) < self.rad * 0.20) { continue }
            let r = match q { Quarter::Market => 21.0, Quarter::Night | Quarter::Faith | Quarter::Villas => 17.0, _ => 13.0 } * if self.capital() { 1.0 } else { 0.8 };
            // (nothing in the way, and no hill)
            if self.steep(p, r) > 5.0 || self.over(p, r + 3.0, |_, _| true).into_iter().any(|i| self.held[i] || self.p.t.wet.at(i) || !matches!(self.p.t.tile.at(i), WILD | WALK | ROAD)) { continue }
            had.push(p);
            self.call(true);
            let long = if (self.p.s.seed >> (i % 40)) & 1 == 1 { 1.0 } else { 0.72 };
            match c {
                CROWN => self.square(p, r + 1.0, |x, z| x.hypot(z) < r),
                HEARTH | SALT => self.square(p, r + 1.0, |x, z| x.hypot(z / long) < r),
                GRAU => self.square(p, r + 1.0, |x, z| x.abs() < r * (0.72 + z / r * 0.16) && z.abs() < r * long),
                DEEP | KURO => self.square(p, r + 1.0, |x, z| x.abs().max(z.abs()) < r * 0.85 && x.abs() + z.abs() < r * 1.4),
                _ => self.square(p, r + 1.0, |x, z| x.abs() < r * 0.88 && z.abs() < r * 0.88 * long),
            }
            // a street round it, so that whatever stands there looks at it
            let w = self.way(3);
            let e = r + w.wide();
            if matches!(c, CROWN | HEARTH | SALT) { self.ring(p, |a| if c == CROWN { e } else { (a.cos() / e).hypot(a.sin() / (r * long + w.wide())).recip() }, w); } else { let (x, z) = (r * 0.88 + w.wide(), r * 0.88 * long.max(0.96) + w.wide()); self.run(&[(p.0 - x, p.1 - z), (p.0 + x, p.1 - z), (p.0 + x, p.1 + z), (p.0 - x, p.1 + z), (p.0 - x, p.1 - z)], w); }
            match (q, c) {
                (Quarter::Market, _) => self.stalls(p, r),
                (_, CROWN | OSSU | HEARTH) => super::crown::basin(self, p, r * 0.24),
                (_, YUKI | KURO) => { self.p.t.trees.push((p.0 as i32, p.1 as i32)); for k in 0..4 { let t = out(p, k as f32 * PI / 2.0 + 0.78, r * 0.5); self.p.t.trees.push((t.0 as i32, t.1 as i32)); } }
                _ => { self.seat_small(p); }
            }
        }
    }
    /// A column with somebody on it.
    fn seat_small(&mut self, p: P) {
        if !builds(self.culture(), MONUMENT) { return }
        let o = self.order_of(MONUMENT, 2.0, p);
        let (w, d) = plan::footprint(&o);
        let y = self.high(p) as i32;
        self.take(&o, Stand { x: p.0 as i32 - w / 2, y, z: p.1 as i32 - d / 2, rot: 2, w, d }, true);
    }
    /// Rows of tables under cloth, with a lane between every two of them.
    fn stalls(&mut self, p: P, r: f32) {
        let o = self.order_of(marks::common::MARKET_PLACE, self.p.t.tier_of(p.0 as i32, p.1 as i32), p);
        let (w, d) = plan::footprint(&o);
        if (w.max(d) / 2) as f32 > r { return super::crown::basin(self, p, r * 0.24) }
        let y = self.high(p) as i32;
        self.take(&o, Stand { x: p.0 as i32 - w / 2, y, z: p.1 as i32 - d / 2, rot: 2, w, d }, true);
    }

    /// Somewhere to walk on a day on which nobody has to work. More than one, and no two alike.
    pub fn parks(&mut self) {
        let (n, far) = match self.kind() { Kind::Capital => (if self.rad > 400.0 { 5 } else { 2 }, 0.9), Kind::Town => (2, 0.86), _ => return };
        let c = self.culture();
        let kinds: &[green::Garden] = match c { CROWN => &[Garden::Formal, Garden::Common, Garden::Formal], HEARTH | SALT => &[Garden::Green, Garden::Common, Garden::Graves], METRO => &[Garden::Common, Garden::Green, Garden::Formal], KURO | YUKI => &[Garden::Stroll, Garden::Stroll, Garden::Graves], OSSU => &[Garden::Quartered, Garden::Quartered, Garden::Common], _ => &[Garden::Graves, Garden::Common, Garden::Green] };
        let w3 = self.way(3);
        for k in 0..n {
            let (a, b) = (self.r.range(30.0, 58.0) * if self.capital() { 1.0 } else { 0.62 }, self.r.range(26.0, 44.0) * if self.capital() { 1.0 } else { 0.62 });
            let pad = w3.wide() * 2.0 + 2.0;
            let gone: Vec<P> = self.p.squares.iter().map(|s| (s.0 as f32, s.1 as f32)).collect();
            let Some(p) = self.room(self.rad * 0.24, self.rad * far, (a + pad) * 2.0, (b + pad) * 2.0, |p| { let q = self.p.t.ward_at(p.0 as i32, p.1 as i32).map_or(0.0, |w| match w.kind { Quarter::Villas | Quarter::Homes | Quarter::College => 3.0, Quarter::Slum | Quarter::Faith | Quarter::Foreign => 2.0, Quarter::Works | Quarter::Harbour => -3.0, _ => 0.0 }); q + gone.iter().map(|g| apart(*g, p)).fold(200.0f32, f32::min) * 0.012 }) else { continue };
            let kind = kinds[(k + self.p.s.seed as usize % 3) % kinds.len()];
            let round = kind == Garden::Green || self.r.chance(0.3);
            if round { let r = a.min(b) * 1.1; self.garden(p, r + 1.0, kind, |x, z| x.hypot(z) < r); self.call(true); self.ring(p, |_| r + w3.wide() + 0.5, w3); } else {
                self.garden(p, a.max(b) + 1.0, kind, |x, z| x.abs() < a && z.abs() < b);
                self.call(true);
                let (x, z) = (a + w3.wide() + 0.5, b + w3.wide() + 0.5);
                self.run(&[(p.0 - x, p.1 - z), (p.0 + x, p.1 - z), (p.0 + x, p.1 + z), (p.0 - x, p.1 + z), (p.0 - x, p.1 - z)], w3);
            }
            self.p.squares.push((p.0 as i32, p.1 as i32, 0));
        }
    }

    /// Nobody is to live where no street goes, and no land is to lie empty for want of one: from every large piece of it that has none, one to the nearest
    /// there is, over the water if it has to be.
    pub fn reach_out(&mut self) {
        let n = self.p.t.n;
        let w = Way { bridge: if self.big() { 120.0 } else { 70.0 }, ..self.way(if self.big() { 2 } else { 3 }) };
        let mut given: Vec<P> = vec![];
        for _ in 0..if self.capital() { 14 } else { 6 } {
            self.number();
            // (a street that one cannot get to from the middle of the town is none)
            let mut on = vec![false; (n * n) as usize];
            let mut todo: Vec<i32> = self.over(self.m, 60.0, |_, _| true).into_iter().filter(|i| self.street_at(*i)).map(|i| i as i32).collect();
            for i in &todo { on[*i as usize] = true; }
            while let Some(i) = todo.pop() { for q in [1i32, -1, n, -n] { let j = i + q; if j >= 0 && j < n * n && !on[j as usize] && self.street_at(j as usize) { on[j as usize] = true; todo.push(j); } } }
            let mut met = vec![false; self.blocks.len() + 1];
            for i in 0..(n * n) as usize {
                let k = self.at[i] as usize;
                if k > 0 && !met[k] && [1i32, -1, n, -n].iter().any(|q| { let j = i as i32 + q; j >= 0 && j < n * n && on[j as usize] }) { met[k] = true; }
            }
            let Some(k) = (0..self.blocks.len()).filter(|k| !met[k + 1] && self.blocks[*k].cells > 1400 && given.iter().all(|g| apart(*g, self.blocks[*k].mid) > 12.0)).max_by_key(|k| self.blocks[*k].cells) else { break };
            let b = self.blocks[k].clone();
            given.push(b.mid);
            // from wherever in it the way is shortest
            let mut best: Option<(f32, P, P)> = None;
            for z in (b.z0..=b.z1).step_by(9) { for x in (b.x0..=b.x1).step_by(9) {
                if self.p.i(x, z).is_none_or(|i| self.at[i] as usize != k + 1) { continue }
                let p = (x as f32 + 0.5, z as f32 + 0.5);
                let near = self.p.lanes.iter().filter(|s| s.rank <= 3).map(|s| { let (a, b) = ((s.a[0], s.a[1]), (s.b[0], s.b[1])); let (d, t) = beside(p, a, b); (mix(a, b, t), d) }).filter(|q| self.cell(q.0).is_some_and(|i| on[i])).min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((q, far)) = near { if best.is_none_or(|b| far < b.0) { best = Some((far, p, q)); } }
            } }
            let Some((far, p, q)) = best else { continue };
            if far > 170.0 { continue }
            self.call(false);
            // and on through the middle of it to the other end
            let a = (p.1 - q.1).atan2(p.0 - q.0);
            self.lay(q, out(p, a, 6.0), w);
            let long = ((b.x1 - b.x0).max(b.z1 - b.z0)) as f32;
            let along = if b.x1 - b.x0 >= b.z1 - b.z0 { 0.0 } else { PI / 2.0 };
            let start = out(p, a, 5.0);
            self.stray(start, b.mid, 2.0, w);
            for e in [along, along + PI] { let to = (1..40).map(|i| out(b.mid, e, i as f32 * long / 78.0)).take_while(|q| self.cell(*q).is_some_and(|i| self.at[i] as usize == k + 1)).last(); if let Some(to) = to { self.stray(b.mid, to, 2.0, w); } }
        }
    }
    /// The first of several lines for something that runs on legs under which nothing stands already that is higher than a cart.
    pub fn over_the_street(&mut self, lines: Vec<Vec<P>>, half: f32, high: f32, sort: u8) -> bool {
        for line in lines {
            if line.len() < 6 { continue }
            let mut bad = 0;
            // (it follows a street, and does not go through somebody's garden)
            // (or through nothing at all yet, and then a street comes with it)
            let on = line.iter().filter(|q| self.cell(**q).is_some_and(|i| matches!(self.p.t.tile.at(i), ROAD | WALK | PLAZA_T) || sort == run::BEAM && self.p.t.tile.at(i) == WILD)).count();
            if on * 10 < line.len() * 8 { continue }
            for q in line.windows(2) { for t in 0..3 { let p = mix(q[0], q[1], t as f32 / 3.0); for i in self.over(p, half + 1.0, |x, z| x.abs().max(z.abs()) <= half + 1.0) { if matches!(self.p.t.tile.at(i), LOT | WALL_T | TOWER_T) || self.owner[i] > 0 { bad += 1; } } } }
            if bad == 0 { self.viaduct(&line, half, high, sort); self.stops(&line, half, high, sort); return true }
        }
        false
    }
    /// Where whoever wants to go along it gets up to it: in the middle of a straight stretch of it that goes as walls do, as far from one another as
    /// one walks without thinking about it.
    fn stops(&mut self, line: &[P], half: f32, _high: f32, sort: u8) {
        if !matches!(sort, run::IRON | run::BEAM) || !self.big() { return }
        const LONG: f32 = 30.0;
        let mut had: Vec<P> = self.p.t.runs.iter().filter(|r| r.sort == run::STOP).map(|r| mix((r.a[0], r.a[1]), (r.b[0], r.b[1]), 0.5)).collect();
        let first = self.p.t.runs.len() - (line.len() - 1);
        // (the line as it was laid, which is not to the inch where it was drawn)
        let line: Vec<P> = self.p.t.runs.iter().skip(first).map(|r| (r.a[0], r.a[1])).chain(line.last().copied()).collect();
        for k in 3..line.len().saturating_sub(4) {
            let c = line[k];
            if had.iter().any(|p| apart(*p, c) < 190.0) { continue }
            let (a, b) = (line[k - 2], line[k + 2]);
            let (dx, dz) = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
            if dx.min(dz) > 1.0 { continue }
            let (ux, uz) = if dx > dz { ((b.0 - a.0).signum(), 0.0) } else { (0.0, (b.1 - a.1).signum()) };
            let (p, q) = ((c.0 - ux * LONG * 0.5, c.1 - uz * LONG * 0.5), (c.0 + ux * LONG * 0.5, c.1 + uz * LONG * 0.5));
            // (nobody lives where the platform is to be, nor where the stairs come down)
            let free = (0..=12).all(|i| { let e = mix((p.0 - ux * 13.0, p.1 - uz * 13.0), q, i as f32 / 12.0); self.over(e, half + 4.4, |x, z| x.abs().max(z.abs()) <= half + 4.4).into_iter().step_by(3).all(|i| !matches!(self.p.t.tile.at(i), LOT | WALL_T | TOWER_T) && self.owner[i] == 0) });
            if !free { continue }
            let y = self.p.t.runs.iter().nth(first + k).map_or(0.0, |r| r.y[0]).round();
            // the line lies level as long as the platform is
            for i in first..self.p.t.runs.len() {
                let Some(r) = self.p.t.runs.get_mut(i) else { continue };
                if apart((r.a[0], r.a[1]), c) < LONG * 0.5 + 12.0 { r.y[0] = y; }
                if apart((r.b[0], r.b[1]), c) < LONG * 0.5 + 12.0 { r.y[1] = y; }
            }
            self.p.t.runs.push(Run { a: [p.0, p.1], b: [q.0, q.1], half, y: [y, y], sort: run::STOP });
            had.push(c);
        }
    }
}
