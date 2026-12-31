//! Putting a body together out of whatever parts there are, dressing it in what will go on it, and painting all of it.
//!
//! Every part is drawn by its own class, to its own size, on a skeleton whose joints are where this particular set of
//! parts puts them (`Shape::joined`). Clothes are cut to that same body, so a dress made for a nandroid sits on her torso
//! whoever's arm comes out of its sleeve; and if it is an arm that nothing could be sewn for, there is no sleeve.

use super::code::Cast;
use super::kit::{Clad, Kit};
use super::shell::{self, Coat};
use super::visage::Mask;
use super::{basic, book, fem, labor, misc, nan, wig, Class, Droid, Limb, Lump, Seat};
use crate::body::build::{self, PersonLook, PersonMesh};
use crate::body::drape::Drape;
use crate::body::face::{FaceLook, FACE};
use crate::body::mesh::{Builder, Surf};
use crate::body::paint::{self, Layer, Part, ATLAS};
use crate::body::shape::{Shape, PX};
use crate::body::skeleton::*;
use crate::body::wardrobe::*;
use crate::color::{Canvas, Rgb};
use crate::rng::Rng;
use glam::{Affine3A, Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

pub use super::pieces::{kit_of, HeadKit, Strokes};

/// What there is to see of an android, or of a piece of one: enough to build it from on another thread.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Figure {
    pub head: Option<Limb>,
    pub torso: Option<Limb>,
    pub limbs: [Option<Limb>; 4],
    pub cast: Cast,
    pub on: bool,
    pub charge: f32,
    pub dread: f32,
    /// all of it is one block, or a plate (`pressed.rs`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<Box<super::pressed::Pressed>>,
}

impl Figure {
    pub fn of(d: &Droid, cast: Cast, charge: f32) -> Figure {
        Figure { head: Some(d.head), torso: d.torso, limbs: d.limbs, cast, on: d.on, charge, dread: d.dread, pressed: d.pressed.clone() }
    }
    /// Something with nobody in it. (A head may have, and then one sees that: the lamps behind its eyes are lit.)
    pub fn lump(l: &Lump) -> Figure {
        let awake = l.limb.soul != 0;
        let mut f = Figure { head: None, torso: None, limbs: [None; 4], cast: Cast::plain(), on: awake, charge: awake as u8 as f32, dread: 0.0, pressed: None };
        match l.limb.seat {
            Seat::Head => f.head = Some(l.limb),
            Seat::Torso => (f.torso, f.limbs) = (Some(l.limb), l.on),
            s => f.limbs[s.hook().expect("a limb")] = Some(l.limb),
        }
        f
    }
    fn limb(&self, s: Seat) -> Option<&Limb> {
        match s { Seat::Head => self.head.as_ref(), Seat::Torso => self.torso.as_ref(), _ => self.limbs[s.hook()?].as_ref() }
    }
    /// Changes when it has to be built again.
    pub fn key(&self) -> u64 {
        let k = Seat::ALL.into_iter().fold(self.on as u64 | ((self.charge < 0.16) as u64) << 1, |k, s| crate::rng::splitmix(k.rotate_left(11) ^ self.limb(s).map_or(s as u64, |l| l.key())));
        self.pressed.as_ref().map_or(k, |q| crate::rng::splitmix(k ^ q.key()))
    }
    /// The measurements of the whole.
    pub fn shape(&self) -> Shape {
        let own = |s: Seat| self.limb(s).map(|l| l.shape());
        let head = own(Seat::Head);
        if let (Some(h), Some(q)) = (&head, &self.pressed) {
            return super::pressed::outline(h.clone(), self.head.as_ref().map_or(Class::Basic, |l| l.class), q);
        }
        let Some(torso) = own(Seat::Torso) else {
            return match head {
                Some(h) => h.only_head(),
                // (a single arm, a single leg: it is measured by the body it was made for)
                None => Seat::LIMBS.into_iter().find_map(own).unwrap_or_else(|| book::HER.shape(0.0, 0.0)),
            };
        };
        let gear = self.torso.expect("just measured").model().gear;
        let limbs = Seat::LIMBS.map(own);
        let [al, ar, ll, lr] = &limbs;
        // what it stands on: legs, or its own works, or what is left of its hips
        let stand = if gear.legs() { torso.hip - torso.crotch + 1.1 * torso.s } else { torso.hip };
        let legs = if gear.legs() { [ll.as_ref(), lr.as_ref()] } else { [None, None] };
        let head = head.unwrap_or_else(|| torso.clone());
        Shape::joined(&head, &torso, [al.as_ref().or(ar.as_ref()).unwrap_or(&torso), ar.as_ref().or(al.as_ref()).unwrap_or(&torso)], legs, stand)
    }
}

impl Limb {
    /// The measurements of the body it was made for, as this casting of it came out.
    pub fn shape(&self) -> Shape {
        self.model().build.shape(self.cast(2) * 2.6, self.cast(3) * 2.6)
    }
}
/// Metres, from the soles to the crown.
pub fn tall(d: &Droid) -> f32 {
    Figure::of(d, Cast::plain(), 1.0).shape().h / PX
}

/// Will this part take anything over it?
fn takes(l: Option<&Limb>) -> bool {
    l.is_some_and(|l| l.class.wears())
}
/// What of an outfit will go on a body with these parts.
pub fn goes_on(f: &Figure, s: Slot) -> bool {
    let (h, t) = (takes(f.head.as_ref()), takes(f.torso.as_ref()));
    let leg = takes(f.limbs[2].as_ref()) || takes(f.limbs[3].as_ref());
    let arm = takes(f.limbs[0].as_ref()) || takes(f.limbs[1].as_ref());
    match s {
        Slot::Hat | Slot::Face => h,
        Slot::InnerTop | Slot::OuterTop | Slot::Jacket | Slot::Waist | Slot::Neck | Slot::Back => t,
        Slot::InnerBottom | Slot::OuterBottom => t,
        Slot::FeetInner | Slot::FeetOuter => leg,
        Slot::Hands => arm,
    }
}

pub(super) fn draw(k: &mut Kit) {
    match k.l.class { Class::Basic => basic::part(k), Class::Fembot => fem::part(k), Class::Nandroid => nan::part(k), Class::Labor => labor::part(k), Class::Misc => misc::draw(k) }
}
pub(super) fn colour(c: &mut Canvas, q: &Coat, seat: Seat) {
    match q.l.class { Class::Basic => basic::paint(c, q, seat), Class::Fembot => fem::paint(c, q, seat), Class::Nandroid => nan::paint(c, q, seat), Class::Labor => labor::paint(c, q, seat), Class::Misc => misc::colour(c, q, seat) }
}
/// The wig on a head, if it has one: which, and its colour.
fn hair(l: &Limb, cast: &Cast) -> Option<(&'static wig::Wig, Rgb)> {
    let (w, c) = match l.model().art { book::Art::Nan(a) => (a.wig, a.hair), book::Art::Fem(a) => (a.wig?, a.hair), book::Art::Basic(a) => (a.wig?, a.hair), _ => return None };
    Some((w, cast.wig(Rgb::hex(c))))
}

/// Every face of an android catches the light by itself: they are cut, not grown. Degrees, as `Builder::finish` takes them.
pub(super) const FACET: f32 = 2.0;

pub(super) struct Made {
    pub body: Builder,
    pub face: Builder,
    pub atlas: Canvas,
    pub shape: Shape,
    pub rest: Rest,
}

/// Build whatever there is of it, in whatever it has on.
pub(super) fn make(f: &Figure, look: Option<&PersonLook>, seed: u64) -> Made {
    let none = Outfit::default();
    let o = look.map_or(&none, |p| &p.outfit);
    let shown = |s: Slot| o.get(s).filter(|_| goes_on(f, s));
    let mut s = f.shape();
    s.drape = if f.torso.is_some_and(|t| t.class.wears() && t.model().gear.legs()) { Drape::of(shown, &s) } else { None };
    let rest = Rest::new(&s);
    let (mut b, mut face) = (Builder::default(), Builder::default());
    // what is hard is painted finer than what is woven (`shell::FINE`)
    let mut atlas = Canvas::new(shell::SHEET, shell::SHEET);
    let mut cloth = Canvas::new(ATLAS, ATLAS);

    // what is over what
    let top = shown(Slot::OuterTop).or(shown(Slot::Jacket)).map(|g| g.def().cut);
    let coat = shown(Slot::Jacket).map(|g| g.def().cut);
    let low = shown(Slot::OuterBottom).map(|g| g.def().cut);
    let sleeve = top.map_or(0.0, |c| c.sleeve).max(coat.map_or(0.0, |c| c.sleeve)).max(0.0);
    let skirt = [top, coat, low].into_iter().flatten().any(|c| c.skirt > 4.0);
    let hat = shown(Slot::Hat).and_then(|g| crate::body::hair::hidden(Some(g.def().form)));
    let clad = Clad {
        chest: top.is_some_and(|c| c.hem > 6.0), hips: low.is_some() || skirt, sleeve: sleeve as u8, legs: low.map_or(0.0, |c| c.legs.max(0.0)) as u8, shoes: shown(Slot::FeetOuter).is_some_and(|g| g.def().form != Form::Sandal), gloves: shown(Slot::Hands).is_some(),
        hat: hat.is_some_and(|h| h.1 > 0.5), rim: shown(Slot::Hat).and_then(|g| wig::edge(g.def().form)).map_or(0.0, |e| e.0), face: shown(Slot::Face).is_some(), skirt,
        lenses: shown(Slot::Face).map_or(0, |g| match g.def().form { Form::Glasses => 1, Form::Round => 2, Form::Shades => 3, Form::Monocle => 4, _ => 0 }),
    };
    let bare = [f.head.is_none(), f.limbs[0].is_none(), f.limbs[1].is_none(), f.limbs[2].is_none(), f.limbs[3].is_none()];
    let legless = f.torso.is_some_and(|t| !t.model().gear.legs());

    for seat in Seat::ALL {
        let Some(l) = f.limb(seat) else { continue };
        if seat.leg() && legless {
            continue;
        }
        let k = match seat { Seat::Head => s.head_h / 12.6, Seat::Torso => s.s, _ if seat.arm() => s.arm_at(seat.side()).s, _ => s.leg_at(seat.side()).s };
        let mut kit = Kit { b: &mut b, f: &mut face, s: &s, rest: &rest, l: *l, m: l.model(), seat, k, clad: if l.class.wears() { clad } else { Clad::default() }, bare, cast: f.cast, r: l.dice(0xA55E) };
        let from = kit.b.v.len();
        draw(&mut kit);
        kit.polish(from);
        colour(&mut atlas, &Coat::of(l, &l.model().paint), seat);
    }
    // straps, buckles and spectacles are coloured from the ordinary dabs of the skin layer
    paint::plain_dabs(&mut cloth);
    if let Some((w, c)) = f.head.as_ref().and_then(|h| hair(h, &f.cast)) {
        let h = f.head.expect("it has hair");
        let keep = match h.grade { 0 => 0.0, 1 => 0.34, 2 => 0.80, _ => 1.0 };
        wig::build(&mut b, &s, w, &f.cast, h.seed as u64, hat.map(|h| h.1), keep);
        wig::dye(&mut atlas, c, w.up, w.rolled(), h.seed as u64, (5 - h.grade.min(5)) as f32);
    }

    if let Some(g) = shown(Slot::Hat) {
        wig::press(&mut b, &s, g.def().form);
    }

    // ---- clothes, on whatever will take them
    let gone = |x: B| {
        let side = |s: Seat| build::descends(x, s.bone());
        Seat::LIMBS.into_iter().any(|s| side(s) && !takes(f.limb(s)))
    };
    let cx = build::Ctx { s: &s, rest: &rest };
    let on_leg = |p: Part| match p { Part::Leg(q) | Part::Foot(q) => takes(f.limbs[2 + (q > 0) as usize].as_ref()), _ => true };
    if let Some(g) = shown(Slot::FeetInner) {
        paint::garment_on(&mut cloth, Layer::Skin, g, &on_leg);
    }
    for (slot, layer) in [(Slot::OuterBottom, Layer::Bottom), (Slot::OuterTop, Layer::Top), (Slot::FeetOuter, Layer::Over), (Slot::Hands, Layer::Over), (Slot::Jacket, Layer::Over)] {
        if let Some(g) = shown(slot) {
            build::wear(&mut b, &cx, g, layer, &gone, o);
            paint::garment(&mut cloth, layer, g);
        }
    }
    for slot in [Slot::Waist, Slot::Neck, Slot::Back] {
        if let Some(g) = shown(slot) {
            build::extra(&mut b, &cx, g.def().cut.extra, Layer::Skin, 0.9 * s.s, true, &gone);
        }
    }
    if let Some(g) = shown(Slot::Hat) {
        build::hat_mesh(&mut b, &s, g);
        paint::hat(&mut cloth, g);
    }
    // (glasses are ground for eyes where a person has them; hers are as large as saucers, and she sees to it herself)
    if let Some(g) = shown(Slot::Face).filter(|_| clad.lenses == 0 || f.head.is_none_or(|h| !(h.class == Class::Nandroid || h.class == Class::Fembot && super::fem::OWN_GLASSES))) {
        build::face_wear(&mut b, &s, g);
    }
    let _ = seed;
    shell::lay(&mut atlas, &cloth);
    Made { body: b, face, atlas, shape: s, rest }
}

fn mask(f: &Figure, seed: u64) -> Option<Box<Mask>> {
    f.head.map(|head| Box::new(Mask { head, cast: f.cast, on: f.on, charge: f.charge, dread: f.dread, seed: seed ^ head.seed as u64 }))
}
/// A `FaceLook` that is all mask.
pub(super) fn face_of(f: &Figure, seed: u64) -> FaceLook {
    FaceLook {
        skin: Rgb::hex(0xD9D6D5), hair: Rgb::BLACK, iris: [Rgb::BLACK; 2], male: false, age: 26.0, eye_w: 1.0, eye_h: 1.0, eye_gap: 0.0, tilt: 0.0, lash: 0.0, brow: 0.0, arch: 0.0, nose: 0.0, lip: 0.0, freckle: 0.0, liner: 0.0,
        shadow: None, lipstick: None, stubble: 0.0, mole: None, marks: vec![], seed, mask: mask(f, seed), born: None, shade: Default::default(), paint: None,
    }
}

/// The whole of somebody, as `body::build::build` gives it.
pub fn build(p: &PersonLook, f: &Figure) -> PersonMesh {
    if let Some(q) = &f.pressed {
        return super::pressed::build(p, f, q);
    }
    let m = make(f, Some(p), p.seed);
    let scale = 1.0 / PX;
    PersonMesh { body: m.body.finish(FACET, scale, Vec2::splat(ATLAS as f32)), face: m.face.finish(FACET, scale, Vec2::splat(FACE as f32)), atlas: m.atlas, look: face_of(f, p.seed), rest: m.rest, shape: m.shape }
}

/// A part with nobody using it: what lies on the ground, hangs on a hook, is in somebody's hand, or stands in a square of
/// the bag. It does not move, so its joints are where they were left.
#[derive(Clone)]
pub struct Loose {
    pub body: Surf,
    pub face: Surf,
    pub atlas: Canvas,
    pub mien: Canvas,
    /// the box it fills, metres, standing or hanging as it does on a body; the middle of it is at nought
    pub lo: Vec3,
    pub hi: Vec3,
    /// and where that middle is on the body it was cut to
    pub mid: Vec3,
    /// where the joint is that it was on by, as it lies there, and how that is turned: x to their right, y up along it, z behind it. Of a head it is the end of the neck,
    /// of a trunk the chest. Whatever has it in its grip measures from there
    pub root: Affine3A,
}

/// How whatever there is of it hangs, when what held it straight is not holding it any more. `shut`: how far something in it is
/// closing its hand, or drawing up its foot, 0..1.
fn hung(l: &Lump, f: &Figure, shut: f32) -> Pose {
    let mut pose = Pose::default();
    let mut r = Rng::new(l.limb.seed as u64 ^ 0x1005E);
    let hang = |pose: &mut Pose, s: Seat, r: &mut Rng, k: f32| {
        let q = s.side();
        if s.arm() {
            let [_, ua, fa, ha, fi, th] = B::arm(q);
            pose.rot[ua.i()] = Quat::from_rotation_z(q * 0.14 * k) * Quat::from_rotation_x(0.10 * k);
            pose.rot[fa.i()] = Quat::from_rotation_x((0.35 + 0.5 * r.f32()) * k + 0.10 * shut);
            pose.rot[ha.i()] = Quat::from_rotation_x((r.f32() - 0.3) * 0.7 * k + 0.32 * shut) * Quat::from_rotation_z(-q * 0.2 * k);
            pose.rot[fi.i()] = Quat::from_rotation_z(-q * (0.5 + 0.7 * r.f32() + 0.95 * shut));
            pose.rot[th.i()] = Quat::from_rotation_z(-q * (0.3 + 0.75 * shut));
        } else {
            let [t, s2, ft, _] = B::leg(q);
            pose.rot[t.i()] = Quat::from_rotation_z(q * 0.08 * k) * Quat::from_rotation_x((0.05 + 0.25 * r.f32()) * k);
            pose.rot[s2.i()] = Quat::from_rotation_x(-(0.15 + 0.55 * r.f32()) * k - 0.16 * shut);
            pose.rot[ft.i()] = Quat::from_rotation_x(-0.45 * r.f32() * k + 0.55 * shut);
        }
    };
    for s in Seat::LIMBS {
        if f.limb(s).is_some() {
            hang(&mut pose, s, &mut r, if l.limb.seat == Seat::Torso { 0.8 } else { 1.0 });
        }
    }
    pose
}

/// Something in it has not heard yet. Where every corner of `q.body` is when it has closed its hand, or drawn up its foot, as far as it
/// goes, and which way the skin looks there: for a while it goes to and fro between the two (`life::spark`, `Stage::quick`).
pub fn clenched(l: &Lump, q: &Loose) -> Vec<(Vec3, Vec3)> {
    if l.pressed.is_some() {
        // (there is nothing in it any more that could)
        return q.body.pos.iter().zip(&q.body.nrm).map(|(p, n)| (Vec3::from(*p), Vec3::from(*n))).collect();
    }
    let f = Figure::lump(l);
    let rest = Rest::new(&f.shape());
    let [a, b] = [0.0, 1.0].map(|shut| Frames::solve(&rest, &hung(l, &f, shut)));
    let goes: Vec<glam::Affine3A> = (0..NB).map(|i| b.skin(&rest, i) * a.skin(&rest, i).inverse()).collect();
    let s = &q.body;
    (0..s.pos.len()).map(|i| {
        let (at, n) = ((Vec3::from(s.pos[i]) + q.mid) * PX, Vec3::from(s.nrm[i]));
        let (mut to, mut looks) = (Vec3::ZERO, Vec3::ZERO);
        for k in 0..4 {
            let (g, w) = (&goes[s.bone[i][k] as usize], s.wgt[i][k]);
            if w > 0.0 {
                to += g.transform_point3(at) * w;
                looks += g.transform_vector3(n) * w;
            }
        }
        (to / PX - q.mid, looks.normalize_or(n))
    }).collect()
}

/// How each joint of a part is turned that nobody has touched for a while.
pub fn slack(l: &Lump) -> Pose {
    hung(l, &Figure::lump(l), 0.0)
}
/// A part as it lies there when nobody has touched it for a while.
pub fn loose(l: &Lump) -> Loose {
    loose_as(l, &slack(l))
}
/// The same in any other pose: with its elbow as it was when it came off somebody, say.
pub fn loose_as(l: &Lump, pose: &Pose) -> Loose {
    if let Some(how) = l.pressed {
        return super::pressed::loose(l, how);
    }
    let f = Figure::lump(l);
    let m = make(&f, None, l.limb.seed as u64);
    let fr = Frames::solve(&m.rest, pose);
    let skin: Vec<glam::Affine3A> = (0..NB).map(|i| fr.skin(&m.rest, i)).collect();
    let bake = |b: &Builder, tex: f32| {
        let mut b = b.clone();
        for v in &mut b.v {
            let p = v.p;
            v.p = v.w.0.iter().filter(|w| w.1 > 0.0).map(|(i, w)| skin[*i as usize].transform_point3(p) * *w).sum();
        }
        b.finish(FACET, 1.0 / PX, Vec2::splat(tex))
    };
    let (mut body, mut face) = (bake(&m.body, ATLAS as f32), bake(&m.face, FACE as f32));
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for p in &body.pos {
        (lo, hi) = (lo.min(Vec3::from(*p)), hi.max(Vec3::from(*p)));
    }
    if body.pos.is_empty() {
        (lo, hi) = (Vec3::splat(-0.05), Vec3::splat(0.05));
    }
    let mid = (lo + hi) * 0.5;
    for p in body.pos.iter_mut().chain(face.pos.iter_mut()) {
        *p = (Vec3::from(*p) - mid).into();
    }
    let on = match l.limb.seat { Seat::Head => fr.0[B::Head.i()] * Affine3A::from_translation(-m.rest.at(B::Head)), Seat::Torso => fr.0[B::Chest.i()], s => fr.0[s.bone().i()] };
    let root = Affine3A { translation: on.translation / PX - glam::Vec3A::from(mid), ..on };
    let look = face_of(&f, l.limb.seed as u64);
    let mien = if f.head.is_some() { crate::body::face::paint(&look, &Default::default()) } else { Canvas::filled(1, 1, Rgb::BLACK) };
    Loose { body, face, atlas: m.atlas, mien, lo: lo - mid, hi: hi - mid, mid, root }
}

#[cfg(test)]
mod tests {
    use super::super::founder;
    use super::*;
    use crate::droid::code;

    fn look(f: &Figure, o: Outfit) -> PersonLook {
        let p = f.head.unwrap().model().build.person(0.0);
        PersonLook { pheno: p, cond: crate::body::shape::Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: o, seed: 5, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: None }
    }

    /// An arm that lies there and does not know it yet closes its hand; what is nearest to the shoulder stays where it is. A leg draws up
    /// its foot. And whoever only looks at one sees it as it always lay.
    #[test]
    fn a_hand_that_closes_by_itself() {
        for c in Class::ALL {
            for s in [Seat::ArmL, Seat::ArmR, Seat::LegL, Seat::LegR] {
                for i in 0..book::models(c).len() as u8 {
                    let m = book::model(c, i);
                    if s.arm() && !m.arms || s.leg() && !m.gear.legs() {
                        continue;
                    }
                    let l = Lump::from(Limb::new(c, i, s, 40 + i as u32));
                    let q = loose(&l);
                    let v = clenched(&l, &q);
                    assert_eq!(v.len(), q.body.pos.len());
                    let far: Vec<(f32, f32)> = v.iter().zip(&q.body.pos).map(|(a, b)| (b[1], (a.0 - Vec3::from(*b)).length())).collect();
                    let most = far.iter().map(|f| f.1).fold(0.0, f32::max);
                    let still = far.iter().filter(|f| f.0 > q.hi.y - 0.05).map(|f| f.1).fold(0.0, f32::max);
                    assert!(v.iter().all(|a| a.0.is_finite() && (a.1.length() - 1.0).abs() < 0.01) && most > 0.015 && most < 0.60 * (q.hi - q.lo).length() && still < 0.012 + 0.2 * most, "{} {}: {most:.3} at the most, {still:.3} at the top", m.id, s.name());
                }
            }
        }
    }

    /// A limb is seen in the bend it has been given, and measured from the joint it was on by: hung up by that it is where it was on them, corner for corner.
    #[test]
    fn a_part_in_any_bend() {
        let mut r = Rng::new(3);
        for c in [Class::Nandroid, Class::Fembot, Class::Basic, Class::Labor] {
            let d = Droid::new(c, 1, &mut r);
            let whole = make(&Figure::of(&d, Cast::plain(), 1.0), None, 1);
            for s in Seat::LIMBS {
                let l = Lump::from(*d.limb(s).unwrap());
                let mut p = Pose::default();
                let (a, b) = if s.arm() { let [_, u, f, ..] = B::arm(s.side()); (u, f) } else { let [t, k, ..] = B::leg(s.side()); (t, k) };
                (p.rot[a.i()], p.rot[b.i()]) = (Quat::from_rotation_z(0.7), Quat::from_rotation_x(if s.arm() { 1.3 } else { -1.1 }));
                let (q, was) = (loose_as(&l, &p), loose(&l));
                // (where a bend has an edge to it there is a corner more to draw: that is all the difference there may be)
                assert!(q.body.pos.len().abs_diff(was.body.pos.len()) <= 1 + was.body.pos.len() / 100, "{c:?} {}: {} corners, and {} when it hangs", s.name(), q.body.pos.len(), was.body.pos.len());
                // hung by its joint where that joint is on them, its far end is where theirs is in that pose
                let fr = Frames::solve(&whole.rest, &p);
                let on = fr.0[a.i()];
                let to = Affine3A { translation: on.translation / PX, ..on } * q.root.inverse();
                let end = |f: &dyn Fn(Vec3) -> Vec3| q.body.pos.iter().map(|v| f((*v).into())).map(|v| v.distance(fr.pos(a) / PX)).fold(0.0, f32::max);
                let mine = (0..whole.body.v.len()).filter(|i| build::descends(B::from_index(whole.body.v[*i].w.0.iter().fold((0u8, 0.0f32), |m, w| if w.1 > m.1 { *w } else { m }).0 as usize), a)).map(|i| { let v = &whole.body.v[i]; v.w.0.iter().filter(|w| w.1 > 0.0).map(|(b, w)| fr.skin(&whole.rest, *b as usize).transform_point3(v.p) * *w).sum::<Vec3>().distance(fr.pos(a)) / PX }).fold(0.0, f32::max);
                assert!((end(&|v| to.transform_point3(v)) - mine).abs() < 0.012, "{c:?} {}: it reaches {:.3} m from its joint, and on them {mine:.3}", s.name(), end(&|v| to.transform_point3(v)));
                // (a big one has a plate over the shoulder that stands higher than the joint)
                assert!((q.root.translation.y - q.hi.y).abs() < if c == Class::Labor { 0.27 } else { 0.12 } * (q.hi.y - q.lo.y) + 0.05 || s.leg(), "{c:?} {}: {:?} in {:?}", s.name(), q.root.translation, q.hi);
            }
        }
    }

    /// Every model of every class can be built, whole and in pieces, at every grade, in clothes and out of them.
    #[test]
    fn everybody_goes_together() {
        let mut r = Rng::new(21);
        for c in Class::ALL {
            for i in 0..book::models(c).len() as u8 {
                let mut d = Droid::new(c, i, &mut r);
                let cast = Cast::of(&founder(c, &mut r));
                let g = [5u8, 3, 2, 1][i as usize % 4];
                d.head.grade = g;
                for l in d.limbs.iter_mut().flatten().chain(d.torso.iter_mut()) {
                    l.grade = g;
                }
                let f = Figure::of(&d, cast, 0.9);
                let mut o = Outfit::default();
                o.put(Garment::named("maiddress", 0x24262C, 0xEDE8DC, Pattern::Solid, 1));
                for (n, o) in [Outfit::default(), o].into_iter().enumerate() {
                    let m = build(&look(&f, o), &f);
                    let tris = m.body.idx.len() / 3;
                    assert!((200..26000).contains(&tris), "{} {n}: {tris} triangles", d.model().id);
                    assert!(!m.face.idx.is_empty(), "{} has no face", d.model().id);
                    for (p, w) in m.body.pos.iter().zip(&m.body.wgt) {
                        assert!(p.iter().all(|v| v.is_finite() && v.abs() < 5.5), "{}: {p:?}", d.model().id);
                        assert!((w.iter().sum::<f32>() - 1.0).abs() < 0.01);
                    }
                    for uv in &m.body.uv {
                        assert!(uv.iter().all(|v| (-0.001..=1.001).contains(v)), "{}: {uv:?}", d.model().id);
                    }
                    let low = m.body.pos.iter().map(|p| p[1]).fold(9.0f32, f32::min);
                    assert!(low > -0.12, "{}: {low} m under the ground", d.model().id);
                }
                for s in Seat::ALL {
                    if let Some(l) = d.limb(s) {
                        let q = loose(&Lump::from(*l));
                        assert!(q.body.idx.len() > 60 && (q.hi - q.lo).max_element() > 0.03 && (q.hi - q.lo).max_element() < 4.0, "{} {s:?}", d.model().id);
                    }
                }
            }
        }
    }

    /// Heads, torsos and limbs of any two makes go together, and it still stands on the ground it stands on.
    #[test]
    fn out_of_two_makes() {
        let mut r = Rng::new(22);
        for a in Class::ALL {
            for b in Class::ALL {
                let (mut x, mut y) = (Droid::new(a, r.below(book::models(a).len()) as u8, &mut r), Droid::new(b, r.below(book::models(b).len()) as u8, &mut r));
                for s in [Seat::ArmR, Seat::LegL] {
                    x.take(s);
                    if let Some(l) = y.take(s) {
                        let _ = x.fit(l, s);
                    }
                }
                let f = Figure::of(&x, Cast::plain(), 1.0);
                let m = build(&look(&f, Outfit::default()), &f);
                // (long arms on a low body hang through the floor as they are cut: it is the going about that holds them up, `Animator::props`)
                let arms: Vec<usize> = [-1.0f32, 1.0].into_iter().flat_map(|s| B::arm(s)[1..].iter().map(|b| b.i()).collect::<Vec<_>>()).collect();
                let held = |i: usize| (0..4).any(|j| m.body.wgt[i][j] > 0.2 && arms.contains(&(m.body.bone[i][j] as usize)));
                let (lo, hi) = m.body.pos.iter().enumerate().filter(|(i, _)| !held(*i)).map(|(_, p)| p[1]).fold((9.0f32, -9.0f32), |q, y| (q.0.min(y), q.1.max(y)));
                assert!(lo > -0.15 && hi > 0.12 && hi < 5.0, "{a:?} with parts of {b:?}: {lo} to {hi}");
                // and the head of one on the whole of the other
                let mut h = Droid::new(a, 0, &mut r);
                h.take(Seat::Torso);
                let alone = Figure::of(&h, Cast::plain(), 1.0).shape();
                assert!(alone.h < 24.0 && alone.chin < 3.0, "a head by itself is as high as a head: {}", alone.h);
                h.fit(Droid::new(b, 0, &mut r).take(Seat::Torso).unwrap(), Seat::Torso).unwrap();
                let f = Figure::of(&h, Cast::plain(), 1.0);
                assert!(!build(&look(&f, Outfit::default()), &f).face.idx.is_empty());
            }
        }
        let _ = code::governor(&founder(Class::Basic, &mut r));
    }

    /// Whatever there is to wear, for whomever it was cut, goes on every sort of them that anything goes on at all: something is to be seen of it, it is on them and not beside
    /// them, and it stands as well as they do. On whatever of them there is: with an arm gone, or both legs, it hangs on the rest. (What is worn next to the skin is not to be seen on
    /// somebody whose skin is a shell, and paint for the face is for faces.)
    #[test]
    fn everything_there_is_to_wear() {
        let mut r = Rng::new(24);
        let (mut n, mut odd) = (0, vec![]);
        for c in [Class::Basic, Class::Fembot, Class::Nandroid] {
            let models = book::models(c).len();
            for (g, def) in DEFS.iter().enumerate().filter(|(_, d)| !matches!(d.slot, Slot::InnerTop | Slot::InnerBottom) && d.form != Form::Makeup) {
                // (every garment on one model of each sort, and by the end every model has had a good many on)
                let mut d = Droid::new(c, (g % models) as u8, &mut r);
                if d.torso.is_none() {
                    continue;
                }
                match g % 5 { 3 => { d.take(Seat::ArmR); } 4 => { d.take(Seat::LegL); d.take(Seat::LegR); } _ => {} }
                let f = Figure::of(&d, Cast::plain(), 1.0);
                let mut o = Outfit::default();
                o.put(Garment::named(def.id, def.a[g % def.a.len()], def.b[g % def.b.len()], def.pats[g % def.pats.len()], (g % 4) as u8));
                let what = format!("{} on {} ({c:?}, {})", def.name, d.model().id, ["whole", "whole", "whole", "one arm", "no legs"][g % 5]);
                let bare = build(&look(&f, Outfit::default()), &f);
                let clad = build(&look(&f, o), &f);
                n += 1;
                let same = bare.body.idx.len() == clad.body.idx.len() && bare.atlas.px == clad.atlas.px && bare.face.idx.len() == clad.face.idx.len();
                if same == goes_on(&f, def.slot) {
                    odd.push(format!("{what}: {}", if same { "nothing is seen of it" } else { "it is on something that nothing goes on" }));
                }
                let room = |m: &PersonMesh| m.body.pos.iter().fold((Vec3::splat(99.0), Vec3::splat(-99.0)), |(a, b), p| (a.min((*p).into()), b.max((*p).into())));
                if clad.body.pos.iter().any(|p| p.iter().any(|v| !v.is_finite())) {
                    odd.push(format!("{what}: it is nowhere"));
                    continue;
                }
                let ((lo, hi), (a, b)) = (room(&clad), room(&bare));
                if (a - lo).max_element() > 0.75 || (hi - b).max_element() > 0.75 {
                    odd.push(format!("{what}: from {lo} to {hi}, and they are from {a} to {b}"));
                }
                if lo.y < a.y - 0.12 {
                    odd.push(format!("{what}: {:.2} m under the ground", a.y - lo.y));
                }
                if !clad.body.uv.iter().all(|uv| uv.iter().all(|v| (-0.001..=1.001).contains(v))) {
                    odd.push(format!("{what}: painted from beside the sheet"));
                }
            }
        }
        println!("{n} tried on");
        assert!(n > 300 && odd.is_empty(), "{n} tried on, and {}:\n{}", odd.len(), odd.join("\n"));
    }

    /// Nothing can be sewn for a labour robot; and what is worn over one good arm and one iron one has one sleeve.
    #[test]
    fn clothes_go_where_they_can() {
        let mut r = Rng::new(23);
        let d = Droid::new(Class::Labor, 0, &mut r);
        let f = Figure::of(&d, Cast::plain(), 1.0);
        assert!([Slot::OuterTop, Slot::OuterBottom, Slot::FeetOuter, Slot::Hat, Slot::Hands].iter().all(|s| !goes_on(&f, *s)));
        let mut n = Droid::new(Class::Nandroid, 0, &mut r);
        let mut dress = Outfit::default();
        dress.put(Garment::named("shirt", 0x506070, 0xEDE8DC, Pattern::Solid, 1));
        let faces = |d: &Droid| { let f = Figure::of(d, Cast::plain(), 1.0); let (a, b) = (build(&look(&f, dress.clone()), &f).body.idx.len(), build(&look(&f, Outfit::default()), &f).body.idx.len()); a - b };
        let both = faces(&n);
        n.take(Seat::ArmR);
        let mut l = Droid::new(Class::Labor, 0, &mut r);
        n.fit(l.take(Seat::ArmR).unwrap(), Seat::ArmR).unwrap();
        assert!(faces(&n) < both - 200, "a sleeve on an arm it could never go on");
    }
}
