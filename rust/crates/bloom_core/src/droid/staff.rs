//! Those who go about on foot in the great works of the two capitals, and are found nowhere else: four makes, each drawn round what it does there.
//!
//! The Glassman is two and a half metres of rod with a looking-glass for a face: they see themselves in it. The Barrow is a sack barrow that stands up by itself, with straps, and a liftman's cap on a grille.
//! Fetch goes on four legs, and has a padded clamp where others have a mouth, made to measure for one wrist. The Notary has a writing desk for a chest, and on his back a rack with six faces, of which none is his.
//!
//! None of them was put together out of others, like those of the town works (`knackers`): somebody has designed them. What one is told of them, and what they can do, is in the lists (`labor`, `misc`, `basic`).
//! Nobody can buy one, and none is ever seen in a street (`book::sold`). In the black house they are sprayed black (`Limb::coat`), and what was brass there is steel ([`black`]).

use super::book::Mould;
use super::kit::*;
use super::misc::{self, hoop, spoked, there};
use super::shell::{self, Coat, Ink, Stuff};
use super::visage::{self, Mask};
use super::yard::*;
use super::Seat;
use crate::body::face::{FaceLook, FaceState, FACE};
use crate::body::paint::{Part, GLOW};
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::rng::hash01;
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

/// What they are called in the book.
pub const MAKES: [&str; 4] = ["glassman", "barrow", "fetch", "notary"];
/// One of those of the black house: they have been sprayed.
pub fn black(l: &super::Limb) -> bool {
    l.coat != 0
}
/// Bright metal: brass in the one house, steel in the other.
fn bright(k: &Kit) -> Dab {
    if black(&k.l) { Dab::Joint } else { Dab::Trim }
}
/// Old bone, or the same thing in iron that has been sprayed over with everything else.
fn bone(k: &Kit) -> Dab {
    if black(&k.l) { Dab::ShellDark } else { Dab::Bone }
}

/// What carries: dark iron.
const IRON: Dab = Dab::JointDark;
/// What is written on enamel; and on enamel that has been sprayed black.
fn ink_on(k: &Kit) -> Dab {
    if black(&k.l) { Dab::Trim } else { Dab::Black }
}

// ================================================================ the Glassman

/// Two metres and a half, and one sees the wall past it. Its hands hang to its ankles, for a lever at either end of the station.
pub static REED: Mould = Mould {
    torso: &[
        [0.0, 2.30, 1.40, 1.50], [1.0, 3.00, 1.70, 1.80], [4.0, 2.80, 1.70, 1.75], [8.0, 2.10, 1.40, 1.45], [11.0, 1.70, 1.20, 1.30], [13.5, 1.90, 1.30, 1.50], [16.5, 2.20, 1.45, 1.65], [18.6, 2.00, 1.25, 1.45], [20.0, 1.50, 1.05, 1.15],
    ],
    arm: &[[0.0, 0.95, 1.05], [3.0, 0.92, 1.00], [8.6, 0.74, 0.82], [10.4, 0.70, 0.76], [13.0, 0.78, 0.86], [18.6, 0.60, 0.66], [20.0, 0.52, 0.56]],
    leg: &[
        [0.0, 1.05, 1.15, 1.20, 1.55], [2.5, 1.10, 1.20, 1.25, 1.55], [11.0, 0.85, 0.92, 0.90, 1.55], [12.5, 0.82, 0.88, 0.84, 1.55], [16.0, 0.86, 0.84, 1.00, 1.55], [20.0, 0.74, 0.74, 0.86, 1.55], [24.0, 0.66, 0.68, 0.72, 1.55], [26.0, 0.60, 0.60, 0.62, 1.55],
    ],
    head: [9.2, 9.6, 4.0], shoulder: 40.4, hip: 25.0, crotch: 23.8, knee: 13.0, ankle: 2.2, joint: 1.50, elbow: 17.0, wrist: 33.0, hand: 5.4, reach: 4.60, foot: [8.6, 2.6], neck: 0.80,
};
/// Where the middle of its glass is on its head, in thirteenths of it, and how far out the glass goes.
const GLASS: P = [0.0, 6.6, -0.55];
const ROUND: f32 = 5.7;

pub fn glassman(k: &mut Kit) {
    let (brass, bone) = (bright(k), bone(k));
    match k.seat {
        Seat::Head => {
            // a shaving-glass on a stalk: a fork, two nuts, a ring; and it is turned, with two fingers, until one sees oneself in it
            let h = head_at(k);
            neck_end(k, 0.9);
            h.hub(k, [0.0, -0.4, 0.5], [0.0, 1.0, 0.0], 1.0, 1.6, 10, brass, Dab::JointDark);
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                s.hose(k, &[[0.0, 0.2, 0.6], [3.6, 0.0, 0.7], [6.6, 1.9, 0.6], [7.3, 4.6, 0.2], [7.3, 6.6, 0.0]], 0.42, IRON);
                s.hub(k, [7.4, 6.6, 0.0], [1.0, 0.0, 0.0], 1.05, 1.0, 10, brass, brass);
                for i in 0..6 { let a = (i as f32 + 0.5) / 6.0 * TAU; s.slab(k, [7.5, 6.6 + a.cos() * 1.05, a.sin() * 1.05], [0.9, 0.34, 0.34], Dab::JointDark); }
            }
            let g = h.to([0.0, GLASS[1], 0.0]);
            g.eye(k, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], ROUND + 0.25, 0.95, 18, brass);
            // the back of it is board, with a paper on it that says what for and how many
            g.hub(k, [0.0, 0.0, 0.45], [0.0, 0.0, 1.0], ROUND, 0.7, 18, Dab::Own, Dab::Own);
            g.slab(k, [0.0, 0.6, 0.86], [5.0, 3.0, 0.08], Dab::Shell);
            g.say(k, &k.serial(3), [0.0, 0.7, 0.96], On::Back, 1.5, ink_on(k));
            // before the glass a line of light, as over a picture: it falls on whoever is in front of it
            g.rod(k, [0.0, ROUND + 0.4, 0.4], [0.0, ROUND + 2.2, -0.6], 0.26, Dab::JointDark);
            g.rod(k, [0.0, ROUND + 2.2, -0.6], [0.0, ROUND + 2.3, -2.6], 0.26, Dab::JointDark);
            g.hub(k, [0.0, ROUND + 2.1, -2.7], [1.0, 0.0, 0.0], 0.95, 6.4, 8, IRON, Dab::JointDark);
            g.hub(k, [0.0, ROUND + 1.6, -2.75], [1.0, 0.0, 0.0], 0.55, 5.6, 6, Dab::Glow, Dab::JointDark);
            round_screen(k, h.p(GLASS), Vec3::NEG_X, Vec3::Y, ROUND * h.u, [26.0, 26.0], 25.4, 0.35 * h.u);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.4);
            let u = k.k;
            if shell::open(&k.l) { trunk_bones(k, Works::Scrap) }
            // a spine, a hanger for shoulders, and ribs that have nothing to hold
            let (cw, pw) = (c.w, p.w);
            let y = |r: f32| k.s.torso(r).y;
            let (y0, y1) = (y(-1.6), y(15.0));
            for i in 0..11 {
                let t = i as f32 / 10.0;
                let s = At { o: Vec3::new(0.0, y0 + (y1 - y0) * t, (0.9 + 0.9 * (t * 3.1).sin()) * u), u, m: 1.0, q: rx(-7.0 + 14.0 * t), w: if t < 0.55 { cw } else { pw } };
                s.block(k, [0.0, 0.0, 0.0], [1.35, 1.10, 1.25], 0.22, bone);
                s.wedge(k, [0.0, 0.0, 0.95], [0.45, 0.62, 1.1], [0.7, 0.4], bone);
            }
            c.hub(k, [0.0, -0.9, 0.2], [1.0, 0.0, 0.0], 0.55, 8.4, 8, IRON, brass);
            c.hose(k, &[[-4.1, -0.9, 0.2], [-2.2, 0.2, 0.7], [0.0, 0.6, 0.9], [2.2, 0.2, 0.7], [4.1, -0.9, 0.2]], 0.34, bone);
            for (i, (yy, wide, deep)) in [(-2.6f32, 2.9f32, 1.7f32), (-4.2, 3.1, 1.9), (-5.8, 3.0, 1.8), (-7.4, 2.6, 1.6), (-9.0, 2.1, 1.3)].into_iter().enumerate() {
                if !kept(k, 50 + i as i64) { continue }
                for m in [-1.0f32, 1.0] { c.flip(m).strap(k, &[[0.5, yy + 0.5, 1.5], [wide * 0.8, yy + 0.5, 1.3], [wide, yy, 0.0], [wide * 0.78, yy - 0.7, -deep * 0.86], [0.45, yy - 1.1, -deep - 0.1]], [0.0, 1.0, 0.1], 0.42, bone); }
            }
            sockets(k, 0.9, 1.2);
            // hips: a clamp, and the belt it carries its apron on
            p.block(k, [0.0, -1.6, 0.2], [4.6, 2.4, 2.8], 0.5, IRON);
            p.block(k, [0.0, 0.1, 0.0], [5.4, 0.8, 4.0], 0.2, Dab::Second);
            p.block(k, [0.0, 0.1, -2.1], [1.3, 1.1, 0.3], 0.1, brass);
            // the apron: numbers, of everybody who has looked into it. They hang one over the next, like scales
            let zinc = |k: &mut Kit, s: &At, x: f32, yy: f32, n: i64| {
                let h = hash01(k.l.seed as u64 ^ 0xA9A0, &[n]);
                let t = s.to([x, yy, -0.05 * (n % 3) as f32]).turn(7.0 + 5.0 * h, 0.0, (h - 0.5) * 9.0);
                t.slab(k, [0.0, -1.0, 0.0], [1.72, 2.1, 0.16], if h < 0.16 { Dab::Rust } else if h > 0.80 { Dab::Second } else { Dab::Shell });
                t.say(k, &format!("{:02}", (h * 97.0) as i32 + 2), [0.0, -1.1, -0.12], On::Front, 1.05, if h > 0.80 { Dab::Trim } else { ink_on(k) });
            };
            let bib = c.to([0.0, -4.2, -2.6]).turn(5.0, 0.0, 0.0);
            for r in 0..3 { for x in 0..3 { let n = r * 3 + x; if kept(k, 60 + n as i64) { zinc(k, &bib, (x as f32 - 1.0) * 1.75, -1.6 * r as f32, n as i64) } } }
            for m in [-1.0f32, 1.0] { c.flip(m).strap(k, &[[1.6, -4.2, -2.7], [2.0, -1.2, -1.6], [2.1, 0.0, 0.2], [1.6, -1.0, 1.6]], [1.0, 0.0, 0.0], 0.45, Dab::Second) }
            let f = p.on(B::FlapF).to([0.0, 0.0, -2.35]).turn(4.0, 0.0, 0.0);
            for r in 0..6 { for x in 0..3 { let n = 20 + r * 3 + x; if kept(k, 60 + n as i64) { zinc(k, &f, (x as f32 - 1.0) * (1.75 + 0.05 * r as f32), -0.2 - 1.65 * r as f32, n as i64) } } }
            // a leather, for the glass
            let t = p.to([2.9, -0.2, -0.6]);
            t.slab(k, [0.0, -1.6, 0.0], [0.3, 2.8, 1.8], Dab::Second);
            t.slab(k, [0.12, -3.1, 0.2], [0.24, 1.2, 1.3], Dab::SecondDark);
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, wr, _] = arm_at(k);
            let (a, u) = (k.arm(), k.k);
            // rod and tendon, and at each joint a ring that has been oiled every day
            k.knuckle(sh.o, Vec3::X, 0.95 * u, 2.0 * u, sh.w);
            let (l1, l2) = ((a.shoulder.y - a.elbow.y) / u, (a.elbow.y - a.wrist.y) / u);
            sh.cone(k, [0.0, -0.7, 0.0], [0.0, -l1 * 0.5, 0.0], 0.62, 0.40, 8, bone, bone);
            sh.cone(k, [0.0, -l1 * 0.5, 0.0], [0.0, -l1 + 0.6, 0.0], 0.40, 0.58, 8, bone, bone);
            sh.rod(k, [0.0, -1.2, 0.75], [0.0, -l1 + 0.9, 0.80], 0.16, Dab::Joint);
            sh.hub(k, [0.0, -l1 * 0.34, 0.0], [0.0, 1.0, 0.0], 0.66, 0.6, 8, brass, brass);
            k.knuckle(el.o, Vec3::X, 0.78 * u, 1.7 * u, el.w);
            el.cone(k, [0.0, -0.6, 0.0], [0.0, -l2 * 0.45, 0.0], 0.54, 0.34, 8, bone, bone);
            el.cone(k, [0.0, -l2 * 0.45, 0.0], [0.0, -l2 + 0.5, 0.0], 0.34, 0.46, 8, bone, bone);
            for z in [-0.55f32, 0.6] { el.rod(k, [0.0, -1.0, z], [0.0, -l2 + 0.7, z * 0.8], 0.11, Dab::Joint) }
            el.hub(k, [0.0, -l2 * 0.78, 0.0], [0.0, 1.0, 0.0], 0.62, 1.5, 8, Dab::Second, Dab::Second);
            k.hub(wr.o, Vec3::Y, 0.42 * u, 0.9 * u, 8, brass, Dab::JointDark, wr.w);
            fist(k, 0.86, bone, None);
        }
        _ => {
            let [hi, kn, an, _] = leg_at(k);
            let u = k.k;
            let (l1, l2) = ((hi.o.y - kn.o.y) / u, (kn.o.y - an.o.y) / u);
            k.knuckle(hi.o, Vec3::X, 1.05 * u, 2.2 * u, hi.w);
            hi.cone(k, [0.0, -0.7, 0.0], [0.0, -l1 * 0.55, 0.0], 0.78, 0.46, 8, bone, bone);
            hi.cone(k, [0.0, -l1 * 0.55, 0.0], [0.0, -l1 + 0.6, 0.0], 0.46, 0.66, 8, bone, bone);
            hi.rod(k, [0.0, -1.2, 0.9], [0.0, -l1 + 0.9, 0.9], 0.17, Dab::Joint);
            k.knuckle(kn.o, Vec3::X, 0.90 * u, 1.9 * u, kn.w);
            kn.hull(k, [0.0, 0.1, -0.85], &[[0.9, 0.5, 0.25, 0.0, 0.0], [0.0, 0.85, 0.42, 0.0, 0.0], [-1.0, 0.5, 0.25, 0.0, 0.0]], 0.3, IRON);
            kn.cone(k, [0.0, -0.6, 0.0], [0.0, -l2 * 0.5, 0.0], 0.62, 0.38, 8, bone, bone);
            kn.cone(k, [0.0, -l2 * 0.5, 0.0], [0.0, -l2 + 0.3, 0.0], 0.38, 0.44, 8, bone, bone);
            kn.hub(k, [0.0, -l2 * 0.72, 0.0], [0.0, 1.0, 0.0], 0.58, 0.55, 8, brass, brass);
            foot(k, 7.6, 2.3, 1.1, [1.5, 1.3, 1.7], IRON);
        }
    }
}
pub fn glassman_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let body = |_: Part, p: Pt| -> Ink { Ink { c: if p.y % 9 == 0 { t.shell.scale(0.7) } else { t.shell }, ..enamel(t.shell) } };
    coat(c, q, seat, Stuff::Metal, (0x6E5236, Stuff::Timber), &body, &no_pics, &no_cloth);
}
/// How silvered glass looks with nobody before it: grey, darker to the edge, a little blind where the silver has gone; and what is said by whoever has no mouth runs over it as a ring does over water.
fn silver(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x20262A));
    let ring = (st.clock * 1.6).fract() * 1.25;
    for y in 0..FACE {
        for x in 0..FACE {
            let (px, py) = ((x as f32 + 0.5 - 26.0) / 25.4, (y as f32 + 0.5 - 26.0) / 25.4);
            let d = px.hypot(py);
            let streak = ((px * 0.8 + py * 1.3 + 2.0) * 3.1).sin();
            let mut v = 0.46 - 0.22 * d * d - 0.10 * py + if streak > 0.90 { 0.13 } else { 0.0 };
            if st.open > 0.06 { v += 0.22 * st.open * (1.0 - ((d - ring).abs() / 0.10)).max(0.0) }
            let blind = hash01(m.head.seed as u64 ^ 0x5117, &[x as i64 / 2, y as i64 / 2]) < 0.012 + 1.5 * (d - 0.74).max(0.0) * (0.35 + 0.4 * m.age()).min(1.3);
            let q = Rgb::hex(0xAEBBBE).scale(v.clamp(0.08, 1.0) * 1.25);
            c.set(x, y, if blind { Rgb::hex(0x37342E) } else { q });
        }
    }
    c
}
/// What is in its glass: as a rule nobody. Whoever it is held before is painted there by whoever draws them both ([`in_the_glass`]).
pub fn glassman_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = silver(m, st);
    crack(&mut c, m);
    c
}
/// One crack, from the rim, that it has had for a long time.
fn crack(c: &mut Canvas, m: &Mask) {
    if m.age() > 1.4 || m.h(3, 0x6C) < 0.4 { visage::crack(c, m, (47.0, 9.0), (33.0, 21.0), 940, 1.0); visage::crack(c, m, (33.0, 21.0), (30.0, 34.0), 941, 0.7); }
}
/// Somebody's face, as they have it at that very moment, in a glass that is held before them: the other way round, smaller, a little green; `face` is what is painted on them (`FACE` by `FACE`), `skin` what is
/// round it, `hair` over it. `much`: how clearly, 0 .. 1; the last face stays, and goes slowly.
pub fn in_the_glass(m: &Mask, st: &FaceState, face: &Canvas, skin: Rgb, hair: Rgb, much: f32) -> Canvas {
    let mut c = silver(m, st);
    let much = much.clamp(0.0, 1.0);
    // (so large it stands in the round, and a little below the middle: there is hair above it)
    const BIG: f32 = 0.70;
    for y in 0..FACE {
        for x in 0..FACE {
            let (px, py) = (x as f32 + 0.5 - 26.0, y as f32 + 0.5 - 28.5);
            let d = (px / 25.4).hypot((y as f32 + 0.5 - 26.0) / 25.4);
            let (u, v) = (26.0 - px / BIG, 26.0 + py / BIG);
            let here = if (0.0..FACE as f32).contains(&u) && (0.0..FACE as f32).contains(&v) {
                let q = face.get(u as i32, v as i32);
                Some(if q[3] < 40 { skin } else { Rgb(q[0], q[1], q[2]) })
            } else {
                // (what frames it: hair above and to both sides, and the end of a neck)
                let (ax, up) = (px.abs() / (FACE as f32 * BIG * 0.5), -py / (FACE as f32 * BIG * 0.5));
                if up > -0.9 && ax < 1.34 && up < 1.42 - 0.20 * ax * ax { Some(hair.scale(if (x + y / 3) % 4 == 0 { 0.82 } else { 1.0 })) } else if up <= -0.9 && ax < 0.42 { Some(skin.scale(0.72)) } else { None }
            };
            let Some(q) = here else { continue };
            // (silver gives back nine tenths, and is a little green)
            let q = q.scale(0.92 - 0.26 * d * d).mix(Rgb::hex(0x9FB8AC), 0.14);
            let was = c.rgb(x, y);
            c.set(x, y, was.mix(q, much));
        }
    }
    crack(&mut c, m);
    c
}

/// What is to be seen on whoever wears somebody else's face, if they are one of those who do: the Glassman, in whose glass it is, and the Notary, who has put it on. `mine` and `theirs`: what each of the two faces is painted
/// from, and how it is just now; `much`: how clearly it is there. Nothing, for anybody who has only their own.
pub fn worn(mine: &FaceLook, st: &FaceState, theirs: &FaceLook, them: &FaceState, much: f32) -> Option<Canvas> {
    let m = mine.mask.as_deref()?;
    let id = m.head.model().id;
    if !matches!(id, "glassman" | "notary") { return None; }
    let face = crate::body::face::paint(theirs, them);
    // (whoever was made is as white as their shell, and has the wig they have)
    let (skin, hair) = match theirs.mask.as_deref() {
        Some(t) => { let shell = t.tints().shell; (shell, super::form::hair(&t.head, &t.cast).map_or(shell.scale(0.62), |h| h.1)) }
        None => (theirs.skin, theirs.hair),
    };
    let st = FaceState { power: st.power.max(0.2), ..*st };
    Some(if id == "glassman" { in_the_glass(m, &st, &face, skin, hair, much) } else { in_their_place(m, &st, &face, skin) })
}

// ================================================================ the Barrow

/// So many texels high it was drawn.
pub const BARROW: f32 = 60.0;
const G: f32 = 53.0 / BARROW;
pub static BARROW_CAST: Mould = Mould {
    torso: &[[0.0, 7.4 * G, 2.0 * G, 3.0 * G], [10.0, 7.4 * G, 2.0 * G, 3.0 * G], [20.0, 7.4 * G, 2.0 * G, 3.0 * G]],
    arm: &[[0.0, 1.2 * G, 1.3 * G], [9.5, 1.0 * G, 1.1 * G], [20.0, 0.9 * G, 1.0 * G]], leg: &[[0.0, 1.0 * G, 6.0 * G, 6.0 * G, 9.0 * G], [26.0, 1.0 * G, 6.0 * G, 6.0 * G, 9.0 * G]],
    head: [8.6 * G, 9.0 * G, 7.6 * G], shoulder: 47.0 * G, hip: 8.0 * G, crotch: 12.0 * G, knee: 6.0 * G, ankle: 10.0 * G,
    joint: 3.0 * G, elbow: 21.6 * G, wrist: 42.6 * G, hand: 5.2 * G, reach: 9.4 * G, foot: [10.0 * G, 1.4 * G], neck: 1.0 * G,
};
pub fn barrow(k: &mut Kit) {
    let (brass, bone) = (bright(k), bone(k));
    let u = misc::unit(k, BARROW);
    match k.seat {
        Seat::Head => {
            // a box with a grille, on the bent end of a pipe; on it a liftman's cap, with the strap under what would be a chin
            let h = At::new(Vec3::new(0.0, k.s.chin, 0.0), k.s.head_h / 9.0, 1.0, B::Head);
            neck_end(k, 1.1);
            h.block(k, [0.0, 3.3, 0.2], [7.0, 6.2, 5.6], 0.9, Dab::Shell);
            h.block(k, [0.0, 3.2, -2.75], [5.8, 5.0, 0.5], 0.4, brass);
            pane(k, h.p([0.0, 3.2, -3.04]), Quat::IDENTITY, 5.2 * h.u, 4.4 * h.u, [1.0, 5.0, 50.0, 42.0]);
            for i in 0..5 { h.slab(k, [0.0, 1.5 + 0.86 * i as f32, -3.14], [5.4, 0.20, 0.16], Dab::JointDark) }
            for m in [-1.0f32, 1.0] { h.flip(m).hub(k, [3.6, 3.4, 0.2], [1.0, 0.0, 0.0], 1.35, 0.6, 10, Dab::JointDark, brass); h.flip(m).strap(k, &[[3.7, 6.2, -0.4], [3.75, 3.4, -1.1], [3.2, 0.5, -1.5], [0.0, -0.4, -1.8]], [0.0, 0.2, 1.0], 0.5, Dab::Black) }
            // (the cap was red, and has a number on it instead of a name)
            let c = h.to([0.5, 6.5, 0.0]).turn(3.0, 0.0, -9.0);
            c.hub(k, [0.0, 1.0, 0.0], [0.0, 1.0, 0.0], 3.1, 2.3, 14, Dab::Own, Dab::Own);
            c.hub(k, [0.0, 0.15, 0.0], [0.0, 1.0, 0.0], 3.2, 0.5, 14, brass, brass);
            c.hub(k, [0.0, 2.1, 0.0], [0.0, 1.0, 0.0], 3.16, 0.24, 14, brass, Dab::Own);
            c.say(k, &k.serial(2), [0.0, 1.1, -3.16], On::Front, 1.2, brass);
        }
        Seat::Torso => {
            let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
            let (on, low) = (W_ONE(B::Pelvis), W_ONE(B::ThighR));
            // ---- two iron wheels, and an axle
            for side in [-1.0f32, 1.0] {
                let w = W_ONE(B::leg(side)[1]);
                spoked(k, v(side * 9.0, 6.0, 3.6), side, 6.0 * u, 1.0 * u, 7, 0.0, [IRON, Dab::Black, brass], w);
                hoop(k, v(side * 9.0, 6.0, 3.6), Vec3::X, 6.05 * u, 0.3 * u, 1.3 * u, 20, Dab::Rubber, w);
            }
            k.rod(v(-9.0, 6.0, 3.6), v(9.0, 6.0, 3.6), 0.5 * u, Dab::Joint, low);
            // ---- what one stands on: a tongue of plate, bright with soles; and the board, that leans back a little
            k.block(v(0.0, 1.0, -4.6), v(14.6, 0.55, 9.4), Quat::IDENTITY, 0.12 * u, Dab::Joint, low);
            for i in 0..7 { k.plate(v(-6.4 + 2.13 * i as f32, 1.32, -9.0), v(1.05, 0.14, 0.7), ry(24.0), if i % 2 == 0 { Dab::Glow } else { Dab::Black }, low); }
            let q = rx(6.5);
            let b = |x: f32, y: f32, z: f32| v(0.0, 1.4, 0.6) + q * v(x, y, z);
            let s = At { o: b(0.0, 0.0, 0.0), u, m: 1.0, q, w: on };
            for m in [-1.0f32, 1.0] {
                let r = s.flip(m);
                r.hose(k, &[[7.2, -0.6, 0.0], [7.3, 14.0, 0.0], [7.3, 32.0, 0.0], [7.0, 43.0, 0.2], [6.6, 47.0, 2.0], [6.4, 48.4, 5.4]], 0.62, IRON);
                // (handles, worn by whoever pushed it when it still had to be pushed)
                r.hub(k, [6.4, 48.5, 6.4], [0.0, 0.0, 1.0], 0.82, 4.2, 8, Dab::Own, Dab::Black);
                r.rod(k, [7.2, 4.5, 0.2], [8.6, 4.6, 3.0], 0.36, Dab::JointDark);
                r.rod(k, [7.2, 22.0, 0.3], [8.4, 5.4, 3.6], 0.30, Dab::JointDark);
            }
            for i in 0..9 { if there(k, 30 + i as i64, 0.5) { s.block(k, [0.0, 3.0 + 4.7 * i as f32, 0.1], [13.8, 3.9, 0.7], 0.16, if i % 4 == 2 { Dab::SecondDark } else { Dab::Second }) } }
            // (and in the wood, where shoulders and heels have been, it is black)
            s.slab(k, [0.0, 33.5, -0.28], [9.0, 3.0, 0.08], Dab::Black);
            s.slab(k, [0.0, 5.4, -0.28], [6.2, 2.2, 0.08], Dab::Black);
            // ---- three straps: over the shoulders, the forearms, the shins. They hang open, and wait
            for (y, n) in [(35.0f32, 0i64), (24.0, 1), (9.0, 2)] {
                let lies = 0.9 + 0.5 * hash01(k.l.seed as u64, &[0x57, n]);
                s.strap(k, &[[-7.4, y, 0.3], [-7.2, y - 0.3, -1.0], [-4.0, y - 2.6 * lies, -1.9], [0.4, y - 3.4 * lies, -1.8], [2.4, y - 5.0 * lies, -1.2]], [0.0, 1.0, 0.1], 1.7, Dab::Own);
                s.block(k, [2.6, y - 5.5 * lies, -1.2], [2.0, 1.5, 0.4], 0.12, brass);
                s.strap(k, &[[7.4, y, 0.3], [7.4, y - 1.0, -0.9], [7.0, y - 4.2, -1.0]], [0.0, 1.0, 0.1], 1.7, Dab::Own);
            }
            // ---- the dial of a lift, half round, over the board: which floor. It has never been right
            let d = s.to([0.0, 46.4, 0.4]);
            d.arc(k, [0.0, 0.0, -0.5], [0.0, 0.0, 1.0], 4.4, 0.7, 12, 0.25, 0.75, brass);
            d.slab(k, [0.0, -0.1, -0.5], [9.2, 0.7, 0.8], brass);
            for i in 0..7 { let a = (i as f32 / 6.0 - 0.5) * 2.6; d.slab(k, [a.sin() * 3.4, 0.2 + a.cos() * 3.4, -0.75], [0.34, 0.9, 0.2], if i == 3 { Dab::Glow } else { Dab::Shell }) }
            d.to([0.0, 0.3, -0.95]).turn(0.0, 0.0, 34.0).wedge(k, [0.0, 1.5, 0.0], [0.5, 3.0, 0.2], [0.3, 1.0], Dab::Black);
            // ---- on its left a mast, and at the top of that a lamp, hooded: it goes before them
            let m = s.to([-8.4, 40.0, 0.6]);
            m.rod(k, [0.6, -6.0, 0.0], [0.0, 26.0, 0.0], 0.34, Dab::JointDark);
            m.hose(k, &[[0.0, 26.0, 0.0], [0.0, 28.6, -0.6], [0.6, 29.4, -2.6], [1.2, 28.2, -4.4]], 0.32, Dab::JointDark);
            m.to([1.2, 28.0, -4.6]).lathe(k, [0.0, -2.0, 0.0], &[(2.0, 0.6), (1.5, 1.5), (0.4, 2.8), (0.0, 3.0)], 12, Dab::Shell);
            m.hub(k, [1.2, 26.1, -4.6], [0.0, 1.0, 0.0], 1.4, 1.2, 10, Dab::Glow, Dab::Glow);
            m.cable(k, &[[0.4, -4.0, 0.5], [0.8, 8.0, 0.7], [0.3, 20.0, 0.4], [0.3, 27.0, -0.4]], 0.16, 0);
            // (what it has round its neck, if it had one: a whistle on a cord)
            // ---- the shoulders: a beam across the back of the board, and a neck of bent pipe
            let y = k.s.arm_at(1.0).joint;
            let x = k.s.arm_at(1.0).x;
            k.block(Vec3::new(0.0, y, 5.0 * u), Vec3::new(2.0 * x - 1.6 * u, 1.9 * u, 1.9 * u), Quat::IDENTITY, 0.3 * u, IRON, W_ONE(B::Chest));
            for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                k.rod(Vec3::new(side * (x - 1.2 * u), y, 5.0 * u), Vec3::new(side * (x - 0.6 * u), y, 0.0), 0.8 * u, Dab::JointDark, W_ONE(B::Chest));
                if k.bare[1 + i] { k.socket(Vec3::new(side * (x - 0.4 * u), y, 0.0), Vec3::X * side, 0.9 * u, W_ONE(B::Chest)); }
            }
            let top = Vec3::new(0.0, k.s.chin, 0.4 * u);
            k.hose(&[Vec3::new(0.0, y - 1.0 * u, 5.4 * u), Vec3::new(0.0, y + 2.4 * u, 5.0 * u), Vec3::new(0.0, k.s.chin - 1.6 * u, 2.4 * u), top], 0.85 * u, Dab::Rubber, &|t| blend(W_ONE(B::Chest), W_ONE(B::Neck), t));
        }
        Seat::ArmL | Seat::ArmR => {
            // two arms that reach the floor. They walk with it where it is steep, and undo whatever has to be undone
            let [sh, el, wr, _] = arm_at(k);
            let a = k.arm();
            let q = k.k;
            let (l1, l2) = ((a.shoulder.y - a.elbow.y) / q, (a.elbow.y - a.wrist.y) / q);
            k.knuckle(sh.o, Vec3::X, 1.1 * q, 2.2 * q, sh.w);
            sh.block(k, [0.0, -l1 * 0.5, 0.0], [1.0, l1 - 1.8, 1.7], 0.24, IRON);
            sh.rod(k, [0.75, -1.0, 0.0], [0.75, -l1 + 0.8, 0.0], 0.24, Dab::Joint);
            k.knuckle(el.o, Vec3::X, 0.95 * q, 2.0 * q, el.w);
            el.cone(k, [0.0, -0.7, 0.0], [0.0, -l2 * 0.5, 0.0], 0.62, 0.42, 8, bone, bone);
            el.cone(k, [0.0, -l2 * 0.5, 0.0], [0.0, -l2 + 0.6, 0.0], 0.42, 0.56, 8, bone, bone);
            el.hub(k, [0.0, -l2 + 1.4, 0.0], [0.0, 1.0, 0.0], 0.86, 1.1, 8, Dab::Shell, Dab::Shell);
            k.hub(wr.o, Vec3::Y, 0.55 * q, 1.0 * q, 8, Dab::Joint, Dab::JointDark, wr.w);
            // (gloves: white once, buttoned at the wrist, as is proper)
            fist(k, 1.05, Dab::Shell, None);
        }
        _ => misc::stock(k),
    }
}
#[allow(non_snake_case)]
fn W_ONE(b: B) -> crate::body::mesh::W {
    crate::body::mesh::W::one(b)
}
pub fn barrow_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    if seat.leg() { return misc::stock_paint(c, q, seat) }
    let t = q.t;
    let body = |_: Part, _: Pt| -> Ink { enamel(t.shell) };
    coat(c, q, seat, Stuff::Metal, (if black(q.l) { 0x5A1512 } else { 0x8A2A20 }, Stuff::Cloth), &body, &no_pics, &no_cloth);
}
/// A grille, and behind it a lamp that goes up and down with what it says.
pub fn barrow_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x17120F);
    for y in 0..FACE {
        for x in 0..FACE {
            let (px, py) = (x as f32 + 0.5 - 26.0 - 6.0 * l.gaze[0], y as f32 + 0.5 - 27.0 + 5.0 * l.gaze[1]);
            let r = 11.0 + 9.0 * l.open + 3.0 * l.fear - 4.0 * l.pain;
            let d = (px / (1.5 * r)).hypot(py / r);
            let lid = ((l.lid[0] + l.lid[1]) * 0.5).clamp(0.0, 1.2);
            let v = (1.0 - d * d).max(0.0) * l.power * (0.35 + 0.65 * l.open + 0.25 * lid) * if py.abs() / r > lid + 0.15 { 0.25 } else { 1.0 };
            if v > 0.03 { light(&mut c, x, y, Rgb::hex(if v > 0.8 { 0xFFF2CC } else { 0xFFB84E }), Rgb::hex(0x17120F), v.min(1.0)) }
            // (gauze: every fourth thread)
            if x % 4 == 0 || y % 4 == 0 { let q = c.rgb(x, y); c.set(x, y, q.scale(0.45)) }
        }
    }
    c
}

// ================================================================ Fetch

pub static HOUND: Mould = Mould {
    torso: &[[0.0, 2.2, 2.2, 2.0], [1.6, 3.2, 4.4, 2.8], [5.0, 3.5, 5.6, 3.0], [9.0, 2.9, 4.4, 2.7], [11.6, 1.9, 2.4, 2.0], [14.0, 1.7, 1.8, 1.8], [16.0, 2.4, 2.4, 2.6], [18.4, 2.8, 2.6, 3.1], [20.0, 2.0, 1.6, 2.3]],
    arm: &[[0.0, 1.3, 1.6], [4.0, 1.1, 1.4], [9.5, 0.8, 1.0], [13.0, 0.9, 1.1], [18.0, 0.7, 0.8], [20.0, 0.65, 0.7]],
    leg: &[[0.0, 1.5, 2.4, 2.6, 2.9], [5.0, 1.3, 2.0, 2.3, 2.9], [12.5, 0.9, 1.2, 1.2, 2.9], [18.0, 0.75, 0.9, 1.0, 2.9], [26.0, 0.65, 0.7, 0.7, 2.9]],
    head: [6.6, 8.6, 13.0], shoulder: 39.0, hip: 23.0, crotch: 21.4, knee: 14.2, ankle: 6.6, joint: 2.0, elbow: 11.6, wrist: 20.4, hand: 3.4, reach: 4.1, foot: [5.0, 2.8], neck: 1.7,
};
pub fn fetch(k: &mut Kit) {
    let (brass, bone) = (bright(k), bone(k));
    match k.seat {
        Seat::Head => {
            // a wedge of plate, two slits; and before it, on a screw, a clamp as long as a hand, padded with felt. It fits one wrist
            let u = misc::unit(k, 8.6);
            let h = At::new(Vec3::new(0.0, k.s.chin, 0.3 * u), u, 1.0, B::Head);
            misc::gimbal(k, 1.3 * u, Dab::JointDark);
            h.hull(k, [0.0, 0.0, 0.0], &[[8.2, 1.0, 1.6, 0.0, 0.8], [7.2, 2.3, 3.2, 0.0, 0.2], [4.4, 2.8, 4.0, 0.0, -0.2], [2.2, 2.3, 3.4, 0.0, -0.4], [1.2, 1.6, 2.4, 0.0, -0.4]], 0.44, Dab::Shell);
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                // (ears: two funnels, pinned back)
                s.to([1.9, 7.6, 1.6]).turn(-48.0, 14.0, 10.0).lathe(k, [0.0, 0.0, 0.0], &[(3.6, 1.15), (3.4, 1.05), (1.4, 0.50), (0.0, 0.40)], 10, brass);
                pane(k, s.p([2.55, 5.7, -2.35]), ry(-52.0 * m) * rx(6.0), 2.7 * u, 1.05 * u, if m < 0.0 { [2.0, 14.0, 22.0, 9.0] } else { [28.0, 14.0, 22.0, 9.0] });
                s.bolts(k, [2.72, 3.4, 2.2], [2.72, 3.4, -1.8], 3, [1.0, 0.0, 0.0], 0.28, Dab::Joint);
            }
            // the screw, with a bar to turn it by, and a spindle
            h.hub(k, [0.0, 6.6, -4.6], [0.0, 0.0, 1.0], 0.72, 3.0, 8, Dab::Joint, brass);
            h.rod(k, [-1.7, 7.9, -4.4], [1.7, 7.9, -4.4], 0.24, Dab::Joint);
            h.rod(k, [0.0, 6.6, -4.4], [0.0, 8.3, -4.4], 0.30, Dab::Joint);
            for (y, up) in [(5.2f32, 1.0f32), (2.4, -1.0)] {
                h.hull(k, [0.0, y, -6.4], &[[0.7, 1.4, 3.0, 0.0, 0.2], [0.0, 1.75, 3.4, 0.0, 0.0], [-0.7, 1.4, 3.0, 0.0, 0.2]], 0.4, Dab::ShellDark);
                h.block(k, [0.0, y - 0.95 * up, -6.7], [2.7, 0.62, 5.0], 0.24, Dab::Own);
                // (hollowed out across, where a wrist goes)
                h.hub(k, [0.0, y - 1.32 * up, -7.0], [1.0, 0.0, 0.0], 0.62, 2.5, 8, Dab::SecondDark, Dab::SecondDark);
                for x in [-1.0f32, 1.0] { h.bolt(k, [x, y + 0.1, -9.6], [0.0, 0.0, -1.0], 0.26, Dab::Joint) }
            }
            for m in [-1.0f32, 1.0] { ram(k, h.flip(m).p([1.9, 6.0, -3.0]), h.flip(m).p([1.5, 2.3, -5.4]), 0.30 * u, Dab::JointDark, h.w, h.w) }
        }
        Seat::Torso => {
            let u = k.k;
            let y0 = k.s.shoulder - 39.0 * u;
            let v = |x: f32, y: f32, z: f32| Vec3::new(x * u, y0 + y * u, z * u);
            let (ch, pe) = (W_ONE(B::Chest), W_ONE(B::Pelvis));
            let mid = |t: f32| crate::body::mesh::W::mix(B::Chest, B::Pelvis, t * t * (3.0 - 2.0 * t));
            // ---- a long back: thirteen bones with a spur each, over the whole of it. It bends when it runs
            for i in 0..13 {
                let t = i as f32 / 12.0;
                let w = if t < 0.42 { ch } else if t > 0.66 { pe } else { mid((t - 0.42) / 0.24) };
                let p = v(0.0, 39.4 - 21.0 * t, 2.5 - 1.1 * (t * 3.14).sin() + 0.6 * t);
                k.block(p, Vec3::new(1.5, 1.35, 1.5) * u, Quat::IDENTITY, 0.24 * u, bone, w);
                k.wedge(p + Vec3::new(0.0, 0.0, 1.35) * u, Vec3::new(0.42, 0.8, 1.5) * u, Quat::IDENTITY, glam::Vec2::new(0.6, 0.4), bone, w);
            }
            // ---- ribs of band iron round a barrel in which a spring lies wound. One can see how much of it is left
            k.hub(v(0.0, 33.0, -0.9), Vec3::Y, 2.1 * u, 7.0 * u, 12, brass, Dab::JointDark, ch);
            for i in 0..5 { k.hub(v(0.0, 30.4 + 1.3 * i as f32, -0.9), Vec3::Y, 2.2 * u, 0.36 * u, 12, Dab::JointDark, Dab::JointDark, ch); }
            let c = At { o: v(0.0, 0.0, 0.0), u, m: 1.0, q: Quat::IDENTITY, w: ch };
            for (i, (y, wide, deep)) in [(37.4f32, 3.0f32, 3.8f32), (35.2, 3.6, 5.0), (33.0, 3.8, 5.5), (30.8, 3.5, 5.0), (28.8, 2.9, 3.9)].into_iter().enumerate() {
                if !there(k, 20 + i as i64, 0.6) { continue }
                for m in [-1.0f32, 1.0] { c.flip(m).strap(k, &[[0.6, y + 0.9, 2.6], [wide * 0.85, y + 0.7, 1.9], [wide, y + 0.1, -0.6], [wide * 0.76, y - 0.5, -deep * 0.8], [0.5, y - 0.9, -deep]], [0.0, 1.0, 0.0], 0.85, Dab::Shell) }
            }
            c.hull(k, [0.0, 33.2, -5.3], &[[4.4, 0.5, 0.4, 0.0, 0.6], [2.6, 1.0, 0.7, 0.0, 0.0], [-2.6, 0.9, 0.6, 0.0, 0.0], [-4.6, 0.4, 0.3, 0.0, 0.5]], 0.4, Dab::Shell);
            // ---- the loins are rods and rubber, and there is nothing in between; then the hips
            for x in [-1.1f32, 0.0, 1.1] { k.hose(&[v(x, 28.4, 0.6), v(x * 1.2, 25.6, 1.1), v(x, 22.8, 1.0)], 0.42 * u, Dab::Rubber, &|t| mid(t)); }
            let p = At { o: v(0.0, 0.0, 0.0), u, m: 1.0, q: Quat::IDENTITY, w: pe };
            p.hull(k, [0.0, 20.6, 0.6], &[[2.6, 1.4, 1.5, 0.0, 0.0], [1.2, 2.5, 2.4, 0.0, 0.0], [-1.6, 2.5, 2.6, 0.0, 0.2], [-3.2, 1.4, 1.5, 0.0, 0.5]], 0.42, Dab::Shell);
            for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                let (a, l) = (k.s.arm_at(side), k.s.leg_at(side));
                k.boss(v(side * 2.9, 37.0, -0.2), Vec3::X * side, 4.6 * u, 3.6 * u, 0.7 * u, 0.3 * u, Dab::Second, ch);
                if k.bare[1 + i] { k.socket(Vec3::new(side * 3.4 * u, a.joint, 0.0), Vec3::X * side, 1.0 * u, ch); }
                if k.bare[3 + i] { k.socket(Vec3::new(side * 2.6 * u, l.hip, 0.2 * u), Vec3::X * side, 1.0 * u, pe); }
            }
            // ---- a tail: seven bones and a red lamp, low
            // (it stands there with its back level: what is down here is behind it there, and what is before is below)
            for i in 0..7 { let t = i as f32; k.block(v(0.0, 17.4 - 1.45 * t + 0.05 * t * t, 1.9 - 0.10 * t - 0.13 * t * t), Vec3::new(0.95 - 0.09 * t, 1.25, 0.95 - 0.09 * t) * u, rx(8.0 + 7.0 * t), 0.14 * u, bone, pe); }
            k.hub(v(0.0, 9.6, -4.7), Vec3::Y, 0.42 * u, 0.7 * u, 8, Dab::Glow, Dab::JointDark, pe);
            // ---- the neck; and a collar, with a bell at the throat that has no clapper. Whoever hears it has only thought of it
            let (low, top) = (v(0.0, 38.4, 0.2), Vec3::new(0.0, k.s.chin + 0.2 * u, 0.4 * u));
            let w = misc::nape(B::Chest, low.y - 1.0 * u, low.y + 2.4 * u);
            k.bellows(top, low, 1.25 * u, 0.24 * u, 6, &|t| w(top.y + (low.y - top.y) * t));
            for x in [-1.0f32, 1.0] { k.rod(low + Vec3::X * x * 1.3 * u, top + Vec3::X * x * 1.0 * u, 0.22 * u, Dab::Joint, W_ONE(B::Neck)); }
            let n = v(0.0, 40.4, 0.3);
            hoop(k, n, Vec3::new(0.0, 1.0, -0.12), 2.3 * u, 0.40 * u, 1.2 * u, 14, Dab::Second, W_ONE(B::Neck));
            let b = At { o: n + Vec3::new(0.0, -0.4, -2.7) * u, u, m: 1.0, q: Quat::IDENTITY, w: W_ONE(B::Neck) };
            b.eye(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.5, 0.16, 7, Dab::Joint);
            b.lathe(k, [0.0, -2.9, 0.0], &[(2.5, 0.3), (2.3, 0.8), (1.6, 1.0), (0.5, 1.35), (0.0, 1.75), (0.1, 1.5), (0.8, 1.05)], 12, brass);
        }
        Seat::ArmL | Seat::ArmR => {
            let a = k.arm();
            let (u, side, no) = (k.k, k.side(), Quat::IDENTITY);
            let [_, up, fo, ha, fi, _] = a.upper;
            let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
            k.lathe(a.shoulder + d(side * 0.2, 0.0, 0.0), rz(-90.0 * side), &[(0.8 * u, 1.0 * u), (0.5 * u, 1.7 * u), (-0.5 * u, 1.8 * u)], 10, Dab::Shell, W_ONE(up));
            let (p, q) = (a.shoulder - d(0.0, 1.2, 0.0), a.elbow + d(0.0, 0.6, 0.0));
            k.piston(p, q, 0.50 * u, W_ONE(up), W_ONE(up));
            k.wedge(a.shoulder.lerp(a.elbow, 0.5) + d(side * 1.0, 0.0, 0.2), Vec3::new(0.30 * u, (p.y - q.y) * 0.94, 1.9 * u), no, glam::Vec2::new(1.0, 0.6), Dab::Shell, W_ONE(up));
            k.knuckle(a.elbow, Vec3::X, 0.80 * u, 1.8 * u, W_ONE(fo));
            k.wedge(a.elbow + d(0.0, 0.2, 1.2), d(0.5, 1.6, 1.3), rx(-30.0), glam::Vec2::new(1.0, 0.4), Dab::ShellDark, W_ONE(fo));
            let long = (a.elbow.y - a.wrist.y) / u;
            k.cone(a.elbow - d(0.0, 0.5, 0.0), a.wrist, 0.46 * u, 0.32 * u, 8, bone, bone, W_ONE(fo));
            k.rod(a.elbow + d(0.0, -0.6, 0.7), a.wrist + d(0.0, 0.4, 0.5), 0.15 * u, Dab::Joint, W_ONE(fo));
            k.hub(a.elbow - d(0.0, long * 0.62, 0.0), Vec3::Y, 0.60 * u, 0.7 * u, 8, brass, brass, W_ONE(fo));
            k.hub(a.wrist, Vec3::X, 0.58 * u, 1.4 * u, 8, Dab::Rubber, Dab::JointDark, W_ONE(ha));
            // (a hand hangs down with its palm to the other one; on four legs it is bent back, and that is the sole: so it is drawn as it hangs)
            let q = Quat::from_mat3(&glam::Mat3::from_cols(Vec3::Z * side, Vec3::X * side, Vec3::Y));
            claws(k, a.wrist - Vec3::X * side * 2.5 * u, q, 2.5 * u, W_ONE(ha), W_ONE(fi));
        }
        _ => {
            let l = k.leg();
            let (u, side, no) = (k.k, k.side(), Quat::IDENTITY);
            let [th, sh, ft, to] = l.bones;
            let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
            let at = |r: f32, p: Vec3| Vec3::new(k.s.leg(side, r).cx, p.y, 0.0);
            let (hip, knee, hock) = (at(1.0, l.hip), at(12.5, l.knee), at(24.0, l.ankle));
            k.lathe(hip + d(side * 0.3, 0.0, 0.0), rz(-90.0 * side), &[(0.8 * u, 1.2 * u), (0.5 * u, 2.2 * u), (-0.5 * u, 2.3 * u)], 10, Dab::Shell, W_ONE(th));
            let long = (hip.y - knee.y) / u;
            k.hull(knee, no, &[[long * 0.94, 0.7, 1.9, side * 0.1, 0.2], [long * 0.60, 0.95, 1.9, side * 0.2, 0.1], [long * 0.20, 0.7, 1.1, side * 0.1, 0.0], [0.4, 0.5, 0.7, 0.0, 0.0]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.40, Dab::Shell, &|_| W_ONE(th));
            k.knuckle(knee, Vec3::X, 0.76 * u, 1.7 * u, W_ONE(sh));
            k.cone(knee - d(0.0, 0.5, 0.0), hock, 0.48 * u, 0.34 * u, 8, bone, bone, W_ONE(sh));
            k.rod(knee + d(0.0, 0.1, 1.1), hock + d(0.0, 0.4, 0.8), 0.17 * u, Dab::Joint, W_ONE(sh));
            k.hub(hock, Vec3::X, 0.66 * u, 1.4 * u, 10, Dab::Rubber, Dab::JointDark, W_ONE(ft));
            k.wedge(hock + d(0.0, 0.2, 0.9), d(0.5, 1.2, 1.1), rx(24.0), glam::Vec2::new(1.0, 0.4), Dab::ShellDark, W_ONE(ft));
            let sole = Vec3::new(k.s.leg(side, 26.0).cx, l.sole, 0.0);
            k.cone(hock, sole + d(0.0, 2.2, 0.0), 0.40 * u, 0.50 * u, 8, bone, bone, W_ONE(ft));
            claws(k, sole, Quat::IDENTITY, 2.8 * u, W_ONE(ft), W_ONE(to));
        }
    }
}
/// A foot of it: a pad of rubber, so that nobody hears it, and three steel nails, so that they do.
fn claws(k: &mut Kit, c: Vec3, q: Quat, high: f32, w: crate::body::mesh::W, toes: crate::body::mesh::W) {
    let u = k.k;
    let d = |x: f32, y: f32, z: f32| q * Vec3::new(x, y, z) * u;
    k.hull(c, q, &[[high / u - 0.2, 0.6, 0.7, 0.0, 0.1], [1.3, 1.05, 1.3, 0.0, -0.3], [0.45, 1.15, 1.6, 0.0, -0.5]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.36, Dab::Shell, &|_| w);
    k.hull(c, q, &[[0.45, 1.2, 1.6, 0.0, -0.5], [0.0, 1.1, 1.5, 0.0, -0.5]].map(|q: [f32; 5]| q.map(|n| n * u)), 0.36, Dab::Rubber, &|_| w);
    for x in [-0.8f32, 0.0, 0.8] { let z = -2.1 + x.abs() * 0.3; k.block(c + d(x, 0.62, z), Vec3::new(0.52, 1.0, 1.3) * u, q * rx(8.0), 0.14 * u, Dab::ShellDark, toes); k.wedge(c + d(x, 0.36, z - 1.0), Vec3::new(0.24, 1.2, 0.28) * u, q * rx(60.0), glam::Vec2::new(0.2, 0.2), Dab::Joint, toes); }
}
pub fn fetch_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let body = |_: Part, p: Pt| -> Ink { if patch(seed, p.g, p.y, 6.0, 0.2) { Ink { c: t.shell.scale(0.72), ..enamel(t.shell) } } else { enamel(t.shell) } };
    coat(c, q, seat, Stuff::Metal, (if black(q.l) { 0x3A3A38 } else { 0x6B675C }, Stuff::Cloth), &body, &no_pics, &no_cloth);
}
/// Two slits, that are not for looking friendly with. They are never wide; what it feels is in how narrow they are.
pub fn fetch_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x120E0D);
    for i in 0..2usize {
        let cx = if i == 0 { 13.0f32 } else { 39.0 };
        for y in 13..25 {
            for x in (cx as i32 - 11)..(cx as i32 + 11) {
                let (px, py) = ((x as f32 + 0.5 - cx) / 10.5, (y as f32 + 0.5 - 18.5) / 4.4);
                let lid = l.lid[i].min(1.2) * (0.62 + 0.25 * l.fear - 0.22 * l.slant[i].max(0.0));
                let d = (px * px + (py / lid.max(0.05)).powi(2)).sqrt();
                if d < 1.0 { let near = (px - l.gaze[0] * 0.6).abs() < 0.24; light(&mut c, x, y, Rgb::hex(if near { 0xFFF6DC } else { 0xFF8A2E }), Rgb::hex(0x2A1408), l.power * if near { 1.0 } else { 0.72 }) }
            }
        }
    }
    c
}

// ================================================================ the Notary

/// An old man, and bent; what his back carries he carries before him as well.
pub static STOOL: Mould = Mould {
    torso: &[
        [0.0, 4.20, 2.60, 2.60], [1.0, 5.20, 3.60, 2.90], [5.0, 5.40, 4.40, 2.90], [9.0, 5.20, 4.40, 2.80], [11.4, 4.40, 3.20, 2.60], [13.0, 3.80, 2.50, 2.50], [15.0, 4.10, 2.60, 2.80], [18.0, 3.90, 2.40, 2.70], [20.0, 3.10, 2.00, 2.20],
    ],
    arm: &[[0.0, 1.45, 1.55], [3.0, 1.42, 1.52], [8.6, 1.22, 1.32], [10.4, 1.12, 1.20], [13.0, 1.20, 1.30], [18.6, 0.98, 1.06], [20.0, 0.86, 0.92]],
    leg: &[
        [0.0, 1.55, 1.70, 1.80, 1.95], [2.5, 1.60, 1.75, 1.85, 1.95], [11.0, 1.30, 1.40, 1.36, 1.95], [12.5, 1.24, 1.30, 1.26, 1.95], [16.0, 1.28, 1.26, 1.48, 1.95], [20.0, 1.16, 1.16, 1.30, 1.95], [24.0, 1.04, 1.06, 1.12, 1.95], [26.0, 0.92, 0.92, 0.96, 1.95],
    ],
    head: [9.0, 11.4, 10.0], shoulder: 40.8, hip: 23.6, crotch: 22.4, knee: 12.6, ankle: 2.6, joint: 2.10, elbow: 11.4, wrist: 19.8, hand: 5.2, reach: 7.00, foot: [7.8, 3.3], neck: 1.20,
};
pub fn notary(k: &mut Kit) {
    // (what is bright on him is brass in either house; paper, starch and china are what is written on)
    let (brass, bone, paper) = (Dab::Joint, bone(k), Dab::Trim);
    match k.seat {
        Seat::Head => {
            // a block of box-wood, as wigs are kept on; and before it, on two hooks, whichever face he has on
            let h = head_at(k);
            neck_end(k, 2.2);
            h.hull(k, [0.0, 0.0, 0.0], &[[13.0, 1.8, 2.4, 0.0, 1.6], [12.0, 3.8, 4.6, 0.0, 1.2], [8.6, 4.8, 5.4, 0.0, 0.8], [4.6, 4.4, 4.9, 0.0, 0.2], [1.2, 3.2, 3.4, 0.0, -0.4], [0.2, 2.5, 2.7, 0.0, -0.3]], 0.38, Dab::Own);
            // (what is left of his hair: wire, over the ears; and in one of them a pen)
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                for i in 0..5 { let y = 8.6 - 1.0 * i as f32; s.hose(k, &[[4.7, y + 0.6, 0.6], [6.0, y + 0.4, 1.6 + 0.2 * i as f32], [5.9, y - 0.9, 3.0]], 0.24, paper) }
                s.rod(k, [4.9, 9.6, -5.0], [4.9, 9.2, -1.0], 0.22, brass);
                s.hub(k, [5.0, 6.4, -0.4], [1.0, 0.0, 0.0], 1.2, 0.6, 8, Dab::ShellDark, Dab::Black);
            }
            h.cone(k, [5.5, 8.9, 4.6], [5.4, 8.2, -4.4], 0.10, 0.34, 6, paper, Dab::Black);
            let f = h.to([0.0, 6.1, -6.0]);
            f.hull(k, [0.0, 0.0, 0.0], &[[5.7, 3.4, 0.45, 0.0, 0.5], [4.4, 4.8, 0.6, 0.0, 0.0], [-2.8, 4.8, 0.6, 0.0, 0.0], [-5.0, 3.2, 0.5, 0.0, 0.2]], 0.34, paper);
            pane(k, f.p([0.0, -0.2, -0.64]), f.q, 9.0 * h.u, 9.3 * h.u, [1.0, 2.0, 50.0, 49.0]);
            // a high collar, and a tie that he has tied himself for sixty years
            h.hub(k, [0.0, -0.3, 0.0], [0.0, 1.0, 0.0], 3.2, 1.8, 12, paper, Dab::Black);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.0);
            if shell::open(&k.l) { trunk_bones(k, Works::Scrap) }
            sockets(k, 1.5, 2.2);
            stalk(k, [10.6, 13.6], 1.8, 4, Some([-2.4, -0.8, 0.6]));
            // ---- the desk. Drawers below, pigeon-holes above, and a flap before them that comes down when somebody has something to say
            c.block(k, [0.0, -4.9, -1.2], [11.6, 9.8, 6.4], 0.34, Dab::Second);
            c.block(k, [0.0, 0.1, -1.0], [12.4, 0.8, 7.2], 0.20, Dab::SecondDark);
            c.block(k, [0.0, -9.9, -1.2], [12.2, 0.9, 7.0], 0.20, Dab::SecondDark);
            for r in 0..3 { for m in [-1.0f32, 1.0] { let s = c.flip(m); let out = if r == 1 && m > 0.0 { 1.1 } else { 0.0 }; s.block(k, [2.75, -5.9 - 1.45 * r as f32, -4.55 - out], [5.0, 1.22, 0.5 + out], 0.10, Dab::Second); s.hub(k, [2.75, -5.9 - 1.45 * r as f32, -4.95 - out], [0.0, 0.0, 1.0], 0.30, 0.5, 6, brass, brass) } }
            // (the flap: it slopes, there is green cloth on it, a sheet with two under it, and a line that goes on to the edge)
            let f = c.to([0.0, -4.3, -4.5]).turn(-62.0, 0.0, 0.0);
            f.block(k, [0.0, 2.3, 0.0], [11.0, 4.9, 0.5], 0.14, Dab::Second);
            f.slab(k, [0.0, 2.3, 0.30], [9.6, 4.1, 0.10], Dab::Own);
            for i in 0..3 { f.to([-1.0 + 0.3 * i as f32, 2.3 + 0.2 * i as f32, 0.40 + 0.05 * i as f32]).turn(0.0, 0.0, 6.0 - 5.0 * i as f32).slab(k, [0.0, 0.0, 0.0], [4.6, 3.3, 0.05], paper) }
            for i in 0..5 { f.slab(k, [-1.0, 3.4 - 0.45 * i as f32, 0.57], [3.4 - 0.5 * (i % 3) as f32, 0.12, 0.04], Dab::Black) }
            for m in [-1.0f32, 1.0] { let s = c.flip(m); s.chain(k, &[[5.4, -1.2, -4.2], [5.5, -2.4, -7.4]], 0.6, brass) }
            // pigeon-holes, with what has not been sent
            c.block(k, [0.0, -2.0, -4.46], [10.6, 3.4, 0.20], 0.05, Dab::Black);
            for i in 0..6 { c.slab(k, [-4.4 + 1.76 * i as f32, -2.0, -4.5], [0.22, 3.4, 0.5], Dab::SecondDark) }
            for i in 0..11 { let h = hash01(k.l.seed as u64 ^ 0x1E77, &[i]); c.slab(k, [-4.6 + 0.88 * i as f32 + 0.2 * h, -2.4 + 0.3 * h, -4.60 - 0.15 * h], [0.22, 2.2 + 0.5 * h, 0.4], if h < 0.2 { Dab::Rust } else { paper }) }
            // an ink-well, a stamp and its cushion, on the top beside his chin
            c.hub(k, [4.4, 1.1, -3.0], [0.0, 1.0, 0.0], 0.85, 1.4, 8, Dab::Glass, Dab::Black);
            c.hub(k, [4.4, 1.9, -3.0], [0.0, 1.0, 0.0], 0.5, 0.4, 8, brass, brass);
            c.lathe(k, [-4.4, 0.5, -3.0], &[(2.4, 0.4), (2.1, 0.62), (1.6, 0.36), (0.6, 0.40), (0.4, 0.80), (0.0, 0.80)], 8, Dab::Own);
            // ---- a coat with the desk let into it; below that it is buttoned, down to the knee, and behind it has tails
            c.hull(k, [0.0, -4.8, 2.6], &[[5.4, 3.4, 1.4, 0.0, 0.2], [3.4, 5.6, 1.8, 0.0, 0.0], [-3.4, 5.2, 1.5, 0.0, 0.0], [-6.2, 4.2, 1.2, 0.0, 0.0]], 0.4, Dab::Shell);
            p.hull(k, [0.0, -1.4, 0.1], &[[2.0, 3.9, 2.6, 0.0, 0.0], [0.4, 4.3, 2.9, 0.0, 0.0], [-3.4, 4.4, 3.0, 0.0, 0.0]], 0.45, Dab::Shell);
            let f = p.on(B::FlapF).to([0.0, -3.4, -2.2]).turn(3.0, 0.0, 0.0);
            f.wedge(k, [0.0, -5.2, 0.0], [8.6, 12.4, 0.7], [1.0, 1.12], Dab::Shell);
            for i in 0..4 { f.hub(k, [0.5, -0.6 - 2.3 * i as f32, -0.45], [0.0, 0.0, 1.0], 0.34, 0.3, 6, Dab::Black, brass); }
            for m in [-1.0f32, 1.0] { let s = p.on(B::FlapB).flip(m).to([2.0, 0.6, 2.9]).turn(-5.0, 0.0, 2.0); s.wedge(k, [0.0, -6.8, 0.0], [3.9, 13.6, 0.5], [1.0, 0.72], Dab::Shell) }
            // ---- and the rack, on two bars, higher than his head: six faces, each on a hook. They look the other way
            for m in [-1.0f32, 1.0] { let s = c.flip(m); s.rod(k, [5.2, -9.0, 4.6], [5.2, 15.4, 6.6], 0.36, Dab::JointDark); s.rod(k, [5.2, 1.6, 1.4], [5.2, 1.0, 5.4], 0.32, Dab::JointDark) }
            for (r, y) in [14.6f32, 6.8, -1.0].into_iter().enumerate() {
                let z = 6.5 - 0.082 * (14.6 - y);
                c.rod(k, [-5.4, y + 0.9, z], [5.4, y + 0.9, z], 0.32, Dab::JointDark);
                for (n, x) in [-2.7f32, 2.7].into_iter().enumerate() {
                    let i = r * 2 + n;
                    // (one of them is missing: that is the one he has on)
                    if i == 1 { c.arc(k, [x, y + 0.2, z + 0.4], [1.0, 0.0, 0.0], 0.6, 0.18, 5, 0.1, 0.8, brass); continue }
                    let s = c.to([x, y - 2.8, z + 0.9]).turn(4.0, 0.0, (i as f32 * 2.7).sin() * 4.0);
                    s.rod(k, [0.0, 2.4, 0.0], [0.0, 3.7, -0.7], 0.16, brass);
                    s.hull(k, [0.0, 0.0, 0.0], &[[2.7, 1.5, 0.3, 0.0, -0.2], [2.0, 2.2, 0.5, 0.0, 0.0], [-1.4, 2.2, 0.5, 0.0, 0.0], [-2.6, 1.4, 0.3, 0.0, -0.1]], 0.36, paper);
                    let at = [6 * (i as i32 % 6), 0, 6, 7];
                    s.lay(k, [0.0, -0.1, 0.56], Vec3::X, Vec3::Y, 4.0, at);
                }
            }
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, wr, _] = arm_at(k);
            let (a, u) = (k.arm(), k.k);
            let (l1, l2) = ((a.shoulder.y - a.elbow.y) / u, (a.elbow.y - a.wrist.y) / u);
            // sleeves, a garter over the elbow, and a cuff of paper that he makes himself a new one of every morning
            sh.hull(k, [0.0, 0.0, 0.0], &[[1.3, 1.1, 1.3, 0.0, 0.0], [0.3, 1.8, 1.9, 0.1, 0.0], [-l1 * 0.6, 1.45, 1.55, 0.0, 0.0], [-l1 + 0.3, 1.30, 1.40, 0.0, 0.0]], 0.42, Dab::Shell);
            sh.hub(k, [0.0, -l1 * 0.72, 0.0], [0.0, 1.0, 0.0], 1.62, 0.7, 10, Dab::Rust, Dab::Rust);
            k.knuckle(el.o, Vec3::X, 1.05 * u, 2.4 * u, el.w);
            el.hull(k, [0.0, 0.0, 0.0], &[[-0.5, 1.25, 1.35, 0.0, 0.0], [-l2 * 0.5, 1.15, 1.25, 0.0, 0.0], [-l2 + 2.0, 1.05, 1.15, 0.0, 0.0]], 0.42, Dab::Shell);
            el.hub(k, [0.0, -l2 + 1.4, 0.0], [0.0, 1.0, 0.0], 1.28, 1.6, 10, paper, paper);
            k.hub(wr.o, Vec3::Y, 0.60 * u, 1.0 * u, 8, bone, bone, wr.w);
            fist(k, 0.92, bone, None);
        }
        _ => {
            let [hi, kn, an, _] = leg_at(k);
            let u = k.k;
            let (l1, l2) = ((hi.o.y - kn.o.y) / u, (kn.o.y - an.o.y) / u);
            hi.hull(k, [0.0, 0.0, 0.0], &[[0.8, 1.4, 1.5, 0.0, 0.0], [-l1 * 0.5, 1.45, 1.55, 0.0, 0.0], [-l1 + 0.2, 1.25, 1.35, 0.0, 0.0]], 0.42, Dab::ShellDark);
            k.knuckle(kn.o, Vec3::X, 1.0 * u, 2.4 * u, kn.w);
            kn.hull(k, [0.0, 0.0, 0.0], &[[-0.5, 1.25, 1.35, 0.0, 0.0], [-l2 * 0.5, 1.15, 1.30, 0.0, 0.0], [-l2 + 0.6, 1.20, 1.35, 0.0, 0.0]], 0.42, Dab::ShellDark);
            foot(k, 7.4, 3.1, 1.6, [2.0, 1.2, 2.2], Dab::Black);
        }
    }
}
pub fn notary_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let body = |_: Part, p: Pt| -> Ink { let i = Ink::new(t.shell, Stuff::Cloth); if (p.g + p.y) % 2 == 0 { Ink { c: t.shell.scale(0.94), ..i } } else { i } };
    // (six faces, side by side: each has eyes that are shut, and a mouth. No two are the same)
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat != Seat::Torso || y >= 14 || x >= 72 { return None }
        let (n, px) = (x / 12, x % 12);
        let h = |k: i64| hash01(seed ^ 0xFACE5, &[n as i64, k]);
        let skin = Rgb::hex([0xD9D3CB, 0xCDB79E, 0xE2D8CC, 0xB98F70, 0xD4C2B0, 0xE6DED6][n as usize % 6]);
        let ink = Rgb::hex(0x2A2220);
        let lid = 5 + (h(1) * 2.0) as i32;
        let eye = (2..=4).contains(&px) || (7..=9).contains(&px);
        let mouth = 10 + (h(2) * 2.0) as i32;
        let col = if eye && y == lid { ink } else if eye && y == lid - 1 { skin.scale(0.80) } else if y == mouth && (4..=7).contains(&px) { Rgb::hex(0x7A3A34) } else if y == mouth + if h(3) < 0.5 { 1 } else { -1 } && (px == 3 || px == 8) { Rgb::hex(0x9A6A5E) } else if (px == 5 || px == 6) && y == lid + 2 { skin.scale(0.88) } else if y == lid - 3 && eye { Rgb::hex([0x3A2A20, 0x8A6A3A, 0x6E2A1C, 0x1E1B1A, 0x9A9488, 0x5A3A2A][n as usize % 6]) } else { skin };
        Some(Ink::new(col, Stuff::Porcelain))
    };
    coat(c, q, seat, Stuff::Cloth, (if seat == Seat::Head { 0x9A7A4E } else { 0x2C4A38 }, if seat == Seat::Head { Stuff::Timber } else { Stuff::Cloth }), &body, &pics, &no_cloth);
}
/// The one he has when he has no other on: paper, and on it, in a small sloping hand, everything he has ever taken down; out of the lines one can make out two eyes and a mouth. When he speaks a line is added.
pub fn notary_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let paper = Rgb::hex(0xDDD2B8);
    let mut c = Canvas::filled(FACE, FACE, paper);
    let ink = Rgb::hex(0x2E2A38);
    let told = 38 + (l.open * 9.0) as i32;
    for y in 0..FACE {
        let line = y / 3;
        for x in 0..FACE {
            let h = m.h((x / 2 + line * 40) as i64, 0x1A9E);
            let word = m.h((x / 7 + line * 11) as i64, 0x1A9F);
            // (where eyes are, and a mouth, he has written closer, and pressed harder)
            let eye = (0..2).map(|i| { let cx = if i == 0 { 14.5f32 } else { 37.5 }; let (px, py) = (x as f32 + 0.5 - cx - l.gaze[0] * 1.5, y as f32 + 0.5 - 23.0 + l.gaze[1] * 1.5); let lid = l.lid[i].clamp(0.08, 1.2) * (1.0 - 0.3 * l.slant[i].max(0.0)); 1.0 - visage::oval(px, py, 7.6, 6.4 * lid, 2.2) }).fold(-1.0f32, f32::max);
            let py = y as f32 + 0.5 - 40.5 + l.smile * 2.2 * ((x as f32 - 26.0) / 11.0).powi(2);
            let mouth = 1.0 - ((x as f32 + 0.5 - 26.0) / 11.0).hypot(py / (1.2 + 3.6 * l.open));
            let dark = eye.max(mouth);
            let wrote = y % 3 == 1 && word > 0.22 && h > 0.30 && y < told.max(48);
            if dark > 0.0 { if y % 3 != 2 || h > 0.35 { c.set(x, y, paper.mix(ink, if dark > 0.55 { 0.96 } else { 0.80 })) } } else if wrote { c.set(x, y, paper.mix(ink, 0.42)) }
        }
    }
    // (in the middle of what he has for eyes something is alight, like a pen that has just been wiped)
    for i in 0..2 { let cx = if i == 0 { 14.5f32 } else { 37.5 }; for y in 18..29 { for x in (cx as i32 - 5)..(cx as i32 + 5) { let d = (x as f32 + 0.5 - cx - l.gaze[0] * 3.0).hypot(y as f32 + 0.5 - 23.0 + l.gaze[1] * 2.6); if d < 1.9 && l.lid[i] > 0.25 { light(&mut c, x, y, Rgb::hex(0xF6E7C0), Rgb::hex(0x3A3430), l.power) } } } }
    let _ = GLOW;
    visage::wear(&mut c, m, st, false);
    c
}
/// He takes a face off the rack and puts it on: the one of whoever is asked after. It is porcelain, and does not sit quite straight; the eyes are holes, and what looks out of them is his.
pub fn in_their_place(m: &Mask, st: &FaceState, face: &Canvas, skin: Rgb) -> Canvas {
    let l = look(m, st);
    let mut c = Canvas::filled(FACE, FACE, skin);
    for y in 0..FACE { for x in 0..FACE { let q = face.get(x, y); let q = if q[3] < 40 { skin } else { Rgb(q[0], q[1], q[2]) }; let g = ((q.0 as u32 * 3 + q.1 as u32 * 5 + q.2 as u32) / 9) as u8; c.set(x, y, q.mix(Rgb(g, g, g), 0.30)) } }
    for i in 0..2 {
        let cx = if i == 0 { 14.0f32 } else { 38.0 };
        for y in 14..36 { for x in (cx as i32 - 9)..(cx as i32 + 9) {
            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - 25.0);
            let d = visage::oval(px, py, 5.4, 5.8, 2.2);
            if d < 1.0 { c.set(x, y, Rgb::hex(0x0E0C0C)); if (px - l.gaze[0] * 2.0).hypot(py + l.gaze[1] * 2.0) < 1.8 && l.lid[i] > 0.25 { light(&mut c, x, y, Rgb::hex(0xF6E7C0), Rgb::hex(0x201C1A), l.power) } } else if d < 1.2 { c.set(x, y, Rgb::hex(0x57504A)) }
        } }
    }
    visage::crack(&mut c, m, (44.0, 2.0), (36.0, 14.0), 960, 0.9);
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::build::{build, PersonLook, PersonMesh};
    use crate::droid::{book, code::Cast, form, Class, Droid};
    use crate::rng::Rng;
    use std::sync::Arc;

    fn somebody(id: &str) -> PersonMesh {
        let (c, m) = book::by_id(id).unwrap_or_else(|| panic!("nobody is called {id}"));
        let d = Droid::new(c, m, &mut Rng::new(11));
        let mut l = PersonLook::reference(d.model().build.person(1.0));
        l.outfit = Default::default();
        l.droid = Some(Arc::new(form::Figure::of(&d, Cast::plain(), 0.9)));
        build(&l)
    }
    /// They are in the book, at the end of their lists; and nobody comes upon one of them but in their own house: not in a shop, not on a heap, not among the spare parts.
    #[test]
    fn nobody_comes_upon_one_of_them_outside_of_their_house() {
        for c in Class::ALL {
            let (all, n) = (book::models(c), book::anywhere(c));
            assert!(all[..n].iter().all(|m| !MAKES.contains(&m.id)) && all[n..].iter().all(|m| MAKES.contains(&m.id)), "{c:?}");
            assert!(book::sold(c).all(|m| !MAKES.contains(&m.1.id)));
        }
        assert!(MAKES.iter().all(|m| book::by_id(m).is_some()));
    }
    /// In the glass is whoever it is held before, as they look at that moment: when they are afraid somebody is afraid in it. The last one stays, and goes slowly. And nobody else has any face but their own.
    #[test]
    fn in_the_glass_is_whoever_it_is_held_before() {
        let (glass, them) = (somebody("glassman"), somebody("clementine"));
        let calm = FaceState::default();
        let afraid = FaceState { lid: [1.25; 2], brow: [0.6; 2], open: 0.4, ..FaceState::default() };
        let sees = |st: &FaceState, much: f32| worn(&glass.look, &calm, &them.look, st, much).expect("it is a glass");
        let far = |a: &Canvas, b: &Canvas| (0..FACE).flat_map(|y| (0..FACE).map(move |x| (x, y))).filter(|(x, y)| a.get(*x, *y) != b.get(*x, *y)).count();
        let (a, b) = (sees(&calm, 1.0), sees(&afraid, 1.0));
        assert!(far(&a, &b) > 40, "one looks no different in it for being afraid");
        let empty = glassman_face(glass.look.mask.as_deref().expect("a head"), &calm);
        assert!(far(&a, &empty) > 400 && far(&sees(&calm, 0.35), &empty) > 100);
        assert!(worn(&them.look, &calm, &glass.look, &calm, 1.0).is_none() && worn(&somebody("notary").look, &calm, &them.look, &calm, 1.0).is_some());
    }
}
