//! Somebody between the walls of a press, as one sees it.
//!
//! While the walls come it is the real body that is bent: the card asks for every corner of it where it has got to (`pressed.gdshader`), and lays over it what
//! the press leaves behind. What that is, and what somebody will be when it is over, is worked out beforehand (`droid::pressed::Ready`), on a thread of its own.
//! When the walls have shut they are that; whoever draws them from then on puts on the block (`droid::form::build`), and nobody sees the change.
//!
//! Whoever draws somebody whom a machine has hold of says what will become of them as soon as it has ([`Due`], `Milled::due`), and `milled.rs` does the rest, by
//! `NpcRig::{press_soon, press, press_off}` (`rig.rs`).

use crate::conv;
use bloom_core::body::build::PersonMesh;
use bloom_core::body::skeleton::*;
use bloom_core::color::Canvas;
use bloom_core::droid::form::Figure;
use bloom_core::droid::{Class, Droid, Limb, Lump, Seat};
use bloom_core::droid::pressed::{size_of, what_comes_out, How, Ready};
use bloom_mill::body::Crush;
use bloom_mill::score::Score;
use bloom_mill::squash::{Far, Press};
use crossbeam_channel::{bounded, Receiver, TryRecvError};
use glam::{Affine3A, Quat, Vec3};
use godot::classes::{ArrayMesh, Material, MeshInstance3D, RenderingServer, Shader, ShaderMaterial};
use godot::prelude::*;

/// What is to become of somebody: into what, how large that is, how far up they will have run, how they will lie in there, and the number that is wired to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Due {
    pub how: How,
    /// as it comes out of the mould, metres (`droid::pressed::Pressed::size`); of a plate only how thick it is
    pub size: Vec3,
    pub much: f32,
    pub seed: u32,
    pub lot: Option<u32>,
}

impl Due {
    /// What a machine will have made of whoever is the n-th in it when its score is over. Nothing, if it presses nobody. `seed`: `droid::pressed::seed_of`, of the job and
    /// whoever it is; `lot`: the number on their docket.
    pub fn of(s: &Score, who: u8, f: &Figure, seed: u32, lot: Option<u32>) -> Option<Due> {
        let (how, room, much) = what_comes_out(&s.in_the_end(who)?);
        Some(Due { how, size: size_of(f, how, room, much, seed), much, seed, lot })
    }
}

/// For pictures, and for trying things out: whatever has been done to all of somebody at once. `pressed=cube`, `plate` or `slag`, with `side`, `much`, `press_seed` and `lot`; and what was lying
/// about in the same mould, `with=left_arm:labor:0,right_leg:basic`.
pub fn undergone(d: &mut Droid, o: &VarDictionary) {
    let st = |k: &str| o.get(k).map(|v| v.to_string()).unwrap_or_default();
    let x = |k: &str, or: f32| st(k).parse::<f32>().unwrap_or(or);
    let Some(how) = How::by_name(&st("pressed")) else { return };
    let seed = x("press_seed", 1.0) as u32;
    d.press(how, Vec3::splat(x("side", 0.0)), x("much", 0.5), seed, 0.0, 0);
    let Some(q) = d.pressed.as_deref_mut() else { return };
    q.lot = Some(x("lot", 0.0) as u32).filter(|l| *l > 0);
    for (i, w) in st("with").split(',').enumerate() {
        let v: Vec<&str> = w.split(':').collect();
        let (Some(s), Some(c)) = (Seat::by_name(v[0]), v.get(1).and_then(|c| Class::by_name(c))) else { continue };
        q.takes_in(&Lump::from(Limb::new(c, v.get(2).and_then(|m| m.parse().ok()).unwrap_or(0), s, seed.wrapping_mul(31).wrapping_add(i as u32))));
    }
}

/// Somebody who is in a press, or on the way there.
pub struct Pressing {
    pub due: Due,
    soon: Option<Receiver<Box<Ready>>>,
    ready: Option<Box<Ready>>,
    /// what they are drawn with while it lasts, the body first
    cards: Vec<Gd<ShaderMaterial>>,
    /// and what they were drawn with before
    was: Option<(Gd<godot::classes::Mesh>, Vec<Option<Gd<Material>>>)>,
    /// how far they have been folded up, and where each of their bones is when they have been, in their own space, texels
    fold: f32,
    lying: Option<Frames>,
    /// whoever is let down into a fire: from their own space to that of the fire, metres, and how high it has got there
    sinks: Option<(Affine3A, f32)>,
}

impl Pressing {
    /// It takes some tenths of a second to work out: ask for it as soon as it is known, and somebody else does it.
    pub fn soon(p: &PersonMesh, due: Due) -> Pressing {
        let (tx, rx) = bounded(1);
        let p = p.clone();
        bloom_core::crew::run("presser", move || {
            bloom_core::crew::humble();
            let _ = tx.send(Box::new(Ready::of(&p, due.how, due.size, due.much, due.seed, due.lot)));
        });
        Pressing { due, soon: Some(rx), ready: None, cards: vec![], was: None, fold: 0.0, lying: None, sinks: None }
    }
    /// Is it there? `wait`: and if it is not, stand still until it is (for the studio).
    pub fn ready(&mut self, wait: bool) -> bool {
        if let Some(rx) = &self.soon {
            match if wait { rx.recv().map_err(|_| TryRecvError::Disconnected) } else { rx.try_recv() } {
                Ok(r) => (self.ready, self.soon) = (Some(r), None),
                Err(TryRecvError::Disconnected) => self.soon = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        self.ready.is_some()
    }
    /// Hang up what can be bent in place of what cannot.
    fn dress(&mut self, inst: &mut Gd<MeshInstance3D>, skel: Rid, c: &Crush) {
        let Some(r) = self.ready.as_deref() else { return };
        let mut mesh = ArrayMesh::new_gd();
        conv::add_skinned(&mut mesh, &r.body);
        if !r.face.idx.is_empty() {
            conv::add_skinned(&mut mesh, &r.face);
        }
        let Some(old) = inst.get_mesh() else { return };
        let worn: Vec<Option<Gd<Material>>> = (0..old.get_surface_count()).map(|i| inst.get_surface_override_material(i)).collect();
        let shader = godot::classes::ResourceLoader::singleton().load("res://shaders/pressed.gdshader").and_then(|s| s.try_cast::<Shader>().ok());
        let Some(shader) = shader else { return };
        let b = &r.bale;
        let sheet = |v: &[[u8; 4]]| Canvas { w: b.body.w.max(1), h: b.body.h.max(1), px: if v.is_empty() { vec![[0; 4]; (b.body.w.max(1) * b.body.h.max(1)) as usize] } else { v.to_vec() } };
        // (what has no veil has nothing laid over it)
        let (veil, when) = if b.veil.is_empty() { (Canvas::new(1, 1), Canvas::new(1, 1)) } else { (sheet(&b.veil), Canvas { w: b.body.w, h: b.body.h, px: b.when.iter().map(|v| [*v, *v, *v, 255]).collect() }) };
        let (veil, when) = (conv::texture(&veil, false), conv::texture(&when, false));
        // (jaws take them as they hang there, and nobody has measured that)
        let far = if r.how == How::Strips { Far { half: c.from, ..Far::default() }.into(Vec3::new(9.0, 9.0, r.far.shut.z)) } else { r.far };
        inst.set_mesh(&mesh);
        RenderingServer::singleton().instance_attach_skeleton(inst.get_instance(), skel);
        self.cards = (0..mesh.get_surface_count()).map(|i| {
            let mut m = ShaderMaterial::new_gd();
            m.set_shader(&shader);
            // (the same paint, and the same face, which goes on being painted while all this is done to it)
            if let Some(q) = worn.get(i as usize).and_then(|q| q.clone()).and_then(|q| q.try_cast::<ShaderMaterial>().ok()) {
                for k in ["atlas", "shadow_relief"] {
                    m.set_shader_parameter(k, &q.get_shader_parameter(k));
                }
            }
            m.set_shader_parameter("press_veil", &veil.to_variant());
            m.set_shader_parameter("press_when", &when.to_variant());
            m.set_shader_parameter("press_face", &(i as f32).to_variant());
            measured(&mut m, &far, r.seed);
            let (w, h) = (b.body.w.max(1) as f32, b.body.h.max(1) as f32);
            let tiles: Vec<Vector4> = b.at.iter().map(|t| Vector4::new(t[0] as f32 / w, t[1] as f32 / h, t[2] as f32 / w, t[3] as f32 / h)).collect();
            m.set_shader_parameter("press_tile", &PackedVector4Array::from(tiles).to_variant());
            m.set_shader_parameter("press_size", &conv::v3(b.room.max(Vec3::splat(0.001))).to_variant());
            inst.set_surface_override_material(i, &m);
            m
        }).collect();
        self.was = Some((old, worn));
    }
    /// The walls as they stand just now (`Held::crush`), how far whoever is in there has been folded up (`Held::fold`), and where the machine is from where they
    /// are drawn: from its metres to those of the node they hang on. False as long as nothing is ready.
    pub fn walls(&mut self, inst: &mut Gd<MeshInstance3D>, skel: Rid, c: &Crush, fold: f32, own: &Affine3A) -> bool {
        if !self.ready(false) {
            return false;
        }
        if self.cards.is_empty() {
            self.dress(inst, skel, c);
        }
        let Some(r) = self.ready.as_deref() else { return false };
        let room = *own * c.room;
        // ---- how they lie. (Whoever hangs over a fire stays where they hang, and only goes limp as it climbs)
        self.fold = if matches!(r.how, How::Cube | How::Plate) { fold.clamp(0.0, 1.0) } else { 0.0 };
        let to = texels(room * Affine3A::from_translation(-r.mid));
        self.lying = (self.fold > 0.0).then(|| Frames(std::array::from_fn(|i| to * r.lying.0[i])));
        self.sinks = (r.how == How::Slag).then(|| (room.inverse(), c.line));
        // ---- and what is done to them
        let (to, back) = (conv::xf(&room.inverse(), 1.0).to_variant(), conv::xf(&room, 1.0).to_variant());
        let nip = c.nip.map_or(Vector4::ZERO, |(at, slope)| Vector4::new(at, slope, 1.0, c.through as u8 as f32));
        for m in &mut self.cards {
            m.set_shader_parameter("press_room", &to);
            m.set_shader_parameter("press_back", &back);
            m.set_shader_parameter("press_now", &conv::v3(c.now).to_variant());
            m.set_shader_parameter("press_how", &Vector3::new(c.fill, c.heat, c.line).to_variant());
            m.set_shader_parameter("press_nip", &nip.to_variant());
            m.set_shader_parameter("press_torn", &c.torn.to_variant());
        }
        true
    }
    /// Where their bones are now, if that is not where the animator has them.
    pub fn frames(&self, fr: &Frames) -> Option<Frames> {
        if let (Some((to, line)), Some(r)) = (&self.sinks, &self.ready) {
            // (by how much of them has run: from the lowest of their joints to the highest)
            let (lo, hi) = [B::Pelvis, B::Head, B::leg(-1.0)[2], B::leg(1.0)[2]].into_iter().map(|b| to.transform_point3(fr.pos(b) / 32.0).y).fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
            let k = ((line - lo) / (hi - lo).max(0.1) * 1.6).clamp(0.0, 1.0);
            let by = fr.pos(B::Pelvis) - r.lying.pos(B::Pelvis);
            let to = Frames(std::array::from_fn(|i| Affine3A::from_translation(by) * r.lying.0[i]));
            return (k > 0.0).then(|| part_of_the_way(fr, &to, k * k * (3.0 - 2.0 * k)));
        }
        self.lying.as_ref().map(|to| part_of_the_way(fr, to, self.fold))
    }
    /// Nothing presses them at the moment: they are as they were.
    pub fn off(&mut self, inst: &mut Gd<MeshInstance3D>, skel: Rid) {
        (self.lying, self.sinks) = (None, None);
        self.cards.clear();
        if let Some((mesh, worn)) = self.was.take() {
            inst.set_mesh(&mesh);
            RenderingServer::singleton().instance_attach_skeleton(inst.get_instance(), skel);
            for (i, m) in worn.into_iter().enumerate() {
                if let Some(m) = m {
                    inst.set_surface_override_material(i as i32, &m);
                }
            }
        }
    }
    pub fn done(&self) -> Option<&Ready> {
        self.ready.as_deref()
    }
}

/// How large they are, how far the walls will have come, and the waves that they will lie in: what does not change while it lasts.
fn measured(m: &mut Gd<ShaderMaterial>, far: &Far, seed: u64) {
    m.set_shader_parameter("press_half", &conv::v3(far.half).to_variant());
    m.set_shader_parameter("press_shut", &conv::v3(far.shut).to_variant());
    let four = |v: &[f32]| Vector4::new(v[0], v[1], v[2], v[3]);
    let even: Vec<Vector4> = far.even.iter().flat_map(|k| [four(&k[..4]), four(&k[4..])]).collect();
    m.set_shader_parameter("press_even", &PackedVector4Array::from(even).to_variant());
    let waves: Vec<Vector4> = Press::shut(far, seed).waves().iter().map(|w| Vector4::new(w.x, w.y, w.z, w.w)).collect();
    m.set_shader_parameter("press_wave", &PackedVector4Array::from(waves).to_variant());
}
/// From metres to texels, for whatever only turns and moves.
fn texels(m: Affine3A) -> Affine3A {
    Affine3A { translation: m.translation * 32.0, ..m }
}
fn part_of_the_way(a: &Frames, b: &Frames, k: f32) -> Frames {
    if k >= 0.999 {
        return b.clone();
    }
    Frames(std::array::from_fn(|i| {
        let (a, b) = (&a.0[i], &b.0[i]);
        Affine3A::from_rotation_translation(Quat::from_mat3a(&a.matrix3).normalize().slerp(Quat::from_mat3a(&b.matrix3).normalize(), k), Vec3::from(a.translation).lerp(b.translation.into(), k))
    }))
}
