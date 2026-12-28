//! The works for whoever draws it: everything that is to be seen of one house, once a step, and nothing of it is to be written back.
//!
//! The picture is made from this and from the drawing of the house alone: for every station the score is written anew out of [`Doing::job`] (`station::Make::score`),
//! read at `t`, and the rig solved; for every way that has a course, whoever is on it is so many metres along it. Persons are drawn by whoever draws persons
//! (`Stage` has them as puppets, with [`Berth::Line`](crate::droid::Berth::Line)); limbs, cubes and loads are drawn from here.

use super::victims::mind_of;
use super::{Bulk, Cargo, Id, It, Mill, Place, Ware};
use crate::civ::own::mill::layout;
use crate::droid::Lump;
use crate::life::live::Live;
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::world::berths;
use crate::world::props::p;
use bloom_mill::flow::{circuit, Graph, Ms, St, Tok, Token, Tr, Where};
use bloom_mill::station::{self, Job, Mind};
use bloom_mill::works::{Errand, Letter, What, ASIDE};
use glam::Vec3;
use std::sync::Arc;

/// What a thing is, for whoever has to draw it.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Seen {
    /// nothing: an empty frame, an empty cup
    #[default]
    Empty,
    /// somebody, in whatever shape they are: their puppet has the rest
    Soul(Id),
    /// two of them in one block
    Pair(Id, Id),
    Part(Lump),
    /// parts that are nobody's, pressed into a cube or a plate
    Block(Arc<[Lump]>),
    /// so many kilograms; `hot`: it runs, and is white
    Load { of: Bulk, kg: f32, hot: bool },
    Ware(Arc<Ware>),
}
impl Seen {
    pub fn of(it: &It) -> Seen {
        match it {
            It::Frame => Seen::Empty,
            It::Soul(id) => Seen::Soul(*id),
            It::Pair(a, b) => Seen::Pair(*a, *b),
            It::Part(l) => Seen::Part(*l),
            It::Block(v) => Seen::Block(v.as_slice().into()),
            It::Load(l) => Seen::Load { of: l.of, kg: l.grams as f32 / 1000.0, hot: l.hot },
            It::Ware(w) => Seen::Ware(Arc::new(w.clone())),
        }
    }
}
/// The plate on it, for whoever comes near enough to read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plate {
    pub lot: u32,
    pub kg: f32,
    pub letter: Letter,
    pub clips: u64,
    pub errand: Errand,
}
impl Plate {
    pub fn of(c: &Cargo) -> Plate {
        let d = &c.docket;
        Plate { lot: d.lot, kg: d.grams as f32 / 1000.0, letter: d.letter, clips: d.clips, errand: d.errand }
    }
}
/// One thing that travels or stands about.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// the same number for as long as it is here
    pub tok: Tok,
    pub what: What,
    pub is: Seen,
    pub plate: Plate,
    /// where it is expected: the switch is thrown before whoever has been called gets to it (`works_ways.rs`)
    pub to: Option<St>,
}

/// A job as it is just now.
#[derive(Clone, Debug, PartialEq)]
pub struct Doing {
    /// `Choice::id`; `job.option` is its number
    pub option: &'static str,
    /// all that its score is written from
    pub job: Job,
    /// how many seconds into it, how fast it goes (0: it stands), and how long it takes
    pub t: f32,
    pub rate: f32,
    pub long: f32,
    /// how many of its deeds have been done
    pub done: u8,
    /// in the order of the score's bodies; `None`: somebody has been taken out of it
    pub who: Vec<Option<Piece>>,
    /// by their numbers in the score: what has come off, and what is being put on
    pub things: Vec<(u8, Piece)>,
    /// who works it; 0 for nobody
    pub hands: Id,
    /// the number of the job, ever, in this house
    pub turn: u64,
}
/// A station.
#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    pub st: St,
    /// as the plan calls it, and which machine it is (empty: only furniture)
    pub id: &'static str,
    pub make: &'static str,
    pub doing: Option<Doing>,
    /// somebody has stopped it; something is in its teeth; it has no current; its floor stands still
    pub halt: bool,
    pub stuck: bool,
    pub dark: bool,
    pub still: bool,
    /// whose heads are built into it, by place, and how they feel
    pub heads: Vec<(Id, Mind)>,
    /// `Now::state`: how full, how many, how far
    pub state: f32,
    /// seconds since it had anybody in it; below nought while it has
    pub empty: f32,
}
/// A way, and whoever is on it: so many metres along it, whoever is furthest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub tr: Tr,
    pub id: Arc<str>,
    /// how long the simulation takes it to be, metres; how fast it goes just now, metres a second
    pub long: f32,
    pub speed: f32,
    pub on: Vec<(f32, Piece)>,
}
/// Everything there is to be seen of one works.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub lot: Place,
    /// 0 the municipal one, 1 the black one
    pub house: u8,
    /// the works' own clock, in seconds: it stands still while the world does
    pub now: f64,
    pub stations: Vec<Station>,
    pub ways: Vec<Way>,
    /// what is kept between jobs: at which station, in which of its places (`station::place`)
    pub kept: Vec<(St, u16, Piece)>,
    /// a bit for every circuit that has current (`flow::circuit`), and the floors that have been stopped
    pub power: u8,
    pub still: Vec<i8>,
    /// kilograms, by [`Bulk`]
    pub tank: [f32; 8],
    /// what the board over the shaft says: kilograms that are due this shift, and that are done
    pub board: [f32; 2],
    /// seconds since the hooter went
    pub hooter: f32,
}

// ---------------------------------------------------------------------------------------- filled in

/// A floor or so above whoever hangs there; from the street nobody sees down to them.
const DEEP: f32 = 13.0;
/// So near to a house one has to be for everything in it to go on at every step, metres; and so far away before it does not any more.
const NEAR: [f32; 2] = [60.0, 90.0];

impl Society {
    /// All that is to be seen of a works just now.
    pub fn look_at(&self, l: Place) -> Option<Look> {
        let m = self.works.mills.at(l)?;
        let g = self.works.mills.plans.get(&l)?;
        let f = &m.works.flow;
        let of = |t: &Token<Cargo>| Piece { tok: t.id, what: t.c.docket.what, is: Seen::of(&t.c.it), plate: Plate::of(&t.c), to: t.to };
        let piece = |t: Tok| f.get(t).map(of);
        let secs = |a: Ms| a as f32 / 1000.0;
        let stations = g.posts.iter().zip(&f.posts).enumerate().map(|(s, (p, q))| {
            let s = s as St;
            let doing = q.run.as_ref().zip(m.task(s)).and_then(|(r, t)| {
                let slow = t.slow.clamp(0.2, 5.0);
                Some(Doing {
                    option: station::by_id(p.make)?.options.get(t.job.option as usize)?.id,
                    job: t.job,
                    t: secs(r.t) / slow,
                    rate: if f.runs(g, s as usize) && !q.stuck && !r.over { 1.0 / slow } else { 0.0 },
                    long: secs(r.long) / slow,
                    done: r.done,
                    who: r.toks.iter().map(|t| piece(*t)).chain(t.near.iter().map(|t| piece(*t))).collect(),
                    // (what is only reckoned with, a frame that waits, the bath, is in no score)
                    things: r.things.iter().filter(|x| x.0 < ASIDE).filter_map(|(k, t)| Some((*k, piece(*t)?))).collect(),
                    hands: t.hands,
                    turn: t.job.seed,
                })
            });
            let mut heads: Vec<(u8, Id)> = m.built.iter().filter(|b| b.0 == s).map(|b| (b.1, b.2)).collect();
            heads.sort_unstable();
            let empty = if doing.is_some() { -1.0 } else { self.works.mills.over.get(&(l, s)).map_or(600.0, |t| secs(f.now.saturating_sub(*t))) };
            Station {
                st: s, id: p.id, make: p.make, doing, halt: q.halt, stuck: q.stuck, dark: p.circuit != circuit::CHUTES && f.power >> p.circuit & 1 == 0, still: f.still.contains(&p.floor),
                heads: heads.into_iter().map(|h| (h.1, mind_of(self.p(h.1), None))).collect(), state: self.how_full(m, g, s), empty,
            }
        }).collect();
        let ways = g.ways.iter().zip(&f.lanes).enumerate().map(|(t, (w, q))| Way {
            tr: t as Tr, id: w.id.as_str().into(), long: w.um as f32 / 1e6, speed: if f.moves(g, t) { w.mm_s as f32 / 1000.0 } else { 0.0 },
            on: q.q.iter().filter_map(|(t, um)| Some((*um as f32 / 1e6, piece(*t)?))).collect(),
        }).collect();
        let kept = f.toks.iter().filter_map(|t| if let Where::Kept(s, n) = t.at { Some((s, n, of(t))) } else { None }).collect();
        Some(Look {
            lot: l, house: m.house, now: f.now as f64 / 1000.0, stations, ways, kept, power: f.power, still: f.still.clone(), tank: m.tank.map(|g| g as f32 / 1000.0),
            board: [m.quota() as f32 / 1000.0, m.shift.1 as f32 / 1000.0], hooter: secs(f.now.saturating_sub(m.hooter)),
        })
    }
    /// How full a station is, how high its heap, how far up it has risen in it: 0 .. 1 (`Now::state`).
    fn how_full(&self, m: &Mill, g: &Graph, s: St) -> f32 {
        let p = &g.posts[s as usize];
        match p.id {
            "drain" => (m.tank[Bulk::Oil as usize] as f32 / 400_000.0).fract().max(0.12),
            "furnace" => m.works.flow.kept(s).map(|t| t.1.c.docket.grams as f32).sum::<f32>() / 420_000.0,
            "lamps" => (m.tank[Bulk::Charge as usize] as f32 / 40_000.0).min(1.0),
            _ if p.keeps > 0 => m.works.flow.kept(s).count() as f32 / p.keeps as f32,
            _ => 0.0,
        }.clamp(0.0, 1.0)
    }
    /// Which piece of furniture the n-th place on the wall is, for a house that has been put up: whoever hangs there stands in it from now on, like any other head in a rack.
    fn counts_the_racks(&mut self, l: Place) {
        if self.works.mills.racks.contains_key(&l) { return; }
        let Some(g) = self.plan_at(l) else { return };
        let Some(s) = g.find("vault") else { return };
        let (Some(room), Some(house)) = (self.room_of(l, s), self.works.mills.at(l).map(|m| m.house)) else { return };
        let spec = layout(house).machines[s as usize].spec;
        let all = self.places_in(l);
        let v: Vec<Option<berths::Place>> = (0..g.posts[s as usize].keeps).map(|n| {
            let at = Vec3::from((room * station::vault::place(&spec, n)).translation);
            all.iter().filter(|q| q.kind == p::HEAD_SHELF).map(|q| (Vec3::from(q.at).distance(at), q)).filter(|x| x.0 < 0.5).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| *x.1)
        }).collect();
        // (where the house has put up none they hang on the wall all the same)
        self.works.mills.racks.insert(l, v);
        let there: Vec<Tok> = self.works.mills.at(l).map_or(vec![], |m| m.works.flow.kept(s).map(|t| t.1.id).collect());
        for t in there { self.is_there_now(l, t); }
    }
    /// Somebody comes near enough to see what there is.
    pub(in crate::life) fn is_looked_into(&mut self, l: Place) {
        self.counts_the_racks(l);
        self.is_full_of_people(l);
        // (as long as somebody was there a minute ago it has not stopped)
        if !self.works.mills.been.iter().any(|b| b.0 == l && self.clock.t - b.1 < 30.0) { self.stands_ready(l); }
    }
    /// They are under the street, and whoever is asking is not: there is nothing to be seen of them.
    pub(in crate::life) fn is_down_there(&self, id: Id, at: [f32; 3], you: Vec3) -> bool {
        at[1] < you.y - DEEP && self.p(id).put() && self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32).is_some_and(|l| self.works.mills.at(l).is_some() && self.land.lot_at(you.x.floor() as i32, you.z.floor() as i32) != Some(l))
    }
}

impl Stage {
    /// Which works the player is in, or before. That one goes on at every step, and it is as full of people as it has always been.
    pub(in crate::life) fn minds_the_mill(&mut self) {
        let was = self.soc.works.mills.watched;
        let you = self.you.pos;
        let far = |s: &Society, l: Place| {
            let Some(q) = s.land.towns.get(l.0 as usize).and_then(|t| t.lots.get(l.1 as usize)).map(|q| q.stand) else { return f32::MAX };
            let (w, d) = q.span();
            let out = |a: f32, from: i32, long: i32| (from as f32 - a).max(a - (from + long) as f32).max(0.0);
            out(you.x, q.x, w).hypot(out(you.z, q.z, d))
        };
        let now = if !self.you.here { None } else { self.soc.works.mills.all.iter().map(|m| (m.0, far(&self.soc, m.0))).filter(|x| x.1 < NEAR[(was == Some(x.0)) as usize]).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0) };
        self.soc.works.mills.watched = now;
        self.soc.works.mills.eye = now.map(|_| self.you.eye);
        let Some(l) = now else { return };
        if was != now { self.soc.is_looked_into(l); }
        let t = self.soc.clock.t;
        let been = &mut self.soc.works.mills.been;
        match been.iter_mut().find(|b| b.0 == l) { Some(b) => b.1 = t, None => been.push((l, t)) }
    }
    /// Whoever hangs on the Line, or stands in something's hands, is where that is by now.
    pub(in crate::life) fn hangs(&self, a: &mut Live, at: (u32, u32), dt: f32) {
        let Some((to, yaw)) = self.soc.where_on_the_line(at.0, at.1) else { return };
        let d = to - a.pos;
        a.vel = if d.length() < 2.0 { d / dt.max(1e-3) } else { Vec3::ZERO };
        (a.pos, a.yaw, a.anchored) = (to, yaw, true);
    }
}
