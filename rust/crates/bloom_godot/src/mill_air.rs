//! Fire, air and light of the works: everything in it that is neither a block nor a body nor a machine.
//!
//! * What flies ([`Air::machine`], [`Air::vents`]): a score says that it sprays, drips or smokes somewhere, `bloom_mill/src/fly.rs` says what sets out from there,
//!   and here each of these is written once into one of three pools on the card, which flies it from then on by itself (`mill_air.gdshader`, `mill_cloud`,
//!   `mill_pool`). A frame costs what is born in it and nothing else; how much that is falls with the distance and with what the picture is allowed to cost.
//! * What a house is to the air ([`Works`]): where it is closed in, where it burns, what hangs there and shines. Up to four of its fires are the hearths that
//!   everything in the hall answers to (`hearth.gdshaderinc`); they waver, blaze up when something is poured near them, and sink when a door shuts.
//! * Haze, only within the hall (`mill_haze.gdshader`); haloes and cones round lamps (`mill_halo.gdshader`); baths of running metal (`mill_bath.gdshader`) and
//!   the trembling of the air over them; one lamp with a shadow in front of the main furnace, and a few without for the lamps on machines.
//!
//! What flashes ([`Air::glims`]) is for the lamps that weapons have (`blaze.rs`); where there are none, in the studio, it is shown here.

use crate::conv;
use bloom_core::civ::own::mill::{course, numbers};
use bloom_core::world::block::{self, fast, full_opaque, Kind};
use bloom_core::world::chunk::Reader;
use bloom_mill::body::Body;
use bloom_mill::dice::{at as dot, stir};
use bloom_mill::draw::LAMP;
use bloom_mill::fly::{self, Born, Sort, Stuff};
pub use bloom_mill::hall::Cone;
use bloom_mill::hall::{Haze, Hearth};
use bloom_mill::rig::{Frame, Pose, Rig, Spot};
use bloom_mill::score::{Emit, Fx, Score};
use glam::{Affine3A, IVec3, Vec2, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::light_3d::Param;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{BoxMesh, Mesh, MeshInstance3D, MultiMesh, MultiMeshInstance3D, OmniLight3D, PlaneMesh, QuadMesh, RenderingServer, ShaderMaterial, SpotLight3D};
use godot::prelude::*;
use rustc_hash::FxHashMap;

/// How many of each there are at most: hard things, clouds, pools, haloes, lamps of machines, baths over which the air trembles.
const GRAINS: usize = 2560;
const CLOUDS: usize = 1024;
const POOLS: usize = 72;
const HALOES: usize = 64;
const LAMPS: usize = 6;
const SHIMMERS: usize = 3;
/// How many may set out in one frame, whoever sends them.
const BORN: [usize; 2] = [190, 30];
/// So much of the light of the main furnace comes from the lamp that casts shadows, where there is one; the rest goes round corners.
const CASTS: f32 = 0.65;
/// So long a flash counts when nothing more is heard of the machine it belongs to, seconds.
const HOLDS: f32 = 0.12;
/// Beyond this nobody sees a spark.
const FAR: f32 = 46.0;

/// Whoever knows a place: how light it is somewhere (sky, red, green, blue, four bits each), and how high the floor and the roof are there.
pub trait Around {
    fn light(&mut self, p: Vec3) -> u32;
    fn ground(&mut self, p: Vec3) -> (f32, f32);
}
/// A place without blocks: a floor, and one light everywhere.
pub struct Bare(pub f32, pub u32);
impl Around for Bare {
    fn light(&mut self, _: Vec3) -> u32 { self.1 }
    fn ground(&mut self, _: Vec3) -> (f32, f32) { (self.0, 1e3) }
}
/// The world.
pub struct Blocks<'a>(pub Reader<'a>);
impl Around for Blocks<'_> {
    fn light(&mut self, p: Vec3) -> u32 {
        let c = p.floor().as_ivec3();
        self.0.light(c.x, c.y, c.z) as u32
    }
    fn ground(&mut self, p: Vec3) -> (f32, f32) {
        let c = p.floor().as_ivec3();
        // (through a grate it goes on to the deck below)
        let (mut floor, mut roof) = (p.y - 20.0, p.y + 24.0);
        for y in (c.y - 20..=c.y).rev() {
            let s = self.0.get(c.x, y, c.z);
            let k = fast()[block::id(s) as usize].kind;
            if s == block::AIR || k == Kind::Glass { continue; }
            let top = if k == Kind::Liquid { Some(0.88) } else { block::stand_height(s) };
            if let Some(h) = top.map(|h| y as f32 + h).filter(|h| *h <= p.y + 0.30) { floor = h; break; }
        }
        for y in c.y + 1..c.y + 24 {
            if full_opaque(self.0.get(c.x, y, c.z)) { roof = y as f32; break; }
        }
        (floor, roof)
    }
}

/// What a works is to the air. Whoever knows the building says it once, when one comes near; everything is where it is in the world.
#[derive(Clone, Debug, Default)]
pub struct Works {
    /// the hall, corner to corner: soot and firelight keep to it
    pub lo: Vec3,
    pub hi: Vec3,
    /// how thick the air is in it: 1 as in a foundry
    pub fume: f32,
    /// the slab under which the fires burn, and the shaft in it (x, z of two corners): over it only whoever stands in the shaft, or near its edge, is lit by them
    pub slab: Option<(f32, [f32; 4])>,
    /// it gets thinner between these two heights, for whoever climbs: up there a third of it is left. (Nought and nought: it does not)
    pub thins: [f32; 2],
    /// the first is the main furnace
    pub fires: Vec<Hearth>,
    /// which way the mouth of the main furnace looks
    pub mouth: Vec3,
    pub baths: Vec<Bath>,
    pub lamps: Vec<Cone>,
    pub vents: Vec<Vent>,
}
/// Running metal seen from above: the middle of its surface, half as wide and deep, how hot it is as a whole.
#[derive(Clone, Copy, Debug)]
pub struct Bath { pub at: Vec3, pub half: Vec2, pub heat: f32 }
/// Something that comes out of the house itself: fire in a grate, a leak, a chimney, a flare. Fire and smoke go on, everything else has the rhythm of a leak.
#[derive(Clone, Copy, Debug)]
pub struct Vent { pub at: Vec3, pub way: Vec3, pub what: Fx, pub much: f32 }

impl Works {
    /// One of the two houses (`civ/own/mill/numbers.rs`), whose own room lies so in the world (`course::in_the_world`): the mouth of the furnace, the pit under the
    /// shaft, the wheel and the anvil, and over whoever hangs in a bay the light that never goes out. The shaft is open from the fire to the street, so all of that is one
    /// air; but it is thickest at the bottom.
    pub fn of(house: u8, room: Affine3A) -> Works {
        let (h, l) = (numbers::house(house), course::layout(house));
        let p = |v: Vec3| room.transform_point3(v);
        let hall = h.hall as f32 + 1.0;
        let (a, b) = (p(Vec3::new(1.0, hall, 1.0)), p(Vec3::new(h.w as f32 - 1.0, 0.0, h.d as f32 - 1.0)));
        let mut w = Works { lo: a.min(b), hi: a.max(b), fume: 1.0, thins: [p(Vec3::Y * (hall + 19.0)).y, p(Vec3::Y * (hall + 32.0)).y], mouth: Vec3::X, ..Default::default() };
        let before = |id: &str, up: f32, far: f32| l.machine(id).map(|m| (m.spot([0.0, up, -far]), room.transform_vector3(m.at.transform_vector3(Vec3::NEG_Z))));
        // (a fire stands before the thing it burns in: what is inside of it lights nobody)
        if let Some((q, way)) = before("furnace", 2.3, 4.8) {
            w.mouth = way;
            w.fires.push(Hearth { at: p(q), reach: 40.0, power: 1.4, seed: 1, ..Default::default() });
        }
        let (c, d) = (p(Vec3::new(h.sh.0 as f32, 0.0, h.sh.1 as f32)), p(Vec3::new(h.sh.2 as f32 + 1.0, 0.0, h.sh.3 as f32 + 1.0)));
        // (in the middle of it: its underside belongs to the foundry)
        w.slab = h.decks.last().map(|f| (p(Vec3::Y * (*f as f32 + 0.5)).y, [c.x.min(d.x), c.z.min(d.z), c.x.max(d.x), c.z.max(d.z)]));
        let r = h.pit();
        let mid = Vec3::new((r.0 + r.2 + 1) as f32 * 0.5, hall, (r.1 + r.3 + 1) as f32 * 0.5);
        w.fires.push(Hearth { at: p(mid + Vec3::Y * 0.4), reach: 42.0, power: 1.0, seed: 2, ..Default::default() });
        for (id, up, far, power, reach, seed) in [("cast", 1.6, 0.6, 0.45, 18.0, 3), ("forge", 1.7, 0.8, 0.35, 15.0, 4)] {
            if let Some((q, _)) = before(id, up, far) { w.fires.push(Hearth { at: p(q), reach, power, seed, ..Default::default() }); }
        }
        // ---- what comes up out of the pit goes on up the shaft. (Its embers lie three deep)
        for (x, z, what, much) in [(-1.6, 0.8, Fx::Embers, 2.2), (1.2, -1.0, Fx::Embers, 1.8), (0.4, 0.6, Fx::Smoke, 2.6), (-0.8, -0.6, Fx::Fire, 2.0), (1.5, 1.1, Fx::Fire, 1.6)] {
            w.vents.push(Vent { at: p(mid + Vec3::new(x, -2.9, z)), way: Vec3::Y, what, much });
        }
        // ---- the lights over the bays (`mill.rs`, `lamps`): warm, but on the floor with the tiles
        for (i, f) in h.decks.iter().enumerate().skip(1) {
            for b in h.bays {
                let q = Vec3::new(b.mid.0, 0.0, b.mid.1) + numbers::way(b.dir) * 2.0;
                let q = Vec3::new(q.x.floor() + 0.5, *f as f32 + 6.4, q.z.floor() + 0.5);
                w.lamps.push(Cone { at: p(q), way: Vec3::NEG_Y, hue: if i == 3 { [0.45, 0.62, 1.0] } else { [1.0, 0.46, 0.13] }, power: 0.8, reach: 5.5, wide: 0.45 });
            }
        }
        w
    }
    /// How thick it is for somebody at this height.
    pub fn thick(&self, y: f32) -> f32 {
        let [a, b] = self.thins;
        let t = if b > a { ((y - a) / (b - a)).clamp(0.0, 1.0) } else { 0.0 };
        self.fume * (1.0 - 0.67 * t * t * (3.0 - 2.0 * t))
    }
    /// The place in which pictures of a single machine are taken (`Room::works` in `bloom_mill/src/draw.rs`): a furnace to the left and in front of it, a lamp high on
    /// the right.
    pub fn bay(o: Vec3) -> Works {
        let r = bloom_mill::draw::Room::works();
        let Some(h) = r.hall else { return Works::default() };
        Works {
            lo: o + Vec3::new(-40.0, -0.5, -40.0), hi: o + Vec3::new(40.0, 14.0, 40.0), fume: h.haze.thick / Haze::default().thick, mouth: Vec3::new(-0.6, 0.1, 0.8),
            fires: h.fires.iter().map(|(f, _)| Hearth { at: f.at + o, ..*f }).collect(), ..Default::default()
        }
    }
}

/// One machine and one step of its time.
pub struct Step<'a> {
    /// which one: so that no two spray alike
    pub key: u64,
    pub rig: &'a Rig,
    pub pose: &'a Pose,
    pub frame: &'a Frame,
    pub who: &'a [Body],
    pub score: Option<&'a Score>,
    /// from when to when, in seconds of its score
    pub from: f32,
    pub to: f32,
    /// a clock of its own, for what it lets go by itself (`fly::leaks`): nought, and it lets nothing go
    pub run: f32,
    /// where it stands
    pub at: Affine3A,
}
/// A flash: where, its colour, how strong, how far it reaches.
pub type Glim = (Vec3, [f32; 3], f32, f32);

/// Places on the card for so many things of one sort.
struct Pool { node: Gd<MultiMeshInstance3D>, mesh: Gd<MultiMesh>, until: Vec<f32>, next: usize, top: usize, shown: usize }
impl Pool {
    fn new(on: &mut Gd<Node3D>, shape: &Gd<Mesh>, mat: &Gd<ShaderMaterial>, most: usize) -> Pool {
        let mut mesh = MultiMesh::new_gd();
        mesh.set_transform_format(TransformFormat::TRANSFORM_3D);
        mesh.set_use_custom_data(true);
        mesh.set_mesh(shape);
        mesh.set_instance_count(most as i32);
        mesh.set_visible_instance_count(0);
        // (or the engine looks through all of them every time to see how far they reach; and where they are only the shader knows)
        mesh.set_custom_aabb(everywhere());
        let mut node = MultiMeshInstance3D::new_alloc();
        node.set_multimesh(&mesh);
        node.set_material_override(mat);
        node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        node.set_custom_aabb(everywhere());
        node.set_visible(false);
        node.set_as_top_level(true);
        on.add_child(&node);
        Pool { node, mesh, until: vec![-1.0; most], next: 0, top: 0, shown: 0 }
    }
    /// One more, where there is room; if there is none, not.
    fn put(&mut self, now: f32, until: f32, b: &Born, t: f32, light: f32) {
        while self.next < self.until.len() && self.until[self.next] > now { self.next += 1; }
        let i = self.next;
        if i >= self.until.len() { return; }
        self.next += 1;
        self.until[i] = until;
        self.top = self.top.max(i + 1);
        let v = |a: f32, b: f32, c: f32| Vector3::new(a, b, c);
        self.mesh.set_instance_transform(i as i32, Transform3D::new(Basis::from_cols(conv::v3(b.vel), v(b.life, b.size[0], b.size[1]), v(b.fall, b.drag, b.hit)), conv::v3(b.at)));
        self.mesh.set_instance_custom_data(i as i32, Color::from_rgba(t, b.what as u8 as f32 + b.seed.clamp(0.0, 0.999), light, 0.0));
    }
    /// Nothing is about any more.
    fn clear(&mut self) {
        self.until.fill(-1.0);
        for i in 0..self.top { self.mesh.set_instance_custom_data(i as i32, Color::from_rgba(-1e6, 0.0, 0.0, 0.0)); }
    }
    /// Before anything is born in a frame, and after.
    fn begin(&mut self) {
        self.next = 0;
    }
    fn finish(&mut self, now: f32) {
        while self.top > 0 && self.until[self.top - 1] <= now { self.top -= 1; }
        // (a few at a time, so that it is not said every frame)
        let n = if self.top == 0 { 0 } else { self.top.next_multiple_of(64).min(self.until.len()) };
        if n != self.shown {
            self.mesh.set_visible_instance_count(n as i32);
            if (n == 0) != (self.shown == 0) { self.node.set_visible(n > 0); }
            self.shown = n;
        }
    }
}
fn everywhere() -> Aabb {
    Aabb { position: Vector3::new(-1e5, -1e3, -1e5), size: Vector3::new(2e5, 3e3, 2e5) }
}

struct Nodes {
    grains: Pool,
    clouds: Pool,
    pools: Pool,
    haloes: (Gd<MultiMeshInstance3D>, Gd<MultiMesh>, usize),
    haze: (Gd<MeshInstance3D>, Gd<ShaderMaterial>),
    lamps: Vec<(Gd<OmniLight3D>, bool)>,
    spot: Gd<SpotLight3D>,
    shimmers: Vec<Gd<MeshInstance3D>>,
    baths: Vec<Gd<MeshInstance3D>>,
}
/// The shaders of all this, made once. (What is drawn with them hangs there, hidden, as soon as a works or a lamp is near: so the card has long made ready when the
/// first spark flies.)
pub fn materials() -> Vec<Gd<ShaderMaterial>> {
    crate::kept::materials("mill air", || {
        let mut v = ["mill_air", "mill_cloud", "mill_pool", "mill_halo", "mill_haze", "mill_bath", "mill_shimmer"].map(|n| crate::world::shader(&format!("res://shaders/{n}.gdshader"))).to_vec();
        // the air that trembles first (it knows only what is solid), then the haze over everything; then what lies on the floor, then clouds, and light over it all
        for (i, p) in [(6, -26), (4, -24), (2, -7), (1, 3), (3, 6)] { v[i].set_render_priority(p); }
        // the table of what flies: the same numbers as in the pictures of the crate
        let mut t = PackedVector4Array::new();
        for s in Stuff::ALL {
            let f = s.flight();
            t.push(Vector4::new(f.sort as u8 as f32, f.stray, f.keep[0], f.keep[1]));
            t.push(Vector4::new(f.hot[0], f.hot[1], f.streak, f.solid));
            t.push(Vector4::new(f.from[0], f.from[1], f.from[2], 0.0));
            t.push(Vector4::new(f.to[0], f.to[1], f.to[2], 0.0));
        }
        for m in v.iter_mut().take(3) { m.set_shader_parameter("kinds", &t.to_variant()); }
        v
    })
}
impl Nodes {
    fn new(on: &mut Gd<Node3D>) -> Nodes {
        let m = materials();
        let mut cube = BoxMesh::new_gd();
        cube.set_size(Vector3::ONE);
        let cube: Gd<Mesh> = cube.upcast();
        let mut card = QuadMesh::new_gd();
        card.set_size(Vector2::ONE);
        let card: Gd<Mesh> = card.upcast();
        let sheet = |on: &mut Gd<Node3D>, mat: &Gd<ShaderMaterial>| {
            let mut n = MeshInstance3D::new_alloc();
            n.set_mesh(&card);
            n.set_material_override(mat);
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            n.set_custom_aabb(everywhere());
            n.set_visible(false);
            n.set_as_top_level(true);
            on.add_child(&n);
            n
        };
        let haze = sheet(on, &m[4]);
        let shimmers = (0..SHIMMERS).map(|_| sheet(on, &m[6])).collect();
        let mut hm = MultiMesh::new_gd();
        hm.set_transform_format(TransformFormat::TRANSFORM_3D);
        hm.set_mesh(&card);
        hm.set_instance_count(HALOES as i32);
        hm.set_visible_instance_count(0);
        hm.set_custom_aabb(everywhere());
        let mut hn = MultiMeshInstance3D::new_alloc();
        hn.set_multimesh(&hm);
        hn.set_material_override(&m[3]);
        hn.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        hn.set_custom_aabb(everywhere());
        hn.set_as_top_level(true);
        on.add_child(&hn);
        let lamps = (0..LAMPS).map(|_| {
            let mut l = OmniLight3D::new_alloc();
            l.set_visible(false);
            l.set_param(Param::SPECULAR, 0.1);
            // (soft near by: a lamp a hand's breadth off a face is not to burn it white)
            l.set_param(Param::ATTENUATION, 0.6);
            l.set_as_top_level(true);
            on.add_child(&l);
            (l, false)
        }).collect();
        let mut spot = SpotLight3D::new_alloc();
        spot.set_visible(false);
        spot.set_shadow(true);
        spot.set_param(Param::SPECULAR, 0.1);
        spot.set_param(Param::SPOT_ANGLE, 62.0);
        spot.set_param(Param::SPOT_ATTENUATION, 0.5);
        spot.set_param(Param::ATTENUATION, 0.7);
        spot.set_param(Param::SHADOW_BIAS, 0.06);
        spot.set_param(Param::SHADOW_NORMAL_BIAS, 1.4);
        spot.set_as_top_level(true);
        on.add_child(&spot);
        Nodes {
            grains: Pool::new(on, &cube, &m[0], GRAINS),
            clouds: Pool::new(on, &cube, &m[1], CLOUDS),
            pools: Pool::new(on, &card, &m[2], POOLS),
            haloes: (hn, hm, 0), haze: (haze, m[4].clone()), lamps, spot, shimmers, baths: vec![],
        }
    }
}

/// One of the fires that are felt just now: which of the house's, how much of it has come in (none comes or goes at a stroke), its door, its pour.
#[derive(Clone, Copy, Debug)]
struct Felt { i: usize, k: f32, open: f32, pour: f32 }

#[derive(Default)]
pub struct Air {
    nodes: Option<Nodes>,
    /// the clock of everything that flies; and how long this frame is
    clock: f32,
    dt: f32,
    eye: Vec3,
    fine: usize,
    calm: bool,
    works: Option<Works>,
    /// (the house has changed: its baths have to be laid anew)
    moved: bool,
    felt: Vec<Felt>,
    /// what somebody wants of a fire: how far its door is open, how much is poured before it
    wants: FxHashMap<usize, (f32, f32)>,
    fresh: Vec<Born>,
    emits: Vec<Emit>,
    /// how many have set out in this frame, hard and soft
    born: [usize; 2],
    /// what flashes in this frame
    pub glims: Vec<Glim>,
    /// lamps on machines, this frame: which, where, colour times how brightly it burns, how far it is seen by
    lamps: Vec<(u64, Vec3, [f32; 3], f32)>,
    /// how brightly each was seen to burn last, for whoever cannot do with things that flicker
    burnt: FxHashMap<u64, f32>,
    /// where the floor and the roof are under and over a place, for a few seconds
    floors: FxHashMap<IVec3, (f32, f32, f32)>,
    /// where something is poured, this frame, and how much
    pours: Vec<(Vec3, f32)>,
    /// what each machine lit up and poured when it was last worked out, and until when that counts: one that is far off is not worked out in every frame, and an arc
    /// that is only there in every second would strobe
    flashes: Vec<(u64, Glim, f32)>,
    flows: Vec<(u64, Vec3, f32, f32)>,
    murk: f32,
    /// (there is nobody else to show what flashes)
    pub alone: bool,
    told: [Vector4; HEARTHS.len()],
    said: bool,
    /// of whom the last picture of one moment was, and of which
    last: Option<(u64, f32)>,
}

impl Air {
    /// Once a frame, before anything else is said. `dt` nought: time stands still. `fine` 0..3 as in the settings.
    pub fn begin(&mut self, dt: f32, eye: Vec3, fine: usize, calm: bool) {
        (self.dt, self.eye, self.fine, self.calm) = (dt, eye, fine.min(3), calm);
        self.clock += dt;
        // (the card counts in small numbers, and after an hour a spark would begin to stutter: so it is nought again as soon as there is nothing in the air)
        if self.clock > 3600.0 && self.nodes.as_ref().is_none_or(|n| n.grains.top + n.clouds.top + n.pools.top == 0) {
            self.clock = 0.0;
            self.floors.clear();
            self.flashes.clear();
            self.flows.clear();
            if let Some(n) = &mut self.nodes { for p in [&mut n.grains, &mut n.clouds, &mut n.pools] { p.top = p.until.len(); p.clear(); p.top = 0; } }
        }
        self.born = [0; 2];
        self.glims.clear();
        self.lamps.clear();
        self.pours.clear();
        if self.floors.len() > 400 { let now = self.clock; self.floors.retain(|_, f| f.2 > now); }
        if let Some(n) = &mut self.nodes { n.grains.begin(); n.clouds.begin(); n.pools.begin(); }
    }
    /// The works that is near enough to be seen, or none. (To be said when that changes, and not every frame: everything in it begins anew.)
    pub fn house(&mut self, w: Option<Works>) {
        if w.is_some() || self.works.is_some() { self.moved = true; }
        self.works = w;
        self.felt.clear();
        self.wants.clear();
    }
    pub fn near(&self) -> Option<&Works> {
        self.works.as_ref()
    }
    /// One of its fires: how far its door is open from now on, 0..1, and how much is being poured in front of it.
    pub fn stoke(&mut self, fire: usize, open: f32, pour: f32) {
        self.wants.insert(fire, (open, pour));
    }
    /// How thick the air is where the eye is, 0..1; and how brightly the nearest fire burns.
    pub fn fume(&self) -> (f32, f32) {
        let Some(w) = &self.works else { return (0.0, 1.0) };
        let out = (w.lo - self.eye).max(self.eye - w.hi).max_element();
        let gain = self.felt.first().and_then(|f| w.fires.get(f.i)).map_or(1.0, |h| h.gain(self.clock, self.calm));
        (w.thick(self.eye.y) * (1.0 - out / 1.5).clamp(0.0, 1.0), gain)
    }
    /// How many of what sets out there are worth the trouble. Large things are seen from farther off.
    fn share(&self, at: Vec3, much: f32) -> f32 {
        let far = at.distance(self.eye) / much.max(1.0).sqrt();
        if far > FAR { return 0.0; }
        [0.35, 0.6, 1.0, 1.0][self.fine] * (1.15 - far / FAR).clamp(0.15, 1.0).powf(1.5)
    }

    /// What one machine sprays, drips, breathes and lights up in one step of its time.
    pub fn machine(&mut self, s: &Step, around: &mut dyn Around) {
        let mid = Vec3::from(s.at.translation) + Vec3::Y * 1.8;
        if mid.distance(self.eye) > FAR + 8.0 { return; }
        let place = |q: Spot, way: Vec3| { let x = s.at * s.rig.frame(q, s.pose, s.who, &s.frame.bones, 0); (Vec3::from(x.translation), x.transform_vector3(way).normalize_or(Vec3::Y)) };
        let mut emits = std::mem::take(&mut self.emits);
        self.flashes.retain(|f| f.0 != s.key);
        self.flows.retain(|f| f.0 != s.key);
        // ---- what the score has it do
        if let Some(c) = s.score {
            if self.dt > 0.0 && s.to > s.from {
                for (n, e) in c.fx.iter().enumerate().filter(|(_, e)| s.to >= e.t && s.from <= e.t + e.long) {
                    let from = self.fresh.len();
                    let share = self.share(place(e.at, e.way).0, e.much);
                    if share > 0.0 { self.births(e, s.key.wrapping_mul(31) ^ n as u64 * 7919 + 1, s.from, s.to, share, &mut |q, w, _| place(q, w), around); }
                    // (seconds of its score are not seconds of ours: it may run slower)
                    let (t0, k) = (self.clock - self.dt, self.dt / (s.to - s.from));
                    self.fresh[from..].iter_mut().for_each(|b| b.t = t0 + (b.t - s.from) * k);
                }
            }
            let until = self.clock + HOLDS;
            for g in fly::glims(c, s.to, self.calm, &mut |q, w, _| place(q, w)) { self.flashes.push((s.key, g, until)); }
            for e in c.flying(s.to).filter(|e| e.what == Fx::Pour) { let p = place(e.at, e.way).0; self.flows.push((s.key, p, e.much, until)); }
        }
        // ---- what it lets go by itself
        if s.run > 0.0 {
            emits.clear();
            fly::leaks(s.rig, s.key, s.run, &mut emits);
            let dt = self.dt;
            for (n, e) in emits.iter().enumerate().filter(|(_, e)| s.run >= e.t && s.run - dt <= e.t + e.long) {
                let share = self.share(place(e.at, e.way).0, 1.0);
                let from = self.fresh.len();
                if share > 0.0 && dt > 0.0 { self.births(e, s.key.wrapping_mul(37) ^ n as u64 * 6121 + 3, s.run - dt, s.run, share, &mut |q, w, _| place(q, w), around); }
                let k = self.clock - s.run;
                self.fresh[from..].iter_mut().for_each(|b| b.t += k);
            }
        }
        self.emits = emits;
        // ---- its lamps
        for (i, (l, k)) in s.rig.lamps.iter().zip(&s.pose.lamp).enumerate() {
            let at = Vec3::from((s.at * s.frame.bones[l.bone as usize]).transform_point3(l.at));
            self.lamp(s.key ^ (i as u64) << 48, at, l.rgb.map(|c| c * k.max(0.0)), l.reach);
        }
    }
    /// Something on a machine, or in somebody's hand, that gives light: which one, where, its colour times how brightly it burns, how far it is seen by.
    pub fn lamp(&mut self, key: u64, at: Vec3, hue: [f32; 3], reach: f32) {
        let k = hue[0].max(hue[1]).max(hue[2]);
        let mut hue = hue;
        if self.calm {
            // (who has asked for no flicker sees a lamp go down slowly, and come up slowly)
            let was = self.burnt.entry(key).or_insert(k);
            *was += (k - *was) * (self.dt * 1.2).min(1.0);
            let f = if k > 1e-3 { *was / k } else { 0.0 };
            hue = hue.map(|c| c * f);
        }
        if k > 0.02 && at.distance(self.eye) < FAR { self.lamps.push((key, at, hue, reach)); }
    }
    #[allow(clippy::too_many_arguments)]
    fn births(&mut self, e: &Emit, n: u64, t0: f32, t1: f32, share: f32, place: fly::Place, around: &mut dyn Around) {
        let (floors, now) = (&mut self.floors, self.clock);
        // (asked once for every place, and not for every grain)
        let mut ground = |p: Vec3| {
            let c = (p * 2.0).floor().as_ivec3();
            if let Some(f) = floors.get(&c).filter(|f| f.2 > now) { return (f.0, f.1); }
            let g = around.ground(p);
            floors.insert(c, (g.0, g.1, now + 4.0));
            g
        };
        fly::births(e, n, t0, t1, share, place, &mut ground, &mut self.fresh);
    }
    /// What the house itself lets go, near the eye.
    fn vents(&mut self, around: &mut dyn Around) {
        let Some(w) = self.works.take() else { return };
        for (n, v) in w.vents.iter().enumerate() {
            let share = self.share(v.at, v.much);
            if share <= 0.0 { continue; }
            let own = 0x7E57 ^ (n as u64) << 24;
            let Some((t, long, much)) = fly::breath(v.what, own, self.clock) else { continue };
            // (fire and smoke never stop: for them it is one breath from the beginning of time)
            let goes_on = matches!(v.what, Fx::Fire | Fx::Smoke | Fx::Embers | Fx::Pour);
            let (t, long, much) = if goes_on { (-10.0, 1e9, v.much) } else { (t, long, much * v.much) };
            let e = Emit { t, long, what: v.what, at: Spot::At(v.at), way: v.way, much };
            let (t0, t1) = (self.clock - self.dt, self.clock);
            if t1 < e.t || t0 > e.t + e.long { continue; }
            if self.dt > 0.0 { self.births(&e, own, t0, t1, share, &mut |q, w, _| (match q { Spot::At(p) => p, _ => Vec3::ZERO }, w), around); }
            if let Some(q) = v.what.shines().filter(|_| v.at.distance(self.eye) < 30.0) {
                let k = if self.calm { 1.0 - q.flicker * 0.4 } else { 1.0 - q.flicker * (0.5 + 0.5 * stir(self.clock * 7.0, own)) };
                self.glims.push((v.at + v.way * 0.4, q.hue, q.power * k * much.clamp(0.2, 2.5).sqrt() * 0.7, q.reach));
            }
            if v.what == Fx::Pour { self.pours.push((v.at, much)); }
        }
        // ---- what stands under the roof all day: large, slow, hardly to be seen
        if w.fume > 0.5 && self.fine > 0 && self.dt > 0.0 && self.eye.y < w.hi.y && self.eye.cmpge(w.lo - 6.0).all() && self.eye.cmple(w.hi + 6.0).all() {
            self.murk += self.dt * 0.9;
            while self.murk >= 1.0 {
                self.murk -= 1.0;
                let r = |k: i32| dot((self.clock * 977.0) as i32, k, 0x5007);
                let at = Vec3::new((self.eye.x + (r(1) - 0.5) * 44.0).clamp(w.lo.x + 1.5, w.hi.x - 1.5), w.hi.y - 1.2 - r(3) * 3.0, (self.eye.z + (r(2) - 0.5) * 44.0).clamp(w.lo.z + 1.5, w.hi.z - 1.5));
                let f = Stuff::Murk.flight();
                self.fresh.push(Born { what: Stuff::Murk, t: self.clock, at, vel: Vec3::new(r(4) - 0.5, 0.0, r(5) - 0.5) * f.fast[1], life: f.life[0] + (f.life[1] - f.life[0]) * r(6), size: f.size, fall: f.fall, drag: f.drag, hit: 6.0, seed: r(7) * 0.999 });
            }
        }
        self.works = Some(w);
    }

    /// The four fires that count most from here; none comes or goes at a stroke.
    fn hearths(&mut self) -> [(Hearth, f32); 4] {
        let none = (Hearth { reach: 0.0, power: 0.0, ..Default::default() }, 0.0);
        let mut out = [none; 4];
        let Some(w) = &self.works else { return out };
        let worth = |h: &Hearth| h.power * (1.0 - h.at.distance(self.eye) / (h.reach * 2.2)).max(0.0);
        let mut best: Vec<usize> = (0..w.fires.len()).filter(|i| worth(&w.fires[*i]) > 0.0).collect();
        best.sort_by(|a, b| worth(&w.fires[*b]).total_cmp(&worth(&w.fires[*a])));
        best.truncate(4);
        let dt = self.dt;
        for f in &mut self.felt {
            let h = &w.fires[f.i];
            f.k = (f.k + dt * if best.contains(&f.i) { 1.2 } else { -1.2 }).clamp(0.0, 1.0);
            let (open, mut pour) = self.wants.get(&f.i).copied().unwrap_or((h.open, h.pour));
            // (whatever is poured near a fire is part of it)
            for (at, much) in &self.pours { if at.distance(h.at) < 9.0 { pour = pour.max(much.min(1.4)); } }
            f.open += (open - f.open) * (dt * 2.2).min(1.0);
            f.pour += (pour - f.pour) * (dt * if pour > f.pour { 3.5 } else { 1.1 }).min(1.0);
        }
        self.felt.retain(|f| f.k > 0.0 || best.contains(&f.i));
        let first = self.felt.is_empty();
        for i in best {
            if self.felt.len() < 4 && self.felt.iter().all(|f| f.i != i) { let h = &w.fires[i]; self.felt.push(Felt { i, k: if first { 1.0 } else { 0.01 }, open: h.open, pour: h.pour }); }
        }
        // (the main furnace first, if it is felt at all: part of its light comes from a lamp of its own)
        self.felt.sort_by_key(|f| f.i != 0);
        for (o, f) in out.iter_mut().zip(&self.felt) {
            let h = Hearth { open: f.open, pour: f.pour, ..w.fires[f.i] };
            *o = (Hearth { power: h.power * f.k, ..h }, 1.0 + (h.gain(self.clock, self.calm) - 1.0) * f.k);
        }
        out
    }

    /// All that has been said goes to the card. Everything else must have been said before.
    pub fn finish(&mut self, on: &mut Gd<Node3D>, around: &mut dyn Around) {
        let now = self.clock;
        self.flashes.retain(|f| f.2 >= now);
        self.flows.retain(|f| f.3 >= now);
        self.glims.extend(self.flashes.iter().map(|f| f.1));
        self.pours.extend(self.flows.iter().map(|f| (f.1, f.2)));
        self.vents(around);
        // (as long as nobody has asked for anything there is nothing here at all)
        if self.nodes.is_none() {
            // (it is drawn where it is in the world, wherever whoever shows it stands)
            if self.fresh.is_empty() && self.works.is_none() && self.lamps.is_empty() { return; }
            self.nodes = Some(Nodes::new(on));
            self.told = [Vector4::new(f32::NAN, 0.0, 0.0, 0.0); HEARTHS.len()];
        }
        let fires = self.hearths();
        let Some(mut n) = self.nodes.take() else { return };
        // ---- whoever has set out
        let now = self.clock;
        for b in self.fresh.drain(..) {
            let sort = b.what.flight().sort;
            let soft = matches!(sort, Sort::Puff | Sort::Flame);
            if sort != Sort::Flat {
                let i = soft as usize;
                if self.born[i] >= BORN[i] { continue; }
                self.born[i] += 1;
            }
            let light = around.light(b.at + Vec3::Y * 0.05) as f32;
            let until = b.t + b.life;
            match sort { Sort::Flat => &mut n.pools, _ if soft => &mut n.clouds, _ => &mut n.grains }.put(now, until, &b, b.t, light);
        }
        n.grains.finish(now);
        n.clouds.finish(now);
        n.pools.finish(now);
        // ---- the fires everything answers to
        let mut rs = RenderingServer::singleton();
        rs.global_shader_parameter_set("works_clock", &now.to_variant());
        let v4 = |v: Vec3, w: f32| Vector4::new(v.x, v.y, v.z, w);
        let w = self.works.as_ref();
        let main = w.and_then(|w| w.fires.first().map(|h| (h, w.mouth))).filter(|(h, _)| self.fine >= 2 && h.at.distance(self.eye) < 34.0 && self.felt.first().is_some_and(|f| f.i == 0));
        let thick = w.map_or(0.0, |w| w.thick(self.eye.y)) * Haze::default().thick;
        let says = [
            v4(fires[0].0.at, fires[0].1), v4(fires[1].0.at, fires[1].1), v4(fires[2].0.at, fires[2].1), v4(fires[3].0.at, fires[3].1),
            Vector4::new(fires[0].0.reach, fires[1].0.reach, fires[2].0.reach, fires[3].0.reach), Vector4::new(fires[0].0.power, fires[1].0.power, fires[2].0.power, fires[3].0.power),
            v4(w.map_or(Vec3::ZERO, |w| w.lo), if main.is_some() { CASTS } else { 0.0 }), v4(w.map_or(Vec3::ZERO, |w| w.hi), thick),
            w.and_then(|w| w.slab).map_or(Vector4::ZERO, |s| Vector4::new(s.1[0], s.1[1], s.1[2], s.1[3])), Vector4::new(w.and_then(|w| w.slab).map_or(1e6, |s| s.0), 0.0, 0.0, 0.0),
        ];
        // (whoever has no house says nothing about its fires: somebody else may have one. But whoever has just left it says so)
        if w.is_some() || self.said {
            for ((name, v), was) in HEARTHS.iter().zip(says).zip(&mut self.told) {
                if *was != v { *was = v; rs.global_shader_parameter_set(*name, &v.to_variant()); }
            }
            self.said = w.is_some();
        }
        // ---- the air of the hall: a sheet before the picture, where one can afford it (or else the fog of the world does it, `sky.rs`)
        let hazy = self.fine > 0 && w.is_some_and(|w| w.fume > 0.0 && (w.lo - self.eye).max(self.eye - w.hi).max_element() < 90.0);
        n.haze.0.set_visible(hazy);
        // ---- lamps on machines: a light without a shadow for the nearest, and a halo for each
        let eye = self.eye;
        self.lamps.sort_unstable_by(|a, b| a.1.distance_squared(eye).total_cmp(&b.1.distance_squared(eye)));
        let few = [2, 4, LAMPS, LAMPS][self.fine];
        // (whoever comes next in line is where the last of them has faded: so none goes out at a stroke because one has taken a step)
        let cut = self.lamps.get(few).map_or(26.0, |q| q.1.distance(eye)).min(26.0);
        let flashes = if self.alone { self.glims.len().min(3) } else { 0 };
        self.glims.sort_unstable_by(|a, b| (b.2 * b.3 / (1.0 + b.0.distance(eye) * 0.25)).total_cmp(&(a.2 * a.3 / (1.0 + a.0.distance(eye) * 0.25))));
        for (i, (l, was)) in n.lamps.iter_mut().enumerate() {
            let q = if i < flashes { self.glims.get(i).copied() } else { self.lamps.get(i - flashes).filter(|_| i < few).map(|q| (q.1, q.2, LAMP * ((cut - q.1.distance(eye)) / 2.0).clamp(0.0, 1.0), q.3)).filter(|q| q.2 > 0.0) };
            if q.is_some() != *was { *was = q.is_some(); l.set_visible(*was); }
            if let Some((at, hue, power, reach)) = q {
                l.set_position(conv::v3(at));
                let g = |v: f32| v.max(0.0).powf(1.0 / 2.2);
                l.set_color(Color::from_rgb(g(hue[0]), g(hue[1]), g(hue[2])));
                l.set_param(Param::ENERGY, power);
                l.set_param(Param::RANGE, reach);
            }
        }
        let mut k = 0;
        if self.fine > 0 && thick > 0.0 {
            let hang = w.iter().flat_map(|w| w.lamps.iter()).filter(|l| l.at.distance(eye) < 60.0);
            for l in self.lamps.iter().map(|(_, at, hue, reach)| Cone::small(*at, *hue, *reach)).chain(hang.copied()).take(HALOES) {
                let c = l.hue.map(|c| c * l.power);
                let v = |a: Vec3| conv::v3(a);
                n.haloes.1.set_instance_transform(k, Transform3D::new(Basis::from_cols(Vector3::new(c[0], c[1], c[2]), v(l.way), Vector3::new(l.reach, l.wide, thick * 9.0)), v(l.at)));
                k += 1;
            }
        }
        if k as usize != n.haloes.2 { n.haloes.2 = k as usize; n.haloes.1.set_visible_instance_count(k); n.haloes.0.set_visible(k > 0); }
        // ---- one lamp with a shadow, at the mouth of the main furnace
        n.spot.set_visible(main.is_some());
        if let Some((h, mouth)) = main {
            let gain = self.felt.first().map_or(1.0, |f| f.k * Hearth { open: f.open, pour: f.pour, ..*h }.gain(now, self.calm));
            // (it leaps a little: shadows of hooks go up and down the wall)
            let leap = if self.calm { Vec3::ZERO } else { Vec3::new(stir(now * 2.1, 5), stir(now * 2.9, 6), stir(now * 1.7, 7)) * 0.10 };
            let at = h.at + leap;
            let way = mouth.normalize_or(Vec3::NEG_Z);
            n.spot.look_at_from_position(conv::v3(at), conv::v3(at + way + Vec3::Y * 0.12));
            n.spot.set_color(Color::from_rgb(1.0, 0.72, 0.40));
            n.spot.set_param(Param::ENERGY, 1.35 * CASTS * h.power * gain);
            n.spot.set_param(Param::RANGE, 30.0);
        }
        // ---- baths, and the air that trembles over the nearest
        if self.moved {
            self.moved = false;
            for mut b in n.baths.drain(..) { b.queue_free(); }
            let m = materials();
            for b in w.iter().flat_map(|w| &w.baths) {
                let mut p = PlaneMesh::new_gd();
                p.set_size(Vector2::new(b.half.x * 2.0, b.half.y * 2.0));
                let mut q = MeshInstance3D::new_alloc();
                q.set_mesh(&p);
                q.set_material_override(&m[5]);
                q.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                q.set_as_top_level(true);
                q.set_position(conv::v3(b.at));
                on.add_child(&q);
                n.baths.push(q);
            }
        }
        if let Some(w) = w {
            let mut near: Vec<usize> = (0..w.baths.len()).collect();
            near.sort_by(|a, b| w.baths[*a].at.distance_squared(eye).total_cmp(&w.baths[*b].at.distance_squared(eye)));
            for (b, q) in w.baths.iter().zip(&mut n.baths) {
                let into = self.pours.iter().filter(|p| (p.0.x - b.at.x).abs() < b.half.x + 0.3 && (p.0.z - b.at.z).abs() < b.half.y + 0.3 && p.0.y > b.at.y).max_by(|a, b| a.1.total_cmp(&b.1));
                let v = into.map_or(Vector4::new(0.0, 0.0, 0.0, b.heat), |p| Vector4::new(p.0.x, p.0.z, p.1.min(1.3), b.heat + 0.08));
                q.set_instance_shader_parameter("pours", &v.to_variant());
            }
            for (i, s) in n.shimmers.iter_mut().enumerate() {
                let b = near.get(i).map(|i| &w.baths[*i]).filter(|b| self.fine >= 2 && b.at.distance(eye) < 16.0);
                s.set_visible(b.is_some());
                if let Some(b) = b {
                    s.set_position(conv::v3(b.at + Vec3::Y * 0.1));
                    s.set_instance_shader_parameter("bath", &Vector4::new(b.half.max_element() * 1.1, 1.6 + b.half.min_element(), i as f32, b.heat).to_variant());
                }
            }
        } else {
            n.shimmers.iter_mut().for_each(|s| s.set_visible(false));
        }
        self.nodes = Some(n);
    }
    /// Is this in the light of the lamp that throws shadows? (What stands there has to have one.)
    pub fn shadowed(&self, at: Vec3) -> bool {
        self.fine >= 2 && self.works.as_ref().and_then(|w| w.fires.first()).is_some_and(|h| h.at.distance(at) < 22.0 && h.at.distance(self.eye) < 34.0)
    }
    /// For a picture of one moment: everything that set out before `t` and is still about, as if one had stood there all the while. `stood` says how the machine
    /// was at any second of its score. Nothing is shown but what this one machine does.
    #[allow(clippy::too_many_arguments)]
    pub fn moment(&mut self, on: &mut Gd<Node3D>, key: u64, rig: &Rig, score: Option<&Score>, at: Affine3A, t: f32, stood: &mut dyn FnMut(f32) -> (Pose, Frame, Vec<Body>), around: &mut dyn Around) {
        const STEP: f32 = 1.0 / 30.0;
        let eye = Vec3::from(at.translation) + Vec3::Y * 1.8;
        // (one moment after the last: then it only goes on)
        let was = self.last.replace((key, t)).filter(|w| w.0 == key && t > w.1 && t - w.1 < 0.3 && self.nodes.is_some());
        if let Some((_, was)) = was {
            self.begin(t - was, eye, self.fine, self.calm);
            let (pose, frame, who) = stood(t);
            self.machine(&Step { key, rig, pose: &pose, frame: &frame, who: &who, score, from: was, to: t, run: t + 60.0, at }, around);
            return self.finish(on, around);
        }
        if let Some(n) = &mut self.nodes { for p in [&mut n.grains, &mut n.clouds, &mut n.pools] { p.clear(); } }
        // (pools are older than anything that flies)
        let busy = |a: f32, b: f32| score.is_some_and(|s| s.fx.iter().any(|e| b >= e.t && a <= e.t + e.long)) || rig.sockets.iter().any(|s| s.name.starts_with("air."));
        let first = if self.works.is_some() { t - 22.0 } else { (t - 60.0).max(-0.5) };
        let steps = ((t - first) / STEP).ceil() as i32;
        // (it ends at the same time for everybody whose picture is taken: the shaders know only one)
        self.clock = 100.0 - steps as f32 * STEP;
        for i in 0..steps {
            let to = t - (steps - 1 - i) as f32 * STEP;
            self.begin(STEP, eye, self.fine, self.calm);
            if busy(to - STEP, to) || i + 1 == steps {
                let (pose, frame, who) = stood(to);
                self.machine(&Step { key, rig, pose: &pose, frame: &frame, who: &who, score, from: to - STEP, to, run: to + 60.0, at }, around);
            }
            self.finish(on, around);
        }
    }
    /// How many of each are about, for whoever is counting: hard, soft, pools.
    pub fn count(&self) -> [usize; 3] {
        let now = self.clock;
        self.nodes.as_ref().map_or([0; 3], |n| [&n.grains, &n.clouds, &n.pools].map(|p| p.until.iter().filter(|u| **u > now).count()))
    }
    pub fn now(&self) -> f32 {
        self.clock
    }
}
/// What the shaders call it (`hearth.gdshaderinc`), in the order it is said above.
pub const HEARTHS: [&str; 10] = ["hearth_a", "hearth_b", "hearth_c", "hearth_d", "hearth_far", "hearth_power", "hearth_lo", "hearth_hi", "hearth_shaft", "hearth_slab"];
