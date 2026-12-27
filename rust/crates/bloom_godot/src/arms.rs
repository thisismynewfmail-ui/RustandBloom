//! Weapons on the screen. The gunsmith (`bloom_arms`) puts each one together and paints it on a thread of its
//! own; here it becomes a mesh, a picture and a set of bones, one of them a frame, the player's own before
//! everybody else's. Whoever holds one asks the animator where it is and what its parts are doing.

use crate::conv;
use bloom_arms::kit::Bone;
use bloom_arms::mech::{Cargo, Kept, Shares};
use bloom_arms::{Model, Piece};
use bloom_core::anim::wield::{Do, Shown};
use bloom_core::color::Canvas;
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, MeshInstance3D, RenderingServer, ShaderMaterial, ImageTexture};
use godot::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use std::cell::RefCell;

/// Metres to a texel of a weapon.
pub const M: f32 = 1.0 / 48.0;
/// How many finished ones are kept.
const MOST: usize = 420;

/// One that is ready to be uploaded.
struct Cooked {
    pos: Vec<Vector3>,
    nrm: Vec<Vector3>,
    uv: Vec<Vector2>,
    col: Vec<Color>,
    bone: Vec<i32>,
    wgt: Vec<f32>,
    idx: Vec<i32>,
    paint: Canvas,
    lo: Vec3,
    hi: Vec3,
    mag: Option<(Vec3, Vec3)>,
}

/// What it looks like, uploaded.
#[derive(Clone)]
pub struct Look {
    pub mesh: Gd<ArrayMesh>,
    pub mat: Gd<ShaderMaterial>,
    pub lo: Vec3,
    pub hi: Vec3,
    /// the box round what is taken out to load it, if that is a thing of its own
    pub mag: Option<(Vec3, Vec3)>,
}

fn cook(m: &Model) -> Cooked {
    let (lo, hi) = m.bounds();
    let mag = m.parts.iter().find(|p| p.bone == Bone::Mag && !p.pos.is_empty()).map(|p| p.pos.iter().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p))));
    let far = lo.abs().max(hi.abs()).max_element().max(1.0);
    let mut c = Cooked { pos: vec![], nrm: vec![], uv: vec![], col: vec![], bone: vec![], wgt: vec![], idx: vec![], paint: Canvas { w: m.w, h: m.h, px: m.px.clone() }, lo, hi, mag };
    for p in &m.parts {
        let base = c.pos.len() as i32;
        c.pos.extend(p.pos.iter().map(|v| conv::v3(*v * M)));
        c.nrm.extend(p.nrm.iter().map(|v| conv::v3(*v)));
        c.uv.extend(p.uv.iter().map(|v| Vector2::new(v.x, v.y)));
        c.col.extend(p.pos.iter().map(|v| Color::from_rgba((v.length() / far).min(1.0), 0.42, 0.0, 1.0)));
        c.bone.extend(p.pos.iter().flat_map(|_| [p.bone as i32, 0, 0, 0]));
        c.wgt.extend(p.pos.iter().flat_map(|_| [1.0, 0.0, 0.0, 0.0]));
        // (the engine takes a face to be seen from the front when it runs clockwise)
        c.idx.extend(p.idx.chunks_exact(3).flat_map(|t| [t[0] as i32 + base, t[2] as i32 + base, t[1] as i32 + base]));
    }
    c
}

fn serve(c: Cooked) -> Look {
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(c.pos).to_variant());
    a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(c.nrm).to_variant());
    a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(c.uv).to_variant());
    a.set(ArrayType::COLOR.ord() as usize, &PackedColorArray::from(c.col).to_variant());
    a.set(ArrayType::BONES.ord() as usize, &PackedInt32Array::from(c.bone).to_variant());
    a.set(ArrayType::WEIGHTS.ord() as usize, &PackedFloat32Array::from(c.wgt).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(c.idx).to_variant());
    let mut mesh = ArrayMesh::new_gd();
    mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a.upcast_any_array());
    let base = crate::kept::materials("arms", || {
        let mut m = ShaderMaterial::new_gd();
        if let Some(s) = godot::classes::ResourceLoader::singleton().load("res://shaders/arms.gdshader").and_then(|r| r.try_cast::<godot::classes::Shader>().ok()) {
            m.set_shader(&s);
        }
        vec![m]
    });
    let mut mat = base[0].duplicate_resource();
    mat.set_shader_parameter("atlas", &conv::texture(&c.paint, true).to_variant());
    mesh.surface_set_material(0, &mat);
    Look { mesh, mat, lo: c.lo, hi: c.hi, mag: c.mag }
}

struct Rack {
    ready: FxHashMap<u64, (Look, u64)>,
    asked: FxHashSet<u64>,
    jobs: Sender<(u64, Piece)>,
    done: Receiver<(u64, Cooked)>,
    waiting: Vec<(u64, Cooked)>,
    pictures: FxHashMap<(u64, i32, i32), Gd<ImageTexture>>,
    rounds: FxHashMap<u16, Look>,
    clock: u64,
}
impl Rack {
    fn new() -> Rack {
        let (jobs, rx) = unbounded::<(u64, Piece)>();
        let (tx, done) = unbounded();
        bloom_core::crew::run("gunsmith", move || {
            while let Ok((key, p)) = rx.recv() {
                // (and where to take hold of it, so that nobody on the main thread has to work that out)
                p.frame();
                if tx.send((key, cook(&p.model()))).is_err() {
                    return;
                }
            }
        });
        Rack { ready: Default::default(), asked: Default::default(), jobs, done, waiting: vec![], pictures: Default::default(), rounds: Default::default(), clock: 0 }
    }
}
thread_local! {
    static RACK: RefCell<Option<Rack>> = const { RefCell::new(None) };
}
fn rack<T>(f: impl FnOnce(&mut Rack) -> T) -> T {
    RACK.with(|r| f(r.borrow_mut().get_or_insert_with(Rack::new)))
}
/// Before the engine goes, everything that is its goes back.
pub fn give_back() {
    drop(RACK.with(|r| r.borrow_mut().take()));
}

/// One frame: whatever has been finished meanwhile is put on, a little at a time.
pub fn frame() {
    rack(|r| {
        r.clock += 1;
        while let Ok(c) = r.done.try_recv() {
            r.waiting.push(c);
        }
        if !r.waiting.is_empty() {
            let (key, c) = r.waiting.remove(0);
            r.asked.remove(&key);
            let look = serve(c);
            r.ready.insert(key, (look, r.clock));
        }
        if r.ready.len() > MOST {
            // the ones nobody has looked at for longest
            let mut v: Vec<(u64, u64)> = r.ready.iter().map(|(k, q)| (q.1, *k)).collect();
            v.sort_unstable();
            for (t, k) in v.into_iter().take(MOST / 4) {
                if t + 600 < r.clock {
                    r.ready.remove(&k);
                }
            }
        }
    });
}

/// What a weapon looks like, if that is ready. Asking for it is asking for it to be made; `now` is for whoever
/// cannot wait: the studio, a photograph.
pub fn look(p: &Piece, now: bool) -> Option<Look> {
    let key = p.look_key();
    rack(|r| {
        let t = r.clock;
        if let Some(q) = r.ready.get_mut(&key) {
            q.1 = t;
            return Some(q.0.clone());
        }
        if now {
            let look = serve(cook(&p.model()));
            r.ready.insert(key, (look.clone(), t));
            return Some(look);
        }
        if r.asked.insert(key) {
            let _ = r.jobs.send((key, *p));
        }
        None
    })
}

/// A cartridge, a shell, an arrow, a flask: what a hand has in it on the way to the weapon.
pub fn round(feed: u16, flask: bool) -> Option<Look> {
    let id = feed * 2 + flask as u16;
    rack(|r| {
        if let Some(l) = r.rounds.get(&id) {
            return Some(l.clone());
        }
        let m = ammo_model(feed, flask)?;
        let l = serve(cook(&m));
        r.rounds.insert(id, l.clone());
        Some(l)
    })
}
/// The model of one of whatever a weapon is fed with, or of what that is made of; `flask`: of what the powder is in.
/// (The gunsmith's name for each is the one it goes by in a bag.)
pub fn ammo_model(item: u16, flask: bool) -> Option<Model> {
    use bloom_arms::ammo::Ammo;
    if flask {
        return Some(Ammo::Powder.model());
    }
    let name = bloom_core::life::item::def(item).name;
    Ammo::ALL.iter().find(|a| a.name() == name).map(|a| a.model())
}

/// One weapon in the scene: in a hand, on a back, on the ground.
#[derive(Default)]
pub struct Arm {
    piece: Option<Piece>,
    node: Option<Gd<MeshInstance3D>>,
    skel: Option<Rid>,
    moved: bool,
    cargo: [Option<(Cargo, Gd<MeshInstance3D>)>; 2],
    /// a lash that is out
    lash: Option<(Gd<MeshInstance3D>, Rid)>,
    /// where the end of it is, in the space of whatever it hangs on, metres; and which way it looks
    pub muzzle: Vec3,
    pub way: Vec3,
    pub eject: Vec3,
    pub prongs: Vec<[Vec3; 2]>,
    /// where it all is, texels of a weapon to metres
    pub at: Affine3A,
}
impl Drop for Arm {
    fn drop(&mut self) {
        self.clear();
    }
}
impl Arm {
    pub fn piece(&self) -> Option<Piece> {
        self.piece
    }
    pub fn clear(&mut self) {
        if let Some(s) = self.skel.take() {
            RenderingServer::singleton().free_rid(s);
        }
        self.roll_up();
        for n in self.node.take().into_iter().chain(self.cargo.iter_mut().filter_map(|c| c.take()).map(|c| c.1)) {
            if n.is_instance_valid() {
                n.clone().queue_free();
            }
        }
        self.piece = None;
        self.moved = false;
    }

    fn hang_on(&mut self, on: &mut Gd<Node3D>, p: &Piece, inset: Vector2, now: bool) -> bool {
        if self.piece == Some(*p) && self.node.is_some() {
            return true;
        }
        let Some(l) = look(p, now) else {
            if self.piece != Some(*p) {
                self.clear();
            }
            return false;
        };
        self.clear();
        let mut m = MeshInstance3D::new_alloc();
        m.set_mesh(&l.mesh);
        m.set_instance_shader_parameter("inset", &inset.to_variant());
        m.set_instance_shader_parameter("soil", &Vector4::new(0.0, p.worn as f32 / 160.0, 0.0, (p.seed % 97) as f32 / 97.0).to_variant());
        if inset.y > 0.0 {
            m.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        }
        let pad = Vec3::splat(20.0);
        m.set_custom_aabb(Aabb::new(conv::v3((l.lo - pad) * M), conv::v3((l.hi - l.lo + pad * 2.0) * M)));
        on.add_child(&m);
        self.piece = Some(*p);
        self.node = Some(m);
        true
    }

    /// In somebody's hands: `s` is what the animator says of it.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, on: &mut Gd<Node3D>, s: Option<&Shown>, light: Vector4, inset: Vector2, layer: u32, now: bool) {
        let Some(s) = s else {
            self.clear();
            return;
        };
        if !self.hang_on(on, &s.piece, inset, now) {
            return;
        }
        // the animator has it from texels of the weapon to texels of the body; the mesh is in metres already
        let (_, q, p) = s.at.to_scale_rotation_translation();
        let body = Affine3A::from_rotation_translation(q, p / 32.0);
        let f = s.piece.frame();
        self.at = body * Affine3A::from_scale(Vec3::splat(M));
        let share = |b: Bone| s.shares.of(b);
        self.muzzle = self.at.transform_point3(f.moved(Bone::Hinge, &share).transform_point3(f.at.muzzle));
        self.way = q * if s.piece.class.flies() { Vec3::NEG_Z } else { Vec3::Y };
        self.eject = self.at.transform_point3(f.at.eject.unwrap_or_default());
        self.prongs = f.at.prongs.iter().map(|p| p.map(|v| self.at.transform_point3(v))).collect();
        if self.prongs.is_empty() && f.weapon.harm == bloom_arms::Harm::Shock && !s.piece.class.flies() {
            // whoever made it has not said where it jumps: across the end of it, then
            let tip = f.at.edge.map_or(Vec3::Y * bloom_arms::piece::long(s.piece.class), |e| e[1]);
            self.prongs.push([-1.6, 1.6].map(|x| self.at.transform_point3(tip + Vec3::X * x)));
        }
        let node = self.node.as_mut().expect("just hung there");
        node.set_transform(conv::xf(&body, 1.0));
        node.set_layer_mask(layer);
        node.set_instance_shader_parameter("cell_light", &light.to_variant());
        let live = if s.load > 0 || f.weapon.load == 0 { 0.35 } else { 0.0 };
        node.set_instance_shader_parameter("pulse", &Vector4::new((live + s.charge * 1.6).min(2.0), s.heat, 1.0, 1.2 + s.charge * 7.0).to_variant());
        node.set_instance_shader_parameter("soil", &Vector4::new(s.blood, (s.piece.worn as f32 / 160.0 + s.heat * 0.4).min(1.0), 0.0, (s.piece.seed % 97) as f32 / 97.0).to_variant());
        let mag = match s.mag {
            Kept::In => None,
            Kept::Gone => Some(Affine3A::from_scale(Vec3::splat(1e-4))),
            Kept::Hand => s.mag_at.map(|m| s.at.inverse() * m).or(Some(Affine3A::from_scale(Vec3::splat(1e-4)))),
        };
        // an arrow that has flown is not on the string; and nobody walks about with one on it
        let bare = s.load == 0 && f.weapon.load > 0 || s.piece.class == bloom_arms::Class::Bow && matches!(s.what, Do::Carry | Do::Draw | Do::Stow | Do::Admire | Do::Puzzle | Do::Offer);
        self.bend(&s.piece, &s.shares, mag, bare, s.lash.is_some());
        self.unroll(on, s, light, inset, layer);
        // and whatever else is on its way to it
        for i in 0..2 {
            let want = s.cargo[i].filter(|c| !matches!(c.0, Cargo::Mag));
            let same = matches!((&self.cargo[i], &want), (Some(a), Some(b)) if a.0 == b.0) || self.cargo[i].is_none() && want.is_none();
            if !same {
                if let Some((_, n)) = self.cargo[i].take() {
                    n.clone().queue_free();
                }
                if let Some((c, _)) = want {
                    let feed = bloom_core::life::item::feed(s.piece.class);
                    let l = if c == Cargo::Empty { None } else { round(feed, c == Cargo::Flask) };
                    if let Some(l) = l {
                        let mut m = MeshInstance3D::new_alloc();
                        m.set_mesh(&l.mesh);
                        m.set_instance_shader_parameter("inset", &inset.to_variant());
                        if inset.y > 0.0 {
                            m.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                        }
                        on.add_child(&m);
                        self.cargo[i] = Some((c, m));
                    }
                }
            }
            if let (Some((_, m)), Some((_, at))) = (&mut self.cargo[i], want) {
                m.set_transform(conv::xf(&at, 1.0 / 32.0));
                m.set_layer_mask(layer);
                m.set_instance_shader_parameter("cell_light", &light.to_variant());
            }
        }
    }

    /// Hanging, lying, standing in a rack: `at` from its own texels to the space of whatever it is on, metres.
    pub fn rest(&mut self, on: &mut Gd<Node3D>, p: Option<Piece>, at: Affine3A, light: Vector4, layer: u32, now: bool) {
        let Some(p) = p else {
            self.clear();
            return;
        };
        if !self.hang_on(on, &p, Vector2::new(1.0, 0.0), now) {
            return;
        }
        let (_, q, t) = at.to_scale_rotation_translation();
        let node = self.node.as_mut().expect("just hung there");
        node.set_transform(conv::xf(&Affine3A::from_rotation_translation(q, t), 1.0));
        node.set_layer_mask(layer);
        node.set_instance_shader_parameter("cell_light", &light.to_variant());
    }

    fn roll_up(&mut self) {
        if let Some((n, s)) = self.lash.take() {
            RenderingServer::singleton().free_rid(s);
            if n.is_instance_valid() {
                n.clone().queue_free();
            }
        }
    }
    /// A lash while it is out: each length of it from one point to the next.
    fn unroll(&mut self, on: &mut Gd<Node3D>, s: &Shown, light: Vector4, inset: Vector2, layer: u32) {
        let Some(v) = s.lash.as_ref().filter(|v| v.len() == bloom_arms::piece::LASH + 1) else {
            self.roll_up();
            return;
        };
        let long = (s.piece.facts().reach - 0.7).max(1.2);
        let one = long / bloom_arms::piece::LASH as f32;
        if self.lash.is_none() {
            let key = s.piece.look_key() ^ 0x1A54;
            let l = rack(|r| {
                let t = r.clock;
                if let Some(q) = r.ready.get_mut(&key) {
                    q.1 = t;
                    return Some(q.0.clone());
                }
                let l = serve(cook(&s.piece.lash(long / M)?));
                r.ready.insert(key, (l.clone(), t));
                Some(l)
            });
            let Some(l) = l else { return };
            let mut rs = RenderingServer::singleton();
            let k = rs.skeleton_create();
            rs.skeleton_allocate_data(k, Bone::ALL.len() as i32);
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&l.mesh);
            m.set_instance_shader_parameter("inset", &inset.to_variant());
            if inset.y > 0.0 {
                m.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            }
            m.set_custom_aabb(Aabb::new(Vector3::ONE * -long * 1.6, Vector3::ONE * long * 3.2));
            on.add_child(&m);
            rs.instance_attach_skeleton(m.get_instance(), k);
            self.lash = Some((m, k));
        }
        let Some((m, k)) = &mut self.lash else { return };
        m.set_layer_mask(layer);
        m.set_instance_shader_parameter("cell_light", &light.to_variant());
        let mut rs = RenderingServer::singleton();
        for i in 0..bloom_arms::piece::LASH {
            let (a, b) = (v[i] / 32.0, v[i + 1] / 32.0);
            let d = b - a;
            let q = glam::Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y));
            let at = Affine3A::from_scale_rotation_translation(Vec3::new(1.0, (d.length() / one).max(0.02), 1.0), q, a);
            rs.skeleton_bone_set_transform(*k, i as i32, conv::xf(&at, 1.0));
        }
    }

    /// Put each part where it has got to.
    fn bend(&mut self, p: &Piece, shares: &Shares, mag: Option<Affine3A>, bare: bool, out: bool) {
        let still = mag.is_none() && !bare && !out && shares.0.iter().all(|s| s.0 == 0.0 && s.1 == 0.0);
        if still && !self.moved {
            return;
        }
        let Some(node) = &self.node else { return };
        let f = p.frame();
        let mut rs = RenderingServer::singleton();
        let s = *self.skel.get_or_insert_with(|| {
            let s = rs.skeleton_create();
            rs.skeleton_allocate_data(s, Bone::ALL.len() as i32);
            s
        });
        for (i, b) in Bone::ALL.iter().enumerate() {
            let m = match (b, mag) { (Bone::Mag, Some(m)) => m, (Bone::Round, _) if bare => Affine3A::from_scale(Vec3::splat(1e-4)), (Bone::Cover, _) if out => Affine3A::from_scale(Vec3::splat(1e-4)), _ => f.moved(*b, &|b| shares.of(b)) };
            rs.skeleton_bone_set_transform(s, i as i32, conv::xf(&m, M));
        }
        if !self.moved {
            rs.instance_attach_skeleton(node.get_instance(), s);
        }
        self.moved = !still;
        if still {
            // (at rest again: the bones stay on, in their places)
            self.moved = true;
        }
    }
}

/// One made to order: the story it is told in, or whose make, what kind, how good and which.
pub fn made(story: &str, maker: &str, class: &str, grade: u8, seed: u64) -> Option<Piece> {
    use bloom_arms::dice::Dice;
    let mut d = Dice::new(seed);
    if !story.is_empty() {
        let k = bloom_arms::story::STORIES.iter().position(|s| s.name.eq_ignore_ascii_case(story))?;
        return Some(Piece::storied(k, &mut d));
    }
    let c = bloom_arms::Class::ALL.iter().copied().find(|c| format!("{c:?}").eq_ignore_ascii_case(class) || c.name().eq_ignore_ascii_case(class))?;
    let m = bloom_arms::Maker::ALL.iter().copied().find(|m| format!("{m:?}").eq_ignore_ascii_case(maker)).unwrap_or(Piece::plain(c).maker);
    Some(Piece::forge(m, c, grade, &mut d))
}

/// A weapon in few words, for the parts of the screen that only want to know what sort it is.
pub fn brief(p: &Piece) -> VarDictionary {
    let f = p.facts();
    let hue = |h: u32| Color::from_rgba8((h >> 16) as u8, (h >> 8) as u8, h as u8, 255);
    vdict! { "class" => p.class as i64, "maker" => p.maker as i64, "how" => f.harm as i64, "flies" => p.class.flies(), "hue" => hue(f.hue), "full" => f.load as i64, "noise" => f.noise, "base" => p.class.base().noise, "kick" => f.kick, "pellets" => f.pellets as i64, "load" => p.load as i64, "action" => f.action as i64, "reload" => f.reload }
}

/// A picture of one, from the side, `w` by `h`: for bags, shops and cards.
pub fn picture(p: &Piece, w: i32, h: i32) -> Option<Gd<ImageTexture>> {
    let key = (p.look_key(), w, h);
    if let Some(t) = rack(|r| r.pictures.get(&key).cloned()) {
        return Some(t);
    }
    let c = portrait(&p.model(), w, h);
    let t = conv::texture(&c, true);
    rack(|r| {
        if r.pictures.len() > 600 {
            r.pictures.clear();
        }
        r.pictures.insert(key, t.clone());
    });
    Some(t)
}
/// The same as plain colours: may be done on any thread.
pub fn portrait(m: &Model, w: i32, h: i32) -> Canvas {
    // (what is swung stands on its hilt in its own space, and what is fired lies along the page)
    let stood = m.at.edge.is_some() && m.at.muzzle == Vec3::ZERO;
    let square = w < h * 3 / 2;
    let roll = match (stood, square) { (true, true) => -45.0, (true, false) => -84.0, (false, true) => 32.0, (false, false) => 4.0 };
    let v = bloom_arms::draw::View { yaw: if stood { 64.0 } else { 24.0 }, pitch: if stood { 0.0 } else { 10.0 }, roll, near: 2.4, fill: 0.94, dim: 1.0 };
    let q = m.picture(w, h, &v, |_| Affine3A::IDENTITY);
    Canvas { w: q.w, h: q.h, px: q.px }
}
