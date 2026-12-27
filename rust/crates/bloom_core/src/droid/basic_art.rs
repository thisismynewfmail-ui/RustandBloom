//! Basic humanoids, the first ten: what each of them has that none of the others has. The catalogue is in `droid/basic.rs`,
//! their faces in `droid/basic_face.rs`, and what they are all drawn with in `droid/basic_kit.rs`.

use super::basic_kit::*;
use super::book::Badge;
use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff};
use super::Seat;
use crate::body::mesh::{W, WHITE};
use crate::body::paint::{Part, Tx};
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use glam::{Quat, Vec2, Vec3};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;

/// Green, yellow, red, blue: somebody once paid for that.
const RAINBOW: [u32; 4] = [0x4E9E48, 0xDC9A30, 0xC23A32, 0x2E6EB0];

// ---------------------------------------------------------------- a86: the clerk

pub fn a86_head(k: &mut Kit) {
    let s = Skull::of(k);
    s.case(k, &[[9.9, 4.75, 3.9, 4.4], [9.25, 5.4, 4.6, 5.0], [1.05, 5.4, 4.6, 5.0], [0.35, 4.85, 4.1, 4.5]], 0.14, 0.0, None);
    s.collar(k, 1.75, 0.55, Dab::Joint);
    let f = s.front(0.0, 4.6);
    // the tube, sunk in a darker frame, with a hood over it like a hand held up against the light
    f.pad(k, [0.0, 5.75, 9.0, 6.7], 0.42, 0.10, Dab::ShellDark);
    f.tile(k, [0.0, 5.75, 7.9, 5.6], 0.45, Dab::Black);
    tube(k, &f.go(0.0, 0.0, 0.47), [0.0, 5.75, 7.4, 5.2], 0.42, 5, [6.0, 10.0, 40.0, 30.0]);
    if !gone(k, 1, 2.2, 0.35) {
        f.slab(k, [0.0, 9.0, 9.4, 0.42], -0.1, 2.0, Dab::Shell);
        for x in [-4.5f32, 4.5] {
            f.side_wing(k, x, [9.1, 3.9], 0.42, 1.9, Dab::Shell);
        }
    }
    // under it what one could turn, once, and a name
    f.text(k, "286", -3.6, 1.55, 0.95, Dab::Black);
    for x in [1.7f32, 3.0] {
        f.knob(k, x, 1.55, 0.44, -0.05, 0.42, 8, Dab::Rubber, Dab::Black);
        f.tile(k, [x, 1.75, 0.10, 0.36], 0.44, Dab::ShellLight);
    }
    f.light(k, [4.35, 1.55, 0.42, 0.42], 0.05);
    for side in [-1.0f32, 1.0] {
        let o = s.side(side, 5.4, 5.4, 0.4);
        o.slits(k, [-side * 1.6, 0.6, 3.6, 4.6], 7, Dab::Black);
        o.text(k, &k.serial(3), side * 2.6, -3.0, 0.9, Dab::Black);
        o.corners(k, [side * 0.1, 0.0, 8.6, 7.4], 0.22, Dab::JointDark);
    }
    // the ribbon that goes down into it at the back
    let b = s.back(0.0, 5.0);
    b.well(k, [0.0, 3.0, 4.0, 1.1], 0.26, 0.20, Dab::JointDark, Dab::Black);
    for i in 0..7 {
        let x = -1.35 + 0.45 * i as f32;
        k.cable(&[b.at(x, 3.0, 0.1), b.at(x, 2.7, 0.62), b.at(x * 0.9, 1.4, 0.66), b.at(x * 0.7, 0.3, -0.5)], 0.17 * s.e, [0, 2, 3, 1, 0, 2, 1][i], &|_| HEAD);
    }
    b.slits(k, [0.0, 6.9, 7.0, 3.0], 5, Dab::Black);
    s.top(9.9, 0.4).slits(k, [0.0, 0.6, 6.4, 4.4], 5, Dab::ShellDark);
}

pub fn a86_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Box);
    }
    let (p, cut) = (Part::Torso, sq(0.15));
    let at = |k: &Kit, r: f32| k.s.torso(r).y;
    let (n0, n1) = nape(k);
    k.hub(Vec3::new(0.0, (n0 + n1) * 0.5, 0.3 * u), Y, 1.45 * u, n1 - n0, 10, Dab::Rubber, Dab::Black, W::one(B::Neck));
    casting(k, p, (0.0, 11.3), 0.34, B::Chest, ENDS, &cut);
    let (a, b) = (at(k, 11.0), at(k, 15.0));
    stalk(k, a, b, 0.0, 3.1, 0.32, 6);
    // (straight down from its rim, like something to put fruit in)
    let bowl = |q: Sec, r: f32| { let t = ((r - 14.7) / 4.0).clamp(0.0, 1.0); Sec { hw: (5.30 - 1.25 * t) * u, hf: (3.75 - 1.05 * t) * u, hb: (3.75 - 0.95 * t) * u, ch: (0.75 + 0.35 * t) * u, bu: 0.0, ..q } };
    casting(k, p, (14.7, 18.7), 0.16, B::Pelvis, ENDS2, &bowl);
    sockets(k, 1.3, 1.25, 1.5);
    if k.clad.chest {
        return;
    }
    let q = cut(k.s.torso(5.65), 0.0);
    let f = Spot::on(&q, Side::Front, 0.0, B::Chest, u);
    f.text(k, "A86", -4.75, 4.30, 1.15, Dab::Black);
    in_colour(k, 0xA32222, |k| f.pad(k, [-4.7, 2.35, 1.55, 2.35], 0.16, 0.12, Dab::ShellLight));
    f.tile(k, [-4.95, 2.35, 0.14, 2.0], 0.18, Dab::ShellDark);
    for (i, y) in [3.32f32, 1.52].into_iter().enumerate() {
        // where one put them in, and the lamp that said it had them
        f.pad(k, [1.95, y, 7.7, 1.42], 0.14, 0.10, Dab::SecondDark);
        f.tile(k, [2.05, y + 0.14, 6.7, 0.24], 0.17, Dab::Black);
        f.light(k, [-1.25, y - 0.34, 0.56, 0.42], 0.18);
        if i == 0 || !gone(k, 21, 0.8, 0.5) {
            f.slab(k, [4.9, y + 0.05, 0.5, 0.75], 0.12, 0.40, Dab::Second);
        }
    }
    f.slits(k, [0.35, -2.45, 9.6, 2.75], 6, Dab::Black);
    // a line right round it
    for (i, c) in RAINBOW.into_iter().enumerate() {
        let y = f.at(0.0, 0.56 - 0.28 * i as f32, 0.0).y;
        let q = cut(k.s.torso(row_at(k, p, y)), 0.0);
        stripe(k, &q, 0.035 * u, 0.285 * u, col(c), B::Chest);
    }
    // and a cable that belongs to something nobody has been able to find
    k.cable(&[f.at(-0.35, 0.35, 0.02), f.at(-0.25, 0.10, 0.42), f.at(0.0, -0.9, 0.30), f.at(0.12, -1.9, 0.16)], 0.15 * u, 0, &|_| W::one(B::Chest));
    in_colour(k, 0xD88A4A, |k| f.slab(k, [0.14, -2.12, 0.34, 0.46], 0.02, 0.32, Dab::ShellLight));
    for side in [-1.0f32, 1.0] {
        let o = Spot::on(&q, Side::Out, side, B::Chest, u);
        o.slits(k, [side * 1.95, 2.75, 2.1, 3.4], 4, Dab::Black);
        o.slits(k, [side * 1.95, -2.55, 2.1, 3.4], 4, Dab::Black);
        o.text(k, "A86", -side * 1.4, 3.9, 0.9, Dab::Black);
    }
    let b = Spot::on(&q, Side::Back, 0.0, B::Chest, u);
    // the fan, that is all one hears of it at night
    b.cup(k, 2.9, 2.6, [2.05, 1.95], [-0.05, 0.22], 12, Dab::ShellDark, Dab::Black);
    for d in [0.0f32, 45.0, 90.0, 135.0] {
        b.go(2.9, 2.6, 0.0).turn(d + 12.0).slab(k, [0.0, 0.0, 3.6, 0.20], 0.20, 0.32, Dab::JointDark);
    }
    b.knob(k, 2.9, 2.6, 0.55, 0.2, 0.42, 8, Dab::ShellDark, Dab::ShellDark);
    b.slits(k, [-3.0, 2.7, 5.2, 3.4], 6, Dab::Black);
    b.well(k, [-4.0, -2.4, 2.6, 1.7], 0.24, 0.20, Dab::JointDark, Dab::Black);
    for x in [-0.6f32, 0.0, 0.6] {
        b.slab(k, [-4.0 + x, -2.4 + if x == 0.0 { 0.35 } else { -0.2 }, 0.22, 0.6], 0.0, 0.18, Dab::Joint);
    }
    b.pad(k, [2.2, -2.6, 6.0, 2.6], 0.08, 0.08, Dab::ShellLight);
    b.go(0.0, 0.0, 0.1).text(k, "MODEL A86", 2.2, -2.0, 0.62, Dab::Black);
    b.go(0.0, 0.0, 0.1).text(k, &format!("NO {}", k.serial(6)), 2.2, -3.1, 0.62, Dab::Black);
}

pub fn a86_arm(k: &mut Kit) {
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    let (p, cut) = (Part::Arm(side as i8), sq(0.20));
    if shell::open(&k.l) {
        k.arm_frame(Works::Box);
    }
    k.knuckle(l.shoulder - X * side * 0.2 * u, X, 1.30 * u, 4.5 * u, W::one(up));
    k.rod(l.shoulder, l.elbow, 0.62 * u, Dab::JointDark, W::one(up));
    k.rod(l.elbow, l.wrist, 0.62 * u, Dab::JointDark, W::one(fo));
    casting(k, p, (2.35, 8.05), 0.26, up, ENDS, &cut);
    k.knuckle(l.elbow, X, 1.25 * u, 4.5 * u, W::one(fo));
    casting(k, p, (11.15, 18.9), 0.26, fo, ENDS, &cut);
    k.hub(l.wrist + Y * 0.10 * u, Y, 1.0 * u, 1.3 * u, 8, Dab::Joint, Dab::JointDark, W::one(ha));
    if !k.clad.gloves {
        k.grip(l.wrist - Y * 0.35 * u, l.hand * 0.96, Dab::Rubber, Some(Dab::Second));
    }
    if k.clad.sleeve < 9 {
        let q = cut(sec(k, p, 5.2), 0.0);
        let f = Spot::on(&q, Side::Front, side, up, u);
        f.slits(k, [0.0, 0.25, 2.1, 3.7], 5, Dab::Black);
        let o = Spot::on(&q, Side::Out, side, up, u);
        o.pad(k, [0.0, 0.35, 2.3, 3.6], 0.07, 0.06, Dab::Second);
        for (i, c) in RAINBOW.into_iter().enumerate() {
            o.tint_pot(k, [0.0, 0.62 - 0.26 * i as f32, 2.1, 0.26], 0.10, col(c));
        }
    }
    if k.clad.sleeve < 12 {
        let q = cut(sec(k, p, 13.6), 0.0);
        Spot::on(&q, Side::Front, side, fo, u).text(k, &k.serial(3), 0.0, 0.2, 1.10, Dab::Black);
        Spot::on(&q, Side::Out, side, fo, u).slab(k, [0.0, -2.6, 2.6, 0.22], -0.05, 0.05, Dab::ShellDark);
    }
}

pub fn a86_leg(k: &mut Kit) {
    let (l, u, side) = (k.leg(), k.k, k.side());
    let [th, sh, ..] = l.bones;
    let (p, cut) = (Part::Leg(side as i8), sq(0.18));
    if shell::open(&k.l) {
        k.leg_frame(Works::Box);
    }
    let x = |k: &Kit, r: f32| k.s.leg(side, r).cx;
    let c = Vec3::new(x(k, 1.0), l.hip.y - 0.15 * u, 0.0);
    k.knuckle(c, X, 1.35 * u, 4.7 * u, W::one(th));
    casting(k, p, (2.35, 11.05), 0.26, th, ENDS, &cut);
    let c = Vec3::new(x(k, 12.5), l.knee.y, 0.0);
    k.knuckle(c, X, 1.38 * u, 4.5 * u, W::one(sh));
    k.rod(Vec3::new(c.x, l.hip.y, 0.0), c, 0.75 * u, Dab::JointDark, W::one(th));
    k.rod(c, l.ankle, 0.75 * u, Dab::JointDark, W::one(sh));
    casting(k, p, (14.3, 23.0), 0.26, sh, ENDS, &cut);
    if !k.clad.shoes {
        k.sole(l.foot, l.wide, 2.0 * u, Dab::Shell);
    }
    if k.clad.legs < 4 && !k.clad.skirt {
        let q = cut(sec(k, p, 5.4), 0.0);
        Spot::on(&q, Side::Front, side, th, u).text(k, &k.serial(3), 0.0, -0.3, 1.2, Dab::Black);
        Spot::on(&q, Side::Out, side, th, u).slits(k, [0.0, -1.2, 2.4, 3.2], 5, Dab::Black);
        let q = cut(sec(k, p, 15.9), 0.0);
        Spot::on(&q, Side::Front, side, sh, u).pad(k, [0.0, 0.0, 3.0, 1.5], 0.10, 0.08, Dab::Second);
        Spot::on(&q, Side::Front, side, sh, u).corners(k, [0.0, 0.0, 2.4, 0.9], 0.13, Dab::JointDark);
    }
}

pub fn a86_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    coat(c, q, seat, Stuff::Plastic, (0x8A2A24, Stuff::Plastic), 0x58F078, &|x: &Tx, i: Ink| {
        let h = half(x);
        match x.part {
            // the bowl it sits in is of an older batch than the rest
            Part::Torso if h >= 28 => Ink { c: t.second, ..i }.lit(if h < 31 { 0.8 } else { -0.3 }),
            Part::Torso => match h { 21 | 22 if x.face == 0 => i.lit(-0.5), _ => i }.seam(if x.face % 2 == 1 && off(x).abs() > 3.4 { 0.9 } else { 9.0 }),
            Part::Head if x.face == 2 && x.row == 3 => i.seam(0.9),
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- prompt: the terminal

/// How far in front of it its keyboard comes, and how it lies.
const DESK: f32 = 61.0;

pub fn prompt_head(k: &mut Kit) {
    let s = Skull::of(k);
    let e = s.e;
    // the housing behind a tube: as wide as the glass in front, and hardly anything at the back
    let n = k.b.v.len();
    let mid = 5.75;
    s.case(k, &[[-2.9, 6.1, 4.75, 4.75], [0.2, 5.9, 4.55, 4.55], [3.9, 4.0, 3.0, 3.0], [4.4, 3.4, 2.4, 2.4], [6.4, 2.7, 1.9, 1.9], [6.9, 2.2, 1.4, 1.4]].map(|[y, w, f, b]| [-y, w, f, b]), 0.20, 0.0, None);
    let o = s.o;
    moved(k, n, |v| { let d = v - o; Vec3::new(o.x + d.x, o.y + mid * e - d.z, o.z - d.y) });
    // the front of it
    let f = s.front(0.0, 2.9);
    f.cake(k, [0.0, mid], &[[2.9, 5.7, 4.8], [2.4, 6.3, 5.3], [0.4, 6.3, 5.3], [0.0, 5.9, 4.9]], 0.16, Dab::Shell);
    f.pad(k, [0.0, mid + 0.65, 11.3, 8.4], 3.05, 0.14, Dab::Second);
    f.tile(k, [0.0, mid + 0.65, 10.1, 7.6], 3.08, Dab::Black);
    tube(k, &f.go(0.0, 0.0, 3.1), [0.0, mid + 0.65, 9.8, 7.4], 0.62, 6, [3.0, 8.0, 46.0, 36.0]);
    let g = f.go(0.0, 0.0, 2.9);
    g.text(k, "PROMPT", -2.9, 1.35, 0.70, Dab::Second);
    for x in [2.2f32, 3.3] {
        g.knob(k, x, 1.35, 0.38, -0.05, 0.36, 8, Dab::Second, Dab::SecondDark);
    }
    g.light(k, [4.6, 1.35, 0.55, 0.30], 0.04);
    for side in [-1.0f32, 1.0] {
        let w = s.side(side, 6.3, mid, -1.7);
        w.slits(k, [0.0, 0.2, 1.5, 6.0], 8, Dab::SecondDark);
    }
    s.top(mid + 4.66, -1.25).slits(k, [0.0, 0.0, 6.8, 2.1], 3, Dab::SecondDark);
    // a foot that lets it look up at whoever is typing
    k.cone(s.p(0.0, 0.85, 0.3), s.p(0.0, 0.30, 0.3), 2.2 * e, 3.1 * e, 12, Dab::Second, Dab::SecondDark, HEAD);
    s.collar(k, 2.0, 0.5, Dab::SecondDark);
    // its lead: out at the back, and in again underneath
    let b = |x: f32, y: f32, z: f32| s.p(x, y, z);
    k.hose(&[b(0.0, mid - 0.4, 6.6), b(0.5, mid - 1.0, 8.0), b(0.9, 2.4, 7.0), b(0.7, 0.9, 4.0), b(0.3, 0.6, 2.4)], 0.30 * e, Dab::Black, &|_| HEAD);
    s.back(mid, 6.9).knob(k, 0.0, -0.3, 0.75, -0.1, 0.35, 8, Dab::Black, Dab::JointDark);
}

pub fn prompt_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Box);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.24, 0.02);
    let y = |k: &Kit, r: f32| k.s.torso(r).y;
    let (n0, n1) = nape(k);
    k.cone(Vec3::new(0.0, n1, 0.3 * u), Vec3::new(0.0, n0, 0.3 * u), 1.5 * u, 2.1 * u, 10, Dab::Rubber, Dab::Black, W::one(B::Neck));
    casting(k, p, (0.0, 11.6), 0.42, B::Chest, ENDS, &cut);
    let (a, b) = (y(k, 11.2), y(k, 14.2));
    stalk(k, a, b, 0.0, 3.9, 0.36, 4);
    casting(k, p, (13.9, 19.0), 0.30, B::Pelvis, ENDS2, &|q, _| Kit::cast(q, 0.34, 0.0));
    sockets(k, 1.4, 1.2, 1.5);
    if k.clad.chest {
        return;
    }
    let q = cut(k.s.torso(3.0), 0.0);
    let f = Spot::on(&q, Side::Front, 0.0, B::Chest, u).go(0.0, 0.0, 0.05).lean(8.5);
    // three things it can be, each with a lamp, and one of them is lit
    for (i, s) in ["LINE", "WAIT", "KEYS"].iter().enumerate() {
        let yy = 1.15 - 0.92 * i as f32;
        f.text(k, s, -3.1, yy, 0.60, Dab::Second);
        if i == 0 { f.light(k, [-4.9, yy, 0.62, 0.42], 0.05) } else { f.tile(k, [-4.9, yy, 0.62, 0.42], 0.05, Dab::SecondDark) }
    }
    // and a mouth it was never given a voice for
    for j in 0..5 {
        for i in 0..7 {
            f.tile(k, [1.5 + 0.60 * i as f32 + 0.30 * (j % 2) as f32 - 0.2, 1.30 - 0.52 * j as f32, 0.30, 0.30], 0.03, Dab::Black);
        }
    }
    // the keyboard is part of it. It can hear perfectly well
    let lay = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let (dy, dz) = (y(k, 7.2), -k.s.torso(7.2).hf + 0.35 * u);
    let edge = Spot { c: Vec3::new(0.0, dy, dz), r: Vec3::new(0.0, 0.0, -1.0), u: Y, w: W::one(B::Chest), e: u };
    edge.prism(k, &[[-0.7, -1.7], [3.1, -1.05], [3.5, -0.35], [3.3, 0.05], [-0.7, 2.25]], -6.45, 6.45, Dab::Shell);
    let c = Vec3::new(0.0, dy, dz) + lay(0.0, 1.22, -1.36);
    let d = Spot { c, r: Vec3::NEG_X, u: Y, w: W::one(B::Chest), e: u }.lean(DESK);
    d.tile(k, [0.0, 0.05, 10.3, 4.2], 0.03, Dab::SecondDark);
    for j in 0..4 {
        for i in 0..11 {
            let (x, y) = (-4.55 + 0.91 * i as f32 + 0.16 * (j % 2) as f32, 1.55 - 0.98 * j as f32);
            if j == 3 && (3..8).contains(&i) || gone(k, 300 + j as i64 * 20 + i as i64, 1.6, 0.13) {
                continue;
            }
            let key = [x, y, 0.74, 0.78];
            // (the one people press when they are frightened of it is worn)
            if j == 0 && i == 10 { in_colour(k, 0xB8372C, |k| d.slab(k, key, 0.0, 0.42, Dab::ShellLight)) } else { d.slab(k, key, 0.0, 0.40, if i == 0 || i == 10 || j == 3 { Dab::Second } else { Dab::ShellLight }) }
        }
    }
    d.slab(k, [0.0, -1.39, 4.2, 0.78], 0.0, 0.40, Dab::ShellLight);
    let b = Spot::on(&cut(k.s.torso(5.4), 0.0), Side::Back, 0.0, B::Chest, u);
    b.louvres(k, [0.0, 1.6, 8.6, 4.2], 7, Dab::Black, Dab::Shell);
    b.pad(k, [-2.2, -2.3, 4.2, 1.9], 0.08, 0.08, Dab::Second);
    b.go(0.0, 0.0, 0.1).text(k, &k.serial(6), -2.2, -2.3, 0.7, Dab::ShellLight);
    // its lead goes round two hooks, and has been cut
    for (i, x) in [1.6f32, 3.7].into_iter().enumerate() {
        b.slab(k, [x, -2.2, 0.4, 0.5], 0.0, 0.9, Dab::Second);
        let _ = i;
    }
    for j in 0..3 {
        let z = 0.25 + 0.22 * j as f32;
        k.hose(&[b.at(1.3, -2.2, z), b.at(1.7, -1.6, z), b.at(3.7, -1.6, z), b.at(4.1, -2.2, z), b.at(3.7, -2.8, z), b.at(1.7, -2.8, z), b.at(1.3, -2.2, z)], 0.15 * u, Dab::Black, &|_| W::one(B::Chest));
    }
    for side in [-1.0f32, 1.0] {
        let o = Spot::on(&cut(k.s.torso(9.4), 0.0), Side::Out, side, B::Chest, u);
        o.slits(k, [0.0, 0.0, 4.4, 1.7], 3, Dab::SecondDark);
    }
}

pub fn prompt_arm(k: &mut Kit) {
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    let p = Part::Arm(side as i8);
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.34, 0.02);
    if shell::open(&k.l) {
        k.arm_frame(Works::Box);
    }
    // a cap like the lid of a jar, and the sleeve of a lead at every joint
    let c = l.shoulder;
    k.hull(c + Y * 0.1 * u, Quat::IDENTITY, &[[1.65 * u, 1.0 * u, 1.1 * u, 0.0, 0.0], [1.15 * u, 1.72 * u, 1.85 * u, 0.0, 0.0], [-0.35 * u, 1.86 * u, 2.0 * u, 0.0, 0.0], [-0.75 * u, 1.6 * u, 1.7 * u, 0.0, 0.0]], 0.44, Dab::Second, &|_| W::one(up));
    casting(k, p, (2.0, 7.7), 0.22, up, ENDS, &cut);
    let (a, b) = (k.s.arm(side, 7.5).y, k.s.arm(side, 11.6).y);
    let bend = move |t: f32| W::mix(up, fo, (t - 0.32) / 0.36);
    k.bellows(Vec3::new(l.x, a, 0.0), Vec3::new(l.x, b, 0.0), 1.34 * u, 0.26 * u, 5, &bend);
    casting(k, p, (11.4, 18.6), 0.22, fo, ENDS, &cut);
    let q = cut(k.s.arm(side, 17.6), 0.0);
    k.band(&q, 0.10 * u, 0.9 * u, Dab::Second, W::one(fo));
    k.hub(l.wrist + Y * 0.15 * u, Y, 0.85 * u, 1.2 * u, 8, Dab::Rubber, Dab::Black, W::one(ha));
    if !k.clad.gloves {
        k.grip(l.wrist - Y * 0.30 * u, l.hand * 0.94, Dab::Second, Some(Dab::Shell));
    }
    if k.clad.sleeve < 12 {
        let o = Spot::on(&cut(k.s.arm(side, 14.2), 0.0), Side::Out, side, fo, u);
        o.text(k, if side > 0.0 { "IN" } else { "OUT" }, 0.0, 0.6, 0.85, Dab::Second);
        o.bar(k, [0.0, -0.3], [0.0, -1.5], 0.20, 0.0, 0.04, Dab::Second);
    }
}

pub fn prompt_leg(k: &mut Kit) {
    let (l, u, side) = (k.leg(), k.k, k.side());
    let [th, sh, ..] = l.bones;
    let p = Part::Leg(side as i8);
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.32, 0.02);
    if shell::open(&k.l) {
        k.leg_frame(Works::Box);
    }
    let x = |k: &Kit, r: f32| k.s.leg(side, r).cx;
    k.ball(Vec3::new(x(k, 1.0), l.hip.y - 0.1 * u, 0.0), Vec3::new(1.9, 1.7, 1.9) * u, Dab::Rubber, W::one(th));
    casting(k, p, (2.0, 10.6), 0.24, th, ENDS, &cut);
    let (a, b) = (k.s.leg(side, 10.4).y, k.s.leg(side, 14.9).y);
    let bend = move |t: f32| W::mix(th, sh, (t - 0.34) / 0.32);
    k.bellows(Vec3::new(x(k, 12.0), a, 0.0), Vec3::new(x(k, 13.6), b, 0.0), 1.75 * u, 0.30 * u, 5, &bend);
    casting(k, p, (14.6, 23.3), 0.24, sh, ENDS, &cut);
    let q = cut(k.s.leg(side, 21.9), 0.0);
    k.band(&q, 0.12 * u, 1.3 * u, Dab::Second, W::one(sh));
    if !k.clad.shoes {
        k.sole(l.foot, l.wide, 2.3 * u, Dab::Second);
    }
    if k.clad.legs < 14 {
        // what it kneels on
        let f = Spot::on(&cut(k.s.leg(side, 12.6), 0.0), Side::Front, side, sh, u);
        f.cake(k, [0.0, -0.1], &[[0.62, 0.9, 0.9], [0.35, 1.35, 1.35], [-0.4, 1.35, 1.35]], 0.5, Dab::Second);
    }
}

pub fn prompt_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    coat(c, q, seat, Stuff::Plastic, (0xB8372C, Stuff::Plastic), 0x58F078, &|x: &Tx, i: Ink| {
        let h = half(x);
        match x.part {
            Part::Torso if h >= 26 => Ink { c: t.second, ..i }.lit(if h < 29 { 0.6 } else { 0.0 }),
            // a line all the way round, where its two halves were put together
            Part::Torso if h == 10 && x.face != 0 => i.seam(0.4),
            Part::Head if x.face % 2 == 1 && off(x).abs() < 0.3 => i.seam(0.9),
            Part::Leg(_) | Part::Arm(_) if x.face % 2 == 1 && !x.inner() && off(x) > 0.0 && off(x) < 0.5 => i.seam(0.9),
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- proto: the one that learnt to walk

const PROTO: Limbs = Limbs { up: (2.6, 8.2), low: (11.0, 18.4), corner: 0.36, swell: 0.03, end: 0.36, top: Turn::Drum(1.4, 3.6), mid: Turn::Drum(1.35, 3.6), works: Works::Hydraulic };
const PROTO_LEG: Limbs = Limbs { up: (2.6, 11.2), low: (14.1, 22.9), corner: 0.32, swell: 0.03, end: 0.36, top: Turn::Drum(1.7, 4.6), mid: Turn::Disc(1.5, 4.2, 1.6, Dab::Second), works: Works::Hydraulic };

pub fn proto_head(k: &mut Kit) {
    let s = Skull::of(k);
    // as round as a helmet can be that was made out of flat pieces
    s.case(k, &[[11.4, 2.3, 2.3, 2.5], [10.9, 3.6, 3.6, 3.9], [9.8, 4.75, 4.75, 5.1], [8.0, 5.45, 5.35, 5.8], [5.8, 5.6, 5.5, 6.0], [3.6, 5.4, 5.3, 5.7], [1.9, 4.8, 4.8, 4.8], [0.7, 3.8, 3.9, 3.7]], 0.50, 0.085, None);
    s.collar(k, 2.5, 0.9, Dab::Second);
    // the visor: smoked, and set in a rim
    let f = s.front(5.55, 4.1).lean(4.0);
    f.cake(k, [0.0, 0.0], &[[1.55, 4.75, 3.75], [1.20, 5.15, 4.15], [0.2, 5.35, 4.45], [-0.8, 5.3, 4.4]], 0.62, Dab::ShellDark);
    f.cake(k, [0.0, 0.0], &[[1.62, 4.62, 3.62], [0.4, 4.7, 3.7]], 0.62, Dab::Black);
    lens(k, &f.go(0.0, 0.0, 1.52), [0.0, 0.0], [4.62, 3.62], 1.55, 16, [26.0, 26.0, 25.0, 19.6]);
    for side in [-1.0f32, 1.0] {
        let o = s.side(side, 5.55, 5.4, 0.7);
        o.cup(k, 0.0, 0.0, [1.75, 1.45], [-0.3, 0.45], 12, Dab::Second, Dab::SecondDark);
        o.knob(k, 0.0, 0.0, 0.55, 0.4, 0.62, 8, Dab::Shell, Dab::ShellLight);
    }
    // somebody is always filming it
    let t = s.front(10.35, 3.2).lean(30.0);
    t.pad(k, [0.0, 0.1, 1.9, 0.9], 0.45, 0.2, Dab::Second);
    t.light(k, [-0.45, 0.1, 0.45, 0.4], 0.48);
    t.knob(k, 0.4, 0.1, 0.30, 0.4, 0.62, 8, Dab::Black, Dab::Glass);
    let b = s.back(5.2, 6.35);
    b.pad(k, [0.0, 0.0, 4.6, 3.6], 0.25, 0.24, Dab::Second);
    b.go(0.0, 0.0, 0.25).text(k, "III", 0.0, 0.55, 1.3, Dab::ShellLight);
    b.go(0.0, 0.0, 0.25).text(k, "I FELL II FELL", 0.0, -0.95, 0.40, Dab::ShellLight);
}

pub fn proto_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Hydraulic);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.30, 0.03);
    let y = |k: &Kit, r: f32| k.s.torso(r).y;
    let (n0, n1) = nape(k);
    k.hub(Vec3::new(0.0, (n0 + n1) * 0.5, 0.3 * u), Y, 2.0 * u, n1 - n0, 10, Dab::Rubber, Dab::Black, W::one(B::Neck));
    casting(k, p, (0.0, 10.1), 0.45, B::Chest, ENDS, &cut);
    let (a, b) = (y(k, 9.8), y(k, 14.0));
    stalk(k, a, b, 0.0, 3.5, 0.40, 4);
    casting(k, p, (13.6, 18.6), 0.40, B::Pelvis, ENDS, &|q, _| Kit::cast(q, 0.34, 0.03));
    sockets(k, 1.6, 1.3, 1.7);
    if k.clad.chest {
        return;
    }
    let f = Spot::on(&cut(k.s.torso(4.6), 0.0), Side::Front, 0.0, B::Chest, u);
    // a front door, with its works behind it, and the one thing on it that is meant for strangers
    f.pad(k, [0.0, 0.2, 4.6, 7.4], 0.42, 0.16, Dab::ShellLight);
    let g = f.go(0.0, 0.0, 0.42);
    g.text(k, "WALKER", 0.0, 3.0, 0.58, Dab::Trim);
    g.tile(k, [0.0, 2.45, 3.4, 0.14], 0.03, Dab::Trim);
    g.pad(k, [0.0, 0.55, 2.7, 2.7], 0.12, 0.10, Dab::Own);
    g.cup(k, 0.0, 0.55, [0.95, 0.95], [0.1, 0.34], 10, Dab::Black, Dab::Black);
    in_colour(k, 0xC4342A, |k| g.cup(k, 0.0, 0.55, [0.62, 0.92], [0.3, 0.78], 10, Dab::ShellLight, Dab::ShellLight));
    g.text(k, "STOP", 0.0, -1.35, 0.62, Dab::Trim);
    g.slits(k, [0.0, -2.55, 2.8, 1.1], 3, Dab::SecondDark);
    for x in [-3.9f32, 3.9] {
        f.slits(k, [x, -1.9, 1.5, 2.6], 5, Dab::SecondDark);
        f.pad(k, [x, 1.9, 2.0, 1.5], 0.16, 0.14, Dab::Second);
    }
    f.go(0.0, 0.0, 0.16).light(k, [-3.5, 1.9, 0.5, 0.5], 0.03);
    // its house on its back: everything that would not go in
    let q = cut(k.s.torso(4.6), 0.0);
    let b = Spot::on(&q, Side::Back, 0.0, B::Chest, u);
    let top = 6.9;
    b.cake(k, [0.0, (top - 5.6) * 0.5], &[[3.9, 4.0, 5.5], [3.3, 4.75, 6.3], [0.5, 4.9, 6.45], [-0.2, 4.7, 6.2]], 0.22, Dab::Shell);
    let h = b.go(0.0, (top - 5.6) * 0.5, 3.9);
    h.pad(k, [0.0, 2.6, 6.4, 4.2], 0.18, 0.18, Dab::Second);
    let g = h.go(0.0, 2.6, 0.18);
    g.pie(k, [0.0, 0.0], [0.0, 1.85], [0.0, 360.0], 0.03, Dab::Black, WHITE);
    for i in 0..6 {
        g.turn(60.0 * i as f32 + 14.0).tile(k, [0.0, 1.0, 0.62, 1.55], 0.05, Dab::JointDark);
    }
    g.pie(k, [0.0, 0.0], [1.80, 2.0], [0.0, 360.0], 0.06, Dab::ShellDark, WHITE);
    g.knob(k, 0.0, 0.0, 0.5, 0.0, 0.18, 8, Dab::Shell, Dab::Shell);
    h.slits(k, [0.0, -1.6, 6.2, 2.4], 5, Dab::SecondDark);
    h.text(k, "DO NOT PUSH", 0.0, -3.9, 0.66, Dab::Trim);
    for side in [-1.0f32, 1.0] {
        // what two men take hold of when it has fallen over
        let o = Spot { c: b.at(side * 4.9, (top - 5.6) * 0.5, 1.8), r: Vec3::new(0.0, 0.0, -side), u: Y, w: W::one(B::Chest), e: u };
        o.grab(k, [0.0, 3.4], [0.0, -1.2], 0.24, 0.75, Dab::Second);
        // and straps, as if it could be put down
        let (z0, z1) = (-q.hf * 0.80, q.hb + 0.6 * u);
        let y1 = y(k, 0.0) + 0.12 * u;
        let strap = Spot { c: Vec3::new(side * 3.1 * u, y1, 0.0), r: X, u: Vec3::NEG_Z, w: W::one(B::Chest), e: 1.0 };
        strap.slab(k, [0.0, (-z1 - z0) * 0.5, 1.7 * u, z1 - z0], -0.2 * u, 0.32 * u, Dab::Second);
        let h = |x: f32, y: f32, z: f32| o.at(x * side, y, z);
        k.hose(&[h(0.4, -4.6, -0.3), h(0.8, -5.5, 0.5), h(2.6, -5.0, 1.0), h(4.4, -3.4, 0.6), h(5.0, -2.6, -0.4)], 0.40 * u, Dab::Rubber, &|_| W::one(B::Chest));
    }
    let h = Spot::on(&Kit::cast(k.s.torso(16.0), 0.34, 0.03), Side::Front, 0.0, B::Pelvis, u);
    h.pad(k, [0.0, 0.1, 5.2, 2.4], 0.16, 0.14, Dab::Second);
    h.go(0.0, 0.1, 0.16).text(k, "24V", 0.0, 0.0, 0.9, Dab::ShellLight);
}

pub fn proto_arm(k: &mut Kit) {
    PROTO.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    // a pad over the shoulder like half a loaf, and a gasket under it
    if k.clad.sleeve == 0 && !gone(k, 2, 2.6, 0.45) {
        let c = l.shoulder + X * side * 0.15 * u;
        k.hull(c, Quat::IDENTITY, &[[2.35 * u, 1.5 * u, 1.9 * u, 0.0, 0.0], [1.75 * u, 2.45 * u, 2.7 * u, 0.0, 0.0], [-1.1 * u, 2.70 * u, 2.95 * u, 0.0, 0.0], [-1.75 * u, 2.35 * u, 2.6 * u, 0.0, 0.0]], 0.40, Dab::Shell, &|_| W::one(up));
        k.hull(c, Quat::IDENTITY, &[[-1.70 * u, 2.40 * u, 2.65 * u, 0.0, 0.0], [-2.0 * u, 2.30 * u, 2.5 * u, 0.0, 0.0]], 0.40, Dab::Second, &|_| W::one(up));
        let o = Spot { c: c + X * side * 2.62 * u + Y * 0.2 * u, r: Vec3::new(0.0, 0.0, -side), u: Y, w: W::one(up), e: u };
        o.text(k, &k.serial(2), 0.0, 0.3, 1.5, Dab::Trim);
        o.tile(k, [0.0, -0.85, 3.0, 0.16], 0.04, Dab::Trim);
    }
    k.hub(l.wrist + Y * 0.15 * u, Y, 1.1 * u, 1.0 * u, 10, Dab::Rubber, Dab::Black, W::one(ha));
    if !k.clad.gloves {
        mitten(k, l.wrist - Y * 0.35 * u, l.hand, Dab::Shell, Dab::SecondDark);
    }
    if k.clad.sleeve < 9 {
        // elbows are what it falls on
        let o = PROTO.on(k, 10.9, Side::Out);
        let o = Spot { w: W::one(fo), ..o };
        o.cake(k, [0.0, 0.7], &[[0.72, 1.15, 1.45], [0.42, 1.75, 2.1], [-0.3, 1.85, 2.2]], 0.62, Dab::ShellLight);
        o.go(0.0, 0.7, 0.72).tile(k, [0.0, 0.0, 1.3, 0.14], 0.03, Dab::SecondDark);
    }
    if k.clad.sleeve < 12 {
        let o = PROTO.on(k, 15.4, Side::Out);
        o.slits(k, [0.0, -0.6, 1.9, 1.9], 4, Dab::SecondDark);
    }
}

pub fn proto_leg(k: &mut Kit) {
    PROTO_LEG.draw(k);
    let (l, u) = (k.leg(), k.k);
    let [_, sh, ft, _] = l.bones;
    if k.clad.legs < 4 && !k.clad.skirt {
        let f = PROTO_LEG.on(k, 5.0, Side::Front);
        f.slits(k, [0.0, 1.2, 2.2, 1.0], 3, Dab::SecondDark);
        f.pad(k, [0.0, -2.6, 3.4, 2.3], 0.18, 0.16, Dab::ShellLight);
        let o = PROTO_LEG.on(k, 7.0, Side::Out);
        o.pad(k, [0.0, 0.0, 2.6, 5.6], 0.16, 0.24, Dab::Second);
        o.go(0.0, 0.0, 0.16).corners(k, [0.0, 0.0, 1.7, 4.6], 0.18, Dab::JointDark);
    }
    if k.clad.legs < 14 {
        let f = PROTO_LEG.on(k, 13.0, Side::Front);
        let f = Spot { w: W::one(sh), ..f };
        f.cake(k, [0.0, -0.2], &[[0.95, 1.25, 1.2], [0.60, 1.85, 1.75], [-0.3, 1.95, 1.85]], 0.42, Dab::ShellLight);
        f.go(0.0, -0.2, 0.95).slits(k, [0.0, 0.0, 1.6, 1.2], 3, Dab::Second);
    }
    if !k.clad.shoes {
        // feet like two rafts: it thinks about each of them before it puts it down
        k.sole(l.foot, l.wide, 2.5 * u, Dab::Shell);
        let f = Spot { c: Vec3::new(l.ankle.x, l.sole + 1.35 * u, -l.foot * 0.30), r: Vec3::NEG_X, u: Y, w: W::mix(ft, B::leg(k.side())[3], 0.6), e: u }.lean(66.0);
        f.tile(k, [0.0, -0.2, l.wide / u * 0.86, 0.14], 0.06, Dab::SecondDark);
        for x in [-1.0f32, 1.0] {
            f.tile(k, [x, 0.9, 0.9, 1.2], 0.05, Dab::Second);
        }
        let c = Vec3::new(l.ankle.x, l.ankle.y - 0.1 * u, 0.3 * u);
        k.hub(c, X, 1.15 * u, 3.5 * u, 10, Dab::Second, Dab::SecondDark, W::one(ft));
    }
}

pub fn proto_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    coat(c, q, seat, Stuff::Enamel, (0xD8B23A, Stuff::Enamel), 0xFF4030, &|x: &Tx, i: Ink| {
        let h = half(x);
        match x.part {
            Part::Torso if h == 27 => i.seam(0.4),
            Part::Torso if x.face % 2 == 1 && (h == 8 || off(x).abs() < 0.3 && h < 20) => i.seam(0.8),
            Part::Head if x.face == 2 && x.row == 6 || x.face % 2 == 1 && x.row == 6 && x.sub[1] == 0 => i.seam(0.8),
            Part::Leg(_) if x.face % 2 == 1 && !x.inner() && off(x) > -0.3 && off(x) < 0.3 && h > 30 => i.seam(0.8),
            Part::Arm(_) if h == 24 => i.seam(0.8),
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- standard: the one people mean

const STANDARD: Limbs = Limbs { up: (3.4, 8.3), low: (10.9, 18.6), corner: 0.44, swell: 0.0, end: 0.24, top: Turn::Drum(1.15, 3.2), mid: Turn::Drum(1.0, 2.9), works: Works::Hydraulic };
const STANDARD_LEG: Limbs = Limbs { up: (2.4, 11.0), low: (13.9, 23.2), corner: 0.42, swell: 0.0, end: 0.26, top: Turn::Drum(1.35, 4.0), mid: Turn::Drum(1.2, 3.3), works: Works::Hydraulic };

pub fn standard_head(k: &mut Kit) {
    let s = Skull::of(k);
    // drawn in at the jaw, and higher behind than in front
    s.case(k, &[[9.7, 2.6, 1.6, 3.6], [8.9, 3.9, 3.0, 4.7], [6.6, 4.55, 4.1, 5.0], [4.4, 4.5, 4.2, 4.6], [2.0, 3.7, 3.9, 3.4], [0.5, 2.5, 3.1, 2.4]], 0.30, 0.0, None);
    s.collar(k, 1.6, 0.6, Dab::Second);
    let f = s.front(0.0, 4.0);
    // black glass from the brow to the mouth, narrower as it goes down
    f.prism(k, &[[-2.6, 2.4], [2.6, 2.4], [3.8, 4.2], [4.0, 7.3], [-4.0, 7.3], [-3.8, 4.2]], -0.6, 0.62, Dab::Black);
    tube(k, &f.go(0.0, 0.0, 0.66), [0.0, 5.75, 7.4, 3.0], 0.20, 4, [7.0, 14.0, 38.0, 15.4]);
    tube(k, &f.go(0.0, 0.0, 0.66), [0.0, 3.3, 5.6, 1.8], 0.05, 2, [11.6, 29.6, 28.8, 9.2]);
    for side in [-1.0f32, 1.0] {
        // cheeks that come forward past it, and a brow over it
        f.prism(k, &(if side > 0.0 { [[2.9, 0.9], [4.1, 1.9], [4.75, 4.4], [4.55, 7.2], [3.9, 6.6], [3.6, 4.0]] } else { [[-2.9, 0.9], [-3.6, 4.0], [-3.9, 6.6], [-4.55, 7.2], [-4.75, 4.4], [-4.1, 1.9]] }), -1.6, 1.15, Dab::Shell);
        f.prism(k, &(if side > 0.0 { [[0.0, 7.35], [4.5, 7.0], [4.25, 8.2], [0.0, 8.8]] } else { [[0.0, 7.35], [0.0, 8.8], [-4.25, 8.2], [-4.5, 7.0]] }), -1.2, 1.35, Dab::Shell);
        // the crest: two arms with a lamp at the end of each, red to port and green to starboard, so that one can tell in the
        // dark which way it is facing. It is how one knows
        if !gone(k, 3 + side as i64, 2.4, 0.5) {
            let w = f.go(0.0, 7.7, 1.30).yaw(side * -24.0);
            w.prism(k, &(if side > 0.0 { [[-0.2, 0.0], [0.9, 0.0], [3.9, 2.7], [3.2, 3.7], [-0.2, 1.1]] } else { [[-0.9, 0.0], [0.2, 0.0], [0.2, 1.1], [-3.2, 3.7], [-3.9, 2.7]] }), -0.25, 0.42, Dab::Second);
            let t = w.go(side * 3.45, 3.10, 0.08).turn(side * -41.0);
            if gone(k, 5 + side as i64, 1.8, 0.4) { t.slab(k, [0.0, 0.36, 1.05, 0.72], -0.40, 0.40, Dab::Black) } else {
                // (the viewer's right is its left)
                let n = k.b.v.len();
                t.slab(k, [0.0, 0.36, 1.05, 0.72], -0.40, 0.40, Dab::Glow);
                let at = k.dab(Dab::Glow);
                let to = lamps(k, if side > 0.0 { 0 } else { 1 });
                k.b.v[n..].iter_mut().for_each(|v| v.uv = to + ((v.uv - at) * 0.2).clamp(Vec2::ZERO, Vec2::splat(1.4)));
            }
        }
        // ears: a hinge, and a fin that points back
        let o = s.side(side, 4.5, 5.2, 0.4);
        o.cup(k, 0.0, 0.0, [1.35, 1.15], [-0.2, 0.5], 10, Dab::Second, Dab::SecondDark);
        o.prism(k, &(if side > 0.0 { [[-4.4, 1.5], [0.2, -0.5], [0.4, 0.5], [-4.6, 2.5]] } else { [[-0.2, -0.5], [4.4, 1.5], [4.6, 2.5], [-0.4, 0.5]] }), 0.35, 0.80, Dab::Shell);
    }
    f.go(0.0, 0.0, 1.35).cake(k, [0.0, 7.75], &[[0.62, 0.55, 0.55], [0.35, 0.95, 0.85], [-0.2, 1.0, 0.9]], 0.5, Dab::Second);
    // a jaw it cannot open
    f.prism(k, &[[-1.7, 0.55], [1.7, 0.55], [2.5, 1.5], [2.3, 2.45], [-2.3, 2.45], [-2.5, 1.5]], -0.6, 0.85, Dab::Second);
    f.go(0.0, 0.0, 0.85).tile(k, [0.0, 1.9, 3.4, 0.16], 0.03, Dab::Black);
    let b = s.back(5.2, 4.8);
    b.pad(k, [0.0, -0.2, 4.6, 4.2], 0.4, 0.3, Dab::Second);
    b.go(0.0, 0.0, 0.4).slits(k, [0.0, 0.3, 3.2, 1.9], 4, Dab::Black);
}

pub fn standard_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Hydraulic);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.36, 0.0);
    let y = |k: &Kit, r: f32| k.s.torso(r).y;
    let (n0, n1) = nape(k);
    k.cone(Vec3::new(0.0, n1, 0.3 * u), Vec3::new(0.0, n0, 0.3 * u), 1.25 * u, 1.7 * u, 8, Dab::Rubber, Dab::Black, W::one(B::Neck));
    casting(k, p, (0.0, 8.4), 0.34, B::Chest, ENDS, &cut);
    // a waist of rubber, whole all the way down, with two rams in it
    let (a, b) = (y(k, 8.1), y(k, 14.4));
    stalk(k, a, b, 0.0, 3.15, 0.34, 7);
    casting(k, p, (14.0, 18.4), 0.26, B::Pelvis, ENDS2, &cut);
    sockets(k, 1.2, 1.1, 1.4);
    if k.clad.chest {
        return;
    }
    let f = Spot::on(&cut(k.s.torso(3.2), 0.0), Side::Front, 0.0, B::Chest, u);
    for side in [-1.0f32, 1.0] {
        // two plates that meet over a dark V
        f.prism(k, &(if side > 0.0 { [[0.55, -3.6], [3.9, -4.1], [5.2, 1.2], [4.9, 2.6], [2.6, 2.9]] } else { [[-0.55, -3.6], [-2.6, 2.9], [-4.9, 2.6], [-5.2, 1.2], [-3.9, -4.1]] }), -0.4, 0.62, Dab::Shell);
        let g = f.go(0.0, 0.0, 0.62);
        g.slits(k, [side * 3.4, -2.4, 1.9, 1.5], 4, Dab::Second);
        g.bar(k, [side * 0.95, -3.3], [side * 2.75, 2.2], 0.30, 0.0, 0.06, Dab::Second);
        // rams, to keep it upright
        let (h, l) = (y(k, 8.0), y(k, 14.6));
        k.piston(Vec3::new(side * 2.4 * u, l, -2.1 * u), Vec3::new(side * 3.0 * u, h, -2.2 * u), 0.46 * u, W::one(B::Pelvis), W::one(B::Chest));
        // skirts, one to a hip
        let o = Spot::on(&cut(k.s.torso(16.2), 0.0), Side::Out, side, B::Pelvis, u);
        o.prism(k, &[[-1.7, -2.5], [1.7, -2.5], [2.2, 0.9], [1.6, 1.7], [-1.6, 1.7], [-2.2, 0.9]], -0.2, 0.55, Dab::Shell);
        o.go(0.0, 0.0, 0.55).text(k, "1", 0.0, 0.0, 1.5, Dab::Second);
    }
    f.prism(k, &[[-0.9, -4.0], [0.9, -4.0], [2.9, 3.1], [-2.9, 3.1]], -0.3, 0.30, Dab::Second);
    f.go(0.0, 0.0, 0.3).slits(k, [0.0, -0.4, 1.3, 3.4], 6, Dab::Black);
    f.go(0.0, 0.0, 0.62).text(k, "HU-1", 3.65, 1.25, 0.56, Dab::Second);
    f.go(0.0, 0.0, 0.62).text(k, &k.serial(4), -3.65, 1.25, 0.56, Dab::Second);
    let h = Spot::on(&cut(k.s.torso(16.0), 0.0), Side::Front, 0.0, B::Pelvis, u);
    h.prism(k, &[[-1.0, -2.7], [1.0, -2.7], [2.5, 1.0], [2.1, 1.8], [-2.1, 1.8], [-2.5, 1.0]], -0.3, 0.50, Dab::Shell);
    h.go(0.0, 0.0, 0.5).bolt(k, 0.0, 0.5, 0.35, Dab::Second);
    // what it carries on its back is only as much as it needs
    let b = Spot::on(&cut(k.s.torso(3.4), 0.0), Side::Back, 0.0, B::Chest, u);
    b.cake(k, [0.0, -0.2], &[[2.0, 2.7, 3.0], [1.5, 3.4, 3.6], [-0.2, 3.7, 3.9]], 0.30, Dab::Shell);
    let g = b.go(0.0, -0.2, 2.0);
    for x in [-1.4f32, 1.4] {
        g.well(k, [x, 0.4, 1.3, 3.0], 0.24, 0.16, Dab::Second, Dab::Black);
        for i in 0..5 { g.slab(k, [x, 1.55 - 0.58 * i as f32, 1.3, 0.20], 0.02, 0.12, Dab::JointDark) }
    }
    g.grab(k, [-1.6, 2.9], [1.6, 2.9], 0.20, 0.55, Dab::Second);
}

pub fn standard_arm(k: &mut Kit) {
    STANDARD.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    if k.clad.sleeve == 0 && !gone(k, 2, 2.6, 0.45) {
        // a guard like the bow of a boat, seen from the front as a wing
        let f = Spot { c: l.shoulder, r: X * side, u: Y, w: W::one(up), e: u };
        let _ = &f;
        let w = [[-1.6f32, 1.9f32], [1.1, 2.75], [2.7, 1.5], [2.3, -1.9], [1.3, -2.3], [-1.2, 0.4]];
        let g = Spot { c: l.shoulder, r: Vec3::NEG_X, u: Y, w: W::one(up), e: u };
        let v: Vec<[f32; 2]> = if side < 0.0 { w.iter().rev().copied().collect() } else { w.iter().map(|q| [-q[0], q[1]]).collect() };
        g.prism(k, &v, -2.15, 2.15, Dab::Shell);
        g.prism(k, &v.iter().map(|q| [q[0] * 0.86 + 0.06 * -side, q[1] * 0.84]).collect::<Vec<_>>(), -2.5, 2.5, Dab::ShellLight);
        let o = Spot { c: l.shoulder + X * side * 2.52 * u, r: Vec3::new(0.0, 0.0, -side), u: Y, w: W::one(up), e: u };
        o.text(k, "HU", 0.0, -0.4, 1.2, Dab::Second);
    }
    k.hub(l.wrist + Y * 0.2 * u, Y, 0.85 * u, 1.0 * u, 8, Dab::Rubber, Dab::Black, W::one(ha));
    if !k.clad.gloves {
        super::nan::hand(k, l.wrist - Y * 0.1 * u, l.hand * 1.02, u, Dab::Second, Dab::Black);
    }
    if k.clad.sleeve < 12 {
        // the forearm is a blade: a second plate over the first, with a point at the elbow
        let o = STANDARD.on(k, 14.2, Side::Out);
        o.prism(k, &[[-1.0, -2.6], [1.0, -2.6], [1.5, 1.6], [0.0, 3.6], [-1.5, 1.6]], -0.3, 0.5, Dab::ShellLight);
        o.go(0.0, 0.0, 0.5).slits(k, [0.0, -0.6, 1.0, 2.0], 4, Dab::Second);
        let _ = fo;
    }
}

pub fn standard_leg(k: &mut Kit) {
    STANDARD_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    let [th, sh, ..] = l.bones;
    if k.clad.legs < 4 && !k.clad.skirt {
        let f = STANDARD_LEG.on(k, 5.4, Side::Front);
        f.slits(k, [0.0, 0.6, 1.5, 0.9], 3, Dab::Second);
        let o = STANDARD_LEG.on(k, 5.6, Side::Out);
        o.prism(k, &[[-1.2, -3.0], [1.2, -3.0], [1.5, 1.8], [0.8, 2.8], [-0.8, 2.8], [-1.5, 1.8]], -0.3, 0.34, Dab::Shell);
        o.go(0.0, 0.0, 0.34).text(k, &k.serial(2), 0.0, 0.6, 1.0, Dab::Second);
        let _ = th;
    }
    if k.clad.legs < 14 {
        // knees that come to a point
        let f = STANDARD_LEG.on(k, 13.2, Side::Front);
        let f = Spot { w: W::one(sh), ..f };
        f.prism(k, &[[-0.9, -1.8], [0.9, -1.8], [1.5, 0.3], [0.7, 2.3], [-0.7, 2.3], [-1.5, 0.3]], -0.5, 0.75, Dab::Shell);
        f.go(0.0, 0.0, 0.75).prism(k, &[[-0.5, -1.2], [0.5, -1.2], [0.8, 0.2], [0.3, 1.4], [-0.3, 1.4], [-0.8, 0.2]], -0.2, 0.26, Dab::Second);
        let b = STANDARD_LEG.on(k, 17.0, Side::Back);
        b.slits(k, [0.0, 0.0, 1.7, 2.4], 5, Dab::Second);
    }
    if !k.clad.shoes {
        k.sole(l.foot, l.wide, 2.2 * u, Dab::Shell);
        // over the ankle, a cuff cut away in front
        let c = Vec3::new(l.ankle.x, l.ankle.y + 0.5 * u, 0.1 * u);
        k.hull(c, Quat::IDENTITY, &[[0.9 * u, 1.35 * u, 1.5 * u, 0.0, 0.0], [0.4 * u, 1.55 * u, 1.75 * u, 0.0, 0.0], [-0.7 * u, 1.75 * u, 2.0 * u, 0.0, 0.0]], 0.4, Dab::Second, &|_| W::one(l.bones[2]));
        let _ = side;
    }
}

pub fn standard_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    coat(c, q, seat, Stuff::Enamel, (0xC8402E, Stuff::Enamel), 0xFF5030, &|x: &Tx, i: Ink| {
        let h = half(x);
        match x.part {
            Part::Torso if h >= 27 => Ink { c: t.second, ..i },
            Part::Torso if h == 13 && x.face != 0 => i.seam(0.4),
            Part::Arm(_) if h >= 33 => Ink { c: t.second, ..i },
            Part::Arm(_) if h == 32 => i.seam(0.4),
            Part::Leg(_) if h >= 41 => Ink { c: t.second, ..i },
            Part::Leg(_) if h == 40 || h == 17 => i.seam(0.4),
            Part::Leg(_) if x.face == 2 && off(x).abs() < 0.3 => i.seam(0.8),
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- martmate: the trainee

const MART: Limbs = Limbs { up: (2.6, 8.4), low: (10.7, 18.6), corner: 0.40, swell: 0.04, end: 0.24, top: Turn::Ball(1.30, Dab::Second), mid: Turn::Ball(1.30, Dab::Second), works: Works::Box };
const MART_LEG: Limbs = Limbs { up: (2.0, 11.3), low: (13.7, 23.4), corner: 0.38, swell: 0.04, end: 0.24, top: Turn::Ball(2.0, Dab::Rubber), mid: Turn::Ball(1.62, Dab::Rubber), works: Works::Box };
/// The white in its stripes.
const CHALK: u32 = 0xEDE8DC;

pub fn martmate_head(k: &mut Kit) {
    let s = Skull::of(k);
    // a rail for tickets, such as runs along the front of a shelf, and the ticket in it
    s.case(k, &[[8.3, 5.0, 2.1, 2.6], [7.8, 5.5, 2.5, 3.0], [0.9, 5.5, 2.5, 3.0], [0.4, 5.0, 2.1, 2.6]], 0.16, 0.0, None);
    s.collar(k, 1.6, 0.6, Dab::Second);
    let f = s.front(4.15, 2.5);
    f.pad(k, [0.0, 0.0, 11.4, 7.2], 0.35, 0.08, Dab::Shell);
    tube(k, &f.go(0.0, 0.0, 0.38), [0.0, 0.0, 10.4, 6.3], 0.0, 1, [2.0, 9.0, 48.0, 29.0]);
    // the lips that hold it, and a tab to pull it out by
    f.go(0.0, 0.0, 0.35).slab(k, [0.0, 3.32, 11.0, 0.50], 0.0, 0.38, Dab::Shell);
    f.go(0.0, 0.0, 0.35).slab(k, [0.0, -3.32, 11.0, 0.50], 0.0, 0.38, Dab::Shell);
    in_colour(k, 0xF2D24A, |k| f.go(0.0, 0.0, 0.36).slab(k, [5.55, 0.4, 0.8, 1.5], 0.0, 0.14, Dab::ShellLight));
    // an awning, as if it might rain in there
    let n = 8;
    let (w, e) = (12.6 / n as f32, s.e);
    let (hi, out, lip) = (10.9f32, 5.6f32, 9.15f32);
    for i in 0..n {
        let x = -6.3 + w * (i as f32 + 0.5);
        let red = i % 2 == 0;
        let lost = gone(k, 30 + i as i64, 2.2, 0.24);
        let from = k.b.v.len();
        let (a, b) = (s.p(-x, hi, -2.6), s.p(-x, lip, -out - 0.4));
        // the roof of it, one strip to a stripe
        k.plate((a + b) * 0.5, Vec3::new(w * e, 0.26 * e, (a - b).length()), Quat::from_rotation_x(-((hi - lip) / (out + 0.4 - 2.6)).atan()), Dab::ShellLight, HEAD);
        // the back of it, down to the rail
        let (c, d) = (s.p(-x, hi, -2.6), s.p(-x, 8.4, 2.7));
        k.plate((c + d) * 0.5, Vec3::new(w * e, 0.26 * e, (c - d).length()), Quat::from_rotation_x(((hi - 8.4) / 5.3).atan()), Dab::ShellLight, HEAD);
        if !lost {
            // and its edge, cut in tongues
            let t = s.front(lip, out + 0.4);
            let h = w * 0.5;
            t.prism(k, &[[x - h, 0.15], [x - h, -0.75], [x - h * 0.55, -1.25], [x + h * 0.55, -1.25], [x + h, -0.75], [x + h, 0.15]], -0.12, 0.12, Dab::ShellLight);
        }
        paint_over(k, from, Dab::ShellLight, col(if red { 0xC23A2E } else { CHALK }));
    }
    for side in [-1.0f32, 1.0] {
        let o = s.side(side, 6.22, 0.0, 0.0);
        in_colour(k, CHALK, |k| o.prism(k, &(if side > 0.0 { [[-2.9, 8.2], [2.9, 8.2], [5.9, 8.9], [5.9, 9.1], [2.6, 10.9], [2.2, 10.9]] } else { [[-2.9, 8.2], [2.9, 8.2], [-2.2, 10.9], [-2.6, 10.9], [-5.9, 9.1], [-5.9, 8.9]] }), -0.14, 0.14, Dab::ShellLight));
        s.side(side, 5.5, 4.4, 0.2).slits(k, [0.0, 0.0, 2.6, 3.4], 5, Dab::Second);
    }
    let b = s.back(4.2, 3.0);
    in_colour(k, CHALK, |k| b.pad(k, [0.0, 0.2, 5.6, 3.4], 0.06, 0.06, Dab::ShellLight));
    for i in 0..15 {
        let wide = [0.10f32, 0.22, 0.14, 0.30][(k.l.seed as usize / (i + 1) + i) % 4];
        b.tile(k, [-2.2 + 0.31 * i as f32, 0.6, wide, 1.9], 0.09, Dab::Black);
    }
    b.go(0.0, 0.0, 0.08).text(k, &k.serial(8), 0.0, -0.9, 0.55, Dab::Black);
}

pub fn martmate_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Box);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.40, 0.04);
    let (n0, n1) = nape(k);
    k.hub(Vec3::new(0.0, (n0 + n1) * 0.5, 0.3 * u), Y, 1.35 * u, n1 - n0, 10, Dab::Second, Dab::SecondDark, W::one(B::Neck));
    casting(k, p, (0.0, 12.4), 0.40, B::Chest, ENDS, &cut);
    casting(k, p, (12.7, 18.9), 0.30, B::Pelvis, ENDS2, &cut);
    sockets(k, 1.25, 1.2, 1.5);
    if k.clad.chest {
        return;
    }
    // a collar, moulded
    let c = Vec3::new(0.0, k.s.shoulder + 0.1 * u, 0.2 * u);
    in_colour(k, CHALK, |k| k.hull(c, Quat::IDENTITY, &[[0.55 * u, 1.9 * u, 1.9 * u, 0.0, 0.0], [0.1 * u, 2.5 * u, 2.4 * u, 0.0, 0.0], [-0.5 * u, 2.6 * u, 2.5 * u, 0.0, 0.0]], 0.5, Dab::ShellLight, &|_| W::one(B::Chest)));
    // the edge of the awning goes round its shoulders too, in tongues
    for (s, n, w) in [(Side::Front, 6, 1.5f32), (Side::Back, 6, 1.5), (Side::Out, 3, 1.4)] {
        for side in if s == Side::Out { &[-1.0f32, 1.0][..] } else { &[1.0f32][..] } {
            let f = Spot::on(&cut(k.s.torso(4.3), 0.0), s, *side, B::Chest, u);
            for i in 0..n {
                let x = w * (i as f32 - (n as f32 - 1.0) * 0.5);
                let h = w * 0.5;
                let n0 = k.b.v.len();
                f.prism(k, &[[x - h, 0.45], [x - h, -0.35], [x - h * 0.5, -0.85], [x + h * 0.5, -0.85], [x + h, -0.35], [x + h, 0.45]], -0.4, 0.14, Dab::ShellLight);
                paint_over(k, n0, Dab::ShellLight, col(if i % 2 == (s == Side::Back) as usize { 0xC23A2E } else { CHALK }));
            }
        }
    }
    let f = Spot::on(&cut(k.s.torso(7.6), 0.0), Side::Front, 0.0, B::Chest, u);
    // who it is. It has said this for eleven years
    in_colour(k, 0xF6F3EA, |k| f.pad(k, [1.9, 0.45, 5.4, 1.75], 0.14, 0.10, Dab::ShellLight));
    f.tint_pot(k, [1.9, 1.05, 5.2, 0.42], 0.16, col(0x2C4A8E));
    f.go(0.0, 0.0, 0.14).text(k, "TRAINEE", 1.9, 0.17, 0.86, Dab::Black);
    // a pocket, with something to write with
    f.pad(k, [-2.6, -0.4, 2.6, 2.7], 0.12, 0.12, Dab::ShellDark);
    in_colour(k, 0x2C4A8E, |k| f.slab(k, [-3.2, 0.7, 0.36, 1.5], 0.08, 0.36, Dab::ShellLight));
    f.slab(k, [-2.6, 0.7, 0.36, 1.1], 0.08, 0.36, Dab::Black);
    // and a pouch for the change
    let h = Spot::on(&cut(k.s.torso(15.6), 0.0), Side::Front, 0.0, B::Pelvis, u);
    h.cake(k, [0.0, -0.3], &[[1.35, 3.0, 1.35], [0.9, 3.5, 1.75], [-0.3, 3.5, 1.75]], 0.24, Dab::Second);
    h.go(0.0, 0.0, 1.3).slab(k, [0.0, 0.75, 6.6, 0.55], -0.3, 0.20, Dab::SecondDark);
    for x in [-1.6f32, 0.0, 1.6] {
        h.go(0.0, 0.0, 1.35).bolt(k, x, 0.75, 0.24, Dab::Joint);
    }
    let q = cut(k.s.torso(14.4), 0.0);
    k.band(&q, 0.16 * u, 0.9 * u, Dab::SecondDark, W::one(B::Pelvis));
    let b = Spot::on(&cut(k.s.torso(8.2), 0.0), Side::Back, 0.0, B::Chest, u);
    for (i, t) in ["ASK ME", "WHERE IT IS"].iter().enumerate() {
        let n = k.b.v.len();
        b.text(k, t, 0.0, 1.0 - 1.5 * i as f32, 1.0, Dab::ShellLight);
        paint_over(k, n, Dab::ShellLight, col(CHALK));
    }
}

pub fn martmate_arm(k: &mut Kit) {
    MART.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, fi, _] = l.upper;
    // a short sleeve, that somebody pressed
    k.hull(l.shoulder, Quat::IDENTITY, &[[1.62 * u, 0.75 * u, 0.85 * u, 0.0, 0.0], [1.20 * u, 1.42 * u, 1.55 * u, 0.0, 0.0], [0.1 * u, 1.72 * u, 1.86 * u, 0.0, 0.0], [-1.3 * u, 1.76 * u, 1.90 * u, 0.0, 0.0]], 0.46, Dab::Shell, &|_| W::one(up));
    let q = MART.cut(k.s.arm(side, 7.9));
    let n = k.b.v.len();
    k.band(&q, 0.14 * u, 0.8 * u, Dab::ShellLight, W::one(up));
    paint_over(k, n, Dab::ShellLight, col(CHALK));
    k.hub(l.wrist + Y * 0.2 * u, Y, 0.95 * u, 1.0 * u, 8, Dab::Second, Dab::SecondDark, W::one(ha));
    if k.made() < 0.0 {
        if !k.clad.gloves {
            k.grip(l.wrist - Y * 0.25 * u, l.hand * 0.94, Dab::Second, Some(Dab::ShellLight));
        }
        return;
    }
    // the other hand they did not give it: it has a gun for prices
    let fore = side * k.made();
    let g = l.hand / 4.35;
    let o = l.wrist - Y * 0.5 * u;
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x * side, y, z * fore) * g;
    let w = W::one(ha);
    in_colour(k, 0xE9B93A, |k| {
        k.block(v(0.0, -1.1, 0.1), Vec3::new(1.6, 2.6, 1.5) * g, rx(-8.0 * fore), 0.3 * g, Dab::ShellLight, w);
        k.block(v(0.0, -3.1, -0.9), Vec3::new(1.7, 1.9, 4.0) * g, Quat::IDENTITY, 0.35 * g, Dab::ShellLight, w);
    });
    k.block(v(0.0, -3.9, -2.2), Vec3::new(1.3, 0.7, 2.2) * g, Quat::IDENTITY, 0.15 * g, Dab::Second, w);
    k.block(v(0.0, -1.7, -1.2), Vec3::new(0.5, 1.4, 0.5) * g, rx(18.0 * fore), 0.12 * g, Dab::Second, W::one(fi));
    // the roll, and the one that is half way out
    in_colour(k, CHALK, |k| k.hub(v(0.0, -2.2, 1.5), X, 1.25 * g, 1.0 * g, 12, Dab::ShellLight, Dab::ShellLight, w));
    k.hub(v(0.0, -2.2, 1.5), X, 0.5 * g, 1.3 * g, 8, Dab::Second, Dab::Second, w);
    let t = Spot { c: v(0.0, -4.4, -3.4), r: Vec3::new(0.0, 0.0, -side), u: Y, w, e: g };
    let t = Spot { c: t.c + X * side * 0.1 * g, ..t };
    in_colour(k, 0xF6F3EA, |k| t.slab(k, [0.0, 0.0, 1.6, 1.0], -0.05, 0.05, Dab::ShellLight));
    t.go(0.0, 0.0, 0.05).text(k, "99", 0.0, 0.0, 0.7, Dab::Black);
    let d = Spot { c: v(0.86, -3.0, -0.9), r: Vec3::new(0.0, 0.0, -side), u: Y, w, e: g };
    d.well(k, [0.0, 0.1, 1.9, 0.8], 0.16, 0.08, Dab::Second, Dab::Black);
    d.light(k, [0.0, 0.1, 1.5, 0.4], 0.05);
    let _ = fo;
}

pub fn martmate_leg(k: &mut Kit) {
    MART_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    if !k.clad.shoes {
        // shoes for standing in
        k.sole(l.foot, l.wide, 2.1 * u, Dab::ShellLight);
        let c = Vec3::new(l.ankle.x, l.sole + 1.1 * u, 0.0);
        // (white rubber round the edge, that they have to keep white)
        let _ = side;
        in_colour(k, CHALK, |k| k.hull(c - Y * 0.52 * u, rx(90.0), &[[0.335 * l.foot, l.wide * 0.475, 0.24 * u, 0.0, 0.0], [-0.50 * l.foot, l.wide * 0.555, 0.24 * u, 0.0, 0.0], [-0.705 * l.foot, l.wide * 0.465, 0.24 * u, 0.0, 0.0]], 0.40, Dab::ShellLight, &|_| W::one(l.bones[2])));
        for i in 0..3 { let y = 1.12 - 0.27 * i as f32; in_colour(k, CHALK, |k| k.plate(c + Vec3::new(0.0, y - 0.05, -(1.0 + 0.62 * i as f32)) * u, Vec3::new(1.5, 0.12, 0.24) * u, rx(23.0), Dab::ShellLight, W::one(l.bones[2]))) }
    }
    if k.clad.legs < 14 {
        let f = MART_LEG.on(k, 12.6, Side::Front);
        f.go(0.0, 0.0, 0.1).cake(k, [0.0, 0.0], &[[0.35, 1.0, 0.9], [0.05, 1.35, 1.25], [-0.6, 1.35, 1.25]], 0.5, Dab::SecondDark);
    }
}

pub fn martmate_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let chalk = Rgb::hex(CHALK);
    let lamp = 0xFF5038;
    coat(c, q, seat, Stuff::Plastic, (0xE9B93A, Stuff::Plastic), lamp, &|x: &Tx, i: Ink| {
        let (h, g) = (half(x), x.gx * 2 + x.sub[0]);
        match x.part {
            // stripes over the shoulders: two of one and two of the other, all the way round
            Part::Torso if h < 9 => if (g / 4) % 2 == 0 { i } else { Ink { c: chalk, ..i } },
            Part::Torso if h >= 25 => Ink { c: t.second, ..i },
            Part::Torso if x.face == 0 && off(x).abs() < 0.3 && h > 9 => i.seam(0.8),
            Part::Arm(_) if h >= 16 => Ink { c: chalk.mix(t.second, 0.14), ..i },
            Part::Arm(_) if x.face % 2 == 1 && !x.inner() && off(x).abs() < 1.0 => Ink { c: chalk, ..i },
            Part::Leg(_) => { let j = Ink { c: t.second, ..i }; if x.face % 2 == 1 && !x.inner() && off(x).abs() < 0.8 { i } else { j } }
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- jasper: tin

/// As round as twelve sides can be.
fn round(q: Sec, _: f32) -> Sec {
    Kit::round(q, 1.0)
}
/// A pipe in folds, from `a` to `b`: how thick, how deep they are, how many. It bends where it is told to.
fn pipe(k: &mut Kit, a: Vec3, b: Vec3, r: f32, deep: f32, n: usize, d: Dab, w: W) {
    let q = along(a - b);
    let long = (a - b).length();
    let p: Vec<(f32, f32)> = (0..=n * 2).map(|i| (long * (0.5 - i as f32 / (n * 2) as f32), if i % 2 == 0 { r - deep } else { r })).collect();
    k.lathe((a + b) * 0.5, q, &p, 10, d, w);
}
/// A row of rivets round something at a cross-section.
fn rivets(k: &mut Kit, q: &Sec, n: usize, r: f32, w: B) {
    let ring = q.ring(0.0);
    for i in 0..n {
        let t = i as f32 / n as f32 * 12.0;
        let (a, b) = (ring[t as usize % 12], ring[(t as usize + 1) % 12]);
        let c = a.lerp(b, t.fract());
        let out = Vec3::new(c.x - q.cx, 0.0, c.z - q.cz - (q.hb - q.hf) * 0.5);
        if !gone(k, 400 + i as i64 + (q.y * 3.0) as i64, 1.2, 0.16) {
            k.bolt(c, out, r, Dab::Trim, W::one(w));
        }
    }
}

pub fn jasper_head(k: &mut Kit) {
    let s = Skull::of(k);
    let e = s.e;
    s.case(k, &[[10.2, 2.2, 2.2, 2.2], [9.7, 3.5, 3.5, 3.5], [8.8, 4.45, 4.45, 4.45], [8.3, 4.75, 4.75, 4.75], [1.1, 4.75, 4.75, 4.75], [0.5, 4.3, 4.3, 4.3]], 0.52, 0.06, None);
    s.collar(k, 2.1, 0.7, Dab::Joint);
    let ring = |y: f32, r: f32| Sec { y: s.o.y + y * e, cx: 0.0, cz: s.o.z, hw: r * e, hf: r * e, hb: r * e, ch: r * 0.52 * e, bu: r * 0.06 * e };
    k.band(&ring(8.25, 4.75), 0.14 * e, 0.62 * e, Dab::ShellDark, HEAD);
    k.band(&ring(1.35, 4.75), 0.14 * e, 0.62 * e, Dab::ShellDark, HEAD);
    rivets(k, &Sec { y: s.o.y + 8.25 * e, ..ring(8.25, 4.9) }, 18, 0.20 * e, B::Head);
    rivets(k, &Sec { y: s.o.y + 1.35 * e, ..ring(1.35, 4.9) }, 18, 0.20 * e, B::Head);
    // two dials. They were for pressure, and for heat
    for side in [-1.0f32, 1.0] {
        let f = s.front(5.35, 3.6).go(-side * 2.42, 0.0, 0.0);
        f.cup(k, 0.0, 0.0, [2.25, 2.25], [-1.0, 1.35], 14, Dab::Trim, Dab::Black);
        f.cup(k, 0.0, 0.0, [2.38, 2.38], [1.0, 1.42], 14, Dab::Trim, Dab::Trim);
        lens(k, &f.go(0.0, 0.0, 1.43), [0.0, 0.0], [1.98, 1.98], 0.22, 14, [if side > 0.0 { 13.0 } else { 39.0 }, 16.0, 11.6, 11.6]);
        // what it hears with
        let o = s.side(side, 4.75, 4.6, 0.2);
        o.cup(k, 0.0, 0.0, [1.5, 1.35], [-0.3, 0.5], 6, Dab::Trim, Dab::Trim);
        o.knob(k, 0.0, 0.0, 0.62, 0.4, 1.3, 8, Dab::Joint, Dab::JointDark);
        o.knob(k, 0.0, 0.0, 1.0, 1.2, 1.55, 8, Dab::Trim, Dab::Trim);
    }
    // and a grille, with the fire behind it
    let f = s.front(2.45, 4.98);
    f.pad(k, [0.0, 0.0, 5.0, 1.9], 0.24, 0.22, Dab::ShellDark);
    tube(k, &f.go(0.0, 0.0, 0.27), [0.0, 0.0, 4.4, 1.4], 0.0, 1, [8.0, 34.0, 36.0, 12.0]);
    for i in 0..7 {
        f.slab(k, [-1.92 + 0.64 * i as f32, 0.0, 0.22, 1.5], 0.22, 0.50, Dab::JointDark);
    }
    // the valve on top, that says when it has had enough
    let t = s.p(0.0, 10.1, 0.0);
    k.cone(t + Y * 0.9 * e, t, 0.72 * e, 1.0 * e, 8, Dab::Trim, Dab::Trim, HEAD);
    k.rod(t + Y * 1.9 * e, t, 0.26 * e, Dab::Joint, HEAD);
    k.hub(t + Y * 1.7 * e, Y, 1.35 * e, 0.34 * e, 10, Dab::Own, Dab::Own, HEAD);
    for i in 0..4 {
        let q = Quat::from_rotation_y(i as f32 * std::f32::consts::FRAC_PI_2);
        k.plate(t + Y * 1.7 * e + q * Vec3::new(0.0, 0.0, 1.35 * e), Vec3::new(0.5, 0.42, 0.42) * e, q, Dab::Own, HEAD);
    }
    k.lathe(s.p(3.1, 9.9, 1.6), rz(-20.0), &[(1.3 * e, 0.34 * e), (1.0 * e, 0.62 * e), (0.0, 0.62 * e), (-0.2 * e, 0.4 * e), (-0.9 * e, 0.4 * e)], 8, Dab::Trim, HEAD);
    let b = s.back(5.0, 4.75);
    b.pad(k, [0.0, 0.0, 3.6, 4.4], 0.18, 0.2, Dab::ShellDark);
    b.corners(k, [0.0, 0.0, 2.7, 3.5], 0.2, Dab::Trim);
}

pub fn jasper_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Clock);
    }
    let p = Part::Torso;
    let (n0, n1) = nape(k);
    let y = |k: &Kit, r: f32| k.s.torso(r).y;
    pipe(k, Vec3::new(0.0, n1, 0.3 * u), Vec3::new(0.0, n0, 0.3 * u), 1.9 * u, 0.32 * u, 3, Dab::JointDark, W::one(B::Neck));
    casting(k, p, (0.0, 11.4), 0.30, B::Chest, ENDS, &round);
    // a strap of iron where the two halves of it meet
    let a = y(k, 11.6);
    let q = round(k.s.torso(11.8), 0.0);
    k.band(&Sec { y: a, ..q }, 0.10 * u, 1.1 * u, Dab::JointDark, W::one(B::Spine));
    casting(k, p, (12.2, 19.0), 0.28, B::Pelvis, ENDS, &round);
    sockets(k, 1.5, 1.25, 1.4);
    if k.clad.chest {
        return;
    }
    for (r, n) in [(1.7f32, 22), (10.6, 22)] {
        let q = round(k.s.torso(r), 0.0);
        k.band(&q, 0.09 * u, 0.72 * u, Dab::ShellDark, W::one(B::Chest));
        rivets(k, &Sec { hw: q.hw + 0.09 * u, hf: q.hf + 0.09 * u, hb: q.hb + 0.09 * u, ..q }, n, 0.20 * u, B::Chest);
    }
    let q = round(k.s.torso(13.4), 0.0);
    rivets(k, &q, 18, 0.18 * u, B::Pelvis);
    let f = Spot::on(&round(k.s.torso(6.0), 0.0), Side::Front, 0.0, B::Chest, u);
    // the fire door. There is a window in it, and it is best not to look
    f.cake(k, [0.0, -0.3], &[[0.62, 2.05, 2.45], [0.38, 2.45, 2.85], [-0.6, 2.45, 2.85]], 0.46, Dab::ShellDark);
    let g = f.go(0.0, 0.0, 0.62);
    g.cake(k, [0.0, 0.25], &[[0.22, 1.18, 1.05], [0.0, 1.35, 1.22]], 0.5, Dab::Trim);
    g.pie(k, [0.0, 0.25], [0.0, 0.98], [0.0, 360.0], 0.24, Dab::Glow, WHITE);
    for x in [-0.42f32, 0.0, 0.42] {
        g.slab(k, [x, 0.25, 0.13, 1.8], 0.22, 0.34, Dab::JointDark);
    }
    g.slits(k, [0.0, -1.75, 2.0, 0.9], 3, Dab::Black);
    for y in [1.2f32, -1.6] {
        f.slab(k, [-2.7, y - 0.3, 1.2, 0.62], 0.1, 0.60, Dab::Trim);
        f.knob(k, -3.1, y - 0.3, 0.42, 0.0, 0.72, 6, Dab::Trim, Dab::Trim);
    }
    f.bar(k, [2.0, -0.3], [3.6, -0.3], 0.40, 0.3, 0.85, Dab::Trim);
    f.knob(k, 2.4, -0.3, 0.46, 0.4, 1.0, 8, Dab::Joint, Dab::Joint);
    // where it wore through somebody put a piece of a tea tin over it, and it has never minded
    let o = Spot::on(&round(k.s.torso(7.4), 0.0), Side::Back, 0.0, B::Chest, u).go(1.2, 0.0, 0.05);
    in_colour(k, 0xA8382E, |k| o.pad(k, [0.0, 0.0, 4.6, 3.3], 0.14, 0.14, Dab::ShellLight));
    o.go(0.0, 0.0, 0.14).tint_pot(k, [0.0, -0.95, 4.2, 0.5], 0.02, col(0xD8B45A));
    let n = k.b.v.len();
    o.go(0.0, 0.0, 0.14).text(k, "TEA", -0.2, 0.35, 1.5, Dab::ShellLight);
    paint_over(k, n, Dab::ShellLight, col(0xE8D8A0));
    o.go(0.0, 0.0, 0.14).corners(k, [0.0, 0.0, 4.0, 2.7], 0.17, Dab::Trim);
    let o = Spot::on(&round(k.s.torso(3.6), 0.0), Side::Back, 0.0, B::Chest, u);
    in_colour(k, 0xC8A050, |k| o.pad(k, [0.0, 0.0, 5.4, 1.5], 0.10, 0.3, Dab::ShellLight));
    o.go(0.0, 0.0, 0.10).text(k, "NO 1 OF 1", 0.0, 0.0, 0.62, Dab::Black);
}

pub fn jasper_arm(k: &mut Kit) {
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    let p = Part::Arm(side as i8);
    if shell::open(&k.l) {
        k.arm_frame(Works::Clock);
    }
    let v = |r: f32| Vec3::new(l.x, k.s.arm(side, r).y, 0.0);
    let (a, b, c) = (v(3.4), v(9.2), v(10.4));
    k.ball(l.shoulder, Vec3::splat(1.75 * u), Dab::ShellDark, W::one(up));
    k.collar(l.shoulder - Y * 1.35 * u, Y, 1.45 * u, 0.55 * u, Dab::Trim, W::one(up));
    pipe(k, a, b, 1.30 * u, 0.30 * u, 6, Dab::JointDark, W::one(up));
    k.ball(l.elbow, Vec3::splat(1.18 * u), Dab::ShellDark, W::one(fo));
    let _ = c;
    // a cuff like the end of a gutter
    casting(k, p, (10.9, 18.7), 0.10, fo, ENDS, &round);
    let q = round(k.s.arm(side, 18.2), 0.0);
    k.band(&q, 0.12 * u, 0.6 * u, Dab::ShellDark, W::one(fo));
    let q = round(k.s.arm(side, 11.6), 0.0);
    k.band(&q, 0.10 * u, 0.6 * u, Dab::Trim, W::one(fo));
    if k.clad.sleeve < 12 {
        rivets(k, &round(k.s.arm(side, 14.4), 0.0), 8, 0.17 * u, fo);
    }
    k.hub(l.wrist, Y, 0.8 * u, 1.6 * u, 8, Dab::Joint, Dab::JointDark, W::one(ha));
    if !k.clad.gloves {
        pincer(k, l.wrist - Y * 0.2 * u, l.hand * 1.04, Dab::Joint, Dab::JointDark);
    }
}

pub fn jasper_leg(k: &mut Kit) {
    let (l, u, side) = (k.leg(), k.k, k.side());
    let [th, sh, ft, toe] = l.bones;
    let p = Part::Leg(side as i8);
    if shell::open(&k.l) {
        k.leg_frame(Works::Clock);
    }
    let v = |r: f32| { let q = k.s.leg(side, r); Vec3::new(q.cx, q.y, 0.0) };
    let (a, b, c) = (v(1.0), v(3.0), v(11.6));
    k.ball(a, Vec3::splat(1.95 * u), Dab::ShellDark, W::one(th));
    k.collar(v(2.8), Y, 1.75 * u, 0.6 * u, Dab::Trim, W::one(th));
    pipe(k, b, c, 1.62 * u, 0.34 * u, 8, Dab::JointDark, W::one(th));
    k.ball(v(12.6), Vec3::splat(1.55 * u), Dab::ShellDark, W::one(sh));
    casting(k, p, (13.9, 23.4), 0.10, sh, ENDS, &round);
    for r in [14.6f32, 22.7] {
        k.band(&round(k.s.leg(side, r), 0.0), 0.10 * u, 0.62 * u, if r < 20.0 { Dab::Trim } else { Dab::ShellDark }, W::one(sh));
    }
    if k.clad.legs < 14 {
        rivets(k, &round(k.s.leg(side, 18.6), 0.0), 10, 0.18 * u, sh);
        let f = Spot::on(&round(k.s.leg(side, 13.0), 0.0), Side::Front, side, sh, u);
        f.cake(k, [0.0, 0.2], &[[0.62, 0.7, 0.7], [0.4, 1.15, 1.15], [-0.4, 1.2, 1.2]], 0.55, Dab::Trim);
    }
    if !k.clad.shoes {
        // two flat irons. They were what there was
        let on = W::mix(ft, toe, 0.35);
        let t = Spot { c: Vec3::new(l.ankle.x, l.sole, 0.0), r: X, u: Vec3::NEG_Z, w: on, e: u };
        let (w, f, h) = (l.wide / u * 0.5, l.foot / u * 0.72, l.foot / u * 0.32);
        let plan = |g: f32| -> Vec<[f32; 2]> { [[-0.80, -1.0], [0.80, -1.0], [1.0, -0.72], [1.0, 0.10], [0.62, 0.66], [0.0, 1.0], [-0.62, 0.66], [-1.0, 0.10], [-1.0, -0.72], [0.0, -1.0]].iter().take(9).map(|q| [q[0] * w * g, if q[1] > 0.0 { q[1] * f } else { q[1] * h } * g]).collect() };
        t.prism(k, &plan(1.0), 0.0, 0.62, Dab::JointDark);
        t.prism(k, &plan(0.86), 0.62, 1.25, Dab::ShellDark);
        k.lathe(Vec3::new(l.ankle.x, l.sole + 1.9 * u, 0.25 * u), Quat::IDENTITY, &[(1.0 * u, 0.95 * u), (0.0, 1.0 * u), (-0.75 * u, 1.4 * u)], 10, Dab::Trim, W::one(ft));
        k.rod(l.ankle + Y * 2.2 * u, l.ankle - Y * 0.9 * u, 0.62 * u, Dab::JointDark, W::one(ft));
        // the handle is still on. It is where the ankle turns, and it is worn just as handles are
        let z = l.foot * 0.44;
        k.rod(Vec3::new(l.ankle.x, l.sole + 1.1 * u, -z), Vec3::new(l.ankle.x, l.sole + 2.75 * u, -z * 0.92), 0.26 * u, Dab::Trim, on);
        k.rod(Vec3::new(l.ankle.x, l.sole + 2.75 * u, -z * 1.08), Vec3::new(l.ankle.x, l.sole + 2.75 * u, -0.5 * u), 0.46 * u, Dab::Own, on);
    }
}

pub fn jasper_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let bloom = Rgb::hex(0x9CC8B4);
    let seed = q.seed;
    coat(c, q, seat, Stuff::Metal, (0x8E2F28, Stuff::Enamel), 0xFFA040, &|x: &Tx, i: Ink| {
        let (h, g) = (half(x), x.gx * 2 + x.sub[0]);
        // copper gone green, and paler where it has run
        let n = crate::noise::tile_value(seed ^ 0x7EA1, g as f32 / 5.0, h as f32 / 9.0, 64);
        let i = Ink { s: Stuff::Enamel, c: if n > 0.66 { i.c.mix(bloom, 0.55) } else if n < 0.22 { i.c.mix(Rgb::hex(0x6E5A44), 0.30) } else { i.c }, ..i };
        match x.part {
            Part::Torso if x.face % 2 == 1 && off(x).abs() < 0.3 => i.seam(0.4),
            Part::Torso if h == 18 && x.face != 0 => i.seam(0.8),
            Part::Head if x.face == 2 && off(x).abs() < 0.3 => i.seam(0.5),
            Part::Leg(_) | Part::Arm(_) if x.face == 2 && off(x).abs() < 0.3 => i.seam(0.5),
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- t5: four hundred accidents

const T5: Limbs = Limbs { up: (2.4, 8.5), low: (10.6, 18.8), corner: 0.50, swell: 0.07, end: 0.26, top: Turn::Ball(1.75, Dab::Rubber), mid: Turn::Ball(1.32, Dab::Rubber), works: Works::Hydraulic };
const T5_LEG: Limbs = Limbs { up: (1.8, 11.2), low: (13.8, 23.8), corner: 0.50, swell: 0.07, end: 0.28, top: Turn::Ball(2.2, Dab::Rubber), mid: Turn::Ball(1.62, Dab::Rubber), works: Works::Hydraulic };

pub fn t5_head(k: &mut Kit) {
    let s = Skull::of(k);
    // bald, and as much of a face as it takes to find out what happens to faces
    let slices = [[9.9, 1.9, 1.9, 2.4], [9.4, 3.1, 3.2, 3.9], [8.2, 4.05, 4.3, 5.0], [6.2, 4.35, 4.75, 5.3], [4.4, 4.25, 4.75, 4.7], [3.3, 3.98, 4.70, 4.1], [2.1, 3.52, 4.45, 3.3], [1.0, 2.8, 4.0, 2.6], [0.4, 2.1, 3.2, 2.1]];
    s.case(k, &slices, 0.50, 0.075, Some((3.3, 1.0, true)));
    s.mask(k, &slices, 0.50, 0.075, (3.3, 1.0, true), 7.4, [0.0, 33.0, 52.0, 16.2]);
    s.collar(k, 1.9, 0.7, Dab::Rubber);
    let f = s.front(5.3, 4.72);
    for side in [-1.0f32, 1.0] {
        // eyes are a thing for a camera to find, quartered, and they turn
        let g = f.go(-side * 2.05, 0.35, 0.10).yaw(side * 7.0);
        g.cup(k, 0.0, 0.0, [1.72, 1.62], [-0.5, 0.30], 14, Dab::ShellDark, Dab::Black);
        lens(k, &g.go(0.0, 0.0, 0.32), [0.0, 0.0], [1.52, 1.52], 0.20, 14, [if side > 0.0 { 13.0 } else { 39.0 }, 18.0, 11.0, 11.0]);
        let o = s.side(side, 4.42, 5.9, 0.4);
        o.cup(k, 0.0, 0.3, [2.0, 1.9], [-0.5, 0.16], 14, Dab::Shell, Dab::Shell);
        o.target(k, 0.0, 0.3, 1.62, 0.20, Dab::ShellLight);
    }
    // a nose for breaking, and a brow
    f.prism(k, &[[-0.75, -1.75], [0.75, -1.75], [0.45, 0.4], [0.28, 1.1], [-0.28, 1.1], [-0.45, 0.4]], -0.3, 0.42, Dab::Shell);
    f.slab(k, [0.0, 2.35, 6.3, 0.62], -0.75, 0.10, Dab::Shell);
    let b = s.back(5.2, 5.35);
    b.pad(k, [0.0, 0.0, 4.0, 4.6], 0.12, 0.36, Dab::Second);
    b.go(0.0, 0.0, 0.12).corners(k, [0.0, 0.0, 2.9, 3.5], 0.24, Dab::JointDark);
    b.go(0.0, 0.0, 0.12).text(k, "T5", 0.0, 0.0, 1.5, Dab::Black);
    let t = s.top(9.9, 0.2);
    t.target(k, 0.0, 0.2, 1.3, 0.09, Dab::ShellLight);
}

/// A seam that has been sewn up with wire: a line, and staples across it.
fn sewn(k: &mut Kit, f: &Spot, a: [f32; 2], b: [f32; 2], n: usize, long: f32) {
    f.bar(k, a, b, 0.12, -0.02, 0.04, Dab::Black);
    let d = Vec2::new(b[0] - a[0], b[1] - a[1]).normalize_or(Vec2::X);
    let v = Vec2::new(-d.y, d.x) * long * 0.5;
    for i in 0..n {
        let c = Vec2::from(a).lerp(Vec2::from(b), (i as f32 + 0.5) / n as f32);
        if !gone(k, 800 + i as i64, 1.6, 0.2) {
            f.bar(k, [c.x - v.x, c.y - v.y], [c.x + v.x, c.y + v.y], 0.13, 0.0, 0.13, Dab::Joint);
        }
    }
}

pub fn t5_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Hydraulic);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.48, 0.05);
    let y = |k: &Kit, r: f32| k.s.torso(r).y;
    let (n0, n1) = nape(k);
    // a neck of rubber and plates, for measuring how far it was thrown
    let on = |t: f32| W::mix(B::Neck, B::Chest, t * 1.4 - 0.4);
    k.bellows(Vec3::new(0.0, n1, 0.3 * u), Vec3::new(0.0, n0, 0.3 * u), 1.72 * u, 0.42 * u, 3, &on);
    casting(k, p, (0.0, 9.6), 0.36, B::Chest, ENDS, &cut);
    let (a, b) = (y(k, 9.4), y(k, 12.6));
    stalk(k, a, b, 0.0, 3.55, 0.34, 4);
    casting(k, p, (12.2, 19.6), 0.32, B::Pelvis, ENDS, &cut);
    sockets(k, 1.4, 1.2, 1.6);
    if k.clad.chest {
        return;
    }
    let f = Spot::on(&cut(k.s.torso(4.4), 0.0), Side::Front, 0.0, B::Chest, u);
    f.target(k, 0.0, 0.6, 2.05, 0.05, Dab::ShellLight);
    sewn(k, &f, [-4.4, -2.0], [1.4, -3.0], 9, 0.95);
    sewn(k, &f, [3.1, 2.6], [4.4, -2.6], 7, 0.85);
    f.text(k, "T5", -3.7, 2.5, 1.1, Dab::Black);
    f.text(k, &k.serial(3), 3.6, -3.5, 0.72, Dab::Black);
    let h = Spot::on(&cut(k.s.torso(15.6), 0.0), Side::Front, 0.0, B::Pelvis, u);
    sewn(k, &h, [-3.4, 1.4], [3.6, 0.9], 10, 0.9);
    h.text(k, "LAP BELT", 0.0, -0.4, 0.62, Dab::Black);
    for side in [-1.0f32, 1.0] {
        let o = Spot::on(&cut(k.s.torso(15.8), 0.0), Side::Out, side, B::Pelvis, u);
        o.target(k, 0.0, 0.0, 1.5, 0.05, Dab::ShellLight);
    }
    // what it remembers: eighty bundles of five, and it could tell one what each of them was
    let b = Spot::on(&cut(k.s.torso(4.9), 0.0), Side::Back, 0.0, B::Chest, u);
    b.tally(k, [0.35, 0.2, 7.6, 6.6], (10, 8), Dab::Black);
    // what they read it with, cut through on the day the money stopped
    let c = |x: f32, r: f32, z: f32| { let q = k.s.torso(r); Vec3::new(x * u, q.y, q.hb + z * u) };
    let (e0, e1, e2, e3, e4) = (Vec3::new(-0.6 * u, n0 + 1.3 * u, 1.9 * u), c(-3.6, 0.8, 0.5), c(-4.3, 6.0, 0.4), c(-3.8, 12.0, 1.0), c(-3.2, 16.4, 1.1));
    let w = |t: f32| if t < 0.55 { W::one(B::Chest) } else { W::mix(B::Chest, B::Pelvis, (t - 0.55) * 3.0) };
    k.hose(&[e0, e1, e2, e3, e4], 0.55 * u, Dab::Rubber, &w);
    for (i, d) in [(-0.35f32, 0.1f32), (0.3, 0.2), (0.0, -0.25), (0.35, -0.2)].iter().enumerate() {
        let o = e4 + Vec3::new(d.0, 0.0, d.1) * u;
        k.cable(&[o + Y * 0.6 * u, o - Y * 0.4 * u, o + Vec3::new(d.0 * 1.6, -1.2 - 0.3 * i as f32, d.1 * 2.0) * u, o + Vec3::new(d.0 * 2.6, -1.9 - 0.4 * i as f32, d.1) * u], 0.13 * u, i, &|_| W::one(B::Pelvis));
    }
    for r in [1.2f32, 7.0] {
        let q = k.s.torso(r);
        k.collar(Vec3::new(if r < 5.0 { -3.7 } else { -4.25 } * u, q.y, q.hb + 0.35 * u), Y, 0.72 * u, 0.5 * u, Dab::JointDark, W::one(B::Chest));
    }
}

pub fn t5_arm(k: &mut Kit) {
    T5.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, _, ha, ..] = l.upper;
    k.ball(l.wrist + Y * 0.1 * u, Vec3::splat(0.92 * u), Dab::Rubber, W::one(ha));
    if !k.clad.gloves {
        mitten(k, l.wrist - Y * 0.25 * u, l.hand * 0.98, Dab::Shell, Dab::ShellDark);
    }
    // a cap that has been changed more often than the rest of it
    let odd = k.l.seed % 3 == 0;
    if k.clad.sleeve == 0 {
        k.hull(l.shoulder, Quat::IDENTITY, &[[1.95 * u, 1.1 * u, 1.2 * u, 0.0, 0.0], [1.35 * u, 1.75 * u, 1.9 * u, 0.0, 0.0], [-0.2 * u, 2.0 * u, 2.15 * u, 0.0, 0.0], [-0.9 * u, 1.85 * u, 2.0 * u, 0.0, 0.0]], 0.55, if odd { Dab::Second } else { Dab::Shell }, &|_| W::one(up));
        let o = Spot { c: l.shoulder + X * side * 2.0 * u + Y * 0.1 * u, r: Vec3::new(0.0, 0.0, -side), u: Y, w: W::one(up), e: u };
        o.target(k, 0.0, 0.2, 1.05, 0.08, Dab::ShellLight);
    }
    if k.clad.sleeve < 9 {
        let o = T5.on(k, 5.6, Side::Out);
        sewn(k, &o, [-1.2, 0.3], [1.3, -0.5], 4, 0.8);
    }
    if k.clad.sleeve < 12 {
        let o = T5.on(k, 13.8, Side::Out);
        o.text(k, &k.serial(3), 0.0, 0.8, 0.85, Dab::Black);
        let f = T5.on(k, 14.6, Side::Front);
        sewn(k, &f, [-0.6, 1.8], [0.5, -1.7], 5, 0.75);
    }
}

pub fn t5_leg(k: &mut Kit) {
    T5_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    let [th, sh, ..] = l.bones;
    if k.clad.legs < 4 && !k.clad.skirt {
        let o = T5_LEG.on(k, 5.4, Side::Out);
        o.text(k, "LEG", 0.0, 1.6, 0.8, Dab::Black);
        o.text(k, if side > 0.0 { "R" } else { "L" }, 0.0, 0.2, 1.4, Dab::Black);
        let f = T5_LEG.on(k, 7.4, Side::Front);
        sewn(k, &f, [-1.5, 0.4], [1.5, -0.5], 5, 0.9);
    }
    if k.clad.legs < 14 {
        // the block in the knee, that says what it was hit with
        let c = Vec3::new(k.s.leg(side, 12.5).cx, l.knee.y, 0.0);
        k.block(c - Vec3::Z * 1.35 * u, Vec3::new(2.1, 1.9, 1.1) * u, Quat::IDENTITY, 0.25 * u, Dab::JointDark, W::one(sh));
        let f = Spot { c: c - Vec3::Z * 1.92 * u, r: Vec3::NEG_X, u: Y, w: W::one(sh), e: u };
        f.corners(k, [0.0, 0.0, 1.3, 1.1], 0.2, Dab::Joint);
        let o = T5_LEG.on(k, 17.4, Side::Out);
        o.target(k, 0.0, 0.0, 1.15, 0.06, Dab::ShellLight);
        let b = T5_LEG.on(k, 17.0, Side::Back);
        sewn(k, &b, [-0.9, 1.7], [0.7, -2.0], 5, 0.8);
        let _ = th;
    }
    k.ball(l.ankle, Vec3::splat(1.05 * u), Dab::Rubber, W::one(l.bones[2]));
    if !k.clad.shoes {
        // somebody gave it shoes, because the results were different with shoes
        k.sole(l.foot, l.wide, 2.0 * u, Dab::Rubber);
        let c = Vec3::new(l.ankle.x, l.sole + 1.6 * u, -0.9 * u);
        for i in 0..3 {
            k.plate(c + Vec3::new(0.0, -0.22 * i as f32, -0.62 * i as f32) * u, Vec3::new(1.5, 0.12, 0.2) * u, rx(20.0), Dab::ShellLight, W::one(l.bones[2]));
        }
    }
}

pub fn t5_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    coat(c, q, seat, Stuff::Plastic, (0x2A2A2C, Stuff::Rubber), 0xFF5030, &|x: &Tx, i: Ink| {
        let (h, g) = (half(x), x.gx * 2 + x.sub[0]);
        // panels out of other dummies, that were yellower, or paler, or had been somebody else's
        let patch = |i: Ink, a: i32, b: i32, k: i64| { let v = crate::rng::hash01(seed, &[a as i64, b as i64, k]); if v < 0.17 { Ink { c: t.second, ..i } } else if v < 0.36 { Ink { c: i.c.mix(Rgb::hex(0xF2D88A), 0.55), ..i } } else { i } };
        match x.part {
            Part::Torso => { let (a, b) = (g / 22, h / 10); let e = (g % 22 == 0 || h % 10 == 0) as i32; patch(i, a, b, 1).seam(if e == 1 { 0.5 } else { 9.0 }) }
            Part::Arm(_) | Part::Leg(_) => { let b = (h + 3) / 13; patch(i, x.face as i32 / 2, b, 2).seam(if (h + 3) % 13 == 0 { 0.6 } else { 9.0 }) }
            Part::Head if x.face == 2 && off(x).abs() < 0.3 => i.seam(0.5),
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- m1: the dummy

const M1: Limbs = Limbs { up: (2.2, 9.0), low: (9.9, 19.0), corner: 0.50, swell: 0.08, end: 0.14, top: Turn::Nothing, mid: Turn::Ball(1.02, Dab::ShellDark), works: Works::Box };
const M1_LEG: Limbs = Limbs { up: (0.8, 12.0), low: (12.9, 24.4), corner: 0.50, swell: 0.08, end: 0.14, top: Turn::Ball(1.9, Dab::ShellDark), mid: Turn::Ball(1.45, Dab::ShellDark), works: Works::Box };

pub fn m1_head(k: &mut Kit) {
    let s = Skull::of(k);
    // an egg. Whoever made it had thought about a face, and left the place where it would have gone
    let slices = [[9.4, 1.5, 1.4, 1.9], [8.9, 2.65, 2.6, 3.4], [7.8, 3.45, 3.6, 4.3], [6.2, 3.80, 4.15, 4.55], [4.5, 3.70, 4.25, 4.10], [2.9, 3.20, 4.05, 3.20], [1.5, 2.45, 3.55, 2.30], [0.5, 1.6, 2.7, 1.6]];
    // (the front of it is one smooth piece, and what there is in there shines through)
    let all = (9.4, 0.5, false);
    s.case(k, &slices, 0.50, 0.085, Some(all));
    s.mask(k, &slices, 0.50, 0.085, all, 7.8, [0.0, 0.0, 52.0, 52.0]);
    s.collar(k, 1.25, 0.35, Dab::Joint);
    // a screw at the back, for hair that was never delivered
    let b = s.back(7.6, 4.35).lean(20.0);
    b.cup(k, 0.0, 0.0, [0.5, 0.42], [-0.1, 0.22], 8, Dab::Joint, Dab::JointDark);
    b.tile(k, [0.0, 0.0, 0.62, 0.12], 0.24, Dab::Black);
}

pub fn m1_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Box);
    }
    let p = Part::Torso;
    let cut = |q: Sec, r: f32| Kit::cast(q, if r < 1.5 { 0.58 } else { 0.46 }, 0.05);
    let (n0, n1) = nape(k);
    k.cone(Vec3::new(0.0, n1, 0.3 * u), Vec3::new(0.0, n0 - 0.3 * u, 0.2 * u), 1.05 * u, 1.45 * u, 12, Dab::Shell, Dab::ShellDark, W::one(B::Neck));
    // the two halves of it stand on a peg, and there is daylight between them
    casting(k, p, (0.0, 10.3), 0.16, B::Chest, ENDS, &cut);
    casting(k, p, (11.45, 20.0), 0.16, B::Pelvis, ENDS, &cut);
    let (a, b) = (k.s.torso(10.2).y, k.s.torso(11.6).y);
    k.rod(Vec3::new(0.0, a, 0.0), Vec3::new(0.0, b, 0.0), 0.62 * u, Dab::Joint, W::one(B::Spine));
    for (y, w) in [(a, B::Chest), (b, B::Pelvis)] { k.hub(Vec3::new(0.0, y, 0.0), Y, 1.5 * u, 0.24 * u, 12, Dab::JointDark, Dab::Joint, W::one(w)) }
    sockets(k, 1.0, 1.0, 1.4);
    // the plate an arm locks on to: a quarter turn, and it is off
    for side in [-1.0f32, 1.0] {
        let y = k.s.arm_at(side).joint;
        let r = row_at(k, p, y);
        let o = Spot::on(&cut(k.s.torso(r), r), Side::Out, side, B::Chest, u);
        o.cup(k, 0.0, 0.0, [1.10, 1.0], [-0.4, 0.16], 12, Dab::JointDark, Dab::JointDark);
    }
    if k.clad.chest {
        return;
    }
    let f = Spot::on(&cut(k.s.torso(17.6), 17.6), Side::Out, -1.0, B::Pelvis, u);
    f.cup(k, 0.4, 0.4, [0.62, 0.55], [-0.1, 0.12], 10, Dab::Joint, Dab::Black);
    // nobody took the pins out after the last fitting. It did not like to say
    for (i, (r, x, back)) in [(2.2f32, -3.0f32, false), (3.1, -3.35, false), (4.0, -3.55, false), (14.2, 2.5, false), (14.9, 2.75, false), (16.0, -2.4, true), (2.6, 2.6, true)].into_iter().enumerate() {
        if gone(k, 50 + i as i64, 1.4, 0.2) { continue }
        let q = cut(k.s.torso(r), r);
        let s = Spot::on(&q, if back { Side::Back } else { Side::Front }, 0.0, if r < 11.0 { B::Chest } else { B::Pelvis }, u);
        let (a, b) = (s.at(x, 0.0, -0.45), s.at(x + 0.10, 0.12, 0.42));
        k.rod(a, b, 0.05 * u, Dab::Joint, s.w);
        in_colour(k, [0xC2362C, 0xEFE9DA, 0x3A5E9E, 0xD8A636][i % 4], |k| k.ball(b, Vec3::splat(0.17 * u), Dab::ShellLight, s.w));
    }
    let b = Spot::on(&cut(k.s.torso(3.6), 3.6), Side::Back, 0.0, B::Chest, u);
    b.text(k, "M1", 0.0, 0.4, 0.95, Dab::ShellDark);
    b.text(k, "PROPERTY OF THE SHOP", 0.0, -1.0, 0.42, Dab::ShellDark);
}

pub fn m1_arm(k: &mut Kit) {
    M1.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    k.hull(l.shoulder + Y * 0.1 * u, Quat::IDENTITY, &[[1.05 * u, 0.55 * u, 0.62 * u, 0.0, 0.0], [0.75 * u, 1.02 * u, 1.12 * u, 0.0, 0.0], [0.1 * u, 1.34 * u, 1.46 * u, 0.0, 0.0], [-0.9 * u, 1.40 * u, 1.52 * u, 0.0, 0.0]], 0.52, Dab::Shell, &|_| W::one(up));
    k.collar(l.wrist + Y * 0.30 * u, Y, 0.80 * u, 0.32 * u, Dab::Joint, W::one(ha));
    if !k.clad.gloves {
        super::nan::hand(k, l.wrist + Y * 0.12 * u, l.hand * 1.08, u, Dab::Shell, Dab::Shell);
    }
    // the ticket that goes with whatever it has on, on the wrist where people look
    if k.made() < 0.0 && !gone(k, 9, 1.8, 0.5) {
        let c = Vec3::new(l.wrist.x + side * 0.95 * u, l.wrist.y - 0.1 * u, 0.0);
        let on = W::one(fo);
        k.hose(&[Vec3::new(l.wrist.x, l.wrist.y + 0.55 * u, -0.9 * u), c + Vec3::new(0.0, 0.2, -0.9) * u, c + Vec3::new(side * 0.25, -0.9, -0.5) * u], 0.07 * u, Dab::Own, &|_| on);
        let t = Spot { c: c + Vec3::new(side * 0.30, -2.1, -0.45) * u, r: Vec3::new(0.0, 0.0, -side), u: Y, w: on, e: u }.turn(side * 8.0);
        in_colour(k, 0xEFE8D4, |k| t.slab(k, [0.0, 0.0, 1.7, 2.4], -0.05, 0.05, Dab::ShellLight));
        t.go(0.0, 0.0, 0.05).text(k, "29", 0.0, -0.2, 0.9, Dab::Black);
        in_colour(k, 0xB8372C, |k| t.go(0.0, 0.0, 0.08).bar(k, [-0.7, -0.6], [0.7, 0.2], 0.14, 0.0, 0.02, Dab::ShellLight));
        t.go(0.0, 0.0, 0.05).text(k, "9", 0.35, -0.85, 0.45, Dab::Own);
    }
}

pub fn m1_leg(k: &mut Kit) {
    M1_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    let [_, sh, ft, toe] = l.bones;
    // the peg that held it up in the window is still in its calf
    if k.made() > 0.0 && k.clad.legs < 20 {
        let b = M1_LEG.on(k, 19.4, Side::Back);
        b.cup(k, 0.0, 0.0, [0.55, 0.50], [-0.1, 0.25], 8, Dab::JointDark, Dab::Black);
        k.rod(b.at(0.0, 0.0, 0.1), b.at(0.0, -0.5, 1.9), 0.30 * u, Dab::Joint, W::one(sh));
        k.hub(b.at(0.0, -0.12, 0.7), b.o(), 0.52 * u, 0.30 * u, 6, Dab::JointDark, Dab::JointDark, W::one(sh));
    }
    k.ball(Vec3::new(k.s.leg(side, 24.0).cx, l.ankle.y, 0.0), Vec3::new(0.95, 0.85, 1.05) * u, Dab::ShellDark, W::one(ft));
    if !k.clad.shoes {
        // a foot made for a heel it was not sold with
        let c = Vec3::new(l.ankle.x, l.sole, 0.0);
        let z0 = k.rest.at(toe).z;
        let on = |p: Vec3| W::mix(ft, toe, ((z0 - p.z) / (1.2 * u) + 0.5).clamp(0.0, 1.0));
        let cut = |z: f32, w: f32, top: f32| [z * l.foot, w * l.wide * 0.5, top * 0.5 * u, 0.0, -top * 0.5 * u];
        k.hull(c, rx(90.0), &[cut(0.26, 0.62, 1.5), cut(0.20, 0.86, 2.25), cut(0.02, 0.84, 2.35), cut(-0.18, 0.86, 1.65), cut(-0.42, 1.0, 1.0), cut(-0.60, 0.90, 0.72), cut(-0.68, 0.60, 0.55)], 0.50, Dab::Shell, &on);
    }
}

pub fn m1_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    coat(c, q, seat, Stuff::Plastic, (0xB8372C, Stuff::Cloth), 0xFFE0B0, &|x: &Tx, i: Ink| {
        match x.part {
            // where the two halves of the mould met, that nobody took the trouble to rub down
            Part::Torso | Part::Head | Part::Arm(_) | Part::Leg(_) if x.face % 2 == 1 && !x.inner() && off(x).abs() < 0.3 => i.seam(0.9),
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- porter: the valise

const PORTER: Limbs = Limbs { up: (2.4, 8.7), low: (10.3, 18.9), corner: 0.42, swell: 0.03, end: 0.22, top: Turn::Ball(1.35, Dab::ShellDark), mid: Turn::Ball(1.12, Dab::Rubber), works: Works::Box };
const PORTER_LEG: Limbs = Limbs { up: (1.6, 11.4), low: (13.5, 23.8), corner: 0.42, swell: 0.03, end: 0.22, top: Turn::Ball(1.8, Dab::Rubber), mid: Turn::Ball(1.40, Dab::Rubber), works: Works::Box };

pub fn porter_head(k: &mut Kit) {
    let s = Skull::of(k);
    let e = s.e;
    // tan leather, brass at the corners, and two latches that see
    let slices = [[8.1, 5.35, 2.45, 2.45], [7.7, 5.75, 2.85, 2.85], [0.95, 5.75, 2.85, 2.85], [0.5, 5.35, 2.45, 2.45]];
    let live = (7.7, 0.95, false);
    s.case(k, &slices, 0.18, 0.0, Some(live));
    s.mask(k, &slices, 0.18, 0.0, live, 10.5, [0.0, 9.0, 52.0, 33.4]);
    s.collar(k, 1.5, 0.75, Dab::Trim);
    for (i, (x, y)) in [(-1.0f32, 7.35f32), (1.0, 7.35), (1.0, 1.3), (-1.0, 1.3)].into_iter().enumerate() {
        for z in [-1.0f32, 1.0] {
            if gone(k, 40 + i as i64 * 2 + (z > 0.0) as i64, 1.8, 0.22) { continue }
            let c = s.p(x * 5.35, y, z * 2.45);
            k.block(c, Vec3::new(1.15, 1.45, 1.05) * e, Quat::IDENTITY, 0.28 * e, Dab::Trim, HEAD);
        }
    }
    // straps, and buckles that have not been undone
    for x in [-3.3f32, 3.3] {
        for (sp, z) in [(s.back(4.3, 2.85), 1.0f32), (s.top(8.1, 0.0), 0.0)] {
            if z > 0.0 { sp.slab(k, [x, 0.0, 0.95, 7.2], -0.1, 0.16, Dab::Second) } else { sp.slab(k, [x, 0.0, 0.95, 5.0], -0.1, 0.16, Dab::Second) }
        }
        let b = s.back(5.6, 3.0);
        b.well(k, [x, 0.0, 0.75, 0.75], 0.20, 0.14, Dab::Trim, Dab::Second);
    }
    // a handle, for whoever wants to carry it instead
    for x in [-1.75f32, 1.75] {
        let c = s.p(x, 8.25, 0.0);
        k.block(c, Vec3::new(0.62, 0.62, 1.2) * e, Quat::IDENTITY, 0.14 * e, Dab::Trim, HEAD);
    }
    k.hose(&[s.p(-1.75, 8.35, 0.0), s.p(-1.55, 9.15, 0.0), s.p(-0.7, 9.45, 0.0), s.p(0.7, 9.45, 0.0), s.p(1.55, 9.15, 0.0), s.p(1.75, 8.35, 0.0)], 0.40 * e, Dab::Second, &|_| HEAD);
    // where it has been. Two of them are still standing
    let b = s.back(3.9, 2.88);
    for (x, y, w, h, c, t, turn) in [(-0.6f32, 1.6f32, 3.4f32, 2.1f32, 0x2F5F8Au32, "SEAVIEW", 6.0f32), (0.9, -1.3, 3.0, 1.9, 0xE0D3AE, "GRAND", -5.0), (-1.9, -1.4, 1.9, 1.9, 0xA8332B, "68", 9.0)] {
        if gone(k, 60 + (x * 7.0) as i64, 2.2, 0.3) { continue }
        let g = b.go(x, y, 0.0).turn(turn);
        g.tint_pot(k, [0.0, 0.0, w, h], 0.05, col(c));
        g.tint_pot(k, [0.0, -h * 0.34, w * 0.84, h * 0.12], 0.07, col(0xE8D8A0));
        let n = k.b.v.len();
        g.go(0.0, 0.0, 0.06).text(k, t, 0.0, h * 0.12, if t.len() > 5 { 0.55 } else { 0.68 }, Dab::ShellLight);
        paint_over(k, n, Dab::ShellLight, col(if c == 0xE0D3AE { 0x7A2A2A } else { 0xF2ECDC }));
    }
    for side in [-1.0f32, 1.0] {
        let o = s.side(side, 5.75, 4.3, 0.0);
        let g = o.turn(side * 7.0);
        g.tint_pot(k, [0.0, 0.6, 3.0, 2.2], 0.05, col(if side > 0.0 { 0x3E7A62 } else { 0xD9A23A }));
        let n = k.b.v.len();
        g.go(0.0, 0.0, 0.06).text(k, if side > 0.0 { "PALMS" } else { "METRO" }, 0.0, 0.6, 0.62, Dab::ShellLight);
        paint_over(k, n, Dab::ShellLight, col(0xF6F0E0));
    }
}

pub fn porter_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Box);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.40, 0.03);
    let (n0, n1) = nape(k);
    k.hub(Vec3::new(0.0, (n0 + n1) * 0.5, 0.3 * u), Y, 1.15 * u, n1 - n0, 10, Dab::Rubber, Dab::Black, W::one(B::Neck));
    casting(k, p, (15.6, 19.4), 0.24, B::Pelvis, [Dab::Black, Dab::Black], &|q, r| Kit::cast(Sec { hw: q.hw - 0.35 * u, hf: q.hf - 0.3 * u, hb: q.hb - 0.3 * u, ..q }, 0.42, r * 0.0));
    casting(k, p, (0.0, 15.9), 0.26, B::Chest, ENDS, &cut);
    sockets(k, 1.1, 1.05, 1.35);
    // the jacket bends where a body does, though it is not cloth
    let n = k.b.v.len();
    let _ = n;
    if k.clad.chest {
        return;
    }
    // a collar that stands up
    let c = Vec3::new(0.0, k.s.shoulder + 0.2 * u, 0.15 * u);
    k.hull(c, Quat::IDENTITY, &[[0.85 * u, 1.75 * u, 1.70 * u, 0.0, 0.0], [0.0, 2.05 * u, 2.0 * u, 0.0, 0.0], [-0.5 * u, 2.4 * u, 2.2 * u, 0.0, 0.0]], 0.5, Dab::Shell, &|_| W::one(B::Chest));
    k.hull(c + Y * 0.72 * u, Quat::IDENTITY, &[[0.16 * u, 1.82 * u, 1.77 * u, 0.0, 0.0], [-0.10 * u, 1.90 * u, 1.85 * u, 0.0, 0.0]], 0.5, Dab::Trim, &|_| W::one(B::Chest));
    // brass buttons, all of them painted on
    for i in 0..5 {
        let r = 2.6 + 2.5 * i as f32;
        let f = Spot::on(&cut(k.s.torso(r), r), Side::Front, 0.0, B::Chest, u);
        let x = 2.55 - 0.36 * i as f32;
        for side in [-1.0f32, 1.0] {
            f.pie(k, [side * x, 0.0], [0.0, 0.50], [0.0, 360.0], 0.05, Dab::Trim, WHITE);
            f.pie(k, [side * x, 0.0], [0.38, 0.50], [120.0, 260.0], 0.06, Dab::Second, WHITE);
            f.tile(k, [side * x - 0.14, 0.16, 0.17, 0.17], 0.065, Dab::ShellLight);
        }
        if i < 4 {
            f.tint(k, [0.0, -0.1, 2.0 * x - 1.2, 0.22], 0.05, Dab::Trim, [225, 215, 205, 255]);
        }
    }
    let f = Spot::on(&cut(k.s.torso(3.2), 0.0), Side::Front, 0.0, B::Chest, u);
    f.pad(k, [3.45, 0.4, 1.7, 1.0], 0.10, 0.2, Dab::Trim);
    f.go(0.0, 0.0, 0.10).text(k, "9", 3.45, 0.4, 0.72, Dab::Black);
    // its points in front, and a line of braid round the hem
    let q = cut(k.s.torso(15.3), 0.0);
    k.band(&q, 0.05 * u, 0.30 * u, Dab::Trim, W::one(B::Chest));
    // what it is really for: a frame to strap things to, and there is always something on it
    let b = Spot::on(&cut(k.s.torso(6.0), 0.0), Side::Back, 0.0, B::Chest, u).go(0.0, 0.0, 0.85);
    for x in [-2.7f32, 2.7] {
        k.rod(b.at(x, 8.4, 0.0), b.at(x, -9.8, 0.0), 0.34 * u, Dab::Joint, W::one(B::Chest));
        k.ball(b.at(x, 8.5, 0.0), Vec3::splat(0.48 * u), Dab::Rubber, W::one(B::Chest));
        b.slab(k, [x * 0.8, 3.0, 0.8, 0.5], -1.0, 0.0, Dab::JointDark);
        b.slab(k, [x * 0.8, -5.0, 0.8, 0.5], -1.3, 0.0, Dab::JointDark);
    }
    for y in [7.4f32, 2.4, -2.6, -7.4] {
        k.rod(b.at(-2.7, y, 0.0), b.at(2.7, y, 0.0), 0.26 * u, Dab::Joint, W::one(B::Chest));
    }
    b.slab(k, [0.0, -9.6, 7.0, 0.45], -0.35, 3.3, Dab::JointDark);
    if !gone(k, 71, 2.4, 0.4) {
        // a trunk, somebody's hats on top of it, and an umbrella that was left behind in the war
        b.cake(k, [0.0, -6.4], &[[2.95, 4.6, 2.75], [2.65, 5.0, 3.05], [0.25, 5.0, 3.05], [0.0, 4.7, 2.8]], 0.14, Dab::Second);
        for x in [-2.9f32, 2.9] {
            b.slab(k, [x, -6.4, 0.7, 6.2], 0.2, 3.06, Dab::SecondDark);
            b.go(0.0, 0.0, 3.06).well(k, [x, -5.6, 0.62, 0.62], 0.18, 0.10, Dab::Trim, Dab::Second);
        }
        for (x, y) in [(-4.5f32, -3.7f32), (4.5, -3.7), (-4.5, -9.1), (4.5, -9.1)] { b.go(0.0, 0.0, 2.6).cake(k, [x, y], &[[0.45, 0.42, 0.42], [0.25, 0.62, 0.62], [-0.4, 0.62, 0.62]], 0.3, Dab::Trim) }
        b.go(0.0, 0.0, 2.95).pad(k, [0.0, -4.4, 1.5, 0.8], 0.16, 0.1, Dab::Trim);
    }
    if !gone(k, 72, 2.0, 0.4) {
        let c = b.at(0.3, -1.55, 2.0);
        in_colour(k, 0xD9CDB4, |k| k.hub(c, Y, 2.45 * u, 3.0 * u, 14, Dab::ShellLight, Dab::ShellLight, W::one(B::Chest)));
        k.hub(c + Y * 1.35 * u, Y, 2.62 * u, 0.85 * u, 14, Dab::Shell, Dab::Shell, W::one(B::Chest));
        k.hose(&[c + Vec3::new(-1.0, 1.7, 0.0) * u, c + Vec3::new(0.0, 2.7, 0.0) * u, c + Vec3::new(1.0, 1.7, 0.0) * u], 0.14 * u, Dab::Trim, &|_| W::one(B::Chest));
    }
    if !gone(k, 73, 1.8, 0.4) {
        let (p, q) = (b.at(-3.9, 7.6, 1.5), b.at(-3.3, -8.6, 1.6));
        k.cone(p, q, 0.62 * u, 0.22 * u, 8, Dab::Rubber, Dab::Black, W::one(B::Chest));
        k.hose(&[p, p + Y * 1.6 * u, p + Vec3::new(0.0, 2.7, 0.7) * u, p + Vec3::new(0.0, 2.6, 1.8) * u, p + Vec3::new(0.0, 1.7, 2.1) * u], 0.28 * u, Dab::Second, &|_| W::one(B::Chest));
    }
}

pub fn porter_arm(k: &mut Kit) {
    PORTER.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, fi, th] = l.upper;
    // shoulder boards, with a fringe
    if k.clad.sleeve == 0 {
        let c = l.shoulder + Y * 1.35 * u;
        k.hull(c, Quat::IDENTITY, &[[0.28 * u, 1.45 * u, 1.35 * u, 0.0, 0.0], [0.0, 1.75 * u, 1.65 * u, 0.0, 0.0], [-0.28 * u, 1.75 * u, 1.65 * u, 0.0, 0.0]], 0.5, Dab::Trim, &|_| W::one(up));
        for i in 0..9 {
            let a = (i as f32 / 8.0 - 0.5) * 3.0;
            let o = Vec3::new(side * a.cos() * 1.62, -0.75, a.sin() * 1.52) * u;
            if !gone(k, 80 + i as i64, 1.0, 0.2) {
                k.plate(c + o, Vec3::new(0.24, 0.95, 0.24) * u, Quat::IDENTITY, Dab::Trim, W::one(up));
            }
        }
    }
    for (r, t) in [(18.3f32, 0.10f32), (17.0, 0.07)] {
        k.band(&PORTER.cut(k.s.arm(side, r)), t * u, 0.34 * u, Dab::Trim, W::one(fo));
    }
    if k.clad.gloves {
        return;
    }
    // what it was given to carry with, and behind that what it was made to hold things with
    let fore = side * k.made();
    let g = l.hand / 4.35;
    let o = l.wrist;
    k.hub(o - Y * 0.2 * g, Y, 0.95 * g, 1.1 * g, 10, Dab::JointDark, Dab::JointDark, W::one(ha));
    let v = |x: f32, y: f32, z: f32| o + Vec3::new(x * side, y, z * fore) * g;
    k.hose(&[v(0.45, -0.5, 0.35), v(0.50, -1.7, 0.62), v(0.50, -3.0, 0.45), v(0.45, -3.95, -0.45), v(0.45, -3.65, -1.55), v(0.45, -2.70, -1.85)], 0.36 * g, Dab::Joint, &|_| W::one(ha));
    k.ball(v(0.45, -2.62, -1.87), Vec3::splat(0.44 * g), Dab::Joint, W::one(ha));
    k.block(v(-0.25, -1.15, 0.0), Vec3::new(0.75, 1.35, 1.9) * g, Quat::IDENTITY, 0.18 * g, Dab::Own, W::one(ha));
    for i in 0..3 {
        let z = -0.62 + 0.62 * i as f32;
        for (j, y) in [2.25f32, 3.0].into_iter().enumerate() {
            k.block(v(-0.30 - 0.16 * j as f32, -y, z), Vec3::new(0.50, 0.78, 0.50) * g, Quat::from_rotation_z(side * 0.22 * j as f32), 0.12 * g, Dab::Own, W::one(fi));
        }
    }
    k.block(v(-0.35, -1.55, -1.15), Vec3::new(0.48, 1.15, 0.48) * g, rx(-24.0 * fore), 0.12 * g, Dab::Own, W::one(th));
}

pub fn porter_leg(k: &mut Kit) {
    PORTER_LEG.draw(k);
    let (l, u) = (k.leg(), k.k);
    if !k.clad.shoes {
        // patent leather, and somebody else does not polish them
        k.sole(l.foot, l.wide, 2.3 * u, Dab::Black);
        let c = Vec3::new(l.ankle.x + 0.5 * u, l.sole + 1.12 * u, -l.foot * 0.42);
        in_colour(k, 0x8E8A94, |k| k.plate(c, Vec3::new(0.5, 0.10, 1.1) * u, rx(24.0), Dab::ShellLight, W::one(l.bones[3])));
    }
}

pub fn porter_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let gold = t.trim;
    coat(c, q, seat, Stuff::Enamel, (0xE9E4D8, Stuff::Cloth), 0xFFC060, &|x: &Tx, i: Ink| {
        let h = half(x);
        match x.part {
            Part::Head => {
                // leather, with a line of stitching inside every edge
                let i = Ink { c: t.second.mix(Rgb::hex(0xC08A52), 0.45), s: Stuff::Cloth, ..i };
                let edge = off(x).abs() > 5.4 || h < 3 || h > 22;
                if h == 17 { i.seam(0.4) } else if edge && (x.gx * 2 + x.sub[0] + h) % 4 < 2 && (off(x).abs() - 5.7).abs() < 0.3 { i.lit(1.6) } else { i }
            }
            Part::Torso if h >= 32 => Ink { c: t.shell.scale(0.52), ..i },
            Part::Torso if x.face == 0 && off(x).abs() < 0.3 => i.seam(0.4),
            Part::Torso if x.face == 2 && off(x).abs() < 0.3 && h > 14 => i.seam(0.4),
            Part::Leg(_) => { let j = Ink { c: t.shell.scale(0.52), ..i }; if x.face % 2 == 1 && !x.inner() && off(x).abs() < 0.6 { Ink { c: gold, ..j } } else { j } }
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- warden: the door

const WARDEN: Limbs = Limbs { up: (2.6, 8.5), low: (10.9, 18.4), corner: 0.22, swell: 0.0, end: 0.26, top: Turn::Drum(1.45, 4.3), mid: Turn::Drum(1.25, 4.1), works: Works::Hydraulic };
const WARDEN_LEG: Limbs = Limbs { up: (2.2, 11.1), low: (14.0, 23.4), corner: 0.22, swell: 0.0, end: 0.26, top: Turn::Drum(1.6, 4.9), mid: Turn::Drum(1.45, 4.6), works: Works::Hydraulic };

pub fn warden_head(k: &mut Kit) {
    let s = Skull::of(k);
    let e = s.e;
    // a pillbox: narrower at the top, and nothing in it but a slit
    s.case(k, &[[8.9, 3.5, 2.6, 3.0], [8.4, 4.0, 3.1, 3.5], [6.9, 4.4, 3.7, 3.8], [3.4, 5.0, 4.3, 4.1], [1.3, 5.3, 4.5, 4.2], [0.3, 5.1, 4.2, 3.9]], 0.16, 0.0, None);
    s.collar(k, 2.6, 0.8, Dab::Black);
    let f = s.front(5.2, 4.02).lean(9.0);
    f.cake(k, [0.0, 0.0], &[[0.70, 4.35, 1.35], [0.45, 4.62, 1.62], [-0.5, 4.75, 1.75]], 0.18, Dab::ShellDark);
    f.go(0.0, 0.0, 0.70).tile(k, [0.0, 0.0, 8.3, 2.3], 0.03, Dab::Black);
    tube(k, &f.go(0.0, 0.0, 0.74), [0.0, 0.0, 8.1, 2.1], 0.0, 1, [2.0, 17.0, 48.0, 12.4]);
    for side in [-1.0f32, 1.0] {
        // the slit goes round the corner, a little way
        let o = s.side(side, 4.62, 5.2, -1.3).lean(9.0);
        o.pad(k, [0.0, 0.0, 3.4, 2.9], 0.26, 0.1, Dab::ShellDark);
        o.go(0.0, 0.0, 0.26).slits(k, [0.0, 0.0, 2.2, 1.6], 3, Dab::Black);
        let g = s.side(side, 5.05, 2.4, 1.3).lean(8.0);
        g.text(k, &k.serial(2), 0.0, 0.0, 1.25, Dab::Second);
        f.corners(k, [0.0, 0.0, 8.7, 2.6], 0.20, Dab::JointDark);
    }
    // a hailer. It says the same four things
    let m = s.front(2.0, 4.42).lean(4.0);
    m.cup(k, 0.0, 0.0, [1.0, 1.62], [-0.3, 1.05], 12, Dab::ShellDark, Dab::Black);
    m.go(0.0, 0.0, 0.62).knob(k, 0.0, 0.0, 0.55, 0.0, 0.50, 8, Dab::JointDark, Dab::Joint);
    for x in [-3.6f32, 3.6] {
        m.slits(k, [x, 0.0, 1.5, 1.3], 3, Dab::Black);
    }
    let t = s.front(7.7, 3.38).lean(22.0);
    t.text(k, "07", 0.0, 0.0, 1.15, Dab::Second);
    k.collar(s.p(0.0, 9.0, 0.2), Y, 0.8 * e, 0.4 * e, Dab::JointDark, HEAD);
    k.hose(&[s.p(-0.5, 9.0, 0.2), s.p(-0.62, 9.9, 0.2), s.p(0.0, 10.4, 0.2), s.p(0.62, 9.9, 0.2), s.p(0.5, 9.0, 0.2)], 0.22 * e, Dab::JointDark, &|_| HEAD);
    let b = s.back(4.8, 4.05);
    b.louvres(k, [0.0, 0.0, 5.6, 3.6], 6, Dab::Black, Dab::ShellDark);
}

pub fn warden_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Hydraulic);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.20, 0.0);
    let y = |k: &Kit, r: f32| k.s.torso(r).y;
    let (n0, n1) = nape(k);
    k.hub(Vec3::new(0.0, (n0 + n1) * 0.5, 0.3 * u), Y, 2.4 * u, n1 - n0, 10, Dab::Rubber, Dab::Black, W::one(B::Neck));
    casting(k, p, (0.0, 11.5), 0.36, B::Chest, ENDS, &cut);
    let (a, b) = (y(k, 11.2), y(k, 14.2));
    stalk(k, a, b, 0.0, 2.95, 0.34, 4);
    casting(k, p, (13.8, 18.7), 0.26, B::Pelvis, ENDS, &cut);
    sockets(k, 1.6, 1.4, 1.6);
    if k.clad.chest {
        return;
    }
    let f = Spot::on(&cut(k.s.torso(5.75), 0.0), Side::Front, 0.0, B::Chest, u);
    // it is a door. It was one before it was anything else
    f.pad(k, [0.0, 0.0, 9.6, 9.4], 0.38, 0.05, Dab::Shell);
    let g = f.go(0.0, 0.0, 0.38);
    for x in [-4.35f32, 4.35] {
        for i in 0..6 {
            if !gone(k, 90 + i as i64 + (x > 0.0) as i64 * 10, 1.4, 0.2) { g.bolt(k, x, 4.0 - 1.6 * i as f32, 0.22, Dab::JointDark) }
        }
    }
    for x in [-2.6f32, 0.0, 2.6] {
        for y in [4.25f32, -4.25] { g.bolt(k, x, y, 0.22, Dab::JointDark) }
    }
    // a hatch to pass things through, and what keeps it shut
    g.pad(k, [0.0, 0.7, 5.0, 2.6], 0.26, 0.08, Dab::ShellDark);
    let h = g.go(0.0, 0.7, 0.26);
    h.tile(k, [0.0, 0.62, 3.6, 0.5], 0.03, Dab::Black);
    for i in 0..6 { h.slab(k, [-1.5 + 0.6 * i as f32, 0.62, 0.14, 0.55], 0.0, 0.10, Dab::JointDark) }
    h.grab(k, [-0.9, -0.55], [0.9, -0.55], 0.16, 0.42, Dab::Joint);
    k.rod(g.at(2.2, 0.9, 0.62), g.at(4.4, 0.9, 0.62), 0.26 * u, Dab::Joint, W::one(B::Chest));
    g.slab(k, [3.0, 0.9, 0.5, 0.95], 0.0, 0.92, Dab::JointDark);
    g.slab(k, [4.2, 0.9, 0.5, 0.95], 0.0, 0.92, Dab::JointDark);
    g.cake(k, [3.55, -0.75], &[[0.72, 0.62, 0.62], [0.55, 0.78, 0.78], [0.1, 0.78, 0.78]], 0.3, Dab::Own);
    k.hose(&[g.at(3.2, -0.2, 0.42), g.at(3.2, 0.35, 0.42), g.at(3.9, 0.35, 0.42), g.at(3.9, -0.2, 0.42)], 0.13 * u, Dab::Joint, &|_| W::one(B::Chest));
    g.tile(k, [3.55, -0.85, 0.16, 0.42], 0.75, Dab::Black);
    g.text(k, "CELL 07", 0.0, 3.05, 1.25, Dab::Second);
    g.text(k, "NO TALKING", 0.0, -2.05, 0.72, Dab::Second);
    g.text(k, &k.serial(6), 0.0, -3.15, 0.72, Dab::Second);
    for y in [3.0f32, -3.0] {
        f.slab(k, [-5.35, y, 1.2, 1.5], -0.1, 0.55, Dab::JointDark);
        k.rod(f.at(-5.1, y + 0.95, 0.5), f.at(-5.1, y - 0.95, 0.5), 0.32 * u, Dab::Joint, W::one(B::Chest));
    }
    for side in [-1.0f32, 1.0] {
        let o = Spot::on(&cut(k.s.torso(8.4), 0.0), Side::Out, side, B::Chest, u);
        o.text(k, &k.serial(3), 0.0, -1.0, 1.0, Dab::Second);
    }
    // the keys: one of them is for itself, and it is not told which
    let q = cut(k.s.torso(14.9), 0.0);
    k.band(&q, 0.14 * u, 1.0 * u, Dab::Black, W::one(B::Pelvis));
    let h = Spot::on(&q, Side::Front, 0.0, B::Pelvis, u);
    h.pad(k, [0.0, 0.0, 1.9, 1.3], 0.30, 0.1, Dab::Joint);
    let c = h.at(3.7, -0.7, 0.45);
    let n = 10;
    let at = |i: usize| { let a = i as f32 / n as f32 * std::f32::consts::TAU; c + Vec3::new(a.sin() * 0.85, a.cos() * 0.85 - 0.45, 0.0) * u };
    k.hose(&(0..=n).map(at).collect::<Vec<_>>(), 0.11 * u, Dab::Joint, &|_| W::one(B::Pelvis));
    for i in 0..4 {
        if gone(k, 120 + i as i64, 1.6, 0.25) { continue }
        let o = Spot { c: c + Vec3::new(0.0, -1.15, -0.10 * i as f32) * u, r: Vec3::NEG_X, u: Y, w: W::one(B::Pelvis), e: u }.turn(-24.0 + 16.0 * i as f32);
        let d = if i % 2 == 0 { Dab::Joint } else { Dab::Own };
        o.slab(k, [0.0, -0.40, 0.55, 0.55], -0.04, 0.04, d);
        o.slab(k, [0.0, -1.20, 0.18, 1.2], -0.04, 0.04, d);
        o.slab(k, [0.18, -1.62, 0.28, 0.32], -0.04, 0.04, d);
    }
    let b = Spot::on(&cut(k.s.torso(5.6), 0.0), Side::Back, 0.0, B::Chest, u);
    b.pad(k, [0.0, 0.2, 11.0, 8.6], 0.20, 0.05, Dab::Shell);
    let g = b.go(0.0, 0.2, 0.20);
    g.text(k, "07", 0.0, 1.2, 4.4, Dab::Second);
    g.text(k, "STAND WHERE I CAN SEE", 0.0, -2.9, 0.62, Dab::Second);
    g.corners(k, [0.0, 0.0, 10.0, 7.6], 0.26, Dab::JointDark);
}

pub fn warden_arm(k: &mut Kit) {
    WARDEN.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    // a square of plate on the shoulder, and no pretence that it is anything else
    if k.clad.sleeve == 0 && !gone(k, 2, 2.6, 0.45) {
        let c = l.shoulder + Vec3::new(side * 0.1, 0.55, 0.0) * u;
        k.hull(c, Quat::IDENTITY, &[[1.65 * u, 1.9 * u, 2.1 * u, 0.0, 0.0], [1.25 * u, 2.35 * u, 2.6 * u, 0.0, 0.0], [-1.45 * u, 2.45 * u, 2.7 * u, 0.0, 0.0], [-1.7 * u, 2.3 * u, 2.5 * u, 0.0, 0.0]], 0.18, Dab::Shell, &|_| W::one(up));
        let o = Spot { c: c + X * side * 2.43 * u, r: Vec3::new(0.0, 0.0, -side), u: Y, w: W::one(up), e: u };
        o.text(k, "07", 0.0, 0.0, 1.6, Dab::Second);
        o.corners(k, [0.0, 0.0, 4.2, 2.1], 0.2, Dab::JointDark);
    }
    if k.clad.sleeve < 12 {
        let o = WARDEN.on(k, 14.0, Side::Out);
        o.text(k, &k.serial(4), 0.0, 0.8, 0.9, Dab::Second);
        o.slits(k, [0.0, -1.2, 2.2, 1.5], 4, Dab::Black);
        let f = WARDEN.on(k, 5.4, Side::Front);
        f.text(k, &k.serial(2), 0.0, 0.0, 1.0, Dab::Second);
    }
    // it wears them too
    k.collar(l.wrist + Y * 0.55 * u, Y, 1.55 * u, 0.75 * u, Dab::Joint, W::one(fo));
    k.hub(l.wrist, Y, 0.95 * u, 1.2 * u, 8, Dab::Rubber, Dab::Black, W::one(ha));
    let c = l.wrist + Vec3::new(0.0, 0.45, 1.6) * u;
    for (i, (y, z)) in [(-0.35f32, 0.25f32), (-1.0, 0.35), (-1.65, 0.30)].into_iter().enumerate() {
        k.plate(c + Vec3::new(0.0, y, z) * u, if i % 2 == 0 { Vec3::new(0.18, 0.75, 0.48) } else { Vec3::new(0.48, 0.75, 0.18) } * u, Quat::IDENTITY, Dab::Joint, W::one(fo));
    }
    if !k.clad.gloves {
        k.grip(l.wrist - Y * 0.35 * u, l.hand, Dab::Black, Some(Dab::ShellDark));
    }
}

pub fn warden_leg(k: &mut Kit) {
    WARDEN_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    if k.clad.legs < 4 && !k.clad.skirt {
        let f = WARDEN_LEG.on(k, 5.6, Side::Front);
        f.text(k, &k.serial(3), 0.0, 1.2, 1.1, Dab::Second);
        f.pad(k, [0.0, -1.7, 3.2, 2.6], 0.16, 0.08, Dab::Shell);
        f.go(0.0, 0.0, 0.16).corners(k, [0.0, -1.7, 2.5, 1.9], 0.18, Dab::JointDark);
        let o = WARDEN_LEG.on(k, 6.2, Side::Out);
        // a stick, in a loop. It has never had to take it out
        if side < 0.0 {
            o.slab(k, [0.0, 1.5, 1.3, 0.7], -0.1, 0.75, Dab::Black);
            k.rod(o.at(0.0, 3.2, 0.42), o.at(0.0, -4.2, 0.42), 0.34 * u, Dab::Black, o.w);
            k.ball(o.at(0.0, 3.3, 0.42), Vec3::splat(0.45 * u), Dab::JointDark, o.w);
        }
    }
    if k.clad.legs < 14 {
        let f = WARDEN_LEG.on(k, 16.0, Side::Front);
        f.pad(k, [0.0, 0.0, 3.3, 3.2], 0.34, 0.10, Dab::ShellDark);
        f.go(0.0, 0.0, 0.34).text(k, "07", 0.0, 0.0, 1.0, Dab::Second);
    }
    if !k.clad.shoes {
        // boots, that one can hear from the end of the landing
        k.sole(l.foot, l.wide, 2.7 * u, Dab::Black);
        let q = WARDEN_LEG.cut(k.s.leg(side, 22.6));
        k.band(&q, 0.16 * u, 0.7 * u, Dab::Black, W::one(l.bones[1]));
        let c = Vec3::new(l.ankle.x, l.sole + 0.95 * u, -l.foot * 0.56);
        k.block(c, Vec3::new(l.wide * 0.92 / u, 1.0, 1.6) * u, Quat::IDENTITY, 0.28 * u, Dab::JointDark, W::one(l.bones[3]));
    }
}

pub fn warden_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    coat(c, q, seat, Stuff::Enamel, (0xB08E48, Stuff::Metal), 0xFF3020, &|x: &Tx, i: Ink| {
        let h = half(x);
        match x.part {
            // painted to the height of a man's waist in one colour, and from there down in another, as they do with walls
            Part::Leg(_) if h >= 27 => Ink { c: t.shell.scale(0.66), ..i },
            Part::Torso if h >= 26 => Ink { c: t.shell.scale(0.66), ..i },
            Part::Leg(_) | Part::Arm(_) if x.face % 2 == 1 && (off(x).abs() - 3.2).abs() < 0.3 => i.seam(0.9),
            Part::Head if h == 15 => i.seam(0.8),
            _ => i,
        }
    });
}
