//! `NpcRig`: one visible person.
//!
//! The mesh is skinned through a rendering-server skeleton that Rust writes to
//! directly, so there is no per-bone scene-tree cost.

use crate::conv;
use crate::pressed::{Due, Pressing};
use bloom_core::anim::{Act, Animator, Drive, Stance, Style};
use bloom_core::anim::expr::Signs;
use bloom_core::anim::grasp::Measure;
use bloom_core::anim::reel::{Reel, Woe};
use bloom_core::body::build::{self, Mark, MarkKind, PersonLook, PersonMesh};
use bloom_core::mood::Mood;
use bloom_core::body::face::{self, FaceState, Glint};
use bloom_core::body::skeleton::*;
use bloom_core::body::{shape::Condition, wardrobe};
use bloom_core::droid::pressed::How as Pressure;
use bloom_core::color::Canvas;
use bloom_core::genome::{Genome, Pheno, Population, HUMAN};
use bloom_core::life::item::How;
use bloom_core::life::med::{Body, Hit, Part};
use bloom_core::rng::Rng;
use bloom_mill::body::Crush;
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
    /// when it may be painted next, and how long after that again
    face_due: Option<std::time::Instant>,
    face_pace: f32,
    /// in the realism mode nothing is painted again: what goes on in a face is told to whatever draws it (`body::real::visage`)
    face_live: Option<Gd<ShaderMaterial>>,
    person: Option<PersonMesh>,
    look: Option<PersonLook>,
    pub pose: Pose,
    pub face: FaceState,
    /// as it was when it was last painted: the bars over their eyes and their brows, which stand off it, go by that and not by what they feel a moment later
    drawn: FaceState,
    pub anim: Option<Animator>,
    shadow: Option<godot::classes::geometry_instance_3d::ShadowCastingSetting>,
    /// how high the top of them is when they stand, hat and all, in blocks
    pub top: f32,
    #[init(val = 1)]
    pub layer: u32,
    #[init(val = Vector2::new(1.0, 0.0))]
    pub inset: Vector2,
    /// for the studio: a body to be hurt, what has just been done to it, and what goes on after that
    trial: Option<Box<Trial>>,
    /// for the studio: what an android there is put together out of; how the head of one lies who has no feet (`anim::laid`); and a piece
    /// of somebody in their hands
    make: Option<bloom_core::anim::servo::Make>,
    lie: Option<glam::Affine3A>,
    bit: crate::parts::Bit,
    /// for the studio: a weapon to hold, and an eye to hold it up to
    pub armed: Option<bloom_core::anim::wield::Grasp>,
    pub view: Option<bloom_core::anim::wield::View>,
    pub arm: crate::arms::Arm,
    washed: Vector4,
    /// the bones that move anything on them: nobody need be told where the others are
    bones: Vec<u8>,
    /// they are in a press, or on the way there (`pressed.rs`)
    pressing: Option<Box<Pressing>>,
    /// parts that are not on them any more, though this body was made with them, a bit for each (`droid::Seat`): of those nothing is seen
    gone: u8,
    /// somebody looks out of them (`behind_their_eyes`)
    behind: bool,
    /// parts that are theirs and are drawn somewhere else: from where each is on them to there, in their own space, metres
    apart: [Option<glam::Affine3A>; 6],
    /// how a machine measures them, if they were put together
    pub measure: Option<Measure>,
    #[export]
    body_material: Option<Gd<ShaderMaterial>>,
    #[export]
    face_material: Option<Gd<ShaderMaterial>>,
}

/// Somebody who is hurt in the studio: as `Stage::wound_at` and `shaken` would have it, without anybody in it to run away.
#[derive(Default)]
struct Trial {
    body: Body,
    reel: Option<Reel>,
    /// what is told rather than worked out: at least so much of it
    woe: Woe,
    knee: f32,
    down: f32,
    pos: glam::Vec3,
    vel: glam::Vec3,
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
        self.wear(build::build(&look), look);
    }

    /// The materials everyone is drawn with.
    pub fn dress_defaults(&mut self) {
        let mut v = skins();
        let (b, a) = (v.remove(1), v.remove(0));
        self.body_material = Some(a);
        self.face_material = Some(b);
    }

    /// Something to hang a mesh on, and the bones that move it: made the first time, and kept.
    fn stand(&mut self) -> (Gd<MeshInstance3D>, Rid) {
        let mut rs = RenderingServer::singleton();
        let skel = *self.skel.get_or_insert_with(|| {
            let s = rs.skeleton_create();
            rs.skeleton_allocate_data(s, NB as i32);
            s
        });
        if self.inst.is_none() {
            let mut node = MeshInstance3D::new_alloc();
            node.set_layer_mask(self.layer);
            node.set_instance_shader_parameter("inset", &self.inset.to_variant());
            node.set_instance_shader_parameter("wash", &self.washed.to_variant());
            if let Some(s) = self.shadow {
                node.set_cast_shadows_setting(s);
            }
            self.base_mut().add_child(&node);
            self.inst = Some(node);
        }
        (self.inst.clone().expect("created above"), skel)
    }

    /// Put on a body that was made elsewhere.
    pub fn wear(&mut self, p: PersonMesh, look: PersonLook) {
        self.wear_in(p, look, None);
    }
    /// The same, if somebody else has the picture already that it is all painted on: that is a large one in the realism mode.
    pub fn wear_in(&mut self, mut p: PersonMesh, look: PersonLook, painted: Option<Gd<ImageTexture>>) {
        self.pressing = None;
        let real = p.shape.born.as_ref().and_then(|b| b.real.clone()).filter(|r| r.face.is_some());
        let mut mesh = ArrayMesh::new_gd();
        match &real {
            Some(r) => {
                conv::add_inked(&mut mesh, &p.body, &r.ink[0], true);
                if !p.face.idx.is_empty() { conv::add_inked(&mut mesh, &p.face, &r.ink[1], true); }
            }
            None => {
                conv::add_skinned(&mut mesh, &p.body);
                if !p.face.idx.is_empty() {
                    conv::add_skinned(&mut mesh, &p.face);
                }
            }
        }

        let (mut inst, skel) = self.stand();
        inst.set_mesh(&mesh);
        RenderingServer::singleton().instance_attach_skeleton(inst.get_instance(), skel);
        inst.set_custom_aabb(room(&p, look.droid.is_some()));

        // Each person owns copies of the two materials, bound to their textures.
        self.face_live = None;
        if let Some(r) = &real {
            inst.set_surface_override_material(0, &real_body(&painted.unwrap_or_else(|| conv::texture(&p.atlas, true))));
            // (nobody reads that again)
            p.atlas = Canvas::new(1, 1);
            if !p.face.idx.is_empty() {
                let m = real_face(r.face.as_ref().expect("asked for above"));
                inst.set_surface_override_material(1, &m);
                self.face_live = Some(m);
            }
        } else if let Some(m) = &self.body_material {
            let mut m = m.duplicate_resource();
            m.set_shader_parameter("atlas", &conv::texture(&p.atlas, true).to_variant());
            inst.set_surface_override_material(0, &m);
        }
        let ft = (!p.face.idx.is_empty() && real.is_none()).then(|| conv::texture(&face::paint(&p.look, &self.face), true));
        if let (Some(m), Some(ft)) = (&self.face_material, &ft) {
            let mut m = m.duplicate_resource();
            m.set_shader_parameter("atlas", &ft.to_variant());
            inst.set_surface_override_material(1, &m);
        }
        let style = Style::of(look.pheno.male, look.pheno.temper.extra, look.pheno.temper.neuro, 0.6);
        // a change of coat, or another hole in it, should not break one's stride
        let anim = match self.anim.take() {
            Some(mut a) => { a.refit(p.shape.clone(), style, true); a }
            None => Animator::new(p.shape.clone(), style, true, look.seed),
        };
        self.anim = Some(anim);
        self.face_tex = ft;
        self.face_key = self.face.key();
        self.drawn = self.face;
        // (a skull is part of the face there, and somebody may have nothing on it)
        self.top = p.body.pos.iter().chain(p.face.pos.iter().filter(|_| real.is_some())).map(|q| q[1]).fold(0.0, f32::max);
        self.bones = moved(&p);
        self.measure = look.droid.as_ref().map(|f| Measure::of(&p, f));
        // (it was made of what there is of them now)
        (self.gone, self.apart) = (0, Default::default());
        self.person = Some(p);
        self.look = Some(look);
        self.live();
        self.apply();
    }
    /// Who it is that it looks like.
    pub fn looks_like(&self) -> Option<&PersonLook> {
        self.look.as_ref()
    }
    /// Tell whatever draws their face what goes on in it.
    fn live(&mut self) {
        if let (Some(m), Some(p)) = (&mut self.face_live, &self.person) {
            for (name, v) in bloom_core::body::real::visage::moves(&p.look, &self.face) {
                m.set_shader_parameter(name, &Vector4::new(v[0], v[1], v[2], v[3]).to_variant());
            }
            self.drawn = self.face;
        }
    }

    /// Look like somebody who is being drawn already, now and from one moment to the next: the same mesh, the same paint, and the same
    /// face, which is painted over there and seen here as well. How to hold itself it has to be told (`mimic`).
    pub fn twin(&mut self, of: &NpcRig) {
        let (Some(from), Some(p)) = (&of.inst, &of.person) else { return };
        let (mut inst, skel) = self.stand();
        if let Some(m) = from.get_mesh() {
            inst.set_mesh(&m);
            for i in 0..m.get_surface_count() {
                if let Some(q) = from.get_surface_override_material(i) {
                    inst.set_surface_override_material(i, &q);
                }
            }
        }
        RenderingServer::singleton().instance_attach_skeleton(inst.get_instance(), skel);
        inst.set_custom_aabb(from.get_custom_aabb());
        (self.anim, self.look, self.face_tex, self.face_live) = (None, None, None, None);
        (self.top, self.bones, self.person, self.measure) = (of.top, of.bones.clone(), Some(p.clone()), of.measure);
    }

    /// Keep only the parts moved by some of the bones: the arms one sees of oneself, or
    /// everything but the head.
    pub fn trim(p: &mut PersonMesh, keep: impl Fn(B) -> bool) {
        for s in [&mut p.body, &mut p.face] {
            let own = |i: u32| {
                let (b, w) = (s.bone[i as usize], s.wgt[i as usize]);
                let k = (0..4).max_by(|x, y| w[*x].total_cmp(&w[*y])).unwrap_or(0);
                B::from_index(b[k] as usize)
            };
            s.idx = s.idx.chunks_exact(3).filter(|t| t.iter().all(|i| keep(own(*i)))).flatten().copied().collect();
        }
    }

    pub fn cast_shadow(&mut self, s: godot::classes::geometry_instance_3d::ShadowCastingSetting) {
        if self.shadow != Some(s) {
            self.shadow = Some(s);
            if let Some(i) = &mut self.inst {
                i.set_cast_shadows_setting(s);
            }
        }
    }

    /// Lamplight and daylight where they stand, 0..1.
    pub fn light(&mut self, v: Vector4) {
        if let Some(i) = &mut self.inst {
            i.set_instance_shader_parameter("cell_light", &v.to_variant());
        }
    }

    /// The same with where the lamps are, whether the sun is on them, and what has come down on them.
    pub fn lit(&mut self, l: &bloom_core::world::lit::Lit) {
        if let Some(i) = &mut self.inst {
            conv::lit(i, l);
        }
    }
    /// What has been done to all of them at once, laid over their colours: scorched, frosted, lit up from inside by
    /// what goes through them (`person.gdshader`, and [`crate::blaze::wash`] for what it comes from).
    pub fn wash(&mut self, v: Vector4) {
        if self.washed != v {
            self.washed = v;
            if let Some(i) = &mut self.inst {
                i.set_instance_shader_parameter("wash", &v.to_variant());
            }
        }
    }

    /// Which cameras see this body.
    pub fn layers(&mut self, m: u32) {
        if self.layer != m {
            self.layer = m;
            if let Some(i) = &mut self.inst {
                conv::layers(i, m);
            }
        }
    }

    /// Take the pose of another body of the same build.
    pub fn mimic(&mut self, fr: &Frames) {
        if let (Some(p), Some(s)) = (&self.person, self.skel) {
            let mut rs = RenderingServer::singleton();
            for i in self.bones.iter().map(|b| *b as usize) {
                rs.skeleton_bone_set_transform(s, i as i32, conv::xf(&self.moves(fr, &p.rest, i), 1.0));
            }
        }
    }
    /// Where whatever hangs on that bone goes, metres: as the pose has it; nowhere, if the part it belongs to is gone; or wherever that part is now.
    fn moves(&self, fr: &Frames, rest: &Rest, i: usize) -> glam::Affine3A {
        let m = fr.skin(rest, i);
        let m = glam::Affine3A { translation: m.translation / 32.0, ..m };
        if self.behind && OVER_THE_COLLAR[i] {
            return glam::Affine3A::from_scale_rotation_translation(glam::Vec3::splat(1e-4), glam::Quat::IDENTITY, fr.pos(B::Neck) / 32.0);
        }
        if self.gone == 0 && self.apart.iter().all(|a| a.is_none()) {
            return m;
        }
        let s = crate::milled::part_of(i);
        if self.gone & 1 << s.i() != 0 {
            // (a grain of dust in the socket)
            return glam::Affine3A::from_scale_rotation_translation(glam::Vec3::splat(1e-4), glam::Quat::IDENTITY, fr.pos(s.bone()) / 32.0);
        }
        self.apart[s.i()].map_or(m, |x| x * m)
    }
    /// From now on nothing is seen of those parts (a bit for each: `droid::Seat`), whatever the body was made with; the others are where they belong.
    pub fn without(&mut self, gone: u8) {
        self.gone = gone;
    }
    pub fn gone(&self) -> u8 {
        self.gone
    }
    /// One looks out of this one: nothing is drawn of what is over their collar, for it would be before one's eyes, or round them.
    pub fn behind_their_eyes(&mut self, on: bool) {
        self.behind = on;
    }
    /// That part goes on being theirs, and does what they do with it, but is drawn from another place: where the joint is now that it is on them by, in their own space, metres. `None`: it
    /// is where it belongs.
    pub fn draw_apart(&mut self, s: bloom_core::droid::Seat, joint: Option<glam::Affine3A>) {
        self.apart[s.i()] = joint.zip(self.anim.as_ref()).map(|(j, a)| {
            let on = a.frames.0[crate::milled::joint_of(s).i()];
            j * glam::Affine3A { translation: on.translation / 32.0, ..on }.inverse()
        });
    }
    /// What an android in the studio is put together out of, as the animator wants to know it.
    pub fn made_of(&self) -> Option<bloom_core::anim::servo::Make> {
        self.make
    }
    /// What they are put together from, if they were put together.
    pub fn figure(&self) -> Option<&bloom_core::droid::form::Figure> {
        self.look.as_ref()?.droid.as_deref()
    }
    /// What they were built from, and the picture on it: for whoever cuts something out of it.
    pub fn stuff(&self) -> Option<(&PersonMesh, &Gd<MeshInstance3D>)> {
        self.person.as_ref().zip(self.inst.as_ref())
    }

    /// Pose the body; and paint the face again only if anyone is close enough to read it, and no oftener than every so many seconds: a
    /// glance to one side is another picture, and somebody who looks round would be painted anew for every frame. Says whether it has been painted.
    pub fn show(&mut self, pace: Option<f32>) -> bool {
        self.face_pace = pace.unwrap_or(0.0);
        if pace.is_some() {
            if let Some(a) = &self.anim {
                self.face = a.face;
            }
        }
        self.apply()
    }

    /// Push the current pose and face to the renderer.
    pub fn apply(&mut self) -> bool {
        // (that costs nobody a picture, and is done as soon as anything about it is another)
        if self.face_live.is_some() && self.drawn != self.face {
            self.live();
        }
        let Some(p) = &self.person else { return false };
        let Some(skel) = self.skel else { return false };
        let mut painted = false;
        let key = self.face.key();
        if self.face_live.is_none() && key != self.face_key && self.face_due.is_none_or(|t| std::time::Instant::now() >= t) {
            self.face_due = Some(std::time::Instant::now() + std::time::Duration::from_secs_f32(self.face_pace));
            self.face_key = key;
            self.drawn = self.face;
            if let Some(t) = &mut self.face_tex {
                t.update(&conv::image(&face::paint(&p.look, &self.face), true));
                painted = true;
            }
        }
        let fr = match &mut self.anim {
            Some(a) => { a.features(Some(&self.drawn)); a.frames.clone() }
            None => { let mut fr = Frames::solve(&p.rest, &self.pose); if let Some(b) = &p.shape.born { bloom_core::body::folk::lift(b, &p.rest, &mut fr, &self.drawn); } fr }
        };
        let fr = self.pressing.as_ref().and_then(|q| q.frames(&fr)).unwrap_or(fr);
        let mut rs = RenderingServer::singleton();
        for i in self.bones.iter().map(|b| *b as usize) {
            rs.skeleton_bone_set_transform(skel, i as i32, conv::xf(&self.moves(&fr, &p.rest, i), 1.0));
        }
        painted
    }
}

/// The materials everyone is drawn with, and every piece of anyone: what a body is painted with, and what a face is.
pub fn skins() -> Vec<Gd<ShaderMaterial>> {
    crate::kept::materials("person", || {
        [0.30, 0.72]
            .map(|relief| {
                let mut m = ShaderMaterial::new_gd();
                if let Some(s) = godot::classes::ResourceLoader::singleton().load("res://shaders/person.gdshader").and_then(|r| r.try_cast::<godot::classes::Shader>().ok()) {
                    m.set_shader(&s);
                }
                m.set_shader_parameter("shadow_relief", &relief.to_variant());
                m
            })
            .to_vec()
    })
}
/// What people in the realism mode are drawn with, and the line round each of them after that: a body, its line, a face, and the line of that (`person_real.gdshader` and the ones beside it).
fn reals() -> Vec<Gd<ShaderMaterial>> {
    crate::kept::materials("person_real", || {
        [("person_real", 0.30), ("person_real_ink", 0.30), ("person_real_face", 0.72), ("person_real_ink", 0.72)]
            .map(|(file, relief)| {
                let mut m = ShaderMaterial::new_gd();
                if let Some(s) = godot::classes::ResourceLoader::singleton().load(&format!("res://shaders/{file}.gdshader")).and_then(|r| r.try_cast::<godot::classes::Shader>().ok()) {
                    m.set_shader(&s);
                }
                m.set_shader_parameter("shadow_relief", &relief.to_variant());
                m
            })
            .to_vec()
    })
}
/// Somebody's own copy of the one a body is drawn with, and of its line, with their picture in both.
pub fn real_body(t: &Gd<ImageTexture>) -> Gd<ShaderMaterial> {
    let all = reals();
    let (mut m, mut ink) = (all[0].duplicate_resource(), all[1].duplicate_resource());
    m.set_shader_parameter("atlas", &t.to_variant());
    ink.set_shader_parameter("atlas", &t.to_variant());
    m.set_next_pass(&ink);
    m
}
fn real_face(d: &bloom_core::body::real::visage::Drawn) -> Gd<ShaderMaterial> {
    let all = reals();
    let (mut m, mut ink) = (all[2].duplicate_resource(), all[3].duplicate_resource());
    for (name, c) in &d.colours {
        let c = Color::from_rgba(c[0], c[1], c[2], c[3]);
        m.set_shader_parameter(*name, &c.to_variant());
        if *name == "skin" { ink.set_shader_parameter("only", &c.to_variant()); }
    }
    for (name, v) in &d.lines {
        m.set_shader_parameter(*name, &Vector4::new(v[0], v[1], v[2], v[3]).to_variant());
    }
    if let Some(c) = &d.marks {
        m.set_shader_parameter("marks", &conv::texture(c, true).to_variant());
    }
    m.set_next_pass(&ink);
    m
}
/// Which of the bones are over somebody's collar.
static OVER_THE_COLLAR: std::sync::LazyLock<[bool; NB]> = std::sync::LazyLock::new(|| std::array::from_fn(|i| build::descends(B::from_index(i), B::Neck)));
/// The bones that have anything hanging on them.
fn moved(p: &PersonMesh) -> Vec<u8> {
    let mut on = [false; NB];
    for s in [&p.body, &p.face] {
        for i in &s.idx {
            let (b, w) = (s.bone[*i as usize], s.wgt[*i as usize]);
            (0..4).filter(|k| w[*k] > 0.0).for_each(|k| on[b[k] as usize] = true);
        }
    }
    (0..NB as u8).filter(|i| on[*i as usize]).collect()
}
/// How much room somebody may take up, whatever they are doing, round their feet: for the engine, which draws nobody who is not in the
/// picture. Whoever was put together may be a hand high and a metre across, and goes by what there is of them.
fn room(p: &PersonMesh, made: bool) -> Aabb {
    if !made {
        let h = p.shape.h / 32.0;
        return Aabb::new(Vector3::new(-h * 0.8, -h * 0.4, -h * 0.8), Vector3::new(h * 1.6, h * 1.8, h * 1.6));
    }
    let (lo, hi) = p.body.pos.iter().fold((glam::Vec3::splat(f32::MAX), glam::Vec3::splat(f32::MIN)), |(a, b), q| (a.min(glam::Vec3::from(*q)), b.max(glam::Vec3::from(*q))));
    let (lo, hi) = if p.body.pos.is_empty() { (glam::Vec3::ZERO, glam::Vec3::ZERO) } else { (lo, hi) };
    let more = glam::Vec3::splat((hi - lo).max_element() * 0.5 + 0.1);
    Aabb::new(conv::v3(lo - more), conv::v3(hi - lo + more * 2.0))
}

#[godot_api]
impl NpcRig {
    /// From now on people are made the way they are in the realism mode, or as they are in the other: for the studio, where nobody has any settings. How finely: 0 as in a street .. 2.
    #[func]
    fn realism(on: bool, fine: i64) {
        use bloom_core::body::real::{self, Grade};
        real::set_grade(match fine { 0 => Grade::Street, 1 => Grade::Near, _ => Grade::Studio });
        real::set(on);
    }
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
        (ph.form, ph.more) = (bloom_core::genome::BodyForm::Classic, Default::default());
        ph.height = 165.0;
        ph.skin = 0.45;
        ph.freckle = 0.0;
        ph.eumelanin = 0.24;
        ph.pheomelanin = 1.0;
        ph.iris_mel = 0.10;
        ph.iris_yel = 0.72;
        ph.hetero = false;
        self.face.glint = Glint::Heart;
        self.set_look(PersonLook::reference(ph));
    }

    /// Become somebody from a saved likeness. False if it cannot be read.
    #[func]
    fn wear_likeness(&mut self, text: GString) -> bool {
        let Ok(look) = serde_json::from_str::<PersonLook>(&text.to_string()) else { return false };
        if self.body_material.is_none() {
            self.dress_defaults();
        }
        self.set_look(look);
        true
    }

    #[func]
    fn build_random(&mut self, seed: i64, male: bool, tag: GString, wealth: f32, age: f32) {
        let mut r = Rng::new(seed as u64);
        let ph = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut r));
        let mut l = PersonLook::reference(ph.clone());
        l.cond = Condition::natural(&ph, age);
        l.outfit = wardrobe::dress(male, age >= 18.0, &[(tag.to_string().as_str(), 1.0)], wealth, r.f32(), 0.3, &mut r);
        l.hair = bloom_core::body::hair::HairStyle::random(male, age, &mut r);
        l.seed = seed as u64;
        // (the tag of a people is the first word of what it wears)
        l.outfit.custom = bloom_core::life::folk::CULTURE_TAG.iter().position(|t| *t == tag.to_string()).map_or(0, |i| i as u8 + 1);
        l.outfit.means = (wealth * 3.4) as u8;
        let who = bloom_core::body::folk::manner::Who { people: bloom_core::body::folk::cut::Custom::of(l.outfit.custom), male, age, is: &|_| false };
        l.hair.style = bloom_core::body::folk::manner::style(&l.hair, &ph, &who);
        l.makeup = if male { 0.0 } else { r.f32() * wealth };
        self.set_look(l);
    }

    /// An android out of the book, for the studio: `class`, `model`, `grade`, `seed`; what is not there (`lose=left_arm,right_leg`, and
    /// `lose=torso` for only a head), what is there instead (`mix=right_arm:labor:0`), what it has been sprayed with (`coat=5`), and what it has on (`wear=nanuniform,lobecap`).
    /// What it is called, what it is, and how tall.
    #[func]
    pub fn build_droid(&mut self, o: VarDictionary) -> VarDictionary {
        use bloom_core::droid::{code::Cast, form::Figure, founder, Class, Droid, Limb, Lump, Seat};
        let st = |k: &str| o.get(k).map(|v| v.to_string()).unwrap_or_default();
        let n = |k: &str, or: u32| st(k).parse::<u32>().unwrap_or(or);
        let Some(class) = Class::by_name(&st("class")) else { return VarDictionary::new() };
        let mut r = Rng::new(n("seed", 1) as u64);
        let mut d = Droid::new(class, n("model", 0) as u8, &mut r);
        for s in st("lose").split(',').filter_map(Seat::by_name) {
            d.take(s);
        }
        for w in st("mix").split(',') {
            let q: Vec<&str> = w.split(':').collect();
            let (Some(s), Some(c)) = (Seat::by_name(q[0]), q.get(1).and_then(|c| Class::by_name(c))) else { continue };
            let m = q.get(2).and_then(|m| m.parse().ok()).unwrap_or(0);
            let l = if s == Seat::Torso { Droid::new(c, m, &mut r).take(s) } else { Some(Lump::from(Limb::new(c, m, s, r.next_u64() as u32))) };
            d.take(s);
            if let Some(Err(e)) = l.map(|l| d.fit(l, s)) {
                godot_print!("{w}: {}", e.text());
            }
        }
        for s in Seat::ALL {
            if let Some(l) = d.limb_mut(s) {
                l.grade = n("grade", 5).min(5) as u8;
                l.coat = n("coat", 0).min(24) as u8;
            }
        }
        // (and however else it has fared: `parts::fared`)
        Seat::ALL.into_iter().for_each(|s| if let Some(l) = d.limb_mut(s) { crate::parts::fared(l, &o) });
        let cast = Cast::of(&founder(class, &mut r));
        // (and whatever has been done to all of it at once)
        crate::pressed::undergone(&mut d, &o);
        self.make = Some(bloom_core::anim::servo::Make::of(&d, &cast));
        let mut l = PersonLook::reference(d.model().build.person(cast.size));
        l.outfit = Default::default();
        for g in st("wear").split(',').filter(|g| !g.is_empty()) {
            // (`id` or `id:rrggbb`)
            let (id, hue) = g.split_once(':').map_or((g, 0x2A2A30), |(a, h)| (a, u32::from_str_radix(h, 16).unwrap_or(0x2A2A30)));
            l.outfit.put(wardrobe::Garment::named(id, hue, 0xE8E4DC, wardrobe::Pattern::Solid, 1));
        }
        l.droid = Some(std::sync::Arc::new(Figure::of(&d, cast, 0.9)));
        if self.body_material.is_none() {
            self.dress_defaults();
        }
        self.set_look(l);
        // (`tall` from the soles to the crown, and `top` with whatever is on that: hair, aerials, a cap)
        vdict! { "name" => d.model().name, "about" => d.describe().as_str(), "tall" => d.tall(), "top" => self.top }
    }

    /// The standard character in a given hat, to see how hat and hair meet: `cut` picks how
    /// the hair is worn.
    #[func]
    fn build_hatted(&mut self, hat: GString, cut: i32) {
        use bloom_core::body::hair::{Back, Fringe};
        self.build_reference();
        let Some(mut l) = self.look.clone() else { return };
        let (f, b) = [(Fringe::Swept, Back::Ponytail), (Fringe::Curtain, Back::Long), (Fringe::Blunt, Back::Bob), (Fringe::Wispy, Back::Curly), (Fringe::Spiky, Back::Short)][cut.rem_euclid(5) as usize];
        (l.hair.fringe, l.hair.back) = (f, b);
        l.outfit.put(wardrobe::Garment::named(&hat.to_string(), 0x7A2230, 0x202028, wardrobe::Pattern::Solid, 1));
        self.set_look(l);
    }

    /// The standard character in other clothes, by what `wardrobe` calls them: for seeing how
    /// they hang. `worn` is how good they are, 1 new .. 5 rags.
    #[func]
    fn build_dressed(&mut self, what: PackedStringArray, tone: Color, worn: i32) {
        use bloom_core::body::wardrobe::{Garment, Pattern, Slot};
        self.build_reference();
        let Some(mut l) = self.look.clone() else { return };
        l.outfit.items.retain(|g| !matches!(g.slot(), Slot::OuterTop | Slot::OuterBottom | Slot::Jacket));
        let hex = |c: Color| (((c.r * 255.0) as u32) << 16) | (((c.g * 255.0) as u32) << 8) | (c.b * 255.0) as u32;
        for n in what.as_slice() {
            l.outfit.put(Garment::named(&n.to_string(), hex(tone), hex(tone.darkened(0.55)), Pattern::Solid, worn.clamp(1, 5) as u8));
        }
        self.set_look(l);
    }

    /// One of a people's watch in what their town gave them to wear, for seeing nine of them side by side. Number nine is
    /// somebody who puts out fires.
    #[func]
    fn build_watch(&mut self, people: i32, male: bool, seed: i64) {
        use bloom_core::life::{folk, person::Role};
        use bloom_core::time::{Clock, DAY};
        let (c, mut r) = (people.clamp(0, 8) as u8, Rng::new(seed as u64));
        let clock = Clock::new(600, 28);
        let years = 31.0 * 12.0 * clock.month as f64 * DAY;
        let mut p = folk::newborn(folk::founder(c, male, seed as u64, &mut r), c, "", clock.t - years, 0, &mut r);
        p.role = if people > 8 { Role::Firefighter } else { Role::Guard };
        folk::clothe(&mut p, c, &clock, 0.2, &mut r);
        for g in std::mem::take(&mut p.closet) {
            p.wear.put(g);
        }
        // (nothing over the coat: it is the coat one wants to see)
        p.wear.items.retain(|g| g.slot() != wardrobe::Slot::Jacket);
        let l = p.look(&clock);
        self.set_look(l);
    }

    /// The standard character after a very bad day: one of every kind of wound, `heal` of
    /// the way to being a scar.
    #[func]
    fn build_marked(&mut self, heal: f32, bare: bool) {
        self.build_reference();
        let Some(mut l) = self.look.clone() else { return };
        let kinds = [
            MarkKind::Bullet, MarkKind::Slash, MarkKind::Bruise, MarkKind::Burn, MarkKind::Bite, MarkKind::Shock, MarkKind::Suture, MarkKind::Graft, MarkKind::Tattoo, MarkKind::Barcode, MarkKind::Welt, MarkKind::Prongs, MarkKind::Scorch,
            MarkKind::Pellets, MarkKind::Exit, MarkKind::Frost, MarkKind::Acid, MarkKind::Bandage,
        ];
        for (i, k) in kinds.into_iter().enumerate() {
            for (j, (part, x, y)) in [(0u8, 3 + (i as i16 * 5) % 9, 3 + (i as i16 * 7) % 12), (3 + i as u8 % 2, 2, 3 + (i as i16 * 5) % 15), (1 + i as u8 % 2, 3, 7 + (i as i16 * 7) % 17)].into_iter().enumerate() {
                l.marks.push(Mark { part, x, y, kind: k, size: 1.2 + 0.3 * j as f32, heal, seed: (i * 7 + j) as u32 });
            }
        }
        if !bare && heal < 1.0 {
            for m in l.marks.clone() {
                l.outfit.tear(&m);
            }
        }
        if bare {
            for s in [wardrobe::Slot::OuterTop, wardrobe::Slot::Jacket, wardrobe::Slot::OuterBottom] {
                l.outfit.off.push(s);
            }
        }
        self.set_look(l);
    }

    /// The standard character with one kind of wound in the middle of the chest, one on the outside of the left arm, one on
    /// the back and one on the thigh, each as deep as `deep` (0 .. 1). `days` since: 0 it has just happened.
    #[func]
    fn build_wounded(&mut self, how: GString, deep: f32, days: f32, bare: bool, male: bool) {
        self.build_reference();
        let Some(mut l) = self.look.clone() else { return };
        if male {
            let mut r = Rng::new(21);
            let mut ph = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), true, &mut r));
            ph.skin = 0.45;
            l.pheno = ph;
            l.hair.back = bloom_core::body::hair::Back::Short;
        }
        let Some(how) = harm_of(&how.to_string()) else { return };
        let med = l.pheno.med.clone();
        let mut b = Body::default();
        let mut r = Rng::new(5);
        for (part, u, v) in [(Part::Chest, 0.95, 0.55), (Part::ForeArmL, 0.80, 0.35), (Part::ForeArmR, 0.05, 0.4), (Part::Chest, 0.55, 0.5), (Part::ThighR, 0.02, 0.5), (Part::Head, 0.04, 0.35), (Part::Belly, 0.05, 0.4)] {
            b.take(&Hit { part, how, power: 62.0 * deep, cover: 0.0, place: Some([u, v]), touch: true }, &med, &mut r);
            for m in b.fresh().collect::<Vec<_>>() {
                l.outfit.tear(&m);
            }
        }
        for w in &mut b.wounds {
            w.clean = true;
        }
        for _ in 0..(days * 24.0) as i32 {
            b.knit(1.0, &med);
            for w in &mut b.wounds {
                w.fester = 0.0;
            }
        }
        l.marks = b.marks();
        if bare {
            for s in [wardrobe::Slot::OuterTop, wardrobe::Slot::Jacket, wardrobe::Slot::OuterBottom, wardrobe::Slot::InnerTop] {
                l.outfit.off.push(s);
            }
        }
        self.set_look(l);
    }

    /// Hang the arms a little clear of the hips.
    #[func]
    fn rest_pose(&mut self, spread: f32) {
        self.pose = Pose::default();
        self.pose.rot[B::UArmL.i()] = glam::Quat::from_rotation_z(-spread);
        self.pose.rot[B::UArmR.i()] = glam::Quat::from_rotation_z(spread);
        let o = VarDictionary::new();
        for _ in 0..30 {
            self.puppet(1.0 / 60.0, o.clone());
        }
    }

    /// Drive the body directly, without a mind attached. Used by the studio.
    /// Keys: vel, yaw, stance, act, tgt, gaze, mood, talk, hurt, shock, seat, hold.
    #[func]
    fn puppet(&mut self, dt: f32, o: VarDictionary) {
        let Some(a) = &mut self.anim else { return };
        let f = |k: &str, d: f32| o.get(k).and_then(|v| v.try_to::<f64>().ok()).map_or(d, |v| v as f32);
        let v = |k: &str| o.get(k).and_then(|v| v.try_to::<Vector3>().ok()).map(conv::g3);
        let st = |k: &str| o.get(k).and_then(|v| v.try_to::<GString>().ok()).map(|s| s.to_string()).unwrap_or_default();
        let mut mood = Mood::default();
        if let Some(m) = o.get("mood").and_then(|v| v.try_to::<VarDictionary>().ok()) {
            for (k, x) in m.iter_shared() {
                mood.add(&k.to_string(), x.try_to::<f64>().unwrap_or(0.0) as f32);
            }
        }
        let mut signs = Signs { light: 0.9, ..Default::default() };
        signs.tired = f("tired", 0.0);
        signs.blood_loss = f("blood_loss", 0.0);
        signs.exertion = f("exertion", 0.0);
        signs.dead = f("dead", 0.0) > 0.5;
        signs.ruined = [f("ruined_r", 0.0), f("ruined_l", 0.0)];
        signs.bruise = [f("bruise_r", 0.0), f("bruise_l", 0.0)];
        let stance = match st("stance").as_str() {
            "crouch" => Stance::Crouch,
            "crawl" => Stance::Crawl,
            "climb" => Stance::Climb,
            "swim" => Stance::Swim,
            "sit" => Stance::Sit,
            "floor" => Stance::Floor,
            "kneel" => Stance::Kneel,
            "lie" => Stance::Lie,
            "side" => Stance::Side,
            "fall" => Stance::Fall,
            "hang" => Stance::Hang,
            "down" => Stance::Down,
            _ => Stance::Stand,
        };
        let flat = |_: f32, _: f32, _: f32| (0.0, glam::Vec3::Y);
        let hold = f("hold", 0.0) as u8;
        // hurt, they go where that takes them
        let (mut stance, mut pos, mut vel) = (stance, v("pos").unwrap_or_default(), v("vel").unwrap_or_default());
        let (mut reel, mut woe, mut shock, mut hurt) = (None, Woe::default(), f("shock", 0.0), [f("hurt_head", 0.0), f("hurt_torso", 0.0), f("hurt_larm", 0.0), f("hurt_rarm", 0.0), f("hurt_lleg", 0.0), f("hurt_rleg", 0.0)]);
        if let Some(q) = &mut self.trial {
            if let Some(r) = &mut q.reel {
                r.t += dt;
            }
            let med = a_constitution();
            let _ = q.body.live(dt, 0.0, 17.0, &med, &mut Rng::new((q.pos.x * 1e4) as u64 ^ q.reel.map_or(0, |r| (r.t * 1e3) as u64)));
            (q.knee, q.down) = (q.knee - dt, q.down - dt);
            q.vel *= (-6.0 * dt).exp();
            if q.vel.length() < 0.15 {
                q.vel = glam::Vec3::ZERO;
            }
            q.pos += q.vel * dt;
            (pos, vel) = (pos + q.pos, vel + q.vel);
            stance = if q.down > 0.0 { Stance::Down } else if q.knee > 0.0 { Stance::Kneel } else { stance };
            woe = Woe::of(&q.body);
            for (l, o) in woe.limp.iter_mut().zip(q.woe.limp) {
                *l = l.max(o);
            }
            woe = Woe { limp: woe.limp, alight: woe.alight.max(q.woe.alight), chill: woe.chill.max(q.woe.chill), acid: woe.acid.max(q.woe.acid), ring: woe.ring.max(q.woe.ring), cringe: q.woe.cringe, fit: q.woe.fit, torn: q.woe.torn, smoke: q.woe.smoke };
            (reel, shock) = (q.reel, shock.max(q.body.shock));
            for (h, o) in hurt.iter_mut().zip(q.body.harm()) {
                *h = h.max(o);
            }
            signs.dead |= q.body.wits <= 0.0;
            // (and what that did to their eyes and their jaw, as `stage::signs` has it)
            let eyes = q.body.eyes();
            for (k, part) in [Part::EyeR, Part::EyeL].into_iter().enumerate() {
                signs.ruined[k] = signs.ruined[k].max(1.0 - eyes[k]);
                signs.bruise[k] = signs.bruise[k].max(q.body.wounds.iter().filter(|w| w.part == part).map(|w| w.depth).sum::<f32>().min(1.0));
            }
            signs.jaw = q.body.jaw();
        }
        if self.view.is_some() {
            // (one's own arms are in a space of their own, and that stays where it is)
            (stance, pos) = (Stance::Stand, glam::Vec3::ZERO);
        }
        signs.dread = f("dread", 0.0);
        signs.scorn = f("scorn", 0.0);
        signs.awe = f("awe", 0.0);
        // (of an android: `dark`, `boot`, `charge`, and `left` for whatever is to be done with that hand)
        let make = self.make.map(|m| bloom_core::anim::servo::Make { on: f("dark", 0.0) < 0.5, boot: f("boot", 0.0), charge: f("charge", 1.0), left: f("left", 0.0) > 0.5, held: f("held", 0.0) > 0.5, ..m });
        // (whoever is only a head goes by how that lies)
        let lie = self.lie.filter(|_| make.is_some());
        let make = make.map(|m| lie.as_ref().map_or(m, |l| bloom_core::anim::laid::told(&m, l)));
        a.update(
            dt,
            &Drive {
                pos,
                yaw: f("yaw", 0.0),
                vel,
                stance,
                act: Act::from_name(&st("act")),
                rate: f("rate", 1.0),
                tgt: v("tgt"),
                gaze: v("gaze"),
                mood,
                signs,
                talk: f("talk", 0.0),
                hurt,
                shock,
                seat: f("seat", 0.45),
                wind: v("wind").unwrap_or_default(),
                hold: [0, hold],
                arm: self.armed.as_ref(),
                view: self.view,
                reel,
                woe,
                make: make.as_ref(),
                ground: &flat,
            },
        );
        self.face = a.face;
        let node = lie.as_ref().map(|l| bloom_core::anim::laid::node(a, l, f("yaw", 0.0)));
        if let Some(n) = node {
            self.base_mut().set_transform(conv::xf(&n, 1.0));
        }
        self.apply();
    }
    /// How whoever is only a head, or a head on a trunk, lies from now on: where the end of the neck is, and which way that points, metres
    /// (`anim::laid`). `puppet` puts the rest of them wherever that has to be.
    #[func]
    fn lay(&mut self, at: Transform3D) {
        self.lie = Some(conv::af(&at));
    }
    /// Where the head of `who` goes between these hands, in the space they both stand in (`puppet` with `act=Behold` holds them out for it).
    #[func]
    fn cradle(&self, who: Gd<NpcRig>) -> Transform3D {
        let tall = who.bind().anim.as_ref().map_or(13.0, |a| a.shape.h);
        let at = self.anim.as_ref().map_or(glam::Affine3A::IDENTITY, |a| a.cradle(tall));
        self.base().get_transform() * conv::xf(&glam::Affine3A { translation: at.translation / 32.0, ..at }, 1.0)
    }
    /// A piece of somebody in their hands, the way people carry one (`BloomWorld::part_roll` says how to ask for it). Is it there yet? It has
    /// to be drawn first: ask again.
    #[func]
    fn bear(&mut self, o: VarDictionary) -> bool {
        let (Some(l), Some(a)) = (crate::parts::rolled(&o), &self.anim) else { return false };
        let (g, eyes) = ([a.grip(false), a.grip(true)], a.eye_pos());
        let (mut on, inset, layer) = (self.to_gd().upcast::<Node3D>(), self.inset, self.layer);
        self.bit.show(&mut on, Some(&l), &|lo, hi| crate::cast::held_so(Some(&l), &g, 1, eyes, lo, hi), inset, layer)
    }

    /// Do something to them: `how` (one of the harms), `part` (`forearm_l`, `chest`, `back`...), `power` as a weapon has it,
    /// `round` (how far round the part from the middle of the front, by way of their right) and `down` it, 0 .. 1. How hard
    /// it hit comes back; `puppet` does the rest. With `mark` it can be seen on them from then on.
    #[func]
    fn hurt_with(&mut self, d: VarDictionary) -> f32 {
        let f = |k: &str, or: f32| d.get(k).and_then(|v| v.try_to::<f64>().ok().or_else(|| v.try_to::<i64>().ok().map(|i| i as f64))).map_or(or, |v| v as f32);
        let st = |k: &str| d.get(k).map(|v| v.to_string()).unwrap_or_default();
        let (Some(how), Some((part, behind))) = (harm_of(&st("how")), part_of(&st("part"))) else { return 0.0 };
        // (what hits an eye hits it where it is: a little to that side, and three quarters of the way down a head)
        let (round, down) = match part { Part::EyeR => (0.05, 0.73), Part::EyeL => (0.95, 0.73), _ => (if behind { 0.5 } else { 0.0 }, 0.5) };
        let (u, v) = (f("round", round), f("down", down));
        let q = self.trial.get_or_insert_default();
        let mut r = Rng::new(7 + q.reel.map_or(0, |r| r.n as u64));
        let b = q.body.take(&Hit { part, how, power: f("power", 30.0), cover: 0.0, place: Some([u, v]), touch: true }, &a_constitution(), &mut r);
        // (from here on as `Stage::shaken`)
        let force = b.depth.max(if how == How::Shock { 0.55 } else { 0.0 });
        let (s, c) = (u * std::f32::consts::TAU).sin_cos();
        let dir = glam::Vec3::new(-s, 0.0, c);
        q.reel = Some(Reel { part, how, force, t: 0.0, dir, n: q.reel.map_or(0, |r| r.n) + 1, at: q.body.place(part) });
        if b.numbed.is_some_and(|l| l >= 2) {
            q.knee = q.knee.max(1.2 + 1.8 * force);
        }
        let swept = matches!(how, How::Heavy | How::Blast | How::Force | How::Crush) && b.depth > 0.5 || how == How::Shot && b.depth > 0.75 || how == How::Shock && !part.is_limb() && q.body.shock > 0.7;
        if b.downed || b.killed || swept {
            q.down = if b.downed || b.killed { 3.0 + b.depth * 6.0 } else { 1.4 + b.depth * 2.0 };
        }
        let shove = match how { How::Force | How::Blast => 5.5, How::Heavy | How::Shot | How::Crush => 3.4, How::Shock => 0.7, How::Whip => 0.9, _ => 2.2 };
        q.vel += dir * (0.8 + shove * b.depth.min(1.0));
        if f("mark", 0.0) > 0.5 {
            let (marks, fresh) = (q.body.marks(), q.body.fresh().collect::<Vec<_>>());
            if let Some(mut l) = self.look.clone() {
                l.marks = marks;
                fresh.iter().for_each(|m| l.outfit.tear(m));
                self.set_look(l);
            }
        }
        force
    }
    /// What goes on in them whatever has been done to them: `limp` (left arm, right arm, left leg, right leg), `alight`,
    /// `chill`, `acid`, `ring`, `cringe`, each 0 .. 1; and of an android `fit` (current has hold of it), `smoke`, and what is
    /// torn: `torn_neck`, `torn_al`, `torn_ar`, `torn_ll`, `torn_lr`.
    #[func]
    fn suffer(&mut self, d: VarDictionary) {
        let f = |k: &str| d.get(k).and_then(|v| v.try_to::<f64>().ok()).map_or(0.0, |v| v as f32);
        self.trial.get_or_insert_default().woe = Woe { limp: [f("limp_al"), f("limp_ar"), f("limp_ll"), f("limp_lr")], alight: f("alight"), chill: f("chill"), acid: f("acid"), ring: f("ring"), cringe: f("cringe"), fit: f("fit"), torn: [f("torn_neck"), 0.0, f("torn_al"), f("torn_ar"), f("torn_ll"), f("torn_lr")], smoke: f("smoke") };
    }
    #[func]
    fn harms() -> PackedStringArray {
        How::ALL.iter().map(|h| GString::from(&format!("{h:?}").to_lowercase())).collect::<Vec<_>>().into()
    }

    /// Give them a weapon: `story` one that is told of, or `maker`, `class`, `grade` and `seed`. Its name comes back.
    #[func]
    fn take_arms(&mut self, d: VarDictionary) -> GString {
        let st = |k: &str| d.get(k).map(|v| v.to_string()).unwrap_or_default();
        let n = |k: &str, or: i64| st(k).parse::<i64>().unwrap_or(or);
        let p = crate::arms::made(&st("story"), &st("maker"), &st("class"), n("grade", 2) as u8, n("seed", 1) as u64);
        let Some(p) = p else { return GString::from("nobody makes those") };
        self.armed = Some(bloom_core::anim::wield::Grasp::of(p));
        GString::from(&p.facts().name)
    }
    /// What they are doing with it: `what`, `t`, `of`, `at`, `charge`, `heat`, `need`, `manner`, `left`, `sure`.
    #[func]
    fn wield(&mut self, d: VarDictionary) {
        use bloom_core::anim::wield::Do;
        let f = |k: &str, or: f32| d.get(k).and_then(|v| v.try_to::<f64>().ok().or_else(|| v.try_to::<i64>().ok().map(|i| i as f64))).map_or(or, |v| v as f32);
        self.view = d.get("eye").and_then(|v| v.try_to::<Vector3>().ok()).map(|e| bloom_core::anim::wield::View { eye: conv::g3(e) * 32.0, sight: f("sight", 0.0), turn: [0.0; 2], run: f("run", 0.0) });
        let Some(g) = &mut self.armed else { return };
        g.what = match d.get("what").map(|v| v.to_string()).unwrap_or_default().as_str() {
            "draw" => Do::Draw, "stow" => Do::Stow, "ready" => Do::Ready, "aim" => Do::Aim, "fire" => Do::Fire, "load" => Do::Load, "clear" => Do::Clear, "charge" => Do::Charge, "warn" => Do::Warn, "block" => Do::Block,
            "admire" => Do::Admire, "puzzle" => Do::Puzzle, "offer" => Do::Offer, "swing" => Do::Swing(f("n", 0.0) as u8), _ => Do::Carry,
        };
        let w = g.piece.facts();
        (g.t, g.of) = (f("t", 0.0), f("of", 0.0));
        g.at = d.get("at").and_then(|v| v.try_to::<Vector3>().ok()).map(conv::g3);
        (g.charge, g.heat, g.sure) = (f("charge", 0.0), f("heat", 0.0), f("sure", 0.9));
        g.need = f("need", w.load as f32) as u8;
        g.load = f("load", w.load as f32) as u16;
        (g.manner, g.left) = (f("manner", 0.0) as u8, f("left", 0.0) > 0.5);
        g.shots = f("shots", g.shots as f32) as u32;
        g.blood = f("blood", 0.0);
    }
    /// Draw it where the hands have it by now, at once.
    #[func]
    fn show_arms(&mut self, lens: Vector2) {
        let s = self.anim.as_ref().and_then(|a| a.weapon()).cloned();
        let mut on = self.to_gd().upcast::<Node3D>();
        let mut arm = std::mem::take(&mut self.arm);
        let layer = self.layer;
        {
            let _guard = self.base_mut();
            arm.show(&mut on, s.as_ref(), Vector4::new(0.0, 0.0, 0.0, 1.0), lens, layer, true);
        }
        self.arm = arm;
    }
    /// Where the end of what they hold is, which way that looks, where cases come out of it, and between which points
    /// sparks jump: all in the space of their feet.
    #[func]
    fn arm_points(&self) -> VarDictionary {
        if self.arm.piece().is_none() {
            return VarDictionary::new();
        }
        let v: VarArray = self.arm.prongs.iter().flat_map(|p| p.map(|v| conv::v3(v).to_variant())).collect();
        vdict! { "muzzle" => conv::v3(self.arm.muzzle), "way" => conv::v3(self.arm.way), "eject" => conv::v3(self.arm.eject), "prongs" => &v }
    }
    /// And what it is, in few words.
    #[func]
    fn what_arms(&self) -> VarDictionary {
        self.armed.map(|g| crate::arms::brief(&g.piece)).unwrap_or_default()
    }
    /// The colour of what has been done to them, for the studio: `how` the last blow was, `t` seconds ago, and what has
    /// not passed off yet.
    #[func]
    fn blown(&mut self, how: i64, force: f32, t: f32, woe: VarDictionary) {
        use bloom_core::anim::reel::{Reel, Woe};
        let f = |k: &str| woe.get(k).and_then(|v| v.try_to::<f64>().ok()).unwrap_or(0.0) as f32;
        let e = Woe { alight: f("alight"), chill: f("chill"), acid: f("acid"), ..Default::default() };
        let how = bloom_core::life::item::How::ALL.get(how as usize).copied();
        let r = how.map(|how| Reel { part: bloom_core::life::med::Part::Chest, how, force, t, dir: glam::Vec3::Z, n: 1, at: [0.0, 0.5] });
        self.wash(crate::blaze::wash(&e, r.as_ref()));
    }
    /// Keep only the arms, seen through a longer lens: one's own.
    #[func]
    fn only_arms(&mut self, lens: Vector2) {
        self.inset = lens;
        if let (Some(mut p), Some(l)) = (self.person.take(), self.look.take()) {
            NpcRig::trim(&mut p, |b| [B::FArmL, B::FArmR, B::UArmL, B::UArmR].iter().any(|r| build::descends(b, *r)));
            if let Some(mut i) = self.inst.take() {
                i.queue_free();
            }
            self.wear(p, l);
        }
    }

    /// Strike a named bone from a direction, as a bullet or fist would.
    #[func]
    fn strike(&mut self, bone: GString, dir: Vector3, force: f32) {
        if let Some(a) = &mut self.anim {
            if let Some(i) = NAMES.iter().position(|n| *n == bone.to_string()) {
                let b = B::from_index(i);
                a.hit(b, conv::g3(dir), force);
                a.clutch(b, dir.z > 0.0, 3.0);
            }
        }
    }

    #[func]
    fn acts() -> PackedStringArray {
        Act::ALL.iter().map(|a| GString::from(a.name())).collect::<Vec<_>>().into()
    }

    #[func]
    fn triangles(&self) -> i32 {
        self.person.as_ref().map_or(0, |p| (p.body.idx.len() + p.face.idx.len()) as i32 / 3)
    }
}

pub fn harm_of(n: &str) -> Option<How> {
    How::ALL.iter().copied().find(|h| format!("{h:?}").eq_ignore_ascii_case(n))
}
/// `forearm_l`, `thigh_r`, `chest`; and what is struck from behind: `back`, `loins`, `seat`, `nape`.
pub fn part_of(n: &str) -> Option<(Part, bool)> {
    let q = n.to_lowercase().replace('_', "").replace("upperarm", "uparm");
    let behind = match q.as_str() { "back" => Some(Part::Chest), "loins" => Some(Part::Belly), "seat" => Some(Part::Hips), "nape" => Some(Part::Neck), _ => None };
    behind.map(|p| (p, true)).or_else(|| Part::ALL.iter().copied().find(|p| format!("{p:?}").eq_ignore_ascii_case(&q)).map(|p| (p, false)))
}
/// Somebody of middling health, for the studio.
fn a_constitution() -> bloom_core::genome::Med {
    Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut Rng::new(3))).med
}

// ------------------------------------------------------------------ in a press (`pressed.rs`, `droid::pressed`)

impl NpcRig {
    /// They are to go into a press, and will be so and so when it has done with them. Somebody else works that out while they are still on the way: some tenths
    /// of a second. (Whoever is a block already is not pressed again.)
    pub fn press_soon(&mut self, due: Due) {
        if self.pressing.as_ref().is_some_and(|p| p.due == due) || self.figure().is_none_or(|f| f.pressed.is_some()) {
            return;
        }
        self.press_off();
        self.pressing = self.person.as_ref().map(|p| Box::new(Pressing::soon(p, due)));
    }
    /// Is that ready? `wait`: stand still until it is (for the studio).
    pub fn press_ready(&mut self, wait: bool) -> bool {
        self.pressing.as_mut().is_some_and(|p| p.ready(wait))
    }
    /// The walls, the jaws, the rolls or the flames as they stand just now (`Held::crush`; nothing, if there are none), and how far they have been folded up
    /// (`Held::fold`). `own`: from the metres of the machine to their own. After they have been posed, and before `show`. False as long as it is not ready.
    pub fn press(&mut self, c: Option<&Crush>, fold: f32, own: &glam::Affine3A) -> bool {
        let (Some(p), Some(inst), Some(skel)) = (&mut self.pressing, &mut self.inst, self.skel) else { return false };
        match c {
            Some(c) => p.walls(inst, skel, c, fold, own),
            None => { p.off(inst, skel); false }
        }
    }
    /// Nobody is going to press them after all.
    pub fn press_off(&mut self) {
        if let (Some(mut p), Some(inst), Some(skel)) = (self.pressing.take(), &mut self.inst, self.skel) {
            p.off(inst, skel);
        }
    }
}

#[godot_api(secondary)]
impl NpcRig {
    /// For the studio: in a press, so far along (`k`, 0 .. 1), by what is done there: `how` one of cube, plate, slag, strips; `side`, `much`, `press_seed`, `lot`. Says where
    /// the middle of the chamber is, in the space they stand in, and half the way between its walls.
    #[func]
    fn press_show(&mut self, o: VarDictionary) -> VarDictionary {
        let n = |k: &str, d: f32| o.get(k).and_then(|v| v.to_string().parse::<f32>().ok()).unwrap_or(d);
        let how = o.get("how").and_then(|v| Pressure::by_name(&v.to_string())).unwrap_or(Pressure::Cube);
        let (k, much, seed) = (n("k", 1.0), n("much", 0.5), n("press_seed", 1.0) as u32);
        let Some(size) = self.figure().map(|f| bloom_core::droid::pressed::size_of(f, how, glam::Vec3::splat(n("side", 0.0)), much, seed)) else { return VarDictionary::new() };
        self.press_soon(Due { how, size, much, seed, lot: Some(n("lot", 0.0) as u32).filter(|l| *l > 0) });
        self.press_ready(true);
        let Some((h, s)) = self.pressing.as_ref().and_then(|p| p.done()).map(|r| (r.far.half, r.far.shut)) else { return VarDictionary::new() };
        let over = |a: f32, b: f32| ((k - a) / (b - a)).clamp(0.0, 1.0);
        let to = |a: f32, b: f32, i: usize| h[i] * 1.25 + (s[i] - h[i] * 1.25) * over(a, b);
        let mut c = Crush { room: glam::Affine3A::from_translation(glam::Vec3::Y * (h.y + 0.05)), from: h, now: glam::Vec3::splat(9.0), fill: 0.0, nip: None, heat: 0.0, line: -9.0, through: false, torn: 0.0 };
        match how {
            Pressure::Cube => (c.now, c.fill) = (glam::Vec3::new(to(0.30, 0.55, 0), to(0.55, 0.86, 1), to(0.42, 0.68, 2)), over(0.80, 1.0)),
            Pressure::Slag => (c.now, c.heat, c.line) = (h + glam::Vec3::new(0.5, 0.0, 0.5), over(0.0, 0.2), h.y * (2.0 * much * over(0.1, 1.0) - 1.0)),
            // (they come through feet first)
            _ => (c.now.z, c.fill, c.nip, c.through, c.torn) = (size.z * 0.5, 1.0, Some((h.y * 1.08 * (2.0 * over(0.1, 0.95) - 1.0), 0.9)), true, if how == Pressure::Strips { 0.042 } else { 0.0 }),
        }
        self.press(Some(&c), over(0.0, 0.30), &glam::Affine3A::IDENTITY);
        self.apply();
        vdict! { "mid" => conv::v3(c.room.translation.into()), "now" => conv::v3(c.now), "half" => conv::v3(h), "nip" => c.nip.map_or(-9.0, |n| n.0) }
    }
}
