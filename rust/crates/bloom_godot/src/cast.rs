//! The visible cast: one doll for each person on stage.
//!
//! Bodies are modelled and painted on worker threads; the main thread only uploads
//! them, a few at a time, and poses them.

use crate::conv;
use crate::rig::NpcRig;
use crate::terrain::BloomTerrain;
use bloom_core::anim::Drive;
use bloom_core::body::build::{self, PersonLook, PersonMesh};
use bloom_core::life::item::{self, What};
use bloom_core::life::person::Id;
use bloom_core::life::space;
use bloom_core::life::stage::Puppet;
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::things;
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, Quat, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::{ArrayMesh, MeshInstance3D};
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
    hands: [(u16, Option<Gd<MeshInstance3D>>); 2],
    owed: f32,
    beat: u32,
    pub pos: Vec3,
    yaw: f32,
}

pub struct Cast {
    dolls: FxHashMap<Id, Doll>,
    jobs: Sender<Job>,
    done: Receiver<Done>,
    ready: FxHashMap<Id, (u64, Box<PersonLook>, Box<PersonMesh>)>,
    items: FxHashMap<(u16, u8), Gd<ArrayMesh>>,
    latest: Vec<Puppet>,
    clock: f64,
    pub wind: Vec3,
    /// footfalls since last asked: where, and how hard
    pub steps: Vec<(Id, Vec3, f32)>,
}

impl Cast {
    pub fn new() -> Cast {
        let (jobs, rx) = unbounded::<Job>();
        let (tx, done) = unbounded::<Done>();
        for _ in 0..2 {
            let (rx, tx) = (rx.clone(), tx.clone());
            std::thread::spawn(move || {
                while let Ok((id, key, look)) = rx.recv() {
                    let m = build::build(&look);
                    if tx.send((id, key, look, Box::new(m))).is_err() {
                        return;
                    }
                }
            });
        }
        Cast { dolls: Default::default(), jobs, done, ready: Default::default(), items: Default::default(), latest: vec![], clock: 0.0, wind: Vec3::ZERO, steps: vec![] }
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
                    self.dolls.insert(id, Doll { rig, key, was: p.clone(), at: self.clock, hands: [(0, None), (0, None)], owed: 0.0, beat: id % 5, pos: p.pos, yaw: p.yaw, now: p });
                }
            }
        }
        let mut r = Reader::new(store);
        let eye = conv::g3(look);
        for (id, d) in &mut self.dolls {
            let k = (((self.clock - d.at) / 0.05) as f32).clamp(0.0, 1.25);
            let pos = d.was.pos.lerp(d.now.pos, k);
            let turn = bloom_core::life::live::wrap(d.now.yaw - d.was.yaw);
            let yaw = d.was.yaw + turn * k.min(1.0);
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
            let p = &d.now;
            let step = std::mem::take(&mut d.owed).min(0.25);
            let cell = std::cell::RefCell::new(&mut r);
            let ground = |x: f32, z: f32, y: f32| space::footing(&mut cell.borrow_mut(), x, y, z);
            let two = |i: u16| matches!(item::def(i).kind, What::Weapon(a) if a.two);
            let grip = |i: u16| if i == 0 { 0 } else if two(i) { 2 } else { 1 };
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
                        hold: [grip(p.hold[0]), grip(p.hold[1])],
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
                rig.light([q(8), q(4), q(0)], q(12));
            }
            rig.show(dist < 26.0);
            rig.cast_shadow(if dist < 40.0 { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
            // what is in the hands
            let grips = rig.anim.as_ref().map(|a| [a.grip(false), a.grip(true)]);
            drop(rig);
            for s in 0..2 {
                let want = if dist < 45.0 { p.hold[s] } else { 0 };
                if d.hands[s].0 != want {
                    if let Some(mut m) = d.hands[s].1.take() {
                        m.queue_free();
                    }
                    d.hands[s].0 = want;
                    if want != 0 {
                        let mesh = self.items.entry((want, 0)).or_insert_with(|| terrain.bind().quads(&things::model(want, 1, 2))).clone();
                        let mut m = MeshInstance3D::new_alloc();
                        m.set_mesh(&mesh);
                        d.rig.add_child(&m);
                        d.hands[s].1 = Some(m);
                    }
                }
                if let (Some(m), Some(g)) = (&mut d.hands[s].1, &grips) {
                    m.set_transform(conv::xf(&in_hand(&g[s], want, s == 1), 1.0 / 32.0));
                }
            }
        }
    }
}

/// Fit a thing to a grip: its working end along the thumb, its front along the fingers.
fn in_hand(grip: &Affine3A, id: u16, right: bool) -> Affine3A {
    let up = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    let hold = things::hold_at(id);
    // round things sit in front of the palm rather than inside it
    let fat = item::prop_of(id).map_or(0.6, |k| (bloom_core::world::props::DEFS[k as usize].size[0] * 0.32).min(3.0));
    let palm = Vec3::new(if right { -fat } else { fat }, 0.0, 0.0);
    // models are in texels already, but the mesh is in blocks
    *grip * Affine3A::from_translation(palm) * Affine3A::from_quat(up) * Affine3A::from_translation(Vec3::new(0.0, -hold, 0.0))
}
