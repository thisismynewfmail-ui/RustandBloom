//! `BloomTerrain`: streams the voxel world around a point.
//!
//! Worker threads generate, light and mesh. The main thread only uploads finished
//! meshes, a few per frame inside a time budget, so walking never hitches.

use bloom_core::world::block::{self, State};
use bloom_core::world::chunk::*;
use bloom_core::world::gen::Generator;
use bloom_core::world::map::{Map, CELL, MAP};
use bloom_core::world::mesh::{self, Mesh, SectionMesh};
use bloom_core::world::{light, tex};
use crossbeam_channel::{unbounded, Receiver, Sender};
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Image, ImageTexture, MeshInstance3D, ShaderMaterial, Texture2DArray};
use godot::prelude::*;
use parking_lot::Mutex;
use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

type Key = (i32, i32);

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Job {
    Generate(Key),
    Light(Key),
    /// column and section
    Mesh(Key, i32),
}

enum Done {
    Generated(Key),
    Lit(Key),
    Meshed(Key, i32, u32, Option<Box<SectionMesh>>),
}

struct Pool {
    queue: Mutex<BinaryHeap<Reverse<(i32, Job)>>>,
    wake: parking_lot::Condvar,
    lock: Mutex<()>,
    stop: AtomicBool,
    busy: AtomicI32,
}

struct Slot {
    lit: bool,
    lighting: bool,
    /// per section: version meshed, being meshed
    want: u32,
    nodes: [Option<Gd<MeshInstance3D>>; SECTIONS],
    pending: u8,
}

#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct BloomTerrain {
    base: Base<Node3D>,
    #[export]
    solid: Option<Gd<ShaderMaterial>>,
    #[export]
    cut: Option<Gd<ShaderMaterial>>,
    #[export]
    blend: Option<Gd<ShaderMaterial>>,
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
    backlog: Vec<(Key, i32, u32, Option<Box<SectionMesh>>)>,
}

fn upload(m: &mut Gd<ArrayMesh>, s: &Mesh, mat: &Option<Gd<ShaderMaterial>>) {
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

fn worker(p: Arc<Pool>, store: Arc<Store>, gen: Arc<Generator>, tx: Sender<Done>) {
    let mut sc = light::Scratch::default();
    let near = |k: Key| -> Option<[ColRef; 9]> {
        let mut v = Vec::with_capacity(9);
        for dz in -1..=1 {
            for dx in -1..=1 {
                v.push(store.col(k.0 + dx, k.1 + dz)?);
            }
        }
        v.try_into().ok()
    };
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
                if let Some(n) = near(k) {
                    let l = light::solve(&n, &mut sc);
                    let mut c = n[4].write();
                    c.light = l;
                    c.lit = true;
                }
                let _ = tx.send(Done::Lit(k));
            }
            Job::Mesh(k, s) => {
                let r = near(k).map(|n| {
                    let v = n[4].read().version;
                    (v, mesh::build(&n, s).filter(|m| !m.is_empty()).map(Box::new))
                });
                let (v, m) = r.unwrap_or((0, None));
                let _ = tx.send(Done::Meshed(k, s, v, m));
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
    }
}

impl BloomTerrain {
    pub fn start(&mut self, gen: Arc<Generator>, store: Arc<Store>) {
        let (tx, rx) = unbounded();
        let pool = Arc::new(Pool { queue: Mutex::default(), wake: parking_lot::Condvar::new(), lock: Mutex::new(()), stop: AtomicBool::new(false), busy: AtomicI32::new(0) });
        // leave a core each for the renderer and the simulation
        let n = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(2).clamp(1, 10);
        for i in 0..n {
            let (p, s, g, t) = (pool.clone(), store.clone(), gen.clone(), tx.clone());
            std::thread::Builder::new().name(format!("bloom-chunk-{i}")).spawn(move || worker(p, s, g, t)).expect("spawn worker");
        }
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
    fn pri(&self, k: Key) -> i32 {
        let (dx, dz) = (k.0 - self.centre.0, k.1 - self.centre.1);
        dx * dx + dz * dz
    }

    /// Start lighting any column whose neighbours have all arrived.
    fn try_light(&mut self, k: Key) {
        for dz in -1..=1 {
            for dx in -1..=1 {
                let c = (k.0 + dx, k.1 + dz);
                let all = (-1..=1).all(|b| (-1..=1).all(|a| self.store.col(c.0 + a, c.1 + b).is_some()));
                if !all {
                    continue;
                }
                let p = self.pri(c);
                if let Some(s) = self.slots.get_mut(&c) {
                    if !s.lit && !s.lighting {
                        s.lighting = true;
                        self.push(Job::Light(c), p * 4 + 1);
                    }
                }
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
                    self.remesh(c, 0xFF);
                }
            }
        }
    }
    fn remesh(&mut self, k: Key, sections: u8) {
        let Some(c) = self.store.col(k.0, k.1) else { return };
        let v = c.read().version;
        let p = self.pri(k);
        if let Some(s) = self.slots.get_mut(&k) {
            s.want = v;
            let new = sections & !s.pending;
            s.pending |= sections;
            for i in 0..SECTIONS as i32 {
                if new >> i & 1 == 1 {
                    self.push(Job::Mesh(k, i), p * 4 + 2);
                }
            }
        }
    }

    /// Recompute light and meshes after blocks changed.
    pub fn touched(&mut self, x: i32, y: i32, z: i32) {
        let _ = y;
        // light reaches 15 blocks, so up to four columns are affected
        let mut seen = FxHashSet::default();
        for (dx, dz) in [(0, 0), (-15, 0), (15, 0), (0, -15), (0, 15), (-15, -15), (15, 15), (-15, 15), (15, -15)] {
            let k = ((x + dx) >> 5, (z + dz) >> 5);
            if seen.insert(k) {
                if let Some(s) = self.slots.get_mut(&k) {
                    s.lighting = true;
                    s.lit = false;
                    s.want = 0;
                    self.push(Job::Light(k), -1);
                }
            }
        }
    }
}

#[godot_api]
impl BloomTerrain {
    /// Bare terrain, for the studio.
    #[func]
    fn start_test(&mut self, seed: i64) {
        let map = Arc::new(Map::generate(seed as u64));
        self.start(Arc::new(Generator { map, over: None }), Arc::default());
    }

    #[func]
    fn textures() -> Option<Gd<Texture2DArray>> {
        let mut v: Array<Gd<Image>> = Array::new();
        for c in tex::all() {
            v.push(&crate::conv::image(c, true));
        }
        let mut t = Texture2DArray::new_gd();
        t.create_from_images(&v);
        Some(t)
    }

    /// Climate at map resolution: temperature, rain, biome, blight. Tints foliage.
    #[func]
    fn climate(&self) -> Option<Gd<ImageTexture>> {
        let m = &self.gen.as_ref()?.map;
        let mut b = Vec::with_capacity((MAP * MAP * 4) as usize);
        for i in 0..(MAP * MAP) as usize {
            b.extend_from_slice(&[(m.temp[i] * 255.0) as u8, (m.rain[i] * 255.0) as u8, m.biome[i] * 8, if m.biome[i] == 19 { 255 } else { 0 }]);
        }
        let i = Image::create_from_data(MAP, MAP, false, Format::RGBA8, &PackedByteArray::from(b))?;
        ImageTexture::create_from_image(&i)
    }

    /// Call every frame with the viewer's position. Returns columns still missing.
    #[func]
    fn stream(&mut self, at: Vector3, budget_ms: f32) -> i32 {
        let c = ((at.x as i32) >> 5, (at.z as i32) >> 5);
        if self.ring.is_empty() || self.ring_view != self.view {
            let r = self.view + 2;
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
                self.slots.insert(k, Slot { lit: false, lighting: false, want: 0, nodes: Default::default(), pending: 0 });
                self.queued.insert(k);
                self.push(Job::Generate(k), (dx * dx + dz * dz) * 4);
            }
            let far = (self.view + 4).pow(2);
            let gone: Vec<Key> = self.slots.keys().filter(|k| (k.0 - c.0).pow(2) + (k.1 - c.1).pow(2) > far).copied().collect();
            for k in gone {
                if let Some(s) = self.slots.remove(&k) {
                    for mut n in s.nodes.into_iter().flatten() {
                        n.queue_free();
                    }
                }
                self.queued.remove(&k);
                let keep = self.store.col(k.0, k.1).is_some_and(|c| c.read().edited);
                if !keep {
                    self.store.cols.write().remove(&k);
                }
            }
        }
        let t = Instant::now();
        let budget = Duration::from_secs_f32(budget_ms.max(0.2) / 1000.0);
        while let Some(d) = self.rx.as_ref().and_then(|r| r.try_recv().ok()) {
            match d {
                Done::Generated(k) => {
                    self.queued.remove(&k);
                    self.try_light(k);
                }
                Done::Lit(k) => {
                    if let Some(s) = self.slots.get_mut(&k) {
                        s.lit = true;
                        s.lighting = false;
                    }
                    self.try_mesh(k);
                }
                Done::Meshed(k, s, v, m) => self.backlog.push((k, s, v, m)),
            }
            if t.elapsed() > budget {
                break;
            }
        }
        // nearest first, and always at least one so the world cannot stall
        let cc = self.centre;
        self.backlog.sort_by_key(|b| Reverse((b.0 .0 - cc.0).pow(2) + (b.0 .1 - cc.1).pow(2)));
        let mut n = 0;
        while let Some((k, s, v, m)) = self.backlog.pop() {
            self.place(k, s, v, m);
            n += 1;
            if n > 0 && t.elapsed() > budget {
                break;
            }
        }
        (self.queued.len() + self.backlog.len()) as i32 + self.slots.values().filter(|s| s.pending != 0).count() as i32
    }

    fn place(&mut self, k: Key, s: i32, v: u32, m: Option<Box<SectionMesh>>) {
        let (solid, cut, blend) = (self.solid.clone(), self.cut.clone(), self.blend.clone());
        let Some(slot) = self.slots.get_mut(&k) else { return };
        slot.pending &= !(1 << s);
        let stale = v != slot.want && slot.want != 0;
        match m {
            None => {
                if let Some(mut n) = slot.nodes[s as usize].take() {
                    n.queue_free();
                }
            }
            Some(m) => {
                let mut am = ArrayMesh::new_gd();
                upload(&mut am, &m.solid, &solid);
                upload(&mut am, &m.cut, &cut);
                upload(&mut am, &m.blend, &blend);
                if let Some(n) = &mut slot.nodes[s as usize] {
                    n.set_mesh(&am);
                } else {
                    let mut n = MeshInstance3D::new_alloc();
                    n.set_mesh(&am);
                    n.set_position(Vector3::new(k.0 as f32 * 32.0, s as f32 * 32.0, k.1 as f32 * 32.0));
                    slot.nodes[s as usize] = Some(n.clone());
                    self.base_mut().add_child(&n);
                }
            }
        }
        if stale {
            self.remesh(k, 1 << s);
        }
    }

    #[func]
    fn ground_height(&self, x: f32, z: f32) -> f32 {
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
        for z in 4..MAP - 4 {
            for x in 4..MAP - 4 {
                let i = bloom_core::world::map::mi(x, z);
                let b = bloom_core::world::map::Biome::from_u8(g.map.biome[i]);
                if b.name() != n {
                    continue;
                }
                // prefer the middle of a patch
                let same = [(3, 0), (-3, 0), (0, 3), (0, -3)].iter().filter(|(a, c)| g.map.biome[bloom_core::world::map::mi(x + a, z + c)] == g.map.biome[i]).count();
                let d = ((x - MAP / 2).pow(2) + (z - MAP / 2).pow(2)) as f32 + (4 - same) as f32 * 9000.0;
                if d < best.0 {
                    best = (d, Vector3::new((x as f32 + 0.5) * CELL, 0.0, (z as f32 + 0.5) * CELL));
                }
            }
        }
        best.1.y = self.ground_height(best.1.x, best.1.z);
        best.1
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
        self.touched(x, y, z);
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
