//! A works to try things in: the house by itself in a meadow, with the real clockwork in it (`bloom_mill::toy`) and real androids under its dockets, who belong to nobody and
//! live in no town. `BloomWorld.open({"mill": "metro", "wild": 1, "beasts": 1})`, and `godot/scripts/studio_works.gd` to look at it.
//!
//! In a town the simulation says what goes on in a works (`life/mill/look.rs`); here, where there is no town, `works.rs` hears of it from [`looks`]. It is only there for whoever looks at a machine, a lamp
//! or a floor, and would not wait for a whole world.

use crate::great;
use bloom_core::anim::servo::Make as Built;
use bloom_core::anim::Stance;
use bloom_core::body::build::PersonLook;
use bloom_core::body::wardrobe::{Garment, Pattern};
use bloom_core::civ::canvas::{Canvas, Stand};
use bloom_core::civ::own::great::{draw, GREAT_WORKS, GREAT_YARD};
use bloom_core::civ::own::kit::Work;
use bloom_core::civ::own::mill::{self, course, course::Layout, numbers};
use bloom_core::civ::place::Placed;
use bloom_core::civ::plan::{Order, Plan};
use bloom_core::civ::style::{style_as, KURO, METRO};
use bloom_core::droid::code::Cast as Boards;
use bloom_core::droid::form::Figure;
use bloom_core::droid::pressed::How;
use bloom_core::droid::{book, founder, Class, Droid, Lump, Seat};
use bloom_core::life::item::Stack;
use bloom_core::life::mill::belongings;
use bloom_core::life::mill::look::{theirs, Doing, Look, Piece, Plate, Seen, Station, Way, With};
use bloom_core::life::mill::{Bulk, Load, Ware};
use bloom_core::life::person::Id;
use bloom_core::life::stage::{Puppet, Stage};
use bloom_core::mood::Mood;
use bloom_core::rng::{hash, hash01, Rng};
use bloom_core::world::block::State;
use bloom_core::world::chunk::Column;
use bloom_core::world::far::Mass;
use bloom_core::world::gen::Overlay;
use bloom_core::world::map::{Biome, Map, MAP};
use bloom_mill::body::{Ask, Part};
use bloom_mill::fall;
use bloom_mill::flow::{circuit, Ms, Run, Runs, St, Tok, Where};
use bloom_mill::plan;
use bloom_mill::station::{from, Job, Mind, Thing, THINGS};
use bloom_mill::toy::{Toy, Trade};
use bloom_mill::works::{Docket, Rules, What, ASIDE, ROW};
use glam::{Affine3A, Vec3};
use godot::prelude::*;
use parking_lot::Mutex;
use rustc_hash::FxHashMap;
use std::sync::Arc;

/// Nobody in the books has a number as high as that.
pub(crate) const FOLK: Id = 0x2000_0000;
pub(crate) const HEADS: Id = 0x3000_0000;

static IT: Mutex<Option<Trial>> = Mutex::new(None);

struct Trial {
    house: u8,
    stand: Stand,
    room: Affine3A,
    plan: &'static Layout,
    toy: Toy,
    /// the stage's time when it was run last, and how far it has been run
    seen: f32,
    ms: f64,
    /// what is to be tried again and again: which station, which option; and which stand still at which second of what they do
    tries: Vec<(String, String)>,
    halts: Vec<(String, f32)>,
    names: Vec<Arc<str>>,
    /// since when each station has had nobody in it
    idle: Vec<f64>,
    /// the last job at each of those that is tried, which has been written down as `mill one` would have it
    told: FxHashMap<St, u64>,
    sent: FxHashMap<Id, u64>,
    puppets: Vec<Puppet>,
    looks: Vec<(Id, u64, PersonLook)>,
}

/// Whoever has that lot: the same whenever one asks.
pub(crate) fn whole(lot: u32) -> (Droid, Boards, u32) {
    let mut r = Rng::new(hash(0x7E57, &[lot as i64]));
    let c = Class::ALL[r.weighted(&[0.40, 0.24, 0.28, 0.05, 0.03])];
    let n = book::models(c).len().max(1);
    let mut d = Droid::new(c, r.below(n) as u8, &mut r);
    let grade = 2 + r.below(4) as u8;
    for s in Seat::ALL {
        if let Some(l) = d.limb_mut(s) {
            l.grade = grade.saturating_sub((hash01(lot as u64, &[s as i64, 3]) < 0.25) as u8).max(1);
            l.wear = (hash01(lot as u64, &[s as i64, 4]) * 90.0) as u8;
        }
    }
    let b = Boards::of(&founder(c, &mut r));
    (d, b, r.next_u64() as u32)
}
fn made(lot: u32) -> (u16, u32, u8) {
    let (d, ..) = whole(lot);
    let has = Seat::ALL.into_iter().filter(|s| d.limb(*s).is_some()).fold(0u8, |b, s| b | 1 << s.i());
    ((d.tall() * 100.0) as u16, (d.mass() * 1000.0) as u32, has)
}
/// As they are now, by their docket.
pub(crate) fn now(d: &Docket) -> Droid {
    let (mut q, ..) = whole(d.lot);
    q.on = d.on;
    match d.what {
        What::Head => { q.take(Seat::Torso); }
        _ => for p in Part::LIMBS { if d.has & p.bit() == 0 { q.take(Seat::ALL[p as usize]); } },
    }
    if d.what == What::Cube { q.press(How::Cube, Vec3::ZERO, 0.0, hash(d.lot as u64, &[5]) as u32, 0.0, 0); }
    q
}
pub(crate) fn trunk(d: &Docket) -> Option<Lump> {
    let (mut q, ..) = whole(d.lot);
    let mut l = q.take(Seat::Torso)?;
    for (i, p) in Part::LIMBS.into_iter().enumerate() { if d.has & p.bit() == 0 { l.on[i] = None; } }
    Some(l)
}
fn limb(d: &Docket) -> Option<Lump> {
    let (mut q, ..) = whole(d.lot);
    let p = Part::LIMBS.into_iter().find(|p| d.has & p.bit() != 0)?;
    let mut l = q.take(Seat::ALL[p as usize])?;
    l.limb.taken_off();
    l.limb.grade = l.limb.grade.max(1);
    Some(l)
}

/// One of the things that whoever comes in there has with them: the same out of the same number.
fn one_thing(n: u64) -> Stack {
    let v = belongings::what_people_have(n >> 6);
    v[(n & 63) as usize % v.len()].clone()
}
/// And what a machine has to know of it.
fn thing(n: u64) -> Thing {
    let s = one_thing(n);
    Thing { size: belongings::size_of(&s).into(), mass: s.mass(), sort: belongings::sort_of(&s), dear: (hash01(n, &[3]) * 255.0) as u8, ..Thing::default() }
}

/// The house, in a meadow.
struct Meadow(Placed);
impl Overlay for Meadow {
    fn grade(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let (s, (w, d)) = (&self.0.stand, self.0.stand.span());
        let out = (s.x as f32 - 14.0 - x).max(x - (s.x + w) as f32 - 14.0).max((s.z as f32 - 14.0 - z).max(z - (s.z + d) as f32 - 14.0));
        (out < 40.0).then(|| (s.y as f32 + 0.5, (1.0 - out / 40.0).clamp(0.0, 1.0)))
    }
    fn cleared(&self, x: i32, z: i32) -> bool {
        let (s, (w, d)) = (&self.0.stand, self.0.stand.span());
        x > s.x - 14 && x < s.x + w + 14 && z > s.z - 14 && z < s.z + d + 14
    }
    fn stamp(&self, col: &mut Column, _: &dyn Fn(i32, i32) -> i32) {
        if self.0.touches(col.cx, col.cz) { self.0.stamp(col); }
    }
    fn skyline(&self, _: f32, _: f32, _: f32, _: f32, _: u8, _: &mut Vec<Mass>) {}
    fn paint(&self, _: f32, _: f32) -> Option<State> { None }
}

/// Put one up, if that is asked for: `mill` metro or kuro, or one of the great ones, great2 (Meridian's) or great3 (Kurogane's); `try` stations and what they are to do, over and over (`undoer.a:whole,header:clean`; with `weigh` there is
/// always somebody at the door who comes in next); `halt` which stand still at which
/// second (`undoer.a:21`); `alone=1`: nothing else goes on there; `ahead` so many seconds have gone by when it begins.
#[allow(clippy::type_complexity)]
pub fn raise(map: &Map, o: &VarDictionary) -> Option<(Arc<dyn Overlay>, Affine3A, Vec<(String, Vec3, Vec3)>)> {
    let words = |k: &str| o.get(k).map(|v| v.to_string()).unwrap_or_default();
    let house = match words("mill").as_str() { "kuro" => 1, "great2" => 2, "great3" => 3, _ => 0 };
    let h = numbers::house(house);
    let i = (0..(MAP * MAP) as usize)
        .filter(|i| map.biome[*i] == Biome::Meadow as u8 && map.near[*i].is_empty() && map.lake[*i] == 0.0)
        .min_by_key(|i| (*i as i32 % MAP - MAP / 2).pow(2) + (*i as i32 / MAP - MAP / 2).pow(2))? as i32;
    let (x, z) = (i % MAP * 32, i / MAP * 32);
    let y = (map.ground(x as f32, z as f32).0 as i32 + 3).max(62);
    let stand = Stand { x, y, z, rot: 0, w: h.w, d: h.d };
    let arch = [299, 301, GREAT_WORKS, GREAT_YARD][house as usize];
    let order = Order { arch, culture: if great::black(house) == 1 { KURO } else { METRO }, tier: 2, seed: 7, attached: [false; 4], w: h.w, d: h.d, look: 0, wear: 0, fit: None };
    let (mut r, style) = (Rng::new(5), style_as(order.culture, 2, 0, 3));
    let mut k = Work::new(&order, &style, h.w, h.d, &mut r);
    if great::is(house) { draw(&mut k, house); } else { mill::draw(&mut k, h); }
    let c: Canvas = k.c;
    let plan = Arc::new(Plan { order, c, bulk: vec![], storeys: 1 });
    let (room, laid) = (course::in_the_world(&stand), course::layout(house));
    let g = plan::graph(house, &|id| laid.long(id));
    let names = g.ways.iter().map(|w| w.id.as_str().into()).collect();
    let n = g.posts.len();
    let list = |k: &str| words(k).split(',').filter(|w| !w.is_empty()).map(|w| { let (a, b) = w.split_once(':').unwrap_or((w, "")); (a.to_string(), b.to_string()) }).collect::<Vec<_>>();
    let mut toy = Toy::with(g, house, 11, if words("busy").is_empty() && !great::is(house) { Trade::TOWN } else { Trade::CAPITAL }, Rules::default(), made);
    toy.goods = thing;
    if !words("alone").is_empty() { for p in &mut toy.w.flow.posts { p.not_before = Ms::MAX; } }
    let (ahead, tries) = (words("ahead").parse::<f64>().unwrap_or(0.0), list("try"));
    // (whoever is to have come in by then has come in)
    if tries.iter().any(|t| t.0 == "weigh") { for i in 0..ahead as Ms { toy.tries("weigh", ""); toy.run(i * 1000); } }
    // (a great house has been running for two days when one first looks at it, so that the clock of its beat has a number)
    let ms = if great::is(house) { toy.w.flow.now as f64 } else { 0.0 } + ahead * 1000.0;
    toy.run(ms as Ms);
    *IT.lock() = Some(Trial { house, room, plan: laid, toy, seen: -1.0, ms, tries, halts: list("halt").into_iter().map(|(a, b)| (a, b.parse().unwrap_or(5.0))).collect(), names, idle: vec![-99.0; n], told: Default::default(), sent: Default::default(), puppets: vec![], looks: vec![], stand: stand.clone() });
    let all = laid.machines.iter().map(|m| (format!("{}/{}", m.id, m.make), room.transform_point3(m.spot([0.0; 3])), room.transform_vector3(m.at.transform_vector3(Vec3::NEG_Z)))).collect();
    Some((Arc::new(Meadow(Placed { stand, plan })), room, all))
}
/// Where it stands, if it is that one.
pub fn stand(lot: (u16, u16)) -> Option<Stand> {
    IT.lock().as_ref().filter(|_| lot == (0, 0)).map(|t| t.stand.clone())
}
/// Whoever is in it and in no book, and what they look like if somebody has not been told yet.
pub fn folk(v: &mut Vec<Puppet>, looks: &mut Vec<(Id, u64, PersonLook)>) {
    crate::mill_hall::folk(v, looks);
    if let Some(t) = IT.lock().as_mut() {
        v.append(&mut t.puppets);
        looks.append(&mut t.looks);
    }
}
/// Everything there is to be seen of the works that is near, new at every step.
pub fn looks(st: &mut Stage) -> Vec<Arc<Look>> {
    let mut it = IT.lock();
    let Some(t) = it.as_mut() else { return vec![] };
    let gone = if t.seen < 0.0 { 0.0 } else { (st.time - t.seen).clamp(0.0, 60.0) };
    t.seen = st.time;
    t.goes_on(gone);
    vec![Arc::new(t.look(st.you.pos + Vec3::Y * 1.6))]
}

impl Trial {
    fn goes_on(&mut self, secs: f32) {
        let to = self.ms + secs as f64 * 1000.0;
        while self.ms < to {
            self.ms = (self.ms + 50.0).min(to);
            for (id, option) in &self.tries { self.toy.tries(id, option); }
            for (id, at) in &self.halts {
                if let Some(s) = self.toy.g.find(id) { let p = &mut self.toy.w.flow.posts[s as usize]; if p.run.as_ref().is_some_and(|r| r.t as f32 >= at * 1000.0) { p.halt = true; } }
            }
            self.toy.run(self.ms as Ms);
        }
        for (i, p) in self.toy.w.flow.posts.iter().enumerate() { if p.run.is_some() { self.idle[i] = self.ms; } }
        // (so that the same can be looked at without any engine)
        for (id, _) in &self.tries {
            let Some(s) = self.toy.g.find(id) else { continue };
            let Some((turn, option, j)) = self.toy.jobs.get(&s) else { continue };
            if self.told.insert(s, *turn) == Some(*turn) { continue; }
            let m = &self.plan.machines[s as usize];
            godot_print!("mill one {} out.png option={option} seed={} has={} grade={} cruel={:.2} fight={:.2} much={:.2} place={} kind={} awake={} variant={} long={:.2} house={}   (at {:.1} s, {:.2} m tall)", m.make, j.seed, j.has, j.grade, j.cruel, j.fight, j.much, j.place, j.kind, j.awake as u8, m.spec.variant, m.spec.long, m.spec.house, self.ms / 1000.0, j.tall);
        }
    }
    /// What whoever stands before one of the row has with them still.
    fn theirs(&self, s: St, r: &Run) -> Vec<(u8, Piece)> {
        let Some(i) = ROW.iter().position(|o| *o == self.toy.g.posts[s as usize].id) else { return vec![] };
        let (Some(d), Some((.., job))) = (r.toks.first().and_then(|t| self.toy.w.docket(*t)), self.toy.jobs.get(&s)) else { return vec![] };
        (0..THINGS).filter(|n| job.things[*n].size[0] > 0.0).map(|n| (n as u8, self.toy.thing(d.lot, i, n))).filter(|(_, x)| self.toy.of.values().all(|o| o != x)).map(|(n, x)| {
            let g = Ware::Goods(vec![one_thing(x)]);
            (n, Piece { tok: theirs(r.toks[0], n), what: What::Ware, is: Seen::Ware(Arc::new(g)), plate: Plate::default(), to: None })
        }).collect()
    }
    fn piece(&self, t: Tok) -> Option<Piece> {
        let d = self.toy.w.docket(t)?;
        let load = || Load { of: Bulk::Metal, grams: d.grams, lots: vec![d.lot], hot: d.clipped("furnace") && !d.clipped("cast") };
        let is = match d.what {
            What::Frame | What::Table => Seen::Empty,
            What::Body | What::Head | What::Cube | What::Work if d.some => Seen::Soul(FOLK + d.lot),
            What::Body | What::Trunk | What::Work => trunk(d).map_or(Seen::Empty, Seen::Part),
            What::Limb => limb(d).map_or(Seen::Empty, Seen::Part),
            What::Cube | What::Head => Seen::Block(trunk(d).into_iter().collect::<Vec<_>>().into()),
            What::Load => Seen::Load { of: Bulk::Metal, kg: d.grams as f32 / 1000.0, hot: load().hot },
            What::Ware if self.toy.of.contains_key(&t) => Seen::Ware(Arc::new(Ware::Goods(vec![one_thing(self.toy.of[&t])]))),
            What::Ware => Seen::Ware(Arc::new(if d.grams > 0 { Ware::Ingot(load()) } else { Ware::Goods(vec![]) })),
        };
        Some(Piece { tok: t, what: d.what, is, plate: Plate { lot: d.lot, kg: d.grams as f32 / 1000.0, letter: d.letter, clips: d.clips, errand: d.errand }, to: self.toy.w.flow.get(t).and_then(|t| t.to) })
    }
    fn look(&mut self, eye: Vec3) -> Look {
        let (g, f) = (&self.toy.g, &self.toy.w.flow);
        let mind = |k: u32| { let r = |n: i64| hash01(k as u64, &[n, 77]); Mind { there: true, on: true, glad: r(1) * 1.4 - 0.4, fear: r(2) * 0.5, cross: r(3) * 0.6, size: Vec3::new(0.36, 0.38, 0.36), class: 0, ..Default::default() } };
        let stations: Vec<Station> = g.posts.iter().enumerate().map(|(i, p)| {
            let q = &f.posts[i];
            let runs = f.runs(g, i);
            let doing = q.run.as_ref().and_then(|r| {
                let (turn, option, job) = self.toy.jobs.get(&(i as St))?;
                Some(Doing {
                    option, job: *job, t: r.t as f32 / 1000.0, rate: if runs && !r.over { 1.0 } else { 0.0 }, long: r.long as f32 / 1000.0, done: r.done,
                    who: r.toks.iter().map(|t| if *t == 0 { None } else { self.piece(*t) }).collect(), things: r.things.iter().filter(|t| t.0 < ASIDE).filter_map(|t| Some((t.0, self.piece(t.1)?))).chain(self.theirs(i as St, r)).collect(), hands: 0, turn: *turn,
                })
            });
            let heads = match p.runs { Runs::Heads(n) => (0..n as u32).map(|k| { let id = HEADS + i as u32 * 8 + k; (id, mind(id)) }).collect(), _ => vec![] };
            let kept = f.kept(i as St).count() as f32 / (p.keeps as f32).max(1.0);
            Station { st: i as St, id: p.id, make: p.make, empty: if q.run.is_some() { -1.0 } else { ((self.ms - self.idle[i]) / 1000.0) as f32 }, doing, halt: q.halt, stuck: q.stuck, dark: p.circuit != circuit::CHUTES && f.power >> p.circuit & 1 == 0, still: f.still.contains(&p.floor), heads, state: kept.clamp(0.0, 1.0) }
        }).collect();
        let ways: Vec<Way> = g.ways.iter().enumerate().map(|(i, w)| Way {
            tr: i as bloom_mill::flow::Tr, id: self.names[i].clone(), long: w.um as f32 / 1e6, speed: fall::with_a_wall(g, f, i).unwrap_or(if f.moves(g, i) { w.mm_s as f32 / 1000.0 } else { 0.0 }),
            on: f.lanes[i].q.iter().filter_map(|(t, um)| Some((*um as f32 / 1e6, self.piece(*t)?))).collect(),
        }).collect();
        let kept: Vec<(St, u16, Piece)> = f.toks.iter().filter_map(|t| match t.at { Where::Kept(s, n) => Some((s, n, self.piece(t.id)?)), _ => None }).collect();
        // ---- whoever is on the way to the first of the row has everything with them that he will find
        let with: Vec<With> = g.find_way("weigh.porter").into_iter().flat_map(|w| &f.lanes[w as usize].q).filter_map(|(t, _)| {
            let d = self.toy.w.docket(*t)?;
            let mut job = Job { has: d.has, tall: d.cm as f32 / 100.0, awake: d.on, kind: belongings::which_bag(FOLK + d.lot), ..Job::default() };
            let mut goods = vec![];
            for n in 0..(d.pockets[0] as usize).min(THINGS) {
                let x = self.toy.thing(d.lot, 0, n);
                job.things[n] = Thing { from: if n == 0 { from::HAND_R } else { from::BAG }, ..thing(x) };
                goods.push((n as u8, Arc::new(Ware::Goods(vec![one_thing(x)]))));
            }
            (!goods.is_empty()).then_some(With { tok: *t, job, goods })
        }).collect();
        // ---- and everybody who is somebody in it, for whoever draws people
        let mut v: Vec<(Id, Docket, Vec3)> = vec![];
        let world = |p: Vec3| self.room.transform_point3(p);
        for t in &f.toks {
            let d = &t.c.0;
            if !d.some || !matches!(d.what, What::Body | What::Head | What::Cube | What::Work) { continue; }
            let at = match t.at {
                Where::On(w) => { let q = &self.plan.ways[w as usize].track; let s = f.along(t.id).map_or(0.0, |a| a.1 as f32 / g.ways[w as usize].um.max(1) as f32); q.at(s * q.long()).0 }
                Where::In(s) | Where::Kept(s, _) => self.plan.machines[s as usize].spot([0.0, 1.5, -0.8]),
                Where::Floor => continue,
            };
            v.push((FOLK + d.lot, d.clone(), world(at)));
        }
        for (i, p) in g.posts.iter().enumerate() {
            if let Runs::Heads(n) = p.runs { for k in 0..n as u32 { let id = HEADS + i as u32 * 8 + k; v.push((id, Docket { what: What::Head, lot: id, some: true, on: true, ..Docket::default() }, world(self.plan.machines[i].spot([0.0, 1.5, -1.0])))); } }
        }
        let clock = self.ms / 1000.0;
        for (id, d, at) in v {
            let (q, b, seed) = { let (_, b, s) = whole(d.lot); (now(&d), b, s) };
            let bare = d.clipped("strip") || id >= HEADS;
            let key = q.key() ^ bare as u64;
            if self.sent.get(&id) != Some(&key) {
                self.sent.insert(id, key);
                let mut l = PersonLook::reference(q.model().build.person(b.size));
                (l.outfit, l.seed) = (Default::default(), seed as u64);
                if q.class() == Class::Nandroid && q.torso.is_some() {
                    for (n, c) in [("nanuniform", 0x4A66C4 ^ (seed & 0x3F3F3F)), ("lobecap", 0xF2F0EC)] { if !bare || n != "lobecap" { l.outfit.put(Garment::named(n, c, 0xE8E4DC, Pattern::Solid, 1)); } }
                }
                l.droid = Some(Arc::new(Figure::of(&q, b, 0.9)));
                self.looks.push((id, key, l));
            }
            let r = |n: i64| hash01(id as u64, &[n, 9]);
            let mut mood = Mood::default();
            for (k, x) in [("fear", 0.45 + 0.5 * r(1)), ("pain", 0.35 * r(2)), ("anger", if r(3) > 0.7 { 0.6 } else { 0.0 }), ("grief", 0.4 * r(4))] { mood.add(k, x); }
            let far = eye.distance(at);
            let says = hash01(id as u64, &[(clock / 2.5) as i64, 21]) < 0.10;
            self.puppets.push(Puppet {
                id, key, pos: at, gaze: if far < 9.0 && r(5) < 0.6 { eye } else { at + Vec3::new((clock as f32 * 0.4 + r(6) * 9.0).sin() * 3.0, 0.3, (clock as f32 * 0.3 + r(7) * 9.0).cos() * 3.0) }, mood, stance: Stance::Stand, talk: says as u8 as f32, tall: q.tall(),
                make: Some(Built { held: true, ..Built::of(&q, &b) }), rate: 1.0, ..Default::default()
            });
        }
        // (what they do about it, as the books of a town would have it: each of them something else, every ten seconds or so)
        const ASKS: [Ask; 12] = [Ask::Pull(0), Ask::Pull(1), Ask::Plead, Ask::Bargain, Ask::Talk, Ask::Warn, Ask::Names, Ask::Sing, Ask::Count, Ask::Friend(0), Ask::Friend(1), Ask::GiveUp];
        let does = f.toks.iter().filter(|t| matches!(t.at, Where::On(_))).map(|t| { let n = (self.ms / 10_000.0 + hash01(t.id as u64, &[5]) as f64) as i64; (t.id, ASKS[(hash01(t.id as u64, &[n, 6]) * 11.99) as usize], n) }).collect();
        let next = f.posts.iter().enumerate().filter_map(|(s, q)| { let r = q.run.as_ref().filter(|r| !r.over && f.runs(g, s))?; r.due.get(r.done as usize).filter(|d| **d > r.t).map(|d| (s as St, (d - r.t) as f32 / 1000.0)) }).collect();
        Look { lot: (0, 0), house: self.house, now: self.ms / 1000.0, stations, ways, kept, with, yours: vec![], walls: fall::walls(g, f), power: f.power, still: f.still.clone(), tank: [120.0; 8], board: [900.0, 340.0], hooter: (clock % 900.0) as f32, does, next }
    }
}
