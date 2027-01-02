//! Everybody who was born, as they are drawn in the realism mode: a smooth figure of seven heads, in two tones and with a line round it.
//!
//! It is the same people. Who somebody is, what their genes have made of them, what they have on, how they wear their hair and what has been done to them is asked of the very things that the
//! blocks are made from; they stand on the same bones, are moved by the same hands (`anim`), their skirts hang in the same net and their hair on the same strings. All that is different is what
//! is hung on those bones, and for that there is a sculptor who knows nothing of any game (`bloom_sculpt`). What is in here tells them what to make:
//!
//! - [`frame`]: how large everything on somebody is, and where their joints are;
//! - [`visage`]: what is where in a face, and what goes on in it;
//! - [`comb`]: how they wear their hair;
//! - [`outfit`]: what they have on;
//! - [`signs`]: what their people put on besides;
//! - [`harm`]: what has been done to them.
//!
//! Whoever was put together in a works, and whoever came out of a nest, is not in here: these are still as they are in the other mode.
//!
//! The mode is on or off for everybody at once ([`set`]). As long as it is off nothing in here is asked anything, and everything is as it always was.

pub mod comb;
pub mod frame;
pub mod harm;
pub mod outfit;
pub mod signs;
pub mod visage;

use super::build::{face_look, PersonLook, PersonMesh};
use super::drape::{self, Drape};
use super::folk::strand::{keep, Hang, Strand};
use super::folk::Born;
use super::mesh::Surf;
use super::shape::{Condition, Shape};
use super::skeleton::{Rest, B, PARENT};
use super::wardrobe::Slot;
use crate::color::Canvas;
use crate::genome::Pheno;
use bloom_sculpt::head::{ear_skin, ears, head, Fine, Neck};
use bloom_sculpt::mesh::{Hold, Mesh};
use bloom_sculpt::paint::{blend, Sheet};
use bloom_sculpt::skin::Flesh;
use bloom_sculpt::{hair, wear};
use frame::{bones, Frame, CM};
use glam::Vec3;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};
use std::sync::Arc;

static ON: AtomicBool = AtomicBool::new(false);
/// Are people drawn like this just now?
pub fn on() -> bool {
    ON.load(Relaxed)
}
/// From now on they are, or they are not. (Whoever has been made already stays as they are until somebody makes them anew.)
pub fn set(on: bool) {
    ON.store(on, Relaxed);
}

/// How finely they are made: for whoever is no larger than a finger, or stands at the other end of a street, or in it; for somebody one looks in the face; and for a portrait.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Grade { Speck, Far, Street, Near, Studio }
static GRADE: AtomicU8 = AtomicU8::new(Grade::Street as u8);
thread_local! { static THIS: std::cell::Cell<Option<Grade>> = const { std::cell::Cell::new(None) }; }
/// From now on whoever is made is made like that, unless whoever asks for them says otherwise ([`as_finely`]).
pub fn set_grade(g: Grade) {
    GRADE.store(g as u8, Relaxed);
}
/// Whoever is made in there is made so finely.
pub fn as_finely<T>(g: Grade, f: impl FnOnce() -> T) -> T {
    let was = THIS.replace(Some(g));
    let v = f();
    THIS.set(was);
    v
}
impl Grade {
    pub const ALL: [Grade; 5] = [Grade::Speck, Grade::Far, Grade::Street, Grade::Near, Grade::Studio];
    pub fn now() -> Grade {
        THIS.get().unwrap_or(Grade::ALL[(GRADE.load(Relaxed) as usize).min(4)])
    }
    /// How many corners there are to something, one being all there can be; how wide the sheet is they are painted on; and how many dots there are to a centimetre.
    fn of(self) -> (f32, i32, f32) {
        match self { Grade::Speck => (0.20, 256, 1.3), Grade::Far => (0.34, 512, 2.7), Grade::Street => (0.56, 1024, 5.6), Grade::Near => (0.78, 2048, 7.6), Grade::Studio => (1.0, 2048, 10.0) }
    }
}

/// After a picture comes the same at half its size, and at half of that, down to a single dot, as a graphics card wants it: whoever draws people has better things to do than to make those.
pub fn with_smaller(mut c: Canvas) -> Canvas {
    let (mut w, mut h, mut from) = (c.w as usize, c.h as usize, 0);
    c.px.truncate(w * h);
    c.px.reserve_exact(w * h / 3 + 64);
    while w > 1 || h > 1 {
        let (w2, h2, to) = ((w / 2).max(1), (h / 2).max(1), c.px.len());
        let (dx, dy) = ((w > 1) as usize, if h > 1 { w } else { 0 });
        for y in 0..h2 {
            let row = from + if h > 1 { y * 2 } else { y } * w;
            for x in 0..w2 {
                let a = row + if w > 1 { x * 2 } else { x };
                let four = [c.px[a], c.px[a + dx], c.px[a + dy], c.px[a + dx + dy]];
                c.px.push(std::array::from_fn(|k| (four.iter().map(|q| q[k] as u32).sum::<u32>() + 2 >> 2) as u8));
            }
        }
        (w, h, from) = (w2, h2, to);
    }
    c
}

/// What there is to know of somebody in this mode besides what both modes know of them: it goes with their outline.
#[derive(Clone, Debug)]
pub struct Real {
    /// where their joints are, texels; and the middle of each eye
    pub rest: Vec<(B, Vec3)>,
    pub eyes: [Vec3; 2],
    /// what they weigh, kilograms
    pub mass: f32,
    /// of whoever has been made: which way the line round them goes from each corner of the body, and of the face
    pub ink: [Vec<[f32; 4]>; 2],
    pub face: Option<visage::Drawn>,
    /// and how finely that was done
    pub grade: Option<Grade>,
}
impl PartialEq for Real {
    fn eq(&self, o: &Real) -> bool {
        self.rest == o.rest && self.eyes == o.eyes && self.mass == o.mass
    }
}
impl Real {
    pub fn at(&self, b: B) -> Vec3 {
        self.rest.iter().find(|q| q.0 == b).map_or(Vec3::ZERO, |q| q.1)
    }
}

/// The outline of somebody in this mode.
pub fn shape(p: &Pheno, c: &Condition) -> Shape {
    outline(&Frame::of(p, c), p, c)
}
fn outline(f: &Frame, p: &Pheno, c: &Condition) -> Shape {
    let plain = Shape::blocks(p, c);
    let mass = plain.mass();
    let mut s = f.outline(plain);
    let born = s.born.take().expect("they were born");
    let real = Real { rest: f.rest(), eyes: [0, 1].map(|i| f.before(i, 0.0) * CM), mass, ink: Default::default(), face: None, grade: None };
    s.born = Some(Arc::new(Born { stand: f.stand(), real: Some(Arc::new(real)), ..(*born).clone() }));
    s
}

/// What hangs on them and swings, as the animator wants to know it.
fn strand(w: &hair::Swing, square: f32) -> Strand {
    let first = B::from_index(w.first as usize);
    let from = PARENT[first.i()];
    let keep = match from {
        B::Head => keep::HEAD | if w.back { keep::BACK } else { 0 } | if w.arms { keep::ARMS } else { 0 },
        B::Chest => if w.back { keep::BACK | keep::LEGS } else { keep::CHEST },
        _ => keep::LEGS,
    };
    Strand { from, first, at: w.at * CM, links: w.links.iter().map(|l| *l * CM).collect(), how: Hang { stiff: w.stiff, root: w.root, drag: w.drag, weight: w.weight, keep, thick: w.thick * CM / square, back: w.back, flat: w.back && from == B::Chest } }
}

/// A surface, as everything else in the game has them; and which way the line goes.
fn surf(m: &Mesh, down: f32) -> (Surf, Vec<[f32; 4]>) {
    let s = m.finish(0.01, down);
    (Surf { pos: s.pos, nrm: s.nrm, uv: s.uv, col: s.col, bone: s.bone, wgt: s.wgt, idx: s.idx }, s.ink)
}

/// What somebody is made of while they are being made.
struct Made { f: Frame, shape: Shape, flesh: Flesh, body: Mesh, face: Mesh, sheet: Sheet, strands: Vec<Strand>, over: f32, crest: f32 }

fn make(p: &PersonLook) -> Made {
    let (fine, side, dots) = Grade::now().of();
    let (fine, n) = (Fine { k: fine }, bones());
    let f = Frame::of(&p.pheno, &p.cond);
    let mut shape = outline(&f, &p.pheno, &p.cond);
    shape.drape = Drape::of(|s| p.shown(s), &shape);
    let (small, k) = (f.m.grow < 0.6, f.body.b.k);
    let mut sheet = Sheet::new(side, dots / k.clamp(0.62, 1.12));
    // (whoever has been hurt has two sides that are no longer alike)
    sheet.apart = !p.marks.is_empty() || !p.severed.is_empty() || p.outfit.items.iter().any(|g| !g.torn.is_empty() || g.blood > 0.06);
    let flesh = Flesh::of(visage::skin(p.guise.as_ref().and_then(|g| g.tone).unwrap_or(p.pheno.skin)));
    let (mut body, mut face) = (Mesh::default(), Mesh::default());
    // ---- a head, and what grows on it
    let b = &f.body;
    head(&mut face, &f.lines, &f.seat, &n, fine, &Neck { at: &|a, y| b.neck(a, y), ring: b.ring() });
    let hooded = p.outfit.get(Slot::Hat).is_some_and(|g| matches!(g.def().form, super::wardrobe::Form::HoodUp | super::wardrobe::Form::Bonnet | super::wardrobe::Form::Coif));
    if !hooded {
        let e = ear_skin(&mut sheet, flesh.base, flesh.rose, flesh.line);
        ears(&mut body, &f.lines, &f.seat, &n, fine, &e, 1.0 + (p.pheno.ear * 0.62).clamp(-1.3, 1.3) * 0.05, 0.0);
    }
    let comb = comb::of(p, &f, flesh.base);
    let mut swings = hair::hair(&mut body, &mut sheet, &f.lines, &f.seat, &n, fine, &comb);
    let stands = if comb.bald { 0.15 } else { 0.55 + 1.5 * comb.full };
    let crown = body.dots.iter().map(|d| d.p.y).fold(f.tall, f32::max);
    let signs = signs::of(p, f.m.grow, comb.bald);
    for t in &signs.head { wear::hat::token(&mut body, &mut sheet, &f.lines, &f.seat, &n, fine, *t, stands, &mut swings); }
    if let Some((a, c, long)) = signs.ears { wear::hat::drops(&mut body, &mut sheet, &f.lines, &f.seat, &n, a, c, long, &mut swings); }
    // ---- what they have on; and whatever of that hangs about their legs hangs in the net
    let mut o = outfit::of(p, &f, &shape);
    o.tokens = signs.body;
    o.tokens.extend(harm::bandages(p, &f));
    let net = shape.drape;
    let (from, row) = net.map_or((0.0, 1.0), |d| (shape.torso(d.from).y, drape::row(&shape)));
    let at = |round: f32, y: f32| -> Vec3 {
        let Some(d) = net else { return Vec3::new(0.0, y, 0.0) };
        let q = d.ring(&shape, ((from - y * CM) / row).max(0.0), 0.34 * shape.s);
        Drape::at(&q, round).with_y(y * CM) / CM
    };
    let hold = |round: f32, y: f32| -> Hold {
        let Some(d) = net else { return Hold::one(n.pelvis) };
        let (seam, mut v) = d.carry(&shape, round, y * CM);
        if seam > 0.0 { v[0] = (B::Pelvis, seam); v[1].1 = 0.0; }
        Hold::many(&v.map(|(b, w)| (b as u8, w)))
    };
    let nail = blend(flesh.base, flesh.rose, 0.55);
    let lift = wear::dress(&mut body, &mut sheet, b, fine, &flesh, nail, &o, Some(&wear::Net { hold: &hold, at: &at }), &f.lines, &f.seat, &mut swings);
    if let Some((h, c, metal, on, instead)) = outfit::hat(p, small) { wear::hat::hat(&mut body, &mut sheet, &f.lines, &f.seat, &n, fine, h, &c, metal, on, if comb.bald { 0.15 } else if comb.brim.is_some() { hair::PRESSED + 0.1 } else { 0.5 + 0.6 * comb.full }, instead); }
    if let Some((h, c, metal)) = outfit::face(p) { wear::hat::face(&mut body, &mut sheet, &f.lines, &f.seat, &n, fine, h, &c, metal, stands); }
    harm::wounds(p, &f, &flesh, &body, &mut sheet);
    let square = shape.head_h / 8.0;
    let strands = swings.iter().map(|w| strand(w, square)).collect();
    let over = (lift.trunk(b.bust_y) * 0.9).max(lift.trunk(b.b.waist_y)) * CM / square;
    Made { shape, flesh, strands, over, crest: (crown - f.tall).max(0.0) * CM, body, face, sheet, f }
}

/// Somebody, as they are.
pub fn build(p: &PersonLook) -> PersonMesh {
    let mut q = make(p);
    harm::part_with(&mut q.body, &p.severed, false);
    for c in &p.severed { if !p.severed.iter().any(|o| o != c && super::build::descends(*c, *o)) { harm::end(p, &q.f, &q.flesh, &mut q.body, &mut q.sheet, *c, false); } }
    if p.severed.iter().any(|c| super::build::descends(B::Head, *c)) { q.face.tris.clear(); }
    done(p, q)
}
/// What has come off somebody at that bone, by itself: see `folk::piece`.
pub fn piece(p: &PersonLook, cut: B) -> Option<PersonMesh> {
    let mut q = make(p);
    let mid = super::folk::middle(&super::folk::limb(&q.shape, cut)?.0) / crate::body::shape::PX;
    // (what had come off it before that is not on it now either)
    let before: Vec<B> = p.severed.iter().filter(|c| **c != cut && super::build::descends(**c, cut)).copied().collect();
    harm::part_with(&mut q.body, &[cut], true);
    harm::part_with(&mut q.body, &before, false);
    harm::end(p, &q.f, &q.flesh, &mut q.body, &mut q.sheet, cut, true);
    q.face.tris.clear();
    let mut m = done(p, q);
    for v in &mut m.body.pos { *v = (Vec3::from(*v) - mid).into(); }
    Some(m)
}
fn done(p: &PersonLook, mut q: Made) -> PersonMesh {
    q.body.lay(&q.f.body.spread);
    q.face.lay(&q.f.body.spread);
    let ((body, a), (face, b)) = (surf(&q.body, q.sheet.down()), surf(&q.face, 1.0));
    let look = face_look(p);
    let drawn = visage::drawn(p, &q.f, &look, &q.flesh);
    let born = q.shape.born.take().expect("they were born");
    let real = Real { ink: [a, b], face: Some(drawn), grade: Some(Grade::now()), ..(**born.real.as_ref().expect("it is that mode")).clone() };
    q.shape.born = Some(Arc::new(Born { strands: q.strands, over: q.over, custom: p.outfit.custom, crest: q.crest, real: Some(Arc::new(real)), ..(*born).clone() }));
    let rest = Rest::new(&q.shape);
    PersonMesh { body, face, atlas: with_smaller(Canvas { w: q.sheet.side, h: q.sheet.high.max(1), px: q.sheet.px }), look, rest, shape: q.shape }
}
