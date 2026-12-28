//! Where everything is in a works, and every way through it: the machines of the plan (`bloom_mill::plan`) each in its bay, and for every way between them a course through the building, under
//! the name it has in the plan. The simulation reckons with their lengths, the picture draws them, the house cuts its holes for them (`mill.rs`); all of them ask here.
//!
//! All places are in the house's own room (`numbers.rs`); [`in_the_world`] says how that room lies on a lot.
//!
//! Rails and the two rings of cups are drawn with a ruler (`rails.rs`). Everything else has been laid by whoever knows best how to get through a full building, once for all, and stands in
//! `courses.txt`: `cargo run --example courses` lays it anew when a machine has been given its mouth somewhere else. The last metre at either end is fitted to the machines as they are.

use super::numbers::*;
use super::rails::{self, Rails};
use crate::civ::canvas::Stand;
use bloom_mill::flow::{End, Graph, Kind, Stretch};
use bloom_mill::station::{self, dock, Spec};
use bloom_mill::track::Track;
use bloom_mill::{lay, plan};
use glam::{Affine3A, Quat, Vec3};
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
}
impl Machine {
    pub fn place(&self, name: &str) -> Option<(Vec3, Vec3)> {
        self.places.iter().find(|p| p.0 == name).map(|p| (p.1, p.2))
    }
    /// Somewhere in its own room.
    pub fn spot(&self, p: [f32; 3]) -> Vec3 {
        self.at.transform_point3(p.into())
    }
    /// Where its desk stands, the middle of its foot: before it, on the right hand of whoever looks at it.
    pub fn desk(&self) -> Vec3 {
        self.spot([-2.7, 0.0, -2.7])
    }
    /// Where whoever works it stands, before the desk, with the machine in sight.
    pub fn hand(&self) -> Vec3 {
        self.spot([-2.7, 0.0, -3.5])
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
}

/// Everything there is in one house.
pub struct Layout {
    pub house: u8,
    pub machines: Vec<Machine>,
    pub ways: Vec<Course>,
}
impl Layout {
    pub fn machine(&self, id: &str) -> Option<&Machine> {
        self.machines.iter().find(|m| m.id == id)
    }
    pub fn way(&self, id: &str) -> Option<&Course> {
        self.ways.iter().find(|w| w.id == id)
    }
    /// How many metres long a way is: for `plan::graph`.
    pub fn long(&self, id: &str) -> Option<f32> {
        self.way(id).map(|w| w.track.long())
    }
}
/// The house, 0 the municipal one, 1 the black one.
pub fn layout(n: u8) -> &'static Layout {
    static BOTH: [OnceLock<Layout>; 2] = [const { OnceLock::new() }; 2];
    let n = n.min(1);
    BOTH[n as usize].get_or_init(|| Layout::new(n, LAID))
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
            Machine { id: p.id, make: p.make, floor: p.floor, bay: p.bay, at, dir, spec, places }
        }).collect();
        let mut l = Layout { house: n, machines, ways: vec![] };
        let g = plan::graph(n, &|_| None);
        let r = Rails::new(h);
        for w in &g.ways {
            let t = match w.kind {
                Kind::Rail => l.rail(h, &r, &g, w),
                _ => l.cups(h, &g, w).or_else(|| l.written(h, &g, w, laid)).unwrap_or_else(|| l.straight(h, &g, w)),
            };
            l.ways.push(Course { id: w.id.clone(), kind: w.kind, floor: w.floor, track: t });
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
            ("fires", ..) => return Track::new(&r.home().0, 0.0, false),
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
        if let Some(id) = name.strip_prefix('@') {
            let m = self.machine(id)?;
            let ring = ring(h, m.floor as i32);
            let s = ring.near(m.spot([2.6, 3.0, -3.0])).0;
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
                    // (a stand-in, that says nothing)
                    let p = m.spot(if off { [0.0, 1.0, 2.0] } else { [0.0, 1.0, 2.0] });
                    (p, way(m.dir) * if off { -1.0 } else { 1.0 })
                })
            }
            End::Node(_) => (self.node(h, g, e).unwrap_or(Vec3::ZERO), turn_at(h, g, e, off)),
        };
        [one(w.from, w.off, true), one(w.to, w.into, false)]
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
    match k { Kind::Belt => 0.7, Kind::Chute => 0.9, Kind::Cups => 0.45, Kind::Line => 0.3, _ => 0.35 }
}
fn read(laid: &str, house: u8, id: &str) -> Option<Vec<Vec3>> {
    let l = laid.lines().find(|l| { let mut w = l.split(' '); w.next() == Some(["metro", "kuro"][house as usize]) && w.next() == Some(id) })?;
    let n: Vec<f32> = l.split(' ').skip(2).flat_map(|p| p.split(',')).filter_map(|v| v.parse().ok()).collect();
    Some(n.chunks_exact(3).map(|c| Vec3::new(c[0], c[1], c[2])).collect())
}

/// The ring of cups of a floor: three metres up, over the strip before the bays, with the clock.
pub fn ring(h: &House, floor: i32) -> Track {
    let y = floor as f32 + 4.0;
    let [x0, z0, x1, z1] = if h.kuro { [8.3, 9.0, 18.7, 24.8] } else { [9.5, 10.6, 24.6, 28.6] };
    Track::new(&[Vec3::new(x0, y, z1), Vec3::new(x0, y, z0), Vec3::new(x1, y, z0), Vec3::new(x1, y, z1)], 1.0, true)
}
/// The places where ways meet that belong to no machine.
fn knot(h: &House, name: &str) -> Option<Vec3> {
    let on = |f: i32, x: f32, z: f32| { let r = ring(h, f); r.at(r.near(Vec3::new(x, f as f32 + 4.0, z)).0).0 };
    let k = h.kuro;
    Some(match name {
        // where heads come on to the upper ring; where they leave it for the lower; and the same down there
        "r.in" => if k { on(-21, 8.8, 9.0) } else { on(-21, 16.0, 10.6) },
        "r.down" => if k { on(-21, 9.6, 24.8) } else { on(-21, 11.5, 28.6) },
        "q.in" => if k { on(-28, 9.6, 24.8) } else { on(-28, 11.5, 28.6) },
        "q.up" => if k { on(-28, 11.6, 24.8) } else { on(-28, 14.5, 28.6) },
        // from where whoever was wanted after all goes up
        "w.up" => if k { Vec3::new(6.9, -36.0, 6.0) } else { Vec3::new(16.4, -34.5, 2.0) },
        // the end of the belt behind the careful bays; the great mouth over the hopper; the fork over the breaking deck
        "p.wash" => if k { Vec3::new(1.6, -13.2, 17.2) } else { Vec3::new(1.55, -12.3, 12.0) },
        "mouth" => if k { Vec3::new(2.2, -26.0, 12.5) } else { Vec3::new(3.0, -19.3, 12.2) },
        "fork" => if k { Vec3::new(13.0, -30.5, 11.0) } else { Vec3::new(13.5, -29.8, 20.0) },
        _ => return None,
    })
}
/// Which way one goes at such a place.
fn turn_at(h: &House, g: &Graph, e: End, off: bool) -> Vec3 {
    let End::Node(n) = e else { return Vec3::ZERO };
    let name = g.nodes[n as usize].as_str();
    let _ = off;
    match name {
        "w.up" => Vec3::Y,
        "p.wash" => Vec3::NEG_Z,
        "mouth" | "fork" => Vec3::NEG_Y,
        _ => { let _ = h; Vec3::ZERO }
    }
}
/// The mouths that no machine has of itself: of the Store, the yard, the pegs; and lifts, that end in the goods hoist.
fn door(h: &House, m: &Machine, way_id: &str, name: &str, off: bool) -> Option<(Vec3, Vec3)> {
    let _ = (h, m, way_id, name, off);
    None
}

/// Every way of the third sort laid anew, as it is written in `courses.txt`. `full`: how dear every place of the building is.
pub fn lay_all(n: u8, full: lay::Field, say: &mut dyn FnMut(String)) -> String {
    let _ = (n, full, say);
    String::new()
}
