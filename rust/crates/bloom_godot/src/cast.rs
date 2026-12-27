//! The visible cast: one doll for each person on stage.
//!
//! Bodies are modelled and painted on worker threads; the main thread only uploads
//! them, a few at a time, and poses them.

use crate::conv;
use crate::arms::Arm;
use crate::rig::NpcRig;
use crate::terrain::BloomTerrain;
use bloom_core::anim::clip::Act;
use bloom_core::anim::links::Round;
use bloom_core::anim::reel::{Reel, Woe};
use bloom_core::anim::{wield, Animator, Drive, Stance};
use bloom_core::body::build::{self, PersonLook, PersonMesh};
use bloom_core::body::drape::{COLS, ROWS};
use bloom_core::body::skeleton::B;
use bloom_core::life::item::{self, What};
use bloom_core::life::live::{wrap, yaw_of, SWIVEL};
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::mood::Mood;
use bloom_core::life::space;
use bloom_core::life::stage::Puppet;
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::lit::{Air, Lit};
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
    /// the weapon in them, and what hangs on their back and at their hip
    arm: Arm,
    slung: [Arm; 2],
    lit: Lit,
    /// seconds since that was looked at
    stale: f32,
    owed: f32,
    beat: u32,
    pub pos: Vec3,
    yaw: f32,
    vel: Vec3,
    collar: Option<Gd<MeshInstance3D>>,
    /// swelling out of a capsule: seconds since
    born: Option<f32>,
}

/// Where people in capsules are kept: far under the ground, one above another.
pub const SHELF: Vec3 = Vec3::new(0.0, -600.0, 0.0);
pub const SHELF_GAP: f32 = 2.1;
/// Seconds it takes to be drawn into a capsule, and to come out of one.
const IN: f32 = 0.42;
const OUT: f32 = 0.55;

/// Something carried in one hand.
#[derive(Default)]
pub struct Held {
    /// as it looks (`Stack::look`)
    id: u32,
    node: Option<Gd<MeshInstance3D>>,
}
impl Held {
    fn clear(&mut self) {
        if let Some(mut m) = self.node.take() {
            m.queue_free();
        }
        self.id = 0;
    }
    /// Show `id` in a grip of `rig`; 0 empties the hand.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, rig: &mut Gd<NpcRig>, id: u32, grip: &Affine3A, right: bool, terrain: &Gd<BloomTerrain>, light: &Lit, inset: Vector2, layer: u32) {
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
            m.set_transform(conv::xf(&in_hand(grip, id as u16, right), 1.0 / 32.0));
            conv::lit(m, light);
        }
    }
}

/// How a hand closes on an item: 0 empty, 1 one-handed, 2 both.
pub fn grip_of(i: u16) -> u8 {
    if i == 0 { 0 } else if matches!(item::def(i).kind, What::Weapon(a) if a.two) { 2 } else { 1 }
}

/// How far up the neck a collar rides, in neck-widths from where it leaves the shoulders.
const NECK: f32 = 0.55;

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
    /// what comes down on people, and where the sun is
    pub air: Air,
    /// footfalls since last asked: whose, where, how hard, and what the leg weighed (`Animator::stamp`), if that is worth hearing
    pub steps: Vec<(Id, Vec3, f32, f32)>,
    /// and the marks they leave: where, turned which way, how wide a foot
    pub prints: Vec<(Vec3, f32, f32)>,
    /// the player's own body, when a new one is ready
    pub mine: Option<(Box<PersonLook>, Box<PersonMesh>)>,
    /// people being drawn into capsules, and how far along it is
    going: Vec<(Doll, f32)>,
    /// those inside, body and all, so that they can step straight out again
    inside: FxHashMap<Id, Doll>,
    /// whoever is to go in when the next word comes from the simulation
    pub sucked: Vec<Id>,
    /// who is in the canister, in order
    pub kept: Vec<Id>,
    /// where the capsule is: the player's hand
    pub palm: Vec3,
    /// who wears iron, and what it looks like round a neck of each thickness
    pub shackled: Vec<Id>,
    hoops: FxHashMap<u32, Gd<godot::classes::ArrayMesh>>,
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
        Cast { scene: None, sitter: 0, frozen: false, dolls: Default::default(), jobs, done, ready: Default::default(), latest: vec![], clock: 0.0, wind: Vec3::ZERO, air: Air::default(), steps: vec![], prints: vec![], mine: None, going: vec![], inside: Default::default(), sucked: vec![], kept: vec![], palm: Vec3::ZERO, shackled: vec![], hoops: Default::default() }
    }

    /// The ring at the front of somebody's collar, wherever their neck has got to and however
    /// their head hangs over it.
    pub fn ring(&self, id: Id) -> Option<Vec3> {
        let d = self.dolls.get(&id)?;
        let rig = d.rig.bind();
        let a = rig.anim.as_ref()?;
        let r = a.shape.neck_r;
        Some(d.pos + Quat::from_rotation_y(d.yaw) * a.below_chin(Vec3::Y * NECK * r + things::collar_ring(r)) / 32.0)
    }
    /// The solid parts of a body, for a chain to lie against.
    pub fn limbs(&self, id: Id) -> Vec<Round> {
        let Some(d) = self.dolls.get(&id) else { return vec![] };
        let rig = d.rig.bind();
        rig.anim.as_ref().map_or_else(Vec::new, |a| rounds(a, d.pos, d.yaw, d.vel))
    }
    /// Everybody on whom something has been done that has not passed off yet, and where they are.
    pub fn troubled(&self) -> impl Iterator<Item = (Id, Vec3, Woe)> + '_ {
        self.dolls.iter().filter(|(_, d)| d.now.woe != Woe::default()).map(|(id, d)| (*id, d.pos, d.now.woe))
    }
    /// One of somebody's bones, from its own texels to the world: for whatever has stuck in it.
    pub fn bone(&self, id: Id, b: B) -> Option<Affine3A> {
        let d = self.dolls.get(&id)?;
        let rig = d.rig.bind();
        rig.anim.as_ref().map(|a| bone(a, b, d.pos, d.yaw))
    }
    pub fn bone_near(&self, id: Id, at: Vec3) -> Option<(B, Affine3A, Vec3)> {
        let d = self.dolls.get(&id)?;
        let rig = d.rig.bind();
        rig.anim.as_ref().map(|a| nearest_bone(a, d.pos, d.yaw, at))
    }
    /// The weapon in somebody's hands, from its own texels to the world.
    pub fn weapon_at(&self, id: Id) -> Option<(bloom_arms::Piece, Affine3A)> {
        let d = self.dolls.get(&id)?;
        Some((d.arm.piece()?, Affine3A::from_rotation_translation(Quat::from_rotation_y(d.yaw), d.pos) * d.arm.at))
    }
    /// Boxes round whatever solid furniture stands in a space.
    pub fn furniture(&self, store: &Arc<Store>, lo: Vec3, hi: Vec3) -> Vec<[f32; 6]> {
        let mut v = vec![];
        for cx in (lo.x.floor() as i32) >> 5..=(hi.x.floor() as i32) >> 5 {
            for cz in (lo.z.floor() as i32) >> 5..=(hi.z.floor() as i32) >> 5 {
                let Some(c) = store.col(cx, cz) else { continue };
                let Some(c) = c.try_read() else { continue };
                v.extend(c.props.iter().filter(|q| bloom_core::world::props::DEFS[q.kind as usize].solid).map(space::prop_box).filter(|b| b[0] < hi.x && b[3] > lo.x && b[1] < hi.y && b[4] > lo.y && b[2] < hi.z && b[5] > lo.z).take(24));
            }
        }
        v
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
    /// Which weapon somebody has in their hands, as far as anybody can see.
    pub fn weapon_of(&self, id: Id) -> Option<bloom_arms::Piece> {
        self.dolls.get(&id).and_then(|d| d.arm.piece())
    }
    /// Where the end of it is, and which way it looks; and where spent cases come out.
    pub fn muzzle(&self, id: Id) -> Option<(Vec3, Vec3, Vec3)> {
        let d = self.dolls.get(&id)?;
        d.arm.piece()?;
        let q = Quat::from_rotation_y(d.yaw);
        Some((d.pos + q * d.arm.muzzle, q * d.arm.way, d.pos + q * d.arm.eject))
    }
    /// The pairs of points between which sparks jump, on whatever hums in somebody's hands, and how loudly it hums.
    pub fn sparks(&self) -> impl Iterator<Item = (Id, Vec3, Vec3, f32)> + '_ {
        self.dolls.iter().filter(|(_, d)| !d.arm.prongs.is_empty()).filter_map(|(id, d)| {
            let c = d.now.arm.filter(|g| g.load > 0 && g.charge > 0.05)?.charge;
            let q = Quat::from_rotation_y(d.yaw);
            Some(d.arm.prongs.iter().map(move |p| (*id, d.pos + q * p[0], d.pos + q * p[1], c)))
        }).flatten()
    }
    pub fn strike(&mut self, id: Id, part: bloom_core::life::med::Part, dir: Vec3, force: f32, how: item::How) {
        if let Some(d) = self.dolls.get_mut(&id) {
            let yaw = d.yaw;
            let mut rig = d.rig.bind_mut();
            if let Some(a) = &mut rig.anim {
                let local = Quat::from_rotation_y(-yaw) * dir;
                // (current does not push)
                a.hit(part.bone(), local, (14.0 * force + 5.0) * if how == item::How::Shock { 0.4 } else { 1.0 });
                if force > 0.12 || matches!(how, item::How::Shock | item::How::Whip | item::How::Acid | item::How::Fire) {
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
        for id in std::mem::take(&mut self.sucked) {
            if let Some(d) = self.dolls.remove(&id) {
                self.going.push((d, 0.0));
            }
        }
        self.going.retain_mut(|(d, _)| {
            let back = here.contains(&d.now.id);
            if back {
                // out again before they were all the way in
                d.rig.queue_free();
            }
            !back
        });
        // and those who have come out again have a body waiting
        for p in &v {
            if let Some(mut d) = self.inside.remove(&p.id) {
                (d.was, d.now, d.pos, d.yaw) = (p.clone(), p.clone(), p.pos, p.yaw);
                d.at = self.clock;
                d.born = Some(0.0);
                d.rig.set_rotation(Vector3::new(0.0, p.yaw, 0.0));
                d.rig.set_visible(true);
                if let Some(a) = &mut d.rig.bind_mut().anim {
                    a.teleport();
                }
                self.dolls.insert(p.id, d);
            }
        }
        self.dolls.retain(|id, d| {
            let stay = here.contains(id);
            if !stay {
                d.rig.queue_free();
            }
            stay
        });
        let kept = &self.kept;
        self.ready.retain(|id, _| here.contains(id) || kept.contains(id));
        self.inside.retain(|id, d| {
            let stay = kept.contains(id);
            if !stay {
                d.rig.queue_free();
            }
            stay
        });
        self.latest = v;
    }

    /// Whoever is in a capsule hangs in it, turning a little, on a shelf far below the world
    /// where only the canister's own small camera looks.
    fn shelve(&mut self, dt: f32, parent: &mut Gd<Node3D>) {
        for id in self.kept.clone() {
            if self.inside.contains_key(&id) || self.going.iter().any(|g| g.0.now.id == id) {
                continue;
            }
            // put away with the world, and taken out again with it
            let Some((key, look, mesh)) = self.ready.remove(&id) else { continue };
            let mut rig = NpcRig::new_alloc();
            rig.bind_mut().dress_defaults();
            parent.add_child(&rig);
            let tall = mesh.shape.h / 32.0;
            rig.bind_mut().wear(*mesh, *look);
            let p = Puppet { id, tall, ..Default::default() };
            self.inside.insert(id, Doll { rig, key, was: p.clone(), at: self.clock, hands: Default::default(), arm: Default::default(), slung: Default::default(), lit: Lit::default(), stale: 0.0, owed: 0.0, beat: 0, pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, collar: None, born: None, now: p });
        }
        for (k, id) in self.kept.iter().enumerate() {
            let Some(d) = self.inside.get_mut(id) else { continue };
            let t = self.clock as f32 * 0.7 + (*id % 97) as f32;
            let at = SHELF + Vec3::new(0.0, -(k as f32) * SHELF_GAP, 0.0);
            let pos = at + Vec3::new((t * 0.6).sin() * 0.05, 0.10 * t.sin() - d.now.tall * 0.5, 0.0);
            for h in &mut d.hands {
                h.clear();
            }
            let arrived = (d.pos - pos).length() > 3.0;
            d.pos = pos;
            let mut rig = d.rig.bind_mut();
            if let Some(a) = &mut rig.anim {
                if arrived {
                    // their feet are still on the street, some way off
                    a.teleport();
                }
                let ground = |_: f32, _: f32, _: f32| (pos.y, Vec3::Y);
                a.update(dt, &Drive {
                    pos, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Swim, act: Act::None, rate: 0.55, tgt: None, gaze: None, mood: d.now.mood, signs: d.now.signs, talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.0, wind: Vec3::ZERO, hold: [0; 2], arm: None, view: None, reel: None, woe: Default::default(), make: None, ground: &ground,
                });
            }
            rig.light(Vector4::new(0.92, 0.97, 0.98, 0.0));
            rig.layers(16);
            rig.show(true);
            rig.cast_shadow(ShadowCastingSetting::OFF);
            drop(rig);
            d.rig.set_visible(true);
            d.rig.set_scale(Vector3::ONE);
            d.rig.set_position(conv::v3(pos));
            d.rig.set_rotation(Vector3::new(0.10 * (t * 0.9).sin(), (t * 0.45).sin() * 0.9 + std::f32::consts::PI, 0.16 * (t * 0.7).cos()));
        }
    }

    pub fn show(&mut self, dt: f32, cam: Vector3, look: Vector3, parent: &mut Gd<Node3D>, terrain: &Gd<BloomTerrain>, store: &Arc<Store>, yard: &crate::carts::Yard) {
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
                    self.dolls.insert(id, Doll { rig, key, was: p.clone(), at: self.clock, hands: Default::default(), arm: Default::default(), slung: Default::default(), lit: Lit::default(), stale: 0.0, owed: 0.0, beat: id % 5, pos: p.pos, yaw: p.yaw, vel: Vec3::ZERO, collar: None, born: None, now: p });
                }
            }
        }
        self.shelve(dt, parent);
        let mut r = Reader::new(store);
        let eye = conv::g3(look);
        if let Some(s) = &mut self.scene {
            s.talk = (s.talk - dt).max(0.0);
            s.act_t -= dt;
            if s.act_t <= 0.0 {
                s.act = Act::None;
            }
        }
        // drawn in: smaller, longer and faster, all the way to the hand
        let palm = self.palm;
        for (mut d, t) in std::mem::take(&mut self.going) {
            let t = t + dt;
            if t >= IN || !self.kept.contains(&d.now.id) {
                d.rig.set_visible(false);
                d.rig.set_scale(Vector3::ONE);
                d.born = None;
                if let Some(c) = d.collar.take() {
                    c.free();
                }
                self.inside.insert(d.now.id, d);
                continue;
            }
            let k = (t / IN).powi(2);
            let mid = d.pos + Vec3::Y * d.now.tall * 0.5;
            let at = mid.lerp(palm, k);
            let s = (1.0 - k).max(0.02);
            let wob = 1.0 + 0.25 * (t * 40.0).sin() * (1.0 - k);
            d.rig.set_scale(Vector3::new(s * wob, s * (1.0 + 0.9 * k), s * wob));
            d.rig.set_rotation(Vector3::new(0.0, d.yaw + k * 9.0, 0.0));
            d.rig.set_position(conv::v3(at - Vec3::Y * d.now.tall * 0.5 * s));
            self.going.push((d, t));
        }
        let shackled = std::mem::take(&mut self.shackled);
        for (id, d) in &mut self.dolls {
            if let Some(t) = &mut d.born {
                *t += dt;
                // out like a cork, and past the mark, and back
                let k = (*t / OUT).min(1.0);
                let s = 1.0 - (1.0 - k).powi(3) * (k * 13.0).cos();
                let w = 1.0 + (1.0 - k) * 0.35 * (k * 13.0).sin();
                d.rig.set_scale(Vector3::new((s * w).max(0.03), (s / w.max(0.4)).max(0.03), (s * w).max(0.03)));
                if k >= 1.0 {
                    d.born = None;
                    d.rig.set_scale(Vector3::ONE);
                }
            }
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
            // in a seat they are wherever the seat has got to, and lean with it
            let perch = d.now.ride.and_then(|(v, s)| yard.perch(v, s as usize));
            if let Some(p) = &perch {
                (pos, yaw) = (p.pos, p.yaw);
            }
            d.vel = d.vel.lerp((pos - d.pos) / dt.max(1e-3), 0.3).clamp_length_max(8.0);
            d.pos = pos;
            d.yaw = yaw;
            d.owed += dt;
            d.beat += 1;
            let to = pos - c;
            let dist = to.length();
            let behind = dist > 5.0 && to.dot(eye) < 0.0;
            let every = if *id == self.sitter { 1 } else if behind { 5 } else if dist < 15.0 { 1 } else if dist < 34.0 { 2 } else if dist < 60.0 { 3 } else { 5 };
            // the body follows every frame even when the joints do not
            match &perch {
                Some(p) => d.rig.set_transform(p.node),
                None => {
                    d.rig.set_position(conv::v3(pos));
                    d.rig.set_rotation(Vector3::new(0.0, yaw, 0.0));
                }
            }
            if d.beat % every != 0 {
                continue;
            }
            let p = part.as_ref().unwrap_or(&d.now);
            let step = std::mem::take(&mut d.owed);
            let cell = std::cell::RefCell::new(&mut r);
            let within = perch.as_ref().filter(|p| p.stance == Stance::Sit).map(|p| p.floor());
            let ground = |x: f32, z: f32, y: f32| within.unwrap_or_else(|| space::footing(&mut cell.borrow_mut(), x, y, z));
            let mut rig = d.rig.bind_mut();
            let mut fell = None;
            if let Some(a) = &mut rig.anim {
                a.update(
                    step,
                    &Drive {
                        pos, yaw,
                        vel: p.vel,
                        stance: match &perch { Some(q) if p.stance != Stance::Down => q.stance, _ => p.stance },
                        act: if perch.is_some() { Act::None } else { p.act },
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
                        hold: if p.arm.is_some() { [0; 2] } else { p.hold.map(grip_of) },
                        arm: p.arm.as_ref().filter(|_| perch.is_none()),
                        view: None,
                        reel: p.reel,
                        woe: p.woe,
                        make: p.make.as_ref(),
                        ground: &ground,
                    },
                );
                fell = a.footfall.filter(|_| within.is_none());
                if let Some(q) = perch.as_ref().filter(|_| p.stance != Stance::Down) {
                    q.hold(a);
                }
            }
            if let Some((_, v)) = fell.filter(|_| dist < 24.0) {
                self.steps.push((*id, pos, v, rig.anim.as_ref().map_or(0.0, |a| a.stamp())));
                if let Some(a) = rig.anim.as_ref() {
                    // whichever foot is the lower has just come down (unless it was a hand, or there is only one)
                    let feet = [-1.0f32, 1.0].map(|s| a.frames.pos(B::leg(s)[2]));
                    let f = a.put_down().unwrap_or(if feet[0].y < feet[1].y { feet[0] } else { feet[1] });
                    self.prints.push((pos + Quat::from_rotation_y(yaw) * f / 32.0, yaw, 0.115 * (p.tall / 1.7)));
                }
            }
            d.stale += step;
            if d.beat % if dist < 12.0 { 2 } else { 6 } == 0 || d.beat < 8 || *id == self.sitter {
                d.lit.feel(&mut cell.borrow_mut(), pos + Vec3::Y * (d.now.tall * 0.62).clamp(0.4, 1.3), std::mem::take(&mut d.stale), &self.air);
                // whoever sits for the small window is seen, even at the bottom of a mine
                let mut l = d.lit;
                if *id == self.sitter {
                    for (v, least) in l.cell.iter_mut().zip([0.80, 0.78, 0.76, 0.0]) {
                        *v = v.max(least);
                    }
                }
                rig.lit(&l);
            }
            let layer = if *id == self.sitter { 1 | 8 } else { 1 };
            rig.wash(crate::blaze::wash(&d.now.woe, d.now.reel.map(|r| Reel { t: r.t + (self.clock - d.at) as f32, ..r }).as_ref()));
            rig.layers(layer);
            rig.show(dist < 26.0);
            rig.cast_shadow(if dist < 40.0 { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
            // what is round the neck
            let iron = shackled.contains(id);
            if iron != d.collar.is_some() {
                if let Some(c) = d.collar.take() {
                    c.free();
                } else if let Some(r) = rig.anim.as_ref().map(|a| a.shape.neck_r) {
                    let mesh = self.hoops.entry((r * 100.0) as u32).or_insert_with(|| terrain.bind().quads(&things::collar(r))).clone();
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(&mesh);
                    rig.base_mut().add_child(&m);
                    d.collar = Some(m);
                }
            }
            if let (Some(c), Some(a)) = (&mut d.collar, rig.anim.as_ref()) {
                let at = a.frames.0[B::Neck.i()] * Affine3A::from_translation(Vec3::Y * NECK * a.shape.neck_r);
                c.set_transform(conv::xf(&at, 1.0 / 32.0));
                c.set_layer_mask(layer);
                conv::lit(c, &d.lit);
            }
            // what is in the hands
            let grips = rig.anim.as_ref().map(|a| [a.grip(false), a.grip(true)]);
            let shown = rig.anim.as_ref().and_then(|a| a.weapon()).filter(|_| dist < 90.0).cloned();
            let hung = [0, 1].map(|i| p.slung[i].filter(|_| dist < 45.0).and_then(|q| rig.anim.as_ref().map(|a| {
                let (b, at) = wield::stowed(&a.shape, &a.rest, &q.frame(), false);
                (q, Affine3A::from_scale(Vec3::splat(1.0 / 32.0)) * a.frames.0[b.i()] * at)
            })));
            drop(rig);
            let mut on = d.rig.clone().upcast::<Node3D>();
            d.arm.show(&mut on, shown.as_ref(), conv::cell(&d.lit), Vector2::new(1.0, 0.0), layer, false);
            d.arm.lit(&d.lit);
            for (i, h) in hung.into_iter().enumerate() {
                d.slung[i].rest(&mut on, h.map(|h| h.0), h.map_or(Affine3A::IDENTITY, |h| h.1), conv::cell(&d.lit), layer, false);
                d.slung[i].lit(&d.lit);
            }
            for s in 0..2 {
                let want = if dist < 45.0 && p.arm.is_none() { p.hold[s] } else { 0 };
                if let Some(g) = &grips {
                    d.hands[s].show(&mut d.rig, want as u32, &g[s], s == 1, terrain, &d.lit, Vector2::new(1.0, 0.0), layer);
                }
            }
        }
    }
}

/// The solid parts of a body, wherever it stands: two columns for each third of the trunk, the head, and then for the
/// left side and the right two for an arm and two for a leg; and what hangs from the hips.
pub fn rounds(a: &Animator, pos: Vec3, yaw: f32, vel: Vec3) -> Vec<Round> {
    let turn = Quat::from_rotation_y(yaw);
    let s = &a.shape;
    let at = |b: B| pos + turn * a.frames.pos(b) / 32.0;
    let mut v = Vec::with_capacity(32);
    let mut add = |x: Vec3, y: Vec3, r: f32| v.push(Round { a: x, b: y, r: r / 32.0, vel });
    // a trunk is wider than it is deep: two columns side by side, as thick as they really
    // are, and what they have on
    const WEAR: f32 = 0.9;
    let trunk = |lo: B, hi: B, rows: [f32; 3], drop: f32| {
        let (mut deep, mut wide) = (0.0f32, 0.0f32);
        for r in rows {
            let q = s.torso(r);
            (deep, wide) = (deep.max(q.hf.max(q.hb)), wide.max(q.hw));
        }
        let r = deep + WEAR;
        let side = turn * (a.frames.rot(lo) * Vec3::X) * (wide + WEAR - r).max(0.0) / 32.0;
        let (x, y) = (at(lo), at(hi));
        let y = y - (y - x).normalize_or_zero() * r * drop / 32.0;
        [(x - side, y - side, r), (x + side, y + side, r)]
    };
    for (lo, hi, rows, drop) in [(B::Pelvis, B::Spine, [12.0, 15.0, 18.0], 0.0), (B::Spine, B::Chest, [7.0, 9.5, 12.0], 0.0), (B::Chest, B::Neck, [1.5, 4.0, 6.0], 0.9)] {
        for (x, y, r) in trunk(lo, hi, rows, drop) {
            add(x, y, if a.has_trunk() { r } else { 0.0 });
        }
    }
    let head = at(B::Head);
    let up = turn * (a.frames.rot(B::Head) * Vec3::Y);
    add(head + up * 0.12, head + up * 0.26, s.head_w * 0.44);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let thick = |q: bloom_core::body::shape::Sec| q.hw.max(q.hf).max(q.hb) + 0.7;
        // (what is not there keeps its place in the list, and is no thicker than nothing)
        let (arm, leg) = (a.has_arm(i) as i32 as f32, a.has_leg(i) as i32 as f32);
        let [_, ua, fa, ha, ..] = B::arm(side);
        add(at(ua), at(fa), thick(s.arm(side, 4.0)) * arm);
        add(at(fa), at(ha), thick(s.arm(side, 13.0)) * arm);
        let [t, k, f, _] = B::leg(side);
        add(at(t), at(k), thick(s.leg(side, 6.0)) * leg);
        add(at(k), at(f), thick(s.leg(side, 17.0)) * leg);
    }
    if a.cloth.is_some() {
        // and cloth holds a chain off the legs beneath it
        for c in 0..COLS {
            let k = [1, 3, ROWS].map(|r| at(B::knot(c, r)));
            add(k[0], k[1], 1.0);
            add(k[1], k[2], 1.0);
        }
    }
    v
}
/// The bone each of the first fifteen of those goes by.
const ROUND_BONE: [B; 15] = [B::Pelvis, B::Pelvis, B::Spine, B::Spine, B::Chest, B::Chest, B::Head, B::UArmL, B::FArmL, B::ThighL, B::ShinL, B::UArmR, B::FArmR, B::ThighR, B::ShinR];
pub fn bone(a: &Animator, b: B, pos: Vec3, yaw: f32) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), pos) * Affine3A::from_scale(Vec3::splat(1.0 / 32.0)) * a.frames.0[b.i()]
}
/// The bone under a point of the world, where it is now, and where on the skin that point would be if it were on them.
pub fn nearest_bone(a: &Animator, pos: Vec3, yaw: f32, at: Vec3) -> (B, Affine3A, Vec3) {
    let mut best = (f32::MAX, B::Chest, at);
    for (q, b) in rounds(a, pos, yaw, Vec3::ZERO).iter().zip(ROUND_BONE) {
        if q.r <= 0.0 {
            continue;
        }
        let d = q.b - q.a;
        let mid = q.a + d * ((at - q.a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let off = at - mid;
        let far = off.length() - q.r;
        if far < best.0 {
            best = (far, b, mid + off.clamp_length_max(q.r * 0.8));
        }
    }
    (best.1, bone(a, best.1, pos, yaw), best.2)
}

/// Fit a thing to a grip: its working end along the thumb, its front along the fingers.
pub fn in_hand(grip: &Affine3A, id: u16, right: bool) -> Affine3A {
    let up = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    let hold = things::hold_at(id);
    // round things sit in front of the palm rather than inside it
    let fat = item::prop_of(id).map_or(0.6, |k| (bloom_core::world::props::DEFS[k as usize].size[0] * 0.32).min(3.0));
    let fat = if id == things::CHAIN_END { 0.0 } else { fat };
    let palm = Vec3::new(if right { -fat } else { fat }, 0.0, 0.0);
    // models are in texels already, but the mesh is in blocks
    *grip * Affine3A::from_translation(palm) * Affine3A::from_quat(up) * Affine3A::from_translation(Vec3::new(0.0, -hold, 0.0))
}
