//! Whatever is not rigid in a nest: what goes round the neck of somebody who is walked somewhere, the hoses between a frame and whoever hangs in it, what a wright has instead of fingers.
//!
//! Each of them is what the collar's chain is (`bloom_core/src/anim/links.rs`): every joint of it falls, swings, lies against walls and furniture and against the very limbs it hangs on, and passes the pull on; only that the
//! links are of something else, and grew. And it goes the other way too: where one of them moves on somebody's skin, they feel it there ([`Cords::touches`]), and what they make of that is up to them (`life/sense.rs`).

use crate::cast::Cast;
use crate::conv;
use bloom_core::anim::links::{Links, Round, PITCH};
use bloom_core::life::med::Part;
use bloom_core::life::person::Id;
use bloom_core::life::space::Solid;
use bloom_core::world::chunk::{Reader, Store};
use glam::Vec3;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{ArrayMesh, MultiMesh, MultiMeshInstance3D};
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::f32::consts::TAU;
use std::sync::Arc;

/// What one of them is of: how thick, and which row of the painting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    /// round a neck, and in a hand: violet, ringed, and warm
    Lead,
    /// black, with something going through it
    Hose,
    /// thin as a finger, and at the end of an arm where fingers ought to be
    Feeler,
}
impl Sort {
    fn thick(self) -> f32 {
        match self { Sort::Lead => 0.021, Sort::Hose => 0.015, Sort::Feeler => 0.010 }
    }
}
/// One that there is to be in this picture.
#[derive(Clone, Copy, Debug)]
pub struct Tied {
    pub key: u64,
    pub sort: Sort,
    pub from: Vec3,
    /// nothing: the end of it is loose
    pub to: Option<Vec3>,
    pub long: f32,
    /// on whom it hangs, and who feels it
    pub on: Id,
}
struct Strand {
    links: Links,
    was: Vec<Vec3>,
    node: Gd<MultiMeshInstance3D>,
    mesh: Gd<MultiMesh>,
    sort: Sort,
    seen: u32,
    hush: f32,
}
#[derive(Default)]
pub struct Cords {
    all: FxHashMap<u64, Strand>,
    bead: Option<Gd<ArrayMesh>>,
    solid: Solid,
    turn: u32,
    /// who has felt one of them on their skin since anybody last asked: where, and how it went over them, metres a second
    pub touches: Vec<(Id, Part, f32)>,
    quiet: FxHashMap<(Id, u8), f32>,
}
/// (more than that nobody has ever looked at at once)
const MOST: usize = 44;

/// One link of it: a bead that is thicker in the middle, as long as from one joint to the next.
fn bead() -> Gd<ArrayMesh> {
    const SIDES: usize = 8;
    const ROWS: [(f32, f32); 5] = [(-0.54, 0.78), (-0.30, 0.98), (0.0, 1.08), (0.30, 0.98), (0.54, 0.78)];
    let (mut p, mut n, mut uv, mut t) = (vec![], vec![], vec![], vec![]);
    for (z, r) in ROWS {
        for i in 0..=SIDES {
            let a = i as f32 / SIDES as f32 * TAU;
            p.push(Vector3::new(a.cos() * r, a.sin() * r, z));
            n.push(Vector3::new(a.cos(), a.sin(), z * 0.8).normalized());
            uv.push(Vector2::new(i as f32 / SIDES as f32, z + 0.5));
        }
    }
    let w = SIDES as i32 + 1;
    for r in 0..ROWS.len() as i32 - 1 { for i in 0..SIDES as i32 { let a = r * w + i; t.extend([a, a + 1, a + w, a + 1, a + w + 1, a + w]); } }
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(p).to_variant());
    a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(n).to_variant());
    a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(uv).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(t).to_variant());
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a.upcast_any_array());
    m.surface_set_material(0, &crate::kept::materials("nest_cord", || vec![crate::world::shader("res://shaders/nest_cord.gdshader")])[0]);
    m
}
/// Which part of a body one of the round things is that `Cast::limbs` gives (its order stands in `cast::rounds_at`).
fn part_of(i: usize) -> Part {
    match i { 0 | 1 => Part::Hips, 2 | 3 => Part::Belly, 4 | 5 => Part::Chest, 6 => Part::Neck, 7 => Part::UpArmL, 8 => Part::ForeArmL, 9 => Part::ThighL, 10 => Part::ShinL, 11 => Part::UpArmR, 12 => Part::ForeArmR, 13 => Part::ThighR, _ => Part::ShinR }
}

impl Cords {
    /// All there are to be in this picture; whatever is not among them any more is gone.
    pub fn show(&mut self, dt: f32, eye: Vec3, mut want: Vec<Tied>, cast: &Cast, on: &mut Gd<Node3D>, store: &Arc<Store>, wind: Vec3) {
        self.turn = self.turn.wrapping_add(1);
        want.retain(|t| t.from.is_finite() && t.to.is_none_or(|q| q.is_finite()));
        want.sort_by(|a, b| a.from.distance_squared(eye).total_cmp(&b.from.distance_squared(eye)));
        want.truncate(MOST);
        self.quiet.retain(|_, t| { *t -= dt; *t > 0.0 });
        let mut limbs: FxHashMap<Id, Vec<Round>> = FxHashMap::default();
        for t in want {
            let mesh = self.bead.get_or_insert_with(bead).clone();
            let turn = self.turn;
            let s = self.all.entry(t.key).or_insert_with(|| {
                let mut m = MultiMesh::new_gd();
                m.set_transform_format(TransformFormat::TRANSFORM_3D);
                m.set_use_colors(true);
                m.set_use_custom_data(true);
                m.set_mesh(&mesh);
                m.set_instance_count((t.long / PITCH) as i32 + 8);
                let mut node = MultiMeshInstance3D::new_alloc();
                node.set_multimesh(&m);
                on.add_child(&node);
                Strand { links: Links::new(t.from, t.to.unwrap_or(t.from - Vec3::Y * t.long * 0.8), t.long), was: vec![], node, mesh: m, sort: t.sort, seen: turn, hush: 0.0 }
            });
            s.seen = turn;
            // ---- what is solid near by; and them, limb by limb
            let far = t.from.distance(eye);
            let (mut lo, mut hi) = (t.from, t.from);
            for p in s.links.p.iter().chain(t.to.iter()) { (lo, hi) = (lo.min(*p), hi.max(*p)); }
            let (lo, hi) = (lo - 0.25, hi + 0.25);
            let mut r = Reader::new(store);
            self.solid.b.clear();
            if far < 12.0 && (hi - lo).max_element() < 6.0 {
                self.solid.gather(&mut r, None, lo, hi);
                self.solid.b.extend(cast.furniture(store, lo, hi));
            }
            let own = limbs.entry(t.on).or_insert_with(|| if t.on != 0 && far < 14.0 { cast.limbs(t.on) } else { vec![] });
            if dt > 0.0 {
                s.was.clone_from(&s.links.p);
                s.links.step(dt, t.from, t.to, t.long, &self.solid.b, own, wind * 0.3);
                // ---- where it goes over somebody's skin
                if t.on != 0 && far < 14.0 && s.was.len() == s.links.p.len() {
                    for (p, w) in s.links.p.iter().zip(&s.was).skip(1).step_by(3) {
                        for (i, c) in own.iter().enumerate() {
                            let ab = c.b - c.a;
                            let k = ((*p - c.a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                            if (*p - (c.a + ab * k)).length() > c.r + 0.022 { continue }
                            let v = ((*p - *w) / dt - c.vel).length();
                            if v > 0.35 && !self.quiet.contains_key(&(t.on, i as u8)) { self.quiet.insert((t.on, i as u8), 1.6); self.touches.push((t.on, part_of(i), v.min(3.0))); }
                        }
                    }
                }
            }
            // ---- and as it looks
            let poses = s.links.poses();
            let n = poses.len().min(s.mesh.get_instance_count() as usize);
            s.mesh.set_visible_instance_count(n as i32);
            let thick = s.sort.thick();
            let row = s.sort as u8 as f32 / 4.0;
            let mut lit = Color::from_rgba(0.0, 0.0, 0.0, 1.0);
            for (i, (p, q)) in poses.into_iter().take(n).enumerate() {
                // (thinner towards a loose end)
                let k = i as f32 / n.max(1) as f32;
                let w = thick * if t.to.is_none() { 1.0 - 0.72 * k * k } else { 1.0 };
                let b = Basis::from_quaternion(Quaternion::new(q.x, q.y, q.z, q.w)) * Basis::from_scale(Vector3::new(w, w, PITCH * 1.06));
                s.mesh.set_instance_transform(i as i32, Transform3D::new(b, conv::v3(p)));
                if i % 6 == 0 {
                    let l = r.light(p.x.floor() as i32, (p.y + 0.1).floor() as i32, p.z.floor() as i32);
                    let f = |s: u32| (l >> s & 15) as f32 / 15.0;
                    lit = Color::from_rgba(f(8), f(4), f(0), f(12));
                }
                s.mesh.set_instance_custom_data(i as i32, lit);
                s.mesh.set_instance_color(i as i32, Color::from_rgba(row, k, (i % 7) as f32 / 7.0, 1.0));
            }
            s.hush -= dt;
            s.links.rattle();
        }
        let turn = self.turn;
        self.all.retain(|_, s| { let stays = s.seen == turn; if !stays { s.node.queue_free(); } stays });
    }
}
