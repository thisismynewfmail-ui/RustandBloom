//! Those who work in the scrap works, and were made there: three makes of them, and no two of one make alike.
//!
//! A works that takes people apart is never short of arms. When it needs a pair of hands it puts one together out of what has come
//! in that week: a trunk that nobody wanted, a leg from here and a leg from there, and whichever two arms still close. So the trunk
//! and the head are the works' own, and the limbs are whoever's they were ([`lent`]): another model's, whole, in that model's colours,
//! and then what it took to make them fit. And because people like to be looked at by somebody they are given a face, and that
//! has come in as well.
//!
//! What one is told of them, and what they can do, is in the lists (`labor`, `basic`). Nobody can buy one, and none is ever
//! seen in a street (`book::sold`).

use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff};
use super::visage::{self, Mask};
use super::yard::*;
use super::{book, Class, Limb, Seat};
use crate::body::face::{FaceState, FACE};
use crate::body::paint::{Part, GLOW};
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::rng::hash01;
use glam::{Quat, Vec3};

/// What the works has painted its own with, where it has painted them at all.
pub const HIDE: u32 = 0x5A3B28;
const CHINA: u32 = 0xD9D3CB;

// ---------------------------------------------------------------- what has come in

/// Whose arms, and whose legs, the heavy ones have: anything that closes on a girder. The left ones, and the right ones: two that were one
/// pair do not come in on the same day.
const HEAVY: [[&[&str]; 2]; 2] = [
    [&["goliath", "yellowback", "cleaver", "sleeper", "brandmeister", "bulwark"], &["wrecker", "halberd", "timberjack", "fathom", "slag", "grout"]],
    [&["bulwark", "yellowback", "grout", "bollard", "wrecker"], &["sleeper", "halberd", "cleaver", "slag", "timberjack"]],
];
/// And the others: whatever was deft.
const LIGHT: [[&[&str]; 2]; 2] = [
    [&["clementine", "t5", "gurney", "jasper", "standard", "proto"], &["a86", "m1", "sower", "vesper", "colby", "numen"]],
    [&["m1", "clementine", "sower", "numen", "gurney"], &["porter", "t5", "a86", "franks", "rime"]],
];

/// Which model a limb of theirs came off. It goes by the limb and not by the socket: wherever it is put next it is still that one's.
pub fn lent(l: &Limb) -> (Class, u8) {
    let v = if l.class == Class::Labor { &HEAVY } else { &LIGHT }[l.seat.leg() as usize][(l.seat.side() > 0.0) as usize];
    let first = (hash01(l.seed as u64, &[0x1E47, l.seat as i64]) * v.len() as f32) as usize;
    (0..v.len()).find_map(|i| book::by_id(v[(first + i) % v.len()])).unwrap_or((Class::Basic, 0))
}
/// The same limb as whoever had it before would know it.
fn theirs(l: &Limb) -> Limb {
    let (class, model) = lent(l);
    Limb { class, model, ..*l }
}
/// Beads of weld, laid by somebody who was thinking of something else.
fn weld(k: &mut Kit, s: &At, p: &[P], size: f32) {
    let v: Vec<Vec3> = p.iter().map(|q| s.p(*q)).collect();
    let mut n = 0;
    for w in v.windows(2) {
        let long = (w[1] - w[0]).length();
        let m = (long / (size * 1.2 * s.u)).ceil().max(1.0) as usize;
        for i in 0..m {
            let h = hash01(k.l.seed as u64 ^ 0x3E1E, &[n, 2]);
            let c = w[0].lerp(w[1], (i as f32 + 0.5) / m as f32);
            k.plate(c, Vec3::new(size * (0.9 + 0.3 * h), size * 1.36, size * 0.8) * s.u, facing(w[1] - w[0], c - s.o) * Quat::from_rotation_y((h - 0.5) * 0.8), if h < 0.4 { Dab::Rust } else { Dab::JointDark }, s.w);
            n += 1;
        }
    }
}
/// The zinc that hangs on everything there: a lot, a weight, a letter. (Theirs has an S on it.)
fn docket(k: &mut Kit, s: &At, c: P, turn: f32) {
    let t = s.to(c).turn(0.0, turn, 7.0);
    t.rod(k, [0.0, 0.0, 0.0], [0.1, -0.9, -0.1], 0.07, Dab::JointDark);
    t.block(k, [0.1, -2.1, -0.1], [1.7, 2.4, 0.16], 0.10, Dab::Joint);
    t.say(k, "S", [0.1, -1.7, -0.20], On::Front, 1.0, Dab::Black);
    t.say(k, &k.serial(2), [0.1, -2.8, -0.20], On::Front, 0.62, Dab::Black);
}
/// A butcher's hook: a shank, a bend, a point.
fn hook(k: &mut Kit, s: &At, c: P, size: f32, d: Dab) {
    let h = s.to(c);
    h.rod(k, [0.0, 0.0, 0.0], [0.0, -1.6 * size, 0.0], 0.16 * size, d);
    h.arc(k, [0.55 * size, -1.6 * size, 0.0], [0.0, 0.0, 1.0], 0.55 * size, 0.26 * size, 6, 0.75, 1.32, d);
}
/// Somebody else's limb, whole; and then what it took to make it fit: a strap round it, a bead of weld where the ring of the one did not
/// meet the ring of the other, and the zinc.
fn borrowed(k: &mut Kit) {
    let (l, m) = (k.l, k.m);
    k.l = theirs(&l);
    k.m = k.l.model();
    super::form::draw(k);
    (k.l, k.m) = (l, m);
    let u = k.k;
    if k.seat.arm() {
        let [sh, el, wr, _] = arm_at(k);
        let w = k.s.arm(k.side(), 3.2).hw / u;
        weld(k, &sh, &[[w, -2.2, -1.5], [w * 1.04, -2.5, 0.1], [w, -2.2, 1.7]], 0.62);
        sh.band_at(k, 4.4, 0.18, 0.9, Dab::Black);
        if hash01(l.seed as u64, &[7]) < 0.6 { docket(k, &wr, [1.7, 0.8, -0.8], -60.0) }
        if hash01(l.seed as u64, &[8]) < 0.5 { el.band_at(k, 13.0, 0.14, 0.7, Dab::JointDark) }
    } else {
        let [hi, kn, _, ft] = leg_at(k);
        weld(k, &hi, &[[-1.7, -1.5, -2.4], [0.0, -1.3, -2.6], [1.8, -1.6, -2.3]], 0.62);
        if hash01(l.seed as u64, &[9]) < 0.5 {
            // (it was a little short)
            ft.block(k, [0.0, 0.25, -0.6], [4.6, 0.5, 7.4], 0.12, Dab::Rust);
        }
        if hash01(l.seed as u64, &[10]) < 0.4 { kn.to([0.3, -4.0, 2.2]).turn(0.0, 0.0, -8.0).block(k, [0.0, 0.0, 0.0], [2.4, 2.6, 0.5], 0.12, Dab::Rust) }
    }
}
fn borrowed_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let l = theirs(q.l);
    super::form::colour(c, &Coat::of(&l, &l.model().paint), seat);
}

/// Whose face it is that it has been given: somebody who was made to be looked at.
fn face_from(m: &Mask, st: &FaceState) -> Canvas {
    let model = (hash01(m.head.seed as u64, &[0xFACE, 3]) * book::models(Class::Nandroid).len() as f32) as u8;
    let her = Mask { head: Limb { class: Class::Nandroid, model, coat: 0, ..m.head }, ..m.clone() };
    super::nan::face(&her, st)
}

// ================================================================ the knacker: what is lifted there, it lifts

pub fn knacker(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            // a cowl of boiler plate, cut open in front with a torch; and wired into the hole, a face that was made for a smaller head
            let h = head_at(k);
            neck_end(k, 3.0);
            h.hull(k, [0.0, 0.0, 0.0], &[[13.2, 3.0, 3.6, 0.0, 1.0], [12.0, 5.4, 5.8, 0.0, 0.7], [7.0, 6.5, 6.4, 0.0, 0.3], [0.8, 6.2, 5.8, 0.0, 0.2], [-0.2, 5.0, 4.8, 0.0, 0.2]], 0.38, Dab::Shell);
            // the hole, dark, with a burnt edge; and two cheeks of plate that stand on either side of it
            h.block(k, [0.0, 6.4, -6.0], [11.0, 11.2, 1.0], 0.5, Dab::Black);
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                s.to([5.9, 6.2, -5.7]).turn(0.0, 24.0, 0.0).block(k, [0.0, 0.0, 0.0], [1.5, 12.2, 2.6], 0.4, Dab::ShellDark);
                s.hub(k, [6.6, 7.0, 0.6], [1.0, 0.0, 0.0], 2.3, 1.3, 10, Dab::JointDark, Dab::Rust);
                s.bolts(k, [6.72, 1.6, -5.0], [6.72, 11.0, -5.0], 4, [1.0, 0.0, 0.0], 0.42, Dab::Rust);
            }
            h.to([0.0, 12.4, -5.6]).turn(-16.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [11.6, 1.5, 3.2], 0.4, Dab::ShellDark);
            // the china: askew, and held by the edges
            let f = h.to([0.35, 7.6, -6.7]).turn(0.0, 0.0, -6.0);
            f.block(k, [0.0, 0.0, 0.0], [8.8, 8.6, 1.0], 0.7, Dab::Own);
            pane(k, f.p([0.0, 0.0, -0.54]), f.q, 8.5 * h.u, 8.3 * h.u, [1.0, 1.0, 50.0, 41.0]);
            for (x, y, a, b) in [(-4.2f32, 3.6f32, -5.9f32, 5.4f32), (4.2, 3.7, 5.6, 5.2), (-4.3, -3.2, -6.0, -3.6), (4.3, -2.6, 5.8, -3.8), (0.2, 4.3, 0.6, 5.8)] {
                f.rod(k, [x, y, -0.6], [a, b, -0.2], 0.10, Dab::Joint);
                f.hub(k, [x, y, -0.55], [0.0, 0.0, 1.0], 0.34, 0.4, 6, Dab::Rust, Dab::Black);
            }
            // and a jaw off something else, that is its own to talk with
            let j = h.to([0.0, 1.3, -6.6]);
            j.hull(k, [0.0, 0.0, 0.0], &[[1.7, 4.6, 1.2, 0.0, 0.0], [-0.6, 4.4, 1.5, 0.0, 0.0], [-1.7, 3.2, 1.1, 0.0, 0.2]], 0.36, Dab::JointDark);
            pane(k, j.p([0.0, 0.35, -1.44]), Quat::IDENTITY, 8.0 * h.u, 2.3 * h.u, [4.0, 43.0, 44.0, 8.0]);
            for m in [-1.0f32, 1.0] { ram(k, h.flip(m).p([5.4, 4.4, -5.6]), h.flip(m).p([4.4, 0.6, -6.6]), 0.42 * h.u, Dab::JointDark, h.w, h.w) }
            // what it is lifted by, on days when it is lifted
            h.eye(k, [0.0, 14.0, 1.0], [1.0, 0.0, 0.0], 1.2, 0.5, 8, Dab::Rust);
            weld(k, &h, &[[-2.6, 13.1, -1.4], [-3.0, 13.0, 1.4], [-2.4, 12.8, 3.8]], 0.7);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.0);
            if shell::open(&k.l) { trunk_bones(k, Works::Scrap) }
            // a drum that oil came in, and hoops round it that were somebody's ribs, larger
            case(k, Part::Torso, [0.0, 10.4], cut(0.46, [0.9, 1.0], [1.2, 1.2]), &same, c.w, LIDS);
            sockets(k, 2.4, 2.8);
            stalk(k, [10.4, 13.2], 3.0, 4, Some([-3.4, -1.0, 0.8]));
            case(k, Part::Torso, [13.0, 17.2], cut(0.34, [0.30, 0.30], [0.9, 0.9]), &same, p.w, LIDS);
            for (i, (y, wide, deep)) in [(-1.8f32, 7.7f32, 4.4f32), (-4.2, 8.1, 5.1), (-6.6, 7.7, 5.1), (-8.8, 6.9, 4.7)].into_iter().enumerate() {
                if !kept(k, 40 + i as i64) { continue }
                for m in [-1.0f32, 1.0] {
                    let s = c.flip(m);
                    s.strap(k, &[[0.9, y + 0.5, 6.6], [wide * 0.72, y + 0.7, 5.6], [wide * 1.02, y + 0.1, 1.6], [wide * 0.98, y - 0.5, -1.6], [wide * 0.66, y - 1.1, -deep - 0.5], [1.5, y - 1.5, -deep - 1.0]], [0.0, 1.0, 0.12], 1.05, Dab::Trim);
                }
            }
            // the back comes up behind the head, and down it goes a spine, knuckle by knuckle
            c.hull(k, [0.0, 0.0, 4.4], &[[7.4, 2.2, 1.6, 0.0, 0.8], [5.6, 4.6, 2.6, 0.0, 0.7], [1.6, 7.0, 3.2, 0.0, 0.2], [-2.6, 6.8, 2.6, 0.0, 0.0], [-6.0, 5.0, 1.6, 0.0, 0.0]], 0.42, Dab::Second);
            for i in 0..9 {
                let t = i as f32 / 8.0;
                let (y, z) = (6.2 - 15.6 * t, 7.6 - 2.0 * (t - 0.25).abs() * 1.6);
                let s = c.to([0.0, y, z]).turn(-26.0 + 40.0 * t, 0.0, 0.0);
                s.block(k, [0.0, 0.0, 0.0], [2.5, 1.35, 1.7], 0.30, Dab::Trim);
                s.wedge(k, [0.0, 0.1, 1.3], [0.8, 0.9, 1.6], [0.7, 0.4], Dab::Trim);
                for m in [-1.0f32, 1.0] { s.flip(m).slab(k, [1.7, 0.0, 0.2], [1.3, 0.55, 0.7], Dab::Trim) }
            }
            // a yoke over it, with the hooks it goes about with, and what is on them today
            for m in [-1.0f32, 1.0] { c.flip(m).block(k, [5.6, 2.8, 5.6], [1.1, 4.6, 1.1], 0.24, Dab::Rust) }
            c.hub(k, [0.0, 5.0, 5.9], [1.0, 0.0, 0.0], 0.62, 17.6, 8, Dab::JointDark, Dab::Rust);
            for (i, (x, long)) in [(-7.8f32, 5.0f32), (-4.6, 3.0), (4.4, 4.2), (7.6, 2.4)].into_iter().enumerate() {
                c.chain(k, &[[x, 4.4, 6.0], [x, 4.4 - long, 6.3]], 0.9, Dab::JointDark);
                hook(k, &c, [x, 4.2 - long, 6.3], 1.7, Dab::Joint);
                if i == 1 || i == 3 && k.l.seed % 2 == 0 { docket(k, &c, [x + 0.5, 1.4 - long, 6.6], 180.0) }
            }
            // somebody's hand, on one of them. It is a small one
            {
                let s = c.to([4.9, -4.2, 6.6]).turn(0.0, 180.0, 12.0);
                s.block(k, [0.0, 0.0, 0.0], [1.7, 2.0, 0.9], 0.26, Dab::Own);
                for i in 0..4 { s.block(k, [-0.72 + 0.48 * i as f32, -1.7 - 0.1 * (1.5 - (i as f32 - 1.5).abs()), 0.0], [0.40, 1.5, 0.46], 0.10, Dab::Own) }
                s.to([1.0, 0.1, 0.0]).turn(0.0, 0.0, 34.0).block(k, [0.0, -0.6, 0.0], [0.44, 1.3, 0.46], 0.10, Dab::Own);
                s.hub(k, [0.0, 1.2, 0.0], [0.0, 1.0, 0.0], 0.52, 0.7, 8, Dab::Rust, Dab::Black);
            }
            // an apron of hide, bolted on: it has not been off since
            square(k, 0, |k| {
                c.to([0.0, -7.2, -6.7]).turn(4.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [9.4, 7.6, 0.5], 0.16, Dab::Own);
                let f = p.on(B::FlapF).to([0.0, 0.4, -5.2]).turn(3.0, 0.0, 0.0);
                f.block(k, [0.0, -7.4, 0.0], [11.6, 15.6, 0.5], 0.20, Dab::Own);
            });
            for m in [-1.0f32, 1.0] {
                let s = c.flip(m);
                s.strap(k, &[[4.0, -3.8, -6.6], [4.6, -0.6, -5.2], [4.4, 1.2, -2.0], [4.0, 1.8, 2.0]], [1.0, 0.0, 0.0], 1.2, Dab::Second);
                s.bolt(k, [4.0, -4.2, -6.95], [0.0, 0.0, -1.0], 0.5, Dab::Joint);
            }
            // the belt, and a steel, a cleaver and a pair of nippers in it
            p.block(k, [0.0, 0.2, 0.0], [13.4, 1.5, 10.4], 0.3, Dab::Second);
            let t = p.to([6.7, 0.2, -2.6]).turn(0.0, 80.0, 6.0);
            t.block(k, [0.0, -3.4, 0.0], [3.6, 5.4, 0.42], 0.12, Dab::Joint);
            t.block(k, [1.2, 0.8, 0.0], [0.9, 3.4, 0.9], 0.20, Dab::Rust);
            p.rod(k, [-6.9, 1.6, -2.2], [-7.2, -6.0, -2.4], 0.34, Dab::Joint);
            p.block(k, [-6.8, 2.6, -2.2], [0.9, 2.2, 0.9], 0.20, Dab::Trim);
            let _ = u;
        }
        _ => borrowed(k),
    }
}
pub fn knacker_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    if seat.arm() || seat.leg() { return borrowed_paint(c, q, seat) }
    let t = q.t;
    let seed = q.seed;
    let (scale, bright) = (Rgb::hex(0x6E3A22), Rgb::hex(0x8A5A34));
    let body = |part: Part, p: Pt| -> Ink {
        // boiler plate: seams with rivets along them, and scale wherever the paint has given up
        if patch(seed, p.g, p.y, 6.0, if matches!(part, Part::Torso) && p.y > 14 { 0.42 } else { 0.24 }) { return Ink::new(if patch(seed ^ 5, p.g, p.y, 3.0, 0.4) { bright } else { scale }, Stuff::Metal).lit(-0.5) }
        match part {
            Part::Torso if p.f == 1 || p.f == 3 => if p.a() == 0 { Ink { c: t.shell.scale(0.6), ..enamel(t.shell) } } else { enamel(t.shell) },
            Part::Torso if p.y % 11 == 0 => Ink { c: t.shell.scale(0.62), ..enamel(t.shell) },
            Part::Torso if p.y % 11 == 2 && p.x.rem_euclid(5) == 2 => ink(0x8C8880, Stuff::Metal),
            _ => enamel(t.shell),
        }
    };
    let cloth = |n: usize, x: i32, y: i32| (n == 0).then(|| {
        // hide; what has run down it, and where it has been wiped
        let h = Rgb::hex(HIDE);
        let long = run(seed ^ 0x51, x, 13.0);
        let v = if (y as f32) < long { 0.42 } else if patch(seed ^ 9, x, y, 4.0, 0.34) { 0.68 } else { 1.0 };
        ink(0, Stuff::Cloth).c.lerp(h.scale(v), 1.0)
    }).map(|c| Ink::new(c, Stuff::Cloth));
    coat(c, q, seat, Stuff::Metal, (CHINA, Stuff::Porcelain), &body, &no_pics, &cloth);
}
/// Somebody's face, down to the end of the nose; under that it has a jaw of its own. One of the eyes has been knocked out of the china, and out of the hole
/// looks what it looks with. The other is a doll's: it is half shut, and it follows nobody.
pub fn knacker_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let own = (hash01(m.head.seed as u64, &[0xE7E, 1]) < 0.5) as usize;
    let away = if own == 0 { 0.55 } else { -0.55 };
    let worn = FaceState { smile: 0.6, open: 0.0, teeth: 0.0, blush: 0.0, tears: 0.0, tired: 0.0, squint: [0.0; 2], furrow: [-0.35; 2], gaze: [[away, -0.35]; 2], lid: [0.66 - 0.2 * l.pain; 2], ..*st };
    let mut c = face_from(m, &worn);
    for i in 0..2usize {
        let cx = if i == 0 { 13.5f32 } else { 38.5 };
        for y in 9..42 {
            for x in 0..FACE {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - 26.0);
                if i != own {
                    // (the colour has gone out of it, as it does)
                    if visage::oval(px, py, 9.5, 10.0, 2.6) < 1.12 {
                        let q = c.rgb(x, y);
                        let g = (q.0 as f32 * 0.35 + q.1 as f32 * 0.5 + q.2 as f32 * 0.15) as u8;
                        c.set(x, y, q.mix(Rgb(g, g, g), 0.78).mix(Rgb::hex(0x8C877C), 0.18).scale(0.86));
                    }
                    continue;
                }
                let turn = ((py.atan2(px) + 3.2) * 2.4) as i64;
                let d = visage::oval(px, py, 9.0, 9.6, 2.0) + 0.30 * (m.h(turn, 731) - 0.5);
                if d >= 1.0 {
                    // the edge of the china, as thick as it is
                    if d < 1.13 { c.set(x, y, Rgb::hex(if py > 0.0 { 0xF1EBE0 } else { 0x8F877B })) }
                    continue;
                }
                c.set(x, y, Rgb::hex(0x0B0909));
                let (gx, gy) = (px - l.gaze[0] * 2.6, py + l.gaze[1] * 2.4);
                let far = gx.hypot(gy);
                let r = 3.1 + 1.0 * l.fear - 0.7 * l.slant[i].max(0.0);
                let lid = l.lid[i].min(1.2);
                if far < 6.6 && far >= 5.2 { c.set(x, y, Rgb::hex(if gy < -2.0 { 0x7C766C } else if (gy.atan2(gx) * 3.0) as i32 % 2 == 0 { 0x3E3833 } else { 0x57504A })) }
                if far < 5.2 { c.set(x, y, Rgb::hex(0x1C0F0A)) }
                // (a shutter comes down over it, from above and from below)
                if far < 5.2 && gy.abs() > 5.2 * lid { c.set(x, y, Rgb::hex(0x4A443E)); continue }
                if far < r { light(&mut c, x, y, Rgb::hex(if far < r * 0.42 { 0xFFF0C4 } else { 0xFF7A1C }), Rgb::hex(0x3A1608), l.power * if far < r * 0.42 { 1.0 } else { 0.86 }) }
                else if far < 5.2 && l.power > 0.0 { c.over(x, y, Rgb::hex(0x9A3E10), 0.55 * l.power * (1.0 - (far - r) / (5.4 - r))) }
            }
        }
        if i == own {
            // it went off like a plate does
            for (k, (dx, dy)) in [(-11.0f32, -13.0f32), (9.0, -17.0), (12.0, 7.0), (-9.0, 13.0)].into_iter().enumerate() { visage::crack(&mut c, m, (cx + dx * 0.72, 26.0 + dy * 0.62), (cx + dx * 1.35, 26.0 + dy * 1.4), 740 + k as i64 * 7, 1.0) }
        }
    }
    // it is not hers any more: grey at the edges, and hair-fine cracks from every wire
    for (i, (p, q)) in [((3.0f32, 5.0f32), (17.0f32, 15.0f32)), ((49.0, 5.0), (36.0, 13.0)), ((2.0, 36.0), (9.0, 39.0)), ((50.0, 33.0), (43.0, 38.0))].into_iter().enumerate() { visage::crack(&mut c, m, p, q, 700 + i as i64 * 11, 0.8) }
    for y in 0..42 { for x in 0..FACE { let d = x.min(51 - x).min(y); if d < 6 { c.over(x, y, Rgb::hex(0x4A443E), 0.55 - 0.09 * d as f32) } } }
    // and under it, a row of steel
    for y in 42..FACE {
        for x in 0..FACE {
            let u = (x as f32 + 0.5 - 26.0) / 22.0;
            let gap = 0.5 + 3.4 * l.open + if l.teeth > 0.45 { 0.6 } else { 0.0 };
            let v = y as f32 + 0.5 - 47.0 + l.smile * 1.6 * u.abs().powf(1.6);
            let tooth = (x + (v > 0.0) as i32 * 2).rem_euclid(5);
            let col = if v.abs() < gap { Rgb::hex(0x0C0A0A) } else if tooth == 0 { Rgb::hex(0x24201E) } else { Rgb::hex(0x9A948A).scale(if tooth == 1 { 1.15 } else { 0.86 - 0.05 * (v.abs() - gap) }) };
            c.set(x, y, col);
            // (there is something burning, further in)
            if v.abs() < gap - 0.6 && l.power > 0.0 { light(&mut c, x, y, Rgb::hex(0xFF8A2C), Rgb::hex(0x0C0A0A), l.power * (0.38 + 0.4 * l.open)) }
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ================================================================ the remnant: it helps them into it

/// Tall, and narrow, and it bends from the neck.
pub fn remnant(k: &mut Kit) {
    match k.seat {
        Seat::Head => {
            // a long head with nothing on it, of the sort that coats are sold from; and before it, on two straps, somebody
            let h = head_at(k);
            neck_end(k, 2.3);
            h.hull(k, [0.0, 0.0, 0.0], &[[14.2, 2.0, 2.6, 0.0, 2.6], [13.2, 3.8, 4.8, 0.0, 2.0], [9.6, 4.7, 5.8, 0.0, 1.2], [5.0, 4.3, 5.2, 0.0, 0.2], [1.2, 3.1, 3.4, 0.0, -0.6], [0.2, 2.4, 2.6, 0.0, -0.4]], 0.36, Dab::Shell);
            // stitches over the crown, from the brow to the nape
            for i in 0..7 { let t = i as f32 / 6.0; let a = -0.5 + 2.0 * t; h.slab(k, [0.0, 9.4 + 4.7 * (a * 1.1).cos(), 1.4 + 6.4 * (a * 1.1).sin()], [1.5, 0.34, 0.34], Dab::Black) }
            // the mask stands off it by the breadth of a finger: one sees that there is a gap
            let f = h.to([0.0, 6.4, -6.1]).turn(-2.0, 0.0, 3.5);
            f.hull(k, [0.0, 0.0, 0.0], &[[5.9, 3.6, 0.45, 0.0, 0.5], [4.6, 5.0, 0.6, 0.0, 0.0], [-2.8, 5.0, 0.6, 0.0, 0.0], [-5.2, 3.4, 0.5, 0.0, 0.2]], 0.34, Dab::Own);
            pane(k, f.p([0.0, -0.2, -0.64]), f.q, 9.3 * h.u, 9.6 * h.u, [1.0, 2.0, 50.0, 49.0]);
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                s.strap(k, &[[4.9, 9.4, -5.9], [5.5, 9.8, -2.0], [5.0, 10.2, 3.4], [2.4, 10.0, 6.8], [0.0, 9.9, 7.2]], [0.0, 1.0, 0.0], 0.8, Dab::Second);
                s.strap(k, &[[4.8, 3.6, -5.8], [5.0, 3.6, -2.0], [4.4, 3.8, 3.0], [2.2, 4.0, 5.2], [0.0, 4.0, 5.6]], [0.0, 1.0, 0.0], 0.8, Dab::Second);
                s.hub(k, [5.3, 9.6, -3.6], [1.0, 0.0, 0.0], 0.62, 0.5, 6, Dab::Joint, Dab::JointDark);
                s.hub(k, [4.9, 3.6, -3.4], [1.0, 0.0, 0.0], 0.62, 0.5, 6, Dab::Joint, Dab::JointDark);
            }
            // it speaks from the throat
            h.hub(k, [0.0, 0.8, -3.6], [0.0, 0.0, 1.0], 1.7, 0.8, 10, Dab::JointDark, Dab::Black);
            for x in [-0.8f32, 0.0, 0.8] { h.slab(k, [x, 0.8, -4.04], [0.26, 2.2, 0.1], Dab::Joint) }
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.4);
            let u = k.k;
            if shell::open(&k.l) { trunk_bones(k, Works::Scrap) }
            // one can see through it: a spine, a cage, and inside the cage a lamp in a cloth
            let (cw, pw) = (c.w, p.w);
            let y = |r: f32| k.s.torso(r).y;
            let (y0, y1) = (y(0.6), y(14.0));
            k.hose(&[Vec3::new(0.0, y0, 1.5 * u), Vec3::new(0.0, y0 + (y1 - y0) * 0.35, 2.4 * u), Vec3::new(0.0, y0 + (y1 - y0) * 0.7, 1.5 * u), Vec3::new(0.0, y1, 1.0 * u)], 1.0 * u, Dab::Black, &move |t| blend(cw, pw, t));
            case(k, Part::Torso, [0.0, 2.2], cut(0.36, [0.5, 0.7], [0.4, 0.4]), &same, c.w, LIDS);
            sockets(k, 1.5, 2.1);
            for i in 0..8 {
                let t = i as f32 / 7.0;
                let (yy, w) = (y(1.0 + 13.0 * t), if t < 0.55 { cw } else { pw });
                let s = At { o: Vec3::new(0.0, yy, (2.2 + 0.9 * (t * 3.1).sin()) * u), u, m: 1.0, q: rx(-8.0 + 16.0 * t), w };
                s.block(k, [0.0, 0.0, 0.0], [1.9, 1.15, 1.5], 0.24, Dab::Trim);
                s.wedge(k, [0.0, 0.0, 1.1], [0.6, 0.8, 1.2], [0.7, 0.4], Dab::Trim);
            }
            for (i, (yy, wide, deep, drop)) in [(-2.7f32, 4.4f32, 2.7f32, 1.0f32), (-4.3, 4.7, 3.0, 1.2), (-5.9, 4.7, 3.0, 1.4), (-7.5, 4.4, 2.7, 1.7), (-9.0, 3.8, 2.1, 1.9)].into_iter().enumerate() {
                if !kept(k, 50 + i as i64) { continue }
                for m in [-1.0f32, 1.0] {
                    let s = c.flip(m);
                    let end = if i == 4 { 1.9 } else { 0.5 };
                    s.strap(k, &[[0.8, yy + 0.7, 2.7], [wide * 0.76, yy + 0.8, 2.5], [wide, yy + 0.2, 0.2], [wide * 0.80, yy - drop * 0.5, -deep * 0.86], [end, yy - drop, -deep - 0.1]], [0.0, 1.0, 0.1], 0.62, Dab::Trim);
                }
            }
            c.block(k, [0.0, -5.7, -3.1], [1.0, 6.6, 0.6], 0.18, Dab::Trim);
            k.lamp(c.p([0.0, -5.6, 0.0]), Vec3::NEG_Z, 1.0 * u, c.w);
            c.hub(k, [0.0, -5.6, 0.5], [0.0, 1.0, 0.0], 1.25, 2.6, 8, Dab::Glow, Dab::JointDark);
            for m in [-1.0f32, 1.0] { c.flip(m).hose(k, &[[0.9, -4.4, 0.4], [2.6, -3.0, 0.6], [3.2, -6.2, 0.4], [1.0, -8.8, 0.8]], 0.30, Dab::Rubber) }
            // hips off a tailor's dummy, and a ring with everybody's keys
            case(k, Part::Torso, [13.4, 18.2], cut(0.32, [0.30, 0.35], [0.9, 0.7]), &same, p.w, LIDS);
            p.block(k, [0.0, -0.2, 0.0], [8.6, 0.9, 6.0], 0.22, Dab::Second);
            let r = p.to([4.5, -0.6, -1.4]);
            r.eye(k, [0.2, -1.1, 0.0], [1.0, 0.0, 0.0], 1.0, 0.2, 8, Dab::Joint);
            for (i, a) in [-24.0f32, -8.0, 8.0, 26.0].into_iter().enumerate() {
                let t = r.to([0.24, -2.0, 0.0]).turn(a, 0.0, 0.0);
                t.slab(k, [0.0, -1.2, 0.0], [0.16, 2.2 + 0.2 * (i % 2) as f32, 0.26], Dab::Joint);
                t.slab(k, [0.0, -2.1, -0.28], [0.16, 0.5, 0.5], Dab::Joint);
            }
            docket(k, &p, [-4.7, -0.4, -1.0], 90.0);
        }
        _ => borrowed(k),
    }
}
pub fn remnant_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    if seat.arm() || seat.leg() { return borrowed_paint(c, q, seat) }
    let t = q.t;
    let seed = q.seed;
    let body = |part: Part, p: Pt| -> Ink {
        // linen over a form, gone the colour of tea
        let i = Ink::new(t.shell, Stuff::Cloth);
        if matches!(part, Part::Torso) && p.a() == 0 { return Ink { c: t.shell.scale(0.66), ..i } }
        if patch(seed, p.g, p.y, 7.0, 0.30) { Ink { c: t.shell.mix(Rgb::hex(0x6A4A34), 0.42), ..i } } else if (p.g + p.y) % 2 == 0 { Ink { c: t.shell.scale(0.95), ..i } } else { i }
    };
    coat(c, q, seat, Stuff::Cloth, (CHINA, Stuff::Porcelain), &body, &no_pics, &no_cloth);
}
/// Whoever it was, she had been painted smiling. Where her eyes were there are two holes, and some way behind them, and not quite where they
/// ought to be, there is what it looks with.
pub fn remnant_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let calm = FaceState { smile: 0.75, open: 0.0, teeth: 0.0, lid: [1.0; 2], furrow: [0.0; 2], squint: [0.0; 2], tired: 0.0, tears: 0.0, blush: 0.0, pallor: 0.0, gaze: [[0.0; 2]; 2], ..*st };
    let mut c = face_from(m, &calm);
    for i in 0..2 {
        let cx = if i == 0 { 14.5f32 } else { 37.5 };
        for y in 10..40 {
            for x in 0..FACE {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - 25.0);
                let d = visage::oval(px, py, 8.6, 10.6, 2.4);
                if d < 1.0 { c.set(x, y, Rgb::hex(0x0D0B0B)) } else if d < 1.12 { c.over(x, y, Rgb::hex(0x3A3230), 0.8) }
                if d >= 0.93 { continue }
                // a small cold lamp: it does not sit in the middle of the hole, and it goes about in there
                let (gx, gy) = (px - l.gaze[0] * 4.6 - if i == 0 { 1.4 } else { -0.6 }, py + l.gaze[1] * 4.4 - if i == 0 { 0.6 } else { -0.8 });
                let r = 2.9 + 1.3 * l.fear - 0.8 * l.slant[i].max(0.0);
                let lid = l.lid[i].min(1.2);
                let open = (gy / r).abs() < lid && !(l.smile > 0.35 && gy / r > 1.15 - l.smile);
                let far = gx.hypot(gy) / r;
                if l.gone(m) != i as i32 && open && far < 1.0 { light(&mut c, x, y, if far < 0.45 { Rgb::hex(0xF4FBFF) } else { Rgb::hex(0x9CC8D8) }, Rgb::hex(0x1A2024), l.power * if far < 0.45 { 1.0 } else { 0.62 }) }
                else if far < 2.3 && l.power > 0.0 && l.on { c.over(x, y, Rgb::hex(0x34505A), (0.42 * (1.0 - (far - 1.0) / 1.3)).max(0.0) * l.power * lid.min(1.0)) }
            }
        }
        // what comes out of there, when something does, is black
        if l.tears > 0.05 { visage::run_down(&mut c, m, cx as i32 - 2 + 3 * i as i32, 35, 5 + (l.tears * 11.0) as i32, Rgb::hex(0x16100E), 90 + i as i64) }
    }
    // across it, from the hair to the chin, somebody has let her fall once
    visage::crack(&mut c, m, (34.0, 1.0), (27.0, 24.0), 810, 1.0);
    visage::crack(&mut c, m, (27.0, 24.0), (33.0, 50.0), 811, 1.0);
    visage::crack(&mut c, m, (28.0, 30.0), (9.0, 47.0), 812, 0.7);
    // (the mouth is only painted. When it talks there is a light behind the crack)
    if l.open > 0.08 && l.power > 0.0 { for y in 26..50 { let x = 27 + (y - 24) / 5; if m.h(y as i64, 813) < 0.25 + 0.7 * l.open { light(&mut c, x, y, Rgb::hex(0xCFE8F0), Rgb::hex(0x1A1614), l.power * (0.35 + 0.6 * l.open)) } } }
    if l.teeth > 0.45 || l.smile < -0.4 { for x in 18..34 { c.over(x, 44, Rgb::hex(0x2A1614), 0.5 + 0.3 * l.teeth) } }
    c
}

// ================================================================ the gleaner: it picks out what is still good

pub fn gleaner(k: &mut Kit) {
    match k.seat {
        Seat::Head => {
            // a hood of hide with nobody's face in it: only what looks, out of five of them
            let h = head_at(k);
            neck_end(k, 2.3);
            h.hull(k, [0.0, 0.0, 0.0], &[[13.4, 2.6, 3.0, 0.0, 2.2], [12.2, 4.8, 5.4, 0.0, 1.4], [7.4, 5.8, 6.4, 0.0, 0.6], [2.0, 5.2, 5.6, 0.0, 0.4], [-0.4, 4.4, 4.6, 0.0, 0.6]], 0.40, Dab::Second);
            h.to([0.0, 12.6, -4.6]).turn(-24.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [9.8, 1.2, 3.8], 0.36, Dab::SecondDark);
            for m in [-1.0f32, 1.0] { h.flip(m).to([5.2, 6.4, -5.2]).turn(0.0, 30.0, 0.0).block(k, [0.0, 0.0, 0.0], [1.2, 11.4, 2.6], 0.36, Dab::SecondDark) }
            h.block(k, [0.0, 6.6, -5.7], [9.2, 11.4, 0.9], 0.5, Dab::Black);
            // each on a barrel of its own, and no two of a length
            for (i, (x, y, r, long)) in [(-2.1f32, 8.3f32, 1.9f32, 1.9f32), (1.9, 7.7, 2.4, 1.2), (0.3, 11.2, 1.2, 1.5), (-2.7, 4.7, 1.2, 1.1), (1.2, 4.3, 1.4, 2.0)].into_iter().enumerate() {
                h.hub(k, [x, y, -6.1 - long * 0.5], [0.0, 0.0, 1.0], r + 0.32, long + 0.4, 10, [Dab::Joint, Dab::JointDark, Dab::Rust, Dab::Joint, Dab::JointDark][i], Dab::Black);
                let at = [[12.0f32, 14.0f32], [38.0, 14.0], [10.0, 38.0], [26.0, 38.0], [42.0, 38.0]][i];
                round_screen(k, h.p([x, y, -6.34 - long]), Vec3::NEG_X, Vec3::Y, r * h.u, at, if i < 2 { 11.4 } else { 7.4 }, 0.3 * h.u);
            }
            // where one would look for a mouth there is a row of needles, with thread in one of them
            h.block(k, [0.0, 1.7, -6.1], [6.4, 1.1, 0.8], 0.2, Dab::JointDark);
            for i in 0..7 { let x = -2.7 + 0.9 * i as f32; h.rod(k, [x, 1.6, -6.4], [x * 1.08, -0.7 - 0.3 * (i % 3) as f32, -6.9], 0.09, Dab::Joint) }
            h.cable(k, &[[1.8, 0.9, -6.6], [2.4, -1.6, -6.4], [4.2, -2.2, -4.6], [4.9, -0.6, -2.0]], 0.07, 0);
            // a lock of hair, kept
            square(k, 1, |k| for (i, (x, z, l)) in [(4.6f32, -3.4f32, 6.0f32), (5.2, -2.4, 7.4), (5.4, -1.2, 6.6), (5.3, 0.0, 5.0)].into_iter().enumerate() { h.to([x, 4.4, z]).turn(0.0, 0.0, 5.0 + 3.0 * i as f32).block(k, [0.0, -l * 0.5, 0.0], [0.7, l, 1.0], 0.2, Dab::Own) });
            h.block(k, [5.1, 4.7, -1.8], [1.1, 0.9, 4.2], 0.2, Dab::Trim);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 11.6);
            if shell::open(&k.l) { trunk_bones(k, Works::Scrap) }
            case(k, Part::Torso, [0.0, 12.2], cut(0.42, [0.9, 1.0], [0.6, 0.6]), &same, c.w, LIDS);
            sockets(k, 1.6, 2.2);
            case(k, Part::Torso, [11.8, 18.2], cut(0.36, [0.2, 0.2], [0.9, 0.7]), &same, p.w, LIDS);
            // on its back what it has picked: a rack of bobbins, and over that a hump of cable
            c.block(k, [0.0, -4.8, 4.6], [9.0, 9.8, 1.0], 0.3, Dab::Rust);
            for j in 0..3 {
                for i in 0..3 {
                    if !kept(k, 60 + (i + 3 * j) as i64) { continue }
                    let s = c.to([-2.8 + 2.8 * i as f32, -1.6 - 3.0 * j as f32, 5.9]);
                    let d = [Dab::Rust, Dab::Joint, Dab::Trim, Dab::Rust][(i * 2 + j + k.l.seed as usize) % 4];
                    s.hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.92, 1.7, 8, d, Dab::Black);
                    for y in [-1.0f32, 1.0] { s.hub(k, [0.0, y, 0.0], [0.0, 1.0, 0.0], 1.24, 0.22, 8, Dab::JointDark, Dab::JointDark) }
                }
            }
            c.hull(k, [0.0, 1.2, 4.2], &[[2.4, 2.6, 1.4, 0.0, 0.0], [1.2, 4.8, 2.2, 0.0, 0.0], [-1.2, 5.0, 2.0, 0.0, 0.0]], 0.42, Dab::Second);
            for i in 0..5 { let x = -3.4 + 1.7 * i as f32; c.cable(k, &[[x, -0.4, 6.0], [x * 0.7, 2.2, 6.2], [x * 0.4, 3.8, 4.2], [x * 0.7, 2.6, 1.6]], 0.26, i % 4) }
            // before it a roll of tools, open: all of them small, all of them bright
            square(k, 0, |k| c.to([0.0, -6.0, -4.0]).turn(3.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [8.8, 9.0, 0.5], 0.2, Dab::Own));
            c.strap(k, &[[-4.4, -5.2, -4.5], [4.4, -5.2, -4.5]], [0.0, 1.0, 0.0], 0.8, Dab::Second);
            for (i, (long, wide)) in [(4.0f32, 0.5f32), (3.2, 0.34), (4.6, 0.42), (3.6, 0.8), (4.2, 0.3), (3.0, 0.6), (4.4, 0.36)].into_iter().enumerate() {
                let x = -3.5 + 1.16 * i as f32;
                c.slab(k, [x, -4.9 - 0.1 * (i % 3) as f32, -4.5], [wide, long, 0.22], if i == 3 { Dab::Trim } else { Dab::Joint });
                c.hub(k, [x, -4.9 + long * 0.5, -4.5], [0.0, 1.0, 0.0], 0.34, 0.8, 6, Dab::Rust, Dab::Black);
            }
            for m in [-1.0f32, 1.0] { c.flip(m).strap(k, &[[3.4, -1.7, -4.4], [3.6, 0.7, -3.0], [3.5, 1.3, 0.4], [3.2, 0.4, 4.2]], [1.0, 0.0, 0.0], 0.9, Dab::Second) }
            // shears on a string; eyes, in a jar
            p.cable(k, &[[-3.8, 0.4, -3.6], [-4.4, -2.2, -4.0], [-4.3, -3.4, -3.9]], 0.10, 0);
            for m in [-1.0f32, 1.0] { let s = p.to([-4.3, -3.6, -3.9]).turn(0.0, 0.0, m * 9.0); s.eye(k, [m * 0.5, -0.4, 0.0], [0.0, 0.0, 1.0], 0.55, 0.22, 8, Dab::JointDark); s.slab(k, [0.0, -3.2, 0.0], [0.42, 4.4, 0.2], Dab::Joint) }
            let j = p.to([4.7, -1.6, -1.8]);
            j.hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.35, 3.0, 10, Dab::Glass, Dab::Glass);
            j.hub(k, [0.0, 1.7, 0.0], [0.0, 1.0, 0.0], 1.45, 0.5, 10, Dab::Rust, Dab::JointDark);
            for (x, y, z) in [(-0.6f32, -0.8f32, -1.05f32), (0.5, -0.4, -1.15), (-0.1, 0.5, -1.2), (0.9, 0.5, -0.8)] { j.hub(k, [x, y, z], [0.0, 0.0, 1.0], 0.44, 0.34, 6, Dab::Own, Dab::Black) }
            docket(k, &p, [2.6, -0.6, -4.0], 0.0);
        }
        _ => borrowed(k),
    }
}
pub fn gleaner_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    if seat.arm() || seat.leg() { return borrowed_paint(c, q, seat) }
    let t = q.t;
    let seed = q.seed;
    let body = |_: Part, p: Pt| -> Ink {
        let i = Ink::new(t.shell, Stuff::Metal);
        if patch(seed, p.g, p.y, 5.0, 0.36) { Ink { c: Rgb::hex(0x7A4A2C), ..i } } else if p.y % 9 == 0 { Ink { c: t.shell.scale(0.7), ..i } } else { i }
    };
    let cloth = |n: usize, x: i32, y: i32| Some(if n == 1 && seat == Seat::Head { let h = [0xC9743A, 0xE0C060, 0x2A2228, 0x8A3A2A][seed as usize % 4]; ink(h, Stuff::Cloth).lit(if x % 4 == 0 { -1.4 } else { 0.2 } - y as f32 * 0.04) } else { ink(HIDE, Stuff::Cloth).lit(if y % 4 == 0 { -0.8 } else { 0.0 } - if patch(seed ^ 3, x, y, 4.0, 0.3) { 0.9 } else { 0.0 }) });
    coat(c, q, seat, Stuff::Metal, (CHINA, Stuff::Porcelain), &body, &no_pics, &cloth);
}
/// Five eyes that were five people's. They do not blink together.
pub fn gleaner_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x141010);
    let hues = [0x5AA0E0u32, 0xE8A030, 0x7ACB5A, 0xC05A4A, 0xB8D8F0, 0x9A6AD0, 0x6A4A2E];
    for i in 0..5usize {
        let ([cx, cy], pr) = ([[12.0f32, 14.0f32], [38.0, 14.0], [10.0, 38.0], [26.0, 38.0], [42.0, 38.0]][i], if i < 2 { 11.4f32 } else { 7.4 });
        let hue = Rgb::hex(hues[(m.h(i as i64, 21) * hues.len() as f32) as usize % hues.len()]);
        let (made, born) = (i % 2 == 0, m.h(i as i64, 22) < 0.45);
        // (each has its own time: a blink runs through the five of them like a thought)
        let lid = (l.lid[i % 2] + 0.10 * ((l.clock * (0.7 + 0.13 * i as f32) + i as f32 * 1.7).sin()).min(0.0)).clamp(0.0, 1.2);
        let late = 0.7 + 0.12 * i as f32;
        for y in (cy - pr) as i32..=(cy + pr) as i32 {
            for x in (cx - pr) as i32..=(cx + pr) as i32 {
                let (px, py) = ((x as f32 + 0.5 - cx) / pr, (y as f32 + 0.5 - cy) / pr);
                let d = px.hypot(py);
                if d > 1.0 || x < 0 || y < 0 || x >= FACE || y >= FACE { continue }
                let slant = l.slant[(i + 1) % 2] * 0.28 * if px < 0.0 { 1.0 } else { -1.0 };
                let shut = py < -1.06 + 1.9 * (1.0 - lid.min(1.0)) + slant * px.abs() || py > 1.02 - 0.85 * (l.smile - 0.3).max(0.0);
                if shut { c.set(x, y, if made { Rgb::hex(CHINA).scale(0.72) } else { Rgb::hex(0x4A3626) }); continue }
                let (gx, gy) = (px - l.gaze[0] * 0.40 * late, py + l.gaze[1] * 0.40 * late);
                let r = gx.hypot(gy);
                let (iris, pupil) = (0.62 - 0.10 * l.fear, 0.26 + 0.16 * l.fear - 0.10 * l.slant[0].max(0.0));
                let white = if born { Rgb::hex(0xE8E2D6) } else { Rgb::hex(0x201C1A) };
                if l.gone(m) == i as i32 || !l.on { c.set(x, y, if r < pupil { Rgb::hex(0x0A0808) } else if r < iris { hue.scale(0.34) } else { white.scale(0.5) }); continue }
                if r < pupil { c.set(x, y, Rgb::hex(0x0A0808)) } else if r < iris { let v = hue.scale(if (px.atan2(py) * 5.0) as i32 % 2 == 0 { 1.12 } else { 0.86 }); c.put(x, y, [v.0, v.1, v.2, if l.power > 0.4 { GLOW } else { 255 }]) } else { c.set(x, y, white.scale(1.0 - 0.25 * d)) }
                if (px + 0.32).hypot(py + 0.36) < 0.15 { c.set(x, y, Rgb::hex(0xFFFFFF)) }
            }
        }
        if l.tears > 0.05 && i < 2 { visage::run_down(&mut c, m, cx as i32 + 3, (cy + pr) as i32 - 2, 3 + (4.0 * l.tears) as i32, Rgb::hex(0x8AA0A8), 95 + i as i64) }
    }
    // (what it says one hears, and there is a little light between the lenses when it does)
    if l.open > 0.06 && l.power > 0.0 { for x in 18..32 { if m.h(x as i64, 30) < l.open + 0.2 { light(&mut c, x, 26, Rgb::hex(0xFFB060), Rgb::hex(0x241A12), l.power * (0.4 + 0.5 * l.open)) } } }
    if l.teeth > 0.45 { for x in 4..48 { if x % 3 != 0 { c.over(x, 50, Rgb::hex(0xB4462E), 0.9 * l.teeth) } } }
    c
}
