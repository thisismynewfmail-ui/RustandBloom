//! The ways of a works as one sees them: the girder that frames hang from with the chain on it, the guides that cups go up and down in, belts, slides, cages, hoists, the wire for the
//! baskets and the rope for the washing; and what goes on them when nobody is in it: trays, baskets, pegs, tubs.
//!
//! A house has a hundred and seventy ways. All that belong together are one model here ([`Rows`], [`rows`]), in the house's own room, so that a floor is one thing to draw and
//! not thirty. Whatever runs on them (links, teeth, slats) sits in short straight pieces, each on a part of its own that never moves; and the card is told
//! once in every picture how far it has run ([`crate::rig::RUNS`]), for each way by itself, because each may stand by itself. So a hall full of belts costs a number to a belt.
//!
//! What it hangs on is looked for when it is built: `solid` says where the house is. A rail under a ceiling hangs on a yoke, one with a rail over it hangs on that by ribs that go
//! round whoever goes by between them, and one with nothing near it hangs on rods from wherever the house begins.
//!
//! Whatever travels in numbers, a hundred cups on one chain, is one model too: the one cup as often as it is wanted ([`Rig::many`]).

use crate::dice::{mix, Dice};
use crate::flow::{End, Kind, Tr};
use crate::kit::{Bench, Bone, Cast, Id, BASE, F};
use crate::ride::{Lay, Net};
use crate::rig::{Rig, RUNS};
use crate::station::Spec;
use crate::stuff as S;
use glam::{Affine3A, Mat3, Quat, Vec3};

/// So far apart is whatever runs on a way: links, teeth, slats. A way that has run so far looks as it did.
pub const LINK: f32 = 0.25;
/// How wide a belt is between its cheeks; and the one on which what people had about them goes along behind the row.
pub const WIDE: f32 = 0.86;
pub const NARROW: f32 = 0.50;
/// The two chains between which cups are carried are so far out from the middle.
pub const REINS: f32 = 0.27;
/// So far under the chains of a hoist is what lies on one of its shelves.
pub const TRAY: f32 = -0.62;
/// How far apart the ribs of a cage are; and so far under the way itself is the trough in it, for whoever goes down there lies in the middle of it.
pub const RING: f32 = 0.42;
pub const SINKS: f32 = 0.15;

/// What runs on one of them: on which parts of the model (they stand still, and what is on them is moved along).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run { pub tr: Tr, pub from: Id, pub n: Id }
/// Something round that turns as the way goes: so large, about its own x.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drum { pub tr: Tr, pub bone: Id, pub r: f32 }
/// A switch: which way it leads off to; its tongue and how far that is thrown, degrees; the arm that says so, and its lamp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Points { pub off: Tr, pub tongue: Id, pub deg: f32, pub arm: Id, pub lamp: usize, pub at: Vec3 }
/// The ribs of a cage, one after the other: each gives a little when somebody goes by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rings { pub tr: Tr, pub from: Id, pub n: Id }

/// Many ways as one model, in the house's own room.
#[derive(Clone, Debug, Default)]
pub struct Rows {
    pub rig: Rig,
    pub runs: Vec<Run>,
    pub drums: Vec<Drum>,
    pub points: Vec<Points>,
    pub rings: Vec<Rings>,
    /// places on them, a few metres apart: is any of them to be seen?
    pub marks: Vec<Vec3>,
}

/// Which ways are one model: the Line in the shaft; the wells with their hoists; and floor by floor everything else. By the names they go by.
pub fn groups(net: &Net) -> Vec<(String, Vec<Tr>)> {
    let mut out: Vec<(String, Vec<Tr>)> = vec![];
    for (i, w) in net.ways.iter().enumerate() {
        let line = w.kind == Kind::Rail && ["down.", "by.", "fires", "up"].iter().any(|p| w.id.starts_with(p));
        let tall = { let (lo, hi) = w.track.points().iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y))); hi - lo };
        let name = if line { "line".to_string() } else if w.kind == Kind::Lift && tall > 12.0 { "wells".to_string() } else { format!("floor{}", w.floor) };
        match out.iter_mut().find(|g| g.0 == name) { Some(g) => g.1.push(i as Tr), None => out.push((name, vec![i as Tr])) }
    }
    out
}

/// The same in a great hall, where a floor goes round forty metres by sixty-four: floor by floor, wall by wall, and either wall in stretches of twenty metres. So whoever stands before one of them has not all the others before them
/// as if they were as near, and what is behind a corner is not drawn.
pub fn stretches(net: &Net) -> Vec<(String, Vec<Tr>)> {
    let mut out: Vec<(String, Vec<Tr>)> = vec![];
    for (i, w) in net.ways.iter().enumerate() {
        let (lo, hi) = w.track.points().iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        let mid = (lo + hi) * 0.5;
        // (what goes from wall to wall, or all along the hall, belongs to neither)
        let side = if hi.x - lo.x > 24.0 || hi.z - lo.z > 34.0 { "all".to_string() } else { format!("{}.{}", (mid.x / 31.0).floor(), (mid.z / 20.0).floor()) };
        let name = format!("floor{}.{side}", w.floor);
        match out.iter_mut().find(|g| g.0 == name) { Some(g) => g.1.push(i as Tr), None => out.push((name, vec![i as Tr])) }
    }
    out
}

/// What a place is called over whose switch one hangs: what is on the plate beside it, for whoever is called there to read.
pub fn plate(station: &str) -> &'static str {
    match station {
        "hang" => "FRAMES", "strip" => "PROPERTY", "sorter" => "GRADING", "gills" => "BATH", "interview" => "QUESTIONS", "undoer.a" | "undoer.b" => "PARTS", "pull" => "LIMBS", "header" => "HEADS",
        "drain" => "OIL", "lamps" => "CELLS", "unwind" => "WIRE", "hopper" => "REST", "pegs" => "STORE", "rebuild" => "REPAIRS", "jaws" => "JAWS", "shredder" => "TWINS", "book" => "PAGES", "mangle" => "LAUNDRY",
        "cuber" => "PARCELS", "furnace" => "HEAT", _ => "",
    }
}

/// How a piece of a way stands from so far along it to so far: its beginning at nought, -z the way it goes, x to the right of whoever goes there and level.
fn piece(w: &Lay, a: f32, b: f32) -> (Affine3A, f32) {
    let (p, q) = (w.at(a).0, w.at(b).0);
    let d = (q - p).normalize_or(Vec3::NEG_Z);
    let (s, c) = w.looks((a + b) * 0.5).sin_cos();
    let r = Vec3::new(c, 0.0, -s);
    let r = (r - d * r.dot(d)).normalize_or(d.any_orthonormal_vector());
    (Affine3A::from_mat3_translation(Mat3::from_cols(r, r.cross(d), -d), p), (q - p).length())
}
/// A way in straight pieces, each a whole number of links long, and none further from where the way goes than a finger is thick.
fn pieces(w: &Lay, most: f32) -> Vec<(f32, f32)> {
    let all = w.long();
    let n = (all / LINK).ceil().max(1.0) as usize;
    let mut v = vec![];
    let mut i = 0;
    while i < n {
        let a = i as f32 * LINK;
        let mut j = i + 1;
        while j < n && (j + 1 - i) as f32 * LINK <= most {
            let b = (j + 1) as f32 * LINK;
            let (p, q) = (w.at(a).0, w.at(b.min(all)).0);
            // (how far the way is from the straight line half way, and at a quarter)
            let off = [0.25, 0.5, 0.75].iter().map(|t| w.at(a + (b.min(all) - a) * t).0.distance(p.lerp(q, *t))).fold(0.0, f32::max);
            if off > 0.022 { break; }
            j += 1;
        }
        v.push((a, (j as f32 * LINK).min(all)));
        i = j;
    }
    v
}
/// How far it is to the house from some place, in some direction: no further than so many metres.
fn reach(solid: &dyn Fn(Vec3) -> bool, p: Vec3, d: Vec3, most: f32) -> Option<f32> {
    let mut t = 0.12;
    while t <= most {
        if solid(p + d * t) {
            // (to the inch)
            for _ in 0..4 { if solid(p + d * (t - 0.03)) { t -= 0.03; } }
            return Some(t);
        }
        t += 0.12;
    }
    None
}

/// Everything of which there are many, made once.
#[derive(Default)]
struct Stock {
    all: rustc_hash::FxHashMap<&'static str, Cast>,
}
impl Stock {
    fn get(&mut self, k: &mut Bench, name: &'static str, make: impl FnOnce(&mut Bench)) -> Cast {
        if let Some(c) = self.all.get(name) { return c.clone(); }
        let c = k.cast(make);
        self.all.insert(name, c.clone());
        c
    }
}

struct Yard<'a> {
    k: Bench,
    stock: Stock,
    net: &'a Net,
    solid: &'a dyn Fn(Vec3) -> bool,
    /// castings; and what is painted
    bone: crate::paint::Stuff,
    out: Rows,
}

/// Put them together. `which`: their numbers; `solid`: is there any of the house at some place?
pub fn rows(net: &Net, which: &[Tr], house: u8, solid: &dyn Fn(Vec3) -> bool) -> Rows {
    let seed = which.iter().fold(house as u64 + 0x3A15, |h, t| mix(h ^ *t as u64));
    let mut y = Yard { k: Bench::new(seed), stock: Stock::default(), net, solid, bone: if house == 1 { S::BLACK_IRON } else { S::BONE }, out: Rows::default() };
    for t in which {
        let w = net.way(*t);
        if w.long() < 0.05 { continue; }
        match w.kind {
            Kind::Rail => y.rail(*t),
            // (a rail would go through the middle of whoever goes down it: one girder, over them on the way out and behind their back on the way down)
            Kind::Drop => y.mast(*t),
            Kind::Cups => y.guides(*t),
            Kind::Belt => y.belt(*t),
            Kind::Chute => if long_throat(w) { y.cage(*t) } else { y.slide(*t) },
            Kind::Lift => y.hoist(*t),
            Kind::Wire => y.wire(*t),
            Kind::Line => y.rope(*t),
            Kind::Pipe => y.slide(*t),
            Kind::Plate => y.slot(*t),
        }
        let n = (w.long() / 3.0).ceil().max(1.0) as i32;
        y.out.marks.extend((0..=n).map(|i| w.at(w.long() * i as f32 / n as f32).0));
    }
    for t in which { y.points(*t); }
    let Yard { k, mut out, .. } = y;
    let mut rig = Rig::of(k);
    let mut runs = vec![false; rig.bones.len()];
    for r in &out.runs { for i in r.from..r.from + r.n { runs[i as usize] = true; } }
    for v in &mut rig.verts { if runs[v.bone as usize] { v.mark = RUNS; } }
    out.rig = rig;
    out
}
/// On which of the hoists people in frames go, or frames with nobody in them. (`drop.`: down the walls of a great house, a storey at a stroke, `fall.rs`.)
pub fn has_frames(id: &str) -> bool {
    matches!(id, "in.furnace" | "out.furnace" | "forge.hang") || id.starts_with("drop.")
}
/// So far behind whoever goes up or down there is what they are held by: nothing where they go along.
pub const BEHIND: f32 = 0.46;
pub fn behind(w: &Lay, s: f32) -> Vec3 {
    let (_, d) = w.at(s);
    let (sn, c) = w.looks(s).sin_cos();
    let k = ((d.y.abs() - 0.15) / 0.7).clamp(0.0, 1.0);
    Vec3::new(sn, 0.0, c) * (BEHIND * k * k * (3.0 - 2.0 * k))
}
/// Is it a cage, and not an open slide? What goes down through more than one floor goes behind bars.
pub fn long_throat(w: &Lay) -> bool {
    w.kind == Kind::Chute && w.long() > 12.5
}

impl Yard<'_> {
    /// The parts that carry what runs on a way: one to a piece.
    fn runs(&mut self, t: Tr, w: &Lay, v: &[(f32, f32)], one: &Cast) {
        let from = self.k.bones.len() as Id;
        for (a, b) in v {
            let (at, l) = piece(w, *a, *b);
            let whole = ((b - a) / LINK).round().max(1.0) * LINK;
            self.k.bones.push(Bone { name: "runs".into(), on: BASE, rest: at * Affine3A::from_scale(Vec3::new(1.0, 1.0, l / whole)), free: false });
            let id = self.k.bones.len() as Id - 1;
            let n = ((b - a) / LINK).round().max(1.0) as i32;
            self.k.on(id, |k| for i in 0..n { k.put(one, Affine3A::from_translation(Vec3::NEG_Z * (i as f32 * LINK))); });
        }
        self.out.runs.push(Run { tr: t, from, n: v.len() as Id });
    }
    /// Put something along a way that was made so long, from nought to -z: as often as it goes in, and drawn out a little so that it comes out even.
    fn along(&mut self, w: &Lay, long: &[(&Cast, f32)], lap: f32) {
        for (a, b) in pieces(w, 4.0) {
            let (at, l) = piece(w, a, b);
            // (what is short is made of the short one)
            let (c, own) = long.iter().find(|c| l > c.1 * 0.8).unwrap_or(&long[long.len() - 1]);
            let n = (l / own).round().max(1.0) as i32;
            for i in 0..n {
                let e = l / n as f32;
                self.k.put(c, at * Affine3A::from_translation(Vec3::NEG_Z * (e * i as f32)) * Affine3A::from_scale(Vec3::new(1.0, 1.0, e / own + lap / own)));
            }
        }
    }

    // ------------------------------------------------------------- the rail

    fn rail(&mut self, t: Tr) {
        let net = self.net;
        let w = net.way(t);
        let girder = |l: f32, bright: bool| move |k: &mut Bench| {
            let z = -l * 0.5;
            k.cube([0.0, 0.09, z], [0.17, 0.035, l], S::IRON);
            k.cube([0.0, 0.0, z], [0.035, 0.15, l], S::PLATE_DARK);
            k.cube([0.0, -0.075, z], [0.17, 0.035, l], if bright { S::STEEL } else { S::IRON });
        };
        let (long, short) = (self.stock.get(&mut self.k, "girder", girder(0.8, true)), self.stock.get(&mut self.k, "girder short", girder(0.25, false)));
        self.along(w, &[(&long, 0.8), (&short, 0.25)], 0.012);
        // ---- a chain on top of it, with a tooth to every link: those take the trolleys along by their cheeks
        let link = self.stock.get(&mut self.k, "link", |k| {
            k.cube([0.064, 0.131, -0.075], [0.016, 0.042, 0.17], S::STEEL);
            k.cube([0.084, 0.131, -0.200], [0.016, 0.042, 0.17], S::IRON);
            k.cube([0.102, 0.088, -0.075], [0.018, 0.115, 0.040], S::STEEL);
        });
        self.runs(t, w, &pieces(w, 4.0), &link);
        // ---- what it hangs on
        let n = (w.long() / 2.6).round().max(1.0) as i32;
        for i in 0..n { let s = (i as f32 + 0.5) * w.long() / n as f32; self.hangs(t, s); }
    }
    /// A rail is held here, by whatever there is to hold it.
    fn hangs(&mut self, t: Tr, s: f32) {
        let net = self.net;
        let w = net.way(t);
        let (p, d) = w.at(s);
        let (sn, c) = w.looks(s).sin_cos();
        let (right, ahead) = (Vec3::new(c, 0.0, -sn), Vec3::new(-sn, 0.0, -c));
        let at = Affine3A::from_mat3_translation(Mat3::from_cols(right, Vec3::Y, -ahead), p);
        let _ = d;
        let bone = self.bone;
        // (a finger that has the girder by its other edge, for the chain runs along this one)
        let finger = self.stock.get(&mut self.k, "finger", |k| {
            k.cube([-0.075, 0.118, 0.0], [0.10, 0.035, 0.15], S::IRON);
            k.cube([-0.105, 0.060, 0.0], [0.03, 0.10, 0.11], S::IRON);
            k.gut(&[(Vec3::new(-0.06, 0.12, 0.0), 0.040), (Vec3::new(-0.165, 0.24, 0.0), 0.030), (Vec3::new(-0.150, 0.40, 0.0), 0.030), (Vec3::new(-0.05, 0.53, 0.0), 0.034), (Vec3::new(0.0, 0.62, 0.0), 0.040)], 6, bone);
            k.gut(&[(Vec3::new(-0.150, 0.36, 0.0), 0.018), (Vec3::new(-0.235, 0.42, 0.0), 0.014), (Vec3::new(-0.27, 0.52, 0.0), 0.004)], 5, bone);
            k.bolt([-0.075, 0.135, 0.05], [0.0, 1.0, 0.0], 0.018, S::STEEL);
            k.bolt([-0.075, 0.135, -0.05], [0.0, 1.0, 0.0], 0.018, S::STEEL);
        });
        let rod = self.stock.get(&mut self.k, "rod", |k| { k.tube([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.024, 6, S::STEEL); });
        let foot = self.stock.get(&mut self.k, "foot", |k| { k.cube([0.0, -0.015, 0.0], [0.24, 0.03, 0.24], S::IRON); for (x, z) in [(-0.085, -0.085), (0.085, -0.085), (-0.085, 0.085), (0.085, 0.085)] { k.bolt([x, -0.03, z], [0.0, -1.0, 0.0], 0.018, S::STEEL); } });
        // ---- a ceiling near by; or another rail over it; or the house, somewhere up there; or a wall
        let up = reach(self.solid, p + Vec3::Y * 0.45, Vec3::Y, 11.0).map(|u| u + 0.45);
        let over = (0..self.net.ways.len()).filter(|i| self.net.ways[*i].kind == Kind::Rail).filter_map(|i| {
            let (s2, far) = self.net.ways[i].track.near(p + Vec3::Y * 3.5);
            let q = self.net.ways[i].at(s2).0;
            let _ = far;
            ((q.x - p.x).hypot(q.z - p.z) < 0.45 && (1.8..5.2).contains(&(q.y - p.y))).then_some(q)
        }).min_by(|a, b| a.y.total_cmp(&b.y));
        let hold = |y: &mut Self, u: f32| {
            y.k.put(&finger, at);
            y.k.put(&rod, at * Affine3A::from_translation(Vec3::Y * 0.60) * Affine3A::from_scale(Vec3::new(1.0, (u - 0.60).max(0.05), 1.0)));
            y.k.put(&foot, at * Affine3A::from_translation(Vec3::Y * u));
        };
        match (up, over) {
            (Some(u), _) if u < 1.6 => hold(self, u),
            (_, Some(q)) => {
                // a rib, out round whoever goes by between the two of them: on the side where the house is
                let side = if [1.0f32, -1.0].map(|x| reach(self.solid, p + Vec3::Y * 0.3, right * x, 3.0).unwrap_or(9.0)).windows(2).any(|v| v[0] <= v[1]) { 1.0f32 } else { -1.0 };
                let rib = self.stock.get(&mut self.k, "rib", |k| {
                    // (made for three and a half metres)
                    k.gut(&[(Vec3::new(-0.04, 0.12, 0.0), 0.050), (Vec3::new(0.34, 0.24, 0.0), 0.046), (Vec3::new(0.74, 0.62, 0.0), 0.056), (Vec3::new(0.90, 1.30, 0.0), 0.062), (Vec3::new(0.93, 2.05, 0.0), 0.060), (Vec3::new(0.84, 2.85, 0.0), 0.054), (Vec3::new(0.56, 3.46, 0.0), 0.046), (Vec3::new(0.18, 3.68, 0.0), 0.042), (Vec3::new(-0.05, 3.64, 0.0), 0.040)], 7, bone);
                    k.cube([-0.06, 0.125, 0.0], [0.14, 0.04, 0.15], S::IRON);
                    k.cube([-0.06, 3.625, 0.0], [0.14, 0.04, 0.15], S::IRON);
                    // a knuckle where it was cast in two
                    k.lathe([0.915, 1.62, 0.0], [0.04, 1.0, 0.0], &[[0.062, 0.0], [0.092, 0.03], [0.092, 0.11], [0.062, 0.14]], 8, S::IRON);
                });
                let high = (q.y - p.y) / 3.5;
                let lean = (q - p).with_y(0.0);
                let m = Mat3::from_cols(right * side, Vec3::Y * high + lean / 3.5, right.cross(Vec3::Y) * side);
                self.k.put(&rib, Affine3A::from_mat3_translation(m, p));
            }
            (Some(u), _) => {
                hold(self, u);
                // (so long a rod has a brother, so that it does not turn)
                let bar = self.stock.get(&mut self.k, "bar", |k| { k.cube([0.0, 0.66, 0.0], [0.62, 0.05, 0.06], S::IRON); });
                self.k.put(&bar, at);
                for x in [-0.28f32, 0.28] { self.k.put(&rod, at * Affine3A::from_translation(Vec3::new(x, 0.64, 0.0)) * Affine3A::from_scale(Vec3::new(0.7, u - 0.64, 0.7))); }
            }
            (None, None) => {
                // a bracket out of the wall
                let Some((side, far)) = [1.0f32, -1.0].into_iter().filter_map(|x| Some((x, reach(self.solid, p + Vec3::Y * 0.3, right * x, 3.2)?))).min_by(|a, b| a.1.total_cmp(&b.1)) else { return };
                self.k.put(&finger, at);
                let o = right * side;
                let (a, b) = (p + Vec3::Y * 0.60, p + Vec3::Y * 0.60 + o * far);
                self.k.beam(a.into(), b.into(), 0.06, 0.10, S::IRON);
                self.k.beam((p + Vec3::Y * 0.60 + o * (far * 0.25)).into(), (b + Vec3::Y * 0.8).into(), 0.035, 0.045, S::STEEL);
            }
        }
    }
    /// A switch, where a way leaves another one: the tongue, an arm that says which way it lies, a lamp; and a plate with where one is being taken.
    fn points(&mut self, t: Tr) {
        let net = self.net;
        let w = net.way(t);
        let (End::Node(n), Kind::Rail) = (w.from, w.kind) else { return };
        // (only where one is called off it; and not where the Line itself goes on)
        let called = |id: &str| if id.starts_with("in.") { 2 } else if id.starts_with("loop") { 1 } else { 0 };
        let Some(main) = (0..self.net.ways.len() as Tr).find(|b| { let q = self.net.way(*b); q.kind == Kind::Rail && q.from == End::Node(n) && called(&q.id) < called(&w.id) }) else { return };
        let m = self.net.way(main);
        // ---- where the two part: a hand's breadth between them
        let mut s = 0.1;
        while s < 2.4 && w.at(s).0.distance(m.at(m.track.near(w.at(s).0).0).0) < 0.05 { s += 0.05; }
        let root = (s - 0.30).max(0.05);
        let (at, _) = piece(m, m.track.near(w.at(root).0).0, m.track.near(w.at(root).0).0 + 0.4);
        let to = w.at(root + 0.9).0 - w.at(root).0;
        let ahead = at.transform_vector3(Vec3::NEG_Z);
        let deg = { let (a, b) = (Vec3::new(ahead.x, 0.0, ahead.z).normalize_or(Vec3::NEG_Z), Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::NEG_Z)); a.cross(b).y.atan2(a.dot(b)).to_degrees() }.clamp(-40.0, 40.0);
        let side = if deg > 0.0 { -1.0f32 } else { 1.0 };
        let k = &mut self.k;
        k.bones.push(Bone { name: format!("tongue.{}", w.id), on: BASE, rest: at, free: false });
        let tongue = k.bones.len() as Id - 1;
        k.on(tongue, |k| {
            k.cube([0.0, -0.076, -0.45], [0.185, 0.045, 0.92], S::STEEL);
            k.cube([0.0, 0.0, -0.45], [0.055, 0.12, 0.90], S::WARNING);
            k.tube([0.0, -0.11, 0.0], [0.0, 0.17, 0.0], 0.055, 8, S::IRON);
        });
        // ---- the arm beside it: up, and they go on; down, and somebody is taken off
        let post = at * Affine3A::from_translation(Vec3::new(side * 0.42, 0.0, 0.12));
        let post = Affine3A::from_mat3_translation(Mat3::from_quat(Quat::from_rotation_y(m.looks(root))), post.translation.into());
        k.within(post, |k| {
            k.beam([-side * 0.36, 0.16, 0.0], [0.02 * side, 0.16, 0.0], 0.05, 0.05, S::IRON);
            k.cube([0.0, 0.10, 0.0], [0.10, 0.30, 0.10], S::IRON);
            k.lathe([0.0, 0.25, 0.0], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.075, 0.03], [0.05, 0.06], [0.02, 0.10]], 8, S::BRASS);
        });
        k.bones.push(Bone { name: format!("arm.{}", w.id), on: BASE, rest: post * Affine3A::from_translation(Vec3::new(0.0, 0.10, -0.07)), free: false });
        let arm = k.bones.len() as Id - 1;
        k.on(arm, |k| {
            k.tube([0.0, 0.0, 0.03], [0.0, 0.0, -0.05], 0.045, 8, S::IRON);
            k.cube([side * 0.20, 0.0, -0.03], [0.40, 0.055, 0.018], S::ENAMEL_RED);
            k.lathe([side * 0.36, 0.0, -0.045], [0.0, 0.0, 1.0], &[[0.075, 0.0], [0.075, 0.03]], 8, S::ENAMEL_RED);
            k.cube([-side * 0.13, 0.0, -0.03], [0.14, 0.10, 0.05], S::BLACK_IRON);
        });
        k.on(BASE, |k| k.within(post, |k| {
            k.cube([0.0, -0.10, 0.0], [0.08, 0.08, 0.08], S::BLACK_IRON);
            k.cube([0.0, -0.10, -0.045], [0.05, 0.05, 0.02], S::LAMP_RED);
        }));
        let lamp = { let q = post.transform_point3(Vec3::new(0.0, -0.10, -0.08)); k.lamp(q.into(), [1.0, 0.18, 0.08], 2.2); k.lamps.len() - 1 };
        // ---- where to
        if let Some(name) = w.id.strip_prefix("in.").map(plate).filter(|n| !n.is_empty()) {
            let wide = name.len() as f32 * 4.0 / 32.0 + 0.14;
            k.within(post, |k| {
                k.cube([side * (0.10 + wide * 0.5), -0.34, 0.0], [wide, 0.25, 0.022], S::ENAMEL).sign(F::Back, name, 1, 0x2A2420).sign(F::Front, name, 1, 0x2A2420);
                for x in [0.16, wide] { k.tube([side * x, -0.22, 0.0], [side * x, 0.14, 0.0], 0.007, 5, S::STEEL); }
                k.tube([0.0, 0.14, 0.0], [side * (wide + 0.05), 0.14, 0.0], 0.012, 5, S::IRON);
            });
        }
        self.out.points.push(Points { off: t, tongue, deg, arm, lamp, at: at.translation.into() });
    }

    // ------------------------------------------------------------- cups

    fn guides(&mut self, t: Tr) {
        let net = self.net;
        let w = net.way(t);
        let bar = |l: f32| move |k: &mut Bench| {
            for x in [-1.0f32, 1.0] {
                k.cube([x * (REINS + 0.028), 0.0, -l * 0.5], [0.022, 0.085, l], S::IRON);
                k.cube([x * REINS, -0.036, -l * 0.5], [0.055, 0.014, l], S::STEEL);
            }
        };
        let (long, short) = (self.stock.get(&mut self.k, "bars", bar(0.8)), self.stock.get(&mut self.k, "bars short", bar(0.25)));
        self.along(w, &[(&long, 0.8), (&short, 0.25)], 0.008);
        let link = self.stock.get(&mut self.k, "reins", |k| {
            for x in [-1.0f32, 1.0] {
                k.cube([x * (REINS - 0.004), 0.002, -0.070], [0.014, 0.036, 0.16], S::STEEL);
                k.cube([x * (REINS + 0.010), 0.002, -0.195], [0.012, 0.030, 0.15], S::BRASS);
            }
        });
        self.runs(t, w, &pieces(w, 3.0), &link);
        // ---- ribs that hold the two bars together, under whoever goes by; behind them, where it goes up
        let bone = self.bone;
        let n = (w.long() / 0.95).round().max(1.0) as i32;
        for i in 0..n {
            let s = (i as f32 + 0.5) * w.long() / n as f32;
            let (at, _) = piece(w, (s - 0.1).max(0.0), (s + 0.1).min(w.long()));
            let d = at.transform_vector3(Vec3::NEG_Z);
            let steep = d.y.abs() > 0.72;
            // (its own up is ahead of them where it goes down, and behind them where it goes up)
            let side = if steep { if d.y > 0.0 { 1.0 } else { -1.0f32 } } else { -1.0 };
            let one = self.stock.get(&mut self.k, if steep { "rib behind" } else { "rib under" }, |k| {
                let deep = if steep { 0.27 } else { 0.15 };
                k.gut(&[(Vec3::new(-REINS - 0.045, 0.02, 0.0), 0.018), (Vec3::new(-REINS - 0.03, deep * 0.55, 0.0), 0.024), (Vec3::new(-0.13, deep, 0.0), 0.030), (Vec3::new(0.13, deep, 0.0), 0.030), (Vec3::new(REINS + 0.03, deep * 0.55, 0.0), 0.024), (Vec3::new(REINS + 0.045, 0.02, 0.0), 0.018)], 6, bone);
                k.gut(&[(Vec3::new(0.0, deep - 0.01, 0.0), 0.034), (Vec3::new(0.0, deep + 0.045, 0.02), 0.019), (Vec3::new(0.0, deep + 0.085, 0.05), 0.006)], 5, bone);
            });
            self.k.put(&one, at * Affine3A::from_scale(Vec3::new(1.0, side, side)));
            // ---- and every third of them hangs, or stands off a wall
            if i % 3 != 1 { continue; }
            let p = Vec3::from(at.translation);
            let rod = self.stock.get(&mut self.k, "thin rod", |k| { k.tube([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.014, 5, S::STEEL); });
            if !steep {
                if let Some(u) = reach(self.solid, p + Vec3::Y * 1.0, Vec3::Y, 8.0).map(|u| u + 1.0) {
                    let right = at.transform_vector3(Vec3::X);
                    for x in [-1.0f32, 1.0] {
                        let q = p + right * (x * (REINS + 0.075));
                        self.k.put(&rod, Affine3A::from_translation(q - Vec3::Y * 0.05) * Affine3A::from_scale(Vec3::new(1.0, u + 0.05, 1.0)));
                        self.k.cube((q + right * (x * -0.02)).into(), [0.06, 0.06, 0.06], S::IRON);
                    }
                }
            } else {
                let (sn, c) = w.looks(s).sin_cos();
                let back = Vec3::new(sn, 0.0, c);
                let best = [back, Vec3::new(c, 0.0, -sn), Vec3::new(-c, 0.0, sn)].into_iter().filter_map(|o| Some((reach(self.solid, p + o * 0.3, o, 1.6)? + 0.3, o))).min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((far, o)) = best { self.k.beam((p + o * 0.30).into(), (p + o * far).into(), 0.05, 0.05, S::IRON); }
            }
        }
    }

    // ------------------------------------------------------------- belts

    fn belt(&mut self, t: Tr) {
        if self.net.way(t).id == crate::works::TRAY { return self.tray(t); }
        let net = self.net;
        let w = net.way(t);
        let h = WIDE * 0.5;
        let bone = self.bone;
        let cheek = |l: f32| move |k: &mut Bench| {
            let z = -l * 0.5;
            for x in [-1.0f32, 1.0] {
                k.cube([x * (h + 0.045), -0.055, z], [0.055, 0.21, l], S::PLATE_DARK).band(F::Sides, 0.0, 0.032, S::STEEL);
                k.cube([x * (h + 0.045), 0.055, z], [0.075, 0.016, l], S::STEEL);
            }
            k.cube([0.0, -0.150, z], [WIDE, 0.016, l], S::BLACK_IRON);
        };
        let (long, short) = (self.stock.get(&mut self.k, "cheeks", cheek(0.8)), self.stock.get(&mut self.k, "cheeks short", cheek(0.25)));
        self.along(w, &[(&long, 0.8), (&short, 0.25)], 0.010);
        // ---- slats that lie over one another like scales
        let slat = self.stock.get(&mut self.k, "slat", |k| {
            k.cube_r([0.0, -0.022, -0.125], [WIDE - 0.03, 0.013, 0.335], [-3.0, 0.0, 0.0], S::BELT);
            k.cube([0.0, -0.004, -0.045], [WIDE - 0.20, 0.022, 0.030], S::STEEL.into(crate::paint::DARK_RUST, 0.35, 5.0));
        });
        self.runs(t, w, &pieces(w, 3.0), &slat);
        // ---- a drum at either end
        for (n, s) in [("a", 0.10), ("b", w.long() - 0.10)] {
            let (at, _) = piece(w, (s - 0.05).max(0.0), (s + 0.05).min(w.long()));
            self.k.bones.push(Bone { name: format!("drum.{n}.{}", w.id), on: BASE, rest: at * Affine3A::from_translation(Vec3::new(0.0, -0.125, if n == "a" { 0.10 } else { -0.10 })), free: false });
            let id = self.k.bones.len() as Id - 1;
            let drum = self.stock.get(&mut self.k, "drum", |k| {
                k.roller([-h, 0.0, 0.0], [h, 0.0, 0.0], 0.088, S::IRON);
                for i in 0..6 { let a = i as f32 * 60.0; k.turned([0.0; 3], [a, 0.0, 0.0], |k| { k.cube([0.0, 0.098, 0.0], [WIDE - 0.06, 0.022, 0.06], S::RUBBER); }); }
            });
            self.k.on(id, |k| k.put(&drum, Affine3A::IDENTITY));
            self.out.drums.push(Drum { tr: t, bone: id, r: 0.11 });
        }
        // ---- a motor that hangs on the side of it like a tick
        {
            let s = (w.long() * 0.5).min(1.2);
            let (at, _) = piece(w, (s - 0.1).max(0.0), (s + 0.1).min(w.long()));
            self.k.within(at, |k| {
                k.cube([h + 0.20, -0.20, 0.0], [0.26, 0.24, 0.30], S::PLATE_RUST);
                k.lathe([h + 0.33, -0.20, 0.0], [1.0, 0.0, 0.0], &[[0.115, 0.0], [0.115, 0.22], [0.07, 0.27]], 8, S::IRON);
                k.hose_still(&[[h + 0.20, -0.32, 0.10], [h + 0.16, -0.46, 0.34], [h + 0.09, -0.24, 0.62]], 0.022, S::HOSE);
            });
        }
        // ---- a cradle of ribs under it, whose ends stand up beside whatever lies there, so that nothing rolls off
        let rib = self.stock.get(&mut self.k, "cradle", |k| {
            k.gut(&[(Vec3::new(-h - 0.03, 0.34, 0.0), 0.007), (Vec3::new(-h - 0.105, 0.16, 0.0), 0.020), (Vec3::new(-h - 0.095, -0.08, 0.0), 0.028), (Vec3::new(-h * 0.62, -0.25, 0.0), 0.034), (Vec3::new(0.0, -0.30, 0.0), 0.038), (Vec3::new(h * 0.62, -0.25, 0.0), 0.034), (Vec3::new(h + 0.095, -0.08, 0.0), 0.028), (Vec3::new(h + 0.105, 0.16, 0.0), 0.020), (Vec3::new(h + 0.03, 0.34, 0.0), 0.007)], 6, bone);
            k.cube([0.0, -0.245, 0.0], [0.10, 0.17, 0.07], S::IRON);
        });
        let n = (w.long() / 1.05).round().max(1.0) as i32;
        for i in 0..n {
            let s = (i as f32 + 0.5) * w.long() / n as f32;
            let (at, _) = piece(w, (s - 0.1).max(0.0), (s + 0.1).min(w.long()));
            self.k.put(&rib, at);
            if i % 2 == 0 { self.stands(Vec3::from(at.translation) - Vec3::Y * 0.30, at.transform_vector3(Vec3::X), h + 0.10); }
        }
    }
    /// Something heavy is held here: on legs, if there is a floor under it; on rods, if there is a ceiling; else it is somebody else's turn.
    fn stands(&mut self, p: Vec3, right: Vec3, wide: f32) {
        let bone = self.bone;
        let right = Vec3::new(right.x, 0.0, right.z).normalize_or(Vec3::X);
        if let Some(down) = reach(self.solid, p, Vec3::NEG_Y, 3.4) {
            let leg = self.stock.get(&mut self.k, "leg", |k| {
                // (a shin, a metre long)
                k.gut(&[(Vec3::new(0.0, 0.0, 0.0), 0.060), (Vec3::new(0.02, -0.16, 0.0), 0.036), (Vec3::new(0.02, -0.55, 0.0), 0.030), (Vec3::new(0.03, -0.88, 0.0), 0.036), (Vec3::new(0.05, -0.97, 0.0), 0.062)], 6, bone);
                k.cube([0.05, -0.985, 0.0], [0.22, 0.03, 0.18], S::IRON);
            });
            for x in [-1.0f32, 1.0] {
                let m = Mat3::from_cols(right * x, Vec3::Y * down, right.cross(Vec3::Y) * x);
                self.k.put(&leg, Affine3A::from_mat3_translation(m, p + right * (x * wide * 0.72)));
            }
            return;
        }
        let rod = self.stock.get(&mut self.k, "rod", |k| { k.tube([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.024, 6, S::STEEL); });
        for x in [-1.0f32, 1.0] {
            let q = p + right * (x * (wide + 0.05)) + Vec3::Y * 0.25;
            if let Some(u) = reach(self.solid, q + Vec3::Y * 0.4, Vec3::Y, 14.0) {
                self.k.put(&rod, Affine3A::from_translation(q) * Affine3A::from_scale(Vec3::new(0.8, u + 0.4, 0.8)));
                self.k.cube(q.into(), [0.09, 0.09, 0.09], S::IRON);
            }
        }
    }

    /// The belt for what people have had about them: half as wide as the others, of leather on a bed of steel, with a lip of brass on either side so that no coin rolls off. It is a trestle as they stand in sorting
    /// offices, and it stands on the feet of herons.
    fn tray(&mut self, t: Tr) {
        let net = self.net;
        let w = net.way(t);
        let h = NARROW * 0.5;
        let bone = self.bone;
        let lip = if bone == S::BONE { S::BRASS } else { S::STEEL };
        let bed = |l: f32| move |k: &mut Bench| {
            let z = -l * 0.5;
            k.cube([0.0, -0.055, z], [NARROW + 0.03, 0.030, l], S::PLATE_DARK).clad(F::Under, S::BLACK_IRON);
            for x in [-1.0f32, 1.0] {
                k.cube([x * (h + 0.018), -0.020, z], [0.022, 0.105, l], S::IRON);
                k.tube([x * (h + 0.018), 0.040, 0.0], [x * (h + 0.018), 0.040, -l], 0.013, 6, lip);
            }
        };
        let (long, short) = (self.stock.get(&mut self.k, "tray", bed(0.8)), self.stock.get(&mut self.k, "tray short", bed(0.25)));
        self.along(w, &[(&long, 0.8), (&short, 0.25)], 0.008);
        // ---- leather, sewn together every hand's breadth
        let hide = self.stock.get(&mut self.k, "tray hide", |k| {
            k.cube([0.0, -0.014, -0.125], [NARROW - 0.02, 0.012, 0.252], S::HIDE);
            k.cube([0.0, -0.006, -0.030], [NARROW - 0.05, 0.007, 0.018], S::BELT);
            for i in 0..5 { k.bolt([(i as f32 - 2.0) * 0.095, -0.005, -0.030], [0.0, 1.0, 0.0], 0.007, lip); }
        });
        self.runs(t, w, &pieces(w, 3.0), &hide);
        for (n, s) in [("a", 0.07), ("b", w.long() - 0.07)] {
            let (at, _) = piece(w, (s - 0.05).max(0.0), (s + 0.05).min(w.long()));
            self.k.bones.push(Bone { name: format!("drum.{n}.{}", w.id), on: BASE, rest: at * Affine3A::from_translation(Vec3::new(0.0, -0.075, if n == "a" { 0.07 } else { -0.07 })), free: false });
            let id = self.k.bones.len() as Id - 1;
            let drum = self.stock.get(&mut self.k, "tray drum", |k| { k.roller([-h, 0.0, 0.0], [h, 0.0, 0.0], 0.058, S::IRON); for x in [-1.0f32, 1.0] { k.lathe([x * (h + 0.025), 0.0, 0.0], [x, 0.0, 0.0], &[[0.052, 0.0], [0.060, 0.012], [0.024, 0.030]], 9, lip); } });
            self.k.on(id, |k| k.put(&drum, Affine3A::IDENTITY));
            self.out.drums.push(Drum { tr: t, bone: id, r: 0.064 });
        }
        // ---- what it stands on: a leg like a heron's, with the knee backward, by turns on either side; and a rib between
        let n = (w.long() / 0.95).round().max(1.0) as i32;
        for i in 0..n {
            let s = (i as f32 + 0.5) * w.long() / n as f32;
            let (at, _) = piece(w, (s - 0.1).max(0.0), (s + 0.1).min(w.long()));
            let rib = self.stock.get(&mut self.k, "tray rib", |k| { k.gut(&[(Vec3::new(-h - 0.020, -0.05, 0.0), 0.012), (Vec3::new(-h * 0.6, -0.13, 0.0), 0.020), (Vec3::new(0.0, -0.155, 0.0), 0.026), (Vec3::new(h * 0.6, -0.13, 0.0), 0.020), (Vec3::new(h + 0.020, -0.05, 0.0), 0.012)], 6, bone); });
            self.k.put(&rib, at);
            let p = Vec3::from(at.translation) - Vec3::Y * 0.15;
            let right = at.transform_vector3(Vec3::X);
            let right = Vec3::new(right.x, 0.0, right.z).normalize_or(Vec3::X);
            // (where it goes over somebody's head the legs are as long as that, and stand further apart: one walks between them)
            let down = reach(self.solid, p, Vec3::NEG_Y, 4.2);
            if down.is_some_and(|d| d > 1.8 && i % 3 != 0) { continue; }
            if let Some(down) = down {
                let leg = self.stock.get(&mut self.k, "tray leg", |k| {
                    // (a metre long)
                    k.gut(&[(Vec3::new(0.0, 0.0, 0.0), 0.030), (Vec3::new(0.02, -0.16, 0.03), 0.021), (Vec3::new(0.05, -0.46, 0.10), 0.026), (Vec3::new(0.03, -0.55, 0.09), 0.018), (Vec3::new(0.02, -0.90, -0.02), 0.013), (Vec3::new(0.02, -0.965, -0.03), 0.020)], 6, bone);
                    for a in [-0.06f32, 0.0, 0.06] { k.gut(&[(Vec3::new(0.02, -0.955, -0.03), 0.014), (Vec3::new(0.02 + a, -0.985, -0.12), 0.006)], 4, bone); }
                });
                let side = if i % 2 == 0 { 1.0f32 } else { -1.0 };
                for x in if i % 3 == 0 { vec![-1.0f32, 1.0] } else { vec![side] } { self.k.put(&leg, Affine3A::from_mat3_translation(Mat3::from_cols(right * x, Vec3::Y * down, right.cross(Vec3::Y) * x), p + right * (x * h * 0.62))); }
            } else if i % 2 == 0 {
                let rod = self.stock.get(&mut self.k, "thin rod", |k| { k.tube([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.014, 5, S::STEEL); });
                for x in [-1.0f32, 1.0] { let q = p + right * (x * (h + 0.03)) + Vec3::Y * 0.16; if let Some(u) = reach(self.solid, q + Vec3::Y * 0.5, Vec3::Y, 9.0) { self.k.put(&rod, Affine3A::from_translation(q) * Affine3A::from_scale(Vec3::new(1.0, u + 0.5, 1.0))); } }
            }
        }
    }

    // ------------------------------------------------------------- the slot with the plates

    /// Two strips of steel in the floor and a chain between them, as in the machines it goes through (`station::rattle_plate`). Where there is no floor under it they lie on a backbone, with its ribs hanging down into
    /// the dark; and where it goes down there are two bars, and whoever stands on a plate goes down between them.
    fn slot(&mut self, t: Tr) {
        let net = self.net;
        let w = net.way(t);
        let bone = self.bone;
        // (the way itself is where their soles are)
        const LOW: f32 = -crate::station::rattle_plate::HIGH;
        let flat = |l: f32| move |k: &mut Bench| {
            let z = -l * 0.5;
            for x in [-0.215f32, 0.215] {
                k.cube([x, LOW + 0.0175, z], [0.29, 0.035, l], S::PLATE_DARK).clad(F::Top, S::TREAD);
                k.cube([x * 0.36, LOW + 0.030, z], [0.030, 0.030, l], S::STEEL);
            }
            k.cube([0.0, LOW + 0.008, z], [0.13, 0.016, l], S::OIL);
        };
        let bars = |l: f32| move |k: &mut Bench| for x in [-1.0f32, 1.0] {
            k.cube([x * 0.530, 0.0, -l * 0.5], [0.050, 0.100, l], S::PLATE_DARK);
            k.cube([x * 0.500, 0.0, -l * 0.5], [0.016, 0.050, l], S::STEEL);
        };
        let (long, short) = (self.stock.get(&mut self.k, "slot", flat(0.8)), self.stock.get(&mut self.k, "slot short", flat(0.25)));
        let (tall, low) = (self.stock.get(&mut self.k, "slot bars", bars(0.8)), self.stock.get(&mut self.k, "slot bars short", bars(0.25)));
        let mut level = vec![];
        for (a, b) in pieces(w, 4.0) {
            let (at, l) = piece(w, a, b);
            let falls = at.transform_vector3(Vec3::NEG_Z).y.abs() > 0.35;
            let (c, own) = match (falls, l > 0.64) { (false, true) => (&long, 0.8), (false, false) => (&short, 0.25), (true, true) => (&tall, 0.8), _ => (&low, 0.25) };
            let n = (l / own).round().max(1.0) as i32;
            for i in 0..n { let e = l / n as f32; self.k.put(c, at * Affine3A::from_translation(Vec3::NEG_Z * (e * i as f32)) * Affine3A::from_scale(Vec3::new(1.0, 1.0, (e + 0.012) / own))); }
            if !falls { level.push((a, b)); }
        }
        let link = self.stock.get(&mut self.k, "slot chain", |k| for i in 0..2 {
            let z = -(i as f32 + 0.5) * LINK * 0.5;
            k.cube([0.0, LOW + 0.018, z], [0.050, 0.012, 0.085], S::STEEL);
            k.cube([0.0, LOW + 0.018, z - LINK * 0.25], [0.022, 0.022, 0.085], S::STEEL);
        });
        self.runs(t, w, &level, &link);
        // ---- over nothing: a vertebra every span, with a spike under it and an arm to either side that carries the strips; every fourth has a pair of ribs
        let spine = self.stock.get(&mut self.k, "slot spine", |k| {
            let y = LOW - 0.150;
            k.lathe([0.0, y, 0.105], [0.0, 0.0, -1.0], &[[0.080, 0.0], [0.108, 0.018], [0.090, 0.065], [0.088, 0.140], [0.108, 0.190], [0.082, 0.208]], 10, bone);
            k.lathe([0.0, y, -0.103], [0.0, 0.0, -1.0], &[[0.094, 0.0], [0.100, 0.030], [0.094, 0.060]], 10, S::RUBBER);
            for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(x * 0.06, y + 0.02, 0.0), 0.050), (Vec3::new(x * 0.20, y + 0.045, 0.02), 0.030), (Vec3::new(x * 0.33, LOW - 0.045, 0.01), 0.026), (Vec3::new(x * 0.375, LOW - 0.012, 0.0), 0.034)], 6, bone); }
            k.gut(&[(Vec3::new(0.0, y - 0.06, 0.01), 0.046), (Vec3::new(0.0, y - 0.20, 0.06), 0.028), (Vec3::new(0.0, y - 0.31, 0.13), 0.010)], 6, bone);
        });
        let cage = self.stock.get(&mut self.k, "slot ribs", |k| for x in [-1.0f32, 1.0] {
            let y = LOW - 0.150;
            k.gut(&[(Vec3::new(x * 0.07, y, 0.0), 0.040), (Vec3::new(x * 0.32, y - 0.03, 0.03), 0.034), (Vec3::new(x * 0.53, y - 0.24, 0.07), 0.034), (Vec3::new(x * 0.56, y - 0.56, 0.10), 0.030), (Vec3::new(x * 0.40, y - 0.86, 0.11), 0.024), (Vec3::new(x * 0.18, y - 1.00, 0.09), 0.010)], 7, bone);
        });
        let cord = self.stock.get(&mut self.k, "slot cords", |k| for (x, y, r) in [(-0.175f32, -0.235f32, 0.017f32), (0.175, -0.235, 0.017), (-0.115, -0.300, 0.011), (0.115, -0.300, 0.011)] { k.tube([x, LOW + y, 0.0], [x, LOW + y, -SPAN], r, 5, S::HOSE); });
        const SPAN: f32 = 0.34;
        let n = (w.long() / SPAN).floor() as i32;
        let mut hung = 0;
        for i in 0..n {
            let s = (i as f32 + 0.5) * SPAN;
            let (at, _) = piece(w, s - SPAN * 0.5, (s + SPAN * 0.5).min(w.long()));
            let p = Vec3::from(at.translation);
            if at.transform_vector3(Vec3::NEG_Z).y.abs() > 0.1 || reach(self.solid, p + Vec3::Y * (LOW + 0.10), Vec3::NEG_Y, 0.55).is_some() { continue; }
            self.k.put(&spine, at * Affine3A::from_translation(Vec3::NEG_Z * (SPAN * 0.5)));
            self.k.put(&cord, at);
            if hung % 4 == 1 { self.k.put(&cage, at * Affine3A::from_translation(Vec3::NEG_Z * (SPAN * 0.5))); }
            hung += 1;
        }
    }

    // ------------------------------------------------------------- slides and cages

    fn slide(&mut self, t: Tr) {
        let net = self.net;
        let w = net.way(t);
        let bone = self.bone;
        let trough = |l: f32| move |k: &mut Bench| {
            let z = -l * 0.5;
            k.cube([0.0, -0.02, z], [0.56, 0.035, l], S::STEEL.lit(0.85)).clad(F::Under, S::PLATE_DARK);
            for x in [-1.0f32, 1.0] { k.cube_r([x * 0.345, 0.17, z], [0.035, 0.42, l], [0.0, 0.0, x * -17.0], S::PLATE_RUST).clad(if x > 0.0 { F::L } else { F::R }, S::STEEL.lit(0.7)); }
        };
        let (long, short) = (self.stock.get(&mut self.k, "trough", trough(0.8)), self.stock.get(&mut self.k, "trough short", trough(0.25)));
        self.along(w, &[(&long, 0.8), (&short, 0.25)], 0.015);
        let rib = self.stock.get(&mut self.k, "chute rib", |k| {
            k.gut(&[(Vec3::new(-0.47, 0.46, 0.0), 0.010), (Vec3::new(-0.445, 0.16, 0.0), 0.030), (Vec3::new(-0.31, -0.08, 0.0), 0.040), (Vec3::new(0.0, -0.12, 0.0), 0.046), (Vec3::new(0.31, -0.08, 0.0), 0.040), (Vec3::new(0.445, 0.16, 0.0), 0.030), (Vec3::new(0.47, 0.46, 0.0), 0.010)], 6, bone);
        });
        let n = (w.long() / 0.9).round().max(1.0) as i32;
        for i in 0..n {
            let s = (i as f32 + 0.5) * w.long() / n as f32;
            let (at, _) = piece(w, (s - 0.1).max(0.0), (s + 0.1).min(w.long()));
            self.k.put(&rib, at);
            if i % 3 == 1 { self.stands(Vec3::from(at.translation) - Vec3::Y * 0.16, at.transform_vector3(Vec3::X), 0.42); }
        }
    }
    /// Down through more than one floor: a trough of plate, and over it a cage of ribs, bone and iron by turns, so close that nobody comes out between them and so far apart that one sees who
    /// goes down there. Each of them stands on a hinge, and gives a finger's breadth when somebody goes by under it.
    fn cage(&mut self, t: Tr) {
        let net = self.net;
        let w = net.way(t);
        let bone = self.bone;
        let trough = |l: f32| move |k: &mut Bench| {
            let z = -l * 0.5;
            k.cube([0.0, -0.02 - SINKS, z], [0.56, 0.035, l], S::STEEL.lit(0.85)).clad(F::Under, S::PLATE_DARK);
            for x in [-1.0f32, 1.0] { k.cube_r([x * 0.345, 0.10 - SINKS, z], [0.035, 0.28, l], [0.0, 0.0, x * -17.0], S::PLATE_RUST).clad(if x > 0.0 { F::L } else { F::R }, S::STEEL.lit(0.7)); }
            // (two rods to a side, that the ribs are fastened to)
            for x in [-1.0f32, 1.0] { for (u, v) in [(0.475, 0.14), (0.315, 0.415)] { k.cube([x * u, v, z], [0.022, 0.022, l], S::IRON); } }
        };
        let (long, short) = (self.stock.get(&mut self.k, "cage", trough(0.8)), self.stock.get(&mut self.k, "cage short", trough(0.25)));
        self.along(w, &[(&long, 0.8), (&short, 0.25)], 0.015);
        // ---- a rib of bone, with the piece of a spine that it grows out of; a hoop of iron, bolted at the foot
        let half = |x: f32, v: [[f32; 3]; 4]| v.map(|q| (Vec3::new(q[0] * x, q[1], 0.0), q[2]));
        let rib = self.stock.get(&mut self.k, "cage rib", |k| {
            for x in [-1.0f32, 1.0] { k.gut(&half(x, [[0.40, -0.02, 0.020], [0.485, 0.16, 0.032], [0.36, 0.40, 0.034], [0.05, 0.505, 0.030]]), 6, bone); }
            k.cube([0.0, 0.515, 0.0], [0.13, 0.085, 0.17], bone);
            k.cube_r([0.0, 0.60, 0.05], [0.030, 0.13, 0.055], [-32.0, 0.0, 0.0], bone);
        });
        let hoop = self.stock.get(&mut self.k, "cage hoop", |k| {
            for x in [-1.0f32, 1.0] {
                let v = half(x, [[0.405, -0.02, 0.0], [0.485, 0.16, 0.0], [0.33, 0.43, 0.0], [0.0, 0.52, 0.0]]);
                for q in v.windows(2) { k.beam(q[0].0.into(), q[1].0.into(), 0.055, 0.020, S::IRON); }
                k.bolt([x * 0.43, 0.02, 0.0], [x, 0.0, 0.0], 0.020, S::STEEL);
                k.bolt([x * 0.485, 0.14, 0.0], [x, 0.0, 0.0], 0.016, S::STEEL);
            }
        });
        let n = (w.long() / RING).round().max(1.0) as Id;
        let from = self.k.bones.len() as Id;
        for i in 0..n {
            let (a, b) = (i as f32 / n as f32 * w.long(), (i + 1) as f32 / n as f32 * w.long());
            let (at, _) = piece(w, a, b);
            self.k.bones.push(Bone { name: "ring".into(), on: BASE, rest: at, free: false });
            let id = self.k.bones.len() as Id - 1;
            self.k.on(id, |k| k.put(if i % 3 == 1 { &hoop } else { &rib }, Affine3A::IDENTITY));
        }
        self.out.rings.push(Rings { tr: t, from, n });
        // ---- what it stands on, or hangs from
        let m = (w.long() / 2.2).round().max(1.0) as i32;
        for i in 0..m {
            let s = (i as f32 + 0.5) * w.long() / m as f32;
            let (at, _) = piece(w, (s - 0.1).max(0.0), (s + 0.1).min(w.long()));
            self.stands(Vec3::from(at.translation) - at.transform_vector3(Vec3::Y) * (SINKS + 0.04), at.transform_vector3(Vec3::X), 0.44);
        }
    }

    // ------------------------------------------------------------- hoists, the wire, the rope

    /// Two bars and two chains, and what hangs between them goes up or down.
    fn hoist(&mut self, t: Tr) {
        let net = self.net;
        let w = net.way(t);
        if has_frames(&w.id) { return self.mast(t); }
        let bar = |l: f32| move |k: &mut Bench| {
            for x in [-1.0f32, 1.0] {
                k.cube([x * 0.408, 0.0, -l * 0.5], [0.045, 0.09, l], S::PLATE_DARK);
                k.cube([x * 0.379, 0.0, -l * 0.5], [0.016, 0.045, l], S::STEEL);
            }
        };
        let (long, short) = (self.stock.get(&mut self.k, "posts", bar(1.6)), self.stock.get(&mut self.k, "posts short", bar(0.25)));
        self.along(w, &[(&long, 1.6), (&short, 0.25)], 0.010);
        let link = self.stock.get(&mut self.k, "hoist chain", |k| {
            for x in [-1.0f32, 1.0] {
                k.cube([x * 0.356, 0.0, -0.070], [0.016, 0.050, 0.17], S::STEEL);
                k.cube([x * 0.342, 0.0, -0.195], [0.014, 0.040, 0.16], S::IRON);
            }
        });
        self.runs(t, w, &pieces(w, 4.0), &link);
        let bone = self.bone;
        let tie = self.stock.get(&mut self.k, "tie", |k| {
            k.gut(&[(Vec3::new(-0.43, 0.03, 0.0), 0.026), (Vec3::new(-0.35, 0.30, 0.0), 0.032), (Vec3::new(0.0, 0.41, 0.0), 0.040), (Vec3::new(0.35, 0.30, 0.0), 0.032), (Vec3::new(0.43, 0.03, 0.0), 0.026)], 6, bone);
        });
        let n = (w.long() / 2.4).round().max(1.0) as i32;
        for i in 0..n {
            let s = (i as f32 + 0.5) * w.long() / n as f32;
            let (at, _) = piece(w, (s - 0.1).max(0.0), (s + 0.1).min(w.long()));
            let d = at.transform_vector3(Vec3::NEG_Z);
            // (behind whatever goes up or down, and over whatever goes along)
            let side = if d.y < -0.72 { -1.0f32 } else { 1.0 };
            self.k.put(&tie, at * Affine3A::from_scale(Vec3::new(1.0, side, side)));
            if i % 2 == 0 { self.bracket(Vec3::from(at.translation) + at.transform_vector3(Vec3::Y) * (side * 0.38), w.looks(s), d.y.abs() < 0.72); }
        }
        for (n, s) in [("a", 0.08), ("b", w.long() - 0.08)] {
            let (at, _) = piece(w, (s - 0.05).max(0.0), (s + 0.05).min(w.long()));
            self.k.bones.push(Bone { name: format!("sheave.{n}.{}", w.id), on: BASE, rest: at, free: false });
            let id = self.k.bones.len() as Id - 1;
            let sheave = self.stock.get(&mut self.k, "sheave", |k| {
                for x in [-1.0f32, 1.0] { k.gear([x * 0.35, 0.0, 0.0], [1.0, 0.0, 0.0], 0.13, 9, 0.030, 0.035, S::IRON); }
                k.tube([-0.43, 0.0, 0.0], [0.43, 0.0, 0.0], 0.030, 7, S::STEEL);
            });
            self.k.on(id, |k| k.put(&sheave, Affine3A::IDENTITY));
            self.out.drums.push(Drum { tr: t, bone: id, r: 0.14 });
        }
    }
    /// Where whoever hangs in a frame goes up or down in it: one girder, which is over them as long as they go along, and behind their back where they go up or down.
    fn mast(&mut self, t: Tr) {
        let net = self.net;
        let w = net.way(t);
        let n = (w.long() / 0.12).ceil().max(1.0) as i32;
        let all: Vec<Vec3> = (0..=n).map(|i| { let s = w.long() * i as f32 / n as f32; w.at(s).0 + behind(w, s) }).collect();
        let m = Lay::new(&w.id, Kind::Rail, [w.from, w.to], w.floor, w.pitch, crate::track::Track::new(&all, 0.0, false));
        let girder = |l: f32| move |k: &mut Bench| {
            let z = -l * 0.5;
            k.cube([0.0, 0.09, z], [0.17, 0.035, l], S::IRON);
            k.cube([0.0, 0.0, z], [0.035, 0.15, l], S::PLATE_DARK);
            k.cube([0.0, -0.075, z], [0.17, 0.035, l], S::STEEL);
        };
        let (long, short) = (self.stock.get(&mut self.k, "mast", girder(0.8)), self.stock.get(&mut self.k, "mast short", girder(0.25)));
        self.along(&m, &[(&long, 0.8), (&short, 0.25)], 0.012);
        let link = self.stock.get(&mut self.k, "mast link", |k| {
            k.cube([0.064, 0.0, -0.075], [0.022, 0.042, 0.17], S::STEEL);
            k.cube([0.084, 0.0, -0.200], [0.016, 0.042, 0.17], S::IRON);
            k.cube([-0.064, 0.0, -0.075], [0.022, 0.042, 0.17], S::STEEL);
        });
        self.runs(t, &m, &pieces(&m, 4.0), &link);
        let k = (m.long() / 2.0).round().max(1.0) as i32;
        for i in 0..k { let s = (i as f32 + 0.5) * m.long() / k as f32; let (p, d) = m.at(s); self.bracket(p, w.looks((s * w.long() / m.long()).min(w.long())), d.y.abs() < 0.72); }
    }
    /// Held here by the nearest wall, or by the ceiling: something like a knuckle, and a strut.
    fn bracket(&mut self, p: Vec3, yaw: f32, up_first: bool) {
        let (sn, c) = yaw.sin_cos();
        let (back, right) = (Vec3::new(sn, 0.0, c), Vec3::new(c, 0.0, -sn));
        let sides = [back, right, -right, -back];
        let most = |o: Vec3| if o == -back { 0.0 } else { 3.6 };
        let near = sides.into_iter().filter_map(|o| Some((reach(self.solid, p + o * 0.15, o, most(o))? + 0.15, o))).min_by(|a, b| a.0.total_cmp(&b.0));
        let up = reach(self.solid, p + Vec3::Y * 0.2, Vec3::Y, 6.0).map(|u| (u + 0.2, Vec3::Y));
        let best = if up_first { up.or(near) } else { near.or(up) };
        let Some((far, o)) = best else { return };
        let bone = self.bone;
        let q = p + o * far;
        let side = if o == Vec3::Y { right } else { Vec3::Y };
        self.k.gut(&[(p, 0.034), (p.lerp(q, 0.35) + side * 0.05, 0.030), (p.lerp(q, 0.7) - side * 0.03, 0.032), (q, 0.055)], 6, bone);
        self.k.cube((q - o * 0.02).into(), (Vec3::splat(0.20) - o.abs() * 0.16).into(), S::IRON);
        if far > 0.9 { self.k.tube((p + side * 0.02).into(), (q + side * (far * 0.45).min(0.8)).into(), 0.013, 5, S::STEEL); }
    }
    fn wire(&mut self, t: Tr) {
        let net = self.net;
        let w = net.way(t);
        let two = |l: f32| move |k: &mut Bench| { for x in [-0.10f32, 0.10] { k.tube([x, 0.0, 0.0], [x, 0.0, -l], 0.009, 4, S::STEEL); } };
        let (long, short) = (self.stock.get(&mut self.k, "wires", two(1.6)), self.stock.get(&mut self.k, "wires short", two(0.25)));
        self.along(w, &[(&long, 1.6), (&short, 0.25)], 0.0);
        // ---- where it bends it goes over wheels
        let mut s = 0.4;
        while s < w.long() - 0.4 {
            if w.at(s - 0.4).1.dot(w.at(s + 0.4).1) < 0.90 { self.wheel(t, s, 0.10, 0.09); s += 1.6; } else { s += 0.2; }
        }
        self.wheel(t, 0.05, 0.10, 0.12);
        self.wheel(t, w.long() - 0.05, 0.10, 0.12);
    }
    fn wheel(&mut self, t: Tr, s: f32, half: f32, r: f32) {
        let net = self.net;
        let w = net.way(t);
        let (at, _) = piece(w, (s - 0.05).max(0.0), (s + 0.05).min(w.long()));
        self.k.bones.push(Bone { name: format!("wheel.{}", w.id), on: BASE, rest: at * Affine3A::from_translation(Vec3::Y * -r), free: false });
        let id = self.k.bones.len() as Id - 1;
        self.k.on(id, |k| {
            for x in [-1.0f32, 1.0] { k.lathe([x * half - 0.02, 0.0, 0.0], [1.0, 0.0, 0.0], &[[r + 0.025, 0.0], [r, 0.014], [r, 0.026], [r + 0.025, 0.040]], 10, S::BRASS); }
            k.tube([-half - 0.05, 0.0, 0.0], [half + 0.05, 0.0, 0.0], 0.016, 6, S::STEEL);
            k.cube([half, r * 0.5, 0.0], [0.045, r, 0.03], S::IRON);
        });
        self.out.drums.push(Drum { tr: t, bone: id, r });
        let up = at.transform_vector3(Vec3::X);
        self.k.beam((Vec3::from(at.translation) - Vec3::Y * r + up * (half + 0.05)).into(), (Vec3::from(at.translation) + up * (half + 0.05) + Vec3::Y * 0.30).into(), 0.035, 0.05, S::IRON);
    }
    fn rope(&mut self, t: Tr) {
        let net = self.net;
        let w = net.way(t);
        let one = |l: f32| move |k: &mut Bench| { k.tube([0.0, 0.0, 0.0], [0.0, 0.0, -l], 0.013, 5, S::HIDE); };
        let (long, short) = (self.stock.get(&mut self.k, "rope", one(1.6)), self.stock.get(&mut self.k, "rope short", one(0.25)));
        self.along(w, &[(&long, 1.6), (&short, 0.25)], 0.0);
        let mut s = 0.4;
        while s < w.long() - 0.4 {
            if w.at(s - 0.4).1.dot(w.at(s + 0.4).1) < 0.90 { self.wheel(t, s, 0.0, 0.11); s += 1.8; } else { s += 0.2; }
        }
        self.wheel(t, 0.05, 0.0, 0.14);
        self.wheel(t, w.long() - 0.05, 0.0, 0.14);
    }
}

// ---------------------------------------------------------------- what goes on them

/// Something that carries whatever is on a way: made once, for either house.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Carrier {
    /// a head rides in it (`station::cup`), hung between two chains
    Cup,
    /// a shelf of a hoist: heads stand on it, limbs and cubes lie on it
    Tray,
    /// what was in somebody's pockets
    Basket,
    /// has a limb by the wrist, or by the ankle, on the washing line
    Peg,
    /// running metal
    Tub,
    /// a plate on which somebody stands who goes down through the floor
    Plate,
    /// a round one that runs in a slot, with a shoe of felt on it
    Disc,
    /// what whoever stands on such a one has over their shoulder, or in their hand (`station::porter`)
    Satchel,
    Jaw,
    Case,
}
impl Carrier {
    pub const ALL: [Carrier; 10] = [Carrier::Cup, Carrier::Tray, Carrier::Basket, Carrier::Peg, Carrier::Tub, Carrier::Plate, Carrier::Disc, Carrier::Satchel, Carrier::Jaw, Carrier::Case];
    pub const BAGS: [Carrier; 3] = [Carrier::Satchel, Carrier::Jaw, Carrier::Case];
    pub fn word(self) -> &'static str {
        ["cup", "tray", "basket", "peg", "tub", "plate", "disc", "satchel", "jaw", "case"][self as usize]
    }
    /// What goes on a way: which of them, for the empty ones of it that go along between the others too; nothing, where there is a belt, a slide or a rail.
    pub fn on(w: &Lay) -> &'static [Carrier] {
        match w.kind {
            Kind::Cups => &[Carrier::Cup],
            Kind::Lift if has_frames(&w.id) => &[],
            Kind::Lift if w.id == "weigh.receive" => &[Carrier::Plate],
            Kind::Lift => &[Carrier::Tray, Carrier::Tub],
            Kind::Wire => &[Carrier::Basket],
            Kind::Line => &[Carrier::Peg],
            Kind::Plate if w.id == "weigh.porter" => &[Carrier::Disc, Carrier::Satchel, Carrier::Jaw, Carrier::Case],
            Kind::Plate => &[Carrier::Disc],
            _ => &[],
        }
    }
}
/// One of them, where it is carried at nought, looking to -z.
pub fn carrier(c: Carrier, s: &Spec) -> Rig {
    let mut b = Bench::new(mix(0xCA22 ^ (c as u64) << 8 ^ (s.house as u64) << 16 ^ s.variant as u64));
    let k = &mut b;
    let cast = if s.house == 1 { S::BLACK_IRON } else { S::BONE };
    match c {
        Carrier::Cup => {
            // (the bar it hangs by goes from chain to chain)
            k.tube([-REINS - 0.01, 0.03, 0.0], [REINS + 0.01, 0.03, 0.0], 0.017, 6, S::STEEL);
            for x in [-1.0f32, 1.0] { k.cube([x * (REINS - 0.03), 0.025, 0.0], [0.030, 0.075, 0.10], S::IRON); }
            crate::station::cup::cup(k, s, "");
        }
        Carrier::Tray => {
            // carried by two hooks at its shoulders, so that it hangs straight wherever the chains go
            let hang = k.bone("hang", [0.0, 0.0, 0.0]);
            k.on(hang, |k| {
                for x in [-1.0f32, 1.0] {
                    k.tube([x * 0.345, 0.0, 0.0], [x * 0.28, 0.0, 0.0], 0.022, 6, S::STEEL);
                    k.gut(&[(Vec3::new(x * 0.29, 0.02, 0.0), 0.028), (Vec3::new(x * 0.315, -0.20, 0.03), 0.020), (Vec3::new(x * 0.31, -0.50, 0.02), 0.022), (Vec3::new(x * 0.28, TRAY + 0.02, 0.0), 0.028)], 6, cast);
                }
                k.cube([0.0, TRAY - 0.018, 0.0], [0.60, 0.035, 0.62], S::TREAD);
                for x in [-1.0f32, 1.0] { k.cube([x * 0.30, TRAY + 0.015, 0.0], [0.022, 0.075, 0.62], S::IRON); }
                for z in [-1.0f32, 1.0] { k.cube([0.0, TRAY + 0.015, z * 0.31], [0.60, 0.075, 0.022], S::IRON); }
                k.socket("lies", [0.0, TRAY, 0.0], [0.0, 1.0, 0.0]);
            });
        }
        Carrier::Basket => {
            let hang = k.bone("hang", [0.0, 0.0, 0.0]);
            for x in [-0.10f32, 0.10] { k.cube([x, 0.0, 0.0], [0.035, 0.07, 0.20], S::IRON); }
            k.cube([0.0, 0.045, 0.0], [0.26, 0.03, 0.10], S::IRON);
            k.on(hang, |k| {
                k.tube([0.0, 0.04, 0.0], [0.0, -0.10, 0.0], 0.012, 5, S::STEEL);
                for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(0.0, -0.09, 0.0), 0.012), (Vec3::new(x * 0.16, -0.17, 0.0), 0.010), (Vec3::new(x * 0.20, -0.30, 0.0), 0.010)], 5, S::STEEL); }
                // wire all round, open above
                for x in [-1.0f32, 1.0] { k.sheet([x * 0.20, -0.30, -0.14], [0.0, 0.0, 0.28], [-x * 0.03, -0.20, 0.0], S::NETTING); }
                for z in [-1.0f32, 1.0] { k.sheet([-0.20, -0.30, z * 0.14], [0.40, 0.0, 0.0], [0.0, -0.20, -z * 0.02], S::NETTING); }
                k.sheet([-0.17, -0.50, -0.12], [0.34, 0.0, 0.0], [0.0, 0.0, 0.24], S::NETTING);
                for z in [-1.0f32, 1.0] { k.tube([-0.20, -0.30, z * 0.14], [0.20, -0.30, z * 0.14], 0.009, 4, S::STEEL); }
                for x in [-1.0f32, 1.0] { k.tube([x * 0.20, -0.30, -0.14], [x * 0.20, -0.30, 0.14], 0.009, 4, S::STEEL); }
            });
            // a coat, a hat, a bag, papers: whatever it was, it is folded now (an empty one has none of it)
            let goods = k.on(hang, |k| k.bone("goods", [0.0, 0.0, 0.0]));
            k.on(goods, |k| {
                k.cube([-0.03, -0.45, 0.01], [0.27, 0.07, 0.20], S::HIDE);
                k.cube([0.02, -0.385, -0.02], [0.22, 0.05, 0.17], S::ENAMEL_GREEN);
                k.cube([-0.05, -0.345, 0.02], [0.13, 0.03, 0.10], S::SHELL);
                k.lathe([0.08, -0.36, 0.05], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.050, 0.012], [0.045, 0.055]], 8, S::HIDE);
                k.cube([0.0, -0.40, -0.155], [0.10, 0.07, 0.006], S::ENAMEL).draw(F::Front, |t, d| { let n = d.int(10, 99); t.write(0, 0, &n.to_string()[..1], 1, [30, 26, 24, 255]); });
            });
        }
        Carrier::Peg => {
            let hang = k.bone("hang", [0.0, 0.0, 0.0]);
            k.on(hang, |k| {
                k.gut(&[(Vec3::new(0.0, 0.035, 0.0), 0.016), (Vec3::new(0.025, 0.0, 0.0), 0.014), (Vec3::new(0.0, -0.05, 0.0), 0.016), (Vec3::new(0.0, -0.13, 0.0), 0.020)], 5, S::STEEL);
                // two wooden jaws with a spring between them, as on any washing line; only that they are as long as a hand
                for z in [-1.0f32, 1.0] { k.cube_r([0.0, -0.20, z * 0.030], [0.050, 0.23, 0.022], [z * 6.0, 0.0, 0.0], S::HIDE.lit(1.25)); }
                k.tube([-0.035, -0.17, 0.0], [0.035, -0.17, 0.0], 0.022, 6, S::STEEL);
                k.socket("lies", [0.0, -0.30, 0.0], [0.0, 1.0, 0.0]);
            });
        }
        Carrier::Tub => {
            let hang = k.bone("hang", [0.0, 0.0, 0.0]);
            k.on(hang, |k| {
                for x in [-1.0f32, 1.0] { k.tube([x * 0.345, 0.0, 0.0], [x * 0.28, 0.0, 0.0], 0.024, 6, S::STEEL); k.gut(&[(Vec3::new(x * 0.29, 0.02, 0.0), 0.026), (Vec3::new(x * 0.325, -0.24, 0.0), 0.022), (Vec3::new(x * 0.30, -0.40, 0.0), 0.028)], 6, S::IRON); }
                k.vessel([0.0, -0.78, 0.0], &[[0.18, 0.0], [0.24, 0.10], [0.275, 0.30], [0.285, 0.42]], 0.045, 11, S::SOOTED, S::FIREBRICK);
                k.lathe([0.0, -0.50, 0.0], [0.0, 1.0, 0.0], &[[0.232, 0.0], [0.232, 0.012]], 11, S::MOLTEN);
                k.lathe([0.0, -0.56, 0.0], [0.0, 1.0, 0.0], &[[0.297, 0.0], [0.305, 0.02], [0.305, 0.06], [0.297, 0.08]], 11, S::RUSTED);
                k.lamp([0.0, -0.30, 0.0], [1.0, 0.42, 0.10], 4.5);
            });
        }
        Carrier::Plate => {
            k.cube([0.0, -0.05, 0.0], [0.88, 0.07, 0.88], S::TREAD).band(F::Sides, 0.0, 0.05, S::HAZARD);
            for (x, z) in [(-0.40, -0.40), (0.40, -0.40), (-0.40, 0.40), (0.40, 0.40)] {
                k.cube([x, 0.02, z], [0.09, 0.10, 0.09], S::IRON);
                k.tube([x, 0.05, z], [x, 2.6, z], 0.012, 5, S::STEEL);
            }
            for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(x * 0.42, 1.0, 0.41), 0.018), (Vec3::new(x * 0.43, 1.05, 0.0), 0.022), (Vec3::new(x * 0.42, 1.0, -0.41), 0.018)], 6, cast); }
        }
        // (of the same build as those that the first of the row takes off them)
        Carrier::Satchel | Carrier::Jaw | Carrier::Case => crate::station::porter::bag_alone(k, &Spec { variant: crate::station::variant("porter"), ..*s }, c as usize - Carrier::Satchel as usize),
        // (their soles are at nought on it)
        Carrier::Disc => { let p = k.bone("hang", [0.0; 3]); k.on(p, |k| crate::station::rattle_plate::disc(k, s, if s.house == 1 { S::STEEL } else { S::BRASS })); }
    }
    Rig::of(b)
}

/// So many shapes there are of whatever has been broken up: what one sees of a load.
pub const HEAPS: usize = 5;
/// Scrap by the shovel: plates, springs, cogs, bent pipe, as they come out of the hopper. `n`: which of the shapes. About half a metre across and a hand high, on nought.
pub fn heap(n: usize) -> Rig {
    let mut b = Bench::new(mix(0x4EA9 ^ n as u64));
    let k = &mut b;
    let mut d = Dice::new(0x51 + n as u64);
    let stuffs = [S::PLATE_RUST, S::RUSTED, S::STEEL, S::IRON, S::SHELL, S::COPPER, S::PLATE_DARK, S::HOSE];
    for i in 0..17 {
        let (a, r) = (d.range(0.0, 6.28), d.f().sqrt() * 0.30);
        let c = [a.cos() * r, 0.03 + 0.15 * d.f() * (1.0 - r / 0.36), a.sin() * r];
        let m = *d.pick(&stuffs);
        let deg = [d.range(-60.0, 60.0), d.range(0.0, 180.0), d.range(-60.0, 60.0)];
        match i % 6 {
            0 | 1 => { let s = [d.range(0.10, 0.26), 0.014, d.range(0.08, 0.20)]; k.cube_r(c, s, deg, m); }
            2 => { let l = d.range(0.10, 0.24); let q = crate::kit::turn(deg) * Vec3::X * l * 0.5; let o = Vec3::from(c); k.tube((o - q).into(), (o + q).into(), d.range(0.010, 0.026), 5, m); }
            3 => { let r = d.range(0.030, 0.075); let q = crate::kit::turn(deg) * Vec3::Y; k.gear(c, q.into(), r, 8, 0.014, 0.018, S::STEEL); }
            4 => { let s = d.range(0.04, 0.10); k.cube_r(c, [s, s * 0.7, s * 1.3], deg, m); }
            _ => { let q = crate::kit::turn(deg); let o = Vec3::from(c); let p: Vec<(Vec3, f32)> = (0..5).map(|j| { let t = j as f32 / 4.0; (o + q * Vec3::new((t - 0.5) * 0.26, (t * 3.1).sin() * 0.07, 0.0), 0.014) }).collect(); k.gut(&p, 5, S::HOSE); }
        }
    }
    Rig::of(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::Track;

    fn net() -> Net {
        let n = |i: crate::flow::Nd| End::Node(i);
        let v = |p: &[[f32; 3]]| p.iter().map(|q| Vec3::from(*q)).collect::<Vec<_>>();
        let one = |id: &str, k: Kind, e: [End; 2], pitch: f32, p: &[[f32; 3]]| Lay::new(id, k, e, -14, pitch, Track::new(&v(p), 0.6, false));
        Net { ways: vec![
            one("loop14.1", Kind::Rail, [n(0), n(1)], 2.4, &[[0.0, 5.0, 0.0], [6.0, 5.0, 0.0]]),
            one("loop14.2", Kind::Rail, [n(1), n(2)], 2.4, &[[6.0, 5.0, 0.0], [12.0, 5.0, 0.0]]),
            one("in.undoer.a", Kind::Rail, [n(1), End::At(0)], 2.4, &[[6.0, 5.0, 0.0], [8.0, 5.0, 0.4], [8.0, 5.0, 3.0]]),
            one("down.14", Kind::Rail, [n(2), n(3)], 2.4, &[[12.0, 5.0, 0.0], [12.0, 3.0, 9.0]]),
            one("ring21.1", Kind::Cups, [n(4), n(5)], 0.8, &[[0.0, 4.0, 4.0], [6.0, 4.0, 4.0], [6.0, 8.0, 4.0]]),
            one("undoer.a.belt", Kind::Belt, [End::At(0), n(6)], 0.9, &[[0.0, 1.0, 6.0], [5.0, 1.0, 6.0]]),
            one("yard.hopper", Kind::Chute, [n(7), End::At(1)], 0.5, &[[0.0, 14.0, 8.0], [0.0, 1.0, 8.0]]),
            one("parts.wash", Kind::Chute, [n(7), End::At(1)], 0.5, &[[3.0, 3.0, 8.0], [5.0, 1.0, 8.0]]),
            one("stacker.yard", Kind::Lift, [n(8), End::At(1)], 2.0, &[[9.0, 0.0, 8.0], [9.0, 20.0, 8.0]]),
            one("in.furnace", Kind::Lift, [n(8), End::At(1)], 2.0, &[[9.0, 9.0, 6.0], [9.0, 2.0, 6.0]]),
            one("strip.store", Kind::Wire, [n(8), End::At(1)], 0.7, &[[0.0, 4.0, 2.0], [9.0, 4.0, 2.0]]),
            one("wash.store", Kind::Line, [n(8), End::At(1)], 1.1, &[[0.0, 4.0, 1.0], [9.0, 4.0, 1.0]]),
        ] }
    }
    const HOUSE: fn(Vec3) -> bool = |p| p.y < 0.0 || p.y > 24.0 || (p.y > 6.0 && p.y < 7.0 && p.x < 8.0);

    /// Each way of a house is in one of its models, and in no other; and each of them has something of it to show.
    #[test]
    fn every_way_is_drawn_once() {
        let n = net();
        let all = groups(&n);
        let mut seen = vec![0; n.ways.len()];
        for (_, v) in &all { for t in v { seen[*t as usize] += 1; } }
        assert!(seen.iter().all(|k| *k == 1), "{seen:?}");
        for t in 0..n.ways.len() as Tr {
            let r = rows(&n, &[t], 0, &HOUSE);
            assert!(r.rig.triangles() > 100, "{}: {}", n.way(t).id, r.rig.triangles());
            let (lo, hi) = r.rig.bounds();
            let (a, b) = (n.way(t).at(0.0).0, n.way(t).at(n.way(t).long()).0);
            for p in [a, b] { assert!((p - p.clamp(lo - 0.1, hi + 0.1)).length() < BEHIND + 0.05, "{}: {p} is not in {lo} .. {hi}", n.way(t).id); }
        }
    }
    /// What runs on a way runs, and nothing else does; and once it has gone as far as one link is long the next one is where it was.
    #[test]
    fn what_runs_looks_the_same_one_link_on() {
        let n = net();
        let r = rows(&n, &(0..n.ways.len() as Tr).collect::<Vec<_>>(), 1, &HOUSE);
        let on = |b: Id| r.runs.iter().find(|q| b >= q.from && b < q.from + q.n);
        for v in &r.rig.verts { assert_eq!(v.mark == RUNS, on(v.bone).is_some()); }
        for q in r.runs.iter().filter(|q| q.n > 0) {
            // (every corner there is has its brother one link further back, or is at the front end)
            let f = r.rig.solve(&r.rig.still(), &[]);
            let here = |p: Vec3, b: Id| f.bones[b as usize].transform_point3(p);
            for b in q.from..q.from + q.n {
                let v: Vec<_> = r.rig.verts.iter().filter(|v| v.bone == b).collect();
                assert!(!v.is_empty(), "{} has a piece with nothing on it", n.way(q.tr).id);
                let first = v.iter().map(|v| v.p.z).fold(f32::MAX, f32::min);
                for c in v.iter().step_by(7).filter(|c| c.p.z > first + LINK * 2.0 + 0.1) {
                    let to = here(c.p - Vec3::Z * LINK, b);
                    assert!(v.iter().any(|o| here(o.p, b).distance(to) < 0.02), "{}: nothing is where that ought to be by then", n.way(q.tr).id);
                }
            }
        }
    }
    /// Where somebody leaves the Line there is a switch, and it leads to where they are taken.
    #[test]
    fn there_is_a_switch_where_somebody_leaves() {
        let n = net();
        let r = rows(&n, &[0, 1, 2], 0, &HOUSE);
        assert_eq!(r.points.iter().map(|p| p.off).collect::<Vec<_>>(), [2]);
        let p = r.points[0];
        assert!(p.deg.abs() > 2.0 && p.at.distance(Vec3::new(6.0, 5.0, 0.0)) < 1.5, "{p:?}");
        assert_eq!(r.rig.lamps[p.lamp].bone, crate::kit::BASE);
    }
    /// So many of a thing as one model are as many as they are by themselves, each with its own parts.
    #[test]
    fn many_of_a_thing_are_as_many() {
        for c in Carrier::ALL {
            let one = carrier(c, &Spec::default());
            let r = one.many(7);
            assert_eq!((r.triangles(), r.bones.len()), (one.triangles() * 7, one.bones.len() * 7), "{c:?}");
            let mut p = r.still();
            for i in 0..7 { p.slide[i * one.bones.len()] = Vec3::X * i as f32 * 2.0; }
            let f = r.solve(&p, &[]);
            let g = one.solve(&one.still(), &[]);
            for i in 0..7 { for b in 0..one.bones.len() {
                let (x, y) = (f.bones[i * one.bones.len() + b].translation, g.bones[b].translation);
                assert!((Vec3::from(x) - Vec3::X * i as f32 * 2.0).distance(y.into()) < 1e-3, "{c:?} {i} {b}: {x} {y}");
            } }
        }
    }
}
