//! What moves by itself: pendulums, wheels, hands of clocks, steam, fish, whatever breathes.
//!
//! Furniture is built into the ground it stands on (`mesh.rs`), and that is not built again for a
//! pendulum. The loose parts of a piece are left out of it, and drawn here, a node to a part, for
//! as long as somebody is near enough to miss them (`props::moves_until`). Where a part is at any
//! moment is worked out in the core (`Motion::pose`).

use crate::conv;
use crate::terrain::BloomTerrain;
use bloom_core::life::live::{wrap, yaw_of};
use bloom_core::world::chunk::{Store, HEIGHT};
use bloom_core::world::props::{self, Motion, Now, Prop};
use glam::{Quat, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::MeshInstance3D;
use godot::prelude::*;
use rustc_hash::FxHashMap;

/// Pieces that may be going at once; the nearest, for their size.
const MOST: usize = 110;
/// New ones made ready in a frame: each is a mesh or three.
const FRESH: usize = 3;

struct Loose {
    node: Gd<MeshInstance3D>,
    how: Motion,
    /// from the point it hangs from to its own, texels
    base: Vec3,
    /// how far it has turned to look at somebody
    eyed: f32,
    /// no point in telling the engine what it knows
    shown: bool,
}

struct Going {
    root: Gd<Node3D>,
    parts: Vec<Loose>,
    is: (u16, f32, [f32; 3]),
    light: u16,
    pos: Vec3,
    yaw: f32,
    /// its own time, so that no two clocks tick together
    late: f32,
    wanted: bool,
}

#[derive(Default)]
pub struct Quick {
    going: FxHashMap<u32, Going>,
    due: Vec<Prop>,
    look: f32,
    t: f32,
    /// see `BloomTerrain::glass`
    pub zoom: f32,
}

fn four(l: u16) -> [f32; 4] {
    [(l >> 8 & 15) as f32, (l >> 4 & 15) as f32, (l & 15) as f32, (l >> 12) as f32]
}
fn light_at(store: &Store, q: Vec3) -> u16 {
    let c = (q + Vec3::Y * 0.3).floor().as_ivec3();
    store.light(c.x, c.y, c.z)
}

impl Quick {
    /// How many pieces are moving, and in how many parts: for the overlay.
    pub fn count(&self) -> (usize, usize) {
        (self.going.len(), self.going.values().map(|g| g.parts.len()).sum())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, dt: f32, cam: Vec3, facing: Vec3, hour: f32, wind: Vec3, parent: &mut Gd<Node3D>, terrain: &Gd<BloomTerrain>, store: &Store) {
        self.t += dt;
        self.look -= dt;
        if self.look <= 0.0 {
            self.look = 0.35;
            self.survey(cam, store, terrain.bind().lidless);
        }
        for _ in 0..FRESH {
            let Some(q) = self.due.pop() else { break };
            self.make(&q, parent, terrain, store);
        }
        let ahead = facing.normalize_or(Vec3::NEG_Z);
        for g in self.going.values_mut() {
            let d = g.pos - cam;
            // nobody sees what goes on behind them
            if d.length() > 6.0 && d.dot(ahead) < -1.0 {
                continue;
            }
            let now = Now { t: self.t + g.late, hour, wind: if wind.length() > 0.1 { wrap(yaw_of(wind) + std::f32::consts::FRAC_PI_2 - g.yaw) } else { 0.0 } };
            for p in &mut g.parts {
                let pose = if let Motion::Watch { by, slow } = p.how {
                    // round to whoever it is, not all at once, and never quite far enough
                    let want = wrap(yaw_of(cam - g.pos) - g.yaw).clamp(-by.to_radians(), by.to_radians());
                    let step = slow.to_radians() * dt;
                    p.eyed += (want - p.eyed).clamp(-step, step);
                    Some((Vec3::ZERO, Quat::from_rotation_y(p.eyed), 1.0))
                } else {
                    p.how.pose(&now)
                };
                let on = pose.is_some_and(|v| v.2 > 0.02);
                if on != p.shown {
                    p.shown = on;
                    p.node.set_visible(on);
                }
                if let (true, Some((o, q, s))) = (on, pose) {
                    p.node.set_transform(Transform3D::new(Basis::from_quaternion(Quaternion::new(q.x, q.y, q.z, q.w)).scaled(Vector3::splat(s)), conv::v3((p.base + o) / 32.0)));
                }
            }
        }
    }

    /// Who is near enough, and has anything changed about them? `lidless`: the roofs are off, and one sees into everything.
    fn survey(&mut self, cam: Vec3, store: &Store, lidless: bool) {
        let mut v: Vec<(f32, Prop)> = vec![];
        let r = 130.0;
        for cx in ((cam.x - r) as i32) >> 5..=((cam.x + r) as i32) >> 5 {
            for cz in ((cam.z - r) as i32) >> 5..=((cam.z + r) as i32) >> 5 {
                let Some(c) = store.col(cx, cz) else { continue };
                let c = c.read();
                // (what has joints is a machine, and drawn as one: `mills.rs`)
                for q in c.props.iter().filter(|q| props::lively(q.kind) && bloom_core::world::rig::of(q.kind).is_none()) {
                    // (what is small, or stands under a roof, is not drawn from farther off than that: no washing without its line)
                    let (d, p) = (q.def(), q.pos.map(|v| v.floor() as i32));
                    let small = d.carry || d.size.iter().all(|v| *v < 27.0) || c.light_at(p[0] & 31, p[1].clamp(0, HEIGHT - 1), p[2] & 31) >> 12 < 15;
                    let until = props::moves_until(q.kind).min(if small && !lidless { crate::terrain::SMALL * self.zoom.max(1.0) - 8.0 } else { f32::MAX });
                    let k = (Vec3::from(q.pos) - cam).length() / until;
                    if k < 1.0 {
                        v.push((k, q.clone()));
                    }
                }
            }
        }
        if v.len() > MOST {
            v.select_nth_unstable_by(MOST, |a, b| a.0.total_cmp(&b.0));
            v.truncate(MOST);
        }
        self.going.values_mut().for_each(|g| g.wanted = false);
        self.due.clear();
        for (_, q) in v {
            let light = light_at(store, q.pos.into());
            match self.going.get_mut(&q.id) {
                Some(g) if g.is == (q.kind, q.fill, q.pos) && g.light == light => g.wanted = true,
                Some(g) => {
                    // (it stays as it was until the new one is ready)
                    g.wanted = true;
                    self.due.push(q);
                }
                None => self.due.push(q),
            }
        }
        self.due.sort_by(|a, b| (Vec3::from(b.pos) - cam).length().total_cmp(&(Vec3::from(a.pos) - cam).length()));
        self.going.retain(|_, g| {
            if !g.wanted {
                g.root.queue_free();
            }
            g.wanted
        });
    }

    fn make(&mut self, q: &Prop, parent: &mut Gd<Node3D>, terrain: &Gd<BloomTerrain>, store: &Store) {
        if let Some(g) = self.going.remove(&q.id) {
            g.root.free();
        }
        let light = light_at(store, q.pos.into());
        let mut root = Node3D::new_alloc();
        root.set_position(conv::v3(q.pos.into()));
        root.set_rotation(Vector3::new(0.0, q.yaw, 0.0));
        let list = props::quick(q.kind, q.culture, q.tier, q.seed, q.fill);
        let mut parts: Vec<Loose> = Vec::with_capacity(list.len());
        for (p, quads) in &list {
            let mut node = MeshInstance3D::new_alloc();
            if !quads.is_empty() {
                node.set_mesh(&terrain.bind().quads_by(quads, four(light)));
            }
            // (the shader for loose things asks what holds them for their light, not their corners)
            node.set_instance_shader_parameter("cell_light", &{ let l = four(light).map(|v| v / 15.0); Vector4::new(l[0], l[1], l[2], l[3]) }.to_variant());
            node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            let (on, base) = match p.on { Some(i) => (Some(i as usize), p.at - list[i as usize].0.at), None => (None, p.at) };
            node.set_position(conv::v3(base / 32.0));
            match on.and_then(|i| parts.get(i)) {
                Some(o) => o.node.clone().add_child(&node),
                None => root.add_child(&node),
            }
            parts.push(Loose { node, how: p.how, base, eyed: 0.0, shown: true });
        }
        parent.add_child(&root);
        self.going.insert(q.id, Going { root, parts, is: (q.kind, q.fill, q.pos), light, pos: q.pos.into(), yaw: q.yaw, late: q.seed as f32 % 97.0, wanted: true });
    }
}
