//! What is where in the works, and what happens next: a clockwork of ways (`plan.rs`) and of whatever is on them. It knows nobody. It says what has happened
//! ([`Hap`]) and is told what is to be done about it (`works.rs`).
//!
//! Whole numbers only: milliseconds, micrometres, and millimetres a second, which is micrometres a millisecond. So a day in one piece and a day in twentieths
//! of a second end in the same place, to the last digit, and it does not matter whether anybody was there to look.
//!
//! What keeps it from locking, each found by a lock:
//! * nothing begins that cannot end: whoever begins a job first bespeaks room for everything that will come out of it ([`Flow::owe`]);
//! * belts have a gate and not a brake: what is on them slides up to the gate and lies against the next. Only chains of cups and lifts stand as a whole;
//! * a siding is entered only if there is room in it; otherwise one goes on round. The Line is a ring with two places for every frame;
//! * whoever comes in from the side waits for a gap, and the ring does not wait for them.
//!
//! **In a great house** there is more ([`Gears`]), and all of it goes by the beat ([`crate::pulse`]): rings that are never filled, wheels with hooks that turn as a whole, walls on which everybody goes on by a box
//! in the same moment, gates that shut a track while something rises through it; and at a switch somebody has to say by which way ([`Ask`]). How that moves is in `gears.rs`. In a town works there is none of it, and
//! nothing here is any different for it.

use crate::gears::{Ask, Gears, March, Step, Turn};
use crate::pulse::Pulse;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Milliseconds of the works' own time; micrometres; the number of whatever travels; of a station; of a way.
pub type Ms = u64;
pub type Um = u32;
pub type Tok = u32;
pub type St = u8;
pub type Tr = u16;
/// The number of a switch.
pub type Nd = u16;
/// No station; and no way.
pub const NO: St = St::MAX;
pub const NOWAY: Tr = Tr::MAX;

/// Where a way begins and ends: at a station, or at a switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum End { At(St), Node(Nd) }

/// What sort of way it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// frames hang from it
    Rail,
    /// it slides along under whatever lies on it
    Belt,
    /// heads ride on it, each in a cup
    Cups,
    /// one way, down
    Chute,
    /// a cage, a plate, a hoist: up and down through the floors
    Lift,
    /// baskets on a wire, very fast
    Wire,
    /// pegs on a rope: what has been washed hangs from it by the wrist
    Line,
    /// round plates in a slot along the floor: whoever stands on one goes with it
    Plate,
    /// from box to box along a wall: whoever is on it hangs at its beginning until the wall moves, and then all go on together ([`Gang`])
    Drop,
    /// what is blown through it goes twelve metres in a second
    Pipe,
}

/// What may go on a way, where there are carriers of more than one sort: people hang in frames, whatever is being made stands on a table, heads ride in cups.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Car {
    /// whatever comes
    #[default]
    Any,
    Frame,
    Table,
    Both,
    Cup,
}
impl Car {
    /// Does something of that sort go on such a way?
    pub fn takes(self, c: Car) -> bool {
        self == Car::Any || self == c || self == Car::Both && matches!(c, Car::Frame | Car::Table)
    }
}

/// A length of way between two places at which something is decided.
#[derive(Clone, Debug, PartialEq)]
pub struct Stretch {
    pub id: String,
    pub kind: Kind,
    pub from: End,
    pub to: End,
    /// which of the ways out of its station it is, as the scores number them (`Deed::Out`, `Pass`, `Frame`): a bit each, for a station may have two mouths over one belt
    pub outs: u8,
    /// where it leaves its station, and where it comes into the next: the names of two sockets (`Rig::at`); empty at a switch
    pub off: &'static str,
    pub into: &'static str,
    pub um: Um,
    pub mm_s: u32,
    /// how far apart things are on it
    pub pitch: Um,
    pub cap: u8,
    /// if the first stands, all stand
    pub rigid: bool,
    /// others wait for a gap in it
    pub main: bool,
    pub circuit: u8,
    /// the deck it belongs to, and is stopped with
    pub floor: i8,
    /// the stations that it goes past and that put something down on it there, if they do not do so at its beginning: which, by which of their ways out (a bit each), and how far along it that is
    pub mouths: Vec<(St, u8, Um)>,
    /// what may go on it
    pub car: Car,
    /// whoever has to wait for what goes past at its end waits so far before that
    pub line: Um,
    /// it is so short that nobody waits on it: one sets out on it only when the way behind it is free as well
    pub through: bool,
    /// of a way that goes with the walls: so far along it one comes to the edge, and so far on it falls, or rises. Nothing: it goes level
    pub fall: [Um; 2],
}

/// Who runs a machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Runs {
    Nobody,
    /// so many heads are built into it
    Heads(u8),
    /// somebody of the staff stands beside it
    Staff,
}

/// A place at which something is done: a machine, a counter, a row of pegs.
#[derive(Clone, Debug, PartialEq)]
pub struct Stand {
    /// for ever: it is saved by it. The make, and a letter if there are two of it
    pub id: &'static str,
    /// which machine stands there (`station::by_id`); empty: none, only furniture
    pub make: &'static str,
    /// how high the floor is on which it stands, and which bay of it (0: it stands free)
    pub floor: i8,
    pub bay: u8,
    pub circuit: u8,
    pub runs: Runs,
    /// how many it keeps between jobs
    pub keeps: u16,
    /// `Spec::long`
    pub long: f32,
}

/// The plan of one house.
#[derive(Clone, Debug)]
pub struct Graph {
    pub posts: Vec<Stand>,
    pub ways: Vec<Stretch>,
    pub nodes: Vec<String>,
    /// switch x station: the way that leads there
    way: Vec<Vec<Tr>>,
    /// for each switch the way on, for whoever is not called anywhere
    pub(crate) on: Vec<Tr>,
    /// for each switch the ring that comes into it, if one does
    pub(crate) ring: Vec<Tr>,
    /// for each station the ways into it, and those out of it: asked for at every step
    ins: Vec<Vec<Tr>>,
    outs: Vec<Vec<Tr>>,
    /// what there is of it only in a great house
    pub gears: Option<Box<Gears>>,
}
impl Graph {
    pub fn new(posts: Vec<Stand>, ways: Vec<Stretch>, nodes: Vec<String>, on: &[(&str, &str)]) -> Graph {
        let n = nodes.len();
        let mut way = vec![vec![NOWAY; posts.len()]; n];
        for s in 0..posts.len() {
            // (from its door backwards: how far it is from each switch, and by which way one sets out)
            let mut far = vec![u64::MAX; n];
            loop {
                let mut better = false;
                for (i, t) in ways.iter().enumerate() {
                    let End::Node(a) = t.from else { continue };
                    let rest = match t.to { End::At(q) if q as usize == s => 0, End::At(_) => continue, End::Node(b) if far[b as usize] == u64::MAX => continue, End::Node(b) => far[b as usize] };
                    let d = rest + t.um as u64;
                    if d < far[a as usize] { (far[a as usize], way[a as usize][s], better) = (d, i as Tr, true); }
                }
                if !better { break; }
            }
        }
        let find = |id: &str| ways.iter().position(|t| t.id == id).map_or(NOWAY, |i| i as Tr);
        let on = nodes.iter().map(|n| on.iter().find(|o| o.0 == n).map_or(NOWAY, |o| find(o.1))).collect();
        let ring = (0..n).map(|k| ways.iter().position(|t| t.main && t.to == End::Node(k as Nd)).map_or(NOWAY, |i| i as Tr)).collect();
        let of = |ok: &dyn Fn(&Stretch, St) -> bool| (0..posts.len()).map(|s| ways.iter().enumerate().filter(|t| ok(t.1, s as St)).map(|t| t.0 as Tr).collect()).collect();
        let (ins, outs) = (of(&|t, s| t.to == End::At(s)), of(&|t, s| t.from == End::At(s) || t.mouths.iter().any(|m| m.0 == s)));
        Graph { posts, ways, nodes, way, on, ring, ins, outs, gears: None }
    }
    pub fn find(&self, id: &str) -> Option<St> {
        self.posts.iter().position(|p| p.id == id).map(|i| i as St)
    }
    pub fn find_way(&self, id: &str) -> Option<Tr> {
        self.ways.iter().position(|p| p.id == id).map(|i| i as Tr)
    }
    pub fn st(&self, id: &str) -> St {
        self.find(id).unwrap_or_else(|| panic!("no station called {id}"))
    }
    pub fn tr(&self, id: &str) -> Tr {
        self.find_way(id).unwrap_or_else(|| panic!("no way called {id}"))
    }
    pub fn ways_in(&self, s: St) -> impl Iterator<Item = Tr> + '_ {
        self.ins[s as usize].iter().copied()
    }
    pub fn ways_out(&self, s: St) -> impl Iterator<Item = Tr> + '_ {
        self.outs[s as usize].iter().copied()
    }
    /// Which of the ways out of a station it is, a bit each; and how far along it whatever comes out of there is put down.
    pub fn mouth(&self, t: Tr, s: St) -> (u8, Um) {
        let w = &self.ways[t as usize];
        w.mouths.iter().find(|m| m.0 == s).map_or((w.outs, 0), |m| (m.1, m.2.min(w.um)))
    }
    /// The way that leads on from a switch to a station, by the shortest way.
    pub fn leads(&self, node: Nd, to: St) -> Option<Tr> {
        Some(self.way[node as usize][to as usize]).filter(|t| *t != NOWAY)
    }
    /// The way on from a switch, for whoever is not called anywhere.
    pub fn goes_on(&self, node: Nd) -> Option<Tr> {
        Some(self.on[node as usize]).filter(|t| *t != NOWAY)
    }
    /// Can one get to a station from the beginning of a way at all?
    pub fn gets(&self, t: Tr, to: St) -> bool {
        match self.ways[t as usize].to { End::At(s) => s == to, End::Node(n) => self.way[n as usize][to as usize] != NOWAY }
    }
    /// How far it is from the end of a way to the door of a station, in micrometres.
    pub fn far(&self, t: Tr, to: St) -> Option<u64> {
        let mut at = t;
        let mut sum = 0;
        for _ in 0..self.ways.len() {
            match self.ways[at as usize].to {
                End::At(s) => return (s == to).then_some(sum),
                End::Node(n) => { at = self.leads(n, to)?; sum += self.ways[at as usize].um as u64; }
            }
        }
        None
    }
    /// What is wrong with it, in words.
    pub fn check(&self) -> Vec<String> {
        let mut bad = vec![];
        // (whoever is built into a station has its number in one byte of their berth, and there are others in it as well)
        if self.ways.len() > 60_000 || self.posts.len() > 200 || self.nodes.len() > 60_000 { bad.push("too much for one house".into()); }
        for (i, t) in self.ways.iter().enumerate() {
            let fit = t.um / t.pitch.max(1) + 1;
            if t.cap as u32 > fit { bad.push(format!("\"{}\" is to hold {} and has room for {fit}", t.id, t.cap)); }
            if t.mm_s == 0 || t.um == 0 || t.cap == 0 { bad.push(format!("\"{}\" goes nowhere", t.id)); }
            if self.ways[..i].iter().any(|o| o.id == t.id) { bad.push(format!("there are two called \"{}\"", t.id)); }
            if t.main && t.to == t.from { bad.push(format!("\"{}\" bites its own tail", t.id)); }
        }
        for t in &self.ways { for (s, _, um) in &t.mouths { if *um > t.um || *s as usize >= self.posts.len() { bad.push(format!("somebody is to put something down on \"{}\" where it does not go", t.id)); } } }
        for (i, p) in self.posts.iter().enumerate() { if self.posts[..i].iter().any(|o| o.id == p.id) { bad.push(format!("there are two called \"{}\"", p.id)); } }
        for (n, id) in self.nodes.iter().enumerate() {
            let out: Vec<_> = self.ways.iter().filter(|t| t.from == End::Node(n as Nd)).collect();
            if out.is_empty() { bad.push(format!("nothing goes on from switch {id}")); }
            // (without a way on, whoever is not called anywhere stands there and holds up all the others: only where everybody knows where they are going)
            if self.on[n] == NOWAY && out.len() > 1 && self.ring[n] != NOWAY { bad.push(format!("switch {id} is on a ring and has no way on")); }
            if !self.ways.iter().any(|t| t.to == End::Node(n as Nd)) { bad.push(format!("nothing ever gets to switch {id}")); }
        }
        bad
    }
}

/// Where something is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Where {
    On(Tr),
    In(St),
    /// in such a place of a station that keeps some
    Kept(St, u16),
    /// nowhere in particular: it has only just come, or somebody has it in their hands
    Floor,
}
/// Something that travels, and what it is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Token<C> {
    pub id: Tok,
    pub at: Where,
    /// it is expected there
    #[serde(default)]
    pub to: Option<St>,
    pub c: C,
}
/// A job as it stands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    /// who and what is in it, in the order of the score's bodies. 0: somebody has been taken out of it
    pub toks: Vec<Tok>,
    /// what has come off them, or is being put on, by its number in the score
    #[serde(default)]
    pub things: Vec<(u8, Tok)>,
    /// the ways on which it has bespoken places, once for each
    #[serde(default)]
    pub owes: Vec<Tr>,
    /// which places of the station were taken when it began, a bit each, and which one is meant: as its score was told
    #[serde(default)]
    pub many: u32,
    #[serde(default)]
    pub place: u16,
    pub t: Ms,
    pub long: Ms,
    /// when its deeds are due, and how many of them have been done
    pub due: Vec<Ms>,
    #[serde(default)]
    pub done: u8,
    /// here it will stick
    #[serde(default)]
    pub jam: Option<Ms>,
    /// it is over, and nobody has taken them out yet
    #[serde(default)]
    pub over: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Post {
    pub run: Option<Run>,
    /// somebody has stopped it
    pub halt: bool,
    /// something is in its teeth: it stands until it has been freed
    pub stuck: bool,
    /// it has been asked whether it has anything to do; it has been said that it is over
    asked: bool,
    told: bool,
    pub not_before: Ms,
}
/// What is on a way: whoever is furthest along comes first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lane {
    pub q: Vec<(Tok, Um)>,
    /// so many places are bespoken by jobs that have begun
    pub owed: u8,
    pub halt: bool,
    /// whose coming to the door has been told last
    rang: Tok,
    /// in a great house: by which way whoever is first goes on, if somebody has said it; the place for them there is kept, and they are on their way over the switch; and whoever waits there has let somebody by already
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<Tr>,
    #[serde(skip_serializing_if = "is_not")]
    pub goes: bool,
    #[serde(skip_serializing_if = "is_not")]
    pub(crate) gave: bool,
    /// and whoever hangs at its beginning when the wall begins to move goes with it, this once: whoever comes on to it while it moves hangs there until the next stroke
    #[serde(skip_serializing_if = "is_not")]
    pub(crate) rides: bool,
}
impl Lane {
    /// Whoever is first on it is asked for: once, until somebody asks again.
    pub(crate) fn asks_for(&mut self, id: Tok) -> bool {
        std::mem::replace(&mut self.rang, id) != id
    }
    pub(crate) fn is_asked_again(&mut self) {
        self.rang = 0;
    }
    /// They are over the switch: whoever is next begins from the beginning.
    pub(crate) fn is_let_over(&mut self) {
        (self.turn, self.goes, self.gave, self.rides, self.rang) = (None, false, false, false, 0);
    }
}
fn is_not(b: &bool) -> bool {
    !*b
}

/// Something has happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hap {
    /// five seconds have gone by
    Beat,
    /// gone past a switch: whoever hangs there has seen what is at it
    Past(Tok, Nd),
    /// come to the door of a station, first in the queue: from here one looks in
    Door(Tok, St),
    /// it has nothing to do, and there may be something
    Idle(St),
    /// the n-th deed of the job is due
    Deed(St, u8),
    Jammed(St),
    Over(St),
}
pub const BEAT: Ms = 5_000;
/// The circuits: a bit each in [`Flow::power`].
pub mod circuit {
    pub const RAIL: u8 = 0;
    pub const BELTS: u8 = 1;
    /// cannot be switched off: things fall
    pub const CHUTES: u8 = 2;
    pub const LIFTS: u8 = 3;
    pub const UPPER: u8 = 4;
    pub const FOUNDRY: u8 = 5;
    pub const HEADS: u8 = 6;
    /// what keeps those awake who hang in frames, ride in cups and stand in racks
    pub const FEED: u8 = 7;
    pub const NAMES: [&str; 8] = ["the Line", "belts and cups", "chutes", "lifts", "the upper floors", "the foundry", "heads and making", "the feed"];
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flow<C> {
    pub now: Ms,
    /// by rising number
    pub toks: Vec<Token<C>>,
    pub next_id: Tok,
    pub posts: Vec<Post>,
    pub lanes: Vec<Lane>,
    pub power: u8,
    /// floors that have been stopped, by how high they are
    #[serde(default)]
    pub still: Vec<i8>,
    /// so many in the hundred faster than it was planned the Line goes just now
    #[serde(default)]
    pub rush: u16,
    /// the beat of the house
    #[serde(default, skip_serializing_if = "is_usual")]
    pub pulse: Pulse,
    /// how the wheels stand, and the walls, in a great house; and is the brake on that holds all the walls
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wheels: Vec<Turn>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gangs: Vec<March>,
    #[serde(default, skip_serializing_if = "is_not")]
    pub brake: bool,
    #[serde(skip)]
    pub(crate) out: VecDeque<Hap>,
    /// up to which beat everything has been done that is done on a beat
    #[serde(default, skip_serializing_if = "is_nought")]
    pub(crate) beaten: u64,
    #[serde(skip)]
    pub(crate) asks: VecDeque<Ask>,
}
fn is_usual(p: &Pulse) -> bool {
    *p == Pulse::default()
}
fn is_nought(n: &u64) -> bool {
    *n == 0
}

impl<C> Flow<C> {
    pub fn new(g: &Graph) -> Flow<C> {
        Flow { now: 0, toks: vec![], next_id: 1, posts: vec![Post::default(); g.posts.len()], lanes: vec![Lane::default(); g.ways.len()], power: 255, still: vec![], rush: 0, pulse: Pulse::default(), wheels: vec![], gangs: vec![], brake: false, out: VecDeque::new(), beaten: 0, asks: VecDeque::new() }
    }

    // ------------------------------------------------------------- who is where

    // (they stand in the order of their numbers: found by halves)
    pub(crate) fn at(&self, id: Tok) -> Option<usize> {
        self.toks.binary_search_by_key(&id, |t| t.id).ok()
    }
    pub fn get(&self, id: Tok) -> Option<&Token<C>> {
        self.at(id).map(|i| &self.toks[i])
    }
    pub fn tok(&self, id: Tok) -> &Token<C> {
        self.get(id).expect("a token that is there")
    }
    pub fn tok_mut(&mut self, id: Tok) -> &mut Token<C> {
        let i = self.at(id).expect("a token that is there");
        &mut self.toks[i]
    }
    pub fn add(&mut self, at: Where, to: Option<St>, c: C) -> Tok {
        let id = self.next_id;
        self.next_id += 1;
        self.toks.push(Token { id, at, to, c });
        id
    }
    /// It is not here any more.
    pub fn gone(&mut self, id: Tok) -> C {
        self.lift(id);
        let i = self.at(id).expect("a token that is there");
        self.toks.remove(i).c
    }
    /// Off whatever it is on, or out of it: somebody has it in their hands now. Says where it was.
    pub fn lift(&mut self, id: Tok) -> Where {
        let was = self.tok(id).at;
        match was {
            Where::On(t) => {
                let l = &mut self.lanes[t as usize];
                let first = l.q.first().is_some_and(|q| q.0 == id);
                l.q.retain(|q| q.0 != id);
                if l.rang == id { l.rang = 0; }
                if first { self.is_off(t); }
                self.unhooks(id);
            }
            Where::In(s) => if let Some(r) = &mut self.posts[s as usize].run { for t in &mut r.toks { if *t == id { *t = 0; } } r.things.retain(|t| t.1 != id); },
            _ => {}
        }
        self.tok_mut(id).at = Where::Floor;
        was
    }
    /// Whoever was first on such a way has been lifted off it: if they had been let over the switch already, the place that was kept for them behind it is free again.
    fn is_off(&mut self, t: Tr) {
        let l = &mut self.lanes[t as usize];
        let (to, went) = (l.turn.take(), std::mem::take(&mut l.goes));
        (l.gave, l.rides) = (false, false);
        if let (Some(to), true) = (to, went) { self.lanes[to as usize].owed -= 1; }
    }
    /// Whoever is kept at a station, by place.
    pub fn kept(&self, s: St) -> impl Iterator<Item = (u16, &Token<C>)> {
        self.toks.iter().filter_map(move |t| match t.at { Where::Kept(q, n) if q == s => Some((n, t)), _ => None })
    }
    /// The first place there that is free.
    pub fn free_place(&self, s: St) -> u16 {
        let mut v: Vec<u16> = self.kept(s).map(|k| k.0).collect();
        v.sort_unstable();
        v.dedup();
        v.iter().enumerate().find(|(i, n)| *i as u16 != **n).map_or(v.len() as u16, |(i, _)| i as u16)
    }
    /// How far along its way it is, in micrometres.
    pub fn along(&self, id: Tok) -> Option<(Tr, Um)> {
        let Where::On(t) = self.get(id)?.at else { return None };
        self.lanes[t as usize].q.iter().find(|q| q.0 == id).map(|q| (t, q.1))
    }

    // ------------------------------------------------------------- the ways

    pub fn room(&self, g: &Graph, t: Tr) -> bool {
        self.space(g, t) > 0
    }
    /// How many more would go on it, with all that has been bespoken.
    pub fn space(&self, g: &Graph, t: Tr) -> usize {
        let l = &self.lanes[t as usize];
        (g.ways[t as usize].cap as usize).saturating_sub(l.q.len() + l.owed as usize)
    }
    /// Is its beginning clear? Whoever was set down last has got a pitch along it.
    pub fn clear(&self, g: &Graph, t: Tr) -> bool {
        let w = &g.ways[t as usize];
        self.lanes[t as usize].q.last().is_none_or(|q| q.1 >= w.pitch.min(w.um))
    }
    /// How fast it goes: as it has been planned, and the Line faster than that while somebody who has been paid for is on it.
    pub fn mm_s(&self, w: &Stretch) -> u32 {
        if w.kind == Kind::Rail && self.rush > 0 { w.mm_s * (100 + self.rush as u32) / 100 } else { w.mm_s }
    }
    /// How long until it is.
    fn clears(&self, g: &Graph, t: usize) -> Option<Ms> {
        let q = self.lanes[t].q.last()?;
        let w = &g.ways[t];
        let p = w.pitch.min(w.um);
        (q.1 < p && self.moves(g, t)).then(|| ((p - q.1) as u64).div_ceil(self.mm_s(w) as u64))
    }
    fn on(&self, circuit: u8) -> bool {
        circuit == circuit::CHUTES || self.power >> circuit & 1 == 1
    }
    /// Is it going?
    pub fn moves(&self, g: &Graph, t: usize) -> bool {
        let w = &g.ways[t];
        !self.lanes[t].halt && self.on(w.circuit) && (w.kind == Kind::Chute || !self.still.contains(&w.floor))
    }
    /// Could it work, if there were anything to do?
    pub fn runs(&self, g: &Graph, s: usize) -> bool {
        let p = &self.posts[s];
        !p.halt && !p.stuck && self.on(g.posts[s].circuit) && !self.still.contains(&g.posts[s].floor)
    }
    /// Those who stand at its door: which way they came, and who.
    pub fn at_door(&self, g: &Graph, s: St) -> Vec<(Tr, Tok)> {
        g.ways_in(s).filter_map(|t| self.lanes[t as usize].q.first().filter(|q| q.1 == g.ways[t as usize].um).map(|q| (t, q.0))).collect()
    }
    /// Is anybody at the end of it?
    pub fn first(&self, g: &Graph, t: Tr) -> Option<Tok> {
        self.lanes[t as usize].q.first().filter(|q| q.1 == g.ways[t as usize].um).map(|q| q.0)
    }

    /// Set down at the beginning of a way. If somebody lies there already it waits its turn: they leave one after the other, a pitch apart.
    pub fn put(&mut self, id: Tok, t: Tr) {
        self.lift(id);
        self.tok_mut(id).at = Where::On(t);
        self.lanes[t as usize].q.push((id, 0));
    }
    /// The same out of a station, on to a way on which its job has bespoken a place. If it has not, nothing is done, and it says so.
    pub fn emit(&mut self, s: St, id: Tok, t: Tr) -> bool {
        self.emit_at(s, id, t, 0)
    }
    /// And so far along it, where the station stands beside the way and not at its beginning. (Whoever comes by just then from behind waits until there is a gap again.)
    pub fn emit_at(&mut self, s: St, id: Tok, t: Tr, um: Um) -> bool {
        if !self.unowe(s, t) { return false; }
        if um == 0 { self.put(id, t); } else { self.lift(id); self.put_at(id, t, um); }
        true
    }
    /// A place that a job has bespoken is not wanted any more.
    pub fn unowe(&mut self, s: St, t: Tr) -> bool {
        let Some(r) = &mut self.posts[s as usize].run else { return false };
        let Some(i) = r.owes.iter().position(|o| *o == t) else { return false };
        r.owes.remove(i);
        self.lanes[t as usize].owed -= 1;
        true
    }
    /// Somewhere along a way, behind whoever is further: for setting a works up.
    pub fn put_at(&mut self, id: Tok, t: Tr, um: Um) {
        self.tok_mut(id).at = Where::On(t);
        let q = &mut self.lanes[t as usize].q;
        let i = q.iter().position(|o| o.1 < um).unwrap_or(q.len());
        q.insert(i, (id, um));
    }

    // ------------------------------------------------------------- the jobs

    /// A job begins, with these in it, and these things; and on each of these ways a place is bespoken for something that will come out of it.
    pub fn begin(&mut self, s: St, toks: Vec<Tok>, things: Vec<(u8, Tok)>, owes: Vec<Tr>, long: Ms, due: Vec<Ms>, jam: Option<Ms>) {
        for id in toks.iter().chain(things.iter().map(|t| &t.1)).filter(|t| **t != 0) {
            self.lift(*id);
            self.tok_mut(*id).at = Where::In(s);
        }
        for t in &owes { self.lanes[*t as usize].owed += 1; }
        let p = &mut self.posts[s as usize];
        p.run = Some(Run { toks, things, owes, many: 0, place: 0, t: 0, long, due, done: 0, jam, over: false });
        p.told = false;
    }
    /// Something new has come into being in a station: off somebody, or out of a mould.
    pub fn born(&mut self, s: St, thing: Option<u8>, c: C) -> Tok {
        let id = self.add(Where::In(s), None, c);
        let r = self.posts[s as usize].run.as_mut().expect("somebody at work");
        match thing { Some(n) => { r.things.retain(|t| t.0 != n); r.things.push((n, id)); } None => r.toks.push(id) }
        id
    }
    /// It is over, now, whatever was still to come.
    pub fn cut_short(&mut self, s: St) {
        if let Some(r) = &mut self.posts[s as usize].run { r.over = true; r.done = r.due.len() as u8; }
        self.posts[s as usize].told = false;
    }
    /// The station is empty again. What it had bespoken and not used is let off; whoever is still in it is on the floor now, and named.
    pub fn finish(&mut self, s: St) -> Option<Run> {
        let r = self.posts[s as usize].run.take()?;
        for t in &r.owes { self.lanes[*t as usize].owed -= 1; }
        for id in r.toks.iter().chain(r.things.iter().map(|t| &t.1)).filter(|t| **t != 0) { self.tok_mut(*id).at = Where::Floor; }
        Some(r)
    }
    /// Somebody has looked at it again, or something has come: it is asked once more whether it has anything to do.
    pub fn nudge(&mut self, s: St) {
        self.posts[s as usize].asked = false;
    }

    // ------------------------------------------------------------- the clockwork

    fn soonest(&self, g: &Graph) -> Ms {
        let mut dt = (self.now / BEAT + 1) * BEAT - self.now;
        let gears = g.gears.as_deref();
        if let Some(q) = gears { dt = dt.min(self.is_due(g, q)); }
        for (i, l) in self.lanes.iter().enumerate() {
            if l.q.is_empty() || !self.moves(g, i) || gears.is_some_and(|q| q.goes_by_itself(i)) { continue; }
            let t = &g.ways[i];
            let s = l.q[0].1;
            let end = if gears.is_some() { self.as_far_as(t, i) } else { t.um };
            if s < end { dt = dt.min(((end - s) as u64).div_ceil(self.mm_s(t) as u64)); }
            if let Some(n) = self.clears(g, i) { dt = dt.min(n.max(1)); }
        }
        for (i, p) in self.posts.iter().enumerate() {
            let Some(r) = p.run.as_ref().filter(|r| !r.over && self.runs(g, i)) else { continue };
            let n = r.due.get(r.done as usize).copied().unwrap_or(r.long).min(r.long).min(r.jam.unwrap_or(r.long));
            dt = dt.min(n.saturating_sub(r.t));
        }
        dt
    }
    fn advance(&mut self, g: &Graph, dt: Ms) {
        let gears = g.gears.as_deref();
        for i in 0..self.lanes.len() {
            if self.lanes[i].q.is_empty() || !self.moves(g, i) || gears.is_some_and(|q| q.goes_by_itself(i)) { continue; }
            let t = &g.ways[i];
            let end = if gears.is_some() { self.as_far_as(t, i) } else { t.um };
            let by = (dt * self.mm_s(t) as u64).min(u32::MAX as u64 / 2) as u32;
            let q = &mut self.lanes[i].q;
            // (a chain goes no further than its first cup; and whoever waits at the mouth gets into the next one that is free)
            let by = if t.rigid { by.min(end.saturating_sub(q[0].1)) } else { by };
            let mut ahead = end + t.pitch;
            for q in q.iter_mut() {
                q.1 = (q.1 + by).min(ahead.saturating_sub(t.pitch).max(q.1));
                ahead = q.1;
            }
        }
        for i in 0..self.posts.len() {
            if self.runs(g, i) { if let Some(r) = self.posts[i].run.as_mut().filter(|r| !r.over) { r.t += dt; } }
        }
        self.now += dt;
        if let Some(q) = gears { self.hangs_them(g, q, false); }
    }
    /// May whoever is at the end of way `i` go on to way `to` at switch `n`? Whoever comes in from the side needs a gap in the ring.
    fn gap(&self, g: &Graph, i: usize, n: Nd, to: Tr) -> bool {
        let ring = g.ring[n as usize];
        if ring == NOWAY || ring as usize == i || !g.ways[to as usize].main || !self.moves(g, ring as usize) { return true; }
        let w = &g.ways[ring as usize];
        self.lanes[ring as usize].q.first().is_none_or(|q| q.1 + w.pitch.min(w.um) <= w.um)
    }
    /// The next thing that happens before `until`; none, and it is that time. (In a great house nobody goes on at a switch as long as nobody says by which way: there it is [`crate::works::Works::next`].)
    pub fn next(&mut self, g: &Graph, until: Ms) -> Option<Hap> {
        loop { if let Step::Hap(h) = self.step(g, until)? { return Some(h); } }
    }
    /// The same; or something is asked, and is to be answered before anything else is done.
    pub fn step(&mut self, g: &Graph, until: Ms) -> Option<Step> {
        let gears = g.gears.as_deref();
        loop {
            if let Some(a) = self.asks.pop_front() { return Some(Step::Ask(a)); }
            if let Some(h) = self.out.pop_front() { return Some(Step::Hap(h)); }
            if let Some(q) = gears { if self.on_the_beat(g, q) { continue; } }
            // ---- whatever can go on at a switch goes on; the way with the lower number first
            let mut went = false;
            for i in 0..self.lanes.len() {
                if self.lanes[i].q.is_empty() { continue; }
                if let Some(q) = gears { went |= self.passes(g, q, i); continue; }
                let t = &g.ways[i];
                let End::Node(n) = t.to else { continue };
                let Some(id) = self.lanes[i].q.first().filter(|q| q.1 == t.um).map(|q| q.0) else { continue };
                if !self.moves(g, i) { continue; }
                let want = self.tok(id).to.map_or(NOWAY, |s| g.way[n as usize][s as usize]);
                let on = g.on[n as usize];
                let to = if want != NOWAY && (self.room(g, want) || on == NOWAY) { want } else { on };
                if to == NOWAY || to as usize == i || !self.room(g, to) || !self.clear(g, to) || !self.gap(g, i, n, to) { continue; }
                self.lanes[i].q.remove(0);
                self.lanes[i].rang = 0;
                self.put(id, to);
                self.out.push_back(Hap::Past(id, n));
                went = true;
            }
            if went || !self.asks.is_empty() { continue; }
            // ---- whoever is done with is let out as soon as the ways out are clear
            for s in 0..self.posts.len() {
                let p = &self.posts[s];
                if p.told || p.stuck || !p.run.as_ref().is_some_and(|r| r.over) { continue; }
                // (where it depends on how far somebody has got on a way that is not theirs it is looked at moments that are always the same)
                if gears.is_some() && self.now % crate::gears::LOOK != 0 { continue; }
                if g.ways_out(s as St).all(|t| self.lanes[t as usize].owed == 0 || g.mouth(t, s as St).1 > 0 || self.is_open(g, t)) { self.posts[s].told = true; self.out.push_back(Hap::Over(s as St)); }
            }
            if !self.out.is_empty() { continue; }
            // ---- a station with nothing in it, and perhaps somebody at its door
            for s in 0..self.posts.len() {
                // (in a great house on the beat, and the boxes of a row from the last to the first: one after the other, for each has to be rid of whoever was in it before the next one comes)
                let s = gears.map_or(s, |q| q.order[s] as usize);
                let p = &self.posts[s];
                if p.run.is_none() && !p.asked && self.now >= p.not_before && self.runs(g, s) && gears.is_none_or(|q| self.may_begin(q, s)) { self.posts[s].asked = true; self.out.push_back(Hap::Idle(s as St)); }
            }
            if !self.out.is_empty() { continue; }
            // ---- nothing more just now: on to whatever comes first
            let dt = self.soonest(g);
            if self.now + dt > until {
                let left = until - self.now;
                self.advance(g, left);
                if let Some(q) = gears { self.hangs_them(g, q, true); }
                return None;
            }
            self.advance(g, dt);
            // ---- and what is due now, always in the same order
            for s in 0..self.posts.len() {
                if !self.runs(g, s) { continue; }
                let Some(r) = self.posts[s].run.as_mut().filter(|r| !r.over) else { continue };
                while r.due.get(r.done as usize).is_some_and(|d| *d <= r.t) { self.out.push_back(Hap::Deed(s as St, r.done)); r.done += 1; }
                if r.jam.is_some_and(|j| j <= r.t) { r.jam = None; self.posts[s].stuck = true; self.out.push_back(Hap::Jammed(s as St)); continue; }
                if r.t >= r.long { r.over = true; self.posts[s].told = false; }
            }
            for i in 0..self.lanes.len() {
                let Some((id, um)) = self.lanes[i].q.first().copied() else { continue };
                let End::At(s) = g.ways[i].to else { continue };
                if um != g.ways[i].um { continue; }
                if self.lanes[i].rang != id { self.lanes[i].rang = id; self.out.push_back(Hap::Door(id, s)); self.posts[s as usize].asked = false; }
            }
            if self.now % BEAT == 0 {
                for p in &mut self.posts { p.asked = false; }
                self.out.push_back(Hap::Beat);
            }
        }
    }

    // ------------------------------------------------------------- is it right?

    /// Nobody is in two places, or in none; nobody has gone through anybody.
    pub fn sound(&self, g: &Graph) -> Result<(), String> {
        let mut seen: Vec<(Tok, Where)> = vec![];
        if !self.toks.windows(2).all(|w| w[0].id < w[1].id) { return Err("they do not stand in the order of their numbers".into()); }
        for (i, l) in self.lanes.iter().enumerate() {
            let w = &g.ways[i];
            if l.q.len() > w.cap as usize { return Err(format!("\"{}\" holds {} of {}", w.id, l.q.len(), w.cap)); }
            if l.q.windows(2).any(|q| q[0].1 < q[1].1) { return Err(format!("\"{}\": one has gone through another", w.id)); }
            if l.q.iter().any(|q| q.1 > w.um) { return Err(format!("\"{}\": somebody has gone over the end of it", w.id)); }
            seen.extend(l.q.iter().map(|q| (q.0, Where::On(i as Tr))));
            let owed = self.posts.iter().filter_map(|p| p.run.as_ref()).flat_map(|r| &r.owes).filter(|t| **t == i as Tr).count() + self.lanes.iter().filter(|l| l.goes && l.turn == Some(i as Tr)).count();
            if owed != l.owed as usize { return Err(format!("\"{}\": {} places are bespoken, and {owed} are wanted", w.id, l.owed)); }
        }
        for (s, p) in self.posts.iter().enumerate() { seen.extend(p.run.iter().flat_map(|r| r.toks.iter().chain(r.things.iter().map(|t| &t.1))).filter(|t| **t != 0).map(|t| (*t, Where::In(s as St)))); }
        seen.sort_unstable_by_key(|s| s.0);
        if let Some(w) = seen.windows(2).find(|w| w[0].0 == w[1].0) { return Err(format!("{} is in two places: {:?} and {:?}", w[0].0, w[0].1, w[1].1)); }
        for t in &self.toks {
            let there = seen.binary_search_by_key(&t.id, |s| s.0).ok().map(|i| seen[i].1);
            match t.at {
                Where::On(_) | Where::In(_) if there != Some(t.at) => return Err(format!("{} is written down at {:?} and is at {there:?}", t.id, t.at)),
                Where::Kept(..) | Where::Floor if there.is_some() => return Err(format!("{} is written down at {:?} and is at {there:?}", t.id, t.at)),
                _ => {}
            }
        }
        if let Some(s) = seen.iter().find(|s| self.at(s.0).is_none()) { return Err(format!("{} is at {:?} and is nobody", s.0, s.1)); }
        let mut kept: Vec<(St, u16)> = self.toks.iter().filter_map(|t| match t.at { Where::Kept(s, n) => Some((s, n)), _ => None }).collect();
        kept.sort_unstable();
        if let Some(w) = kept.windows(2).find(|w| w[0] == w[1]) { return Err(format!("two are in place {} of {}", w[0].1, g.posts[w[0].0 as usize].id)); }
        Ok(())
    }
    /// Ways are laid anew now and then, and some of them are shorter for it than they were when this was written down. Whoever was further along one than it goes now stands at the end of it, and the others behind
    /// them, as far apart as things are on it. Says for whom there is no room left there: they are on the floor, and somebody has to say where they go. (Where nobody is over the end nothing is touched.)
    pub fn shortened(&mut self, g: &Graph) -> Vec<Tok> {
        let mut lost = vec![];
        for (l, w) in self.lanes.iter_mut().zip(&g.ways) {
            if l.q.first().is_none_or(|q| q.1 <= w.um) && l.q.len() <= w.cap as usize { continue; }
            let (mut end, mut n) = (Some(w.um), 0);
            l.q.retain_mut(|q| {
                let Some(e) = end.filter(|_| n < w.cap) else { lost.push(q.0); return false };
                q.1 = q.1.min(e);
                (end, n) = (q.1.checked_sub(w.pitch), n + 1);
                true
            });
        }
        for id in &lost { self.tok_mut(*id).at = Where::Floor; }
        lost
    }
    /// It was saved when the plan had other numbers, or other ways: `old` is what stations and ways were called then. Whoever was on a way that is not there
    /// any more, or in a station that is not, is put on the floor, and named: somebody has to say where they go.
    pub fn renumber(&mut self, old: &[Vec<String>; 2], g: &Graph) -> Vec<Tok> {
        let st: Vec<Option<St>> = old[0].iter().map(|n| g.find(n)).collect();
        let tr: Vec<Option<Tr>> = old[1].iter().map(|n| g.find_way(n)).collect();
        let (posts, lanes) = (std::mem::take(&mut self.posts), std::mem::take(&mut self.lanes));
        self.posts = vec![Post::default(); g.posts.len()];
        self.lanes = vec![Lane::default(); g.ways.len()];
        let mut lost = vec![];
        for (i, p) in posts.into_iter().enumerate() {
            match st.get(i).copied().flatten() { Some(s) => self.posts[s as usize] = p, None => lost.extend(p.run.into_iter().flat_map(|r| r.toks.into_iter().chain(r.things.into_iter().map(|t| t.1))).filter(|t| *t != 0)) }
        }
        for (i, mut l) in lanes.into_iter().enumerate() {
            l.owed = 0;
            match tr.get(i).copied().flatten() {
                Some(t) => {
                    let w = &g.ways[t as usize];
                    (l.turn, l.goes, l.rides) = (None, false, false);
                    for q in &mut l.q { q.1 = q.1.min(w.um); }
                    while l.q.len() > w.cap as usize { lost.extend(l.q.pop().map(|q| q.0)); }
                    self.lanes[t as usize] = l;
                }
                None => lost.extend(l.q.into_iter().map(|q| q.0)),
            }
        }
        for t in &mut self.toks {
            t.to = t.to.and_then(|s| st.get(s as usize).copied().flatten());
            t.at = match t.at {
                Where::On(k) => tr.get(k as usize).copied().flatten().map_or(Where::Floor, Where::On),
                Where::In(s) => st.get(s as usize).copied().flatten().map_or(Where::Floor, Where::In),
                Where::Kept(s, n) => match st.get(s as usize).copied().flatten() { Some(s) => Where::Kept(s, n), None => { lost.push(t.id); Where::Floor } },
                Where::Floor => Where::Floor,
            };
        }
        for p in &mut self.posts {
            let Some(r) = &mut p.run else { continue };
            r.owes = r.owes.iter().filter_map(|o| tr.get(*o as usize).copied().flatten()).collect();
            for t in &r.owes { self.lanes[*t as usize].owed += 1; }
        }
        for id in &lost { self.tok_mut(*id).at = Where::Floor; }
        lost.sort_unstable();
        lost.dedup();
        lost
    }
}
