//! Basic humanoids, the last six: a stretcher, a vending machine, a seed drill, a cold store, a set of shelves, and the
//! one that costs more than all of those together. See `droid/basic_art.rs`.

use super::basic_kit::*;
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

// ---------------------------------------------------------------- gurney: the stretcher

const GURNEY: Limbs = Limbs { up: (2.2, 8.8), low: (10.5, 18.7), corner: 0.42, swell: 0.03, end: 0.22, top: Turn::Ball(1.30, Dab::JointDark), mid: Turn::Disc(0.95, 2.6, 1.05, Dab::Joint), works: Works::Hydraulic };
const GURNEY_LEG: Limbs = Limbs { up: (1.6, 11.4), low: (13.6, 23.9), corner: 0.42, swell: 0.03, end: 0.22, top: Turn::Ball(1.75, Dab::JointDark), mid: Turn::Disc(1.15, 3.1, 1.25, Dab::Joint), works: Works::Hydraulic };
const LINEN: u32 = 0xE2E6E0;
/// Where the five lamps are: how far round from straight up, and how far out.
pub const LAMPS: [(f32, f32); 5] = [(-38.0, 3.05), (38.0, 3.05), (-108.0, 3.10), (108.0, 3.10), (180.0, 3.05)];

pub fn gurney_head(k: &mut Kit) {
    let s = Skull::of(k).by(0.96);
    let e = s.e;
    let mid = 6.0;
    // the lamp over a table: a dish, with five in it, and it can be brought very close
    let n = k.b.v.len();
    s.case(k, &[[2.1, 5.35, 5.35, 5.35], [1.5, 5.6, 5.6, 5.6], [0.6, 5.5, 5.5, 5.5], [-0.7, 4.7, 4.7, 4.7], [-1.7, 3.2, 3.2, 3.2], [-2.1, 1.9, 1.9, 1.9]], 0.52, 0.06, None);
    let o = s.o;
    moved(k, n, |v| { let d = v - o; Vec3::new(o.x + d.x, o.y + mid * e - d.z, o.z - d.y) });
    let f = s.front(mid, 2.1);
    f.pie(k, [0.0, 0.0], [0.0, 5.0], [0.0, 360.0], 0.05, Dab::Joint, [214, 222, 222, 255]);
    f.pie(k, [0.0, 0.0], [4.85, 5.25], [0.0, 360.0], 0.08, Dab::JointDark, WHITE);
    for (i, (a, r)) in LAMPS.into_iter().enumerate() {
        let (x, y) = (a.to_radians().sin() * r, a.to_radians().cos() * r);
        f.cup(k, x, y, [1.62, 1.48], [0.0, 0.42], 12, Dab::JointDark, Dab::Black);
        let at = [[13.0f32, 12.0f32], [39.0, 12.0], [9.0, 38.0], [43.0, 38.0], [26.0, 40.0]][i];
        lens(k, &f.go(x, y, 0.43), [0.0, 0.0], [1.34, 1.34], 0.30, 10, [at[0], at[1], 7.6, 7.6]);
    }
    // what a surgeon takes hold of, with a clean glove
    k.cone(f.at(0.0, 0.1, 1.55), f.at(0.0, 0.1, 0.0), 0.42 * e, 0.62 * e, 8, Dab::ShellLight, Dab::Shell, HEAD);
    // it hangs from an arm, though the arm stands on a neck now
    let v = |x: f32, y: f32, z: f32| s.p(x, y, z);
    for q in [v(0.0, 0.7, 0.9), v(0.0, 1.0, 3.3), v(0.0, 3.6, 4.4), v(0.0, mid, 3.4), v(0.0, mid, 2.0)].windows(2) {
        k.block((q[0] + q[1]) * 0.5, Vec3::new(1.05 * e, (q[0] - q[1]).length() + 0.45 * e, 0.85 * e), facing(q[0] - q[1], Vec3::X), 0.2 * e, Dab::Joint, HEAD);
    }
    k.block(v(0.0, 0.55, 0.6), Vec3::new(2.6, 0.9, 2.6) * e, Quat::IDENTITY, 0.25 * e, Dab::ShellDark, HEAD);
    s.collar(k, 1.45, 0.6, Dab::Joint);
    for side in [-1.0f32, 1.0] {
        let g = s.side(side, 5.5, mid, -0.9);
        g.grab(k, [side * 0.0, 1.3], [side * 0.0, -1.3], 0.24, 0.75, Dab::Joint);
    }
    let b = s.back(mid, 2.1);
    b.cup(k, 0.0, 0.0, [1.3, 1.1], [-0.4, 0.6], 10, Dab::ShellDark, Dab::ShellDark);
    b.go(0.0, 3.3, -1.1).lean(-30.0).text(k, "WARD 6", 0.0, 0.0, 0.72, Dab::Second);
}

pub fn gurney_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Hydraulic);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.38, 0.03);
    let y = |k: &Kit, r: f32| k.s.torso(r).y;
    let (n0, n1) = nape(k);
    k.hub(Vec3::new(0.0, (n0 + n1) * 0.5, 0.3 * u), Y, 0.95 * u, n1 - n0, 10, Dab::Joint, Dab::JointDark, W::one(B::Neck));
    casting(k, p, (0.0, 10.6), 0.30, B::Chest, ENDS, &cut);
    let (a, b) = (y(k, 10.4), y(k, 13.4));
    stalk(k, a, b, 0.0, 2.55, 0.30, 4);
    casting(k, p, (13.0, 19.4), 0.26, B::Pelvis, ENDS, &cut);
    sockets(k, 1.0, 1.0, 1.35);
    if k.clad.chest {
        return;
    }
    let f = Spot::on(&cut(k.s.torso(5.0), 0.0), Side::Front, 0.0, B::Chest, u);
    // a bib, and what it is for
    in_colour(k, LINEN, |k| f.pad(k, [0.0, 0.1, 5.6, 7.2], 0.14, 0.12, Dab::ShellLight));
    let g = f.go(0.0, 0.0, 0.14);
    g.slab(k, [0.0, 1.7, 0.85, 2.6], 0.0, 0.10, Dab::Trim);
    g.slab(k, [0.0, 1.7, 2.6, 0.85], 0.0, 0.10, Dab::Trim);
    g.text(k, "TO THEATRE", 0.0, -0.5, 0.52, Dab::Second);
    // a watch pinned on upside down, as nurses have them
    g.slab(k, [-1.7, -1.2, 0.8, 0.3], 0.0, 0.14, Dab::Joint);
    g.cup(k, -1.7, -2.1, [0.62, 0.58], [0.0, 0.16], 10, Dab::Joint, Dab::ShellLight);
    g.go(0.0, 0.0, 0.17).bar(k, [-1.7, -2.1], [-1.45, -1.75], 0.10, 0.0, 0.03, Dab::Black);
    g.go(0.0, 0.0, 0.17).bar(k, [-1.7, -2.1], [-1.7, -2.5], 0.10, 0.0, 0.03, Dab::Black);
    in_colour(k, 0xCBD6CC, |k| g.pad(k, [1.35, -2.2, 2.0, 1.7], 0.08, 0.1, Dab::ShellLight));
    k.rod(g.at(0.95, -1.0, 0.22), g.at(0.95, -2.6, 0.18), 0.13 * u, Dab::Joint, g.w);
    k.rod(g.at(1.6, -1.15, 0.22), g.at(1.6, -2.6, 0.18), 0.16 * u, Dab::Own, g.w);
    // straps, in case it is a patient. The buckles are on the outside
    for r in [9.6f32, 15.0] {
        let q = cut(k.s.torso(r), 0.0);
        let w = if r < 12.0 { B::Chest } else { B::Pelvis };
        k.band(&q, 0.12 * u, 0.85 * u, Dab::Second, W::one(w));
        let h = Spot::on(&q, Side::Front, 0.0, w, u);
        h.go(0.0, 0.0, 0.14).well(k, [if r < 12.0 { 2.0 } else { -1.6 }, 0.0, 0.85, 0.75], 0.20, 0.16, Dab::Joint, Dab::Second);
    }
    // how it has been doing. It has not been told
    let h = Spot::on(&cut(k.s.torso(17.0), 0.0), Side::Front, 0.0, B::Pelvis, u).go(1.1, -0.4, 0.05).turn(-4.0);
    k.plate(h.at(0.0, 0.0, 0.10), Vec3::new(3.1, 3.7, 0.16) * u, h.q(), Dab::JointDark, h.w);
    in_colour(k, 0xEFEEE4, |k| h.slab(k, [0.0, -0.12, 2.75, 3.2], 0.18, 0.23, Dab::ShellLight));
    h.slab(k, [0.0, 1.75, 1.3, 0.42], 0.1, 0.42, Dab::Joint);
    let g = h.go(0.0, 0.0, 0.24);
    for i in 0..5 { g.tile(k, [0.0, 1.0 - 0.5 * i as f32, 2.4, 0.05], 0.01, Dab::Shell) }
    let chart = [0.2f32, 0.55, 0.35, 0.75, 0.30, -0.10, -0.55, -0.95, -0.95];
    in_colour(k, 0xB8372C, |k| for i in 0..8 { g.bar(k, [-1.12 + 0.28 * i as f32, chart[i]], [-1.12 + 0.28 * (i + 1) as f32, chart[i + 1]], 0.12, 0.0, 0.03, Dab::ShellLight) });
    // it is a stretcher that has been stood on end: two poles, and canvas between them
    let b = Spot::on(&cut(k.s.torso(6.0), 0.0), Side::Back, 0.0, B::Chest, u).go(0.0, 0.0, 0.75);
    let (lo, hi) = (-11.4f32, 17.6f32);
    for side in [-1.0f32, 1.0] {
        let x = side * 4.55;
        k.rod(b.at(x, hi - 2.2, 0.0), b.at(x, lo, 0.0), 0.30 * u, Dab::Joint, b.w);
        k.rod(b.at(x, lo + 0.2, 0.0), b.at(x, lo - 1.7, 0.0), 0.44 * u, Dab::Rubber, b.w);
        b.slab(k, [x * 0.78, 4.0, 1.6, 0.5], -1.0, 0.12, Dab::JointDark);
        b.slab(k, [x * 0.78, -3.4, 1.6, 0.5], -1.2, 0.12, Dab::JointDark);
        // hooks at the top of it, for whatever has to run down into somebody
        if !gone(k, 60 + side as i64, 2.0, 0.4) {
            for d in [-1.0f32, 1.0] {
                k.hose(&[b.at(x, hi - 2.4, 0.0), b.at(x + d * 0.5, hi - 1.0, 0.0), b.at(x + d * 1.3, hi - 0.7, 0.0), b.at(x + d * 1.75, hi - 1.35, 0.0), b.at(x + d * 1.35, hi - 1.9, 0.0)], 0.19 * u, Dab::Joint, &|_| W::one(B::Chest));
            }
        }
    }
    in_colour(k, 0xCFCDBE, |k| b.pad(k, [0.0, -2.4, 8.9, 15.4], 0.16, 0.04, Dab::ShellLight));
    for y in [4.4f32, -9.2] { b.go(0.0, 0.0, 0.16).slab(k, [0.0, y, 8.9, 0.7], 0.0, 0.06, Dab::Second) }
    let g = b.go(0.0, 0.0, 0.16);
    g.slab(k, [0.0, 0.7, 0.9, 3.0], 0.0, 0.03, Dab::Trim);
    g.slab(k, [0.0, 0.7, 3.0, 0.9], 0.0, 0.03, Dab::Trim);
    g.text(k, "HEAD THIS END", 0.0, 3.1, 0.56, Dab::Second);
    // one bag, and a line from it that goes back into itself
    if !gone(k, 66, 2.0, 0.5) {
        let c = b.at(-4.55 - 1.45, hi - 1.9, 0.0);
        let s = Spot { c, r: X, u: Y, w: b.w, e: u };
        in_colour(k, 0xCFE2DC, |k| s.cake(k, [0.0, -2.1], &[[0.55, 0.85, 1.35], [0.25, 1.10, 1.65], [-0.25, 1.10, 1.65], [-0.55, 0.85, 1.35]], 0.3, Dab::ShellLight));
        in_colour(k, 0xD9B45A, |k| s.cake(k, [0.0, -2.75], &[[0.60, 0.85, 0.75], [0.32, 1.12, 1.0], [-0.32, 1.12, 1.0], [-0.60, 0.85, 0.75]], 0.3, Dab::ShellLight));
        s.go(0.0, 0.0, 0.62).tile(k, [0.0, -1.35, 1.2, 0.55], 0.0, Dab::Second);
        k.rod(s.at(0.0, 0.0, 0.0), s.at(0.0, -0.5, 0.0), 0.14 * u, Dab::Joint, s.w);
        let port = Spot::on(&cut(k.s.torso(2.6), 0.0), Side::Front, 0.0, B::Chest, u);
        in_colour(k, 0xE6D9A4, |k| k.hose(&[s.at(0.0, -3.7, 0.0), s.at(0.2, -6.0, 0.1), Vec3::new(-5.0 * u, port.c.y + 3.0 * u, 0.6 * u), Vec3::new(-4.4 * u, port.c.y + 0.6 * u, -2.6 * u), port.at(3.3, 0.0, 0.1)], 0.12 * u, Dab::ShellLight, &|_| W::one(B::Chest)));
        port.cup(k, 3.3, 0.0, [0.42, 0.34], [-0.1, 0.22], 8, Dab::Joint, Dab::Black);
    }
}

pub fn gurney_arm(k: &mut Kit) {
    GURNEY.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    k.hull(l.shoulder, Quat::IDENTITY, &[[1.32 * u, 0.7 * u, 0.8 * u, 0.0, 0.0], [0.9 * u, 1.32 * u, 1.45 * u, 0.0, 0.0], [-0.3 * u, 1.50 * u, 1.65 * u, 0.0, 0.0], [-0.7 * u, 1.38 * u, 1.5 * u, 0.0, 0.0]], 0.5, Dab::Shell, &|_| W::one(up));
    if k.clad.sleeve < 9 {
        let o = GURNEY.on(k, 5.6, Side::Out);
        in_colour(k, LINEN, |k| o.pad(k, [0.0, 0.2, 2.2, 2.0], 0.06, 0.06, Dab::ShellLight));
        o.go(0.0, 0.0, 0.06).slab(k, [0.0, 0.2, 0.42, 1.4], 0.0, 0.03, Dab::Trim);
        o.go(0.0, 0.0, 0.06).slab(k, [0.0, 0.2, 1.4, 0.42], 0.0, 0.03, Dab::Trim);
    }
    // a band round the wrist, with somebody's name on it that is not its own
    let q = GURNEY.cut(k.s.arm(side, 17.8));
    let n = k.b.v.len();
    k.band(&q, 0.08 * u, 0.62 * u, Dab::ShellLight, W::one(fo));
    paint_over(k, n, Dab::ShellLight, col(0xF2F0E8));
    if k.clad.sleeve < 12 {
        GURNEY.on(k, 17.8, Side::Out).go(0.0, 0.0, 0.09).text(k, "A E", 0.0, 0.0, 0.36, Dab::Black);
    }
    k.hub(l.wrist + Y * 0.12 * u, Y, 0.70 * u, 0.9 * u, 8, Dab::Joint, Dab::JointDark, W::one(ha));
    if !k.clad.gloves {
        let n = k.b.v.len();
        super::nan::hand(k, l.wrist - Y * 0.05 * u, l.hand * 1.06, u, Dab::ShellLight, Dab::ShellLight);
        paint_over(k, n, Dab::ShellLight, col(0xBFD9D2));
    }
}

pub fn gurney_leg(k: &mut Kit) {
    GURNEY_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    if k.clad.legs < 14 {
        let o = GURNEY_LEG.on(k, 17.6, Side::Out);
        o.slab(k, [0.0, 0.0, 0.42, 6.4], -0.1, 0.16, Dab::Joint);
        for y in [2.6f32, -2.6] { o.go(0.0, 0.0, 0.16).bolt(k, 0.0, y, 0.18, Dab::JointDark) }
    }
    if !k.clad.shoes {
        // clogs, that can be boiled; and a castor to each heel, for when it is pushed
        let n = k.b.v.len();
        shoe(k, 2.1, Dab::ShellLight);
        paint_over(k, n, Dab::ShellLight, col(0xE9ECE6));
        for i in 0..3 {
            for j in 0..2 {
                let c = Vec3::new(l.ankle.x + (-0.55 + 0.55 * i as f32) * u, l.sole + (1.05 - 0.22 * j as f32) * u, -(1.8 + 0.55 * j as f32) * u);
                k.plate(c, Vec3::new(0.24, 0.10, 0.24) * u, rx(20.0), Dab::ShellDark, W::one(l.bones[2]));
            }
        }
        let c = Vec3::new(l.ankle.x, l.sole + 0.78 * u, l.foot * 0.40);
        k.hub(c, X, 0.78 * u, 0.62 * u, 12, Dab::Rubber, Dab::Joint, W::one(l.bones[2]));
        k.block(c + Vec3::new(0.0, 0.62, -0.35) * u, Vec3::new(1.1, 0.7, 0.9) * u, Quat::IDENTITY, 0.12 * u, Dab::JointDark, W::one(l.bones[2]));
        let _ = side;
    }
}

pub fn gurney_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    coat(c, q, seat, Stuff::Enamel, (0xB8372C, Stuff::Plastic), 0xFFFFFF, &|x: &Tx, i: Ink| {
        let h = half(x);
        match x.part {
            Part::Torso if x.face % 2 == 1 && off(x).abs() < 0.3 => i.seam(0.5),
            Part::Arm(_) if h == 6 || h == 34 => i.seam(0.6),
            Part::Leg(_) if h == 5 || h == 45 => i.seam(0.6),
            // painted green to the same height all through the building, and white above that
            Part::Leg(_) if h > 38 => Ink { c: i.c.mix(t.second, 0.42), ..i },
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- colby: the vending machine

const COLBY: Limbs = Limbs { up: (2.2, 7.2), low: (11.8, 18.6), corner: 0.36, swell: 0.02, end: 0.24, top: Turn::Drum(1.28, 3.3), mid: Turn::Sleeve(1.08, 0.23, 6), works: Works::Box };
const COLBY_LEG: Limbs = Limbs { up: (2.2, 10.4), low: (14.2, 23.2), corner: 0.24, swell: 0.0, end: 0.24, top: Turn::Drum(1.42, 4.1), mid: Turn::Sleeve(1.36, 0.27, 5), works: Works::Box };
const CREAM: u32 = 0xE9E0C6;

pub fn colby_head(k: &mut Kit) {
    let s = Skull::of(k).by(0.95);
    let e = s.e;
    // the sign off the top of a machine
    let v = [[-5.7f32, 0.35f32], [5.7, 0.35], [5.7, 5.5], [4.7, 6.7], [2.4, 7.35], [-2.4, 7.35], [-4.7, 6.7], [-5.7, 5.5]];
    let f = s.front(0.0, 0.0);
    f.prism(k, &v, -3.4, 2.9, Dab::Shell);
    let m: Vec<[f32; 2]> = v.iter().map(|q| [q[0] * 1.03, (q[1] - 3.8) * 1.04 + 3.8]).collect();
    f.prism(k, &m, 2.7, 3.15, Dab::Joint);
    f.prism(k, &m, -3.6, -3.1, Dab::ShellDark);
    let g = f.go(0.0, 0.0, 3.15);
    // its name, lit from behind, and what it costs
    g.pic(k, [0.0, 6.05, 8.4, 1.5], [POT, 0, 4, 4], 0.04);
    in_colour(k, 0xB02E26, |k| { g.go(0.0, 0.0, 0.06).text(k, "COLBY", 0.0, 6.05, 1.05, Dab::ShellLight) });
    g.pad(k, [0.0, 2.85, 10.2, 4.3], 0.22, 0.08, Dab::Black);
    tube(k, &g.go(0.0, 0.0, 0.25), [0.0, 2.85, 9.5, 3.75], 0.0, 1, [2.0, 16.0, 48.0, 19.0]);
    s.collar(k, 1.9, 0.5, Dab::JointDark);
    for side in [-1.0f32, 1.0] {
        let o = s.side(side, 5.7, 3.0, 0.2);
        in_colour(k, CREAM, |k| o.slab(k, [0.0, 1.2, 5.6, 0.55], -0.05, 0.06, Dab::ShellLight));
        o.slits(k, [0.0, -0.9, 3.4, 1.8], 4, Dab::Black);
        k.block(s.p(side * 4.2, 6.95, 0.3), Vec3::new(1.4, 0.42, 1.2) * e, rz(side * -26.0), 0.1 * e, Dab::JointDark, HEAD);
    }
    for side in [-1.0f32, 1.0] { s.side(side, 5.7, 3.0, 0.2).hole(k, [side * 0.8, 0.3, 3.4, 2.8], 426 + side as i64) }
    let b = s.back(3.6, 3.6);
    b.hole(k, [-2.2, 0.2, 4.4, 3.0], 428);
    b.tint_text(k, "THIS WAY UP", [0.0, 1.25], 0.80, CREAM);
    b.louvres(k, [0.0, -1.0, 6.0, 2.2], 4, Dab::Black, Dab::Shell);
}

pub fn colby_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Box);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.16, 0.0);
    let (n0, n1) = nape(k);
    k.hub(Vec3::new(0.0, (n0 + n1) * 0.5, 0.3 * u), Y, 1.8 * u, n1 - n0, 10, Dab::Rubber, Dab::Black, W::one(B::Neck));
    // all of a piece as far down as it goes: it was never meant to bend
    casting(k, p, (0.0, 13.4), 0.32, B::Chest, ENDS, &cut);
    casting(k, p, (13.65, 18.8), 0.26, B::Pelvis, [Dab::ShellDark, Dab::ShellDark], &cut);
    sockets(k, 1.5, 1.3, 1.5);
    if k.clad.chest {
        return;
    }
    let f = Spot::on(&cut(k.s.torso(5.6), 0.0), Side::Front, 0.0, B::Chest, u);
    let (wx, wy, ww, wh, deep) = (-1.42f32, 0.6f32, 7.0f32, 9.4f32, 1.30f32);
    // a window with the light on, and it is the only light in the corridor
    if gone(k, 230, 2.5, 0.38) { f.tile(k, [wx, wy, ww, wh], 0.05, Dab::Black) } else { f.pic(k, [wx, wy, ww, wh], [POT, 0, 4, 4], 0.05) }
    for s in [-1.0f32, 1.0] {
        f.slab(k, [wx + s * (ww + 0.42) * 0.5, wy, 0.42, wh + 0.84], -0.1, deep, Dab::Joint);
        f.slab(k, [wx, wy + s * (wh + 0.42) * 0.5, ww, 0.42], -0.1, deep, Dab::Joint);
    }
    const TINS: [u32; 4] = [0xC23A2E, 0x3E7E4C, 0xD8A636, 0x3A5E9E];
    for j in 0..4 {
        let y = wy + wh * 0.5 - (j as f32 + 1.0) * wh / 4.0;
        f.slab(k, [wx, y + 0.06, ww, 0.16], 0.02, deep - 0.25, Dab::Joint);
        for i in 0..5 {
            let x = wx - ww * 0.5 + ww / 5.0 * (i as f32 + 0.5);
            // a little ticket under each
            in_colour(k, CREAM, |k| f.slab(k, [x, y - 0.12, 0.90, 0.42], deep - 0.27, deep - 0.20, Dab::ShellLight));
            // (one row is short, and one has been stuck since before it was moved here)
            let stuck = j == 2 && i == 3;
            if j == 1 && i == 1 || gone(k, 180 + (j * 5 + i) as i64, 1.6, 0.26) { continue }
            let c = f.at(x, y + 1.02, 0.62 + if stuck { 0.35 } else { 0.0 });
            let ax = if stuck { f.o() * 0.62 + Y } else { Y };
            in_colour(k, TINS[(j + (i == 4 && j == 0) as usize) % 4], |k| k.hub(c, ax, 0.53 * u, 1.42 * u, 8, Dab::ShellLight, Dab::ShellLight, f.w));
            let up = ax.normalize();
            in_colour(k, CREAM, |k| k.hub(c, ax, 0.555 * u, 0.44 * u, 8, Dab::ShellLight, Dab::ShellLight, f.w));
            k.hub(c + up * 0.72 * u, ax, 0.45 * u, 0.10 * u, 8, Dab::Joint, Dab::Joint, f.w);
        }
    }
    // on the right, where one tells it what one wants
    let x = 4.02f32;
    f.pad(k, [x, 0.6, 2.2, 10.2], 0.22, 0.06, Dab::ShellDark);
    let g = f.go(x, 0.0, 0.22);
    in_colour(k, CREAM, |k| g.slab(k, [0.0, 4.9, 1.8, 0.9], 0.0, 0.05, Dab::ShellLight));
    g.go(0.0, 0.0, 0.05).text(k, "COINS", 0.0, 4.9, 0.38, Dab::Black);
    g.pad(k, [0.0, 3.55, 1.5, 1.3], 0.16, 0.2, Dab::Joint);
    g.go(0.0, 0.0, 0.16).tile(k, [0.0, 3.55, 0.20, 0.85], 0.03, Dab::Black);
    for j in 0..4 { for i in 0..2 { g.slab(k, [-0.45 + 0.9 * i as f32, 2.1 - 0.72 * j as f32, 0.66, 0.50], 0.0, 0.20, if gone(k, 210 + j as i64 * 2 + i as i64, 1.2, 0.2) { Dab::Black } else { Dab::ShellLight }) } }
    g.pad(k, [0.0, -1.55, 1.5, 0.75], 0.14, 0.1, Dab::Black);
    g.go(0.0, 0.0, 0.14).tile(k, [0.0, -1.55, 1.1, 0.16], 0.03, Dab::Own);
    g.cup(k, 0.0, -3.2, [0.78, 0.72], [0.0, 0.22], 10, Dab::Joint, Dab::Black);
    g.tint_text(k, "RETURN", [0.0, -4.15], 0.36, CREAM);
    // and the flap one has to put a hand in
    let h = Spot::on(&cut(k.s.torso(11.6), 0.0), Side::Front, 0.0, B::Chest, u);
    h.well(k, [-1.42, 0.0, 6.1, 1.7], 0.28, 0.30, Dab::Joint, Dab::Black);
    if !gone(k, 220, 1.8, 0.4) {
        h.go(-1.42, 0.72, 0.24).lean(-7.0).slab(k, [0.0, -0.72, 5.9, 1.45], 0.0, 0.10, Dab::ShellDark);
        h.go(-1.42, 0.72, 0.24).lean(-7.0).go(0.0, 0.0, 0.10).tint_text(k, "PUSH", [0.0, -0.72], 0.66, CREAM);
    }
    let q = cut(k.s.torso(12.9), 0.0);
    let n = k.b.v.len();
    k.band(&q, 0.06 * u, 0.7 * u, Dab::ShellLight, W::one(B::Chest));
    paint_over(k, n, Dab::ShellLight, col(CREAM));
    for side in [-1.0f32, 1.0] {
        let o = Spot::on(&cut(k.s.torso(9.6), 0.0), Side::Out, side, B::Chest, u);
        in_colour(k, CREAM, |k| { for (a, b) in [(1.6f32, 2.6f32), (0.4, 1.0)] { o.bar(k, [-2.8, -side * a * 0.6 + b], [2.8, side * a * 0.6 + b], 0.55, 0.0, 0.06, Dab::ShellLight) } });
    }
    let b = Spot::on(&cut(k.s.torso(6.2), 0.0), Side::Back, 0.0, B::Chest, u);
    b.louvres(k, [0.0, -2.6, 8.4, 4.6], 7, Dab::Black, Dab::ShellDark);
    b.pad(k, [0.0, 3.2, 8.0, 3.4], 0.10, 0.06, Dab::ShellDark);
    let n = k.b.v.len();
    b.go(0.0, 0.0, 0.10).text(k, "DO NOT ROCK", 0.0, 3.9, 0.82, Dab::ShellLight);
    b.go(0.0, 0.0, 0.10).text(k, "IT CAN FEEL THAT", 0.0, 2.6, 0.52, Dab::ShellLight);
    paint_over(k, n, Dab::ShellLight, col(CREAM));
    k.hose(&[b.at(3.4, -5.6, 0.0), b.at(3.95, -6.8, 0.7), b.at(3.2, -8.4, 0.8), b.at(1.6, -8.0, 0.7), b.at(1.2, -6.6, 0.5)], 0.24 * u, Dab::Black, &|_| W::one(B::Chest));
}

pub fn colby_arm(k: &mut Kit) {
    COLBY.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, _, fo, ha, ..] = l.upper;
    let q = COLBY.cut(k.s.arm(side, 17.6));
    let n = k.b.v.len();
    k.band(&q, 0.08 * u, 0.8 * u, Dab::ShellLight, W::one(fo));
    paint_over(k, n, Dab::ShellLight, col(CREAM));
    k.hub(l.wrist + Y * 0.15 * u, Y, 0.80 * u, 1.0 * u, 8, Dab::Rubber, Dab::Black, W::one(ha));
    if !k.clad.gloves {
        k.grip(l.wrist - Y * 0.25 * u, l.hand * 0.98, Dab::Rubber, Some(Dab::ShellLight));
    }
    if k.clad.sleeve < 12 {
        let o = COLBY.on(k, 14.6, Side::Out);
        in_colour(k, CREAM, |k| o.text(k, if side > 0.0 { "TAKE" } else { "GIVE" }, 0.0, 0.0, 0.62, Dab::ShellLight));
    }
}

pub fn colby_leg(k: &mut Kit) {
    COLBY_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    if k.clad.legs < 14 {
        let q = COLBY_LEG.cut(k.s.leg(side, 21.6));
        k.band(&q, 0.08 * u, 1.9 * u, Dab::Joint, W::one(l.bones[1]));
        let f = COLBY_LEG.on(k, 17.0, Side::Front);
        in_colour(k, CREAM, |k| f.slab(k, [0.0, 0.6, 2.6, 0.5], 0.0, 0.06, Dab::ShellLight));
    }
    if !k.clad.shoes {
        // feet that can be screwed up and down until it stands level
        let ft = l.bones[2];
        shoe(k, 2.2, Dab::SecondDark);
        k.hub(l.ankle + Y * 0.3 * u, Y, 1.15 * u, 0.5 * u, 6, Dab::Joint, Dab::Joint, W::one(ft));
    }
}

pub fn colby_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    coat(c, q, seat, Stuff::Enamel, (0xD8472E, Stuff::Enamel), 0xFFF2CC, &|x: &Tx, i: Ink| {
        let h = half(x);
        match x.part {
            Part::Torso if x.face % 2 == 1 && (off(x).abs() - 3.4).abs() < 0.3 && h < 26 => i.seam(0.5),
            Part::Leg(_) if h == 20 => i.seam(0.5),
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- sower: the seed drill

const SOWER: Limbs = Limbs { up: (2.6, 8.4), low: (10.9, 18.7), corner: 0.34, swell: 0.0, end: 0.22, top: Turn::Disc(1.10, 2.6, 1.75, Dab::Second), mid: Turn::Disc(0.90, 2.4, 1.25, Dab::Second), works: Works::Hydraulic };
const SOWER_LEG: Limbs = Limbs { up: (2.2, 11.0), low: (14.0, 23.4), corner: 0.34, swell: 0.0, end: 0.24, top: Turn::Disc(1.40, 3.4, 2.20, Dab::Second), mid: Turn::Disc(1.15, 3.0, 1.65, Dab::Second), works: Works::Hydraulic };

/// Straw, out of a gap: so many stalks of it from a place, pointing this way and that about `d`.
fn straw(k: &mut Kit, c: Vec3, d: Vec3, spread: f32, n: usize, long: f32, w: W) {
    for i in 0..n {
        let h = |j: i64| crate::rng::hash01(k.l.seed as u64 ^ 0x57AA, &[i as i64, j, (c.x * 8.0 + c.y * 3.0) as i64]);
        let o = Vec3::new(h(1) - 0.5, h(2) - 0.5, h(3) - 0.5) * 2.0;
        let (at, dir) = (c + o * spread * 0.45, (d + o * 0.75).normalize_or(d));
        let l = long * (0.55 + 0.7 * h(4));
        k.plate(at + dir * l * 0.45, Vec3::new(0.15 * k.k, l, 0.10 * k.k), along(dir) * Quat::from_rotation_y(h(5) * 3.0), Dab::Own, w);
    }
}

pub fn sower_head(k: &mut Kit) {
    let s = Skull::of(k).by(0.94);
    if shell::open(&k.l) {
        // an axle, a screw that carried the seed along, and a brush. There is still some in it
        k.hub(s.p(0.0, 4.75, 0.2), X, 0.55 * s.e, 11.0 * s.e, 8, Dab::Rust, Dab::Rust, HEAD);
        k.coil(s.p(-4.6, 4.75, 0.2), s.p(4.6, 4.75, 0.2), 1.9 * s.e, 4.5, 0.34 * s.e, Dab::JointDark, HEAD);
        k.block(s.p(0.0, 1.9, -1.0), Vec3::new(8.6, 0.7, 3.4) * s.e, Quat::IDENTITY, 0.16 * s.e, Dab::Rust, HEAD);
        k.dome(s.p(0.0, 1.9, -0.6), Vec3::new(3.6, 1.3, 1.8) * s.e, Quat::IDENTITY, 0.0, 1.0, 2, 10, Dab::Own, HEAD);
        for x in [-3.4f32, 0.0, 3.4] { k.hub(s.p(x, 4.75, 0.2), X, 2.5 * s.e, 0.24 * s.e, 10, Dab::JointDark, Dab::JointDark, HEAD) }
        k.rod(s.p(0.0, 8.6, 0.0), s.p(0.0, 0.6, 0.6), 0.5 * s.e, Dab::Rust, HEAD);
    }
    let e = s.e;
    let mid = 4.75;
    // a drum on its side, that the seed goes round in
    let n = k.b.v.len();
    s.case(k, &[[5.6, 3.7, 3.7, 3.7], [5.2, 4.15, 4.15, 4.15], [2.6, 4.25, 4.25, 4.25], [-2.6, 4.25, 4.25, 4.25], [-5.2, 4.15, 4.15, 4.15], [-5.6, 3.7, 3.7, 3.7]], 0.52, 0.06, None);
    let o = s.o;
    moved(k, n, |v| { let d = v - o; Vec3::new(o.x + d.y, o.y + mid * e - d.x, o.z + d.z) });
    for side in [-1.0f32, 1.0] {
        let g = s.side(side, 5.6, mid, 0.0);
        g.cup(k, 0.0, 0.0, [3.1, 2.9], [-0.2, 0.35], 14, Dab::Second, Dab::Black);
        for i in 0..6 { g.turn(30.0 + 60.0 * i as f32).slab(k, [0.0, 1.55, 0.62, 2.9], 0.1, 0.46, Dab::Second) }
        g.pie(k, [0.0, 0.0], [2.45, 2.95], [0.0, 360.0], 0.42, Dab::Second, WHITE);
        g.cup(k, 0.0, 0.0, [0.95, 0.75], [0.2, 0.85], 10, Dab::Second, Dab::JointDark);
        // two hoops round it
        let f = s.front(mid, 4.25).go(-side * 2.62, 0.0, 0.0);
        // windows, to see how much there was left
        f.cup(k, 0.0, 0.1, [2.25, 2.15], [-0.9, 0.42], 14, Dab::Second, Dab::Black);
        lens(k, &f.go(0.0, 0.1, 0.43), [0.0, 0.0], [1.86, 1.86], 0.30, 14, [if side > 0.0 { 13.0 } else { 39.0 }, 16.0, 12.0, 12.0]);
        f.corners(k, [0.0, 0.1, 3.0, 3.0], 0.17, Dab::JointDark);
    }
    // the coulters under it: seven holes, and a slide that opens them
    let f = s.front(1.55, 3.45).lean(-28.0);
    f.pad(k, [0.0, 0.0, 6.6, 1.7], 0.30, 0.10, Dab::ShellDark);
    tube(k, &f.go(0.0, 0.0, 0.33), [0.0, 0.0, 6.1, 1.3], 0.0, 1, [4.0, 36.0, 44.0, 9.4]);
    // and the hopper on top, where the birds used to sit
    if !k.clad.hat { k.hull(s.p(0.0, 9.6, 0.0), Quat::IDENTITY, &[[1.85 * e, 3.5 * e, 2.9 * e, 0.0, 0.0], [1.55 * e, 3.6 * e, 3.0 * e, 0.0, 0.0], [-0.8 * e, 2.1 * e, 1.75 * e, 0.0, 0.0], [-1.3 * e, 2.0 * e, 1.7 * e, 0.0, 0.0]], 0.22, Dab::Shell, &|_| HEAD);
        k.hull(s.p(0.0, 11.42, 0.0), Quat::IDENTITY, &[[0.02 * e, 3.15 * e, 2.55 * e, 0.0, 0.0], [-0.1 * e, 3.15 * e, 2.55 * e, 0.0, 0.0]], 0.22, Dab::Black, &|_| HEAD);
        k.dome(s.p(0.3, 11.2, 0.1), Vec3::new(2.5, 0.75, 1.9) * e, Quat::IDENTITY, 0.0, 1.0, 2, 10, Dab::Own, HEAD);
        straw(k, s.p(2.2, 11.3, 0.8), Vec3::new(0.5, 1.0, 0.2), 0.8 * e, 5, 1.9 * e, HEAD);
    }
    s.collar(k, 1.6, 0.6, Dab::JointDark);
    let b = s.back(mid, 4.3);
    b.pad(k, [0.0, 0.0, 5.6, 4.0], 0.26, 0.12, Dab::ShellDark);
    let b = b.go(0.0, 0.0, 0.26);
    for (i, t) in ["WHEAT", "OATS", "NOTHING"].iter().enumerate() { b.text(k, t, -0.5, 1.2 - 1.2 * i as f32, 0.72, Dab::Second) }
    b.bar(k, [2.2, -1.5], [2.2, 1.5], 0.16, 0.0, 0.08, Dab::Second);
    b.slab(k, [2.2, -1.2, 0.8, 0.34], 0.0, 0.26, Dab::Trim);
}

pub fn sower_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Hydraulic);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.30, 0.0);
    let (n0, n1) = nape(k);
    k.hub(Vec3::new(0.0, (n0 + n1) * 0.5, 0.3 * u), Y, 1.15 * u, n1 - n0, 8, Dab::JointDark, Dab::JointDark, W::one(B::Neck));
    casting(k, p, (0.0, 10.8), 0.28, B::Chest, ENDS, &cut);
    let (a, b) = (k.s.torso(10.6).y, k.s.torso(13.2).y);
    stalk(k, a, b, 0.0, 2.7, 0.34, 3);
    casting(k, p, (12.9, 19.2), 0.26, B::Pelvis, ENDS, &cut);
    sockets(k, 1.1, 1.1, 1.4);
    let y0 = k.s.shoulder + 0.1 * u;
    // it has been stuffed, or it has been sleeping in something
    straw(k, Vec3::new(0.7 * u, y0, -0.9 * u), Vec3::new(0.3, 1.0, -0.5), 1.0 * u, 7, 1.7 * u, W::one(B::Chest));
    straw(k, Vec3::new(-1.2 * u, y0, 0.6 * u), Vec3::new(-0.5, 1.0, 0.3), 0.8 * u, 5, 1.6 * u, W::one(B::Chest));
    for side in [-1.0f32, 1.0] {
        straw(k, Vec3::new(side * k.s.torso(2.4).hw, k.s.torso(2.4).y, 0.0), Vec3::new(side, 0.4, -0.3), 0.9 * u, 6, 1.5 * u, W::one(B::Chest));
    }
    if k.clad.chest {
        return;
    }
    straw(k, Vec3::new(1.6 * u, a, -2.4 * u), Vec3::new(0.2, -0.6, -1.0), 1.0 * u, 6, 1.5 * u, W::one(B::Spine));
    let f = Spot::on(&cut(k.s.torso(5.2), 0.0), Side::Front, 0.0, B::Chest, u);
    // a frame of angle iron, and boards let into it
    for x in [-3.9f32, 3.9] { f.slab(k, [x, 0.0, 0.7, 9.0], -0.1, 0.30, Dab::Second) }
    for y in [4.3f32, -4.1] {
        f.slab(k, [0.0, y, 8.4, 0.75], -0.1, 0.34, Dab::Second);
        for x in [-3.9f32, 3.9] { f.go(0.0, 0.0, 0.34).bolt(k, x, y, 0.26, Dab::JointDark) }
    }
    f.pad(k, [0.0, 2.2, 4.8, 1.9], 0.18, 0.2, Dab::Second);
    f.go(0.0, 0.0, 0.18).text(k, "HARROW", 0.0, 2.6, 0.55, Dab::ShellDark);
    f.go(0.0, 0.0, 0.18).text(k, "AND TILL", 0.0, 1.8, 0.55, Dab::ShellDark);
    // how much to the acre: a wheel, a scale, and a pointer that has rusted at a little too much
    f.cup(k, -1.4, -1.2, [1.55, 1.45], [0.0, 0.42], 12, Dab::Second, Dab::ShellDark);
    for i in 0..4 { f.go(-1.4, -1.2, 0.42).turn(45.0 * i as f32 + 10.0).slab(k, [0.0, 0.0, 0.26, 2.5], 0.0, 0.12, Dab::Second) }
    f.go(-1.4, -1.2, 0.42).knob(k, 0.75, 0.75, 0.30, 0.0, 0.75, 8, Dab::Own, Dab::Own);
    for i in 0..6 { f.tile(k, [1.6, 0.1 - 0.52 * i as f32, if i % 2 == 0 { 1.1 } else { 0.6 }, 0.12], 0.05, Dab::Second) }
    f.bar(k, [2.9, -0.55], [1.9, -0.35], 0.26, 0.04, 0.20, Dab::Trim);
    // the sack on its back, and the pipe that comes round from it
    let b = Spot::on(&cut(k.s.torso(4.6), 0.0), Side::Back, 0.0, B::Chest, u);
    let sack = [[4.1f32, 1.6f32, 1.0f32], [3.2, 3.1, 1.75], [1.0, 3.7, 2.1], [-2.0, 3.9, 2.25], [-4.6, 3.6, 2.1], [-5.6, 2.6, 1.5]];
    in_colour(k, 0xB79A6C, |k| {
        let v: Vec<[f32; 5]> = sack.iter().map(|q| [q[0] * u, q[1] * u, q[2] * u, 0.0, 0.0]).collect();
        let w = W::one(B::Chest);
        k.hull(b.at(0.0, 0.0, 1.75), Quat::IDENTITY, &v, 0.42, Dab::ShellLight, &|_| w);
    });
    k.collar(b.at(0.0, 3.7, 1.75), Y, 1.75 * u, 0.42 * u, Dab::JointDark, b.w);
    for i in 0..5 { let a = i as f32 * 1.26; in_colour(k, 0xB79A6C, |k| k.plate(b.at(a.sin() * 0.9, 4.7, 1.75 + a.cos() * 0.6), Vec3::new(1.0, 1.4, 0.3) * u, Quat::from_rotation_y(a), Dab::ShellLight, b.w)) }
    in_colour(k, 0x5A4630, |k| { b.go(0.0, 0.0, 3.98).text(k, "SEED", 0.0, -1.2, 1.3, Dab::ShellLight) });
    for x in [-2.9f32, 2.9] { let s = Spot { c: Vec3::new(x * u, k.s.shoulder + 0.08 * u, 0.0), r: X, u: Vec3::NEG_Z, w: b.w, e: u }; s.slab(k, [0.0, -0.3, 0.9, 5.2], -0.05, 0.20, Dab::JointDark) }
    // a belt of rope
    let q = cut(k.s.torso(14.0), 0.0);
    let n = k.b.v.len();
    k.band(&q, 0.24 * u, 0.42 * u, Dab::Own, W::one(B::Pelvis));
    k.band(&Sec { y: q.y - 0.44 * u, ..q }, 0.24 * u, 0.42 * u, Dab::Own, W::one(B::Pelvis));
    let _ = n;
    let h = Spot::on(&q, Side::Front, 0.0, B::Pelvis, u);
    k.ball(h.at(-1.5, -0.2, 0.35), Vec3::splat(0.55 * u), Dab::Own, h.w);
    for d in [-0.25f32, 0.35] { k.hose(&[h.at(-1.5, -0.4, 0.40), h.at(-1.5 + d, -1.6, 0.45), h.at(-1.5 + d * 1.8, -2.9, 0.40)], 0.19 * u, Dab::Own, &|_| W::one(B::Pelvis)) }
}

pub fn sower_arm(k: &mut Kit) {
    SOWER.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    // spokes on the wheel at its shoulder
    let c = l.shoulder + X * side * 1.72 * u;
    let g = Spot { c, r: Vec3::new(0.0, 0.0, -side), u: Y, w: W::one(up), e: u };
    for i in 0..5 { g.turn(72.0 * i as f32).tile(k, [0.0, 0.95, 0.52, 0.62], 0.02, Dab::JointDark) }
    straw(k, k.s.arm(side, 9.4).y * Y + X * l.x, Vec3::new(side * 0.4, -0.7, -0.6), 0.8 * u, 7, 1.3 * u, W::one(fo));
    k.hub(l.wrist + Y * 0.15 * u, Y, 0.80 * u, 1.0 * u, 8, Dab::JointDark, Dab::JointDark, W::one(ha));
    straw(k, l.wrist + Y * 0.6 * u, Vec3::new(side * 0.3, -1.0, -0.2), 0.8 * u, 6, 1.1 * u, W::one(fo));
    if !k.clad.gloves {
        k.grip(l.wrist - Y * 0.25 * u, l.hand, Dab::JointDark, Some(Dab::Second));
    }
    if k.made() > 0.0 && k.clad.sleeve < 9 {
        // the pipe the seed comes down, that it holds between two fingers
        let o = |r: f32, d: f32| { let q = k.s.arm(side, r); Vec3::new(q.cx + side * 0.3 * u, q.y, q.hb + d * u) };
        let (a, b, c, d, e) = (o(1.6, 0.5), o(5.4, 0.45), o(9.4, 0.75), o(14.0, 0.45), o(18.4, 0.55));
        k.hose(&[a, b, c, d, e, l.wrist + Vec3::new(side * 0.2, -1.6, 0.9) * u, l.wrist + Vec3::new(side * 0.1, -4.2, 0.2) * u], 0.36 * u, Dab::Rubber, &move |t| if t < 0.36 { W::one(up) } else if t < 0.70 { W::one(fo) } else { W::one(ha) });
        k.cone(l.wrist + Vec3::new(side * 0.1, -4.0, 0.2) * u, l.wrist + Vec3::new(side * 0.1, -5.6, -0.1) * u, 0.44 * u, 0.24 * u, 8, Dab::Second, Dab::Black, W::one(ha));
    }
}

pub fn sower_leg(k: &mut Kit) {
    SOWER_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    let [_, sh, ft, toe] = l.bones;
    let x = k.s.leg(side, 12.5).cx;
    straw(k, Vec3::new(x, l.knee.y, 0.0), Vec3::new(side * 0.3, -0.5, -1.0), 1.0 * u, 9, 1.5 * u, W::one(sh));
    if k.clad.legs < 14 {
        let f = SOWER_LEG.on(k, 18.0, Side::Front);
        f.slab(k, [0.0, 0.0, 1.0, 5.6], -0.05, 0.16, Dab::Second);
        for y in [2.2f32, 0.0, -2.2] { f.go(0.0, 0.0, 0.16).bolt(k, 0.0, y, 0.2, Dab::JointDark) }
    }
    if !k.clad.shoes {
        // clogs, cut from one piece of willow, with the bark still under them
        let c = Vec3::new(l.ankle.x, l.sole, 0.0);
        let z0 = k.rest.at(toe).z;
        let on = |p: Vec3| W::mix(ft, toe, ((z0 - p.z) / (1.2 * u) + 0.5).clamp(0.0, 1.0));
        let cut = |z: f32, w: f32, top: f32, low: f32| [z * l.foot, w * l.wide * 0.5, (top - low) * 0.5 * u, 0.0, -(top + low) * 0.5 * u];
        in_colour(k, 0xB48A58, |k| k.hull(c, rx(90.0), &[cut(0.32, 0.72, 1.7, 0.25), cut(0.25, 0.98, 2.2, 0.0), cut(0.0, 0.98, 2.2, 0.15), cut(-0.22, 1.05, 2.3, 0.0), cut(-0.48, 1.02, 2.0, 0.1), cut(-0.66, 0.66, 1.9, 0.7), cut(-0.76, 0.30, 2.3, 1.7)], 0.42, Dab::ShellLight, &on));
        k.hub(Vec3::new(l.ankle.x, l.sole + 2.15 * u, 0.4 * u), Y, 1.25 * u, 0.3 * u, 10, Dab::Black, Dab::Black, W::one(ft));
        straw(k, Vec3::new(l.ankle.x, l.sole + 2.1 * u, 0.3 * u), Y, 1.3 * u, 9, 1.2 * u, W::one(ft));
        k.rod(l.ankle - Y * 0.8 * u, l.ankle + Y * 1.0 * u, 0.62 * u, Dab::JointDark, W::one(ft));
    }
}

pub fn sower_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    coat(c, q, seat, Stuff::Enamel, (0xCDB067, Stuff::Cloth), 0xFFC860, &|x: &Tx, i: Ink| {
        let (h, g) = (half(x), x.gx * 2 + x.sub[0]);
        // it has stood out in a good many summers
        let n = crate::noise::tile_value(seed ^ 0xFA12, g as f32 / 7.0, h as f32 / 12.0, 64);
        let i = if n > 0.62 { Ink { c: i.c.mix(Rgb::hex(0xA8AE88), 0.42), ..i } } else { i };
        match x.part {
            // boards, one beside another
            Part::Torso if h < 22 && g % 7 == 0 => i.seam(0.4),
            Part::Head if h % 5 == 0 => i.seam(0.6),
            Part::Arm(_) if h == 20 => i.seam(0.5),
            Part::Leg(_) if h >= 40 => Ink { c: i.c.mix(Rgb::hex(0x6B5236), 0.55), ..i },
            _ => { let _ = t; i }
        }
    });
}

// ---------------------------------------------------------------- rime: the cold store

const RIME: Limbs = Limbs { up: (2.6, 8.3), low: (11.0, 18.4), corner: 0.34, swell: 0.02, end: 0.34, top: Turn::Sleeve(1.5, 0.28, 3), mid: Turn::Sleeve(1.36, 0.26, 4), works: Works::Hydraulic };
const RIME_LEG: Limbs = Limbs { up: (2.2, 11.0), low: (14.2, 22.8), corner: 0.32, swell: 0.02, end: 0.34, top: Turn::Sleeve(1.8, 0.28, 3), mid: Turn::Sleeve(1.65, 0.30, 4), works: Works::Hydraulic };
const FROST: u32 = 0xF2F7FA;

/// What hangs along an edge when nobody has defrosted it: from one place to another, so many, and how long the longest is.
fn icicles(k: &mut Kit, f: &Spot, a: [f32; 2], b: [f32; 2], n: usize, long: f32) {
    for i in 0..n {
        let h = |j: i64| crate::rng::hash01(k.l.seed as u64 ^ 0x1C1C, &[i as i64, j, (f.c.y * 5.0 + f.c.z * 3.0) as i64]);
        let t = (i as f32 + 0.25 + 0.5 * h(1)) / n as f32;
        let (x, y) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
        let l = long * (0.35 + 0.65 * h(2));
        let r = 0.13 + 0.10 * h(3);
        let v = k.b.v.len();
        k.cone(f.at(x, y + 0.1, 0.0), f.at(x, y - l, 0.0), r * f.e, 0.03 * f.e, 4, Dab::ShellLight, Dab::ShellLight, f.w);
        paint_over(k, v, Dab::ShellLight, col(0xD6EDF6));
    }
}
/// And what lies along the top of one: low heaps of it, in a row.
fn drift(k: &mut Kit, f: &Spot, a: [f32; 2], b: [f32; 2], n: usize, high: f32) {
    let (p, q) = (f.at(a[0], a[1], 0.0), f.at(b[0], b[1], 0.0));
    let long = (p - q).length() / n as f32;
    for i in 0..n {
        let h = |j: i64| crate::rng::hash01(k.l.seed as u64 ^ 0xF057, &[i as i64, j, (p.y * 5.0 + p.x * 3.0) as i64]);
        let c = p.lerp(q, (i as f32 + 0.5) / n as f32);
        let v = k.b.v.len();
        let up = high * (0.55 + 0.6 * h(1));
        // (wider underneath than on top, as snow lies: so it is cut upside down)
        let size = Vec3::new(long * (1.05 + 0.4 * h(2)), up * f.e, (0.65 + 0.5 * h(3)) * f.e);
        k.wedge(c + Y * up * 0.18 * f.e, size, Quat::from_rotation_arc(X, (p - q).normalize_or(X)) * rx(180.0), Vec2::new(0.74, 0.55), Dab::ShellLight, f.w);
        paint_over(k, v, Dab::ShellLight, col(FROST));
    }
}
/// Ribs round something, from row to row: what keeps the cold in.
fn ribs(k: &mut Kit, p: Part, (r0, r1): (f32, f32), n: usize, t: f32, w: B, cut: &dyn Fn(Sec) -> Sec) {
    for i in 0..n {
        let r = r0 + (r1 - r0) * (i as f32 + 0.5) / n as f32;
        let q = cut(sec(k, p, r));
        let h = (sec(k, p, r0).y - sec(k, p, r1).y) / n as f32;
        k.band(&q, t * k.k, h * 0.58, Dab::Shell, W::one(w));
    }
}

pub fn rime_head(k: &mut Kit) {
    let s = Skull::of(k).by(0.97);
    if shell::open(&k.l) {
        core(k, &s, [0.6, 9.8], 2.2, 7.4);
        // the pipe that made it cold goes round and round in there, white with it
        for i in 0..6 {
            let y = 2.0 + 1.35 * i as f32;
            in_colour(k, 0xE4EEF0, |k| k.hose(&[s.p(-3.4, y, 0.6), s.p(3.2, y + 0.2, 0.6), s.p(3.8, y + 0.75, 0.6), s.p(3.2, y + 1.2, 0.6)], 0.24 * s.e, Dab::ShellLight, &|_| HEAD));
        }
        k.block(s.p(0.0, 5.2, -2.6), Vec3::new(7.6, 5.0, 1.6) * s.e, Quat::IDENTITY, 0.3 * s.e, Dab::JointDark, HEAD);
    }
    let e = s.e;
    let slices = [[10.2, 4.8, 4.2, 4.2], [9.7, 5.35, 4.75, 4.75], [0.95, 5.35, 4.75, 4.75], [0.4, 4.8, 4.2, 4.2]];
    s.case(k, &slices, 0.20, 0.0, None);
    s.collar(k, 2.0, 0.7, Dab::Rubber);
    for i in 0..5 {
        let y = 1.9 + 1.7 * i as f32;
        k.band(&Sec { y: s.o.y + y * e, cx: 0.0, cz: s.o.z, hw: 5.35 * e, hf: 4.75 * e, hb: 4.75 * e, ch: 0.95 * e, bu: 0.0 }, 0.16 * e, 0.95 * e, Dab::Shell, HEAD);
    }
    // a door, with its rubber round it, and in the door two thermometers
    let f = s.front(5.2, 4.75);
    f.pad(k, [0.0, 0.0, 9.6, 8.2], 0.62, 0.14, Dab::Rubber);
    f.pad(k, [0.0, 0.0, 8.8, 7.4], 0.86, 0.12, Dab::ShellLight);
    let g = f.go(0.0, 0.0, 0.86);
    tube(k, &g.go(0.0, 0.0, 0.02), [0.0, 0.0, 8.2, 6.9], 0.0, 1, [1.0, 5.0, 50.0, 42.0]);
    for side in [-1.0f32, 1.0] {
        // the glass of them stands out, and one can put a finger on it
        let x = side * 1.80;
        for d in [-0.62f32, 0.62] { k.rod(g.at(x + d, 3.0, 0.08), g.at(x + d, 0.35, 0.08), 0.08 * e, Dab::Joint, HEAD) }
        g.slab(k, [x, 3.1, 1.7, 0.30], 0.0, 0.26, Dab::Joint);
        // hinges on one side of it, and a handle on the other
        if side < 0.0 { for y in [2.4f32, -2.4] { f.slab(k, [-4.95, y, 1.0, 1.3], -0.2, 0.75, Dab::Joint) } }
    }
    f.go(4.75, 0.0, 0.70).grab(k, [0.0, 1.5], [0.0, -1.5], 0.26, 0.72, Dab::Joint);
    // nobody has had a cloth to it
    drift(k, &s.front(9.95, 4.6), [-4.9, 0.0], [4.9, 0.0], 7, 0.85);
    icicles(k, &s.front(9.35, 5.75), [-4.4, 0.0], [4.4, 0.0], 9, 1.9);
    icicles(k, &s.front(0.75, 5.0), [-3.9, 0.0], [3.9, 0.0], 7, 1.2);
    for side in [-1.0f32, 1.0] {
        drift(k, &s.side(side, 5.2, 9.9, 0.0), [-3.9, 0.0], [3.9, 0.0], 5, 0.7);
        icicles(k, &s.side(side, 5.55, 0.8, 0.0), [-3.4, 0.0], [3.4, 0.0], 5, 1.0);
    }
    // and the works on top, in a drum, as they had them when people first dared to keep one indoors
    for i in 0..if k.clad.hat { 0 } else { 4 } {
        let y = 10.35 + 0.62 * i as f32;
        k.hull(s.p(0.0, y, 0.2), Quat::IDENTITY, &[[0.24 * e, 2.75 * e, 2.75 * e, 0.0, 0.0], [0.12 * e, 3.0 * e, 3.0 * e, 0.0, 0.0], [-0.12 * e, 3.0 * e, 3.0 * e, 0.0, 0.0], [-0.24 * e, 2.75 * e, 2.75 * e, 0.0, 0.0]], 0.56, Dab::Second, &|_| HEAD);
    }
    if !k.clad.hat {
        k.hub(s.p(0.0, 11.1, 0.2), Y, 2.35 * e, 2.3 * e, 12, Dab::SecondDark, Dab::SecondDark, HEAD);
        k.lathe(s.p(0.0, 12.4, 0.2), Quat::IDENTITY, &[(0.55 * e, 1.0 * e), (0.30 * e, 2.0 * e), (0.0, 2.6 * e), (-0.2 * e, 2.6 * e)], 12, Dab::Second, HEAD);
        k.knob_up(s.p(0.0, 12.9, 0.2), 0.45 * e, 0.40 * e, Dab::Joint, HEAD);
        drift(k, &s.front(12.75, 1.2), [-1.5, 0.0], [1.5, 0.0], 3, 0.55);
    }
    let b = s.back(5.4, 4.75);
    b.pad(k, [0.0, 0.0, 5.6, 5.6], 0.36, 0.16, Dab::Second);
    let g = b.go(0.0, 0.0, 0.36);
    g.pie(k, [0.0, 0.0], [0.0, 2.2], [0.0, 360.0], 0.03, Dab::Black, WHITE);
    for i in 0..5 { g.turn(72.0 * i as f32).tile(k, [0.0, 1.15, 0.8, 1.8], 0.05, Dab::JointDark) }
    for i in 0..3 { g.pie(k, [0.0, 0.0], [0.7 * i as f32 + 0.62, 0.7 * i as f32 + 0.76], [0.0, 360.0], 0.12, Dab::Joint, WHITE) }
    for x in [-1.0f32, 1.0] { let n = k.b.v.len(); k.hose(&[s.p(x * 1.9, 10.4, 2.0), s.p(x * 2.2, 10.7, 4.6), s.p(x * 2.3, 9.0, 5.5), s.p(x * 2.2, 8.2, 4.9)], 0.20 * e, Dab::ShellLight, &|_| HEAD); paint_over(k, n, Dab::ShellLight, col(0xC07A4E)) }
}

pub fn rime_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Hydraulic);
    }
    let p = Part::Torso;
    let c = |q: Sec| Kit::cast(q, 0.24, 0.0);
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.24, 0.0);
    let (n0, n1) = nape(k);
    k.hub(Vec3::new(0.0, (n0 + n1) * 0.5, 0.3 * u), Y, 1.9 * u, n1 - n0, 10, Dab::Rubber, Dab::Black, W::one(B::Neck));
    casting(k, p, (0.0, 11.6), 0.40, B::Chest, ENDS, &cut);
    let (a, b) = (k.s.torso(11.4).y, k.s.torso(14.0).y);
    stalk(k, a, b, 0.0, 3.5, 0.38, 3);
    casting(k, p, (13.7, 19.0), 0.34, B::Pelvis, ENDS, &cut);
    sockets(k, 1.5, 1.4, 1.6);
    if !k.clad.chest {
        ribs(k, p, (0.9, 10.9), 6, 0.20, B::Chest, &c);
        let f = Spot::on(&c(k.s.torso(5.8)), Side::Front, 0.0, B::Chest, u);
        // it is what one is shut in with
        f.pad(k, [0.0, 0.0, 8.5, 8.8], 0.42, 0.10, Dab::Rubber);
        f.pad(k, [0.0, 0.0, 7.8, 8.1], 0.70, 0.08, Dab::ShellLight);
        let g = f.go(0.0, 0.0, 0.70);
        for y in [2.7f32, -2.7] {
            g.slab(k, [-2.5, y, 3.7, 0.85], 0.0, 0.30, Dab::Joint);
            g.go(0.0, 0.0, 0.30).bolt(k, -1.2, y, 0.22, Dab::JointDark);
            g.go(0.0, 0.0, 0.30).bolt(k, -3.2, y, 0.22, Dab::JointDark);
            k.rod(f.at(-4.45, y + 0.75, 0.5), f.at(-4.45, y - 0.75, 0.5), 0.42 * u, Dab::Joint, g.w);
        }
        // the lever that shuts it. There is another on the inside, or there was
        g.pad(k, [2.6, 0.0, 1.5, 1.8], 0.24, 0.2, Dab::JointDark);
        k.block(g.at(1.2, 0.0, 0.85), Vec3::new(4.8, 0.62, 0.62) * u, Quat::IDENTITY, 0.18 * u, Dab::Joint, g.w);
        k.rod(g.at(2.6, 0.0, 0.9), g.at(2.6, 0.0, 0.1), 0.42 * u, Dab::Joint, g.w);
        in_colour(k, 0xD0512E, |k| k.block(g.at(-1.0, 0.0, 0.85), Vec3::new(1.4, 0.80, 0.80) * u, Quat::IDENTITY, 0.2 * u, Dab::ShellLight, g.w));
        g.text(k, "-18", 1.35, 2.55, 1.25, Dab::Second);
        g.pie(k, [3.15, 3.0], [0.16, 0.30], [0.0, 360.0], 0.03, Dab::Second, WHITE);
        g.text(k, "PUSH HARD", 1.45, -2.3, 0.50, Dab::Trim);
        g.text(k, "TO GET OUT", 1.45, -3.1, 0.50, Dab::Trim);
        drift(k, &Spot::on(&c(k.s.torso(0.25)), Side::Front, 0.0, B::Chest, u).go(0.0, 0.0, -0.3), [-4.7, 0.0], [4.7, 0.0], 8, 0.8);
        icicles(k, &f.go(0.0, -4.3, 0.55), [-3.8, 0.0], [3.8, 0.0], 8, 1.3);
        // what keeps it cold, and is itself quite warm
        let b = Spot::on(&c(k.s.torso(5.6)), Side::Back, 0.0, B::Chest, u);
        b.cake(k, [0.0, 0.4], &[[2.0, 3.45, 3.5], [1.6, 3.85, 3.9], [0.0, 3.95, 4.0]], 0.14, Dab::Second);
        let g = b.go(0.0, 0.4, 2.0);
        g.pie(k, [-0.9, 0.6], [0.0, 2.2], [0.0, 360.0], 0.03, Dab::Black, WHITE);
        for i in 0..6 { g.go(-0.9, 0.6, 0.0).turn(60.0 * i as f32 + 10.0).tile(k, [0.0, 1.1, 0.72, 1.8], 0.05, Dab::JointDark) }
        for i in 0..3 { g.pie(k, [-0.9, 0.6], [0.7 * i as f32 + 0.62, 0.7 * i as f32 + 0.76], [0.0, 360.0], 0.12, Dab::Joint, WHITE) }
        for i in 0..4 { let y = -2.3 - 0.45 * i as f32; let n = k.b.v.len(); k.rod(g.at(-3.0, y, 0.16), g.at(3.0, y, 0.16), 0.13 * u, Dab::ShellLight, g.w); paint_over(k, n, Dab::ShellLight, col(0xC07A4E)) }
        g.slits(k, [2.4, 0.8, 1.3, 3.0], 5, Dab::Black);
        for side in [-1.0f32, 1.0] {
            drift(k, &Spot::on(&c(k.s.torso(0.2)), Side::Out, side, B::Chest, u).go(0.0, 0.0, -0.4), [-2.4, 0.0], [2.4, 0.0], 3, 0.75);
        }
    }
    if k.clad.hips || k.clad.skirt || k.clad.chest {
        return;
    }
    ribs(k, p, (14.6, 18.6), 2, 0.18, B::Pelvis, &c);
    // strips, such as one walks through backwards with a trolley
    let q = c(k.s.torso(15.0));
    k.band(&q, 0.62 * u, 0.62 * u, Dab::JointDark, W::one(B::Pelvis));
    for (s, z) in [(Side::Front, 0.62f32), (Side::Back, 0.62)] {
        let f = Spot::on(&q, s, 0.0, B::Pelvis, u);
        for i in 0..6 {
            if gone(k, 240 + i as i64 + (s == Side::Back) as i64 * 10, 1.4, 0.22) { continue }
            let x = -3.5 + 1.4 * i as f32;
            let long = 6.6 + 0.35 * ((i * 7 + 3) % 4) as f32;
            let n = k.b.v.len();
            let h = f.go(x, 0.0, z + 0.05 * (i % 2) as f32).lean(-3.0 - (i % 3) as f32);
            h.slab(k, [0.0, -long * 0.5 + 0.2, 1.46, long], 0.0, 0.09, Dab::ShellLight);
            paint_over(k, n, Dab::ShellLight, col(if i % 2 == 0 { 0xC4D8D2 } else { 0xAEC8C6 }));
        }
    }
}

pub fn rime_arm(k: &mut Kit) {
    RIME.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    if k.clad.sleeve == 0 {
        let c = l.shoulder + X * side * 0.05 * u;
        k.hull(c, Quat::IDENTITY, &[[1.95 * u, 1.2 * u, 1.5 * u, 0.0, 0.0], [1.45 * u, 1.86 * u, 2.15 * u, 0.0, 0.0], [-0.9 * u, 1.95 * u, 2.25 * u, 0.0, 0.0], [-1.4 * u, 1.68 * u, 1.95 * u, 0.0, 0.0]], 0.34, Dab::Shell, &|_| W::one(up));
        let o = Spot { c: c + X * side * 1.93 * u, r: Vec3::new(0.0, 0.0, -side), u: Y, w: W::one(up), e: u };
        o.slab(k, [0.0, 0.1, 3.4, 0.42], -0.05, 0.10, Dab::Trim);
        drift(k, &Spot { c: c + Vec3::new(side * 0.5, 1.75, 0.0) * u, ..o }, [-1.7, 0.0], [1.7, 0.0], 3, 0.8);
        icicles(k, &o.go(0.0, -1.1, -0.1), [-1.9, 0.0], [1.9, 0.0], 5, 1.4);
    }
    let p = Part::Arm(side as i8);
    let c = |q: Sec| RIME.cut(q);
    if k.clad.sleeve < 9 { ribs(k, p, (4.6, 8.0), 2, 0.16, up, &c) }
    if k.clad.sleeve < 12 {
        ribs(k, p, (11.8, 17.6), 3, 0.18, fo, &c);
        let b = RIME.on(k, 17.9, Side::Back);
        icicles(k, &b.go(0.0, 0.0, 0.05), [-1.1, 0.0], [1.1, 0.0], 3, 0.9);
    }
    k.hub(l.wrist + Y * 0.15 * u, Y, 1.25 * u, 1.0 * u, 10, Dab::Trim, Dab::Trim, W::one(ha));
    if !k.clad.gloves {
        // gloves, that it was told were for its own good
        mitten(k, l.wrist - Y * 0.25 * u, l.hand * 1.02, Dab::Second, Dab::SecondDark);
    }
}

pub fn rime_leg(k: &mut Kit) {
    RIME_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    let [th, sh, ft, _] = l.bones;
    let p = Part::Leg(side as i8);
    let c = |q: Sec| RIME_LEG.cut(q);
    if k.clad.legs < 4 && !k.clad.skirt { ribs(k, p, (4.4, 10.4), 3, 0.18, th, &c) }
    if k.clad.legs < 14 {
        ribs(k, p, (15.0, 22.2), 4, 0.18, sh, &c);
        let f = RIME_LEG.on(k, 14.4, Side::Front);
        drift(k, &f.go(0.0, 0.0, 0.1), [-1.4, 0.0], [1.4, 0.0], 3, 0.6);
    }
    if !k.clad.shoes {
        shoe(k, 2.6, Dab::Second);
        let q = c(k.s.leg(side, 22.9));
        k.band(&q, 0.24 * u, 0.8 * u, Dab::Trim, W::one(sh));
        let t = Spot { c: Vec3::new(l.ankle.x, l.sole + 1.2 * u, -l.foot * 0.40), r: Vec3::NEG_X, u: Y, w: W::one(ft), e: u };
        drift(k, &t, [-1.5, 0.0], [1.5, 0.0], 3, 0.6);
    }
}

pub fn rime_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let frost = Rgb::hex(FROST);
    coat(c, q, seat, Stuff::Enamel, (0x6A7E8A, Stuff::Cloth), 0x9AF0B0, &|x: &Tx, i: Ink| {
        let (h, g) = (half(x), x.gx * 2 + x.sub[0]);
        // it gathers toward every edge, and goes no further than it can breathe
        let edge = match x.part { Part::Torso => (h as f32 * 0.5).min((25 - h).abs() as f32 * 0.5), Part::Arm(_) => ((h - 5).abs().min((h - 36).abs())) as f32 * 0.5, Part::Leg(_) => ((h - 4).abs().min((h - 45).abs())) as f32 * 0.5, _ => 3.0 };
        let n = crate::noise::tile_value(seed ^ 0xF2057, g as f32 / 3.0, h as f32 / 3.0, 64);
        let i = if n > 0.34 + 0.16 * edge { Ink { c: i.c.mix(frost, 0.72), ..i }.lit(0.4) } else { i };
        let _ = t;
        i
    });
}

// ---------------------------------------------------------------- flatpack: some assembly

/// A board: how it lies, and that its edges show what it is made of. An old one has split, or was never put back.
fn board(k: &mut Kit, mut c: Vec3, mut size: Vec3, q: Quat, w: W) {
    let thin = if size.x <= size.y && size.x <= size.z { 0 } else if size.y <= size.z { 1 } else { 2 };
    let tag = 1200 + (c.x * 3.0) as i64 * 7 + (c.y * 3.0) as i64 * 31 + (c.z * 3.0) as i64 * 131;
    if gone(k, tag, 2.9, 0.22) {
        return;
    }
    if gone(k, tag + 1, 1.9, 0.24) {
        // it has gone across the grain, and one end of it is somewhere else
        let long = if size.x >= size.y && size.x >= size.z { Vec3::X } else if size.y >= size.z { Vec3::Y } else { Vec3::Z };
        let left = 0.52 + 0.36 * crate::rng::hash01(k.l.seed as u64, &[tag, 3]);
        let s = if crate::rng::hash01(k.l.seed as u64, &[tag, 4]) < 0.3 { -1.0 } else { 1.0 };
        c += q * long * size.dot(long) * (1.0 - left) * 0.5 * s;
        // (splinters)
        let (end, across) = (c - q * long * size.dot(long) * left * 0.5 * s, size * (Vec3::ONE - long));
        size -= long * size.dot(long) * (1.0 - left);
        for i in 0..4 {
            let t = (i as f32 + 0.5) / 4.0 - 0.5;
            let wide = if across.x >= across.y && across.x >= across.z { Vec3::X * across.x } else if across.y >= across.z { Vec3::Y * across.y } else { Vec3::Z * across.z };
            let l = 0.5 + 0.9 * crate::rng::hash01(k.l.seed as u64, &[tag, 10 + i]);
            let thick = across.min_element().max(0.3 * k.k).min(0.8 * k.k) * 0.5;
            k.plate(end + q * (wide * t - long * s * l * 0.5 * k.k), long * (l * k.k) + wide * 0.22 + (Vec3::ONE - long - wide.normalize_or(Vec3::X).abs()).max(Vec3::ZERO) * thick, q, Dab::ShellDark, w);
        }
    }
    // three plies, the middle one darker, and a hair wider so that it is seen
    let s = |t: f32, o: f32| { let mut v = size + Vec3::splat(o); let mut at = Vec3::ZERO; match thin { 0 => { v.x = size.x * 0.36; at.x = size.x * t } 1 => { v.y = size.y * 0.36; at.y = size.y * t } _ => { v.z = size.z * 0.36; at.z = size.z * t } } (at, v) };
    for (t, o, d) in [(-0.32f32, 0.0f32, Dab::Shell), (0.0, 0.03, Dab::ShellDark), (0.32, 0.0, Dab::Shell)] {
        let (at, v) = s(t, o);
        k.plate(c + q * at, v, q, d, w);
    }
}
/// What holds two boards together: a disc with a slot in it, that turns half round. `turn` is how far somebody got.
fn cam(k: &mut Kit, f: &Spot, x: f32, y: f32, r: f32, turn: f32) {
    if gone(k, 260 + (x * 5.0 + y * 9.0) as i64, 1.8, 0.24) {
        f.pie(k, [x, y], [0.0, r], [0.0, 360.0], 0.03, Dab::Black, WHITE);
        return;
    }
    f.cup(k, x, y, [r, r * 0.94], [-0.1, 0.10], 10, Dab::Joint, Dab::JointDark);
    let g = f.go(x, y, 0.10).turn(turn);
    g.tile(k, [0.0, 0.0, r * 1.3, r * 0.26], 0.02, Dab::Black);
    g.tile(k, [0.0, 0.0, r * 0.26, r * 1.3], 0.02, Dab::Black);
}
/// The end of a peg.
fn dowel(k: &mut Kit, a: Vec3, b: Vec3, w: W) {
    let n = k.b.v.len();
    k.rod(a, b, 0.32 * k.k, Dab::ShellLight, w);
    paint_over(k, n, Dab::ShellLight, col(0xC79A62));
}

pub fn flatpack_head(k: &mut Kit) {
    let s = Skull::of(k);
    let e = s.e;
    let v = |x: f32, y: f32, z: f32| s.p(x, y, z);
    let b = |k: &mut Kit, c: Vec3, size: [f32; 3], q: Quat| board(k, c, Vec3::from(size) * e, q, HEAD);
    // five boards out of six. It is a box, and there is nothing in it. It has looked
    b(k, v(0.0, 5.35, -4.25), [10.0, 9.9, 0.7], rz(0.9));
    b(k, v(-4.85, 5.3, 0.1), [0.7, 9.8, 7.9], Quat::IDENTITY);
    b(k, v(4.85, 5.3, 0.1), [0.7, 9.8, 7.9], Quat::IDENTITY);
    b(k, v(0.0, 10.45, 0.0), [10.7, 0.7, 8.9], rz(-0.6));
    b(k, v(0.0, 0.75, 0.0), [9.0, 0.7, 7.9], Quat::IDENTITY);
    // (the back of it is hardboard, and was slid in as far as it would go)
    if !gone(k, 9, 2.4, 0.5) {
        in_colour(k, 0x8A6242, |k| k.plate(v(0.0, 3.9, 4.05), Vec3::new(9.0, 6.2, 0.22) * e, Quat::IDENTITY, Dab::ShellLight, HEAD));
        let g = s.back(3.9, 4.17);
        in_colour(k, 0xE8D8B4, |k| { g.text(k, "THIS SIDE IN", 0.0, 1.4, 0.72, Dab::ShellLight) });
    }
    k.block(v(0.0, 4.6, -1.4), Vec3::new(2.6, 2.0, 2.2) * e, Quat::IDENTITY, 0.2 * e, Dab::Black, HEAD);
    k.cable(&[v(0.8, 4.4, -0.3), v(1.6, 3.2, 1.0), v(0.9, 1.6, 0.8), v(0.2, 1.1, 0.4)], 0.18 * e, 0, &|_| HEAD);
    k.cable(&[v(-0.6, 4.4, -0.3), v(-1.8, 3.4, 0.6), v(-0.9, 1.8, 1.2), v(-0.2, 1.1, 0.5)], 0.16 * e, 1, &|_| HEAD);
    let f = s.front(5.35, 4.62).turn(0.9);
    tube(k, &f, [0.0, 0.0, 9.3, 9.2], 0.0, 1, [0.5, 0.5, 51.0, 50.4]);
    for side in [-1.0f32, 1.0] {
        let o = s.side(side, 5.22, 5.3, 0.0);
        for (x, y, t) in [(-2.9f32, 3.7f32, 45.0f32), (2.9, 3.7, 45.0), (-2.9, -3.7, 45.0), (2.9, -3.7, if side > 0.0 { 12.0 } else { 45.0 })] { cam(k, &o, x, y, 0.62, t) }
        o.text(k, if side > 0.0 { "B" } else { "A" }, 0.0, 0.0, 1.5, Dab::Black);
        for z in [-2.6f32, 2.4] { dowel(k, v(side * 3.6, 11.05, z), v(side * 3.6, 10.2, z), HEAD) }
    }
    s.collar(k, 1.3, 0.6, Dab::JointDark);
    k.hub(v(0.0, 0.35, 0.3), Y, 1.7 * e, 0.3 * e, 6, Dab::Joint, Dab::Joint, HEAD);
}

pub fn flatpack_torso(k: &mut Kit) {
    let u = k.k;
    let y = |k: &Kit, r: f32| k.s.torso(r).y;
    let (n0, n1) = nape(k);
    let w = W::one(B::Chest);
    k.rod(Vec3::new(0.0, n1, 0.3 * u), Vec3::new(0.0, n0 - 0.6 * u, 0.3 * u), 0.62 * u, Dab::Joint, W::one(B::Neck));
    k.hub(Vec3::new(0.0, n0 + 0.65 * u, 0.3 * u), Y, 1.3 * u, 0.42 * u, 6, Dab::Joint, Dab::Joint, w);
    // a set of shelves: two sides, a top, and whatever people put on it
    let (t, b) = (y(k, 0.35), y(k, 12.0));
    let (hw, hf, hb) = { let q = k.s.torso(5.0); (q.hw, q.hf, q.hb) };
    let (tall, deep) = (t - b, hf + hb);
    let zm = (hb - hf) * 0.5;
    let mid = (t + b) * 0.5;
    for side in [-1.0f32, 1.0] {
        board(k, Vec3::new(side * (hw - 0.36 * u), mid - 0.3 * u, zm), Vec3::new(0.72 * u, tall - 0.6 * u, deep), Quat::IDENTITY, w);
    }
    board(k, Vec3::new(0.0, t, zm), Vec3::new(hw * 2.0 + 0.5 * u, 0.72 * u, deep + 0.5 * u), Quat::IDENTITY, w);
    for r in [4.35f32, 7.6, 11.7] {
        let lost = r < 5.0 && gone(k, 11, 2.6, 0.4);
        if !lost { board(k, Vec3::new(0.0, y(k, r), zm), Vec3::new(hw * 2.0 - 1.4 * u, 0.66 * u, deep - 0.3 * u), if r < 5.0 { rz(0.0) } else { Quat::IDENTITY }, w) }
    }
    // hardboard behind the lowest of them. There was to have been some behind the others
    let (h0, h1) = (y(k, 7.45), y(k, 12.0));
    in_colour(k, 0x9A7350, |k| k.plate(Vec3::new(0.0, (h0 + h1) * 0.5, hb - 0.14 * u), Vec3::new(hw * 2.0 - 1.2 * u, h0 - h1, 0.24 * u), Quat::IDENTITY, Dab::ShellLight, w));
    // pegs, where a body would have a waist. One was missing from the packet
    let (p, c) = (k.rest.at(B::Pelvis).y, k.rest.at(B::Chest).y);
    let (y0, y1) = (y(k, 11.9), y(k, 14.6));
    for (i, (x, z)) in [(-2.3f32, -1.3f32), (2.3, -1.3), (2.3, 1.3), (-2.3, 1.3)].into_iter().enumerate() {
        if i == 3 { continue }
        let n = k.b.v.len();
        k.cone2(Vec3::new(x * u, y0, z * u), Vec3::new(x * u, y1, z * u), 0.46 * u, 0.46 * u, 8, Dab::ShellLight, Dab::ShellLight, W::mix(B::Pelvis, B::Chest, ((y0 - p) / (c - p)).clamp(0.0, 1.0)), W::one(B::Pelvis));
        paint_over(k, n, Dab::ShellLight, col(0xC79A62));
    }
    k.coil(Vec3::new(0.0, y0, 0.0), Vec3::new(0.0, y1, 0.0), 0.95 * u, 4.0, 0.24 * u, Dab::Joint, W::one(B::Spine));
    // and a drawer for hips
    let (q0, q1) = (k.s.torso(14.3), k.s.torso(18.7));
    let (h, ww, dd) = (q0.y - q1.y, k.s.torso(16.0).hw * 2.0, q0.hf + q0.hb);
    let m = (q0.y + q1.y) * 0.5;
    let pw = W::one(B::Pelvis);
    let lip = if k.clad.hips { -0.3 } else { 1.0 };
    board(k, Vec3::new(0.0, q0.y, 0.0), Vec3::new(ww + 0.4 * lip * u, 0.62 * u, dd + 0.3 * lip * u), Quat::IDENTITY, pw);
    for side in [-1.0f32, 1.0] { board(k, Vec3::new(side * (ww * 0.5 - 0.3 * u), m, 0.0), Vec3::new(0.62 * u, h, dd - 0.2 * u), Quat::IDENTITY, pw) }
    board(k, Vec3::new(0.0, m - 0.1 * u, q0.hb - 0.3 * u), Vec3::new(ww - 1.2 * u, h, 0.5 * u), Quat::IDENTITY, pw);
    board(k, Vec3::new(0.0, m - 0.1 * u, -q0.hf + (0.5 - 0.4 * lip) * u), Vec3::new(ww - 0.3 * u, h - 0.5 * u, 0.62 * u), rx(2.0), pw);
    sockets(k, 0.9, 1.0, 1.3);
    let h = Spot { c: Vec3::new(0.0, m - 0.1 * u, -q0.hf - 0.24 * u), r: Vec3::NEG_X, u: Y, w: pw, e: u };
    if !k.clad.hips && !k.clad.chest {
        h.pie(k, [0.0, 0.8], [0.0, 0.62], [90.0, 270.0], 0.03, Dab::Black, WHITE);
        h.tile(k, [0.0, 0.8, 1.24, 0.10], 0.03, Dab::Black);
        cam(k, &h, -3.2, 0.9, 0.5, 45.0);
        cam(k, &h, 3.2, 0.9, 0.5, 20.0);
        h.text(k, "X4", -2.6, -0.8, 0.8, Dab::Black);
    }
    if k.clad.chest {
        return;
    }
    let f = Spot { c: Vec3::new(0.0, y(k, 9.65), -hf + 0.35 * u), r: Vec3::NEG_X, u: Y, w, e: u };
    // the way it goes together, on the front of it, where it cannot see that itself
    let hi = (y(k, 7.75) - y(k, 11.5)) / u;
    board(k, f.c, Vec3::new(hw * 2.0 - 1.5 * u, hi * u, 0.6 * u), Quat::IDENTITY, w);
    let g = f.go(0.0, 0.0, 0.32);
    in_colour(k, 0xF0EBDD, |k| g.slab(k, [0.0, 0.0, hw * 2.0 / u - 2.2, hi - 0.6], 0.0, 0.03, Dab::ShellLight));
    let g = g.go(0.0, 0.0, 0.03);
    let man = [".kkk.", ".kkk.", "..k..", "kkkkk", "k.k.k", "..k..", ".k.k.", ".k.k."];
    let sad = [".kkk.", ".k.k.", ".kkk.", "..k..", ".kkk.", "k.k.k", "..k..", ".k.k."];
    let boxes = ["kkkkk", "k...k", "kkkkk", "k...k", "kkkkk", "k...k", "kkkkk"];
    let mark = |c: u8| (c == b'k').then_some(Dab::Black);
    for (i, d) in [man, sad].iter().enumerate() {
        let x = -2.95 + 4.0 * i as f32;
        g.text(k, ["1", "2"][i], x - 1.15, 1.0, 0.56, Dab::Black);
        g.drawn(k, &d[..], x, 0.0, 0.26, &mark);
        g.drawn(k, &boxes, x + 1.7, -0.1, 0.24, &mark);
    }
    g.bar(k, [3.0, 0.0], [4.0, 0.0], 0.16, 0.0, 0.03, Dab::Black);
    g.text(k, "?", 3.6, 0.95, 0.7, Dab::Black);
    in_colour(k, 0xB8372C, |k| { g.bar(k, [2.9, -1.3], [4.1, -0.5], 0.18, 0.0, 0.04, Dab::ShellLight); g.bar(k, [2.9, -0.5], [4.1, -1.3], 0.18, 0.0, 0.04, Dab::ShellLight) });
    // one screw left over, in the bag it came in. It has kept that where it can be found
    let c = Vec3::new(-1.6 * u, y(k, 7.6) + 1.35 * u, -hf * 0.45);
    let s = Spot { c, r: Vec3::NEG_X, u: Y, w, e: u }.turn(-7.0);
    in_colour(k, 0xDDE6E6, |k| { s.slab(k, [0.0, -0.1, 2.0, 1.9], -0.10, -0.04, Dab::ShellLight); s.slab(k, [0.0, 0.95, 2.0, 0.22], -0.12, 0.10, Dab::ShellLight) });
    let d = s.turn(38.0);
    k.rod(d.at(0.0, 0.55, 0.12), d.at(0.0, -0.75, 0.12), 0.14 * u, Dab::Joint, w);
    k.hub(d.at(0.0, 0.6, 0.12), d.u, 0.34 * u, 0.20 * u, 8, Dab::Joint, Dab::JointDark, w);
    // and on the shelf above what somebody gave it
    let c = Vec3::new(2.0 * u, y(k, 4.35) + 0.33 * u, -hf * 0.25);
    in_colour(k, 0xA85A3A, |k| k.cone(c + Y * 1.15 * u, c, 0.82 * u, 0.58 * u, 8, Dab::ShellLight, Dab::Black, w));
    if k.l.grade > 2 {
        for i in 0..6 { let a = i as f32 * 1.05; let d = Vec3::new(a.sin() * 0.6, 1.0, a.cos() * 0.6); in_colour(k, if i % 2 == 0 { 0x4E7E46 } else { 0x6A9A54 }, |k| k.plate(c + Y * 1.1 * u + d * 0.75 * u, Vec3::new(0.42, 1.5, 0.12) * u, along(d) * Quat::from_rotation_y(a), Dab::ShellLight, w)) }
    } else {
        in_colour(k, 0x7A6240, |k| k.plate(c + Vec3::new(0.3, 1.5, 0.0) * u, Vec3::new(0.12, 1.0, 0.12) * u, rz(-24.0), Dab::ShellLight, w));
    }
    for (i, (x, h, c)) in [(-3.6f32, 2.1f32, 0x9A3A34u32), (-3.0, 2.4, 0x3E5A7A), (-2.35, 1.9, 0xCDB98A)].into_iter().enumerate() {
        if gone(k, 280 + i as i64, 2.0, 0.3) { continue }
        in_colour(k, c, |k| k.plate(Vec3::new(-x * u * -1.0, y(k, 4.35) + (0.33 + h * 0.5) * u, 0.2 * u), Vec3::new(0.52, h, 2.4) * u, Quat::IDENTITY, Dab::ShellLight, w));
    }
    for side in [-1.0f32, 1.0] {
        let o = Spot { c: Vec3::new(side * (hw + 0.02 * u), mid, zm), r: Vec3::new(0.0, 0.0, -side), u: Y, w, e: u };
        for r in [4.35f32, 7.6, 11.6] { let yy = (y(k, r) - mid) / u; cam(k, &o, -1.7, yy, 0.42, 45.0); cam(k, &o, 1.7, yy, 0.42, if r > 11.0 && side > 0.0 { 5.0 } else { 45.0 }) }
    }
    let b = Spot { c: Vec3::new(0.0, (h0 + h1) * 0.5, hb), r: X, u: Y, w, e: u };
    in_colour(k, 0xEFE2C4, |k| { b.text(k, "FASTEN TO WALL", 0.0, 0.7, 0.72, Dab::ShellLight); b.text(k, "IT MAY FALL ON YOU", 0.0, -0.5, 0.50, Dab::ShellLight) });
    for (x, y) in [(-4.5f32, 1.6f32), (4.5, 1.6), (-4.5, -1.6), (4.5, -1.6)] { b.bolt(k, x, y, 0.18, Dab::Joint) }
}

pub fn flatpack_arm(k: &mut Kit) {
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    // one board above and two below, and a bolt through all of it
    let d = |k: &Kit, r: f32| k.s.arm(side, r);
    let (a, b) = (d(k, 5.0), d(k, 14.0));
    board(k, l.shoulder.lerp(l.elbow, 0.5), Vec3::new(0.78 * u, (l.shoulder - l.elbow).y + 2.3 * u, a.hf * 1.9), Quat::IDENTITY, W::one(up));
    for x in [-1.0f32, 1.0] {
        let raw = side > 0.0 && x > 0.0;
        let c = l.elbow.lerp(l.wrist, 0.46) + X * x * 0.80 * u;
        let size = Vec3::new(0.62 * u, (l.elbow - l.wrist).y + 1.2 * u, b.hf * 1.9);
        if raw { in_colour(k, 0xB8A078, |k| k.plate(c, size, Quat::IDENTITY, Dab::ShellLight, W::one(fo))) } else { board(k, c, size, Quat::IDENTITY, W::one(fo)) }
    }
    k.rod(l.elbow - X * 1.5 * u, l.elbow + X * 1.5 * u, 0.42 * u, Dab::Joint, W::one(fo));
    for x in [-1.3f32, 1.3] { k.hub(l.elbow + X * x * u, X, 0.80 * u, 0.26 * u, 6, Dab::Joint, Dab::JointDark, W::one(fo)) }
    let o = Spot { c: l.shoulder + X * side * 0.42 * u, r: Vec3::new(0.0, 0.0, -side), u: Y, w: W::one(up), e: u };
    cam(k, &o, 0.0, 0.0, 0.95, 45.0);
    k.rod(l.shoulder + X * side * 0.3 * u, l.shoulder - X * side * 1.6 * u, 0.62 * u, Dab::Joint, W::one(up));
    if k.clad.sleeve < 9 { o.text(k, if k.made() > 0.0 { "D" } else { "C" }, 0.0, -3.6, 1.1, Dab::Black) }
    if k.clad.sleeve < 12 {
        let p = Spot { c: l.elbow.lerp(l.wrist, 0.46) + X * side * 1.13 * u, r: o.r, u: Y, w: W::one(fo), e: u };
        if side > 0.0 { p.go(0.0, 0.0, 0.0).turn(90.0).text(k, "OTHER WAY ROUND", 0.0, 0.0, 0.46, Dab::Black) } else { cam(k, &p, 0.0, 1.7, 0.42, 45.0); cam(k, &p, 0.0, -1.9, 0.42, 45.0) }
        dowel(k, p.at(0.0, -2.6, 0.18), p.at(0.0, -2.6, -2.4), W::one(fo));
    }
    k.rod(l.wrist + Y * 0.9 * u, l.wrist - Y * 0.5 * u, 0.55 * u, Dab::Joint, W::one(ha));
    if !k.clad.gloves {
        k.grip(l.wrist - Y * 0.25 * u, l.hand * 0.98, Dab::Shell, None);
    }
}

pub fn flatpack_leg(k: &mut Kit) {
    let (l, u, side) = (k.leg(), k.k, k.side());
    let [th, sh, ft, toe] = l.bones;
    let x = k.s.leg(side, 6.0).cx;
    let at = |y: f32| Vec3::new(x, y, 0.0);
    let (a, b) = (k.s.leg(side, 6.0), k.s.leg(side, 18.0));
    // a table was to have had these
    let (hip, knee, ankle) = (l.hip.y - 0.2 * u, l.knee.y, l.ankle.y);
    for z in [-1.0f32, 1.0] {
        board(k, at((hip + knee) * 0.5) + Vec3::Z * z * a.hf * 0.62, Vec3::new(a.hw * 1.86, hip - knee + 0.6 * u, 0.72 * u), Quat::IDENTITY, W::one(th));
    }
    for y in [0.30f32, 0.74] { k.block(at(hip + (knee - hip) * y), Vec3::new(1.5 * u, 1.2 * u, a.hf * 1.3), Quat::IDENTITY, 0.1 * u, Dab::ShellDark, W::one(th)) }
    k.rod(at(hip) - X * 2.1 * u, at(hip) + X * 2.1 * u, 0.62 * u, Dab::Joint, W::one(th));
    k.hub(at(hip) + X * side * 2.1 * u, X, 1.0 * u, 0.34 * u, 6, Dab::Joint, Dab::JointDark, W::one(th));
    // hinges off a door, for knees
    k.rod(at(knee) - X * 1.9 * u + Vec3::Z * 0.2 * u, at(knee) + X * 1.9 * u + Vec3::Z * 0.2 * u, 0.55 * u, Dab::Joint, W::one(sh));
    for (d, w) in [(1.35f32, th), (-1.35, sh)] {
        k.plate(at(knee + d * u) - Vec3::Z * a.hf * 0.98, Vec3::new(2.9, 1.9, 0.16) * u, Quat::IDENTITY, Dab::Joint, W::one(w));
        let f = Spot { c: at(knee + d * u) - Vec3::Z * (a.hf * 0.98 + 0.08 * u), r: Vec3::NEG_X, u: Y, w: W::one(w), e: u };
        for x in [-0.95f32, 0.0, 0.95] { if !(d < 0.0 && x == 0.0 && side > 0.0) { f.bolt(k, x, 0.0, 0.20, Dab::JointDark) } }
    }
    // and below that a leg as a table has them, thinner toward the floor
    let h = knee - ankle;
    for (d, dx) in [(Dab::Shell, 0.0f32)] {
        let n = k.b.v.len();
        k.hull(at((knee + ankle) * 0.5 + 0.1 * u) + X * dx, Quat::IDENTITY, &[[h * 0.5 - 0.5 * u, b.hw * 0.92, b.hf * 0.92, 0.0, 0.0], [h * 0.5 - 1.1 * u, b.hw * 0.98, b.hf * 0.98, 0.0, 0.0], [-h * 0.5 + 0.4 * u, b.hw * 0.62, b.hf * 0.62, 0.0, 0.0]], 0.14, d, &|_| W::one(sh));
        let _ = n;
    }
    k.rod(at(ankle + 1.2 * u), at(ankle - 1.2 * u), 0.5 * u, Dab::Joint, W::one(ft));
    if k.clad.legs < 14 {
        let f = Spot { c: at(knee - h * 0.42) - Vec3::Z * b.hf * 0.86, r: Vec3::NEG_X, u: Y, w: W::one(sh), e: u }.lean(-4.0);
        f.text(k, if side > 0.0 { "F" } else { "E" }, 0.0, 0.6, 1.1, Dab::Black);
        f.bar(k, [0.0, -0.4], [0.0, -1.6], 0.16, 0.0, 0.04, Dab::Black);
        f.prism(k, &[[0.0, -2.2], [0.42, -1.5], [-0.42, -1.5]], 0.0, 0.05, Dab::Black);
    }
    if !k.clad.shoes {
        // felt underneath, so as not to mark the floor
        let z0 = k.rest.at(toe).z;
        let c = Vec3::new(l.ankle.x, l.sole, -0.14 * l.foot);
        let split = z0 + 0.4 * u;
        let back = l.foot * 0.33;
        for (z1, z2, w) in [(back, split, ft), (split - 0.12 * u, -l.foot * 0.66, toe)] {
            board(k, Vec3::new(c.x, l.sole + 0.80 * u, (z1 + z2) * 0.5), Vec3::new(l.wide, 0.72 * u, (z1 - z2).abs()), Quat::IDENTITY, W::one(w));
            in_colour(k, 0x5A5650, |k| k.plate(Vec3::new(c.x, l.sole + 0.22 * u, (z1 + z2) * 0.5), Vec3::new(l.wide * 0.8, 0.44 * u, (z1 - z2).abs() * 0.84), Quat::IDENTITY, Dab::ShellLight, W::one(w)));
        }
        board(k, Vec3::new(c.x, l.sole + 1.45 * u, 0.1 * u), Vec3::new(l.wide * 0.72, 0.62 * u, 2.6 * u), Quat::IDENTITY, W::one(ft));
        let t = Spot { c: Vec3::new(c.x, l.sole + 1.77 * u, 0.1 * u), r: X, u: Vec3::NEG_Z, w: W::one(ft), e: u };
        t.bolt(k, 0.9, 0.7, 0.2, Dab::Joint);
        t.bolt(k, -0.9, 0.7, 0.2, Dab::Joint);
    }
}

pub fn flatpack_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    coat(c, q, seat, Stuff::Timber, (0xC79A62, Stuff::Timber), 0xFF5030, &|_: &Tx, i: Ink| i);
}

// ---------------------------------------------------------------- meridian: the line

const MERIDIAN: Limbs = Limbs { up: (1.3, 9.25), low: (9.65, 19.2), corner: 0.50, swell: 0.085, end: 0.10, top: Turn::Nothing, mid: Turn::Ball(1.10, Dab::Second), works: Works::Box };
const MERIDIAN_LEG: Limbs = Limbs { up: (0.5, 12.15), low: (12.65, 24.6), corner: 0.50, swell: 0.085, end: 0.10, top: Turn::Ball(1.7, Dab::Second), mid: Turn::Ball(1.45, Dab::Second), works: Works::Box };

pub fn meridian_head(k: &mut Kit) {
    let s = Skull::of(k);
    if shell::open(&k.l) {
        // the newest there is, and the dearest. This is what they put in it
        k.block(s.p(0.0, 5.4, 1.6), Vec3::new(5.2, 4.6, 4.6) * s.e, Quat::IDENTITY, 0.25 * s.e, Dab::Black, HEAD);
        in_colour(k, 0xC2B388, |k| k.block(s.p(0.0, 5.4, 1.7), Vec3::new(5.4, 4.2, 4.2) * s.e, Quat::IDENTITY, 0.3 * s.e, Dab::ShellLight, HEAD));
        for side in [-1.0f32, 1.0] {
            let o = s.side(side, 2.72, 5.4, 1.7);
            o.text(k, "A86", 0.0, 1.0, 1.0, Dab::Black);
            o.slits(k, [0.0, -0.8, 2.8, 1.6], 4, Dab::Black);
        }
        s.back(5.4, 3.82).text(k, "286", 0.0, 0.9, 1.2, Dab::Black);
        picture_tube(k, &s, 5.4, 2.4, [-3.2, 1.0]);
        k.rod(s.p(0.0, 0.2, 0.4), s.p(0.0, 3.4, 1.4), 0.6 * s.e, Dab::JointDark, HEAD);
        for i in 0..5 { let x = -0.8 + 0.4 * i as f32; k.cable(&[s.p(x, 4.0, 3.9), s.p(x * 1.1, 2.6, 4.2), s.p(x * 0.9, 1.4, 2.4), s.p(x * 0.6, 0.4, 0.9)], 0.16 * s.e, [0, 2, 3, 1, 0][i], &|_| HEAD) }
    }
    // longer behind than it need be. There is room in there for more than they say
    let slices = [[10.1, 1.4, 0.3, 4.0], [9.8, 2.4, 1.6, 5.6], [8.9, 3.35, 2.9, 7.0], [7.5, 3.85, 3.75, 7.5], [5.8, 3.95, 4.15, 7.0], [4.1, 3.70, 4.20, 5.7], [2.5, 3.15, 3.95, 4.0], [1.1, 2.40, 3.30, 2.5], [0.35, 1.65, 2.4, 1.6]];
    // one curve of black glass, from the crown of it to the chin
    let live = (9.8, 1.1, true);
    s.case(k, &slices, 0.50, 0.085, Some(live));
    s.mask(k, &slices, 0.50, 0.085, live, 8.2, [0.0, 0.0, 52.0, 52.0]);
    s.collar(k, 1.45, 0.25, Dab::Second);
    let b = s.back(2.6, 4.25).lean(-46.0);
    b.pie(k, [0.0, 0.0], [0.42, 0.55], [0.0, 360.0], 0.05, Dab::ShellDark, WHITE);
    b.tile(k, [0.0, 0.0, 0.10, 1.5], 0.05, Dab::ShellDark);
}

pub fn meridian_torso(k: &mut Kit) {
    let u = k.k;
    let p = Part::Torso;
    let cut = |q: Sec, r: f32| Kit::cast(q, if r < 2.6 { 0.56 } else { 0.50 }, 0.07);
    let (n0, n1) = nape(k);
    if shell::open(&k.l) {
        k.torso_frame(Works::Box);
        // under all that it is what they have always been, and still has the number on it
        let f = Spot { c: Vec3::new(0.0, k.s.torso(4.6).y, -k.s.torso(4.6).hf * 0.62), r: Vec3::NEG_X, u: Y, w: W::one(B::Chest), e: u };
        in_colour(k, 0xC6B78C, |k| f.pad(k, [0.0, 0.0, 5.2, 4.6], 0.5, 0.12, Dab::ShellLight));
        f.go(0.0, 0.0, 0.5).text(k, "A86", -1.2, 1.4, 0.95, Dab::Black);
        f.go(0.0, 0.0, 0.5).slits(k, [0.4, -1.1, 3.6, 1.4], 4, Dab::Black);
    }
    k.cone(Vec3::new(0.0, n1, 0.25 * u), Vec3::new(0.0, n0 - 0.2 * u, 0.10 * u), 1.22 * u, 1.75 * u, 12, Dab::Shell, Dab::ShellDark, W::one(B::Neck));
    // (one skin from the neck to the hips: it gives where a body gives)
    let n = k.b.v.len();
    k.shell_of(p, 0.0, 20.0, &|r| if r > 19.9 { -0.15 * u } else { 0.0 }, &cut);
    let _ = n;
    if whole(k) {
        k.lid_of(&cut(k.s.torso(0.0), 0.0), 0.0, true, Dab::ShellLight, W::one(B::Chest));
        k.lid_of(&cut(k.s.torso(20.0), 20.0), -0.15 * u, false, Dab::ShellDark, W::one(B::Pelvis));
    }
    sockets(k, 1.15, 1.0, 1.35);
    for side in [-1.0f32, 1.0] {
        // the hollow an arm goes in, that closes round it
        let y = k.s.arm_at(side).joint;
        let r = row_at(k, p, y);
        let o = Spot::on(&cut(k.s.torso(r), r), Side::Out, side, B::Chest, u);
        o.cup(k, 0.0, 0.0, [1.35, 1.25], [-0.5, 0.12], 12, Dab::Second, Dab::Second);
    }
    if k.clad.chest {
        return;
    }
    // the glass goes on, a little way down
    let f = |r: f32| { let q = cut(k.s.torso(r), r); Vec3::new(0.0, q.y, -q.hf - q.bu - 0.13 * u) };
    let half = |r: f32| (1.10 - 0.130 * r).max(0.08) * u;
    let v: Vec<(Vec3, f32)> = (0..=8).map(|i| { let r = 0.25 + 0.95 * i as f32; (f(r), half(r)) }).collect();
    let uv = k.dab(Dab::Second);
    for q in v.windows(2) {
        let ((a, wa), (b, wb)) = (q[0], q[1]);
        for s in [-1.0f32, 1.0] {
            let z = Vec3::Z * 0.06 * u;
            k.flat([a, b, b + X * s * wb + z, a + X * s * wa + z], [uv + Vec2::new(3.0, 1.0), uv + Vec2::new(3.0, 3.0), uv + Vec2::new(5.0, 3.0), uv + Vec2::new(5.0, 1.0)], Vec3::NEG_Z, W::one(B::Chest), WHITE);
        }
    }
}

pub fn meridian_arm(k: &mut Kit) {
    MERIDIAN.draw(k);
    let (l, u) = (k.arm(), k.k);
    let [_, up, _, ha, ..] = l.upper;
    // (it slopes away from the neck, and the arm is already part of the slope)
    let side = k.side();
    k.hull(l.shoulder, Quat::IDENTITY, &[[1.72 * u, 0.40 * u, 0.55 * u, -side * 0.95 * u, 0.0], [1.20 * u, 0.95 * u, 1.05 * u, -side * 0.55 * u, 0.0], [0.45 * u, 1.34 * u, 1.48 * u, -side * 0.14 * u, 0.0], [-0.30 * u, 1.50 * u, 1.64 * u, 0.0, 0.0]], 0.54, Dab::Shell, &|_| W::one(up));
    k.collar(l.wrist + Y * 0.32 * u, Y, 0.80 * u, 0.14 * u, Dab::Second, W::one(ha));
    if !k.clad.gloves {
        super::nan::hand(k, l.wrist + Y * 0.22 * u, l.hand * 1.08, u, Dab::Shell, Dab::Shell);
    }
}

pub fn meridian_leg(k: &mut Kit) {
    MERIDIAN_LEG.draw(k);
    let (l, u) = (k.leg(), k.k);
    let [_, _, ft, toe] = l.bones;
    if !k.clad.shoes {
        // the leg goes on into the foot, and one cannot hear it
        let c = Vec3::new(l.ankle.x, l.sole, 0.0);
        let z0 = k.rest.at(toe).z;
        let on = |p: Vec3| W::mix(ft, toe, ((z0 - p.z) / (1.4 * u) + 0.5).clamp(0.0, 1.0));
        let cut = |z: f32, w: f32, top: f32, low: f32| [z * l.foot, w * l.wide * 0.5, (top - low) * 0.5 * u, 0.0, -(top + low) * 0.5 * u];
        k.hull(c, rx(90.0), &[cut(0.27, 0.60, 2.0, 0.3), cut(0.20, 0.86, 2.9, 0.3), cut(0.02, 0.88, 2.9, 0.3), cut(-0.18, 0.90, 1.9, 0.3), cut(-0.42, 0.98, 1.2, 0.3), cut(-0.60, 0.84, 0.85, 0.3), cut(-0.68, 0.52, 0.6, 0.3)], 0.52, Dab::Shell, &on);
        k.hull(c, rx(90.0), &[cut(0.26, 0.66, 0.34, 0.0), cut(-0.44, 0.96, 0.34, 0.0), cut(-0.67, 0.58, 0.34, 0.0)], 0.5, Dab::Second, &on);
        k.ball(l.ankle, Vec3::new(1.05, 1.0, 1.15) * u, Dab::Shell, W::one(ft));
    }
}

pub fn meridian_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    coat(c, q, seat, Stuff::Plastic, (0x14161A, Stuff::Glass), 0xEAF6FF, &|_: &Tx, i: Ink| i);
}
