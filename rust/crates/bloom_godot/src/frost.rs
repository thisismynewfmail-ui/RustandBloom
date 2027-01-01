//! One's breath, when it is cold enough to see it: a small cloud before every mouth each time somebody breathes out, and it hangs there for a second and a half. That is all there is to it; but there are those before whose mouths
//! there is none (`bloom_core/src/life/nest/tells.rs`), and whoever looks for it finds that out.

use crate::cast::Cast;
use crate::conv;
use bloom_core::life::person::Id;
use bloom_core::world::chunk::{Reader, Store};
use glam::Vec3;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{BoxMesh, MultiMesh, MultiMeshInstance3D};
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::Arc;

struct Puff { at: Vec3, vel: Vec3, age: f32, big: f32, turn: f32 }
#[derive(Default)]
pub struct Frost {
    puffs: Vec<Puff>,
    was: FxHashMap<Id, f32>,
    node: Option<(Gd<MultiMeshInstance3D>, Gd<MultiMesh>)>,
}
/// So many at once, how long each of them lasts, and from how far off one sees that somebody breathes, metres.
const MOST: usize = 160;
const LASTS: f32 = 1.5;
const FAR: f32 = 13.0;

impl Frost {
    /// `cold`: 0 as on any day .. 1 as cold as it gets.
    pub fn show(&mut self, dt: f32, eye: Vec3, cold: f32, wind: Vec3, cast: &Cast, on: &mut Gd<Node3D>, store: &Arc<Store>) {
        let much = ((cold - 0.42) / 0.3).clamp(0.0, 1.0);
        if much <= 0.0 && self.puffs.is_empty() {
            if let Some((n, _)) = &mut self.node { n.set_visible(false); }
            return;
        }
        if much > 0.0 && dt > 0.0 {
            let v = cast.mouths(eye, FAR);
            self.was.retain(|k, _| v.iter().any(|q| q.0 == *k));
            for (id, at, way, k) in v {
                let was = self.was.insert(id, k).unwrap_or(k);
                // (it comes as they breathe out, and not all at once)
                if was < k && k > -0.2 && k < 0.85 && ((k * 7.0) as i32) != ((was * 7.0) as i32) && self.puffs.len() < MOST {
                    let i = (id as f32 * 0.37 + k * 5.0).fract();
                    self.puffs.push(Puff { at, vel: way * (0.42 + 0.2 * i) + Vec3::Y * 0.06, age: 0.0, big: (0.030 + 0.014 * i) * (0.6 + 0.4 * much), turn: i * 6.3 });
                }
            }
        }
        for p in &mut self.puffs {
            p.age += dt;
            p.vel = p.vel * (-dt * 2.4).exp() + (wind * 0.10 + Vec3::Y * 0.05) * dt;
            p.at += p.vel * dt;
        }
        self.puffs.retain(|p| p.age < LASTS);
        let (node, mesh) = self.node.get_or_insert_with(|| {
            let mut m = MultiMesh::new_gd();
            m.set_transform_format(TransformFormat::TRANSFORM_3D);
            m.set_use_colors(true);
            m.set_mesh(&BoxMesh::new_gd());
            m.set_instance_count(MOST as i32);
            let mut n = MultiMeshInstance3D::new_alloc();
            n.set_multimesh(&m);
            n.set_material_override(&crate::kept::materials("frost", || vec![crate::world::shader("res://shaders/frost.gdshader")])[0]);
            n.set_cast_shadows_setting(godot::classes::geometry_instance_3d::ShadowCastingSetting::OFF);
            on.add_child(&n);
            (n, m)
        });
        node.set_visible(true);
        mesh.set_visible_instance_count(self.puffs.len().min(MOST) as i32);
        let mut r = Reader::new(store);
        for (i, p) in self.puffs.iter().take(MOST).enumerate() {
            let k = p.age / LASTS;
            let s = p.big * (1.0 + 3.4 * k.sqrt());
            let b = Basis::from_axis_angle(Vector3::UP, p.turn + k) * Basis::from_scale(Vector3::new(s, s, s));
            mesh.set_instance_transform(i as i32, Transform3D::new(b, conv::v3(p.at)));
            let l = r.light(p.at.x.floor() as i32, p.at.y.floor() as i32, p.at.z.floor() as i32);
            let f = |s: u32| (l >> s & 15) as f32 / 15.0;
            let lit = f(12).max(f(8)).max(f(4)).max(f(0));
            mesh.set_instance_color(i as i32, Color::from_rgba(0.35 + 0.65 * lit, 0.37 + 0.63 * lit, 0.42 + 0.58 * lit, 0.30 * (1.0 - k).powf(1.3) * (p.age / 0.12).min(1.0)));
        }
    }
}
