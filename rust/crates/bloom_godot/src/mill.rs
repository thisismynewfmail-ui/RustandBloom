//! Machines on the screen (`bloom_mill`): one mesh and one painting for each make, and one sheet of numbers for all of them, on which stands
//! where every part of every machine is just now, how hot it is and how its lamps burn. The sheet goes to the card once a frame; nothing
//! else about a machine is ever sent again.
//!
//! A machine is lit by a lattice: what light there is every two metres round it, in the same stretch of the sheet, so that a press six metres
//! high stands in the same dusk as the wall behind it (`mill.gdshader`).

use crate::conv;
use bloom_mill::rig::{Frame, Pose, Rig};
use bloom_mill::station::{self, Now, Spec};
use bloom_core::color::Canvas;
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, IVec3, Vec3};
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Image, ImageTexture, MeshInstance3D, ShaderMaterial};
use godot::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use std::rc::Rc;
use std::sync::Arc;

/// Numbers to a row of the sheet, four to a texel. (`mill.gdshaderinc` has the same.)
const WIDE: usize = 256;
/// So far apart are the nodes of the light round a machine, in metres.
const STEP: f32 = 2.0;
/// What stands before the lattice in a machine's stretch: nothing, its corner, how many nodes, nothing.
const HEAD: usize = 4;

/// Which model: the make, and which one of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Kind {
    pub make: &'static str,
    pub variant: u8,
    pub house: u8,
    /// in centimetres
    pub long: u32,
}
impl Kind {
    pub fn of(make: &'static str, s: &Spec) -> Kind {
        Kind { make, variant: s.variant, house: s.house, long: (s.long * 100.0).round() as u32 }
    }
    pub fn spec(&self) -> Spec {
        Spec { variant: self.variant, house: self.house, long: self.long as f32 / 100.0 }
    }
}

struct Faces {
    pos: Vec<Vector3>,
    nrm: Vec<Vector3>,
    uv: Vec<Vector2>,
    on: Vec<u8>,
    idx: Vec<i32>,
}
/// All that can be done without the engine.
pub struct Cooked {
    rig: Arc<Rig>,
    parts: Vec<(bool, Faces)>,
    paint: Vec<u8>,
    lo: Vec3,
    hi: Vec3,
}

/// What a make looks like: shared by all that stand anywhere.
pub struct Model {
    pub rig: Arc<Rig>,
    mesh: Gd<ArrayMesh>,
    mats: Vec<Gd<ShaderMaterial>>,
    pub lo: Vec3,
    pub hi: Vec3,
}

fn faces(r: &Rig, idx: &[u32]) -> Faces {
    // only the corners that are wanted, in the order they come
    let mut at: FxHashMap<u32, i32> = FxHashMap::default();
    let mut f = Faces { pos: vec![], nrm: vec![], uv: vec![], on: vec![], idx: Vec::with_capacity(idx.len()) };
    for t in idx.chunks_exact(3) {
        // (they are wound the other way over there; the engine takes clockwise for the front)
        for i in [t[0], t[2], t[1]] {
            let k = *at.entry(i).or_insert_with(|| {
                let v = &r.verts[i as usize];
                f.pos.push(conv::v3(v.p));
                f.nrm.push(conv::v3(v.n));
                f.uv.push(Vector2::new(v.uv.x, v.uv.y));
                f.on.extend([v.bone as u8, (v.bone >> 8) as u8, (v.polish * 255.0) as u8, v.mark * 64]);
                f.pos.len() as i32 - 1
            });
            f.idx.push(k);
        }
    }
    f
}
/// The painting, and it again at half the size, and at half of that, as the engine wants them. Holes do not count.
fn smaller(w: i32, h: i32, px: &[[u8; 4]]) -> Vec<u8> {
    let mut out: Vec<u8> = px.iter().flatten().copied().collect();
    let (mut w, mut h, mut from) = (w as usize, h as usize, 0usize);
    while w > 1 || h > 1 {
        let (a, b) = ((w / 2).max(1), (h / 2).max(1));
        let to = out.len();
        out.reserve(a * b * 4);
        for y in 0..b {
            for x in 0..a {
                let (mut sum, mut n) = ([0u32; 3], 0u32);
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let i = from + ((y * 2 + dy).min(h - 1) * w + (x * 2 + dx).min(w - 1)) * 4;
                    if out[i + 3] > 0 {
                        (0..3).for_each(|c| sum[c] += out[i + c] as u32);
                        n += 1;
                    }
                }
                let k = n.max(1);
                out.extend([(sum[0] / k) as u8, (sum[1] / k) as u8, (sum[2] / k) as u8, if n > 1 { 255 } else { 0 }]);
            }
        }
        (w, h, from) = (a, b, to);
    }
    out
}
/// The millwright's own work, on a thread of his.
pub fn cook(k: &Kind) -> Option<Cooked> {
    let make = station::by_id(k.make)?;
    let rig = make.rig(&k.spec());
    let (mut lo, mut hi) = rig.bounds();
    // as far as anything on it can reach
    let still = rig.solve(&rig.still(), &[]);
    for a in &rig.arms {
        let c = Vec3::from(still.bones[a.foot as usize].translation);
        let r = Vec3::splat(a.lift + a.l1 + a.l2 + a.l3);
        (lo, hi) = (lo.min(c - r), hi.max(c + r));
    }
    let room = Vec3::new(make.room[0] * 0.5, make.room[2], make.room[1] * 0.5);
    (lo, hi) = (lo.min(Vec3::new(-room.x, -0.5, -room.z)) - 0.6, hi.max(room) + 0.6);
    let mut parts = vec![(false, faces(&rig, &rig.idx))];
    if !rig.open.is_empty() {
        parts.push((true, faces(&rig, &rig.open)));
    }
    Some(Cooked { paint: smaller(rig.w, rig.h, &rig.px), parts, lo, hi, rig: Arc::new(rig) })
}
fn serve(c: Cooked, sheet: &Option<Gd<ImageTexture>>) -> Option<Model> {
    let img = Image::create_from_data(c.rig.w, c.rig.h, true, Format::RGBA8, &PackedByteArray::from(c.paint))?;
    let atlas = ImageTexture::create_from_image(&img)?;
    let base = crate::kept::materials("mill", || vec![crate::world::shader("res://shaders/mill.gdshader"), crate::world::shader("res://shaders/mill_open.gdshader")]);
    let mut mesh = ArrayMesh::new_gd();
    let mut mats = vec![];
    for (open, f) in c.parts {
        if f.idx.is_empty() {
            continue;
        }
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(f.pos).to_variant());
        a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(f.nrm).to_variant());
        a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(f.uv).to_variant());
        a.set(ArrayType::CUSTOM0.ord() as usize, &PackedByteArray::from(f.on).to_variant());
        a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(f.idx).to_variant());
        let flags = (ArrayCustomFormat::RGBA8_UNORM.ord() as u64) << ArrayFormat::CUSTOM0_SHIFT.ord();
        mesh.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a.upcast_any_array()).flags(ArrayFormat::from_ord(flags)).done();
        let mut m = base[open as usize].duplicate_resource();
        m.set_shader_parameter("atlas", &atlas.to_variant());
        if let Some(t) = sheet {
            m.set_shader_parameter("poses", &t.to_variant());
        }
        let i = mesh.get_surface_count() - 1;
        mesh.surface_set_material(i, &m);
        mats.push(m);
    }
    Some(Model { rig: c.rig, mesh, mats, lo: c.lo, hi: c.hi })
}

/// One that stands somewhere.
struct Stand {
    model: Rc<Model>,
    node: Gd<MeshInstance3D>,
    at: Affine3A,
    first: usize,
    texels: usize,
    grid: IVec3,
    lo: Vec3,
}

/// Everything that has been set up, and the sheet they are all written on.
#[derive(Default)]
pub struct Floor {
    models: FxHashMap<Kind, Rc<Model>>,
    asked: FxHashSet<Kind>,
    shop: Option<(Sender<Kind>, Receiver<(Kind, Option<Cooked>)>)>,
    stands: FxHashMap<u64, Stand>,
    numbers: Vec<f32>,
    free: Vec<(usize, usize)>,
    end: usize,
    rows: usize,
    sheet: Option<Gd<ImageTexture>>,
    stale: bool,
}

impl Floor {
    /// The model, if it has been made; asking for it is asking for it to be made. `now`: whoever cannot wait.
    pub fn model(&mut self, k: Kind, now: bool) -> Option<Rc<Model>> {
        if let Some(m) = self.models.get(&k) {
            return Some(m.clone());
        }
        if now {
            let m = Rc::new(serve(cook(&k)?, &self.sheet)?);
            self.models.insert(k, m.clone());
            return Some(m);
        }
        if self.asked.insert(k) {
            let (jobs, _) = self.shop.get_or_insert_with(|| {
                let (jobs, rx) = unbounded::<Kind>();
                let (tx, done) = unbounded();
                bloom_core::crew::run("millwright", move || {
                    while let Ok(k) = rx.recv() {
                        if tx.send((k, cook(&k))).is_err() {
                            return;
                        }
                    }
                });
                (jobs, done)
            });
            let _ = jobs.send(k);
        }
        None
    }
    /// Once a frame: one that has been finished meanwhile is hung up.
    pub fn frame(&mut self) {
        let Some((_, done)) = &self.shop else { return };
        if let Ok((k, c)) = done.try_recv() {
            if let Some(m) = c.and_then(|c| serve(c, &self.sheet)) {
                self.models.insert(k, Rc::new(m));
            }
        }
    }

    fn take(&mut self, n: usize) -> usize {
        if let Some(i) = self.free.iter().position(|f| f.1 >= n) {
            let (at, long) = self.free[i];
            if long == n { self.free.swap_remove(i); } else { self.free[i] = (at + n, long - n); }
            return at;
        }
        let at = self.end;
        self.end += n;
        let rows = self.end.div_ceil(WIDE).max(1).next_multiple_of(16);
        if rows > self.rows {
            self.rows = rows;
            self.numbers.resize(rows * WIDE * 4, 0.0);
            self.sheet = None;
        }
        at
    }

    /// Set one up, or leave it standing as it is. Says whether it stands.
    pub fn put(&mut self, key: u64, kind: Kind, at: Affine3A, on: &mut Gd<Node3D>, now: bool) -> bool {
        if let Some(s) = self.stands.get_mut(&key) {
            if s.at != at {
                s.at = at;
                s.node.set_transform(conv::xf(&at, 1.0));
            }
            return true;
        }
        let Some(model) = self.model(kind, now) else { return false };
        let grid = ((model.hi - model.lo) / STEP).ceil().as_ivec3() + IVec3::ONE;
        let texels = HEAD + (grid.x * grid.y * grid.z) as usize + model.rig.bones.len() * 4;
        let first = self.take(texels);
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&model.mesh);
        node.set_instance_shader_parameter("first", &(first as f32).to_variant());
        node.set_custom_aabb(Aabb::new(conv::v3(model.lo), conv::v3(model.hi - model.lo)));
        node.set_transform(conv::xf(&at, 1.0));
        node.set_cast_shadows_setting(godot::classes::geometry_instance_3d::ShadowCastingSetting::OFF);
        on.add_child(&node);
        let n = &mut self.numbers[first * 4..];
        n[4..12].copy_from_slice(&[model.lo.x, model.lo.y, model.lo.z, 1.0 / STEP, grid.x as f32, grid.y as f32, grid.z as f32, 0.0]);
        let lo = model.lo;
        self.stands.insert(key, Stand { model, node, at, first, texels, grid, lo });
        let (p, f) = { let r = &self.stands[&key].model.rig; let p = r.still(); let f = r.solve(&p, &[]); (p, f) };
        self.pose(key, &p, &f);
        true
    }
    /// Take away whatever is not wanted any more.
    pub fn keep(&mut self, f: impl Fn(u64) -> bool) {
        let gone: Vec<u64> = self.stands.keys().copied().filter(|k| !f(*k)).collect();
        for k in gone {
            if let Some(mut s) = self.stands.remove(&k) {
                s.node.queue_free();
                self.free.push((s.first, s.texels));
            }
        }
    }
    pub fn rig(&self, key: u64) -> Option<Arc<Rig>> {
        self.stands.get(&key).map(|s| s.model.rig.clone())
    }
    pub fn at(&self, key: u64) -> Option<Affine3A> {
        self.stands.get(&key).map(|s| s.at)
    }
    pub fn node(&mut self, key: u64) -> Option<&mut Gd<MeshInstance3D>> {
        self.stands.get_mut(&key).map(|s| &mut s.node)
    }

    /// What light there is round it: `f` says it of any place in the world, lamps and sky, 0..1; less than nought in the sky where no light counts.
    pub fn light(&mut self, key: u64, f: &mut dyn FnMut(Vec3) -> [f32; 4]) {
        let Some(s) = self.stands.get(&key) else { return };
        let from = (s.first + HEAD) * 4;
        for i in 0..s.grid.x * s.grid.y * s.grid.z {
            let q = s.lo + IVec3::new(i % s.grid.x, i / s.grid.x % s.grid.y, i / (s.grid.x * s.grid.y)).as_vec3() * STEP;
            let l = f(Vec3::from(s.at.transform_point3(q)));
            self.numbers[from + i as usize * 4..][..4].copy_from_slice(&l);
        }
        self.stale = true;
    }
    /// How it stands just now.
    pub fn pose(&mut self, key: u64, p: &Pose, f: &Frame) {
        let Some(s) = self.stands.get(&key) else { return };
        let glow = s.model.rig.glow(p);
        let mut i = (s.first + HEAD + (s.grid.x * s.grid.y * s.grid.z) as usize) * 4;
        for (k, b) in f.bones.iter().enumerate() {
            let (x, y, z, t) = (b.matrix3.x_axis, b.matrix3.y_axis, b.matrix3.z_axis, b.translation);
            self.numbers[i..i + 16].copy_from_slice(&[x.x, y.x, z.x, t.x, x.y, y.y, z.y, t.y, x.z, y.z, z.z, t.z, p.heat[k], glow[k], 0.0, 0.0]);
            i += 16;
        }
        self.stale = true;
    }
    /// All that has been written goes to the card, at once.
    pub fn flush(&mut self) {
        if !self.stale || self.rows == 0 {
            return;
        }
        self.stale = false;
        let bytes: &[u8] = unsafe { std::slice::from_raw_parts(self.numbers.as_ptr() as *const u8, self.numbers.len() * 4) };
        let Some(pic) = Image::create_from_data(WIDE as i32, self.rows as i32, false, Format::RGBAF, &PackedByteArray::from(bytes)) else { return };
        match &mut self.sheet {
            Some(t) => t.update(&pic),
            None => {
                self.sheet = ImageTexture::create_from_image(&pic);
                if let Some(t) = &self.sheet {
                    for m in self.models.values() {
                        for q in &m.mats {
                            q.clone().set_shader_parameter("poses", &t.to_variant());
                        }
                    }
                }
            }
        }
    }
    pub fn standing(&self) -> usize {
        self.stands.len()
    }
}

/// For the studio: one machine by itself, with nothing round it.
#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct MillShow {
    base: Base<Node3D>,
    floor: Floor,
    kind: Option<Kind>,
    score: Option<bloom_mill::score::Score>,
    lights: Vec<(Vec3, [f32; 3], f32)>,
}
#[godot_api]
impl MillShow {
    /// Every make there is, by the names they are saved by.
    #[func]
    fn makes() -> PackedStringArray {
        station::ALL.iter().map(|m| GString::from(m.id)).collect()
    }
    /// Set one up: `{variant, house, long, option, seed, has, tall, grade, cruel, fight, much, idle}`. Says how long it takes.
    #[func]
    fn set_up(&mut self, id: GString, o: VarDictionary) -> f32 {
        let n = |k: &str, d: f32| o.get(k).and_then(|v| v.try_to::<f64>().ok()).map_or(d, |v| v as f32);
        let Some(make) = station::by_id(&id.to_string()) else { return 0.0 };
        let spec = Spec { variant: n("variant", 0.0) as u8, long: n("long", 6.0), house: n("house", 0.0) as u8 };
        let kind = Kind::of(make.id, &spec);
        let mut me = self.base().clone().upcast::<Node3D>();
        self.floor.keep(|_| false);
        self.floor.put(1, kind, Affine3A::IDENTITY, &mut me, true);
        self.kind = Some(kind);
        let Some(rig) = self.floor.rig(1) else { return 0.0 };
        let job = station::Job { option: n("option", 0.0) as u8, seed: n("seed", 1.0) as u64, has: n("has", 63.0) as u8, tall: n("tall", 1.65), grade: n("grade", 4.0) as u8, awake: n("awake", 1.0) > 0.5, cruel: n("cruel", 0.5), fight: n("fight", 0.7), much: n("much", 0.5) };
        self.score = (n("idle", 0.0) < 0.5).then(|| (make.score)(&rig, &spec, &job));
        self.score.as_ref().map_or(6.0, |s| s.long)
    }
    /// Light as a hall has it: from here, so bright in each colour, fading so far.
    #[func]
    fn lamp(&mut self, at: Vector3, hue: Color, far: f32) {
        self.lights.push((conv::g3(at), [hue.r, hue.g, hue.b], far));
        let l = self.lights.clone();
        self.floor.light(1, &mut |p| {
            let mut c = [0.0f32; 4];
            for (at, rgb, far) in &l {
                let k = (1.0 - (*at - p).abs().element_sum() / far).max(0.0);
                (0..3).for_each(|i| c[i] = c[i].max(rgb[i] * k));
            }
            c
        });
    }
    /// How it is so many seconds into it.
    #[func]
    fn moment(&mut self, t: f32) {
        let (Some(kind), Some(rig)) = (self.kind, self.floor.rig(1)) else { return };
        let Some(make) = station::by_id(kind.make) else { return };
        let spec = kind.spec();
        let mut p = rig.still();
        (p.now, p.rate) = (t, 1.0);
        (make.habit)(&rig, &spec, &mut p, &Now { clock: t, run: t, rate: 1.0, t: self.score.as_ref().map(|_| t), eyes: Some(Vec3::new(1.5, 1.6, -5.0)), mood: 0.3, awake: 1.0, seed: 1, ..Default::default() });
        if let Some(s) = &self.score {
            s.pose(&mut p, t);
        }
        let fig = bloom_mill::body::Figure::new(1.65);
        let mut who = vec![];
        let mut f = rig.solve(&p, &who);
        for _ in 0..3 {
            who = self.score.as_ref().map(|s| s.held(&rig, &p, &f, &who, t)).unwrap_or_default().iter().map(|h| fig.pose(h, t)).collect();
            f = rig.solve(&p, &who);
        }
        self.floor.pose(1, &p, &f);
        self.floor.flush();
    }
}
#[allow(dead_code)]
fn _c(_: Canvas) {}
