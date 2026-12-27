//! Animals and machines on screen.
//!
//! An animal is a handful of boxes that swing from their joints. A machine is a model
//! whose joints are found by name and moved here: feet stay where they were put until
//! the body has left them behind, and then they take a step.

use crate::conv;
use crate::terrain::BloomTerrain;
use bloom_core::anim::ik;
use bloom_core::life::beast::*;
use bloom_core::life::live::{wrap, yaw_of};
use bloom_core::life::person::Id;
use bloom_core::life::space;
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::fauna::{self, Joint};
use bloom_core::world::lit::{Air, Lit};
use glam::{Mat3, Quat, Vec3};
use godot::classes::{MeshInstance3D, OmniLight3D, PackedScene, ResourceLoader, Shader, ShaderMaterial, SpotLight3D, Texture2D};
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::Arc;

struct Leg {
    hip: Gd<Node3D>,
    knee: Gd<Node3D>,
    /// joint positions at rest: hip in the body, knee in the hip, toe in the knee
    at: Vec3,
    thigh: Vec3,
    shin: Vec3,
    foot: Vec3,
    from: Vec3,
    to: Vec3,
    /// 1 planted, below that part-way through a step
    t: f32,
}

/// A machine's named joints and how they stood when it was made.
pub struct Rig {
    pub node: Gd<Node3D>,
    pub joints: FxHashMap<String, (Gd<Node3D>, Transform3D)>,
    meshes: Vec<Gd<MeshInstance3D>>,
    legs: Vec<Leg>,
}

pub fn machine_material() -> Gd<ShaderMaterial> {
    let v = crate::kept::materials("machine", || {
        let mut m = ShaderMaterial::new_gd();
        let mut l = ResourceLoader::singleton();
        if let Some(s) = l.load("res://shaders/machine.gdshader").and_then(|r| r.try_cast::<Shader>().ok()) {
            m.set_shader(&s);
        }
        if let Some(t) = l.load("res://assets/machines/husk.png").and_then(|r| r.try_cast::<Texture2D>().ok()) {
            m.set_shader_parameter("atlas", &t.to_variant());
        }
        vec![m]
    });
    v[0].clone()
}

impl Rig {
    pub fn load(name: &str) -> Option<Rig> {
        let s = ResourceLoader::singleton().load(&format!("res://assets/machines/{name}.glb"))?.try_cast::<PackedScene>().ok()?;
        let node = s.instantiate()?.try_cast::<Node3D>().ok()?;
        let mat = machine_material();
        let (mut joints, mut meshes) = (FxHashMap::default(), vec![]);
        let mut open: Vec<Gd<Node>> = node.get_children().iter_shared().collect();
        while let Some(n) = open.pop() {
            open.extend(n.get_children().iter_shared());
            if let Ok(mut m) = n.clone().try_cast::<MeshInstance3D>() {
                m.set_material_override(&mat);
                meshes.push(m);
            }
            if let Ok(q) = n.try_cast::<Node3D>() {
                joints.insert(q.get_name().to_string(), (q.clone(), q.get_transform()));
            }
        }
        let mut legs = vec![];
        for i in 0..8 {
            let (Some(h), Some(k)) = (joints.get(&format!("hip{i}")), joints.get(&format!("knee{i}"))) else { break };
            // the toe is the furthest point of the shin's own mesh
            let toe = k.0.clone().try_cast::<MeshInstance3D>().ok().and_then(|m| m.get_mesh()).map_or(Vec3::NEG_Y, |m| {
                let b = m.get_aabb();
                let (lo, hi) = (conv::g3(b.position), conv::g3(b.position + b.size));
                let far = |a: f32, b: f32| if a.abs() > b.abs() { a } else { b };
                Vec3::new(far(lo.x, hi.x) * 0.72, lo.y, far(lo.z, hi.z) * 0.72)
            });
            legs.push(Leg { hip: h.0.clone(), knee: k.0.clone(), at: conv::g3(h.1.origin), thigh: conv::g3(k.1.origin), shin: toe, foot: Vec3::ZERO, from: Vec3::ZERO, to: Vec3::ZERO, t: -1.0 });
        }
        Some(Rig { node, joints, meshes, legs })
    }
    pub fn light(&mut self, v: &Lit, life: f32, beat: f32) {
        for m in &mut self.meshes {
            conv::lit(m, v);
            m.set_instance_shader_parameter("life", &life.to_variant());
            m.set_instance_shader_parameter("beat", &beat.to_variant());
        }
    }
    /// Turn a joint away from its rest, in its own space.
    pub fn turn(&mut self, name: &str, q: Quat) {
        if let Some((n, rest)) = self.joints.get_mut(name) {
            let b = Basis::from_quaternion(Quaternion::new(q.x, q.y, q.z, q.w));
            n.set_transform(Transform3D::new(rest.basis * b, rest.origin));
        }
    }
    /// Slide a joint from its rest.
    pub fn slide(&mut self, name: &str, by: Vec3) {
        if let Some((n, rest)) = self.joints.get_mut(name) {
            n.set_transform(Transform3D::new(rest.basis, rest.origin + conv::v3(by)));
        }
    }
    pub fn scale(&mut self, name: &str, k: Vec3) {
        if let Some((n, rest)) = self.joints.get_mut(name) {
            n.set_transform(Transform3D::new(rest.basis.scaled(conv::v3(k)), rest.origin));
        }
    }
}

enum Body {
    Beast(Vec<(Joint, Vec3, Gd<MeshInstance3D>)>),
    Machine(Box<Rig>),
}
struct Doll {
    node: Gd<Node3D>,
    body: Body,
    was: Shape,
    now: Shape,
    at: f64,
    phase: f32,
    lamp: Option<Gd<SpotLight3D>>,
    glow: Option<Gd<OmniLight3D>>,
    /// 0 up .. 1 down for good
    fall: f32,
    look: Vec3,
    beat: u32,
    pos: Vec3,
    lift: f32,
    lit: Lit,
}

#[derive(Default)]
pub struct Herd {
    dolls: FxHashMap<Id, Doll>,
    latest: Vec<Shape>,
    clock: f64,
    pub steps: Vec<(Vec3, f32, bool)>,
    pub air: Air,
    /// where a hoof or a foot came down: how it was turned, and how large it is
    pub prints: Vec<(Vec3, f32, f32)>,
}

impl Herd {
    pub fn hear(&mut self, v: Vec<Shape>) {
        let here: rustc_hash::FxHashSet<Id> = v.iter().map(|s| s.id).collect();
        for s in &v {
            if let Some(d) = self.dolls.get_mut(&s.id) {
                let far = (s.pos - d.now.pos).length() > 4.0;
                d.was = std::mem::replace(&mut d.now, s.clone());
                if far {
                    d.was = d.now.clone();
                }
                d.at = self.clock;
            }
        }
        self.dolls.retain(|id, d| {
            let stay = here.contains(id);
            if !stay {
                d.node.queue_free();
            }
            stay
        });
        self.latest = v;
    }

    fn make(s: &Shape, terrain: &Gd<BloomTerrain>) -> Option<Doll> {
        let k = kind(s.kind);
        let mut lamp = None;
        let mut glow = None;
        let (node, body) = if k.machine {
            let r = Rig::load(match s.kind { SHEPHERD => "shepherd", HOUND => "thresher", COUNTER => "counter", _ => "suture" })?;
            let node = r.node.clone();
            if matches!(s.kind, COUNTER | SHEPHERD) {
                let mut l = SpotLight3D::new_alloc();
                l.set_color(if s.kind == COUNTER { Color::from_rgb(1.0, 0.78, 0.45) } else { Color::from_rgb(1.0, 0.24, 0.16) });
                l.set_param(godot::classes::light_3d::Param::RANGE, if s.kind == COUNTER { 20.0 } else { 13.0 });
                l.set_param(godot::classes::light_3d::Param::SPOT_ANGLE, if s.kind == COUNTER { 17.0 } else { 26.0 });
                l.set_param(godot::classes::light_3d::Param::ENERGY, if s.kind == COUNTER { 9.0 } else { 4.0 });
                l.set_shadow(s.kind == COUNTER);
                node.clone().add_child(&l);
                lamp = Some(l);
            }
            let mut g = OmniLight3D::new_alloc();
            g.set_color(Color::from_rgb(1.0, 0.35, 0.2));
            g.set_param(godot::classes::light_3d::Param::RANGE, 4.5);
            g.set_param(godot::classes::light_3d::Param::ENERGY, 0.9);
            g.set_position(Vector3::new(0.0, k.size[1] * 0.8 * (k.fly == 0.0) as u8 as f32, 0.0));
            node.clone().add_child(&g);
            glow = Some(g);
            (node, Body::Machine(Box::new(r)))
        } else {
            let mut node = Node3D::new_alloc();
            let t = terrain.bind();
            let v = fauna::build(s.kind, &s.coat, s.male)
                .into_iter()
                .map(|p| {
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(&t.quads(&p.quads));
                    node.add_child(&m);
                    (p.joint, p.at / 32.0, m)
                })
                .collect();
            (node, Body::Beast(v))
        };
        Some(Doll { node, body, was: s.clone(), now: s.clone(), at: 0.0, phase: 0.0, lamp, glow, fall: 0.0, look: s.look, beat: s.id % 7, pos: s.pos, lift: 0.0, lit: Lit::default() })
    }

    pub fn show(&mut self, dt: f32, cam: Vec3, parent: &mut Gd<Node3D>, terrain: &Gd<BloomTerrain>, store: &Arc<Store>, frozen: bool) {
        self.clock += dt as f64;
        // one new body a frame is plenty
        let new = self.latest.iter().filter(|s| !self.dolls.contains_key(&s.id)).min_by(|a, b| (a.pos - cam).length_squared().total_cmp(&(b.pos - cam).length_squared())).cloned();
        if let Some(s) = new {
            if let Some(mut d) = Self::make(&s, terrain) {
                d.at = self.clock;
                parent.add_child(&d.node);
                self.dolls.insert(s.id, d);
            }
        }
        if frozen {
            return;
        }
        let mut r = Reader::new(store);
        let time = self.clock as f32;
        for d in self.dolls.values_mut() {
            let k = (((self.clock - d.at) / 0.05) as f32).clamp(0.0, 1.25);
            let pos = d.was.pos.lerp(d.now.pos, k);
            let yaw = d.was.yaw + wrap(d.now.yaw - d.was.yaw) * k.min(1.0);
            let far = (pos - cam).length();
            d.beat += 1;
            if far > 110.0 || far > 45.0 && d.beat % 3 != 0 {
                continue;
            }
            let dt = if far > 45.0 { dt * 3.0 } else { dt };
            d.pos = pos;
            let dead = d.now.urge == Urge::Dead;
            d.fall = (d.fall + if dead { dt * 1.6 } else { -dt * 2.0 }).clamp(0.0, 1.0);
            d.look += (d.now.look - d.look) * (1.0 - (-dt * 6.0).exp());
            if d.beat % if far < 14.0 { 3 } else { 8 } == 1 {
                d.lit.feel(&mut r, pos + Vec3::Y * (kind(d.now.kind).size[1] * d.now.size * 0.7).clamp(0.3, 2.2), dt * if far < 14.0 { 3.0 } else { 8.0 }, &self.air);
                match &mut d.body {
                    Body::Beast(p) => p.iter_mut().for_each(|p| conv::lit(&mut p.2, &d.lit)),
                    Body::Machine(g) => g.light(&d.lit, if dead { 0.0 } else { 1.0 }, d.now.strike),
                }
            }
            let speed = Vec3::new(d.now.vel.x, 0.0, d.now.vel.z).length();
            match &mut d.body {
                Body::Beast(p) => {
                    let q = kind(d.now.kind);
                    let stride = q.size[1] * 1.1 * d.now.size;
                    let was = d.phase;
                    d.phase += speed * dt / stride.max(0.2);
                    // four feet to a stride, one after another
                    if (was * 4.0).floor() != (d.phase * 4.0).floor() && speed > 0.2 && far < 26.0 && q.fly == 0.0 && d.fall == 0.0 {
                        let i = (d.phase * 4.0).floor() as i32 & 3;
                        let foot = Vec3::new(if i % 2 == 0 { -0.30 } else { 0.30 } * q.size[0], 0.0, if i < 2 { -0.30 } else { 0.30 } * q.size[2]) * d.now.size;
                        self.prints.push((pos + Quat::from_rotation_y(yaw) * foot, yaw, (q.size[0] * 0.30 * d.now.size).clamp(0.05, 0.22)));
                    }
                    if (was * 2.0).floor() != (d.phase * 2.0).floor() && speed > 0.5 && far < 20.0 && q.size[1] > 0.7 {
                        self.steps.push((pos, (q.size[1] * 0.2).min(0.4), false));
                    }
                    pose_beast(p, &d.now, d.phase, speed, time, d.fall, pos, yaw, d.look);
                    let tip = if q.fly > 0.0 { 0.0 } else { d.fall * d.fall * 1.5 };
                    let b = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(tip);
                    let sink = Vec3::Y * d.fall * q.size[0] * 0.32 * d.now.size;
                    d.node.set_transform(place(pos + sink, b, d.now.size));
                }
                Body::Machine(g) => {
                    let steps = pose_machine(g, &d.now, dt, speed, time, d.fall, pos, yaw, d.look, &mut d.lift, &mut r);
                    for s in steps {
                        self.prints.push((s, yaw, if d.now.kind == SHEPHERD { 0.34 } else { 0.16 }));
                        self.steps.push((s, if d.now.kind == SHEPHERD { 1.0 } else { 0.35 }, true));
                    }
                    if let Some(l) = &mut d.lamp {
                        l.set_visible(!dead);
                        let from = pos + Vec3::Y * if d.now.kind == COUNTER { 0.0 } else { 3.6 };
                        let to = d.look - from;
                        if to.length() > 0.2 {
                            let up = if to.normalize().y.abs() > 0.97 { Vector3::FORWARD } else { Vector3::UP };
                            l.look_at_from_position_ex(conv::v3(from + to.normalize() * 0.4), conv::v3(from + to)).up(up).done();
                        }
                    }
                    if let Some(l) = &mut d.glow {
                        l.set_visible(!dead);
                    }
                }
            }
        }
    }
}

fn place(pos: Vec3, q: Quat, size: f32) -> Transform3D {
    let m = Mat3::from_quat(q) * size;
    Transform3D::new(Basis::from_cols(conv::v3(m.x_axis), conv::v3(m.y_axis), conv::v3(m.z_axis)), conv::v3(pos))
}

#[allow(clippy::too_many_arguments)]
fn pose_beast(p: &mut [(Joint, Vec3, Gd<MeshInstance3D>)], s: &Shape, phase: f32, speed: f32, time: f32, fall: f32, pos: Vec3, yaw: f32, look: Vec3) {
    use std::f32::consts::TAU;
    let q = kind(s.kind);
    let run = ((speed - q.walk * 1.3) / (q.run * 0.5)).clamp(0.0, 1.0);
    let go = (speed / q.walk.max(0.3)).clamp(0.0, 1.0) * (1.0 - fall);
    let a = phase * TAU;
    let fly = q.fly > 0.0 && pos.y - s.look.y > -9.0 && s.vel.y.abs() + speed > 0.4;
    // the back rises and falls with the gait; asleep it only breathes
    let bob = (a * 2.0).sin() * 0.015 * go + (a).sin() * 0.05 * run + (time * 1.7 + s.id as f32).sin() * 0.004;
    let lie = if s.urge == Urge::Sleep { 1.0 } else { 0.0 };
    let sink = -lie * p.iter().find(|p| p.0 == Joint::Body).map_or(0.0, |b| b.1.y) * 0.42;
    let pitch = (a + 0.9).sin() * 0.11 * run - s.strike * 0.16;
    let body = Quat::from_rotation_x(pitch);
    let mid = p.iter().find(|p| p.0 == Joint::Body).map_or(Vec3::ZERO, |b| b.1);
    // where the head wants to point, in the animal's own space
    let to = Quat::from_rotation_y(-yaw) * (look - pos - Vec3::Y * q.size[1] * 0.8 * s.size);
    let turn = wrap(yaw_of(to)).clamp(-1.1, 1.1);
    let nod = (to.y / to.length().max(0.3)).asin().clamp(-0.95, 0.7);
    for (j, at, m) in p {
        let (o, r) = match *j {
            Joint::Body => (Vec3::ZERO, body),
            Joint::Head => (Vec3::ZERO, body * Quat::from_rotation_y(turn * (1.0 - fall)) * Quat::from_rotation_x(nod * (1.0 - fall) * if s.urge == Urge::Sleep { 0.0 } else { 1.0 } - lie * 0.5 - s.strike * 0.4)),
            Joint::Leg(i) => {
                // walk in fours, trot on the diagonal, gallop front and back
                let w = [0.0, 0.5, 0.75, 0.25][i as usize % 4];
                let g = [0.0, 0.08, 0.5, 0.58][i as usize % 4];
                let two = matches!(s.kind, HEN | CROW);
                let f = if two { [0.0, 0.5][i as usize % 2] } else { w + (g - w) * run };
                let sw = (a + f * TAU).sin() * (0.42 + 0.42 * run) * go;
                let fold = lie * if i < 2 { -1.35 } else { 1.35 };
                (Vec3::ZERO, Quat::from_rotation_x(sw + fold + if fly { 1.2 } else { 0.0 } + fall * 0.2))
            }
            Joint::Tail => {
                let wag = if s.kind == DOG && matches!(s.urge, Urge::Heel(_)) { (time * 14.0).sin() * 0.7 } else { (time * 1.9 + s.id as f32).sin() * 0.22 };
                let up = match s.kind { FOX | WOLF => -0.35, DOG => 0.7, CAT => 0.9, PIG => 0.3, _ => 0.0 };
                (Vec3::ZERO, body * Quat::from_rotation_y(wag * (1.0 - fall)) * Quat::from_rotation_x(up + run * 0.4))
            }
            Joint::Wing(side) => {
                let f = if fly { (time * 17.0 + s.id as f32).sin() * 0.95 + 0.5 } else if run > 0.2 { (time * 22.0).sin() * 0.4 + 0.4 } else { 0.0 };
                (Vec3::ZERO, body * Quat::from_rotation_z(side as f32 * f * (1.0 - fall)))
            }
        };
        // every joint rides on the back
        let base = mid + body * (*at - mid);
        m.set_transform(place(base + o + Vec3::Y * (bob + sink), r, 1.0));
    }
}

/// Returns where feet came down this frame.
#[allow(clippy::too_many_arguments)]
fn pose_machine(g: &mut Rig, s: &Shape, dt: f32, speed: f32, time: f32, fall: f32, pos: Vec3, yaw: f32, look: Vec3, lift: &mut f32, r: &mut Reader) -> Vec<Vec3> {
    let mut down = vec![];
    let id = s.id as f32;
    let stun = if s.stun > 0.0 { ((time * 47.0).sin() * 0.05, (time * 39.0).cos() * 0.05) } else { (0.0, 0.0) };
    if s.kind == COUNTER {
        let to = Quat::from_rotation_y(-yaw) * (look - pos);
        let nod = (to.y / to.length().max(0.2)).asin().clamp(-1.2, 0.6);
        let q = Quat::from_rotation_y(yaw) * Quat::from_rotation_y(wrap(yaw_of(to)).clamp(-1.3, 1.3)) * Quat::from_rotation_x(nod * (1.0 - fall));
        g.node.set_transform(place(pos, q, 1.0));
        g.turn("ring0", Quat::from_rotation_z(time * 0.8) * Quat::from_rotation_x((time * 0.5).sin() * 0.5));
        g.turn("ring1", Quat::from_rotation_y(-time * 1.1) * Quat::from_rotation_x((time * 0.37).cos() * 0.6));
        g.scale("iris", Vec3::new(1.0, 1.0, 1.0) * (1.0 + 0.12 * (time * 3.1 + id).sin() + s.strike * 0.4));
        let v = Quat::from_rotation_y(-yaw) * s.vel;
        for i in 0..6 {
            let w = (time * 1.6 + i as f32 * 1.3).sin() * 0.16;
            // cords hang straight down whatever the eye is doing, and trail behind it
            g.turn(&format!("cord{i}"), Quat::from_rotation_x(-nod * (1.0 - fall) + v.z * 0.10 + w) * Quat::from_rotation_z(-v.x * 0.10 + w * 0.6));
        }
        return down;
    }
    let rest = g.joints.get("body").map_or(1.0, |b| b.1.origin.y);
    let facing = Quat::from_rotation_y(yaw);
    // ---- feet
    let n = g.legs.len().max(1);
    let ahead = Vec3::new(s.vel.x, 0.0, s.vel.z) * 0.22;
    let busy = g.legs.iter().filter(|l| (0.0..1.0).contains(&l.t)).count();
    let most = if n <= 3 { 1 } else { n / 2 };
    let mut stepping = busy;
    let long = g.legs.first().map_or(1.0, |l| l.thigh.length() + l.shin.length());
    let mut mean = 0.0;
    for (i, l) in g.legs.iter_mut().enumerate() {
        let stand = l.at + Vec3::Y * rest + l.thigh + l.shin;
        let mut home = pos + facing * Vec3::new(stand.x, 0.0, stand.z) + ahead * if speed > 0.2 { 1.0 } else { 0.0 };
        if fall > 0.0 {
            home += facing * Vec3::new(stand.x, 0.0, stand.z).normalize_or_zero() * fall * long * 0.35;
        }
        home.y = space::footing(r, home.x, pos.y + 0.6, home.z).0;
        if l.t < 0.0 || (l.foot - home).length() > long * 1.6 {
            (l.foot, l.t) = (home, 1.0);
        }
        let quick = (0.34 - speed * 0.028).clamp(0.10, 0.34) * (long * 0.4).clamp(0.5, 1.2);
        if l.t >= 1.0 {
            let off = (l.foot - home).length();
            let turn = (i as f32 * 0.37 + time * 1.3).fract();
            if off > long * (0.10 + 0.02 * turn) && stepping < most || off > long * 0.36 {
                (l.from, l.to, l.t) = (l.foot, home + ahead * 0.6, 0.0);
                l.to.y = space::footing(r, l.to.x, pos.y + 0.6, l.to.z).0;
                stepping += 1;
            }
        }
        if l.t < 1.0 {
            l.t = (l.t + dt / quick).min(1.0);
            let e = l.t * l.t * (3.0 - 2.0 * l.t);
            l.foot = l.from.lerp(l.to, e) + Vec3::Y * (l.t * std::f32::consts::PI).sin() * long * 0.13;
            if l.t >= 1.0 {
                l.foot = l.to;
                down.push(l.to);
            }
        }
        mean += l.foot.y / n as f32;
    }
    // ---- the body hangs between them
    let sway = Vec3::new((time * 1.1 + id).sin() * 0.03, (time * 2.3).sin() * 0.015 * rest - speed * 0.012 * rest, 0.0);
    let want = (mean + rest) * (1.0 - fall) + (pos.y + rest * 0.16) * fall;
    *lift = if *lift == 0.0 || (*lift - want).abs() > 3.0 { want } else { *lift + (want - *lift) * (1.0 - (-dt * 7.0).exp()) };
    let mid = Vec3::new(pos.x, *lift, pos.z) + facing * sway;
    let tilt = facing * Quat::from_rotation_x(-(speed * 0.02) - s.strike * 0.12 + stun.0 + fall * 0.25) * Quat::from_rotation_z((time * 0.9 + id).sin() * 0.025 + stun.1 + fall * 0.2);
    g.node.set_transform(Transform3D::new(Basis::IDENTITY, Vector3::ZERO));
    if let Some((b, _)) = g.joints.get_mut("body") {
        b.set_transform(place(mid, tilt, 1.0));
    }
    let inv = tilt.inverse();
    for l in &mut g.legs {
        let hip = mid + tilt * l.at;
        let out = tilt * Vec3::new(l.at.x + l.thigh.x, 0.0, l.at.z + l.thigh.z).normalize_or(Vec3::X);
        let bend = if l.thigh.y > 0.0 { out * 0.6 + Vec3::Y } else { tilt * Vec3::new(0.0, 0.0, l.thigh.z).normalize_or(Vec3::NEG_Z) + out * 0.2 };
        let k = ik::limb(hip, l.foot, bend, l.thigh, l.shin, false);
        let up = inv * k.upper;
        l.hip.set_transform(place(l.at, up, 1.0));
        l.knee.set_transform(place(l.thigh, k.upper.inverse() * k.lower, 1.0));
    }
    // ---- head, hands, teeth
    let from = mid + tilt * Vec3::Y * rest * 0.2;
    let to = inv * (look - from);
    let (hy, hp) = (wrap(yaw_of(to)).clamp(-1.2, 1.2), (to.y / to.length().max(0.3)).asin().clamp(-1.0, 0.7));
    let awake = 1.0 - fall;
    g.turn("head", Quat::from_rotation_y(hy * awake + (time * 0.6).sin() * 0.05) * Quat::from_rotation_x(hp * 0.8 * awake - fall * 0.9 + s.strike * 0.3));
    let keen = matches!(s.urge, Urge::Hunt(_)) as u8 as f32;
    g.turn("jaw", Quat::from_rotation_x(-(0.12 + 0.35 * keen + 0.45 * s.strike + (time * 3.0).sin() * 0.05) * awake));
    g.turn("saw", Quat::from_rotation_x(time * if fall > 0.0 { 0.0 } else { 9.0 + 26.0 * keen }));
    g.turn("tail", Quat::from_rotation_y((time * 2.4 + id).sin() * 0.35 * awake) * Quat::from_rotation_x(0.1 - fall * 0.6));
    let near = to.length() < rest + 2.0 && keen > 0.0;
    let held = s.grab != 0;
    for i in 0..4 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let w = (time * 0.9 + i as f32 * 1.9 + id).sin();
        let reach = if held { 0.55 } else if near { 0.9 + s.strike * 0.7 } else { 0.12 * w };
        let close = if held { 0.35 } else { 0.0 };
        g.turn(&format!("arm{i}"), Quat::from_rotation_x((reach + speed * 0.03) * awake) * Quat::from_rotation_z(-side * (close - 0.08 * w) * awake));
        g.turn(&format!("fore{i}"), Quat::from_rotation_x((if held { 0.8 } else if near { 0.3 - s.strike * 0.9 } else { 0.15 + 0.12 * w }) * awake - fall * 0.3));
    }
    down
}

// ------------------------------------------------------------- what is bolted down

/// Machinery that belongs to a building.
struct Engine {
    rig: Rig,
    what: u8,
    at: Vec3,
    seed: f32,
    was: f32,
    lit: Lit,
    look: f32,
}

#[derive(Default)]
pub struct Engines {
    all: FxHashMap<(u16, u16, u16), Engine>,
    t: f32,
    /// noises made since last asked: name, where, how loud
    pub noise: Vec<(&'static str, Vec3, f32)>,
    pub air: Air,
}

impl Engines {
    /// `marks`: machines near the viewer as `(key, what, where, facing)`.
    pub fn stock(&mut self, marks: Vec<((u16, u16, u16), u8, Vec3, f32)>, parent: &mut Gd<Node3D>) {
        let here: rustc_hash::FxHashSet<_> = marks.iter().map(|m| m.0).collect();
        self.all.retain(|k, e| {
            let stay = here.contains(k);
            if !stay {
                e.rig.node.queue_free();
            }
            stay
        });
        for (k, what, at, yaw) in marks {
            if self.all.contains_key(&k) {
                continue;
            }
            let name = match what { 0 => "sails", 1 => "wheel", 2 => "winder", 3 => "arm", 4 => "gantry", 5 => "maw", 6 => "heart", 7 => "crane", 8 => "lens", 9 => "engine", 10 => "drill", _ => continue };
            let Some(mut rig) = Rig::load(name) else { continue };
            rig.node.set_transform(place(at, Quat::from_rotation_y(yaw), 1.0));
            parent.add_child(&rig.node);
            self.all.insert(k, Engine { rig, what, at, seed: (k.1 as f32 * 0.37 + k.2 as f32 * 1.7).fract() * 10.0, was: 0.0, lit: Lit::default(), look: 0.0 });
            // one at a time: loading is not free
            return;
        }
    }

    pub fn show(&mut self, dt: f32, cam: Vec3, wind: f32, night: bool, store: &Arc<Store>) {
        self.t += dt;
        let t = self.t;
        let mut r = Reader::new(store);
        for e in self.all.values_mut() {
            if (e.at - cam).length() > 150.0 {
                continue;
            }
            // its foot may be buried in what it stands on: take the best light up its height
            let c = e.at.floor().as_ivec3();
            let v = [0, 2, 5].map(|k| r.light(c.x, c.y + k, c.z));
            let q = |s: u32| v.iter().map(|l| l >> s & 15).max().unwrap_or(0) as f32 / 15.0;
            let s = t + e.seed;
            let g = &mut e.rig;
            let mut beat = 0.0;
            match e.what {
                0 => {
                    // faster in a blow, but never quite still
                    e.was += dt * (0.25 + wind * 0.11).min(1.9);
                    g.turn("rotor", Quat::from_rotation_z(e.was));
                }
                1 => g.turn("rotor", Quat::from_rotation_z(s * 0.7)),
                2 => {
                    // down for a while, and up again with whatever was found
                    let k = (s * 0.045).fract();
                    let deep = if k < 0.4 { k / 0.4 } else if k < 0.5 { 1.0 } else if k < 0.9 { 1.0 - (k - 0.5) / 0.4 } else { 0.0 };
                    let deep = deep * deep * (3.0 - 2.0 * deep);
                    g.slide("cage", Vec3::NEG_Y * deep * 7.0);
                    g.turn("rotor", Quat::from_rotation_x(deep * 7.0 / 1.7));
                    if (deep - e.was).abs() > 0.0 && (deep * 9.0).floor() != (e.was * 9.0).floor() {
                        self.noise.push(("servo", e.at, 0.35));
                    }
                    e.was = deep;
                }
                10 => {
                    let k = (s * 0.11).sin();
                    e.was += dt * (1.6 + k * 0.9);
                    g.turn("rotor", Quat::from_rotation_y(e.was));
                    g.slide("rotor", Vec3::new((s * 23.0).sin() * 0.02, k * 0.9, (s * 19.0).cos() * 0.02));
                    beat = 0.5 + 0.5 * k;
                    if (s * 1.4).fract() < dt * 1.4 {
                        self.noise.push(("metal", e.at, 0.7));
                    }
                }
                8 => {
                    g.turn("rotor", Quat::from_rotation_y(s * 0.8));
                    beat = if night { 2.5 } else { 0.0 };
                }
                3 => {
                    // it practises, over and over
                    let k = (s * 0.31).fract();
                    let dip = ((k * 6.283).sin() * 0.5 + 0.5).powf(2.0);
                    g.turn("turn", Quat::from_rotation_y((s * 0.21).sin() * 1.1 + (s * 1.7).sin() * 0.05));
                    g.turn("upper", Quat::from_rotation_x(-0.35 + dip * 0.6));
                    g.turn("fore", Quat::from_rotation_x(0.35 - dip * 0.55 + (s * 2.3).sin() * 0.06));
                    g.turn("wrist", Quat::from_rotation_y(s * 2.2) * Quat::from_rotation_x((s * 3.1).sin() * 0.3));
                    beat = dip;
                    if dip > 0.95 && e.was < 0.5 {
                        self.noise.push(("servo", e.at, 0.5));
                    }
                    e.was = dip;
                }
                4 => {
                    // along the rail and back, stopping where there is work
                    let k = (s * 0.055).fract() * 2.0;
                    let k = if k < 1.0 { k } else { 2.0 - k };
                    let x = ((k * 4.0).floor() + ((k * 4.0).fract() * 2.2 - 0.6).clamp(0.0, 1.0)) / 4.0;
                    g.slide("carriage", Vec3::new((x - 0.5) * 5.6, 0.0, 0.0));
                    let moving = (x - e.was) / dt.max(0.001);
                    e.was = x;
                    g.turn("wheel", Quat::from_rotation_y(s * 0.35));
                    for i in 0..6 {
                        let w = (s * 1.9 + i as f32).sin() * 0.08 + moving.clamp(-0.3, 0.3) * 1.2;
                        g.turn(&format!("hook{i}"), Quat::from_rotation_z(w) * Quat::from_rotation_x((s * 1.4 + i as f32 * 2.0).cos() * 0.07));
                    }
                }
                5 => {
                    let k = (s * 0.23).fract();
                    // slowly open, all at once shut
                    let open = if k < 0.86 { (k / 0.86).powf(0.7) } else { 1.0 - ((k - 0.86) / 0.05).min(1.0) };
                    g.slide("upper", Vec3::new(0.0, (open - 1.0) * 2.0, 0.0));
                    g.slide("lower", Vec3::new(0.0, (1.0 - open) * 0.35, 0.0));
                    if open < 0.05 && e.was > 0.5 {
                        self.noise.push(("metal", e.at, 1.4));
                        self.noise.push(("flesh", e.at, 0.9));
                    }
                    beat = 1.0 - open;
                    e.was = open;
                }
                6 => {
                    // two beats and a rest
                    let k = (s * 0.62).fract();
                    let b = (-(k * 9.0)).exp() + (-((k - 0.24).abs() * 16.0)).exp() * 0.6;
                    let j = 1.0 + b * 0.13;
                    g.scale("core", Vec3::new(j, 1.0 / j.sqrt(), j));
                    for i in 0..4 {
                        g.turn(&format!("valve{i}"), Quat::from_rotation_z((s * 0.9 + i as f32 * 1.6).sin() * 0.05 + b * 0.06));
                    }
                    g.turn("ring0", Quat::from_rotation_y(s * 0.32) * Quat::from_rotation_x((s * 0.2).sin() * 0.14));
                    g.turn("ring1", Quat::from_rotation_y(-s * 0.21) * Quat::from_rotation_z((s * 0.17).cos() * 0.2));
                    beat = b;
                    if k < 0.1 && e.was > 0.5 {
                        self.noise.push(("thud", e.at, 1.5));
                    }
                    e.was = k;
                }
                7 => {
                    let k = (s * 0.05).fract();
                    let a = if k < 0.5 { (k * 2.0 - 0.3).clamp(0.0, 0.4) / 0.4 } else { 1.0 - ((k - 0.5) * 2.0 - 0.3).clamp(0.0, 0.4) / 0.4 };
                    g.turn("turn", Quat::from_rotation_y(a * 2.4));
                    let low = (1.0 - ((k * 4.0).fract() * 2.0 - 1.0).abs()).powf(2.0) * if (0.12..0.4).contains(&((k * 2.0).fract())) { 0.2 } else { 1.0 };
                    g.slide("drop", Vec3::new(0.0, -low * 0.9, 0.0));
                    let shut = if k < 0.5 { 1.0 } else { 0.0 };
                    e.was += (shut - e.was) * (dt * 3.0).min(1.0);
                    for i in 0..5 {
                        let w = std::f32::consts::TAU * i as f32 / 5.0;
                        let ax = Vec3::new(-w.sin(), 0.0, -w.cos());
                        g.turn(&format!("tine{i}"), Quat::from_axis_angle(ax, (0.55 - e.was * 0.75) * 0.8));
                    }
                }
                9 => {
                    // it stands in the station and breathes
                    let w = (s * 0.7).sin() * 0.02;
                    g.slide("body", Vec3::new(0.0, w.abs() * 0.4, 0.0));
                    beat = (s * 0.9).sin().max(0.0) * 0.4;
                }
                _ => {}
            }
            let mut l = e.lit;
            if e.look <= 0.0 {
                e.look = 0.25;
                l.feel(&mut r, e.at + Vec3::Y * 2.5, 0.25, &self.air);
                l.cell = [q(8), q(4), q(0), q(12)];
                e.lit = l;
            }
            e.look -= dt;
            g.light(&l, 1.0, beat);
        }
    }
}
