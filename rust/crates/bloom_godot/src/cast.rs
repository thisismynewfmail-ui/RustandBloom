//! The visible cast: one doll for each person on stage.
//!
//! Bodies are modelled and painted on worker threads; the main thread only uploads
//! them, a few at a time, and poses them.

use crate::conv;
use crate::rig::NpcRig;
use crate::terrain::BloomTerrain;
use bloom_core::anim::clip::Act;
use bloom_core::anim::{Drive, Stance};
use bloom_core::body::build::{self, PersonLook, PersonMesh};
use bloom_core::body::skeleton::B;
use bloom_core::life::item::{self, What};
use bloom_core::life::live::{wrap, yaw_of, SWIVEL};
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::mood::Mood;
use bloom_core::life::space;
use bloom_core::life::stage::Puppet;
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::things;
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, Quat, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::MeshInstance3D;
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::Arc;

type Job = (Id, u64, Box<PersonLook>);
type Done = (Id, u64, Box<PersonLook>, Box<PersonMesh>);

struct Doll {
    rig: Gd<NpcRig>,
    key: u64,
    was: Puppet,
    now: Puppet,
    /// when `now` arrived, seconds
    at: f64,
    hands: [Held; 2],
    lit: Vector4,
    owed: f32,
    beat: u32,
    pub pos: Vec3,
    yaw: f32,
}

/// Something carried in one hand.
#[derive(Default)]
pub struct Held {
    id: u16,
    node: Option<Gd<MeshInstance3D>>,
}
impl Held {
    /// Show `id` in a grip of `rig`; 0 empties the hand.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, rig: &mut Gd<NpcRig>, id: u16, grip: &Affine3A, right: bool, terrain: &Gd<BloomTerrain>, light: Vector4, inset: Vector2, layer: u32) {
        if self.id != id {
            self.id = id;
            if let Some(mut m) = self.node.take() {
                m.queue_free();
            }
            if id != 0 {
                let mut m = MeshInstance3D::new_alloc();
                m.set_mesh(&terrain.bind().item(id));
                m.set_instance_shader_parameter("inset", &inset.to_variant());
                if inset.y > 0.0 {
                    m.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                }
                rig.add_child(&m);
                self.node = Some(m);
            }
        }
        if let Some(m) = &mut self.node {
            m.set_layer_mask(layer);
            m.set_transform(conv::xf(&in_hand(grip, id, right), 1.0 / 32.0));
            m.set_instance_shader_parameter("cell_light", &light.to_variant());
        }
    }
}

/// How a hand closes on an item: 0 empty, 1 one-handed, 2 both.
pub fn grip_of(i: u16) -> u8 {
    if i == 0 { 0 } else if matches!(item::def(i).kind, What::Weapon(a) if a.two) { 2 } else { 1 }
}

/// Someone the player is face to face with, while the rest of the world holds its breath.
#[derive(Clone, Debug)]
pub struct Scene {
    pub id: Id,
    /// seconds of speech left
    pub talk: f32,
    pub act: Act,
    pub act_t: f32,
    pub mood: Mood,
}

pub struct Cast {
    pub scene: Option<Scene>,
    /// whoever is being looked at in a small window of their own
    pub sitter: Id,
    pub frozen: bool,
    dolls: FxHashMap<Id, Doll>,
    jobs: Sender<Job>,
    done: Receiver<Done>,
    ready: FxHashMap<Id, (u64, Box<PersonLook>, Box<PersonMesh>)>,
    latest: Vec<Puppet>,
    clock: f64,
    pub wind: Vec3,
    /// footfalls since last asked: where, and how hard
    pub steps: Vec<(Id, Vec3, f32)>,
    /// the player's own body, when a new one is ready
    pub mine: Option<(Box<PersonLook>, Box<PersonMesh>)>,
}

impl Cast {
    pub fn new() -> Cast {
        let (jobs, rx) = unbounded::<Job>();
        let (tx, done) = unbounded::<Done>();
        for _ in 0..2 {
            let (rx, tx) = (rx.clone(), tx.clone());
            bloom_core::crew::run("tailor", move || {
                while let Ok((id, key, look)) = rx.recv() {
                    let m = build::build(&look);
                    if tx.send((id, key, look, Box::new(m))).is_err() {
                        return;
                    }
                }
            });
        }
        Cast { scene: None, sitter: 0, frozen: false, dolls: Default::default(), jobs, done, ready: Default::default(), latest: vec![], clock: 0.0, wind: Vec3::ZERO, steps: vec![], mine: None }
    }
    pub fn len(&self) -> usize {
        self.dolls.len()
    }
    /// Bodies still being made.
    pub fn waiting(&self) -> usize {
        self.jobs.len() + self.ready.len()
    }
    pub fn order(&self, id: Id, key: u64, look: PersonLook) {
        let _ = self.jobs.send((id, key, Box::new(look)));
    }
    pub fn at(&self, id: Id) -> Option<(Vec3, f32)> {
        self.dolls.get(&id).map(|d| (d.pos, d.now.tall))
    }
    /// The head itself, wherever the body has taken it: its middle, and which way is up.
    pub fn head(&self, id: Id) -> Option<Transform3D> {
        let d = self.dolls.get(&id)?;
        let rig = d.rig.bind();
        let a = rig.anim.as_ref()?;
        let local = conv::xf(&a.frames.0[B::Head.i()], 1.0 / 32.0);
        Some(Transform3D::new(Basis::from_axis_angle(Vector3::UP, d.yaw), conv::v3(d.pos)) * local)
    }
    pub fn yaw(&self, id: Id) -> Option<f32> {
        self.dolls.get(&id).map(|d| d.yaw)
    }
    pub fn near(&self, at: Vec3, r: f32) -> impl Iterator<Item = (Vec3, Id)> + '_ {
        self.dolls.iter().filter(move |(_, d)| (d.pos.x - at.x).hypot(d.pos.z - at.z) < r).map(|(i, d)| (d.pos, *i))
    }
    pub fn strike(&mut self, id: Id, part: bloom_core::life::med::Part, dir: Vec3, force: f32) {
        if let Some(d) = self.dolls.get_mut(&id) {
            let yaw = d.yaw;
            let mut rig = d.rig.bind_mut();
            if let Some(a) = &mut rig.anim {
                let local = Quat::from_rotation_y(-yaw) * dir;
                a.hit(part.bone(), local, 14.0 * force + 5.0);
                if force > 0.12 {
                    a.clutch(part.bone(), local.z > 0.0, 2.0 + force * 6.0);
                }
            }
        }
    }

    /// The latest word from the simulation.
    pub fn hear(&mut self, v: Vec<Puppet>) {
        for p in &v {
            if let Some(d) = self.dolls.get_mut(&p.id) {
                let far = (p.pos - d.now.pos).length() > 3.0;
                d.was = std::mem::replace(&mut d.now, p.clone());
                if far {
                    d.was = d.now.clone();
                }
                d.at = self.clock;
            }
        }
        let here: rustc_hash::FxHashSet<Id> = v.iter().map(|p| p.id).collect();
        self.dolls.retain(|id, d| {
            let stay = here.contains(id);
            if !stay {
                d.rig.queue_free();
            }
            stay
        });
        self.ready.retain(|id, _| here.contains(id));
        self.latest = v;
    }

    pub fn show(&mut self, dt: f32, cam: Vector3, look: Vector3, parent: &mut Gd<Node3D>, terrain: &Gd<BloomTerrain>, store: &Arc<Store>) {
        self.clock += dt as f64;
        while let Ok((id, key, look, mesh)) = self.done.try_recv() {
            if id == PLAYER {
                self.mine = Some((look, mesh));
                continue;
            }
            self.ready.insert(id, (key, look, mesh));
        }
        // dress two at most in one frame, nearest first
        let c = conv::g3(cam);
        let mut wait: Vec<(f32, Id)> = self.latest.iter().filter(|p| self.ready.contains_key(&p.id)).map(|p| ((p.pos - c).length(), p.id)).collect();
        wait.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, id) in wait.into_iter().take(2) {
            let (key, look, mesh) = self.ready.remove(&id).expect("listed above");
            let p = self.latest.iter().find(|p| p.id == id).expect("listed above").clone();
            match self.dolls.get_mut(&id) {
                Some(d) => {
                    d.rig.bind_mut().wear(*mesh, *look);
                    d.key = key;
                }
                None => {
                    let mut rig = NpcRig::new_alloc();
                    rig.bind_mut().dress_defaults();
                    parent.add_child(&rig);
                    rig.bind_mut().wear(*mesh, *look);
                    self.dolls.insert(id, Doll { rig, key, was: p.clone(), at: self.clock, hands: Default::default(), lit: Vector4::new(0.0, 0.0, 0.0, 1.0), owed: 0.0, beat: id % 5, pos: p.pos, yaw: p.yaw, now: p });
                }
            }
        }
        let mut r = Reader::new(store);
        let eye = conv::g3(look);
        if let Some(s) = &mut self.scene {
            s.talk = (s.talk - dt).max(0.0);
            s.act_t -= dt;
            if s.act_t <= 0.0 {
                s.act = Act::None;
            }
        }
        for (id, d) in &mut self.dolls {
            let star = self.scene.as_ref().filter(|s| s.id == *id);
            if self.frozen && star.is_none() {
                continue;
            }
            let k = (((self.clock - d.at) / 0.05) as f32).clamp(0.0, 1.25);
            let mut pos = d.was.pos.lerp(d.now.pos, k);
            let turn = wrap(d.now.yaw - d.was.yaw);
            let mut yaw = d.was.yaw + turn * k.min(1.0);
            let mut part = None;
            if let Some(s) = star {
                // turn to whoever is speaking and give them one's whole attention
                let mut p = d.now.clone();
                pos = p.pos;
                yaw = d.yaw;
                let ease = 1.0 - (-dt * 5.0).exp();
                match p.stance {
                    Stance::Stand | Stance::Crouch | Stance::Floor | Stance::Kneel => yaw = d.yaw + wrap(yaw_of(c - pos) - d.yaw) * ease,
                    // as far round on the chair as the chair allows, and the neck does the rest
                    Stance::Sit => {
                        let to = p.bearing + wrap(yaw_of(c - pos) - p.bearing).clamp(-SWIVEL, SWIVEL);
                        yaw = d.yaw + wrap(to - d.yaw) * ease;
                    }
                    _ => {}
                }
                p.vel = Vec3::ZERO;
                p.gaze = c;
                p.talk = if s.talk > 0.0 { 1.0 } else { 0.0 };
                if p.stance == Stance::Stand {
                    p.act = s.act;
                }
                for n in Mood::NAMES {
                    p.mood.add(n, s.mood.get(n) - p.mood.get(n));
                }
                part = Some(p);
            }
            d.pos = pos;
            d.yaw = yaw;
            d.owed += dt;
            d.beat += 1;
            let to = pos - c;
            let dist = to.length();
            let behind = dist > 5.0 && to.dot(eye) < 0.0;
            let every = if behind { 5 } else if dist < 15.0 { 1 } else if dist < 34.0 { 2 } else if dist < 60.0 { 3 } else { 5 };
            // the body follows every frame even when the joints do not
            d.rig.set_position(conv::v3(pos));
            d.rig.set_rotation(Vector3::new(0.0, yaw, 0.0));
            if d.beat % every != 0 {
                continue;
            }
            let p = part.as_ref().unwrap_or(&d.now);
            let step = std::mem::take(&mut d.owed).min(0.25);
            let cell = std::cell::RefCell::new(&mut r);
            let ground = |x: f32, z: f32, y: f32| space::footing(&mut cell.borrow_mut(), x, y, z);
            let mut rig = d.rig.bind_mut();
            let mut fell = None;
            if let Some(a) = &mut rig.anim {
                a.update(
                    step,
                    &Drive {
                        pos, yaw,
                        vel: p.vel,
                        stance: p.stance,
                        act: p.act,
                        rate: p.rate,
                        tgt: p.tgt,
                        gaze: Some(p.gaze),
                        mood: p.mood,
                        signs: p.signs,
                        talk: p.talk,
                        hurt: p.hurt,
                        shock: p.shock,
                        seat: p.seat,
                        wind: self.wind,
                        hold: p.hold.map(grip_of),
                        ground: &ground,
                    },
                );
                fell = a.footfall;
            }
            if let Some((_, v)) = fell.filter(|_| dist < 24.0) {
                self.steps.push((*id, pos, v));
            }
            if d.beat % 6 == 0 || d.beat < 8 {
                let l = cell.borrow_mut().light(pos.x.floor() as i32, (pos.y + 1.0).floor() as i32, pos.z.floor() as i32);
                let q = |s: u32| (l >> s & 15) as f32 / 15.0;
                d.lit = Vector4::new(q(8), q(4), q(0), q(12));
                rig.light(d.lit);
            }
            let layer = if *id == self.sitter { 1 | 8 } else { 1 };
            rig.layers(layer);
            rig.show(dist < 26.0);
            rig.cast_shadow(if dist < 40.0 { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
            // what is in the hands
            let grips = rig.anim.as_ref().map(|a| [a.grip(false), a.grip(true)]);
            drop(rig);
            for s in 0..2 {
                let want = if dist < 45.0 { p.hold[s] } else { 0 };
                if let Some(g) = &grips {
                    d.hands[s].show(&mut d.rig, want, &g[s], s == 1, terrain, d.lit, Vector2::new(1.0, 0.0), layer);
                }
            }
        }
    }
}

/// Fit a thing to a grip: its working end along the thumb, its front along the fingers.
pub fn in_hand(grip: &Affine3A, id: u16, right: bool) -> Affine3A {
    let up = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    let hold = things::hold_at(id);
    // round things sit in front of the palm rather than inside it
    let fat = item::prop_of(id).map_or(0.6, |k| (bloom_core::world::props::DEFS[k as usize].size[0] * 0.32).min(3.0));
    let palm = Vec3::new(if right { -fat } else { fat }, 0.0, 0.0);
    // models are in texels already, but the mesh is in blocks
    *grip * Affine3A::from_translation(palm) * Affine3A::from_quat(up) * Affine3A::from_translation(Vec3::new(0.0, -hold, 0.0))
}
