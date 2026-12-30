//! A works with nobody in it, to see whether the plan holds: dockets go round, real scores of real machines are written for them, and what is done to whom is
//! done to numbers. What locks here locks there; and here it takes a second to find out.

use crate::body::Part;
use crate::dice::{mix, Dice};
use crate::flow::{Graph, Hap, Ms, St, Tok, Tr, Where, BEAT};
use crate::rig::Rig;
use crate::score::{Deed, What as Cue};
use crate::station::{self, Job, Make, Spec};
use crate::works::{out, suits, Did, Docket, Errand, Left, Letter, Offer, Rules, Slip, What, Works, ROW};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A docket with nothing hanging on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bare(pub Docket);
impl Slip for Bare {
    fn slip(&self) -> &Docket {
        &self.0
    }
    fn slip_mut(&mut self) -> &mut Docket {
        &mut self.0
    }
}
/// What comes in and what is asked for.
#[derive(Clone, Copy, Debug)]
pub struct Trade {
    /// people who are given up, a day; headless bodies that the cart brings, and loads of forty kilograms
    pub souls: f32,
    pub bodies: f32,
    pub loads: f32,
    /// orders, a day: something to be grafted, copied, rebuilt, sold off the wall, fetched back by whoever it belongs to, cast
    pub orders: [f32; 6],
}
impl Trade {
    /// A great town, with the player in it.
    pub const CAPITAL: Trade = Trade { souls: 6.0, bodies: 26.0, loads: 60.0, orders: [2.0, 1.0, 1.5, 2.0, 1.0, 1.0] };
    /// A small one.
    pub const TOWN: Trade = Trade { souls: 1.6, bodies: 18.0, loads: 44.0, orders: [0.4, 0.2, 0.4, 0.5, 0.3, 0.3] };
}

pub struct Toy {
    pub g: Graph,
    pub w: Works<Bare>,
    pub seed: u64,
    pub trade: Trade,
    /// each machine as it is saved: its joints, and no skin
    rigs: HashMap<&'static str, (&'static Make, Spec, Rig)>,
    /// the deeds of the job each station is at; and what its score was written from, for whoever wants to see it
    deeds: HashMap<St, Vec<(Ms, Deed)>>,
    pub jobs: HashMap<St, (u64, &'static str, Job)>,
    pub gate: u32,
    /// so many of them have their letter already
    pub read: u32,
    pub(crate) lot: u32,
    pub(crate) order: u32,
    /// what has begun: when, where, what
    pub log: Vec<(Ms, St, &'static str)>,
    /// everything that was done, one after the other, in one number
    pub sum: u64,
    pub ends: BTreeMap<String, u32>,
    pub came: u32,
    pub busy: HashMap<St, Ms>,
    /// grams that came in, and that went out
    pub grams: [u64; 2],
    pub days: Vec<f32>,
    pub trace: bool,
    /// whoever has real people for these numbers says how tall and how heavy the one with that lot is, and what they have on them
    pub made: Option<fn(u32) -> (u16, u32, u8)>,
    /// and what the things are like that they have with them, each out of a number of its own; and which number each of those has that have been taken off somebody, by its docket
    pub goods: fn(u64) -> station::Thing,
    pub of: HashMap<Tok, u64>,
    /// in a great house: so many wait before each of the two scales; and what has been ordered there
    pub lines: [u32; 2],
    pub wants: Vec<String>,
    /// of so many orders in a hundred something is to be made of what is over as well; which have been taken, how many things of each are still to come, and since when
    pub more: f32,
    pub asked: Vec<(u32, u8, Ms)>,
    /// what has been tried on the proving floor, and has not done it: so many times, and so many of them for the second time
    pub failed: [u32; 2],
    /// so many of them do not do it, of one
    pub fails: f32,
}
/// One of the things with which every station can be tried out.
fn common(n: u64) -> station::Thing {
    station::Thing::common(station::COMMON[(n >> 20) as usize % station::COMMON.len()].0)
}
pub(crate) const DAY: Ms = 2_400_000;

impl Toy {
    pub fn new(house: u8, seed: u64, trade: Trade, rules: Rules) -> Toy {
        Toy::on(crate::plan::graph(house, &|_| None), house, seed, trade, rules)
    }
    /// The same on a plan whose ways are as long as a house has laid them.
    pub fn on(g: Graph, house: u8, seed: u64, trade: Trade, rules: Rules) -> Toy {
        Toy::framed(g, house, seed, trade, rules, crate::plan::frames(house))
    }
    /// And with so many frames on the Line.
    pub fn framed(g: Graph, house: u8, seed: u64, trade: Trade, rules: Rules, frames: usize) -> Toy {
        let mut rigs = HashMap::new();
        for p in &g.posts { if let Some(m) = station::by_id(p.make) { let s = Spec { variant: 0, long: p.long, house: crate::plan::look(house) }; rigs.entry(m.id).or_insert_with(|| (m, s, m.bones(&s))); } }
        let w = Works::new(&g, rules, seed);
        let mut t = Toy { g, w, seed, trade, rigs, deeds: HashMap::new(), jobs: HashMap::new(), gate: 0, read: 0, lot: 0, order: 0, log: vec![], sum: 0, ends: BTreeMap::new(), came: 0, busy: HashMap::new(), grams: [0; 2], days: vec![], trace: false, goods: common, of: HashMap::new(), lines: [0; 2], wants: vec![], more: 0.35, asked: vec![], failed: [0; 2], fails: 0.04, made: None };
        if t.g.gears.is_some() { t.a_great_morning(); } else { t.morning(frames); }
        t
    }
    /// The same with real people in it, from the first morning on.
    pub fn with(g: Graph, house: u8, seed: u64, trade: Trade, rules: Rules, made: fn(u32) -> (u16, u32, u8)) -> Toy {
        let mut t = Toy::on(g, house, seed, trade, rules);
        t.made = Some(made);
        for q in &mut t.w.flow.toks { if q.c.0.lot != 0 && q.c.0.what != What::Load { let (cm, _, has) = made(q.c.0.lot); (q.c.0.cm, q.c.0.has) = (cm, q.c.0.has & has); } }
        t
    }
    pub(crate) fn dice(&self, a: u64, b: u64) -> f32 {
        self.w.dice(a, b ^ 0x7077)
    }
    /// The number of the n-th thing that the i-th of the row finds on whoever has that lot.
    pub fn thing(&self, lot: u32, i: usize, n: usize) -> u64 {
        mix(self.seed ^ (lot as u64) << 9 ^ (i * 8 + n) as u64)
    }
    pub(crate) fn soul(&mut self, at: u64) -> Docket {
        self.lot += 1;
        self.came += 1;
        let mut r = Dice::new(mix(self.seed ^ at) ^ self.lot as u64);
        let big = r.chance(0.06);
        let has = 3 | Part::LIMBS.iter().filter(|_| r.chance(0.93)).fold(0, |b, p| b | p.bit());
        let d = Docket { what: What::Body, lot: self.lot, some: true, on: r.chance(0.92), walks: has & 0b110000 == 0b110000, grams: if big { 300_000 } else { r.int(38_000, 90_000) as u32 }, grade: r.int(1, 5) as u8, has, cm: if big { 260 } else { r.int(156, 192) as u16 }, worth: r.int(40, 900) as u16, soil: r.int(0, 13) as u8, since: self.w.flow.now, looked: self.w.flow.now, ..Docket::default() };
        let d = match self.made { Some(f) => { let (cm, grams, all) = f(d.lot); Docket { cm, grams, has: d.has & all, walks: d.walks && all & 0b110000 == 0b110000, ..d } } None => d };
        self.grams[0] += d.grams as u64;
        d
    }
    pub(crate) fn body(&mut self) -> Docket {
        let mut d = self.soul(0xB0D);
        self.came -= 1;
        (d.some, d.on, d.walks, d.what, d.has) = (false, false, false, What::Trunk, d.has & !1);
        d.grade = d.grade.min(3);
        d
    }
    pub(crate) fn load(&mut self) -> Docket {
        self.lot += 1;
        self.grams[0] += 40_000;
        Docket { what: What::Load, lot: self.lot, grams: 40_000, since: self.w.flow.now, looked: self.w.flow.now, ..Docket::default() }
    }
    fn letter(&self, d: &Docket) -> Letter {
        let x = self.dice(d.lot as u64, 11);
        // (where the careful bays stand about, more of them are taken apart with care)
        let [more, cubes] = ["undoer", "cuber"].map(|s| if self.w.rules.full { 1.0 + 3.0 * self.w.hungry(&self.g, s) } else { 1.0 });
        let v: [(Letter, f32); 8] = if d.some { [(Letter::W, 0.05), (Letter::A, 0.24 * more), (Letter::B, 0.22), (Letter::C, 0.25 * cubes), (Letter::D, 0.04), (Letter::H, 0.12 * more), (Letter::S, 0.05), (Letter::K, 0.05)] }
            else { [(Letter::A, if d.grade >= 3 { 0.30 * more } else { 0.0 }), (Letter::B, 0.32), (Letter::C, 0.24 * cubes), (Letter::X, 0.20), (Letter::X, 0.0), (Letter::X, 0.0), (Letter::X, 0.0), (Letter::X, 0.0)] };
        let mut k = x * v.iter().map(|l| l.1).sum::<f32>();
        for (l, w) in v { if k < w { return l; } k -= w; }
        Letter::B
    }
    /// The first morning: whoever is there hangs all along the Line, and wall, pegs and stack are full of people and parts with a past.
    fn morning(&mut self, frames: usize) {
        let ring: Vec<_> = self.g.ways.iter().enumerate().filter(|(_, w)| w.main && w.kind == crate::flow::Kind::Rail && !w.id.starts_with("loop")).map(|(i, w)| (i as Tr, w.um, w.mm_s)).collect();
        let all: f64 = ring.iter().map(|w| w.1 as f64 / w.2 as f64).sum();
        for i in 0..frames {
            // (as time goes by, evenly: twice as far apart where it goes twice as fast)
            let mut x = (i as f64 + 0.35 * self.dice(i as u64, 1) as f64) / frames as f64 * all;
            let k = self.dice(i as u64, 2);
            let mut d = if k < 0.42 { self.soul(1) } else if k < 0.66 { self.body() } else { Docket::default() };
            if d.what != What::Frame { d.framed = true; d.letter = self.letter(&d); d.clip("strip"); d.clip("sorter"); d.since = 0; if d.letter == Letter::K { d.letter = Letter::A; } }
            let id = self.w.flow.add(Where::Floor, None, Bare(d));
            for (t, um, v) in &ring { let long = *um as f64 / *v as f64; if x < long { self.w.flow.put_at(id, *t, (x * *v as f64) as u32); break; } x -= long; }
        }
        let keep = |t: &mut Toy, s: &str, n: usize, f: &dyn Fn(&mut Toy) -> Docket| { if let Some(s) = t.g.find(s) { for _ in 0..n { let d = f(t); let id = t.w.flow.add(Where::Floor, None, Bare(d)); t.w.keep(s, id, None); } } };
        keep(self, "hang", 5, &|_| Docket::default());
        let big = self.trade.souls > 3.0;
        keep(self, "vault", if big { 60 } else { 26 }, &|t| { let mut d = t.soul(3); let g = d.grams; (d.what, d.has, d.walks, d.grams) = (What::Head, 1, false, g / 10); t.grams[0] -= (g - g / 10) as u64; for c in ["strip", "sorter", "header", "headline", "exam", "vault"] { d.clip(c); } d.looked = (t.dice(d.lot as u64, 9) * 2.4e6) as Ms; d });
        keep(self, "pegs", 48, &|t| { let mut d = t.soul(4); t.came -= 1; let g = d.grams; let p = Part::LIMBS[t.lot as usize % 4]; (d.what, d.some, d.on, d.walks, d.has, d.grams) = (What::Limb, false, false, false, p.bit(), g / 12); t.grams[0] -= (g - g / 12) as u64; if t.lot % 9 == 0 { (d.what, d.has, d.grade) = (What::Trunk, 2, 4); } d });
        keep(self, "stacker", if big { 34 } else { 14 }, &|t| { let mut d = t.soul(5); (d.what, d.walks) = (What::Cube, false); d.clip("cuber"); d });
        keep(self, "magnet", 5, &|t| t.load());
        keep(self, "hopper", 6, &|t| t.load());
        keep(self, "headline", 0, &|t| t.load());
        // ---- and heads on the ring
        let n = if big { 14 } else { 6 };
        for i in 0..n { let mut d = self.soul(6); let g = d.grams; (d.what, d.has, d.walks, d.grams) = (What::Head, 1, false, g / 10); self.grams[0] -= (g - g / 10) as u64; let id = self.w.flow.add(Where::Floor, None, Bare(d)); let t = self.g.tr("ring21.6"); let _ = i; if self.w.flow.room(&self.g, t) { let um = self.g.ways[t as usize].um; self.w.flow.put_at(id, t, um / n * i); } else { let s = self.g.st("vault"); self.w.keep(s, id, None); } }
    }
    fn arrives(&mut self) {
        let s = self.g.st("weigh");
        if self.w.flow.posts[s as usize].run.is_some() || !self.w.flow.runs(&self.g, s as usize) || self.gate == 0 { return; }
        // (whoever comes up again goes over the scales first)
        if self.w.flow.first(&self.g, self.g.tr("receive.weigh")).is_some() { return; }
        // (nobody knows yet whether whoever is next can stand: there has to be room on either way)
        let [row, down] = ["weigh.porter", "weigh.receive"].map(|w| self.g.tr(w));
        if !self.w.flow.room(&self.g, row) || !self.w.flow.room(&self.g, down) { return; }
        self.gate -= 1;
        let mut d = self.soul(7);
        // (some come from another house, that has not got the time for them: they have been through their pockets there, and have their letter)
        let read = self.read > 0;
        self.read -= read as u32;
        if read || self.w.rules.full && self.dice(d.lot as u64, 13) < 0.35 { d.clip("strip"); d.clip("sorter"); d.letter = if self.dice(d.lot as u64, 14) < 0.7 { Letter::A } else { Letter::B }; }
        let k = self.dice(d.lot as u64, 12);
        // (whoever stands on their own feet, and has not been through their pockets, goes through the row; and has with them what people have with them)
        let t = if d.goes_through_the_row() { row } else { down };
        if t == row { d.pockets = std::array::from_fn(|i| (self.dice(d.lot as u64, 15 + i as u64).powi(2) * 7.0) as u8); }
        let id = self.w.flow.add(Where::Floor, None, Bare(d));
        let o = Offer { option: if k < 0.6 { "sell" } else if k < 0.75 { "trade" } else if k < 0.9 { "leave" } else { "keep" }, toks: vec![id], owes: vec![t], weight: 1.0, ..Offer::default() };
        self.begins(s, o);
    }
    fn beat(&mut self) {
        if self.g.gears.is_some() { return self.a_great_beat(); }
        let now = self.w.flow.now;
        let (k, hour) = (now / BEAT, (now % DAY) / (DAY / 24));
        let per = |n: f32| n / 480.0;
        if self.dice(k, 20) < per(self.trade.souls) * if (7..20).contains(&hour) { 1.7 } else { 0.2 } { self.gate += 1; }
        self.arrives();
        if self.w.rules.full { self.runs_low(); }
        // ---- the cart: what is nobody's
        if self.w.rules.full {} else if self.dice(k, 21) < per(self.trade.bodies) && self.w.waiting(false) < 2 * self.w.rules.keep[1] as usize && self.w.flow.kept(self.g.st("hang")).count() > 2 {
            let t = self.g.tr("receive.hang");
            if self.w.flow.room(&self.g, t) { let d = self.body(); let id = self.w.flow.add(Where::Floor, None, Bare(d)); self.w.flow.put(id, t); *self.ends.entry("(bodies)".into()).or_default() += 1; }
        }
        if !self.w.rules.full && self.dice(k, 22) < per(self.trade.loads) { let t = self.g.tr("yard.hopper"); if self.w.flow.room(&self.g, t) { let d = self.load(); let id = self.w.flow.add(Where::Floor, None, Bare(d)); self.w.flow.put(id, t); } }
        // ---- somebody wants something
        for i in 0..6 { if self.dice(k, 30 + i as u64) < per(self.trade.orders[i]) { self.asks(i); } }
        if now % (DAY / 8) == 0 { self.w.rules.short = self.w.rules.short.saturating_add(2).min(10); }
        self.w.keeps_house(&self.g);
        self.w.calls(&self.g);
        let f = &self.w.flow;
        self.of.retain(|t, _| f.get(*t).is_some());
        // ---- what is stuck: somebody comes with an iron bar
        for s in 0..self.w.flow.posts.len() { if self.w.flow.posts[s].stuck && self.dice(k, 40 + s as u64) < 0.06 { self.w.flow.posts[s].stuck = false; *self.ends.entry("(freed)".into()).or_default() += 1; } }
    }
    /// At full stretch the house is fed as it eats: whenever it runs low more come in.
    fn runs_low(&mut self) {
        let a = self.w.runs_low(&self.g, self.gate as usize);
        self.read += a.read as u32;
        for _ in 0..a.souls + a.read { self.gate += 1; }
        if a.body { let t = self.g.tr("receive.hang"); let d = self.body(); let id = self.w.flow.add(Where::Floor, None, Bare(d)); self.w.flow.put(id, t); *self.ends.entry("(bodies)".into()).or_default() += 1; }
        if a.load { let t = self.g.tr("yard.hopper"); let d = self.load(); let id = self.w.flow.add(Where::Floor, None, Bare(d)); self.w.flow.put(id, t); }
    }
    fn asks(&mut self, i: usize) {
        let now = self.w.flow.now;
        let pick = |t: &Toy, s: &str, ok: &dyn Fn(&Docket) -> bool| -> Option<Tok> { let s = t.g.find(s)?; let v: Vec<Tok> = t.w.flow.kept(s).filter(|(_, k)| k.c.0.errand == Errand::None && ok(&k.c.0)).map(|(_, k)| k.id).collect(); (!v.is_empty()).then(|| v[(t.dice(now, 60 + i as u64) * v.len() as f32) as usize]) };
        self.order += 1;
        let o = self.order;
        let set = |t: &mut Toy, k: Tok, e: Errand, how: &str| { let d = &mut t.w.flow.tok_mut(k).c.0; (d.errand, d.order, d.how) = (e, o, how.into()); };
        match i {
            0 => if let Some(k) = pick(self, "vault", &|d| d.on) { set(self, k, Errand::Graft, if o % 7 == 0 { "out" } else { "" }); },
            1 => if station::by_id("copyist").is_none() {} else if let Some(k) = pick(self, "vault", &|d| d.on) { set(self, k, Errand::Copy, ["true", "gentle", "knows", "moved", "part"][o as usize % 5]); },
            2 => {
                // (a trunk and as many limbs as there are)
                if self.w.flow.toks.iter().any(|t| t.c.0.errand == Errand::Rebuild) { return; }
                let Some(t) = pick(self, "pegs", &|d| d.what == What::Trunk) else { return };
                let Some(h) = pick(self, "vault", &|_| true) else { return };
                set(self, t, Errand::Rebuild, "");
                for p in Part::LIMBS { if let Some(l) = pick(self, "pegs", &|d| d.what == What::Limb && d.has == p.bit()) { set(self, l, Errand::Rebuild, ""); } }
                set(self, h, Errand::Rebuild, "");
            }
            3 => if let Some(k) = pick(self, if o % 3 == 0 { "stacker" } else { "vault" }, &|_| true) { set(self, k, Errand::Store, ""); },
            // (somebody has come for somebody who hangs on the Line)
            4 => { let v: Vec<Tok> = self.w.flow.toks.iter().filter(|t| t.c.0.framed && t.c.0.some && t.c.0.errand == Errand::None && matches!(t.at, Where::On(_))).map(|t| t.id).collect(); if !v.is_empty() { let k = v[(self.dice(now, 61) * v.len() as f32) as usize]; set(self, k, Errand::Owner, ""); self.w.flow.tok_mut(k).to = None; } }
            _ => { let v: Vec<Tok> = self.w.flow.toks.iter().filter(|t| t.c.0.framed && t.c.0.some && !t.c.0.big() && t.c.0.errand == Errand::None && t.to.is_none() && matches!(t.at, Where::On(_))).map(|t| t.id).collect(); if self.g.find("book").is_some() && !v.is_empty() { let k = v[(self.dice(now, 62) * v.len() as f32) as usize]; set(self, k, Errand::Book, ""); } }
        }
    }
    pub(crate) fn begins(&mut self, s: St, o: Offer) {
        let post = self.g.posts[s as usize].clone();
        if o.option == crate::works_great::BY {
            // (they are let by, and nothing is done to them)
            let long = self.w.flow.pulse.beat() as Ms * crate::works_great::BYS;
            self.w.begin(&self.g, s, &o, long, vec![], None);
            self.deeds.insert(s, vec![]);
            return;
        }
        let Some((make, spec, rig)) = self.rigs.get(post.make) else { return };
        let Some(option) = make.option(o.option) else { return };
        let who = o.toks.first().map(|t| self.w.flow.tok(*t).c.0.clone()).unwrap_or_default();
        let n = self.w.jobs;
        let mut r = Dice::new(mix(self.seed ^ n << 8 ^ s as u64));
        let has = match who.what { What::Body | What::Trunk | What::Head => who.has, What::Limb | What::Cube | What::Load | What::Ware => (!o.toks.is_empty()) as u8 * 3, What::Work => if post.make == "graft" { 1 } else { who.has }, What::Frame | What::Table => 0 };
        let j = Job { option, seed: r.next(), has, tall: (who.cm as f32 / 100.0).clamp(0.5, 3.0), grade: who.grade.max(1), awake: who.on, cruel: (relish(post.make) * (1.0 - 0.8 * self.w.rules.haste) + 0.15 * r.f()).min(1.0), fight: r.f() * who.on as u8 as f32, much: { let x = r.f(); o.much.unwrap_or(x) }, many: o.many, place: o.place, kind: o.kind, beat: self.w.flow.pulse.last(self.w.flow.now).0 as u32, ..Job::default() };
        let mut j = j;
        if let Some(i) = ROW.iter().position(|r| *r == post.id) {
            for (n, t) in j.things.iter_mut().enumerate().take(who.pockets[i] as usize) { *t = station::Thing { from: if i > 0 { 1 + n as u8 % 12 } else if n == 0 { station::from::HAND_R } else { station::from::BAG }, ..(self.goods)(self.thing(who.lot, i, n)) }; }
        }
        if post.id == "broker" {
            let mut owes: Vec<&str> = vec![];
            let mut full = self.w.flow.kept(s).count();
            for (n, t) in &o.things {
                let to = self.w.sends_off(&self.g, s, *t, &owes, full);
                full += (to == out::CRATE) as usize;
                owes.extend(match to { out::STORE => Some("broker.store"), out::HALL => Some("broker.hall"), _ => None });
                let is = if to == out::HALL { station::Thing { size: [0.24, 0.29, 0.26], mass: 5.0, sort: station::sort::SOMEBODY, ..station::Thing::default() } } else { (self.goods)(self.of.get(t).copied().unwrap_or(*t as u64)) };
                if let Some(q) = j.things.get_mut(*n as usize) { *q = station::Thing { to, ..is }; }
            }
        }
        // (a machine that somebody is still at work on may not be able to say what it would do: then it does nothing to them, and that is written down)
        let score = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (make.score)(rig, spec, &j))).unwrap_or_else(|_| { let mut s = crate::score::Score::new(rig, j.seed); s.end(10.0); s });
        if score.cues.is_empty() && score.long == 10.0 { *self.ends.entry(format!("(NO SCORE: {}.{} of {:?} {has:b})", post.id, o.option, who.what)).or_default() += 1; }
        let hinge = score.cues.iter().find(|c| matches!(c.what, Cue::Deed(Deed::Off(Part::Head, _)))).map(|c| c.t);
        let quick = if self.g.gears.is_some() { self.w.slow(&self.g, s, score.long, hinge) } else if self.w.rules.full { self.w.quicker(&self.g, s) } else { 1.0 };
        let ms = |t: f32| (t as f64 * 1000.0 * quick as f64).round() as Ms;
        let mut v: Vec<(Ms, Deed)> = score.cues.iter().filter_map(|c| if let Cue::Deed(d) = c.what { Some((ms(c.t), d)) } else { None }).collect();
        v.sort_by_key(|d| d.0);
        let long = ms(score.long).max(100);
        // (one job in two hundred sticks)
        let jam = (r.f() < if self.g.gears.is_some() { self.w.sticks(&self.g, s) } else { 0.005 }).then_some(long / 2);
        self.log.push((self.w.flow.now, s, o.option));
        *self.busy.entry(s).or_default() += long;
        self.w.begin(&self.g, s, &o, long, v.iter().map(|d| d.0).collect(), jam);
        self.deeds.insert(s, v);
        self.jobs.insert(s, (n, o.option, j));
        if self.trace { println!("{:8.1} {:9} {:9} {:?}", self.w.flow.now as f64 / 1e3, post.id, o.option, who.what); }
    }
    fn idle(&mut self, s: St) {
        for l in self.w.settles(&self.g, s) { self.left(s, l); }
        if self.w.flow.posts[s as usize].run.is_some() { return; }
        if self.g.posts[s as usize].id == "weigh" { self.arrives(); if self.w.flow.posts[s as usize].run.is_some() { return; } } else if self.g.posts[s as usize].make == "weigh" { return self.steps_on(s); }
        let mut v = self.w.offers(&self.g, s);
        if v.is_empty() { return; }
        self.w.varies(&self.g, s, &mut v);
        let make = self.g.posts[s as usize].make;
        let mut r = Dice::new(mix(self.seed ^ self.w.jobs.wrapping_mul(977) ^ (s as u64) << 40));
        let relish = r.f();
        let w: Vec<f32> = v.iter().map(|o| o.weight * suits(make, o.option, relish, self.w.rules.haste, self.w.rules.mercy)).collect();
        let k = r.weighted(&w);
        self.begins(s, v.swap_remove(k));
    }
    fn deed(&mut self, s: St, n: u8) {
        let Some(d) = self.deeds.get(&s).and_then(|v| v.get(n as usize)).map(|d| d.1) else { return };
        let id = self.g.posts[s as usize].make;
        let option = self.w.did_last(s).to_string();
        self.sum = mix(self.sum ^ mix((s as u64) << 8 | n as u64) ^ self.w.flow.now);
        let first = self.w.flow.posts[s as usize].run.as_ref().and_then(|r| r.toks.first().copied()).filter(|t| *t != 0);
        let did = self.w.deed(&self.g, s, &option, d);
        match did {
            Did::Off { from, part, is } => { self.shares(from, part, is); if self.g.gears.is_some() { self.is_wanted(is); } }
            Did::Took { from, k } => {
                let left = ROW.iter().position(|r| *r == id).map_or(0, |i| self.w.flow.tok(from).c.0.pockets[i]);
                for k in if k == 255 { (0..left).collect::<Vec<_>>() } else { vec![k] } {
                    // (one in forty is a head that was in the bag, and that is somebody)
                    let x = self.dice((from as u64) << 8 | k as u64, 19);
                    let goes = match x { x if x < 0.52 => out::STORE, x if x < 0.62 => out::BOX, x if x < 0.72 => out::STOVE, x if x < 0.82 => out::CRATE, x if x < 0.86 => out::SHELF, x if x < 0.885 => out::HALL, _ => out::MOUTH };
                    let grams = 100 + (x * 4000.0) as u32;
                    self.grams[0] += grams as u64;
                    let (lot, i) = (self.w.flow.tok(from).c.0.lot, ROW.iter().position(|r| *r == id).unwrap_or(0));
                    let t = self.w.takes_off(&self.g, s, from, k, grams, goes);
                    self.of.insert(t, self.thing(lot, i, k as usize));
                    if goes == out::HALL { let d = &mut self.w.flow.tok_mut(t).c.0; (d.what, d.some, d.on, d.has) = (What::Head, true, true, 1); self.came += 1; }
                    *self.ends.entry("(taken off them)".into()).or_default() += 1;
                }
            }
            Did::Gave { k, .. } => if let Some(t) = self.w.flow.posts[s as usize].run.as_ref().and_then(|r| r.things.iter().find(|t| t.0 == k)).map(|t| t.1) { let c = self.w.flow.gone(t); self.grams[1] += c.0.grams as u64; },
            Did::Put { it, out: n } => if n == out::CRATE { self.w.keep(s, it, None); } else { let c = self.w.flow.gone(it); self.grams[1] += c.0.grams as u64; *self.ends.entry(format!("(by the broker: {n})")).or_default() += 1; },
            Did::Through(t) => {
                // (somebody has gone in head and all; or the claw had the head first)
                let k = self.w.flow.tok(t).c.0.clone();
                if k.some && k.has & 1 == 1 && k.what == What::Body && matches!(id, "jaws" | "shredder") && matches!(option.as_str(), "chew" | "crack" | "spare") { if let Some(h) = self.w.comes_off(s, t, Part::Head, 7) { self.shares(t, Part::Head, h); } }
                let k = self.w.flow.tok(t).c.0.clone();
                if k.some && matches!(id, "jaws" | "shredder" | "furnace" | "hat" | "old") { *self.ends.entry(format!("ended: {id}")).or_default() += 1; }
                let all: Vec<Tok> = self.w.flow.posts[s as usize].run.as_ref().map(|r| r.toks.clone()).unwrap_or_default();
                for (i, x) in all.into_iter().filter(|x| *x != 0).enumerate() {
                    if i > 0 && matches!(id, "cuber" | "mangle") {
                        // (several in one cube)
                        let g = std::mem::take(&mut self.w.flow.tok_mut(x).c.0.grams);
                        let some = std::mem::take(&mut self.w.flow.tok_mut(x).c.0.some);
                        self.w.flow.tok_mut(t).c.0.grams += g;
                        if some { *self.ends.entry("two in one".into()).or_default() += 1; }
                    }
                    self.w.through(&self.g, s, x);
                }
            }
            Did::Nothing => match (id, d) {
                ("strip", Deed::Strip(x)) if x > 0.0 => { let t = self.w.made(s, 20 + n, Docket { what: What::Ware, ..Docket::default() }); self.w.leaves(&self.g, s, t, Some(1)); }
                ("sorter", Deed::Serve(_)) if self.g.gears.is_some() => if let Some(t) = first { self.is_read(t); },
                ("sorter", Deed::Serve(_)) => if let Some(t) = first { let l = self.letter(&self.w.flow.tok(t).c.0.clone()); let d = &mut self.w.flow.tok_mut(t).c.0; if d.letter == Letter::None { d.letter = l; } },
                ("copyist", Deed::Copy | Deed::Begin) if option == "moved" && self.g.gears.is_some() => if let Some(t) = first { self.moves_over(s, t); },
                // (some of what has been ordered does not do what it is for)
                ("proof", Deed::Wrong(_) | Deed::Serve(_)) if self.g.gears.is_some() && first.is_some_and(|t| self.w.flow.tok(t).c.0.order != 0) && (matches!(d, Deed::Wrong(_)) || self.dice(self.w.jobs, 76) < self.fails) => if let Some(t) = first {
                    let (order, twice) = (self.w.flow.tok(t).c.0.order, self.w.is_not_good_enough(t));
                    self.failed[twice as usize] += 1;
                    // (the money is given back for it, and nobody waits any longer)
                    if twice { if let Some(a) = self.asked.iter_mut().find(|a| a.0 == order) { a.1 = a.1.saturating_sub(1); } self.asked.retain(|a| a.1 > 0); }
                },
                (_, Deed::Quiet) => if let Some(t) = first { self.w.flow.tok_mut(t).c.0.on = false; },
                (_, Deed::Wake) => if let Some(t) = first { self.w.flow.tok_mut(t).c.0.on = true; },
                ("copyist", Deed::Copy | Deed::Begin) if option != "moved" && self.w.flow.posts[s as usize].run.as_ref().is_some_and(|r| r.toks.len() == 1) => if let Some(t) = first { let d = Docket { some: true, on: true, grams: 0, ..self.w.flow.tok(t).c.0.clone() }; self.w.flow.born(s, None, Bare(d)); self.came += 1; },
                ("furnace", Deed::Serve(1)) => {
                    let v: Vec<Tok> = self.w.flow.posts[s as usize].run.as_ref().map(|r| r.things.iter().map(|t| t.1).collect()).unwrap_or_default();
                    let grams: u32 = v.iter().map(|t| std::mem::take(&mut self.w.flow.tok_mut(*t).c.0.grams)).sum();
                    let now = self.w.flow.now;
                    self.w.made(s, 0, Docket { what: What::Load, grams, since: now, looked: now, ..Docket::default() });
                }
                ("cast", Deed::Serve(_)) => if let Some(t) = first {
                    let all = std::mem::take(&mut self.w.flow.tok_mut(t).c.0.grams);
                    let n = if option == "hooks" { 3 } else { 4 };
                    for i in 0..n { let grams = all / n + if i == 0 { all % n } else { 0 }; self.w.made(s, i as u8, Docket { what: What::Ware, grams, ..Docket::default() }); }
                },
                ("book", Deed::Serve(1 | 2)) if option != "iron" => { let v: Vec<Tok> = self.w.flow.posts[s as usize].run.as_ref().map(|r| r.things.iter().map(|t| t.1).collect()).unwrap_or_default(); let grams = v.iter().map(|t| std::mem::take(&mut self.w.flow.tok_mut(*t).c.0.grams)).sum(); self.w.made(s, 0, Docket { what: What::Ware, grams, ..Docket::default() }); }
                ("rebuild", Deed::Serve(2)) => if let Some(t) = first { let yes = self.dice(t as u64, 70) < 0.6; let d = &mut self.w.flow.tok_mut(t).c.0; if yes { d.how = "staff".into(); } else { d.letter = Letter::B; } },
                ("rebuild", Deed::Serve(0 | 1)) => if let Some(t) = first {
                    let v: Vec<Tok> = self.w.flow.posts[s as usize].run.as_ref().map(|r| r.things.iter().map(|t| t.1).collect()).unwrap_or_default();
                    let (mut grams, mut has) = (0, 0);
                    for x in v { let d = &mut self.w.flow.tok_mut(x).c.0; grams += std::mem::take(&mut d.grams); has |= d.has; }
                    let d = &mut self.w.flow.tok_mut(t).c.0;
                    (d.what, d.has, d.walks) = (What::Body, d.has | has, true); d.grams += grams;
                },
                _ => {}
            },
        }
    }
    fn shares(&mut self, from: Tok, part: Part, is: Tok) {
        let all = self.w.flow.tok(from).c.0.grams;
        let n = (all as f32 * match part { Part::Head => 0.10, Part::ArmL | Part::ArmR => 0.08, Part::LegL | Part::LegR => 0.14, _ => 0.4 }) as u32;
        self.w.flow.tok_mut(from).c.0.grams = all - n;
        self.w.flow.tok_mut(is).c.0.grams = n;
    }
    fn left(&mut self, s: St, l: Left<Bare>) {
        let id = self.g.posts[s as usize].id;
        let option = self.w.did_last(s).to_string();
        let (how, d) = match l { Left::Front(c) => ("out at the front", c.0), Left::Store(c) => ("up to the Store", c.0), Left::Walks(c) => ("works there now", c.0), Left::Used(c) => ("used", c.0), Left::Hall(c) => ("up in the hall again", c.0) };
        self.grams[1] += d.grams as u64;
        if d.some {
            self.days.push((self.w.flow.now - d.since) as f32 / DAY as f32);
            *self.ends.entry(if how == "used" { format!("used at {id}: {option}") } else { format!("{how}: {:?}", d.what) }).or_default() += 1;
        } else if d.what != What::Frame { *self.ends.entry(format!("({how}: {:?} of {id})", d.what)).or_default() += 1; }
    }
    /// Somebody is put before a station, and it does that with them, now: for whoever wants to look at it. No, if it is busy, or cannot.
    pub fn tries(&mut self, id: &str, option: &str) -> Option<Tok> {
        if id == "weigh" {
            // (somebody is always waiting there, and comes in as soon as there is room for them)
            self.gate = self.gate.max(1);
            return None;
        }
        if let Some(i) = ROW.iter().position(|r| *r == id) { return self.tries_in_the_row(i, option); }
        if id == "broker" { return self.tries_the_broker(option); }
        let (s, t) = (self.g.find(id)?, self.g.find_way(&format!("in.{id}"))?);
        if self.w.flow.posts[s as usize].run.is_some() || !self.w.flow.lanes[t as usize].q.is_empty() { return None; }
        let mut d = self.soul(0x7213 ^ self.w.jobs);
        (d.framed, d.on, d.letter, d.has, d.begun) = (self.g.ways[t as usize].kind == crate::flow::Kind::Rail, true, Letter::A, crate::body::WHOLE, true);
        d.clip("strip");
        d.clip("sorter");
        if !d.framed { (d.what, d.has, d.walks, d.grams) = (What::Head, 1, false, d.grams / 10); }
        let um = self.g.ways[t as usize].um;
        let k = self.w.flow.add(Where::Floor, Some(s), Bare(d));
        self.w.flow.put_at(k, t, um);
        let o = self.w.offers(&self.g, s).into_iter().find(|o| o.option == option || option.is_empty());
        match o { Some(o) => { self.begins(s, o); Some(k) } None => { self.w.flow.gone(k); None } }
    }
    /// The same in the row behind the Intake: somebody who can stand, with a few things in every pocket that nobody has been through yet, comes on their plate.
    fn tries_in_the_row(&mut self, i: usize, option: &str) -> Option<Tok> {
        let (s, t) = (self.g.find(ROW[i])?, self.g.find_way(["weigh.porter", "porter.magpie", "magpie.rattle", "rattle.locks"][i])?);
        if self.w.flow.posts[s as usize].run.is_some() || !self.w.flow.lanes[t as usize].q.is_empty() { return None; }
        let mut d = self.soul(0x7213 ^ self.w.jobs);
        (d.on, d.has, d.walks) = (true, crate::body::WHOLE, true);
        let of = d.lot;
        d.pockets = std::array::from_fn(|k| if k < i { 0 } else { 2 + (self.dice(of as u64, 15 + k as u64) * 3.5) as u8 });
        let n = d.pockets[i];
        let k = self.w.flow.add(Where::Floor, None, Bare(d));
        self.w.flow.put_at(k, t, self.g.ways[t as usize].um);
        let Some(o) = self.w.offers_to(&self.g, s, true).into_iter().find(|o| o.option == option || option.is_empty()) else { self.w.flow.gone(k); return None };
        let gives = matches!(o.option, "back" | "nest");
        self.begins(s, o);
        // (what is to be given back lies in there already)
        if gives { for n in 0..n { let t = self.has_a_thing(Some((s, n)), of, i, n as usize); self.of.insert(t, self.thing(of, i, n as usize)); } }
        Some(k)
    }
    /// And the one at the end of the belt: a handful of what somebody had with them comes along.
    fn tries_the_broker(&mut self, option: &str) -> Option<Tok> {
        let (s, t) = (self.g.find("broker")?, self.g.find_way(crate::works::TRAY)?);
        if self.w.flow.posts[s as usize].run.is_some() || !self.w.flow.lanes[t as usize].q.is_empty() { return None; }
        self.lot += 1;
        let (lot, end, pitch) = (self.lot, self.g.ways[t as usize].um, self.g.ways[t as usize].pitch);
        let mut first = None;
        for n in 0..3 + (self.dice(lot as u64, 27) * 4.0) as usize {
            let k = self.has_a_thing(None, lot, n % 4, n);
            self.of.insert(k, self.thing(lot, n % 4, n));
            self.w.flow.put_at(k, t, end - n as u32 * pitch);
            first = first.or(Some(k));
        }
        if let Some(o) = self.w.offers_to(&self.g, s, true).into_iter().find(|o| o.option == option || option.is_empty()) { self.begins(s, o); }
        first
    }
    /// One of somebody's things, with a docket of its own: in a machine, as such a number of its score, or nowhere yet.
    fn has_a_thing(&mut self, at: Option<(St, u8)>, lot: u32, i: usize, n: usize) -> Tok {
        let x = self.dice(self.thing(lot, i, n), 19);
        let goes = match x { x if x < 0.52 => out::STORE, x if x < 0.62 => out::BOX, x if x < 0.72 => out::STOVE, x if x < 0.82 => out::CRATE, x if x < 0.86 => out::SHELF, _ => out::MOUTH };
        let d = Docket { what: What::Ware, lot, grams: 100 + (x * 4000.0) as u32, goes, since: self.w.flow.now, looked: self.w.flow.now, ..Docket::default() };
        self.grams[0] += d.grams as u64;
        match at { Some((s, k)) => self.w.made(s, k, d), None => self.w.flow.add(Where::Floor, None, Bare(d)) }
    }
    pub fn run(&mut self, until: Ms) {
        while let Some(h) = self.w.next(&self.g, until) {
            match h {
                Hap::Beat => self.beat(),
                Hap::Idle(s) => self.idle(s),
                Hap::Deed(s, n) => self.deed(s, n),
                Hap::Over(s) => { if self.g.gears.is_some() { self.counts(s); } self.sum = mix(self.sum ^ mix((s as u64) << 16) ^ self.w.flow.now); for l in self.w.over(&self.g, s) { self.left(s, l); } self.deeds.remove(&s); }
                Hap::Door(_, s) => { for l in self.w.settles(&self.g, s) { self.left(s, l); } }
                Hap::Past(t, n) => if self.g.nodes[n as usize] == "foot" { self.w.flow.tok_mut(t).c.0.rounds += 1; },
                Hap::Jammed(_) => *self.ends.entry("(stuck)".into()).or_default() += 1,
            }
        }
    }
    /// Everybody who ever came is there, or has gone by one of the ways out.
    pub fn souls(&self) -> i64 {
        let there = self.w.flow.toks.iter().filter(|t| t.c.0.some).count() as i64;
        let gone: i64 = self.ends.iter().filter(|(k, _)| !k.starts_with('(')).map(|(_, n)| *n as i64).sum();
        there + gone - self.came as i64
    }
    pub fn mass(&self) -> i64 {
        self.w.flow.toks.iter().map(|t| t.c.0.grams as i64).sum::<i64>() + self.w.holds() + self.grams[1] as i64 - self.grams[0] as i64
    }
    /// Half a day with somebody at the levers; then all is put right, and a day later it has to go as before. Panics if it does not. Says what time it is then.
    pub fn sabotage(&mut self, from: Ms, seed: u64) -> Ms {
        let frames = self.w.frames();
        let mut r = Dice::new(seed);
        let mut now = from;
        for k in 0..30 {
            let (a, b) = (r.below(self.g.ways.len()), r.below(self.g.posts.len()));
            if r.chance(0.5) { self.w.flow.lanes[a].halt ^= true; }
            if r.chance(0.5) { self.w.flow.posts[b].halt ^= true; }
            if r.chance(0.12) { self.w.flow.power ^= 1 << r.below(7); }
            if r.chance(0.15) { let f = self.g.posts[b].floor; if let Some(i) = self.w.flow.still.iter().position(|x| *x == f) { self.w.flow.still.remove(i); } else { self.w.flow.still.push(f); } }
            // ---- and somebody is had out of wherever they are; and brought back to the gate, or not
            if r.chance(0.3) {
                let v: Vec<Tok> = self.w.flow.toks.iter().filter(|t| t.c.0.some).map(|t| t.id).collect();
                let id = *r.pick(&v);
                let c = self.w.taken(&self.g, id);
                self.grams[1] += c.0.grams as u64;
                *self.ends.entry("carried off".into()).or_default() += 1;
            }
            now += (r.f() * 80_000.0) as Ms;
            self.run(now);
            self.w.sound(&self.g).unwrap_or_else(|e| { self.dump(); panic!("{seed}/{k}: {e}") });
            assert_eq!((self.souls(), self.mass(), self.w.frames()), (0, 0, frames), "{seed}/{k}");
        }
        self.w.flow.lanes.iter_mut().for_each(|l| l.halt = false);
        self.w.flow.posts.iter_mut().for_each(|p| p.halt = false);
        (self.w.flow.power, self.w.flow.still) = (255, vec![]);
        now += DAY;
        self.run(now);
        now += DAY / 2;
        self.run(now);
        let n = self.at_work(now - DAY / 2, now).len();
        if n < 20 { self.dump(); panic!("{seed}: a day later only {n} stations are at work: {:?}", self.at_work(now - DAY / 2, now).into_iter().map(|s| self.g.posts[s as usize].id).collect::<Vec<_>>()); }
        now
    }
    /// How many stations have begun something between two moments.
    pub fn at_work(&self, from: Ms, to: Ms) -> BTreeSet<St> {
        self.log.iter().filter(|l| l.0 >= from && l.0 < to).map(|l| l.1).collect()
    }
    pub fn dump(&self) {
        println!("-- at {:.3} days", self.w.flow.now as f64 / DAY as f64);
        let c = |t: Tok| { let d = &self.w.flow.tok(t).c.0; format!("{}{:?}{}{}{}", if d.some { "*" } else { "" }, d.what, if d.letter != Letter::None { format!(":{}", d.letter.letter()) } else { String::new() }, if d.errand != Errand::None { format!("/{:?}#{}", d.errand, d.order) } else { String::new() }, if d.begun { "!" } else { "" }) };
        for (i, l) in self.w.flow.lanes.iter().enumerate() {
            if l.q.is_empty() && l.owed == 0 { continue; }
            let w = &self.g.ways[i];
            println!("  {:16} owed {} of {:2}: {}", w.id, l.owed, w.cap, l.q.iter().map(|q| format!("{}@{:.1}{}{}", c(q.0), q.1 as f64 / 1e6, if q.1 == w.um { "|" } else { "" }, self.w.flow.tok(q.0).to.map_or(String::new(), |s| format!(">{}", self.g.posts[s as usize].id)))).collect::<Vec<_>>().join("  "));
        }
        for (i, p) in self.w.flow.posts.iter().enumerate() {
            let kept = self.w.flow.kept(i as St).count();
            if let Some(r) = &p.run { println!("  [{}] {} {:.0}/{:.0} s{}{}{} {:?} keeps {kept}", self.g.posts[i].id, self.w.did_last(i as St), r.t as f64 / 1e3, r.long as f64 / 1e3, if p.halt { " HALT" } else { "" }, if p.stuck { " STUCK" } else { "" }, if r.over { " over" } else { "" }, r.toks.iter().filter(|t| **t != 0).map(|t| c(*t)).collect::<Vec<_>>()); }
            else if kept > 0 { println!("  [{}] keeps {kept}", self.g.posts[i].id); }
        }
    }
}
/// How much those who usually have the lever there like it: the Mason wants to go home, and the Sister cannot bear it.
fn relish(make: &str) -> f32 {
    match make { "hang" => 0.85, "lamps" => 0.02, "pull" => 0.9, "strip" => 0.78, "graft" => 0.67, "stacker" => 0.1, "ladle" => 0.6, "mangle" => 0.73, "unwind" => 0.8, "rebuild" => 0.44, "book" => 0.67, _ => 0.42 }
}
