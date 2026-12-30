//! Everything of a scrap works that is under way, and everything that is kept there between two jobs: whoever hangs on the Line, the heads that go round over the galleries in
//! their cups, what lies on the belts and slides down the chutes, the hoists, the wire with the baskets, the rope with the washing; and the racks, the pegs, the stack, the crop.
//!
//! What is where the simulation says ([`Look::ways`], [`Look::kept`](bloom_core::life::mill::look::Look)), twenty times a second; what lies between is a matter of `bloom_mill::ride`,
//! and what the ways themselves look like one of `bloom_mill::ways`. Nothing is decided here. `works.rs` calls this twice in every picture: before people are drawn, for those whom
//! something has hold of ([`Moment::holds`]), and after, for everything else.
//!
//! What it costs is what is to be seen of it. All ways of a floor, with everything on them that is alike (cups, trays, pegs, baskets), are one model, of which only what moves is
//! said anew; a frame has a model of its own, but only as long as somebody can see it. Whoever hangs behind a wall hangs there, and swings not.

use crate::cast::meets_box;
use crate::great;
use crate::heads::round_it;
use crate::laps::fine;
use crate::mill::{Cooked, Floor, Kind};
use crate::milled::Milled;
use crate::works::{light_of, Here, Moment, WAY};
use crate::works_many::{self, as_drawn, as_due, as_hung, Look, Many};
use bloom_core::anim::habit::{habit, Habit};
use bloom_core::anim::held::Tug;
use bloom_core::anim::own::About;
use bloom_core::civ::canvas::KEEP;
use bloom_core::civ::own::kit::Work;
use bloom_core::civ::own::mill::{self, numbers};
use bloom_core::civ::plan::Order;
use bloom_core::civ::style::{style_as, KURO, METRO};
use bloom_core::droid::pressed::mould;
use bloom_core::droid::Seat;
use bloom_core::life::mill::look::{theirs, Piece, Seen};
use bloom_core::life::mill::Ware;
use bloom_core::life::person::Id;
use bloom_core::rng::{hash01, Rng};
use bloom_core::world::block::{boxes, AIR};
use bloom_core::world::chunk::Reader;
use bloom_mill::body::{Ask, Held, Mask, Part as Limbs, J};
use bloom_mill::dice::{mix, stir, Dice};
use bloom_mill::flow::{End, Kind as Goes, St, Tok, Tr};
use bloom_mill::plan;
use bloom_mill::ride::{between, wrap, yaw_of, At, Lay, Net, Runs, Soft, Swing, Told, Trail};
use bloom_mill::rig::{Frame, Pose, Rig};
use bloom_mill::shown::between as part_way;
use bloom_mill::station::{cradle, cup, hanger, picker, porter_score as porter, Job, Now, Spec};
use bloom_mill::ways::{self, Carrier, Rows, LINK, TRAY};
use bloom_mill::works::What;
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, Mat3, Quat, Vec3};
use rustc_hash::FxHashMap;
use std::sync::Arc;

/// Whoever is nearer than that is worked out in every picture, metres.
const NEAR: f32 = 15.0;
/// So far down from the rail there is the middle of whoever hangs in a frame.
const MIDDLE: f32 = 1.75;

// ------------------------------------------------------------------------------------------ the ways as they are built

/// What there is more than one of on a way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bears { On(Carrier), Heap }
/// So many of them, as parts of a model: from which part on, how many there is room for, and how many parts each of them has.
#[derive(Clone, Copy, Debug)]
struct Pool { what: Bears, from: usize, n: usize, per: usize }
/// How one of them stands: where its parts are when it has something in its fingers, and when it has not; and which of them shine.
struct Shape { shut: Vec<Affine3A>, open: Vec<Affine3A>, glows: Vec<bool> }
impl Shape {
    fn of(r: &Rig, opens: &[(&str, f32)], gone: &[&str]) -> Shape {
        let one = |open: bool| {
            let mut p = r.still();
            if open {
                for (n, deg) in opens { if let Some(b) = r.has(n) { p.turn(b, Vec3::X, *deg); } }
                for n in gone { if let Some(b) = r.has(n) { p.grow[b as usize] = Vec3::ZERO; } }
            }
            r.solve(&p, &[]).bones
        };
        Shape { shut: one(false), open: one(true), glows: (0..r.bones.len()).map(|b| r.lamps.iter().any(|l| l.bone as usize == b)).collect() }
    }
}
/// One of the models that the ways of a house are.
struct Part {
    kind: Kind,
    lo: Vec3,
    hi: Vec3,
    /// what runs on them, turns, is thrown and swells
    rows: Rows,
    /// where its parts are when nothing is done to them
    rests: Vec<Affine3A>,
    pools: Vec<Pool>,
}
/// All there is to be known of a house's ways without looking at it.
struct Yard {
    net: Net,
    /// is there anything to be seen of it? and which of the models is it in?
    drawn: Vec<bool>,
    of: Vec<u8>,
    shapes: FxHashMap<Bears, Shape>,
    /// the belts, as whoever walks into them finds them
    beds: Vec<Bed>,
}
/// So much of a belt as is straight: how much room that takes up in the house, and which way it goes.
struct Bed {
    tr: Tr,
    lo: Vec3,
    hi: Vec3,
    way: Vec3,
}
/// All the belts of a house in pieces no longer than half a pace.
fn beds(net: &Net, drawn: &[bool]) -> Vec<Bed> {
    let mut v = vec![];
    for (t, w) in net.ways.iter().enumerate().filter(|q| q.1.kind == Goes::Belt && drawn[q.0]) {
        let n = (w.long() / 0.5).ceil().max(1.0) as i32;
        for i in 0..n {
            let (a, b) = (w.at(w.long() * i as f32 / n as f32).0, w.at(w.long() * (i + 1) as f32 / n as f32).0);
            let way = (b - a).normalize_or(Vec3::Z);
            let wide = if w.id == bloom_mill::works::TRAY { ways::NARROW } else { ways::WIDE };
            let side = Vec3::new(way.z, 0.0, -way.x).normalize_or(Vec3::X).abs() * (wide * 0.5 + 0.06);
            let (lo, hi) = (a.min(b) - side, a.max(b) + side);
            v.push(Bed { tr: t as Tr, lo: lo - Vec3::Y * 0.24, hi, way });
        }
    }
    v
}
enum Came { Yard(Arc<Yard>, usize), Part(usize, Arc<Part>, Option<Cooked>), Scrap(Kind, Cooked) }

/// Is there anything of the house at a place in its own room?
fn stands(n: u8) -> Box<dyn Fn(Vec3) -> bool> {
    if let Some(g) = great::known(n) { return Box::new(move |p| (g.solid)(p)); }
    Box::new(stands_in_a_town(n))
}
fn stands_in_a_town(n: u8) -> impl Fn(Vec3) -> bool {
    let h = numbers::house(n);
    let order = Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { KURO } else { METRO }, tier: 2, seed: 7, attached: [false; 4], w: h.w, d: h.d, look: 0, wear: 0, fit: None };
    let (mut r, style) = (Rng::new(5), style_as(order.culture, 2, 0, 3));
    let mut k = Work::new(&order, &style, h.w, h.d, &mut r);
    mill::draw(&mut k, h);
    let c = k.c;
    let v = std::cell::RefCell::new(vec![]);
    move |p| {
        let q = p.floor();
        let s = c.get(q.x as i32, q.y as i32, q.z as i32);
        // (round it there is rock, as far down as it goes)
        if s == KEEP { return p.y < -0.5; }
        if s == AIR { return false; }
        let (mut v, f) = (v.borrow_mut(), p - q);
        boxes(s, 0, &mut v);
        v.iter().any(|b| f.x >= b[0] && f.y >= b[1] && f.z >= b[2] && f.x <= b[3] && f.y <= b[4] && f.z <= b[5])
    }
}
/// The names of the models: the engine wants them to last.
const PART: &str = "ways";
const SCRAP: &str = "scrap";
pub const FRAME: &str = "hanger";

/// Everything that is alike, once.
fn shapes(s: &Spec) -> (FxHashMap<Bears, Shape>, FxHashMap<Bears, Rig>) {
    let (mut a, mut b) = (FxHashMap::default(), FxHashMap::default());
    for c in Carrier::ALL {
        let r = ways::carrier(c, s);
        a.insert(Bears::On(c), Shape::of(&r, &[("f0", 34.0), ("f1", 34.0), ("f2", 34.0)], &["goods"]));
        b.insert(Bears::On(c), r);
    }
    let r = (1..ways::HEAPS).fold(ways::heap(0), |r, i| r.beside(&ways::heap(i)));
    a.insert(Bears::Heap, Shape { shut: vec![Affine3A::IDENTITY], open: vec![Affine3A::IDENTITY], glows: vec![false] });
    b.insert(Bears::Heap, r);
    (a, b)
}
/// The whole of it, on a thread of its own: `known` are the models that are there already, `eye` from where one looks in the house's room. What is nearest comes first.
fn builds(n: u8, known: Vec<Kind>, eye: Vec3, to: Sender<Came>) {
    let (net, drawn) = match great::known(n) {
        Some(g) => (g.net.clone(), g.drawn.clone()),
        None => {
            let laid = mill::layout(n);
            let g = plan::graph(n, &|id| laid.long(id));
            (Net::new(&g, &|id| laid.way(id).filter(|c| c.drawn).map(|c| c.track.clone())), g.ways.iter().map(|w| laid.way(&w.id).is_some_and(|c| c.drawn)).collect::<Vec<bool>>())
        }
    };
    let spec = Spec { variant: 0, house: great::black(n), long: 1.0 };
    let (forms, rigs) = shapes(&spec);
    let mut groups: Vec<Vec<Tr>> = if great::is(n) { ways::stretches(&net) } else { ways::groups(&net) }.into_iter().map(|q| q.1.into_iter().filter(|t| drawn[*t as usize]).collect::<Vec<_>>()).filter(|v| !v.is_empty()).collect();
    let far = |v: &Vec<Tr>| v.iter().map(|t| net.way(*t).track.near(eye)).map(|q| q.1).fold(f32::MAX, f32::min);
    groups.sort_by(|a, b| far(a).total_cmp(&far(b)));
    let mut of = vec![0u8; net.ways.len()];
    for (i, v) in groups.iter().enumerate() { for t in v { of[*t as usize] = i as u8; } }
    let all = groups.len();
    let beds = beds(&net, &drawn);
    let yard = Arc::new(Yard { net, drawn, of, shapes: forms, beds });
    if to.send(Came::Yard(yard.clone(), all)).is_err() { return; }
    // ---- a heap that lies somewhere by itself
    for i in 0..ways::HEAPS {
        let kind = Kind { make: SCRAP, variant: i as u8, house: 0, long: 0 };
        if known.contains(&kind) { continue; }
        let r = ways::heap(i);
        let (lo, hi) = r.bounds();
        if to.send(Came::Scrap(kind, Cooked::of(r, lo - 0.1, hi + 0.1))).is_err() { return; }
    }
    let solid = stands(n);
    for (i, v) in groups.iter().enumerate() {
        let (part, cooked) = one_part(&yard.net, v, n, i, &solid, &rigs, &known);
        if to.send(Came::Part(i, Arc::new(part), cooked)).is_err() { return; }
    }
}
fn one_part(net: &Net, which: &[Tr], n: u8, i: usize, solid: &dyn Fn(Vec3) -> bool, rigs: &FxHashMap<Bears, Rig>, known: &[Kind]) -> (Part, Option<Cooked>) {
    let mut rows = ways::rows(net, which, great::black(n), solid);
    let mut rig = std::mem::take(&mut rows.rig);
    let rests = rig.solve(&rig.still(), &[]).bones;
    // ---- how much room it takes up, and whatever goes on it
    let (mut lo, mut hi) = rig.bounds();
    for t in which { let w = net.way(*t); for s in 0..=(w.long() * 2.0) as i32 { let p = w.at(s as f32 * 0.5).0; (lo, hi) = (lo.min(p - Vec3::new(0.8, 1.3, 0.8)), hi.max(p + Vec3::new(0.8, 0.8, 0.8))); } }
    // ---- how many of each there can be at a time
    let mut pools: Vec<Pool> = vec![];
    let mut want: Vec<(Bears, usize)> = vec![];
    let mut more = |b: Bears, k: usize| match want.iter_mut().find(|w| w.0 == b) { Some(w) => w.1 += k, None => want.push((b, k)) };
    for t in which {
        let w = net.way(*t);
        let k = (w.long() / w.pitch.max(0.2)).ceil() as usize + 1;
        for c in Carrier::on(w) { more(Bears::On(*c), if *c == Carrier::Tub { 2 } else if Carrier::BAGS.contains(c) { 4 } else { k }); }
        if matches!(w.kind, Goes::Belt | Goes::Chute) && !ways::long_throat(w) { more(Bears::Heap, 1); }
    }
    for (what, k) in want {
        let r = &rigs[&what];
        // (what travels goes from one end of the hall to the other, and the engine takes the whole of it for as near as its nearest corner: so it is made of less from the beginning)
        let less = great::is(n).then(|| bloom_mill::coarse::less(r, 0.025));
        let r = less.as_ref().unwrap_or(r);
        // (heaps come in fives, one of each shape)
        let k = if what == Bears::Heap { k.div_ceil(2).max(1) } else { k };
        let from = rig.bones.len();
        rig = rig.beside(&r.many(k));
        let per = if what == Bears::Heap { 1 } else { r.bones.len() };
        pools.push(Pool { what, from, n: k * r.bones.len() / per, per });
    }
    let kind = Kind { make: PART, variant: i as u8, house: n, long: 0 };
    let cooked = (!known.contains(&kind)).then(|| Cooked::laid_out(rig, lo, hi, &rests));
    (Part { kind, lo, hi, rows, rests, pools }, cooked)
}

// ------------------------------------------------------------------------------------------ whoever is on them

/// What whoever is being made into something sits at, on their way up the right wall of a great house (`station/cradle.rs`).
const TABLE: &str = "cradle";
/// Where the floor under the middle of it is, from the place at which its trolley sits on the rail.
const UNDER_IT: Vec3 = Vec3::new(-0.28, -cradle::UNDER, 0.0);
/// Which way it stands. It goes with its street end ahead, whichever way the rail goes; but along the right wall, and into its boxes and out of them, it always stands as it does in them: with its side to the hall.
fn table_looks(at: Vec3, yaw: f32) -> f32 {
    if at.x < 34.0 { -std::f32::consts::FRAC_PI_2 } else { yaw - std::f32::consts::FRAC_PI_2 }
}
/// How something is carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mount { Frame, /** a table for two, under a trolley */ Table, Cup, Bed, Slide, Cage, Tray, Plate, Basket, Peg, /** a round plate in a slot, and whoever stands on it */ Disc }
fn mount(w: &Lay) -> Mount {
    match w.kind {
        Goes::Rail | Goes::Drop => Mount::Frame,
        Goes::Lift if ways::has_frames(&w.id) => Mount::Frame,
        Goes::Lift if w.id == "weigh.receive" => Mount::Plate,
        Goes::Lift => Mount::Tray,
        Goes::Cups => Mount::Cup,
        Goes::Belt => Mount::Bed,
        // (what is blown through a pipe goes unseen, like what falls down a long throat)
        Goes::Pipe => Mount::Cage,
        Goes::Chute if ways::long_throat(w) => Mount::Cage,
        Goes::Chute => Mount::Slide,
        Goes::Wire => Mount::Basket,
        Goes::Line => Mount::Peg,
        Goes::Plate => Mount::Disc,
    }
}
/// What somebody has their eyes on. (Nothing: whatever the simulation says, or whatever they like.)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Eyes {
    #[default]
    Own,
    You,
    /// a machine at work, by its number, and whoever is in it
    There(St),
    /// somebody else on the way
    Who(Id),
    /// a place in the house's room: their own cuffs, the light over them, where they are being taken
    At(Vec3),
    /// what was theirs until a minute ago, and goes along the belt behind them
    Thing(Tok),
}
/// What has been taken off whoever that is, as far as it lies on the belt behind the row still: it has their number on it.
fn was_theirs<'a>(h: &'a Here, p: &'a Piece) -> impl Iterator<Item = &'a Piece> + 'a {
    h.look.ways.iter().filter(|w| &*w.id == bloom_mill::works::TRAY).flat_map(|w| &w.on).map(|o| &o.1).filter(move |o| o.plate.lot == p.plate.lot && p.plate.lot != 0)
}

/// One of them, as it was seen last.
struct Rider {
    beat: u32,
    seed: u64,
    soft: Soft,
    swing: Swing,
    /// what carries it, in the house's room; on which way, how far along, and how fast it goes
    at: Affine3A,
    tr: Tr,
    s: f32,
    speed: f32,
    /// so far it has come, for its wheels
    gone: f32,
    /// is it to be seen? for how many looks has there been nothing of it; when one looks again; how far off it is
    shown: bool,
    blind: u8,
    peek: f32,
    dist: f32,
    /// it was one of many in the last picture: whether those are to be seen is asked for all of them at once (`works_many.rs`)
    among: bool,
    /// and by that number they know it
    key: u64,
    /// it is somewhere else than it was, and nobody has seen it go
    anew: bool,
    tick: u32,
    owed: f32,
    /// what holds it, and how, as it was worked out last
    held: Option<Held>,
    stand: Option<u64>,
    lit: usize,
    pose: Option<Pose>,
    frame: Frame,
    /// what they look at, and until when; how far their cup is turned after that
    eyes: Eyes,
    until: f32,
    turn: f32,
    /// what their body does to the frame, as it was seen last (`Animator::tug`)
    tug: Tug,
    /// whoever hangs before them on the same way, and whoever comes after them
    beside: [Option<Id>; 2],
    /// which of their turns has been seen last (`Look::does`); what is wanted of them just now, and until when
    seen: Option<i64>,
    wants: Option<(Ask, f32)>,
    /// when the last switch was thrown that they have heard of (`Ways::clack`)
    clack: f32,
    size: Option<Vec3>,
    /// it was under way in the last picture; and it has come off the end of that, and falls: from where, and for how long
    goes: bool,
    fall: Option<(Affine3A, f32)>,
    /// a heap of scrap that lies by itself: what it goes by on the sheet
    pile: Option<u64>,
    /// it has a node of its own on the way
    laid: bool,
    /// it is a table; and that as it stands when nothing about it moves, for whoever has so much on them
    table: bool,
    base: Option<(u8, Pose)>,
    /// a limb that is nobody's: where it ought to have been in the last picture, and where it was drawn; and it waits for the hand over the pegs: where, and for how long
    raw: Option<Vec3>,
    drawn: Option<Affine3A>,
    asks: Option<(Affine3A, f32)>,
    /// a machine has let go of it over the middle of a belt, and in the books it lies at the beginning: where it lies, so many metres along the belt that is, and how far it is on its way down to it (0 .. 1)
    mouth: Option<(Affine3A, f32, f32)>,
    /// something that was somebody's: how it lies on what carries it. As it has been put down, if anybody has seen that; and else as such a thing lies by itself
    lies: Option<Affine3A>,
}
impl Rider {
    fn new(tok: Tok) -> Rider {
        let seed = mix(tok as u64 ^ 0x71DE);
        let r = |n: u32| (seed >> n & 255) as f32 / 255.0;
        Rider {
            beat: 0, seed, soft: Soft::default(), swing: Swing::default(), at: Affine3A::IDENTITY, tr: 0, s: 0.0, speed: 0.0, gone: r(0) * 3.0, shown: false, blind: 9, peek: 0.0, dist: 1e3, among: false, key: 0, anew: false, tick: seed as u32, owed: 0.0,
            held: None, stand: None, lit: seed as usize & 7, pose: None, frame: Frame::default(), eyes: Eyes::Own, until: 0.0, turn: 0.0, tug: Tug::default(), beside: [None; 2], seen: None, wants: None, clack: 0.0, size: None, goes: false, fall: None, pile: None, laid: false, table: false, base: None, raw: None, drawn: None, asks: None, mouth: None, lies: None,
        }
    }
    /// How often it is worked out just now, in pictures.
    fn every(&self) -> u32 {
        if self.dist < NEAR { 1 } else if self.dist < 28.0 { 2 } else if self.dist < 42.0 { 4 } else { 8 }
    }
    /// Is anything of it to be seen? One looks for its middle and its top, a few times a second, and believes the second time that there is nothing.
    fn looked_for(&mut self, m: &Moment, mid: Vec3, high: f32, dt: f32) {
        self.dist = mid.distance(m.eye);
        if self.among { (self.shown, self.blind, self.peek) = (true, 0, 0.0); return; }
        self.peek -= dt;
        if self.peek > 0.0 { return; }
        // (of what is far off and behind something it is enough to know it a moment later)
        self.peek = if self.dist < 18.0 { 0.11 } else if self.shown { 0.24 } else { 0.38 } + (self.seed % 7) as f32 * 0.01;
        let behind = self.dist > 6.0 && (mid - m.eye).dot(m.facing) < -0.2 * self.dist;
        let open = !behind && self.dist < m.sight.ways && (self.dist < 2.5 || [0.0, high, -high].iter().any(|y| m.shows(mid + Vec3::Y * *y)));
        self.blind = if open { 0 } else { (self.blind + 1).min(9) };
        self.shown = self.blind < 2;
    }
    /// It is put away somewhere, there. What has come off the end of a way that lies a good deal higher falls, and turns over as it does; whatever else there is goes there as it went anywhere.
    /// Says besides whether it has just come down, and how far.
    fn drops(&mut self, dt: f32, to: &Affine3A) -> (Affine3A, Option<f32>) {
        let (a, b) = (Vec3::from(self.at.translation), Vec3::from(to.translation));
        if std::mem::take(&mut self.goes) && a.y - b.y > 0.5 && a.distance(b) < 12.0 { self.fall = Some((self.at, 0.0)); }
        let Some((from, t)) = &mut self.fall else { return (self.soft.step(dt, to, 0.02), None) };
        *t += dt;
        let a = Vec3::from(from.translation);
        let high = (a.y - b.y).max(0.05);
        let k = *t / (2.0 * high / 9.81).sqrt();
        if k >= 1.0 {
            self.fall = None;
            self.soft = Soft::from(*to);
            return (*to, Some(high));
        }
        // (once over, or nearly, about an axis of its own, and it ends as it is going to lie)
        let r = |n: u32| (self.seed >> n & 255) as f32 / 127.5 - 1.0;
        let over = Quat::from_axis_angle(Vec3::new(r(3), 0.4 * r(13), r(23)).normalize_or(Vec3::X), (1.0 - k) * k * 2.6 * high.min(3.0).sqrt());
        let q = Quat::from_mat3a(&from.matrix3).normalize().slerp(Quat::from_mat3a(&to.matrix3).normalize(), k) * over;
        (Affine3A::from_rotation_translation(q, Vec3::new(a.x + (b.x - a.x) * k, a.y - high * k * k, a.z + (b.z - a.z) * k)), None)
    }
    /// What whoever hangs there does to whatever they hang in, as their body has it at this moment; and what is heard of it when they begin to pull at a cuff.
    fn pulls(&mut self, id: Id, ear: Vec3, m: &mut Moment) {
        let (was, now) = (self.tug, m.cast.tug(id));
        self.tug = now;
        for i in 0..2 {
            if now.cuff[i] > 0.34 && was.cuff[i] <= 0.34 && self.dist < 11.0 {
                let mut d = Dice::new(self.seed ^ (m.clock * 13.0) as u64);
                m.heard.push(("arm.mill.chain", ear, 0.16 + 0.42 * d.range(0.3, 1.0) * now.weight[0].hypot(now.weight[1]).clamp(0.5, 2.0) * 0.5, d.range(0.9, 1.15)));
            }
        }
    }
    /// What the books say that they have just done is wanted of their body: once, for as long as it takes to be heard.
    fn wants(&mut self, clock: f32, does: Option<&(Ask, i64)>) -> Option<Ask> {
        if let Some((ask, turn)) = does {
            // (what they did before anybody saw them has been done)
            if self.seen.is_some_and(|s| s != *turn) { self.wants = Some((*ask, clock + 1.2)); }
            self.seen = Some(*turn);
        }
        if let Some((ask, until)) = self.wants {
            // (something that has only just been wanted, by whoever had no clock)
            self.wants = if until == f32::INFINITY { Some((ask, clock + 1.2)) } else { Some((ask, until)).filter(|_| clock < until && until < clock + 9.0) };
        }
        self.wants.map(|w| w.0)
    }
}

/// One of the models, as it stands there.
#[derive(Default)]
struct Stood {
    up: bool,
    /// how long ago anything of it was seen, seconds; and at which of its marks one looks next
    seen: f32,
    mark: usize,
    lit: usize,
    shown: bool,
    /// how many of each pool were wanted in the last picture
    used: Vec<usize>,
}
/// Something that goes along a way in one of the pools: which model and which pool, where, how it leans, has it anything in its fingers; and which of the five heaps it is.
struct Goer { part: u8, what: Bears, at: Affine3A, lean: Quat, full: bool, glow: f32, heat: f32, which: usize }

/// What sees to the pegs (`bloom_mill::station::picker`), as far as it is to be seen: what goes from a peg to a belt, or from the washing line to a peg, does not go there by itself. It is somewhere else in the books
/// from one moment to the next; here it stays where it is until the hand has come for it, and is brought.
#[derive(Default)]
struct Picker {
    /// the middle of the floor of its bay, and how far there are pegs, in the house's room
    bay: Option<(Vec3, Vec3, Vec3)>,
    palm: Vec3,
    open: f32,
    /// under which docket it has something, how far it has got with that (0 .. 1), how many seconds it takes, and in which picture it was last heard of
    has: Option<(Tok, f32, f32, u32)>,
    /// who waits for it: where it would have to take hold, and how far it is from there to where that goes
    waits: Vec<(Tok, Vec3, f32)>,
    /// what it feels after when there is nothing to do, and until when; by a clock of its own, that stands still when it does
    after: Vec3,
    until: f32,
    clock: f32,
    up: bool,
    seen: f32,
    tick: u32,
    lit: usize,
    pose: Option<Pose>,
    frame: Frame,
}
impl Picker {
    /// Whatever is nearer than that goes there by itself: it slips.
    const SLIPS: f32 = 0.8;
    fn in_reach(&self, q: Vec3) -> bool {
        self.bay.is_some_and(|(_, lo, hi)| q.cmpgt(lo).all() && q.cmplt(hi).all())
    }
    /// A limb is to be there now. If that is somewhere else than it was in the last picture it stays where it is, and waits.
    fn is_asked(&self, r: &mut Rider, to: Vec3) {
        let Some(was) = r.raw.replace(to) else { return };
        if was.distance(to) < Picker::SLIPS { return; }
        // (where it was nobody could see it: then nobody sees it come)
        if !r.shown { (r.anew, r.asks) = (true, None); return; }
        if r.dist > 22.0 || r.asks.is_some() || !self.in_reach(was) || !self.in_reach(to) { return; }
        let Some(at) = r.drawn else { return };
        (r.asks, r.soft, r.fall) = (Some((at, 0.0)), Soft::default(), None);
    }
}

/// The ways of one house.
#[derive(Default)]
pub struct Ways {
    came: Option<Receiver<Came>>,
    yard: Option<Arc<Yard>>,
    parts: Vec<Option<Arc<Part>>>,
    stood: Vec<Stood>,
    trail: Trail,
    runs: Runs,
    all: FxHashMap<Tok, Rider>,
    beat: u32,
    said: f64,
    /// frames that stand ready, and tables; and how many there have ever been of both
    free: Vec<u64>,
    laid: Vec<u64>,
    made: usize,
    /// how far each switch is thrown, by the way it leads off to
    thrown: Vec<f32>,
    goers: Vec<Goer>,
    /// the same, by which model each is a part of, and as what: which of them, by their numbers
    sorts: FxHashMap<(u8, Bears), Vec<u32>>,
    /// is it the turn of each of the models in this picture? (What is on another floor is said anew in every other one, or every third)
    due: Vec<bool>,
    /// and is it near enough for one to see whether what hangs there sways?
    close: Vec<bool>,
    /// where somebody is at work on somebody, in the house's room, and on whom
    works: Vec<(St, Vec3, Option<Id>)>,
    /// what whoever is under way has done about it last, by the books; and by which picture's clock something is done to somebody next, at which station
    does: FxHashMap<Tok, (Ask, i64)>,
    next: Vec<(St, f64)>,
    /// where it is warm: over the melt, in the house's room
    fire: Option<Vec3>,
    /// the last switch that has been thrown: where, in the house's room, and when, by the clock of the picture
    clack: Option<(Vec3, f32)>,
    /// whoever has come into something that slides, and where it is wide just now
    swells: Vec<(Tr, f32, f32)>,
    /// the nearest place of each way, and how far that is
    ears: Vec<(Vec3, f32)>,
    ear: usize,
    /// whoever is so far off that they are one of many (`works_many.rs`); and how much room everything takes up that is kept at a station
    many: Many,
    rooms: FxHashMap<St, works_many::Place>,
    hand: Picker,
}

impl Ways {
    /// Before people are drawn: whoever hangs in a frame, rides in a cup, lies on a belt or on the stack is held there now.
    pub fn before(&mut self, h: &Here, m: &mut Moment) {
        self.takes_in(h, m);
        let Some(yard) = self.yard.clone() else { return };
        let net = &yard.net;
        let dt = (m.dt * h.pace.clamp(0.0, 1.5)).min(0.1);
        if h.news { fine("ways: the word", || self.hears(h, net)); }
        self.runs.step(dt, net.ways.len(), |t| h.look.ways.get(t as usize).map_or(0.0, |w| w.speed * net.way(t).k));
        self.beat = self.beat.wrapping_add(1);
        self.many.begins(if great::is(h.house) { 4 } else { 1 });
        let own = h.room.inverse().transform_point3(m.eye);
        let beat = self.beat as usize;
        self.due = self.parts.iter().zip(&self.stood).enumerate().map(|(i, (p, q))| p.as_ref().filter(|_| q.shown).is_some_and(|p| {
            let far = (p.lo - own).max(own - p.hi).max(Vec3::ZERO).length();
            let every = if far < 6.0 || q.used.is_empty() { 1 } else if far < 14.0 { 2 } else { 3 };
            (beat + i) % every == 0
        })).collect();
        self.close = self.parts.iter().map(|p| p.as_ref().is_some_and(|p| (p.lo - own).max(own - p.hi).max(Vec3::ZERO).length() < 14.0)).collect();
        self.goers.clear();
        self.swells.clear();
        if self.hand.bay.is_none() {
            if let Some(st) = h.plan.machines.iter().position(|q| q.id == "pegs") {
                let q = self.room_of(h, st as St);
                let floor = h.plan.machines[st].floor as f32 + 1.0;
                let mid = ((q.lo + q.hi) * 0.5).with_y(floor);
                (self.hand.bay, self.hand.palm) = (Some((mid, q.lo - Vec3::new(1.0, 0.4, 1.0), q.hi + Vec3::new(1.0, 1.4, 1.0))), mid + Vec3::Y * 2.9);
            }
        }
        let mut all = std::mem::take(&mut self.all);
        fine("ways: under way", || for w in &h.look.ways {
            for (metres, p) in &w.on {
                let r = all.entry(p.tok).or_insert_with(|| Rider::new(p.tok));
                r.beat = self.beat;
                self.goes(h, m, &yard, w.tr, *metres, p, r, dt);
            }
        });
        fine("ways: kept", || for (st, n, p) in &h.look.kept {
            let r = all.entry(p.tok).or_insert_with(|| Rider::new(p.tok));
            r.beat = self.beat;
            self.keeps(h, m, *st, *n, p, r);
        });
        fine("ways: the hand", || self.hand_goes(h, m));
        // ---- whoever is not there any more leaves a frame for the next
        let beat = self.beat;
        all.retain(|_, r| {
            if r.beat == beat { return true; }
            self.lets_go(m.floor, r);
            if let Some(k) = r.pile { m.floor.keep(|q| q != k); }
            false
        });
        self.all = all;
    }
    /// After people have been drawn: frames and cups, the belts themselves, limbs, blocks and loads; what goes on is heard, and what drips drips.
    pub fn after(&mut self, h: &Here, m: &mut Moment) {
        let Some(yard) = self.yard.clone() else { return };
        fine("ways: set up", || self.sets_up(h, m));
        fine("ways: laid out", || self.lays_out(h, m, &yard));
        self.sounds(h, m, &yard);
        // ---- and those who are far off, a dozen at a time
        let (eye, store, bare) = (m.eye, m.store, m.cast.bare);
        let r = &mut Reader::new(store);
        let shows = |p: Vec3| bare || bloom_core::life::space::shows(&mut Reader::new(store), eye, p);
        fine("ways: far off", || self.many.ends(WAY | h.no << 32, h.house, &h.room, eye, m.dt, &shows, &mut |p| round_it(r, p), light_of(h), m.floor, m.on));
    }
    /// One has gone too far away: whatever it has put on the sheet is taken off it. (Nodes go when this does.)
    pub fn leaves(&mut self, _h: u64) {
        *self = Ways::default();
    }

    // ------------------------------------------------------------- what has come

    fn takes_in(&mut self, h: &Here, m: &mut Moment) {
        let Some(rx) = &self.came else {
            let (tx, rx) = unbounded();
            let known: Vec<Kind> = (0..128).map(|i| Kind { make: PART, variant: i, house: h.house, long: 0 }).chain((0..ways::HEAPS).map(|i| Kind { make: SCRAP, variant: i as u8, house: 0, long: 0 })).filter(|k| m.floor.knows(*k)).collect();
            let (n, eye) = (h.house, h.room.inverse().transform_point3(m.eye));
            bloom_core::crew::run("linesman", move || builds(n, known, eye, tx));
            self.came = Some(rx);
            return;
        };
        // (one in a picture: hanging one up is what takes long)
        match rx.try_recv() {
            Ok(Came::Yard(y, n)) => {
                self.thrown = vec![0.0; y.net.ways.len()];
                self.ears = vec![(Vec3::ZERO, 1e3); y.net.ways.len()];
                (self.parts, self.stood) = ((0..n).map(|_| None).collect(), (0..n).map(|_| Stood { seen: 9.0, ..Stood::default() }).collect());
                self.yard = Some(y);
            }
            Ok(Came::Scrap(k, c)) => m.floor.brings(k, c),
            Ok(Came::Part(i, p, c)) => {
                if let Some(c) = c { m.floor.brings(p.kind, c); }
                self.parts[i] = Some(p);
            }
            Err(_) => {}
        }
    }
    /// The latest word: where everything was by then.
    fn hears(&mut self, h: &Here, net: &Net) {
        let l = h.look;
        let fresh = (l.now - self.said).abs() > 4.0;
        self.said = l.now;
        let told = |p: &Piece, at: At| Told { tok: p.tok, at, since: None };
        let on = l.ways.iter().flat_map(|w| w.on.iter().map(move |(s, p)| told(p, At::On(w.tr, *s))));
        let inside = l.stations.iter().filter_map(|s| Some((s.st, s.doing.as_ref()?))).flat_map(|(st, d)| d.who.iter().flatten().chain(d.things.iter().map(|t| &t.1)).map(move |p| told(p, At::In(st))));
        let kept = l.kept.iter().map(|(st, n, p)| told(p, At::Kept(*st, *n)));
        self.trail.hear(net, l.now, on.chain(inside).chain(kept), fresh);
        self.trail.forget(h.now - 0.6);
        // ---- where there is something to be seen, for whoever goes by
        self.works.clear();
        for s in l.stations.iter().filter(|s| s.doing.is_some() && !s.make.is_empty()) {
            let who = s.doing.iter().flat_map(|d| d.who.iter().flatten()).find_map(|p| h.who(p));
            self.works.push((s.st, h.plan.machines[s.st as usize].spot([0.0, 1.5, -0.8]), who));
        }
        // ---- what they do about it, and what is about to be done to somebody
        self.does.clear();
        self.does.extend(l.does.iter().map(|(t, ask, turn)| (*t, (*ask, *turn))));
        self.next.clear();
        self.next.extend(l.next.iter().map(|(st, secs)| (*st, l.now + *secs as f64)));
        if self.fire.is_none() { self.fire = net.find("fires").map(|t| net.way(t)).map(|w| w.at(w.long() * 0.5).0 - Vec3::Y * 3.0); }
    }
    /// What goes on about somebody who hangs there, said to them, a few times a second: whoever looks on, whoever is beside them, what is being done to somebody near by and when the next of it comes, and
    /// where it is warm.
    fn hears_of_it(&self, h: &Here, m: &mut Moment, id: Id, r: &Rider, face: Vec3) {
        if r.dist > 16.0 || (r.tick + r.lit as u32) % 6 != 0 { return; }
        let own = h.room.inverse().transform_point3(face);
        let near = self.works.iter().filter(|w| w.2 != Some(id)).map(|w| (w, w.1.distance(own))).filter(|w| w.1 < 8.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|w| *w.0);
        let at = |(_, at, who): (St, Vec3, Option<Id>)| who.and_then(|id| m.cast.face(id)).unwrap_or(h.room.transform_point3(at));
        let soon = near.and_then(|w| { let left = (self.next.iter().find(|n| n.0 == w.0)?.1 - h.now) as f32; (0.0..2.6).contains(&left).then(|| (left, at(w))) });
        let warm = self.fire.map(|q| (h.room.transform_point3(q), 1.0 - q.distance(own) / 16.0)).filter(|w| w.1 > 0.0);
        let a = About {
            you: (m.you.here && m.eye.distance(face) < 9.0).then_some(m.eye),
            soon,
            next: r.beside.map(|q| q.and_then(|id| m.cast.face(id))),
            work: near.map(at),
            warm,
            voice: None,
        };
        m.cast.tells(id, a);
    }

    // ------------------------------------------------------------- under way

    /// One of them, on a way: where it is in this picture, what it hangs in, and what that has of it.
    #[allow(clippy::too_many_arguments)]
    fn goes(&mut self, h: &Here, m: &mut Moment, yard: &Yard, tr: Tr, metres: f32, p: &Piece, r: &mut Rider, dt: f32) {
        let net = &yard.net;
        // (the picture is a hair behind the word. Whoever has only just been let out of a station begins where the way does)
        let (tr, s, came, speed) = match self.trail.rides(net, p.tok, h.now) {
            Some(q) => (q.tr, q.s, q.came, q.speed),
            None => (tr, if self.trail.at(net, p.tok, h.now).is_some() { 0.0 } else { (metres * net.way(tr).k).min(net.way(tr).long()) }, None, 0.0),
        };
        if !yard.drawn[tr as usize] { self.lets_go(m.floor, r); return; }
        let w = net.way(tr);
        // (tables and frames go on the same rails)
        let table = matches!(p.what, What::Table | What::Work);
        if r.table != table {
            self.lets_go(m.floor, r);
            (r.table, r.pose, r.base, r.held, r.frame) = (table, None, None, None, Frame::default());
        }
        let how = if table { Mount::Table } else { mount(w) };
        let (at, yaw) = net.stands(tr, s, came);
        let yaw = if table { table_looks(at, yaw) } else { yaw };
        // ---- how it stands: upright, or as steep as the way does
        let turn = match how {
            Mount::Bed | Mount::Slide | Mount::Cage => { let d = net.lies(tr, s); let x = Vec3::new(yaw.cos(), 0.0, -yaw.sin()); let x = (x - d * x.dot(d)).normalize_or(Vec3::X); Quat::from_mat3(&Mat3::from_cols(x, x.cross(d), -d)) }
            _ => Quat::from_rotation_y(yaw),
        };
        if is_a_limb(p) {
            // (some machines have two mouths over one belt: whatever comes out of the farther one waits there until its place on the belt comes by)
            if r.raw.is_none() && how == Mount::Bed {
                if let Some(q) = m.lay(h, p).map(|q| h.room.inverse() * q) {
                    let (over, far) = w.track.near(q.translation.into());
                    if far < 2.2 && over > s + 1.2 { r.mouth = Some((q, over, 0.0)); }
                }
            }
            self.hand.is_asked(r, at);
        }
        let was = r.at;
        (r.goes, r.fall) = (true, None);
        // (if somebody has the world go faster than the picture, it goes farther from one to the next)
        let at = r.soft.step(m.dt, &Affine3A::from_rotation_translation(turn, at), speed.abs() * m.dt * h.pace.clamp(1.0, 40.0) * 1.8 + 0.01);
        let step = Vec3::from(at.translation - was.translation).length();
        if step < 0.5 { r.gone += step; }
        (r.at, r.tr, r.s) = (at, tr, s);
        r.owed += dt;
        r.tick = r.tick.wrapping_add(1);
        let room = h.room * at;
        let (down, high) = match how { Mount::Frame => (MIDDLE, 0.8), Mount::Table => (2.0, 1.0), Mount::Cup => (-0.4, 0.0), Mount::Tray | Mount::Basket | Mount::Peg => (0.45, 0.0), Mount::Plate => (-0.9, 0.7), _ => (-0.1, 0.0) };
        r.looked_for(m, room.transform_point3(Vec3::NEG_Y * down), high, m.dt);
        // ---- it has had to stop behind somebody, or has been let go
        let brakes = r.speed - speed;
        r.speed = speed;
        let who = h.who(p);
        if how == Mount::Frame && who.is_some() { m.air.passes(room.transform_point3(Vec3::NEG_Y * MIDDLE)); }
        match how {
            Mount::Frame => self.hangs(h, m, p, who, r, &room, brakes),
            Mount::Table => self.sits(h, m, p, who, r, &room, brakes),
            Mount::Cup => self.rides(h, m, yard, p, who, r, dt),
            Mount::Basket => {
                r.swing.step(dt, at.translation.into(), yaw, 0.35, 1.1, [0.0; 2]);
                // (what comes from the broker is in it as what it is, and one sees it from below: a hat, a hammer, somebody)
                let own = w.id.starts_with("broker.");
                self.adds(yard, tr, Bears::On(Carrier::Basket), at, leans(&r.swing), !own, 0.0, 0.0, 0);
                if own { self.is_in_a_basket(h, m, p, who, r, &(room * Affine3A::from_quat(leans(&r.swing)))); }
            }
            _ => self.carries(h, m, yard, how, p, who, r, &room, dt),
        }
    }

    /// In a suspension frame: it swings, out of its speed, the bends and the stops, and out of whatever they do about it.
    #[allow(clippy::too_many_arguments)]
    fn hangs(&mut self, h: &Here, m: &mut Moment, p: &Piece, who: Option<Id>, r: &mut Rider, room: &Affine3A, brakes: f32) {
        let kind = Kind { make: FRAME, variant: 0, house: great::black(h.house), long: 100 };
        // ---- how they are
        let (fight, tall, on) = who.and_then(|id| m.cast.told(id)).map_or((0.0, 1.65, false), |q| {
            let on = q.make.is_some_and(|k| k.on && k.parts[0].is_some()) && matches!(p.is, Seen::Soul(_));
            (if on { 0.10 + 0.55 * q.mood.get("fear") + 0.75 * q.mood.get("anger") + 0.35 * q.mood.get("pain") } else { 0.0 }, q.tall.clamp(0.5, 3.0), on)
        });
        // (whoever hangs before somebody's gate has seen enough)
        let gate = p.to.is_some() && r.speed.abs() < 0.02;
        let fight = (fight * if gate { 1.5 } else { 1.0 }).clamp(0.0, 1.0);
        let row = who.and_then(|id| m.cast.told(id)).and_then(|q| q.make).map(|k| habit(k.class, k.model));
        let frame = row.map_or([1.0; 2], |h| h.frame);
        if brakes > 0.10 {
            if r.dist < 13.0 { m.heard.push(("arm.mill.carrier_stop", room.translation.into(), 0.22 + brakes, 1.1)); }
            r.swing.knock([-0.35 * brakes.min(1.0) / frame[0].sqrt(), 0.0]);
        }
        let up = (tall / 1.65 - 1.0) * 0.26;
        let every = r.every();
        // (across the shaft one sees that somebody hangs there, and whose colours they have; and when the frame swings, they swing)
        r.among = r.shown && self.is_far_across(h, m, p, who, r);
        if r.among {
            if r.tick % every == 0 {
                let (owed, shakes, yaw) = (std::mem::take(&mut r.owed), rough(r), yaw_of(r.at.transform_vector3(Vec3::NEG_Z)));
                r.swing.step(owed, r.at.translation.into(), yaw, 1.35, 0.38, shakes);
            }
            self.lets_go(m.floor, r);
            r.held = None;
            return;
        }
        if !r.shown {
            // (nobody sees them: they hang there, and that is all)
            self.lets_go(m.floor, r);
            r.held = None;
            r.owed = 0.0;
            let Some(id) = who else { return };
            if great::is(h.house) && r.dist > m.sight.dolls[1] { m.cast.spare.insert(id); }
            m.holds(id, h.key(1) | WAY, Milled { room: *room, held: at_rest(up), ..Default::default() });
            return;
        }
        if r.stand.is_none() {
            let key = self.free.pop().unwrap_or_else(|| { self.made += 1; WAY | h.no << 32 | 0x4000_0000 | self.made as u64 });
            r.stand = Some(key);
            if let Some(n) = m.floor.node(key) { n.set_visible(true); }
            r.owed = 0.02;
        }
        let Some(key) = r.stand else { return };
        let there = m.floor.put(key, kind, *room, m.on, false);
        let ear: Vec3 = room.transform_point3(Vec3::NEG_Y);
        match who.filter(|_| on) { Some(id) => r.pulls(id, ear, m), None => r.tug = Tug::default() }
        let Some(rig) = m.floor.rig(key).filter(|_| there) else {
            if let Some(id) = who { m.holds(id, h.key(1) | WAY, Milled { room: *room, held: at_rest(up), ..Default::default() }); }
            return;
        };
        if r.held.is_none() || r.tick % every == 0 {
            let owed = std::mem::take(&mut r.owed);
            let yaw = yaw_of(r.at.transform_vector3(Vec3::NEG_Z));
            // (what is long swings slowly)
            let (shakes, tug) = (rough(r), r.tug);
            // (and whoever throws their weight about has it swing; how soon it hangs still again is a matter of who hangs in it)
            r.swing.step(owed, r.at.translation.into(), yaw, 1.35, 0.38 * frame[0], [0, 1].map(|i| shakes[i] + tug.weight[i] * frame[1]));
            let pose = r.pose.get_or_insert_with(|| rig.still());
            rig.still_into(pose);
            let now = Now { clock: m.clock + (r.seed % 97) as f32, run: r.gone, rate: 1.0, awake: on as u8 as f32, lean: r.swing.lean(), seed: r.seed as u32, ..Default::default() };
            hanger::lives(&rig, "", pose, &now);
            // ---- a cuff that is pulled at gives a hand's breadth, and no more
            for (i, b) in ["cuff.l", "cuff.r"].into_iter().enumerate() {
                if tug.cuff[i] > 0.01 { pose.slide(rig.bone(b), Vec3::new(0.0, -0.055, -0.05 * stir(m.clock * 5.0, r.seed ^ i as u64)) * tug.cuff[i]); }
            }
            if tug.turn.abs() > 0.05 { pose.turn(rig.bone("swing"), Vec3::Y, -tug.turn); }
            rig.solve_into(pose, &[], &mut r.frame);
            m.floor.pose(key, pose, &r.frame);
            let f = &r.frame;
            let at = |n: &str| Vec3::from(f.bones[rig.bone(n) as usize].translation);
            r.held = Some(Held {
                seat: f.bones[rig.bone("swing") as usize] * Affine3A::from_translation(Vec3::new(0.0, 0.32 - hanger::SEAT - up, 0.0)),
                pins: vec![(J::WristL, at("cuff.l"), 1.0), (J::WristR, at("cuff.r"), 1.0), (J::AnkleL, at("loop.l"), 0.7), (J::AnkleR, at("loop.r"), 0.7)],
                fight: (fight * 0.8).clamp(0.0, 1.0),
                lifts: 0.08,
                ..Default::default()
            });
        }
        // ---- light, a few times a second
        if (r.tick + r.lit as u32) % 9 == 0 {
            let q = &mut Reader::new(m.store);
            m.floor.light(key, &mut |p| round_it(q, p));
        }
        let Some(id) = who else { return };
        if great::is(h.house) { shines(h, m, &(*room * Affine3A::from_quat(leans(&r.swing))), Some(p.tok), self.burns(h, r)); }
        let sees = if on { self.looks_at(h, m, id, p, r, ear + Vec3::Y * 0.35) } else { None };
        if on { self.hears_of_it(h, m, id, r, ear + Vec3::Y * 0.35); }
        let mut held = r.held.clone().unwrap_or_default();
        held.sees = sees.map(|q| room.inverse().transform_point3(q));
        held.asks = r.wants(m.clock, self.does.get(&p.tok)).filter(|_| on);
        m.holds(id, h.key(1) | WAY, Milled { room: *room, held, every: r.every(), ..Default::default() });
    }

    /// On a table for two, that hangs from its rail by two wires: at its fire end sits what whoever is to become something was, and she stands in a cup at the other and looks at that; or it is laid for the next one. There are
    /// four dozen of them in a house, and each is drawn by itself, as coarsely as it is far off.
    #[allow(clippy::too_many_arguments)]
    fn sits(&mut self, h: &Here, m: &mut Moment, p: &Piece, who: Option<Id>, r: &mut Rider, room: &Affine3A, brakes: f32) {
        let kind = Kind { make: TABLE, variant: 0, house: great::black(h.house), long: 100 };
        // ---- who is at it, how large, and what there is of them
        let (fight, tall, has, on) = who.and_then(|id| m.cast.told(id)).map_or((0.0, 1.65, 0, false), |q| {
            let has = q.make.map_or(Limbs::Torso.bit(), |k| (0..6).filter(|i| k.parts[*i].is_some()).fold(0, |v, i| v | 1 << i));
            let on = q.make.is_some_and(|k| k.on) && has & 1 != 0 && matches!(p.is, Seen::Soul(_));
            (if on { 0.10 + 0.4 * q.mood.get("fear") + 0.5 * q.mood.get("anger") } else { 0.0 }, q.tall.clamp(0.7, 3.2), has, on)
        });
        let held = |sees: Option<Vec3>| cradle::on_the_way(tall, has, fight.clamp(0.0, 0.8), sees);
        let under = Affine3A::from_translation(UNDER_IT);
        if brakes > 0.10 {
            if r.dist < 13.0 { m.heard.push(("arm.mill.carrier_stop", room.translation.into(), 0.22 + brakes, 0.8)); }
            r.swing.knock([-0.22 * brakes.min(1.0), 0.0]);
        }
        if !r.shown {
            self.lets_go(m.floor, r);
            (r.held, r.owed) = (None, 0.0);
            if let Some(id) = who { m.holds(id, h.key(1) | WAY, Milled { room: *room * under, held: held(None), ..Default::default() }); }
            return;
        }
        if r.stand.is_none() {
            let key = self.laid.pop().unwrap_or_else(|| { self.made += 1; WAY | h.no << 32 | 0x4000_0000 | self.made as u64 });
            r.stand = Some(key);
            if let Some(n) = m.floor.node(key) { n.set_visible(true); }
            r.owed = 0.02;
        }
        let Some(key) = r.stand else { return };
        let every = r.every();
        let turn = r.tick % every == 0;
        if turn {
            // (it is three times as heavy as a frame, and hangs by two wires: it hardly swings, and for a long time)
            let (owed, shakes, yaw) = (std::mem::take(&mut r.owed), rough(r), yaw_of(r.at.transform_vector3(Vec3::NEG_Z)));
            r.swing.step(owed, r.at.translation.into(), yaw, 1.8, 0.24, shakes.map(|s| s * 0.4));
        }
        let at = *room * Affine3A::from_quat(leans(&r.swing)) * under;
        let there = m.floor.put_under(key, kind, at, None, light_of(h), m.on, false);
        let Some(rig) = m.floor.rig(key).filter(|_| there) else {
            if let Some(id) = who { m.holds(id, h.key(1) | WAY, Milled { room: at, held: held(None), ..Default::default() }); }
            return;
        };
        if turn || r.pose.is_none() {
            if r.base.as_ref().is_none_or(|b| b.0 != has) {
                // (as a score has it that finds it so: the chair where whoever sits there wants it, and leads, collar and straps only where there is somebody for them)
                let option = if has == 0 { cradle::MAKE.option("empty") } else { cradle::MAKE.option("rides") }.unwrap_or(0);
                let mut q = rig.still();
                (cradle::MAKE.score)(&rig, &kind.spec(), &Job { option, has, tall, awake: on, ..Default::default() }).pose(&mut q, 0.0);
                r.base = Some((has, q));
            }
            let pose = r.pose.get_or_insert_with(|| rig.still());
            if let Some((_, b)) = &r.base { pose.clone_from(b); }
            (cradle::MAKE.habit)(&rig, &kind.spec(), pose, &Now { clock: m.clock + (r.seed % 97) as f32, run: r.gone, rate: 1.0, awake: on as u8 as f32, seed: r.seed as u32, ..Default::default() });
            rig.solve_into(pose, &[], &mut r.frame);
            m.floor.pose(key, pose, &r.frame);
        }
        // ---- the lamp in its ring: it goes with whoever it is, and everybody sees by it who that is
        if h.look.power != 0 && r.dist < m.sight.small {
            for (l, k) in rig.lamps.iter().zip(r.pose.iter().flat_map(|p| &p.lamp)) { m.air.lamp(WAY | h.no << 32 | 0xA000_0000 | (p.tok & 0xFFF_FFFF) as u64, (at * r.frame.bones[l.bone as usize]).transform_point3(l.at), l.rgb.map(|c| c * k), l.reach); }
        }
        let Some(id) = who else { return };
        let ear = at.transform_point3(Vec3::from(cradle::CUP) + Vec3::Y * 0.2);
        let sees = if on { self.looks_at(h, m, id, p, r, ear) } else { None };
        if on { self.hears_of_it(h, m, id, r, ear); }
        // (as long as there is nothing else to be seen it is what sits opposite, and that is hers)
        let mut held = held(Some(sees.map_or(Vec3::new(0.52, 1.05, 0.0), |q| at.inverse().transform_point3(q))));
        held.asks = r.wants(m.clock, self.does.get(&p.tok)).filter(|_| on);
        m.holds(id, h.key(1) | WAY, Milled { room: at, held, every, ..Default::default() });
    }

    /// In a cup on the chain. Whoever is only a head has nothing but the cup to turn with, and it does turn, slowly, with a noise.
    #[allow(clippy::too_many_arguments)]
    fn rides(&mut self, h: &Here, m: &mut Moment, yard: &Yard, p: &Piece, who: Option<Id>, r: &mut Rider, dt: f32) {
        let yaw = yaw_of(r.at.transform_vector3(Vec3::NEG_Z));
        r.swing.step(dt, r.at.translation.into(), yaw, 0.30, 2.4, [0.0; 2]);
        let face = Vec3::from(r.at.translation) + Vec3::Y * 0.5;
        let on = who.and_then(|id| m.cast.told(id)).is_some_and(|q| q.make.is_some_and(|k| k.on));
        let sees = who.filter(|_| on && r.shown && r.dist < 26.0).and_then(|id| self.looks_at(h, m, id, p, r, h.room.transform_point3(face)));
        // ---- after whoever it is, as far as the cables let it; and in the last metre to where the station wants it (`robin.rs`)
        let want = sees.map_or(0.0, |q| wrap(yaw_of(h.room.inverse().transform_point3(q) - face) - yaw).clamp(-1.35, 1.35));
        let ease = 1.0 - (-dt * 1.6).exp();
        r.turn += ((want - r.turn) * ease).clamp(-1.7 * dt, 1.7 * dt);
        let w = yard.net.way(r.tr);
        let own = |st: St, deg: f32| yaw_of(h.plan.machines[st as usize].at.transform_vector3(Vec3::NEG_Z)) + deg.to_radians();
        let (mut turn, left) = (r.turn, w.long() - r.s);
        if let End::At(st) = w.to { if left < 1.0 { let k = 1.0 - left; turn += wrap(own(st, -120.0) - yaw - turn) * k * k * (3.0 - 2.0 * k); } }
        if let End::At(st) = w.from { if r.s < 1.0 { let k = 1.0 - r.s; turn += wrap(own(st, 120.0) - yaw - turn) * k * k * (3.0 - 2.0 * k); } }
        let lean = leans(&r.swing) * Quat::from_rotation_y(turn);
        self.adds(yard, r.tr, Bears::On(Carrier::Cup), r.at, lean, who.is_some(), 1.0, 0.0, 0);
        let Some(id) = who else { return };
        let seat = r.at * Affine3A::from_translation(Vec3::Y * 0.08) * Affine3A::from_quat(lean) * Affine3A::from_translation(Vec3::Y * (cup::NECK - 0.08));
        if let Some(q) = self.parts.get(yard.of[r.tr as usize] as usize).and_then(|p| p.as_ref()) {
            let of = works_many::Place { no: yard.of[r.tr as usize] as u32, lo: q.lo, hi: q.hi, mid: 0.12 };
            let hook = r.at;
            let far = self.is_one_of_many(h, m, of, id, r, &seat);
            r.at = hook;
            if far { return; }
        }
        if on && r.shown { self.hears_of_it(h, m, id, r, h.room.transform_point3(face)); }
        let asks = r.wants(m.clock, self.does.get(&p.tok)).filter(|_| on);
        m.holds(id, h.key(2) | WAY, Milled { room: h.room, held: Held { seat, neck: true, fight: 0.25, sees: sees.map(|q| h.room.inverse().transform_point3(q)), asks, ..Default::default() }, every: r.every(), ..Default::default() });
    }

    /// On a belt, in a chute, on the shelf of a hoist, on a peg: whatever it is, it lies there as it has come to lie, or hangs by what one has it by.
    #[allow(clippy::too_many_arguments)]
    fn carries(&mut self, h: &Here, m: &mut Moment, yard: &Yard, how: Mount, p: &Piece, who: Option<Id>, r: &mut Rider, room: &Affine3A, dt: f32) {
        let mut d = Dice::new(r.seed);
        let size = *r.size.get_or_insert_with(|| size_of(p, who, m));
        // ---- what it lies on, or hangs from
        let yaw = yaw_of(r.at.transform_vector3(Vec3::NEG_Z));
        let bed = match how {
            Mount::Tray => {
                r.swing.step(dt, r.at.translation.into(), yaw, 0.7, 0.8, [0.0; 2]);
                let hot = matches!(p.is, Seen::Load { hot: true, .. });
                self.adds(yard, r.tr, Bears::On(if hot { Carrier::Tub } else { Carrier::Tray }), r.at, leans(&r.swing), true, 1.0, if hot { 0.7 } else { 0.0 }, 0);
                if hot { return; }
                *room * Affine3A::from_quat(leans(&r.swing)) * Affine3A::from_translation(Vec3::Y * TRAY)
            }
            Mount::Peg => {
                r.swing.step(dt, r.at.translation.into(), yaw, 0.55, 0.5, [0.0; 2]);
                self.adds(yard, r.tr, Bears::On(Carrier::Peg), r.at, leans(&r.swing), true, 0.0, 0.0, 0);
                *room * Affine3A::from_quat(leans(&r.swing)) * Affine3A::from_translation(Vec3::NEG_Y * 0.30)
            }
            Mount::Plate => { self.adds(yard, r.tr, Bears::On(Carrier::Plate), r.at, Quat::IDENTITY, true, 0.0, 0.0, 0); *room }
            Mount::Disc => { self.adds(yard, r.tr, Bears::On(Carrier::Disc), r.at, Quat::IDENTITY, true, 0.0, 0.0, 0); *room }
            Mount::Cage => *room * Affine3A::from_translation(Vec3::NEG_Y * ways::SINKS),
            _ => *room * Affine3A::from_translation(Vec3::Y * 0.02),
        };
        // (behind bars, and those give a little where somebody goes by)
        if how == Mount::Cage { self.swells.push((r.tr, r.s, if size.y > 0.9 { 1.0 } else { 0.6 })); }
        // ---- somebody
        if let Some(id) = who {
            let on = m.cast.told(id).is_some_and(|q| q.make.is_some_and(|k| k.on)) && matches!(p.is, Seen::Soul(_) | Seen::Pair(..));
            let fear = m.cast.told(id).map_or(0.0, |q| q.mood.get("fear") + q.mood.get("anger")).clamp(0.0, 1.0);
            let sees = if on && r.shown && r.dist < 22.0 { self.looks_at(h, m, id, p, r, bed.transform_point3(Vec3::Y * 0.3)) } else { None };
            if on && r.shown { self.hears_of_it(h, m, id, r, bed.transform_point3(Vec3::Y * 0.3)); }
            let asks = r.wants(m.clock, self.does.get(&p.tok)).filter(|_| on);
            let mut held = Held { fight: if on { 0.15 + 0.6 * fear } else { 0.0 }, sees: sees.map(|q| bed.inverse().transform_point3(q)), asks, ..Default::default() };
            match p.what {
                What::Head => { (held.neck, held.seat) = (true, if how == Mount::Tray { Affine3A::from_rotation_y(d.range(-0.5, 0.5)) } else { Affine3A::from_translation(Vec3::new(0.0, 0.11, 0.0)) * Affine3A::from_quat(Quat::from_rotation_y(d.range(-3.0, 3.0)) * Quat::from_rotation_x(1.35)) }); }
                What::Cube | What::Load => held.seat = lying(size, &mut d),
                _ if how == Mount::Plate => {
                    // (on their own feet, and holding on to the wires)
                    let t = m.cast.told(id).map_or(1.0, |q| q.tall / 1.65);
                    held.seat = Affine3A::from_translation(Vec3::new(0.0, 0.765 * t, 0.03));
                    held.floor = Some(0.0);
                    held.pins = vec![(J::AnkleL, Vec3::new(-0.070, 0.081, -0.02) * t, 1.0), (J::AnkleR, Vec3::new(0.070, 0.081, 0.03) * t, 1.0), (J::WristL, Vec3::new(-0.40, 1.02, -0.06), 0.8), (J::WristR, Vec3::new(0.40, 1.02, -0.06), 0.8)];
                }
                _ if how == Mount::Disc => {
                    // (as in the machines it goes through, `station::rattle_plate`: in the shoe, feet together, and their hands are their own)
                    let t = m.cast.told(id).map_or(1.0, |q| q.tall / 1.65).clamp(0.5, 2.0);
                    held.seat = Affine3A::from_translation(Vec3::new(0.0, 0.770 * t, 0.012));
                    held.floor = Some(0.0);
                    held.pins = vec![(J::AnkleL, Vec3::new(-0.055 * t.min(1.25), 0.081 * t, 0.0), 1.0), (J::AnkleR, Vec3::new(0.055 * t.min(1.25), 0.081 * t, 0.0), 1.0)];
                    held.fight *= 0.35;
                    self.has_with_them(h, m, yard, p, r, room, &mut held);
                }
                _ if how == Mount::Tray => {
                    held.seat = Affine3A::from_translation(Vec3::new(0.0, 0.10, 0.14));
                    held.floor = Some(0.0);
                    held.pins = vec![(J::AnkleL, Vec3::new(-0.055, 0.08, -0.24), 0.8), (J::AnkleR, Vec3::new(0.055, 0.08, -0.24), 0.8)];
                }
                // (feet first, on their backs; or on their side, whoever is one to make themselves small)
                _ => {
                    let (t, side) = m.cast.told(id).map_or((1.0, 0.0), |q| (q.tall / 1.65, q.make.map_or(0.0, |k| k.lies(hash01(r.seed, &[41])))));
                    held.floor = Some(0.0);
                    held.seat = Affine3A::from_translation(Vec3::X * d.range(-0.06, 0.06)) * Affine3A::from_rotation_y(d.range(-0.10, 0.10)) * Habit::laid(side, t);
                }
            }
            m.holds(id, h.key(3) | WAY, Milled { room: bed, held, every: r.every(), ..Default::default() });
            return;
        }
        // ---- or something. (What has gone out of sight does not lie where it was seen last)
        if !r.shown { r.drawn = None; if std::mem::take(&mut r.laid) { m.gone(h, p); } return; }
        r.laid = true;
        match &p.is {
            Seen::Part(l) if l.pressed.is_none() => {
                let own = match how {
                    // (by the wrist, or by the ankle)
                    Mount::Peg => Affine3A::from_translation(Vec3::NEG_Y * (size.y - 0.10)) * Affine3A::from_quat(Quat::from_rotation_y(d.range(-0.4, 0.4)) * Quat::from_rotation_z(std::f32::consts::PI)),
                    Mount::Slide | Mount::Cage => limb_lies(size, &mut d, 0.12, r.s * 1.9),
                    Mount::Tray => limb_lies(size, &mut d, 0.12, 0.0),
                    _ => limb_lies(size, &mut d, 0.55, 0.0),
                };
                let to = h.room.inverse() * bed * own;
                // (nobody has seen it go down: then it has)
                if r.mouth.is_some_and(|q| q.2 == 0.0 && r.s > q.1 + 0.5) { r.mouth = None; }
                let at = match r.mouth {
                    Some((q, over, _)) if r.s < over => { r.drawn = Some(q); q }
                    Some((q, over, t)) => {
                        let t = t + dt / 0.45;
                        r.mouth = (t < 1.0).then_some((q, over, t));
                        let k = t.min(1.0);
                        let at = part_way(&q, &to, k * k * (3.0 - 2.0 * k));
                        r.drawn = Some(at);
                        at
                    }
                    None => self.by_the_hand(h, m, p, r, to, size.y),
                };
                if std::mem::take(&mut r.anew) { m.appears(h, p, h.key(3) | WAY, h.room * at); }
                m.lies(h, p, h.key(3) | WAY, h.room * at);
            }
            Seen::Part(_) | Seen::Block(_) => { m.lies(h, p, h.key(3) | WAY, bed * lying(size, &mut d)); }
            Seen::Ware(w) if matches!(**w, Ware::Goods(_)) => {
                // (it goes on as it has been put down)
                let own = *r.lies.get_or_insert_with(|| {
                    let was = m.lay(h, p).map(|q| bed.inverse() * q).filter(|q| { let t = q.translation; t.x.abs() < 0.34 && t.z.abs() < 0.6 && (-0.1..0.7).contains(&t.y) });
                    was.map_or_else(|| lies_down(size, &mut d), |q| Affine3A { translation: q.translation.with_z(0.0), ..q })
                });
                m.lies(h, p, h.key(3) | WAY, bed * own);
            }
            Seen::Load { hot, .. } => { let at = h.room.inverse() * bed; self.adds(yard, r.tr, Bears::Heap, at, Quat::from_rotation_y(d.range(-3.0, 3.0)), true, 0.0, if *hot { 0.8 } else { 0.0 }, r.seed as usize); }
            _ => {}
        }
    }

    /// What whoever stands on such a plate is holding, and the bag that they have over their shoulder or in their hand: the very same, and in the same place, as the first of the row finds it in his first second
    /// (`station::porter::carried`).
    #[allow(clippy::too_many_arguments)]
    fn has_with_them(&mut self, h: &Here, m: &mut Moment, yard: &Yard, p: &Piece, r: &Rider, room: &Affine3A, held: &mut Held) {
        let Some(w) = h.look.with.iter().find(|w| w.tok == p.tok).filter(|_| r.shown) else { return };
        let c = porter::carried(&w.job);
        for (i, at) in c.wrists.into_iter().enumerate() {
            let Some(at) = at else { continue };
            held.pins.push(([J::WristL, J::WristR][i], at, 1.0));
            held.fist[i] = Some(if w.job.awake { 0.86 } else { 0.45 });
        }
        if let Some((n, at)) = c.bag {
            let at = r.at * at;
            self.adds(yard, r.tr, Bears::On(Carrier::BAGS[n as usize % 3]), at, Quat::IDENTITY, true, 0.0, 0.0, 0);
        }
        for (n, at) in c.things {
            let Some(g) = w.goods.iter().find(|g| g.0 == n) else { continue };
            let q = Piece { tok: theirs(p.tok, n), what: What::Ware, is: Seen::Ware(g.1.clone()), plate: Default::default(), to: None };
            m.lies(h, &q, h.key(3) | WAY, *room * at);
        }
    }

    /// In a wire basket on a wire: on the bottom of it, or standing in it and looking out over the rim; and whoever is somebody looks out as well.
    fn is_in_a_basket(&mut self, h: &Here, m: &mut Moment, p: &Piece, who: Option<Id>, r: &mut Rider, hook: &Affine3A) {
        let mut d = Dice::new(r.seed);
        if let Some(id) = who {
            let bed = *hook * Affine3A::from_translation(Vec3::Y * (LOW + 0.10));
            let on = r.shown && r.dist < 22.0 && m.cast.told(id).is_some_and(|q| q.make.is_some_and(|k| k.on));
            let sees = if on { self.looks_at(h, m, id, p, r, bed.transform_point3(Vec3::Y * 0.2)) } else { None };
            m.holds(id, h.key(3) | WAY, Milled { room: bed, held: Held { neck: true, seat: Affine3A::from_rotation_y(d.range(-0.4, 0.4)), fight: if on { 0.3 } else { 0.0 }, sees: sees.map(|q| bed.inverse().transform_point3(q)), ..Default::default() }, every: r.every(), ..Default::default() });
            return;
        }
        if !r.shown { if std::mem::take(&mut r.laid) { m.gone(h, p); } return; }
        r.laid = true;
        let size = *r.size.get_or_insert_with(|| size_of(p, None, m));
        m.lies(h, p, h.key(3) | WAY, *hook * Affine3A::from_translation(Vec3::Y * LOW) * in_the_basket(size, &mut d));
    }

    // ------------------------------------------------------------- what is kept

    #[allow(clippy::too_many_arguments)]
    fn keeps(&mut self, h: &Here, m: &mut Moment, st: St, n: u16, p: &Piece, r: &mut Rider) {
        self.lets_go(m.floor, r);
        // (what lies on a shelf a dozen metres off lies there: three pictures out of four that is all there is to say)
        if r.among && r.fall.is_none() && r.asks.is_none() && (r.tick & 3) != 0 && self.many.stays(r.key) {
            r.tick = r.tick.wrapping_add(1);
            if let Some(id) = h.who(p) { m.cast.many.insert(id, h.room * r.at); }
            return;
        }
        let Some(c) = h.plan.machines.get(st as usize) else { return };
        let Some(at) = h.plan.kept(c.id, n) else { return };
        let who = h.who(p);
        // (a head in a rack is in that rack: whoever draws those has it already, as long as it is not one of many)
        if let Some((id, (at, _, still))) = who.and_then(|id| Some((id, *m.cast.set.get(&id)?))) {
            r.tick = r.tick.wrapping_add(1);
            r.among = false;
            if still {
                r.dist = Vec3::from(at.translation).distance(m.eye);
                let at = h.room.inverse() * at;
                let of = self.room_of(h, st);
                self.is_one_of_many(h, m, of, id, r, &at);
            }
            return;
        }
        // (on a peg nothing falls: it is hung there)
        let limb = c.id == "pegs" && is_a_limb(p);
        if limb { self.hand.is_asked(r, at.translation.into()); r.goes = false; }
        let (at, down) = r.drops(m.dt, &at);
        r.at = at;
        r.tick = r.tick.wrapping_add(1);
        let world = h.room * at;
        if let Some(high) = down.filter(|_| r.dist < 24.0) { m.heard.push((if matches!(p.is, Seen::Load { .. }) { "arm.mill.dropload" } else { "arm.mill.drop" }, world.translation.into(), (0.25 + 0.16 * high).min(0.9), 1.0)); }
        r.looked_for(m, world.translation.into(), 0.0, m.dt);
        let of = self.room_of(h, st);
        if let Some(id) = who {
            // (whoever lies there with arms and legs moves them, however far off)
            r.among = false;
            if matches!(p.what, What::Head | What::Cube) && self.is_one_of_many(h, m, of, id, r, &at) { return; }
            let on = m.cast.told(id).is_some_and(|q| q.make.is_some_and(|k| k.on));
            if p.what == What::Head {
                // (on a shelf nothing about them changes but their face)
                let sees = if on && r.shown && r.dist < 14.0 { self.looks_at(h, m, id, p, r, world.transform_point3(Vec3::Y * 0.2)) } else { None };
                m.cast.set.insert(id, (world, Mask { gaze: sees, ..Default::default() }, true));
                return;
            }
            let sees = if on && r.shown && r.dist < 22.0 { self.looks_at(h, m, id, p, r, world.transform_point3(Vec3::Y * 0.3)) } else { None };
            let fear = m.cast.told(id).map_or(0.0, |q| q.mood.get("fear")).clamp(0.0, 1.0);
            let held = Held { seat: at, fight: if !on || p.what == What::Cube { 0.0 } else if r.fall.is_some() { 1.0 } else { 0.15 + 0.5 * fear }, sees: sees.map(|q| h.room.inverse().transform_point3(q)), ..Default::default() };
            m.holds(id, h.key(5) | WAY, Milled { room: h.room, held, every: if r.fall.is_some() { 1 } else { r.every() }, ..Default::default() });
            return;
        }
        if let Seen::Load { hot: false, .. } = p.is { if c.id == "hopper" { self.piles(h, m, p, r, &world); } return; }
        let size = *r.size.get_or_insert_with(|| size_of(p, who, m));
        // (a limb hangs by its root, on a peg; on a heap it lies)
        let own = match &p.is { Seen::Part(l) if l.pressed.is_none() && c.id != "pegs" => limb_lies(size, &mut Dice::new(r.seed), 3.0, 0.0), _ => Affine3A::IDENTITY };
        let (key, look) = match &p.is {
            Seen::Part(l) => (l.key(), Some(Look::Part(*l))),
            Seen::Block(v) => { let (k, how) = crate::works_goods::block(0, p, v); (k, Some(Look::Block(v.clone(), how, p.tok, p.plate.lot))) }
            _ => return,
        };
        let key = mix(key ^ (p.tok as u64) << 32);
        let far = r.asks.is_none() && r.dist > if self.many.has(key) { works_many::NEAR } else { works_many::FAR };
        r.among = far && self.many.far(key, of, || look, &(at * own), m.floor);
        r.key = key;
        if r.among {
            if r.held.take().is_some() { m.gone(h, p); }
            r.drawn = limb.then_some(at * own);
            return;
        }
        if !r.shown || (r.tick % 8 != 0 && r.held.is_some() && r.fall.is_none() && r.asks.is_none()) { return; }
        let to = if limb { h.room * self.by_the_hand(h, m, p, r, at * own, size.y) } else { world * own };
        if std::mem::take(&mut r.anew) { m.appears(h, p, h.key(5) | WAY, to); }
        m.lies(h, p, h.key(5) | WAY, to);
        // (it is there: a few times a second will do from now on)
        r.held = Some(Held::default());
    }

    /// A shovelful of whatever there was, in the crop, between those who lie there: it lies by itself, and flat.
    fn piles(&mut self, h: &Here, m: &mut Moment, p: &Piece, r: &mut Rider, at: &Affine3A) {
        let kind = Kind { make: SCRAP, variant: (r.seed % ways::HEAPS as u64) as u8, house: 0, long: 0 };
        let key = r.pile.unwrap_or(WAY | h.no << 32 | 0x5000_0000 | p.tok as u64 & 0xFF_FFFF);
        if r.pile.is_none() && (!r.shown || !m.floor.has(kind)) { return; }
        let fat = (p.plate.kg.max(4.0) / 30.0).cbrt().clamp(0.7, 1.9);
        let at = Affine3A::from_scale_rotation_translation(Vec3::new(fat, fat * 1.2, fat), Quat::from_rotation_y(r.seed as f32 % 6.28), at.transform_point3(Vec3::Y * 0.15) - Vec3::Y * 0.10);
        if !m.floor.put(key, kind, at, m.on, false) { return; }
        if r.pile.replace(key).is_none() || r.tick % 40 == 0 { let q = &mut Reader::new(m.store); m.floor.light(key, &mut |p| round_it(q, p)); }
        if let Some(n) = m.floor.node(key) { if n.is_visible() != r.shown { n.set_visible(r.shown); } }
    }

    // ------------------------------------------------------------- the hand over the pegs

    /// A limb is to be there, in the house's room, and is `long` metres long. Is it in the hand over the pegs, or does it wait for that? Then that is where it is.
    fn by_the_hand(&mut self, h: &Here, m: &mut Moment, p: &Piece, r: &mut Rider, to: Affine3A, long: f32) -> Affine3A {
        let Some((from, since)) = r.asks else { r.drawn = Some(to); return to };
        // (it is taken by the end that is uppermost, and hung up by the one that will be; in between the fingers slide along it)
        let end = |a: &Affine3A| Vec3::NEG_Y * if a.transform_vector3(Vec3::NEG_Y).y > 0.25 { (long - 0.08).max(0.0) } else { 0.0 };
        let palm = |a: &Affine3A| a.transform_point3(end(a)) + Vec3::Y * picker::GRIP;
        let (a, z) = (palm(&from), palm(&to));
        let b = &mut self.hand;
        let out = match b.has.as_mut().filter(|q| q.0 == p.tok) {
            Some(q) => {
                q.3 = self.beat;
                let t = q.1;
                let s = |lo: f32, hi: f32| { let x = ((t - lo) / (hi - lo)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
                let up = (0.28 + 0.07 * a.distance(z)) * (s(0.0, 1.0) * std::f32::consts::PI).sin();
                let (over, down) = (s(0.12, 0.86), s(0.05, 0.95));
                b.palm = Vec3::new(a.x + (z.x - a.x) * over, a.y + (z.y - a.y) * down + up, a.z + (z.z - a.z) * over);
                let turn = Quat::from_mat3a(&from.matrix3).normalize().slerp(Quat::from_mat3a(&to.matrix3).normalize(), s(0.18, 0.88));
                let by = end(&from).lerp(end(&to), s(0.30, 0.72));
                let at = Affine3A::from_rotation_translation(turn, b.palm - Vec3::Y * picker::GRIP) * Affine3A::from_translation(-by);
                if t >= 1.0 {
                    (b.has, r.asks, r.soft) = (None, None, Soft::default());
                    if r.dist < 16.0 { m.heard.push(("arm.mill.clip", h.room.transform_point3(z), 0.35, 1.0)); }
                    to
                } else { at }
            }
            // (it has more to do than it can do: then it is there, as it always was)
            None if since > 7.0 => { r.asks = None; to }
            None => {
                r.asks = Some((from, since + m.dt));
                b.waits.push((p.tok, a, a.distance(z)));
                from
            }
        };
        r.drawn = Some(out);
        out
    }
    /// It goes to whatever waits for it, and takes hold; it brings what it has; and when there is nothing to do it feels after whoever is down there, and does not quite reach them.
    fn hand_goes(&mut self, h: &Here, m: &mut Moment) {
        let (b, beat) = (&mut self.hand, self.beat);
        let Some((mid, lo, hi)) = b.bay else { return };
        // (somebody has stopped it, or its floor stands still, or there is no current: then it hangs there with whatever it has. And when the world stands still so does it)
        let off = h.look.stations.iter().any(|s| s.id == "pegs" && (s.halt || s.dark || s.still));
        let dt = if off { 0.0 } else { m.dt.min(0.1) * h.pace.clamp(0.0, 1.5) };
        b.clock += dt;
        // ---- is anything of it to be seen?
        b.tick = b.tick.wrapping_add(1);
        b.seen += m.dt;
        if b.tick % 6 == 0 {
            let (a, z) = (h.room.transform_point3(mid + Vec3::Y * 2.4), h.room.transform_point3(b.palm));
            if a.distance(m.eye) < 32.0 && (a.distance(m.eye) < 6.0 || m.shows(a) || m.shows(z)) { b.seen = 0.0; }
        }
        let shown = b.seen < 1.0;
        let key = WAY | h.no << 32 | 0x7000_0001;
        if !shown {
            (b.has, b.open) = (None, 0.5);
            b.waits.clear();
            if b.up { if let Some(n) = m.floor.node(key) { if n.is_visible() { n.set_visible(false); } } }
            return;
        }
        // ---- what is there to do?
        let mut waits = std::mem::take(&mut b.waits);
        waits.sort_by(|x, y| x.1.distance(b.palm).total_cmp(&y.1.distance(b.palm)));
        if let Some(q) = &mut b.has { if q.3 == beat { q.1 += dt / q.2; } else { b.has = None; } }
        let you = h.room.inverse().transform_point3(m.eye);
        let mut open = 0.0;
        let mut idle = 0.0;
        if b.has.is_none() {
            let (want, fast) = if let Some((tok, at, far)) = waits.first() {
                open = 0.45;
                if b.palm.distance(*at) < 0.05 {
                    // (a moment for the fingers to shut)
                    let secs = 0.9 + far / 1.4;
                    b.has = Some((*tok, -0.25 / secs, secs, beat));
                    m.heard.push(("arm.mill.clamp", h.room.transform_point3(*at), 0.30, 1.15));
                }
                (*at, 2.8)
            } else if you.cmpgt(lo).all() && you.cmplt(hi).all() {
                // (over whoever is there, a hand's breadth higher than they can jump; and a good deal slower than they walk)
                (open, idle) = (0.75 + 0.25 * stir(b.clock * 0.5, 77), 1.0);
                (Vec3::new(you.x, (you.y + 1.05).clamp(mid.y + 2.35, mid.y + 3.4), you.z), 0.7)
            } else {
                (open, idle) = (0.45 + 0.35 * stir(b.clock * 0.3, 78), 1.0);
                if b.clock > b.until {
                    let mut d = Dice::new(h.no ^ (b.clock * 9.0) as u64);
                    b.until = b.clock + d.range(4.0, 11.0);
                    b.after = mid + Vec3::new(d.range(-0.4, 0.4) * (hi.x - lo.x - 2.0), d.range(2.2, 3.3), d.range(-0.4, 0.4) * (hi.z - lo.z - 2.0));
                }
                (b.after, 0.9)
            };
            // (it goes over everything, and comes down on it)
            let aside = (want - b.palm).with_y(0.0).length();
            let d = want + Vec3::Y * (aside - 0.1).clamp(0.0, 1.0) * 0.5 - b.palm;
            let l = d.length();
            if l > 1e-4 { b.palm += d / l * (l * 7.0).min(fast).min(l / dt.max(1e-3)) * dt; }
        } else if b.has.is_some_and(|q| q.1 > 0.96) { open = 0.5; }
        b.open += (open - b.open) * (1.0 - (-dt * 10.0).exp());
        // ---- and that is what it looks like
        let kind = Kind { make: "picker", variant: 0, house: h.house, long: 100 };
        let top = mid + Vec3::Y * picker::CEILING;
        if !m.floor.put_in(key, kind, h.room * Affine3A::from_translation(top), Some(((lo - top).with_y(-picker::CEILING), (hi - top).with_y(0.2))), m.on, false) { return; }
        b.up = true;
        if let Some(n) = m.floor.node(key) { if !n.is_visible() { n.set_visible(true); } }
        let Some(rig) = m.floor.rig(key) else { return };
        let pose = b.pose.get_or_insert_with(|| rig.still());
        rig.still_into(pose);
        picker::reaches(&rig, pose, &picker::Reach { palm: b.palm - top, yaw: 50.0 * stir(b.clock * 0.09, 79), open: b.open, clock: b.clock, idle });
        rig.solve_into(pose, &[], &mut b.frame);
        m.floor.pose(key, pose, &b.frame);
        let q = &mut Reader::new(m.store);
        let n = m.floor.light_some(key, b.lit, 8, &mut |p| round_it(q, p));
        b.lit = if b.lit + 8 >= n { 0 } else { b.lit + 8 };
    }

    // ------------------------------------------------------------- one of many (`works_many.rs`)

    /// How much room everything takes up that is kept at a station, and a pace to every side of it.
    fn room_of(&mut self, h: &Here, st: St) -> works_many::Place {
        *self.rooms.entry(st).or_insert_with(|| {
            let id = h.plan.machines[st as usize].id;
            let (lo, hi) = (0..200).filter_map(|n| h.plan.kept(id, n)).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), q| (a.min(q.translation.into()), b.max(q.translation.into())));
            works_many::Place { no: 1000 + st as u32, lo: lo - 1.2, hi: hi + 1.2, mid: 0.12 }
        })
    }
    /// Somebody is so far off that nobody sees more of them than whose head that is, and they are drawn with the others who are. (`at`: by what something has them, in the house's room.)
    fn is_one_of_many(&mut self, h: &Here, m: &mut Moment, of: works_many::Place, id: Id, r: &mut Rider, at: &Affine3A) -> bool {
        r.among = false;
        if m.cast.is_taken(id) { return false; }
        let Some(k) = m.cast.looks(id) else { return false };
        let who = mix(k ^ (id as u64) << 32);
        if r.dist < if self.many.has(who) { works_many::NEAR } else { works_many::FAR } { return false; }
        let world = h.room * *at;
        let cast = &*m.cast;
        if !self.many.far(who, of, || as_drawn(cast, id, &world), at, m.floor) { return false; }
        m.cast.many.insert(id, world);
        (r.among, r.key, r.at) = (true, who, *at);
        true
    }

    /// The same for whoever hangs in a frame, and for a frame with nobody in it: from the other side of the shaft they are one of a dozen.
    fn is_far_across(&mut self, h: &Here, m: &mut Moment, p: &Piece, who: Option<Id>, r: &Rider) -> bool {
        if who.is_some_and(|id| m.cast.is_taken(id)) || who.is_none() && !matches!(p.is, Seen::Empty) { return false; }
        if let Some(id) = who.filter(|id| great::is(h.house) && !m.cast.has_doll(*id)) { return self.needs_no_doll(h, m, id, r); }
        let key = match who { Some(id) => match m.cast.looks(id) { Some(k) => mix(k ^ (id as u64) << 32 ^ 0xF4A3), None => return false }, None => mix(p.tok as u64 ^ 0xE3B7_0000_0000) };
        if r.dist < m.sight.dolls[self.many.has(key) as usize] { return false; }
        let Some(yard) = self.yard.as_ref() else { return false };
        let no = yard.of[r.tr as usize];
        let Some(q) = self.parts.get(no as usize).and_then(|p| p.as_ref()) else { return false };
        // (a great hall is one room: whoever has fallen in it is on another way a moment later, and still one of the same dozen)
        let of = works_many::Place { no: if great::is(h.house) { works_many::HALL } else { 2000 + no as u32 }, lo: q.lo - Vec3::Y * 2.4, hi: q.hi, mid: -MIDDLE };
        let (at, room) = (r.at * Affine3A::from_quat(leans(&r.swing)), h.room * r.at);
        let world = h.room * at;
        // (they are taken as they hang there just now: as long as nobody has worked that out there is nothing to be taken)
        let rig = r.stand.filter(|_| r.held.is_some()).and_then(|k| m.floor.rig(k));
        let cast = &*m.cast;
        let burns = self.burns(h, r);
        self.many.hooks = burns;
        if !self.many.far(key, of, || as_hung(cast, who, &world, rig?, &r.frame.bones, &room), &at, m.floor) { return false; }
        if let Some(id) = who { m.cast.many.insert(id, world); if great::is(h.house) { shines(h, m, &world, None, burns); } }
        true
    }

    /// How brightly the lamp at their hook burns, in a great hall. While somebody goes with a wall it is as bright as it can be: from the other side of the hall a row that comes down is the one thing there that moves, and it is faces.
    fn burns(&self, h: &Here, r: &Rider) -> f32 {
        if h.look.power == 0 { return 0.0; }
        if self.yard.as_ref().is_some_and(|y| y.net.way(r.tr).kind == Goes::Drop) { 2.6 } else { 1.0 }
    }
    /// In a great hall: somebody who has no doll (`great_far.rs`). As long as they are far off they do not get one, and are one of a dozen as soon as whoever makes them is through; when they come near they are that still
    /// until their doll is there. (For some seconds after one has come in there is nobody in their place: that is why the first sight of such a hall is behind a door.)
    fn needs_no_doll(&mut self, h: &Here, m: &mut Moment, id: Id, r: &Rider) -> bool {
        if r.dist > m.sight.dolls[1] { m.cast.spare.insert(id); }
        let Some(k) = m.cast.made_as(id) else { return true };
        let at = r.at * Affine3A::from_quat(leans(&r.swing));
        let mid = Vec3::from(at.translation);
        let of = works_many::Place { no: works_many::HALL, lo: mid - 4.0, hi: mid + 4.0, mid: -MIDDLE };
        let (cast, black, burns) = (&*m.cast, great::black(h.house), self.burns(h, r));
        self.many.hooks = burns;
        if self.many.far(mix(k ^ (id as u64) << 32 ^ 0xF4A3), of, || as_due(cast, id, black), &at, m.floor) {
            let world = h.room * at;
            m.cast.many.insert(id, world);
            shines(h, m, &world, None, burns);
        }
        true
    }

    // ------------------------------------------------------------- for the hand (`works_hand.rs`)

    /// How much room something takes up that has neither a doll nor a node of its own (a frame with nobody in it, a basket, a shovelful of scrap), and where it is, in the house's room.
    fn takes_up(&self, yard: &Yard, r: &Rider, p: &Piece) -> Option<(Affine3A, Vec3, Vec3)> {
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let how = if r.table { Mount::Table } else { mount(yard.net.way(r.tr)) };
        let (lo, hi) = match (how, &p.is) {
            (Mount::Table, Seen::Empty) => (v(-1.10, -3.00, -0.50), v(0.70, -0.95, 0.50)),
            (Mount::Frame, Seen::Empty) => (v(-0.50, -2.28, -0.20), v(0.50, -0.42, 0.30)),
            (Mount::Basket, _) => (v(-0.22, -0.52, -0.17), v(0.22, 0.04, 0.17)),
            (Mount::Tray, Seen::Load { hot: true, .. }) => (v(-0.32, -0.80, -0.32), v(0.32, -0.34, 0.32)),
            (Mount::Tray, Seen::Load { .. }) => (v(-0.28, TRAY, -0.28), v(0.28, TRAY + 0.24, 0.28)),
            (_, Seen::Load { .. }) => (v(-0.30, 0.0, -0.30), v(0.30, 0.24, 0.30)),
            _ => return None,
        };
        let lean = if matches!(how, Mount::Frame | Mount::Table | Mount::Basket | Mount::Tray) { leans(&r.swing) } else { Quat::IDENTITY };
        Some((r.at * Affine3A::from_quat(lean), lo, hi))
    }
    /// The first of those that a line of sight meets, and how far off that is; and its corners, in the world.
    pub(crate) fn met(&self, h: &Here, eye: Vec3, dir: Vec3, reach: f32) -> Option<(Tok, f32, [Vec3; 8])> {
        let yard = self.yard.as_ref()?;
        let mut best: Option<(Tok, f32, [Vec3; 8])> = None;
        for (_, p) in h.look.ways.iter().flat_map(|w| &w.on) {
            let Some(r) = self.all.get(&p.tok).filter(|r| r.dist < reach + 3.0) else { continue };
            let Some((at, lo, hi)) = self.takes_up(yard, r, p) else { continue };
            let at = h.room * at;
            let Some(t) = meets_box(eye, dir, &at, lo, hi).filter(|t| *t < best.as_ref().map_or(reach, |b| b.1)) else { continue };
            best = Some((p.tok, t, std::array::from_fn(|i| at.transform_point3(Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z })))));
        }
        best
    }
    /// Where one would let go of something: on which way, and so many metres along it. As far as whoever looks can tell; whether it may lie there is for others to say.
    pub(crate) fn aims_at(&self, h: &Here, eye: Vec3, dir: Vec3, reach: f32) -> Option<(Tr, f32, f32)> {
        let yard = self.yard.as_ref()?;
        let own = h.room.inverse();
        let (e, d) = (own.transform_point3(eye), own.transform_vector3(dir));
        let mut best: Option<(f32, Tr, f32, f32)> = None;
        for (t, w) in yard.net.ways.iter().enumerate().filter(|q| yard.drawn[q.0]) {
            let (over, wide) = match w.kind { Goes::Cups => (0.28, 0.30), Goes::Belt => (0.06, 0.46), Goes::Line => (-0.32, 0.34), _ => continue };
            let (s0, far) = w.track.near(e + d * 1.6);
            if far > reach { continue; }
            let mut s = (s0 - 3.2).max(0.0);
            while s <= (s0 + 3.2).min(w.long()) {
                let p = w.at(s).0 + Vec3::Y * over;
                let along = (p - e).dot(d);
                let off = (p - e - d * along).length();
                if along > 0.3 && along < reach && off < wide && best.is_none_or(|b| off / wide < b.0) { best = Some((off / wide, t as Tr, s, along)); }
                s += 0.08;
            }
        }
        best.map(|b| (b.1, b.2, b.3))
    }
    /// How many dozens of those who are far off, and how many they are; how many frames, how many things on the ways, how many of the models that the ways are.
    pub(crate) fn drawn(&self) -> [usize; 5] {
        let (a, b) = self.many.count();
        [a, b, self.all.values().filter(|r| r.stand.is_some()).count(), self.goers.len(), self.stood.iter().filter(|q| q.shown).count()]
    }
    /// Where something on a way is that has no node of its own, in the world.
    pub(crate) fn spot(&self, h: &Here, tok: Tok, thing: bool) -> Option<Vec3> {
        self.all.get(&tok).filter(|r| r.beat == self.beat && (!thing || r.among)).map(|r| h.room.transform_point3(r.at.translation.into()))
    }
    /// A frame with nobody in it: from its own space (the rail at nought) to the world, how fast it goes, and which way; nothing, if it has gone in somewhere.
    pub(crate) fn frame(&self, h: &Here, tok: Tok) -> Option<(Affine3A, f32)> {
        let r = self.all.get(&tok).filter(|r| r.beat == self.beat && !r.table)?;
        let yard = self.yard.as_ref()?;
        (mount(yard.net.way(r.tr)) == Mount::Frame).then(|| (h.room * r.at * Affine3A::from_quat(leans(&r.swing)), r.speed))
    }
    /// The frames with nobody in them whose hooks are near a place in the world: under which docket, and where the hooks are.
    pub(crate) fn hooks_near(&self, h: &Here, at: Vec3, far: f32) -> Vec<(Tok, Affine3A)> {
        h.look.ways.iter().flat_map(|w| &w.on).filter(|q| matches!(q.1.is, Seen::Empty)).filter_map(|(_, p)| Some((p.tok, self.frame(h, p.tok)?.0))).filter(|(_, f)| (Vec3::from(f.translation) - at).length() < far).collect()
    }
    /// Something has walked into whoever wears that docket, or has pulled at it: so fast, in the world, metres a second.
    pub(crate) fn jostled(&mut self, h: &Here, tok: Tok, by: Vec3) {
        let Some(r) = self.all.get_mut(&tok) else { return };
        let own = (h.room * r.at).inverse().transform_vector3(by);
        // (its foot goes ahead when it is turned about x, and to the right about z)
        r.swing.knock([-own.z / 1.5, own.x / 1.5]);
        r.until = r.until.min(0.0);
        // (they hold tight, or look who that was)
        r.wants = Some((if r.seed.wrapping_add(self.beat as u64) & 2 == 0 { Ask::Brace } else { Ask::Behind }, f32::INFINITY));
    }
    /// What one can stand on that goes somewhere, between two corners in the world: how much room it takes up, and how whoever stands on it is carried, metres a second.
    pub(crate) fn beds(&self, h: &Here, lo: Vec3, hi: Vec3, out: &mut Vec<([f32; 6], Vec3)>) {
        let Some(yard) = self.yard.as_ref() else { return };
        let back = h.room.inverse();
        let (a, b) = (back.transform_point3(lo), back.transform_point3(hi));
        let (a, b) = (a.min(b), a.max(b));
        for q in yard.beds.iter().filter(|q| q.lo.cmplt(b).all() && q.hi.cmpgt(a).all()) {
            let (p, r) = (h.room.transform_point3(q.lo), h.room.transform_point3(q.hi));
            let (p, r) = (p.min(r), p.max(r));
            let v = self.runs.speed.get(q.tr as usize).copied().unwrap_or(0.0) * h.pace.min(1.0);
            out.push(([p.x, p.y, p.z, r.x, r.y, r.z], h.room.transform_vector3(q.way) * v));
        }
    }

    /// All of them: which way it is, the middle of the top of each piece, which way it goes and how fast.
    pub(crate) fn all_beds(&self, h: &Here) -> Vec<(String, Vec3, Vec3, f32)> {
        let Some(yard) = self.yard.as_ref() else { return vec![] };
        yard.beds.iter().map(|q| (yard.net.way(q.tr).id.clone(), h.room.transform_point3(((q.lo + q.hi) * 0.5).with_y(q.hi.y)), h.room.transform_vector3(q.way), self.runs.speed.get(q.tr as usize).copied().unwrap_or(0.0))).collect()
    }

    // ------------------------------------------------------------- what they look at

    /// What somebody has their eyes on just now, in the world: whoever stands before them, whatever is being done to somebody in the bay they go by, the next one on the rail, their own
    /// hands. Nothing: whatever they have been said to look at.
    fn looks_at(&mut self, h: &Here, m: &Moment, id: Id, p: &Piece, r: &mut Rider, face: Vec3) -> Option<Vec3> {
        // (a switch is thrown, and heads turn to it one after another, down the rail as far as it is heard: eight metres in a second. Whoever has no eyes for machines does not)
        if let Some((at, t)) = self.clack.filter(|c| c.1 != r.clack) {
            let far = at.distance(h.room.inverse().transform_point3(face));
            if far > 24.0 || m.clock < t || m.clock > t + 6.0 { r.clack = t; }
            else if m.clock > t + 0.12 + far / 8.0 {
                r.clack = t;
                let mut d = Dice::new(r.seed ^ (t * 7.0) as u64);
                let work = m.cast.told(id).and_then(|q| q.make).map_or(1.0, |k| habit(k.class, k.model).eyes.work);
                if d.chance((0.2 + 0.55 * work).min(0.95) * (1.0 - far / 40.0)) { (r.eyes, r.until) = (Eyes::At(at), m.clock + d.range(0.7, 1.8)); }
            }
        }
        if m.clock > r.until || r.until > m.clock + 30.0 {
            let mut d = Dice::new(r.seed ^ (m.clock * 7.0) as u64);
            // (what somebody has eyes for, and for how long, is as it was with whatever they did before they hung here)
            let e = m.cast.told(id).and_then(|q| q.make).map_or(&bloom_core::anim::habit::SEES, |k| &habit(k.class, k.model).eyes);
            r.until = m.clock + d.range(e.secs[0], e.secs[1]);
            r.beside = [1.0f32, -1.0].map(|way| self.is_beside(h, r, way));
            // (whoever talks looks at whomever they talk to)
            let talks = m.cast.told(id).is_some_and(|q| q.talk > 0.0);
            // (whoever has been brought there by whoever is looking on looks for them, and right across the shaft)
            let yours = h.look.yours.contains(&p.tok);
            let you = m.you.here && m.eye.distance(face) < if yours { 26.0 } else { 7.5 };
            let own = h.room.inverse().transform_point3(face);
            let near = self.works.iter().filter(|w| w.2 != Some(id)).map(|w| (w.0, w.1.distance(own))).filter(|w| w.1 < 7.5).min_by(|a, b| a.1.total_cmp(&b.1));
            // (whoever has been called and hangs before the gate has eyes for one thing only)
            let called = p.to.filter(|st| near.is_some_and(|n| n.0 == *st));
            let next = r.beside[if d.chance(0.6) { 0 } else { 1 }].or(r.beside[0]).or(r.beside[1]);
            let at = |up: f32, d: &mut Dice| Eyes::At(own + Vec3::new(d.range(-0.4, 0.4), up, d.range(-0.4, 0.4)));
            let hands = |d: &mut Dice| Eyes::At(own + Vec3::new(if d.chance(0.5) { 0.36 } else { -0.36 }, 0.46, 0.0));
            // each of them with how much there is to be said for it
            let of = [
                if you { (if yours { 2.4 } else { 1.5 }) * e.you } else { 0.0 },
                if let Some(st) = called { if near.is_some_and(|n| n.0 == st) { 2.6 * e.work } else { 0.0 } } else if near.is_some() { 0.9 * e.work } else { 0.0 },
                if next.is_some() { 0.34 * e.next } else { 0.0 },
                0.10 * e.up, 0.12 * e.down, 0.05 * e.hands, 0.18,
            ];
            let mut q = d.f() * of.iter().sum::<f32>();
            let n = of.iter().position(|w| { q -= w; q < 0.0 }).unwrap_or(6);
            r.eyes = if talks { Eyes::Own } else {
                match (n, near, next) {
                    (0, ..) => Eyes::You,
                    (1, Some((st, _)), _) => Eyes::There(called.unwrap_or(st)),
                    (2, _, Some(o)) => Eyes::Who(o),
                    (3, ..) => at(0.9, &mut d),
                    (4, ..) => at(-0.8, &mut d),
                    (5, ..) => hands(&mut d),
                    _ => Eyes::Own,
                }
            };
            // (and after what was theirs)
            if !talks && d.chance(0.4) { if let Some(o) = was_theirs(h, p).find(|o| m.lay(h, o).is_some_and(|a| Vec3::from(a.translation).distance(face) < 7.0)) { r.eyes = Eyes::Thing(o.tok); } }
            if d.chance(0.10) { if let Some(o) = m.cast.near(face, 3.4).map(|q| q.1).find(|o| *o != id) { r.eyes = Eyes::Who(o); } }
        }
        match r.eyes {
            Eyes::Own => None,
            Eyes::You => Some(m.eye),
            Eyes::There(st) => {
                let (_, at, who) = self.works.iter().find(|w| w.0 == st)?;
                who.and_then(|id| m.cast.face(id)).or(Some(h.room.transform_point3(*at)))
            }
            Eyes::Who(id) => m.cast.face(id),
            Eyes::Thing(t) => was_theirs(h, p).find(|o| o.tok == t).and_then(|o| m.lay(h, o)).map(|a| a.translation.into()),
            Eyes::At(q) => Some(h.room.transform_point3(q)),
        }
    }

    /// Whoever goes along the same way next before them (1), or next after them (-1), if that is not far.
    fn is_beside(&self, h: &Here, r: &Rider, way: f32) -> Option<Id> {
        let w = h.look.ways.iter().find(|w| w.tr == r.tr)?;
        let own = w.on.iter().min_by(|a, b| (a.0 - r.s).abs().total_cmp(&(b.0 - r.s).abs()))?.1.tok;
        w.on.iter().filter(|q| q.1.tok != own && (q.0 - r.s) * way > 0.0 && (q.0 - r.s).abs() < 4.5).min_by(|a, b| (a.0 - r.s).abs().total_cmp(&(b.0 - r.s).abs())).and_then(|q| h.who(&q.1))
    }

    // ------------------------------------------------------------- and all the rest

    fn lets_go(&mut self, floor: &mut Floor, r: &mut Rider) {
        if let Some(k) = r.stand.take() {
            if let Some(n) = floor.node(k) { n.set_visible(false); }
            if r.table { self.laid.push(k) } else { self.free.push(k) }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn adds(&mut self, y: &Yard, tr: Tr, what: Bears, at: Affine3A, lean: Quat, full: bool, glow: f32, heat: f32, which: usize) {
        if self.due.get(y.of[tr as usize] as usize) != Some(&true) { return; }
        self.goers.push(Goer { part: y.of[tr as usize], what, at, lean, full, glow, heat, which });
    }

    /// The models that have come are hung up, and those of which nothing is to be seen are not drawn.
    fn sets_up(&mut self, h: &Here, m: &mut Moment) {
        let eye = h.room.inverse().transform_point3(m.eye);
        for (i, p) in self.parts.iter().enumerate() {
            let (Some(p), q) = (p, &mut self.stood[i]) else { continue };
            let key = key_of(h, i);
            q.seen += m.dt;
            // (whoever is on that floor sees something of it, wherever they look)
            let within = eye.cmpge(p.lo - Vec3::new(3.0, 1.0, 3.0)).all() && eye.cmple(p.hi + Vec3::new(3.0, 2.5, 3.0)).all();
            if within || m.cast.bare { q.seen = 0.0; }
            else if !p.rows.marks.is_empty() {
                for _ in 0..if q.shown { 2 } else { 6 } {
                    q.mark = (q.mark + 7) % p.rows.marks.len();
                    let w = h.room.transform_point3(p.rows.marks[q.mark]);
                    if w.distance(m.eye) < m.sight.marks && m.shows(w) { q.seen = 0.0; break; }
                }
            }
            let want = q.seen < 1.6;
            if want && !q.up {
                let hall = light_of(h);
                if !m.floor.put_under(key, p.kind, h.room, Some((p.lo, p.hi)), hall, m.on, false) { continue; }
                (q.up, q.shown) = (true, true);
                if let Some(d) = self.due.get_mut(i) { *d = true; }
                q.used = p.pools.iter().map(|o| o.n).collect();
                q.lit = 0;
                if hall.is_none() { let r = &mut Reader::new(m.store); m.floor.light(key, &mut |p| round_it(r, p)); }
            }
            if q.up && want != q.shown {
                q.shown = want;
                if let Some(d) = self.due.get_mut(i) { *d = want; }
                if let Some(n) = m.floor.node(key) { n.set_visible(want); }
            }
            // (one of them after another is looked at again: lamps go out now and then, and that is all)
            if q.up && q.shown && i == self.beat as usize % self.parts.len().max(1) && light_of(h).is_none() {
                let r = &mut Reader::new(m.store);
                let n = m.floor.light_some(key, q.lit, 90, &mut |p| round_it(r, p));
                q.lit = if q.lit + 90 >= n { 0 } else { q.lit + 90 };
            }
        }
    }

    /// What runs has run; what goes on it is where it is.
    fn lays_out(&mut self, h: &Here, m: &mut Moment, y: &Yard) {
        let mut taken: FxHashMap<Tr, Vec<f32>> = FxHashMap::default();
        // (whoever is there, once: which way, how far along it, and where that is)
        let there: Vec<(Tr, f32, Vec3)> = self.all.values().filter(|r| r.beat == self.beat).map(|r| (r.tr, r.s, r.at.translation.into())).collect();
        // ---- the empty ones between those that have somebody in them
        for r in &there { if !Carrier::on(y.net.way(r.0)).is_empty() { taken.entry(r.0).or_default().push(r.1); } }
        let mut v = vec![];
        for (t, w) in y.net.ways.iter().enumerate().filter(|q| y.drawn[q.0]) {
            let Some(c) = Carrier::on(w).first() else { continue };
            if self.due.get(y.of[t] as usize) != Some(&true) || *c == Carrier::Plate { continue; }
            let none = vec![];
            between(w.long(), w.pitch, self.runs.past(t as Tr, w.pitch), taken.get(&(t as Tr)).unwrap_or(&none), &mut v);
            let close = self.close.get(y.of[t] as usize) == Some(&true);
            for s in &v {
                let (at, yaw) = y.net.stands(t as Tr, *s, None);
                let sway = if close { Quat::from_rotation_x(stir(*s * 0.7 + m.clock * 0.4, t as u64) * 0.05) * Quat::from_rotation_z(stir(*s * 0.9 + m.clock * 0.3, t as u64 + 9) * 0.05) } else { Quat::IDENTITY };
                self.adds(y, t as Tr, Bears::On(*c), Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), at), sway, false, 0.15, 0.0, 0);
            }
        }
        // (what goes along, sorted by which of the models it is a part of, and as what)
        let mut sorts = std::mem::take(&mut self.sorts);
        sorts.values_mut().for_each(Vec::clear);
        for (k, g) in self.goers.iter().enumerate() { sorts.entry((g.part, g.what)).or_default().push(k as u32); }
        for (i, p) in self.parts.iter().enumerate() {
            let (Some(p), q) = (p, &mut self.stood[i]) else { continue };
            if self.due.get(i) != Some(&true) || !q.up { continue; }
            let key = key_of(h, i);
            for r in &p.rows.runs {
                if self.runs.speed.get(r.tr as usize).is_some_and(|v| *v > 0.0) || q.used.is_empty() { m.floor.runs(key, r.from as usize, r.n as usize, self.runs.past(r.tr, LINK)); }
            }
            for d in &p.rows.drums { let a = (self.runs.all(d.tr) / d.r as f64).rem_euclid(std::f64::consts::TAU) as f32; m.floor.part(key, d.bone as usize, &(p.rests[d.bone as usize] * Affine3A::from_rotation_x(-a)), 0.0, 1.0); }
            // ---- switches: thrown a little before whoever is called gets there, and back when they are through
            for q in &p.rows.points {
                let to = match y.net.way(q.off).to { End::At(st) => Some(st), _ => None };
                let on = there.iter().any(|r| r.0 == q.off && r.1 < 1.3 || to.is_some() && r.2.distance_squared(q.at) < 1.7 && h.look.ways.get(r.0 as usize).is_some_and(|w| w.on.iter().any(|o| o.1.to == to && (o.0 * y.net.way(r.0).k - r.1).abs() < 0.4)));
                let t = &mut self.thrown[q.off as usize];
                let was = *t;
                *t = (*t + if on { m.dt / 0.28 } else { -m.dt / 0.5 }).clamp(0.0, 1.0);
                if was == *t { continue; }
                if (was - 0.5) * (*t - 0.5) <= 0.0 && on { self.clack = Some((q.at, m.clock)); }
                if (was - 0.5) * (*t - 0.5) <= 0.0 { let w = h.room.transform_point3(q.at); if w.distance(m.eye) < 26.0 { m.heard.push(("arm.mill.switch_rail", w, 0.7, if on { 1.0 } else { 0.9 })); } }
                let k = *t * *t * (3.0 - 2.0 * *t);
                m.floor.part(key, q.tongue as usize, &(p.rests[q.tongue as usize] * Affine3A::from_rotation_y((q.deg * k).to_radians())), 0.0, 1.0);
                m.floor.part(key, q.arm as usize, &(p.rests[q.arm as usize] * Affine3A::from_rotation_z((38.0 * k * (1.0 + 0.2 * (k * 9.0).sin() * (1.0 - k)) * if q.deg > 0.0 { 1.0 } else { -1.0 }).to_radians())), 0.0, 1.0);
            }
            // ---- a rib gives where somebody slides by under it
            for g in &p.rows.rings {
                let w = y.net.way(g.tr);
                let some = self.swells.iter().any(|s| s.0 == g.tr);
                if !some && self.beat % 40 != 0 { continue; }
                for k in 0..g.n {
                    let s = (k as f32 + 0.5) / g.n as f32 * w.long();
                    let wide = self.swells.iter().filter(|q| q.0 == g.tr).map(|q| { let d = (s - q.1) / 0.55; q.2 * (-d * d).exp() }).fold(0.0, f32::max);
                    let b = (g.from + k) as usize;
                    m.floor.part(key, b, &(p.rests[b] * Affine3A::from_scale(Vec3::new(1.0 + 0.05 * wide, 1.0 + 0.09 * wide, 1.0))), 0.0, 1.0);
                }
            }
            // ---- and whatever goes along
            let Some(mut on) = m.floor.parts(key) else { continue };
            for (k, o) in p.pools.iter().enumerate() {
                let Some(f) = y.shapes.get(&o.what) else { continue };
                let mut n = 0;
                let mut had = [0usize; ways::HEAPS];
                for g in sorts.get(&(i as u8, o.what)).into_iter().flatten().map(|k| &self.goers[*k as usize]) {
                    // (of heaps there are five shapes, and each of them keeps its own)
                    let slot = if o.what == Bears::Heap { let c = g.which % ways::HEAPS; had[c] += 1; (had[c] - 1) * ways::HEAPS + c } else { n += 1; n - 1 };
                    if slot >= o.n { continue; }
                    let from = if g.full { &f.shut } else { &f.open };
                    let leans = if g.lean == Quat::IDENTITY { g.at } else { g.at * pivot(o.what) * Affine3A::from_quat(g.lean) * pivot(o.what).inverse() };
                    for (b, rest) in from.iter().enumerate() {
                        // (what hangs from the way itself stays upright; everything on it leans)
                        let at = if b == 0 && o.per > 1 { g.at * *rest } else { leans * *rest };
                        on.part(o.from + slot * o.per + b, &at, g.heat, if f.glows[b] { g.glow } else { 1.0 });
                    }
                }
                // (whatever was there in the last picture and is not in this one is put away)
                if o.what == Bears::Heap {
                    for c in 0..ways::HEAPS { for j in had[c]..o.n / ways::HEAPS { on.part(o.from + j * ways::HEAPS + c, &Affine3A::from_scale(Vec3::ZERO), 0.0, 0.0); } }
                    continue;
                }
                let was = q.used.get(k).copied().unwrap_or(o.n);
                for j in n.min(o.n)..was.min(o.n) { for b in 0..o.per { on.part(o.from + j * o.per + b, &Affine3A::from_scale(Vec3::ZERO), 0.0, 0.0); } }
                if let Some(u) = q.used.get_mut(k) { *u = n.min(o.n); }
            }
        }
        self.sorts = sorts;
    }

    /// What one hears of them: the nearest few, for as long as they run.
    fn sounds(&mut self, h: &Here, m: &mut Moment, y: &Yard) {
        let n = y.net.ways.len();
        for _ in 0..10.min(n) {
            self.ear = (self.ear + 1) % n;
            let w = y.net.way(self.ear as Tr);
            let own = h.room.inverse().transform_point3(m.eye);
            let (s, _) = w.track.near(own);
            let p = h.room.transform_point3(w.at(s).0);
            self.ears[self.ear] = (p, p.distance(m.eye));
        }
        for (k, name, loud, far, most) in [(Goes::Rail, "arm.on.mill.rail", 0.34, 13.0, 3usize), (Goes::Belt, "arm.on.mill.belt", 0.55, 14.0, 2), (Goes::Cups, "arm.on.mill.chainrun", 0.42, 11.0, 2), (Goes::Lift, "arm.on.mill.chainrun", 0.5, 12.0, 2), (Goes::Wire, "arm.on.mill.wires", 0.4, 10.0, 1), (Goes::Line, "arm.on.mill.rollers", 0.4, 10.0, 1), (Goes::Plate, "arm.on.mill.rollers", 0.34, 9.0, 2)] {
            let mut near: Vec<(usize, f32)> = (0..n).filter(|t| y.net.way(*t as Tr).kind == k && y.drawn[*t] && self.ears[*t].1 < far && self.runs.speed.get(*t).is_some_and(|v| *v > 0.03)).map(|t| (t, self.ears[t].1)).collect();
            near.sort_by(|a, b| a.1.total_cmp(&b.1));
            for (t, d) in near.into_iter().take(most) {
                let v = self.runs.speed[t];
                m.hums.push((WAY | h.no << 32 | 0x2000_0000 | t as u64, name, self.ears[t].0, loud * (1.0 - d / far) * (0.6 + v).min(1.2), 0.92 + 0.02 * (t % 7) as f32));
            }
        }
    }
}

// ------------------------------------------------------------------------------------------ small things

/// The small lamp at every hook in a great hall, over whoever hangs there at `at` (in the world): from far off a point of light and their face under it (`works_many.rs`), and from near by (`near`: under which docket) a lamp. `burns`: how brightly.
fn shines(h: &Here, m: &mut Moment, at: &Affine3A, near: Option<Tok>, burns: f32) {
    const HUE: [f32; 3] = [1.0, 0.62, 0.27];
    if burns <= 0.0 { return; }
    let p = at.transform_point3(works_many::HOOK);
    match near {
        Some(tok) => m.air.lamp(WAY | h.no << 32 | 0x9000_0000 | (tok & 0xFFF_FFFF) as u64, p, HUE.map(|c| c * 1.2 * burns.sqrt()), 2.1 + 0.3 * burns),
        None => m.air.cones.push(crate::mill_air::Cone { power: 0.30 * burns, ..crate::mill_air::Cone::small(p, HUE, 1.4) }),
    }
}
fn key_of(h: &Here, i: usize) -> u64 {
    WAY | h.no << 32 | 0x8000_0000 | i as u64
}
/// About which place one of them swings.
fn pivot(b: Bears) -> Affine3A {
    match b { Bears::On(Carrier::Cup) => Affine3A::from_translation(Vec3::Y * 0.08), _ => Affine3A::IDENTITY }
}
/// An arm or a leg, and nobody's: what a hand can take hold of.
fn is_a_limb(p: &Piece) -> bool {
    matches!(&p.is, Seen::Part(l) if l.pressed.is_none() && l.seat() != Seat::Torso)
}
/// A rail is never quite even: how that shakes whoever goes along it.
fn rough(r: &Rider) -> [f32; 2] {
    if r.speed.abs() > 0.02 { [stir(r.gone * 1.9, r.seed) * 0.5, stir(r.gone * 2.3, r.seed ^ 3) * 0.7] } else { [0.0; 2] }
}
fn leans(s: &Swing) -> Quat {
    Quat::from_rotation_x(s.a[0]) * Quat::from_rotation_z(s.a[1])
}
/// How a frame has somebody whom nobody sees.
fn at_rest(up: f32) -> Held {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y - 0.32, z);
    Held { seat: Affine3A::from_translation(Vec3::NEG_Y * (hanger::SEAT + up)), pins: vec![(J::WristL, v(-0.38, -0.80, -0.06), 1.0), (J::WristR, v(0.38, -0.80, -0.06), 1.0), (J::AnkleL, v(-hanger::ANKLE, -2.12, 0.10), 0.7), (J::AnkleR, v(hanger::ANKLE, -2.12, 0.10), 0.7)], ..Default::default() }
}
/// How large something is that lies there: across, along, and through it, metres.
fn size_of(p: &Piece, who: Option<Id>, m: &Moment) -> Vec3 {
    let box_of = |l: &bloom_core::droid::Lump| { let (lo, hi) = l.bulk(); hi - lo };
    match &p.is {
        Seen::Part(l) => box_of(l),
        Seen::Block(v) => { let trunk = v.iter().any(|l| l.seat() == Seat::Torso); Vec3::splat(mould(if trunk { p.plate.kg.max(4.0) } else { p.plate.kg.max(4.0) * 0.30 })) }
        Seen::Soul(_) | Seen::Pair(..) => match who.and_then(|id| m.cast.figure(id)).and_then(|f| f.pressed.map(|q| Vec3::from(q.size))) { Some(s) => s, None if p.what == What::Cube => Vec3::splat(mould(p.plate.kg.max(8.0))), None => Vec3::new(0.5, if p.what == What::Head { 0.3 } else { 1.6 }, 0.3) },
        Seen::Ware(w) => if let Ware::Goods(v) = &**w { crate::works_goods::size_of(v) } else { Vec3::splat(0.3) },
        _ => Vec3::splat(0.3),
    }
}
/// So far under the wire is the bottom of a basket, metres (`ways::carrier`).
const LOW: f32 = -0.49;
/// How something lies that has a place for itself: its longest side the way the belt goes, and the thinnest of the others up. Where its middle is, over what it lies on.
fn lies_down(size: Vec3, d: &mut Dice) -> Affine3A {
    use std::f32::consts::FRAC_PI_2;
    let yaw = Quat::from_rotation_y(d.range(-0.20, 0.20));
    let turn = if size.y > 1.25 * size.x.max(size.z) {
        // (over on to its face, or on to its side)
        yaw * Quat::from_rotation_x(-FRAC_PI_2) * if size.x < size.z { Quat::from_rotation_y(FRAC_PI_2) } else { Quat::IDENTITY }
    } else if size.x > size.z { yaw * Quat::from_rotation_y(FRAC_PI_2) } else { yaw };
    let m = Mat3::from_quat(turn);
    let high = m.x_axis.y.abs() * size.x + m.y_axis.y.abs() * size.y + m.z_axis.y.abs() * size.z;
    Affine3A::from_rotation_translation(turn, Vec3::Y * high * 0.5)
}
/// And in a basket that is two hands wide: whatever is longer than that stands in it, and leans.
fn in_the_basket(size: Vec3, d: &mut Dice) -> Affine3A {
    let long = size.max_element();
    if long < 0.34 { return lies_down(size, d); }
    let own = if size.y >= long { Vec3::Y } else if size.x >= long { Vec3::X } else { Vec3::Z };
    let side = if d.chance(0.5) { 1.0f32 } else { -1.0 };
    let way = Vec3::new(0.34 * side, 0.94, 0.0).normalize();
    Affine3A::from_rotation_translation(Quat::from_rotation_arc(own, way) * Quat::from_axis_angle(own, d.range(-0.6, 0.6)), Vec3::new(-0.10 * side, 0.03, 0.0) + way * long * 0.5)
}
/// The middle of a block, or of a plate, that lies on something: a plate lies flat, with its face up.
fn lying(size: Vec3, d: &mut Dice) -> Affine3A {
    let yaw = Quat::from_rotation_y(d.range(-0.22, 0.22));
    if size.z < size.x * 0.4 { Affine3A::from_rotation_translation(yaw * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), Vec3::Y * (size.z * 0.5 + 0.004)) } else { Affine3A::from_rotation_translation(yaw, Vec3::Y * size.y * 0.5) }
}
/// Where the root of a limb is that has come to lie on something: along it, more or less (`skew`, radians), on its back or on its side; and rolling, if it does.
fn limb_lies(size: Vec3, d: &mut Dice, skew: f32, rolls: f32) -> Affine3A {
    let way = d.range(-skew, skew) + if d.chance(0.5) { std::f32::consts::PI } else { 0.0 };
    let roll = [0.0f32, 1.4, -1.4, 3.0][d.below(4)] + d.range(-0.2, 0.2) + rolls;
    let (sn, c) = roll.sin_cos();
    let q = Quat::from_rotation_y(way) * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_y(roll);
    let high = (size.z * c.abs() + size.x * sn.abs()) * 0.40;
    Affine3A::from_rotation_translation(q, Vec3::new(d.range(-0.10, 0.10), high, d.range(-0.05, 0.05)) + q * Vec3::Y * size.y * 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The trolley of a table sits over the place from which it is said to hang.
    #[test]
    fn a_table_hangs_from_its_trolley() {
        let rig = cradle::MAKE.bones(&Spec { variant: 0, long: 1.0, house: 0 });
        let t = Vec3::from(rig.bones[rig.bone("cradle.trolley") as usize].rest.translation);
        assert!((t + UNDER_IT).length() < 0.01, "{t} and {UNDER_IT}");
    }
}
