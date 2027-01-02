//! What has come off somebody who was born, as it falls and lies about (`bloom_core::life::bits`).
//!
//! It is made once, on a thread of its own, out of how they looked who still had it: the same sleeve, the same boot, whatever had been done to it, and the end where it was cut. From then on it is
//! one still mesh that is moved to where it is. Whoever has blood turned down in the settings does not see any of it.

use crate::conv;
use bloom_core::body::build::{PersonLook, PersonMesh};
use bloom_core::body::{folk, real};
use bloom_core::body::skeleton::B;
use bloom_core::life::bits::Bit;
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::lit::{Air, Lit};
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, Quat, Vec3};
use godot::classes::{ArrayMesh, MeshInstance3D};
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::Arc;

/// One of them, as the last step left it.
#[derive(Clone)]
pub struct Lies {
    pub id: u32,
    pub cut: B,
    pub look: Arc<PersonLook>,
    pub at: Vec3,
    pub turn: Quat,
}
impl From<&Bit> for Lies {
    fn from(b: &Bit) -> Lies {
        Lies { id: b.id, cut: b.cut, look: b.look.clone(), at: b.fall.at, turn: b.fall.turn }
    }
}

struct One {
    node: Option<Gd<MeshInstance3D>>,
    /// whose it is, and what of them
    of: (Arc<PersonLook>, B),
    was: (Vec3, Quat),
    now: (Vec3, Quat),
    /// seconds since `now` was heard of
    t: f32,
    lit: Lit,
}

type Job = (u32, Arc<PersonLook>, B);
type Done = (u32, Option<Box<PersonMesh>>);

pub struct Strewn {
    jobs: Sender<Job>,
    done: Receiver<Done>,
    all: FxHashMap<u32, One>,
    /// is any of it to be seen?
    pub shown: bool,
    /// in which of the two modes it has been made (`bloom_core::body::real`)
    real: bool,
}
impl Default for Strewn {
    fn default() -> Strewn {
        let (jobs, rx) = unbounded::<Job>();
        let (tx, done) = unbounded::<Done>();
        bloom_core::crew::run("tailor", move || {
            while let Ok((id, look, cut)) = rx.recv() {
                if tx.send((id, folk::piece(&look, cut).map(Box::new))).is_err() { return; }
            }
        });
        Strewn { jobs, done, all: Default::default(), shown: true, real: real::on() }
    }
}

impl Strewn {
    pub fn hear(&mut self, v: Vec<Lies>) {
        self.all.retain(|id, o| {
            let stay = v.iter().any(|l| l.id == *id);
            if !stay { if let Some(mut n) = o.node.take() { n.queue_free(); } }
            stay
        });
        for l in v {
            let to = (l.at, l.turn);
            match self.all.get_mut(&l.id) {
                Some(o) => (o.was, o.now, o.t) = (o.now, to, 0.0),
                None => {
                    let _ = self.jobs.send((l.id, l.look.clone(), l.cut));
                    self.all.insert(l.id, One { node: None, of: (l.look, l.cut), was: to, now: to, t: 0.0, lit: Lit::default() });
                }
            }
        }
    }
    pub fn show(&mut self, dt: f32, parent: &mut Gd<Node3D>, store: &Arc<Store>, air: &Air) {
        if self.real != real::on() {
            self.real = real::on();
            for (id, o) in &self.all { let _ = self.jobs.send((*id, o.of.0.clone(), o.of.1)); }
        }
        while let Ok((id, mesh)) = self.done.try_recv() {
            let (Some(o), Some(p)) = (self.all.get_mut(&id), mesh) else { continue };
            let mut m = ArrayMesh::new_gd();
            let real = p.shape.born.as_ref().and_then(|b| b.real.as_ref());
            match real { Some(r) => conv::add_inked(&mut m, &p.body, &r.ink[0], false), None => conv::add_still(&mut m, &p.body) };
            let mut n = MeshInstance3D::new_alloc();
            n.set_mesh(&m);
            if real.is_some() {
                n.set_surface_override_material(0, &crate::rig::real_body(&conv::texture(&p.atlas, true)));
            } else if let Some(skin) = crate::rig::skins().first() {
                let mut skin = skin.duplicate_resource();
                skin.set_shader_parameter("atlas", &conv::texture(&p.atlas, true).to_variant());
                n.set_surface_override_material(0, &skin);
            }
            parent.add_child(&n);
            if let Some(mut was) = o.node.replace(n) { was.queue_free(); }
        }
        if self.all.is_empty() { return; }
        let mut r = Reader::new(store);
        for o in self.all.values_mut() {
            o.t += dt;
            let Some(n) = &mut o.node else { continue };
            n.set_visible(self.shown);
            // (the world goes on twenty times a second, and the picture rather oftener)
            let k = (o.t / crate::sim::STEP).clamp(0.0, 1.0);
            let (at, turn) = (o.was.0.lerp(o.now.0, k), o.was.1.slerp(o.now.1, k));
            n.set_transform(conv::xf(&Affine3A::from_rotation_translation(turn, at), 1.0));
            o.lit.feel(&mut r, at + Vec3::Y * 0.15, dt, air);
            conv::lit(n, &o.lit);
        }
    }
}
