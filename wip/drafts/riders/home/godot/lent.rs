//! A limb that is somebody's, where a machine has it and bends it.
//!
//! What hangs on a rack or lies on a table is one still shape (`parts.rs`). Whoever stands at home with somebody goes on using her own arm: it draws a bolt, pulls a rope, turns a knob, and how it is bent the machine
//! says, in four degrees (`bloom_mill::station::fixture`). So here it is one skin on five joints: upper arm, forearm, hand, fingers, thumb (`bloom_core::droid::wrought::Joints`). It begins where the machine has it, and
//! goes along -y from there. It is cut out on a thread of its own, and until that is done there is nothing to be seen of it.

use crate::conv;
use bloom_core::body::mesh::Surf;
use bloom_core::body::skeleton::NB;
use bloom_core::color::Canvas;
use bloom_core::droid::wrought::{self, Joints, Share};
use bloom_core::droid::{Limb, Lump};
use bloom_core::world::parts;
use crossbeam_channel::{bounded, Receiver};
use glam::Affine3A;
use godot::classes::{ArrayMesh, MeshInstance3D, RenderingServer};
use godot::prelude::*;

/// As it has been cut out, straight, and not hung in the world yet.
struct Straight {
    body: Surf,
    sheet: Canvas,
    joints: Joints,
}
impl Straight {
    fn of(l: &Limb, share: Share) -> Straight {
        let (mut body, atlas, joints) = wrought::straight(l, share);
        let sheet = parts::cropped(&atlas, &mut body).unwrap_or(atlas);
        Straight { body, sheet, joints }
    }
}
struct Hung {
    node: Gd<MeshInstance3D>,
    skel: Rid,
    joints: Joints,
}
impl Drop for Hung {
    fn drop(&mut self) {
        if self.node.is_instance_valid() { self.node.queue_free(); }
        RenderingServer::singleton().free_rid(self.skel);
    }
}
impl Hung {
    fn on(q: Straight, on: &mut Gd<Node3D>) -> Hung {
        let mut mesh = ArrayMesh::new_gd();
        let n = conv::add_skinned(&mut mesh, &q.body);
        let mut m = crate::rig::skins()[0].duplicate_resource();
        m.set_shader_parameter("atlas", &conv::texture(&q.sheet, true).to_variant());
        mesh.surface_set_material(n, &m);
        let mut rs = RenderingServer::singleton();
        let skel = rs.skeleton_create();
        rs.skeleton_allocate_data(skel, NB as i32);
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&mesh);
        on.add_child(&node);
        rs.instance_attach_skeleton(node.get_instance(), skel);
        // (however it is bent, it is no longer than it is)
        node.set_custom_aabb(Aabb::new(Vector3::splat(-1.1), Vector3::splat(2.2)));
        Hung { node, skel, joints: q.joints }
    }
}

/// One of them.
#[derive(Default)]
pub struct Lent {
    key: u64,
    made: Option<Receiver<Box<Straight>>>,
    hung: Option<Hung>,
}
impl Lent {
    /// There it is: it begins at `at`, in the space of `on`, and is bent like that (elbow, wrist, fingers, thumb, in degrees). Is there anything to be seen of it yet?
    pub fn show(&mut self, on: &mut Gd<Node3D>, l: &Limb, share: Share, at: &Affine3A, deg: [f32; 4], layer: u32) -> bool {
        let key = Lump::from(*l).key() ^ (share == Share::All) as u64;
        if self.key != key || self.hung.is_none() && self.made.is_none() {
            let (tx, rx) = bounded(1);
            let l = *l;
            bloom_core::crew::run("lender", move || { let _ = tx.send(Box::new(Straight::of(&l, share))); });
            (self.key, self.made, self.hung) = (key, Some(rx), None);
        }
        if let Some(q) = self.made.as_ref().and_then(|r| r.try_recv().ok()) {
            (self.made, self.hung) = (None, Some(Hung::on(*q, on)));
        }
        let Some(h) = &mut self.hung else { return false };
        h.node.set_transform(conv::xf(at, 1.0));
        conv::layers(&mut h.node, layer);
        let mut rs = RenderingServer::singleton();
        for (b, m) in h.joints.moved(deg) {
            rs.skeleton_bone_set_transform(h.skel, b as i32, conv::xf(&m, 1.0));
        }
        true
    }
    /// What light falls on it.
    pub fn cell(&mut self, v: Vector4) {
        if let Some(h) = &mut self.hung {
            h.node.set_instance_shader_parameter("cell_light", &v.to_variant());
            h.node.set_instance_shader_parameter("lamp_from", &Vector4::new(0.0, 0.0, 0.0, if v.w > 0.96 { 1.0 } else { 0.0 }).to_variant());
        }
    }
}
