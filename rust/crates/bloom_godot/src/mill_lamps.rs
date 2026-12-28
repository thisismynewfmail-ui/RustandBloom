//! The lamps that a scrap works has hung up for itself: few of them, and each for a reason. What they look like and what they give is written in `bloom_mill/src/lights.rs`; here is where they hang, how each
//! of them burns just now, and what it throws upon things.
//!
//! * Where the house says (`civ/own/mill/lamps.rs`): one over every machine, turned to whoever is being worked on there, cold where somebody is taken apart; one behind bars over every door of a stair; bells on
//!   chains and baskets full of embers in the foundry.
//! * How it burns ([`Lamps::show`]): low, as long as nobody is under it; up it goes when they bring somebody; out with the current. It trembles when a press comes down, and a bell on two metres of chain
//!   goes on swinging for a while.
//! * What it throws: the nearest are lamps of the engine's own, that light walls, machines and people alike, and the very nearest have a shadow: the ribs of a machine on the floor, whoever hangs in it on the
//!   wall. What one sees of each in the smoke is drawn with everything else that is in the air (`mill_air.rs`, `Air::cones`).

use crate::conv;
use crate::mill::{Cooked, Kind};
use crate::works::{Here, Moment};
use bloom_core::civ::own::mill::{course, lamps, numbers};
use bloom_core::rng::hash01;
use bloom_mill::dice::stir;
use bloom_mill::hall::Cone;
use bloom_mill::lights::{self, Fixture, HEAD};
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};
use godot::classes::light_3d::Param;
use godot::classes::SpotLight3D;
use godot::prelude::*;
use std::sync::OnceLock;

/// What the millwright calls them: all lamps of a floor are one model, and which floor that is says the variant.
pub const MAKE: &str = "house lamps";
/// Numbers on the sheet (`works.rs`).
pub const LAMP: u64 = 1 << 43;
/// The floors that have any, one after the other: those that go all round the shaft, without the street; and the foundry, with whatever hangs in it.
const STOREYS: u8 = 5;
/// How many of them are lamps of the engine's, and how many of those have a shadow, by what the picture is allowed to cost.
const LIT: [usize; 4] = [6, 10, 16, 22];
const DARK: [usize; 4] = [0, 0, 3, 5];
/// So far off one sees what a lamp does.
const FAR: f32 = 44.0;

/// One that hangs there.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub is: Fixture,
    /// where it is screwed on, in the house's own room: that is over it, and what it is there for is behind it, down there
    pub hook: Affine3A,
    /// which machine it is for, if for any
    pub of: Option<u8>,
    pub storey: u8,
    pub seed: u32,
    /// how its head hangs from that when nothing has moved it
    pub rest: Affine3A,
}

static ALL: [OnceLock<Vec<Lamp>>; 2] = [const { OnceLock::new() }; 2];
/// Everything that hangs in one of the houses; worked out the first time somebody asks (that takes a moment: not on the thread that draws).
pub fn laid(house: u8) -> &'static [Lamp] {
    ALL[house.min(1) as usize].get_or_init(|| hung(house.min(1)))
}
/// The same, if somebody has asked already.
fn known(house: u8) -> Option<&'static [Lamp]> {
    ALL[house.min(1) as usize].get().map(|v| v.as_slice())
}

/// What of the house's table is a thing by itself.
fn hung(house: u8) -> Vec<Lamp> {
    let (h, l) = (numbers::house(house), course::layout(house));
    let rests = Fixture::ALL.map(|f| { let r = f.rig(house); r.solve(&r.still(), &[]).bones[HEAD] });
    lamps::lamps(house).iter().filter_map(|q| {
        let (is, hook) = q.fixture?;
        let of = l.machines.iter().position(|m| !q.of.is_empty() && m.id == q.of).map(|i| i as u8);
        let storey = h.decks.iter().position(|d| *d == q.floor).map_or(STOREYS, |i| i as u8);
        let seed = (hash01(house as u64, &[hook.translation.x as i64 * 97, hook.translation.y as i64 * 13, hook.translation.z as i64 * 31]) * 9e4) as u32;
        Some(Lamp { is, hook, of, storey, seed, rest: rests[number(is)] })
    }).collect()
}
/// All lamps of one floor as one model, in the house's own room: for the millwright.
pub fn model(k: &Kind) -> Option<Cooked> {
    let all: Vec<&Lamp> = laid(k.house).iter().filter(|l| l.storey == k.variant).collect();
    let mut rig: Option<bloom_mill::rig::Rig> = None;
    for f in Fixture::ALL {
        let n = all.iter().filter(|l| l.is == f).count();
        if n == 0 { continue; }
        let r = f.rig(k.house).many(n);
        rig = Some(match rig { Some(q) => q.beside(&r), None => r });
    }
    let (lo, hi) = all.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), l| { let p = Vec3::from(l.hook.translation); (a.min(p), b.max(p)) });
    Some(Cooked::of(rig?, lo - Vec3::new(1.5, 3.2, 1.5), hi + 1.0))
}
/// Which part of that model the head of each of them is, in the order of [`laid`]: 0 for those of other floors.
fn heads(all: &[Lamp], storey: u8) -> Vec<usize> {
    let mut v = vec![0; all.len()];
    let mut n = 0;
    for f in Fixture::ALL { for (i, _) in all.iter().enumerate().filter(|(_, l)| l.storey == storey && l.is == f) { v[i] = n + HEAD; n += HEAD + 1; } }
    v
}

/// One of them, as it is just now.
struct Own {
    lamp: Lamp,
    /// from where it is screwed on into the world
    at: Affine3A,
    part: usize,
    /// how brightly it burns, before it flickers
    k: f32,
    /// how far it has swung, radians, and how fast; and how far it has come down
    off: Vec2,
    speed: Vec2,
    down: f32,
    /// as it was said last to the sheet
    told: f32,
}
/// One of the engine's, and whose light it is just now: how much of it has come in, how much of its shadow.
struct Node { light: Gd<SpotLight3D>, of: Option<usize>, much: f32, dark: f32, shadow: bool }

#[derive(Default)]
pub struct Lamps {
    all: Vec<Own>,
    nodes: Vec<Node>,
    clock: f32,
}
impl Drop for Lamps {
    fn drop(&mut self) {
        for n in &mut self.nodes { if n.light.is_instance_valid() { n.light.queue_free(); } }
    }
}
fn number(f: Fixture) -> usize {
    Fixture::ALL.iter().position(|q| *q == f).unwrap_or(0)
}

impl Lamps {
    /// Once in every picture, after everything else in the house. `burn` says of a machine how much its lamp is to give, 0 .. 1; `still`: is that floor standing?
    pub fn show(&mut self, h: &Here, burn: &dyn Fn(u8) -> f32, m: &mut Moment) {
        // ---- hang them up, as soon as somebody has made them. (Only their own light falls on them, and the fire's)
        for s in 1..=STOREYS {
            let key = LAMP | h.no << 32 | s as u64;
            if m.floor.at(key).is_none() && m.floor.put(key, Kind { make: MAKE, variant: s, house: h.house, long: 0 }, h.room, m.on, false) { self.all.iter_mut().filter(|o| o.lamp.storey == s).for_each(|o| o.told = -1.0); }
        }
        let Some(laid) = known(h.house) else { return };
        if self.all.is_empty() {
            let parts: Vec<Vec<usize>> = (1..=STOREYS).map(|s| heads(laid, s)).collect();
            self.all = laid.iter().enumerate().map(|(i, l)| Own { lamp: *l, at: h.room * l.hook, part: parts[l.storey as usize - 1][i], k: 0.0, off: Vec2::ZERO, speed: Vec2::ZERO, down: 0.0, told: -1.0 }).collect();
        }
        let (dt, calm, fine) = (m.dt, m.air.calm(), m.air.fine());
        self.clock += dt;
        let clock = self.clock;
        let give = m.air.dusk.lamp;
        // ---- each of them: how it burns, how it hangs, where its light comes from and which way it goes
        let mut lights: Vec<(usize, Vec3, Vec3, f32, f32)> = vec![];
        for (i, o) in self.all.iter_mut().enumerate() {
            let want = o.lamp.of.map_or(1.0, burn);
            // (a filament takes its time, down more than up)
            o.k += (want - o.k) * (1.0 - (-dt * if want > o.k { 2.6 } else { 1.1 }).exp());
            let g = o.lamp.is.gives(h.house);
            let far = m.eye.distance(o.at.translation.into());
            // ---- it hangs; and what shakes the floor shakes it
            let (own, dies) = match o.lamp.is { Fixture::Hood => (2.0f32, 0.16f32), Fixture::Cage | Fixture::Basket => (0.0, 1.0), _ => (11.0, 2.2) };
            if own > 0.0 && dt > 0.0 && far < FAR {
                for (p, v) in m.jolts.iter() { let d = p.distance(o.at.translation.into()); if d < 16.0 { let a = hash01(i as u64, &[(clock * 7.0) as i64]) * std::f32::consts::TAU; o.speed += Vec2::new(a.cos(), a.sin()) * v * if own < 5.0 { 0.10 } else { 0.35 } / (1.0 + d * 0.25); } }
                let draught = Vec2::new(stir(clock * 0.35, o.lamp.seed as u64), stir(clock * 0.29, o.lamp.seed as u64 ^ 5)) * if own < 5.0 { 0.020 } else { 0.004 };
                let step = dt.min(0.05);
                o.speed += ((draught - o.off) * own * own - o.speed * dies) * step;
                o.speed = o.speed.clamp_length_max(1.5);
                o.off += o.speed * step;
            }
            // (six eyes that come down to have a better look)
            let low = if o.lamp.is == Fixture::Eyes && want > 0.9 { 1.0 } else { 0.0 };
            o.down += (low - o.down) * (1.0 - (-dt * 0.9).exp());
            let looks = if o.lamp.is == Fixture::Eyes { Vec2::new(stir(clock * 0.21, o.lamp.seed as u64 ^ 9), stir(clock * 0.17, o.lamp.seed as u64 ^ 3)) * 0.10 * o.down } else { Vec2::ZERO };
            let swing = Quat::from_rotation_x(o.off.x + looks.x) * Quat::from_rotation_z(o.off.y + looks.y);
            let head = Affine3A::from_translation(Vec3::NEG_Y * 0.28 * o.down) * o.lamp.rest * Affine3A::from_quat(swing);
            let w = o.at * head;
            let now = o.k * lights::burns(o.lamp.is, o.lamp.seed, clock, calm);
            if o.told < 0.0 || far < 30.0 || far < FAR + 6.0 && (now - o.told).abs() > 0.02 {
                let key = LAMP | h.no << 32 | o.lamp.storey as u64;
                m.floor.part(key, o.part, &(o.lamp.hook * head), 0.0, now);
                if o.told < 0.0 { m.floor.part(key, o.part - HEAD, &o.lamp.hook, 0.0, 0.0); }
                o.told = if m.floor.at(key).is_some() { now } else { -1.0 };
            }
            if now < 0.01 || far > FAR { continue; }
            let (at, way) = (Vec3::from(w.transform_point3(o.lamp.is.bulb())), w.transform_vector3(Vec3::NEG_Y).normalize_or(Vec3::NEG_Y).into());
            if o.lamp.is.stands() {
                // (a fire: it shines all round, as the lamps on machines do, and is one of those)
                m.air.lamp(LAMP | (i as u64) << 8, at, g.hue.map(|c| c * g.power * now * 1.5), g.reach);
                continue;
            }
            m.air.cones.push(Cone { at, way, hue: g.hue, power: 0.85 * g.power.sqrt() * now, reach: g.reach * 0.62, wide: (g.wide + 2.0).to_radians().cos() });
            // ---- how much it counts from here: a floor up or down one sees little of it
            let q = at - m.eye;
            let off = Vec3::new(q.x, q.y * 1.5, q.z).length();
            let behind = q.normalize_or_zero().dot(m.facing) < -0.35 && off > g.reach;
            lights.push((i, at, way, now, g.power.sqrt() / (1.0 + (off / 8.0).powi(2)) * if behind { 0.25 } else { 1.0 }));
        }
        // ---- the nearest of them are lamps of the engine's; whoever has been one keeps it a little longer
        let kept = |i: usize, nodes: &[Node]| nodes.iter().any(|n| n.of == Some(i));
        lights.sort_by(|a, b| { let k = |q: &(usize, Vec3, Vec3, f32, f32)| q.4 * if kept(q.0, &self.nodes) { 1.3 } else { 1.0 }; k(b).total_cmp(&k(a)) });
        let (many, dark) = (LIT[fine], DARK[fine]);
        while self.nodes.len() < many {
            let mut l = SpotLight3D::new_alloc();
            l.set_visible(false);
            l.set_as_top_level(true);
            l.set_param(Param::SPECULAR, 0.1);
            // (hot in the middle, and a hard edge where the shade ends)
            l.set_param(Param::SPOT_ATTENUATION, 3.2);
            l.set_param(Param::ATTENUATION, 0.85);
            l.set_param(Param::SHADOW_BIAS, 0.05);
            l.set_param(Param::SHADOW_NORMAL_BIAS, 1.2);
            m.on.add_child(&l);
            self.nodes.push(Node { light: l, of: None, much: 0.0, dark: 0.0, shadow: false });
        }
        let chosen: Vec<usize> = lights.iter().take(many).map(|l| l.0).collect();
        let shaded: Vec<usize> = lights.iter().filter(|l| l.1.distance(m.eye) < 17.0).take(dark).map(|l| l.0).collect();
        for n in &mut self.nodes { if n.of.is_some_and(|i| !chosen.contains(&i)) { n.much -= dt.max(1e-3) * 4.0; if n.much <= 0.0 || dt == 0.0 { (n.of, n.much) = (None, 0.0); } } }
        for i in &chosen { if !kept(*i, &self.nodes) { if let Some(n) = self.nodes.iter_mut().find(|n| n.of.is_none()) { (n.of, n.much, n.dark) = (Some(*i), if dt == 0.0 { 1.0 } else { 0.0 }, 0.0); } } }
        for n in &mut self.nodes {
            let l = n.of.and_then(|i| lights.iter().find(|l| l.0 == i));
            let Some((i, at, way, now, _)) = l else { if n.light.is_visible() { n.light.set_visible(false); } continue };
            if chosen.contains(i) { n.much = (n.much + dt * 3.0).min(1.0); }
            let o = &self.all[*i];
            let g = o.lamp.is.gives(h.house);
            if !n.light.is_visible() { n.light.set_visible(true); }
            // (its own -z is the way it shines)
            let z = -*way;
            let x = if z.y.abs() > 0.95 { Vec3::X } else { Vec3::Y }.cross(z).normalize();
            n.light.set_transform(conv::xf(&Affine3A::from_mat3_translation(Mat3::from_cols(x, z.cross(x), z), *at), 1.0));
            let c = |v: f32| v.max(0.0).powf(1.0 / 2.2);
            n.light.set_color(Color::from_rgb(c(g.hue[0]), c(g.hue[1]), c(g.hue[2])));
            n.light.set_param(Param::ENERGY, give * g.power * now * n.much);
            n.light.set_param(Param::RANGE, g.reach);
            n.light.set_param(Param::SPOT_ANGLE, g.wide);
            let want = shaded.contains(i);
            n.dark = if dt == 0.0 { want as u8 as f32 } else { (n.dark + dt * if want { 3.0 } else { -3.0 }).clamp(0.0, 1.0) };
            let on = n.dark > 0.02;
            if on != n.shadow { n.shadow = on; n.light.set_shadow(on); }
            if on { n.light.set_param(Param::SHADOW_OPACITY, n.dark); }
        }
    }
    /// Does it stand in the light of one that has a shadow? (Then it is to throw one.)
    pub fn shadowed(&self, at: Vec3) -> bool {
        self.nodes.iter().any(|n| n.shadow && conv::g3(n.light.get_position()).distance(at + Vec3::Y * 2.5) < 7.5)
    }
}
