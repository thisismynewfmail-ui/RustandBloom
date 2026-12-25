//! `NpcRig`: one visible person.
//!
//! The mesh is skinned through a rendering-server skeleton that Rust writes to
//! directly, so there is no per-bone scene-tree cost.

use crate::conv;
use bloom_core::body::build::{self, PersonLook, PersonMesh};
use bloom_core::body::face::{self, FaceState, Glint};
use bloom_core::body::skeleton::*;
use bloom_core::body::{shape::Condition, wardrobe};
use bloom_core::genome::{Genome, Pheno, Population, HUMAN};
use bloom_core::rng::Rng;
use godot::classes::{ArrayMesh, ImageTexture, MeshInstance3D, RenderingServer, ShaderMaterial};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct NpcRig {
    base: Base<Node3D>,
    inst: Option<Gd<MeshInstance3D>>,
    skel: Option<Rid>,
    face_tex: Option<Gd<ImageTexture>>,
    face_key: u64,
    person: Option<PersonMesh>,
    look: Option<PersonLook>,
    pub pose: Pose,
    pub face: FaceState,
    #[export]
    body_material: Option<Gd<ShaderMaterial>>,
    #[export]
    face_material: Option<Gd<ShaderMaterial>>,
}

#[godot_api]
impl INode3D for NpcRig {
    fn exit_tree(&mut self) {
        if let Some(s) = self.skel.take() {
            RenderingServer::singleton().free_rid(s);
        }
    }
}

impl NpcRig {
    pub fn set_look(&mut self, look: PersonLook) {
        let p = build::build(&look);
        let mut mesh = ArrayMesh::new_gd();
        conv::add_skinned(&mut mesh, &p.body);
        conv::add_skinned(&mut mesh, &p.face);

        let mut rs = RenderingServer::singleton();
        let skel = *self.skel.get_or_insert_with(|| {
            let s = rs.skeleton_create();
            rs.skeleton_allocate_data(s, NB as i32);
            s
        });
        if self.inst.is_none() {
            let node = MeshInstance3D::new_alloc();
            self.base_mut().add_child(&node);
            self.inst = Some(node);
        }
        let inst = self.inst.as_mut().expect("created above");
        inst.set_mesh(&mesh);
        rs.instance_attach_skeleton(inst.get_instance(), skel);
        let h = p.shape.h / 32.0;
        inst.set_custom_aabb(Aabb::new(Vector3::new(-h * 0.8, -h * 0.4, -h * 0.8), Vector3::new(h * 1.6, h * 1.8, h * 1.6)));

        // Each person owns copies of the two materials, bound to their textures.
        if let Some(m) = &self.body_material {
            let mut m = m.duplicate_resource();
            m.set_shader_parameter("atlas", &conv::texture(&p.atlas, true).to_variant());
            inst.set_surface_override_material(0, &m);
        }
        let ft = conv::texture(&face::paint(&p.look, &self.face), true);
        if let Some(m) = &self.face_material {
            let mut m = m.duplicate_resource();
            m.set_shader_parameter("atlas", &ft.to_variant());
            inst.set_surface_override_material(1, &m);
        }
        self.face_tex = Some(ft);
        self.face_key = self.face.key();
        self.person = Some(p);
        self.look = Some(look);
        self.apply();
    }

    /// Push the current pose and face to the renderer.
    pub fn apply(&mut self) {
        let Some(p) = &self.person else { return };
        let Some(skel) = self.skel else { return };
        let fr = Frames::solve(&p.rest, &self.pose);
        let mut rs = RenderingServer::singleton();
        for i in 0..NB {
            rs.skeleton_bone_set_transform(skel, i as i32, conv::xf(&fr.skin(&p.rest, i), 1.0 / 32.0));
        }
        let key = self.face.key();
        if key != self.face_key {
            self.face_key = key;
            if let Some(t) = &mut self.face_tex {
                t.update(&conv::image(&face::paint(&p.look, &self.face), true));
            }
        }
    }
}

#[godot_api]
impl NpcRig {
    /// The standard character every change is judged against.
    #[func]
    fn build_reference(&mut self) {
        let mut r = Rng::new(21);
        let bias = Population {
            bias: vec![("MC1R", 0, 0.0), ("HERC2", 0, 0.0), ("KITLG", 0, 0.4), ("SLC24A4", 0, 0.0), ("OCA2", 0, 0.1)],
            ..Default::default()
        };
        let mut ph = Pheno::of(&Genome::founder(&HUMAN, &bias, false, &mut r));
        // hold the build at the population mean so the reference shows the plan itself
        for v in [&mut ph.hip, &mut ph.waist, &mut ph.bust, &mut ph.seat, &mut ph.frame, &mut ph.shoulder, &mut ph.limb, &mut ph.eye_w, &mut ph.eye_h, &mut ph.eye_gap, &mut ph.eye_tilt, &mut ph.jaw, &mut ph.brow] {
            *v = 0.0;
        }
        ph.height = 165.0;
        ph.skin = 0.45;
        ph.freckle = 0.0;
        ph.eumelanin = 0.16;
        ph.pheomelanin = 1.0;
        ph.iris_mel = 0.10;
        ph.iris_yel = 0.72;
        ph.hetero = false;
        self.face.glint = Glint::Heart;
        self.set_look(PersonLook::reference(ph));
    }

    #[func]
    fn build_random(&mut self, seed: i64, male: bool, tag: GString, wealth: f32, age: f32) {
        let mut r = Rng::new(seed as u64);
        let ph = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut r));
        let mut l = PersonLook::reference(ph.clone());
        l.cond = Condition::natural(&ph, age);
        l.outfit = wardrobe::dress(male, &[(tag.to_string().as_str(), 1.0)], wealth, r.f32(), 0.3, &mut r);
        l.hair = bloom_core::body::hair::HairStyle::random(male, age, &mut r);
        l.seed = seed as u64;
        l.makeup = if male { 0.0 } else { r.f32() * wealth };
        self.set_look(l);
    }

    /// Hang the arms a little clear of the hips.
    #[func]
    fn rest_pose(&mut self, spread: f32) {
        self.pose = Pose::default();
        self.pose.rot[B::UArmL.i()] = glam::Quat::from_rotation_z(-spread);
        self.pose.rot[B::UArmR.i()] = glam::Quat::from_rotation_z(spread);
        self.apply();
    }

    #[func]
    fn triangles(&self) -> i32 {
        self.person.as_ref().map_or(0, |p| (p.body.idx.len() + p.face.idx.len()) as i32 / 3)
    }
}
