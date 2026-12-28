//! Animals on screen, all of a kind at a time.
//!
//! A kind has one mesh (`world/fauna.rs`), and every one of them that is near is a copy of it. Where the
//! bones of each are is worked out by the core (`anim/beast.rs`) and goes over on one sheet of numbers for
//! all of them, once a frame. Hides are painted on a thread of their own, one for each animal that has been
//! met, and kept in a stack that belongs to the kind; until its own is dry an animal is not shown.

use crate::conv;
use bloom_core::anim::beast::Walker;
use bloom_core::genome::Coat;
use bloom_core::life::beast::*;
use bloom_core::life::live::wrap;
use bloom_core::life::person::Id;
use bloom_core::life::space;
use bloom_core::world::lit::{Air, Lit};
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::fauna::{self, Look, Skin};
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::Vec3;
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{ArrayMesh, Image, ImageTexture, MultiMesh, MultiMeshInstance3D, ShaderMaterial, Texture2DArray};
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::Arc;

/// Further off than this nobody is drawn, metres; and whoever is further than `NEAR` moves every third frame.
const FAR: f32 = 150.0;
const NEAR: f32 = 42.0;
/// How wide the sheet of numbers is; the shader has the same.
const WIDE: usize = 256;

type Job = (Id, u8, Look, Arc<Coat>);
type Done = (Id, u8, Look, Skin);

/// Everybody of one kind.
struct Flock {
    node: Gd<MultiMeshInstance3D>,
    many: Gd<MultiMesh>,
    mat: Gd<ShaderMaterial>,
    /// hides, one to a layer, and which are taken
    pictures: Vec<Gd<Image>>,
    stack: Option<Gd<Texture2DArray>>,
    used: Vec<bool>,
    room: i32,
}

struct Pup {
    kind: u8,
    was: Shape,
    now: Shape,
    at: f64,
    look: Vec3,
    walk: Walker,
    /// which layer its hide is, and which hide that is
    layer: Option<u32>,
    wears: Look,
    asked: Look,
    /// the light it stands in, and what the weather has left on it
    lit: Lit,
    wet: f32,
    beat: u32,
    owed: f32,
    pos: Vec3,
    /// put it where it is before it is first shown
    fresh: bool,
    /// until one looks again whether anything stands before it, and for how many looks something has
    peek: f32,
    walled: u8,
}

pub struct Flocks {
    kinds: FxHashMap<u8, Flock>,
    pups: FxHashMap<Id, Pup>,
    sheet: Option<Gd<ImageTexture>>,
    rows: usize,
    numbers: Vec<f32>,
    jobs: Sender<Job>,
    dry: Receiver<Done>,
    clock: f64,
    /// nothing is in the way of the eye (see `Cast::bare`); and how much nearer a glass brings things
    pub bare: bool,
    pub zoom: f32,
    /// where feet came down: where, how hard, and whether it was iron
    pub steps: Vec<(Vec3, f32, bool)>,
    /// where a foot has been set down, which way it points, and how large it is
    pub prints: Vec<(Vec3, f32, f32)>,
    /// milliseconds a frame of them takes, smoothed, and the most it took
    pub ms: (f32, f32),
}
impl Default for Flocks {
    fn default() -> Flocks {
        let (jobs, rx) = unbounded::<Job>();
        let (tx, dry) = unbounded::<Done>();
        bloom_core::crew::run("furrier", move || {
            while let Ok((id, kind, look, coat)) = rx.recv() {
                let Some(mut s) = fauna::skin(kind, &coat, &look) else { continue };
                smaller(&mut s);
                if tx.send((id, kind, look, s)).is_err() {
                    return;
                }
            }
        });
        Flocks { kinds: Default::default(), pups: Default::default(), sheet: None, rows: 0, numbers: vec![], jobs, dry, clock: 0.0, steps: vec![], prints: vec![], ms: (0.0, 0.0), bare: false, zoom: 1.0 }
    }
}

/// A kind's mesh, as the shader wants it: bones by number, places in texels of the standing animal.
fn mesh(k: u8) -> Option<Gd<ArrayMesh>> {
    let b = fauna::body(k)?;
    let n = b.cut.faces.len() * 4;
    let (mut pos, mut nrm, mut uv, mut on, mut idx) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n * 4), Vec::with_capacity(n * 3 / 2));
    let (w, h) = (b.cut.w as f32, b.cut.h as f32);
    for f in &b.cut.faces {
        let i = pos.len() as i32;
        // (front faces are clockwise here)
        idx.extend([i, i + 2, i + 1, i, i + 3, i + 2]);
        for v in &f.v {
            pos.push(conv::v3(v.p));
            nrm.push(conv::v3(f.n));
            uv.push(Vector2::new(v.uv.x / w, v.uv.y / h));
            on.extend([v.b[0], v.b[1], (v.t * 255.0) as u8, 0]);
        }
    }
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(pos).to_variant());
    a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(nrm).to_variant());
    a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(uv).to_variant());
    a.set(ArrayType::CUSTOM0.ord() as usize, &PackedByteArray::from(on).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(idx).to_variant());
    let mut m = ArrayMesh::new_gd();
    let flags = (ArrayCustomFormat::RGBA8_UNORM.ord() as u64) << ArrayFormat::CUSTOM0_SHIFT.ord();
    m.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a.upcast_any_array()).flags(ArrayFormat::from_ord(flags)).done();
    Some(m)
}

/// One sort of material for all of them; each kind has its own copy, for its own hides.
fn material() -> Gd<ShaderMaterial> {
    let v = crate::kept::materials("beasts", || vec![crate::world::shader("res://shaders/beasts.gdshader")]);
    v[0].duplicate_resource()
}

/// The hide again at half the size, and at half of that, and so on, one behind the other as the engine
/// wants them. What a texel is (an eye, a wet nose) stands in its alpha and is not to be averaged away.
fn smaller(s: &mut Skin) {
    let (mut w, mut h, mut from) = (s.w as usize, s.h as usize, 0usize);
    while w > 1 || h > 1 {
        let (a, b) = ((w / 2).max(1), (h / 2).max(1));
        let to = s.px.len();
        s.px.reserve(a * b * 4);
        for y in 0..b {
            for x in 0..a {
                let mut sum = [0u32; 3];
                let (mut n, mut code, mut hair) = (0u32, 0u8, 0u32);
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let i = from + ((y * 2 + dy).min(h - 1) * w + (x * 2 + dx).min(w - 1)) * 4;
                    let p = &s.px[i..i + 4];
                    if p[3] > 200 {
                        for c in 0..3 {
                            sum[c] += p[c] as u32;
                        }
                        n += 1;
                        hair += (p[3] == 255) as u32;
                        if p[3] != 255 {
                            code = p[3];
                        }
                    } else if n == 0 && code == 0 {
                        for c in 0..3 {
                            sum[c] = sum[c].max(p[c] as u32);
                        }
                    }
                }
                let k = n.max(1);
                s.px.extend([(sum[0] / k) as u8, (sum[1] / k) as u8, (sum[2] / k) as u8, if n < 2 { 0 } else if hair >= n - hair { 255 } else { code }]);
            }
        }
        (from, w, h) = (to, a, b);
    }
}

fn blank(w: i32, h: i32) -> Gd<Image> {
    Image::create_empty(w, h, true, Format::RGBA8).expect("a blank hide")
}

impl Flock {
    fn new(k: u8, sheet: &Option<Gd<ImageTexture>>, parent: &mut Gd<Node3D>) -> Option<Flock> {
        let m = mesh(k)?;
        let mut mat = material();
        if let Some(t) = sheet {
            mat.set_shader_parameter("poses", &t.to_variant());
        }
        let mut many = MultiMesh::new_gd();
        many.set_transform_format(TransformFormat::TRANSFORM_3D);
        many.set_use_custom_data(true);
        many.set_mesh(&m);
        many.set_instance_count(4);
        many.set_visible_instance_count(0);
        let mut node = MultiMeshInstance3D::new_alloc();
        node.set_multimesh(&many);
        node.set_material_override(&mat);
        parent.add_child(&node);
        Some(Flock { node, many, mat, pictures: vec![], stack: None, used: vec![], room: 4 })
    }

    /// Hang a hide up, and say on which nail.
    fn keep(&mut self, k: u8, s: &Skin) -> Option<u32> {
        let p = Image::create_from_data(s.w, s.h, true, Format::RGBA8, &PackedByteArray::from(s.px.as_slice()))?;
        let i = match self.used.iter().position(|u| !u) {
            Some(i) => i,
            None => {
                // more room, by half as much again: the stack has to be made anew
                let n = (self.used.len() * 3 / 2).max((kind(k).herd.1 as usize + 2).clamp(4, 14));
                let b = fauna::body(k)?;
                while self.pictures.len() < n {
                    self.pictures.push(blank(b.cut.w, b.cut.h));
                    self.used.push(false);
                }
                self.stack = None;
                self.used.iter().position(|u| !u)?
            }
        };
        self.used[i] = true;
        self.pictures[i] = p.clone();
        match &mut self.stack {
            Some(t) => t.update_layer(&p, i as i32),
            None => {
                let mut t = Texture2DArray::new_gd();
                t.create_from_images(&self.pictures.iter().cloned().collect::<Array<Gd<Image>>>());
                self.mat.set_shader_parameter("hides", &t.to_variant());
                self.stack = Some(t);
            }
        }
        Some(i as u32)
    }
}

impl Flocks {
    pub fn hear(&mut self, v: Vec<Shape>, clock: f64) {
        let here: rustc_hash::FxHashSet<Id> = v.iter().map(|s| s.id).collect();
        let kinds = &mut self.kinds;
        self.pups.retain(|id, p| {
            let stay = here.contains(id);
            if !stay {
                if let (Some(f), Some(l)) = (kinds.get_mut(&p.kind), p.layer) {
                    f.used[l as usize] = false;
                }
            }
            stay
        });
        for s in v {
            // (the same number, and another animal: a line-up for a picture)
            if self.pups.get(&s.id).is_some_and(|p| p.kind != s.kind) {
                if let Some(p) = self.pups.remove(&s.id) {
                    if let (Some(f), Some(l)) = (self.kinds.get_mut(&p.kind), p.layer) {
                        f.used[l as usize] = false;
                    }
                }
            }
            match self.pups.get_mut(&s.id) {
                Some(p) => {
                    let far = (s.pos - p.now.pos).length() > 4.0;
                    p.was = std::mem::replace(&mut p.now, s);
                    if far {
                        p.was = p.now.clone();
                    }
                    p.at = clock;
                }
                None => {
                    let beat = s.id % 7;
                    self.pups.insert(s.id, Pup { kind: s.kind, look: s.look, pos: s.pos, was: s.clone(), at: clock, walk: Walker::default(), layer: None, wears: Look::default(), asked: Look { seed: s.hide.seed ^ 1, ..s.hide }, lit: Lit::default(), wet: 0.0, beat, owed: 0.0, fresh: true, now: s, peek: 0.0, walled: 0 });
                }
            }
        }
    }

    /// How many are drawn, and how many are still being painted.
    pub fn count(&self) -> (usize, usize) {
        let dry = self.pups.values().filter(|p| p.layer.is_some()).count();
        (dry, self.pups.len() - dry)
    }
    /// One of them as it was last heard of, and where it is drawn. Nobody whose hide is not dry yet.
    pub fn find(&self, id: Id) -> Option<(&Shape, Vec3)> {
        self.pups.get(&id).filter(|p| p.layer.is_some()).map(|p| (&p.now, p.pos))
    }

    pub fn show(&mut self, dt: f32, clock: f64, cam: Vec3, look: Vec3, parent: &mut Gd<Node3D>, store: &Arc<Store>, air: &Air) {
        let began = std::time::Instant::now();
        self.clock = clock;
        // ---- hides that are dry: a few a frame
        for _ in 0..3 {
            let Ok((id, k, look, skin)) = self.dry.try_recv() else { break };
            let Some(p) = self.pups.get_mut(&id).filter(|p| p.kind == k) else { continue };
            if !self.kinds.contains_key(&k) {
                let Some(f) = Flock::new(k, &self.sheet, parent) else { continue };
                self.kinds.insert(k, f);
            }
            let f = self.kinds.get_mut(&k).expect("just made");
            if let Some(l) = p.layer.take() {
                f.used[l as usize] = false;
            }
            p.layer = f.keep(k, &skin);
            p.wears = look;
        }
        let mut r = Reader::new(store);
        let time = (clock % 7200.0) as f32;
        self.numbers.clear();
        // whoever is to be drawn, by kind: where it is and where its numbers begin
        let mut list: FxHashMap<u8, Vec<(Vec3, usize, u32)>> = FxHashMap::default();
        for p in self.pups.values_mut() {
            let k = if dt > 0.0 { (((clock - p.at) / 0.05) as f32).clamp(0.0, 1.25) } else { 1.0 };
            let pos = p.was.pos.lerp(p.now.pos, k);
            let yaw = p.was.yaw + wrap(p.now.yaw - p.was.yaw) * k.min(1.0);
            let far = (pos - cam).length();
            if p.asked != p.now.hide && far < FAR {
                p.asked = p.now.hide;
                let _ = self.jobs.send((p.now.id, p.kind, p.asked, p.now.coat.clone()));
            }
            p.beat += 1;
            let Some(layer) = p.layer.filter(|_| far < FAR) else { continue };
            let Some(b) = fauna::body(p.kind) else { continue };
            // whoever cannot be seen is left out: behind one's back, too small for so far off, or with a wall before it (a picture that is
            // being taken knows no walls, and neither does a swarm)
            let tall = kind(p.kind).size[1] * p.now.size;
            let near = far < 9.0 + b.reach;
            let out = dt > 0.0 && !near && ((pos - cam).dot(look) < -b.reach || far > 34.0 + tall.max(b.reach) * 170.0 * self.zoom.max(1.0));
            // (it goes about its business all the same, in long steps, or it would only now fall over that has long been dead)
            let seldom = p.beat % 12 != 0;
            if out && seldom {
                p.owed += dt;
                continue;
            }
            p.peek -= dt * if out { 12.0 } else { 1.0 };
            if p.peek <= 0.0 && dt > 0.0 {
                p.peek = 0.12 + (p.now.id % 5) as f32 * 0.01;
                let side = Vec3::new(cam.z - pos.z, 0.0, pos.x - cam.x).normalize_or_zero() * (b.reach * 0.7).max(0.4);
                let mid = pos + Vec3::Y * (tall * 0.6).max(0.15);
                let open = self.bare || far < 3.0 || p.now.air || matches!(b.form, fauna::Form::Swarm(_)) || [mid, mid + side, mid - side, pos + Vec3::Y * (tall + 0.1)].iter().any(|q| space::shows(&mut r, cam, *q));
                p.walled = if open { 0 } else { (p.walled + 1).min(9) };
            }
            p.owed += dt;
            if p.walled > 1 && dt > 0.0 && far > 20.0 && seldom {
                continue;
            }
            p.look = p.now.look;
            if p.fresh || dt > 0.0 && (far < NEAR || p.beat % 3 == 0 || !seldom) {
                p.walk.step(b, &p.now, pos, yaw, p.look, p.owed.max(1e-3), time, &mut |q| space::footing(&mut r, q.x, q.y + 0.2, q.z).0);
                p.owed = 0.0;
                if far < 24.0 && !p.now.air {
                    self.steps.extend(p.walk.steps.iter().filter(|s| s.1 > 0.55).map(|s| (s.0, (s.1 * 0.22).min(0.6), false)));
                    self.prints.extend(p.walk.steps.iter().filter(|s| s.1 > 0.3).map(|s| (s.0, yaw, (s.1 * 0.16).clamp(0.05, 0.22))));
                }
                p.walk.steps.clear();
            }
            if p.fresh || p.beat % 8 == 1 {
                p.lit.feel(&mut r, pos + Vec3::Y * (kind(p.kind).size[1] * p.now.size * 0.7).clamp(0.3, 2.2), dt.max(1e-3) * 8.0, air);
            }
            p.fresh = false;
            p.pos = pos;
            let swims = p.now.water > 0.3;
            p.wet = if swims { 1.0 } else { (p.wet - dt * 0.03).max(0.0) };
            if dt > 0.0 && (out || p.walled > 1) {
                continue;
            }
            let start = self.numbers.len() / 4;
            self.numbers.extend(p.lit.cell);
            let hunts = matches!(nature::nature(p.kind).hours, nature::Hours::Night | nature::Hours::Dusk | nature::Hours::Any) as u8 as f32;
            let flash = if p.kind == FIREFLY { ((time * 1.7 + p.now.id as f32).sin() * 1.6).max(0.0) * 2.6 } else { 2.0 };
            self.numbers.extend([((1.0 - p.now.hp) * 0.42).clamp(0.0, 0.42) * (p.now.hide.eaten == 0) as u8 as f32, p.wet.max(p.lit.wet), if p.now.urge == Urge::Dead { 0.0 } else { hunts }, flash]);
            self.numbers.extend([p.lit.from.x, p.lit.from.y, p.lit.from.z, p.lit.sun]);
            self.numbers.extend([p.lit.wet.max(p.wet), p.lit.snow * (p.wet < 0.5) as u8 as f32, p.lit.dust, 0.0]);
            for m in &p.walk.m {
                let (x, y, z, t) = (m.matrix3.x_axis, m.matrix3.y_axis, m.matrix3.z_axis, m.translation);
                self.numbers.extend([x.x, y.x, z.x, t.x, x.y, y.y, z.y, t.y, x.z, y.z, z.z, t.z]);
            }
            list.entry(p.kind).or_default().push((pos, start, layer));
        }
        // ---- the sheet
        let rows = (self.numbers.len() / 4).div_ceil(WIDE).max(1).next_multiple_of(8);
        self.numbers.resize(rows.max(self.rows) * WIDE * 4, 0.0);
        let rows = rows.max(self.rows);
        let bytes: &[u8] = unsafe { std::slice::from_raw_parts(self.numbers.as_ptr() as *const u8, self.numbers.len() * 4) };
        let Some(pic) = Image::create_from_data(WIDE as i32, rows as i32, false, Format::RGBAF, &PackedByteArray::from(bytes)) else { return };
        match &mut self.sheet {
            Some(t) if rows == self.rows => t.update(&pic),
            _ => {
                self.sheet = ImageTexture::create_from_image(&pic);
                self.rows = rows;
                if let Some(t) = &self.sheet {
                    for f in self.kinds.values_mut() {
                        f.mat.set_shader_parameter("poses", &t.to_variant());
                    }
                }
            }
        }
        // ---- and everybody in their places
        for (k, f) in &mut self.kinds {
            let v = list.remove(k).unwrap_or_default();
            if v.is_empty() {
                f.node.set_visible(false);
                continue;
            }
            f.node.set_visible(true);
            if v.len() as i32 > f.room {
                f.room = v.len().next_multiple_of(8) as i32;
                f.many.set_instance_count(f.room);
            }
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for (i, (pos, start, layer)) in v.iter().enumerate() {
                f.many.set_instance_transform(i as i32, Transform3D::new(Basis::IDENTITY, conv::v3(*pos)));
                f.many.set_instance_custom_data(i as i32, Color::from_rgba(*start as f32, *layer as f32, 0.0, 0.0));
                (lo, hi) = (lo.min(*pos), hi.max(*pos));
            }
            f.many.set_visible_instance_count(v.len() as i32);
            f.node.set_cast_shadows_setting(if v.iter().any(|q| (q.0 - cam).length() < 30.0 + fauna::body(*k).map_or(0.0, |b| b.reach) * 10.0) { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
            let far = fauna::body(*k).map_or(2.0, |b| b.reach * 1.6 + 2.0).max(if matches!(fauna::body(*k).map(|b| &b.form), Some(fauna::Form::Swarm(_))) { 14.0 } else { 0.0 });
            let (lo, hi) = (lo - Vec3::splat(far), hi + Vec3::splat(far));
            f.node.set_custom_aabb(Aabb::new(conv::v3(lo), conv::v3(hi - lo)));
        }
        let ms = began.elapsed().as_secs_f32() * 1e3;
        self.ms = (self.ms.0 + (ms - self.ms.0) * 0.05, self.ms.1.max(ms));
    }
}

/// Animals lined up for the camera: see `BloomWorld::parade`.
pub fn parade(herd: &mut crate::herd::Herd, at: Vec3, opts: &VarDictionary, mut ground: impl FnMut(f32, f32) -> f32) -> VarArray {
    use bloom_core::genome::{Genome, Population, BEAST};
    let num = |k: &str, d: f32| opts.get(k).and_then(|v| v.try_to::<f64>().ok()).map_or(d, |v| v as f32);
    let word = |k: &str| opts.get(k).and_then(|v| v.try_to::<GString>().ok()).map(|s| s.to_string()).unwrap_or_default();
    let names = word("names").replace('_', " ");
    let list: Vec<u8> = if names.is_empty() {
        (0..KINDS.len() as u8).filter(|k| !KINDS[*k as usize].machine).skip(num("first", 0.0) as usize).take(num("count", 200.0) as usize).collect()
    } else {
        names.split(',').filter_map(|w| KINDS.iter().position(|k| k.name == w)).map(|k| k as u8).collect()
    };
    let doing = match word("doing").as_str() {
        "graze" => Doing::Graze,
        "browse" => Doing::Browse,
        "drink" => Doing::Drink,
        "eat" => Doing::Eat,
        "alert" => Doing::Alert,
        "stalk" => Doing::Stalk,
        "lie" => Doing::Lie,
        "sleep" => Doing::Sleep,
        "scratch" => Doing::Scratch,
        "howl" => Doing::Howl,
        "rut" => Doing::Rut,
        "dig" => Doing::Dig,
        "perch" => Doing::Perch,
        "soar" => Doing::Soar,
        "swim" => Doing::Swim,
        "dead" => Doing::Dead,
        _ => Doing::Stand,
    };
    let (across, times) = (num("across", 6.0).max(1.0) as usize, num("times", 1.0) as usize);
    let age = num("age", 1.0);
    let (mut out, mut v) = (VarArray::new(), vec![]);
    // each gets the room it needs
    let (mut x, mut z, mut deep) = (0.0f32, 0.0f32, 0.0f32);
    for i in 0..list.len() * times {
        let k = list[i % list.len()];
        let (q, n) = (kind(k), nature(k));
        let room = (q.size[2].max(q.size[0]) * 1.25 + num("gap", 0.9)).max(1.2);
        if i % across == 0 && i > 0 {
            (x, z, deep) = (0.0, z + deep, 0.0);
        }
        x += room * 0.5;
        let p = at + Vec3::new(x, 0.0, -z);
        x += room * 0.5;
        deep = deep.max(room + num("row", 0.4));
        let mut r = bloom_core::rng::Rng::new(num("vary", 1.0) as u64 * 7919 + i as u64 * 131 + k as u64);
        let male = match word("sex").as_str() {
            "f" => false,
            "m" => true,
            _ => i % 2 == 0 || times == 1,
        };
        let genes = Genome::founder(&BEAST, &Population::default(), male, &mut r);
        let coat = Arc::new(Coat::of(&genes));
        let air = num("air", 0.0) > 0.0 && q.fly > 0.0 || n.way == nature::Way::Cloud;
        let y = ground(p.x, p.z) + if air { num("air", 1.0).max(1.0) } else if n.way == nature::Way::Fin { 0.6 } else { 0.0 };
        let (pos, yaw) = (Vec3::new(p.x, y, p.z), num("turn", 0.6));
        let speed = match word("gait").as_str() {
            "walk" => q.walk,
            "run" => q.run,
            "trot" => (q.walk * q.run).sqrt(),
            _ => 0.0,
        };
        let hide = Look { male, age: (age >= 0.8) as u8, winter: num("season", 0.8) > 2.6, seed: r.next_u64() as u32, eaten: num("eaten", 0.0) as u8 };
        let f = bloom_core::life::live::dir_of(yaw);
        v.push(Shape {
            id: BEAST0 + 1 + i as u32,
            kind: k,
            pos,
            yaw,
            vel: f * speed,
            look: pos + f * 4.0 + Vec3::Y * q.size[1] * 0.8,
            size: n.size(&genes, coat.size, age),
            coat,
            hide,
            urge: Urge::Graze,
            doing,
            strike: 0.0,
            stun: 0.0,
            hp: num("hp", 1.0),
            grab: 0,
            age,
            alarm: num("alarm", 0.0),
            limp: 0,
            water: (n.way == nature::Way::Fin) as u8 as f32,
            air,
            perch: false,
            voice: num("voice", 0.0),
            horn: n.horn(&genes, age),
            full: num("full", 0.6),
        });
        out.push(&vdict! { "name" => q.name, "at" => conv::v3(pos), "tall" => q.size[1], "long" => q.size[2] }.to_variant());
    }
    herd.hear(v);
    out
}
