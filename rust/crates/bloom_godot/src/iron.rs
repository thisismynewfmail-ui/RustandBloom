//! Collars and chains as they are drawn, and the noise they make.
//!
//! Who is on a chain and how far they can get is the simulation's business (`life::leash`).
//! Here every link is swung, once a frame, between the hand that holds it and the ring on
//! the collar (`anim::links`), against the walls, the furniture and the bodies near by.

use crate::cast::Cast;
use crate::conv;
use bloom_core::anim::links::{ring, Links, Round};
use bloom_core::life::leash::{Tether, LONG};
use bloom_core::life::person::Id;
use bloom_core::life::space::Solid;
use bloom_core::world::chunk::{Reader, Store};
use glam::Vec3;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{ArrayMesh, MultiMesh, MultiMeshInstance3D, ShaderMaterial};
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::Arc;

struct Chained {
    links: Links,
    /// what is gathered in hangs in loops from the fist
    coil: Vec<Links>,
    /// how much of it hangs between the two of them
    shown: f32,
    node: Gd<MultiMeshInstance3D>,
    mesh: Gd<MultiMesh>,
    hush: f32,
    was: f32,
}

#[derive(Default)]
pub struct Iron {
    ring: Option<Gd<ArrayMesh>>,
    all: FxHashMap<Id, Chained>,
    solid: Solid,
    /// sounds since last asked: which, where, how loud
    pub noise: Vec<(&'static str, Vec3, f32)>,
}

/// One link as a mesh.
fn forge() -> Gd<ArrayMesh> {
    let (p, n, t) = ring(6, 4);
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    let v3 = |v: &[Vec3]| PackedVector3Array::from(v.iter().map(|p| conv::v3(*p)).collect::<Vec<_>>());
    a.set(ArrayType::VERTEX.ord() as usize, &v3(&p).to_variant());
    a.set(ArrayType::NORMAL.ord() as usize, &v3(&n).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(t).to_variant());
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a.upcast_any_array());
    let mat = crate::kept::materials("iron", || {
        let mut m = ShaderMaterial::new_gd();
        if let Some(s) = godot::classes::ResourceLoader::singleton().load("res://shaders/iron.gdshader").and_then(|r| r.try_cast::<godot::classes::Shader>().ok()) {
            m.set_shader(&s);
        }
        vec![m]
    });
    m.surface_set_material(0, &mat[0]);
    m
}

impl Iron {
    /// `hand` is where the player's fist is seen to be.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, dt: f32, tethers: &[Tether], hand: Vec3, you: Round, cast: &Cast, parent: &mut Gd<Node3D>, store: &Arc<Store>, wind: Vec3) {
        self.all.retain(|id, c| {
            let stay = tethers.iter().any(|t| t.who == *id);
            if !stay {
                c.node.queue_free();
            }
            stay
        });
        for t in tethers {
            let Some(neck) = cast.ring(t.who) else { continue };
            let a = if t.held { hand } else { t.end };
            let ring = self.ring.get_or_insert_with(forge).clone();
            let c = self.all.entry(t.who).or_insert_with(|| {
                let mut mesh = MultiMesh::new_gd();
                mesh.set_transform_format(TransformFormat::TRANSFORM_3D);
                mesh.set_use_custom_data(true);
                mesh.set_mesh(&ring);
                mesh.set_instance_count(((LONG / bloom_core::anim::links::PITCH) as i32 + 4) * 2);
                let mut node = MultiMeshInstance3D::new_alloc();
                node.set_multimesh(&mesh);
                parent.add_child(&node);
                Chained { links: Links::new(neck, a, t.out), coil: vec![], shown: t.out, node, mesh, hush: 0.0, was: 0.0 }
            });
            // whoever holds a chain keeps it off the ground: slack is gathered in, hand over
            // hand, and runs out again as fast as somebody walks away with it
            let want = if t.held { ((neck - a).length() * 1.06 + 0.24).min(t.out) } else { LONG };
            c.shown += (want - c.shown).clamp(-1.5 * dt, 9.0 * dt);
            // everything solid within a stride of it
            let (mut lo, mut hi) = (a.min(neck), a.max(neck));
            for p in &c.links.p {
                (lo, hi) = (lo.min(*p), hi.max(*p));
            }
            let mut r = Reader::new(store);
            let (lo, hi) = (lo - 0.35, hi + 0.35);
            if (hi - lo).max_element() < 9.0 {
                self.solid.gather(&mut r, None, lo, hi);
                for q in cast.furniture(store, lo, hi) {
                    self.solid.b.push(q);
                }
            } else {
                self.solid.b.clear();
            }
            let mut rounds = cast.limbs(t.who);
            for (at, id) in cast.near((a + neck) * 0.5, 3.2) {
                if id != t.who {
                    rounds.push(Round { a: at + Vec3::Y * 0.1, b: at + Vec3::Y * 1.25, r: 0.17, vel: Vec3::ZERO });
                }
            }
            if t.held {
                rounds.push(you);
            }
            // the end in the fist is held; a loose one lies where it lies
            c.links.step(dt, neck, t.held.then_some(a), c.shown, &self.solid.b, &rounds, wind);
            let spare = LONG - c.shown;
            let mut poses = c.links.poses();
            let loops = if t.held && spare > 0.18 { (spare / 0.8).ceil() as usize } else { 0 };
            c.coil.truncate(loops);
            while c.coil.len() < loops {
                c.coil.push(Links::new(a, a, 0.2));
            }
            for (i, l) in c.coil.iter_mut().enumerate() {
                let side = Vec3::new(0.018, 0.0, 0.03) * (i as f32 - loops as f32 * 0.5);
                l.step(dt, a + side, Some(a + side + Vec3::new(0.035, 0.0, 0.02)), spare / loops as f32, &self.solid.b, &[you], wind);
                poses.extend(l.poses());
            }
            let n = poses.len().min(c.mesh.get_instance_count() as usize);
            c.mesh.set_visible_instance_count(n as i32);
            let mut lit = Color::from_rgba(0.0, 0.0, 0.0, 1.0);
            for (i, (p, q)) in poses.into_iter().take(n).enumerate() {
                c.mesh.set_instance_transform(i as i32, Transform3D::new(Basis::from_quaternion(Quaternion::new(q.x, q.y, q.z, q.w)), conv::v3(p)));
                if i % 6 == 0 {
                    let l = r.light(p.x.floor() as i32, (p.y + 0.1).floor() as i32, p.z.floor() as i32);
                    let f = |s: u32| (l >> s & 15) as f32 / 15.0;
                    lit = Color::from_rgba(f(8), f(4), f(0), f(12));
                }
                c.mesh.set_instance_custom_data(i as i32, lit);
            }
            // a rattle now and then rather than a noise every frame
            c.hush -= dt;
            let k = c.links.rattle() + c.coil.iter_mut().map(|l| l.rattle()).sum::<f32>() * 0.4;
            c.was = (c.was * (-dt * 7.0).exp()).max(k * 6.0);
            if c.hush <= 0.0 && c.was > 0.05 {
                let mid = c.links.p[c.links.p.len() / 2];
                self.noise.push(("chain", mid, (c.was * 0.9).min(0.8)));
                c.hush = 0.11 + 0.10 * (1.0 - c.was.min(1.0));
                c.was *= 0.4;
            }
        }
    }
}
