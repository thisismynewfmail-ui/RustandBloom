//! Furniture, goods, machines and litter: the one table of all of it.
//!
//! Each archetype is a small parametric model plus what it is *for*, who has it, and what a
//! room may ask for it as. The same chair is a milking stool's cousin in Hearthvale and a
//! lacquered seat in Yukimori: the culture and the owner's wealth choose timber, cloth, metal,
//! leg and trim. The shapes of what only one people or one sort of purse has are in
//! `world/goods/`; what hands can do with it all is in `life/handle.rs`.

use super::block::*;
use super::goods;
use super::tex;
use crate::color::Rgb;
use crate::life::item::Skill;
use crate::rng::{hash01, Rng};
use glam::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// Cultures, in palette order. `HUSK` is the Husbandry.
pub const CULTURES: [&str; 10] = ["hearth", "crown", "metro", "kuro", "grau", "yuki", "deep", "salt", "ossu", "husk"];

/// What a prop lets you do with it. Values feed the needs they satisfy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Use {
    Sit(f32),
    Sleep(f32),
    /// nourishment
    Eat(f32),
    /// thirst quenched, alertness, alcohol
    Drink(f32, f32, f32),
    Read(f32),
    /// fun
    Play(f32),
    Music(f32),
    /// pleasure of looking
    Admire(f32),
    Wash(f32),
    Relieve,
    Cook(f32),
    Store(u8),
    /// switchable light
    Light,
    Warm(f32),
    /// taken in hand and worked with
    Tool,
    Phone,
    Vend,
    Groom(f32),
    Write,
    Hide,
    Dread(f32),
    /// a top to put things on, and to sit down to
    Table,
    /// an empty plate, waiting for something
    Dish,
    /// something hangs on it that can be tried on
    Dress,
    /// rubbish goes in; now and then something comes out
    Bin,
    /// letters go in
    Post,
    /// rocked
    Rock,
    /// goes over with a clatter, and down the street
    Kick,
    /// a rope, a catch, a lid: open or shut
    Latch,
    /// water under pressure
    Spout,
    /// carries water
    Pail,
    /// makes something hot to drink
    Brew,
    /// a workstation's recipes, on a small scale
    Bench(Id),
    /// work that wants doing
    Chore(Skill),
    /// practice, for its own sake
    Train(Skill),
    /// looked through or worked with, it teaches
    Study(f32),
    /// read off
    Tell(Fact),
    Weigh,
    Paint,
    /// strung out to dry
    Launder,
    /// for plants
    Sprinkle,
    /// somebody to believe in
    Pray(f32),
    Smoke(f32),
    Scent(f32),
    /// moves the air
    Cool(f32),
    /// clean air to breathe
    Breathe,
    /// something alive in it
    Company(f32),
    /// rung, to be heard
    Ring,
    /// a cure, or meant to be
    Tend,
}

/// What an instrument knows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fact { Hour, Weather, Way, Air, Depth }

/// How a loose part of a piece moves. Here it only stands in its place; whoever draws it near the
/// viewer (`quick.rs` in the bridge) moves it. Lengths are texels, times seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// to and fro about an axis: degrees either way, there and back
    Swing { axis: Vec3, by: f32, every: f32 },
    /// round and round: turns a second
    Spin { axis: Vec3, rate: f32 },
    /// the hands of a clock tell the time
    Hour,
    Minute,
    /// swells and sinks
    Breathe { by: f32, every: f32 },
    /// two beats and a rest
    Beat { by: f32 },
    /// along a line and back
    Bob { to: Vec3, every: f32 },
    /// along it, and again from the beginning: a belt
    Run { by: Vec3, every: f32 },
    /// now there, now not: the part of the time it is
    Flicker { on: f32 },
    /// goes up, shrinks and is gone: steam, bubbles. `at` is where in its round it begins
    Rise { by: f32, every: f32, at: f32 },
    /// runs down: sand, drops
    Fall { by: f32, every: f32, at: f32 },
    /// from perch to perch
    Hop { by: f32 },
    /// about the floor and home again
    Roam { by: f32, every: f32 },
    /// round a point, facing the way it goes: fish
    Swim { by: f32, every: f32, at: f32 },
    /// follows the wind
    Wind,
    /// turns to whoever is looking at it: at most so many degrees, and only so fast
    Watch { by: f32, slow: f32 },
    /// it goes as whoever runs the machine has it go: the joint of that number (`world::rig`). By itself it stands still
    Joint(u8),
}

/// What a loose part has to know of the world: seconds, the hour, and which way the wind blows as
/// the piece itself stands.
#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    pub t: f32,
    pub hour: f32,
    pub wind: f32,
}

impl Motion {
    /// Where the part is this instant: moved so many texels, turned, and so big. Nothing at all
    /// when there is nothing to be seen of it. (`Watch` is up to whoever knows who is looking.)
    pub fn pose(self, n: &Now) -> Option<(Vec3, Quat, f32)> {
        use std::f32::consts::TAU;
        let round = |every: f32, at: f32| (n.t / every.max(0.05) + at).rem_euclid(1.0);
        let still = (Vec3::ZERO, Quat::IDENTITY, 1.0);
        Some(match self {
            Motion::Swing { axis, by, every } => (Vec3::ZERO, Quat::from_axis_angle(axis.normalize_or(Vec3::Z), by.to_radians() * (round(every, 0.0) * TAU).sin()), 1.0),
            Motion::Spin { axis, rate } => (Vec3::ZERO, Quat::from_axis_angle(axis.normalize_or(Vec3::Y), (n.t * rate).rem_euclid(1.0) * TAU), 1.0),
            // (seen from the front, that is from -z, the hands go the right way round)
            Motion::Hour => (Vec3::ZERO, Quat::from_rotation_z(n.hour / 12.0 * TAU), 1.0),
            Motion::Minute => (Vec3::ZERO, Quat::from_rotation_z(n.hour.fract() * TAU), 1.0),
            Motion::Breathe { by, every } => (Vec3::ZERO, Quat::IDENTITY, 1.0 + by * (0.5 - 0.5 * (round(every, 0.0) * TAU).cos())),
            Motion::Beat { by } => {
                let x = round(1.1, 0.0);
                let bump = |at: f32| (1.0 - ((x - at) / 0.09).abs()).max(0.0);
                (Vec3::ZERO, Quat::IDENTITY, 1.0 + by * (bump(0.12) + 0.7 * bump(0.36)))
            }
            Motion::Bob { to, every } => (to * (0.5 - 0.5 * (round(every, 0.0) * TAU).cos()), Quat::IDENTITY, 1.0),
            Motion::Run { by, every } => (by * round(every, 0.0), Quat::IDENTITY, 1.0),
            Motion::Flicker { on } => return (hash01((n.t * 11.0) as u64, &[7]) < on).then_some(still),
            Motion::Rise { by, every, at } => {
                let x = round(every, at);
                (Vec3::new((x * 5.0 + at * 9.0).sin() * 0.05 * by, by * x, 0.0), Quat::IDENTITY, (1.0 - x) * (x * 8.0).min(1.0))
            }
            Motion::Fall { by, every, at } => (Vec3::Y * -by * round(every, at).powi(2), Quat::IDENTITY, 1.0),
            Motion::Hop { by } => {
                // it sits a while, and then it is somewhere else
                let (k, x) = ((n.t / 2.3).floor(), (n.t / 2.3).fract());
                let perch = |k: f32| (hash01(k as i64 as u64, &[31]) * 3.0).floor() - 1.0;
                let g = (x / 0.14).min(1.0);
                (Vec3::new(by * (perch(k - 1.0) + (perch(k) - perch(k - 1.0)) * g), (g * std::f32::consts::PI).sin() * by * 0.6, 0.0), Quat::from_rotation_y((hash01(k as i64 as u64, &[32]) - 0.5) * 1.6), 1.0)
            }
            Motion::Roam { by, every } => {
                let a = round(every, 0.0) * TAU;
                let at = |a: f32| Vec3::new(a.sin(), 0.0, (a * 2.0).sin() * 0.6) * by;
                let d = at(a + 0.02) - at(a);
                (at(a), Quat::from_rotation_y((-d.x).atan2(-d.z)), 1.0)
            }
            Motion::Swim { by, every, at } => {
                let a = round(every, at) * TAU;
                (Vec3::new(a.cos() * by, (a * 3.0).sin() * by * 0.12, a.sin() * by), Quat::from_rotation_y(-a), 1.0)
            }
            Motion::Wind => (Vec3::ZERO, Quat::from_rotation_y(n.wind + (n.t * 0.7).sin() * 0.12 + (n.t * 1.9).sin() * 0.05), 1.0),
            Motion::Watch { .. } | Motion::Joint(_) => still,
        })
    }
}

/// One loose part: how it goes, about which point, and which of the quads it is.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub how: Motion,
    pub at: Vec3,
    /// the part it is fixed to and goes along with: a rotor on a drone
    pub on: Option<u16>,
    lo: u32,
    hi: u32,
}

/// An object standing in the world.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Prop {
    pub id: u32,
    pub kind: u16,
    /// world position of the bottom centre
    pub pos: [f32; 3],
    pub yaw: f32,
    pub culture: u8,
    /// 0 destitute .. 4 opulent
    pub tier: u8,
    pub seed: u32,
    /// how full a vessel is, or whether a lamp is lit
    pub fill: f32,
    /// person who owns it; 0 is nobody
    pub owner: u32,
}

/// What `fill` says when it does not say how much is left. A tap that runs, a drawer that is out,
/// a wheel that goes round (under a half is always "in use"; this much, that it stops by itself):
pub const GOING: f32 = 0.3125;
/// a cup that is empty and has been washed (0 is empty, with the dregs in it),
pub const CLEAN: f32 = -1.0;
/// and whatever somebody has picked up and will put back.
pub const AWAY: f32 = -2.0;

impl Prop {
    /// As it will be found again: taps shut, drawers in, cups back on the table.
    pub fn at_rest(&self) -> Prop {
        Prop { fill: if self.fill == GOING || self.fill == AWAY { 1.0 } else { self.fill }, ..self.clone() }
    }
    pub fn def(&self) -> &'static Def {
        &DEFS[self.kind as usize]
    }
    /// What it is called now that there is nothing in it.
    pub fn called(&self) -> String {
        match self.def().what {
            Use::Drink(..) | Use::Eat(_) if self.fill <= 0.0 => empty(self.def().name),
            _ => self.def().name.to_string(),
        }
    }
}
/// "mug of coffee", drunk up.
pub fn empty(name: &str) -> String {
    format!("empty {}", name.split(" of ").next().unwrap_or(name))
}

#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub p: [Vec3; 4],
    pub n: Vec3,
    pub uv: [Vec2; 4],
    pub layer: u16,
    pub tint: [u8; 3],
    pub flags: u8,
}
pub const Q_GLOW: u8 = 1;
pub const Q_CUT: u8 = 2;
pub const Q_BLEND: u8 = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Leg { Square, Turned, Metal, Sled, Low, Bone }

/// Materials resolved for one culture and wealth.
#[derive(Clone)]
pub struct Look {
    pub(crate) wood: &'static str,
    pub(crate) wood2: &'static str,
    pub(crate) panel: &'static str,
    pub(crate) metal: &'static str,
    pub(crate) trim: Option<&'static str>,
    pub(crate) cloth: Rgb,
    pub(crate) cloth2: Rgb,
    pub(crate) leg: Leg,
    pub(crate) tier: u8,
    wear: f32,
    pub(crate) seed: u32,
    pub(crate) culture: u8,
}

impl Look {
    pub fn new(culture: u8, tier: u8, seed: u32) -> Look {
        let t = tier.min(4) as usize;
        let h = |k: i64| hash01(seed as u64, &[k]);
        let pick = |v: &[u32], k: i64| Rgb::hex(v[(h(k) * v.len() as f32) as usize % v.len()]);
        type Row = ([&'static str; 5], [&'static str; 5], &'static [u32], &'static [u32], Leg);
        let (woods, metals, cl, cl2, leg): Row = match culture {
            0 => (["grey_planks", "spruce_planks", "oak_planks", "birch_planks", "cherry_planks"], ["rust_plate", "steel_dark", "steel_dark", "copper", "brass"], &[0x9C4A32, 0x4D6240, 0xB98A3E, 0x4A5F78], &[0xE8DCC0, 0xD8C8A0], Leg::Square),
            1 => (["grey_planks", "oak_planks", "teak_planks", "dark_planks", "dark_planks"], ["steel_dark", "steel", "brass", "brass", "gold"], &[0x7A1F33, 0x243C6E, 0x1F5A4A, 0xC79A3A], &[0xEDE4D0, 0xD8B863], Leg::Turned),
            2 => (["crate", "birch_planks", "birch_planks", "teak_planks", "dark_planks"], ["steel", "brushed", "brushed", "steel_dark", "brass"], &[0xE0B030, 0x4A6A92, 0x8C939C, 0xC8503C], &[0xF0EEE8, 0x30343C], Leg::Metal),
            3 => (["corrugated_rust", "steel_dark", "cladding_black", "cladding_black", "cladding_black"], ["rust_plate", "steel_dark", "steel", "brushed", "brushed"], &[0xFF3D81, 0x21C6D1, 0x8A4DFF, 0x24262C], &[0x2E3038, 0xB7F22A], Leg::Metal),
            4 => (["grey_planks", "spruce_planks", "dark_planks", "dark_planks", "dark_planks"], ["rust_plate", "steel_dark", "steel_dark", "steel", "gold"], &[0x5C1F2A, 0x2F3A52, 0x3E4A34, 0x4A3A5A], &[0xB8A888, 0xC8A04A], Leg::Square),
            5 => (["grey_planks", "spruce_planks", "red_lacquer", "dark_planks", "red_lacquer"], ["steel_dark", "steel_dark", "brass", "brass", "gold"], &[0xC23B3B, 0x2F4E77, 0x3D6A5E, 0x6B4E7E], &[0xEDE4D0, 0xE8C8D0], Leg::Low),
            6 => (["grey_planks", "crate", "spruce_planks", "oak_planks", "teak_planks"], ["rust_heavy", "rust_plate", "steel_dark", "copper", "brass"], &[0x6B5138, 0x8A5A2E, 0x4C4A38, 0xB07A2E], &[0xC8B48A, 0x9A8A70], Leg::Square),
            7 => (["grey_planks", "grey_planks", "crate", "oak_planks", "teak_planks"], ["rust_heavy", "rust_heavy", "rust_plate", "steel", "verdigris"], &[0x4E7A80, 0x9A6A4A, 0x5A6A5A, 0xB04A3A], &[0xD8CDB0, 0x8A98A0], Leg::Square),
            8 => (["palm_log", "sandstone", "sandstone_brick", "marble", "black_marble"], ["copper", "copper", "brass", "gold", "gold"], &[0x9C5B3C, 0x3F7C80, 0xD8A83A, 0x6E2A3A], &[0xE6DCC4, 0xC8A04A], Leg::Sled),
            _ => (["rust_heavy", "rust_plate", "bio_plate", "bio_rib", "bio_bone"], ["rust_heavy", "rust_plate", "bio_plate", "steel_dark", "bio_bone"], &[0x7A3438, 0x5A2A2E, 0x8A6A5A, 0x3A3438], &[0xB8A890, 0x6E2A30], Leg::Bone),
        };
        let wood = woods[t];
        Look {
            wood,
            wood2: woods[(t + 1).min(4)],
            panel: match (culture, t) {
                (3, _) => "steel_dark",
                (9, _) => "bio_plate",
                (8, _) => "sandstone_glyph",
                (2, 0..=2) => "panel_white",
                (_, 0..=1) => wood,
                (_, 2) => "panel_oak",
                _ => "panel_dark",
            },
            metal: metals[t],
            trim: (t >= 3).then_some(if t == 4 { metals[4] } else { metals[3] }),
            cloth: pick(cl, 1),
            cloth2: pick(cl2, 2),
            leg,
            tier: t as u8,
            wear: [0.72, 0.86, 0.96, 1.0, 1.0][t],
            seed,
            culture,
        }
    }
    pub(crate) fn h(&self, k: i64) -> f32 {
        hash01(self.seed as u64, &[k, 99])
    }
    /// One of several, always the same one for the same copy.
    pub(crate) fn one<T: Copy>(&self, k: i64, v: &[T]) -> T {
        v[(self.h(k) * v.len() as f32) as usize % v.len()]
    }
}

/// A box as it was laid, remembered until the piece is finished.
#[derive(Clone, Copy)]
pub(crate) struct Laid {
    pub c: Vec3,
    /// half its size
    pub h: Vec3,
    pub rot: Quat,
    /// nothing is seen through it
    dense: bool,
    /// a box, and no other sort of thing: it has six faces, and each of them may be hidden by itself
    square: bool,
    /// its first quad
    at: u32,
}

/// Model under construction. Units are texels; origin bottom centre, front is -z.
pub struct M {
    pub q: Vec<Quad>,
    pub(crate) s: Look,
    pub(crate) glow: bool,
    pub(crate) laid: Vec<Laid>,
    pub(crate) parts: Vec<Part>,
    /// the loose part being built
    within: Option<u16>,
}

pub(crate) const W: Rgb = Rgb(255, 255, 255);

/// Textures one sees through, and those with holes in them.
pub(crate) fn sheer(n: &str) -> u8 {
    if n.starts_with("glass") || matches!(n, "bio_membrane" | "ice" | "water" | "holo" | "steam") {
        Q_BLEND
    } else if matches!(n, "bars" | "grate" | "chain" | "fire" | "leaves_oak" | "leaves_palm" | "fern" | "bio_grate" | "vine" | "reel" | "scrawl_chalk" | "scrawl_soot") {
        Q_CUT
    } else {
        0
    }
}

/// Where two faces lie in one plane the later is brought forward by a hair, or they would flicker.
fn settle(q: &mut [Quad], gone: &[bool]) {
    const NEAR: f32 = 0.016;
    let mut planes: rustc_hash::FxHashMap<[i32; 4], Vec<(u32, f32)>> = Default::default();
    let over = |a: &Quad, b: &Quad| {
        [a.p[3] - a.p[0], a.p[1] - a.p[0]].iter().all(|e| {
            let span = |q: &Quad| q.p.iter().map(|p| p.dot(*e)).fold((f32::MAX, f32::MIN), |s, x| (s.0.min(x), s.1.max(x)));
            let (x, y) = (span(a), span(b));
            x.1.min(y.1) - x.0.max(y.0) > 0.1 * e.length()
        })
    };
    for j in (0..q.len()).filter(|j| !gone[*j]) {
        let n = q[j].n;
        let way = (n * 60.0).round().as_ivec3();
        let (mut d, was) = (n.dot(q[j].p[0]), n.dot(q[j].p[0]));
        let key = |d: f32, k: i32| [way.x, way.y, way.z, (d * 40.0).floor() as i32 + k];
        // (in front of one it may come upon another)
        for _ in 0..12 {
            let hit = (-1..=1).flat_map(|k| planes.get(&key(d, k)).into_iter().flatten()).filter(|(i, at)| (at - d).abs() < NEAR && over(&q[*i as usize], &q[j])).map(|h| h.1).fold(f32::MIN, f32::max);
            if hit == f32::MIN {
                break;
            }
            d = hit + 0.03;
        }
        for p in &mut q[j].p {
            *p += n * (d - was);
        }
        planes.entry(key(d, 0)).or_default().push((j as u32, d));
    }
}

impl M {
    pub(crate) fn fresh(culture: u8, tier: u8, seed: u32) -> M {
        M { q: Vec::with_capacity(96), s: Look::new(culture, tier, seed), glow: false, laid: Vec::with_capacity(24), parts: vec![], within: None }
    }
    /// What `f` builds is loose, and moves about a point. Inside another it goes along with that.
    pub(crate) fn quick(&mut self, how: Motion, at: [f32; 3], f: impl FnOnce(&mut M)) {
        let (i, lo) = (self.parts.len(), self.q.len() as u32);
        self.parts.push(Part { how, at: at.into(), on: self.within, lo, hi: lo });
        let was = self.within.replace(i as u16);
        f(self);
        self.within = was;
        self.parts[i].hi = self.q.len() as u32;
    }
    /// The same, but only while it is running.
    pub(crate) fn moves(&mut self, running: bool, how: Motion, at: [f32; 3], f: impl FnOnce(&mut M)) {
        if running { self.quick(how, at, f) } else { f(self) }
    }
    /// What `f` builds hangs on a joint: where that goes is up to whoever runs the machine (`world::rig`).
    pub(crate) fn joint(&mut self, id: u8, at: [f32; 3], f: impl FnOnce(&mut M)) {
        self.quick(Motion::Joint(id), at, f);
    }
    /// Turn all there is so far to face the other way.
    pub(crate) fn about_face(&mut self) {
        let t = |v: Vec3| Vec3::new(-v.x, v.y, -v.z);
        let half = Quat::from_rotation_y(std::f32::consts::PI);
        for q in &mut self.q {
            (q.p, q.n) = (q.p.map(t), t(q.n));
        }
        for b in &mut self.laid {
            (b.c, b.rot) = (t(b.c), half * b.rot);
        }
        for p in &mut self.parts {
            p.at = t(p.at);
            match &mut p.how {
                Motion::Bob { to: v, .. } | Motion::Run { by: v, .. } | Motion::Swing { axis: v, .. } | Motion::Spin { axis: v, .. } => *v = t(*v),
                _ => {}
            }
        }
    }
    /// Leave out faces nobody can see: buried in something else, or flat on the floor.
    fn finish(mut self, floor: bool) -> (Vec<Quad>, Vec<Part>) {
        const AXES: [Vec3; 6] = [Vec3::NEG_Z, Vec3::Z, Vec3::NEG_X, Vec3::X, Vec3::Y, Vec3::NEG_Y];
        let loose = |i: u32| self.parts.iter().any(|p| (p.lo..p.hi).contains(&i));
        let mut gone = vec![false; self.q.len()];
        let still: Vec<&Laid> = self.laid.iter().filter(|b| b.square && b.rot == Quat::IDENTITY && !loose(b.at)).collect();
        for b in &still {
            for (k, n) in AXES.iter().enumerate() {
                let face = b.c + *n * b.h;
                let flat = b.h * (Vec3::ONE - n.abs());
                gone[b.at as usize + k] = floor && k == 5 && face.y < 0.02
                    || still.iter().any(|o| {
                        // it goes on beyond this face, on every side of it
                        let d = (face - o.c).abs();
                        o.at != b.at && o.dense && (d + flat).cmple(o.h + 0.004).all() && (o.c - face).dot(*n) + o.h.dot(n.abs()) > 0.03
                    });
            }
        }
        settle(&mut self.q, &gone);
        let before: Vec<u32> = std::iter::once(0).chain(gone.iter().scan(0, |a, g| { *a += !*g as u32; Some(*a) })).collect();
        for p in &mut self.parts {
            (p.lo, p.hi) = (before[p.lo as usize], before[p.hi as usize]);
        }
        let mut i = 0;
        self.q.retain(|_| { i += 1; !gone[i - 1] });
        (self.q, self.parts)
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn raw(&mut self, c: Vec3, s: Vec3, rot: Quat, tx: [&str; 3], tint: Rgb) {
        let h = s * 0.5;
        self.laid.push(Laid { c, h, rot, dense: tx.iter().all(|t| sheer(t) == 0), square: true, at: self.q.len() as u32 });
        let ids = [tex::id(tx[0]), tex::id(tx[1]), tex::id(tx[2])];
        let g = if self.glow { Q_GLOW } else { 0 };
        let tint = if self.s.wear < 1.0 && !self.glow { tint.scale(self.s.wear) } else { tint };
        let off = Vec2::new((self.q.len() as f32 * 5.0) % 11.0, (self.q.len() as f32 * 3.0) % 7.0);
        let mut face = |n: Vec3, r: Vec3, u: Vec3, layer: u16, fl: u8| {
            let (hw, hh) = ((r * h).length(), (u * h).length());
            let o = c + rot * (n * h);
            let (rr, uu) = (rot * (r * h), rot * (u * h));
            // small parts sample from inside the texture, whole faces from its corner
            let base = if hw * 2.0 > 26.0 || hh * 2.0 > 26.0 { Vec2::ZERO } else { off };
            let e = |a: f32, b: f32| base + Vec2::new(a, b);
            self.q.push(Quad {
                p: [o - rr + uu, o - rr - uu, o + rr - uu, o + rr + uu],
                n: rot * n,
                uv: [e(0.0, 0.0), e(0.0, hh * 2.0), e(hw * 2.0, hh * 2.0), e(hw * 2.0, 0.0)].map(|v| v / 32.0),
                layer,
                tint: [tint.0, tint.1, tint.2],
                flags: fl | g,
            });
        };
        let (ft, fs, fb) = (sheer(tx[0]), sheer(tx[1]), sheer(tx[2]));
        face(Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y, ids[1], fs);
        face(Vec3::Z, Vec3::X, Vec3::Y, ids[1], fs);
        face(Vec3::NEG_X, Vec3::Z, Vec3::Y, ids[1], fs);
        face(Vec3::X, Vec3::NEG_Z, Vec3::Y, ids[1], fs);
        face(Vec3::Y, Vec3::NEG_X, Vec3::Z, ids[0], ft);
        face(Vec3::NEG_Y, Vec3::NEG_X, Vec3::NEG_Z, ids[2], fb);
    }
    /// Faces of any shape, and the box they roughly fill, for whoever asks what holds on to what. Each has its corners as `Quad` has them,
    /// top left, bottom left, bottom right, top right, seen from outside; its picture runs along it, so many texels from its beginning.
    pub(crate) fn faces(&mut self, c: Vec3, h: Vec3, rot: Quat, t: &str, tint: Rgb, v: impl IntoIterator<Item = ([Vec3; 4], f32)>) {
        self.laid.push(Laid { c, h, rot, dense: false, square: false, at: self.q.len() as u32 });
        let (layer, fl) = (tex::id(t), sheer(t) | if self.glow { Q_GLOW } else { 0 });
        let tint = if self.s.wear < 1.0 && !self.glow { tint.scale(self.s.wear) } else { tint };
        for (p, from) in v {
            // (by the diagonals: a face with only three corners is one as well)
            let n = (p[2] - p[0]).cross(p[3] - p[1]);
            if n.length_squared() < 1e-9 {
                continue;
            }
            let (w, l) = (((p[3] - p[0]).length() + (p[2] - p[1]).length()) * 0.5, ((p[1] - p[0]).length() + (p[2] - p[3]).length()) * 0.5);
            self.q.push(Quad { p, n: n.normalize(), uv: [[0.0, from], [0.0, from + l], [w, from + l], [w, from]].map(|v| Vec2::from(v) / 32.0), layer, tint: [tint.0, tint.1, tint.2], flags: fl });
        }
    }
    /// A whole cart, bicycle or boat, standing still: they are built elsewhere (`world/carts.rs`).
    fn wheels(&mut self, q: Vec<Quad>) {
        self.q.extend(q);
    }
    /// What a wheelwright of this people and purse works in: frame, boards, iron and cloth.
    pub(crate) fn stock(&self) -> (&'static str, &'static str, &'static str, Rgb) {
        (self.s.wood, self.s.wood2, self.s.metal, self.s.cloth)
    }
    /// Box by bottom centre.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn b(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, t: &str) {
        self.raw(Vec3::new(x, y + h * 0.5, z), Vec3::new(w, h, d), Quat::IDENTITY, [t; 3], W);
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn t(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, t: &str, c: Rgb) {
        self.raw(Vec3::new(x, y + h * 0.5, z), Vec3::new(w, h, d), Quat::IDENTITY, [t; 3], c);
    }
    /// Different top.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn k(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, top: &str, side: &str) {
        self.raw(Vec3::new(x, y + h * 0.5, z), Vec3::new(w, h, d), Quat::IDENTITY, [top, side, side], W);
    }
    /// Rotated about its centre, degrees x y z.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn r(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, e: [f32; 3], t: &str, c: Rgb) {
        let q = Quat::from_euler(glam::EulerRot::YXZ, e[1].to_radians(), e[0].to_radians(), e[2].to_radians());
        self.raw(Vec3::new(x, y, z), Vec3::new(w, h, d), q, [t; 3], c);
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn glow(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, t: &str, c: Rgb) {
        self.glow = true;
        self.t(x, y, z, w, h, d, t, c);
        self.glow = false;
    }
    /// Eight-sided drum built from two crossed boxes.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn drum(&mut self, x: f32, y: f32, z: f32, r: f32, h: f32, top: &str, side: &str, c: Rgb) {
        let a = r * 2.0;
        let b = r * 1.42;
        self.raw(Vec3::new(x, y + h * 0.5, z), Vec3::new(a, h, a * 0.62), Quat::IDENTITY, [top, side, side], c);
        self.raw(Vec3::new(x, y + h * 0.5, z), Vec3::new(a * 0.62, h * 0.996, a), Quat::IDENTITY, [top, side, side], c);
        self.raw(Vec3::new(x, y + h * 0.5, z), Vec3::new(b, h * 0.992, b), Quat::IDENTITY, [top, side, side], c);
    }
    pub(crate) fn screen(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32) {
        self.glow(x, y, z, w, h, 0.4, "screen", W);
    }
}

/// Whoever lays the boxes of a piece: for one people and one purse, and by how full it is.
pub type Build = fn(&mut M, &Look, f32);

pub struct Def {
    pub name: &'static str,
    pub what: Use,
    /// Fits in a hand and goes in a bag.
    pub carry: bool,
    pub solid: bool,
    /// footprint and height, texels
    pub size: [f32; 3],
    pub value: f32,
    pub beauty: f32,
    /// What a room may ask for it as: `bed`, `seat`, `drink`... (`civ/rooms.rs`). `top` means that
    /// small things may stand on it, `odd` that nobody remembers buying it.
    pub tags: &'static [&'static str],
    /// which peoples have it, a bit for each
    pub who: u16,
    /// the poorest and the richest of them who do
    pub tier: (u8, u8),
    build: Build,
}

/// Peoples, a bit for each, and sets of them that keep turning up.
pub mod who {
    pub const HEARTH: u16 = 1;
    pub const CROWN: u16 = 1 << 1;
    pub const METRO: u16 = 1 << 2;
    pub const KURO: u16 = 1 << 3;
    pub const GRAU: u16 = 1 << 4;
    pub const YUKI: u16 = 1 << 5;
    pub const DEEP: u16 = 1 << 6;
    pub const SALT: u16 = 1 << 7;
    pub const OSSU: u16 = 1 << 8;
    pub const HUSK: u16 = 1 << 9;
    /// everybody, and the machine that keeps them
    pub const EVERY: u16 = ALL | HUSK;
    pub const ALL: u16 = (1 << 9) - 1;
    /// electricity
    pub const MODERN: u16 = METRO | KURO;
    pub const OLDEN: u16 = ALL & !MODERN;
    /// chairs, tables, a fire in the wall
    pub const WEST: u16 = HEARTH | CROWN | GRAU | DEEP | SALT;
    pub const EAST: u16 = YUKI | KURO;
    /// everybody who gets up off the floor to sit
    pub const CHAIRED: u16 = ALL & !YUKI;
    /// printing, clocks, brass and steam
    pub const TOWNS: u16 = CROWN | METRO | KURO | GRAU | DEEP;
    /// saints, beasts and ancestors on the wall
    pub const EARTHY: u16 = HEARTH | GRAU | DEEP | SALT | YUKI | OSSU;
    /// a bed is a frame with a mattress on it
    pub const FRAMED: u16 = ALL & !EAST;
    /// ice in summer
    pub const COOLED: u16 = MODERN | CROWN | YUKI;
    pub const FANNED: u16 = MODERN | CROWN | DEEP;
    pub const TANKED: u16 = MODERN | CROWN | SALT;
    pub const PARLOUR: u16 = CROWN | METRO | GRAU | DEEP;
    pub const NOODLED: u16 = EAST | METRO;
    pub const CLOCKED: u16 = WEST | METRO;
    pub const WIRED: u16 = MODERN | DEEP;
}
macro_rules! bits { () => { who::EVERY }; ($w:ident) => { who::$w }; }
macro_rules! span { () => { (0, 4) }; ($a:literal $b:literal) => { ($a, $b) }; }

/// `ID "name" Use, carried solid [wide high deep] value beauty [what a room asks for it as]`, then
/// `{WHO poorest richest}` where not everybody has it, and a closure that lays its boxes. After
/// the semicolon the same again, with a function in `world/goods/` for the closure.
macro_rules! props {
    ($($id:ident $n:literal $u:expr, $c:literal $so:literal [$w:literal $h:literal $d:literal] $v:literal $b:literal [$($t:literal)*] $({$wh:ident $lo:literal $hi:literal})? |$m:ident, $s:ident, $f:ident| $body:block)*
     ; $($id2:ident $n2:literal $u2:expr, $c2:literal $so2:literal [$w2:literal $h2:literal $d2:literal] $v2:literal $b2:literal [$($t2:literal)*] {$wh2:ident $lo2:literal $hi2:literal} $make:path;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(u16)]
        enum Px { $($id,)* $($id2,)* COUNT }
        pub mod p { $(pub const $id: u16 = super::Px::$id as u16;)* $(pub const $id2: u16 = super::Px::$id2 as u16;)* }
        pub const COUNT_P: usize = Px::COUNT as usize;
        pub static DEFS: [Def; COUNT_P] = [$(Def {
            name: $n, what: $u, carry: $c, solid: $so, size: [$w, $h, $d], value: $v, beauty: $b, tags: &[$($t),*], who: bits!($($wh)?), tier: span!($($lo $hi)?),
            build: |$m: &mut M, $s: &Look, $f: f32| { let _ = ($s, $f); $body },
        },)* $(Def {
            name: $n2, what: $u2, carry: $c2, solid: $so2, size: [$w2, $h2, $d2], value: $v2, beauty: $b2, tags: &[$($t2),*], who: who::$wh2, tier: ($lo2, $hi2), build: $make,
        },)*];
    };
}
use Use::*;

props! {
    // ---- seating -----------------------------------------------------------
    STOOL "stool" Sit(0.35), false true [11.0 15.0 11.0] 4.0 0.0 ["seat"] {ALL 0 4} |m, s, f| { m.legs(10.0, 10.0, 13.0, 2.0); m.slab(13.0, 11.0, 11.0, 2.0); }
    CHAIR "chair" Sit(0.55), false true [13.0 32.0 13.0] 9.0 0.1 ["seat"] {ALL 1 4} |m, s, f| {
        let l = s.leg == Leg::Low;
        let h = if l { 4.0 } else { 14.0 };
        m.legs(13.0, 13.0, h, 2.0); m.slab(h, 13.0, 13.0, 2.0);
        if s.tier >= 2 { m.t(0.0, h + 2.0, 0.0, 11.5, 1.4, 11.5, "cloth", s.cloth); }
        let top = 15.0 + s.tier as f32 * 1.2;
        for q in [-1.0, 1.0] { m.b(q * 5.4, h + 2.0, 5.6, 1.8, top, 1.8, s.wood); }
        match s.leg { Leg::Metal => m.t(0.0, h + 7.0, 5.6, 12.0, top - 6.0, 1.4, "plastic", s.cloth), Leg::Turned => { m.t(0.0, h + 5.0, 5.6, 9.0, top - 5.0, 1.2, "cloth", s.cloth); m.b(0.0, h + top + 0.5, 5.6, 13.0, 2.0, 2.2, s.trim.unwrap_or(s.wood)); } _ => for i in 0..3 { m.b(0.0, h + 5.0 + i as f32 * 4.6, 5.6, 10.0, 2.6, 1.0, s.wood2); } } }
    BAR_STOOL "bar stool" Sit(0.4), false true [11.0 26.0 11.0] 12.0 0.1 ["barseat"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 5.0, 1.2, s.metal, s.metal, W); m.b(0.0, 1.2, 0.0, 2.0, 21.0, 2.0, s.metal); m.b(0.0, 7.0, -3.0, 7.0, 1.0, 1.0, s.metal); m.drum(0.0, 22.0, 0.0, 5.4, 3.0, "leather", "leather", W); }
    ARMCHAIR "armchair" Sit(0.95), false true [24.0 35.0 23.0] 40.0 0.3 ["easy"] {CHAIRED 1 4} |m, s, f| { goods::works::armchair(m, s, f); }
    SOFA "sofa" Sit(1.0), false true [51.0 28.0 20.0] 80.0 0.35 ["easy" "couch"] {CHAIRED 1 4} |m, s, f| { goods::works::sofa(m, s, f); }
    BENCH "bench" Sit(0.5), false true [47.0 26.0 17.0] 16.0 0.1 ["bench"] |m, s, f| { goods::plain::bench(m, s, f); }
    PEW "pew" Sit(0.3), false true [62.0 30.0 17.0] 24.0 0.2 ["pew"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 30.0, 0.0, 1.0, 2.0, 27.0, 16.0, s.panel); } m.b(0.0, 12.0, -1.0, 60.0, 2.0, 12.0, s.wood); m.b(0.0, 8.0, 7.0, 60.0, 21.0, 1.6, s.panel); m.b(0.0, 29.0, 7.0, 60.0, 1.6, 3.6, s.wood2); }
    THRONE "throne" Sit(0.8), false true [26.0 58.0 24.0] 600.0 0.9 ["throne"] {EVERY 3 4} |m, s, f| { m.b(0.0, 0.0, 0.0, 28.0, 4.0, 26.0, "marble"); m.b(0.0, 4.0, 0.0, 22.0, 11.0, 19.0, s.panel); m.t(0.0, 15.0, -1.0, 17.0, 3.0, 15.0, "cloth", s.cloth); m.b(0.0, 15.0, 8.0, 22.0, 36.0, 3.0, s.panel); m.t(0.0, 19.0, 6.2, 15.0, 26.0, 1.2, "cloth", s.cloth); for q in [-1.0, 1.0] { m.b(q * 9.8, 15.0, 0.0, 3.4, 9.0, 16.0, "gold"); m.b(q * 9.8, 15.0, 8.0, 3.8, 41.0, 4.0, "gold"); m.r(q * 9.8, 58.0, 8.0, 3.0, 3.0, 3.0, [45.0, 45.0, 0.0], "gold", W); } m.r(0.0, 53.0, 8.0, 9.0, 9.0, 3.0, [0.0, 0.0, 45.0], "gold", W); }
    CUSHION "floor cushion" Sit(0.5), true false [21.0 5.0 21.0] 6.0 0.2 ["floorseat"] |m, s, f| { goods::plain::cushion(m, s, f); }
    ROCKER "rocking chair" Sit(0.8), false true [17.0 40.0 25.0] 26.0 0.3 ["easy"] {WEST 1 3} |m, s, f| { goods::works::rocker(m, s, f); }
    // ---- tables ------------------------------------------------------------
    TABLE "table" Table, false true [30.0 25.0 30.0] 16.0 0.1 ["table" "top"] {CHAIRED 0 4} |m, s, f| { let h = if s.leg == Leg::Low { 9.0 } else { 23.0 }; m.legs(28.0, 28.0, h, 3.0); m.slab(h, 30.0, 30.0, 2.4); if s.culture == 2 && s.tier == 2 { m.b(0.0, h + 2.4, 0.0, 31.0, 0.5, 31.0, "gingham"); for q in [-1.0, 1.0] { m.b(q * 15.4, h - 5.0, 0.0, 0.5, 7.6, 31.0, "gingham"); m.b(0.0, h - 5.0, q * 15.4, 31.0, 7.6, 0.5, "gingham"); } } }
    LONG_TABLE "long table" Table, false true [62.0 25.0 30.0] 30.0 0.15 ["long" "top"] |m, s, f| { let h = if s.leg == Leg::Low { 9.0 } else { 23.0 }; m.legs(58.0, 28.0, h, 3.4); m.slab(h, 62.0, 30.0, 2.6); if s.tier >= 3 { m.t(0.0, h + 2.6, 0.0, 62.4, 0.4, 11.0, "cloth", s.cloth); } }
    LOW_TABLE "low table" Table, false true [30.0 13.0 20.0] 14.0 0.2 ["low" "top"] {CHAIRED 0 4} |m, s, f| { m.legs(28.0, 18.0, 10.0, 2.6); m.slab(10.0, 30.0, 20.0, 2.2); }
    SIDE_TABLE "side table" Store(2), false true [14.0 22.0 14.0] 10.0 0.1 ["side" "top"] {ALL 1 3} |m, s, f| { m.legs(13.0, 13.0, 8.0, 1.8); m.b(0.0, 8.0, 0.0, 13.0, 10.0, 13.0, s.panel); m.slab(18.0, 14.0, 14.0, 1.8); m.b(0.0, 13.0, -6.9, 2.4, 1.0, 0.8, s.metal); }
    DESK "writing desk" Write, false true [44.0 26.0 22.0] 34.0 0.2 ["desk" "top"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 16.0, 0.0, 1.0, 11.0, 22.0, 18.0, s.panel); for i in 0..3 { m.b(q * 16.0, 4.0 + i as f32 * 6.4, -8.2, 3.0, 1.0, 0.8, s.metal); } } m.slab(22.0, 44.0, 22.0, 2.4); m.b(0.0, 14.0, 9.0, 22.0, 8.0, 1.4, s.wood); }
    // ---- storage -----------------------------------------------------------
    WARDROBE "wardrobe" Store(12), false true [35.0 65.0 20.0] 46.0 0.2 ["store"] {ALL 1 4} |m, s, f| { goods::plain::wardrobe(m, s, f); }
    DRESSER "chest of drawers" Store(8), false true [35.0 27.0 21.0] 28.0 0.15 ["store" "chest" "top"] {ALL 1 4} |m, s, f| { goods::plain::dresser(m, s, f); }
    BOOKCASE "bookcase" Read(0.7), false true [33.0 74.0 15.0] 60.0 0.5 ["books"] |m, s, f| { goods::plain::bookcase(m, s, f); }
    SHELF "wall shelf" Store(4), false false [30.0 21.0 9.0] 8.0 0.15 ["kitchenwall" "wallshelf"] |m, s, f| { goods::plain::shelf(m, s, f); }
    CABINET "cabinet" Store(8), false true [31.0 64.0 16.0] 40.0 0.25 ["cupboard"] |m, s, f| { goods::plain::cabinet(m, s, f); }
    BARREL "barrel" Store(6), false true [18.0 26.0 22.0] 9.0 0.0 ["supplies" "cask"] |m, s, f| { goods::works::barrel(m, s, f); }
    CRATE_S "crate" Store(6), false true [19.0 17.0 20.0] 5.0 -0.1 ["supplies"] |m, s, f| { goods::works::case(m, s, f); }
    SACK "sack of grain" Store(3), true true [20.0 18.0 14.0] 5.0 0.0 ["supplies"] |m, s, f| { goods::works::sack(m, s, f); }
    BASKET "basket" Store(3), true false [14.0 15.0 12.0] 4.0 0.1 ["supplies"] |m, s, f| { goods::plain::basket(m, s, f); }
    TRUNK "travelling trunk" Store(10), false true [32.0 20.0 18.0] 22.0 0.2 ["chest" "store"] |m, s, f| { goods::plain::trunk(m, s, f); }
    COAT_RACK "coat stand" Store(3), false true [16.0 59.0 17.0] 9.0 0.05 ["coats"] {ALL 1 3} |m, s, f| { goods::works::coat_stand(m, s, f); }
    WEAPON_RACK "weapon rack" Store(4), false true [36.0 44.0 9.0] 50.0 0.2 ["arms"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 16.0, 0.0, 1.0, 2.6, 42.0, 5.0, s.wood); } for y in [10.0, 32.0] { m.b(0.0, y, 1.0, 32.0, 2.4, 3.0, s.wood); } for x in [-7.0, 7.0] { m.b(x, 2.6, -1.1, 2.4, 38.6, 1.2, s.wood2); for i in 0..5 { m.b(x, 7.6 + i as f32 * 7.5, -2.6, 0.9, 1.0, 1.9, s.metal); } } }
    LOCKER "locker" Store(6), false true [15.0 58.0 17.0] 18.0 -0.1 ["lockers"] |m, s, f| { goods::works::locker(m, s, f); }
    FILES "filing cabinet" Store(6), false true [17.0 42.0 26.0] 20.0 -0.05 ["files"] {TOWNS 0 4} |m, s, f| { goods::works::files(m, s, f); }
    SAFE "safe" Store(4), false true [20.0 24.0 24.0] 160.0 0.1 ["safe"] |m, s, f| { goods::works::safe(m, s, f); }
    WINE_RACK "wine rack" Store(8), false true [32.0 60.0 15.0] 44.0 0.4 ["wine"] |m, s, f| { goods::plain::wine_rack(m, s, f); }
    // ---- beds --------------------------------------------------------------
    BED "bed" Sleep(0.8), false true [31.0 36.0 62.0] 40.0 0.3 ["bed"] {ALL 1 4} |m, s, f| { goods::works::bed(m, s, f); }
    DOUBLE_BED "double bed" Sleep(1.0), false true [54.0 41.0 63.0] 90.0 0.45 ["double"] {CHAIRED 2 4} |m, s, f| { goods::works::double_bed(m, s, f); }
    BUNK "bunk bed" Sleep(0.55), false true [32.0 65.0 62.0] 36.0 0.0 ["bunk"] |m, s, f| { goods::works::bunk(m, s, f); }
    COT "straw pallet" Sleep(0.35), false false [26.0 5.0 58.0] 3.0 -0.2 ["bed"] {EVERY 0 1} |m, s, f| { m.b(0.0, 0.0, 0.0, 26.0, 4.0, 56.0, "hay"); m.t(0.0, 4.0, -6.0, 24.0, 0.8, 40.0, "cloth_twill", s.cloth.scale(0.8)); }
    CRADLE "cradle" Rock, false true [18.0 46.0 27.0] 20.0 0.3 ["cradle"] |m, s, f| { goods::plain::cradle(m, s, f); }
    // ---- kitchen -----------------------------------------------------------
    FRIDGE "refrigerator" Store(10), false true [22.0 58.0 31.0] 70.0 0.1 ["cold"] {MODERN 0 4} |m, s, f| { goods::works::fridge(m, s, f); }
    SINK "sink" Wash(0.5), false true [32.0 40.0 21.0] 30.0 0.1 ["sink"] |m, s, f| { goods::plain::sink(m, s, f); }
    KITCHEN "kitchen counter" Cook(0.4), false true [34.0 27.0 22.0] 26.0 0.1 ["worktop" "top"] |m, s, f| { goods::plain::worktop(m, s, f); }
    COOKER "range" Cook(0.8), false true [29.0 60.0 25.0] 55.0 0.1 ["stove"] {ALL 2 4} |m, s, f| { goods::works::range(m, s, f); }
    KETTLE "kettle" Brew, true false [16.0 15.0 8.0] 8.0 0.1 ["kitchentop"] |m, s, f| { goods::plain::kettle(m, s, f); }
    POT "cooking pot" Cook(0.3), true false [17.0 13.0 14.0] 9.0 0.05 ["kitchentop"] |m, s, f| { goods::plain::pot(m, s, f); }
    PAN "frying pan" Cook(0.2), true false [20.0 3.0 11.0] 7.0 0.0 ["kitchentop"] |m, s, f| { goods::gear::frying_pan(m, s, f); }
    BOARD "chopping board" Cook(0.2), true false [16.0 3.0 9.0] 3.0 0.0 ["kitchentop"] |m, s, f| { goods::gear::chopping_board(m, s, f); }
    TOASTER "toaster" Cook(0.2), false false [12.0 9.0 6.0] 16.0 0.05 ["kitchentop"] {MODERN 0 4} |m, s, f| { goods::works::toaster(m, s, f); }
    COFFEE_MACHINE "coffee machine" Drink(0.5, 0.6, 0.0), false false [13.0 16.0 12.0] 60.0 0.3 ["brewer" "kitchentop"] {MODERN 1 4} |m, s, f| { goods::works::coffee_machine(m, s, f); }
    // ---- tableware and food ------------------------------------------------
    MUG "mug of coffee" Drink(0.35, 0.5, 0.0), true false [7.0 4.0 4.0] 2.0 0.15 ["drink"] {ALL 0 2} |m, s, f| { goods::plain::mug(m, s, f); }
    TEACUP "cup of tea" Drink(0.35, 0.25, 0.0), true false [7.0 4.0 8.0] 3.0 0.2 ["drink"] {ALL 1 4} |m, s, f| { goods::works::teacup(m, s, f); }
    GLASS_CUP "glass of water" Drink(0.45, 0.0, 0.0), true false [4.0 8.0 4.0] 2.0 0.1 ["drink"] |m, s, f| { goods::plain::water_glass(m, s, f); }
    TANKARD "tankard of beer" Drink(0.4, -0.1, 0.35), true false [8.0 10.0 6.0] 3.0 0.15 ["strong"] {ALL 0 3} |m, s, f| { goods::works::tankard(m, s, f); }
    GOBLET "goblet of wine" Drink(0.3, -0.1, 0.45), true false [5.0 7.0 5.0] 9.0 0.35 ["strong"] {ALL 2 4} |m, s, f| { goods::works::goblet(m, s, f); }
    BOTTLE "bottle" Drink(0.3, -0.2, 0.7), true false [10.0 13.0 8.0] 7.0 0.15 ["strong"] |m, s, f| { goods::plain::bottle(m, s, f); }
    TEAPOT "teapot" Drink(0.5, 0.2, 0.0), true false [13.0 9.0 7.0] 12.0 0.3 ["drink"] {ALL 1 4} |m, s, f| { goods::works::teapot(m, s, f); }
    PLATE "plate" Dish, true false [12.0 4.0 9.0] 1.5 0.05 ["plate"] |m, s, f| { goods::plain::plate(m, s, f); }
    BREAD "loaf of bread" Eat(0.35), true false [13.0 7.0 13.0] 2.0 0.15 ["bread"] {ALL 1 4} |m, s, f| { goods::plain::bread(m, s, f); }
    CAKE "cake" Eat(0.5), true false [12.0 10.0 12.0] 9.0 0.5 ["party"] {ALL 1 4} |m, s, f| { goods::works::cake(m, s, f); }
    PIE "pie" Eat(0.55), true false [11.0 3.0 11.0] 6.0 0.25 ["sweet"] {ALL 1 3} |m, s, f| { goods::works::pie(m, s, f); }
    PASTRY "pastry" Eat(0.25), true false [8.0 4.0 8.0] 2.0 0.2 ["sweet"] {ALL 1 4} |m, s, f| { goods::works::pastry(m, s, f); }
    CHEESE "wheel of cheese" Eat(0.5), true false [11.0 5.0 12.0] 8.0 0.2 ["larder"] |m, s, f| { goods::works::cheese(m, s, f); }
    APPLE "apple" Eat(0.12), true false [3.0 4.0 3.0] 0.6 0.1 ["fruit"] |m, s, f| { goods::works::apple(m, s, f); }
    FRUIT_BOWL "bowl of fruit" Eat(0.3), false false [13.0 11.0 13.0] 7.0 0.45 ["fruit"] {ALL 2 4} |m, s, f| { goods::works::fruit_bowl(m, s, f); }
    MEAL "hot meal" Eat(0.7), true false [13.0 6.0 10.0] 6.0 0.3 ["dish"] {ALL 1 4} |m, s, f| { goods::works::meal(m, s, f); }
    NOODLES "bowl of noodles" Eat(0.65), true false [10.0 5.0 9.0] 5.0 0.3 ["dish"] {NOODLED 0 4} |m, s, f| { goods::gear::noodles(m, s, f); }
    SUSHI "sushi board" Eat(0.5), true false [14.0 4.0 7.0] 11.0 0.5 ["dish"] {NOODLED 2 4} |m, s, f| { goods::gear::sushi(m, s, f); }
    MEAT "cut of meat" Eat(0.25), true false [13.0 4.0 8.0] 5.0 0.0 ["meat"] |m, s, f| { goods::gear::meat(m, s, f); }
    HAM "hanging ham" Eat(0.6), true false [7.0 18.0 6.0] 9.0 0.1 ["hangfood"] {ALL 1 4} |m, s, f| { goods::works::ham(m, s, f); }
    FISH "fish" Eat(0.3), true false [14.0 5.0 6.0] 4.0 0.0 ["fish"] {ALL 0 4} |m, s, f| { goods::gear::fish(m, s, f); }
    JAR "preserve jar" Eat(0.2), true false [6.0 8.0 6.0] 3.0 0.15 ["kitchentop" "larder"] |m, s, f| { goods::plain::jar(m, s, f); }
    // ---- washing -----------------------------------------------------------
    TOILET "toilet" Relieve, false true [21.0 27.0 22.0] 30.0 -0.1 ["privy"] {MODERN 0 4} |m, s, f| { goods::works::toilet(m, s, f); }
    PRIVY "privy bench" Relieve, false true [27.0 21.0 18.0] 6.0 -0.3 ["privy"] {OLDEN 0 2} |m, s, f| { goods::works::privy_bench(m, s, f); }
    BATH "bathtub" Wash(1.0), false true [30.0 26.0 54.0] 60.0 0.35 ["bath"] {ALL 1 4} |m, s, f| { goods::works::bathtub(m, s, f); }
    SHOWER "shower" Wash(0.8), false false [29.0 60.0 28.0] 50.0 0.1 ["shower"] {MODERN 0 4} |m, s, f| { goods::works::shower(m, s, f); }
    BASIN "washbasin" Wash(0.4), false true [20.0 30.0 16.0] 14.0 0.1 ["wash"] |m, s, f| { goods::works::basin(m, s, f); }
    MIRROR "mirror" Groom(0.4), false false [20.0 31.0 8.0] 18.0 0.3 ["mirror"] |m, s, f| { goods::plain::mirror(m, s, f); }
    BUCKET "bucket" Pail, true false [9.0 12.0 13.0] 3.0 0.0 ["pail"] |m, s, f| { goods::plain::bucket(m, s, f); }
    // ---- light and heat ----------------------------------------------------
    LAMP_TABLE "table lamp" Light, false false [13.0 24.0 12.0] 14.0 0.3 ["lamp"] {ALL 1 4} |m, s, f| { goods::plain::table_lamp(m, s, f); }
    LAMP_FLOOR "floor lamp" Light, false false [20.0 56.0 17.0] 22.0 0.3 ["stand"] {ALL 1 4} |m, s, f| { goods::plain::floor_lamp(m, s, f); }
    CHANDELIER "chandelier" Light, false false [32.0 24.0 32.0] 120.0 0.7 ["hang" "grand"] {ALL 2 4} |m, s, f| { goods::works::chandelier(m, s, f); }
    PENDANT "pendant light" Light, false false [18.0 18.0 18.0] 16.0 0.3 ["hang"] {ALL 1 4} |m, s, f| { goods::works::pendant(m, s, f); }
    CANDLES "candelabra" Light, true false [20.0 18.0 6.0] 16.0 0.45 ["lamp" "votive"] |m, s, f| { goods::plain::candelabra(m, s, f); }
    BRAZIER "brazier" Warm(1.0), false true [18.0 31.0 18.0] 20.0 0.3 ["brazier"] |m, s, f| { goods::works::brazier(m, s, f); }
    HEARTH "fireplace" Warm(1.2), false true [49.0 45.0 25.0] 60.0 0.6 ["hearth"] {ALL 1 4} |m, s, f| { goods::works::fireplace(m, s, f); }
    CAMPFIRE "campfire" Warm(1.0), false false [18.0 14.0 18.0] 3.0 0.4 ["camp"] |m, s, f| { for i in 0..8 { let a = i as f32 * 0.785; m.r(a.sin() * 8.0, 1.6, a.cos() * 8.0, 4.0, 3.2, 3.4, [0.0, i as f32 * 45.0, 0.0], "cobble", W); } for i in 0..4 { m.r(0.0, 4.0, 0.0, 2.6, 2.6, 13.0, [24.0, i as f32 * 90.0 + 20.0, 0.0], "oak_log", W); } if f > 0.05 { m.glow(0.0, 1.0, 0.0, 9.0, 1.0, 9.0, "ember", W); m.glow(0.0, 4.0, 0.0, 11.0, 12.0, 0.4, "fire", W); m.glow(0.0, 4.0, 0.0, 0.4, 12.0, 11.0, "fire", W); } }
    // ---- decoration --------------------------------------------------------
    PAINTING "painting" Admire(0.5), false false [29.0 29.0 3.0] 30.0 0.5 ["wall"] {ALL 1 4} |m, s, f| { goods::plain::painting(m, s, f); }
    CLOCK "wall clock" Tell(Fact::Hour), false false [25.0 32.0 4.0] 14.0 0.25 ["clock"] |m, s, f| { goods::plain::clock(m, s, f); }
    LONGCASE "longcase clock" Tell(Fact::Hour), false true [17.0 65.0 13.0] 90.0 0.6 ["tallclock"] {CLOCKED 2 4} |m, s, f| { goods::works::longcase(m, s, f); }
    VASE "vase of flowers" Admire(0.4), true false [15.0 24.0 14.0] 12.0 0.6 ["bloom"] {ALL 1 4} |m, s, f| { goods::plain::vase(m, s, f); }
    BLOSSOM "flower" Admire(0.3), false false [8.0 20.0 8.0] 4.0 0.7 ["garden"] |m, s, f| {
        // everything about it is in the number: see life::plant::encode
        let b = |at: u32, n: u32| s.seed >> at & ((1 << n) - 1);
        let ch = |v: u32| (v * 255 / 31) as u8;
        let petal = Rgb(ch(b(0, 5)), ch(b(5, 5)), ch(b(10, 5)));
        let (n, big, tall) = (4 + b(15, 2).min(2), 2.5 + b(18, 2) as f32 * 0.55, 9.0 + b(20, 2) as f32 * 3.2);
        let heart = if b(27, 1) == 1 { Rgb::hex(0x6A3216) } else { Rgb::hex(0xF0C040) };
        let grown = 0.25 + 0.75 * f.clamp(0.0, 1.0);
        let h = tall * grown;
        let green = Rgb::hex(0x5E9A3E);
        m.t(0.0, 0.0, 0.0, 0.7, h, 0.7, "fur", green);
        for i in 0..3 { let a = i as f32 * 120.0 + 20.0; let l = (2.2 + big) * grown; m.r(a.to_radians().sin() * l * 0.5, h * (0.22 + 0.13 * i as f32), a.to_radians().cos() * l * 0.5, 1.7 * grown, 0.4, l, [-24.0, a, 0.0], "fur", green.scale(0.9)); }
        let open = ((f - 0.45) / 0.5).clamp(0.0, 1.0);
        if open <= 0.0 { m.t(0.0, h, 0.0, 1.3, 1.8 * grown, 1.3, "fur", green.scale(1.1)); } else {
            let glow = b(25, 1) == 1;
            for ring in 0..1 + b(17, 1) {
                for i in 0..n {
                    let a = (i as f32 + ring as f32 * 0.5) * 360.0 / n as f32;
                    let l = big * (1.0 - ring as f32 * 0.32) * (0.4 + 0.6 * open);
                    let tilt = 28.0 + ring as f32 * 26.0 + (1.0 - open) * 46.0;
                    let (sx, cx) = a.to_radians().sin_cos();
                    let (y, r) = (h + 0.4 + tilt.to_radians().sin() * l * 0.5, tilt.to_radians().cos() * l * 0.5 + 0.4);
                    let w = l * if b(26, 1) == 1 { 0.62 } else { 0.95 };
                    let tone = petal.scale(if (i + ring) % 2 == 0 { 1.0 } else { 0.92 });
                    if glow { m.glow(sx * r, y - 0.3, cx * r, w * 0.8, 0.6, w * 0.8, "fur", petal); }
                    m.r(sx * r, y, cx * r, w, 0.45, l, [-tilt, a, 0.0], "fur", tone);
                    if b(22, 1) == 1 { let q = tilt.to_radians(); m.r(sx * (r + q.cos() * l * 0.46), y + q.sin() * l * 0.46, cx * (r + q.cos() * l * 0.46), w * 1.03, 0.55, l * 0.18, [-tilt, a, 0.0], "fur", Rgb::hex(0xFAF6EC)); }
                    if b(23, 1) == 1 { m.r(sx * r, y + 0.12, cx * r, w * 0.14, 0.5, l * 0.9, [-tilt, a, 0.0], "fur", petal.scale(0.55)); }
                    if b(24, 1) == 1 { let k = 0.5 * l; m.r(sx * (r + 0.1 * k), y + 0.12, cx * (r + 0.1 * k), w * 0.3, 0.5, l * 0.25, [-tilt, a, 0.0], "fur", petal.scale(0.45)); }
                }
            }
            m.t(0.0, h + 0.2, 0.0, 1.2 + big * 0.18, 0.9, 1.2 + big * 0.18, "fur", heart);
        }
    }
    POT_PLANT "potted plant" Admire(0.3), false true [28.0 37.0 27.0] 12.0 0.5 ["plant"] |m, s, f| { goods::plain::potted(m, s, f); }
    BONSAI "bonsai" Admire(0.6), true false [15.0 14.0 10.0] 45.0 0.8 ["bloom"] {EAST 1 4} |m, s, f| { m.k(0.0, 0.0, 0.0, 13.0, 3.0, 8.0, "moss", "red_lacquer"); m.r(-0.6, 6.0, 0.0, 1.8, 7.0, 1.8, [0.0, 0.0, 16.0], "dark_log", W); m.r(1.6, 8.6, 0.0, 1.4, 5.0, 1.4, [0.0, 0.0, -44.0], "dark_log", W); m.t(-2.0, 9.4, 0.0, 7.0, 3.0, 6.0, "veg_leaf", Rgb::hex(0xA8D088)); m.t(4.0, 9.0, 0.6, 5.6, 2.4, 5.0, "veg_leaf", Rgb::hex(0xA8D088)); m.t(-0.6, 12.0, -0.4, 4.6, 2.0, 4.0, "veg_leaf", Rgb::hex(0xC0E0A0)); }
    RUG "rug" Admire(0.2), false false [62.0 0.8 44.0] 24.0 0.45 ["rug"] {ALL 2 4} |m, s, f| { let t = ["carpet_red", "carpet_blue", "carpet_brown"][(s.h(12) * 3.0) as usize % 3]; m.b(0.0, 0.0, 0.0, 62.0, 0.7, 42.0, t); for q in [-1.0, 1.0] { m.t(q * 31.6, 0.0, 0.0, 1.4, 0.5, 42.0, "cloth_rib", s.cloth2); } }
    BANNER "banner" Admire(0.3), false false [18.0 44.0 2.0] 14.0 0.4 ["banner"] |m, s, f| { m.b(0.0, 42.0, 0.0, 20.0, 1.6, 1.6, s.metal); m.t(0.0, 8.0, 0.0, 17.0, 34.0, 0.7, "cloth", s.cloth); m.r(0.0, 8.0, 0.0, 12.0, 12.0, 0.68, [0.0, 0.0, 45.0], "cloth", s.cloth); m.r(0.0, 26.0, -0.5, 8.0, 8.0, 0.4, [0.0, 0.0, 45.0], "cloth", s.cloth2); m.t(0.0, 20.0, -0.5, 2.0, 12.0, 0.5, "cloth", s.cloth2); }
    STATUE "statue" Admire(0.8), false true [21.0 63.0 19.0] 140.0 0.8 ["statue" "curio"] {EVERY 2 4} |m, s, f| { goods::gear::statue(m, s, f); }
    BUST "bust" Admire(0.5), false true [11.0 32.0 11.0] 60.0 0.6 ["bust" "curio"] {ALL 2 4} |m, s, f| { goods::gear::bust(m, s, f); }
    GLOBE "globe" Read(0.2), false true [16.0 26.0 16.0] 40.0 0.5 ["globe" "curio"] {ALL 2 4} |m, s, f| { goods::works::globe(m, s, f); }
    BOOK "book" Read(0.6), true false [8.0 3.0 10.0] 6.0 0.15 ["read"] |m, s, f| { goods::plain::book(m, s, f); }
    BOOK_STACK "stack of books" Read(0.5), false false [10.0 10.0 11.0] 14.0 0.2 ["read"] |m, s, f| { goods::gear::book_stack(m, s, f); }
    LETTER "letter" Read(0.2), true false [7.0 0.8 5.0] 0.5 0.0 ["paper"] |m, s, f| { goods::gear::letter(m, s, f); }
    NEWSPAPER "newspaper" Read(0.4), true false [10.0 1.1 8.0] 1.0 0.0 ["read" "paper"] {TOWNS 0 4} |m, s, f| { goods::gear::newspaper(m, s, f); }
    TOY "wooden toy" Play(0.4), true false [12.0 9.0 4.0] 4.0 0.3 ["toy"] |m, s, f| { goods::gear::toy_horse(m, s, f); }
    CHESS "chess set" Play(0.6), false false [16.0 5.0 16.0] 18.0 0.4 ["game"] {ALL 1 4} |m, s, f| { m.b(0.0, 0.0, 0.0, 15.0, 1.4, 15.0, "tile_check"); for i in 0..10 { let (x, z) = (-6.0 + s.h(20 + i) * 12.0, if i % 2 == 0 { -5.4 + s.h(40 + i) * 3.0 } else { 2.4 + s.h(40 + i) * 3.0 }); m.b(x, 1.4, z, 1.2, 1.8 + s.h(60 + i) * 1.8, 1.2, if i % 2 == 0 { "ceramic" } else { "steel_dark" }); } }
    TROPHY "trophy" Admire(0.4), true false [9.0 10.0 6.0] 40.0 0.5 ["curiotop"] {ALL 2 4} |m, s, f| { goods::gear::trophy(m, s, f); }
    // ---- machines and pastimes ---------------------------------------------
    PIANO "piano" Music(1.0), false true [50.0 42.0 24.0] 260.0 0.7 ["music"] {CLOCKED 2 4} |m, s, f| { m.b(0.0, 0.0, 5.0, 50.0, 40.0, 13.0, s.panel); m.b(0.0, 20.0, -5.0, 50.0, 3.4, 9.0, s.wood); m.b(0.0, 23.4, -5.4, 45.0, 1.0, 6.0, "piano"); for q in [-1.0, 1.0] { m.b(q * 22.6, 0.0, -7.6, 3.0, 20.0, 3.0, s.wood); } m.b(0.0, 40.0, 5.0, 52.0, 1.8, 15.0, s.trim.unwrap_or(s.wood2)); m.r(0.0, 32.0, -2.2, 16.0, 9.0, 0.6, [-12.0, 0.0, 0.0], "paper", W); }
    GUITAR "guitar" Music(0.7), true false [12.0 34.0 7.0] 40.0 0.4 ["tune"] |m, s, f| { goods::gear::guitar(m, s, f); }
    DRUM "drum" Music(0.6), false true [17.0 16.0 18.0] 26.0 0.3 ["drum" "music"] |m, s, f| { goods::gear::drum(m, s, f); }
    RADIO "radio" Music(0.4), true false [14.0 16.0 7.0] 24.0 0.2 ["tune" "gadget"] {WIRED 0 4} |m, s, f| { goods::works::radio(m, s, f); }
    TV "television" Play(0.8), false true [46.0 30.0 16.0] 90.0 0.2 ["telly"] {MODERN 0 4} |m, s, f| { goods::gear::television(m, s, f); }
    COMPUTER "computer" Write, false false [27.0 17.0 19.0] 120.0 0.15 ["terminal"] {MODERN 0 4} |m, s, f| { goods::gear::computer(m, s, f); }
    PHONE "telephone" Phone, true false [9.0 5.0 7.0] 20.0 0.1 ["phone"] {TOWNS 1 4} |m, s, f| { goods::gear::telephone(m, s, f); }
    SPEAKER "loudspeaker" Music(0.5), false true [14.0 34.0 15.0] 70.0 0.1 ["speaker"] {MODERN 0 4} |m, s, f| { goods::gear::loudspeaker(m, s, f); }
    ARCADE "arcade cabinet" Play(1.0), false true [22.0 55.0 24.0] 150.0 0.4 ["arcade"] {MODERN 0 4} |m, s, f| { goods::gear::arcade(m, s, f); }
    JUKEBOX "jukebox" Music(0.9), false true [24.0 45.0 28.0] 140.0 0.6 ["juke"] {MODERN 0 4} |m, s, f| { goods::gear::jukebox(m, s, f); }
    VENDING "vending machine" Vend, false true [28.0 60.0 26.0] 130.0 0.2 ["vending"] {MODERN 0 4} |m, s, f| { goods::gear::vending(m, s, f); }
    ATM "cash machine" Vend, false true [18.0 48.0 23.0] 180.0 0.0 ["cash"] {MODERN 0 4} |m, s, f| { goods::gear::cash_machine(m, s, f); }
    TYPEWRITER "typewriter" Write, false false [19.0 16.0 12.0] 26.0 0.2 ["typing"] {TOWNS 0 4} |m, s, f| { goods::gear::typewriter(m, s, f); }
    EASEL "easel" Paint, false true [22.0 51.0 26.0] 14.0 0.3 ["studio"] |m, s, f| { goods::works::easel(m, s, f); }
    DUMMY "tailor's dummy" Dress, false true [20.0 47.0 13.0] 14.0 0.2 ["tailor"] |m, s, f| { goods::works::dummy(m, s, f); }
    // ---- tools and trade ---------------------------------------------------
    BROOM "broom" Chore(Skill::Endure), true false [8.0 46.0 4.0] 2.0 -0.05 ["broom"] |m, s, f| { m.r(0.0, 26.0, 1.6, 1.4, 42.0, 1.4, [6.0, 0.0, 0.0], "birch_planks", W); m.b(0.0, 0.0, -0.4, 8.0, 8.0, 3.0, "hay"); }
    TOOLBOX "toolbox" Bench(ST_WORKBENCH), true false [15.0 9.0 8.0] 18.0 0.0 ["tool"] |m, s, f| { goods::gear::toolbox(m, s, f); }
    WATERING_CAN "watering can" Sprinkle, true false [18.0 12.0 8.0] 6.0 0.1 ["tool" "garden"] |m, s, f| { goods::gear::watering_can(m, s, f); }
    SCALE "scales" Weigh, false false [18.0 15.0 7.0] 20.0 0.2 ["weigh"] |m, s, f| { goods::gear::scales(m, s, f); }
    FLASKS "glassware" Bench(ST_APOTHECARY), false false [17.0 11.0 7.0] 30.0 0.3 ["lab"] |m, s, f| { goods::gear::glassware(m, s, f); }
    MICROSCOPE "microscope" Study(0.6), false false [7.0 16.0 11.0] 80.0 0.2 ["lab"] {TOWNS 0 4} |m, s, f| { goods::gear::microscope(m, s, f); }
    IV_STAND "drip stand" Tend, false false [13.0 52.0 14.0] 24.0 -0.1 ["clinic"] |m, s, f| { goods::gear::drip_stand(m, s, f); }
    STRETCHER "examination bed" Sleep(0.3), false true [28.0 26.0 60.0] 50.0 -0.1 ["clinic"] |m, s, f| { m.legs(26.0, 56.0, 17.0, 2.0); m.b(0.0, 17.0, 0.0, 27.0, 2.4, 58.0, "brushed"); m.t(0.0, 19.4, 0.0, 25.0, 3.0, 57.0, "cloth", Rgb::hex(0xDCECE8)); m.t(0.0, 22.0, 22.0, 15.0, 2.6, 9.0, "cloth", W); }
    TRASH "waste bin" Bin, false true [17.0 20.0 15.0] 4.0 -0.2 ["bin"] |m, s, f| { goods::plain::bin(m, s, f); }
    MAILBOX "post box" Post, false true [14.0 37.0 12.0] 12.0 0.1 ["street"] |m, s, f| { goods::gear::postbox(m, s, f); }
    BICYCLE "bicycle" Tool, false false [40.0 26.0 8.0] 40.0 0.2 ["street" "garage" "modern"] |m, s, f| { m.wheels(super::carts::kerbside(p::BICYCLE, s.culture, s.tier, s.seed, f)); }
    CART "handcart" Store(8), false true [32.0 26.0 52.0] 26.0 0.1 ["farm" "market" "mine" "street"] |m, s, f| { m.wheels(super::carts::kerbside(p::CART, s.culture, s.tier, s.seed, f)); }
    TARPED "covered load" Hide, false true [52.0 45.0 104.0] 30.0 0.0 ["mine" "wharf"] |m, s, f| { goods::gear::covered_load(m, s, f); }
    HYDRANT "hydrant" Spout, false true [14.0 23.0 11.0] 10.0 0.0 ["street"] {MODERN 0 4} |m, s, f| { goods::works::hydrant(m, s, f); }
    CONE "warning cone" Kick, true false [10.0 16.0 10.0] 2.0 -0.1 ["street"] {MODERN 0 4} |m, s, f| { goods::gear::warning_cone(m, s, f); }
    SIGNPOST "signpost" Read(0.1), false true [34.0 50.0 31.0] 6.0 0.0 ["street"] |m, s, f| { goods::gear::signpost(m, s, f); }
    TOMBSTONE "gravestone" Read(0.1), false true [18.0 26.0 15.0] 20.0 0.0 ["grave"] |m, s, f| { goods::gear::gravestone(m, s, f); }
    SCARECROW "scarecrow" Dread(0.1), false true [33.0 52.0 13.0] 6.0 0.0 ["farm"] |m, s, f| { goods::gear::scarecrow(m, s, f); }
    HAY_PILE "haystack" Hide, false true [40.0 28.0 40.0] 5.0 0.1 ["farm"] |m, s, f| { m.b(0.0, 0.0, 0.0, 38.0, 12.0, 38.0, "hay"); m.r(0.0, 16.0, 0.0, 29.0, 9.0, 29.0, [0.0, 30.0, 0.0], "hay", W); m.r(0.0, 23.0, 0.0, 17.0, 6.0, 17.0, [0.0, 60.0, 0.0], "hay", W); }
    TENT "tent" Sleep(0.4), false false [52.0 40.0 62.0] 20.0 0.2 ["camp"] |m, s, f| { for q in [-1.0, 1.0] { m.r(q * 12.6, 17.0, 0.0, 1.0, 42.0, 60.0, [0.0, 0.0, q * 37.0], "cloth_twill", s.cloth.mix(Rgb::hex(0xC8B890), 0.4)); } for p in [-1.0, 1.0] { m.b(0.0, 0.0, p * 29.0, 2.0, 35.0, 2.0, "oak_log"); } m.b(0.0, 34.0, 0.0, 2.0, 2.0, 62.0, "oak_log"); }
    BEDROLL "bedroll" Sleep(0.45), true false [22.0 6.0 58.0] 8.0 0.0 ["camp"] |m, s, f| { goods::gear::bedroll(m, s, f); }
    WELL "well" Drink(0.8, 0.0, 0.0), false true [55.0 58.0 44.0] 40.0 0.4 ["street"] |m, s, f| { goods::works::well(m, s, f); }
    FOUNTAIN "fountain" Drink(0.6, 0.0, 0.0), false true [86.0 60.0 86.0] 300.0 1.0 ["street"] |m, s, f| { goods::works::fountain(m, s, f); }
    // ---- shop stock --------------------------------------------------------
    DISPLAY_CASE "display case" Store(6), false true [32.0 33.0 19.0] 45.0 0.3 ["cakes" "top"] |m, s, f| { goods::plain::display_case(m, s, f); }
    GOODS "shelf of goods" Store(10), false true [33.0 66.0 14.0] 40.0 0.25 ["goods"] |m, s, f| { goods::plain::goods_shelf(m, s, f); }
    CLOTHES_RAIL "clothes rail" Store(8), false true [38.0 47.0 13.0] 30.0 0.3 ["tailor"] |m, s, f| { goods::works::clothes_rail(m, s, f); }
    COUNTER_S "service counter" Table, false true [33.0 32.0 23.0] 24.0 0.2 ["counter" "top"] |m, s, f| { goods::plain::counter(m, s, f); }
    ROPE_POST "queue post" Latch, false true [34.0 30.0 9.0] 10.0 0.1 ["queue"] |m, s, f| { goods::works::queue_post(m, s, f); }
    // ---- on and around buildings -------------------------------------------
    TOWER_CLOCK "tower clock" Tell(Fact::Hour), false false [96.0 96.0 5.0] 120.0 0.7 ["tower"] |m, s, f| { for (w, h) in [(92.0, 60.0), (60.0, 92.0), (78.0, 78.0)] { m.b(0.0, 48.0 - h * 0.5 - 2.0, 0.0, w + 4.0, h + 4.0, 3.0, s.trim.unwrap_or("brass")); m.t(0.0, 48.0 - h * 0.5, -1.0, w, h, 3.0, "ceramic", Rgb::hex(0xF6EFD8)); } for i in 0..12 { let a = i as f32 * 0.5236; let r = 37.0; m.r(a.sin() * r, 48.0 + a.cos() * r, -2.8, if i % 3 == 0 { 3.4 } else { 2.0 }, 8.0, 0.8, [0.0, 0.0, -a.to_degrees()], "steel_dark", W); } m.r(9.0, 56.0, -3.4, 4.0, 26.0, 0.8, [0.0, 0.0, -48.0], "steel_dark", W); m.r(0.0, 65.0, -3.8, 2.6, 36.0, 0.8, [0.0, 0.0, 0.0], "steel_dark", W); m.b(0.0, 45.5, -4.0, 5.0, 5.0, 1.2, "gold"); }
    BELL "bell" Music(0.3), false false [34.0 37.0 26.0] 80.0 0.5 ["tower"] |m, s, f| { goods::works::great_bell(m, s, f); }
    CLINIC_SIGN "clinic cross" Light, false false [40.0 40.0 4.0] 26.0 0.2 ["sign"] |m, s, f| { goods::gear::clinic_cross(m, s, f); }
    BARBER_POLE "barber's pole" Admire(0.1), false false [7.0 30.0 11.0] 12.0 0.3 ["sign"] |m, s, f| { goods::gear::barber_pole(m, s, f); }
    PARASOL "parasol" Admire(0.2), false false [6.0 84.0 6.0] 16.0 0.4 ["garden"] |m, s, f| {
        m.b(0.0, 0.0, 0.0, 13.0, 2.0, 13.0, s.metal);
        m.b(0.0, 2.0, 0.0, 2.2, 84.0, 2.2, s.wood);
        // the canopy steps up to its finial in turns of colour
        for (i, w) in [82.0, 62.0, 42.0, 22.0].into_iter().enumerate() {
            m.t(0.0, 78.0 + i as f32 * 3.0, 0.0, w, 3.2, w, "cloth", if i % 2 == 0 { s.cloth } else { s.cloth2 });
        }
        m.b(0.0, 90.0, 0.0, 3.4, 4.0, 3.4, s.trim.unwrap_or(s.wood));
        // and a scalloped edge
        for i in 0..6 {
            let x = -34.2 + i as f32 * 13.7;
            let (h, c) = if i % 2 == 0 { (8.0, s.cloth) } else { (6.5, s.cloth2) };
            for q in [-1.0, 1.0] {
                m.t(x, 78.4 - h, q * 40.6, 13.7, h, 0.8, "cloth", c);
                m.t(q * 40.6, 78.4 - h, x, 0.8, h, 13.7, "cloth", c);
            }
        }
    }
    FLAG "flag" Admire(0.2), false false [44.0 154.0 4.0] 14.0 0.4 ["civic"] |m, s, f| { goods::works::flag(m, s, f); }
    DISH "satellite dish" Tell(Fact::Weather), false false [27.0 30.0 28.0] 24.0 -0.1 ["roof"] {MODERN 0 4} |m, s, f| { goods::gear::satellite_dish(m, s, f); }
    VANE "weathervane" Tell(Fact::Way), false false [31.0 33.0 16.0] 12.0 0.4 ["roof"] |m, s, f| { goods::works::vane(m, s, f); }
    LAUNDRY "washing line" Launder, false false [92.0 56.0 9.0] 3.0 0.1 ["yard"] |m, s, f| { goods::works::washing_line(m, s, f); }
    HANG_SIGN "hanging sign" Read(0.05), false false [22.0 23.0 2.0] 8.0 0.3 ["sign"] |m, s, f| { goods::works::hang_sign(m, s, f); }
    ANCHOR "anchor" Admire(0.2), false true [28.0 40.0 8.0] 20.0 0.2 ["dock"] |m, s, f| { m.b(0.0, 4.0, 0.0, 4.0, 32.0, 4.0, "rust_plate"); m.b(0.0, 28.0, 0.0, 22.0, 3.0, 3.0, "rust_plate"); m.b(0.0, 35.0, 0.0, 8.0, 5.0, 3.0, "rust_plate"); for q in [-1.0, 1.0] { m.r(q * 8.0, 5.0, 0.0, 16.0, 4.0, 4.0, [0.0, 0.0, q * 32.0], "rust_plate", W); m.r(q * 14.0, 12.0, 0.0, 7.0, 7.0, 2.0, [0.0, 0.0, 45.0], "rust_plate", W); } }
    NET "drying net" Chore(Skill::Craft), false false [61.0 44.0 17.0] 7.0 0.1 ["dock"] |m, s, f| { goods::gear::drying_net(m, s, f); }
    CHURN "milk churn" Drink(0.6, 0.0, 0.0), false true [13.0 23.0 13.0] 9.0 0.1 ["farm"] |m, s, f| { goods::gear::milk_churn(m, s, f); }
    BARROW "wheelbarrow" Store(4), false true [21.0 25.0 54.0] 9.0 0.0 ["farm"] |m, s, f| { goods::gear::wheelbarrow(m, s, f); }
    BLACKBOARD "blackboard" Read(0.3), false false [60.0 34.0 5.0] 16.0 0.1 ["school"] |m, s, f| { goods::gear::blackboard(m, s, f); }
    SCHOOL_DESK "school desk" Write, false true [26.0 28.0 27.0] 9.0 0.0 ["school"] |m, s, f| { goods::gear::school_desk(m, s, f); }
    SLIDE "slide" Play(0.8), false true [22.0 54.0 84.0] 40.0 0.3 ["playground"] |m, s, f| { for q in [-1.0, 1.0] { for z in [22.0, 38.0] { m.b(q * 9.0, 0.0, z, 2.4, 50.0, 2.4, "steel"); } m.r(q * 9.0, 24.0, -8.0, 1.6, 6.0, 74.0, [34.0, 0.0, 0.0], "plastic", s.cloth); } m.b(0.0, 40.0, 30.0, 20.0, 2.0, 18.0, "plastic"); m.r(0.0, 21.0, -8.0, 17.0, 1.6, 74.0, [34.0, 0.0, 0.0], "plastic", s.cloth2); for i in 0..6 { m.b(0.0, 5.0 + i as f32 * 6.4, 39.0, 18.0, 1.6, 2.0, "steel"); } }
    SWING "swings" Play(0.8), false false [79.0 70.0 39.0] 34.0 0.3 ["playground"] |m, s, f| { goods::works::swings(m, s, f); }
    ARMOUR "suit of armour" Admire(0.5), false true [25.0 57.0 12.0] 90.0 0.5 ["curio" "armour"] {ALL 2 4} |m, s, f| { goods::gear::armour(m, s, f); }
    TARGET "archery target" Train(Skill::Aim), false true [33.0 46.0 26.0] 9.0 0.1 ["yard"] |m, s, f| { goods::gear::target(m, s, f); }
    PUNCHBAG "punchbag" Train(Skill::Fight), false false [11.0 60.0 12.0] 14.0 0.0 ["gym"] |m, s, f| { goods::works::punchbag(m, s, f); }
    WEIGHTS "weight bench" Train(Skill::Endure), false true [46.0 36.0 44.0] 30.0 0.0 ["gym"] |m, s, f| { goods::gear::weights(m, s, f); }
    POOL_TABLE "billiard table" Play(1.0), false true [52.0 28.0 84.0] 90.0 0.4 ["bigplay"] |m, s, f| { goods::gear::billiards(m, s, f); }
    SLOTS "slot machine" Play(0.9), false true [29.0 56.0 22.0] 80.0 0.3 ["casino"] {MODERN 0 4} |m, s, f| { goods::gear::slot_machine(m, s, f); }
    CARD_TABLE "card table" Play(0.9), false true [55.0 27.0 35.0] 40.0 0.3 ["casino"] |m, s, f| { goods::gear::card_table(m, s, f); }
    DECKS "mixing decks" Music(1.0), false true [58.0 37.0 27.0] 120.0 0.3 ["night"] {MODERN 0 4} |m, s, f| { goods::gear::decks(m, s, f); }
    HARP "harp" Music(0.8), false true [26.0 54.0 11.0] 120.0 0.7 ["music"] {ALL 2 4} |m, s, f| { goods::gear::harp(m, s, f); }
    TELESCOPE "telescope" Study(0.7), false true [30.0 60.0 70.0] 160.0 0.6 ["observatory"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 12.0, 6.0, "steel_dark", "steel_dark", W); m.b(0.0, 6.0, 0.0, 8.0, 24.0, 8.0, "steel"); m.b(0.0, 28.0, 0.0, 18.0, 8.0, 10.0, "brass"); m.r(0.0, 38.0, 0.0, 11.0, 11.0, 62.0, [32.0, 0.0, 0.0], "brass", W); m.r(0.0, 56.0, -29.0, 14.0, 14.0, 7.0, [32.0, 0.0, 0.0], "steel_dark", W); m.r(0.0, 20.0, 28.0, 6.0, 6.0, 10.0, [32.0, 0.0, 0.0], "steel_dark", W); }
    COFFIN "coffin" Dread(0.3), false true [24.0 15.0 61.0] 20.0 -0.3 ["crypt"] |m, s, f| { goods::gear::coffin(m, s, f); }
    GOLD_BARS "stack of bullion" Admire(0.8), false true [22.0 12.0 18.0] 900.0 0.8 ["vault"] |m, s, f| { for l in 0..3 { for i in 0..(3 - l) { m.b((i as f32 - (2 - l) as f32 * 0.5) * 7.4, l as f32 * 4.0, 0.0, 6.6, 3.8, 15.0, "gold"); } } }
    SPINNING "spinning wheel" Chore(Skill::Craft), false true [37.0 36.0 23.0] 18.0 0.3 ["craft"] {OLDEN 0 3} |m, s, f| { goods::works::spinning_wheel(m, s, f); }
    WOOL_BALE "bale of cloth" Store(2), true true [20.0 12.0 12.0] 12.0 0.2 ["weaver"] |m, s, f| { m.t(0.0, 0.0, 0.0, 20.0, 11.0, 11.0, "cloth", Rgb::hsv(s.h(820), 0.5, 0.72)); for x in [-6.0, 6.0] { m.b(x, 0.0, 0.0, 1.4, 11.4, 11.4, "hay"); } }
    LOG_PILE "log pile" Store(2), false true [36.0 22.0 26.0] 6.0 0.0 ["fuel" "yard"] |m, s, f| { for l in 0..3 { for i in 0..(4 - l) { m.raw(Vec3::new((i as f32 - (3 - l) as f32 * 0.5) * 8.6, 4.0 + l as f32 * 7.2, 0.0), Vec3::new(8.0, 7.4, 25.0), Quat::IDENTITY, ["oak_log", "oak_log", "oak_log"], W); } } }
    ORE_CART "mine cart" Store(8), false true [24.0 24.0 32.0] 26.0 0.0 ["mine"] |m, s, f| { m.b(0.0, 6.0, 0.0, 22.0, 2.0, 30.0, "rust_plate"); for q in [-1.0, 1.0] { m.b(q * 10.6, 8.0, 0.0, 1.6, 13.0, 31.0, "rust_plate"); m.b(0.0, 8.0, q * 15.0, 22.0, 13.0, 1.6, "rust_plate"); for z in [-10.0, 10.0] { m.b(q * 10.0, 0.0, z, 2.4, 7.0, 7.0, "steel_dark"); } } if f > 0.05 { m.b(0.0, 14.0, 0.0, 19.0, 6.0 * f, 28.0, ["ore_coal", "ore_iron", "ore_copper"][(s.h(830) * 3.0) as usize % 3]); } }
    STREET_LAMP "street lamp" Light, false false [14.0 113.0 58.0] 20.0 0.3 ["street"] |m, s, f| { goods::gear::street_lamp(m, s, f); }
    ROAD_SIGN "road sign" Read(0.05), false false [18.0 72.0 3.0] 6.0 0.0 ["street"] {MODERN 0 4} |m, s, f| { m.b(0.0, 0.0, 0.0, 2.0, 70.0, 2.0, "brushed"); m.t(0.0, 52.0, -1.4, 17.0, 17.0, 0.8, "plastic", [Rgb::hex(0xD83030), Rgb::hex(0x2E62C0), Rgb::hex(0xF0C020)][(s.h(840) * 3.0) as usize % 3]); m.b(0.0, 58.0, -2.0, 11.0, 4.0, 0.6, "plastic"); }
    TRAM_SIGNAL "tram signal" Light, false false [13.0 95.0 14.0] 30.0 0.0 ["street"] {MODERN 0 4} |m, s, f| { goods::gear::tram_signal(m, s, f); }
    BUS_SHELTER "tram shelter" Sit(0.3), false true [92.0 74.0 34.0] 40.0 0.1 ["street"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 44.0, 0.0, 14.0, 2.4, 70.0, 2.4, s.metal); m.b(q * 44.0, 0.0, -12.0, 2.4, 70.0, 2.4, s.metal); m.b(q * 44.0, 12.0, 1.0, 0.8, 50.0, 24.0, "glass"); } m.b(0.0, 12.0, 14.0, 86.0, 50.0, 0.8, "glass"); m.b(0.0, 70.0, 0.0, 94.0, 3.0, 36.0, s.metal); m.b(-8.0, 13.0, 9.0, 56.0, 2.0, 9.0, s.wood2); for x in [-30.0, 14.0] { m.b(x, 0.0, 9.0, 2.4, 13.0, 7.0, s.metal); } m.b(34.0, 26.0, 13.0, 16.0, 24.0, 0.6, "map"); }
    BOAT "rowing boat" Tool, false true [40.0 20.0 104.0] 40.0 0.3 ["dock"] |m, s, f| { m.wheels(super::carts::kerbside(p::BOAT, s.culture, s.tier, s.seed, f)); }
    // ---- the Husbandry -----------------------------------------------------
    HOOK "meat hook" Dread(0.6), false false [12.0 30.0 3.0] 12.0 -0.9 ["hooks"] |m, s, f| { goods::husk::hook(m, s, f); }
    BONE_PILE "sorted bones" Dread(0.7), false true [29.0 8.0 27.0] 4.0 -0.9 ["husk"] {HUSK 0 4} |m, s, f| { goods::husk::bones(m, s, f); }
    TAG_BIN "bin of ear tags" Dread(0.5), false true [20.0 13.0 19.0] 3.0 -0.8 ["husk"] {HUSK 0 4} |m, s, f| { goods::husk::tag_bin(m, s, f); }
    SPECIMEN "specimen jar" Dread(0.7), false true [17.0 36.0 18.0] 60.0 -0.8 ["husk"] {HUSK 0 4} |m, s, f| { goods::husk::specimen(m, s, f); }
    LIMB_CRATE "crate of parts" Dread(0.9), false true [28.0 21.0 20.0] 14.0 -1.0 ["husk"] {HUSK 0 4} |m, s, f| { goods::husk::limb_crate(m, s, f); }
    CAGE "holding cage" Dread(0.9), false true [43.0 61.0 43.0] 80.0 -1.0 ["husk"] {HUSK 0 4} |m, s, f| { goods::husk::cage(m, s, f); }
    RESTRAINT "restraint chair" Dread(1.0), false true [29.0 52.0 28.0] 90.0 -1.0 ["husk"] {HUSK 0 4} |m, s, f| { goods::husk::restraint(m, s, f); }
    FEEDER "feeding nozzle" Dread(0.7), false false [10.0 24.0 20.0] 30.0 -0.9 ["husk"] {HUSK 0 4} |m, s, f| { goods::husk::feeder(m, s, f); }
    ALARM "herding bell" Dread(0.6), false true [13.0 52.0 13.0] 40.0 -0.6 ["husk"] {HUSK 0 4} |m, s, f| { goods::husk::alarm(m, s, f); }
    ;
    // ---- a bed, by what one can pay for it ----------------------------------
    RAG_HEAP "heap of rags" Sleep(0.2), false false [32.0 8.0 53.0] 0.5 -0.35 ["bed"] {ALL 0 0} goods::purse::rag_heap;
    ROPE_BED "rope bed" Sleep(0.5), false true [30.0 25.0 60.0] 9.0 0.0 ["bed"] {FRAMED 1 1} goods::purse::rope_bed;
    PANEL_BED "panelled bed" Sleep(0.8), false true [36.0 38.0 64.0] 48.0 0.35 ["bed"] {FRAMED 2 2} goods::purse::panel_bed;
    FOUR_POSTER "four-poster bed" Sleep(1.0), false true [54.0 76.0 64.0] 220.0 0.7 ["double"] {FRAMED 3 3} goods::purse::fourposter;
    STATE_BED "state bed" Sleep(1.1), false true [62.0 86.0 67.0] 900.0 1.0 ["double"] {FRAMED 4 4} goods::purse::state_bed;
    // ---- to sit on ----------------------------------------------------------
    LOG_SEAT "sawn log" Sit(0.25), false true [17.0 13.0 13.0] 0.5 -0.05 ["seat"] {ALL 0 0} goods::purse::log_seat;
    THREE_LEGGED "three-legged stool" Sit(0.35), false true [12.0 14.0 12.0] 3.0 0.0 ["seat"] {ALL 1 1} goods::purse::three_legged;
    LADDERBACK "ladder-back chair" Sit(0.55), false true [14.0 42.0 20.0] 10.0 0.15 ["seat"] {CHAIRED 2 2} goods::purse::ladderback;
    CARVED_CHAIR "carved chair" Sit(0.7), false true [18.0 45.0 17.0] 40.0 0.4 ["seat"] {CHAIRED 3 3} goods::purse::carved_chair;
    GILT_CHAIR "gilt armchair" Sit(0.85), false true [24.0 43.0 22.0] 160.0 0.7 ["seat"] {CHAIRED 4 4} goods::purse::gilt_chair;
    BURST_CHAIR "burst armchair" Sit(0.45), false true [22.0 28.0 21.0] 2.0 -0.2 ["easy"] {ALL 0 0} goods::purse::burst_chair;
    PATCHED_SETTEE "patched settee" Sit(0.6), false true [45.0 26.0 21.0] 12.0 0.0 ["easy" "couch"] {ALL 1 1} goods::purse::patched_settee;
    WING_CHAIR "wing chair" Sit(0.95), false true [23.0 40.0 23.0] 55.0 0.4 ["easy"] {CHAIRED 2 2} goods::purse::wing_chair;
    CHESTERFIELD "buttoned settee" Sit(1.0), false true [53.0 27.0 23.0] 180.0 0.5 ["easy" "couch"] {CHAIRED 3 3} goods::purse::chesterfield;
    STATE_SETTEE "state settee" Sit(1.1), false true [59.0 44.0 24.0] 620.0 0.9 ["easy" "couch"] {ALL 4 4} goods::purse::state_settee;
    // ---- to sit at ----------------------------------------------------------
    CRATE_TABLE "door on two crates" Table, false true [35.0 22.0 26.0] 1.0 -0.15 ["table" "top"] {ALL 0 0} goods::purse::crate_table;
    BOARD_TABLE "scrubbed table" Table, false true [35.0 24.0 25.0] 9.0 0.05 ["table" "top"] {ALL 1 1} goods::purse::board_table;
    DRAW_LEAF "draw-leaf table" Table, false true [37.0 24.0 28.0] 30.0 0.25 ["table" "top"] {CHAIRED 2 2} goods::purse::draw_leaf;
    PEDESTAL_TABLE "pedestal table" Table, false true [34.0 24.0 34.0] 95.0 0.5 ["table" "top"] {CHAIRED 3 3} goods::purse::pedestal_table;
    MARBLE_TABLE "marble-topped table" Table, false true [43.0 24.0 30.0] 380.0 0.8 ["table" "top"] {ALL 4 4} goods::purse::marble_table;
    BOX_DESK "box to write on" Write, false true [29.0 28.0 19.0] 1.0 -0.1 ["desk"] {ALL 0 0} goods::purse::box_desk;
    SLOPING_DESK "sloping desk" Write, false true [30.0 43.0 22.0] 16.0 0.05 ["desk"] {ALL 1 1} goods::purse::clerk_desk;
    KNEEHOLE "kneehole desk" Write, false true [45.0 25.0 22.0] 60.0 0.3 ["desk" "top"] {ALL 2 2} goods::purse::kneehole;
    ROLLTOP "roll-top desk" Write, false true [47.0 40.0 26.0] 170.0 0.5 ["desk"] {CHAIRED 3 3} goods::purse::rolltop;
    BUREAU "bureau" Write, false true [40.0 63.0 28.0] 520.0 0.8 ["desk"] {ALL 4 4} goods::purse::bureau;
    BUCKET_SIDE "upturned bucket" Table, false true [16.0 15.0 14.0] 0.5 -0.15 ["side" "top"] {ALL 0 0} goods::purse::bucket_side;
    NIGHT_TABLE "night table" Store(3), false true [18.0 21.0 18.0] 44.0 0.35 ["side" "top"] {ALL 3 3} goods::purse::night_table;
    GUERIDON "gueridon" Table, false true [18.0 22.0 18.0] 210.0 0.8 ["side" "top"] {ALL 4 4} goods::purse::gueridon;
    // ---- to keep things in --------------------------------------------------
    TEA_CHEST "tea chest" Store(3), false true [22.0 18.0 22.0] 3.0 -0.1 ["store"] {ALL 0 0} goods::purse::tea_chest;
    MENDED_CUPBOARD "mended cupboard" Store(6), false true [31.0 54.0 17.0] 8.0 -0.05 ["store" "cupboard"] {ALL 1 1} goods::purse::mended_cupboard;
    LINEN_PRESS "linen press" Store(10), false true [37.0 63.0 19.0] 50.0 0.3 ["store"] {ALL 2 2} goods::purse::linen_press;
    ARMOIRE "armoire" Store(12), false true [42.0 71.0 21.0] 190.0 0.6 ["store"] {ALL 3 3} goods::purse::armoire;
    CURIO_CABINET "cabinet of curiosities" Store(8), false true [38.0 70.0 19.0] 700.0 0.95 ["store"] {ALL 4 4} goods::purse::curio_cabinet;
    BRICK_SHELF "planks on bricks" Store(4), false true [30.0 29.0 10.0] 1.5 -0.1 ["shelf"] {ALL 0 0} goods::purse::brick_shelf;
    WHATNOT "whatnot" Store(6), false true [24.0 51.0 13.0] 80.0 0.6 ["shelf"] {ALL 3 3} goods::purse::whatnot;
    MEAT_SAFE "meat safe" Store(6), false true [22.0 46.0 17.0] 9.0 0.0 ["cupboard"] {ALL 1 1} goods::purse::meat_safe;
    PLATE_DRESSER "dresser of plates" Store(10), false true [39.0 62.0 19.0] 58.0 0.5 ["cupboard"] {ALL 2 2} goods::purse::plate_dresser;
    COPPER_RACK "rack of copper pans" Store(4), false false [46.0 34.0 5.0] 90.0 0.6 ["kitchenwall"] {ALL 3 4} goods::purse::copper_rack;
    COAT_NAILS "row of nails" Store(2), false false [27.0 22.0 8.0] 0.3 -0.1 ["coatwall"] {ALL 0 1} goods::purse::coat_nails;
    HALL_STAND "hall stand" Store(4), false true [31.0 67.0 14.0] 120.0 0.5 ["coats"] {ALL 3 4} goods::purse::hall_stand;
    // ---- light --------------------------------------------------------------
    TALLOW_DIP "tallow dip" Light, true false [7.0 6.0 7.0] 0.4 0.05 ["lamp"] {ALL 0 0} goods::purse::tallow_dip;
    TIN_LANTERN "tin lantern" Light, true false [8.0 13.0 8.0] 4.0 0.15 ["lamp"] {ALL 1 1} goods::purse::tin_lantern;
    OIL_LAMP "oil lamp" Light, true false [10.0 18.0 10.0] 12.0 0.3 ["lamp"] {OLDEN 2 2} goods::purse::oil_lamp;
    FIGURE_LAMP "figure lamp" Light, false false [9.0 24.0 9.0] 70.0 0.6 ["lamp"] {ALL 3 3} goods::purse::figure_lamp;
    GIRANDOLE "girandole" Light, false false [17.0 18.0 6.0] 260.0 0.8 ["lamp"] {ALL 4 4} goods::purse::girandole;
    RUSHLIGHT "rushlight holder" Light, false false [12.0 40.0 8.0] 1.0 0.0 ["stand"] {OLDEN 0 0} goods::purse::rushlight;
    POLE_LANTERN "lantern on a pole" Light, false false [9.0 49.0 14.0] 6.0 0.1 ["stand"] {ALL 1 1} goods::purse::pole_lantern;
    TORCHERE "torchere" Light, false false [14.0 50.0 14.0] 85.0 0.6 ["stand"] {ALL 3 3} goods::purse::torchere;
    PALM_LAMP "gilded palm lamp" Light, false false [18.0 51.0 20.0] 340.0 0.9 ["stand"] {ALL 4 4} goods::purse::palm_lamp;
    HANGING_CRUSE "hanging cruse" Light, false false [6.0 14.0 9.0] 2.0 0.05 ["hang"] {OLDEN 0 0} goods::purse::hanging_cruse;
    CARTWHEEL "cartwheel candelabra" Light, false false [27.0 16.0 28.0] 9.0 0.3 ["hang"] {OLDEN 1 1} goods::purse::cartwheel;
    GREAT_CHANDELIER "great chandelier" Light, false false [40.0 34.0 40.0] 900.0 1.0 ["hang"] {ALL 4 4} goods::purse::great_chandelier;
    // ---- to cook on, wash in, and the rest ----------------------------------
    BRICK_HOB "hob on four bricks" Cook(0.3), false true [21.0 17.0 18.0] 1.5 -0.2 ["stove"] {ALL 0 0} goods::purse::brick_hob;
    POT_STOVE "pot-bellied stove" Cook(0.6), false true [20.0 51.0 22.0] 22.0 0.1 ["stove"] {ALL 1 1} goods::purse::pot_stove;
    TILE_STOVE "tiled stove" Cook(0.7), false true [32.0 68.0 22.0] 160.0 0.5 ["stove"] {ALL 3 3} goods::purse::tile_stove;
    GRAND_RANGE "grand range" Cook(1.0), false true [46.0 65.0 27.0] 420.0 0.6 ["stove"] {ALL 4 4} goods::purse::grand_range;
    WASH_TUB "wash tub" Wash(0.35), false true [22.0 21.0 20.0] 3.0 -0.05 ["wash"] {ALL 0 0} goods::purse::wash_tub;
    TIN_BASIN "tin basin on a stool" Wash(0.4), false true [16.0 25.0 14.0] 4.0 0.0 ["wash"] {ALL 1 1} goods::purse::tin_basin;
    WASHSTAND "washstand" Wash(0.5), false true [27.0 35.0 17.0] 30.0 0.3 ["wash"] {ALL 2 2} goods::purse::washstand;
    MIRROR_BASIN "basin and mirror" Wash(0.6), false true [25.0 61.0 18.0] 140.0 0.5 ["wash"] {ALL 3 3} goods::purse::mirror_basin;
    SHELL_BASIN "shell basin" Wash(0.7), false true [32.0 67.0 20.0] 480.0 0.8 ["wash"] {ALL 4 4} goods::purse::shell_basin;
    HIP_BATH "hip bath" Wash(0.7), false true [23.0 24.0 35.0] 12.0 0.05 ["bath"] {ALL 1 1} goods::purse::hip_bath;
    SLIPPER_BATH "slipper bath" Wash(1.0), false true [32.0 28.0 57.0] 180.0 0.5 ["bath"] {ALL 3 3} goods::purse::slipper_bath;
    LION_BATH "bath on lions' feet" Wash(1.1), false true [36.0 31.0 58.0] 700.0 0.8 ["bath"] {ALL 4 4} goods::purse::lion_bath;
    SLOP_PAIL "slop pail" Relieve, false true [14.0 15.0 13.0] 1.0 -0.5 ["privy"] {ALL 0 0} goods::purse::slop_pail;
    CLOSE_STOOL "close stool" Relieve, false true [24.0 28.0 17.0] 14.0 -0.1 ["privy"] {OLDEN 2 2} goods::purse::close_stool;
    HIGH_CISTERN "water closet" Relieve, false true [24.0 68.0 23.0] 120.0 0.1 ["privy"] {ALL 3 3} goods::purse::high_cistern;
    GILT_PRIVY "throne of ease" Relieve, false true [25.0 44.0 26.0] 640.0 0.5 ["privy"] {ALL 4 4} goods::purse::gilt_privy;
    DRUM_FIRE "fire in a drum" Warm(0.7), false true [16.0 33.0 16.0] 1.0 -0.05 ["hearth"] {ALL 0 0} goods::purse::drum_fire;
    CLAY_HEARTH "clay hearth" Warm(0.9), false true [41.0 35.0 20.0] 14.0 0.2 ["hearth"] {ALL 1 1} goods::purse::clay_hearth;
    OVERMANTEL "fireplace with an overmantel" Warm(1.2), false true [51.0 81.0 22.0] 240.0 0.75 ["hearth"] {ALL 3 3} goods::purse::overmantel;
    GREAT_CHIMNEY "great chimneypiece" Warm(1.3), false true [61.0 92.0 27.0] 1100.0 1.0 ["hearth"] {ALL 4 4} goods::purse::great_chimney;
    // ---- to look at ---------------------------------------------------------
    PINNED_PRINTS "pinned-up prints" Admire(0.15), false false [30.0 22.0 2.0] 0.5 0.1 ["wall"] {ALL 0 0} goods::purse::pinned_prints;
    SAMPLER "sampler" Admire(0.2), false false [18.0 20.0 2.0] 4.0 0.25 ["wall"] {ALL 1 1} goods::purse::sampler;
    FAMILY_PICTURES "family pictures" Admire(0.4), false false [42.0 34.0 2.0] 22.0 0.4 ["wall"] {ALL 2 2} goods::purse::family_pictures;
    GILT_PICTURE "picture in a gilt frame" Admire(0.6), false false [39.0 32.0 6.0] 140.0 0.7 ["wall"] {ALL 3 3} goods::purse::gilt_picture;
    TAPESTRY "tapestry" Admire(0.8), false false [54.0 48.0 2.0] 800.0 1.0 ["wall"] {ALL 4 4} goods::purse::tapestry;
    SHARD "piece of mirror" Groom(0.25), false false [11.0 13.0 2.0] 0.5 0.0 ["mirror"] {ALL 0 0} goods::purse::shard;
    CHEVAL "cheval glass" Groom(0.6), false true [25.0 55.0 17.0] 110.0 0.6 ["dressing"] {ALL 3 3} goods::purse::cheval;
    SUN_GLASS "sunburst mirror" Groom(0.7), false false [34.0 33.0 2.0] 420.0 0.9 ["mirror"] {ALL 4 4} goods::purse::sun_glass;
    SACK_MAT "mat of sacking" Admire(0.05), false false [32.0 0.8 22.0] 0.4 0.0 ["rug"] {ALL 0 0} goods::purse::sack_mat;
    RAG_RUG "rag rug" Admire(0.15), false false [39.0 0.9 27.0] 4.0 0.25 ["rug"] {ALL 1 1} goods::purse::rag_rug;
    KNOTTED_CARPET "knotted carpet" Admire(0.35), false false [67.0 0.7 44.0] 130.0 0.7 ["rug"] {ALL 3 3} goods::purse::knotted_carpet;
    GREAT_CARPET "great carpet" Admire(0.5), false false [98.0 0.9 62.0] 760.0 0.95 ["rug"] {ALL 4 4} goods::purse::great_carpet;
    WEED_TIN "weed in a tin" Admire(0.15), true false [11.0 12.0 8.0] 0.2 0.2 ["bloom"] {ALL 0 0} goods::purse::weed_tin;
    HERB_POTS "pots of herbs" Admire(0.2), false true [23.0 13.0 8.0] 5.0 0.35 ["plant"] {ALL 1 1} goods::purse::herb_pots;
    REED_URN "urn of reeds" Admire(0.45), false true [18.0 54.0 16.0] 60.0 0.65 ["plant"] {ALL 3 3} goods::purse::reed_urn;
    ORANGE_TREE "orange tree in a tub" Admire(0.6), false true [24.0 56.0 24.0] 240.0 0.95 ["plant"] {ALL 4 4} goods::purse::orange_tree;
    CANDLE_CLOCK "candle clock" Tell(Fact::Hour), false false [7.0 13.0 6.0] 3.0 0.1 ["topclock" "lamp"] {OLDEN 1 1} goods::purse::candle_clock;
    CUCKOO "cuckoo clock" Tell(Fact::Hour), false false [20.0 32.0 8.0] 36.0 0.45 ["clock"] {WEST 2 3} goods::purse::cuckoo;
    // ---- small things: drink ------------------------------------------------
    RAIN_TIN "tin of rainwater" Drink(0.3, 0.0, 0.0), true false [5.0 7.0 6.0] 0.1 -0.05 ["drink"] {ALL 0 0} goods::small::rain_tin;
    BEAKER "beaker of milk" Drink(0.35, 0.0, 0.0), true false [4.0 5.0 4.0] 1.5 0.1 ["drink"] {ALL 1 1} goods::small::beaker;
    LEMONADE "glass of lemonade" Drink(0.45, 0.1, 0.0), true false [4.0 9.0 3.0] 2.5 0.3 ["drink"] {ALL 2 2} goods::small::lemonade;
    GILT_COFFEE "gilt cup of coffee" Drink(0.35, 0.6, 0.0), true false [7.0 4.0 7.0] 9.0 0.5 ["drink"] {ALL 3 4} goods::small::gilt_coffee;
    ICED_DRINK "tall iced drink" Drink(0.5, 0.2, 0.0), true false [4.0 12.0 4.0] 5.0 0.4 ["drink" "iced"] {COOLED 1 4} goods::small::iced_drink;
    BEER_JAR "jar of small beer" Drink(0.35, -0.05, 0.2), true false [4.0 6.0 4.0] 0.8 0.0 ["strong"] {ALL 0 0} goods::small::beer_jar;
    BRANDY "glass of brandy" Drink(0.15, -0.1, 0.6), true false [4.0 6.0 4.0] 12.0 0.4 ["strong"] {ALL 3 3} goods::small::brandy;
    FLUTE "flute of sparkling wine" Drink(0.25, 0.0, 0.4), true false [3.0 9.0 3.0] 22.0 0.6 ["strong"] {ALL 4 4} goods::small::flute;
    // ---- small things: food -------------------------------------------------
    CRUST "stale crust" Eat(0.12), true false [8.0 3.0 6.0] 0.2 -0.1 ["bread"] {ALL 0 0} goods::small::crust;
    BANNOCK "bannock" Eat(0.3), true false [9.0 3.0 9.0] 1.2 0.1 ["bread"] {ALL 1 1} goods::small::bannock;
    PLAIT_LOAF "plaited loaf" Eat(0.45), true false [15.0 4.0 6.0] 6.0 0.35 ["bread"] {ALL 3 4} goods::small::plait_loaf;
    GRUEL "bowl of gruel" Eat(0.3), true false [12.0 5.0 8.0] 0.5 -0.1 ["dish"] {ALL 0 0} goods::small::gruel;
    STEW "bowl of stew" Eat(0.55), true false [12.0 6.0 9.0] 2.5 0.15 ["dish"] {ALL 1 1} goods::small::stew;
    ROAST "roast on a dish" Eat(0.9), true false [18.0 6.0 9.0] 22.0 0.5 ["dish" "feast"] {ALL 3 3} goods::small::roast;
    GAME_PIE "raised game pie" Eat(1.0), true false [13.0 11.0 13.0] 45.0 0.8 ["dish" "feast"] {ALL 4 4} goods::small::game_pie;
    COVERED_DISH "covered dish" Eat(0.8), true false [13.0 8.0 13.0] 30.0 0.6 ["dish" "feast"] {ALL 3 4} goods::small::covered_dish;
    HUMBUGS "paper of humbugs" Eat(0.08), true false [9.0 4.0 5.0] 0.3 0.1 ["sweet"] {ALL 0 0} goods::small::humbugs;
    GINGERBREAD "gingerbread man" Eat(0.15), true false [7.0 1.6 10.0] 0.8 0.25 ["sweet"] {ALL 1 1} goods::small::gingerbread;
    CAKE_SLICE "slice of cake" Eat(0.3), true false [11.0 6.0 11.0] 3.0 0.4 ["sweet"] {ALL 2 2} goods::small::cake_slice;
    JELLY "moulded jelly" Eat(0.2), true false [11.0 8.0 11.0] 9.0 0.6 ["sweet"] {ALL 3 3} goods::small::jelly;
    BONBONS "box of bonbons" Eat(0.2), true false [11.0 10.0 11.0] 24.0 0.7 ["sweet"] {ALL 4 4} goods::small::bonbons;
    CHOUX_TOWER "tower of choux" Eat(0.6), false false [11.0 16.0 11.0] 60.0 0.9 ["party"] {ALL 4 4} goods::small::choux_tower;
    PARTY_CAKE "two-tier cake" Eat(0.8), false false [13.0 11.0 13.0] 28.0 0.8 ["party"] {ALL 2 4} goods::small::party_cake;
    WINDFALLS "bruised windfalls" Eat(0.15), true false [10.0 3.0 9.0] 0.3 0.0 ["fruit"] {ALL 0 0} goods::small::windfalls;
    PEARS "dish of pears" Eat(0.3), true false [10.0 8.0 10.0] 2.0 0.35 ["fruit"] {ALL 1 2} goods::small::pears;
    GRAPES "bunch of grapes" Eat(0.25), true false [11.0 5.0 10.0] 9.0 0.6 ["fruit"] {ALL 3 3} goods::small::grapes;
    PINEAPPLE "pineapple" Eat(0.35), true false [8.0 16.0 8.0] 48.0 0.8 ["fruit"] {ALL 4 4} goods::small::pineapple;
    WOODEN_BOWL "wooden bowl" Dish, true false [10.0 4.0 8.0] 0.6 0.0 ["plate"] {ALL 0 1} goods::small::wooden_bowl;
    PEWTER "pewter plate" Dish, true false [14.0 1.1 11.0] 5.0 0.15 ["plate"] {ALL 2 2} goods::small::pewter;
    // ---- small things: for oneself ------------------------------------------
    SOAP_SLIVER "sliver of soap" Wash(0.2), true false [6.0 1.8 5.0] 0.4 0.0 ["toilet"] {ALL 0 1} goods::small::soap_sliver;
    COMB "wooden comb" Groom(0.2), true false [8.0 0.6 4.0] 0.6 0.05 ["toilet"] {ALL 0 1} goods::small::comb;
    RAZOR "razor and mug" Groom(0.35), true false [12.0 8.0 8.0] 8.0 0.15 ["toilet"] {ALL 2 2} goods::small::razor;
    HAIRBRUSH "silver-backed brush" Groom(0.4), true false [4.0 3.0 13.0] 34.0 0.4 ["toilet"] {ALL 3 3} goods::small::hairbrush;
    SCENT "cut-glass scent" Scent(0.5), true false [9.0 7.0 5.0] 90.0 0.7 ["toilet"] {ALL 4 4} goods::small::scent;
    LUCKY_COIN "holed coin" Admire(0.1), true false [7.0 1.0 5.0] 0.3 0.1 ["keep"] {ALL 0 0} goods::small::lucky_coin;
    LOCK_OF_HAIR "lock of hair" Admire(0.2), true false [6.0 5.0 7.0] 0.5 0.1 ["keep"] {ALL 1 1} goods::small::lock_of_hair;
    LOCKET "locket" Admire(0.25), true false [7.0 1.1 8.0] 18.0 0.35 ["keep"] {ALL 2 2} goods::small::locket;
    MINIATURE "painted miniature" Admire(0.35), true false [6.0 9.0 7.0] 70.0 0.6 ["keep"] {ALL 3 3} goods::small::miniature;
    MUSIC_BOX "music box" Music(0.4), true false [13.0 12.0 10.0] 180.0 0.8 ["keep"] {ALL 4 4} goods::small::music_box;
    // ---- small things: to pass the time -------------------------------------
    KNUCKLEBONES "knucklebones" Play(0.3), true false [8.0 1.4 8.0] 0.3 0.05 ["game"] {ALL 0 0} goods::small::knucklebones;
    DICE_CUP "dice and cup" Play(0.4), true false [11.0 4.0 7.0] 2.0 0.1 ["game"] {ALL 1 1} goods::small::dice_cup;
    CARDS "pack of cards" Play(0.5), true false [14.0 1.9 7.0] 4.0 0.2 ["game"] {ALL 2 2} goods::small::cards;
    BACKGAMMON "backgammon board" Play(0.6), true false [19.0 3.0 15.0] 55.0 0.5 ["game"] {ALL 3 3} goods::small::backgammon;
    IVORY_CHESS "ivory chess set" Play(0.7), false false [19.0 8.0 19.0] 260.0 0.8 ["game"] {ALL 4 4} goods::small::ivory_chess;
    RAG_DOLL "rag doll" Play(0.3), true false [7.0 7.0 10.0] 0.6 0.15 ["toy"] {ALL 0 1} goods::small::rag_doll;
    TIN_SOLDIERS "tin soldiers" Play(0.5), true false [11.0 5.0 10.0] 20.0 0.4 ["toy"] {ALL 3 3} goods::small::tin_soldiers;
    ROCKING_HORSE "rocking horse" Play(0.7), false true [13.0 37.0 40.0] 75.0 0.7 ["nursery"] {ALL 3 4} goods::small::rocking_horse;
    DOLLS_HOUSE "doll's house" Play(0.8), false true [35.0 41.0 38.0] 160.0 0.9 ["nursery"] {ALL 4 4} goods::small::dolls_house;
    OLD_PAPERS "bundle of old papers" Read(0.2), true false [8.0 3.0 6.0] 0.2 -0.05 ["read"] {ALL 0 0} goods::small::old_papers;
    ALMANAC "almanac" Read(0.4), true false [8.0 1.5 11.0] 1.5 0.1 ["read"] {ALL 1 1} goods::small::almanac;
    DIARY "diary" Read(0.5), true false [6.0 2.0 8.0] 5.0 0.15 ["read"] {ALL 2 2} goods::small::diary;
    ATLAS "atlas" Read(0.7), true false [10.0 3.0 12.0] 60.0 0.5 ["read"] {ALL 3 3} goods::small::atlas;
    PSALTER "illuminated book" Read(0.8), false false [11.0 7.0 10.0] 420.0 0.9 ["read"] {ALL 4 4} goods::small::psalter;
    CLAY_PIPE "clay pipe" Smoke(0.4), true false [10.0 3.0 2.0] 0.8 0.05 ["smoke"] {ALL 0 1} goods::small::clay_pipe;
    BRIAR "briar pipe" Smoke(0.5), true false [10.0 4.0 3.0] 9.0 0.2 ["smoke"] {ALL 2 2} goods::small::briar;
    SNUFFBOX "snuffbox" Smoke(0.4), true false [5.0 2.0 4.0] 46.0 0.5 ["smoke"] {ALL 3 3} goods::small::snuffbox;
    CIGARS "box of cigars" Smoke(0.6), true false [10.0 8.0 10.0] 80.0 0.5 ["smoke"] {ALL 4 4} goods::small::cigars;
    // ---- what many have ------------------------------------------------------
    CAKE_CASE "glass cake case" Store(6), false true [35.0 60.0 22.0] 90.0 0.7 ["cakes"] {ALL 1 4} goods::small::cake_case;
    LAMP_CLUSTER "cluster of lamps" Light, false false [38.0 26.0 18.0] 44.0 0.6 ["hang" "cluster"] {ALL 2 3} goods::small::lamp_cluster;
    CEILING_FAN "ceiling fan" Cool(0.4), false false [43.0 15.0 43.0] 40.0 0.2 ["fan"] {FANNED 1 4} goods::small::ceiling_fan;
    STORE_RACK "store-room shelves" Store(12), false true [64.0 60.0 21.0] 34.0 0.1 ["stores"] {ALL 0 4} goods::small::store_rack;
    BASIN_ROW "row of basins" Wash(0.6), false true [65.0 61.0 20.0] 120.0 0.3 ["basins"] {ALL 1 4} goods::small::basin_row;
    CANDLE_STAND "stand of candles" Light, false false [10.0 50.0 10.0] 14.0 0.5 ["votive"] {ALL 0 4} goods::small::candle_stand;
    SHRINE_HANGING "ochre-beast hanging" Admire(0.4), false false [24.0 56.0 2.0] 26.0 0.5 ["holywall"] {EARTHY 1 3} goods::small::shrine_hanging;
    OFFERING "offering table" Pray(0.3), false true [26.0 27.0 15.0] 12.0 0.5 ["offering"] {ALL 0 4} goods::small::offering;
    AQUARIUM "aquarium" Company(0.4), false true [34.0 39.0 15.0] 120.0 0.8 ["curio"] {TANKED 2 4} goods::small::aquarium;
    GRAMOPHONE "gramophone" Music(0.7), false false [20.0 35.0 25.0] 70.0 0.5 ["music" "tune"] {PARLOUR 2 4} goods::small::gramophone;
    LAUNDRY_BASKET "laundry basket" Launder, false true [19.0 13.0 17.0] 3.0 -0.05 ["chore"] {ALL 0 3} goods::small::laundry_basket;
    MENDING "mending" Chore(Skill::Craft), true false [12.0 10.0 14.0] 0.5 0.0 ["work"] {ALL 0 3} goods::small::mending;
    SCUTTLE "coal scuttle" Chore(Skill::Endure), false true [12.0 16.0 14.0] 6.0 0.0 ["fuel"] {WEST 1 4} goods::small::scuttle;
    PAPER_BASKET "waste-paper basket" Bin, false true [18.0 15.0 13.0] 5.0 0.0 ["bin"] {ALL 2 4} goods::small::paper_basket;
    HAND_BELL "hand bell" Ring, true false [5.0 8.0 5.0] 14.0 0.3 ["bell"] {ALL 2 4} goods::small::hand_bell;
    DRIP_BUCKET "bucket under a drip" Pail, false true [20.0 8.0 18.0] 1.0 -0.3 ["litter"] {ALL 0 1} goods::small::drip_bucket;
    MOUSETRAP "mousetrap" Latch, true false [4.0 1.7 7.0] 0.4 -0.1 ["litter"] {ALL 0 1} goods::small::mousetrap;
    RUBBISH "heap of rubbish" Bin, false false [22.0 10.0 18.0] 0.1 -0.5 ["litter"] {ALL 0 0} goods::small::rubbish;
    TABLECLOTH "tablecloth" Launder, true false [23.0 0.5 23.0] 3.0 0.25 ["cloth"] {ALL 0 4} goods::small::tablecloth;
    GARLAND "garland of paper stars" Admire(0.25), false false [57.0 10.0 2.0] 3.0 0.4 ["garland"] {ALL 1 4} goods::small::garland;
    PRICE_SLATE "slate of prices" Read(0.2), false false [25.0 34.0 3.0] 5.0 0.15 ["menu"] {OLDEN 0 4} goods::small::price_slate;
    // ---- Hearthvale ---------------------------------------------------------
    DOUGH_TROUGH "dough trough" Cook(0.35), false true [34.0 23.0 18.0] 12.0 0.1 ["craft" "cupboard"] {HEARTH 0 3} goods::hearth::dough_trough;
    BUTTER_CHURN "butter churn" Chore(Skill::Cook), false true [16.0 36.0 13.0] 8.0 0.15 ["craft"] {HEARTH 0 3} goods::hearth::butter_churn;
    BOX_SETTLE "box settle" Sit(0.7), false true [46.0 38.0 18.0] 26.0 0.3 ["easy" "couch"] {HEARTH 1 3} goods::hearth::box_settle;
    CIDER_PRESS "cider press" Bench(ST_BREWER), false true [32.0 50.0 43.0] 60.0 0.3 ["press"] {HEARTH 1 4} goods::hearth::cider_press;
    CORN_DOLLY "corn dolly" Admire(0.2), true false [8.0 15.0 8.0] 0.8 0.3 ["keep"] {HEARTH 0 2} goods::hearth::corn_dolly;
    DIPPING_RACK "candle-dipping rack" Bench(ST_BREWER), false true [35.0 38.0 15.0] 14.0 0.3 ["craft"] {HEARTH 0 3} goods::hearth::dipping_rack;
    PLATE_RACK "plate rack" Store(3), false false [32.0 30.0 7.0] 9.0 0.35 ["kitchenwall"] {HEARTH 1 3} goods::hearth::plate_rack;
    HORSE_BRASSES "horse brasses" Admire(0.3), false false [16.0 31.0 2.0] 28.0 0.45 ["wall"] {HEARTH 2 4} goods::hearth::horse_brasses;
    BREAD_CROCK "bread crock" Store(3), false true [18.0 18.0 16.0] 6.0 0.2 ["craft"] {HEARTH 1 3} goods::hearth::bread_crock;
    DOWER_CHEST "painted dower chest" Store(8), false true [40.0 20.0 20.0] 70.0 0.6 ["store" "chest"] {HEARTH 2 4} goods::hearth::dower_chest;
    YOKE "yoke and pails" Pail, false true [31.0 22.0 12.0] 3.0 0.0 ["craft"] {HEARTH 0 1} goods::hearth::yoke;
    PRESERVING_PAN "preserving pan" Cook(0.5), false true [27.0 21.0 19.0] 40.0 0.4 ["craft"] {HEARTH 2 4} goods::hearth::preserving_pan;
    BEE_SKEP "straw bee skep" Company(0.2), false true [21.0 18.0 17.0] 5.0 0.3 ["craft"] {HEARTH 0 2} goods::hearth::bee_skep;
    HARVEST_LOAF "wheatsheaf loaf" Eat(0.5), true false [15.0 3.0 19.0] 8.0 0.6 ["bread" "feast"] {HEARTH 2 4} goods::hearth::harvest_loaf;
    PLOUGHMANS "ploughman's board" Eat(0.6), true false [19.0 4.0 10.0] 4.0 0.35 ["dish"] {HEARTH 1 3} goods::hearth::ploughmans;
    CIDER_JUG "jug of scrumpy" Drink(0.4, -0.1, 0.4), true false [7.0 10.0 8.0] 2.0 0.2 ["strong"] {HEARTH 0 3} goods::hearth::cider_jug;
    HOBBY_HORSE "hobby horse" Play(0.5), true false [10.0 40.0 16.0] 5.0 0.3 ["plaything"] {HEARTH 0 4} goods::hearth::hobby_horse;
    FIDDLE "fiddle" Music(0.8), true false [15.0 26.0 5.0] 38.0 0.5 ["tune"] {HEARTH 1 4} goods::hearth::fiddle;
    CLOGS "row of clogs" Dress, false false [30.0 4.0 13.0] 3.0 0.15 ["shoes"] {HEARTH 0 2} goods::hearth::clogs;
    INGLENOOK "inglenook" Warm(1.3), false true [68.0 66.0 37.0] 260.0 0.9 ["hearth"] {HEARTH 3 4} goods::hearth::inglenook;
    PIE_WINDOW "pie cooling on a rack" Eat(0.5), true false [17.0 5.0 11.0] 4.0 0.4 ["sweet"] {HEARTH 1 3} goods::hearth::pie_window;
    // ---- the Crownlands -----------------------------------------------------
    GILT_CONSOLE "gilt console" Table, false true [42.0 22.0 14.0] 320.0 0.9 ["side" "top"] {CROWN 3 4} goods::crown::gilt_console;
    CHAISE "chaise longue" Sit(1.1), false true [59.0 34.0 19.0] 260.0 0.8 ["easy" "couch"] {CROWN 3 4} goods::crown::chaise;
    HARPSICHORD "harpsichord" Music(1.1), false true [48.0 56.0 54.0] 700.0 1.0 ["music"] {CROWN 3 4} goods::crown::harpsichord;
    ORMOLU_CLOCK "ormolu clock" Tell(Fact::Hour), false false [16.0 17.0 8.0] 380.0 0.9 ["topclock"] {CROWN 3 4} goods::crown::ormolu_clock;
    BAIN_MARIE "bain-marie" Cook(0.5), false true [37.0 31.0 20.0] 38.0 0.3 ["craft"] {CROWN 1 3} goods::crown::bain_marie;
    RELIQUARY "reliquary" Pray(0.5), false false [12.0 20.0 8.0] 360.0 0.8 ["holy" "curio"] {CROWN 2 4} goods::crown::reliquary;
    DRESSING_TABLE "dressing table" Groom(0.7), false true [40.0 56.0 21.0] 210.0 0.8 ["dressing" "top"] {CROWN 2 4} goods::crown::dressing_table;
    CAKE_STAND "three-tier cake stand" Eat(0.5), false false [14.0 20.0 14.0] 34.0 0.8 ["party"] {CROWN 2 4} goods::crown::cake_stand;
    SCONCE "gilt sconce" Light, false false [14.0 24.0 10.0] 90.0 0.7 ["walllamp"] {CROWN 2 4} goods::crown::sconce;
    TABOURET "tabouret" Sit(0.45), false true [17.0 16.0 14.0] 48.0 0.5 ["seat"] {CROWN 2 4} goods::crown::tabouret;
    CHOCOLATE_POT "pot of chocolate" Drink(0.4, 0.3, 0.0), true false [16.0 13.0 9.0] 26.0 0.6 ["drink"] {CROWN 2 4} goods::crown::chocolate_pot;
    WIG_STAND "wig on its block" Dress, false false [10.0 44.0 12.0] 60.0 0.5 ["dressings"] {CROWN 2 4} goods::crown::wig_stand;
    PAINTED_FAN "painted fan" Cool(0.2), true false [22.0 1.2 16.0] 40.0 0.6 ["keep"] {CROWN 2 4} goods::crown::painted_fan;
    MACARONS "plate of macarons" Eat(0.3), true false [11.0 7.0 11.0] 12.0 0.7 ["sweet"] {CROWN 2 4} goods::crown::macarons;
    ONION_SOUP "crock of onion soup" Eat(0.6), true false [12.0 6.0 7.0] 2.5 0.2 ["dish"] {CROWN 0 2} goods::crown::onion_soup;
    LONG_LOAF "long loaf" Eat(0.35), true false [21.0 3.0 3.0] 1.5 0.2 ["bread"] {CROWN 0 3} goods::crown::long_loaf;
    ABSINTHE "glass of absinthe" Drink(0.15, 0.1, 0.8), true false [6.0 9.0 4.0] 7.0 0.4 ["strong"] {CROWN 1 3} goods::crown::absinthe;
    MARIONETTE "marionette" Play(0.6), true false [10.0 26.0 7.0] 22.0 0.4 ["plaything"] {CROWN 1 4} goods::crown::marionette;
    BARREL_ORGAN "barrel organ" Music(0.7), false true [35.0 40.0 16.0] 45.0 0.4 ["music"] {CROWN 0 2} goods::crown::barrel_organ;
    SONGBIRD "clockwork songbird" Music(0.4), false false [13.0 19.0 10.0] 480.0 1.0 ["curiotop"] {CROWN 3 4} goods::crown::songbird;
    BIDET "bidet" Wash(0.4), false true [15.0 23.0 21.0] 60.0 0.2 ["bidet"] {CROWN 2 4} goods::crown::bidet;
    // ---- Meridian -----------------------------------------------------------
    STANDING_DESK "standing desk" Write, false true [44.0 50.0 21.0] 260.0 0.3 ["desk"] {METRO 2 4} goods::metro::standing_desk;
    ESPRESSO_MACHINE "espresso machine" Drink(0.4, 0.8, 0.0), false false [29.0 21.0 24.0] 480.0 0.6 ["brewer"] {METRO 2 4} goods::metro::espresso_machine;
    TREADMILL "treadmill" Train(Skill::Endure), false true [27.0 54.0 64.0] 420.0 0.0 ["exercise"] {METRO 2 4} goods::metro::treadmill;
    FLAT_PACK "flat-pack shelves" Store(6), false true [30.0 56.0 11.0] 16.0 0.05 ["shelf" "store"] {METRO 0 2} goods::metro::flat_pack;
    ROBOT_VACUUM "robot vacuum" Chore(Skill::Endure), false false [12.0 6.0 20.0] 190.0 0.2 ["machine"] {METRO 2 4} goods::metro::robot_vacuum;
    SMART_SPEAKER "smart speaker" Tell(Fact::Weather), true false [6.0 6.0 6.0] 70.0 0.2 ["gadget"] {METRO 2 4} goods::metro::smart_speaker;
    WATER_COOLER "water cooler" Drink(0.5, 0.0, 0.0), false true [18.0 48.0 18.0] 60.0 0.1 ["cooler"] {METRO 1 4} goods::metro::water_cooler;
    OFFICE_CHAIR "swivel chair" Sit(0.8), false true [20.0 41.0 21.0] 40.0 0.1 ["deskseat"] {METRO 1 4} goods::metro::office_chair;
    BOOTH "diner booth" Sit(0.8), false true [48.0 33.0 20.0] 70.0 0.5 ["booth"] {METRO 1 4} goods::metro::booth;
    MENU_BOARD "wall menu" Read(0.2), false false [57.0 18.0 2.0] 24.0 0.3 ["menu"] {METRO 1 4} goods::metro::menu_board;
    LAVA_LAMP "lava lamp" Light, false false [7.0 18.0 7.0] 18.0 0.5 ["lamp"] {METRO 1 3} goods::metro::lava_lamp;
    BEAN_BAG "bean bag" Sit(0.7), false false [27.0 19.0 24.0] 14.0 0.1 ["easy"] {METRO 0 2} goods::metro::bean_bag;
    WHITEBOARD "whiteboard" Write, false false [56.0 34.0 6.0] 45.0 0.0 ["board"] {METRO 2 4} goods::metro::whiteboard;
    MICROWAVE "microwave" Cook(0.4), false false [19.0 11.0 16.0] 30.0 0.0 ["gadget" "kitchentop"] {METRO 0 3} goods::metro::microwave;
    COPIER "photocopier" Bench(ST_PRESS), false true [27.0 27.0 34.0] 140.0 -0.05 ["officework"] {METRO 1 4} goods::metro::copier;
    PAPER_CUP "coffee to go" Drink(0.35, 0.6, 0.0), true false [4.0 7.0 4.0] 3.5 0.15 ["drink"] {METRO 1 3} goods::metro::paper_cup;
    SODA "can of soda" Drink(0.35, 0.3, 0.0), true false [4.0 5.0 4.0] 1.2 0.1 ["drink" "canned"] {MODERN 0 3} goods::metro::soda;
    TAKEAWAY "box of takeaway" Eat(0.55), true false [9.0 11.0 9.0] 4.0 0.15 ["dish"] {MODERN 0 3} goods::metro::takeaway;
    BURGER "hamburger" Eat(0.5), true false [11.0 6.0 11.0] 3.0 0.15 ["dish"] {METRO 0 2} goods::metro::burger;
    HANDHELD "handheld game" Play(0.7), true false [10.0 1.7 5.0] 80.0 0.2 ["game" "gadget"] {MODERN 1 4} goods::metro::handheld;
    CHARGER "charger" Bench(ST_WORKBENCH), true false [15.0 3.0 7.0] 6.0 -0.05 ["gadget"] {MODERN 1 4} goods::metro::charger;
    YOGA_MAT "yoga mat" Train(Skill::Endure), true false [18.0 5.0 6.0] 12.0 0.05 ["exercise"] {METRO 2 4} goods::metro::yoga_mat;
    CLICK_CLACK "clicking balls" Play(0.3), false false [9.0 9.0 7.0] 16.0 0.35 ["desktop"] {METRO 2 4} goods::metro::click_clack;
    OPEN_SIGN "neon open sign" Light, false false [26.0 17.0 2.0] 40.0 0.4 ["shopsign"] {METRO 1 3} goods::metro::open_sign;
    CARDBOARD_BED "bed of cardboard" Sleep(0.3), false false [28.0 17.0 64.0] 0.2 -0.4 ["bed"] {MODERN 0 0} goods::metro::cardboard_bed;
    // ---- Kurogane -----------------------------------------------------------
    HOLO_TABLE "hologram table" Study(0.6), false true [29.0 34.0 29.0] 760.0 0.9 ["curio" "plan"] {KURO 3 4} goods::kuro::holo_table;
    CAPSULE_BUNK "capsule bunk" Sleep(0.7), false true [35.0 41.0 66.0] 70.0 0.1 ["bed"] {KURO 0 2} goods::kuro::capsule_bunk;
    NOODLE_BOILER "noodle boiler" Cook(0.8), false true [33.0 50.0 23.0] 90.0 0.2 ["stove"] {KURO 0 3} goods::kuro::noodle_boiler;
    DRONE_DOCK "drone dock" Post, false true [24.0 19.0 24.0] 220.0 0.3 ["machine"] {KURO 2 4} goods::kuro::drone_dock;
    GACHA "gacha machine" Vend, false true [18.0 42.0 22.0] 60.0 0.6 ["gacha"] {KURO 0 4} goods::kuro::gacha;
    NEON_SHRINE "neon shrine" Pray(0.6), false true [29.0 38.0 16.0] 80.0 0.8 ["shrine"] {KURO 0 4} goods::kuro::neon_shrine;
    DIVE_COUCH "dive couch" Play(1.0), false true [30.0 45.0 53.0] 480.0 0.4 ["couch" "machine"] {KURO 1 4} goods::kuro::dive_couch;
    MEAT_PRINTER "meat printer" Cook(0.6), false true [25.0 52.0 19.0] 260.0 0.1 ["stove"] {KURO 1 4} goods::kuro::meat_printer;
    SCREEN_WALL "wall of screens" Play(0.8), false false [46.0 30.0 6.0] 240.0 0.5 ["wall"] {KURO 2 4} goods::kuro::screen_wall;
    HOVER_LAMP "floating lamp" Light, false false [16.0 28.0 16.0] 320.0 0.9 ["lamp"] {KURO 3 4} goods::kuro::hover_lamp;
    STRIP_LIGHT "buzzing strip light" Light, false false [34.0 13.0 3.0] 4.0 0.0 ["walllamp"] {KURO 0 2} goods::kuro::strip_light;
    AIR_BAR "air bar" Breathe, false true [26.0 42.0 13.0] 180.0 0.5 ["cooler"] {KURO 2 4} goods::kuro::air_bar;
    CUP_NOODLES "cup noodles" Eat(0.45), true false [7.0 9.0 9.0] 1.0 0.1 ["dish"] {KURO 0 2} goods::kuro::cup_noodles;
    BLACK_CAN "can of Kurogane Black" Drink(0.3, 0.9, 0.0), true false [3.0 7.0 4.0] 2.5 0.15 ["drink" "canned"] {KURO 0 3} goods::kuro::black_can;
    BENTO "lacquered lunch box" Eat(0.7), true false [24.0 4.0 15.0] 14.0 0.6 ["dish"] {EAST 2 4} goods::kuro::bento;
    DATA_SLATE "data slate" Read(0.5), true false [8.0 1.1 11.0] 60.0 0.2 ["read"] {MODERN 1 4} goods::kuro::data_slate;
    SYNTH "synthesiser" Music(0.8), true false [36.0 4.0 12.0] 120.0 0.4 ["tune"] {MODERN 1 4} goods::kuro::synth;
    FILTER_MASK "filter mask" Breathe, true false [12.0 6.0 11.0] 9.0 0.0 ["gadget"] {KURO 0 3} goods::kuro::filter_mask;
    COOK_ARM "kitchen arm" Cook(0.9), false true [33.0 47.0 21.0] 620.0 0.6 ["stove"] {KURO 3 4} goods::kuro::cook_arm;
    HOLO_KOI "hologram koi" Company(0.6), false true [26.0 29.0 26.0] 540.0 1.0 ["curio"] {KURO 3 4} goods::kuro::holo_koi;
    // ---- Grauholt -----------------------------------------------------------
    TRESTLE "trestle table" Table, false true [62.0 24.0 27.0] 24.0 0.1 ["long" "top"] {GRAU 0 3} goods::grau::trestle;
    HIGH_SETTLE "high-backed settle" Sit(0.65), false true [49.0 65.0 18.0] 48.0 0.4 ["easy" "couch"] {GRAU 1 4} goods::grau::high_settle;
    KNEELER "prayer kneeler" Pray(0.5), false true [22.0 40.0 24.0] 22.0 0.3 ["shrine"] {GRAU 1 4} goods::grau::kneeler;
    PLAGUE_MASK "plague doctor's coat" Dress, false true [23.0 41.0 30.0] 40.0 0.1 ["curio"] {GRAU 1 4} goods::grau::plague_mask;
    IRON_MAIDEN "iron maiden" Dread(0.9), false true [24.0 63.0 18.0] 160.0 -0.5 ["torture" "curio"] {GRAU 2 4} goods::grau::iron_maiden;
    PILLORY "pillory" Dread(0.6), false true [42.0 52.0 21.0] 20.0 -0.5 ["torture"] {GRAU 0 4} goods::grau::pillory;
    BRIDLE "scold's bridle" Dread(0.7), false false [10.0 12.0 12.0] 26.0 -0.4 ["torturetop" "curiotop"] {GRAU 1 4} goods::grau::bridle;
    HERALDIC_SCREEN "heraldic screen" Admire(0.5), false true [58.0 57.0 7.0] 130.0 0.7 ["screen"] {GRAU 2 4} goods::grau::heraldic_screen;
    SKULL_CANDLE "candle on a skull" Light, true false [6.0 11.0 6.0] 6.0 0.2 ["lamp"] {GRAU 1 4} goods::grau::skull_candle;
    GARGOYLE "gargoyle bracket" Store(2), false false [25.0 20.0 19.0] 54.0 0.5 ["wall"] {GRAU 2 4} goods::grau::gargoyle;
    TRIPTYCH "triptych" Pray(0.4), false false [33.0 32.0 6.0] 170.0 0.8 ["holy"] {GRAU 2 4} goods::grau::triptych;
    SERVANTS_BELLS "servants' bells" Ring, false false [40.0 15.0 10.0] 60.0 0.3 ["callwall"] {GRAU 2 4} goods::grau::servants_bells;
    HOURGLASS "hourglass" Tell(Fact::Hour), true false [7.0 12.0 7.0] 15.0 0.4 ["topclock" "desktop"] {GRAU 1 4} goods::grau::hourglass;
    LEECHES "jar of leeches" Tend, true false [8.0 7.0 9.0] 5.0 -0.2 ["cure"] {GRAU 0 3} goods::grau::leeches;
    BLACK_BREAD "black bread" Eat(0.4), true false [9.0 5.0 5.0] 1.0 0.05 ["bread"] {GRAU 0 2} goods::grau::black_bread;
    BLOOD_SAUSAGE "blood sausage" Eat(0.5), true false [12.0 3.0 7.0] 3.0 0.0 ["dish"] {GRAU 0 3} goods::grau::blood_sausage;
    ALE_HORN "horn of black ale" Drink(0.45, -0.1, 0.4), true false [12.0 10.0 4.0] 9.0 0.4 ["strong"] {GRAU 1 4} goods::grau::ale_horn;
    POSITIVE_ORGAN "chamber organ" Music(1.0), false true [42.0 80.0 22.0] 620.0 1.0 ["music"] {GRAU 3 4} goods::grau::positive_organ;
    ANTLER_WHEEL "antler chandelier" Light, false false [32.0 24.0 32.0] 70.0 0.5 ["hang"] {GRAU 1 4} goods::grau::antler_wheel;
    RAVEN "stuffed raven" Dread(0.1), false false [10.0 15.0 16.0] 24.0 0.3 ["curiotop"] {GRAU 1 4} goods::grau::raven;
    CHAINED_BOOK "chained book" Read(0.8), false true [21.0 35.0 16.0] 240.0 0.6 ["bookstand"] {GRAU 2 4} goods::grau::chained_book;
    VIGIL_LAMP "vigil lamp" Light, false false [7.0 34.0 7.0] 34.0 0.5 ["hang" "holyhang"] {GRAU 1 4} goods::grau::vigil_lamp;
    // ---- Yukimori -----------------------------------------------------------
    KOTATSU "kotatsu" Warm(0.9), false true [54.0 17.0 54.0] 40.0 0.6 ["kneel" "table" "top"] {YUKI 1 4} goods::yuki::kotatsu;
    TANSU "stair chest" Store(10), false true [59.0 54.0 20.0] 130.0 0.7 ["store"] {YUKI 2 4} goods::yuki::tansu;
    BYOBU "folding screen" Admire(0.6), false true [62.0 50.0 9.0] 110.0 0.8 ["screen"] {YUKI 1 4} goods::yuki::byobu;
    HIBACHI "hibachi" Warm(0.8), false true [26.0 24.0 21.0] 34.0 0.5 ["brazier" "hearth"] {YUKI 1 4} goods::yuki::hibachi;
    FUTON "futon" Sleep(0.75), false false [28.0 7.0 60.0] 20.0 0.2 ["bed"] {YUKI 0 2} goods::yuki::futon;
    WIDE_FUTON "futon for two" Sleep(0.85), false false [48.0 8.0 62.0] 44.0 0.35 ["double"] {YUKI 1 2} goods::yuki::wide_futon;
    SILK_FUTON "silk bedding" Sleep(1.0), false false [54.0 21.0 64.0] 420.0 0.9 ["double"] {EAST 3 4} goods::yuki::silk_futon;
    TOKONOMA "scroll alcove" Admire(0.8), false true [43.0 66.0 17.0] 160.0 1.0 ["alcove"] {YUKI 2 4} goods::yuki::tokonoma;
    GO_BOARD "go board" Play(0.7), false false [31.0 11.0 17.0] 45.0 0.5 ["gameboard"] {YUKI 1 4} goods::yuki::go_board;
    ZAISU "legless chair" Sit(0.7), false true [30.0 22.0 24.0] 30.0 0.4 ["seat" "easy"] {YUKI 2 4} goods::yuki::zaisu;
    CHABUDAI "round low table" Table, false true [30.0 10.0 30.0] 16.0 0.2 ["kneel" "table" "top"] {YUKI 0 3} goods::yuki::chabudai;
    ANDON "paper lamp" Light, false false [9.0 20.0 9.0] 8.0 0.5 ["stand" "lamp"] {YUKI 0 4} goods::yuki::andon;
    IRORI "sunken hearth" Warm(1.1), false true [39.0 88.0 39.0] 18.0 0.6 ["firepit"] {YUKI 0 2} goods::yuki::irori;
    KOTO "koto" Music(0.9), false true [57.0 10.0 9.0] 190.0 0.8 ["music"] {YUKI 2 4} goods::yuki::koto;
    FLUTE_BAMBOO "bamboo flute" Music(0.5), true false [16.0 3.0 9.0] 5.0 0.3 ["tune"] {YUKI 0 3} goods::yuki::flute;
    WHISKED_TEA "bowl of whisked tea" Drink(0.4, 0.5, 0.0), true false [14.0 4.0 9.0] 7.0 0.6 ["drink"] {YUKI 1 4} goods::yuki::whisked_tea;
    SAKE_SET "flask of sake" Drink(0.25, -0.1, 0.5), true false [9.0 6.0 6.0] 5.0 0.4 ["strong"] {EAST 0 4} goods::yuki::sake_set;
    RICE_BALLS "rice balls" Eat(0.45), true false [11.0 3.0 6.0] 1.0 0.2 ["bread" "dish"] {YUKI 0 2} goods::yuki::rice_balls;
    DANGO "skewers of dango" Eat(0.25), true false [13.0 2.0 5.0] 1.5 0.4 ["sweet"] {EAST 0 3} goods::yuki::dango;
    KAMIDANA "household shrine" Pray(0.5), false false [28.0 16.0 11.0] 40.0 0.6 ["holywall"] {YUKI 0 4} goods::yuki::kamidana;
    SANDAL_RACK "rack of sandals" Dress, false true [30.0 34.0 12.0] 9.0 0.2 ["coats" "shoes"] {YUKI 0 4} goods::yuki::sandal_rack;
    DARUMA "wishing doll" Admire(0.3), true false [7.0 7.0 8.0] 4.0 0.4 ["keep"] {YUKI 0 3} goods::yuki::daruma;
    SNOW_CLOAK "straw snow-cloak" Dress, false false [21.0 45.0 9.0] 5.0 0.1 ["coatwall"] {YUKI 0 2} goods::yuki::snow_cloak;
    OFURO "cedar bath" Wash(1.1), false true [40.0 32.0 54.0] 140.0 0.6 ["bath"] {YUKI 1 4} goods::yuki::ofuro;
    // ---- the Deepworks ------------------------------------------------------
    LAMP_RACK "lamp rack" Light, false false [38.0 25.0 6.0] 30.0 0.3 ["walllamp"] {DEEP 0 3} goods::deep::lamp_rack;
    CANARY "caged canary" Tell(Fact::Air), true false [10.0 16.0 8.0] 7.0 0.5 ["pet"] {DEEP 0 3} goods::deep::canary;
    ORE_SCALES "ore scales" Weigh, false false [30.0 27.0 11.0] 50.0 0.4 ["weigh"] {DEEP 1 4} goods::deep::ore_scales;
    PRESSURE_STOVE "pressure stove" Cook(0.8), false true [29.0 58.0 25.0] 80.0 0.3 ["stove"] {DEEP 1 4} goods::deep::pressure_stove;
    PLUNGER "blast plunger" Latch, false true [26.0 22.0 18.0] 20.0 -0.1 ["curio"] {DEEP 0 2} goods::deep::plunger;
    LUNCH_PAILS "miners' lunch pails" Eat(0.5), false false [34.0 10.0 10.0] 5.0 0.1 ["kitchentop"] {DEEP 0 2} goods::deep::lunch_pails;
    GEAR_TABLE "gear-wheel table" Table, false true [31.0 24.0 31.0] 70.0 0.5 ["table" "top"] {DEEP 2 4} goods::deep::gear_table;
    PLATE_CHAIR "boiler-plate chair" Sit(0.5), false true [15.0 36.0 18.0] 14.0 0.1 ["seat"] {DEEP 0 3} goods::deep::plate_chair;
    BOX_BUNK "cupboard bunk" Sleep(0.6), false true [35.0 59.0 65.0] 26.0 0.1 ["bed"] {DEEP 0 2} goods::deep::box_bunk;
    CALLIOPE "calliope" Music(0.9), false true [40.0 51.0 22.0] 260.0 0.8 ["music"] {DEEP 2 4} goods::deep::calliope;
    ORRERY "orrery" Study(0.6), false true [40.0 29.0 28.0] 540.0 1.0 ["curio"] {DEEP 3 4} goods::deep::orrery;
    TELEGRAPH "telegraph" Phone, false false [25.0 10.0 10.0] 60.0 0.3 ["wire"] {DEEP 1 4} goods::deep::telegraph;
    RESPIRATOR "miner's respirator" Breathe, false false [9.0 19.0 10.0] 16.0 0.0 ["coatwall"] {DEEP 0 3} goods::deep::respirator;
    GAUGE_WALL "wall of gauges" Tell(Fact::Weather), false false [39.0 30.0 4.0] 70.0 0.5 ["wall"] {DEEP 1 4} goods::deep::gauge_wall;
    PASTY "crimped pasty" Eat(0.55), true false [12.0 4.0 8.0] 1.6 0.15 ["dish"] {DEEP 0 2} goods::deep::pasty;
    GIN_FLASK "flask of gin" Drink(0.15, -0.1, 0.8), true false [5.0 8.0 2.0] 4.0 0.1 ["strong"] {DEEP 0 3} goods::deep::gin_flask;
    MOUTH_ORGAN "mouth organ" Music(0.4), true false [9.0 2.0 2.0] 4.0 0.2 ["tune"] {DEEP 0 3} goods::deep::mouth_organ;
    CARBIDE_LAMP "carbide lamp" Light, true false [6.0 7.0 8.0] 6.0 0.2 ["lamp"] {DEEP 0 2} goods::deep::carbide_lamp;
    CLOCKWORK_BEETLE "clockwork beetle" Play(0.5), true false [8.0 6.0 10.0] 28.0 0.5 ["toy" "curiotop"] {DEEP 1 4} goods::deep::clockwork_beetle;
    GEODE "geode" Admire(0.6), true false [9.0 7.0 8.0] 34.0 0.8 ["keep" "curiotop"] {DEEP 1 4} goods::deep::geode;
    TROUGH_SINK "wash trough" Wash(0.4), false true [36.0 37.0 16.0] 14.0 -0.05 ["wash" "basins"] {DEEP 0 2} goods::deep::trough_sink;
    // ---- the Saltmarch ------------------------------------------------------
    HAMMOCK "hammock" Sleep(0.6), false true [26.0 42.0 69.0] 9.0 0.2 ["bed"] {SALT 0 2} goods::salt::hammock;
    SHIPS_WHEEL "ship's wheel" Play(0.3), false false [31.0 32.0 5.0] 40.0 0.5 ["wall"] {SALT 1 4} goods::salt::ships_wheel;
    CHART_TABLE "chart table" Study(0.5), false true [46.0 36.0 31.0] 140.0 0.6 ["desk" "plan"] {SALT 2 4} goods::salt::chart_table;
    RUM_CASK "rum cask on a cradle" Drink(0.3, -0.1, 0.8), false true [27.0 25.0 35.0] 32.0 0.3 ["cask"] {SALT 0 3} goods::salt::rum_cask;
    FISH_KETTLE "fish kettle" Cook(0.5), false false [25.0 13.0 11.0] 12.0 0.1 ["kitchentop"] {SALT 0 3} goods::salt::fish_kettle;
    SHIP_IN_BOTTLE "ship in a bottle" Admire(0.6), true false [19.0 9.0 7.0] 26.0 0.7 ["keep" "curiotop"] {SALT 1 4} goods::salt::ship_in_bottle;
    SEA_CHEST "sea chest" Store(8), false true [35.0 17.0 20.0] 20.0 0.3 ["store" "chest"] {SALT 0 4} goods::salt::sea_chest;
    FIGUREHEAD "figurehead" Admire(0.7), false true [25.0 45.0 28.0] 160.0 0.8 ["curio"] {SALT 2 4} goods::salt::figurehead;
    DIVING_HELMET "diving helmet" Breathe, false false [18.0 14.0 17.0] 70.0 0.5 ["curiotop"] {SALT 2 4} goods::salt::diving_helmet;
    DRIFTWOOD_CHAIR "driftwood chair" Sit(0.5), false true [18.0 38.0 20.0] 4.0 0.15 ["seat"] {SALT 0 2} goods::salt::driftwood_chair;
    LOBSTER_POT "lobster pot" Store(3), false true [26.0 17.0 16.0] 5.0 0.05 ["supplies"] {SALT 0 2} goods::salt::lobster_pot;
    BAROMETER "barometer" Tell(Fact::Weather), false false [13.0 33.0 3.0] 44.0 0.5 ["clock" "wall"] {SALT 1 4} goods::salt::barometer;
    SEXTANT "sextant" Tell(Fact::Way), true false [15.0 3.0 9.0] 90.0 0.6 ["desktop"] {SALT 2 4} goods::salt::sextant;
    OILSKINS "oilskins on a rail" Dress, false false [33.0 44.0 12.0] 12.0 0.1 ["coatwall"] {SALT 0 2} goods::salt::oilskins;
    CHOWDER "bowl of chowder" Eat(0.6), true false [11.0 6.0 9.0] 2.0 0.2 ["dish"] {SALT 0 2} goods::salt::chowder;
    OYSTERS "dozen oysters" Eat(0.4), true false [12.0 4.0 12.0] 9.0 0.4 ["dish"] {SALT 1 4} goods::salt::oysters;
    HARDTACK "ship's biscuit" Eat(0.25), true false [10.0 4.0 8.0] 0.4 -0.1 ["bread"] {SALT 0 1} goods::salt::hardtack;
    GROG "mug of grog" Drink(0.35, -0.05, 0.5), true false [7.0 5.0 5.0] 1.2 0.1 ["strong"] {SALT 0 2} goods::salt::grog;
    SQUEEZEBOX "squeezebox" Music(0.7), true false [11.0 7.0 7.0] 30.0 0.4 ["tune"] {SALT 0 3} goods::salt::squeezebox;
    SCRIMSHAW "scrimshaw tooth" Admire(0.4), true false [5.0 10.0 4.0] 40.0 0.6 ["keep"] {SALT 1 4} goods::salt::scrimshaw;
    CONCH "conch" Ring, true false [14.0 6.0 8.0] 3.0 0.4 ["keep"] {SALT 0 4} goods::salt::conch;
    PORT_LAMPS "port and starboard lamps" Light, false false [26.0 13.0 7.0] 30.0 0.4 ["walllamp"] {SALT 1 4} goods::salt::port_lamps;
    SPRAT_RACK "rack of drying sprats" Eat(0.3), false false [30.0 30.0 7.0] 3.0 0.0 ["hangfood"] {SALT 0 2} goods::salt::sprat_rack;
    // ---- Ossuun -------------------------------------------------------------
    DIVAN "divan" Sit(1.0), false true [53.0 24.0 23.0] 150.0 0.7 ["easy" "couch"] {OSSU 2 4} goods::ossu::divan;
    CLAY_BENCH "clay bench" Sit(0.4), false true [47.0 17.0 19.0] 5.0 0.1 ["easy" "couch"] {OSSU 0 1} goods::ossu::clay_bench;
    CENSER "censer" Scent(0.5), false false [10.0 24.0 12.0] 36.0 0.6 ["votive"] {OSSU 1 4} goods::ossu::censer;
    WATER_CLOCK "water clock" Tell(Fact::Hour), false true [28.0 36.0 17.0] 160.0 0.8 ["tallclock" "curio"] {OSSU 2 4} goods::ossu::water_clock;
    ASTROLABE "astrolabe" Tell(Fact::Way), true false [9.0 14.0 4.0] 130.0 0.8 ["desktop" "curiotop"] {OSSU 2 4} goods::ossu::astrolabe;
    COOLING_JARS "clay cooling jars" Drink(0.5, 0.0, 0.0), false true [34.0 28.0 15.0] 12.0 0.3 ["cooler" "craft"] {OSSU 0 3} goods::ossu::cooling_jars;
    BONE_GAME "bone game board" Play(0.6), true false [22.0 7.0 19.0] 26.0 0.5 ["game"] {OSSU 0 4} goods::ossu::bone_game;
    HOOKAH "water pipe" Smoke(0.7), false true [18.0 29.0 16.0] 48.0 0.6 ["pipe"] {OSSU 1 4} goods::ossu::hookah;
    TRAY_TABLE "folding tray table" Table, false true [26.0 16.0 26.0] 38.0 0.5 ["kneel" "table" "top"] {OSSU 0 4} goods::ossu::brass_tray;
    LION_BED "lion bed" Sleep(0.95), false true [35.0 29.0 65.0] 260.0 0.8 ["bed"] {OSSU 2 4} goods::ossu::lion_bed;
    REED_BED "reed bed" Sleep(0.4), false true [38.0 10.0 60.0] 4.0 0.0 ["bed"] {OSSU 0 1} goods::ossu::reed_bed;
    SCARAB "glazed scarab" Admire(0.3), true false [6.0 2.0 8.0] 14.0 0.5 ["keep"] {OSSU 0 4} goods::ossu::scarab;
    PUNKAH "swinging reed fan" Cool(0.3), false false [45.0 26.0 3.0] 24.0 0.3 ["fan"] {OSSU 1 4} goods::ossu::punkah;
    OUD "oud" Music(0.8), true false [12.0 27.0 9.0] 70.0 0.6 ["tune"] {OSSU 1 4} goods::ossu::oud;
    MINT_TEA "glass of mint tea" Drink(0.45, 0.3, 0.0), true false [4.0 8.0 3.0] 2.0 0.4 ["drink"] {OSSU 0 4} goods::ossu::mint_tea;
    DATES "dish of dates" Eat(0.35), true false [8.0 4.0 8.0] 2.0 0.3 ["fruit" "sweet"] {OSSU 0 4} goods::ossu::dates;
    FLATBREAD "stack of flatbread" Eat(0.4), true false [11.0 4.0 10.0] 0.8 0.15 ["bread"] {OSSU 0 3} goods::ossu::flatbread;
    CANOPIC "canopic jars" Dread(0.2), false false [30.0 17.0 10.0] 120.0 0.5 ["curiotop" "holy"] {OSSU 2 4} goods::ossu::canopic;
    WALL_FOUNTAIN "wall fountain" Wash(0.5), false true [45.0 70.0 21.0] 420.0 1.0 ["wash" "curio"] {OSSU 3 4} goods::ossu::wall_fountain;
    PAPYRUS "papyrus scroll" Read(0.5), true false [12.0 5.0 7.0] 16.0 0.4 ["read"] {OSSU 1 4} goods::ossu::papyrus;
    KOHL "kohl and palette" Groom(0.3), true false [12.0 6.0 4.0] 12.0 0.4 ["toilet"] {OSSU 1 4} goods::ossu::kohl;
    SUN_DISC "sun disc" Pray(0.4), false false [32.0 27.0 3.0] 60.0 0.7 ["holywall" "wall"] {OSSU 0 4} goods::ossu::sun_disc;
    BRONZE_MIRROR "bronze hand mirror" Groom(0.4), true false [7.0 1.3 13.0] 30.0 0.5 ["toilet"] {OSSU 1 4} goods::ossu::bronze_mirror;
    BAKLAVA "tray of baklava" Eat(0.4), true false [12.0 3.0 9.0] 8.0 0.6 ["sweet"] {OSSU 2 4} goods::ossu::baklava;
    // ---- nobody remembers buying these --------------------------------------
    WARM_LAMP "lamp with a warm shade" Dread(0.35), false false [13.0 20.0 13.0] 30.0 0.2 ["odd" "lamp"] {ALL 0 4} goods::odd::warm_lamp;
    PULSE_CLOCK "clock with a pulse" Dread(0.4), false false [18.0 17.0 3.0] 30.0 0.2 ["odd" "clock"] {ALL 0 4} goods::odd::pulse_clock;
    JOINTED_CHAIR "chair with too many joints" Dread(0.5), false true [19.0 38.0 21.0] 20.0 -0.2 ["odd" "seat"] {CHAIRED 0 4} goods::odd::jointed_chair;
    HUMMING_RADIO "radio that hums" Dread(0.45), false false [15.0 20.0 7.0] 24.0 0.0 ["odd" "tune" "gadget"] {TOWNS 0 4} goods::odd::humming_radio;
    SOFT_BOOK "book in a soft cover" Dread(0.4), true false [8.0 3.0 8.0] 9.0 0.1 ["odd" "read"] {ALL 0 4} goods::odd::soft_book;
    LISTENING_PICTURE "picture that listens" Dread(0.35), false false [22.0 18.0 3.0] 30.0 0.3 ["odd" "wall"] {ALL 0 4} goods::odd::listening_picture;
    AMBER_TAP "tap that drips amber" Dread(0.45), false true [20.0 61.0 17.0] 26.0 -0.1 ["odd" "wash"] {ALL 0 4} goods::odd::amber_tap;
    TOOTHED_DOLL "doll with real teeth" Dread(0.5), true false [9.0 13.0 13.0] 12.0 -0.1 ["odd" "toy"] {ALL 0 4} goods::odd::toothed_doll;
    RIB_BASKET "basket of ribs" Dread(0.3), false false [14.0 11.0 11.0] 6.0 0.0 ["odd" "work"] {ALL 0 4} goods::odd::rib_basket;
    BREATHING_WARDROBE "wardrobe that breathes" Dread(0.6), false true [34.0 59.0 20.0] 46.0 0.0 ["odd" "store"] {ALL 0 4} goods::odd::breathing_wardrobe;
    GROWING_RUG "rug that grows" Dread(0.3), false false [61.0 1.1 36.0] 20.0 0.1 ["odd" "rug"] {ALL 0 4} goods::odd::growing_rug;
    SPINE_STAND "coat stand with a spine" Dread(0.4), false true [23.0 55.0 19.0] 14.0 0.0 ["odd" "coats"] {ALL 0 4} goods::odd::spine_stand;
    WATCHING_MIRROR "mirror that looks back" Dread(0.55), false false [18.0 32.0 3.0] 30.0 0.2 ["odd" "mirror"] {ALL 0 4} goods::odd::watching_mirror;
    VEINED_KETTLE "kettle with a heartbeat" Dread(0.4), true false [17.0 11.0 11.0] 9.0 0.0 ["odd" "kitchentop"] {ALL 0 4} goods::odd::veined_kettle;
    HAND_HOOKS "coat hooks like hands" Dread(0.45), false false [34.0 6.0 14.0] 12.0 0.0 ["odd" "coatwall"] {ALL 0 4} goods::odd::hand_hooks;
    SAC_LIGHT "light with something in it" Dread(0.5), false false [10.0 24.0 10.0] 16.0 0.1 ["odd" "hang"] {ALL 0 4} goods::odd::sac_light;
    // ---- where nobody lives (no room asks for any of these)
    STAR_NEST "nest of black glass" Store(1), false true [36.0 10.0 28.0] 60.0 0.7 ["fallen"] {ALL 0 4} goods::found::star_nest;
    STAR_POD "husk that fell with the star" Store(3), false true [20.0 19.0 20.0] 90.0 0.6 ["fallen"] {ALL 0 4} goods::found::star_pod;
    BIER "bier of black stone" Store(1), false true [47.0 25.0 18.0] 300.0 0.8 ["elder"] {ALL 0 4} goods::found::bier;
    GOAD_RAIL "rail of goads" Store(5), false true [42.0 44.0 10.0] 30.0 -0.5 ["works"] {HUSK 0 4} goods::found::goad_rail;
    STRONGBOX "strongbox" Store(6), false true [34.0 15.0 18.0] 40.0 0.0 ["buried"] {ALL 0 4} goods::found::strongbox;
    // ---- what is written on (`life/pen.rs` says what)
    HOURS_CARD "card with the hours" Read(0.05), false false [10.0 13.0 1.0] 0.5 0.05 ["onwall"] {ALL 0 4} goods::paper::hours_card;
    PINNED_NOTE "note on a nail" Read(0.1), true false [7.0 8.0 1.0] 0.1 0.0 ["onwall"] {ALL 0 4} goods::paper::pinned_note;
    BILL "bill on the wall" Read(0.1), true false [18.0 24.0 1.0] 0.1 0.05 ["onwall"] {ALL 0 4} goods::paper::bill;
    SCRAWL "writing on the wall" Read(0.05), false false [40.0 13.0 0.4] 0.0 -0.05 ["onwall"] {ALL 0 4} goods::paper::scrawl;
    PLAQUE "inscription" Read(0.2), false false [26.0 17.0 2.0] 30.0 0.3 ["onwall"] {ALL 0 4} goods::paper::plaque;
    WATCH_ORDERS "orders of the watch" Read(0.15), false false [21.0 26.0 2.0] 3.0 0.05 ["orders" "onwall"] {ALL 0 4} goods::paper::orders;
    SHIP_PAPERS "ship's papers" Read(0.4), true false [10.0 2.0 11.0] 3.0 0.05 ["shippapers"] {ALL 0 4} goods::paper::ship_papers;
    LEDGER "ledger" Read(0.2), true false [11.0 3.0 13.0] 5.0 0.05 ["ledger"] {ALL 0 4} goods::paper::ledger;
    RECIPE_CARD "recipe on a card" Read(0.3), true false [7.0 0.5 5.0] 0.4 0.05 ["recipe"] {ALL 0 4} goods::paper::recipe_card;
    CRAYON "child's drawing" Read(0.3), true false [11.0 1.1 9.0] 0.1 0.2 ["drawing"] {ALL 0 4} goods::paper::crayon;
    NOTEBOOK "explorer's notebook" Read(0.8), true false [6.4 2.5 8.7] 9.0 0.15 ["notebook"] {ALL 0 4} goods::paper::notebook;
    SKETCH_MAP "map drawn by hand" Read(0.5), true false [11.5 0.7 10.0] 4.0 0.15 ["sketch"] {ALL 0 4} goods::paper::sketch_map;
    // ---- by the door of a shop -----------------------------------------------
    DOOR_BOARD "board by the door" Read(0.05), false false [15.0 17.0 2.0] 2.0 0.1 ["doorboard"] {ALL 0 4} goods::small::door_board;
    // ---- with a place in it for somebody's head (`world/berths.rs` says where) --------------
    HEAD_SHELF "head rack" Store(6), false true [71.2 74.6 21.2] 90.0 -0.3 ["headrack"] {MODERN 0 4} super::rigs::shelves::rack::frame;
    WAKING_FRAME "waking frame" Study(0.5), false true [71.0 74.0 24.0] 900.0 -0.1 ["waking"] {MODERN 0 4} goods::heads::waking_frame;
    HEAD_CRADLE "attended terminal" Study(0.6), false true [45.6 65.5 31.4] 420.0 0.0 ["attended"] {MODERN 0 4} super::rigs::shelves::terminal::frame;
    HEAD_LAMP "attended light" Light, false false [27.2 114.9 25.4] 160.0 0.1 ["street"] {MODERN 0 4} super::rigs::street::head_lamp;
    HEAD_KIOSK "question post" Read(0.1), false true [30.6 84.3 27.1] 260.0 0.1 ["street"] {MODERN 0 4} super::rigs::street::head_kiosk;
    HEAD_SIGNAL "attended signal" Light, false false [61.7 86.3 16.5] 240.0 0.0 ["street"] {MODERN 0 4} super::rigs::street::head_signal;
    HEAD_BELL "glass bell on a stand" Admire(0.5), false true [23.7 57.5 24.1] 340.0 0.3 ["underglass"] {ALL 3 4} super::rigs::parlour::head_bell;
    HEAD_TILL "attended till" Weigh, false true [35.5 53.0 30.3] 300.0 0.0 ["attendedtill"] {MODERN 0 4} super::rigs::parlour::head_till;
    DOOR_NICHE "answering box" Ring, false false [25.3 28.5 19.8] 120.0 0.0 ["answering"] {MODERN 0 4} super::rigs::parlour::door_niche;
    FORTUNE_BOX "fortune box" Play(0.6), false true [28.4 72.4 28.4] 180.0 0.4 ["fortune"] {TOWNS 1 4} super::rigs::parlour::fortune_box;
    // ---- where androids are made and mended ---------------------------------------------------
    ASSEMBLY_BENCH "assembly bench" Bench(ST_WORKBENCH), false true [66.0 68.0 40.0] 1400.0 0.0 ["fitbench"] {MODERN 0 4} goods::fitter::assembly_bench;
    ARM_RACK "rack of arms" Store(6), false true [66.0 72.0 17.0] 120.0 -0.2 ["partrack"] {MODERN 0 4} goods::fitter::arm_rack;
    LEG_RACK "rack of legs" Store(6), false true [66.0 69.0 21.0] 120.0 -0.2 ["partrack"] {MODERN 0 4} goods::fitter::leg_rack;
    TRUNK_RAIL "rail of bodies" Store(4), false true [88.0 77.0 25.0] 160.0 -0.4 ["trunkrail"] {MODERN 0 4} goods::fitter::trunk_rail;
    STRAPPED_RIG "sack-truck with straps" Latch, false true [28.0 60.0 36.0] 60.0 -0.4 ["rig"] {MODERN 0 4} goods::fitter::strapped_rig;
    CHARGING_POST "charging post" Tool, false true [26.0 82.0 26.0] 380.0 0.0 ["charger"] {MODERN 0 4} goods::fitter::charging_post;
    PLINTH "showroom plinth" Tool, false true [40.0 32.0 38.0] 90.0 0.3 ["plinth"] {MODERN 0 4} goods::fitter::plinth;
    CONVEYOR "conveyor" Tool, false true [100.0 28.0 29.0] 260.0 -0.3 ["belt"] {MODERN 0 4} goods::fitter::conveyor;
    CLIMBING_BELT "climbing belt" Tool, false true [106.0 62.0 34.0] 320.0 -0.3 ["belt"] {MODERN 0 4} goods::fitter::climbing_belt;
    CRUSHER "crusher" Bin, false true [85.0 79.0 71.0] 2600.0 -0.8 ["crusher"] {MODERN 0 4} goods::fitter::crusher;
    GANTRY "gantry" Tool, false false [148.0 122.0 34.0] 1200.0 -0.1 ["gantry"] {MODERN 0 4} goods::fitter::gantry;
    PAINT_BOOTH "paint booth" Tool, false true [72.0 89.0 48.0] 700.0 0.0 ["paintbooth"] {MODERN 0 4} goods::fitter::paint_booth;
    DIAGNOSTIC_FRAME "diagnostic frame" Study(0.5), false true [57.0 90.0 38.0] 1100.0 0.1 ["diagnostic"] {MODERN 0 4} goods::fitter::diagnostic_frame;
    TOOL_TROLLEY "tool trolley" Store(4), false true [30.0 34.0 20.0] 60.0 0.0 ["fitkit"] {MODERN 0 4} goods::fitter::tool_trolley;
    PARTS_CABINET "cabinet of small parts" Store(8), false true [46.0 66.0 22.0] 110.0 0.1 ["fitkit" "cabinet"] {MODERN 0 4} goods::fitter::parts_cabinet;
    OIL_PUMP "drum of oil with a pump" Chore(Skill::Craft), false true [24.0 44.0 26.0] 40.0 -0.2 ["fitkit"] {MODERN 0 4} goods::fitter::oil_pump;
    CELL_RACK "rack of cells" Tool, false true [42.0 70.0 15.0] 260.0 0.0 ["fitkit" "cells"] {MODERN 0 4} goods::fitter::cell_rack;
    WANTED_BOARD "wanted-parts board" Read(0.15), false true [46.0 66.0 10.0] 12.0 0.0 ["wanted"] {MODERN 0 4} goods::fitter::wanted_board;
    PART_SCALE "platform scale" Weigh, false true [33.0 57.0 32.0] 70.0 0.0 ["partscale"] {MODERN 0 4} goods::fitter::part_scale;
    MELTER "melting furnace" Warm(1.2), false true [46.0 111.0 56.0] 600.0 -0.2 ["melter"] {MODERN 0 4} goods::fitter::melter;
    PACKING_CASE "case for sending somebody in" Store(2), false true [38.0 85.0 30.0] 30.0 -0.1 ["packing"] {MODERN 0 4} goods::fitter::packing_case;
    // ---- and what is left of them -------------------------------------------------------------
    PART_HEAP "heap of arms and legs" Bin, false true [66.0 34.0 62.0] 20.0 -0.7 ["partheap"] {MODERN 0 4} goods::limbs::part_heap;
    HEAD_HEAP "heap of heads" Dread(0.5), false true [65.9 30.4 58.3] 30.0 -0.9 ["partheap"] {MODERN 0 4} super::rigs::shelves::heap::frame;
    PART_BIN "bin of parts" Store(6), false true [36.0 40.0 27.0] 18.0 -0.4 ["partbin"] {MODERN 0 4} goods::limbs::part_bin;
    SCRAP_BALE "pressed bale" Dread(0.25), false true [28.0 23.0 23.0] 9.0 -0.5 ["bale"] {MODERN 0 4} goods::limbs::scrap_bale;
    PART_BLANKET "cloth with parts laid out on it" Bin, false false [54.0 6.0 40.0] 6.0 -0.2 ["partcloth"] {MODERN 0 2} goods::limbs::part_blanket;
    HUNG_TRUNK "body on a hook" Dread(0.15), false false [16.0 40.0 12.0] 40.0 -0.4 ["hungparts"] {MODERN 0 4} goods::limbs::hung_trunk;
    HUNG_LIMBS "limbs on a bar" Dread(0.15), false false [47.0 48.0 12.0] 40.0 -0.4 ["hungparts"] {MODERN 0 4} goods::limbs::hung_limbs;
    LIMB_STAND "arm on a stand" Admire(0.4), false true [17.0 56.0 17.0] 140.0 0.4 ["limbstand"] {MODERN 1 4} goods::limbs::limb_stand;
    OPEN_HAND "hand with its back off" Study(0.3), true false [14.0 5.0 9.0] 16.0 0.0 ["fittop"] {MODERN 0 4} goods::limbs::open_hand;
    EYE_TRAY "tray of eyes" Admire(0.25), true false [15.0 4.0 10.0] 24.0 0.2 ["fittop"] {MODERN 0 4} goods::limbs::eye_tray;
    SOLDER_IRON "soldering iron" Tool, true false [12.0 12.0 9.0] 9.0 0.0 ["fittop"] {MODERN 0 4} goods::limbs::solder_iron;
    SHOWPIECE "android hung up in its parts" Admire(0.5), false true [41.0 96.0 34.0] 620.0 0.3 ["showpiece"] {MODERN 0 4} goods::fitter::showpiece;
    HAND_BOARD "hands to choose from" Admire(0.3), false false [47.0 34.0 6.0] 90.0 0.1 ["fitwall"] {MODERN 0 4} goods::limbs::hand_board;
    FACE_BOARD "faces to choose from" Admire(0.4), false false [58.0 34.0 5.0] 130.0 0.1 ["fitwall"] {MODERN 0 4} goods::limbs::face_board;
    WALL_CHART "chart of what is in one" Study(0.25), false false [32.0 44.0 2.0] 14.0 0.1 ["fitwall"] {MODERN 0 4} goods::limbs::wall_chart;
    // ---- the machines of the yard: they have joints, and somebody runs them (`world::rigs`) ---
    SPREAD "disassembly frame" Tool, false true [121.0 204.0 100.0] 4200.0 -0.9 ["mill"] {MODERN 0 4} super::rigs::spread::frame;
    WEIGH_CRADLE "weighing cradle" Tool, false true [102.0 142.0 84.0] 3200.0 -0.5 ["mill"] {MODERN 0 4} super::rigs::weigh::frame;
    HANGER "hanging frame loader" Tool, false true [108.0 183.0 115.0] 3800.0 -0.8 ["mill"] {MODERN 0 4} super::rigs::hanger::frame;
    VALET "stripping station" Tool, false true [114.0 149.0 107.0] 2600.0 -0.7 ["mill"] {MODERN 0 4} super::rigs::valet::frame;
    HOSE_CAGE "washing cage" Tool, false true [108.0 154.0 116.0] 2200.0 -0.7 ["mill"] {MODERN 0 4} super::rigs::hose::frame;
    ASSAYER "assaying carousel" Tool, false true [221.0 193.0 229.0] 7800.0 -0.7 ["mill"] {MODERN 0 4} super::rigs::assayer::frame;
    PICKER "picking belt" Tool, false true [199.0 114.0 90.0] 4200.0 -0.7 ["mill"] {MODERN 0 4} super::rigs::picker::frame;
    CROWN_LIFT "head lifter" Tool, false true [102.0 163.0 92.0] 4600.0 -1.0 ["mill"] {MODERN 0 4} super::rigs::crown::frame;
    WINDER "winding engine" Tool, false true [112.0 132.0 100.0] 3000.0 -0.9 ["mill"] {MODERN 0 4} super::rigs::winder::frame;
    STITCHER "stitching bench" Tool, false true [160.0 144.0 110.0] 6800.0 -1.0 ["mill"] {MODERN 0 4} super::rigs::stitcher::frame;
    CHOIR "head silo" Tool, false true [141.0 208.0 131.0] 5200.0 -0.8 ["mill"] {MODERN 0 4} super::rigs::choir::frame;
    LIBRARY "limb stacker" Tool, false true [178.0 207.0 76.0] 4400.0 -0.8 ["mill"] {MODERN 0 4} super::rigs::library::frame;
    THROAT "chain elevator" Tool, false true [76.0 261.0 76.0] 2800.0 -0.6 ["mill"] {MODERN 0 4} super::rigs::throat::frame;
    JAW "jaw crusher" Tool, false true [132.0 196.0 134.0] 5200.0 -1.0 ["mill"] {MODERN 0 4} super::rigs::jaw::frame;
    TEETH "shredder" Tool, false true [134.0 152.0 121.0] 4800.0 -1.0 ["mill"] {MODERN 0 4} super::rigs::teeth::frame;
    SEPARATOR "separating drum" Tool, false true [186.0 143.0 104.0] 3800.0 -0.7 ["mill"] {MODERN 0 4} super::rigs::separator::frame;
    BOX_PRESS "compactor" Tool, false true [178.0 177.0 136.0] 6400.0 -1.0 ["mill"] {MODERN 0 4} super::rigs::compactor::frame;
    HAMMER "drop forge" Tool, false true [147.0 210.0 116.0] 6000.0 -1.0 ["mill"] {MODERN 0 4} super::rigs::hammer::frame;
    STACKER "bale stacker" Tool, false true [148.0 175.0 135.0] 3600.0 -0.6 ["mill"] {MODERN 0 4} super::rigs::stacker::frame;
    MAGNET "claw crane" Tool, false false [203.0 221.0 114.0] 4200.0 -0.7 ["mill"] {MODERN 0 4} super::rigs::grab::frame;
    CRUCIBLE "tilting crucible" Tool, false true [174.0 209.0 176.0] 9000.0 -0.9 ["mill"] {MODERN 0 4} super::rigs::crucible::frame;
    LADLE "ladle crane" Tool, false false [319.0 224.0 118.0] 7000.0 -0.8 ["mill"] {MODERN 0 4} super::rigs::ladle::frame;
    CASTER "casting wheel" Tool, false true [176.0 101.0 180.0] 4600.0 -0.7 ["mill"] {MODERN 0 4} super::rigs::caster::frame;
    QUENCH "quenching tank" Tool, false true [139.0 135.0 107.0] 2400.0 -0.7 ["mill"] {MODERN 0 4} super::rigs::quench::frame;
    SUMP "sump" Tool, false true [208.0 172.0 103.0] 0.0 -1.0 ["mill"] {MODERN 0 4} super::rigs::sump::frame;
    RAIL_FORK "rail points" Tool, false false [70.0 36.0 60.0] 900.0 -0.3 ["mill"] {MODERN 0 4} super::rigs::points::frame;
    BELT_LINE "moving belt" Tool, false true [96.0 34.0 40.0] 420.0 -0.3 ["mill"] {MODERN 0 4} super::rigs::belts::frame;
    CONSOLE "control desk" Tool, false true [109.0 68.0 52.0] 2600.0 -0.2 ["mill"] {MODERN 0 4} super::rigs::desk::frame;
    STOP_POST "emergency stop" Tool, false true [16.0 46.0 14.0] 60.0 -0.2 ["mill"] {MODERN 0 4} super::rigs::desk::stop;
    TWINNER "duplicating cradle" Tool, false true [148.0 116.0 97.0] 12000.0 -0.6 ["headwork"] {MODERN 0 4} super::rigs::twinner::frame;
    READER "reading chair" Tool, false true [83.0 111.0 85.0] 6400.0 -0.7 ["headwork"] {MODERN 0 4} super::rigs::reader::frame;
    BLANKER "blanking hood" Tool, false true [79.8 107.8 76.7] 5200.0 -0.9 ["headwork"] {MODERN 0 4} super::rigs::blanker::frame;
    SPLICER "splicing frame" Tool, false true [125.0 105.9 90.4] 9600.0 -0.9 ["headwork"] {MODERN 0 4} super::rigs::splicer::frame;
    NECK_YOKE "suspension yoke" Tool, false false [28.0 62.0 30.0] 260.0 -0.7 ["mill"] {MODERN 0 4} super::rigs::yoke::frame;
    WAIT_MARK "waiting mark" Tool, false false [24.0 3.2 30.0] 20.0 -0.2 ["mill"] {MODERN 0 4} super::rigs::front::mark;
    HATCH "receiving hatch" Tool, false true [58.8 86.5 41.8] 900.0 -0.6 ["mill"] {MODERN 0 4} super::rigs::front::hatch;
}

impl Def {
    pub fn build(&self) -> Build {
        self.build
    }
}
/// What somebody draws who is not in the table, or not yet: whatever stands still in it, and each loose part about its own point.
pub fn built(by: Build, culture: u8, tier: u8, seed: u32, fill: f32) -> (Vec<Quad>, Vec<(Part, Vec<Quad>)>) {
    let mut m = M::fresh(culture, tier, seed);
    let s = m.s.clone();
    by(&mut m, &s, fill);
    let (q, parts) = m.finish(true);
    let still = q.iter().enumerate().filter(|(i, _)| !parts.iter().any(|p| (p.lo..p.hi).contains(&(*i as u32)))).map(|q| *q.1).collect();
    (still, apart(&q, &parts))
}
/// Whatever anybody draws with the same hands, and nothing of it moves: rails, and the like.
pub(crate) fn drawn(culture: u8, tier: u8, seed: u32, f: impl FnOnce(&mut M, &Look)) -> Vec<Quad> {
    let mut m = M::fresh(culture, tier, seed);
    let s = m.s.clone();
    f(&mut m, &s);
    m.finish(false).0
}
/// Every loose part by itself, about its own point, and without the parts that ride on it.
fn apart(q: &[Quad], parts: &[Part]) -> Vec<(Part, Vec<Quad>)> {
    let mine = |i: usize, k: u32| !parts.iter().any(|o| o.on == Some(i as u16) && (o.lo..o.hi).contains(&k));
    parts.iter().enumerate().map(|(i, p)| (*p, (p.lo..p.hi).filter(|k| mine(i, *k)).map(|k| { let x = &q[k as usize]; Quad { p: x.p.map(|v| v - p.at), ..*x } }).collect())).collect()
}

fn piece(kind: u16, culture: u8, tier: u8, seed: u32, fill: f32) -> (Vec<Quad>, Vec<Part>) {
    if fill <= AWAY {
        return (vec![], vec![]);
    }
    let d = &DEFS[kind as usize];
    let mut m = M::fresh(culture, tier, seed);
    let s = m.s.clone();
    (d.build)(&mut m, &s, fill);
    m.finish(!d.carry && (d.solid || d.size[1] < 2.0))
}

/// Build a prop's quads in texels around its own origin.
pub fn model(kind: u16, culture: u8, tier: u8, seed: u32, fill: f32) -> Vec<Quad> {
    piece(kind, culture, tier, seed, fill).0
}
/// The same without whatever moves: what is built into the ground it stands on.
pub fn still(kind: u16, culture: u8, tier: u8, seed: u32, fill: f32) -> Vec<Quad> {
    let (mut q, parts) = piece(kind, culture, tier, seed, fill);
    if !parts.is_empty() {
        let mut i = 0;
        q.retain(|_| { i += 1; !parts.iter().any(|p| (p.lo..p.hi).contains(&(i - 1))) });
    }
    q
}
/// And whatever moves, each part about its own point, and without the parts that ride on it.
pub fn quick(kind: u16, culture: u8, tier: u8, seed: u32, fill: f32) -> Vec<(Part, Vec<Quad>)> {
    let (q, parts) = piece(kind, culture, tier, seed, fill);
    apart(&q, &parts)
}
/// As it looks in a picture: drops, sparks, steam and bubbles are left out.
pub fn posed(kind: u16, culture: u8, tier: u8, seed: u32, fill: f32) -> Vec<Quad> {
    let (mut q, parts) = piece(kind, culture, tier, seed, fill);
    let brief = |p: &Part| matches!(p.how, Motion::Rise { .. } | Motion::Fall { .. }) || matches!(p.how, Motion::Flicker { on } if on < 0.5);
    let mut i = 0;
    q.retain(|_| { i += 1; !parts.iter().any(|p| brief(p) && (p.lo..p.hi).contains(&(i - 1))) });
    q
}
/// From how far off one would miss the parts of it that move, metres. Of steam and drops, only
/// from close by.
pub fn moves_until(kind: u16) -> f32 {
    static C: std::sync::OnceLock<Vec<std::sync::OnceLock<f32>>> = std::sync::OnceLock::new();
    *C.get_or_init(|| (0..COUNT_P).map(|_| Default::default()).collect())[kind as usize].get_or_init(|| {
        let d = &DEFS[kind as usize];
        let of = d.who.trailing_zeros() as u8;
        let big = (d.tier.0..=d.tier.1).flat_map(|t| quick(kind, of, t, 7, 1.0)).filter(|(p, _)| !matches!(p.how, Motion::Rise { .. } | Motion::Fall { .. } | Motion::Flicker { .. })).flat_map(|(p, q)| q.into_iter().flat_map(move |q| q.p.map(|v| (v + p.at).abs().max_element()))).fold(0.0, f32::max) / 32.0;
        if big <= 0.0 { 13.0 } else { (16.0 + 34.0 * big).min(130.0) }
    })
}
/// Has it any such parts, lit or out, for anybody?
pub fn lively(kind: u16) -> bool {
    static C: std::sync::OnceLock<Vec<std::sync::atomic::AtomicU8>> = std::sync::OnceLock::new();
    use std::sync::atomic::Ordering::Relaxed;
    let c = &C.get_or_init(|| (0..COUNT_P).map(|_| Default::default()).collect())[kind as usize];
    if c.load(Relaxed) == 0 {
        let d = &DEFS[kind as usize];
        let of = d.who.trailing_zeros() as u8;
        let any = (d.tier.0..=d.tier.1).any(|t| [0.0, 1.0].iter().any(|f| !piece(kind, of, t, 3, *f).1.is_empty()));
        c.store(1 + any as u8, Relaxed);
    }
    c.load(Relaxed) == 2
}

/// Would people of this sort, with this sort of purse, have one?
pub fn fits(kind: u16, culture: u8, tier: u8) -> bool {
    let d = &DEFS[kind as usize];
    d.who >> culture & 1 == 1 && (d.tier.0..=d.tier.1).contains(&tier)
}
/// Everything a room may ask for by a word.
pub fn known_as(tag: &str) -> &'static [u16] {
    type Index = rustc_hash::FxHashMap<&'static str, Vec<u16>>;
    static C: std::sync::OnceLock<Index> = std::sync::OnceLock::new();
    let c = C.get_or_init(|| {
        let mut m = Index::default();
        for (k, d) in DEFS.iter().enumerate() {
            for t in d.tags {
                m.entry(t).or_default().push(k as u16);
            }
        }
        m
    });
    c.get(tag).map_or(&[], |v| v.as_slice())
}
/// Something of that sort that these people would have, and that is not among those `used`.
/// What only they have, and only people as rich as they are, comes first to hand.
pub fn choose(tag: &str, culture: u8, tier: u8, used: &[u16], r: &mut Rng, ok: &dyn Fn(u16) -> bool) -> Option<u16> {
    let mut v: Vec<u16> = known_as(tag).iter().copied().filter(|k| fits(*k, culture, tier) && !used.contains(k) && ok(*k)).collect();
    // now and then, and never for want of anything better, it is nothing that anybody chose
    let odd = |k: &u16| DEFS[*k as usize].tags.contains(&"odd");
    if tag != "odd" && v.iter().any(odd) {
        let strange = r.chance(0.0025);
        v.retain(|k| odd(k) == strange);
    }
    let w: Vec<f32> = v
        .iter()
        .map(|k| {
            let d = &DEFS[*k as usize];
            let own = match (d.who & who::ALL).count_ones() { 0..=2 => 3.0, 3..=5 => 1.7, _ => 1.0 };
            let sort = match d.tier.1 - d.tier.0 { 0 => 2.2, 1 | 2 => 1.5, _ => 1.0 };
            own * sort
        })
        .collect();
    (!v.is_empty()).then(|| v[r.weighted(&w)])
}

type Tops = std::sync::Mutex<rustc_hash::FxHashMap<(u16, u8, u8), Option<(f32, [f32; 4])>>>;
/// The flat top of something that has one: how high, and from where to where (x0 z0 x1 z1), in
/// metres round its own middle.
pub fn top(k: u16, culture: u8, tier: u8) -> Option<(f32, [f32; 4])> {
    static C: std::sync::OnceLock<Tops> = std::sync::OnceLock::new();
    if !DEFS[k as usize].tags.contains(&"top") {
        return None;
    }
    let c = C.get_or_init(Default::default);
    if let Some(t) = c.lock().expect("never poisoned").get(&(k, culture, tier)) {
        return *t;
    }
    // level by level: the highest that is most of it
    let mut levels: Vec<(f32, f32, [f32; 4])> = vec![];
    for q in still(k, culture, tier, 3, 1.0).iter().filter(|q| q.n.y > 0.98) {
        let (mut b, y) = ([f32::MAX, f32::MAX, f32::MIN, f32::MIN], q.p[0].y);
        for v in q.p {
            b = [b[0].min(v.x), b[1].min(v.z), b[2].max(v.x), b[3].max(v.z)];
        }
        let area = (b[2] - b[0]) * (b[3] - b[1]);
        match levels.iter_mut().find(|l| (l.0 - y).abs() < 0.45) {
            Some(l) => (l.0, l.1, l.2) = (l.0.max(y), l.1 + area, [l.2[0].min(b[0]), l.2[1].min(b[1]), l.2[2].max(b[2]), l.2[3].max(b[3])]),
            None => levels.push((y, area, b)),
        }
    }
    let s = DEFS[k as usize].size;
    let t = levels.into_iter().filter(|l| l.1 > s[0] * s[2] * 0.38 && l.0 < 46.0).max_by(|a, b| a.0.total_cmp(&b.0)).map(|l| (l.0 / 32.0, l.2.map(|v| v / 32.0)));
    c.lock().expect("never poisoned").insert((k, culture, tier), t);
    t
}

/// Workstation models: the block they stand in is their footprint.
pub fn station(b: Id, culture: u8, seed: u32) -> Vec<Quad> {
    let mut m = M::fresh(culture, 2, seed);
    let s = m.s.clone();
    match b {
        ST_WORKBENCH => { m.legs(30.0, 28.0, 22.0, 4.0); m.b(0.0, 22.0, 0.0, 32.0, 4.0, 30.0, "oak_planks"); m.b(-8.0, 26.0, 4.0, 10.0, 1.4, 3.0, "brushed"); m.b(6.0, 26.0, -4.0, 2.0, 1.6, 11.0, "dark_planks"); m.b(6.0, 26.0, -9.0, 6.0, 3.0, 3.0, "steel_dark"); m.b(12.0, 26.0, 8.0, 5.0, 5.0, 7.0, "steel_dark"); }
        ST_FORGE => { m.b(0.0, 0.0, 0.0, 32.0, 18.0, 30.0, "cobble"); for q in [-1.0, 1.0] { m.b(q * 13.6, 18.0, 0.0, 4.6, 7.0, 30.0, "cobble"); } m.b(0.0, 18.0, 13.0, 24.0, 12.0, 4.0, "cobble"); m.glow(0.0, 18.0, -1.0, 23.0, 3.0, 24.0, "ember", W); m.glow(0.0, 21.0, 2.0, 14.0, 9.0, 0.4, "fire", W); m.b(0.0, 30.0, 10.0, 26.0, 8.0, 12.0, "steel_dark"); m.b(0.0, 38.0, 11.0, 12.0, 26.0, 10.0, "cobble"); }
        ST_ANVIL => { m.b(0.0, 0.0, 0.0, 15.0, 12.0, 15.0, "oak_log"); m.b(0.0, 12.0, 0.0, 12.0, 3.0, 9.0, "steel_dark"); m.b(0.0, 15.0, 0.0, 6.0, 5.0, 6.0, "steel_dark"); m.b(0.0, 20.0, 0.0, 18.0, 6.0, 8.0, "steel_dark"); m.b(-12.0, 21.0, 0.0, 7.0, 4.0, 5.0, "steel_dark"); m.b(4.0, 26.0, 0.0, 2.0, 1.4, 12.0, "dark_planks"); m.b(4.0, 26.0, -5.0, 4.0, 4.0, 4.0, "brushed"); }
        ST_OVEN => { m.b(0.0, 0.0, 0.0, 32.0, 14.0, 31.0, "red_brick"); m.b(0.0, 14.0, 1.0, 30.0, 18.0, 28.0, "red_brick"); m.b(0.0, 32.0, 1.0, 22.0, 6.0, 20.0, "red_brick"); m.b(0.0, 15.0, -13.4, 16.0, 12.0, 0.8, "steel_dark"); m.glow(0.0, 16.0, -13.9, 12.0, 7.0, 0.4, "ember", W); m.b(8.0, 38.0, 6.0, 8.0, 24.0, 8.0, "red_brick"); m.b(-9.0, 14.0, -14.6, 9.0, 4.0, 4.0, "crust"); }
        ST_STOVE => { m.b(0.0, 0.0, 0.0, 31.0, 27.0, 27.0, "brushed"); m.k(0.0, 27.0, 0.0, 31.4, 1.6, 27.4, "burner", "steel_dark"); m.b(0.0, 3.0, -13.7, 25.0, 14.0, 0.6, "glass_dark"); m.b(0.0, 18.6, -14.4, 24.0, 1.4, 1.6, "brushed"); m.b(0.0, 21.0, -13.8, 28.0, 4.6, 0.6, "dial"); m.drum(-7.0, 28.6, 4.0, 5.0, 7.0, "cooked", "copper", W); m.b(0.0, 48.0, 5.0, 30.0, 6.0, 18.0, "brushed"); m.b(0.0, 54.0, 9.0, 10.0, 10.0, 9.0, "brushed"); }
        ST_BUTCHER => { m.legs(28.0, 26.0, 14.0, 5.0); m.k(0.0, 14.0, 0.0, 31.0, 12.0, 29.0, "oak_planks", "oak_log"); m.b(-6.0, 26.0, 2.0, 12.0, 4.0, 9.0, "meat"); m.r(8.0, 30.0, -3.0, 1.0, 7.0, 8.0, [0.0, 20.0, 0.0], "brushed", W); m.r(8.6, 33.0, 3.6, 1.6, 2.4, 6.0, [0.0, 20.0, 0.0], "dark_planks", W); m.b(6.0, 26.0, 8.0, 5.0, 2.0, 5.0, "bio_bone"); }
        ST_COUNTER | ST_REGISTER => { m.b(0.0, 0.0, 1.0, 32.0, 28.0, 26.0, s.panel); m.b(0.0, 28.0, 0.0, 32.0, 2.4, 30.0, s.wood2); if b == ST_REGISTER { m.b(0.0, 30.4, 1.0, 16.0, 7.0, 14.0, s.metal); m.r(0.0, 39.0, -1.0, 14.0, 4.0, 10.0, [30.0, 0.0, 0.0], "keys", W); m.b(0.0, 37.0, 6.0, 16.0, 8.0, 3.0, s.metal); m.glow(0.0, 41.0, 4.3, 11.0, 3.0, 0.4, "lamp_warm", W); } else { m.b(9.0, 30.4, 3.0, 6.0, 5.0, 6.0, "ceramic"); m.b(-8.0, 30.4, 2.0, 10.0, 0.6, 7.0, "paper"); } }
        ST_ESPRESSO => { m.b(0.0, 0.0, 1.0, 32.0, 28.0, 26.0, "panel_dark"); m.b(0.0, 28.0, 0.0, 32.0, 2.4, 30.0, "marble"); m.b(-2.0, 30.4, 4.0, 22.0, 16.0, 13.0, "brushed"); m.b(-2.0, 42.0, -3.0, 22.0, 4.0, 6.0, "steel_dark"); for x in [-8.0, 0.0] { m.b(x, 39.0, -4.0, 3.0, 3.0, 3.0, "brass"); m.b(x, 40.0, -8.0, 1.6, 1.6, 7.0, "dark_planks"); m.t(x, 30.4, -4.0, 4.0, 4.0, 4.0, "ceramic", W); } for i in 0..4 { m.t(-9.0 + i as f32 * 5.0, 46.4, 4.0, 4.0, 3.6, 4.0, "ceramic", [W, s.cloth][i % 2]); } m.b(12.0, 30.4, 4.0, 6.0, 7.0, 6.0, "steel_dark"); m.b(12.0, 37.4, 4.0, 7.0, 6.0, 7.0, "glass"); m.b(12.0, 37.6, 4.0, 5.6, 4.0, 5.6, "coffee"); }
        ST_TAP => { m.b(0.0, 0.0, 1.0, 32.0, 28.0, 26.0, s.panel); m.b(0.0, 28.0, 0.0, 32.0, 2.6, 31.0, s.wood2); m.b(0.0, 30.6, 0.0, 20.0, 1.6, 6.0, "brass"); for x in [-6.0, 0.0, 6.0] { m.b(x, 32.0, 0.0, 2.0, 9.0, 2.0, "brass"); m.b(x, 41.0, 0.0, 2.6, 6.0, 2.6, "dark_planks"); m.b(x, 36.0, -2.6, 1.4, 1.4, 4.0, "brass"); } m.b(11.0, 30.6, 6.0, 4.4, 6.0, 4.4, "barrel"); m.b(0.0, 5.0, -13.6, 32.0, 1.6, 1.6, "brass"); }
        ST_LOOM => { for q in [-1.0, 1.0] { m.b(q * 14.0, 0.0, -8.0, 3.0, 34.0, 3.0, s.wood); m.b(q * 14.0, 0.0, 10.0, 3.0, 46.0, 3.0, s.wood); m.b(q * 14.0, 18.0, 1.0, 3.0, 3.0, 18.0, s.wood); } m.b(0.0, 32.0, -8.0, 30.0, 3.0, 3.0, s.wood); m.b(0.0, 43.0, 10.0, 30.0, 3.0, 3.0, s.wood); m.t(0.0, 20.0, -7.4, 24.0, 12.0, 0.8, "cloth_rib", s.cloth); m.r(0.0, 34.0, 1.0, 24.0, 0.6, 24.0, [-36.0, 0.0, 0.0], "cloth_rib", s.cloth2); m.b(0.0, 16.0, -8.0, 26.0, 4.0, 4.0, "cloth"); }
        ST_SEWING => { m.legs(30.0, 24.0, 23.0, 3.0); m.b(0.0, 23.0, 0.0, 32.0, 2.4, 27.0, s.wood2); m.t(-7.0, 25.4, 2.0, 14.0, 2.0, 16.0, "cloth", s.cloth); m.b(6.0, 25.4, 2.0, 14.0, 2.4, 6.0, "steel_dark"); m.b(11.0, 27.8, 2.0, 4.0, 8.0, 5.0, "steel_dark"); m.b(5.0, 33.8, 2.0, 14.0, 3.6, 4.0, "steel_dark"); m.b(0.0, 28.0, 2.0, 1.4, 6.0, 1.4, "brushed"); m.b(13.6, 30.0, 2.0, 1.0, 7.0, 7.0, "brass"); }
        ST_WHEEL => { m.b(0.0, 0.0, 2.0, 26.0, 18.0, 24.0, s.wood); m.drum(0.0, 18.0, 0.0, 9.0, 3.0, "stone", "stone", W); m.drum(0.0, 21.0, 0.0, 4.6, 6.0, "clay", "terracotta", W); m.drum(0.0, 27.0, 0.0, 3.2, 4.0, "clay", "terracotta", W); m.b(-12.0, 18.0, 10.0, 6.0, 6.0, 6.0, "clay"); }
        ST_KILN => { m.b(0.0, 0.0, 0.0, 30.0, 20.0, 30.0, "terracotta"); m.b(0.0, 20.0, 0.0, 24.0, 12.0, 24.0, "terracotta"); m.b(0.0, 32.0, 0.0, 15.0, 9.0, 15.0, "terracotta"); m.b(0.0, 41.0, 0.0, 8.0, 14.0, 8.0, "terracotta"); m.b(0.0, 3.0, -15.2, 14.0, 13.0, 0.8, "steel_dark"); m.glow(0.0, 4.4, -15.7, 10.0, 8.0, 0.4, "ember", W); }
        ST_SAW => { m.legs(30.0, 26.0, 22.0, 3.4); m.k(0.0, 22.0, 0.0, 32.0, 3.0, 30.0, "steel", s.wood); m.b(0.0, 25.0, -2.0, 0.8, 8.0, 15.0, "brushed"); m.b(0.0, 25.0, -2.0, 0.7, 10.0, 9.0, "brushed"); m.b(8.0, 25.0, 0.0, 7.0, 2.0, 30.0, "oak_planks"); m.b(-9.0, 0.0, 0.0, 10.0, 5.0, 14.0, "hay"); }
        ST_TANNER => { for q in [-1.0, 1.0] { m.r(q * 13.0, 24.0, 0.0, 2.6, 50.0, 2.6, [0.0, 0.0, q * -4.0], "oak_log", W); } for y in [8.0, 43.0] { m.b(0.0, y, 0.0, 30.0, 2.4, 2.4, "oak_log"); } m.b(0.0, 13.0, 0.0, 20.0, 27.0, 0.9, "leather"); for q in [-1.0, 1.0] { for y in [15.0, 26.0, 37.0] { m.b(q * 11.4, y, 0.0, 4.0, 0.6, 0.6, "hay"); } } }
        ST_BREWER => { m.drum(0.0, 4.0, 0.0, 13.0, 24.0, "copper", "copper", W); m.drum(0.0, 28.0, 0.0, 9.0, 6.0, "copper", "copper", W); m.drum(0.0, 34.0, 0.0, 4.6, 5.0, "copper", "copper", W); m.b(0.0, 0.0, 0.0, 28.0, 4.0, 28.0, "red_brick"); m.glow(0.0, 0.6, -14.1, 10.0, 3.0, 0.4, "ember", W); m.r(9.0, 38.0, 0.0, 16.0, 2.4, 2.4, [0.0, 0.0, -30.0], "copper", W); m.b(0.0, 8.0, -14.0, 2.4, 2.4, 5.0, "brass"); }
        ST_CHEESE => { m.legs(26.0, 26.0, 14.0, 3.0); m.b(0.0, 14.0, 0.0, 28.0, 2.4, 28.0, s.wood2); m.drum(0.0, 16.4, 0.0, 8.0, 7.0, "cheese", "barrel", W); for q in [-1.0, 1.0] { m.b(q * 11.0, 16.0, 0.0, 2.6, 28.0, 2.6, s.wood); } m.b(0.0, 42.0, 0.0, 28.0, 3.4, 4.0, s.wood); m.b(0.0, 24.0, 0.0, 2.6, 20.0, 2.6, "steel_dark"); m.b(0.0, 23.0, 0.0, 14.0, 2.0, 14.0, s.wood); m.b(0.0, 46.0, 0.0, 14.0, 1.6, 1.6, "steel_dark"); }
        ST_MILL => { m.drum(0.0, 0.0, 0.0, 14.0, 12.0, "stone", "stone", W); m.drum(0.0, 12.0, 0.0, 12.0, 8.0, "stone", "stone", W); m.b(0.0, 20.0, 0.0, 4.0, 20.0, 4.0, s.wood); m.b(10.0, 24.0, 0.0, 14.0, 2.4, 2.4, s.wood); m.b(0.0, 12.4, -13.0, 9.0, 2.0, 6.0, "milk"); m.b(-3.0, 38.0, 0.0, 13.0, 9.0, 13.0, s.wood); }
        ST_APOTHECARY => { m.b(0.0, 0.0, 1.0, 32.0, 26.0, 25.0, "panel_dark"); m.b(0.0, 26.0, 0.0, 32.0, 2.0, 29.0, s.wood2); m.b(0.0, 28.0, 11.0, 32.0, 24.0, 4.0, "dark_planks"); for r in 0..2 { m.b(0.0, 38.0 + r as f32 * 9.0, 7.0, 30.0, 1.2, 6.0, "dark_planks"); } for i in 0..10 { let c = Rgb::hsv(s.h(i as i64) , 0.6, 0.9); m.t(-13.0 + (i % 5) as f32 * 6.4, 39.2 + (i / 5) as f32 * 9.0, 7.0, 3.4, 5.6, 3.4, "ice", c); } m.drum(-7.0, 28.0, -4.0, 4.0, 4.4, "stone", "marble", W); m.r(-6.0, 34.0, -4.0, 1.4, 8.0, 1.4, [0.0, 0.0, -24.0], "marble", W); m.b(8.0, 28.0, -3.0, 4.6, 7.0, 4.6, "glass"); m.t(8.0, 28.2, -3.0, 3.8, 4.0, 3.8, "ice", Rgb::hex(0x70E0A0)); }
        ST_SURGERY => { m.b(0.0, 0.0, 0.0, 14.0, 20.0, 14.0, "steel"); m.b(0.0, 20.0, 0.0, 30.0, 3.0, 32.0, "brushed"); m.t(0.0, 23.0, 0.0, 26.0, 2.4, 32.0, "cloth", Rgb::hex(0x9AC8C0)); m.b(0.0, 25.4, 10.0, 14.0, 2.0, 8.0, "cloth"); m.b(13.0, 0.0, 13.0, 2.0, 58.0, 2.0, "brushed"); m.b(5.0, 56.0, 6.0, 16.0, 2.0, 2.0, "brushed"); m.glow(0.0, 52.0, 0.0, 13.0, 3.0, 13.0, "lamp_white", W); m.b(-14.0, 25.0, -10.0, 9.0, 0.8, 7.0, "brushed"); m.b(-14.0, 25.8, -10.0, 0.8, 0.6, 5.0, "brushed"); }
        ST_DESK | ST_TERMINAL | ST_GUARD => { for q in [-1.0, 1.0] { m.b(q * 11.0, 0.0, 1.0, 9.0, 23.0, 24.0, if b == ST_TERMINAL { "steel_dark" } else { s.panel }); } m.b(0.0, 23.0, 0.0, 32.0, 2.4, 29.0, if b == ST_TERMINAL { "cladding_white" } else { s.wood2 }); if b == ST_TERMINAL { m.b(0.0, 25.4, 6.0, 7.0, 1.0, 6.0, "steel_dark"); m.b(0.0, 26.0, 8.0, 2.0, 6.0, 1.4, "steel_dark"); m.b(0.0, 31.0, 7.0, 24.0, 14.0, 1.4, "steel_dark"); m.screen(0.0, 31.8, 6.1, 22.6, 12.4); m.k(0.0, 25.4, -5.0, 16.0, 1.2, 6.0, "keys", "steel_dark"); } else if b == ST_GUARD { m.k(-2.0, 25.4, 0.0, 20.0, 0.4, 16.0, "map", "paper"); m.b(11.0, 25.4, 5.0, 4.0, 8.0, 4.0, "police_blue"); m.b(10.0, 25.4, -6.0, 6.0, 1.0, 8.0, "leather"); m.b(-12.0, 25.4, 9.0, 3.0, 3.0, 3.0, "brass"); } else { m.b(-6.0, 25.4, 0.0, 9.0, 1.4, 11.0, "paper"); m.b(6.0, 25.4, 4.0, 9.0, 5.0, 7.0, "books"); m.b(10.0, 25.4, -5.0, 3.0, 3.0, 3.0, "steel_dark"); m.r(10.6, 31.0, -5.0, 0.7, 8.0, 0.7, [0.0, 0.0, -20.0], "milk", W); } }
        ST_LECTERN => { m.b(0.0, 0.0, 0.0, 16.0, 3.0, 16.0, "dark_planks"); m.b(0.0, 3.0, 0.0, 8.0, 26.0, 8.0, "panel_dark"); m.r(0.0, 32.0, 0.0, 22.0, 2.4, 17.0, [22.0, 0.0, 0.0], "dark_planks", W); m.r(0.0, 34.2, 0.0, 17.0, 1.4, 12.0, [22.0, 0.0, 0.0], "paper", W); }
        ST_ALTAR => { let t = match culture { 4 => "gothic_trim", 5 => "red_lacquer", 8 => "sandstone_glyph", _ => "marble" }; m.b(0.0, 0.0, 0.0, 32.0, 4.0, 28.0, t); m.b(0.0, 4.0, 0.0, 26.0, 20.0, 20.0, t); m.b(0.0, 24.0, 0.0, 32.0, 4.0, 26.0, t); m.t(0.0, 28.0, 0.0, 12.0, 0.6, 27.0, "cloth", s.cloth); m.t(0.0, 14.0, -13.3, 12.0, 14.6, 0.6, "cloth", s.cloth); for q in [-1.0, 1.0] { m.b(q * 11.0, 28.0, 3.0, 2.4, 8.0, 2.4, "wax"); m.glow(q * 11.0, 36.0, 3.0, 1.4, 2.6, 1.4, "lamp_warm", Rgb::hex(0xFFD890)); } m.b(0.0, 28.6, 3.0, 5.0, 1.4, 5.0, "gold"); m.b(0.0, 30.0, 3.0, 1.6, 12.0, 1.6, "gold"); m.r(0.0, 44.0, 3.0, 7.0, 7.0, 1.6, [0.0, 0.0, 45.0], "gold", W); }
        ST_VAULT => { m.b(0.0, 0.0, 1.0, 32.0, 48.0, 28.0, "steel_dark"); m.b(0.0, 3.0, -13.6, 26.0, 42.0, 2.4, "steel"); for a in 0..4 { m.r(0.0, 24.0, -15.6, 14.0, 1.6, 1.6, [0.0, 0.0, a as f32 * 45.0], "brass", W); } m.b(0.0, 22.0, -16.6, 4.0, 4.0, 2.0, "brass"); for y in [9.0, 36.0] { m.b(14.0, y, -14.0, 3.0, 5.0, 4.0, "brushed"); } }
        ST_PRESS => { m.legs(28.0, 26.0, 16.0, 4.0); m.b(0.0, 16.0, 0.0, 30.0, 4.0, 28.0, s.wood); m.k(0.0, 20.0, -2.0, 18.0, 1.6, 18.0, "paper", "steel_dark"); for q in [-1.0, 1.0] { m.b(q * 12.0, 20.0, 2.0, 4.0, 28.0, 5.0, "steel_dark"); } m.b(0.0, 46.0, 2.0, 30.0, 5.0, 6.0, "steel_dark"); m.b(0.0, 28.0, 0.0, 16.0, 3.0, 16.0, "steel_dark"); m.b(0.0, 31.0, 2.0, 3.6, 16.0, 3.6, "brushed"); m.b(12.0, 38.0, -4.0, 2.0, 2.0, 16.0, "brass"); }
        ST_JEWELER => { m.b(0.0, 0.0, 1.0, 32.0, 24.0, 25.0, "panel_dark"); m.b(0.0, 24.0, 0.0, 32.0, 2.0, 29.0, "dark_planks"); m.t(0.0, 26.0, -2.0, 18.0, 0.8, 14.0, "cloth", Rgb::hex(0x24305A)); for i in 0..5 { m.r(-6.0 + i as f32 * 3.0, 28.0, -2.0 + (i % 2) as f32 * 3.0, 1.8, 1.8, 1.8, [45.0, 45.0, 0.0], ["fruit_red", "gold", "packed_ice", "fruit_green", "gold"][i], W); } m.b(11.0, 26.0, 6.0, 1.0, 12.0, 1.0, "brass"); m.r(7.0, 38.0, 2.0, 1.0, 1.0, 10.0, [0.0, 40.0, 0.0], "brass", W); m.b(3.0, 36.0, -2.0, 6.0, 0.8, 6.0, "glass"); }
        ST_BARBER => { m.drum(0.0, 0.0, 0.0, 8.0, 2.0, "brushed", "brushed", W); m.b(0.0, 2.0, 0.0, 5.0, 10.0, 5.0, "brushed"); m.t(0.0, 12.0, 0.0, 20.0, 5.0, 20.0, "leather", Rgb::hex(0xE05A50)); m.r(0.0, 28.0, 9.0, 19.0, 24.0, 4.0, [-10.0, 0.0, 0.0], "leather", Rgb::hex(0xE05A50)); m.b(0.0, 41.0, 11.0, 10.0, 6.0, 4.0, "leather"); for q in [-1.0, 1.0] { m.b(q * 10.6, 17.0, 0.0, 3.0, 6.0, 17.0, "brushed"); } m.b(0.0, 5.0, -12.0, 14.0, 1.4, 7.0, "brushed"); }
        ST_STAGE => { for i in 0..3 { m.r((i as f32 * 2.094).sin() * 3.4, 3.4, (i as f32 * 2.094).cos() * 3.4, 1.2, 1.2, 9.0, [38.0, i as f32 * 120.0, 0.0], "steel_dark", W); } m.b(0.0, 5.0, 0.0, 1.4, 27.0, 1.4, "steel_dark"); m.r(0.0, 36.0, 0.0, 19.0, 13.0, 1.0, [-16.0, 0.0, 0.0], "steel_dark", W); m.r(0.0, 36.6, -0.9, 15.0, 11.0, 0.4, [-16.0, 0.0, 0.0], "paper", W); }
        ST_BOARD => { for q in [-1.0, 1.0] { m.b(q * 14.0, 0.0, 2.0, 2.6, 50.0, 2.6, "oak_log"); } m.b(0.0, 18.0, 1.0, 30.0, 26.0, 1.6, "oak_planks"); for i in 0..6 { let h = |k: i64| s.h(i * 7 + k); m.r(-10.0 + (i % 3) as f32 * 10.0 + h(0) * 2.0, 25.0 + (i / 3) as f32 * 12.0 + h(1) * 2.0, 0.0, 7.0, 8.0, 0.4, [0.0, 0.0, h(2) * 14.0 - 7.0], "paper", W); } m.b(0.0, 46.0, 1.0, 34.0, 2.0, 9.0, "roof_wood"); }
        ST_GENERATOR => { m.b(0.0, 0.0, 0.0, 30.0, 4.0, 28.0, "hazard"); m.b(-3.0, 4.0, 0.0, 20.0, 20.0, 24.0, "steel"); m.b(11.0, 4.0, 0.0, 8.0, 14.0, 18.0, "steel_dark"); for i in 0..4 { m.b(-3.0, 24.0, -9.0 + i as f32 * 6.0, 20.0, 3.0, 2.4, "steel_dark"); } m.b(11.0, 18.0, 5.0, 3.0, 22.0, 3.0, "rust_plate"); m.glow(-3.0, 15.0, -12.2, 9.0, 5.0, 0.4, "screen", W); m.b(-9.0, 9.0, -12.4, 5.0, 5.0, 0.6, "dial"); }
        ST_LAB => { m.b(0.0, 0.0, 1.0, 32.0, 26.0, 25.0, "cladding_white"); m.b(0.0, 26.0, 0.0, 32.0, 1.8, 29.0, "brushed"); for (x, c) in [(-11.0, 0x60E090), (-5.0, 0xE060A0), (1.0, 0x60A0F0)] { m.t(x, 28.0, 6.0, 3.6, 5.0, 3.6, "ice", Rgb::hex(c)); m.b(x, 27.8, 6.0, 4.4, 8.0, 4.4, "glass"); } m.b(9.0, 27.8, 4.0, 10.0, 11.0, 10.0, "plastic"); m.screen(9.0, 31.0, -1.2, 8.0, 6.0); m.b(-6.0, 27.8, -6.0, 11.0, 0.8, 8.0, "brushed"); m.b(-6.0, 28.6, -6.0, 5.0, 1.0, 5.0, "bio_flesh"); }
        ST_STALL => { let c = if s.h(4) > 0.5 { "awning_red" } else { "awning_green" }; for q in [-1.0, 1.0] { m.b(q * 14.6, 0.0, 13.0, 2.4, 62.0, 2.4, s.wood); m.b(q * 14.6, 0.0, -13.0, 2.4, 52.0, 2.4, s.wood); } m.b(0.0, 0.0, -4.0, 28.0, 20.0, 18.0, "crate"); m.r(0.0, 25.0, -5.0, 30.0, 2.0, 23.0, [14.0, 0.0, 0.0], s.wood2, W); for i in 0..12 { let t = ["fruit_red", "fruit_green", "fruit_orange", "crust", "fruit_yellow", "fruit_purple"][(i / 4 * 2 + (s.h(5) * 3.0) as usize) % 6]; m.b(-10.5 + (i % 4) as f32 * 7.0, 25.6 - (i / 4) as f32 * 1.4 + 1.4, 1.0 - (i / 4) as f32 * 6.4, 5.0, 4.0, 5.0, t); } m.r(0.0, 57.0, 0.0, 34.0, 1.4, 34.0, [20.0, 0.0, 0.0], c, W); m.b(0.0, 47.0, -16.4, 34.0, 5.0, 0.8, c); }
        ST_BEEHIVE => { m.legs(20.0, 20.0, 8.0, 2.4); for i in 0..3 { m.b(0.0, 8.0 + i as f32 * 9.0, 0.0, 22.0 - (i % 2) as f32, 9.0, 22.0 - (i % 2) as f32, "birch_planks"); } m.b(0.0, 10.0, -11.2, 9.0, 1.6, 0.6, "steel_dark"); m.b(0.0, 9.0, -13.0, 12.0, 0.9, 4.0, "birch_planks"); m.b(0.0, 35.0, 0.0, 26.0, 2.4, 26.0, "corrugated"); m.b(9.0, 25.0, -11.3, 3.0, 4.0, 0.6, "wax"); }
        ST_COOP => { m.legs(28.0, 24.0, 6.0, 2.4); m.b(0.0, 6.0, 0.0, 30.0, 14.0, 26.0, "oak_planks"); for x in [-7.0, 7.0] { m.b(x, 8.0, -13.0, 11.0, 9.0, 1.0, "steel_dark"); m.b(x, 8.0, -13.4, 10.0, 3.0, 2.0, "hay"); m.b(x, 10.6, -13.8, 2.4, 2.6, 2.4, "ceramic"); } m.r(0.0, 24.0, 0.0, 33.0, 2.0, 30.0, [10.0, 0.0, 0.0], "roof_wood", W); }
        ST_TROUGH => { for q in [-1.0, 1.0] { m.b(q * 12.0, 0.0, 0.0, 3.0, 10.0, 16.0, "oak_log"); m.b(0.0, 8.0, q * 8.0, 32.0, 9.0, 2.0, "oak_planks"); m.b(q * 15.0, 8.0, 0.0, 2.0, 9.0, 15.0, "oak_planks"); } m.b(0.0, 8.0, 0.0, 30.0, 6.0, 15.0, "hay"); }
        ST_COMPOST => { for q in [-1.0, 1.0] { m.b(q * 13.0, 0.0, 0.0, 2.0, 22.0, 28.0, "grey_planks"); m.b(0.0, 0.0, q * 13.0, 26.0, 22.0, 2.0, "grey_planks"); } m.b(0.0, 0.0, 0.0, 24.0, 16.0, 24.0, "coarse_dirt"); m.b(3.0, 16.0, 2.0, 9.0, 3.0, 8.0, "veg_leaf"); }
        ST_LEVER => { m.b(0.0, 0.0, 0.0, 14.0, 20.0, 12.0, "steel_dark"); m.b(0.0, 20.0, 0.0, 16.0, 2.0, 14.0, "hazard"); m.r(0.0, 29.0, -3.0, 2.4, 17.0, 2.4, [20.0, 0.0, 0.0], "brushed", W); m.b(0.0, 35.0, -6.6, 4.6, 4.6, 4.6, "fruit_red"); }
        ST_CHEST => { m.b(0.0, 0.0, 0.0, 28.0, 14.0, 20.0, s.wood); m.b(0.0, 14.0, 0.0, 29.0, 7.0, 21.0, s.wood2); for q in [-1.0, 1.0] { m.b(q * 9.0, 0.0, 0.0, 2.6, 21.4, 21.6, s.metal); } m.b(0.0, 11.0, -10.8, 4.6, 6.0, 1.4, "brass"); }
        ST_BED => return model(p::BED, culture, 2, seed, 1.0).into_iter().map(|mut q| { for v in &mut q.p { v.z += 15.0; } q }).collect(),
        ST_HOOKRAIL => { m.b(0.0, 27.0, 0.0, 5.0, 5.0, 32.0, "rust_plate"); m.b(0.0, 25.6, 0.0, 8.0, 1.6, 32.0, "steel_dark"); for z in [-8.0, 8.0] { m.b(0.0, 13.0, z, 5.0, 13.0, 0.6, "chain"); m.b(0.0, 7.0, z, 1.8, 7.0, 1.8, "steel_dark"); m.b(0.0, 4.0, z - 2.0, 1.8, 1.8, 6.0, "steel_dark"); m.b(0.0, 4.0, z - 4.4, 1.6, 5.0, 1.6, "brushed"); } }
        ST_VAT => { m.b(0.0, 0.0, 0.0, 30.0, 9.0, 30.0, "bio_plate"); m.glow(0.0, 9.0, 0.0, 22.0, 1.0, 22.0, "bio_sac", W); // something upright and still inside
            m.b(0.0, 13.0, 1.0, 8.0, 17.0, 6.0, "hide"); m.b(0.0, 30.0, 1.0, 9.0, 13.0, 6.0, "hide"); m.b(0.0, 43.0, 0.4, 7.0, 7.4, 7.0, "hide"); for q in [-1.0, 1.0] { m.r(q * 5.8, 34.0, 0.0, 2.6, 15.0, 2.8, [14.0, 0.0, q * 7.0], "hide", W); m.r(q * 6.0, 54.0, 5.0, 1.8, 14.0, 1.8, [30.0, 0.0, q * -20.0], "bio_conduit", W); m.b(q * 14.0, 0.0, 0.0, 4.0, 62.0, 5.0, "bio_rib"); }
            m.b(0.0, 48.0, 5.0, 3.0, 12.0, 3.0, "bio_spine"); m.t(0.0, 9.0, 0.0, 25.0, 49.0, 25.0, "bio_membrane", Rgb::hex(0xFFD8A0)); m.b(0.0, 58.0, 0.0, 30.0, 6.0, 30.0, "bio_rib"); }
        ST_GRAFTER => { m.b(0.0, 0.0, 2.0, 14.0, 18.0, 14.0, "bio_plate"); m.r(0.0, 22.0, 0.0, 22.0, 4.0, 31.0, [-8.0, 0.0, 0.0], "bio_rib", W); m.r(0.0, 24.6, 0.0, 15.0, 2.0, 30.0, [-8.0, 0.0, 0.0], "leather", W); for q in [-1.0, 1.0] { m.b(q * 14.0, 0.0, 12.0, 3.6, 52.0, 3.6, "bio_spine"); for (i, z) in [2.0, -7.0].into_iter().enumerate() { m.r(q * (10.0 - i as f32 * 2.0), 47.0, z + 3.0, 2.0, 2.0, 17.0, [22.0, q * 20.0, 0.0], "steel_dark", W); m.r(q * 5.6, 38.0, z - 4.0, 1.4, 14.0, 1.4, [-10.0, 0.0, q * 14.0], "brushed", W); } m.b(q * 9.6, 26.0, -8.0, 4.0, 3.0, 3.0, "leather"); m.b(q * 9.6, 27.0, 6.0, 4.0, 3.0, 3.0, "leather"); } m.glow(0.0, 50.0, 8.0, 9.0, 4.0, 9.0, "bio_eye", W); }
        ST_RENDERER => { for q in [-1.0, 1.0] { m.b(q * 14.0, 0.0, 0.0, 4.0, 30.0, 9.0, "bio_rib"); } for i in 0..4 { m.r(0.0, 24.0, 0.0, 24.0, 27.0, 11.0, [i as f32 * 45.0, 0.0, 0.0], "rust_heavy", W); } m.b(0.0, 22.0, 0.0, 34.0, 4.0, 4.0, "steel_dark"); m.glow(0.0, 1.0, 0.0, 20.0, 5.0, 20.0, "ember", Rgb::hex(0xFF9060)); m.b(0.0, 0.0, 0.0, 26.0, 2.0, 26.0, "bio_plate"); m.b(0.0, 42.0, 0.0, 13.0, 12.0, 13.0, "bio_teeth"); m.b(0.0, 6.0, -14.0, 9.0, 7.0, 5.0, "bio_flesh"); }
        _ => { m.b(0.0, 0.0, 0.0, 30.0, 26.0, 30.0, "crate"); }
    }
    m.finish(true).0
}

/// Whose make it is, and how good, when only the maker of such things could have made it.
pub fn proper(kind: u16, culture: u8, tier: u8) -> (u8, u8) {
    let d = &DEFS[kind as usize];
    (if d.who >> culture & 1 == 1 { culture } else { d.who.trailing_zeros() as u8 }, tier.clamp(d.tier.0, d.tier.1))
}
/// How many can sleep in it.
pub fn sleeps(kind: u16) -> u8 {
    if kind == p::BUNK || DEFS[kind as usize].tags.contains(&"double") { 2 } else { 1 }
}
/// How far to either side of the middle one may sit on it: long seats take whoever comes.
pub fn elbow_room(kind: u16) -> f32 {
    let r = DEFS[kind as usize].size[0] / 64.0 - 0.32;
    if r > 0.15 { r } else { 0.0 }
}
/// Would a blow leave it in pieces?
pub fn brittle(kind: u16) -> bool {
    let d = &DEFS[kind as usize];
    const SOFT: [&str; 9] = ["coffee to go", "tin of", "beaker", "can of", "horn of", "tankard", "wooden", "pewter", "bulb"];
    const HARD: [&str; 16] = ["glass", "mirror", "vase", "jar", "bottle", "bowl", "lamp", "lantern", "clock", "pots", "bust", "aquarium", "chandelier", "urn", "canopic", "television"];
    if SOFT.iter().any(|w| d.name.contains(w)) {
        return false;
    }
    d.carry && matches!(d.what, Use::Drink(..) | Use::Dish) || HARD.iter().any(|w| d.name.contains(w)) && !matches!(d.what, Use::Cook(_) | Use::Store(_) | Use::Bench(_) | Use::Bin | Use::Brew)
}
/// Is that writing on a wall done with the burnt end of a stick? Otherwise it is chalk (`goods/paper.rs`).
pub fn soot(q: &Prop) -> bool {
    q.fill <= goods::paper::SOOT
}
/// For grown people only: strong drink, tobacco, and what was made to hurt somebody.
pub fn grown(kind: u16) -> bool {
    match DEFS[kind as usize].what {
        Use::Smoke(_) => true,
        Use::Drink(_, _, a) => a > 0.05,
        Use::Dread(_) => true,
        _ => matches!(kind, p::SLOTS | p::CARD_TABLE),
    }
}

/// Height of the seat or mattress, metres: the top of whatever is under the middle.
pub fn rest_height(k: u16, culture: u8, tier: u8) -> f32 {
    type Cache = std::sync::Mutex<rustc_hash::FxHashMap<(u16, u8, u8), f32>>;
    static C: std::sync::OnceLock<Cache> = std::sync::OnceLock::new();
    let c = C.get_or_init(Default::default);
    if let Some(h) = c.lock().expect("never poisoned").get(&(k, culture, tier)) {
        return *h;
    }
    let sleep = matches!(DEFS[k as usize].what, Use::Sleep(_));
    let mut best: Option<f32> = Option::None;
    for q in model(k, culture, tier, 3, 1.0) {
        if q.n.y < 0.8 {
            continue;
        }
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in q.p {
            lo = lo.min(p / 32.0);
            hi = hi.max(p / 32.0);
        }
        let y = hi.y;
        if lo.x < 0.04 && hi.x > -0.04 && lo.z < 0.06 && hi.z > -0.06 && y > 0.04 && y < 0.85 {
            // the lowest bunk, but the top of a cushion
            best = Some(match best { Some(b) if sleep => if y - b > 0.35 { b } else { b.max(y) }, Some(b) => b.max(y), Option::None => y });
        }
    }
    let h = best.unwrap_or(if sleep { 0.5 } else { 0.45 });
    c.lock().expect("never poisoned").insert((k, culture, tier), h);
    h
}

pub fn kind(name: &str) -> Option<u16> {
    DEFS.iter().position(|d| d.name == name).map(|i| i as u16)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seats_are_at_sitting_height() {
        for (k, d) in DEFS.iter().enumerate() {
            let h = |c| rest_height(k as u16, c, 2);
            match d.what {
                Use::Sit(_) => assert!((0.08..0.85).contains(&h(0)), "{} {}", d.name, h(0)),
                Use::Sleep(_) => assert!((0.05..0.75).contains(&h(1)), "{} {}", d.name, h(1)),
                _ => {}
            }
        }
        eprintln!("chair {} sofa {} bed {} double {} bunk {} cot {}", rest_height(p::CHAIR, 0, 2), rest_height(p::SOFA, 0, 2), rest_height(p::BED, 0, 2), rest_height(p::DOUBLE_BED, 1, 3), rest_height(p::BUNK, 4, 1), rest_height(p::COT, 0, 0));
    }
    /// The boxes of a piece as they were laid, and its loose parts.
    fn laid(k: u16, c: u8, t: u8, seed: u32, fill: f32) -> (Vec<Laid>, Vec<Part>, Vec<Quad>) {
        let mut m = M::fresh(c, t, seed);
        let s = m.s.clone();
        (DEFS[k as usize].build)(&mut m, &s, fill);
        (m.laid, m.parts, m.q)
    }
    /// Do two boxes touch, give or take `slack`? (Is there a plane that keeps them apart?)
    fn touch(a: &Laid, b: &Laid, slack: f32) -> bool {
        let (x, y) = (glam::Mat3::from_quat(a.rot), glam::Mat3::from_quat(b.rot));
        let d = b.c - a.c;
        let apart = |n: Vec3| {
            let l = n.length();
            if l < 1e-3 {
                return false;
            }
            let n = n / l;
            let r = |m: &glam::Mat3, h: Vec3| (0..3).map(|i| (m.col(i).dot(n)).abs() * h[i]).sum::<f32>();
            d.dot(n).abs() > r(&x, a.h) + r(&y, b.h) + slack
        };
        !(0..3).any(|i| apart(x.col(i)) || apart(y.col(i)) || (0..3).any(|j| apart(x.col(i).cross(y.col(j)))))
    }
    /// Everybody who has one, at every class they have it at.
    fn owners(k: usize) -> impl Iterator<Item = (u8, u8)> {
        let d = &DEFS[k];
        (0..10u8).filter(|c| d.who >> c & 1 == 1).flat_map(|c| (d.tier.0..=d.tier.1).map(move |t| (c, t)))
    }
    /// Is a loose part held on to the rest, or does it go about by itself?
    fn held(m: &Motion) -> bool {
        matches!(m, Motion::Swing { .. } | Motion::Spin { .. } | Motion::Breathe { .. } | Motion::Beat { .. } | Motion::Watch { .. } | Motion::Hour | Motion::Minute | Motion::Joint(_))
    }

    #[test]
    fn nothing_hangs_in_the_air() {
        let mut bad = std::collections::BTreeMap::new();
        for k in p::RAG_HEAP as usize..COUNT_P {
            // (food that is finished is gone)
            let end = if matches!(DEFS[k].what, Use::Eat(_)) { 0.3 } else { 0.0 };
            for (c, t) in owners(k) {
                for fill in [1.0, end] {
                    let (v, parts, _) = laid(k as u16, c, t, 7, fill);
                    let free = |b: &Laid| parts.iter().any(|p| (p.lo..p.hi).contains(&b.at) && !held(&p.how));
                    let v: Vec<&Laid> = v.iter().filter(|b| !free(b)).collect();
                    // walk from the biggest box to all it touches
                    let mut seen = vec![false; v.len()];
                    let Some(first) = (0..v.len()).max_by(|a, b| v[*a].h.element_product().total_cmp(&v[*b].h.element_product())) else { continue };
                    // and from whatever stands on the ground, is fixed to the wall, or hangs
                    let reach = |b: &Laid, n: Vec3| { let m = glam::Mat3::from_quat(b.rot); (0..3).map(|i| m.col(i).dot(n).abs() * b.h[i]).sum::<f32>() };
                    let (back, top) = v.iter().fold((f32::MIN, f32::MIN), |a, b| (a.0.max(b.c.z + reach(b, Vec3::Z)), a.1.max(b.c.y + reach(b, Vec3::Y))));
                    let tall = DEFS[k].size[1] > 40.0 || DEFS[k].tags.iter().any(|t| t.contains("wall") || matches!(*t, "mirror" | "clock" | "menu" | "shopsign" | "board" | "holy"));
                    let hung = DEFS[k].tags.iter().any(|t| matches!(*t, "hang" | "fan" | "firepit" | "larder"));
                    let held_up = |b: &Laid| b.c.y - reach(b, Vec3::Y) < 0.3 || tall && b.c.z + reach(b, Vec3::Z) > back - 0.8 || hung && b.c.y + reach(b, Vec3::Y) > top - 0.5;
                    let mut todo: Vec<usize> = (0..v.len()).filter(|i| *i == first || held_up(v[*i])).collect();
                    for i in &todo {
                        seen[*i] = true;
                    }
                    while let Some(i) = todo.pop() {
                        for j in 0..v.len() {
                            if !seen[j] && touch(v[i], v[j], 0.3) {
                                seen[j] = true;
                                todo.push(j);
                            }
                        }
                    }
                    for (i, s) in seen.iter().enumerate() {
                        if !s {
                            let c3 = v[i].c;
                            // (what has joints is held together by those, and is looked at in motion: `rig::faults`)
                            if crate::world::rig::of(k as u16).is_some() { continue }
                            bad.entry(DEFS[k].name).or_insert_with(Vec::new).push(format!("c{c} t{t} f{fill} at {:.1} {:.1} {:.1} size {:.1} {:.1} {:.1}", c3.x, c3.y, c3.z, v[i].h.x * 2.0, v[i].h.y * 2.0, v[i].h.z * 2.0));
                        }
                    }
                }
            }
        }
        for (n, v) in &bad {
            eprintln!("{n}: {} loose, e.g. {}", v.len(), v.iter().take(4).cloned().collect::<Vec<_>>().join(" | "));
        }
        assert!(bad.is_empty(), "{} pieces with something hanging in the air", bad.len());
    }

    /// How many of the boxes of one are in the other too: all, and it is the same piece in other
    /// stuff; few, and it is another piece.
    fn alike(k: u16, c: u8, a: u8, b: u8) -> f32 {
        let (x, y) = (laid(k, c, a, 7, 1.0).0, laid(k, c, b, 7, 1.0).0);
        let same = |p: &Laid, q: &Laid| (p.c - q.c).abs().max_element() < 0.4 && (p.h - q.h).abs().max_element() < 0.3 && p.rot.dot(q.rot).abs() > 0.999;
        x.iter().filter(|p| y.iter().any(|q| same(p, q))).count() as f32 / x.len().max(y.len()).max(1) as f32
    }
    #[test]
    fn every_people_and_class_has_its_own() {
        eprintln!("{:<8}{:>38}   of these, in a form neither the next poorer nor the next richer have", "", "things that fit, by class 0 to 4");
        let mut few = vec![];
        for c in 0..9u8 {
            let mut row = [[0; 2]; 5];
            for t in 0..5u8 {
                let v: Vec<u16> = (0..COUNT_P as u16).filter(|k| fits(*k, c, t)).collect();
                let own = v.iter().filter(|k| [t.wrapping_sub(1), t + 1].iter().filter(|n| **n < 5).all(|n| !fits(**k, c, *n) || alike(**k, c, t, *n) < 0.5)).count();
                row[t as usize] = [v.len(), own];
                if v.len() < 100 || own < 40 {
                    few.push(format!("{} {t}: {} fit, {own} its own", CULTURES[c as usize], v.len()));
                }
            }
            eprintln!("{:<8}{}   {}", CULTURES[c as usize], row.map(|r| format!("{:>7}", r[0])).concat(), row.map(|r| format!("{:>7}", r[1])).concat());
        }
        assert!(few.is_empty(), "{few:?}");
        // and what only one people has, whatever its class
        for c in 0..9u8 {
            let n = DEFS.iter().filter(|d| d.who == 1 << c).count();
            assert!(n >= 16, "{} has {n} things of its own", CULTURES[c as usize]);
        }
    }
    #[test]
    fn names_are_names_of_one_thing() {
        let mut seen = std::collections::HashSet::new();
        for d in &DEFS {
            assert!(seen.insert(d.name), "two things called {}", d.name);
        }
        for i in crate::life::item::all() {
            let n = crate::life::item::def(i).name;
            assert!(i >= crate::life::item::PROP0 && i < crate::life::item::THING0 || !DEFS[p::RAG_HEAP as usize..].iter().any(|d| d.name == n), "{n} is something else already");
        }
    }
    #[test]
    fn some_of_them_never_stand_still() {
        let v: Vec<&str> = (0..COUNT_P as u16).filter(|k| lively(*k)).map(|k| DEFS[k as usize].name).collect();
        eprintln!("{} pieces with something moving in them: {}", v.len(), v.join(", "));
        assert!(v.len() >= 15);
        for k in 0..COUNT_P as u16 {
            for (c, t) in owners(k as usize) {
                for f in [0.0, 1.0] {
                    let (a, b) = (model(k, c, t, 5, f).len(), still(k, c, t, 5, f).len() + quick(k, c, t, 5, f).iter().map(|q| q.1.len()).sum::<usize>());
                    assert_eq!(a, b, "{} is not the sum of its parts", DEFS[k as usize].name);
                }
            }
        }
    }
    /// Two faces in one plane, looking the same way, of different stuff: they would flicker.
    #[test]
    fn no_two_faces_fight_for_one_place() {
        let names: Vec<_> = tex::names().collect();
        let mut bad = std::collections::BTreeMap::new();
        for k in p::RAG_HEAP as usize..COUNT_P {
            for (c, t) in owners(k) {
                for fill in [1.0, 0.0] {
                    let q = still(k as u16, c, t, 7, fill);
                    for i in 0..q.len() {
                        for j in i + 1..q.len() {
                            let (a, b) = (&q[i], &q[j]);
                            if a.n.dot(b.n) < 0.9998 || (a.layer, a.tint) == (b.layer, b.tint) || (a.flags | b.flags) & Q_BLEND != 0 || (a.p[0] - b.p[0]).dot(a.n).abs() > 0.012 {
                                continue;
                            }
                            // how much of the one lies on the other, in the frame of the first
                            let (u, v) = ((a.p[3] - a.p[0]).normalize_or_zero(), (a.p[1] - a.p[0]).normalize_or_zero());
                            let span = |q: &Quad, e: Vec3| q.p.iter().map(|p| p.dot(e)).fold((f32::MAX, f32::MIN), |s, x| (s.0.min(x), s.1.max(x)));
                            // (a turned one counts for half its square)
                            let turned = (b.p[3] - b.p[0]).normalize_or_zero().dot(u).abs();
                            let over = |e: Vec3| { let (x, y) = (span(a, e), span(b, e)); (x.1.min(y.1) - x.0.max(y.0)).max(0.0) };
                            let area = over(u) * over(v) * if turned > 0.02 && turned < 0.98 { 0.4 } else { 1.0 };
                            if area > 1.2 {
                                let m = (a.p[0] + a.p[2]) * 0.5;
                                bad.entry(DEFS[k].name).or_insert_with(Vec::new).push(format!("c{c} t{t} f{fill} {} on {} at {:.1} {:.1} {:.1} n {:.0} {:.0} {:.0} area {area:.1}", names[a.layer as usize], names[b.layer as usize], m.x, m.y, m.z, a.n.x, a.n.y, a.n.z));
                            }
                        }
                    }
                }
            }
        }
        for (n, v) in &bad {
            eprintln!("{n}: {} pairs, e.g. {}", v.len(), v.iter().take(4).cloned().collect::<Vec<_>>().join(" | "));
        }
        assert!(bad.is_empty(), "{} pieces with faces in one plane", bad.len());
    }

    #[test]
    fn pieces_fill_the_room_they_say_they_do() {
        let mut bad = 0;
        for k in p::RAG_HEAP as usize..COUNT_P {
            let d = &DEFS[k];
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for (c, t) in owners(k) {
                for v in posed(k as u16, c, t, 7, 1.0).iter().flat_map(|q| q.p) {
                    (lo, hi) = (lo.min(v), hi.max(v));
                }
            }
            let wide = lo.x.abs().max(hi.x) * 2.0;
            let deep = lo.z.abs().max(hi.z) * 2.0;
            let off = |a: f32, b: f32| (a - b).abs() > 2.0 + b * 0.06;
            // (whoever is let down through the floor in it can see where to)
            // (and what weighs two tons has been let into the floor a little)
            let rig = crate::world::rig::of(k as u16);
            let down = rig.is_some_and(|r| r.ports.iter().any(|q| q.at[1] < 0.0));
            let foot = if rig.is_some() { -2.4 } else { -0.9 };
            if off(wide, d.size[0]) || off(hi.y, d.size[1]) || off(deep, d.size[2]) || lo.y < foot && d.solid && !down {
                eprintln!("{}: says {:?}, is {wide:.1} {:.1} {deep:.1}, foot at {:.1}", d.name, d.size, hi.y, lo.y);
                bad += 1;
            }
        }
        assert_eq!(bad, 0);
    }
    #[test]
    fn every_culture_and_class_has_its_own_hundred() {
        assert!(COUNT_P >= 100, "{COUNT_P}");
        let mut looks = std::collections::HashSet::new();
        for k in 0..COUNT_P as u16 {
            for c in 0..10u8 {
                for t in 0..5u8 {
                    let q = model(k, c, t, 7, 1.0);
                    assert!(!q.is_empty(), "{}", DEFS[k as usize].name);
                    let mut h = k as u64;
                    for x in &q {
                        // (a machine that somebody is put into may fill a room)
                        assert!(x.p.iter().all(|v| v.is_finite() && v.length() < if super::super::rig::of(k).is_some() { 420.0 } else { 200.0 }));
                        h = crate::rng::splitmix(h ^ x.layer as u64 ^ ((x.tint[0] as u64) << 20) ^ ((x.tint[1] as u64) << 30) ^ (x.p[0].y.to_bits() as u64) << 8);
                    }
                    looks.insert(h);
                }
            }
        }
        eprintln!("{COUNT_P} archetypes, {} distinct looks", looks.len());
        assert!(looks.len() > 3000, "{}", looks.len());
    }
    #[test]
    fn what_moves_keeps_to_its_place() {
        let mut seen = std::collections::HashSet::new();
        for (k, d) in DEFS.iter().enumerate() {
            let of = d.who.trailing_zeros() as u8;
            for f in [1.0, GOING] {
                for (p, _) in quick(k as u16, of, d.tier.1, 7, f) {
                    seen.insert(std::mem::discriminant(&p.how));
                    for i in 0..60 {
                        let n = Now { t: i as f32 * 0.37, hour: i as f32 * 0.4, wind: 1.0 };
                        let Some((o, q, s)) = p.how.pose(&n) else { continue };
                        // (in a machine as high as a floor a drop has a floor to fall)
                        assert!(o.is_finite() && o.length() < d.size[1].max(80.0) && q.is_normalized() && (0.0..2.0).contains(&s), "{}: {:?} gives {o} {q} {s}", d.name, p.how);
                    }
                }
            }
            assert!((13.0..=130.0).contains(&moves_until(k as u16)));
        }
        assert!(seen.len() >= 15, "only {} sorts of motion are ever used", seen.len());
        // noon is straight up, three is to the right of whoever stands before the clock (-x)
        let hand = |h: f32| Motion::Hour.pose(&Now { hour: h, ..Default::default() }).expect("a hand").1 * Vec3::Y;
        assert!(hand(12.0).y > 0.99 && hand(3.0).x < -0.99 && hand(6.0).y < -0.99);
    }

    #[test]
    fn stations_are_modelled() {
        for (i, b) in BLOCKS.iter().enumerate() {
            if b.kind == Kind::Model {
                for c in 0..10 {
                    let q = station(i as u16, c, 3);
                    assert!(q.len() > 6 * 3, "{}", b.name);
                }
            }
        }
    }
}
