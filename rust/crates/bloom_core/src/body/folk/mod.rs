//! Everybody who was born, as they are drawn.
//!
//! A blocky figure of four heads, taken as it was from the people of the first of these worlds: a square head with two eyes in it that are set low and wide, a short trunk drawn in at the
//! waist, hips and thighs that carry the weight, long straight legs. All of it comes out of the measures ([`measure`]), and those out of the genes; everything on it is laid over the same
//! rings ([`rings`]), and painted on one sheet ([`sheet`], [`dye`]).
//!
//! What is made out of parts is somebody else's business (`droid`), and nothing here has anything to say about it, except that both can put on the same clothes.

pub mod cut;
pub mod dye;
pub mod gore;
pub mod hats;
pub mod locks;
pub mod maker;
pub mod manner;
pub mod measure;
pub mod mien;
pub mod rings;
pub mod sheet;
pub mod skin;
pub mod strand;
pub mod suit;
pub mod tailor;
pub mod token;
pub mod trim;
pub mod wear;

pub use measure::Measure;
pub use mien::Features;
pub use rings::{Rings, Stand};
pub use strand::Strand;

use glam::Vec3;

/// What there is to know of a body that was born, besides its outline.
#[derive(Clone, Debug, PartialEq)]
pub struct Born {
    pub stand: Stand,
    pub face: Features,
    /// what hangs on them and swings, as they are dressed and combed; and how far whatever else they have on stands off the trunk, squares
    pub strands: Vec<Strand>,
    pub over: f32,
    /// whose ways they have (`cut::Custom`)
    pub custom: u8,
    /// how far their hair stands up over the skull, texels
    pub crest: f32,
}
impl Born {
    /// How far over its joint an arm begins, squares.
    pub const OVER: f32 = 1.42;
    fn on_head(&self, p: Vec3) -> Vec3 {
        (self.stand.at(rings::J::Head) + p) * self.stand.k
    }
    /// The middle of an eye, 0 their left and 1 their right; where the bar over it hangs; and the brow over that. Texels, from the ground between the feet.
    pub fn eye(&self, side: usize) -> Vec3 {
        self.on_head(self.face.eye(side))
    }
    pub fn lid(&self, side: usize) -> Vec3 {
        self.on_head(self.face.lid(side))
    }
    pub fn brow(&self, side: usize) -> Vec3 {
        self.on_head(self.face.brow(side))
    }
}

/// Set the bars over somebody's eyes and their brows where that face has them: the frames of `B::LidL` and the three after it, once the head's is known.
pub fn lift(b: &Born, rest: &Rest, fr: &mut super::skeleton::Frames, st: &super::face::FaceState) {
    let head = fr.0[B::Head.i()];
    for (bone, m) in [B::LidL, B::LidR, B::BrowL, B::BrowR].into_iter().zip(mien::raise(&b.face, st)) {
        let m = glam::Affine3A { translation: m.translation * b.stand.k, ..m };
        fr.0[bone.i()] = head * glam::Affine3A::from_translation(rest.local(bone.i())) * m;
    }
}

/// What there is on a head besides hair, and how far out the hair goes under it.
#[derive(Clone, Copy, Debug, Default)]
pub struct HeadRoom {
    pub form: Option<crate::body::wardrobe::Form>,
    /// how much of the hair is hidden, 0 none of it .. 1 all; and how far it stands off the skull, squares
    pub cover: f32,
    pub volume: f32,
    /// how far what they have on stands off the trunk, squares: whatever is hung over it lies on that
    pub stands: f32,
}

use super::build::{face_look, PersonLook, PersonMesh};
use super::mesh::WHITE;
use super::shape::{Shape, PX};
use super::skeleton::{Rest, B};
use super::wardrobe::Slot;
use dye::{hex, mix, ramp, tint, Hard};
use glam::Vec2;
use maker::{Maker, Set};
use rings::{way, J};
use std::sync::Arc;

/// Every side of a block catches the light by itself. Degrees, as `Builder::finish` takes them.
const FACET: f32 = 2.0;

/// The bars over the eyes and the brows: they stand off the face, each on a bone of its own, and go where the painted ones go (`mien::raise`).
fn bars(k: &mut Maker) {
    let f = Features::of(&k.look.pheno, k.m());
    let hair = dye::of(k.look.hair.dye.unwrap_or_else(|| super::tone::hair(&k.look.pheno, k.look.cond.age)));
    let lash = mix(ramp(hair, -0.85), tint(26.0, 20.0, 28.0), 0.72);
    let brow = mix(if dye::lum(hair) > 0.62 { ramp(hair, -0.5) } else { ramp(hair, -0.36) }, k.skin, if f.soft > 0.5 { 0.14 } else { 0.04 });
    let (w, bar, reach) = (f.w as f32, f.bar, f.reach);
    for (s, lid, over) in [(0, B::LidL, B::BrowL), (1, B::LidR, B::BrowR)] {
        let (lid, over) = (k.bone(lid, J::Head, f.lid(s)), k.bone(over, J::Head, f.brow(s)));
        let mut put = |on: J, x: f32, y: f32, wide: f32, high: f32, deep: f32, c: dye::Tint| k.block(on, Vec3::new(way(s) * x / 8.0, y / 8.0, -deep * 0.5), Vec3::new(wide / 8.0, high / 8.0, deep), Hard { gloss: 0.06, ..Hard::new(c) }, Set::default());
        put(lid, reach * 0.5 - 0.5, 0.0, w + 1.0 + reach, bar, 0.2, lash);
        if reach > 2.0 { put(lid, w * 0.5 + reach - 2.0, -bar * 0.5 - 1.5, 4.0, 3.4, 0.17, lash); }
        if f.wing > 0.3 { put(lid, -w * 0.14, bar * 0.5 + 0.7, 3.4, 1.6, 0.15, lash); }
        if f.wing > 1.15 { put(lid, w * 0.34, bar * 0.5 + 0.6, 2.4, 1.4, 0.14, lash); }
        put(over, 0.4, 0.0, w * if f.soft > 0.5 { 0.66 } else { 1.04 }, f.brow, 0.16, brow);
    }
}

/// Somebody, as they are.
pub fn build(p: &PersonLook) -> PersonMesh {
    let mut shape = Shape::new(&p.pheno, &p.cond);
    shape.drape = super::drape::Drape::of(|s| p.shown(s), &shape);
    let born = shape.born.clone().expect("nobody else is built here");
    let mut k = Maker::new(p, born.stand.clone());
    k.hides = shape.drape.map(|d| (shape.torso(d.from).y, d.len * super::drape::row(&shape)));
    skin::bare(&mut k);
    skin::figure(&mut k);
    gore::scars(&mut k);
    skin::under_layer(&mut k);
    for slot in [Slot::InnerBottom, Slot::InnerTop] {
        if let Some(g) = p.shown(slot) { skin::linen(&mut k, g); }
    }
    if let Some(g) = p.shown(Slot::FeetInner) { skin::hose(&mut k, g); }
    if let Some(g) = &p.guise { suit::suit(&mut k, g); }
    wear::dress(&mut k, &shape);
    bars(&mut k);
    if !p.guise.as_ref().is_some_and(|g| suit::headdress(&mut k, g)) { locks::build(&mut k); }
    hats::hat(&mut k);
    hats::face(&mut k);
    token::adorn(&mut k);
    gore::clothes(&mut k);
    gore::wounds(&mut k);
    gore::stumps(&mut k);
    let (over, crest) = (k.head.stands, (0.1 + k.head.volume * 0.62) * k.st.k);
    let Maker { b, f, s, strands, .. } = k;
    shape.born = Some(Arc::new(Born { strands, over, custom: p.outfit.custom, crest, ..(*born).clone() }));
    let rest = Rest::new(&shape);
    let scale = 1.0 / PX;
    PersonMesh { body: b.finish(FACET, scale, Vec2::splat(sheet::SHEET as f32)), face: f.finish(FACET, scale, Vec2::splat(mien::FACE as f32)), atlas: s.px, look: face_look(p), rest, shape }
}
