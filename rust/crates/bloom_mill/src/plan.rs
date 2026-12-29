//! The plan of the works: which stations stand on which floor, and by which ways everything gets from one to the next. Plain data; `flow.rs` is what moves on it,
//! and the house (`civ/own/mill.rs` in the core) gives every way its course through the building, by its name, from the socket [`Stretch::off`] of the station it
//! leaves to the socket [`Stretch::into`] of the one it goes to. As long as it has not, a way is as long as is written here.
//!
//! There are two houses: 0 the municipal one (METRO), 1 the black one (KURO). And there are two more, of another size altogether, one to each metropolis: 2 and 3. Those have a plan of their own (`plan_great.rs`), and
//! whoever asks here gets it: `n & 1` is how a house looks ([`look`]), `n >> 1` whether it is a great one ([`is_great`]).
//!
//! **The Line** is a closed ring of rail. From `J7` it winds down round the shaft past every floor to the breaking deck, goes once round over the pit and the
//! fires (`fires`), and up again (`up`, nearly three times as fast) to `S7`. Whoever is not called anywhere stays on it and comes round again. At every floor with a loop there is
//! a switch off it (`S14`) and one back on to it (`J14`); on the loop a switch before every bay, called like the bay; `in.<station>` goes from there to the gate and
//! has room for two, `out.<station>` from the dock to the next switch.
//!
//! **The rings of cups** on -21 and -28 go round all the time, with somebody's head in most of their cups. `riser`, `down28`, `up21` join them to the header and to
//! each other.
//!
//! To add a station: its line in [`posts`], its ways in [`graph`], and what becomes of whoever gets there in `works.rs`. Its name is for ever, for a works is saved by
//! names. Nothing that waits for several things may hang on a way that stands as a whole.

use crate::flow::{circuit as c, Car, End, Graph, Kind, Nd, Runs, St, Stand, Stretch, Tr, Um};
use crate::{plan_great, station};

pub const METRO: u8 = 0;
pub const KURO: u8 = 1;
/// So many houses there are.
pub const HOUSES: u8 = 4;
/// How it looks: 0 like the municipal one, 1 like the black one. Whoever has a table of two asks with this.
pub fn look(house: u8) -> u8 {
    house & 1
}
/// Is it one of the two great ones?
pub fn is_great(house: u8) -> bool {
    house >> 1 == 1
}
/// The floors, from the street down. The breaking deck hangs in the foundry.
pub fn floors(house: u8) -> &'static [i8] {
    if is_great(house) { return &plan_great::FLOORS; }
    if house == KURO { &[0, -7, -14, -21, -28, -35, -41, -47] } else { &[0, -7, -14, -21, -28, -40, -47] }
}
/// What people there call a floor.
pub fn floor_name(floor: i8) -> &'static str {
    match floor { 0 => "the street", -7 => "Receiving", -14 => "Taking apart", -21 => "Heads", -28 => "Making", -35 => "the Crop", -41 | -40 => "the breaking deck", _ => "the foundry" }
}
/// The same in that house: in a great one the storeys have other names.
pub fn floor_name_in(house: u8, floor: i8) -> &'static str {
    if is_great(house) { plan_great::floor_name(floor) } else { floor_name(floor) }
}
/// Where one of them stands, as one would tell somebody the way.
pub fn whereabouts(p: &Stand) -> &'static str {
    if p.floor == 0 && matches!(p.id, "porter" | "magpie" | "rattle" | "locks" | "broker") { "behind the Intake" } else { floor_name(p.floor) }
}
/// Frames in all, hung full or empty. On four hundred metres of rail that is one every four and a half: whoever stands in the shaft and looks up sees them hang one over the other, on every floor.
pub fn frames(house: u8) -> usize {
    if is_great(house) { return plan_great::FRAMES; }
    if house == KURO { 90 } else { 96 }
}

/// Every place at which something is done, in one house or the other.
pub fn posts(house: u8) -> Vec<Stand> {
    if is_great(house) { return plan_great::posts(house); }
    let k = house == KURO;
    let deck = if k { -41 } else { -40 };
    let mut v = vec![];
    // (as many heads as there are racks for)
    let wall = |long: f32, house: u8| station::vault::racks(&station::Spec { variant: 0, long, house }).len() as u16 * 6;
    let mut p = |id: &'static str, make: &'static str, floor: i8, bay: [u8; 2], circuit: u8, runs: Runs, keeps: u16, long: f32| {
        let bay = bay[house.min(1) as usize];
        if bay != 99 { v.push(Stand { id, make, floor, bay, circuit, runs, keeps, long }); }
    };
    // (99: this house has none)
    p("weigh", "weigh", 0, [0, 0], c::UPPER, Runs::Heads(1), 0, 0.0);
    p("store", "", 0, [0, 0], c::UPPER, Runs::Staff, 0, 0.0);
    p("yard", "", 0, [0, 0], c::CHUTES, Runs::Nobody, 24, 0.0);
    p("receive", "receive", -7, [1, 1], c::UPPER, Runs::Heads(1), 0, 0.0);
    p("hang", "hang", -7, [2, 2], c::UPPER, Runs::Staff, 8, 0.0);
    p("strip", "strip", -7, [3, 3], c::UPPER, Runs::Staff, 0, 0.0);
    p("sorter", "sorter", -7, [4, 4], c::UPPER, Runs::Heads(1), 0, 0.0);
    p("gills", "gills", -7, [5, 5], c::UPPER, Runs::Nobody, 0, 0.0);
    p("interview", "interview", if k { -28 } else { -7 }, [7, 1], c::UPPER, Runs::Heads(1), 0, 0.0);
    p("tally", "tally", -7, [8, 6], c::UPPER, Runs::Heads(1), 0, 0.0);
    p("undoer.a", "undoer", -14, [7, 5], c::UPPER, Runs::Heads(1), 0, 0.0);
    p("undoer.b", "undoer", -14, [8, 99], c::UPPER, Runs::Heads(1), 0, 0.0);
    p("pull", "pull", -14, [1, 6], c::UPPER, Runs::Staff, 0, 0.0);
    p("header", "header", -14, [2, 1], c::UPPER, Runs::Heads(1), 0, 0.0);
    p("drain", "drain", -14, [3, 2], c::UPPER, Runs::Heads(1), 0, 0.0);
    p("lamps", "lamps", -14, [4, 3], c::UPPER, Runs::Staff, 0, 0.0);
    p("unwind", "unwind", -14, [5, 4], c::UPPER, Runs::Staff, 0, 0.0);
    p("headline", "headline", -21, [2, 2], c::HEADS, Runs::Nobody, 8, 0.0);
    p("exam", "exam", -21, [3, 3], c::HEADS, Runs::Heads(1), 0, 0.0);
    p("wipe", "wipe", -21, [4, 4], c::HEADS, Runs::Heads(1), 0, 0.0);
    p("quiet", "quiet", -21, [5, 4], c::HEADS, Runs::Heads(1), 0, 0.0);
    p("vault", "vault", -21, [7, 5], c::HEADS, Runs::Heads(1), wall(13.0, house), 13.0);
    p("scullery", "scullery", -28, [1, 6], c::HEADS, Runs::Nobody, 0, 0.0);
    p("pegs", "", -28, [2, 5], c::HEADS, Runs::Staff, 96, 0.0);
    p("rebuild", "rebuild", -28, [3, 2], c::HEADS, Runs::Staff, 0, 0.0);
    p("graft", "graft", -28, [4, 3], c::HEADS, Runs::Staff, 0, 0.0);
    p("copyist", "copyist", -28, [5, 4], c::HEADS, Runs::Nobody, 0, 0.0);
    p("hopper", "hopper", if k { -35 } else { -28 }, [8, 6], c::FOUNDRY, Runs::Heads(1), 24, 0.0);
    p("shredder", "shredder", deck, [7, 5], c::FOUNDRY, Runs::Heads(2), 0, 0.0);
    // (in the black house the throat of the hopper comes down where they would have stood: the belts begin there)
    p("jaws", "jaws", deck, [8, 2], c::FOUNDRY, Runs::Nobody, 0, 0.0);
    p("book", "book", deck, [1, 99], c::FOUNDRY, Runs::Staff, 0, 0.0);
    p("mangle", "mangle", deck, [2, 1], c::FOUNDRY, Runs::Staff, 0, 0.0);
    p("cuber", "cuber", deck, [3, 3], c::FOUNDRY, Runs::Heads(1), 0, 0.0);
    p("furnace", "furnace", -47, [0, 0], c::FOUNDRY, Runs::Heads(1), 16, 0.0);
    p("ladle", "ladle", -47, [0, 0], c::FOUNDRY, Runs::Staff, 0, if k { 21.0 } else { 27.0 });
    p("cast", "cast", -47, [0, 0], c::FOUNDRY, Runs::Nobody, 0, 0.0);
    p("forge", "forge", -47, [0, 0], c::FOUNDRY, Runs::Heads(1), 0, 0.0);
    p("stacker", "stacker", -47, [0, 0], c::FOUNDRY, Runs::Staff, 90, 0.0);
    p("magnet", "magnet", -47, [0, 0], c::FOUNDRY, Runs::Heads(1), 16, if k { 21.0 } else { 27.0 });
    // ---- the row behind the Intake, round the mouth of the shaft: it takes off them what they have with them, before anything else is done
    p("porter", "porter", 0, [0, 0], c::UPPER, Runs::Staff, 0, 0.0);
    p("magpie", "magpie", 0, [0, 0], c::UPPER, Runs::Nobody, 0, 0.0);
    p("rattle", "rattle", 0, [0, 0], c::UPPER, Runs::Nobody, 0, 0.0);
    p("locks", "locks", 0, [0, 0], c::UPPER, Runs::Staff, 0, 0.0);
    // (in the crate beside him lies what is kept for somebody)
    p("broker", "broker", 0, [0, 0], c::UPPER, Runs::Heads(1), CRATE, 0.0);
    v
}
/// So many things lie at most in the broker's crate, for those who are to be had back.
pub const CRATE: u16 = 60;

/// How fast the rails go, metres a second: a step in two seconds along the Line, a little more along a gallery and to a gate, and as fast as one walks where it goes up with nobody to be seen to.
/// (It has to be slow enough for a face to be looked into, and quick enough that nobody at a lever stands about: a frame is a good half hour on its way from the wheel to the wheel.)
const LINE: f32 = 0.38;
const LOOP: f32 = 0.45;
const SPUR: f32 = 0.50;
const HOME: f32 = 1.0;

/// What is being put together: stations and switches are named here, not numbered.
struct Draft<'a> {
    posts: Vec<Stand>,
    nodes: Vec<String>,
    ways: Vec<Stretch>,
    on: Vec<(String, String)>,
    /// how much shorter everything is in the smaller house
    k: f32,
    long: &'a dyn Fn(&str) -> Option<f32>,
}
impl Draft<'_> {
    fn has(&self, id: &str) -> bool {
        self.posts.iter().any(|p| p.id == id)
    }
    /// A station, if there is one of that name; else a switch, made when it is first spoken of.
    fn end(&mut self, id: &str) -> End {
        if let Some(i) = self.posts.iter().position(|p| p.id == id) { return End::At(i as St); }
        End::Node(self.nodes.iter().position(|n| n == id).unwrap_or_else(|| { self.nodes.push(id.into()); self.nodes.len() - 1 }) as Nd)
    }
    /// A way: its name, its sort, from where and to where; how long it is in metres as long as nobody has laid it; how fast; for how many. A station's name may be
    /// followed by the number of the way out of it (`header.1`), or of the way in (`hopper.2`).
    fn way(&mut self, id: &str, kind: Kind, from: &str, to: &str, m: f32, v: f32, cap: u8, floor: i8) {
        let (from, outs) = split(from);
        let (to, ins) = split(to);
        if self.k > 1.5 { return; }
        let (a, b) = (self.end(from), self.end(to));
        let (pitch, rigid, circuit) = match kind {
            Kind::Rail => (2.4, false, c::RAIL),
            Kind::Belt => (0.9, false, c::BELTS),
            Kind::Cups => (0.8, true, c::BELTS),
            Kind::Chute => (0.5, false, c::CHUTES),
            Kind::Lift => (2.0, true, c::LIFTS),
            Kind::Wire => (0.7, false, c::LIFTS),
            Kind::Line => (1.1, false, c::LIFTS),
            // (an arm's length between one and the next)
            Kind::Plate => (1.4, false, c::BELTS),
            // (there are none in these two houses)
            Kind::Drop | Kind::Pipe => (1.0, false, c::LIFTS),
        };
        let usual = (m * self.k).max(0.5);
        let m = (self.long)(id).unwrap_or(usual).max(0.5);
        // (how far round a belt has to go the house decides. One that goes a long way round goes faster and holds more than was meant for a short one: or the press would stand there with a finished cube until the
        // sixth before it has got to the other end)
        let far = if matches!(kind, Kind::Belt | Kind::Lift) { m / usual } else { 1.0 };
        let (v, cap) = if far > 1.5 { (v * (far / 1.5).min(2.2), cap.saturating_add(((m - usual) / 10.0) as u8)) } else { (v, cap) };
        const OUT: [&str; 8] = ["out.0", "out.1", "out.2", "out.3", "out.4", "out.5", "out.6", "out.7"];
        const IN: [&str; 4] = ["in", "in.1", "in.2", "in.3"];
        let first = outs.trailing_zeros().min(7) as usize;
        self.ways.push(Stretch {
            id: id.into(), kind, from: a, to: b, outs,
            off: if matches!(a, End::At(_)) { OUT[first] } else { "" },
            into: if matches!(b, End::At(_)) { IN[ins.trailing_zeros().min(3) as usize] } else { "" },
            um: (m as f64 * 1e6) as Um, mm_s: (v * 1000.0).round() as u32, pitch: (pitch as f64 * 1e6) as Um,
            cap: cap.min((m / pitch) as u8 + 1).max(1), rigid, main: false, circuit, floor, mouths: vec![], car: Car::Any, line: 0, through: false, fall: [0; 2],
        });
    }
    /// A belt for things and not for limbs: they lie so close on it, and as many as that is long; and the stations it goes past put theirs down on it as well: which, how far along it as long as nobody has
    /// laid it.
    #[allow(clippy::too_many_arguments)]
    fn tray(&mut self, id: &str, from: &str, to: &str, m: f32, v: f32, by: &[(&str, f32)], floor: i8) {
        const APART: f32 = 0.42;
        self.way(id, Kind::Belt, from, to, m, v, 200, floor);
        let far: Vec<(u8, u8, f32)> = by.iter().filter_map(|(s, m)| { let (s, outs) = split(s); let End::At(n) = self.end(s) else { return None }; Some((n, outs, (self.long)(&format!("{id}@{s}")).unwrap_or(m * self.k))) }).collect();
        let Some(w) = self.ways.last_mut() else { return };
        w.pitch = (APART * 1e6) as Um;
        w.mm_s = (v * 1000.0).round() as u32;
        w.cap = ((w.um / w.pitch) as usize + 1).min(120) as u8;
        w.mouths = far.into_iter().map(|(s, o, m)| (s, o, ((m as f64 * 1e6) as Um).min(w.um))).collect();
    }
    /// The way on from a switch, for whoever is not called.
    fn on(&mut self, node: &str, way: &str) {
        self.on.push((node.into(), way.into()));
    }
    /// The last one laid goes straight on: whoever comes in from the side waits for a gap in it.
    fn main(&mut self) {
        if let Some(w) = self.ways.last_mut() { w.main = true; }
    }
    /// A loop of rail along a floor's gallery: from its switch off the Line past these bays, in this order, and back on to it.
    fn loop_(&mut self, floor: i8, name: &str, bays: &[(&str, f32)], last: f32) {
        let deck = name.trim_start_matches("loop");
        let mut from = format!("S{deck}");
        for (i, (b, m)) in bays.iter().enumerate() {
            let id = format!("{name}.{}", i + 1);
            self.way(&id, Kind::Rail, &from, &format!("@{b}"), *m, LOOP, 9, floor);
            self.main();
            if i > 0 { self.on(&from, &id); }
            // (to the gate, and one more behind them; from the dock to the next switch)
            self.way(&format!("in.{b}"), Kind::Rail, &format!("@{b}"), &if *b == "hang" || *b == "rebuild" { format!("{b}.1") } else { b.to_string() }, if *b == "hang" { 9.7 } else { 5.0 }, SPUR, if *b == "hang" { 5 } else { 2 }, floor);
            from = format!("@{b}");
        }
        let id = format!("{name}.{}", bays.len() + 1);
        self.way(&id, Kind::Rail, &from, &format!("J{deck}"), last, LOOP, 9, floor);
        self.on(&from, &id);
        for (i, (b, _)) in bays.iter().enumerate() {
            let next = bays.get(i + 1).map_or(format!("J{deck}"), |n| format!("@{}", n.0));
            self.way(&format!("out.{b}"), Kind::Rail, &format!("{b}.{}", if *b == "rebuild" { 2 } else if *b == "pegs" { 5 } else { 0 }), &next, 6.0, SPUR, 3, floor);
        }
    }
}
/// `header.1` is the header's way out number 1; `undoer.a.12` its ways 1 and 2, over one belt; `@header` the switch of the rail before it, `cup@exam` one of a ring of cups.
fn split(id: &str) -> (&str, u8) {
    if let Some((a, n)) = id.rsplit_once('.') { if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) { return (a, n.bytes().fold(0, |m, b| m | 1 << (b - b'0').min(7))); } }
    (id, 1)
}

/// The plan of a house. `long` says how many metres long a way has been laid; where it says nothing, it is as long as one would think.
pub fn graph(house: u8, long: &dyn Fn(&str) -> Option<f32>) -> Graph {
    if is_great(house) { return plan_great::graph(house, long); }
    let kuro = house == KURO;
    let deck = if kuro { -41 } else { -40 };
    let mut d = Draft { posts: posts(house), nodes: vec![], ways: vec![], on: vec![], k: if kuro { 0.85 } else { 1.0 }, long };
    use Kind::*;

    // ================================================================ the Line
    // (from the switch off a floor's loop to the switch back on to it: `by`; from there down to the next floor: `down`)
    let mut ring: Vec<(&str, &str, &str, f32, f32, i8)> = vec![
        ("down.7", "J7", "S14", 40.0, LINE, -7), ("by.14", "S14", "J14", 10.0, LINE, -14), ("down.14", "J14", "S28", 76.0, LINE, -14), ("by.28", "S28", "J28", 10.0, LINE, -28),
    ];
    if kuro { ring.extend([("down.28", "J28", "S35", 34.0, LINE, -28), ("by.35", "S35", "J35", 8.0, LINE, -35), ("down.35", "J35", "S40", 30.0, LINE, -35)]); } else { ring.push(("down.28", "J28", "S40", 64.0, LINE, -28)); }
    ring.extend([("by.40", "S40", "J40", 10.0, LINE, deck), ("fires", "J40", "@furnace", 24.0, LINE, -47), ("fires.2", "@furnace", "foot", 12.0, LINE, -47), ("up", "foot", "S7", 176.0, HOME, -47), ("by.7", "S7", "J7", 10.0, LINE, -7)]);
    for (id, a, b, m, v, floor) in &ring { d.way(id, Rail, a, b, *m, *v, 120, *floor); d.main(); d.on(a, id); }

    // (over the pit a hoist takes whoever is called to the fire down to the peel, frame and all, and brings the frame up again)
    d.way("in.furnace", Lift, "@furnace", "furnace", 9.0, 0.5, 2, -47);
    d.way("out.furnace", Lift, "furnace.2", "foot", 9.0, 0.5, 2, -47);

    // ================================================================ the loops along the galleries, clockwise from above
    if kuro {
        d.loop_(-7, "loop7", &[("gills", 8.0), ("hang", 16.0), ("strip", 9.0), ("sorter", 9.0)], 10.0);
        d.loop_(-14, "loop14", &[("undoer.a", 8.0), ("pull", 8.0), ("header", 9.0), ("drain", 9.0), ("lamps", 8.0), ("unwind", 9.0)], 8.0);
        d.loop_(-28, "loop28", &[("pegs", 8.0), ("interview", 16.0), ("rebuild", 9.0)], 24.0);
        d.loop_(-35, "loop35", &[("hopper", 12.0)], 12.0);
        d.loop_(deck, "loop40", &[("shredder", 8.0), ("mangle", 16.0), ("jaws", 9.0), ("cuber", 8.0)], 10.0);
    } else {
        d.loop_(-7, "loop7", &[("interview", 8.0), ("hang", 24.0), ("strip", 10.0), ("sorter", 8.0), ("gills", 10.0)], 12.0);
        d.loop_(-14, "loop14", &[("undoer.a", 8.0), ("undoer.b", 9.0), ("pull", 10.0), ("header", 9.0), ("drain", 10.0), ("lamps", 8.0), ("unwind", 10.0)], 12.0);
        d.loop_(-28, "loop28", &[("hopper", 14.0), ("pegs", 16.0), ("rebuild", 8.0)], 26.0);
        d.loop_(deck, "loop40", &[("shredder", 8.0), ("jaws", 9.0), ("book", 10.0), ("mangle", 9.0), ("cuber", 10.0)], 26.0);
    }

    // ================================================================ in at the front, and out again
    // a plate that sinks through the floor with them; the belt from the tongue; and back, for whoever is fetched
    d.way("weigh.receive", Lift, "weigh.0", "receive", 9.0, 0.5, 3, 0);
    d.way("receive.hang", Belt, "receive.0", "hang", 7.0, 0.30, 4, -7);
    d.way("hang.receive", Belt, "hang.1", "receive.1", 7.0, 0.30, 2, -7);
    d.way("receive.weigh", Lift, "receive.1", "weigh.1", 9.0, 0.5, 2, 0);
    d.way("hang.store", Lift, "hang.2", "store", 12.0, 0.5, 2, 0);
    // what was in their pockets
    d.way("strip.store", Wire, "strip.1", "store", 14.0, 6.0, 8, -7);
    // heads that come alone
    d.way("weigh.riser", Cups, "weigh.2", "r.in", 30.0, 0.4, 24, -7);
    // and arms and legs that somebody has brought in a bag
    d.way("weigh.parts", Chute, "weigh.3", "p.wash", 16.0, 3.0, 8, 0);

    // ================================================================ heads
    let q = |d: &mut Draft, list: &[(&str, f32)], ring: &str, first: &str, floor: i8| {
        for (i, (to, m)) in list.iter().enumerate() {
            let from = if i == 0 { first } else { list[i - 1].0 };
            let id = format!("{ring}.{}", i + 1);
            d.way(&id, Cups, from, to, *m, 0.4, 60, floor);
            d.main();
            d.on(from, &id);
        }
    };
    let quiet = if kuro { 5.0 } else { 14.0 };
    q(&mut d, &[("cup@headline", 8.0), ("cup@exam", 12.0), ("cup@wipe", 8.0), ("cup@quiet", quiet), ("r.down", 8.0), ("cup@vault", 10.0), ("r.up", 10.0), ("r.in", 8.0)], "ring21", "r.in", -21);
    for s in ["headline", "exam", "wipe", "quiet", "vault"] { d.way(&format!("in.{s}"), Cups, &format!("cup@{s}"), s, 5.0, 0.4, 4, -21); }
    for (s, to) in [("headline", "cup@exam"), ("exam", "cup@wipe"), ("wipe", "cup@quiet"), ("quiet", "r.down"), ("vault", "r.up")] { d.way(&format!("out.{s}"), Cups, &format!("{s}.0"), to, 5.0, 0.4, 4, -21); }
    d.way("riser", Cups, "header.1", "r.in", 18.0, 0.4, 16, -14);
    d.way("cup.header", Cups, "r.up", "header.1", 18.0, 0.4, 3, -14);
    d.way("vault.store", Lift, "vault.1", "store", 26.0, 0.5, 5, -21);
    // the lower ring, joined to the upper one both ways
    d.way("down28", Cups, "r.down", "q.in", 9.0, 0.4, 9, -21);
    q(&mut d, &[("cup@rebuild", 9.0), ("cup@graft", 8.0), ("cup@copyist", 10.0), ("q.up", 8.0), ("q.in", 12.0)], "ring28", "q.in", -28);
    for s in ["graft", "copyist"] { d.way(&format!("in.{s}"), Cups, &format!("cup@{s}"), s, 5.0, 0.4, 4, -28); }
    d.way("cup.rebuild", Cups, "cup@rebuild", "rebuild", 5.0, 0.4, 3, -28);
    for (s, to) in [("graft", "cup@copyist"), ("copyist", "q.up")] { d.way(&format!("out.{s}"), Cups, &format!("{s}.0"), to, 5.0, 0.4, 4, -28); }
    d.way("rebuild.cup", Cups, "rebuild.0", "cup@graft", 5.0, 0.4, 2, -28);
    d.way("up21", Cups, "q.up", "r.in", 11.0, 0.4, 10, -28);
    d.way("graft.store", Lift, "graft.1", "store", 34.0, 0.5, 5, -28);
    d.way("rebuild.store", Lift, "rebuild.1", "store", 34.0, 0.5, 3, -28);
    // those who are not wanted: from the wall, and out of the back of the copyist
    d.way("chute.breaking", Chute, "vault.2", "fork", 18.0, 3.0, 5, -21);
    // (no slope goes that far: from the copyist to the fork, and on to the east side of the deck, they lie on a belt)
    d.way("copyist.mouth", Belt, "copyist.1", "fork", 18.0, 0.30, 9, -28);
    for (s, n) in [("jaws", 1), ("shredder", 1), ("cuber", 1), ("furnace", 2), ("forge", 2)] {
        let far = matches!(s, "cuber" | "forge") || kuro && s == "jaws";
        d.way(&format!("drop.{s}"), if far { Belt } else { Chute }, "fork", &format!("{s}.{n}"), if far { 22.0 } else { 8.0 }, if far { 0.30 } else { 3.0 }, if far { 6 } else { 4 }, deck);
    }
    // and those who were wanted after all: a claw has them out of the teeth, and up they go
    for (s, n) in [("jaws", 2), ("shredder", 2), ("forge", 3)] { d.way(&format!("{s}.wanted"), Cups, &format!("{s}.{n}"), "w.up", 6.0, 0.4, 3, deck); }
    d.way("wanted21", Cups, "w.up", "r.in", 26.0, 0.4, 20, deck);

    // ================================================================ limbs, and trunks that are nobody's
    if kuro {
        d.way("undoer.a.belt", Belt, "undoer.a.12", "p.wash", 6.0, 0.30, 7, -14);
    } else {
        d.way("undoer.a.belt", Belt, "undoer.a.12", "p.wash", 13.0, 0.30, 12, -14);
        d.way("undoer.b.belt", Belt, "undoer.b.12", "p.wash", 6.0, 0.30, 7, -14);
    }
    d.way("parts.wash", Chute, "p.wash", "scullery", 16.0, 3.0, 12, -14);
    d.way("parts.mouth", Chute, "p.wash", "mouth", 9.0, 3.0, 6, -14);
    d.way("pull.mouth", Chute, "pull.1", "mouth", 7.0, 3.0, 8, -14);
    d.way("mouth.hopper", Chute, "mouth", "hopper.2", 9.0, 3.0, 8, -28);
    d.way("wash.store", Line, "scullery.0", "store", 28.0, 0.467, 20, -28);
    d.way("wash.pegs", Line, "scullery.1", "pegs", 7.0, 0.467, 6, -28);
    d.way("pegs.store", Lift, "pegs.0", "store", 30.0, 0.5, 8, -28);
    d.way("pegs.rebuild", Belt, "pegs.1", "rebuild.2", 7.0, 0.30, 6, -28);
    // (the great mouth is higher than the pegs)
    d.way("pegs.mouth", Belt, "pegs.2", "mouth", 10.0, 0.30, 5, -28);
    d.way("pegs.wash", Belt, "pegs.3", "scullery.1", 6.0, 0.30, 3, -28);
    d.way("pegs.forge", Lift, "pegs.4", "forge.1", 20.0, 0.5, 3, -28);
    d.way("forge.pegs", Lift, "forge.4", "pegs.1", 20.0, 0.5, 3, -47);
    d.way("hopper.wash", Belt, "hopper.4", "scullery.1", 12.0, 0.30, 6, if kuro { -35 } else { -28 });

    // ================================================================ breaking
    d.way("yard.hopper", Chute, "yard.0", "hopper.1", 32.0, 3.0, 12, 0);
    d.way("hopper.jaws", Belt, "hopper.0", "jaws.1", 8.0, 0.30, 8, deck);
    d.way("hopper.shredder", Belt, "hopper.1", "shredder.1", 9.0, 0.30, 8, deck);
    d.way("hopper.cuber", Belt, "hopper.2", "b.north", 14.0, 0.30, 12, deck);
    d.way("belt.cuber", Belt, "b.north", "cuber.1", 8.0, 0.30, 8, deck);
    d.way("belt.mangle", Belt, "b.north", "mangle.1", 3.0, 0.30, 4, deck);
    d.way("hopper.furnace", Belt, "hopper.3", "furnace.1", 14.0, 0.30, 8, deck);
    d.way("jaws.heap", Chute, "jaws.1", "magnet", 9.0, 3.0, 6, deck);
    d.way("shredder.heap", Chute, "shredder.1", "magnet", 9.0, 3.0, 6, deck);
    d.way("jaws.furnace", Belt, "jaws.1", "furnace.1", 12.0, 0.30, 8, -47);
    d.way("shredder.furnace", Belt, "shredder.1", "furnace.1", 12.0, 0.30, 8, -47);
    d.way("magnet.furnace", Chute, "magnet.0", "furnace.1", 6.0, 3.0, 8, -47);
    d.way("magnet.hopper", Lift, "magnet.1", "hopper.1", 20.0, 0.5, 3, -47);
    d.way("cuber.stacker", Belt, "cuber.1", "stacker", 10.0, 0.20, 6, -47);
    d.way("mangle.stacker", Belt, "mangle.1", "stacker", 11.0, 0.20, 5, -47);
    d.way("stacker.store", Lift, "stacker.0", "store", 50.0, 0.5, 4, -47);
    d.way("stacker.yard", Lift, "stacker.0", "yard", 50.0, 0.5, 4, -47);
    d.way("stacker.furnace", Belt, "stacker.1", "furnace.3", 14.0, 0.30, 3, -47);
    d.way("stacker.forge", Belt, "stacker.2", "forge.1", 12.0, 0.30, 2, -47);

    // ================================================================ fire
    d.way("furnace.ladle", Lift, "furnace.0", "ladle", 6.0, 0.4, 2, -47);
    d.way("ladle.cast", Lift, "ladle.0", "cast", 6.0, 0.4, 2, -47);
    if d.has("book") { d.way("ladle.book", Lift, "ladle.1", "book.1", 9.0, 0.4, 2, -47); d.way("book.store", Lift, "book.1", "store", 44.0, 0.5, 3, deck); }
    d.way("cast.store", Lift, "cast.0", "store", 52.0, 0.6, 14, -47);
    d.way("cast.forge", Belt, "cast.1", "forge", 8.0, 0.25, 6, -47);
    d.way("cast.mangle", Lift, "cast.1", "mangle.2", 12.0, 0.5, 2, -47);
    d.way("forge.hang", Lift, "forge.0", "hang.2", 44.0, 0.6, 4, -47);
    d.way("forge.store", Lift, "forge.1", "store", 52.0, 0.6, 6, -47);
    d.way("forge.stacker", Belt, "forge.2", "stacker.1", 12.0, 0.30, 2, -47);

    // ================================================================ the row behind the Intake
    // (whoever has been weighed and stands on their own feet goes on on a round plate: out over the shaft, past the four who take off them what they have with them, and then down to the tongue. Whoever cannot
    // stand, and what is nobody, sinks through the floor behind the scales as ever)
    d.way("weigh.porter", Plate, "weigh.0", "porter", 21.0, 0.55, 6, 0);
    d.way("porter.magpie", Plate, "porter.0", "magpie", 0.6, 0.55, 1, 0);
    d.way("magpie.rattle", Plate, "magpie.0", "rattle", 5.0, 0.55, 3, 0);
    d.way("rattle.locks", Plate, "rattle.0", "locks", 0.6, 0.55, 1, 0);
    d.way("locks.receive", Plate, "locks.0", "receive", 38.0, 0.70, 12, 0);
    // (what they had comes along behind all of them, to the broker; and from there up into the Store on a wire, or, if it is somebody, up to the scales. What is of no use to anybody goes down a flap in the
    // floor behind him, and nobody has seen it go)
    d.tray("row.belt", "porter.1", "broker.1", 31.5, 0.42, &[("porter.1", 4.45), ("magpie.1", 9.6), ("rattle.1", 22.0), ("locks.1", 27.2)], 0);
    d.way("broker.store", Wire, "broker.1", "store", 30.0, 3.6, 12, 0);
    d.way("broker.hall", Wire, "broker.6", "weigh.2", 30.0, 2.4, 8, 0);

    // ---- the switches of the cups and chutes where everybody knows where they go
    let on: Vec<(&str, &str)> = d.on.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    Graph::new(d.posts.clone(), d.ways.clone(), d.nodes.clone(), &on)
}

/// How long a way is as long as nobody has laid it.
pub fn nominal(house: u8, id: &str) -> Option<f32> {
    let g = graph(house, &|_| None);
    g.find_way(id).map(|t| g.ways[t as usize].um as f32 / 1e6)
}
/// The ways out of a station that a deed means by such a number.
pub fn outs(g: &Graph, s: St, n: u8) -> Vec<Tr> {
    g.ways_out(s).filter(|t| g.mouth(*t, s).0 >> n & 1 == 1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both plans hold: everything gets somewhere, nothing bites its own tail, and there is a way from the street to every station and from every station out again.
    #[test]
    fn everything_gets_everywhere() {
        for house in [METRO, KURO] {
            let g = graph(house, &|_| None);
            let bad = g.check();
            assert!(bad.is_empty(), "{house}: {bad:#?}");
            println!("{house}: {} stations, {} ways, {} switches", g.posts.len(), g.ways.len(), g.nodes.len());
            // ---- out of the Line's first switch one gets to every station that has a dock
            for s in ["hang", "strip", "sorter", "gills", "interview", "undoer.a", "pull", "header", "drain", "lamps", "unwind", "hopper", "pegs", "rebuild", "jaws", "shredder", "mangle", "cuber", "furnace"] {
                for (n, id) in g.nodes.iter().enumerate().filter(|n| n.1.starts_with('S') || n.1.starts_with('J')) { assert!(g.leads(n as Nd, g.st(s)).is_some(), "{house}: from {id} nobody gets to {s}"); }
            }
            // ---- and with a cup under one to every one that takes heads
            for s in ["headline", "exam", "wipe", "quiet", "vault", "graft", "copyist", "rebuild", "header"] {
                for n in ["r.in", "r.down", "q.in", "q.up", "w.up"] { let k = g.nodes.iter().position(|q| q == n).expect(n); assert!(g.leads(k as Nd, g.st(s)).is_some(), "{house}: from {n} no head gets to {s}"); }
            }
            for (i, p) in g.posts.iter().enumerate() {
                if matches!(p.id, "tally" | "yard") { continue; }
                assert!(g.ways_in(i as St).next().is_some() || p.id == "weigh", "{house}: nothing ever gets to {}", p.id);
                assert!(g.ways_out(i as St).next().is_some() || p.id == "store", "{house}: nothing ever leaves {}", p.id);
            }
        }
    }
    /// Every station that has a machine has one that exists, and every way out of it has a number that its scores could mean.
    #[test]
    fn the_machines_are_there() {
        for house in [METRO, KURO] {
            for p in posts(house) { if !p.make.is_empty() && p.make != "copyist" { assert!(crate::station::by_id(p.make).is_some(), "there is no machine called {}", p.make); } }
        }
    }
    /// The Line is a ring: whoever is not called comes round again, and past every floor.
    #[test]
    fn whoever_is_not_called_comes_round_again() {
        for house in [METRO, KURO] {
            let g = graph(house, &|_| None);
            let mut f: crate::flow::Flow<()> = crate::flow::Flow::new(&g);
            let id = f.add(crate::flow::Where::Floor, None, ());
            f.put(id, g.tr("down.7"));
            let mut past = vec![];
            while let Some(h) = f.next(&g, 1_600_000) { if let crate::flow::Hap::Past(_, n) = h { past.push(g.nodes[n as usize].clone()); } }
            let round: f32 = g.ways.iter().filter(|w| w.main && w.kind == Kind::Rail && !w.id.starts_with("loop")).map(|w| w.um as f32 / 1000.0 / w.mm_s as f32).sum();
            println!("{house}: once round takes {:.1} minutes; past {past:?}", round / 60.0);
            assert!(past.iter().filter(|p| *p == "J7").count() >= 1 && (700.0..1300.0).contains(&round), "{round}");
        }
    }
}
