//! `NpcRig`: one visible person.
//!
//! The mesh is skinned through a rendering-server skeleton that Rust writes to
//! directly, so there is no per-bone scene-tree cost.

use crate::conv;
use bloom_core::anim::{Act, Animator, Drive, Stance, Style};
use bloom_core::anim::expr::Signs;
use bloom_core::body::build::{self, Mark, MarkKind, PersonLook, PersonMesh};
use bloom_core::mood::Mood;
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
    pub anim: Option<Animator>,
    shadow: Option<godot::classes::geometry_instance_3d::ShadowCastingSetting>,
    /// how high the top of them is when they stand, hat and all, in blocks
    pub top: f32,
    #[init(val = 1)]
    pub layer: u32,
    #[init(val = Vector2::new(1.0, 0.0))]
    pub inset: Vector2,
    /// for the studio: a weapon to hold, and an eye to hold it up to
    pub armed: Option<bloom_core::anim::wield::Grasp>,
    pub view: Option<bloom_core::anim::wield::View>,
    pub arm: crate::arms::Arm,
    washed: Vector4,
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
        self.wear(build::build(&look), look);
    }

    /// The materials everyone is drawn with.
    pub fn dress_defaults(&mut self) {
        let mut v = crate::kept::materials("person", || {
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
        });
        let (b, a) = (v.remove(1), v.remove(0));
        self.body_material = Some(a);
        self.face_material = Some(b);
    }

    /// Put on a body that was made elsewhere.
    pub fn wear(&mut self, p: PersonMesh, look: PersonLook) {
        let mut mesh = ArrayMesh::new_gd();
        conv::add_skinned(&mut mesh, &p.body);
        if !p.face.idx.is_empty() {
            conv::add_skinned(&mut mesh, &p.face);
        }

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
        if let Some(m) = self.face_material.as_ref().filter(|_| !p.face.idx.is_empty()) {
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
        self.face_tex = Some(ft);
        self.face_key = self.face.key();
        self.top = p.body.pos.iter().map(|q| q[1]).fold(0.0, f32::max);
        self.person = Some(p);
        self.look = Some(look);
        self.apply();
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
                i.set_layer_mask(m);
            }
        }
    }

    /// Take the pose of another body of the same build.
    pub fn mimic(&mut self, fr: &Frames) {
        if let (Some(p), Some(s)) = (&self.person, self.skel) {
            let mut rs = RenderingServer::singleton();
            for i in 0..NB {
                rs.skeleton_bone_set_transform(s, i as i32, conv::xf(&fr.skin(&p.rest, i), 1.0 / 32.0));
            }
        }
    }

    /// Pose the body; repaint the face only if anyone is close enough to read it.
    pub fn show(&mut self, close: bool) {
        if close {
            if let Some(a) = &self.anim {
                self.face = a.face;
            }
        }
        self.apply();
    }

    /// Push the current pose and face to the renderer.
    pub fn apply(&mut self) {
        let Some(p) = &self.person else { return };
        let Some(skel) = self.skel else { return };
        let fr = match &self.anim {
            Some(a) => a.frames.clone(),
            None => Frames::solve(&p.rest, &self.pose),
        };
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
        l.makeup = if male { 0.0 } else { r.f32() * wealth };
        self.set_look(l);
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

    /// The standard character after a very bad day: one of every kind of wound, `heal` of
    /// the way to being a scar.
    #[func]
    fn build_marked(&mut self, heal: f32, bare: bool) {
        self.build_reference();
        let Some(mut l) = self.look.clone() else { return };
        let kinds = [MarkKind::Bullet, MarkKind::Slash, MarkKind::Bruise, MarkKind::Burn, MarkKind::Bite, MarkKind::Shock, MarkKind::Suture, MarkKind::Graft, MarkKind::Tattoo, MarkKind::Barcode];
        for (i, k) in kinds.into_iter().enumerate() {
            for (j, (part, x, y)) in [(0u8, 3 + (i as i16 * 5) % 9, 3 + (i as i16 * 7) % 12), (3 + i as u8 % 2, 2, 3 + (i as i16 * 5) % 15), (1 + i as u8 % 2, 3, 7 + (i as i16 * 7) % 17)].into_iter().enumerate() {
                l.marks.push(Mark { part, x, y, kind: k, size: 1.2 + 0.3 * j as f32, heal, seed: (i * 7 + j) as u32 });
            }
        }
        if bare {
            for s in [wardrobe::Slot::OuterTop, wardrobe::Slot::Jacket, wardrobe::Slot::OuterBottom] {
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
        a.update(
            dt,
            &Drive {
                pos: v("pos").unwrap_or_default(),
                yaw: f("yaw", 0.0),
                vel: v("vel").unwrap_or_default(),
                stance,
                act: Act::from_name(&st("act")),
                rate: f("rate", 1.0),
                tgt: v("tgt"),
                gaze: v("gaze"),
                mood,
                signs,
                talk: f("talk", 0.0),
                hurt: [f("hurt_head", 0.0), f("hurt_torso", 0.0), f("hurt_larm", 0.0), f("hurt_rarm", 0.0), f("hurt_lleg", 0.0), f("hurt_rleg", 0.0)],
                shock: f("shock", 0.0),
                seat: f("seat", 0.45),
                wind: v("wind").unwrap_or_default(),
                hold: [0, hold],
                arm: self.armed.as_ref(),
                view: self.view,
                reel: None,
                woe: Default::default(),
                ground: &flat,
            },
        );
        self.face = a.face;
        self.apply();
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
        let Some(g) = &mut self.armed else { return };
        let f = |k: &str, or: f32| d.get(k).and_then(|v| v.try_to::<f64>().ok().or_else(|| v.try_to::<i64>().ok().map(|i| i as f64))).map_or(or, |v| v as f32);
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
        self.view = d.get("eye").and_then(|v| v.try_to::<Vector3>().ok()).map(|e| bloom_core::anim::wield::View { eye: conv::g3(e) * 32.0, sight: f("sight", 0.0), turn: [0.0; 2], run: f("run", 0.0) });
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
        let r = how.map(|how| Reel { part: bloom_core::life::med::Part::Chest, how, force, t, dir: glam::Vec3::Z, n: 1 });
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
