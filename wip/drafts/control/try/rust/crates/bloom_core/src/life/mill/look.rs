//! The works for whoever draws it: everything that is to be seen of one house, once a step, and nothing of it is to be written back.
//!
//! The picture is made from this and from the drawing of the house alone: for every station the score is written anew out of [`Doing::job`] (`station::Make::score`),
//! read at `t`, and the rig solved; for every way that has a course, whoever is on it is so many metres along it. Persons are drawn by whoever draws persons
//! (`Stage` has them as puppets, with [`Berth::Line`](crate::droid::Berth::Line)); limbs, cubes and loads are drawn from here.

use super::victims::{mind_of, Does, Inside};
use super::{Bulk, Cargo, Id, It, Mill, Place, Ware, GATE};
use crate::civ::own::mill::layout;
use crate::droid::Lump;
use crate::life::live::{yaw_of, Live};
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::world::berths;
use crate::world::props::p;
use bloom_mill::body::Ask;
use bloom_mill::fall;
use bloom_mill::flow::{circuit, End, Graph, Kind, Ms, St, Tok, Token, Tr, Where};
use bloom_mill::station::{self, Job, Mind};
use bloom_mill::works::{Errand, Letter, What, ASIDE, ROW};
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
    /// something that somebody has been made into, whole: with whose hands, whose coat and whose eyes it has
    Good(Arc<crate::droid::wrought::Drawn>),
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
            // (at a table for two: whoever looks on; and if there is nobody, what sits there. All that lies between them is in `Look::tables`)
            It::Work(w) => if w.who != 0 { Seen::Soul(w.who) } else { w.chair.map_or(Seen::Empty, Seen::Part) },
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

/// The number of a thing that is not there yet: the head that is being made at the copyist, as it will be when it opens its eyes ([`Doing::things`]).
pub const TO_BE: u8 = 250;
/// Tokens from here on are not tokens either: something that somebody has with them who stands in the row behind the Intake, and that is theirs still ([`theirs`]).
pub const THEIRS: Tok = 0xFFD0_0000;
/// The n-th of the things that such a one has: called the same on the way to a machine and in it.
pub fn theirs(who: Tok, n: u8) -> Tok {
    THEIRS | (who & 0x1_FFFF) << 3 | (n & 7) as Tok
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
    /// by their numbers in the score: what has come off, and what is being put on; and [`TO_BE`]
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
    /// seconds since it had anybody in it. Below nought while it has: then it says how long there had been nobody before that, and one second more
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
/// What somebody has with them still who stands on a plate, on the way to one of the row behind the Intake: as that one will find it in its score (`station::Job::things`), and what each of it is.
#[derive(Clone, Debug, PartialEq)]
pub struct With {
    pub tok: Tok,
    pub job: Job,
    pub goods: Vec<(u8, Arc<Ware>)>,
}
/// Everything there is to be seen of one works.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    pub lot: Place,
    /// 0 the municipal one, 1 the black one
    pub house: u8,
    /// the works' own clock, in seconds: it stands still while the world does; and how it beats
    pub now: f64,
    pub pulse: bloom_mill::pulse::Pulse,
    pub stations: Vec<Station>,
    pub ways: Vec<Way>,
    /// what is kept between jobs: at which station, in which of its places (`station::place`)
    pub kept: Vec<(St, u16, Piece)>,
    pub with: Vec<With>,
    /// and those of them whom the one who is looking on has brought there: they know who that is
    pub yours: Vec<Tok>,
    /// in a great house: its walls, that move all at once (`bloom_mill::fall`)
    pub walls: Vec<fall::Wall>,
    /// a bit for every circuit that has current (`flow::circuit`), and the floors that have been stopped
    pub power: u8,
    pub still: Vec<i8>,
    /// kilograms, by [`Bulk`]
    pub tank: [f32; 8],
    /// what the board over the shaft says: kilograms that are due this shift, and that are done
    pub board: [f32; 2],
    /// seconds since the hooter went
    pub hooter: f32,
    /// what whoever is under way has done about it last, by the books (`victims::Inside`), as it is asked of a body, and which of their turns that was: one sees it once
    pub does: Vec<(Tok, Ask, i64)>,
    /// in how many seconds something is done to somebody next, at those stations where there is something to come: whoever is near by sees it coming
    pub next: Vec<(St, f32)>,
    /// in a great house: every table at which something is being made, by the token that it goes by; what that is, and what sits there and lies there
    pub tables: Vec<(Tok, &'static str, Arc<super::roads::Table>)>,
    /// what the machine with the little doors has to show: which of its lamps are amber, green and red; how many are about who can speak, and what time it is (`station::Now::show`)
    pub show: [u32; 4],
    /// in a great house: how its master desk stands, and the last lines that have been typed there (`control.rs`)
    pub desk: Option<Arc<super::control::Seen>>,
}

/// What somebody has done last about where they are, as one would ask their body for it.
fn seen_to_do(i: &Inside) -> Option<(Ask, i64)> {
    // (one hand is as good as the other; and it is now the one beside them on this side, and now on that)
    let side = ((i.who as i64 + i.turn) & 1) as u8;
    let ask = match i.last? {
        Does::Pulls => Ask::Pull(side),
        Does::Pleads => Ask::Plead,
        Does::Bargains => Ask::Bargain,
        Does::Talks => Ask::Talk,
        Does::Warns => Ask::Warn,
        Does::Names => Ask::Names,
        Does::Sings => Ask::Sing,
        Does::Counts => Ask::Count,
        Does::Befriends => Ask::Friend(side),
        Does::Sends => Ask::Word,
        Does::Limp => Ask::GiveUp,
    };
    Some((ask, i.turn))
}

// ---------------------------------------------------------------------------------------- filled in

/// A floor or so above whoever hangs there; from the street nobody sees down to them.
const DEEP: f32 = 13.0;
/// So near to a house one has to be for everything in it to go on at every step, metres; and so far away before it does not any more.
const NEAR: [f32; 2] = [60.0, 90.0];

impl Society {
    /// How it is seen. (What somebody has been made into is a bare number as long as it lies there: how it looks is on its page.)
    fn as_it_is_seen(&self, it: &It) -> Seen {
        let It::Ware(Ware::Made { no, shape }) = it else { return Seen::of(it) };
        self.page(*no).map_or(Seen::Empty, |w| Seen::Good(Arc::new(crate::droid::wrought::Drawn { shape: *shape, ..w.drawn(crate::droid::wrought::WHOLE) })))
    }
    /// What the arm at the little doors has hold of: what is fetched there, or only looked at, or has just come in off its table. It is the one thing in that score.
    fn what_is_handed_over(&self, m: &Mill, make: &str, t: &super::Task, first: Option<Tok>) -> Option<(u8, Piece)> {
        if make != "pickup" { return None; }
        let k = m.works.flow.get(match &t.call { Some(c) => c.tok, None => first? })?;
        let it = match &k.c.it { It::Work(w) => w.done.as_deref()?, it => it };
        Some((0, Piece { tok: theirs(k.id, 0), what: What::Ware, is: self.as_it_is_seen(it), plate: Plate::of(&k.c), to: None }))
    }
    /// All that is to be seen of a works just now.
    pub fn look_at(&self, l: Place) -> Option<Look> {
        let m = self.works.mills.at(l)?;
        let g = self.works.mills.plans.get(&l)?;
        let f = &m.works.flow;
        let of = |t: &Token<Cargo>| Piece { tok: t.id, what: t.c.docket.what, is: self.as_it_is_seen(&t.c.it), plate: Plate::of(&t.c), to: t.to };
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
                    things: r.things.iter().filter(|x| x.0 < ASIDE).filter_map(|(k, t)| Some((*k, piece(*t)?))).chain(self.what_is_to_be(l, p.id, r.toks.first().copied())).chain(self.what_is_still_theirs(m, t, r)).chain(self.what_is_handed_over(m, p.make, t, r.toks.first().copied())).collect(),
                    hands: t.hands,
                    turn: t.job.seed,
                })
            });
            let mut heads: Vec<(u8, Id)> = m.built.iter().filter(|b| b.0 == s).map(|b| (b.1, b.2)).collect();
            heads.sort_unstable();
            let empty = self.works.mills.over.get(&(l, s)).map_or(600.0, |t| secs(f.now.saturating_sub(*t)));
            let empty = match (&doing, q.run.as_ref()) { (Some(_), Some(r)) => -1.0 - (empty - secs(r.t)).max(0.0), (Some(_), None) => -1.0, _ => empty };
            Station {
                st: s, id: p.id, make: p.make, doing, halt: q.halt, stuck: q.stuck, dark: p.circuit != circuit::CHUTES && f.power >> p.circuit & 1 == 0, still: f.still.contains(&p.floor),
                heads: heads.into_iter().map(|h| (h.1, mind_of(self.p(h.1), None))).collect(), state: self.how_full(m, g, s), empty,
            }
        }).collect();
        let ways = g.ways.iter().zip(&f.lanes).enumerate().map(|(t, (w, q))| Way {
            tr: t as Tr, id: w.id.as_str().into(), long: w.um as f32 / 1e6, speed: fall::with_a_wall(g, f, t).unwrap_or(if f.moves(g, t) { f.mm_s(w) as f32 / 1000.0 } else { 0.0 }),
            on: q.q.iter().filter_map(|(t, um)| Some((*um as f32 / 1e6, piece(*t)?))).collect(),
        }).collect();
        // (what the arm at the little doors has hold of does not lie in its place as well)
        let in_hand: Vec<Tok> = m.tasks.iter().filter_map(|t| t.1.call.as_ref()).map(|c| c.tok).filter(|t| *t != 0).collect();
        let kept = f.toks.iter().filter(|t| !in_hand.contains(&t.id)).filter_map(|t| if let Where::Kept(s, n) = t.at { Some((s, n, of(t))) } else { None }).collect();
        let stands = |t: &&Token<Cargo>| matches!(t.at, Where::On(w) if g.ways[w as usize].kind == Kind::Plate);
        let yours = f.toks.iter().filter(stands).filter(|t| t.c.who().and_then(|w| m.page_of(w)).is_some_and(|p| p.by == crate::life::person::PLAYER)).map(|t| t.id).collect();
        // ---- what they do about it, and what is about to be done
        let does = f.toks.iter().filter(|t| matches!(t.at, Where::On(_))).filter_map(|t| { let (ask, turn) = seen_to_do(m.inside(t.c.who()?)?)?; Some((t.id, ask, turn)) }).collect();
        let due = f.posts.iter().enumerate().filter_map(|(s, q)| {
            let r = q.run.as_ref().filter(|r| !r.over && !q.stuck && f.runs(g, s))?;
            let slow = m.task(s as St)?.slow.clamp(0.2, 5.0);
            r.due.get(r.done as usize).filter(|d| **d > r.t).map(|d| (s as St, secs(d - r.t) / slow))
        }).collect();
        // ---- whoever stands on a plate has it all with them yet, and is seen to
        let next = |w: &bloom_mill::flow::Stretch| if let End::At(s) = w.to { ROW.iter().position(|r| *r == g.posts[s as usize].id) } else { None };
        let with = g.ways.iter().zip(&f.lanes).filter(|(w, _)| w.kind == Kind::Plate).filter_map(|(w, q)| Some((next(w)?, q))).flat_map(|(i, q)| q.q.iter().filter_map(move |(t, _)| self.what_they_carry(l, m, *t, i))).collect();
        // ---- the tables for two, of a great house, and what its little doors have to show
        let tables = f.toks.iter().filter_map(|t| if let It::Work(w) = &t.c.it { Some((t.id, bloom_mill::plan_great_roads::Made::by_id(&t.c.docket.how).map_or("", |m| m.id), Arc::new((**w).clone()))) } else { None }).collect();
        let show = if bloom_mill::plan::is_great(m.house) { self.shows_at_pickup(l) } else { [0; 4] };
        Some(Look {
            tables, show, pulse: f.pulse, desk: self.desk_seen(l),
            lot: l, house: m.house, now: f.now as f64 / 1000.0, stations, ways, kept, with, yours, walls: fall::walls(g, f), power: f.power, still: f.still.clone(), tank: m.tank.map(|g| g as f32 / 1000.0),
            board: [m.quota() as f32 / 1000.0, m.shift.1 as f32 / 1000.0], hooter: secs(f.now.saturating_sub(m.hooter)), does, next: due,
        })
    }
    /// What whoever stands on a plate has in their hands and over their shoulder; and, once that has been taken off them, only what they are holding out.
    fn what_they_carry(&self, l: Place, m: &Mill, tok: Tok, i: usize) -> Option<With> {
        let t = m.works.flow.get(tok)?;
        let who = t.c.who()?;
        let q = self.p(who);
        if q.hand.is_none() && (i > 0 || q.bag.is_empty() && q.closet.is_empty()) { return None; }
        let d = q.droid.as_deref()?;
        let mut job = Job { has: t.c.docket.has, tall: d.tall(), awake: d.on, kind: super::belongings::which_bag(who), ..Job::default() };
        let held = self.things_for(l, who, i, &mut job);
        let has = super::belongings::all_they_have(q, 0);
        let mut goods = vec![];
        for n in 0..station::THINGS as u8 {
            let v: Vec<_> = held.iter().filter(|h| h.n == n && (i == 0 || h.at == super::belongings::At::Hand)).filter_map(|h| has.iter().find(|x| x.at == h.at && x.it.id == h.id)).map(|x| x.it.clone()).collect();
            if v.is_empty() { job.things[n as usize] = Default::default(); } else { goods.push((n, Arc::new(Ware::Goods(v)))); }
        }
        Some(With { tok, job, goods })
    }
    /// What one of the row behind the Intake is about to take off somebody: they have it still, and in the score it is a thing already, in their hand, in a pocket.
    fn what_is_still_theirs(&self, m: &Mill, t: &super::Task, r: &bloom_mill::flow::Run) -> Vec<(u8, Piece)> {
        if t.goods.is_empty() { return vec![]; }
        let Some(q) = r.toks.first().and_then(|t| m.works.flow.get(*t)).and_then(|t| t.c.who()).map(|id| self.p(id)) else { return vec![] };
        let has = super::belongings::all_they_have(q, 0);
        let lot = m.works.docket(r.toks[0]).map_or(0, |d| d.lot);
        (0..station::THINGS as u8).filter(|n| r.things.iter().all(|x| x.0 != *n)).filter_map(|n| {
            // (whoever is in somebody's bag is in there, and is seen when they are out of it)
            let v: Vec<_> = t.goods.iter().filter(|h| h.n == n).filter_map(|h| has.iter().find(|x| x.at == h.at && x.it.id == h.id)).map(|x| x.it.clone()).filter(|x| crate::life::berth::soul_of(Some(x)).is_none()).collect();
            (!v.is_empty()).then(|| (n, Piece { tok: theirs(r.toks[0], n), what: What::Ware, is: Seen::Ware(Arc::new(Ware::Goods(v))), plate: Plate { lot, ..Plate::default() }, to: None }))
        }).collect()
    }
    /// How full a station is, how high its heap, how far up it has risen in it: 0 .. 1 (`Now::state`).
    fn how_full(&self, m: &Mill, g: &Graph, s: St) -> f32 {
        let p = &g.posts[s as usize];
        match p.id {
            "drain" => (m.tank[Bulk::Oil as usize] as f32 / 400_000.0).fract().max(0.12),
            "furnace" => m.works.flow.kept(s).map(|t| t.1.c.docket.grams as f32).sum::<f32>() / 420_000.0,
            // (the wheel of the beat: by its own hair, for nought says that nobody has been at it)
            "control" => m.desk_stands(g).1.max(0.001),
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
        if was != now { self.soc.works.mills.told.clear(); }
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
        let Some((to, yaw)) = self.soc.where_they_are_there(a.id, at) else { return };
        let d = to - a.pos;
        // (whoever has only just been given up goes over to the others on their own feet, and whoever has the next one before them called moves up)
        if at.1 == GATE && a.tall > 0.6 && (0.05..12.0).contains(&d.length()) && d.y.abs() < 1.3 {
            let v = Vec3::new(d.x, 0.0, d.z).normalize_or_zero() * 1.25;
            (a.pos, a.vel, a.yaw, a.anchored) = (Vec3::new(a.pos.x, to.y, a.pos.z) + v * dt.min(d.length() / 1.25), v, yaw_of(v), true);
            return;
        }
        a.vel = if d.length() < 2.0 { d / dt.max(1e-3) } else { Vec3::ZERO };
        (a.pos, a.yaw, a.anchored) = (to, yaw, true);
    }
}

/// Somebody is followed through a works, from the counter on: where they are, from where one sees their face, and what is to be said of it in a few words.
#[derive(Clone, Debug, PartialEq)]
pub struct Followed {
    pub lot: u32,
    pub who: Id,
    pub name: String,
    pub from: Vec3,
    pub to: Vec3,
    /// where, and in the middle of what: "on the Line, at Taking apart"
    pub words: String,
    /// what is being done to them, by which machine, if something is
    pub at: &'static str,
    /// they are somewhere in there still
    pub there: bool,
}
impl Stage {
    /// Whoever has that number, or, for nought, whoever was given up last by somebody who has a name, and is awake.
    pub fn follows_there(&self, l: Place, lot: u32) -> Option<Followed> {
        let m = self.soc.works.mills.at(l)?;
        let up = |id: Id| id != 0 && self.soc.p(id).wakeful() && (m.token_of(id).is_some() || m.gate.iter().any(|a| a.who == id));
        let t = if lot != 0 { m.page(lot)? } else { m.lots.iter().rev().find(|t| t.by != 0 && up(t.who)).or_else(|| m.lots.iter().rev().find(|t| up(t.who)))? };
        let f = self.soc.stands_so(l, m, t);
        let q = self.soc.p(t.who);
        let tok = m.token_of(t.who);
        let g = self.soc.works.mills.plans.get(&l)?;
        let at = tok.and_then(|k| m.works.flow.get(k)).map(|k| k.at);
        // ---- where the face is, and from where one looks into it: a little to the side, and not from above
        let (soles, yaw) = tok.and_then(|k| self.soc.where_on_the_line(super::key(l), k)).unwrap_or((Vec3::from(self.soc.whereabouts(t.who)), q.yaw));
        let (soles, yaw) = self.get(t.who).filter(|_| tok.is_none()).map_or((soles, yaw), |a| (a.pos, a.yaw));
        let only_head = q.droid.as_deref().is_some_and(|d| d.torso.is_none());
        let tall = if only_head { 0.15 } else { q.droid.as_deref().map_or(1.6, |d| d.tall()) * 0.9 };
        let (ahead, eyes) = (crate::life::live::dir_of(yaw), soles + Vec3::Y * tall);
        let side = Vec3::new(ahead.z, 0.0, -ahead.x);
        // (there may be a wall between, or one stands in it: the hall is not as deep everywhere as one would like to stand off. Then from the other side, and from nearer by)
        const FROM: [(f32, f32); 8] = [(1.0, 1.0), (1.0, -1.0), (0.8, 1.0), (0.8, -1.0), (0.62, 1.0), (0.62, -1.0), (0.45, 1.0), (0.45, -1.0)];
        let (spots, to, make) = match at {
            Some(Where::In(s)) => {
                let room = self.soc.room_of(l, s)?;
                (FROM.map(|(k, x)| room.transform_point3(Vec3::new(1.3 * x * k, 1.9, -4.6 * k))), room.transform_point3(Vec3::new(0.0, 1.75, 0.0)), g.posts[s as usize].id)
            }
            Some(Where::Kept(..)) => (FROM.map(|(k, x)| eyes + ahead * 1.5 * k + side * 0.35 * x + Vec3::Y * 0.1), eyes, ""),
            _ => (FROM.map(|(k, x)| eyes + ahead * if only_head { 1.4 } else { 3.0 } * k + side * 0.9 * x + Vec3::Y * 0.1), eyes - Vec3::Y * 0.25, ""),
        };
        let store = self.store.clone();
        let mut r = crate::world::chunk::Reader::new(&store);
        let from = spots.into_iter().find(|p| crate::life::space::sight(&mut r, *p, to) > 0.6).unwrap_or(spots[0]);
        Some(Followed { lot: t.no, who: t.who, name: t.name.clone(), from, to, words: f.state, at: make, there: q.alive() && (tok.is_some() || m.gate.iter().any(|a| a.who == t.who)) })
    }
    /// Somebody of the town makes up their mind, now, and is on the way there already, with one of theirs beside them: a few steps from the door. (For whoever would like to see how it begins, and has not got
    /// a fortnight.) Who, and whom.
    pub fn somebody_brings_theirs(&mut self, l: Place) -> Option<(Id, Id)> {
        let s = &self.soc;
        let now = s.clock.t;
        let fits = |id: Id| { let q = s.p(id); id > crate::life::person::PLAYER && q.alive() && q.wakeful() && !q.put() && q.town == l.0 && q.droid.as_deref().is_some_and(|d| d.moves() && d.torso.is_some()) };
        let whose = |id: Id| s.p(id).droid.as_deref().map_or(0, |d| d.owner);
        let of = |o: Id| o > crate::life::person::PLAYER && { let q = s.p(o); q.alive() && q.adult(&s.clock) && q.town == l.0 && !s.is_away(o) };
        let (it, owner) = s.towns[l.0 as usize].folk.iter().copied().filter(|i| fits(*i) && of(whose(*i))).map(|i| (i, whose(i))).next()?;
        self.soc.works.wants.insert(owner, crate::life::owners::Want { aim: crate::life::owners::Aim::Sell, whom: it, seat: None, much: 1.0, coins: 0.0, since: now, tried: 0 });
        let door = Vec3::from(self.soc.entry(l));
        let out = self.soc.land.street_by(door.x as i32, door.z as i32).map_or(door, Vec3::from);
        for (id, k) in [(owner, 0.0), (it, 1.2)] {
            self.dismiss(id);
            let at: [f32; 3] = (out + Vec3::new(k, 0.0, 0.6 * k)).into();
            self.soc.people[id as usize].at = at;
            self.soc.drop_errand(id);
            self.soc.noted(id);
        }
        let from: [f32; 3] = out.into();
        self.soc.set(owner, crate::life::mind::Errand { goal: crate::life::mind::Goal::Refit, lot: Some(l), spot: u16::MAX, with: 0, set_out: now, arrive: now + 3.0, until: now + 240.0, from, to: door.into(), why: "it has been decided".into(), task: 0, haste: false });
        for id in [owner, it] { self.embody(id); }
        Some((owner, it))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever somebody does about it who can do nothing, there is something that a body does and that one sees, for each of them something else; it goes by their turns, so that the same twice
    /// running is seen twice; and whoever has done nothing yet is asked for nothing.
    #[test]
    fn what_the_books_say_is_seen() {
        let mut had = vec![];
        for d in Does::ALL {
            for turn in [3, 4] {
                let (ask, no) = seen_to_do(&Inside { who: 7, last: Some(d), turn, ..Default::default() }).expect("something");
                assert_eq!(no, turn);
                if turn == 3 { assert!(!had.contains(&ask), "{d:?}"); had.push(ask); }
            }
        }
        assert!(seen_to_do(&Inside::default()).is_none());
    }
}
