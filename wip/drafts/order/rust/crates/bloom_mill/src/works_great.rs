//! What becomes of whom in a great works: who goes by which way at every switch, what each station may begin, who is called off the wheels, and what is begun on the house's own account. It is the same clockwork and the
//! same dockets as in a town works (`works.rs`), and whoever keeps the books asks the same functions; those look here when the plan is that of a great house ([`Graph::gears`]).
//!
//! The rules, each a sentence:
//! 1. A row moves as one, and so does a road (`gears.rs`). When it is late all its machines are quick, and at the next stroke it is in step again.
//! 2. The limit of a ring holds for whoever is new. Nobody ever stands at a switch of a ring: whoever finds their way off full goes round once more.
//! 3. Two rings that feed one another hold fewer than one of them has places.
//! 4. Every ring has a way out that is always open: the ring of -7 the rise; the great wheel the piers, and the small one; that one the drop and the skip; the floor, after three times round, the door of the fire; the river the
//!    slot, at the third time round.
//! 5. Empty frames are called, not sent; and so are empty tables: over each usher hangs a spare one. At the door of the cloakroom whoever comes over the deck goes first.
//! 6. Nobody waits in a through way. A table goes to the place before its road only when that is free, and from that moment it is hers; one to a road is on the Edge at a time, three in all, four with somebody who is waited for.
//! 7. Auntie says M only while fewer than six with an M hang there.
//! 8. Whoever comes back leaves the ring on 0 only when the place before some road is free.
//! 9. The scales count everybody who hangs: from a hundred and thirty on half as many come, at a hundred and forty-two the lid is shut.
//! 10. The wheels keep a stock. Below what the Pointsman's dial says he calls only whoever has hung for an hour, above it the oldest; whoever has hung for an hour and a quarter goes first, whatever their letter.
//! 11. What has been ordered goes first at every gate, and its road is quicker.
//! 12. Nobody gets a new destination while they hang in a fall. It holds from the next gate or box on. Whoever has been come for gets down there, whole or not, and the frame goes on without them; a head is lifted out of its cup as
//!     it rides past the counter.
//! 13. A way says for whom it is: a table never gets to the cloakroom, and a frame never down the shaft.
//! 14. Before anything rises through a track a gate shuts it (`gears.rs`).
//! 15. The crop has twenty-four places a mouth, and from eighteen on the lane tips nothing. The lorry always takes.
//! 16. Nothing is stored. Whoever hangs goes round, and whatever has come off travels.

use crate::body::Part;
use crate::flow::{Car, End, Graph, Hap, Kind, Ms, Nd, St, Tok, Token, Tr, Um, Where, BEAT};
use crate::gears::{Ask, Gears, Step, AFTER, HOME, ROAD_HOME};
use crate::plan_great::{BEHIND, DOORS, FRAMES, ROWS, SHELVES, STANDS, TABLED, TABLES};
use crate::plan_great_roads::{self as roads, Made, Within, MADE, ROADS};
use crate::score::Deed;
use crate::station::{self, cradle::{self, with}};
use crate::works::{once, Did, Docket, Errand, Left, Letter, Low, Offer, Slip, What, Works, ASIDE, ROW, TRAY};
use serde::{Deserialize, Serialize};

/// What a station does with whoever has no business there and stands in the way of others: it lets them by. No machine has an option of that name, for no machine has anything to do with it.
pub const BY: &str = "by";
/// So long that takes, in beats.
pub const BYS: Ms = 8;
/// One job in so many sticks: in the walls hardly ever, for there everybody would have to wait for it.
pub const STICKS: [f32; 2] = [1.0 / 1500.0, 1.0 / 300.0];
/// So many trunks that are nobody's are on their way to those who take the backs off them.
const TRUNKS: usize = 8;
/// With so many hung up half as many come, and with so many nobody does.
pub const MANY: usize = 130;
pub const SHUT: usize = 142;
/// The limit for whoever wants up to the wheels: they have eighty-four hooks between them.
const ON_THE_WHEELS: usize = 78;
/// So many with an M hang there before Auntie says it to somebody else; and so many before those wait at the scales who want something made.
pub const MS: usize = 6;
pub const MS_WAITING: usize = 8;
const HOUR: Ms = 3_600_000;

/// What a great house keeps in its head besides.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Board {
    /// the Pointsman's dial: so many hang on the wheels before anybody is called who has not hung there for an hour. At nought they run empty, and at the top nobody goes down any more
    pub dial: u8,
    /// so many times something is made of somebody, if nobody buys it: then they go into the fire
    pub anew: u8,
    /// when each thing is due again on the house's own account; and of which there have been the fewest among those of whom Auntie has said it
    due: Vec<(String, Ms)>,
    asked: Vec<(String, u32)>,
    /// when she may say M again
    letter: Ms,
    /// when each road was given something last
    given: [Ms; 7],
    /// with which beat the old lady was tapped last
    pub tapped: u64,
    /// grams of oil that have run together in the tank, of coils and of cells
    pub oil: u32,
    pub coils: u32,
    pub cells: u32,
    /// so many grams of cloth have come out of the Store to be sewn on to something
    pub cloth: u64,
    /// the gates that the Pointsman has still to throw a lever for, in the order in which he has called: 0 to 3 the piers, 4 and 5 between the wheels, 6 the skip, 7 the drop
    levers: Vec<u8>,
}
impl Default for Board {
    fn default() -> Board {
        Board { dial: 68, anew: 3, due: vec![], asked: vec![], letter: 0, given: [0; 7], tapped: 0, oil: 0, coils: 0, cells: 0, cloth: 0, levers: vec![] }
    }
}

/// What there is to look at while a station's offers are written.
struct Desk<'a, C> {
    w: &'a Works<C>,
    g: &'a Graph,
    s: St,
    make: &'static str,
    /// whoever is first at the end of each way that comes in: the number of that way in, the way, and who
    door: Vec<(u8, Tr, Tok)>,
    v: Vec<Offer>,
}
/// The number of a way into a station.
fn into(g: &Graph, t: Tr) -> u8 {
    match g.ways[t as usize].into { "in.1" => 1, "in.2" => 2, "in.3" => 3, _ => 0 }
}
/// What sort of carrier something is on, or is.
fn car(d: &Docket) -> Car {
    match d.what { What::Frame => Car::Frame, What::Body | What::Trunk if d.framed => Car::Frame, What::Table | What::Work => Car::Table, What::Head => Car::Cup, _ => Car::Any }
}
impl<C: Slip + Default> Desk<'_, C> {
    fn d(&self, t: Tok) -> &Docket {
        self.w.flow.tok(t).c.slip()
    }
    /// Whoever is first at the end of the way in with that number, if it is of that sort.
    fn at(&self, n: u8, ok: impl Fn(&Docket) -> bool) -> Option<Tok> {
        self.door.iter().find(|x| x.0 == n && ok(self.d(x.2))).map(|x| x.2)
    }
    /// All who are on the way in with that number, the first of them first; none, if nobody has come to its end.
    fn queue(&self, n: u8, ok: impl Fn(&Docket) -> bool) -> Vec<Tok> {
        self.door.iter().filter(|x| x.0 == n).flat_map(|x| self.w.flow.lanes[x.1 as usize].q.iter().map(|q| q.0)).filter(|t| ok(self.d(*t))).collect()
    }
    /// The way out with that number, for that sort of carrier.
    fn out(&self, n: u8, c: Car) -> Option<Tr> {
        self.w.ways_with(self.g, self.s, n, c).next()
    }
    /// An option, if the machine has it and takes whoever or whatever that is, with these in it, and room for all that will come out of it.
    fn add(&mut self, option: &'static str, weight: f32, toks: &[Tok], owes: &[(Option<Tr>, usize)]) -> Option<&mut Offer> {
        if weight <= 0.0 { return None; }
        if option != BY {
            let c = station::by_id(self.make)?.options.iter().find(|c| c.id == option)?;
            // (whatever stands on a road takes what stands on the table; and only what is asked of nobody else is asked of it there)
            if toks.iter().map(|t| self.d(*t).what).any(|w| w != What::Work && w.takes() != 0 && c.takes & w.takes() == 0) { return None; }
        }
        let mut v = vec![];
        for (t, n) in owes.iter().filter(|o| o.1 > 0) { let t = (*t)?; if self.w.flow.space(self.g, t) < v.iter().filter(|x| **x == t).count() + n { return None; } v.extend(std::iter::repeat_n(t, *n)); }
        self.v.push(Offer { option, toks: toks.to_vec(), owes: v, weight, ..Offer::default() });
        self.v.last_mut()
    }
    /// Whoever has no business here is let by.
    fn lets_by(&mut self, t: Tok, out: Option<Tr>) {
        self.add(BY, 1.0, &[t], &[(out, 1)]);
    }
}
fn b(x: bool) -> f32 {
    x as u8 as f32
}

impl<C: Slip + Default> Works<C> {
    fn boards(&mut self) -> &mut Board {
        self.board.get_or_insert_with(Default::default)
    }
    /// The next thing that happens there; and everything that is asked on the way is answered.
    pub(crate) fn next_in_a_great_one(&mut self, g: &Graph, until: Ms) -> Option<Hap> {
        let q = g.gears.as_deref()?;
        loop {
            match self.flow.step(g, until)? {
                Step::Ask(Ask::Switch(id, n)) => if let Some(t) = self.whither(g, q, id, n) { self.flow.turns(g, id, t); },
                Step::Ask(Ask::Rim(id, n)) => if let Some(t) = self.gets_off_there(g, q, id, n) { self.flow.gets_off(g, id, t); },
                Step::Ask(Ask::Beat(k)) => self.on_the_eighth_beat(g, q, k),
                Step::Ask(Ask::Stroke(_)) => {}
                Step::Hap(h) => { if let Hap::Past(t, n) = h { self.has_gone_by(g, t, n); } return Some(h); }
            }
        }
    }

    // ------------------------------------------------------------- who is where

    pub(crate) fn way_named(&self, g: &Graph, id: &str) -> usize {
        g.tr(id) as usize
    }
    /// So many are on such a way, or have a place on it.
    fn on(&self, g: &Graph, id: &str) -> usize {
        let l = &self.flow.lanes[self.way_named(g, id)];
        l.q.len() + l.owed as usize
    }
    fn runs(&self, g: &Graph, id: &str) -> bool {
        g.find(id).is_some_and(|s| self.flow.runs(g, s as usize))
    }
    fn room(&self, g: &Graph, id: &str) -> bool {
        self.flow.room(g, self.way_named(g, id) as Tr)
    }
    /// So many are bound for a station, wherever they are; and one more if somebody is in it.
    fn bound(&self, s: St, ok: impl Fn(&Docket) -> bool) -> usize {
        self.flow.toks.iter().filter(|t| t.to == Some(s) && matches!(t.at, Where::On(_)) && ok(t.c.slip())).count() + self.flow.posts[s as usize].run.is_some() as usize
    }
    /// So many people and trunks hang there.
    pub fn hung(&self) -> usize {
        self.flow.toks.iter().filter(|t| t.c.slip().framed).count()
    }
    /// The ways out of a station with that number, for that sort of carrier.
    pub(crate) fn ways_with<'a>(&self, g: &'a Graph, s: St, n: u8, c: Car) -> impl Iterator<Item = Tr> + 'a {
        g.ways_out(s).filter(move |t| { let w = &g.ways[*t as usize]; g.mouth(*t, s).0 >> n & 1 == 1 && if c == Car::Any { w.car == Car::Any } else { w.car.takes(c) } })
    }
    /// The gang of a road, by its number.
    pub(crate) fn gang(q: &Gears, r: u8) -> usize {
        q.gang(ROADS[(r - 1) as usize].id).unwrap_or(0)
    }
    /// Is somebody of that road on the Edge, or on their way from there to its first box? (Whoever goes round on 0 and is wanted for more is on their way there as well: nobody else is given that road in the meantime.)
    fn is_on_the_edge(&self, g: &Graph, r: u8) -> bool {
        self.is_bound_for(g, r, 0)
    }
    /// The same, and `but` that one does not count.
    pub(crate) fn is_bound_for(&self, g: &Graph, r: u8, but: Tok) -> bool {
        self.flow.toks.iter().any(|t| {
            let d = t.c.slip();
            if t.id == but || d.letter != Letter::M || Made::by_id(&d.how).is_none_or(|m| m.road != r) { return false; }
            match d.what {
                What::Work => self.is_before_its_road(g, t),
                What::Body => match t.at { Where::On(w) => matches!(g.ways[w as usize].id.as_str(), "cross" | "edge.1" | "edge.2"), Where::In(s) | Where::Kept(s, _) => g.posts[s as usize].make == "usher", Where::Floor => false },
                _ => false,
            }
        })
    }
    /// Has that table not gone in at the first box of its road yet?
    fn is_before_its_road(&self, g: &Graph, t: &Token<C>) -> bool {
        let walls = |w: Tr| g.gears.as_deref().is_some_and(|q| q.goes_with(w).is_some());
        t.c.slip().at == 0 && !matches!(t.at, Where::On(w) if walls(w)) && !matches!(t.at, Where::In(s) if roads::stop_of(g.posts[s as usize].id).is_some())
    }
    /// Does the place before the first box of that road belong to somebody?
    pub(crate) fn has_a_seat(&self, g: &Graph, r: u8) -> bool {
        self.flow.toks.iter().any(|t| { let d = t.c.slip(); d.what == What::Work && d.begun && self.is_before_its_road(g, t) && Made::by_id(&d.how).is_some_and(|m| m.road == r) })
    }

    // ------------------------------------------------------------- what one of them needs next

    /// The make of the station on the first storey down that somebody still has to go to; none: they are through with that.
    fn is_still_to(&self, d: &Docket) -> Option<&'static str> {
        if d.errand == Errand::Owner { return None; }
        if d.some && !d.clipped("strip") { return Some("strip"); }
        if d.letter == Letter::None || d.some && !d.clipped("sorter") { return Some("sorter"); }
        // (more than every second of those who are taken apart is asked something first)
        if d.some && matches!(d.letter, Letter::A | Letter::B | Letter::H) && !d.clipped("interview") && self.dice(d.lot as u64, 0x21) < 0.55 { return Some("interview"); }
        None
    }
    /// The station of such a make that has the least to do of all that work, if any has room for one more.
    fn picks(&self, g: &Graph, list: &[&str], most: usize) -> Option<St> {
        list.iter().filter_map(|s| g.find(s)).filter(|s| self.flow.runs(g, *s as usize)).map(|s| (self.bound(s, |_| true), s)).filter(|x| x.0 < most).min().map(|x| x.1)
    }
    /// The next place on the proving floor for what stands on a table: the make, and what is asked of it.
    pub fn is_proved_at(&self, d: &Docket) -> Option<(&'static str, &'static str)> {
        match d.errand { Errand::Home => return Some(("crossing", "home")), Errand::Again => return None, _ => {} }
        let m = Made::by_id(&d.how)?;
        let k = (d.at as usize).checked_sub(m.stops.len())?;
        // (whoever has only given a hand for it, and has had to be asked to the end, gets off where the others are told back: that is all that was needed of her)
        if d.some && !m.awake() && d.more.is_empty() { return Some(("crossing", BY)); }
        let mut v = m.floor.to_vec();
        // (what has nobody in it is signed only if somebody has ordered it; and then it goes behind its door, as whatever is awake does, and whatever has nothing to prove)
        if d.order != 0 && !m.awake() { v.push(("graver", "once")); }
        if d.order != 0 || m.awake() || m.floor.is_empty() { v.push(("pickup", "show")); }
        v.get(k).copied()
    }

    // ------------------------------------------------------------- the switches

    /// By which way somebody or something goes on that has come to a switch; none: they wait there a little, and it is asked again.
    fn whither(&mut self, g: &Graph, q: &Gears, id: Tok, n: Nd) -> Option<Tr> {
        let d = self.flow.tok(id).c.slip().clone();
        let at = g.nodes[n as usize].as_str();
        match car(&d) {
            Car::Frame if d.what == What::Frame => self.an_empty_frame_goes(g, q, id, at, n),
            Car::Frame => self.they_go(g, q, id, &d, at, n),
            Car::Table if d.what == What::Table => self.an_empty_table_goes(g, q, id, at, n),
            Car::Table => self.a_table_goes(g, q, id, &d, at, n),
            Car::Cup if at.starts_with("cup@") => self.a_head_goes(g, q, id, &d, at, n),
            _ => self.a_thing_goes(g, id, &d, at),
        }
    }
    /// An empty frame goes where it is called to, and the cloakroom by the street always takes it.
    fn an_empty_frame_goes(&mut self, g: &Graph, q: &Gears, id: Tok, at: &str, n: Nd) -> Option<Tr> {
        let hang = g.st("hang.c");
        let there = self.flow.kept(hang).count() + self.flow.toks.iter().filter(|t| t.to == Some(hang) && t.id != id && t.c.slip().what == What::Frame).count();
        let way = match at {
            "U7" => {
                let called = (there < 6 || there < 14 && !self.room(g, "up.w0")) && q.ring("ring7").is_some_and(|r| !self.flow.is_full(q, r));
                if called { self.flow.tok_mut(id).to = Some(hang); "up.w7" } else { "up.w0" }
            }
            "F.out" => "floor.home",
            "@furnace.a" => "fire.by",
            "Q.over" => "to.over",
            "@hang.c" if there < 16 => { self.flow.tok_mut(id).to = Some(hang); "in.hang.c" }
            // (as far as that nobody should have come with an empty one; but from there it gets home as well)
            "T7" => "in.rebuild.a",
            // (over the deck straight on: at its end is the cloakroom)
            _ => return g.goes_on(n).or_else(|| g.leads(n, g.st("hang.a"))),
        };
        g.find_way(way)
    }
    /// Somebody in a frame, or a trunk in one.
    fn they_go(&mut self, g: &Graph, q: &Gears, id: Tok, d: &Docket, at: &str, n: Nd) -> Option<Tr> {
        let on = g.goes_on(n);
        let way = |w: &str| g.find_way(w);
        let back = is_had_back(d);
        let through = !back && d.errand != Errand::Rebuild && self.is_still_to(d).is_none();
        match at {
            "W.low" => way(if goes_down(d) || q.wheel("great").is_some_and(|k| self.flow.on_wheel(k) + self.on(g, "rise.great") >= 38) { "rise.small" } else { "rise.great" }),
            "@furnace.a" => way("in.furnace.a"),
            // (whoever has been left hanging in the teeth goes round once more)
            "U7" => way("up.w7"),
            // (the ring of the floor has a way out that is always open: the door of the fire)
            "F.out" if d.rounds >= 3 && !back => way("floor.home"),
            "F.express" if back => way("express.in"),
            // (once round under the square, in their own coat; and whoever is wanted whole has their bath there, and gets off at the express)
            "R7.square" if back || d.letter == Letter::W || d.some && d.order == 0 && d.once & once::SQUARE == 0 => way("square.1"),
            "@gills" if through && d.letter == Letter::W && !d.clipped("gills") && self.runs(g, "gills") => way("in.gills"),
            "SQ.express" if back || d.letter == Letter::W && d.clipped("gills") => way("to.express"),
            "R7.cross" if through && d.letter == Letter::M && self.may_cross(g, q, d) => way("cross"),
            // (a trunk for somebody who is to be put together again goes the same way, and past the tables)
            "R7.cross" if d.errand == Errand::Rebuild && self.on(g, "cross") < 2 => way("cross"),
            "R7.rise" if through && !matches!(d.letter, Letter::M | Letter::W) => {
                let on_them = self.flow.on_wheel(0) + self.flow.on_wheel(1) + ["rise", "rise.great", "rise.small"].iter().map(|w| self.on(g, w)).sum::<usize>();
                if on_them < ON_THE_WHEELS { way("rise") } else { on }
            }
            "T7" => way("in.rebuild.a"),
            // (nobody in a frame has any business among the tables: over the deck, and to the cloakroom)
            "Q.over" => way("to.over"),
            _ => {
                let Some(here) = at.strip_prefix('@').and_then(|s| g.find(s)) else { return on };
                let post = &g.posts[here as usize];
                let to = self.flow.tok(id).to;
                if post.floor != -7 {
                    // ---- on the floor: to the press for which they have been called; and whoever has been past it, to any
                    let most = if post.make == "book" { 1 } else { 2 };
                    let fits = post.make == "tower" || !d.big() && !(post.make == "book" && !d.some);
                    if back || !(to.is_none() || to == Some(here) || d.rounds > 1) || !fits || d.clipped(post.make) || !self.flow.runs(g, here as usize) || self.on(g, &format!("in.{}", post.id)) >= most { return on; }
                    self.flow.tok_mut(id).to = Some(here);
                    return way(&format!("in.{}", post.id));
                }
                if self.is_still_to(d) != Some(post.make) || back { return on; }
                // ---- of several of a make to the one that has the least to do; and whoever is bound for one that has been stopped is bound for it no longer
                let to = match to.filter(|s| g.posts[*s as usize].make == post.make && self.flow.runs(g, *s as usize)) {
                    Some(s) => Some(s),
                    None => { let v: Vec<&str> = g.posts.iter().filter(|p| p.make == post.make && p.floor == -7).map(|p| p.id).collect(); self.picks(g, &v, 2) }
                };
                self.flow.tok_mut(id).to = to;
                if to == Some(here) { way(&format!("in.{}", post.id)) } else { on }
            }
        }
    }
    /// May whoever has an M go out over the fires now? One to a road at a time, three in all; and somebody who is waited for goes before anybody else for the same road.
    fn may_cross(&self, g: &Graph, q: &Gears, d: &Docket) -> bool {
        let Some(m) = Made::by_id(&d.how) else { return false };
        if self.is_on_the_edge(g, m.road) || self.flow.gangs.get(Self::gang(q, m.road)).is_some_and(|a| a.halt) || !self.runs(g, "usher.a") || !self.runs(g, "usher.b") || self.on(g, "cross") >= 2 { return false; }
        // (those who go round on 0 for a place before their road are not in anybody's way there)
        let rounds = |r: u8| self.flow.toks.iter().any(|t| { let o = t.c.slip(); o.what == What::Work && !o.begun && o.at == 0 && o.order != 0 && matches!(t.at, Where::On(_)) && Made::by_id(&o.how).is_some_and(|x| x.road == r) });
        if (1..=ROADS.len() as u8).filter(|r| self.is_on_the_edge(g, *r) && !rounds(*r)).count() >= if d.order != 0 { 4 } else { 3 } { return false; }
        d.order != 0 || !self.flow.toks.iter().any(|t| { let o = t.c.slip(); o.what == What::Body && o.order != 0 && o.letter == Letter::M && Made::by_id(&o.how).is_some_and(|x| x.road == m.road) })
    }
    /// Their hook goes past a switch: do they get off?
    fn gets_off_there(&mut self, g: &Graph, q: &Gears, id: Tok, n: Nd) -> Option<Tr> {
        let t = self.flow.tok(id);
        let (d, to) = (t.c.slip(), t.to.map(|s| g.posts[s as usize].id));
        let empty = d.what == What::Frame;
        let row = |k: usize| to == Some(ROWS[k].1[0]);
        let way = match g.nodes[n as usize].as_str() {
            "G.p1" if to == Some("regulator") => "tongue.on",
            "G.p1" if row(0) => "fan.1",
            "G.p2" if row(1) => "fan.2",
            "G.p3" if row(2) => "fan.3",
            "G.p4" if row(3) => "fan.4",
            "G.dn" if empty || d.errand == Errand::Owner || goes_down(d) => "swap.down",
            "S.up" if matches!(to, Some("regulator" | "points")) || (0..4).any(row) => "swap.up",
            "S.skip" if to == Some("hat") => "skip",
            "S.drop" if empty || d.errand == Errand::Owner || to.is_some_and(|s| g.find(s).is_some_and(|s| g.posts[s as usize].floor == -49)) => { if q.ring("floor").is_some_and(|r| self.flow.is_full(q, r)) { return None; } "drop" }
            _ => return None,
        };
        g.find_way(way).filter(|t| self.flow.moves(g, *t as usize))
    }
    /// An empty table: over each usher hangs a spare one; and the others stand ready on the ring on 0, or are begun with there.
    fn an_empty_table_goes(&mut self, g: &Graph, q: &Gears, id: Tok, at: &str, n: Nd) -> Option<Tr> {
        let to = self.flow.tok(id).to.map(|s| g.posts[s as usize].id);
        let way = match at {
            "Q.over" => {
                let short = ["usher.b", "usher.a"].into_iter().find(|u| { let s = g.st(u); self.runs(g, u) && self.flow.toks.iter().filter(|t| t.to == Some(s) && t.c.slip().what == What::Table).count() < 2 });
                match short { Some(u) => { self.flow.tok_mut(id).to = Some(g.st(u)); "to.over" } None => return g.goes_on(n) }
            }
            "O.hc" => "over.u2f",
            "O.u2c" if to == Some("usher.b") && self.room(g, "cradle.e") => "cradle.e",
            "O.u2c" => "over.u1f",
            // (never further: beyond that there are only frames)
            "O.u1c" => { self.flow.tok_mut(id).to = Some(g.st("usher.a")); "cradle.d" }
            "Q.down" => {
                let Some(m) = self.begins_by_itself(g, q) else { return g.goes_on(n) };
                let now = self.flow.now;
                let t = self.flow.tok_mut(id);
                t.to = None;
                *t.c.slip_mut() = Docket { what: What::Work, how: m.into(), begun: true, since: now, looked: now, rounds: 1, ..Docket::default() };
                "to.shaft"
            }
            "@pickup" if self.wants_a_table(g) => { self.flow.tok_mut(id).to = Some(g.st("pickup")); "in.pickup" }
            // (somebody has been had off a table that was on its way down: it goes up the first road that has room, and stands before every machine there, and each of them bows to it)
            "T21" if !self.has_a_seat(g, 7) && self.on(g, "to.seat.7") == 0 => "to.seat.7",
            "T28" if !self.has_a_seat(g, 6) && self.on(g, "to.seat.6") == 0 => "to.seat.6",
            "T35" if !self.has_a_seat(g, 5) && self.on(g, "to.seat.5") == 0 => "to.seat.5",
            "T42" if !self.has_a_seat(g, 1) && self.on(g, "to.seat.1") == 0 => "to.seat.1",
            "B74" if !self.has_a_seat(g, 2) && self.on(g, "to.seat.2") == 0 => "to.seat.2",
            "B66" if !self.has_a_seat(g, 3) && self.on(g, "to.seat.3") == 0 => "to.seat.3",
            "T7" => "shaft.7",
            "T21" => "shaft.21",
            "T28" => "shaft.28",
            "T35" => "shaft.35",
            "T42" => "shaft.42",
            "B74" => "foot.66",
            "B66" => "foot.58",
            _ => return g.goes_on(n),
        };
        g.find_way(way)
    }
    /// A table with somebody at it, or something on it.
    fn a_table_goes(&mut self, g: &Graph, q: &Gears, id: Tok, d: &Docket, at: &str, n: Nd) -> Option<Tr> {
        let on = g.goes_on(n);
        let road = Made::by_id(&d.how).map_or(0, |m| m.road);
        let new = d.at == 0;
        let way = match at {
            // (whoever comes back goes over the Edge once more, when the place before some road is free)
            "Q.over" if d.errand == Errand::Again => { if !self.is_given_another_road(g, q, id) { return on; } "to.over" }
            // (and whoever is wanted for more goes down again to the next road, as soon as the place before it is free)
            "Q.down" if new && d.errand == Errand::None => { if !d.begun && !self.takes_her_place(g, q, id, road) { return on; } "to.shaft" }
            "O.hc" => "cradle.h",
            "O.u2c" => "over.u1f",
            "O.u1c" => "cradle.d",
            "T7" => "shaft.7",
            "T21" => if road == 7 { "to.seat.7" } else { "shaft.21" },
            "T28" => if road == 6 { "to.seat.6" } else { "shaft.28" },
            "T35" => if road == 5 { "to.seat.5" } else { "shaft.35" },
            "T42" => if road == 1 { "to.seat.1" } else { "shaft.42" },
            "B74" => if road == 2 { "to.seat.2" } else { "foot.66" },
            "B66" => if road == 3 { "to.seat.3" } else { "foot.58" },
            _ => {
                // ---- along the proving floor, from the one place to the next
                let (Some(here), Some((make, option))) = (at.strip_prefix('@').and_then(|s| g.find(s)), self.is_proved_at(d)) else { return on };
                let post = &g.posts[here as usize];
                if post.make != make { return on; }
                // (whoever is to look across the hall, or to see who has ordered her, needs the long lane)
                let list: &[&str] = match make { "proof" if matches!(option, "picture" | "far") => &["proof.a"], "proof" => &["proof.a", "proof.b"], "graver" => &["graver.a", "graver.b"], "crossing" => &["crossing.d"], _ => &[post.id] };
                let to = match self.flow.tok(id).to.filter(|s| list.contains(&g.posts[*s as usize].id) && self.flow.runs(g, *s as usize)) { Some(s) => Some(s), None => self.picks(g, list, 3) };
                self.flow.tok_mut(id).to = to;
                if to != Some(here) { return on; }
                return g.find_way(&format!("in.{}", post.id));
            }
        };
        g.find_way(way)
    }
    /// A head in a cup: it goes past everybody who wants to look at it, and at the third time round into the slot.
    fn a_head_goes(&mut self, g: &Graph, q: &Gears, id: Tok, d: &Docket, at: &str, n: Nd) -> Option<Tr> {
        let on = g.goes_on(n);
        let Some(here) = at.strip_prefix("cup@") else { return on };
        if here == "old" {
            let many = q.ring("river").map_or(0, |r| self.flow.on_ring(q, r));
            let round = d.rounds + 1;
            let kept = d.letter == Letter::K || !matches!(d.errand, Errand::None | Errand::Look);
            return if !kept && (round >= 3 || many > 104 && round >= 2) { g.find_way("slot") } else { on };
        }
        let Some(s) = g.find(here) else { return on };
        let make = g.posts[s as usize].make;
        let not = !d.clipped(make);
        let pick = |tag: u64| self.dice(d.lot as u64, tag);
        let wants = match make {
            "headline" | "exam" => not,
            "wipe" => not && pick(0x31) < 0.6,
            "quiet" => not && d.on && pick(0x32) < 0.2,
            "copyist" => d.errand == Errand::Copy,
            "rebuild" => d.errand == Errand::Rebuild,
            "graft" if here == "graft.b" => d.errand == Errand::Graft,
            // (the boxes of the roads: when a table is on its way to one at which nobody sits yet)
            _ => d.errand == Errand::None && d.letter != Letter::K && self.is_short_of_a_head(g, s),
        };
        if wants && self.flow.runs(g, s as usize) { self.flow.tok_mut(id).to = Some(s); g.find_way(&format!("in.{here}")) } else { on }
    }
    /// So many tables come up a road with nobody at them for whom this is the box where somebody sits down; less those who are on their way over the gallery to it already.
    fn is_short_of_a_head(&self, g: &Graph, s: St) -> bool {
        let Some((road, k)) = roads::stop_of(g.posts[s as usize].id) else { return false };
        let need = self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.what == What::Work && !d.some && d.errand == Errand::None && Made::by_id(&d.how).is_some_and(|m| m.road == road && m.awake() && d.at <= k && m.stops[k as usize] != "") }).count();
        need > self.on(g, &format!("in.{}", g.posts[s as usize].id))
    }
    /// Whatever lies on a belt.
    fn a_thing_goes(&mut self, g: &Graph, id: Tok, d: &Docket, at: &str) -> Option<Tr> {
        let to = self.flow.tok(id).to.map(|s| g.posts[s as usize].id).unwrap_or("");
        let free = |w: &str, most: usize| self.on(g, w) < most && self.room(g, w);
        let soft = matches!(d.what, What::Limb | What::Trunk | What::Body | What::Head);
        // (a mouth that is full lets the next thing go by; and whatever is bound for somewhere is not eaten on the way)
        let eats = |w: &str, ok: bool, most: usize| to.is_empty() && ok && free(w, most);
        let way = match at {
            "KN0" => if eats("crop.mangle", d.what == What::Limb, 4) { "crop.mangle" } else { "crop.n1" },
            "KN1" => if eats("crop.jaws", true, 4) { "crop.jaws" } else { "crop.n2" },
            // (whoever is still somebody does not fall on the heap: there nobody would ever look for them)
            "KN2" => if eats("crop.shredder", true, 4) || d.some { "crop.shredder" } else { "crop.heap" },
            "KS0" => if eats("crop.cuber.b", soft, 5) { "crop.cuber.b" } else { "crop.s1" },
            "KS1" => if eats("crop.cuber.a", soft, 5) { "crop.cuber.a" } else { "crop.s2" },
            // (one fire is fed from below, but only as long as nobody is on their way to its door; and the other out of the Moon's hand)
            "H1" => {
                let door = ["last.fall", "last.steps", "floor.fire", "in.furnace.a"].iter().map(|w| self.on(g, w)).sum::<usize>();
                let heap = self.on(g, "scrap.heap") + self.flow.kept(g.st("magnet")).count();
                if self.room(g, "scrap.fire") && (door == 0 && self.on(g, "scrap.fire") < 4 && heap > 3 || heap > 24) { "scrap.fire" } else { "scrap.heap" }
            }
            "WA" => {
                let v = if self.is_worth_washing(d) { [("wash.a", "scullery.a"), ("wash.b", "scullery.b")] } else { [("wash.b", "scullery.b"), ("wash.a", "scullery.a")] };
                v.into_iter().find(|(w, s)| self.room(g, w) && self.runs(g, s)).unwrap_or(v[0]).0
            }
            "E14" => {
                let short = [("clasp.g", 4), ("clasp.b", 2), ("clasp.e", 2), ("clasp.f", 2), ("clasp.c", 2)].into_iter().map(|(s, n)| (self.bound(g.st(s), |d| d.what == What::Limb) * 4 / n, n, s)).filter(|x| x.0 < 4).min();
                match short { Some((.., s)) => { self.flow.tok_mut(id).to = Some(g.st(s)); "arms.21" } None if self.wants_limbs(g) && self.on(g, "limbs.rebuild") < 6 => { self.flow.tok_mut(id).to = Some(g.st("rebuild.a")); "limbs.rebuild" } None => { self.flow.tok_mut(id).to = Some(g.st("store")); "store.14" } }
            }
            "E21" => if to == "clasp.g" { "arm.clasp.g" } else { "arms.28" },
            "E28" => match to { "clasp.f" => "arm.clasp.f", "clasp.c" => "arm.clasp.c", _ => "arms.35" },
            "E35" => if to == "clasp.b" { "arm.clasp.b" } else { "arm.clasp.e" },
            "TE" => if to.starts_with("husk") || to == "last.d" { "trunk.up" } else { "tunnel.3" },
            "X42" => match to { "husk.d" => "trunk.husk.d", "husk.b" | "last.d" => "trunk.up2", _ => "trunk.n" },
            "X42n" => if to == "husk.c" { "trunk.husk.c" } else { "trunk.husk.a" },
            "X35" => if to == "husk.b" { "trunk.husk.b" } else { "body.last.d" },
            "J.i7" => if self.on(g, "hooks.a") <= self.on(g, "hooks.c") { "hooks.a" } else { "hooks.c" },
            // (up into the Store with whoever is somebody, and whatever somebody would give something for; all the rest goes out by the lorry)
            "J7" => if d.some || to == "store" || matches!(d.what, What::Limb | What::Ware) { "to.store" } else { "hoist.4" },
            _ => return None,
        };
        g.find_way(way)
    }
    /// A limb that is worth more than what it weighs.
    fn is_worth_washing(&self, d: &Docket) -> bool {
        d.what == What::Limb && d.grade >= 3
    }
    /// An arm that is good enough for somebody else goes over the hall on the rope: seven in ten.
    fn is_a_good_arm(&self, d: &Docket) -> bool {
        d.what == What::Limb && d.has & (Part::ArmL.bit() | Part::ArmR.bit()) != 0 && d.grade >= 1 && self.dice((d.lot as u64) << 8 | d.has as u64, 0x61) < 0.75
    }
    /// What has just gone past a switch, and is to be remembered of it.
    fn has_gone_by(&mut self, g: &Graph, id: Tok, n: Nd) {
        let Some(t) = self.flow.get(id) else { return };
        let Where::On(w) = t.at else { return };
        let (what, back) = (t.c.slip().what, is_had_back(t.c.slip()));
        let (at, on) = (g.nodes[n as usize].as_str(), g.ways[w as usize].id.as_str());
        // (behind the counter whoever has been come for is lifted out of the river)
        if at == "weigh.a@cup" && what == What::Head && back { let s = g.st("weigh.a"); self.keep(s, id, None); self.flow.nudge(s); return; }
        // (they have come past the station they were bound for, and there was no room before it: they are bound for it no longer, or it would keep a place for somebody who is on the other side of the house)
        if let Some(s) = at.strip_prefix('@').and_then(|s| g.find(s)).filter(|s| t.to == Some(*s)) { if g.ways[w as usize].to != End::At(s) { self.flow.tok_mut(id).to = None; return; } }
        // (they hang on the great wheel now, where he wanted them)
        if at == "G.up" && t.to.is_some_and(|s| g.posts[s as usize].id == "points") { self.flow.tok_mut(id).to = None; }
        let now = self.flow.now;
        let d = self.flow.tok_mut(id).c.slip_mut();
        match (at, what) {
            ("R7.square", What::Body) if on == "square.1" => d.once |= once::SQUARE,
            ("F.drop", What::Body | What::Trunk) => d.rounds = d.rounds.saturating_add(1),
            ("cup@old", What::Head) if on != "slot" => d.rounds = d.rounds.saturating_add(1),
            // (from now on they wait before somebody's door)
            (_, What::Head) if on.starts_with("in.") => d.looked = now,
            _ => {}
        }
    }

    // ------------------------------------------------------------- the Pointsman, and what is begun without anybody having asked

    fn on_the_eighth_beat(&mut self, g: &Graph, q: &Gears, k: u64) {
        self.points(g, q);
        // ---- a road on which something goes that somebody is waiting for does not wait for the others
        for r in 1..=ROADS.len() as u8 {
            let waited = self.flow.toks.iter().any(|t| { let d = t.c.slip(); d.what == What::Work && d.order != 0 && Made::by_id(&d.how).is_some_and(|m| m.road == r && (d.at as usize) < m.stops.len()) });
            if let Some(m) = self.flow.gangs.get_mut(Self::gang(q, r)) { m.hurry = if waited { crate::pulse::gear::HURRIED as u64 } else { 0 }; }
        }
        // ---- the old lady is tapped
        if k % crate::pulse::gear::TAP as u64 == 0 { self.boards().tapped = k; self.flow.nudge(g.st("old")); }
    }
    /// Who is called off the wheels, and where to. He calls a stroke ahead, for a gate can be the whole round away.
    fn points(&mut self, g: &Graph, q: &Gears) {
        if !self.runs(g, "points") { return; }
        let now = self.flow.now;
        let dial = self.board.as_ref().map_or(68, |b| b.dial) as usize;
        let of = |w: &Works<C>, k: usize| -> Vec<Tok> { w.flow.wheels.get(k).map_or(vec![], |t| t.hook.iter().copied().filter(|t| *t != 0 && w.flow.tok(*t).c.slip().what != What::Frame).collect()) };
        let (great, small) = (of(self, 0), of(self, 1));
        let mut n = great.len() + small.len();
        let row = |k: usize| g.st(ROWS[k].1[0]);
        let free = |w: &Works<C>, t: &Tok| { let t = w.flow.tok(*t); let d = t.c.slip(); t.to.is_none() && d.errand == Errand::None && !goes_down(d) && matches!(d.letter, Letter::A | Letter::B | Letter::X | Letter::H | Letter::S) };
        let age = |w: &Works<C>, t: &Tok| now.saturating_sub(w.flow.tok(*t).c.slip().since);
        let oldest = |w: &Works<C>, v: Vec<Tok>| v.into_iter().max_by_key(|t| (age(w, t), std::cmp::Reverse(*t)));
        // ---- the left wall: a few for each row are always on their way to its pier
        for k in [2usize, 1, 0, 3] {
            let short = matches!(g.ways[g.tr(&format!("fan.{}", k + 1)) as usize].line, 0);
            let most = if k == 3 { 2 } else { 3 } + short as usize;
            loop {
                let have = self.on(g, &format!("fan.{}", k + 1)) + great.iter().filter(|t| self.flow.tok(**t).to == Some(row(k))).count();
                if have >= most { break; }
                let all: Vec<Tok> = great.iter().copied().filter(|t| free(self, t)).collect();
                let long: Vec<Tok> = all.iter().copied().filter(|t| age(self, t) > 75 * 60_000).collect();
                let mut v: Vec<Tok> = all.into_iter().filter(|t| { let d = self.flow.tok(*t).c.slip(); match k { 0 | 1 => !matches!(d.letter, Letter::B | Letter::S), 2 => true, _ => matches!(d.letter, Letter::B | Letter::S | Letter::X) } }).collect();
                if n <= dial { v.retain(|t| age(self, t) > 62 * 60_000); }
                if k == 3 { let fast: Vec<Tok> = v.iter().copied().filter(|t| matches!(self.flow.tok(*t).c.slip().letter, Letter::B | Letter::S)).collect(); v = if fast.is_empty() { v.into_iter().filter(|t| age(self, t) > 40 * 60_000).collect() } else { fast }; }
                let Some(t) = oldest(self, if long.is_empty() { v } else { long }) else { break };
                self.flow.tok_mut(t).to = Some(row(k));
                self.throws(k as u8);
                n = n.saturating_sub(1);
            }
        }
        // ---- the small wheel: up and out, down to the presses, or across to the great one
        let floor = q.ring("floor").map_or(0, |r| self.flow.on_ring(q, r)) + self.on(g, "drop");
        let mut down = floor + small.iter().filter(|t| self.flow.tok(**t).to.is_some_and(|s| g.posts[s as usize].floor == -49)).count();
        let mut over = great.len() + self.on(g, "swap.up") + self.on(g, "rise.great") + small.iter().filter(|t| self.flow.tok(**t).to.is_some_and(|s| g.posts[s as usize].id == "points" || (0..4).any(|k| s == row(k)))).count();
        let mut v = small.clone();
        v.sort_by_key(|t| (std::cmp::Reverse(age(self, t)), *t));
        for t in v {
            let (d, to) = { let x = self.flow.tok(t); (x.c.slip().clone(), x.to) };
            if d.errand != Errand::None || to.is_some() { continue; }
            match d.letter {
                Letter::D => { self.flow.tok_mut(t).to = Some(g.st("hat")); self.throws(6); }
                _ if d.letter != Letter::C && !d.big() && !matches!(d.letter, Letter::A | Letter::B | Letter::X | Letter::H | Letter::S) => {}
                _ if goes_down(&d) && down < 24 => { let s = self.is_pressed_by(g, &d); self.flow.tok_mut(t).to = Some(s); down += 1; self.throws(7); }
                // (whoever has hung for half an hour because the floor is full goes up)
                _ if goes_down(&d) => if age(self, &t) > 33 * 60_000 { self.flow.tok_mut(t).to = Some(g.st("hat")); },
                Letter::A | Letter::B | Letter::X | Letter::H | Letter::S if over < 43 => {
                    // (over to the great one, where he has them before his eyes: to which row he calls them is another matter)
                    self.flow.tok_mut(t).to = g.find("points");
                    self.throws(5);
                    over += 1;
                }
                _ => {}
            }
        }
        self.somebody_beats_time(g, &great);
    }
    /// He has called somebody, and will throw the lever for that gate. (If he has called half a dozen in one breath nobody counts whether he throws one for each.)
    fn throws(&mut self, gate: u8) {
        let b = self.boards();
        if b.levers.len() < 6 { b.levers.push(gate); }
    }
    /// Which of the presses somebody goes to: the two great ones have the most to do.
    fn is_pressed_by(&self, g: &Graph, d: &Docket) -> St {
        let x = self.dice(d.lot as u64, 0x62);
        let mut k = x;
        for (s, w) in [("press.w", 0.30), ("press.e", 0.26), ("cuber.a", 0.12), ("cuber.b", 0.12), ("mangle", 0.12), ("book", 0.08)] {
            if k < w { return if d.big() { g.st(if x < 0.5 { "press.w" } else { "press.e" }) } else if s == "book" && !d.some { g.st("press.w") } else { g.st(s) }; }
            k -= w;
        }
        g.st("press.e")
    }
    /// In the round window somebody hangs for a day, there and back once in every bar. Then it is somebody else's turn, and they go down the first pier like anybody.
    fn somebody_beats_time(&mut self, g: &Graph, great: &[Tok]) {
        let s = g.st("regulator");
        if self.flow.kept(s).next().is_some() || self.flow.posts[s as usize].run.is_some() || self.on(g, "tongue.on") > 0 || great.iter().any(|t| self.flow.tok(*t).to == Some(s)) { return; }
        let v: Vec<Tok> = great.iter().copied().filter(|t| { let x = self.flow.tok(*t); let d = x.c.slip(); x.to.is_none() && d.some && d.on && !d.big() && d.errand == Errand::None && matches!(d.letter, Letter::A | Letter::B) }).collect();
        if let Some(t) = v.get((self.dice(self.flow.now, 0x63) * v.len() as f32) as usize) { self.flow.tok_mut(*t).to = Some(s); }
    }

    /// How often something is due on the house's own account, and of whom Auntie says it: so long until it is once more.
    fn every(&self, m: &Made) -> Ms {
        let anew = self.board.as_ref().map_or(2, |b| b.anew).max(1) as f32;
        // (what has somebody in it is made of whoever comes round again as often as of somebody new, for each time after the first)
        let share = if m.awake() { 0.5 * (anew - 1.0).max(0.2) } else { 1.0 };
        (HOUR as f32 / (m.hourly * share)) as Ms
    }
    fn is_due(&self, m: &Made) -> Ms {
        self.board.as_ref().and_then(|b| b.due.iter().find(|d| d.0 == m.id)).map_or(0, |d| d.1)
    }
    fn has_been_begun(&mut self, m: &Made) {
        let (now, every, was) = (self.flow.now, self.every(m), self.is_due(m));
        // (what could not be made in a bad hour is not all made up for afterwards)
        let next = was.max(now.saturating_sub(every)) + every;
        let b = self.boards();
        match b.due.iter_mut().find(|d| d.0 == m.id) { Some(d) => d.1 = next, None => b.due.push((m.id.into(), next)) }
        b.given[(m.road - 1) as usize] = now;
    }
    /// The roads, the one first that has been given nothing for the longest time, before which there is a place free, and which nobody has stopped.
    fn free_roads(&self, g: &Graph, q: &Gears) -> Vec<u8> {
        let given = self.board.as_ref().map_or([0; 7], |b| b.given);
        let mut v: Vec<u8> = (1..=ROADS.len() as u8).filter(|r| !self.has_a_seat(g, *r) && !self.is_on_the_edge(g, *r) && !self.flow.gangs.get(Self::gang(q, *r)).is_some_and(|a| a.halt)).collect();
        v.sort_by_key(|r| (given[(*r - 1) as usize], *r));
        v
    }
    /// What the house begins just now without anybody having asked for it, on an empty table: of what is due, and only if there is what it needs; nothing, if there is nothing.
    fn begins_by_itself(&mut self, g: &Graph, q: &Gears) -> Option<&'static str> {
        let river = q.ring("river").map_or(0, |r| self.flow.on_ring(q, r));
        let lies = |s: &str| g.find(s).map_or(0, |s| self.flow.toks.iter().filter(|t| t.to == Some(s) && matches!(t.c.slip().what, What::Limb | What::Trunk | What::Ware)).count());
        for r in self.free_roads(g, q) {
            let boxes = ROADS[(r - 1) as usize].boxes;
            let mut v: Vec<&Made> = MADE.iter().filter(|m| {
                if m.road != r || m.whole || self.is_due(m) > self.flow.now || m.awake() && river <= 40 { return false; }
                // (a trunk that is nobody's for whatever is to come off one, an arm for whatever is to be made of one: they lie before the machine already)
                let first = |make: &str| boxes.iter().zip(m.stops).find(|(b, o)| !o.is_empty() && b.station.starts_with(make)).map(|(b, _)| b.station);
                first("husk").is_none_or(|s| lies(s) > 0) && (m.awake() && r != 6 || m.hands().is_none_or(|s| lies(s) >= m.things as usize))
            }).collect();
            v.sort_by_key(|m| (self.is_due(m), m.id));
            if let Some(m) = v.first() { self.has_been_begun(m); return Some(m.id); }
        }
        None
    }
    /// Whoever comes round again is given something else to be, and the place before that road.
    fn is_given_another_road(&mut self, g: &Graph, q: &Gears, id: Tok) -> bool {
        if !self.runs(g, "usher.c") || self.on(g, "cradle.h") > 0 { return false; }
        let was = self.flow.tok(id).c.slip().how.clone();
        for r in self.free_roads(g, q) {
            let mut v: Vec<&Made> = MADE.iter().filter(|m| m.road == r && m.awake() && !m.whole && m.id != was).collect();
            v.sort_by_key(|m| (self.is_due(m), m.id));
            let Some(m) = v.first() else { continue };
            self.has_been_begun(m);
            let (s, t) = (g.st("usher.c"), self.flow.tok_mut(id));
            t.to = Some(s);
            let d = t.c.slip_mut();
            (d.how, d.at, d.begun) = (m.id.into(), 0, true);
            return true;
        }
        false
    }
    /// Whether Auntie says M of this one, on the house's own account, and what they are to become. (Whoever has ordered something has said it before her.)
    pub fn is_to_be_made(&self, d: &Docket) -> Option<&'static str> {
        let b = self.board.as_deref()?;
        let hang = self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.framed && d.letter == Letter::M }).count();
        if !d.some || d.big() || hang >= MS || b.letter > self.flow.now || self.dice(d.lot as u64, 0x64) >= 0.8 { return None; }
        // (whatever is made only of somebody who is all there is made of nobody else)
        let whole = d.limbs() == 4;
        let had = |m: &Made| b.asked.iter().find(|a| a.0 == m.id).map_or(0, |a| a.1) as f32 / (m.hourly * if m.whole { 1.0 } else { 0.5 });
        MADE.iter().filter(|m| m.awake() && (whole || !m.whole)).min_by(|a, b| had(a).total_cmp(&had(b)).then(a.id.cmp(b.id))).map(|m| m.id)
    }
    /// It has been said.
    pub fn is_going_to_be(&mut self, what: &str) {
        let now = self.flow.now;
        let hourly: f32 = MADE.iter().filter(|m| m.awake()).map(|m| m.hourly * if m.whole { 1.0 } else { 0.5 }).sum();
        let every = (HOUR as f32 / hourly.max(1.0)) as Ms;
        let b = self.boards();
        b.letter = b.letter.max(now.saturating_sub(8 * every)) + every;
        match b.asked.iter_mut().find(|a| a.0 == what) { Some(a) => a.1 += 1, None => b.asked.push((what.into(), 1)) }
    }

    // ------------------------------------------------------------- every five seconds

    /// What a great house is short of: so many people, trunks and loads an hour as it can bear; from a hundred and thirty who hang there on half as many, and at a hundred and forty-two nobody. Where nobody has been for days it is a
    /// seventh of that.
    pub(crate) fn runs_low_in_a_great_one(&self, g: &Graph, hall: usize) -> Low {
        let k = self.flow.now / BEAT;
        let hung = self.hung();
        let much = if hung >= SHUT { 0.0 } else if hung >= MANY { 0.55 } else { 1.06 } * if self.rules.full { 1.0 } else { 0.15 };
        let comes = |tag: u64, hourly: f32| self.dice(k, tag) < hourly * much * BEAT as f32 / HOUR as f32;
        let crop = |s: &str, w: &str| self.flow.kept(g.st(s)).count() + self.on(g, w);
        Low {
            souls: (hall < 8 && comes(0x71, 86.0)) as u8,
            read: 0,
            body: comes(0x72, 40.0) && self.room(g, "trunks"),
            // (the crop goes on eating when nobody comes; but from eighteen on nothing is tipped into a mouth)
            load: self.dice(k, 0x73) < 230.0 * if self.rules.full { 1.0 } else { 0.15 } * BEAT as f32 / HOUR as f32 && (crop("hopper.a", "tip.a") < 18 || crop("hopper.b", "tip.b") < 18),
        }
    }
    /// What is tipped into the mouths in the lane just now, and into which of the two: a load, into whichever has less in it; or, if those on the right wall who take the backs off them have too few, a trunk that is nobody's, into the
    /// one from which there is a way to them. None, if both have enough.
    pub fn is_tipped(&self, g: &Graph) -> Option<(Tr, What)> {
        let free = |u: &str| { let (n, w) = (self.flow.kept(g.st(&format!("hopper.{u}"))).count() + self.on(g, &format!("tip.{u}")), g.tr(&format!("tip.{u}"))); (n < 18 && self.flow.room(g, w) && self.flow.clear(g, w)).then_some((n, w)) };
        let trunks = self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.what == What::Trunk && !d.framed && !matches!(t.at, Where::On(w) if g.ways[w as usize].id == "trunks") }).count();
        if let Some((_, w)) = free("a").filter(|_| trunks < TRUNKS) { return Some((w, What::Trunk)); }
        ["a", "b"].into_iter().filter_map(free).min().map(|x| (x.1, What::Load))
    }
    /// What it does by itself.
    pub(crate) fn keeps_a_great_house(&mut self, g: &Graph) {
        let now = self.flow.now;
        // ---- what is short on the right wall is asked for on the left: trunks that are nobody's, out of the crop
        for h in ["hopper.a", "hopper.b"] {
            for (_, t) in self.kept(g, h) {
                let x = self.flow.tok(t);
                let d = x.c.slip();
                // (the other mouth has no way to the tunnel)
                if h == "hopper.b" || d.what != What::Trunk || d.some || x.to.is_some() || d.big() { continue; }
                let Some(s) = ["husk.b", "husk.d", "husk.a", "husk.c"].iter().map(|s| g.st(s)).map(|s| (self.bound(s, |d| d.what == What::Trunk) + self.is_kept_for(s), s)).filter(|x| x.0 < 3).min().map(|x| x.1) else { break };
                self.flow.tok_mut(t).to = Some(s);
            }
        }
        // ---- whoever has stood before the pages for ten minutes, and no iron has come, goes round again
        if now % 60_000 == 0 { self.flow.nudge(g.st("book")); }
        for s in ["regulator", "tank", "lock", "store", "pickup", "usher.a", "usher.b"] { self.flow.nudge(g.st(s)); }
    }
    /// So many lie in the crop, or anywhere where things are kept, and are meant for a station.
    fn is_kept_for(&self, s: St) -> usize {
        self.flow.toks.iter().filter(|t| t.to == Some(s) && matches!(t.at, Where::Kept(..))).count()
    }
    /// Is somebody to be put together again who has no limbs lying there yet?
    fn wants_limbs(&self, g: &Graph) -> bool {
        let s = g.st("rebuild.a");
        self.flow.toks.iter().any(|t| t.c.slip().errand == Errand::Rebuild) && self.bound(s, |d| d.what == What::Limb) < 4
    }
    /// Pickup wants an empty table to come in: something is to go back on it; or there are so many of them on the ring on 0 that some had better stand behind the doors.
    fn wants_a_table(&self, g: &Graph) -> bool {
        if self.on(g, "in.pickup") > 0 { return false; }
        self.goes_back(g).is_some() || self.on_ring_0(g) > 26
    }
    fn on_ring_0(&self, g: &Graph) -> usize {
        g.gears.as_deref().and_then(|q| Some(self.flow.on_ring(q, q.ring("ring0")?))).unwrap_or(0)
    }
    /// Something behind the doors that is to go round again: nobody has bought it until four o'clock ([`Errand::Home`], [`Errand::Again`]).
    fn goes_back(&self, g: &Graph) -> Option<Tok> {
        self.flow.kept(g.st("pickup")).filter(|(_, t)| matches!(t.c.slip().errand, Errand::Home | Errand::Again)).map(|(n, t)| (n, t.id)).min().map(|x| x.1)
    }
    /// Four o'clock: whatever stands in the window and has not been sold goes back, as often as the board says; and whoever has been made into something so many times goes by the slot. Says who those are: they are not there any more.
    pub fn four_o_clock(&mut self, g: &Graph) -> Vec<C> {
        let anew = self.board.as_ref().map_or(2, |b| b.anew) as u16;
        let v: Vec<Tok> = self.kept(g, "pickup").into_iter().map(|k| k.1).filter(|t| { let d = self.flow.tok(*t).c.slip(); d.what == What::Ware && d.some && d.order == 0 && d.errand == Errand::None }).collect();
        let mut out = vec![];
        for t in v {
            let d = self.flow.tok_mut(t).c.slip_mut();
            let brass = Made::by_id(&d.how).is_some_and(|m| m.within == Within::Brass);
            if d.rounds >= anew { out.push(self.flow.gone(t)); } else { d.errand = if brass { Errand::Home } else { Errand::Again }; }
        }
        self.flow.nudge(g.st("pickup"));
        out
    }

    // ------------------------------------------------------------- without a machine

    /// What needs nobody's hand.
    pub(crate) fn settles_in_a_great_one(&mut self, g: &Graph, s: St) -> Vec<Left<C>> {
        let mut out = vec![];
        let post = &g.posts[s as usize];
        let mut moved = false;
        for (t, id) in self.flow.at_door(g, s) {
            let d = self.flow.tok(id).c.slip().clone();
            let room = self.flow.kept(s).count() < post.keeps as usize;
            match (post.id, d.what) {
                ("store", _) => out.push(Left::Store(self.flow.gone(id))),
                // (what goes out by the lorry goes as so many pieces and so many kilos; and so does the slag)
                ("lorry" | "lane", _) => out.push(Left::Used(self.flow.gone(id))),
                // (a new hook is one of the wheel's own from then on)
                ("hang.a" | "hang.c", What::Ware) => out.push(Left::Used(self.flow.gone(id))),
                ("hang.a" | "hang.b" | "hang.c", What::Frame) if room => self.keep(s, id, None),
                ("hopper.a" | "hopper.b", _) if room => { let top = self.flow.kept(s).map(|k| k.0 + 1).max().filter(|n| *n < post.keeps); let to = self.flow.tok(id).to.filter(|t| *t != s); self.keep(s, id, top); self.flow.tok_mut(id).to = to; }
                // (what falls on the heap is one with what lies there)
                // (an empty head is iron from here on)
                ("magnet" | "furnace.a" | "furnace.b", What::Head) if !d.some => { let k = self.flow.tok_mut(id).c.slip_mut(); (k.what, k.has) = (What::Load, 0); }
                ("magnet", _) => {
                    let on = self.flow.kept(s).find(|(_, t)| { let e = t.c.slip(); e.what == What::Load && e.grams < 160_000 }).map(|k| k.1.id);
                    match on.filter(|_| d.what == What::Load) { Some(on) => { let c = self.flow.gone(id); self.flow.tok_mut(on).c.joins(c); } None if room => self.keep(s, id, None), None => continue }
                }
                ("lock", _) => { let up = g.tr("slag.up"); if !self.flow.room(g, up) || !self.flow.clear(g, up) { continue; } self.flow.put(id, up); }
                _ => { let _ = t; continue }
            }
            moved = true;
        }
        match post.id {
            // ---- over the counter, to whoever has come for them
            "weigh.a" => for (_, t) in self.kept(g, "weigh.a") { let c = self.flow.gone(t); out.push(if c.slip().errand == Errand::Owner { Left::Front(c) } else { Left::Store(c) }); },
            // ---- the frame out of which somebody has been let down goes home over the deck
            "hang.b" => for (_, t) in self.kept(g, "hang.b") { let home = g.tr("hang.b.home"); if self.flow.room(g, home) && self.flow.clear(g, home) { self.flow.put(t, home); moved = true; } },
            // ---- oil goes up to the Store by the can
            "tank" if self.board.as_ref().is_some_and(|b| b.oil >= 20_000) && self.room(g, "oil") => { self.boards().oil -= 20_000; self.is_given_out(g, "oil", Docket { what: What::Ware, grams: 20_000, how: "oil".into(), ..Docket::default() }); }
            // ---- a coat for the umbrella
            "store" if g.find("saddler.b").is_some_and(|s| self.bound(s, |d| d.what == What::Ware) < 2) && self.room(g, "coats") => { let t = self.is_given_out(g, "coats", Docket { what: What::Ware, grams: 1_200, how: "coat".into(), ..Docket::default() }); if let Some(t) = t { self.flow.tok_mut(t).to = g.find("saddler.b"); self.boards().cloth += 1_200; } }
            // ---- whoever sits at the table goes on along the Edge as soon as the place before their road is free
            "usher.a" | "usher.b" => for (_, t) in self.kept(g, post.id) {
                let on = g.tr(if post.id == "usher.a" { "edge.1" } else { "edge.2" });
                // (an empty table goes on at once, and stands before whatever machine there is time for)
                let road = Made::by_id(&self.flow.tok(t).c.slip().how).map(|m| m.road);
                if road.is_some_and(|r| self.has_a_seat(g, r)) || !self.flow.room(g, on) || !self.flow.is_open(g, on) { continue; }
                self.flow.put(t, on);
                self.flow.tok_mut(t).c.slip_mut().begun = road.is_some();
                moved = true;
            },
            _ => {}
        }
        if moved { self.flow.nudge(s); }
        out
    }
    /// Something comes out of a place at which there is no machine, on to such a way.
    pub fn is_given_out(&mut self, g: &Graph, way: &str, d: Docket) -> Option<Tok> {
        let t = g.find_way(way)?;
        if !self.flow.room(g, t) || !self.flow.clear(g, t) { return None; }
        let now = self.flow.now;
        let mut c = C::default();
        *c.slip_mut() = Docket { since: now, looked: now, ..d };
        let id = self.flow.add(Where::Floor, None, c);
        self.flow.put(id, t);
        Some(id)
    }

    // ------------------------------------------------------------- what may be begun

    /// So many beats there are until the stroke with which the others go on, for a station that stands in a wall; none, for all the others.
    pub fn until_the_stroke(&self, g: &Graph, s: St) -> Option<f64> {
        let q = g.gears.as_deref()?;
        let m = self.flow.gangs.get(q.stands_in(s)?)?;
        let next = if m.hurry > 0 && m.gone > 0 { m.next.min(m.since + m.hurry) } else { m.next };
        Some(next as f64 - self.flow.pulse.at(self.flow.now))
    }
    /// How likely it is that a job there sticks, and somebody has to come with an iron bar.
    pub fn sticks(&self, g: &Graph, s: St) -> f32 {
        STICKS[g.gears.as_deref().is_none_or(|q| q.stands_in(s).is_none()) as usize]
    }
    /// So many times longer a job takes there than it was written, so that it keeps step with the house. In the walls it is drawn out to fill the stroke, and where they are late it is quicker; and on -21 what is the moment of it, on both walls,
    /// falls on the sixty-fourth beat of the stroke. `long`: how long it is as it was written, and `hinge`: when that moment is, seconds.
    pub fn slow(&self, g: &Graph, s: St, long: f32, hinge: Option<f32>) -> f32 {
        let p = &self.flow.pulse;
        let Some(left) = self.until_the_stroke(g, s) else { return p.slow(1.0) };
        let beat = p.beat() as f32 / 1000.0;
        let mut left = (left - 0.7) as f32 * beat;
        // (when there is no getting done by then there is time until the one after)
        while left < 40.0 { left += crate::gears::AGAIN as f32 * beat; }
        let most = left / long.max(1.0);
        let one = beat / crate::score::BEAT;
        let post = &g.posts[s as usize];
        if post.floor == -21 && self.until_the_stroke(g, s).is_some_and(|n| n > 96.0) {
            // (over there every job is written so that the moment is its twenty-seventh beat from when the table stands)
            let k = match hinge {
                _ if stands_a_table(post.make) => (64 - AFTER - ROAD_HOME) as f32 * beat / (cradle::COMES + 27.0 * crate::score::BEAT),
                Some(h) => (64 - HOME) as f32 * beat / h.max(4.0),
                None => 1.5 * one,
            };
            if k <= most && (0.7..2.4).contains(&k) { return k; }
        }
        let list = [2.0, 1.5, 4.0 / 3.0, 1.0, 0.75, 2.0 / 3.0].map(|r| r * one);
        // (a hair too long for the stroke: then it is a hair quicker, and no more than that)
        if (0.9 * one..one).contains(&most) { return most; }
        list.into_iter().find(|r| *r <= most).unwrap_or(most.max(0.4))
    }
    /// All that a station could begin now.
    pub(crate) fn offers_in_a_great_one(&self, g: &Graph, s: St, hand: bool) -> Vec<Offer> {
        let mut v = self.what_could_be_done(g, s, hand);
        // ---- the machines of the right wall are told what is being made there, and at which stop of its way it is: that is what they say when it is so far ([`Deed::Serve`])
        let make = g.posts[s as usize].make;
        if stands_a_table(make) || make == "graft" {
            for o in &mut v {
                let Some(d) = o.toks.first().map(|t| self.flow.tok(*t).c.slip()) else { continue };
                let Some(m) = Made::by_id(&d.how) else { continue };
                // (nought: whoever goes round once more has been at all of them)
                let stop = roads::stop_of(g.posts[s as usize].id).map_or(d.at, |r| r.1).wrapping_add(1);
                // (where the old machine sets somebody into a pot it is told only that)
                match make { "graft" if d.what == What::Work => o.place = stop, "graft" => {} _ => (o.kind, o.place) = (m.kind(), stop) }
            }
        }
        v
    }
    fn what_could_be_done(&self, g: &Graph, s: St, hand: bool) -> Vec<Offer> {
        let post = &g.posts[s as usize];
        let door = self.flow.at_door(g, s).into_iter().map(|(t, id)| (into(g, t), t, id)).collect();
        let mut k = Desk { w: self, g, s, make: post.make, door, v: vec![] };
        let framed = |d: &Docket| d.framed;
        // (whatever lies there, and does not hang in a frame or stand on a table; a head that nobody is any more is a thing like others)
        let any = |d: &Docket| !d.framed && !matches!(d.what, What::Frame | What::Table | What::Work);
        let head = |d: &Docket| d.what == What::Head;
        let table = |d: &Docket| matches!(d.what, What::Table | What::Work);
        let [f0, f1] = [0, 1].map(|n| k.out(n, Car::Frame));
        let [t0, c0, c1, c2] = [k.out(0, Car::Table), k.out(0, Car::Cup), k.out(1, Car::Cup), k.out(2, Car::Cup)];
        let [a0, a1, a2] = [0, 1, 2].map(|n| k.out(n, Car::Any));
        // (somebody has been had out of their frame on the way: it has no business there, and goes on, or home over the deck)
        if post.make != "hang" { if let Some(t) = k.door.iter().map(|x| x.2).find(|t| k.d(*t).what == What::Frame) {
            let out = if post.make == "usher" && f1.is_some() { f1 } else { f0.or(k.out(2, Car::Frame)) };
            k.lets_by(t, out);
            if !k.v.is_empty() { return k.v; }
        } }
        let on = k.at(0, framed);
        // (whoever has been come for gets down out of the wall in the next box)
        if let Some(t) = on.filter(|t| is_had_back(k.d(*t)) && g.gears.as_deref().is_some_and(|q| q.stands_in(s).is_some())) { k.lets_by(t, f0); return k.v; }
        // (so many beats are left before the wall moves: the two at the end of the first rows chew on what comes down the crop in the meantime, as long as there is time for it)
        let time = self.until_the_stroke(g, s).is_none_or(|n| n > 44.0);
        match post.make {
            // ================================================ in at the front
            "porter" | "magpie" | "rattle" | "locks" => {
                let i = ROW.iter().position(|r| *r == post.id).unwrap_or(0);
                let Some(t) = k.at(0, |_| true) else { return k.v };
                let d = k.d(t).clone();
                if !d.goes_through_the_row() { k.lets_by(t, a0); return k.v; }
                let n = if d.errand == Errand::Owner { 0 } else { d.pockets[..=i].iter().map(|n| *n as usize).sum::<usize>().min(station::THINGS) };
                let to = [(a0, 1), (g.find_way(TRAY), n)];
                let some = |w: f32| if n == 0 { 0.3 } else { w };
                let list: &[(&'static str, f32)] = match post.id {
                    "porter" => &[("one", 1.0), ("all", 0.5), ("hold", 0.5 * b(d.on)), ("carry", 0.3 * b(d.on && d.has & 0b1100 == 0b1100))],
                    "magpie" => &[("eye", 1.0), ("magnet", 0.7), ("last", 0.5), ("dear", if d.on && n > 1 { 0.3 } else { 0.0 })],
                    "rattle" => &[("softly", 1.0), ("quiet", 0.7), ("blow", 0.5), ("note", 0.4), ("listen", b(n == 0))],
                    _ => &[("keys", 1.0), ("ear", 0.7), ("bar", 0.5), ("looked", 0.4 * b(d.on))],
                };
                for (o, w) in list { k.add(o, some(*w) * b(*w > 0.0), &[t], &to); }
                if hand { for o in ["back", "nest", "listen", "shut"] { if !k.v.iter().any(|v| v.option == o) { k.add(o, 0.01, &[t], &[(a0, 1)]); } } }
            }
            "broker" => self.what_the_broker_does(&mut k, hand),
            "receive" => if let Some(t) = k.at(0, |_| true) {
                let d = k.d(t).clone();
                // (an arm that somebody has brought in a bag goes on through a flap behind it)
                if d.what == What::Limb { k.lets_by(t, a2); return k.v; }
                k.add("floor", if d.big() { 4.0 } else { 0.0 }, &[t], &[(a0, 1)]);
                k.add("walk", 1.2 * b(d.walks && d.on && !d.big()), &[t], &[(a0, 1)]);
                k.add("lay", b(!d.big()), &[t], &[(a0, 1)]);
            },
            "hang" if post.id == "hang.b" => if let Some(t) = k.at(1, framed) {
                // (down on their feet again, and over to the Store; or into the arms of whoever has come for them)
                let front = k.d(t).errand == Errand::Owner;
                if self.flow.kept(s).count() < post.keeps as usize { if let Some(o) = k.add("down", 3.0, &[t], &[(a2, !front as usize)]) { o.kind = if front { 1 } else { 2 }; } }
            },
            "hang" => {
                // (over the deck as well somebody may come who has been come for; and whoever hangs there for no reason goes round again)
                if let Some(t) = k.at(1, framed) {
                    let front = k.d(t).errand == Errand::Owner;
                    if !is_had_back(k.d(t)) { k.lets_by(t, f0); } else if let Some(o) = k.add("down", 3.0, &[t], &[]) { o.kind = if front { 1 } else { 2 }; }
                    if !k.v.is_empty() { return k.v; }
                }
                let Some(t) = k.at(0, any) else { return k.v };
                let Some((_, f)) = self.kept(g, post.id).into_iter().find(|f| self.flow.tok(f.1).c.slip().what == What::Frame) else { return k.v };
                // (nobody is hung up for whom there is no place on the ring; and nobody whose light has not been reckoned with)
                if g.gears.as_deref().is_some_and(|q| q.ring("ring7").is_some_and(|r| self.flow.is_full(q, r))) || self.hung() >= SHUT + 6 { return k.v; }
                let d = k.d(t).clone();
                let arms = d.has & 0b1100 == 0b1100;
                k.add("upright", b(arms), &[t], &[(f0, 1)]);
                k.add("narrow", (0.35 + 0.8 * b(!d.some)) * b(arms), &[t], &[(f0, 1)]);
                k.add("basket", b(!arms), &[t], &[(f0, 1)]);
                for o in &mut k.v { o.things = vec![(ASIDE, f)]; }
            }
            // ================================================ Receiving
            "strip" => if let Some(t) = on { for (o, w, n) in [("list", 1.0, 3), ("sack", 0.6, 1), ("search", 0.5, 3), ("keep", 0.3, 3)] { k.add(o, w, &[t], &[(f0, 1), (a1, n)]); } },
            "sorter" => if let Some(t) = on {
                let d = k.d(t).clone();
                let new = d.letter == Letter::None;
                k.add("full", if new { 1.2 } else { 0.1 }, &[t], &[(f0, 1)]);
                k.add("glance", if new { 0.45 } else { 1.2 }, &[t], &[(f0, 1)]);
                k.add("wanted", 0.25 * b(new && d.limbs() > 0) + b(d.letter == Letter::M), &[t], &[(f0, 1)]);
                k.add("plead", if new { 0.12 } else { 0.6 } * b(d.some && d.on && d.once & once::PLEADED == 0), &[t], &[(f0, 1)]);
            },
            "gills" => if let Some(t) = on {
                if k.d(t).letter == Letter::W || k.d(t).errand == Errand::Store { k.add("polish", 1.0, &[t], &[(f0, 1)]); return k.v; }
                let soil = k.d(t).soil;
                k.add("rinse", 1.0, &[t], &[(f0, 1)]);
                k.add("lye", if soil >= 9 { 1.5 } else { 0.25 }, &[t], &[(f0, 1)]);
            },
            "interview" => if let Some(t) = on { for (o, w) in [("particulars", 1.0), ("else", 0.8), ("skills", 0.4), ("sane", 0.6), ("statement", 0.6)] { k.add(o, w, &[t], &[(f0, 1)]); } },
            // ================================================ the left wall
            "undoer" => if let Some(t) = on {
                let d = k.d(t).clone();
                if d.limbs() == 0 { k.lets_by(t, f0); return k.v; }
                // (each limb as it will be when it is off: so many of them go over the hall)
                let good = Part::LIMBS.iter().filter(|p| d.has & p.bit() != 0 && self.is_a_good_arm(&Docket { what: What::Limb, has: p.bit(), grade: d.grade.saturating_sub(1), lot: d.lot, ..Docket::default() })).count();
                let late = self.until_the_stroke(g, s).is_some_and(|n| n < 100.0);
                for (o, w) in [("whole", b(!late)), ("quick", if late { 4.0 } else { 0.25 }), ("asleep", 0.2 * b(d.some && !late)), ("drawing", 0.4 * b(d.some && !late))] { k.add(o, w, &[t], &[(f0, 1), (a1, good), (a2, d.limbs() as usize - good)]); }
            },
            "pull" => if let Some(t) = on {
                let n = k.d(t).limbs() as usize;
                if n == 0 { k.lets_by(t, f0); return k.v; }
                for (o, w) in [("four", 1.0), ("turns", 0.7), ("stretch", 0.5), ("bet", 0.4), ("bolts", 0.15)] { k.add(o, w, &[t], &[(f0, 1), (a1, n)]); }
            },
            "header" => if let Some(t) = on {
                if k.d(t).what == What::Trunk { k.lets_by(t, f0); return k.v; }
                for (o, w) in [("clean", 1.0), ("ring", 0.6), ("blade", 0.6), ("draw", 0.25)] { k.add(o, w, &[t], &[(f0, 1), (c1, 1)]); }
            },
            "drain" => if let Some(t) = on { let up = k.d(t).some && k.d(t).on; for (o, w) in [("oil", 1.0), ("low", 0.5 * b(up)), ("dry", 0.5)] { k.add(o, w, &[t], &[(f0, 1)]); } },
            "lamps" => if let Some(t) = on { for (o, w) in [("cell", 1.0), ("slow", 0.5), ("hall", 0.5)] { k.add(o, w, &[t], &[(f0, 1)]); } },
            "unwind" => if let Some(t) = on {
                let d = k.d(t).clone();
                let up = d.some && d.on;
                // (the last of the rows blows the coils of all of them through the pipe, and the fourth the cells)
                let blows = a1.is_some_and(|w| self.flow.room(g, w)) && self.board.as_ref().is_some_and(|x| if post.id == "unwind.c" { x.coils >= 8_000 } else { x.cells >= 6_000 });
                for (o, w) in [("hands", 0.7 * b(d.has & 0b111100 != 0)), ("all", 1.0), ("still", 0.5 * b(up)), ("numb", 0.15 * b(up))] { k.add(o, w, &[t], &[(f0, 1), (a1, blows as usize)]); }
            },
            "jaws" | "shredder" => {
                let teeth = post.make == "jaws";
                if let Some(t) = on {
                    let d = k.d(t).clone();
                    if d.what == What::Body { k.add(if teeth { "first" } else { "head" }, 1.0, &[t], &[(f0, 1), (a1, 1)]); return k.v; }
                    k.add(if teeth { "chew" } else { "feet" }, 1.0, &[t], &[(f0, 1), (a1, 1)]);
                    return k.v;
                }
                if let Some(t) = k.at(1, any).filter(|_| time) { let alone = !matches!(k.d(t).what, What::Limb | What::Cube | What::Load); k.add(match (teeth, alone) { (true, true) => "first", (true, _) => "feed", (_, true) => "head", _ => "load" }, 1.0, &[t], &[(a1, 1)]); }
            }
            // (they hold somebody back for a minute, no longer, until their own head comes over the fire; and whoever has none on the river is let go)
            "two" => if let Some(t) = on {
                let much = self.head_is_over(g, k.d(t).lot).filter(|s| *s <= 60.0).map(|s| s / 60.0);
                if let Some(o) = k.add(if much.is_some() { "hold" } else { "let" }, 1.0, &[t], &[(f0, 1)]) { o.much = much; }
            },
            // ---- in the round window: somebody for a day, there and back once in every bar
            "regulator" => {
                if let Some(t) = self.flow.kept(s).next().map(|x| x.1.id) {
                    if k.d(t).what == What::Frame { k.lets_by(t, f0); return k.v; }
                    if self.flow.now >= k.d(t).looked + 2_400_000 { k.add("off", 1.0, &[t], &[(f0, 1)]); }
                    if k.v.is_empty() { k.add("beat", 1.0, &[t], &[]); }
                } else if let Some(t) = on { k.add("on", 1.0, &[t], &[]); } else if hand { k.add("motor", 1.0, &[], &[]); }
            }
            "points" => if let Some(p) = self.board.as_ref().and_then(|b| b.levers.first().copied()) { if let Some(o) = k.add("call", 1.0, &[], &[]) { o.place = p; } },
            // ================================================ heads, past whoever wants to look at them
            "headline" => {
                let mut v = self.kept(g, "headline");
                let off = v.iter().any(|x| x.0 == 7);
                if let Some(t) = k.at(0, head).filter(|_| v.iter().all(|x| x.0 != 0)) { v.push((0, t)); }
                if v.is_empty() { return k.v; }
                v.sort_unstable();
                let toks: Vec<Tok> = v.iter().map(|x| x.1).collect();
                let many = v.iter().fold(0, |m, x| m | 1 << x.0);
                let step = (self.steps % 8) as u8;
                for (o, w) in [("round", 1.0), ("rinse", 0.12), ("express", 0.12 + 0.5 * b(v.len() > 5)), ("again", 0.04)] { if let Some(o) = k.add(o, w, &toks, &[(c0, off as usize)]) { (o.many, o.kind) = (many, step); } }
            }
            "exam" => if let Some(t) = k.at(0, head) {
                // (which of the five lamps is lit when it is over: where they will go)
                let lamp = match k.d(t).errand { Errand::Graft => 1, Errand::Copy => 3, _ if self.dice(k.d(t).lot as u64, 0x31) < 0.6 => 2, _ => 0 };
                for (o, w) in [("sight", 1.0), ("voice", 0.5), ("past", 0.7), ("price", 0.5)] { if let Some(o) = k.add(o, w, &[t], &[(c0, 1)]) { o.kind = lamp; } }
            },
            "wipe" => if let Some(t) = k.at(0, head) { for (o, w) in [("days", 1.0), ("name", 0.5), ("trade", 0.45), ("all", 0.35), ("show", 0.15)] { k.add(o, w, &[t], &[(c0, 1)]); } },
            "quiet" => if let Some(t) = k.at(0, head) {
                let up = k.d(t).on;
                k.add("wake", b(!up), &[t], &[(c0, 1)]);
                k.add("tell", 0.3 * b(!up), &[t], &[(c0, 1)]);
                for (o, w) in [("sleep", 1.0), ("key", 0.6), ("doze", 0.2)] { k.add(o, w * b(up), &[t], &[(c0, 1)]); }
            },
            "copyist" => if let Some(t) = k.at(0, head) {
                let how = k.d(t).how.clone();
                let o = station::by_id("copyist").and_then(|m| m.options.iter().find(|o| o.id == how).or(m.options.first())).map(|o| o.id);
                if let Some(o) = o { let moved = o == "moved"; k.add(o, 1.0, &[t], &[(c0, if moved { 1 } else { 2 }), (a1, moved as usize)]); }
            },
            "graft" if post.id == "graft.b" => if let Some(t) = k.at(0, head) {
                let how = k.d(t).how.clone();
                if how == "works" { k.add("works", 1.0, &[t], &[]); } else if how == "out" { k.add("out", 1.0, &[t], &[(c0, 1)]); } else { for (o, w) in [("pot", 1.0), ("two", 0.12)] { if how.is_empty() || how == o { k.add(o, w, &[t], &[(a1, 1)]); } } }
            },
            "old" => {
                // (all four eyes of fire go wide, and she is tapped; and whoever comes to the slot in the meantime waits)
                let iron = self.kept(g, "old");
                if self.board.as_ref().is_some_and(|x| x.tapped > 0) && !iron.is_empty() {
                    let v: Vec<Option<Tr>> = self.ways_with(g, s, 0, Car::Any).map(Some).collect();
                    let two = v.iter().map(|t| (*t, 1)).chain([(a1, 1)]).collect::<Vec<_>>();
                    if let Some(o) = k.add("tap", 5.0, &[], &two) { o.things = iron.iter().take(48).enumerate().map(|(i, t)| (ASIDE + i as u8, t.1)).collect(); }
                    if !k.v.is_empty() { return k.v; }
                }
                if let Some(t) = k.at(0, head).filter(|_| iron.len() < post.keeps as usize) { k.add("slot", 1.0, &[t], &[]); }
            }
            "hat" => if let Some(t) = on { k.add("lid", 1.0, &[t], &[(f0, 1)]); },
            // ================================================ the floor: pressed, flat, in sand
            "tower" => {
                let west = post.id == "press.w";
                if let Some(t) = on { k.add(if west { "brick" } else { "bar" }, 1.0, &[t], &[(f0, 1), (a1, 1)]); if !k.v.is_empty() { return k.v; } }
                // (what is left of those who have become something comes down behind Tuesday, and is made one with the next bar)
                let q = k.queue(1, any);
                if q.len() >= 4 || q.first().is_some_and(|t| k.d(*t).looked + 240_000 < self.flow.now) { k.add("rest", 1.0, &q[..q.len().min(4)], &[(a1, 1)]); }
            }
            "stand" => if let Some(t) = k.at(0, any) { k.add("roll", 1.0, &[t], &[(a0, 1)]); },
            "cuber" => {
                if let Some(t) = on {
                    let d = k.d(t).clone();
                    for (o, w) in [("cube", 1.0), ("slow", 1.2 * b(d.some && d.on)), ("twice", 0.6), ("blind", 0.3 * b(d.some))] { k.add(o, w, &[t], &[(f0, 1), (a1, 1)]); }
                    if !k.v.is_empty() { return k.v; }
                }
                let q = k.queue(1, any);
                let alone = |d: &Docket| d.some || matches!(d.what, What::Cube | What::Load);
                if let Some(first) = q.first().copied() {
                    if alone(k.d(first)) { k.add("cube", 1.0, &[first], &[(a1, 1)]); return k.v; }
                    let v: Vec<Tok> = q.iter().copied().take_while(|t| !alone(k.d(*t))).take(5).collect();
                    if v.len() >= 3 || k.d(first).looked + 60_000 < self.flow.now { k.add("bits", 1.0, &v, &[(a1, 1)]); }
                }
            }
            "mangle" => {
                if let Some(t) = on { k.add("thrice", 1.0, &[t], &[(f0, 1), (a1, 1)]); if !k.v.is_empty() { return k.v; } }
                let q = k.queue(1, any);
                if q.len() >= 3 || q.first().is_some_and(|t| k.d(*t).looked + 150_000 < self.flow.now) { k.add("limbs", 1.0, &q[..3.min(q.len())], &[(a1, 1)]); }
            }
            "book" => {
                let hot = k.at(1, any);
                if let Some(t) = on {
                    let d = k.d(t).clone();
                    let Some(m) = hot else {
                        // (there is nothing to be poured, and they have stood there for ten minutes: they go round again)
                        if d.looked + 600_000 < self.flow.now { k.lets_by(t, f0); }
                        return k.v;
                    };
                    for (o, w) in [("likeness", b(d.limbs() >= 3)), ("bust", 0.3 + b(d.limbs() < 3))] { if let Some(o) = k.add(o, w, &[t], &[(f0, 1), (a1, 1)]) { o.things = vec![(ASIDE, m)]; } }
                    return k.v;
                }
                let wanted = self.flow.toks.iter().any(|t| t.to == Some(s) && t.c.slip().framed);
                // (nobody is on their way: then a new body is cast in the sand, for whoever is to have one)
                if let Some(m) = hot.filter(|_| !wanted) { k.add("iron", 1.0, &[m], &[(a1, 1)]); }
            }
            // ================================================ limbs, and the crop
            "scullery" => if let Some(t) = k.at(0, any) {
                let soil = k.d(t).soil;
                // (the first washes for the Store, the second what goes into the crop anyway, and the third the hands that have come over the hall)
                let out = a0.or(a1);
                for (o, w) in [("wash", 1.0), ("boil", if soil >= 7 { 1.2 } else { 0.1 }), ("gloss", if post.id == "scullery.a" { 0.4 } else { 0.0 }), ("paint", 0.06 * b(post.id != "scullery.b"))] { if let Some(o) = k.add(o, w, &[t], &[(out, 1)]) { o.kind = (post.id != "scullery.a") as u8; } }
            },
            "hopper" => {
                let v = self.kept(g, post.id);
                let Some((n, t)) = v.first().copied() else { return k.v };
                if let Some(o) = k.add("gulp", 1.0, &[t], &[(a0, 1)]) { o.place = n as u8; }
                let same: Vec<Tok> = v.iter().map(|x| x.1).filter(|x| { let e = k.d(*x); !e.some && matches!(e.what, What::Limb | What::Load) && self.flow.tok(*x).to.is_none() }).take(4).collect();
                if same.len() > 1 && same[0] == t { if let Some(o) = k.add("bolt", 0.3 + 1.2 * b(v.len() > 14), &same, &[(a0, same.len())]) { o.place = n as u8; } }
                if v.len() > 4 && (hand || self.dice(self.flow.now / 5000, 0x58) < 0.008) { k.add("cough", 3.0, &[], &[]); }
                if v.iter().any(|x| k.d(x.1).some) && (hand || self.dice(self.flow.now / 5000, 0x59) < 0.010) { k.add("hold", 3.0, &[], &[]); }
                self.lies_there(&mut k.v, s);
            }
            "magnet" => {
                let v = self.kept(g, "magnet");
                if v.len() >= 2 || v.first().is_some_and(|x| k.d(x.1).looked + 200_000 < self.flow.now) {
                    let q: Vec<Tok> = v.iter().map(|x| x.1).filter(|t| !k.d(*t).some).take(2).collect();
                    if let Some(o) = k.add("grab", 1.0, &q, &[(a0, q.len())]) { o.place = v[0].0 as u8; }
                }
                if hand || k.v.is_empty() && self.dice(self.flow.now / 5000, 0x54) < 0.05 { for (o, w) in [("sweep", 1.0), ("shake", 0.4)] { k.add(o, w, &[], &[]); } }
            }
            // ================================================ the fires
            "furnace" => self.what_a_fire_does(&mut k, hand),
            "ladle" => if let Some(t) = k.at(0, any) {
                // (the first of the two has a thread to the book, for whoever is to be cast there; and for the bodies out of the sand)
                let book = a1.is_some_and(|w| self.flow.lanes[w as usize].q.is_empty() && self.flow.room(g, w)) && (hand || self.flow.toks.iter().any(|t| t.to == g.find("book") && t.c.slip().framed) || self.bound(g.st("last.d"), |_| true) + self.flow.toks.iter().filter(|t| t.c.slip().how == "blank").count() < 3);
                if book { if let Some(o) = k.add("likeness", 3.0, &[t], &[(a1, 1)]) { o.kind = 1; } }
                if hand || k.v.is_empty() { for (o, w) in [("pour", 1.0), ("over", 0.3)] { k.add(o, w, &[t], &[(a0, 1)]); } }
                if hand || k.v.is_empty() && k.d(t).looked + 300_000 < self.flow.now { if let Some(o) = k.add("dump", 1.0, &[t], &[]) { o.kind = 2; } }
            },
            "cast" => if let Some(t) = k.at(0, any) { for (o, w, n) in [("pigs", 1.0, 3), ("hooks", 0.35, 2), ("blanks", 0.25, 3)] { k.add(o, w, &[t], &[(a0, n), (a1, 1)]); } k.add("weights", 0.2, &[t], &[(a0, 4)]); },
            "forge" => if let Some(t) = k.at(0, any) { if post.id == "forge.a" { k.add("hook", 1.0, &[t], &[(a0, 1)]); } else if let Some(o) = k.add("plate", 1.0, &[t], &[(a1, 1)]) { o.kind = 1; } },
            // ================================================ the Knife Edge
            "usher" if post.id == "usher.c" => {
                // (whoever comes along the Edge goes past; and whoever has thought better of being something is asked to get up)
                if let Some(t) = k.at(0, table) { k.lets_by(t, t0); return k.v; }
                if let Some(t) = k.at(0, framed) { k.lets_by(t, f0); return k.v; }
                if let Some(t) = k.at(1, |d| d.what == What::Work && d.errand == Errand::Again) { k.add("again", 1.0, &[t], &[(t0, 1), (a1, 1)]); }
            }
            "usher" => {
                if self.flow.kept(s).next().is_some() { return k.v; }
                if let Some(t) = k.at(0, table) { k.lets_by(t, t0); return k.v; }
                let Some(t) = on else { return k.v };
                // (somebody has come for them while they were on their way out over the fires: up with the frame, and over the deck to the counter)
                if is_had_back(k.d(t)) { k.lets_by(t, f1); return k.v; }
                // (the second one stands ready, with a table, and nobody is on the way there: then whoever is new goes on to it, and the first is free for the next)
                let next = g.st("usher.b");
                let ready = post.id == "usher.a" && self.flow.runs(g, next as usize) && self.flow.posts[next as usize].run.is_none() && self.flow.kept(next).next().is_none() && self.on(g, "edge.1") == 0 && g.find_way("cradle.e").is_some_and(|w| self.flow.first(g, w).is_some());
                if ready || k.d(t).letter != Letter::M { k.lets_by(t, f0); return k.v; }
                let Some(c) = k.at(1, |d| d.what == What::Table) else { return k.v };
                let up = f1;
                for (o, w) in [("sit", 1.0), ("slow", 0.35 * b(self.d_order(t) == 0)), ("asleep", 0.15), ("brisk", 0.12)] { if let Some(o) = k.add(o, w, &[t], &[(up, 1)]) { o.things = vec![(ASIDE, c)]; } }
            }
            // ================================================ the roads, and the proving floor
            _ if table_make(post.make) => self.what_a_box_does(&mut k, t0, c0, c2, [a1, a2]),
            "pickup" => {
                // (`many`, as the machine has it: 1, it comes in off the table and goes behind its door; 2, it goes round once more, on an empty one)
                let what = |t: Tok| Made::by_id(&self.flow.tok(t).c.slip().how);
                if let Some(t) = k.at(0, |d| d.what == What::Work) {
                    let (m, door) = (what(t), self.a_door_for(s, what(t), k.d(t).order != 0));
                    if self.things_at_pickup(g) < 64 { if let Some(o) = k.add("show", 1.0, &[t], &[(t0, 1)]) { (o.kind, o.place, o.many) = (m.map_or(0, |m| m.kind()), door as u8, 1); } }
                    return k.v;
                }
                let round = self.goes_back(g).map(|x| (x, what(x).map_or(0, |m| m.kind()), match self.flow.tok(x).at { Where::Kept(_, n) => n as u8, _ => 0 }));
                if let Some(t) = k.at(0, |d| d.what == What::Table) {
                    if let Some((x, kind, place)) = round { if let Some(o) = k.add("show", 1.0, &[t], &[(t0, 1)]) { (o.kind, o.place, o.many, o.things) = (kind, place, 2, vec![(ASIDE, x)]); } return k.v; }
                    // (there are enough of them on the ring: it stands behind the doors)
                    k.add("show", 0.5, &[t], &[]);
                    return k.v;
                }
                // (there was no room on the ring for a table at which somebody sits: it goes out before any that is empty)
                if let Some((_, t)) = self.kept(g, "pickup").into_iter().find(|x| k.d(x.1).what == What::Work) { k.lets_by(t, t0); return k.v; }
                // ---- and out again, one by one, when there are few on the ring, or something is to go back on it
                let parked = self.kept(g, "pickup").into_iter().map(|x| x.1).find(|t| k.d(*t).what == What::Table);
                if let Some(t) = parked.filter(|_| round.is_some() || self.on_ring_0(g) < 22) {
                    if let Some(o) = k.add("show", 1.0, &[t], &[(t0, 1)]) { if let Some((x, kind, place)) = round { (o.kind, o.place, o.many, o.things) = (kind, place, 2, vec![(ASIDE, x)]); } }
                }
            }
            "rebuild" => {
                let (h, t) = (k.at(0, |d| head(d) && d.errand == Errand::Rebuild), k.at(1, framed));
                if let (Some(h), Some(t)) = (h, t) {
                    let limbs: Vec<(u8, Tok)> = k.queue(2, any).into_iter().take(4).enumerate().map(|(i, t)| (i as u8, t)).collect();
                    let f2 = k.out(2, Car::Frame);
                    if let Some(o) = k.add("odd", 1.0, &[h], &[(f2, 1)]) { o.things = limbs; o.things.push((4, t)); }
                } else if let Some(t) = t.filter(|t| k.d(*t).errand != Errand::Rebuild) { let f2 = k.out(2, Car::Frame); k.lets_by(t, f2); }
            }
            _ => {}
        }
        k.v
    }
    /// In how many seconds somebody's head comes over the slot, if it rides on the river or up to it.
    fn head_is_over(&self, g: &Graph, lot: u32) -> Option<f32> {
        let t = self.flow.toks.iter().find(|t| { let d = t.c.slip(); d.what == What::Head && d.lot == lot && matches!(t.at, Where::On(_)) })?;
        let ((w, um), old) = (self.flow.along(t.id)?, g.st("old"));
        let far = (g.ways[w as usize].um - um) as u64 + g.far(w, old)?;
        let slot = g.ways[g.tr("slot") as usize].um as u64;
        Some(far.saturating_sub(slot) as f32 / 1000.0 / g.ways[g.tr("river.slot") as usize].mm_s as f32)
    }
    fn d_order(&self, t: Tok) -> u32 {
        self.flow.tok(t).c.slip().order
    }
    fn things_at_pickup(&self, g: &Graph) -> usize {
        self.flow.kept(g.st("pickup")).filter(|k| k.1.c.slip().what != What::Table).count()
    }
    /// The broker at the end of the belt behind the row: the same as in a town, but that what he keeps goes up on the wire.
    fn what_the_broker_does(&self, k: &mut Desk<C>, hand: bool) {
        use crate::works::out;
        let q = k.queue(1, |_| true);
        let Some(first) = q.first().copied() else { return };
        let lot = k.d(first).lot;
        let tray = k.g.tr(TRAY);
        let end = k.g.ways[tray as usize].um;
        let near = |t: Tok| self.flow.along(t).is_some_and(|a| a.1 + k.g.ways[tray as usize].pitch * station::THINGS as Um + 100_000 >= end);
        let (wire, hall) = (k.g.tr("wire.broker"), k.g.tr("broker.head"));
        let (mut v, mut owes): (Vec<Tok>, [usize; 2]) = (vec![], [0; 2]);
        let mut full = self.flow.kept(k.s).count();
        for t in q.into_iter().take_while(|t| k.d(*t).lot == lot && near(*t)).take(station::THINGS) {
            let to = self.sends_off_in_a_great_one(k.g, k.s, t, owes, full);
            if to == 0 { break; }
            full += (to == out::CRATE) as usize;
            match to { out::STORE => owes[0] += 1, out::HALL => owes[1] += 1, _ => {} }
            v.push(t);
        }
        if v.is_empty() { return; }
        let ways = [(Some(wire), owes[0]), (Some(hall), owes[1])];
        let heap = self.flow.lanes[tray as usize].q.len() > 14;
        for (o, w) in [("piece", if heap { 0.3 } else { 1.0 }), ("heap", if heap { 3.0 } else { 0.4 } * b(v.len() > 1)), ("aloud", 0.35), ("whose", 0.25)] { if let Some(o) = k.add(o, w, &[], &ways) { o.things = v.iter().enumerate().map(|(i, t)| (i as u8, *t)).collect(); } }
        let _ = hand;
    }
    /// Where he sends something: up the wire, or, if it is somebody, on to the river; so many are to go by each already.
    pub(crate) fn sends_off_in_a_great_one(&self, g: &Graph, s: St, t: Tok, owes: [usize; 2], crate_: usize) -> u8 {
        use crate::works::out;
        let free = |w: &str| self.flow.space(g, g.tr(w)) > owes[(w == "broker.head") as usize];
        let d = self.flow.tok(t).c.slip();
        match if d.goes == 0 { out::STORE } else { d.goes } {
            out::HALL => if free("broker.head") { out::HALL } else { 0 },
            out::STORE => if free("wire.broker") { out::STORE } else { 0 },
            out::CRATE => if crate_ < g.posts[s as usize].keeps as usize { out::CRATE } else if free("wire.broker") { out::STORE } else { 0 },
            x => x,
        }
    }
    /// The two fires at the end of the hall: somebody by the door of the first, everything else by the bell; and when there is enough in it, it is tapped.
    fn what_a_fire_does(&self, k: &mut Desk<C>, hand: bool) {
        let post = &k.g.posts[k.s as usize];
        let bath = self.kept(k.g, post.id);
        let kg: u32 = bath.iter().map(|x| k.d(x.1).grams / 1000).sum();
        let space = (post.keeps as usize).saturating_sub(bath.len());
        let pour = k.out(0, Car::Any);
        if kg >= 240 || bath.len() + 4 >= post.keeps as usize || !bath.is_empty() && bath.iter().all(|x| k.d(x.1).looked + 600_000 < self.flow.now) {
            if let Some(o) = k.add("tap", 1.0, &[], &[(pour, 1)]) { o.things = bath.iter().enumerate().map(|(i, t)| (ASIDE + i as u8, t.1)).collect(); }
            if !k.v.is_empty() { return; }
        }
        if space == 0 { return; }
        if let Some(t) = k.at(0, |d| d.framed) {
            let d = k.d(t).clone();
            let home = k.out(2, Car::Frame);
            k.add("door", 1.0, &[t], &[(home, 1)]);
            if !k.v.is_empty() || d.some { return; }
        }
        // (somebody who has come down the flue, and was not to: they go by the door as well)
        if let Some(t) = k.at(1, |d| d.some) { k.add("door", 1.0, &[t], &[]); if !k.v.is_empty() { return; } }
        let mut q: Vec<Tok> = k.queue(1, |d| !d.some && d.what != What::Head);
        q.truncate(6.min(space));
        if q.len() >= 3 || q.iter().any(|t| k.d(*t).looked + 45_000 < self.flow.now) { k.add("bell", 1.0, &q, &[]); } else if hand || self.dice(self.flow.now / 5000, 0x55) < 0.02 { k.add("bank", 1.0, &[], &[]); }
    }
    /// A box on a road, or a place on the proving floor, with a table before it.
    fn what_a_box_does(&self, k: &mut Desk<C>, t0: Option<Tr>, c0: Option<Tr>, c2: Option<Tr>, [a1, a2]: [Option<Tr>; 2]) {
        let Some(t) = k.at(0, |d| matches!(d.what, What::Table | What::Work)) else {
            // (whoever has come over the gallery for a table that has gone by meanwhile rides on after ten minutes)
            if let Some(h) = k.at(0, |d| d.what == What::Head && d.looked + 600_000 < self.flow.now).filter(|_| self.until_the_stroke(k.g, k.s).is_some_and(|n| n > 12.0)) { k.lets_by(h, c0); }
            return;
        };
        let d = k.d(t).clone();
        let post = &k.g.posts[k.s as usize];
        let Some(m) = Made::by_id(&d.how).filter(|_| d.what == What::Work) else { k.lets_by(t, t0); return };
        let Some((_, stop)) = roads::stop_of(post.id) else {
            // ================ on 0: it is tried out, and signed; or told back out of the brass
            let Some((make, o)) = self.is_proved_at(&d) else { k.lets_by(t, t0); return };
            if make != post.make { k.lets_by(t, t0); return; }
            if o == BY { k.add(BY, 1.0, &[t], &[(t0, 1), (c2, 1)]); return; }
            // (what has nobody in it and nobody has ordered is through when it has been tried: out to the lorry)
            let last = (d.at as usize + 1) == m.stops.len() + m.floor.len() && !m.awake() && d.order == 0;
            let told = post.make == "crossing";
            // (`many`: nobody is in it, and nobody has ordered it: it goes by the belt behind)
            if let Some(x) = k.add(o, 1.0, &[t], &[(t0, 1), (a1, if last { m.things as usize } else { 0 }), (c2, (told && d.some) as usize)]) { if last { x.many = 64; } }
            return;
        };
        let last = stop as usize + 1 == m.stops.len();
        let o = m.stops[stop as usize];
        // (whatever lies there, and does not hang in a frame or stand on a table; a head that nobody is any more is a thing like others)
        let any = |d: &Docket| !d.framed && !matches!(d.what, What::Frame | What::Table | What::Work);
        // ---- what comes in at the flap behind the machine: an arm that is nobody's, a coat; a trunk, a body; and a head off the river
        let mut things: Vec<Tok> = vec![];
        let ordered = d.letter == Letter::M;
        if m.hands() == Some(post.id) && (!ordered || d.has & 0b1100 == 0) { things.extend(k.queue(1, any).into_iter().take(if d.order != 0 { 1 } else { m.things as usize })); }
        if !o.is_empty() {
            if post.make == "last" && o == "blank" || post.make == "husk" && !ordered { things.extend(k.at(2, any)); }
            if post.id == "saddler.b" && o == "canopy" { things.extend(k.at(1, any)); }
        }
        let sits = !o.is_empty() && m.awake() && !d.some && here_sits(post.make, o);
        if sits { match k.at(0, |d| d.what == What::Head) { Some(h) => things.push(h), None => { k.lets_by(t, t0); return } } }
        things.sort_unstable();
        things.dedup();
        // ---- what goes out behind it: a head that is empty now; one that has looked on and is not asked any more; and, at the end of the road, what is left on the chair
        let blank = post.make == "crossing" && !o.is_empty() && m.within == Within::Brass;
        // (as long as something more has been ordered of her she is asked for that as well, and what sits on the chair stays there)
        let wanted = !d.more.is_empty();
        let gets_off = m.within == Within::Nobody && d.some && !wanted && gets_off_at(post.id, m.id);
        let rest = last && d.grams > 0 && !wanted;
        // (the Glovers make two at a time of whatever the house makes for itself; what somebody has ordered lies there alone)
        let two = m.things > 1 && d.order == 0;
        let owes = [(t0, 1), (a1, rest as usize), (a2, blank as usize), (if post.make == "crossing" { c0 } else { c2 }, gets_off as usize)];
        if o.is_empty() && !gets_off && !rest && things.is_empty() { k.lets_by(t, t0); return; }
        let slot = k.add(if o.is_empty() { BY } else { o }, 1.0, &[t], &owes);
        if let Some(x) = slot {
            x.things = things.iter().enumerate().map(|(i, t)| (ASIDE + i as u8, *t)).collect();
            let (right, left) = (Part::ArmR.bit() & d.has != 0, Part::ArmL.bit() & d.has != 0);
            for (is, bit) in [(gets_off, with::HEAD_OFF), (rest, with::REST_OFF), (sits, with::HEAD_ON), (blank, with::BLANK_OFF), (two, with::BOTH), (left && !right, with::LEFT)] { if is { x.many |= bit; } }
        }
        // (nothing can be done there just now, because something behind it is full: the others on the road do not wait for that)
        if k.v.is_empty() { k.lets_by(t, t0); }
    }
    /// Whoever lies in the crop while it swallows is told to the score.
    fn lies_there(&self, v: &mut [Offer], s: St) {
        let some = self.flow.kept(s).filter(|k| k.1.c.slip().some).fold(0u32, |m, (n, _)| m | 1 << n.min(23));
        for o in v { o.many = if o.toks.is_empty() { some } else { some | 1 << o.place.min(23) }; }
    }

    // ------------------------------------------------------------- a job

    /// Which way something leaves by: of those that are bespoken for it, those that are for its sort of carrier; and of those the one its deed names, if it is among them.
    pub(crate) fn way_out_of_a_great_one(&self, g: &Graph, s: St, id: Tok, n: Option<u8>) -> Option<Tr> {
        let d = self.flow.tok(id).c.slip();
        let c = car(d);
        let run = self.flow.posts[s as usize].run.as_ref()?;
        let list: Vec<Tr> = run.owes.iter().copied().filter(|t| { let w = &g.ways[*t as usize]; if c == Car::Any { w.car == Car::Any } else { w.car.takes(c) && w.car != Car::Any } }).collect();
        // (a head that has got a thing round it, or is empty, lies on a belt like anything else)
        if c == Car::Cup && matches!(g.posts[s as usize].make, "graft" | "copyist" | "hopper") {
            let belt = run.owes.iter().copied().find(|t| g.ways[*t as usize].car == Car::Any && n.is_none_or(|n| g.mouth(*t, s).0 >> n & 1 == 1));
            if let Some(t) = belt.filter(|_| list.is_empty() || n == Some(1)) { return Some(t); }
        }
        // (on a plate stands somebody, and on the belt behind the row lies what was theirs)
        let list: Vec<Tr> = if list.iter().any(|t| g.ways[*t as usize].kind == Kind::Plate) { list.into_iter().filter(|t| (g.ways[*t as usize].kind == Kind::Plate) == (d.what == What::Body)).collect() } else { list };
        let n = if g.posts[s as usize].make == "undoer" && d.what == What::Limb { Some(if self.is_a_good_arm(d) { 1 } else { 2 }) } else { n };
        list.iter().copied().find(|t| n.is_some_and(|n| g.mouth(*t, s).0 >> n & 1 == 1)).or(list.first().copied())
    }
    /// It leaves its station by such a way.
    pub(crate) fn leaves_a_great_one(&mut self, g: &Graph, s: St, id: Tok, n: Option<u8>, back: Um) -> Option<Tr> {
        let t = self.way_out_of_a_great_one(g, s, id, n)?;
        if !self.flow.emit_at(s, id, t, g.mouth(t, s).1.saturating_sub(back)) { return None; }
        self.done_with(g, s, id);
        // (whatever is on the way to a machine beside a belt stays bound for it)
        let to = match g.ways[t as usize].to { End::At(q) => Some(q), End::Node(_) => None };
        self.flow.tok_mut(id).to = to;
        Some(t)
    }
    /// An empty frame goes off by the way that is kept for it; if there is none it stays here.
    pub(crate) fn frame_goes_in_a_great_one(&mut self, g: &Graph, s: St) {
        let f = self.frame();
        self.flow.tok_mut(f).at = Where::Floor;
        let way = self.flow.posts[s as usize].run.as_ref().and_then(|r| r.owes.iter().copied().find(|t| matches!(g.ways[*t as usize].car, Car::Frame | Car::Both)));
        if !way.is_some_and(|t| self.flow.emit(s, f, t)) { self.keep(s, f, None); }
    }
    /// The n-th deed of a job, as far as the dockets show it.
    pub(crate) fn deed_in_a_great_one(&mut self, g: &Graph, s: St, option: &str, d: Deed, back: Um) -> Did {
        use crate::works::out;
        let post = &g.posts[s as usize];
        let Some(run) = &self.flow.posts[s as usize].run else { return Did::Nothing };
        let who = run.toks.first().copied().filter(|t| *t != 0);
        let work = who.is_some_and(|t| matches!(self.flow.tok(t).c.slip().what, What::Work | What::Table));
        let thing = |k: u8| run.things.iter().find(|t| t.0 == k).map(|t| t.1);
        match d {
            // (what is done to whoever sits at a table stays on it, all of it: that is for the books)
            _ if work => Did::Nothing,
            // (and whoever is turned round on the Edge goes across all of a piece: with the last beat of it there is a table with two of them on it)
            Deed::Off(..) if post.make == "usher" => Did::Nothing,
            Deed::Off(part, k) => match who.and_then(|w| self.comes_off(s, w, part, k)) { Some(is) => Did::Off { from: who.unwrap_or(0), part, is }, None => Did::Nothing },
            Deed::Out(k, n) if post.make == "broker" && !matches!(n, out::STORE | out::HALL) => thing(k).map_or(Did::Nothing, |it| Did::Put { it, out: n }),
            Deed::Out(k, n) => { if let Some(t) = thing(k) { self.leaves_a_great_one(g, s, t, Some(n), back); } Did::Nothing }
            Deed::Take(k) if ROW.contains(&post.id) => who.map_or(Did::Nothing, |from| Did::Took { from, k }),
            Deed::Fit(k) if ROW.contains(&post.id) => who.map_or(Did::Nothing, |to| Did::Gave { to, k }),
            Deed::Frame(_) => { if let Some(t) = who { self.unframes(g, s, t); } Did::Nothing }
            Deed::Pass(n) => {
                if let Some(t) = who {
                    if post.make == "hang" && option != "down" { self.frames_them(s, t); self.is_nobodys(t); }
                    let stays = matches!(post.make, "headline" | "weigh" | "cast" | "usher" | "pickup" | "old" | "rebuild");
                    if !stays { let at = self.leaves_a_great_one(g, s, t, Some(n), 0); if at.is_some() && post.make == "regulator" { self.flow.tok_mut(t).to = Some(g.st(ROWS[0].1[0])); } }
                }
                Did::Nothing
            }
            Deed::Crush(x) | Deed::Shred(x) | Deed::Melt(x) if x >= 0.999 => who.map_or(Did::Nothing, Did::Through),
            // (where one jaw has come down on the other, the lid is shut or the slot has let go: from that moment on it is iron)
            Deed::Serve(_) if matches!((post.make, option), ("tower", "brick" | "bar") | ("hat", "lid") | ("old", "slot")) => who.map_or(Did::Nothing, Did::Through),
            _ => Did::Nothing,
        }
    }
    /// A new docket for something that comes out of a machine there, with so much of the weight of what went in.
    fn comes_out(&mut self, g: &Graph, s: St, k: u8, d: Docket, n: u8) -> Option<Tok> {
        let now = self.flow.now;
        let t = self.made(s, k, Docket { since: now, looked: now, ..d });
        self.leaves_a_great_one(g, s, t, Some(n), 0).map(|_| t)
    }
    /// A job is over. Whoever and whatever is still in the station leaves it, stays in it, or is used up.
    pub(crate) fn over_in_a_great_one(&mut self, g: &Graph, s: St) -> Vec<Left<C>> {
        let mut out = vec![];
        let post = &g.posts[s as usize];
        let Some(run) = self.flow.posts[s as usize].run.clone() else { return out };
        let option = self.did_last(s).to_string();
        let now = self.flow.now;
        let there = |w: &Works<C>, t: Tok| t != 0 && w.flow.get(t).is_some_and(|x| x.at == Where::In(s));
        let mut first = run.toks.first().copied().filter(|t| there(self, *t));
        // (somebody has had them out of it: the frame in which they hung goes on empty, and nothing comes of the job)
        if let Some(t) = first.filter(|t| self.flow.tok(*t).c.slip().what == What::Frame) {
            if self.leaves_a_great_one(g, s, t, None, 0).is_none() { self.keep(s, t, None); }
            first = None;
        }
        match post.make {
            _ if option == BY && first.is_some_and(|t| { let d = self.flow.tok(t).c.slip(); d.framed && is_had_back(d) }) && g.gears.as_deref().is_some_and(|q| q.stands_in(s).is_some()) => if let Some(t) = first {
                self.unframes(g, s, t);
                let c = self.flow.gone(t);
                out.push(if c.slip().errand == Errand::Owner { Left::Front(c) } else { Left::Store(c) });
            },
            _ if option == BY && !matches!(post.make, "saddler" | "clasp" | "rasp" | "crossing" | "parlour") => { if let Some(t) = first { self.leaves_a_great_one(g, s, t, None, 0); } }
            "hang" if option != "down" => {
                if let Some(t) = first { self.frames_them(s, t); self.is_nobodys(t); }
            }
            "hang" => if let Some(t) = first {
                self.unframes(g, s, t);
                if self.flow.tok(t).c.slip().errand == Errand::Owner { let c = self.flow.gone(t); out.push(Left::Front(c)); } else if self.leaves_a_great_one(g, s, t, Some(2), 0).is_none() { let c = self.flow.gone(t); out.push(Left::Store(c)); }
            },
            "usher" if option == "again" => if let Some(t) = first {
                // (what she was goes over the edge behind; and she rides on at that same table)
                let x = self.flow.tok_mut(t).c.slip_mut();
                let had = (x.grams * 9 / 10).min(x.grams);
                (x.grams, x.errand, x.at) = (x.grams - had, Errand::None, 0);
                let lot = x.lot;
                self.comes_out(g, s, 230, Docket { what: What::Load, lot, grams: had, ..Docket::default() }, 1);
                self.leaves_a_great_one(g, s, t, Some(0), 0);
            },
            "usher" => if let Some(t) = first {
                // (she sits opposite herself: the frame goes up empty, and the table is hers from now on)
                self.unframes(g, s, t);
                for (_, c) in run.things.iter().copied() { if there(self, c) { let c = self.flow.gone(c); out.push(Left::Used(c)); } }
                self.done_with(g, s, t);
                let d = self.flow.tok_mut(t).c.slip_mut();
                (d.what, d.walks, d.begun, d.at, d.looked) = (What::Work, false, false, 0, now);
                d.rounds = 1;
                self.keep(s, t, Some(0));
            },
            "regulator" => if let Some(t) = first {
                if option == "on" { self.flow.tok_mut(t).c.slip_mut().looked = now; }
                if matches!(option.as_str(), "on" | "beat") || self.leaves_a_great_one(g, s, t, None, 0).is_none() { self.keep(s, t, None); }
            },
            "points" => { let b = self.boards(); if !b.levers.is_empty() { b.levers.remove(0); } }
            "headline" => self.round_goes(g, s, &run.toks, run.many),
            // (if they are not through with whoever was in there they are now: somebody has cut it short, and nobody comes out of there again)
            "old" if option == "slot" => if let Some(t) = first { if self.flow.tok(t).c.slip().what == What::Load { self.keep(s, t, None); } else { let c = self.flow.gone(t); out.push(Left::Used(c)); } },
            "old" => {
                let grams: u32 = run.things.iter().filter(|x| there(self, x.1)).map(|x| x.1).collect::<Vec<_>>().into_iter().map(|t| { let c = self.flow.gone(t); c.slip().grams }).sum();
                self.boards().tapped = 0;
                let share = grams * 2 / 5;
                for (k, n, w) in [(0u8, 0u8, "tap.a"), (1, 0, "tap.b")] { let t = self.made(s, k, Docket { what: What::Load, grams: share, since: now, looked: now, ..Docket::default() }); let _ = n; if !self.flow.emit(s, t, g.tr(w)) { let c = self.flow.gone(t); out.push(Left::Used(c)); } }
                if self.comes_out(g, s, 2, Docket { what: What::Load, grams: grams - 2 * share, how: "slag".into(), ..Docket::default() }, 1).is_none() { out.extend(self.used_up(s, 2)); }
            }
            "hat" => if let Some(t) = first {
                // (she falls down the throat of the old lady, all the way: what there is of them is in there from now on)
                self.unframes(g, s, t);
                let old = g.st("old");
                if self.flow.tok(t).c.slip().what == What::Load { self.keep(old, t, None); } else { let c = self.flow.gone(t); out.push(Left::Used(c)); }
            },
            "tower" if option == "rest" => {
                let mut v = run.toks.iter().copied().filter(|t| there(self, *t)).collect::<Vec<_>>().into_iter();
                if let Some(t) = v.next() { for o in v { let c = self.flow.gone(o); self.flow.tok_mut(t).c.joins(c); } self.leaves_a_great_one(g, s, t, Some(1), 0); }
            }
            "tower" => if let Some(t) = first {
                self.unframes(g, s, t);
                if self.flow.tok(t).c.slip().what != What::Cube { self.through_a_great_one(g, s, t); }
                self.leaves_a_great_one(g, s, t, Some(1), 0);
            },
            "cast" => if let Some(t) = first { let c = self.flow.gone(t); out.push(Left::Used(c)); },
            "furnace" if option == "tap" => {}
            "pickup" => if let Some(t) = first { self.a_door_opens(g, s, t, &run.things); },
            _ if table_make(post.make) => if let Some(t) = first { out.extend(self.goes_on_by_one(g, s, t, &option, &run.things)); },
            "rebuild" if option == "odd" => if let Some(h) = first {
                // (somebody is somebody again, and stands on their own feet)
                let mut grams = 0;
                for (_, x) in run.things.iter().copied() { if !there(self, x) { continue; } if self.flow.tok(x).c.slip().framed { self.unframes(g, s, x); } let c = self.flow.gone(x); grams += c.slip().grams; }
                let d = self.flow.tok_mut(h).c.slip_mut();
                (d.what, d.has, d.walks, d.errand) = (What::Body, crate::body::WHOLE, true, Errand::None);
                d.grams += grams;
                let c = self.flow.gone(h);
                out.push(Left::Store(c));
            },
            _ => {}
        }
        // ---- what the left wall is lit and driven by: oil, coils and cells, by weight
        if let Some(t) = first.or(run.toks.first().copied()).filter(|t| self.flow.get(*t).is_some()) { self.is_weighed_off(g, s, t, &option); }
        // ---- and all that is still in there: things first
        for (k, t) in self.flow.posts[s as usize].run.as_ref().map(|r| r.things.clone()).unwrap_or_default() {
            if !there(self, t) { continue; }
            // (a frame, or a table, that nobody has got into after all stays where it was)
            if matches!(self.flow.tok(t).c.slip().what, What::Frame | What::Table) { self.keep(s, t, None); continue; }
            if k >= ASIDE || self.leaves_a_great_one(g, s, t, None, 0).is_none() { let c = self.flow.gone(t); out.push(Left::Used(c)); }
        }
        for t in run.toks.iter().copied().filter(|t| there(self, *t)).collect::<Vec<_>>() {
            let d = self.flow.tok(t).c.slip().clone();
            match post.make {
                "headline" => {}
                "furnace" => { self.unframes(g, s, t); if d.what == What::Load { self.keep(s, t, None); } else { let c = self.flow.gone(t); out.push(Left::Used(c)); } }
                "ladle" if option == "dump" => { let c = self.flow.gone(t); out.push(Left::Used(c)); }
                "graft" if option == "works" => { let c = self.flow.gone(t); out.push(Left::Used(c)); }
                "hopper" | "magnet" => { let to = self.flow.tok(t).to; if self.leaves_a_great_one(g, s, t, None, 0).is_none() { self.keep(s, t, None); } self.flow.tok_mut(t).to = to; }
                "copyist" => { self.leaves_a_great_one(g, s, t, if option == "moved" && run.toks.first() == Some(&t) { Some(1) } else { Some(0) }, 0); }
                _ => {
                    // (whoever has been pressed is out of their frame, and it goes home)
                    if d.framed && !matches!(d.what, What::Body | What::Trunk) { self.unframes(g, s, t); }
                    if self.leaves_a_great_one(g, s, t, None, 0).is_none() { if self.flow.tok(t).c.slip().framed { self.unframes(g, s, t); } let c = self.flow.gone(t); out.push(Left::Used(c)); }
                }
            }
        }
        if post.make == "hopper" && matches!(option.as_str(), "gulp" | "bolt") {
            let mut v: Vec<(u16, Tok)> = self.flow.kept(s).filter(|k| k.0 > run.place).map(|k| (k.0, k.1.id)).collect();
            v.sort_unstable();
            for (n, t) in v { if !self.flow.kept(s).any(|k| k.0 == n - 1) { let to = self.flow.tok(t).to; self.flow.tok_mut(t).at = Where::Kept(s, n - 1); self.flow.tok_mut(t).to = to; } }
        }
        self.flow.finish(s);
        self.flow.nudge(s);
        out
    }
    /// Nobody's trunk need not go before Auntie: it says X on it, or C, as soon as it hangs.
    fn is_nobodys(&mut self, t: Tok) {
        let x = self.dice(self.flow.tok(t).c.slip().lot as u64, 0x65);
        let d = self.flow.tok_mut(t).c.slip_mut();
        if !d.some && d.letter == Letter::None { d.letter = if x < 0.9 { Letter::X } else { Letter::C }; }
    }
    fn used_up(&mut self, s: St, k: u8) -> Option<Left<C>> {
        let t = self.flow.posts[s as usize].run.as_ref()?.things.iter().find(|x| x.0 == k)?.1;
        Some(Left::Used(self.flow.gone(t)))
    }
    /// What comes of it when a table has stood before a box: it goes on by one; things and somebody have come to it, and others have gone.
    fn goes_on_by_one(&mut self, g: &Graph, s: St, t: Tok, option: &str, things: &[(u8, Tok)]) -> Vec<Left<C>> {
        let mut out = vec![];
        let post = &g.posts[s as usize];
        let d = self.flow.tok(t).c.slip().clone();
        let Some(m) = Made::by_id(&d.how).filter(|_| d.what == What::Work) else { self.leaves_a_great_one(g, s, t, Some(0), 0); return out };
        for (_, x) in things.iter().copied() {
            if self.flow.get(x).is_none_or(|q| q.at != Where::In(s)) { continue; }
            let mut c = self.flow.gone(x);
            // (a head off the river sits down there, and is the one from now on; and everything else belongs to the table, with all that it weighs)
            if c.slip().what == What::Head { self.flow.tok_mut(t).c.sits_down(c); continue; }
            let (grams, has) = (std::mem::take(&mut c.slip_mut().grams), c.slip().has);
            let k = self.flow.tok_mut(t).c.slip_mut();
            (k.grams, k.has) = (k.grams + grams, k.has | has);
            out.push(Left::Used(c));
        }
        let owes = |w: &Works<C>, n: u8, c: Car| w.flow.posts[s as usize].run.as_ref().is_some_and(|r| r.owes.iter().any(|o| g.mouth(*o, s).0 >> n & 1 == 1 && if c == Car::Any { g.ways[*o as usize].car == Car::Any } else { g.ways[*o as usize].car.takes(c) && g.ways[*o as usize].car != Car::Any }));
        let takes = |w: &mut Works<C>, share: u32| -> u32 { let k = w.flow.tok_mut(t).c.slip_mut(); let n = (k.grams as u64 * share as u64 / 100) as u32; k.grams -= n; n };
        match roads::stop_of(post.id) {
            Some((_, stop)) => {
                if owes(self, 2, Car::Any) { let grams = takes(self, 6); self.comes_out(g, s, 231, Docket { what: What::Ware, lot: d.lot, grams, how: "empty".into(), ..Docket::default() }, 2); }
                // (she has looked on, and is not asked any more: into a cup with her)
                let cup = if post.make == "crossing" { 0 } else { 2 };
                if m.within == Within::Nobody && self.flow.tok(t).c.slip().some && owes(self, cup, Car::Cup) { self.is_thanked(g, s, t, cup); }
                let last = stop as usize + 1 == m.stops.len();
                if last && owes(self, 1, Car::Any) { let grams = takes(self, 80); self.comes_out(g, s, 232, Docket { what: What::Load, lot: d.lot, grams, how: "chair".into(), ..Docket::default() }, 1); }
                self.flow.tok_mut(t).c.slip_mut().at = stop + 1;
            }
            None if option == BY => if owes(self, 2, Car::Cup) { self.is_thanked(g, s, t, 2); },
            None if option == "home" => {
                // (told back: a head goes on to the river, and the brass is a thing)
                if d.some { self.is_thanked(g, s, t, 2); if let Some(h) = self.flow.toks.last().map(|h| h.id) { for c in ["headline", "exam", "wipe"] { self.flow.tok_mut(h).c.slip_mut().clip(c); } } }
                out.extend(self.is_empty_again(t));
            }
            None if d.once & once::AGAIN != 0 => self.is_tried_again(t, &d),
            None => {
                let k = self.flow.tok_mut(t).c.slip_mut();
                k.at += 1;
                // (what has nobody in it, and nobody has asked for, goes out behind the machine)
                if owes(self, 1, Car::Any) {
                    let all = takes(self, 100);
                    for i in 0..m.things as u32 { let grams = all / m.things as u32 + if i == 0 { all % m.things as u32 } else { 0 }; self.comes_out(g, s, 233 + i as u8, Docket { what: What::Load, lot: d.lot, grams, how: m.id.into(), ..Docket::default() }, 1); }
                    out.extend(self.is_empty_again(t));
                }
            }
        }
        self.leaves_a_great_one(g, s, t, Some(0), 0);
        out
    }
    /// Somebody gets up from a table at which nobody needs them any more: a head, in a cup, on its way to the river.
    fn is_thanked(&mut self, g: &Graph, s: St, t: Tok, n: u8) {
        let k = self.flow.tok_mut(t).c.slip_mut();
        let grams = k.grams.min(4_000);
        let d = Docket { what: What::Head, some: true, on: k.on, lot: k.lot, letter: Letter::A, has: 1, grams, clips: k.clips, rounds: 0, ..Docket::default() };
        k.grams -= grams;
        k.some = false;
        self.comes_out(g, s, 229, d, n);
    }
    /// A table on which there is nothing any more. What was left of it is used up.
    fn is_empty_again(&mut self, t: Tok) -> Option<Left<C>> {
        let mut c = C::default();
        *c.slip_mut() = Docket { what: What::Table, ..Docket::default() };
        let x = self.flow.tok_mut(t);
        x.to = None;
        let was = std::mem::replace(&mut x.c, c);
        (was.slip().grams > 0 || was.slip().some).then_some(Left::Used(was))
    }
    /// At Pickup: what has come on a table goes behind its door, and the table goes on empty; or something goes back on to an empty one; or that stands behind the doors until it is wanted.
    fn a_door_opens(&mut self, g: &Graph, s: St, t: Tok, things: &[(u8, Tok)]) {
        let d = self.flow.tok(t).c.slip().clone();
        let door = self.flow.posts[s as usize].run.as_ref().map(|r| r.place);
        if d.what == What::Work {
            let m = Made::by_id(&d.how);
            // (from now on it is a thing: with somebody in it, or with nobody; and whoever has ordered it is told so)
            let mut was = self.is_taken_up(t);
            let k = was.slip_mut();
            (k.what, k.framed, k.begun, k.some) = (What::Ware, false, false, k.some && m.is_some_and(|m| m.awake()));
            k.looked = self.flow.now;
            let id = self.flow.add(Where::Floor, None, was);
            // (behind the door that has been opened for it; it is another one only if somebody has put something there meanwhile)
            let door = door.filter(|n| !self.flow.kept(s).any(|k| k.0 == *n)).unwrap_or_else(|| self.a_door_for(s, m, d.order != 0));
            self.keep(s, id, Some(door));
        } else if let Some((_, x)) = things.first().copied().filter(|x| self.flow.get(x.1).is_some()) {
            let mut was = self.flow.gone(x);
            let k = was.slip_mut();
            (k.what, k.rounds, k.begun, k.at) = (What::Work, k.rounds + 1, false, u8::MAX);
            self.flow.tok_mut(t).c = was;
        }
        if self.leaves_a_great_one(g, s, t, Some(0), 0).is_none() { self.parks(s, t); }
    }
    /// Behind which door something will lie, or where in the window: what is large on a stand; what somebody has ordered behind a door; and what nobody has asked for on a hook or on a shelf, where one sees it from the street.
    fn a_door_for(&self, s: St, m: Option<&Made>, ordered: bool) -> u16 {
        let free = |r: std::ops::Range<u16>| r.into_iter().find(|n| !self.flow.kept(s).any(|k| k.0 == *n));
        let [first, then] = if ordered { [DOORS, SHELVES] } else { [SHELVES, DOORS] };
        if m.is_some_and(|m| m.is_large()) { free(STANDS) } else { free(first).or_else(|| free(then)) }.or_else(|| free(BEHIND)).unwrap_or(BEHIND.end - 1)
    }
    /// An empty table stands behind the little doors until it is wanted.
    pub(crate) fn parks(&mut self, s: St, t: Tok) {
        let n = TABLED.into_iter().find(|n| !self.flow.kept(s).any(|k| k.0 == *n));
        self.keep(s, t, n);
    }
    /// Oil out of the drains, coils off the bobbins and cells out of the lamps: kept by weight, until there is enough for a can or a crate.
    fn is_weighed_off(&mut self, g: &Graph, s: St, t: Tok, option: &str) {
        let post = &g.posts[s as usize];
        if option == BY { return; }
        let share = match post.make { "drain" => 5, "unwind" => 4, "lamps" => 2, _ => return };
        let d = self.flow.tok_mut(t).c.slip_mut();
        let grams = d.grams / 100 * share;
        d.grams -= grams;
        let x = self.boards();
        match post.make { "drain" => x.oil += grams, "unwind" => x.coils += grams, _ => x.cells += grams }
        // ---- and off it goes through the pipe, with a thump
        if post.make != "unwind" || !self.flow.posts[s as usize].run.as_ref().is_some_and(|r| r.owes.iter().any(|o| g.ways[*o as usize].kind == Kind::Pipe)) { return; }
        let (what, grams) = if post.id == "unwind.c" { ("coils", std::mem::take(&mut self.boards().coils)) } else { ("cells", std::mem::take(&mut self.boards().cells)) };
        self.comes_out(g, s, 234, Docket { what: What::Ware, grams, how: what.into(), ..Docket::default() }, 1);
    }
    /// What something is after it has gone through one of the machines there for good.
    pub fn through_a_great_one(&mut self, g: &Graph, s: St, id: Tok) {
        self.unframes(g, s, id);
        let make = g.posts[s as usize].make;
        let now = self.flow.now;
        let d = self.flow.tok_mut(id).c.slip_mut();
        d.clip(make);
        d.looked = now;
        match make {
            "cuber" | "mangle" | "tower" => (d.what, d.walks, d.errand) = (What::Cube, false, Errand::None),
            "jaws" | "shredder" | "furnace" | "hat" | "old" => (d.what, d.some, d.on, d.walks, d.has, d.errand) = (What::Load, false, false, false, 0, Errand::None),
            _ => {}
        }
    }
    /// Is it on something that is meant for it?
    pub(crate) fn is_in_its_place(&self, g: &Graph, t: &Token<C>) -> Result<(), String> {
        let c = car(t.c.slip());
        match t.at {
            Where::On(w) => {
                let w = &g.ways[w as usize];
                let ok = match c { Car::Any => w.car == Car::Any, Car::Cup => w.car == Car::Cup || w.car == Car::Any, c => w.car != Car::Any && w.car.takes(c) };
                if ok { Ok(()) } else { Err(format!("{} ({:?}) is on \"{}\", and that is not for it", t.id, t.c.slip().what, w.id)) }
            }
            Where::Floor => Err(format!("{} ({:?}) is nowhere", t.id, t.c.slip().what)),
            _ => Ok(()),
        }
    }
    /// What it has taken in or given out besides all that has a docket, in grams: what has run together in its tanks, less the cloth out of the Store.
    pub fn holds(&self) -> i64 {
        self.board.as_ref().map_or(0, |b| (b.oil + b.coils + b.cells) as i64 - b.cloth as i64)
    }
    /// So many frames and tables there ought to be.
    pub fn carriers() -> [usize; 2] {
        [FRAMES, TABLES]
    }
    /// So many beats after a stroke everybody is in their box.
    pub fn settled() -> u64 {
        HOME
    }
}
/// Somebody has come for them, or they are to go up into the Store: nothing more is done to them.
fn is_had_back(d: &Docket) -> bool {
    matches!(d.errand, Errand::Owner | Errand::Store)
}
/// Who does not go down the left wall: whoever is to be pressed, or cast, and whoever is too large for its machines. They hang on the small wheel, and go down to the floor from there.
fn goes_down(d: &Docket) -> bool {
    matches!(d.letter, Letter::C | Letter::D) || d.big()
}
/// Whoever is worked on there sits at a table for two, and that comes and goes in the first beats and the last of the job ([`cradle`]).
pub fn stands_a_table(make: &str) -> bool {
    matches!(make, "usher" | "husk" | "last" | "clasp" | "rasp" | "crossing" | "fitting" | "harp" | "saddler" | "parlour" | "round" | "proof" | "graver")
}
/// The makes that work on what stands on a table: on a road, or on the proving floor.
fn table_make(make: &str) -> bool {
    matches!(make, "husk" | "last" | "clasp" | "rasp" | "crossing" | "fitting" | "harp" | "saddler" | "graft" | "parlour" | "round" | "proof" | "graver")
}
/// The one box of a road at which somebody off the river sits down to a table where nobody has sat until then.
fn here_sits(make: &str, option: &str) -> bool {
    matches!((make, option), ("fitting", _) | ("graft", _) | ("crossing", "one" | "both" | "oil" | "but" | "dark"))
}
/// Whoever is only asked for a hand, a back or a spine gets off when that is done: at the crossing of their road, or at the first or the last box of those that have none.
fn gets_off_at(station: &str, what: &str) -> bool {
    match station { "crossing.a" | "crossing.b" | "saddler.c" => true, "clasp.g" => what != "latchkey", _ => false }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gears::{along, Waits, AGAIN};
    use crate::plan::{self, KURO, METRO};
    use crate::plan_great::{HEIRS, KUROGANE, MERIDIAN};
    use crate::toy::{Toy, Trade};
    use crate::works::Rules;
    use std::collections::HashMap;

    const MINUTE: Ms = 60_000;
    fn house(n: u8, seed: u64) -> Toy {
        let g = plan::graph(n, &|_| None);
        let rules = Rules { full: true, ..Rules::of(&g, n, true) };
        Toy::on(g, n, seed, Trade::CAPITAL, rules)
    }
    /// So many minutes more; and after each of them everybody and everything is where the books have it, and nobody has stood for half an hour.
    fn goes_on(t: &mut Toy, minutes: u64, seen: &mut HashMap<Tok, (Where, Um, u64)>, over: u64) {
        for m in 0..minutes {
            t.run(t.w.flow.now + MINUTE);
            t.w.sound(&t.g).unwrap_or_else(|e| { t.dump(); panic!("minute {m}: {e}") });
            assert_eq!((t.souls(), t.mass(), t.w.frames(), t.w.tables()), (0, 0, FRAMES, TABLES), "minute {m}: people and grams that nobody can account for, and what there is of frames and tables");
            let v = t.stands(seen, over * MINUTE);
            assert!(v.is_empty(), "minute {m}: {v:?}");
        }
    }
    fn stops(t: &mut Toy, ids: &[&str], halt: bool) {
        for id in ids {
            if let Some(a) = t.g.gears.as_deref().and_then(|q| q.gang(id)) { t.w.flow.gangs[a].halt = halt; } else if let Some(s) = t.g.find(id) { t.w.flow.posts[s as usize].halt = halt; t.w.flow.nudge(s); } else { let w = t.g.tr(id); t.w.flow.lanes[w as usize].halt = halt; }
        }
    }

    /// Both plans are the same to the letter, everything in them leads somewhere, and nothing of it is too long for itself.
    #[test]
    fn both_plans_hold() {
        let [a, b] = [MERIDIAN, KUROGANE].map(|n| plan::graph(n, &|_| None));
        for g in [&a, &b] {
            assert_eq!((g.posts.len(), g.ways.len(), g.nodes.len()), (133, 500, 225));
            let q = g.gears.as_deref().expect("wheels and walls");
            let bad: Vec<String> = g.check().into_iter().chain(q.check(g)).collect();
            assert!(bad.is_empty(), "{bad:#?}");
            assert_eq!((q.rings.len(), q.wheels.len(), q.gangs.len()), (5, 2, 11));
        }
        assert!(a.posts == b.posts && a.nodes == b.nodes && a.ways.iter().zip(&b.ways).all(|(a, b)| (&a.id, a.kind, a.from, a.to, a.outs, a.floor, a.car) == (&b.id, b.kind, b.from, b.to, b.outs, b.floor, b.car)));
        for n in [METRO, KURO] { assert!(plan::graph(n, &|_| None).gears.is_none(), "a town works has none of all this"); }
    }
    /// Whoever is built into a machine of a town works, or stands at its lever, has a place in a great one: every station has an heir, and there is one that is called that.
    #[test]
    fn every_station_has_an_heir() {
        let new = plan::posts(MERIDIAN);
        for n in [METRO, KURO] { for p in plan::posts(n) {
            let h = crate::plan_great::heir(p.id).unwrap_or_else(|| panic!("nobody takes the place of {}", p.id));
            assert!(new.iter().any(|q| q.id == h), "{h} is not there");
        } }
        for (i, (a, _)) in HEIRS.iter().enumerate() { assert!(HEIRS[..i].iter().all(|h| h.0 != *a), "{a} has two heirs"); }
    }
    /// What a road asks of a box the machine that stands there can do; and what the proving floor is asked for as well.
    #[test]
    fn every_road_asks_for_what_there_is() {
        for m in MADE {
            let r = &ROADS[(m.road - 1) as usize];
            assert_eq!(m.stops.len(), r.boxes.len(), "{}", m.id);
            for (b, o) in r.boxes.iter().zip(m.stops).filter(|x| !x.1.is_empty()) { let make = crate::plan_great::make_of(b.station); assert!(station::by_id(make).is_some_and(|k| k.option(o).is_some()), "{}: {} cannot do \"{o}\"", m.id, b.station); }
            for (make, o) in m.floor { assert!(station::by_id(make).is_some_and(|k| k.option(o).is_some()), "{}: {make} cannot do \"{o}\"", m.id); }
        }
        for p in plan::posts(MERIDIAN).iter().filter(|p| !p.make.is_empty()) { assert!(station::by_id(p.make).is_some(), "there is no machine called {}", p.make); }
    }
    /// It does not matter whether anybody is there to look: a quarter of an hour in one piece is the same as one in twentieths of a second, to the last digit.
    #[test]
    fn in_one_piece_or_in_twentieths() {
        for n in [MERIDIAN, KUROGANE] {
            let (mut a, mut b) = (house(n, 5), house(n, 5));
            let until = a.w.flow.now + 15 * MINUTE;
            a.run(until);
            while b.w.flow.now < until { b.run((b.w.flow.now + 50).min(until)); }
            assert_eq!((a.sum, a.w.jobs, &a.ends), (b.sum, b.w.jobs, &b.ends));
            assert!(a.w == b.w, "{n}: they do not stand in the same places");
        }
    }
    /// An hour brings what was reckoned: so many are hung up, so many hang there at any moment and so many things are made, within a tenth or two of it. And nobody has stood anywhere for a quarter of an hour.
    #[test]
    fn an_hour_brings_what_was_reckoned() {
        for n in [MERIDIAN, KUROGANE] {
            let mut t = house(n, 11);
            let mut seen = HashMap::new();
            // (the first hour it is on its way there)
            goes_on(&mut t, 60, &mut seen, 25);
            let (from, ends) = (t.log.len(), t.ends.clone());
            let mut sum = [0usize; 13];
            for _ in 0..90 { goes_on(&mut t, 1, &mut seen, 25); for (s, x) in sum.iter_mut().zip(t.glance()) { *s += x; } }
            let an_hour = |ok: &dyn Fn(&str, &str) -> bool| t.log[from..].iter().filter(|l| ok(t.g.posts[l.1 as usize].id, l.2)).count() as f32 / 1.5;
            let hung = an_hour(&|s, _| s == "hang.a" || s == "hang.c");
            let made = t.ends.iter().filter(|e| e.0.starts_with("(made")).map(|e| *e.1 - ends.get(e.0).copied().unwrap_or(0)).sum::<u32>() as f32 / 1.5;
            let [there, wheels, .., river, _, _, _] = sum.map(|s| s as f32 / 90.0);
            println!("house {n}: {hung:.0} hung up in an hour, {made:.0} made; {there:.0} hang there, {wheels:.0} of them on the wheels; {river:.0} on the river");
            assert!((100.0..150.0).contains(&hung), "{hung} are hung up in an hour");
            assert!((85.0..145.0).contains(&made), "{made} things are made in an hour");
            assert!((105.0..142.0).contains(&there), "{there} hang there");
            assert!((50.0..78.0).contains(&wheels), "{wheels} hang on the wheels");
            assert!((40.0..85.0).contains(&river), "{river} ride on the river");
        }
    }
    /// A row goes on in the same beats, all of it or nobody; seven metres in two beats; and never while something is still being done in one of its boxes.
    #[test]
    fn a_row_moves_as_one_or_not_at_all() {
        let mut t = house(MERIDIAN, 3);
        let g = t.g.clone();
        let q = g.gears.as_deref().unwrap();
        let a = q.gang("row2").unwrap();
        let ways: Vec<Tr> = q.gangs[a].ways.clone();
        let mut strokes = 0;
        for _ in 0..60 * 30 {
            t.run(t.w.flow.now + 1000);
            let f = &t.w.flow;
            let m = &f.gangs[a];
            if m.moving { assert!(q.gangs[a].posts.iter().all(|s| f.posts[*s as usize].run.is_none()), "something is being done while the wall moves"); }
            let at: Vec<Um> = ways.iter().filter_map(|w| f.lanes[*w as usize].q.first().filter(|_| f.lanes[*w as usize].rides).map(|x| (x.1 as f64 / g.ways[*w as usize].um as f64 * 1e3) as Um)).collect();
            if !m.moving { assert!(at.is_empty()); }
            strokes = strokes.max(m.gone);
        }
        assert!(strokes >= 10, "{strokes}");
        let w = &g.ways[g.tr("row2.14") as usize];
        let y = |b: f64| along(w, b, false) as f32 / 1e6;
        assert!((y(8.0) - 6.45).abs() < 0.01 && y(8.0) == y(11.9) && (y(14.0) - 13.45).abs() < 0.01 && (y(22.0) - 19.9).abs() < 0.01, "{} {} {} {}", y(8.0), y(12.0), y(14.0), y(22.0));
        // (six metres falling, and the last on the brake)
        assert!(y(13.0) - y(12.0) < y(13.717) - y(13.0) && y(14.0) - y(13.717) < 1.1);
        // ---- opposite the tables hang in the same beats, and rise in the same two; and are at the gates of the next boxes eight beats before the frames are in theirs
        let (w, a) = (&g.ways[g.tr("road2.14") as usize], q.gangs[q.gang("road2").unwrap()].clone());
        let up = |b: f64| along(w, b - a.after() as f64, a.road);
        assert!(up(4.0) == 0 && up(8.0) == w.fall[0] && up(12.0) == w.fall[0] && up(14.0) == w.fall[0] + w.fall[1] && up(16.0) == w.um && a.after() + a.home() == 16);
    }
    /// The brake holds all the walls and nothing else: what goes round goes on going round. When it is let off everything is itself again.
    #[test]
    fn the_brake_holds_the_walls_and_nothing_else() {
        let mut t = house(KUROGANE, 8);
        goes_on(&mut t, 20, &mut HashMap::new(), 25);
        let gone: Vec<u32> = t.w.flow.gangs.iter().map(|m| m.gone).collect();
        t.w.flow.brake = true;
        // (whoever is just being let fall gets to the end of it)
        t.run(t.w.flow.now + 40_000);
        let held: Vec<u32> = t.w.flow.gangs.iter().map(|m| m.gone).collect();
        let hooks = t.w.flow.wheels[0].gone;
        t.run(t.w.flow.now + 20 * MINUTE);
        assert_eq!(held, t.w.flow.gangs.iter().map(|m| m.gone).collect::<Vec<_>>());
        assert!(t.w.flow.wheels[0].gone > hooks + 200, "the wheels turn");
        let q = t.g.gears.clone().unwrap();
        assert!((0..q.gangs.len()).all(|a| t.w.flow.waits_for(&t.g, &q, a, t.w.flow.now).next() == Some(Waits::Hand)));
        t.w.flow.brake = false;
        goes_on(&mut t, 30, &mut HashMap::new(), 25);
        assert!(t.w.flow.gangs.iter().zip(&gone).all(|(m, g)| m.gone > g + 4), "{:?}", t.w.flow.gangs.iter().map(|m| m.gone).collect::<Vec<_>>());
    }
    /// Something is held for two hours, and afterwards everything comes right again by itself. Here only those by which it has locked once; every station, row, road and way, one at a time, and whole groups of them, are tried by
    /// `examples/balance.rs holds`.
    #[test]
    fn what_was_held_for_two_hours_comes_right_again() {
        for (n, ids) in [(MERIDIAN, &["pickup"][..]), (KUROGANE, &["usher.a", "usher.b", "usher.c"]), (MERIDIAN, &["hang.a"]), (KUROGANE, &["hopper.a", "hopper.b"]), (MERIDIAN, &["row1", "row2", "row3", "row4"])] {
            let mut t = house(n, 77);
            t.run(t.w.flow.now + 40 * MINUTE);
            stops(&mut t, ids, true);
            for _ in 0..120 { t.run(t.w.flow.now + MINUTE); t.w.sound(&t.g).unwrap_or_else(|e| panic!("{ids:?}: {e}")); }
            let most = t.w.hung();
            stops(&mut t, ids, false);
            t.run(t.w.flow.now + 120 * MINUTE);
            assert_eq!((t.souls(), t.mass(), t.w.frames(), t.w.tables()), (0, 0, FRAMES, TABLES), "{ids:?}");
            let mut seen = HashMap::new();
            goes_on(&mut t, 60, &mut seen, 25);
            println!("{ids:?}: {most} hung there while it was held, {} hang there now", t.w.hung());
            assert!(most <= FRAMES && t.w.hung() <= 145);
        }
    }
    /// The scales are shut when so many hang there, whatever happens; and half as many come before that.
    #[test]
    fn the_lid_of_the_scales_is_shut_in_time() {
        let mut t = house(MERIDIAN, 21);
        stops(&mut t, &["row1", "row2", "row3", "row4", "drop", "skip"], true);
        let mut most = 0;
        for _ in 0..150 { t.run(t.w.flow.now + MINUTE); most = most.max(t.w.hung()); }
        assert!((MANY - 15..=SHUT + 8).contains(&most), "{most} hung there");
        // (nobody goes down any more, so nobody can be hung up: and then nobody is sent for either)
        let low = (0..400).filter(|_| { t.run(t.w.flow.now + BEAT); t.w.hung() >= SHUT && t.w.runs_low(&t.g, 0).souls > 0 }).count();
        assert_eq!(low, 0, "somebody is sent for though the lid is shut");
    }
    /// Somebody is carried off from a table, out of a frame, out of a box while something is done to them there, or fished out of the river: what they had is left empty, the row goes on, and nobody misses a frame or a table.
    #[test]
    fn whoever_is_carried_off_leaves_an_empty_frame_or_table() {
        let mut t = house(MERIDIAN, 31);
        let mut had = [0; 4];
        for m in 0..90 {
            t.run(t.w.flow.now + MINUTE);
            let v: Vec<Tok> = t.w.flow.toks.iter().filter(|k| k.c.0.some).map(|k| k.id).collect();
            let id = v[(t.w.dice(m, 0x99) * v.len() as f32) as usize];
            had[match t.w.flow.tok(id).c.0.what { What::Body => 0, What::Work => 1, What::Head => 2, _ => 3 }] += 1;
            let c = t.w.taken(&t.g, id);
            t.grams[1] += c.0.grams as u64;
            *t.ends.entry("carried off".into()).or_default() += 1;
            t.w.sound(&t.g).unwrap_or_else(|e| panic!("minute {m}: {e}"));
            assert_eq!((t.souls(), t.mass(), t.w.frames(), t.w.tables()), (0, 0, FRAMES, TABLES), "minute {m}");
        }
        assert!(had[..3].iter().all(|n| *n > 0), "{had:?}");
        goes_on(&mut t, 30, &mut HashMap::new(), 25);
    }
    /// What has been ordered goes first at every gate, and its road by a stroke of its own: from the scales to the little door in less than three quarters of an hour.
    #[test]
    fn whatever_is_ordered_goes_first() {
        let mut t = house(MERIDIAN, 41);
        // (one thing of everybody: whoever is wanted for more is on her way for longer, `orders.rs`)
        t.more = 0.0;
        t.run(t.w.flow.now + 240 * MINUTE);
        let mut v = t.days.clone();
        // (among them are the days of all who have gone: an order is written down in minutes)
        v.retain(|m| *m > 8.0);
        v.sort_by(f32::total_cmp);
        assert!(v.len() >= 5, "{v:?}");
        assert!(v[v.len() / 2] < 45.0, "half of them have taken longer than {} minutes", v[v.len() / 2]);
        let hurried = t.w.flow.gangs.iter().filter(|m| m.gone as f32 > 240.0 * 60_000.0 / 1165.0 / 128.0 + 1.0).count();
        assert!(hurried >= 3, "only {hurried} roads have ever gone ahead of the others");
        assert_eq!(AGAIN % 8, 0);
    }
}
