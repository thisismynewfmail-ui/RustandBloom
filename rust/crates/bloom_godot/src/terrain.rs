//! `BloomTerrain`: streams the voxel world around a point.
//!
//! Worker threads generate, light and mesh. The main thread only uploads finished
//! meshes, a few per frame inside a time budget, so walking never hitches.

use bloom_core::world::block::{self, State};
use bloom_core::world::chunk::*;
use bloom_core::world::gen::Generator;
use bloom_core::world::map::CELL;
use bloom_core::world::mesh::{self, Look, Mesh, Packed, SectionMesh};
use bloom_core::world::sight::{self, Ways};
use bloom_core::world::far::{self, FarMesh, LEVELS};
use bloom_core::world::tread::{self, Tread};
use bloom_core::world::weather::Drifts;
use bloom_core::world::{light, props, tex};
use crossbeam_channel::{unbounded, Receiver, Sender};
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::rendering_server::{ShadowCastingSetting, VisibilityRangeFadeMode};
use godot::classes::{ArrayMesh, Image, ImageTexture, MeshInstance3D, RenderingServer, ShaderMaterial, Texture2DArray};
use godot::prelude::*;
use parking_lot::Mutex;
use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

type Key = (i32, i32);
/// Side of the picture that tells the horizon what stands in front of it: columns wrap round it, and
/// it holds exactly the whole map in the finest far tiles.
const WRAP: i32 = 128;

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Job {
    Generate(Key),
    Light(Key),
    /// column and section, and from how far off it is looked at
    Mesh(Key, i32, Look),
    /// level and tile of the horizon
    Far(u8, i32, i32),
}

enum Done {
    Generated(Key),
    /// and whether it could be done (not while a neighbour is missing)
    Lit(Key, bool),
    /// what came of it (nothing, with the version 0, if a neighbour was missing), how open it is, from how far off it was
    /// to be looked at, and the lowest section round there with ground in it that the sky sees
    Meshed(Key, i32, u32, Option<Box<Laid>>, Ways, Look, u8),
    Far(u8, i32, i32, Box<FarMesh>),
}

/// A section ready to be handed over: blocks, leaves and glass; grass; small things; what throws the shadows.
struct Laid {
    main: [Option<Packed>; 3],
    plant: Option<Packed>,
    small: Option<Packed>,
    hull: [Option<Packed>; 2],
}
impl Laid {
    fn of(m: SectionMesh) -> Laid {
        Laid { main: [m.solid.pack(), m.cut.pack(), m.blend.pack()], plant: m.plant.pack(), small: m.small.pack(), hull: [m.hull.pack(), m.fence.pack()] }
    }
}

/// Something in the picture, with no node to it: there are a thousand of these, and the tree would have to be walked for each.
struct Drawn {
    mesh: Rid,
    inst: Rid,
    /// from its middle to a corner of it
    half: f32,
}
impl Drawn {
    fn gone(self) {
        let mut rs = RenderingServer::singleton();
        rs.free_rid(self.inst);
        rs.free_rid(self.mesh);
    }
}
/// How far off one still sees grass, and small things.
const GRASS: f32 = 104.0;
pub const SMALL: f32 = 42.0;
/// How far off the middle of the one and of the other may be and it is still drawn: no small thing is to go that is nearer than `SMALL`.
/// (With the roofs off one looks into the rooms from high up.)
/// `zoom`: how much nearer a glass brings it, if one is looking through one.
fn reach(part: usize, lidless: bool, half: f32, zoom: f32) -> f32 {
    if part == 1 { (GRASS * zoom).min(160.0) } else if lidless { 160.0 } else { (SMALL * zoom).min(130.0) + half }
}
/// Within so many columns (squared) every corner has a light of its own; beyond the other, none has. Between the two everything
/// stays as it was, or whoever walks up and down would have half the country made over and over again.
const NEARER: i32 = 16;
const FARTHER: i32 = 30;
/// And within so many one sees into the houses with the roofs off (`reach`).
const ROOFLESS: i32 = 36;
/// How a column so many columns off (squared) is to be made, that was made in some other way before. With the roofs off one sees into
/// the houses from high up.
fn look(d: i32, was: Option<Look>, lidless: bool) -> Look {
    let near = if was == Some(Look::Near) { FARTHER } else { NEARER };
    // (what has been furnished for whoever looks at it through a glass stays as it is)
    if d <= near { Look::Near } else if lidless && d <= ROOFLESS || was == Some(Look::Far) { Look::Far } else { Look::Bare }
}
/// So long the first light of a column waits for somebody to see to its lamps.
const PATIENCE: Duration = Duration::from_millis(2500);
/// Which of the four is what throws the shadows.
const HULL: usize = 3;

struct Pool {
    queue: Mutex<BinaryHeap<Reverse<(i32, Job)>>>,
    wake: parking_lot::Condvar,
    lock: Mutex<()>,
    stop: AtomicBool,
    busy: AtomicI32,
}

struct Slot {
    lit: bool,
    /// how many times its light is being worked out just now: a lamp goes out while the last one is still being seen to
    lighting: u8,
    /// what its picture is to be of (`stamp`), or nought while it has to wait for its light or for a neighbour
    want: u32,
    /// blocks, grass, small things, and what throws the shadows
    drawn: [[Option<Drawn>; 4]; SECTIONS],
    /// the lowest section that the sun gets to
    low: usize,
    /// from how far off it is looked at
    look: Look,
    pending: u16,
    /// how open each section is, and which of them can be seen from where the viewer is
    ways: [Ways; SECTIONS],
    seen: u16,
}
impl Slot {
    fn gone(self) {
        self.drawn.into_iter().flatten().flatten().for_each(|d| d.gone());
    }
}

#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct BloomTerrain {
    base: Base<Node3D>,
    #[export]
    pub solid: Option<Gd<ShaderMaterial>>,
    #[export]
    cut: Option<Gd<ShaderMaterial>>,
    #[export]
    blend: Option<Gd<ShaderMaterial>>,
    #[export]
    loose: Option<Gd<ShaderMaterial>>,
    items: std::cell::RefCell<FxHashMap<u32, Gd<ArrayMesh>>>,
    #[export]
    #[init(val = 10)]
    view: i32,
    pub store: Arc<Store>,
    pub gen: Option<Arc<Generator>>,
    pool: Option<Arc<Pool>>,
    rx: Option<Receiver<Done>>,
    tx: Option<Sender<Done>>,
    slots: FxHashMap<Key, Slot>,
    queued: FxHashSet<Key>,
    centre: Key,
    ring: Vec<Key>,
    ring_view: i32,
    backlog: Vec<(Key, i32, u32, Option<Box<Laid>>, Look)>,
    /// the engine's own mark for how the bytes of a surface lie
    format: i64,
    /// from which section it was last worked out what can be seen, and is it out of date
    looked: Option<(i32, i32, i32)>,
    stale: bool,
    looked_t: Option<Instant>,
    /// with the roofs off one sees into everything
    pub lidless: bool,
    /// how much nearer the glass brings things that one is looking through
    #[init(val = 1.0)]
    zoom: f32,
    /// there is somebody who sees to the lamps
    pub tended: bool,
    /// columns that wait for that, and since when; and those that could not wait
    dim: FxHashMap<Key, Instant>,
    early: Vec<Key>,
    /// when it was last seen to that what is looked at through a glass is all there
    glass_t: Option<Instant>,
    #[export]
    far_material: Option<Gd<ShaderMaterial>>,
    far_mats: Vec<Gd<ShaderMaterial>>,
    /// horizon tiles: None while being built
    horizon: FxHashMap<(u8, i32, i32), Option<Gd<MeshInstance3D>>>,
    mask: Vec<u8>,
    mask_tex: Option<Gd<ImageTexture>>,
    mask_dirty: bool,
    far_at: Key,
    drifts: Drifts,
    /// Whoever is walking near the viewer: position and reach.
    pub feet: Vec<Vector4>,
    /// where they have been
    pub tread: Tread,
    tread_tex: Option<Gd<ImageTexture>>,
    tread_t: f32,
    #[export]
    #[init(val = 1.0)]
    horizon_scale: f32,
}

pub fn upload(m: &mut Gd<ArrayMesh>, s: &Mesh, mat: &Option<Gd<ShaderMaterial>>) {
    if s.idx.is_empty() {
        return;
    }
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    let v3 = |v: &[[f32; 3]]| PackedVector3Array::from(v.iter().map(|p| Vector3::new(p[0], p[1], p[2])).collect::<Vec<_>>());
    a.set(ArrayType::VERTEX.ord() as usize, &v3(&s.pos).to_variant());
    a.set(ArrayType::NORMAL.ord() as usize, &v3(&s.nrm).to_variant());
    a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(s.uv.iter().map(|p| Vector2::new(p[0], p[1])).collect::<Vec<_>>()).to_variant());
    a.set(ArrayType::COLOR.ord() as usize, &PackedColorArray::from(s.light.iter().map(|c| Color::from_rgba8(c[0], c[1], c[2], c[3])).collect::<Vec<_>>()).to_variant());
    a.set(ArrayType::CUSTOM0.ord() as usize, &PackedByteArray::from(s.info.iter().flatten().copied().collect::<Vec<u8>>()).to_variant());
    a.set(ArrayType::CUSTOM1.ord() as usize, &PackedByteArray::from(s.tint.iter().flatten().copied().collect::<Vec<u8>>()).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(s.idx.iter().map(|i| *i as i32).collect::<Vec<_>>()).to_variant());
    let u8n = ArrayCustomFormat::RGBA8_UNORM.ord() as u64;
    let flags = (u8n << ArrayFormat::CUSTOM0_SHIFT.ord()) | (u8n << ArrayFormat::CUSTOM1_SHIFT.ord());
    m.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a.upcast_any_array()).flags(ArrayFormat::from_ord(flags)).done();
    let i = m.get_surface_count() - 1;
    if let Some(mat) = mat {
        m.surface_set_material(i, mat);
    }
}

/// How the bytes of a surface lie, asked of the engine itself: it lays out a triangle, and so does `Mesh::pack`.
fn layout() -> i64 {
    let mut m = Mesh::default();
    for (i, p) in [[0.0, 0.0, 0.0], [1.0, 0.5, 0.0], [0.0, 2.0, -3.0]].into_iter().enumerate() {
        m.pos.push(p);
        m.nrm.push([[0.0, 1.0, 0.0], [0.6, 0.0, -0.8], [-1.0, 0.0, 0.0]][i]);
        m.uv.push([i as f32, 0.25]);
        m.light.push([10, 20, 30, 40 + i as u8]);
        m.info.push([1, 2, 3, 4]);
        m.tint.push([5, 6, 7, 8]);
        m.idx.push(i as u32);
    }
    let mut am = ArrayMesh::new_gd();
    upload(&mut am, &m, &None);
    let d = RenderingServer::singleton().mesh_get_surface(am.get_rid(), 0);
    let bytes = |k: &str| d.get(k).and_then(|v| v.try_to::<PackedByteArray>().ok()).map(|b| b.to_vec()).unwrap_or_default();
    let p = m.pack().expect("a triangle");
    // (which way the second slope goes is nobody's business)
    let plain = |mut v: Vec<u8>| {
        for i in (36 + 4..v.len()).step_by(8) {
            let end = (i + 4).min(v.len());
            v[i..end].fill(0);
        }
        v
    };
    if plain(bytes("vertex_data")) != plain(p.verts.clone()) || bytes("attribute_data") != p.looks || bytes("index_data") != p.index {
        godot_error!("this engine lays out its surfaces in another way than the ground is made for: {:?} {:?}, {:?} {:?}", bytes("vertex_data"), p.verts, bytes("attribute_data"), p.looks);
    }
    d.get("format").and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0)
}

/// Hand a surface over.
fn give(rs: &mut Gd<RenderingServer>, mesh: Rid, p: &Packed, format: i64, mat: Rid) {
    let v = |a: [f32; 3]| Vector3::new(a[0], a[1], a[2]);
    // (what throws shadows has places and corners only: every other bit that says "and then there is…" goes)
    let bare = format & (1 | 1 << 12 | !((1 << 25) - 1));
    let mut d = vdict! {
        "primitive" => PrimitiveType::TRIANGLES.ord(), "format" => if p.looks.is_empty() { bare } else { format }, "vertex_data" => &PackedByteArray::from(p.verts.as_slice()),
        "vertex_count" => p.n as i64, "index_data" => &PackedByteArray::from(p.index.as_slice()), "index_count" => p.corners as i64, "aabb" => Aabb::new(v(p.lo), v(p.hi) - v(p.lo)),
    };
    if !p.looks.is_empty() {
        d.set("attribute_data", &PackedByteArray::from(p.looks.as_slice()));
        d.set("material", mat);
    }
    rs.mesh_add_surface(mesh, &d);
}

/// A column and the eight round it, if they are all there.
fn nine(store: &Store, k: Key) -> Option<[ColRef; 9]> {
    let mut v = Vec::with_capacity(9);
    for dz in -1..=1 {
        for dx in -1..=1 {
            v.push(store.col(k.0 + dx, k.1 + dz)?);
        }
    }
    v.try_into().ok()
}
/// All that the picture of a column depends on, in one number: what has been changed in it and round it, the snow on it, and the light
/// of all of them.
/// A piece that was begun before a neighbour's lamp went out is told by it, and made again.
fn stamp(n: &[ColRef; 9]) -> u32 {
    n.iter().fold(7u32, |a, c| { let c = c.read(); (a.wrapping_mul(0x9E37_79B1) ^ c.version ^ (c.white as u32) << 24).rotate_left(11).wrapping_add(c.glow.wrapping_mul(0x85EB_CA6B)) }).max(1)
}

fn worker(p: Arc<Pool>, store: Arc<Store>, gen: Arc<Generator>, tx: Sender<Done>) {
    bloom_core::crew::humble();
    let mut sc = light::Scratch::default();
    let near = |k: Key| nine(&store, k);
    loop {
        if p.stop.load(Ordering::Relaxed) {
            return;
        }
        let job = p.queue.lock().pop();
        let Some(Reverse((_, job))) = job else {
            let mut g = p.lock.lock();
            p.wake.wait_for(&mut g, Duration::from_millis(40));
            continue;
        };
        p.busy.fetch_add(1, Ordering::Relaxed);
        match job {
            Job::Generate(k) => {
                if store.col(k.0, k.1).is_none() {
                    store.insert(gen.column(k.0, k.1));
                }
                let _ = tx.send(Done::Generated(k));
            }
            Job::Light(k) => {
                let n = near(k);
                if let Some(n) = &n {
                    let l = light::solve(n, &mut sc);
                    let mut c = n[4].write();
                    c.light = l;
                    c.lit = true;
                    c.glow = c.glow.wrapping_add(1);
                }
                let _ = tx.send(Done::Lit(k, n.is_some()));
            }
            Job::Far(l, x, z) => {
                let m = far::build(&gen, l as usize, x, z);
                let _ = tx.send(Done::Far(l, x, z, Box::new(m)));
            }
            Job::Mesh(k, s, look) => {
                let r = near(k).map(|n| {
                    let v = stamp(&n);
                    let w = Ways::of(&n[4].read().sec[s as usize]);
                    // (the cell above the ground, and so the ground is in the one below it)
                    let low = n.iter().filter_map(|c| c.read().top.iter().copied().min()).min().unwrap_or(0).saturating_sub(1) >> 5;
                    (v, mesh::build_for(&n, s, look).filter(|m| !m.is_empty()).map(|m| Box::new(Laid::of(m))), w, low as u8)
                });
                let (v, m, w, low) = r.unwrap_or((0, None, Ways::OPEN, 0));
                let _ = tx.send(Done::Meshed(k, s, v, m, w, look, low));
            }
        }
        p.busy.fetch_sub(1, Ordering::Relaxed);
    }
}

#[godot_api]
impl INode3D for BloomTerrain {
    fn exit_tree(&mut self) {
        if let Some(p) = &self.pool {
            p.stop.store(true, Ordering::Relaxed);
            p.wake.notify_all();
        }
        self.slots.drain().for_each(|(_, s)| s.gone());
    }
}

impl BloomTerrain {
    pub fn start(&mut self, mats: [Gd<ShaderMaterial>; 4], far: Gd<ShaderMaterial>, view: i32, gen: Arc<Generator>, store: Arc<Store>) {
        let [a, b, c, d] = mats;
        (self.solid, self.cut, self.blend, self.loose, self.far_material) = (Some(a), Some(b), Some(c), Some(d), Some(far));
        self.view = view;
        let (tx, rx) = unbounded();
        let pool = Arc::new(Pool { queue: Mutex::default(), wake: parking_lot::Condvar::new(), lock: Mutex::new(()), stop: AtomicBool::new(false), busy: AtomicI32::new(0) });
        // leave a core each for the renderer and the simulation
        let n = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(2).clamp(1, 10);
        for i in 0..n {
            let (p, s, g, t) = (pool.clone(), store.clone(), gen.clone(), tx.clone());
            bloom_core::crew::run(&format!("ground {i}"), move || worker(p, s, g, t));
        }
        self.mask = vec![0; (WRAP * WRAP * 4) as usize];
        self.mask_tex = Image::create_from_data(WRAP, WRAP, false, Format::RGBA8, &PackedByteArray::from(self.mask.clone())).and_then(|i| ImageTexture::create_from_image(&i));
        self.far_mats.clear();
        if let Some(m) = &self.far_material {
            for l in 0..LEVELS.len() {
                let mut q = m.duplicate_resource();
                q.set_shader_parameter("level", &(l as i32).to_variant());
                if let Some(t) = &self.mask_tex {
                    q.set_shader_parameter("loaded", &t.to_variant());
                }
                self.far_mats.push(q);
            }
        }
        self.far_at = (i32::MIN / 2, 0);
        self.format = layout();
        self.store = store;
        self.gen = Some(gen);
        self.pool = Some(pool);
        self.rx = Some(rx);
        self.tx = Some(tx);
    }

    fn push(&self, job: Job, pri: i32) {
        if let Some(p) = &self.pool {
            p.queue.lock().push(Reverse((pri, job)));
            p.wake.notify_one();
        }
    }
    /// Let the lying snow follow the weather: a few columns at a time, nearest first, so that it comes
    /// on in patches while it is falling, and goes the same way.
    /// Or all of it `now`, when the weather was put there by hand.
    pub fn whiten(&mut self, d: Drifts, now: bool) {
        let mut late: Vec<(i32, Key, u8)> = vec![];
        for (k, s) in &self.slots {
            // (nor what has yet to be put up: see `redraw`)
            if !s.lit || s.pending != 0 || s.want == 0 {
                continue;
            }
            let Some(c) = self.store.col(k.0, k.1) else { continue };
            let c = c.read();
            let want = d.at((k.0 * 32 + 16) as f32, c.max_top() as f32, (k.1 * 32 + 16) as f32);
            // (each has a will of its own about when, or a whole hillside would jump at once)
            let j = (k.0 * 7 + k.1 * 13) & 1;
            if (want as i32 - c.white as i32).abs() > j || (want == 0) != (c.white == 0) || now && want != c.white {
                late.push((self.pri(*k), *k, want));
            }
        }
        self.drifts = d;
        late.sort_unstable();
        let some = if now { late.len() } else if late.len() > 60 { 14 } else { 5 };
        for (_, k, want) in late.into_iter().take(some) {
            let Some(c) = self.store.col(k.0, k.1) else { continue };
            let (lo, hi) = {
                let mut c = c.write();
                c.white = want;
                (c.top.iter().copied().min().unwrap_or(0) as i32, c.max_top())
            };
            let mask = (((lo - 1).max(0) >> 5)..=(hi >> 5)).fold(0u16, |a, s| a | 1 << s);
            self.remesh(k, mask);
        }
    }
    /// With the roofs off one looks into every house.
    pub fn see_all(&mut self, yes: bool) {
        (self.lidless, self.looked) = (yes, None);
        if yes {
            let c = self.centre;
            self.furnish(|k| (k.0 - c.0).pow(2) + (k.1 - c.1).pow(2) <= ROOFLESS);
        }
        // what throws the shadows still has its roofs on. So whatever is drawn throws them itself; and the rooms keep their furniture as
        // far as one can lean back
        let mut rs = RenderingServer::singleton();
        for q in self.slots.values() {
            for (s, d) in q.drawn.iter().enumerate() {
                if let Some(d) = &d[0] {
                    rs.instance_geometry_set_cast_shadows_setting(d.inst, if yes { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
                }
                if let Some(d) = &d[2] {
                    rs.instance_geometry_set_visibility_range(d.inst, 0.0, reach(2, yes, d.half, self.zoom), 0.0, 6.0, VisibilityRangeFadeMode::DISABLED);
                }
                if let Some(d) = &d[HULL] {
                    rs.instance_set_visible(d.inst, !yes && (q.seen >> s & 1 == 1 || s >= q.low));
                }
            }
        }
    }
    /// What was left bare for being so far off, and is to be seen after all.
    fn furnish(&mut self, seen: impl Fn(Key) -> bool) {
        let v: Vec<Key> = self.slots.iter().filter(|(k, s)| s.look == Look::Bare && seen(**k)).map(|(k, _)| *k).collect();
        for k in v {
            let Some(s) = self.slots.get_mut(&k) else { continue };
            s.look = Look::Far;
            // (nobody has asked for it yet: then it comes as it is wanted now)
            if s.want != 0 {
                self.remesh(k, u16::MAX);
            }
        }
    }
    /// Through a glass one sees from farther off what people sit on, and what grows round them. `eye`: from where, and which way.
    pub fn glass(&mut self, zoom: f32, eye: Option<(Vector3, Vector3)>) {
        if let Some((at, way)) = eye.filter(|_| zoom > 1.01 && self.glass_t.is_none_or(|t| t.elapsed() > Duration::from_millis(200))) {
            self.glass_t = Some(Instant::now());
            let way = Vector2::new(way.x, way.z);
            // (the picture is about twice as wide as it is high; and a column has corners)
            let wide = 2.0 / zoom;
            self.furnish(|k| {
                let v = Vector2::new(k.0 as f32 * 32.0 + 16.0 - at.x, k.1 as f32 * 32.0 + 16.0 - at.z);
                let along = v.dot(way.try_normalized().unwrap_or(v));
                along > 0.0 && along < 190.0 && (v.length_squared() - along * along).max(0.0).sqrt() < 23.0 + along * wide
            });
        }
        if (zoom - self.zoom).abs() < 0.01 {
            return;
        }
        self.zoom = zoom;
        let mut rs = RenderingServer::singleton();
        for d in self.slots.values().flat_map(|q| &q.drawn) {
            for i in [1, 2] {
                if let Some(d) = &d[i] {
                    rs.instance_geometry_set_visibility_range(d.inst, 0.0, reach(i, self.lidless, d.half, zoom), 0.0, 6.0, VisibilityRangeFadeMode::DISABLED);
                }
            }
        }
    }
    fn pri(&self, k: Key) -> i32 {
        let (dx, dz) = (k.0 - self.centre.0, k.1 - self.centre.1);
        dx * dx + dz * dz
    }

    /// Start lighting any column whose neighbours have all arrived.
    fn try_light(&mut self, k: Key) {
        for dz in -1..=1 {
            for dx in -1..=1 {
                let c = (k.0 + dx, k.1 + dz);
                if self.slots.get(&c).is_some_and(|s| !s.lit && s.lighting == 0) && !self.dim.contains_key(&c) && self.nine_lamps(c).is_some() {
                    self.dim.insert(c, Instant::now());
                }
            }
        }
    }
    /// Are the lamps of a column and of those round it as they ought to be? Nothing if one of them is not there yet.
    fn nine_lamps(&self, c: Key) -> Option<bool> {
        let mut all = true;
        for (a, b) in (-1..=1).flat_map(|b| (-1..=1).map(move |a| (a, b))) {
            let col = self.store.col(c.0 + a, c.1 + b)?;
            all &= col.try_read().is_some_and(|c| c.tended);
        }
        Some(all)
    }
    /// New ground comes with every lamp in it burning. Somebody goes round and puts out what is not wanted (`Stage::mind_lamps`), and
    /// only then is the light worked out, once. Whoever has waited long enough does not wait any longer, and looks at it again later.
    fn light_up(&mut self) {
        let ready: Vec<(Key, bool)> = self.dim.iter().filter_map(|(c, t)| {
            let tended = !self.tended || self.nine_lamps(*c)?;
            (tended || t.elapsed() > PATIENCE).then_some((*c, tended))
        }).collect();
        for (c, tended) in ready {
            self.dim.remove(&c);
            let p = self.pri(c);
            if let Some(s) = self.slots.get_mut(&c).filter(|s| !s.lit && s.lighting == 0) {
                s.lighting = 1;
                self.push(Job::Light(c), p * 4 + 1);
                if !tended {
                    self.early.push(c);
                }
            }
        }
        // (what was not waited for is worked out once more as soon as somebody has been there)
        for c in std::mem::take(&mut self.early) {
            match self.nine_lamps(c) {
                Some(true) => self.again(c),
                Some(false) if self.slots.contains_key(&c) => self.early.push(c),
                _ => {}
            }
        }
    }
    fn try_mesh(&mut self, k: Key) {
        for dz in -1..=1 {
            for dx in -1..=1 {
                let c = (k.0 + dx, k.1 + dz);
                let ready = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)]
                    .iter()
                    .all(|(a, b)| self.slots.get(&(c.0 + a, c.1 + b)).is_some_and(|s| s.lit));
                if ready && self.slots[&c].want == 0 {
                    self.remesh(c, u16::MAX);
                }
            }
        }
    }
    fn remesh(&mut self, k: Key, sections: u16) {
        let sections = sections & ((1 << SECTIONS) - 1);
        let v = nine(&self.store, k).map_or(0, |n| stamp(&n));
        let p = self.pri(k);
        if let Some(s) = self.slots.get_mut(&k) {
            s.want = v;
            if v == 0 {
                // (a neighbour is missing: it is made anew as soon as they are all there)
                return;
            }
            let new = sections & !s.pending;
            s.pending |= sections;
            let look = s.look;
            for i in 0..SECTIONS as i32 {
                if new >> i & 1 == 1 {
                    self.push(Job::Mesh(k, i, look), p * 4 + 2);
                }
            }
        }
    }

    /// Keep the horizon tiles around the viewer; the coarsest cover the whole map.
    fn stream_far(&mut self, at: Vector3) {
        if self.far_mats.is_empty() {
            return;
        }
        let c = ((at.x / 128.0) as i32, (at.z / 128.0) as i32);
        if c == self.far_at {
            return;
        }
        self.far_at = c;
        let wide = self.gen.as_ref().map_or(0.0, |g| g.map.metres());
        let mut want: FxHashSet<(u8, i32, i32)> = FxHashSet::default();
        for (l, (size, _)) in LEVELS.iter().enumerate() {
            // (farther off than seven kilometres there is nothing but air)
            let r = [600.0, 2100.0, 7400.0][l] * self.horizon_scale;
            let n = (wide as i32 + size - 1) / size;
            for z in 0..n {
                for x in 0..n {
                    let (cx, cz) = ((x as f32 + 0.5) * *size as f32, (z as f32 + 0.5) * *size as f32);
                    let d = ((cx - at.x).powi(2) + (cz - at.z).powi(2)).sqrt();
                    if d > r + if self.horizon.contains_key(&(l as u8, x, z)) { *size as f32 * 0.5 } else { 0.0 } {
                        continue;
                    }
                    want.insert((l as u8, x, z));
                    if !self.horizon.contains_key(&(l as u8, x, z)) {
                        self.horizon.insert((l as u8, x, z), None);
                        self.push(Job::Far(l as u8, x, z), [1600, 900, 2][l] + (d / *size as f32) as i32 * 8);
                    }
                }
            }
        }
        let gone: Vec<_> = self.horizon.keys().filter(|k| !want.contains(k)).copied().collect();
        for k in gone {
            if let Some(Some(mut n)) = self.horizon.remove(&k) {
                n.queue_free();
            }
            self.mark_far(k, 0);
        }
    }
    fn mark_far(&mut self, (l, x, z): (u8, i32, i32), v: u8) {
        if l > 1 {
            return;
        }
        let s = LEVELS[l as usize].0 / 256;
        for b in 0..s {
            for a in 0..s {
                let i = ((((z * s + b) & (WRAP - 1)) * WRAP + ((x * s + a) & (WRAP - 1))) * 4) as usize;
                self.mask[i + 1 + l as usize] = v;
            }
        }
        self.mask_dirty = true;
    }
    /// A tile of the horizon that has finer land before all of it is not drawn at all. (Where only some of it is covered the shader
    /// leaves that out, dot by dot.)
    fn hide_far(&mut self, at: Vector3) {
        let mask = &self.mask;
        let has = |x: i32, z: i32, k: usize| mask[((((z & (WRAP - 1)) * WRAP + (x & (WRAP - 1))) * 4) as usize) + k] != 0;
        for ((l, x, z), n) in self.horizon.iter_mut().filter_map(|(k, n)| Some((*k, n.as_mut()?))) {
            let size = LEVELS[l as usize].0;
            let mid = |v: i32| (v as f32 + 0.5) * size as f32;
            let covered = if l == 0 {
                // columns: the picture of them goes round every four kilometres
                (mid(x) - at.x).hypot(mid(z) - at.z) < 700.0 && (0..8).all(|b| (0..8).all(|a| has(x * 8 + a, z * 8 + b, 0)))
            } else {
                let s = size / 256;
                (0..s).all(|b| (0..s).all(|a| (1..=l as usize).any(|k| has(x * s + a, z * s + b, k))))
            };
            if n.is_visible() == covered {
                n.set_visible(!covered);
            }
        }
    }
    fn place_far(&mut self, l: u8, x: i32, z: i32, m: &FarMesh) {
        let Some(slot) = self.horizon.get_mut(&(l, x, z)) else { return };
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        let v3 = |v: &[[f32; 3]]| PackedVector3Array::from(v.iter().map(|p| Vector3::new(p[0], p[1], p[2])).collect::<Vec<_>>());
        a.set(ArrayType::VERTEX.ord() as usize, &v3(&m.pos).to_variant());
        a.set(ArrayType::NORMAL.ord() as usize, &v3(&m.nrm).to_variant());
        a.set(ArrayType::COLOR.ord() as usize, &PackedColorArray::from(m.col.iter().map(|c| Color::from_rgba8(c[0], c[1], c[2], c[3])).collect::<Vec<_>>()).to_variant());
        a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(m.idx.iter().map(|i| *i as i32).collect::<Vec<_>>()).to_variant());
        let mut am = ArrayMesh::new_gd();
        am.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a.upcast_any_array());
        am.surface_set_material(0, &self.far_mats[l as usize]);
        let s = LEVELS[l as usize].0 as f32;
        let mut n = MeshInstance3D::new_alloc();
        n.set_mesh(&am);
        n.set_position(Vector3::new(x as f32 * s, 0.0, z as f32 * s));
        n.set_cast_shadows_setting(godot::classes::geometry_instance_3d::ShadowCastingSetting::OFF);
        if let Some(mut old) = slot.replace(n.clone()) {
            old.queue_free();
        }
        self.base_mut().add_child(&n);
        self.mark_far((l, x, z), 255);
    }

    /// Redraw the piece of world round a cell whose light has not changed.
    pub fn redraw(&mut self, x: i32, y: i32, z: i32) {
        // (a door in a column that has yet to be put up will be put up with it. That one piece by itself, and the column
        // would count as done: the street under the door would never come, and one would look down into the caves)
        if self.slots.get(&(x >> 5, z >> 5)).is_none_or(|s| !s.lit || s.want == 0) {
            return;
        }
        self.remesh((x >> 5, z >> 5), 1 << (y >> 5).clamp(0, SECTIONS as i32 - 1));
        if y & 31 == 31 {
            self.remesh((x >> 5, z >> 5), 1 << ((y >> 5) + 1).clamp(0, SECTIONS as i32 - 1));
        }
    }

    /// Loose quads, lit as if standing in the open.
    pub fn quads(&self, q: &[props::Quad]) -> Gd<ArrayMesh> {
        self.quads_by(q, [0.0, 0.0, 0.0, 15.0])
    }
    /// Or by the light there is: red, green, blue, sky.
    pub fn quads_by(&self, q: &[props::Quad], light: [f32; 4]) -> Gd<ArrayMesh> {
        let m = mesh::loose(q, light);
        let mut am = ArrayMesh::new_gd();
        for s in [&m.solid, &m.cut, &m.blend] {
            upload(&mut am, s, &self.loose);
        }
        am
    }

    /// The mesh of any item as it looks (`Stack::look`), made once.
    pub fn item(&self, id: u32) -> Gd<ArrayMesh> {
        if let Some(m) = self.items.borrow().get(&id) {
            return m.clone();
        }
        let (what, cut) = (id as u16, (id >> 16) as u8);
        let m = self.quads(&if cut != 0 { bloom_core::world::things::cut_model(what, cut) } else { bloom_core::world::things::model(what, 1, 2) });
        self.items.borrow_mut().insert(id, m.clone());
        m
    }

    /// Pieces of world still being made or lit.
    pub fn waiting(&self) -> usize {
        self.queued.len() + self.dim.len() + self.backlog.len()
    }

    /// Show the prints, a few times a second at most. `fast` is how quickly snow or wind fills them.
    pub fn show_tread(&mut self, dt: f32, eye: Vector3, fast: f32) {
        self.tread.follow(crate::conv::g3(eye));
        self.tread.fill(dt, fast);
        self.tread_t -= dt;
        if self.tread_tex.is_some() && (!self.tread.dirty || self.tread_t > 0.0) {
            return;
        }
        (self.tread_t, self.tread.dirty) = (0.12, false);
        let Some(i) = Image::create_from_data(tread::S, tread::S, false, Format::R8, &PackedByteArray::from(self.tread.v.clone())) else { return };
        match &mut self.tread_tex {
            Some(t) => t.update(&i),
            None => {
                self.tread_tex = ImageTexture::create_from_image(&i);
                if let Some(t) = &self.tread_tex {
                    for m in [&mut self.solid, &mut self.cut, &mut self.blend].into_iter().flatten() {
                        m.set_shader_parameter("tread", &t.to_variant());
                    }
                }
            }
        }
    }

    /// Tell the grass where feet are.
    pub fn sway(&mut self, _dt: f32) {
        let v: PackedVector4Array = self.feet.iter().copied().chain(std::iter::repeat(Vector4::ZERO)).take(12).collect();
        if let Some(c) = &mut self.cut {
            c.set_shader_parameter("walkers", &v.to_variant());
        }
    }

    /// Height of whatever is overhead in a 64 m square, for rain; and what lamps shine on what comes down
    /// there, about as high as `eye`.
    pub fn roofs(&self, x0: i32, z0: i32, eye: f32) -> (Vec<f32>, Vec<u8>) {
        let mut v = vec![0.0; 64 * 64];
        let mut lamps = vec![0u8; 64 * 64 * 4];
        for cz in z0 >> 5..=(z0 + 63) >> 5 {
            for cx in x0 >> 5..=(x0 + 63) >> 5 {
                let Some(c) = self.store.col(cx, cz) else { continue };
                let c = c.read();
                for wz in (cz << 5).max(z0)..((cz + 1) << 5).min(z0 + 64) {
                    for wx in (cx << 5).max(x0)..((cx + 1) << 5).min(x0 + 64) {
                        // light comes in through a glass roof; the rain does not
                        let (x, z) = (wx & 31, wz & 31);
                        let mut h = c.top[(z << 5 | x) as usize] as i32;
                        let mut y = h;
                        while y < HEIGHT {
                            if let Sec::Same(s) = c.sec[(y >> 5) as usize] {
                                if block::passable(s) {
                                    y = (y | 31) + 1;
                                    continue;
                                }
                            }
                            if !block::passable(c.get(x, y, z)) {
                                h = y + 1;
                            }
                            y += 1;
                        }
                        let i = ((wz - z0) * 64 + wx - x0) as usize;
                        v[i] = h as f32;
                        let l = c.light_at(x, h.max(eye as i32), z);
                        lamps[i * 4..i * 4 + 4].copy_from_slice(&[8, 4, 0, 12].map(|s| (l >> s & 15) as u8 * 17));
                    }
                }
            }
        }
        (v, lamps)
    }

    /// Work out again what can be seen, if one stands somewhere else or something has come between.
    fn look_about(&mut self, at: Vector3) {
        let here = ((at.x.floor() as i32) >> 5, (at.y.floor() as i32) >> 5, (at.z.floor() as i32) >> 5);
        let soon = self.looked_t.is_some_and(|t| t.elapsed() < Duration::from_millis(150));
        if self.looked == Some(here) && (!self.stale || soon) {
            return;
        }
        (self.looked, self.stale, self.looked_t) = (Some(here), false, Some(Instant::now()));
        // (whoever has their eyes inside a wall, or the roofs off, sees everything)
        let blind = self.lidless || self.store.get(at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32).is_some_and(block::full_opaque);
        let v = if blind { None } else { Some(sight::seen([at.x, at.y, at.z], self.view + 5, &|k, s| self.slots.get(&k).map_or(Ways::OPEN, |q| q.ways[s]))) };
        let mut rs = RenderingServer::singleton();
        for (k, q) in &mut self.slots {
            let now = v.as_ref().map_or(u16::MAX, |v| v.get(k).copied().unwrap_or(0));
            let other = now ^ q.seen;
            if other == 0 {
                continue;
            }
            q.seen = now;
            for s in (0..SECTIONS).filter(|s| other >> s & 1 == 1) {
                for (i, d) in q.drawn[s].iter().enumerate().filter_map(|(i, d)| Some((i, d.as_ref()?))) {
                    rs.instance_set_visible(d.inst, if i == HULL { !self.lidless && (now >> s & 1 == 1 || s >= q.low) } else { now >> s & 1 == 1 });
                }
            }
        }
    }

    fn place(&mut self, k: Key, s: i32, v: u32, m: Option<Box<Laid>>, look: Look) {
        let (solid, cut, blend, format, lidless, zoom) = (self.solid.clone(), self.cut.clone(), self.blend.clone(), self.format, self.lidless, self.zoom);
        let Some(scenario) = self.base().get_world_3d().map(|w| w.get_scenario()) else { return };
        let Some(slot) = self.slots.get_mut(&k) else { return };
        slot.pending &= !(1 << s);
        if v == 0 {
            // a neighbour was missing. What there is stays as it is, and the column is made anew as soon as they are all there
            slot.want = 0;
            return;
        }
        if slot.pending == 0 {
            let i = (((k.1 & (WRAP - 1)) * WRAP + (k.0 & (WRAP - 1))) * 4) as usize;
            self.mask[i] = 255;
            self.mask_dirty = true;
        }
        // (somebody has come nearer while it was being made, or gone. Where there is nothing there is nothing from anywhere, unless the
        // small things had been left out of it)
        let other = look != slot.look && (m.is_some() || look == Look::Bare);
        let stale = (v != slot.want || other) && slot.want != 0;
        let at = Vector3::new(k.0 as f32 * 32.0, s as f32 * 32.0, k.1 as f32 * 32.0);
        let shown = slot.seen >> s & 1 == 1;
        let rid = |m: &Option<Gd<ShaderMaterial>>| m.as_ref().map_or(Rid::Invalid, |m| m.get_rid());
        let mats = [rid(&solid), rid(&cut), rid(&blend)];
        let mut rs = RenderingServer::singleton();
        let parts: [Vec<(&Packed, Rid)>; 4] = match &m {
            None => Default::default(),
            Some(m) => [
                m.main.iter().zip(mats).filter_map(|(p, r)| Some((p.as_ref()?, r))).collect(),
                m.plant.iter().map(|p| (p, mats[1])).collect(),
                m.small.iter().map(|p| (p, mats[1])).collect(),
                m.hull.iter().zip([Rid::Invalid, mats[1]]).filter_map(|(p, r)| Some((p.as_ref()?, r))).collect(),
            ],
        };
        for (i, (part, was)) in parts.into_iter().zip(&mut slot.drawn[s as usize]).enumerate() {
            if part.is_empty() {
                if let Some(d) = was.take() {
                    d.gone();
                }
                continue;
            }
            let mesh = rs.mesh_create();
            // (how far off a thing is, is measured to the middle of all that is in one piece with it)
            let half = part.first().map_or(0.0, |(p, _)| glam::Vec3::from(p.lo).distance(p.hi.into()) * 0.5);
            for (p, mat) in part {
                give(&mut rs, mesh, p, format, mat);
            }
            if let Some(d) = was {
                rs.instance_set_base(d.inst, mesh);
                rs.free_rid(std::mem::replace(&mut d.mesh, mesh));
                if i == 2 {
                    d.half = half;
                    rs.instance_geometry_set_visibility_range(d.inst, 0.0, reach(i, lidless, half, zoom), 0.0, 6.0, VisibilityRangeFadeMode::DISABLED);
                }
                continue;
            }
            let inst = rs.instance_create2(mesh, scenario);
            rs.instance_set_transform(inst, Transform3D::new(Basis::IDENTITY, at));
            // (what is behind one's back still throws its shadow before one's feet)
            rs.instance_set_visible(inst, if i == HULL { !lidless && (shown || s as usize >= slot.low) } else { shown });
            rs.instance_geometry_set_cast_shadows_setting(inst, if i == HULL { ShadowCastingSetting::SHADOWS_ONLY } else if i == 0 && lidless { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
            if i == 1 || i == 2 {
                rs.instance_geometry_set_visibility_range(inst, 0.0, reach(i, lidless, half, zoom), 0.0, 6.0, VisibilityRangeFadeMode::DISABLED);
            }
            *was = Some(Drawn { mesh, inst, half });
        }
        if stale {
            self.remesh(k, 1 << s);
        }
    }

    /// Recompute light and meshes after blocks changed.
    pub fn touched(&mut self, x: i32, z: i32) {
        // light reaches 15 blocks, so up to four columns are affected
        let mut seen = FxHashSet::default();
        for (dx, dz) in [(0, 0), (-15, 0), (15, 0), (0, -15), (0, 15), (-15, -15), (15, 15), (-15, 15), (15, -15)] {
            let k = ((x + dx) >> 5, (z + dz) >> 5);
            if seen.insert(k) {
                self.again(k);
            }
        }
    }
    /// The light of a column has to be worked out once more.
    fn again(&mut self, k: Key) {
        if let Some(s) = self.slots.get_mut(&k) {
            // (one that was never lit will be as soon as all its neighbours are there. Before that there is
            // nothing to light it by, and it would only be taken for lit, with the sky in all its rooms)
            if !s.lit && s.lighting == 0 {
                return;
            }
            s.lighting = s.lighting.saturating_add(1);
            s.lit = false;
            s.want = 0;
            self.push(Job::Light(k), -1);
        }
    }
}

/// What shines by itself is marked in a texture's alpha (`tex::GLOW`). In the smaller versions of
/// one where nothing does, texels of two other sorts side by side may average to just that, and a
/// far hillside glitters at night: move those a little to one side.
fn unlit(i: Gd<Image>) -> Gd<Image> {
    let mut d = i.get_data();
    for a in d.as_mut_slice().iter_mut().skip(3).step_by(4) {
        if a.abs_diff(tex::GLOW) < 3 {
            *a = tex::GLOW + 4;
        }
    }
    Image::create_from_data(i.get_width(), i.get_height(), i.has_mipmaps(), i.get_format(), &d).unwrap_or(i)
}

#[godot_api]
impl BloomTerrain {
    /// Are there cups and chairs in the picture of that section?
    #[func]
    fn furnished(&self, c: Vector3i) -> bool {
        self.slots.get(&(c.x, c.z)).is_some_and(|s| s.drawn.get(c.y as usize).is_some_and(|d| d[2].is_some()))
    }
    /// Is there a picture of that section, thirty-two blocks each way? (Its pieces are no nodes that one could look for.)
    #[func]
    fn shows(&self, c: Vector3i) -> bool {
        self.slots.get(&(c.x, c.z)).is_some_and(|s| s.drawn.get(c.y as usize).is_some_and(|d| d[..HULL].iter().any(|d| d.is_some())))
    }
    #[func]
    pub fn textures() -> Option<Gd<Texture2DArray>> {
        let mut v: Array<Gd<Image>> = Array::new();
        for c in tex::all() {
            let i = crate::conv::image(c, true);
            v.push(&if c.px.iter().any(|p| p[3] == tex::GLOW) { i } else { unlit(i) });
        }
        let mut t = Texture2DArray::new_gd();
        t.create_from_images(&v);
        Some(t)
    }

    /// Climate at map resolution: temperature, rain, biome, blight. Tints foliage.
    #[func]
    pub fn climate(&self) -> Option<Gd<ImageTexture>> {
        let m = &self.gen.as_ref()?.map;
        let mut b = Vec::with_capacity(m.cells() * 4);
        for i in 0..m.cells() {
            b.extend_from_slice(&[(m.temp[i] * 255.0) as u8, (m.rain[i] * 255.0) as u8, m.biome[i] * 7, if m.biome[i] == bloom_core::world::map::Biome::Blight as u8 { 255 } else { 0 }]);
        }
        let i = Image::create_from_data(m.side, m.side, false, Format::RGBA8, &PackedByteArray::from(b))?;
        ImageTexture::create_from_image(&i)
    }

    /// Call every frame with the viewer's position. Returns columns still missing.
    #[func]
    pub fn stream(&mut self, at: Vector3, budget_ms: f32) -> i32 {
        let c = ((at.x as i32) >> 5, (at.z as i32) >> 5);
        let mut keep = (self.view + 4).pow(2);
        if self.ring.is_empty() || self.ring_view != self.view {
            let r = self.view + 2;
            // (less is asked for: what is beyond that goes now, and not only when one walks away from it)
            if self.ring_view > self.view {
                keep = r * r;
            }
            self.ring = (-r..=r).flat_map(|z| (-r..=r).map(move |x| (x, z))).filter(|(x, z)| x * x + z * z <= r * r).collect();
            self.ring.sort_by_key(|(x, z)| x * x + z * z);
            self.ring_view = self.view;
            self.centre = (i32::MIN / 2, 0);
        }
        if c != self.centre {
            self.centre = c;
            for (dx, dz) in self.ring.clone() {
                let k = (c.0 + dx, c.1 + dz);
                if self.slots.contains_key(&k) {
                    continue;
                }
                self.slots.insert(k, Slot { lit: false, lighting: 0, want: 0, drawn: Default::default(), low: 0, look: look(dx * dx + dz * dz, None, self.lidless), pending: 0, ways: [Ways::OPEN; SECTIONS], seen: u16::MAX });
                self.queued.insert(k);
                self.push(Job::Generate(k), (dx * dx + dz * dz) * 4);
            }
            // whatever one has come near to is made again as it looks from there
            let mut again = vec![];
            for (k, s) in &mut self.slots {
                let d = (k.0 - c.0).pow(2) + (k.1 - c.1).pow(2);
                let (was, now) = (s.look, look(d, Some(s.look), self.lidless));
                if was != now {
                    s.look = now;
                    // (nobody has asked for it yet, or it is under way: then it is made anew when it comes. And where nothing is drawn of
                    // what was left bare there may be a cup all the same)
                    let has = if was == Look::Bare { u16::MAX } else { (0..SECTIONS).filter(|i| s.drawn[*i].iter().any(|d| d.is_some())).fold(0u16, |a, i| a | 1 << i) };
                    if s.want != 0 && has != 0 {
                        again.push((*k, has));
                    }
                }
            }
            for (k, has) in again {
                self.remesh(k, has);
            }
            let gone: Vec<Key> = self.slots.keys().filter(|k| (k.0 - c.0).pow(2) + (k.1 - c.1).pow(2) > keep).copied().collect();
            for k in gone {
                let i = (((k.1 & (WRAP - 1)) * WRAP + (k.0 & (WRAP - 1))) * 4) as usize;
                self.mask[i] = 0;
                self.mask_dirty = true;
                if let Some(s) = self.slots.remove(&k) {
                    s.gone();
                }
                self.queued.remove(&k);
                self.dim.remove(&k);
                if !self.store.col(k.0, k.1).is_some_and(|c| c.read().edited) {
                    self.store.cols.write().remove(&k);
                }
            }
        }
        self.stream_far(at);
        let t = Instant::now();
        let budget = Duration::from_secs_f32(budget_ms.max(0.2) / 1000.0);
        while let Some(d) = self.rx.as_ref().and_then(|r| r.try_recv().ok()) {
            match d {
                Done::Generated(k) => {
                    self.queued.remove(&k);
                    if let Some(c) = self.store.col(k.0, k.1) {
                        let mut c = c.write();
                        c.white = self.drifts.at((k.0 * 32 + 16) as f32, c.max_top() as f32, (k.1 * 32 + 16) as f32);
                    }
                    self.try_light(k);
                }
                Done::Lit(k, done) => {
                    // (somebody put out a lamp at the edge of what is there: it is done once the last neighbour has come. And while it
                    // is being worked out once more, what has come is out of date already)
                    let left = self.slots.get_mut(&k).map_or(0, |s| { s.lighting = s.lighting.saturating_sub(1); s.lit = done && s.lighting == 0; s.lighting });
                    if left == 0 && done {
                        self.try_mesh(k);
                    } else if left == 0 {
                        self.try_light(k);
                    }
                }
                Done::Meshed(k, s, v, m, w, look, low) => {
                    if let Some(q) = self.slots.get_mut(&k).filter(|_| v != 0) {
                        q.low = low as usize;
                        if q.ways[s as usize] != w {
                            q.ways[s as usize] = w;
                            self.stale = true;
                        }
                    }
                    self.backlog.push((k, s, v, m, look));
                }
                Done::Far(l, x, z, m) => self.place_far(l, x, z, &m),
            }
            if t.elapsed() > budget {
                break;
            }
        }
        self.light_up();
        // nearest first, and always at least one so the world cannot stall
        let cc = self.centre;
        self.backlog.sort_by_key(|b| Reverse((b.0 .0 - cc.0).pow(2) + (b.0 .1 - cc.1).pow(2)));
        let mut n = 0;
        while let Some((k, s, v, m, look)) = self.backlog.pop() {
            self.place(k, s, v, m, look);
            n += 1;
            if n > 0 && t.elapsed() > budget {
                break;
            }
        }
        self.look_about(at);
        if self.mask_dirty {
            self.mask_dirty = false;
            self.hide_far(at);
            if let (Some(t), Some(i)) = (&mut self.mask_tex, Image::create_from_data(WRAP, WRAP, false, Format::RGBA8, &PackedByteArray::from(self.mask.clone()))) {
                t.update(&i);
            }
        }
        (self.queued.len() + self.dim.len() + self.backlog.len()) as i32 + self.slots.values().filter(|s| s.pending != 0).count() as i32 + self.horizon.values().filter(|h| h.is_none()).count() as i32
    }

    /// A piece of furniture or a workstation as a mesh of its own.
    #[func]
    fn model(&self, kind: GString, culture: i32, tier: i32, seed: i32, fill: f32) -> Option<Gd<ArrayMesh>> {
        let n = kind.to_string();
        let q = if let Some(k) = props::kind(&n) {
            props::model(k, culture as u8, tier as u8, seed as u32, fill)
        } else {
            props::station(block::by_name(&n)?, culture as u8, seed as u32)
        };
        Some(self.quads(&q))
    }
    #[func]
    fn prop_names() -> PackedStringArray {
        props::DEFS.iter().map(|d| GString::from(d.name)).collect()
    }
    #[func]
    fn station_names() -> PackedStringArray {
        block::BLOCKS.iter().filter(|b| b.kind == block::Kind::Model).map(|b| GString::from(b.name)).collect()
    }

    #[func]
    pub fn far_materials(&self) -> Array<Gd<ShaderMaterial>> {
        self.far_mats.iter().cloned().collect()
    }

    #[func]
    pub(crate) fn ground_height(&self, x: f32, z: f32) -> f32 {
        self.gen.as_ref().map_or(64.0, |g| {
            let (h, w) = g.height(x.floor() as i32, z.floor() as i32);
            h.max(w) as f32 + 1.0
        })
    }

    /// First place matching a biome name, near the middle of the map.
    #[func]
    fn find_biome(&self, name: GString) -> Vector3 {
        let Some(g) = &self.gen else { return Vector3::ZERO };
        let n = name.to_string();
        let mut best = (f32::MAX, Vector3::ZERO);
        let side = g.map.side;
        for z in 4..side - 4 {
            for x in 4..side - 4 {
                let i = g.map.ix(x, z);
                let b = bloom_core::world::map::Biome::from_u8(g.map.biome[i]);
                if b.name() != n {
                    continue;
                }
                // prefer the middle of a patch
                let same = [(3, 0), (-3, 0), (0, 3), (0, -3)].iter().filter(|(a, c)| g.map.biome[g.map.ix(x + a, z + c)] == g.map.biome[i]).count();
                let d = ((x - side / 2).pow(2) + (z - side / 2).pow(2)) as f32 + (4 - same) as f32 * 9000.0;
                if d < best.0 {
                    best = (d, Vector3::new((x as f32 + 0.5) * CELL, 0.0, (z as f32 + 0.5) * CELL));
                }
            }
        }
        best.1.y = self.ground_height(best.1.x, best.1.z);
        best.1
    }

    /// Where a landmark of some kind stands, the nearest to the middle of the map.
    #[func]
    fn find_sight(&self, what: GString) -> Vector3 {
        let Some(g) = &self.gen else { return Vector3::ZERO };
        let n = what.to_string();
        let mid = g.map.metres() as i32 / 2;
        g.map.wonders.iter().filter(|w| w.kind.what() == n).min_by_key(|w| (w.x - mid).abs().max((w.z - mid).abs())).map_or(Vector3::ZERO, |w| Vector3::new(w.x as f32, w.y as f32 + 1.0, w.z as f32))
    }

    #[func]
    fn set_block(&mut self, x: i32, y: i32, z: i32, s: i32) -> i32 {
        let Some(c) = self.store.col(x >> 5, z >> 5) else { return -1 };
        let was = {
            let mut c = c.write();
            let was = c.get(x & 31, y, z & 31);
            c.set(x & 31, y, z & 31, s as State);
            c.edited = true;
            c.version += 1;
            c.rebuild_top();
            was
        };
        self.touched(x, z);
        was as i32
    }
    #[func]
    fn get_block(&self, x: i32, y: i32, z: i32) -> i32 {
        self.store.get(x, y, z).map_or(-1, |s| s as i32)
    }
    #[func]
    fn block_name(s: i32) -> GString {
        GString::from(block::block(s as State).name)
    }
}
