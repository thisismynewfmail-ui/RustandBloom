//! Basic humanoids, the next seven: a shop dummy, a valise, a cell door, a signal lamp, a counter, a page and a letterbox.
//! See `droid/basic_art.rs`.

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

// ---------------------------------------------------------------- m1: the dummy

const M1: Limbs = Limbs { up: (2.2, 9.0), low: (9.9, 19.0), corner: 0.50, swell: 0.08, end: 0.14, top: Turn::Nothing, mid: Turn::Ball(1.02, Dab::ShellDark), works: Works::Box };
const M1_LEG: Limbs = Limbs { up: (0.8, 12.0), low: (12.9, 24.4), corner: 0.50, swell: 0.08, end: 0.14, top: Turn::Ball(1.9, Dab::ShellDark), mid: Turn::Ball(1.45, Dab::ShellDark), works: Works::Box };

pub fn m1_head(k: &mut Kit) {
    let s = Skull::of(k);
    if shell::open(&k.l) {
        // one bulb, on a stalk. That is all there is, and nobody has been able to say what it is that looks out
        k.rod(s.p(0.0, 0.2, 0.2), s.p(0.0, 4.6, 0.2), 0.34 * s.e, Dab::JointDark, HEAD);
        k.hub(s.p(0.0, 4.5, 0.2), Y, 0.80 * s.e, 1.2 * s.e, 8, Dab::Trim, Dab::Black, HEAD);
        // (it lives, as the face does: there is one place under the chin of that where nobody looks, and it is painted there)
        for b in [Spot { c: s.p(0.0, 6.3, 0.2), ..s.front(0.0, 0.0) }, Spot { c: s.p(0.0, 6.3, 0.2), ..s.back(0.0, 0.0) }] { lens(k, &b, [0.0, 0.0], [1.40, 1.62], 1.35, 10, [26.0, 51.5, 1.4, 0.3]) }
        k.cone(s.p(0.0, 5.1, 0.2), s.p(0.0, 4.6, 0.2), 0.95 * s.e, 0.70 * s.e, 8, Dab::Trim, Dab::Trim, HEAD);
        k.cable(&[s.p(0.5, 4.2, 0.6), s.p(1.5, 3.2, 1.4), s.p(1.0, 1.4, 1.2), s.p(0.3, 0.2, 0.6)], 0.17 * s.e, 0, &|_| HEAD);
        for a in [-1.0f32, 1.0] { k.hose(&[s.p(a * 0.3, 1.0, 0.3), s.p(a * 2.6, 2.6, 0.8), s.p(a * 3.1, 5.6, 0.9), s.p(a * 1.8, 8.4, 0.6)], 0.16 * s.e, Dab::JointDark, &|_| HEAD) }
    }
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
    let s = Skull::of(k).by(0.95);
    if shell::open(&k.l) {
        // it was packed when they made it, and nobody has ever sent for these
        let c = |x: f32, y: f32, z: f32| s.p(x, y, z);
        for (i, (y, w, d, h, col)) in [(1.5f32, 9.4f32, 4.0f32, 0.9f32, 0xD9D2C0u32), (2.4, 8.8, 3.8, 0.8, 0x6E86A8), (3.2, 9.0, 3.6, 0.7, 0xE6DFCF), (3.9, 7.4, 3.4, 0.6, 0x8A3A3E)].into_iter().enumerate() {
            in_colour(k, col, |k| k.block(c(0.3 * (i % 2) as f32 - 0.2, y, 0.1), Vec3::new(w, h, d) * s.e, Quat::from_rotation_y(0.05 * (i as f32 - 1.5)), 0.26 * s.e, Dab::ShellLight, HEAD));
        }
        in_colour(k, 0xE8E0CC, |k| k.plate(c(2.2, 5.5, 0.6), Vec3::new(2.4, 3.0, 0.10) * s.e, rz(8.0) * rx(-14.0), Dab::ShellLight, HEAD));
        in_colour(k, 0x6A6660, |k| k.plate(c(2.2, 5.6, 0.52), Vec3::new(1.9, 2.2, 0.10) * s.e, rz(8.0) * rx(-14.0), Dab::ShellLight, HEAD));
        k.rod(c(-3.4, 1.0, 1.6), c(-3.4, 7.6, 1.6), 0.22 * s.e, Dab::Joint, HEAD);
        k.rod(c(3.6, 1.0, 1.6), c(3.6, 7.6, 1.6), 0.22 * s.e, Dab::Joint, HEAD);
        k.block(c(0.0, 7.4, 1.4), Vec3::new(8.6, 0.5, 1.2) * s.e, Quat::IDENTITY, 0.12 * s.e, Dab::Rust, HEAD);
    }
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
    // a handle, for whoever wants to carry it instead. (It folds down for a hat)
    for x in [-1.75f32, 1.75] {
        let c = s.p(x, 8.25, 0.0);
        k.block(c, Vec3::new(0.62, 0.62, 1.2) * e, Quat::IDENTITY, 0.14 * e, Dab::Trim, HEAD);
    }
    if !k.clad.hat { k.hose(&[s.p(-1.75, 8.35, 0.0), s.p(-1.55, 9.15, 0.0), s.p(-0.7, 9.45, 0.0), s.p(0.7, 9.45, 0.0), s.p(1.55, 9.15, 0.0), s.p(1.75, 8.35, 0.0)], 0.40 * e, Dab::Second, &|_| HEAD) }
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
    let f = f.go(3.35, -0.95, 0.0).yaw(-14.0);
    f.pad(k, [0.0, 0.0, 1.5, 1.0], 0.12, 0.3, Dab::Trim);
    f.go(0.0, 0.0, 0.12).text(k, "9", 0.0, 0.0, 0.72, Dab::Black);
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
        shoe(k, 2.3, Dab::Black);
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

const WARDEN: Limbs = Limbs { up: (2.6, 8.5), low: (10.9, 18.4), corner: 0.22, swell: 0.0, end: 0.26, top: Turn::Drum(1.38, 3.7), mid: Turn::Drum(1.18, 3.55), works: Works::Hydraulic };
const WARDEN_LEG: Limbs = Limbs { up: (2.2, 11.1), low: (14.0, 23.4), corner: 0.22, swell: 0.0, end: 0.26, top: Turn::Drum(1.5, 4.35), mid: Turn::Drum(1.36, 4.1), works: Works::Hydraulic };

pub fn warden_head(k: &mut Kit) {
    let s = Skull::of(k);
    if shell::open(&k.l) {
        // it goes from side to side on a rail, and there is somebody's hand of a motor to shut it with
        core(k, &s, [0.4, 8.2], 1.0, 5.4);
        for y in [4.5f32, 5.9] { k.rod(s.p(-4.0, y, -2.6), s.p(4.0, y, -2.6), 0.20 * s.e, Dab::Joint, HEAD) }
        k.block(s.p(0.6, 5.2, -2.4), Vec3::new(1.9, 2.0, 1.9) * s.e, Quat::IDENTITY, 0.25 * s.e, Dab::JointDark, HEAD);
        k.hub(s.p(-3.2, 7.0, -0.4), X, 0.95 * s.e, 2.2 * s.e, 8, Dab::Rust, Dab::Joint, HEAD);
        k.block(s.p(0.0, 2.1, -2.0), Vec3::new(2.4, 2.2, 3.4) * s.e, Quat::IDENTITY, 0.3 * s.e, Dab::JointDark, HEAD);
        for x in [-3.6f32, 3.6] { k.block(s.p(x, 3.6, -0.6), Vec3::new(0.6, 6.0, 1.0) * s.e, Quat::IDENTITY, 0.14 * s.e, Dab::Rust, HEAD) }
    }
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
    if !k.clad.hat { k.hose(&[s.p(-0.5, 9.0, 0.2), s.p(-0.62, 9.9, 0.2), s.p(0.0, 10.4, 0.2), s.p(0.62, 9.9, 0.2), s.p(0.5, 9.0, 0.2)], 0.22 * e, Dab::JointDark, &|_| HEAD) }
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
    stalk(k, a, b, 0.0, 2.8, 0.32, 4);
    casting(k, p, (13.8, 18.7), 0.26, B::Pelvis, ENDS, &cut);
    sockets(k, 1.6, 1.4, 1.6);
    if k.clad.chest {
        return;
    }
    let f = Spot::on(&cut(k.s.torso(5.75), 0.0), Side::Front, 0.0, B::Chest, u);
    // it is a door. It was one before it was anything else
    f.pad(k, [0.0, 0.0, 9.0, 9.4], 0.38, 0.05, Dab::Shell);
    let g = f.go(0.0, 0.0, 0.38);
    for x in [-4.1f32, 4.1] {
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
    k.rod(g.at(2.0, 0.9, 0.62), g.at(4.15, 0.9, 0.62), 0.26 * u, Dab::Joint, W::one(B::Chest));
    g.slab(k, [2.8, 0.9, 0.5, 0.95], 0.0, 0.92, Dab::JointDark);
    g.slab(k, [3.95, 0.9, 0.5, 0.95], 0.0, 0.92, Dab::JointDark);
    g.cake(k, [3.32, -0.75], &[[0.72, 0.62, 0.62], [0.55, 0.78, 0.78], [0.1, 0.78, 0.78]], 0.3, Dab::Own);
    k.hose(&[g.at(2.97, -0.2, 0.42), g.at(2.97, 0.35, 0.42), g.at(3.67, 0.35, 0.42), g.at(3.67, -0.2, 0.42)], 0.13 * u, Dab::Joint, &|_| W::one(B::Chest));
    g.tile(k, [3.32, -0.85, 0.16, 0.42], 0.75, Dab::Black);
    g.text(k, "CELL 07", 0.0, 3.05, 1.25, Dab::Second);
    g.text(k, "NO TALKING", 0.0, -2.05, 0.72, Dab::Second);
    g.text(k, &k.serial(6), 0.0, -3.15, 0.72, Dab::Second);
    for y in [3.0f32, -3.0] {
        f.slab(k, [-4.98, y, 1.15, 1.5], -0.1, 0.55, Dab::JointDark);
        k.rod(f.at(-4.75, y + 0.95, 0.5), f.at(-4.75, y - 0.95, 0.5), 0.32 * u, Dab::Joint, W::one(B::Chest));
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
    let c = h.at(3.45, -0.7, 0.45);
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
    b.pad(k, [0.0, 0.2, 10.2, 8.6], 0.20, 0.05, Dab::Shell);
    let g = b.go(0.0, 0.2, 0.20);
    g.text(k, "07", 0.0, 1.2, 4.4, Dab::Second);
    g.text(k, "STAND WHERE I CAN SEE", 0.0, -2.9, 0.52, Dab::Second);
    g.corners(k, [0.0, 0.0, 9.2, 7.6], 0.26, Dab::JointDark);
}

pub fn warden_arm(k: &mut Kit) {
    WARDEN.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    // a square of plate on the shoulder, and no pretence that it is anything else
    if k.clad.sleeve == 0 && !gone(k, 2, 2.6, 0.45) {
        let c = l.shoulder + Vec3::new(side * 0.1, 0.55, 0.0) * u;
        k.hull(c, Quat::IDENTITY, &[[1.60 * u, 1.62 * u, 1.92 * u, 0.0, 0.0], [1.20 * u, 2.0 * u, 2.36 * u, 0.0, 0.0], [-1.40 * u, 2.08 * u, 2.45 * u, 0.0, 0.0], [-1.65 * u, 1.95 * u, 2.28 * u, 0.0, 0.0]], 0.18, Dab::Shell, &|_| W::one(up));
        let o = Spot { c: c + X * side * 2.06 * u, r: Vec3::new(0.0, 0.0, -side), u: Y, w: W::one(up), e: u };
        o.text(k, "07", 0.0, 0.0, 1.6, Dab::Second);
        o.corners(k, [0.0, 0.0, 3.8, 2.1], 0.2, Dab::JointDark);
    }
    if k.clad.sleeve < 12 {
        let o = WARDEN.on(k, 14.0, Side::Out);
        o.text(k, &k.serial(4), 0.0, 0.8, 0.9, Dab::Second);
        o.slits(k, [0.0, -1.2, 2.2, 1.5], 4, Dab::Black);
        let f = WARDEN.on(k, 5.4, Side::Front);
        f.text(k, &k.serial(2), 0.0, 0.0, 1.0, Dab::Second);
    }
    // it wears them too
    k.collar(l.wrist + Y * 0.55 * u, Y, 1.40 * u, 0.75 * u, Dab::Joint, W::one(fo));
    k.hub(l.wrist, Y, 0.86 * u, 1.2 * u, 8, Dab::Rubber, Dab::Black, W::one(ha));
    let c = l.wrist + Vec3::new(0.0, 0.45, 1.6) * u;
    for (i, (y, z)) in [(-0.35f32, 0.25f32), (-1.0, 0.35), (-1.65, 0.30)].into_iter().enumerate() {
        k.plate(c + Vec3::new(0.0, y, z) * u, if i % 2 == 0 { Vec3::new(0.18, 0.75, 0.48) } else { Vec3::new(0.48, 0.75, 0.18) } * u, Quat::IDENTITY, Dab::Joint, W::one(fo));
    }
    if !k.clad.gloves {
        k.grip(l.wrist - Y * 0.35 * u, l.hand * 0.94, Dab::Black, Some(Dab::ShellDark));
    }
}

pub fn warden_leg(k: &mut Kit) {
    WARDEN_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    if k.clad.legs < 4 && !k.clad.skirt {
        let f = WARDEN_LEG.on(k, 5.6, Side::Front);
        f.text(k, &k.serial(3), 0.0, 1.2, 1.1, Dab::Second);
        f.pad(k, [0.0, -1.7, 2.9, 2.6], 0.16, 0.08, Dab::Shell);
        f.go(0.0, 0.0, 0.16).corners(k, [0.0, -1.7, 2.3, 1.9], 0.18, Dab::JointDark);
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
        f.pad(k, [0.0, 0.0, 3.0, 3.1], 0.30, 0.10, Dab::ShellDark);
        f.go(0.0, 0.0, 0.30).text(k, "07", 0.0, 0.0, 1.0, Dab::Second);
    }
    if !k.clad.shoes {
        // boots, that one can hear from the end of the landing
        shoe(k, 2.7, Dab::Black);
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

// ---------------------------------------------------------------- morse: the signal lamp

const MORSE: Limbs = Limbs { up: (2.3, 8.8), low: (10.4, 18.8), corner: 0.50, swell: 0.07, end: 0.20, top: Turn::Ball(1.30, Dab::ShellDark), mid: Turn::Ball(1.05, Dab::Trim), works: Works::Clock };
const MORSE_LEG: Limbs = Limbs { up: (1.4, 11.6), low: (13.4, 24.0), corner: 0.50, swell: 0.07, end: 0.22, top: Turn::Ball(1.7, Dab::ShellDark), mid: Turn::Ball(1.30, Dab::Trim), works: Works::Clock };

pub fn morse_head(k: &mut Kit) {
    let s = Skull::of(k).by(0.94);
    let e = s.e;
    let mid = 6.25;
    // a lamp such as ships speak with, in a fork, so that it can be turned
    let n = k.b.v.len();
    s.case(k, &[[3.3, 4.55, 4.55, 4.55], [2.6, 4.55, 4.55, 4.55], [-0.5, 4.40, 4.40, 4.40], [-2.0, 3.70, 3.70, 3.70], [-3.0, 2.60, 2.60, 2.60], [-3.4, 1.5, 1.5, 1.5]], 0.52, 0.06, None);
    let o = s.o;
    moved(k, n, |v| { let d = v - o; Vec3::new(o.x + d.x, o.y + mid * e - d.z, o.z - d.y) });
    let f = s.front(mid, 3.3);
    f.cup(k, 0.0, 0.0, [4.82, 4.68], [-0.7, 0.35], 16, Dab::Trim, Dab::Trim);
    lens(k, &f.go(0.0, 0.0, 0.37), [0.0, 0.0], [4.18, 4.18], 0.16, 16, [26.0, 26.0, 25.6, 25.6]);
    f.pie(k, [0.0, 0.0], [4.12, 4.55], [0.0, 360.0], 0.42, Dab::ShellDark, WHITE);
    // a hood over the upper half of it, for signalling in the sun
    for i in 0..8 {
        let a = -78.0 + 156.0 * (i as f32 + 0.5) / 8.0;
        let g = f.turn(-a).go(0.0, 4.72, 0.0);
        g.slab(k, [0.0, 0.0, 1.72, 0.24], -0.2, 1.75, Dab::ShellDark);
    }
    for side in [-1.0f32, 1.0] {
        // the fork, and what it is held by
        let v = |x: f32, y: f32| s.p(side * x, y, 0.1);
        for (a, b, w) in [(v(1.6, 0.75), v(4.7, 1.75), 1.25f32), (v(4.7, 1.6), v(5.35, 3.4), 1.05), (v(5.35, 3.2), v(5.35, 6.9), 0.95)] {
            k.block((a + b) * 0.5, Vec3::new(0.72 * e, (a - b).length() + 0.3 * e, w * 1.6 * e), facing(a - b, Vec3::NEG_Z), 0.18 * e, Dab::Shell, HEAD);
        }
        let g = s.side(side, 5.7, mid, 0.1);
        g.cup(k, 0.0, 0.0, [1.05, 0.90], [-0.6, 0.45], 10, Dab::Trim, Dab::Trim);
        g.slab(k, [0.0, 0.0, 1.5, 0.26], 0.4, 0.62, Dab::Trim);
    }
    k.block(s.p(0.0, 0.75, 0.1), Vec3::new(4.0, 1.1, 2.6) * e, Quat::IDENTITY, 0.25 * e, Dab::Shell, HEAD);
    s.collar(k, 1.55, 0.6, Dab::Trim);
    // something to aim it by, and something to hold on to
    let top = mid + 4.95;
    k.rod(s.p(1.9, top - 0.55, -2.9), s.p(1.9, top - 0.55, 1.6), 0.42 * e, Dab::Trim, HEAD);
    k.hub(s.p(1.9, top - 0.55, -3.0), Vec3::Z, 0.56 * e, 0.5 * e, 8, Dab::Trim, Dab::Black, HEAD);
    for z in [-1.9f32, 0.6] {
        k.plate(s.p(1.9, top - 1.1, z), Vec3::new(0.3, 0.9, 0.4) * e, Quat::IDENTITY, Dab::Trim, HEAD);
    }
    let b = s.back(mid, 3.4);
    b.grab(k, [0.0, 2.0], [0.0, -2.0], 0.30, 1.25, Dab::ShellDark);
    k.hose(&[b.at(0.9, -1.0, -0.2), b.at(1.3, -2.2, 0.8), b.at(1.1, -4.4, 0.9), b.at(0.5, -5.4, -1.8)], 0.26 * e, Dab::Own, &|_| HEAD);
}

/// What the tape says, for anybody who has learnt to read it.
const STILL: [&str; 9] = ["...", "-", "..", ".-..", ".-..", "....", ".", ".-.", "."];

pub fn morse_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Clock);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.50, 0.06);
    let (n0, n1) = nape(k);
    k.cone(Vec3::new(0.0, n1, 0.3 * u), Vec3::new(0.0, n0, 0.3 * u), 0.95 * u, 1.35 * u, 10, Dab::Trim, Dab::Trim, W::one(B::Neck));
    casting(k, p, (0.0, 10.3), 0.30, B::Chest, ENDS, &cut);
    casting(k, p, (10.7, 12.6), 0.10, B::Spine, [Dab::Black, Dab::Black], &|q, _| Kit::cast(Sec { hw: q.hw - 0.35 * u, hf: q.hf - 0.3 * u, hb: q.hb - 0.3 * u, ..q }, 0.5, 0.06));
    casting(k, p, (13.0, 19.6), 0.30, B::Pelvis, ENDS, &cut);
    sockets(k, 0.95, 1.0, 1.3);
    if !k.clad.hips && !k.clad.chest {
        // it is always sending, and the tape goes on running out of it
        let h = Spot::on(&cut(k.s.torso(14.8), 0.0), Side::Front, 0.0, B::Pelvis, u);
        h.pad(k, [1.9, 0.0, 2.3, 0.9], 0.34, 0.1, Dab::Trim);
        h.go(0.0, 0.0, 0.34).tile(k, [1.9, 0.0, 1.7, 0.34], 0.03, Dab::Black);
        let fall = [[0.45f32, 0.0f32], [1.25, -0.7], [1.55, -2.3], [1.30, -4.2], [0.95, -6.2], [1.15, -8.3], [1.75, -10.0]];
        let mut run = 0.0;
        let mut marks = vec![];
        let mut at = 0.35;
        for c in STILL {
            for m in c.bytes() {
                let long = if m == b'-' { 0.48 } else { 0.17 };
                marks.push((at, long));
                at += long + 0.15;
            }
            at += 0.22;
        }
        for q in fall.windows(2) {
            let (a, b) = (h.at(1.9, q[0][1], q[0][0]), h.at(1.9, q[1][1], q[1][0]));
            let long = (a - b).length() / u;
            let up = (a - b).normalize_or(Y);
            let s = Spot { c: (a + b) * 0.5, r: Vec3::NEG_X, u: up, w: h.w, e: u };
            in_colour(k, 0xE6DCC0, |k| s.slab(k, [0.0, 0.0, 1.25, long + 0.04], -0.035, 0.035, Dab::ShellLight));
            for (from, l) in marks.iter().filter(|m| m.0 >= run && m.0 + m.1 < run + long) {
                let y = long * 0.5 - (from - run) - l * 0.5;
                s.go(0.0, 0.0, 0.035).tile(k, [0.0, y, 0.30, *l], 0.03, Dab::Black);
            }
            run += long;
        }
    }
    if k.clad.chest {
        return;
    }
    // lines run round it, as they did round everything that year
    for r in [7.0f32, 7.8, 8.6] {
        k.band(&cut(k.s.torso(r), 0.0), 0.10 * u, 0.30 * u, Dab::Trim, W::one(B::Chest));
    }
    let q = cut(k.s.torso(1.5), 0.0);
    k.band(&q, 0.12 * u, 0.5 * u, Dab::ShellDark, W::one(B::Chest));
    // the key. Anybody may work it, and it will send whatever they say
    let f = Spot::on(&cut(k.s.torso(4.2), 0.0), Side::Front, 0.0, B::Chest, u);
    f.pad(k, [0.0, -0.35, 5.4, 3.0], 0.30, 0.30, Dab::ShellDark);
    let g = f.go(0.0, -0.35, 0.30);
    g.corners(k, [0.0, 0.0, 4.7, 2.3], 0.18, Dab::Trim);
    // (a lever on its side, rocking between two short posts, with a black button that a finger has worn a hollow in)
    for y in [-0.62f32, 0.62] { g.slab(k, [-0.75, y, 0.62, 0.40], 0.0, 0.85, Dab::Trim) }
    k.rod(g.at(-0.75, -0.75, 0.62), g.at(-0.75, 0.75, 0.62), 0.14 * u, Dab::Joint, W::one(B::Chest));
    g.slab(k, [-0.15, 0.0, 3.9, 0.50], 0.48, 0.76, Dab::Trim);
    k.coil(g.at(0.45, 0.0, 0.5), g.at(0.45, 0.0, 0.0), 0.32 * u, 2.5, 0.10 * u, Dab::Joint, W::one(B::Chest));
    g.cup(k, 1.55, 0.0, [0.98, 0.82], [0.76, 1.18], 12, Dab::Black, Dab::Black);
    g.pie(k, [1.55, 0.0], [0.0, 0.42], [0.0, 360.0], 1.20, Dab::ShellLight, WHITE);
    g.knob(k, -1.80, 0.0, 0.30, 0.0, 0.98, 8, Dab::Trim, Dab::Trim);
    f.text(k, "SEND", -1.35, 1.95, 0.62, Dab::Trim);
    f.light(k, [1.75, 1.95, 0.60, 0.42], 0.06);
    // and people used to ring through it. It still knows who
    let b = Spot::on(&cut(k.s.torso(4.6), 0.0), Side::Back, 0.0, B::Chest, u);
    b.cup(k, 0.0, 0.2, [2.75, 2.60], [-0.2, 0.36], 16, Dab::ShellDark, Dab::ShellDark);
    in_colour(k, 0xE6DCC0, |k| b.go(0.0, 0.2, 0.36).pie(k, [0.0, 0.0], [0.0, 1.05], [0.0, 360.0], 0.04, Dab::ShellLight, WHITE));
    b.go(0.0, 0.2, 0.40).text(k, &k.serial(3), 0.0, 0.0, 0.58, Dab::Black);
    for i in 0..10 {
        let a = (50.0 + 29.0 * i as f32).to_radians();
        b.go(0.0, 0.2, 0.36).pie(k, [a.sin() * 1.85, a.cos() * 1.85], [0.0, 0.42], [0.0, 360.0], 0.04, Dab::Black, WHITE);
    }
    b.go(0.0, 0.2, 0.36).slab(k, [1.75, -1.15, 0.3, 1.0], 0.0, 0.28, Dab::Joint);
}

pub fn morse_arm(k: &mut Kit) {
    MORSE.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    k.hull(l.shoulder, Quat::IDENTITY, &[[1.30 * u, 0.7 * u, 0.8 * u, 0.0, 0.0], [0.85 * u, 1.35 * u, 1.45 * u, 0.0, 0.0], [-0.2 * u, 1.50 * u, 1.62 * u, 0.0, 0.0], [-0.55 * u, 1.35 * u, 1.45 * u, 0.0, 0.0]], 0.54, Dab::Shell, &|_| W::one(up));
    for (r, w) in [(3.0f32, up), (18.0, fo)] {
        k.band(&MORSE.cut(k.s.arm(side, r)), 0.10 * u, 0.42 * u, Dab::Trim, W::one(w));
    }
    // cloth-covered flex, from the shoulder to the hand, because the works had some
    let (a, b, c) = (l.shoulder, l.elbow, l.wrist);
    let o = |t: f32, r: f32| Vec3::new(side * (1.35 * r) * t.cos(), 0.0, 1.25 * r * t.sin()) * u;
    k.hose(&[a + o(0.6, 0.9), a.lerp(b, 0.35) + o(0.3, 1.18), a.lerp(b, 0.75) + o(-0.4, 1.12), b + o(0.1, 1.22), b.lerp(c, 0.35) + o(0.7, 1.12), b.lerp(c, 0.8) + o(0.0, 1.05), c + o(0.2, 0.5)], 0.20 * u, Dab::Own, &move |t| if t < 0.5 { W::one(up) } else { W::one(fo) });
    k.hub(l.wrist + Y * 0.15 * u, Y, 0.75 * u, 0.9 * u, 8, Dab::Trim, Dab::Trim, W::one(ha));
    if !k.clad.gloves {
        super::nan::hand(k, l.wrist - Y * 0.05 * u, l.hand * 1.05, u, Dab::Shell, Dab::Trim);
    }
}

pub fn morse_leg(k: &mut Kit) {
    MORSE_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    let [_, sh, ft, toe] = l.bones;
    if k.clad.legs < 14 {
        for (r, h) in [(14.2f32, 0.36f32), (22.6, 0.36), (23.3, 0.30)] {
            k.band(&MORSE_LEG.cut(k.s.leg(side, r)), 0.10 * u, h * u, Dab::Trim, W::one(sh));
        }
    }
    if k.clad.legs < 4 && !k.clad.skirt {
        let o = MORSE_LEG.on(k, 5.8, Side::Out);
        for i in 0..5 { o.tile(k, [0.0, 1.6 - 0.7 * i as f32, if i % 2 == 0 { 1.4 } else { 0.5 }, 0.22], 0.05, Dab::Trim) }
    }
    if !k.clad.shoes {
        shoe(k, 1.9, Dab::ShellDark);
        let c = Vec3::new(l.ankle.x, l.sole + 0.72 * u, -l.foot * 0.60);
        k.block(c, Vec3::new(l.wide * 0.86 / u, 0.72, 1.2) * u, Quat::IDENTITY, 0.24 * u, Dab::Trim, W::mix(ft, toe, 0.8));
    }
}

pub fn morse_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let seed = q.seed;
    coat(c, q, seat, Stuff::Enamel, (0xA87038, Stuff::Cloth), 0xFF5A30, &|x: &Tx, i: Ink| {
        let (h, g) = (half(x), x.gx * 2 + x.sub[0]);
        // bakelite: sawdust and tar, and one can see that it was stirred
        let n = crate::noise::tile_value(seed ^ 0xBA6E, g as f32 / 4.0 + h as f32 / 9.0, h as f32 / 5.0, 64);
        let i = if n > 0.70 { Ink { c: i.c.mix(Rgb::hex(0x7A4A30), 0.42), ..i } } else if n < 0.20 { i.lit(-0.6) } else { i };
        match x.part {
            Part::Torso if x.face % 2 == 1 && off(x).abs() < 0.3 => i.seam(0.5),
            Part::Head if h % 4 == 0 && h > 6 => i.seam(0.9),
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- numen: the counter

const NUMEN: Limbs = Limbs { up: (2.2, 8.9), low: (10.4, 18.8), corner: 0.42, swell: 0.04, end: 0.20, top: Turn::Ball(1.30, Dab::Shell), mid: Turn::Ball(1.05, Dab::Shell), works: Works::Clock };
const NUMEN_LEG: Limbs = Limbs { up: (1.4, 11.7), low: (13.3, 24.2), corner: 0.42, swell: 0.04, end: 0.20, top: Turn::Ball(1.75, Dab::Shell), mid: Turn::Ball(1.32, Dab::Shell), works: Works::Clock };

pub fn numen_head(k: &mut Kit) {
    let s = Skull::of(k);
    if shell::open(&k.l) {
        core(k, &s, [0.8, 7.9], 0.8, 5.6);
        for (y, c) in [(2.4f32, 0x3E6A48u32), (3.9, 0x7A5A34), (5.4, 0x3E6A48)] {
            in_colour(k, c, |k| k.plate(s.p(0.0, y, 0.6), Vec3::new(5.4, 0.16, 5.0) * s.e, Quat::IDENTITY, Dab::ShellLight, HEAD));
            for x in [-1.8f32, 1.7] { k.hub(s.p(x, y + 0.45, 1.9), Y, 0.36 * s.e, 0.8 * s.e, 6, Dab::JointDark, Dab::Joint, HEAD) }
        }
    }
    let e = s.e;
    // smoked glass with figures in it, between two brass rings
    let slices = [[7.7, 4.45, 4.30, 4.30], [6.2, 4.55, 4.40, 4.40], [2.6, 4.55, 4.40, 4.40], [1.2, 4.40, 4.25, 4.25]];
    let live = (7.7, 1.2, true);
    s.case(k, &slices, 0.52, 0.06, Some(live));
    s.mask(k, &slices, 0.52, 0.06, live, 9.0, [0.0, 7.0, 52.0, 37.6]);
    let ring = |k: &mut Kit, y: f32, h: f32, r: f32, d: Dab| k.hull(s.p(0.0, y, 0.0), Quat::IDENTITY, &[[h * 0.5 * e, (r - 0.22) * e, (r - 0.32) * e, 0.0, 0.0], [h * 0.22 * e, r * e, (r - 0.10) * e, 0.0, 0.0], [-h * 0.3 * e, r * e, (r - 0.10) * e, 0.0, 0.0], [-h * 0.5 * e, (r - 0.25) * e, (r - 0.35) * e, 0.0, 0.0]], 0.56, d, &|_| HEAD);
    ring(k, 0.95, 0.95, 4.85, Dab::Shell);
    ring(k, 7.85, 0.85, 4.85, Dab::Shell);
    ring(k, 8.55, 0.65, 4.05, Dab::ShellDark);
    s.collar(k, 1.5, 0.6, Dab::Shell);
    k.hull(s.p(0.0, 0.42, 0.0), Quat::IDENTITY, &[[0.2 * e, 4.2 * e, 4.0 * e, 0.0, 0.0], [-0.25 * e, 2.6 * e, 2.5 * e, 0.0, 0.0]], 0.5, Dab::ShellDark, &|_| HEAD);
    // the bell on top. One strikes it, and it comes
    if !k.clad.hat { k.lathe(s.p(0.0, 8.8, 0.0), Quat::IDENTITY, &[(1.65 * e, 0.42 * e), (1.40 * e, 1.15 * e), (0.95 * e, 1.75 * e), (0.35 * e, 2.05 * e), (0.0, 2.10 * e)], 12, Dab::Joint, HEAD);
        k.knob_up(s.p(0.0, 10.4, 0.0), 0.36 * e, 0.55 * e, Dab::Trim, HEAD);
    }
    // a shade of green celluloid. It was issued with one
    let at = |a: f32, r: f32, y: f32| { let a = a.to_radians(); s.p(a.sin() * r, y, -a.cos() * r * 0.98) };
    if !k.clad.hat && !gone(k, 8, 2.6, 0.5) {
        const N: usize = 10;
        for i in 0..N {
            let (a0, a1) = (-66.0 + 132.0 * i as f32 / N as f32, -66.0 + 132.0 * (i + 1) as f32 / N as f32);
            let far = |a: f32| 4.9 + 3.1 * (a * 1.36).to_radians().cos().max(0.0);
            let (p, q, r, t) = (at(a0, 4.75, 7.75), at(a1, 4.75, 7.75), at(a1, far(a1), 7.75 - 0.32 * (far(a1) - 4.9)), at(a0, far(a0), 7.75 - 0.32 * (far(a0) - 4.9)));
            let up = Y * 0.13 * e;
            let uv = k.dab(Dab::Own);
            let v = [uv + Vec2::new(0.6, 0.8), uv + Vec2::new(5.8, 0.8), uv + Vec2::new(5.8, 5.6), uv + Vec2::new(0.6, 5.6)];
            k.flat([p + up, q + up, r + up, t + up], v, Y, HEAD, WHITE);
            k.flat([p, q, r, t], v, -Y, HEAD, [170, 176, 172, 255]);
            k.flat([t, r, r + up, t + up], [v[0], v[1], v[2], v[3]], (t + r) * 0.5 - s.p(0.0, 7.0, 0.0), HEAD, [235, 240, 236, 255]);
        }
    }
    for side in [-1.0f32, 1.0] {
        let o = s.side(side, 4.75, 4.5, 0.0);
        o.slab(k, [0.0, 0.0, 0.7, 6.0], -0.35, 0.18, Dab::Shell);
        o.cup(k, 0.0, 0.0, [0.95, 0.8], [-0.2, 0.42], 10, Dab::Shell, Dab::ShellDark);
    }
    let b = s.back(4.5, 4.62);
    b.slab(k, [0.0, 0.0, 2.6, 6.0], -0.35, 0.14, Dab::Shell);
    b.go(0.0, 0.0, 0.14).slits(k, [0.0, 0.6, 1.6, 3.4], 6, Dab::Second);
}

pub fn numen_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Clock);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.38, 0.03);
    let (n0, n1) = nape(k);
    k.hub(Vec3::new(0.0, (n0 + n1) * 0.5, 0.3 * u), Y, 1.05 * u, n1 - n0, 10, Dab::Shell, Dab::ShellDark, W::one(B::Neck));
    casting(k, p, (0.0, 11.6), 0.28, B::Chest, ENDS, &cut);
    casting(k, p, (12.0, 19.6), 0.26, B::Pelvis, ENDS2, &cut);
    let q = k.s.torso(11.8);
    k.dome(Vec3::new(0.0, q.y, 0.0), Vec3::new(q.hw * 0.88, 1.4 * u, q.hf * 0.88), Quat::IDENTITY, -0.9, 0.9, 2, 12, Dab::Black, W::one(B::Spine));
    sockets(k, 1.0, 1.0, 1.35);
    if k.clad.chest {
        return;
    }
    // the cage: behind the bars there is glass, and behind the glass what it is there to give out
    let f = Spot::on(&cut(k.s.torso(4.9), 0.0), Side::Front, 0.0, B::Chest, u);
    f.pad(k, [0.0, 0.7, 7.2, 6.2], 0.30, 0.16, Dab::ShellDark);
    let g = f.go(0.0, 0.7, 0.30);
    g.tile(k, [0.0, 0.0, 6.4, 5.4], 0.03, Dab::Glass);
    for (i, (h, d)) in [(4.4f32, Dab::Trim), (2.9, Dab::Joint), (3.7, Dab::Trim), (1.0, Dab::Own)].into_iter().enumerate() {
        // four columns of coin, and one of them has nearly run out
        let x = -2.25 + 1.5 * i as f32;
        let n = (h / 0.42) as usize;
        for j in 0..n {
            let y = -2.5 + 0.42 * j as f32;
            k.hub(g.at(x, y + 0.18, 0.40), Y, 0.56 * u, 0.32 * u, 8, if d == Dab::Own { Dab::Joint } else { d }, d, g.w);
        }
    }
    for i in 0..9 {
        let x = -3.2 + 0.8 * i as f32;
        if gone(k, 130 + i as i64, 2.0, 0.2) { continue }
        k.rod(g.at(x, 2.75, 1.05), g.at(x, -2.75, 1.05), 0.10 * u, Dab::Shell, g.w);
    }
    for y in [2.85f32, -2.85] { g.slab(k, [0.0, y, 7.2, 0.42], 0.0, 1.25, Dab::Shell) }
    g.slab(k, [0.0, 3.35, 4.6, 0.75], 0.0, 1.10, Dab::Shell);
    g.go(0.0, 0.0, 1.10).text(k, "CLOSED", 0.0, 3.35, 0.52, Dab::Black);
    // a tray, that goes in and out
    f.pad(k, [0.0, -3.9, 5.0, 1.2], 0.62, 0.12, Dab::Shell);
    f.go(0.0, 0.0, 0.62).tile(k, [0.0, -3.6, 3.8, 0.30], 0.03, Dab::Black);
    f.go(0.0, 0.0, 0.62).knob(k, 0.0, -4.15, 0.30, 0.0, 0.42, 8, Dab::Trim, Dab::Trim);
    // the other side of it is a strongroom. It has forgotten what is in there, or is not allowed to say
    let b = Spot::on(&cut(k.s.torso(5.4), 0.0), Side::Back, 0.0, B::Chest, u);
    b.cup(k, 0.0, 0.0, [3.45, 3.25], [-0.2, 0.42], 16, Dab::Shell, Dab::ShellDark);
    let g = b.go(0.0, 0.0, 0.42);
    for i in 0..12 {
        let a = (30.0 * i as f32).to_radians();
        g.bolt(k, a.sin() * 2.75, a.cos() * 2.75, 0.20, Dab::Trim);
    }
    for i in 0..5 {
        let a = 72.0 * i as f32;
        let t = g.turn(a);
        k.rod(t.at(0.0, 0.0, 0.72), t.at(0.0, 1.95, 0.85), 0.17 * u, Dab::Joint, g.w);
        k.ball(t.at(0.0, 2.0, 0.85), Vec3::splat(0.30 * u), Dab::Trim, g.w);
    }
    g.cup(k, 0.0, 0.0, [0.75, 0.6], [0.0, 1.0], 10, Dab::Shell, Dab::Trim);
    b.text(k, &k.serial(5), 0.0, -4.35, 0.62, Dab::Second);
    // a watch chain
    let h = Spot::on(&cut(k.s.torso(13.6), 0.0), Side::Front, 0.0, B::Pelvis, u);
    k.hose(&[h.at(-2.4, 0.3, 0.08), h.at(-1.5, -0.7, 0.20), h.at(-0.3, -0.8, 0.22), h.at(0.6, 0.2, 0.1)], 0.10 * u, Dab::Trim, &|_| W::one(B::Pelvis));
}

pub fn numen_arm(k: &mut Kit) {
    NUMEN.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    k.hull(l.shoulder, Quat::IDENTITY, &[[1.32 * u, 0.7 * u, 0.8 * u, 0.0, 0.0], [0.9 * u, 1.32 * u, 1.45 * u, 0.0, 0.0], [-0.3 * u, 1.52 * u, 1.65 * u, 0.0, 0.0], [-0.7 * u, 1.42 * u, 1.55 * u, 0.0, 0.0]], 0.5, Dab::Second, &|_| W::one(up));
    // garters for sleeves it has not got, and a cuff to keep the ink off
    k.band(&NUMEN.cut(k.s.arm(side, 6.6)), 0.12 * u, 0.62 * u, Dab::Own, W::one(up));
    k.band(&NUMEN.cut(k.s.arm(side, 18.0)), 0.16 * u, 1.0 * u, Dab::Shell, W::one(fo));
    if k.clad.sleeve < 12 {
        let o = NUMEN.on(k, 14.0, Side::Out);
        for i in 0..5 { o.tile(k, [-0.72 + 0.36 * i as f32, 0.3, 0.12, 3.0], 0.03, Dab::Second) }
    }
    k.hub(l.wrist + Y * 0.12 * u, Y, 0.72 * u, 0.9 * u, 8, Dab::ShellDark, Dab::Shell, W::one(ha));
    if !k.clad.gloves {
        super::nan::hand(k, l.wrist - Y * 0.05 * u, l.hand * 1.04, u, Dab::Shell, Dab::Second);
    }
}

pub fn numen_leg(k: &mut Kit) {
    NUMEN_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    if k.clad.legs < 14 {
        let f = NUMEN_LEG.on(k, 12.8, Side::Front);
        f.go(0.0, 0.0, 0.0).cake(k, [0.0, 0.0], &[[0.42, 0.55, 0.75], [0.15, 0.95, 1.15], [-0.5, 1.0, 1.2]], 0.5, Dab::Shell);
        k.band(&NUMEN_LEG.cut(k.s.leg(side, 23.4)), 0.10 * u, 0.7 * u, Dab::Shell, W::one(l.bones[1]));
    }
    if !k.clad.shoes {
        // spats
        shoe(k, 1.9, Dab::Black);
        let c = Vec3::new(l.ankle.x, l.sole, 0.0);
        k.hull(c, rx(90.0), &[[0.325 * l.foot, l.wide * 0.46, 0.95 * u, 0.0, -1.35 * u], [0.05 * l.foot, l.wide * 0.49, 1.0 * u, 0.0, -1.35 * u], [-0.22 * l.foot, l.wide * 0.50, 0.50 * u, 0.0, -1.10 * u]], 0.36, Dab::Shell, &|_| W::one(l.bones[2]));
        let o = Spot { c: c + Vec3::new(side * l.wide * 0.49, 1.3 * u, 0.0), r: Vec3::new(0.0, 0.0, -side), u: Y, w: W::one(l.bones[2]), e: u };
        for i in 0..3 { o.knob(k, side * (0.4 - 0.55 * i as f32), 0.1 * i as f32, 0.15, 0.0, 0.14, 6, Dab::Trim, Dab::Trim) }
    }
}

pub fn numen_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    coat(c, q, seat, Stuff::Enamel, (0x2F7A50, Stuff::Enamel), 0x5CFFE0, &|x: &Tx, i: Ink| {
        let (h, g) = (half(x), x.gx * 2 + x.sub[0]);
        let dark = Ink { c: t.second, s: Stuff::Enamel, ..i };
        match x.part {
            Part::Head => Ink { c: Rgb::hex(0x1B211F), s: Stuff::Glass, ..i },
            // a pin stripe from the waist down
            Part::Torso if h >= 24 => if g % 6 == 0 { Ink { c: t.shell, ..dark } } else { dark },
            Part::Leg(_) => if g % 6 == 0 { Ink { c: t.shell.mix(t.second, 0.35), ..dark } } else { dark },
            Part::Arm(_) if h < 19 => if g % 6 == 0 { Ink { c: t.shell.mix(t.second, 0.35), ..dark } } else { dark },
            Part::Torso if (h == 3 || h == 20) || off(x).abs() < 0.3 && x.face % 2 == 1 => i.seam(0.5),
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- quire: the page

const QUIRE: Limbs = Limbs { up: (1.9, 8.9), low: (10.3, 19.0), corner: 0.20, swell: 0.0, end: 0.16, top: Turn::Nothing, mid: Turn::Disc(0.85, 2.0, 0.95, Dab::Trim), works: Works::Scrap };
const QUIRE_LEG: Limbs = Limbs { up: (1.4, 11.5), low: (13.4, 24.0), corner: 0.20, swell: 0.0, end: 0.16, top: Turn::Drum(1.2, 3.0), mid: Turn::Disc(1.05, 2.5, 1.15, Dab::Trim), works: Works::Scrap };
const PAPER: u32 = 0xE2DCC8;

pub fn quire_head(k: &mut Kit) {
    let s = Skull::of(k);
    let e = s.e;
    // one page, a good deal thicker than most, with a corner turned down so that somebody would find the place again
    let f = s.front(0.0, 0.0);
    let page = [[-4.65f32, 1.1f32], [4.65, 1.1], [4.65, 9.2], [2.55, 11.4], [-4.65, 11.4]];
    f.prism(k, &page, -1.0, 1.0, Dab::Shell);
    let g = f.go(0.0, 0.0, 1.04);
    // (the living part of it, in two pieces because of the corner)
    tube(k, &g, [-1.02, 6.55, 6.96, 9.3], 0.0, 1, [0.3, 1.0, 40.6, 50.0]);
    tube(k, &g, [3.44, 5.50, 1.96, 7.2], 0.0, 1, [40.9, 12.3, 10.8, 38.7]);
    in_colour(k, 0xD6D3C6, |k| g.prism(k, &[[2.45, 11.45], [2.65, 9.0], [4.7, 9.15]], -0.1, 0.24, Dab::ShellLight));
    // seen from the side it is hardly there
    for side in [-1.0f32, 1.0] {
        let o = s.side(side, 4.65, 5.1, 0.0);
        for i in 0..4 { o.tile(k, [-0.6 + 0.4 * i as f32, 0.0, 0.10, 7.8], 0.02, Dab::ShellDark) }
    }
    let t = s.top(11.4, 0.0);
    for i in 0..4 { t.tile(k, [-1.05, -0.6 + 0.4 * i as f32, 6.8, 0.10], 0.02, Dab::ShellDark) }
    // what holds it to the rest
    let c = s.front(1.0, 0.0);
    c.prism(k, &[[-3.3, -0.9], [3.3, -0.9], [2.9, 0.75], [-2.9, 0.75]], -1.4, 1.4, Dab::Black);
    c.slab(k, [0.0, 0.62, 5.9, 0.28], -1.55, 1.55, Dab::JointDark);
    let a = |x: f32, y: f32, d: f32| s.p(x, y, d);
    k.hose(&[a(-0.9, 1.0, 1.4), a(-1.15, 2.6, 1.8), a(0.0, 3.3, 1.95), a(1.15, 2.6, 1.8), a(0.9, 1.0, 1.4)], 0.16 * e, Dab::Joint, &|_| HEAD);
    s.collar(k, 1.2, 0.5, Dab::JointDark);
    // a pencil where an ear would be
    if !gone(k, 6, 1.6, 0.4) {
        let (a, b) = (s.p(5.05, 9.3, 0.9), s.p(4.95, 4.3, -1.3));
        in_colour(k, 0xC8922E, |k| k.rod(a, b, 0.27 * e, Dab::ShellLight, HEAD));
        let d = (b - a).normalize();
        in_colour(k, PAPER, |k| k.cone(b, b + d * 0.65 * e, 0.27 * e, 0.09 * e, 6, Dab::ShellLight, Dab::ShellLight, HEAD));
        k.cone(b + d * 0.60 * e, b + d * 0.9 * e, 0.10 * e, 0.03 * e, 6, Dab::Black, Dab::Black, HEAD);
        in_colour(k, 0xB8584E, |k| k.rod(a, a - d * 0.5 * e, 0.27 * e, Dab::ShellLight, HEAD));
    }
    let b = s.back(6.3, 1.0);
    b.hole(k, [1.6, -1.2, 4.2, 3.4], 424);
    b.hole(k, [-2.6, 3.2, 2.4, 2.2], 425);
    b.text(k, "FOLIO", 0.0, 3.6, 0.8, Dab::Second);
    b.text(k, &k.serial(4), 0.0, 2.1, 1.2, Dab::Second);
    for i in 0..5 { b.tile(k, [-0.4 + 0.25 * (i % 2) as f32, 0.4 - 0.8 * i as f32, 6.2 - 1.1 * (i % 3) as f32, 0.16], 0.02, Dab::ShellDark) }
}

pub fn quire_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Scrap);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.16, 0.0);
    let (n0, n1) = nape(k);
    k.hub(Vec3::new(0.0, (n0 + n1) * 0.5, 0.3 * u), Y, 0.80 * u, n1 - n0, 8, Dab::Joint, Dab::JointDark, W::one(B::Neck));
    casting(k, p, (0.0, 11.4), 0.20, B::Chest, ENDS, &cut);
    let (a, b) = (k.s.torso(11.2).y, k.s.torso(13.2).y);
    stalk(k, a, b, 0.0, 1.65, 0.24, 3);
    casting(k, p, (13.0, 19.4), 0.20, B::Pelvis, ENDS, &cut);
    sockets(k, 0.9, 0.95, 1.2);
    for side in [-1.0f32, 1.0] {
        // (what an arm is pinned to)
        let y = k.s.arm_at(side).joint;
        k.hub(Vec3::new(side * (k.s.torso(2.5).hw + 0.1 * u), y, 0.0), X, 0.85 * u, 0.5 * u, 10, Dab::Trim, Dab::Trim, W::one(B::Chest));
    }
    if k.clad.chest {
        return;
    }
    // everything it has been asked to remember, under the letter it began with
    let f = Spot::on(&cut(k.s.torso(5.7), 0.0), Side::Front, 0.0, B::Chest, u);
    let name = ["A-C", "D-F", "G-I", "J-L", "M-O", "P-R", "S-T", "U-W", "X-Z", "?"];
    for j in 0..5 {
        for i in 0..2 {
            let n = j * 2 + i;
            let (x, y) = (-2.08 + 4.16 * i as f32, 3.72 - 1.86 * j as f32);
            // (one of them will not go home)
            let out = if n == 5 { 1.75 } else if gone(k, 140 + n as i64, 1.4, 0.22) { 0.55 } else { 0.0 };
            if n != 9 && gone(k, 160 + n as i64, 2.6, 0.3) {
                f.well(k, [x, y, 3.6, 1.4], 0.12, 0.05, Dab::ShellDark, Dab::Black);
                continue;
            }
            f.pad(k, [x, y, 3.8, 1.62], 0.20 + out, 0.06, Dab::Shell);
            let g = f.go(x, y, 0.20 + out);
            in_colour(k, PAPER, |k| g.slab(k, [0.0, 0.22, 2.0, 0.72], 0.0, 0.07, Dab::ShellLight));
            g.tile(k, [0.0, 0.62, 2.2, 0.12], 0.09, Dab::Trim);
            g.tile(k, [0.0, -0.18, 2.2, 0.12], 0.09, Dab::Trim);
            g.go(0.0, 0.0, 0.07).text(k, name[n], 0.0, 0.22, 0.46, Dab::Black);
            g.slab(k, [0.0, -0.52, 0.9, 0.22], 0.0, 0.26, Dab::Trim);
            if out > 0.9 {
                for (c, dx, h) in [(PAPER, -0.7f32, 0.62f32), (0xD8B8A0, 0.5, 0.46), (PAPER, 0.1, 0.80)] {
                    in_colour(k, c, |k| f.slab(k, [x + dx, y + 0.75 + h * 0.5, 2.0, h], 0.42 + dx * 0.2, 0.47 + dx * 0.2, Dab::ShellLight));
                }
            }
        }
    }
    // a ribbon, to say where it had got to
    let h = Spot::on(&cut(k.s.torso(13.6), 0.0), Side::Front, 0.0, B::Pelvis, u);
    h.slab(k, [-2.7, -1.6, 0.85, 4.6], 0.02, 0.10, Dab::Own);
    h.prism(k, &[[-3.12, -5.0], [-2.7, -4.5], [-2.7, -3.8], [-3.12, -3.8]], 0.02, 0.10, Dab::Own);
    h.prism(k, &[[-2.7, -4.5], [-2.28, -5.0], [-2.28, -3.8], [-2.7, -3.8]], 0.02, 0.10, Dab::Own);
    h.text(k, "SILENCE", 1.0, -0.9, 0.62, Dab::Second);
    // when it was last out, and who was to have brought it back
    let b = Spot::on(&cut(k.s.torso(5.2), 0.0), Side::Back, 0.0, B::Chest, u);
    in_colour(k, PAPER, |k| b.pad(k, [0.0, 0.0, 5.6, 7.6], 0.07, 0.04, Dab::ShellLight));
    let g = b.go(0.0, 0.0, 0.07);
    g.text(k, "DATE DUE", 0.0, 3.15, 0.62, Dab::Black);
    g.tile(k, [0.0, 2.60, 4.8, 0.10], 0.03, Dab::Own);
    for i in 0..7 {
        let y = 2.0 - 0.80 * i as f32;
        g.tile(k, [0.0, y - 0.42, 4.8, 0.05], 0.03, Dab::ShellDark);
        if i < 6 {
            let v = (k.l.seed as usize).wrapping_mul(7 + i * 13);
            let t = format!("{:02} {} {:02}", 1 + v % 28, ["JAN", "MAR", "MAY", "JUL", "SEP", "NOV"][(v / 28) % 6], 31 + i * 5 + (v / 200) % 4);
            g.go(0.0, 0.0, 0.0).turn((v % 7) as f32 - 3.0).text(k, &t, 0.0, y, 0.50, if i % 3 == 1 { Dab::Own } else { Dab::Second });
        }
    }
}

pub fn quire_arm(k: &mut Kit) {
    QUIRE.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let [_, up, fo, ha, ..] = l.upper;
    // held on with a split pin, as papers are
    let c = l.shoulder;
    k.hub(c, X, 1.30 * u, 1.9 * u, 12, Dab::Shell, Dab::ShellLight, W::one(up));
    k.dome(c + X * side * 0.95 * u, Vec3::splat(0.80 * u), Quat::from_rotation_z(-side * std::f32::consts::FRAC_PI_2), 0.0, 1.0, 2, 10, Dab::Trim, W::one(up));
    k.hub(l.wrist + Y * 0.1 * u, Y, 0.55 * u, 1.0 * u, 8, Dab::Joint, Dab::JointDark, W::one(ha));
    if !k.clad.gloves {
        // white cotton gloves
        super::nan::hand(k, l.wrist - Y * 0.05 * u, l.hand * 1.16, u, Dab::ShellLight, Dab::ShellLight);
        let n = k.b.v.len();
        k.hub(l.wrist - Y * 0.15 * u, Y, 0.72 * u, 0.7 * u, 10, Dab::ShellLight, Dab::ShellLight, W::one(ha));
        paint_over(k, n, Dab::ShellLight, col(0xF0ECE2));
    }
    if k.clad.sleeve < 12 {
        // a forearm one can measure by
        let o = QUIRE.on(k, 14.7, Side::Out);
        for i in 0..13 {
            let y = 2.5 - 0.42 * i as f32;
            o.tile(k, [side * (if i % 5 == 0 { 0.62 } else { 0.86 }), y, if i % 5 == 0 { 1.0 } else { 0.52 }, 0.07], 0.03, Dab::Second);
            if i % 5 == 0 { o.text(k, ["0", "5", "10"][i / 5], side * -0.35, y, 0.50, Dab::Second) }
        }
        let _ = fo;
    }
}

pub fn quire_leg(k: &mut Kit) {
    QUIRE_LEG.draw(k);
    let (l, u) = (k.leg(), k.k);
    let [_, _, ft, toe] = l.bones;
    if k.clad.legs < 4 && !k.clad.skirt {
        let f = QUIRE_LEG.on(k, 6.0, Side::Front);
        f.text(k, "VOL", 0.0, 1.9, 0.6, Dab::Second);
        f.text(k, if k.side() > 0.0 { "II" } else { "I" }, 0.0, 0.7, 1.0, Dab::Second);
        f.tile(k, [0.0, 2.7, 2.2, 0.12], 0.03, Dab::Own);
        f.tile(k, [0.0, -0.4, 2.2, 0.12], 0.03, Dab::Own);
    }
    if !k.clad.shoes {
        // felt slippers. Nobody has ever heard it come
        let c = Vec3::new(l.ankle.x, l.sole, 0.0);
        let z0 = k.rest.at(toe).z;
        let on = |p: Vec3| W::mix(ft, toe, ((z0 - p.z) / (1.2 * u) + 0.5).clamp(0.0, 1.0));
        let cut = |z: f32, w: f32, top: f32| [z * l.foot, w * l.wide * 0.5, top * 0.5 * u, 0.0, -top * 0.5 * u];
        k.hull(c, rx(90.0), &[cut(0.30, 0.74, 1.3), cut(0.24, 0.94, 1.75), cut(0.0, 0.92, 1.8), cut(-0.30, 1.04, 1.45), cut(-0.56, 0.98, 1.1), cut(-0.68, 0.70, 0.7)], 0.46, Dab::Own, &on);
        k.hub(Vec3::new(l.ankle.x, l.sole + 1.7 * u, 0.35 * u), Y, 1.15 * u, 0.45 * u, 10, Dab::Second, Dab::Black, W::one(ft));
        k.rod(Vec3::new(l.ankle.x, l.sole + 1.4 * u, 0.0), l.ankle + Y * 0.9 * u, 0.55 * u, Dab::JointDark, W::one(ft));
    }
}

pub fn quire_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let red = Rgb::hex(0x7A3630);
    coat(c, q, seat, Stuff::Cloth, (0x6E302C, Stuff::Cloth), 0xFF5030, &|x: &Tx, i: Ink| {
        let h = half(x);
        match x.part {
            // bound in cloth, with a line ruled at the edge
            Part::Torso if x.face % 2 == 1 => if x.gx % 2 == 0 && x.sub[0] == 0 { i.lit(-0.9) } else { i.lit(0.5) },
            Part::Torso if (off(x).abs() - 6.0).abs() < 0.3 && h > 1 && h < 38 => Ink { c: red.mix(i.c, 0.3), ..i },
            Part::Arm(_) if h == 5 || h == 16 => Ink { c: t.second, ..i },
            Part::Leg(_) if h == 4 || h == 21 => Ink { c: t.second, ..i },
            Part::Leg(_) if h >= 26 => Ink { c: t.second.mix(i.c, 0.25), ..i },
            _ => i,
        }
    });
}

// ---------------------------------------------------------------- franks: the post

const FRANKS: Limbs = Limbs { up: (2.4, 8.5), low: (10.7, 18.7), corner: 0.30, swell: 0.02, end: 0.24, top: Turn::Drum(1.20, 3.2), mid: Turn::Drum(1.05, 3.0), works: Works::Box };
const FRANKS_LEG: Limbs = Limbs { up: (2.0, 11.2), low: (13.8, 23.6), corner: 0.30, swell: 0.02, end: 0.24, top: Turn::Drum(1.38, 4.05), mid: Turn::Drum(1.24, 3.75), works: Works::Box };
/// What he goes out in.
const OILSKIN: u32 = 0x39425C;
/// What letters that go a long way have round the edge of them.
const AIR: [u32; 3] = [0xB83A30, 0xEDE6D2, 0x2F5096];

/// A line of slanting red and blue between two points of a place.
fn edging(k: &mut Kit, f: &Spot, a: [f32; 2], b: [f32; 2], wide: f32, step: f32) {
    let (p, q) = (Vec2::from(a), Vec2::from(b));
    let (long, d) = ((q - p).length(), (q - p).normalize_or(Vec2::X));
    let n = (long / step).round().max(1.0) as usize;
    let s = long / n as f32;
    let v = Vec2::new(-d.y, d.x) * wide * 0.5;
    let uv = k.dab(Dab::ShellLight) + Vec2::splat(1.0);
    for i in 0..n {
        let c = AIR[[0, 1, 2, 1][i % 4]];
        let (m0, m1) = (p + d * s * i as f32, p + d * s * (i + 1) as f32);
        let lean = d * wide * 0.32;
        let w = |m: Vec2| f.at(m.x, m.y, 0.05);
        let hold = |m: Vec2| { let t = (m - p).dot(d).clamp(0.0, long); p + d * t + (m - p - d * (m - p).dot(d)) };
        let at = k.b.v.len();
        k.flat([w(hold(m0 + v + lean)), w(hold(m1 + v + lean)), w(hold(m1 - v - lean)), w(hold(m0 - v - lean))], [uv, uv + Vec2::X, uv + Vec2::ONE, uv + Vec2::Y], f.o(), f.w, WHITE);
        paint_over(k, at, Dab::ShellLight, col(c));
    }
}
/// A stamp: a square of paper with its edges torn along the holes, and somebody's head on it.
fn stamp(k: &mut Kit, f: &Spot, x: f32, y: f32, h: f32, c: u32) {
    let w = h * 0.82;
    in_colour(k, 0xF0EADA, |k| {
        f.slab(k, [x, y, w, h], 0.0, 0.05, Dab::ShellLight);
        for i in 0..6 {
            let t = (i as f32 + 0.5) / 6.0 - 0.5;
            for s in [-1.0f32, 1.0] {
                f.tile(k, [x + t * w, y + s * h * 0.53, w / 12.0, h * 0.06], 0.05, Dab::ShellLight);
                f.tile(k, [x + s * w * 0.54, y + t * h, w * 0.08, h / 12.0], 0.05, Dab::ShellLight);
            }
        }
    });
    f.tint_pot(k, [x, y, w * 0.80, h * 0.80], 0.07, col(c));
    let g = f.go(0.0, 0.0, 0.07);
    let n = k.b.v.len();
    g.pie(k, [x + w * 0.04, y + h * 0.10], [0.0, h * 0.17], [0.0, 360.0], 0.02, Dab::ShellLight, WHITE);
    g.tile(k, [x, y - h * 0.17, w * 0.44, h * 0.16], 0.02, Dab::ShellLight);
    paint_over(k, n, Dab::ShellLight, col(0xF0EADA));
}

pub fn franks_head(k: &mut Kit) {
    let s = Skull::of(k).by(0.97);
    let e = s.e;
    // a box by the side of a road, with a round roof to it
    let arch = [[5.25f32, 6.0f32], [4.75, 7.7], [3.4, 9.0], [1.4, 9.65], [-1.4, 9.65], [-3.4, 9.0], [-4.75, 7.7], [-5.25, 6.0]];
    let mut v = vec![[-5.25f32, 0.4f32], [5.25, 0.4]];
    v.extend(arch);
    let f = s.front(0.0, 0.0);
    f.prism(k, &v, -3.9, 3.3, Dab::Shell);
    // the door of it stands a little proud, with a rim
    let m: Vec<[f32; 2]> = v.iter().map(|q| [q[0] * 1.045, (q[1] - 5.0) * 1.04 + 5.0]).collect();
    f.prism(k, &m, 3.2, 3.75, Dab::ShellLight);
    f.prism(k, &m, -4.1, -3.7, Dab::ShellDark);
    let g = f.go(0.0, 0.0, 3.75);
    tube(k, &g.go(0.0, 0.0, 0.02), [0.0, 4.15, 10.0, 7.0], 0.0, 1, [0.0, 8.0, 52.0, 36.4]);
    for q in arch.windows(2) {
        edging(k, &g, [q[0][0] * 0.955, (q[0][1] - 5.0) * 0.95 + 5.0], [q[1][0] * 0.955, (q[1][1] - 5.0) * 0.95 + 5.0], 0.62, 0.52);
    }
    // a seal in wax, that nobody has broken
    in_colour(k, 0x8A2E2A, |k| g.cake(k, [0.0, 8.35], &[[0.30, 0.52, 0.50], [0.20, 0.82, 0.78], [0.0, 0.92, 0.86]], 0.5, Dab::ShellLight));
    in_colour(k, 0x561C1A, |k| g.go(0.0, 0.0, 0.30).text(k, "F", 0.0, 8.35, 0.66, Dab::ShellLight));
    // the flap of its mouth: brass, and it has bitten nobody
    if !gone(k, 4, 2.4, 0.4) {
        g.slab(k, [0.0, 2.86, 6.2, 0.30], 0.0, 0.62, Dab::Trim);
    }
    s.collar(k, 1.6, 0.6, Dab::Second);
    // up when there is something for somebody. It has been up for years
    let o = s.side(-1.0, 5.3, 4.2, 0.6);
    o.knob(k, 0.0, 0.0, 0.62, -0.1, 0.42, 10, Dab::Trim, Dab::Trim);
    // (put down for a hat, like anybody's)
    let o = if k.clad.hat { o.turn(104.0) } else { o };
    k.block(o.at(0.0, 4.0, 0.42), Vec3::new(0.24, 8.6, 0.50) * e, Quat::from_rotation_arc(Y, o.u), 0.08 * e, Dab::Own, HEAD);
    in_colour(k, 0xC2382C, |k| {
        o.go(0.0, 0.0, 0.42).prism(k, &[[-2.0, 7.1], [0.25, 5.9], [0.25, 8.4]], -0.13, 0.13, Dab::ShellLight);
        o.go(0.0, 0.0, 0.42).prism(k, &[[-3.2, 5.9], [0.25, 5.9], [-2.0, 7.1]], -0.13, 0.13, Dab::ShellLight);
        o.go(0.0, 0.0, 0.42).prism(k, &[[-2.0, 7.1], [0.25, 8.4], [-3.2, 8.3]], -0.13, 0.13, Dab::ShellLight);
    });
    let o = s.side(1.0, 5.25, 3.2, 0.3);
    edging(k, &o, [-3.4, 2.6], [3.5, 2.6], 0.5, 0.55);
    edging(k, &o, [-3.4, -2.6], [3.5, -2.6], 0.5, 0.55);
    o.text(k, "POST", 0.0, 0.0, 1.3, Dab::Second);
    s.side(1.0, 5.25, 3.2, 0.3).hole(k, [1.2, 0.4, 3.0, 3.4], 420);
    s.side(-1.0, 5.25, 3.2, 0.3).hole(k, [1.0, -0.8, 2.8, 2.6], 421);
    let b = s.back(4.4, 4.1);
    b.hole(k, [-2.4, -1.6, 4.0, 2.8], 422);
    b.text(k, "LAST CLEARED", 0.0, 1.6, 0.62, Dab::Second);
    b.text(k, "17 30", 0.0, 0.3, 1.1, Dab::Second);
}

pub fn franks_torso(k: &mut Kit) {
    let u = k.k;
    if shell::open(&k.l) {
        k.torso_frame(Works::Box);
    }
    let p = Part::Torso;
    let cut = |q: Sec, _: f32| Kit::cast(q, 0.26, 0.02);
    let y = |k: &Kit, r: f32| k.s.torso(r).y;
    let (n0, n1) = nape(k);
    k.hub(Vec3::new(0.0, (n0 + n1) * 0.5, 0.3 * u), Y, 1.35 * u, n1 - n0, 10, Dab::Rubber, Dab::Black, W::one(B::Neck));
    casting(k, p, (0.0, 11.7), 0.30, B::Chest, ENDS, &cut);
    let (a, b) = (y(k, 11.4), y(k, 14.0));
    stalk(k, a, b, 0.0, 3.1, 0.30, 4);
    casting(k, p, (13.6, 19.0), 0.26, B::Pelvis, ENDS2, &cut);
    sockets(k, 1.25, 1.2, 1.45);
    if k.clad.chest {
        return;
    }
    let f = Spot::on(&cut(k.s.torso(5.8), 0.0), Side::Front, 0.0, B::Chest, u);
    // it is an envelope as much as anything
    edging(k, &f, [-4.15, 4.6], [4.15, 4.6], 0.55, 0.62);
    edging(k, &f, [-4.15, -4.5], [4.15, -4.5], 0.55, 0.62);
    stamp(k, &f, 2.75, 2.45, 2.8, 0x3E6E5A);
    stamp(k, &f, 0.45, 2.85, 2.0, 0x9A3E52);
    // cancelled: a ring with a date in it, and lines that wave
    for r in [1.55f32, 1.12] { f.pie(k, [0.3, 1.0], [r - 0.10, r], [0.0, 360.0], 0.13, Dab::Second, WHITE) }
    f.go(0.0, 0.0, 0.12).text(k, "9 NOV", 0.3, 1.0, 0.42, Dab::Second);
    for i in 0..4 {
        for j in 0..5 {
            let (a, b) = (2.0 + 0.55 * j as f32, 2.0 + 0.55 * (j + 1) as f32);
            let w = |x: f32| 1.6 - 0.45 * i as f32 + 0.13 * (x * 4.6).sin();
            if b < 4.6 { f.bar(k, [a, w(a)], [b, w(b)], 0.10, 0.10, 0.14, Dab::Second) }
        }
    }
    // to whom. There is nobody of that name, and never was
    for (i, t) in ["MR FRANKS", "NO 4", "ELSEWHERE"].iter().enumerate() {
        f.text(k, t, -2.75, -1.0 - 0.86 * i as f32, 0.54, Dab::Second);
    }
    in_colour(k, 0xB83A30, |k| f.go(3.0, -0.95, 0.0).turn(9.0).text(k, "RETURN", 0.0, 0.0, 0.64, Dab::ShellLight));
    // a strap across it, and the bag that hangs from that
    let bag = Spot::on(&cut(k.s.torso(15.4), 0.0), Side::Out, -1.0, B::Pelvis, u);
    let steps = 7;
    for front in [true, false] {
        let g = |i: usize| {
            let t = i as f32 / steps as f32;
            let r = 0.35 + 13.6 * t;
            let q = cut(k.s.torso(r), 0.0);
            let x = (0.62 - 1.55 * t) * q.hw;
            Vec3::new(x, q.y, if front { -q.hf - q.bu - 0.14 * u } else { q.hb + q.bu + 0.14 * u })
        };
        let v: Vec<Vec3> = (0..=steps).map(g).collect();
        for (i, q) in v.windows(2).enumerate() {
            let w = if i < 5 { B::Chest } else { B::Pelvis };
            k.plate((q[0] + q[1]) * 0.5, Vec3::new(0.72 * u, (q[0] - q[1]).length() * 1.06, 0.20 * u), facing(q[0] - q[1], if front { Vec3::NEG_Z } else { Vec3::Z }), Dab::Second, W::one(w));
        }
    }
    let c = Vec3::new(0.0, k.s.shoulder + 0.15 * u, 0.0);
    in_colour(k, OILSKIN, |k| k.hull(c, Quat::IDENTITY, &[[0.75 * u, 1.9 * u, 1.9 * u, 0.0, 0.1 * u], [0.35 * u, 3.0 * u, 2.6 * u, 0.0, 0.0], [-0.55 * u, 5.15 * u, 3.42 * u, 0.0, 0.0], [-1.55 * u, 5.70 * u, 3.80 * u, 0.0, 0.0], [-1.75 * u, 5.45 * u, 3.55 * u, 0.0, 0.0]], 0.34, Dab::ShellLight, &|_| W::one(B::Chest)));
    let f0 = Spot { c: c + Vec3::new(0.0, -0.75, -3.60) * u, r: Vec3::NEG_X, u: Y, w: W::one(B::Chest), e: u };
    k.hose(&[f0.at(-0.9, 0.3, 0.05), f0.at(-0.35, -0.12, 0.22), f0.at(0.35, -0.12, 0.22), f0.at(0.9, 0.3, 0.05)], 0.11 * u, Dab::Trim, &|_| W::one(B::Chest));
    for x in [-1.0f32, 1.0] { f0.knob(k, x, 0.32, 0.34, -0.1, 0.20, 8, Dab::Trim, Dab::Trim) }
    bag.cake(k, [0.0, -1.0], &[[2.0, 2.1, 1.75], [1.7, 2.45, 2.1], [0.2, 2.5, 2.2], [0.0, 2.4, 2.1]], 0.20, Dab::Second);
    bag.go(0.0, 0.0, 2.0).pad(k, [0.0, -0.35, 4.6, 1.9], 0.16, 0.24, Dab::SecondDark);
    bag.go(0.0, 0.0, 2.16).well(k, [0.0, -1.3, 0.55, 0.55], 0.16, 0.12, Dab::Trim, Dab::SecondDark);
    for (i, (x, h, c)) in [(-1.2f32, 1.2f32, 0xEDE6D2u32), (-0.2, 1.7, 0xBFCBD8), (0.8, 1.0, 0xEDE6D2), (1.4, 1.4, 0xD9B98A)].into_iter().enumerate() {
        in_colour(k, c, |k| bag.go(0.0, 0.0, 0.5 + 0.35 * i as f32).turn(-6.0 + 5.0 * i as f32).slab(k, [x, 1.1 + h * 0.5, 1.7, h], 0.0, 0.06, Dab::ShellLight));
    }
    // and on its back what it never found anybody for
    let b = Spot::on(&cut(k.s.torso(5.4), 0.0), Side::Back, 0.0, B::Chest, u);
    let (w, h, deep) = (7.8f32, 8.2f32, 1.6f32);
    b.slab(k, [0.0, 0.0, w, h], -0.1, 0.42, Dab::Black);
    for i in 0..=3 { b.slab(k, [-w * 0.5 + w / 3.0 * i as f32, 0.0, 0.30, h + 0.3], -0.1, deep, Dab::Second) }
    for j in 0..=4 { b.slab(k, [0.0, -h * 0.5 + h / 4.0 * j as f32, w + 0.3, 0.30], -0.1, deep, Dab::Second) }
    for j in 0..4 {
        for i in 0..3 {
            let o = b.go(-w / 3.0 + w / 3.0 * i as f32, -h * 0.5 + h / 4.0 * j as f32 + 0.18, 0.0);
            let v = (k.l.seed as usize).wrapping_mul(31 + j * 7 + i * 101) / 5;
            for n in 0..v % 4 {
                let c = [0xEDE6D2u32, 0xD9C39A, 0xB9C6D4, 0xE6D0C0][(v / 7 + n) % 4];
                let lean = ((v >> (n * 2)) % 5) as f32 * 4.0 - 8.0;
                in_colour(k, c, |k| o.go(-0.75 + 0.5 * n as f32, 0.0, 0.0).turn(lean).slab(k, [0.0, 0.72, 0.16, 1.45], 0.4, deep - 0.25 + 0.12 * n as f32, Dab::ShellLight));
            }
        }
    }
}

pub fn franks_arm(k: &mut Kit) {
    FRANKS.draw(k);
    let (l, u, side) = (k.arm(), k.k, k.side());
    let up = l.upper[1];
    // (the wing of a cape: it goes out as it goes down, and the rain runs off the end of it)
    let out = |y: f32, w: f32, d: f32, x: f32| [y * u, w * u, d * u, side * x * u, 0.0];
    if k.clad.sleeve > 0 {
        return franks_hand(k);
    }
    in_colour(k, OILSKIN, |k| k.hull(l.shoulder, Quat::IDENTITY, &[out(1.95, 0.9, 1.3, -0.5), out(1.35, 1.6, 2.0, -0.1), out(-0.4, 1.98, 2.45, 0.10), out(-3.3, 2.38, 2.85, 0.30), out(-3.55, 2.24, 2.7, 0.30)], 0.34, Dab::ShellLight, &|_| W::one(up)));
    in_colour(k, 0xB83A30, |k| k.hull(l.shoulder - Y * 3.05 * u, Quat::IDENTITY, &[out(0.14, 2.40, 2.87, 0.28), out(-0.14, 2.44, 2.91, 0.29)], 0.34, Dab::ShellLight, &|_| W::one(up)));
    let o = Spot { c: l.shoulder + Vec3::new(side * 2.30, -1.3, 0.0) * u, r: Vec3::new(0.0, 0.0, -side), u: Vec3::new(-side * 0.16, 1.0, 0.0).normalize(), w: W::one(up), e: u };
    o.mark(k, Badge::Bird, 0.0, 0.0, 1.8, Dab::Trim, Dab::Trim);
    if k.clad.sleeve < 12 {
        for s in [Side::Front, Side::Out, Side::Back] {
            let f = FRANKS.on(k, 17.4, s);
            edging(k, &f, [-1.05, 0.0], [1.05, 0.0], 0.55, 0.50);
        }
        let o = FRANKS.on(k, 13.8, Side::Out);
        stamp(k, &o, 0.0, 0.0, 1.5, if side > 0.0 { 0x3A5E92 } else { 0xA86A2E });
    }
    franks_hand(k);
}
/// Brown leather, and a plate on the back of it for knocking with.
fn franks_hand(k: &mut Kit) {
    let (l, u) = (k.arm(), k.k);
    let ha = l.upper[3];
    k.hub(l.wrist + Y * 0.15 * u, Y, 0.85 * u, 1.0 * u, 8, Dab::Rubber, Dab::Black, W::one(ha));
    if !k.clad.gloves {
        k.grip(l.wrist - Y * 0.25 * u, l.hand * 0.96, Dab::Second, Some(Dab::ShellDark));
    }
}

pub fn franks_leg(k: &mut Kit) {
    FRANKS_LEG.draw(k);
    let (l, u, side) = (k.leg(), k.k, k.side());
    if k.clad.legs < 14 {
        // knees that have been let down on a good many doorsteps
        let f = FRANKS_LEG.on(k, 15.2, Side::Front);
        f.pad(k, [0.0, 0.2, 2.5, 2.2], 0.12, 0.2, Dab::Second);
        for i in 0..4 { f.go(0.0, 0.0, 0.12).tile(k, [-0.9 + 0.6 * i as f32, 1.05, 0.3, 0.08], 0.03, Dab::ShellLight) }
    }
    if !k.clad.shoes {
        // boots with nails in them
        shoe(k, 2.4, Dab::Second);
        let q = FRANKS_LEG.cut(k.s.leg(side, 23.0));
        k.band(&q, 0.16 * u, 1.1 * u, Dab::SecondDark, W::one(l.bones[1]));
        for i in 0..3 {
            let c = Vec3::new(l.ankle.x, l.sole + (2.0 - 0.32 * i as f32) * u, -(0.7 + 0.72 * i as f32) * u);
            k.plate(c, Vec3::new(1.7, 0.12, 0.22) * u, rx(24.0), Dab::ShellLight, W::one(l.bones[2]));
        }
    }
}

pub fn franks_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let serge = Rgb::hex(0x3B4660);
    let red = Rgb::hex(AIR[0]);
    coat(c, q, seat, Stuff::Cloth, (0x2F5096, Stuff::Enamel), 0xFF5030, &|x: &Tx, i: Ink| {
        let h = half(x);
        let i = Ink { s: Stuff::Plastic, ..i };
        match x.part {
            // the gummed flap, on the side one does not read
            Part::Torso if h < 26 && x.face == 0 && ((off(x).abs() * 1.15 + h as f32 * 0.5 - 10.4).abs() < 0.35) && h < 18 => i.seam(0.9),
            Part::Torso if h >= 26 => Ink { c: serge, s: Stuff::Cloth, ..i },
            Part::Leg(_) => if x.face % 2 == 1 && !x.inner() && off(x).abs() < 0.3 { Ink { c: red, s: Stuff::Cloth, ..i } } else { Ink { c: serge, s: Stuff::Cloth, ..i } },
            _ => { let _ = t; i }
        }
    });
}
