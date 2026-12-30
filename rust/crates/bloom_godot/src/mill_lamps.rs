//! The lamps that a scrap works has hung up for itself: few of them, and each for a reason. What they look like and what they give is written in `bloom_mill/src/lights.rs`; here is where they hang, how each
//! of them burns just now, and what it throws upon things.
//!
//! * Where the house says (`civ/own/mill/lamps.rs`): one over every machine, turned to whoever is being worked on there, cold where somebody is taken apart; one behind bars over every door of a stair; bells on
//!   chains and baskets full of embers in the foundry.
//! * How it burns ([`Lamps::show`]): low, as long as nobody is under it; up it goes when they bring somebody; out with the current. It trembles when a press comes down, and a bell on two metres of chain
//!   goes on swinging for a while.
//! * Pots of slag on a chain ([`Slag`]): up the shaft alight, past every gallery, and down again black. Each carries its own light, its own fire and its own smoke.
//! * What it throws: the nearest are lamps of the engine's own, that light walls, machines and people alike, and the very nearest have a shadow: the ribs of a machine on the floor, whoever hangs in it on the
//!   wall. What one sees of each in the smoke is drawn with everything else that is in the air (`mill_air.rs`, `Air::cones`).

use crate::conv;
use crate::great;
use crate::mill::{Cooked, Kind};
use crate::mill_air::{Blocks, Step};
use crate::works::{Here, Moment};
use bloom_core::civ::own::mill::{course, lamps, numbers};
use bloom_core::rng::hash01;
use bloom_core::world::chunk::Reader;
use bloom_mill::dice::stir;
use bloom_mill::hall::Cone;
use bloom_mill::lights::{self, Fixture, BEFORE, HEAD, LINKS, RUNS};
use bloom_mill::rig::{Frame, Pose, Rig};
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};
use godot::classes::light_3d::Param;
use godot::classes::SpotLight3D;
use godot::prelude::*;
use std::sync::OnceLock;

/// What the millwright calls them: all lamps of a floor are one model, and which floor that is says the variant.
pub const MAKE: &str = "house lamps";
/// And the chain with the pots, and one of those.
const CHAIN: &str = "slag chain";
const POT: &str = "slag pot";
/// Is it something of ours?
pub fn ours(make: &str) -> bool {
    matches!(make, MAKE | CHAIN | POT)
}
/// Numbers on the sheet (`works.rs`).
pub const LAMP: u64 = 1 << 43;
/// The floors that have any, one after the other: the street and whatever is over it, those that go all round the shaft; and the foundry, with whatever hangs in it, is the last.
const STOREYS: u8 = 6;
/// The same of any house: of a great one that is a matter of whoever has hung them up there.
fn storeys(house: u8) -> u8 {
    if great::is(house) { known(house).map_or(0, |v| v.iter().map(|l| l.storey + 1).max().unwrap_or(0)) } else { STOREYS }
}
/// How many of them are lamps of the engine's, and how many of those have a shadow, by what the picture is allowed to cost.
const LIT: [usize; 4] = [6, 10, 16, 22];
const DARK: [usize; 4] = [0, 0, 3, 5];
/// In a great house two rows of bells hang over the whole length of the hall, and as long as there is current they burn, wherever one stands: so many of them, and so many others, the nearest first. (None of the bells
/// has a shadow: there is one great lamp for that, `great_shade.rs`; and of the others only two, near by.)
const HOODS: [usize; 4] = [6, 12, 16, 16];
const LIT_GREAT: [usize; 4] = [4, 8, 14, 20];
const DARK_GREAT: [usize; 4] = [0, 0, 2, 4];
/// What one of them gives there: a bell hangs twice as high in a great hall.
fn gives(is: Fixture, house: u8) -> lights::Gives {
    let g = is.gives(great::black(house));
    if great::is(house) && is == Fixture::Hood { lights::Gives { reach: 26.0, power: g.power * 1.7, wide: 34.0, ..g } } else { g }
}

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
    if great::is(house) { return known(house).unwrap_or(&[]); }
    // (and where the pots go, while one is at it)
    ALL[house.min(1) as usize].get_or_init(|| { lamps::slag(house.min(1)); hung(house.min(1)) })
}
/// The same, if somebody has asked already.
fn known(house: u8) -> Option<&'static [Lamp]> {
    if great::is(house) { return great::known(house).map(|g| g.lamps.as_slice()); }
    ALL[house.min(1) as usize].get().map(|v| v.as_slice())
}

/// What of the house's table is a thing by itself.
pub fn hung(house: u8) -> Vec<Lamp> {
    let (h, l) = (numbers::house(house), course::layout(house));
    let rests = Fixture::ALL.map(|f| { let r = f.rig(house); r.solve(&r.still(), &[]).bones[HEAD] });
    lamps::lamps(house).iter().filter_map(|q| {
        let (is, hook) = q.fixture?;
        let of = l.machines.iter().position(|m| !q.of.is_empty() && m.id == q.of).map(|i| i as u8);
        let storey = if q.floor >= 0 { 0 } else { h.decks.iter().position(|d| *d == q.floor).map_or(STOREYS - 1, |i| i as u8) };
        let seed = (hash01(house as u64, &[hook.translation.x as i64 * 97, hook.translation.y as i64 * 13, hook.translation.z as i64 * 31]) * 9e4) as u32;
        Some(Lamp { is, hook, of, storey, seed, rest: rests[number(is)] })
    }).collect()
}
/// All lamps of one floor as one model, in the house's own room: for the millwright.
pub fn model(k: &Kind) -> Option<Cooked> {
    let alone = |r: Rig| { let (lo, hi) = r.bounds(); Cooked::of(r, lo - 0.6, hi + 0.6) };
    if k.make == CHAIN { return Some(alone(lights::chain(k.house, k.long as f32 / 100.0))); }
    if k.make == POT { return Some(alone(lights::pot(k.house))); }
    let all: Vec<&Lamp> = laid(k.house).iter().filter(|l| l.storey == k.variant).collect();
    let mut rig: Option<bloom_mill::rig::Rig> = None;
    for f in Fixture::ALL {
        let n = all.iter().filter(|l| l.is == f).count();
        if n == 0 { continue; }
        let r = f.rig(great::black(k.house)).many(n);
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
    slag: Option<Slag>,
}
/// Pots on a chain, in the middle of the shaft.
struct Slag {
    /// the upper wheel, in the house's room, and how far under it the other is
    top: Vec3,
    long: f32,
    /// how far the chain has run, and how fast it goes
    run: f64,
    speed: f32,
    /// what a pot is made of, and how it stands (they all stand alike)
    rig: Option<(std::sync::Arc<Rig>, Pose, Frame)>,
    parts: [usize; 4],
}
/// So fast, metres a second; and so far apart as near as it comes out even.
const HASTE: f32 = 0.42;
const APART: f32 = 13.0;
impl Slag {
    fn round(&self) -> f32 {
        2.0 * self.long + std::f32::consts::PI * RUNS
    }
    /// Where one of them hangs on the chain, `s` metres along it from the lowest place of the run that goes up, measured from the upper wheel; and how full it is, 0 .. 1.
    fn along(&self, s: f32) -> (Vec3, f32) {
        let (r, half) = (RUNS * 0.5, std::f32::consts::PI * RUNS * 0.5);
        let s = s.rem_euclid(self.round());
        if s < self.long { return (Vec3::new(-r, s - self.long, 0.0), 1.0); }
        if s < self.long + half { let a = (s - self.long) / r; return (Vec3::new(-a.cos() * r, a.sin() * r, 0.0), (1.0 - (s - self.long) / half * 1.4).max(0.0)); }
        if s < 2.0 * self.long + half { return (Vec3::new(r, -(s - self.long - half), 0.0), 0.0); }
        let a = (s - 2.0 * self.long - half) / r;
        (Vec3::new(a.cos() * r, -self.long - a.sin() * r, 0.0), ((s - 2.0 * self.long - half) / half * 1.6 - 0.6).clamp(0.0, 1.0))
    }
    /// `goes`: how much of the house runs, 0 .. 1.
    fn show(&mut self, h: &Here, goes: f32, clock: f32, m: &mut Moment) {
        self.speed += (HASTE * goes - self.speed) * (1.0 - (-m.dt * 0.9).exp());
        self.run += (self.speed * m.dt) as f64;
        let key = LAMP | h.no << 32 | 0x100;
        let kind = Kind { make: CHAIN, variant: 0, house: h.house, long: (self.long * 100.0).round() as u32 };
        let own = Affine3A::from_translation(self.top);
        if !m.floor.put(key, kind, h.room * own, m.on, false) { return; }
        if self.parts[0] == 0 { let Some(r) = m.floor.rig(key) else { return }; self.parts = ["up", "down", "over", "under"].map(|n| r.bone(n) as usize); }
        // ---- the chain goes on by a pair of links and is where it was; the wheels go round
        let off = (self.run % LINKS as f64) as f32;
        let r = RUNS * 0.5;
        let turn = -((self.run / r as f64) % std::f64::consts::TAU) as f32;
        for (i, x) in [Affine3A::from_translation(Vec3::new(-r, off, 0.0)), Affine3A::from_translation(Vec3::new(r, -off, 0.0)), Affine3A::from_rotation_z(turn), Affine3A::from_rotation_translation(Quat::from_rotation_z(turn), Vec3::NEG_Y * self.long)].into_iter().enumerate() {
            m.floor.part(key, self.parts[i], &x, 0.0, 0.0);
        }
        let near = { let p = h.room.inverse().transform_point3(m.eye); h.room.transform_point3(self.top.with_y(p.y.clamp(self.top.y - self.long, self.top.y))) };
        if near.distance(m.eye) < 26.0 && self.speed > 0.03 { m.hums.push((key, "arm.on.mill.chainrun", near, 0.30 * self.speed / HASTE, 0.8)); }
        // ---- and the pots
        let n = (self.round() / APART).round().max(2.0) as usize;
        for i in 0..n {
            let (p, full) = self.along(self.run as f32 + self.round() * i as f32 / n as f32);
            let key = key + 1 + i as u64;
            // (each swings a little, as it has been set down on)
            let sway = [stir(clock * 0.9, i as u64 + 3), stir(clock * 0.8, i as u64 + 31)].map(|v| v * 0.022 * (self.speed / HASTE).min(1.0));
            let at = h.room * own * Affine3A::from_rotation_translation(Quat::from_rotation_x(sway[0]) * Quat::from_rotation_z(sway[1]), p + Vec3::Z * BEFORE);
            if !m.floor.put(key, Kind { make: POT, variant: 0, house: h.house, long: 0 }, at, m.on, false) { continue; }
            if self.rig.is_none() { if let Some(r) = m.floor.rig(key) { let pose = r.still(); let f = r.solve(&pose, &[]); self.rig = Some((r, pose, f)); } }
            let Some((rig, pose, frame)) = &mut self.rig else { continue };
            let glow = full * (0.92 + if m.air.calm() { 0.0 } else { 0.12 * stir(clock * 3.1, i as u64 * 7 + 1) });
            m.floor.part(key, 0, &Affine3A::IDENTITY, 0.0, glow);
            if full < 0.05 { continue; }
            pose.lamp.iter_mut().for_each(|l| *l = glow * 1.7);
            m.air.machine(&Step { key, rig, pose, frame, who: &[], score: None, from: 0.0, to: 0.0, run: clock + i as f32 * 17.0 + 1.0, at }, &mut Blocks(Reader::new(m.store)));
        }
    }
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
    /// `goes`: how much of the house runs.
    /// `dark`: how much of it there is left at some place just now, 0 .. 1, whatever anybody wants of it (the floor has shaken).
    pub fn show(&mut self, h: &Here, burn: &dyn Fn(u8) -> f32, dark: &dyn Fn(Vec3) -> f32, goes: f32, m: &mut Moment) {
        // ---- hang them up, as soon as somebody has made them. (Only their own light falls on them, and the fire's)
        let far_ = m.sight.lamps;
        for s in 0..storeys(h.house) {
            let key = LAMP | h.no << 32 | s as u64;
            if m.floor.at(key).is_none() && m.floor.put(key, Kind { make: MAKE, variant: s, house: h.house, long: 0 }, h.room, m.on, false) { self.all.iter_mut().filter(|o| o.lamp.storey == s).for_each(|o| o.told = -1.0); }
        }
        let Some(laid) = known(h.house) else { return };
        if self.slag.is_none() && !great::is(h.house) { self.slag = lamps::slag(h.house).map(|(top, long)| Slag { top, long, run: h.now, speed: HASTE, rig: None, parts: [0; 4] }); }
        if let Some(s) = &mut self.slag { s.show(h, goes, self.clock, m); }
        if self.all.is_empty() {
            let parts: Vec<Vec<usize>> = (0..storeys(h.house)).map(|s| heads(laid, s)).collect();
            self.all = laid.iter().enumerate().map(|(i, l)| Own { lamp: *l, at: h.room * l.hook, part: parts[l.storey as usize][i], k: 0.0, off: Vec2::ZERO, speed: Vec2::ZERO, down: 0.0, told: -1.0 }).collect();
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
            let g = gives(o.lamp.is, h.house);
            let far = m.eye.distance(o.at.translation.into());
            // ---- it hangs; and what shakes the floor shakes it
            let (own, dies) = match o.lamp.is { Fixture::Hood => (2.0f32, 0.16f32), Fixture::Cage | Fixture::Basket => (0.0, 1.0), _ => (11.0, 2.2) };
            if own > 0.0 && dt > 0.0 && far < far_ {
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
            let now = o.k * lights::burns(o.lamp.is, o.lamp.seed, clock, calm) * dark(o.at.translation.into());
            if o.told < 0.0 || far < 30.0 || far < far_ + 6.0 && (now - o.told).abs() > 0.02 {
                let key = LAMP | h.no << 32 | o.lamp.storey as u64;
                m.floor.part(key, o.part, &(o.lamp.hook * head), 0.0, now);
                if o.told < 0.0 { m.floor.part(key, o.part - HEAD, &o.lamp.hook, 0.0, 0.0); }
                o.told = if m.floor.at(key).is_some() { now } else { -1.0 };
            }
            if now < 0.01 || far > far_ { continue; }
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
            // (and in a great hall the bells come before everything else, for their light is the hall's)
            let bell = great::is(h.house) && o.lamp.is == Fixture::Hood;
            if great::is(h.house) && !bell && off > 60.0 { continue; }
            lights.push((i, at, way, now, g.power.sqrt() / (1.0 + (off / 8.0).powi(2)) * if behind { 0.25 } else { 1.0 } + if bell { 100.0 } else { 0.0 }));
        }
        // ---- the nearest of them are lamps of the engine's; whoever has been one keeps it a little longer
        let kept = |i: usize, nodes: &[Node]| nodes.iter().any(|n| n.of == Some(i));
        lights.sort_by(|a, b| { let k = |q: &(usize, Vec3, Vec3, f32, f32)| q.4 * if kept(q.0, &self.nodes) { 1.3 } else { 1.0 }; k(b).total_cmp(&k(a)) });
        if great::is(h.house) { let n = lights.iter().filter(|l| l.4 > 50.0).count(); if n > HOODS[fine] { lights.drain(HOODS[fine]..n); } }
        let (many, dark) = if great::is(h.house) { (HOODS[fine] + (LIT_GREAT[fine] as f32 * m.sight.lit) as usize, DARK_GREAT[fine]) } else { (LIT[fine], DARK[fine]) };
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
        let shaded: Vec<usize> = lights.iter().filter(|l| l.4 < 50.0 && l.1.distance(m.eye) < 17.0).take(dark).map(|l| l.0).collect();
        for n in &mut self.nodes { if n.of.is_some_and(|i| !chosen.contains(&i)) { n.much -= dt.max(1e-3) * 4.0; if n.much <= 0.0 || dt == 0.0 { (n.of, n.much) = (None, 0.0); } } }
        for i in &chosen { if !kept(*i, &self.nodes) { if let Some(n) = self.nodes.iter_mut().find(|n| n.of.is_none()) { (n.of, n.much, n.dark) = (Some(*i), if dt == 0.0 { 1.0 } else { 0.0 }, 0.0); } } }
        for n in &mut self.nodes {
            let l = n.of.and_then(|i| lights.iter().find(|l| l.0 == i));
            let Some((i, at, way, now, _)) = l else { if n.light.is_visible() { n.light.set_visible(false); } continue };
            if chosen.contains(i) { n.much = (n.much + dt * 3.0).min(1.0); }
            let o = &self.all[*i];
            let g = gives(o.lamp.is, h.house);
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
