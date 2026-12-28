//! Machines with joints, on the screen: the plants, with everything that goes through them, and every other thing that was built to hold a head.
//!
//! A machine is one mesh. In every corner of it stands the number of the joint that it goes along with, and where the joints of all of them are is on one sheet of numbers that
//! goes over once a frame, as it does with animals (`flock.rs`). So a hall of forty machines is forty draws and one picture, and not two thousand nodes. What stands
//! still in a machine is lit corner by corner, as walls are; every joint is lit by the place where it is just now, for there are furnaces about.
//!
//! Nothing is decided here. Twenty times a second the plant says how far it has got (`life::mill::view::Picture`), and what it looks like between two of those is asked of the
//! very functions that the books and the stage ask. Whoever hangs in it is drawn by whoever draws people (`cast.rs`), a moment behind the stage; so the machines
//! are a moment behind it as well, the same one, and a clamp is where the wrist is.
//!
//! What flies off them goes to `blaze.rs`, and what they sound like for as long as they run to whoever plays such things (`BloomWorld::rolling`).

use crate::conv;
use crate::terrain;
use bloom_core::life::item::{CELL, SPENT_CELL};
use bloom_core::life::mill::floor::Floor;
use bloom_core::life::mill::view::Picture;
use bloom_core::life::mill::{Place, Spot, What};
use bloom_core::world::chunk::{Reader, Store, HEIGHT};
use bloom_core::world::lit::{self, Air, Lit};
use bloom_core::world::mesh::{self, Mesh, Packed};
use bloom_core::world::props::{self, p, Build, Motion, Now, Prop};
use bloom_core::world::rig::{self, Cue, Fx, Joints, Rig};
use bloom_core::world::rigs::stuff;
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, Quat, Vec3};
use godot::classes::image::Format;
use godot::classes::rendering_server::ShadowCastingSetting;
use godot::classes::{Image, ImageTexture, RenderingServer, ShaderMaterial};
use godot::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use std::sync::Arc;

/// How wide the sheet of numbers is, and how many of them a joint takes up; the shader has the same.
const WIDE: usize = 256;
const ROW: usize = 5;
/// Further off than this nothing of a plant is drawn, metres; not half as far whatever stands in a room somewhere; and twice as far what stands in the street, for that far off the
/// ground has no furniture with joints built into it (`mesh.rs`: from there on it has).
const FAR: f32 = 78.0;
const ALONE: f32 = 42.0;
const STREET: f32 = 180.0;
/// As far as this one sees that anything about it moves.
const MOVES: f32 = 48.0;
/// Machines that are handed over in one frame, and in one second: where the frames are long there are more in each of them, or a plant would still be coming while one stands in it.
const FRESH: usize = 2;
const FRESH_A_SECOND: f32 = 120.0;
/// Things fly off them, and their lamps are lit, this near.
const LIVELY: f32 = 46.0;
/// So long it takes the stage from one word to the next, seconds.
const STEP: f32 = 0.05;

/// Which of all the things that are drawn here.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Who {
    /// a piece of furniture, by its number
    Prop(u32),
    /// what is over somebody on the rail; a length of belt; what lies on one
    Yoke(Place, u32),
    Belt(Place, u16),
    Load(Place, u32),
}
/// What it looks like: the hand that draws it (and which of all those hands that is), for which people and purse, which one of them, and how full (or how hot), in tenths.
#[derive(Clone, Copy)]
struct Is {
    by: Build,
    what: u16,
    culture: u8,
    tier: u8,
    seed: u32,
    fill: u8,
}

impl PartialEq for Is {
    fn eq(&self, o: &Is) -> bool {
        (self.what, self.culture, self.tier, self.seed, self.fill) == (o.what, o.culture, o.tier, o.seed, o.fill)
    }
}

struct Job {
    who: Who,
    is: Is,
    /// where it stands, if it stands: then what stands still in it is lit by the corner
    at: Option<Affine3A>,
    store: Arc<Store>,
}
/// How a loose part of it goes: which joint it is, or by what clock it goes; its own point, texels; and what it is fixed to.
#[derive(Clone, Copy)]
struct Bone {
    how: Motion,
    at: Vec3,
    on: Option<u16>,
}
struct Cut {
    who: Who,
    is: Is,
    /// how bright it was there when the casing was lit (`glimmer`): if it is not so any more by the time that it is put up, it is made anew
    light: u32,
    pack: Option<Packed>,
    bones: Vec<Bone>,
}

struct One {
    is: Is,
    mesh: Rid,
    inst: Rid,
    bones: Vec<Bone>,
    /// which rig it is, if it is one
    rig: Option<&'static Rig>,
    /// from its own space to the world, metres
    at: Affine3A,
    /// where its numbers begin on the sheet, in joints; and how many it has there (one more than it has loose parts: what stands still in it)
    base: usize,
    /// how each of them is lit
    cells: Vec<[f32; 4]>,
    lit: Lit,
    beat: u32,
    shown: bool,
    wanted: bool,
    /// its own time, and what the light was that its casing was made by
    t: f32,
    light: u32,
}

/// A real light, for as long as this frame lasts; something that flies; and a sound that goes on.
pub struct Spill {
    pub at: Vec3,
    pub way: Vec3,
    pub what: rig::Stuff,
    pub much: f32,
    pub hue: u32,
    /// which machine, for whoever wants to keep them apart
    pub from: u64,
}
pub struct Hum {
    pub id: u64,
    pub at: Vec3,
    pub name: &'static str,
    pub pitch: f32,
    pub loud: f32,
}

pub struct Mills {
    all: FxHashMap<Who, One>,
    asked: FxHashSet<Who>,
    jobs: Sender<Job>,
    dry: Receiver<Cut>,
    sheet: Option<Gd<ImageTexture>>,
    numbers: Vec<f32>,
    /// which stretches of it are taken: from, and how many
    taken: Vec<(usize, usize)>,
    mat: Option<Gd<ShaderMaterial>>,
    /// the plants near by as the stage last had them, when that was, and the length of belt there is in each
    pictures: Vec<Arc<Picture>>,
    heard: f64,
    belts: FxHashMap<Place, Vec<(usize, Affine3A, f32)>>,
    /// what everything else that is at something is at, by the number of the piece of furniture
    pub busy: FxHashMap<u32, Cue>,
    /// the furniture with joints there is round here
    near: Vec<Prop>,
    look: f32,
    clock: f64,
    pub air: Air,
    /// the roofs are off, and one looks down into the rooms from above (`Terrain::lidless`)
    pub lidless: bool,
    pub spills: Vec<Spill>,
    pub hums: Vec<Hum>,
    /// machines drawn, and joints moved, in the last frame
    pub count: (usize, usize),
    parts: Parts,
}
impl Default for Mills {
    fn default() -> Mills {
        let (jobs, rx) = unbounded::<Job>();
        let (tx, dry) = unbounded::<Cut>();
        bloom_core::crew::run("pattern shop", move || {
            while let Ok(j) = rx.recv() {
                if tx.send(cut(j)).is_err() {
                    return;
                }
            }
        });
        Mills {
            all: Default::default(), asked: Default::default(), jobs, dry, sheet: None, numbers: vec![], taken: vec![], mat: None, pictures: vec![], heard: 0.0, belts: Default::default(), busy: Default::default(), near: vec![],
            look: 0.0, clock: 0.0, air: Default::default(), lidless: false, spills: vec![], hums: vec![], count: (0, 0), parts: Parts::default(),
        }
    }
}

/// All of a piece in one skin: in every corner of it the number of the joint it goes with, and by the corner the light of what stands still.
fn cut(j: Job) -> Cut {
    let i = j.is;
    let (still, loose) = props::built(i.by, i.culture, i.tier, i.seed, i.fill as f32 / 10.0);
    let mut out = Mesh::default();
    let mut r = Reader::new(&j.store);
    let light = j.at.map_or(0, |at| glimmer(&mut r, at.translation.into()));
    let mut sew = |q: &[props::Quad], bone: u8, at: Option<&Affine3A>| {
        let s = mesh::loose(q, [0.0, 0.0, 0.0, 15.0]);
        for m in [&s.solid, &s.cut, &s.blend] {
            let n = out.pos.len() as u32;
            out.idx.extend(m.idx.iter().map(|k| k + n));
            out.pos.extend_from_slice(&m.pos);
            out.nrm.extend_from_slice(&m.nrm);
            out.uv.extend_from_slice(&m.uv);
            out.tint.extend_from_slice(&m.tint);
            out.info.extend(m.info.iter().map(|k| [k[0], k[1], k[2], bone]));
            match at {
                Some(at) => for (p, n) in m.pos.iter().zip(&m.nrm) {
                    // (a hand's breadth before the face, or it would be lit by the wall that it leans on)
                    let w = at.transform_point3(Vec3::from(*p) + Vec3::from(*n) * 0.14);
                    out.light.push(lit::light(&mut r, w).map(|v| (v * 255.0) as u8));
                },
                None => out.light.extend_from_slice(&m.light),
            }
        }
    };
    // (nought is lit by the corner; whatever moves about as a whole has nothing of that sort)
    sew(&still, if j.at.is_some() { 0 } else { 1 }, j.at.as_ref());
    for (k, (_, q)) in loose.iter().enumerate().take(250) {
        sew(q, k as u8 + 2, None);
    }
    Cut { who: j.who, is: i, light, pack: out.pack(), bones: loose.iter().take(250).map(|(p, _)| Bone { how: p.how, at: p.at, on: p.on }).collect() }
}

/// How bright it is there altogether, in one number: when that changes a casing is made anew.
fn glimmer(r: &mut Reader, at: Vec3) -> u32 {
    [(0, 1, 0), (2, 1, 0), (-2, 1, 0), (0, 3, 2), (0, 3, -2)].iter().fold(0u32, |a, (x, y, z)| { let c = (at + Vec3::new(*x as f32, *y as f32, *z as f32)).floor().as_ivec3(); a.wrapping_mul(31).wrapping_add(r.light(c.x, c.y, c.z) as u32) })
}

impl Mills {
    /// Which way somebody is carried who stands there, metres a second, if that is a belt.
    pub fn drift(&self, p: Vec3) -> Option<Vec3> {
        self.pictures.iter().find_map(|q| q.drift(p))
    }
    /// What the stage has said: every plant that is near, as it stood when it said so.
    pub fn hear(&mut self, v: Vec<Arc<Picture>>, busy: FxHashMap<u32, Cue>, clock: f64) {
        for q in &v {
            self.belts.entry(q.lot).or_insert_with(|| Picture::belts(&q.floor));
        }
        self.belts.retain(|l, _| v.iter().any(|q| q.lot == *l));
        (self.pictures, self.heard, self.busy) = (v, clock, busy);
    }

    /// Room for so many joints on the sheet.
    fn claim(&mut self, n: usize) -> usize {
        let mut at = 0;
        let mut i = 0;
        while i < self.taken.len() && self.taken[i].0 < at + n {
            at = self.taken[i].0 + self.taken[i].1;
            i += 1;
        }
        self.taken.insert(i, (at, n));
        let rows = ((at + n) * ROW).div_ceil(WIDE).next_multiple_of(16);
        if self.numbers.len() < rows * WIDE * 4 {
            self.numbers.resize(rows * WIDE * 4, 0.0);
            self.sheet = None;
        }
        at
    }
    fn gone(&mut self, w: Who) {
        if let Some(o) = self.all.remove(&w) {
            self.taken.retain(|t| t.0 != o.base);
            let mut rs = RenderingServer::singleton();
            rs.free_rid(o.inst);
            rs.free_rid(o.mesh);
        }
    }
    /// How many there are that have been asked for and are not there yet.
    pub fn to_come(&self) -> usize {
        self.asked.len()
    }
    /// Everything that is the engine's goes back to it.
    pub fn clear(&mut self) {
        let v: Vec<Who> = self.all.keys().copied().collect();
        v.into_iter().for_each(|w| self.gone(w));
        self.parts.clear();
        (self.sheet, self.mat) = (None, None);
        self.pictures.clear();
    }

    /// It is wanted, and looks like that. If there is one that does not, that stays until the new one is ready.
    fn wants(&mut self, who: Who, is: Is, at: Affine3A, stands: bool, light: u32, store: &Arc<Store>) -> bool {
        match self.all.get_mut(&who) {
            Some(o) => {
                o.wanted = true;
                if o.is != is || stands && o.light != light {
                    // (told once)
                    o.light = light;
                    if self.asked.insert(who) {
                        let _ = self.jobs.send(Job { who, is, at: stands.then_some(at), store: store.clone() });
                    }
                }
                true
            }
            None => {
                if self.asked.insert(who) {
                    let _ = self.jobs.send(Job { who, is, at: stands.then_some(at), store: store.clone() });
                }
                false
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, dt: f32, clock: f64, frozen: bool, cam: Vec3, look: Vec3, hour: f32, parent: &mut Gd<Node3D>, loose: &Option<Gd<ShaderMaterial>>, format: i64, store: &Arc<Store>) {
        self.clock = clock;
        self.spills.clear();
        self.hums.clear();
        let fresh = ((dt * FRESH_A_SECOND) as usize).clamp(FRESH, 40);
        let dt = if frozen { 0.0 } else { dt };
        // ---- which there are
        self.look -= dt.max(0.004);
        if self.look <= 0.0 {
            self.look = 0.4;
            self.survey(cam, store);
        }
        self.all.values_mut().for_each(|o| o.wanted = false);
        let mut r = Reader::new(store);
        let place = |q: &Prop| Affine3A::from_rotation_translation(Quat::from_rotation_y(q.yaw), Vec3::from(q.pos));
        for q in std::mem::take(&mut self.near) {
            let Some(g) = rig::of(q.kind) else { continue };
            let is = Is { by: g.draw, what: q.kind, culture: q.culture, tier: q.tier, seed: q.seed, fill: (q.fill.clamp(0.0, 25.0) * 10.0) as u8 };
            let light = glimmer(&mut r, q.pos.into());
            self.wants(Who::Prop(q.id), is, place(&q), true, light, store);
            self.near.push(q);
        }
        let pictures = std::mem::take(&mut self.pictures);
        // (a moment behind the stage, as everybody on it is)
        let later = ((((clock - self.heard) / STEP as f64) as f32).clamp(0.0, 1.25) - 1.0) * STEP;
        let ahead = |p: Vec3, r: f32| { let d = p - cam; d.length() < FAR && (d.length() < 5.0 + r || d.dot(look) > -r) };
        for v in &pictures {
            let (culture, tier) = v.floor.stands.first().map_or((2, 2), |s| (s.q.culture, s.q.tier));
            let y = rig::of(p::NECK_YOKE);
            for (at, _, l) in v.yokes(later) {
                if let Some(g) = y.filter(|_| ahead(at.translation.into(), 3.0)) {
                    self.wants(Who::Yoke(v.lot, l.id), Is { by: g.draw, what: p::NECK_YOKE, culture, tier, seed: l.seed % 8, fill: 10 }, at, false, 0, store);
                }
            }
            let b = rig::of(p::BELT_LINE);
            let lengths = self.belts.get(&v.lot).map_or(0, |b| b.len());
            for n in 0..lengths {
                let at = self.belts[&v.lot][n].1;
                if let Some(g) = b.filter(|_| ahead(at.translation.into(), 3.0)) {
                    self.wants(Who::Belt(v.lot, n as u16), Is { by: g.draw, what: p::BELT_LINE, culture, tier, seed: n as u32 * 7 + 3, fill: 10 }, at, false, 0, store);
                }
            }
            for (l, g) in v.things(later) {
                let by: (Build, u16, f32) = match &l.what {
                    // (after the drum it is only one thing: iron, shell or wire)
                    What::Loose(k, c) => { let f = (k / 40.0).clamp(0.1, 1.0); match c & 3 { 1 => (stuff::filings, 60004, f), 2 => (stuff::sherds, 60005, f), 3 => (stuff::tangle, 60006, f), _ => (stuff::gravel, 60001, f) } }
                    // (it glows when it falls out, and is black by the time that it has been in the water)
                    What::Ingot(_) => (stuff::ingot, 60002, (1.0 - l.fresh / 40.0).clamp(0.0, 1.0)),
                    // (what is drawn out of somebody's chest is in the machine's own drawing, until it lies on the belt)
                    What::Thing(_) if matches!(l.spot, Spot::In { st, .. } if v.floor.stands[st as usize].q.kind == p::WINDER) => continue,
                    What::Thing(s) if s.id == CELL => (stuff::cell, 60007, 1.0),
                    What::Thing(s) if s.id == SPENT_CELL => (stuff::cell, 60007, 0.0),
                    What::Thing(_) => (stuff::belongings, 60003, 1.0),
                    _ => continue,
                };
                if ahead(g.at.translation.into(), 2.0) {
                    self.wants(Who::Load(v.lot, l.id), Is { by: by.0, what: by.1, culture, tier, seed: l.seed, fill: (by.2 * 5.0) as u8 * 2 }, g.at, false, 0, store);
                }
            }
        }
        // ---- those that have been cut out meanwhile
        for _ in 0..fresh {
            let Ok(c) = self.dry.try_recv() else { break };
            self.asked.remove(&c.who);
            let was = self.all.get(&c.who).map(|o| (o.t, o.lit.clone(), o.wanted));
            self.gone(c.who);
            let Some(pack) = c.pack else { continue };
            let Some(scenario) = parent.get_world_3d().map(|w| w.get_scenario()) else { continue };
            let Some(mat) = self.material(loose) else { continue };
            let base = self.claim(c.bones.len() + 2);
            let mut rs = RenderingServer::singleton();
            let mesh = rs.mesh_create();
            terrain::give(&mut rs, mesh, &pack, format, mat);
            let inst = rs.instance_create2(mesh, scenario);
            // (its joints reach out of it, and the engine only knows how it was drawn)
            let v = |a: [f32; 3]| Vector3::new(a[0], a[1], a[2]);
            rs.instance_set_custom_aabb(inst, Aabb::new(v(pack.lo) - Vector3::splat(2.6), v(pack.hi) - v(pack.lo) + Vector3::splat(5.2)));
            rs.instance_geometry_set_cast_shadows_setting(inst, ShadowCastingSetting::OFF);
            rs.instance_geometry_set_shader_parameter(inst, "sheet", &(base as f32).to_variant());
            let (t, l, wanted) = was.unwrap_or((0.0, Lit::default(), true));
            let n = c.bones.len() + 2;
            self.all.insert(c.who, One { is: c.is, mesh, inst, bones: c.bones, rig: None, at: Affine3A::IDENTITY, base, cells: vec![[0.0; 4]; n], lit: l, beat: 0, shown: true, wanted, t, light: 0 });
            if let Some(q) = if let Who::Prop(id) = c.who { self.near.iter().find(|q| q.id == id) } else { None } {
                if let Some(o) = self.all.get_mut(&c.who) { (o.rig, o.at, o.light) = (rig::of(q.kind), place(q), c.light) }
            }
        }
        let old: Vec<Who> = self.all.iter().filter(|o| !o.1.wanted).map(|o| *o.0).collect();
        for w in old {
            // (what is only behind one's back is kept; what is not there any more is not)
            let there = match w {
                Who::Prop(_) => false,
                Who::Yoke(l, n) | Who::Load(l, n) => pictures.iter().any(|v| v.lot == l && v.mill.load(n).is_some_and(|q| matches!(w, Who::Load(..)) || matches!(q.spot, Spot::On { .. }))),
                Who::Belt(l, _) => pictures.iter().any(|v| v.lot == l),
            };
            if !there { self.gone(w) } else if let Some(o) = self.all.get_mut(&w) { hide(o) }
        }
        // ---- and how they stand
        let mut told = Told { out: std::mem::take(&mut self.numbers), whole: vec![], many: 0 };
        let mut all = std::mem::take(&mut self.all);
        let now = Now { t: (clock % 7200.0) as f32, hour, wind: 0.0 };
        for (w, o) in all.iter_mut().filter(|o| o.1.wanted) {
            let far = (Vec3::from(o.at.translation) - cam).length();
            let in_view = far < 9.0 || (Vec3::from(o.at.translation) - cam).dot(look) > -7.0;
            o.t += dt;
            let (cue, joints) = match w {
                Who::Prop(id) => {
                    let Some(g) = o.rig else { continue };
                    let hit = pictures.iter().find_map(|v| Some((v, v.floor.stands.iter().position(|s| s.q.id == *id)?)));
                    let (c, j) = match hit {
                        Some((v, k)) => { let q = v.joints(k, later); (q.0, Some(q.1.clone())) }
                        None => {
                            let mut c = self.busy.get(id).map_or_else(|| Cue::idle(o.t, *id), |c| c.later(later));
                            if c.eye.is_none() && far < 7.0 { c.eye = Some(o.at.inverse().transform_point3(cam) * 32.0) }
                            (c, None)
                        }
                    };
                    self.hears(&c, g, o, *id as u64, far);
                    if !in_view && far > 12.0 {
                        hide(o);
                        continue;
                    }
                    // (over there one does not see that it breathes. It stays as it was when it was last looked at)
                    if hit.is_none() && far > MOVES && o.beat > 3 {
                        if !o.shown {
                            o.shown = true;
                            RenderingServer::singleton().instance_set_visible(o.inst, true);
                        }
                        continue;
                    }
                    let j = j.unwrap_or_else(|| g.posed(&c));
                    if far < LIVELY && c.run > 0.02 {
                        let mut v: Vec<Fx> = vec![];
                        (g.fx)(&c, &j, &mut v);
                        let turn = Quat::from_mat3a(&o.at.matrix3);
                        self.spills.extend(v.into_iter().map(|f| Spill { at: o.at.transform_point3(f.at / 32.0), way: turn * f.way / 32.0, what: f.what, much: f.much, hue: f.hue, from: *id as u64 }));
                    }
                    (Some(c), Some(j))
                }
                Who::Yoke(l, n) => {
                    let Some(v) = pictures.iter().find(|v| v.lot == *l) else { continue };
                    let Some((at, shut, q)) = v.yoke(*n, later) else { hide(o); continue };
                    o.at = at * Affine3A::from_translation(Vec3::new(0.0, -14.0 / 32.0, 0.0));
                    let Some(g) = rig::of(p::NECK_YOKE) else { continue };
                    let c = Cue { t: v.ran(match q.spot { Spot::On { line, .. } => line as usize, _ => 0 }, later).0, now: now.t, full: shut, load: q.cargo, beat: rig::Beat::new(rig::IDLE, 6.0), ..Cue::idle(o.t, *n) };
                    let j = g.posed(&c);
                    (Some(c), Some(j))
                }
                Who::Belt(l, n) => {
                    let Some(v) = pictures.iter().find(|v| v.lot == *l) else { continue };
                    let Some((line, at, _)) = self.belts.get(l).and_then(|b| b.get(*n as usize)).copied() else { continue };
                    o.at = at;
                    let Some(g) = rig::of(p::BELT_LINE) else { continue };
                    let (t, run) = v.ran(line, later);
                    let c = Cue { t, now: now.t, run, ..Cue::idle(t, *n as u32) };
                    if *n % 5 == 0 { self.hears(&c, g, o, 1 << 24 | *n as u64, far) }
                    let j = g.posed(&c);
                    (Some(c), Some(j))
                }
                Who::Load(l, n) => {
                    let Some(g) = pictures.iter().find(|v| v.lot == *l).and_then(|v| v.grip(v.mill.load(*n)?, later)) else { hide(o); continue };
                    o.at = g.at;
                    (None, None)
                }
            };
            if !o.shown {
                o.shown = true;
                RenderingServer::singleton().instance_set_visible(o.inst, true);
            }
            told.stands(o, &joints, &now);
            // ---- the light it is in: a joint or two a frame, and all of them when it is new
            o.beat = o.beat.wrapping_add(1);
            let n = o.cells.len();
            for k in (0..n).filter(|k| o.beat < 3 || (k + o.beat as usize) % 14 == 0) {
                let m = told.whole.get(k).copied().unwrap_or(Affine3A::IDENTITY);
                let at = o.at.transform_point3(Vec3::from(m.translation) + Vec3::Y * 0.12);
                let to = lit::light(&mut r, at);
                let by = if o.beat < 3 { 1.0 } else { 0.5 };
                for i in 0..4 { o.cells[k][i] += (to[i] - o.cells[k][i]) * by }
            }
            if o.beat < 3 || (o.beat + o.base as u32) % 12 == 0 {
                o.lit.feel(&mut r, o.at.transform_point3(Vec3::Y * 1.2), dt * 12.0, &self.air);
                let l = &o.lit;
                RenderingServer::singleton().instance_geometry_set_shader_parameter(o.inst, "lamp_from", &Vector4::new(l.from.x, l.from.y, l.from.z, l.sun).to_variant());
            }
            told.lights(o, cue.map_or(0.0, |c| c.heat));
            let mut rs = RenderingServer::singleton();
            if !matches!(w, Who::Prop(_)) || o.beat < 3 {
                rs.instance_set_transform(o.inst, conv::xf(&o.at, 1.0));
            }
        }
        self.count = (all.values().filter(|o| o.shown).count(), told.many);
        (self.all, self.numbers) = (all, told.out);
        self.hands_over();
        self.parts.show(&pictures, later, cam, look, parent, store);
        self.pictures = pictures;
    }

    /// The loudest of those from there, one or two of a sort.
    pub fn loudest(&self, ear: Vec3) -> Vec<&Hum> {
        let mut v: Vec<(f32, &Hum)> = self.hums.iter().map(|h| (h.loud / (1.0 + (h.at - ear).length_squared() / 60.0), h)).collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut out: Vec<&Hum> = vec![];
        for (k, h) in v {
            if k > 0.006 && out.len() < 12 && out.iter().filter(|o| o.name == h.name).count() < 2 { out.push(h) }
        }
        out
    }
    /// The loops of it that one can hear: a machine that is stopped runs down by itself, for it goes by how fast it still is.
    fn hears(&mut self, c: &Cue, g: &Rig, o: &One, id: u64, far: f32) {
        if let Some((name, loud)) = g.hum.filter(|_| far < 60.0 && c.run > 0.03) {
            let loud = if g.kind == p::CHOIR { loud * bloom_core::world::rigs::choir::murmurs(c) } else { loud };
            self.hums.push(Hum { id: 1 << 33 | id, at: o.at.transform_point3(Vec3::Y * 1.2), name, pitch: 0.45 + 0.55 * c.run.min(1.3), loud: loud * c.run.min(1.0).sqrt() });
        }
    }

    /// The furniture with joints there is round here. Under a roof one does not see it from the next street; and of what stands in a plant only what one could see
    /// from where one is: nobody looks through the floor of the shop.
    fn survey(&mut self, cam: Vec3, store: &Store) {
        self.near.clear();
        let within = |l: &Floor| {
            let v = l.stands.iter().map(|s| Vec3::from(s.q.pos)).fold((Vec3::MAX, Vec3::MIN), |a, p| (a.0.min(p), a.1.max(p)));
            cam.x > v.0.x - 9.0 && cam.x < v.1.x + 9.0 && cam.z > v.0.z - 9.0 && cam.z < v.1.z + 9.0
        };
        let inside = self.pictures.iter().any(|v| within(&v.floor));
        let halls: Vec<(Arc<Picture>, f32)> = self.pictures.iter().filter_map(|v| Some((v.clone(), v.floor.stands.iter().find(|s| s.q.kind == p::WEIGH_CRADLE)?.q.pos[1]))).collect();
        for cx in ((cam.x - STREET) as i32) >> 5..=((cam.x + STREET) as i32) >> 5 {
            for cz in ((cam.z - STREET) as i32) >> 5..=((cam.z + STREET) as i32) >> 5 {
                let Some(c) = store.col(cx, cz) else { continue };
                let c = c.read();
                // (nobody has seen to the lamps there yet. It would be made by daylight, and then again)
                if !c.lit { continue }
                for q in c.props.iter().filter(|q| rig::of(q.kind).is_some()) {
                    let d = Vec3::from(q.pos) - cam;
                    let mill = self.pictures.iter().any(|v| v.floor.stands.iter().any(|s| s.q.id == q.id));
                    let p = q.pos.map(|v| v.floor() as i32);
                    let street = c.light_at(p[0] & 31, (p[1] + 1).clamp(0, HEIGHT - 1), p[2] & 31) >> 12 >= 14;
                    // (what is under the hall of a plant is only there for whoever is in that house. Everything else one can look down on: from a roof, or with the roofs off)
                    let cellar = mill && halls.iter().any(|(l, y)| l.floor.stands.iter().any(|s| s.q.id == q.id) && q.pos[1] < y - 3.0);
                    let far = if street { STREET } else if self.lidless { 160.0 } else if mill && inside { FAR } else { ALONE };
                    if if cellar { inside && d.length() < FAR } else { d.length() < far } {
                        self.near.push(q.clone());
                    }
                }
            }
        }
        self.near.sort_by(|a, b| (Vec3::from(a.pos) - cam).length_squared().total_cmp(&(Vec3::from(b.pos) - cam).length_squared()));
        self.near.truncate(170);
    }

    /// One material for all of them: the one for loose things, that has been taught to read the sheet.
    fn material(&mut self, loose: &Option<Gd<ShaderMaterial>>) -> Option<Rid> {
        if self.mat.is_none() {
            let mut m = loose.as_ref()?.duplicate_resource();
            m.set_shader(&crate::world::shader("res://shaders/voxel_joint.gdshader").get_shader()?);
            if let Some(t) = &self.sheet {
                m.set_shader_parameter("joints", &t.to_variant());
            }
            self.mat = Some(m);
        }
        self.mat.as_ref().map(|m| m.get_rid())
    }
    /// The sheet, once a frame.
    fn hands_over(&mut self) {
        if self.numbers.is_empty() || self.all.is_empty() {
            return;
        }
        let rows = self.numbers.len() / (WIDE * 4);
        let bytes: Vec<u8> = self.numbers.iter().flat_map(|v| v.to_le_bytes()).collect();
        let Some(i) = Image::create_from_data(WIDE as i32, rows as i32, false, Format::RGBAF, &PackedByteArray::from(bytes)) else { return };
        match &mut self.sheet {
            Some(t) => t.update(&i),
            None => {
                self.sheet = ImageTexture::create_from_image(&i);
                if let (Some(m), Some(t)) = (&mut self.mat, &self.sheet) {
                    m.set_shader_parameter("joints", &t.to_variant());
                }
            }
        }
    }
    /// Where whoever sits in a place of one of them is just now (the forty who go round): the end of their neck.
    pub fn seat(&self, prop: u32, place: u8) -> Option<Affine3A> {
        let later = ((((self.clock - self.heard) / STEP as f64) as f32).clamp(0.0, 1.25) - 1.0) * STEP;
        self.pictures.iter().find_map(|v| v.seat(prop, place, later))
    }
}
fn hide(o: &mut One) {
    if std::mem::take(&mut o.shown) {
        RenderingServer::singleton().instance_set_visible(o.inst, false);
    }
}

/// The sheet, while it is being written.
struct Told {
    out: Vec<f32>,
    /// where the joints of the one that was written last are, from the point each of them is drawn about to its own space, metres
    whole: Vec<Affine3A>,
    many: usize,
}
impl Told {
    fn stands(&mut self, o: &One, j: &Option<Joints>, now: &Now) {
        self.whole.clear();
        // (nought, and what stands still in whatever does not: they are where they were drawn)
        self.whole.extend([Affine3A::IDENTITY; 2]);
        let mut all: Vec<Affine3A> = vec![];
        if let Some(j) = j { j.all(&mut all) }
        // from the drawing to where it is, part by part: what is fixed to something comes after that
        let mut to: Vec<Affine3A> = Vec::with_capacity(o.bones.len());
        for b in &o.bones {
            let under = b.on.and_then(|k| to.get(k as usize)).copied().unwrap_or(Affine3A::IDENTITY);
            let m = match b.how {
                Motion::Joint(id) => j.as_ref().and_then(|j| j.number(id)).and_then(|k| all.get(k)).copied().unwrap_or(under),
                how => match how.pose(now) {
                    Some((by, turn, size)) => under * Affine3A::from_translation(b.at + by) * Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, Vec3::ZERO) * Affine3A::from_translation(-b.at),
                    None => under * Affine3A::from_translation(b.at) * Affine3A::from_scale(Vec3::splat(1e-4)) * Affine3A::from_translation(-b.at),
                },
            };
            to.push(m);
            let w = m * Affine3A::from_translation(b.at);
            self.whole.push(Affine3A { translation: w.translation / 32.0, ..w });
        }
        self.many += self.whole.len();
        for (k, m) in self.whole.iter().enumerate() {
            let i = (o.base + k) * ROW * 4;
            let Some(s) = self.out.get_mut(i..i + 12) else { return };
            let (x, y, z, t) = (m.matrix3.x_axis, m.matrix3.y_axis, m.matrix3.z_axis, m.translation);
            s.copy_from_slice(&[x.x, y.x, z.x, t.x, x.y, y.y, z.y, t.y, x.z, y.z, z.z, t.z]);
        }
    }
    fn lights(&mut self, o: &One, heat: f32) {
        for (k, c) in o.cells.iter().enumerate() {
            let i = (o.base + k) * ROW * 4 + 12;
            let Some(s) = self.out.get_mut(i..i + 8) else { return };
            s.copy_from_slice(&[c[0], c[1], c[2], c[3], heat, 0.0, 0.0, 0.0]);
        }
    }
}

// ---------------------------------------------------------------------------------------- the pieces

/// What lies on a belt or is held by a clamp and is a piece of somebody, whole or pressed: drawn by the fitter, as all of those are (`parts.rs`).
#[derive(Default)]
struct Parts {
    all: FxHashMap<(Place, u32), crate::parts::Bit>,
    lit: FxHashMap<(Place, u32), (Lit, u32)>,
}
impl Parts {
    fn clear(&mut self) {
        self.all.clear();
        self.lit.clear();
    }
    fn show(&mut self, pictures: &[Arc<Picture>], later: f32, cam: Vec3, look: Vec3, parent: &mut Gd<Node3D>, store: &Arc<Store>) {
        let mut here: FxHashSet<(Place, u32)> = Default::default();
        let mut r = Reader::new(store);
        for v in pictures {
            for (l, g) in v.things(later) {
                let What::Part(x, press) = &l.what else { continue };
                let at = Vec3::from(g.at.translation);
                let d = at - cam;
                if d.length() > 40.0 || d.length() > 6.0 && d.dot(look) < -2.0 {
                    continue;
                }
                let k = (v.lot, l.id);
                here.insert(k);
                let b = self.all.entry(k).or_default();
                // (a trunk hangs by the end of its neck, and everything else is held by its middle)
                let trunk = x.seat() == bloom_core::droid::Seat::Torso && press.is_none();
                let put = move |lo: Vec3, hi: Vec3| g.at * Affine3A::from_translation(if trunk { Vec3::new(0.0, -hi.y, 0.0) } else { -(lo + hi) * 0.5 });
                if b.show_pressed(parent, x, press.as_ref(), &put) {
                    let (lit, n) = self.lit.entry(k).or_default();
                    *n += 1;
                    if *n < 3 || *n % 9 == l.id % 9 {
                        lit.feel(&mut r, at + Vec3::Y * 0.2, 0.15, &Air::default());
                        b.lit(lit);
                    }
                }
            }
        }
        self.all.retain(|k, _| here.contains(k));
        self.lit.retain(|k, _| here.contains(k));
    }
}
