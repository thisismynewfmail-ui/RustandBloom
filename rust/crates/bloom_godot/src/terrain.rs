//! `BloomTerrain`: streams the voxel world around a point.
//!
//! Worker threads generate, light and mesh. The main thread only uploads finished
//! meshes, a few per frame inside a time budget, so walking never hitches.

use bloom_core::world::block::{self, State};
use bloom_core::world::chunk::*;
use bloom_core::world::gen::Generator;
use bloom_core::world::map::{CELL, MAP};
use bloom_core::world::mesh::{self, Mesh, SectionMesh};
use bloom_core::world::far::{self, FarMesh, LEVELS};
use bloom_core::world::tread::{self, Tread};
use bloom_core::world::weather::Drifts;
use bloom_core::world::{light, props, tex};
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
/// Side of the picture that tells the horizon what stands in front of it: columns wrap round it, and
/// it holds exactly the whole map in the finest far tiles.
const WRAP: i32 = 128;

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Job {
    Generate(Key),
    Light(Key),
    /// column and section
    Mesh(Key, i32),
    /// level and tile of the horizon
    Far(u8, i32, i32),
}

enum Done {
    Generated(Key),
    Lit(Key),
    Meshed(Key, i32, u32, Option<Box<SectionMesh>>),
    Far(u8, i32, i32, Box<FarMesh>),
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
    plants: [Option<Gd<MeshInstance3D>>; SECTIONS],
    pending: u16,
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
    backlog: Vec<(Key, i32, u32, Option<Box<SectionMesh>>)>,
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
            Job::Far(l, x, z) => {
                let m = far::build(&gen, l as usize, x, z);
                let _ = tx.send(Done::Far(l, x, z, Box::new(m)));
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
                    self.remesh(c, u16::MAX);
                }
            }
        }
    }
    fn remesh(&mut self, k: Key, sections: u16) {
        let sections = sections & ((1 << SECTIONS) - 1);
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
        let mut want: FxHashSet<(u8, i32, i32)> = FxHashSet::default();
        for (l, (size, _)) in LEVELS.iter().enumerate() {
            let r = [820.0, 2700.0, 1e9][l] * self.horizon_scale;
            let n = MAP * CELL as i32 / size;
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
        if self.slots.get(&(x >> 5, z >> 5)).is_none_or(|s| s.want == 0) {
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
        self.queued.len() + self.backlog.len()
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

    fn place(&mut self, k: Key, s: i32, v: u32, m: Option<Box<SectionMesh>>) {
        let (solid, cut, blend) = (self.solid.clone(), self.cut.clone(), self.blend.clone());
        let Some(slot) = self.slots.get_mut(&k) else { return };
        slot.pending &= !(1 << s);
        if slot.pending == 0 {
            let i = (((k.1 & (WRAP - 1)) * WRAP + (k.0 & (WRAP - 1))) * 4) as usize;
            self.mask[i] = 255;
            self.mask_dirty = true;
        }
        let stale = v != slot.want && slot.want != 0;
        match m {
            None => {
                for mut n in [slot.nodes[s as usize].take(), slot.plants[s as usize].take()].into_iter().flatten() {
                    n.queue_free();
                }
            }
            Some(m) => {
                let at = Vector3::new(k.0 as f32 * 32.0, s as f32 * 32.0, k.1 as f32 * 32.0);
                if let Some(mut n) = slot.plants[s as usize].take() {
                    n.queue_free();
                }
                let green = (!m.plant.idx.is_empty()).then(|| {
                    let mut am = ArrayMesh::new_gd();
                    upload(&mut am, &m.plant, &cut);
                    let mut n = MeshInstance3D::new_alloc();
                    n.set_mesh(&am);
                    n.set_position(at);
                    n.set_cast_shadows_setting(godot::classes::geometry_instance_3d::ShadowCastingSetting::OFF);
                    n.set_visibility_range_end(150.0);
                    n
                });
                slot.plants[s as usize] = green.clone();
                let mut am = ArrayMesh::new_gd();
                upload(&mut am, &m.solid, &solid);
                upload(&mut am, &m.cut, &cut);
                upload(&mut am, &m.blend, &blend);
                if let Some(n) = &mut slot.nodes[s as usize] {
                    n.set_mesh(&am);
                } else {
                    let mut n = MeshInstance3D::new_alloc();
                    n.set_mesh(&am);
                    n.set_position(at);
                    slot.nodes[s as usize] = Some(n.clone());
                    self.base_mut().add_child(&n);
                }
                if let Some(g) = green {
                    self.base_mut().add_child(&g);
                }
            }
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
                if let Some(s) = self.slots.get_mut(&k) {
                    // (one that was never lit will be as soon as all its neighbours are there. Before that there is
                    // nothing to light it by, and it would only be taken for lit, with the sky in all its rooms)
                    if !s.lit && !s.lighting {
                        continue;
                    }
                    s.lighting = true;
                    s.lit = false;
                    s.want = 0;
                    self.push(Job::Light(k), -1);
                }
            }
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

    /// The lie of every texel, layer for layer with `textures`.
    pub fn reliefs() -> Option<Gd<Texture2DArray>> {
        let v: Array<Gd<Image>> = tex::relief().iter().map(|c| crate::conv::image(c, true)).collect();
        let mut t = Texture2DArray::new_gd();
        t.create_from_images(&v);
        Some(t)
    }

    /// Climate at map resolution: temperature, rain, biome, blight. Tints foliage.
    #[func]
    pub fn climate(&self) -> Option<Gd<ImageTexture>> {
        let m = &self.gen.as_ref()?.map;
        let mut b = Vec::with_capacity((MAP * MAP * 4) as usize);
        for i in 0..(MAP * MAP) as usize {
            b.extend_from_slice(&[(m.temp[i] * 255.0) as u8, (m.rain[i] * 255.0) as u8, m.biome[i] * 7, if m.biome[i] == bloom_core::world::map::Biome::Blight as u8 { 255 } else { 0 }]);
        }
        let i = Image::create_from_data(MAP, MAP, false, Format::RGBA8, &PackedByteArray::from(b))?;
        ImageTexture::create_from_image(&i)
    }

    /// Call every frame with the viewer's position. Returns columns still missing.
    #[func]
    pub fn stream(&mut self, at: Vector3, budget_ms: f32) -> i32 {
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
                self.slots.insert(k, Slot { lit: false, lighting: false, want: 0, nodes: Default::default(), plants: Default::default(), pending: 0 });
                self.queued.insert(k);
                self.push(Job::Generate(k), (dx * dx + dz * dz) * 4);
            }
            let far = (self.view + 4).pow(2);
            let gone: Vec<Key> = self.slots.keys().filter(|k| (k.0 - c.0).pow(2) + (k.1 - c.1).pow(2) > far).copied().collect();
            for k in gone {
                let i = (((k.1 & (WRAP - 1)) * WRAP + (k.0 & (WRAP - 1))) * 4) as usize;
                self.mask[i] = 0;
                self.mask_dirty = true;
                if let Some(s) = self.slots.remove(&k) {
                    for mut n in s.nodes.into_iter().chain(s.plants).flatten() {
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
                Done::Lit(k) => {
                    if let Some(s) = self.slots.get_mut(&k) {
                        s.lit = true;
                        s.lighting = false;
                    }
                    self.try_mesh(k);
                }
                Done::Meshed(k, s, v, m) => self.backlog.push((k, s, v, m)),
                Done::Far(l, x, z, m) => self.place_far(l, x, z, &m),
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
        if self.mask_dirty {
            self.mask_dirty = false;
            if let (Some(t), Some(i)) = (&mut self.mask_tex, Image::create_from_data(WRAP, WRAP, false, Format::RGBA8, &PackedByteArray::from(self.mask.clone()))) {
                t.update(&i);
            }
        }
        (self.queued.len() + self.backlog.len()) as i32 + self.slots.values().filter(|s| s.pending != 0).count() as i32 + self.horizon.values().filter(|h| h.is_none()).count() as i32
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

    /// Where a landmark of some kind stands, the nearest to the middle of the map.
    #[func]
    fn find_sight(&self, what: GString) -> Vector3 {
        let Some(g) = &self.gen else { return Vector3::ZERO };
        let n = what.to_string();
        let mid = MAP * CELL as i32 / 2;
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
