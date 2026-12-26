//! What a vehicle lets out and what it throws up: exhaust, steam, smoke from under the bonnet,
//! burnt rubber, dust, spray and powder snow. Square puffs like those over the chimneys, except
//! that each stays where it was let go of, and the vehicle drives on without it.

use crate::conv;
use bloom_core::rng::Rng;
use glam::Vec3;
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{BoxMesh, MultiMesh, MultiMeshInstance3D};
use godot::prelude::*;

/// As many as there ever are at once.
const MOST: usize = 320;

/// One kind of puff.
#[derive(Clone, Copy)]
pub struct Sort {
    pub tone: [f32; 3],
    /// how thick, how long, how big at first and at last, metres
    pub a: f32,
    pub secs: f32,
    pub from: f32,
    pub to: f32,
    /// upwards, metres a second; and how much of the wind it takes
    pub rise: f32,
    pub drift: f32,
}
pub const EXHAUST: Sort = Sort { tone: [0.62, 0.62, 0.64], a: 0.20, secs: 0.9, from: 0.07, to: 0.34, rise: 0.35, drift: 0.5 };
pub const STEAM: Sort = Sort { tone: [0.90, 0.90, 0.92], a: 0.62, secs: 2.6, from: 0.18, to: 1.15, rise: 1.7, drift: 0.7 };
pub const SMOKE: Sort = Sort { tone: [0.14, 0.13, 0.13], a: 0.60, secs: 2.8, from: 0.16, to: 1.10, rise: 1.3, drift: 0.7 };
pub const RUBBER: Sort = Sort { tone: [0.78, 0.78, 0.80], a: 0.42, secs: 1.3, from: 0.18, to: 1.00, rise: 0.45, drift: 0.4 };
pub const DUST: Sort = Sort { tone: [0.5, 0.42, 0.32], a: 0.40, secs: 1.6, from: 0.16, to: 1.05, rise: 0.35, drift: 0.5 };
pub const SPRAY: Sort = Sort { tone: [0.72, 0.77, 0.82], a: 0.26, secs: 0.55, from: 0.10, to: 0.50, rise: 0.9, drift: 0.2 };

struct Puff {
    at: Vec3,
    vel: Vec3,
    t: f32,
    s: Sort,
    seed: f32,
}

pub struct Fumes {
    v: Vec<Puff>,
    r: Rng,
    node: Option<(Gd<MultiMeshInstance3D>, Gd<MultiMesh>)>,
}
impl Default for Fumes {
    fn default() -> Fumes {
        Fumes { v: vec![], r: Rng::new(0xF0_4E5), node: None }
    }
}

impl Fumes {
    /// Let one go. `vel` is what it carries with it.
    pub fn puff(&mut self, s: Sort, at: Vec3, vel: Vec3) {
        if self.v.len() >= MOST {
            // the oldest of them has thinned out anyway
            let k = (0..self.v.len()).max_by(|a, b| (self.v[*a].t / self.v[*a].s.secs).total_cmp(&(self.v[*b].t / self.v[*b].s.secs))).unwrap_or(0);
            self.v.swap_remove(k);
        }
        let mut j = |k: f32| self.r.range(-k, k);
        let at = at + Vec3::new(j(0.07), j(0.05), j(0.07));
        let vel = vel + Vec3::new(j(0.25), j(0.15), j(0.25));
        let seed = self.r.f32();
        self.v.push(Puff { at, vel, t: 0.0, s, seed });
    }

    pub fn show(&mut self, dt: f32, wind: Vec3, parent: &mut Gd<Node3D>) {
        if self.v.is_empty() && self.node.is_none() {
            return;
        }
        if self.node.is_none() {
            let mut mm = MultiMesh::new_gd();
            mm.set_transform_format(TransformFormat::TRANSFORM_3D);
            mm.set_use_colors(true);
            mm.set_instance_count(MOST as i32);
            let mut b = BoxMesh::new_gd();
            b.set_size(Vector3::ONE);
            mm.set_mesh(&b);
            let mat = crate::world::shader("res://shaders/fumes.gdshader");
            let mut n = MultiMeshInstance3D::new_alloc();
            n.set_multimesh(&mm);
            n.set_material_override(&mat);
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            n.set_custom_aabb(Aabb { position: Vector3::new(-1e5, -1e3, -1e5), size: Vector3::new(2e5, 3e3, 2e5) });
            parent.add_child(&n);
            self.node = Some((n, mm));
        }
        for p in &mut self.v {
            p.t += dt;
            // the air takes hold of it
            let k = 1.0 - (-dt * 2.4).exp();
            let to = wind * p.s.drift * 0.35 + Vec3::Y * p.s.rise;
            p.vel += (to - p.vel) * k;
            p.at += p.vel * dt;
        }
        self.v.retain(|p| p.t < p.s.secs);
        let Some((_, mm)) = &mut self.node else { return };
        for (i, p) in self.v.iter().enumerate() {
            let k = p.t / p.s.secs;
            let size = p.s.from + (p.s.to - p.s.from) * k.powf(0.7);
            let turn = p.seed * 6.28 + k * (1.0 + p.seed * 2.0);
            let b = Basis::from_euler(EulerOrder::YXZ, Vector3::new(turn * 0.6, turn, turn * 0.3)).scaled(Vector3::ONE * size * (0.8 + 0.4 * p.seed));
            mm.set_instance_transform(i as i32, Transform3D::new(b, conv::v3(p.at)));
            let [r, g, b] = p.s.tone.map(|c| c * (0.9 + 0.2 * p.seed));
            mm.set_instance_color(i as i32, Color::from_rgba(r, g, b, p.s.a * (k * 9.0).min(1.0) * (1.0 - k).powf(1.4)));
        }
        mm.set_visible_instance_count(self.v.len() as i32);
    }
}
