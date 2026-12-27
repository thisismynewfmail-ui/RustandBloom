//! Vehicles on screen: the pieces of `world/wheels.rs` hung on one another and moved.
//!
//! The simulation says twenty times a second where a vehicle is and what its wheels are doing;
//! between two such words everything is carried on smoothly here. One that stands about with
//! nobody near is drawn in one piece.

use crate::conv;
use bloom_core::anim::{Animator, Stance};
use bloom_core::life::drive::{How, Make, Power, Shape, Vid};
use bloom_core::life::live::wrap;
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::props::{Quad, Q_BLEND};
use bloom_core::world::wheels::{self, Dress, Joint, INSIDE};
use glam::{Mat3, Quat, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::{light_3d, ArrayMesh, MeshInstance3D, ShaderMaterial, SpotLight3D};
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::f32::consts::TAU;
use std::sync::Arc;

/// Lacquer and iron, and glass.
fn materials() -> Vec<Gd<ShaderMaterial>> {
    crate::kept::materials("wheels", || {
        let tiles = crate::terrain::BloomTerrain::textures();
        ["wheels", "wheels_glass"]
            .map(|n| {
                let mut m = crate::world::shader(&format!("res://shaders/{n}.gdshader"));
                if let Some(t) = &tiles {
                    m.set_shader_parameter("tiles", &t.to_variant());
                }
                m
            })
            .to_vec()
    })
}

/// Quads as the coachwork shader wants them. `at` is where this piece sits in the whole.
fn mesh(quads: &[Quad], at: Vec3, half: f32) -> Gd<ArrayMesh> {
    let mats = materials();
    let mut am = ArrayMesh::new_gd();
    for glass in [false, true] {
        let v: Vec<(usize, &Quad)> = quads.iter().enumerate().filter(|q| (q.1.flags & Q_BLEND != 0) == glass).collect();
        if v.is_empty() {
            continue;
        }
        let n = v.len() * 4;
        let (mut pos, mut nrm, mut uv, mut uv2) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
        let (mut col, mut info, mut tint) = (Vec::with_capacity(n), Vec::with_capacity(n * 4), Vec::with_capacity(n * 4));
        let mut idx = Vec::with_capacity(v.len() * 6);
        for (i, q) in v {
            let (w, h) = ((q.p[3] - q.p[0]).length().max((q.p[2] - q.p[1]).length()), (q.p[1] - q.p[0]).length().max((q.p[2] - q.p[3]).length()));
            let mid = (q.p[0] + q.p[1] + q.p[2] + q.p[3]) * 0.25 + at;
            // (clockwise from in front, as the engine has it)
            let b = pos.len() as i32;
            idx.extend([b, b + 2, b + 1, b, b + 3, b + 2]);
            for (k, e) in [(0.0, 0.0), (0.0, h), (w, h), (w, 0.0)].into_iter().enumerate() {
                pos.push(conv::v3(q.p[k] / 32.0));
                nrm.push(conv::v3(q.n));
                uv.push(Vector2::new(q.uv[k].x, q.uv[k].y));
                uv2.push(Vector2::new(e.0, e.1));
                let y = (q.p[k].y + at.y) / 32.0;
                col.push(Color::from_rgba(w.min(255.0) / 255.0, h.min(255.0) / 255.0, (y * 0.25).clamp(0.0, 1.0), ((mid.z / half + 1.0) * 0.5).clamp(0.0, 1.0)));
                info.extend([q.layer as u8, (q.layer >> 8) as u8, q.flags, (i * 37 % 251) as u8]);
                tint.extend([q.tint[0], q.tint[1], q.tint[2], 255]);
            }
        }
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(pos).to_variant());
        a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(nrm).to_variant());
        a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(uv).to_variant());
        a.set(ArrayType::TEX_UV2.ord() as usize, &PackedVector2Array::from(uv2).to_variant());
        a.set(ArrayType::COLOR.ord() as usize, &PackedColorArray::from(col).to_variant());
        a.set(ArrayType::CUSTOM0.ord() as usize, &PackedByteArray::from(info).to_variant());
        a.set(ArrayType::CUSTOM1.ord() as usize, &PackedByteArray::from(tint).to_variant());
        a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(idx).to_variant());
        let u8n = ArrayCustomFormat::RGBA8_UNORM.ord() as u64;
        let flags = (u8n << ArrayFormat::CUSTOM0_SHIFT.ord()) | (u8n << ArrayFormat::CUSTOM1_SHIFT.ord());
        am.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a.upcast_any_array()).flags(ArrayFormat::from_ord(flags)).done();
        let s = am.get_surface_count() - 1;
        am.surface_set_material(s, &mats[glass as usize]);
    }
    am
}

fn node(m: &Gd<ArrayMesh>) -> Gd<MeshInstance3D> {
    let mut n = MeshInstance3D::new_alloc();
    n.set_mesh(m);
    n
}

fn transform(at: Vec3, q: Quat) -> Transform3D {
    let m = Mat3::from_quat(q);
    Transform3D::new(Basis::from_cols(conv::v3(m.x_axis), conv::v3(m.y_axis), conv::v3(m.z_axis)), conv::v3(at))
}

struct Part {
    joint: Joint,
    /// metres, and how far it leans
    at: Vec3,
    tilt: f32,
    node: Gd<MeshInstance3D>,
}

struct Doll {
    node: Gd<Node3D>,
    dress: Dress,
    parts: Vec<Part>,
    whole: Option<Gd<MeshInstance3D>>,
    /// every joint moves, or all of it is one mesh
    apart: bool,
    beams: Option<Gd<SpotLight3D>>,
    was: Shape,
    now: Shape,
    at: f64,
    told: [Vector4; 3],
    snow: f32,
    beat: u32,
    /// puffs due: exhaust, chimney or bonnet, and whatever the wheels throw up
    owed: [f32; 3],
    /// the colour of the ground behind it, and how loose that is
    under: ([f32; 3], f32),
    /// the last stroke of the oars that was heard
    stroke: f32,
    /// where it was drawn last
    pos: Vec3,
    turn: Quat,
}

/// How somebody sits in one of them at this instant.
pub struct Perch {
    /// the body's own space, in the world
    pub node: Transform3D,
    pub pos: Vec3,
    pub yaw: f32,
    pub turn: Quat,
    pub stance: Stance,
    pub seat: f32,
    /// where the hands go, left and right, and how tightly they close; in texels of that space
    hands: Option<([Vec3; 2], f32)>,
    feet: Option<[Vec3; 2]>,
    bow: f32,
    pub how: How,
}
impl Perch {
    /// Put hands and feet where they belong, after everything else has had its say.
    pub fn hold(&self, a: &mut Animator) {
        if self.bow != 0.0 {
            a.stoop(self.bow);
        }
        if let Some((h, grip)) = self.hands {
            a.present(false, h[0], 1.0, grip);
            a.present(true, h[1], 1.0, grip);
        }
        if let Some(f) = self.feet {
            a.tread(false, f[0], 1.0);
            a.tread(true, f[1], 1.0);
        }
    }
    /// The floor under the feet, whatever is under the wheels.
    pub fn floor(&self) -> (f32, Vec3) {
        (self.pos.y, Vec3::Y)
    }
}

/// What there is to hear of one: which, where, and each sound with its pitch and how loud.
pub struct Heard {
    pub id: Vid,
    pub at: Vec3,
    pub loud: f32,
    pub v: Vec<(&'static str, f32, f32)>,
}

/// What the weather is doing round them.
#[derive(Clone, Copy, Default)]
pub struct Air {
    pub wind: Vec3,
    pub rain: f32,
    /// 0 mild .. 1 breath freezes
    pub cold: f32,
}

#[derive(Default)]
pub struct Yard {
    dolls: FxHashMap<Vid, Doll>,
    latest: FxHashMap<Vid, Shape>,
    fumes: crate::fumes::Fumes,
    /// one-off noises since last asked: which, where, how loud
    pub noise: Vec<(&'static str, Vec3, f32)>,
    clock: f64,
    /// when the last word came, when it was due, and how far apart they come
    word: f64,
    due: f64,
    gap: f32,
    /// the one with the player in it is never drawn in one piece
    pub mine: Vid,
    /// it has been moved on already, for this picture
    ahead: bool,
}

/// How a back opens, radians: up like a lid or down like a drawbridge.
fn back(make: Make) -> f32 {
    match make {
        Make::City | Make::Estate => -1.35,
        Make::Taxi | Make::Cruiser => -1.05,
        _ => 1.5,
    }
}

impl Doll {
    fn new(s: &Shape) -> Doll {
        let node = Node3D::new_alloc();
        let mut d = Doll { node, dress: s.dress, parts: vec![], whole: None, apart: false, beams: None, was: s.clone(), now: s.clone(), at: 0.0, told: [Vector4::new(9.0, 9.0, 9.0, 9.0); 3], snow: -1.0, owed: [0.0; 3], under: ([0.5; 3], 0.0), stroke: -1.0, beat: s.id % 8, pos: s.pos, turn: Quat::IDENTITY };
        d.build(true);
        d
    }
    fn half(&self) -> f32 {
        self.dress.make.spec().half().z * 32.0
    }
    /// Make the meshes afresh, in pieces or in one.
    fn build(&mut self, whole: bool) {
        for mut p in self.parts.drain(..) {
            p.node.queue_free();
        }
        if let Some(mut w) = self.whole.take() {
            w.queue_free();
        }
        let v = wheels::build(&self.dress);
        self.apart = !whole;
        self.told = [Vector4::new(9.0, 9.0, 9.0, 9.0); 3];
        self.snow = -1.0;
        let half = self.half();
        if whole {
            let mut all = vec![];
            for p in v.into_iter().filter(|p| p.joint != Joint::Reins) {
                let t = Quat::from_rotation_x(p.tilt);
                all.extend(p.quads.into_iter().map(|mut q| {
                    q.p.iter_mut().for_each(|v| *v = p.at + t * *v);
                    q.n = t * q.n;
                    q
                }));
            }
            let m = node(&mesh(&all, Vec3::ZERO, half));
            self.node.add_child(&m);
            self.whole = Some(m);
        } else {
            for p in v {
                let mut n = node(&mesh(&p.quads, p.at, half));
                // the needles and what is indoors throw no shadow worth drawing
                if p.quads.iter().all(|q| q.flags & INSIDE != 0) {
                    n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                }
                self.node.add_child(&n);
                self.parts.push(Part { joint: p.joint, at: p.at / 32.0, tilt: p.tilt, node: n });
            }
        }
    }
    /// Where it is and how it lies, so far along between two words.
    fn stands(&self, k: f32) -> (Vec3, Quat) {
        let turn = |s: &Shape, y: f32| Quat::from_rotation_y(y) * Quat::from_rotation_x(s.pitch) * Quat::from_rotation_z(s.roll);
        let yaw = self.was.yaw + wrap(self.now.yaw - self.was.yaw) * k;
        (self.was.pos.lerp(self.now.pos, k), turn(&self.was, yaw).slerp(turn(&self.now, yaw), k))
    }
    fn meshes(&mut self) -> impl Iterator<Item = &mut Gd<MeshInstance3D>> {
        self.parts.iter_mut().map(|p| &mut p.node).chain(self.whole.as_mut())
    }
    fn tell(&mut self, k: usize, name: &str, v: Vector4) {
        if (self.told[k] - v).length_squared() > 1e-5 {
            self.told[k] = v;
            self.meshes().for_each(|m| m.set_instance_shader_parameter(name, &v.to_variant()));
        }
    }
    /// Turn every joint to where it belongs.
    fn pose(&mut self, s: &Shape, k: f32) {
        let (a, b) = (&self.was, s);
        let mix = |x: f32, y: f32| x + (y - x) * k;
        let make = self.dress.make;
        let spec = make.spec();
        let steer = mix(a.steer, b.steer);
        let rolled = [mix(a.rolled[0], b.rolled[0]), mix(a.rolled[1], b.rolled[1])];
        let turns = mix(a.turns, b.turns);
        let speed = mix(a.vel.length(), b.vel.length());
        let (stem, lean) = bloom_core::world::carts::stem_of(make);
        let fork = Quat::from_rotation_x(lean) * Quat::from_rotation_y(steer);
        let mut hub = Vec3::ZERO;
        for p in self.parts.iter().filter(|p| p.joint == Joint::Crank) {
            hub = p.at;
        }
        for p in &mut self.parts {
            let tilt = Quat::from_rotation_x(p.tilt);
            let (at, q) = match p.joint {
                Joint::Body | Joint::Beacon => (p.at, tilt),
                Joint::Wheel(i) => {
                    let r = spec.axle[3 + (i as usize / 2)].max(1.0) / 32.0;
                    let spin = Quat::from_rotation_x(-(rolled[i as usize / 2] / r) % TAU);
                    if spec.leans() && i == 0 {
                        (stem / 32.0 + fork * Quat::from_rotation_x(-lean) * (p.at - stem / 32.0), fork * Quat::from_rotation_x(-lean) * spin)
                    } else {
                        let sag = mix(a.sag[i as usize], b.sag[i as usize]);
                        let turn = if i < 2 { Quat::from_rotation_y(steer) } else { Quat::IDENTITY };
                        // (on a coach both front wheels turn about the middle of the axle)
                        let at = if spec.power == Power::Beast && i < 2 { let mid = Vec3::new(0.0, p.at.y, p.at.z); mid + turn * (p.at - mid) } else { p.at };
                        (at - Vec3::Y * sag, turn * spin)
                    }
                }
                Joint::Steer => (p.at, tilt * Quat::from_rotation_z(steer * if make == Make::SteamWagon { 9.0 } else { 6.5 })),
                Joint::Fork => (p.at, fork),
                Joint::Door(i) => {
                    let o = mix(a.open[i as usize], b.open[i as usize]);
                    (p.at, Quat::from_rotation_y(o * 1.15 * if i % 2 == 0 { -1.0 } else { 1.0 }))
                }
                Joint::Boot => (p.at, Quat::from_rotation_x(mix(a.open[4], b.open[4]) * back(make))),
                Joint::Leaf(i) => (p.at, Quat::from_rotation_y(mix(a.open[4], b.open[4]) * if i == 0 { -1.9 } else { 1.9 })),
                Joint::Hood => (p.at, Quat::from_rotation_x(mix(a.open[5], b.open[5]) * 0.9)),
                Joint::Crank => (p.at, Quat::from_rotation_x(-turns * TAU)),
                Joint::Pedal(_) => (hub + Quat::from_rotation_x(-turns * TAU) * (p.at - hub), Quat::IDENTITY),
                Joint::Oar(i) => {
                    let side = if i == 0 { -1.0 } else { 1.0 };
                    let (sweep, dip, feather) = stroke(turns, mix(a.oars[i as usize], b.oars[i as usize]));
                    (p.at, Quat::from_rotation_y(-side * sweep) * Quat::from_rotation_z(-side * dip) * Quat::from_rotation_x(feather))
                }
                Joint::Speed => (p.at, Quat::from_rotation_z(2.09 - 4.19 * (speed / spec.top[0] / 1.15).clamp(0.0, 1.0))),
                Joint::Fuel => (p.at, Quat::from_rotation_z(2.09 - 4.19 * b.fuel)),
                Joint::Fly => (p.at, Quat::from_rotation_x(-turns * TAU)),
                Joint::Rod => (p.at + Vec3::new(0.0, (turns * TAU).cos() - 1.0, (turns * TAU).sin()) * 0.16, Quat::IDENTITY),
                Joint::Shafts => (p.at, Quat::from_rotation_y(steer)),
                Joint::Reins => {
                    p.node.set_visible(b.reins);
                    (p.at, Quat::IDENTITY)
                }
            };
            p.node.set_transform(transform(at, q));
        }
    }
}

/// Where in its round an oar is: how far swung aft, how far the blade is down, and how it is
/// turned, for a phase in turns and how hard it is pulled.
pub fn stroke(turns: f32, pull: f32) -> (f32, f32, f32) {
    let a = turns.fract() * TAU * pull.signum();
    let k = pull.abs().min(1.0);
    // catch, drive, lift, back over the water
    let sweep = -a.cos() * 0.62;
    let dip = 0.10 + a.sin() * 0.24;
    let feather = (-a.sin()).max(0.0) * 1.3;
    // at rest the blades trail
    (0.95 + (sweep - 0.95) * k, 0.06 + (dip - 0.06) * k, 1.2 + (feather - 1.2) * k)
}

impl Yard {
    /// `v` is whoever moved or changed; `all` everybody there is, when that has been counted again.
    pub fn hear(&mut self, v: Vec<Shape>, all: Option<Vec<Vid>>) {
        // words come twenty times a second, but not to the beat. What is on screen keeps it, or
        // everything fast would tremble
        let since = (self.clock - self.word) as f32;
        self.word = self.clock;
        if self.gap == 0.0 {
            self.gap = 0.05;
        }
        self.gap += (since.clamp(0.02, 0.25) - self.gap) * 0.12;
        let due = self.due + self.gap as f64;
        self.due = if (self.clock - due).abs() < 0.045 { due + (self.clock - due) * 0.15 } else { self.clock };
        for s in v {
            if let Some(d) = self.dolls.get_mut(&s.id) {
                let far = (s.pos - d.now.pos).length() > 6.0;
                d.was = std::mem::replace(&mut d.now, s.clone());
                if far {
                    d.was = d.now.clone();
                }
                d.at = self.due;
            }
            self.latest.insert(s.id, s);
        }
        if let Some(all) = all {
            let here: rustc_hash::FxHashSet<Vid> = all.into_iter().collect();
            self.latest.retain(|id, _| here.contains(id));
            self.dolls.retain(|id, d| {
                let stay = here.contains(id);
                if !stay {
                    d.node.queue_free();
                }
                stay
            });
        }
    }

    /// Where nobody lives and nothing happens, what the builders left standing can be looked at all
    /// the same.
    pub fn exhibit(&mut self, store: &Store, cam: Vec3) {
        let (cx, cz) = ((cam.x.floor() as i32) >> 5, (cam.z.floor() as i32) >> 5);
        let mut fresh = vec![];
        for z in cz - 4..=cz + 4 {
            for x in cx - 4..=cx + 4 {
                let Some(c) = store.col(x, z) else { continue };
                let Some(c) = c.try_read() else { continue };
                fresh.extend(c.wheels.iter().filter(|q| !self.latest.contains_key(&q.id)).map(|q| bloom_core::life::drive::Vehicle::laid(q).shape()));
            }
        }
        if !fresh.is_empty() {
            self.hear(fresh, None);
        }
    }

    /// The one with the player in it goes first: the eye, the hands and the seat have to be where it
    /// is in this very picture, and not where it was in the last.
    pub fn carry(&mut self, dt: f32) {
        self.clock += dt as f64;
        self.ahead = true;
        let Some(d) = self.dolls.get(&self.mine) else { return };
        let k = self.along(d);
        if let Some(d) = self.dolls.get_mut(&self.mine) {
            (d.pos, d.turn) = d.stands(k);
        }
    }

    /// How far along between the last two words it is now.
    fn along(&self, d: &Doll) -> f32 {
        (((self.clock - d.at) as f32) / self.gap.max(0.02)).clamp(0.0, if d.now.still { 1.0 } else { 1.2 })
    }

    pub fn show(&mut self, dt: f32, cam: Vec3, night: f32, air: Air, parent: &mut Gd<Node3D>, store: &Arc<Store>, frozen: bool) {
        let ahead = std::mem::take(&mut self.ahead);
        if !ahead {
            self.clock += dt as f64;
        }
        // one new body a frame is plenty
        let new = self.latest.values().filter(|s| !self.dolls.contains_key(&s.id)).min_by(|a, b| (a.pos - cam).length_squared().total_cmp(&(b.pos - cam).length_squared())).cloned();
        if let Some(s) = new {
            let mut d = Doll::new(&s);
            d.at = self.clock;
            parent.add_child(&d.node);
            self.dolls.insert(s.id, d);
        }
        if frozen {
            return;
        }
        let mut r = Reader::new(store);
        // one rebuild a frame as well, except for whatever the player sits in
        let mut built = false;
        for (id, d) in &mut self.dolls {
            let mine = *id == self.mine;
            let k = (((self.clock - d.at) as f32) / self.gap.max(0.02)).clamp(0.0, if d.now.still { 1.0 } else { 1.2 });
            let now = d.now.clone();
            let (pos, q) = if mine && ahead { (d.pos, d.turn) } else { d.stands(k) };
            let far = (pos - cam).length();
            d.beat += 1;
            if far > 150.0 {
                d.node.set_visible(far < 260.0);
                if d.beat % 16 != 0 {
                    continue;
                }
            }
            d.node.set_visible(true);
            let stirs = !now.still || now.open.iter().any(|o| *o > 0.01) || d.was.open.iter().any(|o| *o > 0.01) || now.running;
            let apart = mine || stirs && far < 95.0 || far < 9.0;
            // (once taken apart it stays so until one is well away)
            let apart = apart || d.apart && far < 24.0 && !now.still;
            if (d.dress != now.dress || d.apart != apart) && (!built || mine) {
                built = true;
                d.dress = now.dress;
                d.build(!apart);
            }
            (d.pos, d.turn) = (pos, q);
            d.node.set_transform(transform(pos, q));
            if d.apart {
                d.pose(&now, k);
            }
            if d.beat % 8 == 1 || d.snow < 0.0 {
                let p = pos + Vec3::Y * 1.3;
                let l = r.light(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
                let q = |s: u32| (l >> s & 15) as f32 / 15.0;
                d.tell(0, "cell_light", Vector4::new(q(8), q(4), q(0), q(12)));
                let seed = (now.dress.seed % 977) as f32 / 977.0;
                d.tell(2, "worn", Vector4::new(now.worn[0], now.worn[1], now.worn[2], seed));
                let snow = (d.snow.max(0.0) + if now.still { 0.02 } else { -0.10 }).clamp(0.0, 1.0);
                if (snow - d.snow).abs() > 0.001 {
                    d.snow = snow;
                    d.meshes().for_each(|m| m.set_instance_shader_parameter("stood", &snow.to_variant()));
                }
            }
            // ---- what is under it, and what comes out of it
            if far < 70.0 {
                if d.beat % 8 == 2 {
                    let p = pos + q * Vec3::new(0.0, 0.0, d.dress.make.spec().axle[1] / 32.0);
                    d.under = r.known(p.x.floor() as i32, (p.y - 0.3).floor() as i32, p.z.floor() as i32).map_or(([0.5; 3], 0.0), |s| {
                        let b = &bloom_core::world::block::fast()[bloom_core::world::block::id(s) as usize];
                        let c = bloom_core::world::tex::mean(b.layers[0]);
                        ([c.0, c.1, c.2].map(|v| v as f32 / 255.0), bloom_core::life::drive::skin(s).soft)
                    });
                }
                trail(d, dt, air, &mut self.fumes);
                // the blades go in at the beginning of every stroke
                let pull = now.oars[0].abs().max(now.oars[1].abs());
                if pull > 0.2 && now.turns.floor() != d.was.turns.floor() && d.stroke != now.turns.floor() {
                    d.stroke = now.turns.floor();
                    self.noise.push(("oar", pos, 0.35 + 0.3 * pull));
                }
            }
            let [h, t, s, b] = now.lamps;
            d.tell(1, "lamps", Vector4::new(h, t, s, b));
            // ---- what the lamps throw on the road
            let lit = h > 0.0 && far < 70.0;
            if lit && d.beams.is_none() {
                let spec = d.dress.make.spec();
                let mut l = SpotLight3D::new_alloc();
                l.set_color(if spec.motor() { Color::from_rgb(1.0, 0.93, 0.78) } else { Color::from_rgb(1.0, 0.76, 0.42) });
                let (y, z) = if spec.power == Power::Motor { (0.75, -spec.half().z - 0.05) } else { (1.15, -spec.half().z * 0.8) };
                l.set_position(Vector3::new(0.0, y, z));
                l.set_rotation(Vector3::new(-0.10, 0.0, 0.0));
                d.node.add_child(&l);
                d.beams = Some(l);
            }
            let motor = d.dress.make.spec().power == Power::Motor;
            if let Some(l) = &mut d.beams {
                l.set_visible(lit);
                if lit {
                    let full = h > 1.5;
                    l.set_param(light_3d::Param::RANGE, if !motor { 13.0 } else if full { 48.0 } else { 30.0 });
                    l.set_param(light_3d::Param::SPOT_ANGLE, if !motor { 62.0 } else { 36.0 });
                    l.set_param(light_3d::Param::SPOT_ATTENUATION, 0.8);
                    l.set_param(light_3d::Param::ATTENUATION, 0.7);
                    // (by day nobody can tell whether they are on)
                    l.set_param(light_3d::Param::ENERGY, if motor { 5.0 + 5.0 * full as u8 as f32 } else { 2.4 } * (0.12 + 0.88 * night));
                    l.set_shadow(mine || far < 18.0);
                }
            }
        }
        self.fumes.show(dt, air.wind, parent);
    }

    /// How somebody in one of its seats sits at this moment.
    pub fn perch(&self, id: Vid, seat: usize) -> Option<Perch> {
        let d = self.dolls.get(&id)?;
        let k = self.along(d);
        let mix = |a: f32, b: f32| a + (b - a) * k;
        let (make, culture) = (d.dress.make, d.dress.culture);
        let spec = make.spec();
        let s = spec.seat(seat, culture);
        let (steer, turns) = (mix(d.was.steer, d.now.steer), mix(d.was.turns, d.now.turns));
        let own = if s.back { std::f32::consts::PI } else { 0.0 };
        let at = Vec3::from(s.at) + Vec3::Y * 0.5;
        let (turn, pos) = if s.how == How::Shafts {
            // on their own feet, upright whatever the cart does
            let yaw = d.was.yaw + wrap(d.now.yaw - d.was.yaw) * k;
            let q = Quat::from_rotation_y(yaw);
            let p = d.pos + q * at / 32.0;
            (q, Vec3::new(p.x, d.pos.y + mix(d.was.front, d.now.front), p.z))
        } else {
            (d.turn * Quat::from_rotation_y(own), d.pos + d.turn * at / 32.0)
        };
        let f = turn * Vec3::NEG_Z;
        let yaw = bloom_core::life::live::yaw_of(Vec3::new(f.x, 0.0, f.z));
        // from the vehicle's texels into the body's
        let here = |p: Vec3| Quat::from_rotation_y(-own) * (p - at);
        let (stem, lean) = bloom_core::world::carts::stem_of(make);
        let bars = |make: Make| {
            let g = bloom_core::world::carts::grips(make);
            [-1.0f32, 1.0].map(|q| here(stem + Quat::from_rotation_x(lean) * Quat::from_rotation_y(steer) * Vec3::new(q * (g.x + 0.8), g.y, g.z)))
        };
        let (mut hands, mut feet, mut bow) = (None, None, 0.0);
        let mut stance = Stance::Sit;
        match s.how {
            How::Wheel => {
                if let Some((c, tilt, r)) = wheels::helm_at(make, culture) {
                    // hand over hand: they never go further round than is comfortable
                    let a = (steer * 3.0).clamp(-0.8, 0.8);
                    let on = |t: f32| here(c + Quat::from_rotation_x(tilt) * Quat::from_rotation_z(a) * Vec3::new(t.sin() * r, t.cos() * r, 1.4));
                    hands = Some(([on(-1.25), on(1.25)], 0.85));
                }
            }
            How::Bars => {
                hands = Some((bars(make), 0.9));
                feet = Some(if make == Make::Motorbike { [Vec3::new(-6.6, 9.4, 4.0), Vec3::new(6.6, 9.4, 4.0)] } else { [Vec3::new(-3.6, 8.2, -4.0), Vec3::new(3.6, 8.2, -4.0)] }.map(here));
                bow = if make == Make::Motorbike { 20.0 } else { 6.0 };
            }
            How::Pedals => {
                hands = Some((bars(make), 0.9));
                let bb = Vec3::new(0.0, 10.0, 0.0);
                let q = Quat::from_rotation_x(-turns * TAU);
                feet = Some([-1.0f32, 1.0].map(|e| here(bb + q * Vec3::new(e * 4.8, e * 6.4, 0.0) + Vec3::new(0.0, 0.7, 1.6))));
                bow = 14.0;
            }
            How::Pillion => {
                hands = Some(([Vec3::new(-5.0, s.h + 13.0, -9.0), Vec3::new(5.0, s.h + 13.0, -9.0)], 0.5));
                feet = Some([-1.0f32, 1.0].map(|e| here(Vec3::new(e * 6.4, s.at[1] + 3.0, s.at[2] - 2.0))));
                bow = 8.0;
            }
            How::Oars => {
                let on = |i: usize| {
                    let q = if i == 0 { -1.0 } else { 1.0 };
                    let l = bloom_core::world::carts::LOCK;
                    let (sweep, dip, _) = stroke(turns, mix(d.was.oars[i], d.now.oars[i]));
                    here(Vec3::new(q * l[0], l[1] + 1.0, l[2]) + Quat::from_rotation_y(-q * sweep) * Quat::from_rotation_z(-q * dip) * Vec3::new(-q * (bloom_core::world::carts::LOOM[0] - 3.0), 0.0, 0.0))
                };
                // (facing aft, the left oar is in the right hand)
                hands = Some(([on(1), on(0)], 0.9));
                let pull = (mix(d.was.oars[0], d.now.oars[0]).abs()).max(mix(d.was.oars[1], d.now.oars[1]).abs());
                bow = 10.0 + 16.0 * (turns.fract() * TAU).cos() * pull;
            }
            How::Reins => {
                // the mouths at the other end are never quite still
                let give = (self.clock as f32 * 2.1).sin() * 0.4;
                let (y, z) = if make == Make::Coach { (63.0, -55.0) } else { (46.5, -45.0) };
                hands = Some(([here(Vec3::new(-11.6, y + give, z)), here(Vec3::new(-6.4, y - give, z))], 0.9));
            }
            How::Shafts => {
                stance = Stance::Stand;
                let lift = (mix(d.was.front, d.now.front)) * 32.0;
                hands = Some(([Vec3::new(-9.0, 26.0 - lift, -6.5), Vec3::new(9.0, 26.0 - lift, -6.5)], 1.0));
            }
            How::Laid => stance = Stance::Lie,
            How::Along | How::Boards => {}
        }
        Some(Perch { node: transform(pos, turn), pos, yaw, turn, stance, seat: s.h / 32.0, hands, feet, bow, how: s.how })
    }
    /// Out of the way of whatever moves: how far, and which way, somebody standing here is pushed.
    /// (What stands is part of the ground already.)
    pub fn shoulder(&self, at: Vec3, swims: bool) -> Vec3 {
        let mut by = Vec3::ZERO;
        for d in self.dolls.values().filter(|d| !d.now.still && (d.pos - at).length() < 9.0) {
            let spec = d.dress.make.spec();
            let half = spec.half();
            let q = Quat::from_rotation_y(-d.now.yaw) * (at - d.pos);
            if q.y > half.y - 0.3 || q.y < -1.7 || swims && spec.floats() {
                continue;
            }
            let h = spec.hull[0].map(|v| v / 32.0);
            let (a, b) = (spec.hull.iter().map(|h| h[2]).fold(f32::MAX, f32::min) / 32.0, spec.hull.iter().map(|h| h[5]).fold(f32::MIN, f32::max) / 32.0);
            const R: f32 = 0.27;
            let (ex, ez) = (h[3] + R - q.x.abs(), if q.z < (a + b) * 0.5 { q.z - a + R } else { b + R - q.z });
            if ex <= 0.0 || ez <= 0.0 {
                continue;
            }
            let out = if ex < ez { Vec3::X * ex * q.x.signum() } else { Vec3::Z * ez * if q.z < (a + b) * 0.5 { -1.0 } else { 1.0 } };
            by += Quat::from_rotation_y(d.now.yaw) * out;
        }
        by.clamp_length_max(0.4)
    }
    /// Where one of them is on screen.
    pub fn stands(&self, id: Vid) -> Option<Vec3> {
        self.dolls.get(&id).map(|d| d.pos)
    }
    pub fn shape(&self, id: Vid) -> Option<&Shape> {
        self.latest.get(&id)
    }
    /// The nearest to a point that is any of these, or of any sort at all.
    pub fn nearest(&self, at: Vec3, sort: &str) -> Option<&Shape> {
        let far = |s: &Shape| (s.pos - at).length_squared();
        self.latest.values().filter(|s| sort.is_empty() || s.dress.make.spec().name == sort).min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// What can be heard of them from here, loudest first.
    pub fn heard(&self, ear: Vec3) -> Vec<Heard> {
        let mut out: Vec<Heard> = vec![];
        for d in self.dolls.values() {
            let s = &d.now;
            let far = (d.pos - ear).length();
            if far > 90.0 || s.still && !s.running {
                continue;
            }
            let spec = s.dress.make.spec();
            let speed = s.vel.length();
            let mut v: Vec<(&'static str, f32, f32)> = vec![];
            if s.running && spec.power == Power::Motor {
                let load = 0.20 + 0.30 * s.revs + 0.34 * s.gas.min(1.0);
                v.push(match s.dress.make {
                    _ if s.electric => ("electric", 0.45 + 1.5 * (speed / spec.top[0]).min(1.2), 0.10 + 0.34 * (speed / spec.top[0]).min(1.0) + 0.14 * s.gas),
                    Make::Motorbike => ("engine_bike", 0.50 + 1.9 * s.revs, load * 1.25),
                    Make::Scooter => ("engine_small", 0.62 + 1.5 * s.revs, load * 0.9),
                    Make::Lorry | Make::FireEngine | Make::Ambulance => ("engine_big", 0.62 + 1.35 * s.revs, load * 1.3),
                    Make::Kei => ("engine", 0.72 + 1.8 * s.revs, load * 0.8),
                    _ => ("engine", 0.52 + 1.6 * s.revs, load),
                });
            }
            if s.running && spec.power == Power::Steam {
                v.push(("chuff", (0.45 + 1.6 * s.revs).min(2.0), 0.16 + 0.75 * s.revs));
            }
            if speed > 0.4 {
                let loose = d.under.1;
                match spec.power {
                    Power::Motor => v.push(("tyres", 0.55 + 0.032 * speed, (speed / 24.0).min(1.0) * (0.50 + 0.35 * loose))),
                    Power::Legs => {
                        if s.gas < 0.05 { v.push(("freewheel", (speed * 0.26).clamp(0.3, 2.2), 0.30)) }
                        v.push(("tyres", 0.8 + 0.03 * speed, (speed / 40.0).min(0.2)));
                    }
                    Power::Oars => {}
                    _ => v.push(("ironshod", 0.62 + 0.10 * speed, (speed * 0.17).min(0.85) * (1.0 - 0.6 * loose))),
                }
            }
            if s.skid > 0.12 && spec.motor() && d.under.1 < 0.5 {
                v.push(("skid", 0.86 + 0.02 * speed, (s.skid * 0.8).min(0.8)));
            }
            if s.siren {
                v.push((if s.dress.culture == 3 && s.dress.make != Make::Cruiser { "siren_two" } else { "siren" }, 1.0, 1.1));
            }
            let loud = v.iter().map(|x| x.2).sum::<f32>() / (1.0 + far * far * 0.02);
            if loud > 0.004 {
                out.push(Heard { id: s.id, at: d.pos + Vec3::Y * 0.6, loud, v });
            }
        }
        out.sort_by(|a, b| b.loud.total_cmp(&a.loud));
        out
    }
}

/// What it leaves behind it in the air.
fn trail(d: &mut Doll, dt: f32, air: Air, out: &mut crate::fumes::Fumes) {
    use crate::fumes::*;
    let s = &d.now;
    let spec = d.dress.make.spec();
    let (half, speed) = (spec.half(), s.vel.length());
    let (pos, turn) = (d.pos, d.turn);
    let at = |p: Vec3| pos + turn * p;
    let mut due = |k: usize, rate: f32| {
        d.owed[k] += rate * dt;
        let n = d.owed[k].floor().min(3.0);
        d.owed[k] = d.owed[k].fract();
        n as usize
    };
    // ---- the exhaust: hardly to be seen, except when it is pushed, or cold
    if s.running && spec.power == Power::Motor && !s.electric {
        for _ in 0..due(0, 2.0 + 5.0 * s.gas + 7.0 * air.cold) {
            let mut e = EXHAUST;
            e.a *= 0.45 + 0.8 * s.gas + 1.7 * air.cold;
            let low = Vec3::new(-half.x * 0.55, if spec.leans() { 0.34 } else { 0.25 }, half.z + 0.02);
            out.puff(e, at(low), turn * Vec3::Z * 1.2 + s.vel * 0.35);
        }
    }
    // ---- a chimney breathes with the pistons; a sick engine smokes
    if s.running && spec.power == Power::Steam {
        for _ in 0..due(1, 1.6 + 7.0 * s.revs) {
            let mut e = if s.revs > 0.3 && d.beat % 3 != 0 { SMOKE } else { STEAM };
            e.a *= 0.7 + 0.5 * s.revs;
            out.puff(e, at(Vec3::from(bloom_core::world::carts::CHIMNEY) / 32.0), Vec3::Y * (2.2 + 2.0 * s.revs) + s.vel * 0.4);
        }
    } else if s.smoke > 0.02 {
        for _ in 0..due(1, 2.0 + 9.0 * s.smoke) {
            let mut e = if s.smoke > 0.55 { SMOKE } else { STEAM };
            e.a *= 0.5 + 0.7 * s.smoke;
            let front = spec.hull[0];
            out.puff(e, at(Vec3::new(0.0, front[4] / 32.0, front[2] / 32.0 * 0.75)), Vec3::Y * 1.4 + s.vel * 0.5);
        }
    }
    // ---- and the wheels
    if spec.floats() {
        return;
    }
    let (tone, loose) = d.under;
    let slides = (s.skid - 0.12).max(0.0);
    let wet = air.rain.max(0.0);
    let (sort, rate) = if loose > 0.3 && wet < 0.25 {
        (Sort { tone, ..DUST }, loose * ((speed - 2.5).max(0.0) * 0.9 + slides * 16.0))
    } else if wet > 0.12 && speed > 4.0 {
        (SPRAY, wet * speed * 1.1)
    } else if slides > 0.0 && spec.motor() {
        (RUBBER, slides * 26.0)
    } else {
        (DUST, 0.0)
    };
    for i in 0..due(2, rate.min(26.0)) {
        let [x, z] = spec.wheel(2 + i % 2).map(|v| v / 32.0);
        out.puff(sort, at(Vec3::new(x, 0.10, z + 0.12)), s.vel * 0.25 + Vec3::Y * 0.3);
    }
}
