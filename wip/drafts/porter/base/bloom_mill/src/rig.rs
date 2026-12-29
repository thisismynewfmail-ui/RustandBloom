//! A machine as it moves: its parts, what follows from what, and one mesh with one painting for all of it.
//!
//! A [`Rig`] never changes. Where its parts are at some moment is worked out from a [`Pose`] (what the choreography in `score.rs` or an idle
//! habit wants) and from whoever is in the machine ([`Body`]): [`Rig::solve`]. Parts are told how far they have slid and turned from
//! where they rest; arms are told where their tool ought to be, and find out for themselves how to get it there; hoses, chains and
//! rams are told nothing and follow.

use crate::body::{Body, J};
use crate::dice::Stirs;
use crate::kit::{across, Bench, Bone, Face, Id, Lamp, Lump, Socket, BASE, TEXEL};
use crate::paint::{Rgba, Tile, HOLE};
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};

/// A place that may itself be moving.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    /// in the room the machine stands in
    At(Vec3),
    /// on one of its parts
    On(Id, Vec3),
    /// on whoever is in it, measured from a joint of theirs in their own directions: x to their left hand, y up along them, z behind them
    Limb(J, Vec3),
    /// the same for the second, the third ..
    Of(u8, J, Vec3),
    /// on a loose thing that it handles
    Thing(u8, Vec3),
    /// where a thing was before it was last taken up
    Was(u8, Vec3),
}
impl Spot {
    pub fn at(p: [f32; 3]) -> Spot {
        Spot::At(p.into())
    }
    pub fn on(b: Id, p: [f32; 3]) -> Spot {
        Spot::On(b, p.into())
    }
    pub fn limb(j: J, p: [f32; 3]) -> Spot {
        Spot::Limb(j, p.into())
    }
    pub fn thing(i: u8) -> Spot {
        Spot::Thing(i, Vec3::ZERO)
    }
    /// The same place, a little off it.
    pub fn off(self, d: [f32; 3]) -> Spot {
        let d = Vec3::from(d);
        match self {
            Spot::At(p) => Spot::At(p + d),
            Spot::On(b, p) => Spot::On(b, p + d),
            Spot::Limb(j, p) => Spot::Limb(j, p + d),
            Spot::Of(i, j, p) => Spot::Of(i, j, p + d),
            Spot::Thing(i, p) => Spot::Thing(i, p + d),
            Spot::Was(i, p) => Spot::Was(i, p + d),
        }
    }
}
/// The way a tool points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Dir(Vec3),
    /// at something
    To(Spot),
    /// as a part of the machine has it
    With(Id, Vec3),
    /// in the directions of whoever is in it, at a joint
    Body(J, Vec3),
}
impl Way {
    pub const DOWN: Way = Way::Dir(Vec3::NEG_Y);
    pub const UP: Way = Way::Dir(Vec3::Y);
    pub fn dir(p: [f32; 3]) -> Way {
        Way::Dir(p.into())
    }
}

/// A hose, a chain, a cable between two places.
#[derive(Clone, Debug)]
pub struct Cord {
    pub links: Vec<Id>,
    /// where it is fastened, and which way it leaves there
    pub a: (Id, Vec3, Vec3),
    pub b: (Id, Vec3, Vec3),
    pub long: f32,
    /// 0 lies straight between its ends .. 1 goes a good way out before it bends
    pub stiff: f32,
    /// how much it hangs through
    pub hang: f32,
    /// every other link a quarter turn on: a chain
    pub chain: bool,
    /// how much it trembles while the machine runs, in metres
    pub live: f32,
}
#[derive(Clone, Debug)]
pub enum Join {
    Cord(Cord),
    /// A ram: its barrel is fastened at one place, its rod at another, and they always lie in one line. Both are made along +y from there.
    Ram { barrel: Id, rod: Id, a: (Id, Vec3), b: (Id, Vec3) },
}

/// An arm that finds its own way: it turns on its foot, and bends at a shoulder and an elbow; the tool hangs at its wrist on a ball.
/// Upper arm and forearm are made along +y from their joints, the tool along -y from the wrist, its front at -z.
#[derive(Clone, Debug)]
pub struct Arm {
    pub name: String,
    pub foot: Id,
    pub upper: Id,
    pub fore: Id,
    pub wrist: Id,
    pub tool: Id,
    /// how high above its foot the shoulder is, and how far in front
    pub lift: f32,
    pub lead: f32,
    pub l1: f32,
    pub l2: f32,
    /// from the wrist to the business end
    pub l3: f32,
    /// 1 its elbow is up, -1 down
    pub bend: f32,
    /// its tool's fingers, and how far each opens (degrees about its own x, metres along its own z)
    pub fingers: Vec<(Id, f32, f32)>,
    /// where its tool is when it has nothing to do, on whatever carries its foot, and the way it points there
    pub home: (Vec3, Vec3),
    /// 2 for something without an elbow that bends all along: the tool simply is where it ought to be, and a cord makes the arm
    pub free: bool,
}

/// What an arm wants just now.
#[derive(Clone, Copy, Debug)]
pub struct Reach {
    pub from: Spot,
    pub to: Spot,
    pub mix: f32,
    /// how far it swings out on the way
    pub arc: Vec3,
    pub way: (Way, Way, f32),
    /// degrees round the way it points
    pub roll: f32,
    /// 0 shut .. 1 open
    pub open: f32,
    pub shake: Vec3,
}

/// Where a thing is: on its way from one place to another.
#[derive(Clone, Copy, Debug)]
pub struct Rests {
    pub from: (Spot, Quat),
    pub to: (Spot, Quat),
    pub mix: f32,
    pub arc: Vec3,
    /// how much of its size it has
    pub grow: f32,
}

/// A part that goes by where somebody is, or something: it turns about its own upright axis until its front (-z) looks there, or leans out over it (about x, its head
/// towards its front), the more the nearer before it that place is. Laid over whatever else moves it.
#[derive(Clone, Copy, Debug)]
pub struct Heeds {
    pub bone: Id,
    pub from: Spot,
    pub to: Spot,
    pub mix: f32,
    /// so many degrees at most, to either side; and so many when that place is straight before it
    pub turns: f32,
    pub leans: f32,
    /// how much it minds, 0 .. 1
    pub much: f32,
}

/// What is said of a hose or a chain just now. Whoever says nothing has it as it was made.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Slack {
    /// how much of it there is between its ends, in metres; the rest is wound up at the first of them (a drum), and comes out link by link. 0: it is tight.
    /// `None`: all of it
    pub long: Option<f32>,
    /// how far it rattles, metres
    pub live: f32,
    /// a wave runs along it: where it is, 0 the first end .. 1 the other, and how high it is, metres
    pub wave: [f32; 2],
}

/// What somebody wants of every part.
#[derive(Clone, Debug)]
pub struct Pose {
    pub slide: Vec<Vec3>,
    pub turn: Vec<Quat>,
    pub grow: Vec<Vec3>,
    /// 0 cold .. 1 white hot
    pub heat: Vec<f32>,
    /// how brightly its lamps burn
    pub lamp: Vec<f32>,
    pub reach: Vec<Option<Reach>>,
    /// what the habit wanted of an arm, and how much of that is still in it: while a score begins, and as it ends
    pub was: Vec<Option<(Reach, f32)>>,
    /// parts that are on nothing just now, or on somebody: where. (Measured as things are; what they ride on has to be made before them.)
    pub rides: Vec<(Id, Rests)>,
    /// where such a part was by itself before it was told that, and how much of it is left, 1 .. 0: as `was` for arms
    pub rode: Vec<(Id, Rests, f32)>,
    /// one for each of `Rig::joins`
    pub cords: Vec<Slack>,
    pub things: Vec<Rests>,
    pub heeds: Vec<Heeds>,
    /// how fast it is running (0..1), for whatever trembles; and its clock
    pub rate: f32,
    pub now: f32,
    /// what it is doing of its own accord, by the number of the act, and how far into it: so that that can be heard as well (`station::idle::act`, `heard`)
    pub says: Vec<(u64, f32)>,
}
impl Pose {
    pub fn slide(&mut self, b: Id, by: Vec3) {
        self.slide[b as usize] += by;
    }
    /// Turned about an axis, so many degrees more.
    pub fn turn(&mut self, b: Id, axis: Vec3, deg: f32) {
        let q = &mut self.turn[b as usize];
        *q = Quat::from_axis_angle(axis.normalize_or(Vec3::Y), deg.to_radians()) * *q;
    }
    pub fn heat(&mut self, b: Id, v: f32) {
        self.heat[b as usize] = self.heat[b as usize].max(v);
    }
}

/// Where everything is.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub bones: Vec<Affine3A>,
    pub things: Vec<Affine3A>,
    /// how far each arm's tool has stayed from where it was wanted
    pub short: Vec<f32>,
    /// how far each hose went out at its ends to be as long as it is: the next time one begins there
    pub bows: Vec<f32>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Vert {
    pub p: Vec3,
    pub n: Vec3,
    /// shares of the whole painting
    pub uv: Vec2,
    pub bone: Id,
    pub polish: f32,
    /// laid over the paint: 255 leaves it as it is
    pub tint: [u8; 3],
    /// 1: it creeps (metal that has not set); 2: it runs
    pub mark: u8,
}
pub const CREEPS: u8 = 1;
/// It runs along its part's own -z, as far as the card is told in every picture (`ways.rs`): links of a chain, slats of a belt.
pub const RUNS: u8 = 2;

/// Where along a bend one looks how fast it runs, and what each look counts, to know how long it is (Gauss).
const LOOKS: [(f32, f32); 8] = [(0.019_855_07, 0.050_614_27), (0.101_666_76, 0.111_190_52), (0.237_233_8, 0.156_853_32), (0.408_282_68, 0.181_341_89), (0.591_717_3, 0.181_341_89), (0.762_766_2, 0.156_853_32), (0.898_333_25, 0.111_190_52), (0.980_144_9, 0.050_614_27)];

/// How a part is worked out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role { Plain, Foot(u8), OfArm, Free }

#[derive(Clone, Debug, Default)]
pub struct Rig {
    pub bones: Vec<Bone>,
    pub arms: Vec<Arm>,
    /// arms whose hand is turned by their own left and right, and not by where they look: for one whose shoulder sits on somebody's side, and that reaches down past them; and for a
    /// spine that hangs straight down
    pub sideways: Vec<usize>,
    /// Arms whose hands point anywhere, and may not turn over on the way: how they are turned is measured from having come there the shortest way from straight ahead.
    pub shortest: Vec<usize>,
    pub joins: Vec<Join>,
    pub sockets: Vec<Socket>,
    pub lamps: Vec<Lamp>,
    pub lumps: Vec<Lump>,
    pub w: i32,
    pub h: i32,
    pub px: Vec<Rgba>,
    pub verts: Vec<Vert>,
    pub idx: Vec<u32>,
    /// the same for whatever has holes in it: grates, netting
    pub open: Vec<u32>,
    /// what nobody walks through
    pub solid: Vec<[f32; 6]>,
    role: Vec<Role>,
    names: rustc_hash::FxHashMap<String, Id>,
    /// how many triangles it had when they were handed over
    drawn: usize,
}

impl Rig {
    /// What is still wanted of it when somebody else has been given all there is to be seen: its bones, arms, places, lamps and lumps. Its corners and its painting are gone: they are nearly all that
    /// it weighs, and nobody looks at them again.
    pub fn handed_over(mut self) -> Rig {
        self.drawn = self.triangles();
        (self.verts, self.idx, self.open, self.px) = Default::default();
        self
    }
    /// Nothing yet but a housing and a sheet to paint on: for whoever brings corners of their own.
    pub fn bare(w: i32, h: i32) -> Rig {
        Rig { bones: vec![Bone { name: "base".into(), on: BASE, rest: Affine3A::IDENTITY, free: false }], role: vec![Role::Plain], w, h, ..Default::default() }
    }
    /// The same so many times over, as one model with one painting: its parts come one set after the other. Every one of them stands by itself, so whoever poses it says of each
    /// where it is ([`Frame::bones`]); hoses, chains and arms are not taken along. (`ways.rs`: a hundred cups are one thing to draw.)
    pub fn many(&self, n: usize) -> Rig {
        let nb = self.bones.len();
        let mut out = Rig { w: self.w, h: self.h, px: self.px.clone(), ..Default::default() };
        for i in 0..n {
            let (b0, v0) = ((i * nb) as Id, out.verts.len() as u32);
            out.bones.extend(self.bones.iter().enumerate().map(|(k, b)| Bone { name: format!("{i}.{}", b.name), on: if k == 0 { BASE } else { b.on + b0 }, ..b.clone() }));
            out.role.extend(std::iter::repeat_n(Role::Plain, nb));
            out.verts.extend(self.verts.iter().map(|v| Vert { bone: v.bone + b0, ..*v }));
            out.idx.extend(self.idx.iter().map(|k| k + v0));
            out.open.extend(self.open.iter().map(|k| k + v0));
            out.lamps.extend(self.lamps.iter().map(|l| Lamp { bone: l.bone + b0, ..l.clone() }));
        }
        out
    }
    /// Another one beside it, and the two are one model: the parts of the other come after its own, and stand where they stood by themselves. (Its hoses, chains and arms are not taken along.)
    pub fn beside(mut self, o: &Rig) -> Rig {
        let (b0, v0) = (self.bones.len() as Id, self.verts.len() as u32);
        // (its painting goes under the first, on a line that is one in every smaller copy of it as well)
        let (w, y0) = (self.w.max(o.w), (self.h + 15) / 16 * 16);
        let h = y0 + o.h;
        let mut px = vec![HOLE; (w * h) as usize];
        for (r, y1) in [(&self, 0), (o, y0)] {
            for y in 0..r.h { px[((y1 + y) * w) as usize..][..r.w as usize].copy_from_slice(&r.px[(y * r.w) as usize..][..r.w as usize]); }
        }
        let on = |r: &Rig, y1: i32, uv: Vec2| Vec2::new(uv.x * r.w as f32 / w as f32, (uv.y * r.h as f32 + y1 as f32) / h as f32);
        let own: Vec<Vec2> = self.verts.iter().map(|v| on(&self, 0, v.uv)).collect();
        for (v, uv) in self.verts.iter_mut().zip(own) { v.uv = uv; }
        self.bones.extend(o.bones.iter().enumerate().map(|(k, b)| Bone { on: if k == 0 { BASE } else { b.on + b0 }, ..b.clone() }));
        self.role.extend(std::iter::repeat_n(Role::Plain, o.bones.len()));
        self.verts.extend(o.verts.iter().map(|v| Vert { bone: v.bone + b0, uv: on(o, y0, v.uv), ..*v }));
        self.idx.extend(o.idx.iter().map(|k| k + v0));
        self.open.extend(o.open.iter().map(|k| k + v0));
        self.lamps.extend(o.lamps.iter().map(|l| Lamp { bone: l.bone + b0, ..*l }));
        (self.w, self.h, self.px) = (w, h, px);
        self
    }
    pub fn of(b: Bench) -> Rig {
        let mut faces = b.faces;
        part_planes(&mut faces);
        let (w, h, place) = pack(&b.tiles);
        let mut px = vec![HOLE; (w * h) as usize];
        for (t, (x, y)) in b.tiles.iter().zip(&place) {
            for v in -1..=t.h {
                for u in -1..=t.w {
                    px[((y + v) * w + x + u) as usize] = t.get(u, v);
                }
            }
        }
        let size = Vec2::new(w as f32, h as f32);
        let mut order: Vec<usize> = (0..faces.len()).collect();
        order.sort_by_key(|i| faces[*i].bone);
        let (mut verts, mut idx, mut open) = (Vec::with_capacity(faces.len() * 4), Vec::with_capacity(faces.len() * 6), vec![]);
        let pierced: Vec<bool> = b.tiles.iter().map(|t| t.pierced()).collect();
        for f in order.iter().map(|i| &faces[*i]) {
            let (x, y) = place[f.tile as usize];
            let t = &b.tiles[f.tile as usize];
            let uv = f.uv.map(|q| (Vec2::new(x as f32, y as f32) + q.clamp(Vec2::splat(0.02), Vec2::new(t.w as f32 - 0.02, t.h as f32 - 0.02))) / size);
            let ccw = (f.p[1] - f.p[0]).cross(f.p[2] - f.p[0]).dot(f.n) + (f.p[2] - f.p[0]).cross(f.p[3] - f.p[0]).dot(f.n) > 0.0;
            for (flip, n) in [(false, f.n), (true, -f.n)] {
                if flip && !f.two {
                    continue;
                }
                let i = verts.len() as u32;
                let three = f.p[2].distance_squared(f.p[3]) < 1e-9;
                for k in 0..4 {
                    verts.push(Vert { p: f.p[k], n, uv: uv[k], bone: f.bone, polish: t.stuff.polish, tint: [255; 3], mark: if t.stuff.weave.creeps() { CREEPS } else { 0 } });
                }
                let q: [u32; 6] = if ccw != flip { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] };
                let to = if pierced[f.tile as usize] { &mut open } else { &mut idx };
                to.extend(q.iter().take(if three { 3 } else { 6 }).map(|q| q + i));
            }
        }
        let role = (0..b.bones.len()).map(|i| {
            if b.bones[i].free { return Role::Free; }
            if let Some(k) = b.arms.iter().position(|a| a.foot as usize == i) { return Role::Foot(k as u8); }
            if b.arms.iter().any(|a| [a.upper, a.fore, a.wrist, a.tool].contains(&(i as Id)) || a.fingers.iter().any(|f| f.0 as usize == i)) { return Role::OfArm; }
            Role::Plain
        }).collect();
        // (the first of a name is meant, if there are two)
        let mut names = rustc_hash::FxHashMap::default();
        for (i, q) in b.bones.iter().enumerate() { names.entry(q.name.clone()).or_insert(i as Id); }
        Rig { names, bones: b.bones, arms: b.arms, sideways: b.sideways, shortest: b.shortest, joins: b.joins, sockets: b.sockets, lamps: b.lamps, lumps: b.lumps, w, h, px, verts, idx, open, solid: b.solid, role, drawn: 0 }
    }

    /// A part by its name.
    pub fn bone(&self, name: &str) -> Id {
        *self.names.get(name).unwrap_or_else(|| panic!("no part is called {name:?}"))
    }
    /// The same, for one that not every variant has.
    pub fn has(&self, name: &str) -> Option<Id> {
        self.names.get(name).copied()
    }
    /// Which of the hoses and chains is called that (`Pose::cords`).
    pub fn cord(&self, name: &str) -> usize {
        let first = self.bone(&format!("{name}.0"));
        self.joins.iter().position(|j| matches!(j, Join::Cord(c) if c.links.first() == Some(&first))).unwrap_or_else(|| panic!("no hose or chain is called {name:?}"))
    }
    pub fn arm(&self, name: &str) -> usize {
        self.arms.iter().position(|a| a.name == name).unwrap_or_else(|| panic!("no arm is called {name:?}"))
    }
    pub fn socket(&self, name: &str) -> &Socket {
        self.sockets.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("no place is called {name:?}"))
    }
    /// Such a place as something to reach for.
    pub fn at(&self, name: &str) -> Spot {
        let s = self.socket(name);
        Spot::On(s.bone, s.at)
    }

    pub fn still(&self) -> Pose {
        let n = self.bones.len();
        Pose { slide: vec![Vec3::ZERO; n], turn: vec![Quat::IDENTITY; n], grow: vec![Vec3::ONE; n], heat: vec![0.0; n], lamp: vec![1.0; self.lamps.len()], reach: vec![None; self.arms.len()], was: vec![None; self.arms.len()], rides: vec![], rode: vec![], cords: vec![Slack::default(); self.joins.len()], things: vec![], heeds: vec![], rate: 0.0, now: 0.0, says: vec![] }
    }

    /// The same, over what was wanted a moment ago: for whoever asks every frame.
    pub fn still_into(&self, p: &mut Pose) {
        fn all<T: Clone>(v: &mut Vec<T>, n: usize, q: T) { v.clear(); v.resize(n, q); }
        let n = self.bones.len();
        // (named one by one, so that nothing that is added to a pose can be forgotten here)
        let Pose { slide, turn, grow, heat, lamp, reach, was, things, heeds, rides, rode, cords, rate, now, says } = p;
        all(slide, n, Vec3::ZERO);
        all(turn, n, Quat::IDENTITY);
        all(grow, n, Vec3::ONE);
        all(heat, n, 0.0);
        all(lamp, self.lamps.len(), 1.0);
        all(reach, self.arms.len(), None);
        all(was, self.arms.len(), None);
        things.clear();
        heeds.clear();
        rides.clear();
        rode.clear();
        says.clear();
        all(cords, self.joins.len(), Slack::default());
        (*rate, *now) = (0.0, 0.0);
    }

    /// Where every part is.
    pub fn solve(&self, p: &Pose, who: &[Body]) -> Frame {
        let mut out = Frame::default();
        self.solve_into(p, who, &mut out);
        out
    }
    /// The same, written over what was worked out the last time: for whoever asks every frame.
    pub fn solve_into(&self, p: &Pose, who: &[Body], out: &mut Frame) {
        self.solve_parts(p, who, out);
        out.bows.resize(self.joins.len(), 0.0);
        for (k, j) in self.joins.iter().enumerate() {
            match j {
                Join::Ram { barrel, rod, a, b } => {
                    let (pa, pb) = (out.bones[a.0 as usize].transform_point3(a.1), out.bones[b.0 as usize].transform_point3(b.1));
                    let (x, _, d) = across(pb - pa);
                    let m = |d: Vec3| Mat3::from_cols(x, d, x.cross(d));
                    out.bones[*barrel as usize] = Affine3A::from_mat3_translation(m(d), pa);
                    out.bones[*rod as usize] = Affine3A::from_mat3_translation(m(-d), pb);
                }
                Join::Cord(c) => out.bows[k] = self.string(c, k as u64, p, out.bows[k], &mut out.bones),
            }
        }
    }
    /// Everything but what only follows: hoses, chains and rams are where they were. Enough to know how somebody is held ([`crate::score::Score::held`]), and a third of
    /// the trouble.
    pub fn solve_parts(&self, p: &Pose, who: &[Body], out: &mut Frame) {
        debug_assert_eq!(p.slide.len(), self.bones.len());
        out.bones.resize(self.bones.len(), Affine3A::IDENTITY);
        out.things.clear();
        out.things.resize(p.things.len(), Affine3A::IDENTITY);
        out.short.clear();
        out.short.resize(self.arms.len(), 0.0);
        let own = |i: usize| Affine3A::from_scale_rotation_translation(p.grow[i], p.turn[i], p.slide[i]);
        // (most parts of most machines stand still)
        let rests = |i: usize| p.turn[i] == Quat::IDENTITY && p.slide[i] == Vec3::ZERO && p.grow[i] == Vec3::ONE;
        let mut rides = vec![0u16; if p.rides.is_empty() { 0 } else { self.bones.len() }];
        for (k, r) in p.rides.iter().enumerate() { rides[r.0 as usize] = k as u16 + 1; }
        for i in 0..self.bones.len() {
            let b = &self.bones[i];
            match self.role[i] {
                Role::Free | Role::OfArm => {}
                Role::Plain if i == BASE as usize => out.bones[0] = own(0),
                Role::Plain if rides.get(i).is_some_and(|r| *r > 0) => {
                    let mut x = self.between(&p.rides[rides[i] as usize - 1].1, p, who, &out.bones, 0);
                    if let Some((_, r, k)) = p.rode.iter().find(|r| r.0 as usize == i && r.2 > 0.0) {
                        let ((_, qa, a), (_, qb, b)) = (x.to_scale_rotation_translation(), self.between(r, p, who, &out.bones, 0).to_scale_rotation_translation());
                        x = Affine3A::from_rotation_translation(qa.slerp(qb, *k), a.lerp(b, *k));
                    }
                    out.bones[i] = x * own(i);
                }
                Role::Plain => { let on = out.bones[b.on as usize] * b.rest; let on = if p.heeds.is_empty() { on } else { on * self.heeded(i, on, p, who, &out.bones) }; out.bones[i] = if rests(i) { on } else { on * own(i) }; }
                // an arm is worked out as a whole when it is the turn of its foot
                Role::Foot(k) => { let on = out.bones[b.on as usize] * b.rest * own(i); out.short[k as usize] = self.bend(k as usize, on, p, who, &mut out.bones); }
            }
        }
        for i in 0..p.things.len() {
            out.things[i] = self.lies(i, p, who, &out.bones, 0);
        }
    }

    /// How a part turns or leans because of where somebody is.
    fn heeded(&self, i: usize, on: Affine3A, p: &Pose, who: &[Body], bones: &[Affine3A]) -> Affine3A {
        let mut q = Quat::IDENTITY;
        for h in p.heeds.iter().filter(|h| h.bone as usize == i && h.much > 0.0) {
            let at = |s: Spot| Vec3::from(self.frame(s, p, who, bones, 0).translation);
            let to = on.inverse().transform_point3(at(h.from).lerp(at(h.to), h.mix));
            let flat = to.x.hypot(to.z);
            // (whoever stands right under it is before it on no side)
            let near = (flat / 0.5).min(1.0) * h.much;
            q *= Quat::from_rotation_y((-to.x).atan2(-to.z).clamp(-h.turns.to_radians(), h.turns.to_radians()) * near);
            let c = (-to.z / flat.max(1e-3)).max(0.0);
            q *= Quat::from_rotation_x(-(h.leans * c * c * near).to_radians());
        }
        Affine3A::from_quat(q)
    }
    /// The place and the directions of a spot, as far as the parts are known by now.
    pub fn frame(&self, s: Spot, p: &Pose, who: &[Body], bones: &[Affine3A], deep: u8) -> Affine3A {
        let of = |i: usize, j: J, o: Vec3| who.get(i).map(|b| b.at(j) * Affine3A::from_translation(o)).unwrap_or(Affine3A::from_translation(Vec3::new(0.0, 1.0, 0.0)));
        match s {
            Spot::At(q) => Affine3A::from_translation(q),
            Spot::On(b, q) => bones[b as usize] * Affine3A::from_translation(q),
            Spot::Limb(j, o) => of(0, j, o),
            Spot::Of(i, j, o) => of(i as usize, j, o),
            Spot::Thing(i, o) if (i as usize) < p.things.len() && deep < 4 => self.lies(i as usize, p, who, bones, deep + 1) * Affine3A::from_translation(o),
            Spot::Was(i, o) if (i as usize) < p.things.len() && deep < 4 => { let r = &p.things[i as usize]; self.frame(r.from.0, p, who, bones, deep + 1) * Affine3A::from_quat(r.from.1) * Affine3A::from_translation(o) }
            Spot::Thing(_, o) | Spot::Was(_, o) => Affine3A::from_translation(o),
        }
    }
    fn lies(&self, i: usize, p: &Pose, who: &[Body], bones: &[Affine3A], deep: u8) -> Affine3A {
        self.between(&p.things[i], p, who, bones, deep)
    }
    /// Where something is that is on its way from one place to another.
    fn between(&self, r: &Rests, p: &Pose, who: &[Body], bones: &[Affine3A], deep: u8) -> Affine3A {
        let get = |s: (Spot, Quat)| (self.frame(s.0, p, who, bones, deep) * Affine3A::from_quat(s.1)).to_scale_rotation_translation();
        if r.mix >= 1.0 {
            let (_, q, t) = get(r.to);
            return Affine3A::from_scale_rotation_translation(Vec3::splat(r.grow), q, t);
        }
        let ((_, qa, ta), (_, qb, tb)) = (get(r.from), get(r.to));
        let m = r.mix.clamp(0.0, 1.0);
        Affine3A::from_scale_rotation_translation(Vec3::splat(r.grow), qa.slerp(qb, m), ta.lerp(tb, m) + r.arc * (4.0 * m * (1.0 - m)))
    }
    fn way(&self, w: Way, tip: Vec3, root: Vec3, p: &Pose, who: &[Body], bones: &[Affine3A]) -> Vec3 {
        match w {
            Way::Dir(d) => d,
            Way::To(s) => {
                // (whoever is there already has nowhere to point: then it is the way the arm comes from)
                let at = Vec3::from(self.frame(s, p, who, bones, 0).translation);
                let (near, far) = (at - tip, (at - root).normalize_or(Vec3::NEG_Y));
                let k = ((near.length() - 0.12) / 0.60).clamp(0.0, 1.0);
                far.lerp(near.normalize_or(far), k * k * (3.0 - 2.0 * k))
            }
            Way::With(b, d) => bones[b as usize].transform_vector3(d),
            Way::Body(j, d) => who.first().map(|b| b.at(j).transform_vector3(d)).unwrap_or(d),
        }
        .normalize_or(Vec3::NEG_Y)
    }

    /// Work out one arm. Says how far its tool has stayed from where it was wanted.
    fn bend(&self, k: usize, foot: Affine3A, p: &Pose, who: &[Body], bones: &mut [Affine3A]) -> f32 {
        let a = &self.arms[k];
        let home = foot.transform_point3(a.home.0);
        let want = |r: &Reach| {
            let (s, e) = (Vec3::from(self.frame(r.from, p, who, bones, 0).translation), Vec3::from(self.frame(r.to, p, who, bones, 0).translation));
            let tip = s.lerp(e, r.mix) + r.arc * (4.0 * r.mix.clamp(0.0, 1.0) * (1.0 - r.mix.clamp(0.0, 1.0))) + r.shake;
            let root = foot.transform_point3(Vec3::Y * a.lift);
            let (w0, w1) = (self.way(r.way.0, tip, root, p, who, bones), self.way(r.way.1, tip, root, p, who, bones));
            (tip, turned_to(w0, w1, r.way.2), r.roll, r.open)
        };
        let (tip, mut d, roll, open) = match (&p.reach[k], &p.was[k]) {
            (None, _) => (home, foot.transform_vector3(a.home.1).normalize_or(Vec3::NEG_Y), 0.0, 0.4),
            (Some(r), None) => want(r),
            // (what the habit had it do is not broken off: it sets out from there)
            (Some(r), Some((w, k))) => { let (a, b) = (want(r), want(w)); (a.0.lerp(b.0, *k), turned_to(a.1, b.1, *k), a.2 + (b.2 - a.2) * k, a.3 + (b.3 - a.3) * k) }
        };
        let hand = |w: Vec3, d: Vec3, front: Vec3| {
            // its own -y the way it points, its front as nearly as it can where the arm looks
            let y = -d;
            let z = -(front - d * front.dot(d)).normalize_or(across(d).1);
            let q = Mat3::from_cols(y.cross(z), y, z);
            Affine3A::from_mat3_translation(Mat3::from_axis_angle(d, roll.to_radians()) * q, w)
        };
        let short;
        if a.free {
            let w = tip - d * a.l3;
            let front = (w - Vec3::from(foot.translation)).normalize_or(Vec3::NEG_Z);
            bones[a.foot as usize] = foot;
            // (one that hangs straight down looks nowhere: it may be told to go by its own left and right)
            let h = if self.sideways.contains(&k) { sideways(w, d, foot.transform_vector3(Vec3::X), roll) } else { hand(w, d, front) };
            for b in [a.upper, a.fore, a.wrist, a.tool] {
                bones[b as usize] = h;
            }
            short = 0.0;
        } else {
            // (whoever has to stretch lines up his hand with his arm)
            let sh = foot.transform_point3(Vec3::Y * a.lift);
            let far = a.l1 + a.l2 - 0.01;
            if (tip - d * a.l3 - sh).length() > far {
                let out = (tip - sh).normalize_or(d);
                let (mut lo, mut hi) = (0.0f32, 1.0f32);
                for _ in 0..7 {
                    let k = (lo + hi) * 0.5;
                    if (tip - turned_to(d, out, k) * a.l3 - sh).length() > far { lo = k } else { hi = k }
                }
                d = turned_to(d, out, hi);
            }
            let w = tip - d * a.l3;
            let l = foot.inverse().transform_point3(w);
            let yaw = (-l.x).atan2(-l.z);
            let (r, y) = (l.x.hypot(l.z) - a.lead, l.y - a.lift);
            let far = r.hypot(y);
            let q = far.clamp((a.l1 - a.l2).abs() + 0.01, a.l1 + a.l2 - 0.004);
            let up = y.atan2(r);
            let c = ((a.l1 * a.l1 + q * q - a.l2 * a.l2) / (2.0 * a.l1 * q)).clamp(-1.0, 1.0).acos();
            let t1 = up + a.bend * c;
            let (ex, ey) = (t1.cos() * a.l1, t1.sin() * a.l1);
            let (wx, wy) = (up.cos() * q, up.sin() * q);
            let t2 = (wy - ey).atan2(wx - ex);
            let half = std::f32::consts::FRAC_PI_2;
            let base = foot * Affine3A::from_rotation_y(yaw);
            let upper = base * Affine3A::from_translation(Vec3::new(0.0, a.lift, -a.lead)) * Affine3A::from_rotation_x(t1 - half);
            let fore = upper * Affine3A::from_translation(Vec3::Y * a.l1) * Affine3A::from_rotation_x(t2 - t1);
            let wrist = fore * Affine3A::from_translation(Vec3::Y * a.l2);
            let at = Vec3::from(wrist.translation);
            let front = base.transform_vector3(Vec3::NEG_Z);
            let tool = if self.shortest.contains(&k) { shortest(at, d, roll) } else if self.sideways.contains(&k) { sideways(at, d, base.transform_vector3(Vec3::X), roll) } else { hand(at, d, front) };
            (bones[a.foot as usize], bones[a.upper as usize], bones[a.fore as usize]) = (base, upper, fore);
            let (_, qf, _) = wrist.to_scale_rotation_translation();
            let (_, qt, _) = tool.to_scale_rotation_translation();
            // the ball between them stands half way
            let flip = Quat::from_rotation_x(std::f32::consts::PI);
            bones[a.wrist as usize] = Affine3A::from_rotation_translation((qf * flip).slerp(qt, 0.5), at);
            bones[a.tool as usize] = tool;
            short = (at - w).length();
        }
        for (b, deg, far) in &a.fingers {
            let i = *b as usize;
            let on = self.bones[i].on as usize;
            // (each may be told something besides, for itself)
            bones[i] = bones[on] * self.bones[i].rest * Affine3A::from_rotation_translation(Quat::from_rotation_x((deg * open).to_radians()), Vec3::Z * (far * open)) * Affine3A::from_scale_rotation_translation(p.grow[i], p.turn[i], p.slide[i]);
        }
        short
    }

    fn string(&self, c: &Cord, seed: u64, p: &Pose, was: f32, bones: &mut [Affine3A]) -> f32 {
        // (what hangs between parts that are not there just now is not there either)
        if [c.a.0, c.b.0].iter().any(|e| bones[*e as usize].matrix3.x_axis.length_squared() < 1e-6) {
            let at = Vec3::from(bones[c.a.0 as usize].translation);
            for l in &c.links { bones[*l as usize] = Affine3A::from_scale_rotation_translation(Vec3::splat(crate::station::GONE), Quat::IDENTITY, at); }
            return was;
        }
        let end = |e: &(Id, Vec3, Vec3)| { let b = bones[e.0 as usize]; (b.transform_point3(e.1), b.transform_vector3(e.2).normalize_or(Vec3::NEG_Y)) };
        let ((a, da), (b, db)) = (end(&c.a), end(&c.b));
        let n = c.links.len();
        let gap = (b - a).length();
        // (some of it may be wound up)
        let now = p.cords.get(seed as usize).copied().unwrap_or_default();
        let all = now.long.map_or(c.long, |l| l.max(0.0));
        let sag = Vec3::NEG_Y * c.hang * (all - gap).max(0.0) * 0.75;
        // As long as it is: find how far it has to go out at its ends for that. (How long a bend is one need not walk along: eight looks at how fast it runs
        // do as well, and there are many hoses in a hall.)
        let run = |h: f32| {
            let (u, v) = (da * h + sag, db * h + sag);
            let (d0, d1, d2) = (u, b - a + v - u, -v);
            LOOKS.iter().map(|(t, w)| { let s = 1.0 - t; (d0 * (s * s) + d1 * (2.0 * s * t) + d2 * (t * t)).length() * w }).sum::<f32>() * 3.0
        };
        let least = gap * 0.12 * c.stiff.max(0.05);
        // (it hangs nearly as it hung a moment ago)
        let mut h = was.max(least);
        let mut under = if was > least && (run(was) - all).abs() < all * 0.002 { 0.0 } else { h = least; run(least) - all };
        if under < 0.0 {
            let (mut lo, mut hi) = (least, all * 1.5);
            let mut over = run(hi) - all;
            h = hi;
            if over > 0.0 {
                let mut last = 0;
                for _ in 0..8 {
                    h = lo + (hi - lo) * under / (under - over);
                    let q = run(h) - all;
                    if q.abs() < all * 0.002 { break; }
                    // (whichever end stays twice running counts for half: or it would creep up from one side for ever)
                    if q < 0.0 { (lo, under) = (h, q); if last < 0 { over *= 0.5 } last = -1; } else { (hi, over) = (h, q); if last > 0 { under *= 0.5 } last = 1; }
                }
            }
        }
        const M: usize = 14;
        let (p1, p2) = (a + da * h + sag, b + db * h + sag);
        let mut line = [Vec3::ZERO; M + 1];
        let mut upto = [0.0f32; M + 1];
        for i in 0..=M {
            let t = i as f32 / M as f32;
            let s = 1.0 - t;
            line[i] = a * (s * s * s) + p1 * (3.0 * s * s * t) + p2 * (3.0 * s * t * t) + b * (t * t * t);
            if i > 0 { upto[i] = upto[i - 1] + (line[i] - line[i - 1]).length(); }
        }
        let long = upto[M];
        let mut k = 0;
        let mut d = (line[1] - line[0]).normalize_or(Vec3::Y);
        // (a neck that may not turn over on the way: its joints begin with the left and right of the place it grows out of, each lies as the one before it but for the bend between the two,
        // and what is left over where it ends, for whoever is there has a left and a right as well, is shared out among them all)
        let own = self.shortest.iter().map(|k| &self.arms[*k]).any(|a| a.foot == c.a.0 && a.tool == c.b.0);
        let (mut side, mut twist) = (across(d).0, 0.0);
        if own {
            let foot = &self.bones[c.a.0 as usize];
            let flat = |x: Vec3, d: Vec3| (x - d * x.dot(d)).normalize_or(across(d).0);
            side = flat((bones[foot.on as usize] * foot.rest).transform_vector3(Vec3::NEG_X), d);
            let (mut s, mut was) = (side, d);
            for i in 1..M { let on = (line[i + 1] - line[i]).normalize_or(was); s = Quat::from_rotation_arc(was, on) * s; was = on; }
            let e = flat(bones[c.b.0 as usize].transform_vector3(Vec3::X), was);
            twist = s.cross(e).dot(was).atan2(s.dot(e));
            // (turned half round it could go either way: there it is let be, or it would go from the one to the other within a blink)
            let k = twist / std::f32::consts::PI;
            twist *= 1.0 - k * k * k * k;
        }
        let live = c.live * p.rate + now.live;
        // (its links keep their size, and come out of the drum one after the other)
        let pitch = (c.long / n as f32).max(long / n as f32);
        let mut stirs = [Stirs::new(seed), Stirs::new(seed ^ 7), Stirs::new(seed ^ 9)];
        for (i, link) in c.links.iter().enumerate() {
            let s = if now.long.is_some() { long - (n as f32 - i as f32 - 0.5) * pitch } else { (i as f32 + 0.5) / n as f32 * long };
            if s < -0.5 * pitch {
                bones[*link as usize] = Affine3A::from_scale_rotation_translation(Vec3::splat(crate::station::GONE), Quat::IDENTITY, a);
                continue;
            }
            while k + 1 < M && s > upto[k + 1] {
                k += 1;
                let on = (line[k + 1] - line[k]).normalize_or(d);
                side = if own { Quat::from_rotation_arc(d, on) * side } else { (side - on * side.dot(on)).normalize_or(across(on).0) };
                d = on;
            }
            let mut q = line[k] + d * (s - upto[k]);
            // (which way it lies goes over from one piece of the line to the next: or it would turn with a jerk as it comes past a corner)
            let u = ((s - upto[k]) / (upto[k + 1] - upto[k]).max(1e-5)).clamp(0.0, 1.0);
            let next = if u > 0.5 && k + 1 < M { line[k + 2] - line[k + 1] } else if u < 0.5 && k > 0 { line[k] - line[k - 1] } else { d };
            let d = d.lerp(next.normalize_or(d), (u - 0.5).abs()).normalize_or(d);
            let t = (s / long.max(0.01)).clamp(0.0, 1.0);
            let side = (side - d * side.dot(d)).normalize_or(side);
            let side = if own { Quat::from_axis_angle(d, twist * t) * side } else { side };
            if now.wave[1] != 0.0 {
                let u = 1.0 - ((t - now.wave[0]) / 0.16).abs();
                if u > 0.0 { q += (Vec3::Y - d * d.y).normalize_or(across(d).1) * now.wave[1] * u * u * (3.0 - 2.0 * u) * (t * (1.0 - t) * 14.0).min(1.0); }
            }
            if live > 0.0 {
                let on = i as f32 * 0.4;
                q += Vec3::new(stirs[0].at(p.now * 9.0 + on), stirs[1].at(p.now * 11.0 + on), stirs[2].at(p.now * 10.0 + on)) * (live * t * (1.0 - t) * 4.0);
            }
            let x = if c.chain && i & 1 == 1 { d.cross(side) } else { side };
            // (what runs through it swells it)
            let g = p.grow[*link as usize];
            bones[*link as usize] = Affine3A::from_mat3_translation(Mat3::from_cols(x * g.x, d * g.y, x.cross(d) * g.z), q);
        }
        h
    }

    /// The box it fits in while nothing has moved.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let f = self.solve(&self.still(), &[]);
        crate::kit::boxed(self.verts.iter().map(|v| f.bones[v.bone as usize].transform_point3(v.p)))
    }
    pub fn triangles(&self) -> usize {
        self.drawn + (self.idx.len() + self.open.len()) / 3
    }
    /// How brightly each part's own lamps burn.
    pub fn glow(&self, p: &Pose) -> Vec<f32> {
        let mut g = vec![1.0f32; self.bones.len()];
        self.glow_into(p, &mut g);
        g
    }
    /// The same, into what somebody has ready.
    pub fn glow_into(&self, p: &Pose, g: &mut Vec<f32>) {
        g.clear();
        g.resize(self.bones.len(), 1.0);
        for (n, (l, k)) in self.lamps.iter().zip(&p.lamp).enumerate() {
            // (two on one part: the brighter one)
            let i = l.bone as usize;
            g[i] = if self.lamps[..n].iter().any(|q| q.bone == l.bone) { g[i].max(*k) } else { *k };
        }
    }
}

/// How a hand stands that points along `d`, with what lies across it as nearly as it can along `x`, and is turned by so many degrees.
pub(crate) fn sideways(at: Vec3, d: Vec3, x: Vec3, roll: f32) -> Affine3A {
    let y = -d;
    let x = (x - d * x.dot(d)).normalize_or(across(d).0);
    Affine3A::from_mat3_translation(Mat3::from_axis_angle(d, roll.to_radians()) * Mat3::from_cols(x, y, x.cross(y)), at)
}
/// How a hand stands that points along `d`, and has come there the shortest way from pointing straight ahead with its front down; and is turned by so many degrees. However it goes about,
/// nothing of it turns over on the way, unless it points straight back.
pub(crate) fn shortest(at: Vec3, d: Vec3, roll: f32) -> Affine3A {
    let ahead = Mat3::from_cols(Vec3::NEG_X, Vec3::Z, Vec3::Y);
    Affine3A::from_mat3_translation(Mat3::from_axis_angle(d, roll.to_radians()) * Mat3::from_quat(Quat::from_rotation_arc(Vec3::NEG_Z, d)) * ahead, at)
}
/// From one direction to another, so much of the way.
fn turned_to(a: Vec3, b: Vec3, k: f32) -> Vec3 {
    if k <= 0.0 { return a; }
    if k >= 1.0 { return b; }
    let q = if a.dot(b) < -0.999 { Quat::from_axis_angle(across(a).0, std::f32::consts::PI) } else { Quat::from_rotation_arc(a, b) };
    (Quat::IDENTITY.slerp(q, k) * a).normalize_or(b)
}

/// Two faces in one plane, one over the other, flicker: nobody can say which of them is in front. The one that was made later is
/// meant to be seen, and comes a hair further out.
fn part_planes(f: &mut [Face]) {
    let mut by: rustc_hash::FxHashMap<(Id, [i32; 3]), Vec<usize>> = Default::default();
    let near = TEXEL * 0.12;
    for j in 0..f.len() {
        let g = f[j];
        // only faces that look the same way are compared, and those of one part
        let key = (g.bone, [(g.n.x * 20.0).round() as i32, (g.n.y * 20.0).round() as i32, (g.n.z * 20.0).round() as i32]);
        let list = by.entry(key).or_default();
        let (c, u, w) = (g.p[0], (g.p[3] - g.p[0]).normalize_or(across(g.n).0), g.n);
        let w = w.cross(u);
        let flat = |p: &[Vec3; 4]| p.map(|q| Vec2::new((q - c).dot(u), (q - c).dot(w)));
        let round = |p: &[Vec2; 4]| p.iter().fold((Vec2::MAX, Vec2::MIN), |b, v| (b.0.min(*v), b.1.max(*v)));
        let own = flat(&g.p);
        let box_ = round(&own);
        let mut under: Vec<f32> = list.iter().filter_map(|i| {
            let e = &f[*i];
            let d = (e.p[0] - c).dot(g.n);
            if !(-near..TEXEL * 0.7).contains(&d) || e.n.dot(g.n) < 0.9995 {
                return None;
            }
            let e = flat(&e.p);
            let b = round(&e);
            let over = box_.1.min(b.1) - box_.0.max(b.0);
            // (neighbours that only share an edge lie beside one another, however slanting it is)
            (over.x > 0.004 && over.y > 0.004 && !apart(&own, &e) && !apart(&e, &own)).then_some(d)
        }).collect();
        list.push(j);
        under.sort_by(f32::total_cmp);
        let out = under.iter().fold(0.0f32, |out, d| if (d - out).abs() < near { d + near * 1.1 } else { out });
        if out != 0.0 {
            f[j].p.iter_mut().for_each(|p| *p += g.n * out);
        }
    }
}

/// Is there an edge of the first with all of the second on its far side?
fn apart(a: &[Vec2; 4], b: &[Vec2; 4]) -> bool {
    (0..4).any(|i| {
        let e = (a[(i + 1) % 4] - a[i]).perp().normalize_or_zero();
        let most = |p: &[Vec2; 4], s: f32| p.iter().map(|q| (*q - a[i]).dot(e) * s).fold(f32::MIN, f32::max);
        e != Vec2::ZERO && [1.0, -1.0].iter().any(|s| most(a, *s) < 0.002 && most(b, -*s) < 0.004)
    })
}

/// Lay the paintings out on one sheet, tall ones first, in rows.
fn pack(v: &[Tile]) -> (i32, i32, Vec<(i32, i32)>) {
    let area: i32 = v.iter().map(|t| (t.w + 2) * (t.h + 2)).sum();
    let wide = v.iter().map(|t| t.w + 2).max().unwrap_or(1);
    let mut w = 64;
    while w * w < area * 9 / 8 || w < wide {
        w *= 2;
    }
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by_key(|i| (-v[*i].h, -v[*i].w));
    let mut place = vec![(0, 0); v.len()];
    let (mut x, mut y, mut row) = (0, 0, 0);
    for i in order {
        let (tw, th) = (v[i].w + 2, v[i].h + 2);
        if x + tw > w {
            (x, y) = (0, y + row);
            row = 0;
        }
        place[i] = (x + 1, y + 1);
        x += tw;
        row = row.max(th);
    }
    let used = (y + row).max(1);
    // (a card wants nothing square; a multiple of 16 makes smaller copies of it come out even)
    (w, (used + 15) / 16 * 16, place)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Somebody else has been given all there is to be seen of it, and what is left moves exactly as it did, in every job; and how much there is to draw is still known.
    #[test]
    fn handed_over_it_moves_as_before() {
        use crate::station::{self, Job, Now, Spec};
        let spec = Spec { long: 6.0, ..Default::default() };
        for m in station::ALL {
            let whole = m.rig(&spec);
            let left = whole.clone().handed_over();
            assert!(whole.triangles() > 0 && !whole.px.is_empty(), "{}: there is nothing to be seen of it", m.id);
            assert!(left.verts.is_empty() && left.idx.is_empty() && left.open.is_empty() && left.px.is_empty(), "{}", m.id);
            assert_eq!((left.triangles(), left.w, left.h), (whole.triangles(), whole.w, whole.h), "{}", m.id);
            for o in 0..m.options.len() {
                let job = Job { option: o as u8, seed: 3 + o as u64, has: 63, tall: 1.68, awake: true, ..Default::default() };
                let [a, b] = [&whole, &left].map(|r| {
                    let s = (m.score)(r, &spec, &job);
                    [0.2, 0.7].map(|k| {
                        let (t, mut p) = (s.long * k, r.still());
                        (m.habit)(r, &spec, &mut p, &Now { clock: t, run: t, rate: 1.0, t: Some(t), awake: 1.0, seed: 1, ..Default::default() });
                        s.pose(&mut p, t);
                        r.solve(&p, &[]).bones
                    })
                });
                assert!(a == b, "{}.{}", m.id, m.options[o].id);
            }
        }
    }

    /// A hose is as long as it was made wherever its ends are, and the short way of finding out how it hangs comes to the same as walking along it; asked again a moment
    /// later it hangs there still.
    #[test]
    fn a_hose_keeps_its_length() {
        let mut k = Bench::new(4);
        let a = k.part("far", [0.0, 2.0, 0.0], |k| { k.cube([0.0; 3], [0.2; 3], crate::stuff::IRON); });
        k.hose("h", (0, [0.0, 2.5, 0.0], [0.3, -1.0, 0.0]), (a, [0.0, 0.0, 0.0], [0.0, 1.0, 0.2]), 2.6, 0.05, crate::stuff::HOSE);
        let r = Rig::of(k);
        let links = r.joins.iter().find_map(|j| match j { Join::Cord(c) => Some(c.links.clone()), _ => None }).unwrap();
        let mut f = Frame::default();
        for i in 0..60 {
            let mut p = r.still();
            let t = i as f32 / 60.0;
            p.slide[a as usize] = Vec3::new(1.9 * t, -1.2 * t, 0.8 * (t * 5.0).sin());
            r.solve_into(&p, &[], &mut f);
            let v: Vec<Vec3> = links.iter().map(|l| Vec3::from(f.bones[*l as usize].translation)).collect();
            let long: f32 = v.windows(2).map(|w| (w[1] - w[0]).length()).sum::<f32>() * v.len() as f32 / (v.len() - 1) as f32;
            assert!((long - 2.6).abs() < 0.12, "{i}: {long}");
            let fresh = r.solve(&p, &[]);
            for l in &links { assert!((f.bones[*l as usize].translation - fresh.bones[*l as usize].translation).length() < 0.03, "{i}"); }
        }
    }
    /// What only follows is left out of the first look, and everything else is where it will be.
    #[test]
    fn parts_are_known_before_their_hoses() {
        let m = crate::station::by_id("cuber").unwrap();
        let spec = crate::station::Spec::default();
        let r = m.rig(&spec);
        let s = (m.score)(&r, &spec, &crate::station::Job { seed: 3, has: 63, tall: 1.65, ..Default::default() });
        let mut p = r.still();
        s.pose(&mut p, 7.0);
        let (mut a, b) = (Frame::default(), r.solve(&p, &[]));
        r.solve_parts(&p, &[], &mut a);
        // (and a pose that has been used before is as good as a new one)
        let mut q = p.clone();
        r.still_into(&mut q);
        s.pose(&mut q, 7.0);
        assert!(r.solve(&q, &[]).bones.iter().zip(&b.bones).all(|(a, b)| a.abs_diff_eq(*b, 1e-5)));
        for i in (0..r.bones.len()).filter(|i| !r.bones[*i].free) { assert!(a.bones[i].abs_diff_eq(b.bones[i], 1e-5), "{}", r.bones[i].name); }
    }
}
