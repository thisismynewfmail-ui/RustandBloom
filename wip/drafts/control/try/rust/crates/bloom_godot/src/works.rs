//! The scrap works as one sees it: every machine of it in its bay, at work or left to itself, and in each of them whoever it has hold of.
//!
//! What goes on there is known to the simulation (`life/mill`), which says it once a step ([`Look`]); where everything stands, to the house (`civ/own/mill/course.rs`); what a
//! machine does with somebody, to its score, which is written here once more from the same few numbers as there (`bloom_mill::station`). Nothing is decided here. A frame costs what
//! can be seen in it: a machine behind a wall, or three floors down, goes on in its own time, and nobody works out where its arms are.
//!
//! One picture goes like this, and `works_ways.rs`, which has everything that is under way, does the same beside it:
//! * [`Works::before`] people are drawn: time has gone on; every machine is put as it stands now, round people who are where the last picture had them, and says how it holds them
//!   (`Cast::milled`; heads that run one sit in its collar: `Cast::set`). Whoever goes from one hand into another does not jump: [`Moment::holds`];
//! * `Cast::show`: they are drawn there, with a mind of their own;
//! * [`Works::after`]: the machines go round again to where that has got them, and onto the sheet (`mill.rs`); what has come off somebody, what flies (`mill_air.rs`), what is
//!   heard (`mill_ear.rs`), what makes the floor shake.
//!
//! A trunk with nobody on it hangs in a frame like anybody else, and has a doll like anybody else, with a number that is nobody's ([`nobody`]).

use crate::cast::Cast;
use crate::conv;
use crate::great::{self, Sight};
use crate::heads::{nearest_eyes, round_it};
use crate::mill::{Floor, Kind};
use crate::mill_air::{self, Air, Blocks, Step};
use crate::mill_growth::{Fronts, Grown};
use crate::mill_lamps::{Lamps, LAMP};
use crate::works_cage::Cage;
use crate::milled::Milled;
use crate::pressed::Due;
use crate::rig::NpcRig;
use crate::second::{Frames, Second, Table};
use crate::works_goods::Goods;
use crate::great_shade::{self, Shade};
use crate::great_stroke::Walls;
use crate::great_window::Glass;
use crate::works_beam::Beam;
use crate::works_tubes::Tubes;
use crate::works_ways::Ways;
use bloom_core::anim::held::Hold;
use bloom_core::anim::servo::Make as Built;
use bloom_core::anim::{Act, Drive, Stance};
use bloom_core::body::build::PersonLook;
use bloom_core::civ::land::Land;
use bloom_core::civ::own::mill::course::{self, Layout, Machine};
use bloom_core::droid::form::Figure as Shell;
use bloom_core::droid::{Lump, Seat};
use bloom_core::life::double::Half;
use bloom_core::life::mill::look::{Doing, Look, Piece, Seen, Station, TO_BE};
use bloom_core::life::person::Id;
use bloom_core::life::space;
use bloom_core::life::stage::{Puppet, Stage, You};
use bloom_core::world::chunk::{Reader, Store};
use bloom_mill::body::{Body, Figure, Held, Part, J};
use bloom_mill::flow::{St, Tok};
use bloom_mill::heard::{Ear, Heard, Hums};
use bloom_mill::rig::{Frame, Pose, Rig};
use bloom_mill::score::{Deed, Score, What};
use bloom_mill::shown::{self, came_off, Clock, Hands};
use bloom_mill::station::{self, throat, Clocks, Job, Make, Mind, Now, Spec};
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, Vec3};
use godot::classes::Node3D;
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::Arc;

/// Numbers on the sheet (`mill.rs`, `Floor`): machines in their bays, and whatever `works_ways.rs` puts there. Each is followed by the number of the house ([`Here::no`], eight
/// bits further up than the last thirty-two) and a number of its own.
pub const STATION: u64 = 1 << 41;
pub const WAY: u64 = 1 << 42;
/// What light there is all through a great hall, once for everything in it that goes all through it ([`light_of`]).
const HALL: u64 = 1 << 44;
/// And the small ones that stand in glass cases there.
const CASE: u64 = 1 << 45;
pub fn light_of(h: &Here) -> Option<u64> {
    great::is(h.house).then_some(HALL | h.no << 32)
}
/// Dolls of nobody have numbers from here on, and no person ever has.
pub const NOBODY: Id = 0xC000_0000;
pub fn is_nobody(id: Id) -> bool {
    id >= NOBODY
}
/// The doll of a trunk that hangs there with nobody on it: of which house, and under which docket.
pub fn nobody(no: u64, tok: Tok) -> Id {
    NOBODY | (no as u32 & 7) << 27 | tok & 0x07FF_FFFF
}

/// Whatever comes down as hard as that is felt by all that hangs and flies in a great hall ([`Air::blow`]).
const HEAVY: f32 = 0.9;
/// Up to here a machine with nobody in it is worked out in every picture, metres. (How far off none is drawn any more is a matter of the house: `Sight`.)
const NEAR: f32 = 8.0;
/// So long after the last house has gone out of sight nobody is coming back in a hurry, seconds.
const AWAY: f32 = 240.0;

// ------------------------------------------------------------------------------------------ what everybody is told

/// One house in one picture: what is the same for everything in it.
#[derive(Clone, Copy)]
pub struct Here<'a> {
    /// a small number that no other house in sight has
    pub no: u64,
    pub lot: (u16, u16),
    /// 0 the municipal one, 1 the black one; and 2 and 3 the great ones of the two capitals (`great.rs`)
    pub house: u8,
    /// from the house's own room (`civ/own/mill/numbers.rs`) into the world
    pub room: Affine3A,
    pub plan: &'static Layout,
    /// the latest word from the simulation, and is it a new one?
    pub look: &'a Arc<Look>,
    pub news: bool,
    /// the clock of the works as it is shown, seconds. By that clock the simulation said all this so long ago: whatever goes has gone so much further since. (Just now and then a hair
    /// less than nought: then it has not got quite so far yet)
    pub now: f64,
    pub since: f32,
    /// how fast that clock goes against ours: 0 the world stands still
    pub pace: f32,
}
impl Here<'_> {
    /// Something here under such a docket, as a number that is nobody else's in all the houses: for [`Moment::goes`].
    pub fn key(&self, tok: Tok) -> u64 {
        self.no << 32 | tok as u64
    }
    /// Whose doll it is that this wears, if it has one: somebody, or a trunk with nobody on it.
    pub fn who(&self, p: &Piece) -> Option<Id> {
        doll(self.no, p)
    }
}
fn doll(no: u64, p: &Piece) -> Option<Id> {
    match &p.is {
        // (of two in one block it is the first whose block it is. The other is in there, and has none of their own)
        Seen::Soul(id) | Seen::Pair(id, _) => Some(*id),
        Seen::Part(l) if l.seat() == Seat::Torso && l.pressed.is_none() => Some(nobody(no, p.tok)),
        _ => None,
    }
}

/// One picture: how long it is, who looks, and everything it is drawn with.
pub struct Moment<'a> {
    pub dt: f32,
    /// a clock that never stops, seconds; it was at nought not long ago
    pub clock: f32,
    pub eye: Vec3,
    pub facing: Vec3,
    pub you: &'a You,
    /// how dark it is outside, 0 .. 1, and how hard it rains
    pub night: f32,
    pub rain: f32,
    pub cast: &'a mut Cast,
    pub floor: &'a mut Floor,
    pub air: &'a mut Air,
    /// what nodes hang in. Its space is the world's
    pub on: &'a mut Gd<Node3D>,
    pub store: &'a Arc<Store>,
    /// what is heard, once and all the while, and what is going to be (`mill_ear.rs`)
    pub heard: &'a mut Vec<Heard>,
    pub hums: &'a mut Vec<Hums>,
    pub soon: &'a mut Vec<&'static str>,
    /// where the floor shakes just now, and how much (`What::Jolt`)
    pub jolts: &'a mut Vec<(Vec3, f32)>,
    /// how far one sees what there is in the house that is just being drawn
    pub sight: &'static Sight,
    hands: &'a mut Hands,
    goods: &'a mut Goods,
    said: &'a mut FxHashMap<Id, f32>,
    asks: &'a Sender<Wanted>,
}
impl Moment<'_> {
    /// `by` (any number, as long as it stays the same) has hold of somebody, so. To be said in every picture for as long as it has. Whoever had them in the last picture has let go of them
    /// then, and they are taken from there to here within some tenths of a second.
    pub fn holds(&mut self, id: Id, by: u64, mut m: Milled) {
        let head = m.off.iter().find(|p| p.0 == Part::Head).map(|p| p.1);
        // (whoever has only just been called has stood in the hall until now, on their own feet)
        if !self.hands.knows(id) { if let Some(seat) = self.cast.on_their_feet(id) { self.hands.stood(id, seat); } }
        // (stations are asked first: whoever has been taken from the rail is not on the rail any more, whatever that says)
        if self.hands.holds(id, by, &m.room, &mut m.held, head.as_ref(), self.dt) {
            self.cast.milled.insert(id, m);
            self.said.insert(id, 0.0);
        }
    }
    /// The same for something that nobody is: it ([`Here::key`]) is to be there now, in the world, as far as `by` is concerned. Says where it is drawn. To be asked once in every picture for
    /// everything that is drawn: so that the next who has it knows where it comes from. A thing is where the joint is that it was on by, turned as that is (`bloom_mill::rig::Frame::things`);
    /// a block is where its middle is, a load where it lies.
    pub fn goes(&mut self, what: u64, by: u64, at: Affine3A) -> Affine3A {
        self.hands.goes(what, by, at, self.dt)
    }
    /// The same, and it is drawn there: a limb, a trunk that has been pressed, a block of nobody in particular. Whoever has it, it is the same node, for as long as somebody says this in
    /// every picture in which it is to be seen (or in every few). Says where it is.
    pub fn lies(&mut self, h: &Here, p: &Piece, by: u64, at: Affine3A) -> Affine3A {
        let key = h.key(p.tok);
        let at = self.goes(key, by, at);
        let store = self.store;
        self.goods.lies(key, p, &at, self.on, &mut || { let c = bloom_core::world::lit::light(&mut Reader::new(store), at.translation.into()); Vector4::new(c[0], c[1], c[2], c[3]) });
        at
    }
    /// It is there from now on, as far as `by` is concerned, and nobody has seen it go there from wherever it was: it is not brought.
    pub fn appears(&mut self, h: &Here, p: &Piece, by: u64, at: Affine3A) {
        self.hands.is_there(h.key(p.tok), by, at);
    }
    /// Where it lay in the last picture, whoever had it then.
    pub fn lay(&self, h: &Here, p: &Piece) -> Option<Affine3A> {
        self.goods.lay(h.key(p.tok))
    }
    /// It is going to lie about soon ([`Moment::lies`]), and is to be ready by then.
    pub fn expects(&mut self, h: &Here, p: &Piece) {
        self.goods.expects(h.key(p.tok), p);
    }
    /// It is not to be seen any more, from this picture on: it is on somebody, or in something.
    pub fn gone(&mut self, h: &Here, p: &Piece) {
        self.goods.none(h.key(p.tok));
    }
    /// Lamps and sky at some place: 0 .. 1 each.
    pub fn light(&self, p: Vec3) -> [f32; 4] {
        bloom_core::world::lit::light(&mut Reader::new(self.store), p)
    }
    pub fn cell(&self, p: Vec3) -> Vector4 {
        let c = self.light(p);
        Vector4::new(c[0], c[1], c[2], c[3])
    }
    /// Can it be seen from here, or is there a wall before it?
    pub fn shows(&self, p: Vec3) -> bool {
        self.cast.bare || space::shows(&mut Reader::new(self.store), self.eye, p)
    }
}

// ------------------------------------------------------------------------------------------ a machine

/// A score that is to be written: for which machine, and for which of its jobs.
struct Wanted {
    key: u64,
    turn: u64,
    make: &'static Make,
    rig: Arc<Rig>,
    spec: Spec,
    job: Job,
    long: f32,
}
/// Whoever writes them, on a thread of its own: some take longer than a picture may, and whoever comes in wants two dozen of them at once.
struct Writer {
    jobs: Sender<Wanted>,
    done: Receiver<(u64, u64, Score)>,
}
impl Default for Writer {
    fn default() -> Writer {
        let (jobs, rx) = unbounded::<Wanted>();
        let (tx, done) = unbounded();
        bloom_core::crew::run("scorer", move || {
            while let Ok(w) = rx.recv() { if tx.send((w.key, w.turn, w.written())).is_err() { return; } }
        });
        Writer { jobs, done }
    }
}
impl Wanted {
    /// The same score as in the simulation, out of the same few numbers. (Whoever cannot say what they would do does nothing, there as well.)
    fn written(&self) -> Score {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.make.score)(&self.rig, &self.spec, &self.job))).unwrap_or_else(|_| { let mut s = Score::new(&self.rig, self.job.seed); s.end(self.long); s.done() })
    }
}

/// A job that goes on, as it is shown.
struct Run {
    /// its number, and what it was written from
    turn: u64,
    score: Score,
    t: f32,
    /// up to where it has been heard, and seen to spray
    heard: f32,
    /// the dolls of its bodies, in the order of the score; and what a press will have made of each
    who: Vec<Option<Id>>,
    due: Vec<Option<Option<Due>>>,
    /// the trunk of the first of them, whose head has come off here and is here still: it has a doll of its own already, for the moment in which the head goes and it stays
    left: Option<Id>,
    /// has it been worked out at all?
    begun: bool,
}
/// A machine as it stood when it was last worked out.
struct Stood {
    rig: Arc<Rig>,
    pose: Pose,
    frame: Frame,
    who: Vec<Body>,
    /// where the end of a neck is in each of its collars: on which part, and where on it
    necks: Vec<(u16, Affine3A)>,
}
struct One {
    st: St,
    make: &'static Make,
    spec: Spec,
    kind: Kind,
    key: u64,
    /// from its own room into the world, and back
    at: Affine3A,
    back: Affine3A,
    it: Option<Stood>,
    run: Option<Run>,
    /// which score has been asked for last, and the one that has come
    asked: Option<u64>,
    came: Option<(u64, Score)>,
    /// seconds it has run, how fast it runs (that takes a moment, up and down), and how much current there is
    ran: f32,
    rate: f32,
    power: f32,
    clocks: Clocks,
    /// is it to be seen, and for how many looks has there been nothing of it? when one looks again
    seen: bool,
    blind: u8,
    peek: f32,
    /// how far off it is; in which picture it is due; how long it has been owed; and has it been worked out in this one?
    dist: f32,
    beat: u32,
    owed: f32,
    fresh: bool,
    /// it is about something else than when it was worked out last
    turned: bool,
    /// in a great hall: is it among those that are worked out in this picture? And in which it was last
    may: Option<bool>,
    last: u32,
    /// how far off it counts as, against how far it is: what is as high as a house is as large in the picture from far off as others are from near by. (In the towns nothing is)
    near: f32,
    /// how it had hold of them when it was last worked out, and who sits in its collars
    held: Vec<(Id, Milled)>,
    seated: Vec<(Id, Affine3A, bloom_mill::body::Mask)>,
    /// heads that run it and for whom it has no collar: they sit somewhere inside, and nobody sees them
    within: Vec<Id>,
    ear: Ear,
    hums: Vec<Hums>,
    burns: Vec<(Vec3, [f32; 3], f32)>,
    /// blocks that are nobody's: which of those in it, and where its middle is, in its own room
    blocks: Vec<(usize, Affine3A)>,
    /// likenesses of whoever is in it, in iron: how each is held, by its number in the score
    irons: Vec<(usize, Held)>,
    casts: FxHashMap<usize, Casting>,
    /// whoever is being made a second time in it, as far as there is anything of them yet; and whose doll waits for that, and is not seen until then
    second: Option<Box<Second>>,
    waits: Option<Id>,
}
impl One {
    fn new(no: u64, st: St, m: &'static Machine, room: &Affine3A) -> Option<One> {
        let make = station::by_id(m.make)?;
        let at = *room * m.at;
        Some(One {
            st, make, spec: m.spec, kind: Kind::of(make.id, &m.spec), key: STATION | no << 32 | st as u64, at, back: at.inverse(), it: None, run: None, asked: None, came: None, ran: st as f32 * 3.7, rate: 0.0, power: 1.0, clocks: Clocks::default(),
            seen: false, blind: 9, peek: st as f32 * 0.013, dist: 1e3, beat: st as u32 * 7, owed: 0.0, fresh: false, turned: true, may: None, last: 0, near: 1.0, held: vec![], seated: vec![], within: vec![], ear: Ear::default(), hums: vec![], burns: vec![], blocks: vec![], irons: vec![], casts: FxHashMap::default(), second: None, waits: None,
        })
    }
    /// How much light it wants over it: little as long as nobody is in it, and none without current.
    fn lit(&self, house: u8) -> f32 {
        self.power * if self.run.is_some() { 1.0 } else if great::black(house) == 1 { 0.26 } else { 0.42 }
    }
    /// The middle of it, at the height of whoever is in it.
    fn mid(&self) -> Vec3 {
        self.at.transform_point3(Vec3::new(0.0, (self.make.room[2] * 0.4).min(2.4), -0.6))
    }
    /// Is anything of it to be seen from there? One looks for its corners, its middle and its top, a few times a second, and believes the second time that there is nothing.
    fn looked_for(&mut self, m: &Moment) {
        let [w, d, h] = self.make.room;
        let r = &mut Reader::new(m.store);
        let open = m.cast.bare || self.dist < 3.0 || [[0.0, 0.42, -0.45], [-0.42, 0.30, -0.46], [0.42, 0.30, -0.46], [0.0, 0.85, -0.40], [-0.30, 0.80, 0.0], [0.30, 0.80, 0.0], [0.0, 0.25, -0.55]].iter().any(|p| space::shows(r, m.eye, self.at.transform_point3(Vec3::new(p[0] * w, p[1] * h, p[2] * d))));
        self.blind = if open { 0 } else { (self.blind + 1).min(9) };
        self.seen = self.blind < 2;
    }

    /// What there is to be known of the moment before anything is worked out: how far the job has got, how fast it runs, who has come near.
    fn goes_on(&mut self, h: &Here, s: Option<&Station>, m: &mut Moment) {
        let dt = m.dt;
        self.fresh = false;
        self.dist = (self.mid().distance(m.eye) - 2.4).max(0.0);
        // ---- the job
        match s.and_then(|s| s.doing.as_ref()) {
            Some(d) => match &mut self.run {
                Some(r) if r.turn == d.turn => r.t = shown::along(Some(r.t), d.t, d.rate, d.long, h.since),
                _ => match self.came.take().filter(|c| c.0 == d.turn) {
                    Some((turn, score)) => {
                        let t = shown::along(None, d.t, d.rate, d.long, h.since);
                        // (whoever comes round the corner does not hear all that has been before)
                        self.run = Some(Run { turn, score, t, heard: if t < 0.4 { -1.0 } else { t }, who: vec![], due: vec![], left: None, begun: false });
                        self.turned = true;
                    }
                    // (it takes a picture or two. Until the machine has been put together there is nothing its score could be written on; and what nobody could see is not written)
                    None => if let Some(q) = self.it.as_ref().filter(|_| self.asked != Some(d.turn) && self.dist < m.sight.machines) {
                        self.asked = Some(d.turn);
                        let _ = m.asks.send(Wanted { key: self.key, turn: d.turn, make: self.make, rig: q.rig.clone(), spec: self.spec, job: d.job, long: d.long });
                    },
                },
            },
            None => if self.run.take().is_some() { self.turned = true },
        }
        if self.second.as_ref().is_some_and(|q| self.run.as_ref().is_none_or(|r| r.turn != q.turn())) { (self.second, self.waits) = (None, None); }
        // (whoever has been taken out of it, or has gone on, is not held here any more: not for one picture)
        let there = |id: &Id| s.and_then(|s| s.doing.as_ref()).is_some_and(|d| d.who.iter().flatten().chain(d.things.iter().map(|t| &t.1)).any(|p| doll(h.no, p) == Some(*id)));
        self.held.retain(|q| there(&q.0));
        // ---- does it run? A stopped machine runs down, and comes up again
        let (goes, fed) = s.map_or((1.0, 1.0), |s| (if s.halt || s.stuck || s.still || s.dark { 0.0 } else { s.doing.as_ref().map_or(1.0, |d| d.rate.clamp(0.0, 1.5)) }, if s.dark { 0.0 } else { 1.0 }));
        let goes = goes * h.pace.min(1.0);
        self.rate += (goes - self.rate) * (1.0 - (-dt / if goes < self.rate { 0.22 } else { 0.5 }).exp());
        self.power += (fed - self.power) * (1.0 - (-dt / 0.35).exp());
        self.ran += dt * self.rate;
        // ---- who has come near, and who looks at it?
        let p = self.back.transform_point3(m.you.pos);
        let [w, d, _] = self.make.room;
        // (whoever stands just at the edge of that has not come and gone with every step)
        let far = if self.clocks.near >= 0.0 { 3.0 } else { 2.4 };
        let near = |p: Vec3| p.y.abs() < 2.4 && p.z < d * 0.5 && (p.x.abs() - w * 0.5).max(0.0).hypot((-p.z - d * 0.5).max(0.0)) < far;
        let close = self.dist < 9.0 && (m.you.here && near(p) || m.cast.near(self.mid(), 6.5).any(|v| m.cast.is_up(v.1) && near(self.back.transform_point3(v.0))));
        let face = self.seated.first().map_or_else(|| self.mid(), |s| s.1.transform_point3(Vec3::new(0.0, 0.2, -0.18)));
        let to = face - m.eye;
        let stared = self.seen && to.length() < 9.0 && to.normalize_or(Vec3::X).dot(m.facing.normalize_or(Vec3::NEG_Z)) > 1.0 - 0.02 - 0.08 / to.length().max(1.0);
        let tick = |c: &mut f32, on: bool| *c = if on { if *c < 0.0 { 0.0 } else { *c + dt } } else if *c >= 0.0 { -dt } else { *c - dt };
        tick(&mut self.clocks.near, close);
        tick(&mut self.clocks.stare, stared);
        let there = self.clocks.near.max(self.clocks.stare);
        if there >= 0.0 { self.clocks.stood = there; }
        self.clocks.empty = s.map_or(99.0, |s| s.empty + if s.empty >= 0.0 { h.since } else { 0.0 });
        (self.clocks.night, self.clocks.rain) = (m.night, m.rain);
        self.peek -= dt;
        if self.peek <= 0.0 {
            self.peek = if self.dist < 20.0 { 0.09 } else { 0.18 } + (self.st % 5) as f32 * 0.008;
            if self.dist < m.sight.machines { self.looked_for(m) } else { (self.seen, self.blind) = (false, 9) }
            if let Some(n) = m.floor.node(self.key) { let v = self.drawn(); if n.is_visible() != v { n.set_visible(v); } }
        }
    }
    /// Is it in the picture? (Whatever is near is, wall or no wall: one steps round a corner sooner than one can look.)
    fn drawn(&self) -> bool {
        self.seen || self.dist * self.near < 11.0
    }
    /// How often it is worked out just now, in pictures; 0: not at all.
    fn every(&self, m: &Moment) -> u32 {
        let (busy, dist) = (self.run.is_some(), self.dist * self.near);
        if !self.seen { return if dist < 11.0 { 4 } else if busy && self.dist < m.sight.machines { 30 } else { 0 }; }
        let behind = self.dist > 5.0 && (self.mid() - m.eye).dot(m.facing) < -1.0;
        // (what only breathes may do that in every other picture; what has hold of somebody is worked out as often as they are)
        let e = if busy { if dist < 20.0 { 1 } else if dist < 34.0 { 2 } else { 4 } } else if dist < NEAR { 1 } else if dist < 18.0 { 2 } else if dist < 30.0 { 3 } else { 6 };
        if behind { e * 4 } else { e }
    }

    /// Before people are drawn: how it stands now, and how it has hold of whoever is in it.
    fn stands(&mut self, h: &Here, s: Option<&Station>, m: &mut Moment) {
        let every = self.every(m);
        self.owed += m.dt;
        self.beat = self.beat.wrapping_add(1);
        // (whoever runs it sits in its collars, and as long as it has not come there are none: in a great hall one would see their heads hang in the dark by themselves, from the one end to the other)
        if self.it.is_none() && great::is(h.house) { self.within = s.map_or(vec![], |s| s.heads.iter().map(|q| q.0).collect()); }
        let first = self.run.as_ref().is_some_and(|r| !r.begun);
        // (what it did before has come to an end: that is seen, or heard to stop, once, even from round the corner)
        let turned = self.turned && self.dist < m.sight.machines;
        if !turned && self.may.map_or(every == 0 || self.beat % every != 0, |m| !m) {
            self.says(m);
            return;
        }
        self.last = self.beat;
        let Some(q) = &mut self.it else { return };
        (self.fresh, self.turned) = (true, false);
        let rig = q.rig.clone();
        // ---- what it knows of the moment
        let run = self.run.as_mut();
        let mut now = Now {
            clock: m.clock, run: self.ran, rate: self.rate, t: run.as_ref().map(|r| r.t),
            eyes: nearest_eyes(self.at.translation.into(), m.you, m.cast).map(|e| self.back.transform_point3(e)),
            mood: 0.0, awake: 1.0, lean: [0.0; 2], seed: h.no as u32 * 97 + self.st as u32, heads: Default::default(), clocks: self.clocks, state: s.map_or(0.0, |s| s.state), beat: if great::is(h.house) { crate::great_shade::beat(h) } else { 0.0 },
            // (the desk from which all of it is run knows how all of it stands)
            show: if s.is_some_and(|s| s.id == "control") { h.look.desk.as_ref().map_or([0; 4], |d| d.told) } else { [0; 4] }, ..Default::default()
        };
        if let Some(s) = s {
            for (k, (id, mind)) in s.heads.iter().enumerate().take(6) {
                now.heads[k] = Mind { gaze: m.cast.gaze(*id).map(|g| self.back.transform_point3(g)), there: true, ..*mind };
            }
            if let Some((_, h)) = s.heads.first() { (now.mood, now.awake) = ((h.glad - 0.6 * h.fear - h.pain).clamp(-1.0, 1.0), h.on as u8 as f32); }
        }
        // (which lamps are lit over the little doors, how many are about, and what time it is)
        if self.make.id == "pickup" { now.show = h.look.show; }
        rig.still_into(&mut q.pose);
        (q.pose.now, q.pose.rate) = (m.clock, self.rate);
        (self.make.habit)(&rig, &self.spec, &mut q.pose, &now);
        // ---- and over that the job
        self.held.clear();
        self.irons.clear();
        self.blocks.clear();
        if let Some(r) = run {
            r.score.pose(&mut q.pose, r.t);
            if self.rate < 0.98 { sags(&rig, &mut q.pose, 1.0 - self.rate, m.clock); }
            if self.power < 0.99 { q.pose.lamp.iter_mut().for_each(|l| *l *= self.power); }
            // (the next has begun, and is not written yet: it stands as it stood at the end of the last, and has nobody)
            let d = s.and_then(|s| s.doing.as_ref()).filter(|d| d.turn == r.turn);
            // (nobody is as they were made until a machine has had hold of them for a while: a few times round, and it has them where it wants them)
            let fig = Figure::new(d.map_or(1.65, |d| d.job.tall).clamp(0.5, 3.2));
            let rounds = if first { 4 } else { 1 };
            r.begun = true;
            if first { q.who = vec![fig.pose(&Held { seat: Affine3A::from_translation(Vec3::Y * 1.2), ..Default::default() }, 0.0)]; }
            let mut held = vec![];
            for i in 0..rounds {
                rig.solve_parts(&q.pose, &q.who, &mut q.frame);
                held = r.score.held(&rig, &q.pose, &q.frame, &q.who, r.t);
                if i + 1 < rounds { q.who = held.iter().map(|h| fig.pose(h, r.t)).collect(); }
            }
            r.takes_in(h, d, m.cast);
            let hurts = r.score.between(r.t - self.owed, r.t).iter().map(|c| match c.what { What::Hurt(v) => v, What::Deed(Deed::Off(..)) => 1.0, _ => 0.0 }).fold(0.0, f32::max);
            let (off, apart) = r.taken(d, &q.frame);
            q.who.resize_with(held.len(), Body::default);
            for (i, h) in held.into_iter().enumerate() {
                if h.iron.is_some_and(|q| q.1 >= 0.0) { self.irons.push((i, h.clone())); }
                let Some(Some(id)) = r.who.get(i).copied() else {
                    // (somebody whom one does not see yet, or something that is nobody: it goes by where they would be)
                    q.who[i] = fig.pose(&h, r.t);
                    if h.iron.is_none() { self.blocks.push((i, match &h.crush { Some(c) if h.block <= 0.0 => c.room, _ => h.seat })); }
                    continue;
                };
                if !m.cast.bodies.contains_key(&id) { q.who[i] = fig.pose(&h, r.t); }
                let one = i == 0;
                if let Some(id) = r.left.filter(|_| one) { self.held.push((id, Milled { room: self.at, held: Held { fight: 0.0, sees: None, ..h.clone() }, ..Default::default() })); }
                self.held.push((id, Milled { room: self.at, held: h, off: if one { off.clone() } else { vec![] }, apart: if one { apart.clone() } else { vec![] }, hurts: if one { hurts } else { 0.0 }, due: r.due.get(i).copied().flatten().flatten(), every: 0 }));
            }
            // ---- somebody is made a second time there: until they open their eyes they are drawn in as many pieces as there are of them (`second.rs`), and not as they will be
            if self.make.id == "copyist" {
                if let Some(d) = d.filter(|_| self.second.as_ref().is_none_or(|q| q.turn() != r.turn)) { self.second = Second::of(r.turn, d.option, &r.score).map(Box::new); }
                let there = r.who.get(1).copied().flatten();
                self.waits = there.filter(|id| self.second.as_ref().is_some_and(|q| !q.is_theirs(r.t, m.cast.has(*id) != 0)));
            }
            // (a head that is a thing here, and somebody all the same: one that lies there to be put on, or whose trunk one has not seen come away from it)
            for (k, p) in d.iter().flat_map(|d| &d.things) {
                if let (Seen::Soul(id), Some(at)) = (&p.is, q.frame.things.get(*k as usize)) {
                    if r.who.contains(&Some(*id)) || at.matrix3.x_axis.length_squared() < 1e-4 { continue; }
                    self.held.push((*id, Milled { room: self.at, held: Held { seat: *at, neck: true, fight: 0.3, ..Default::default() }, ..Default::default() }));
                }
            }
        } else {
            if self.power < 0.99 { q.pose.lamp.iter_mut().for_each(|l| *l *= self.power); }
            q.who.clear();
            // (nobody in it who will have moved by the time people have been drawn: that is all of it, and once is enough)
            rig.solve_into(&q.pose, &q.who, &mut q.frame);
        }
        // ---- heads that run it are where their collars are
        self.seated.clear();
        self.within.clear();
        if let Some(s) = s {
            for (k, (id, _)) in s.heads.iter().enumerate() {
                let Some((b, at)) = q.necks.get(k) else { self.within.push(*id); continue };
                let mask = throat::face(self.make.id, &self.spec, &now, k);
                self.seated.push((*id, self.at * q.frame.bones[*b as usize] * *at, bloom_mill::body::Mask { gaze: mask.gaze.map(|g| self.at.transform_point3(g)), ..mask }));
            }
        }
        self.says(m);
    }
    /// Whoever it has hold of, it has hold of in this picture as well.
    fn says(&self, m: &mut Moment) {
        if let Some(id) = self.run.as_ref().and_then(|r| r.left) { m.cast.unseen.insert(id); }
        m.cast.unseen.extend(self.waits);
        m.cast.unseen.extend(&self.within);
        for (id, h) in &self.held { m.holds(*id, self.key, Milled { hurts: if self.fresh { h.hurts } else { 0.0 }, ..h.clone() }); }
        for (id, at, mask) in &self.seated { m.cast.set.insert(*id, (*at, *mask, false)); }
    }

    /// After people have been drawn: it goes round to where they are now, and is put on the sheet; and all that comes of it.
    fn comes_round(&mut self, h: &Here, s: Option<&Station>, m: &mut Moment) {
        if !self.fresh {
            // (its lamps burn in every picture)
            if self.seen { for (i, l) in self.burns.iter().enumerate() { m.air.lamp(self.key ^ (i as u64) << 48, l.0, l.1, l.2) } }
            return;
        }
        let owed = std::mem::take(&mut self.owed);
        let Some(q) = &mut self.it else { return };
        for (i, id) in self.run.iter().flat_map(|r| r.who.iter().enumerate()) {
            if let Some(b) = id.and_then(|id| m.cast.bodies.get(&id)) { if i < q.who.len() { q.who[i] = b.clone() } }
        }
        if !q.who.is_empty() { q.rig.solve_into(&q.pose, &q.who, &mut q.frame); }
        if self.seen || self.dist < 11.0 { m.floor.pose(self.key, &q.pose, &q.frame); }
        if let (Some(b), Some(r), Some(d)) = (&mut self.second, &self.run, s.and_then(|s| s.doing.as_ref())) {
            let (of, there) = (r.who.first().copied().flatten(), r.who.get(1).copied().flatten());
            // (whose head it is to be the simulation says; where nobody has any books, hers as it is. And how it comes out of the mould is hers in any case)
            let mine = of.and_then(|id| m.cast.figure(id));
            let head = d.things.iter().find(|t| t.0 == TO_BE).and_then(|t| if let Seen::Part(l) = &t.1.is { Some(l.limb) } else { None }).or(mine.as_ref().and_then(|f| f.head));
            if let (Some(l), Some(f)) = (head, &mine) { b.is_to_be(l, f.cast); }
            // (somebody has taken it out of there before it was finished; or it is there itself by now)
            let gone = d.turn == r.turn && d.who.len() > 1 && d.who[1].is_none();
            if gone || self.dist > 26.0 || there.is_some() && self.waits.is_none() { b.is_gone(); } else {
                let cell = m.cell(self.at.transform_point3(Vec3::new(-1.05, 1.6, -0.7)));
                b.shows(&Table { rig: &q.rig, pose: &q.pose, frame: &q.frame, who: &q.who, score: &r.score, job: &d.job, option: d.option, t: r.t, room: &self.at, hers: of.and_then(|id| m.cast.mien(id)), cell }, owed, m.on);
            }
        }
        // ---- a ladle carries its fire with it, over the whole hall
        if self.make.id == "ladle" {
            if let (Some(fire), Some(l)) = (great::known(h.house).and_then(|g| g.doors.iter().find(|d| d.0 == h.plan.machines[self.st as usize].id)).map(|d| d.1), q.rig.lamps.iter().max_by(|a, b| a.reach.total_cmp(&b.reach))) {
                let k = q.rig.lamps.iter().zip(&q.pose.lamp).filter(|p| p.0.reach >= l.reach).map(|p| *p.1).fold(0.0, f32::max);
                m.air.carries(fire, (self.at * q.frame.bones[l.bone as usize]).transform_point3(l.at), k.clamp(0.0, 1.2));
            }
        }
        // ---- the fire behind the door is as bright in the hall as the door is open
        if self.make.id == "furnace" {
            if let Some(b) = q.rig.has("door") { let fire = great::known(h.house).map_or(Some(0), |g| g.doors.iter().find(|d| d.0 == h.plan.machines[self.st as usize].id).map(|d| d.1)); if let Some(fire) = fire { m.air.stoke(fire, ((q.pose.turn[b as usize].to_axis_angle().1.to_degrees() - 3.0) / 55.0).clamp(0.12, 1.0), 0.0); } }
        }
        let run = self.run.as_mut();
        let (from, to) = run.as_ref().map_or((0.0, 0.0), |r| (r.heard.max(r.t - owed.max(0.001) * 2.0 - 0.02).max(0.0), r.t));
        // ---- what flies off it, and what it lights up
        self.burns.clear();
        if self.seen {
            self.burns.extend(q.rig.lamps.iter().zip(&q.pose.lamp).map(|(l, k)| ((self.at * q.frame.bones[l.bone as usize]).transform_point3(l.at), l.rgb.map(|c| c * k.max(0.0)), l.reach)));
            m.air.machine(&Step { key: self.key, rig: &q.rig, pose: &q.pose, frame: &q.frame, who: &q.who, score: run.as_ref().map(|r| &r.score), from, to, run: if self.rate > 0.3 { m.clock } else { 0.0 }, at: self.at }, &mut Blocks(Reader::new(m.store)));
        }
        // ---- what one hears of it, and what the floor makes of it
        self.hums.clear();
        let from = run.as_ref().map_or(0.0, |r| r.heard);
        if self.dist < 34.0 {
            let w = bloom_mill::heard::Sight { id: self.make.id, rig: &q.rig, score: run.as_ref().map(|r| &r.score), pose: &q.pose, frame: &q.frame, who: &q.who, at: &self.at };
            self.ear.listen(&w, from, to, owed, self.rate, self.key << 8, m.heard, &mut self.hums);
            for n in self.ear.soon.drain(..) { if !m.soon.contains(&n) { m.soon.push(n) } }
            for c in run.iter().flat_map(|r| r.score.between(from.max(to - 0.5), to)) { if let What::Jolt(v) = c.what { m.jolts.push((self.at.translation.into(), v)); m.cast.jolted(self.at.translation.into(), v); if v >= HEAVY { m.air.blow(v.min(1.5)); } } }
        }
        if let Some(r) = run { r.heard = r.t.max(r.heard); }
        self.lays_out(h, s, m);
        // ---- and whoever stands in it in iron
        let of = self.run.as_ref().and_then(|r| r.who.first().copied().flatten());
        let irons = &self.irons;
        self.casts.retain(|k, c| of == Some(c.of) && irons.iter().any(|q| q.0 == *k));
        for (k, h) in irons {
            if !self.casts.contains_key(k) { if let Some(c) = of.and_then(|id| Casting::of(id, m)) { self.casts.insert(*k, c); } }
            if let Some(c) = self.casts.get_mut(k) { c.stands(&self.at, h, owed, m); }
        }
    }
    /// Whatever is nobody and is in it: limbs that have come off somebody or are to be put on them, limbs that came by themselves, blocks.
    fn lays_out(&mut self, h: &Here, s: Option<&Station>, m: &mut Moment) {
        if !self.drawn() { return; }
        let (Some(q), Some(r), Some(d)) = (&self.it, &self.run, s.and_then(|s| s.doing.as_ref())) else { return };
        if d.turn != r.turn { return; }
        let first = r.who.first().copied().flatten();
        let there = |k: u8| q.frame.things.get(k as usize).filter(|x| x.matrix3.x_axis.length_squared() > 1e-4).map(|x| self.at * *x);
        for (k, p) in &d.things {
            let Some(at) = there(*k) else { m.gone(h, p); continue };
            let Seen::Part(_) = &p.is else { m.lies(h, p, self.key, at); continue };
            // (as long as it is on them it is seen on them. But what has just been put on them is seen here until they have been drawn anew with it)
            let part = match r.score.part_of(*k, r.t) {
                Some(p) => p,
                None => match r.score.part_of(*k, 0.0).filter(|p| first.is_some_and(|id| m.cast.has(id) & p.bit() == 0)) { Some(p) => p, None => { m.gone(h, p); continue } },
            };
            // (and it may be on its way already, cut off the body it was on: `milled.rs`. Whoever has it next is to know all the same where it comes from)
            if came_off(&r.score, *k, r.t) && first.is_some_and(|id| m.cast.has_piece(id, part)) {
                m.gone(h, p);
                m.expects(h, p);
                m.goes(h.key(p.tok), self.key, at);
                continue;
            }
            m.lies(h, p, self.key, at);
        }
        // ---- limbs that have come by themselves: which of the score's things each of them is goes by what it is
        let mut left: Vec<&Piece> = d.who.iter().flatten().filter(|p| matches!(&p.is, Seen::Part(l) if l.seat() != Seat::Torso && l.pressed.is_none())).collect();
        if !left.is_empty() {
            for k in (0..r.score.things() as u8).filter(|k| d.things.iter().all(|t| t.0 != *k)) {
                let Some(part) = r.score.part_of(k, r.t) else { continue };
                let Some(i) = left.iter().position(|p| matches!(&p.is, Seen::Part(l) if l.seat().i() == part as usize)) else { continue };
                let p = left.remove(i);
                match there(k) { Some(at) => { m.lies(h, p, self.key, at); } None => m.gone(h, p) }
            }
        }
        // ---- and blocks. (What was somebody's trunk a moment ago, and is one by now, will go on from here as that)
        for p in d.who.iter().flatten().filter(|p| matches!(p.is, Seen::Block(_))) { m.expects(h, p); }
        for (i, at) in &self.blocks {
            let Some(p) = d.who.get(*i).and_then(|p| p.as_ref()) else { continue };
            if matches!(&p.is, Seen::Block(_)) || matches!(&p.is, Seen::Part(l) if l.pressed.is_some()) { m.lies(h, p, self.key, self.at * *at); }
        }
    }
}
impl Run {
    /// Who it is that the score calls the first, the second and so on; and if it presses them, what will have become of them.
    fn takes_in(&mut self, h: &Here, d: Option<&Doing>, cast: &Cast) {
        let Some(d) = d else { self.who.iter_mut().for_each(|w| *w = None); return };
        self.who.resize(d.who.len(), None);
        self.due.resize(d.who.len(), None);
        for (i, p) in d.who.iter().enumerate() {
            let now = p.as_ref().and_then(|p| doll(h.no, p));
            // (whose head has come off is that head from then on, and what hangs there is nobody. But as long as both are still in it one doll is enough for them, and nothing jumps)
            let both = self.who[i].filter(|w| !is_nobody(*w) && Some(*w) != now && d.things.iter().any(|t| t.1.is == Seen::Soul(*w)) && i == 0);
            // (and a trunk that has just been pressed is a block by now. Here it stays what it was, until it is somebody else's)
            let same = self.who[i].filter(|w| now.is_none() && is_nobody(*w) && p.as_ref().is_some_and(|p| matches!(p.is, Seen::Block(_))));
            if i == 0 { self.left = both.and(now).filter(|n| is_nobody(*n)); }
            self.who[i] = both.or(same).or(now);
        }
        for i in 0..self.who.len() {
            if self.due[i].is_some() { continue; }
            let Some(f) = self.who[i].and_then(|id| cast.figure(id)) else { continue };
            let lot = d.who[i].as_ref().map(|p| p.plate.lot).filter(|l| *l > 0);
            self.due[i] = Some(Due::of(&self.score, i as u8, &f, bloom_core::droid::pressed::seed_of(d.job.seed, self.who[i].unwrap_or(0)), lot));
        }
    }
    /// What has come off the first of them by now and is still in this machine, and what is drawn apart from them. (The picture may be a hair before the simulation, that has not taken it
    /// off them yet: then it is off them all the same.)
    fn taken(&self, d: Option<&Doing>, f: &Frame) -> (shown::Taken, shown::Taken) {
        shown::taken(&self.score, self.t, f, &|k| d.is_none_or(|d| d.things.iter().any(|t| t.0 == k) || shown::deed_off(&self.score, k).is_some_and(|n| d.done as usize <= n)))
    }
}
/// Somebody has stopped it. Oil gives a little: every arm sinks by a finger's breadth, one sooner and one later, and hangs there.
fn sags(rig: &Rig, p: &mut Pose, how: f32, _clock: f32) {
    for (i, r) in p.reach.iter_mut().enumerate() {
        let Some(r) = r else { continue };
        let long = rig.arms[i].l1 + rig.arms[i].l2;
        r.shake.y -= how * long * (0.010 + 0.006 * (i % 3) as f32);
    }
}

/// Somebody's likeness in the iron that has been poured round them, or into the hollow they left: their shape, bent as the machine has it (`Held::iron`), and nobody.
struct Casting { of: Id, rig: Gd<NpcRig>, make: Built }
impl Drop for Casting {
    fn drop(&mut self) {
        if self.rig.is_instance_valid() { self.rig.queue_free(); }
    }
}
impl Casting {
    fn of(id: Id, m: &mut Moment) -> Option<Casting> {
        let (rig, make) = m.cast.likeness(id, m.on)?;
        Some(Casting { of: id, rig, make: Built { on: false, charge: 0.0, ghost: false, held: true, ..make } })
    }
    fn stands(&mut self, room: &Affine3A, h: &Held, dt: f32, m: &Moment) {
        let Some((has, heat)) = h.iron else { return };
        let mut r = self.rig.bind_mut();
        r.without(!has);
        let (Some(k), Some(a)) = (r.measure, &mut r.anim) else { return };
        let hold = Hold::of(&Held { fight: 0.0, sees: None, ..h.clone() }, room, a, &k);
        a.held_by(Some(hold));
        let ground = |_: f32, _: f32, y: f32| (y - 60.0, Vec3::Y);
        a.update(dt, &Drive {
            pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: None, mood: Default::default(), signs: Default::default(), talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.45, wind: Vec3::ZERO, hold: [0; 2], arm: None,
            view: None, reel: None, woe: Default::default(), make: Some(&self.make), ground: &ground,
        });
        let Some(node) = a.node() else { return };
        r.base_mut().set_transform(conv::xf(&node, 1.0));
        r.light(m.cell(node.translation.into()));
        // (black where it has set, red where it has not: as the paint of the machines has it, `mill.gdshader`)
        let hot = [heat * heat * 2.6, (heat - 0.25).max(0.0).powi(2) * 2.6, (heat - 0.6).max(0.0).powi(2) * 3.6];
        r.wash(Vector4::new(0.075 + hot[0] * 1.5, 0.070 + hot[1] * 1.5, 0.074 + hot[2] * 1.5, 0.97));
        r.show(None);
    }
}

// ------------------------------------------------------------------------------------------ a house

struct House {
    no: u64,
    lot: (u16, u16),
    house: u8,
    room: Affine3A,
    plan: &'static Layout,
    look: Arc<Look>,
    news: bool,
    clock: Clock,
    /// seconds since anybody said anything of it
    quiet: f32,
    all: Vec<One>,
    ways: Ways,
    /// what it has hung up to see by
    lamps: Lamps,
    /// and what has grown in it
    grown: Grown,
    /// the cage in which one goes up and down there
    cage: Cage,
    /// in a great one: the lamp that throws whoever goes by on the wall
    shade: Shade,
    /// and its walls, that move
    walls: Walls,
    /// and its window over the street
    glass: Glass,
    /// the glasses in the cabin over the middle of its hall, and the lamp on the roof of that
    tubes: Tubes,
    beam: Beam,
    /// whose lattice of light is looked at next
    turn: usize,
}
impl House {
    fn here(&self) -> Here<'_> {
        Here { no: self.no, lot: self.lot, house: self.house, room: self.room, plan: self.plan, look: &self.look, news: self.news, now: self.clock.shown, since: self.clock.since(), pace: self.clock.pace() }
    }
    /// How far from it one is, metres: to its walls, on the flat.
    fn far(&self, p: Vec3) -> f32 {
        let [w, d] = wide(self.house);
        let q = self.room.inverse().transform_point3(p);
        (-q.x).max(q.x - w).max(0.0).hypot((-q.z).max(q.z - d).max(0.0))
    }
}

/// What has to be worked out about a house once, and takes a moment: where everything stands and goes by in it, where a lamp may hang, where the pots go up. Somebody does that the first time one hears of
/// such a house, on a thread of their own. Is it done?
fn surveyed(house: u8) -> bool {
    // (of a great one whoever knows it says so: `great_house.rs`, or the hall in which things are tried)
    if great::is(house) { return crate::great_house::surveyed(house); }
    use std::sync::atomic::{AtomicU8, Ordering};
    static DONE: [AtomicU8; 2] = [const { AtomicU8::new(0) }; 2];
    let n = house.min(1);
    let d = &DONE[n as usize];
    if d.compare_exchange(0, 1, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
        bloom_core::crew::run("surveyor", move || {
            course::layout(n);
            crate::mill_lamps::laid(n);
            mill_air::Works::of(n, Affine3A::IDENTITY);
            d.store(2, Ordering::Release);
        });
    }
    d.load(Ordering::Acquire) == 2
}
/// How wide and how deep the ground is on which a house stands, metres; and what stands where in it.
fn wide(house: u8) -> [f32; 2] {
    great::known(house).map_or_else(|| { let h = bloom_core::civ::own::mill::numbers::house(house); [h.w as f32, h.d as f32] }, |g| g.wide)
}
fn plan(house: u8) -> &'static Layout {
    great::known(house).map_or_else(|| course::layout(house), |g| &g.plan)
}
/// What there is to be seen of the works that somebody is in or before, new at every step: for whoever hands it to the screen (`sim.rs`).
pub fn looks(st: &mut Stage) -> Vec<Arc<Look>> {
    let v = crate::works_trial::looks(st);
    if !v.is_empty() { return v; }
    let v = crate::mill_hall::looks(st);
    if !v.is_empty() { return v; }
    st.soc.works.mills.watched.and_then(|l| st.soc.look_at(l)).map(Arc::new).into_iter().collect()
}

/// Whichever works are near enough to be seen.
#[derive(Default)]
pub struct Works {
    houses: Vec<House>,
    /// what the fronts of all of them stand on that are in sight, whether they have anything to say or not
    fronts: Fronts,
    /// whoever is being put together in the frames of a house, where there is no station for it: what was said of them last, and what there is of them
    pub halves: Vec<Half>,
    frames: Frames,
    /// the last word about houses whose plans are not done yet
    late: Vec<Arc<Look>>,
    hands: Hands,
    goods: Goods,
    writer: Option<Writer>,
    /// whom somebody has hold of, and how long ago that was said, seconds
    said: FxHashMap<Id, f32>,
    clock: f32,
    /// from where one looked in the last picture
    eye: Vec3,
    /// since when no house has been near, seconds
    away: f32,
    /// since somebody last asked: what has been heard, what goes on, what is coming; and where the floor has shaken
    pub heard: Vec<Heard>,
    pub hums: Vec<Hums>,
    pub soon: Vec<&'static str>,
    jolts: Vec<(Vec3, f32)>,
    /// pictures come too slowly: what goes on in a great hall takes its time (`great::Sight::EASY`)
    easy: bool,
    /// whose air it is that one breathes
    airs: Option<(u16, u16)>,
    /// trunks with nobody on them, and whose looks have been handed to the tailors
    trunks: FxHashMap<Id, (Lump, Vec3)>,
    sent: FxHashMap<Id, u64>,
    /// what somebody has picked out on the tube of a master desk, and in which house (`works_beam.rs`)
    pub picked: Option<((u16, u16), crate::works_beam::Picked)>,
    /// in a works to try things in: where everybody was in the last picture (`tells`)
    were: FxHashMap<Id, Vec3>,
}

impl Works {
    /// The latest word from the simulation.
    pub fn hear(&mut self, looks: Vec<Arc<Look>>, land: Option<&Land>) {
        self.fronts.hear(land, self.eye);
        // (what was said of a house while somebody was still at its plans is not lost: as long as the world stands still nobody says it again)
        let late = std::mem::take(&mut self.late);
        for l in late.into_iter().filter(|l| looks.iter().all(|q| q.lot != l.lot)).collect::<Vec<_>>().into_iter().chain(looks) {
            match self.houses.iter_mut().find(|h| h.lot == l.lot && h.house == l.house) {
                Some(h) => {
                    h.clock.hears(l.now);
                    (h.look, h.news, h.quiet) = (l, true, 0.0);
                }
                None => {
                    let Some(stand) = land.and_then(|d| Some(d.towns.get(l.lot.0 as usize)?.lots.get(l.lot.1 as usize)?.stand.clone())).or_else(|| crate::works_trial::stand(l.lot)).or_else(crate::mill_hall::stand) else { continue };
                    if !surveyed(l.house) { self.late.push(l); continue; }
                    let no = (0..8).find(|n| self.houses.iter().all(|h| h.no != *n)).unwrap_or(7);
                    let (room, plan) = (course::in_the_world(&stand), plan(l.house));
                    let all = plan.machines.iter().enumerate().filter_map(|(i, m)| One::new(no, i as St, m, &room)).collect();
                    let mut clock = Clock::default();
                    clock.hears(l.now);
                    self.houses.push(House { no, lot: l.lot, house: l.house, room, plan, look: l, news: true, clock, quiet: 0.0, all, ways: Ways::default(), lamps: Lamps::default(), grown: Grown::default(), cage: Cage::default(), shade: Shade::default(), walls: Walls::default(), glass: Glass::default(), tubes: Tubes::default(), beam: Beam::default(), turn: 0 });
                }
            }
        }
    }
    /// Trunks that hang there with nobody on them, for whoever draws people: they are drawn as anybody is.
    pub fn puppets(&mut self, cast: &Cast) -> Vec<Puppet> {
        let was = std::mem::take(&mut self.trunks);
        for h in &self.houses {
            let mid = h.room.transform_point3(if great::is(h.house) { Vec3::new(46.0, -21.0, 56.0) } else { Vec3::new(12.0, 0.0, 14.0) });
            // (one that is only a thing in a machine, and is to be put under somebody's head, lies there as any part does)
            let all = h.look.stations.iter().filter_map(|s| s.doing.as_ref()).flat_map(|d| d.who.iter().flatten());
            for p in all.chain(h.look.ways.iter().flat_map(|w| w.on.iter().map(|p| &p.1))).chain(h.look.kept.iter().map(|k| &k.2)) {
                if let (Seen::Part(l), Some(id)) = (&p.is, doll(h.no, p)) { self.trunks.insert(id, (*l, mid)); }
            }
        }
        // (whoever is being pressed just now is still what they were, for whoever looks on)
        for id in self.houses.iter().flat_map(|h| &h.all).filter_map(|o| o.run.as_ref()).flat_map(|r| r.who.iter().flatten()) {
            if let Some(q) = was.get(id).filter(|_| !self.trunks.contains_key(id)) { self.trunks.insert(*id, *q); }
        }
        let trunks = &self.trunks;
        self.sent.retain(|id, _| trunks.contains_key(id));
        let mut v = vec![];
        for (id, (l, mid)) in trunks {
            let key = l.key();
            if self.sent.get(id) != Some(&key) {
                self.sent.insert(*id, key);
                cast.order(*id, key, as_one_sees(l));
            }
            v.push(Puppet { id: *id, key, pos: *mid, gaze: *mid + Vec3::NEG_Z, tall: Shell::lump(l).shape().h / 32.0, make: Some(Built::lump(l)), ..Default::default() });
        }
        v
    }

    /// Once in every picture, before people are drawn, and after everything else that has hold of anybody has said so.
    #[allow(clippy::too_many_arguments)]
    pub fn before(&mut self, dt: f32, eye: Vec3, facing: Vec3, you: &You, night: f32, rain: f32, cast: &mut Cast, floor: &mut Floor, air: &mut Air, on: &mut Gd<Node3D>, store: &Arc<Store>) {
        if let Some(b) = air.tried("coarse") { floor.coarse(b); }
        for h in &mut self.houses { h.clock.goes(dt); }
        // (whoever has been put somewhere else altogether sees what there is at once)
        if std::mem::replace(&mut self.eye, eye).distance(eye) > 3.0 { self.houses.iter_mut().flat_map(|h| h.all.iter_mut()).for_each(|o| o.peek = 0.0); }
        // (it begins anew when there is nobody left who goes by it: a clock that has run for days counts in jerks)
        self.clock = if self.houses.is_empty() { 0.0 } else { self.clock + dt * self.houses.iter().map(|h| h.clock.pace()).fold(0.0, f32::max).min(1.0) };
        self.hands.turns();
        self.goods.turns();
        self.hums.clear();
        cast.veiled.clear();
        cast.unseen.clear();
        cast.many.clear();
        cast.spare.clear();
        for h in &self.houses {
            let all = h.look.stations.iter().filter_map(|s| s.doing.as_ref()).flat_map(|d| d.who.iter().flatten()).chain(h.look.ways.iter().flat_map(|w| w.on.iter().map(|p| &p.1))).chain(h.look.kept.iter().map(|k| &k.2));
            cast.veiled.extend(all.filter_map(|p| if let Seen::Pair(_, b) = p.is { Some(b) } else { None }));
        }
        // ---- whoever has gone away from one does not see it any more
        for h in &mut self.houses { h.quiet += dt; }
        let mut gone = vec![];
        self.houses.retain_mut(|h| {
            let far = h.far(eye);
            let stay = far < 90.0 && (h.quiet < 3.0 || far < 30.0);
            if !stay { h.ways.leaves(h.no); gone.push(h.no); }
            stay
        });
        for no in gone { floor.keep(|k| k & (STATION | WAY | LAMP | HALL | CASE) == 0 || k >> 32 & 0xFF != no); }
        // (whoever has only gone round the corner finds everything as it was. Whoever stays away for some minutes gets the room back that all of it takes up)
        let was = self.away;
        self.away = if self.houses.is_empty() { was + dt } else { 0.0 };
        if was <= AWAY && self.away > AWAY { floor.lets_go(); }
        // ---- the nearest is the one whose air one breathes
        let near = self.houses.iter().map(|h| (h.far(eye), h)).filter(|h| h.0 < 70.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|h| h.1);
        match near {
            Some(h) => if self.airs != Some(h.lot) { self.airs = Some(h.lot); air.house(Some(mill_air::Works::of(h.house, h.room))); },
            None => if self.airs.take().is_some() { air.house(None); },
        }
        for h in self.houses.iter().filter(|h| !great::is(h.house)) { self.fronts.has(h.lot, h.house, h.room); }
        crate::laps::lap("works: fronts", || self.fronts.show(floor, on, store));
        let Works { houses, hands, goods, said, clock, heard, hums, soon, jolts, writer, halves, frames, easy, airs, .. } = self;
        let w = writer.get_or_insert_with(Writer::default);
        while let Ok((key, turn, score)) = w.done.try_recv() { if let Some(o) = houses.iter_mut().flat_map(|h| &mut h.all).find(|o| o.key == key) { o.came = Some((turn, score)); } }
        let mut m = Moment { dt, clock: *clock, eye, facing, you, night, rain, cast, floor, air, on, store, heard, hums, soon, jolts, sight: &Sight::TOWN, hands, goods, said, asks: &w.jobs };
        for h in houses {
            m.sight = Sight::of(h.house, *easy);
            if *airs == Some(h.lot) { m.air.sees(m.sight); }
            h.sets_up(&mut m);
            let (mut all, mut ways) = (std::mem::take(&mut h.all), std::mem::take(&mut h.ways));
            let here = h.here();
            for o in &mut all { o.goes_on(&here, here.look.stations.iter().find(|s| s.st == o.st), &mut m); }
            if let Some(g) = great::known(h.house) {
                // (there is a great deal in it, and all of it is known from the beginning)
                m.floor.reserves(PAGES);
                if let Some(k) = light_of(&here) {
                    let (lo, hi) = g.inside();
                    m.floor.hall(k, h.room, lo, hi, 4.0);
                    let mut r = Reader::new(m.store);
                    m.floor.hall_lit(k, &mut |p| round_it(&mut r, p));
                }
                m.air.beats(great_shade::beat(&here), h.walls.held());
                takes_turns(&mut all, &m);
            }
            for o in &mut all { o.stands(&here, here.look.stations.iter().find(|s| s.st == o.st), &mut m); }
            crate::laps::lap("works: ways, before", || ways.before(&here, &mut m));
            (h.all, h.ways) = (all, ways);
        }
        frames.show(halves, &mut m);
        // ---- nobody falls between two hands: whoever has not been spoken of in this picture stays where they were for a moment, for as a rule the next one is about to have them
        let Moment { cast, hands, said, .. } = m;
        cast.milled.retain(|id, m| {
            let t = said.get_mut(id).map(|t| { let was = *t; *t += dt; was });
            if t == Some(0.0) { return true; }
            let stays = t.is_some_and(|t| t < 0.25);
            if stays { hands.stays(*id); m.hurts = 0.0; }
            stays
        });
        said.retain(|id, _| cast.milled.contains_key(id));
    }
    /// And after they have been drawn.
    #[allow(clippy::too_many_arguments)]
    pub fn after(&mut self, dt: f32, eye: Vec3, facing: Vec3, you: &You, night: f32, rain: f32, cast: &mut Cast, floor: &mut Floor, air: &mut Air, on: &mut Gd<Node3D>, store: &Arc<Store>) {
        let picked = self.picked;
        let Works { houses, hands, goods, said, clock, heard, hums, soon, jolts, writer, easy, .. } = self;
        let Some(w) = writer else { return };
        let mut m = Moment { dt, clock: *clock, eye, facing, you, night, rain, cast, floor, air, on, store, heard, hums, soon, jolts, sight: &Sight::TOWN, hands, goods, said, asks: &w.jobs };
        for h in houses {
            m.sight = Sight::of(h.house, *easy);
            let mut all = std::mem::take(&mut h.all);
            let mut ways = std::mem::take(&mut h.ways);
            let here = h.here();
            for o in &mut all {
                let s = here.look.stations.iter().find(|s| s.st == o.st);
                o.comes_round(&here, s, &mut m);
                m.hums.extend(&o.hums);
            }
            crate::laps::lap("works: ways, after", || ways.after(&here, &mut m));
            if let Some(g) = great::known(h.house) {
                let mut walls = std::mem::take(&mut h.walls);
                walls.show(&h.here(), g, &mut m);
                h.walls = walls;
                let mut glass = std::mem::take(&mut h.glass);
                glass.show(&h.here(), g, &mut m);
                h.glass = glass;
                let mut tubes = std::mem::take(&mut h.tubes);
                tubes.show(&h.here(), g, &mut m);
                h.tubes = tubes;
                let mut beam = std::mem::take(&mut h.beam);
                beam.show(&h.here(), g, picked.filter(|p| p.0 == h.lot).map(|p| p.1), &mut m);
                h.beam = beam;
                for (n, (id, at, scale)) in g.cases.iter().enumerate() {
                    if let Some(st) = g.plan.machines.iter().position(|q| q.id == *id) { m.floor.twin(CASE | h.no << 32 | n as u64, STATION | h.no << 32 | st as u64, &(h.room * *at), *scale, m.on); }
                }
            }
            // (its lamps: only of the one whose air one breathes)
            let mut lamps = std::mem::take(&mut h.lamps);
            // (a great house has a cage and growth of its own: whoever has made them says so there)
            if !great::is(h.house) {
                let mut grown = std::mem::take(&mut h.grown);
                crate::laps::lap("works: growth", || grown.show(&h.here(), &mut m));
                h.grown = grown;
                let mut cage = std::mem::take(&mut h.cage);
                cage.show(&h.here(), &mut m);
                h.cage = cage;
            }
            let mut dark = false;
            if self.airs == Some(h.lot) {
                let steady = m.air.steady();
                crate::laps::lap("works: lamps", || lamps.show(&h.here(), &|st| all.iter().find(|o| o.st == st).map_or(1.0, |o| o.lit(h.house)), &|p| h.walls.dark(p) * steady, runs(&all), &mut m));
                dark = true;
            }
            if great::is(h.house) {
                let mut shade = std::mem::take(&mut h.shade);
                let burns = shade.show(&h.here(), &mut m);
                h.shade = shade;
                // (whatever hangs and whatever it hangs from goes by before the great lamp; a machine only stands before one of its own)
                if dark { m.floor.shades(&|k, at| if k & (STATION | LAMP) == 0 { burns } else { k & STATION != 0 && lamps.shadowed(at) }); }
            } else if dark { m.floor.shadows(&|at| m.air.shadowed(at) || lamps.shadowed(at)); }
            (h.all, h.ways, h.lamps) = (all, ways, lamps);
            h.news = false;
        }
        if crate::works_trial::stand((0, 0)).is_some() || crate::mill_hall::stand().is_some() { tells(m.cast, &mut self.were, dt); }
        if self.heard.len() > 96 { let n = self.heard.len() - 96; self.heard.drain(..n); }
        self.soon.truncate(96);
    }
    /// Pictures come too slowly, or do not any more (`godot/scripts/smooth.gd`).
    pub fn goes_easy(&mut self, easy: bool) {
        self.easy = easy;
    }
    /// Is the one whose air one breathes one of the great ones?
    pub fn is_great(&self) -> bool {
        self.houses.iter().any(|h| great::is(h.house) && self.airs == Some(h.lot))
    }
    /// Where the floor has shaken since one asked last, and how hard one feels it who stands there.
    pub fn shakes(&mut self, at: Vec3) -> f32 {
        self.jolts.drain(..).map(|(p, v)| { let d = p.distance(at); if d > 26.0 { 0.0 } else { v / (1.0 + d * d * 0.02) } }).fold(0.0, f32::max)
    }
    /// How much of it runs, 0 .. 1, and the clock by which its heart beats: for whoever makes the noise of the house.
    pub fn runs(&self) -> Option<(f32, f64)> {
        let h = self.houses.first()?;
        Some((runs(&h.all), h.all.iter().find(|o| o.make.id == "drain").map_or(h.clock.shown, |o| o.ran as f64)))
    }
    /// Seconds since its hooter went, if there is one near.
    pub fn hooter(&self) -> Option<f32> {
        self.houses.first().map(|h| h.look.hooter)
    }
    /// What stands where in the nearest, for whoever wants to be shown round it: first the house, from whose own room into the world; then every machine: what it is called there and which
    /// it is, where its foot is, and which way it looks.
    pub fn stands(&self) -> Option<(Affine3A, Vec<(String, Vec3, Vec3)>)> {
        let h = self.houses.first()?;
        let all = h.plan.machines.iter().map(|m| (format!("{}/{}", m.id, m.make), h.room.transform_point3(m.spot([0.0; 3])), h.room.transform_vector3(m.at.transform_vector3(Vec3::NEG_Z)))).collect();
        Some((h.room, all))
    }
    /// Whoever is being made a second time in that house: how many pieces there are of them, how many of those are at home, how much of the five coats of paint is on, and whether it is they themselves by now.
    pub fn second(&self, lot: (u16, u16)) -> Option<(usize, usize, f32, bool)> {
        if let Some(q) = self.frames.stands() { return Some((q.0, q.1, q.2, false)); }
        let h = self.houses.iter().find(|h| h.lot == lot)?;
        h.all.iter().find_map(|o| { let q = o.second.as_ref()?.stands(); Some((q.0, q.1, q.2, o.waits.is_none() && q.0 == 0 && o.held.len() > 1)) })
    }
    pub fn count(&self) -> (usize, usize) {
        (self.houses.len(), self.houses.iter().map(|h| h.all.iter().filter(|o| o.it.is_some()).count()).sum())
    }
}
/// So many pages of the sheet a great house takes up.
const PAGES: usize = 192;
/// Whose turn it is in this picture, in a great hall ([`great::dues`]). One in which there is somebody counts for more than one that only breathes, and one that is as high as a house for more than one in a bay.
fn takes_turns(all: &mut [One], m: &Moment) {
    for o in all.iter_mut() { (o.may, o.near) = (Some(false), (4.0 / o.make.room[2]).min(1.0)); }
    let v: Vec<(f32, u32, u32)> = all.iter().map(|o| (o.dist * o.near * if o.run.is_some() { 0.6 } else { 1.0 }, o.every(m), o.beat.wrapping_add(1).wrapping_sub(o.last))).collect();
    for i in great::dues(&v, m.sight.turns) { all[i].may = Some(true); }
}
/// How much of a house runs, 0 .. 1.
fn runs(all: &[One]) -> f32 {
    let (n, sum) = all.iter().filter(|o| o.make.sort == station::Sort::Station).fold((0, 0.0), |(n, s), o| (n + 1, s + o.rate.min(1.0)));
    sum / n.max(1) as f32
}
impl House {
    /// Whatever the millwright has finished is hung up in its bay, the nearest first; and the light round one of them after another is looked at again.
    fn sets_up(&mut self, m: &mut Moment) {
        let far = |o: &One| o.mid().distance_squared(m.eye);
        let mut wait: Vec<usize> = (0..self.all.len()).filter(|i| self.all[*i].it.is_none()).collect();
        wait.sort_by(|a, b| far(&self.all[*a]).total_cmp(&far(&self.all[*b])));
        // (whoever comes to it from the street finds the first of them there, and the rest while they go down)
        for i in wait.into_iter().take(6) {
            let o = &mut self.all[i];
            if !m.floor.put(o.key, o.kind, o.at, m.on, false) { continue; }
            let Some(rig) = m.floor.rig(o.key) else { continue };
            let necks = (0..6).map_while(|i| rig.sockets.iter().find(|s| s.name == format!("neck.{i}")).map(|s| (s.bone, Affine3A::from_translation(s.at)))).collect();
            o.it = Some(Stood { pose: rig.still(), frame: Frame::default(), who: vec![], necks, rig });
            let mut r = Reader::new(m.store);
            m.floor.light(o.key, &mut |p| round_it(&mut r, p));
            break;
        }
        if self.all.is_empty() { return; }
        self.turn = (self.turn + 1) % self.all.len();
        let o = &self.all[self.turn];
        let mut r = Reader::new(m.store);
        if o.it.is_some() && o.seen { m.floor.light(o.key, &mut |p| round_it(&mut r, p)); }
    }
}
/// Somebody has been in two places within one picture: for whoever tries all this out, that is written down.
fn tells(cast: &Cast, were: &mut FxHashMap<Id, Vec3>, dt: f32) {
    // (of whoever nobody sees, or who is far off, one hears where they are only now and then)
    let now: FxHashMap<Id, Vec3> = cast.milled.iter().filter(|(id, m)| m.every <= 1 && cast.in_sight(**id)).filter_map(|(id, m)| Some((*id, m.room.transform_point3(cast.bodies.get(id)?.pos(if m.held.neck { J::Neck } else { J::Seat }))))).collect();
    for (id, p) in &now {
        if let Some(w) = were.get(id).filter(|w| p.distance(**w) > 0.12 + 4.0 * dt) { godot_print!("{id:x} jumps {:.2} m, from {w:.2} to {p:.2}, neck {}", p.distance(*w), cast.milled[id].held.neck); }
    }
    *were = now;
}
/// A trunk with nobody on it, as a tailor wants to have it described.
fn as_one_sees(l: &Lump) -> PersonLook {
    let mut p = PersonLook::reference(l.limb.model().build.person(1.0));
    (p.outfit, p.seed, p.droid) = (Default::default(), l.limb.seed as u64, Some(Arc::new(Shell::lump(l))));
    p
}

/// A machine that has somebody in hand, for whoever has to know what comes down there next (`mill_band.rs`): which station that is, which of its jobs, its score, how far into it it is, how fast that goes, and where it stands.
pub(crate) struct AtWork<'a> {
    pub make: &'static str,
    pub st: u32,
    pub turn: u64,
    pub score: &'a Score,
    pub t: f32,
    pub rate: f32,
    pub at: Vec3,
}

// ------------------------------------------------------------------------------------------ for whoever has a hand there (`works_hand.rs`)
impl Works {
    /// Everything that is at work in the houses that are near.
    pub(crate) fn at_work(&self) -> impl Iterator<Item = AtWork<'_>> + '_ {
        self.houses.iter().flat_map(|h| &h.all).filter_map(|o| o.run.as_ref().map(|r| AtWork { make: o.make.id, st: o.st as u32, turn: r.turn, score: &r.score, t: r.t, rate: o.rate, at: o.mid() }))
    }
    /// Every house in sight, and all that is under way in it.
    pub(crate) fn in_sight(&self) -> impl Iterator<Item = (Here<'_>, &Ways)> + '_ {
        self.houses.iter().map(|h| (h.here(), &h.ways))
    }
    pub(crate) fn goods(&self) -> &Goods {
        &self.goods
    }
    /// Somebody has walked into whoever wears that docket there, or has pulled at them: so fast, metres a second.
    pub(crate) fn jostled(&mut self, no: u64, tok: Tok, by: Vec3) {
        let Some(h) = self.houses.iter_mut().find(|h| h.no == no) else { return };
        let mut ways = std::mem::take(&mut h.ways);
        ways.jostled(&h.here(), tok, by);
        h.ways = ways;
    }
}
