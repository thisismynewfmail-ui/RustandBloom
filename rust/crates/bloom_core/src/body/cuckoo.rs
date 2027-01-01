//! A cuckoo with nobody's face on, as something that walks: the bodies that `bloom_mill/src/nest/cuckoo.rs` models, hung on the skeleton that everybody has.
//!
//! They are built like people as far as joints go, so whatever moves a person moves them: they walk, sit, point, are knocked down, and turn their heads to whoever speaks. What is modelled over there is stiff,
//! a part to a joint; what goes over a joint in one piece bends with both. What they look like when they do have a face on is nobody's business here: that is an ordinary body, and `life/nest/mask.rs` says whose.

use super::build::{PersonLook, PersonMesh};
use super::face::{FaceLook, FaceState, Glint};
use super::mesh::{Surf, WHITE};
use super::shape::{Condition, Shape, PX};
use super::skeleton::{Rest, B};
use crate::color::{Canvas, Rgb};
use crate::genome::Pheno;
pub use bloom_mill::nest::cuckoo::Caste;
use bloom_mill::nest::cuckoo::{self as made, Joints, Patch};
use bloom_mill::nest::mien::{self, Mien};
use bloom_mill::paint::shines;
use glam::Vec3;
use parking_lot::Mutex;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};

/// What there is to see of one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Figure {
    pub caste: Caste,
    pub seed: u32,
}
/// So many of each sort are drawn, and everybody is one of those. (There are fifty of them in a nest, and each has a painting of their own.)
const DRAWN: u32 = 6;
impl Figure {
    pub fn of(caste: Caste, seed: u32) -> Figure {
        Figure { caste, seed: seed % DRAWN }
    }
    pub fn key(&self) -> u64 {
        crate::rng::splitmix(0xC0C0 ^ (self.caste as u64) << 8 ^ (self.seed as u64) << 16)
    }
    /// Metres, from the soles to the crown. (Horns are not counted: they go through a door on the slant.)
    pub fn tall(&self) -> f32 {
        self.caste.build().tall
    }
    pub fn shape(&self, p: &Pheno) -> Shape {
        let b = self.caste.build();
        let mut s = Shape::cast(&Pheno { male: true, height: b.tall * 100.0, limb: 0.0, frame: 0.0, shoulder: 0.0, face: 0.0, ..p.clone() }, &Condition { age: 30.0, fat: 0.05, muscle: 0.35, pregnant: 0.0 });
        let h = b.tall * PX;
        let k = h / 53.0;
        // (as thick as they really are, for whatever lies against them, and whoever takes hold of them)
        let t = b.stout * 1.02;
        let w = |m: f32| m * PX / k;
        let (span, hips) = (w(b.span), w(b.hips));
        s.s = k;
        s = s.moulded(
            &[[0.0, span * 0.60, 1.9 * t, 2.2 * t], [3.0, span * 0.86, 2.9 * t, 3.2 * t], [7.0, span * 0.78, 2.8 * t, 3.0 * t], [11.5, hips * 0.90, 2.2 * t, 2.5 * t], [16.0, hips * 1.45, 2.6 * t, 2.9 * t], [20.0, hips * 1.20, 2.2 * t, 2.4 * t]],
            &[[0.0, 1.5 * t, 1.6 * t], [3.0, 1.6 * t, 1.7 * t], [9.5, 1.15 * t, 1.25 * t], [12.0, 1.30 * t, 1.35 * t], [20.0, 0.90 * t, 0.95 * t]],
            &[[0.0, 2.4 * t, 2.3 * t, 2.5 * t, hips], [6.0, 2.2 * t, 2.2 * t, 2.4 * t, hips], [12.5, 1.5 * t, 1.8 * t, 1.6 * t, hips], [17.0, 1.4 * t, 1.5 * t, 1.8 * t, hips], [26.0, 1.0 * t, 1.1 * t, 1.1 * t, hips]],
        );
        (s.h, s.hip, s.waist, s.chest, s.shoulder, s.chin) = (h, b.hip * h, b.waist * h, b.chest * h, b.shoulder * h, b.chin * h);
        (s.crotch, s.knee, s.ankle) = (s.hip - 1.5 * k, b.knee * h, b.ankle * PX);
        (s.head_h, s.head_w, s.head_d) = (h - s.chin, b.head[0] * PX, b.head[1] * PX);
        (s.shoulder_x, s.hip_x, s.neck_r) = (b.span * PX, b.hips * PX, 1.8 * t * k);
        let joint = s.shoulder_y();
        (s.elbow, s.wrist, s.hand_len) = (joint - b.upper * PX, joint - (b.upper + b.fore) * PX, b.hand * PX);
        (s.foot_len, s.foot_w, s.stoop) = (b.foot * PX, b.foot_w * PX, 0.0);
        s
    }
}

fn joints(s: &Shape, r: &Rest) -> Joints {
    let at = |b: B| r.at(b) / PX;
    let two = |a: B, b: B| [at(a), at(b)];
    Joints {
        pelvis: at(B::Pelvis), spine: at(B::Spine), chest: at(B::Chest), neck: at(B::Neck), head: at(B::Head), shoulder: s.shoulder / PX, chin: s.chin / PX, crown: s.h / PX,
        clav: two(B::ClavL, B::ClavR), uarm: two(B::UArmL, B::UArmR), farm: two(B::FArmL, B::FArmR), hand: two(B::HandL, B::HandR), fing: two(B::FingL, B::FingR), thumb: two(B::ThumbL, B::ThumbR),
        thigh: two(B::ThighL, B::ThighR), shin: two(B::ShinL, B::ShinR), foot: two(B::FootL, B::FootR), toe: two(B::ToeL, B::ToeR),
    }
}
fn named(n: &str) -> B {
    super::skeleton::NAMES.iter().position(|q| *q == n).map_or(B::Chest, B::from_index)
}

/// Which bones a part belongs to, and how a place on it is shared between the two.
enum Hold { One(B), Bent { a: B, b: B, at: Vec3, along: Vec3, soft: f32 }, Long { a: B, b: B, from: f32, to: f32 } }
impl Hold {
    fn of(name: &str, r: &Rest) -> Hold {
        let two = |c: char| name.split_once(c).map(|(a, b)| (named(a), named(b)));
        if let Some((a, b)) = two('+') {
            let (p, q) = (r.at(a) / PX, r.at(b) / PX);
            return Hold::Bent { a, b, at: q, along: (q - p).normalize_or(Vec3::NEG_Y), soft: (q - p).length() * 0.22 };
        }
        if let Some((a, b)) = two('~') { return Hold::Long { a, b, from: r.at(a).y / PX, to: r.at(b).y / PX } }
        Hold::One(named(name))
    }
    fn share(&self, p: Vec3) -> ([u8; 4], [f32; 4]) {
        let (a, b, t) = match self {
            Hold::One(b) => (*b, *b, 0.0),
            Hold::Bent { a, b, at, along, soft } => (*a, *b, ((p - *at).dot(*along) / soft * 0.5 + 0.5).clamp(0.0, 1.0)),
            Hold::Long { a, b, from, to } => (*a, *b, ((p.y - from) / (to - from).abs().max(0.02) * (to - from).signum()).clamp(0.0, 1.0)),
        };
        let t = t * t * (3.0 - 2.0 * t);
        ([a as u8, b as u8, 0, 0], [1.0 - t, t, 0.0, 0.0])
    }
}

fn put_together(f: &Figure, p: &Pheno) -> PersonMesh {
    let shape = f.shape(p);
    let rest = Rest::new(&shape);
    let j = joints(&shape, &rest);
    let m = made::body(f.caste, f.seed, &j);
    let holds: Vec<Hold> = m.rig.bones.iter().map(|b| Hold::of(if b.name == "base" { "Chest" } else { &b.name }, &rest)).collect();
    let mut body = Surf::default();
    for v in &m.rig.verts {
        // (it was modelled in the room they stand in, and is measured from its joint)
        let at = Vec3::from(m.rig.bones[v.bone as usize].rest.transform_point3(v.p));
        let (bone, wgt) = holds[v.bone as usize].share(at);
        body.pos.push(at.into());
        body.nrm.push(v.n.into());
        body.uv.push(v.uv.into());
        body.col.push(WHITE);
        body.bone.push(bone);
        body.wgt.push(wgt);
    }
    // (they are wound the other way over there)
    for t in m.rig.idx.chunks_exact(3).chain(m.rig.open.chunks_exact(3)) { body.idx.extend([t[0], t[2], t[1]]) }
    // what shines says so in its alpha, and here that is said otherwise: `person.gdshader`
    let px = m.rig.px.iter().map(|q| { let g = shines(q[3]); [q[0], q[1], q[2], if q[3] == 0 { 0 } else if g > 0.45 { 240 } else if g > 0.0 { 216 } else { 255 }] }).collect();
    PersonMesh { body, face: m.face.map_or_else(Surf::default, |q| face_on(&q)), atlas: Canvas { w: m.rig.w, h: m.rig.h, px }, look: face_of(f), rest, shape }
}
/// The front of the head, for a face that moves.
fn face_on(q: &Patch) -> Surf {
    const N: usize = 7;
    let mut s = Surf::default();
    for j in 0..=N { for i in 0..=N {
        let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
        let (p, n) = q.spot(u, v);
        s.pos.push(p.into());
        s.nrm.push(n.into());
        s.uv.push([u.clamp(0.002, 0.998), v.clamp(0.002, 0.998)]);
        s.col.push(WHITE);
        s.bone.push([B::Head as u8, 0, 0, 0]);
        s.wgt.push([1.0, 0.0, 0.0, 0.0]);
        if i < N && j < N { let (k, w) = ((j * (N + 1) + i) as u32, N as u32 + 1); s.idx.extend([k, k + w + 1, k + w, k, k + 1, k + w + 1]); }
    } }
    s
}
fn face_of(f: &Figure) -> FaceLook {
    FaceLook {
        skin: Rgb::hex(0x2F3C41), hair: Rgb::BLACK, iris: [Rgb::BLACK; 2], male: true, age: 30.0, eye_w: 1.0, eye_h: 1.0, eye_gap: 0.0, tilt: 0.0, lash: 0.0, brow: 0.0, arch: 0.0, nose: 0.0, lip: 0.0, freckle: 0.0, liner: 0.0,
        shadow: None, lipstick: None, stubble: 0.0, mole: None, marks: vec![], seed: f.seed as u64, mask: None, born: None, cuckoo: Some(*f),
    }
}

/// The whole of one of them, as `body::build::build` gives it. (Each that has been drawn once is there for good.)
pub fn build(p: &PersonLook, f: &Figure) -> PersonMesh {
    static HAD: OnceLock<Mutex<FxHashMap<Figure, Arc<PersonMesh>>>> = OnceLock::new();
    let had = HAD.get_or_init(Default::default);
    if let Some(m) = had.lock().get(f) { return (**m).clone() }
    let m = Arc::new(put_together(f, &p.pheno));
    had.lock().insert(*f, m.clone());
    (*m).clone()
}

/// The same signs of life that everybody's face is painted from, as one of these shows them.
pub fn paint(f: &Figure, st: &FaceState) -> Canvas {
    let m = Mien {
        gaze: st.gaze, lid: st.lid, squint: st.squint, furrow: (st.furrow[0] + st.furrow[1]) * 0.5, open: st.open, teeth: st.teeth, pupil: (st.pupil[0] + st.pupil[1]) * 0.5,
        life: if matches!(st.glint, Glint::None) { 0.0 } else { st.power.min(1.0) }, clock: st.clock,
    };
    // (for whoever draws it a light in a face is as bright as one on a body)
    let px = mien::paint(f.caste, f.seed, &m).into_iter().map(|q| { let g = shines(q[3]); [q[0], q[1], q[2], if q[3] == 0 { 0 } else if g > 0.35 { 240 } else if g > 0.0 { 216 } else { 255 }] }).collect();
    Canvas { w: mien::FACE, h: mien::FACE, px }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{Animator, Drive, Style};
    use crate::body::skeleton::NB;
    use crate::genome::{Genome, Population, HUMAN};
    use crate::rng::Rng;

    fn pheno() -> Pheno {
        Pheno::of(&Genome::founder(&HUMAN, &Population::default(), true, &mut Rng::new(3)))
    }
    fn flat(_: f32, _: f32, _: f32) -> (f32, Vec3) {
        (0.0, Vec3::Y)
    }
    /// All nine stand on the ground, on their own two feet, and every corner of them hangs on some bone.
    #[test]
    fn all_of_them_stand_on_two_feet() {
        let p = pheno();
        for c in Caste::ALL { for seed in [0, 5] {
            let f = Figure::of(c, seed);
            let m = put_together(&f, &p);
            let b = &m.body;
            assert!(b.pos.len() > 3000 && b.idx.len() % 3 == 0 && b.idx.iter().all(|i| (*i as usize) < b.pos.len()), "{c:?}");
            let (lo, hi) = b.pos.iter().fold((f32::MAX, f32::MIN), |q, v| (q.0.min(v[1]), q.1.max(v[1])));
            assert!(lo > -0.03 && lo < 0.04, "{c:?} stands {lo} m over the ground");
            assert!(hi > f.tall() - 0.06 && hi < f.tall() + 0.55, "{c:?} is {hi} m and not {}", f.tall());
            for (q, w) in b.bone.iter().zip(&b.wgt) { assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-3 && q.iter().all(|b| (*b as usize) < NB)); }
            assert!(!m.face.idx.is_empty() && m.atlas.px.len() == (m.atlas.w * m.atlas.h) as usize);
            // and a face that has something on it, and is not the same with its eyes shut
            let open = paint(&f, &FaceState::default());
            let shut = paint(&f, &FaceState { lid: [0.0; 2], ..Default::default() });
            assert!(open.px.iter().filter(|q| q[3] > 0).count() > 60 && open.px != shut.px, "{c:?}");
        } }
    }
    /// And they walk as anybody does: no foot goes through the ground, and nothing flies off.
    #[test]
    fn they_walk_like_anybody() {
        let p = pheno();
        for c in [Caste::Skimmer, Caste::Warder, Caste::Proctor] {
            let f = Figure::of(c, 1);
            let m = put_together(&f, &p);
            let mut a = Animator::new(m.shape.clone(), Style::of(true, 0.5, 0.5, 0.5), false, 7);
            for i in 0..120 {
                let t = i as f32 / 30.0;
                a.update(1.0 / 30.0, &Drive { vel: Vec3::new(0.0, 0.0, -1.3), pos: Vec3::new(0.0, 0.0, -1.3 * t), ..Drive::still(&flat) });
                for b in [B::FootL, B::FootR, B::Head, B::HandL] {
                    let y = a.frames.pos(b).y / PX;
                    assert!(y > -0.12 && y < f.tall() + 0.1, "{c:?} has {b:?} at {y}");
                }
            }
        }
    }
}
