//! Whoever goes about on another body: which that is, and what of hers is on it.
//!
//! Trunk and legs come from one of the service bodies, new, in whichever of the twenty-four colours is nearest to what she was, and without anything by which such a one is led: no collar, no chain, no
//! bell, no rope (`Figure::free`), for this is somebody's own neck. In front the hound has her own two arms, and goes on the flats of her own hands; the orderly has hers at the two bottles. Over it all lies her
//! own back, beaten until it fits. And what shuts the two baskets of a burden are her own two hands, in iron hinges.
//!
//! The back and the two hands are drawn here, each by itself, and hung on that body by the joint they go with (`at`). For a window, a card, a little door and the bench the whole of it stands there (`standing`).

use super::*;
use crate::anim::servo::Make;
use crate::anim::{Act, Animator, Drive, Stance, Style};
use crate::body::build::PersonLook;
use crate::body::shape::{Condition, Shape};
use crate::droid::book::{self, Model as Service, SPRAYS};
use crate::droid::{form, Class, Droid};
use crate::rng::Rng;

/// Those that are a body and not a thing.
pub const BODIES: [&str; 5] = ["hound", "burden", "scout", "orderly", "post"];

/// Of which of them it is that something lies on a body (`Drawn::set` of `borne`).
const HOUND: u8 = 0;
const SCOUT: u8 = 2;
const ORDERLY: u8 = 3;

/// Which of the service bodies has that name: its place among them, and what it is.
pub fn service(name: &str) -> Option<(u8, &'static Service)> {
    book::models(Class::Misc).iter().position(|m| m.id == name).map(|i| (i as u8, book::model(Class::Misc, i as u8)))
}
/// One more than the place of whichever can of paint comes nearest to that colour.
pub fn nearest_paint(c: Rgb) -> u8 {
    let far = |a: Rgb, b: Rgb| { let (a, b) = (a.lab(), b.lab()); (0..3).map(|i| (a[i] - b[i]).powi(2) * if i == 0 { 0.6 } else { 1.0 }).sum::<f32>() };
    SPRAYS.iter().enumerate().min_by(|a, b| far(Rgb::hex(a.1 .1), c).total_cmp(&far(Rgb::hex(b.1 .1), c))).map_or(0, |q| q.0 as u8 + 1)
}
/// Another body under that head: the trunk of it, and its limbs in the order of `Seat::LIMBS`. `hers` are her own parts; those arms go on it that the thing is made of (`arms`), wherever that body has a place for one.
/// Nothing, if there is no body of that name.
pub fn another(name: &str, head: &Limb, hers: &[Limb], arms: bool, grade: u8, seed: u32) -> Option<(Limb, [Option<Limb>; 4])> {
    let (n, m) = service(name)?;
    let own = hers.iter().find(|l| l.seat == Seat::Torso).unwrap_or(head);
    let coat = nearest_paint(shell::tints(own, &own.model().paint).shell);
    let new = |s: Seat| Limb { coat, grade: grade.clamp(1, 5), ..Limb::new(Class::Misc, n, s, seed.wrapping_mul(7).wrapping_add(s as u32)) };
    let limbs = Seat::LIMBS.map(|s| {
        if s.leg() { return m.gear.legs().then(|| new(s)) }
        if !m.arms { return None }
        // (whoever came without keeps those of the body)
        Some(hers.iter().find(|l| arms && l.seat == s && !l.broken()).copied().unwrap_or_else(|| new(s)))
    });
    Some((new(Seat::Torso), limbs))
}
/// Does that one go on her own arms?
pub fn on_her_own_arms(kind: &str) -> bool {
    matches!(kind, "hound" | "orderly")
}

// ------------------------------------------------------------------ what is hers, on that body

/// Her own back, over the back of something else: its outside to z, and nothing round it but the edge, four bolts, the number and the eleven days. The hands of the baskets: `shape` 1 the left one, 2 the right, and
/// `set` 1 when they are open.
pub(super) fn borne(w: &mut Work) {
    let k = w.k;
    let Some(l) = w.d.parts.iter().find(|l| l.seat == Seat::Torso).copied() else { return };
    let q = loose_as(&Lump::from(l), &Bent::default());
    let line = |y: f32| Vec3::new(-q.mid.x, y, -q.mid.z);
    // (as a plate for somebody's chest is had: from the shoulders to the waist, and of that the back)
    let plate = husk::bare(&q.body, line(q.lo.y), line(q.hi.y)).map(|(s, holes)| {
        let (lo, hi) = boxed(&s);
        let high = hi.y - lo.y;
        let s = halved(&halved(&s, Vec3::Y * (lo.y + high * 0.47), Vec3::NEG_Y), Vec3::Y * (lo.y + high * 0.94), Vec3::Y);
        (halved(&s, Vec3::Z * (line(0.0).z + (hi.z - line(0.0).z) * 0.30), Vec3::NEG_Z), holes)
    }).filter(|(s, _)| { let (lo, hi) = boxed(s); !s.idx.is_empty() && hi.x - lo.x > 0.16 && hi.y - lo.y > 0.18 && husk::covers(s, Vec3::Z) > 0.70 });
    let half;
    match plate {
        Some((mut s, holes)) => {
            let (lo, hi) = boxed(&s);
            (half, _) = ((hi - lo) * 0.5, ());
            let mid = (lo + hi) * 0.5;
            let atlas = husk::marked(&mut s, &q.atlas, hash(w.d.no as u64, &[0xB0E]), line(lo.y), line(hi.y), None, &[]);
            let to = Affine3A::from_translation(-mid);
            put_there(&mut s, &to);
            for g in holes.iter().filter(|g| g.at.cmpge(lo + 0.012).all() && g.at.cmple(hi - Vec3::new(0.012, 0.012, -0.05)).all()) { w.hole(to * husk::at_a_hole(g), g.wide) }
            if w.at(1) { banded_behind(w, &s, 0.8) }
            w.bits.push((s, atlas));
        }
        None => {
            half = Vec3::new(0.17, 0.16, 0.035);
            staves(w, &l, Affine3A::from_rotation_y(std::f32::consts::PI), half * 2.0, 7);
        }
    }
    w.plate = half * 2.0;
    if w.at(2) { for (x, y) in [(-0.86f32, 0.80f32), (0.86, 0.80), (-0.84, -0.80), (0.84, -0.80)] {
        w.b.cube([x * half.x * T, y * half.y * T, (half.z * 0.10 + 0.004) * T], [1.1, 1.1, 1.0], k.bare);
        w.b.cube([x * half.x * T, y * half.y * T, (half.z * 0.10 + 0.004) * T + 0.6], [0.6, 0.6, 0.5], k.metal);
    } }
    if !w.at(4) { return }
    number(w, Affine3A::from_translation(Vec3::new(half.x * 0.40, -half.y * 0.62, half.z + 0.004)), 0.060);
    beads(w, 0..11, 0.0078, |i| { let x = (i as f32 - 5.0) / 5.0; Vec3::new(-x * half.x * 0.62, half.y * (0.80 - 0.10 * x * x), half.z * (0.96 - 0.35 * x * x) + 0.008) });
}
/// A band round the edge, on the inside of a plate that looks to z.
fn banded_behind(w: &mut Work, s: &Surf, broad: f32) {
    let k = w.k;
    let (lo, _) = boxed(s);
    let rim: Vec<Vec2> = s.pos.iter().filter(|p| p[2] < lo.z + 0.006).map(|p| Vec2::new(p[0], p[1])).collect();
    let mut v: Vec<Vec3> = vec![];
    for i in 0..28 {
        let a = i as f32 / 28.0 * std::f32::consts::TAU;
        let d = Vec2::new(a.sin(), a.cos());
        let Some(p) = rim.iter().copied().max_by(|p, q| p.dot(d).total_cmp(&q.dot(d))) else { return };
        let p = p.extend(lo.z + broad * 0.5 / T);
        if v.last().is_none_or(|q| (*q - p).length() > 0.012) { v.push(p) }
    }
    if v.len() < 3 { return }
    v.push(v[0]);
    strap(&mut w.b, &v, Vec3::Z * broad, 0.34, k.metal);
}
/// One of the two hoops in which a head hangs that is to stay level when all the rest leans: a ring of so much across, in the plane of y and x, with a pin on either side.
fn hoop(w: &mut Work) {
    let (k, r) = (w.k, HOOP * T);
    let v: Vec<Vec3> = (0..=28).map(|i| { let a = i as f32 / 28.0 * std::f32::consts::TAU; Vec3::new(a.sin() * r, a.cos() * r, 0.0) }).collect();
    let flat = w.d.shape == 4;
    strap(&mut w.b, &v, Vec3::Z * if flat { 0.9 } else { 1.5 }, 0.36, if flat { k.metal } else { k.trim });
    for x in [-1.0f32, 1.0] {
        w.b.cube([x * (r + 0.4), 0.0, 0.0], [1.5, 0.9, 0.9], k.metal);
        w.b.cube([x * (r + 1.2), 0.0, 0.0], [0.4, 1.4, 1.4], k.bare);
    }
    if !flat { w.b.cube([0.0, r + 0.2, 0.0], [1.2, 0.5, 2.0], k.metal); }
}
/// Half as much, metres, before it is fitted to whoever hangs in it.
const HOOP: f32 = 0.20;

/// One of the two hands on the lids: it comes out of a hinge that is screwed to the middle of the lid, lies on that with its palm, and its fingers go down over the edge. y is up off the lid, x out over the edge of a right one.
pub(super) fn clasp(w: &mut Work) {
    if w.d.shape >= 3 { return hoop(w) }
    let left = w.d.shape == 1;
    let Some(l) = w.d.parts.iter().find(|l| l.seat == if left { Seat::ArmL } else { Seat::ArmR }).or_else(|| w.d.parts.iter().find(|l| l.seat.arm())).copied() else { return };
    let k = w.k;
    let out = if left { -1.0f32 } else { 1.0 };
    let q = bit(&l, w.bend(&l), Share::Hand(0.34));
    let up = q.thick + 0.006;
    let lie = laid(&q, Vec3::new(0.0, up, 0.0), Vec3::X * out, Vec3::NEG_Y) * q.at[HAND].inverse();
    // (shut, or thrown back about the pin of its hinge)
    let pin = Vec3::new(-out * 0.030, 0.016, 0.0);
    let turn = Affine3A::from_translation(pin) * Affine3A::from_rotation_z(if w.d.set == 1 { out * 1.25 } else { 0.0 }) * Affine3A::from_translation(-pin);
    let to = turn * lie;
    w.limb(&q, to);
    let r = q.r.clamp(0.016, 0.05);
    w.iron(to * q.end, |b| {
        b.post(&ring(r * T + 0.35), -0.6, 0.3, k.trim);
        b.post(&ring(r * T + 0.05), 0.25, 0.9, k.metal);
    });
    let (px, py) = (pin.x * T, pin.y * T);
    for z in [-0.9f32, 0.9] { w.b.cube([px, py * 0.5 + 0.1, z], [1.3, py + 0.5, 0.5], k.metal); }
    w.b.cube([px, py, 0.0], [0.5, 0.5, 2.8], k.blade);
    w.b.cube([px - out * 0.6, 0.05, 0.0], [3.0, 0.35, 3.6], k.metal);
    w.grip = Affine3A::IDENTITY;
}

/// Where that hangs, on somebody of those measures who stands as they were drawn: by which joint, and how it lies there. (`worn_at` for what is worn.)
pub(super) fn at(d: &Drawn, size: Vec3, s: &Shape, rest: &Rest) -> Option<(B, Affine3A)> {
    let put = |b: B, m: Affine3A| (b, Affine3A::from_translation(-rest.at(b)) * m);
    if d.kind == "clasp" && d.shape >= 3 {
        // (the one goes over the crown and under the chin, and turns with the head; the other lies level round the foot of it, and is fast to the arms of the rotors)
        let level = d.shape == 4;
        let (w, h, deep) = (s.head_w * 0.5, s.head_h * 0.5, s.head_d * 0.5);
        let mid = s.chin + h;
        return Some(if level {
            let r = w.max(deep) * 1.16 + 1.6;
            put(B::Chest, Affine3A::from_scale_rotation_translation(Vec3::new(r / HOOP, r / HOOP, PX) / 1.0, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), Vec3::new(0.0, s.chin - 0.6, 0.0)))
        } else {
            put(B::Head, Affine3A::from_scale_rotation_translation(Vec3::new((w * 1.04 + 0.7) / HOOP, (h * 1.10 + 0.7) / HOOP, PX), Quat::IDENTITY, Vec3::new(0.0, mid, 0.4)))
        });
    }
    if d.kind == "clasp" {
        // (the lid of a basket: `paws::basket` has it standing there, six and nine tenths out)
        let u = s.s;
        let side = if d.shape == 1 { -1.0f32 } else { 1.0 };
        let c = Vec3::new(side * 6.9 * u, s.shoulder - 36.6 * u + 27.7 * u, -0.6 * u);
        let lies = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_z(-side * 3.0f32.to_radians());
        let m = Affine3A::from_rotation_translation(lies, c) * Affine3A::from_translation(Vec3::new(side * 0.35 * u, 4.05 * u, 0.0)) * Affine3A::from_scale(Vec3::splat(PX * 0.92));
        return Some(put(B::Spine, m));
    }
    let size = size.max(Vec3::splat(0.02));
    // ---- where there is a place of its own for it: under whoever hangs in the air, as a shield; and behind the bottles of the orderly
    let fitted = |b: B, c: Vec3, q: Quat, wide: f32, high: f32| {
        let (kx, ky) = (wide / (size.x * PX), high / (size.y * PX));
        put(b, Affine3A::from_scale_rotation_translation(Vec3::new(kx, ky, kx.min(ky)) * PX, q, c))
    };
    if d.shape == 0 && d.set == SCOUT {
        let u = s.s;
        return Some(fitted(B::Pelvis, Vec3::new(0.0, 36.6 * u, 0.0), Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), 7.2 * u, 8.4 * u));
    }
    if d.shape == 0 && d.set == ORDERLY {
        let u = s.s;
        return Some(fitted(B::Chest, Vec3::new(0.0, 47.6 * u, 8.6 * u), Quat::IDENTITY, 10.4 * u, 12.6 * u));
    }
    let row = |r: f32| s.torso(r);
    let (top, low) = (row(2.4), row(11.6));
    let deep = [3.0f32, 5.0, 7.0, 9.0, 11.0].map(|r| row(r).hb).into_iter().fold(0.0, f32::max);
    let wide = [3.0f32, 6.0, 9.0].map(|r| row(r).hw).into_iter().fold(0.0, f32::max);
    let kx = (wide * 1.86 / (size.x * PX)).clamp(0.30, 1.25);
    let ky = ((top.y - low.y) / (size.y * PX)).clamp(0.30, 1.25);
    let kz = kx.min(1.0);
    let z = deep + size.z * PX * kz * 0.5 - (size.z * PX * kz * 0.42).min(1.2 * s.s);
    // (the hound bends in the middle, and it lies over the ribs)
    let bone = if d.set == HOUND { B::Chest } else { B::Spine };
    Some(put(bone, Affine3A::from_scale_rotation_translation(Vec3::new(kx, ky, kz) * PX, Quat::IDENTITY, Vec3::new(0.0, (top.y + low.y) * 0.5, z))))
}

// ------------------------------------------------------------------ all of it

/// What of hers goes about on that body, each piece by itself.
pub fn pieces(d: &Drawn) -> Vec<Drawn> {
    let mut v = vec![];
    if d.parts.iter().any(|l| l.seat == Seat::Torso) { v.push(Drawn { kind: "borne", shape: 0, set: BODIES.iter().position(|k| *k == d.kind).unwrap_or(0) as u8, ..d.clone() }) }
    let hands = d.parts.iter().any(|l| l.seat.arm());
    for i in match d.kind { "burden" if hands => 1u8..3, "scout" => 3..5, _ => 0..0 } { v.push(Drawn { kind: "clasp", shape: i, set: d.set, ..d.clone() }) }
    v
}
/// As long as it is being made there is only what is hers of it, and lies there: the back, its outside up, and what else of her goes on that body, one on either side of it.
fn on_the_cloth(w: &mut Work) {
    let d = w.d;
    for p in pieces(d) {
        let q = shaped(&p);
        let to = match (p.kind, p.shape) {
            ("borne", _) => Affine3A::from_translation(Vec3::Y * 0.02) * Affine3A::from_rotation_x(-std::f32::consts::FRAC_PI_2),
            (_, i) => Affine3A::from_translation(Vec3::new(if i % 2 == 1 { -0.36 } else { 0.36 }, 0.02, 0.0)),
        } * q.hold.grip.inverse();
        let mut s = q.loose.body;
        put_there(&mut s, &to);
        w.bits.push((s, q.loose.atlas));
    }
    if on_her_own_arms(d.kind) {
        for l in d.parts.iter().filter(|l| l.seat.arm()) {
            let q = loose_as(&Lump::from(*l), &Bent::default());
            let mut s = q.body;
            put_there(&mut s, &(Affine3A::from_translation(Vec3::new(l.seat.side() * 0.34, 0.06, 0.0)) * Affine3A::from_rotation_x(std::f32::consts::FRAC_PI_2) * Affine3A::from_translation(-q.mid)));
            w.bits.push((s, q.atlas));
        }
    }
    w.grip = Affine3A::IDENTITY;
}
/// The whole of it, standing there: for a card, a window, a little door, and the bench. (In the street it is a body like anybody's.) `shape` is which of the bodies, where there is more than one.
pub(super) fn standing(w: &mut Work, name: &'static str) {
    let d = w.d;
    let Some(head) = d.head else { return };
    if !w.at(5) { return on_the_cloth(w) }
    let Some((torso, limbs)) = another(name, &head, &d.parts, on_her_own_arms(d.kind), 4, d.no) else { return };
    let mut r = Rng::new(hash(d.no as u64, &[0x57A9]));
    let mut a = Droid::new(head.class, head.model, &mut r);
    (a.head, a.torso, a.limbs, a.into) = (Limb { soul: 0, ..head }, Some(torso), limbs, Some(d.no.max(1)));
    let cast = Cast::plain();
    let look = PersonLook { pheno: a.model().build.person(cast.size), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: Default::default(), ..PersonLook::reference(a.model().build.person(cast.size)) };
    let m = form::build(&look, &form::Figure::of(&a, cast, 0.9));
    let make = Make::of(&a, &cast);
    let mut an = Animator::new(m.shape.clone(), Style::default(), true, d.no as u64);
    let flat = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
    for _ in 0..45 {
        an.update(1.0 / 30.0, &Drive {
            pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: Some(Vec3::new(0.0, 1.0, -6.0)), mood: Default::default(), signs: Default::default(), talk: 0.0, hurt: [0.0; 6], shock: 0.0,
            seat: 0.5, wind: Vec3::ZERO, hold: [0, 0], arm: None, view: None, reel: None, woe: Default::default(), make: Some(&make), ground: &flat,
        });
    }
    let bones: Vec<Affine3A> = (0..crate::body::skeleton::NB).map(|b| an.frames.skin(&m.rest, b)).collect();
    let bent = |s: &Surf| {
        let mut s = s.clone();
        for i in 0..s.pos.len() {
            let (p, n) = (Vec3::from(s.pos[i]) * PX, Vec3::from(s.nrm[i]));
            let (mut q, mut o) = (Vec3::ZERO, Vec3::ZERO);
            for k in 0..4 { let x = s.wgt[i][k]; if x > 0.0 { let b = &bones[s.bone[i][k] as usize]; q += b.transform_point3(p) * x; o += b.transform_vector3(n) * x } }
            (s.pos[i], s.nrm[i]) = ((q / PX).into(), o.normalize_or(Vec3::Y).into());
        }
        s
    };
    w.bits.push((bent(&m.body), m.atlas.clone()));
    w.face = Some((bent(&m.face), crate::body::face::paint(&m.look, &roadster::grave(head.class))));
    // ---- and what is hers of the rest, where it hangs
    for p in pieces(d) {
        let q = shaped(&p);
        let size = if q.hold.plate == Vec3::ZERO { q.loose.hi - q.loose.lo } else { q.hold.plate };
        let Some((b, lies)) = at(&p, size, &an.shape, &an.rest) else { continue };
        let to = Affine3A::from_scale(Vec3::splat(1.0 / PX)) * an.frames.0[b.i()] * lies * q.hold.grip.inverse();
        let mut s = q.loose.body;
        put_there(&mut s, &to);
        w.bits.push((s, q.loose.atlas));
    }
    w.grip = Affine3A::IDENTITY;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever it was, there is a body of that name; her own arms are on it where the thing is made of them, the rest is new and of one colour, and everybody fits on it.
    #[test]
    fn there_is_another_body_for_everybody() {
        for c in Class::ALL {
            for (n, m) in book::models(c).iter().enumerate() {
                let limb = |s: Seat| Limb::new(c, n as u8, s, 3 + s as u32);
                let hers = if m.arms { vec![limb(Seat::Torso), limb(Seat::ArmL), limb(Seat::ArmR)] } else { vec![limb(Seat::Torso)] };
                for (kind, name) in [("hound", "mutt"), ("burden", "burro"), ("scout", "bead"), ("orderly", "kidney"), ("post", "samovar")] {
                    let (t, l) = another(name, &limb(Seat::Head), &hers, on_her_own_arms(kind), 4, 9).expect("such a body");
                    assert!(t.class == Class::Misc && t.coat > 0 && t.model().id == name);
                    let body = t.model();
                    for (i, s) in Seat::LIMBS.into_iter().enumerate() {
                        assert_eq!(l[i].is_some(), if s.leg() { body.gear.legs() } else { body.arms }, "{kind} out of {}: {s:?}", m.id);
                        if let Some(l) = l[i] { assert_eq!(l.class == c && l.model == n as u8, s.arm() && m.arms && on_her_own_arms(kind) || c == Class::Misc && l.model == n as u8, "{kind} out of {}: {s:?}", m.id); }
                    }
                }
            }
        }
    }
    #[test]
    fn a_can_of_paint_is_its_own_colour() {
        for (i, (_, c)) in SPRAYS.iter().enumerate() { assert_eq!(nearest_paint(Rgb::hex(*c)), i as u8 + 1) }
    }
}
