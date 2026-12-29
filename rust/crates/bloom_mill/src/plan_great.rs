//! The plan of the two great works, one to each of the two metropolises: which station stands in which box of which wall, and by which ways everybody and everything gets from one to the next. Plain data, like
//! `plan.rs`, and given to the same clockwork; what becomes of whom in there stands in `works_great.rs`, the ways one by one in `plan_great_ways.rs`, and what is made on which road in `plan_great_roads.rs`.
//!
//! House 2 is that of Meridian and house 3 that of Kurogane: `n & 1` is how it looks, `n >> 1` whether it is a great one. Both are the same plan to the letter; only the ways are a little longer or shorter.
//!
//! **The house is a pair of scales.** Down the left wall goes whoever is given up, a storey and a box at every stroke ([`ROWS`]); up the right wall comes what has been made of them ([`ROADS`]). Every
//! storey is one trade, every column is eight metres wide, A by the street and G by the fires:
//!
//! ```text
//!   the street > the slot > hang.a > the ring of -7 (coat and shoes, Auntie, the interview; once round under the square)
//!        A, B, X > rise > the wheels > a pier > a row > the teeth, or the door of the fire
//!        C       > rise > the small wheel > the drop > the ring of the floor > a press
//!        D       > rise > the small wheel > the skip, over the roof > the old lady's hat
//!        W       > the bath under the square > the express > hang.b > the Store
//!        M       > the Knife Edge: out of the frame, on to a table > the shaft > a road > the ring on 0 > Pickup
//!   heads: into a cup, on to the river, past everybody; after the third time round into the fire
//! ```
//!
//! What keeps it from locking: rings that are never filled, and each with a way out of it that is always open ([`Ring`]); rows and roads without a ring in them, whose last box always gives; frames and tables of which there
//! is a certain number and no more ([`FRAMES`], [`TABLES`]); and nobody waits in a through way.

use crate::flow::{circuit as c, Car, End, Graph, Kind, Nd, Runs, St, Stand, Stretch, Tr, Um, NO};
use crate::gears::{Gang, Gears, Ring, Wheel, CLEAR};
use crate::plan_great_roads::ROADS;
use crate::plan_great_ways::{OTHERS, RINGS, SIDINGS, SIDINGS_0, SPURS, WALLS};

/// The great works of Meridian and that of Kurogane.
pub const MERIDIAN: u8 = 2;
pub const KUROGANE: u8 = 3;
/// Its storeys, from the street down; the lowest is the floor on which the fires stand, and under that there is only a cellar.
pub const FLOORS: [i8; 8] = [0, -7, -14, -21, -28, -35, -42, -49];
/// What people there call them. The left wall and the right one do something of the same sort on each.
pub fn floor_name(floor: i8) -> &'static str {
    match floor { 14 | 7 => "under the roof", 0 => "the street", -7 => "Receiving", -14 => "Limbs", -21 => "Necks", -28 => "Veins", -35 => "Light", -42 => "Wire", -49 => "the Floor", -56 => "Under", _ => "over the roof" }
}
/// Frames, hung full or empty: whoever is hung up needs one, so it is also how many can hang there at once.
pub const FRAMES: usize = 160;
/// And tables for two, on which whoever is to be made into something goes up the right wall: so nobody is begun for whom there is none.
pub const TABLES: usize = 48;

/// The left wall, box by box, from the street to the fires: what stands on each storey. (On -21 the copyist has the last two, with a stage two storeys high; the great press stands before the two boxes that are empty by the street.)
pub const LEFT: &[(i8, [&str; 7])] = &[
    (0, ["porter", "magpie", "rattle", "locks", "broker", "receive", "hang.a"]),
    (-7, ["strip.a", "strip.b", "sorter.a", "sorter.b", "interview.a", "interview.b", "hang.c"]),
    (-14, ["undoer.a", "undoer.b", "undoer.c", "pull", "exam.b", "", ""]),
    (-21, ["headline", "header.a", "header.b", "header.c", "header.d", "copyist", ""]),
    (-28, ["exam.a", "wipe.a", "drain.a", "drain.b", "drain.c", "drain.d", "quiet"]),
    (-35, ["", "", "wipe.b", "lamps.a", "lamps.b", "lamps.c", "unwind.d"]),
    (-42, ["", "", "scullery.a", "scullery.b", "unwind.a", "unwind.b", "unwind.c"]),
    (-49, ["", "", "cuber.a", "cuber.b", "mangle", "jaws", "shredder"]),
];
/// The right wall, the same way round. What stands on a road is in [`ROADS`] as well; the others are the proving floor on 0, four old machines that serve the roads from beside them, and the rolls on the floor.
pub const RIGHT: &[(i8, [&str; 7])] = &[
    (0, ["graver.b", "graver.a", "round", "proof.b", "proof.a", "", "crossing.d"]),
    (-7, ["rasp.c", "saddler.a", "saddler.e", "rasp.e", "clasp.h", "", "rebuild.a"]),
    (-14, ["parlour", "saddler.b", "clasp.a", "rasp.d", "saddler.d", "rasp.b", "scullery.c"]),
    (-21, ["saddler.c", "graft.a", "crossing.a", "fitting", "crossing.b", "crossing.c", "clasp.g"]),
    (-28, ["graft.b", "harp", "clasp.c", "last.b", "last.d", "rasp.a", "clasp.f"]),
    (-35, ["", "", "clasp.d", "last.c", "husk.b", "last.a", "clasp.e"]),
    (-42, ["", "", "wipe.c", "husk.d", "husk.c", "clasp.b", "husk.a"]),
    (-49, ["", "", "stand.1", "stand.2", "stand.3", "stand.4", "stand.5"]),
];
/// What stands in the hall, under the square, in the street, or rides on a rail of its own; and five places at which there is no machine.
const HALL: &[(&str, i8)] = &[
    ("hat", 62), ("tally", 7), ("points", 14), ("regulator", 14), ("tuner", 7), ("weigh.a", 0), ("weigh.b", 0), ("hang.b", 0), ("pickup", 0), ("matron.a", 0), ("tailor", 0), ("usher.a", -7), ("usher.b", -7), ("usher.c", -7),
    ("gills", -7), ("matron.b", -7), ("control", -28), ("hopper.a", -42), ("hopper.b", -42), ("press.w", -49), ("press.e", -49), ("furnace.a", -49), ("furnace.b", -49), ("old", -49), ("ladle.a", -49), ("ladle.b", -49),
    ("magnet", -49), ("cast.a", -49), ("cast.b", -49), ("forge.a", -49), ("forge.b", -49), ("book", -49), ("two", -49), ("store", 0), ("lane", 0), ("lorry", 0), ("tank", -49), ("lock", -56),
];
/// The four rows down the left wall: what stands in their boxes, and every how many beats they go on by one.
pub const ROWS: [(&str, &[&str], u64); 4] = [
    ("row1", &["undoer.a", "header.a", "drain.a", "lamps.a", "unwind.a", "jaws"], 128),
    ("row2", &["undoer.b", "header.b", "drain.b", "lamps.b", "unwind.b", "shredder"], 128),
    ("row3", &["undoer.c", "header.c", "drain.c", "lamps.c", "unwind.c"], 128),
    ("row4", &["pull", "header.d", "drain.d", "unwind.d"], 256),
];
/// Which machine it is that stands there under such a name: its first word. (The two great presses are one make.)
pub fn make_of(id: &str) -> &'static str {
    const PLACES: [&str; 5] = ["store", "lane", "lorry", "tank", "lock"];
    let word = id.split('.').next().unwrap_or(id);
    if PLACES.contains(&word) { return ""; }
    if word == "press" { return "tower"; }
    names().find(|n| *n == word || n.split('.').next() == Some(word)).map_or("", |n| n.split('.').next().unwrap_or(n))
}
/// Every name there is in the house, once.
fn names() -> impl Iterator<Item = &'static str> {
    LEFT.iter().chain(RIGHT).flat_map(|r| r.1.iter().copied()).filter(|n| !n.is_empty()).chain(HALL.iter().map(|h| h.0))
}
/// Who runs it, by its make; and at the few places where two of a make are not run alike, by its name.
fn runs(id: &str, make: &str) -> Runs {
    match (id, make) {
        (_, "shredder" | "two") => Runs::Heads(2),
        ("clasp.d" | "clasp.e" | "clasp.f" | "clasp.g" | "last.b" | "last.c", _) => Runs::Heads(1),
        ("rasp.a" | "rasp.b" | "store", _) => Runs::Staff,
        (_, "weigh" | "receive" | "sorter" | "interview" | "tally" | "undoer" | "header" | "drain" | "exam" | "wipe" | "quiet" | "hopper" | "cuber" | "furnace" | "forge" | "magnet" | "broker") => Runs::Heads(1),
        (_, "crossing" | "fitting" | "parlour" | "proof" | "graver" | "pickup" | "tower" | "old" | "points" | "control" | "matron" | "tailor" | "tuner") => Runs::Heads(1),
        (_, "hang" | "strip" | "pull" | "lamps" | "unwind" | "rebuild" | "graft" | "book" | "mangle" | "ladle" | "porter" | "locks") => Runs::Staff,
        _ => Runs::Nobody,
    }
}
/// So many it keeps between two jobs.
fn keeps(id: &str, make: &str) -> u16 {
    match (id, make) { ("hang.a", _) => CLOAKROOM, ("hang.c", _) => 16, ("hang.b", _) => 8, (_, "hopper") => 24, (_, "magnet" | "furnace") => 16, (_, "old") => 60, ("headline", _) => 8, ("broker", _) => 60, ("pickup", _) => 64 + PARKED, _ => 0 }
}
/// So many empty frames may hang in the cloakroom by the street: two dozen of them in the light, and behind those as many as there have to be when hardly anybody comes. (If it had no room for one the walls would stand still.)
pub const CLOAKROOM: u16 = 112;
/// So many empty tables may stand behind Pickup, like coats, beside what lies in its doors.
pub const PARKED: u16 = 40;
/// The places at Pickup, as `station::place` has them: the little doors, the stands in the window, and hooks and shelves. What there is no room for in any of them stands behind the wall, where nobody sees it; and so do the tables.
pub const DOORS: std::ops::Range<u16> = 0..24;
pub const STANDS: std::ops::Range<u16> = 24..27;
pub const SHELVES: std::ops::Range<u16> = 27..64;
pub const BEHIND: std::ops::Range<u16> = 64..128;
pub const TABLED: std::ops::Range<u16> = 128..200;
/// Every place at which something is done. The bay says where in a wall: A to G are 1 to 7 on the left and 11 to 17 on the right; 0 stands free.
pub fn posts(_house: u8) -> Vec<Stand> {
    let mut v = vec![];
    let mut p = |id: &'static str, floor: i8, bay: u8| {
        let make = make_of(id);
        let circuit = match (id, floor) {
            // (what brings anything in, or gives it out: that is one mains, and the street's)
            ("weigh.a" | "weigh.b" | "hang.b" | "pickup" | "store" | "lane" | "lorry" | "lock", _) => c::FEED,
            (_, f) if f >= -7 => c::UPPER,
            (_, f) if f >= -28 => c::HEADS,
            _ => c::FOUNDRY,
        };
        let long = match make { "ladle" | "magnet" => 24.0, "proof" if id == "proof.a" => 13.4, _ => 0.0 };
        v.push(Stand { id, make, floor, bay, circuit, runs: runs(id, make), keeps: keeps(id, make), long });
    };
    for (side, wall) in [(0, LEFT), (10, RIGHT)] { for (floor, row) in wall { for (k, id) in row.iter().enumerate().filter(|r| !r.1.is_empty()) { p(id, *floor, side + 1 + k as u8); } } }
    for (id, floor) in HALL { p(id, *floor, 0); }
    v
}

/// Who takes the place of a station of a town works when that is drawn anew as a great one: the old name, and the new one. Whoever is built into it, stands at its lever or is in the middle of something there goes with it. None may be
/// missing, or they are nowhere, and nobody has said a word.
pub const HEIRS: &[(&str, &str)] = &[
    ("weigh", "weigh.a"), ("store", "store"), ("yard", "lane"), ("receive", "receive"), ("hang", "hang.a"), ("strip", "strip.a"), ("sorter", "sorter.a"), ("gills", "gills"), ("interview", "interview.a"), ("tally", "tally"),
    ("undoer.a", "undoer.a"), ("undoer.b", "undoer.b"), ("pull", "pull"), ("header", "header.a"), ("drain", "drain.a"), ("lamps", "lamps.a"), ("unwind", "unwind.a"), ("headline", "headline"), ("exam", "exam.a"), ("wipe", "wipe.a"),
    // (she who has counted faces all her life hands them over the counter now; what lay on the pegs and in the stack finds its way by itself: `heir_way`)
    ("quiet", "quiet"), ("vault", "pickup"), ("scullery", "scullery.a"), ("pegs", "scullery.a"), ("rebuild", "rebuild.a"), ("graft", "graft.b"), ("copyist", "copyist"), ("hopper", "hopper.a"), ("shredder", "shredder"), ("jaws", "jaws"),
    ("book", "book"), ("mangle", "mangle"), ("cuber", "cuber.a"), ("furnace", "furnace.a"), ("ladle", "ladle.a"), ("cast", "cast.a"), ("forge", "forge.a"), ("stacker", "mangle"), ("magnet", "magnet"), ("porter", "porter"),
    ("magpie", "magpie"), ("rattle", "rattle"), ("locks", "locks"), ("broker", "broker"),
];
pub fn heir(old: &str) -> Option<&'static str> {
    HEIRS.iter().find(|h| h.0 == old).map(|h| h.1)
}

/// What is being put together.
struct Draft<'a> {
    posts: Vec<Stand>,
    nodes: Vec<String>,
    ways: Vec<Stretch>,
    on: Vec<(String, String)>,
    /// which of two numbers holds in this house
    look: usize,
    long: &'a dyn Fn(&str) -> Option<f32>,
}
/// `22.6|17.8`: metres in the one house and in the other.
fn both(s: &str) -> [f32; 2] {
    let n = |s: &str| s.parse::<f32>().unwrap_or_else(|_| panic!("\"{s}\" is no number of metres"));
    s.split_once('|').map_or_else(|| [n(s); 2], |(a, b)| [n(a), n(b)])
}
/// A chain: its joints, and what is written between them.
fn chain(s: &str) -> Vec<(&str, &str, &str)> {
    let v: Vec<&str> = s.split_whitespace().collect();
    v.windows(3).step_by(2).map(|w| (w[0], w[1].trim_matches('-'), w[2])).collect()
}
/// So far apart things are on a way, so that they do not touch: frames and tables hang three metres and a half high, and where it goes straight up or down that is what counts. And if the first stands, do all stand?
fn apart(kind: Kind, steep: bool) -> (f32, bool, u8) {
    match kind {
        Kind::Rail | Kind::Drop => (if steep { 3.8 } else { 2.4 }, false, c::RAIL),
        Kind::Belt => (0.9, false, c::BELTS),
        // (the river has a cup for every four beats)
        Kind::Cups => (1.9, true, c::HEADS),
        Kind::Chute => (0.5, false, c::CHUTES),
        Kind::Lift => (if steep { 3.8 } else { 2.0 }, true, c::LIFTS),
        Kind::Wire => (0.7, false, c::LIFTS),
        Kind::Line => (1.1, false, c::LIFTS),
        Kind::Plate => (1.4, false, c::BELTS),
        Kind::Pipe => (1.0, false, c::LIFTS),
    }
}
/// Whoever waits before a switch for somebody who goes past waits so far before it: a frame is a metre and six tenths wide, a table two tenths more, and a head in a cup less than a metre.
const WAITS: f32 = 1.7;
const WAITS_TABLE: f32 = 1.9;
const WAITS_CUP: f32 = 1.0;
const OUT: [&str; 8] = ["out.0", "out.1", "out.2", "out.3", "out.4", "out.5", "out.6", "out.7"];
const IN: [&str; 4] = ["in", "in.1", "in.2", "in.3"];
fn um(m: f32) -> Um {
    // (to the millimetre)
    (m as f64 * 1e3).round() as Um * 1000
}
impl Draft<'_> {
    fn find(&self, id: &str) -> Option<St> {
        self.posts.iter().position(|p| p.id == id).map(|i| i as St)
    }
    /// A station, and which of its ways out or in it is (`header.a.1`); else a switch, made when it is first spoken of. (`stand.1` is a station, and `seat.1` a switch.)
    fn end(&mut self, id: &str) -> (End, u8) {
        if let Some(s) = self.find(id) { return (End::At(s), 0); }
        if let Some((a, n)) = id.rsplit_once('.') { if let (Some(s), Ok(n)) = (self.find(a), n.parse::<u8>()) { return (End::At(s), n); } }
        let n = self.nodes.iter().position(|n| n == id).unwrap_or_else(|| { self.nodes.push(id.into()); self.nodes.len() - 1 });
        (End::Node(n as Nd), 0)
    }
    /// A way, as long as it is written down, or as long as it has been laid.
    fn way(&mut self, id: &str, kind: Kind, [from, to]: [&str; 2], m: [f32; 2], v: f32, floor: i8, car: Car, steep: bool) -> &mut Stretch {
        let ((a, out), (b, into)) = (self.end(from), self.end(to));
        let m = (self.long)(id).unwrap_or(m[self.look]).max(0.5);
        let (pitch, rigid, circuit) = apart(kind, steep);
        self.ways.push(Stretch {
            id: id.into(), kind, from: a, to: b, outs: 1 << out,
            off: if matches!(a, End::At(_)) { OUT[out as usize] } else { "" },
            into: if matches!(b, End::At(_)) { IN[into as usize] } else { "" },
            um: um(m), mm_s: (v * 1000.0).round() as u32, pitch: um(pitch), cap: ((m / pitch) as u32 + 1).min(255) as u8, rigid, main: false, circuit, floor, mouths: vec![], car, line: 0, through: false, fall: [0; 2],
        });
        self.ways.last_mut().expect("it has just been laid")
    }
    /// The number of the way that has been laid last.
    fn last(&self) -> Tr {
        self.ways.len() as Tr - 1
    }
    fn tr(&self, id: &str) -> Tr {
        self.ways.iter().position(|w| w.id == id).unwrap_or_else(|| panic!("no way called {id}")) as Tr
    }
    fn node(&mut self, id: &str) -> Nd {
        match self.end(id).0 { End::Node(n) => n, End::At(_) => panic!("{id} is no switch") }
    }
}
/// What a way in a chain is called: after the joint at which it ends. `ring7.strip.a` ends at the switch before that station, `ring7.strip.a.on` at the one behind it; `R7.cross` is only called `cross`.
fn called(ring: &str, joint: &str) -> String {
    if joint == "cup@old" { return format!("{ring}.slot"); }
    if let Some(s) = joint.strip_prefix("cup@") { return format!("{ring}.{s}"); }
    if let Some(s) = joint.strip_suffix("@cup") { return format!("{ring}.{s}.on"); }
    if let Some(s) = joint.strip_prefix('@') { return format!("{ring}.{s}"); }
    if let Some(s) = joint.strip_suffix('@') { return format!("{ring}.{s}.on"); }
    format!("{ring}.{}", ["R7.", "G.", "S.", "F.", "Q."].iter().find_map(|p| joint.strip_prefix(p)).unwrap_or(joint))
}

/// The plan of a great house. `long` says how many metres long a way has been laid; where it says nothing it is as long as it was drawn.
pub fn graph(house: u8, long: &dyn Fn(&str) -> Option<f32>) -> Graph {
    let mut d = Draft { posts: posts(house), nodes: vec![], ways: vec![], on: vec![], look: (house & 1) as usize, long };
    let (mut rings, mut wheels, mut gangs): (Vec<Ring>, Vec<Wheel>, Vec<Gang>) = Default::default();

    // ================================================================ the rings, once round each
    for (ring, joints) in RINGS {
        // (metres a second; and in which storey: the river goes through all of them, and belongs to each where it goes past its machines)
        let (kind, v, floor) = match *ring { "ring7" | "square" => (Kind::Rail, 0.5, -7), "floor" => (Kind::Rail, 0.5, -49), "ring0" => (Kind::Rail, 0.8, 0), "great" => (Kind::Rail, 0.485, 14), "small" => (Kind::Rail, 0.487, 7), _ => (Kind::Cups, 0.41, 0) };
        let mut ways = vec![];
        for (n, (a, m, b)) in chain(joints).into_iter().enumerate() {
            let id = if *ring == "square" { format!("square.{}", n + 1) } else { called(ring, b) };
            // (an empty frame that finds the way over the deck taken goes once round on 0 with the tables)
            let car = match *ring { "river" => Car::Cup, "ring0" => Car::Both, _ => Car::Frame };
            let past = b.trim_start_matches("cup@").trim_end_matches("@cup").trim_start_matches("off.");
            let floor = if *ring == "river" { d.find(past).map_or(floor, |s| if past == "old" { -42 } else { d.posts[s as usize].floor }) } else { floor };
            d.way(&id, kind, [a, b], both(m), v, floor, car, false).main = true;
            ways.push(d.last());
            d.on.push((a.into(), id));
        }
        match *ring {
            "great" | "small" => {
                let hooks: u16 = if *ring == "great" { 48 } else { 36 };
                let all: f64 = ways.iter().map(|t| d.ways[*t as usize].um as f64).sum();
                let mut at = 0.0;
                let from = ways.iter().map(|t| { let f = at; at += d.ways[*t as usize].um as f64 / all * hooks as f64; f }).collect();
                for t in &ways { let w = &mut d.ways[*t as usize]; w.pitch = (all / hooks as f64) as Um; w.cap = ((w.um / w.pitch) as u8 + 1).min(hooks as u8); w.rigid = true; }
                wheels.push(Wheel { id: ring, ways, from, hooks, after: if *ring == "great" { 0 } else { 2 }, ..Wheel::default() });
            }
            _ => rings.push(Ring { id: ring, ways, limit: match *ring { "ring7" | "floor" => 40, "square" => 60, "ring0" => 34, _ => 110 }, ..Ring::default() }),
        }
    }

    // ================================================================ from the rings into the stations beside them, and back
    for (list, ring, v, car) in [(SIDINGS, "", 0.5, Car::Frame), (SIDINGS_0, "ring0", 0.6, Car::Table)] {
        for x in list.split(" ; ") {
            let v3: Vec<&str> = x.split_whitespace().collect();
            let [s, a, b] = v3[..] else { panic!("\"{x}\": a station, metres in and metres out") };
            let post = d.posts[d.find(s).unwrap_or_else(|| panic!("no station called {s}")) as usize].clone();
            // (the wheel with the empty frames has the belt from the tongue at its front, and the rail at its side)
            d.way(&format!("in.{s}"), Kind::Rail, [&format!("@{s}"), &if s == "hang.c" { "hang.c.1".to_string() } else { s.to_string() }], both(a), v, post.floor, car, false);
            let i = d.last();
            d.way(&format!("out.{s}"), Kind::Rail, [s, &format!("{s}@")], both(b), v, post.floor, car, false);
            let o = d.last();
            let ring = if !ring.is_empty() { ring } else if s == "gills" { "square" } else if post.floor == -7 { "ring7" } else { "floor" };
            let st = d.find(s).unwrap_or(NO);
            if let Some(r) = rings.iter_mut().find(|r| r.id == ring) { r.own.extend([i, o]); r.posts.push(st); }
        }
    }
    for x in SPURS.split(" ; ") {
        let (s, m) = x.split_once(' ').unwrap_or_else(|| panic!("\"{x}\": a station, and metres"));
        let floor = d.posts[d.find(s).unwrap_or_else(|| panic!("no station called {s}")) as usize].floor;
        for (id, ends) in [(format!("in.{s}"), [format!("cup@{s}"), s.to_string()]), (format!("out.{s}"), [s.to_string(), format!("{s}@cup")])] {
            d.way(&id, Kind::Cups, [&ends[0], &ends[1]], both(m), 0.4, floor, Car::Cup, false).cap = 3;
            let t = d.last();
            if let Some(r) = rings.iter_mut().find(|r| r.id == "river") { r.own.push(t); }
        }
    }

    // ================================================================ what goes with the walls
    for (name, joints) in WALLS {
        let (word, k) = name.split_at(name.len() - 1);
        let car = if word == "road" { Car::Table } else { Car::Frame };
        let links = chain(joints);
        let mut ways = vec![];
        for (n, (a, m, b)) in links.iter().enumerate() {
            let floor_of = |d: &Draft, s: &str| d.find(s).map(|s| d.posts[s as usize].floor);
            // (a pier's places are called after the storey one hangs before: 14, 7, 0; a row's ways after the storey they leave, and they belong to the one to which they go; a road's to the lower of the two)
            let (id, floor) = match word {
                "pier" => { let f: i8 = a.rsplit('.').next().and_then(|n| n.parse().ok()).unwrap_or(0); (format!("{name}.{f}"), f - 7) }
                "row" if n == 0 => (format!("{name}.in"), -14),
                "row" => { let f = floor_of(&d, a).unwrap_or(0); (format!("{name}.{}", -f), floor_of(&d, b).unwrap_or(-42)) }
                _ if n == 0 => (format!("in.{b}"), if matches!(k, "2" | "3" | "4") { -49 } else { floor_of(&d, b).unwrap_or(0) }),
                _ => { let f = floor_of(&d, a).unwrap_or(0); (if n + 1 == links.len() { format!("{name}.end") } else { format!("{name}.{}", -f) }, f) }
            };
            let legs: Vec<[f32; 2]> = m.split('/').map(both).collect();
            let look = d.look;
            let all = legs.iter().fold([0.0; 2], |s, l| [s[0] + l[0], s[1] + l[1]]);
            // (into the first box out of the place where they wait, or into the corner by the fires, they go when the others go in; and off a road when the others go out to the edge)
            let early = id.ends_with(".end");
            let edge = (d.long)(&format!("{id}@fall"));
            let w = d.way(&id, Kind::Drop, [a, b], all, 1.2, floor, car, false);
            w.cap = 1;
            // (where it has been laid, whoever has laid it says how far along it the edge is: a frame that comes off a dock has farther to go to it than was measured from the gate)
            if let [a, f, _] = legs[..] { w.fall = [um(edge.unwrap_or(a[look])).min(w.um), um(f[look])]; w.fall[1] = w.fall[1].min(w.um - w.fall[0]); } else if early { w.fall = [w.um, 0]; }
            ways.push(d.last());
        }
        match word {
            "pier" => gangs.push(Gang { id: ROWS[gangs.len()].0, ways, posts: vec![], every: ROWS[gangs.len()].2, road: false, gates: vec![] }),
            "row" => { let g = gangs.iter().position(|g| g.id == *name).unwrap_or_else(|| panic!("{name} has no pier")); gangs[g].ways.extend(ways); gangs[g].posts = ROWS[g].1.iter().filter_map(|s| d.find(s)).collect(); }
            _ => { let r = ROADS.iter().find(|r| r.id == *name).unwrap_or_else(|| panic!("no road called {name}")); gangs.push(Gang { id: r.id, ways, posts: r.boxes.iter().filter_map(|b| d.find(b.station)).collect(), every: 128, road: true, gates: vec![] }) }
        }
    }

    // ================================================================ and all the others
    for (kind, v, list) in OTHERS {
        let kind = match *kind { "Rail" => Kind::Rail, "Lift" => Kind::Lift, "Drop" => Kind::Drop, "Cups" => Kind::Cups, "Plate" => Kind::Plate, "Belt" => Kind::Belt, "Wire" => Kind::Wire, "Chute" => Kind::Chute, "Line" => Kind::Line, "Pipe" => Kind::Pipe, k => panic!("there is no such way: {k}") };
        for x in list.split(" ; ") {
            let mut v4 = x.split_whitespace();
            let (Some(id), Some(ends), Some(m)) = (v4.next(), v4.next(), v4.next()) else { panic!("\"{x}\": what is it called, from where to where, and how long?") };
            let (a, b) = ends.split_once('>').unwrap_or_else(|| panic!("\"{x}\": from where to where?"));
            // (what goes to the heap lies under the magnet)
            let b = if b == "heap" { "magnet" } else { b };
            let (mut floor, mut cap, mut car, mut steep) = (0i8, 0u8, match kind { Kind::Rail | Kind::Drop => Car::Frame, Kind::Cups => Car::Cup, _ => Car::Any }, false);
            for w in v4 { match w { "table" => car = Car::Table, "both" => car = Car::Both, "frame" => car = Car::Frame, "^" => steep = true, "stroke" => {} _ => if let Some(n) = w.strip_prefix("cap") { cap = n.parse().unwrap_or(1); } else if let Some(n) = w.strip_prefix('f') { floor = n.parse().unwrap_or(0); } } }
            let w = d.way(id, kind, [a, b], both(m), *v, floor, car, steep);
            if cap > 0 { w.cap = w.cap.min(cap); }
            // (the empty frames of the first two rows go out to the lane when the others go out to the edge)
            if kind == Kind::Drop { (w.cap, w.fall) = (1, [w.um, 0]); }
        }
    }
    // (what the four behind the Intake put down on the belt goes along behind them, and they lie close on it)
    let by: Vec<(St, u8, Um)> = [("porter", 0.4f32), ("magpie", 5.7), ("rattle", 13.7), ("locks", 21.7)].iter().filter_map(|(s, m)| Some((d.find(s)?, 2, um((d.long)(&format!("row.belt@{s}")).unwrap_or(*m))))).collect();
    let t = d.tr("row.belt");
    let w = &mut d.ways[t as usize];
    (w.pitch, w.cap, w.mouths) = (um(0.42), ((w.um / um(0.42)) as usize + 1).min(120) as u8, by.into_iter().map(|m| (m.0, m.1, m.2.min(w.um))).collect());

    // ================================================================ which of them go together, and what is shut for them
    for (row, way) in [("row1", "jaws.home"), ("row2", "shredder.home")] { let t = d.tr(way); if let Some(g) = gangs.iter_mut().find(|g| g.id == row) { g.ways.push(t); } }
    for (id, nodes) in GATES { let v: Vec<Nd> = nodes.iter().map(|n| d.node(n)).collect(); if let Some(g) = gangs.iter_mut().find(|g| g.id == *id) { g.gates = v; } }
    if let Some(r) = rings.iter().position(|r| r.id == "square") { if let Some(s) = rings.iter_mut().find(|r| r.id == "ring7") { s.with = Some((r as u8, 54)); } }
    // (whoever comes over the deck goes before whoever comes up from the floor: at the door of the cloakroom)
    let t = d.tr("over.home");
    d.ways[t as usize].main = true;
    waits(&mut d, &wheels, &gangs);

    let on: Vec<(&str, &str)> = d.on.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let mut g = Graph::new(d.posts.clone(), d.ways.clone(), d.nodes.clone(), &on);
    g.gears = Some(Box::new(Gears::of(rings, wheels, gangs, &g.ways, g.nodes.len(), g.posts.len())));
    g
}
/// The switches that have to be clear before a row or a road moves: where something rises through a track, and where it comes out at.
const GATES: &[(&str, &[&str])] = &[
    ("row1", &["P1.14", "W1"]), ("row2", &["P2.14", "W2"]), ("row3", &["P3.14", "E3"]), ("row4", &["P4.14"]),
    ("road1", &["Q.34"]), ("road2", &["B74", "V7"]), ("road3", &["B66", "V14"]), ("road4", &["B58"]), ("road5", &["Q.42"]), ("road6", &["Q.50"]), ("road7", &["Q.58"]),
];
/// Where people in frames, tables, or heads come together out of several ways, whoever has to wait waits so far before that place that nobody touches them; and so many as there is room for behind that wait on each.
fn waits(d: &mut Draft, wheels: &[Wheel], gangs: &[Gang]) {
    let gate: Vec<Nd> = gangs.iter().flat_map(|g| g.gates.iter().copied()).collect();
    let walls: Vec<Tr> = gangs.iter().flat_map(|g| g.ways.iter().copied()).collect();
    let rims: Vec<Tr> = wheels.iter().flat_map(|w| w.ways.iter().copied()).collect();
    let on_a_rim: Vec<End> = rims.iter().map(|t| d.ways[*t as usize].from).collect();
    let carried = |w: &Stretch| w.car != Car::Any;
    let into: Vec<usize> = (0..d.nodes.len()).map(|n| d.ways.iter().filter(|w| carried(w) && w.to == End::Node(n as Nd)).count()).collect();
    let many: Vec<bool> = (0..d.nodes.len()).map(|n| d.ways.iter().filter(|w| carried(w) && w.from == End::Node(n as Nd)).count() > 1).collect();
    for i in 0..d.ways.len() {
        let t = i as Tr;
        if walls.contains(&t) || rims.contains(&t) || !carried(&d.ways[i]) { continue; }
        let w = &d.ways[i];
        let meets = matches!(w.to, End::Node(n) if into[n as usize] > 1 || gate.contains(&n)) || on_a_rim.contains(&w.to);
        let line = match (meets, w.car) { (false, _) => 0, (_, Car::Cup) => um(WAITS_CUP), (_, Car::Frame) => um(WAITS), _ => um(WAITS_TABLE) }.min(w.um);
        // (a way so short that whoever waited at its end would still stand in the switch at its beginning is no place to wait in: one sets out on it only when there is room behind it)
        let through = matches!(w.from, End::Node(_)) && w.um < line + um(WAITS) && !w.main;
        let line = if through { 0 } else { line };
        // (and from a switch at which others go by, whoever waits on it has to be out of their way as well)
        let clear = if matches!(w.from, End::Node(n) if gate.contains(&n)) { CLEAR } else if matches!(w.from, End::Node(n) if many[n as usize]) && w.car != Car::Cup { um(WAITS) } else { 0 };
        let (cap, main) = (w.cap, w.main);
        let places = (w.um.saturating_sub(line + clear) / w.pitch + 1).min(255) as u8;
        let w = &mut d.ways[i];
        (w.line, w.through) = (line, through);
        // (behind a gate there is one place more than anybody may wait in: it is that of whoever comes up through there)
        if clear == CLEAR { w.cap = cap.min(places.saturating_add(1)); } else if !main { w.cap = cap.min(places); }
    }
}
