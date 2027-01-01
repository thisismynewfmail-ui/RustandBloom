//! Parts of buildings that move, on screen: wheels, fingers, the hands of clocks, a train between two sheds.
//!
//! What they are made of and where they are at a moment is the core's business (`civ::mover`). Here each
//! gets one mesh when somebody comes near, and is put where it belongs every frame it could be seen.

use crate::conv;
use crate::terrain::BloomTerrain;
use crate::world::BloomWorld;
use bloom_core::civ::mover::{Motion, Mover};
use bloom_core::civ::place::Placed;
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::lit::{Air, Lit};
use glam::{Quat, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::MeshInstance3D;
use godot::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use std::sync::Arc;

/// Town, lot, and which of its moving parts.
pub type Key = (u16, u16, u16);

struct Part {
    of: Arc<Placed>,
    /// its still point in the world, and the way the building is turned
    at: Vec3,
    yaw: Quat,
    reach: f32,
    node: Gd<MeshInstance3D>,
    seen: bool,
    lit: Lit,
    /// where it is at this moment, and how it is turned
    now: (Vec3, Quat),
    /// what of it one can push against and stand on, round its still point
    solid: Vec<[f32; 6]>,
}
impl Part {
    fn mover(&self, k: u16) -> &Mover {
        &self.of.plan.c.movers[k as usize]
    }
    /// Is it a car of a train?
    fn runs(&self) -> bool {
        self.of.plan.c.movers.first().is_some_and(|m| matches!(m.motion, Motion::Track { .. }))
    }
}

/// Where a body stands on something that moves: on what, where on it, and where that was.
#[derive(Clone, Copy)]
pub struct Footing {
    on: Key,
    at: Vec3,
    was: Vec3,
    turn: Quat,
}

#[derive(Default)]
pub struct Movers {
    all: FxHashMap<Key, Part>,
    t: f64,
    frame: usize,
    pub air: Air,
}

/// What a train goes by among the buildings of a town: no town has so many.
const TRAIN: u16 = 60_000;
/// From how far off one sees a train.
const FAR_TRAIN: f32 = 460.0;
/// How far off a part that size is still worth moving.
fn far(reach: f32) -> f32 {
    (90.0 + reach * 16.0).min(420.0)
}

impl Movers {
    /// Keep the parts of the buildings near the viewer, and let the rest go. A few new ones a call:
    /// making a mesh is not free.
    pub fn stock(&mut self, near: &[((u16, u16), Arc<Placed>)], cam: Vec3, terrain: &Gd<BloomTerrain>, parent: &mut Gd<Node3D>) {
        let here: FxHashSet<(u16, u16)> = near.iter().map(|n| n.0).collect();
        self.all.retain(|k, p| {
            // (a train is wherever it is, and not where its line begins)
            let stay = here.contains(&(k.0, k.1)) && (p.runs() || (p.at - cam).length() < far(p.reach) + 40.0);
            if !stay {
                p.node.queue_free();
            }
            stay
        });
        let mut made = 0;
        for (l, of) in near {
            for (k, m) in of.plan.c.movers.iter().enumerate() {
                let key = (l.0, l.1, k as u16);
                if self.all.contains_key(&key) {
                    continue;
                }
                let s = &of.stand;
                let (x, z) = s.point(m.at[0], m.at[2]);
                let at = Vec3::new(x, s.y as f32 + m.at[1], z);
                let reach = m.reach();
                let runs = matches!(m.motion, Motion::Track { .. });
                if !runs && (at - cam).length() > far(reach) {
                    continue;
                }
                let mut node = MeshInstance3D::new_alloc();
                node.set_mesh(&terrain.bind().quads(&m.quads()));
                node.set_cast_shadows_setting(if reach > 2.5 { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
                parent.add_child(&node);
                let yaw = Quat::from_rotation_y(-(s.rot as f32) * std::f32::consts::FRAC_PI_2);
                self.all.insert(key, Part { of: of.clone(), at, yaw, reach, node, seen: true, lit: Lit::default(), now: (at, yaw), solid: m.solids() });
                made += 1;
                if made == 3 {
                    return;
                }
            }
        }
    }

    pub fn show(&mut self, dt: f32, cam: Vec3, wind: f32, hour: f32, store: &Arc<Store>) {
        self.t += dt as f64;
        self.frame += 1;
        let mut r = Reader::new(store);
        for (n, (k, p)) in self.all.iter_mut().enumerate() {
            let late = (k.0 as f64 * 13.7 + k.1 as f64 * 5.3) % 97.0;
            let runs = p.runs();
            if runs {
                let (off, turn) = p.mover(k.2).pose((self.t + late) as f32, wind, hour);
                p.now = (p.at + off, turn);
            }
            let on = if runs { (p.now.0 - cam).length() < FAR_TRAIN } else { (p.at - cam).length() < far(p.reach) };
            if on != p.seen {
                p.seen = on;
                p.node.set_visible(on);
            }
            if !on {
                continue;
            }
            // (each building keeps its own time, or a street of them would all move at once)
            let (off, turn) = p.mover(k.2).pose((self.t + late) as f32, wind, hour);
            let at = p.at + p.yaw * off;
            p.now = (at, p.yaw * turn);
            node_at(&mut p.node, at, p.yaw * turn);
            // the light changes slowly, and the best of what falls on it will do
            if (n + self.frame).is_multiple_of(12) || self.frame < 3 {
                let c = at.floor().as_ivec3();
                let v = [(0, 0, 0), (0, 2, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)].map(|(a, b, c2)| r.light(c.x + a, c.y + b, c.z + c2));
                let q = |s: u32| v.iter().map(|l| l >> s & 15).max().unwrap_or(0) as f32 / 15.0;
                p.lit.feel(&mut r, at, dt * 12.0, &self.air);
                p.lit.cell = [q(8), q(4), q(0), q(12)];
                conv::lit(&mut p.node, &p.lit);
            }
        }
    }
}

impl Movers {
    /// What there is of them between two corners to push against, where they are just now, and of which it is.
    pub fn solids(&self, lo: Vec3, hi: Vec3, out: &mut Vec<(Key, [f32; 6])>) {
        let (mid, far) = ((lo + hi) * 0.5, (hi - lo).length() * 0.5);
        for (k, p) in self.all.iter().filter(|(_, p)| !p.solid.is_empty() && (p.now.0 - mid).length() < if p.runs() { 8.0 } else { p.reach } + far) {
            let near = p.now.1.inverse() * (mid - p.now.0);
            let m = glam::Mat3::from_quat(p.now.1);
            let size = glam::Mat3::from_cols(m.x_axis.abs(), m.y_axis.abs(), m.z_axis.abs());
            // (a block at a slant has no straight sides: somewhat less than what it would take to box it in)
            let snug = if [size.x_axis, size.y_axis, size.z_axis].iter().all(|v| v.max_element() > 0.9995) { 1.0 } else { 0.84 };
            for b in &p.solid {
                let (a, b) = (Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5]));
                let (c, half) = ((a + b) * 0.5, (b - a) * 0.5);
                if (c - near).length_squared() > (far + 1.0) * (far + 1.0) {
                    continue;
                }
                let (c, half) = (p.now.0 + p.now.1 * c, size * half * snug);
                let (a, b) = (c - half, c + half);
                if a.cmplt(hi).all() && b.cmpgt(lo).all() {
                    out.push((*k, [a.x, a.y, a.z, b.x, b.y, b.z]));
                }
            }
        }
    }
    pub fn foot_on(&self, on: Key, at: Vec3) -> Option<Footing> {
        let (o, turn) = self.all.get(&on)?.now;
        Some(Footing { on, at: turn.inverse() * (at - o), was: at, turn })
    }
    /// How far whoever stands there has been carried since, and how far round.
    pub fn carried(&self, f: &Footing) -> Option<(Vec3, f32)> {
        let (o, turn) = self.all.get(&f.on)?.now;
        let v = turn * f.turn.inverse() * Vec3::Z;
        Some((o + turn * f.at - f.was, v.x.atan2(v.z)))
    }
}

fn node_at(n: &mut Gd<MeshInstance3D>, at: Vec3, turn: Quat) {
    let m = glam::Mat3::from_quat(turn);
    n.set_transform(Transform3D::new(Basis::from_cols(conv::v3(m.x_axis), conv::v3(m.y_axis), conv::v3(m.z_axis)), conv::v3(at)));
}

impl BloomWorld {
    /// Every building near enough that something of it might be seen to move.
    pub(crate) fn moving(&self, c: Vec3) -> Vec<((u16, u16), Arc<Placed>)> {
        let Some(land) = &self.land else { return vec![] };
        let mut v = vec![];
        for t in &land.towns {
            let (dx, dz) = ((t.x0 + t.n / 2) as f32 - c.x, (t.z0 + t.n / 2) as f32 - c.z);
            if dx.hypot(dz) > t.radius + 440.0 {
                continue;
            }
            for (li, l) in t.lots.iter().enumerate().filter(|l| l.1.geared) {
                let (w, d) = l.stand.span();
                let off = (l.stand.x as f32 + w as f32 * 0.5 - c.x).hypot(l.stand.z as f32 + d as f32 * 0.5 - c.z);
                // (great things are seen to turn from across the town)
                if off < if w.max(d) > 40 { 400.0 } else { 170.0 } && land.stands((t.place, li as u16)) {
                    v.push((off, (t.place, li as u16)));
                }
            }
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        // (first what runs over the streets: there are never many of them)
        let trains = land.towns.iter().filter(|t| !t.runs.is_empty() && ((t.x0 + t.n / 2) as f32 - c.x).hypot((t.z0 + t.n / 2) as f32 - c.z) < t.radius + FAR_TRAIN).flat_map(|t| land.trains(t.place).iter().cloned().enumerate().map(|(k, p)| ((t.place, TRAIN + k as u16), p)).collect::<Vec<_>>());
        trains.chain(v.into_iter().filter_map(|(_, l)| Some((l, land.at_hand(l.0, l.1)?))).filter(|p| !p.1.plan.c.movers.is_empty())).collect()
    }
}
