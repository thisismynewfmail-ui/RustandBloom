//! A nest as one sees it: the racks that go round under its roofs, its machines at work on somebody, whoever has been made into something and what they have been made into, the bearers on their way, and the thing that
//! hangs down into the hall.
//!
//! What goes on there is known to the simulation (`life/nest`), which says it once a step ([`Look`]); what each of these looks like, and how it moves, to `bloom_mill/src/nest`. Nothing is decided here. Everything that
//! there is more than one of is one model with as many parts (`Rig::many`), and stands in the nest's own room, so that all of it reads the one lattice of light that there is for the house (`mill.rs`, `Floor::hall`).
//!
//! Whoever is near is there in person (`cast.rs`), and what has hold of them is put where they are; whoever is farther off is a figure in the model, in their own two colours.

use crate::cast::Cast;
use crate::cords::{Sort, Tied};
use crate::conv;
use crate::heads::round_it;
use crate::mill::{Cooked, Floor, Kind};
use bloom_core::civ::own::nest::numbers::{self as plan_of, plan, Form, Works, HANGS};
use bloom_core::life::nest::craft::{Aloft, Leg};
use bloom_core::life::nest::look::Look;
use bloom_core::life::nest::{At, CRANE};
use bloom_core::life::person::Id;
use bloom_core::world::chunk::{Reader, Store};
use bloom_mill::nest::{benches, carriers, craft, places, score, shells};
use bloom_mill::rig::{Pose, Rig};
use glam::{Affine3A, Quat, Vec3};
use godot::classes::{CylinderMesh, MeshInstance3D, Node3D, OmniLight3D, ShaderMaterial};
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::{Arc, Mutex};

const HALL: u64 = 1;
const RACKS: u64 = 2;
const RAIL: u64 = 3;
const CRANES: u64 = 4;
const STEM: u64 = 5;
const IDOLS: u64 = 6;
const BELT: u64 = 7;
const BINS: u64 = 8;
const LOOPS: u64 = 520;
const LOADS: u64 = 524;
const ARMFULS: u64 = 528;
const CRAFT: u64 = 512;
const BEARER: u64 = 16;
const BENCH: u64 = 64;
const PLACE: u64 = 128;
const SHELL: u64 = 192;

/// How high over the combs the crane goes, and from where to where across them.
const OVER: (f32, f32, f32) = (8.4, 32.6, -43.35);
/// Where the thing in the roof grows out of it, and how long it is.
const ROOT: (f32, f32) = (-11.5, 22.0);
/// So much larger than life are those along the walls.
const GREAT: f32 = 1.62;
/// Where there are bins for balls: the middle of each, on its floor.
const BIN: [[f32; 3]; 2] = [[11.0, -37.0, 80.2], [9.5, -25.0, 40.87]];

/// The names of the models. (A name is what a kind is known by, and has to last for ever.)
fn bench_name(w: Works) -> &'static str {
    match w {
        Works::Count => "nest.bench.count", Works::Table => "nest.bench.table", Works::Comb => "nest.bench.comb", Works::Square => "nest.bench.square", Works::Turn => "nest.bench.turn", Works::Roll => "nest.bench.roll", Works::Set => "nest.bench.set", Works::Glass => "nest.bench.glass",
        Works::Crown => "nest.bench.crown", Works::Tap => "nest.bench.tap", Works::Fit => "nest.bench.fit", Works::Thread => "nest.bench.thread", Works::Helm => "nest.bench.helm", Works::Vat => "nest.bench.vat", Works::Undo => "nest.bench.undo", Works::Hang => "nest.bench.hang", Works::Let => "nest.bench.let",
    }
}
fn shell_name(f: Form) -> &'static str {
    match f {
        Form::Caged => "nest.shell.caged", Form::Celled => "nest.shell.celled", Form::Cubed => "nest.shell.cubed", Form::Balled => "nest.shell.balled", Form::Leaved => "nest.shell.leaved", Form::Posted => "nest.shell.posted", Form::Lamped => "nest.shell.lamped", Form::Voiced => "nest.shell.voiced",
        Form::Tapped => "nest.shell.tapped", Form::Reeded => "nest.shell.reeded", Form::Spun => "nest.shell.spun", Form::Helmed => "nest.shell.helmed", Form::Hearted => "nest.shell.hearted", Form::Shown => "nest.shell.shown", Form::Jarred => "nest.shell.jarred",
    }
}
fn place_name(f: Form) -> &'static str {
    match f {
        Form::Caged => "nest.place.caged", Form::Celled => "nest.place.celled", Form::Cubed => "nest.place.cubed", Form::Balled => "nest.place.balled", Form::Leaved => "nest.place.leaved", Form::Posted => "nest.place.posted", Form::Lamped => "nest.place.lamped", Form::Voiced => "nest.place.voiced",
        Form::Tapped => "nest.place.tapped", Form::Reeded => "nest.place.reeded", Form::Spun => "nest.place.spun", Form::Helmed => "nest.place.helmed", Form::Hearted => "nest.place.hearted", Form::Shown => "nest.place.shown", Form::Jarred => "nest.place.jarred",
    }
}
pub fn ours(make: &str) -> bool {
    make.starts_with("nest.")
}
/// How many copies of a shell there are: one for everybody who can be in that form at once, wherever they are with it.
fn shells_of(f: Form) -> usize {
    plan().seats(f).len() + 4
}

/// One of each, for whoever moves them: a model of many has the parts of all of them one after another.
static ONE: Mutex<Option<FxHashMap<&'static str, Arc<Rig>>>> = Mutex::new(None);
fn one(make: &'static str) -> Option<Arc<Rig>> {
    ONE.lock().ok()?.as_ref()?.get(make).cloned()
}
/// (the millwright's thread)
pub fn model(k: &Kind) -> Option<Cooked> {
    let l = plan();
    let (lo, hi) = (Vec3::new(0.0, -59.0, -2.0), Vec3::new(96.0, 24.0, 114.0));
    let n = k.long as usize;
    let single = |r: Rig| (r, 0usize);
    let (rig, copies) = match k.make {
        "nest.rack" => (carriers::rack(), n),
        "nest.load" => (carriers::load(), n),
        "nest.armful" => (carriers::armful(), n),
        "nest.loop0" => single(carriers::rail(&l.loops[0].0, &|p| if p.y > -24.5 { 1.3 } else { 1.45 })),
        "nest.loop1" => single(carriers::rail(&l.loops[1].0, &|p| if p.y > -24.5 { 1.3 } else { 1.45 })),
        "nest.rail" => single(carriers::rail(&l.round, &|p| if p.y > -24.5 { 2.45 } else { 1.45 })),
        "nest.crane" => single(carriers::crane(OVER.0, OVER.1, OVER.2)),
        "nest.bearer" => single(carriers::bearer()),
        "nest.stem" => single(places::stem(ROOT.1)),
        "nest.craft" => return { let r = craft::craft(); if let Ok(mut m) = ONE.lock() { m.get_or_insert_default().insert("nest.craft", Arc::new(r.clone().handed_over())); } Some(Cooked::of(r, Vec3::splat(-7.5), Vec3::splat(7.5))) },
        "nest.idol" => (places::idol(), n),
        "nest.belt" => single(places::belt(plan_of::BELT.2)),
        "nest.bin" => (places::bin(3, 2), n),
        m => {
            if let Some(w) = Works::ALL.into_iter().find(|w| bench_name(*w) == m) { single(benches::bench(w)) }
            else if let Some(f) = Form::ALL.into_iter().find(|f| shell_name(*f) == m) { (shells::shell(f), n) }
            else if let Some(f) = Form::ALL.into_iter().find(|f| place_name(*f) == m) { (places::place(f), n) }
            else { return None }
        }
    };
    let name = k.make;
    let bones = Arc::new(rig.clone().handed_over());
    if let Ok(mut m) = ONE.lock() { m.get_or_insert_default().insert(name, bones); }
    let rig = if copies > 0 { rig.many(copies) } else { rig };
    Some(Cooked::of(rig, lo, hi))
}

/// Which floors one sees from where one is. (The hall is seen from the head of the stair, and nothing of it from the street.)
#[derive(Clone, Copy)]
struct Sees { yard: bool, sill: bool, hall: bool, low: bool }
impl Sees {
    fn from(y: f32) -> Sees {
        Sees { yard: y > -13.0, sill: y > -16.0 && y < 3.0, hall: y < -1.0 && y > -40.5, low: y < -37.5 }
    }
    fn at(&self, y: f32) -> bool {
        if y > -3.0 { self.yard } else if y > -15.5 { self.sill } else if y > -41.0 { self.hall } else { self.low }
    }
}

#[derive(Default)]
pub struct NestShow {
    floor: Floor,
    /// how many of the things that are to be seen had not been made yet, in the last picture and in this one
    missing: (u32, u32),
    look: Option<Arc<Look>>,
    /// the clock of the nest as it is shown, seconds of its own
    now: f64,
    home: Option<Gd<Node3D>>,
    jars: Vec<Gd<MeshInstance3D>>,
    lights: Vec<Gd<OmniLight3D>>,
    /// how far each of them has minded whoever is before it: those along the walls
    sees: [f32; 16],
    wakes: f32,
    away: f32,
    /// the parts of a row, worked out one after another
    bones: Vec<Affine3A>,
    pub ms: f32,
    /// what of theirs is in the air, as it was said last; and each of them as it is shown
    aloft: Vec<Aloft>,
    ships: FxHashMap<u16, Ship>,
    /// what hangs over the altar
    effigy: Option<Effigy>,
    /// how far each of the machines was when one last listened, and how many stones there were
    heard: [f32; 17],
    stones: u32,
}
/// What they look up at (`tools/blender/nest.py`): a back out of the end wall, a head with horns that turns to whoever is in the hall, and between its ribs the heart of the place. Its jaw goes with that.
struct Effigy {
    rig: crate::herd::Rig,
    /// which way its head is turned, and its eyes, which are quicker: round and up, radians; and how far its mouth is open
    head: [f32; 2],
    eyes: [f32; 2],
    gape: f32,
    /// until somebody asks again how light it is there
    lit: f32,
}
/// Where it comes out of the wall, in the nest's own room; and where its head is from there.
const EFFIGY: Vec3 = Vec3::new(48.0, -36.7, 9.3);
const BROW: Vec3 = Vec3::new(0.0, 11.9, -2.6);
/// The craft on the screen: it goes on by itself between one word from the simulation and the next.
struct Ship {
    at: Vec3,
    yaw: f32,
    vel: Vec3,
    flies: f32,
    beam: f32,
    glows: f32,
    down: f32,
    cone: Gd<MeshInstance3D>,
    lamp: Gd<OmniLight3D>,
    halo: Gd<OmniLight3D>,
    lit: usize,
}

impl NestShow {
    pub fn aloft(&mut self, v: Vec<Aloft>) {
        self.aloft = v;
    }
    /// Is anything of theirs near enough for there to be anything to draw?
    pub fn is_up(&self) -> bool {
        !self.aloft.is_empty() || !self.ships.is_empty()
    }
    /// The craft, wherever they are.
    pub fn ships(&mut self, dt: f32, clock: f32, on: &mut Gd<Node3D>, store: &Arc<Store>) {
        let there: Vec<u16> = self.aloft.iter().map(|a| a.nest).collect();
        let gone: Vec<u16> = self.ships.keys().copied().filter(|k| !there.contains(k)).collect();
        for k in gone { if let Some(mut s) = self.ships.remove(&k) { s.cone.queue_free(); s.lamp.queue_free(); s.halo.queue_free(); self.floor.keep(|q| q != CRAFT + k as u64); } }
        for a in &self.aloft {
            let s = self.ships.entry(a.nest).or_insert_with(|| {
                let mut m = CylinderMesh::new_gd();
                m.set_top_radius(1.25);
                m.set_bottom_radius(3.3);
                m.set_height(1.0);
                m.set_radial_segments(28);
                m.set_rings(1);
                m.set_cap_top(false);
                m.set_cap_bottom(false);
                let mut cone = MeshInstance3D::new_alloc();
                cone.set_mesh(&m);
                let mat = crate::kept::materials("nest_beam", || vec![crate::world::shader("res://shaders/nest_beam.gdshader")])[0].clone();
                cone.set_material_override(&mat);
                cone.set_cast_shadows_setting(godot::classes::geometry_instance_3d::ShadowCastingSetting::OFF);
                let lamp = |c: [f32; 3], r: f32| { let mut o = OmniLight3D::new_alloc(); o.set_color(Color::from_rgb(c[0], c[1], c[2])); o.set_param(godot::classes::light_3d::Param::RANGE, r); o.set_param(godot::classes::light_3d::Param::SPECULAR, 0.0); o };
                let (lamp, halo) = (lamp([0.55, 1.0, 0.88], 22.0), lamp([0.70, 0.44, 1.0], 34.0));
                on.add_child(&cone);
                on.add_child(&lamp);
                on.add_child(&halo);
                Ship { at: a.at, yaw: a.yaw, vel: a.vel, flies: 0.0, beam: 0.0, glows: a.glows, down: a.down, cone, lamp, halo, lit: 0 }
            });
            // ---- towards where it is, as fast as it goes
            let k = (dt * 7.0).min(1.0);
            if s.at.distance(a.at) > 30.0 { s.at = a.at; }
            s.vel = s.vel.lerp(a.vel, k);
            s.at += (a.at - s.at) * k + a.vel * dt * (1.0 - k);
            let turn = (a.yaw - s.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            s.yaw += turn * k;
            let up = !matches!(a.leg, Leg::Home | Leg::Empty | Leg::Land);
            s.flies += ((up as u8 as f32) - s.flies) * (dt * 0.9).min(1.0);
            s.beam += (a.beam - s.beam) * (dt * 5.0).min(1.0);
            s.glows += (a.glows - s.glows) * (dt * 1.5).min(1.0);
            s.down += (a.down - s.down) * k;
            let hover = if s.flies > 0.3 { 0.22 * (clock * 1.1).sin() } else { 0.0 };
            let at = Affine3A::from_rotation_translation(Quat::from_rotation_y(s.yaw), s.at + Vec3::Y * hover);
            let key = CRAFT + a.nest as u64;
            if self.floor.put(key, Kind { make: "nest.craft", variant: 0, house: 0, long: 0 }, at, on, false) {
                let mut r = Reader::new(store);
                let all = self.floor.light_some(key, s.lit, 40, &mut |p| round_it(&mut r, p));
                s.lit = if s.lit + 40 >= all { 0 } else { s.lit + 40 };
                if let Some(r) = one("nest.craft") {
                    let mut p = r.still();
                    let own = Quat::from_rotation_y(-s.yaw) * s.vel;
                    craft::pose_craft(&r, &mut p, clock, s.beam, s.flies, own, s.glows);
                    let f = r.solve(&p, &[]);
                    self.floor.pose(key, &p, &f);
                }
            }
            let long = s.down + 0.6;
            s.cone.set_visible(s.beam > 0.02);
            s.cone.set_transform(conv::xf(&Affine3A::from_scale_rotation_translation(Vec3::new(0.35 + 0.65 * s.beam, long, 0.35 + 0.65 * s.beam), Quat::IDENTITY, s.at - Vec3::Y * long * 0.5), 1.0));
            s.cone.set_instance_shader_parameter("burns", &s.beam.to_variant());
            s.cone.set_instance_shader_parameter("long", &long.to_variant());
            s.lamp.set_visible(s.beam > 0.02);
            s.lamp.set_position(conv::v3(s.at - Vec3::Y * (s.down - 2.6).max(1.0)));
            s.lamp.set_param(godot::classes::light_3d::Param::ENERGY, 5.0 * s.beam);
            s.halo.set_position(conv::v3(s.at - Vec3::Y * 2.0));
            s.halo.set_param(godot::classes::light_3d::Param::ENERGY, 2.6 * s.glows * (0.85 + 0.15 * (clock * 2.3).sin()));
        }
        if self.look.is_none() { self.floor.frame(); self.floor.flush(); }
    }

    pub fn hear(&mut self, look: Option<Arc<Look>>) {
        if let (Some(a), Some(b)) = (&self.look, &look) { if a.nest.town != b.nest.town { self.now = b.nest.time; } } else if let Some(b) = &look { self.now = b.nest.time; }
        self.look = look;
    }
    /// Whatever is not rigid in this picture: leads, between a hand and a neck; what a wright has for fingers; and the hoses round whoever is near and held.
    pub fn cords(&self, cast: &Cast, (leads, wrights): &(Vec<(Id, Id)>, Vec<Id>)) -> Vec<Tied> {
        use bloom_core::body::skeleton::B;
        let mut v = vec![];
        for (id, by) in leads {
            let (Some(hand), Some(neck)) = (cast.bone(*by, B::HandR), cast.ring(*id)) else { continue };
            v.push(Tied { key: 1 << 40 | *id as u64, sort: Sort::Lead, from: Vec3::from(hand.translation), to: Some(neck), long: 2.35, on: *id });
        }
        for w in wrights {
            for (s, b) in [B::HandL, B::HandR].into_iter().enumerate() {
                let Some(h) = cast.bone(*w, b) else { continue };
                for i in 0..4u64 {
                    let a = i as f32 / 4.0 * std::f32::consts::TAU;
                    let from = h.transform_point3(Vec3::new(a.cos() * 1.1, -1.6, a.sin() * 1.1));
                    v.push(Tied { key: 2 << 40 | (*w as u64) << 4 | (s as u64) << 2 | i, sort: Sort::Feeler, from, to: None, long: 0.46 + 0.11 * ((*w as u64 + i) % 4) as f32, on: 0 });
                }
            }
        }
        let Some(look) = &self.look else { return v };
        for id in look.live.iter() {
            let Some(h) = look.nest.held.get(id) else { continue };
            // (where it holds them: their soles, if they stood up in it)
            let Some(m) = cast.soles(*id) else { continue };
            let at = |x: f32, y: f32, z: f32| m.transform_point3(Vec3::new(x, y, z));
            let hand = |b: B| cast.bone(*id, b).map(|q| Vec3::from(q.translation));
            let mut tie = |i: u64, from: Vec3, to: Option<Vec3>, long: f32| if let Some(to) = to { v.push(Tied { key: 3 << 40 | (*id as u64) << 3 | i, sort: Sort::Hose, from, to: Some(to), long: long.max(from.distance(to) * 1.12), on: *id }) };
            match h.at {
                At::Rack(_) => {
                    tie(0, at(-0.34, 2.34, 0.14), hand(B::HandL), 0.85);
                    tie(1, at(0.34, 2.34, 0.14), hand(B::HandR), 0.85);
                    tie(2, at(-0.22, 1.55, 0.30), hand(B::Spine), 0.95);
                    tie(3, at(0.22, 0.55, 0.30), hand(B::FootR), 0.80);
                }
                At::Seat(Form::Tapped, _) => { tie(0, at(-0.05, 1.70, 0.70), hand(B::FArmL), 1.35); tie(1, at(0.05, 1.70, 0.70), hand(B::FArmR), 1.35); }
                At::Seat(Form::Voiced, _) => for i in 0..3 { let x = (i as f32 - 1.0) * 0.16; tie(i, at(x, 2.55, 0.42), cast.nape(*id).map(|n| n.transform_point3(Vec3::new(x * 0.6, 0.24, 0.06))), 0.95); },
                At::Seat(Form::Hearted, _) => for i in 0..4 { let x = (i as f32 - 1.5) * 0.5; tie(i, at(x, 3.4 + 0.2 * (i % 2) as f32, 0.5), hand(if i % 2 == 0 { B::Chest } else { B::Spine }), 2.4); },
                At::Seat(Form::Reeded, _) => { tie(0, at(-0.42, 1.95, 0.36), cast.nape(*id).map(|n| n.transform_point3(Vec3::new(0.0, 0.06, -0.12))), 1.2); }
                At::In(_) => { tie(0, at(-0.55, 2.1, 0.5), hand(B::HandL), 1.5); tie(1, at(0.55, 2.1, 0.5), hand(B::HandR), 1.5); }
                _ => {}
            }
        }
        v
    }
    /// What goes on in it that one can hear and that does not stop: which, where in the world, how loud, how high, and how far it carries, metres.
    pub fn hums(&self) -> Vec<(u32, &'static str, Vec3, f32, f32, f32)> {
        let mut v = vec![];
        for (k, s) in &self.ships { if s.flies > 0.1 { v.push((900 + *k as u32, "nest.craft", s.at, 0.35 + 0.65 * s.flies, 0.92 + 0.02 * s.vel.length(), 150.0)); } }
        let Some(look) = &self.look else { return v };
        let n = &look.nest;
        let go = n.quick().min(1.6);
        let w = |x: f32, y: f32, z: f32| look.room.transform_point3(Vec3::new(x, y, z));
        let under = look.you.y < -10.0;
        let some = |f: Form| n.held.values().filter(|h| matches!(h.at, At::Seat(g, _) if g == f)).count() as f32;
        let heart = some(Form::Hearted) > 0.0;
        if under {
            v.push((1, "nest.hall", w(48.0, -29.0, 40.0), 0.75, 0.96 + 0.06 * go, 70.0));
            v.push((2, "nest.choir", w(11.0, -35.5, 15.0), (some(Form::Voiced) / 9.0).min(1.0) * 0.9, 0.88 + 0.14 * go, 34.0));
            v.push((3, "nest.stoke", w(58.0, -50.0, 63.0), 0.35 + 0.6 * n.stock.heat, 1.0, 40.0));
            v.push((4, "nest.bellows", w(37.0, -47.0, 63.5), (some(Form::Reeded) / 8.0).min(1.0), 0.75 + 0.3 * go, 30.0));
            v.push((5, "nest.wheel", w(83.8, -36.0, 29.8), (some(Form::Spun) / 4.0).min(1.0) * 0.8, 0.9 + 0.15 * go, 18.0));
            v.push((6, "nest.vat", w(83.0, -24.0, 60.0), 0.3 + 0.5 * (some(Form::Jarred) / 6.0).min(1.0), 1.0, 18.0));
            if heart { v.push((7, "heart", w(48.0, -32.5, 12.2), 1.0, 0.70 + 0.55 * go, 46.0)); }
            // (the rail: where it is nearest to whoever listens)
            let l = plan();
            let (p, _) = l.along(l.nearest(look.you + Vec3::Y * 3.0));
            v.push((8, "nest.rail", look.room.transform_point3(p), (n.rail_goes().abs() * 2.0).min(1.0) * 0.8, 0.6 + 0.8 * n.rail_goes().abs().min(1.0), 20.0));
        } else if look.you.z > 40.0 {
            // (out of its mouth, for whoever stands before it)
            v.push((1, "nest.hall", w(48.0, 3.0, 72.0), 0.45, 0.96, 40.0));
        }
        v
    }
    /// And what has just happened in it that is heard once: a machine closes on somebody, or opens; a stone drops; a leaf gives way. Which, where, how loud.
    pub fn happened(&mut self) -> Vec<(&'static str, Vec3, f32)> {
        let Some(look) = self.look.clone() else { return vec![] };
        let (n, l) = (&look.nest, plan());
        let mut v = vec![];
        for w in Works::ALL {
            let b = &n.benches[w as usize];
            let (was, now) = (std::mem::replace(&mut self.heard[w as usize], if b.who.is_some() { b.t } else { -1.0 }), b.t);
            let Some(s) = l.stand(w) else { continue };
            if b.who.is_none() || was < 0.0 { continue }
            let at = look.room.transform_point3(s.at + Vec3::Y * 1.6);
            let (on, off) = score::WORK;
            let over = |k: f32| (was < k) != (now < k) && (was - now).abs() < 0.3;
            if over(on) { v.push(("nest.goes", at, 0.8)); }
            if over(off) { v.push(("nest.leaf", at, 0.9)); }
        }
        if n.stock.stones > self.stones && self.stones > 0 { v.push(("nest.lode", look.room.transform_point3(Vec3::new(plan_of::BELT.0, -36.0, plan_of::BELT.1 + 6.0)), 0.7)); }
        self.stones = n.stock.stones;
        v
    }
    /// Is there one in sight?
    pub fn is_there(&self) -> bool {
        self.look.is_some()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, dt: f32, eye: Vec3, cast: &Cast, on: &mut Gd<Node3D>, store: &Arc<Store>, seen_from: Option<Vec3>) {
        let Some(look) = self.look.clone() else {
            // (nobody comes back in a hurry who has not come back for a minute)
            self.away += dt;
            if self.away > 60.0 && self.home.is_some() { self.clears(); }
            return;
        };
        self.away = 0.0;
        let began = std::time::Instant::now();
        let n = &look.nest;
        // ---- the clock runs on by itself, and is put right a little at a time
        self.now += dt as f64;
        let off = n.time - self.now;
        if off.abs() > 1.0 { self.now = n.time } else { self.now += off * (dt as f64 * 3.0).min(1.0) }
        let ahead = (self.now - n.time) as f32;
        let t = self.now as f32 % 86_400.0;
        let home = self.home.get_or_insert_with(|| { let h = Node3D::new_alloc(); on.add_child(&h); h }).clone();
        let mut home = home;
        home.set_visible(true);
        let mine = look.room.inverse().transform_point3(eye);
        let sees = Sees::from(seen_from.map_or(mine.y, |p| look.room.inverse().transform_point3(p).y));
        let go = n.quick();
        let l = plan();
        self.missing = (self.missing.1, 0);

        // ---- the light of the house, a few places of it in every picture
        self.floor.hall(HALL, look.room, Vec3::new(0.0, -58.0, 0.0), Vec3::new(96.0, 12.0, 112.0), 3.5);
        { let mut r = Reader::new(store); self.floor.hall_lit(HALL, &mut |p| round_it(&mut r, p)); }

        // ---- the rail, and whoever hangs on it
        let racks = l.racks();
        if self.put(RAIL, "nest.rail", 0, &look, &mut home, sees.hall) {}
        if self.put(RACKS, "nest.rack", racks, &look, &mut home, sees.hall) {
            let mut on_it: Vec<Option<Id>> = vec![None; racks];
            for (id, h) in &n.held { if let At::Rack(k) = h.at { if let Some(q) = on_it.get_mut(k as usize) { *q = Some(*id); } } }
            let gone = n.round as f32 + n.rail_goes() * ahead;
            self.row(RACKS, "nest.rack", racks, &look, |r, p, i| {
                let who = on_it[i];
                let at = who.filter(|id| look.live.contains(id)).and_then(|id| cast.soles(id)).map(|m| look.room.inverse() * m).or_else(|| who.and_then(|id| n.holds(id, ahead)).map(|h| h.at)).unwrap_or_else(|| empty_rack(n, i as u16, ahead, t));
                carriers::pose_rack(r, p, who.is_some(), who.is_some_and(|id| !look.live.contains(&id) || cast.soles(id).is_none()), gone);
                Some((at, who))
            });
        }

        // ---- the two others, and what hangs on those: they go the other way, and never stop
        for i in 0..2 {
            self.put(LOOPS + i as u64, ["nest.loop0", "nest.loop1"][i], 0, &look, &mut home, sees.hall);
            let count = (l.loops[i].1 / plan_of::LOAD) as usize;
            if self.put(LOADS + i as u64, "nest.load", count, &look, &mut home, sees.hall) {
                let gone = t * 0.34 * go.clamp(0.1, 1.3) * if i == 0 { -1.0 } else { 1.0 };
                self.row(LOADS + i as u64, "nest.load", count, &look, |r, p, k| {
                    let (at, way) = l.along_the_loop(i, k as f32 * l.loops[i].1 / count as f32 + gone);
                    let roll = bloom_core::rng::hash01(0x10AD + i as u64, &[k as i64]);
                    carriers::pose_load(r, p, (roll * 8.0) as usize, 5.0 * (t * 1.7 + k as f32 * 1.1).sin());
                    let flat = way.with_y(0.0).normalize_or(Vec3::X);
                    Some((Affine3A::from_rotation_translation(Quat::from_rotation_y((-flat.z).atan2(flat.x)), at), None))
                });
            }
        }

        // ---- what whoever goes about under a helmet has in her arms
        let arms: Vec<(Id, usize)> = n.toil.iter().filter(|q| q.1.laden()).map(|q| (*q.0, q.1.what.sort())).collect();
        let count = l.seats(Form::Helmed).len();
        if self.put(ARMFULS, "nest.armful", count, &look, &mut home, !arms.is_empty()) {
            self.row(ARMFULS, "nest.armful", count, &look, |r, p, i| {
                let (id, sort) = *arms.get(i)?;
                carriers::pose_armful(r, p, sort, 0.0);
                // (where her hands really are, if she is there; and about there, if she is only a figure in a picture)
                let at = match cast.lap(id) { Some(m) if look.live.contains(&id) => look.room.inverse() * m, _ => n.holds(id, ahead)?.at * Affine3A::from_translation(Vec3::new(0.0, 1.06, -0.30)) };
                Some((at, Some(id)))
            });
        }

        // ---- the machines
        for w in Works::ALL {
            let Some(s) = l.stand(w) else { continue };
            let key = BENCH + w as u64;
            if !self.put(key, bench_name(w), 0, &look, &mut home, sees.at(s.at.y)) { continue }
            let Some(r) = one(bench_name(w)) else { continue };
            let b = &n.benches[w as usize];
            let k = if b.on { (b.t + ahead * go * b.pace / score::lasts(w) * if b.back { -1.0 } else { 1.0 }).clamp(0.0, 1.0) } else { b.t };
            let far = b.who.is_some_and(|id| !look.live.contains(&id));
            let mut p = r.still();
            benches::pose(w, &r, &mut p, k, b.who.is_some(), far && !b.who.and_then(|id| n.held[&id].form).is_some_and(shells::has_one), b.on, b.back, t);
            let room = s.room();
            let mut f = r.solve(&p, &[]);
            for q in &mut f.bones { *q = room * *q; }
            self.floor.pose(key, &p, &f);
            if let Some(id) = b.who { self.tones(key, &r, 0, look.tones.get(&id)); }
        }

        // ---- what carries them about
        for i in 0..CRANE {
            let key = BEARER + i as u64;
            let b = &n.bearers[i];
            if !self.put(key, "nest.bearer", 0, &look, &mut home, sees.at(b.at[1])) { continue }
            let Some(r) = one("nest.bearer") else { continue };
            let (m, has) = n.bearer(i, ahead);
            let goes = b.job.is_some_and(|j| matches!(j.leg, 0 | 2));
            let walked = b.job.map_or(0.0, |j| j.done);
            let mut p = r.still();
            let to = m.inverse().transform_point3(mine);
            let looks = if to.length() < 9.0 && to.z < 0.5 { [(-to.x).atan2(-to.z).clamp(-1.0, 1.0), ((to.y - 1.2) / to.length().max(0.5)).clamp(-0.6, 0.6)] } else { [(t * 0.4 + i as f32).sin() * 0.6, 0.0] };
            carriers::pose_bearer(&r, &mut p, walked + ahead * if goes { 1.6 } else { 0.0 }, if goes { 1.5 } else { 0.0 }, has, looks, t + i as f32);
            let mut f = r.solve(&p, &[]);
            for q in &mut f.bones { *q = m * *q; }
            self.floor.pose(key, &p, &f);
        }
        if self.put(CRANES, "nest.crane", 0, &look, &mut home, sees.low) {
            if let Some(r) = one("nest.crane") {
                let (m, has) = n.bearer(CRANE, ahead);
                let mut p = r.still();
                carriers::pose_crane(&r, &mut p, OVER.2, m.translation.into(), has, has > 0.02);
                let f = r.solve(&p, &[]);
                self.floor.pose(CRANES, &p, &f);
            }
        }

        // ---- where they are who have been made into something, and what they have been made into
        let mut of: FxHashMap<Form, Vec<Option<Id>>> = FxHashMap::default();
        for (id, h) in &n.held { if let At::Seat(f, k) = h.at { let v = of.entry(f).or_insert_with(|| vec![None; l.seats(f).len()]); if let Some(q) = v.get_mut(k as usize) { *q = Some(*id); } } }
        for f in Form::ALL {
            let seats = l.seats(f);
            let Some(first) = seats.first() else { continue };
            let there = sees.at(first.translation.y) || f == Form::Balled && sees.hall;
            if places::has_one(f) {
                // (two to a cage, and it stands once for both)
                let count = if f == Form::Caged { seats.len() / 2 } else { seats.len() };
                let key = PLACE + f as u64;
                if self.put(key, place_name(f), count, &look, &mut home, there) {
                    let none = vec![];
                    let who = of.get(&f).unwrap_or(&none);
                    self.row(key, place_name(f), count, &look, |r, p, i| {
                        if f == Form::Caged {
                            let (a, b) = (seats[i * 2], seats[i * 2 + 1]);
                            let full = n.is_shut(i as u16);
                            places::pose(f, r, p, full, false, go, t, i, 0.0);
                            let at = (Vec3::from(a.translation) + Vec3::from(b.translation)) * 0.5;
                            return Some((Affine3A { translation: at.into(), ..a }, None));
                        }
                        let id = who.get(i).copied().flatten();
                        let far = id.is_some_and(|id| !look.live.contains(&id));
                        let y = seats[i].translation.y;
                        places::pose(f, r, p, id.is_some(), far, go, t, i, if f == Form::Lamped { if y < -28.0 { -18.0 - y } else { -20.2 - y } } else { 0.0 });
                        Some((seats[i], id))
                    });
                }
            }
            if !shells::has_one(f) { continue }
            // ---- the shells: whoever is in this form, wherever they are with it; and whoever is just being made into it
            let key = SHELL + f as u64;
            let mut who: Vec<(Id, f32)> = vec![];
            for (id, h) in &n.held {
                if let At::In(w) = h.at {
                    let b = &n.benches[w as usize];
                    let k = if b.on { (b.t + ahead * go * b.pace / score::lasts(w) * if b.back { -1.0 } else { 1.0 }).clamp(0.0, 1.0) } else { b.t };
                    if w.makes() == Some(f) || w == Works::Undo && h.form == Some(f) { who.push((*id, score::moment(w, k).shut)); }
                } else if h.form == Some(f) { who.push((*id, 1.0)); }
            }
            who.retain(|(id, _)| n.holds(*id, 0.0).is_some_and(|h| sees.at(h.at.translation.y)));
            let count = shells_of(f);
            if !self.put(key, shell_name(f), count, &look, &mut home, !who.is_empty() && (sees.hall || sees.low)) { continue }
            let beat = places::beats(t, go);
            self.row_on(key, shell_name(f), count, &look, |r, p, i| {
                let (id, shut) = *who.get(i)?;
                // (whoever goes about under a helmet is held by nothing else, and has no hold that one could ask for her soles)
                let near = look.live.contains(&id).then(|| if f == Form::Helmed { cast.nape(id) } else { cast.soles(id) }).flatten();
                let at = match near {
                    Some(m) if f != Form::Helmed => look.room.inverse() * m,
                    _ => n.holds(id, ahead)?.at,
                };
                shells::pose(f, r, p, shut, near.is_none(), beat, t, id);
                Some((at, Some(id)))
            }, |r, id, own, there| {
                // what sits on her head goes where her head really is, and is as large as that
                let (parts, nape, size) = shells::on_head(f);
                if parts.is_empty() || !look.live.contains(&id) { return }
                let Some(head) = cast.nape(id) else { return };
                let to = look.room.inverse() * head * Affine3A::from_scale(size) * Affine3A::from_translation(-nape);
                for n in parts { if let Some(b) = r.has(n) { there[b as usize] = to * own[b as usize]; } }
            });
        }

        // ---- the thing in the roof, and those along the walls
        let hall = mine.y < -14.0 && mine.y > -40.5;
        // (and if there is nobody there for it, it does not look at anybody)
        let seen_there = hall && !look.unseen;
        self.wakes += ((if seen_there { 0.35 + 0.65 * look.minds } else { 0.15 }) - self.wakes) * (dt * 0.4).min(1.0);
        if self.put(STEM, "nest.stem", 0, &look, &mut home, sees.hall) {
            if let Some(r) = one("nest.stem") {
                let root = Vec3::new(plan_of::STEM.0, ROOT.0, plan_of::STEM.1);
                let mut p = r.still();
                places::pose_stem(&r, &mut p, t, self.wakes, seen_there.then(|| mine - root));
                let mut f = r.solve(&p, &[]);
                for q in &mut f.bones { *q = Affine3A::from_translation(root) * *q; }
                self.floor.pose(STEM, &p, &f);
            }
        }
        if self.put(IDOLS, "nest.idol", l.idols.len(), &look, &mut home, sees.hall) {
            for (i, (at, _)) in l.idols.iter().enumerate() { let want = if seen_there && at.distance(mine) < 9.0 { 1.0 } else { 0.15 + 0.6 * look.minds }; let q = &mut self.sees[i.min(15)]; *q += (want - *q) * (dt * 1.6).min(1.0); }
            let sees = self.sees;
            self.row(IDOLS, "nest.idol", l.idols.len(), &look, |r, p, i| { let (at, yaw) = l.idols[i]; places::pose_idol(r, p, sees[i.min(15)], t + i as f32 * 1.7); Some((Affine3A::from_scale_rotation_translation(Vec3::splat(GREAT), Quat::from_rotation_y(yaw), at), None)) });
        }
        if self.put(BELT, "nest.belt", 0, &look, &mut home, sees.hall) {
            if let Some(r) = one("nest.belt") {
                let mut p = r.still();
                places::pose_belt(&r, &mut p, plan_of::BELT.2, t * 0.28 * n.desk.belt * go.max(0.05));
                let m = Affine3A::from_rotation_translation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2), Vec3::new(plan_of::BELT.0, -37.0, plan_of::BELT.1));
                let mut f = r.solve(&p, &[]);
                for q in &mut f.bones { *q = m * *q; }
                self.floor.pose(BELT, &p, &f);
            }
        }
        if self.put(BINS, "nest.bin", BIN.len(), &look, &mut home, sees.hall) { self.row(BINS, "nest.bin", BIN.len(), &look, |_, _, i| Some((Affine3A::from_translation(Vec3::from(BIN[i])), None))); }

        self.looks_down(&look, &mut home, sees.hall, mine, t, go, dt, store);
        self.jars(&look, &mut home, sees, &of, ahead);
        self.lamps(&look, &mut home, sees, mine, t, go);
        self.floor.frame();
        self.floor.flush();
        self.ms += (began.elapsed().as_secs_f32() * 1e3 - self.ms) * 0.05;
    }

    /// It turns its head to whoever is there, slowly, for there is a good deal of it; its eyes are there first.
    #[allow(clippy::too_many_arguments)]
    fn looks_down(&mut self, look: &Look, home: &mut Gd<Node3D>, seen: bool, mine: Vec3, t: f32, go: f32, dt: f32, store: &Arc<Store>) {
        if self.effigy.is_none() {
            if !seen { return }
            let Some(rig) = crate::herd::Rig::load("effigy") else { return };
            home.add_child(&rig.node);
            self.effigy = Some(Effigy { rig, head: [0.0; 2], eyes: [0.0; 2], gape: 0.0, lit: 0.0 });
        }
        let Some(e) = &mut self.effigy else { return };
        e.rig.node.set_visible(seen);
        if !seen { return }
        let stands = Affine3A::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI), EFFIGY);
        e.rig.node.set_transform(conv::xf(&(look.room * stands), 1.0));
        // ---- where to
        let d = stands.inverse().transform_point3(mine) - BROW;
        let there = !look.unseen && mine.y > -38.0 && mine.y < -11.0 && mine.x > 32.0 && mine.x < 64.0 && d.z < 1.0;
        let sway = [0.16 * (t * 0.21).sin() + 0.05 * (t * 0.57).sin(), -0.34 + 0.07 * (t * 0.17).sin()];
        let want = if there { [(-d.x).atan2(-d.z), d.y.atan2(d.x.hypot(d.z))] } else { sway };
        let want = [want[0].clamp(-0.95, 0.95), want[1].clamp(-1.05, 0.30)];
        for i in 0..2 {
            e.head[i] += (want[i] - e.head[i]) * (dt * 0.75).min(1.0);
            e.eyes[i] += (want[i] - e.head[i] - e.eyes[i]) * (dt * 5.0).min(1.0);
        }
        let turned = |k: f32, a: [f32; 2]| Quat::from_rotation_y(a[0] * k) * Quat::from_rotation_x(a[1] * k);
        e.rig.turn("neck", turned(0.42, e.head));
        e.rig.turn("head", turned(0.58, e.head) * Quat::from_rotation_z(0.035 * (t * 0.31).sin()));
        for n in ["eye.l", "eye.r"] { e.rig.turn(n, turned(1.0, e.eyes.map(|a| a.clamp(-0.45, 0.45)))); }
        // ---- it breathes, and what beats in it opens its mouth; and if the house minds somebody that does, too
        let beat = places::beats(t, go);
        let near = if there { (1.0 - d.length() / 26.0).clamp(0.0, 1.0) } else { 0.0 };
        let open = 0.13 + 0.09 * beat + 0.30 * look.minds + 0.26 * near + 0.04 * (t * 0.6).sin();
        e.gape += (open - e.gape) * (dt * 6.0).min(1.0);
        e.rig.turn("jaw", Quat::from_rotation_x(-e.gape));
        e.rig.turn("tongue", Quat::from_rotation_x(0.12 * (t * 0.83).sin() - 0.30 * near) * Quat::from_rotation_y(0.16 * (t * 0.61).sin()));
        for (n, s) in [("l", -1.0f32), ("r", 1.0)] {
            e.rig.turn(&format!("arm.{n}"), Quat::from_rotation_z(s * (0.035 * (t * 0.29 + s).sin() + 0.05 * look.minds)) * Quat::from_rotation_x(0.05 * (t * 0.23 + 2.0 * s).sin()));
            e.rig.turn(&format!("fore.{n}"), Quat::from_rotation_x(0.06 * (t * 0.37 + 1.4 * s).sin() + 0.02 * beat));
            e.rig.turn(&format!("hand.{n}"), Quat::from_rotation_x(0.10 * (t * 0.47 + s).sin()) * Quat::from_rotation_z(0.06 * (t * 0.33).sin()));
        }
        // ---- by the light there is
        e.lit -= dt;
        if e.lit <= 0.0 {
            e.lit = 0.5;
            let mut r = Reader::new(store);
            let alive = look.nest.held.values().any(|h| h.at == At::Seat(Form::Hearted, 0));
            e.rig.light_by(&mut |p| round_it(&mut r, p), if alive { 1.0 } else { 0.22 }, 0.0);
        }
    }

    /// A model is there, and is to be seen, or it is not.
    fn put(&mut self, key: u64, make: &'static str, count: usize, look: &Look, home: &mut Gd<Node3D>, seen: bool) -> bool {
        // (as soon as nothing is missing any more of what is to be seen from here, what lies further in is made as well: whoever comes down the stairs is not to see faces that have nothing round them yet)
        if !seen && (self.floor.there(key) || self.missing.0 > 0) { self.floor.seen(key, false); return false; }
        let kind = Kind { make, variant: 0, house: 0, long: count as u32 };
        let (lo, hi) = (Vec3::new(-2.0, -60.0, -2.0), Vec3::new(98.0, 24.0, 114.0));
        let ok = self.floor.put_under(key, kind, look.room, Some((lo, hi)), Some(HALL), home, false);
        if ok { self.floor.seen(key, seen); } else if seen { self.missing.1 += 1; }
        ok && seen
    }
    /// A row of the same thing: `f` says how each of them stands, where, and who is in it.
    fn row(&mut self, key: u64, make: &'static str, count: usize, look: &Look, f: impl Fn(&Rig, &mut Pose, usize) -> Option<(Affine3A, Option<Id>)>) {
        self.row_on(key, make, count, look, f, |_, _, _, _| {});
    }
    /// The same; and `fits` may put some of the parts somewhere else: `(the model, who, its parts in its own room, and where they come to in the nest's)`.
    fn row_on(&mut self, key: u64, make: &'static str, count: usize, look: &Look, f: impl Fn(&Rig, &mut Pose, usize) -> Option<(Affine3A, Option<Id>)>, fits: impl Fn(&Rig, Id, &[Affine3A], &mut [Affine3A])) {
        let Some(r) = one(make) else { return };
        let nb = r.bones.len();
        let mut p = r.still();
        for i in 0..count {
            r.still_into(&mut p);
            let q = f(&r, &mut p, i);
            self.bones.clear();
            match &q {
                Some((m, who)) => { let fr = r.solve(&p, &[]); self.bones.extend(fr.bones.iter().map(|b| *m * *b)); if let Some(id) = who { fits(&r, *id, &fr.bones, &mut self.bones); } }
                // (nobody has that one: it is nowhere)
                None => self.bones.resize(nb, Affine3A::from_scale(Vec3::ZERO)),
            }
            let bones = std::mem::take(&mut self.bones);
            if let Some(mut parts) = self.floor.parts(key) { for (k, b) in bones.iter().enumerate() { parts.part(i * nb + k, b, 0.0, 1.0); } }
            self.bones = bones;
            if let Some((_, Some(id))) = q { self.tones(key, &r, i * nb, look.tones.get(&id)); }
        }
    }
    fn tones(&mut self, key: u64, r: &Rig, from: usize, c: Option<&[[u8; 3]; 2]>) {
        let Some(c) = c else { return };
        for (n, c) in [("her.skin", c[0]), ("her.hair", c[1])] { if let Some(b) = r.has(n) { self.floor.tone(key, from + b as usize, c); } }
    }

    /// What stands in the vessels: one sees through it, and so it is drawn by itself.
    fn jars(&mut self, look: &Look, home: &mut Gd<Node3D>, sees: Sees, of: &FxHashMap<Form, Vec<Option<Id>>>, ahead: f32) {
        let l = plan();
        let seats = l.seats(Form::Jarred);
        if !sees.hall { for j in &mut self.jars { j.set_visible(false); } return; }
        while self.jars.len() < seats.len() + 1 {
            let last = self.jars.len() == seats.len();
            let mut m = CylinderMesh::new_gd();
            let (r, h) = if last { (0.72, 1.94) } else { (0.52, 2.06) };
            m.set_top_radius(r);
            m.set_bottom_radius(r);
            m.set_height(h);
            m.set_radial_segments(20);
            m.set_rings(1);
            let mut q = MeshInstance3D::new_alloc();
            q.set_mesh(&m);
            let mat: Gd<ShaderMaterial> = crate::kept::materials("nest_jar", || vec![crate::world::shader("res://shaders/nest_jar.gdshader")])[0].clone();
            q.set_material_override(&mat);
            q.set_cast_shadows_setting(godot::classes::geometry_instance_3d::ShadowCastingSetting::OFF);
            home.add_child(&q);
            self.jars.push(q);
        }
        for (i, j) in self.jars.iter_mut().enumerate() {
            let (at, full, live) = if let Some(s) = seats.get(i) { (Vec3::from(s.translation) + Vec3::Y * 1.0, 1.0f32, of.get(&Form::Jarred).and_then(|v| v.get(i).copied().flatten()).is_some()) } else {
                let Some(s) = l.stand(Works::Vat) else { continue };
                let b = &look.nest.benches[Works::Vat as usize];
                let k = benches::fluid(b.t + ahead * 0.0, b.who.is_some());
                (s.at + Vec3::Y * (0.52 + 0.97 * k), k, b.who.is_some())
            };
            j.set_visible(true);
            j.set_transform(conv::xf(&(look.room * Affine3A::from_scale_rotation_translation(Vec3::new(1.0, full.max(0.02), 1.0), Quat::IDENTITY, at)), 1.0));
            j.set_instance_shader_parameter("lives", &(live as u8 as f32).to_variant());
        }
    }
    /// A few lights that are no block: under the thing in the roof, before the heart, over the machines.
    fn lamps(&mut self, look: &Look, home: &mut Gd<Node3D>, sees: Sees, mine: Vec3, t: f32, go: f32) {
        // (where, what colour, how far, how bright; and whose light it is: 0 the thing in the roof, 1 the heart, 2 the stoke, 3 whatever hangs there)
        const AT: [([f32; 3], [f32; 3], f32, f32, u8); 34] = [
            ([48.0, -28.5, 26.0], [0.66, 0.34, 1.0], 34.0, 7.0, 0), ([48.0, -32.0, 13.6], [1.0, 0.24, 0.16], 17.0, 5.0, 1), ([48.0, -29.0, 44.0], [1.0, 0.76, 0.46], 26.0, 4.2, 3), ([48.0, -27.0, 62.0], [0.80, 0.62, 1.0], 24.0, 3.4, 3),
            ([20.0, -31.0, 75.0], [1.0, 0.62, 0.26], 16.0, 3.4, 3), ([20.0, -31.0, 60.0], [0.70, 0.95, 0.45], 16.0, 2.8, 3), ([20.0, -31.0, 45.0], [1.0, 0.62, 0.26], 16.0, 3.2, 3), ([20.0, -31.0, 30.0], [1.0, 0.74, 0.40], 16.0, 3.4, 3), ([18.0, -31.0, 15.0], [0.72, 0.40, 1.0], 17.0, 3.8, 3),
            ([76.0, -31.0, 75.0], [0.72, 0.40, 1.0], 16.0, 3.8, 3), ([79.0, -31.0, 60.0], [0.95, 0.50, 0.95], 18.0, 3.6, 3), ([76.0, -31.0, 45.0], [0.45, 0.90, 0.82], 16.0, 3.0, 3), ([78.0, -31.0, 30.0], [1.0, 0.62, 0.30], 16.0, 3.2, 3), ([78.0, -31.0, 15.0], [0.45, 0.90, 0.82], 16.0, 3.0, 3),
            ([70.0, -49.0, 63.5], [1.0, 0.30, 0.14], 30.0, 6.0, 2), ([26.0, -49.0, 63.5], [1.0, 0.34, 0.20], 28.0, 4.6, 2), ([26.0, -47.0, 20.0], [0.62, 0.95, 0.40], 26.0, 3.2, 3), ([70.0, -47.0, 20.0], [0.62, 0.95, 0.40], 26.0, 3.2, 3), ([48.0, -10.2, 94.0], [0.74, 0.95, 0.50], 24.0, 3.2, 3), ([48.0, -6.0, 76.0], [1.0, 0.45, 0.30], 12.0, 2.4, 3),
            // (over each of the machines, close: that is what one is to see)
            ([21.0, -31.5, 74.5], [1.0, 0.86, 0.62], 9.0, 5.5, 3), ([21.0, -31.5, 59.5], [0.86, 1.0, 0.70], 9.0, 5.0, 3), ([21.0, -31.5, 44.5], [1.0, 0.86, 0.62], 9.0, 5.5, 3), ([21.0, -31.5, 29.5], [0.86, 1.0, 0.70], 9.0, 5.0, 3), ([21.0, -31.5, 14.5], [0.80, 0.95, 1.0], 9.0, 5.0, 3),
            ([75.0, -31.5, 74.5], [0.95, 0.80, 1.0], 9.0, 5.5, 3), ([75.0, -31.5, 59.5], [1.0, 0.72, 0.86], 9.0, 5.5, 3), ([75.0, -31.5, 44.5], [0.74, 1.0, 0.92], 9.0, 5.0, 3), ([75.0, -31.5, 29.5], [1.0, 0.86, 0.62], 9.0, 5.0, 3), ([75.0, -31.5, 14.5], [0.95, 0.80, 1.0], 9.0, 5.5, 3),
            // the wall of the stoke, and the mouth of the cone
            ([36.0, -48.5, 49.0], [1.0, 0.46, 0.22], 15.0, 5.0, 2), ([52.0, -48.5, 49.0], [1.0, 0.42, 0.20], 15.0, 5.0, 2), ([44.0, -48.5, 78.0], [1.0, 0.46, 0.22], 16.0, 5.0, 2), ([20.0, -48.0, 52.0], [1.0, 0.80, 0.52], 12.0, 4.5, 3),
        ];
        while self.lights.len() < AT.len() {
            let q = AT[self.lights.len()];
            let mut o = OmniLight3D::new_alloc();
            o.set_color(Color::from_rgb(q.1[0], q.1[1], q.1[2]));
            o.set_param(godot::classes::light_3d::Param::RANGE, q.2);
            o.set_param(godot::classes::light_3d::Param::ATTENUATION, 1.3);
            o.set_param(godot::classes::light_3d::Param::SPECULAR, 0.0);
            home.add_child(&o);
            self.lights.push(o);
        }
        let beat = places::beats(t, go);
        for (i, o) in self.lights.iter_mut().enumerate() {
            let q = AT[i];
            // (as many as one can see by, and no more)
            let on = sees.at(q.0[1]) && Vec3::from(q.0).distance(mine) < q.2 + 26.0;
            o.set_visible(on);
            if !on { continue }
            o.set_position(conv::v3(look.room.transform_point3(Vec3::from(q.0))));
            let k = match q.4 { 0 => 0.75 + 0.25 * (t * 0.7).sin() + 0.4 * self.wakes, 1 => 0.35 + 1.1 * beat, 2 => 0.45 + 0.7 * look.nest.stock.heat, _ => 0.35 + 0.75 * look.nest.stock.light };
            o.set_param(godot::classes::light_3d::Param::ENERGY, q.3 * k * look.nest.desk.glow);
        }
    }
    fn clears(&mut self) {
        self.floor.keep(|_| false);
        self.floor.lets_go();
        for j in self.jars.drain(..) { let mut j = j; j.queue_free(); }
        for o in self.lights.drain(..) { let mut o = o; o.queue_free(); }
        // (it hangs in there with everything else)
        self.effigy = None;
        if let Some(mut h) = self.home.take() { h.queue_free(); }
    }
}
/// Where a rack is that nobody hangs in.
fn empty_rack(n: &bloom_core::life::nest::Nest, i: u16, ahead: f32, t: f32) -> Affine3A {
    let (p, way) = plan().along(n.rack_at(i, ahead));
    let r = way.cross(Vec3::Y).normalize_or(Vec3::X);
    let sway = 0.06 * (t * 2.4 + i as f32 * 1.3).sin();
    Affine3A::from_translation(p) * Affine3A::from_quat(Quat::from_rotation_y((-r.x).atan2(-r.z)) * Quat::from_rotation_z(sway)) * Affine3A::from_translation(Vec3::Y * -HANGS)
}
