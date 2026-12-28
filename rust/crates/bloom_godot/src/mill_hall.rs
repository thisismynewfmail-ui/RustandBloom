//! A hall to try the fire, the air and the light of the works in (`mill_air.rs`): real blocks with real light in them, a furnace with its mouth open, a pit of
//! running metal, a ladle that spits, presses with something glowing between them, and real machines at work. For the studio
//! (`godot/scripts/studio_hall.gd`): `BloomWorld.open({"hall": 1, "wild": 1})`. Nobody lives here, and it stands in no town.

use crate::conv;
use crate::mill::{Floor, Kind};
use crate::mill_air::{Air, Bath, Blocks, Cone, Step, Vent, Works};
use crate::milled::{Milled, Pieces};
use crate::rig::NpcRig;
use bloom_core::anim::expr::Signs;
use bloom_core::anim::servo::Make;
use bloom_core::anim::{Act, Drive, Stance};
use bloom_core::mood::Mood;
use bloom_core::world::block::*;
use bloom_core::world::chunk::{Column, Reader, Store, CS};
use bloom_core::world::far::Mass;
use bloom_core::world::gen::Overlay;
use bloom_core::world::lit;
use bloom_core::world::map::{Biome, Map, MAP};
use bloom_mill::body::{Body, Figure};
use bloom_mill::dice::soft;
use bloom_mill::hall::Hearth;
use bloom_mill::rig::{Frame, Pose, Rig};
use bloom_mill::score::{Fx, Score};
use bloom_mill::station::{self, Job, Now, Spec};
use glam::{Affine3A, IVec3, Quat, Vec2, Vec3};
use godot::prelude::*;
use std::sync::Arc;

/// How wide, high and deep it is, walls and all.
const W: i32 = 33;
const H: i32 = 19;
const D: i32 = 37;

/// Where it stands: its corner, and the height of its floor.
pub struct Ground(IVec3);
impl Ground {
    /// Somewhere green and dry near the middle of the map, as with the houses that are laid out to be looked at.
    fn find(map: &Map) -> Option<Ground> {
        let i = (0..(MAP * MAP) as usize)
            .filter(|i| map.biome[*i] == Biome::Meadow as u8 && map.near[*i].is_empty() && map.lake[*i] == 0.0)
            .min_by_key(|i| (*i as i32 % MAP - MAP / 2).pow(2) + (*i as i32 / MAP - MAP / 2).pow(2))? as i32;
        let (x, z) = (i % MAP * 32, i / MAP * 32);
        Some(Ground(IVec3::new(x, map.ground(x as f32, z as f32).0 as i32 + 3, z)))
    }
    fn block(x: i32, y: i32, z: i32) -> State {
        let within = |a: (i32, i32), v: i32| v >= a.0 && v <= a.1;
        let worn = soft(x as f32 * 0.23 + z as f32 * 0.23, y as f32 * 0.31 + z as f32 * 0.17, 77);
        let edge = x == 0 || x == W - 1 || z == 0 || z == D - 1;
        // ---- the furnace: a tower against the far wall, with its mouth open
        let wide = if y < 9 { (10, 22) } else if y < 13 { (11, 21) } else { (12, 20) };
        if z >= 28 && within(wide, x) && y > 0 && y < H - 1 {
            let mouth = within((14, 18), x) && within((1, 4), y) && !(y == 4 && (x == 14 || x == 18));
            if mouth && z < 32 {
                return if y == 1 && z > 28 { EMBER } else if y == 2 && z > 28 && (x + z) % 2 == 0 { FIRE } else { AIR };
            }
            if mouth && z == 32 { return if y < 4 { EMBER } else { MAGMA }; }
            if y % 4 == 0 { return RIVETED; }
            return if x == wide.0 || x == wide.1 { STEEL_DARK } else if worn > 0.60 { RUST_PLATE } else { DARK_BRICK };
        }
        if z == 27 && y == 1 && within((13, 19), x) { return st(STEEL_DARK, shape::SLAB); }
        if edge || y == H - 1 {
            let along = if x == 0 || x == W - 1 { z } else { x };
            if y == 0 || y == H - 1 { return STEEL_DARK; }
            return if along % 6 == 3 { STEEL_DARK } else if y < 5 { DARK_BRICK } else if y == 5 || y == 11 { RIVETED } else if worn > 0.52 { RUST_HEAVY } else { CORRUGATED_RUST };
        }
        // ---- the floor: plate, and the pit in it with a gutter from the furnace
        let pit = within((4, 9), x) && within((19, 24), z);
        if y == 0 {
            if pit || (x == 12 && within((22, 27), z)) || (z == 22 && within((10, 12), x)) { return MAGMA; }
            if within((2, 11), x) && within((17, 26), z) { return HAZARD; }
            if (x == 16 || z == 16) && !pit { return GRATE; }
            return if worn > 0.56 { CONCRETE_DARK } else { TREAD_PLATE };
        }
        if y == 1 && within((3, 10), x) && within((18, 25), z) && !pit && !(z == 22 && x == 10) { return st(STEEL_DARK, shape::SLAB); }
        // ---- pillars, beams under the roof, the rails of the crane
        if (x == 1 || x == W - 2) && z % 6 == 3 && y < H - 1 { return STEEL_DARK; }
        if y == H - 2 && z % 6 == 3 { return RIVETED; }
        if y == H - 3 && (x == 13 || x == 20) { return RUST_PLATE; }
        if (x == 13 || x == 20) && z == 15 && y < H - 3 { return STEEL_DARK; }
        // ---- a walk along the left wall, with a rail
        if y == 7 && within((1, 3), x) { return if x == 3 { STEEL_DARK } else { GRATE }; }
        if y == 8 && x == 3 { return st(IRON, shape::FENCE); }
        if x == 3 && z % 6 == 3 && y < 7 { return st(STEEL_DARK, shape::POST); }
        // ---- two presses at the right: a bar glows under the ram
        for z0 in [8, 17] {
            if within((25, 30), x) && within((z0, z0 + 4), z) {
                let leg = (z == z0 || z == z0 + 4) && x > 25;
                if within((9, 14), y) { return if y == 9 || y == 14 { RIVETED } else if worn > 0.5 { RUST_PLATE } else { GREEBLE_RUST }; }
                if leg && y < 9 { return if y < 3 { RIVETED } else { RUST_PLATE }; }
                if y < 3 && x > 25 { return STEEL_DARK; }
                if y == 3 && within((26, 28), x) && within((z0 + 1, z0 + 3), z) { return st(EMBER, shape::SLAB); }
                if within((5, 8), y) && within((27, 28), x) && within((z0 + 1, z0 + 3), z) { return if y == 5 { STEEL } else { st(STEEL_DARK, shape::CUBE) }; }
            }
        }
        // ---- pipes
        if x == W - 2 && (z == 25 || z == 26 || z == 5) { return PIPES; }
        if x == W - 2 && y == 12 { return GREEBLE_RUST; }
        // ---- the ladle, on two chains
        if within((16, 18), x) && within((18, 20), z) {
            if within((10, 12), y) { return if y == 12 && x == 17 && z == 19 { MAGMA } else if y == 12 { RIVETED } else { RUST_HEAVY }; }
            if y > 12 && z == 19 && x != 17 { return CHAIN; }
        }
        // ---- lamps on chains
        for (lx, ly, lz) in LAMPS {
            if x == lx && z == lz { if y == ly { return LAMP_WARM; } if y > ly { return CHAIN; } }
        }
        AIR
    }
}
const LAMPS: [(i32, i32, i32); 4] = [(6, 9, 7), (24, 8, 5), (12, 8, 31 - 6), (22, 9, 24)];
impl Overlay for Ground {
    fn grade(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let out = (self.0.x as f32 - 6.0 - x).max(x - (self.0.x + W) as f32 - 6.0).max((self.0.z as f32 - 6.0 - z).max(z - (self.0.z + D) as f32 - 6.0));
        (out < 30.0).then(|| (self.0.y as f32 + 0.5, (1.0 - out / 30.0).clamp(0.0, 1.0)))
    }
    fn cleared(&self, x: i32, z: i32) -> bool {
        x > self.0.x - 6 && x < self.0.x + W + 6 && z > self.0.z - 6 && z < self.0.z + D + 6
    }
    fn stamp(&self, col: &mut Column, _: &dyn Fn(i32, i32) -> i32) {
        let (ox, oz) = (col.cx * CS, col.cz * CS);
        for z in self.0.z.max(oz)..(self.0.z + D).min(oz + CS) {
            for x in self.0.x.max(ox)..(self.0.x + W).min(ox + CS) {
                for y in 0..H { col.set(x - ox, self.0.y + y, z - oz, Ground::block(x - self.0.x, y, z - self.0.z)); }
            }
        }
    }
    fn skyline(&self, _: f32, _: f32, _: f32, _: f32, _: u8, _: &mut Vec<Mass>) {}
    fn paint(&self, _: f32, _: f32) -> Option<State> { None }
}
/// What it is to the air.
fn works(o: Vec3, pours: bool) -> Works {
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z);
    let vent = |at: Vec3, way: [f32; 3], what: Fx, much: f32| Vent { at, way: Vec3::from(way).normalize(), what, much };
    let mut vents = vec![
        vent(v(15.2, 2.1, 29.2), [0.0, 1.0, -0.55], Fx::Fire, 9.0), vent(v(16.6, 2.0, 28.9), [0.0, 1.0, -0.6], Fx::Fire, 11.0), vent(v(18.0, 2.1, 29.4), [0.0, 1.0, -0.5], Fx::Fire, 8.0),
        vent(v(16.5, 3.6, 28.0), [0.0, 0.5, -1.0], Fx::Embers, 2.4), vent(v(16.5, 4.6, 27.8), [0.0, 1.0, -0.35], Fx::Smoke, 3.0),
        // the ladle spits
        vent(v(17.5, 13.1, 19.5), [-0.3, 1.0, -0.1], Fx::Fire, 13.0), vent(v(17.0, 13.0, 19.0), [-0.6, 1.0, -0.4], Fx::Embers, 3.0), vent(v(16.2, 12.9, 18.4), [-0.6, 0.7, -0.5], Fx::Slag, 0.9),
        vent(v(17.8, 13.6, 19.5), [0.2, 1.0, 0.0], Fx::Smoke, 3.5),
        // over the pit
        vent(v(7.0, 1.3, 21.5), [0.0, 1.0, 0.0], Fx::Embers, 1.6), vent(v(6.0, 1.4, 22.5), [0.1, 1.0, 0.0], Fx::Smoke, 2.0),
        // pipes leak
        vent(v(30.8, 4.2, 25.5), [-1.0, 0.25, -0.2], Fx::Steam, 1.6), vent(v(2.4, 6.8, 12.5), [0.6, -0.7, 0.1], Fx::Steam, 1.2), vent(v(30.7, 9.5, 5.4), [-0.8, 0.1, 0.5], Fx::Steam, 1.2),
        vent(v(26.4, 8.9, 10.0), [0.0, -1.0, 0.0], Fx::Oil, 1.0),
    ];
    if pours { vents.push(vent(v(15.95, 11.9, 19.2), [-1.0, -0.2, 0.0], Fx::Pour, 1.3)); }
    Works {
        lo: v(1.0, 1.0, 1.0), hi: v(W as f32 - 1.0, H as f32 - 1.0, D as f32 - 1.0), fume: 1.0, slab: None, thins: [0.0; 2], mouth: Vec3::NEG_Z,
        fires: vec![
            Hearth { at: v(16.5, 2.9, 26.8), reach: 38.0, power: 1.5, seed: 1, ..Default::default() }, Hearth { at: v(17.3, 14.0, 19.4), reach: 28.0, power: 0.85, seed: 2, ..Default::default() },
            Hearth { at: v(7.0, 2.0, 22.0), reach: 22.0, power: 0.70, seed: 3, ..Default::default() }, Hearth { at: v(25.7, 3.5, 10.5), reach: 13.0, power: 0.30, seed: 4, ..Default::default() },
        ],
        baths: vec![Bath { at: v(7.0, 1.03, 22.0), half: Vec2::new(3.0, 3.0), heat: 0.46 }],
        lamps: LAMPS.iter().map(|(x, y, z)| Cone { at: v(*x as f32 + 0.5, *y as f32 - 0.05, *z as f32 + 0.5), way: Vec3::NEG_Y, hue: [1.0, 0.70, 0.30], power: 1.1, reach: 6.5, wide: 0.52 }).collect(),
        vents, ..Default::default()
    }
}

/// One machine at work in there.
struct One { key: u64, kind: Kind, make: &'static station::Make, spec: Spec, at: Affine3A, rig: Option<Arc<Rig>>, score: Option<Score>, pose: Pose, frame: Frame, who: Vec<Body>, t: f32, seed: u64, option: u8, guest: Option<Guest> }
/// Somebody real in one of them, held as it holds them (`milled.rs`). They keep all their limbs: that is for whoever shows one machine by itself.
struct Guest { rig: Gd<NpcRig>, make: Make, pieces: Pieces, new: bool }
impl Guest {
    /// They do what they do for so long, in the grip of it. Where that has got them, for the machine to take its places by.
    fn held(&mut self, held: &bloom_mill::body::Held, room: Affine3A, dt: f32, on: &mut Gd<Node3D>) -> Option<Body> {
        let m = Milled { room, held: held.clone(), ..Default::default() };
        let mut mood = Mood::default();
        mood.add("fear", 0.9);
        let mut r = self.rig.bind_mut();
        let left = self.pieces.hold(&mut r, &m, &self.make, on, self.new);
        let far = |_: f32, _: f32, y: f32| (y - 60.0, Vec3::Y);
        let d = Drive {
            pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: m.held.sees.map(|s| room.transform_point3(s)), mood, signs: Signs { light: 0.3, ..Default::default() }, talk: 0.0,
            hurt: [0.0; 6], shock: 0.0, seat: 0.45, wind: Vec3::ZERO, hold: [0; 2], arm: None, view: None, reel: None, woe: Default::default(), make: Some(&left), ground: &far,
        };
        if let Some(a) = &mut r.anim { a.update(dt.max(1e-4), &d); }
        self.new = false;
        self.pieces.body(&r, &room)
    }
    fn show(&mut self, store: &Store) {
        let mut r = self.rig.bind_mut();
        let Some(node) = r.anim.as_ref().and_then(|a| a.node()) else { return };
        r.base_mut().set_transform(conv::xf(&node, 1.0));
        let l = lit::light(&mut Reader::new(store), Vec3::from(node.translation) + Vec3::Y);
        r.light(Vector4::new(l[0], l[1], l[2], l[3]));
        r.show(Some(0.0));
    }
}
/// The hall as it runs.
#[derive(Default)]
pub struct Trial {
    pub origin: Vec3,
    floor: Floor,
    all: Vec<One>,
    pours: bool,
    told: bool,
    lit: f32,
}
/// Put it up, instead of the land that would be there.
pub fn raise(map: &Map, opts: &VarDictionary) -> Option<(Arc<dyn Overlay>, Trial)> {
    let g = Ground::find(map)?;
    let o = g.0.as_vec3();
    let num = |k: &str, d: f64| opts.get(k).and_then(|v| v.try_to::<f64>().ok().or_else(|| v.try_to::<i64>().ok().map(|i| i as f64))).unwrap_or(d) as f32;
    let words = |k: &str, d: &str| opts.get(k).map(|v| v.to_string()).unwrap_or(d.into());
    // `makes=undoer,cuber`: where they stand is written here; more of them go in rows, for counting what they cost
    let places = [(22.0, 11.5, 0.0f32), (9.0, 11.0, 0.0), (22.0, 20.5, -12.0), (12.0, 20.0, 20.0)];
    let mut all = vec![];
    for (i, id) in words("makes", "undoer,cuber").split(',').enumerate() {
        let Some(make) = station::by_id(id) else { continue };
        let (x, z, turn) = places.get(i).copied().unwrap_or((6.0 + (i % 5) as f32 * 5.5, 5.0 + (i / 5) as f32 * 5.0, 0.0));
        let spec = Spec { variant: 0, long: 6.0, house: num("house", 0.0) as u8 };
        all.push(One { key: i as u64 + 1, kind: Kind::of(make.id, &spec), make, spec, at: Affine3A::from_rotation_translation(Quat::from_rotation_y(turn.to_radians()), o + Vec3::new(x, 1.0, z)), rig: None, score: None, pose: Rig::bare(1, 1).still(), frame: Frame::default(), who: vec![], t: num(&format!("t{i}"), num("t", 6.0) as f64), seed: num("seed_of", 1.0) as u64 + i as u64, option: num("option", 0.0) as u8, guest: None });
    }
    Some((Arc::new(g), Trial { origin: o, all, pours: num("pours", 0.0) > 0.5, ..Default::default() }))
}
impl Trial {
    /// Once a frame.
    pub fn show(&mut self, dt: f32, cam: Vec3, on: &mut Gd<Node3D>, store: &Arc<Store>, air: &mut Air) {
        if !self.told {
            self.told = true;
            air.house(Some(works(self.origin, self.pours)));
        }
        self.lit -= dt;
        let relight = self.lit <= 0.0;
        if relight { self.lit = 1.0; }
        let fig = Figure::new(1.65);
        for m in &mut self.all {
            if !self.floor.put(m.key, m.kind, m.at, on, true) { continue; }
            let rig = m.rig.get_or_insert_with(|| self.floor.rig(m.key).expect("it stands")).clone();
            if relight {
                let mut r = Reader::new(store);
                self.floor.light(m.key, &mut |p| { let c = p.floor().as_ivec3(); if full_opaque(r.get(c.x, c.y, c.z)) { [0.0, 0.0, 0.0, -1.0] } else { lit::light(&mut r, p) } });
            }
            let score = m.score.get_or_insert_with(|| (m.make.score)(&rig, &m.spec, &Job { option: m.option, seed: m.seed, has: 63, tall: 1.65, grade: 4, awake: true, cruel: 0.5, fight: 0.7, much: 0.5, ..Default::default() }));
            let (from, to) = (m.t, m.t + dt);
            crate::laps::lap("mill: poses", || {
                rig.still_into(&mut m.pose);
                (m.pose.now, m.pose.rate) = (to, 1.0);
                (m.make.habit)(&rig, &m.spec, &mut m.pose, &Now { clock: to, run: to, rate: 1.0, t: Some(to), eyes: Some(m.at.inverse().transform_point3(cam)), mood: 0.3, awake: 1.0, seed: m.key as u32, ..Default::default() });
                score.pose(&mut m.pose, to);
                rig.solve_parts(&m.pose, &m.who, &mut m.frame);
                let held = score.held(&rig, &m.pose, &m.frame, &m.who, to);
                m.who = held.iter().map(|h| fig.pose(h, to)).collect();
                if let (Some(g), Some(h)) = (&mut m.guest, held.first()) {
                    if let Some(b) = g.held(h, m.at, dt, on) { m.who[0] = b; }
                }
                rig.solve_into(&m.pose, &m.who, &mut m.frame);
                self.floor.pose(m.key, &m.pose, &m.frame);
            });
            crate::laps::lap("mill: air", || air.machine(&Step { key: m.key, rig: &rig, pose: &m.pose, frame: &m.frame, who: &m.who, score: Some(score), from, to, run: to, at: m.at }, &mut Blocks(Reader::new(store))));
            if let Some(g) = &mut m.guest { g.show(store); }
            m.t = if to > score.long { 0.0 } else { to };
        }
        crate::laps::lap("mill: poses", || { self.floor.shadows(&|at| air.shadowed(at)); self.floor.flush(); });
    }
    /// Somebody is put into the n-th of them.
    pub fn invite(&mut self, n: usize, rig: Gd<NpcRig>) {
        let make = rig.bind().made_of();
        if let (Some(m), Some(make)) = (self.all.get_mut(n), make) { m.guest = Some(Guest { rig, make, pieces: Pieces::default(), new: true }); }
    }
}
