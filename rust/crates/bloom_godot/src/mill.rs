//! Machines on the screen (`bloom_mill`): one mesh and one painting for each make, and one sheet of numbers for all of them, on which stands
//! where every part of every machine is just now, how hot it is and how its lamps burn. The sheet has pages, and once a frame those go to the card on
//! which something has changed (whatever stands still, or is not to be seen, costs nothing); nothing else about a machine is ever sent again.
//!
//! A machine is lit by a lattice: what light there is every two metres round it, in the same stretch of the sheet, so that a press six metres
//! high stands in the same dusk as the wall behind it (`mill.gdshader`). What goes all through a great hall has none of its own: there is one for the hall ([`Floor::hall`]), and they all read that.
//!
//! Every model has itself in it twice more, without whatever is finer than six centimetres, and than thirteen (`bloom_mill/src/coarse.rs`). Which of them is drawn the engine decides, by how large such a
//! grain is in the picture: nothing here knows of it, it costs no node and no call, and a shadow is drawn in the same way.

use crate::conv;
use bloom_mill::coarse::coarse;
use bloom_mill::rig::{Frame, Pose, Rig};
use bloom_mill::station::{self, Spec};
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, IVec3, Vec3};
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Image, ImageTexture, MeshInstance3D, ShaderMaterial, Texture2DArray};
use godot::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use std::rc::Rc;
use std::sync::Arc;

/// Texels to a row of the sheet, four numbers to each; and rows to a page. (`mill.gdshaderinc` has the same.)
const WIDE: usize = 256;
const HIGH: usize = 16;
const PAGE: usize = WIDE * HIGH;
/// It grows by so many pages at a time: then all of it has to be laid out anew.
const GROWS: usize = 24;
/// So far apart are the nodes of the light round a machine, in metres.
const STEP: f32 = 2.0;
/// What stands before the lattice in a machine's stretch: nothing, its corner, how many nodes, nothing.
const HEAD: usize = 4;
/// So many corners of new models are handed to the card in one picture. (There are some with a million of them; whoever walks in while that is done all at once stands still for as long as it takes.)
const SWALLOWS: usize = 26_000;
/// No piece of a model has more triangles than this.
const PIECE: usize = 12_000;
/// A model that is as long as a house is cut up into pieces of that size, metres, and so many triangles: what is behind one's back is not drawn, and it goes to the card piece by piece.
const CELL: Vec3 = Vec3::new(11.0, 7.0, 11.0);
const LARGE: usize = 24_000;
/// What is left out of the coarser forms of a model, metres; and from how far off they are taken: the smaller, the nearer (at .62 the first counts for a little more than a dot of a picture with 1080 lines).
const GRAINS: [f32; 2] = [0.06, 0.13];
const BIAS: f32 = 0.62;
/// So many of them put machines together at a time.
const MILLWRIGHTS: usize = 3;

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
    /// the sides of its coarser forms, each with its grain, the finest first. (Their corners stand after all the others)
    less: Vec<(f32, Vec<i32>)>,
}
impl Faces {
    /// It, and its coarser forms with it.
    fn and_coarser(mut self) -> Faces {
        // (what is hardly anything is drawn as it is)
        if self.idx.len() < 3 * 200 { return self; }
        let at: Vec<Vec3> = self.pos.iter().map(|p| conv::g3(*p)).collect();
        let part: Vec<u16> = self.on.chunks_exact(4).map(|o| o[0] as u16 | (o[1] as u16) << 8).collect();
        let idx: Vec<u32> = self.idx.iter().map(|i| *i as u32).collect();
        let mut last = idx.len();
        for g in GRAINS {
            let c = coarse(&at, &part, &idx, g);
            if c.idx.is_empty() || c.idx.len() * 10 > last * 9 { continue; }
            last = c.idx.len();
            let n = self.pos.len() as i32;
            for (p, w) in c.at.iter().zip(&c.was) {
                let w = *w as usize;
                self.pos.push(conv::v3(*p));
                self.nrm.push(self.nrm[w]);
                self.uv.push(self.uv[w]);
                self.on.extend_from_within(w * 4..w * 4 + 4);
            }
            self.less.push((g, c.idx.iter().map(|i| *i as i32 + n).collect()));
        }
        self
    }
}
/// All that can be done without the engine.
pub struct Cooked {
    rig: Arc<Rig>,
    /// what it is made of: has it holes; its corners; and how much room it takes up, if that is less than the whole
    parts: Vec<(bool, Faces, Option<(Vec3, Vec3)>)>,
    paint: Vec<u8>,
    lo: Vec3,
    hi: Vec3,
}

/// What a make looks like: shared by all that stand anywhere.
pub struct Model {
    pub rig: Arc<Rig>,
    kind: Kind,
    /// what is always there, and whatever has a place of its own
    mesh: Gd<ArrayMesh>,
    cuts: Vec<(Gd<ArrayMesh>, Vec3, Vec3)>,
    mats: Vec<Gd<ShaderMaterial>>,
    pub lo: Vec3,
    pub hi: Vec3,
}

fn faces(r: &Rig, idx: &[u32]) -> Faces {
    // only the corners that are wanted, in the order they come
    let mut at: FxHashMap<u32, i32> = FxHashMap::default();
    let mut f = Faces { pos: vec![], nrm: vec![], uv: vec![], on: vec![], idx: Vec::with_capacity(idx.len()), less: vec![] };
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
    f.and_coarser()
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
    if crate::mill_lamps::ours(k.make) { return crate::mill_lamps::model(k); }
    if k.make == crate::mill_growth::MAKE { return crate::mill_growth::model(k); }
    if crate::works_cage::ours(k.make) { return crate::works_cage::model(k); }
    if crate::nest_show::ours(k.make) { return crate::nest_show::model(k); }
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
    let parts = [(false, &rig.idx), (true, &rig.open)].iter().flat_map(|(o, idx)| idx.chunks(PIECE * 3).map(|c| (*o, faces(&rig, c), None))).collect();
    // (what there is to be seen of it is the engine's from here on. Only a frame of the Line is looked at again: far off it is put together with whoever hangs in it, `works_many.rs`)
    Some(Cooked { paint: smaller(rig.w, rig.h, &rig.px), parts, lo, hi, rig: Arc::new(if k.make == crate::works_ways::FRAME { rig } else { rig.handed_over() }) })
}
/// One that has been made and is on its way to the card: a piece of it in every picture.
struct Coming {
    kind: Kind,
    rig: Arc<Rig>,
    paint: Option<Vec<u8>>,
    parts: std::vec::IntoIter<(bool, Faces, Option<(Vec3, Vec3)>)>,
    lo: Vec3,
    hi: Vec3,
    atlas: Option<Gd<ImageTexture>>,
    mesh: Gd<ArrayMesh>,
    cuts: Vec<(Gd<ArrayMesh>, Vec3, Vec3)>,
    mats: [Option<Gd<ShaderMaterial>>; 2],
}
impl Coming {
    fn of(kind: Kind, c: Cooked) -> Coming {
        Coming { kind, rig: c.rig, paint: Some(c.paint), parts: c.parts.into_iter(), lo: c.lo, hi: c.hi, atlas: None, mesh: ArrayMesh::new_gd(), cuts: vec![], mats: [None, None] }
    }
    /// One step farther: first its painting, then its corners. Says how much that was; nothing, if there is nothing left to do.
    fn goes_on(&mut self, sheet: &Option<Gd<Texture2DArray>>) -> Option<usize> {
        if let Some(px) = self.paint.take() {
            let n = px.len() / 48;
            self.atlas = Image::create_from_data(self.rig.w, self.rig.h, true, Format::RGBA8, &PackedByteArray::from(px)).and_then(|i| ImageTexture::create_from_image(&i));
            return Some(n);
        }
        let (open, f, room) = self.parts.next()?;
        if f.idx.is_empty() { return Some(0); }
        let n = f.pos.len();
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(f.pos).to_variant());
        a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(f.nrm).to_variant());
        a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(f.uv).to_variant());
        a.set(ArrayType::CUSTOM0.ord() as usize, &PackedByteArray::from(f.on).to_variant());
        a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(f.idx).to_variant());
        let flags = (ArrayCustomFormat::RGBA8_UNORM.ord() as u64) << ArrayFormat::CUSTOM0_SHIFT.ord();
        let atlas = &self.atlas;
        let mat = self.mats[open as usize].get_or_insert_with(|| {
            let base = crate::kept::materials("mill", || vec![crate::world::shader("res://shaders/mill.gdshader"), crate::world::shader("res://shaders/mill_open.gdshader")]);
            let mut m = base[open as usize].duplicate_resource();
            if let Some(t) = atlas { m.set_shader_parameter("atlas", &t.to_variant()); }
            if let Some(t) = sheet { m.set_shader_parameter("poses", &t.to_variant()); }
            m
        });
        let mut own = room.map(|r| (ArrayMesh::new_gd(), r));
        let mesh = own.as_mut().map_or(&mut self.mesh, |o| &mut o.0);
        let mut less = VarDictionary::new();
        for (g, idx) in f.less { less.set(g, &PackedInt32Array::from(idx)); }
        mesh.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a.upcast_any_array()).lods(&less).flags(ArrayFormat::from_ord(flags)).done();
        let i = mesh.get_surface_count() - 1;
        mesh.surface_set_material(i, &*mat);
        if let Some((m, (lo, hi))) = own { self.cuts.push((m, lo, hi)); }
        Some(n)
    }
    /// All of it is there. (The sheet may have been laid out anew meanwhile.)
    fn done(self, sheet: &Option<Gd<Texture2DArray>>) -> Model {
        let mut mats: Vec<Gd<ShaderMaterial>> = self.mats.into_iter().flatten().collect();
        if let Some(t) = sheet { for m in &mut mats { m.set_shader_parameter("poses", &t.to_variant()); } }
        Model { rig: self.rig, kind: self.kind, mesh: self.mesh, cuts: self.cuts, mats, lo: self.lo, hi: self.hi }
    }
}

/// One that stands somewhere.
struct Stand {
    model: Rc<Model>,
    node: Gd<MeshInstance3D>,
    /// and its pieces, if it has any: they hang on that
    more: Vec<Gd<MeshInstance3D>>,
    at: Affine3A,
    first: usize,
    texels: usize,
    grid: IVec3,
    lo: Vec3,
    /// does it throw a shadow just now?
    dark: bool,
}
/// What light there is all through a hall, for everything that has none of its own: where that stands on the sheet, and of how many places it is known by now.
struct Hall { first: usize, texels: usize, grid: IVec3, lo: Vec3, step: f32, at: Affine3A, next: usize, bright: bool }

/// Everything that has been set up, and the sheet they are all written on.
#[derive(Default)]
pub struct Floor {
    models: FxHashMap<Kind, Rc<Model>>,
    asked: FxHashSet<Kind>,
    shop: Option<(Sender<Kind>, Receiver<(Kind, Option<Cooked>)>)>,
    coming: std::collections::VecDeque<Coming>,
    stands: FxHashMap<u64, Stand>,
    numbers: Vec<f32>,
    free: Vec<(usize, usize)>,
    end: usize,
    sheet: Option<Gd<Texture2DArray>>,
    /// which of its pages have been written on since the card had them last; and how many went there last
    stale: Vec<bool>,
    pub sent: usize,
    /// how its lamps burn, worked out for one after another
    glow: Vec<f32>,
    halls: FxHashMap<u64, Hall>,
    /// small ones that stand as a great one stands ([`Floor::twin`]): of which one, and what is drawn of it
    twins: FxHashMap<u64, (u64, Gd<MeshInstance3D>)>,
    /// (for whoever tries it out: from how far off the coarser forms are taken, in place of [`BIAS`])
    bias: Option<f32>,
}

impl Floor {
    /// The model, if it has been made; asking for it is asking for it to be made. `now`: whoever cannot wait.
    pub fn model(&mut self, k: Kind, now: bool) -> Option<Rc<Model>> {
        if let Some(m) = self.models.get(&k) {
            return Some(m.clone());
        }
        if now {
            let mut c = Coming::of(k, cook(&k)?);
            while c.goes_on(&self.sheet).is_some() {}
            let m = Rc::new(c.done(&self.sheet));
            self.models.insert(k, m.clone());
            return Some(m);
        }
        if self.coming.iter().any(|c| c.kind == k) { return None; }
        if self.asked.insert(k) {
            let (jobs, _) = self.shop.get_or_insert_with(|| {
                let (jobs, rx) = unbounded::<Kind>();
                let (tx, done) = unbounded();
                for _ in 0..MILLWRIGHTS {
                    let (rx, tx) = (rx.clone(), tx.clone());
                    bloom_core::crew::run("millwright", move || {
                        while let Ok(k) = rx.recv() {
                            if tx.send((k, cook(&k))).is_err() {
                                return;
                            }
                        }
                    });
                }
                (jobs, done)
            });
            let _ = jobs.send(k);
        }
        None
    }
    /// Once a frame: what has been finished meanwhile goes to the card, as much of it as one picture can take in.
    pub fn frame(&mut self) {
        if let Some((k, Some(c))) = self.shop.as_ref().and_then(|s| s.1.try_recv().ok()) { self.coming.push_back(Coming::of(k, c)); }
        let mut n = 0;
        while n < SWALLOWS {
            let Some(c) = self.coming.front_mut() else { break };
            match crate::laps::lap("works: a machine comes from the millwright", || c.goes_on(&self.sheet)) {
                Some(k) => n += k,
                None => if let Some(c) = self.coming.pop_front() { let m = c.done(&self.sheet); self.models.insert(m.kind, Rc::new(m)); },
            }
        }
    }

    /// For whoever wants to see what the coarser forms do: from how far off they are taken (as [`BIAS`]; a hundred: never).
    pub fn coarse(&mut self, bias: f32) {
        if self.bias.replace(bias) == Some(bias) { return; }
        for s in self.stands.values_mut() { for n in std::iter::once(&mut s.node).chain(&mut s.more) { n.set_lod_bias(bias); } }
    }
    /// There is going to be a great deal on it: so many pages at once, and not a few more every time.
    pub fn reserves(&mut self, pages: usize) {
        if pages <= self.stale.len() { return; }
        self.stale.resize(pages, true);
        self.numbers.resize(pages * PAGE * 4, 0.0);
        self.sheet = None;
    }
    /// One lattice of light for all of a hall, `step` metres from place to place, for whatever goes all through it: in the room that `at` takes into the world, from here to there.
    pub fn hall(&mut self, key: u64, at: Affine3A, lo: Vec3, hi: Vec3, step: f32) {
        if self.halls.contains_key(&key) { return; }
        let grid = ((hi - lo) / step).ceil().as_ivec3() + IVec3::ONE;
        let texels = HEAD + (grid.x * grid.y * grid.z) as usize;
        let first = self.take(texels);
        let n = &mut self.numbers[first * 4..(first + texels) * 4];
        n.fill(0.0);
        n[4..12].copy_from_slice(&[lo.x, lo.y, lo.z, 1.0 / step, grid.x as f32, grid.y as f32, grid.z as f32, 0.0]);
        self.wrote(first, texels);
        self.halls.insert(key, Hall { first, texels, grid, lo, step, at, next: 0, bright: false });
    }
    /// How light it is at some of its places, the next in turn: all of them within a second or so as long as it is new, and then a few in every picture. Says whether all of them have been looked at, once.
    pub fn hall_lit(&mut self, key: u64, f: &mut dyn FnMut(Vec3) -> [f32; 4]) -> bool {
        let Some(h) = self.halls.get_mut(&key) else { return true };
        let (g, all) = (h.grid, (h.grid.x * h.grid.y * h.grid.z) as usize);
        let (from, n) = (h.next, if h.bright { 120 } else { 400 });
        let to = (from + n).min(all);
        for i in from..to {
            let q = h.lo + IVec3::new(i as i32 % g.x, i as i32 / g.x % g.y, i as i32 / (g.x * g.y)).as_vec3() * h.step;
            let l = f(Vec3::from(h.at.transform_point3(q)));
            self.numbers[(h.first + HEAD + i) * 4..][..4].copy_from_slice(&l);
        }
        h.next = if to == all { 0 } else { to };
        h.bright |= to == all;
        let (first, bright) = (h.first + HEAD, h.bright);
        self.wrote(first + from, to - from);
        bright
    }
    pub fn hall_bright(&self, key: u64) -> bool {
        self.halls.get(&key).is_none_or(|h| h.bright)
    }
    fn take(&mut self, n: usize) -> usize {
        if let Some(i) = self.free.iter().position(|f| f.1 >= n) {
            let (at, long) = self.free[i];
            if long == n { self.free.swap_remove(i); } else { self.free[i] = (at + n, long - n); }
            return at;
        }
        let at = self.end;
        self.end += n;
        let pages = self.end.div_ceil(PAGE).max(1).next_multiple_of(GROWS);
        if pages > self.stale.len() {
            self.stale.resize(pages, true);
            self.numbers.resize(pages * PAGE * 4, 0.0);
            self.sheet = None;
        }
        at
    }
    /// Texels from here on, so many of them, have been written on.
    fn wrote(&mut self, from: usize, n: usize) {
        if n == 0 { return; }
        let to = ((from + n - 1) / PAGE).min(self.stale.len().saturating_sub(1));
        for p in &mut self.stale[from / PAGE..=to] { *p = true; }
    }

    /// Set one up, or leave it standing as it is. Says whether it stands.
    pub fn put(&mut self, key: u64, kind: Kind, at: Affine3A, on: &mut Gd<Node3D>, now: bool) -> bool {
        self.put_in(key, kind, at, None, on, now)
    }
    /// The same, for one whose parts go about in more room than it takes up itself, as a train of cups does: from here to there, in its own room.
    pub fn put_in(&mut self, key: u64, kind: Kind, at: Affine3A, room: Option<(Vec3, Vec3)>, on: &mut Gd<Node3D>, now: bool) -> bool {
        self.put_under(key, kind, at, room, None, on, now)
    }
    /// The same, for one that goes all through a hall and stands in that one's light ([`Floor::hall`], whose room is its own).
    #[allow(clippy::too_many_arguments)]
    pub fn put_under(&mut self, key: u64, kind: Kind, at: Affine3A, room: Option<(Vec3, Vec3)>, hall: Option<u64>, on: &mut Gd<Node3D>, now: bool) -> bool {
        if let Some(s) = self.stands.get_mut(&key) {
            if s.at != at {
                s.at = at;
                s.node.set_transform(conv::xf(&at, 1.0));
            }
            return true;
        }
        let Some(model) = self.model(kind, now) else { return false };
        let (lo, hi) = room.unwrap_or((model.lo, model.hi));
        let hall = hall.and_then(|k| self.halls.get(&k)).map(|h| h.first);
        let grid = if hall.is_some() { IVec3::ZERO } else { ((hi - lo) / STEP).ceil().as_ivec3() + IVec3::ONE };
        let texels = HEAD + (grid.x * grid.y * grid.z) as usize + model.rig.bones.len() * 4;
        let first = self.take(texels);
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&model.mesh);
        node.set_instance_shader_parameter("first", &(first as f32).to_variant());
        node.set_custom_aabb(Aabb::new(conv::v3(lo), conv::v3(hi - lo)));
        node.set_transform(conv::xf(&at, 1.0));
        node.set_cast_shadows_setting(godot::classes::geometry_instance_3d::ShadowCastingSetting::OFF);
        node.set_lod_bias(self.bias.unwrap_or(BIAS));
        let more: Vec<Gd<MeshInstance3D>> = model.cuts.iter().map(|(m, lo, hi)| {
            let mut c = MeshInstance3D::new_alloc();
            c.set_mesh(m);
            c.set_instance_shader_parameter("first", &(first as f32).to_variant());
            c.set_custom_aabb(Aabb::new(conv::v3(*lo), conv::v3(*hi - *lo)));
            c.set_cast_shadows_setting(godot::classes::geometry_instance_3d::ShadowCastingSetting::OFF);
            c.set_lod_bias(self.bias.unwrap_or(BIAS));
            node.add_child(&c);
            c
        }).collect();
        on.add_child(&node);
        let n = &mut self.numbers[first * 4..];
        // (the first of them says where the light of the hall begins, if it is that; and a hall may be laid out anew while this stands)
        n[0] = hall.map_or(0.0, |h| h as f32 + 1.0);
        n[4..12].copy_from_slice(&[lo.x, lo.y, lo.z, 1.0 / STEP, grid.x as f32, grid.y as f32, grid.z as f32, 0.0]);
        // (whoever stood there before has left numbers behind)
        n[HEAD * 4..texels * 4].fill(0.0);
        self.wrote(first, texels);
        self.stands.insert(key, Stand { model, node, more, at, first, texels, grid, lo, dark: false });
        let (p, f) = { let r = &self.stands[&key].model.rig; let p = r.still(); let f = r.solve(&p, &[]); (p, f) };
        self.pose(key, &p, &f);
        true
    }
    /// One of them once more, small, as in a glass case. It has no numbers of its own and is not worked out: it reads those of the great one, and so does at every moment what that one does, with the same person in it and in
    /// the light that one stands in. Says whether it is there: the great one has to stand, and when that goes this goes with it.
    pub fn twin(&mut self, key: u64, of: u64, at: &Affine3A, scale: f32, on: &mut Gd<Node3D>) -> bool {
        let Some(s) = self.stands.get(&of) else { return false };
        let first = s.first as f32;
        let q = self.twins.entry(key).or_insert_with(|| {
            let part = |mesh: &Gd<ArrayMesh>, lo: Vec3, hi: Vec3| {
                let mut n = MeshInstance3D::new_alloc();
                n.set_mesh(mesh);
                n.set_instance_shader_parameter("first", &first.to_variant());
                n.set_custom_aabb(Aabb::new(conv::v3(lo), conv::v3(hi - lo)));
                n.set_cast_shadows_setting(godot::classes::geometry_instance_3d::ShadowCastingSetting::OFF);
                n
            };
            let mut n = part(&s.model.mesh, s.model.lo, s.model.hi);
            for (m, lo, hi) in &s.model.cuts { n.add_child(&part(m, *lo, *hi)); }
            on.add_child(&n);
            (of, n)
        });
        q.1.set_transform(conv::xf(at, scale));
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
        let stands = &self.stands;
        self.twins.retain(|k, (of, n)| { let stays = f(*k) && stands.contains_key(of); if !stays { n.queue_free(); } stays });
        // (and the light of a hall in which nothing stands any more)
        let gone: Vec<u64> = self.halls.keys().copied().filter(|k| !f(*k)).collect();
        for k in gone { if let Some(h) = self.halls.remove(&k) { self.free.push((h.first, h.texels)); } }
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
        let (first, n) = (s.first + HEAD, (s.grid.x * s.grid.y * s.grid.z) as usize);
        self.wrote(first, n);
    }
    /// How it stands just now.
    pub fn pose(&mut self, key: u64, p: &Pose, f: &Frame) {
        let Some(s) = self.stands.get(&key) else { return };
        s.model.rig.glow_into(p, &mut self.glow);
        // (whoever cannot do with things that flicker sees a lamp go down slowly, and come up slowly)
        let ease = if bloom_core::anim::reel::CALM.load(std::sync::atomic::Ordering::Relaxed) { 0.05 } else { 1.0 };
        let i = (s.first + HEAD + (s.grid.x * s.grid.y * s.grid.z) as usize) * 4;
        let Some(out) = self.numbers.get_mut(i..i + f.bones.len() * 16) else { return };
        for (k, (b, q)) in f.bones.iter().zip(out.chunks_exact_mut(16)).enumerate() {
            let (x, y, z, t) = (b.matrix3.x_axis, b.matrix3.y_axis, b.matrix3.z_axis, b.translation);
            let glow = if ease < 1.0 && q[13] > 0.0 { q[13] + (self.glow[k] - q[13]) * ease } else { self.glow[k] };
            // (the last of them is left as it is: how far it has run, or whose colour it has)
            q[..15].copy_from_slice(&[x.x, y.x, z.x, t.x, x.y, y.y, z.y, t.y, x.z, y.z, z.z, t.z, p.heat[k], glow, 0.0]);
        }
        self.wrote(i / 4, f.bones.len() * 4);
    }
    /// Which of them throw a shadow: those that stand before the one lamp that casts any. (Under a roof everything else does without.)
    pub fn shadows(&mut self, f: &dyn Fn(Vec3) -> bool) {
        use godot::classes::geometry_instance_3d::ShadowCastingSetting as S;
        for s in self.stands.values_mut() {
            let want = f(s.at.translation.into());
            if want != s.dark {
                s.dark = want;
                for n in std::iter::once(&mut s.node).chain(&mut s.more) { n.set_cast_shadows_setting(if want { S::ON } else { S::OFF }); }
            }
        }
    }
    /// The same for a great house, by the number of each as well: whatever is as large as the house itself has its corner nowhere near.
    pub fn shades(&mut self, f: &dyn Fn(u64, Vec3) -> bool) {
        use godot::classes::geometry_instance_3d::ShadowCastingSetting as S;
        for (k, s) in &mut self.stands {
            let want = f(*k, s.at.translation.into());
            if want == s.dark { continue; }
            s.dark = want;
            for n in std::iter::once(&mut s.node).chain(&mut s.more) { n.set_cast_shadows_setting(if want { S::ON } else { S::OFF }); }
        }
    }
    /// All that has been written goes to the card, at once: page by page, and only those on which something has changed.
    pub fn flush(&mut self) {
        self.sent = 0;
        if self.stale.is_empty() { return; }
        let numbers = &self.numbers;
        let page = |p: usize| {
            let part = &numbers[p * PAGE * 4..(p + 1) * PAGE * 4];
            // SAFETY: numbers are bytes, four to each, and nobody writes on them meanwhile
            let bytes: &[u8] = unsafe { std::slice::from_raw_parts(part.as_ptr() as *const u8, part.len() * 4) };
            Image::create_from_data(WIDE as i32, HIGH as i32, false, Format::RGBAF, &PackedByteArray::from(bytes))
        };
        match &mut self.sheet {
            Some(t) => for (p, s) in self.stale.iter_mut().enumerate().filter(|q| *q.1) {
                if let Some(i) = page(p) { t.update_layer(&i, p as i32); }
                *s = false;
                self.sent += 1;
            },
            None => {
                let mut all: Array<Gd<Image>> = Array::new();
                for i in (0..self.stale.len()).filter_map(page) { all.push(&i); }
                let mut t = Texture2DArray::new_gd();
                if t.create_from_images(&all) != godot::global::Error::OK { return; }
                for m in self.models.values() { for q in &m.mats { q.clone().set_shader_parameter("poses", &t.to_variant()); } }
                self.sheet = Some(t);
                self.stale.fill(false);
                self.sent = self.stale.len();
            }
        }
    }
    /// How many pages it has.
    pub fn pages(&self) -> usize {
        self.stale.len()
    }
    pub fn standing(&self) -> usize {
        self.stands.len()
    }
    /// What there is to draw: thousands of triangles of all that stand there, and of those that may be seen just now; and the five heaviest of these, by name.
    pub fn weighs(&self) -> (usize, usize, String) {
        let v: Vec<(&Kind, usize, bool)> = self.stands.values().map(|s| (&s.model.kind, s.model.rig.triangles(), s.node.is_visible())).collect();
        let mut by: FxHashMap<&Kind, (usize, usize)> = FxHashMap::default();
        for (k, n, _) in v.iter().filter(|q| q.2) { let e = by.entry(*k).or_default(); (e.0, e.1) = (e.0 + n, e.1 + 1); }
        let mut by: Vec<_> = by.into_iter().collect();
        by.sort_by_key(|q| std::cmp::Reverse(q.1.0));
        let names: Vec<String> = by.iter().take(5).map(|(k, (n, m))| format!("{} {}: {} k in {}", k.make, k.variant, n / 1000, m)).collect();
        (v.iter().map(|q| q.1).sum::<usize>() / 1000, v.iter().filter(|q| q.2).map(|q| q.1).sum::<usize>() / 1000, names.join(", "))
    }
}

// ---------------------------------------------------------------- for whoever brings models of his own (`works_ways.rs`)

impl Cooked {
    /// A rig that somebody else has put together, and how much room it takes up: all that can be done without the engine.
    pub fn of(rig: Rig, lo: Vec3, hi: Vec3) -> Cooked {
        Cooked::laid_out(rig, lo, hi, &[])
    }
    /// The same for one that goes all through a house, and most of whose parts stay where they are: `rests`, where each of the first of them is. Those are cut up by where they are.
    pub fn laid_out(rig: Rig, lo: Vec3, hi: Vec3, rests: &[Affine3A]) -> Cooked {
        let mut parts = vec![];
        for (open, idx) in [(false, &rig.idx), (true, &rig.open)] {
            if idx.is_empty() { continue; }
            if rests.is_empty() || idx.len() / 3 < LARGE { parts.extend(idx.chunks(PIECE * 3).map(|c| (open, faces(&rig, c), None))); continue; }
            // (a part belongs where its middle is, with all that is on it)
            let mut span: Vec<(Vec3, Vec3)> = vec![(Vec3::MAX, Vec3::MIN); rests.len()];
            for i in idx { let v = &rig.verts[*i as usize]; if let (Some(b), Some(at)) = (span.get_mut(v.bone as usize), rests.get(v.bone as usize)) { let p = at.transform_point3(v.p); *b = (b.0.min(p), b.1.max(p)); } }
            let mut cells: std::collections::BTreeMap<Option<[i32; 3]>, (Vec<u32>, Vec3, Vec3)> = Default::default();
            for t in idx.chunks_exact(3) {
                let own = span.get(rig.verts[t[0] as usize].bone as usize).filter(|b| b.0.x <= b.1.x);
                let e = cells.entry(own.map(|b| ((b.0 + b.1) * 0.5 / CELL).floor().as_ivec3().to_array())).or_insert((vec![], Vec3::MAX, Vec3::MIN));
                e.0.extend_from_slice(t);
                for i in t { if let Some(b) = span.get(rig.verts[*i as usize].bone as usize) { (e.1, e.2) = (e.1.min(b.0), e.2.max(b.1)); } }
            }
            // (links go on by as much as one of them is long, and points turn)
            for (k, (idx, a, b)) in cells { parts.extend(idx.chunks(PIECE * 3).map(|c| (open, faces(&rig, c), k.map(|_| (a - 0.7, b + 0.7))))); }
        }
        Cooked { paint: smaller(rig.w, rig.h, &rig.px), parts, lo, hi, rig: Arc::new(rig.handed_over()) }
    }
}
impl Floor {
    /// There is a model of that name, or there will be in a few pictures: then [`Floor::put`] finds it.
    pub fn brings(&mut self, k: Kind, c: Cooked) {
        self.coming.push_back(Coming::of(k, c));
    }
    pub fn knows(&self, k: Kind) -> bool {
        self.models.contains_key(&k) || self.coming.iter().any(|c| c.kind == k)
    }
    /// Is it there already?
    pub fn has(&self, k: Kind) -> bool {
        self.models.contains_key(&k)
    }
    /// What light there is at some of the nodes round it, `n` of them from the `from`-th on; and how many it has.
    pub fn light_some(&mut self, key: u64, from: usize, n: usize, f: &mut dyn FnMut(Vec3) -> [f32; 4]) -> usize {
        let Some(s) = self.stands.get(&key) else { return 0 };
        let (g, all) = (s.grid, (s.grid.x * s.grid.y * s.grid.z) as usize);
        for i in from..(from + n).min(all) {
            let q = s.lo + IVec3::new(i as i32 % g.x, i as i32 / g.x % g.y, i as i32 / (g.x * g.y)).as_vec3() * STEP;
            let l = f(Vec3::from(s.at.transform_point3(q)));
            self.numbers[(s.first + HEAD + i) * 4..][..4].copy_from_slice(&l);
        }
        let first = s.first + HEAD;
        if from < all { self.wrote(first + from, n.min(all - from)); }
        all
    }
    /// One part of it, and nothing else of it: where that is, how hot, and how its lamps burn.
    pub fn part(&mut self, key: u64, bone: usize, b: &Affine3A, heat: f32, glow: f32) {
        let Some(q) = self.of_part(key, bone) else { return };
        let (x, y, z, t) = (b.matrix3.x_axis, b.matrix3.y_axis, b.matrix3.z_axis, b.translation);
        let new = [x.x, y.x, z.x, t.x, x.y, y.y, z.y, t.y, x.z, y.z, z.z, t.z, heat, glow];
        // (much of what is said anew in every picture is what was said in the last)
        if q[..14] == new { return; }
        q[..14].copy_from_slice(&new);
        if let Some(i) = self.starts(key, bone) { self.wrote(i, 4); }
    }
    /// The parts of one of them, for whoever has something to say of hundreds in one picture.
    pub fn parts(&mut self, key: u64) -> Option<Parts<'_>> {
        let first = self.starts(key, 0)?;
        let n = self.stands.get(&key)?.model.rig.bones.len();
        Some(Parts { numbers: self.numbers.get_mut(first * 4..(first + n * 4) * 4)?, stale: &mut self.stale, first })
    }
    /// How far whatever runs on some of its parts has run (`bloom_mill::rig::RUNS`), metres: along their own -z.
    pub fn runs(&mut self, key: u64, from: usize, n: usize, by: f32) {
        let mut changed = false;
        for b in from..from + n { if let Some(q) = self.of_part(key, b) { changed |= q[15] != by; q[15] = by; } }
        if let Some(i) = self.starts(key, from).filter(|_| changed) { self.wrote(i, n * 4); }
    }
    /// Over the head of whoever these parts are hangs a small lamp, that lights them and nothing else, and burns so brightly. (Where the soil of a machine's part stands: of somebody nobody asks for that.)
    pub fn hooked(&mut self, key: u64, from: usize, n: usize, burns: f32) {
        for b in from..from + n { if let Some(q) = self.of_part(key, b) { q[14] = 2.0 + burns; } }
        if let Some(i) = self.starts(key, from) { self.wrote(i, n * 4); }
    }
    /// A part has the colour of whoever it is (`bloom_mill::rig::HERS`): that is laid over its paint.
    pub fn tone(&mut self, key: u64, bone: usize, c: [u8; 3]) {
        let v = 1.0 + c[0] as f32 + c[1] as f32 * 256.0 + c[2] as f32 * 65536.0;
        let Some(q) = self.of_part(key, bone) else { return };
        if q[15] == v { return; }
        q[15] = v;
        if let Some(i) = self.starts(key, bone) { self.wrote(i, 4); }
    }
    /// It is to be seen, or it is not.
    pub fn seen(&mut self, key: u64, on: bool) {
        if let Some(s) = self.stands.get_mut(&key) { if s.node.is_visible() != on { s.node.set_visible(on); } }
    }
    pub fn there(&self, key: u64) -> bool {
        self.stands.contains_key(&key)
    }
    /// It stands in the same room as another one, and in the same light.
    pub fn lit_like(&mut self, key: u64, other: u64) {
        let (Some(a), Some(b)) = (self.stands.get(&key), self.stands.get(&other)) else { return };
        if a.grid != b.grid || a.lo != b.lo { return; }
        let (to, from, n) = ((a.first + HEAD) * 4, (b.first + HEAD) * 4, (a.grid.x * a.grid.y * a.grid.z) as usize * 4);
        self.numbers.copy_within(from..from + n, to);
        self.wrote(to / 4, n / 4);
    }
    /// One has been away for some time: every model that nothing stands of is let go of, and made again when it is asked for. (All that there is in a house of the works is more than all the
    /// rest of a town.)
    pub fn lets_go(&mut self) {
        let Floor { models, asked, coming, .. } = self;
        models.retain(|k, m| { let stays = Rc::strong_count(m) > 1; if !stays { asked.remove(k); } stays });
        for c in coming.drain(..) { asked.remove(&c.kind); }
    }
    /// Nobody will ask for that model again.
    pub fn forgets(&mut self, k: Kind) {
        self.coming.retain(|c| c.kind != k);
        self.models.remove(&k);
    }
    /// The first texel of one of its parts.
    fn starts(&self, key: u64, bone: usize) -> Option<usize> {
        let s = self.stands.get(&key)?;
        (bone < s.model.rig.bones.len()).then(|| s.first + HEAD + (s.grid.x * s.grid.y * s.grid.z) as usize + bone * 4)
    }
    fn of_part(&mut self, key: u64, bone: usize) -> Option<&mut [f32]> {
        let i = self.starts(key, bone)? * 4;
        self.numbers.get_mut(i..i + 16)
    }
}
/// All the parts of one that stands there ([`Floor::parts`]).
pub struct Parts<'a> {
    numbers: &'a mut [f32],
    stale: &'a mut [bool],
    first: usize,
}
impl Parts<'_> {
    /// The same as [`Floor::part`].
    pub fn part(&mut self, bone: usize, b: &Affine3A, heat: f32, glow: f32) {
        let Some(q) = self.numbers.get_mut(bone * 16..bone * 16 + 14) else { return };
        let (x, y, z, t) = (b.matrix3.x_axis, b.matrix3.y_axis, b.matrix3.z_axis, b.translation);
        let new = [x.x, y.x, z.x, t.x, x.y, y.y, z.y, t.y, x.z, y.z, z.z, t.z, heat, glow];
        if q[..] == new { return; }
        q.copy_from_slice(&new);
        let i = self.first + bone * 4;
        for p in [i / PAGE, (i + 3) / PAGE] { if let Some(s) = self.stale.get_mut(p) { *s = true; } }
    }
}
