//! Where everything is in a works, and every way through it: the machines of the plan (`bloom_mill::plan`) each in its bay, and for every way between them a course through the building, under
//! the name it has in the plan. The simulation reckons with their lengths, the picture draws them, the house cuts its holes for them (`mill.rs`); all of them ask here.
//!
//! All places are in the house's own room (`numbers.rs`); [`in_the_world`] says how that room lies on a lot.
//!
//! Rails and the two rings of cups are drawn with a ruler (`rails.rs`). Everything else has been laid by whoever knows best how to get through a full building, once for all, and stands in
//! `courses.txt`: [`lay_all`] lays it anew, through the bare house, when a machine has been given its mouth somewhere else, and gives back the lines for that file. The last metre at either end is
//! fitted to the machines as they are.

use super::inside;
use super::numbers::*;
use super::rails::{self, Rails};
use crate::civ::canvas::{Canvas, Stand, KEEP};
use crate::world::block::{boxes, passable, AIR};
use bloom_mill::flow::{End, Graph, Kind, Stretch};
use bloom_mill::station::{self, dock, Spec};
use bloom_mill::track::Track;
use bloom_mill::{lay, plan};
use glam::{Affine3A, IVec3, Quat, Vec3};
use rustc_hash::FxHashSet;
use std::sync::OnceLock;

/// A machine where it stands.
pub struct Machine {
    /// what the plan calls it, for ever
    pub id: &'static str,
    /// which machine that is (`station::by_id`); empty: only furniture
    pub make: &'static str,
    pub floor: i8,
    pub bay: u8,
    /// from its own room into the house's
    pub at: Affine3A,
    /// which way it looks
    pub dir: usize,
    pub spec: Spec,
    /// its sockets in the house's room: name, place, which way things go there
    pub places: Vec<(String, Vec3, Vec3)>,
    /// its desk, from the desk's own room (it looks to -z) into the house's
    pub desk: Affine3A,
}
impl Machine {
    pub fn place(&self, name: &str) -> Option<(Vec3, Vec3)> {
        self.places.iter().find(|p| p.0 == name).map(|p| (p.1, p.2))
    }
    /// Somewhere in its own room.
    pub fn spot(&self, p: [f32; 3]) -> Vec3 {
        self.at.transform_point3(p.into())
    }
    /// Where its desk stands, the middle of its foot.
    pub fn desk(&self) -> Vec3 {
        self.desk.translation.into()
    }
    /// Where whoever works it stands, before the desk, with the machine in sight.
    pub fn hand(&self) -> Vec3 {
        self.desk.transform_point3(Vec3::new(0.0, 0.0, -0.8))
    }
    /// Where somebody stands who only wants to look: at the rail, or as far off as one gets.
    pub fn watch(&self) -> Vec3 {
        // (the wall of heads is deeper than anything else, and there the rail is nearer; and right before the first two of the row behind the Intake is the edge of the shaft)
        self.spot([0.4, 0.0, match self.make { "vault" => -3.4, "porter" | "magpie" => -2.95, _ => -4.4 }])
    }
    /// Where whoever of the staff pulls its lever stands, beside its front.
    pub fn beside(&self) -> Vec3 {
        self.spot([-3.0, 0.0, -1.7])
    }
}

/// A way as it has been laid.
pub struct Course {
    pub id: String,
    pub kind: Kind,
    pub floor: i8,
    pub track: Track,
    /// is there anything to be seen of it? (Metal is poured, a magnet carries what it has through the air, and one belt that goes both ways is drawn once.)
    pub drawn: bool,
}

/// Everything there is in one house.
pub struct Layout {
    pub house: u8,
    pub machines: Vec<Machine>,
    pub ways: Vec<Course>,
    /// the racks for heads, from their own rooms into the house's: the first of them are the librarian's, in the order in which she counts them
    pub racks: Vec<Affine3A>,
    /// where a limb hangs that is kept on the pegs, and where a cube lies in the yard
    pub pegs: Vec<Affine3A>,
    pub cubes: Vec<Vec3>,
}
impl Layout {
    pub fn machine(&self, id: &str) -> Option<&Machine> {
        self.machines.iter().find(|m| m.id == id)
    }
    pub fn way(&self, id: &str) -> Option<&Course> {
        self.ways.iter().find(|w| w.id == id)
    }
    /// Where the n-th thing is that is kept at a station: the end of a neck, the middle of a cube, the root of a limb. None: nothing is kept there.
    pub fn kept(&self, id: &str, n: u16) -> Option<Affine3A> {
        let m = self.machine(id)?;
        let round = |v: usize| if v == 0 { None } else { Some(n as usize % v) };
        match id {
            "vault" => Some(m.at * station::vault::place(&m.spec, n)),
            "pegs" => round(self.pegs.len()).map(|i| self.pegs[i]),
            "yard" => round(self.cubes.len()).map(|i| Affine3A::from_translation(self.cubes[i])),
            _ => station::place(m.make, &m.spec, n).map(|p| m.at * p),
        }
    }
    /// Where one goes to see everything, from the street down: the station, where one stands, what one looks at.
    pub fn tour(&self) -> Vec<(&'static str, Vec3, Vec3)> {
        self.machines.iter().filter(|m| !m.make.is_empty()).map(|m| (m.id, m.watch(), m.spot([0.0, 1.5, 0.0]))).collect()
    }
    /// How many metres long a way is: for `plan::graph`. And of one that goes past a station that puts something down on it (`way@station`), how far along it that is.
    pub fn long(&self, id: &str) -> Option<f32> {
        let Some((way, at)) = id.split_once('@') else { return self.way(id).map(|w| w.track.long()) };
        // (in a great house: where on it one comes to the edge, and falls)
        if at == "fall" { return self.way(way).and_then(|w| crate::civ::own::great::rails::falls(&w.track)).map(|f| f[0]); }
        let mouth = self.machine(at)?.place("out.1")?.0;
        self.way(way).map(|w| w.track.near(mouth).0)
    }
}
/// The house, 0 the municipal one, 1 the black one; 2 and 3 are the two great ones, and those are laid out elsewhere (`civ/own/great/course.rs`).
pub fn layout(n: u8) -> &'static Layout {
    static ALL: [OnceLock<Layout>; plan::HOUSES as usize] = [const { OnceLock::new() }; plan::HOUSES as usize];
    let n = n.min(plan::HOUSES - 1);
    ALL[n as usize].get_or_init(|| if plan::is_great(n) { crate::civ::own::great::course::lay(n) } else { Layout::new(n, LAID) })
}
/// Every cell of a house in which something goes by, or stands: whoever hangs a pipe there will be sorry.
pub fn busy(n: u8) -> &'static FxHashSet<IVec3> {
    static ALL: [OnceLock<FxHashSet<IVec3>>; plan::HOUSES as usize] = [const { OnceLock::new() }; plan::HOUSES as usize];
    let n = n.min(plan::HOUSES - 1);
    ALL[n as usize].get_or_init(|| {
        let l = layout(n);
        let mut v = FxHashSet::default();
        super::cut::through(l, |c, _, _, _| { v.insert(c); });
        // (the well of the cage, and before its door on every floor)
        if let Some(((x0, z0, x1, z1), out, stops)) = house(n).cage() {
            let (dx, dz) = crate::world::block::DIR[out];
            for y in stops[stops.len() - 1] + 1..=stops[0] + 7 { for z in z0..=z1 { for x in x0..=x1 { v.insert(IVec3::new(x, y, z)); if stops.iter().any(|f| (1..=3).contains(&(y - f))) { v.insert(IVec3::new(x + dx, y, z + dz)); } } } }
        }
        for m in &l.machines {
            let Some(k) = station::by_id(m.make) else { continue };
            let r = k.bones(&m.spec);
            let f = r.solve(&r.still(), &[]);
            let mut put = |a: Vec3, b: Vec3| { let (a, b) = ((a + 0.02).floor().as_ivec3(), (b - 0.02).floor().as_ivec3()); for y in a.y..=b.y { for z in a.z..=b.z { for x in a.x..=b.x { v.insert(IVec3::new(x, y, z)); } } } };
            for q in &r.lumps {
                let t = m.at * f.bones[q.bone as usize];
                let c = t.transform_point3((q.lo + q.hi) * 0.5);
                let h = (q.hi - q.lo) * 0.5;
                let e = (t.transform_vector3(Vec3::X * h.x).abs() + t.transform_vector3(Vec3::Y * h.y).abs() + t.transform_vector3(Vec3::Z * h.z).abs()).max(Vec3::splat(0.03));
                put(c - e, c + e);
            }
            // (and somebody works there)
            for p in [m.desk(), m.hand(), m.beside(), m.watch()] { put(p - Vec3::new(0.5, 0.0, 0.5), p + Vec3::new(0.5, 2.0, 0.5)); }
        }
        v
    })
}
/// What is solid of all the machines of a house, in its own room, and of the belts, chutes and lifts between them where they go by no higher than somebody's chest: nobody walks through that.
pub fn solid(n: u8) -> &'static [[f32; 6]] {
    static ALL: [OnceLock<Vec<[f32; 6]>>; plan::HOUSES as usize] = [const { OnceLock::new() }; plan::HOUSES as usize];
    let n = n.min(plan::HOUSES - 1);
    ALL[n as usize].get_or_init(|| {
        let (h, l) = (house(n), layout(n));
        let mut v: Vec<[f32; 6]> = l.machines.iter().filter_map(|m| station::by_id(m.make).map(|k| (m, k.bones(&m.spec)))).flat_map(|(m, r)| r.solid.iter().map(|b| boxed(&m.at, b)).collect::<Vec<_>>()).collect();
        let floors: Vec<f32> = h.decks.iter().chain(h.hung).chain([&h.hall]).map(|f| *f as f32 + 1.0).collect();
        for w in l.ways.iter().filter(|w| w.drawn && matches!(w.kind, Kind::Belt | Kind::Chute | Kind::Lift)) {
            let long = w.track.long();
            let m = (long / 0.5).ceil().max(1.0) as i32;
            let side = lay::girth(w.kind).side * 0.8;
            for i in 0..m {
                let (a, b) = (w.track.at(long * i as f32 / m as f32).0, w.track.at(long * (i + 1) as f32 / m as f32).0);
                let (lo, hi) = (a.min(b) - Vec3::new(side, 0.25, side), a.max(b) + Vec3::new(side, 0.15, side));
                if floors.iter().any(|f| hi.y > f + 0.3 && lo.y < f + 1.5) { v.push([lo.x, lo.y, lo.z, hi.x, hi.y, hi.z]); }
            }
        }
        v
    })
}
/// A box, carried from one room into another that is a quarter turn from it, or half a one.
pub fn boxed(t: &Affine3A, b: &[f32; 6]) -> [f32; 6] {
    let (p, q) = (t.transform_point3(Vec3::new(b[0], b[1], b[2])), t.transform_point3(Vec3::new(b[3], b[4], b[5])));
    let (a, c) = (p.min(q), p.max(q));
    [a.x, a.y, a.z, c.x, c.y, c.z]
}
/// From the house's own room into the world, for the house on such a lot.
pub fn in_the_world(s: &Stand) -> Affine3A {
    let (x, z) = s.point(0.0, 0.0);
    Affine3A::from_rotation_translation(Quat::from_rotation_y(-(s.rot as f32) * std::f32::consts::FRAC_PI_2), Vec3::new(x, s.y as f32, z))
}

const LAID: &str = include_str!("courses.txt");

impl Layout {
    /// With the courses of the third sort as they are written down.
    pub fn new(n: u8, laid: &str) -> Layout {
        let h = house(n);
        let machines: Vec<Machine> = plan::posts(n).iter().map(|p| {
            let (at, dir, spec) = place(h, p.id, p.make, p.floor as i32, p.bay, p.long);
            let places = match station::by_id(p.make) {
                Some(m) => m.bones(&spec).sockets.iter().map(|s| (s.name.clone(), s.at, s.way)).collect(),
                None => vec![],
            };
            let places = places.into_iter().map(|(n, p, w): (String, Vec3, Vec3)| (n, at.transform_point3(p), at.transform_vector3(w).normalize_or_zero())).collect();
            let desk = match desk(h, p.id) { Some((at, dir)) => stands(at, p.floor as f32 + 1.0, dir), None => at * Affine3A::from_translation(Vec3::new(-2.7, 0.0, -2.7)) };
            Machine { id: p.id, make: p.make, floor: p.floor, bay: p.bay, at, dir, spec, places, desk }
        }).collect();
        let racks = inside::racks(h, &machines).into_iter().map(|(p, d)| stands((p.x, p.z), p.y, d)).collect();
        let pegs = machines.iter().find(|m| m.id == "pegs").map_or(vec![], inside::pegs);
        let mut l = Layout { house: n, racks, pegs, cubes: inside::cubes(h), machines, ways: vec![] };
        let g = plan::graph(n, &|_| None);
        let r = Rails::new(h);
        for w in &g.ways {
            let t = match w.kind {
                Kind::Rail => l.rail(h, &r, &g, w),
                _ => l.cups(h, &g, w).or_else(|| l.written(h, &g, w, laid)).unwrap_or_else(|| l.straight(h, &g, w)),
            };
            let drawn = !matches!(w.id.as_str(), "hang.receive" | "furnace.ladle" | "ladle.cast" | "ladle.book" | "magnet.furnace" | "magnet.hopper");
            l.ways.push(Course { id: w.id.clone(), kind: w.kind, floor: w.floor, track: t, drawn });
        }
        l
    }

    // ---------------------------------------------------------------- rails

    /// Where the frames come in to it, and where they go on from: where every dock has them, if the machine says nothing else.
    fn gate(&self, st: u8, name: &str) -> Vec3 {
        let m = &self.machines[st as usize];
        m.place(name).filter(|p| (p.0.y - m.at.translation.y - dock::RAIL).abs() < 0.6).map_or(m.spot(if name.starts_with("in") { dock::GATE } else { dock::DOCK }), |p| p.0)
    }
    fn rail(&self, h: &House, r: &Rails, g: &Graph, w: &Stretch) -> Track {
        let node = |e: End| match e { End::Node(n) => g.nodes[n as usize].as_str(), End::At(_) => "" };
        let (a, b) = (node(w.from), node(w.to));
        match (w.id.as_str(), a, b) {
            // (over the fire they are taken off it)
            ("fires", ..) | ("fires.2", ..) => {
                let v = r.home().0;
                let i = over_the_fire(h, &v);
                return Track::new(if w.id == "fires" && b != "foot" { &v[..=i] } else if w.id == "fires" { &v } else { &v[i..] }, 0.0, false);
            }
            ("up", ..) => return Track::new(&r.home().1, 0.0, false),
            _ if a.starts_with(['S', 'J']) && b.starts_with(['S', 'J']) && !w.id.starts_with("loop") => return Track::new(&r.between(a, b), 0.0, false),
            _ => {}
        }
        let floor = w.floor as i32;
        let round = r.round_floor(if floor == h.breaking() || w.id.starts_with("loop40") { h.breaking() } else { floor });
        // where on the loop a switch is: at its beginning, at its end, or before somebody's gate
        let along = |n: &str| match n.strip_prefix('@') {
            Some(id) => { let m = self.machines.iter().position(|m| m.id == id).expect("a station"); r.before(&round, self.gate(m as u8, "in")) }
            None if n.starts_with('S') => 0.0,
            None => round.long(),
        };
        match (w.from, w.to) {
            (End::Node(_), End::Node(_)) => {
                let (p, q) = (along(a), along(b));
                let n = ((q - p) / 0.4).ceil().max(1.0) as i32;
                Track::new(&(0..=n).map(|i| round.at(p + (q - p) * i as f32 / n as f32).0).collect::<Vec<_>>(), 0.0, false)
            }
            (End::Node(_), End::At(s)) => { let m = &self.machines[s as usize]; rails::spur_in(&round, along(a), self.gate(s, w.into), way(m.dir) * -1.0) }
            (End::At(s), End::Node(_)) => { let m = &self.machines[s as usize]; rails::spur_out(&round, &m.at, self.gate(s, w.off), along(b)) }
            (End::At(_), End::At(_)) => unreachable!("rail goes by switches"),
        }
    }

    // ---------------------------------------------------------------- the rings of cups

    fn cups(&self, h: &House, g: &Graph, w: &Stretch) -> Option<Track> {
        if !w.id.starts_with("ring") { return None; }
        let ring = ring(h, w.floor as i32);
        let (a, b) = (self.node(h, g, w.from)?, self.node(h, g, w.to)?);
        let (s, e) = (ring.near(a).0, ring.near(b).0);
        let long = (e - s).rem_euclid(ring.long());
        let n = (long / 0.4).ceil().max(1.0) as i32;
        Some(Track::new(&(0..=n).map(|i| ring.at(s + long * i as f32 / n as f32).0).collect::<Vec<_>>(), 0.0, false))
    }
    /// Where a switch of the cups, the belts, the chutes is.
    fn node(&self, h: &House, g: &Graph, e: End) -> Option<Vec3> {
        let End::Node(n) = e else { return None };
        let name = g.nodes[n as usize].as_str();
        if name == "@furnace" || name == "foot" { return Some(if name == "foot" { r_home(h).0[r_home(h).0.len() - 1] } else { let v = r_home(h).0; v[over_the_fire(h, &v)] }); }
        if let Some(id) = name.strip_prefix("cup@").or(name.strip_prefix('@')) {
            let m = self.machine(id)?;
            let ring = ring(h, m.floor as i32);
            let s = ring.near(m.spot([2.6, 0.0, -3.0]).with_y(ring.at(0.0).0.y)).0;
            return Some(ring.at(s - 0.5).0);
        }
        knot(h, name)
    }

    // ---------------------------------------------------------------- what has been laid by hand or by whoever knows better

    /// Where a way leaves, and in which direction; where it arrives, and in which.
    pub fn ends(&self, h: &House, g: &Graph, w: &Stretch) -> [(Vec3, Vec3); 2] {
        let one = |e: End, name: &str, off: bool| match e {
            End::At(s) => {
                let m = &self.machines[s as usize];
                door(h, m, &w.id, name, off).or_else(|| m.place(name)).unwrap_or_else(|| {
                    // (a stand-in, that says nothing: out through its floor, in from above)
                    let n = name.bytes().last().map_or(0.0, |b| b.saturating_sub(b'0').min(5) as f32);
                    (m.spot(if off { [-1.8 + n * 0.8, 0.5, 2.2] } else { [-1.6 + n * 0.9, 2.6, 1.8] }), if off && w.kind == Kind::Lift { Vec3::Y } else { Vec3::NEG_Y })
                })
            }
            End::Node(_) => (self.node(h, g, e).unwrap_or(Vec3::ZERO), turn_at(g, e, w.kind, off)),
        };
        // (whoever stands with their back to the rock is not left that way, but upward, or by a chute downward)
        let (hi, lo) = (Vec3::new(h.w as f32 - 1.0, 0.0, h.d as f32 - 1.0), Vec3::ONE);
        let side = (lay::girth(w.kind).side * 0.8).max(0.5);
        let free = |(p, d): (Vec3, Vec3), off: bool| {
            let q = p + d * if off { 1.3 } else { -1.3 };
            let e = side * 0.9;
            let shut = q.x < lo.x + e || q.z < lo.z + e || q.x > hi.x - e || q.z > hi.z - e || q.y < 0.0 && h.stairs.iter().any(|(r, _)| q.x > r.0 as f32 - 1.0 && q.x < r.2 as f32 + 2.0 && q.z > r.1 as f32 - 1.0 && q.z < r.3 as f32 + 2.0);
            let d = if shut && d.y.abs() < 0.9 { if off && w.kind != Kind::Chute { Vec3::Y } else { Vec3::NEG_Y } } else { d };
            // (and never so near to the rock, or to the wall of a stair, that whatever goes there gets caught in it)
            let mut p = Vec3::new(p.x.clamp(lo.x + side, hi.x - side), p.y, p.z.clamp(lo.z + side, hi.z - side));
            for (r, _) in h.stairs {
                let r = [r.0 as f32 - 1.0 - side, r.1 as f32 - 1.0 - side, r.2 as f32 + 2.0 + side, r.3 as f32 + 2.0 + side];
                if p.y > 0.0 || p.x <= r[0] || p.x >= r[2] || p.z <= r[1] || p.z >= r[3] { continue; }
                // out by the nearest of the sides that do not lie in the rock
                let to = [(p.x - r[0], Vec3::new(r[0], p.y, p.z)), (r[2] - p.x, Vec3::new(r[2], p.y, p.z)), (p.z - r[1], Vec3::new(p.x, p.y, r[1])), (r[3] - p.z, Vec3::new(p.x, p.y, r[3]))];
                if let Some(q) = to.into_iter().filter(|q| q.1.x > lo.x && q.1.z > lo.z && q.1.x < hi.x && q.1.z < hi.z).min_by(|a, b| a.0.total_cmp(&b.0)) { if q.0 < 0.9 { p = q.1; } }
            }
            (p, d)
        };
        [free(one(w.from, w.off, true), true), free(one(w.to, w.into, false), false)]
    }
    fn written(&self, h: &House, g: &Graph, w: &Stretch, laid: &str) -> Option<Track> {
        let mut v = read(laid, self.house, &w.id)?;
        let [(a, _), (b, _)] = self.ends(h, g, w);
        // (as far as a machine has moved its mouth since, the end of the way goes with it)
        let n = v.len();
        if n < 2 { return None; }
        let (p, q) = (a - v[0], b - v[n - 1]);
        v[0] = a;
        v[n - 1] = b;
        if n > 3 { v[1] += p; v[n - 2] += q; }
        Some(Track::new(&v, round_of(w.kind), false))
    }
    fn straight(&self, h: &House, g: &Graph, w: &Stretch) -> Track {
        let [(a, da), (b, db)] = self.ends(h, g, w);
        Track::new(&[a, a + da * 0.5, b - db * 0.5, b], 0.3, false)
    }
}
/// How round its corners are.
pub fn round_of(k: Kind) -> f32 {
    match k { Kind::Belt => 0.7, Kind::Chute | Kind::Plate => 0.9, Kind::Cups => 0.45, Kind::Line => 0.3, _ => 0.35 }
}
fn read(laid: &str, house: u8, id: &str) -> Option<Vec<Vec3>> {
    let l = laid.lines().find(|l| { let mut w = l.split(' '); w.next() == Some(["metro", "kuro"][house as usize]) && w.next() == Some(id) })?;
    let n: Vec<f32> = l.split(' ').skip(2).flat_map(|p| p.split(',')).filter_map(|v| v.parse().ok()).collect();
    Some(n.chunks_exact(3).map(|c| Vec3::new(c[0], c[1], c[2])).collect())
}

fn r_home(h: &House) -> (Vec<Vec3>, Vec<Vec3>) {
    Rails::new(h).home()
}
/// Which point of the way out over the fires is the one next to the furnace's mouth.
fn over_the_fire(h: &House, v: &[Vec3]) -> usize {
    let m = place(h, "furnace", "furnace", h.hall, 0, 0.0).0.transform_point3(Vec3::new(4.0, 14.0, -5.0));
    (1..v.len() - 1).min_by(|a, b| { let d = |i: usize| (v[i].x - m.x).hypot(v[i].z - m.z); d(*a).total_cmp(&d(*b)) }).unwrap_or(1)
}

/// The ring of cups of a floor, with the clock. On -21 it goes round three metres up, over the strip before the bays. On -28 the frames have that place: there it goes round in the floor, in a duct
/// with a grating on it, so that whoever walks over it is looked at from below.
pub fn ring(h: &House, floor: i32) -> Track {
    let low = floor == *h.decks.last().unwrap();
    let y = floor as f32 + if low { 0.10 } else { 4.0 };
    let [x0, z0, x1, z1] = match (h.kuro, low) { (true, true) => [7.5, 9.5, 19.5, 24.5], (true, false) => [8.3, 9.0, 18.7, 24.8], (false, true) => [9.5, 10.5, 24.5, 28.5], (false, false) => [9.5, 10.6, 24.6, 28.6] };
    Track::new(&[Vec3::new(x0, y, z1), Vec3::new(x0, y, z0), Vec3::new(x1, y, z0), Vec3::new(x1, y, z1)], 1.0, true)
}
/// The places where ways meet that belong to no machine.
fn knot(h: &House, name: &str) -> Option<Vec3> {
    let on = |f: i32, x: f32, z: f32| { let r = ring(h, f); let y = r.at(0.0).0.y; r.at(r.near(Vec3::new(x, y, z)).0).0 };
    let k = h.kuro;
    Some(match name {
        // where heads come on to the upper ring; where they leave it for the lower; and the same down there
        "r.in" => if k { on(-21, 8.8, 9.0) } else { on(-21, 16.0, 10.6) },
        "r.down" => if k { on(-21, 9.6, 24.8) } else { on(-21, 11.5, 28.6) },
        "q.in" => if k { on(-28, 9.6, 24.8) } else { on(-28, 11.5, 28.6) },
        "q.up" => if k { on(-28, 11.6, 24.8) } else { on(-28, 14.5, 28.6) },
        // where they leave it again to be put back on somebody
        "r.up" => if k { on(-21, 8.3, 10.5) } else { on(-21, 9.5, 13.0) },
        // from where whoever was wanted after all goes up
        "w.up" => if k { Vec3::new(6.9, -36.0, 6.0) } else { Vec3::new(16.4, -34.5, 2.0) },
        // the end of the belt behind the careful bays; the great mouth over the hopper; the fork over the breaking deck
        "p.wash" => if k { Vec3::new(1.6, -13.2, 16.55) } else { Vec3::new(1.55, -12.3, 12.0) },
        "mouth" => if k { Vec3::new(2.2, -26.0, 12.5) } else { Vec3::new(3.0, -19.3, 12.2) },
        "fork" => if k { Vec3::new(6.4, -32.4, 19.6) } else { Vec3::new(7.4, -30.6, 21.0) },
        // where the belt over the north side of the breaking deck parts
        "b.north" => if k { Vec3::new(18.4, -34.2, 4.6) } else { Vec3::new(16.5, -33.2, 6.5) },
        _ => return None,
    })
}
/// Which way one goes at such a place.
fn turn_at(g: &Graph, e: End, k: Kind, off: bool) -> Vec3 {
    let End::Node(n) = e else { return Vec3::ZERO };
    match (g.nodes[n as usize].as_str(), k) {
        ("w.up", _) => Vec3::Y,
        ("p.wash", Kind::Belt) => Vec3::NEG_Z,
        ("p.wash" | "mouth" | "fork", Kind::Chute) => Vec3::NEG_Y,
        ("fork", _) if !off => Vec3::ZERO,
        _ => Vec3::ZERO,
    }
}
/// The ropes of the goods hoist: so many metres apart, and each way that uses it has one of its own from the bottom to the top.
fn rope(h: &House, id: &str) -> Option<(f32, f32)> {
    const ON: [&str; 16] = ["vault.store", "hang.store", "graft.store", "rebuild.store", "pegs.store", "cast.store", "forge.store", "book.store", "stacker.store", "forge.hang", "pegs.forge", "forge.pegs", "cast.mangle", "", "stacker.yard", ""];
    let i = ON.iter().position(|o| *o == id)?;
    let (x0, z0, x1, _) = h.hoist;
    let wide = (x1 - x0 + 1) as usize;
    Some((x0 as f32 + 0.5 + (wide - 1 - i % wide) as f32, z0 as f32 + 0.5 + (i / wide) as f32))
}
/// The mouths that no machine has of itself: of the Store, the yard, the pegs; and of lifts that end in the goods hoist.
fn door(h: &House, m: &Machine, id: &str, name: &str, off: bool) -> Option<(Vec3, Vec3)> {
    let k = h.kuro;
    let f = m.floor as f32 + 1.0;
    Some(match (m.id, id) {
        ("store", "strip.store") => (if k { Vec3::new(24.3, 3.6, 11.2) } else { Vec3::new(29.1, 3.6, 11.2) }, Vec3::NEG_Z),
        ("store", "wash.store") => (if k { Vec3::new(24.6, 6.4, 11.0) } else { Vec3::new(23.4, 6.4, 11.0) }, Vec3::NEG_Z),
        // (over the racks, at a height at which nobody looks up)
        ("store", "broker.store") => (if k { Vec3::new(21.3, 7.5, 11.0) } else { Vec3::new(26.4, 7.5, 11.0) }, Vec3::NEG_Z),
        // (it goes all along behind him, and wherever he puts something down it is on its way)
        ("porter", "row.belt") => (m.spot([2.15, 0.80, 1.95]), m.at.transform_vector3(Vec3::NEG_X)),
        // (through the wall over the heads of those who go out by it; and in the black house, where the stair to the office is in the way there, through a hole of its own)
        ("weigh", "broker.hall") => (if k { Vec3::new(10.5, 4.55, 7.2) } else { Vec3::new(13.42, 4.55, 7.35) }, Vec3::NEG_Z),
        ("store", _) => { let (x, z) = rope(h, id)?; (Vec3::new(x, 1.4, z), Vec3::Y) }
        ("yard", "yard.hopper") => (if k { Vec3::new(2.9, 0.2, 24.0) } else { Vec3::new(3.0, 0.2, 24.0) }, Vec3::NEG_Y),
        // a slot in the wall behind the racks, for those who are not wanted
        ("vault", "chute.breaking") => (m.spot([if k { -2.7 } else { 1.2 }, 1.1, if k { 3.4 } else { 3.55 }]), Vec3::NEG_Y),
        // (the empty frame is taken up again where it was let down)
        ("furnace", "out.furnace") => (m.place("in").map_or(m.spot([4.3, 1.5, 0.0]), |p| p.0) + Vec3::Y * 1.4, Vec3::Y),
        // (over the roofs, and down on to the stack)
        ("yard", _) => (if k { Vec3::new(4.4, 1.4, 25.4) } else { Vec3::new(6.4, 1.4, 25.4) }, Vec3::NEG_Y),
        // frames of pegs round three sides of the bay, and before those at the back wall everything comes and goes
        ("pegs", _) => {
            let (p, w) = match (off, name) {
                (false, "in") => ([2.3, 2.5, 1.9], Vec3::NEG_X),
                (false, _) => ([1.5, 2.2, 1.9], Vec3::NEG_Y),
                (true, "out.0") => ([-0.4, 1.0, 1.9], Vec3::Y),
                (true, "out.1") => ([-1.6, 0.95, 1.9], Vec3::NEG_X),
                (true, "out.2") => ([0.3, 0.8, 1.9], if h.kuro { Vec3::X } else { Vec3::NEG_X }),
                (true, "out.3") => ([1.6, 0.95, 1.9], Vec3::X),
                (true, _) => ([0.9, 0.9, 1.9], Vec3::NEG_Y),
            };
            let _ = f;
            (m.spot(p), m.at.transform_vector3(w))
        }
        _ => return None,
    })
}

// ---------------------------------------------------------------- laying them

/// What is written by hand, because there is only one way it can go: a plate that sinks through the floor behind the Intake; baskets on a wire.
fn by_hand(h: &House, id: &str, a: (Vec3, Vec3), b: (Vec3, Vec3)) -> Option<Vec<Vec3>> {
    let l = h.lane;
    let z = h.sinks;
    let x = (l.0 + l.2 + 1) as f32 * 0.5;
    match id {
        // through the curtain in the back wall, and down
        "weigh.receive" => Some(vec![a.0, Vec3::new(x - 0.6, a.0.y, z), Vec3::new(x - 0.6, b.0.y + 1.2, z), b.0]),
        // the moon carries it there itself, and lets go
        "magnet.furnace" => Some(vec![b.0 + Vec3::Y * 3.0, b.0]),
        // up beside it, and along behind the scales to the other pan
        "receive.weigh" => { let e = l.3 as f32 + 0.45; Some(vec![a.0, Vec3::new(x + 0.6, a.0.y + 1.2, z), Vec3::new(x + 0.6, 1.4, z), Vec3::new(x + 0.6, 1.4, e), Vec3::new(b.0.x, 1.4, e), Vec3::new(b.0.x, 1.4, b.0.z + 0.8), b.0]) }
        "strip.store" => Some(vec![a.0, a.0.with_y(-0.7), b.0.with_z(b.0.z + 1.2) + Vec3::Y * 0.6, b.0]),
        _ if h.row(id).is_some() => {
            // (from the mouth of the one to the mouth of the other, round the corners that the house has for it)
            let v = h.row(id)?;
            Some([a.0].into_iter().chain(v.iter().map(|p| Vec3::from(*p))).chain([b.0]).collect())
        }
        // a wire goes straight up out of the broker's back, over everything, and down on the other side
        "broker.store" => Some(vec![a.0, a.0.with_y(9.2), Vec3::new(b.0.x, 9.2, b.0.z + 2.6), Vec3::new(b.0.x, b.0.y, b.0.z + 1.6), b.0]),
        "broker.hall" => {
            // (over to that side first: past what stands in the corners of the shaft, and not through it)
            let up = (a.0 + a.1 * 1.1).with_y(8.2);
            Some(vec![a.0, a.0 + a.1 * 0.7, up, Vec3::new(b.0.x, 8.2, up.z - 1.6), Vec3::new(b.0.x, 8.2, b.0.z + 6.4), Vec3::new(b.0.x, b.0.y, b.0.z + 3.4), b.0])
        }
        "furnace.ladle" | "ladle.cast" | "ladle.book" | "magnet.hopper" => Some(vec![a.0, b.0]),
        _ => None,
    }
}

/// Every way of the third sort laid, as it is written in `courses.txt`: `c` is the house drawn without any of them (`mill::bare`). What is in `keep` already, and still ends where its machines have
/// their mouths, stays where it is. `say` is told what could not be done.
pub fn lay_all(n: u8, c: &Canvas, keep: &str, say: &mut dyn FnMut(String)) -> String {
    let h = house(n);
    let l = Layout::new(n, "");
    let g = plan::graph(n, &|_| None);
    let empty = [field(h, c, &l, true), field(h, c, &l, false)];
    let ruled = |i: usize| g.ways[i].kind == Kind::Rail || g.ways[i].id.starts_with("ring");
    let well = |id: &str, p: Vec3| { let (x0, z0, x1, z1) = h.hoist; rope(h, id).is_some() && p.x > x0 as f32 && p.x < x1 as f32 + 1.0 && p.z > z0 as f32 && p.z < z1 as f32 + 1.0 };
    let bar = |f: &mut lay::Field, i: usize, v: &[Vec3], but: &[(End, Vec3)]| {
        if !l.ways[i].drawn { return; }
        let q = &g.ways[i];
        for w in v.windows(2) {
            // (in the well of the hoist nobody is in anybody's way; nor are those who come out of the same mouth, or go into it)
            if well(&q.id, w[0]) && well(&q.id, w[1]) { continue; }
            let m = (w[0].distance(w[1]) / 0.5).ceil().max(1.0) as i32;
            for j in 0..m {
                let (a, b) = (w[0].lerp(w[1], j as f32 / m as f32), w[0].lerp(w[1], (j + 1) as f32 / m as f32));
                if but.iter().any(|(e, p)| (q.from == *e || q.to == *e) && a.distance(*p) < 2.4) { continue; }
                f.bar_along(&[a, b], lay::girth(q.kind));
            }
        }
    };
    // ---- what goes by where: rails and rings as they are ruled, and what is there already
    let mut first: Vec<Option<Vec<Vec3>>> = (0..g.ways.len()).map(|i| ruled(i).then(|| l.ways[i].track.points().to_vec())).collect();
    let name = ["metro", "kuro"][n as usize];
    for i in 0..g.ways.len() {
        if ruled(i) { continue; }
        let [a, b] = l.ends(h, &g, &g.ways[i]);
        let Some(mut v) = read(keep, n, &g.ways[i].id) else { continue };
        if v.len() < 2 || v[0].distance(a.0) > 0.7 || v[v.len() - 1].distance(b.0) > 0.7 { continue; }
        let m = v.len() - 1;
        (v[0], v[m]) = (a.0, b.0);
        first[i] = Some(v);
    }
    // ---- and the rest, what is tightest first
    let mut order: Vec<usize> = (0..g.ways.len()).filter(|i| first[*i].is_none()).collect();
    let rank = |i: usize| { let w = &g.ways[i]; let [a, b] = l.ends(h, &g, w); (match w.kind { Kind::Wire => 0, _ if w.id == "hang.receive" => 1, _ if w.id.starts_with("undoer") || w.id == "receive.hang" => 0, Kind::Line => 1, Kind::Chute => 2, Kind::Belt => 3, Kind::Cups => 4, _ => 5 }, (a.0.distance(b.0) * 10.0) as i32) };
    order.sort_by_key(|i| rank(*i));
    // (whoever finds no way comes before all the others, and then everything is laid once more. When everybody has one, those who go through a machine come first, one at a time, and it stays like that if it
    // is any better for it)
    let mut best: Option<(Vec<Option<Vec<Vec3>>>, Vec<String>, (usize, usize))> = None;
    let mut base = order.clone();
    let (mut tries, mut dull) = (vec![], 0);
    for round in 0..18 {
        let (there, missing, through) = round_of_laying(h, &g, &l, &empty, &first, &order, &bar);
        let lost: Vec<usize> = missing.iter().map(|m| m.0).collect();
        let words: Vec<String> = missing.into_iter().map(|m| m.1).collect();
        let names = |v: &[usize]| v.iter().map(|i| g.ways[*i].id.as_str()).collect::<Vec<_>>().join(" ");
        say(format!("{name}, round {}: {} have no way yet: {}; {} go through a machine: {}", round + 1, lost.len(), names(&lost), through.len(), names(&through)));
        let how = (lost.len(), through.len());
        let done = best.as_ref().is_some_and(|b| b.2.0 == 0);
        if best.as_ref().is_none_or(|b| how < b.2) { best = Some((there, words, how)); base = order.clone(); if how.0 == 0 { tries = through.clone(); dull = 0; } } else if done { dull += 1; }
        if best.as_ref().is_some_and(|b| b.2.0 == 0) {
            if tries.is_empty() || dull > 5 { break; }
            let next = tries.remove(0);
            order = base.clone();
            order.retain(|i| *i != next);
            order.insert(0, next);
        } else {
            order.retain(|i| !lost.contains(i));
            order.splice(0..0, lost);
        }
    }
    let (there, words, _) = best.expect("at least one round");
    for w in words { say(format!("{name}: {w}")); }
    let mut out = String::new();
    for (i, (w, v)) in g.ways.iter().zip(&there).enumerate() {
        if let (Some(v), false) = (v, ruled(i)) { out += &format!("{name} {} {}\n", w.id, v.iter().map(|p| format!("{:.2},{:.2},{:.2}", p.x, p.y, p.z)).collect::<Vec<_>>().join(" ")); }
    }
    out
}
/// All of them once, one after the other, in this order. Says for whom there was no way.
#[allow(clippy::type_complexity)]
fn round_of_laying(h: &House, g: &Graph, l: &Layout, empty: &[lay::Field; 2], first: &[Option<Vec<Vec3>>], order: &[usize], bar: &dyn Fn(&mut lay::Field, usize, &[Vec3], &[(End, Vec3)])) -> (Vec<Option<Vec<Vec3>>>, Vec<(usize, String)>, Vec<usize>) {
    let mut there = first.to_vec();
    let mut f = empty.clone();
    for (i, v) in there.iter().enumerate() { if let Some(v) = v { for f in &mut f { bar(f, i, v, &[]); } } }
    let (mut lost, mut through) = (vec![], vec![]);
    for &i in order {
        let w = &g.ways[i];
        let [a, b] = l.ends(h, g, w);
        // (whoever is fetched back lies on the same belt, and it runs the other way)
        let back = if w.id == "hang.receive" { g.ways.iter().position(|q| q.id == "receive.hang").and_then(|j| there[j].clone()).map(|mut v| { v.reverse(); v }) } else { None };
        let mut near = Vec3::ZERO;
        let mut v = back.or_else(|| by_hand(h, &w.id, a, b));
        // round every machine, first of all; if there is no way like that, then without minding those who have the same mouth; and only then through one
        for soft in 0..2 {
            if v.is_none() { v = one(h, g, &mut f[soft], w, a, b, &there, &mut near); }
            if v.is_none() {
                let mut f = empty[soft].clone();
                for (j, q) in there.iter().enumerate() {
                    // (an empty frame waits for a gap between the others)
                    if w.id == "out.furnace" && g.ways[j].id.starts_with("fires") { continue; }
                    if let Some(q) = q { bar(&mut f, j, q, &[(w.from, a.0), (w.to, b.0)]); }
                }
                v = one(h, g, &mut f, w, a, b, &there, &mut near);
            }
            if v.is_some() { if soft == 1 { through.push(i); } break; }
        }
        match v {
            Some(v) => { for f in &mut f { bar(f, i, &v, &[]); } there[i] = Some(v); }
            None => lost.push((i, format!("there is no way for {} from {:.1} ({:.1}) to {:.1} ({:.1}): it got as far as {near:.1}", w.id, a.0, a.1, b.0, b.1))),
        }
    }
    (there, lost, through)
}
/// One of them.
#[allow(clippy::too_many_arguments)]
fn one(h: &House, g: &Graph, f: &mut lay::Field, w: &Stretch, a: (Vec3, Vec3), b: (Vec3, Vec3), there: &[Option<Vec<Vec3>>], near: &mut Vec3) -> Option<Vec<Vec3>> {
    if let Some((x, z)) = rope(h, &w.id) {
        // by the goods hoist: across to its rope, up or down along that, and across again
        let low = h.hall as f32 + 1.6;
        let up = b.0.y > a.0.y;
        let (y0, y1) = (if up { (a.0.y + 1.2).max(low) } else { a.0.y.max(low) }, if up { b.0.y } else { (b.0.y + 2.0).max(low) });
        let mut v = f.route(w.kind, a, (Vec3::new(x, y0, z), Vec3::ZERO), &[]).map_err(|e| *near = e).ok()?;
        match w.id.as_str() {
            // (to the yard: out through the roof, and over the Intake)
            "stacker.yard" => v.extend([Vec3::new(x, 13.0, z), Vec3::new(b.0.x, 13.0, z), b.0.with_y(13.0), b.0]),
            _ if m_store(g, w.to) => v.push(b.0),
            _ => v.extend(f.route(w.kind, (Vec3::new(x, y1, z), Vec3::ZERO), b, &[]).map_err(|e| *near = e).ok()?),
        }
        return Some(lay::plain(&v));
    }
    if w.id == "out.furnace" {
        // (the empty frame is hung on the rail again a little further on than where it was taken off, and goes home along that)
        let t = Track::new(there[g.ways.iter().position(|q| q.id == "fires.2")?].as_ref()?, 0.0, false);
        return [1.6f32, 2.4, 3.2, 4.4].into_iter().find_map(|s| {
            let mut v = f.route(w.kind, a, (t.at(s).0, Vec3::Y), &[]).map_err(|e| *near = e).ok()?;
            let n = ((t.long() - s) / 0.5).ceil() as i32;
            v.extend((1..=n).map(|i| t.at(s + (t.long() - s) * i as f32 / n as f32).0));
            Some(lay::plain(&v))
        });
    }
    if let Ok(v) = f.route(w.kind, a, b, &[]).map_err(|e| *near = e) { return Some(v); }
    // (chains that end in the same place may go the last of the way together)
    let End::Node(_) = w.to else { return None };
    let with: Vec<Track> = g.ways.iter().zip(there).filter(|(q, v)| q.to == w.to && q.kind == w.kind && v.is_some()).map(|(q, v)| Track::new(v.as_ref().unwrap(), if q.id.starts_with("ring") { 0.0 } else { round_of(q.kind) }, false)).collect();
    with.iter().find_map(|t| [2.0f32, 3.5, 5.0, 7.0].into_iter().filter(|q| *q < t.long() - 1.0).find_map(|q| {
        let s = t.long() - q;
        let mut v = f.route(w.kind, a, t.at(s), &[]).ok()?;
        let n = (q / 0.5).ceil() as i32;
        v.extend((1..=n).map(|i| t.at(s + q * i as f32 / n as f32).0));
        Some(lay::plain(&v))
    }))
}
fn m_store(g: &Graph, e: End) -> bool {
    matches!(e, End::At(s) if g.posts[s as usize].id == "store")
}
/// First come those on foot. From either stair to the desk of every machine, and to where one looks at it from, on every floor, round whatever is solid: every square they step on (its floor, and
/// the square), before anything is laid across it.
pub(super) fn on_foot(h: &House, c: &Canvas, l: &Layout) -> Vec<(i32, i32, i32)> {
    use crate::world::block::{stand_height, DIR};
    let made: Vec<[f32; 6]> = l.machines.iter().filter_map(|m| station::by_id(m.make).map(|k| (m, k.bones(&m.spec)))).flat_map(|(m, r)| r.solid.iter().map(|b| boxed(&m.at, b)).collect::<Vec<_>>()).collect();
    let mut out = FxHashSet::default();
    for f in h.decks.iter().chain(h.hung).chain([&h.hall]) {
        let open = |x: i32, z: i32| {
            let (fx, fz, y) = (x as f32 + 0.5, z as f32 + 0.5, *f as f32 + 1.0);
            x > 0 && z > 0 && x < h.w - 1 && z < h.d - 1 && stand_height(c.get(x, *f, z)).is_some_and(|v| v > 0.9) && (1..=3).all(|q| { let s = c.get(x, *f + q, z); s == KEEP || passable(s) })
                && !made.iter().any(|b| b[0] < fx + 0.4 && b[3] > fx - 0.4 && b[2] < fz + 0.4 && b[5] > fz - 0.4 && b[1] < y + 2.9 && b[4] > y + 0.2)
        };
        let goals: Vec<(i32, i32)> = l.machines.iter().filter(|m| !m.make.is_empty() && (m.floor as i32 - *f).abs() <= 1).flat_map(|m| [m.hand(), m.watch()]).map(|p| (p.x.floor() as i32, p.z.floor() as i32)).chain(h.cage().filter(|c| c.2.contains(f)).map(|((x0, z0, _, _), out, _)| (x0 + DIR[out].0, z0 + DIR[out].1))).collect();
        for s in 0..2 {
            let Some((_, x, z)) = super::landings(h, s).into_iter().find(|d| d.0 == *f) else { continue };
            // (one keeps a step away from walls and edges where one can)
            let dear = |x: i32, z: i32| 10 + 4 * DIR.iter().filter(|(a, b)| !open(x + a, z + b)).count() as u32;
            let mut best: rustc_hash::FxHashMap<(i32, i32), (u32, (i32, i32))> = Default::default();
            let mut heap = std::collections::BinaryHeap::new();
            for z in z { best.insert((x, z), (0, (x, z))); heap.push(std::cmp::Reverse((0u32, x, z))); }
            while let Some(std::cmp::Reverse((d, x, z))) = heap.pop() {
                if best[&(x, z)].0 < d { continue; }
                for (a, b) in DIR {
                    let n = (x + a, z + b);
                    if !open(n.0, n.1) { continue; }
                    let e = d + dear(n.0, n.1);
                    if best.get(&n).is_none_or(|q| q.0 > e) { best.insert(n, (e, (x, z))); heap.push(std::cmp::Reverse((e, n.0, n.1))); }
                }
            }
            for g in &goals {
                // (or as near to it as one gets)
                let Some(mut at) = (-1..=1).flat_map(|a| (-1..=1).map(move |b| (g.0 + a, g.1 + b))).filter(|q| best.contains_key(q)).min_by_key(|q| ((q.0 - g.0).abs() + (q.1 - g.1).abs(), best[q].0)) else { continue };
                loop { out.insert((at.0, *f, at.1)); let to = best[&at].1; if to == at { break; } at = to; }
            }
        }
    }
    let mut v: Vec<_> = out.into_iter().collect();
    v.sort_unstable();
    v
}
/// How dear every place in the building is to somebody who wants to get a belt through.
/// The house as a way sees it that has to be laid. `hard`: nothing goes through a machine that belongs to somebody else; if there is no way at all like that, through it, but only if it is much the shorter way.
fn field(h: &House, c: &Canvas, l: &Layout, hard: bool) -> lay::Field {
    let (w, d) = (h.w as f32, h.d as f32);
    let low = h.hall as f32;
    let mut f = lay::Field::new(Vec3::new(0.0, low - 2.0, 0.0), Vec3::new(w, 9.0, d));
    // ---- what stands there
    for y in h.hall - 2..9 { for z in 0..h.d { for x in 0..h.w {
        let s = c.get(x, y, z);
        let (a, b) = (Vec3::new(x as f32, y as f32, z as f32), Vec3::new(x as f32 + 1.0, y as f32 + 1.0, z as f32 + 1.0));
        let out = x < 1 || z < 1 || x > h.w - 2 || z > h.d - 2;
        if out || y <= h.hall && s != AIR { f.rock(a, b); continue; }
        if s == KEEP || passable(s) { continue; }
        let mut bx = vec![];
        boxes(s, 0, &mut bx);
        for q in bx { f.wall(a + Vec3::new(q[0], q[1], q[2]), a + Vec3::new(q[3], q[4], q[5]).max(Vec3::new(q[0], q[1], q[2]) + 0.3)); }
    } } }
    // (where people walk nothing goes by at the height of a knee, if it can go over their heads or under their feet)
    for y in h.decks.iter().chain(h.hung).chain([&h.hall]).map(|y| *y as f32 + 1.0) { f.dear(Vec3::new(1.0, y, 1.0), Vec3::new(w - 1.0, y + 2.4, d - 1.0), 2.2); }
    // (and right along the rock nobody goes who can go elsewhere: whatever is on a belt is wider than the belt)
    for (x0, z0, x1, z1) in [(1.0, 1.0, 1.5, d - 1.0), (w - 1.5, 1.0, w - 1.0, d - 1.0), (1.0, 1.0, w - 1.0, 1.5), (1.0, d - 1.5, w - 1.0, d - 1.0)] { f.dear(Vec3::new(x0, low, z0), Vec3::new(x1, 0.0, z1), 7.0); }
    let bar = |f: &mut lay::Field, r: [f32; 4], y0: f32, y1: f32| f.bar(Vec3::new(r[0], y0, r[1]), Vec3::new(r[2], y1, r[3]));
    for q in &c.props {
        let b = crate::life::space::prop_box(q);
        // (and the floor under it)
        f.bar(Vec3::new(b[0], b[1] - 1.0, b[2]), Vec3::new(b[3], b[4], b[5]));
    }
    // stairs, the stack, the columns, the rooms people are let into
    for (r, _) in h.stairs { f.rock(Vec3::new(r.0 as f32 - 1.0, low, r.1 as f32 - 1.0), Vec3::new(r.2 as f32 + 2.0, 0.9, r.3 as f32 + 2.0)); bar(&mut f, [r.0 as f32 - 1.0, r.1 as f32 - 1.0, r.2 as f32 + 2.0, r.3 as f32 + 2.0], low, 9.0); }
    // (the cage has a well of its own, and before its door there is room for somebody)
    if let Some(((x0, z0, x1, z1), out, stops)) = h.cage() {
        f.rock(Vec3::new(x0 as f32, low, z0 as f32), Vec3::new(x1 as f32 + 1.0, stops[0] as f32 + 8.0, z1 as f32 + 1.0));
        let before = way(out) * 1.4;
        for y in stops { f.bar(Vec3::new(x0 as f32, *y as f32 + 0.6, z0 as f32) + before, Vec3::new(x1 as f32 + 1.0, *y as f32 + 4.2, z1 as f32 + 1.0) + before); }
    }
    let (cx, cz, r) = h.fire;
    for i in 0..12 { let q = -r + (i as f32 + 0.5) * r / 6.0; let e = (r * r - q * q).max(0.0).sqrt(); bar(&mut f, [cx - e - 0.5, cz + q - r / 12.0 - 0.3, cx + e + 0.5, cz + q + r / 12.0 + 0.3], *h.decks.last().unwrap() as f32 - 5.0, 9.0); }
    let s = h.sh;
    for (x, z) in [(s.0, s.1), (s.2, s.1), (s.2, s.3), (s.0, s.3)] { f.rock(Vec3::new(x as f32, low, z as f32), Vec3::new(x as f32 + 1.0, 9.0, z as f32 + 1.0)); }
    let up = if h.kuro { [6.0, 2.0, 27.0, 13.0] } else { [8.0, 2.0, 33.0, 13.0] };
    bar(&mut f, [up[0], up[1], up[2], if h.kuro { 8.0 } else { 8.0 }], 0.9, 9.0);
    // (the back of the shop is open to whatever comes up out of the floor behind it)
    bar(&mut f, [up[0], up[1], if h.kuro { 18.0 } else { 21.0 }, 9.0], 0.9, 9.0);
    // (nothing goes out into the yard that has no business there: through the wall comes daylight)
    f.bar(Vec3::new(0.0, 0.9, 0.0), Vec3::new(h.hut.0 as f32 + 1.4, 9.0, d));
    let (hx0, hz0, hx1, hz1) = h.hoist;
    f.unbar(Vec3::new(hx0 as f32, low + 1.0, hz0 as f32), Vec3::new(hx1 as f32 + 1.0, 3.0, hz1 as f32 + 1.0));
    f.dear(Vec3::new(hx0 as f32, low + 1.0, hz0 as f32), Vec3::new(hx1 as f32 + 1.0, 3.0, hz1 as f32 + 1.0), 0.8);
    let r = h.riser;
    f.dear(Vec3::new(r.0 as f32, low + 1.0, r.1 as f32), Vec3::new(r.2 as f32 + 1.0, 0.0, r.3 as f32 + 1.0), 0.8);
    // ---- the galleries: along the rail everybody has to get round, and what goes over their heads goes over the heads of the tallest
    let ways: [[f32; 4]; 4] = if h.kuro { [[7.0, 8.4, 8.9, 25.2], [7.0, 8.2, 20.0, 10.0], [18.1, 8.2, 20.0, 25.2], [7.0, 23.1, 20.0, 25.2]] } else { [[8.6, 9.3, 10.9, 28.2], [8.6, 9.3, 25.6, 11.0], [23.6, 9.3, 25.6, 28.2], [8.6, 26.2, 25.6, 28.2]] };
    // (nor is there a hole in the floor there)
    let street: &[[f32; 4]] = if h.kuro { &[[7.0, 9.1, 18.0, 12.0], [7.6, 9.1, 9.0, 25.0], [7.0, 22.9, 20.0, 25.0], [18.0, 13.0, 20.0, 25.0]] } else { &[[8.6, 10.2, 21.0, 13.0], [13.8, 9.0, 21.0, 13.0], [8.6, 10.2, 11.0, 28.0], [8.6, 26.0, 25.6, 28.0], [22.0, 13.0, 24.4, 28.0]] };
    for (i, y) in h.decks.iter().enumerate().map(|(i, y)| (i, *y as f32 + 1.0)) {
        // (but that the lower ring goes round in the floor)
        let ring = i + 1 == h.decks.len();
        for r in if i == 0 { street } else { &ways[..] } { bar(&mut f, *r, if ring { y } else { y - 1.0 }, y + 2.6); }
        // and before every machine there is somebody
        if i > 0 { for b in h.bays { let (dx, dz) = (way(b.dir).x, way(b.dir).z); let q = Vec3::new(b.mid.0 + dx * 3.2, y, b.mid.1 + dz * 3.2); let e = Vec3::new(1.0 + 2.6 * dz.abs(), 0.0, 1.0 + 2.6 * dx.abs()); f.dear(q - e, q + e + Vec3::Y * 2.6, 6.0); } }
    }
    if h.kuro { for r in [[4.0, 1.0, 8.0, 11.0], [6.2, 11.0, 8.0, 18.0], [21.0, 23.0, 23.0, 28.0]] { bar(&mut f, r, -35.0, -31.4); } }
    let deck = h.breaking() as f32 + 1.0;
    for r in if h.kuro { [[6.4, 11.0, 8.8, 22.0], [5.0, 8.0, 21.0, 10.4], [18.2, 8.0, 20.4, 22.0], [4.0, 1.0, 5.6, 11.0]] } else { [[8.0, 11.0, 10.8, 26.0], [5.0, 9.4, 25.0, 12.0], [22.2, 11.0, 25.6, 19.0], [4.0, 1.0, 6.0, 12.0]] } { bar(&mut f, r, deck - 1.0, deck + 2.6); }
    for (x, y, z) in on_foot(h, c, l) { bar(&mut f, [x as f32, z as f32, x as f32 + 1.0, z as f32 + 1.0], y as f32 + 1.0, y as f32 + 3.3); }
    // ---- the machines: what they are made of, and where a dock lets somebody down
    for m in &l.machines {
        let Some(k) = station::by_id(m.make) else { continue };
        let r = k.bones(&m.spec);
        let fr = r.solve(&r.still(), &[]);
        for q in &r.lumps {
            let t = m.at * fr.bones[q.bone as usize];
            let v: Vec<Vec3> = (0..8).map(|i| t.transform_point3(Vec3::new(if i & 1 == 0 { q.lo.x } else { q.hi.x }, if i & 2 == 0 { q.lo.y } else { q.hi.y }, if i & 4 == 0 { q.lo.z } else { q.hi.z }))).collect();
            let (a, b) = v.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
            // (through somebody else's machine only if there is nothing else for it. What is no thicker than an arm gives way)
            let q = b - a;
            if q.x.max(q.y).max(q.z) < 0.35 || [q.x, q.y, q.z].iter().filter(|v| **v < 0.16).count() > 1 { continue; }
            let e = Vec3::new(0.4, 0.3, 0.4);
            // (nor through the floor right under its feet)
            let foot = if (a.y - m.at.translation.y).abs() < 0.35 { 1.1 } else { 0.0 };
            // (past it by a hand's breadth is far enough)
            let (mid, half) = ((a + b) * 0.5, ((b - a) * 0.5 - 0.24).max(Vec3::splat(0.26)));
            // (a sheet of plate is only dear: it can be cut)
            if hard && q.min_element() > 0.24 { f.bar(mid - half - Vec3::Y * foot, mid + half); } else { f.dearer(a - e - Vec3::Y * foot, b + e, 25.0); }
        }
        if m.places.iter().any(|p| p.0 == "dock") {
            for (a, b) in [([-0.9, 0.6, -1.6], [0.9, 5.9, 0.1]), ([-3.4, 2.3, -3.6], [3.4, 5.6, 0.1])] {
                let (p, q) = (m.spot(a), m.spot(b));
                f.bar(p.min(q), p.max(q));
            }
        }
    }
    f
}
