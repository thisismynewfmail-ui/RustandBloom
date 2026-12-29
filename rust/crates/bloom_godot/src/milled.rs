//! Somebody whom a machine has hold of, as they are drawn: held, and in the end not all of them in one place.
//!
//! How a machine holds somebody it says itself, in every picture anew (`bloom_mill::body::Held`), and what that makes of them is a matter of the animator
//! (`bloom_core::anim::held`). Here is the rest of it. A limb that comes off comes off in that very picture. Nobody is built again for that: on the body
//! nothing is seen of it any more, and the same skin, with the same paint and what was left of the sleeve, hangs by its joint from whatever took it
//! ([`Piece`]), in the place, the turn and the bend it had. By the time it has come to lie as such a thing lies, the real one that is made of it in the simulation
//! can take its place, and nobody will have seen anything. If it is a head that comes off, they are that head from then on, and what is left hanging there is
//! a trunk with nobody in it.
//!
//! Whoever draws people ([`crate::cast::Cast`], and the studio) keeps one [`Pieces`] for each of them, tells it what is being done ([`Milled`]) before they move, and
//! asks afterwards where their joints have got to, because that is what the machine wants to know for its next picture.

use crate::conv;
use crate::pressed::Due;
use crate::rig::NpcRig;
use bloom_core::anim::held::{Hold, Shed};
use bloom_core::anim::servo::Make;
use bloom_core::anim::{Act, Animator, Drive, Stance};
use bloom_core::body::build;
use bloom_core::body::mesh::Surf;
use bloom_core::body::skeleton::{Rest, B, NB};
use bloom_core::droid::Seat;
use bloom_mill::body::{Body, Gait, Goes, Held, Part, J};
use glam::{Affine3A, Quat, Vec3};
use godot::classes::{ArrayMesh, MeshInstance3D, RenderingServer};
use godot::prelude::*;
use std::sync::LazyLock;

/// What is being done to somebody at this moment, as the machine has it.
#[derive(Clone, Debug, Default)]
pub struct Milled {
    /// from the room of the machine to the world, metres
    pub room: Affine3A,
    pub held: Held,
    /// what has come off them and is still to be seen in its grips: which part, and where the joint is now that it was on them by, in that room
    /// (`bloom_mill::rig::Frame::things`)
    pub off: Vec<(Part, Affine3A)>,
    /// what it has drawn apart from them that is still theirs (`Deed::Loose`): the same
    pub apart: Vec<(Part, Affine3A)>,
    /// something has just been done to them that hurts: how much, 0..1
    pub hurts: f32,
    /// it is a press of some kind: what they will be when it has done with them. Said as soon as it has hold of them, because that takes a while to work out (`pressed.rs`)
    pub due: Option<Due>,
    /// they hang there, or lie there, and nothing is being done to them: it is enough to work them out once in so many pictures. (0: in every one)
    pub every: u32,
}

/// Somebody whom nothing holds, and who goes by themselves in the middle of a machine (`Held::goes`): on the spot, upright, and what is under them comes towards them.
#[derive(Clone, Copy)]
pub struct Goer {
    /// where they stand, in the world
    pub node: Affine3A,
    yaw: f32,
    ahead: Vec3,
    goes: Goes,
}
impl Goer {
    pub fn of(m: &Milled) -> Option<Goer> {
        let goes = m.held.goes?;
        let at = m.room * goes.at;
        let ahead = at.transform_vector3(Vec3::NEG_Z).with_y(0.0).normalize_or(Vec3::NEG_Z);
        let yaw = (-ahead.x).atan2(-ahead.z);
        Some(Goer { node: Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), at.translation.into()), yaw, ahead, goes })
    }
    /// What they are told. The ground stands still in the world in which they go, and they get on in it by the steps they have in the street; they are only drawn so much further back.
    pub fn tells<'a>(&self, m: &Milled, tall: f32, d: &Drive<'a>, level: &'a dyn Fn(f32, f32, f32) -> (f32, Vec3)) -> Drive<'a> {
        let (at, on) = (Vec3::from(self.node.translation), self.ahead * self.goes.gone);
        let sees = m.held.sees.map_or(at + self.ahead * 4.0 + Vec3::Y * tall * 0.85, |s| m.room.transform_point3(s));
        let stance = if self.goes.falls.abs() > 0.5 { Stance::Down } else if self.goes.sits > 0.5 { Stance::Floor } else if self.goes.gait == Gait::Fours { Stance::Trot } else { Stance::Stand };
        Drive { pos: at + on, yaw: self.yaw, vel: self.ahead * self.goes.speed, stance, gaze: Some(sees + on), ground: level, ..*d }
    }
    /// How high the ground is there, everywhere.
    pub fn high(&self) -> f32 {
        self.node.translation.y
    }
}

/// Which part of somebody hangs on that bone. (What is round the hips is the trunk's, and so is the neck, up to where the head goes on.)
pub fn part_of(bone: usize) -> Seat {
    static OF: LazyLock<[Seat; NB]> = LazyLock::new(|| {
        std::array::from_fn(|i| {
            let b = B::from_index(i);
            Seat::LIMBS.into_iter().find(|s| build::descends(b, s.bone())).unwrap_or(if build::descends(b, B::Head) { Seat::Head } else { Seat::Torso })
        })
    });
    OF[bone]
}
/// Which joint of theirs a machine means when it says where a part of them is (`bloom_mill::body::Part::root`).
pub fn joint_of(s: Seat) -> B {
    match s { Seat::Head => B::Neck, Seat::Torso => B::Chest, s => s.bone() }
}
const fn bit(s: Seat) -> u8 {
    1 << s as u8
}
fn metres(m: Affine3A) -> Affine3A {
    Affine3A { translation: m.translation / 32.0, ..m }
}

/// The corners and faces of a surface that hang on some of the bones, and nothing else.
fn cut_out(s: &Surf, keep: &dyn Fn(usize) -> bool) -> Surf {
    let own = |i: usize| { let w = &s.wgt[i]; let k = (0..4).max_by(|x, y| w[*x].total_cmp(&w[*y])).unwrap_or(0); s.bone[i][k] as usize };
    let mut to = vec![u32::MAX; s.pos.len()];
    let mut out = Surf::default();
    for t in s.idx.chunks_exact(3) {
        if !t.iter().all(|i| keep(own(*i as usize))) {
            continue;
        }
        for i in t {
            let i = *i as usize;
            if to[i] == u32::MAX {
                to[i] = out.pos.len() as u32;
                out.pos.push(s.pos[i]);
                out.nrm.push(s.nrm[i]);
                out.uv.push(s.uv[i]);
                out.col.push(s.col[i]);
                out.bone.push(s.bone[i]);
                out.wgt.push(s.wgt[i]);
            }
            out.idx.push(to[i]);
        }
    }
    out
}

/// A limb that has just come off somebody, cut out of the body it was on.
pub struct Piece {
    node: Gd<MeshInstance3D>,
    skel: Rid,
    rest: Rest,
    pub shed: Shed,
}
impl Drop for Piece {
    fn drop(&mut self) {
        if self.node.is_instance_valid() {
            self.node.queue_free();
        }
        RenderingServer::singleton().free_rid(self.skel);
    }
}
impl Piece {
    /// Where the joint is now that it was on them by, in the space of whatever it hangs in, metres; and so many seconds later than the last time.
    pub fn go(&mut self, joint: &Affine3A, dt: f32) {
        self.shed.step(joint, dt);
        let q = Quat::from_mat3a(&joint.matrix3).normalize();
        let on = Affine3A::from_rotation_translation(q, joint.translation.into());
        let back = on.inverse();
        self.node.set_transform(conv::xf(&on, 1.0));
        let mut rs = RenderingServer::singleton();
        for (b, m) in self.shed.frames(joint, &self.rest) {
            rs.skeleton_bone_set_transform(self.skel, b.i() as i32, conv::xf(&(back * m), 1.0));
        }
    }
    pub fn light(&mut self, v: Vector4) {
        self.node.set_instance_shader_parameter("cell_light", &v.to_variant());
    }
    pub fn lit(&mut self, l: &bloom_core::world::lit::Lit) {
        conv::lit(&mut self.node, l);
    }
    /// Its two joints, as [`Piece::go`] had them last: elbow and wrist, knee and ankle, in the space it hangs in.
    fn joints(&self, joint: &Affine3A) -> [Vec3; 2] {
        self.shed.joints(joint, &self.rest)
    }
}

impl NpcRig {
    /// Cut a limb out of them, as it is at this moment. (It is still on them as well: [`NpcRig::without`].)
    fn piece(&self, s: Seat, on: &mut Gd<Node3D>) -> Option<Piece> {
        let ((p, inst), a) = (self.stuff()?, self.anim.as_ref()?);
        // (how it will lie when it has been lying for a while: as the real one does that is made of it)
        let lies = bloom_core::droid::form::slack(&bloom_core::droid::Lump::from(self.figure()?.limbs[s.hook()?]?));
        let keep = |b: usize| part_of(b) == s;
        let body = cut_out(&p.body, &keep);
        if body.idx.is_empty() {
            return None;
        }
        let mut mesh = ArrayMesh::new_gd();
        conv::add_skinned(&mut mesh, &body);
        let mut rs = RenderingServer::singleton();
        let skel = rs.skeleton_create();
        rs.skeleton_allocate_data(skel, NB as i32);
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&mesh);
        if let Some(m) = inst.get_surface_override_material(0) {
            node.set_surface_override_material(0, &m);
        }
        for k in ["cell_light", "lamp_from", "weathered", "wash"] {
            node.set_instance_shader_parameter(k, &inst.get_instance_shader_parameter(k));
        }
        node.set_layer_mask(inst.get_layer_mask());
        on.add_child(&node);
        rs.instance_attach_skeleton(node.get_instance(), skel);
        let far = p.shape.h / 32.0 * 0.7 + 0.2;
        node.set_custom_aabb(Aabb::new(Vector3::splat(-far), Vector3::splat(far * 2.0)));
        Some(Piece { node, skel, rest: p.rest.clone(), shed: Shed::of(a, s, &lies) })
    }
    /// What is left of them when their head has come off: as it hangs there at this moment, with nobody in it.
    fn trunk(&self, on: &mut Gd<Node3D>) -> Option<Gd<NpcRig>> {
        let a = self.anim.clone()?;
        let mut t = NpcRig::new_alloc();
        on.add_child(&t);
        {
            let mut q = t.bind_mut();
            q.twin(self);
            q.anim = Some(a);
            q.without(bit(Seat::Head));
        }
        Some(t)
    }
    /// Which parts they were built with, a bit for each; and how a machine sees them.
    pub fn has(&self) -> u8 {
        let Some(f) = self.figure() else { return 0 };
        [f.head.is_some(), f.torso.is_some()].into_iter().chain(f.limbs.iter().map(|l| l.is_some())).enumerate().fold(0, |b, (i, on)| b | (on as u8) << i)
    }
    /// Where their joints are now, in the room of a machine that has hold of them (`node`: from their own space to the world, metres). Nothing, of whoever was born.
    pub fn body(&self, node: &Affine3A, room: &Affine3A) -> Option<Body> {
        Some(self.anim.as_ref()?.body(node, room, self.measure.as_ref()?, self.has() & !self.gone()))
    }
}

/// The head that has come off somebody, who is that head now; and what is left.
struct Parted {
    trunk: Gd<NpcRig>,
    make: Make,
    /// their head only stands somewhere else, and what is left of them does what it wants (`Held::apart`)
    lives: bool,
    /// where the end of the neck was, seen from the joint that the machine goes by; and how long ago that was
    from: Affine3A,
    t: f32,
}
/// What there is of somebody besides themselves.
#[derive(Default)]
pub struct Pieces {
    limbs: Vec<(Seat, Piece)>,
    parted: Option<Box<Parted>>,
    held: bool,
}
impl Drop for Parted {
    fn drop(&mut self) {
        if self.trunk.is_instance_valid() {
            self.trunk.queue_free();
        }
    }
}

impl Pieces {
    /// Is there a limb of theirs that was cut out of them here, and is drawn from here?
    pub fn has(&self, p: Part) -> bool {
        self.limbs.iter().any(|l| l.0 == Seat::ALL[p as usize])
    }
    /// Nothing has hold of them any more, and nothing of them lies about.
    pub fn let_go(&mut self, rig: &mut NpcRig) {
        if std::mem::take(&mut self.held) {
            rig.press_off();
            self.limbs.clear();
            self.parted = None;
            rig.without(0);
            if let Some(a) = &mut rig.anim {
                a.held_by(None);
            }
        }
    }
    /// Before they move: what has hold of them, and what has come off them since the last picture, which is cut off here as it was in that. `make`: what they are put
    /// together out of; what comes back is what there is of that by now, and that is what the animator is to be told. `on`: what the pieces hang in; its space is the
    /// world's. `long_ago`: it all happened long before this, and lies as it lies.
    pub fn hold(&mut self, rig: &mut NpcRig, m: &Milled, make: &Make, on: &mut Gd<Node3D>, long_ago: bool) -> Make {
        self.held = true;
        if let Some(due) = m.due { rig.press_soon(due); }
        // (a head that has been stood opposite the rest of them is off them as well, but has not left them: `lives`)
        let halves = m.held.apart.filter(|_| m.off.iter().all(|p| p.0 != Part::Head)).map(|at| (Part::Head, at));
        // (whoever has been built again since without it has none that could be cut off them; but the piece is there still)
        let taken = m.off.iter().chain(&halves).fold(0, |b, p| b | p.0.bit());
        let off = taken & rig.has();
        let headless = off & Part::Head.bit() != 0;
        // ---- what has been put back on them
        if !headless {
            // (whoever goes on as a head leaves the trunk behind for good: it is somebody else's to draw)
            if let Some(p) = self.parted.take().filter(|_| !m.held.neck) {
                // (the face is the one that it has had all the while; everything under it is as it hung there)
                let trunk = p.trunk.bind().anim.clone();
                if let (Some(mut t), Some(a)) = (trunk, &mut rig.anim) {
                    t.faces(a);
                    *a = t;
                }
            }
        }
        for i in (0..self.limbs.len()).rev() {
            let s = self.limbs[i].0;
            if taken & bit(s) == 0 {
                let (_, q) = self.limbs.swap_remove(i);
                let has = rig.has() & bit(s) != 0;
                if let Some(a) = &mut rig.anim {
                    if let Some(at) = a.node().filter(|_| has) {
                        let on = at * metres(a.frames.0[s.bone().i()]);
                        a.takes_back(s, q.joints(&on));
                    }
                }
            }
        }
        // ---- what has come off
        for (p, at) in m.off.iter().chain(&halves) {
            let s = Seat::ALL[*p as usize];
            if off & bit(s) == 0 {
                continue;
            }
            if s.hook().is_some() {
                if self.limbs.iter().all(|l| l.0 != s) {
                    if let Some(mut q) = rig.piece(s, on) {
                        // (an arm that has been set, joint by joint, stays as it has been set)
                        if let Some(b) = s.hook().filter(|i| *i < 2).map(|i| m.held.bent[i]).filter(|b| b.iter().any(Option::is_some)) { q.shed.holds(&b); }
                        if long_ago { q.shed.settle(); }
                        self.limbs.push((s, q));
                    }
                }
            } else if s == Seat::Head && self.parted.is_none() {
                let from = match rig.anim.as_ref().filter(|a| a.has_trunk() && !long_ago) {
                    // (`apart` is the end of their neck itself, and no joint under it)
                    Some(a) if halves.is_some() => a.node().map_or(Affine3A::IDENTITY, |n| (m.room * *at).inverse() * n * metres(a.neck_now())),
                    Some(a) => metres(a.frames.0[B::Neck.i()]).inverse() * metres(a.neck_now()),
                    None => Affine3A::IDENTITY,
                };
                if let Some(trunk) = rig.trunk(on) {
                    self.parted = Some(Box::new(Parted { trunk, make: *make, lives: halves.is_some(), from, t: if long_ago { 9.0 } else { 0.0 } }));
                }
            }
        }
        // ---- and what is left
        let mut left = *make;
        let gone = |make: &mut Make, bits: u8| (0..6).filter(|i| bits & 1 << i != 0).for_each(|i| make.parts[i] = None);
        if headless {
            rig.without(!bit(Seat::Head));
            gone(&mut left, !bit(Seat::Head));
        } else {
            rig.without(off);
            gone(&mut left, off);
        }
        let Some(k) = rig.measure else { return left };
        if let Some(p) = &mut self.parted {
            p.lives = halves.is_some();
            p.make = if p.lives { *make } else { Make { on: false, charge: 0.0, ghost: false, ..*make } };
            p.make.parts[0] = None;
            gone(&mut p.make, off);
            // (the hands have not heard yet: for some seconds they go on closing on something, and open again)
            let since = p.t;
            let ease = |u: f32| { let u = u.clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) };
            let late = if p.lives { 0.0 } else { ease((since - 0.6) / 0.5) * (1.0 - ease((since - 6.5) / 2.0)) };
            let fist = [0usize, 1].map(|i| m.held.fist[i].or((late > 0.01).then(|| 0.25 + 0.7 * late * (since * 1.9 + i as f32 * 1.3).sin().max(0.0).powi(2))));
            let mut t = p.trunk.bind_mut();
            t.without(off);
            let h = Held { fight: if p.lives { m.held.fight } else { 0.0 }, sees: None, mask: Default::default(), fist, ..m.held.clone() };
            if let Some(a) = &mut t.anim {
                let h = Hold::of(&h, &m.room, a, &k);
                a.held_by(Some(h));
            }
        }
        // (whoever is a block by now is where the chamber is that has made it, or where the machine has the middle of it)
        let block = rig.figure().and_then(|f| f.pressed.as_ref()).map(|q| m.room * m.held.crush.as_ref().map_or(m.held.seat, |c| c.room) * Affine3A::from_translation(Vec3::NEG_Y * q.size[1] * 0.5));
        let Some(a) = &mut rig.anim else { return left };
        let hold = if let Some(seat) = block { Hold { seat, neck: true, fight: m.held.fight, sees: m.held.sees.map(|s| m.room.transform_point3(s)), ..Default::default() } } else { match (&self.parted, m.off.iter().chain(&halves).find(|p| p.0 == Part::Head)) {
            (Some(p), Some((_, joint))) => {
                // (it goes by the joint that was under it; and from where it was to where such a thing is on that, in a moment or two)
                let k = { let u = (p.t / 0.4).clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) };
                let (q, at) = (Quat::from_mat3a(&p.from.matrix3).slerp(Quat::IDENTITY, k), Vec3::from(p.from.translation) * (1.0 - k));
                let seat = m.room * *joint * Affine3A::from_rotation_translation(q, at);
                Hold { seat, neck: true, fight: m.held.fight.max(0.25), sees: m.held.sees.map(|s| m.room.transform_point3(s)), mask: bloom_mill::body::Mask { gaze: m.held.mask.gaze.map(|s| m.room.transform_point3(s)), ..m.held.mask }, asks: m.held.asks, ..Default::default() }
            }
            _ => Hold::of(&m.held, &m.room, a, &k),
        } };
        if m.held.goes.is_some() && self.parted.is_none() {
            // (nothing has hold of them: they go, and `cast.rs` says over what)
            if a.is_held() { a.held_by(None); a.teleport(); }
            return left;
        }
        a.held_by(Some(hold));
        if m.hurts > 0.0 {
            a.hurts(m.hurts);
        }
        left
    }
    /// The trunk that they left behind moves as well, as far as it moves. `dt` as for them.
    pub fn follow(&mut self, dt: f32, d: &Drive) {
        let Some(p) = &mut self.parted else { return };
        p.t += dt;
        let mut t = p.trunk.bind_mut();
        let Some(a) = &mut t.anim else { return };
        // (what has only been taken from under its head feels what that feels)
        let (mood, signs) = if p.lives { (d.mood, d.signs) } else { Default::default() };
        a.update(dt, &Drive { mood, signs, talk: 0.0, act: Act::None, gaze: None, tgt: None, stance: Stance::Stand, make: Some(&p.make), ..*d });
        let node = a.node();
        t.show(None);
        if let Some(n) = node {
            t.base_mut().set_transform(conv::xf(&n, 1.0));
        }
    }
    /// Where the joints of whatever the machine has hold of are now, in its room: of them, or of the trunk that they left there. `stands`: where they are, if nothing holds them.
    pub fn body(&self, rig: &NpcRig, room: &Affine3A, stands: Option<Affine3A>) -> Option<Body> {
        if let Some(p) = &self.parted {
            let t = p.trunk.bind();
            let node = t.anim.as_ref()?.node()?;
            let mut b = t.anim.as_ref()?.body(&node, room, rig.measure.as_ref()?, rig.has() & !t.gone());
            if p.lives {
                // (their head and their face are where those are)
                let own = rig.anim.as_ref()?;
                let h = own.body(&own.node()?, room, rig.measure.as_ref()?, Part::Head.bit());
                for j in [J::Head, J::Face] { b.at[j as usize] = h.at[j as usize]; }
                b.has |= Part::Head.bit();
            }
            return Some(b);
        }
        rig.body(&rig.anim.as_ref()?.node().or(stands)?, room)
    }
    /// After everything has moved: whatever has come off hangs where it is now. `m` as the machine has it by then.
    pub fn hang(&mut self, rig: &mut NpcRig, m: &Milled, dt: f32) {
        for (s, q) in &mut self.limbs {
            if let Some((_, joint)) = m.off.iter().find(|p| Seat::ALL[p.0 as usize] == *s) {
                q.go(&(m.room * *joint), dt);
            }
        }
        let node = rig.anim.as_ref().and_then(|a: &Animator| a.node());
        for s in Seat::ALL {
            let at = m.apart.iter().find(|p| Seat::ALL[p.0 as usize] == s).zip(node).map(|(p, n)| n.inverse() * m.room * p.1);
            rig.draw_apart(s, at);
        }
        // ---- and what walls, rolls or a fire make of them just now
        if let Some(n) = node {
            rig.press(m.held.crush.as_ref(), m.held.fold, &(n.inverse() * m.room));
        }
    }
    /// The same light on all of it as is on them.
    pub fn light(&mut self, f: &mut dyn FnMut(Vec3) -> Vector4) {
        for (_, q) in &mut self.limbs {
            let v = f(conv::g3(q.node.get_position()));
            q.light(v);
        }
        if let Some(p) = &mut self.parted {
            let v = f(conv::g3(p.trunk.get_position()));
            p.trunk.bind_mut().light(v);
        }
    }
    pub fn lit(&mut self, l: &bloom_core::world::lit::Lit) {
        self.limbs.iter_mut().for_each(|q| q.1.lit(l));
        if let Some(p) = &mut self.parted {
            p.trunk.bind_mut().lit(l);
        }
    }
}
